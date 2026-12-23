// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Process-local coordinator for durable background speaker backfill operations.
//!
//! Provides non-blocking execution locking and resumable lifecycle operations.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use jiff::Timestamp;
use solstone_core_journal_io::{
    JournalRoot, JournalRootError, LockError, LockOptions, ObjectIdentity, hold_lock,
};
use thiserror::Error;

use crate::backfill::{BackfillError, execute_backfill_member, plan_backfill_with_legacy_limit};
use crate::backfill_operations::{
    BACKFILL_OPERATION_SCHEMA_VERSION, BackfillCheckpointOutcome, BackfillCheckpointResult,
    BackfillFailureStage, BackfillOperationError, BackfillOperationEvent, BackfillOperationPayload,
    BackfillOperationState, BackfillOperationStatus, BackfillSegmentKey, admit_backfill_task,
    append_backfill_event, backfill_operation_status, backfill_operations_path,
    fold_backfill_operation, load_backfill_operations,
};
use crate::long_job::{RunningJob, RunningJobs, let_others_in};
use crate::segment_catalog::resolve_exact;

static RUNNING: RunningJobs = RunningJobs::new();

#[cfg(test)]
pub struct BackfillTestHooks {
    pub inject_scan_failure: Option<String>,
    pub inject_executor_failure: Option<String>,
    pub inject_panic: bool,
}

#[cfg(test)]
pub static TEST_HOOKS: std::sync::Mutex<BackfillTestHooks> =
    std::sync::Mutex::new(BackfillTestHooks {
        inject_scan_failure: None,
        inject_executor_failure: None,
        inject_panic: false,
    });

/// Held by every test that runs a backfill, in this module or another: a
/// coordinator test injects failures through [`TEST_HOOKS`], so a backfill
/// running at the same time would meet a fault meant for someone else.
#[cfg(test)]
pub(crate) static COORDINATOR_TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartBackfillRequest {
    pub operation_id: Option<String>,
    pub commit: bool,
    pub reattribute: bool,
    pub accumulation: bool,
    pub now_ms: i64,
}

#[derive(Debug, Error)]
pub enum BackfillCoordinatorError {
    #[error("journal root admission failed: {0}")]
    JournalRoot(#[from] JournalRootError),
    #[error("ledger operation failed: {0}")]
    Ledger(#[from] BackfillOperationError),
    #[error("invalid backfill flags: {0}")]
    InvalidFlags(String),
    #[error(
        "immutable backfill flags mismatch for operation {operation_id}: expected commit={expected_commit} reattribute={expected_reattribute} accumulation={expected_accumulation}, got commit={got_commit} reattribute={got_reattribute} accumulation={got_accumulation}"
    )]
    ImmutableFlagsMismatch {
        operation_id: String,
        expected_commit: bool,
        expected_reattribute: bool,
        expected_accumulation: bool,
        got_commit: bool,
        got_reattribute: bool,
        got_accumulation: bool,
    },
    #[error("backfill operation not found: {0}")]
    NotFound(String),
    #[error("backfill execution lock failed: {0}")]
    Lock(#[from] LockError),
    #[error("backfill scan failed: {0}")]
    Backfill(#[from] BackfillError),
}

impl BackfillCoordinatorError {
    #[must_use]
    pub fn render_cli(&self, locale: &str) -> String {
        use solstone_core_cli_copy::display_for;
        match self {
            Self::JournalRoot(error) => display_for(
                locale,
                "journal.cli.speakers.backfill.error.journal.root",
                [("error", error)],
            ),
            Self::Ledger(error) => display_for(
                locale,
                "journal.cli.speakers.backfill.error.ledger",
                [("error", error)],
            ),
            Self::InvalidFlags(detail) => display_for(
                locale,
                "journal.cli.speakers.backfill.error.invalid.flags",
                [("detail", detail)],
            ),
            Self::ImmutableFlagsMismatch {
                operation_id,
                expected_commit,
                expected_reattribute,
                expected_accumulation,
                got_commit,
                got_reattribute,
                got_accumulation,
            } => display_for(
                locale,
                "journal.cli.speakers.backfill.error.flags.mismatch",
                [
                    ("operation_id", operation_id),
                    ("expected_commit", expected_commit),
                    ("expected_reattribute", expected_reattribute),
                    ("expected_accumulation", expected_accumulation),
                    ("got_commit", got_commit),
                    ("got_reattribute", got_reattribute),
                    ("got_accumulation", got_accumulation),
                ],
            ),
            Self::NotFound(id) => display_for(
                locale,
                "journal.cli.speakers.backfill.error.not.found",
                [("id", id)],
            ),
            Self::Lock(error) => display_for(
                locale,
                "journal.cli.speakers.backfill.error.lock",
                [("error", error)],
            ),
            Self::Backfill(error) => display_for(
                locale,
                "journal.cli.speakers.backfill.error.scan",
                [("error", error)],
            ),
        }
    }
}

/// Mint a new operation ID formatted as `bfop-` + 32 lowercase hex chars.
#[must_use]
pub fn mint_operation_id() -> String {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).expect("getrandom must succeed");
    let mut hex = String::with_capacity(5 + 32);
    hex.push_str("bfop-");
    for b in bytes {
        use std::fmt::Write;
        let _ = write!(hex, "{:02x}", b);
    }
    hex
}

/// Query status for an operation without modifying it.
pub fn backfill_status(
    journal_root: &Path,
    operation_id: &str,
) -> Result<Option<BackfillOperationStatus>, BackfillCoordinatorError> {
    Backfill::open(journal_root, operation_id.to_owned())?.status()
}

/// One operation in one journal's ledger.
#[derive(Clone)]
struct Backfill {
    root_path: PathBuf,
    root_identity: ObjectIdentity,
    ledger_path: PathBuf,
    operation_id: String,
}

impl Backfill {
    fn open(journal_root: &Path, operation_id: String) -> Result<Self, JournalRootError> {
        let admitted = JournalRoot::open(journal_root)?;
        let root_path = admitted.canonical_path().to_path_buf();
        Ok(Self {
            ledger_path: backfill_operations_path(&root_path),
            root_identity: admitted.identity(),
            root_path,
            operation_id,
        })
    }

    fn status(&self) -> Result<Option<BackfillOperationStatus>, BackfillCoordinatorError> {
        let (active, rows) = RUNNING.read(self.root_identity, &self.operation_id, |active| {
            (active, load_backfill_operations(&self.ledger_path))
        });
        Ok(backfill_operation_status(
            &rows?,
            &self.operation_id,
            active,
        )?)
    }

    fn state(&self) -> Result<Option<BackfillOperationState>, BackfillOperationError> {
        fold_backfill_operation(
            &load_backfill_operations(&self.ledger_path)?,
            &self.operation_id,
        )
    }

    fn append(
        &self,
        event: &str,
        payload: BackfillOperationPayload,
    ) -> Result<(), BackfillOperationError> {
        append_backfill_event(
            &self.ledger_path,
            &BackfillOperationEvent {
                schema_version: BACKFILL_OPERATION_SCHEMA_VERSION,
                event_id: format!("{}:{event}", self.operation_id),
                operation_id: self.operation_id.clone(),
                ts: solstone_core_time::utc_rfc3339(Timestamp::now()),
                payload,
            },
        )
    }

    /// Run an attempt on its own thread, unless one is already running here.
    /// The answer says it is running: a finished operation never gets here.
    fn start(self, now_ms: i64) -> Result<BackfillOperationStatus, BackfillCoordinatorError> {
        if let Some(running) = RUNNING.claim(self.root_identity, &self.operation_id) {
            let job = self.clone();
            std::thread::spawn(move || run_backfill_attempt(&job, running, now_ms));
        }
        let rows = load_backfill_operations(&self.ledger_path)?;
        Ok(backfill_operation_status(&rows, &self.operation_id, true)?
            .expect("an accepted operation is in its ledger"))
    }
}

/// Accept a new operation, or check an existing one's flags. A completed
/// operation is returned as its final status instead.
fn accept_backfill(
    journal_root: &Path,
    request: &StartBackfillRequest,
) -> Result<Result<Backfill, BackfillOperationStatus>, BackfillCoordinatorError> {
    if request.accumulation && !request.commit {
        return Err(BackfillCoordinatorError::InvalidFlags(
            "accumulation requires commit:true".to_owned(),
        ));
    }
    let operation_id = request
        .operation_id
        .clone()
        .unwrap_or_else(mint_operation_id);
    let job = Backfill::open(journal_root, operation_id)?;

    admit_backfill_task()?;
    let _ledger_lock = hold_lock(&job.ledger_path, LockOptions::default())?;
    let rows = load_backfill_operations(&job.ledger_path)?;
    let Some(state) = fold_backfill_operation(&rows, &job.operation_id)? else {
        job.append(
            "accepted",
            BackfillOperationPayload::Accepted {
                commit: request.commit,
                reattribute: request.reattribute,
                accumulation: request.accumulation,
            },
        )?;
        return Ok(Ok(job));
    };
    if state.commit != request.commit
        || state.reattribute != request.reattribute
        || state.accumulation != request.accumulation
    {
        return Err(BackfillCoordinatorError::ImmutableFlagsMismatch {
            operation_id: job.operation_id,
            expected_commit: state.commit,
            expected_reattribute: state.reattribute,
            expected_accumulation: state.accumulation,
            got_commit: request.commit,
            got_reattribute: request.reattribute,
            got_accumulation: request.accumulation,
        });
    }
    if state.is_finished() {
        return Ok(Err(backfill_operation_status(
            &rows,
            &job.operation_id,
            false,
        )?
        .expect("folded state exists")));
    }
    Ok(Ok(job))
}

/// Start a new or existing backfill operation.
pub fn start_backfill(
    journal_root: &Path,
    request: &StartBackfillRequest,
) -> Result<BackfillOperationStatus, BackfillCoordinatorError> {
    match accept_backfill(journal_root, request)? {
        Ok(job) => job.start(request.now_ms),
        Err(done) => Ok(done),
    }
}

/// Start or continue an operation and run its attempt on the calling thread.
///
/// For a caller whose process ends when it returns, where a background
/// attempt would stop with it. Returns at once when the operation is already
/// complete or running in this process; an attempt running in another process
/// holds the execution lock, and this one then leaves it alone.
pub fn run_backfill_blocking(
    journal_root: &Path,
    request: &StartBackfillRequest,
) -> Result<BackfillOperationStatus, BackfillCoordinatorError> {
    let admit: Arc<dyn Fn() -> Result<(), String> + Send + Sync> = Arc::new(|| Ok(()));
    run_backfill_blocking_checked(journal_root, request, &admit)
}

pub fn run_backfill_blocking_checked(
    journal_root: &Path,
    request: &StartBackfillRequest,
    checkpoint: &Arc<dyn Fn() -> Result<(), String> + Send + Sync>,
) -> Result<BackfillOperationStatus, BackfillCoordinatorError> {
    crate::backfill_operations::with_backfill_task_checkpoint(Arc::clone(checkpoint), || {
        let job = match accept_backfill(journal_root, request)? {
            Ok(job) => job,
            Err(done) => return Ok(done),
        };
        if let Some(running) = RUNNING.claim(job.root_identity, &job.operation_id) {
            run_backfill_attempt(&job, running, request.now_ms);
        }
        Ok(job
            .status()?
            .expect("an accepted operation is in its ledger"))
    })
}

/// Resume an interrupted or failed backfill operation.
pub fn resume_backfill(
    journal_root: &Path,
    operation_id: &str,
    now_ms: i64,
) -> Result<BackfillOperationStatus, BackfillCoordinatorError> {
    let job = Backfill::open(journal_root, operation_id.to_owned())?;
    let rows = load_backfill_operations(&job.ledger_path)?;
    let state = fold_backfill_operation(&rows, operation_id)?
        .ok_or_else(|| BackfillCoordinatorError::NotFound(operation_id.to_owned()))?;
    if state.is_finished() {
        return Ok(
            backfill_operation_status(&rows, operation_id, false)?.expect("folded state exists")
        );
    }
    job.start(now_ms)
}

/// Run one attempt. `_running` outlives the execution lock and the last row.
fn run_backfill_attempt(job: &Backfill, _running: RunningJob, now_ms: i64) {
    // Contended: an attempt in another process is on it.
    let Ok(_execution_lock) = hold_lock(
        job.root_path.join("health/locks/speaker-backfill"),
        LockOptions {
            timeout: Duration::ZERO,
            ..Default::default()
        },
    ) else {
        return;
    };
    let state = match job.state() {
        Ok(Some(state)) if !state.is_finished() => state,
        _ => return,
    };
    let generation = state.latest_generation.unwrap_or(0) + 1;
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        backfill_attempt(job, &state, generation, now_ms)
    }))
    .unwrap_or_else(|_| {
        Err((
            BackfillFailureStage::Panic,
            "attempt panicked during execution".to_owned(),
        ))
    });
    if let Err((stage, detail)) = outcome {
        let _ = job.append(
            &format!("fail-{generation}"),
            BackfillOperationPayload::AttemptFailed {
                generation,
                stage,
                detail,
            },
        );
    }
}

fn backfill_attempt(
    job: &Backfill,
    state: &BackfillOperationState,
    generation: u64,
    now_ms: i64,
) -> Result<(), (BackfillFailureStage, String)> {
    let scan_failed = |detail: String| (BackfillFailureStage::Scan, detail);
    let executor_failed = |detail: String| (BackfillFailureStage::Executor, detail);

    job.append(
        &format!("attempt-{generation}:start"),
        BackfillOperationPayload::AttemptStarted { generation },
    )
    .map_err(|e| executor_failed(e.to_string()))?;

    #[cfg(test)]
    if let Some(detail) = injected(|hooks| {
        assert!(!hooks.inject_panic, "injected test panic");
        hooks.inject_scan_failure.clone()
    }) {
        return Err(scan_failed(detail));
    }

    let planned_segments = if state.planned_segments.is_empty() {
        let maintenance_day = (state.commit && !state.accumulation && !state.reattribute)
            .then(|| Timestamp::now().as_second().max(0) as u64 / 86400);
        let plan =
            plan_backfill_with_legacy_limit(&job.root_path, state.reattribute, maintenance_day)
                .map_err(|e| scan_failed(e.to_string()))?;
        job.append(
            &format!("attempt-{generation}:prep"),
            BackfillOperationPayload::Prepared {
                started_at: solstone_core_time::utc_rfc3339(Timestamp::now()),
                reattribute: state.reattribute,
                total_count: plan.to_process.len(),
                segments: plan.to_process.clone(),
                total_scanned: plan.total_scanned,
                selected: plan.selected,
                protected_skipped: plan.protected_skipped,
            },
        )
        .map_err(|e| scan_failed(e.to_string()))?;
        plan.to_process
    } else {
        state.planned_segments.clone()
    };

    #[cfg(test)]
    if let Some(detail) = injected(|hooks| hooks.inject_executor_failure.clone()) {
        return Err(executor_failed(detail));
    }

    let mut batch = Vec::new();
    let mut batch_index = 0;
    // Segments whose label bytes this attempt changed since the last checkpoint.
    let mut relabelled = Vec::new();
    let mut checkpoint = |batch: &mut Vec<BackfillCheckpointResult>, relabelled: &mut Vec<_>| {
        if !batch.is_empty() {
            batch_index += 1;
            let _ = job.append(
                &format!("batch-{generation}:{batch_index}"),
                BackfillOperationPayload::CheckpointBatch {
                    generation,
                    results: std::mem::take(batch),
                },
            );
        }
        ask_after_checkpoint(&job.root_path, relabelled);
    };

    for segment in planned_segments {
        if matches!(
            state.checkpointed_segments.get(&segment),
            Some(BackfillCheckpointOutcome::Processed | BackfillCheckpointOutcome::Skipped)
        ) {
            continue;
        }
        let (outcome, error_detail) = match resolve_exact(
            &job.root_path,
            &segment.day,
            &segment.stream,
            &segment.segment_key,
            segment.stream_layout,
        ) {
            Ok(Some(path)) => relabel_segment(job, state, &segment, &path, now_ms, &mut relabelled),
            _ => (BackfillCheckpointOutcome::Skipped, None),
        };
        batch.push(BackfillCheckpointResult {
            segment,
            outcome,
            error_detail,
        });
        if batch.len() >= 64 {
            checkpoint(&mut batch, &mut relabelled);
        }
    }
    checkpoint(&mut batch, &mut relabelled);

    // Re-fold and complete if 0 errors and 0 pending
    if let Ok(Some(left)) = job.state()
        && left.pending_segments.is_empty()
        && left.error_details.is_empty()
    {
        let _ = job.append(
            "completed",
            BackfillOperationPayload::Completed {
                completed_at: solstone_core_time::utc_rfc3339(Timestamp::now()),
            },
        );
    }
    Ok(())
}

/// One segment's turn. A segment whose named speakers changed joins `relabelled`.
fn relabel_segment(
    job: &Backfill,
    state: &BackfillOperationState,
    segment: &BackfillSegmentKey,
    segment_path: &Path,
    now_ms: i64,
    relabelled: &mut Vec<crate::activity_reresolution::ChangedSegment>,
) -> (BackfillCheckpointOutcome, Option<String>) {
    let labels_path = segment_path.join("talents/speaker_labels.json");
    let labels_before = state.commit.then(|| std::fs::read(&labels_path).ok());
    let result = {
        #[cfg(test)]
        let _slow = crate::long_job::test_control::hold_slow_turn(&job.root_path);
        execute_backfill_member(
            &job.root_path,
            segment,
            segment_path,
            state.commit,
            state.accumulation,
            now_ms,
        )
    };
    let_others_in();
    // Only a change to who the labels name asks: a rewrite of their
    // metadata, or one that names the same people, leaves the words
    // made from them as they are.
    let named = |bytes: Option<Vec<u8>>| {
        solstone_core_transcripts::label_namings(segment_path, bytes.as_deref())
    };
    if let Some(before) = labels_before
        && named(before) != named(std::fs::read(&labels_path).ok())
    {
        relabelled.push(crate::activity_reresolution::ChangedSegment {
            day: segment.day.clone(),
            stream: segment.stream.clone(),
            segment_key: segment.segment_key.clone(),
        });
    }
    result
}

#[cfg(test)]
fn injected(pick: impl FnOnce(&BackfillTestHooks) -> Option<String>) -> Option<String> {
    pick(&TEST_HOOKS.lock().unwrap_or_else(|e| e.into_inner()))
}

/// Once a checkpoint is written, ask the journal to correct the activities
/// over the segments whose named speakers changed before it. A resumed
/// operation may ask again for a segment; the asks of one day merge.
fn ask_after_checkpoint(
    journal_root: &Path,
    relabelled: &mut Vec<crate::activity_reresolution::ChangedSegment>,
) {
    if !relabelled.is_empty() {
        crate::activity_reresolution::ask_after_relabel(
            journal_root,
            relabelled,
            Some(solstone_core_system::owner_ask::RELABEL_CAUSE),
        );
        relabelled.clear();
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;
    use crate::backfill_operations::{
        BACKFILL_OPERATION_SCHEMA_VERSION, BackfillCheckpointOutcome, BackfillCheckpointResult,
        BackfillFailureStage, BackfillOperationEvent, BackfillOperationPayload, BackfillSegmentKey,
        BackfillStatusKind,
    };
    use solstone_core_journal_io::{LockOptions, SegmentLayout, hold_lock};

    static NEXT: AtomicUsize = AtomicUsize::new(0);

    struct Temp(PathBuf);

    impl Temp {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!(
                "solstone-coordinator-test-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// A writer in another process waiting for the entity trust lock gets it
    /// while the catch-up still has segments to walk.
    #[cfg(feature = "full-tests")]
    #[test]
    fn a_waiting_writer_gets_entity_trust_between_catch_up_segments() {
        let _test_lock = super::COORDINATOR_TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let temp = Temp::new();
        for minute in 0..12 {
            let segment = temp
                .path()
                .join(format!("chronicle/20260808/mic/12{minute:02}00_300"));
            fs::create_dir_all(segment.join("talents")).unwrap();
            fs::write(
                segment.join("talents/speaker_labels.json"),
                r#"{"labels": [], "skipped": true}"#,
            )
            .unwrap();
            fs::write(segment.join("audio.npz"), b"fake npz").unwrap();
        }
        crate::long_job::test_control::assert_a_waiter_gets_in(
            temp.path(),
            || {
                start_backfill(
                    temp.path(),
                    &StartBackfillRequest {
                        operation_id: Some("bfop-yield".to_owned()),
                        commit: true,
                        reattribute: false,
                        accumulation: false,
                        now_ms: 1,
                    },
                )
                .unwrap();
            },
            || {
                let status = backfill_status(temp.path(), "bfop-yield").unwrap().unwrap();
                status.status == BackfillStatusKind::ActiveRunning
            },
        );
    }

    #[test]
    fn start_and_status_synthesizes_active_then_completed() {
        let _test_lock = super::COORDINATOR_TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let temp = Temp::new();
        let segment_dir = temp.path().join("chronicle/20260808/named/mic/120000_300");
        fs::create_dir_all(segment_dir.join("talents")).unwrap();
        fs::write(
            segment_dir.join("talents/speaker_labels.json"),
            r#"{"labels": [], "skipped": true}"#,
        )
        .unwrap();

        let req = StartBackfillRequest {
            operation_id: Some("bfop_coord_test".to_owned()),
            commit: true,
            reattribute: false,
            accumulation: false,
            now_ms: 1,
        };

        let status = start_backfill(temp.path(), &req).unwrap();
        assert_eq!(status.operation_id, "bfop_coord_test");
        assert!(matches!(
            status.status,
            BackfillStatusKind::ActivePreparing
                | BackfillStatusKind::ActiveRunning
                | BackfillStatusKind::Done
        ));

        // Poll until done
        for _ in 0..1500 {
            std::thread::sleep(Duration::from_millis(20));
            if let Some(s) = backfill_status(temp.path(), "bfop_coord_test").unwrap()
                && s.status == BackfillStatusKind::Done
            {
                break;
            }
        }

        let final_status = backfill_status(temp.path(), "bfop_coord_test")
            .unwrap()
            .unwrap();
        assert_eq!(final_status.status, BackfillStatusKind::Done);
        assert!(final_status.done);
    }

    #[test]
    fn immutable_flags_mismatch_fails_loudly() {
        let _test_lock = super::COORDINATOR_TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let temp = Temp::new();
        let req1 = StartBackfillRequest {
            operation_id: Some("bfop_flags".to_owned()),
            commit: true,
            reattribute: false,
            accumulation: false,
            now_ms: 1,
        };
        start_backfill(temp.path(), &req1).unwrap();

        let req2 = StartBackfillRequest {
            operation_id: Some("bfop_flags".to_owned()),
            commit: false, // mismatch
            reattribute: false,
            accumulation: false,
            now_ms: 1,
        };
        assert!(matches!(
            start_backfill(temp.path(), &req2),
            Err(BackfillCoordinatorError::ImmutableFlagsMismatch { .. })
        ));
    }

    #[test]
    fn invalid_flags_accumulation_without_commit_rejected() {
        let _test_lock = super::COORDINATOR_TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let temp = Temp::new();
        let req = StartBackfillRequest {
            operation_id: Some("bfop_invalid_flags".to_owned()),
            commit: false,
            reattribute: false,
            accumulation: true,
            now_ms: 1,
        };
        assert!(matches!(
            start_backfill(temp.path(), &req),
            Err(BackfillCoordinatorError::InvalidFlags(_))
        ));
    }

    #[test]
    fn mint_operation_id_format() {
        let id = mint_operation_id();
        assert!(id.starts_with("bfop-"));
        assert_eq!(id.len(), 5 + 32);
        assert!(
            id[5..]
                .chars()
                .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
        );
    }

    #[test]
    fn barrier_overlapping_same_id_same_flags_single_owner() {
        let _test_lock = super::COORDINATOR_TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        use std::sync::{Arc, Barrier};

        let temp = Arc::new(Temp::new());
        let barrier = Arc::new(Barrier::new(2));
        let mut handles = Vec::new();

        for _ in 0..2 {
            let t = Arc::clone(&temp);
            let b = Arc::clone(&barrier);
            handles.push(std::thread::spawn(move || {
                b.wait();
                start_backfill(
                    t.path(),
                    &StartBackfillRequest {
                        operation_id: Some("bfop-barrier".to_owned()),
                        commit: true,
                        reattribute: false,
                        accumulation: false,
                        now_ms: 1,
                    },
                )
            }));
        }

        let mut results = Vec::new();
        for h in handles {
            results.push(h.join().unwrap().unwrap());
        }

        assert_eq!(results[0].operation_id, "bfop-barrier");
        assert_eq!(results[1].operation_id, "bfop-barrier");

        // Exactly 1 accepted event in ledger
        let ledger = backfill_operations_path(temp.path());
        let rows = load_backfill_operations(&ledger).unwrap();
        let accepted_count = rows
            .iter()
            .filter(|r| matches!(r.payload, BackfillOperationPayload::Accepted { .. }))
            .count();
        assert_eq!(accepted_count, 1);

        // Wait until done
        for _ in 0..50 {
            std::thread::sleep(Duration::from_millis(20));
            if let Some(s) = backfill_status(temp.path(), "bfop-barrier").unwrap()
                && s.status == BackfillStatusKind::Done
            {
                break;
            }
        }
        let final_status = backfill_status(temp.path(), "bfop-barrier")
            .unwrap()
            .unwrap();
        assert_eq!(final_status.status, BackfillStatusKind::Done);
    }

    #[test]
    fn immutable_flags_each_changed_individually_and_completed_id_reuse() {
        let _test_lock = super::COORDINATOR_TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let temp = Temp::new();
        let op_id = "bfop-immutable-test";
        let req = StartBackfillRequest {
            operation_id: Some(op_id.to_owned()),
            commit: true,
            reattribute: false,
            accumulation: false,
            now_ms: 1,
        };
        start_backfill(temp.path(), &req).unwrap();

        // Wait until done
        for _ in 0..50 {
            std::thread::sleep(Duration::from_millis(20));
            if let Some(s) = backfill_status(temp.path(), op_id).unwrap()
                && s.status == BackfillStatusKind::Done
            {
                break;
            }
        }

        let ledger = backfill_operations_path(temp.path());
        let bytes_before = fs::read(&ledger).unwrap();

        // 1. Commit changed
        let req_commit = StartBackfillRequest {
            operation_id: Some(op_id.to_owned()),
            commit: false,
            reattribute: false,
            accumulation: false,
            now_ms: 1,
        };
        assert!(matches!(
            start_backfill(temp.path(), &req_commit),
            Err(BackfillCoordinatorError::ImmutableFlagsMismatch { .. })
        ));
        assert_eq!(fs::read(&ledger).unwrap(), bytes_before);

        // 2. Reattribute changed
        let req_reattr = StartBackfillRequest {
            operation_id: Some(op_id.to_owned()),
            commit: true,
            reattribute: true,
            accumulation: false,
            now_ms: 1,
        };
        assert!(matches!(
            start_backfill(temp.path(), &req_reattr),
            Err(BackfillCoordinatorError::ImmutableFlagsMismatch { .. })
        ));
        assert_eq!(fs::read(&ledger).unwrap(), bytes_before);

        // 3. Accumulation changed
        let req_accum = StartBackfillRequest {
            operation_id: Some(op_id.to_owned()),
            commit: true,
            reattribute: false,
            accumulation: true,
            now_ms: 1,
        };
        assert!(matches!(
            start_backfill(temp.path(), &req_accum),
            Err(BackfillCoordinatorError::ImmutableFlagsMismatch { .. })
        ));
        assert_eq!(fs::read(&ledger).unwrap(), bytes_before);

        // Completed ID + same flags returns done without new rows or tokens
        let reuse_status = start_backfill(temp.path(), &req).unwrap();
        assert_eq!(reuse_status.status, BackfillStatusKind::Done);
        assert_eq!(fs::read(&ledger).unwrap(), bytes_before);
    }

    #[test]
    fn distinct_canonical_journal_roots_same_id_flags_independent() {
        let _test_lock = super::COORDINATOR_TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let temp1 = Temp::new();
        let temp2 = Temp::new();
        let op_id = "bfop-multi-root";

        let req = StartBackfillRequest {
            operation_id: Some(op_id.to_owned()),
            commit: true,
            reattribute: false,
            accumulation: false,
            now_ms: 1,
        };

        let s1 = start_backfill(temp1.path(), &req).unwrap();
        let s2 = start_backfill(temp2.path(), &req).unwrap();
        assert_eq!(s1.operation_id, op_id);
        assert_eq!(s2.operation_id, op_id);

        for _ in 0..50 {
            std::thread::sleep(Duration::from_millis(20));
            if let Some(s) = backfill_status(temp1.path(), op_id).unwrap()
                && s.status == BackfillStatusKind::Done
            {
                break;
            }
        }

        let f1 = backfill_status(temp1.path(), op_id).unwrap().unwrap();
        assert_eq!(f1.status, BackfillStatusKind::Done);

        // temp2 completes independently
        for _ in 0..50 {
            std::thread::sleep(Duration::from_millis(20));
            if let Some(s) = backfill_status(temp2.path(), op_id).unwrap()
                && s.status == BackfillStatusKind::Done
            {
                break;
            }
        }
        let f2 = backfill_status(temp2.path(), op_id).unwrap().unwrap();
        assert_eq!(f2.status, BackfillStatusKind::Done);
    }

    #[test]
    fn different_id_loses_execution_lock_inactive_accepted_and_resume() {
        let _test_lock = super::COORDINATOR_TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let temp = Temp::new();
        let op_id = "bfop-lock-loss";

        // Hold execution lock externally
        let lock_target = temp.path().join("health/locks/speaker-backfill");
        fs::create_dir_all(lock_target.parent().unwrap()).unwrap();
        let lock_guard = hold_lock(
            &lock_target,
            LockOptions {
                timeout: Duration::ZERO,
                ..Default::default()
            },
        )
        .unwrap();

        let req = StartBackfillRequest {
            operation_id: Some(op_id.to_owned()),
            commit: true,
            reattribute: false,
            accumulation: false,
            now_ms: 1,
        };
        let started = start_backfill(temp.path(), &req).unwrap();
        assert_eq!(started.operation_id, op_id);

        // Wait a little for attempt thread to fail to acquire execution lock and exit
        std::thread::sleep(Duration::from_millis(50));

        let s = backfill_status(temp.path(), op_id).unwrap().unwrap();
        assert_eq!(s.status, BackfillStatusKind::InactiveAccepted);
        assert_eq!(s.latest_generation, None);

        // Drop execution lock and resume
        drop(lock_guard);
        let resumed = resume_backfill(temp.path(), op_id, 2).unwrap();
        assert_eq!(resumed.operation_id, op_id);

        for _ in 0..50 {
            std::thread::sleep(Duration::from_millis(20));
            if let Some(s) = backfill_status(temp.path(), op_id).unwrap()
                && s.status == BackfillStatusKind::Done
            {
                break;
            }
        }
        let final_status = backfill_status(temp.path(), op_id).unwrap().unwrap();
        assert_eq!(final_status.status, BackfillStatusKind::Done);
        assert_eq!(final_status.latest_generation, Some(1));
    }

    #[test]
    fn process_death_after_accepted_before_generation_resumes_cleanly() {
        let _test_lock = super::COORDINATOR_TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let temp = Temp::new();
        let op_id = "bfop-death-sim";
        let admitted = JournalRoot::open(temp.path()).unwrap();

        // A process that died right after accepting: the accepted event is in
        // the ledger, and no worker was ever spawned. Writing it directly makes
        // that state exact; calling start_backfill would race its own worker.
        let ledger_path = backfill_operations_path(admitted.canonical_path());
        fs::create_dir_all(ledger_path.parent().unwrap()).unwrap();
        append_backfill_event(
            &ledger_path,
            &BackfillOperationEvent {
                schema_version: BACKFILL_OPERATION_SCHEMA_VERSION,
                event_id: format!("{op_id}:accepted"),
                operation_id: op_id.to_owned(),
                ts: solstone_core_time::utc_rfc3339(Timestamp::now()),
                payload: BackfillOperationPayload::Accepted {
                    commit: true,
                    reattribute: false,
                    accumulation: false,
                },
            },
        )
        .unwrap();

        let s = backfill_status(temp.path(), op_id).unwrap().unwrap();
        assert_eq!(s.status, BackfillStatusKind::InactiveAccepted);

        // Resume creates attempt and completes
        let _ = resume_backfill(temp.path(), op_id, 2);
        for _ in 0..50 {
            std::thread::sleep(Duration::from_millis(20));
            if let Some(s) = backfill_status(temp.path(), op_id).unwrap()
                && s.status == BackfillStatusKind::Done
            {
                break;
            }
        }
        let final_status = backfill_status(temp.path(), op_id).unwrap().unwrap();
        assert_eq!(final_status.status, BackfillStatusKind::Done);
    }

    fn wait_until_done(root: &Path, operation_id: &str) {
        for _ in 0..250 {
            let status = backfill_status(root, operation_id).unwrap().unwrap();
            if status.status == BackfillStatusKind::Done {
                // Its last row is written just before it lets the next job run.
                let running = root.join("health/locks/speaker-backfill");
                drop(hold_lock(running, LockOptions::default()).unwrap());
                return;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        panic!("{operation_id} did not finish");
    }

    /// The log's last line can be cut short, inside a character or not, or
    /// only lack its newline. None of those stops a job. A damaged line before
    /// it does.
    #[test]
    fn a_log_with_a_damaged_line_still_starts_resumes_and_answers() {
        let _test_lock = super::COORDINATOR_TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let accepted = r#"{"schema_version":3,"event_id":"bfop-1:accepted","operation_id":"bfop-1","event_kind":"accepted","ts":"2026-08-08T00:00:00Z","commit":true,"reattribute":false,"accumulation":false}"#;
        let failed = r#"{"schema_version":3,"event_id":"bfop-1:fail-1","operation_id":"bfop-1","event_kind":"attempt_failed","ts":"2026-08-08T00:00:01Z","generation":1,"stage":"scan","detail":"é"}"#;
        let request = |operation_id: &str| StartBackfillRequest {
            operation_id: Some(operation_id.to_owned()),
            commit: true,
            reattribute: false,
            accumulation: false,
            now_ms: 1,
        };
        let inside_a_character = failed.find('é').unwrap() + 1;
        let whole = format!("{accepted}\n").into_bytes();
        let split = &failed.as_bytes()[..inside_a_character];
        for (what, log, generation) in [
            ("cut", [&whole, &failed.as_bytes()[..20]].concat(), None),
            ("cut inside a character", [&whole, split].concat(), None),
            ("no newline", [&whole, failed.as_bytes()].concat(), Some(1)),
        ] {
            for is_resume in [true, false] {
                let temp = Temp::new();
                let ledger = backfill_operations_path(temp.path());
                fs::create_dir_all(ledger.parent().unwrap()).unwrap();
                fs::write(&ledger, &log).unwrap();
                let status = backfill_status(temp.path(), "bfop-1").unwrap().unwrap();
                assert_eq!(status.latest_generation, generation, "{what}");
                assert_eq!(fs::read(&ledger).unwrap(), log, "{what}: status wrote");

                let operation_id = if is_resume { "bfop-1" } else { "bfop-2" };
                if is_resume {
                    resume_backfill(temp.path(), operation_id, 1).unwrap();
                } else {
                    start_backfill(temp.path(), &request(operation_id)).unwrap();
                }
                wait_until_done(temp.path(), operation_id);
                let kept = load_backfill_operations(&ledger)
                    .unwrap()
                    .iter()
                    .any(|row| row.event_id == "bfop-1:fail-1");
                assert_eq!(kept, generation.is_some(), "{what}");
            }
        }

        let temp = Temp::new();
        let ledger = backfill_operations_path(temp.path());
        fs::create_dir_all(ledger.parent().unwrap()).unwrap();
        let log = [split, b"\n", &whole].concat();
        fs::write(&ledger, &log).unwrap();
        assert!(backfill_status(temp.path(), "bfop-1").is_err());
        assert!(resume_backfill(temp.path(), "bfop-1", 1).is_err());
        assert!(start_backfill(temp.path(), &request("bfop-2")).is_err());
        assert_eq!(fs::read(&ledger).unwrap(), log);
    }

    /// Rows of every version and kind, as saved before.
    #[test]
    fn an_older_log_loads_and_its_operations_resume() {
        let _test_lock = super::COORDINATOR_TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let log = r#"{"schema_version":1,"event_id":"bfop-a:prepared","operation_id":"bfop-a","event_kind":"prepared","ts":"2026-08-08T00:00:00Z","started_at":"2026-08-08T00:00:00Z","reattribute":false,"total_count":2,"segments":[{"day":"20260808","stream":"mic","segment_key":"120000_300"},{"day":"20260808","stream":"mic","segment_key":"120500_300"}]}
{"schema_version":1,"event_id":"bfop-a:cp1","operation_id":"bfop-a","event_kind":"checkpoint","ts":"2026-08-08T00:00:01Z","day":"20260808","stream":"mic","segment_key":"120000_300","outcome":"processed"}
{"schema_version":3,"event_id":"bfop-b:accepted","operation_id":"bfop-b","event_kind":"accepted","ts":"2026-08-08T00:00:00Z","commit":true,"reattribute":false,"accumulation":false}
{"schema_version":3,"event_id":"bfop-b:attempt-1:start","operation_id":"bfop-b","event_kind":"attempt_started","ts":"2026-08-08T00:00:00Z","generation":1}
{"schema_version":3,"event_id":"bfop-b:attempt-1:prep","operation_id":"bfop-b","event_kind":"prepared","ts":"2026-08-08T00:00:00Z","started_at":"2026-08-08T00:00:00Z","reattribute":false,"total_count":2,"segments":[{"day":"20260808","stream_layout":"named","stream":"mic","segment_key":"120000_300"},{"day":"20260808","stream_layout":"named","stream":"mic","segment_key":"120500_300"}],"total_scanned":2,"selected":2,"protected_skipped":0}
{"schema_version":3,"event_id":"bfop-b:batch-1:1","operation_id":"bfop-b","event_kind":"checkpoint_batch","ts":"2026-08-08T00:00:01Z","generation":1,"results":[{"segment":{"day":"20260808","stream_layout":"named","stream":"mic","segment_key":"120000_300"},"outcome":"processed"}]}
{"schema_version":3,"event_id":"bfop-b:fail-1","operation_id":"bfop-b","event_kind":"attempt_failed","ts":"2026-08-08T00:00:02Z","generation":1,"stage":"panic","detail":"attempt panicked during execution"}
{"schema_version":3,"event_id":"bfop-c:accepted","operation_id":"bfop-c","event_kind":"accepted","ts":"2026-08-08T00:00:00Z","commit":false,"reattribute":false,"accumulation":false}
{"schema_version":3,"event_id":"bfop-c:completed","operation_id":"bfop-c","event_kind":"completed","ts":"2026-08-08T00:00:03Z","completed_at":"2026-08-08T00:00:03Z"}
"#;
        let temp = Temp::new();
        let ledger = backfill_operations_path(temp.path());
        fs::create_dir_all(ledger.parent().unwrap()).unwrap();
        fs::write(&ledger, log).unwrap();
        for (operation_id, left) in [("bfop-a", 1), ("bfop-b", 1)] {
            let status = backfill_status(temp.path(), operation_id).unwrap().unwrap();
            assert_eq!(status.pending_count, left);
            resume_backfill(temp.path(), operation_id, 1).unwrap();
            wait_until_done(temp.path(), operation_id);
        }
        let done = backfill_status(temp.path(), "bfop-c").unwrap().unwrap();
        assert_eq!(done.status, BackfillStatusKind::Done);
        assert!(fs::read_to_string(&ledger).unwrap().starts_with(log));
    }

    #[test]
    fn attempt_failed_then_progress_then_token_drop_reports_inactive_interrupted() {
        let _test_lock = super::COORDINATOR_TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let temp = Temp::new();
        let op_id = "bfop-progress-test";
        let ledger = backfill_operations_path(temp.path());
        fs::create_dir_all(ledger.parent().unwrap()).unwrap();

        // Generation 1 fails
        append_backfill_event(
            &ledger,
            &BackfillOperationEvent {
                schema_version: BACKFILL_OPERATION_SCHEMA_VERSION,
                event_id: format!("{op_id}:accepted"),
                operation_id: op_id.to_owned(),
                ts: "2026-08-08T00:00:00Z".to_owned(),
                payload: BackfillOperationPayload::Accepted {
                    commit: true,
                    reattribute: false,
                    accumulation: false,
                },
            },
        )
        .unwrap();
        append_backfill_event(
            &ledger,
            &BackfillOperationEvent {
                schema_version: BACKFILL_OPERATION_SCHEMA_VERSION,
                event_id: format!("{op_id}:att-1"),
                operation_id: op_id.to_owned(),
                ts: "2026-08-08T00:00:01Z".to_owned(),
                payload: BackfillOperationPayload::AttemptStarted { generation: 1 },
            },
        )
        .unwrap();
        append_backfill_event(
            &ledger,
            &BackfillOperationEvent {
                schema_version: BACKFILL_OPERATION_SCHEMA_VERSION,
                event_id: format!("{op_id}:fail-1"),
                operation_id: op_id.to_owned(),
                ts: "2026-08-08T00:00:02Z".to_owned(),
                payload: BackfillOperationPayload::AttemptFailed {
                    generation: 1,
                    stage: BackfillFailureStage::Scan,
                    detail: "transient scan failure".to_owned(),
                },
            },
        )
        .unwrap();

        // Generation 2 starts and makes progress on 1 of 2 segments
        append_backfill_event(
            &ledger,
            &BackfillOperationEvent {
                schema_version: BACKFILL_OPERATION_SCHEMA_VERSION,
                event_id: format!("{op_id}:att-2"),
                operation_id: op_id.to_owned(),
                ts: "2026-08-08T00:00:03Z".to_owned(),
                payload: BackfillOperationPayload::AttemptStarted { generation: 2 },
            },
        )
        .unwrap();
        let seg1 = BackfillSegmentKey {
            day: "20260808".to_owned(),
            stream_layout: SegmentLayout::Named,
            stream: "mic".to_owned(),
            segment_key: "120000_300".to_owned(),
        };
        let seg2 = BackfillSegmentKey {
            day: "20260808".to_owned(),
            stream_layout: SegmentLayout::Named,
            stream: "mic".to_owned(),
            segment_key: "120500_300".to_owned(),
        };
        append_backfill_event(
            &ledger,
            &BackfillOperationEvent {
                schema_version: BACKFILL_OPERATION_SCHEMA_VERSION,
                event_id: format!("{op_id}:prep-2"),
                operation_id: op_id.to_owned(),
                ts: "2026-08-08T00:00:04Z".to_owned(),
                payload: BackfillOperationPayload::Prepared {
                    started_at: "2026-08-08T00:00:04Z".to_owned(),
                    reattribute: false,
                    total_count: 2,
                    segments: vec![seg1.clone(), seg2.clone()],
                    total_scanned: 2,
                    selected: 2,
                    protected_skipped: 0,
                },
            },
        )
        .unwrap();
        append_backfill_event(
            &ledger,
            &BackfillOperationEvent {
                schema_version: BACKFILL_OPERATION_SCHEMA_VERSION,
                event_id: format!("{op_id}:batch-2:1"),
                operation_id: op_id.to_owned(),
                ts: "2026-08-08T00:00:05Z".to_owned(),
                payload: BackfillOperationPayload::CheckpointBatch {
                    generation: 2,
                    results: vec![BackfillCheckpointResult {
                        segment: seg1,
                        outcome: BackfillCheckpointOutcome::Processed,
                        error_detail: None,
                    }],
                },
            },
        )
        .unwrap();

        // Check status without active token
        let s = backfill_status(temp.path(), op_id).unwrap().unwrap();
        assert_eq!(s.status, BackfillStatusKind::InactiveInterrupted);
        assert_eq!(s.latest_generation, Some(2));
        assert_eq!(s.completed_count, 1);
        assert_eq!(s.pending_count, 1);
        assert_eq!(s.failure_stage, Some(BackfillFailureStage::Scan));
        assert!(s.failure_detail.is_some());
    }

    #[test]
    fn injected_failures_scan_executor_panic_produce_distinct_details_and_stages() {
        let _test_lock = super::COORDINATOR_TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let temp = Temp::new();

        // 1. Scan failure
        {
            let mut hooks = TEST_HOOKS.lock().unwrap_or_else(|e| e.into_inner());
            hooks.inject_scan_failure = Some("injected_scan_err_xyz".to_owned());
        }
        let s_scan = start_backfill(
            temp.path(),
            &StartBackfillRequest {
                operation_id: Some("bfop-inj-scan".to_owned()),
                commit: true,
                reattribute: false,
                accumulation: false,
                now_ms: 1,
            },
        )
        .unwrap();
        assert_eq!(s_scan.operation_id, "bfop-inj-scan");

        for _ in 0..50 {
            std::thread::sleep(Duration::from_millis(20));
            if let Some(s) = backfill_status(temp.path(), "bfop-inj-scan").unwrap()
                && s.status == BackfillStatusKind::AttemptFailed
            {
                break;
            }
        }
        let status_scan = backfill_status(temp.path(), "bfop-inj-scan")
            .unwrap()
            .unwrap();
        assert_eq!(status_scan.status, BackfillStatusKind::AttemptFailed);
        assert_eq!(status_scan.failure_stage, Some(BackfillFailureStage::Scan));
        let detail_scan = status_scan.failure_detail.clone().unwrap_or_default();
        assert!(!detail_scan.is_empty());

        // Reset hooks
        {
            let mut hooks = TEST_HOOKS.lock().unwrap_or_else(|e| e.into_inner());
            hooks.inject_scan_failure = None;
        }

        // 2. Executor failure
        {
            let mut hooks = TEST_HOOKS.lock().unwrap_or_else(|e| e.into_inner());
            hooks.inject_executor_failure = Some("injected_executor_err_abc".to_owned());
        }
        let _ = start_backfill(
            temp.path(),
            &StartBackfillRequest {
                operation_id: Some("bfop-inj-exec".to_owned()),
                commit: true,
                reattribute: false,
                accumulation: false,
                now_ms: 1,
            },
        )
        .unwrap();

        for _ in 0..50 {
            std::thread::sleep(Duration::from_millis(20));
            if let Some(s) = backfill_status(temp.path(), "bfop-inj-exec").unwrap()
                && s.status == BackfillStatusKind::AttemptFailed
            {
                break;
            }
        }
        let status_exec = backfill_status(temp.path(), "bfop-inj-exec")
            .unwrap()
            .unwrap();
        assert_eq!(status_exec.status, BackfillStatusKind::AttemptFailed);
        assert_eq!(
            status_exec.failure_stage,
            Some(BackfillFailureStage::Executor)
        );
        let detail_exec = status_exec.failure_detail.clone().unwrap_or_default();
        assert!(!detail_exec.is_empty());

        // Reset hooks
        {
            let mut hooks = TEST_HOOKS.lock().unwrap_or_else(|e| e.into_inner());
            hooks.inject_executor_failure = None;
        }

        // 3. Panic
        {
            let mut hooks = TEST_HOOKS.lock().unwrap_or_else(|e| e.into_inner());
            hooks.inject_panic = true;
        }
        let _ = start_backfill(
            temp.path(),
            &StartBackfillRequest {
                operation_id: Some("bfop-inj-panic".to_owned()),
                commit: true,
                reattribute: false,
                accumulation: false,
                now_ms: 1,
            },
        )
        .unwrap();

        for _ in 0..50 {
            std::thread::sleep(Duration::from_millis(20));
            if let Some(s) = backfill_status(temp.path(), "bfop-inj-panic").unwrap()
                && s.status == BackfillStatusKind::AttemptFailed
            {
                break;
            }
        }
        let status_panic = backfill_status(temp.path(), "bfop-inj-panic")
            .unwrap()
            .unwrap();
        assert_eq!(status_panic.status, BackfillStatusKind::AttemptFailed);
        assert_eq!(
            status_panic.failure_stage,
            Some(BackfillFailureStage::Panic)
        );
        let detail_panic = status_panic.failure_detail.clone().unwrap_or_default();
        assert!(!detail_panic.is_empty());

        // Reset hooks
        {
            let mut hooks = TEST_HOOKS.lock().unwrap_or_else(|e| e.into_inner());
            hooks.inject_panic = false;
        }

        // Assert all 3 details are distinct
        assert_ne!(detail_scan, detail_exec);
        assert_ne!(detail_exec, detail_panic);
        assert_ne!(detail_scan, detail_panic);
    }
}

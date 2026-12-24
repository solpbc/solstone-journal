// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Callable planned offload through the route's original operation ownership.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;

use jiff::{Timestamp, tz::Offset};
use solstone_core_backup::archive_admission::ArchiveConfiguration;
use solstone_core_journal_io::JournalRoot;
use solstone_core_offload::run::OFFLOAD_STALL_ARCHIVE_FAILED;
use solstone_core_offload::run_record::{RunEnd, record_earlier_runs};

use crate::archive_worker::offload::PlannedRun;
use crate::{BackupWebDeps, archive_worker, operation};
use solstone_core_backup_runtime::ArchiveError;

/// The current run's disposition; stored previous success is not consulted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlannedOffloadDisposition {
    Skipped,
    Completed,
    Refused,
    Failed,
    Held,
}

/// Keeps the operation domain, including any original unresolved native owners.
/// Borrowed report fields cannot release that custody or complete an operation.
#[must_use = "retain the whole offload outcome through its receiving boundary"]
pub struct PlannedOffloadOutcome {
    disposition: PlannedOffloadDisposition,
    generation: Option<u64>,
    reason: Option<&'static str>,
    operation: Option<operation::Operation>,
    _operations: operation::SharedOperationSlot,
    _root: Arc<JournalRoot>,
}

impl PlannedOffloadOutcome {
    pub fn disposition(&self) -> PlannedOffloadDisposition {
        self.disposition
    }

    pub fn exit_code(&self) -> i32 {
        i32::from(!matches!(
            self.disposition,
            PlannedOffloadDisposition::Skipped | PlannedOffloadDisposition::Completed
        ))
    }

    pub fn generation(&self) -> Option<u64> {
        self.generation
    }

    pub fn reason(&self) -> Option<&str> {
        if let Some(reason) = self.reason {
            return Some(reason);
        }
        self.operation
            .as_ref()
            .and_then(|operation| operation.reason_code.as_deref())
    }

    pub fn report(&self) -> Option<&serde_json::Value> {
        self.operation
            .as_ref()
            .and_then(|operation| operation.report.as_ref())
    }
}

/// Run the maintained planner and owned creator synchronously. The supplied
/// checkpoint belongs to this one task; Stop remains the enclosing route lifetime.
/// Mobile admission stays closed until its native archive implementation is installed.
pub fn run_planned_offload(
    root: Arc<JournalRoot>,
    deps: &BackupWebDeps,
    checkpoint: Arc<dyn Fn() -> Result<(), String> + Send + Sync>,
) -> PlannedOffloadOutcome {
    let outcome = |disposition, reason| PlannedOffloadOutcome {
        disposition,
        generation: None,
        reason,
        operation: None,
        _operations: Arc::clone(&deps.operations),
        _root: Arc::clone(&root),
    };
    if checkpoint().is_err() {
        return outcome(PlannedOffloadDisposition::Refused, Some("task_cancelled"));
    }
    if root.canonical_path() != deps.journal_root || root.revalidate_canonical_binding().is_err() {
        return outcome(
            PlannedOffloadDisposition::Refused,
            Some("journal_binding_changed"),
        );
    }
    if operation::lock_for_begin(&deps.operations).is_err() {
        return outcome(
            PlannedOffloadDisposition::Refused,
            Some("operation_admission_refused"),
        );
    }
    // Nothing writes settings between a run's reading of them and its return.
    let journal = root.canonical_path();
    let record = |planned: PlannedRun| {
        planned
            .record
            .write(journal, || deps.clock.now_unix(), planned.end);
    };
    record_earlier_runs(journal);
    if let Ok(configuration) = ArchiveConfiguration::capture(&root)
        && (!configuration.offload_enabled() || configuration.paused())
    {
        if checkpoint().is_err()
            || configuration.revalidate(&root).is_err()
            || operation::lock_for_begin(&deps.operations).is_err()
        {
            return outcome(
                PlannedOffloadDisposition::Refused,
                Some("admission_changed"),
            );
        }
        return outcome(
            PlannedOffloadDisposition::Skipped,
            Some(if configuration.paused() {
                "backup_paused"
            } else {
                "offload_off"
            }),
        );
    }
    #[cfg(target_os = "ios")]
    if deps
        .runner
        .ios_journal_root()
        .is_none_or(|retained| !Arc::ptr_eq(&root, retained))
    {
        return outcome(
            PlannedOffloadDisposition::Refused,
            Some("journal_binding_changed"),
        );
    }
    // This is static tool selection. The original worker still owns repository,
    // credential, source, budget and actual executor admission.
    let tools = match crate::resolve_tools(deps) {
        Ok(restic) => restic,
        Err(_) => {
            let mut planned = PlannedRun {
                end: RunEnd::Stalled(OFFLOAD_STALL_ARCHIVE_FAILED),
                ..PlannedRun::default()
            };
            planned.record.refused(ArchiveError::ToolUnavailable, None);
            record(planned);
            return outcome(
                PlannedOffloadDisposition::Refused,
                Some("archive_tools_unavailable"),
            );
        }
    };
    let begin = match archive_worker::begin_owned_for_task(
        &deps.operations,
        "offload",
        Arc::clone(&root),
        Arc::clone(&deps.clock),
        checkpoint,
    ) {
        Ok(begin) => begin,
        Err(_) => {
            return outcome(
                PlannedOffloadDisposition::Refused,
                Some("operation_admission_refused"),
            );
        }
    };
    let generation = begin.generation();
    // The reservation excludes predecessors. This receiver guard also excludes
    // a successor after handoff, until this run has captured its own result.
    let _receiver =
        match operation::admit_write(&deps.operations, operation::AdmitWrite::DuringOperation) {
            Ok(receiver) => receiver,
            Err(_) => {
                begin.cancel_before_preparation(&deps.operations);
                return outcome(
                    PlannedOffloadDisposition::Refused,
                    Some("operation_admission_refused"),
                );
            }
        };
    let Ok(at) = Timestamp::new(deps.clock.now_unix(), 0) else {
        begin.cancel_before_preparation(&deps.operations);
        let mut result = outcome(
            PlannedOffloadDisposition::Refused,
            Some("timestamp_invalid"),
        );
        result.generation = Some(generation);
        return result;
    };
    let returned = catch_unwind(AssertUnwindSafe(|| {
        archive_worker::offload::create_planned(
            &deps.operations,
            begin,
            solstone_core_time::at_offset(at, Offset::UTC),
            tools.restic.invocation(),
        )
    }));
    let mut result = outcome(PlannedOffloadDisposition::Held, None);
    result.generation = Some(generation);
    let unwound = returned.is_err();
    if root.revalidate_canonical_binding().is_ok() {
        record(returned.unwrap_or_default());
    }
    if unwound {
        result.reason = Some("worker_unwound");
        return result;
    }
    if let Ok(state) = deps.operations.lock()
        && let Some(current) = state.current.as_ref()
        && current.generation == generation
    {
        result.operation = Some(current.view.clone());
        if !state.archive.is_busy() && !current.worker_active {
            result.disposition = if current.view.phase == "done" {
                PlannedOffloadDisposition::Completed
            } else {
                PlannedOffloadDisposition::Failed
            };
        }
    }
    if root.revalidate_canonical_binding().is_err() {
        result.disposition = PlannedOffloadDisposition::Refused;
        result.reason = Some("journal_binding_changed");
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use solstone_core_offload::run::OFFLOAD_STALL_BACKUP_NOT_READY;
    use std::fs;
    use std::sync::atomic::{AtomicBool, Ordering};

    fn root() -> (tempfile::TempDir, Arc<JournalRoot>, BackupWebDeps) {
        let directory = tempfile::tempdir().unwrap();
        fs::create_dir(directory.path().join("config")).unwrap();
        fs::write(
            directory.path().join("config/journal.json"),
            r#"{"backup":{"enabled":true,"mode":"byo","offload":{"enabled":false}}}"#,
        )
        .unwrap();
        let root = Arc::new(JournalRoot::open(directory.path()).unwrap());
        let mut deps = BackupWebDeps::new(root.canonical_path().to_path_buf());
        deps.executable = "/must-not-resolve/offload-disabled".into();
        (directory, root, deps)
    }

    #[test]
    fn disabled_offload_skips_without_tool_selection_or_generation() {
        let (_directory, root, deps) = root();
        let result = run_planned_offload(root, &deps, Arc::new(|| Ok(())));
        assert_eq!(result.disposition(), PlannedOffloadDisposition::Skipped);
        assert_eq!(result.reason(), Some("offload_off"));
        assert_eq!(result.exit_code(), 0);
        assert_eq!(result.generation(), None);
        assert!(deps.operations.lock().unwrap().current.is_none());
    }

    #[test]
    fn a_phone_run_records_earlier_runs_and_why_it_stopped() {
        use solstone_core_offload::ledger::v1_sample::append_v1_archive;
        use solstone_core_retention::archive_catalog::OffloadFile;
        // The stand-in tools are a Unix payload.
        for (enabled, tools) in [(false, false), (true, false), (true, cfg!(unix))] {
            let (directory, root, mut deps) = root();
            let payload = tempfile::tempdir().unwrap();
            if tools {
                crate::test_support::write_ready_restic(payload.path());
                deps.executable = payload.path().join("bin/solstone");
            }
            let settings = directory.path().join("config/journal.json");
            fs::write(
                &settings,
                serde_json::json!({"backup":{"enabled":true, "mode":"byo",
                    "offload":{"enabled":enabled, "budget_bytes":1, "floor_bytes":1}}})
                .to_string(),
            )
            .unwrap();
            append_v1_archive(
                directory.path(),
                "20260101",
                "_default",
                "010000_001",
                "snapshot",
                &[OffloadFile {
                    name: "clip.webm".into(),
                    bytes: 3,
                    sha256: "a".repeat(64),
                }],
                7,
            )
            .unwrap();
            let before = fs::read(&settings).unwrap();
            let stopped = Arc::new(|| Err("task stopped".into()));
            drop(run_planned_offload(Arc::clone(&root), &deps, stopped));
            assert_eq!(fs::read(&settings).unwrap(), before);
            let result = run_planned_offload(root, &deps, Arc::new(|| Ok(())));
            let last =
                solstone_core_backup::get_backup_config(directory.path()).unwrap()["last_offload"]
                    .clone();
            assert_eq!(last["last_marked_time"], 7);
            if enabled {
                let (reason, stalled) = if tools {
                    (Some("failed"), OFFLOAD_STALL_BACKUP_NOT_READY)
                } else {
                    (
                        Some("archive_tools_unavailable"),
                        OFFLOAD_STALL_ARCHIVE_FAILED,
                    )
                };
                assert_eq!(result.reason(), reason);
                assert_eq!(last["status"], "stalled");
                assert_eq!(last["reason"], stalled);
                assert_ne!(last["time"], 7);
            } else {
                assert_eq!(result.reason(), Some("offload_off"));
                assert_eq!(last["status"], "ok");
                assert_eq!(last["time"], 7);
                assert_eq!(last["files_marked"], 1);
            }
        }
    }

    /// The refusal here is a tool's, so only the stop itself says it was stopped.
    #[test]
    #[cfg(unix)]
    fn a_phone_run_that_was_stopped_is_not_recorded_as_a_failed_one() {
        use std::sync::atomic::AtomicUsize;
        let run = |stop_at: usize| {
            let (directory, root, mut deps) = root();
            let payload = tempfile::tempdir().unwrap();
            crate::test_support::write_ready_restic(payload.path());
            deps.executable = payload.path().join("bin/solstone");
            fs::write(
                directory.path().join("config/journal.json"),
                serde_json::json!({"backup":{"enabled":true, "mode":"byo",
                    "offload":{"enabled":true, "budget_bytes":1, "floor_bytes":1}}})
                .to_string(),
            )
            .unwrap();
            let checks = Arc::new(AtomicUsize::new(0));
            let counted = Arc::clone(&checks);
            let task = Arc::new(move || {
                if counted.fetch_add(1, Ordering::AcqRel) + 1 >= stop_at {
                    return Err("task stopped".to_owned());
                }
                Ok(())
            });
            drop(run_planned_offload(root, &deps, task));
            let settings = solstone_core_backup::get_backup_config(directory.path()).unwrap();
            let status = settings["last_offload"]["status"].clone();
            (checks.load(Ordering::Acquire), status)
        };
        let (last_check, status) = run(usize::MAX);
        assert_eq!(status, "stalled");
        assert_eq!(run(last_check).1, serde_json::Value::Null);
    }

    #[test]
    fn cancelled_task_cannot_turn_a_skip_into_success_or_cancel_service() {
        let (_directory, root, deps) = root();
        let result = run_planned_offload(root, &deps, Arc::new(|| Err("task stopped".into())));
        assert_eq!(result.disposition(), PlannedOffloadDisposition::Refused);
        assert_ne!(result.exit_code(), 0);
        assert!(!deps.operations.lock().unwrap().cancellation.is_cancelled());
        assert!(deps.lifetime().admit_maintenance().is_ok());
    }

    #[test]
    fn stopped_service_refuses_even_an_otherwise_disabled_skip() {
        let (_directory, root, deps) = root();
        deps.lifetime().request_stop();
        let result = run_planned_offload(root, &deps, Arc::new(|| Ok(())));
        assert_eq!(result.disposition(), PlannedOffloadDisposition::Refused);
        assert_ne!(result.exit_code(), 0);
        assert_eq!(result.generation(), None);
    }

    #[test]
    fn changed_offload_configuration_cannot_complete_an_old_skip() {
        use std::sync::atomic::AtomicUsize;
        let (_directory, root, deps) = root();
        let calls = AtomicUsize::new(0);
        let config_path = root.canonical_path().join("config/journal.json");
        let checkpoint = Arc::new(move || {
            if calls.fetch_add(1, Ordering::AcqRel) == 1 {
                fs::write(
                    &config_path,
                    r#"{"backup":{"enabled":true,"mode":"byo","offload":{"enabled":true}}}"#,
                )
                .unwrap();
            }
            Ok(())
        });
        let result = run_planned_offload(root, &deps, checkpoint);
        assert_eq!(result.disposition(), PlannedOffloadDisposition::Refused);
        assert_eq!(result.generation(), None);
        assert!(deps.operations.lock().unwrap().current.is_none());
    }

    #[test]
    fn task_child_cancellation_leaves_service_and_successor_runnable() {
        let (_directory, root, deps) = root();
        let active = Arc::new(AtomicBool::new(true));
        let task_active = Arc::clone(&active);
        let begin = archive_worker::begin_owned_for_task(
            &deps.operations,
            "offload",
            Arc::clone(&root),
            Arc::clone(&deps.clock),
            Arc::new(move || {
                if task_active.load(Ordering::Acquire) {
                    Ok(())
                } else {
                    Err("task stopped".into())
                }
            }),
        )
        .unwrap();
        let child = deps
            .operations
            .lock()
            .unwrap()
            .current
            .as_ref()
            .unwrap()
            .archive_cancellation
            .as_ref()
            .unwrap()
            .clone();
        active.store(false, Ordering::Release);
        assert!(child.is_cancelled());
        assert!(!deps.operations.lock().unwrap().cancellation.is_cancelled());
        begin.cancel_before_preparation(&deps.operations);
        let next =
            archive_worker::begin_owned(&deps.operations, "offload", root, Arc::clone(&deps.clock))
                .unwrap();
        child.cancel();
        assert!(
            !deps
                .operations
                .lock()
                .unwrap()
                .current
                .as_ref()
                .unwrap()
                .archive_cancellation
                .as_ref()
                .unwrap()
                .is_cancelled()
        );
        next.cancel_before_preparation(&deps.operations);
    }

    #[test]
    fn maintenance_and_archive_admission_exclude_each_other_then_reopen() {
        let (_directory, root, deps) = root();
        let maintenance = deps.lifetime().admit_maintenance().unwrap();
        let other_maintenance = deps.lifetime().admit_maintenance().unwrap();
        assert!(
            archive_worker::begin_owned(
                &deps.operations,
                "offload",
                Arc::clone(&root),
                Arc::clone(&deps.clock)
            )
            .is_err()
        );
        drop(maintenance);
        assert!(
            archive_worker::begin_owned(
                &deps.operations,
                "offload",
                Arc::clone(&root),
                Arc::clone(&deps.clock)
            )
            .is_err()
        );
        drop(other_maintenance);
        let archive =
            archive_worker::begin_owned(&deps.operations, "offload", root, Arc::clone(&deps.clock))
                .unwrap();
        assert!(deps.lifetime().admit_maintenance().is_err());
        archive.cancel_before_preparation(&deps.operations);
        assert!(deps.lifetime().admit_maintenance().is_ok());
    }

    #[test]
    fn receiver_guard_excludes_successor_after_original_reservation_ends() {
        let (_directory, root, deps) = root();
        let begin = archive_worker::begin_owned(
            &deps.operations,
            "offload",
            Arc::clone(&root),
            Arc::clone(&deps.clock),
        )
        .unwrap();
        let receiver =
            operation::admit_write(&deps.operations, operation::AdmitWrite::DuringOperation)
                .unwrap();
        begin.cancel_before_preparation(&deps.operations);
        assert!(
            archive_worker::begin_owned(
                &deps.operations,
                "offload",
                Arc::clone(&root),
                Arc::clone(&deps.clock)
            )
            .is_err()
        );
        assert!(deps.lifetime().admit_maintenance().is_err());
        drop(receiver);
        let next =
            archive_worker::begin_owned(&deps.operations, "offload", root, Arc::clone(&deps.clock))
                .unwrap();
        next.cancel_before_preparation(&deps.operations);
    }

    #[test]
    fn service_stop_reaches_admitted_child_and_remains_closed() {
        let (_directory, root, deps) = root();
        let begin = archive_worker::begin_owned_for_task(
            &deps.operations,
            "offload",
            Arc::clone(&root),
            Arc::clone(&deps.clock),
            Arc::new(|| Ok(())),
        )
        .unwrap();
        let child = deps
            .operations
            .lock()
            .unwrap()
            .current
            .as_ref()
            .unwrap()
            .archive_cancellation
            .as_ref()
            .unwrap()
            .clone();
        deps.lifetime().request_stop();
        assert!(child.is_cancelled());
        begin.cancel_before_preparation(&deps.operations);
        assert!(deps.lifetime().admit_maintenance().is_err());
        assert!(
            archive_worker::begin_owned(&deps.operations, "offload", root, Arc::clone(&deps.clock))
                .is_err()
        );
    }
}

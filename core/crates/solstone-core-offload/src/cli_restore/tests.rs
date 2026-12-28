// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;

struct FixedClock;
impl Clock for FixedClock {
    fn now_unix(&self) -> i64 {
        1_760_000_000
    }
    fn iso_week(&self) -> u8 {
        41
    }
}

#[cfg(feature = "full-tests")]
thread_local! {
    /// Stands in for the installed backup tool, once.
    pub(crate) static RESTIC: std::cell::Cell<Option<std::path::PathBuf>> =
        const { std::cell::Cell::new(None) };
}

#[test]
fn whole_cli_restore_result_is_send_static() {
    fn closed<T: Send + 'static>() {}
    closed::<OwnedRestoreCliRun>();
}

#[test]
fn settlement_detail_retains_the_transaction_cause_and_actual_counts() {
    let source = std::io::Error::from(std::io::ErrorKind::PermissionDenied);
    for transaction in [None, Some("Repair(CatalogChanged)")] {
        let mut report = base("degraded", "restore_held", None);
        report.files_restored = 1;
        report.bytes_restored = 3;
        report.reason_detail = transaction.map(str::to_owned);
        let result = with_settlement_detail(
            report,
            RestoreFinishRefusal::Native {
                file: Some(0),
                reason: "unsettled_transaction",
                source: Some(&source),
                readback: None,
            },
        );
        assert_eq!(result.status, "degraded");
        assert_eq!(result.reason.as_deref(), Some("restore_held"));
        assert_eq!(result.files_restored, 1);
        assert_eq!(result.bytes_restored, 3);
        let detail = result.reason_detail.as_deref().unwrap();
        assert!(detail.contains("unsettled_transaction"));
        assert!(detail.contains("PermissionDenied"));
        if let Some(transaction) = transaction {
            assert!(detail.starts_with(transaction));
        }
    }
}

#[test]
fn a_missing_journal_starts_nothing() {
    let temp = tempfile::tempdir().unwrap();
    let missing = temp.path().join("missing-journal");
    let run = run_cli_restore(&missing, Arc::new(FixedClock), Some("20261009"));
    assert_eq!(run.settlement(), CliRestoreSettlement::NotStarted);
    assert_eq!(run.result().status, "refused");
    let expected = if cfg!(any(
        target_os = "linux",
        target_os = "macos",
        target_os = "windows"
    )) {
        "segment_identity"
    } else {
        "restore_held"
    };
    assert_eq!(run.result().reason.as_deref(), Some(expected));
    assert!(run.runtime().is_none());
    assert!(!run.completed());
    assert!(!missing.exists());
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
#[test]
fn nothing_offloaded_is_a_no_op_without_activity() {
    let journal = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(journal.path().join("chronicle")).unwrap();
    for day in [None, Some("20261009")] {
        let run = run_cli_restore(journal.path(), Arc::new(FixedClock), day);
        assert_eq!(run.settlement(), CliRestoreSettlement::NotStarted);
        assert_eq!(run.result().status, "no_op");
        assert_eq!(run.result().reason.as_deref(), Some("nothing_to_restore"));
        assert_eq!(
            run.result().scope,
            if day.is_some() { "day" } else { "all" }
        );
        assert!(!journal.path().join("backup-activity.lock").exists());
    }
}

#[cfg(feature = "full-tests")]
#[test]
fn cancelled_local_recovery_creates_no_activity_lock() {
    let temp = tempfile::tempdir().unwrap();
    std::fs::create_dir(temp.path().join("chronicle")).unwrap();
    std::fs::create_dir(temp.path().join(".tmp-offload-abandoned")).unwrap();
    let cancellation = ArchiveCancellation::new();
    cancellation.cancel();
    let run =
        run_cli_restore_with_cancellation(temp.path(), Arc::new(FixedClock), None, cancellation);
    assert_eq!(run.result().status, "refused");
    assert_eq!(run.result().reason.as_deref(), Some("restore_held"));
    assert_eq!(run.result().reason_detail.as_deref(), Some("cancelled"));
    assert!(!temp.path().join("backup-activity.lock").exists());
    assert!(temp.path().join(".tmp-offload-abandoned").is_dir());
}

#[cfg(feature = "full-tests")]
#[test]
fn no_work_receiver_retains_original_target_use_until_drop() {
    use solstone_core_journal_io::whole_journal_restore::{
        hold_target_for_restore, release_target_for_restore, wait_for_target_use_to_end,
    };
    use std::sync::mpsc;
    use std::time::Duration;
    let temp = tempfile::tempdir().unwrap();
    std::fs::create_dir(temp.path().join("chronicle")).unwrap();
    let run = run_cli_restore(temp.path(), Arc::new(FixedClock), None);
    assert_eq!(run.result().status, "no_op");
    hold_target_for_restore(temp.path());
    struct Release(std::path::PathBuf);
    impl Drop for Release {
        fn drop(&mut self) {
            release_target_for_restore(&self.0);
        }
    }
    let _release = Release(temp.path().to_owned());
    let (started, waiting) = mpsc::channel();
    let (finished, completed) = mpsc::channel();
    let path = temp.path().to_owned();
    let waiter = std::thread::spawn(move || {
        started.send(()).unwrap();
        wait_for_target_use_to_end(&path);
        finished.send(()).unwrap();
    });
    waiting.recv_timeout(Duration::from_secs(2)).unwrap();
    assert_eq!(
        completed.recv_timeout(Duration::from_millis(50)),
        Err(mpsc::RecvTimeoutError::Timeout)
    );
    assert!(!temp.path().join("backup-activity.lock").exists());
    drop(run);
    completed.recv_timeout(Duration::from_secs(2)).unwrap();
    waiter.join().unwrap();
}

/// `line` as a write that stopped partway left it, at each place it can stop.
#[cfg(all(
    feature = "full-tests",
    any(target_os = "linux", target_os = "macos", target_os = "windows")
))]
fn cuts(line: &[u8]) -> [&[u8]; 3] {
    [&line[..1], &line[..line.len() / 2], &line[..line.len() - 1]]
}

#[cfg(all(
    feature = "full-tests",
    any(target_os = "linux", target_os = "macos", target_os = "windows")
))]
#[test]
fn a_cut_line_in_the_record_does_not_stop_a_restore() {
    let archived = concat!(
        r#"{"event_kind":"offload","time":1,"day":"20261009","stream":"_default","#,
        r#""segment":"120000_60","snapshot_id":"bbbbbbbb","files":[{"name":"audio.flac","#,
        r#""bytes":7,"sha256":"cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc"}]}"#,
        "\n"
    );
    let restored = concat!(
        r#"{"event_kind":"restore","time":2,"day":"20261009","stream":"_default","#,
        r#""segment":"120000_60"}"#,
        "\n"
    );
    // What the same command says of the record with that line never written.
    let run = |record: &[u8], day: Option<&str>| {
        let temp = tempfile::tempdir().unwrap();
        std::fs::create_dir(temp.path().join("chronicle")).unwrap();
        std::fs::create_dir_all(temp.path().join("health/offload")).unwrap();
        std::fs::write(temp.path().join("health/offload/20261009.jsonl"), record).unwrap();
        let run = run_cli_restore(temp.path(), Arc::new(FixedClock), day);
        let result = run.result();
        (result.status.clone(), result.reason.clone())
    };
    for day in [None, Some("20261009"), Some("20261010")] {
        for (earlier, line) in [("", archived), (archived, restored)] {
            let expected = run(earlier.as_bytes(), day);
            assert_ne!(expected.1.as_deref(), Some("ledger_degraded"));
            for cut in cuts(line.as_bytes()) {
                if line == archived && cut.len() == line.len() - 1 {
                    // Finished rather than set aside, so it reads as written.
                    assert_eq!(
                        run(cut, day),
                        run(line.as_bytes(), day),
                        "{day:?} whole archive"
                    );
                    continue;
                }
                assert_eq!(
                    run(&[earlier.as_bytes(), cut].concat(), day),
                    expected,
                    "{day:?} {}",
                    String::from_utf8_lossy(cut)
                );
            }
        }
        assert_eq!(
            run(b"{damaged\n", day).1.as_deref(),
            Some("ledger_degraded")
        );
    }
}

/// Refused before any file is read, with the reasons the owner has words for.
#[cfg(all(target_os = "linux", feature = "full-tests"))]
#[test]
fn a_restore_refused_at_the_start_says_why() {
    use crate::run::tests::{CURRENT_NOW, CURRENT_REPO, CurrentFixture, TestClock, scripted};
    use solstone_core_backup::archive_activity::OwnedPreparedArchiveOperation;
    use solstone_core_journal_io::paths::SegmentLayout;

    for (code, reason) in [
        (1, "destination_admission_failed"),
        (3, "destination_admission_failed"),
        (10, "repo_missing"),
        (11, "locked"),
        (12, "auth_failed"),
        (124, "timeout"),
    ] {
        for repository_known in [false, true] {
            let fixture = CurrentFixture::new(SegmentLayout::Direct);
            let archive = scripted::Archive::new();
            let restic = &archive.restic;
            restic.during("cat", 1, &format!("exit {code}")).unwrap();
            let clock: Arc<dyn Clock + Send + Sync> = Arc::new(TestClock { now: CURRENT_NOW });
            let budget = ArchiveBudget::new(clock.as_ref()).unwrap();
            let prepared =
                OwnedPreparedArchiveOperation::prepare(Arc::clone(&fixture.root), budget, clock)
                    .unwrap_or_else(|failure| panic!("preparation: {:?}", failure.reason()));
            let admitted = if repository_known {
                solstone_core_backup_runtime::admit_prepared_archive_owned_read_installed(
                    prepared,
                    CURRENT_REPO.into(),
                    restic.program(),
                    "test",
                    &UreqHttpTransport,
                )
            } else {
                admit_prepared_archive_owned_current_read_installed(
                    prepared,
                    restic.program(),
                    "test",
                    &UreqHttpTransport,
                )
            };
            let error = admitted.err().unwrap().error();
            assert_eq!(why_unopened(&error), reason, "{code}");
            assert_eq!(error.to_string(), "the archive read command failed");
        }
    }
}

#[test]
fn what_passes_by_itself_is_never_the_step_that_needs_help_first() {
    use crate::restore::{RestoreStep, restore_step};
    use solstone_core_backup::archive_readback::ReadbackError;
    use solstone_core_backup_runtime::{ArchiveError, HostedCredsReason};
    let hosted = |reason| ArchiveError::CredentialsUnavailable { reason };
    for (error, reason, step) in [
        (
            hosted(HostedCredsReason::BrokerUnreachable),
            "destination_admission_failed",
            Some(RestoreStep::Online),
        ),
        (
            hosted(HostedCredsReason::EntitlementInactive),
            "hosted_entitlement_inactive",
            Some(RestoreStep::Portal),
        ),
        (ArchiveError::ActivityBusy, "locked", None),
        (
            ArchiveError::DeadlineExceeded,
            "timeout",
            Some(RestoreStep::Online),
        ),
        (
            ArchiveError::RepositoryIdentityChanged,
            "repo_missing",
            Some(RestoreStep::Keep),
        ),
        (
            ArchiveError::Readback(ReadbackError::RepositoryIdentityChanged),
            "repo_missing",
            Some(RestoreStep::Keep),
        ),
    ] {
        assert_eq!(why_unopened(&error), reason, "{error}");
        assert_eq!(restore_step(reason), step, "{reason}");
    }
    assert_eq!(
        restore_step("insufficient_free_space"),
        Some(RestoreStep::Space)
    );
}

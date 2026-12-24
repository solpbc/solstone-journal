// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::fs;
use std::path::PathBuf;

use solstone_core_journal_io::MalformedPolicy;
use solstone_core_journal_io::operational_log::{OplogFormat, catalog_oplogs};
use solstone_core_journal_io::readers::read_jsonl_with_report;
use solstone_core_journal_io::{JournalRoot, activity::ActivityLease};
use solstone_core_retention::archive_catalog::OffloadFile;
use solstone_core_retention::mark_mutation::{ConditionalResult, MutationStatus};
use solstone_core_retention::marks::{MarkId, MarkState, Proposal, Register, RemovalClass};
use solstone_core_retention::receipt::Target;

use super::*;
use crate::ledger::v1_sample::append_v1_archive;
use crate::teardown::offload_recorded;

const NOW: i64 = 1_800_000_000;
const QUIET: RunEnd = RunEnd::Done {
    reason: Some(OFFLOAD_OK_BUDGET_ALREADY_SATISFIED),
    ran_out: false,
};

struct Journal(tempfile::TempDir);

impl Journal {
    /// A journal whose backup is on, with these settings beside it.
    fn new(more: Value) -> Self {
        let mut backup = json!({"enabled":true, "mode":"byo"});
        backup
            .as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        Self::with(&backup)
    }

    fn with(backup: &Value) -> Self {
        let journal = Self(tempfile::tempdir().unwrap());
        fs::create_dir(journal.path().join("config")).unwrap();
        fs::write(
            journal.settings_path(),
            json!({"backup":backup}).to_string(),
        )
        .unwrap();
        journal
    }

    fn path(&self) -> &Path {
        self.0.path()
    }

    fn settings_path(&self) -> PathBuf {
        self.path().join("config/journal.json")
    }

    fn settings(&self) -> Vec<u8> {
        fs::read(self.settings_path()).unwrap()
    }

    fn last(&self) -> Value {
        get_backup_config(self.path()).unwrap()["last_offload"].clone()
    }

    /// Whether a lost ledger keeps a turn-off from deleting the backup.
    fn guarded(&self) -> bool {
        offload_recorded(&get_backup_config(self.path()).unwrap())
    }

    fn archived(&self, segment: &str, bytes: u64, time: u64) {
        append_v1_archive(
            self.path(),
            "20260101",
            "_default",
            segment,
            "snapshot",
            &[OffloadFile {
                name: "clip.webm".into(),
                bytes,
                sha256: "a".repeat(64),
            }],
            time,
        )
        .unwrap();
    }

    fn lose_the_ledger(&self) {
        fs::remove_dir_all(self.path().join("health/offload")).unwrap();
    }

    fn audit(&self) -> Vec<Value> {
        let day = Timestamp::new(NOW, 0)
            .unwrap()
            .to_zoned_datetime(TimeZone::system())
            .date();
        let root = JournalRoot::open(self.path()).unwrap();
        catalog_oplogs(root, &[day])
            .unwrap()
            .entries()
            .iter()
            .filter(|entry| entry.name().format() == OplogFormat::Jsonl)
            .flat_map(|entry| {
                let folder = self
                    .path()
                    .join("chronicle")
                    .join(entry.day())
                    .join("health");
                read_jsonl_with_report::<Value>(
                    folder.join(entry.leaf()),
                    Vec::new(),
                    MalformedPolicy::Raise,
                )
                .unwrap()
                .records
                .into_iter()
                .map(|record| record.value)
                .collect::<Vec<_>>()
            })
            .collect()
    }
}

fn brought_back(status: &str, scope: &str) -> RestoreResult {
    RestoreResult {
        status: status.into(),
        reason: None,
        scope: scope.into(),
        day: None,
        segments_selected: 0,
        segments_restored: 0,
        files_expected: 0,
        files_restored: 0,
        bytes_expected: 0,
        bytes_restored: 0,
        reason_detail: None,
        files_unreadable: 0,
        error_text: None,
        details: Vec::new(),
    }
}

fn mark(dir: &str, names: &[&str], bytes: u64) -> Mark {
    let target = Target {
        day: "20260101".into(),
        stream: "_default".into(),
        dir: dir.into(),
    };
    let names: Vec<String> = names.iter().map(|name| (*name).to_owned()).collect();
    Mark {
        id: MarkId::derive(RemovalClass::OffloadRawRelease, &target, &names),
        class: RemovalClass::OffloadRawRelease,
        target,
        marked_at: "2026-01-01T00:00:00Z".into(),
        proposal: Proposal {
            bytes,
            reason: "offload".into(),
            names,
        },
        state: MarkState::Marked,
        offload: None,
    }
}

fn listed_by_batches(batches: &[Vec<Mark>]) -> RunRecord {
    let mut record = RunRecord::default();
    for marks in batches {
        record.add(
            &Ok(BoundMutationOutcome::Published(ConditionalResult {
                status: MutationStatus::Applied,
                register: Register::empty(),
            })),
            marks,
        );
    }
    record
}

#[test]
fn a_run_records_what_all_its_batches_listed_and_one_row_for_each_recording() {
    let journal = Journal::new(json!({"offload":{"enabled":true}}));
    let record = listed_by_batches(&[
        vec![mark("010000_001_full", &["a.webm", "b.webm"], 7)],
        vec![mark("020000_001", &["c.webm"], 5)],
    ]);
    let end = RunEnd::Done {
        reason: Some(OFFLOAD_OK_MARKABLE_MEDIA_EXHAUSTED),
        ran_out: true,
    };
    assert!(record.write(journal.path(), || NOW, end).is_empty());
    assert_eq!(
        journal.last(),
        json!({"time":NOW, "status":"ok", "reason":OFFLOAD_OK_MARKABLE_MEDIA_EXHAUSTED,
            "last_ok_time":NOW, "last_marked_time":NOW, "files_marked":3, "bytes_marked":12,
            "ran_out_of_markable_media":true})
    );
    let rows = journal.audit();
    assert_eq!(rows.len(), 2);
    assert_eq!(
        rows[0],
        json!({"event":"raw_media_offload", "kind":"raw_media_offload", "outcome":"success",
            "day":"20260101", "stream":"_default", "segment":"010000_001", "bytes_marked":7,
            "ts":NOW * 1_000,
            "message":"raw-media offload: archived and marked 2 raw media file(s)"})
    );
    assert_eq!(rows[1]["segment"], "020000_001");
}

#[test]
fn files_that_were_not_listed_are_not_counted() {
    let marks = [mark("010000_001", &["a.webm"], 7)];
    let mut record = RunRecord::default();
    record.add(
        &Ok(BoundMutationOutcome::Unchanged(ConditionalResult {
            status: MutationStatus::Applied,
            register: Register::empty(),
        })),
        &marks,
    );
    record.add(&Err(OffloadOfferRefusal::InvalidSelection), &marks);
    assert!(record.marked.is_empty());
}

#[test]
fn a_run_that_was_no_run_is_recorded_only_if_it_listed_something() {
    let journal = Journal::new(json!({}));
    let settings = journal.settings();
    assert!(
        RunRecord::default()
            .write(journal.path(), || NOW, RunEnd::NotRun)
            .is_empty()
    );
    assert_eq!(journal.settings(), settings);
    let earlier_batch = listed_by_batches(&[vec![mark("010000_001", &["a.webm"], 7)]]);
    earlier_batch.write(journal.path(), || NOW, RunEnd::NotRun);
    assert_eq!(journal.last()["status"], "ok");
    assert_eq!(journal.last()["files_marked"], 1);
}

#[test]
fn quiet_runs_do_not_keep_a_backup_from_being_turned_off() {
    let journal = Journal::new(json!({"offload":{"enabled":false}}));
    let record = RunRecord::default();
    record.write(journal.path(), || NOW, QUIET);
    record.write(
        journal.path(),
        || NOW + 1,
        RunEnd::Stalled(OFFLOAD_STALL_ARCHIVE_FAILED),
    );
    let last = journal.last();
    assert_eq!(last["status"], "stalled");
    assert_eq!(last["reason"], OFFLOAD_STALL_ARCHIVE_FAILED);
    assert_eq!(last["last_ok_time"], NOW);
    assert_eq!(last["last_marked_time"], Value::Null);
    assert!(!journal.guarded());
    assert!(journal.audit().is_empty());
}

#[test]
fn a_quiet_run_never_forgets_that_an_earlier_one_listed_files() {
    let off = json!({"enabled":false});
    // By this version.
    let journal = Journal::new(json!({"offload":off}));
    listed_by_batches(&[vec![mark("010000_001", &["a.webm"], 7)]]).write(
        journal.path(),
        || NOW,
        QUIET,
    );
    RunRecord::default().write(journal.path(), || NOW + 1, QUIET);
    assert_eq!(journal.last()["last_marked_time"], NOW);
    assert_eq!(journal.last()["files_marked"], 0);
    assert!(journal.guarded());

    // By an older one, which didn't keep when files were listed.
    let journal = Journal::new(json!({"offload":off,
        "last_offload":{"time":5, "status":"stalled", "last_ok_time":4, "files_marked":0}}));
    assert!(journal.guarded());
    RunRecord::default().write(journal.path(), || NOW, QUIET);
    assert_eq!(journal.last()["last_marked_time"], 4);
    assert!(journal.guarded());

    // By one that left no record at all.
    let journal = Journal::new(json!({"offload":off}));
    journal.archived("010000_001", 3, 7);
    RunRecord::default().write(journal.path(), || NOW, QUIET);
    assert_eq!(journal.last()["last_marked_time"], 7);
    assert_eq!(journal.last()["time"], NOW);
    assert!(journal.guarded());
}

#[test]
fn runs_from_before_there_was_a_record_are_recorded_once_from_the_ledger() {
    let journal = Journal::new(json!({"offload":{"enabled":false}}));
    assert_eq!(record_earlier_runs(journal.path()), None);
    assert_eq!(journal.last()["time"], Value::Null);
    journal.archived("010000_001", 3, 7);
    journal.archived("020000_001", 4, 9);
    assert!(!journal.guarded());
    assert_eq!(record_earlier_runs(journal.path()), None);
    assert_eq!(
        journal.last(),
        json!({"time":9, "status":"ok", "reason":null, "last_ok_time":9, "last_marked_time":9,
            "files_marked":2, "bytes_marked":7, "ran_out_of_markable_media":false})
    );
    // Later rows are the runs' own to record.
    let settings = journal.settings();
    journal.archived("030000_001", 5, 11);
    record_earlier_runs(journal.path());
    assert_eq!(journal.settings(), settings);
    journal.lose_the_ledger();
    assert!(journal.guarded());
}

#[test]
fn a_record_that_is_there_only_learns_when_files_were_last_listed() {
    let last = json!({"time":20, "status":"stalled", "reason":"locked", "last_ok_time":null,
        "last_marked_time":null, "files_marked":0, "bytes_marked":0,
        "ran_out_of_markable_media":false});
    let journal = Journal::new(json!({"last_offload":last}));
    journal.archived("010000_001", 3, 7);
    record_earlier_runs(journal.path());
    let mut expected = last;
    expected["last_marked_time"] = json!(7);
    assert_eq!(journal.last(), expected);
}

#[test]
fn nothing_is_recorded_during_a_turn_off_or_after_it() {
    let restored = RestoreResult {
        segments_selected: 1,
        ..brought_back("ok", "all")
    };
    let writes = |journal: &Journal| {
        let settings = journal.settings();
        let listed = listed_by_batches(&[vec![mark("010000_001", &["a.webm"], 7)]]);
        assert!(listed.write(journal.path(), || NOW, QUIET).is_empty());
        assert_eq!(record_earlier_runs(journal.path()), None);
        record_bring_back(journal.path(), NOW, &restored, true);
        assert_eq!(journal.settings(), settings);
    };
    let journal = Journal::new(json!({}));
    journal.archived("010000_001", 3, 7);
    let turning_off = storage_use::exclude_jobs(journal.path()).ok().unwrap();
    writes(&journal);
    assert!(journal.audit().is_empty());
    drop(turning_off);
    // As a turn-off leaves the settings.
    let journal = Journal::with(&json!({"enabled":false, "mode":"byo",
        "destination":{"repository":null}}));
    journal.archived("010000_001", 3, 7);
    writes(&journal);
}

#[test]
fn a_run_with_no_backup_set_up_writes_no_settings() {
    let journal = Journal(tempfile::tempdir().unwrap());
    journal.archived("010000_001", 3, 7);
    assert_eq!(record_earlier_runs(journal.path()), None);
    let end = RunEnd::Stalled(OFFLOAD_STALL_BACKUP_NOT_READY);
    let failures = RunRecord::default().write(journal.path(), || NOW, end);
    assert!(failures.is_empty(), "{failures:?}");
    assert!(!journal.settings_path().exists());
}

#[test]
fn a_run_whose_record_could_not_be_written_says_so() {
    let journal = Journal::new(json!({}));
    let health = journal.path().join("health");
    let _ = std::fs::remove_dir_all(&health);
    std::fs::write(&health, b"not a folder").unwrap();
    let listed = listed_by_batches(&[vec![mark("010000_001", &["a.webm"], 7)]]);
    assert_eq!(listed.write(journal.path(), || NOW, QUIET).len(), 1);
}

#[test]
fn bringing_recordings_back_is_recorded_unless_there_was_nothing_to_bring() {
    let journal = Journal::new(json!({}));
    let nothing = brought_back("no_op", "all");
    let settings = journal.settings();
    record_bring_back(journal.path(), NOW, &nothing, true);
    assert_eq!(journal.settings(), settings);
    let some = RestoreResult {
        reason: Some("partial".into()),
        day: Some("20260101".into()),
        segments_selected: 2,
        segments_restored: 1,
        files_expected: 3,
        files_restored: 2,
        bytes_expected: 30,
        bytes_restored: 20,
        files_unreadable: 1,
        error_text: Some("20260101/_default/110000_001/a.webm: no answer".into()),
        ..brought_back("degraded", "day")
    };
    record_bring_back(journal.path(), NOW, &some, true);
    let last = get_backup_config(journal.path()).unwrap()["last_restore"].clone();
    for (key, value) in [
        ("time", json!(NOW)),
        ("status", json!("degraded")),
        ("reason", json!("partial")),
        ("scope", json!("day")),
        ("day", json!("20260101")),
        ("segments_selected", json!(2)),
        ("segments_restored", json!(1)),
        ("files_restored", json!(2)),
        ("bytes_restored", json!(20)),
        ("files_unreadable", json!(1)),
        (
            "error_text",
            json!("20260101/_default/110000_001/a.webm: no answer"),
        ),
    ] {
        assert_eq!(last[key], value, "{key}");
    }
    // One that read everything leaves nothing of the one before it.
    let all = RestoreResult {
        segments_selected: 1,
        ..brought_back("ok", "all")
    };
    record_bring_back(journal.path(), NOW + 1, &all, true);
    let last = get_backup_config(journal.path()).unwrap()["last_restore"].clone();
    assert_eq!(last["status"], "ok");
    for key in ["error_text", "files_unreadable"] {
        assert!(last.get(key).is_none(), "{last}");
    }
}

#[test]
fn a_refused_run_says_what_the_page_can_explain() {
    for (error, end) in [
        (ArchiveError::ActivityBusy, RunEnd::NotRun),
        (ArchiveError::Cancelled, RunEnd::NotRun),
        (
            ArchiveError::NotConfigured,
            RunEnd::Stalled(OFFLOAD_STALL_BACKUP_NOT_READY),
        ),
        (
            ArchiveError::ToolFailed { reason: "failed" },
            RunEnd::Stalled(OFFLOAD_STALL_ARCHIVE_FAILED),
        ),
        (
            ArchiveError::Readback(ReadbackError::ToolFailed),
            RunEnd::Stalled(OFFLOAD_STALL_CONFIRM_TOOL_FAILED),
        ),
        (
            ArchiveError::Readback(ReadbackError::IncompleteDiscovery),
            RunEnd::Stalled(OFFLOAD_STALL_CONFIRM_FAILED),
        ),
        (
            ArchiveError::ConfigurationChanged,
            RunEnd::Stalled(OFFLOAD_STALL_UNEXPECTED_ERROR),
        ),
    ] {
        assert_eq!(refused_by_archive(error), end, "{error:?}");
    }
}

#[test]
fn a_bring_back_that_did_not_finish_is_not_recorded_as_ok() {
    for (finished, status, reason) in [(true, "ok", Value::Null), (false, "error", json!("failed"))]
    {
        let journal = Journal::new(json!({}));
        let restored = RestoreResult {
            segments_selected: 1,
            segments_restored: 1,
            ..brought_back("ok", "all")
        };
        record_bring_back(journal.path(), NOW, &restored, finished);
        let last = get_backup_config(journal.path()).unwrap()["last_restore"].clone();
        assert_eq!(
            (&last["status"], &last["reason"]),
            (&json!(status), &reason)
        );
    }
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
struct Fixed;
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
impl solstone_core_backup::archive_admission::Clock for Fixed {
    fn now_unix(&self) -> i64 {
        NOW
    }
    fn iso_week(&self) -> u8 {
        1
    }
}

/// The terminal's whole run, with nothing it could reach.
#[test]
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
fn a_run_from_the_terminal_records_earlier_runs_and_its_own_end() {
    let run = |journal: &Journal, dry_run| {
        crate::cli_run::run_cli_offload(journal.path(), std::sync::Arc::new(Fixed), dry_run)
    };
    for (offload, ran) in [(false, false), (true, true)] {
        let journal = Journal::new(json!({"offload":
            {"enabled":offload, "budget_bytes":1, "floor_bytes":1}}));
        fs::create_dir(journal.path().join("chronicle")).unwrap();
        journal.archived("010000_001", 3, 7);
        let settings = journal.settings();
        drop(run(&journal, true));
        assert_eq!(journal.settings(), settings, "a dry run changes nothing");
        {
            let root = std::sync::Arc::new(JournalRoot::open(journal.path()).unwrap());
            let _busy = ActivityLease::try_acquire(root).unwrap();
            drop(run(&journal, false));
            assert_eq!(journal.last()["time"], 7, "it never ran");
        }
        let ended = run(&journal, false);
        let last = journal.last();
        assert_eq!(last["last_marked_time"], 7, "{}", ended.output().1);
        if ran {
            assert_eq!(last["time"], NOW, "{}", ended.output().1);
            assert_eq!(last["status"], "stalled");
            assert_eq!(
                last["reason"], OFFLOAD_STALL_ARCHIVE_FAILED,
                "a test has no tools"
            );
            assert!(last["error_text"].is_string(), "{last}");
        } else {
            assert_eq!(last["time"], 7);
        }
    }
}

#[test]
#[cfg(any(target_os = "linux", target_os = "macos"))]
fn a_run_from_the_terminal_says_when_its_record_could_not_be_written() {
    use std::os::unix::fs::PermissionsExt;
    let journal = Journal::new(json!({"offload":
        {"enabled":true, "budget_bytes":1, "floor_bytes":1}}));
    fs::create_dir(journal.path().join("chronicle")).unwrap();
    let settings = journal.settings();
    let config = journal.path().join("config");
    fs::set_permissions(&config, fs::Permissions::from_mode(0o500)).unwrap();
    let ended = crate::cli_run::run_cli_offload(journal.path(), std::sync::Arc::new(Fixed), false);
    fs::set_permissions(&config, fs::Permissions::from_mode(0o700)).unwrap();
    let said = ended
        .output()
        .0
        .lines()
        .filter_map(|line| line.strip_prefix("record_failed="))
        .collect::<Vec<_>>();
    assert!(
        said.len() == 1 && !said[0].is_empty(),
        "{:?}",
        ended.output()
    );
    assert_eq!(journal.settings(), settings);
}

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What a restore during setup does beyond the restore itself. The real-restic
//! cases are in `native`.

use super::*;

mod locks;
mod native;

fn write(root: &Path, rel: &str, bytes: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, bytes).unwrap();
}

fn read(root: &Path, rel: &str) -> String {
    fs::read_to_string(root.join(rel)).unwrap_or_else(|error| panic!("{rel}: {error}"))
}

/// Answers `snapshots`, and fails the test if a restore actually runs.
struct RefusesRestore {
    report: ToolOutput,
}

impl ToolRunner for RefusesRestore {
    fn run(&self, request: &ToolRequest<'_>) -> io::Result<ToolOutput> {
        if let Some(config) = crate::test_support::snapshot_config(request) {
            return Ok(config);
        }
        match request.argv.first().map(|arg| arg.to_string_lossy()) {
            Some(arg) if arg == "snapshots" => Ok(output(0, &catalog())),
            Some(arg) if arg == "restore" && is_dry_run(request) => Ok(self.report.clone()),
            other => panic!("nothing runs after a refusal: {other:?}"),
        }
    }
}

#[test]
fn no_room_refuses_before_anything_changes() {
    let journal = tempfile::tempdir().unwrap();
    let key = solstone_core_backup::generate_recovery_key().unwrap();
    write(journal.path(), "notes/untouched.md", "untouched");
    let runner = RefusesRestore {
        report: output(
            0,
            &format!(
                "{{\"message_type\":\"summary\",\"bytes_restored\":{}}}\n",
                u64::MAX / 2
            ),
        ),
    };
    let clock = TestClock;
    let maintenance = Maintenance;
    let outcome = restore_during_setup(
        journal.path(),
        &services(&runner, &clock, &maintenance),
        &Recorder::new(),
        destination(),
        &key,
    );
    assert_eq!(
        outcome.reason_code.as_deref(),
        Some(RESTORE_REASON_INSUFFICIENT_FREE_SPACE)
    );
    assert_eq!(read(journal.path(), "notes/untouched.md"), "untouched");
}

/// Any report is a test failure.
struct NoReports(Script);

impl ToolRunner for NoReports {
    fn run(&self, request: &ToolRequest<'_>) -> io::Result<ToolOutput> {
        if let Some(config) = crate::test_support::snapshot_config(request) {
            return Ok(config);
        }
        assert!(
            !is_dry_run(request),
            "a restore without setup's marker reports nothing"
        );
        self.0.run(request)
    }
}

/// The one way left to restore without setup's marker: carrying on a recorded
/// restore after the marker is gone. What the snapshot doesn't hold stays.
#[test]
fn a_restore_without_setups_marker_asks_restic_for_no_report_and_removes_nothing() {
    let journal = tempfile::tempdir().unwrap();
    let stored = solstone_core_backup::generate_and_store_keys(journal.path()).unwrap();
    write(journal.path(), "notes/untouched.md", "untouched");
    publish_byo(journal.path(), SNAPSHOT_ID, "/journal");
    let runner = NoReports(Script::new(vec![
        output(0, &catalog()),
        output(0, RESTORE_SUMMARY),
        output(0, ""),
    ]));
    let outcome = mobile_with(
        journal.path(),
        &runner,
        &Recorder::new(),
        &Maintenance,
        &stored.recovery_key,
        SNAPSHOT_ID,
        "/journal",
        &mut || Ok(()),
    );
    assert_eq!(outcome.status, "ok", "{outcome:?}");
    assert_eq!(read(journal.path(), "notes/untouched.md"), "untouched");
}

const NEWER_ID: &str = "fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210";
const ARCHIVE_ID: &str = "abababababababababababababababababababababababababababababababab";
const OFFLOAD_ID: &str = "cdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcd";

/// The restored snapshot, an archive and offloaded media newer than it, and
/// optionally a journal backup newer than it.
fn catalog_after(with_newer: bool) -> String {
    let mut entries = vec![
        format!(
            "{{\"id\":\"{SNAPSHOT_ID}\",\"time\":\"2026-01-01T00:00:00Z\",\"paths\":[\"/journal\"]}}"
        ),
        format!(
            "{{\"id\":\"{ARCHIVE_ID}\",\"time\":\"2026-01-01T00:30:00Z\",\"paths\":[\"/journal/chronicle\"],\"tags\":[\"solstone-archive\"]}}"
        ),
        format!(
            "{{\"id\":\"{OFFLOAD_ID}\",\"time\":\"2026-01-01T00:40:00Z\",\"paths\":[\"/journal/chronicle\"],\"tags\":[\"spb-offload-archive\"]}}"
        ),
    ];
    if with_newer {
        entries.push(format!(
            "{{\"id\":\"{NEWER_ID}\",\"time\":\"2026-01-01T00:20:00Z\",\"paths\":[\"/journal\"]}}"
        ));
    }
    format!("[{}]", entries.join(","))
}

/// Answers the catalog and the free-space report, records every other call,
/// answers `tag` with `tag_code`, and fails the test if a restore copies.
struct KeepNewer {
    with_newer: bool,
    tag_code: i32,
    calls: RefCell<Vec<Vec<String>>>,
}

impl ToolRunner for KeepNewer {
    fn run(&self, request: &ToolRequest<'_>) -> io::Result<ToolOutput> {
        if let Some(config) = crate::test_support::snapshot_config(request) {
            return Ok(config);
        }
        let argv: Vec<String> = request
            .argv
            .iter()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect();
        match argv.first().map(String::as_str) {
            Some("snapshots") => Ok(output(0, &catalog_after(self.with_newer))),
            Some("restore") if is_dry_run(request) => Ok(empty_report()),
            Some("unlock") => {
                self.calls.borrow_mut().push(argv);
                Ok(output(0, ""))
            }
            Some("tag") => {
                self.calls.borrow_mut().push(argv);
                Ok(output(self.tag_code, ""))
            }
            other => panic!("this test stops before the copy: {other:?}"),
        }
    }
}

fn restore_older(runner: &KeepNewer) -> (tempfile::TempDir, RestoreOutcome) {
    let journal = tempfile::tempdir().unwrap();
    restore_sweep::mark_init_restore(journal.path()).unwrap();
    let key = solstone_core_backup::generate_recovery_key().unwrap();
    write(journal.path(), "notes/untouched.md", "untouched");
    let clock = TestClock;
    let maintenance = Maintenance;
    let outcome = restore_mobile_journal(
        Arc::new(solstone_core_journal_io::JournalRoot::open(journal.path()).unwrap()),
        &services(runner, &clock, &maintenance),
        &Recorder::new(),
        destination(),
        &key,
        MobileRestoreIdentity::Byo,
        MobileSelection {
            snapshot_id: SNAPSHOT_ID.to_owned(),
            subtree: "/journal".to_owned(),
        },
        false,
        &mut || Err("stop before the copy".to_owned()),
    );
    (journal, outcome)
}

#[test]
fn restoring_an_older_backup_keeps_only_the_newer_journal_backups() {
    let runner = KeepNewer {
        with_newer: true,
        tag_code: 0,
        calls: RefCell::new(Vec::new()),
    };
    restore_older(&runner);
    let calls = runner.calls.borrow();
    assert_eq!(calls.len(), 1, "{calls:?}");
    let tag = &calls[0];
    assert_eq!(&tag[..3], ["tag", "--add", "solstone-kept-before-restore"]);
    assert!(tag.contains(&NEWER_ID.to_owned()), "{tag:?}");
    for untouched in [SNAPSHOT_ID, ARCHIVE_ID, OFFLOAD_ID] {
        assert!(
            !tag.contains(&untouched.to_owned()),
            "{untouched} keeps its id: {tag:?}"
        );
    }
}

#[test]
fn restoring_the_newest_backup_asks_restic_for_nothing_more() {
    let runner = KeepNewer {
        with_newer: false,
        tag_code: 0,
        calls: RefCell::new(Vec::new()),
    };
    restore_older(&runner);
    assert!(
        runner.calls.borrow().is_empty(),
        "{:?}",
        runner.calls.borrow()
    );
}

#[test]
fn a_locked_repository_stops_the_restore_before_it_is_recorded_or_copied() {
    let runner = KeepNewer {
        with_newer: true,
        tag_code: 11,
        calls: RefCell::new(Vec::new()),
    };
    let (journal, outcome) = restore_older(&runner);
    assert_eq!(
        outcome.reason_code.as_deref(),
        Some(crate::runner::reason_for_returncode(11))
    );
    assert!(
        matches!(
            read_whole_journal_restore(journal.path()),
            WholeJournalRestoreReadiness::Absent
        ),
        "nothing recorded, so the owner can still pick another date"
    );
    assert_eq!(read(journal.path(), "notes/untouched.md"), "untouched");
}

/// restic answering for a snapshot that holds `notes/from-backup.md`, over a
/// journal whose setup left `notes/setup-only.md`.
struct SetupRestic {
    recovery_key: String,
    journal: std::path::PathBuf,
    stop_restore: bool,
    recorded_during_restore: std::cell::Cell<Option<bool>>,
}

impl ToolRunner for SetupRestic {
    fn run(&self, request: &ToolRequest<'_>) -> io::Result<ToolOutput> {
        if let Some(config) = crate::test_support::snapshot_config(request) {
            return Ok(config);
        }
        let argv: Vec<String> = request
            .argv
            .iter()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect();
        let target = || {
            let at = argv.iter().position(|arg| arg == "--target").unwrap();
            std::path::PathBuf::from(&argv[at + 1])
        };
        match argv.first().map(String::as_str) {
            Some("snapshots") => Ok(output(0, &catalog())),
            // Bookkeeping around the restore (repository unlock, tagging newer backups)
            // has nothing to report here.
            Some("check" | "unlock" | "tag") => Ok(output(0, "")),
            Some("restore") if is_dry_run(request) => {
                let mut report = String::new();
                if argv.iter().any(|arg| arg == "--delete") {
                    let item = target().join("notes").join("setup-only.md");
                    report.push_str(
                        &serde_json::json!({
                            "message_type": "verbose_status",
                            "action": "deleted",
                            "item": item.display().to_string(),
                        })
                        .to_string(),
                    );
                    report.push('\n');
                }
                report.push_str("{\"message_type\":\"summary\",\"bytes_restored\":4}\n");
                Ok(output(0, &report))
            }
            Some("restore") => {
                self.recorded_during_restore
                    .set(Some(obligation_path(&self.journal).is_file()));
                if self.stop_restore {
                    return Err(io::Error::from(io::ErrorKind::Interrupted));
                }
                write(
                    &target(),
                    "config/journal.json",
                    &json!({"backup":{"recovery_key":self.recovery_key}}).to_string(),
                );
                write(&target(), "notes/from-backup.md", "from backup");
                Ok(output(0, RESTORE_SUMMARY))
            }
            other => panic!("unexpected restic call: {other:?}"),
        }
    }
}

fn restore_during_setup_with(
    stop_restore: bool,
) -> (tempfile::TempDir, RestoreOutcome, SetupRestic) {
    let journal = tempfile::tempdir().unwrap();
    write(journal.path(), "notes/setup-only.md", "setup");
    let runner = SetupRestic {
        recovery_key: solstone_core_backup::generate_recovery_key().unwrap(),
        journal: journal.path().to_owned(),
        stop_restore,
        recorded_during_restore: std::cell::Cell::new(None),
    };
    let clock = TestClock;
    let maintenance = Maintenance;
    let outcome = restore_during_setup(
        journal.path(),
        &services(&runner, &clock, &maintenance),
        &Recorder::new(),
        destination(),
        &runner.recovery_key,
    );
    (journal, outcome, runner)
}

#[test]
fn a_setup_restore_runs_on_the_record_and_leaves_only_the_snapshot() {
    let (journal, outcome, runner) = restore_during_setup_with(false);
    assert_eq!(outcome.status, "ok", "{outcome:?}");
    assert_eq!(runner.recorded_during_restore.get(), Some(true));
    assert_eq!(read(journal.path(), "notes/from-backup.md"), "from backup");
    assert!(!journal.path().join("notes/setup-only.md").exists());
    assert!(!restore_sweep::is_init_restore(journal.path()));
    assert_eq!(
        read_whole_journal_restore(journal.path()),
        WholeJournalRestoreReadiness::Absent
    );
}

#[test]
fn a_stopped_setup_restore_keeps_the_journal_paused_at_setup() {
    let (journal, outcome, runner) = restore_during_setup_with(true);
    assert_ne!(outcome.status, "ok", "{outcome:?}");
    assert_eq!(runner.recorded_during_restore.get(), Some(true));
    assert!(matches!(
        read_whole_journal_restore(journal.path()),
        WholeJournalRestoreReadiness::Pending(_)
    ));
    assert!(
        solstone_core_journal_io::whole_journal_restore::whole_journal_restore_blocks(
            journal.path()
        )
    );
    assert!(restore_sweep::is_init_restore(journal.path()));
    assert_eq!(read(journal.path(), "notes/setup-only.md"), "setup");
}

/// The terminal's restore, run over an earlier attempt.
fn from_the_terminal(
    journal: &Path,
    runner: &Script,
    destination: Destination,
    key: &str,
) -> RestoreOutcome {
    let clock = TestClock;
    let maintenance = Maintenance;
    restore_during_setup(
        journal,
        &services(runner, &clock, &maintenance),
        &Recorder::new(),
        destination,
        key,
    )
}

/// Each is refused before a command runs, and nothing is written.
#[test]
fn a_terminal_restore_refuses_a_journal_that_is_already_set_up() {
    for (state, reason) in [
        ("finished", RESTORE_REASON_JOURNAL_ALREADY_SET_UP),
        ("key", RESTORE_REASON_RESTORE_IO_FAILED),
        ("server", RESTORE_REASON_RESTORE_IO_FAILED),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path();
        match state {
            "finished" => write(
                journal,
                "config/journal.json",
                r#"{"setup":{"completed_at":1}}"#,
            ),
            "key" => {
                solstone_core_backup::generate_and_store_keys(journal).unwrap();
            }
            _ => write(journal, "pds/live/control.json", "{}"),
        }
        let config = fs::read(journal.join("config/journal.json")).ok();
        let runner = Script::new(vec![]);
        let key = solstone_core_backup::generate_recovery_key().unwrap();
        let result = from_the_terminal(journal, &runner, destination(), &key);
        assert_eq!(result.status, "error", "{state}");
        assert_eq!(result.reason_code.as_deref(), Some(reason), "{state}");
        assert!(runner.calls.borrow().is_empty(), "{state}");
        assert!(!restore_sweep::is_init_restore(journal), "{state}");
        assert_eq!(
            fs::read(journal.join("config/journal.json")).ok(),
            config,
            "{state}"
        );
    }
}

#[test]
fn a_terminal_restore_makes_a_missing_journal_folder() {
    let dir = tempfile::tempdir().unwrap();
    let key = solstone_core_backup::generate_recovery_key().unwrap();
    let journal = dir.path().join("new").join("journal");
    let result = from_the_terminal(&journal, &success_script(&catalog()), destination(), &key);
    assert_eq!(result.status, "ok", "{result:?}");
    assert!(journal.is_dir());

    // A file is in the way, so the folder can't be made.
    write(dir.path(), "file", "kept");
    for journal in [dir.path().join("file/journal"), dir.path().join("file")] {
        let runner = Script::new(vec![]);
        let result = from_the_terminal(&journal, &runner, destination(), &key);
        assert_eq!(
            result.reason_code.as_deref(),
            Some(RESTORE_REASON_RESTORE_IO_FAILED)
        );
        assert!(runner.calls.borrow().is_empty());
        assert_eq!(read(dir.path(), "file"), "kept");
    }
}

/// Nothing is written until the journal's folder has been opened.
#[cfg(unix)]
#[test]
fn a_terminal_restore_that_cannot_open_the_folder_writes_nothing() {
    use solstone_core_journal_io::{AcquisitionPrimitive, run_with_acquisition_fault};
    const EACCES: i32 = 13;
    let dir = tempfile::tempdir().unwrap();
    let key = solstone_core_backup::generate_recovery_key().unwrap();
    let runner = Script::new(vec![]);
    let (result, refused) =
        run_with_acquisition_fault(AcquisitionPrimitive::RequestedRootOpen, 1, EACCES, || {
            from_the_terminal(dir.path(), &runner, destination(), &key)
        });
    assert!(refused);
    assert_eq!(
        result.reason_code.as_deref(),
        Some(RESTORE_REASON_DESTINATION_ADMISSION_FAILED)
    );
    assert!(runner.calls.borrow().is_empty());
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[cfg(unix)]
#[test]
fn a_terminal_restore_follows_a_link_to_the_folder_or_above_a_missing_one() {
    let dir = tempfile::tempdir().unwrap();
    let real = dir.path().join("real");
    let link = dir.path().join("link");
    fs::create_dir(&real).unwrap();
    std::os::unix::fs::symlink(&real, &link).unwrap();
    let key = solstone_core_backup::generate_recovery_key().unwrap();
    let result = from_the_terminal(&link, &cut_off(&catalog()), destination(), &key);
    assert_eq!(result.status, "error");
    assert!(restore_sweep::is_init_restore(&real));
    assert!(obligation_path(&real).exists());
    assert!(link.symlink_metadata().unwrap().is_symlink());

    let missing = link.join("new/journal");
    let result = from_the_terminal(&missing, &success_script(&catalog()), destination(), &key);
    assert_eq!(result.status, "ok", "{result:?}");
    assert!(real.join("new/journal").is_dir());
}

/// Copying stops short, as when the connection drops.
fn cut_off(catalog: &str) -> Script {
    Script::new(vec![output(0, catalog), output(1, "")])
}

#[test]
fn a_terminal_restore_goes_on_with_the_backup_it_began_with() {
    let dir = tempfile::tempdir().unwrap();
    let journal = dir.path();
    let key = solstone_core_backup::generate_recovery_key().unwrap();
    let first = from_the_terminal(journal, &cut_off(&catalog()), destination(), &key);
    assert_eq!(first.status, "error", "{first:?}");
    let begun = fs::read(obligation_path(journal)).unwrap();

    // Another key opens nothing.
    let other_key = solstone_core_backup::generate_recovery_key().unwrap();
    let runner = Script::new(vec![output(12, "")]);
    let refused = from_the_terminal(journal, &runner, destination(), &other_key);
    assert_eq!(refused.status, "error", "{refused:?}");

    // The backup it began with isn't at this storage, or was cleaned up since.
    // Copying another one over half of it isn't the same journal.
    let mut elsewhere = destination();
    elsewhere.repository.push_str("-elsewhere");
    let cleaned_up = catalog().replace(SNAPSHOT_ID, NEWER_ID);
    for (destination, backups) in [
        (elsewhere, two_snapshot_catalog()),
        (destination(), cleaned_up),
    ] {
        let runner = success_script(&backups);
        let refused = from_the_terminal(journal, &runner, destination, &key);
        assert_eq!(
            refused.reason_code.as_deref(),
            Some("restore_begun_backup_not_found"),
            "{refused:?}"
        );
        assert!(restore_argv(&runner).is_none());
    }
    assert_eq!(fs::read(obligation_path(journal)).unwrap(), begun);

    // A newer backup was made since. It isn't the one half copied here, and it
    // is marked to be kept before anything is copied.
    let runner = Script::new(vec![
        output(0, &two_snapshot_catalog()),
        output(0, ""),
        output(0, RESTORE_SUMMARY),
        output(0, ""),
    ]);
    let done = from_the_terminal(journal, &runner, destination(), &key);
    assert_eq!(done.status, "ok", "{done:?}");
    let copied = restore_argv(&runner).unwrap().join(" ");
    assert!(copied.contains(SNAPSHOT_ID), "{copied}");
    assert!(!copied.contains(NEWER_ID), "{copied}");
    assert!(!obligation_path(journal).exists());
}

fn check_ending(returncode: i32, stderr: &str) -> Script {
    let mut check = output(returncode, "");
    check.stderr = stderr.as_bytes().to_vec();
    let mut outputs = vec![
        output(0, &catalog()),
        output(0, RESTORE_SUMMARY),
        check.clone(),
    ];
    if returncode == RESTIC_LOCKED {
        // Every try after an `unlock` is refused too.
        for _ in 0..31 {
            outputs.extend([output(0, ""), check.clone()]);
        }
    }
    Script::new(outputs)
}

#[test]
fn an_outage_during_the_last_check_is_not_damage_and_can_be_run_again() {
    let outage = include_str!("../../../fixtures/restic-check/outage-mid-check.txt");
    for from_terminal in [true, false] {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path();
        restore_sweep::mark_init_restore(journal).unwrap();
        let key = solstone_core_backup::generate_recovery_key().unwrap();
        let run = |runner: &Script| {
            if from_terminal {
                from_the_terminal(journal, runner, destination(), &key)
            } else {
                mobile_with(
                    journal,
                    runner,
                    &Recorder::new(),
                    &Maintenance,
                    &key,
                    SNAPSHOT_ID,
                    "/journal",
                    &mut || Ok(()),
                )
            }
        };
        let first = run(&check_ending(1, outage));
        assert_eq!(first.status, "error", "{first:?}");
        assert_eq!(
            first.reason_code.as_deref(),
            Some(RESTORE_REASON_INTEGRITY_UNVERIFIED)
        );
        assert!(obligation_path(journal).exists());

        let again = run(&success_script(&catalog()));
        assert_eq!(again.status, "ok", "{again:?}");
        assert!(!obligation_path(journal).exists());
    }
}

#[test]
fn only_proof_calls_a_restored_backup_damaged() {
    let damage = include_str!("../../../fixtures/restic-check/flipped-data.txt");
    for (returncode, stderr, reason) in [
        (1, damage, RESTORE_REASON_INTEGRITY_FAILED),
        (124, damage, RESTORE_REASON_INTEGRITY_FAILED),
        (1, "", RESTORE_REASON_INTEGRITY_UNVERIFIED),
        (3, "", RESTORE_REASON_INTEGRITY_UNVERIFIED),
        (10, "", RESTORE_REASON_INTEGRITY_UNVERIFIED),
        (11, "", RESTORE_REASON_INTEGRITY_UNVERIFIED),
        (12, "", RESTORE_REASON_INTEGRITY_UNVERIFIED),
        (124, "", RESTORE_REASON_INTEGRITY_UNVERIFIED),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let key = solstone_core_backup::generate_recovery_key().unwrap();
        let result = from_the_terminal(
            dir.path(),
            &check_ending(returncode, stderr),
            destination(),
            &key,
        );
        assert_eq!(result.reason_code.as_deref(), Some(reason), "{returncode}");
    }
}

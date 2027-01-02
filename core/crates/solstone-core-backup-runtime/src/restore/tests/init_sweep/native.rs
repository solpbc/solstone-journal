// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A restore during setup against real restic. Needs `SOLSTONE_NATIVE_RESTIC`.
#![cfg(all(test, feature = "full-tests"))]

use super::*;
use crate::runner::run_restic;
#[cfg(unix)]
use solstone_core_journal_io::operational_log::catalog_oplogs;
use solstone_core_journal_io::operational_log::{OplogFormat, OplogWriter, create_oplog_at};
use solstone_core_journal_io::{FileLease, LeaseOptions, acquire_file_lease};
use std::cell::{Cell, RefCell};
use std::path::PathBuf;

#[test]
#[ignore = "requires native restic; set SOLSTONE_NATIVE_RESTIC"]
fn custody_round_trip_after_off_with_and_without_server() {
    use solstone_core_backup::{
        RECOVERY_BINDINGS, clear_backup_config, generate_and_store_keys, set_recovery_key_confirmed,
    };
    let binary = PathBuf::from(std::env::var_os("SOLSTONE_NATIVE_RESTIC").unwrap());
    for bound in [false, true] {
        let temp = tempfile::Builder::new()
            .prefix("custody-")
            .tempdir()
            .unwrap();
        let source = temp.path().join("source");
        let fresh = temp.path().join("fresh");
        fs::create_dir_all(&source).unwrap();
        fs::create_dir_all(&fresh).unwrap();
        let key = generate_and_store_keys(&source).unwrap();
        set_recovery_key_confirmed(&source, true).unwrap();
        if bound {
            fs::create_dir_all(source.join(".pds-restore-synthetic/live")).unwrap();
            fs::write(
                source.join(".pds-restore-synthetic/live/signing.key"),
                "synthetic",
            )
            .unwrap();
            let live = source.join("pds/live");
            fs::create_dir_all(&live).unwrap();
            fs::write(
                live.join("control.json"),
                br#"{"recovery":"did:key:synthetic"}"#,
            )
            .unwrap();
            let path = source.join("config/journal.json");
            let mut cfg: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
            for binding in RECOVERY_BINDINGS {
                cfg["backup"][binding] = true.into();
            }
            fs::write(path, serde_json::to_vec(&cfg).unwrap()).unwrap();
        }
        clear_backup_config(&source).unwrap();
        let new = generate_and_store_keys(&source).unwrap();
        assert_ne!(key.daily_key, new.daily_key);
        assert_eq!(key.recovery_key, new.recovery_key);
        let mut dest = destination();
        dest.repository = temp.path().join("repo").to_string_lossy().into_owned();
        let runner = crate::runner::SystemToolRunner;
        crate::repo::init_repository(
            &runner,
            &dest,
            &new.daily_key,
            &new.recovery_key,
            binary.as_path(),
        )
        .unwrap();
        write(&source, "notes/example.txt", "selected memory");
        let config = source.join("config/journal.json");
        let set_label = |label: &str, bound: bool| {
            let mut doc: Value = serde_json::from_slice(&fs::read(&config).unwrap()).unwrap();
            doc["test_label"] = json!(label);
            if bound {
                for binding in RECOVERY_BINDINGS {
                    doc["backup"][binding] = true.into();
                }
            }
            fs::write(&config, serde_json::to_vec(&doc).unwrap()).unwrap();
        };
        set_label("selected", bound);
        let prepared = crate::engine::prepare_backup_args(&source).unwrap();
        let saved = run_restic(
            &runner,
            &prepared.args,
            &dest.repository,
            &new.daily_key,
            binary.as_path(),
            None,
            true,
            None,
            None,
            &[],
        )
        .unwrap();
        assert_eq!(saved.returncode, 0);
        // Inspect the exact snapshot without running any journal setter.
        let id = crate::engine::snapshot_id(saved.json.as_ref()).unwrap();
        let selected = format!("{}:{}", id, crate::restic_tree_path(&source));
        let raw = run_restic(
            &runner,
            &[
                "restore".into(),
                selected,
                "--target".into(),
                crate::restic_filesystem_path(&fresh),
            ],
            &dest.repository,
            &key.recovery_key,
            binary.as_path(),
            None,
            false,
            None,
            None,
            &[],
        )
        .unwrap();
        assert_eq!(raw.returncode, 0);
        let backup = get_backup_config(&fresh).unwrap();
        assert_eq!(backup["recovery_key"], key.recovery_key);
        assert_eq!(backup["confirmed_recovery_key"], true);
        for binding in RECOVERY_BINDINGS {
            assert_eq!(backup.contains_key(binding), bound);
        }
        assert!(!fresh.join("pds").exists());
        assert!(!fresh.join(".pds-restore-synthetic").exists());
        let fresh = temp.path().join("journal-restore");
        fs::create_dir(&fresh).unwrap();
        let mut tools = services(&runner, &TestClock, &Maintenance);
        tools.restic = Some(binary.as_path().into());
        if !bound {
            // Rotate with only the old snapshot in the repository. The new
            // password authenticates, but cannot supply the missing key.
            solstone_core_backup::set_destination(&source, &dest).unwrap();
            solstone_core_backup::set_enabled(&source, true).unwrap();
            assert_eq!(crate::rotate_recovery_key(&source, &tools).status, "ok");
            let current = solstone_core_backup::journal_recovery_key(&source)
                .unwrap()
                .unwrap();
            assert_ne!(current, key.recovery_key);
            let outcome =
                restore_during_setup(&fresh, &tools, &Recorder::new(), dest.clone(), &current);
            assert_eq!(outcome.reason_code.as_deref(), Some("restore_retired_key"));
            assert!(!fresh.join("config/journal.json").exists());
            assert!(!fresh.join("notes/example.txt").exists());
            set_label("newer", true);
            write(&source, "notes/example.txt", "newer memory");
            write(&source, "notes/newer.txt", "later only");
            assert_eq!(
                run_restic(
                    &runner,
                    &prepared.args,
                    &dest.repository,
                    &new.daily_key,
                    binary.as_path(),
                    None,
                    true,
                    None,
                    None,
                    &[]
                )
                .unwrap()
                .returncode,
                0
            );
        }
        let active = solstone_core_backup::journal_recovery_key(&source)
            .unwrap()
            .unwrap();
        if !bound {
            let older = temp.path().join("older");
            fs::create_dir(&older).unwrap();
            restore_sweep::mark_init_restore(&older).unwrap();
            let root = Arc::new(solstone_core_journal_io::JournalRoot::open(&older).unwrap());
            let result = restore_mobile_journal(
                root,
                &tools,
                &Recorder::new(),
                dest.clone(),
                &active,
                MobileRestoreIdentity::Byo,
                MobileSelection {
                    snapshot_id: id,
                    subtree: crate::restic_tree_path(&source),
                },
                false,
                &mut || Ok(()),
            );
            assert_eq!(result.status, "ok", "{result:?}");
            assert_eq!(read(&older, "notes/example.txt"), "selected memory");
            assert!(!older.join("notes/newer.txt").exists());
            let doc: Value =
                serde_json::from_slice(&fs::read(older.join("config/journal.json")).unwrap())
                    .unwrap();
            assert_eq!(doc["test_label"], "selected");
            for binding in RECOVERY_BINDINGS {
                assert_eq!(doc["backup"][binding], true);
            }
            assert_eq!(doc["backup"]["recovery_key"], active);
            assert_eq!(doc["backup"]["confirmed_recovery_key"], true);
            assert_ne!(crate::rotate_recovery_key(&older, &tools).status, "ok");
            solstone_core_backup::set_enabled(&older, true).unwrap();
            let pruned = crate::run_prune(&older, &tools);
            assert_eq!(pruned.status, "ok", "{pruned:?}");
        }
        let outcome = restore_during_setup(&fresh, &tools, &Recorder::new(), dest, &active);
        assert_eq!(outcome.status, "ok", "{outcome:?}");
        let backup = get_backup_config(&fresh).unwrap();
        assert_eq!(backup["recovery_key"], active);
        assert_eq!(backup["confirmed_recovery_key"], true);
        for binding in RECOVERY_BINDINGS {
            assert_eq!(backup[binding], true);
        }
        if !bound {
            assert_eq!(read(&fresh, "notes/example.txt"), "newer memory");
        }
        assert!(!fresh.join("pds").exists());
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Stop {
    Never,
    BeforeRestore,
    BeforeRemoval,
    TimeoutOnce,
    AfterRestore,
    RestoreFails,
    CheckFails,
    ReportAfterRestore,
}

struct Restic {
    stop: Cell<Stop>,
    expired: Cell<bool>,
    restores: Cell<usize>,
    exclusions: RefCell<Vec<PathBuf>>,
    make_late_log: Cell<bool>,
    late_log: RefCell<Option<OplogWriter>>,
}

impl Restic {
    fn stopping(stop: Stop) -> Self {
        Self {
            stop: Cell::new(stop),
            expired: Cell::new(false),
            restores: Cell::new(0),
            exclusions: RefCell::new(Vec::new()),
            make_late_log: Cell::new(false),
            late_log: RefCell::new(None),
        }
    }

    fn execute(request: &ToolRequest<'_>) -> io::Result<ToolOutput> {
        crate::runner::SystemToolRunner.run(request)
    }
}

impl ToolRunner for Restic {
    fn run(&self, request: &ToolRequest<'_>) -> io::Result<ToolOutput> {
        if self.expired.get()
            && request
                .env
                .get(&std::ffi::OsString::from("AWS_ACCESS_KEY_ID"))
                .is_some_and(|v| v == "access")
        {
            return Ok(output(1, "AccessDenied"));
        }
        let flag = |name: &str| request.argv.iter().any(|arg| arg == name);
        let restore = request.argv.first().is_some_and(|arg| arg == "restore");
        let check = request.argv.first().is_some_and(|arg| arg == "check");
        let real_restore = restore && !flag("--dry-run");
        if let Some(index) = request.argv.iter().position(|arg| arg == "--exclude-file") {
            let path = PathBuf::from(&request.argv[index + 1]);
            fs::read(&path).expect("restore exclusion file is readable during its child");
            self.exclusions.borrow_mut().push(path);
        }
        if real_restore && self.make_late_log.replace(false) {
            let at = request
                .argv
                .iter()
                .position(|arg| arg == "--target")
                .unwrap();
            let target = PathBuf::from(&request.argv[at + 1]);
            let mut writer = create_oplog_at(
                solstone_core_journal_io::JournalRoot::open(&target).unwrap(),
                "late",
                "worker",
                OplogFormat::Log,
                &solstone_core_time::parse_rfc3339("2026-11-12T12:00:00+00:00").unwrap(),
            )
            .unwrap();
            writer
                .append_bytes_checked(b"late before restore\n", &|| Ok(()))
                .unwrap();
            self.late_log.replace(Some(writer));
        }

        if real_restore {
            self.restores.set(self.restores.get() + 1);
        }
        match self.stop.get() {
            Stop::TimeoutOnce => {
                self.stop.set(Stop::Never);
                return Err(io::ErrorKind::TimedOut.into());
            }
            Stop::BeforeRemoval if flag("remove") => {
                self.stop.set(Stop::Never);
                return Ok(output(1, ""));
            }
            Stop::BeforeRestore if real_restore => {
                self.stop.set(Stop::Never);
                return Err(io::Error::from(io::ErrorKind::Interrupted));
            }
            Stop::RestoreFails if real_restore => return Ok(output(1, "")),
            Stop::CheckFails if check => return Ok(output(1, "")),
            Stop::ReportAfterRestore if restore && flag("--delete") => {
                self.stop.set(Stop::Never);
                return Ok(output(1, ""));
            }
            Stop::AfterRestore if real_restore => {
                Self::execute(request)?;
                self.stop.set(Stop::Never);
                return Err(io::Error::from(io::ErrorKind::Interrupted));
            }
            _ => {}
        }
        Self::execute(request)
    }

    fn run_cancellable(
        &self,
        request: &ToolRequest<'_>,
        _: &solstone_core_backup::archive_admission::ArchiveCancellation,
    ) -> io::Result<ToolOutput> {
        self.run(request)
    }
}

const AUTHORITY: &[&str] = &[
    "health/parent-loss/active-generation.json",
    "health/parent-loss/generations/3/admissions/sense-target/acknowledgement.json",
    "health/speakers-analyze/install-generation.json",
    "health/speakers-analyze/owner.json",
];
const LEASES: &[&str] = &[
    "health/parent-loss/coordinator.lease",
    "health/speakers-analyze/install-generation.lock",
];
const OWNER_CONTROLS: &[&str] = &[
    "health/retention.log",
    "health/parent-loss-notes/active-generation.json",
    "chronicle/20261112/health/120000_60/oplog--raw.log",
    "chronicle/20261112/health/120000_60/health/parent-loss/active-generation.json",
];

struct Fixture {
    journal: tempfile::TempDir,
    _repository: tempfile::TempDir,
    destination: Destination,
    key: String,
    binary: PathBuf,
    /// Live writers held open through every restore on every platform; the
    /// unix cases also append through them and match them to the catalog.
    _logs: Vec<RefCell<OplogWriter>>,
    _leases: Vec<FileLease>,
    extra_controls: &'static [&'static str],
}

impl Fixture {
    /// A journal, backed up, then lived in: changed, added to and removed from.
    fn lived_in() -> Self {
        Self::lived_in_with_controls(&[])
    }

    fn lived_in_with_controls(extra_controls: &'static [&'static str]) -> Self {
        let binary = PathBuf::from(
            std::env::var_os("SOLSTONE_NATIVE_RESTIC").expect("native restic required"),
        );
        let journal = tempfile::tempdir().unwrap();
        let root = journal.path();
        let stored = solstone_core_backup::generate_and_store_keys(root).unwrap();
        let key = parse_recovery_key(&stored.recovery_key).unwrap();
        let repository = tempfile::tempdir().unwrap();
        let mut destination = destination();
        destination.repository = repository.path().join("r").to_string_lossy().into_owned();
        let restic = |args: &[&str]| {
            let args: Vec<String> = args.iter().map(|arg| (*arg).to_owned()).collect();
            let output = run_restic(
                &crate::runner::SystemToolRunner,
                &args,
                &destination.repository,
                &key,
                binary.as_path(),
                None,
                false,
                None,
                None,
                &[],
            )
            .unwrap();
            assert_eq!(output.returncode, 0, "{args:?}");
        };
        restic(&["init"]);

        write(root, "notes/same.md", "same");
        write(root, "notes/changed.md", "as backed up");
        write(root, "notes/removed-since.md", "still here then");
        write(root, "config/removals/old.json", "old entry");
        write(
            root,
            "chronicle/20260101/s/090000_300/audio.flac",
            "the recording",
        );
        write(root, "entities/cache/entity.json", "owner cache");
        write(root, "cache/model", "snapshot's model");
        write(root, ".trash/kept/item.json", "trashed before the backup");
        for path in AUTHORITY.iter().chain(LEASES) {
            write(root, path, "foreign source authority");
        }
        for path in OWNER_CONTROLS.iter().chain(extra_controls) {
            write(root, path, "owner original");
        }
        let instant = solstone_core_time::parse_rfc3339("2026-11-12T12:00:00+00:00").unwrap();
        let opened = solstone_core_journal_io::JournalRoot::open(root).unwrap();
        let mut older_log = create_oplog_at(
            solstone_core_journal_io::JournalRoot::open(root).unwrap(),
            "service",
            "supervisor",
            OplogFormat::Log,
            &instant,
        )
        .unwrap();
        older_log
            .append_bytes_checked(b"before snapshot\n", &|| Ok(()))
            .unwrap();
        restic(&["backup", &root.display().to_string()]);
        older_log
            .append_bytes_checked(b"destination before restore\n", &|| Ok(()))
            .unwrap();
        let mut newer_log =
            create_oplog_at(opened, "sense", "sense", OplogFormat::Log, &instant).unwrap();
        newer_log
            .append_bytes_checked(b"destination before restore\n", &|| Ok(()))
            .unwrap();
        for path in AUTHORITY.iter().chain(LEASES) {
            write(root, path, "destination authority");
        }
        let leases = LEASES
            .iter()
            .map(|path| {
                acquire_file_lease(root.join(path), LeaseOptions::default())
                    .unwrap()
                    .unwrap()
            })
            .collect();
        for path in OWNER_CONTROLS.iter().chain(extra_controls) {
            write(root, path, "edited owner original");
        }

        write(root, "notes/changed.md", "edited since");
        write(root, "notes/newer.md", "written since");
        write(root, "notes/deep/er/newest.md", "written since, deeper");
        fs::remove_file(root.join("notes/removed-since.md")).unwrap();
        write(root, "config/removals/newer.json", "newer entry");
        fs::remove_file(root.join("chronicle/20260101/s/090000_300/audio.flac")).unwrap();
        write(root, "chronicle/20260101/s/090000_300/tombstone.json", "{}");
        write(root, "entities/cache/entity.json", "changed owner cache");
        write(root, "cache/model", "this computer's model");
        write(root, "health/service.log", "this computer's log");
        write(root, ".trash/since/item.json", "trashed since the backup");
        Self {
            journal,
            _repository: repository,
            destination,
            key,
            binary,
            _logs: vec![RefCell::new(older_log), RefCell::new(newer_log)],
            _leases: leases,
            extra_controls,
        }
    }

    fn restic(&self, args: &[&str]) -> crate::runner::ResticResult {
        let args: Vec<String> = args.iter().map(|arg| (*arg).to_owned()).collect();
        let output = run_restic(
            &crate::runner::SystemToolRunner,
            &args,
            &self.destination.repository,
            &self.key,
            self.binary.as_path(),
            None,
            args[0] == "snapshots",
            None,
            None,
            &[],
        )
        .unwrap();
        assert_eq!(output.returncode, 0, "{args:?}");
        output
    }

    /// Every snapshot as (time, tags), oldest first.
    fn snapshots(&self) -> Vec<(String, Vec<String>)> {
        let listed = self.restic(&["snapshots"]).json.unwrap();
        let mut found: Vec<(String, Vec<String>)> = listed
            .as_array()
            .unwrap()
            .iter()
            .map(|entry| {
                let tags = entry["tags"].as_array().map_or_else(Vec::new, |tags| {
                    tags.iter()
                        .map(|tag| tag.as_str().unwrap().to_owned())
                        .collect()
                });
                (entry["time"].as_str().unwrap().to_owned(), tags)
            })
            .collect();
        found.sort();
        found
    }

    fn snapshot_id(&self) -> String {
        let output = run_restic(
            &crate::runner::SystemToolRunner,
            &["snapshots".to_owned()],
            &self.destination.repository,
            &self.key,
            self.binary.as_path(),
            None,
            true,
            None,
            None,
            &[],
        )
        .unwrap();
        output.json.unwrap()[0]["id"].as_str().unwrap().to_owned()
    }

    /// Kills a restic that has the repository to itself, which leaves its lock.
    fn leave_a_killed_lock(&self) {
        let locks = Path::new(&self.destination.repository).join("locks");
        let locked = || fs::read_dir(&locks).unwrap().next().is_some();
        let mut check = std::process::Command::new(&self.binary)
            .args(["-r", &self.destination.repository, "--no-cache"])
            .args(["--limit-download", "1", "check", "--read-data"])
            .env("RESTIC_PASSWORD", &self.key)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .unwrap();
        while !locked() {
            assert!(check.try_wait().unwrap().is_none(), "it ended unlocked");
            std::thread::sleep(Duration::from_millis(5));
        }
        check.kill().unwrap();
        check.wait().unwrap();
        assert!(locked());
    }

    // The synthetic source and destination share a path so we can exercise
    // open writers. Simulate a new destination once, never on a retry.
    fn begin_setup(&self) {
        let root = self.journal.path();
        if !restore_sweep::is_init_restore(root) {
            fs::remove_file(root.join("config/journal.json")).unwrap();
            restore_sweep::mark_init_restore(root).unwrap();
        }
    }

    fn restore_mobile(&self, runner: &Restic, drained: &Cell<usize>) -> RestoreOutcome {
        let clock = TestClock;
        let maintenance = Maintenance;
        let services = BackupServices {
            restic: Some(self.binary.as_path().into()),
            ..services(runner, &clock, &maintenance)
        };
        let mut drain = || {
            drained.set(drained.get() + 1);
            Ok(())
        };
        restore_mobile_journal(
            Arc::new(solstone_core_journal_io::JournalRoot::open(self.journal.path()).unwrap()),
            &services,
            &Recorder::new(),
            self.destination.clone(),
            &self.key,
            MobileRestoreIdentity::Byo,
            MobileSelection {
                snapshot_id: self.snapshot_id(),
                subtree: self.journal.path().display().to_string(),
            },
            false,
            &mut drain,
        )
    }

    fn restore(&self, runner: &Restic) -> RestoreOutcome {
        self.begin_setup();
        let drained = Cell::new(0);
        self.restore_mobile(runner, &drained)
    }

    fn assert_is_the_snapshot(&self) {
        let root = self.journal.path();
        for path in self.extra_controls {
            assert_eq!(read(root, path), "owner original", "{path}");
        }
        assert_eq!(read(root, "notes/same.md"), "same");
        assert_eq!(read(root, "notes/changed.md"), "as backed up");
        assert_eq!(read(root, "notes/removed-since.md"), "still here then");
        assert!(!root.join("notes/newer.md").exists());
        assert!(!root.join("notes/deep").exists());
        // Removal history is the snapshot's.
        assert_eq!(read(root, "config/removals/old.json"), "old entry");
        assert!(!root.join("config/removals/newer.json").exists());
        // A tombstone over a recording the snapshot holds leaves with the rest.
        assert_eq!(
            read(root, "chronicle/20260101/s/090000_300/audio.flac"),
            "the recording"
        );
        assert!(
            !root
                .join("chronicle/20260101/s/090000_300/tombstone.json")
                .exists()
        );
        // Only the top-level cache is this computer's.
        assert_eq!(read(root, "entities/cache/entity.json"), "owner cache");
        assert_eq!(read(root, "cache/model"), "this computer's model");
        assert_eq!(read(root, "health/service.log"), "this computer's log");
        for path in OWNER_CONTROLS.iter().chain(self.extra_controls) {
            assert_eq!(read(root, path), "owner original", "{path}");
        }
        // The trash is the snapshot's too.
        assert_eq!(
            read(root, ".trash/kept/item.json"),
            "trashed before the backup"
        );
        assert!(!root.join(".trash/since").exists());
    }
}

fn is_ok(outcome: &RestoreOutcome) {
    assert_eq!(
        (outcome.status.as_str(), outcome.reason_code.as_deref()),
        ("ok", None)
    );
}

#[test]
#[ignore = "requires native restic; set SOLSTONE_NATIVE_RESTIC"]
fn a_restore_during_setup_makes_the_journal_the_snapshot() {
    let fixture = Fixture::lived_in();
    is_ok(&fixture.restore(&Restic::stopping(Stop::Never)));
    fixture.assert_is_the_snapshot();
    assert!(!restore_sweep::is_init_restore(fixture.journal.path()));
}

#[test]
#[ignore = "requires native restic; set SOLSTONE_NATIVE_RESTIC"]
fn a_stop_anywhere_ends_the_same() {
    for stop in [
        Stop::BeforeRestore,
        Stop::AfterRestore,
        Stop::ReportAfterRestore,
    ] {
        let fixture = Fixture::lived_in();
        let stopped = fixture.restore(&Restic::stopping(stop));
        assert_eq!(stopped.status, "error");
        assert!(matches!(
            read_whole_journal_restore(fixture.journal.path()),
            WholeJournalRestoreReadiness::Pending(_)
        ));
        is_ok(&fixture.restore(&Restic::stopping(Stop::Never)));
        fixture.assert_is_the_snapshot();
        assert!(matches!(
            read_whole_journal_restore(fixture.journal.path()),
            WholeJournalRestoreReadiness::Absent
        ));
    }
}

#[test]
#[ignore = "requires native restic; set SOLSTONE_NATIVE_RESTIC"]
fn a_failed_restore_or_check_removes_nothing() {
    for stop in [Stop::RestoreFails, Stop::CheckFails] {
        let fixture = Fixture::lived_in();
        let outcome = fixture.restore(&Restic::stopping(stop));
        assert_eq!(outcome.status, "error");
        let root = fixture.journal.path();
        assert_eq!(read(root, "notes/newer.md"), "written since");
        assert!(matches!(
            read_whole_journal_restore(root),
            WholeJournalRestoreReadiness::Pending(_)
        ));
    }
}

#[cfg(unix)]
#[test]
#[ignore = "requires native restic; set SOLSTONE_NATIVE_RESTIC"]
fn unsafe_log_selection_never_starts_the_restore_child() {
    use std::os::unix::fs::symlink;
    let fixture = Fixture::lived_in();
    let root = fixture.journal.path();
    let outside = tempfile::tempdir().unwrap();
    fs::write(outside.path().join("owner.txt"), "untouched").unwrap();
    fs::rename(root.join("chronicle"), root.join("original-chronicle")).unwrap();
    symlink(outside.path(), root.join("chronicle")).unwrap();
    let runner = Restic::stopping(Stop::Never);
    let outcome = fixture.restore(&runner);
    assert_eq!(outcome.status, "error");
    assert_eq!(runner.restores.get(), 0);
    assert_eq!(read(root, "notes/changed.md"), "edited since");
    assert_eq!(read(root, "notes/newer.md"), "written since");
    assert_eq!(
        fs::read_to_string(outside.path().join("owner.txt")).unwrap(),
        "untouched"
    );
    // Restore the safe namespace before the readiness reader inspects it.
    fs::remove_file(root.join("chronicle")).unwrap();
    fs::rename(root.join("original-chronicle"), root.join("chronicle")).unwrap();
    assert!(restore_sweep::is_init_restore(root));
    is_ok(&fixture.restore(&Restic::stopping(Stop::Never)));
    fixture.assert_is_the_snapshot();
}

#[test]
#[ignore = "requires native restic; set SOLSTONE_NATIVE_RESTIC"]
fn without_the_marker_a_restore_stays_an_overlay() {
    let fixture = Fixture::lived_in();
    let root = fixture.journal.path();
    assert!(!restore_sweep::is_init_restore(root));
    is_ok(&fixture.restore_mobile(&Restic::stopping(Stop::Never), &Cell::new(0)));
    assert_eq!(read(root, "notes/changed.md"), "as backed up");
    assert_eq!(read(root, "notes/newer.md"), "written since");
}

#[test]
#[ignore = "requires native restic; set SOLSTONE_NATIVE_RESTIC"]
fn restoring_an_older_backup_keeps_the_newer_one_through_the_first_prune() {
    verify_older_restore_history(false);
}

#[test]
#[ignore = "requires native restic; set SOLSTONE_NATIVE_RESTIC"]
fn provisional_hosted_restore_keeps_the_newer_backup_through_the_first_prune() {
    verify_older_restore_history(true);
}

fn verify_older_restore_history(provisional: bool) {
    let fixture = Fixture::lived_in();
    let older = fixture.snapshot_id();
    let root = fixture.journal.path();
    // The journal backs up again as it was lived in: the newest backup.
    fixture.restic(&["backup", &root.display().to_string()]);
    let before = fixture.snapshots();
    assert_eq!(before.len(), 2);
    let newest = before[1].0.clone();
    let archive = provisional.then(|| {
        use solstone_core_backup::archive_readback::OFFLOAD_ARCHIVE_TAG;
        let source = tempfile::tempdir().unwrap();
        fs::write(source.path().join("recording.flac"), b"only archived copy").unwrap();
        fixture.restic(&[
            "backup",
            "--tag",
            OFFLOAD_ARCHIVE_TAG,
            source.path().to_str().unwrap(),
        ]);
        let archived = fixture
            .restic(&["snapshots", "--tag", OFFLOAD_ARCHIVE_TAG])
            .json
            .unwrap();
        // Keep the original snapshot ID as the journal's offload register does.
        format!(
            "{}:{}",
            archived[0]["id"].as_str().unwrap(),
            archived[0]["paths"][0].as_str().unwrap()
        )
    });

    // The older one is restored, then the restored journal backs up and
    // prunes within the same hour, as its scheduler does in its first minute.
    let runner = Restic::stopping(Stop::Never);
    if provisional {
        fixture.begin_setup();
        let clock = TestClock;
        let maintenance = Maintenance;
        let services = BackupServices {
            restic: Some(fixture.binary.as_path().into()),
            ..services(&runner, &clock, &maintenance)
        };
        let binding = HostedBinding {
            account_id: "fixture-account".into(),
            instance_id: "fixture-journal".into(),
            bucket: "fixture-bucket".into(),
            prefix: "fixture/".into(),
            broker_endpoint: "https://services.solstone.app".into(),
            broker_token: "successor".into(),
        };
        let identity = MobileRestoreIdentity::Hosted {
            account_id: binding.account_id.clone(),
            instance_id: binding.instance_id.clone(),
            bucket: binding.bucket.clone(),
            prefix: binding.prefix.clone(),
        };
        let outcome = restore_hosted_with_confirmation(
            Arc::new(solstone_core_journal_io::JournalRoot::open(root).unwrap()),
            &services,
            &Recorder::new(),
            fixture.destination.clone(),
            &fixture.key,
            identity,
            Some(MobileSelection {
                snapshot_id: older,
                subtree: root.display().to_string(),
            }),
            &mut || Ok(()),
            &|_| Ok(()),
            &|path| {
                assert_eq!(read(path, "notes/changed.md"), "as backed up");
                fixture.leave_a_killed_lock();
                Ok((binding.clone(), fixture.destination.clone()))
            },
        );
        is_ok(&outcome);
        assert_eq!(
            solstone_core_backup::load_hosted_binding(root).as_ref(),
            Some(&binding)
        );
    } else {
        is_ok(&fixture.restore(&runner));
    }
    fixture.assert_is_the_snapshot();
    solstone_core_backup::set_enabled(root, true).unwrap();
    // The journal's own key opens the repository for its backups and prunes.
    let config = solstone_core_backup::get_backup_config(root).unwrap();
    let daily = tempfile::NamedTempFile::new().unwrap();
    fs::write(daily.path(), config["daily_key"].as_str().unwrap()).unwrap();
    fixture.restic(&[
        "key",
        "add",
        "--new-password-file",
        &daily.path().display().to_string(),
    ]);
    fixture.restic(&["backup", &root.display().to_string()]);
    let clock = TestClock;
    let maintenance = Maintenance;
    let runner = crate::runner::SystemToolRunner;
    let services = BackupServices {
        restic: Some(fixture.binary.as_path().into()),
        ..services(&runner, &clock, &maintenance)
    };
    let pruned = crate::engine::run_prune(root, &services);
    assert_eq!(
        (pruned.status.as_str(), pruned.error_reason.as_deref()),
        ("ok", None)
    );

    let after = fixture.snapshots();
    assert!(
        after.iter().any(|(time, tags)| *time == newest
            && *tags == [crate::engine::KEPT_BEFORE_RESTORE_TAG.to_owned()]),
        "the backup newer than the one restored survives rotation: {after:?}"
    );
    assert_eq!(after.len(), 3 + usize::from(archive.is_some()), "{after:?}");
    if let Some(archive) = archive {
        let recovered = tempfile::tempdir().unwrap();
        fixture.restic(&[
            "restore",
            &archive,
            "--target",
            recovered.path().to_str().unwrap(),
        ]);
        assert_eq!(
            fs::read(recovered.path().join("recording.flac")).unwrap(),
            b"only archived copy"
        );
    }
}

/// Leaves a killed restic's lock in the way of one step.
struct KilledBefore<'a> {
    fixture: &'a Fixture,
    step: &'static str,
    met: Cell<bool>,
}

impl ToolRunner for KilledBefore<'_> {
    fn run(&self, request: &ToolRequest<'_>) -> io::Result<ToolOutput> {
        let argv: Vec<String> = request
            .argv
            .iter()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect();
        if locks::step(&argv) == self.step && !self.met.replace(true) {
            self.fixture.leave_a_killed_lock();
        }
        Restic::execute(request)
    }
}

#[test]
#[ignore = "requires native restic; set SOLSTONE_NATIVE_RESTIC"]
fn a_restore_gets_past_the_lock_of_a_restic_that_was_killed() {
    for step in ["snapshots", "restore", "check", "sweep"] {
        let fixture = Fixture::lived_in();
        fixture.begin_setup();
        let runner = KilledBefore {
            fixture: &fixture,
            step,
            met: Cell::new(false),
        };
        let clock = TestClock;
        let maintenance = Maintenance;
        let outcome = restore_during_setup(
            fixture.journal.path(),
            &BackupServices {
                restic: Some(fixture.binary.as_path().into()),
                ..services(&runner, &clock, &maintenance)
            },
            &Recorder::new(),
            fixture.destination.clone(),
            &fixture.key,
        );
        assert!(runner.met.get(), "{step}");
        is_ok(&outcome);
        fixture.assert_is_the_snapshot();
    }
}

#[cfg(unix)]
#[test]
#[ignore = "requires native restic; set SOLSTONE_NATIVE_RESTIC"]
fn legacy_restore_and_retry_keep_live_authority_and_original_log_writers() {
    use std::io::{Read, Seek, SeekFrom};
    use std::os::unix::fs::MetadataExt;
    for stop in [Stop::Never, Stop::AfterRestore] {
        let fixture = Fixture::lived_in();
        let root = fixture.journal.path();
        let identities: Vec<_> = LEASES
            .iter()
            .map(|p| {
                let m = fs::metadata(root.join(p)).unwrap();
                (m.dev(), m.ino())
            })
            .collect();
        let check_runtime = || {
            for path in AUTHORITY.iter().chain(LEASES) {
                assert_eq!(read(root, path), "destination authority", "{path}");
            }
            for (path, identity) in LEASES.iter().zip(&identities) {
                let m = fs::metadata(root.join(path)).unwrap();
                assert_eq!((m.dev(), m.ino()), *identity, "{path}");
                assert!(
                    acquire_file_lease(
                        root.join(path),
                        LeaseOptions {
                            attempts: 1,
                            ..LeaseOptions::default()
                        }
                    )
                    .unwrap()
                    .is_none(),
                    "a real contender must remain excluded: {path}"
                );
            }
            for log in &fixture._logs {
                log.borrow_mut()
                    .append_bytes_checked(b"destination after restore\n", &|| Ok(()))
                    .unwrap();
            }
            let catalog = catalog_oplogs(
                solstone_core_journal_io::JournalRoot::open(root).unwrap(),
                &[jiff::civil::date(2026, 11, 12)],
            )
            .unwrap();
            assert_eq!(catalog.entries().len(), 2);
            for (entry, mut file) in catalog.into_catalogued_entries() {
                file.seek(SeekFrom::Start(entry.payload_offset() as u64))
                    .unwrap();
                let mut bytes = String::new();
                file.read_to_string(&mut bytes).unwrap();
                assert!(
                    bytes.contains("destination before restore"),
                    "{:?}",
                    entry.leaf()
                );
                assert!(
                    bytes.contains("destination after restore"),
                    "{:?}",
                    entry.leaf()
                );
                assert!(
                    fixture
                        ._logs
                        .iter()
                        .any(|writer| writer.borrow().identity() == entry.identity())
                );
            }
        };
        let outcome = fixture.restore(&Restic::stopping(stop));
        if stop == Stop::AfterRestore {
            assert_eq!(outcome.status, "error");
            // Real copy has changed ordinary owner bytes before this failure.
            assert_eq!(read(root, "notes/changed.md"), "as backed up");
            assert!(matches!(
                read_whole_journal_restore(root),
                WholeJournalRestoreReadiness::Pending(_)
            ));
            check_runtime();
            is_ok(&fixture.restore(&Restic::stopping(Stop::Never)));
        } else {
            is_ok(&outcome);
        }
        check_runtime();
        fixture.assert_is_the_snapshot();
        assert!(matches!(
            read_whole_journal_restore(root),
            WholeJournalRestoreReadiness::Absent
        ));
    }
}

#[cfg(unix)]
#[test]
#[ignore = "requires native restic; set SOLSTONE_NATIVE_RESTIC"]
fn typed_log_selection_preserves_owner_history_and_sweeps_log_named_owner_entries() {
    use std::os::unix::fs::symlink;
    const LOG: &str = "oplog--cortex~1ee11af4ed5d63caf142a30a96ba124b--20260901T164233.381904Z--8f03cabead7e441d83f6c92b2d89a021--daily-think~7df259e6285645a5f9ea769caa484e07.log";
    let fixture = Fixture::lived_in_with_controls(&[
        "chronicle/20261112/health/oplog--not-a-name.log",
        "chronicle/20261112/health/oplog--cortex~1ee11af4ed5d63caf142a30a96ba124b--20260901T164233.381904Z--8f03cabead7e441d83f6c92b2d89a021--daily-think~7df259e6285645a5f9ea769caa484e07.jsonl",
        "chronicle/20261112/health/oplog--cortex~1ee11af4ed5d63caf142a30a96ba124b--20260901T164233.381904Z--8f03cabead7e441d83f6c92b2d89a022--daily-think~7df259e6285645a5f9ea769caa484e07.log/owner.txt",
    ]);
    let root = fixture.journal.path();
    let absent = root.join("chronicle/20261112/health").join(LOG);
    fs::create_dir(&absent).unwrap();
    fs::write(absent.join("newer.txt"), "newer owner content").unwrap();
    let external = tempfile::TempDir::new().unwrap();
    let original = external.path().join("owner.txt");
    fs::write(&original, "unchanged").unwrap();
    let link = absent.with_file_name(LOG.replace("8f03cabe", "8f03cabf"));
    symlink(&original, &link).unwrap();
    is_ok(&fixture.restore(&Restic::stopping(Stop::Never)));
    fixture.assert_is_the_snapshot();
    assert!(!absent.exists());
    assert!(fs::symlink_metadata(&link).is_err());
    assert_eq!(fs::read_to_string(original).unwrap(), "unchanged");
}

#[cfg(unix)]
#[test]
#[ignore = "requires native restic; set SOLSTONE_NATIVE_RESTIC"]
fn late_log_writers_and_private_exclusion_files_survive_until_child_settlement() {
    use std::io::{Read, Seek, SeekFrom};
    for stop in [Stop::Never, Stop::BeforeRestore, Stop::AfterRestore] {
        let fixture = Fixture::lived_in();
        let runner = Restic::stopping(stop);
        runner.make_late_log.set(true);
        let outcome = fixture.restore(&runner);
        assert_eq!(
            outcome.status,
            if stop == Stop::Never { "ok" } else { "error" }
        );
        assert!(!runner.exclusions.borrow().is_empty());
        for path in runner.exclusions.borrow().iter() {
            assert!(
                !path.exists(),
                "exclusion file removed after child: {path:?}"
            );
        }
        let mut late = runner.late_log.borrow_mut();
        let writer = late.as_mut().unwrap();
        writer
            .append_bytes_checked(b"late after restore\n", &|| Ok(()))
            .unwrap();
        let catalog = catalog_oplogs(
            solstone_core_journal_io::JournalRoot::open(fixture.journal.path()).unwrap(),
            &[jiff::civil::date(2026, 11, 12)],
        )
        .unwrap();
        let (_, mut file) = catalog
            .into_catalogued_entries()
            .into_iter()
            .find(|(entry, _)| entry.identity() == writer.identity())
            .expect("late original writer remains discoverable");
        file.seek(SeekFrom::Start(0)).unwrap();
        let mut bytes = String::new();
        file.read_to_string(&mut bytes).unwrap();
        assert!(bytes.contains("late before restore") && bytes.contains("late after restore"));
    }
}

#[test]
#[ignore = "requires native restic; set SOLSTONE_NATIVE_RESTIC"]
fn interrupted_replacement_survives_setup_changes() {
    use crate::destination_edit::{EditConfirmations, edit_destination};
    use solstone_core_backup::{
        clear_backup_config, generate_and_store_keys, get_keys, set_destination, set_enabled,
    };
    let binary = PathBuf::from(std::env::var_os("SOLSTONE_NATIVE_RESTIC").unwrap());
    let restic = binary.as_path();
    for change in ["leave", "credentials", "move", "restart", "copy"] {
        let tmp = tempfile::tempdir().unwrap();
        let source = tmp.path().join("source");
        fs::create_dir(&source).unwrap();
        let runner = Restic::stopping(Stop::BeforeRemoval);
        let mut tools = services(&runner, &TestClock, &Maintenance);
        tools.restic = Some(restic.into());
        let mut first = destination();
        first.repository = tmp.path().join("first").to_string_lossy().into_owned();
        let old = generate_and_store_keys(&source).unwrap();
        set_destination(&source, &first).unwrap();
        crate::repo::init_repository(&runner, &first, &old.daily_key, &old.recovery_key, restic)
            .unwrap();
        set_enabled(&source, true).unwrap();
        assert_eq!(crate::rotate_recovery_key(&source, &tools).status, "error");
        assert!(runner.stop.get() == Stop::Never);
        let saved = get_keys(&source).unwrap().unwrap();
        assert_ne!(saved.recovery_key, old.recovery_key);
        let old_access = |d: &Destination| {
            crate::validate_destination(
                &runner,
                d,
                &old.recovery_key,
                restic,
                Some(Duration::from_secs(30)),
            )
            .unwrap()
            .reason_code
        };
        assert_eq!(old_access(&first), "repo_exists");
        let edit = |d: &Destination| {
            edit_destination(
                &runner,
                &source,
                d,
                restic,
                EditConfirmations {
                    new_repository: true,
                    existing_backup: true,
                },
            )
            .unwrap();
        };
        let mut active = first.clone();
        match change {
            "credentials" => {
                runner.expired.set(true);
                assert_ne!(old_access(&first), "repo_exists");
                active
                    .credentials
                    .insert("access_key_id".into(), "renewed".into());
                edit(&active);
            }
            "move" | "copy" | "leave" => {
                let next = tmp.path().join("second");
                if change == "move" {
                    let mut earlier = first.clone();
                    earlier.repository = tmp.path().join("earlier").to_string_lossy().into_owned();
                    crate::repo::init_repository(
                        &runner,
                        &earlier,
                        &old.daily_key,
                        &old.recovery_key,
                        restic,
                    )
                    .unwrap();
                    runner.stop.set(Stop::TimeoutOnce);
                    assert!(matches!(
                        edit_destination(
                            &runner,
                            &source,
                            &earlier,
                            restic,
                            EditConfirmations {
                                new_repository: true,
                                existing_backup: true
                            }
                        ),
                        Err(crate::destination_edit::DestinationEditRefusal::Unusable(_))
                    ));
                    assert!(matches!(
                        edit_destination(
                            &runner,
                            &source,
                            &earlier,
                            restic,
                            EditConfirmations {
                                new_repository: true,
                                existing_backup: true
                            }
                        ),
                        Err(
                            crate::destination_edit::DestinationEditRefusal::SetupFailed {
                                reason: "backup_setup_changed",
                                ..
                            }
                        )
                    ));
                    assert!(
                        solstone_core_backup::get_destination(&source)
                            .unwrap()
                            .unwrap()
                            == first
                    );
                }
                if change == "copy" {
                    // Empty restic repository, including the very same key files.
                    fs::create_dir(&next).unwrap();
                    for entry in fs::read_dir(&first.repository).unwrap() {
                        let entry = entry.unwrap();
                        let path = next.join(entry.file_name());
                        if entry.file_type().unwrap().is_dir() {
                            fs::create_dir(path).unwrap();
                        } else {
                            fs::copy(entry.path(), path).unwrap();
                        }
                    }
                    for byte in 0..=255 {
                        fs::create_dir_all(next.join(format!("data/{byte:02x}"))).unwrap();
                    }
                    let candidate = crate::repo::capture_rotation_key_id(
                        &runner,
                        &first,
                        &saved.recovery_key,
                        restic,
                        Some(Duration::from_secs(30)),
                    )
                    .unwrap();
                    for entry in fs::read_dir(Path::new(&first.repository).join("keys")).unwrap() {
                        let entry = entry.unwrap();
                        // Copy as it stood *before* the replacement started.
                        if entry.file_name().to_string_lossy() != candidate {
                            fs::copy(entry.path(), next.join("keys").join(entry.file_name()))
                                .unwrap();
                        }
                    }
                }
                active.repository = next.to_string_lossy().into_owned();
                edit(&active);
            }
            _ => {
                clear_backup_config(&source).unwrap();
                let new = generate_and_store_keys(&source).unwrap();
                assert_ne!(new.daily_key, old.daily_key);
                set_destination(&source, &active).unwrap();
                crate::init_own_repository(
                    &source,
                    &runner,
                    &active,
                    &new.daily_key,
                    &new.recovery_key,
                    restic,
                    true,
                )
                .unwrap();
                set_enabled(&source, true).unwrap();
            }
        }
        let save = |label: &str| {
            write(&source, "notes/example.txt", label);
            let dest = solstone_core_backup::get_destination(&source)
                .unwrap()
                .unwrap();
            let prepared = crate::engine::prepare_backup_args(&source).unwrap();
            let result = run_restic(
                &runner,
                &prepared.args,
                &dest.repository,
                &get_keys(&source).unwrap().unwrap().daily_key,
                restic,
                None,
                true,
                None,
                Some(Duration::from_secs(60)),
                &[],
            )
            .unwrap();
            assert_eq!(result.returncode, 0);
            crate::engine::snapshot_id(result.json.as_ref()).unwrap()
        };
        let restore = |d: &Destination, label: &str| {
            let fresh = tmp.path().join(label);
            fs::create_dir(&fresh).unwrap();
            let result = restore_during_setup(
                &fresh,
                &tools,
                &Recorder::new(),
                d.clone(),
                &saved.recovery_key,
            );
            assert_eq!(result.status, "ok", "{change} {label} {result:?}");
            assert_eq!(read(&fresh, "notes/example.txt"), label);
            assert!(
                !get_backup_config(&fresh)
                    .unwrap()
                    .contains_key("pending_key_revocation")
            );
            fresh
        };
        let finish = |d: &Destination| {
            let result = crate::rotate_recovery_key(&source, &tools);
            assert_eq!(result.status, "ok", "{change} {result:?}");
            assert_eq!(result.recovery_key.as_ref(), Some(&saved.recovery_key));
            assert_eq!(old_access(d), "auth_failed");
        };
        save("interim");
        finish(&active);
        let restored = restore(&active, "interim");
        let before = save("after");
        restore(&active, "after");
        if change == "leave" {
            use crate::rotation::rotate_with_answer;
            let state = get_backup_config(&source).unwrap();
            let (answer, _) = solstone_core_backup::left_behind_question(&state, None).unwrap();
            let original = state["deferred_key_revocation"]["original_key_id"]
                .as_str()
                .unwrap();
            for reply in [None, Some("wrong")] {
                assert_ne!(rotate_with_answer(&source, &tools, reply).status, "ok");
                assert_eq!(get_backup_config(&source).unwrap(), state);
            }
            runner.stop.set(Stop::BeforeRemoval);
            let interrupted = rotate_with_answer(&source, &tools, Some(&answer));
            assert_eq!(interrupted.status, "error");
            let staged = get_backup_config(&source).unwrap();
            assert!(staged.get("deferred_key_revocation").is_none());
            assert_eq!(
                staged["pending_key_revocation"]["execution"]["repository"],
                active.repository
            );
            assert_eq!(staged["left_behind_key_ids"][0], original);
            assert_ne!(
                rotate_with_answer(&source, &tools, Some(&answer)).status,
                "ok"
            );
            let next = crate::rotate_recovery_key(&source, &tools);
            assert_eq!(next.status, "ok", "{next:?}");
            let latest = next.recovery_key.unwrap();
            assert_ne!(latest, saved.recovery_key);
            let lookup = |dest: &Destination, password: &str| {
                crate::repo::strict_key_list(
                    &runner,
                    dest,
                    password,
                    restic,
                    Some(Duration::from_secs(30)),
                )
            };
            assert!(lookup(&active, &saved.recovery_key).is_err());
            save("again");
            let fresh = tmp.path().join("older");
            fs::create_dir(&fresh).unwrap();
            restore_sweep::mark_init_restore(&fresh).unwrap();
            let root = Arc::new(solstone_core_journal_io::JournalRoot::open(&fresh).unwrap());
            let result = restore_mobile_journal(
                root,
                &tools,
                &Recorder::new(),
                active.clone(),
                &latest,
                MobileRestoreIdentity::Byo,
                MobileSelection {
                    snapshot_id: before,
                    subtree: crate::restic_tree_path(&source),
                },
                false,
                &mut || Ok(()),
            );
            assert_eq!(result.status, "ok", "{result:?}");
            assert_eq!(read(&fresh, "notes/example.txt"), "after");
            let installed = get_backup_config(&fresh).unwrap();
            assert!(installed.get("deferred_key_revocation").is_none());
            assert_eq!(installed["left_behind_key_ids"][0], original);
            for removed in [false, true] {
                if removed {
                    // Also cover a change interrupted between removal and clearing the note.
                    crate::repo::remove_rotation_key(
                        &runner,
                        &first,
                        &old.daily_key,
                        original,
                        restic,
                        Some(Duration::from_secs(30)),
                        &solstone_core_backup::archive_admission::ArchiveCancellation::new(),
                    )
                    .unwrap();
                }
                let inventory = || {
                    let mut keys = lookup(&first, &saved.recovery_key).unwrap();
                    keys.sort();
                    keys
                };
                let prior = inventory();
                assert!(
                    edit_destination(
                        &runner,
                        &source,
                        &first,
                        restic,
                        EditConfirmations {
                            new_repository: true,
                            existing_backup: true
                        }
                    )
                    .is_err()
                );
                assert_eq!(inventory(), prior);
                assert!(
                    solstone_core_backup::get_destination(&source)
                        .unwrap()
                        .unwrap()
                        == active
                );
            }
            // Isolate the ID check: both current keys work on this repository.
            let id = crate::repo::capture_rotation_key_id(
                &runner,
                &active,
                &latest,
                restic,
                Some(Duration::from_secs(30)),
            )
            .unwrap();
            crate::repo::add_recovery_key(
                &runner,
                &active,
                &old.daily_key,
                &old.recovery_key,
                restic,
                Some(Duration::from_secs(30)),
            )
            .unwrap();
            let added = crate::repo::capture_rotation_key_id(
                &runner,
                &active,
                &old.recovery_key,
                restic,
                Some(Duration::from_secs(30)),
            )
            .unwrap();
            assert_ne!(id, added);
            let history = [original.to_owned(), added.clone()];
            let check = || {
                crate::repo::check_rejoin(
                    &runner,
                    &active,
                    &old.daily_key,
                    &latest,
                    restic.into(),
                    &history,
                )
            };
            assert!(check().is_err());
            crate::repo::remove_rotation_key(
                &runner,
                &active,
                &old.daily_key,
                &added,
                restic,
                Some(Duration::from_secs(30)),
                &solstone_core_backup::archive_admission::ArchiveCancellation::new(),
            )
            .unwrap();
            check().unwrap();
            let mut fresh_place = active.clone();
            fresh_place.repository = tmp.path().join("fresh").to_string_lossy().into_owned();
            edit(&fresh_place);
        }
        if change == "restart" {
            // The original daily key is a sibling, not the retirement target.
            assert_eq!(
                crate::validate_destination(
                    &runner,
                    &first,
                    &old.daily_key,
                    restic,
                    Some(Duration::from_secs(30))
                )
                .unwrap()
                .reason_code,
                "repo_exists"
            );
        }
        if change == "move" || change == "copy" {
            assert_eq!(old_access(&first), "repo_exists");
            assert!(
                get_backup_config(&restored)
                    .unwrap()
                    .contains_key("deferred_key_revocation")
            );
            edit(&first);
            finish(&first);
            save("back");
            restore(&first, "back");
        }
    }
}

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use solstone_core_system::process::{
    InstanceVerdict, ProcessInstance, ProcessInstanceSource, SystemProcessInstanceSource,
};

#[cfg(windows)]
pub(super) fn installed_tools(restic: &Path, rclone: &Path, _workspace: &Path) {
    let found = solstone_core_backup_runtime::windows_tool::verify_package_and_get_tool(
        solstone_core_distribution::windows_payload::WINDOWS_RESTIC_WORKER,
    )
    .unwrap();
    assert_eq!(
        fs::canonicalize(found).unwrap(),
        fs::canonicalize(restic).unwrap()
    );
    let found = solstone_core_backup_runtime::windows_tool::verify_package_and_get_tool(
        solstone_core_distribution::windows_payload::WINDOWS_RCLONE_WORKER,
    )
    .unwrap();
    assert_eq!(
        fs::canonicalize(found).unwrap(),
        fs::canonicalize(rclone).unwrap()
    );
    println!("NATIVE_BACKUP_PACKAGE_TOOLS_NO_DOWNLOAD_OK");
}

#[cfg(not(windows))]
pub(super) fn installed_tools(_restic: &Path, _rclone: &Path, _workspace: &Path) {}

pub(super) fn poisoned_payload(restic: &Path, rclone: &Path, repository: &str) {
    use std::io::Write;
    let original_size = fs::metadata(rclone).unwrap().len();
    {
        let mut file = fs::OpenOptions::new().append(true).open(rclone).unwrap();
        file.write_all(b"fixture mutation").unwrap();
    }
    let result = run_restic(
        &SystemToolRunner,
        &["snapshots".into()],
        repository,
        "synthetic-poisoned-payload-secret",
        restic,
        None,
        true,
        None,
        Some(Duration::from_secs(2)),
        &[],
    );
    assert!(
        result.is_err(),
        "mutated admitted payload must fail before tool execution: {result:?}"
    );
    assert!(!format!("{result:?}").contains("synthetic-poisoned-payload-secret"));
    fs::OpenOptions::new()
        .write(true)
        .open(rclone)
        .unwrap()
        .set_len(original_size)
        .unwrap();
    let displaced = restic.with_extension("missing");
    fs::rename(restic, &displaced).unwrap();
    let result = run_restic(
        &SystemToolRunner,
        &["snapshots".into()],
        repository,
        "synthetic-missing-payload-secret",
        restic,
        None,
        true,
        None,
        Some(Duration::from_secs(2)),
        &[],
    );
    fs::rename(displaced, restic).unwrap();
    assert!(
        result.is_err(),
        "missing tool must fail before execution: {result:?}"
    );
    assert!(!format!("{result:?}").contains("synthetic-missing-payload-secret"));
    println!("NATIVE_BACKUP_POISONED_MISSING_PAYLOAD_REFUSED_OK");
}

pub(super) fn refused_restore_roots(
    workspace: &Path,
    services: &BackupServices<'_>,
    destination: &Destination,
    recovery: &str,
) {
    struct NoLaunch;
    impl ToolRunner for NoLaunch {
        fn run(&self, _: &ToolRequest<'_>) -> std::io::Result<ToolOutput> {
            panic!("unsupported restore root reached external writer boundary");
        }
    }
    let outside = workspace.join("outside root");
    let link = workspace.join("junction root");
    fs::create_dir(&outside).unwrap();
    fs::write(outside.join("sentinel"), b"untouched").unwrap();
    let command = required_path("SystemRoot").join("System32").join("cmd.exe");
    assert!(
        Command::new(command)
            .args(["/d", "/c", "mklink", "/J"])
            .arg(&link)
            .arg(&outside)
            .status()
            .unwrap()
            .success()
    );
    let refused_services = BackupServices {
        runner: &NoLaunch,
        http: services.http,
        clock: services.clock,
        restic: services.restic,
        rclone_path: services.rclone_path,
        version: services.version,
        journal_maintenance: services.journal_maintenance,
    };
    for root in [
        &link,
        &link.join("missing/restore"),
        Path::new(r"\\127.0.0.1\C$\native-backup-refusal"),
    ] {
        let outcome = restore_during_setup(
            root,
            &refused_services,
            &NativeRestoreRecorder,
            destination.clone(),
            recovery,
        );
        assert_eq!(outcome.status, "error", "{outcome:?}");
        assert!(!outcome.integrity_ok);
    }
    assert_eq!(fs::read(outside.join("sentinel")).unwrap(), b"untouched");
    assert_eq!(
        fs::read_dir(&outside).unwrap().count(),
        1,
        "refusal must not create bookkeeping or child directories"
    );
    fs::remove_dir(&link).unwrap();
    println!("NATIVE_BACKUP_UNSUPPORTED_ROOT_NO_WRITES_OK");

    // A restore keeps a lock open inside its folder, so Windows won't let that
    // folder be moved aside for a junction to take its place.
    struct MoveWhileListing<'a> {
        target: &'a Path,
        displaced: &'a Path,
        refused: std::cell::Cell<Option<std::io::ErrorKind>>,
    }
    impl ToolRunner for MoveWhileListing<'_> {
        fn run(&self, request: &ToolRequest<'_>) -> std::io::Result<ToolOutput> {
            assert!(
                request.argv.iter().any(|arg| arg == "snapshots"),
                "a failed listing reached writer"
            );
            let refused = fs::rename(self.target, self.displaced)
                .expect_err("the folder of a running restore was moved");
            assert!(
                self.refused.replace(Some(refused.kind())).is_none(),
                "unexpected second external launch"
            );
            Err(std::io::Error::other("the listing ends here"))
        }
    }
    let target = workspace.join("binding replacement target");
    let displaced = workspace.join("retained original target");
    fs::create_dir(&target).unwrap();
    let mover = MoveWhileListing {
        target: &target,
        displaced: &displaced,
        refused: std::cell::Cell::new(None),
    };
    let moving_services = BackupServices {
        runner: &mover,
        ..refused_services
    };
    let outcome = restore_during_setup(
        &target,
        &moving_services,
        &NativeRestoreRecorder,
        destination.clone(),
        recovery,
    );
    assert_eq!(
        mover.refused.get(),
        Some(std::io::ErrorKind::PermissionDenied)
    );
    assert_eq!(
        outcome.reason_code.as_deref(),
        Some("snapshot_list_io_failed"),
        "{outcome:?}"
    );
    assert!(!displaced.exists());
    assert!(target.join("health/init-restore.json").is_file());
    assert!(!target.join("health/whole-journal-restore.json").exists());
    fs::remove_dir_all(&target).unwrap();
    println!("NATIVE_BACKUP_RUNNING_RESTORE_KEEPS_ITS_ROOT_OK");
}

pub(super) fn refused_selective_root(
    journal: &Path,
    segment: &Path,
    workspace: &Path,
    services: &BackupServices<'_>,
) {
    struct NoRestoreWriter;
    impl ToolRunner for NoRestoreWriter {
        fn run(&self, request: &ToolRequest<'_>) -> std::io::Result<ToolOutput> {
            assert!(
                !request.argv.iter().any(|arg| arg == "restore"),
                "reparse segment reached external restore writer"
            );
            SystemToolRunner.run(request)
        }
    }
    let outside = workspace.join("displaced segment");
    fs::rename(segment, &outside).unwrap();
    fs::write(outside.join("sentinel"), b"unchanged").unwrap();
    let count = fs::read_dir(&outside).unwrap().count();
    let command = required_path("SystemRoot").join("System32").join("cmd.exe");
    assert!(
        Command::new(command)
            .args(["/d", "/c", "mklink", "/J"])
            .arg(segment)
            .arg(&outside)
            .status()
            .unwrap()
            .success()
    );
    let guarded = BackupServices {
        runner: &NoRestoreWriter,
        http: services.http,
        clock: services.clock,
        restic: services.restic,
        rclone_path: services.rclone_path,
        version: services.version,
        journal_maintenance: services.journal_maintenance,
    };
    let result = restore_all_offload(journal, &guarded);
    assert_eq!(result.status, "refused", "{result:?}");
    assert_eq!(result.reason.as_deref(), Some("archive_unbound"));
    assert_eq!(fs::read_dir(&outside).unwrap().count(), count);
    assert_eq!(fs::read(outside.join("sentinel")).unwrap(), b"unchanged");
    fs::remove_dir(segment).unwrap();
    fs::remove_file(outside.join("sentinel")).unwrap();
    fs::rename(outside, segment).unwrap();
    println!("NATIVE_BACKUP_SELECTIVE_REPARSE_RESTORE_HELD_OK");
}

fn identity() -> ProcessInstance {
    let pid = std::process::id();
    let powershell =
        required_path("SystemRoot").join("System32/WindowsPowerShell/v1.0/powershell.exe");
    let output = Command::new(powershell)
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            &format!("(Get-Process -Id {pid} -ErrorAction Stop).StartTime.ToFileTimeUtc()"),
        ])
        .output()
        .unwrap();
    assert!(output.status.success(), "fixture identity query failed");
    let filetime: u64 = String::from_utf8(output.stdout)
        .unwrap()
        .trim()
        .parse()
        .unwrap();
    let instance =
        serde_json::from_value(json!({"pid":pid,"birth":{"kind":"windows","filetime":filetime}}))
            .unwrap();
    assert!(matches!(
        SystemProcessInstanceSource.observe(&instance),
        InstanceVerdict::SameLive { .. }
    ));
    instance
}

fn wait_identity(path: &Path, driver: &mut Child) -> ProcessInstance {
    let deadline = Instant::now() + Duration::from_secs(15);
    loop {
        if let Ok(bytes) = fs::read(path)
            && let Ok(instance) = serde_json::from_slice::<ProcessInstance>(&bytes)
        {
            assert!(matches!(
                SystemProcessInstanceSource.observe(&instance),
                InstanceVerdict::SameLive { .. }
            ));
            return instance;
        }
        assert!(
            driver.try_wait().unwrap().is_none(),
            "driver exited before child readiness"
        );
        assert!(
            Instant::now() < deadline,
            "child readiness deadline: {}",
            path.display()
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn assert_exited(instance: &ProcessInstance) {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        match SystemProcessInstanceSource.observe(instance) {
            InstanceVerdict::NotSameOrExited => return,
            InstanceVerdict::SameLive { .. } if Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(20));
            }
            other => panic!("owned fixture process survived cleanup: {instance:?}: {other:?}"),
        }
    }
}

fn wait_driver(driver: &mut Child) -> std::process::ExitStatus {
    let deadline = Instant::now() + Duration::from_secs(25);
    loop {
        if let Some(status) = driver.try_wait().unwrap() {
            return status;
        }
        assert!(
            Instant::now() < deadline,
            "fixture driver exceeded its deadline"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
#[ignore = "subprocess of backup_native_job_cleanup"]
fn backup_native_job_helper() {
    let directory = required_path("RESTIC_REPOSITORY");
    let exe = std::env::current_exe().unwrap();
    let name = exe.file_stem().unwrap().to_str().unwrap();
    assert!(matches!(name, "restic" | "rclone"));
    fs::write(
        directory.join(format!("{name}.json")),
        serde_json::to_vec(&identity()).unwrap(),
    )
    .unwrap();
    let _child = if name == "restic" {
        eprintln!("{}", damage());
        Some(OwnedChild(
            Command::new(
                exe.parent()
                    .unwrap()
                    .parent()
                    .unwrap()
                    .join("lib/solstone-rclone/rclone.exe"),
            )
            .args([
                "--exact",
                "process::backup_native_job_helper",
                "--ignored",
                "--nocapture",
            ])
            .stdin(Stdio::null())
            .spawn()
            .unwrap(),
        ))
    } else {
        None
    };
    std::thread::sleep(Duration::from_secs(120));
    panic!("fixture should have been stopped by Job ownership");
}

#[test]
#[ignore = "subprocess of backup_native_job_cleanup"]
fn backup_native_job_driver() {
    let directory = required_path("SOLSTONE_NATIVE_BACKUP_JOB_DIR");
    let exe = std::env::current_exe().unwrap();
    let timeout = if std::env::var("SOLSTONE_NATIVE_BACKUP_JOB_MODE").unwrap() == "timeout" {
        10
    } else {
        90
    };
    let result = run_restic(
        &SystemToolRunner,
        &[
            "--exact".into(),
            "process::backup_native_job_helper".into(),
            "--ignored".into(),
            "--nocapture".into(),
        ],
        directory.to_str().unwrap(),
        "synthetic-job-password",
        &exe.parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("lib/solstone-restic/restic.exe"),
        None,
        false,
        None,
        Some(Duration::from_secs(timeout)),
        &[],
    )
    .expect("admitted fake tool launch");
    assert_eq!(result.returncode, 124, "{result:?}");
    // What it said before its limit is what the weekly check reads.
    assert!(result.stderr.contains(damage()));
}

/// The line that says which file is damaged, as restic prints it.
fn damage() -> &'static str {
    include_str!("../../../solstone-core-backup-runtime/fixtures/restic-check/flipped-data.txt")
        .lines()
        .next()
        .unwrap()
}

#[test]
#[ignore = "requires exclusive Windows native host capacity"]
fn backup_native_job_cleanup() {
    if std::env::var_os("SOLSTONE_NATIVE_BACKUP_STAGED").is_none() {
        stage_payload("process::backup_native_job_cleanup", true);
        return;
    }
    for mode in ["timeout", "parent_death"] {
        let directory = tempfile::tempdir().unwrap();
        let mut driver = OwnedChild(
            Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "process::backup_native_job_driver",
                    "--ignored",
                    "--nocapture",
                ])
                .env("SOLSTONE_NATIVE_BACKUP_JOB_DIR", directory.path())
                .env("SOLSTONE_NATIVE_BACKUP_JOB_MODE", mode)
                .spawn()
                .unwrap(),
        );
        let root = wait_identity(&directory.path().join("restic.json"), &mut driver.0);
        let descendant = wait_identity(&directory.path().join("rclone.json"), &mut driver.0);
        assert_ne!(root, descendant);
        if mode == "parent_death" {
            driver.0.kill().unwrap();
            let status = wait_driver(&mut driver.0);
            assert!(!status.success());
        } else {
            assert!(wait_driver(&mut driver.0).success());
        }
        assert_exited(&root);
        assert_exited(&descendant);
        println!(
            "NATIVE_BACKUP_JOB_{}_ROOT_DESCENDANT_CLEANUP_OK",
            mode.to_uppercase()
        );
    }
}

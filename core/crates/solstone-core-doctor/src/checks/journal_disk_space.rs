// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::{fs, io, path::Path};

use solstone_core_cli_copy as copy;
use solstone_core_journal_io::read_journal_disk_space;
use solstone_core_system_health::read_journal_disk_status;

use crate::{
    context::CheckContext,
    vocabulary::{Check, CheckResult, RunnerResult, Status, make_result, truncate},
};

const UNKNOWN_ERROR_TRUNCATE_LIMIT: usize = 400;

pub fn run(context: &CheckContext, check: Check) -> RunnerResult {
    match fs::metadata(&context.journal_path) {
        Ok(metadata) if metadata.is_dir() => {}
        Ok(_) => {
            return Ok(make_result(
                check,
                Status::Skip,
                copy::text("journal.cli.doctor.journal.absent"),
                None::<String>,
            ));
        }
        Err(error)
            if matches!(
                error.kind(),
                io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
            ) =>
        {
            return Ok(make_result(
                check,
                Status::Skip,
                copy::text("journal.cli.doctor.journal.absent"),
                None::<String>,
            ));
        }
        Err(error) => {
            let reason = truncate(&error.to_string(), UNKNOWN_ERROR_TRUNCATE_LIMIT);
            return Ok(unknown_result(check, &context.journal_path, Some(&reason)));
        }
    }

    let status = match context.journal_disk_status_probe {
        Some(probe) => probe(&context.journal_path),
        None => read_journal_disk_status(&context.journal_path),
    };
    let Some(status) = status else {
        // Recover the underlying OS error when the live probe failed so the
        // owner sees why space could not be measured. Even if a transient
        // follow-up read succeeds, keep the original unknown warning.
        let os_error = if context.journal_disk_status_probe.is_none() {
            read_journal_disk_space(&context.journal_path)
                .err()
                .map(|error| truncate(&error.to_string(), UNKNOWN_ERROR_TRUNCATE_LIMIT))
        } else {
            None
        };
        return Ok(unknown_result(
            check,
            &context.journal_path,
            os_error.as_deref(),
        ));
    };

    if status.total_bytes == 0 {
        return Ok(unknown_result(check, &context.journal_path, None));
    }

    let size = |bytes| {
        let amount = format_decimal_bytes(bytes);
        if context.report_form == crate::vocabulary::ReportForm::Human {
            copy::figure(copy::cli_locale(), &amount)
        } else {
            amount
        }
    };
    let free = size(status.free_bytes);
    let floor = size(status.floor_bytes);
    if status.low || status.free_bytes == 0 {
        return Ok(make_result(
            check,
            Status::Warn,
            copy::display(
                "journal.cli.doctor.journal.disk.space.low",
                [
                    ("free", &free),
                    ("path", &context.journal_path.display()),
                    ("used", &status.percent_used),
                    ("floor", &floor),
                ],
            ),
            Some(copy::text("journal.cli.doctor.journal.disk.space.low.fix")),
        ));
    }

    Ok(make_result(
        check,
        Status::Ok,
        copy::display(
            "journal.cli.doctor.journal.disk.space.available",
            [
                ("free", &free),
                ("path", &context.journal_path.display()),
                ("floor", &floor),
            ],
        ),
        None::<String>,
    ))
}

fn unknown_result(check: Check, journal_path: &Path, error: Option<&str>) -> CheckResult {
    let detail = match error.filter(|text| !text.is_empty()) {
        Some(reason) => copy::display(
            "journal.cli.doctor.journal.disk.space.unknown.error",
            [("path", &journal_path.display()), ("error", &reason)],
        ),
        None => copy::display(
            "journal.cli.doctor.journal.disk.space.unknown",
            [("path", &journal_path.display())],
        ),
    };
    let fix = copy::display(
        "journal.cli.doctor.journal.disk.space.unknown.fix",
        [("path", &journal_path.display())],
    );
    make_result(check, Status::Warn, detail, Some(fix))
}

fn format_decimal_bytes(bytes: u64) -> String {
    if bytes < 1_000 {
        format!("{bytes} B")
    } else if bytes < 1_000_000 {
        format!("{:.1} KB", bytes as f64 / 1_000.0)
    } else if bytes < 1_000_000_000 {
        format!("{:.1} MB", bytes as f64 / 1_000_000.0)
    } else {
        format!("{:.1} GB", bytes as f64 / 1_000_000_000.0)
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::sync::{Mutex, OnceLock};

    use solstone_core_journal_io::{
        JournalDiskSpace, journal_disk_floor_bytes, journal_disk_is_low, journal_disk_percent_used,
    };
    use solstone_core_system_health::{JournalDiskStatus, read_journal_disk_status};

    use super::{format_decimal_bytes, run};
    use crate::{
        checks::test_support::{check, context},
        registry::{self, Battery},
        vocabulary::{Severity, Status, results_failed},
    };

    const GB: u64 = 1_000_000_000;

    fn status_for(free_bytes: u64, total_bytes: u64) -> JournalDiskStatus {
        let space = JournalDiskSpace {
            free_bytes,
            total_bytes,
        };
        JournalDiskStatus {
            free_bytes,
            total_bytes,
            floor_bytes: journal_disk_floor_bytes(total_bytes),
            percent_used: journal_disk_percent_used(space).round().clamp(0.0, 100.0) as u8,
            low: journal_disk_is_low(space),
        }
    }

    fn journal_disk_check() -> crate::vocabulary::Check {
        check("journal_disk_space", Severity::Advisory)
    }

    fn probe_above_floor(_: &Path) -> Option<JournalDiskStatus> {
        Some(status_for(40 * GB, 100 * GB))
    }

    fn probe_at_floor(_: &Path) -> Option<JournalDiskStatus> {
        Some(status_for(20 * GB, 100 * GB))
    }

    fn probe_below_floor_small_volume(_: &Path) -> Option<JournalDiskStatus> {
        Some(status_for(262_139_904, 8_350_298_112))
    }

    fn probe_zero_free(_: &Path) -> Option<JournalDiskStatus> {
        Some(status_for(0, 8_350_298_112))
    }

    fn probe_zero_free_tiny_volume(_: &Path) -> Option<JournalDiskStatus> {
        Some(status_for(0, 2))
    }

    fn probe_zero_total(_: &Path) -> Option<JournalDiskStatus> {
        Some(status_for(0, 0))
    }

    fn probe_none(_: &Path) -> Option<JournalDiskStatus> {
        None
    }

    #[test]
    fn formats_decimal_sizes_matching_status_view() {
        assert_eq!(format_decimal_bytes(0), "0 B");
        assert_eq!(format_decimal_bytes(999), "999 B");
        assert_eq!(format_decimal_bytes(1_500), "1.5 KB");
        assert_eq!(format_decimal_bytes(262_139_904), "262.1 MB");
        assert_eq!(format_decimal_bytes(2_087_574_528), "2.1 GB");
        assert_eq!(format_decimal_bytes(20_000_000_000), "20.0 GB");
    }

    #[test]
    fn registered_in_full_doctor_only_and_excluded_from_setup_readiness() {
        let entry = registry::lookup(Battery::Journal, "journal_disk_space")
            .expect("journal_disk_space must be registered in full doctor");
        assert_eq!(entry.check.severity, Severity::Advisory);
        assert!(
            registry::lookup(Battery::JournalReadiness, "journal_disk_space").is_none(),
            "journal_disk_space must not run in setup readiness"
        );
    }

    #[test]
    fn absent_and_non_directory_journal_paths_skip_without_writing() {
        let staged = context();
        let row = run(&staged, journal_disk_check()).unwrap();
        assert_eq!(row.status, Status::Skip);
        assert!(row.fix.is_none());
        assert!(row.execution_error.is_none());
        assert!(!staged.journal_path.exists());

        fs::write(&staged.journal_path, b"not a directory").unwrap();
        let file_row = run(&staged, journal_disk_check()).unwrap();
        assert_eq!(file_row.status, Status::Skip);
        assert!(file_row.fix.is_none());

        let mut nested = context();
        let file_parent = nested.journal_path.parent().unwrap().join("not-a-dir");
        fs::write(&file_parent, b"file").unwrap();
        nested.journal_path = file_parent.join("journal");
        let not_dir_row = run(&nested, journal_disk_check()).unwrap();
        assert_eq!(not_dir_row.status, Status::Skip);
        assert!(not_dir_row.fix.is_none());
    }

    #[test]
    fn above_and_exact_floor_report_ok_without_fix() {
        let mut staged = context();
        fs::create_dir_all(&staged.journal_path).unwrap();

        staged.journal_disk_status_probe = Some(probe_above_floor);
        let above = run(&staged, journal_disk_check()).unwrap();
        assert_eq!(above.status, Status::Ok);
        assert!(above.fix.is_none());
        assert!(above.execution_error.is_none());
        assert!(above.detail.contains("40.0 GB"));
        assert!(above.detail.contains("20.0 GB"));
        assert!(
            above
                .detail
                .contains(&staged.journal_path.display().to_string())
        );

        staged.journal_disk_status_probe = Some(probe_at_floor);
        let at_floor = run(&staged, journal_disk_check()).unwrap();
        assert_eq!(at_floor.status, Status::Ok);
        assert!(at_floor.fix.is_none());
        assert!(at_floor.execution_error.is_none());
    }

    #[test]
    fn below_floor_and_zero_free_warn_advisory_with_fix_and_exit_zero() {
        let mut staged = context();
        fs::create_dir_all(&staged.journal_path).unwrap();

        staged.journal_disk_status_probe = Some(probe_below_floor_small_volume);
        let low = run(&staged, journal_disk_check()).unwrap();
        assert_eq!(low.status, Status::Warn);
        assert_eq!(low.severity, Severity::Advisory);
        assert!(low.fix.is_some());
        assert!(low.execution_error.is_none());
        assert!(low.detail.contains("262.1 MB"));
        assert!(low.detail.contains("97%"));
        assert!(low.detail.contains("2.1 GB"));
        assert!(!results_failed(std::slice::from_ref(&low)));

        staged.journal_disk_status_probe = Some(probe_zero_free);
        let zero = run(&staged, journal_disk_check()).unwrap();
        assert_eq!(zero.status, Status::Warn);
        assert!(zero.fix.is_some());
        assert!(zero.execution_error.is_none());
        assert!(zero.detail.contains("0 B"));
        assert!(zero.detail.contains("100%"));
        assert!(!results_failed(std::slice::from_ref(&zero)));

        staged.journal_disk_status_probe = Some(probe_zero_free_tiny_volume);
        let tiny_zero = run(&staged, journal_disk_check()).unwrap();
        assert_eq!(tiny_zero.status, Status::Warn);
        assert!(tiny_zero.fix.is_some());
        assert!(!results_failed(std::slice::from_ref(&tiny_zero)));
    }

    #[test]
    fn unknown_and_zero_total_warn_distinctly_without_execution_error() {
        let mut staged = context();
        fs::create_dir_all(&staged.journal_path).unwrap();

        staged.journal_disk_status_probe = Some(probe_zero_free);
        let low = run(&staged, journal_disk_check()).unwrap();

        staged.journal_disk_status_probe = Some(probe_none);
        let missing = run(&staged, journal_disk_check()).unwrap();
        assert_eq!(missing.status, Status::Warn);
        assert!(missing.fix.is_some());
        assert!(missing.execution_error.is_none());
        assert!(!results_failed(std::slice::from_ref(&missing)));
        assert_ne!(missing.detail, low.detail);
        assert_ne!(missing.fix, low.fix);
        assert!(
            missing
                .detail
                .contains(&staged.journal_path.display().to_string())
        );

        staged.journal_disk_status_probe = Some(probe_zero_total);
        let zero_total = run(&staged, journal_disk_check()).unwrap();
        assert_eq!(zero_total.status, Status::Warn);
        assert!(zero_total.fix.is_some());
        assert!(zero_total.execution_error.is_none());
        assert!(!results_failed(std::slice::from_ref(&zero_total)));
        assert_eq!(zero_total.detail, missing.detail);
    }

    #[cfg(unix)]
    #[test]
    fn unreadable_journal_parent_warns_with_os_error_and_fix() {
        use std::os::unix::fs::PermissionsExt;

        // Root bypasses DAC directory traversal permissions.
        if nix::unistd::geteuid().is_root() {
            return;
        }
        let mut staged = context();
        let locked_parent = staged.journal_path.parent().unwrap().join("locked");
        let journal = locked_parent.join("journal");
        fs::create_dir_all(&journal).unwrap();
        fs::set_permissions(&locked_parent, fs::Permissions::from_mode(0o000)).unwrap();

        staged.journal_path = journal;
        let row = run(&staged, journal_disk_check()).unwrap();

        // Restore permissions before asserting so tempdir cleanup always succeeds.
        let _ = fs::set_permissions(&locked_parent, fs::Permissions::from_mode(0o700));

        assert_eq!(row.status, Status::Warn);
        assert!(row.fix.is_some());
        assert!(row.execution_error.is_none());
        assert!(!results_failed(std::slice::from_ref(&row)));
        assert!(
            row.detail.contains(':'),
            "expected OS error in {:?}",
            row.detail
        );
    }

    #[test]
    fn measures_journal_path_independently_of_package_install_and_install_space_override() {
        static RECORDED_PATH: OnceLock<Mutex<Option<PathBuf>>> = OnceLock::new();
        fn recording_probe(path: &Path) -> Option<JournalDiskStatus> {
            *RECORDED_PATH
                .get_or_init(|| Mutex::new(None))
                .lock()
                .unwrap() = Some(path.to_path_buf());
            Some(status_for(262_139_904, 8_350_298_112))
        }

        let mut staged = context();
        fs::create_dir_all(&staged.journal_path).unwrap();
        // Package install under /usr/bin makes `disk_space` skip, and
        // `free_space_bytes_override` is strictly for install-space tests.
        staged.install_bin_dir = PathBuf::from("/usr/bin");
        staged.free_space_bytes_override = Some(500 * GB);
        staged.journal_disk_status_probe = Some(recording_probe);

        let disk_entry = registry::lookup(Battery::Journal, "disk_space").unwrap();
        let install_row = (disk_entry.runner)(&staged, disk_entry.check).unwrap();
        assert_eq!(install_row.status, Status::Skip);

        let journal_entry = registry::lookup(Battery::Journal, "journal_disk_space").unwrap();
        let journal_row = (journal_entry.runner)(&staged, journal_entry.check).unwrap();
        assert_eq!(journal_row.status, Status::Warn);
        assert_eq!(
            RECORDED_PATH.get().unwrap().lock().unwrap().as_deref(),
            Some(staged.journal_path.as_path())
        );
    }

    #[test]
    fn live_probe_matches_read_journal_disk_status_including_distinct_mount() {
        let staged = context();
        fs::create_dir_all(&staged.journal_path).unwrap();
        let expected = read_journal_disk_status(&staged.journal_path);
        let row = run(&staged, journal_disk_check()).unwrap();
        assert!(row.execution_error.is_none());
        match expected {
            Some(status) if status.total_bytes > 0 && !status.low && status.free_bytes > 0 => {
                assert_eq!(row.status, Status::Ok);
            }
            _ => assert_eq!(row.status, Status::Warn),
        }

        #[cfg(target_os = "linux")]
        {
            use std::os::unix::fs::MetadataExt;
            let shm = Path::new("/dev/shm");
            if let (Ok(mj), Ok(ms)) = (fs::metadata(&staged.journal_path), fs::metadata(shm))
                && ms.is_dir()
                && mj.dev() != ms.dev()
            {
                let mut separate_mount = context();
                separate_mount.journal_path = shm.to_path_buf();
                let mount_expected = read_journal_disk_status(shm);
                let mount_row = run(&separate_mount, journal_disk_check()).unwrap();
                assert!(mount_row.execution_error.is_none());
                assert!(mount_row.detail.contains("/dev/shm"));
                match mount_expected {
                    Some(status)
                        if status.total_bytes > 0 && !status.low && status.free_bytes > 0 =>
                    {
                        assert_eq!(mount_row.status, Status::Ok);
                    }
                    _ => assert_eq!(mount_row.status, Status::Warn),
                }
            }
        }
    }
}

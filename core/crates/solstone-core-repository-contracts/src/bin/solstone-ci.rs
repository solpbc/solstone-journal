// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use serde::Serialize;
use solstone_core_repository_contracts::advisory_audit::{
    AdvisoryAuditRequest, run_advisory_audit,
};
use solstone_core_repository_contracts::ci::{
    COVERAGE_REPORT_PATH_ENV, CoverageEntry, FULL_TESTS_FEATURE, Leg, PackageSuite, Registry,
    Suite, boundary_errors, load_registry, pin_ci_cargo_environment, read_coverage_report,
    scan_routine_boundaries, validate_registry,
};
use solstone_core_repository_contracts::prebuilt::{
    PrebuiltEntry, load_verified_manifest, prebuild as run_prebuild,
};
use solstone_core_repository_contracts::release_manifest::{ManifestSelection, run_manifest_check};
use solstone_core_repository_contracts::windows_landing::{
    build_landing_plan, load_workspace_metadata, parse_package_list,
};
use solstone_core_repository_contracts::windows_package::{
    capture_child, execute_windows_packages,
};
use solstone_core_repository_contracts::windows_suite::{
    OwnerEvidenceSnapshot, PlanStatus, SourceBinding, WINDOWS_COVERAGE_SCHEMA,
    WindowsCoverageReport, WindowsDisposition, WindowsPlan, WindowsSuiteEvidenceRow,
    host_evidence_for_control, is_package_suite, judge, parse_executed_count, plan_windows,
    resolve_default_controls, resolve_default_probes, spawn_process_tree, verify_command_output,
    verify_owner_credit, wait_bounded,
};
use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs::{self, File};
use std::io::Write;
#[cfg(unix)]
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

fn main() {
    match run() {
        Ok(0) => {}
        Ok(code) => std::process::exit(code),
        Err(error) => {
            eprintln!("solstone-ci: {error}");
            std::process::exit(2);
        }
    }
}

fn run() -> Result<i32, String> {
    let mut args = env::args().skip(1);
    let command = args.next().unwrap_or_else(|| "plan".to_owned());
    if command == "windows-package-child" {
        return capture_child(args.collect());
    }
    let repo = repo_root()?;
    let registry_path = repo.join("core/ci/suites.toml");

    match command.as_str() {
        "release-manifest-check" => {
            let selection = parse_manifest_selection(args)?;
            println!("{}", run_manifest_check(&repo, selection)?);
            Ok(0)
        }
        "advisory-audit" => {
            let request = parse_advisory_audit(args)?;
            println!("{}", run_advisory_audit(&repo, &request)?);
            Ok(0)
        }
        "validate" => {
            if args.next().is_some() {
                return Err("validate does not accept arguments".to_owned());
            }
            validate_all(&repo, &registry_path)?;
            Ok(0)
        }
        "prebuild" => {
            if args.next().is_some() {
                return Err("prebuild does not accept arguments".to_owned());
            }
            let registry = load_registry(&registry_path)?;
            let summary = run_prebuild(&repo, &registry)?;
            if summary.dirty_tree {
                println!(
                    "Prebuild warmed default workspace tests only (dirty worktree; manifest not written)"
                );
            } else if let Some(path) = summary.manifest_path {
                println!(
                    "Prebuilt CI tests: {} entries cached ({} left on Cargo fallback for bin-feature parity) -> {}",
                    summary.cached_entries,
                    summary.skipped_bin_parity.len(),
                    path.display()
                );
            }
            Ok(0)
        }
        "plan" | "run" => {
            let (selectors, receipt) = parse_selectors(args)?;
            validate_all(&repo, &registry_path)?;
            let registry = load_registry(&registry_path)?;
            let plan = select(&registry, &selectors)?;
            print_plan(&plan, &selectors);
            if command == "plan" {
                if receipt.is_some() {
                    return Err("--receipt is valid only with run".to_owned());
                }
                return Ok(0);
            }
            execute(&repo, &registry, selectors, plan, receipt)
        }
        "classified" => {
            if args.next().is_some() {
                return Err("classified does not accept arguments".to_owned());
            }
            let registry = load_registry(&registry_path)?;
            for suite in &registry.package_suites {
                if suite
                    .features
                    .iter()
                    .any(|feature| feature == FULL_TESTS_FEATURE)
                {
                    println!(
                        "{} {} {}",
                        suite.package,
                        suite.features.join(","),
                        suite.runtime
                    );
                }
            }
            Ok(0)
        }
        "unit-targets" => {
            println!("{}", unit_targets(&repo, args)?);
            Ok(0)
        }
        "boundary-snapshot" => {
            if args.next().is_some() {
                return Err("boundary-snapshot does not accept arguments".to_owned());
            }
            println!("version = 1");
            for id in scan_routine_boundaries(&repo)? {
                println!("\n[[findings]]");
                println!(
                    "id = {}",
                    serde_json::to_string(&id).map_err(|error| error.to_string())?
                );
            }
            Ok(0)
        }
        "windows-landing-plan" => {
            let mut packages_csv: Option<String> = None;
            while let Some(flag) = args.next() {
                let value = args
                    .next()
                    .ok_or_else(|| format!("{flag} requires a value"))?;
                match flag.as_str() {
                    "--packages" if packages_csv.is_none() => packages_csv = Some(value),
                    _ => {
                        return Err(format!(
                            "unknown or duplicate windows-landing-plan option {flag}"
                        ));
                    }
                }
            }
            let csv = packages_csv.ok_or("--packages is required")?;
            let packages = parse_package_list(&csv)?;
            let registry = load_registry(&registry_path)?;
            let metadata = load_workspace_metadata(&repo)?;
            let plan = build_landing_plan(&registry, &metadata, &packages)?;
            let json = serde_json::to_string_pretty(&plan).map_err(|error| error.to_string())?;
            println!("{json}");
            Ok(0)
        }
        "windows-plan" => {
            let options = parse_windows_options(args)?;
            let reg_path = options.registry.unwrap_or(registry_path);
            let registry = load_registry(&reg_path)?;
            if let Err(errors) = validate_registry(&repo, &registry) {
                return Err(format!(
                    "registry validation failed:\n{}",
                    errors.join("\n")
                ));
            }
            let controls = resolve_default_controls()?;
            let probes = resolve_default_probes();
            let plan = plan_windows(&registry, &controls, &probes)?;
            let mut has_blocked = false;
            for item in &plan.items {
                let disp = match item.status {
                    PlanStatus::Ready => "ready",
                    PlanStatus::OptedOut => "opted-out",
                    PlanStatus::Blocked(ref tok) => {
                        has_blocked = true;
                        eprintln!("suite {}: blocked, missing {tok}", item.id);
                        "blocked"
                    }
                };
                println!("WIN_SUITE {} disposition={disp}", item.id);
            }
            if has_blocked {
                return Ok(2);
            }
            Ok(0)
        }
        "windows-run" => {
            let options = parse_windows_options(args)?;
            let reg_path = options.registry.unwrap_or(registry_path);
            let registry = load_registry(&reg_path)?;
            if let Err(errors) = validate_registry(&repo, &registry) {
                return Err(format!(
                    "registry validation failed:\n{}",
                    errors.join("\n")
                ));
            }
            let controls = resolve_default_controls()?;
            let probes = resolve_default_probes();
            let plan = plan_windows(&registry, &controls, &probes)?;
            execute_windows_run(
                &repo,
                &plan,
                options.coverage,
                options.owner_evidence,
                options.owner_nonce,
                options.evidence_vars,
            )
        }
        "help" | "--help" | "-h" => {
            println!(
                "usage: solstone-ci <validate|prebuild|plan|run|classified|unit-targets|boundary-snapshot|release-manifest-check|advisory-audit|windows-landing-plan|windows-plan|windows-run> [options]"
            );
            println!("selectors union within a dimension and intersect across dimensions");
            Ok(0)
        }
        _ => Err(format!("unknown command {command:?}")),
    }
}

fn parse_manifest_selection(
    mut args: impl Iterator<Item = String>,
) -> Result<ManifestSelection, String> {
    let mut manifest = None;
    let mut release_dir = None;
    while let Some(flag) = args.next() {
        let value = args
            .next()
            .ok_or_else(|| format!("{flag} requires a value"))?;
        match flag.as_str() {
            "--manifest" if manifest.is_none() => manifest = Some(PathBuf::from(value)),
            "--release-dir" if release_dir.is_none() => release_dir = Some(PathBuf::from(value)),
            _ => {
                return Err(format!(
                    "unknown or duplicate release-manifest option {flag}"
                ));
            }
        }
    }
    match (manifest, release_dir) {
        (None, None) => Ok(ManifestSelection::SelfTest),
        (Some(path), None) => Ok(ManifestSelection::Manifest(path)),
        (None, Some(path)) => Ok(ManifestSelection::ReleaseDir(path)),
        (Some(_), Some(_)) => Err("--manifest and --release-dir are mutually exclusive".to_owned()),
    }
}

fn parse_advisory_audit(
    mut args: impl Iterator<Item = String>,
) -> Result<AdvisoryAuditRequest, String> {
    let mut bundle = None;
    let mut receipt = None;
    let mut public_key = None;
    let mut locator = None;
    let mut manifest_path = None;
    let mut config = None;
    while let Some(flag) = args.next() {
        let value = args
            .next()
            .ok_or_else(|| format!("{flag} requires a value"))?;
        let slot = match flag.as_str() {
            "--bundle" => &mut bundle,
            "--receipt" => &mut receipt,
            "--pubkey" => &mut public_key,
            "--locator" => &mut locator,
            "--manifest-path" => &mut manifest_path,
            "--config" => &mut config,
            _ => return Err(format!("unknown advisory-audit option {flag}")),
        };
        if slot.replace(value).is_some() {
            return Err(format!("duplicate advisory-audit option {flag}"));
        }
    }
    Ok(AdvisoryAuditRequest {
        bundle: PathBuf::from(bundle.ok_or("--bundle is required")?),
        receipt: PathBuf::from(receipt.ok_or("--receipt is required")?),
        public_key: PathBuf::from(public_key.ok_or("--pubkey is required")?),
        locator: locator.ok_or("--locator is required")?,
        manifest_path: PathBuf::from(manifest_path.unwrap_or_else(|| "core/Cargo.toml".to_owned())),
        config: PathBuf::from(config.unwrap_or_else(|| "core/deny.toml".to_owned())),
    })
}

#[derive(Default)]
struct WindowsCliOptions {
    registry: Option<PathBuf>,
    coverage: Option<PathBuf>,
    owner_evidence: Option<PathBuf>,
    owner_nonce: Option<String>,
    evidence_vars: Option<PathBuf>,
}

fn parse_windows_options(
    mut args: impl Iterator<Item = String>,
) -> Result<WindowsCliOptions, String> {
    let mut options = WindowsCliOptions::default();
    while let Some(flag) = args.next() {
        let value = args
            .next()
            .ok_or_else(|| format!("{flag} requires a value"))?;
        match flag.as_str() {
            "--registry" if options.registry.is_none() => {
                options.registry = Some(PathBuf::from(value));
            }
            "--coverage" if options.coverage.is_none() => {
                options.coverage = Some(PathBuf::from(value));
            }
            "--owner-evidence" | "--owner-lease" if options.owner_evidence.is_none() => {
                options.owner_evidence = Some(PathBuf::from(value));
            }
            "--owner-nonce" if options.owner_nonce.is_none() => {
                options.owner_nonce = Some(value);
            }
            "--evidence-vars" if options.evidence_vars.is_none() => {
                options.evidence_vars = Some(PathBuf::from(value));
            }
            _ => {
                return Err(format!("unknown or duplicate windows option {flag}"));
            }
        }
    }
    Ok(options)
}

fn get_git_head(repo: &Path) -> Result<String, String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(["rev-parse", "HEAD"])
        .output()
        .map_err(|e| format!("git rev-parse HEAD failed: {e}"))?;
    if !output.status.success() {
        return Err("git rev-parse HEAD returned non-zero".to_owned());
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

fn get_lock_sha256(repo: &Path) -> Result<String, String> {
    use sha2::{Digest, Sha256};
    let lock_bytes = fs::read(repo.join("core/Cargo.lock"))
        .map_err(|e| format!("failed to read core/Cargo.lock: {e}"))?;
    let hash = Sha256::digest(&lock_bytes);
    Ok(format!("{hash:x}"))
}

fn execute_windows_run(
    repo: &Path,
    plan: &WindowsPlan,
    coverage_path: Option<PathBuf>,
    owner_evidence_path: Option<PathBuf>,
    owner_nonce: Option<String>,
    evidence_vars_path: Option<PathBuf>,
) -> Result<i32, String> {
    let commit = match env::var("EXPECTED_JOURNAL_COMMIT") {
        Ok(c) if !c.trim().is_empty() => c,
        _ => get_git_head(repo)?,
    };
    let lock_sha256 = match env::var("EXPECTED_JOURNAL_CARGO_LOCK_SHA256") {
        Ok(l) if !l.trim().is_empty() => l,
        _ => get_lock_sha256(repo)?,
    };
    let owner_account = env::var("SOLSTONE_JOURNAL_WIN_OWNER_ACCOUNT").ok();

    let binding = SourceBinding {
        commit: commit.clone(),
        cargo_lock_sha256: lock_sha256.clone(),
        owner_account,
        prepared_owner_nonce: owner_nonce,
    };

    let owner_evidence = if let Some(ref path) = owner_evidence_path {
        let bytes = fs::read(path)
            .map_err(|e| format!("failed to read owner evidence {}: {e}", path.display()))?;
        let snapshot: OwnerEvidenceSnapshot = serde_json::from_slice(&bytes)
            .map_err(|e| format!("failed to parse owner evidence {}: {e}", path.display()))?;
        Some(snapshot)
    } else {
        None
    };

    let invocation_id = format!(
        "inv-{}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis()
    );

    let target_dir = repo.join("core/target");
    let _ = fs::create_dir_all(&target_dir);

    let package_run = execute_windows_packages(
        repo,
        plan,
        &target_dir,
        &invocation_id,
        &binding,
        &env::current_exe().map_err(|e| e.to_string())?,
    )?;
    let mut any_failed = package_run.failed();
    let mut rows = package_run.rows;

    for item in &plan.items {
        if is_package_suite(item) && item.status == PlanStatus::Ready {
            continue;
        }
        match item.status {
            PlanStatus::OptedOut => {
                println!("WIN_SUITE {} disposition=opted-out", item.id);
                rows.push(WindowsSuiteEvidenceRow {
                    suite_id: item.id.clone(),
                    disposition: WindowsDisposition::OptedOut,
                    commands: vec![],
                    exit_codes: vec![],
                    log_paths: vec![],
                    features: item.required_features.clone(),
                    executed_counts: vec![],
                    commit: commit.clone(),
                    cargo_lock_sha256: lock_sha256.clone(),
                    invocation_id: invocation_id.clone(),
                    nonce: None,
                    owner_account: None,
                    owner_sid: None,
                    elevated: None,
                    rail_matched: None,
                });
            }
            PlanStatus::Blocked(ref token) => {
                any_failed = true;
                eprintln!("suite {}: blocked, missing {token}", item.id);
                println!("WIN_SUITE {} disposition=blocked", item.id);
                rows.push(WindowsSuiteEvidenceRow {
                    suite_id: item.id.clone(),
                    disposition: WindowsDisposition::Blocked,
                    commands: vec![],
                    exit_codes: vec![],
                    log_paths: vec![],
                    features: item.required_features.clone(),
                    executed_counts: vec![],
                    commit: commit.clone(),
                    cargo_lock_sha256: lock_sha256.clone(),
                    invocation_id: invocation_id.clone(),
                    nonce: None,
                    owner_account: None,
                    owner_sid: None,
                    elevated: None,
                    rail_matched: None,
                });
            }
            PlanStatus::Ready => {
                let is_owner = item
                    .policy
                    .as_ref()
                    .map(|p| p.satisfaction.as_str() == "ordinary-owner")
                    .unwrap_or(false);

                let planned_cmd_str = r"cargo test --manifest-path core\Cargo.toml --locked -p solstone-core-journal-io --test windows_ordinary_owner_inventory --features test-hooks -- --nocapture".to_owned();

                if is_owner {
                    if let Some(owner) = &owner_evidence {
                        match verify_owner_credit(
                            owner,
                            &binding,
                            Some(&owner.nonce),
                            &item.required_features,
                        ) {
                            Ok(()) => {
                                println!("WIN_SUITE {} disposition=passed", item.id);
                                rows.push(WindowsSuiteEvidenceRow {
                                    suite_id: item.id.clone(),
                                    disposition: WindowsDisposition::Passed,
                                    commands: vec![planned_cmd_str],
                                    exit_codes: vec![owner.cargo_exit_code],
                                    log_paths: vec![],
                                    features: item.required_features.clone(),
                                    executed_counts: vec![],
                                    commit: commit.clone(),
                                    cargo_lock_sha256: lock_sha256.clone(),
                                    invocation_id: invocation_id.clone(),
                                    nonce: Some(owner.nonce.clone()),
                                    owner_account: Some(owner.expected_owner_account.clone()),
                                    owner_sid: Some(owner.owner_sid.clone()),
                                    elevated: Some(owner.elevated),
                                    rail_matched: Some(owner.passed),
                                });
                            }
                            Err(err) => {
                                any_failed = true;
                                eprintln!(
                                    "suite {}: owner credit verification failed: {err}",
                                    item.id
                                );
                                println!("WIN_SUITE {} disposition=failed", item.id);
                                rows.push(WindowsSuiteEvidenceRow {
                                    suite_id: item.id.clone(),
                                    disposition: WindowsDisposition::Failed,
                                    commands: vec![planned_cmd_str],
                                    exit_codes: vec![owner.cargo_exit_code],
                                    log_paths: vec![],
                                    features: item.required_features.clone(),
                                    executed_counts: vec![],
                                    commit: commit.clone(),
                                    cargo_lock_sha256: lock_sha256.clone(),
                                    invocation_id: invocation_id.clone(),
                                    nonce: Some(owner.nonce.clone()),
                                    owner_account: Some(owner.expected_owner_account.clone()),
                                    owner_sid: Some(owner.owner_sid.clone()),
                                    elevated: Some(owner.elevated),
                                    rail_matched: Some(owner.passed),
                                });
                            }
                        }
                    } else {
                        any_failed = true;
                        eprintln!(
                            "suite {}: ordinary-owner suite requires --owner-evidence",
                            item.id
                        );
                        println!("WIN_SUITE {} disposition=failed", item.id);
                        rows.push(WindowsSuiteEvidenceRow {
                            suite_id: item.id.clone(),
                            disposition: WindowsDisposition::Failed,
                            commands: vec![planned_cmd_str],
                            exit_codes: vec![1],
                            log_paths: vec![],
                            features: item.required_features.clone(),
                            executed_counts: vec![],
                            commit: commit.clone(),
                            cargo_lock_sha256: lock_sha256.clone(),
                            invocation_id: invocation_id.clone(),
                            nonce: None,
                            owner_account: None,
                            owner_sid: None,
                            elevated: None,
                            rail_matched: None,
                        });
                    }
                } else {
                    let mut item_commands = Vec::new();
                    let mut item_exits = Vec::new();
                    let mut item_logs = Vec::new();
                    let mut item_executed = Vec::new();
                    let mut item_disposition = WindowsDisposition::Passed;

                    for (cmd_idx, planned_cmd) in item.commands.iter().enumerate() {
                        let cmd_str = planned_cmd.argv.join(" ");
                        item_commands.push(cmd_str.clone());

                        let log_name = format!(
                            "journal-win-ci-{}-{}-{}.log",
                            item.id.replace(':', "_"),
                            cmd_idx,
                            invocation_id
                        );
                        let log_path = target_dir.join(&log_name);
                        item_logs.push(log_path.display().to_string());

                        let log_file = fs::File::create(&log_path).map_err(|e| {
                            format!("failed to create log file {}: {e}", log_path.display())
                        })?;
                        let err_file = log_file
                            .try_clone()
                            .map_err(|e| format!("failed to clone log file handle: {e}"))?;

                        let mut command = Command::new(&planned_cmd.argv[0]);
                        command.args(&planned_cmd.argv[1..]);
                        command.current_dir(repo);
                        command.stdout(Stdio::from(log_file));
                        command.stderr(Stdio::from(err_file));

                        let mut tree = match spawn_process_tree(&mut command) {
                            Ok(t) => t,
                            Err(err) => {
                                eprintln!("failed to spawn {cmd_str}: {err}");
                                item_disposition = WindowsDisposition::Failed;
                                item_exits.push(1);
                                item_executed.push(0);
                                break;
                            }
                        };

                        let timeout = Duration::from_secs(item.timeout_seconds);
                        let wait_res =
                            wait_bounded(&mut tree, timeout, Instant::now, thread::sleep);

                        let output_text = fs::read_to_string(&log_path).unwrap_or_default();
                        print!("{output_text}");
                        let _ = std::io::stdout().flush();

                        let exit_code = match wait_res {
                            Ok(status) => status.code().unwrap_or(1),
                            Err(err) if err == "timed out" => {
                                item_disposition = WindowsDisposition::TimedOut;
                                -1
                            }
                            Err(_) => {
                                item_disposition = WindowsDisposition::Failed;
                                -1
                            }
                        };

                        item_exits.push(exit_code);
                        let executed_count = parse_executed_count(&output_text);
                        item_executed.push(executed_count);

                        if item_disposition == WindowsDisposition::Passed {
                            if exit_code != 0 {
                                item_disposition = WindowsDisposition::Failed;
                            } else if (!planned_cmd.is_receipt && executed_count == 0)
                                || (planned_cmd.is_receipt && executed_count != 1)
                            {
                                item_disposition = WindowsDisposition::Unexecuted;
                            } else if let Err(marker_err) = verify_command_output(
                                &output_text,
                                &planned_cmd.expected_markers,
                                &planned_cmd.expected_marker_patterns,
                            ) {
                                eprintln!(
                                    "suite {} marker verification failed: {marker_err}",
                                    item.id
                                );
                                item_disposition = WindowsDisposition::Failed;
                            }
                        }

                        if item_disposition != WindowsDisposition::Passed {
                            break;
                        }
                    }

                    if item_disposition != WindowsDisposition::Passed {
                        any_failed = true;
                        let disp_str = match item_disposition {
                            WindowsDisposition::TimedOut => "timed-out",
                            WindowsDisposition::Unexecuted => "unexecuted",
                            WindowsDisposition::Blocked => "blocked",
                            WindowsDisposition::OptedOut => "opted-out",
                            _ => "failed",
                        };
                        println!("WIN_SUITE {} disposition={disp_str}", item.id);
                    } else {
                        if let Some(ref policy) = item.policy
                            && let Some(ref ack) = policy.acknowledgement
                        {
                            println!("{ack}");
                        }
                        println!("WIN_SUITE {} disposition=passed", item.id);
                    }

                    rows.push(WindowsSuiteEvidenceRow {
                        suite_id: item.id.clone(),
                        disposition: item_disposition,
                        commands: item_commands,
                        exit_codes: item_exits,
                        log_paths: item_logs,
                        features: item.required_features.clone(),
                        executed_counts: item_executed,
                        commit: commit.clone(),
                        cargo_lock_sha256: lock_sha256.clone(),
                        invocation_id: invocation_id.clone(),
                        nonce: None,
                        owner_account: None,
                        owner_sid: None,
                        elevated: None,
                        rail_matched: None,
                    });
                }
            }
        }
    }

    let mut report = WindowsCoverageReport {
        schema: WINDOWS_COVERAGE_SCHEMA.to_owned(),
        invocation_id,
        commit: commit.clone(),
        cargo_lock_sha256: lock_sha256.clone(),
        backup_evidence: None,
        cloud_sync_evidence: None,
        rows,
    };

    let backup_evidence = host_evidence_for_control("JOURNAL_WIN_CI_RUN_BACKUP", plan, &report)?;
    let cloud_sync_evidence =
        host_evidence_for_control("JOURNAL_WIN_CI_RUN_CLOUD_SYNC_TEST", plan, &report)?;
    report.backup_evidence = backup_evidence;
    report.cloud_sync_evidence = cloud_sync_evidence;

    let cov_path =
        coverage_path.unwrap_or_else(|| target_dir.join("journal-win-suite-coverage.json"));
    let report_bytes = serde_json::to_vec_pretty(&report)
        .map_err(|e| format!("failed to serialize coverage report: {e}"))?;
    fs::write(&cov_path, report_bytes).map_err(|e| {
        format!(
            "failed to write coverage report {}: {e}",
            cov_path.display()
        )
    })?;

    judge(plan, &report, owner_evidence.as_ref(), &binding)?;

    if let Some(vars_path) = evidence_vars_path {
        let backup = report
            .backup_evidence
            .as_deref()
            .ok_or_else(|| "missing backup evidence string".to_owned())?;
        let cloud = report
            .cloud_sync_evidence
            .as_deref()
            .ok_or_else(|| "missing cloud sync evidence string".to_owned())?;
        if !["not-run", "executed/pass"].contains(&backup) {
            return Err(format!("invalid backup evidence string {backup:?}"));
        }
        if !["skipped", "passed"].contains(&cloud) {
            return Err(format!("invalid cloud sync evidence string {cloud:?}"));
        }
        let vars_content = format!(
            "set JOURNAL_WIN_CI_BACKUP_EVIDENCE={backup}\r\nset JOURNAL_WIN_CI_CLOUD_SYNC_EVIDENCE={cloud}\r\n"
        );
        fs::write(&vars_path, vars_content.as_bytes()).map_err(|e| {
            format!(
                "failed to write evidence vars file {}: {e}",
                vars_path.display()
            )
        })?;
    }

    if any_failed { Ok(1) } else { Ok(0) }
}

fn validate_all(repo: &Path, registry_path: &Path) -> Result<(), String> {
    let registry = load_registry(registry_path)?;
    let boundary = scan_routine_boundaries(repo)?;
    let mut errors = Vec::new();
    if let Err(found) = validate_registry(repo, &registry) {
        errors.extend(found);
    }
    errors.extend(boundary_errors(&boundary));
    if errors.is_empty() {
        println!(
            "CI topology valid: {} Cargo integration targets, {} package scopes, {} named legs, {} hard-boundary findings",
            registry.suites.len(),
            registry.package_suites.len(),
            registry.legs.len(),
            boundary.len()
        );
        Ok(())
    } else {
        for error in &errors {
            eprintln!("- {error}");
        }
        Err(format!("CI topology has {} error(s)", errors.len()))
    }
}

#[derive(Clone, Debug, Default, Serialize)]
struct Selectors {
    sets: BTreeSet<String>,
    areas: BTreeSet<String>,
    packages: BTreeSet<String>,
    targets: BTreeSet<String>,
}

impl Selectors {
    fn is_empty(&self) -> bool {
        self.sets.is_empty()
            && self.areas.is_empty()
            && self.packages.is_empty()
            && self.targets.is_empty()
    }
}

fn parse_selectors(
    args: impl Iterator<Item = String>,
) -> Result<(Selectors, Option<PathBuf>), String> {
    parse_selectors_with_environment(args, environment_value)
}

fn parse_selectors_with_environment(
    mut args: impl Iterator<Item = String>,
    mut environment: impl FnMut(&str) -> Result<Option<String>, String>,
) -> Result<(Selectors, Option<PathBuf>), String> {
    let mut selectors = Selectors::default();
    let mut receipt = None;
    while let Some(argument) = args.next() {
        let (flag, inline) = argument
            .split_once('=')
            .map_or((argument.as_str(), None), |(flag, value)| {
                (flag, Some(value))
            });
        let value = match inline {
            Some(value) => value.to_owned(),
            None => args
                .next()
                .ok_or_else(|| format!("{flag} requires a value"))?,
        };
        match flag {
            "--sets" => extend_csv(&mut selectors.sets, &value, flag)?,
            "--areas" => extend_csv(&mut selectors.areas, &value, flag)?,
            "--packages" => extend_csv(&mut selectors.packages, &value, flag)?,
            "--targets" => extend_csv(&mut selectors.targets, &value, flag)?,
            "--receipt" => {
                if receipt.replace(PathBuf::from(value)).is_some() {
                    return Err("--receipt may be supplied only once".to_owned());
                }
            }
            _ => return Err(format!("unknown option {flag}")),
        }
    }
    extend_environment_selector(
        &mut selectors.sets,
        "SOLSTONE_CI_SETS",
        "--sets",
        &mut environment,
    )?;
    extend_environment_selector(
        &mut selectors.areas,
        "SOLSTONE_CI_AREAS",
        "--areas",
        &mut environment,
    )?;
    extend_environment_selector(
        &mut selectors.packages,
        "SOLSTONE_CI_PACKAGES",
        "--packages",
        &mut environment,
    )?;
    extend_environment_selector(
        &mut selectors.targets,
        "SOLSTONE_CI_TARGETS",
        "--targets",
        &mut environment,
    )?;
    if let Some(value) = environment("SOLSTONE_CI_RECEIPT")?
        && receipt.replace(PathBuf::from(value)).is_some()
    {
        return Err("receipt path was supplied by both argument and environment".to_owned());
    }
    Ok((selectors, receipt))
}

fn extend_csv(destination: &mut BTreeSet<String>, value: &str, flag: &str) -> Result<(), String> {
    let values = value
        .split(|character: char| character == ',' || character.is_ascii_whitespace())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .collect::<Vec<_>>();
    if values.is_empty() {
        return Err(format!("{flag} must name at least one value"));
    }
    destination.extend(values.into_iter().map(ToOwned::to_owned));
    Ok(())
}

fn extend_environment_selector(
    destination: &mut BTreeSet<String>,
    variable: &str,
    flag: &str,
    environment: &mut impl FnMut(&str) -> Result<Option<String>, String>,
) -> Result<(), String> {
    if let Some(value) = environment(variable)? {
        extend_csv(destination, &value, flag)?;
    }
    Ok(())
}

fn environment_value(variable: &str) -> Result<Option<String>, String> {
    let Some(value) = env::var_os(variable) else {
        return Ok(None);
    };
    let value = value
        .into_string()
        .map_err(|_| format!("{variable} is not valid UTF-8"))?;
    Ok((!value.trim().is_empty()).then_some(value))
}

#[derive(Clone, Debug)]
enum ItemKind {
    Suite {
        package: String,
        target: String,
        required_features: Vec<String>,
        runtime: String,
        test_threads: Option<u8>,
    },
    Package {
        package: String,
        features: Vec<String>,
        runtime: String,
        test_threads: Option<u8>,
    },
    Leg {
        make_target: String,
    },
}

#[derive(Clone, Debug)]
struct PlanItem {
    id: String,
    set: String,
    areas: Vec<String>,
    packages: Vec<String>,
    platforms: Vec<String>,
    prerequisites: Vec<String>,
    timeout: String,
    serial_group: Option<String>,
    default_full: bool,
    kind: ItemKind,
}

impl From<&Suite> for PlanItem {
    fn from(suite: &Suite) -> Self {
        Self {
            id: suite.id.clone(),
            set: suite.set.clone(),
            areas: suite.areas.clone(),
            packages: vec![suite.package.clone()],
            platforms: suite.platforms.clone(),
            prerequisites: suite.prerequisites.clone(),
            timeout: suite.timeout.clone(),
            serial_group: suite.serial_group.clone(),
            default_full: suite.default_full,
            kind: ItemKind::Suite {
                package: suite.package.clone(),
                target: suite.target.clone(),
                required_features: suite.required_features.clone(),
                runtime: suite.runtime.clone(),
                test_threads: suite.test_threads,
            },
        }
    }
}

impl From<&Leg> for PlanItem {
    fn from(leg: &Leg) -> Self {
        Self {
            id: leg.id.clone(),
            set: leg.set.clone(),
            areas: leg.areas.clone(),
            packages: leg.packages.clone(),
            platforms: leg.platforms.clone(),
            prerequisites: leg.prerequisites.clone(),
            timeout: leg.timeout.clone(),
            serial_group: leg.serial_group.clone(),
            default_full: leg.default_full,
            kind: ItemKind::Leg {
                make_target: leg.make_target.clone(),
            },
        }
    }
}

impl From<&PackageSuite> for PlanItem {
    fn from(package_suite: &PackageSuite) -> Self {
        Self {
            id: package_suite.id.clone(),
            set: package_suite.set.clone(),
            areas: package_suite.areas.clone(),
            packages: vec![package_suite.package.clone()],
            platforms: package_suite.platforms.clone(),
            prerequisites: package_suite.prerequisites.clone(),
            timeout: package_suite.timeout.clone(),
            serial_group: package_suite.serial_group.clone(),
            default_full: package_suite.default_full,
            kind: ItemKind::Package {
                package: package_suite.package.clone(),
                features: package_suite.features.clone(),
                runtime: package_suite.runtime.clone(),
                test_threads: package_suite.test_threads,
            },
        }
    }
}

fn all_items(registry: &Registry) -> Vec<PlanItem> {
    registry
        .legs
        .iter()
        .map(PlanItem::from)
        .chain(registry.package_suites.iter().map(PlanItem::from))
        .chain(registry.suites.iter().map(PlanItem::from))
        .collect()
}

fn select(registry: &Registry, selectors: &Selectors) -> Result<Vec<PlanItem>, String> {
    let items = all_items(registry);
    reject_unknown_selectors(registry, &items, selectors)?;
    let selected = items
        .into_iter()
        .filter(|item| {
            if selectors.is_empty() {
                return item.default_full;
            }
            matches_dimension(&selectors.sets, std::slice::from_ref(&item.set))
                && matches_dimension(&selectors.areas, &item.areas)
                && matches_dimension(&selectors.packages, &item.packages)
                && (selectors.targets.is_empty()
                    || selectors.targets.contains(&item.id)
                    || match &item.kind {
                        ItemKind::Suite { target, .. } => selectors.targets.contains(target),
                        ItemKind::Leg { .. } | ItemKind::Package { .. } => false,
                    })
        })
        .collect::<Vec<_>>();
    if selected.is_empty() {
        return Err("selectors matched zero CI entries".to_owned());
    }
    Ok(selected)
}

fn matches_dimension(selectors: &BTreeSet<String>, values: &[String]) -> bool {
    selectors.is_empty() || values.iter().any(|value| selectors.contains(value))
}

fn reject_unknown_selectors(
    registry: &Registry,
    items: &[PlanItem],
    selectors: &Selectors,
) -> Result<(), String> {
    let known_sets = registry.sets.iter().cloned().collect::<BTreeSet<_>>();
    let known_areas = registry.areas.iter().cloned().collect::<BTreeSet<_>>();
    let known_packages = items
        .iter()
        .flat_map(|item| item.packages.iter().cloned())
        .collect::<BTreeSet<_>>();
    let mut known_targets = items
        .iter()
        .map(|item| item.id.clone())
        .collect::<BTreeSet<_>>();
    known_targets.extend(items.iter().filter_map(|item| match &item.kind {
        ItemKind::Suite { target, .. } => Some(target.clone()),
        ItemKind::Leg { .. } | ItemKind::Package { .. } => None,
    }));
    let mut errors = Vec::new();
    collect_unknown("set", &selectors.sets, &known_sets, &mut errors);
    collect_unknown("area", &selectors.areas, &known_areas, &mut errors);
    collect_unknown("package", &selectors.packages, &known_packages, &mut errors);
    collect_unknown("target", &selectors.targets, &known_targets, &mut errors);
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join("\n"))
    }
}

fn collect_unknown(
    kind: &str,
    requested: &BTreeSet<String>,
    known: &BTreeSet<String>,
    errors: &mut Vec<String>,
) {
    for value in requested.difference(known) {
        errors.push(format!("unknown {kind} selector {value:?}"));
    }
}

fn print_plan(plan: &[PlanItem], selectors: &Selectors) {
    if selectors.is_empty() {
        println!("Default full CI plan ({} entries)", plan.len());
    } else {
        println!("Selected CI plan ({} entries)", plan.len());
    }
    for item in plan {
        let kind = match item.kind {
            ItemKind::Suite { .. } => "suite",
            ItemKind::Package { .. } => "package",
            ItemKind::Leg { .. } => "leg",
        };
        println!(
            "{kind}\t{}\tset={}\tareas={}\tpackages={}\tplatforms={}\tprerequisites={}\ttimeout={}\tserial={}",
            item.id,
            item.set,
            item.areas.join(","),
            item.packages.join(","),
            item.platforms.join(","),
            item.prerequisites.join(","),
            item.timeout,
            item.serial_group.as_deref().unwrap_or("-")
        );
    }
    println!(
        "Excluded from the default: differential -> reserved excluded lane, no suites registered; race -> make check-rust-race or SETS=race; live -> operator-only live validation."
    );
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
enum Verdict {
    Pass,
    Fail,
    Blocked,
    Skip,
    Inconclusive,
}

#[derive(Debug, Serialize)]
struct ResultRow {
    id: String,
    verdict: Verdict,
    duration_ms: u128,
    cpu_user_ms: u128,
    cpu_system_ms: u128,
    command: Vec<String>,
    log_path: Option<String>,
    detail: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    coverage: Option<Vec<CoverageEntry>>,
}

#[derive(Debug, Serialize)]
struct Receipt {
    schema: &'static str,
    revision: String,
    started_unix: u64,
    selectors: Selectors,
    results: Vec<ResultRow>,
}

fn execute(
    repo: &Path,
    registry: &Registry,
    selectors: Selectors,
    plan: Vec<PlanItem>,
    receipt_path: Option<PathBuf>,
) -> Result<i32, String> {
    ensure_clean_tree(repo)?;
    let revision = command_stdout(repo, "git", &["rev-parse", "HEAD"])?;
    let started_unix = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| format!("system clock: {error}"))?
        .as_secs();
    let current_platform = env::consts::OS;
    let log_root = default_log_root(repo, &revision, started_unix);
    fs::create_dir_all(&log_root)
        .map_err(|error| format!("create log directory {}: {error}", log_root.display()))?;
    let mut prerequisite_cache = BTreeMap::<String, Result<(), String>>::new();
    let prebuilt = load_verified_manifest(repo, &revision)?;
    if let Some((ref manifest, ref path)) = prebuilt {
        println!(
            "solstone-ci: using prebuilt test manifest ({} entries) from {}",
            manifest.entries.len(),
            path.display()
        );
    }
    let mut results = Vec::new();

    for (index, item) in plan.into_iter().enumerate() {
        let prebuilt_entry = prebuilt
            .as_ref()
            .and_then(|(manifest, _)| manifest.entries.get(&item.id))
            .filter(|entry| {
                matches!(item.kind, ItemKind::Suite { .. } | ItemKind::Package { .. })
                    && !entry.binaries.is_empty()
                    && entry
                        .binaries
                        .iter()
                        .all(|binary| resolve_prebuilt_path(repo, &binary.executable).is_file())
            });
        let command = match prebuilt_entry {
            Some(entry) => prebuilt_item_command(repo, &item, entry),
            None => item_command(&item),
        };
        println!("\n==> {}", item.id);
        if !item
            .platforms
            .iter()
            .any(|platform| platform == current_platform)
        {
            println!(
                "SKIP {}: platform {current_platform} is outside {:?}",
                item.id, item.platforms
            );
            results.push(ResultRow {
                id: item.id,
                verdict: Verdict::Skip,
                duration_ms: 0,
                cpu_user_ms: 0,
                cpu_system_ms: 0,
                command,
                log_path: None,
                detail: format!("platform {current_platform} not selected"),
                coverage: None,
            });
            continue;
        }
        if item.set == "differential" {
            println!(
                "BLOCKED {}: differential suites remain in the reserved excluded lane",
                item.id
            );
            results.push(ResultRow {
                id: item.id,
                verdict: Verdict::Blocked,
                duration_ms: 0,
                cpu_user_ms: 0,
                cpu_system_ms: 0,
                command,
                log_path: None,
                detail: "reserved excluded lane: differential".to_owned(),
                coverage: None,
            });
            continue;
        }
        let mut blocked = Vec::new();
        for prerequisite in &item.prerequisites {
            let result = prerequisite_cache
                .entry(prerequisite.clone())
                .or_insert_with(|| check_prerequisite(repo, prerequisite));
            if let Err(error) = result {
                blocked.push(format!("{prerequisite}: {error}"));
            }
        }
        if !blocked.is_empty() {
            let detail = blocked.join("; ");
            println!("BLOCKED {}: {detail}", item.id);
            results.push(ResultRow {
                id: item.id,
                verdict: Verdict::Blocked,
                duration_ms: 0,
                cpu_user_ms: 0,
                cpu_system_ms: 0,
                command,
                log_path: None,
                detail,
                coverage: None,
            });
            continue;
        }

        let timeout = *registry
            .timeouts
            .get(&item.timeout)
            .ok_or_else(|| format!("unknown timeout class {}", item.timeout))?;
        let log_path = log_root.join(format!("{:03}-{}.log", index + 1, safe_id(&item.id)));
        let coverage_path = log_path.with_extension("coverage.json");
        let receipt_log_path = log_path
            .strip_prefix(repo)
            .unwrap_or(&log_path)
            .to_string_lossy()
            .replace('\\', "/");
        println!("log: {receipt_log_path}");
        let started = Instant::now();
        let outcome = match prebuilt_entry {
            Some(entry) => run_prebuilt_item(
                repo,
                &item,
                entry,
                Duration::from_secs(timeout),
                &log_path,
                &coverage_path,
            ),
            None => run_item(
                repo,
                &item,
                Duration::from_secs(timeout),
                &log_path,
                &coverage_path,
                prebuilt.as_ref().is_some_and(|(m, _)| {
                    let debug = m.target_dir.join("debug");
                    [
                        "solstone-ci",
                        "solstone-windows-crosscheck",
                        "solstone-core",
                    ]
                    .iter()
                    .all(|bin| {
                        debug
                            .join(format!("{bin}{}", env::consts::EXE_SUFFIX))
                            .is_file()
                    })
                }),
            ),
        };
        let duration_ms = started.elapsed().as_millis();
        let (verdict, detail, cpu_user_ms, cpu_system_ms) = match outcome {
            Ok(outcome) if outcome.status.is_some_and(|status| status.success()) => (
                Verdict::Pass,
                "exit 0".to_owned(),
                outcome.cpu_user_ms,
                outcome.cpu_system_ms,
            ),
            Ok(outcome) if outcome.status.is_some() => {
                let exit = outcome
                    .status
                    .and_then(|status| status.code())
                    .unwrap_or(128);
                let classification = if item.set == "race" {
                    fs::read_to_string(&log_path)
                        .map(|log| race_log_inconclusive(&log))
                        .map_err(|error| format!("read race log {}: {error}", log_path.display()))
                } else {
                    Ok(false)
                };
                match classification {
                    Ok(true) => (
                        Verdict::Inconclusive,
                        format!("race gate reported host-contention inconclusive (exit {exit})"),
                        outcome.cpu_user_ms,
                        outcome.cpu_system_ms,
                    ),
                    Ok(false) => (
                        Verdict::Fail,
                        format!("exit {exit}"),
                        outcome.cpu_user_ms,
                        outcome.cpu_system_ms,
                    ),
                    Err(error) => (Verdict::Blocked, error, 0, 0),
                }
            }
            Ok(outcome) => (
                Verdict::Inconclusive,
                format!("timed out after {timeout}s"),
                outcome.cpu_user_ms,
                outcome.cpu_system_ms,
            ),
            Err(error) => (Verdict::Blocked, error, 0, 0),
        };
        let coverage = read_coverage_report(&coverage_path);
        let detail = match &coverage {
            Some(entries) if !entries.is_empty() => {
                format!("{detail}; excluded {}", format_coverage_detail(entries))
            }
            _ => detail,
        };
        let label = match &verdict {
            Verdict::Pass => "PASS",
            Verdict::Fail => "FAIL",
            Verdict::Blocked => "BLOCKED",
            Verdict::Skip => "SKIP",
            Verdict::Inconclusive => "INCONCLUSIVE",
        };
        println!("{label} {} ({duration_ms} ms): {detail}", item.id);
        results.push(ResultRow {
            id: item.id,
            verdict,
            duration_ms,
            cpu_user_ms,
            cpu_system_ms,
            command,
            log_path: Some(receipt_log_path),
            detail,
            coverage,
        });
    }

    let receipt = Receipt {
        schema: "solstone-ci-receipt-v1",
        revision: revision.clone(),
        started_unix,
        selectors,
        results,
    };
    let path = receipt_path.unwrap_or_else(|| default_receipt_path(repo, &revision, started_unix));
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("create receipt directory {}: {error}", parent.display()))?;
    }
    fs::write(
        &path,
        serde_json::to_vec_pretty(&receipt).map_err(|error| error.to_string())?,
    )
    .map_err(|error| format!("write receipt {}: {error}", path.display()))?;
    println!("\nCI receipt: {}", path.display());

    let hard = receipt.results.iter().any(|row| {
        matches!(
            row.verdict,
            Verdict::Fail | Verdict::Blocked | Verdict::Inconclusive
        )
    });
    Ok(i32::from(hard))
}

fn item_command(item: &PlanItem) -> Vec<String> {
    match &item.kind {
        ItemKind::Leg { make_target } => vec![
            "make".to_owned(),
            "--no-print-directory".to_owned(),
            make_target.clone(),
        ],
        ItemKind::Suite {
            package,
            target,
            required_features,
            runtime,
            test_threads,
        } => {
            let mut command = vec![
                "make".to_owned(),
                "--no-print-directory".to_owned(),
                "check-rust-registry-suite".to_owned(),
                format!("CI_PACKAGE={package}"),
                format!("CI_TARGET={target}"),
                format!("CI_FEATURES={}", required_features.join(",")),
                format!("CI_RUNTIME={runtime}"),
            ];
            if let Some(threads) = test_threads {
                command.push(format!("CI_TEST_THREADS={threads}"));
            }
            command
        }
        ItemKind::Package {
            package,
            features,
            runtime,
            test_threads,
        } => {
            let mut command = vec![
                "make".to_owned(),
                "--no-print-directory".to_owned(),
                "check-rust-registry-package".to_owned(),
                format!("CI_PACKAGE={package}"),
                format!("CI_FEATURES={}", features.join(",")),
                format!("CI_RUNTIME={runtime}"),
            ];
            if let Some(threads) = test_threads {
                command.push(format!("CI_TEST_THREADS={threads}"));
            }
            command
        }
    }
}

fn item_test_threads(item: &PlanItem) -> u8 {
    match &item.kind {
        ItemKind::Suite { test_threads, .. } | ItemKind::Package { test_threads, .. } => {
            test_threads.unwrap_or(1)
        }
        ItemKind::Leg { .. } => 1,
    }
}

fn resolve_prebuilt_path(repo: &Path, path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        repo.join(path)
    }
}

fn prebuilt_item_command(repo: &Path, item: &PlanItem, entry: &PrebuiltEntry) -> Vec<String> {
    let threads = item_test_threads(item);
    let mut argv = Vec::with_capacity(entry.binaries.len() + 1);
    for binary in &entry.binaries {
        argv.push(
            resolve_prebuilt_path(repo, &binary.executable)
                .strip_prefix(repo)
                .unwrap_or(&binary.executable)
                .to_string_lossy()
                .replace('\\', "/"),
        );
    }
    argv.push(format!("--test-threads={threads}"));
    argv
}

fn run_prebuilt_item(
    repo: &Path,
    item: &PlanItem,
    entry: &PrebuiltEntry,
    timeout: Duration,
    log_path: &Path,
    coverage_path: &Path,
) -> Result<RunOutcome, String> {
    let entry_tmp = EntryTempDir::create();
    let mut log = File::create(log_path)
        .map_err(|error| format!("create log {}: {error}", log_path.display()))?;
    writeln!(log, "ci entry TMPDIR={}", entry_tmp.path().display())
        .map_err(|error| format!("write log {}: {error}", log_path.display()))?;

    let threads_arg = format!("--test-threads={}", item_test_threads(item));
    let manifest_dir = resolve_prebuilt_path(repo, &entry.manifest_dir);
    let cargo_bin = env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let before = child_cpu_usage()?;
    let started = Instant::now();
    let mut final_status: Option<ExitStatus> = None;

    for binary in &entry.binaries {
        let Some(remaining) = timeout.checked_sub(started.elapsed()) else {
            let (cpu_user_ms, cpu_system_ms) = child_cpu_delta(before)?;
            return Ok(RunOutcome {
                status: None,
                cpu_user_ms,
                cpu_system_ms,
            });
        };
        let executable = resolve_prebuilt_path(repo, &binary.executable);
        let display_exec = executable
            .strip_prefix(repo)
            .unwrap_or(&executable)
            .to_string_lossy()
            .replace('\\', "/");
        writeln!(log, "     Running {} ({display_exec})", binary.label)
            .map_err(|error| format!("write log {}: {error}", log_path.display()))?;
        log.flush()
            .map_err(|error| format!("flush log {}: {error}", log_path.display()))?;

        let stdout_log = log
            .try_clone()
            .map_err(|error| format!("clone log {}: {error}", log_path.display()))?;
        let stderr_log = log
            .try_clone()
            .map_err(|error| format!("clone log {}: {error}", log_path.display()))?;

        let mut command = Command::new(&executable);
        pin_ci_cargo_environment(&mut command);
        command
            .arg(&threads_arg)
            .current_dir(&manifest_dir)
            .env("CARGO", &cargo_bin)
            .env("CARGO_MANIFEST_DIR", &manifest_dir)
            .env("CARGO_PKG_NAME", &entry.package)
            .env("CARGO_NET_OFFLINE", "true")
            .env("TMPDIR", entry_tmp.path())
            .env_remove("SOLSTONE_CI_ENTRY_TMPDIR")
            .env(COVERAGE_REPORT_PATH_ENV, coverage_path)
            .env_remove("CI_TEST_THREADS")
            .env_remove("MAKEFLAGS")
            .env_remove("MFLAGS")
            .env_remove("GNUMAKEFLAGS")
            .env_remove("MAKELEVEL")
            .env_remove("MAKEOVERRIDES")
            .stdin(Stdio::null())
            .stdout(Stdio::from(stdout_log))
            .stderr(Stdio::from(stderr_log));
        for (bin_name, bin_path) in &entry.package_bins {
            command.env(
                format!("CARGO_BIN_EXE_{bin_name}"),
                resolve_prebuilt_path(repo, bin_path),
            );
        }
        if entry_tmp.owned {
            command.env("SOLSTONE_CI_ENTRY_TMPDIR", entry_tmp.path());
        }
        #[cfg(unix)]
        command.process_group(0);

        let mut child = command
            .spawn()
            .map_err(|error| format!("start prebuilt {}: {error}", executable.display()))?;
        let bin_started = Instant::now();
        let status = loop {
            match child.try_wait() {
                Ok(Some(status)) => break Some(status),
                Ok(None) if bin_started.elapsed() < remaining => {
                    thread::sleep(Duration::from_millis(50));
                }
                Ok(None) => {
                    terminate_child_tree(&mut child)?;
                    break None;
                }
                Err(error) => return Err(format!("wait for {}: {error}", item.id)),
            }
        };
        match status {
            Some(status) if status.success() => {
                final_status = Some(status);
            }
            Some(status) => {
                let (cpu_user_ms, cpu_system_ms) = child_cpu_delta(before)?;
                return Ok(RunOutcome {
                    status: Some(status),
                    cpu_user_ms,
                    cpu_system_ms,
                });
            }
            None => {
                let (cpu_user_ms, cpu_system_ms) = child_cpu_delta(before)?;
                return Ok(RunOutcome {
                    status: None,
                    cpu_user_ms,
                    cpu_system_ms,
                });
            }
        }
    }

    let (cpu_user_ms, cpu_system_ms) = child_cpu_delta(before)?;
    Ok(RunOutcome {
        status: final_status,
        cpu_user_ms,
        cpu_system_ms,
    })
}

struct RunOutcome {
    status: Option<ExitStatus>,
    cpu_user_ms: u128,
    cpu_system_ms: u128,
}

fn run_item(
    repo: &Path,
    item: &PlanItem,
    timeout: Duration,
    log_path: &Path,
    coverage_path: &Path,
    prebuilt_bins_ready: bool,
) -> Result<RunOutcome, String> {
    let argv = item_command(item);
    let entry_tmp = EntryTempDir::create();
    let mut log = File::create(log_path)
        .map_err(|error| format!("create log {}: {error}", log_path.display()))?;
    writeln!(log, "ci entry TMPDIR={}", entry_tmp.path().display())
        .map_err(|error| format!("write log {}: {error}", log_path.display()))?;
    let stderr_log = log
        .try_clone()
        .map_err(|error| format!("clone log {}: {error}", log_path.display()))?;
    let before = child_cpu_usage()?;
    let mut command = Command::new(&argv[0]);
    pin_ci_cargo_environment(&mut command);
    command
        .args(&argv[1..])
        .current_dir(repo)
        .env("CARGO_NET_OFFLINE", "true")
        .env("TMPDIR", entry_tmp.path())
        .env_remove("SOLSTONE_CI_ENTRY_TMPDIR")
        .env_remove("SOLSTONE_CI_PREBUILT_BINS")
        .env(COVERAGE_REPORT_PATH_ENV, coverage_path)
        .env_remove("CI_TEST_THREADS")
        .env_remove("MAKEFLAGS")
        .env_remove("MFLAGS")
        .env_remove("GNUMAKEFLAGS")
        .env_remove("MAKELEVEL")
        .env_remove("MAKEOVERRIDES")
        .stdin(Stdio::null())
        .stdout(Stdio::from(log))
        .stderr(Stdio::from(stderr_log));
    if prebuilt_bins_ready {
        command.env("SOLSTONE_CI_PREBUILT_BINS", "1");
    }
    if entry_tmp.owned {
        command.env("SOLSTONE_CI_ENTRY_TMPDIR", entry_tmp.path());
    }
    #[cfg(unix)]
    command.process_group(0);
    let mut child = command
        .spawn()
        .map_err(|error| format!("start {}: {error}", argv.join(" ")))?;
    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                let (cpu_user_ms, cpu_system_ms) = child_cpu_delta(before)?;
                return Ok(RunOutcome {
                    status: Some(status),
                    cpu_user_ms,
                    cpu_system_ms,
                });
            }
            Ok(None) if started.elapsed() < timeout => thread::sleep(Duration::from_millis(200)),
            Ok(None) => {
                terminate_child_tree(&mut child)?;
                let (cpu_user_ms, cpu_system_ms) = child_cpu_delta(before)?;
                return Ok(RunOutcome {
                    status: None,
                    cpu_user_ms,
                    cpu_system_ms,
                });
            }
            Err(error) => return Err(format!("wait for {}: {error}", item.id)),
        }
    }
}

/// The temporary directory one entry's commands get as `TMPDIR`.
///
/// On Linux each entry gets its own directory on the `/dev/shm` tmpfs when it
/// has room, removed when the entry ends: suites that sync their fixtures to
/// disk run several times faster there, and `make ci` already gives its tests
/// a tmpfs. Everywhere else, and when `/dev/shm` is missing or short of space,
/// entries keep the shared `/var/tmp`. A test that names `/var/tmp` itself is
/// unaffected either way.
struct EntryTempDir {
    path: PathBuf,
    owned: bool,
}

impl EntryTempDir {
    #[cfg(target_os = "linux")]
    fn create() -> Self {
        use std::os::unix::fs::DirBuilderExt;
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(0);
        const SHM: &str = "/dev/shm";
        const MIN_FREE_BYTES: u64 = 4 << 30;

        let free = nix::sys::statvfs::statvfs(SHM)
            .map(|stat| stat.blocks_available().saturating_mul(stat.fragment_size()));
        if matches!(free, Ok(bytes) if bytes >= MIN_FREE_BYTES) {
            // Keep the name to two characters: `/dev/shm/xy` is only three
            // longer than `/var/tmp`, so a socket a test binds under its temp
            // root stays inside the Unix socket path limit.
            const ALPHABET: &[u8] = b"abcdefghijklmnopqrstuvwxyz0123456789";
            let seed = std::process::id() as usize;
            for attempt in 0..ALPHABET.len() * ALPHABET.len() {
                let index = (seed + NEXT.fetch_add(1, Ordering::Relaxed) as usize + attempt)
                    % (ALPHABET.len() * ALPHABET.len());
                let name = [
                    ALPHABET[index / ALPHABET.len()],
                    ALPHABET[index % ALPHABET.len()],
                ];
                let path = PathBuf::from(SHM).join(std::str::from_utf8(&name).expect("ascii"));
                match fs::DirBuilder::new().mode(0o700).create(&path) {
                    Ok(()) => return Self { path, owned: true },
                    Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                    Err(_) => break,
                }
            }
        }
        Self::shared()
    }

    #[cfg(not(target_os = "linux"))]
    fn create() -> Self {
        Self::shared()
    }

    fn shared() -> Self {
        Self {
            path: PathBuf::from("/var/tmp"),
            owned: false,
        }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for EntryTempDir {
    fn drop(&mut self) {
        if self.owned
            && let Err(error) = fs::remove_dir_all(&self.path)
        {
            eprintln!(
                "solstone-ci: could not remove entry TMPDIR {}: {error}",
                self.path.display()
            );
        }
    }
}

fn default_log_root(repo: &Path, revision: &str, started_unix: u64) -> PathBuf {
    repo.join("target/ci-logs")
        .join(format!("{revision}-{started_unix}"))
}

fn default_receipt_path(repo: &Path, revision: &str, started_unix: u64) -> PathBuf {
    repo.join("target/ci-receipts")
        .join(format!("{revision}-{started_unix}.json"))
}

#[cfg(unix)]
fn child_cpu_usage() -> Result<(i64, i64), String> {
    use nix::sys::resource::{UsageWho, getrusage};
    use nix::sys::time::TimeValLike;

    let usage = getrusage(UsageWho::RUSAGE_CHILDREN)
        .map_err(|error| format!("read child CPU usage: {error}"))?;
    Ok((
        usage.user_time().num_microseconds(),
        usage.system_time().num_microseconds(),
    ))
}

#[cfg(not(unix))]
fn child_cpu_usage() -> Result<(i64, i64), String> {
    Ok((0, 0))
}

fn child_cpu_delta(before: (i64, i64)) -> Result<(u128, u128), String> {
    let after = child_cpu_usage()?;
    Ok((
        after.0.saturating_sub(before.0) as u128 / 1_000,
        after.1.saturating_sub(before.1) as u128 / 1_000,
    ))
}

fn terminate_child_tree(child: &mut std::process::Child) -> Result<(), String> {
    #[cfg(unix)]
    {
        use nix::errno::Errno;
        use nix::sys::signal::{Signal, killpg};
        use nix::unistd::Pid;

        let group = Pid::from_raw(child.id() as i32);
        let signal_group = |signal| match killpg(group, signal) {
            Ok(()) | Err(Errno::ESRCH) => Ok(()),
            Err(error) => Err(format!("signal timed-out process group {group}: {error}")),
        };
        let group_exists = || match killpg(group, None::<Signal>) {
            Ok(()) | Err(Errno::EPERM) => Ok(true),
            Err(Errno::ESRCH) => Ok(false),
            Err(error) => Err(format!("inspect timed-out process group {group}: {error}")),
        };
        let wait_for_group =
            |child: &mut std::process::Child, deadline: Duration| -> Result<bool, String> {
                let started = Instant::now();
                let mut reaped = false;
                while started.elapsed() < deadline {
                    if !reaped {
                        reaped = child
                            .try_wait()
                            .map_err(|error| format!("reap timed-out child: {error}"))?
                            .is_some();
                    }
                    if reaped && !group_exists()? {
                        return Ok(true);
                    }
                    thread::sleep(Duration::from_millis(50));
                }
                Ok(false)
            };

        signal_group(Some(Signal::SIGTERM))?;
        if wait_for_group(child, Duration::from_secs(2))? {
            return Ok(());
        }
        signal_group(Some(Signal::SIGKILL))?;
        if wait_for_group(child, Duration::from_secs(2))? {
            Ok(())
        } else {
            Err(format!(
                "timed-out process group {group} survived SIGKILL or could not be reaped"
            ))
        }
    }
    #[cfg(not(unix))]
    {
        child
            .kill()
            .map_err(|error| format!("kill timed-out child: {error}"))?;
        let started = Instant::now();
        while started.elapsed() < Duration::from_secs(2) {
            if child
                .try_wait()
                .map_err(|error| format!("reap timed-out child: {error}"))?
                .is_some()
            {
                return Ok(());
            }
            thread::sleep(Duration::from_millis(50));
        }
        Err("timed-out child could not be reaped after kill".to_owned())
    }
}

fn ensure_clean_tree(repo: &Path) -> Result<(), String> {
    let output = Command::new("git")
        .args(["status", "--porcelain=v1", "--untracked-files=normal"])
        .current_dir(repo)
        .output()
        .map_err(|error| format!("inspect worktree before CI run: {error}"))?;
    if !output.status.success() {
        return Err("git status failed before CI run".to_owned());
    }
    let dirty =
        String::from_utf8(output.stdout).map_err(|error| format!("decode git status: {error}"))?;
    if dirty.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "CI execution requires a clean final tree so receipt SHA provenance is exact:\n{}",
            dirty.trim_end()
        ))
    }
}

fn safe_id(id: &str) -> String {
    id.chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || matches!(character, '-' | '_') {
                character
            } else {
                '-'
            }
        })
        .collect()
}

fn format_coverage_detail(entries: &[CoverageEntry]) -> String {
    entries
        .iter()
        .map(|entry| format!("{} of {} ({})", entry.excluded, entry.declared, entry.scope))
        .collect::<Vec<_>>()
        .join(", ")
}

fn race_log_inconclusive(log: &str) -> bool {
    log.lines()
        .rev()
        .find(|line| line.starts_with("check-rust-race: "))
        .is_some_and(|summary| summary.starts_with("check-rust-race: INCONCLUSIVE ("))
}

fn check_prerequisite(repo: &Path, prerequisite: &str) -> Result<(), String> {
    let success = match prerequisite {
        "cargo-cache" => command_status(
            repo,
            "cargo",
            &[
                "fetch",
                "--manifest-path",
                "core/Cargo.toml",
                "--locked",
                "--offline",
            ],
        )?,
        "cargo-deny" => command_status(repo, "cargo", &["deny", "--version"])?,
        "msrv" => command_status(repo, "rustup", &["run", "1.95.0", "rustc", "--version"])?,
        "onnx-runtime" => command_status(
            repo,
            "make",
            &["--no-print-directory", "check-rust-onnx-ready"],
        )?,
        "pdf-runtime" => command_status(
            repo,
            "make",
            &["--no-print-directory", "check-rust-pdf-ready"],
        )?,
        "apple-sdk" => {
            env::consts::OS == "macos"
                && command_status(repo, "xcrun", &["--sdk", "iphoneos", "--show-sdk-path"])?
                && command_status(
                    repo,
                    "rustup",
                    &[
                        "run",
                        "1.97.1",
                        "rustc",
                        "--target",
                        "aarch64-apple-ios",
                        "--print",
                        "target-libdir",
                    ],
                )?
        }
        "ios-onnx-runtime" => command_status(
            repo,
            "make",
            &["--no-print-directory", "check-rust-ios-ready"],
        )?,
        "host-tools" => host_tools_ready(repo)?,
        "backup-bridge-archive" => {
            return backup_bridge_archive_supplied(
                env::var("RUSTFLAGS").ok().as_deref(),
                env::var("CARGO_ENCODED_RUSTFLAGS").ok().as_deref(),
            );
        }
        other => return Err(format!("runner does not know prerequisite {other}")),
    };
    if success {
        Ok(())
    } else {
        Err("not prepared; run the corresponding make ci-full-prep target".to_owned())
    }
}

/// The backup bridge archive is built and linked by the caller, never by
/// ci-full-prep, so the runner can only see whether the flags name it.
fn backup_bridge_archive_supplied(
    rustflags: Option<&str>,
    encoded_rustflags: Option<&str>,
) -> Result<(), String> {
    if [rustflags, encoded_rustflags]
        .into_iter()
        .flatten()
        .any(|flags| flags.contains("restic_bridge"))
    {
        Ok(())
    } else {
        Err("no restic_bridge archive in RUSTFLAGS; the caller links the maintained Go archive and its system libraries".to_owned())
    }
}

fn host_tools_ready(repo: &Path) -> Result<bool, String> {
    let mut required = vec![
        "make",
        "/usr/bin/make",
        "/usr/bin/uname",
        "/bin/pwd",
        "/bin/sh",
        "chmod",
        "find",
        "mkdir",
        "mktemp",
        "/usr/bin/printf",
        "rm",
        "uname",
    ];
    match env::consts::OS {
        "linux" => required.push("/usr/bin/sha256sum"),
        "macos" => required.extend(["/usr/bin/shasum", "cc"]),
        _ => {}
    }

    let mut missing = Vec::new();
    for tool in required {
        let available = command_status(
            repo,
            "/bin/sh",
            &[
                "-c",
                "command -v \"$1\" >/dev/null 2>&1",
                "solstone-ci-host-tool",
                tool,
            ],
        )?;
        if !available {
            missing.push(tool);
        }
    }
    if missing.is_empty() {
        Ok(true)
    } else {
        Err(format!(
            "missing required host tools: {}",
            missing.join(", ")
        ))
    }
}

fn command_status(repo: &Path, program: &str, args: &[&str]) -> Result<bool, String> {
    Command::new(program)
        .args(args)
        .current_dir(repo)
        .env("CARGO_NET_OFFLINE", "true")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|status| status.success())
        .map_err(|error| format!("start {program}: {error}"))
}

fn command_stdout(repo: &Path, program: &str, args: &[&str]) -> Result<String, String> {
    let output = Command::new(program)
        .args(args)
        .current_dir(repo)
        .output()
        .map_err(|error| format!("start {program}: {error}"))?;
    if !output.status.success() {
        return Err(format!("{program} {} failed", args.join(" ")));
    }
    String::from_utf8(output.stdout)
        .map(|value| value.trim().to_owned())
        .map_err(|error| format!("decode {program} output: {error}"))
}

/// The Cargo target selection for the routine unit gate, to follow `--lib`:
/// one `--bin` for each workspace binary the manifests leave testable, and an
/// `--exclude` for each package whose targets are all marked `test = false`.
/// `--lib --bins` would build and run a harness for every binary, tests or
/// not, because naming a target kind overrides `test = false`.
fn unit_targets(repo: &Path, mut args: impl Iterator<Item = String>) -> Result<String, String> {
    let mut excluded = BTreeSet::new();
    while let Some(flag) = args.next() {
        if flag != "--exclude" {
            return Err(format!("unknown unit-targets option {flag}"));
        }
        excluded.insert(args.next().ok_or("--exclude needs a package")?);
    }
    let output = Command::new(env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
        .args(["metadata", "--no-deps", "--locked", "--offline"])
        .args(["--format-version", "1", "--manifest-path"])
        .arg(repo.join("core/Cargo.toml"))
        .stderr(Stdio::inherit())
        .output()
        .map_err(|error| format!("cargo metadata did not start: {error}"))?;
    if !output.status.success() {
        return Err(format!("cargo metadata failed: {}", output.status));
    }
    let metadata: serde_json::Value =
        serde_json::from_slice(&output.stdout).map_err(|error| error.to_string())?;
    let mut untested = BTreeSet::new();
    let mut bins = BTreeSet::new();
    for package in metadata["packages"].as_array().ok_or("no packages")? {
        let name = package["name"].as_str().ok_or("package without a name")?;
        if excluded.contains(name) {
            continue;
        }
        let mut tested = false;
        for target in package["targets"].as_array().ok_or("no targets")? {
            let is = |kind: &str| {
                target["kind"]
                    .as_array()
                    .is_some_and(|kinds| kinds.iter().any(|value| value == kind))
            };
            let unit = is("bin") || is("lib") || is("rlib") || is("cdylib") || is("staticlib");
            if !unit || target["test"] != true {
                continue;
            }
            tested = true;
            if is("bin") {
                bins.insert(
                    target["name"]
                        .as_str()
                        .ok_or("bin without a name")?
                        .to_owned(),
                );
            }
        }
        if !tested {
            untested.insert(name.to_owned());
        }
    }
    let selection: Vec<String> = untested
        .iter()
        .map(|package| format!("--exclude {package}"))
        .chain(bins.iter().map(|bin| format!("--bin {bin}")))
        .collect();
    Ok(selection.join(" "))
}

fn repo_root() -> Result<PathBuf, String> {
    let mut current = env::current_dir().map_err(|error| format!("current directory: {error}"))?;
    loop {
        if current.join("Makefile").is_file() && current.join("core/Cargo.toml").is_file() {
            return Ok(current);
        }
        if !current.pop() {
            return Err("run from a solstone-journal checkout".to_owned());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backup_bridge_archive_blocks_until_the_caller_links_it() {
        assert!(backup_bridge_archive_supplied(None, None).is_err());
        assert!(backup_bridge_archive_supplied(Some("-C debuginfo=1"), None).is_err());
        assert!(
            backup_bridge_archive_supplied(
                Some("-L /tmp/bridge -l static=restic_bridge -l resolv"),
                None
            )
            .is_ok()
        );
        assert!(
            backup_bridge_archive_supplied(None, Some("-Clink-arg=/tmp/librestic_bridge.a"))
                .is_ok()
        );
    }

    fn registry() -> Registry {
        Registry {
            version: 1,
            sets: vec![
                "component".to_owned(),
                "differential".to_owned(),
                "race".to_owned(),
                "live".to_owned(),
                "policy".to_owned(),
            ],
            areas: vec!["stats".to_owned(), "support".to_owned()],
            platforms: vec!["linux".to_owned()],
            prerequisites: vec![],
            serial_groups: vec![],
            runtimes: vec!["none".to_owned()],
            timeouts: BTreeMap::from([("quick".to_owned(), 30)]),
            suites: vec![
                Suite {
                    id: "stats::api".to_owned(),
                    package: "stats".to_owned(),
                    target: "api".to_owned(),
                    set: "component".to_owned(),
                    areas: vec!["stats".to_owned()],
                    platforms: vec!["linux".to_owned()],
                    prerequisites: vec![],
                    timeout: "quick".to_owned(),
                    serial_group: None,
                    default_full: true,
                    required_features: vec![],
                    runtime: "none".to_owned(),
                    test_threads: None,
                    windows: None,
                },
                Suite {
                    id: "support::api".to_owned(),
                    package: "support".to_owned(),
                    target: "api".to_owned(),
                    set: "component".to_owned(),
                    areas: vec!["support".to_owned()],
                    platforms: vec!["linux".to_owned()],
                    prerequisites: vec![],
                    timeout: "quick".to_owned(),
                    serial_group: None,
                    default_full: false,
                    required_features: vec![],
                    runtime: "none".to_owned(),
                    test_threads: None,
                    windows: None,
                },
            ],
            package_suites: vec![
                PackageSuite {
                    id: "package::stats".to_owned(),
                    package: "stats".to_owned(),
                    set: "component".to_owned(),
                    areas: vec!["stats".to_owned()],
                    platforms: vec!["linux".to_owned()],
                    prerequisites: vec![],
                    timeout: "quick".to_owned(),
                    serial_group: None,
                    default_full: false,
                    runtime: "none".to_owned(),
                    features: Vec::new(),
                    test_threads: None,
                },
                PackageSuite {
                    id: "package::support".to_owned(),
                    package: "support".to_owned(),
                    set: "component".to_owned(),
                    areas: vec!["support".to_owned()],
                    platforms: vec!["linux".to_owned()],
                    prerequisites: vec![],
                    timeout: "quick".to_owned(),
                    serial_group: None,
                    default_full: false,
                    runtime: "none".to_owned(),
                    features: Vec::new(),
                    test_threads: None,
                },
            ],
            legs: vec![Leg {
                id: "fmt".to_owned(),
                make_target: "check-rust-fmt".to_owned(),
                set: "policy".to_owned(),
                areas: vec!["stats".to_owned(), "support".to_owned()],
                packages: vec!["workspace".to_owned()],
                platforms: vec!["linux".to_owned()],
                prerequisites: vec![],
                timeout: "quick".to_owned(),
                serial_group: None,
                default_full: true,
            }],
        }
    }

    #[test]
    fn default_ci_evidence_lives_outside_the_cargo_target() {
        let repo = Path::new("/checkout");
        assert_eq!(
            default_log_root(repo, "abc123", 42),
            PathBuf::from("/checkout/target/ci-logs/abc123-42")
        );
        assert_eq!(
            default_receipt_path(repo, "abc123", 42),
            PathBuf::from("/checkout/target/ci-receipts/abc123-42.json")
        );
    }

    #[test]
    fn explicit_receipt_override_remains_authoritative() {
        let (_, receipt) = parse_selectors_with_environment(
            ["--receipt".to_owned(), "custom/receipt.json".to_owned()].into_iter(),
            |_| Ok(None),
        )
        .expect("explicit receipt parses");
        assert_eq!(receipt, Some(PathBuf::from("custom/receipt.json")));
    }

    #[test]
    fn receipt_conflict_between_argument_and_environment_is_rejected() {
        let error = parse_selectors_with_environment(
            ["--receipt".to_owned(), "custom/receipt.json".to_owned()].into_iter(),
            |variable| {
                Ok((variable == "SOLSTONE_CI_RECEIPT")
                    .then_some("environment/receipt.json".to_owned()))
            },
        )
        .expect_err("duplicate receipt source must fail");
        assert_eq!(
            error,
            "receipt path was supplied by both argument and environment"
        );
    }

    #[test]
    fn selectors_union_within_and_intersect_across_dimensions() {
        let selectors = Selectors {
            areas: BTreeSet::from(["stats".to_owned(), "support".to_owned()]),
            packages: BTreeSet::from(["stats".to_owned()]),
            ..Selectors::default()
        };
        let selected = select(&registry(), &selectors).expect("selection");
        assert_eq!(
            selected
                .iter()
                .map(|item| item.id.as_str())
                .collect::<Vec<_>>(),
            ["package::stats", "stats::api"]
        );
    }

    #[test]
    fn selectors_reject_unknown_and_zero_match_instead_of_passing_green() {
        let unknown = Selectors {
            areas: BTreeSet::from(["mystery".to_owned()]),
            ..Selectors::default()
        };
        assert!(
            select(&registry(), &unknown)
                .unwrap_err()
                .contains("unknown area")
        );
        let zero = Selectors {
            areas: BTreeSet::from(["stats".to_owned()]),
            packages: BTreeSet::from(["support".to_owned()]),
            ..Selectors::default()
        };
        assert_eq!(
            select(&registry(), &zero).unwrap_err(),
            "selectors matched zero CI entries"
        );
    }

    #[test]
    fn default_plan_excludes_non_default_entries() {
        let selected = select(&registry(), &Selectors::default()).expect("default selection");
        assert_eq!(
            selected
                .iter()
                .map(|item| item.id.as_str())
                .collect::<Vec<_>>(),
            ["fmt", "stats::api"]
        );
    }

    #[test]
    fn suite_and_package_commands_delegate_to_runtime_aware_make_wrappers() {
        let registry = registry();
        let suite = PlanItem::from(&registry.suites[0]);
        assert_eq!(
            &item_command(&suite)[1..],
            [
                "--no-print-directory",
                "check-rust-registry-suite",
                "CI_PACKAGE=stats",
                "CI_TARGET=api",
                "CI_FEATURES=",
                "CI_RUNTIME=none",
            ]
        );
        let package = PlanItem::from(&registry.package_suites[0]);
        assert_eq!(
            &item_command(&package)[1..],
            [
                "--no-print-directory",
                "check-rust-registry-package",
                "CI_PACKAGE=stats",
                "CI_FEATURES=",
                "CI_RUNTIME=none",
            ]
        );
    }

    #[test]
    fn a_suite_runs_more_test_threads_only_when_it_declares_them() {
        let mut registry = registry();
        let plain = PlanItem::from(&registry.suites[0]);
        assert!(
            !item_command(&plain)
                .iter()
                .any(|arg| arg.starts_with("CI_TEST_THREADS="))
        );
        registry.suites[0].test_threads = Some(4);
        let threaded = PlanItem::from(&registry.suites[0]);
        assert_eq!(
            item_command(&threaded).last().map(String::as_str),
            Some("CI_TEST_THREADS=4")
        );
        let plain_pkg = PlanItem::from(&registry.package_suites[0]);
        assert!(
            !item_command(&plain_pkg)
                .iter()
                .any(|arg| arg.starts_with("CI_TEST_THREADS="))
        );
        registry.package_suites[0].test_threads = Some(4);
        let threaded_pkg = PlanItem::from(&registry.package_suites[0]);
        assert_eq!(
            item_command(&threaded_pkg).last().map(String::as_str),
            Some("CI_TEST_THREADS=4")
        );
    }

    #[test]
    fn selectors_accept_comma_or_whitespace_separators() {
        let mut values = BTreeSet::new();
        extend_csv(&mut values, "component,native policy", "--sets").expect("selector values");
        assert_eq!(
            values,
            ["component", "native", "policy"]
                .into_iter()
                .map(str::to_owned)
                .collect()
        );
    }

    #[test]
    fn race_summary_preserves_inconclusive_distinct_from_failure() {
        assert!(race_log_inconclusive(
            "check-rust-race: run 1 INCONCLUSIVE: load\ncheck-rust-race: INCONCLUSIVE (1 of 5 run(s); 0 hard failures)\n"
        ));
        assert!(!race_log_inconclusive(
            "check-rust-race: run 1 INCONCLUSIVE: load\ncheck-rust-race: FAILED (1 hard-failed run(s); 1 inconclusive)\n"
        ));
    }

    #[test]
    fn windows_plan_empty_selection_returns_error() {
        let reg = registry();
        let err = plan_windows(&reg, &BTreeMap::new(), &BTreeMap::new()).unwrap_err();
        assert_eq!(err, "windows selection matched zero suites");
    }

    #[test]
    fn windows_plan_includes_synthetic_windows_suite_and_excludes_linux() {
        let mut reg = registry();
        reg.suites.push(Suite {
            id: "synthetic::test_target".to_owned(),
            package: "synthetic".to_owned(),
            target: "test_target".to_owned(),
            set: "component".to_owned(),
            areas: vec!["stats".to_owned()],
            platforms: vec!["windows".to_owned()],
            prerequisites: vec![],
            timeout: "quick".to_owned(),
            serial_group: None,
            default_full: true,
            required_features: vec!["test-hooks".to_owned()],
            runtime: "none".to_owned(),
            test_threads: None,
            windows: None,
        });
        let plan = plan_windows(&reg, &BTreeMap::new(), &BTreeMap::new()).unwrap();
        assert_eq!(plan.items.len(), 1);
        assert_eq!(plan.items[0].id, "synthetic::test_target");
        assert_eq!(plan.items[0].package, "synthetic");
        assert_eq!(plan.items[0].target, "test_target");
        assert_eq!(plan.items[0].required_features, vec!["test-hooks"]);
    }
}

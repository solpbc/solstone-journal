// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The deliberately narrow destructive branch of `journal setup`.

use std::fs;
use std::path::{Path, PathBuf};

use solstone_core_installation_identity::{
    ArtifactBindingEvidence, CleanUninstallPlan, CleanupSkip, CleanupTargetDecision,
    CleanupTargetKind, GuardFields, InstallationJournalRecord, LifecycleState, OwnerBase,
    PlatformTag, ProtectedJournals, RootToken, identity_writes_overlap, may_remove_cleanup_target,
    read_installation_journal_census, same_protected_place,
};

use crate::args::SetupArgs;
use crate::steps::{CommandRequest, CommandRunner, service_artifact_path, solstone_executable};
use crate::wrapper::{AliasState, WrapperEnvironment, uninstall_wrappers, wrapper_paths};

pub const CLEAN_UNINSTALL_STEP_NAMES: [&str; 8] = [
    "service",
    "wrapper",
    "config",
    "manifest",
    "rclone",
    "package-receipt",
    "setup-backups",
    "user-skill",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CleanUninstallState {
    Removed,
    AlreadyAbsent,
    Preserved,
    Skipped,
    Failed,
}

impl CleanUninstallState {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Removed => "removed",
            Self::AlreadyAbsent => "already-absent",
            Self::Preserved => "preserved",
            Self::Skipped => "skipped",
            Self::Failed => "failed",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CleanUninstallMark {
    None,
    ProtectedJournal,
    NoOwnedPath,
    AnotherInstallation,
    RegistryUnreadable,
    Foreign,
    NotRun,
}

impl CleanUninstallMark {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::ProtectedJournal => "ProtectedJournal",
            Self::NoOwnedPath => "NoOwnedPath",
            Self::AnotherInstallation => "AnotherInstallation",
            Self::RegistryUnreadable => "RegistryUnreadable",
            Self::Foreign => "Foreign",
            Self::NotRun => "NotRun",
        }
    }
}

/// What the parent does with its installation-identity hold around the service child.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdentityHold {
    /// Just before the service child starts.
    Release,
    /// Once the service child has succeeded, before anything else is removed.
    Reacquire,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CleanUninstallStepResult {
    pub name: &'static str,
    pub state: CleanUninstallState,
    pub path: Option<PathBuf>,
    pub reason: Option<String>,
    pub mark: CleanUninstallMark,
}

pub struct CleanUninstallContext<'a> {
    pub journal_path: PathBuf,
    pub home_dir: PathBuf,
    pub config_path: PathBuf,
    pub manifest_path: PathBuf,
    pub plan: CleanUninstallPlan,
    pub protected_journals: ProtectedJournals,
    pub registry_known: bool,
    pub platform: PlatformTag,
    pub bundled_user_skill: PathBuf,
    pub artifact_evidence: ArtifactBindingEvidence,
    pub curdir: PathBuf,
    pub executable_dir: PathBuf,
    pub yes: bool,
    pub stdin_is_tty: bool,
    pub confirm: &'a mut dyn FnMut() -> bool,
    pub runner: &'a mut dyn CommandRunner,
    /// Windows service commands reload the binding under the identity locks, so a parent
    /// that kept holding them would wait on its own child until the child timed out.
    /// A failed reacquire stops the uninstall before the wrappers, config and manifest.
    pub identity_hold: &'a mut dyn FnMut(IdentityHold) -> Result<(), String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CleanUninstallOutcome {
    pub exit_code: i32,
    pub message: String,
    pub results: Vec<CleanUninstallStepResult>,
    pub journal_path: Option<PathBuf>,
    pub already_complete: bool,
}

impl CleanUninstallOutcome {
    #[must_use]
    pub fn already_complete(journal_path: Option<PathBuf>, platform: PlatformTag) -> Self {
        Self {
            exit_code: 0,
            message: solstone_core_cli_copy::text(
                "journal.cli.setup.clean.outcome.already.complete",
            ),
            results: macos_preserved_results(platform),
            journal_path,
            already_complete: true,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CleanUninstallPreflightState {
    Proceed,
    NoBinding,
    AlreadyComplete,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CleanUninstallPreflight {
    pub state: CleanUninstallPreflightState,
    pub protected_journals: ProtectedJournals,
    pub registry_known: bool,
    pub journal_path: Option<PathBuf>,
    pub root_record: Option<InstallationJournalRecord>,
}

/// Read the config and identity registry without creating owner storage.
pub fn clean_uninstall_preflight(
    owner: &OwnerBase,
    root: &RootToken,
    config_file: &Path,
) -> Result<CleanUninstallPreflight, String> {
    let locale = solstone_core_cli_copy::cli_locale();
    let config_journal = crate::user_config::read_cleanup_journal(config_file)
        .map_err(|error| error.render(locale))?;
    let mut protected_journals = ProtectedJournals::new(owner.platform());
    if let Some(path) = &config_journal {
        protected_journals.insert(path.clone());
    }
    if identity_writes_overlap(&owner.path(), &protected_journals, owner.platform()) {
        return Err(solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.setup.clean.preflight.overlap",
            &[],
        ));
    }
    let census = read_installation_journal_census(owner, root, true).map_err(|error| {
        solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.setup.clean.preflight.census.error",
            [("error", &error.render(locale))],
        )
    })?;
    let registry_known = census.registry_known;
    let records = census.records;
    let root_record = census.root_record;
    for record in &records {
        protected_journals.insert(record.journal_token.to_path_buf());
    }
    if let Some(record) = &root_record {
        let record_journal = record.journal_token.to_path_buf();
        if let Some(config_journal) = &config_journal
            && !same_protected_place(
                &record_journal,
                config_journal,
                owner.platform() == PlatformTag::Windows,
            )
        {
            return Err(solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.setup.clean.preflight.config.mismatch",
                &[],
            ));
        }
        protected_journals.insert(record_journal);
    }
    if identity_writes_overlap(&owner.path(), &protected_journals, owner.platform()) {
        return Err(solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.setup.clean.preflight.overlap",
            &[],
        ));
    }
    if root_record
        .as_ref()
        .is_some_and(|record| record.lifecycle == LifecycleState::Prepared)
    {
        return Err(solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.setup.clean.preflight.prepared",
            &[],
        ));
    }
    let state = match root_record.as_ref().map(|record| record.lifecycle) {
        Some(LifecycleState::Tombstoned) => CleanUninstallPreflightState::AlreadyComplete,
        Some(LifecycleState::Adopted) => CleanUninstallPreflightState::Proceed,
        Some(LifecycleState::Prepared) => unreachable!("prepared record returned above"),
        None if registry_known => CleanUninstallPreflightState::NoBinding,
        None => {
            return Err(solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.setup.clean.preflight.census.unreadable",
                &[],
            ));
        }
    };
    let journal_path = root_record
        .as_ref()
        .map(|record| record.journal_token.to_path_buf())
        .or(config_journal);
    Ok(CleanUninstallPreflight {
        state,
        protected_journals,
        registry_known,
        journal_path,
        root_record,
    })
}

#[must_use]
pub fn clean_uninstall_refusal(args: &SetupArgs) -> Option<String> {
    if args.jsonl {
        return Some(solstone_core_cli_copy::text(
            "journal.cli.setup.clean.refusal.jsonl",
        ));
    }
    let mut incompatible = Vec::new();
    if args.journal.is_some() {
        incompatible.push("--journal");
    }
    if args.port_supplied() {
        incompatible.push("--port");
    }
    if args.variant_supplied() {
        incompatible.push("--variant");
    }
    if args.step_timeout_seconds_supplied() {
        incompatible.push("--step-timeout-seconds");
    }
    if args.initial_start_at_sign_in.is_some() {
        incompatible.push("--initial-start-at-sign-in");
    }
    if args.dry_run {
        incompatible.push("--dry-run");
    }
    if args.explain {
        incompatible.push("--explain");
    }
    if args.skip_models {
        incompatible.push("--skip-models");
    }
    if args.skip_brain {
        incompatible.push("--skip-brain");
    }
    if args.skip_skills {
        incompatible.push("--skip-skills");
    }
    if args.skip_service {
        incompatible.push("--skip-service");
    }
    if args.skip_wrapper {
        incompatible.push("--skip-wrapper");
    }
    if args.skip_path {
        incompatible.push("--skip-path");
    }
    if args.accept_existing_journal {
        incompatible.push("--accept-existing-journal");
    }
    if args.force {
        incompatible.push("--force");
    }
    (!incompatible.is_empty()).then(|| {
        let flags = incompatible.join(", ");
        solstone_core_cli_copy::display(
            "journal.cli.setup.clean.refusal.incompatible",
            [("flags", &flags)],
        )
    })
}

fn present(path: &Path) -> bool {
    path.exists() || path.is_symlink()
}

fn recognized_legacy_journal(context: &CleanUninstallContext<'_>) -> bool {
    crate::legacy_journal_belongs_to_this_installation(
        &context.home_dir,
        &context.executable_dir,
        Some(&context.plan.binding),
    )
}
/// Owner-facing inventory shown before destructive confirmation.
#[must_use]
pub fn clean_uninstall_confirmation_lines(context: &CleanUninstallContext<'_>) -> Vec<String> {
    let locale = solstone_core_cli_copy::cli_locale();
    let service = service_artifact_path(&context.home_dir);
    let wrappers = wrapper_paths(&context.home_dir);
    let present_label = solstone_core_cli_copy::render_for(
        locale,
        "journal.cli.setup.clean.confirm.marker.present",
        &[],
    );
    let absent_label = solstone_core_cli_copy::render_for(
        locale,
        "journal.cli.setup.clean.confirm.marker.absent",
        &[],
    );
    let retain_label = solstone_core_cli_copy::render_for(
        locale,
        "journal.cli.setup.clean.confirm.marker.retain",
        &[],
    );
    let marker = |path: &Path| {
        format!(
            "{:<7}",
            if present(path) {
                present_label.as_str()
            } else {
                absent_label.as_str()
            }
        )
    };
    let retain_marker = format!("{:<7}", retain_label.as_str());
    let mut lines = vec![
        solstone_core_cli_copy::render_for(locale, "journal.cli.setup.clean.confirm.header", &[]),
        String::new(),
    ];
    if let Err(error) = &service {
        lines.push(solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.setup.clean.confirm.service.unavailable",
            [("indent", &"  "), ("error", &error.render(locale))],
        ));
    }
    if let Ok(Some(path)) = service {
        lines.push(solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.setup.clean.confirm.service",
            [
                ("indent", &"  "),
                ("marker", &marker(&path)),
                ("path", &path.display()),
            ],
        ));
    }
    let mut wrapper_paths = vec![wrappers.solstone];
    if recognized_legacy_journal(context) {
        wrapper_paths.push(wrappers.legacy_journal);
    }
    for path in &wrapper_paths {
        lines.push(solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.setup.clean.confirm.wrapper",
            [
                ("indent", &"  "),
                ("marker", &marker(path)),
                ("path", &path.display()),
            ],
        ));
    }
    let config_marker = if context.plan.remove_owner_config {
        marker(&context.config_path)
    } else {
        retain_marker.clone()
    };
    lines.extend([
        solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.setup.clean.confirm.config",
            [
                ("indent", &"  "),
                ("marker", &config_marker),
                ("path", &context.config_path.display()),
            ],
        ),
        solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.setup.clean.confirm.manifest",
            [
                ("indent", &"  "),
                ("marker", &retain_marker),
                ("path", &context.manifest_path.display()),
            ],
        ),
        String::new(),
        solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.setup.clean.confirm.keep.header",
            &[],
        ),
        solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.setup.clean.confirm.keep.journal",
            [("indent", &"  "), ("path", &context.journal_path.display())],
        ),
        solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.setup.clean.confirm.keep.macos.app",
            [("indent", &"  ")],
        ),
        solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.setup.clean.confirm.keep.macos.support",
            [("indent", &"  ")],
        ),
        solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.setup.clean.confirm.keep.macos.permissions",
            [("indent", &"  ")],
        ),
        solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.setup.clean.confirm.keep.python",
            [("indent", &"  ")],
        ),
        String::new(),
    ]);
    lines
}

#[must_use]
pub fn clean_uninstall_has_managed_paths(context: &CleanUninstallContext<'_>) -> bool {
    let wrappers = wrapper_paths(&context.home_dir);
    let service = match service_artifact_path(&context.home_dir) {
        Ok(service) => service,
        Err(_) => return true, // Run must report this failure rather than claim nothing needs removal.
    };
    let policy = |path: &Path, kind, last| {
        may_remove_cleanup_target(
            path,
            kind,
            last,
            context.registry_known,
            &context.protected_journals,
            context.platform,
        ) == CleanupTargetDecision::Remove
    };
    let windows_managed = if context.platform == PlatformTag::Windows {
        let Some(task_xml) = service.as_deref() else {
            return true;
        };
        let Some(service_directory) = task_xml.parent() else {
            return true;
        };
        let Some(owner_directory) = service_directory.parent() else {
            return true;
        };
        let namespace = context.plan.binding.namespace.to_string();
        let after_update = task_xml.with_file_name(format!("{namespace}.after-update.json"));
        let resume_script = owner_directory.join(format!(
            "journal-resume-{}.vbs",
            context.plan.binding.id.as_hex()
        ));
        let per_install = [&after_update, &resume_script]
            .iter()
            .any(|path| present(path) && policy(path, CleanupTargetKind::PerInstall, false));
        let shared = std::env::var_os("LOCALAPPDATA").is_some_and(|local_app_data| {
            has_removable_windows_app_state(
                &PathBuf::from(local_app_data).join("solstone-journal"),
                context,
            )
        });
        per_install || shared
    } else {
        false
    };
    service.as_ref().is_some_and(|path| {
        present(path)
            && artifact_evidence_matches_plan(context)
            && policy(path, CleanupTargetKind::PerInstall, false)
    }) || present(&wrappers.solstone)
        && policy(&wrappers.solstone, CleanupTargetKind::PerInstall, false)
        || (recognized_legacy_journal(context)
            && present(&wrappers.legacy_journal)
            && policy(
                &wrappers.legacy_journal,
                CleanupTargetKind::PerInstall,
                false,
            ))
        || (context.plan.remove_owner_config
            && present(&context.config_path)
            && policy(&context.config_path, CleanupTargetKind::Shared, true))
        || (context.plan.remove_owner_config
            && [
                solstone_core_skill_state::user_skills_state_path(&context.home_dir),
                solstone_core_skill_state::user_skills_lock_path(&context.home_dir),
            ]
            .iter()
            .any(|path| present(path) && policy(path, CleanupTargetKind::Shared, true)))
        || (context.platform == PlatformTag::Linux && {
            let path = context.home_dir.join(".cache/solstone/rclone");
            present(&path) && policy(&path, CleanupTargetKind::Shared, true)
        })
        || {
            let path = crate::package_install_receipt_path(&context.home_dir);
            present(&path) && policy(&path, CleanupTargetKind::Shared, true)
        }
        || {
            let path = WrapperEnvironment {
                home_dir: context.home_dir.clone(),
                curdir: context.curdir.clone(),
                executable_dir: context.executable_dir.clone(),
                backup_dir: None,
                legacy_replacement: false,
            }
            .backup_dir();
            present(&path) && policy(&path, CleanupTargetKind::Shared, true)
        }
        || user_skill_paths(&context.home_dir)
            .iter()
            .any(|path| present(path) && policy(path, CleanupTargetKind::PerInstall, false))
        || windows_managed
}

fn has_removable_windows_app_state(
    state_directory: &Path,
    context: &CleanUninstallContext<'_>,
) -> bool {
    [
        "journal-app.json",
        "journal-app.json.tmp",
        "journal-mark.ico",
        "journal-app-webview",
    ]
    .iter()
    .any(|name| {
        let path = state_directory.join(name);
        present(&path)
            && may_remove_cleanup_target(
                &path,
                CleanupTargetKind::Shared,
                context.plan.remove_owner_config,
                context.registry_known,
                &context.protected_journals,
                context.platform,
            ) == CleanupTargetDecision::Remove
    })
}
fn child_failure_reason(output: &crate::steps::CommandOutput) -> String {
    let details = if output.stderr.trim().is_empty() {
        output.stdout.as_str()
    } else {
        output.stderr.as_str()
    };
    let detail = details.lines().map(str::trim).find(|line| !line.is_empty());
    match (output.timed_out, detail) {
        (true, Some(detail)) => solstone_core_cli_copy::display(
            "journal.cli.setup.clean.child.timed.out.detail",
            [("code", &output.exit_code), ("detail", &detail)],
        ),
        (true, None) => solstone_core_cli_copy::display(
            "journal.cli.setup.clean.child.timed.out",
            [("code", &output.exit_code)],
        ),
        (false, Some(detail)) => solstone_core_cli_copy::display(
            "journal.cli.setup.clean.child.exited.detail",
            [("code", &output.exit_code), ("detail", &detail)],
        ),
        (false, None) => solstone_core_cli_copy::display(
            "journal.cli.setup.clean.child.exited",
            [("code", &output.exit_code)],
        ),
    }
}

fn result(
    name: &'static str,
    state: CleanUninstallState,
    path: Option<PathBuf>,
    reason: Option<String>,
) -> CleanUninstallStepResult {
    CleanUninstallStepResult {
        name,
        state,
        path,
        reason,
        mark: CleanUninstallMark::None,
    }
}

fn marked_result(
    name: &'static str,
    state: CleanUninstallState,
    path: Option<PathBuf>,
    reason: Option<String>,
    mark: CleanUninstallMark,
) -> CleanUninstallStepResult {
    CleanUninstallStepResult {
        name,
        state,
        path,
        reason,
        mark,
    }
}

fn mark_for_decision(decision: CleanupTargetDecision) -> Option<CleanUninstallMark> {
    match decision {
        CleanupTargetDecision::Remove => None,
        CleanupTargetDecision::Skip(CleanupSkip::ProtectedJournal) => {
            Some(CleanUninstallMark::ProtectedJournal)
        }
        CleanupTargetDecision::Skip(CleanupSkip::AnotherInstallation) => {
            Some(CleanUninstallMark::AnotherInstallation)
        }
        CleanupTargetDecision::Skip(CleanupSkip::RegistryUnreadable) => {
            Some(CleanUninstallMark::RegistryUnreadable)
        }
    }
}

fn preserve_for_decision(
    name: &'static str,
    path: PathBuf,
    decision: CleanupTargetDecision,
) -> CleanUninstallStepResult {
    let mark = mark_for_decision(decision).unwrap_or(CleanUninstallMark::None);
    marked_result(
        name,
        CleanUninstallState::Preserved,
        Some(path),
        Some(solstone_core_cli_copy::display(
            "journal.cli.setup.clean.reason.preserved.mark",
            [("mark", &format!("{mark:?}"))],
        )),
        mark,
    )
}

fn remove_path(name: &'static str, path: PathBuf) -> CleanUninstallStepResult {
    if !present(&path) {
        return result(name, CleanUninstallState::AlreadyAbsent, Some(path), None);
    }
    match fs::remove_file(&path) {
        Ok(()) => result(name, CleanUninstallState::Removed, Some(path), None),
        Err(error) => result(
            name,
            CleanUninstallState::Failed,
            Some(path),
            Some(error.to_string()),
        ),
    }
}

fn remove_service(
    context: &mut CleanUninstallContext<'_>,
    path: Option<PathBuf>,
) -> CleanUninstallStepResult {
    if !artifact_evidence_matches_plan(context) {
        return result(
            "service",
            CleanUninstallState::Skipped,
            path,
            Some(solstone_core_cli_copy::text(
                "journal.cli.setup.clean.reason.service.guard.mismatch",
            )),
        );
    }
    let existed = path.as_ref().is_some_and(|path| present(path));
    if let Err(reason) = (context.identity_hold)(IdentityHold::Release) {
        return result("service", CleanUninstallState::Failed, path, Some(reason));
    }
    let output = context.runner.run(&CommandRequest {
        program: solstone_executable(&context.executable_dir),
        args: vec!["journal".into(), "service".into(), "uninstall".into()],
        timeout_seconds: None,
        idle_timeout_seconds: None,
        env: Vec::new(),
    });
    match output {
        Err(error) => return result("service", CleanUninstallState::Failed, path, Some(error)),
        Ok(output) if output.exit_code != 0 => {
            return result(
                "service",
                CleanUninstallState::Failed,
                path,
                Some(child_failure_reason(&output)),
            );
        }
        Ok(_) => {}
    }
    stop_automatic_updates(context);
    if let Err(reason) = (context.identity_hold)(IdentityHold::Reacquire) {
        return result("service", CleanUninstallState::Failed, path, Some(reason));
    }
    if !existed {
        return result("service", CleanUninstallState::AlreadyAbsent, path, None);
    }
    let path_ref = path.as_ref().expect("existing service path");
    let decision = may_remove_cleanup_target(
        path_ref,
        CleanupTargetKind::PerInstall,
        false,
        context.registry_known,
        &context.protected_journals,
        context.platform,
    );
    if decision != CleanupTargetDecision::Remove {
        return preserve_for_decision("service", path.expect("existing service path"), decision);
    }
    match path.as_ref().map(fs::remove_file) {
        Some(Ok(())) => result("service", CleanUninstallState::Removed, path, None),
        Some(Err(error)) if error.kind() == std::io::ErrorKind::NotFound => {
            result("service", CleanUninstallState::Removed, path, None)
        }
        Some(Err(error)) => result(
            "service",
            CleanUninstallState::Failed,
            path,
            Some(error.to_string()),
        ),
        None => unreachable!(),
    }
}

/// A journal whose setup is removed no longer updates itself: its daily update
/// would otherwise set it up again. The journal's own switch removes the timer;
/// if that can't run, the unit files go, so the timer finds nothing to start.
fn stop_automatic_updates(context: &mut CleanUninstallContext<'_>) {
    if context.platform != PlatformTag::Linux {
        return;
    }
    let units = context.home_dir.join(".config/systemd/user");
    let timer = units.join("solstone-update.timer");
    if !present(&timer) {
        return;
    }
    let switched_off = context
        .runner
        .run(&CommandRequest {
            program: solstone_executable(&context.executable_dir),
            args: vec!["update".into(), "--automatic".into(), "off".into()],
            timeout_seconds: Some(60),
            idle_timeout_seconds: None,
            env: Vec::new(),
        })
        .is_ok_and(|output| output.exit_code == 0);
    if !switched_off {
        let _ = fs::remove_file(&timer);
        let _ = fs::remove_file(units.join("solstone-update.service"));
    }
}

fn remove_wrappers(
    context: &CleanUninstallContext<'_>,
    paths: &(PathBuf, PathBuf),
) -> CleanUninstallStepResult {
    if !artifact_evidence_matches_plan(context) {
        return result(
            "wrapper",
            CleanUninstallState::Skipped,
            Some(paths.0.clone()),
            Some(solstone_core_cli_copy::text(
                "journal.cli.setup.clean.reason.wrapper.guard.mismatch",
            )),
        );
    }
    if matches!(
        &context.artifact_evidence,
        ArtifactBindingEvidence::Guarded(_)
    ) {
        let journal_recognized = recognized_legacy_journal(context);
        let existed = present(&paths.0) || (journal_recognized && present(&paths.1));
        let mut protected = None;
        for path in [&paths.0, &paths.1] {
            if path == &paths.1 && !journal_recognized {
                continue;
            }
            let decision = may_remove_cleanup_target(
                path,
                CleanupTargetKind::PerInstall,
                false,
                context.registry_known,
                &context.protected_journals,
                context.platform,
            );
            if decision != CleanupTargetDecision::Remove {
                protected.get_or_insert_with(|| (path.clone(), decision));
                continue;
            }
            if present(path)
                && let Err(error) = fs::remove_file(path)
            {
                return result(
                    "wrapper",
                    CleanUninstallState::Failed,
                    Some(path.clone()),
                    Some(error.to_string()),
                );
            }
        }
        if let Some((path, decision)) = protected {
            return preserve_for_decision("wrapper", path, decision);
        }
        return result(
            "wrapper",
            if existed {
                CleanUninstallState::Removed
            } else {
                CleanUninstallState::AlreadyAbsent
            },
            Some(paths.0.clone()),
            None,
        );
    }
    let environment = WrapperEnvironment {
        home_dir: context.home_dir.clone(),
        curdir: context.curdir.clone(),
        executable_dir: context.executable_dir.clone(),
        backup_dir: None,
        legacy_replacement: false,
    };
    let journal_recognized = recognized_legacy_journal(context);
    let existed = present(&paths.0) || (journal_recognized && present(&paths.1));
    let mut candidates = vec![&paths.0];
    if journal_recognized {
        candidates.push(&paths.1);
    }
    let protected = candidates
        .iter()
        .find(|path| {
            may_remove_cleanup_target(
                path,
                CleanupTargetKind::PerInstall,
                false,
                context.registry_known,
                &context.protected_journals,
                context.platform,
            ) != CleanupTargetDecision::Remove
        })
        .copied()
        .cloned();
    match uninstall_wrappers(&environment, &context.protected_journals) {
        Ok(()) => {
            if journal_recognized
                && present(&paths.1)
                && may_remove_cleanup_target(
                    &paths.1,
                    CleanupTargetKind::PerInstall,
                    false,
                    context.registry_known,
                    &context.protected_journals,
                    context.platform,
                ) == CleanupTargetDecision::Remove
                && let Err(error) = fs::remove_file(&paths.1)
            {
                return result(
                    "wrapper",
                    CleanUninstallState::Failed,
                    Some(paths.1.clone()),
                    Some(error.to_string()),
                );
            }
            match protected {
                Some(path) => preserve_for_decision(
                    "wrapper",
                    path.clone(),
                    may_remove_cleanup_target(
                        &path,
                        CleanupTargetKind::PerInstall,
                        false,
                        context.registry_known,
                        &context.protected_journals,
                        context.platform,
                    ),
                ),
                None => result(
                    "wrapper",
                    if existed {
                        CleanUninstallState::Removed
                    } else {
                        CleanUninstallState::AlreadyAbsent
                    },
                    Some(paths.0.clone()),
                    None,
                ),
            }
        }
        Err((AliasState::Worktree, _)) => result(
            "wrapper",
            CleanUninstallState::Skipped,
            Some(paths.0.clone()),
            Some(solstone_core_cli_copy::text(
                "journal.cli.setup.clean.reason.wrapper.worktree",
            )),
        ),
        Err((AliasState::CrossRepo, target)) => result(
            "wrapper",
            CleanUninstallState::Skipped,
            Some(paths.0.clone()),
            Some(solstone_core_cli_copy::display(
                "journal.cli.setup.clean.reason.wrapper.cross.repo",
                [(
                    "target",
                    &target.map_or_else(
                        || {
                            solstone_core_cli_copy::text(
                                "journal.cli.setup.clean.reason.wrapper.unknown",
                            )
                        },
                        |path| path.display().to_string(),
                    ),
                )],
            )),
        ),
        Err((AliasState::Dangling, target)) => result(
            "wrapper",
            CleanUninstallState::Skipped,
            Some(paths.0.clone()),
            Some(solstone_core_cli_copy::display(
                "journal.cli.setup.clean.reason.wrapper.dangling",
                [(
                    "target",
                    &target.map_or_else(
                        || {
                            solstone_core_cli_copy::text(
                                "journal.cli.setup.clean.reason.wrapper.unknown",
                            )
                        },
                        |path| path.display().to_string(),
                    ),
                )],
            )),
        ),
        Err((AliasState::Foreign, _)) => result(
            "wrapper",
            CleanUninstallState::Skipped,
            Some(paths.0.clone()),
            Some(solstone_core_cli_copy::text(
                "journal.cli.setup.clean.reason.wrapper.foreign",
            )),
        ),
        Err((state, _)) => result(
            "wrapper",
            CleanUninstallState::Failed,
            Some(paths.0.clone()),
            Some(solstone_core_cli_copy::display(
                "journal.cli.setup.clean.reason.wrapper.unexpected",
                [("state", &format!("{state:?}"))],
            )),
        ),
    }
}

fn artifact_evidence_matches_plan(context: &CleanUninstallContext<'_>) -> bool {
    match &context.artifact_evidence {
        ArtifactBindingEvidence::Fresh => true,
        ArtifactBindingEvidence::Guarded(fields) => {
            *fields == GuardFields::from_binding(&context.plan.binding)
        }
        ArtifactBindingEvidence::LegacyUnguarded
        | ArtifactBindingEvidence::Foreign
        | ArtifactBindingEvidence::Malformed
        | ArtifactBindingEvidence::Ambiguous => false,
    }
}

fn remove_file_target(
    name: &'static str,
    path: PathBuf,
    kind: CleanupTargetKind,
    last_installation: bool,
    context: &CleanUninstallContext<'_>,
) -> CleanUninstallStepResult {
    if !present(&path) {
        return result(name, CleanUninstallState::AlreadyAbsent, Some(path), None);
    }
    let decision = may_remove_cleanup_target(
        &path,
        kind,
        last_installation,
        context.registry_known,
        &context.protected_journals,
        context.platform,
    );
    if decision != CleanupTargetDecision::Remove {
        return preserve_for_decision(name, path, decision);
    }
    remove_path(name, path)
}

fn remove_shared_directory(
    name: &'static str,
    path: PathBuf,
    context: &CleanUninstallContext<'_>,
) -> CleanUninstallStepResult {
    if !present(&path) {
        return result(name, CleanUninstallState::AlreadyAbsent, Some(path), None);
    }
    let decision = may_remove_cleanup_target(
        &path,
        CleanupTargetKind::Shared,
        context.plan.remove_owner_config,
        context.registry_known,
        &context.protected_journals,
        context.platform,
    );
    if decision != CleanupTargetDecision::Remove {
        return preserve_for_decision(name, path, decision);
    }
    match fs::symlink_metadata(&path) {
        Ok(metadata) if metadata.file_type().is_symlink() => marked_result(
            name,
            CleanUninstallState::Preserved,
            Some(path),
            Some(solstone_core_cli_copy::text(
                "journal.cli.setup.clean.reason.preserved.symlink",
            )),
            CleanUninstallMark::Foreign,
        ),
        Ok(metadata) if metadata.is_dir() => match fs::remove_dir_all(&path) {
            Ok(()) => result(name, CleanUninstallState::Removed, Some(path), None),
            Err(error) => result(
                name,
                CleanUninstallState::Failed,
                Some(path),
                Some(error.to_string()),
            ),
        },
        Ok(_) => marked_result(
            name,
            CleanUninstallState::Preserved,
            Some(path),
            Some(solstone_core_cli_copy::text(
                "journal.cli.setup.clean.reason.preserved.non.dir",
            )),
            CleanUninstallMark::Foreign,
        ),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            result(name, CleanUninstallState::AlreadyAbsent, Some(path), None)
        }
        Err(error) => result(
            name,
            CleanUninstallState::Failed,
            Some(path),
            Some(error.to_string()),
        ),
    }
}

fn remove_manifest(context: &CleanUninstallContext<'_>) -> CleanUninstallStepResult {
    marked_result(
        "manifest",
        CleanUninstallState::Preserved,
        Some(context.manifest_path.clone()),
        Some(solstone_core_cli_copy::text(
            "journal.cli.setup.clean.reason.manifest.preserved",
        )),
        CleanUninstallMark::ProtectedJournal,
    )
}

fn user_skill_paths(home: &Path) -> [PathBuf; 4] {
    solstone_core_skill_state::user_skill_paths(home)
}

fn remove_user_skills_state_files(context: &CleanUninstallContext<'_>) -> Result<bool, String> {
    let mut removed_any = false;
    for path in [
        solstone_core_skill_state::user_skills_state_path(&context.home_dir),
        solstone_core_skill_state::user_skills_lock_path(&context.home_dir),
    ] {
        let metadata = match fs::symlink_metadata(&path) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => return Err(error.to_string()),
        };
        if metadata.file_type().is_dir() {
            continue;
        }
        let decision = may_remove_cleanup_target(
            &path,
            CleanupTargetKind::Shared,
            context.plan.remove_owner_config,
            context.registry_known,
            &context.protected_journals,
            context.platform,
        );
        if decision != CleanupTargetDecision::Remove {
            continue;
        }
        match fs::remove_file(&path) {
            Ok(()) => removed_any = true,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.to_string()),
        }
    }
    Ok(removed_any)
}

fn remove_user_skill(
    path: PathBuf,
    context: &CleanUninstallContext<'_>,
) -> CleanUninstallStepResult {
    let metadata = match fs::symlink_metadata(&path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return result(
                "user-skill",
                CleanUninstallState::AlreadyAbsent,
                Some(path),
                None,
            );
        }
        Err(error) => {
            return result(
                "user-skill",
                CleanUninstallState::Failed,
                Some(path),
                Some(error.to_string()),
            );
        }
    };
    if metadata.file_type().is_dir() {
        let decision = may_remove_cleanup_target(
            &path,
            CleanupTargetKind::Shared,
            context.plan.remove_owner_config,
            context.registry_known,
            &context.protected_journals,
            context.platform,
        );
        if decision != CleanupTargetDecision::Remove {
            return preserve_for_decision("user-skill", path, decision);
        }
        let matches = match solstone_core_skill_state::user_skill_copy_matches(
            &context.bundled_user_skill,
            &path,
        ) {
            Ok(matches) => matches,
            Err(error) => {
                return result(
                    "user-skill",
                    CleanUninstallState::Failed,
                    Some(path),
                    Some(error.to_string()),
                );
            }
        };
        if !matches {
            return marked_result(
                "user-skill",
                CleanUninstallState::Preserved,
                Some(path),
                Some(solstone_core_cli_copy::text(
                    "journal.cli.setup.clean.reason.skill.preserved",
                )),
                CleanUninstallMark::Foreign,
            );
        }
        return match fs::remove_dir_all(&path) {
            Ok(()) => result("user-skill", CleanUninstallState::Removed, Some(path), None),
            Err(error) => result(
                "user-skill",
                CleanUninstallState::Failed,
                Some(path),
                Some(error.to_string()),
            ),
        };
    }
    if !metadata.file_type().is_symlink() {
        return marked_result(
            "user-skill",
            CleanUninstallState::Preserved,
            Some(path),
            Some(solstone_core_cli_copy::text(
                "journal.cli.setup.clean.reason.skill.preserved",
            )),
            CleanUninstallMark::Foreign,
        );
    }
    let link_target = match fs::read_link(&path) {
        Ok(target) if target.is_absolute() => target,
        Ok(target) => path.parent().unwrap_or_else(|| Path::new(".")).join(target),
        Err(error) => {
            return result(
                "user-skill",
                CleanUninstallState::Failed,
                Some(path),
                Some(error.to_string()),
            );
        }
    };
    if !same_protected_place(
        &link_target,
        &context.bundled_user_skill,
        context.platform == PlatformTag::Windows,
    ) {
        return marked_result(
            "user-skill",
            CleanUninstallState::Preserved,
            Some(path),
            Some(solstone_core_cli_copy::text(
                "journal.cli.setup.clean.reason.skill.foreign",
            )),
            CleanUninstallMark::Foreign,
        );
    }
    let decision = may_remove_cleanup_target(
        &path,
        CleanupTargetKind::PerInstall,
        false,
        context.registry_known,
        &context.protected_journals,
        context.platform,
    );
    if decision != CleanupTargetDecision::Remove {
        return preserve_for_decision("user-skill", path, decision);
    }
    match fs::remove_file(&path) {
        Ok(()) => result("user-skill", CleanUninstallState::Removed, Some(path), None),
        Err(error) => result(
            "user-skill",
            CleanUninstallState::Failed,
            Some(path),
            Some(error.to_string()),
        ),
    }
}

fn skipped_result(name: &'static str, path: Option<PathBuf>) -> CleanUninstallStepResult {
    marked_result(
        name,
        CleanUninstallState::Skipped,
        path,
        Some(solstone_core_cli_copy::text(
            "journal.cli.setup.clean.reason.skipped.after.failure",
        )),
        CleanUninstallMark::NotRun,
    )
}

fn outcome(
    context: &CleanUninstallContext<'_>,
    exit_code: i32,
    message: String,
    results: Vec<CleanUninstallStepResult>,
    already_complete: bool,
) -> CleanUninstallOutcome {
    CleanUninstallOutcome {
        exit_code,
        message,
        results,
        journal_path: Some(context.journal_path.clone()),
        already_complete,
    }
}

#[must_use]
pub fn macos_preserved_results(platform: PlatformTag) -> Vec<CleanUninstallStepResult> {
    if platform != PlatformTag::Macos {
        return Vec::new();
    }
    [
        "journal-preferences",
        "journal-handoff",
        "journal-app-support",
    ]
    .into_iter()
    .map(|name| {
        marked_result(
            name,
            CleanUninstallState::Preserved,
            None,
            Some(solstone_core_cli_copy::text(
                "journal.cli.setup.clean.reason.no.owned.path.known",
            )),
            CleanUninstallMark::NoOwnedPath,
        )
    })
    .collect()
}

fn cleanup_step_inventory(
    context: &CleanUninstallContext<'_>,
    service_path: Option<PathBuf>,
) -> Vec<(&'static str, Option<PathBuf>)> {
    let wrappers = wrapper_paths(&context.home_dir);
    let backup_dir = WrapperEnvironment {
        home_dir: context.home_dir.clone(),
        curdir: context.curdir.clone(),
        executable_dir: context.executable_dir.clone(),
        backup_dir: None,
        legacy_replacement: false,
    }
    .backup_dir();
    let mut steps = vec![
        ("service", service_path),
        ("wrapper", Some(wrappers.solstone)),
        ("config", Some(context.config_path.clone())),
        ("manifest", Some(context.manifest_path.clone())),
        (
            "rclone",
            (context.platform == PlatformTag::Linux)
                .then(|| context.home_dir.join(".cache/solstone/rclone")),
        ),
        (
            "package-receipt",
            Some(crate::package_install_receipt_path(&context.home_dir)),
        ),
        ("setup-backups", Some(backup_dir)),
    ];
    steps.extend(
        user_skill_paths(&context.home_dir)
            .into_iter()
            .map(|path| ("user-skill", Some(path))),
    );
    steps
}

fn stop_after_failed_step(
    context: &CleanUninstallContext<'_>,
    mut results: Vec<CleanUninstallStepResult>,
    failed_step_index: usize,
    service_path: Option<PathBuf>,
) -> CleanUninstallOutcome {
    results.extend(
        cleanup_step_inventory(context, service_path)
            .into_iter()
            .skip(failed_step_index + 1)
            .map(|(name, path)| skipped_result(name, path)),
    );
    outcome(
        context,
        1,
        solstone_core_cli_copy::text("journal.cli.setup.clean.outcome.stopped.failed"),
        results,
        false,
    )
}

pub fn run_clean_uninstall(context: &mut CleanUninstallContext<'_>) -> CleanUninstallOutcome {
    let locale = solstone_core_cli_copy::cli_locale();
    let service = match service_artifact_path(&context.home_dir) {
        Ok(service) => service,
        Err(error) => {
            let error_text = error.render(locale);
            let results = vec![result(
                "service",
                CleanUninstallState::Failed,
                None,
                Some(error_text.clone()),
            )];
            let mut failed = stop_after_failed_step(context, results, 0, None);
            failed.message = solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.setup.clean.outcome.service.unavailable",
                [("error", &error_text)],
            );
            return failed;
        }
    };
    let wrappers = wrapper_paths(&context.home_dir);
    if !clean_uninstall_has_managed_paths(context) {
        let mut results = macos_preserved_results(context.platform);
        return outcome(
            context,
            0,
            solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.setup.clean.outcome.no.eligible",
                &[],
            ),
            std::mem::take(&mut results),
            false,
        );
    }
    if !context.yes && !context.stdin_is_tty {
        return outcome(
            context,
            2,
            solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.setup.clean.outcome.not.tty",
                &[],
            ),
            Vec::new(),
            false,
        );
    }
    if !context.yes && !(context.confirm)() {
        return outcome(
            context,
            1,
            solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.setup.clean.outcome.cancelled",
                &[],
            ),
            Vec::new(),
            false,
        );
    }
    let service_result = remove_service(context, service.clone());
    let service_failed = service_result.state == CleanUninstallState::Failed;
    let mut results = vec![service_result];
    if service_failed {
        return stop_after_failed_step(context, results, 0, service);
    }
    let wrapper_result = remove_wrappers(
        context,
        &(wrappers.solstone.clone(), wrappers.legacy_journal.clone()),
    );
    let wrapper_failed = wrapper_result.state == CleanUninstallState::Failed;
    results.push(wrapper_result);
    if wrapper_failed {
        return stop_after_failed_step(context, results, 1, service);
    }
    let mut config_result = remove_file_target(
        "config",
        context.config_path.clone(),
        CleanupTargetKind::Shared,
        context.plan.remove_owner_config,
        context,
    );
    if config_result.state != CleanUninstallState::Failed {
        match remove_user_skills_state_files(context) {
            Ok(true) if config_result.state == CleanUninstallState::AlreadyAbsent => {
                config_result = result(
                    "config",
                    CleanUninstallState::Removed,
                    Some(solstone_core_skill_state::user_skills_state_path(
                        &context.home_dir,
                    )),
                    None,
                );
            }
            Ok(_) => {}
            Err(error) => {
                config_result = result(
                    "config",
                    CleanUninstallState::Failed,
                    Some(solstone_core_skill_state::user_skills_state_path(
                        &context.home_dir,
                    )),
                    Some(error),
                );
            }
        }
    }
    let config_failed = config_result.state == CleanUninstallState::Failed;
    results.push(config_result);
    if config_failed {
        return stop_after_failed_step(context, results, 2, service);
    }
    let manifest_result = remove_manifest(context);
    let manifest_failed = manifest_result.state == CleanUninstallState::Failed;
    results.push(manifest_result);
    if manifest_failed {
        return stop_after_failed_step(context, results, 3, service);
    }
    if context.platform == PlatformTag::Linux {
        let rclone_result = remove_shared_directory(
            "rclone",
            context.home_dir.join(".cache/solstone/rclone"),
            context,
        );
        let rclone_failed = rclone_result.state == CleanUninstallState::Failed;
        results.push(rclone_result);
        if rclone_failed {
            return stop_after_failed_step(context, results, 4, service);
        }
    } else {
        results.push(marked_result(
            "rclone",
            CleanUninstallState::Preserved,
            None,
            Some(solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.setup.clean.reason.no.owned.path.platform",
                &[],
            )),
            CleanUninstallMark::NoOwnedPath,
        ));
    }
    let package_result = remove_file_target(
        "package-receipt",
        crate::package_install_receipt_path(&context.home_dir),
        CleanupTargetKind::Shared,
        context.plan.remove_owner_config,
        context,
    );
    let package_failed = package_result.state == CleanUninstallState::Failed;
    results.push(package_result);
    if package_failed {
        return stop_after_failed_step(context, results, 5, service);
    }
    let backup_dir = WrapperEnvironment {
        home_dir: context.home_dir.clone(),
        curdir: context.curdir.clone(),
        executable_dir: context.executable_dir.clone(),
        backup_dir: None,
        legacy_replacement: false,
    }
    .backup_dir();
    let backups_result = remove_shared_directory("setup-backups", backup_dir, context);
    let backups_failed = backups_result.state == CleanUninstallState::Failed;
    results.push(backups_result);
    if backups_failed {
        return stop_after_failed_step(context, results, 6, service);
    }
    for (index, path) in user_skill_paths(&context.home_dir).into_iter().enumerate() {
        let skill_result = remove_user_skill(path, context);
        let skill_failed = skill_result.state == CleanUninstallState::Failed;
        results.push(skill_result);
        if skill_failed {
            return stop_after_failed_step(context, results, 7 + index, service);
        }
    }
    let failed = results
        .iter()
        .any(|result| result.state == CleanUninstallState::Failed);
    if !failed {
        results.extend(macos_preserved_results(context.platform));
    }
    let counts = |state| {
        results
            .iter()
            .filter(|result| result.state == state)
            .count()
    };
    let removed = counts(CleanUninstallState::Removed);
    let already_absent = counts(CleanUninstallState::AlreadyAbsent);
    let preserved = counts(CleanUninstallState::Preserved);
    let skipped = counts(CleanUninstallState::Skipped);
    let failed_count = counts(CleanUninstallState::Failed);
    let message = solstone_core_cli_copy::display_for(
        locale,
        "journal.cli.setup.clean.outcome.complete",
        [
            ("removed", &removed),
            ("already_absent", &already_absent),
            ("preserved", &preserved),
            ("skipped", &skipped),
            ("failed", &failed_count),
        ],
    );
    outcome(context, i32::from(failed), message, results, false)
}

#[cfg(test)]
mod tests {
    /// Tests in one process run in parallel, and several share a fixture name,
    /// so each root also carries a sequence number.
    fn next_root_sequence() -> u64 {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    }

    use super::*;
    use crate::args::parse_args_at;
    #[cfg(unix)]
    use crate::identity_evidence::gather_artifact_evidence;
    #[cfg(unix)]
    use crate::manifest::manifest_path;
    #[cfg(unix)]
    use crate::user_config::config_path;
    #[cfg(unix)]
    use crate::user_config::write_user_config;
    use crate::wrapper::WrapperCommand;
    #[cfg(unix)]
    use crate::wrapper::{render_wrapper, wrapper_paths};
    #[cfg(unix)]
    use solstone_core_installation_identity::{
        CleanUninstallRequest, LegacyManifestEvidence, OwnerBase, SetupAdmissionRequest,
        admit_clean_uninstall, admit_setup, root_token_from_path,
    };
    use solstone_core_installation_identity::{PlatformTag, journal_token_from_path};
    use std::cell::RefCell;
    use std::collections::VecDeque;
    use std::ffi::OsString;
    use std::ops::Deref;
    use std::rc::Rc;

    fn plan() -> CleanUninstallPlan {
        let binding = solstone_core_installation_identity::InstallationBinding {
            namespace: solstone_core_installation_identity::NamespaceName::parse(
                "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
            )
            .expect("namespace"),
            id: solstone_core_installation_identity::InstallationId::parse(
                "00112233445566778899aabbccddeeff",
            )
            .expect("id"),
            generation: solstone_core_installation_identity::Generation::new(1)
                .expect("generation"),
            platform: solstone_core_installation_identity::PlatformTag::Linux,
            root_token: solstone_core_installation_identity::RootToken::from_raw_absolute(
                journal_token_from_path(Path::new(if cfg!(windows) {
                    r"C:\install\clean"
                } else {
                    "/install/clean"
                }))
                .unwrap()
                .as_bytes()
                .to_vec(),
            )
            .expect("root"),
            journal_token: journal_token_from_path(Path::new(if cfg!(windows) {
                r"C:\journal"
            } else {
                "/journal"
            }))
            .expect("journal"),
        };
        let journal_token = binding.journal_token.clone();
        CleanUninstallPlan {
            binding,
            remove_owner_config: true,
            already_tombstoned: false,
            protected_journals: vec![journal_token],
        }
    }

    struct Runner(VecDeque<i32>);
    impl CommandRunner for Runner {
        fn run(
            &mut self,
            _request: &CommandRequest,
        ) -> Result<crate::steps::CommandOutput, String> {
            Ok(crate::steps::CommandOutput {
                exit_code: self.0.pop_front().unwrap_or(0),
                stdout: String::new(),
                stderr: String::new(),
                timed_out: false,
            })
        }
    }
    struct TestRoot(PathBuf);

    impl TestRoot {
        fn new(name: &str) -> Self {
            let root = std::env::temp_dir().join(format!(
                "solstone-clean-{name}-{}-{}",
                std::process::id(),
                next_root_sequence()
            ));
            let _ = fs::remove_dir_all(&root);
            fs::create_dir_all(&root).unwrap();
            Self(root)
        }
    }

    impl Deref for TestRoot {
        type Target = Path;

        fn deref(&self) -> &Self::Target {
            &self.0
        }
    }

    impl Drop for TestRoot {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn root(name: &str) -> TestRoot {
        TestRoot::new(name)
    }
    fn args(values: &[&str]) -> SetupArgs {
        parse_args_at(
            &values.iter().map(OsString::from).collect::<Vec<_>>(),
            Path::new("/var/tmp"),
        )
        .unwrap()
    }
    #[test]
    fn refusal_checks_jsonl_before_incompatible_flags_and_accepts_yes() {
        assert_eq!(
            clean_uninstall_refusal(&args(&["--clean-uninstall", "--jsonl", "--port", "5015"])),
            Some("JSONL output is not supported for --clean-uninstall in this version.".into())
        );
        assert_eq!(
            clean_uninstall_refusal(&args(&["--clean-uninstall", "--port", "5015", "--force"])),
            Some("--clean-uninstall cannot be combined with --port, --force".into())
        );
        assert_eq!(
            clean_uninstall_refusal(&args(&["--clean-uninstall", "--yes"])),
            None
        );
    }
    #[test]
    fn clean_uninstall_refuses_initial_start_at_sign_in() {
        assert!(
            clean_uninstall_refusal(&args(&[
                "--clean-uninstall",
                "--initial-start-at-sign-in",
                "off"
            ]))
            .is_some()
        );
        assert!(
            clean_uninstall_refusal(&args(&[
                "--clean-uninstall",
                "--initial-start-at-sign-in",
                "on"
            ]))
            .is_some()
        );
        assert_eq!(
            clean_uninstall_refusal(&args(&["--clean-uninstall", "--yes"])),
            None
        );
    }
    #[test]
    fn all_absent_and_no_tty_do_not_run_steps() {
        let root = root("early");
        let mut runner = Runner(VecDeque::new());
        let mut confirm = || true;
        let mut context = CleanUninstallContext {
            journal_path: root.join("journal"),
            home_dir: root.join("home"),
            config_path: root.join("config.toml"),
            manifest_path: root.join("journal/health/setup-state.json"),
            plan: plan(),
            protected_journals: ProtectedJournals::new(PlatformTag::Linux),
            registry_known: true,
            platform: PlatformTag::Linux,
            bundled_user_skill: PathBuf::from("/bundled/solstone/talent/solstone"),
            artifact_evidence: ArtifactBindingEvidence::Fresh,
            curdir: root.join("repo"),
            executable_dir: root.join("bin"),
            yes: false,
            stdin_is_tty: false,
            confirm: &mut confirm,
            runner: &mut runner,
            identity_hold: &mut |_| Ok(()),
        };
        assert_eq!(
            run_clean_uninstall(&mut context).message,
            "no eligible setup files to remove"
        );
        fs::create_dir_all(context.home_dir.join(".local/bin")).unwrap();
        fs::write(context.home_dir.join(".local/bin/solstone"), "foreign").unwrap();
        let cancelled = run_clean_uninstall(&mut context);
        assert_eq!(cancelled.exit_code, 2);
        assert_eq!(
            cancelled.message,
            "not a tty; rerun with --yes to proceed non-interactively (cancelled)"
        );
    }

    #[test]
    fn interactive_decline_is_a_nonzero_cancel() {
        let root = root("decline");
        let home = root.join("home");
        fs::create_dir_all(home.join(".local/bin")).unwrap();
        fs::write(home.join(".local/bin/solstone"), "foreign").unwrap();
        let mut runner = Runner(VecDeque::new());
        let mut confirm = || false;
        let mut context = CleanUninstallContext {
            journal_path: root.join("journal"),
            home_dir: home,
            config_path: root.join("config.toml"),
            manifest_path: root.join("journal/health/setup-state.json"),
            plan: plan(),
            protected_journals: ProtectedJournals::new(PlatformTag::Linux),
            registry_known: true,
            platform: PlatformTag::Linux,
            bundled_user_skill: PathBuf::from("/bundled/solstone/talent/solstone"),
            artifact_evidence: ArtifactBindingEvidence::Fresh,
            curdir: root.join("repo"),
            executable_dir: root.join("bin"),
            yes: false,
            stdin_is_tty: true,
            confirm: &mut confirm,
            runner: &mut runner,
            identity_hold: &mut |_| Ok(()),
        };
        let outcome = run_clean_uninstall(&mut context);
        assert_eq!(outcome.exit_code, 1);
        assert_eq!(outcome.message, "cancelled");
        assert!(outcome.results.is_empty());
    }
    struct RecordingRunner(Rc<RefCell<Vec<&'static str>>>, i32);
    impl CommandRunner for RecordingRunner {
        fn run(&mut self, request: &CommandRequest) -> Result<crate::steps::CommandOutput, String> {
            assert_eq!(request.args, ["journal", "service", "uninstall"]);
            self.0.borrow_mut().push("child");
            Ok(crate::steps::CommandOutput {
                exit_code: self.1,
                stdout: String::new(),
                stderr: String::new(),
                timed_out: false,
            })
        }
    }

    impl<'a> CleanUninstallContext<'a> {
        fn with_runner(mut self, runner: &'a mut dyn CommandRunner) -> Self {
            self.runner = runner;
            self
        }
    }

    fn held_context<'a>(
        root: &Path,
        runner: &'a mut RecordingRunner,
        confirm: &'a mut dyn FnMut() -> bool,
        identity_hold: &'a mut dyn FnMut(IdentityHold) -> Result<(), String>,
    ) -> CleanUninstallContext<'a> {
        CleanUninstallContext {
            journal_path: root.join("journal"),
            home_dir: root.join("home"),
            config_path: root.join("config.toml"),
            manifest_path: root.join("journal/health/setup-state.json"),
            plan: plan(),
            protected_journals: ProtectedJournals::new(PlatformTag::Linux),
            registry_known: true,
            platform: PlatformTag::Linux,
            bundled_user_skill: PathBuf::from("/bundled/solstone/talent/solstone"),
            artifact_evidence: ArtifactBindingEvidence::Fresh,
            curdir: root.join("repo"),
            executable_dir: root.join("bin"),
            yes: true,
            stdin_is_tty: false,
            confirm,
            runner,
            identity_hold,
        }
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn temporary_preferences_alone_are_managed_only_when_removable() {
        let path = std::env::temp_dir().join(format!(
            "solstone-clean-temp-preferences-{}",
            std::process::id()
        ));
        fs::create_dir(&path).unwrap();
        let root = TestRoot(path);
        let state = root.join("state");
        fs::create_dir(&state).unwrap();
        let temp = state.join("journal-app.json.tmp");
        fs::write(&temp, "temporary preferences").unwrap();
        let events = Rc::new(RefCell::new(Vec::new()));
        let mut runner = RecordingRunner(events, 0);
        let mut confirm = || true;
        let mut hold = |_| Ok(());
        let mut context = held_context(&root, &mut runner, &mut confirm, &mut hold);
        context.platform = PlatformTag::Windows;
        context.protected_journals = ProtectedJournals::new(PlatformTag::Windows);
        assert!(has_removable_windows_app_state(&state, &context));
        context.plan.remove_owner_config = false;
        assert!(!has_removable_windows_app_state(&state, &context));
        context.plan.remove_owner_config = true;
        context.protected_journals.insert(state.clone());
        assert!(!has_removable_windows_app_state(&state, &context));
        assert_eq!(fs::read_to_string(temp).unwrap(), "temporary preferences");
    }

    // The Windows service child reloads the binding under the identity locks: the parent
    // must not hold them while it waits, and must hold them again before removing more.
    #[test]
    fn the_service_child_runs_while_the_identity_hold_is_released() {
        let root = root("hold-order");
        fs::write(root.join("config.toml"), "journal = \"x\"\n").unwrap();
        let events = Rc::new(RefCell::new(Vec::new()));
        let mut runner = RecordingRunner(events.clone(), 0);
        let mut confirm = || true;
        let held = events.clone();
        let mut hold = move |hold: IdentityHold| {
            held.borrow_mut().push(match hold {
                IdentityHold::Release => "release",
                IdentityHold::Reacquire => "reacquire",
            });
            Ok(())
        };
        let outcome = run_clean_uninstall(&mut held_context(
            &root,
            &mut runner,
            &mut confirm,
            &mut hold,
        ));
        assert_eq!(*events.borrow(), ["release", "child", "reacquire"]);
        assert_eq!(outcome.exit_code, 0, "{outcome:?}");
        assert!(!root.join("config.toml").exists());
    }

    struct UpdateSwitchRunner(Rc<RefCell<Vec<Vec<String>>>>, i32);
    impl CommandRunner for UpdateSwitchRunner {
        fn run(&mut self, request: &CommandRequest) -> Result<crate::steps::CommandOutput, String> {
            self.0.borrow_mut().push(request.args.clone());
            let switch = request.args == ["update", "--automatic", "off"];
            Ok(crate::steps::CommandOutput {
                exit_code: if switch { self.1 } else { 0 },
                stdout: String::new(),
                stderr: String::new(),
                timed_out: false,
            })
        }
    }

    #[test]
    fn a_removed_setup_no_longer_updates_itself() {
        for switch_exit in [0, 1] {
            let root = root(&format!("automatic-off-{switch_exit}"));
            fs::write(root.join("config.toml"), "journal = \"x\"\n").unwrap();
            let units = root.join("home/.config/systemd/user");
            fs::create_dir_all(&units).unwrap();
            fs::write(units.join("solstone-update.timer"), "[Timer]\n").unwrap();
            fs::write(units.join("solstone-update.service"), "[Service]\n").unwrap();
            let calls = Rc::new(RefCell::new(Vec::new()));
            let mut runner = UpdateSwitchRunner(calls.clone(), switch_exit);
            let mut confirm = || true;
            let mut hold = |_| Ok(());
            let mut unused = RecordingRunner(Rc::default(), 0);
            let mut context =
                held_context(&root, &mut unused, &mut confirm, &mut hold).with_runner(&mut runner);
            let outcome = run_clean_uninstall(&mut context);
            assert_eq!(outcome.exit_code, 0, "{outcome:?}");
            assert_eq!(
                calls.borrow().as_slice(),
                [
                    vec!["journal", "service", "uninstall"],
                    vec!["update", "--automatic", "off"]
                ]
            );
            // The switch takes the units away; when it can't run, they go anyway.
            if switch_exit != 0 {
                assert!(!units.join("solstone-update.timer").exists());
                assert!(!units.join("solstone-update.service").exists());
            }
        }
    }

    #[test]
    fn a_refused_reacquire_or_a_failed_child_removes_nothing_more() {
        for (child_exit, refuse) in [(0, true), (1, false)] {
            let root = root(&format!("hold-refused-{child_exit}"));
            fs::write(root.join("config.toml"), "journal = \"x\"\n").unwrap();
            let events = Rc::new(RefCell::new(Vec::new()));
            let mut runner = RecordingRunner(events.clone(), child_exit);
            let mut confirm = || true;
            let held = events.clone();
            let mut hold = move |hold: IdentityHold| match hold {
                IdentityHold::Release => {
                    held.borrow_mut().push("release");
                    Ok(())
                }
                IdentityHold::Reacquire => {
                    held.borrow_mut().push("reacquire");
                    if refuse {
                        Err("installation changed while its service was being removed".into())
                    } else {
                        Ok(())
                    }
                }
            };
            let outcome = run_clean_uninstall(&mut held_context(
                &root,
                &mut runner,
                &mut confirm,
                &mut hold,
            ));
            assert_eq!(outcome.exit_code, 1);
            assert_eq!(outcome.results[0].state, CleanUninstallState::Failed);
            assert!(
                outcome.results[1..]
                    .iter()
                    .all(|result| result.state == CleanUninstallState::Skipped)
            );
            assert!(root.join("config.toml").exists());
            let expected: &[&str] = if refuse {
                &["release", "child", "reacquire"]
            } else {
                &["release", "child"]
            };
            assert_eq!(*events.borrow(), expected);
        }
    }

    #[test]
    fn foreign_wrapper_is_skipped_with_the_measured_reason() {
        let root = root("foreign");
        let home = root.join("home");
        fs::create_dir_all(home.join(".local/bin")).unwrap();
        fs::write(home.join(".local/bin/solstone"), "foreign").unwrap();
        let mut runner = Runner(VecDeque::from([0]));
        let mut confirm = || true;
        let mut context = CleanUninstallContext {
            journal_path: root.join("journal"),
            home_dir: home,
            config_path: root.join("config.toml"),
            manifest_path: root.join("journal/health/setup-state.json"),
            plan: plan(),
            protected_journals: ProtectedJournals::new(PlatformTag::Linux),
            registry_known: true,
            platform: PlatformTag::Linux,
            bundled_user_skill: PathBuf::from("/bundled/solstone/talent/solstone"),
            artifact_evidence: ArtifactBindingEvidence::Fresh,
            curdir: root.join("repo"),
            executable_dir: root.join("bin"),
            yes: true,
            stdin_is_tty: false,
            confirm: &mut confirm,
            runner: &mut runner,
            identity_hold: &mut |_| Ok(()),
        };
        let outcome = run_clean_uninstall(&mut context);
        assert_eq!(
            outcome
                .results
                .iter()
                .find(|result| result.name == "wrapper")
                .unwrap()
                .reason
                .as_deref(),
            Some("alias is not a managed symlink, not removing")
        );
    }
    struct RunnerWithOutput {
        exits: VecDeque<i32>,
        stderr: String,
    }
    impl CommandRunner for RunnerWithOutput {
        fn run(
            &mut self,
            _request: &CommandRequest,
        ) -> Result<crate::steps::CommandOutput, String> {
            Ok(crate::steps::CommandOutput {
                exit_code: self.exits.pop_front().unwrap_or(0),
                stdout: String::new(),
                stderr: self.stderr.clone(),
                timed_out: false,
            })
        }
    }

    #[test]
    fn service_failure_stops_before_wrappers_and_names_the_child() {
        let root = root("order");
        let home = root.join("home");
        fs::create_dir_all(home.join(".local/bin")).unwrap();
        let runtime = root.join("bin");
        fs::create_dir_all(&runtime).unwrap();
        let guard = GuardFields::from_binding(&plan().binding);
        for (binary, command) in [
            ("solstone", WrapperCommand::Solstone),
            ("journal", WrapperCommand::LegacyJournal),
        ] {
            let rendered = if command == WrapperCommand::LegacyJournal {
                crate::wrapper::render_wrapper_version(
                    command,
                    &guard.journal_token.to_path_buf(),
                    &runtime.join(binary),
                    Some(&guard),
                    8,
                )
            } else {
                crate::wrapper::render_wrapper(
                    command,
                    &guard.journal_token.to_path_buf(),
                    &runtime.join(binary),
                    &guard,
                )
            }
            .unwrap();
            fs::write(home.join(".local/bin").join(binary), rendered).unwrap();
        }
        let config = root.join("config.toml");
        let manifest = root.join("journal/health/setup-state.json");
        fs::create_dir_all(manifest.parent().unwrap()).unwrap();
        fs::write(&config, "x").unwrap();
        fs::write(&manifest, "x").unwrap();
        let mut runner = RunnerWithOutput {
            exits: VecDeque::from([7]),
            stderr:
                "error: launchd accepted the unload request, but the service is still present\n"
                    .into(),
        };
        let mut confirm = || true;
        let mut context = CleanUninstallContext {
            journal_path: root.join("journal"),
            home_dir: home.clone(),
            config_path: config.clone(),
            manifest_path: manifest.clone(),
            plan: plan(),
            protected_journals: ProtectedJournals::new(PlatformTag::Linux),
            registry_known: true,
            platform: PlatformTag::Linux,
            bundled_user_skill: PathBuf::from("/bundled/solstone/talent/solstone"),
            artifact_evidence: ArtifactBindingEvidence::Fresh,
            curdir: root.join("repo"),
            executable_dir: runtime,
            yes: true,
            stdin_is_tty: false,
            confirm: &mut confirm,
            runner: &mut runner,
            identity_hold: &mut |_| Ok(()),
        };
        let outcome = run_clean_uninstall(&mut context);
        assert_eq!(outcome.exit_code, 1);
        assert_eq!(
            outcome
                .results
                .iter()
                .map(|result| result.name)
                .collect::<Vec<_>>(),
            [
                "service",
                "wrapper",
                "config",
                "manifest",
                "rclone",
                "package-receipt",
                "setup-backups",
                "user-skill",
                "user-skill",
                "user-skill",
                "user-skill",
            ]
        );
        assert_eq!(
            outcome
                .results
                .iter()
                .map(|result| result.state)
                .collect::<Vec<_>>(),
            [
                CleanUninstallState::Failed,
                CleanUninstallState::Skipped,
                CleanUninstallState::Skipped,
                CleanUninstallState::Skipped,
                CleanUninstallState::Skipped,
                CleanUninstallState::Skipped,
                CleanUninstallState::Skipped,
                CleanUninstallState::Skipped,
                CleanUninstallState::Skipped,
                CleanUninstallState::Skipped,
                CleanUninstallState::Skipped,
            ]
        );
        assert!(
            outcome.results[1..]
                .iter()
                .all(|result| result.mark == CleanUninstallMark::NotRun)
        );
        assert_eq!(
            outcome.results[0].reason.as_deref(),
            Some(
                "service uninstall exited 7: error: launchd accepted the unload request, but the service is still present"
            )
        );
        assert!(home.join(".local/bin/solstone").exists());
        assert!(home.join(".local/bin/journal").exists());
        assert!(config.exists());
        assert!(manifest.exists());
    }

    #[cfg(unix)]
    #[test]
    fn later_failure_stops_before_every_remaining_cleanup_step() {
        use std::os::unix::fs::symlink;

        let root = root("later-failure");
        let home = root.join("home");
        let runtime = root.join("bin");
        fs::create_dir_all(&runtime).unwrap();
        let config = root.join("config.toml");
        fs::create_dir(&config).unwrap();
        let package_receipt = crate::package_install_receipt_path(&home);
        fs::create_dir_all(package_receipt.parent().unwrap()).unwrap();
        fs::write(&package_receipt, "receipt").unwrap();
        let backups = home.join(".local/share/solstone/setup-backups");
        fs::create_dir_all(&backups).unwrap();
        let backup_canary = backups.join("canary");
        fs::write(&backup_canary, "backup").unwrap();
        let bundled = root.join("install/solstone/talent/solstone");
        fs::create_dir_all(&bundled).unwrap();
        let skill = home.join(".claude/skills/solstone");
        fs::create_dir_all(skill.parent().unwrap()).unwrap();
        symlink(&bundled, &skill).unwrap();

        let mut runner = RunnerWithOutput {
            exits: VecDeque::from([0]),
            stderr: String::new(),
        };
        let mut confirm = || true;
        let mut context = CleanUninstallContext {
            journal_path: root.join("journal"),
            home_dir: home,
            config_path: config.clone(),
            manifest_path: root.join("journal/health/setup-state.json"),
            plan: plan(),
            protected_journals: ProtectedJournals::new(PlatformTag::Linux),
            registry_known: true,
            platform: PlatformTag::Linux,
            bundled_user_skill: bundled,
            artifact_evidence: ArtifactBindingEvidence::Fresh,
            curdir: root.join("repo"),
            executable_dir: runtime,
            yes: true,
            stdin_is_tty: false,
            confirm: &mut confirm,
            runner: &mut runner,
            identity_hold: &mut |_| Ok(()),
        };

        let outcome = run_clean_uninstall(&mut context);
        assert_eq!(outcome.exit_code, 1);
        let config_index = outcome
            .results
            .iter()
            .position(|result| result.name == "config")
            .unwrap();
        assert_eq!(
            outcome.results[config_index].state,
            CleanUninstallState::Failed
        );
        assert!(outcome.results[config_index + 1..].iter().all(|result| {
            result.state == CleanUninstallState::Skipped
                && result.mark == CleanUninstallMark::NotRun
        }));
        assert!(config.is_dir());
        assert!(package_receipt.exists());
        assert!(backup_canary.exists());
        assert!(skill.is_symlink());
    }

    #[cfg(unix)]
    #[test]
    fn matching_guarded_wrappers_are_removed_even_when_their_binary_is_no_longer_current() {
        let root = root("guarded-wrapper");
        let home = root.join("home");
        let runtime = root.join("new-bin");
        fs::create_dir_all(home.join(".local/bin")).unwrap();
        fs::create_dir_all(&runtime).unwrap();
        let guard = GuardFields::from_binding(&plan().binding);
        for (binary, command) in [
            ("solstone", WrapperCommand::Solstone),
            ("journal", WrapperCommand::LegacyJournal),
        ] {
            let rendered = if command == WrapperCommand::LegacyJournal {
                crate::wrapper::render_wrapper_version(
                    command,
                    Path::new("/journal"),
                    &root.join("old-bin").join(binary),
                    Some(&guard),
                    8,
                )
            } else {
                crate::wrapper::render_wrapper(
                    command,
                    Path::new("/journal"),
                    &root.join("old-bin").join(binary),
                    &guard,
                )
            }
            .unwrap();
            fs::write(home.join(".local/bin").join(binary), rendered).unwrap();
        }
        let mut runner = Runner(VecDeque::from([0]));
        let mut confirm = || true;
        let mut context = CleanUninstallContext {
            journal_path: root.join("journal"),
            home_dir: home.clone(),
            config_path: root.join("config.toml"),
            manifest_path: root.join("journal/health/setup-state.json"),
            plan: plan(),
            protected_journals: ProtectedJournals::new(PlatformTag::Linux),
            registry_known: true,
            platform: PlatformTag::Linux,
            bundled_user_skill: PathBuf::from("/bundled/solstone/talent/solstone"),
            artifact_evidence: ArtifactBindingEvidence::Guarded(guard),
            curdir: root.join("repo"),
            executable_dir: runtime,
            yes: true,
            stdin_is_tty: false,
            confirm: &mut confirm,
            runner: &mut runner,
            identity_hold: &mut |_| Ok(()),
        };
        let outcome = run_clean_uninstall(&mut context);
        assert_eq!(outcome.exit_code, 0);
        assert!(!home.join(".local/bin/solstone").exists());
        assert!(!home.join(".local/bin/journal").exists());
    }

    #[cfg(unix)]
    fn setup_request(
        owner: OwnerBase,
        install_root: &Path,
        journal: &Path,
    ) -> SetupAdmissionRequest {
        SetupAdmissionRequest {
            owner,
            root_token: root_token_from_path(install_root).expect("root token"),
            journal_token: journal_token_from_path(journal).expect("journal token"),
            journal_is_explicit: true,
            accept_prepared_retarget: false,
            legacy_manifest: LegacyManifestEvidence::Absent,
            artifacts: ArtifactBindingEvidence::Fresh,
        }
    }

    #[cfg(unix)]
    fn clean_context<'a>(
        home: &Path,
        root: &Path,
        plan: CleanUninstallPlan,
        artifact_evidence: ArtifactBindingEvidence,
        runner: &'a mut Runner,
        confirm: &'a mut dyn FnMut() -> bool,
    ) -> CleanUninstallContext<'a> {
        let journal_path = plan.binding.journal_token.to_path_buf();
        CleanUninstallContext {
            manifest_path: manifest_path(&journal_path),
            journal_path,
            home_dir: home.to_path_buf(),
            config_path: config_path(home),
            plan,
            protected_journals: ProtectedJournals::new(PlatformTag::Linux),
            registry_known: true,
            platform: PlatformTag::Linux,
            bundled_user_skill: PathBuf::from("/bundled/solstone/talent/solstone"),
            artifact_evidence,
            curdir: root.to_path_buf(),
            executable_dir: root.join("bin"),
            yes: true,
            stdin_is_tty: false,
            confirm,
            runner,
            identity_hold: Box::leak(Box::new(|_| Ok(()))),
        }
    }

    #[cfg(unix)]
    #[test]
    fn two_roots_clean_in_either_order_preserving_foreign_wrappers_and_shared_state() {
        for (same_journal, first_is_a) in [false, true].into_iter().flat_map(|same_journal| {
            [true, false].map(move |first_is_a| (same_journal, first_is_a))
        }) {
            let name = match (same_journal, first_is_a) {
                (false, true) => "different-a-first",
                (false, false) => "different-b-first",
                (true, true) => "shared-a-first",
                (true, false) => "shared-b-first",
            };
            let root = root(name);
            let home = root.join("home");
            let install_a = root.join("install-a");
            let install_b = root.join("install-b");
            let journal_a = root.join("journal-a");
            let journal_b = if same_journal {
                journal_a.clone()
            } else {
                root.join("journal-b")
            };
            fs::create_dir_all(&home).unwrap();
            fs::create_dir_all(&install_a).unwrap();
            fs::create_dir_all(&install_b).unwrap();
            let owner = OwnerBase::at_home(home.clone(), PlatformTag::current()).unwrap();
            let binding_a = admit_setup(setup_request(owner.clone(), &install_a, &journal_a))
                .unwrap()
                .binding()
                .clone();
            let binding_b = admit_setup(setup_request(owner.clone(), &install_b, &journal_b))
                .unwrap()
                .binding()
                .clone();
            assert_ne!(binding_a.namespace, binding_b.namespace);
            assert_ne!(binding_a.id, binding_b.id);

            let manifest_a = manifest_path(&journal_a);
            let manifest_b = manifest_path(&journal_b);
            fs::create_dir_all(manifest_a.parent().unwrap()).unwrap();
            fs::write(&manifest_a, "manifest-a").unwrap();
            if manifest_b != manifest_a {
                fs::create_dir_all(manifest_b.parent().unwrap()).unwrap();
                fs::write(&manifest_b, "manifest-b").unwrap();
            }
            write_user_config(&config_path(&home), &journal_b.to_string_lossy()).unwrap();

            let (first, second) = if first_is_a {
                (&binding_a, &binding_b)
            } else {
                (&binding_b, &binding_a)
            };
            let first_manifest = manifest_path(&first.journal_token.to_path_buf());
            let second_manifest = manifest_path(&second.journal_token.to_path_buf());
            let paths = wrapper_paths(&home);
            fs::create_dir_all(paths.solstone.parent().unwrap()).unwrap();
            let second_guard = GuardFields::from_binding(second);
            let second_solstone = render_wrapper(
                WrapperCommand::Solstone,
                &second.journal_token.to_path_buf(),
                &root.join("bin/solstone"),
                &second_guard,
            )
            .unwrap();
            let second_journal = crate::wrapper::render_wrapper_version(
                WrapperCommand::LegacyJournal,
                &second.journal_token.to_path_buf(),
                &root.join("bin/journal"),
                Some(&second_guard),
                8,
            )
            .unwrap();
            fs::write(&paths.solstone, &second_solstone).unwrap();
            fs::write(&paths.legacy_journal, &second_journal).unwrap();

            let first_evidence = gather_artifact_evidence(&home, &first.namespace);
            assert_eq!(first_evidence, ArtifactBindingEvidence::Foreign);
            let first_session = admit_clean_uninstall(CleanUninstallRequest {
                owner: owner.clone(),
                root_token: first.root_token.clone(),
                artifacts: first_evidence.clone(),
            })
            .expect("an unambiguous guard for the other root is preserved, not refused");
            let first_plan = first_session.plan().clone();
            assert!(!first_plan.remove_owner_config);
            let mut first_runner = Runner(VecDeque::new());
            let mut confirm = || true;
            let first_outcome = run_clean_uninstall(&mut clean_context(
                &home,
                &root,
                first_plan,
                first_evidence,
                &mut first_runner,
                &mut confirm,
            ));
            assert_eq!(first_outcome.exit_code, 0);
            assert_eq!(first_outcome.results[1].state, CleanUninstallState::Skipped);
            first_session.commit_tombstone().unwrap();

            assert_eq!(
                fs::read_to_string(&paths.solstone).unwrap(),
                second_solstone
            );
            assert_eq!(
                fs::read_to_string(&paths.legacy_journal).unwrap(),
                second_journal
            );
            assert!(config_path(&home).exists());
            assert!(
                second_manifest.exists(),
                "the other root's manifest must survive"
            );
            assert!(first_manifest.exists());

            let second_evidence = gather_artifact_evidence(&home, &second.namespace);
            assert_eq!(
                second_evidence,
                ArtifactBindingEvidence::Guarded(GuardFields::from_binding(second))
            );
            let second_session = admit_clean_uninstall(CleanUninstallRequest {
                owner: owner.clone(),
                root_token: second.root_token.clone(),
                artifacts: second_evidence.clone(),
            })
            .expect("remaining root admission");
            let second_plan = second_session.plan().clone();
            assert!(second_plan.remove_owner_config);
            let mut second_runner = Runner(VecDeque::from([0]));
            let mut confirm = || true;
            let second_outcome = run_clean_uninstall(&mut clean_context(
                &home,
                &root,
                second_plan.clone(),
                second_evidence,
                &mut second_runner,
                &mut confirm,
            ));
            assert_eq!(second_outcome.exit_code, 0);
            second_session.commit_tombstone().unwrap();

            assert!(!paths.solstone.exists());
            assert!(!paths.legacy_journal.exists());
            assert!(!config_path(&home).exists());
            assert!(manifest_b.exists());
            assert!(manifest_a.exists());

            let retry = admit_clean_uninstall(CleanUninstallRequest {
                owner,
                root_token: second.root_token.clone(),
                artifacts: ArtifactBindingEvidence::Fresh,
            })
            .expect("a completed uninstall is idempotently admissible");
            assert!(retry.plan().already_tombstoned);
            assert_eq!(
                retry.plan().binding.generation,
                second_plan.binding.generation
            );
            let mut retry_runner = Runner(VecDeque::new());
            let mut confirm = || true;
            let retry_outcome = run_clean_uninstall(&mut clean_context(
                &home,
                &root,
                retry.plan().clone(),
                ArtifactBindingEvidence::Fresh,
                &mut retry_runner,
                &mut confirm,
            ));
            assert_eq!(retry_outcome.exit_code, 0);
            assert!(retry_outcome.results.is_empty());
            retry.commit_tombstone().unwrap();
        }
    }

    #[test]
    fn confirmation_inventory_marks_managed_paths_and_preserves_owner_data() {
        let root = root("confirmation");
        let home = root.join("home");
        let config = root.join("config.toml");
        let manifest = root.join("journal/health/setup-state.json");
        fs::create_dir_all(home.join(".local/bin")).unwrap();
        fs::write(home.join(".local/bin/solstone"), "managed").unwrap();
        fs::write(&config, "journal = \"x\"\n").unwrap();
        let mut runner = Runner(VecDeque::new());
        let mut confirm = || true;
        let mut context = CleanUninstallContext {
            journal_path: root.join("journal"),
            home_dir: home.clone(),
            config_path: config.clone(),
            manifest_path: manifest.clone(),
            plan: plan(),
            protected_journals: ProtectedJournals::new(PlatformTag::Linux),
            registry_known: true,
            platform: PlatformTag::Linux,
            bundled_user_skill: PathBuf::from("/bundled/solstone/talent/solstone"),
            artifact_evidence: ArtifactBindingEvidence::Fresh,
            curdir: root.join("repo"),
            executable_dir: root.join("bin"),
            yes: false,
            stdin_is_tty: true,
            confirm: &mut confirm,
            runner: &mut runner,
            identity_hold: &mut |_| Ok(()),
        };
        let _ = clean_uninstall_confirmation_lines(&context);
        assert!(clean_uninstall_has_managed_paths(&context));
        fs::create_dir_all(manifest.parent().unwrap()).unwrap();
        fs::write(&manifest, "manifest").unwrap();
        let outcome = run_clean_uninstall(&mut context);
        assert_eq!(outcome.journal_path, Some(context.journal_path.clone()));
        assert!(outcome.results.iter().any(|result| {
            result.name == "manifest"
                && result.state == CleanUninstallState::Preserved
                && result.mark == CleanUninstallMark::ProtectedJournal
                && result.path.as_deref() == Some(manifest.as_path())
        }));
        assert!(manifest.exists());
    }
    #[cfg(feature = "full-tests")]
    #[test]
    fn installed_skill_copies_remove_only_with_owned_tree_and_safe_shared_boundary() {
        for case in [
            "eligible",
            "modified",
            "extra-empty",
            "another-install",
            "unknown",
            "journal-root",
            "journal-child",
            "missing-reference",
        ] {
            let temp = tempfile::tempdir().unwrap();
            let root = temp.path();
            let home = root.join("home");
            let bundled = root.join("bundled");
            fs::create_dir_all(bundled.join("empty")).unwrap();
            fs::write(bundled.join("SKILL.md"), "published skill\n").unwrap();
            for path in user_skill_paths(&home) {
                fs::create_dir_all(path.join("empty")).unwrap();
                fs::write(path.join("SKILL.md"), "published skill\n").unwrap();
            }
            if case == "missing-reference" {
                fs::remove_file(bundled.join("SKILL.md")).unwrap();
            }
            let mut runner = Runner(VecDeque::new());
            let mut confirm = || true;
            let mut context = CleanUninstallContext {
                journal_path: root.join("journal"),
                home_dir: home,
                config_path: root.join("config.toml"),
                manifest_path: root.join("journal/health/setup-state.json"),
                plan: plan(),
                protected_journals: ProtectedJournals::new(PlatformTag::Linux),
                registry_known: case != "unknown",
                platform: PlatformTag::Linux,
                bundled_user_skill: bundled,
                artifact_evidence: ArtifactBindingEvidence::Fresh,
                curdir: root.join("repo"),
                executable_dir: root.join("bin"),
                yes: true,
                stdin_is_tty: false,
                confirm: &mut confirm,
                runner: &mut runner,
                identity_hold: &mut |_| Ok(()),
            };
            context.plan.remove_owner_config = case != "another-install";
            for path in user_skill_paths(&context.home_dir) {
                match case {
                    "modified" => fs::write(path.join("SKILL.md"), "owner skill\n").unwrap(),
                    "extra-empty" => fs::create_dir(path.join("owner-empty")).unwrap(),
                    "journal-root" => context.protected_journals.insert(path.clone()),
                    "journal-child" => context.protected_journals.insert(path.join("empty")),
                    _ => {}
                }
                let before = fs::read(path.join("SKILL.md")).unwrap();
                let result = remove_user_skill(path.clone(), &context);
                if case == "eligible" {
                    assert_eq!(result.state, CleanUninstallState::Removed);
                    assert!(!path.exists());
                    assert_eq!(
                        remove_user_skill(path, &context).state,
                        CleanUninstallState::AlreadyAbsent
                    );
                } else {
                    assert_eq!(fs::read(path.join("SKILL.md")).unwrap(), before);
                    assert!(path.join("empty").is_dir());
                    assert_eq!(
                        result.state,
                        if case == "missing-reference" {
                            CleanUninstallState::Failed
                        } else {
                            CleanUninstallState::Preserved
                        }
                    );
                }
            }
        }
    }

    /// (g) Clean uninstall removes this installation's leftover journal wrapper,
    /// including when that file is the only artifact and its target directory
    /// is gone. A foreign, malformed, other-installation, or symlink file stays
    /// byte-identical and is not eligible.
    #[cfg(unix)]
    #[test]
    fn clean_uninstall_removes_only_this_installations_journal_wrapper() {
        {
            let root = root("recognized-journal-only");
            let home = root.join("home");
            let installed = plan();
            let guard = GuardFields::from_binding(&installed.binding);
            let path = home.join(".local/bin/journal");
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            let body = crate::wrapper::render_wrapper_version(
                WrapperCommand::LegacyJournal,
                Path::new("/journal"),
                &root.join("missing-version/bin/journal"),
                Some(&guard),
                8,
            )
            .unwrap();
            fs::write(&path, &body).unwrap();
            let mut runner = Runner(VecDeque::new());
            let mut confirm = || true;
            let mut context = clean_context(
                &home,
                &root,
                installed,
                ArtifactBindingEvidence::Guarded(guard),
                &mut runner,
                &mut confirm,
            );
            let lines = clean_uninstall_confirmation_lines(&context);
            assert!(
                lines.iter().any(|line| line.contains(".local/bin/journal")),
                "{lines:?}"
            );
            let outcome = run_clean_uninstall(&mut context);
            assert_eq!(outcome.exit_code, 0, "{outcome:?}");
            assert!(!path.exists());
        }

        for name in [
            "foreign",
            "malformed",
            "other-installation",
            "symlink",
            "different-id",
            "different-generation",
        ] {
            let root = root(name);
            let home = root.join("home");
            let installed = plan();
            let path = home.join(".local/bin/journal");
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            let before = match name {
                "foreign" => {
                    fs::write(&path, "foreign wrapper\n").unwrap();
                    None
                }
                "malformed" => {
                    fs::write(&path, "#!/bin/sh\n# managed-version: 8\nnot a wrapper\n").unwrap();
                    None
                }
                "other-installation" | "different-id" | "different-generation" => {
                    let mut guard = GuardFields::from_binding(&installed.binding);
                    if name == "different-generation" {
                        guard.generation =
                            solstone_core_installation_identity::Generation::new(2).unwrap();
                    } else {
                        guard.id = solstone_core_installation_identity::InstallationId::parse(
                            "ffeeddccbbaa99887766554433221100",
                        )
                        .unwrap();
                    }
                    let prefix = root.join("prefix");
                    let live = prefix.join("versions/1.0.0-aaaaaaaaaaaa/bin");
                    fs::create_dir_all(&live).unwrap();
                    std::os::unix::fs::symlink(
                        "versions/1.0.0-aaaaaaaaaaaa",
                        prefix.join("current"),
                    )
                    .unwrap();
                    let body = crate::wrapper::render_wrapper_version(
                        WrapperCommand::LegacyJournal,
                        Path::new("/journal"),
                        &prefix.join("versions/0.9.0-bbbbbbbbbbbb/bin/journal"),
                        Some(&guard),
                        8,
                    )
                    .unwrap();
                    fs::write(&path, &body).unwrap();
                    Some(body)
                }
                "symlink" => {
                    let target = root.join("elsewhere-journal");
                    fs::write(&target, "target bytes\n").unwrap();
                    std::os::unix::fs::symlink(&target, &path).unwrap();
                    None
                }
                _ => unreachable!(),
            };
            let mut runner = Runner(VecDeque::new());
            let mut confirm = || true;
            let mut context = clean_context(
                &home,
                &root,
                installed,
                ArtifactBindingEvidence::Fresh,
                &mut runner,
                &mut confirm,
            );
            if matches!(
                name,
                "other-installation" | "different-id" | "different-generation"
            ) {
                context.executable_dir = root.join("prefix/current/bin");
            }
            let lines = clean_uninstall_confirmation_lines(&context);
            assert!(
                lines
                    .iter()
                    .all(|line| !line.contains(".local/bin/journal")),
                "{name}: {lines:?}"
            );
            assert!(!clean_uninstall_has_managed_paths(&context), "{name}");
            let outcome = run_clean_uninstall(&mut context);
            assert_eq!(
                outcome.message, "no eligible setup files to remove",
                "{name}"
            );
            assert_eq!(outcome.exit_code, 0, "{name}");
            match name {
                "symlink" => {
                    assert!(path.symlink_metadata().unwrap().file_type().is_symlink());
                    assert_eq!(
                        fs::read(root.join("elsewhere-journal")).unwrap(),
                        b"target bytes\n"
                    );
                }
                "foreign" => assert_eq!(fs::read(&path).unwrap(), b"foreign wrapper\n"),
                "malformed" => assert_eq!(
                    fs::read(&path).unwrap(),
                    b"#!/bin/sh\n# managed-version: 8\nnot a wrapper\n"
                ),
                _ => assert_eq!(
                    fs::read_to_string(&path).unwrap(),
                    before.unwrap(),
                    "{name}"
                ),
            }
        }
    }

    #[test]
    fn clean_uninstall_covers_agents_skill_and_user_skills_state_by_owner_config_plan() {
        let root = root("user-skills-state-cleanup");
        let home = root.join("home");
        let bundled = root.join("bundled-skill");
        fs::create_dir_all(&bundled).unwrap();
        fs::write(bundled.join("SKILL.md"), "---\nname: solstone\n---\n").unwrap();
        let agents_skill = home.join(".agents/skills/solstone");
        fs::create_dir_all(&agents_skill).unwrap();
        fs::write(agents_skill.join("SKILL.md"), "---\nname: solstone\n---\n").unwrap();
        let state_path = solstone_core_skill_state::user_skills_state_path(&home);
        let lock_path = solstone_core_skill_state::user_skills_lock_path(&home);
        fs::create_dir_all(state_path.parent().unwrap()).unwrap();
        fs::write(
            &state_path,
            "{\"schema\":1,\"seeded\":[\"agents\"],\"opted_out\":[]}\n",
        )
        .unwrap();
        fs::write(&lock_path, "").unwrap();

        let events = Rc::new(RefCell::new(Vec::new()));
        let mut runner = RecordingRunner(events, 0);
        let mut confirm = || true;
        let mut hold = |_| Ok(());
        let mut preserve_ctx = held_context(&root, &mut runner, &mut confirm, &mut hold);
        preserve_ctx.plan.remove_owner_config = false;
        preserve_ctx.platform = PlatformTag::current();
        preserve_ctx.protected_journals = ProtectedJournals::new(PlatformTag::current());
        preserve_ctx.bundled_user_skill = bundled.clone();
        let preserve_outcome = run_clean_uninstall(&mut preserve_ctx);
        assert_eq!(preserve_outcome.exit_code, 0, "{preserve_outcome:?}");
        assert!(
            agents_skill.exists(),
            ".agents/skills/solstone directory copy is shared and must stay when remove_owner_config is false"
        );
        assert!(
            state_path.exists(),
            "user-skills.json must stay when remove_owner_config is false"
        );
        assert!(
            lock_path.exists(),
            "user-skills.lock must stay when remove_owner_config is false"
        );

        let events = Rc::new(RefCell::new(Vec::new()));
        let mut runner = RecordingRunner(events, 0);
        let mut confirm = || true;
        let mut hold = |_| Ok(());
        let mut protected_ctx = held_context(&root, &mut runner, &mut confirm, &mut hold);
        protected_ctx.plan.remove_owner_config = true;
        protected_ctx.platform = PlatformTag::current();
        protected_ctx.protected_journals = ProtectedJournals::new(PlatformTag::current());
        protected_ctx.bundled_user_skill = bundled.clone();
        protected_ctx
            .protected_journals
            .insert(home.join(".config/solstone"));
        let protected_outcome = run_clean_uninstall(&mut protected_ctx);
        assert_eq!(protected_outcome.exit_code, 0, "{protected_outcome:?}");
        assert!(
            !agents_skill.exists(),
            ".agents/skills/solstone should be removed when remove_owner_config is true"
        );
        assert!(
            state_path.exists(),
            "user-skills.json must stay when inside a protected journal"
        );

        let events = Rc::new(RefCell::new(Vec::new()));
        let mut runner = RecordingRunner(events, 0);
        let mut confirm = || true;
        let mut hold = |_| Ok(());
        let mut remove_ctx = held_context(&root, &mut runner, &mut confirm, &mut hold);
        remove_ctx.plan.remove_owner_config = true;
        remove_ctx.platform = PlatformTag::current();
        remove_ctx.protected_journals = ProtectedJournals::new(PlatformTag::current());
        remove_ctx.bundled_user_skill = bundled;
        assert!(clean_uninstall_has_managed_paths(&remove_ctx));
        let remove_outcome = run_clean_uninstall(&mut remove_ctx);
        assert_eq!(remove_outcome.exit_code, 0, "{remove_outcome:?}");
        assert!(!state_path.exists(), "user-skills.json should be removed");
        assert!(!lock_path.exists(), "user-skills.lock should be removed");
        assert!(
            remove_outcome
                .results
                .iter()
                .any(|step| step.name == "config" && step.state == CleanUninstallState::Removed),
            "{:?}",
            remove_outcome.results
        );
    }
}

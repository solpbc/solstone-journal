// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The deliberately narrow destructive branch of `journal setup`.

use std::fs;
use std::path::{Path, PathBuf};

use solstone_core_installation_identity::{
    ArtifactBindingEvidence, CleanUninstallPlan, CleanupSkip, CleanupTargetDecision,
    CleanupTargetKind, GuardFields, IdentityError, InstallationBinding, InstallationJournalRecord,
    LifecycleState, OwnerBase, PlatformTag, ProtectedJournals, RootToken, identity_writes_overlap,
    may_remove_cleanup_target, read_installation_journal_census, same_protected_place,
};

use crate::args::SetupArgs;
use crate::steps::{CommandRequest, CommandRunner, service_artifact_path, solstone_executable};
use crate::wrapper::{
    AliasState, WrapperCommand, WrapperEnvironment, uninstall_wrappers, wrapper_paths,
};

const RECOGNITION_STEP: &str = "recognition-files";

pub const CLEAN_UNINSTALL_STEP_NAMES: [&str; 9] = [
    "service",
    "wrapper",
    "config",
    "manifest",
    "rclone",
    "package-receipt",
    "setup-backups",
    "user-skill",
    RECOGNITION_STEP,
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
    /// The account's downloaded speech and text recognition folders. Passed in, so
    /// a run against another home can't reach this account's real ones.
    pub recognition_dirs: Vec<PathBuf>,
    pub journal_running: fn(&Path) -> bool,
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

fn wrapper_environment(context: &CleanUninstallContext<'_>) -> WrapperEnvironment {
    WrapperEnvironment {
        home_dir: context.home_dir.clone(),
        curdir: context.curdir.clone(),
        executable_dir: context.executable_dir.clone(),
        backup_dir: None,
        legacy_replacement: false,
    }
}

fn setup_backups_path(context: &CleanUninstallContext<'_>) -> PathBuf {
    wrapper_environment(context).backup_dir()
}

fn linux_update_unit_paths(home_dir: &Path) -> (PathBuf, PathBuf) {
    let units = home_dir.join(".config/systemd/user");
    (
        units.join("solstone-update.timer"),
        units.join("solstone-update.service"),
    )
}

fn linux_rclone_cache_path(home_dir: &Path) -> PathBuf {
    home_dir.join(".cache/solstone/rclone")
}

fn user_skills_state_paths(home_dir: &Path) -> [PathBuf; 2] {
    [
        solstone_core_skill_state::user_skills_state_path(home_dir),
        solstone_core_skill_state::user_skills_lock_path(home_dir),
    ]
}

fn windows_service_companion_paths(
    task_xml: &Path,
    binding: &InstallationBinding,
) -> Option<(PathBuf, PathBuf)> {
    let service_directory = task_xml.parent()?;
    let owner_directory = service_directory.parent()?;
    let namespace = binding.namespace.to_string();
    let after_update = task_xml.with_file_name(format!("{namespace}.after-update.json"));
    let resume_script = owner_directory.join(format!("journal-resume-{}.vbs", binding.id.as_hex()));
    Some((after_update, resume_script))
}

fn windows_resume_run_entry(binding: &InstallationBinding) -> String {
    format!(
        r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run\SolstoneJournalResume-{}",
        binding.id.as_hex()
    )
}

fn windows_app_state_directory() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA")
        .map(|local_app_data| PathBuf::from(local_app_data).join("solstone-journal"))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WindowsAppStateKind {
    File,
    Directory,
}

struct WindowsAppStateEntry {
    label_key: &'static str,
    kind: WindowsAppStateKind,
    path: PathBuf,
}

fn windows_app_state_entries(state_directory: &Path) -> [WindowsAppStateEntry; 4] {
    [
        WindowsAppStateEntry {
            label_key: "journal.cli.setup.clean.confirm.label.windows.app.settings",
            kind: WindowsAppStateKind::File,
            path: state_directory.join("journal-app.json"),
        },
        WindowsAppStateEntry {
            label_key: "journal.cli.setup.clean.confirm.label.windows.app.icon",
            kind: WindowsAppStateKind::File,
            path: state_directory.join("journal-mark.ico"),
        },
        WindowsAppStateEntry {
            label_key: "journal.cli.setup.clean.confirm.label.windows.app.window",
            kind: WindowsAppStateKind::Directory,
            path: state_directory.join("journal-app-webview"),
        },
        WindowsAppStateEntry {
            label_key: "journal.cli.setup.clean.confirm.label.windows.app.settings.temp",
            kind: WindowsAppStateKind::File,
            path: state_directory.join("journal-app.json.tmp"),
        },
    ]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GuardedLauncherState {
    Absent,
    Matches,
    Mismatch,
}

/// Re-read a guarded `solstone` launcher directly from disk without following
/// symlinks so replacements during confirmation are spared while matching
/// guarded launchers remain removable even when their target binary is older.
fn inspect_guarded_solstone_launcher(
    path: &Path,
    binding: &InstallationBinding,
) -> std::io::Result<GuardedLauncherState> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(GuardedLauncherState::Absent);
        }
        Err(error) => return Err(error),
    };
    if metadata.file_type().is_symlink() || !metadata.file_type().is_file() {
        return Ok(GuardedLauncherState::Mismatch);
    }
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(GuardedLauncherState::Absent);
        }
        Err(error) => return Err(error),
    };
    let Ok(content) = std::str::from_utf8(&bytes) else {
        return Ok(GuardedLauncherState::Mismatch);
    };
    let Some(parsed) = crate::wrapper::parse_wrapper(WrapperCommand::Solstone, content) else {
        return Ok(GuardedLauncherState::Mismatch);
    };
    let expected = GuardFields::from_binding(binding);
    if parsed.guard.as_ref() == Some(&expected) {
        Ok(GuardedLauncherState::Matches)
    } else {
        Ok(GuardedLauncherState::Mismatch)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PreviewMarker {
    Remove,
    Keep,
    Absent,
}

struct PreviewRow {
    marker: PreviewMarker,
    label_key: &'static str,
    target: String,
    detail_key: Option<&'static str>,
}

fn cleanup_decision(
    context: &CleanUninstallContext<'_>,
    path: &Path,
    kind: CleanupTargetKind,
    last_installation: bool,
) -> CleanupTargetDecision {
    may_remove_cleanup_target(
        path,
        kind,
        last_installation,
        context.registry_known,
        &context.protected_journals,
        context.platform,
    )
}

fn decision_reason_key(decision: CleanupTargetDecision) -> Option<&'static str> {
    match decision {
        CleanupTargetDecision::Remove => None,
        CleanupTargetDecision::Skip(CleanupSkip::ProtectedJournal) => {
            Some("journal.cli.setup.clean.confirm.reason.journal")
        }
        CleanupTargetDecision::Skip(CleanupSkip::AnotherInstallation) => {
            Some("journal.cli.setup.clean.confirm.reason.other.install")
        }
        CleanupTargetDecision::Skip(CleanupSkip::RegistryUnreadable) => {
            Some("journal.cli.setup.clean.confirm.reason.other.install.unknown")
        }
    }
}

fn preview_service_rows(
    context: &CleanUninstallContext<'_>,
    locale: &str,
    service_path: Option<PathBuf>,
    windows_app_state_dir: Option<&Path>,
    rows: &mut Vec<PreviewRow>,
) {
    let evidence_matches = artifact_evidence_matches_plan(context);
    match context.platform {
        PlatformTag::Linux | PlatformTag::Macos => {
            if let Some(path) = service_path {
                let (marker, detail_key) = if !present(&path) {
                    (
                        PreviewMarker::Absent,
                        evidence_matches
                            .then_some("journal.cli.setup.clean.confirm.detail.service.check"),
                    )
                } else if !evidence_matches {
                    (
                        PreviewMarker::Keep,
                        Some("journal.cli.setup.clean.confirm.reason.mismatch"),
                    )
                } else if let Some(reason) = decision_reason_key(cleanup_decision(
                    context,
                    &path,
                    CleanupTargetKind::PerInstall,
                    false,
                )) {
                    (PreviewMarker::Keep, Some(reason))
                } else {
                    (
                        PreviewMarker::Remove,
                        Some(if context.platform == PlatformTag::Linux {
                            "journal.cli.setup.clean.confirm.detail.service.linux"
                        } else {
                            "journal.cli.setup.clean.confirm.detail.service.macos"
                        }),
                    )
                };
                rows.push(PreviewRow {
                    marker,
                    label_key: "journal.cli.setup.clean.confirm.label.service",
                    target: path.display().to_string(),
                    detail_key,
                });
            }
            if context.platform == PlatformTag::Linux {
                let (timer, update_service) = linux_update_unit_paths(&context.home_dir);
                if present(&timer) {
                    let (timer_marker, timer_detail) = if evidence_matches {
                        (
                            PreviewMarker::Remove,
                            Some("journal.cli.setup.clean.confirm.detail.updates.off"),
                        )
                    } else {
                        (
                            PreviewMarker::Keep,
                            Some("journal.cli.setup.clean.confirm.reason.service.step.skipped"),
                        )
                    };
                    rows.push(PreviewRow {
                        marker: timer_marker,
                        label_key: "journal.cli.setup.clean.confirm.label.update.timer",
                        target: timer.display().to_string(),
                        detail_key: timer_detail,
                    });
                    if present(&update_service) {
                        let (service_marker, service_detail) = if evidence_matches {
                            (PreviewMarker::Remove, None)
                        } else {
                            (
                                PreviewMarker::Keep,
                                Some("journal.cli.setup.clean.confirm.reason.service.step.skipped"),
                            )
                        };
                        rows.push(PreviewRow {
                            marker: service_marker,
                            label_key: "journal.cli.setup.clean.confirm.label.update.service",
                            target: update_service.display().to_string(),
                            detail_key: service_detail,
                        });
                    }
                }
            }
        }
        PlatformTag::Windows => {
            rows.push(PreviewRow {
                marker: if evidence_matches {
                    PreviewMarker::Remove
                } else {
                    PreviewMarker::Keep
                },
                label_key: "journal.cli.setup.clean.confirm.label.windows.task",
                target: solstone_core_cli_copy::render_for(
                    locale,
                    "journal.cli.setup.clean.confirm.target.windows.task",
                    &[],
                ),
                detail_key: Some(if evidence_matches {
                    "journal.cli.setup.clean.confirm.detail.windows.task"
                } else {
                    "journal.cli.setup.clean.confirm.reason.mismatch"
                }),
            });
            rows.push(PreviewRow {
                marker: if evidence_matches {
                    PreviewMarker::Remove
                } else {
                    PreviewMarker::Keep
                },
                label_key: "journal.cli.setup.clean.confirm.label.windows.resume.entry",
                target: windows_resume_run_entry(&context.plan.binding),
                detail_key: Some(if evidence_matches {
                    "journal.cli.setup.clean.confirm.detail.clear.if.present"
                } else {
                    "journal.cli.setup.clean.confirm.reason.service.step.skipped"
                }),
            });
            if let Some(task_xml) = service_path {
                let (marker, detail_key) = match fs::symlink_metadata(&task_xml) {
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                        (PreviewMarker::Absent, None)
                    }
                    Err(_) => (
                        PreviewMarker::Keep,
                        Some(if evidence_matches {
                            "journal.cli.setup.clean.confirm.reason.unverified"
                        } else {
                            "journal.cli.setup.clean.confirm.reason.mismatch"
                        }),
                    ),
                    Ok(_) if !evidence_matches => (
                        PreviewMarker::Keep,
                        Some("journal.cli.setup.clean.confirm.reason.mismatch"),
                    ),
                    Ok(_) => match decision_reason_key(cleanup_decision(
                        context,
                        &task_xml,
                        CleanupTargetKind::PerInstall,
                        false,
                    )) {
                        Some(reason) => (PreviewMarker::Keep, Some(reason)),
                        None => (PreviewMarker::Remove, None),
                    },
                };
                rows.push(PreviewRow {
                    marker,
                    label_key: "journal.cli.setup.clean.confirm.label.windows.task.xml",
                    target: task_xml.display().to_string(),
                    detail_key,
                });
                if let Some((after_update, resume_script)) =
                    windows_service_companion_paths(&task_xml, &context.plan.binding)
                {
                    for (label_key, path) in [
                        (
                            "journal.cli.setup.clean.confirm.label.windows.update.receipt",
                            after_update,
                        ),
                        (
                            "journal.cli.setup.clean.confirm.label.windows.resume.script",
                            resume_script,
                        ),
                    ] {
                        let (marker, detail_key) = match fs::symlink_metadata(&path) {
                            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
                            Err(_) => (
                                PreviewMarker::Keep,
                                Some(if evidence_matches {
                                    "journal.cli.setup.clean.confirm.reason.unverified"
                                } else {
                                    "journal.cli.setup.clean.confirm.reason.service.step.skipped"
                                }),
                            ),
                            Ok(_) if !evidence_matches => (
                                PreviewMarker::Keep,
                                Some("journal.cli.setup.clean.confirm.reason.service.step.skipped"),
                            ),
                            Ok(_) => match decision_reason_key(cleanup_decision(
                                context,
                                &path,
                                CleanupTargetKind::PerInstall,
                                false,
                            )) {
                                Some(reason) => (PreviewMarker::Keep, Some(reason)),
                                None => (PreviewMarker::Remove, None),
                            },
                        };
                        rows.push(PreviewRow {
                            marker,
                            label_key,
                            target: path.display().to_string(),
                            detail_key,
                        });
                    }
                }
            }
            if let Some(state_directory) = windows_app_state_dir {
                for entry in windows_app_state_entries(state_directory) {
                    let (marker, detail_key) = match fs::symlink_metadata(&entry.path) {
                        Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
                        Err(_) => (
                            PreviewMarker::Keep,
                            Some(if evidence_matches {
                                "journal.cli.setup.clean.confirm.reason.unverified"
                            } else {
                                "journal.cli.setup.clean.confirm.reason.service.step.skipped"
                            }),
                        ),
                        Ok(_) if !evidence_matches => (
                            PreviewMarker::Keep,
                            Some("journal.cli.setup.clean.confirm.reason.service.step.skipped"),
                        ),
                        Ok(metadata) => {
                            if let Some(reason) = decision_reason_key(cleanup_decision(
                                context,
                                &entry.path,
                                CleanupTargetKind::Shared,
                                context.plan.remove_owner_config,
                            )) {
                                (PreviewMarker::Keep, Some(reason))
                            } else if entry.kind == WindowsAppStateKind::Directory
                                && (metadata.file_type().is_symlink() || !metadata.is_dir())
                            {
                                (
                                    PreviewMarker::Keep,
                                    Some("journal.cli.setup.clean.confirm.reason.not.folder"),
                                )
                            } else {
                                (PreviewMarker::Remove, None)
                            }
                        }
                    };
                    rows.push(PreviewRow {
                        marker,
                        label_key: entry.label_key,
                        target: entry.path.display().to_string(),
                        detail_key,
                    });
                }
            }
        }
        PlatformTag::Android => {}
    }
}

fn preview_wrapper_rows(context: &CleanUninstallContext<'_>, rows: &mut Vec<PreviewRow>) {
    let wrappers = wrapper_paths(&context.home_dir);
    let evidence_matches = artifact_evidence_matches_plan(context);
    let (solstone_marker, solstone_detail, solstone_visible_on_windows, legacy_blocked_reason) =
        if !evidence_matches {
            let exists = present(&wrappers.solstone);
            (
                if exists {
                    PreviewMarker::Keep
                } else {
                    PreviewMarker::Absent
                },
                exists.then_some("journal.cli.setup.clean.confirm.reason.mismatch"),
                exists,
                Some("journal.cli.setup.clean.confirm.reason.launcher.step.skipped"),
            )
        } else if matches!(
            &context.artifact_evidence,
            ArtifactBindingEvidence::Guarded(_)
        ) {
            match inspect_guarded_solstone_launcher(&wrappers.solstone, &context.plan.binding) {
                Err(_) => (
                    PreviewMarker::Keep,
                    Some("journal.cli.setup.clean.confirm.reason.unverified"),
                    true,
                    Some("journal.cli.setup.clean.confirm.reason.launcher.step.skipped"),
                ),
                Ok(GuardedLauncherState::Absent) => (PreviewMarker::Absent, None, false, None),
                Ok(GuardedLauncherState::Mismatch) => (
                    PreviewMarker::Keep,
                    Some("journal.cli.setup.clean.confirm.reason.launcher.other"),
                    true,
                    Some("journal.cli.setup.clean.confirm.reason.launcher.step.skipped"),
                ),
                Ok(GuardedLauncherState::Matches) => match decision_reason_key(cleanup_decision(
                    context,
                    &wrappers.solstone,
                    CleanupTargetKind::PerInstall,
                    false,
                )) {
                    Some(reason) => (PreviewMarker::Keep, Some(reason), true, None),
                    None => (PreviewMarker::Remove, None, true, None),
                },
            }
        } else {
            #[cfg(unix)]
            {
                match crate::wrapper::check_alias(&wrapper_environment(context), "solstone") {
                    Ok((AliasState::Absent, _)) => (PreviewMarker::Absent, None, false, None),
                    Ok((AliasState::Owned, _)) => match decision_reason_key(cleanup_decision(
                        context,
                        &wrappers.solstone,
                        CleanupTargetKind::PerInstall,
                        false,
                    )) {
                        Some(reason) => (PreviewMarker::Keep, Some(reason), true, None),
                        None => (PreviewMarker::Remove, None, true, None),
                    },
                    Ok((AliasState::Worktree, _)) => {
                        let exists = present(&wrappers.solstone);
                        (
                            if exists {
                                PreviewMarker::Keep
                            } else {
                                PreviewMarker::Absent
                            },
                            exists.then_some("journal.cli.setup.clean.confirm.reason.worktree"),
                            exists,
                            Some("journal.cli.setup.clean.confirm.reason.launcher.step.skipped"),
                        )
                    }
                    Ok((AliasState::Foreign | AliasState::CrossRepo | AliasState::Dangling, _))
                    | Err(_) => {
                        let exists = present(&wrappers.solstone);
                        (
                            if exists {
                                PreviewMarker::Keep
                            } else {
                                PreviewMarker::Absent
                            },
                            exists
                                .then_some("journal.cli.setup.clean.confirm.reason.launcher.other"),
                            exists,
                            Some("journal.cli.setup.clean.confirm.reason.launcher.step.skipped"),
                        )
                    }
                }
            }
            #[cfg(not(unix))]
            {
                let exists = present(&wrappers.solstone);
                if context.protected_journals.overlaps(&wrappers.solstone) {
                    (
                        if exists {
                            PreviewMarker::Keep
                        } else {
                            PreviewMarker::Absent
                        },
                        exists.then_some("journal.cli.setup.clean.confirm.reason.journal"),
                        exists,
                        None,
                    )
                } else if exists {
                    (
                        PreviewMarker::Keep,
                        Some("journal.cli.setup.clean.confirm.reason.launcher.other"),
                        true,
                        Some("journal.cli.setup.clean.confirm.reason.launcher.step.skipped"),
                    )
                } else {
                    (PreviewMarker::Absent, None, false, None)
                }
            }
        };

    if matches!(context.platform, PlatformTag::Linux | PlatformTag::Macos)
        || solstone_visible_on_windows
    {
        rows.push(PreviewRow {
            marker: solstone_marker,
            label_key: "journal.cli.setup.clean.confirm.label.launcher",
            target: wrappers.solstone.display().to_string(),
            detail_key: solstone_detail,
        });
    }
    if recognized_legacy_journal(context) && present(&wrappers.legacy_journal) {
        let (marker, detail_key) = if let Some(reason) = legacy_blocked_reason {
            (PreviewMarker::Keep, Some(reason))
        } else {
            match decision_reason_key(cleanup_decision(
                context,
                &wrappers.legacy_journal,
                CleanupTargetKind::PerInstall,
                false,
            )) {
                Some(reason) => (PreviewMarker::Keep, Some(reason)),
                None => (PreviewMarker::Remove, None),
            }
        };
        rows.push(PreviewRow {
            marker,
            label_key: "journal.cli.setup.clean.confirm.label.launcher.older",
            target: wrappers.legacy_journal.display().to_string(),
            detail_key,
        });
    }
}

fn preview_config_and_skills_state_rows(
    context: &CleanUninstallContext<'_>,
    rows: &mut Vec<PreviewRow>,
) {
    let (config_marker, config_detail) = if !present(&context.config_path) {
        (PreviewMarker::Absent, None)
    } else {
        match decision_reason_key(cleanup_decision(
            context,
            &context.config_path,
            CleanupTargetKind::Shared,
            context.plan.remove_owner_config,
        )) {
            Some(reason) => (PreviewMarker::Keep, Some(reason)),
            None => (PreviewMarker::Remove, None),
        }
    };
    rows.push(PreviewRow {
        marker: config_marker,
        label_key: "journal.cli.setup.clean.confirm.label.config",
        target: context.config_path.display().to_string(),
        detail_key: config_detail,
    });
    let [state_path, lock_path] = user_skills_state_paths(&context.home_dir);
    for (label_key, path) in [
        (
            "journal.cli.setup.clean.confirm.label.skills.state",
            state_path,
        ),
        (
            "journal.cli.setup.clean.confirm.label.skills.lock",
            lock_path,
        ),
    ] {
        let (marker, detail_key) = match fs::symlink_metadata(&path) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(_) => (
                PreviewMarker::Keep,
                Some("journal.cli.setup.clean.confirm.reason.unverified"),
            ),
            Ok(metadata) if metadata.file_type().is_dir() => (
                PreviewMarker::Keep,
                Some("journal.cli.setup.clean.confirm.reason.not.file"),
            ),
            Ok(_) => match decision_reason_key(cleanup_decision(
                context,
                &path,
                CleanupTargetKind::Shared,
                context.plan.remove_owner_config,
            )) {
                Some(reason) => (PreviewMarker::Keep, Some(reason)),
                None => (PreviewMarker::Remove, None),
            },
        };
        rows.push(PreviewRow {
            marker,
            label_key,
            target: path.display().to_string(),
            detail_key,
        });
    }
}

fn preview_shared_directory_row(
    context: &CleanUninstallContext<'_>,
    label_key: &'static str,
    path: &Path,
    rows: &mut Vec<PreviewRow>,
) {
    if !present(path) {
        return;
    }
    let (marker, detail_key) = if let Some(reason) = decision_reason_key(cleanup_decision(
        context,
        path,
        CleanupTargetKind::Shared,
        context.plan.remove_owner_config,
    )) {
        (PreviewMarker::Keep, Some(reason))
    } else {
        match fs::symlink_metadata(path) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return,
            Err(_) => (
                PreviewMarker::Keep,
                Some("journal.cli.setup.clean.confirm.reason.unverified"),
            ),
            Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_dir() => (
                PreviewMarker::Keep,
                Some("journal.cli.setup.clean.confirm.reason.not.folder"),
            ),
            Ok(_) => (PreviewMarker::Remove, None),
        }
    };
    rows.push(PreviewRow {
        marker,
        label_key,
        target: path.display().to_string(),
        detail_key,
    });
}

fn preview_user_skill_row(
    context: &CleanUninstallContext<'_>,
    path: &Path,
    rows: &mut Vec<PreviewRow>,
) {
    let (marker, detail_key) = match fs::symlink_metadata(path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return,
        Err(_) => (
            PreviewMarker::Keep,
            Some("journal.cli.setup.clean.confirm.reason.unverified"),
        ),
        Ok(metadata) if metadata.file_type().is_dir() => {
            if let Some(reason) = decision_reason_key(cleanup_decision(
                context,
                path,
                CleanupTargetKind::Shared,
                context.plan.remove_owner_config,
            )) {
                (PreviewMarker::Keep, Some(reason))
            } else {
                match solstone_core_skill_state::user_skill_copy_matches(
                    &context.bundled_user_skill,
                    path,
                ) {
                    Ok(true) => (PreviewMarker::Remove, None),
                    Ok(false) => (
                        PreviewMarker::Keep,
                        Some("journal.cli.setup.clean.confirm.reason.skill.modified"),
                    ),
                    Err(_) => (
                        PreviewMarker::Keep,
                        Some("journal.cli.setup.clean.confirm.reason.unverified"),
                    ),
                }
            }
        }
        Ok(metadata) if metadata.file_type().is_symlink() => match fs::read_link(path) {
            Err(_) => (
                PreviewMarker::Keep,
                Some("journal.cli.setup.clean.confirm.reason.unverified"),
            ),
            Ok(target) => {
                let resolved = if target.is_absolute() {
                    target
                } else {
                    path.parent().unwrap_or_else(|| Path::new(".")).join(target)
                };
                if !same_protected_place(
                    &resolved,
                    &context.bundled_user_skill,
                    context.platform == PlatformTag::Windows,
                ) {
                    (
                        PreviewMarker::Keep,
                        Some("journal.cli.setup.clean.confirm.reason.skill.other"),
                    )
                } else {
                    match decision_reason_key(cleanup_decision(
                        context,
                        path,
                        CleanupTargetKind::PerInstall,
                        false,
                    )) {
                        Some(reason) => (PreviewMarker::Keep, Some(reason)),
                        None => (PreviewMarker::Remove, None),
                    }
                }
            }
        },
        Ok(_) => (
            PreviewMarker::Keep,
            Some("journal.cli.setup.clean.confirm.reason.skill.other"),
        ),
    };
    rows.push(PreviewRow {
        marker,
        label_key: "journal.cli.setup.clean.confirm.label.agent.skill",
        target: path.display().to_string(),
        detail_key,
    });
}

fn clean_uninstall_confirmation_lines_with(
    context: &CleanUninstallContext<'_>,
    locale: &str,
    service: Result<Option<PathBuf>, IdentityError>,
    windows_app_state_dir: Option<&Path>,
) -> Vec<String> {
    let service_path = match service {
        Ok(path) => path,
        Err(error) => {
            return vec![solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.setup.clean.confirm.service.unavailable",
                [("indent", &"  "), ("error", &error.render(locale))],
            )];
        }
    };

    let mut rows = Vec::new();
    preview_service_rows(
        context,
        locale,
        service_path,
        windows_app_state_dir,
        &mut rows,
    );
    preview_wrapper_rows(context, &mut rows);
    preview_config_and_skills_state_rows(context, &mut rows);

    let (manifest_marker, manifest_detail) = if present(&context.manifest_path) {
        (
            PreviewMarker::Keep,
            Some("journal.cli.setup.clean.confirm.reason.journal"),
        )
    } else {
        (PreviewMarker::Absent, None)
    };
    rows.push(PreviewRow {
        marker: manifest_marker,
        label_key: "journal.cli.setup.clean.confirm.label.setup.state",
        target: context.manifest_path.display().to_string(),
        detail_key: manifest_detail,
    });

    if context.platform == PlatformTag::Linux {
        let rclone = linux_rclone_cache_path(&context.home_dir);
        preview_shared_directory_row(
            context,
            "journal.cli.setup.clean.confirm.label.rclone.cache",
            &rclone,
            &mut rows,
        );
    }

    let package_receipt = crate::package_install_receipt_path(&context.home_dir);
    if present(&package_receipt) {
        let (marker, detail_key) = match decision_reason_key(cleanup_decision(
            context,
            &package_receipt,
            CleanupTargetKind::Shared,
            context.plan.remove_owner_config,
        )) {
            Some(reason) => (PreviewMarker::Keep, Some(reason)),
            None => (PreviewMarker::Remove, None),
        };
        rows.push(PreviewRow {
            marker,
            label_key: "journal.cli.setup.clean.confirm.label.package.receipt",
            target: package_receipt.display().to_string(),
            detail_key,
        });
    }

    let backup_dir = setup_backups_path(context);
    preview_shared_directory_row(
        context,
        "journal.cli.setup.clean.confirm.label.setup.backups",
        &backup_dir,
        &mut rows,
    );

    for skill_path in user_skill_paths(&context.home_dir) {
        preview_user_skill_row(context, &skill_path, &mut rows);
    }

    for path in &context.recognition_dirs {
        preview_shared_directory_row(
            context,
            "journal.cli.setup.clean.confirm.label.recognition.files",
            path,
            &mut rows,
        );
    }

    let remove_word = solstone_core_cli_copy::render_for(
        locale,
        "journal.cli.setup.clean.confirm.marker.remove",
        &[],
    );
    let keep_word = solstone_core_cli_copy::render_for(
        locale,
        "journal.cli.setup.clean.confirm.marker.keep",
        &[],
    );
    let absent_word = solstone_core_cli_copy::render_for(
        locale,
        "journal.cli.setup.clean.confirm.marker.absent",
        &[],
    );
    let remove_badge = format!("[{remove_word}]");
    let keep_badge = format!("[{keep_word}]");
    let absent_badge = format!("[{absent_word}]");
    let badge_width = [
        remove_badge.chars().count(),
        keep_badge.chars().count(),
        absent_badge.chars().count(),
    ]
    .into_iter()
    .max()
    .unwrap_or(0);
    let pad_badge = |badge: &str| {
        let padding = badge_width.saturating_sub(badge.chars().count());
        format!("{badge}{}", " ".repeat(padding))
    };
    let remove_marker = pad_badge(&remove_badge);
    let keep_marker = pad_badge(&keep_badge);
    let absent_marker = pad_badge(&absent_badge);

    let has_removals = rows.iter().any(|row| row.marker == PreviewMarker::Remove);
    let mut lines = if has_removals {
        vec![
            solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.setup.clean.confirm.header.remove",
                [("remove_marker", &remove_word), ("keep_marker", &keep_word)],
            ),
            solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.setup.clean.confirm.note.remove",
                &[],
            ),
            String::new(),
        ]
    } else {
        vec![
            solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.setup.clean.confirm.header.none",
                [("keep_marker", &keep_word)],
            ),
            solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.setup.clean.confirm.note.none",
                &[],
            ),
            String::new(),
        ]
    };

    for row in rows {
        let marker = match row.marker {
            PreviewMarker::Remove => remove_marker.as_str(),
            PreviewMarker::Keep => keep_marker.as_str(),
            PreviewMarker::Absent => absent_marker.as_str(),
        };
        let label = solstone_core_cli_copy::render_for(locale, row.label_key, &[]);
        if let Some(detail_key) = row.detail_key {
            let detail = solstone_core_cli_copy::render_for(locale, detail_key, &[]);
            lines.push(solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.setup.clean.confirm.row.detail",
                [
                    ("indent", &"  "),
                    ("marker", &marker),
                    ("label", &label),
                    ("target", &row.target),
                    ("detail", &detail),
                ],
            ));
        } else {
            lines.push(solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.setup.clean.confirm.row",
                [
                    ("indent", &"  "),
                    ("marker", &marker),
                    ("label", &label),
                    ("target", &row.target),
                ],
            ));
        }
    }

    lines.extend([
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
    ]);
    if context.platform == PlatformTag::Macos {
        lines.extend([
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
        ]);
    }
    if matches!(context.platform, PlatformTag::Linux | PlatformTag::Macos) {
        lines.push(solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.setup.clean.confirm.keep.python",
            [("indent", &"  ")],
        ));
    }
    lines.push(String::new());
    lines
}

/// Owner-facing inventory shown before destructive confirmation.
#[must_use]
pub fn clean_uninstall_confirmation_lines(context: &CleanUninstallContext<'_>) -> Vec<String> {
    let windows_app_state_dir = windows_app_state_directory();
    clean_uninstall_confirmation_lines_with(
        context,
        solstone_core_cli_copy::cli_locale(),
        service_artifact_path(&context.home_dir),
        windows_app_state_dir.as_deref(),
    )
}

fn clean_uninstall_has_managed_paths_with(
    context: &CleanUninstallContext<'_>,
    service: Result<Option<PathBuf>, IdentityError>,
    windows_app_state_dir: Option<&Path>,
) -> bool {
    let wrappers = wrapper_paths(&context.home_dir);
    let service = match service {
        Ok(service) => service,
        Err(_) => return true, // Run must report this failure rather than claim nothing needs removal.
    };
    let policy = |path: &Path, kind, last| {
        cleanup_decision(context, path, kind, last) == CleanupTargetDecision::Remove
    };
    let windows_managed = if context.platform == PlatformTag::Windows {
        let Some(task_xml) = service.as_deref() else {
            return true;
        };
        let Some((after_update, resume_script)) =
            windows_service_companion_paths(task_xml, &context.plan.binding)
        else {
            return true;
        };
        let per_install = [&after_update, &resume_script]
            .iter()
            .any(|path| present(path) && policy(path, CleanupTargetKind::PerInstall, false));
        let shared =
            windows_app_state_dir.is_some_and(|dir| has_removable_windows_app_state(dir, context));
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
            && user_skills_state_paths(&context.home_dir)
                .iter()
                .any(|path| present(path) && policy(path, CleanupTargetKind::Shared, true)))
        || (context.platform == PlatformTag::Linux && {
            let path = linux_rclone_cache_path(&context.home_dir);
            present(&path) && policy(&path, CleanupTargetKind::Shared, true)
        })
        || {
            let path = crate::package_install_receipt_path(&context.home_dir);
            present(&path) && policy(&path, CleanupTargetKind::Shared, true)
        }
        || {
            let path = setup_backups_path(context);
            present(&path) && policy(&path, CleanupTargetKind::Shared, true)
        }
        || user_skill_paths(&context.home_dir)
            .iter()
            .any(|path| present(path) && policy(path, CleanupTargetKind::PerInstall, false))
        || has_removable_recognition_dir(context)
        || windows_managed
}

fn has_removable_recognition_dir(context: &CleanUninstallContext<'_>) -> bool {
    context.recognition_dirs.iter().any(|path| {
        fs::symlink_metadata(path).is_ok_and(|metadata| metadata.is_dir())
            && cleanup_decision(
                context,
                path,
                CleanupTargetKind::Shared,
                context.plan.remove_owner_config,
            ) == CleanupTargetDecision::Remove
    })
}

#[must_use]
pub fn clean_uninstall_has_managed_paths(context: &CleanUninstallContext<'_>) -> bool {
    let windows_app_state_dir = windows_app_state_directory();
    clean_uninstall_has_managed_paths_with(
        context,
        service_artifact_path(&context.home_dir),
        windows_app_state_dir.as_deref(),
    )
}

fn has_removable_windows_app_state(
    state_directory: &Path,
    context: &CleanUninstallContext<'_>,
) -> bool {
    windows_app_state_entries(state_directory)
        .iter()
        .any(|entry| {
            present(&entry.path)
                && cleanup_decision(
                    context,
                    &entry.path,
                    CleanupTargetKind::Shared,
                    context.plan.remove_owner_config,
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
    let (timer, update_service) = linux_update_unit_paths(&context.home_dir);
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
        let _ = fs::remove_file(update_service);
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
        let solstone_state =
            match inspect_guarded_solstone_launcher(&paths.0, &context.plan.binding) {
                Ok(state) => state,
                Err(error) => {
                    return result(
                        "wrapper",
                        CleanUninstallState::Failed,
                        Some(paths.0.clone()),
                        Some(error.to_string()),
                    );
                }
            };
        if solstone_state == GuardedLauncherState::Mismatch {
            return result(
                "wrapper",
                CleanUninstallState::Skipped,
                Some(paths.0.clone()),
                Some(solstone_core_cli_copy::text(
                    "journal.cli.setup.clean.reason.wrapper.guard.mismatch",
                )),
            );
        }
        let solstone_removable = solstone_state == GuardedLauncherState::Matches;
        let journal_present = recognized_legacy_journal(context) && present(&paths.1);
        let existed = solstone_removable || journal_present;
        let mut targets = Vec::with_capacity(2);
        if solstone_removable {
            targets.push(&paths.0);
        }
        if journal_present {
            targets.push(&paths.1);
        }
        let mut protected = None;
        for path in targets {
            let decision = cleanup_decision(context, path, CleanupTargetKind::PerInstall, false);
            if decision != CleanupTargetDecision::Remove {
                protected.get_or_insert_with(|| (path.clone(), decision));
                continue;
            }
            match fs::remove_file(path) {
                Ok(()) => {}
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => {
                    return result(
                        "wrapper",
                        CleanUninstallState::Failed,
                        Some(path.clone()),
                        Some(error.to_string()),
                    );
                }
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
    let environment = wrapper_environment(context);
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

/// Every folder gets a turn: one that won't go is no reason to leave the rest.
///
/// The service step doesn't stop the Mac journal app, or a journal started by
/// hand. Either would download these files again, so a journal that is still
/// running keeps them until the owner quits it and runs the command again.
fn remove_recognition_dirs(context: &CleanUninstallContext<'_>) -> Vec<CleanUninstallStepResult> {
    if has_removable_recognition_dir(context) && (context.journal_running)(&context.journal_path) {
        return vec![result(
            RECOGNITION_STEP,
            CleanUninstallState::Failed,
            None,
            Some(solstone_core_cli_copy::text(
                "journal.cli.setup.clean.reason.journal.running",
            )),
        )];
    }
    context
        .recognition_dirs
        .iter()
        .map(|path| remove_shared_directory(RECOGNITION_STEP, path.clone(), context))
        .collect()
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
    for path in user_skills_state_paths(&context.home_dir) {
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
    let backup_dir = setup_backups_path(context);
    let mut steps = vec![
        ("service", service_path),
        ("wrapper", Some(wrappers.solstone)),
        ("config", Some(context.config_path.clone())),
        ("manifest", Some(context.manifest_path.clone())),
        (
            "rclone",
            (context.platform == PlatformTag::Linux)
                .then(|| linux_rclone_cache_path(&context.home_dir)),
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
    steps.extend(
        context
            .recognition_dirs
            .iter()
            .map(|path| (RECOGNITION_STEP, Some(path.clone()))),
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
            linux_rclone_cache_path(&context.home_dir),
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
    let backup_dir = setup_backups_path(context);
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
    results.extend(remove_recognition_dirs(context));
    if results
        .iter()
        .any(|result| result.state == CleanUninstallState::Failed)
    {
        return outcome(
            context,
            1,
            solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.setup.clean.outcome.stopped.failed",
                &[],
            ),
            results,
            false,
        );
    }
    results.extend(macos_preserved_results(context.platform));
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
    outcome(context, 0, message, results, false)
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
            recognition_dirs: Vec::new(),
            journal_running: |_| false,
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
            recognition_dirs: Vec::new(),
            journal_running: |_| false,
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
            recognition_dirs: Vec::new(),
            journal_running: |_| false,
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
            recognition_dirs: Vec::new(),
            journal_running: |_| false,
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
            recognition_dirs: Vec::new(),
            journal_running: |_| false,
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
            recognition_dirs: Vec::new(),
            journal_running: |_| false,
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
            recognition_dirs: Vec::new(),
            journal_running: |_| false,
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
            recognition_dirs: Vec::new(),
            journal_running: |_| false,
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
            recognition_dirs: Vec::new(),
            journal_running: |_| false,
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
                recognition_dirs: Vec::new(),
                journal_running: |_| false,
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

    fn render_confirm_key(locale: &str, key: &str) -> String {
        solstone_core_cli_copy::render_for(locale, key, &[])
    }

    fn badge_prefix(locale: &str, marker_key: &str) -> String {
        format!("[{}]", render_confirm_key(locale, marker_key))
    }

    fn row_for_target<'a>(lines: &'a [String], target: &str) -> &'a str {
        lines
            .iter()
            .find(|line| line.contains(target))
            .map(String::as_str)
            .unwrap_or_else(|| panic!("missing preview row for {target:?} in {lines:#?}"))
    }

    fn assert_row_state(
        lines: &[String],
        locale: &str,
        target: &str,
        marker_key: &str,
        detail_key: Option<&str>,
    ) {
        let row = row_for_target(lines, target);
        let prefix = badge_prefix(locale, marker_key);
        assert!(
            row.trim_start().starts_with(&prefix),
            "expected badge {prefix:?} on row {row:?}"
        );
        match detail_key {
            Some(key) => {
                let suffix = format!("({})", render_confirm_key(locale, key));
                assert!(
                    row.ends_with(&suffix),
                    "expected detail suffix {suffix:?} on row {row:?}"
                );
            }
            None => {
                assert!(
                    !row.ends_with(')'),
                    "expected no parenthetical detail on row {row:?}"
                );
            }
        }
    }

    fn preview_header_remove(locale: &str) -> String {
        let remove = render_confirm_key(locale, "journal.cli.setup.clean.confirm.marker.remove");
        let keep = render_confirm_key(locale, "journal.cli.setup.clean.confirm.marker.keep");
        solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.setup.clean.confirm.header.remove",
            [("remove_marker", &remove), ("keep_marker", &keep)],
        )
    }

    fn preview_header_none(locale: &str) -> String {
        let keep = render_confirm_key(locale, "journal.cli.setup.clean.confirm.marker.keep");
        solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.setup.clean.confirm.header.none",
            [("keep_marker", &keep)],
        )
    }

    fn guarded_wrapper_body(
        command: WrapperCommand,
        binding: &InstallationBinding,
        sol_bin: &Path,
        version: u8,
    ) -> String {
        let journal = binding.journal_token.to_path_buf();
        let guard = GuardFields::from_binding(binding);
        crate::wrapper::render_wrapper_version(command, &journal, sol_bin, Some(&guard), version)
            .expect("render guarded wrapper")
    }

    fn make_skill_tree(dir: &Path, body: &str) {
        fs::create_dir_all(dir).unwrap();
        fs::write(dir.join("SKILL.md"), body).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn confirmation_preview_matches_linux_single_install_effects_and_omits_macos_footer() {
        let root = root("linux-preview-parity");
        let home = root.join("home");
        let installed = plan();
        let guard = GuardFields::from_binding(&installed.binding);

        let service_path = home.join(".config/systemd/user/solstone.service");
        let (timer_path, update_service_path) = linux_update_unit_paths(&home);
        fs::create_dir_all(service_path.parent().unwrap()).unwrap();
        fs::write(&service_path, "[Unit]\n").unwrap();
        fs::write(&timer_path, "[Timer]\n").unwrap();
        fs::write(&update_service_path, "[Service]\n").unwrap();

        let wrappers = wrapper_paths(&home);
        fs::create_dir_all(wrappers.solstone.parent().unwrap()).unwrap();
        let older_solstone_bin = root.join("older-release/bin/solstone");
        let older_journal_bin = root.join("older-release/bin/journal");
        fs::write(
            &wrappers.solstone,
            guarded_wrapper_body(
                WrapperCommand::Solstone,
                &installed.binding,
                &older_solstone_bin,
                9,
            ),
        )
        .unwrap();
        fs::write(
            &wrappers.legacy_journal,
            guarded_wrapper_body(
                WrapperCommand::LegacyJournal,
                &installed.binding,
                &older_journal_bin,
                8,
            ),
        )
        .unwrap();

        let config = config_path(&home);
        fs::create_dir_all(config.parent().unwrap()).unwrap();
        fs::write(&config, "journal = \"/journal\"\n").unwrap();
        let [skills_state, skills_lock] = user_skills_state_paths(&home);
        let skills_state_target = root.join("skills-state-target.json");
        fs::write(&skills_state_target, "{}\n").unwrap();
        std::os::unix::fs::symlink(&skills_state_target, &skills_state).unwrap();
        fs::create_dir_all(&skills_lock).unwrap();

        let journal_dir = root.join("journal");
        let manifest = manifest_path(&journal_dir);
        fs::create_dir_all(manifest.parent().unwrap()).unwrap();
        fs::write(&manifest, "{}\n").unwrap();

        let rclone = linux_rclone_cache_path(&home);
        fs::create_dir_all(&rclone).unwrap();
        fs::write(rclone.join("rclone"), "bin").unwrap();

        let receipt = crate::package_install_receipt_path(&home);
        fs::create_dir_all(receipt.parent().unwrap()).unwrap();
        fs::write(&receipt, "deb\n").unwrap();

        let backups = home.join(".local/share/solstone/setup-backups");
        fs::create_dir_all(&backups).unwrap();
        fs::write(backups.join("solstone.bak"), "old").unwrap();

        let bundled = root.join("bundled/solstone");
        make_skill_tree(&bundled, "bundled skill\n");
        let foreign_skill_target = root.join("foreign-skill");
        make_skill_tree(&foreign_skill_target, "foreign skill\n");
        let [claude_skill, codex_skill, gemini_skill, agents_skill] = user_skill_paths(&home);
        fs::create_dir_all(claude_skill.parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(&bundled, &claude_skill).unwrap();
        make_skill_tree(&codex_skill, "bundled skill\n");
        make_skill_tree(&gemini_skill, "different skill\n");
        fs::create_dir_all(agents_skill.parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(&foreign_skill_target, &agents_skill).unwrap();

        let calls = Rc::new(RefCell::new(Vec::new()));
        let mut runner = UpdateSwitchRunner(calls.clone(), 1);
        let mut confirm = || true;
        let mut context = CleanUninstallContext {
            journal_path: journal_dir.clone(),
            home_dir: home.clone(),
            config_path: config.clone(),
            manifest_path: manifest.clone(),
            plan: installed,
            protected_journals: ProtectedJournals::new(PlatformTag::Linux),
            registry_known: true,
            platform: PlatformTag::Linux,
            bundled_user_skill: bundled,
            artifact_evidence: ArtifactBindingEvidence::Guarded(guard),
            curdir: root.join("repo"),
            executable_dir: root.join("current/bin"),
            recognition_dirs: Vec::new(),
            journal_running: |_| false,
            yes: false,
            stdin_is_tty: true,
            confirm: &mut confirm,
            runner: &mut runner,
            identity_hold: &mut |_| Ok(()),
        };

        let locale = "en-US";
        let lines = clean_uninstall_confirmation_lines_with(
            &context,
            locale,
            Ok(Some(service_path.clone())),
            None,
        );
        assert_eq!(lines[0], preview_header_remove(locale));
        assert_eq!(
            lines[1],
            render_confirm_key(locale, "journal.cli.setup.clean.confirm.note.remove")
        );

        assert_row_state(
            &lines,
            locale,
            &service_path.display().to_string(),
            "journal.cli.setup.clean.confirm.marker.remove",
            Some("journal.cli.setup.clean.confirm.detail.service.linux"),
        );
        assert_row_state(
            &lines,
            locale,
            &timer_path.display().to_string(),
            "journal.cli.setup.clean.confirm.marker.remove",
            Some("journal.cli.setup.clean.confirm.detail.updates.off"),
        );
        assert_row_state(
            &lines,
            locale,
            &update_service_path.display().to_string(),
            "journal.cli.setup.clean.confirm.marker.remove",
            None,
        );
        assert_row_state(
            &lines,
            locale,
            &wrappers.solstone.display().to_string(),
            "journal.cli.setup.clean.confirm.marker.remove",
            None,
        );
        assert_row_state(
            &lines,
            locale,
            &wrappers.legacy_journal.display().to_string(),
            "journal.cli.setup.clean.confirm.marker.remove",
            None,
        );
        assert_row_state(
            &lines,
            locale,
            &config.display().to_string(),
            "journal.cli.setup.clean.confirm.marker.remove",
            None,
        );
        assert_row_state(
            &lines,
            locale,
            &skills_state.display().to_string(),
            "journal.cli.setup.clean.confirm.marker.remove",
            None,
        );
        assert_row_state(
            &lines,
            locale,
            &skills_lock.display().to_string(),
            "journal.cli.setup.clean.confirm.marker.keep",
            Some("journal.cli.setup.clean.confirm.reason.not.file"),
        );
        assert_row_state(
            &lines,
            locale,
            &manifest.display().to_string(),
            "journal.cli.setup.clean.confirm.marker.keep",
            Some("journal.cli.setup.clean.confirm.reason.journal"),
        );
        assert_row_state(
            &lines,
            locale,
            &rclone.display().to_string(),
            "journal.cli.setup.clean.confirm.marker.remove",
            None,
        );
        assert_row_state(
            &lines,
            locale,
            &receipt.display().to_string(),
            "journal.cli.setup.clean.confirm.marker.remove",
            None,
        );
        assert_row_state(
            &lines,
            locale,
            &backups.display().to_string(),
            "journal.cli.setup.clean.confirm.marker.remove",
            None,
        );
        assert_row_state(
            &lines,
            locale,
            &claude_skill.display().to_string(),
            "journal.cli.setup.clean.confirm.marker.remove",
            None,
        );
        assert_row_state(
            &lines,
            locale,
            &codex_skill.display().to_string(),
            "journal.cli.setup.clean.confirm.marker.remove",
            None,
        );
        assert_row_state(
            &lines,
            locale,
            &gemini_skill.display().to_string(),
            "journal.cli.setup.clean.confirm.marker.keep",
            Some("journal.cli.setup.clean.confirm.reason.skill.modified"),
        );
        assert_row_state(
            &lines,
            locale,
            &agents_skill.display().to_string(),
            "journal.cli.setup.clean.confirm.marker.keep",
            Some("journal.cli.setup.clean.confirm.reason.skill.other"),
        );

        assert!(lines.contains(&solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.setup.clean.confirm.keep.journal",
            [("indent", &"  "), ("path", &journal_dir.display())],
        )));
        assert!(lines.contains(&solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.setup.clean.confirm.keep.python",
            [("indent", &"  ")],
        )));
        for macos_key in [
            "journal.cli.setup.clean.confirm.keep.macos.app",
            "journal.cli.setup.clean.confirm.keep.macos.support",
            "journal.cli.setup.clean.confirm.keep.macos.permissions",
        ] {
            let line = solstone_core_cli_copy::display_for(locale, macos_key, [("indent", &"  ")]);
            assert!(
                !lines.contains(&line),
                "Linux preview must omit macOS line {line:?}"
            );
        }

        let outcome = run_clean_uninstall(&mut context);
        assert_eq!(outcome.exit_code, 0, "{outcome:?}");
        assert_eq!(
            *calls.borrow(),
            vec![
                vec!["journal", "service", "uninstall"],
                vec!["update", "--automatic", "off"],
            ]
        );
        if cfg!(target_os = "linux") {
            assert!(
                !present(&service_path),
                "expected removed: {}",
                service_path.display()
            );
        }
        for removed in [
            &timer_path,
            &update_service_path,
            &wrappers.solstone,
            &wrappers.legacy_journal,
            &config,
            &skills_state,
            &rclone,
            &receipt,
            &backups,
            &claude_skill,
            &codex_skill,
        ] {
            assert!(!present(removed), "expected removed: {}", removed.display());
        }
        assert!(skills_lock.is_dir());
        assert!(manifest.is_file());
        assert!(gemini_skill.join("SKILL.md").is_file());
        assert!(agents_skill.is_symlink());
    }

    #[cfg(unix)]
    #[test]
    fn confirmation_preview_handles_linux_timer_switch_absent_timer_sibling_and_mismatch() {
        let locale = "en-US";

        // 1. Lone update timer does not prompt (`clean_uninstall_has_managed_paths == false`).
        {
            let root = root("linux-timer-only");
            let home = root.join("home");
            let (timer_path, update_service_path) = linux_update_unit_paths(&home);
            fs::create_dir_all(timer_path.parent().unwrap()).unwrap();
            fs::write(&timer_path, "[Timer]\n").unwrap();
            fs::write(&update_service_path, "[Service]\n").unwrap();
            let calls = Rc::new(RefCell::new(Vec::new()));
            let mut runner = UpdateSwitchRunner(calls.clone(), 0);
            let mut confirm = || true;
            let mut context = CleanUninstallContext {
                journal_path: root.join("journal"),
                home_dir: home.clone(),
                config_path: config_path(&home),
                manifest_path: manifest_path(&root.join("journal")),
                plan: plan(),
                protected_journals: ProtectedJournals::new(PlatformTag::Linux),
                registry_known: true,
                platform: PlatformTag::Linux,
                bundled_user_skill: root.join("bundled"),
                artifact_evidence: ArtifactBindingEvidence::Fresh,
                curdir: root.join("repo"),
                executable_dir: root.join("bin"),
                recognition_dirs: Vec::new(),
                journal_running: |_| false,
                yes: false,
                stdin_is_tty: true,
                confirm: &mut confirm,
                runner: &mut runner,
                identity_hold: &mut |_| Ok(()),
            };
            assert!(!clean_uninstall_has_managed_paths_with(
                &context,
                Ok(Some(home.join(".config/systemd/user/solstone.service"))),
                None,
            ));
            let outcome = run_clean_uninstall(&mut context);
            assert_eq!(outcome.exit_code, 0);
            assert!(calls.borrow().is_empty());
            assert!(timer_path.is_file());
        }

        // 2. Absent timer hides and spares solstone-update.service.
        {
            let root = root("linux-update-service-without-timer");
            let home = root.join("home");
            let (_timer_path, update_service_path) = linux_update_unit_paths(&home);
            fs::create_dir_all(update_service_path.parent().unwrap()).unwrap();
            fs::write(&update_service_path, "[Service]\n").unwrap();
            let config = config_path(&home);
            fs::create_dir_all(config.parent().unwrap()).unwrap();
            fs::write(&config, "journal = \"/journal\"\n").unwrap();
            let calls = Rc::new(RefCell::new(Vec::new()));
            let mut runner = UpdateSwitchRunner(calls.clone(), 1);
            let mut confirm = || true;
            let mut context = CleanUninstallContext {
                journal_path: root.join("journal"),
                home_dir: home.clone(),
                config_path: config,
                manifest_path: manifest_path(&root.join("journal")),
                plan: plan(),
                protected_journals: ProtectedJournals::new(PlatformTag::Linux),
                registry_known: true,
                platform: PlatformTag::Linux,
                bundled_user_skill: root.join("bundled"),
                artifact_evidence: ArtifactBindingEvidence::Fresh,
                curdir: root.join("repo"),
                executable_dir: root.join("bin"),
                recognition_dirs: Vec::new(),
                journal_running: |_| false,
                yes: true,
                stdin_is_tty: false,
                confirm: &mut confirm,
                runner: &mut runner,
                identity_hold: &mut |_| Ok(()),
            };
            let lines = clean_uninstall_confirmation_lines_with(
                &context,
                locale,
                Ok(Some(home.join(".config/systemd/user/solstone.service"))),
                None,
            );
            assert!(
                lines
                    .iter()
                    .all(|line| !line.contains("solstone-update.service")),
                "{lines:#?}"
            );
            let outcome = run_clean_uninstall(&mut context);
            assert_eq!(outcome.exit_code, 0);
            assert_eq!(
                *calls.borrow(),
                vec![vec!["journal", "service", "uninstall"]]
            );
            assert!(update_service_path.is_file());
        }

        // 3. Timer + update service with absent solstone.service and sibling install still marks both [remove].
        {
            let root = root("linux-timer-sibling-absent-service");
            let home = root.join("home");
            let service_path = home.join(".config/systemd/user/solstone.service");
            let (timer_path, update_service_path) = linux_update_unit_paths(&home);
            fs::create_dir_all(timer_path.parent().unwrap()).unwrap();
            fs::write(&timer_path, "[Timer]\n").unwrap();
            fs::write(&update_service_path, "[Service]\n").unwrap();
            let backups = home.join(".local/share/solstone/setup-backups");
            fs::create_dir_all(&backups).unwrap();
            let mut installed = plan();
            installed.remove_owner_config = false;
            let calls = Rc::new(RefCell::new(Vec::new()));
            let mut runner = UpdateSwitchRunner(calls.clone(), 0);
            let mut confirm = || true;
            let mut context = CleanUninstallContext {
                journal_path: root.join("journal"),
                home_dir: home.clone(),
                config_path: config_path(&home),
                manifest_path: manifest_path(&root.join("journal")),
                plan: installed,
                protected_journals: ProtectedJournals::new(PlatformTag::Linux),
                registry_known: true,
                platform: PlatformTag::Linux,
                bundled_user_skill: root.join("bundled"),
                artifact_evidence: ArtifactBindingEvidence::Fresh,
                curdir: root.join("repo"),
                executable_dir: root.join("bin"),
                recognition_dirs: Vec::new(),
                journal_running: |_| false,
                yes: true,
                stdin_is_tty: false,
                confirm: &mut confirm,
                runner: &mut runner,
                identity_hold: &mut |_| Ok(()),
            };
            let lines = clean_uninstall_confirmation_lines_with(
                &context,
                locale,
                Ok(Some(service_path.clone())),
                None,
            );
            assert_eq!(lines[0], preview_header_remove(locale));
            assert_row_state(
                &lines,
                locale,
                &service_path.display().to_string(),
                "journal.cli.setup.clean.confirm.marker.absent",
                Some("journal.cli.setup.clean.confirm.detail.service.check"),
            );
            assert_row_state(
                &lines,
                locale,
                &timer_path.display().to_string(),
                "journal.cli.setup.clean.confirm.marker.remove",
                Some("journal.cli.setup.clean.confirm.detail.updates.off"),
            );
            assert_row_state(
                &lines,
                locale,
                &update_service_path.display().to_string(),
                "journal.cli.setup.clean.confirm.marker.remove",
                None,
            );
            let outcome = run_clean_uninstall(&mut context);
            assert_eq!(outcome.exit_code, 0);
            assert_eq!(
                *calls.borrow(),
                vec![
                    vec!["journal", "service", "uninstall"],
                    vec!["update", "--automatic", "off"],
                ]
            );
            assert!(backups.is_dir());
        }

        // 4. Negative twin: evidence mismatch marks timer and update service [keep] and skips command + removal.
        {
            let root = root("linux-timer-mismatch");
            let home = root.join("home");
            let service_path = home.join(".config/systemd/user/solstone.service");
            let (timer_path, update_service_path) = linux_update_unit_paths(&home);
            fs::create_dir_all(timer_path.parent().unwrap()).unwrap();
            fs::write(&service_path, "[Unit]\n").unwrap();
            fs::write(&timer_path, "[Timer]\n").unwrap();
            fs::write(&update_service_path, "[Service]\n").unwrap();
            let config = config_path(&home);
            fs::create_dir_all(config.parent().unwrap()).unwrap();
            fs::write(&config, "journal = \"/journal\"\n").unwrap();
            let calls = Rc::new(RefCell::new(Vec::new()));
            let mut runner = UpdateSwitchRunner(calls.clone(), 1);
            let mut confirm = || true;
            let mut context = CleanUninstallContext {
                journal_path: root.join("journal"),
                home_dir: home.clone(),
                config_path: config,
                manifest_path: manifest_path(&root.join("journal")),
                plan: plan(),
                protected_journals: ProtectedJournals::new(PlatformTag::Linux),
                registry_known: true,
                platform: PlatformTag::Linux,
                bundled_user_skill: root.join("bundled"),
                artifact_evidence: ArtifactBindingEvidence::Foreign,
                curdir: root.join("repo"),
                executable_dir: root.join("bin"),
                recognition_dirs: Vec::new(),
                journal_running: |_| false,
                yes: true,
                stdin_is_tty: false,
                confirm: &mut confirm,
                runner: &mut runner,
                identity_hold: &mut |_| Ok(()),
            };
            let lines = clean_uninstall_confirmation_lines_with(
                &context,
                locale,
                Ok(Some(service_path.clone())),
                None,
            );
            assert_row_state(
                &lines,
                locale,
                &service_path.display().to_string(),
                "journal.cli.setup.clean.confirm.marker.keep",
                Some("journal.cli.setup.clean.confirm.reason.mismatch"),
            );
            assert_row_state(
                &lines,
                locale,
                &timer_path.display().to_string(),
                "journal.cli.setup.clean.confirm.marker.keep",
                Some("journal.cli.setup.clean.confirm.reason.service.step.skipped"),
            );
            assert_row_state(
                &lines,
                locale,
                &update_service_path.display().to_string(),
                "journal.cli.setup.clean.confirm.marker.keep",
                Some("journal.cli.setup.clean.confirm.reason.service.step.skipped"),
            );
            let outcome = run_clean_uninstall(&mut context);
            assert_eq!(outcome.exit_code, 0);
            assert!(calls.borrow().is_empty());
            assert!(service_path.is_file());
            assert!(timer_path.is_file());
            assert!(update_service_path.is_file());
        }
    }

    #[test]
    fn confirmation_preview_handles_macos_service_and_platform_footer() {
        let root = root("macos-preview");
        let home = root.join("home");
        let plist = home.join("Library/LaunchAgents/org.solpbc.solstone.plist");
        fs::create_dir_all(plist.parent().unwrap()).unwrap();
        fs::write(&plist, "<plist/>\n").unwrap();
        let rclone = linux_rclone_cache_path(&home);
        fs::create_dir_all(&rclone).unwrap();
        let (timer, update_service) = linux_update_unit_paths(&home);
        fs::create_dir_all(timer.parent().unwrap()).unwrap();
        fs::write(&timer, "[Timer]\n").unwrap();
        fs::write(&update_service, "[Service]\n").unwrap();

        let mut runner = Runner(VecDeque::new());
        let mut confirm = || true;
        let context = CleanUninstallContext {
            journal_path: root.join("journal"),
            home_dir: home.clone(),
            config_path: home.join(".config/solstone/config.toml"),
            manifest_path: root.join("journal/health/setup-state.json"),
            plan: plan(),
            protected_journals: ProtectedJournals::new(PlatformTag::Macos),
            registry_known: true,
            platform: PlatformTag::Macos,
            bundled_user_skill: root.join("bundled"),
            artifact_evidence: ArtifactBindingEvidence::Fresh,
            curdir: root.join("repo"),
            executable_dir: root.join("bin"),
            recognition_dirs: Vec::new(),
            journal_running: |_| false,
            yes: false,
            stdin_is_tty: true,
            confirm: &mut confirm,
            runner: &mut runner,
            identity_hold: &mut |_| Ok(()),
        };
        let locale = "en-US";
        let present_lines = clean_uninstall_confirmation_lines_with(
            &context,
            locale,
            Ok(Some(plist.clone())),
            None,
        );
        assert_row_state(
            &present_lines,
            locale,
            &plist.display().to_string(),
            "journal.cli.setup.clean.confirm.marker.remove",
            Some("journal.cli.setup.clean.confirm.detail.service.macos"),
        );
        assert!(present_lines.iter().all(|line| !line.contains("rclone")));
        assert!(
            present_lines
                .iter()
                .all(|line| !line.contains("solstone-update."))
        );
        for key in [
            "journal.cli.setup.clean.confirm.keep.macos.app",
            "journal.cli.setup.clean.confirm.keep.macos.support",
            "journal.cli.setup.clean.confirm.keep.macos.permissions",
            "journal.cli.setup.clean.confirm.keep.python",
        ] {
            let expected = solstone_core_cli_copy::display_for(locale, key, [("indent", &"  ")]);
            assert!(present_lines.contains(&expected), "missing {expected:?}");
        }

        fs::remove_file(&plist).unwrap();
        let absent_lines = clean_uninstall_confirmation_lines_with(
            &context,
            locale,
            Ok(Some(plist.clone())),
            None,
        );
        assert_row_state(
            &absent_lines,
            locale,
            &plist.display().to_string(),
            "journal.cli.setup.clean.confirm.marker.absent",
            Some("journal.cli.setup.clean.confirm.detail.service.check"),
        );
    }

    #[test]
    fn confirmation_preview_covers_windows_service_app_state_siblings_and_errors() {
        let root = root("windows-preview-parity");
        let home = root.join("home");
        let installed = plan();
        let namespace = installed.binding.namespace.to_string();
        let id_hex = installed.binding.id.as_hex();
        let state_dir = root.join("localappdata/solstone-journal");
        let task_xml = state_dir
            .join("journal-service")
            .join(format!("{namespace}.xml"));
        let after_update = state_dir
            .join("journal-service")
            .join(format!("{namespace}.after-update.json"));
        let resume_script = state_dir.join(format!("journal-resume-{id_hex}.vbs"));
        let app_settings = state_dir.join("journal-app.json");
        let app_icon = state_dir.join("journal-mark.ico");
        let app_webview = state_dir.join("journal-app-webview");
        let app_temp = state_dir.join("journal-app.json.tmp");
        fs::create_dir_all(task_xml.parent().unwrap()).unwrap();
        fs::write(&task_xml, "<Task/>\n").unwrap();
        fs::write(&after_update, "{}\n").unwrap();
        fs::write(&resume_script, "' resume\n").unwrap();
        fs::write(&app_settings, "{}\n").unwrap();
        fs::write(&app_icon, "ico").unwrap();
        fs::create_dir_all(&app_webview).unwrap();
        fs::write(&app_temp, "{}\n").unwrap();

        let config = home.join(".config/solstone/config.toml");
        fs::create_dir_all(config.parent().unwrap()).unwrap();
        fs::write(&config, "journal = \"x\"\n").unwrap();
        let [skills_state, _] = user_skills_state_paths(&home);
        fs::write(&skills_state, "{}\n").unwrap();
        let receipt = crate::package_install_receipt_path(&home);
        fs::create_dir_all(receipt.parent().unwrap()).unwrap();
        fs::write(&receipt, "msi\n").unwrap();
        let backups = home.join(".local/share/solstone/setup-backups");
        fs::create_dir_all(&backups).unwrap();
        let bundled = root.join("bundled/solstone");
        make_skill_tree(&bundled, "bundled skill\n");
        let [claude_skill, ..] = user_skill_paths(&home);
        make_skill_tree(&claude_skill, "bundled skill\n");
        let manifest = root.join("journal/health/setup-state.json");
        fs::create_dir_all(manifest.parent().unwrap()).unwrap();
        fs::write(&manifest, "{}\n").unwrap();

        let calls = Rc::new(RefCell::new(Vec::new()));
        let mut runner = UpdateSwitchRunner(calls.clone(), 0);
        let mut confirm = || true;
        let mut context = CleanUninstallContext {
            journal_path: root.join("journal"),
            home_dir: home.clone(),
            config_path: config.clone(),
            manifest_path: manifest.clone(),
            plan: installed.clone(),
            protected_journals: ProtectedJournals::new(PlatformTag::Windows),
            registry_known: true,
            platform: PlatformTag::Windows,
            bundled_user_skill: bundled,
            artifact_evidence: ArtifactBindingEvidence::Guarded(GuardFields::from_binding(
                &installed.binding,
            )),
            curdir: root.join("repo"),
            executable_dir: root.join("bin"),
            recognition_dirs: Vec::new(),
            journal_running: |_| false,
            yes: true,
            stdin_is_tty: false,
            confirm: &mut confirm,
            runner: &mut runner,
            identity_hold: &mut |_| Ok(()),
        };

        let locale = "en-US";
        let task_target = render_confirm_key(
            locale,
            "journal.cli.setup.clean.confirm.target.windows.task",
        );
        let resume_entry = windows_resume_run_entry(&context.plan.binding);

        assert!(clean_uninstall_has_managed_paths_with(
            &context,
            Ok(Some(task_xml.clone())),
            Some(&state_dir),
        ));
        let lines = clean_uninstall_confirmation_lines_with(
            &context,
            locale,
            Ok(Some(task_xml.clone())),
            Some(&state_dir),
        );
        assert_eq!(lines[0], preview_header_remove(locale));
        assert_row_state(
            &lines,
            locale,
            &task_target,
            "journal.cli.setup.clean.confirm.marker.remove",
            Some("journal.cli.setup.clean.confirm.detail.windows.task"),
        );
        assert_row_state(
            &lines,
            locale,
            &resume_entry,
            "journal.cli.setup.clean.confirm.marker.remove",
            Some("journal.cli.setup.clean.confirm.detail.clear.if.present"),
        );
        for path in [
            &task_xml,
            &after_update,
            &resume_script,
            &app_settings,
            &app_icon,
            &app_webview,
            &app_temp,
            &config,
            &skills_state,
            &receipt,
            &backups,
            &claude_skill,
        ] {
            assert_row_state(
                &lines,
                locale,
                &path.display().to_string(),
                "journal.cli.setup.clean.confirm.marker.remove",
                None,
            );
        }
        // Verify exact remove_app_paths order.
        let pos = |p: &Path| {
            lines
                .iter()
                .position(|line| line.contains(&p.display().to_string()))
                .unwrap()
        };
        assert!(pos(&app_settings) < pos(&app_icon));
        assert!(pos(&app_icon) < pos(&app_webview));
        assert!(pos(&app_webview) < pos(&app_temp));

        // Omit macOS footer, Unix python footer, Linux rclone, and absent Unix solstone launcher.
        assert!(
            lines
                .iter()
                .all(|line| !line.contains(".local/bin/solstone"))
        );
        assert!(
            lines
                .iter()
                .all(|line| !line.contains(".local\\bin\\solstone"))
        );
        assert!(lines.iter().all(|line| !line.contains("rclone")));
        for omitted in [
            "journal.cli.setup.clean.confirm.keep.macos.app",
            "journal.cli.setup.clean.confirm.keep.macos.support",
            "journal.cli.setup.clean.confirm.keep.macos.permissions",
            "journal.cli.setup.clean.confirm.keep.python",
        ] {
            let line = solstone_core_cli_copy::display_for(locale, omitted, [("indent", &"  ")]);
            assert!(!lines.contains(&line), "Windows preview must omit {line:?}");
        }

        // Sibling install: per-install task/resume/xml/receipt/script remain [remove]; shared items become [keep].
        context.plan.remove_owner_config = false;
        let sibling_lines = clean_uninstall_confirmation_lines_with(
            &context,
            locale,
            Ok(Some(task_xml.clone())),
            Some(&state_dir),
        );
        assert_row_state(
            &sibling_lines,
            locale,
            &task_xml.display().to_string(),
            "journal.cli.setup.clean.confirm.marker.remove",
            None,
        );
        assert_row_state(
            &sibling_lines,
            locale,
            &app_settings.display().to_string(),
            "journal.cli.setup.clean.confirm.marker.keep",
            Some("journal.cli.setup.clean.confirm.reason.other.install"),
        );
        assert_row_state(
            &sibling_lines,
            locale,
            &app_webview.display().to_string(),
            "journal.cli.setup.clean.confirm.marker.keep",
            Some("journal.cli.setup.clean.confirm.reason.other.install"),
        );

        // Unknown registry keeps shared items with reason.other.install.unknown.
        context.plan.remove_owner_config = true;
        context.registry_known = false;
        let unknown_lines = clean_uninstall_confirmation_lines_with(
            &context,
            locale,
            Ok(Some(task_xml.clone())),
            Some(&state_dir),
        );
        assert_row_state(
            &unknown_lines,
            locale,
            &app_settings.display().to_string(),
            "journal.cli.setup.clean.confirm.marker.keep",
            Some("journal.cli.setup.clean.confirm.reason.other.install.unknown"),
        );
        context.registry_known = true;

        // Protected journal covering task_xml and app_settings marks both reason.journal.
        context.protected_journals.insert(task_xml.clone());
        context.protected_journals.insert(app_settings.clone());
        let protected_lines = clean_uninstall_confirmation_lines_with(
            &context,
            locale,
            Ok(Some(task_xml.clone())),
            Some(&state_dir),
        );
        assert_row_state(
            &protected_lines,
            locale,
            &task_xml.display().to_string(),
            "journal.cli.setup.clean.confirm.marker.keep",
            Some("journal.cli.setup.clean.confirm.reason.journal"),
        );
        assert_row_state(
            &protected_lines,
            locale,
            &app_settings.display().to_string(),
            "journal.cli.setup.clean.confirm.marker.keep",
            Some("journal.cli.setup.clean.confirm.reason.journal"),
        );
        context.protected_journals = ProtectedJournals::new(PlatformTag::Windows);

        // Non-directory file at journal-app-webview marks reason.not.folder.
        fs::remove_dir_all(&app_webview).unwrap();
        fs::write(&app_webview, "not a dir").unwrap();
        let non_dir_lines = clean_uninstall_confirmation_lines_with(
            &context,
            locale,
            Ok(Some(task_xml.clone())),
            Some(&state_dir),
        );
        assert_row_state(
            &non_dir_lines,
            locale,
            &app_webview.display().to_string(),
            "journal.cli.setup.clean.confirm.marker.keep",
            Some("journal.cli.setup.clean.confirm.reason.not.folder"),
        );

        // Evidence mismatch + sibling install yields header.none and skips all service/app-state rows.
        context.artifact_evidence = ArtifactBindingEvidence::Foreign;
        context.plan.remove_owner_config = false;
        let mismatch_lines = clean_uninstall_confirmation_lines_with(
            &context,
            locale,
            Ok(Some(task_xml.clone())),
            Some(&state_dir),
        );
        assert_eq!(mismatch_lines[0], preview_header_none(locale));
        assert_row_state(
            &mismatch_lines,
            locale,
            &task_target,
            "journal.cli.setup.clean.confirm.marker.keep",
            Some("journal.cli.setup.clean.confirm.reason.mismatch"),
        );
        assert_row_state(
            &mismatch_lines,
            locale,
            &task_xml.display().to_string(),
            "journal.cli.setup.clean.confirm.marker.keep",
            Some("journal.cli.setup.clean.confirm.reason.mismatch"),
        );
        for skipped in [
            resume_entry.as_str(),
            &after_update.display().to_string(),
            &resume_script.display().to_string(),
            &app_settings.display().to_string(),
            &app_icon.display().to_string(),
            &app_webview.display().to_string(),
            &app_temp.display().to_string(),
        ] {
            assert_row_state(
                &mismatch_lines,
                locale,
                skipped,
                "journal.cli.setup.clean.confirm.marker.keep",
                Some("journal.cli.setup.clean.confirm.reason.service.step.skipped"),
            );
        }

        // service == Err while removable items exist returns only service.unavailable (no [remove] or header.none).
        context.artifact_evidence =
            ArtifactBindingEvidence::Guarded(GuardFields::from_binding(&installed.binding));
        context.plan.remove_owner_config = true;
        let err_lines = clean_uninstall_confirmation_lines_with(
            &context,
            locale,
            Err(IdentityError::InvalidInput("test service path unavailable")),
            Some(&state_dir),
        );
        assert_eq!(err_lines.len(), 1, "{err_lines:#?}");
        let remove_badge = badge_prefix(locale, "journal.cli.setup.clean.confirm.marker.remove");
        assert!(err_lines.iter().all(|line| !line.contains(&remove_badge)));
        assert!(!err_lines.contains(&preview_header_remove(locale)));
        assert!(!err_lines.contains(&preview_header_none(locale)));
        assert!(err_lines[0].contains("test service path unavailable"));

        // Execution records child service uninstall and deletes directly-owned targets.
        let outcome = run_clean_uninstall(&mut context);
        assert_eq!(outcome.exit_code, 0, "{outcome:?}");
        assert_eq!(
            *calls.borrow(),
            vec![vec!["journal", "service", "uninstall"]]
        );
        assert!(!present(&config));
        assert!(!present(&skills_state));
        assert!(!present(&receipt));
        assert!(!present(&backups));
        assert!(!present(&claude_skill));
        assert!(manifest.is_file());
    }

    #[cfg(windows)]
    #[test]
    fn native_windows_public_confirmation_and_managed_paths_work_in_disposable_home() {
        let root = root("native-windows-public");
        let home = root.join("home");
        fs::create_dir_all(&home).unwrap();
        let installed = plan();
        let namespace = installed.binding.namespace.to_string();
        let id_hex = installed.binding.id.as_hex();
        let task_xml = home.join("journal-service.xml");
        let after_update = home.join(format!("{namespace}.after-update.json"));
        let resume_script = root.join(format!("journal-resume-{id_hex}.vbs"));
        fs::write(&task_xml, "<Task/>\n").unwrap();
        fs::write(&after_update, "{}\n").unwrap();
        fs::write(&resume_script, "' resume\n").unwrap();
        let config = home.join(".config/solstone/config.toml");
        fs::create_dir_all(config.parent().unwrap()).unwrap();
        fs::write(&config, "journal = \"x\"\n").unwrap();
        let manifest = root.join("journal/health/setup-state.json");
        fs::create_dir_all(manifest.parent().unwrap()).unwrap();
        fs::write(&manifest, "{}\n").unwrap();

        let wrappers = wrapper_paths(&home);
        fs::create_dir_all(wrappers.solstone.parent().unwrap()).unwrap();
        fs::write(&wrappers.solstone, "foreign launcher\n").unwrap();

        let mut runner = Runner(VecDeque::new());
        let mut confirm = || true;
        let context = CleanUninstallContext {
            journal_path: root.join("journal"),
            home_dir: home.clone(),
            config_path: config.clone(),
            manifest_path: manifest.clone(),
            plan: installed,
            protected_journals: ProtectedJournals::new(PlatformTag::Windows),
            registry_known: true,
            platform: PlatformTag::Windows,
            bundled_user_skill: root.join("bundled"),
            artifact_evidence: ArtifactBindingEvidence::Fresh,
            curdir: root.join("repo"),
            executable_dir: root.join("bin"),
            recognition_dirs: Vec::new(),
            journal_running: |_| false,
            yes: false,
            stdin_is_tty: true,
            confirm: &mut confirm,
            runner: &mut runner,
            identity_hold: &mut |_| Ok(()),
        };

        assert!(clean_uninstall_has_managed_paths(&context));
        let lines = clean_uninstall_confirmation_lines(&context);
        let locale = solstone_core_cli_copy::cli_locale();
        assert_eq!(lines[0], preview_header_remove(locale));
        assert_row_state(
            &lines,
            locale,
            &render_confirm_key(
                locale,
                "journal.cli.setup.clean.confirm.target.windows.task",
            ),
            "journal.cli.setup.clean.confirm.marker.remove",
            Some("journal.cli.setup.clean.confirm.detail.windows.task"),
        );
        assert_row_state(
            &lines,
            locale,
            &windows_resume_run_entry(&context.plan.binding),
            "journal.cli.setup.clean.confirm.marker.remove",
            Some("journal.cli.setup.clean.confirm.detail.clear.if.present"),
        );
        assert_row_state(
            &lines,
            locale,
            &task_xml.display().to_string(),
            "journal.cli.setup.clean.confirm.marker.remove",
            None,
        );
        assert_row_state(
            &lines,
            locale,
            &after_update.display().to_string(),
            "journal.cli.setup.clean.confirm.marker.remove",
            None,
        );
        assert_row_state(
            &lines,
            locale,
            &resume_script.display().to_string(),
            "journal.cli.setup.clean.confirm.marker.remove",
            None,
        );
        assert_row_state(
            &lines,
            locale,
            &wrappers.solstone.display().to_string(),
            "journal.cli.setup.clean.confirm.marker.keep",
            Some("journal.cli.setup.clean.confirm.reason.launcher.other"),
        );
        assert_row_state(
            &lines,
            locale,
            &config.display().to_string(),
            "journal.cli.setup.clean.confirm.marker.remove",
            None,
        );
        assert_row_state(
            &lines,
            locale,
            &manifest.display().to_string(),
            "journal.cli.setup.clean.confirm.marker.keep",
            Some("journal.cli.setup.clean.confirm.reason.journal"),
        );
    }

    #[test]
    fn shared_only_sibling_remainder_prompts_with_none_header_and_retains_every_item() {
        let root = root("shared-only-sibling");
        let home = root.join("home");
        // Keep service and wrapper files absent so eligibility depends solely on the
        // shared-only remainder arms in `clean_uninstall_has_managed_paths`.
        let service_path = home.join(".config/systemd/user/solstone.service");
        let wrappers = wrapper_paths(&home);

        let config = home.join(".config/solstone/config.toml");
        fs::create_dir_all(config.parent().unwrap()).unwrap();
        fs::write(&config, "journal = \"/sibling\"\n").unwrap();
        let [skills_state, _] = user_skills_state_paths(&home);
        fs::write(&skills_state, "{}\n").unwrap();
        let rclone = linux_rclone_cache_path(&home);
        fs::create_dir_all(&rclone).unwrap();
        fs::write(rclone.join("rclone"), "bin").unwrap();
        let receipt = crate::package_install_receipt_path(&home);
        fs::create_dir_all(receipt.parent().unwrap()).unwrap();
        fs::write(&receipt, "deb\n").unwrap();
        let backups = home.join(".local/share/solstone/setup-backups");
        fs::create_dir_all(&backups).unwrap();
        fs::write(backups.join("old"), "bak").unwrap();
        let bundled = root.join("bundled/solstone");
        make_skill_tree(&bundled, "bundled skill\n");
        let [claude_skill, ..] = user_skill_paths(&home);
        make_skill_tree(&claude_skill, "bundled skill\n");
        let manifest = root.join("journal/health/setup-state.json");
        fs::create_dir_all(manifest.parent().unwrap()).unwrap();
        fs::write(&manifest, "{}\n").unwrap();

        let mut installed = plan();
        installed.remove_owner_config = false;
        let mut runner = Runner(VecDeque::new());
        let mut prompted = false;
        let mut confirm = || {
            prompted = true;
            true
        };
        let mut context = CleanUninstallContext {
            journal_path: root.join("journal"),
            home_dir: home.clone(),
            config_path: config.clone(),
            manifest_path: manifest.clone(),
            plan: installed,
            protected_journals: ProtectedJournals::new(PlatformTag::Linux),
            registry_known: true,
            platform: PlatformTag::Linux,
            bundled_user_skill: bundled,
            artifact_evidence: ArtifactBindingEvidence::Foreign,
            curdir: root.join("repo"),
            executable_dir: root.join("bin"),
            recognition_dirs: Vec::new(),
            journal_running: |_| false,
            yes: false,
            stdin_is_tty: true,
            confirm: &mut confirm,
            runner: &mut runner,
            identity_hold: &mut |_| Ok(()),
        };

        assert!(!present(&service_path));
        assert!(!present(&wrappers.solstone));
        assert!(clean_uninstall_has_managed_paths_with(
            &context,
            Ok(Some(service_path.clone())),
            None,
        ));
        let locale = "en-US";
        let lines = clean_uninstall_confirmation_lines_with(
            &context,
            locale,
            Ok(Some(service_path.clone())),
            None,
        );
        assert_eq!(lines[0], preview_header_none(locale));
        assert_eq!(
            lines[1],
            render_confirm_key(locale, "journal.cli.setup.clean.confirm.note.none")
        );
        let remove_badge = badge_prefix(locale, "journal.cli.setup.clean.confirm.marker.remove");
        assert!(
            lines
                .iter()
                .skip(2)
                .all(|line| !line.contains(&remove_badge)),
            "zero rows may carry remove badge: {lines:#?}"
        );
        assert_row_state(
            &lines,
            locale,
            &service_path.display().to_string(),
            "journal.cli.setup.clean.confirm.marker.absent",
            None,
        );
        assert_row_state(
            &lines,
            locale,
            &wrappers.solstone.display().to_string(),
            "journal.cli.setup.clean.confirm.marker.absent",
            None,
        );
        for shared in [
            &config,
            &skills_state,
            &rclone,
            &receipt,
            &backups,
            &claude_skill,
        ] {
            assert_row_state(
                &lines,
                locale,
                &shared.display().to_string(),
                "journal.cli.setup.clean.confirm.marker.keep",
                Some("journal.cli.setup.clean.confirm.reason.other.install"),
            );
        }

        let outcome = run_clean_uninstall(&mut context);
        assert_eq!(outcome.exit_code, 0, "{outcome:?}");
        assert!(prompted, "shared-only remainder must still prompt");
        assert!(config.is_file());
        assert!(skills_state.is_file());
        assert!(rclone.join("rclone").is_file());
        assert!(receipt.is_file());
        assert!(backups.join("old").is_file());
        assert!(claude_skill.join("SKILL.md").is_file());
        assert!(manifest.is_file());
    }

    fn recognition_stores(root: &Path) -> Vec<PathBuf> {
        let stores = vec![
            root.join("cache/speech-packs"),
            root.join("data/components/speech-worker"),
            root.join("data/speech-packs"),
        ];
        fs::create_dir_all(stores[0].join(".fetch")).unwrap();
        fs::write(stores[0].join(".fetch/model.partial"), "half a model").unwrap();
        fs::create_dir_all(&stores[1]).unwrap();
        fs::write(stores[1].join("worker"), "program").unwrap();
        fs::create_dir_all(&stores[2]).unwrap();
        fs::write(stores[2].join("state.json"), "{}").unwrap();
        stores
    }

    /// Runs a clean uninstall with nothing left but recognition files, and
    /// returns the confirmation list beside what the run did.
    fn clean_recognition(
        root: &Path,
        stores: &[PathBuf],
        change: impl FnOnce(&mut CleanUninstallContext<'_>),
    ) -> (bool, Vec<String>, CleanUninstallOutcome) {
        let mut runner = RecordingRunner(Rc::default(), 0);
        let mut confirm = || true;
        let mut hold = |_| Ok(());
        let mut context = held_context(root, &mut runner, &mut confirm, &mut hold);
        context.recognition_dirs = stores.to_vec();
        change(&mut context);
        (
            has_removable_recognition_dir(&context),
            clean_uninstall_confirmation_lines(&context),
            run_clean_uninstall(&mut context),
        )
    }

    fn recognition_states(outcome: &CleanUninstallOutcome) -> Vec<CleanUninstallState> {
        outcome
            .results
            .iter()
            .filter(|result| result.name == RECOGNITION_STEP)
            .map(|result| result.state)
            .collect()
    }

    #[test]
    fn the_last_installation_takes_its_recognition_files_and_leaves_the_journal() {
        let root = root("recognition-last");
        let stores = recognition_stores(&root);
        let journal_config = root.join("journal/config/journal.json");
        fs::create_dir_all(journal_config.parent().unwrap()).unwrap();
        fs::write(&journal_config, r#"{"transcribe":{"language":"ar"}}"#).unwrap();

        let (removable, lines, outcome) = clean_recognition(&root, &stores, |_| {});

        assert!(removable);
        for store in &stores {
            assert_row_state(
                &lines,
                solstone_core_cli_copy::cli_locale(),
                &store.display().to_string(),
                "journal.cli.setup.clean.confirm.marker.remove",
                None,
            );
            assert!(!store.exists(), "{}", store.display());
        }
        assert_eq!(outcome.exit_code, 0, "{outcome:?}");
        assert_eq!(
            recognition_states(&outcome),
            [CleanUninstallState::Removed; 3]
        );
        assert_eq!(
            fs::read_to_string(&journal_config).unwrap(),
            r#"{"transcribe":{"language":"ar"}}"#
        );
    }

    #[test]
    fn recognition_files_stay_while_another_installation_or_the_journal_needs_them() {
        for (reason, mark) in [
            (
                "journal.cli.setup.clean.confirm.reason.other.install",
                CleanUninstallMark::AnotherInstallation,
            ),
            (
                "journal.cli.setup.clean.confirm.reason.journal",
                CleanUninstallMark::ProtectedJournal,
            ),
        ] {
            let root = root("recognition-kept");
            let stores = recognition_stores(&root);
            let journal = stores[0].join("journal");
            let (removable, lines, outcome) = clean_recognition(&root, &stores[..1], |context| {
                // Something of this installation's own to remove, so the run
                // doesn't end before it reaches the shared folder.
                let service = service_artifact_path(&context.home_dir).unwrap().unwrap();
                fs::create_dir_all(service.parent().unwrap()).unwrap();
                fs::write(service, "managed").unwrap();
                if mark == CleanUninstallMark::AnotherInstallation {
                    context.plan.remove_owner_config = false;
                } else {
                    context.protected_journals.insert(journal);
                }
            });

            assert!(!removable, "{mark:?}");
            assert_row_state(
                &lines,
                solstone_core_cli_copy::cli_locale(),
                &stores[0].display().to_string(),
                "journal.cli.setup.clean.confirm.marker.keep",
                Some(reason),
            );
            assert_eq!(outcome.exit_code, 0, "{outcome:?}");
            let kept = outcome.results.last().unwrap();
            assert_eq!(
                (kept.name, kept.state, kept.mark),
                (RECOGNITION_STEP, CleanUninstallState::Preserved, mark)
            );
            assert!(stores[0].join(".fetch/model.partial").is_file());
        }
    }

    #[test]
    fn a_journal_still_running_keeps_its_recognition_files_and_says_to_quit_it() {
        let root = root("recognition-running");
        let stores = recognition_stores(&root);
        let (_, _, outcome) = clean_recognition(&root, &stores, |context| {
            context.journal_running = |_| true;
        });
        assert_eq!(outcome.exit_code, 1);
        let step = outcome.results.last().unwrap();
        assert_eq!(step.state, CleanUninstallState::Failed);
        assert_eq!(
            step.reason.as_deref(),
            Some(
                solstone_core_cli_copy::text("journal.cli.setup.clean.reason.journal.running")
                    .as_str()
            )
        );
        assert!(stores.iter().all(|store| store.exists()));

        // With nothing of this kind to remove, a running journal is no obstacle.
        let (_, _, outcome) = clean_recognition(&root, &[], |context| {
            context.journal_running = |_| true;
        });
        assert_eq!(outcome.exit_code, 0, "{outcome:?}");
    }

    #[test]
    fn preview_flags_non_dir_shared_folders_unknown_registry_protected_roots_and_worktree() {
        let root = root("preview-edge-reasons");
        let home = root.join("home");
        let rclone = linux_rclone_cache_path(&home);
        fs::create_dir_all(rclone.parent().unwrap()).unwrap();
        fs::write(&rclone, "regular file").unwrap();

        let backups = home.join(".local/share/solstone/setup-backups");
        fs::create_dir_all(backups.parent().unwrap()).unwrap();
        #[cfg(unix)]
        {
            let target = root.join("backup-target");
            fs::create_dir_all(&target).unwrap();
            std::os::unix::fs::symlink(&target, &backups).unwrap();
        }
        #[cfg(not(unix))]
        fs::write(&backups, "regular file").unwrap();

        let [claude_skill, ..] = user_skill_paths(&home);
        fs::create_dir_all(claude_skill.parent().unwrap()).unwrap();
        fs::write(&claude_skill, "plain file skill").unwrap();

        let config = home.join(".config/solstone/config.toml");
        fs::create_dir_all(config.parent().unwrap()).unwrap();
        fs::write(&config, "journal = \"x\"\n").unwrap();

        let curdir = root.join("worktree");
        fs::create_dir_all(&curdir).unwrap();
        fs::write(curdir.join(".git"), "gitdir: /elsewhere\n").unwrap();
        let wrappers = wrapper_paths(&home);
        fs::create_dir_all(wrappers.solstone.parent().unwrap()).unwrap();
        fs::write(&wrappers.solstone, "managed").unwrap();

        let installed = plan();
        let legacy_bin = root.join("old/bin/journal");
        fs::write(
            &wrappers.legacy_journal,
            guarded_wrapper_body(
                WrapperCommand::LegacyJournal,
                &installed.binding,
                &legacy_bin,
                8,
            ),
        )
        .unwrap();

        let mut runner = Runner(VecDeque::new());
        let mut confirm = || true;
        let mut context = CleanUninstallContext {
            journal_path: root.join("journal"),
            home_dir: home.clone(),
            config_path: config.clone(),
            manifest_path: root.join("journal/health/setup-state.json"),
            plan: installed,
            protected_journals: ProtectedJournals::new(PlatformTag::Linux),
            registry_known: true,
            platform: PlatformTag::Linux,
            bundled_user_skill: root.join("bundled"),
            artifact_evidence: ArtifactBindingEvidence::Fresh,
            curdir,
            executable_dir: root.join("bin"),
            recognition_dirs: Vec::new(),
            journal_running: |_| false,
            yes: false,
            stdin_is_tty: true,
            confirm: &mut confirm,
            runner: &mut runner,
            identity_hold: &mut |_| Ok(()),
        };
        let locale = "en-US";
        let lines = clean_uninstall_confirmation_lines_with(&context, locale, Ok(None), None);
        assert_row_state(
            &lines,
            locale,
            &rclone.display().to_string(),
            "journal.cli.setup.clean.confirm.marker.keep",
            Some("journal.cli.setup.clean.confirm.reason.not.folder"),
        );
        assert_row_state(
            &lines,
            locale,
            &backups.display().to_string(),
            "journal.cli.setup.clean.confirm.marker.keep",
            Some("journal.cli.setup.clean.confirm.reason.not.folder"),
        );
        assert_row_state(
            &lines,
            locale,
            &claude_skill.display().to_string(),
            "journal.cli.setup.clean.confirm.marker.keep",
            Some("journal.cli.setup.clean.confirm.reason.skill.other"),
        );
        #[cfg(unix)]
        {
            assert_row_state(
                &lines,
                locale,
                &wrappers.solstone.display().to_string(),
                "journal.cli.setup.clean.confirm.marker.keep",
                Some("journal.cli.setup.clean.confirm.reason.worktree"),
            );
            assert_row_state(
                &lines,
                locale,
                &wrappers.legacy_journal.display().to_string(),
                "journal.cli.setup.clean.confirm.marker.keep",
                Some("journal.cli.setup.clean.confirm.reason.launcher.step.skipped"),
            );
        }

        // Unknown registry + protected journal.
        context.registry_known = false;
        context.protected_journals.insert(config.clone());
        let lines_unknown =
            clean_uninstall_confirmation_lines_with(&context, locale, Ok(None), None);
        assert_row_state(
            &lines_unknown,
            locale,
            &config.display().to_string(),
            "journal.cli.setup.clean.confirm.marker.keep",
            Some("journal.cli.setup.clean.confirm.reason.journal"),
        );
        assert_row_state(
            &lines_unknown,
            locale,
            &rclone.display().to_string(),
            "journal.cli.setup.clean.confirm.marker.keep",
            Some("journal.cli.setup.clean.confirm.reason.other.install.unknown"),
        );
    }

    #[test]
    fn unverifiable_items_mark_preview_and_halt_cleanup_with_skipped_suffix() {
        let locale = "en-US";

        // 1. Cross-platform: missing bundled_user_skill fails user-skill verification and skips remaining skills.
        {
            let root = root("unverifiable-skill-ref");
            let home = root.join("home");
            let [claude_skill, codex_skill, ..] = user_skill_paths(&home);
            make_skill_tree(&claude_skill, "bundled\n");
            make_skill_tree(&codex_skill, "bundled\n");
            let mut runner = Runner(VecDeque::new());
            let mut confirm = || true;
            let mut context = CleanUninstallContext {
                journal_path: root.join("journal"),
                home_dir: home.clone(),
                config_path: home.join(".config/solstone/config.toml"),
                manifest_path: root.join("journal/health/setup-state.json"),
                plan: plan(),
                protected_journals: ProtectedJournals::new(PlatformTag::current()),
                registry_known: true,
                platform: PlatformTag::current(),
                bundled_user_skill: root.join("missing-bundled-skill"),
                artifact_evidence: ArtifactBindingEvidence::Fresh,
                curdir: root.join("repo"),
                executable_dir: root.join("bin"),
                recognition_dirs: Vec::new(),
                journal_running: |_| false,
                yes: true,
                stdin_is_tty: false,
                confirm: &mut confirm,
                runner: &mut runner,
                identity_hold: &mut |_| Ok(()),
            };
            let lines = clean_uninstall_confirmation_lines_with(&context, locale, Ok(None), None);
            assert_row_state(
                &lines,
                locale,
                &claude_skill.display().to_string(),
                "journal.cli.setup.clean.confirm.marker.keep",
                Some("journal.cli.setup.clean.confirm.reason.unverified"),
            );
            let outcome = run_clean_uninstall(&mut context);
            assert_eq!(outcome.exit_code, 1, "{outcome:?}");
            let skill_results: Vec<_> = outcome
                .results
                .iter()
                .filter(|step| step.name == "user-skill")
                .collect();
            assert_eq!(skill_results.len(), 4);
            assert_eq!(skill_results[0].state, CleanUninstallState::Failed);
            assert!(
                skill_results[1..]
                    .iter()
                    .all(|step| step.state == CleanUninstallState::Skipped
                        && step.mark == CleanUninstallMark::NotRun)
            );
            assert!(claude_skill.is_dir());
            assert!(codex_skill.is_dir());
        }

        // 2. Unix: unreadable guarded solstone launcher fails wrapper step and skips later steps.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;

            let root = root("unverifiable-guarded-launcher");
            let home = root.join("home");
            let installed = plan();
            let guard = GuardFields::from_binding(&installed.binding);
            let wrappers = wrapper_paths(&home);
            fs::create_dir_all(wrappers.solstone.parent().unwrap()).unwrap();
            fs::write(
                &wrappers.solstone,
                guarded_wrapper_body(
                    WrapperCommand::Solstone,
                    &installed.binding,
                    &root.join("bin/solstone"),
                    9,
                ),
            )
            .unwrap();
            fs::write(
                &wrappers.legacy_journal,
                guarded_wrapper_body(
                    WrapperCommand::LegacyJournal,
                    &installed.binding,
                    &root.join("bin/journal"),
                    8,
                ),
            )
            .unwrap();
            let config = config_path(&home);
            fs::create_dir_all(config.parent().unwrap()).unwrap();
            fs::write(&config, "journal = \"/journal\"\n").unwrap();

            fs::set_permissions(&wrappers.solstone, fs::Permissions::from_mode(0o000)).unwrap();
            let unreadable = fs::read(&wrappers.solstone).is_err();
            if unreadable {
                let mut runner = Runner(VecDeque::new());
                let mut confirm = || true;
                let mut context = CleanUninstallContext {
                    journal_path: root.join("journal"),
                    home_dir: home.clone(),
                    config_path: config.clone(),
                    manifest_path: manifest_path(&root.join("journal")),
                    plan: installed,
                    protected_journals: ProtectedJournals::new(PlatformTag::Linux),
                    registry_known: true,
                    platform: PlatformTag::Linux,
                    bundled_user_skill: root.join("bundled"),
                    artifact_evidence: ArtifactBindingEvidence::Guarded(guard),
                    curdir: root.join("repo"),
                    executable_dir: root.join("bin"),
                    recognition_dirs: Vec::new(),
                    journal_running: |_| false,
                    yes: true,
                    stdin_is_tty: false,
                    confirm: &mut confirm,
                    runner: &mut runner,
                    identity_hold: &mut |_| Ok(()),
                };
                let lines =
                    clean_uninstall_confirmation_lines_with(&context, locale, Ok(None), None);
                assert_row_state(
                    &lines,
                    locale,
                    &wrappers.solstone.display().to_string(),
                    "journal.cli.setup.clean.confirm.marker.keep",
                    Some("journal.cli.setup.clean.confirm.reason.unverified"),
                );
                assert_row_state(
                    &lines,
                    locale,
                    &wrappers.legacy_journal.display().to_string(),
                    "journal.cli.setup.clean.confirm.marker.keep",
                    Some("journal.cli.setup.clean.confirm.reason.launcher.step.skipped"),
                );
                let outcome = run_clean_uninstall(&mut context);
                assert_eq!(outcome.exit_code, 1, "{outcome:?}");
                assert_eq!(outcome.results[1].name, "wrapper");
                assert_eq!(outcome.results[1].state, CleanUninstallState::Failed);
                assert!(
                    outcome.results[2..]
                        .iter()
                        .all(|step| step.state == CleanUninstallState::Skipped
                            && step.mark == CleanUninstallMark::NotRun)
                );
                assert!(config.is_file());
                assert!(wrappers.legacy_journal.is_file());
            }
            let _ = fs::set_permissions(&wrappers.solstone, fs::Permissions::from_mode(0o600));
        }
    }

    #[test]
    fn post_preview_skill_edit_and_guarded_launcher_replacement_are_spared() {
        let locale = "en-US";
        let platform = PlatformTag::current();

        // 1. Post-preview edit of a matching skill directory copy is spared at removal time.
        {
            let root = root("post-preview-skill-edit");
            let home = root.join("home");
            let bundled = root.join("bundled/solstone");
            make_skill_tree(&bundled, "bundled skill\n");
            let [claude_skill, ..] = user_skill_paths(&home);
            make_skill_tree(&claude_skill, "bundled skill\n");
            let skill_file = claude_skill.join("SKILL.md");

            let mut runner = Runner(VecDeque::new());
            let mut confirm = || {
                fs::write(&skill_file, "edited during confirmation\n").unwrap();
                true
            };
            let mut context = CleanUninstallContext {
                journal_path: root.join("journal"),
                home_dir: home.clone(),
                config_path: home.join(".config/solstone/config.toml"),
                manifest_path: root.join("journal/health/setup-state.json"),
                plan: plan(),
                protected_journals: ProtectedJournals::new(platform),
                registry_known: true,
                platform,
                bundled_user_skill: bundled,
                artifact_evidence: ArtifactBindingEvidence::Fresh,
                curdir: root.join("repo"),
                executable_dir: root.join("bin"),
                recognition_dirs: Vec::new(),
                journal_running: |_| false,
                yes: false,
                stdin_is_tty: true,
                confirm: &mut confirm,
                runner: &mut runner,
                identity_hold: &mut |_| Ok(()),
            };
            let lines = clean_uninstall_confirmation_lines_with(&context, locale, Ok(None), None);
            assert_row_state(
                &lines,
                locale,
                &claude_skill.display().to_string(),
                "journal.cli.setup.clean.confirm.marker.remove",
                None,
            );
            let outcome = run_clean_uninstall(&mut context);
            assert_eq!(outcome.exit_code, 0, "{outcome:?}");
            assert_eq!(
                fs::read_to_string(&skill_file).unwrap(),
                "edited during confirmation\n"
            );
            assert!(outcome.results.iter().any(|step| {
                step.name == "user-skill"
                    && step.path.as_deref() == Some(claude_skill.as_path())
                    && step.state == CleanUninstallState::Preserved
                    && step.mark == CleanUninstallMark::Foreign
            }));
        }

        // 2. Guarded solstone launcher replaced during confirmation is spared (plus recognized legacy journal).
        let swap_cases: &[&str] = &[
            "foreign-script",
            "non-utf8-binary",
            "unguarded-v7",
            "other-installation",
            "different-generation",
            "directory",
            #[cfg(unix)]
            "symlink-foreign",
            #[cfg(unix)]
            "symlink-to-valid-guarded",
        ];

        for &case in swap_cases {
            let root = root(&format!("guarded-swap-{case}"));
            let home = root.join("home");
            let installed = plan();
            let guard = GuardFields::from_binding(&installed.binding);
            let wrappers = wrapper_paths(&home);
            fs::create_dir_all(wrappers.solstone.parent().unwrap()).unwrap();
            let valid_solstone = guarded_wrapper_body(
                WrapperCommand::Solstone,
                &installed.binding,
                &root.join("older-release/bin/solstone"),
                9,
            );
            let valid_legacy = guarded_wrapper_body(
                WrapperCommand::LegacyJournal,
                &installed.binding,
                &root.join("older-release/bin/journal"),
                8,
            );
            fs::write(&wrappers.solstone, &valid_solstone).unwrap();
            fs::write(&wrappers.legacy_journal, &valid_legacy).unwrap();

            let solstone_path = wrappers.solstone.clone();
            let root_dir = root.to_path_buf();
            let installed_for_swap = installed.clone();
            #[cfg(unix)]
            let valid_solstone_copy = valid_solstone.clone();
            let mut runner = Runner(VecDeque::new());
            let mut confirm = || {
                fs::remove_file(&solstone_path).unwrap();
                match case {
                    "foreign-script" => {
                        fs::write(&solstone_path, "#!/bin/sh\necho owner tool\n").unwrap();
                    }
                    "non-utf8-binary" => {
                        fs::write(&solstone_path, [0xffu8, 0xfe, 0x00, 0x7f]).unwrap();
                    }
                    "unguarded-v7" => {
                        let v7 = crate::wrapper::render_wrapper_version(
                            WrapperCommand::Solstone,
                            &installed_for_swap.binding.journal_token.to_path_buf(),
                            &root_dir.join("older-release/bin/solstone"),
                            None,
                            7,
                        )
                        .unwrap();
                        fs::write(&solstone_path, v7).unwrap();
                    }
                    "other-installation" => {
                        let mut other = installed_for_swap.binding.clone();
                        other.id = solstone_core_installation_identity::InstallationId::parse(
                            "ffeeddccbbaa99887766554433221100",
                        )
                        .unwrap();
                        fs::write(
                            &solstone_path,
                            guarded_wrapper_body(
                                WrapperCommand::Solstone,
                                &other,
                                &root_dir.join("older-release/bin/solstone"),
                                9,
                            ),
                        )
                        .unwrap();
                    }
                    "different-generation" => {
                        let mut other = installed_for_swap.binding.clone();
                        other.generation =
                            solstone_core_installation_identity::Generation::new(2).unwrap();
                        fs::write(
                            &solstone_path,
                            guarded_wrapper_body(
                                WrapperCommand::Solstone,
                                &other,
                                &root_dir.join("older-release/bin/solstone"),
                                9,
                            ),
                        )
                        .unwrap();
                    }
                    "directory" => {
                        fs::create_dir_all(solstone_path.join("nested")).unwrap();
                    }
                    #[cfg(unix)]
                    "symlink-foreign" => {
                        let target = root_dir.join("foreign-target");
                        fs::write(&target, "foreign\n").unwrap();
                        std::os::unix::fs::symlink(&target, &solstone_path).unwrap();
                    }
                    #[cfg(unix)]
                    "symlink-to-valid-guarded" => {
                        let target = root_dir.join("valid-guarded-copy");
                        fs::write(&target, &valid_solstone_copy).unwrap();
                        std::os::unix::fs::symlink(&target, &solstone_path).unwrap();
                    }
                    _ => unreachable!(),
                }
                true
            };
            let mut context = CleanUninstallContext {
                journal_path: root.join("journal"),
                home_dir: home.clone(),
                config_path: home.join(".config/solstone/config.toml"),
                manifest_path: root.join("journal/health/setup-state.json"),
                plan: installed,
                protected_journals: ProtectedJournals::new(platform),
                registry_known: true,
                platform,
                bundled_user_skill: root.join("bundled"),
                artifact_evidence: ArtifactBindingEvidence::Guarded(guard),
                curdir: root.join("repo"),
                executable_dir: root.join("current/bin"),
                recognition_dirs: Vec::new(),
                journal_running: |_| false,
                yes: false,
                stdin_is_tty: true,
                confirm: &mut confirm,
                runner: &mut runner,
                identity_hold: &mut |_| Ok(()),
            };
            let lines = clean_uninstall_confirmation_lines_with(&context, locale, Ok(None), None);
            assert_row_state(
                &lines,
                locale,
                &wrappers.solstone.display().to_string(),
                "journal.cli.setup.clean.confirm.marker.remove",
                None,
            );
            assert_row_state(
                &lines,
                locale,
                &wrappers.legacy_journal.display().to_string(),
                "journal.cli.setup.clean.confirm.marker.remove",
                None,
            );

            let outcome = run_clean_uninstall(&mut context);
            assert_eq!(outcome.exit_code, 0, "{case}: {outcome:?}");
            let wrapper_step = outcome
                .results
                .iter()
                .find(|step| step.name == "wrapper")
                .unwrap();
            assert_eq!(wrapper_step.state, CleanUninstallState::Skipped, "{case}");
            assert_eq!(
                wrapper_step.reason.as_deref(),
                Some(
                    solstone_core_cli_copy::text(
                        "journal.cli.setup.clean.reason.wrapper.guard.mismatch"
                    )
                    .as_str()
                ),
                "{case}"
            );
            assert!(
                present(&wrappers.solstone),
                "{case}: replaced solstone must stay on disk"
            );
            assert_eq!(
                fs::read_to_string(&wrappers.legacy_journal).unwrap(),
                valid_legacy,
                "{case}: legacy journal must stay untouched when wrapper step skips"
            );
        }

        // 3. Absent at preview under Guarded evidence, then created as foreign during confirm -> spared.
        {
            let root = root("guarded-absent-to-foreign");
            let home = root.join("home");
            let installed = plan();
            let guard = GuardFields::from_binding(&installed.binding);
            let wrappers = wrapper_paths(&home);
            let config = home.join(".config/solstone/config.toml");
            fs::create_dir_all(config.parent().unwrap()).unwrap();
            fs::write(&config, "journal = \"x\"\n").unwrap();

            let solstone_path = wrappers.solstone.clone();
            let mut runner = Runner(VecDeque::new());
            let mut confirm = || {
                fs::create_dir_all(solstone_path.parent().unwrap()).unwrap();
                fs::write(&solstone_path, "created during confirm\n").unwrap();
                true
            };
            let mut context = CleanUninstallContext {
                journal_path: root.join("journal"),
                home_dir: home.clone(),
                config_path: config,
                manifest_path: root.join("journal/health/setup-state.json"),
                plan: installed,
                protected_journals: ProtectedJournals::new(platform),
                registry_known: true,
                platform,
                bundled_user_skill: root.join("bundled"),
                artifact_evidence: ArtifactBindingEvidence::Guarded(guard),
                curdir: root.join("repo"),
                executable_dir: root.join("bin"),
                recognition_dirs: Vec::new(),
                journal_running: |_| false,
                yes: false,
                stdin_is_tty: true,
                confirm: &mut confirm,
                runner: &mut runner,
                identity_hold: &mut |_| Ok(()),
            };
            let outcome = run_clean_uninstall(&mut context);
            assert_eq!(outcome.exit_code, 0, "{outcome:?}");
            let wrapper_step = outcome
                .results
                .iter()
                .find(|step| step.name == "wrapper")
                .unwrap();
            assert_eq!(wrapper_step.state, CleanUninstallState::Skipped);
            assert_eq!(
                fs::read_to_string(&wrappers.solstone).unwrap(),
                "created during confirm\n"
            );
        }

        // 4. Absent solstone overlapping protected_journals does not misreport Preserved and removes legacy_journal.
        {
            let root = root("guarded-absent-protected-with-legacy");
            let home = root.join("home");
            let installed = plan();
            let guard = GuardFields::from_binding(&installed.binding);
            let wrappers = wrapper_paths(&home);
            fs::create_dir_all(wrappers.legacy_journal.parent().unwrap()).unwrap();
            fs::write(
                &wrappers.legacy_journal,
                guarded_wrapper_body(
                    WrapperCommand::LegacyJournal,
                    &installed.binding,
                    &root.join("older/bin/journal"),
                    8,
                ),
            )
            .unwrap();
            let mut protected = ProtectedJournals::new(platform);
            protected.insert(wrappers.solstone.clone());
            let mut runner = Runner(VecDeque::new());
            let mut confirm = || true;
            let mut context = CleanUninstallContext {
                journal_path: root.join("journal"),
                home_dir: home.clone(),
                config_path: home.join(".config/solstone/config.toml"),
                manifest_path: root.join("journal/health/setup-state.json"),
                plan: installed,
                protected_journals: protected,
                registry_known: true,
                platform,
                bundled_user_skill: root.join("bundled"),
                artifact_evidence: ArtifactBindingEvidence::Guarded(guard),
                curdir: root.join("repo"),
                executable_dir: root.join("bin"),
                recognition_dirs: Vec::new(),
                journal_running: |_| false,
                yes: true,
                stdin_is_tty: false,
                confirm: &mut confirm,
                runner: &mut runner,
                identity_hold: &mut |_| Ok(()),
            };
            let outcome = run_clean_uninstall(&mut context);
            assert_eq!(outcome.exit_code, 0, "{outcome:?}");
            let wrapper_step = outcome
                .results
                .iter()
                .find(|step| step.name == "wrapper")
                .unwrap();
            assert_eq!(wrapper_step.state, CleanUninstallState::Removed);
            assert!(!present(&wrappers.legacy_journal));
        }

        // 5. Matching guarded solstone pointing at an older/missing binary remains removable.
        {
            let root = root("guarded-older-binary-removable");
            let home = root.join("home");
            let installed = plan();
            let guard = GuardFields::from_binding(&installed.binding);
            let wrappers = wrapper_paths(&home);
            fs::create_dir_all(wrappers.solstone.parent().unwrap()).unwrap();
            fs::write(
                &wrappers.solstone,
                guarded_wrapper_body(
                    WrapperCommand::Solstone,
                    &installed.binding,
                    &root.join("removed-old-version/bin/solstone"),
                    8,
                ),
            )
            .unwrap();
            let mut runner = Runner(VecDeque::new());
            let mut confirm = || true;
            let mut context = CleanUninstallContext {
                journal_path: root.join("journal"),
                home_dir: home.clone(),
                config_path: home.join(".config/solstone/config.toml"),
                manifest_path: root.join("journal/health/setup-state.json"),
                plan: installed,
                protected_journals: ProtectedJournals::new(platform),
                registry_known: true,
                platform,
                bundled_user_skill: root.join("bundled"),
                artifact_evidence: ArtifactBindingEvidence::Guarded(guard),
                curdir: root.join("repo"),
                executable_dir: root.join("new-version/bin"),
                recognition_dirs: Vec::new(),
                journal_running: |_| false,
                yes: true,
                stdin_is_tty: false,
                confirm: &mut confirm,
                runner: &mut runner,
                identity_hold: &mut |_| Ok(()),
            };
            let lines = clean_uninstall_confirmation_lines_with(&context, locale, Ok(None), None);
            assert_row_state(
                &lines,
                locale,
                &wrappers.solstone.display().to_string(),
                "journal.cli.setup.clean.confirm.marker.remove",
                None,
            );
            let outcome = run_clean_uninstall(&mut context);
            assert_eq!(outcome.exit_code, 0, "{outcome:?}");
            assert!(!present(&wrappers.solstone));
        }
    }

    #[test]
    fn interactive_cancel_non_tty_and_yes_preserve_statuses_and_newly_previewed_targets() {
        let root = root("cancel-nontty-yes");
        let home = root.join("home");
        let platform = PlatformTag::current();
        let config = home.join(".config/solstone/config.toml");
        fs::create_dir_all(config.parent().unwrap()).unwrap();
        fs::write(&config, "journal = \"x\"\n").unwrap();
        let [skills_state, skills_lock] = user_skills_state_paths(&home);
        fs::write(&skills_state, "{}\n").unwrap();
        fs::write(&skills_lock, "").unwrap();
        let backups = home.join(".local/share/solstone/setup-backups");
        fs::create_dir_all(&backups).unwrap();
        fs::write(backups.join("solstone.bak"), "old").unwrap();
        let bundled = root.join("bundled/solstone");
        make_skill_tree(&bundled, "skill\n");
        let [claude_skill, ..] = user_skill_paths(&home);
        make_skill_tree(&claude_skill, "skill\n");
        let rclone = linux_rclone_cache_path(&home);
        let (timer, _) = linux_update_unit_paths(&home);
        if platform == PlatformTag::Linux {
            fs::create_dir_all(&rclone).unwrap();
            fs::create_dir_all(timer.parent().unwrap()).unwrap();
            fs::write(&timer, "[Timer]\n").unwrap();
        }

        // Interactive decline -> exit 1, every newly-previewed target untouched.
        {
            let mut runner = Runner(VecDeque::new());
            let mut confirm = || false;
            let mut context = CleanUninstallContext {
                journal_path: root.join("journal"),
                home_dir: home.clone(),
                config_path: config.clone(),
                manifest_path: root.join("journal/health/setup-state.json"),
                plan: plan(),
                protected_journals: ProtectedJournals::new(platform),
                registry_known: true,
                platform,
                bundled_user_skill: bundled.clone(),
                artifact_evidence: ArtifactBindingEvidence::Fresh,
                curdir: root.join("repo"),
                executable_dir: root.join("bin"),
                recognition_dirs: Vec::new(),
                journal_running: |_| false,
                yes: false,
                stdin_is_tty: true,
                confirm: &mut confirm,
                runner: &mut runner,
                identity_hold: &mut |_| Ok(()),
            };
            let lines = clean_uninstall_confirmation_lines_with(&context, "en-US", Ok(None), None);
            assert!(
                lines
                    .iter()
                    .any(|l| l.contains(&backups.display().to_string()))
            );
            assert!(
                lines
                    .iter()
                    .any(|l| l.contains(&claude_skill.display().to_string()))
            );
            let outcome = run_clean_uninstall(&mut context);
            assert_eq!(outcome.exit_code, 1);
            assert!(config.is_file());
            assert!(skills_state.is_file());
            assert!(skills_lock.is_file());
            assert!(backups.is_dir());
            assert!(claude_skill.is_dir());
            if platform == PlatformTag::Linux {
                assert!(rclone.is_dir());
                assert!(timer.is_file());
            }
        }

        // Non-TTY without --yes -> exit 2, every target untouched.
        {
            let mut runner = Runner(VecDeque::new());
            let mut confirm = || unreachable!("non-TTY must not prompt");
            let mut context = CleanUninstallContext {
                journal_path: root.join("journal"),
                home_dir: home.clone(),
                config_path: config.clone(),
                manifest_path: root.join("journal/health/setup-state.json"),
                plan: plan(),
                protected_journals: ProtectedJournals::new(platform),
                registry_known: true,
                platform,
                bundled_user_skill: bundled.clone(),
                artifact_evidence: ArtifactBindingEvidence::Fresh,
                curdir: root.join("repo"),
                executable_dir: root.join("bin"),
                recognition_dirs: Vec::new(),
                journal_running: |_| false,
                yes: false,
                stdin_is_tty: false,
                confirm: &mut confirm,
                runner: &mut runner,
                identity_hold: &mut |_| Ok(()),
            };
            let outcome = run_clean_uninstall(&mut context);
            assert_eq!(outcome.exit_code, 2);
            assert!(config.is_file());
            assert!(backups.is_dir());
            assert!(claude_skill.is_dir());
        }

        // --yes without TTY -> exit 0, skips confirm, removes eligible targets.
        {
            let mut runner = Runner(VecDeque::new());
            let mut confirm = || unreachable!("--yes must not prompt");
            let mut context = CleanUninstallContext {
                journal_path: root.join("journal"),
                home_dir: home.clone(),
                config_path: config.clone(),
                manifest_path: root.join("journal/health/setup-state.json"),
                plan: plan(),
                protected_journals: ProtectedJournals::new(platform),
                registry_known: true,
                platform,
                bundled_user_skill: bundled,
                artifact_evidence: ArtifactBindingEvidence::Fresh,
                curdir: root.join("repo"),
                executable_dir: root.join("bin"),
                recognition_dirs: Vec::new(),
                journal_running: |_| false,
                yes: true,
                stdin_is_tty: false,
                confirm: &mut confirm,
                runner: &mut runner,
                identity_hold: &mut |_| Ok(()),
            };
            let outcome = run_clean_uninstall(&mut context);
            assert_eq!(outcome.exit_code, 0, "{outcome:?}");
            assert!(!present(&config));
            assert!(!present(&skills_state));
            assert!(!present(&skills_lock));
            assert!(!present(&backups));
            assert!(!present(&claude_skill));
            if platform == PlatformTag::Linux {
                assert!(!present(&rclone));
            }
        }
    }

    #[test]
    fn non_english_locale_confirmation_renders_cleanly_with_aligned_badges() {
        let root = root("locale-de-alignment");
        let home = root.join("home");
        let service_path = home.join(".config/systemd/user/solstone.service");
        let config = home.join(".config/solstone/config.toml");
        fs::create_dir_all(config.parent().unwrap()).unwrap();
        fs::write(&config, "journal = \"x\"\n").unwrap();
        let manifest = root.join("journal/health/setup-state.json");
        fs::create_dir_all(manifest.parent().unwrap()).unwrap();
        fs::write(&manifest, "{}\n").unwrap();

        let mut runner = Runner(VecDeque::new());
        let mut confirm = || true;
        let context = CleanUninstallContext {
            journal_path: root.join("journal"),
            home_dir: home.clone(),
            config_path: config.clone(),
            manifest_path: manifest.clone(),
            plan: plan(),
            protected_journals: ProtectedJournals::new(PlatformTag::Linux),
            registry_known: true,
            platform: PlatformTag::Linux,
            bundled_user_skill: root.join("bundled"),
            artifact_evidence: ArtifactBindingEvidence::Fresh,
            curdir: root.join("repo"),
            executable_dir: root.join("bin"),
            recognition_dirs: Vec::new(),
            journal_running: |_| false,
            yes: false,
            stdin_is_tty: true,
            confirm: &mut confirm,
            runner: &mut runner,
            identity_hold: &mut |_| Ok(()),
        };
        let locale = "de";
        let lines = clean_uninstall_confirmation_lines_with(
            &context,
            locale,
            Ok(Some(service_path.clone())),
            None,
        );
        assert!(
            lines.iter().all(|line| !line.contains("journal.cli.")),
            "no raw dotted key IDs may leak: {lines:#?}"
        );
        let absent_row = row_for_target(&lines, &service_path.display().to_string());
        let remove_row = row_for_target(&lines, &config.display().to_string());
        let keep_row = row_for_target(&lines, &manifest.display().to_string());

        let label_column = |row: &str, label_key: &str| {
            let label = render_confirm_key(locale, label_key);
            let byte_index = row
                .find(&label)
                .unwrap_or_else(|| panic!("missing label {label:?} in {row:?}"));
            row[..byte_index].chars().count()
        };
        let col_absent = label_column(absent_row, "journal.cli.setup.clean.confirm.label.service");
        let col_remove = label_column(remove_row, "journal.cli.setup.clean.confirm.label.config");
        let col_keep = label_column(
            keep_row,
            "journal.cli.setup.clean.confirm.label.setup.state",
        );
        assert_eq!(col_absent, col_remove);
        assert_eq!(col_remove, col_keep);
    }
}

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Managed `solstone` wrapper provisioning.
//!
//! Historical `journal` wrappers are recognized and retired. The current
//! wrapper format does not publish one.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};

use nix::fcntl::{Flock, FlockArg};
use solstone_core_installation_identity::{
    CleanupTargetDecision, CleanupTargetKind, GuardFields, InstallationBinding, ProtectedJournals,
    may_remove_cleanup_target,
};
use solstone_core_journal::resolve_identity_root_from_executable_dir;

use crate::args::canonicalize_or_normalize;
use crate::legacy_launcher;
use crate::wrapper_format;
pub use crate::wrapper_format::{
    AliasState, ParsedWrapper, WRAPPER_MARKER, WRAPPER_VERSION, WrapperCommand, WrapperEnvironment,
    WrapperError, WrapperPaths, WrapperProvision, wrapper_paths,
};

const BACKUP_ATTEMPTS: u8 = 100;

pub fn render_wrapper(
    command: WrapperCommand,
    journal: &Path,
    sol_bin: &Path,
    guard: &GuardFields,
) -> Result<String, WrapperError> {
    wrapper_format::render_current_wrapper(command, journal, sol_bin, guard, render_wrapper_version)
}

#[must_use]
pub fn parse_wrapper(command: WrapperCommand, content: &str) -> Option<ParsedWrapper> {
    wrapper_format::parse_wrapper_with(
        command,
        content,
        |guard, journal| guard.journal_token.as_bytes() == journal.as_bytes(),
        render_wrapper_version,
    )
}

pub fn render_wrapper_version(
    command: WrapperCommand,
    journal: &Path,
    sol_bin: &Path,
    guard: Option<&GuardFields>,
    version: u8,
) -> Result<String, WrapperError> {
    validate_wrapper_inputs(command, journal, sol_bin)?;
    let journal = wrapper_format::journal_path_str(journal)?;
    let sol_bin = wrapper_format::validate_wrapper_target_utf8_and_chars(sol_bin)?;
    wrapper_format::validate_wrapper_target_name(command, sol_bin)?;
    wrapper_format::reject_retired_sol_for_guarded_version(command, version)?;
    wrapper_format::render_template(command, journal, sol_bin, guard, version, |version| {
        format!("unsupported wrapper version {version}")
    })
}

pub fn validate_wrapper_inputs(
    command: WrapperCommand,
    journal: &Path,
    sol_bin: &Path,
) -> Result<(), WrapperError> {
    wrapper_format::validate_wrapper_inputs_with(
        command,
        journal,
        sol_bin,
        validate_journal_path_for_wrapper,
    )
}

pub fn validate_wrapper_pair(journal: &Path, executable_dir: &Path) -> Result<(), WrapperError> {
    validate_wrapper_inputs(
        WrapperCommand::Solstone,
        journal,
        &executable_dir.join("solstone"),
    )
}

fn resolved(path: &Path) -> PathBuf {
    canonicalize_or_normalize(path)
}

fn expected_targets(environment: &WrapperEnvironment, binary: &str) -> [PathBuf; 2] {
    [
        environment.curdir.join(".venv/bin").join(binary),
        environment.executable_dir.join(binary),
    ]
}

/// Whether `target` is `<prefix>/versions/<some-build>/bin/<binary>` for the
/// same versioned-prefix installation `environment.executable_dir` resolves
/// to.
///
/// `expected_targets` alone only recognises the *current* run's executable
/// directory, which is exactly wrong across a version swap: after
/// `install.sh` flips `current` onto a newly installed build, the wrapper's
/// own `SOL_BIN=` still names the *previous* build's `versions/<old>/bin`
/// (that is the version this wrapper was written for). Without this check
/// that legitimate, sol-pbc-owned sibling reads as `AliasState::Foreign` and
/// `provision_wrappers` refuses to touch it, permanently stranding the
/// wrapper (and the service it fronts) on the old build. Any single path
/// component between `versions/` and `bin/<binary>` qualifies -- it is
/// content-addressed by `install.sh` and never chosen by the owner.
fn is_own_versioned_target(environment: &WrapperEnvironment, binary: &str, target: &Path) -> bool {
    let Some(identity_root) =
        resolve_identity_root_from_executable_dir(&environment.executable_dir)
    else {
        return false;
    };
    // `target` is already `resolved()` by the caller; match that so a
    // non-canonical `identity_root` (the literal-`current` resolver arm
    // returns one unchanged) cannot produce a false negative.
    let versions_dir = resolved(&identity_root).join("versions");
    let Ok(relative) = target.strip_prefix(&versions_dir) else {
        return false;
    };
    let mut components = relative.iter();
    components.next().is_some()
        && components.next().is_some_and(|part| part == "bin")
        && components.next().is_some_and(|part| part == binary)
        && components.next().is_none()
}

pub fn check_alias(
    environment: &WrapperEnvironment,
    binary: &str,
) -> Result<(AliasState, Option<PathBuf>), WrapperError> {
    if environment.curdir.join(".git").is_file() {
        return Ok((AliasState::Worktree, None));
    }
    let aliases = wrapper_paths(&environment.home_dir);
    let alias = if binary == "solstone" {
        aliases.solstone
    } else {
        aliases.legacy_journal
    };
    if !alias.exists() && !alias.is_symlink() {
        return Ok((AliasState::Absent, None));
    }
    let targets = expected_targets(environment, binary)
        .iter()
        .map(|path| resolved(path))
        .collect::<Vec<_>>();
    if alias.is_symlink() {
        let target = fs::read_link(&alias)?;
        let target = if target.is_absolute() {
            target
        } else {
            alias.parent().unwrap_or(Path::new(".")).join(target)
        };
        let target_resolved = resolved(&target);
        if targets.contains(&target_resolved) {
            return Ok((AliasState::Owned, Some(target_resolved)));
        }
        if !target.exists() {
            return Ok((AliasState::Dangling, Some(target)));
        }
        return Ok((AliasState::CrossRepo, Some(target_resolved)));
    }
    let Ok(content) = fs::read_to_string(&alias) else {
        return Ok((AliasState::Foreign, None));
    };
    let command = match binary {
        "solstone" => WrapperCommand::Solstone,
        "journal" => WrapperCommand::LegacyJournal,
        _ => return Ok((AliasState::Foreign, None)),
    };
    let Some(wrapper) = parse_wrapper(command, &content) else {
        return Ok((AliasState::Foreign, None));
    };
    let target = resolved(&wrapper.sol_bin);
    Ok((
        if targets.contains(&target) || is_own_versioned_target(environment, binary, &target) {
            AliasState::Owned
        } else {
            AliasState::Foreign
        },
        Some(target),
    ))
}

fn candidate_taken(path: &Path) -> bool {
    path.exists() || path.is_symlink()
}

pub fn legacy_backup_path(
    binary: &str,
    directory: &Path,
    timestamp: &str,
) -> Result<PathBuf, WrapperError> {
    for index in 0..BACKUP_ATTEMPTS {
        let suffix = if index == 0 {
            String::new()
        } else {
            format!("-{index}")
        };
        let candidate = directory.join(format!("{binary}.old-symlink-{timestamp}{suffix}"));
        if !candidate_taken(&candidate) {
            return Ok(candidate);
        }
    }
    Err(WrapperError(format!(
        "could not allocate backup path for {binary} after {BACKUP_ATTEMPTS} attempts"
    )))
}

fn prepare_backup_directory(environment: &WrapperEnvironment) -> Result<PathBuf, WrapperError> {
    let directory = environment.backup_dir();
    match fs::symlink_metadata(&directory) {
        Ok(metadata) if !metadata.file_type().is_dir() => {
            return Err(WrapperError(format!(
                "backup path is not a real directory: {}",
                directory.display()
            )));
        }
        Ok(_) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            fs::create_dir_all(&directory)?;
        }
        Err(error) => return Err(error.into()),
    }
    if environment.backup_dir.is_none() {
        let resolved_home = fs::canonicalize(&environment.home_dir)?;
        let resolved_directory = fs::canonicalize(&directory)?;
        if !resolved_directory.starts_with(&resolved_home) {
            return Err(WrapperError(format!(
                "backup path resolves outside the owner home: {}",
                directory.display()
            )));
        }
    }
    Ok(directory)
}

fn backup_snapshot(
    snapshot: &PathSnapshot,
    binary: &str,
    directory: &Path,
) -> Result<Option<PathBuf>, WrapperError> {
    if matches!(snapshot, PathSnapshot::Absent) {
        return Ok(None);
    }
    let timestamp = jiff::Timestamp::now().strftime("%Y%m%d%H%M%S").to_string();
    let backup = legacy_backup_path(binary, directory, &timestamp)?;
    match snapshot {
        PathSnapshot::Absent => unreachable!(),
        PathSnapshot::Symlink(target) => symlink(target, &backup)?,
        PathSnapshot::File { content, mode } => {
            let mut file = OpenOptions::new()
                .create_new(true)
                .write(true)
                .open(&backup)?;
            file.write_all(content)?;
            file.set_permissions(fs::Permissions::from_mode(*mode))?;
            file.sync_all()?;
        }
    }
    File::open(directory)?.sync_all()?;
    Ok(Some(backup))
}

#[derive(Debug, Clone, Eq, PartialEq)]
enum PathSnapshot {
    Absent,
    Symlink(PathBuf),
    File { content: Vec<u8>, mode: u32 },
}

#[derive(Debug)]
struct LegacyExpectation {
    home: PathBuf,
    path: PathBuf,
    command: String,
    launcher: legacy_launcher::LegacyLauncher,
}

fn snapshot_path(path: &Path) -> Result<PathSnapshot, WrapperError> {
    if !path.exists() && !path.is_symlink() {
        return Ok(PathSnapshot::Absent);
    }
    if path.is_symlink() {
        return Ok(PathSnapshot::Symlink(fs::read_link(path)?));
    }
    if !path.is_file() {
        return Err(WrapperError(format!(
            "wrapper path is not a regular file or symlink: {}",
            path.display()
        )));
    }
    Ok(PathSnapshot::File {
        content: fs::read(path)?,
        mode: fs::metadata(path)?.permissions().mode(),
    })
}

fn unlink_any(path: &Path) -> io::Result<()> {
    if path.is_symlink() || path.is_file() {
        fs::remove_file(path)
    } else if path.exists() {
        Err(io::Error::other(format!(
            "refusing to remove non-file wrapper path {}",
            path.display()
        )))
    } else {
        Ok(())
    }
}

fn restore_path(path: &Path, snapshot: &PathSnapshot) -> Result<(), WrapperError> {
    unlink_any(path)?;
    match snapshot {
        PathSnapshot::Absent => Ok(()),
        PathSnapshot::Symlink(target) => {
            symlink(target, path)?;
            File::open(path.parent().unwrap_or(Path::new(".")))?.sync_all()?;
            Ok(())
        }
        PathSnapshot::File { content, mode } => {
            let mut file = OpenOptions::new().create_new(true).write(true).open(path)?;
            file.write_all(content)?;
            file.set_permissions(fs::Permissions::from_mode(*mode))?;
            file.sync_all()?;
            File::open(path.parent().unwrap_or(Path::new(".")))?.sync_all()?;
            Ok(())
        }
    }
}

pub fn write_wrappers_atomically_with<F>(
    contents: &[(PathBuf, String)],
    mut replace: F,
) -> Result<(), WrapperError>
where
    F: FnMut(&Path, &Path) -> io::Result<()>,
{
    let snapshots = contents
        .iter()
        .map(|(path, _)| snapshot_path(path).map(|snapshot| (path.clone(), snapshot)))
        .collect::<Result<Vec<_>, _>>()?;
    write_wrappers_and_remove_with(contents, &[], &snapshots, &[], &mut replace)
}

fn write_wrappers_and_remove_with<F>(
    contents: &[(PathBuf, String)],
    removals: &[PathBuf],
    snapshots: &[(PathBuf, PathSnapshot)],
    legacy_expectations: &[LegacyExpectation],
    replace: &mut F,
) -> Result<(), WrapperError>
where
    F: FnMut(&Path, &Path) -> io::Result<()>,
{
    let mut staged = Vec::new();
    let mut mutation_started = false;
    let attempt = (|| -> Result<(), WrapperError> {
        for (index, (path, content)) in contents.iter().enumerate() {
            fs::create_dir_all(path.parent().unwrap_or(Path::new(".")))?;
            let staged_path = path.parent().unwrap_or(Path::new(".")).join(format!(
                ".{}.tmp-{}-{index}",
                path.file_name()
                    .and_then(|name| name.to_str())
                    .unwrap_or("wrapper"),
                std::process::id()
            ));
            let mut file = OpenOptions::new()
                .create_new(true)
                .write(true)
                .open(&staged_path)?;
            file.write_all(content.as_bytes())?;
            file.set_permissions(fs::Permissions::from_mode(0o755))?;
            file.sync_all()?;
            staged.push(staged_path);
        }
        for (path, expected) in snapshots {
            if snapshot_path(path)? != *expected {
                return Err(WrapperError(format!(
                    "wrapper changed before replacement: {}",
                    path.display()
                )));
            }
        }
        for expected in legacy_expectations {
            let current =
                legacy_launcher::classify(&expected.home, &expected.path, &expected.command)
                    .map_err(WrapperError)?;
            if current.as_ref() != Some(&expected.launcher) {
                return Err(WrapperError(format!(
                    "legacy wrapper changed before replacement: {}",
                    expected.path.display()
                )));
            }
        }
        for ((path, _), staged_path) in contents.iter().zip(&staged) {
            mutation_started = true;
            replace(staged_path, path)?;
        }
        for path in removals {
            mutation_started = true;
            unlink_any(path)?;
        }
        if let Some(directory) = contents.first().and_then(|(path, _)| path.parent()) {
            File::open(directory)?.sync_all()?;
        }
        Ok(())
    })();
    if attempt.is_err() && mutation_started {
        let mut restore_errors = Vec::new();
        for (path, snapshot) in snapshots {
            if let Err(error) = restore_path(path, snapshot) {
                restore_errors.push(format!("{}: {error}", path.display()));
            }
        }
        if !restore_errors.is_empty() {
            for staged_path in staged {
                let _ = unlink_any(&staged_path);
            }
            return Err(WrapperError(format!(
                "wrapper replacement failed and restoration was incomplete: {}",
                restore_errors.join("; ")
            )));
        }
    }
    for staged_path in staged {
        let _ = unlink_any(&staged_path);
    }
    attempt
}

pub fn write_wrappers_atomically(contents: &[(PathBuf, String)]) -> Result<(), WrapperError> {
    write_wrappers_atomically_with(contents, |from, to| fs::rename(from, to))
}

pub fn wrapper_lock(home_dir: &Path) -> Result<Flock<File>, WrapperError> {
    let directory = home_dir.join(".local/bin");
    fs::create_dir_all(&directory)?;
    let file = OpenOptions::new()
        .create(true)
        .read(true)
        .write(true)
        .truncate(false)
        .open(directory.join(".sol.lock"))?;
    Flock::lock(file, FlockArg::LockExclusive).map_err(|(_, error)| WrapperError(error.to_string()))
}

pub fn validate_journal_path_for_wrapper(journal: &Path) -> Result<(), WrapperError> {
    if !journal.is_absolute() {
        return Err(WrapperError(format!(
            "journal path is not absolute: {}",
            journal.display()
        )));
    }
    let journal = journal
        .to_str()
        .ok_or_else(|| WrapperError("journal path is not valid UTF-8".into()))?;
    for character in ['$', '`', '"', '\\', '}', '\n', '\0'] {
        if journal.contains(character) {
            return Err(WrapperError(format!(
                "journal path contains shell-active character {character:?}: {journal:?}"
            )));
        }
    }
    Ok(())
}

fn legacy_main_expectations(
    environment: &WrapperEnvironment,
    main_paths: &[(&str, PathBuf)],
    legacy_mains: &[(String, Option<legacy_launcher::LegacyLauncher>)],
) -> Vec<LegacyExpectation> {
    main_paths
        .iter()
        .zip(legacy_mains)
        .filter_map(|((command, path), (_, launcher))| {
            launcher.clone().map(|launcher| LegacyExpectation {
                home: environment.home_dir.clone(),
                path: path.clone(),
                command: (*command).to_owned(),
                launcher,
            })
        })
        .collect()
}

/// The `sol` and `mlx-vlm-server` launchers that the V1 recognizer claims and
/// that come from the same installation as a recognized `solstone`/`journal`.
///
/// A launcher that cannot be inspected is reported as the returned error and
/// does not hide the ones that could be.
fn legacy_companions(
    environment: &WrapperEnvironment,
    legacy_mains: &[(String, Option<legacy_launcher::LegacyLauncher>)],
) -> (Vec<LegacyExpectation>, Result<(), String>) {
    let mut companions = Vec::new();
    let mut inspected = Ok(());
    for (command, companion, main_indices) in [
        (
            "sol",
            environment.home_dir.join(".local/bin/sol"),
            [Some(0_usize), Some(1_usize)],
        ),
        (
            "mlx-vlm-server",
            environment.home_dir.join(".local/bin/mlx-vlm-server"),
            [Some(1_usize), None],
        ),
    ] {
        let launcher = match legacy_launcher::classify(&environment.home_dir, &companion, command) {
            Ok(launcher) => launcher,
            Err(error) => {
                inspected = inspected.and(Err(error));
                continue;
            }
        };
        if let Some(companion_launcher) = launcher
            && main_indices.into_iter().flatten().any(|index| {
                legacy_mains[index]
                    .1
                    .as_ref()
                    .is_some_and(|main| main.same_installation(&companion_launcher))
            })
        {
            companions.push(LegacyExpectation {
                home: environment.home_dir.clone(),
                path: companion,
                command: command.to_owned(),
                launcher: companion_launcher,
            });
        }
    }
    (companions, inspected)
}

/// Removes the V1 launchers the exact V1 recognizer claims -- backed up first,
/// through the same path `provision_wrappers` takes when it replaces them -- and
/// writes no V2 wrapper. For callers that skip wrapper provisioning but must not
/// leave a 1.x `sol` or `journal` answering. Anything not positively recognized,
/// or that cannot be inspected, is left exactly as it is.
pub fn retire_legacy_launchers(
    environment: &WrapperEnvironment,
) -> Result<Vec<PathBuf>, WrapperError> {
    let paths = wrapper_paths(&environment.home_dir);
    let _lock = wrapper_lock(&environment.home_dir)?;
    let main_paths = [
        ("solstone", paths.solstone),
        ("journal", paths.legacy_journal),
    ];
    let legacy_mains = main_paths
        .iter()
        .map(|(command, path)| {
            let launcher =
                legacy_launcher::classify(&environment.home_dir, path, command).unwrap_or(None);
            ((*command).to_owned(), launcher)
        })
        .collect::<Vec<_>>();
    let mut expectations = legacy_main_expectations(environment, &main_paths, &legacy_mains);
    expectations.extend(legacy_companions(environment, &legacy_mains).0);
    let removals = expectations
        .iter()
        .map(|expectation| expectation.path.clone())
        .collect::<Vec<_>>();
    if removals.is_empty() {
        return Ok(removals);
    }
    let snapshots = removals
        .iter()
        .map(|path| snapshot_path(path).map(|snapshot| (path.clone(), snapshot)))
        .collect::<Result<Vec<_>, _>>()?;
    let backup_directory = prepare_backup_directory(environment)?;
    for (path, snapshot) in &snapshots {
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("wrapper");
        backup_snapshot(snapshot, name, &backup_directory)?;
    }
    write_wrappers_and_remove_with(
        &[],
        &removals,
        &snapshots,
        &expectations,
        &mut |from, to| fs::rename(from, to),
    )?;
    Ok(removals)
}

pub fn provision_wrappers(
    environment: &WrapperEnvironment,
    journal: &Path,
    binding: &InstallationBinding,
) -> Result<WrapperProvision, WrapperError> {
    validate_wrapper_pair(journal, &environment.executable_dir)?;
    let paths = wrapper_paths(&environment.home_dir);
    let guard = GuardFields::from_binding(binding);
    let _lock = wrapper_lock(&environment.home_dir)?;
    let (solstone_state, _) = check_alias(environment, "solstone")?;
    if solstone_state == AliasState::Worktree {
        return Ok(WrapperProvision {
            paths,
            legacy_journal_kept_for_service: false,
        });
    }

    let main_paths = [
        ("solstone", paths.solstone.clone()),
        ("journal", paths.legacy_journal.clone()),
    ];
    let legacy_mains = main_paths
        .iter()
        .map(|(command, path)| {
            if environment.legacy_replacement {
                legacy_launcher::classify(&environment.home_dir, path, command)
            } else {
                Ok(None)
            }
            .map(|launcher| ((*command).to_owned(), launcher))
        })
        .collect::<Result<Vec<_>, _>>()
        .map_err(WrapperError)?;
    let solstone_legacy = legacy_mains
        .iter()
        .find(|(command, _)| command == "solstone")
        .and_then(|(_, launcher)| launcher.as_ref());
    if matches!(
        solstone_state,
        AliasState::CrossRepo | AliasState::Dangling | AliasState::Foreign
    ) && solstone_legacy.is_none()
    {
        return Err(WrapperError(
            "refusing to replace unrecognized solstone wrapper".into(),
        ));
    }
    let mut legacy_expectations = legacy_main_expectations(environment, &main_paths, &legacy_mains);

    let mut removals = Vec::new();
    if legacy_mains
        .iter()
        .any(|(command, launcher)| command == "journal" && launcher.is_some())
    {
        removals.push(paths.legacy_journal.clone());
    }
    let (companions, inspected) = legacy_companions(environment, &legacy_mains);
    inspected.map_err(WrapperError)?;
    for companion in companions {
        removals.push(companion.path.clone());
        legacy_expectations.push(companion);
    }

    let mut snapshot_paths = vec![paths.solstone.clone()];
    snapshot_paths.extend(removals.iter().cloned());
    let snapshots = snapshot_paths
        .iter()
        .map(|path| snapshot_path(path).map(|snapshot| (path.clone(), snapshot)))
        .collect::<Result<Vec<_>, _>>()?;
    let backup_directory = prepare_backup_directory(environment)?;
    for (path, snapshot) in &snapshots {
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("wrapper");
        backup_snapshot(snapshot, name, &backup_directory)?;
    }

    let contents = [(
        paths.solstone.clone(),
        render_wrapper(
            WrapperCommand::Solstone,
            journal,
            &environment.executable_dir.join("solstone"),
            &guard,
        )?,
    )];
    write_wrappers_and_remove_with(
        &contents,
        &removals,
        &snapshots,
        &legacy_expectations,
        &mut |from, to| fs::rename(from, to),
    )?;
    let legacy_journal_kept_for_service = retire_recognized_journal_wrapper(environment, binding)?;
    Ok(WrapperProvision {
        paths,
        legacy_journal_kept_for_service,
    })
}

/// Back up and remove this installation's historical journal wrapper.
///
/// Returns true when the file has to stay because the service unit still
/// starts through `~/.local/bin/journal`. The caller already holds `wrapper_lock`.
fn retire_recognized_journal_wrapper(
    environment: &WrapperEnvironment,
    binding: &InstallationBinding,
) -> Result<bool, WrapperError> {
    if !crate::legacy_journal_belongs_to_this_installation(
        &environment.home_dir,
        &environment.executable_dir,
        Some(binding),
    ) {
        return Ok(false);
    }
    if service_execs_legacy_journal(&environment.home_dir) {
        return Ok(true);
    }
    let path = wrapper_paths(&environment.home_dir).legacy_journal;
    let snapshot = snapshot_path(&path)?;
    let backup_directory = prepare_backup_directory(environment)?;
    backup_snapshot(&snapshot, "journal", &backup_directory)?;
    unlink_any(&path)?;
    Ok(false)
}

/// Whether the unit file `service_artifact_path` returns starts through
/// `~/.local/bin/journal`. Drop-ins are not read. An absent or unreadable
/// unit does not count as that launcher.
fn service_execs_legacy_journal(home: &Path) -> bool {
    let Ok(Some(path)) = crate::steps::service_artifact_path(home) else {
        return false;
    };
    let expected = home.join(".local/bin/journal");
    let token = if cfg!(target_os = "linux") {
        let Ok(text) = fs::read_to_string(&path) else {
            return false;
        };
        solstone_core_service_unit::systemd_unit_start_program(&text)
    } else if cfg!(target_os = "macos") {
        let Ok(bytes) = fs::read(&path) else {
            return false;
        };
        solstone_core_service_unit::launchd_plist_start_program(&bytes)
    } else {
        None
    };
    token.is_some_and(|token| Path::new(&token) == expected)
}

/// Remove only aliases this runtime owns.  Refusal state is returned intact for callers.
pub fn uninstall_wrappers(
    environment: &WrapperEnvironment,
    protected_journals: &ProtectedJournals,
) -> Result<(), (AliasState, Option<PathBuf>)> {
    let state = check_alias(environment, "solstone").map_err(|_| (AliasState::Foreign, None))?;
    if !matches!(state.0, AliasState::Absent | AliasState::Owned) {
        return Err(state);
    }
    let _lock = wrapper_lock(&environment.home_dir).map_err(|_| (AliasState::Foreign, None))?;
    let state = check_alias(environment, "solstone").map_err(|_| (AliasState::Foreign, None))?;
    if !matches!(state.0, AliasState::Absent | AliasState::Owned) {
        return Err(state);
    }
    let paths = wrapper_paths(&environment.home_dir);
    if may_remove_cleanup_target(
        &paths.solstone,
        CleanupTargetKind::PerInstall,
        false,
        true,
        protected_journals,
        protected_journals.platform(),
    ) == CleanupTargetDecision::Remove
        && (paths.solstone.exists() || paths.solstone.is_symlink())
    {
        fs::remove_file(&paths.solstone).map_err(|_| (AliasState::Foreign, None))?;
    }
    // Branch 2 only: this helper has no installation binding. Clean uninstall
    // passes the binding on its own removal path.
    if crate::legacy_journal_belongs_to_this_installation(
        &environment.home_dir,
        &environment.executable_dir,
        None,
    ) && may_remove_cleanup_target(
        &paths.legacy_journal,
        CleanupTargetKind::PerInstall,
        false,
        true,
        protected_journals,
        protected_journals.platform(),
    ) == CleanupTargetDecision::Remove
        && (paths.legacy_journal.exists() || paths.legacy_journal.is_symlink())
    {
        fs::remove_file(&paths.legacy_journal).map_err(|_| (AliasState::Foreign, None))?;
    }
    Ok(())
}

/// Whether an alias is the app-owned child launcher used by the macOS app.
#[must_use]
pub fn is_live_app_owned_child_launcher(path: &Path) -> bool {
    let Ok(content) = fs::read_to_string(path) else {
        return false;
    };
    let Some(target) = content
        .strip_prefix("#!/bin/sh\n# managed-version: app-owned-child\nexec '")
        .and_then(|value| value.strip_suffix("' \"$@\"\n"))
        .map(|value| PathBuf::from(value.replace("'\\''", "'")))
    else {
        return false;
    };
    fs::metadata(target)
        .is_ok_and(|metadata| metadata.is_file() && metadata.permissions().mode() & 0o111 != 0)
}

pub fn ensure_user_bin_on_path(home_dir: &Path) -> String {
    let bin = home_dir.join(".local/bin");
    let targets = [
        (
            home_dir.join(".bashrc"),
            "export PATH=\"$HOME/.local/bin:$PATH\"\n",
        ),
        (
            home_dir.join(".zshrc"),
            "export PATH=\"$HOME/.local/bin:$PATH\"\n",
        ),
        (
            home_dir.join(".config/fish/config.fish"),
            "fish_add_path $HOME/.local/bin\n",
        ),
        (
            home_dir.join(".profile"),
            "export PATH=\"$HOME/.local/bin:$PATH\"\n",
        ),
    ];
    let mut existing = targets
        .iter()
        .filter(|(path, _)| path.exists())
        .collect::<Vec<_>>();
    if existing.is_empty() {
        existing.push(&targets[3]);
    }
    let changed_existing = existing.iter().any(|(path, _)| path.exists());
    let mut changed = false;
    let result = (|| -> io::Result<()> {
        fs::create_dir_all(&bin)?;
        for (path, line) in existing {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            let content = if path.exists() {
                fs::read_to_string(path)?
            } else {
                String::new()
            };
            let has_path = content.lines().any(|line| {
                line.contains(".local/bin")
                    && (line.contains("PATH") || line.contains("fish_add_path"))
            });
            if !has_path {
                let separator = if content.is_empty() || content.ends_with('\n') {
                    ""
                } else {
                    "\n"
                };
                fs::write(path, format!("{content}{separator}{line}"))?;
                changed = true;
            }
        }
        Ok(())
    })();
    if result.is_err() {
        return solstone_core_cli_copy::text("journal.cli.setup.path.manual");
    }
    if !changed {
        return solstone_core_cli_copy::text("journal.cli.setup.path.already");
    }
    if changed_existing {
        solstone_core_cli_copy::text("journal.cli.setup.path.added.restart")
    } else {
        solstone_core_cli_copy::text("journal.cli.setup.path.added")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use solstone_core_installation_identity::PlatformTag;
    use std::ffi::OsString;
    use std::ops::Deref;
    use std::os::unix::ffi::OsStringExt;
    use std::sync::{Arc, Barrier, mpsc};
    use std::thread;
    use std::time::Duration;

    fn binding() -> InstallationBinding {
        InstallationBinding {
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
                b"/install/wrapper".to_vec(),
            )
            .expect("root"),
            journal_token: solstone_core_installation_identity::JournalToken::from_raw_absolute(
                b"/journal".to_vec(),
            )
            .expect("journal"),
        }
    }

    fn guard() -> GuardFields {
        GuardFields::from_binding(&binding())
    }

    fn guard_for(journal: &Path) -> GuardFields {
        let mut guard = guard();
        guard.journal_token =
            solstone_core_installation_identity::journal_token_from_path(journal).unwrap();
        guard
    }

    struct TestRoot(PathBuf);

    impl TestRoot {
        fn new(name: &str) -> Self {
            let path = PathBuf::from("/var/tmp")
                .join(format!("solstone-wrapper-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).unwrap();
            // On macOS /var is a symlink to /private/var. The wrapper's
            // ownership checks compare canonical paths, so fixtures must use
            // the canonical root too.
            Self(fs::canonicalize(path).unwrap())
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
    fn environment(root: &Path) -> WrapperEnvironment {
        WrapperEnvironment {
            home_dir: root.join("home"),
            curdir: root.join("repo"),
            executable_dir: root.join("runtime"),
            backup_dir: Some(root.join("backups")),
            legacy_replacement: false,
        }
    }

    fn legacy_python_launcher(command: &str) -> String {
        let function = if command == "journal" {
            "journal_main"
        } else {
            "main"
        };
        format!(
            "#!/usr/bin/python3\n# -*- coding: utf-8 -*-\nimport sys\nfrom solstone.think.sol_cli import {function}\nif __name__ == '__main__':\n    if sys.argv[0].endswith('-script.pyw'):\n        sys.argv[0] = sys.argv[0][:-11]\n    elif sys.argv[0].endswith('.exe'):\n        sys.argv[0] = sys.argv[0][:-4]\n    sys.exit({function}())\n"
        )
    }

    fn write_executable(path: &Path, content: &str) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    }
    #[test]
    fn parses_rendered_wrapper_and_unescapes_sol_bin() {
        let rendered = render_wrapper(
            WrapperCommand::Solstone,
            Path::new("/journal"),
            Path::new("/a'quoted/.venv/bin/solstone"),
            &guard(),
        )
        .unwrap();
        let parsed = parse_wrapper(WrapperCommand::Solstone, &rendered).unwrap();
        assert_eq!(parsed.version, WRAPPER_VERSION);
        assert_eq!(parsed.journal, "/journal");
        assert_eq!(
            parsed.sol_bin,
            PathBuf::from("/a'quoted/.venv/bin/solstone")
        );
        assert_eq!(
            solstone_core_installation_identity::parse_wrapper_guard(&rendered)
                .expect("parse wrapper guard"),
            Some(guard())
        );
    }

    #[test]
    fn wrapper_parser_refuses_corrupted_guard() {
        let rendered = render_wrapper(
            WrapperCommand::Solstone,
            Path::new("/journal"),
            Path::new("/runtime/solstone"),
            &guard(),
        )
        .unwrap();
        let corrupted = rendered.replace(
            "# solstone-installation-id: 00112233445566778899aabbccddeeff",
            "# solstone-installation-id: invalid",
        );
        assert!(parse_wrapper(WrapperCommand::Solstone, &corrupted).is_none());
        assert!(solstone_core_installation_identity::parse_wrapper_guard(&corrupted).is_err());
    }

    #[test]
    fn v7_wrapper_has_no_identity_guard() {
        let legacy = render_wrapper_version(
            WrapperCommand::Solstone,
            Path::new("/journal"),
            Path::new("/runtime/solstone"),
            None,
            7,
        )
        .unwrap();
        assert_eq!(
            parse_wrapper(WrapperCommand::Solstone, &legacy)
                .expect("parse v7 wrapper")
                .version,
            7
        );
        assert_eq!(
            solstone_core_installation_identity::parse_wrapper_guard(&legacy),
            Ok(None)
        );
    }

    #[test]
    fn canonical_parser_rejects_slot_and_effective_shell_overrides() {
        let rendered = render_wrapper_version(
            WrapperCommand::LegacyJournal,
            Path::new("/journal"),
            Path::new("/install/versions/2/bin/journal"),
            Some(&guard()),
            WRAPPER_VERSION,
        )
        .unwrap();
        assert!(parse_wrapper(WrapperCommand::LegacyJournal, &rendered).is_some());
        assert!(parse_wrapper(WrapperCommand::Solstone, &rendered).is_none());
        assert!(
            parse_wrapper(
                WrapperCommand::LegacyJournal,
                &rendered.replace(
                    "/install/versions/2/bin/journal",
                    "/install/versions/2/bin/solstone"
                )
            )
            .is_none()
        );
        assert!(
            parse_wrapper(
                WrapperCommand::LegacyJournal,
                &format!("{rendered}SOL_BIN='/foreign/journal'\n")
            )
            .is_none()
        );
        assert!(
            parse_wrapper(
                WrapperCommand::LegacyJournal,
                &rendered.replace("exec \"$SOL_BIN\" \"$@\"", "exec /foreign/journal \"$@\"")
            )
            .is_none()
        );
        assert!(
            parse_wrapper(
                WrapperCommand::LegacyJournal,
                &rendered.replace(&format!("{WRAPPER_MARKER}\n"), "# managed-version: 6\n")
            )
            .is_none()
        );
        assert!(
            parse_wrapper(
                WrapperCommand::LegacyJournal,
                &rendered.replace(
                    "${SOLSTONE_JOURNAL:=/journal}",
                    "${SOLSTONE_JOURNAL:=/different/journal}"
                )
            )
            .is_none()
        );
    }

    #[test]
    fn published_guarded_v8_wrappers_keep_their_checked_identity() {
        for command in [WrapperCommand::Solstone, WrapperCommand::LegacyJournal] {
            let journal = Path::new("/journal");
            let target = Path::new("/install/bin").join(command.as_str());
            let fields = guard_for(journal);
            let current =
                render_wrapper_version(command, journal, &target, Some(&fields), 8).unwrap();
            let published = current.replacen(
                "managed by 'solstone journal config'.",
                "managed by 'journal config'.",
                1,
            );
            let parsed = parse_wrapper(command, &published).unwrap();
            assert_eq!(parsed.version, 8);
            assert_eq!(parsed.sol_bin, target);
            assert_eq!(parsed.guard, Some(fields));
            for altered in [
                published.replace("exec \"$SOL_BIN\" \"$@\"", "exec /foreign/journal \"$@\""),
                format!("{published}SOL_BIN='/foreign/journal'\n"),
                published.replace(
                    "managed by 'journal config'.",
                    "managed by 'journal setup'.",
                ),
            ] {
                assert!(parse_wrapper(command, &altered).is_none());
            }
        }
    }

    #[test]
    fn checked_renderer_preserves_utf8_and_refuses_unrepresentable_inputs() {
        let journal = Path::new("/owner/é/e\u{301} journal=it's");
        let target = Path::new("/install/版本/it's/bin/journal");
        let rendered = render_wrapper_version(
            WrapperCommand::LegacyJournal,
            journal,
            target,
            Some(&guard_for(journal)),
            WRAPPER_VERSION,
        )
        .unwrap();
        let parsed = parse_wrapper(WrapperCommand::LegacyJournal, &rendered).unwrap();
        assert_eq!(parsed.journal, journal.to_str().unwrap());
        assert_eq!(parsed.sol_bin, target);

        for unsafe_journal in [
            "/bad$path",
            "/bad`path",
            "/bad\"path",
            "/bad\\path",
            "/bad}path",
            "/bad\npath",
            "/bad\0path",
        ] {
            let error = render_wrapper_version(
                WrapperCommand::Solstone,
                Path::new(unsafe_journal),
                Path::new("/install/bin/solstone"),
                None,
                WRAPPER_VERSION,
            )
            .unwrap_err();
            assert!(
                error.to_string().contains("shell-active character"),
                "journal path should refuse {unsafe_journal:?} with shell-active error, got: {error}"
            );
        }
        let error = render_wrapper_version(
            WrapperCommand::Solstone,
            Path::new("relative"),
            Path::new("/install/bin/solstone"),
            None,
            WRAPPER_VERSION,
        )
        .unwrap_err();
        assert_eq!(error.to_string(), "journal path is not absolute: relative");

        let error = render_wrapper_version(
            WrapperCommand::Solstone,
            journal,
            Path::new("relative/solstone"),
            None,
            WRAPPER_VERSION,
        )
        .unwrap_err();
        assert_eq!(
            error.to_string(),
            "solstone wrapper target is not absolute: relative/solstone"
        );

        for bad_target in ["/target\n/solstone", "/target\0/solstone"] {
            let error =
                validate_wrapper_inputs(WrapperCommand::Solstone, journal, Path::new(bad_target))
                    .unwrap_err();
            assert_eq!(error.to_string(), "wrapper target contains NUL or newline");
            let error = render_wrapper_version(
                WrapperCommand::Solstone,
                journal,
                Path::new(bad_target),
                None,
                WRAPPER_VERSION,
            )
            .unwrap_err();
            assert_eq!(error.to_string(), "wrapper target contains NUL or newline");
        }

        let non_utf8 = PathBuf::from(OsString::from_vec(vec![b'/', 0xff]));
        let error = render_wrapper_version(
            WrapperCommand::Solstone,
            &non_utf8,
            Path::new("/install/bin/solstone"),
            None,
            WRAPPER_VERSION,
        )
        .unwrap_err();
        assert_eq!(error.to_string(), "journal path is not valid UTF-8");

        let error = render_wrapper_version(
            WrapperCommand::Solstone,
            journal,
            &non_utf8,
            None,
            WRAPPER_VERSION,
        )
        .unwrap_err();
        assert_eq!(error.to_string(), "wrapper target is not valid UTF-8");
    }

    #[test]
    fn frozen_released_v7_v8_and_v9_fixtures_match_bytes_and_parse() {
        const FROZEN_V7_SOL: &str = concat!(
            "#!/bin/bash\n",
            "# sol — managed by 'journal config'. Edits will be overwritten.\n",
            "# managed-version: 7\n",
            ": \"${SOLSTONE_JOURNAL:=/journal}\"\n",
            "export SOLSTONE_JOURNAL\n",
            "SOL_BIN='/install/it'\\''s/bin/sol'\n",
            "# Warn when pyproject.toml or uv.lock is newer than .installed.\n",
            "# Skipped silently if .installed is absent.\n",
            "REPO_ROOT=\"${SOL_BIN%/.venv/bin/sol}\"\n",
            "if [ -f \"$REPO_ROOT/.installed\" ]; then\n",
            "  if [ \"$REPO_ROOT/pyproject.toml\" -nt \"$REPO_ROOT/.installed\" ] \\\n",
            "     || [ \"$REPO_ROOT/uv.lock\" -nt \"$REPO_ROOT/.installed\" ]; then\n",
            "    echo \"sol: WARNING — venv is stale (pyproject.toml or uv.lock changed since last install). Run: cd $REPO_ROOT && make install\" >&2\n",
            "  fi\n",
            "fi\n",
            "if [ ! -x \"$SOL_BIN\" ]; then\n",
            "    printf 'sol: venv binary missing or not executable: %s\\n' \"$SOL_BIN\" >&2\n",
            "    exit 127\n",
            "fi\n",
            "exec \"$SOL_BIN\" \"$@\"\n",
        );
        const FROZEN_V8_CANONICAL: &str = concat!(
            "#!/bin/bash\n",
            "# solstone — managed by 'solstone journal config'. Edits will be overwritten.\n",
            "# managed-version: 8\n",
            "# solstone-installation-namespace: 0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef\n",
            "# solstone-installation-id: 00112233445566778899aabbccddeeff\n",
            "# solstone-installation-generation: 1\n",
            "# solstone-installation-journal-token: 2f6a6f75726e616c\n",
            ": \"${SOLSTONE_JOURNAL:=/journal}\"\n",
            "export SOLSTONE_JOURNAL\n",
            "SOL_BIN='/install/it'\\''s/bin/solstone'\n",
            "# Warn when pyproject.toml or uv.lock is newer than .installed.\n",
            "# Skipped silently if .installed is absent.\n",
            "REPO_ROOT=\"${SOL_BIN%/.venv/bin/solstone}\"\n",
            "if [ -f \"$REPO_ROOT/.installed\" ]; then\n",
            "  if [ \"$REPO_ROOT/pyproject.toml\" -nt \"$REPO_ROOT/.installed\" ] \\\n",
            "     || [ \"$REPO_ROOT/uv.lock\" -nt \"$REPO_ROOT/.installed\" ]; then\n",
            "    echo \"solstone: WARNING — venv is stale (pyproject.toml or uv.lock changed since last install). Run: cd $REPO_ROOT && make install\" >&2\n",
            "  fi\n",
            "fi\n",
            "if [ ! -x \"$SOL_BIN\" ]; then\n",
            "    printf 'solstone: venv binary missing or not executable: %s\\n' \"$SOL_BIN\" >&2\n",
            "    exit 127\n",
            "fi\n",
            "exec \"$SOL_BIN\" \"$@\"\n",
        );
        const FROZEN_V8_PUBLISHED: &str = concat!(
            "#!/bin/bash\n",
            "# solstone — managed by 'journal config'. Edits will be overwritten.\n",
            "# managed-version: 8\n",
            "# solstone-installation-namespace: 0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef\n",
            "# solstone-installation-id: 00112233445566778899aabbccddeeff\n",
            "# solstone-installation-generation: 1\n",
            "# solstone-installation-journal-token: 2f6a6f75726e616c\n",
            ": \"${SOLSTONE_JOURNAL:=/journal}\"\n",
            "export SOLSTONE_JOURNAL\n",
            "SOL_BIN='/install/it'\\''s/bin/solstone'\n",
            "# Warn when pyproject.toml or uv.lock is newer than .installed.\n",
            "# Skipped silently if .installed is absent.\n",
            "REPO_ROOT=\"${SOL_BIN%/.venv/bin/solstone}\"\n",
            "if [ -f \"$REPO_ROOT/.installed\" ]; then\n",
            "  if [ \"$REPO_ROOT/pyproject.toml\" -nt \"$REPO_ROOT/.installed\" ] \\\n",
            "     || [ \"$REPO_ROOT/uv.lock\" -nt \"$REPO_ROOT/.installed\" ]; then\n",
            "    echo \"solstone: WARNING — venv is stale (pyproject.toml or uv.lock changed since last install). Run: cd $REPO_ROOT && make install\" >&2\n",
            "  fi\n",
            "fi\n",
            "if [ ! -x \"$SOL_BIN\" ]; then\n",
            "    printf 'solstone: venv binary missing or not executable: %s\\n' \"$SOL_BIN\" >&2\n",
            "    exit 127\n",
            "fi\n",
            "exec \"$SOL_BIN\" \"$@\"\n",
        );
        const FROZEN_V9_CANONICAL: &str = concat!(
            "#!/bin/bash\n",
            "# solstone — managed by 'solstone journal config'. Edits will be overwritten.\n",
            "# managed-version: 9\n",
            "# solstone-installation-namespace: 0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef\n",
            "# solstone-installation-id: 00112233445566778899aabbccddeeff\n",
            "# solstone-installation-generation: 1\n",
            "# solstone-installation-journal-token: 2f6a6f75726e616c\n",
            "if [ -z \"${SOLSTONE_JOURNAL_SOCKET:-}\" ] && [ -z \"${SOLSTONE_CONVEY_PORT:-}\" ] && [ -z \"${SOLSTONE_LOCAL_JOURNAL_ROOT:-}\" ]; then\n",
            "  : \"${SOLSTONE_JOURNAL:=/journal}\"\n",
            "  export SOLSTONE_JOURNAL\n",
            "fi\n",
            "SOL_BIN='/install/it'\\''s/bin/solstone'\n",
            "# Warn when pyproject.toml or uv.lock is newer than .installed.\n",
            "# Skipped silently if .installed is absent.\n",
            "REPO_ROOT=\"${SOL_BIN%/.venv/bin/solstone}\"\n",
            "if [ -f \"$REPO_ROOT/.installed\" ]; then\n",
            "  if [ \"$REPO_ROOT/pyproject.toml\" -nt \"$REPO_ROOT/.installed\" ] \\\n",
            "     || [ \"$REPO_ROOT/uv.lock\" -nt \"$REPO_ROOT/.installed\" ]; then\n",
            "    echo \"solstone: WARNING — venv is stale (pyproject.toml or uv.lock changed since last install). Run: cd $REPO_ROOT && make install\" >&2\n",
            "  fi\n",
            "fi\n",
            "if [ ! -x \"$SOL_BIN\" ]; then\n",
            "    printf 'solstone: venv binary missing or not executable: %s\\n' \"$SOL_BIN\" >&2\n",
            "    exit 127\n",
            "fi\n",
            "exec \"$SOL_BIN\" \"$@\"\n",
        );

        let journal = Path::new("/journal");
        let sol_target = Path::new("/install/it's/bin/sol");
        let solstone_target = Path::new("/install/it's/bin/solstone");
        let fields = guard();

        let rendered_v7_sol =
            render_wrapper_version(WrapperCommand::Sol, journal, sol_target, None, 7).unwrap();
        assert_eq!(rendered_v7_sol, FROZEN_V7_SOL);
        assert_eq!(
            parse_wrapper(WrapperCommand::Sol, FROZEN_V7_SOL),
            Some(ParsedWrapper {
                journal: "/journal".into(),
                sol_bin: sol_target.to_path_buf(),
                version: 7,
                guard: None,
            })
        );

        let rendered_v8 = render_wrapper_version(
            WrapperCommand::Solstone,
            journal,
            solstone_target,
            Some(&fields),
            8,
        )
        .unwrap();
        assert_eq!(rendered_v8, FROZEN_V8_CANONICAL);
        assert_eq!(
            parse_wrapper(WrapperCommand::Solstone, FROZEN_V8_CANONICAL),
            Some(ParsedWrapper {
                journal: "/journal".into(),
                sol_bin: solstone_target.to_path_buf(),
                version: 8,
                guard: Some(fields.clone()),
            })
        );
        assert_eq!(
            parse_wrapper(WrapperCommand::Solstone, FROZEN_V8_PUBLISHED),
            Some(ParsedWrapper {
                journal: "/journal".into(),
                sol_bin: solstone_target.to_path_buf(),
                version: 8,
                guard: Some(fields.clone()),
            })
        );

        let rendered_v9 =
            render_wrapper(WrapperCommand::Solstone, journal, solstone_target, &fields).unwrap();
        assert_eq!(rendered_v9, FROZEN_V9_CANONICAL);
        assert_eq!(
            parse_wrapper(WrapperCommand::Solstone, FROZEN_V9_CANONICAL),
            Some(ParsedWrapper {
                journal: "/journal".into(),
                sol_bin: solstone_target.to_path_buf(),
                version: 9,
                guard: Some(fields),
            })
        );

        for rejected in [
            "",
            "#!/bin/sh\necho foreign\n",
            "# managed-version: abc\n",
            &FROZEN_V9_CANONICAL.replacen("#!/bin/bash\n", "#!/bin/sh\n", 1),
            &FROZEN_V9_CANONICAL.replacen("exit 127\n", "exit 126\n", 1),
            &format!("{FROZEN_V9_CANONICAL}# trailing edit\n"),
        ] {
            assert_eq!(
                parse_wrapper(WrapperCommand::Solstone, rejected),
                None,
                "expected rejection for {rejected:?}"
            );
        }
    }

    #[test]
    fn unix_error_order_and_guard_byte_comparison_are_preserved() {
        let journal = Path::new("/journal");
        let fields = guard();

        // render_wrapper retired-command and guard-mismatch messages.
        assert_eq!(
            render_wrapper(
                WrapperCommand::Sol,
                journal,
                Path::new("/install/bin/sol"),
                &fields,
            )
            .unwrap_err()
            .to_string(),
            "the current wrapper format does not publish the retired sol command"
        );
        assert_eq!(
            render_wrapper(
                WrapperCommand::LegacyJournal,
                journal,
                Path::new("/install/bin/journal"),
                &fields,
            )
            .unwrap_err()
            .to_string(),
            "the current wrapper format does not publish the retired journal command"
        );
        assert_eq!(
            render_wrapper(
                WrapperCommand::Solstone,
                Path::new("/other-journal"),
                Path::new("/install/bin/solstone"),
                &fields,
            )
            .unwrap_err()
            .to_string(),
            "wrapper journal does not match its installation identity guard"
        );

        // Relative solstone target is rejected by validate_wrapper_inputs on Unix.
        assert_eq!(
            render_wrapper_version(
                WrapperCommand::Solstone,
                journal,
                Path::new("bin/solstone"),
                Some(&fields),
                9,
            )
            .unwrap_err()
            .to_string(),
            "solstone wrapper target is not absolute: bin/solstone"
        );

        // Retired Sol with invalid targets reports input/name errors BEFORE retired-Sol on Unix.
        for version in [8_u8, 9] {
            assert_eq!(
                render_wrapper_version(
                    WrapperCommand::Sol,
                    journal,
                    Path::new("bin/sol"),
                    Some(&fields),
                    version,
                )
                .unwrap_err()
                .to_string(),
                "sol wrapper target is not absolute: bin/sol"
            );
            assert_eq!(
                render_wrapper_version(
                    WrapperCommand::Sol,
                    journal,
                    Path::new("/install/bin/sol\n"),
                    Some(&fields),
                    version,
                )
                .unwrap_err()
                .to_string(),
                "wrapper target contains NUL or newline"
            );
            assert_eq!(
                render_wrapper_version(
                    WrapperCommand::Sol,
                    journal,
                    Path::new("/install/bin/solstone"),
                    Some(&fields),
                    version,
                )
                .unwrap_err()
                .to_string(),
                "sol wrapper target does not name the sol executable: /install/bin/solstone"
            );
            assert_eq!(
                render_wrapper_version(
                    WrapperCommand::Sol,
                    journal,
                    Path::new("/install/bin/sol"),
                    Some(&fields),
                    version,
                )
                .unwrap_err()
                .to_string(),
                "this wrapper format does not publish the retired sol command"
            );
        }

        // Unsupported version keeps exact Unix wording.
        assert_eq!(
            render_wrapper_version(
                WrapperCommand::Solstone,
                journal,
                Path::new("/install/bin/solstone"),
                Some(&fields),
                10,
            )
            .unwrap_err()
            .to_string(),
            "unsupported wrapper version 10"
        );

        // parse_wrapper rejects relative journal/target in unguarded v7/v8/v9 wrappers.
        for version in [7_u8, 8, 9] {
            let valid = render_wrapper_version(
                WrapperCommand::Solstone,
                journal,
                Path::new("/install/bin/solstone"),
                None,
                version,
            )
            .unwrap();
            let relative_journal =
                valid.replace("${SOLSTONE_JOURNAL:=/journal}", "${SOLSTONE_JOURNAL:=rel}");
            assert_eq!(
                parse_wrapper(WrapperCommand::Solstone, &relative_journal),
                None
            );
            let relative_target =
                valid.replace("SOL_BIN='/install/bin/solstone'", "SOL_BIN='bin/solstone'");
            assert_eq!(
                parse_wrapper(WrapperCommand::Solstone, &relative_target),
                None
            );
        }

        // Guarded v8/v9 with a shell-active journal matching its guard token is still rejected
        // by validate_wrapper_inputs rather than guard mismatch.
        let unsafe_journal = Path::new("/bad$journal");
        let unsafe_guard = guard_for(unsafe_journal);
        let base_v9 = render_wrapper_version(
            WrapperCommand::Solstone,
            journal,
            Path::new("/install/bin/solstone"),
            Some(&fields),
            9,
        )
        .unwrap();
        let crafted_unsafe = base_v9
            .replace(
                &solstone_core_installation_identity::wrapper_guard_lines(&fields),
                &solstone_core_installation_identity::wrapper_guard_lines(&unsafe_guard),
            )
            .replace(
                "${SOLSTONE_JOURNAL:=/journal}",
                "${SOLSTONE_JOURNAL:=/bad$journal}",
            );
        assert_eq!(
            parse_wrapper(WrapperCommand::Solstone, &crafted_unsafe),
            None
        );

        // Unix compares guard.journal_token.as_bytes() == journal.as_bytes() strictly:
        // `/journal/` equals `/journal` as a Path, but differs in raw bytes.
        let trailing_slash = base_v9.replace(
            "${SOLSTONE_JOURNAL:=/journal}",
            "${SOLSTONE_JOURNAL:=/journal/}",
        );
        assert_eq!(Path::new("/journal/"), Path::new("/journal"));
        assert_eq!(
            parse_wrapper(WrapperCommand::Solstone, &trailing_slash),
            None
        );
    }

    #[test]
    fn foreign_regular_launcher_is_never_replaced_or_removed() {
        let root = root("foreign-regular");
        let env = environment(&root);
        fs::create_dir_all(&env.curdir).unwrap();
        fs::create_dir_all(&env.executable_dir).unwrap();
        fs::create_dir_all(env.home_dir.join(".local/bin")).unwrap();
        let paths = wrapper_paths(&env.home_dir);
        fs::write(&paths.solstone, "#!/bin/sh\necho owner-custom\n").unwrap();

        assert_eq!(
            check_alias(&env, "solstone").unwrap(),
            (AliasState::Foreign, None)
        );
        let error = provision_wrappers(&env, Path::new("/journal"), &binding()).unwrap_err();
        assert_eq!(
            error.to_string(),
            "refusing to replace unrecognized solstone wrapper"
        );
        assert_eq!(
            fs::read_to_string(&paths.solstone).unwrap(),
            "#!/bin/sh\necho owner-custom\n"
        );
        assert!(!env.backup_dir().exists());
        assert_eq!(
            uninstall_wrappers(&env, &ProtectedJournals::new(PlatformTag::Linux)),
            Err((AliasState::Foreign, None))
        );
        assert_eq!(
            fs::read_to_string(&paths.solstone).unwrap(),
            "#!/bin/sh\necho owner-custom\n"
        );
    }

    #[test]
    fn canonical_unguarded_v8_is_syntax_evidence_not_a_guard() {
        let content = render_wrapper_version(
            WrapperCommand::LegacyJournal,
            Path::new("/journal"),
            Path::new("/install/bin/journal"),
            None,
            8,
        )
        .unwrap();
        let parsed = parse_wrapper(WrapperCommand::LegacyJournal, &content).unwrap();
        assert_eq!(parsed.version, 8);
        assert_eq!(parsed.guard, None);
    }
    #[test]
    fn backup_default_is_durable_under_home_and_collision_names_increment() {
        let env = WrapperEnvironment {
            home_dir: PathBuf::from("/ignored"),
            curdir: PathBuf::new(),
            executable_dir: PathBuf::new(),
            backup_dir: None,
            legacy_replacement: false,
        };
        assert_eq!(
            env.backup_dir(),
            PathBuf::from("/ignored/.local/share/solstone/setup-backups")
        );
        let path = root("backup-names");
        fs::write(path.join("solstone.old-symlink-20260101000000"), "x").unwrap();
        assert_eq!(
            legacy_backup_path("solstone", &path, "20260101000000")
                .unwrap()
                .file_name()
                .unwrap(),
            "solstone.old-symlink-20260101000000-1"
        );
        assert_eq!(BACKUP_ATTEMPTS, 100);
    }
    #[test]
    fn backup_path_gives_up_after_the_hundredth_taken_name() {
        let path = root("backup-limit");
        for index in 0..BACKUP_ATTEMPTS {
            let suffix = if index == 0 {
                String::new()
            } else {
                format!("-{index}")
            };
            fs::write(
                path.join(format!("solstone.old-symlink-20260101000000{suffix}")),
                "x",
            )
            .unwrap();
        }
        assert!(legacy_backup_path("solstone", &path, "20260101000000").is_err());
    }
    #[test]
    fn shell_active_journal_path_is_refused_before_write() {
        let root = root("shell-char");
        let env = environment(&root);
        fs::create_dir_all(&env.curdir).unwrap();
        let error = provision_wrappers(&env, Path::new("/bad$journal"), &binding()).unwrap_err();
        assert!(error.to_string().contains('$'));
        assert!(!wrapper_paths(&env.home_dir).solstone.exists());
    }
    #[test]
    fn dangling_alias_is_refused_and_left_untouched() {
        let root = root("dangling");
        let env = environment(&root);
        fs::create_dir_all(&env.curdir).unwrap();
        fs::create_dir_all(env.home_dir.join(".local/bin")).unwrap();
        symlink("/missing-target", wrapper_paths(&env.home_dir).solstone).unwrap();
        assert!(provision_wrappers(&env, Path::new("/journal"), &binding()).is_err());
        assert_eq!(
            fs::read_link(wrapper_paths(&env.home_dir).solstone).unwrap(),
            PathBuf::from("/missing-target")
        );
        assert!(!env.backup_dir().exists());
    }
    #[test]
    fn nonexistent_local_venv_symlink_alias_is_owned() {
        let root = root("nonexistent-symlink-owner");
        let environment = environment(&root);
        fs::create_dir_all(&environment.curdir).unwrap();
        fs::create_dir_all(environment.home_dir.join(".local/bin")).unwrap();
        let expected = environment.curdir.join(".venv/bin/solstone");
        assert!(!expected.exists());
        symlink(&expected, wrapper_paths(&environment.home_dir).solstone).unwrap();
        assert_eq!(
            check_alias(&environment, "solstone").unwrap().0,
            AliasState::Owned
        );
    }
    #[test]
    fn nonexistent_local_venv_regular_wrapper_alias_is_owned() {
        let root = root("nonexistent-wrapper-owner");
        let environment = environment(&root);
        fs::create_dir_all(&environment.curdir).unwrap();
        fs::create_dir_all(environment.home_dir.join(".local/bin")).unwrap();
        let expected = environment.curdir.join(".venv/bin/solstone");
        assert!(!expected.exists());
        fs::write(
            wrapper_paths(&environment.home_dir).solstone,
            render_wrapper(
                WrapperCommand::Solstone,
                Path::new("/journal"),
                &expected,
                &guard(),
            )
            .unwrap(),
        )
        .unwrap();
        assert_eq!(
            check_alias(&environment, "solstone").unwrap().0,
            AliasState::Owned
        );
    }

    /// After `install.sh` flips `current` onto a newly installed sibling
    /// build, an existing wrapper's `SOL_BIN=` still names the *previous*
    /// build's `versions/<old>/bin` -- that is the version it was written
    /// for, and `expected_targets` alone only ever recognises this run's own
    /// `executable_dir`. Without recognising the sibling shape,
    /// `provision_wrappers` reads that as `AliasState::Foreign` and refuses
    /// to touch it, permanently stranding the wrapper on the old build.
    #[test]
    fn sibling_version_directory_target_is_recognized_as_owned() {
        let root = root("sibling-version-owned");
        let prefix = root.join("prefix");
        let old_bin = prefix.join("versions/1.0.0-aaaaaaaa/bin");
        let new_bin = prefix.join("versions/2.0.0-bbbbbbbb/bin");
        fs::create_dir_all(&old_bin).unwrap();
        fs::create_dir_all(&new_bin).unwrap();
        // `current` already reflects the flip install.sh just performed: the
        // running process's own executable_dir is the NEW build.
        symlink("versions/2.0.0-bbbbbbbb", prefix.join("current")).unwrap();

        let home = root.join("home");
        let curdir = root.join("repo");
        fs::create_dir_all(home.join(".local/bin")).unwrap();
        fs::create_dir_all(&curdir).unwrap();
        let environment = WrapperEnvironment {
            home_dir: home.clone(),
            curdir,
            executable_dir: new_bin,
            backup_dir: Some(root.join("backups")),
            legacy_replacement: false,
        };

        fs::write(
            wrapper_paths(&home).legacy_journal,
            render_wrapper_version(
                WrapperCommand::LegacyJournal,
                Path::new("/journal"),
                &old_bin.join("journal"),
                Some(&guard()),
                WRAPPER_VERSION,
            )
            .unwrap(),
        )
        .unwrap();

        assert_eq!(
            check_alias(&environment, "journal").unwrap().0,
            AliasState::Owned,
            "a sibling version directory under the same installation prefix must not read as foreign"
        );
    }
    #[test]
    fn owned_aliases_are_backed_up_and_absent_aliases_are_not() {
        let root = root("states");
        let env = environment(&root);
        fs::create_dir_all(&env.curdir).unwrap();
        fs::create_dir_all(&env.executable_dir).unwrap();
        fs::create_dir_all(env.home_dir.join(".local/bin")).unwrap();
        fs::write(env.executable_dir.join("solstone"), "runtime").unwrap();
        fs::write(env.executable_dir.join("journal"), "runtime").unwrap();
        fs::write(
            wrapper_paths(&env.home_dir).solstone,
            render_wrapper(
                WrapperCommand::Solstone,
                Path::new("/old"),
                &env.executable_dir.join("solstone"),
                &guard_for(Path::new("/old")),
            )
            .unwrap(),
        )
        .unwrap();
        fs::write(
            wrapper_paths(&env.home_dir).legacy_journal,
            render_wrapper_version(
                WrapperCommand::LegacyJournal,
                Path::new("/old"),
                &env.executable_dir.join("journal"),
                Some(&guard_for(Path::new("/old"))),
                WRAPPER_VERSION,
            )
            .unwrap(),
        )
        .unwrap();
        provision_wrappers(&env, Path::new("/journal"), &binding()).unwrap();
        let backups = fs::read_dir(env.backup_dir())
            .unwrap()
            .flatten()
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect::<Vec<_>>();
        assert_eq!(backups.len(), 2);
        assert!(
            backups
                .iter()
                .any(|name| name.starts_with("solstone.old-symlink-"))
        );
        assert!(
            backups
                .iter()
                .any(|name| name.starts_with("journal.old-symlink-"))
        );
        assert!(
            fs::read_to_string(wrapper_paths(&env.home_dir).solstone)
                .unwrap()
                .contains(WRAPPER_MARKER)
        );
        assert!(
            !wrapper_paths(&env.home_dir).legacy_journal.exists(),
            "a recognized journal wrapper is retired when no unit execs it"
        );
        let absent_home = root.join("absent-home");
        let absent = WrapperEnvironment {
            home_dir: absent_home,
            ..env.clone()
        };
        provision_wrappers(&absent, Path::new("/journal"), &binding()).unwrap();
        assert_eq!(
            fs::read_dir(absent.backup_dir()).unwrap().flatten().count(),
            2
        );
    }
    #[test]
    fn backup_failure_aborts_before_wrapper_replacement() {
        let root = root("backup-failure");
        let mut env = environment(&root);
        fs::create_dir_all(&env.curdir).unwrap();
        fs::create_dir_all(env.home_dir.join(".local/bin")).unwrap();
        let old = render_wrapper(
            WrapperCommand::Solstone,
            Path::new("/old"),
            &env.executable_dir.join("solstone"),
            &guard_for(Path::new("/old")),
        )
        .unwrap();
        fs::write(wrapper_paths(&env.home_dir).solstone, &old).unwrap();
        let blocked = root.join("blocked-backups");
        fs::write(&blocked, "not a directory").unwrap();
        env.backup_dir = Some(blocked);
        assert!(provision_wrappers(&env, Path::new("/journal"), &binding()).is_err());
        assert_eq!(
            fs::read_to_string(wrapper_paths(&env.home_dir).solstone).unwrap(),
            old
        );
        assert!(!wrapper_paths(&env.home_dir).legacy_journal.exists());
    }
    #[test]
    fn worktree_leaves_aliases_unwritten() {
        let root = root("worktree");
        let env = environment(&root);
        fs::create_dir_all(&env.curdir).unwrap();
        fs::write(env.curdir.join(".git"), "gitdir: x").unwrap();
        let paths = provision_wrappers(&env, Path::new("/journal"), &binding())
            .unwrap()
            .paths;
        assert!(!paths.solstone.exists() && !paths.legacy_journal.exists());
    }
    #[test]
    fn provision_and_uninstall_leave_a_foreign_file_at_local_bin_sol() {
        let root = root("leave-sol-path");
        let env = environment(&root);
        fs::create_dir_all(&env.curdir).unwrap();
        fs::create_dir_all(&env.executable_dir).unwrap();
        fs::create_dir_all(env.home_dir.join(".local/bin")).unwrap();
        fs::write(env.executable_dir.join("solstone"), "runtime").unwrap();
        fs::write(env.executable_dir.join("journal"), "runtime").unwrap();
        let leftover = env.home_dir.join(".local/bin/sol");
        fs::write(&leftover, "macos-app-owned-or-foreign").unwrap();
        provision_wrappers(&env, Path::new("/journal"), &binding()).unwrap();
        assert_eq!(
            fs::read_to_string(&leftover).unwrap(),
            "macos-app-owned-or-foreign"
        );
        assert!(wrapper_paths(&env.home_dir).solstone.exists());
        uninstall_wrappers(&env, &ProtectedJournals::new(PlatformTag::Linux)).unwrap();
        assert_eq!(
            fs::read_to_string(&leftover).unwrap(),
            "macos-app-owned-or-foreign"
        );
        assert!(!wrapper_paths(&env.home_dir).solstone.exists());
    }
    #[test]
    fn exact_v1_solstone_and_sol_are_backed_up_and_replaced_together() {
        let root = root("v1-sol-companion");
        let mut env = environment(&root);
        env.legacy_replacement = true;
        fs::create_dir_all(&env.curdir).unwrap();
        let legacy_bin = env.home_dir.join(".local/share/uv/tools/solstone/bin");
        let public_bin = env.home_dir.join(".local/bin");
        fs::create_dir_all(&public_bin).unwrap();
        for command in ["solstone", "sol"] {
            let launcher = legacy_bin.join(command);
            write_executable(&launcher, &legacy_python_launcher(command));
            symlink(&launcher, public_bin.join(command)).unwrap();
        }

        provision_wrappers(&env, Path::new("/journal"), &binding()).unwrap();

        assert!(
            fs::read_to_string(public_bin.join("solstone"))
                .unwrap()
                .contains(WRAPPER_MARKER)
        );
        assert!(!public_bin.join("journal").exists());
        assert!(!public_bin.join("sol").exists());
        let backups = fs::read_dir(env.backup_dir())
            .unwrap()
            .flatten()
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect::<Vec<_>>();
        assert!(
            backups
                .iter()
                .any(|name| name.starts_with("solstone.old-symlink-"))
        );
        assert!(
            backups
                .iter()
                .any(|name| name.starts_with("sol.old-symlink-"))
        );
    }

    #[test]
    fn exact_v1_3_31_journal_and_sol_are_backed_up_and_replaced_together() {
        let root = root("v1-app-owned-companion");
        let mut env = environment(&root);
        env.legacy_replacement = true;
        fs::create_dir_all(&env.curdir).unwrap();
        fs::create_dir_all(&env.executable_dir).unwrap();
        for command in ["solstone", "journal"] {
            write_executable(&env.executable_dir.join(command), "runtime");
        }

        let generation = env
            .home_dir
            .join("Library/Application Support/sol/runtime/0.6.24_py20260510_bbd54541379bee6d");
        let legacy_bin = generation.join("bin");
        let legacy_tools = generation.join("tools/solstone/bin");
        let public_bin = env.home_dir.join(".local/bin");
        fs::create_dir_all(&legacy_bin).unwrap();
        fs::create_dir_all(&legacy_tools).unwrap();
        fs::create_dir_all(&public_bin).unwrap();
        for command in ["sol", "journal"] {
            let executable = legacy_tools.join(command);
            write_executable(&executable, "#!/bin/sh\nexit 0\n");
            symlink(&executable, legacy_bin.join(command)).unwrap();
            write_executable(
                &public_bin.join(command),
                &format!(
                    "#!/bin/sh\n# managed-version: app-owned-child\nexec '{}' \"$@\"\n",
                    legacy_bin.join(command).display()
                ),
            );
        }

        provision_wrappers(&env, Path::new("/journal"), &binding()).unwrap();

        assert!(
            fs::read_to_string(public_bin.join("solstone"))
                .unwrap()
                .contains(WRAPPER_MARKER)
        );
        assert!(!public_bin.join("journal").exists());
        assert!(!public_bin.join("sol").exists());
        let backups = fs::read_dir(env.backup_dir())
            .unwrap()
            .flatten()
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect::<Vec<_>>();
        assert!(
            backups
                .iter()
                .any(|name| name.starts_with("journal.old-symlink-"))
        );
        assert!(
            backups
                .iter()
                .any(|name| name.starts_with("sol.old-symlink-"))
        );
    }

    /// Lays down the 1.3.31 app-owned `sol` and `journal` launchers and returns
    /// the public bin directory.
    fn app_owned_v1_launchers(env: &WrapperEnvironment) -> PathBuf {
        let generation = env
            .home_dir
            .join("Library/Application Support/sol/runtime/0.6.24_py20260510_bbd54541379bee6d");
        let legacy_bin = generation.join("bin");
        let public_bin = env.home_dir.join(".local/bin");
        fs::create_dir_all(&legacy_bin).unwrap();
        fs::create_dir_all(&public_bin).unwrap();
        for command in ["sol", "journal"] {
            write_executable(&legacy_bin.join(command), "#!/bin/sh\nexit 0\n");
            write_executable(
                &public_bin.join(command),
                &format!(
                    "#!/bin/sh\n# managed-version: app-owned-child\nexec '{}' \"$@\"\n",
                    legacy_bin.join(command).display()
                ),
            );
        }
        public_bin
    }

    #[test]
    fn retiring_recognized_v1_launchers_backs_them_up_and_writes_no_wrapper() {
        let root = root("retire-v1-launchers");
        let mut env = environment(&root);
        env.legacy_replacement = true;
        let public_bin = app_owned_v1_launchers(&env);

        let removed = retire_legacy_launchers(&env).unwrap();

        assert_eq!(removed.len(), 2, "{removed:?}");
        for command in ["sol", "journal", "solstone"] {
            assert!(
                !public_bin.join(command).exists(),
                "{command} must be gone and no V2 wrapper written"
            );
        }
        let backups = fs::read_dir(env.backup_dir())
            .unwrap()
            .flatten()
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect::<Vec<_>>();
        for command in ["sol", "journal"] {
            assert!(
                backups
                    .iter()
                    .any(|name| name.starts_with(&format!("{command}.old-symlink-"))),
                "missing {command} backup in {backups:?}"
            );
        }
    }

    #[test]
    fn retiring_the_uv_tool_shape_removes_the_symlinks_and_keeps_their_backups() {
        let root = root("retire-v1-uv-tool");
        let mut env = environment(&root);
        env.legacy_replacement = true;
        let legacy_bin = env.home_dir.join(".local/share/uv/tools/solstone/bin");
        let public_bin = env.home_dir.join(".local/bin");
        fs::create_dir_all(&public_bin).unwrap();
        for command in ["solstone", "sol"] {
            let launcher = legacy_bin.join(command);
            write_executable(&launcher, &legacy_python_launcher(command));
            symlink(&launcher, public_bin.join(command)).unwrap();
        }

        let removed = retire_legacy_launchers(&env).unwrap();

        assert_eq!(removed.len(), 2, "{removed:?}");
        for command in ["solstone", "sol", "journal"] {
            assert!(
                !public_bin.join(command).exists() && !public_bin.join(command).is_symlink(),
                "{command} must be gone and no V2 wrapper written"
            );
        }
        for command in ["solstone", "sol"] {
            let backup = fs::read_dir(env.backup_dir())
                .unwrap()
                .flatten()
                .find(|entry| {
                    entry
                        .file_name()
                        .to_string_lossy()
                        .starts_with(&format!("{command}.old-symlink-"))
                })
                .unwrap_or_else(|| panic!("no {command} backup"));
            assert_eq!(
                fs::read_link(backup.path()).unwrap(),
                legacy_bin.join(command)
            );
        }
        // The launchers the symlinks pointed at are the old install's own files.
        assert!(legacy_bin.join("solstone").exists());
    }

    #[test]
    fn retiring_leaves_a_sol_that_belongs_to_a_different_installation() {
        let root = root("retire-v1-other-sol");
        let mut env = environment(&root);
        env.legacy_replacement = true;
        let public_bin = app_owned_v1_launchers(&env);
        // A recognized `sol` from another generation than the recognized `journal`.
        let other = env
            .home_dir
            .join("Library/Application Support/sol/runtime/0.6.25_py20260510_bbd54541379bee6d/bin");
        write_executable(&other.join("sol"), "#!/bin/sh\nexit 0\n");
        let other_sol = format!(
            "#!/bin/sh\n# managed-version: app-owned-child\nexec '{}' \"$@\"\n",
            other.join("sol").display()
        );
        write_executable(&public_bin.join("sol"), &other_sol);

        let removed = retire_legacy_launchers(&env).unwrap();

        assert_eq!(removed, vec![public_bin.join("journal")]);
        assert_eq!(
            fs::read_to_string(public_bin.join("sol")).unwrap(),
            other_sol
        );
    }

    #[test]
    fn an_uninspectable_companion_does_not_strand_a_recognized_sol() {
        let root = root("retire-v1-dangling-companion");
        let mut env = environment(&root);
        env.legacy_replacement = true;
        let public_bin = app_owned_v1_launchers(&env);
        symlink(root.join("gone"), public_bin.join("mlx-vlm-server")).unwrap();

        let removed = retire_legacy_launchers(&env).unwrap();

        assert_eq!(removed.len(), 2, "{removed:?}");
        assert!(!public_bin.join("sol").exists());
        assert!(!public_bin.join("journal").exists());
        assert!(public_bin.join("mlx-vlm-server").is_symlink());
    }

    #[test]
    fn retiring_leaves_everything_it_does_not_recognize_exactly_as_it_is() {
        let root = root("retire-v1-controls");
        let mut env = environment(&root);
        env.legacy_replacement = true;
        let public_bin = app_owned_v1_launchers(&env);
        // An owner-authored `sol`, a V2 wrapper's stand-in and a dangling link.
        write_executable(&public_bin.join("sol"), "#!/bin/sh\necho owner\n");
        write_executable(&public_bin.join("solstone"), "owner solstone");
        symlink(root.join("gone"), public_bin.join("mlx-vlm-server")).unwrap();

        let removed = retire_legacy_launchers(&env).unwrap();

        assert_eq!(removed, vec![public_bin.join("journal")]);
        assert_eq!(
            fs::read_to_string(public_bin.join("sol")).unwrap(),
            "#!/bin/sh\necho owner\n"
        );
        assert_eq!(
            fs::read_to_string(public_bin.join("solstone")).unwrap(),
            "owner solstone"
        );
        assert!(public_bin.join("mlx-vlm-server").is_symlink());

        // With nothing recognized there is nothing to do and nothing is backed up.
        let removed = retire_legacy_launchers(&env).unwrap();
        assert!(removed.is_empty());
    }

    #[test]
    fn legacy_referent_change_is_refused_without_rewriting_the_public_link() {
        let root = root("legacy-referent-race");
        let home = root.join("home");
        let legacy = home.join("v1/bin/solstone");
        let public = home.join(".local/bin/solstone");
        write_executable(&legacy, &legacy_python_launcher("solstone"));
        fs::create_dir_all(public.parent().unwrap()).unwrap();
        symlink(&legacy, &public).unwrap();
        let launcher = legacy_launcher::classify(&home, &public, "solstone")
            .unwrap()
            .unwrap();
        let snapshot = snapshot_path(&public).unwrap();
        fs::write(&legacy, "#!/bin/sh\nexit 9\n").unwrap();
        let error = write_wrappers_and_remove_with(
            &[(public.clone(), "new wrapper".into())],
            &[],
            &[(public.clone(), snapshot)],
            &[LegacyExpectation {
                home,
                path: public.clone(),
                command: "solstone".into(),
                launcher,
            }],
            &mut |from, to| fs::rename(from, to),
        )
        .unwrap_err();
        assert!(error.to_string().contains("changed before replacement"));
        assert!(public.is_symlink());
        assert_eq!(fs::read_link(&public).unwrap(), legacy);
        assert_eq!(fs::read_to_string(public).unwrap(), "#!/bin/sh\nexit 9\n");
    }
    #[test]
    fn atomic_failure_restores_every_snapshot_kind() {
        let root = root("rollback");
        let first = root.join("first");
        let second = root.join("second");
        fs::write(&first, "old").unwrap();
        fs::set_permissions(&first, fs::Permissions::from_mode(0o640)).unwrap();
        symlink("/old-target", &second).unwrap();
        let contents = vec![
            (first.clone(), "new1".into()),
            (second.clone(), "new2".into()),
        ];
        let mut calls = 0;
        assert!(
            write_wrappers_atomically_with(&contents, |from, to| {
                calls += 1;
                if calls == 2 {
                    Err(io::Error::other("fail"))
                } else {
                    fs::rename(from, to)
                }
            })
            .is_err()
        );
        assert_eq!(fs::read_to_string(&first).unwrap(), "old");
        assert_eq!(
            fs::metadata(&first).unwrap().permissions().mode() & 0o777,
            0o640
        );
        assert!(second.is_symlink());
        assert_eq!(fs::read_link(second).unwrap(), PathBuf::from("/old-target"));
        let absent = root.join("absent");
        let file = root.join("file");
        fs::write(&file, "old-file").unwrap();
        fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).unwrap();
        let mut calls = 0;
        assert!(
            write_wrappers_atomically_with(
                &[
                    (absent.clone(), "new-absent".into()),
                    (file.clone(), "new-file".into()),
                ],
                |from, to| {
                    calls += 1;
                    if calls == 2 {
                        Err(io::Error::other("fail"))
                    } else {
                        fs::rename(from, to)
                    }
                }
            )
            .is_err()
        );
        assert!(!absent.exists() && !absent.is_symlink());
        assert_eq!(fs::read_to_string(&file).unwrap(), "old-file");
        assert_eq!(
            fs::metadata(&file).unwrap().permissions().mode() & 0o777,
            0o600
        );
    }

    #[test]
    fn wrapper_lock_blocks_a_second_descriptor_until_the_first_write_lease_releases() {
        let root = root("lock-contention");
        let home = root.join("home");
        let paths = wrapper_paths(&home);
        fs::create_dir_all(paths.solstone.parent().unwrap()).unwrap();
        fs::write(&paths.solstone, "old-solstone").unwrap();
        fs::write(&paths.legacy_journal, "old-journal").unwrap();

        let first_lock = wrapper_lock(&home).expect("first distinct file descriptor lock");
        let rendezvous = Arc::new(Barrier::new(2));
        let (attempt_tx, attempt_rx) = mpsc::channel();
        let (done_tx, done_rx) = mpsc::channel();
        let worker_home = home.clone();
        let worker_paths = paths.clone();
        let worker_rendezvous = Arc::clone(&rendezvous);
        let worker = thread::spawn(move || {
            // The barrier is the rendezvous immediately before the separate
            // descriptor attempts its OS-level exclusive flock.
            worker_rendezvous.wait();
            attempt_tx.send(()).expect("tell owner about lock attempt");
            let _second_lock = wrapper_lock(&worker_home).expect("second descriptor lock");
            write_wrappers_atomically(&[
                (worker_paths.solstone, "new-solstone".into()),
                (worker_paths.legacy_journal, "new-journal".into()),
            ])
            .expect("write after lock release");
            done_tx.send(()).expect("tell owner about completed write");
        });

        rendezvous.wait();
        attempt_rx
            .recv_timeout(Duration::from_secs(1))
            .expect("worker reached its lock attempt");
        assert!(matches!(done_rx.try_recv(), Err(mpsc::TryRecvError::Empty)));
        assert_eq!(fs::read_to_string(&paths.solstone).unwrap(), "old-solstone");
        assert_eq!(
            fs::read_to_string(&paths.legacy_journal).unwrap(),
            "old-journal"
        );

        drop(first_lock);
        done_rx
            .recv_timeout(Duration::from_secs(1))
            .expect("second writer completed after release");
        worker.join().expect("worker thread");
        assert_eq!(fs::read_to_string(&paths.solstone).unwrap(), "new-solstone");
        assert_eq!(
            fs::read_to_string(&paths.legacy_journal).unwrap(),
            "new-journal"
        );
        assert!(
            fs::read_dir(paths.solstone.parent().unwrap())
                .unwrap()
                .flatten()
                .all(|entry| !entry.file_name().to_string_lossy().contains(".tmp-"))
        );
    }
    #[test]
    fn path_provisioning_is_idempotent() {
        let root = root("path");
        let home = root.join("home");
        fs::create_dir_all(&home).unwrap();
        fs::write(home.join(".bashrc"), "# rc\n").unwrap();
        assert!(ensure_user_bin_on_path(&home).contains("added"));
        let first = fs::read(home.join(".bashrc")).unwrap();
        assert_eq!(
            ensure_user_bin_on_path(&home),
            "path: ~/.local/bin already on PATH"
        );
        assert_eq!(fs::read(home.join(".bashrc")).unwrap(), first);
    }

    #[test]
    fn v9_rejects_altered_guard_condition_indent_and_retired_commands() {
        let journal = Path::new("/journal");
        let target = Path::new("/install/bin/solstone");
        let fields = guard_for(journal);
        let rendered = render_wrapper(WrapperCommand::Solstone, journal, target, &fields).unwrap();
        assert!(rendered.contains("# managed-version: 9\n"));
        assert!(
            parse_wrapper(
                WrapperCommand::Solstone,
                &rendered.replace("&& [ -z \"${SOLSTONE_LOCAL_JOURNAL_ROOT:-}\" ]", "")
            )
            .is_none()
        );
        assert!(
            parse_wrapper(
                WrapperCommand::Solstone,
                &rendered.replace(
                    "  : \"${SOLSTONE_JOURNAL:=/journal}\"",
                    ": \"${SOLSTONE_JOURNAL:=/journal}\""
                )
            )
            .is_none()
        );
        assert!(
            parse_wrapper(
                WrapperCommand::Solstone,
                &rendered.replace("\nfi\nSOL_BIN=", "\nSOL_BIN=")
            )
            .is_none()
        );
        // The published v8 comment alias is accepted only for version 8, never v9.
        assert!(
            parse_wrapper(
                WrapperCommand::Solstone,
                &rendered.replacen(
                    "managed by 'solstone journal config'.",
                    "managed by 'journal config'.",
                    1
                )
            )
            .is_none()
        );
        assert!(
            parse_wrapper(
                WrapperCommand::Solstone,
                &rendered.replace("# managed-version: 9\n", "# managed-version: 10\n")
            )
            .is_none()
        );
        assert!(
            render_wrapper_version(
                WrapperCommand::Sol,
                journal,
                Path::new("/install/bin/sol"),
                Some(&fields),
                8
            )
            .is_err()
        );
        assert!(
            render_wrapper_version(
                WrapperCommand::Sol,
                journal,
                Path::new("/install/bin/sol"),
                Some(&fields),
                9
            )
            .is_err()
        );
        let v8_sol =
            render_wrapper_version(WrapperCommand::Solstone, journal, target, Some(&fields), 8)
                .unwrap()
                .replace("# solstone —", "# sol —")
                .replace("/install/bin/solstone", "/install/bin/sol")
                .replace("/.venv/bin/solstone", "/.venv/bin/sol")
                .replace("solstone: ", "sol: ");
        assert!(parse_wrapper(WrapperCommand::Sol, &v8_sol).is_none());
        let v9_sol = rendered
            .replace("# solstone —", "# sol —")
            .replace("/install/bin/solstone", "/install/bin/sol")
            .replace("/.venv/bin/solstone", "/.venv/bin/sol")
            .replace("solstone: ", "sol: ");
        assert!(parse_wrapper(WrapperCommand::Sol, &v9_sol).is_none());
    }

    #[test]
    fn provision_wrappers_upgrades_canonical_and_published_v8_to_v9() {
        for use_published_alias in [false, true] {
            let tag = if use_published_alias {
                "upgrade-published-v8"
            } else {
                "upgrade-canonical-v8"
            };
            let root = root(tag);
            let env = environment(&root);
            fs::create_dir_all(&env.curdir).unwrap();
            fs::create_dir_all(&env.executable_dir).unwrap();
            fs::create_dir_all(env.home_dir.join(".local/bin")).unwrap();
            let target = env.executable_dir.join("solstone");
            fs::write(&target, "runtime").unwrap();
            let v8 = render_wrapper_version(
                WrapperCommand::Solstone,
                Path::new("/journal"),
                &target,
                Some(&guard()),
                8,
            )
            .unwrap();
            let seeded = if use_published_alias {
                v8.replacen(
                    "managed by 'solstone journal config'.",
                    "managed by 'journal config'.",
                    1,
                )
            } else {
                v8
            };
            let paths = wrapper_paths(&env.home_dir);
            fs::write(&paths.solstone, seeded).unwrap();

            provision_wrappers(&env, Path::new("/journal"), &binding()).unwrap();

            let upgraded = fs::read_to_string(&paths.solstone).unwrap();
            assert!(upgraded.contains(WRAPPER_MARKER));
            let parsed = parse_wrapper(WrapperCommand::Solstone, &upgraded).unwrap();
            assert_eq!(parsed.version, 9);
            assert_eq!(parsed.journal, "/journal");
            assert_eq!(parsed.sol_bin, target);
            assert_eq!(fs::read_dir(env.backup_dir()).unwrap().flatten().count(), 1);
        }
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn v9_wrapper_defaults_journal_only_without_socket_port_or_local_root_override() {
        use std::process::Command;

        let root = root("v9-bash-env");
        let journal = root.join("journal");
        let bin_dir = root.join("runtime");
        let stub = bin_dir.join("solstone");
        write_executable(
            &stub,
            "#!/bin/bash\nif [ \"${SOLSTONE_JOURNAL+set}\" = \"set\" ]; then\n  printf 'SET:%s\\n' \"$SOLSTONE_JOURNAL\"\nelse\n  printf 'UNSET\\n'\nfi\n",
        );
        let fields = guard_for(&journal);
        let v9_path = root.join("wrapper-v9");
        let v8_path = root.join("wrapper-v8");
        write_executable(
            &v9_path,
            &render_wrapper(WrapperCommand::Solstone, &journal, &stub, &fields).unwrap(),
        );
        write_executable(
            &v8_path,
            &render_wrapper_version(WrapperCommand::Solstone, &journal, &stub, Some(&fields), 8)
                .unwrap(),
        );

        let run = |wrapper: &Path, vars: &[(&str, &str)]| -> String {
            let mut command = Command::new(wrapper);
            command
                .env_remove("SOLSTONE_JOURNAL")
                .env_remove("SOLSTONE_JOURNAL_SOCKET")
                .env_remove("SOLSTONE_CONVEY_PORT")
                .env_remove("SOLSTONE_LOCAL_JOURNAL_ROOT")
                .env_remove("SOLSTONE_LOCAL_CONVEY_PORT");
            for (key, value) in vars {
                command.env(key, value);
            }
            let output = command.output().expect("execute managed wrapper");
            assert!(
                output.status.success(),
                "wrapper failed: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            String::from_utf8(output.stdout)
                .unwrap()
                .trim_end()
                .to_owned()
        };

        let expected_default = format!("SET:{}", journal.display());
        assert_eq!(run(&v9_path, &[]), expected_default);
        assert_eq!(
            run(&v9_path, &[("SOLSTONE_JOURNAL_SOCKET", "/tmp/link.sock")]),
            "UNSET"
        );
        assert_eq!(
            run(
                &v9_path,
                &[
                    ("SOLSTONE_JOURNAL_SOCKET", "/tmp/link.sock"),
                    ("SOLSTONE_JOURNAL", ""),
                ]
            ),
            "SET:"
        );
        assert_eq!(run(&v9_path, &[("SOLSTONE_CONVEY_PORT", "5015")]), "UNSET");
        assert_eq!(
            run(
                &v9_path,
                &[
                    ("SOLSTONE_JOURNAL_SOCKET", ""),
                    ("SOLSTONE_LOCAL_JOURNAL_ROOT", "/other/journal"),
                ]
            ),
            "UNSET"
        );
        assert_eq!(
            run(
                &v9_path,
                &[
                    ("SOLSTONE_JOURNAL_SOCKET", "/tmp/other.sock"),
                    ("SOLSTONE_JOURNAL", "/explicit/root"),
                ]
            ),
            "SET:/explicit/root"
        );
        assert_eq!(
            run(
                &v9_path,
                &[
                    ("SOLSTONE_CONVEY_PORT", "5015"),
                    ("SOLSTONE_JOURNAL", "/explicit/root"),
                ]
            ),
            "SET:/explicit/root"
        );
        assert_eq!(
            run(&v9_path, &[("SOLSTONE_JOURNAL", "/explicit/root")]),
            "SET:/explicit/root"
        );
        // Falsification control: v8 injects the default journal even with an explicit socket.
        assert_eq!(
            run(&v8_path, &[("SOLSTONE_JOURNAL_SOCKET", "/tmp/link.sock")]),
            expected_default
        );
    }
}

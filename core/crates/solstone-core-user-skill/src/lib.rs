// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use serde::{Deserialize, Serialize};
use solstone_core_cli_copy::{ENGLISH, MessageDetail, display_for};
use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

pub use solstone_core_skill_state::{
    USER_SKILL_AGENTS, USER_SKILL_NAME, UserSkillAgent, user_skill_paths, user_skills_lock_path,
    user_skills_state_path,
};
const USER_SKILLS_STATE_SCHEMA: u32 = 1;
const USER_SKILLS_LOCK_TIMEOUT: Duration = Duration::from_secs(2);
const USER_SKILLS_LOCK_POLL_INTERVAL: Duration = Duration::from_millis(10);

/// Resolve the owner's absolute home directory across Unix and Windows.
///
/// Explicit non-empty `HOME` takes precedence; empty or unset `HOME` falls
/// back to the native platform home directory (`USERPROFILE` on Windows).
pub fn resolve_user_skill_home() -> Option<PathBuf> {
    let home_env = std::env::var_os("HOME");
    let non_empty_home = home_env.as_deref().filter(|value| !value.is_empty());
    let native = non_empty_home.is_none().then(std::env::home_dir).flatten();
    resolve_user_skill_home_from(home_env.as_deref(), native.as_deref())
}

pub fn resolve_user_skill_home_from(
    home_env: Option<&OsStr>,
    native_home: Option<&Path>,
) -> Option<PathBuf> {
    let effective_env = home_env.filter(|value| !value.is_empty());
    let resolved = solstone_core_journal::discover_home(effective_env, native_home).ok()?;
    resolved.is_absolute().then_some(resolved)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct UserSkillsState {
    schema: u32,
    #[serde(default)]
    seeded: BTreeSet<String>,
    #[serde(default)]
    opted_out: BTreeSet<String>,
}

impl Default for UserSkillsState {
    fn default() -> Self {
        Self {
            schema: USER_SKILLS_STATE_SCHEMA,
            seeded: BTreeSet::new(),
            opted_out: BTreeSet::new(),
        }
    }
}

#[derive(Debug)]
pub enum UserSkillsStateError {
    ProtectedOverlap(PathBuf),
    Io(io::Error),
    Corrupt(String),
}

impl std::fmt::Display for UserSkillsStateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ProtectedOverlap(path) => {
                write!(
                    f,
                    "refused to touch user-skills state overlapping a protected journal: {}",
                    path.display()
                )
            }
            Self::Io(error) => write!(f, "{error}"),
            Self::Corrupt(detail) => write!(f, "invalid user-skills state: {detail}"),
        }
    }
}

impl std::error::Error for UserSkillsStateError {}

struct LockedUserSkillsState {
    _lock: File,
    state_path: PathBuf,
    state: UserSkillsState,
}

impl LockedUserSkillsState {
    fn open(guard: &UserSkillGuard, home: &Path) -> Result<Self, UserSkillsStateError> {
        Self::open_with_timeout(guard, home, USER_SKILLS_LOCK_TIMEOUT)
    }

    fn open_with_timeout(
        guard: &UserSkillGuard,
        home: &Path,
        timeout: Duration,
    ) -> Result<Self, UserSkillsStateError> {
        let state_path = user_skills_state_path(home);
        let lock_path = user_skills_lock_path(home);
        let state_dir = state_path
            .parent()
            .ok_or_else(|| UserSkillsStateError::Corrupt("missing state parent".to_owned()))?;
        for path in [state_dir, &state_path, &lock_path] {
            if guard.allows(path).is_err() {
                return Err(UserSkillsStateError::ProtectedOverlap(path.to_path_buf()));
            }
        }
        fs::create_dir_all(state_dir).map_err(UserSkillsStateError::Io)?;
        if guard.allows(&state_path).is_err() || guard.allows(&lock_path).is_err() {
            return Err(UserSkillsStateError::ProtectedOverlap(state_path));
        }
        if let Ok(meta) = fs::symlink_metadata(&lock_path)
            && meta.file_type().is_symlink()
        {
            return Err(UserSkillsStateError::Corrupt(
                "user-skills lock path must not be a symlink".to_owned(),
            ));
        }
        let lock_file = open_lock_file_0600(&lock_path).map_err(UserSkillsStateError::Io)?;
        acquire_user_skills_lock(&lock_file, timeout).map_err(UserSkillsStateError::Io)?;
        let state = read_user_skills_state(&state_path)?;
        Ok(Self {
            _lock: lock_file,
            state_path,
            state,
        })
    }

    fn save(&self, guard: &UserSkillGuard) -> Result<(), UserSkillsStateError> {
        if guard.allows(&self.state_path).is_err() {
            return Err(UserSkillsStateError::ProtectedOverlap(
                self.state_path.clone(),
            ));
        }
        if let Ok(meta) = fs::symlink_metadata(&self.state_path)
            && (meta.file_type().is_symlink() || !meta.file_type().is_file())
        {
            return Err(UserSkillsStateError::Corrupt(
                "user-skills state path must be a regular file".to_owned(),
            ));
        }
        let mut bytes = serde_json::to_vec_pretty(&self.state)
            .map_err(|error| UserSkillsStateError::Corrupt(error.to_string()))?;
        bytes.push(b'\n');
        let temp = temp_path(&self.state_path);
        if guard.allows(&temp).is_err() {
            return Err(UserSkillsStateError::ProtectedOverlap(temp));
        }
        let result = (|| -> io::Result<()> {
            let mut output = create_temp_file_0600(&temp)?;
            output.write_all(&bytes)?;
            output.sync_all()?;
            drop(output);
            set_mode_0600(&temp)?;
            fs::rename(&temp, &self.state_path)
        })();
        if result.is_err() {
            let _ = fs::remove_file(&temp);
        }
        result.map_err(UserSkillsStateError::Io)
    }
}

fn acquire_user_skills_lock(file: &File, timeout: Duration) -> io::Result<()> {
    let deadline = Instant::now() + timeout;
    loop {
        match file.try_lock() {
            Ok(()) => return Ok(()),
            Err(TryLockError::WouldBlock) => {
                if Instant::now() >= deadline {
                    return Err(io::Error::new(
                        io::ErrorKind::TimedOut,
                        "timed out waiting for user-skills state lock",
                    ));
                }
                std::thread::sleep(USER_SKILLS_LOCK_POLL_INTERVAL);
            }
            Err(TryLockError::Error(error)) => return Err(error),
        }
    }
}

fn read_user_skills_state(path: &Path) -> Result<UserSkillsState, UserSkillsStateError> {
    match fs::symlink_metadata(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Ok(UserSkillsState::default());
        }
        Err(error) => return Err(UserSkillsStateError::Io(error)),
        Ok(meta) => {
            if meta.file_type().is_symlink() || !meta.file_type().is_file() {
                return Err(UserSkillsStateError::Corrupt(
                    "state file is not a regular file".to_owned(),
                ));
            }
        }
    }
    let bytes = fs::read(path).map_err(UserSkillsStateError::Io)?;
    let parsed: UserSkillsState = serde_json::from_slice(&bytes)
        .map_err(|error| UserSkillsStateError::Corrupt(error.to_string()))?;
    if parsed.schema != USER_SKILLS_STATE_SCHEMA {
        return Err(UserSkillsStateError::Corrupt(format!(
            "unsupported schema {}",
            parsed.schema
        )));
    }
    Ok(parsed)
}

/// Record that the owner explicitly installed the skill for `agent_names`,
/// clearing any prior opt-out so future refreshes keep it current.
pub fn record_user_skills_installed(
    guard: &UserSkillGuard,
    home: &Path,
    agent_names: &[&str],
) -> Result<(), UserSkillsStateError> {
    if agent_names.is_empty() {
        return Ok(());
    }
    let mut locked = LockedUserSkillsState::open(guard, home)?;
    let mut changed = false;
    for &name in agent_names {
        if locked.state.opted_out.remove(name) {
            changed = true;
        }
        if locked.state.seeded.insert(name.to_owned()) {
            changed = true;
        }
    }
    if changed || !locked.state_path.exists() {
        locked.save(guard)?;
    }
    Ok(())
}

/// Record that the owner explicitly uninstalled the skill for `agent_names`,
/// preventing startup backfill from recreating it until reinstalled.
pub fn record_user_skills_uninstalled(
    guard: &UserSkillGuard,
    home: &Path,
    agent_names: &[&str],
) -> Result<(), UserSkillsStateError> {
    if agent_names.is_empty() {
        return Ok(());
    }
    let mut locked = LockedUserSkillsState::open(guard, home)?;
    let mut changed = false;
    for &name in agent_names {
        if locked.state.opted_out.insert(name.to_owned()) {
            changed = true;
        }
    }
    if changed || !locked.state_path.exists() {
        locked.save(guard)?;
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UserSkillMode {
    Install,
    Refresh,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UserSkillSync<E = String> {
    Installed,
    Replaced,
    Unchanged,
    Ineligible, // refresh only: not our skill; no warn
    Preserved,  // overlap or unknown evidence; caller warns
    Failed(E),
}

impl UserSkillSync<MessageDetail> {
    fn into_source(self) -> UserSkillSync {
        match self {
            Self::Failed(detail) => UserSkillSync::Failed(detail.to_string()),
            Self::Installed => UserSkillSync::Installed,
            Self::Replaced => UserSkillSync::Replaced,
            Self::Unchanged => UserSkillSync::Unchanged,
            Self::Ineligible => UserSkillSync::Ineligible,
            Self::Preserved => UserSkillSync::Preserved,
        }
    }
}

static COUNTER: AtomicU64 = AtomicU64::new(0);

#[cfg(feature = "test-hooks")]
type CopyFault = fn() -> io::Result<()>;

#[cfg(feature = "test-hooks")]
thread_local! {
    static COPY_FAULT: std::cell::RefCell<Option<CopyFault>> = const { std::cell::RefCell::new(None) };
}

#[cfg(feature = "test-hooks")]
pub fn set_user_skill_copy_fault(fault: Option<fn() -> io::Result<()>>) {
    COPY_FAULT.with(|cell| {
        *cell.borrow_mut() = fault;
    });
}

#[cfg(feature = "test-hooks")]
fn trigger_copy_fault() -> io::Result<()> {
    COPY_FAULT.with(|cell| {
        if let Some(fault) = *cell.borrow() {
            fault()
        } else {
            Ok(())
        }
    })
}

#[cfg(not(feature = "test-hooks"))]
fn trigger_copy_fault() -> io::Result<()> {
    Ok(())
}

pub struct UserSkillGuard {
    protected_journals: solstone_core_installation_identity::ProtectedJournals,
    platform: solstone_core_installation_identity::PlatformTag,
}

/// Locate the bundled solstone talent directory.
pub fn bundled_user_skill_dir() -> io::Result<PathBuf> {
    let exe = std::env::current_exe()?;
    let exe_dir = exe.parent().ok_or_else(|| {
        io::Error::new(io::ErrorKind::NotFound, "executable directory unavailable")
    })?;
    let root = solstone_core_journal::resolve_installation_root_from_executable_dir(exe_dir)
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                "installation root unavailable from executable directory",
            )
        })?;
    let skill_dir = root.join("solstone/talent/solstone");
    let skill_file = skill_dir.join("SKILL.md");
    if !skill_file.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!("bundled skill file not found at {}", skill_file.display()),
        ));
    }
    Ok(skill_dir)
}

/// Determine the selected journal path for user skill installation.
pub fn selected_journal_for_install(home: &Path) -> Result<PathBuf, String> {
    selected_journal_for_install_detailed(home).map_err(|detail| detail.to_string())
}

pub fn selected_journal_for_install_detailed(home: &Path) -> Result<PathBuf, MessageDetail> {
    if !home.is_absolute() {
        return Err(MessageDetail::message(
            "journal.cli.sol.skills.home.absolute",
            [],
        ));
    }
    let config_val = match solstone_core_journal::read_config_journal(home) {
        Ok(val) => val,
        Err(e) => {
            return Err(MessageDetail::message(
                "journal.cli.sol.skills.config.decode",
                [("kind", &(format!("{e:?}")))],
            ));
        }
    };
    let env_val = std::env::var_os("SOLSTONE_JOURNAL");
    let env_opt = env_val.as_deref().filter(|s| !s.is_empty());
    let resolved =
        solstone_core_journal::resolve_journal_path(env_opt, config_val.as_deref(), None, home);
    if !resolved.path.is_absolute() {
        return Err(MessageDetail::message(
            "journal.cli.sol.skills.journal.resolved",
            [],
        ));
    }
    Ok(resolved.path)
}

/// Build a journal mutation guard ensuring no write touches any protected journal.
pub fn guard_user_skill_mutation(
    home: &Path,
    selected_journal: &Path,
) -> Result<UserSkillGuard, String> {
    guard_user_skill_mutation_detailed(home, selected_journal).map_err(|detail| detail.to_string())
}

pub fn guard_user_skill_mutation_detailed(
    home: &Path,
    selected_journal: &Path,
) -> Result<UserSkillGuard, MessageDetail> {
    if !home.is_absolute() {
        return Err(MessageDetail::message(
            "journal.cli.sol.skills.home.absolute",
            [],
        ));
    }
    if !selected_journal.is_absolute() {
        return Err(MessageDetail::message(
            "journal.cli.sol.skills.journal.absolute",
            [],
        ));
    }
    let owner = solstone_core_installation_identity::OwnerBase::at_home(
        home.to_path_buf(),
        solstone_core_installation_identity::PlatformTag::current(),
    )
    .map_err(|e| {
        e.message_detail().context_with(
            "journal.cli.sol.skills.owner.base",
            [("path", &home.display())],
        )
    })?;

    let exe = std::env::current_exe().map_err(|e| {
        MessageDetail::message("journal.cli.sol.skills.exe.current", [("error", &(e))])
    })?;
    let exe_dir = exe
        .parent()
        .ok_or_else(|| MessageDetail::message("journal.cli.sol.skills.exe.parent", []))?;
    let id_root = solstone_core_journal::resolve_identity_root_from_executable_dir(exe_dir)
        .unwrap_or_else(|| exe_dir.to_path_buf());
    let root_token =
        solstone_core_installation_identity::root_token_from_path(&id_root).map_err(|e| {
            e.message_detail().context_with(
                "journal.cli.sol.skills.identity.root",
                [("path", &id_root.display())],
            )
        })?;

    let census = solstone_core_installation_identity::read_installation_journal_census(
        &owner,
        &root_token,
        false,
    )
    .map_err(|e| {
        e.message_detail()
            .context("journal.cli.sol.skills.identity.census")
    })?;

    if !census.registry_known {
        return Err(MessageDetail::message(
            "journal.cli.sol.skills.registry.unknown",
            [],
        ));
    }

    let mut protected_journals =
        solstone_core_installation_identity::ProtectedJournals::new(owner.platform());
    protected_journals.insert(selected_journal.to_path_buf());
    for record in &census.records {
        protected_journals.insert(record.journal_token.to_path_buf());
    }

    Ok(UserSkillGuard {
        protected_journals,
        platform: owner.platform(),
    })
}

fn io_detail(error: io::Error) -> MessageDetail {
    match error.downcast::<MessageDetail>() {
        Ok(detail) => detail,
        Err(external) => external.to_string().into(),
    }
}

impl UserSkillGuard {
    /// Verify whether a destination path is allowed to be mutated.
    pub fn allows(&self, path: &Path) -> Result<(), String> {
        self.allows_detailed(path)
            .map_err(|detail| detail.to_string())
    }

    pub fn allows_detailed(&self, path: &Path) -> Result<(), MessageDetail> {
        if !path.is_absolute() {
            return Err(MessageDetail::message(
                "journal.cli.sol.skills.path.absolute",
                [],
            ));
        }
        if self.protected_journals.overlaps(path) {
            return Err(MessageDetail::message(
                "journal.cli.sol.skills.path.overlap",
                [("path", &(path.display()))],
            ));
        }

        // Walk up with symlink_metadata until an existing component (a symlink counts)
        let mut cursor = path.to_path_buf();
        let mut suffix_components = Vec::new();
        while !cursor.as_os_str().is_empty() {
            match fs::symlink_metadata(&cursor) {
                Ok(_) => break,
                Err(e) if e.kind() == io::ErrorKind::NotFound => {
                    if let Some(file_name) = cursor.file_name() {
                        suffix_components.push(file_name.to_os_string());
                        cursor.pop();
                    } else {
                        break;
                    }
                }
                Err(e) => {
                    return Err(MessageDetail::message(
                        "journal.cli.sol.skills.path.inspect",
                        [("path", &(cursor.display())), ("error", &(e))],
                    ));
                }
            }
        }
        if cursor.as_os_str().is_empty() {
            return Err(MessageDetail::message(
                "journal.cli.sol.skills.path.ancestor.absent",
                [("path", &(path.display()))],
            ));
        }
        let canonical_ancestor = fs::canonicalize(&cursor).map_err(|e| {
            MessageDetail::message(
                "journal.cli.sol.skills.path.canonical",
                [("path", &(cursor.display())), ("error", &(e))],
            )
        })?;
        let mut resolved_path = canonical_ancestor;
        for comp in suffix_components.into_iter().rev() {
            resolved_path.push(comp);
        }

        if self.protected_journals.overlaps(&resolved_path) {
            return Err(MessageDetail::message(
                "journal.cli.sol.skills.path.resolved.overlap",
                [("path", &(resolved_path.display()))],
            ));
        }
        Ok(())
    }

    /// Synchronize the user skill into the destination path.
    pub fn sync(&self, source: &Path, target: &Path, mode: UserSkillMode) -> UserSkillSync {
        self.sync_detailed(source, target, mode, ENGLISH)
            .into_source()
    }

    pub fn sync_detailed(
        &self,
        source: &Path,
        target: &Path,
        mode: UserSkillMode,
        locale: &str,
    ) -> UserSkillSync<MessageDetail> {
        if self.allows(target).is_err() {
            return UserSkillSync::Preserved;
        }
        match solstone_core_skill_state::user_skill_copy_matches(source, source) {
            Ok(true) => {}
            Ok(false) => {
                return UserSkillSync::Failed(MessageDetail::message(
                    "journal.cli.sol.skills.bundle.linked",
                    [],
                ));
            }
            Err(e) => return UserSkillSync::Failed(io_detail(e)),
        }

        let target_parent = match target.parent() {
            Some(p) => p,
            None => {
                return UserSkillSync::Failed(MessageDetail::message(
                    "journal.cli.sol.skills.target.parent",
                    [],
                ));
            }
        };

        let count = COUNTER.fetch_add(1, Ordering::Relaxed);
        let staging_name = format!(".solstone_staging_{}_{}.tmp", std::process::id(), count);
        let staging_dir = target_parent.join(staging_name);

        if self.allows(&staging_dir).is_err() {
            return UserSkillSync::Preserved;
        }

        let target_meta = fs::symlink_metadata(target);
        let target_exists = target_meta.is_ok();

        if mode == UserSkillMode::Refresh {
            match target_meta {
                Err(e) if e.kind() == io::ErrorKind::NotFound => {
                    return UserSkillSync::Ineligible;
                }
                Err(e) => return UserSkillSync::Failed(io_detail(e)),
                Ok(meta) => {
                    let file_type = meta.file_type();
                    if file_type.is_symlink() {
                        let link_target = match fs::read_link(target) {
                            Ok(t) if t.is_absolute() => t,
                            Ok(t) => target_parent.join(t),
                            Err(e) => return UserSkillSync::Failed(io_detail(e)),
                        };
                        let bundled = match bundled_user_skill_dir() {
                            Ok(b) => b,
                            Err(e) => return UserSkillSync::Failed(io_detail(e)),
                        };
                        let is_windows = self.platform
                            == solstone_core_installation_identity::PlatformTag::Windows;
                        if !solstone_core_installation_identity::same_protected_place(
                            &link_target,
                            &bundled,
                            is_windows,
                        ) {
                            return UserSkillSync::Ineligible;
                        }
                    } else if file_type.is_dir() {
                        let skill_md = target.join("SKILL.md");
                        match fs::symlink_metadata(&skill_md) {
                            Ok(sm_meta) => {
                                if sm_meta.file_type().is_symlink()
                                    || !sm_meta.file_type().is_file()
                                {
                                    return UserSkillSync::Ineligible;
                                }
                            }
                            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                                return UserSkillSync::Ineligible;
                            }
                            Err(e) => return UserSkillSync::Failed(io_detail(e)),
                        }
                        match fs::read(&skill_md) {
                            Ok(bytes) => match check_skill_md_name(&bytes) {
                                SkillMdCheck::MatchesSolstone => {}
                                SkillMdCheck::Ineligible => return UserSkillSync::Ineligible,
                                SkillMdCheck::InvalidUtf8(err) => {
                                    return UserSkillSync::Failed(MessageDetail::message(
                                        "journal.cli.sol.skills.file.utf",
                                        [("error", &(err))],
                                    ));
                                }
                            },
                            Err(e) => return UserSkillSync::Failed(io_detail(e)),
                        }
                        if let Err(e) =
                            solstone_core_skill_state::validate_user_skill_copy_entries(target)
                        {
                            return UserSkillSync::Failed(io_detail(e));
                        }
                        match solstone_core_skill_state::user_skill_copy_matches(source, target) {
                            Ok(true) => return UserSkillSync::Unchanged,
                            Ok(false) => {}
                            Err(e) => return UserSkillSync::Failed(io_detail(e)),
                        }
                    } else {
                        return UserSkillSync::Ineligible;
                    }
                }
            }
        } else {
            // Mode is Install
            let is_regular_dir = match &target_meta {
                Ok(meta) => meta.file_type().is_dir() && !meta.file_type().is_symlink(),
                Err(_) => false,
            };
            if is_regular_dir {
                if let Err(e) = solstone_core_skill_state::validate_user_skill_copy_entries(target)
                {
                    return UserSkillSync::Failed(io_detail(e));
                }
                match solstone_core_skill_state::user_skill_copy_matches(source, target) {
                    Ok(true) => return UserSkillSync::Unchanged,
                    Ok(false) => {}
                    Err(e) => return UserSkillSync::Failed(io_detail(e)),
                }
            }
            if !target_parent.exists() {
                match fs::create_dir(target_parent) {
                    Ok(()) => {}
                    Err(e) => return UserSkillSync::Failed(io_detail(e)),
                }
            }
        }

        if let Err(e) = fs::create_dir(&staging_dir) {
            return UserSkillSync::Failed(io_detail(e));
        }

        if let Err(e) = copy_tree_to_staging(source, &staging_dir) {
            let _ = fs::remove_dir_all(&staging_dir);
            return UserSkillSync::Failed(io_detail(e));
        }

        let aside_name = format!(
            ".solstone_aside_{}_{}.tmp",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        );
        let aside_dir = target_parent.join(aside_name);

        self.publish_staged_skill(&staging_dir, target, &aside_dir, target_exists, locale)
    }

    fn publish_staged_skill(
        &self,
        staging_dir: &Path,
        target: &Path,
        aside_dir: &Path,
        target_exists: bool,
        locale: &str,
    ) -> UserSkillSync<MessageDetail> {
        if self.allows(target).is_err() || self.allows(staging_dir).is_err() {
            return UserSkillSync::Preserved;
        }
        if target_exists {
            // Reserve a guarded container exclusively. Renaming onto a predictable
            // sibling directory could otherwise replace somebody else's empty tree.
            if self.allows(aside_dir).is_err() {
                let _ = fs::remove_dir_all(staging_dir);
                return UserSkillSync::Preserved;
            }
            if let Err(e) = fs::create_dir(aside_dir) {
                let _ = fs::remove_dir_all(staging_dir);
                return UserSkillSync::Failed(io_detail(e));
            }
            let previous = aside_dir.join("previous");
            if let Err(e) = fs::rename(target, &previous) {
                let _ = fs::remove_dir(aside_dir);
                let _ = fs::remove_dir_all(staging_dir);
                return UserSkillSync::Failed(io_detail(e));
            }
            if let Err(e) = fs::rename(staging_dir, target) {
                let rollback = fs::rename(&previous, target);
                let _ = fs::remove_dir_all(staging_dir);
                return match rollback {
                    Ok(()) => {
                        let _ = fs::remove_dir(aside_dir);
                        UserSkillSync::Failed(io_detail(e))
                    }
                    Err(rollback_error) => UserSkillSync::Failed(MessageDetail::message(
                        "journal.cli.sol.skills.publish.rollback",
                        [
                            ("error", &(e)),
                            ("restore", &(rollback_error)),
                            ("path", &(previous.display())),
                        ],
                    )),
                };
            }
            // Publication committed the complete new tree. Cleanup can partially
            // remove the backup, so it must never roll that partial tree back over it.
            if let Err(e) = fs::remove_dir_all(aside_dir) {
                log::warn!(
                    "{}",
                    display_for(
                        locale,
                        "journal.cli.sol.skills.cleanup.failed",
                        [
                            ("path", &(target.display())),
                            ("backup", &(aside_dir.display())),
                            ("error", &(e))
                        ]
                    )
                );
            }
            UserSkillSync::Replaced
        } else {
            if let Err(e) = fs::rename(staging_dir, target) {
                let _ = fs::remove_dir_all(staging_dir);
                return UserSkillSync::Failed(io_detail(e));
            }
            UserSkillSync::Installed
        }
    }
}

/// Inspect, backfill unseeded agents, and refresh installed user skills across
/// `.claude`, `.codex`, `.gemini`, and `.agents`.
pub fn refresh_installed_user_skills(home: &Path, selected_journal: &Path) {
    let bundled = match bundled_user_skill_dir() {
        Ok(b) => b,
        Err(e) => {
            log::warn!("refresh user skills: bundled skill directory unavailable: {e}");
            return;
        }
    };
    refresh_user_skills_from(&bundled, home, selected_journal);
}

/// Refresh and backfill user skills from an explicit bundled skill source.
pub fn refresh_user_skills_from(bundled: &Path, home: &Path, selected_journal: &Path) {
    refresh_user_skills_from_with_timeout(
        bundled,
        home,
        selected_journal,
        USER_SKILLS_LOCK_TIMEOUT,
    );
}

fn refresh_user_skills_from_with_timeout(
    bundled: &Path,
    home: &Path,
    selected_journal: &Path,
    lock_timeout: Duration,
) {
    let present_agents: Vec<UserSkillAgent> = USER_SKILL_AGENTS
        .into_iter()
        .filter(|agent| {
            let parent = home.join(agent.parent_dir);
            fs::symlink_metadata(&parent).is_ok() && parent.is_dir()
        })
        .collect();
    if present_agents.is_empty() {
        return;
    }
    let guard = match guard_user_skill_mutation(home, selected_journal) {
        Ok(g) => g,
        Err(e) => {
            log::warn!("refresh user skills: mutation guard unavailable: {e}");
            return;
        }
    };
    let mut locked_state =
        match LockedUserSkillsState::open_with_timeout(&guard, home, lock_timeout) {
            Ok(state) => Some(state),
            Err(e) => {
                log::warn!(
                    "refresh user skills: state unavailable, falling back to refresh-only: {e}"
                );
                None
            }
        };
    let mut state_dirty = false;
    for agent in present_agents {
        let target = home.join(agent.skills_dir).join(USER_SKILL_NAME);
        // Use symlink_metadata (not Path::exists) so a dangling foreign symlink
        // is seen as present and preserved rather than overwritten.
        let outcome = match fs::symlink_metadata(&target) {
            Ok(_) => guard.sync(bundled, &target, UserSkillMode::Refresh),
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                let should_backfill = locked_state.as_ref().is_some_and(|locked| {
                    !locked.state.seeded.contains(agent.name)
                        && !locked.state.opted_out.contains(agent.name)
                });
                if !should_backfill {
                    UserSkillSync::Ineligible
                } else {
                    guard.sync(bundled, &target, UserSkillMode::Install)
                }
            }
            Err(e) => UserSkillSync::Failed(e.to_string()),
        };
        match outcome {
            UserSkillSync::Failed(e) => {
                log::warn!(
                    "refresh user skills: failed to sync {}: {e}",
                    target.display()
                );
            }
            UserSkillSync::Preserved => {
                log::warn!(
                    "refresh user skills: preserved {} due to journal overlap or unknown state",
                    target.display()
                );
            }
            UserSkillSync::Unchanged | UserSkillSync::Installed | UserSkillSync::Replaced => {
                if let Some(locked) = locked_state.as_mut()
                    && locked.state.seeded.insert(agent.name.to_owned())
                {
                    state_dirty = true;
                }
            }
            UserSkillSync::Ineligible => {}
        }
    }
    if state_dirty
        && let Some(locked) = locked_state.as_ref()
        && let Err(e) = locked.save(&guard)
    {
        log::warn!("refresh user skills: failed to persist state: {e}");
    }
}

enum SkillMdCheck {
    MatchesSolstone,
    Ineligible,
    InvalidUtf8(String),
}

fn check_skill_md_name(bytes: &[u8]) -> SkillMdCheck {
    let text = match std::str::from_utf8(bytes) {
        Ok(text) => text,
        Err(e) => return SkillMdCheck::InvalidUtf8(e.to_string()),
    };
    let mut lines = text.lines();
    if lines.next() != Some("---") {
        return SkillMdCheck::Ineligible;
    }
    #[derive(serde::Deserialize)]
    struct SkillHeader {
        name: String,
    }
    let mut frontmatter = String::new();
    for line in lines {
        if line == "---" {
            return match serde_yaml_ng::from_str::<SkillHeader>(&frontmatter) {
                Ok(header) if header.name == "solstone" => SkillMdCheck::MatchesSolstone,
                _ => SkillMdCheck::Ineligible,
            };
        }
        frontmatter.push_str(line);
        frontmatter.push('\n');
    }
    SkillMdCheck::Ineligible
}

fn copy_tree_to_staging(src: &Path, dst: &Path) -> io::Result<()> {
    let mut wrote_first_file = false;
    copy_tree_inner(src, dst, &mut wrote_first_file)?;
    if !wrote_first_file {
        trigger_copy_fault()?;
    }
    Ok(())
}

fn copy_tree_inner(src: &Path, dst: &Path, wrote_first_file: &mut bool) -> io::Result<()> {
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let src_path = entry.path();
        let meta = fs::symlink_metadata(&src_path)?;
        let file_type = meta.file_type();
        let dst_path = dst.join(entry.file_name());

        if file_type.is_symlink() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                MessageDetail::message("journal.cli.sol.skills.copy.symlink", []),
            ));
        } else if file_type.is_dir() {
            fs::create_dir_all(&dst_path)?;
            copy_tree_inner(&src_path, &dst_path, wrote_first_file)?;
        } else if file_type.is_file() {
            copy_file_0600(&src_path, &dst_path)?;
            if !*wrote_first_file {
                *wrote_first_file = true;
                trigger_copy_fault()?;
            }
        } else {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                MessageDetail::message("journal.cli.sol.skills.copy.special", []),
            ));
        }
    }
    Ok(())
}

fn copy_file_0600(src: &Path, dst: &Path) -> io::Result<()> {
    if let Some(parent) = dst.parent() {
        fs::create_dir_all(parent)?;
    }
    let temp = temp_path(dst);
    let result = (|| {
        let mut input = File::open(src)?;
        let mut output = create_temp_file_0600(&temp)?;
        let mut buffer = Vec::new();
        input.read_to_end(&mut buffer)?;
        output.write_all(&buffer)?;
        output.sync_all()?;
        drop(output);
        set_mode_0600(&temp)?;
        fs::rename(&temp, dst)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}

fn temp_path(dst: &Path) -> PathBuf {
    let count = COUNTER.fetch_add(1, Ordering::Relaxed);
    let name = format!(".tmp_{}_{}.tmp", std::process::id(), count);
    dst.parent().unwrap_or_else(|| Path::new(".")).join(name)
}

#[cfg(unix)]
fn open_lock_file_0600(path: &Path) -> io::Result<File> {
    use std::os::unix::fs::OpenOptionsExt;
    OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .open(path)
}

#[cfg(not(unix))]
fn open_lock_file_0600(path: &Path) -> io::Result<File> {
    OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)
}

#[cfg(unix)]
fn create_temp_file_0600(path: &Path) -> io::Result<File> {
    use std::os::unix::fs::OpenOptionsExt;
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)
}

#[cfg(not(unix))]
fn create_temp_file_0600(path: &Path) -> io::Result<File> {
    OpenOptions::new().write(true).create_new(true).open(path)
}

#[cfg(unix)]
fn set_mode_0600(path: &Path) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(0o600))
}

#[cfg(not(unix))]
fn set_mode_0600(_path: &Path) -> io::Result<()> {
    Ok(())
}

#[cfg(test)]
mod header_tests {
    use super::{
        SkillMdCheck, USER_SKILL_AGENTS, check_skill_md_name, resolve_user_skill_home_from,
    };
    use std::ffi::OsStr;
    use std::path::Path;

    #[test]
    fn resolve_home_treats_empty_home_as_absent_and_requires_absolute() {
        let fallback = if cfg!(windows) {
            Path::new(r"C:\Users\owner")
        } else {
            Path::new("/home/owner")
        };
        let explicit = if cfg!(windows) {
            Path::new(r"C:\Users\explicit")
        } else {
            Path::new("/home/explicit")
        };
        assert_eq!(
            resolve_user_skill_home_from(Some(OsStr::new("")), Some(fallback)),
            Some(fallback.to_path_buf())
        );
        assert_eq!(
            resolve_user_skill_home_from(None, Some(fallback)),
            Some(fallback.to_path_buf())
        );
        assert_eq!(
            resolve_user_skill_home_from(Some(explicit.as_os_str()), Some(fallback)),
            Some(explicit.to_path_buf())
        );
        assert_eq!(
            resolve_user_skill_home_from(Some(OsStr::new("relative/home")), None),
            None
        );
        assert_eq!(resolve_user_skill_home_from(None, None), None);
    }

    #[test]
    fn canonical_agents_include_agents_dir() {
        let names: Vec<&str> = USER_SKILL_AGENTS.iter().map(|a| a.name).collect();
        assert_eq!(names, vec!["claude", "codex", "gemini", "agents"]);
    }

    #[test]
    fn bundled_solstone_skill_keeps_solstone_header_name() {
        let skill_path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../payload/solstone/talent/solstone/SKILL.md");
        let skill = std::fs::read(&skill_path)
            .unwrap_or_else(|e| panic!("read {}: {e}", skill_path.display()));
        assert!(matches!(
            check_skill_md_name(&skill),
            SkillMdCheck::MatchesSolstone
        ));
    }

    #[test]
    fn only_an_unambiguous_top_level_solstone_name_qualifies() {
        for header in [
            "name: solstone",
            "name: 'solstone' # our skill",
            "name: solstone\ndescription: |\n  name: another-skill",
        ] {
            let text = format!("---\n{header}\n---\n# skill\n");
            assert!(matches!(
                check_skill_md_name(text.as_bytes()),
                SkillMdCheck::MatchesSolstone
            ));
        }
        for header in [
            "metadata:\n  name: solstone",
            "name: another-skill",
            "name: solstone\n'name': another-skill",
            "name: solstone\ndescription: [",
            "- name: solstone",
        ] {
            let text = format!("---\n{header}\n---\n# skill\n");
            assert!(
                matches!(
                    check_skill_md_name(text.as_bytes()),
                    SkillMdCheck::Ineligible
                ),
                "must preserve header: {header}"
            );
        }
    }
}

#[cfg(all(test, feature = "full-tests"))]
mod tests {
    use super::*;

    fn replacement_fixture() -> (tempfile::TempDir, PathBuf, PathBuf, PathBuf, PathBuf) {
        let temp = tempfile::tempdir().expect("fixture");
        let home = temp.path().join("home");
        let target = home.join(".claude/skills/solstone");
        let source = temp.path().join("source");
        let staging = home.join(".claude/skills/staged");
        for dir in [&target, &source, &staging] {
            fs::create_dir_all(dir).unwrap();
        }
        fs::write(target.join("SKILL.md"), b"---\nname: solstone\n---\nold").unwrap();
        fs::write(source.join("SKILL.md"), b"---\nname: solstone\n---\nnew").unwrap();
        copy_tree_to_staging(&source, &staging).unwrap();
        (temp, home, target, source, staging)
    }

    #[test]
    fn publication_preserves_an_absent_protected_backup_location() {
        let (_temp, home, target, _source, staging) = replacement_fixture();
        let backup = target.parent().unwrap().join("future-journal");
        let guard = guard_user_skill_mutation(&home, &backup).unwrap();
        let before = fs::read(target.join("SKILL.md")).unwrap();
        assert_eq!(
            guard.publish_staged_skill(&staging, &target, &backup, true, ENGLISH),
            UserSkillSync::Preserved
        );
        assert!(!backup.exists());
        assert_eq!(fs::read(target.join("SKILL.md")).unwrap(), before);
    }

    #[test]
    fn publication_does_not_replace_a_preexisting_empty_backup_directory() {
        let (temp, home, target, _source, staging) = replacement_fixture();
        let backup = target.parent().unwrap().join("existing-directory");
        fs::create_dir(&backup).unwrap();
        let guard = guard_user_skill_mutation(&home, &temp.path().join("journal")).unwrap();
        let before = fs::read(target.join("SKILL.md")).unwrap();
        assert!(matches!(
            guard.publish_staged_skill(&staging, &target, &backup, true, ENGLISH),
            UserSkillSync::Failed(_)
        ));
        assert!(backup.is_dir());
        assert_eq!(fs::read_dir(&backup).unwrap().count(), 0);
        assert_eq!(fs::read(target.join("SKILL.md")).unwrap(), before);
    }

    #[test]
    fn publication_failure_restores_the_complete_previous_tree() {
        let (temp, home, target, _source, staging) = replacement_fixture();
        fs::create_dir(target.join("empty")).unwrap();
        fs::write(target.join("additional-file"), b"old additional bytes").unwrap();
        fs::remove_dir_all(&staging).unwrap();
        let backup = target.parent().unwrap().join("backup");
        let guard = guard_user_skill_mutation(&home, &temp.path().join("journal")).unwrap();
        let before = fs::read(target.join("SKILL.md")).unwrap();
        assert!(matches!(
            guard.publish_staged_skill(&staging, &target, &backup, true, ENGLISH),
            UserSkillSync::Failed(_)
        ));
        assert_eq!(fs::read(target.join("SKILL.md")).unwrap(), before);
        assert!(target.join("empty").is_dir());
        assert_eq!(
            fs::read(target.join("additional-file")).unwrap(),
            b"old additional bytes"
        );
        assert!(!backup.exists());
    }

    #[cfg(unix)]
    #[test]
    fn cleanup_failure_keeps_the_complete_published_skill() {
        use std::os::unix::fs::PermissionsExt;
        let (temp, home, target, source, staging) = replacement_fixture();
        let locked = target.join("locked");
        fs::create_dir(&locked).unwrap();
        fs::write(locked.join("old-file"), b"old bytes").unwrap();
        fs::set_permissions(&locked, fs::Permissions::from_mode(0o555)).unwrap();
        let backup = target.parent().unwrap().join("backup");
        struct Restore(Vec<PathBuf>);
        impl Drop for Restore {
            fn drop(&mut self) {
                for dir in &self.0 {
                    let _ = fs::set_permissions(dir, fs::Permissions::from_mode(0o755));
                }
            }
        }
        let _restore = Restore(vec![locked, backup.join("previous/locked")]);
        let guard = guard_user_skill_mutation(&home, &temp.path().join("journal")).unwrap();
        assert_eq!(
            guard.publish_staged_skill(&staging, &target, &backup, true, ENGLISH),
            UserSkillSync::Replaced
        );
        assert!(solstone_core_skill_state::user_skill_copy_matches(&source, &target).unwrap());
        assert!(backup.is_dir(), "the real cleanup failure was exercised");
        assert_eq!(
            guard.sync(&source, &target, UserSkillMode::Refresh),
            UserSkillSync::Unchanged
        );
    }

    #[test]
    fn ambiguous_skill_header_is_preserved_at_the_mutation_seam() {
        let (temp, home, target, source, _staging) = replacement_fixture();
        let guard = guard_user_skill_mutation(&home, &temp.path().join("journal")).unwrap();
        for header in [
            "metadata:\n  name: solstone",
            "name: solstone\n'name': another-skill",
            "name: solstone\ndescription: [",
        ] {
            let bytes = format!("---\n{header}\n---\nold body").into_bytes();
            fs::write(target.join("SKILL.md"), &bytes).unwrap();
            assert_eq!(
                guard.sync(&source, &target, UserSkillMode::Refresh),
                UserSkillSync::Ineligible
            );
            assert_eq!(fs::read(target.join("SKILL.md")).unwrap(), bytes);
        }
    }

    #[cfg(unix)]
    #[test]
    fn unreadable_extra_entries_are_preserved_despite_a_different_entry_set() {
        use std::os::unix::fs::PermissionsExt;
        let (temp, home, target, source, _staging) = replacement_fixture();
        let extra = target.join("owner-extra");
        fs::write(&extra, b"keep these bytes").unwrap();
        struct Restore(PathBuf);
        impl Drop for Restore {
            fn drop(&mut self) {
                let _ = fs::set_permissions(&self.0, fs::Permissions::from_mode(0o600));
            }
        }
        let restore = Restore(extra.clone());
        fs::set_permissions(&extra, fs::Permissions::from_mode(0o000)).unwrap();
        let guard = guard_user_skill_mutation(&home, &temp.path().join("journal")).unwrap();
        assert!(matches!(
            guard.sync(&source, &target, UserSkillMode::Refresh),
            UserSkillSync::Failed(_)
        ));
        drop(restore);
        assert_eq!(fs::read(&extra).unwrap(), b"keep these bytes");
        assert_eq!(
            fs::read(target.join("SKILL.md")).unwrap(),
            b"---\nname: solstone\n---\nold"
        );
    }

    #[test]
    fn matcher_equal_bytes_extra_dir_inner_symlink_fifo() {
        let temp = std::env::temp_dir().join(format!(
            "user-skill-matcher-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&temp);
        fs::create_dir_all(&temp).unwrap();

        let left = temp.join("left");
        let right = temp.join("right");
        fs::create_dir_all(&left).unwrap();
        fs::create_dir_all(&right).unwrap();
        fs::write(left.join("SKILL.md"), b"content").unwrap();
        fs::write(right.join("SKILL.md"), b"content").unwrap();

        // 1. equal bytes
        assert!(solstone_core_skill_state::user_skill_copy_matches(&left, &right).unwrap());

        // 2. extra empty directory
        fs::create_dir(left.join("empty_dir")).unwrap();
        assert!(!solstone_core_skill_state::user_skill_copy_matches(&left, &right).unwrap());
        fs::remove_dir(left.join("empty_dir")).unwrap();

        // 3. inner symlink
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink("target", left.join("link")).unwrap();
            assert!(!solstone_core_skill_state::user_skill_copy_matches(&left, &right).unwrap());
            fs::remove_file(left.join("link")).unwrap();
        }

        // 4. fifo via mkfifo
        #[cfg(unix)]
        {
            let fifo_path = left.join("named_pipe");
            let status = std::process::Command::new("mkfifo")
                .arg(&fifo_path)
                .status()
                .expect("mkfifo");
            assert!(status.success());
            assert!(!solstone_core_skill_state::user_skill_copy_matches(&left, &right).unwrap());
            let _ = fs::remove_file(&fifo_path);
        }

        let _ = fs::remove_dir_all(&temp);
    }

    #[test]
    fn synthetic_source_install_then_refresh_preserves_inodes_and_empty_dirs() {
        #[cfg(unix)]
        use std::os::unix::fs::MetadataExt;

        let temp = std::env::temp_dir().join(format!(
            "user-skill-synthetic-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&temp);
        fs::create_dir_all(&temp).unwrap();

        let home = temp.join("home");
        let journal = temp.join("journal");
        fs::create_dir_all(&home).unwrap();
        fs::create_dir_all(&journal).unwrap();

        let source = temp.join("source");
        fs::create_dir_all(source.join("empty_sub")).unwrap();
        let skill_md_content = b"---\nname: solstone\n---\n# Skill\n";
        fs::write(source.join("SKILL.md"), skill_md_content).unwrap();

        let guard = guard_user_skill_mutation(&home, &journal).expect("guard");
        let claude_root = home.join(".claude");
        fs::create_dir_all(&claude_root).unwrap();
        let target = claude_root.join("skills/solstone");

        // First: Install mode
        let sync_install = guard.sync(&source, &target, UserSkillMode::Install);
        assert_eq!(sync_install, UserSkillSync::Installed);
        assert!(target.join("empty_sub").is_dir());
        assert!(solstone_core_skill_state::user_skill_copy_matches(&source, &target).unwrap());

        #[cfg(unix)]
        {
            let target_dir_meta = fs::metadata(&target).unwrap();
            let file_meta = fs::metadata(target.join("SKILL.md")).unwrap();

            let target_dir_ino = target_dir_meta.ino();
            let file_ino = file_meta.ino();
            let file_mtime = file_meta.mtime();
            let file_mtime_nsec = file_meta.mtime_nsec();

            // Second: Refresh mode
            let sync_refresh = guard.sync(&source, &target, UserSkillMode::Refresh);
            assert_eq!(sync_refresh, UserSkillSync::Unchanged);

            let target_dir_meta_after = fs::metadata(&target).unwrap();
            let file_meta_after = fs::metadata(target.join("SKILL.md")).unwrap();

            assert_eq!(target_dir_meta_after.ino(), target_dir_ino);
            assert_eq!(file_meta_after.ino(), file_ino);
            assert_eq!(file_meta_after.mtime(), file_mtime);
            assert_eq!(file_meta_after.mtime_nsec(), file_mtime_nsec);
        }

        let _ = fs::remove_dir_all(&temp);
    }

    #[test]
    fn refresh_backfills_unseeded_agents_and_respects_removal_and_opt_out() {
        let temp = tempfile::tempdir().expect("tempdir");
        let home = temp.path().join("home");
        let journal = temp.path().join("journal");
        let source = temp.path().join("source");
        fs::create_dir_all(&home).unwrap();
        fs::create_dir_all(&journal).unwrap();
        fs::create_dir_all(&source).unwrap();
        fs::write(source.join("SKILL.md"), b"---\nname: solstone\n---\n# v1\n").unwrap();

        // Owner installs Claude Code and an ~/.agents tool after journal setup.
        fs::create_dir_all(home.join(".claude")).unwrap();
        fs::create_dir_all(home.join(".agents")).unwrap();

        refresh_user_skills_from(&source, &home, &journal);
        let claude_target = home.join(".claude/skills/solstone");
        let agents_target = home.join(".agents/skills/solstone");
        assert!(
            solstone_core_skill_state::user_skill_copy_matches(&source, &claude_target).unwrap()
        );
        assert!(
            solstone_core_skill_state::user_skill_copy_matches(&source, &agents_target).unwrap()
        );
        assert!(!home.join(".codex").exists());
        assert!(!home.join(".gemini").exists());

        // Manual deletion stays absent because claude is recorded in seeded.
        fs::remove_dir_all(&claude_target).unwrap();
        refresh_user_skills_from(&source, &home, &journal);
        assert!(!claude_target.exists());
        assert!(agents_target.exists());

        // A later Codex install is backfilled on next startup.
        fs::create_dir_all(home.join(".codex")).unwrap();
        refresh_user_skills_from(&source, &home, &journal);
        let codex_target = home.join(".codex/skills/solstone");
        assert!(
            solstone_core_skill_state::user_skill_copy_matches(&source, &codex_target).unwrap()
        );
        assert!(!claude_target.exists());

        // Explicit uninstall opts out even if a fresh agent dir had never been seeded.
        let guard = guard_user_skill_mutation(&home, &journal).unwrap();
        fs::create_dir_all(home.join(".gemini")).unwrap();
        record_user_skills_uninstalled(&guard, &home, &["gemini"]).unwrap();
        refresh_user_skills_from(&source, &home, &journal);
        assert!(!home.join(".gemini/skills/solstone").exists());

        // Explicit reinstall clears opt-out.
        record_user_skills_installed(&guard, &home, &["gemini"]).unwrap();
        let state = read_user_skills_state(&user_skills_state_path(&home)).unwrap();
        assert!(state.seeded.contains("gemini"));
        assert!(!state.opted_out.contains("gemini"));
    }

    #[test]
    fn corrupt_state_fails_closed_to_refresh_only_and_errors_on_cli_record() {
        let temp = tempfile::tempdir().expect("tempdir");
        let home = temp.path().join("home");
        let journal = temp.path().join("journal");
        let source = temp.path().join("source");
        fs::create_dir_all(home.join(".claude/skills/solstone")).unwrap();
        fs::create_dir_all(home.join(".codex")).unwrap();
        fs::create_dir_all(&journal).unwrap();
        fs::create_dir_all(&source).unwrap();
        fs::write(
            home.join(".claude/skills/solstone/SKILL.md"),
            b"---\nname: solstone\n---\nold\n",
        )
        .unwrap();
        fs::write(source.join("SKILL.md"), b"---\nname: solstone\n---\nnew\n").unwrap();

        let state_path = user_skills_state_path(&home);
        fs::create_dir_all(state_path.parent().unwrap()).unwrap();
        fs::write(&state_path, b"{not valid json").unwrap();

        // Startup refreshes existing solstone skill but refuses to backfill unseeded codex.
        refresh_user_skills_from(&source, &home, &journal);
        assert!(
            solstone_core_skill_state::user_skill_copy_matches(
                &source,
                &home.join(".claude/skills/solstone")
            )
            .unwrap()
        );
        assert!(!home.join(".codex/skills/solstone").exists());
        assert_eq!(fs::read(&state_path).unwrap(), b"{not valid json");

        // CLI state update refuses corrupt state rather than clobbering it.
        let guard = guard_user_skill_mutation(&home, &journal).unwrap();
        assert!(matches!(
            record_user_skills_uninstalled(&guard, &home, &["claude"]),
            Err(UserSkillsStateError::Corrupt(_))
        ));
    }

    #[test]
    fn protected_journal_overlapping_state_path_fails_closed_to_refresh_only() {
        let temp = tempfile::tempdir().expect("tempdir");
        let home = temp.path().join("home");
        let journal = home.join(".config/solstone");
        let source = temp.path().join("source");
        fs::create_dir_all(home.join(".claude")).unwrap();
        fs::create_dir_all(&journal).unwrap();
        fs::create_dir_all(&source).unwrap();
        fs::write(source.join("SKILL.md"), b"---\nname: solstone\n---\nnew\n").unwrap();

        refresh_user_skills_from(&source, &home, &journal);
        assert!(!home.join(".claude/skills/solstone").exists());
        assert!(!user_skills_state_path(&home).exists());
        assert!(!user_skills_lock_path(&home).exists());
    }

    #[cfg(unix)]
    #[test]
    fn dangling_foreign_symlink_is_preserved_during_backfill_refresh() {
        let temp = tempfile::tempdir().expect("tempdir");
        let home = temp.path().join("home");
        let journal = temp.path().join("journal");
        let source = temp.path().join("source");
        fs::create_dir_all(home.join(".claude/skills")).unwrap();
        fs::create_dir_all(&journal).unwrap();
        fs::create_dir_all(&source).unwrap();
        fs::write(source.join("SKILL.md"), b"---\nname: solstone\n---\nnew\n").unwrap();

        let dangling = home.join(".claude/skills/solstone");
        std::os::unix::fs::symlink(temp.path().join("missing-target"), &dangling).unwrap();

        refresh_user_skills_from(&source, &home, &journal);
        assert!(
            fs::symlink_metadata(&dangling)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert_eq!(
            fs::read_link(&dangling).unwrap(),
            temp.path().join("missing-target")
        );
    }

    #[test]
    fn concurrent_state_updates_preserve_all_agents() {
        let temp = tempfile::tempdir().expect("tempdir");
        let home = temp.path().join("home");
        let journal = temp.path().join("journal");
        fs::create_dir_all(&home).unwrap();
        fs::create_dir_all(&journal).unwrap();

        std::thread::scope(|scope| {
            for agent in ["claude", "codex", "gemini", "agents"] {
                let home = &home;
                let journal = &journal;
                scope.spawn(move || {
                    let guard = guard_user_skill_mutation(home, journal).unwrap();
                    record_user_skills_uninstalled(&guard, home, &[agent]).unwrap();
                });
            }
        });
        let state = read_user_skills_state(&user_skills_state_path(&home)).unwrap();
        for agent in ["claude", "codex", "gemini", "agents"] {
            assert!(state.opted_out.contains(agent), "missing {agent}");
        }
    }

    #[test]
    fn held_lock_times_out_and_startup_falls_back_to_refresh_only() {
        let temp = tempfile::tempdir().expect("tempdir");
        let home = temp.path().join("home");
        let journal = temp.path().join("journal");
        let source = temp.path().join("source");
        fs::create_dir_all(home.join(".claude/skills/solstone")).unwrap();
        fs::create_dir_all(home.join(".codex")).unwrap();
        fs::create_dir_all(&journal).unwrap();
        fs::create_dir_all(&source).unwrap();
        fs::write(
            home.join(".claude/skills/solstone/SKILL.md"),
            b"---\nname: solstone\n---\nold\n",
        )
        .unwrap();
        fs::write(source.join("SKILL.md"), b"---\nname: solstone\n---\nnew\n").unwrap();

        let lock_path = user_skills_lock_path(&home);
        fs::create_dir_all(lock_path.parent().unwrap()).unwrap();
        let holder = open_lock_file_0600(&lock_path).unwrap();
        holder.lock().unwrap();

        let guard = guard_user_skill_mutation(&home, &journal).unwrap();
        let err =
            LockedUserSkillsState::open_with_timeout(&guard, &home, Duration::from_millis(60))
                .err()
                .expect("held lock must time out");
        assert!(
            matches!(err, UserSkillsStateError::Io(ref io_err) if io_err.kind() == io::ErrorKind::TimedOut),
            "expected TimedOut, got {err}"
        );

        // Startup degrades to refresh-only instead of stalling or backfilling unseeded agents.
        refresh_user_skills_from_with_timeout(&source, &home, &journal, Duration::from_millis(60));
        assert!(
            solstone_core_skill_state::user_skill_copy_matches(
                &source,
                &home.join(".claude/skills/solstone")
            )
            .unwrap()
        );
        assert!(!home.join(".codex/skills/solstone").exists());

        drop(holder);
    }
}

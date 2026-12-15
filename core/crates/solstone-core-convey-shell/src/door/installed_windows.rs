// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Bind the managed listener to the installed Windows owner and journal.

use super::{linked, removal};
use solstone_core_installation_identity as install;
use solstone_core_journal::resolve_identity_root_from_executable_dir as installation_root;
use solstone_core_journal_io::{
    self as io, JournalRoot, WindowsFlatDirectory,
    activity::ActivityLease,
    activity_obligations::observe_obligations,
    whole_journal_restore::{begin_target_use_bound, whole_journal_restore_blocks},
    windows_custody::open_private_directory,
};
use solstone_core_sol_link::{
    committed::load_committed_identity_bound,
    generations::{Denied, HomeFiles},
};
use solstone_core_system::lifecycle::SupervisorLifecycle;
use std::{
    ffi::OsStr,
    fs,
    path::{Path, PathBuf},
    sync::Arc,
};

#[path = "installed_common.rs"]
mod common;
use common::{inherited, jid};

const OFF: Denied = Denied::Unavailable;
type StartupResult<T> = Result<T, Denied>;

#[derive(Clone, PartialEq, Eq)]
pub(super) struct Desktop {
    owner: install::OwnerBase,
    exe_dir: PathBuf,
    pub(super) guard: install::GuardFields,
    #[cfg(test)]
    fixture: bool,
}

fn retain(path: &Path) -> StartupResult<JournalRoot> {
    let root = JournalRoot::open(path).map_err(|_| OFF)?;
    root.revalidate_canonical_binding().map_err(|_| OFF)?;
    Ok(root)
}

fn child(root: &JournalRoot, name: &str) -> StartupResult<WindowsFlatDirectory> {
    io::open_windows_flat_directory_bound(root, OsStr::new(name), root.canonical_path())
        .map_err(|_| OFF)?
        .ok_or(OFF)
}

// Resolve even a missing descendant through its deepest existing parent.
fn physical(path: &Path) -> Option<PathBuf> {
    for prefix in path.ancestors() {
        match fs::symlink_metadata(prefix) {
            Ok(_) => {
                return Some(
                    prefix
                        .canonicalize()
                        .ok()?
                        .join(path.strip_prefix(prefix).ok()?),
                );
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => return None,
        }
    }
    None
}

fn separate(path: &Path, census: &install::InstallationJournalCensus) -> bool {
    let Some(here) = physical(path) else {
        return false;
    };
    census.records.iter().all(|row| {
        let journal = row.journal_token.to_path_buf();
        let apart = |a: &Path, b: &Path| {
            !install::cleanup_target_overlaps_journal(a, b, install::PlatformTag::Windows)
        };
        apart(path, &journal) && physical(&journal).is_some_and(|other| apart(&here, &other))
    })
}

/// The installer selects a verified fresh or legacy journal after previous
/// generation cleanup and before launching any service children.
pub fn install_managed_link_store(
    lifecycle: &SupervisorLifecycle,
    journal: &Path,
    expected_jid: &str,
    cleanup_complete: &dyn Fn() -> bool,
) -> StartupResult<()> {
    Desktop::current()?.initialize(lifecycle, journal, expected_jid, cleanup_complete)
}

impl Desktop {
    #[cfg(test)]
    pub(super) fn synthetic(
        owner: install::OwnerBase,
        exe_dir: PathBuf,
        guard: install::GuardFields,
    ) -> Self {
        Self {
            owner,
            exe_dir,
            guard,
            fixture: true,
        }
    }

    pub(super) fn current() -> StartupResult<Self> {
        Ok(Self {
            owner: install::owner_base().map_err(|_| OFF)?,
            exe_dir: std::env::current_exe()
                .map_err(|_| OFF)?
                .parent()
                .ok_or(OFF)?
                .to_owned(),
            guard: inherited(|key| std::env::var_os(key))?,
            #[cfg(test)]
            fixture: false,
        })
    }

    fn unchanged(&self) -> bool {
        #[cfg(test)]
        if self.fixture {
            return true;
        }
        Self::current().is_ok_and(|other| other == *self)
    }

    pub(super) fn profile(&self) -> StartupResult<PathBuf> {
        Ok(self
            .owner
            .path()
            .parent()
            .and_then(Path::parent)
            .ok_or(OFF)?
            .to_owned())
    }

    pub(super) fn initialize(
        &self,
        lifecycle: &SupervisorLifecycle,
        journal: &Path,
        expected: &str,
        live: &dyn Fn() -> bool,
    ) -> StartupResult<()> {
        let root = Arc::new(retain(journal)?);
        if !lifecycle.holds_startup_for(&root) || !live() {
            return Err(OFF);
        }
        let usage = begin_target_use_bound(root.clone()).map_err(|_| OFF)?;
        let activity = ActivityLease::try_acquire(root.clone()).map_err(|_| OFF)?;
        let current = || {
            live()
                && lifecycle.holds_startup_for(&root)
                && activity.revalidate().is_ok()
                && child(&root, "config").is_ok_and(|config| {
                    io::windows_sync_dir::open_windows_regular_file_from_bound_parent(
                        &config,
                        OsStr::new("backup-origins.json"),
                        &root.canonical_path().join("config"),
                    )
                    .is_ok_and(|e| e.is_none())
                })
        };
        if !current()
            || !observe_obligations(&root)
                .map_err(|_| OFF)?
                .entries()
                .is_empty()
        {
            return Err(OFF);
        }
        let service = self.managed(&usage, expected, None, &current, true)?;
        service.stop();
        current().then_some(()).ok_or(OFF)
    }

    pub(super) fn reopen(
        &self,
        home: &Path,
        journal: &Path,
        expected: &str,
        previous: Option<&Arc<linked::Service>>,
        running: &dyn Fn() -> bool,
    ) -> StartupResult<Arc<linked::Service>> {
        if self.profile()? != home {
            return Err(OFF);
        }
        let root = Arc::new(retain(journal)?);
        let usage = begin_target_use_bound(root).map_err(|_| OFF)?;
        self.managed(&usage, expected, previous, running, false)
    }

    fn managed(
        &self,
        usage: &io::whole_journal_restore::TargetUse,
        expected: &str,
        previous: Option<&Arc<linked::Service>>,
        running: &dyn Fn() -> bool,
        first: bool,
    ) -> StartupResult<Arc<linked::Service>> {
        if !self.unchanged() || !running() {
            return Err(OFF);
        }
        let root = usage.root();
        let prefix = installation_root(&self.exe_dir).ok_or(OFF)?;
        let executable = retain(&prefix)?;
        let bin = retain(&self.exe_dir)?;
        let token = install::root_token_from_path(&prefix).map_err(|_| OFF)?;
        install::with_windows_installation_binding(
            &self.owner,
            &token,
            |binding, census, retained| {
                if self.guard != install::GuardFields::from_binding(binding) {
                    return Err(OFF);
                }
                let profile = retain(&self.profile()?)?;
                let parent = retain(profile.canonical_path().parent().ok_or(OFF)?)?;
                let base = child(&parent, "solstone-journal")?;
                let saved = retain(&binding.journal_token.to_path_buf())?;
                let current = || {
                    running()
                        && self.unchanged()
                        && retained()
                        && saved.identity() == root.identity()
                        && base.object_identity() == profile.identity()
                        && base.revalidate_bound().is_ok()
                        && [&saved, root.as_ref(), &profile, &parent, &executable, &bin]
                            .iter()
                            .all(|dir| dir.revalidate_canonical_binding().is_ok())
                        && installation_root(&self.exe_dir).as_ref() == Some(&prefix)
                        && !whole_journal_restore_blocks(root.canonical_path())
                        && load_committed_identity_bound(&root)
                            .is_ok_and(|id| id.instance_id() == expected)
                };
                let names = ["spl-lineage", "spl-witness"];
                let clear = || {
                    current()
                        && names
                            .iter()
                            .all(|name| separate(&profile.canonical_path().join(name), census))
                };
                let directory = |name: &str| {
                    if !clear() {
                        return Err(OFF);
                    }
                    let dir =
                        open_private_directory(&base, OsStr::new(name), first).map_err(|_| OFF)?;
                    let root = retain(&profile.canonical_path().join(name))?;
                    if dir.object_identity() != root.identity() {
                        return Err(OFF);
                    }
                    Ok(root)
                };
                let lineage = directory(names[0])?;
                let witness = directory(names[1])?;
                let held = || {
                    clear()
                        && lineage.identity() != witness.identity()
                        && names.iter().zip([&lineage, &witness]).all(|(name, dir)| {
                            dir.revalidate_canonical_binding().is_ok()
                                && open_private_directory(&base, OsStr::new(name), false)
                                    .is_ok_and(|d| d.object_identity() == dir.identity())
                        })
                };
                if !held() {
                    return Err(OFF);
                }
                if let Some(service) = previous {
                    if first || !service.matches(&root, expected) {
                        return Err(OFF);
                    }
                    service.files.recheck_installed(
                        usage,
                        &lineage,
                        &witness,
                        &service.view,
                        &held,
                    )?;
                    return Ok(service.clone());
                }
                let files = HomeFiles::open(
                    root.canonical_path(),
                    lineage.canonical_path(),
                    jid(expected)?,
                )
                .map_err(|_| OFF)?;
                let recover = |ready: &dyn Fn() -> bool| {
                    removal::recover(&files, usage, ready)
                        .map(drop)
                        .map_err(|_| OFF)
                };
                let view = if first {
                    files.install_first(usage, &witness, &held, recover)?
                } else {
                    files.start_installed(usage, &witness, &held, recover)?
                };
                if !held() {
                    return Err(OFF);
                }
                Ok(removal::service(files, view))
            },
        )
        .map_err(|_| OFF)?
    }
}

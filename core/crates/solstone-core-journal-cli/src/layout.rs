// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::{env, io};

use solstone_core_journal::{
    ConfigError, HomeError, ResolvedJournal, Source, detect_checkout_root,
    installed_site_packages_from_executable_dir, read_config_journal,
    resolve_installation_root_from_executable_dir, resolve_journal_path,
};

#[derive(Debug)]
pub(crate) enum JournalResolutionError {
    Config,
    Home,
}

impl JournalResolutionError {
    pub(crate) fn native_message(&self, locale: &str) -> String {
        let id = match self {
            Self::Config => "journal.cli.journal.resolution.config",
            Self::Home => "journal.cli.journal.resolution.home",
        };
        solstone_core_cli_copy::render_for(locale, id, &[])
    }

    pub(crate) fn local_message(&self, locale: &str) -> String {
        let id = match self {
            Self::Config => "journal.cli.journal.local.resolution.config",
            Self::Home => "journal.cli.journal.local.resolution.home",
        };
        solstone_core_cli_copy::render_for(locale, id, &[])
    }
}

#[derive(Debug)]
pub(crate) enum ProjectRootError {
    CurrentExe(io::Error),
    Unclassified(PathBuf),
}

impl ProjectRootError {
    pub(crate) fn render(&self, locale: &str) -> String {
        match self {
            Self::CurrentExe(error) => solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.journal.root.inspect",
                [("error", &error)],
            ),
            Self::Unclassified(path) => solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.journal.root.package",
                [("path", &path.display())],
            ),
        }
    }
}

pub(crate) fn resolve_current_journal() -> Result<ResolvedJournal, JournalResolutionError> {
    let env_journal = env::var_os("SOLSTONE_JOURNAL");
    if let Some(path) = env_journal
        .as_deref()
        .filter(|value| *value != OsStr::new(""))
    {
        return Ok(ResolvedJournal {
            path: PathBuf::from(path),
            source: Source::Env,
        });
    }

    let home =
        discover_current_home().map_err(|HomeError::Unavailable| JournalResolutionError::Home)?;
    let config_journal =
        read_config_journal(&home).map_err(|ConfigError::Decode| JournalResolutionError::Config)?;
    let checkout_root = detect_current_checkout_root();
    Ok(resolve_journal_path(
        env_journal.as_deref(),
        config_journal.as_deref(),
        checkout_root.as_deref(),
        &home,
    ))
}

pub(crate) fn resolve_project_root() -> Result<PathBuf, ProjectRootError> {
    let executable = env::current_exe().map_err(ProjectRootError::CurrentExe)?;
    resolve_project_root_from_executable(&executable)
}

pub(crate) fn resolve_project_root_from_executable(
    executable: &Path,
) -> Result<PathBuf, ProjectRootError> {
    let Some(executable_dir) = executable.parent() else {
        return Err(ProjectRootError::Unclassified(executable.to_path_buf()));
    };
    resolve_installation_root_from_executable_dir(executable_dir)
        .ok_or_else(|| ProjectRootError::Unclassified(executable.to_path_buf()))
}

fn discover_current_home() -> Result<PathBuf, HomeError> {
    solstone_core_journal::discover_current_home()
}

fn detect_current_checkout_root() -> Option<PathBuf> {
    let executable = env::current_exe().ok()?;
    let executable_dir = executable.parent()?;
    if installed_site_packages_from_executable_dir(executable_dir).is_some() {
        return None;
    }
    executable_dir.ancestors().find_map(detect_checkout_root)
}

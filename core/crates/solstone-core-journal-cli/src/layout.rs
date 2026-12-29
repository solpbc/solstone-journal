// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::path::{Path, PathBuf};
use std::{env, io};

use solstone_core_journal::resolve_installation_root_from_executable_dir;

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

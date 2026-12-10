// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Non-Unix boundary for managed shell wrappers.
//!
//! A Windows package exposes its executable entry points directly. It must not
//! create, replace, remove, or adopt the POSIX shell wrappers used by Unix
//! installs. This module nevertheless preserves the shared wrapper API so the
//! read-only setup identity flow compiles on every supported platform.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use solstone_core_installation_identity::{
    GuardFields, InstallationBinding, ProtectedJournals, parse_wrapper_guard, wrapper_guard_lines,
};

pub use crate::wrapper_templates::{WRAPPER_MARKER, WRAPPER_VERSION};
use crate::wrapper_templates::{WRAPPER_TEMPLATE, WRAPPER_TEMPLATE_V7, WRAPPER_TEMPLATE_V8};

const UNSUPPORTED: &str = "POSIX wrapper provisioning is unsupported on this platform";

/// Command names the Unix wrapper implementation supports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WrapperCommand {
    Sol,
    Solstone,
    /// Historical managed wrapper. Parsing still accepts it. Rendering does not.
    LegacyJournal,
}

impl WrapperCommand {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Sol => "sol",
            Self::Solstone => "solstone",
            Self::LegacyJournal => "journal",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AliasState {
    Worktree,
    Absent,
    Owned,
    CrossRepo,
    Dangling,
    Foreign,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedWrapper {
    pub journal: String,
    pub sol_bin: PathBuf,
    pub version: u8,
    pub guard: Option<GuardFields>,
}

#[derive(Debug)]
pub struct WrapperError(pub String);

impl std::fmt::Display for WrapperError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for WrapperError {}

impl From<io::Error> for WrapperError {
    fn from(error: io::Error) -> Self {
        Self(error.to_string())
    }
}

#[derive(Debug, Clone)]
pub struct WrapperEnvironment {
    pub home_dir: PathBuf,
    pub curdir: PathBuf,
    pub executable_dir: PathBuf,
    pub backup_dir: Option<PathBuf>,
    pub legacy_replacement: bool,
}

impl WrapperEnvironment {
    #[must_use]
    pub fn backup_dir(&self) -> PathBuf {
        self.backup_dir
            .clone()
            .unwrap_or_else(|| self.home_dir.join(".local/share/solstone/setup-backups"))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrapperPaths {
    pub solstone: PathBuf,
    /// `~/.local/bin/journal`. Nothing in the current format publishes this path.
    pub legacy_journal: PathBuf,
}

/// What `provision_wrappers` wrote, plus whether a historical journal wrapper
/// had to stay because the service unit still starts through it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrapperProvision {
    pub paths: WrapperPaths,
    pub legacy_journal_kept_for_service: bool,
}

#[must_use]
pub fn wrapper_paths(home_dir: &Path) -> WrapperPaths {
    let bin_dir = home_dir.join(".local/bin");
    WrapperPaths {
        solstone: bin_dir.join("solstone"),
        legacy_journal: bin_dir.join("journal"),
    }
}

pub fn render_wrapper(
    command: WrapperCommand,
    journal: &Path,
    sol_bin: &Path,
    guard: &GuardFields,
) -> Result<String, WrapperError> {
    if command == WrapperCommand::Sol {
        return Err(WrapperError(
            "the current wrapper format does not publish the retired sol command".into(),
        ));
    }
    if command == WrapperCommand::LegacyJournal {
        return Err(WrapperError(
            "the current wrapper format does not publish the retired journal command".into(),
        ));
    }
    if guard.journal_token.to_path_buf() != journal {
        return Err(WrapperError(
            "wrapper journal does not match its installation identity guard".into(),
        ));
    }
    render_wrapper_version(command, journal, sol_bin, Some(guard), WRAPPER_VERSION)
}

/// Render a wrapper in a given managed format, including the historical
/// journal wrapper that `render_wrapper` no longer publishes, so the shared
/// wrapper API reads the same files on every platform.
pub fn render_wrapper_version(
    command: WrapperCommand,
    journal: &Path,
    sol_bin: &Path,
    guard: Option<&GuardFields>,
    version: u8,
) -> Result<String, WrapperError> {
    if command == WrapperCommand::Sol && matches!(version, 8 | 9) {
        return Err(WrapperError(
            "this wrapper format does not publish the retired sol command".into(),
        ));
    }
    let journal = journal
        .to_str()
        .ok_or_else(|| WrapperError("journal path is not valid UTF-8".into()))?;
    let sol_bin = sol_bin
        .to_str()
        .ok_or_else(|| WrapperError("wrapper target is not valid UTF-8".into()))?;
    if sol_bin
        .chars()
        .any(|character| matches!(character, '\0' | '\n'))
    {
        return Err(WrapperError(
            "wrapper target contains NUL or newline".into(),
        ));
    }
    if Path::new(sol_bin)
        .file_name()
        .and_then(|name| name.to_str())
        != Some(command.as_str())
    {
        return Err(WrapperError(format!(
            "{} wrapper target does not name the {} executable: {sol_bin}",
            command.as_str(),
            command.as_str()
        )));
    }
    let binary = command.as_str();
    match version {
        7 => Ok(WRAPPER_TEMPLATE_V7
            .replace("{binary}", binary)
            .replace("{journal}", journal)
            .replace("{sol_bin}", &sol_bin.replace('\'', "'\\''"))),
        8 => Ok(WRAPPER_TEMPLATE_V8
            .replace("{binary}", binary)
            .replace(
                "{guard}",
                &guard.map(wrapper_guard_lines).unwrap_or_default(),
            )
            .replace("{journal}", journal)
            .replace("{sol_bin}", &sol_bin.replace('\'', "'\\''"))),
        9 => Ok(WRAPPER_TEMPLATE
            .replace("{binary}", binary)
            .replace(
                "{guard}",
                &guard.map(wrapper_guard_lines).unwrap_or_default(),
            )
            .replace("{journal}", journal)
            .replace("{sol_bin}", &sol_bin.replace('\'', "'\\''"))),
        _ => Err(WrapperError(format!(
            "unsupported managed wrapper version {version}"
        ))),
    }
}

fn unescape_single_quoted(value: &str) -> Option<String> {
    let mut output = String::with_capacity(value.len());
    let mut characters = value.chars();
    while let Some(character) = characters.next() {
        if character != '\'' {
            output.push(character);
            continue;
        }
        if characters.next() != Some('\\')
            || characters.next() != Some('\'')
            || characters.next() != Some('\'')
        {
            return None;
        }
        output.push('\'');
    }
    Some(output)
}

#[must_use]
pub fn parse_wrapper(command: WrapperCommand, content: &str) -> Option<ParsedWrapper> {
    let marker = content
        .lines()
        .find(|line| line.starts_with("# managed-version: "))?;
    let version = marker
        .strip_prefix("# managed-version: ")?
        .parse::<u8>()
        .ok()?;
    if !matches!(version, 7..=9) || (matches!(version, 8 | 9) && command == WrapperCommand::Sol) {
        return None;
    }
    let journal_prefix = if version == 9 {
        "  : \"${SOLSTONE_JOURNAL:="
    } else {
        ": \"${SOLSTONE_JOURNAL:="
    };
    let journal = content
        .lines()
        .find_map(|line| {
            line.strip_prefix(journal_prefix)
                .and_then(|value| value.strip_suffix("}\""))
        })?
        .to_owned();
    let encoded_sol_bin = content.lines().find_map(|line| {
        line.strip_prefix("SOL_BIN='")
            .and_then(|value| value.strip_suffix('\''))
    })?;
    let sol_bin = PathBuf::from(unescape_single_quoted(encoded_sol_bin)?);
    let guard = if matches!(version, 8 | 9) {
        parse_wrapper_guard(content).ok()?
    } else {
        None
    };
    if guard
        .as_ref()
        .is_some_and(|guard| guard.journal_token.to_path_buf() != Path::new(&journal))
    {
        return None;
    }
    let canonical = render_wrapper_version(
        command,
        Path::new(&journal),
        &sol_bin,
        guard.as_ref(),
        version,
    )
    .ok()?;
    let published_v8 = (version == 8).then(|| {
        canonical.replacen(
            &format!(
                "# {} — managed by 'solstone journal config'. Edits will be overwritten.\n",
                command.as_str()
            ),
            &format!(
                "# {} — managed by 'journal config'. Edits will be overwritten.\n",
                command.as_str()
            ),
            1,
        )
    });
    if canonical != content && published_v8.as_deref() != Some(content) {
        return None;
    }
    Some(ParsedWrapper {
        journal,
        sol_bin,
        version,
        guard,
    })
}

pub fn check_alias(
    environment: &WrapperEnvironment,
    binary: &str,
) -> Result<(AliasState, Option<PathBuf>), WrapperError> {
    if environment.curdir.join(".git").is_file() {
        return Ok((AliasState::Worktree, None));
    }
    let paths = wrapper_paths(&environment.home_dir);
    let path = if binary == "solstone" {
        paths.solstone
    } else {
        paths.legacy_journal
    };
    if !path.exists() && !path.is_symlink() {
        Ok((AliasState::Absent, None))
    } else {
        Ok((AliasState::Foreign, None))
    }
}

pub fn legacy_backup_path(
    _binary: &str,
    _directory: &Path,
    _timestamp: &str,
) -> Result<PathBuf, WrapperError> {
    Err(WrapperError(UNSUPPORTED.into()))
}

pub fn write_wrappers_atomically_with<F>(
    _contents: &[(PathBuf, String)],
    _replace: F,
) -> Result<(), WrapperError>
where
    F: FnMut(&Path, &Path) -> io::Result<()>,
{
    Err(WrapperError(UNSUPPORTED.into()))
}

pub fn write_wrappers_atomically(_contents: &[(PathBuf, String)]) -> Result<(), WrapperError> {
    Err(WrapperError(UNSUPPORTED.into()))
}

pub struct WrapperLock;

pub fn wrapper_lock(_home_dir: &Path) -> Result<WrapperLock, WrapperError> {
    Err(WrapperError(UNSUPPORTED.into()))
}

pub fn validate_journal_path_for_wrapper(_journal: &Path) -> Result<(), WrapperError> {
    Ok(())
}

pub fn validate_wrapper_inputs(
    command: WrapperCommand,
    journal: &Path,
    sol_bin: &Path,
) -> Result<(), WrapperError> {
    validate_journal_path_for_wrapper(journal)?;
    if !sol_bin.is_absolute() {
        return Err(WrapperError(format!(
            "{} wrapper target is not absolute: {}",
            command.as_str(),
            sol_bin.display()
        )));
    }
    let sol_bin = sol_bin
        .to_str()
        .ok_or_else(|| WrapperError("wrapper target is not valid UTF-8".into()))?;
    if sol_bin
        .chars()
        .any(|character| matches!(character, '\0' | '\n'))
    {
        return Err(WrapperError(
            "wrapper target contains NUL or newline".into(),
        ));
    }
    Ok(())
}

/// Keep the shared setup preflight validation intact; the Windows wrapper step
/// itself still skips all POSIX wrapper provisioning.
pub fn validate_wrapper_pair(journal: &Path, executable_dir: &Path) -> Result<(), WrapperError> {
    validate_wrapper_inputs(
        WrapperCommand::Solstone,
        journal,
        &executable_dir.join("solstone"),
    )
}

pub fn retire_legacy_launchers(
    _environment: &WrapperEnvironment,
) -> Result<Vec<PathBuf>, WrapperError> {
    Ok(Vec::new())
}

pub fn provision_wrappers(
    _environment: &WrapperEnvironment,
    _journal: &Path,
    _binding: &InstallationBinding,
) -> Result<WrapperProvision, WrapperError> {
    Err(WrapperError(UNSUPPORTED.into()))
}

pub fn uninstall_wrappers(
    environment: &WrapperEnvironment,
    protected_journals: &ProtectedJournals,
) -> Result<(), (AliasState, Option<PathBuf>)> {
    let paths = wrapper_paths(&environment.home_dir);
    if protected_journals.overlaps(&paths.solstone) {
        return Ok(());
    }
    if paths.solstone.exists() || paths.solstone.is_symlink() {
        return Err((AliasState::Foreign, None));
    }
    if crate::legacy_journal_belongs_to_this_installation(
        &environment.home_dir,
        &environment.executable_dir,
        None,
    ) && !protected_journals.overlaps(&paths.legacy_journal)
        && (paths.legacy_journal.exists() || paths.legacy_journal.is_symlink())
    {
        fs::remove_file(&paths.legacy_journal).map_err(|_| (AliasState::Foreign, None))?;
    }
    Ok(())
}

#[must_use]
pub fn is_live_app_owned_child_launcher(_path: &Path) -> bool {
    false
}

pub fn ensure_user_bin_on_path(_home_dir: &Path) -> String {
    solstone_core_cli_copy::text("journal.cli.setup.path.windows")
}

#[cfg(test)]
mod tests {
    use super::*;
    use solstone_core_installation_identity::{
        Generation, InstallationId, NamespaceName, journal_token_from_path,
    };

    fn guard_for(journal: &Path) -> GuardFields {
        GuardFields {
            namespace: NamespaceName::parse(
                "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
            )
            .unwrap(),
            id: InstallationId::parse("00112233445566778899aabbccddeeff").unwrap(),
            generation: Generation::new(1).unwrap(),
            journal_token: journal_token_from_path(journal).unwrap(),
        }
    }

    #[test]
    fn nonunix_render_and_parse_support_v7_v8_published_v8_and_v9() {
        let journal = Path::new(r"C:\journal");
        let sol_bin = Path::new(r"C:\install\it's\bin\solstone");
        let fields = guard_for(journal);

        let v7 =
            render_wrapper_version(WrapperCommand::Solstone, journal, sol_bin, None, 7).unwrap();
        let parsed_v7 = parse_wrapper(WrapperCommand::Solstone, &v7).unwrap();
        assert_eq!(parsed_v7.version, 7);
        assert_eq!(parsed_v7.journal, r"C:\journal");
        assert_eq!(parsed_v7.sol_bin, sol_bin);
        assert_eq!(parsed_v7.guard, None);

        let v8 =
            render_wrapper_version(WrapperCommand::Solstone, journal, sol_bin, Some(&fields), 8)
                .unwrap();
        let parsed_v8 = parse_wrapper(WrapperCommand::Solstone, &v8).unwrap();
        assert_eq!(parsed_v8.version, 8);
        assert_eq!(parsed_v8.guard, Some(fields.clone()));

        let published_v8 = v8.replacen(
            "managed by 'solstone journal config'.",
            "managed by 'journal config'.",
            1,
        );
        assert_eq!(
            parse_wrapper(WrapperCommand::Solstone, &published_v8)
                .unwrap()
                .version,
            8
        );

        let v9 = render_wrapper(WrapperCommand::Solstone, journal, sol_bin, &fields).unwrap();
        assert!(v9.contains(WRAPPER_MARKER));
        let parsed_v9 = parse_wrapper(WrapperCommand::Solstone, &v9).unwrap();
        assert_eq!(parsed_v9.version, 9);
        assert_eq!(parsed_v9.journal, r"C:\journal");
        assert_eq!(parsed_v9.sol_bin, sol_bin);
        assert_eq!(parsed_v9.guard, Some(fields.clone()));

        // Tampered v9 guard, v9 published alias, v10, and retired Sol command are rejected.
        assert!(
            parse_wrapper(
                WrapperCommand::Solstone,
                &v9.replace("&& [ -z \"${SOLSTONE_LOCAL_JOURNAL_ROOT:-}\" ]", "")
            )
            .is_none()
        );
        assert!(
            parse_wrapper(
                WrapperCommand::Solstone,
                &v9.replacen(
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
                &v9.replace("# managed-version: 9\n", "# managed-version: 10\n")
            )
            .is_none()
        );
        assert!(
            render_wrapper_version(
                WrapperCommand::Sol,
                journal,
                Path::new(r"C:\install\bin\sol"),
                Some(&fields),
                8
            )
            .is_err()
        );
        assert!(
            render_wrapper_version(
                WrapperCommand::Sol,
                journal,
                Path::new(r"C:\install\bin\sol"),
                Some(&fields),
                9
            )
            .is_err()
        );
    }
}

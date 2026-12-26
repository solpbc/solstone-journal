// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Shared managed-wrapper format types, templates, parsing, and rendering.
//!
//! Platform modules (`wrapper` on Unix, `wrapper_nonunix` elsewhere) own
//! platform-specific input validation, error ordering, guard comparison,
//! filesystem mutation, locking, and PATH updates.

use std::io;
use std::path::{Path, PathBuf};

use solstone_core_installation_identity::{GuardFields, parse_wrapper_guard, wrapper_guard_lines};

pub const WRAPPER_MARKER: &str = "# managed-version: 9";
pub const WRAPPER_VERSION: u8 = 9;

const WRAPPER_TEMPLATE: &str = r#"#!/bin/bash
# {binary} — managed by 'solstone journal config'. Edits will be overwritten.
# managed-version: 9
{guard}if [ -z "${SOLSTONE_JOURNAL_SOCKET:-}" ] && [ -z "${SOLSTONE_CONVEY_PORT:-}" ] && [ -z "${SOLSTONE_LOCAL_JOURNAL_ROOT:-}" ]; then
  : "${SOLSTONE_JOURNAL:={journal}}"
  export SOLSTONE_JOURNAL
fi
SOL_BIN='{sol_bin}'
# Warn when pyproject.toml or uv.lock is newer than .installed.
# Skipped silently if .installed is absent.
REPO_ROOT="${SOL_BIN%/.venv/bin/{binary}}"
if [ -f "$REPO_ROOT/.installed" ]; then
  if [ "$REPO_ROOT/pyproject.toml" -nt "$REPO_ROOT/.installed" ] \
     || [ "$REPO_ROOT/uv.lock" -nt "$REPO_ROOT/.installed" ]; then
    echo "{binary}: WARNING — venv is stale (pyproject.toml or uv.lock changed since last install). Run: cd $REPO_ROOT && make install" >&2
  fi
fi
if [ ! -x "$SOL_BIN" ]; then
    printf '{binary}: venv binary missing or not executable: %s\n' "$SOL_BIN" >&2
    exit 127
fi
exec "$SOL_BIN" "$@"
"#;

const WRAPPER_TEMPLATE_V8: &str = r#"#!/bin/bash
# {binary} — managed by 'solstone journal config'. Edits will be overwritten.
# managed-version: 8
{guard}: "${SOLSTONE_JOURNAL:={journal}}"
export SOLSTONE_JOURNAL
SOL_BIN='{sol_bin}'
# Warn when pyproject.toml or uv.lock is newer than .installed.
# Skipped silently if .installed is absent.
REPO_ROOT="${SOL_BIN%/.venv/bin/{binary}}"
if [ -f "$REPO_ROOT/.installed" ]; then
  if [ "$REPO_ROOT/pyproject.toml" -nt "$REPO_ROOT/.installed" ] \
     || [ "$REPO_ROOT/uv.lock" -nt "$REPO_ROOT/.installed" ]; then
    echo "{binary}: WARNING — venv is stale (pyproject.toml or uv.lock changed since last install). Run: cd $REPO_ROOT && make install" >&2
  fi
fi
if [ ! -x "$SOL_BIN" ]; then
    printf '{binary}: venv binary missing or not executable: %s\n' "$SOL_BIN" >&2
    exit 127
fi
exec "$SOL_BIN" "$@"
"#;

const WRAPPER_TEMPLATE_V7: &str = r#"#!/bin/bash
# {binary} — managed by 'journal config'. Edits will be overwritten.
# managed-version: 7
: "${SOLSTONE_JOURNAL:={journal}}"
export SOLSTONE_JOURNAL
SOL_BIN='{sol_bin}'
# Warn when pyproject.toml or uv.lock is newer than .installed.
# Skipped silently if .installed is absent.
REPO_ROOT="${SOL_BIN%/.venv/bin/{binary}}"
if [ -f "$REPO_ROOT/.installed" ]; then
  if [ "$REPO_ROOT/pyproject.toml" -nt "$REPO_ROOT/.installed" ] \
     || [ "$REPO_ROOT/uv.lock" -nt "$REPO_ROOT/.installed" ]; then
    echo "{binary}: WARNING — venv is stale (pyproject.toml or uv.lock changed since last install). Run: cd $REPO_ROOT && make install" >&2
  fi
fi
if [ ! -x "$SOL_BIN" ]; then
    printf '{binary}: venv binary missing or not executable: %s\n' "$SOL_BIN" >&2
    exit 127
fi
exec "$SOL_BIN" "$@"
"#;

/// Command names the managed wrapper format supports.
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
    /// Test-only override. Production keeps recovery copies under the owner home.
    pub backup_dir: Option<PathBuf>,
    /// Setup identity admission positively identified exact V1 launchers.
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

pub(crate) fn journal_path_str(journal: &Path) -> Result<&str, WrapperError> {
    journal
        .to_str()
        .ok_or_else(|| WrapperError("journal path is not valid UTF-8".into()))
}

pub(crate) fn validate_wrapper_target_utf8_and_chars(sol_bin: &Path) -> Result<&str, WrapperError> {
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
    Ok(sol_bin)
}

pub(crate) fn validate_wrapper_target_name(
    command: WrapperCommand,
    sol_bin: &str,
) -> Result<(), WrapperError> {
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
    Ok(())
}

pub(crate) fn reject_retired_sol_for_guarded_version(
    command: WrapperCommand,
    version: u8,
) -> Result<(), WrapperError> {
    if command == WrapperCommand::Sol && matches!(version, 8 | 9) {
        return Err(WrapperError(
            "this wrapper format does not publish the retired sol command".into(),
        ));
    }
    Ok(())
}

pub(crate) fn validate_wrapper_inputs_with(
    command: WrapperCommand,
    journal: &Path,
    sol_bin: &Path,
    validate_journal: impl FnOnce(&Path) -> Result<(), WrapperError>,
) -> Result<(), WrapperError> {
    validate_journal(journal)?;
    if !sol_bin.is_absolute() {
        return Err(WrapperError(format!(
            "{} wrapper target is not absolute: {}",
            command.as_str(),
            sol_bin.display()
        )));
    }
    validate_wrapper_target_utf8_and_chars(sol_bin)?;
    Ok(())
}

pub(crate) fn render_current_wrapper(
    command: WrapperCommand,
    journal: &Path,
    sol_bin: &Path,
    guard: &GuardFields,
    render_version: impl FnOnce(
        WrapperCommand,
        &Path,
        &Path,
        Option<&GuardFields>,
        u8,
    ) -> Result<String, WrapperError>,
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
    render_version(command, journal, sol_bin, Some(guard), WRAPPER_VERSION)
}

pub(crate) fn render_template(
    command: WrapperCommand,
    journal: &str,
    sol_bin: &str,
    guard: Option<&GuardFields>,
    version: u8,
    unsupported_version: impl FnOnce(u8) -> String,
) -> Result<String, WrapperError> {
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
        _ => Err(WrapperError(unsupported_version(version))),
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

pub(crate) fn parse_wrapper_with(
    command: WrapperCommand,
    content: &str,
    guard_matches_journal: impl FnOnce(&GuardFields, &str) -> bool,
    render_version: impl FnOnce(
        WrapperCommand,
        &Path,
        &Path,
        Option<&GuardFields>,
        u8,
    ) -> Result<String, WrapperError>,
) -> Option<ParsedWrapper> {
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
        .is_some_and(|guard| !guard_matches_journal(guard, &journal))
    {
        return None;
    }
    let canonical = render_version(
        command,
        Path::new(&journal),
        &sol_bin,
        guard.as_ref(),
        version,
    )
    .ok()?;
    // Published guarded version-8 wrappers used the alias in this comment.
    // Accept that exact predecessor rendering; every executable line and guard
    // must still match the checked template byte for byte.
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unescape_single_quoted_decodes_valid_sequences_and_rejects_malformed() {
        assert_eq!(unescape_single_quoted(""), Some(String::new()));
        assert_eq!(
            unescape_single_quoted("/install/bin/solstone"),
            Some("/install/bin/solstone".into())
        );
        assert_eq!(
            unescape_single_quoted(r"/a'\''quoted/.venv/bin/solstone"),
            Some("/a'quoted/.venv/bin/solstone".into())
        );
        assert_eq!(
            unescape_single_quoted(r"it'\''s'\'''\''bin/solstone"),
            Some("it's''bin/solstone".into())
        );

        for malformed in [
            "'",
            "a'b",
            r"a'\b",
            r"a'\'b",
            r"a'\xb",
            r"a'\''trailing'",
            r"a'\''truncated'\",
        ] {
            assert_eq!(
                unescape_single_quoted(malformed),
                None,
                "expected malformed escape to be rejected: {malformed:?}"
            );
        }
    }

    #[test]
    fn shared_command_paths_and_backup_dir_preserve_contracts() {
        assert_eq!(WrapperCommand::Sol.as_str(), "sol");
        assert_eq!(WrapperCommand::Solstone.as_str(), "solstone");
        assert_eq!(WrapperCommand::LegacyJournal.as_str(), "journal");

        let home = Path::new("/owner/home");
        let paths = wrapper_paths(home);
        assert_eq!(paths.solstone, home.join(".local/bin").join("solstone"));
        assert_eq!(
            paths.legacy_journal,
            home.join(".local/bin").join("journal")
        );

        let env = WrapperEnvironment {
            home_dir: home.to_path_buf(),
            curdir: PathBuf::new(),
            executable_dir: PathBuf::new(),
            backup_dir: None,
            legacy_replacement: false,
        };
        assert_eq!(
            env.backup_dir(),
            home.join(".local/share/solstone/setup-backups")
        );

        let overridden = WrapperEnvironment {
            backup_dir: Some(PathBuf::from("/custom/backups")),
            ..env
        };
        assert_eq!(overridden.backup_dir(), PathBuf::from("/custom/backups"));

        let err = WrapperError::from(io::Error::other("disk full"));
        assert_eq!(err.to_string(), "disk full");
    }
}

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

use solstone_core_installation_identity::{GuardFields, InstallationBinding, ProtectedJournals};

use crate::wrapper_format;
pub use crate::wrapper_format::{
    AliasState, ParsedWrapper, WRAPPER_MARKER, WRAPPER_VERSION, WrapperCommand, WrapperEnvironment,
    WrapperError, WrapperPaths, WrapperProvision, wrapper_paths,
};

const UNSUPPORTED: &str = "POSIX wrapper provisioning is unsupported on this platform";

pub fn render_wrapper(
    command: WrapperCommand,
    journal: &Path,
    sol_bin: &Path,
    guard: &GuardFields,
) -> Result<String, WrapperError> {
    wrapper_format::render_current_wrapper(command, journal, sol_bin, guard, render_wrapper_version)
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
    wrapper_format::reject_retired_sol_for_guarded_version(command, version)?;
    let journal = wrapper_format::journal_path_str(journal)?;
    let sol_bin = wrapper_format::validate_wrapper_target_utf8_and_chars(sol_bin)?;
    wrapper_format::validate_wrapper_target_name(command, sol_bin)?;
    wrapper_format::render_template(command, journal, sol_bin, guard, version, |version| {
        format!("unsupported managed wrapper version {version}")
    })
}

#[must_use]
pub fn parse_wrapper(command: WrapperCommand, content: &str) -> Option<ParsedWrapper> {
    wrapper_format::parse_wrapper_with(
        command,
        content,
        |guard, journal| guard.journal_token.to_path_buf() == Path::new(journal),
        render_wrapper_version,
    )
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
    wrapper_format::validate_wrapper_inputs_with(
        command,
        journal,
        sol_bin,
        validate_journal_path_for_wrapper,
    )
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
        Generation, InstallationId, NamespaceName, PlatformTag, journal_token_from_path,
        root_token_from_path,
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

    fn binding_for(root: &Path, journal: &Path) -> InstallationBinding {
        InstallationBinding {
            namespace: NamespaceName::parse(
                "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
            )
            .unwrap(),
            id: InstallationId::parse("00112233445566778899aabbccddeeff").unwrap(),
            generation: Generation::new(1).unwrap(),
            platform: PlatformTag::Windows,
            root_token: root_token_from_path(root).unwrap(),
            journal_token: journal_token_from_path(journal).unwrap(),
        }
    }

    #[test]
    fn nonunix_render_and_parse_support_v7_v8_published_v8_and_v9() {
        const FROZEN_V7_SOLSTONE: &str = concat!(
            "#!/bin/bash\n",
            "# solstone — managed by 'journal config'. Edits will be overwritten.\n",
            "# managed-version: 7\n",
            ": \"${SOLSTONE_JOURNAL:=C:\\journal}\"\n",
            "export SOLSTONE_JOURNAL\n",
            "SOL_BIN='C:\\install\\it'\\''s\\bin\\solstone'\n",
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
        const FROZEN_V8_CANONICAL: &str = concat!(
            "#!/bin/bash\n",
            "# solstone — managed by 'solstone journal config'. Edits will be overwritten.\n",
            "# managed-version: 8\n",
            "# solstone-installation-namespace: 0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef\n",
            "# solstone-installation-id: 00112233445566778899aabbccddeeff\n",
            "# solstone-installation-generation: 1\n",
            "# solstone-installation-journal-token: 43003a005c006a006f00750072006e0061006c00\n",
            ": \"${SOLSTONE_JOURNAL:=C:\\journal}\"\n",
            "export SOLSTONE_JOURNAL\n",
            "SOL_BIN='C:\\install\\it'\\''s\\bin\\solstone'\n",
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
            "# solstone-installation-journal-token: 43003a005c006a006f00750072006e0061006c00\n",
            ": \"${SOLSTONE_JOURNAL:=C:\\journal}\"\n",
            "export SOLSTONE_JOURNAL\n",
            "SOL_BIN='C:\\install\\it'\\''s\\bin\\solstone'\n",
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
            "# solstone-installation-journal-token: 43003a005c006a006f00750072006e0061006c00\n",
            "if [ -z \"${SOLSTONE_JOURNAL_SOCKET:-}\" ] && [ -z \"${SOLSTONE_CONVEY_PORT:-}\" ] && [ -z \"${SOLSTONE_LOCAL_JOURNAL_ROOT:-}\" ]; then\n",
            "  : \"${SOLSTONE_JOURNAL:=C:\\journal}\"\n",
            "  export SOLSTONE_JOURNAL\n",
            "fi\n",
            "SOL_BIN='C:\\install\\it'\\''s\\bin\\solstone'\n",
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

        let journal = Path::new(r"C:\journal");
        let sol_bin = Path::new(r"C:\install\it's\bin\solstone");
        let fields = guard_for(journal);

        let v7 =
            render_wrapper_version(WrapperCommand::Solstone, journal, sol_bin, None, 7).unwrap();
        assert_eq!(v7, FROZEN_V7_SOLSTONE);
        let parsed_v7 = parse_wrapper(WrapperCommand::Solstone, FROZEN_V7_SOLSTONE).unwrap();
        assert_eq!(parsed_v7.version, 7);
        assert_eq!(parsed_v7.journal, r"C:\journal");
        assert_eq!(parsed_v7.sol_bin, sol_bin);
        assert_eq!(parsed_v7.guard, None);

        let v8 =
            render_wrapper_version(WrapperCommand::Solstone, journal, sol_bin, Some(&fields), 8)
                .unwrap();
        assert_eq!(v8, FROZEN_V8_CANONICAL);
        let parsed_v8 = parse_wrapper(WrapperCommand::Solstone, FROZEN_V8_CANONICAL).unwrap();
        assert_eq!(parsed_v8.version, 8);
        assert_eq!(parsed_v8.guard, Some(fields.clone()));

        assert_eq!(
            parse_wrapper(WrapperCommand::Solstone, FROZEN_V8_PUBLISHED),
            Some(ParsedWrapper {
                journal: r"C:\journal".into(),
                sol_bin: sol_bin.to_path_buf(),
                version: 8,
                guard: Some(fields.clone()),
            })
        );

        let v9 = render_wrapper(WrapperCommand::Solstone, journal, sol_bin, &fields).unwrap();
        assert!(v9.contains(WRAPPER_MARKER));
        assert_eq!(v9, FROZEN_V9_CANONICAL);
        let parsed_v9 = parse_wrapper(WrapperCommand::Solstone, FROZEN_V9_CANONICAL).unwrap();
        assert_eq!(parsed_v9.version, 9);
        assert_eq!(parsed_v9.journal, r"C:\journal");
        assert_eq!(parsed_v9.sol_bin, sol_bin);
        assert_eq!(parsed_v9.guard, Some(fields.clone()));

        // Non-ASCII UTF-8 journal and quoted target round-trip through Windows UTF-16LE guard
        // tokens compared against UTF-8 wrapper text.
        let utf8_journal = Path::new(r"C:\owner\é\版本");
        let utf8_target = Path::new(r"C:\install\版本\it's\bin\solstone");
        let utf8_guard = guard_for(utf8_journal);
        let utf8_v9 = render_wrapper(
            WrapperCommand::Solstone,
            utf8_journal,
            utf8_target,
            &utf8_guard,
        )
        .unwrap();
        let parsed_utf8 = parse_wrapper(WrapperCommand::Solstone, &utf8_v9).unwrap();
        assert_eq!(parsed_utf8.version, 9);
        assert_eq!(parsed_utf8.journal, r"C:\owner\é\版本");
        assert_eq!(parsed_utf8.sol_bin, utf8_target);
        assert_eq!(parsed_utf8.guard, Some(utf8_guard));

        // Legacy aliases: v7 Sol, and v7/v8/published-v8/v9 LegacyJournal.
        let v7_sol = render_wrapper_version(
            WrapperCommand::Sol,
            journal,
            Path::new(r"C:\install\bin\sol"),
            None,
            7,
        )
        .unwrap();
        assert_eq!(
            parse_wrapper(WrapperCommand::Sol, &v7_sol).unwrap().version,
            7
        );
        for version in [7_u8, 8, 9] {
            let legacy_guard = (version >= 8).then_some(&fields);
            let legacy = render_wrapper_version(
                WrapperCommand::LegacyJournal,
                journal,
                Path::new(r"C:\install\bin\journal"),
                legacy_guard,
                version,
            )
            .unwrap();
            let parsed = parse_wrapper(WrapperCommand::LegacyJournal, &legacy).unwrap();
            assert_eq!(parsed.version, version);
            if version == 8 {
                let published = legacy.replacen(
                    "managed by 'solstone journal config'.",
                    "managed by 'journal config'.",
                    1,
                );
                assert_eq!(
                    parse_wrapper(WrapperCommand::LegacyJournal, &published)
                        .unwrap()
                        .version,
                    8
                );
            }
        }

        // Empty, foreign, malformed, tampered guard, mismatched journal, v9 published alias,
        // v10, wrong slot, and single-line edits are rejected.
        for rejected in [
            "",
            "#!/bin/sh\necho foreign\n",
            "# managed-version: abc\n",
            &v9.replace("&& [ -z \"${SOLSTONE_LOCAL_JOURNAL_ROOT:-}\" ]", ""),
            &v9.replacen(
                "managed by 'solstone journal config'.",
                "managed by 'journal config'.",
                1,
            ),
            &v9.replace("# managed-version: 9\n", "# managed-version: 10\n"),
            &v9.replace(
                "# solstone-installation-id: 00112233445566778899aabbccddeeff",
                "# solstone-installation-id: invalid",
            ),
            &v9.replace(
                "${SOLSTONE_JOURNAL:=C:\\journal}",
                "${SOLSTONE_JOURNAL:=C:\\other}",
            ),
            &v9.replace("exec \"$SOL_BIN\" \"$@\"", "exec /foreign/solstone \"$@\""),
            &format!("{v9}# extra line\n"),
        ] {
            assert_eq!(
                parse_wrapper(WrapperCommand::Solstone, rejected),
                None,
                "expected rejection for {rejected:?}"
            );
        }
        assert_eq!(parse_wrapper(WrapperCommand::LegacyJournal, &v9), None);
    }

    #[test]
    fn nonunix_error_order_relative_and_posix_targets_are_preserved() {
        let win_journal = Path::new(r"C:\journal");
        let fields = guard_for(win_journal);

        // Non-Unix parse/render skip validate_wrapper_inputs: unguarded v7/v8/v9 accept
        // POSIX-style paths and relative targets (non-absolute on Windows).
        for version in [7_u8, 8, 9] {
            for (journal, target) in [
                (Path::new("/journal"), Path::new("/install/bin/solstone")),
                (Path::new("/journal"), Path::new("bin/solstone")),
            ] {
                let rendered = render_wrapper_version(
                    WrapperCommand::Solstone,
                    journal,
                    target,
                    None,
                    version,
                )
                .unwrap();
                let parsed = parse_wrapper(WrapperCommand::Solstone, &rendered).unwrap();
                assert_eq!(parsed.version, version);
                assert_eq!(parsed.journal, journal.to_str().unwrap());
                assert_eq!(parsed.sol_bin, target);
                assert_eq!(parsed.guard, None);
            }
        }

        // Guarded v8/v9 with Windows drive journal also accept relative and POSIX-style targets.
        for version in [8_u8, 9] {
            for target in [
                Path::new("bin/solstone"),
                Path::new("/install/bin/solstone"),
            ] {
                let rendered = render_wrapper_version(
                    WrapperCommand::Solstone,
                    win_journal,
                    target,
                    Some(&fields),
                    version,
                )
                .unwrap();
                let parsed = parse_wrapper(WrapperCommand::Solstone, &rendered).unwrap();
                assert_eq!(parsed.version, version);
                assert_eq!(parsed.journal, r"C:\journal");
                assert_eq!(parsed.sol_bin, target);
                assert_eq!(parsed.guard, Some(fields.clone()));
            }
        }

        // render_wrapper retired-command and guard-mismatch messages.
        assert_eq!(
            render_wrapper(
                WrapperCommand::Sol,
                win_journal,
                Path::new(r"C:\install\bin\sol"),
                &fields,
            )
            .unwrap_err()
            .to_string(),
            "the current wrapper format does not publish the retired sol command"
        );
        assert_eq!(
            render_wrapper(
                WrapperCommand::LegacyJournal,
                win_journal,
                Path::new(r"C:\install\bin\journal"),
                &fields,
            )
            .unwrap_err()
            .to_string(),
            "the current wrapper format does not publish the retired journal command"
        );
        assert_eq!(
            render_wrapper(
                WrapperCommand::Solstone,
                Path::new(r"C:\other"),
                Path::new(r"C:\install\bin\solstone"),
                &fields,
            )
            .unwrap_err()
            .to_string(),
            "wrapper journal does not match its installation identity guard"
        );

        // Non-Unix checks retired Sol FIRST — even when target is relative, has newline, or
        // names the wrong executable.
        for version in [8_u8, 9] {
            for target in [
                Path::new("bin/sol"),
                Path::new("bin/sol\n"),
                Path::new(r"C:\install\bin\solstone"),
                Path::new(r"C:\install\bin\sol"),
            ] {
                assert_eq!(
                    render_wrapper_version(
                        WrapperCommand::Sol,
                        win_journal,
                        target,
                        Some(&fields),
                        version,
                    )
                    .unwrap_err()
                    .to_string(),
                    "this wrapper format does not publish the retired sol command"
                );
            }
        }

        // Non-Unix unsupported version keeps exact "unsupported managed wrapper version" wording.
        assert_eq!(
            render_wrapper_version(
                WrapperCommand::Solstone,
                win_journal,
                Path::new(r"C:\install\bin\solstone"),
                Some(&fields),
                10,
            )
            .unwrap_err()
            .to_string(),
            "unsupported managed wrapper version 10"
        );
        assert_eq!(
            render_wrapper_version(
                WrapperCommand::Solstone,
                win_journal,
                Path::new(r"C:\install\bin\other"),
                Some(&fields),
                9,
            )
            .unwrap_err()
            .to_string(),
            r"solstone wrapper target does not name the solstone executable: C:\install\bin\other"
        );
        assert_eq!(
            render_wrapper_version(
                WrapperCommand::Solstone,
                win_journal,
                Path::new("bin/solstone\n"),
                Some(&fields),
                9,
            )
            .unwrap_err()
            .to_string(),
            "wrapper target contains NUL or newline"
        );

        // Setup preflight validation stays separate from parse/render.
        assert!(validate_journal_path_for_wrapper(Path::new("relative")).is_ok());
        assert_eq!(
            validate_wrapper_inputs(
                WrapperCommand::Solstone,
                win_journal,
                Path::new("bin/solstone"),
            )
            .unwrap_err()
            .to_string(),
            "solstone wrapper target is not absolute: bin/solstone"
        );
        for bad_target in [
            "C:\\install\\bin\\solstone\n",
            "C:\\install\\bin\\solstone\0",
        ] {
            assert_eq!(
                validate_wrapper_inputs(
                    WrapperCommand::Solstone,
                    win_journal,
                    Path::new(bad_target),
                )
                .unwrap_err()
                .to_string(),
                "wrapper target contains NUL or newline"
            );
        }
        assert!(validate_wrapper_pair(win_journal, Path::new(r"C:\install\bin")).is_ok());
        assert_eq!(
            validate_wrapper_pair(win_journal, Path::new("relative/bin"))
                .unwrap_err()
                .to_string(),
            format!(
                "solstone wrapper target is not absolute: {}",
                Path::new("relative/bin").join("solstone").display()
            )
        );
    }

    #[test]
    fn nonunix_writes_stay_unsupported_and_foreign_launcher_is_preserved() {
        let dir = tempfile::tempdir().unwrap();
        let home = dir.path().join("home");
        let curdir = dir.path().join("repo");
        let exec_dir = dir.path().join("bin");
        fs::create_dir_all(home.join(".local/bin")).unwrap();
        fs::create_dir_all(&curdir).unwrap();
        fs::create_dir_all(&exec_dir).unwrap();

        let env = WrapperEnvironment {
            home_dir: home.clone(),
            curdir,
            executable_dir: exec_dir,
            backup_dir: None,
            legacy_replacement: false,
        };
        let paths = wrapper_paths(&home);
        fs::write(&paths.solstone, "#!/bin/sh\necho owner-custom\n").unwrap();

        assert_eq!(
            check_alias(&env, "solstone").unwrap(),
            (AliasState::Foreign, None)
        );
        assert_eq!(
            uninstall_wrappers(&env, &ProtectedJournals::new(PlatformTag::Windows)),
            Err((AliasState::Foreign, None))
        );
        assert_eq!(
            fs::read_to_string(&paths.solstone).unwrap(),
            "#!/bin/sh\necho owner-custom\n"
        );
        assert!(retire_legacy_launchers(&env).unwrap().is_empty());

        let win_journal = Path::new(r"C:\journal");
        let binding = binding_for(dir.path(), win_journal);
        assert_eq!(
            provision_wrappers(&env, win_journal, &binding)
                .unwrap_err()
                .to_string(),
            UNSUPPORTED
        );
        assert_eq!(
            write_wrappers_atomically(&[]).unwrap_err().to_string(),
            UNSUPPORTED
        );
        assert_eq!(
            write_wrappers_atomically_with(&[], |_, _| Ok(()))
                .unwrap_err()
                .to_string(),
            UNSUPPORTED
        );
        assert_eq!(wrapper_lock(&home).err().unwrap().to_string(), UNSUPPORTED);
        assert_eq!(
            legacy_backup_path("solstone", dir.path(), "20260101000000")
                .unwrap_err()
                .to_string(),
            UNSUPPORTED
        );
    }
}

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Shared managed-wrapper format templates and version constants.

pub const WRAPPER_MARKER: &str = "# managed-version: 9";
pub const WRAPPER_VERSION: u8 = 9;

pub(crate) const WRAPPER_TEMPLATE: &str = r#"#!/bin/bash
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

pub(crate) const WRAPPER_TEMPLATE_V8: &str = r#"#!/bin/bash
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

pub(crate) const WRAPPER_TEMPLATE_V7: &str = r#"#!/bin/bash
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

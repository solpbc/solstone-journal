// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use crate::manifest::{LOCAL_PATHS, ROOT_COMMANDS, known_token, process_command_tokens};

pub const JOURNAL_USAGE: &str = "Usage: solstone journal <command> [args...]\n";

const COMMON_COMMANDS: &[(&str, &str)] = &[
    ("open", "journal.cli.journal.help.desc.open"),
    ("mcp", "journal.cli.journal.help.desc.mcp"),
    ("status", "journal.cli.journal.help.desc.status"),
    ("up", "journal.cli.journal.help.desc.up"),
    ("down", "journal.cli.journal.help.desc.down"),
    ("setup", "journal.cli.journal.help.desc.setup"),
    ("doctor", "journal.cli.journal.help.desc.doctor"),
];

fn is_common_command(name: &str) -> bool {
    COMMON_COMMANDS.iter().any(|(token, _)| *token == name)
}

#[must_use]
pub fn render_help() -> String {
    render_help_for(solstone_core_cli_copy::ENGLISH)
}

pub(crate) fn render_help_for(locale: &str) -> String {
    let common_width = COMMON_COMMANDS
        .iter()
        .map(|(name, _)| name.len())
        .max()
        .unwrap_or(0);
    let common = COMMON_COMMANDS
        .iter()
        .filter(|(name, _)| known_token(name).is_some())
        .map(|(name, desc_id)| {
            let pad = common_width.saturating_sub(name.len()) + 2;
            let desc = solstone_core_cli_copy::render_for(locale, desc_id, &[]);
            format!("  {name}{:pad$}{desc}", "")
        })
        .collect::<Vec<_>>()
        .join("\n");
    let local = ROOT_COMMANDS
        .iter()
        .copied()
        .filter(|name| !is_common_command(name))
        .map(|name| format!("  {name}"))
        .chain(
            LOCAL_PATHS
                .iter()
                .map(|path| format!("  {} {}", path.group, path.leaf)),
        )
        .collect::<Vec<_>>()
        .join("\n");
    let processes = process_command_tokens()
        .filter(|name| !is_common_command(name))
        .map(|name| format!("  {name}"))
        .collect::<Vec<_>>()
        .join("\n");
    format!(
        "{}\n",
        solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.journal.help.overview.v2",
            [
                ("common", &common),
                ("local", &local),
                ("processes", &processes),
            ]
        )
    )
}

#[must_use]
pub fn version_line() -> String {
    format!("journal (solstone) {}\n", env!("CARGO_PKG_VERSION"))
}

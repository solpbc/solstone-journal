// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use crate::processes::{NATIVE_PROCESS_SPECS, native_process_spec_for, process_tokens};

pub use solstone_core_cli_boundary::{JOURNAL_HOST_COMMAND_COUNT, JOURNAL_HOST_COMMANDS};

pub const ROOT_COMMANDS: &[&str] = &[
    "--path",
    "path",
    "status",
    "root",
    "init",
    "notify",
    "indexer",
    "about",
    "setup-copy",
    #[cfg(all(feature = "journal-pds", not(target_os = "ios")))]
    "pds",
];
pub(crate) struct LocalPath {
    pub(crate) group: &'static str,
    pub(crate) leaf: &'static str,
    pub(crate) token: &'static str,
}

pub(crate) const LOCAL_PATHS: &[LocalPath] = &[
    LocalPath {
        group: "lock",
        leaf: "reset",
        token: "lock reset",
    },
    LocalPath {
        group: "archive",
        leaf: "export",
        token: "archive export",
    },
    LocalPath {
        group: "archive",
        leaf: "merge",
        token: "archive merge",
    },
    LocalPath {
        group: "facet",
        leaf: "doctor",
        token: "facet doctor",
    },
    LocalPath {
        group: "facet",
        leaf: "merge",
        token: "facet merge",
    },
    LocalPath {
        group: "recovery",
        leaf: "status",
        token: "recovery status",
    },
    LocalPath {
        group: "recovery",
        leaf: "retry",
        token: "recovery retry",
    },
    LocalPath {
        group: "recovery",
        leaf: "stop",
        token: "recovery stop",
    },
];
pub const JOURNAL_COMMAND_COUNT: usize =
    ROOT_COMMANDS.len() + NATIVE_PROCESS_SPECS.len() + LOCAL_PATHS.len();

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Primitive {
    Path,
    Status,
    Root,
    Init,
    Notify,
    Indexer,
    About,
    SetupCopy,
    #[cfg(all(feature = "journal-pds", not(target_os = "ios")))]
    Pds,
}

pub(crate) fn primitive_for(token: &str) -> Option<Primitive> {
    match token {
        "--path" | "path" => Some(Primitive::Path),
        "status" => Some(Primitive::Status),
        "root" => Some(Primitive::Root),
        "init" => Some(Primitive::Init),
        "notify" => Some(Primitive::Notify),
        "indexer" => Some(Primitive::Indexer),
        "about" => Some(Primitive::About),
        #[cfg(all(feature = "journal-pds", not(target_os = "ios")))]
        "pds" => Some(Primitive::Pds),
        "setup-copy" => Some(Primitive::SetupCopy),
        _ => None,
    }
}

pub(crate) fn known_token(value: &str) -> Option<&'static str> {
    ROOT_COMMANDS
        .iter()
        .copied()
        .find(|token| *token == value)
        .or_else(|| native_process_spec_for(value).map(|spec| spec.token))
}

pub(crate) fn local_for(group: &str, leaf: &str) -> Option<&'static str> {
    LOCAL_PATHS
        .iter()
        .find(|candidate| candidate.group == group && candidate.leaf == leaf)
        .map(|candidate| candidate.token)
}

pub(crate) fn process_command_tokens() -> impl Iterator<Item = &'static str> {
    process_tokens()
}

#[cfg(test)]
pub(crate) fn all_leaf_paths() -> Vec<Vec<&'static str>> {
    let mut paths = ROOT_COMMANDS
        .iter()
        .map(|token| vec![*token])
        .collect::<Vec<_>>();
    paths.extend(process_tokens().map(|token| vec![token]));
    paths.extend(LOCAL_PATHS.iter().map(|path| vec![path.group, path.leaf]));
    paths
}

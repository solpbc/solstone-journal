// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Pure managed-unit verification shared by service lifecycle and doctor checks.
//!
//! Kept separate from `plist.rs` (which renders new units) because accepting
//! existing legacy plists inspects historical log-path forms that new renders
//! never emit.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use plist::{Dictionary, Value};
use solstone_core_installation_identity::parse_service_guard_environment;
use solstone_core_operational_logs::parse_service_port;

/// Maximum service-unit byte size inspected by lifecycle and doctor checks.
pub const SERVICE_UNIT_BYTE_LIMIT: u64 = 1024 * 1024;

/// Canonical launcher paths for a service unit rooted under `home`.
#[must_use]
pub fn expected_service_launchers(home: &Path) -> [PathBuf; 3] {
    [
        home.join(".local/bin/journal"),
        home.join(".local/bin/solstone"),
        home.join(".local/bin/sol"),
    ]
}

/// Returns whether `arguments` (after `argv[0]`) is a journal-managed command tail.
#[must_use]
pub fn managed_service_command_tail(arguments: &[impl AsRef<str>]) -> bool {
    let tail = match arguments {
        [first, rest @ ..] if first.as_ref() == "journal" => rest,
        _ => arguments,
    };
    match tail {
        [verb, port]
            if matches!(verb.as_ref(), "start" | "supervisor")
                && parse_service_port(port.as_ref()).is_ok() =>
        {
            true
        }
        [verb] if verb.as_ref() == "supervisor" => true,
        _ => false,
    }
}

/// Returns true only when `bytes` is a strict XML launchd plist satisfying every
/// journal-managed invariant enforced by `solstone journal service uninstall`.
#[must_use]
pub fn is_managed_launchd_plist(bytes: &[u8], launcher: &Path, expected_label: &str) -> bool {
    let Ok(value) = Value::from_reader_xml(bytes) else {
        return false;
    };
    let Some(dict) = value.as_dictionary() else {
        return false;
    };
    // The renderer writes `ExitTimeOut`; a plist an older release wrote
    // without it is still ours.
    let allowed = BTreeSet::from([
        "EnvironmentVariables",
        "ExitTimeOut",
        "KeepAlive",
        "Label",
        "ProgramArguments",
        "RunAtLoad",
        "SoftResourceLimits",
        "StandardErrorPath",
        "StandardOutPath",
    ]);
    let keys = dict.keys().map(String::as_str).collect::<BTreeSet<_>>();
    if !keys.is_subset(&allowed)
        || !BTreeSet::from([
            "EnvironmentVariables",
            "KeepAlive",
            "Label",
            "ProgramArguments",
            "RunAtLoad",
        ])
        .is_subset(&keys)
    {
        return false;
    }
    let Some(arguments) = dict.get("ProgramArguments").and_then(Value::as_array) else {
        return false;
    };
    let args = arguments
        .iter()
        .map(Value::as_string)
        .collect::<Option<Vec<_>>>();
    let Some(args) = args else {
        return false;
    };
    let environment = dict
        .get("EnvironmentVariables")
        .and_then(Value::as_dictionary);
    let env_keys = environment.map(|env| env.keys().map(String::as_str).collect::<BTreeSet<_>>());
    let allowed_env = BTreeSet::from([
        "HOME",
        "PATH",
        "PYTHONUNBUFFERED",
        "_SOLSTONE_JOURNAL_OVERRIDE",
        "ANTHROPIC_API_KEY",
        "GOOGLE_API_KEY",
        "OPENAI_API_KEY",
        "PLAUD_ACCESS_TOKEN",
        "REVAI_ACCESS_TOKEN",
        "SOLSTONE_INSTALLATION_NAMESPACE",
        "SOLSTONE_INSTALLATION_ID",
        "SOLSTONE_INSTALLATION_GENERATION",
        "SOLSTONE_INSTALLATION_JOURNAL_TOKEN",
    ]);
    let keep_alive = dict.get("KeepAlive").and_then(Value::as_dictionary);
    let limits = dict
        .get("SoftResourceLimits")
        .and_then(Value::as_dictionary);
    dict.get("Label").and_then(Value::as_string) == Some(expected_label)
        && args.len() >= 2
        && launcher
            .to_str()
            .is_some_and(|expected| args[0] == expected)
        && managed_service_command_tail(&args[1..])
        && env_keys.is_some_and(|keys| {
            keys.is_subset(&allowed_env) && keys.contains("HOME") && keys.contains("PATH")
        })
        && environment.is_some_and(launchd_service_guard_is_valid)
        && environment
            .and_then(|env| env.get("PYTHONUNBUFFERED"))
            .is_none_or(|value| value == &Value::String("1".to_owned()))
        && environment.is_some_and(|env| env.values().all(|value| value.as_string().is_some()))
        && dict.get("RunAtLoad").and_then(Value::as_boolean) == Some(true)
        && launchd_keep_alive_is_managed(dict.get("KeepAlive"), keep_alive)
        && limits.is_none_or(|value| {
            value.len() == 1 && value.get("NumberOfFiles") == Some(&Value::Integer(4096_i64.into()))
        })
        && dict.get("ExitTimeOut").is_none_or(|value| {
            value
                .as_unsigned_integer()
                .is_some_and(|seconds| seconds > 0)
        })
        && launchd_logs_are_managed(dict)
}

fn launchd_service_guard_is_valid(environment: &Dictionary) -> bool {
    let mut guard = BTreeMap::new();
    for name in [
        "SOLSTONE_INSTALLATION_NAMESPACE",
        "SOLSTONE_INSTALLATION_ID",
        "SOLSTONE_INSTALLATION_GENERATION",
        "SOLSTONE_INSTALLATION_JOURNAL_TOKEN",
    ] {
        if let Some(value) = environment.get(name) {
            let Some(value) = value.as_string() else {
                return false;
            };
            guard.insert(name.to_owned(), value.to_owned());
        }
    }
    parse_service_guard_environment(&guard).is_ok()
}

fn launchd_keep_alive_is_managed(value: Option<&Value>, dictionary: Option<&Dictionary>) -> bool {
    value.and_then(Value::as_boolean) == Some(true)
        || dictionary.is_some_and(|value| {
            value.len() == 1 && value.get("SuccessfulExit") == Some(&Value::Boolean(false))
        })
}

fn launchd_logs_are_managed(dict: &Dictionary) -> bool {
    let stdout = dict.get("StandardOutPath").and_then(Value::as_string);
    let stderr = dict.get("StandardErrorPath").and_then(Value::as_string);
    match (stdout, stderr) {
        (None, None) => true,
        (Some(stdout), Some(stderr)) => {
            (stdout.ends_with("/health/service.log") && stdout == stderr)
                || (stdout.ends_with("/health/launchd-stdout.log")
                    && stderr.ends_with("/health/launchd-stderr.log"))
        }
        _ => false,
    }
}

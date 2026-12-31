// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use crate::facet_copy;
use solstone_core_cli_copy as cli_copy;
use std::collections::BTreeMap;
#[cfg(not(target_os = "ios"))]
use std::collections::BTreeSet;
use std::ffi::{OsStr, OsString};
#[cfg(not(target_os = "ios"))]
use std::fmt::Write as _;
use std::fs::{self, DirBuilder};
use std::io;
#[cfg(not(target_os = "ios"))]
use std::io::Write as _;
#[cfg(unix)]
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::path::{Path, PathBuf};

#[cfg(not(target_os = "ios"))]
use serde_json::Value;
use serde_json::json;
#[cfg(not(target_os = "ios"))]
use solstone_core_facets::append_action_log;
use solstone_core_facets::hold_facet_trust_lock;
#[cfg(not(target_os = "ios"))]
use solstone_core_import_sources::ImportSourcesError;
#[cfg(not(target_os = "ios"))]
use solstone_core_import_sources::archive::{
    ArchiveMergeOptions, ArchiveMergeResult, ArchivePlan, FullReindexRequester, ReindexStatus,
    RetryDisposition, merge_journal_archive, plan_journal_archive, preview_size,
};
#[cfg(not(target_os = "ios"))]
use solstone_core_indexer_query::{
    CountsResponse, IndexAccessError, Order, OwnerBoundary, SearchHit, SearchRequest, search,
};
#[cfg(not(target_os = "ios"))]
use solstone_core_indexer_store::db::reset_index;
#[cfg(not(target_os = "ios"))]
use solstone_core_indexer_store::scan::{
    RescanFileStatus, rebuild_edges, rescan_file, scan_journal,
};
#[cfg(not(target_os = "ios"))]
use solstone_core_indexer_store::{
    apply_classification_batch, drain_classifications, inspect_classifications,
};
use solstone_core_journal_archive::{
    ArchiveError, ArchiveSource, DayWindow, EncodeArchiveRequest, EncodeOptions,
    ExplicitArchiveOutputRequest, acquire_explicit_output_target, evaluate_lighter_export,
    publish_archive_with_options, summarize_offload_catalog,
};
#[cfg(not(target_os = "ios"))]
use solstone_core_journal_io::{AtomicWriteOptions, atomic_replace, write_bytes_exclusive};
use solstone_core_journal_io::{DirEntryKind, append_jsonl};

use solstone_core_journal::resolve_current_journal;

use crate::Outcome;

const EXIT_FAILED: u8 = 1;
const EXIT_USAGE: u8 = 64;
const EXIT_DATA: u8 = 65;
const EXIT_UNAVAILABLE: u8 = 69;
const EXIT_IO: u8 = 74;
#[cfg(not(target_os = "ios"))]
const EXIT_TEMPFAIL: u8 = 75;

pub(crate) fn dispatch(token: &str, args: &[OsString]) -> Outcome {
    match token {
        "lock reset" => lock_reset(args),
        "indexer" => indexer(args),
        "archive export" => archive_export(args),
        "archive merge" => archive_merge(args),
        "facet doctor" => facet_doctor(args),
        "facet merge" => facet_merge(args),
        "recovery help" => crate::recovery::help_command(args),
        "recovery status" => crate::recovery::status(args),
        "recovery retry" => crate::recovery::retry(args),
        "recovery stop" => crate::recovery::stop(args),
        _ => failure(
            token,
            &solstone_core_cli_copy::render_for(
                crate::terminal_language(),
                "journal.cli.journal.local.unknown",
                &[],
            ),
            EXIT_USAGE,
        ),
    }
}

fn lock_reset(args: &[OsString]) -> Outcome {
    const TOKEN: &str = "lock reset";
    let copy = |id| cli_copy::render_for(crate::terminal_language(), id, &[]);
    if crate::host::is_help_only(args) {
        return success(format!("{}\n", copy("journal.cli.journal.lock.help")));
    }
    if !args.is_empty() {
        return usage(TOKEN, &copy("journal.cli.journal.lock.argument"));
    }
    let root = match journal_root(TOKEN) {
        Ok(root) => root,
        Err(outcome) => return outcome,
    };
    match solstone_core_journal_config_write::dashboard_lock::reset_local(&root) {
        Ok(_) => success(format!("{}\n", copy("journal.cli.journal.lock.off"))),
        Err(_) => failure(TOKEN, &copy("journal.cli.journal.lock.failed"), EXIT_IO),
    }
}

#[cfg(not(target_os = "ios"))]
#[derive(Default)]
struct IndexerQuery {
    requested: bool,
    text: String,
    day: Option<String>,
    day_from: Option<String>,
    day_to: Option<String>,
    facet: Option<String>,
    agent: Option<String>,
    stream: Option<String>,
    limit: usize,
    offset: usize,
    top: usize,
}

#[cfg(not(target_os = "ios"))]
impl IndexerQuery {
    fn with_defaults() -> Self {
        Self {
            limit: 10,
            top: 5,
            ..Self::default()
        }
    }
}

fn indexer_output(args: &[OsString]) -> Option<&'static str> {
    if let Some((verb, options)) = args.split_first()
        && matches!(
            verb.to_str(),
            Some("status" | "path-lookup" | "classifications" | "drain")
        )
    {
        let mut options = options.iter();
        while let Some(option) = options.next() {
            if verb == "drain" && option == "--budget-seconds" {
                options.next();
            } else if option == "--json" {
                return None;
            }
        }
    }
    solstone_core_cli_copy::terminal_locale()
}

#[cfg(target_os = "ios")]
fn indexer(args: &[OsString]) -> Outcome {
    let requested = indexer_output(args);
    let locale = requested.unwrap_or(solstone_core_cli_copy::ENGLISH);
    failure_for(
        "indexer",
        &solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.journal.indexer.argument.ios",
            &[],
        ),
        EXIT_UNAVAILABLE,
        requested,
    )
}

#[cfg(not(target_os = "ios"))]
fn indexer(args: &[OsString]) -> Outcome {
    let requested = indexer_output(args);
    let locale = requested.unwrap_or(solstone_core_cli_copy::ENGLISH);
    let help = || {
        format!(
            "{}\n",
            solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.journal.indexer.help.main",
                &[]
            )
        )
    };

    if let Some((verb, rest)) = args.split_first()
        && verb == OsStr::new("drain")
    {
        let mut options = solstone_core_indexer_store::todo::DrainOptions::default();
        let mut json = false;
        let mut args = rest.iter();
        while let Some(arg) = args.next() {
            match arg.to_str() {
                Some("--force") => options.force = true,
                Some("--json") => json = true,
                Some("--budget-seconds") => {
                    let Some(seconds) = args
                        .next()
                        .and_then(|a| a.to_str())
                        .and_then(|a| a.parse::<u64>().ok())
                        .filter(|s| *s > 0)
                    else {
                        return usage_for(
                            "indexer drain",
                            &solstone_core_cli_copy::render_for(
                                locale,
                                "journal.cli.journal.indexer.argument.budget",
                                &[],
                            ),
                            requested,
                        );
                    };
                    options.budget = std::time::Duration::from_secs(seconds);
                }
                Some("--help" | "-h") => {
                    return success(format!(
                        "{}\n",
                        solstone_core_cli_copy::render_for(
                            locale,
                            "journal.cli.journal.indexer.help.drain",
                            &[]
                        )
                    ));
                }
                _ => {
                    return usage_for(
                        "indexer drain",
                        &solstone_core_cli_copy::render_for(
                            locale,
                            "journal.cli.journal.indexer.argument.argument",
                            &[],
                        ),
                        requested,
                    );
                }
            }
        }
        let journal = match journal_root_for("indexer", requested) {
            Ok(path) => path,
            Err(outcome) => return outcome,
        };
        return match solstone_core_indexer_store::todo::drain(&journal, options) {
            Ok(report) => {
                let text = if json {
                    format!(
                        "{}\n",
                        serde_json::to_string(&report).expect("serialize drain report")
                    )
                } else {
                    format!(
                        "{}\n",
                        solstone_core_cli_copy::MessageDetail::cardinal(
                            "journal.cli.journal.indexer.drain.result",
                            [
                                (
                                    "processed",
                                    i64::try_from(report.processed).unwrap_or(i64::MAX)
                                ),
                                (
                                    "remaining",
                                    i64::try_from(report.remaining.keys.len()).unwrap_or(i64::MAX)
                                )
                            ],
                            format!(
                                "applied {} search updates; {} failed; {} remain queued.",
                                report.processed,
                                report.failed,
                                report.remaining.keys.len()
                            ),
                            [("failed", &(report.failed))]
                        )
                        .render_for_output(requested)
                    )
                };
                if report.timed_out || report.failed > 0 {
                    Outcome::LocalFailure {
                        stdout: text,
                        stderr: String::new(),
                        exit: EXIT_IO,
                    }
                } else {
                    success(text)
                }
            }
            Err(error) => failure_for(
                "indexer drain",
                &error.cli_detail(locale),
                EXIT_IO,
                requested,
            ),
        };
    }

    if let Some((verb, rest)) = args.split_first()
        && verb == OsStr::new("status")
    {
        return indexer_status(rest, requested);
    }

    if let Some((verb, rest)) = args.split_first()
        && verb == OsStr::new("path-lookup")
    {
        return indexer_path_lookup(rest, requested);
    }

    if args
        .first()
        .is_some_and(|arg| arg == std::ffi::OsStr::new("classifications"))
    {
        let mut apply = false;
        let mut drain = false;
        let mut json = false;
        let mut index = 1;
        while index < args.len() {
            match args[index].to_str() {
                Some("--apply") if !apply => {
                    apply = true;
                    index += 1;
                }
                Some("--drain") if !drain => {
                    drain = true;
                    index += 1;
                }
                Some("--json") if !json => {
                    json = true;
                    index += 1;
                }
                Some("--help" | "-h") if args.len() == 2 => return success(help()),
                _ => {
                    return usage_for(
                        "indexer",
                        &solstone_core_cli_copy::render_for(
                            locale,
                            "journal.cli.journal.indexer.argument.duplicate",
                            &[],
                        ),
                        requested,
                    );
                }
            }
        }
        if drain && !apply {
            return usage_for(
                "indexer",
                &solstone_core_cli_copy::render_for(
                    locale,
                    "journal.cli.journal.indexer.argument.drain",
                    &[],
                ),
                requested,
            );
        }
        let journal = match journal_root_for("indexer", requested) {
            Ok(path) => path,
            Err(outcome) => return outcome,
        };
        let result = if drain {
            drain_classifications(&journal)
        } else if apply {
            apply_classification_batch(&journal)
        } else {
            inspect_classifications(&journal)
        };
        return match result {
            Ok(status) => {
                if json {
                    success(format!(
                        "{}\n",
                        serde_json::to_string(&status.to_json_value()).expect("serialize json")
                    ))
                } else {
                    success(status.format_human_in(locale))
                }
            }
            Err(error) => failure_for("indexer", &error.cli_detail(locale), EXIT_IO, requested),
        };
    }

    let mut reset = false;
    let mut rebuild = false;
    let mut rescan = false;
    let mut rescan_full = false;
    let mut rescan_file_path: Option<PathBuf> = None;
    let mut query = IndexerQuery::with_defaults();
    let mut index = 0;
    while index < args.len() {
        match args[index].to_str() {
            Some("--reset") if !reset => {
                reset = true;
                index += 1;
            }
            Some("--rebuild-edges") if !rebuild => {
                rebuild = true;
                index += 1;
            }
            Some("--rescan") if !rescan => {
                rescan = true;
                index += 1;
            }
            Some("--rescan-full") if !rescan_full => {
                rescan_full = true;
                index += 1;
            }
            Some("--rescan-file") if rescan_file_path.is_none() => {
                let Some(path) = args.get(index + 1) else {
                    return usage_for(
                        "indexer",
                        &solstone_core_cli_copy::render_for(
                            locale,
                            "journal.cli.journal.indexer.argument.file",
                            &[],
                        ),
                        requested,
                    );
                };
                rescan_file_path = Some(PathBuf::from(path));
                index += 2;
            }
            Some("-q" | "--query") if !query.requested => {
                query.requested = true;
                if let Some(value) = args.get(index + 1).and_then(|value| value.to_str())
                    && !value.starts_with('-')
                {
                    query.text = value.to_owned();
                    index += 2;
                } else {
                    index += 1;
                }
            }
            Some(value) if value.starts_with("--query=") && !query.requested => {
                query.requested = true;
                query.text = value["--query=".len()..].to_owned();
                index += 1;
            }
            Some("--day") if query.day.is_none() => {
                let Some(value) = utf8_value(args, index + 1) else {
                    return usage_for(
                        "indexer",
                        &solstone_core_cli_copy::render_for(
                            locale,
                            "journal.cli.journal.indexer.argument.missing.day",
                            &[],
                        ),
                        requested,
                    );
                };
                query.day = Some(value.to_owned());
                index += 2;
            }
            Some("--day-from") if query.day_from.is_none() => {
                let Some(value) = utf8_value(args, index + 1) else {
                    return usage_for(
                        "indexer",
                        &solstone_core_cli_copy::render_for(
                            locale,
                            "journal.cli.journal.indexer.argument.missing.day.from",
                            &[],
                        ),
                        requested,
                    );
                };
                query.day_from = Some(value.to_owned());
                index += 2;
            }
            Some("--day-to") if query.day_to.is_none() => {
                let Some(value) = utf8_value(args, index + 1) else {
                    return usage_for(
                        "indexer",
                        &solstone_core_cli_copy::render_for(
                            locale,
                            "journal.cli.journal.indexer.argument.missing.day.to",
                            &[],
                        ),
                        requested,
                    );
                };
                query.day_to = Some(value.to_owned());
                index += 2;
            }
            Some("--facet") if query.facet.is_none() => {
                let Some(value) = utf8_value(args, index + 1) else {
                    return usage_for(
                        "indexer",
                        &solstone_core_cli_copy::render_for(
                            locale,
                            "journal.cli.journal.indexer.argument.missing.facet",
                            &[],
                        ),
                        requested,
                    );
                };
                query.facet = Some(value.to_owned());
                index += 2;
            }
            Some("--agent" | "-a") if query.agent.is_none() => {
                let Some(value) = utf8_value(args, index + 1) else {
                    return usage_for(
                        "indexer",
                        &solstone_core_cli_copy::render_for(
                            locale,
                            "journal.cli.journal.indexer.argument.missing.agent",
                            &[],
                        ),
                        requested,
                    );
                };
                query.agent = Some(value.to_owned());
                index += 2;
            }
            Some("--stream") if query.stream.is_none() => {
                let Some(value) = utf8_value(args, index + 1) else {
                    return usage_for(
                        "indexer",
                        &solstone_core_cli_copy::render_for(
                            locale,
                            "journal.cli.journal.indexer.argument.missing.stream",
                            &[],
                        ),
                        requested,
                    );
                };
                query.stream = Some(value.to_owned());
                index += 2;
            }
            Some("--limit") => {
                let Some(value) = usize_value(args, index + 1) else {
                    return usage_for(
                        "indexer",
                        &solstone_core_cli_copy::render_for(
                            locale,
                            "journal.cli.journal.indexer.argument.missing.limit",
                            &[],
                        ),
                        requested,
                    );
                };
                query.limit = value;
                index += 2;
            }
            Some("--offset") => {
                let Some(value) = usize_value(args, index + 1) else {
                    return usage_for(
                        "indexer",
                        &solstone_core_cli_copy::render_for(
                            locale,
                            "journal.cli.journal.indexer.argument.missing.offset",
                            &[],
                        ),
                        requested,
                    );
                };
                query.offset = value;
                index += 2;
            }
            Some("--top") => {
                let Some(value) = usize_value(args, index + 1) else {
                    return usage_for(
                        "indexer",
                        &solstone_core_cli_copy::render_for(
                            locale,
                            "journal.cli.journal.indexer.argument.missing.top",
                            &[],
                        ),
                        requested,
                    );
                };
                query.top = value;
                index += 2;
            }
            Some("--help" | "-h") if args.len() == 1 => return success(help()),
            _ => {
                return usage_for(
                    "indexer",
                    &solstone_core_cli_copy::render_for(
                        locale,
                        "journal.cli.journal.indexer.argument.duplicate",
                        &[],
                    ),
                    requested,
                );
            }
        }
    }

    if rescan_file_path.is_some() && (rescan || rescan_full) {
        return usage_for(
            "indexer",
            &solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.journal.indexer.argument.rescan.conflict",
                &[],
            ),
            requested,
        );
    }
    if !reset
        && !rebuild
        && !rescan
        && !rescan_full
        && rescan_file_path.is_none()
        && !query.requested
    {
        return success(help());
    }

    let journal = match journal_root_for("indexer", requested) {
        Ok(path) => path,
        Err(outcome) => return outcome,
    };
    let mut stdout = String::new();
    let mut stderr = String::new();
    let mut full_rescan_failed = 0;

    if reset && let Err(error) = reset_index(&journal) {
        return failure_for(
            "indexer",
            &solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.journal.indexer.error.reset",
                [("detail", &(error.cli_detail(locale)))],
            ),
            EXIT_IO,
            requested,
        );
    }

    if rebuild {
        match rebuild_edges(&journal) {
            Ok(report) => {
                for warning in report.warnings {
                    stderr.push_str(&format!(
                        "{}\n",
                        solstone_core_cli_copy::display_for(
                            locale,
                            "journal.cli.journal.indexer.warning",
                            [("warning", &warning.render_for_output(requested))]
                        )
                    ));
                }
                if report.failed > 0 {
                    return Outcome::LocalFailure {
                        stdout,
                        stderr,
                        exit: EXIT_IO,
                    };
                }
            }
            Err(error) => {
                return failure_for(
                    "indexer",
                    &solstone_core_cli_copy::display_for(
                        locale,
                        "journal.cli.journal.indexer.error.rebuild",
                        [("detail", &(error.cli_detail(locale)))],
                    ),
                    EXIT_IO,
                    requested,
                );
            }
        }
    }

    if let Some(path) = rescan_file_path {
        match rescan_file(&journal, &path) {
            Ok(RescanFileStatus::Indexed { warnings }) => {
                for warning in warnings {
                    stderr.push_str(&format!(
                        "{}\n",
                        solstone_core_cli_copy::display_for(
                            locale,
                            "journal.cli.journal.indexer.warning",
                            [("warning", &warning.render_for_output(requested))]
                        )
                    ));
                }
            }
            Ok(RescanFileStatus::Declined) => {
                return failure_for(
                    "indexer",
                    &solstone_core_cli_copy::render_for(
                        locale,
                        "journal.cli.journal.indexer.argument.unsupported",
                        &[],
                    ),
                    EXIT_UNAVAILABLE,
                    requested,
                );
            }
            Err(error) => {
                return failure_for(
                    "indexer",
                    &solstone_core_cli_copy::display_for(
                        locale,
                        "journal.cli.journal.indexer.error.file",
                        [("detail", &(error.cli_detail(locale)))],
                    ),
                    EXIT_IO,
                    requested,
                );
            }
        }
    } else if rescan || rescan_full {
        match scan_journal(&journal, rescan_full) {
            Ok(report) => {
                for warning in report.warnings {
                    stderr.push_str(&format!(
                        "{}\n",
                        solstone_core_cli_copy::display_for(
                            locale,
                            "journal.cli.journal.indexer.warning",
                            [("warning", &warning.render_for_output(requested))]
                        )
                    ));
                }
                if report.deferred_to_full {
                    writeln!(
                        stdout,
                        "{}",
                        solstone_core_cli_copy::render_for(
                            locale,
                            "journal.cli.journal.indexer.scan.deferred",
                            &[]
                        )
                    )
                    .expect("write string");
                } else {
                    let summary = if report.failed > 0 {
                        solstone_core_cli_copy::MessageDetail::cardinal(
                            "journal.cli.journal.indexer.scan.failed",
                            [("indexed", i64::try_from(report.indexed).unwrap_or(i64::MAX))],
                            format!(
                                "Indexed {} file(s), removed {}, skipped {}, failed {}",
                                report.indexed, report.removed, report.skipped, report.failed
                            ),
                            [
                                ("removed", &(report.removed)),
                                ("skipped", &(report.skipped)),
                                ("failed", &(report.failed)),
                            ],
                        )
                        .render_for_output(requested)
                    } else {
                        solstone_core_cli_copy::MessageDetail::cardinal(
                            "journal.cli.journal.indexer.scan.summary",
                            [("indexed", i64::try_from(report.indexed).unwrap_or(i64::MAX))],
                            format!(
                                "Indexed {} file(s), removed {}, skipped {}",
                                report.indexed, report.removed, report.skipped
                            ),
                            [
                                ("removed", &(report.removed)),
                                ("skipped", &(report.skipped)),
                            ],
                        )
                        .render_for_output(requested)
                    };
                    writeln!(stdout, "{summary}").expect("write string");
                }
                if rescan_full && !reset && !rebuild && report.edge_rows_inserted == 0 {
                    writeln!(
                        stdout,
                        "{}",
                        solstone_core_cli_copy::render_for(
                            locale,
                            "journal.cli.journal.indexer.scan.connections",
                            &[]
                        )
                    )
                    .expect("write string");
                }
                // A full rescan is an operator's repair, so it says when files failed.
                // A light rescan keeps exit 0: the nightly processing runs it, and a
                // failed file there is retried by the next scan.
                if rescan_full {
                    full_rescan_failed = report.failed;
                }
            }
            Err(error) => {
                return failure_for(
                    "indexer",
                    &solstone_core_cli_copy::display_for(
                        locale,
                        "journal.cli.journal.indexer.error.scan",
                        [("detail", &(error.cli_detail(locale)))],
                    ),
                    EXIT_IO,
                    requested,
                );
            }
        }
    }

    if query.requested {
        if query.text.is_empty() {
            if !stdout.is_empty() {
                print!("{stdout}");
                stdout.clear();
            }
            if !stderr.is_empty() {
                eprint!("{stderr}");
                stderr.clear();
            }
            if let Err((message, exit)) = run_interactive_indexer_query(&journal, &query) {
                return failure_for("indexer", &message, exit, requested);
            }
        } else {
            match run_one_indexer_query(&journal, &query.text, &query) {
                Ok(output) => stdout.push_str(&output),
                Err((message, exit)) => {
                    stderr.push_str(&format!(
                        "{}\n",
                        solstone_core_cli_copy::display_for(
                            locale,
                            "journal.cli.journal.indexer.query.error",
                            [("detail", &(message))]
                        )
                    ));
                    return Outcome::LocalFailure {
                        stdout,
                        stderr,
                        exit,
                    };
                }
            }
        }
    }

    if full_rescan_failed > 0 {
        writeln!(stderr, "{}", solstone_core_cli_copy::MessageDetail::cardinal("journal.cli.journal.indexer.scan.failure", [("failed", i64::try_from(full_rescan_failed).unwrap_or(i64::MAX))], format!("solstone journal indexer: {full_rescan_failed} update(s) couldn't be indexed; see the warnings above"), []).render_for_output(requested)).expect("write string");
        return Outcome::LocalFailure {
            stdout,
            stderr,
            exit: EXIT_FAILED,
        };
    }

    Outcome::LocalSuccess { stdout, stderr }
}

/// Read-only: measures the index against the journal and changes neither.
#[cfg(not(target_os = "ios"))]
fn indexer_status(args: &[OsString], requested: Option<&str>) -> Outcome {
    let locale = requested.unwrap_or(solstone_core_cli_copy::ENGLISH);
    let help = || {
        format!(
            "{}\n",
            solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.journal.indexer.help.status",
                &[]
            )
        )
    };
    if args.len() == 1 && matches!(args[0].to_str(), Some("--help" | "-h")) {
        return success(help());
    }
    let mut json_output = false;
    for arg in args {
        match arg.to_str() {
            Some("--json") if !json_output => json_output = true,
            _ => {
                return usage_for(
                    "indexer status",
                    &solstone_core_cli_copy::render_for(
                        locale,
                        "journal.cli.journal.indexer.argument.duplicate",
                        &[],
                    ),
                    requested,
                );
            }
        }
    }
    let journal = match journal_root_for("indexer status", requested) {
        Ok(journal) => journal,
        Err(outcome) => return outcome,
    };
    match indexer_status_report(&journal, json_output) {
        Ok(report) => success(report),
        Err(error) => failure_for(
            "indexer status",
            &error.cli_detail(locale),
            EXIT_IO,
            requested,
        ),
    }
}

#[cfg(not(target_os = "ios"))]
fn indexer_status_report(
    journal: &Path,
    json_output: bool,
) -> Result<String, solstone_core_indexer_store::StoreError> {
    let requested = if json_output {
        None
    } else {
        solstone_core_cli_copy::terminal_locale()
    };
    let locale = requested.unwrap_or(solstone_core_cli_copy::ENGLISH);
    let status = solstone_core_indexer_store::status::inspect_index_in(journal, locale)?;
    let observations =
        solstone_core_system_health::read_indexing_observations(journal, jiff::Timestamp::now());
    let health = solstone_core_system_health::evaluate_index_health_of_in(
        journal,
        &status,
        &observations,
        locale,
    );
    if json_output {
        let mut value = status.to_json_value();
        value["health"] = serde_json::to_value(&health).expect("serialize index health");
        return Ok(format!("{value}\n"));
    }
    let mut report = format!(
        "{}\n",
        solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.journal.indexer.status.health",
            [
                ("state", &(health.state.as_str())),
                ("description", &(health.text))
            ]
        )
    );
    if let Some(failure) = health.failure {
        let failure = serde_json::to_value(failure).expect("serialize index failure");
        writeln!(
            report,
            "{}",
            solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.journal.indexer.status.failure",
                [(
                    "reason",
                    &(failure.as_str().expect("index failures are strings"))
                )]
            )
        )
        .expect("write string");
    }
    writeln!(
        report,
        "{}",
        solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.journal.indexer.status.queued",
            [("queued", &(health.queued))]
        )
    )
    .expect("write string");
    writeln!(
        report,
        "{}",
        solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.journal.indexer.status.removals",
            [("removals", &(health.failed_deletions))]
        )
    )
    .expect("write string");
    if let Some(age_ms) = health.oldest_queued_age_ms {
        let seconds = age_ms / 1000;
        let waiting = match seconds {
            0..60 => solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.journal.indexer.status.wait.seconds",
                [("seconds", &(seconds))],
            ),
            60..3_600 => solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.journal.indexer.status.wait.minutes",
                [("minutes", &(seconds / 60))],
            ),
            3_600..86_400 => solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.journal.indexer.status.wait.hours",
                [
                    ("hours", &(seconds / 3_600)),
                    ("minutes", &(seconds % 3_600 / 60)),
                ],
            ),
            _ => solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.journal.indexer.status.wait.days",
                [
                    ("days", &(seconds / 86_400)),
                    ("hours", &(seconds % 86_400 / 3_600)),
                ],
            ),
        };
        writeln!(report, "{waiting}").expect("write string");
    }
    match health.last_finished_check_at_ms {
        Some(at_ms) => writeln!(
            report,
            "{}",
            solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.journal.indexer.status.check",
                [
                    ("time", &solstone_core_time::utc_minute_display(at_ms)),
                    ("indexed", &(health.check_indexed)),
                    ("removed", &(health.check_removed))
                ]
            )
        )
        .expect("write string"),
        None => writeln!(
            report,
            "{}",
            solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.journal.indexer.status.check.absent",
                &[]
            )
        )
        .expect("write string"),
    }
    if health.check_overdue {
        writeln!(
            report,
            "{}",
            solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.journal.indexer.status.check.overdue",
                &[]
            )
        )
        .expect("write string");
    }
    report.push_str(&status.format_human_in(locale));
    Ok(report)
}

#[cfg(not(target_os = "ios"))]
fn indexer_path_lookup(args: &[OsString], requested: Option<&str>) -> Outcome {
    let locale = requested.unwrap_or(solstone_core_cli_copy::ENGLISH);
    let help = || {
        format!(
            "{}\n",
            solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.journal.indexer.help.path",
                &[]
            )
        )
    };
    if args.len() == 1 && matches!(args[0].to_str(), Some("--help" | "-h")) {
        return success(help());
    }
    let mut apply = false;
    let mut json_output = false;
    for arg in args {
        match arg.to_str() {
            Some("--apply") if !apply => apply = true,
            Some("--json") if !json_output => json_output = true,
            _ => {
                return usage_for(
                    "indexer path-lookup",
                    &solstone_core_cli_copy::render_for(
                        locale,
                        "journal.cli.journal.indexer.argument.duplicate",
                        &[],
                    ),
                    requested,
                );
            }
        }
    }
    let journal = match journal_root_for("indexer path-lookup", requested) {
        Ok(journal) => journal,
        Err(outcome) => return outcome,
    };
    let result = if apply {
        solstone_core_indexer_store::apply_path_lookup(&journal)
    } else {
        solstone_core_indexer_store::inspect_path_lookup(&journal)
    };
    match result {
        Ok(status) => {
            let stdout = if json_output {
                format!("{}\n", json!({ "ready": status.ready }))
            } else {
                format!(
                    "{}\n",
                    if status.ready {
                        solstone_core_cli_copy::render_for(
                            locale,
                            "journal.cli.journal.indexer.path.ready",
                            &[],
                        )
                    } else {
                        solstone_core_cli_copy::render_for(
                            locale,
                            "journal.cli.journal.indexer.path.unready",
                            &[],
                        )
                    }
                )
            };
            success(stdout)
        }
        Err(error) => failure_for(
            "indexer path-lookup",
            &error.cli_detail(locale),
            EXIT_TEMPFAIL,
            requested,
        ),
    }
}

#[cfg(not(target_os = "ios"))]
fn utf8_value(args: &[OsString], index: usize) -> Option<&str> {
    args.get(index).and_then(|value| value.to_str())
}

#[cfg(not(target_os = "ios"))]
fn usize_value(args: &[OsString], index: usize) -> Option<usize> {
    utf8_value(args, index)?.parse().ok()
}

#[cfg(not(target_os = "ios"))]
fn run_interactive_indexer_query(
    journal: &Path,
    options: &IndexerQuery,
) -> Result<(), (String, u8)> {
    let locale =
        solstone_core_cli_copy::terminal_locale().unwrap_or(solstone_core_cli_copy::ENGLISH);
    loop {
        print!(
            "{} ",
            solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.journal.indexer.query.prompt",
                &[]
            )
        );
        io::stdout().flush().map_err(|error| {
            (
                solstone_core_cli_copy::display_for(
                    locale,
                    "journal.cli.journal.indexer.query.output",
                    [("error", &(error))],
                ),
                EXIT_IO,
            )
        })?;
        let mut query = String::new();
        let read = io::stdin().read_line(&mut query).map_err(|error| {
            (
                solstone_core_cli_copy::display_for(
                    locale,
                    "journal.cli.journal.indexer.query.input",
                    [("error", &(error))],
                ),
                EXIT_IO,
            )
        })?;
        if read == 0 || query.trim().is_empty() {
            return Ok(());
        }
        let output = run_one_indexer_query(journal, query.trim(), options)?;
        print!("{output}");
        io::stdout().flush().map_err(|error| {
            (
                solstone_core_cli_copy::display_for(
                    locale,
                    "journal.cli.journal.indexer.query.output",
                    [("error", &(error))],
                ),
                EXIT_IO,
            )
        })?;
    }
}

#[cfg(not(target_os = "ios"))]
fn run_one_indexer_query(
    journal: &Path,
    query: &str,
    options: &IndexerQuery,
) -> Result<String, (String, u8)> {
    let mut request = SearchRequest::new(query, Order::Relevance);
    request.limit = options.limit;
    request.offset = options.offset;
    request.day = options.day.clone();
    request.day_from = options.day_from.clone();
    request.day_to = options.day_to.clone();
    request.facet = options.facet.clone();
    request.agent = options.agent.clone();
    request.stream = options.stream.clone();
    request.counts = true;
    request.body_owner_words = true;
    let today = solstone_core_journal_config::owner_zone(journal)
        .to_datetime(jiff::Timestamp::now())
        .date();
    let response = search(journal, OwnerBoundary, &request, today).map_err(index_query_error)?;
    let counts = response.counts.unwrap_or_default();
    Ok(format_indexer_query(
        &counts,
        &response.results,
        options.offset,
        options.top,
    ))
}

#[cfg(not(target_os = "ios"))]
fn index_query_error(error: IndexAccessError) -> (String, u8) {
    let locale =
        solstone_core_cli_copy::terminal_locale().unwrap_or(solstone_core_cli_copy::ENGLISH);
    let exit = if error.reason() == "index_locked" {
        EXIT_TEMPFAIL
    } else {
        EXIT_UNAVAILABLE
    };
    let message = match error {
        IndexAccessError::Absent { path } => solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.journal.indexer.query.absent",
            [("path", &(path.display()))],
        ),
        IndexAccessError::Locked { path, detail } => solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.journal.indexer.query.locked",
            [("path", &(path.display())), ("detail", &(detail))],
        ),
        IndexAccessError::Unreadable { path, detail } => solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.journal.indexer.query.unreadable",
            [("path", &(path.display())), ("detail", &(detail))],
        ),
        IndexAccessError::Empty { path } => solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.journal.indexer.query.empty",
            [("path", &(path.display()))],
        ),
        IndexAccessError::ConnectionCorpusRefusal(_) => solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.journal.indexer.query.owner",
            &[],
        ),
    };
    (message, exit)
}

#[cfg(not(target_os = "ios"))]
fn format_indexer_query(
    counts: &CountsResponse,
    results: &[SearchHit],
    offset: usize,
    top: usize,
) -> String {
    let locale =
        solstone_core_cli_copy::terminal_locale().unwrap_or(solstone_core_cli_copy::ENGLISH);
    let facets = top_count_column(&counts.facets, top);
    let agents = top_count_column(&counts.agents, top);
    let days = top_day_column(&counts.days, top);
    let mut output = String::new();
    writeln!(
        output,
        "{}\n",
        solstone_core_cli_copy::MessageDetail::cardinal(
            "journal.cli.journal.indexer.query.total",
            [("total", i64::try_from(counts.total).unwrap_or(i64::MAX))],
            format!("Total: {} chunks", counts.total),
            []
        )
        .render_for_output(solstone_core_cli_copy::terminal_locale())
    )
    .expect("write string");
    writeln!(
        output,
        "{:<20} {:<20} {:<20}",
        solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.journal.indexer.query.column.facet",
            &[]
        ),
        solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.journal.indexer.query.column.agent",
            &[]
        ),
        solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.journal.indexer.query.column.day",
            &[]
        )
    )
    .expect("write string");
    writeln!(output, "{}", "-".repeat(60)).expect("write string");
    for index in 0..facets.len().max(agents.len()).max(days.len()) {
        writeln!(
            output,
            "{:<20} {:<20} {:<20}",
            facets.get(index).map(String::as_str).unwrap_or(""),
            agents.get(index).map(String::as_str).unwrap_or(""),
            days.get(index).map(String::as_str).unwrap_or("")
        )
        .expect("write string");
    }
    output.push('\n');

    if counts.total == 0 || results.is_empty() {
        writeln!(
            output,
            "{}",
            solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.journal.indexer.query.none",
                &[]
            )
        )
        .expect("write string");
        return output;
    }
    writeln!(
        output,
        "{}\n",
        solstone_core_cli_copy::MessageDetail::cardinal(
            "journal.cli.journal.indexer.query.showing",
            [("total", i64::try_from(counts.total).unwrap_or(i64::MAX))],
            format!(
                "Showing {}-{} of {} results",
                offset + 1,
                offset + results.len(),
                counts.total
            ),
            [
                ("first", &(offset + 1)),
                ("last", &(offset + results.len()))
            ]
        )
        .render_for_output(solstone_core_cli_copy::terminal_locale())
    )
    .expect("write string");
    for (index, hit) in results.iter().enumerate() {
        let text = hit.text.replace('\n', " ");
        let mut snippet = text.chars().take(100).collect::<String>();
        if text.chars().count() > 100 {
            snippet.push_str("...");
        }
        let facet = if hit.metadata.facet.is_empty() {
            String::new()
        } else {
            format!(" ({})", hit.metadata.facet)
        };
        writeln!(
            output,
            "{}. {} {}{}: {}",
            offset + index + 1,
            hit.metadata.day,
            hit.metadata.agent,
            facet,
            snippet
        )
        .expect("write string");
    }
    output
}

#[cfg(not(target_os = "ios"))]
fn top_count_column(values: &BTreeMap<String, u64>, top: usize) -> Vec<String> {
    let mut entries = values.iter().collect::<Vec<_>>();
    entries.sort_by(|left, right| right.1.cmp(left.1).then_with(|| left.0.cmp(right.0)));
    format_count_column(entries, values.len(), top)
}

#[cfg(not(target_os = "ios"))]
fn top_day_column(values: &BTreeMap<String, u64>, top: usize) -> Vec<String> {
    let mut entries = values.iter().collect::<Vec<_>>();
    entries.sort_by(|left, right| right.0.cmp(left.0));
    format_count_column(entries, values.len(), top)
}

#[cfg(not(target_os = "ios"))]
fn format_count_column(entries: Vec<(&String, &u64)>, total: usize, top: usize) -> Vec<String> {
    let locale =
        solstone_core_cli_copy::terminal_locale().unwrap_or(solstone_core_cli_copy::ENGLISH);
    let mut lines = entries
        .into_iter()
        .take(top)
        .map(|(name, count)| format!("{name} ({count})"))
        .collect::<Vec<_>>();
    if total > top {
        lines.push(solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.journal.indexer.query.more",
            [("remaining", &(total - top))],
        ));
    }
    lines
}

mod archive_copy;

fn archive_export(args: &[OsString]) -> Outcome {
    let locale = crate::terminal_language();
    let mut output: Option<PathBuf> = None;
    let mut without_processed_media = false;
    let mut quiet = false;
    let mut day: Option<String> = None;
    let mut from: Option<String> = None;
    let mut to: Option<String> = None;
    let mut index = 0;
    while index < args.len() {
        match args[index].to_str() {
            Some("--out") if output.is_none() => {
                let Some(value) = args.get(index + 1) else {
                    return usage(
                        "archive export",
                        &solstone_core_cli_copy::render_for(
                            locale,
                            "journal.cli.journal.archive.out.required",
                            &[],
                        ),
                    );
                };
                output = Some(PathBuf::from(value));
                index += 2;
            }
            Some("--without-processed-media") if !without_processed_media => {
                without_processed_media = true;
                index += 1;
            }
            Some("--quiet") if !quiet => {
                quiet = true;
                index += 1;
            }
            Some("--day") if day.is_none() => {
                let Some(value) = args.get(index + 1).and_then(|value| value.to_str()) else {
                    return usage(
                        "archive export",
                        &solstone_core_cli_copy::render_for(
                            locale,
                            "journal.cli.journal.archive.day.required",
                            &[],
                        ),
                    );
                };
                if !valid_day(value) {
                    return failure(
                        "archive export",
                        &solstone_core_cli_copy::render_for(
                            locale,
                            "journal.cli.journal.archive.day.invalid",
                            &[],
                        ),
                        EXIT_DATA,
                    );
                }
                day = Some(value.to_owned());
                index += 2;
            }
            Some("--from") if from.is_none() => {
                let Some(value) = args.get(index + 1).and_then(|value| value.to_str()) else {
                    return usage(
                        "archive export",
                        &solstone_core_cli_copy::render_for(
                            locale,
                            "journal.cli.journal.archive.from.required",
                            &[],
                        ),
                    );
                };
                if !valid_day(value) {
                    return failure(
                        "archive export",
                        &solstone_core_cli_copy::render_for(
                            locale,
                            "journal.cli.journal.archive.from.invalid",
                            &[],
                        ),
                        EXIT_DATA,
                    );
                }
                from = Some(value.to_owned());
                index += 2;
            }
            Some("--to") if to.is_none() => {
                let Some(value) = args.get(index + 1).and_then(|value| value.to_str()) else {
                    return usage(
                        "archive export",
                        &solstone_core_cli_copy::render_for(
                            locale,
                            "journal.cli.journal.archive.to.required",
                            &[],
                        ),
                    );
                };
                if !valid_day(value) {
                    return failure(
                        "archive export",
                        &solstone_core_cli_copy::render_for(
                            locale,
                            "journal.cli.journal.archive.to.invalid",
                            &[],
                        ),
                        EXIT_DATA,
                    );
                }
                to = Some(value.to_owned());
                index += 2;
            }
            Some("--help" | "-h") if args.len() == 1 => {
                return success(format!(
                    "{}\n",
                    solstone_core_cli_copy::render_for(
                        locale,
                        "journal.cli.journal.archive.export.help.v2",
                        &[]
                    )
                ));
            }
            _ => {
                return usage(
                    "archive export",
                    &solstone_core_cli_copy::render_for(
                        locale,
                        "journal.cli.journal.archive.argument",
                        &[],
                    ),
                );
            }
        }
    }
    if day.is_some() && (from.is_some() || to.is_some()) {
        return usage(
            "archive export",
            &solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.journal.archive.day.exclusive",
                &[],
            ),
        );
    }
    if let (Some(from_day), Some(to_day)) = (&from, &to)
        && from_day > to_day
    {
        return usage(
            "archive export",
            &solstone_core_cli_copy::render_for(locale, "journal.cli.journal.archive.range", &[]),
        );
    }
    let day_window = if day.is_some() || from.is_some() || to.is_some() {
        Some(DayWindow {
            from: day.clone().or(from),
            to: day.or(to),
        })
    } else {
        None
    };

    let journal = match journal_root("archive export") {
        Ok(path) => path,
        Err(outcome) => return outcome,
    };
    archive_export_for_journal(
        locale,
        &journal,
        output,
        without_processed_media,
        quiet,
        day_window,
    )
}

fn format_export_bytes(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    if bytes < 1000 {
        return format!("{bytes} B");
    }
    let mut value = bytes as f64;
    let mut unit = 0usize;
    while value >= 1000.0 && unit + 1 < UNITS.len() {
        value /= 1000.0;
        unit += 1;
    }
    if value >= 100.0 {
        format!("{value:.0} {}", UNITS[unit])
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}

fn archive_export_for_journal(
    locale: &str,
    journal: &Path,
    output: Option<PathBuf>,
    without_processed_media: bool,
    quiet: bool,
    day_window: Option<DayWindow>,
) -> Outcome {
    export_with_space(
        locale,
        journal,
        output,
        without_processed_media,
        quiet,
        day_window,
        |source, destination| {
            use solstone_core_journal_io::disk_space::{
                read_journal_disk_space, same_filesystem_volume,
            };
            let disk = read_journal_disk_space(destination).ok()?;
            let same = same_filesystem_volume(source, destination).unwrap_or(false);
            Some((disk.free_bytes, same.then_some(disk.total_bytes)))
        },
        |warning| {
            use std::io::Write as _;
            let _ = writeln!(std::io::stderr().lock(), "{warning}");
        },
    )
}

#[allow(clippy::too_many_arguments)]
fn export_with_space(
    locale: &str,
    journal: &Path,
    output: Option<PathBuf>,
    without_processed_media: bool,
    quiet: bool,
    day_window: Option<DayWindow>,
    space: impl FnOnce(&Path, &Path) -> Option<(u64, Option<u64>)>,
    warn: impl FnOnce(&str),
) -> Outcome {
    // Like the export page, this runs beside a journal that keeps working:
    // recording and thinking during the export no longer stop it.
    let source = match ArchiveSource::open_live(journal) {
        Ok(source) => source,
        Err(error) => {
            let named = matches!(error, ArchiveError::InvalidJournal { .. });
            let stopped = archive_error(&error, archive_copy::source(locale, &error));
            return if named {
                stopped
            } else {
                with_way_out(locale, stopped)
            };
        }
    };
    let exported_at =
        solstone_core_time::utc_z(jiff::Timestamp::now(), solstone_core_time::Precision::Secs);
    let output = match output {
        Some(path) => path,
        None => match default_export_path(locale, source.canonical_source(), &exported_at) {
            Ok(path) => path,
            Err(error) => return failure("archive export", &error, EXIT_IO),
        },
    };
    let cwd = match std::env::current_dir() {
        Ok(cwd) => cwd,
        Err(error) => return failure("archive export", &error.to_string(), EXIT_IO),
    };
    if let Err(error) = reject_export_tree_output(locale, source.canonical_source(), &output, &cwd)
    {
        return failure("archive export", &error, EXIT_DATA);
    }
    let target =
        match acquire_explicit_output_target(&ExplicitArchiveOutputRequest::new(output, cwd)) {
            Ok(target) => target,
            Err(error) => {
                return failure(
                    "archive export",
                    &archive_copy::target(locale, &error),
                    target_exit(&error),
                );
            }
        };
    let final_path = target.final_path().to_owned();

    let (omitted_members, omitted_files, omitted_bytes, offload) = if without_processed_media {
        match evaluate_lighter_export(journal, source.inventory(), day_window.as_ref(), None) {
            Ok(plan) => (
                Some(plan.omitted_members),
                plan.breakdown.processed_media_omitted.files,
                plan.breakdown.processed_media_omitted.bytes,
                plan.breakdown.already_offloaded,
            ),
            Err(_) => {
                return failure("archive export", "export cancelled", EXIT_FAILED);
            }
        }
    } else {
        let local_members: std::collections::BTreeSet<&str> = source
            .inventory()
            .entries()
            .iter()
            .map(|entry| entry.member_name().as_str())
            .collect();
        (
            None,
            0,
            0,
            summarize_offload_catalog(journal, day_window.as_ref(), |member| {
                local_members.contains(member)
            }),
        )
    };

    // The live inventory already excludes files the archive never includes.
    // Quiet suppresses progress, but a warning can still save a failed copy.
    if let Some(parent) = final_path.parent()
        && let Some((free, journal_volume)) = space(source.canonical_source(), parent)
    {
        let floor = journal_volume.map_or(
            0,
            solstone_core_journal_io::disk_space::staging_disk_floor_bytes,
        );
        let estimate = source
            .inventory()
            .entries()
            .iter()
            .filter(|entry| {
                day_window
                    .as_ref()
                    .is_none_or(|window| window.contains_member(entry.member_name().as_str()))
            })
            .fold(0_u64, |sum, entry| sum.saturating_add(entry.size()))
            .saturating_sub(omitted_bytes);
        if estimate.saturating_add(floor) > free {
            let id = if estimate > free {
                "journal.cli.journal.archive.space.short"
            } else {
                "journal.cli.journal.archive.space.floor"
            };
            warn(&solstone_core_cli_copy::render_for(locale, id, &[]));
        }
    }

    let request = EncodeArchiveRequest {
        source: &source,
        solstone_version: env!("CARGO_PKG_VERSION"),
        exported_at: &exported_at,
        day_window,
    };
    let options = EncodeOptions {
        omitted_members: omitted_members.as_ref(),
        cancel: None,
        on_progress: None,
        check_abort: None,
    };
    if let Err(error) = publish_archive_with_options(&target, &request, options) {
        let stopped = archive_error(&error, archive_copy::publication(locale, &error));
        return if archive_copy::says_what_to_fix(&error) {
            stopped
        } else {
            with_way_out(locale, stopped)
        };
    }

    let mut stderr = String::new();
    if !quiet {
        if offload.degraded {
            stderr.push_str(&solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.journal.archive.offload.degraded",
                &[],
            ));
            stderr.push('\n');
            stderr.push_str(&support_line(locale));
        } else if offload.days > 0 {
            let size = format_export_bytes(offload.bytes);
            let days = i64::try_from(offload.days).unwrap_or(i64::MAX);
            stderr.push_str(
                &solstone_core_cli_copy::MessageDetail::cardinal(
                    "journal.cli.journal.archive.offload.note",
                    [("days", days)],
                    format!(
                        "note: {} {} ({size}) of older recordings aren't in this ZIP.",
                        offload.days,
                        if offload.days == 1 { "day" } else { "days" }
                    ),
                    [("size", &size)],
                )
                .render(locale),
            );
            stderr.push('\n');
        }
        if without_processed_media && omitted_files > 0 {
            let size = format_export_bytes(omitted_bytes);
            let files = i64::try_from(omitted_files).unwrap_or(i64::MAX);
            stderr.push_str(
                &solstone_core_cli_copy::MessageDetail::cardinal(
                    "journal.cli.journal.archive.omitted.media",
                    [("files", files)],
                    format!(
                        "left out {size} of processed audio and video ({omitted_files} {})",
                        if omitted_files == 1 { "file" } else { "files" }
                    ),
                    [("size", &size)],
                )
                .render(locale),
            );
            stderr.push('\n');
        }
        if !source.inventory().skipped_root_names().is_empty() {
            let skipped = source
                .inventory()
                .skipped_root_names()
                .iter()
                .map(|name| name.as_str())
                .collect::<Vec<_>>()
                .join(", ");
            stderr.push_str(&solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.journal.archive.skipped",
                [("skipped", &(skipped))],
            ));
            stderr.push('\n');
        }
        let skipped_symlinks = source.inventory().skipped_symlinks();
        if !skipped_symlinks.is_empty() {
            const MAX_SHOWN: usize = 5;
            let total = skipped_symlinks.len();
            let count = i64::try_from(total).unwrap_or(i64::MAX);
            let paths = skipped_symlinks
                .iter()
                .take(MAX_SHOWN)
                .map(|member| member.as_str())
                .collect::<Vec<_>>()
                .join(", ");
            if total > MAX_SHOWN {
                let more = i64::try_from(total - MAX_SHOWN).unwrap_or(i64::MAX);
                stderr.push_str(
                    &solstone_core_cli_copy::MessageDetail::cardinal(
                        "journal.cli.journal.archive.skipped.symlinks.more",
                        [("count", count), ("more", more)],
                        format!(
                            "note: skipped {total} symbolic links ({paths}, and {} more); exports do not follow symbolic links.",
                            total - MAX_SHOWN
                        ),
                        [("paths", &paths)],
                    )
                    .render(locale),
                );
            } else {
                stderr.push_str(
                    &solstone_core_cli_copy::MessageDetail::cardinal(
                        "journal.cli.journal.archive.skipped.symlinks",
                        [("count", count)],
                        format!(
                            "note: skipped {total} {} ({paths}); exports do not follow symbolic links.",
                            if total == 1 {
                                "symbolic link"
                            } else {
                                "symbolic links"
                            }
                        ),
                        [("paths", &paths)],
                    )
                    .render(locale),
                );
            }
            stderr.push('\n');
        }
    }
    Outcome::LocalSuccess {
        stdout: if quiet {
            String::new()
        } else {
            format!("{}\n", final_path.display())
        },
        stderr,
    }
}

#[cfg(target_os = "ios")]
fn archive_merge(_args: &[OsString]) -> Outcome {
    let locale = crate::terminal_language();
    failure(
        "archive merge",
        &solstone_core_cli_copy::render_for(locale, "journal.cli.journal.archive.ios", &[]),
        EXIT_UNAVAILABLE,
    )
}

#[cfg(not(target_os = "ios"))]
struct LocalScanReindex {
    journal: PathBuf,
}

#[cfg(not(target_os = "ios"))]
impl FullReindexRequester for LocalScanReindex {
    fn request_full_reindex(&self) -> Result<bool, String> {
        solstone_core_indexer_store::todo::enqueue_token(
            &self.journal,
            solstone_core_indexer_store::todo::Token::ScanFull,
        )
        .map(|_| true)
        .map_err(|error| error.to_string())
    }
}

#[cfg(not(target_os = "ios"))]
fn archive_merge(args: &[OsString]) -> Outcome {
    let requested = if args.iter().skip(1).any(|arg| arg == OsStr::new("--json")) {
        None
    } else {
        solstone_core_cli_copy::terminal_locale()
    };
    let locale = requested.unwrap_or(solstone_core_cli_copy::ENGLISH);
    let Some(source_arg) = args.first() else {
        return usage(
            "archive merge",
            &solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.journal.archive.source.required",
                &[],
            ),
        );
    };
    if source_arg == OsStr::new("--help") || source_arg == OsStr::new("-h") {
        return if args.len() == 1 {
            success(format!(
                "{}\n",
                solstone_core_cli_copy::render_for(
                    locale,
                    "journal.cli.journal.archive.merge.help",
                    &[]
                )
            ))
        } else {
            usage_for(
                "archive merge",
                &solstone_core_cli_copy::render_for(
                    locale,
                    "journal.cli.journal.archive.argument",
                    &[],
                ),
                requested,
            )
        };
    }
    let source = PathBuf::from(source_arg);
    let mut dry_run = false;
    let mut json_output = false;
    for arg in &args[1..] {
        match arg.to_str() {
            Some("--dry-run") if !dry_run => dry_run = true,
            Some("--json") if !json_output => json_output = true,
            _ => {
                return usage_for(
                    "archive merge",
                    &solstone_core_cli_copy::render_for(
                        locale,
                        "journal.cli.journal.archive.argument",
                        &[],
                    ),
                    requested,
                );
            }
        }
    }
    let journal = match journal_root_for("archive merge", requested) {
        Ok(path) => path,
        Err(outcome) => return outcome,
    };
    let source = match regular_archive_file(locale, &source) {
        Ok(path) => path,
        Err(error) => return failure_for("archive merge", &error, EXIT_DATA, requested),
    };
    if dry_run {
        return archive_merge_preview(locale, &source, &journal, json_output);
    }
    let options = ArchiveMergeOptions {
        working_root: solstone_core_import_sources::archive::archive_merge_working_root(&journal),
        ..ArchiveMergeOptions::default()
    };
    let reindexer = LocalScanReindex {
        journal: journal.clone(),
    };
    archive_merge_json(
        locale,
        merge_journal_archive(&source, &journal, &options, Some(&reindexer)),
        &source,
        false,
        json_output,
    )
}

#[cfg(not(target_os = "ios"))]
fn regular_archive_file(locale: &str, source: &Path) -> Result<PathBuf, String> {
    let metadata = fs::symlink_metadata(source).map_err(|error| {
        if error.kind() == io::ErrorKind::NotFound {
            solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.journal.archive.source.missing",
                [("path", &(source.display()))],
            )
        } else {
            error.to_string()
        }
    })?;
    if !metadata.file_type().is_file() {
        return Err(solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.journal.archive.source.regular",
            &[],
        ));
    }
    fs::canonicalize(source).map_err(|error| error.to_string())
}

fn facet_doctor(args: &[OsString]) -> Outcome {
    solstone_core_cli_copy::begin_terminal_output();
    if args
        .first()
        .is_some_and(|arg| arg == OsStr::new("--retire"))
    {
        return facet_doctor_retire(&args[1..]);
    }
    let mut fix = false;
    let mut adopt = false;
    let mut merge = false;
    for arg in args {
        match arg.to_str() {
            Some("--fix") => fix = true,
            Some("--adopt") => adopt = true,
            Some("--merge") => merge = true,
            Some("--help" | "-h") if args.len() == 1 => {
                return success(format!(
                    "{}\n",
                    cli_copy::render_for(
                        crate::terminal_language(),
                        "journal.cli.journal.facet.doctor.help",
                        &[]
                    )
                ));
            }
            _ => {
                return usage(
                    "facet doctor",
                    &cli_copy::render_for(
                        crate::terminal_language(),
                        "journal.cli.journal.facet.argument.unexpected",
                        &[],
                    ),
                );
            }
        }
    }
    if merge && !adopt {
        return usage(
            "facet doctor",
            &cli_copy::render_for(
                crate::terminal_language(),
                "journal.cli.journal.facet.doctor.argument.merge",
                &[],
            ),
        );
    }
    let journal = match journal_root("facet doctor") {
        Ok(path) => path,
        Err(outcome) => return outcome,
    };
    #[cfg(target_os = "ios")]
    {
        if fix {
            return failure(
                "facet doctor",
                &cli_copy::render_for(
                    crate::terminal_language(),
                    "journal.cli.journal.facet.doctor.fix.ios",
                    &[],
                ),
                EXIT_UNAVAILABLE,
            );
        }
        return match facet_doctor_orphans(&journal, adopt, merge, &Default::default()) {
            Outcome::LocalFailure {
                stdout,
                stderr,
                exit,
            } => facet_doctor_failure(stdout, stderr.trim_end(), exit),
            outcome => outcome,
        };
    }
    #[cfg(not(target_os = "ios"))]
    {
        facet_doctor_all(&journal, fix, adopt, merge)
    }
}

/// Every facet doctor check, in order: the retired-name record, orphan
/// folders, names the action logs show were retired, stored references to
/// names that match nothing, dot-named folders, and, with --fix or --adopt,
/// bringing search up to date. `--fix` repairs; only `--adopt` registers
/// orphan folders as facets. No check stops the ones after it.
#[cfg(not(target_os = "ios"))]
fn facet_doctor_all(journal: &Path, fix: bool, adopt: bool, merge: bool) -> Outcome {
    use crate::facet_names;
    use solstone_core_facets::RetiredFacets;

    fn record_retired_problem(
        key: &str,
        detail: &solstone_core_facets::RetiredRecordError,
        retired_readable: &mut bool,
        stdout: &mut String,
        failures: &mut Vec<String>,
    ) {
        *retired_readable = false;
        let line = cli_copy::display_for(
            crate::terminal_language(),
            key,
            [("detail", &facet_copy::retired(detail))],
        );
        stdout.push_str(&format!("{line}\n"));
        failures.push(line);
    }

    fn read_retired_strict(
        journal: &Path,
        retired_readable: &mut bool,
        stdout: &mut String,
        failures: &mut Vec<String>,
    ) -> Option<std::collections::BTreeMap<String, solstone_core_facets::RetiredFacet>> {
        match solstone_core_facets::read_retired_facets(journal) {
            RetiredFacets::Absent => Some(std::collections::BTreeMap::new()),
            RetiredFacets::Loaded(entries) => Some(entries),
            RetiredFacets::Malformed(detail) => {
                record_retired_problem(
                    "journal.cli.journal.facet.doctor.retired.malformed",
                    &detail,
                    retired_readable,
                    stdout,
                    failures,
                );
                None
            }
            RetiredFacets::Unreadable(detail) => {
                record_retired_problem(
                    "journal.cli.journal.facet.doctor.retired.unreadable",
                    &detail,
                    retired_readable,
                    stdout,
                    failures,
                );
                None
            }
        }
    }

    let mut stdout = String::new();
    let mut failures = Vec::new();
    let mut retired_readable = true;
    if fix {
        match facet_names::repair_malformed_retired_file(journal) {
            Ok(facet_names::RetiredRepair::Repaired(message)) => {
                stdout.push_str(&format!("{message}\n"));
            }
            Ok(facet_names::RetiredRepair::NotMalformed) => {}
            Ok(facet_names::RetiredRepair::Unreadable(detail)) => {
                record_retired_problem(
                    "journal.cli.journal.facet.doctor.retired.unreadable",
                    &detail,
                    &mut retired_readable,
                    &mut stdout,
                    &mut failures,
                );
            }
            Err(error) => {
                retired_readable = false;
                failures.push(cli_copy::display_for(
                    crate::terminal_language(),
                    "journal.cli.journal.facet.doctor.repair.failed",
                    [("error", &(error))],
                ));
            }
        }
    }

    // Names the action logs show were retired, not yet recorded: no folder of
    // that name is registered until --fix records them.
    let mut held = std::collections::BTreeSet::new();
    if retired_readable
        && let Some(retired) =
            read_retired_strict(journal, &mut retired_readable, &mut stdout, &mut failures)
    {
        match facet_names::scan_history(journal, &retired) {
            Ok(scan) => {
                if !fix {
                    held.extend(scan.proposals.iter().map(|proposal| proposal.name.clone()));
                }
                if !scan.proposals.is_empty() {
                    stdout.push_str(&if fix {
                        format!(
                            "\n{}\n",
                            cli_copy::render_for(
                                crate::terminal_language(),
                                "journal.cli.journal.facet.doctor.history.recorded",
                                &[]
                            )
                        )
                    } else {
                        format!(
                            "\n{}\n",
                            cli_copy::render_for(
                                crate::terminal_language(),
                                "journal.cli.journal.facet.doctor.history.unrecorded",
                                &[]
                            )
                        )
                    });
                    for proposal in &scan.proposals {
                        if fix
                            && let Err(error) = solstone_core_facets::record_retired_facet(
                                journal,
                                &proposal.name,
                                proposal.entry.clone(),
                            )
                        {
                            failures.push(format!(
                                "{}: {}",
                                proposal.name,
                                facet_copy::write(&error)
                            ));
                            continue;
                        }
                        stdout.push_str(&format!("- {}\n", proposal.evidence));
                    }
                }
                if !scan.reused.is_empty() {
                    stdout.push_str(&format!(
                        "\n{}\n",
                        cli_copy::display_for(
                            crate::terminal_language(),
                            "journal.cli.journal.facet.doctor.history.reused",
                            [("names", &(scan.reused.join(", ")))]
                        )
                    ));
                }
                if !scan.unrecoverable.is_empty() {
                    stdout.push_str(&format!(
                        "\n{}\n",
                        cli_copy::display_for(
                            crate::terminal_language(),
                            "journal.cli.journal.facet.doctor.history.unknown",
                            [("names", &(scan.unrecoverable.join(", ")))]
                        )
                    ));
                }
            }
            Err(error) => failures.push(cli_copy::display_for(
                crate::terminal_language(),
                "journal.cli.journal.facet.doctor.history.failed",
                [("error", &(error))],
            )),
        }
    }
    if retired_readable
        && let Some(retired) =
            read_retired_strict(journal, &mut retired_readable, &mut stdout, &mut failures)
    {
        match facet_names::scan_unresolved_references(journal, &retired) {
            Ok(found) if !found.is_empty() => {
                stdout.push_str(&format!(
                    "\n{}\n",
                    cli_copy::render_for(
                        crate::terminal_language(),
                        "journal.cli.journal.facet.doctor.references.missing",
                        &[]
                    )
                ));
                for (name, (count, first, last)) in &found {
                    stdout.push_str(&format!(
                        "{}\n",
                        cli_copy::display_for(
                            crate::terminal_language(),
                            "journal.cli.journal.facet.doctor.reference",
                            [
                                ("name", &(name)),
                                ("count", &(count)),
                                ("first", &(first)),
                                ("last", &(last))
                            ]
                        )
                    ));
                }
                stdout.push_str(&format!(
                    "{}\n",
                    cli_copy::render_for(
                        crate::terminal_language(),
                        "journal.cli.journal.facet.doctor.references.command",
                        &[]
                    )
                ));
            }
            Ok(_) => {}
            Err(error) => failures.push(cli_copy::display_for(
                crate::terminal_language(),
                "journal.cli.journal.facet.doctor.references.failed",
                [("error", &(error))],
            )),
        }
    }

    if retired_readable {
        let orphans = facet_doctor_orphans(journal, adopt, merge, &held);
        match orphans {
            Outcome::LocalSuccess { stdout: text, .. } => stdout.push_str(&text),
            Outcome::LocalFailure {
                stdout: text,
                stderr,
                ..
            } => {
                stdout.push_str(&text);
                failures.push(stderr.trim_end().to_owned());
            }
            other => return other,
        }
    }

    entity_link_section(journal, fix, &mut stdout, &mut failures);

    // Held while the leftovers are sorted and moved, so no merge is part-way
    // through one of them.
    let trust = hold_facet_trust_lock(journal);
    if let Err(error) = &trust {
        failures.push(cli_copy::display_for(
            crate::terminal_language(),
            "journal.cli.journal.facet.doctor.lock.failed",
            [("error", &facet_copy::trust(error))],
        ));
    }
    let (leftovers, hidden) = facet_names::scan_dot_directories(journal);
    match facet_names::sort_merge_leftovers(journal, leftovers) {
        Ok((copies, kept)) => {
            if !copies.is_empty() {
                stdout.push_str(&format!(
                    "\n{}\n",
                    cli_copy::display_for(
                        crate::terminal_language(),
                        "journal.cli.journal.facet.doctor.leftovers.safe",
                        [("folders", &(copies.join(", ")))]
                    )
                ));
            }
            if !kept.is_empty() && fix && trust.is_ok() {
                let index = solstone_core_indexer_store::RetentionIndex::with_locale(
                    journal,
                    crate::terminal_language(),
                );
                let drops = solstone_core_facets::facet_trash::FacetDrops::with_locale(
                    &index,
                    crate::terminal_language(),
                );
                let mut moved = Vec::new();
                for folder in &kept {
                    match drops.trash(
                        journal,
                        folder,
                        solstone_core_removals::Action::FacetMerge,
                        solstone_core_removals::Surface::Cli,
                    ) {
                        Ok(_) | Err(solstone_core_trash::TrashError::Unfinished(_)) => {
                            moved.push(folder.clone());
                        }
                        Err(error) => {
                            failures.push(format!("{folder}: {}", facet_copy::trash(&error)))
                        }
                    }
                }
                if !moved.is_empty() {
                    stdout.push_str(&format!(
                        "\n{}\n",
                        cli_copy::display_for(
                            crate::terminal_language(),
                            "journal.cli.journal.facet.doctor.leftovers.moved",
                            [("folders", &(moved.join(", ")))]
                        )
                    ));
                }
            } else if !kept.is_empty() {
                stdout.push_str(&format!(
                    "\n{}\n",
                    cli_copy::display_for(
                        crate::terminal_language(),
                        "journal.cli.journal.facet.doctor.leftovers.kept",
                        [("folders", &(kept.join(", ")))]
                    )
                ));
            }
        }
        Err(error) => failures.push(cli_copy::display_for(
            crate::terminal_language(),
            "journal.cli.journal.facet.doctor.leftovers.failed",
            [("error", &(error))],
        )),
    }
    drop(trust);
    if !hidden.is_empty() {
        stdout.push_str(&format!(
            "\n{}\n",
            cli_copy::display_for(
                crate::terminal_language(),
                "journal.cli.journal.facet.doctor.folders.hidden",
                [("folders", &(hidden.join(", ")))]
            )
        ));
    }

    // Without an index there is nothing stored to bring up to date, and the
    // doctor never creates one. Adopting or merging orphans leaves this to
    // the doctor too.
    if (fix || adopt) && solstone_core_indexer_store::db::db_path(journal).exists() {
        if retired_readable {
            match facet_names::enqueue_facet_classifications(journal) {
                Ok(()) => stdout.push_str(&format!(
                    "\n{}\n",
                    cli_copy::render_for(
                        crate::terminal_language(),
                        "journal.cli.journal.facet.doctor.search.queued",
                        &[]
                    )
                )),
                Err(error) => failures.push(cli_copy::display_for(
                    crate::terminal_language(),
                    "journal.cli.journal.facet.doctor.search.failed",
                    [("error", &(error))],
                )),
            }
        } else {
            stdout.push_str(&format!(
                "\n{}\n",
                cli_copy::render_for(
                    crate::terminal_language(),
                    "journal.cli.journal.facet.doctor.search.skipped",
                    &[]
                )
            ));
        }
    }

    if stdout.is_empty() && failures.is_empty() {
        stdout.push_str(&format!(
            "{}\n",
            cli_copy::render_for(
                crate::terminal_language(),
                "journal.cli.journal.facet.doctor.empty",
                &[]
            )
        ));
    }
    if failures.is_empty() {
        success(stdout)
    } else {
        facet_doctor_failure(stdout, &failures.join("; "), EXIT_IO)
    }
}

#[cfg(not(target_os = "ios"))]
fn facet_doctor_retire(args: &[OsString]) -> Outcome {
    let (name, into) = match args {
        [name, flag] if flag == OsStr::new("--deleted") => (name, None),
        [name, flag, target] if flag == OsStr::new("--into") => (name, Some(target)),
        _ => {
            return usage(
                "facet doctor",
                &cli_copy::render_for(
                    crate::terminal_language(),
                    "journal.cli.journal.facet.retire.argument",
                    &[],
                ),
            );
        }
    };
    let (Some(name), into) = (name.to_str(), into.map(|target| target.to_str())) else {
        return usage(
            "facet doctor",
            &cli_copy::render_for(
                crate::terminal_language(),
                "journal.cli.journal.facet.retire.encoding",
                &[],
            ),
        );
    };
    if into.is_some_and(|target| target.is_none()) {
        return usage(
            "facet doctor",
            &cli_copy::render_for(
                crate::terminal_language(),
                "journal.cli.journal.facet.retire.encoding",
                &[],
            ),
        );
    }
    let journal = match journal_root("facet doctor") {
        Ok(path) => path,
        Err(outcome) => return outcome,
    };
    match crate::facet_names::retire_name(&journal, name, into.flatten()) {
        Ok(stdout) => success(stdout),
        Err(error) => failure("facet doctor", &error, EXIT_DATA),
    }
}

#[cfg(target_os = "ios")]
fn facet_doctor_retire(_args: &[OsString]) -> Outcome {
    failure(
        "facet doctor",
        &cli_copy::render_for(
            crate::terminal_language(),
            "journal.cli.journal.facet.argument.ios",
            &[],
        ),
        EXIT_UNAVAILABLE,
    )
}

fn facet_doctor_failure(stdout: String, message: &str, exit: u8) -> Outcome {
    Outcome::LocalFailure {
        stdout,
        stderr: format!(
            "{}\n",
            cli_copy::display_for(
                crate::terminal_language(),
                "journal.cli.journal.local.failure",
                [("token", &"facet doctor"), ("message", &message)]
            )
        ),
        exit,
    }
}

fn orphan_failure(message: &str, exit: u8) -> Outcome {
    Outcome::LocalFailure {
        stdout: String::new(),
        stderr: format!("{message}\n"),
        exit,
    }
}

/// Find facet folders with content but no declaration and, with `adopt`,
/// register them. A folder whose name matches a declared facet is a twin of
/// it and is never registered beside it; with `merge` it joins that facet.
fn facet_doctor_orphans(
    journal: &Path,
    adopt: bool,
    merge: bool,
    held: &std::collections::BTreeSet<String>,
) -> Outcome {
    let journal = journal.to_path_buf();
    let (orphans, retired_orphans) = match adoptable_orphan_facets(&journal) {
        Ok(found) => found,
        Err(error) => return orphan_failure(&error, EXIT_DATA),
    };
    let mut retired_note = if retired_orphans.is_empty() {
        String::new()
    } else {
        format!(
            "{}\n",
            cli_copy::display_for(
                crate::terminal_language(),
                "journal.cli.journal.facet.doctor.orphans.retired",
                [("folders", &(retired_orphans.join(", ")))]
            )
        )
    };
    let (held_orphans, orphans): (Vec<_>, Vec<_>) =
        orphans.into_iter().partition(|slug| held.contains(slug));
    if !held_orphans.is_empty() {
        retired_note.push_str(&format!(
            "{}\n",
            cli_copy::display_for(
                crate::terminal_language(),
                "journal.cli.journal.facet.doctor.orphans.held",
                [("folders", &(held_orphans.join(", ")))]
            )
        ));
    }
    if orphans.is_empty() {
        return success(
            format!(
                "{}\n",
                cli_copy::render_for(
                    crate::terminal_language(),
                    "journal.cli.journal.facet.doctor.orphans.none",
                    &[]
                )
            ) + &retired_note,
        );
    }
    if !adopt {
        let groups = match orphan_groups(&journal, &orphans) {
            Ok(groups) => groups,
            Err(error) => return orphan_failure(&error, EXIT_DATA),
        };
        let lone = groups
            .iter()
            .filter(|group| group.adopts_alone())
            .map(|group| group.members[0].as_str())
            .collect::<Vec<_>>();
        let mut stdout = String::new();
        if !lone.is_empty() {
            stdout.push_str(&format!(
                "{}\n",
                cli_copy::render_for(
                    crate::terminal_language(),
                    "journal.cli.journal.facet.doctor.orphans.heading",
                    &[]
                )
            ));
            for slug in &lone {
                stdout.push_str(&format!("- {slug}\n"));
            }
            stdout.push_str(&format!(
                "{}\n",
                cli_copy::render_for(
                    crate::terminal_language(),
                    "journal.cli.journal.facet.doctor.orphans.count",
                    &[("count", cli_copy::Value::Cardinal((lone.len()) as i64))]
                )
            ));
        }
        append_orphan_groups_left(&mut stdout, &groups, true);
        stdout.push_str(&retired_note);
        return success(stdout);
    }
    let _lock = match hold_facet_trust_lock(&journal) {
        Ok(lock) => lock,
        Err(error) => return orphan_failure(&facet_copy::trust(&error), EXIT_IO),
    };
    let groups = match adoptable_orphan_facets(&journal).and_then(|(orphans, _)| {
        let orphans = orphans
            .into_iter()
            .filter(|slug| !held.contains(slug))
            .collect::<Vec<_>>();
        orphan_groups(&journal, &orphans)
    }) {
        Ok(groups) => groups,
        Err(error) => return orphan_failure(&error, EXIT_DATA),
    };
    if groups.is_empty() {
        return success(
            format!(
                "{}\n",
                cli_copy::render_for(
                    crate::terminal_language(),
                    "journal.cli.journal.facet.doctor.orphans.none",
                    &[]
                )
            ) + &retired_note,
        );
    }
    if merge {
        #[cfg(not(target_os = "ios"))]
        {
            let (outcome, repaired) = facet_doctor_adopt_merge(&journal, &groups);
            drop(_lock);
            if repaired > 0 {
                let queued = solstone_core_indexer_store::todo::enqueue_token(
                    &journal,
                    solstone_core_indexer_store::todo::Token::ScanFull,
                )
                .map_err(|error| error.to_string())
                .and_then(|()| crate::facet_names::enqueue_facet_classifications(&journal));
                if let Err(error) = queued {
                    return facet_doctor_index_failure(outcome, &error);
                }
            }
            return outcome;
        }
        #[cfg(target_os = "ios")]
        {
            return orphan_failure(
                &cli_copy::render_for(
                    crate::terminal_language(),
                    "journal.cli.journal.facet.doctor.merge.ios",
                    &[],
                ),
                EXIT_UNAVAILABLE,
            );
        }
    }
    let transaction = transaction_id();
    let mut stdout = format!(
        "{}\n",
        cli_copy::render_for(
            crate::terminal_language(),
            "journal.cli.journal.facet.doctor.repaired.heading",
            &[]
        )
    );
    let mut record_failures = Vec::new();
    let mut repaired = 0;
    for group in groups.iter().filter(|group| group.adopts_alone()) {
        let slug = &group.members[0];
        match adopt_orphan_facet(&journal, slug, &transaction) {
            Ok(None) => {}
            Ok(Some(error)) => record_failures.push(error),
            Err(error) => return orphan_failure(&error, EXIT_IO),
        }
        stdout.push_str(&format!("- {slug}\n"));
        repaired += 1;
    }
    if repaired == 0 {
        stdout = format!(
            "{}\n",
            cli_copy::render_for(
                crate::terminal_language(),
                "journal.cli.journal.facet.doctor.registered.none",
                &[]
            )
        );
    } else {
        stdout.push_str(&format!(
            "{}\n",
            cli_copy::render_for(
                crate::terminal_language(),
                "journal.cli.journal.facet.doctor.repaired.count",
                &[("repaired", cli_copy::Value::Cardinal((repaired) as i64))]
            )
        ));
    }
    if repaired > 0
        && let Err(error) = solstone_core_indexer_todo::enqueue_token(
            &journal,
            solstone_core_indexer_todo::Token::Reclassify,
        )
        // Search never read a folder that wasn't a facet.
        .and_then(|()| {
            solstone_core_indexer_todo::enqueue_token(
                &journal,
                solstone_core_indexer_todo::Token::ScanFull,
            )
        })
    {
        return facet_doctor_index_failure(success(stdout), &error.to_string());
    }
    append_orphan_groups_left(&mut stdout, &groups, false);
    if record_failures.is_empty() {
        return success(stdout);
    }
    Outcome::LocalFailure {
        stdout,
        stderr: record_failures.join("; ") + "\n",
        exit: EXIT_IO,
    }
}

/// Orphan folders that share a normalised name, the declared facets whose
/// names normalise the same way, and those of them whose declaration needs
/// repair first.
struct OrphanGroup {
    members: Vec<String>,
    declared: Vec<String>,
    damaged: Vec<String>,
}

impl OrphanGroup {
    /// A lone folder that matches no facet: `--adopt` registers it.
    fn adopts_alone(&self) -> bool {
        self.members.len() == 1 && self.declared.is_empty() && self.damaged.is_empty()
    }
}

fn orphan_groups(journal: &Path, orphans: &[String]) -> Result<Vec<OrphanGroup>, String> {
    let inventory = solstone_core_facets::observe_declared_facet_inventory(journal)
        .map_err(|e| facet_copy::store(&e))?;
    let named_like = |names: Vec<&String>, key: &str| {
        names
            .into_iter()
            .filter(|name| normalized_orphan_slug(name) == key)
            .cloned()
            .collect::<Vec<_>>()
    };
    Ok(group_orphan_facets(orphans)
        .into_iter()
        .map(|(key, members)| OrphanGroup {
            members,
            declared: named_like(
                inventory.enabled.iter().chain(&inventory.muted).collect(),
                &key,
            ),
            damaged: named_like(
                inventory
                    .malformed
                    .iter()
                    .chain(&inventory.unreadable)
                    .collect(),
                &key,
            ),
        })
        .collect())
}

/// List the orphan groups `--adopt` alone leaves as they are, and what would
/// move them. In a report (`before`), lone folders are already listed.
fn append_orphan_groups_left(stdout: &mut String, groups: &[OrphanGroup], before: bool) {
    let variants = groups
        .iter()
        .filter(|group| {
            group.members.len() > 1 && group.declared.is_empty() && group.damaged.is_empty()
        })
        .map(|group| format!("- {} -> {}\n", group.members.join(", "), group.members[0]))
        .collect::<String>();
    if !variants.is_empty() {
        if !stdout.is_empty() {
            stdout.push('\n');
        }
        stdout.push_str(&format!(
            "{}\n",
            cli_copy::render_for(
                crate::terminal_language(),
                "journal.cli.journal.facet.doctor.variants.heading",
                &[]
            )
        ));
        stdout.push_str(&variants);
        stdout.push_str(&if before {
            format!(
                "{}\n",
                cli_copy::render_for(
                    crate::terminal_language(),
                    "journal.cli.journal.facet.doctor.variants.register",
                    &[]
                )
            )
        } else {
            format!(
                "{}\n",
                cli_copy::render_for(
                    crate::terminal_language(),
                    "journal.cli.journal.facet.doctor.variants.merge",
                    &[]
                )
            )
        });
    }
    let twins = groups
        .iter()
        .filter(|group| group.declared.len() == 1 && group.damaged.is_empty())
        .collect::<Vec<_>>();
    if !twins.is_empty() {
        if !stdout.is_empty() {
            stdout.push('\n');
        }
        stdout.push_str(&format!(
            "{}\n",
            cli_copy::render_for(
                crate::terminal_language(),
                "journal.cli.journal.facet.doctor.twins.heading",
                &[]
            )
        ));
        for group in &twins {
            stdout.push_str(&format!(
                "- {} -> {}\n",
                group.members.join(", "),
                group.declared[0]
            ));
        }
        stdout.push_str(&format!(
            "{}\n",
            cli_copy::render_for(
                crate::terminal_language(),
                "journal.cli.journal.facet.doctor.twins.merge",
                &[]
            )
        ));
        let first = twins[0];
        stdout.push_str(&format!(
            "{}\n",
            cli_copy::display_for(
                crate::terminal_language(),
                "journal.cli.journal.facet.doctor.twins.preview",
                [
                    ("source", &(first.members[0])),
                    ("destination", &(first.declared[0]))
                ]
            )
        ));
    }
    append_facet_doctor_section(
        stdout,
        &cli_copy::render_for(
            crate::terminal_language(),
            "journal.cli.journal.facet.doctor.unclear.heading",
            &[],
        ),
        &unclear_orphan_groups(groups),
    );
}

/// Groups no command here can place: named like more than one facet, or like
/// a facet whose declaration needs repair first. Each line says what to do.
fn unclear_orphan_groups(groups: &[OrphanGroup]) -> Vec<String> {
    groups
        .iter()
        .filter_map(|group| {
            let members = group.members.join(", ");
            if !group.damaged.is_empty() {
                Some(cli_copy::display_for(
                    crate::terminal_language(),
                    "journal.cli.journal.facet.doctor.group.damaged",
                    [
                        ("facets", &(group.damaged.join(", "))),
                        ("members", &(members)),
                    ],
                ))
            } else if group.declared.len() > 1 {
                Some(cli_copy::display_for(
                    crate::terminal_language(),
                    "journal.cli.journal.facet.doctor.group.ambiguous",
                    [
                        ("facets", &(group.declared.join(", "))),
                        ("members", &(members)),
                    ],
                ))
            } else {
                None
            }
        })
        .collect()
}

/// Register an orphan folder as a facet. The facet stands once this returns
/// `Ok`; `Ok(Some(_))` says its heal record could not be written.
fn adopt_orphan_facet(
    journal: &Path,
    slug: &str,
    transaction: &str,
) -> Result<Option<String>, String> {
    let title = title_case_slug(slug);
    // An adopted facet gets a stable id like any other, so agents can be
    // granted it and merged names can resolve to it.
    solstone_core_facets::create_facet(journal, slug, &title, "", "#667eea", "📦", None)
        .map_err(|e| facet_copy::write(&e))?;
    let audit = journal.join("logs/facet-heals.jsonl");
    Ok(append_jsonl(
        &audit,
        &json!({
            "transaction_id": transaction,
            "facet": slug,
            "action": "facet_heal",
            "params": {"title": title}
        }),
    )
    .err()
    .map(|error| {
        cli_copy::display_for(
            crate::terminal_language(),
            "journal.cli.journal.facet.doctor.registration.failed",
            [("slug", &(slug)), ("error", &(error))],
        )
    }))
}

fn normalized_orphan_slug(slug: &str) -> String {
    slug.bytes()
        .filter(|byte| !matches!(byte, b'.' | b'_' | b'-'))
        .map(|byte| byte.to_ascii_lowercase() as char)
        .collect()
}

fn group_orphan_facets(orphans: &[String]) -> BTreeMap<String, Vec<String>> {
    let mut groups = BTreeMap::new();
    for slug in orphans {
        groups
            .entry(normalized_orphan_slug(slug))
            .or_insert_with(Vec::new)
            .push(slug.clone());
    }
    groups
}

#[cfg(not(target_os = "ios"))]
fn facet_doctor_adopt_merge(journal: &Path, groups: &[OrphanGroup]) -> (Outcome, usize) {
    let transaction = transaction_id();
    let left = unclear_orphan_groups(groups);
    let mut merged = Vec::new();
    let mut collisions = Vec::new();
    let mut adopted = Vec::new();
    let mut failed = Vec::new();
    let mut failed_orphans = 0;
    let mut committed_failures = Vec::new();

    for group in groups {
        let members = &group.members;
        // A twin folds into the facet it is named like; otherwise the sorted
        // slug identity, not filesystem metadata, determines the destination
        // and fold order.
        let (destination, sources) = match group.declared.as_slice() {
            _ if !group.damaged.is_empty() => continue,
            [declared] => (declared, &members[..]),
            [] => (&members[0], &members[1..]),
            _ => continue,
        };
        if group.declared.is_empty() {
            let adopted_with = match adopt_orphan_facet(journal, destination, &transaction) {
                Ok(record_failure) => record_failure,
                Err(error) => {
                    let unmerged = members[1..].join(", ");
                    let detail = if unmerged.is_empty() {
                        cli_copy::display_for(
                            crate::terminal_language(),
                            "journal.cli.journal.facet.doctor.adoption.failed",
                            [("destination", &(destination)), ("error", &(error))],
                        )
                    } else {
                        cli_copy::render_for(
                            crate::terminal_language(),
                            "journal.cli.journal.facet.doctor.adoption.unmerged",
                            &[
                                (
                                    "folders_remaining",
                                    cli_copy::Value::Cardinal(sources.len() as i64),
                                ),
                                ("destination", cli_copy::Value::String(destination)),
                                ("error", cli_copy::Value::String(&error)),
                                ("unmerged", cli_copy::Value::String(&unmerged)),
                            ],
                        )
                    };
                    failed.push(detail);
                    failed_orphans += members.len();
                    continue;
                }
            };
            if let Some(record_failure) = adopted_with {
                committed_failures.push(record_failure);
            }
            adopted.push(destination.clone());
        }
        let mut retained_origins = BTreeMap::<PathBuf, String>::new();
        for source in sources {
            // --merge is the caller's explicit consent for each derived merge audit record.
            match facet_merge_transaction_in_journal(
                journal,
                source,
                destination,
                true,
                FacetMergeMode::DoctorOrphan,
            ) {
                Err(outcome) => {
                    failed.push(cli_copy::display_for(
                        crate::terminal_language(),
                        "journal.cli.journal.facet.doctor.merge.failed",
                        [
                            ("error", &(outcome_diagnostic(&outcome))),
                            ("source", &(source)),
                            ("destination", &(destination)),
                        ],
                    ));
                    failed_orphans += 1;
                }
                Ok(commit) => {
                    for path in &commit.report.regular_file_collisions {
                        let retained = retained_origins
                            .get(path)
                            .cloned()
                            .unwrap_or_else(|| destination.clone());
                        collisions.push(cli_copy::display_for(
                            crate::terminal_language(),
                            "journal.cli.journal.facet.doctor.merge.collision",
                            [
                                ("path", &(path.display())),
                                ("source", &(source)),
                                ("destination", &(destination)),
                                ("retained", &(retained)),
                            ],
                        ));
                    }
                    for path in commit.report.copied_regular_files {
                        retained_origins.insert(path, source.clone());
                    }
                    merged.push(format!("{source} -> {destination}"));
                    if let Some(outcome) = commit.post_commit_failure {
                        committed_failures.push(format!(
                            "{source} -> {destination} ({})",
                            outcome_diagnostic(&outcome)
                        ));
                    }
                }
            }
        }
    }

    let mut stdout = String::new();
    append_facet_doctor_section(
        &mut stdout,
        &cli_copy::render_for(
            crate::terminal_language(),
            "journal.cli.journal.facet.doctor.merged.heading",
            &[],
        ),
        &merged,
    );
    append_facet_doctor_section(
        &mut stdout,
        &cli_copy::render_for(
            crate::terminal_language(),
            "journal.cli.journal.facet.doctor.collision.heading",
            &[],
        ),
        &collisions,
    );
    append_facet_doctor_section(
        &mut stdout,
        &cli_copy::render_for(
            crate::terminal_language(),
            "journal.cli.journal.facet.doctor.adopted.heading",
            &[],
        ),
        &adopted,
    );
    append_facet_doctor_section(
        &mut stdout,
        &cli_copy::render_for(
            crate::terminal_language(),
            "journal.cli.journal.facet.doctor.failed.heading",
            &[],
        ),
        &failed,
    );
    append_facet_doctor_section(
        &mut stdout,
        &cli_copy::render_for(
            crate::terminal_language(),
            "journal.cli.journal.facet.doctor.unclear.heading",
            &[],
        ),
        &left,
    );
    append_facet_doctor_section(
        &mut stdout,
        &cli_copy::render_for(
            crate::terminal_language(),
            "journal.cli.journal.facet.doctor.maintenance.heading",
            &[],
        ),
        &committed_failures,
    );
    if !stdout.is_empty() {
        stdout.push('\n');
    }
    let repaired = adopted.len() + merged.len();
    if failed_orphans == 0 && committed_failures.is_empty() {
        if repaired == 0 {
            stdout.push_str(&format!(
                "{}\n",
                cli_copy::render_for(
                    crate::terminal_language(),
                    "journal.cli.journal.facet.doctor.merged.none",
                    &[]
                )
            ));
        } else {
            stdout.push_str(&format!(
                "{}\n",
                cli_copy::render_for(
                    crate::terminal_language(),
                    "journal.cli.journal.facet.doctor.repaired.count",
                    &[("repaired", cli_copy::Value::Cardinal((repaired) as i64))]
                )
            ));
        }
        return (success(stdout), repaired);
    }
    if failed_orphans == 0 {
        stdout.push_str(&format!(
            "{}\n",
            cli_copy::render_for(
                crate::terminal_language(),
                "journal.cli.journal.facet.doctor.repairs.maintenance.count",
                &[
                    ("repaired", cli_copy::Value::Cardinal(repaired as i64)),
                    (
                        "merges",
                        cli_copy::Value::Cardinal(committed_failures.len() as i64)
                    )
                ]
            )
        ));
        return (
            Outcome::LocalFailure {
                stdout,
                stderr: format!(
                    "{}\n",
                    cli_copy::render_for(
                        crate::terminal_language(),
                        "journal.cli.journal.facet.doctor.merges.incomplete",
                        &[]
                    )
                ),
                exit: EXIT_IO,
            },
            repaired,
        );
    }
    stdout.push_str(&format!(
        "{}\n",
        cli_copy::render_for(
            crate::terminal_language(),
            "journal.cli.journal.facet.doctor.repairs.failed.count",
            &[
                ("repaired", cli_copy::Value::Cardinal(repaired as i64)),
                (
                    "failed_orphans",
                    cli_copy::Value::Cardinal(failed_orphans as i64)
                )
            ]
        )
    ));
    (
        Outcome::LocalFailure {
            stdout,
            stderr: format!(
                "{}\n",
                cli_copy::render_for(
                    crate::terminal_language(),
                    "journal.cli.journal.facet.doctor.repairs.failed",
                    &[]
                )
            ),
            exit: EXIT_IO,
        },
        repaired,
    )
}

fn facet_doctor_index_failure(outcome: Outcome, error: &str) -> Outcome {
    let (stdout, mut stderr, exit) = match outcome {
        Outcome::LocalSuccess { stdout, stderr } => (stdout, stderr, EXIT_FAILED),
        Outcome::LocalFailure {
            stdout,
            stderr,
            exit,
        } => (stdout, stderr, exit),
        _ => unreachable!("facet doctor merge returns a local result"),
    };
    let detail = cli_copy::display_for(
        crate::terminal_language(),
        "journal.cli.journal.facet.doctor.queue.failed",
        [("error", &error)],
    );
    if stderr.is_empty() {
        stderr.push_str(&detail);
    } else {
        stderr.push_str(&cli_copy::display_for(
            crate::terminal_language(),
            "journal.cli.journal.local.failure",
            [("token", &"facet doctor"), ("message", &detail)],
        ));
    }
    stderr.push('\n');
    Outcome::LocalFailure {
        stdout,
        stderr,
        exit,
    }
}

/// Each entity has one link folder per facet, named by its id. Report what
/// breaks that, and with `fix` repair what needs no judgment call.
#[cfg(not(target_os = "ios"))]
fn entity_link_section(journal: &Path, fix: bool, stdout: &mut String, failures: &mut Vec<String>) {
    use solstone_core_facets::facet_links::{check_journal_links, repair_journal_links_with_notes};
    let list = |stdout: &mut String, heading: &str, issues: &[_], repaired: bool| {
        if issues.is_empty() {
            return;
        }
        stdout.push_str(&format!("\n{heading}\n"));
        for issue in issues {
            stdout.push_str(&format!(
                "- {}\n",
                describe_link_issue(issue, repaired, fix)
            ));
        }
    };
    if fix {
        match repair_journal_links_with_notes(journal, facet_copy::repair_note) {
            Ok((repaired, left)) => {
                list(
                    stdout,
                    &cli_copy::render_for(
                        crate::terminal_language(),
                        "journal.cli.journal.facet.doctor.links.repaired",
                        &[],
                    ),
                    &repaired,
                    true,
                );
                if !repaired.is_empty() {
                    stdout.push_str(&format!(
                        "{}\n",
                        cli_copy::render_for(
                            crate::terminal_language(),
                            "journal.cli.journal.facet.doctor.links.rescan",
                            &[]
                        )
                    ));
                }
                list(
                    stdout,
                    &cli_copy::render_for(
                        crate::terminal_language(),
                        "journal.cli.journal.facet.doctor.links.left",
                        &[],
                    ),
                    &left,
                    false,
                );
                for issue in left.iter().filter(|issue| issue.failed) {
                    failures.push(cli_copy::display_for(
                        crate::terminal_language(),
                        "journal.cli.journal.facet.doctor.links.repair.failed",
                        [("error", &(describe_link_issue(issue, false, true)))],
                    ));
                }
            }
            Err(error) => failures.push(cli_copy::display_for(
                crate::terminal_language(),
                "journal.cli.journal.facet.doctor.links.repair.failed",
                [("error", &facet_copy::link(&error))],
            )),
        }
    } else {
        match check_journal_links(journal) {
            Ok(issues) => list(
                stdout,
                &cli_copy::render_for(
                    crate::terminal_language(),
                    "journal.cli.journal.facet.doctor.links.check",
                    &[],
                ),
                &issues,
                false,
            ),
            Err(error) => failures.push(cli_copy::display_for(
                crate::terminal_language(),
                "journal.cli.journal.facet.doctor.links.check.failed",
                [("error", &facet_copy::link(&error))],
            )),
        }
    }
}

#[cfg(not(target_os = "ios"))]
fn describe_link_issue(
    issue: &solstone_core_facets::facet_links::LinkIssue,
    repaired: bool,
    fix: bool,
) -> String {
    use solstone_core_facets::facet_links::LinkIssueKind;
    let folders = issue
        .folders
        .iter()
        .map(|folder| format!("'{folder}'"))
        .collect::<Vec<_>>()
        .join(", ");
    let facet = &issue.facet;
    let id = &issue.entity_id;
    let described = match (&issue.kind, repaired, fix) {
        (LinkIssueKind::Duplicate, true, _) => cli_copy::display_for(
            crate::terminal_language(),
            "journal.cli.journal.facet.doctor.link.duplicate.repaired",
            [("facet", &(facet)), ("id", &(id)), ("folders", &(folders))],
        ),
        (LinkIssueKind::Duplicate, false, _) => cli_copy::display_for(
            crate::terminal_language(),
            "journal.cli.journal.facet.doctor.link.duplicate.open",
            [("facet", &(facet)), ("id", &(id)), ("folders", &(folders))],
        ),
        (LinkIssueKind::Misnamed, true, _) => cli_copy::display_for(
            crate::terminal_language(),
            "journal.cli.journal.facet.doctor.link.misnamed.repaired",
            [("facet", &(facet)), ("id", &(id)), ("folders", &(folders))],
        ),
        (LinkIssueKind::Misnamed, false, _) => cli_copy::display_for(
            crate::terminal_language(),
            "journal.cli.journal.facet.doctor.link.misnamed.open",
            [("facet", &(facet)), ("id", &(id)), ("folders", &(folders))],
        ),
        (LinkIssueKind::Merged { successor }, true, _) => cli_copy::render_for(
            crate::terminal_language(),
            "journal.cli.journal.facet.doctor.link.merged.repaired",
            &[
                (
                    "folder_count",
                    cli_copy::Value::Cardinal(issue.folders.len() as i64),
                ),
                ("facet", cli_copy::Value::String(facet)),
                ("id", cli_copy::Value::String(id)),
                ("folders", cli_copy::Value::String(&folders)),
                ("successor", cli_copy::Value::String(successor)),
            ],
        ),
        (LinkIssueKind::Merged { successor }, false, _) => cli_copy::render_for(
            crate::terminal_language(),
            "journal.cli.journal.facet.doctor.link.merged.open",
            &[
                (
                    "folder_count",
                    cli_copy::Value::Cardinal(issue.folders.len() as i64),
                ),
                ("facet", cli_copy::Value::String(facet)),
                ("id", cli_copy::Value::String(id)),
                ("folders", cli_copy::Value::String(&folders)),
                ("successor", cli_copy::Value::String(successor)),
            ],
        ),
        (LinkIssueKind::Unreadable, _, false) => cli_copy::display_for(
            crate::terminal_language(),
            "journal.cli.journal.facet.doctor.link.unreadable.check",
            [("facet", &(facet)), ("folders", &(folders))],
        ),
        (LinkIssueKind::Unreadable, _, true) if issue.note.is_none() => cli_copy::display_for(
            crate::terminal_language(),
            "journal.cli.journal.facet.doctor.link.unreadable.undecided",
            [("facet", &(facet)), ("folders", &(folders))],
        ),
        (LinkIssueKind::Unreadable, _, true) => cli_copy::display_for(
            crate::terminal_language(),
            "journal.cli.journal.facet.doctor.link.unreadable",
            [("facet", &(facet)), ("folders", &(folders))],
        ),
    };
    match &issue.note {
        Some(note) => format!("{described} ({note})"),
        None => described,
    }
}

fn append_facet_doctor_section(stdout: &mut String, heading: &str, entries: &[String]) {
    if entries.is_empty() {
        return;
    }
    if !stdout.is_empty() {
        stdout.push('\n');
    }
    stdout.push_str(heading);
    stdout.push_str(":\n");
    for entry in entries {
        stdout.push_str(&format!("- {entry}\n"));
    }
}

#[cfg(not(target_os = "ios"))]
fn outcome_diagnostic(outcome: &Outcome) -> String {
    match outcome {
        Outcome::LocalFailure { stderr, .. } | Outcome::ProcessFailure { stderr, .. } => {
            stderr.trim().to_owned()
        }
        _ => cli_copy::render_for(
            crate::terminal_language(),
            "journal.cli.journal.facet.merge.failed",
            &[],
        ),
    }
}

#[cfg(target_os = "ios")]
fn facet_merge(_args: &[OsString]) -> Outcome {
    failure(
        "facet merge",
        &cli_copy::render_for(
            crate::terminal_language(),
            "journal.cli.journal.facet.argument.ios",
            &[],
        ),
        EXIT_UNAVAILABLE,
    )
}

#[cfg(not(target_os = "ios"))]
fn facet_merge(args: &[OsString]) -> Outcome {
    solstone_core_cli_copy::begin_terminal_output();
    let Some(source) = args.first().and_then(|arg| arg.to_str()) else {
        return usage(
            "facet merge",
            &cli_copy::render_for(
                crate::terminal_language(),
                "journal.cli.journal.facet.merge.argument.source",
                &[],
            ),
        );
    };
    if source == "--help" || source == "-h" {
        return if args.len() == 1 {
            success(format!(
                "{}\n",
                cli_copy::render_for(
                    crate::terminal_language(),
                    "journal.cli.journal.facet.merge.help",
                    &[]
                )
            ))
        } else {
            usage(
                "facet merge",
                &cli_copy::render_for(
                    crate::terminal_language(),
                    "journal.cli.journal.facet.argument.unexpected",
                    &[],
                ),
            )
        };
    }
    let mut destination: Option<&str> = None;
    let mut consent = false;
    let mut dry_run = false;
    let mut yes = false;
    let mut index = 1;
    while index < args.len() {
        match args[index].to_str() {
            Some("--into") if destination.is_none() => {
                destination = args.get(index + 1).and_then(|arg| arg.to_str());
                if destination.is_none() {
                    return usage(
                        "facet merge",
                        &cli_copy::render_for(
                            crate::terminal_language(),
                            "journal.cli.journal.facet.merge.argument.dest",
                            &[],
                        ),
                    );
                }
                index += 2;
            }
            Some("--consent") if !consent => {
                consent = true;
                index += 1;
            }
            Some("--dry-run") if !dry_run => {
                dry_run = true;
                index += 1;
            }
            Some("--yes") if !yes => {
                yes = true;
                index += 1;
            }
            _ => {
                return usage(
                    "facet merge",
                    &cli_copy::render_for(
                        crate::terminal_language(),
                        "journal.cli.journal.facet.argument.unexpected",
                        &[],
                    ),
                );
            }
        }
    }
    let Some(destination) = destination else {
        return usage(
            "facet merge",
            &cli_copy::render_for(
                crate::terminal_language(),
                "journal.cli.journal.facet.merge.argument.into",
                &[],
            ),
        );
    };
    if !safe_component(source) || !safe_component(destination) || source == destination {
        return failure(
            "facet merge",
            &cli_copy::render_for(
                crate::terminal_language(),
                "journal.cli.journal.facet.merge.argument.invalid",
                &[],
            ),
            EXIT_DATA,
        );
    }
    let journal = match journal_root("facet merge") {
        Ok(path) => path,
        Err(outcome) => return outcome,
    };
    if dry_run {
        return facet_merge_preview_in_journal(&journal, source, destination);
    }
    if !yes {
        return usage(
            "facet merge",
            &cli_copy::render_for(
                crate::terminal_language(),
                "journal.cli.journal.facet.merge.argument.confirm",
                &[],
            ),
        );
    }
    facet_merge_in_journal(&journal, source, destination, consent)
}

/// Stages a merge exactly as the real one does, reports what it would lose,
/// and discards the staged copy. Nothing under `facets/` changes.
#[cfg(not(target_os = "ios"))]
fn facet_merge_preview_in_journal(journal: &Path, source: &str, destination: &str) -> Outcome {
    let source_path = journal.join("facets").join(source);
    let destination_path = journal.join("facets").join(destination);
    for path in [&source_path, &destination_path] {
        if let Err(error) = require_real_directory(path) {
            return failure("facet merge", &error, EXIT_DATA);
        }
    }
    let _lock = match hold_facet_trust_lock(journal) {
        Ok(lock) => lock,
        Err(error) => return failure("facet merge", &facet_copy::trust(&error), EXIT_IO),
    };
    for path in [&source_path, &destination_path] {
        if let Err(error) = require_real_directory(path) {
            return failure("facet merge", &error, EXIT_DATA);
        }
    }
    let stage = journal
        .join("facets")
        .join(format!(".facet-merge-{}.preview", transaction_id()));
    let report = match stage_facet_merge(&source_path, &destination_path, &stage) {
        Ok(report) => report,
        Err(outcome) => return outcome,
    };
    if let Err(error) = fs::remove_dir_all(&stage) {
        return failure(
            "facet merge",
            &cli_copy::display_for(
                crate::terminal_language(),
                "journal.cli.journal.facet.merge.scratch.failed",
                [("path", &(stage.display())), ("error", &(error))],
            ),
            EXIT_IO,
        );
    }
    let settings_dropped = !matches!(
        solstone_core_facets::observe_facet_destination(journal, source),
        Ok(solstone_core_facets::DestinationObservation::Absent)
    );
    success(facet_merge_preview_text(
        source,
        destination,
        &report,
        settings_dropped,
    ))
}

#[cfg(not(target_os = "ios"))]
fn facet_merge_preview_text(
    source: &str,
    destination: &str,
    report: &FacetTreeMergeReport,
    settings_dropped: bool,
) -> String {
    let mut text = format!(
        "{}\n",
        cli_copy::display_for(
            crate::terminal_language(),
            "journal.cli.journal.facet.merge.preview.heading",
            [("source", &(source)), ("destination", &(destination))]
        )
    );
    let before = text.len();
    if !report.regular_file_collisions.is_empty() {
        text.push_str(&format!(
            "{}\n",
            cli_copy::display_for(
                crate::terminal_language(),
                "journal.cli.journal.facet.merge.preview.files",
                [("destination", &(destination)), ("source", &(source))]
            )
        ));
        for path in &report.regular_file_collisions {
            text.push_str(&format!("  {}\n", path.display()));
        }
    }
    if !report.jsonl_records_dropped.is_empty() {
        text.push_str(&format!(
            "{}\n",
            cli_copy::display_for(
                crate::terminal_language(),
                "journal.cli.journal.facet.merge.preview.records",
                [("destination", &(destination))]
            )
        ));
        for (path, count) in &report.jsonl_records_dropped {
            text.push_str(&format!("  {}: {count}\n", path.display()));
        }
    }
    if !report.entity_fields_superseded.is_empty() {
        text.push_str(&format!(
            "{}\n",
            cli_copy::display_for(
                crate::terminal_language(),
                "journal.cli.journal.facet.merge.preview.fields",
                [("destination", &(destination))]
            )
        ));
        for (path, count) in &report.entity_fields_superseded {
            text.push_str(&format!("  {}: {count}\n", path.display()));
        }
    }
    if settings_dropped {
        text.push_str(&format!(
            "{}\n",
            cli_copy::display_for(
                crate::terminal_language(),
                "journal.cli.journal.facet.merge.preview.settings",
                [("source", &(source))]
            )
        ));
    }
    if text.len() == before {
        text.push_str(&format!(
            "{}\n",
            cli_copy::render_for(
                crate::terminal_language(),
                "journal.cli.journal.facet.merge.preview.empty",
                &[]
            )
        ));
    }
    if report.links_combined > 0 || report.link_notes_renumbered > 0 {
        text.push('\n');
    }
    if report.links_combined > 0 {
        text.push_str(&format!(
            "{}\n",
            cli_copy::render_for(
                crate::terminal_language(),
                "journal.cli.journal.facet.merge.preview.entities",
                &[(
                    "count",
                    cli_copy::Value::Cardinal((report.links_combined) as i64)
                )]
            )
        ));
    }
    if report.link_notes_renumbered > 0 {
        text.push_str(&format!(
            "{}\n",
            cli_copy::render_for(
                crate::terminal_language(),
                "journal.cli.journal.facet.merge.preview.notes",
                &[(
                    "count",
                    cli_copy::Value::Cardinal((report.link_notes_renumbered) as i64)
                )]
            )
        ));
    }
    text
}

#[cfg(not(target_os = "ios"))]
fn facet_merge_in_journal(
    journal: &Path,
    source: &str,
    destination: &str,
    consent: bool,
) -> Outcome {
    let FacetMergeCommit {
        report,
        post_commit_failure,
        source_removed,
    } = match facet_merge_transaction_in_journal(
        journal,
        source,
        destination,
        consent,
        FacetMergeMode::Owner,
    ) {
        Err(outcome) => return outcome,
        Ok(commit) => commit,
    };
    // The merge has committed on both paths below, so the files it did not
    // carry over are reported either way.
    let collisions = facet_merge_collision_notice(source, destination, &report, source_removed);
    match post_commit_failure {
        None => success(
            format!(
                "{}\n",
                cli_copy::display_for(
                    crate::terminal_language(),
                    "journal.cli.journal.facet.merge.complete",
                    [("source", &(source)), ("destination", &(destination))]
                )
            ) + &collisions,
        ),
        Some(Outcome::LocalFailure {
            stdout,
            stderr,
            exit,
        }) => Outcome::LocalFailure {
            stdout: stdout + &collisions,
            stderr,
            exit,
        },
        Some(outcome) => outcome,
    }
}

#[cfg(not(target_os = "ios"))]
fn facet_merge_collision_notice(
    source: &str,
    destination: &str,
    report: &FacetTreeMergeReport,
    source_removed: bool,
) -> String {
    if report.regular_file_collisions.is_empty() {
        return String::new();
    }
    let mut notice = if source_removed {
        format!(
            "{}\n",
            cli_copy::display_for(
                crate::terminal_language(),
                "journal.cli.journal.facet.merge.collisions.trashed",
                [("source", &(source)), ("destination", &(destination))]
            )
        )
    } else {
        format!(
            "{}\n",
            cli_copy::display_for(
                crate::terminal_language(),
                "journal.cli.journal.facet.merge.collisions.kept",
                [("source", &(source)), ("destination", &(destination))]
            )
        )
    };
    for path in &report.regular_file_collisions {
        notice.push_str(&format!("  {}\n", path.display()));
    }
    notice
}

/// Copies DEST into a fresh STAGE and merges SOURCE into it. On failure the
/// stage is removed; on success the caller owns it.
#[cfg(not(target_os = "ios"))]
fn stage_facet_merge(
    source_path: &Path,
    destination_path: &Path,
    stage: &Path,
) -> Result<FacetTreeMergeReport, Outcome> {
    // Special files and the entity link store are handled by their exact
    // relative names. On a case-insensitive volume, never let an alias take
    // the ordinary overlay path or bypass the ordered link publication.
    for root in [source_path, destination_path] {
        let names = fs::read_dir(root)
            .and_then(|dir| {
                dir.map(|e| e.map(|entry| entry.file_name()))
                    .collect::<io::Result<BTreeSet<_>>>()
            })
            .map_err(|e| failure("facet merge", &e.to_string(), EXIT_IO))?;
        for path in [
            solstone_core_facets::facet_declaration_file(root),
            root.join(solstone_core_facets::hidden_names::HIDDEN_NAMES_FILE),
            root.join("entities"),
        ] {
            if !names.contains(path.file_name().expect("facet entry"))
                && existing_path_kind(&path)
                    .map_err(|e| failure("facet merge", &e, EXIT_IO))?
                    .is_some()
            {
                return Err(failure(
                    "facet merge",
                    &cli_copy::display_for(
                        crate::terminal_language(),
                        "journal.cli.journal.facet.entry.unsafe",
                        [("path", &path.display())],
                    ),
                    EXIT_DATA,
                ));
            }
        }
    }
    if let Err(error) = create_private_dir_exclusive(stage) {
        return Err(failure("facet merge", &error.to_string(), EXIT_IO));
    }
    if let Err(error) = copy_tree(destination_path, stage) {
        let _ = fs::remove_dir_all(stage);
        return Err(failure("facet merge", &error, EXIT_IO));
    }
    merge_tree(source_path, stage).map_err(|error| {
        let _ = fs::remove_dir_all(stage);
        failure("facet merge", &error, EXIT_IO)
    })
}

#[cfg(not(target_os = "ios"))]
struct FacetMergeCommit {
    report: FacetTreeMergeReport,
    post_commit_failure: Option<Outcome>,
    /// False when cleanup failed, so the source tree may still sit in its
    /// backup directory.
    source_removed: bool,
}

/// Which merge is running: the owner's `facet merge` of one live facet into
/// another, or `facet doctor --adopt --merge` folding an undeclared folder into
/// the facet it adopted for its name-variant group, or into the declared facet
/// it is named like.
#[cfg(not(target_os = "ios"))]
#[derive(Clone, Copy, PartialEq, Eq)]
enum FacetMergeMode {
    Owner,
    DoctorOrphan,
}

#[cfg(not(target_os = "ios"))]
fn facet_merge_transaction_in_journal(
    journal: &Path,
    source: &str,
    destination: &str,
    consent: bool,
    mode: FacetMergeMode,
) -> Result<FacetMergeCommit, Outcome> {
    let committed = facet_merge_commit_locked(journal, source, destination, consent, mode)?;
    let FacetMergeCommit {
        report,
        post_commit_failure,
        source_removed,
    } = committed;
    // The merge is done, however its last steps went, so each of these runs and the
    // first failure is the one reported.
    solstone_core_facets::wake_experience_shares(journal);
    // The destination's detected days are rendered again under the hidden
    // names it now holds. This writes a hint for the indexer and runs none,
    // so the doctor queues it too.
    let detections_queued = solstone_core_facets::queue_facet_detections(journal, destination);
    // The doctor runs its merges under its own facet trust lock and brings
    // search up to date once, after releasing it; reconciling here would wait
    // on another process's reconcile while holding that lock.
    if mode == FacetMergeMode::DoctorOrphan {
        return Ok(FacetMergeCommit {
            report,
            post_commit_failure,
            source_removed,
        });
    }
    // These run in the owner path after this function's inner facet trust
    // guard is gone: the rebuild refreshes the moved files, and the reconcile
    // brings stored classifications for material that still names SOURCE onto
    // DEST. The doctor does not index here.
    let scan_queued = solstone_core_indexer_store::todo::enqueue_token(
        journal,
        solstone_core_indexer_store::todo::Token::ScanFull,
    )
    .map_err(|error| error.to_string());
    let classifications_queued = crate::facet_names::enqueue_facet_classifications(journal);
    let unqueued = scan_queued.and(classifications_queued).err().or_else(|| {
        (!detections_queued).then(|| {
            cli_copy::render_for(
                crate::terminal_language(),
                "journal.cli.journal.facet.merge.detections.failed",
                &[],
            )
        })
    });
    let post_commit_failure = post_commit_failure.or_else(|| {
        unqueued.map(|error| {
            failure(
                "facet merge",
                &cli_copy::display_for(
                    crate::terminal_language(),
                    "journal.cli.journal.facet.merge.queue.failed",
                    [("error", &(error))],
                ),
                EXIT_FAILED,
            )
        })
    });
    Ok(FacetMergeCommit {
        report,
        post_commit_failure,
        source_removed,
    })
}

#[cfg(not(target_os = "ios"))]
fn facet_merge_commit_locked(
    journal: &Path,
    source: &str,
    destination: &str,
    consent: bool,
    mode: FacetMergeMode,
) -> Result<FacetMergeCommit, Outcome> {
    let source_path = journal.join("facets").join(source);
    let destination_path = journal.join("facets").join(destination);
    if let Err(error) = require_real_directory(&source_path) {
        return Err(failure("facet merge", &error, EXIT_DATA));
    }
    if let Err(error) = require_real_directory(&destination_path) {
        return Err(failure("facet merge", &error, EXIT_DATA));
    }
    let _lock = match hold_facet_trust_lock(journal) {
        Ok(lock) => lock,
        Err(error) => return Err(failure("facet merge", &facet_copy::trust(&error), EXIT_IO)),
    };
    if let Err(error) = require_real_directory(&source_path) {
        return Err(failure("facet merge", &error, EXIT_DATA));
    }
    if let Err(error) = require_real_directory(&destination_path) {
        return Err(failure("facet merge", &error, EXIT_DATA));
    }
    // The source is moved away at commit. Two spellings can name the
    // same directory, in which case that would remove the destination.
    if solstone_core_journal_io::same_directory(&source_path, &destination_path).map_err(|e| {
        failure(
            "facet merge",
            &solstone_core_journal_io::cli_diagnostics::path_detail(crate::terminal_language(), &e),
            EXIT_IO,
        )
    })? {
        return Err(failure(
            "facet merge",
            &cli_copy::render_for(
                crate::terminal_language(),
                "journal.cli.journal.facet.merge.argument.invalid",
                &[],
            ),
            EXIT_DATA,
        ));
    }
    let names = solstone_core_facets::list_facet_directories(journal)
        .map_err(|e| failure("facet merge", &facet_copy::store(&e), EXIT_IO))?;
    if ![source, destination]
        .iter()
        .all(|name| names.iter().any(|dir| dir == *name))
    {
        return Err(failure(
            "facet merge",
            &cli_copy::render_for(
                crate::terminal_language(),
                "journal.cli.journal.facet.merge.argument.invalid",
                &[],
            ),
            EXIT_DATA,
        ));
    }
    let retired_before = solstone_core_facets::snapshot_retired_files(journal)
        .map_err(|error| failure("facet merge", &facet_copy::write(&error), EXIT_IO))?;
    let admission = crate::facet_names::admit_facet_merge(
        journal,
        source,
        destination,
        mode == FacetMergeMode::DoctorOrphan,
    )
    .map_err(|message| failure("facet merge", &message, EXIT_DATA))?;
    // The owner's hidden names travel with a merge; a damaged record on
    // either side would be lost or misread, so the merge refuses.
    for facet in [source, destination] {
        if let Err(error) = solstone_core_facets::check_hidden_names_readable(journal, facet) {
            return Err(failure(
                "facet merge",
                &facet_copy::hidden(&error),
                EXIT_DATA,
            ));
        }
    }
    // What is shared goes along, and nothing is shared or taken back meanwhile. A
    // record that can't be read refuses too: sync would find nothing at the old name
    // and take back what the other person has.
    let mut shares = solstone_core_facets::SharesMove::prepare(journal, source, destination)
        .map_err(|error| failure("facet merge", &facet_copy::experience(&error), EXIT_DATA))?;
    let transaction = transaction_id();
    let facets = journal.join("facets");
    let stage_name = format!(".facet-merge-{transaction}.stage");
    let stage = facets.join(&stage_name);
    let backup = facets.join(format!(".facet-merge-{transaction}.dest"));
    let source_backup = facets.join(format!(".facet-merge-{transaction}.source"));
    if let Err(error) = require_missing(&backup).and_then(|()| require_missing(&source_backup)) {
        return Err(failure("facet merge", &error, EXIT_IO));
    }
    let report = stage_facet_merge(&source_path, &destination_path, &stage)?;
    if let Err(error) =
        solstone_core_facets::merge_hidden_names_locked(journal, source, &stage_name)
    {
        let _ = fs::remove_dir_all(&stage);
        return Err(failure("facet merge", &facet_copy::hidden(&error), EXIT_IO));
    }
    if let Err(error) = create_private_dir_exclusive(&backup) {
        let _ = fs::remove_dir_all(&stage);
        return Err(failure("facet merge", &error.to_string(), EXIT_IO));
    }
    let mut changes = FacetPublication::default();
    let publish = changes
        .plan(&stage, &destination_path)
        .and_then(|()| changes.install(&stage, &destination_path, &backup, &report))
        .and_then(|()| publish_facet_entry(&source_path, &source_backup));
    if let Err(error) = publish {
        let rollback = changes
            .undo()
            .and_then(|()| remove_merge_scratch(journal, &[&stage, &backup]));
        return Err(transaction_failure("facet merge", &error, rollback));
    }
    // Attempt each independent restoration even if another failed. Leave
    // scratch for recovery if the rollback itself cannot complete.
    let rollback = |changes: FacetPublication, shares: &solstone_core_facets::SharesMove| {
        let shared = shares.undo().map_err(|e| facet_copy::publication(&e));
        let source = publish_facet_entry(&source_backup, &source_path);
        let trees = changes.undo();
        let retired = solstone_core_facets::restore_retired_files(journal, &retired_before)
            .map_err(|e| facet_copy::write(&e));
        let errors: Vec<_> = [shared, source, trees, retired]
            .into_iter()
            .filter_map(Result::err)
            .collect();
        if errors.is_empty() {
            remove_merge_scratch(journal, &[&stage, &backup])
        } else {
            Err(errors.join(", "))
        }
    };
    // SOURCE's name now resolves to DEST and can never be given to another facet.
    if let Err(error) =
        solstone_core_facets::record_retired_facet(journal, source, admission.retired_entry())
    {
        return Err(transaction_failure(
            "facet merge",
            &facet_copy::write(&error),
            rollback(changes, &shares),
        ));
    }
    if let Err(error) = shares.save() {
        return Err(transaction_failure(
            "facet merge",
            &facet_copy::publication(&error),
            rollback(changes, &shares),
        ));
    }
    let mut params = json!({
        "source": source,
        "dest": destination,
        "source_id": admission.source_id,
        "dest_id": admission.destination_id,
    });
    if consent {
        params["consent"] = Value::Bool(true);
    }
    if let Err(error) = append_action_log(journal, None, "cli", "user", "facet_merge", params) {
        return Err(transaction_failure(
            "facet merge",
            &error.to_string(),
            rollback(changes, &shares),
        ));
    }
    // The merge has committed. Until the shares are let go nothing is sent, so an
    // Experience never names an activity one way and its share another.
    let unsaved = solstone_core_facets::save_moved_experiences(journal, source, destination)
        .err()
        .map(|error| {
            let complete = cli_copy::display_for(
                crate::terminal_language(),
                "journal.cli.journal.facet.merge.complete",
                [("source", &(source)), ("destination", &(destination))],
            );
            match failure("facet merge", &facet_copy::experience(&error), EXIT_IO) {
                Outcome::LocalFailure { stderr, exit, .. } => Outcome::LocalFailure {
                    stdout: format!("{complete}\n"),
                    stderr,
                    exit,
                },
                outcome => outcome,
            }
        });
    drop(shares);
    // The source's copy of each file both facets
    // had goes to the trash as one item before the source tree goes.
    let dropped = format!(".facet-merge-{transaction}.dropped");
    if let Err(error) = trash_dropped_files(
        journal,
        &source_backup,
        &dropped,
        &admission.destination_id,
        destination,
        &report.regular_file_collisions,
    ) {
        return Ok(FacetMergeCommit {
            report,
            source_removed: false,
            post_commit_failure: unsaved.or(Some(failure(
                "facet merge",
                &cli_copy::display_for(
                    crate::terminal_language(),
                    "journal.cli.journal.facet.merge.trash.failed",
                    [("error", &(error))],
                ),
                EXIT_IO,
            ))),
        });
    }
    if let Err(error) = remove_merge_scratch(journal, &[&stage, &backup, &source_backup]) {
        return Ok(FacetMergeCommit {
            report,
            source_removed: false,
            post_commit_failure: unsaved.or(Some(failure(
                "facet merge",
                &cli_copy::display_for(
                    crate::terminal_language(),
                    "journal.cli.journal.facet.merge.cleanup.failed",
                    [("error", &(error))],
                ),
                EXIT_IO,
            ))),
        });
    }
    Ok(FacetMergeCommit {
        report,
        post_commit_failure: unsaved,
        source_removed: true,
    })
}

/// Move the source's copy of each file both facets had out of the merge's
/// `source` folder into `facets/<folder>`, its manifest first, and that folder
/// to the trash as one item. Nothing to do when no file collided.
#[cfg(not(target_os = "ios"))]
fn trash_dropped_files(
    journal: &Path,
    source_backup: &Path,
    folder: &str,
    dest_id: &str,
    dest_name: &str,
    collisions: &[PathBuf],
) -> Result<(), String> {
    use solstone_core_facets::facet_trash::{DROPPED_FILES, DropManifest, FacetDrops, MANIFEST};
    if collisions.is_empty() {
        return Ok(());
    }
    let files = collisions
        .iter()
        .map(|path| {
            path.components()
                .map(|part| match part {
                    std::path::Component::Normal(part) => {
                        part.to_str().map(str::to_owned).ok_or_else(|| {
                            cli_copy::display_for(
                                crate::terminal_language(),
                                "journal.cli.journal.facet.path.encoding",
                                [("path", &(path.display()))],
                            )
                        })
                    }
                    _ => Err(cli_copy::display_for(
                        crate::terminal_language(),
                        "journal.cli.journal.facet.path.plain",
                        [("path", &(path.display()))],
                    )),
                })
                .collect::<Result<Vec<_>, _>>()
                .map(|parts| parts.join("/"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let staging = journal.join("facets").join(folder);
    create_private_dir_exclusive(&staging).map_err(|error| error.to_string())?;
    let manifest = DropManifest {
        dest_id: dest_id.to_owned(),
        dest_name: dest_name.to_owned(),
        files: files.clone(),
    };
    let bytes = serde_json::to_vec_pretty(&manifest).map_err(|error| error.to_string())?;
    write_bytes_exclusive(
        staging.join(MANIFEST),
        &bytes,
        AtomicWriteOptions { mode: Some(0o600) },
    )
    .map_err(|error| facet_copy::publication(&error))?;
    for rel in &files {
        let from = source_backup.join(rel);
        let to = staging.join(DROPPED_FILES).join(rel);
        if let Some(parent) = to.parent() {
            fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        }
        fs::rename(&from, &to).map_err(|error| format!("{rel}: {error}"))?;
    }
    let index = solstone_core_indexer_store::RetentionIndex::with_locale(
        journal,
        crate::terminal_language(),
    );
    match FacetDrops::with_locale(&index, crate::terminal_language()).trash(
        journal,
        folder,
        solstone_core_removals::Action::FacetMerge,
        solstone_core_removals::Surface::Cli,
    ) {
        // In the trash, finishing on the next sweep.
        Ok(_) | Err(solstone_core_trash::TrashError::Unfinished(_)) => Ok(()),
        Err(error) => Err(facet_copy::trash(&error)),
    }
}

#[cfg(not(target_os = "ios"))]
enum ExistingPathKind {
    RegularFile,
    Directory,
    Unsafe,
}

#[cfg(not(target_os = "ios"))]
fn existing_path_kind(path: &Path) -> Result<Option<ExistingPathKind>, String> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_file() => Ok(Some(ExistingPathKind::RegularFile)),
        Ok(metadata) if metadata.file_type().is_dir() => Ok(Some(ExistingPathKind::Directory)),
        Ok(_) => Ok(Some(ExistingPathKind::Unsafe)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.to_string()),
    }
}

#[cfg(not(target_os = "ios"))]
#[derive(Default)]
struct FacetPublication {
    additions: Vec<(PathBuf, PathBuf)>,
    undo: Vec<(PathBuf, PathBuf)>,
}

#[cfg(not(target_os = "ios"))]
impl FacetPublication {
    /// Plan against the complete stage before moving any entry out of it.
    /// Keeping the root and its declaration in place makes the facet live
    /// even if the process stops between any two renames, including undo.
    fn plan(&mut self, stage: &Path, live: &Path) -> Result<(), String> {
        let entries = |dir: &Path| {
            fs::read_dir(dir)
                .and_then(|it| it.collect::<io::Result<Vec<_>>>())
                .map_err(|e| e.to_string())
        };
        // Reject an alias before touching the live tree. The undo plan and
        // folded-folder exclusions both use exact relative paths.
        let names: BTreeSet<_> = entries(live)?.into_iter().map(|e| e.file_name()).collect();
        let mut incoming = entries(stage)?;
        // Publish hides before detections and restore them last. In entities,
        // install link directories before the loose day files.
        incoming.sort_by_cached_key(|entry| {
            let name = entry.file_name();
            (
                name != OsStr::new(solstone_core_facets::hidden_names::HIDDEN_NAMES_FILE),
                entry.path().is_file(),
                name,
            )
        });
        for entry in incoming {
            let from = entry.path();
            let to = live.join(entry.file_name());
            match (existing_path_kind(&from)?, existing_path_kind(&to)?) {
                (Some(ExistingPathKind::Directory), Some(ExistingPathKind::Directory))
                    if names.contains(&entry.file_name()) =>
                {
                    self.plan(&from, &to)?
                }
                (Some(ExistingPathKind::Directory | ExistingPathKind::RegularFile), None) => {
                    self.additions.push((from, to))
                }
                (Some(ExistingPathKind::RegularFile), Some(ExistingPathKind::RegularFile)) => {
                    if fs::read(&from).map_err(|e| e.to_string())?
                        != fs::read(&to).map_err(|e| e.to_string())?
                    {
                        self.additions.push((from, to));
                    }
                }
                _ => {
                    return Err(cli_copy::display_for(
                        crate::terminal_language(),
                        "journal.cli.journal.facet.entry.unsafe",
                        [("path", &to.display())],
                    ));
                }
            }
        }
        Ok(())
    }

    fn install(
        &mut self,
        stage: &Path,
        live: &Path,
        backup: &Path,
        report: &FacetTreeMergeReport,
    ) -> Result<(), String> {
        let mut obsolete = Vec::new();
        for rel in &report.folded_folders {
            let from = live.join(rel);
            if matches!(
                existing_path_kind(&from)?,
                Some(ExistingPathKind::Directory)
            ) {
                // Install a reused folder as a unit after moving the old one
                // aside. Overlaying it would attach new notes to the old link.
                self.additions.retain(|(_, to)| !to.starts_with(&from));
                obsolete.push((from, backup.join(rel), stage.join(rel)));
            }
        }
        // A replacement link may itself hide a name in an incoming day.
        // Install every link before the loose day files, including on reuse.
        let entities = live.join("entities");
        let (days, other): (Vec<_>, Vec<_>) = std::mem::take(&mut self.additions)
            .into_iter()
            .partition(|(from, to)| to.parent() == Some(&entities) && from.is_file());
        self.install_entries(live, backup, &other)?;
        // Only a link fold can remove an existing folder. Remove just its
        // former paths, after installing the canonical link and all notes.
        for (from, to, replacement) in obsolete {
            create_private_dir(to.parent().expect("backup folder")).map_err(|e| e.to_string())?;
            publish_facet_entry(&from, &to)?;
            self.undo.push((to, from.clone()));
            if existing_path_kind(&replacement)?.is_some() {
                publish_facet_entry(&replacement, &from)?;
                self.undo.push((from, replacement));
            }
        }
        self.install_entries(live, backup, &days)
    }

    fn install_entries(
        &mut self,
        live: &Path,
        backup: &Path,
        entries: &[(PathBuf, PathBuf)],
    ) -> Result<(), String> {
        // Keep original relative paths for recovery, without a declaration
        // that could make the doctor mistake this for a redundant copy.
        for (from, to) in entries {
            let inverse = if matches!(existing_path_kind(to)?, Some(ExistingPathKind::RegularFile))
            {
                let original = backup.join(to.strip_prefix(live).expect("planned destination"));
                create_private_dir(original.parent().expect("backup folder"))
                    .map_err(|e| e.to_string())?;
                fs::copy(to, &original).map_err(|e| e.to_string())?;
                (original, to.clone())
            } else {
                (to.clone(), from.clone())
            };
            publish_facet_entry(from, to)?;
            self.undo.push(inverse);
        }
        Ok(())
    }

    fn undo(&self) -> Result<(), String> {
        for (from, to) in self.undo.iter().rev() {
            publish_facet_entry(from, to)?;
        }
        Ok(())
    }
}

#[cfg(not(target_os = "ios"))]
fn publish_facet_entry(from: &Path, to: &Path) -> Result<(), String> {
    fs::rename(from, to).map_err(|e| e.to_string())?;
    #[cfg(test)]
    facet_merge_tests::AFTER_RENAME.with_borrow_mut(|check| {
        if let Some(check) = check {
            check(from, to);
        }
    });
    Ok(())
}

#[cfg(not(target_os = "ios"))]
fn remove_merge_scratch(journal: &Path, trees: &[&Path]) -> Result<(), String> {
    for &tree in trees {
        #[expect(
            clippy::disallowed_methods,
            reason = "system internal: facet merge scratch after rollback or commit, with source collisions trashed first"
        )]
        solstone_core_journal_io::removal::remove_contained_tree(journal, tree).map_err(
            |error| {
                solstone_core_journal_io::cli_diagnostics::path_detail(
                    crate::terminal_language(),
                    &error,
                )
            },
        )?;
    }
    Ok(())
}

#[cfg(not(target_os = "ios"))]
fn transaction_failure(token: &str, primary: &str, rollback: Result<(), String>) -> Outcome {
    match rollback {
        Ok(()) => failure(
            token,
            &cli_copy::display_for(
                crate::terminal_language(),
                "journal.cli.journal.facet.transaction.rollback",
                [("primary", &(primary))],
            ),
            EXIT_IO,
        ),
        Err(rollback_error) => failure(
            token,
            &cli_copy::display_for(
                crate::terminal_language(),
                "journal.cli.journal.facet.transaction.rollback.failed",
                [
                    ("primary", &(primary)),
                    ("rollback_error", &(rollback_error)),
                ],
            ),
            EXIT_IO,
        ),
    }
}

#[cfg(all(test, not(target_os = "ios")))]
mod facet_merge_tests {
    use std::collections::BTreeMap;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU64, Ordering};

    use solstone_core_facets::hold_facet_trust_lock;

    use super::{Outcome, facet_merge_in_journal, facet_merge_preview_in_journal};

    static NEXT_TEMP_DIR: AtomicU64 = AtomicU64::new(0);

    struct TempJournal(PathBuf);

    impl TempJournal {
        fn new() -> Self {
            let sequence = NEXT_TEMP_DIR.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "solstone-core-journal-cli-facet-merge-{}-{}",
                std::process::id(),
                sequence
            ));
            fs::create_dir_all(path.join("facets/source")).expect("source facet");
            fs::create_dir_all(path.join("facets/destination")).expect("destination facet");
            fs::create_dir_all(path.join("config")).expect("config directory");
            fs::write(path.join("facets/source/source.txt"), b"source").expect("source tree");
            fs::write(
                path.join("facets/source/facet.json"),
                br#"{"id":"11111111-1111-4111-8111-111111111111","title":"Source"}"#,
            )
            .expect("source declaration");
            fs::write(
                path.join("facets/destination/facet.json"),
                br#"{"id":"22222222-2222-4222-8222-222222222222","title":"Destination"}"#,
            )
            .expect("destination declaration");
            fs::write(
                path.join("facets/destination/destination.txt"),
                b"destination",
            )
            .expect("destination tree");
            fs::write(
                path.join("config/convey.json"),
                br#"{ "facets": { "selected": "source", "order": "malformed" } }"#,
            )
            .expect("legacy convey config");
            Self(path)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TempJournal {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn tree_bytes(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
        fn visit(root: &Path, directory: &Path, files: &mut BTreeMap<PathBuf, Vec<u8>>) {
            for entry in fs::read_dir(directory).expect("read tree") {
                let entry = entry.expect("tree entry");
                let path = entry.path();
                if path.is_dir() {
                    visit(root, &path, files);
                } else {
                    files.insert(
                        path.strip_prefix(root)
                            .expect("relative tree path")
                            .to_path_buf(),
                        fs::read(path).expect("tree bytes"),
                    );
                }
            }
        }

        let mut files = BTreeMap::new();
        visit(root, root, &mut files);
        files
    }

    #[test]
    fn facet_merge_leaves_legacy_config_and_destination_file_collision_byte_identical() {
        let journal = TempJournal::new();
        let config = journal.path().join("config/convey.json");
        let before = fs::read(&config).expect("convey config before merge");
        fs::write(journal.path().join("facets/source/collision.md"), b"source")
            .expect("source collision");
        fs::write(
            journal.path().join("facets/destination/collision.md"),
            b"destination",
        )
        .expect("destination collision");
        // Both facets have `notes/`, so the merge recurses into it rather than
        // copying the directory whole.
        fs::create_dir_all(journal.path().join("facets/source/notes"))
            .expect("nested source directory");
        fs::create_dir_all(journal.path().join("facets/destination/notes"))
            .expect("nested destination directory");
        fs::write(
            journal.path().join("facets/source/notes/facet.json"),
            b"nested",
        )
        .expect("nested facet.json");

        let outcome = facet_merge_in_journal(journal.path(), "source", "destination", false);

        let Outcome::LocalSuccess { stdout, .. } = outcome else {
            panic!("merge succeeds");
        };
        assert!(
            stdout.contains("the copy in 'source' is in the trash:\n  collision.md\n"),
            "{stdout}"
        );
        assert_eq!(fs::read(config).expect("convey config after merge"), before);
        assert_eq!(
            fs::read(journal.path().join("facets/destination/collision.md"))
                .expect("destination collision after merge"),
            b"destination"
        );
        assert!(!journal.path().join("facets/source").exists());
        assert!(
            journal
                .path()
                .join("facets/destination/source.txt")
                .exists()
        );
        assert_eq!(
            fs::read(journal.path().join("facets/destination/notes/facet.json"))
                .expect("nested facet.json is carried over"),
            b"nested"
        );
    }

    /// Collisions of every kind a merge can lose, plus the source's settings.
    fn seed_lossy_merge(journal: &TempJournal) {
        let facets = journal.path().join("facets");
        for (facet, body) in [("source", "source"), ("destination", "destination")] {
            fs::create_dir_all(facets.join(facet).join("notes")).expect("notes directory");
            fs::create_dir_all(facets.join(facet).join("entities/ada")).expect("entity directory");
            fs::write(facets.join(facet).join("collision.md"), body).expect("collision");
            fs::write(facets.join(facet).join("notes/today.md"), body).expect("nested collision");
        }
        fs::write(facets.join("source/facet.json"), br#"{"title":"Source"}"#)
            .expect("source settings");
        fs::write(
            facets.join("source/log.jsonl"),
            "{\"id\":\"1\",\"v\":\"source\"}\n{\"id\":\"2\",\"v\":\"same\"}\n{\"id\":\"3\"}\n",
        )
        .expect("source log");
        fs::write(
            facets.join("destination/log.jsonl"),
            "{\"id\":\"1\",\"v\":\"destination\"}\n{\"id\":\"2\",\"v\":\"same\"}\n{\"id\":\"4\",\"v\":\"old\"}\n{\"id\":\"4\",\"v\":\"new\"}\n",
        )
        .expect("destination log");
        fs::write(
            facets.join("source/entities/ada/entity.json"),
            br#"{"name":"Ada","role":"source","seen":"x"}"#,
        )
        .expect("source entity");
        fs::write(
            facets.join("destination/entities/ada/entity.json"),
            br#"{"name":"Ada","role":"destination"}"#,
        )
        .expect("destination entity");
    }

    fn listed_after<'a>(stdout: &'a str, header: &str) -> Vec<&'a str> {
        stdout
            .lines()
            .skip_while(|line| !line.starts_with(header))
            .skip(1)
            .take_while(|line| line.starts_with("  "))
            .map(str::trim)
            .collect()
    }

    fn without_locks(tree: BTreeMap<PathBuf, Vec<u8>>) -> BTreeMap<PathBuf, Vec<u8>> {
        tree.into_iter()
            .filter(|(path, _)| !path.starts_with("health/locks"))
            .filter(|(path, _)| path.extension().is_none_or(|kind| kind != "lock"))
            .collect()
    }

    #[test]
    fn facet_merge_dry_run_changes_nothing_and_names_what_a_merge_would_lose() {
        let journal = TempJournal::new();
        seed_lossy_merge(&journal);
        let before = without_locks(tree_bytes(journal.path()));

        let outcome = facet_merge_preview_in_journal(journal.path(), "source", "destination");

        let Outcome::LocalSuccess { stdout, .. } = outcome else {
            panic!("dry run succeeds");
        };
        assert_eq!(without_locks(tree_bytes(journal.path())), before);
        assert!(
            stdout.starts_with("Dry run, nothing was changed."),
            "{stdout}"
        );
        let nested_note = Path::new("notes").join("today.md").display().to_string();
        assert_eq!(
            listed_after(&stdout, "Files both facets have that"),
            ["collision.md", nested_note.as_str()]
        );
        assert_eq!(
            // id 1 loses to the destination; the destination's own second id 4 loses to its first.
            listed_after(&stdout, "Records that would be dropped"),
            ["log.jsonl: 2"]
        );
        assert_eq!(
            listed_after(&stdout, "Entity fields"),
            ["entities/ada/entity.json: 1"]
        );
        assert!(
            stdout.contains("The settings in the facet.json of 'source'"),
            "{stdout}"
        );
    }

    const MUNOZ: &str = r#"{"id":"munoz","type":"Person","name":"Muñoz","description":"plays the cello","segments":["a"]}"#;
    const PLAIN: &str = r#"{"id":"munoz","type":"Person","name":"Munoz","description":"runs the bakery","segments":["b"]}"#;
    const RENAMED: &str = r#"{"id":"munoz","type":"Person","name":"Jorge Muñoz","description":"runs the bakery","segments":["b"]}"#;
    const QUINCY: &str = r#"{"id":"quincy","type":"Person","name":"Quincy","description":"a neighbor","segments":["c"]}"#;

    /// What one file holds after a merge, and how many records the preview said
    /// it would drop from it.
    fn merged_lines(file: &Path, destination: &[&str], source: &[&str]) -> (Vec<String>, usize) {
        let journal = TempJournal::new();
        let facets = journal.path().join("facets");
        for (facet, lines) in [("destination", destination), ("source", source)] {
            let path = facets.join(facet).join(file);
            fs::create_dir_all(path.parent().expect("folder")).expect("folder");
            fs::write(path, lines.join("\n") + "\n").expect("rows");
        }
        let Outcome::LocalSuccess { stdout, .. } =
            facet_merge_preview_in_journal(journal.path(), "source", "destination")
        else {
            panic!("dry run succeeds");
        };
        let listed = listed_after(&stdout, "Records that would be dropped");
        let dropped = listed.first().map_or(0, |line| {
            line.strip_prefix(&format!("{}: ", file.display()))
                .expect("this file")
                .parse()
                .expect("a count")
        });
        assert!(matches!(
            facet_merge_in_journal(journal.path(), "source", "destination", false),
            Outcome::LocalSuccess { .. }
        ));
        let text = fs::read_to_string(facets.join("destination").join(file)).expect("merged");
        (text.lines().map(str::to_owned).collect(), dropped)
    }

    fn day_of(folder: &str) -> PathBuf {
        Path::new(folder).join("20261002.jsonl")
    }

    #[test]
    fn facet_merge_saves_the_experiences_it_moved_as_the_destinations() {
        let journal = TempJournal::new();
        let facets = journal.path().join("facets");
        for (facet, id, segment) in [
            ("source", "walk_180000_300", "180000_300"),
            ("destination", "lunch_120000_300", "120000_300"),
        ] {
            let day = facets.join(facet).join("activities/20260304.jsonl");
            fs::create_dir_all(day.parent().expect("folder")).expect("folder");
            fs::write(
                day,
                serde_json::json!({"id":id,"stream":"watch","activity":"social","segments":[segment]})
                    .to_string()
                    + "\n",
            )
            .expect("activity");
            solstone_core_facets::create_owner_experience(
                journal.path(),
                facet,
                vec![solstone_core_facets::ActivityRef {
                    day: "20260304".to_owned(),
                    stream: "watch".to_owned(),
                    id: id.to_owned(),
                    facet: None,
                }],
                Some(format!("From {facet}")),
                None,
                "owner:create",
                "2026-03-04T21:00:00Z",
            )
            .expect("experience");
        }
        let stored = |facet: &str| {
            fs::read_to_string(facets.join(facet).join("experiences/20260304.jsonl"))
                .expect("experiences")
        };
        let (moved, own) = (stored("source"), stored("destination"));
        assert!(matches!(
            facet_merge_preview_in_journal(journal.path(), "source", "destination"),
            Outcome::LocalSuccess { .. }
        ));
        assert_eq!(
            (stored("source"), stored("destination")),
            (moved.clone(), own.clone())
        );
        assert!(matches!(
            facet_merge_in_journal(journal.path(), "source", "destination", false),
            Outcome::LocalSuccess { .. }
        ));
        // Only whose it is changed, and only in the row that moved.
        let expected = moved
            .replace(
                "\"primary_facet\":\"source\"",
                "\"primary_facet\":\"destination\"",
            )
            .replace(
                "11111111-1111-4111-8111-111111111111",
                "22222222-2222-4222-8222-222222222222",
            );
        assert_ne!(expected, moved);
        assert_eq!(stored("destination"), own + &expected);

        // Another recording of the day is deleted, and takes neither with it.
        let cascade = solstone_core_facets::cascade_experiences_for_removed_segments(
            journal.path(),
            &[("20260304".into(), "watch".into(), "090000_300".into())],
            &[],
            &[],
            solstone_core_facets::CutBy::Trash("deleted"),
            &mut solstone_core_facets::ExperienceDays::default(),
            "2026-03-04T23:00:00Z",
        )
        .expect("cascade");
        assert!(cascade.changed_files.is_empty());
    }

    const SHARED_DAY: &str = "20260304";
    const WALK: &str = "walk_180000_300";
    const LUNCH: &str = "lunch_120000_300";

    fn act(facet: Option<&str>, id: &str) -> solstone_core_facets::ActivityRef {
        solstone_core_facets::ActivityRef {
            day: SHARED_DAY.to_owned(),
            stream: "watch".to_owned(),
            id: id.to_owned(),
            facet: facet.map(str::to_owned),
        }
    }

    fn day_file(root: &Path, facet: &str, folder: &str) -> PathBuf {
        let day = format!("{SHARED_DAY}.jsonl");
        root.join("facets").join(facet).join(folder).join(day)
    }

    fn sent(root: &Path) -> PathBuf {
        root.join("social").join("sent")
    }

    /// Two shared Experiences: one of the source's, and one of another facet's that holds
    /// an activity of the source's, which its share leaves out.
    fn seed_shares(root: &Path) {
        fs::create_dir_all(root.join("facets").join("other")).expect("other facet");
        fs::write(
            root.join("facets").join("other").join("facet.json"),
            br#"{"id":"33333333-3333-4333-8333-333333333333","title":"Other"}"#,
        )
        .expect("other declaration");
        for (facet, id, segment) in [
            ("source", WALK, "180000_300"),
            ("other", LUNCH, "120000_300"),
        ] {
            let day = day_file(root, facet, "activities");
            fs::create_dir_all(day.parent().expect("folder")).expect("folder");
            let row = serde_json::json!({
                "id": id, "stream": "watch", "activity": "social", "segments": [segment],
            });
            fs::write(day, format!("{row}\n")).expect("activity");
        }
        let create = |facet: &str, activities| {
            solstone_core_facets::create_owner_experience(
                root,
                facet,
                activities,
                Some(format!("From {facet}")),
                None,
                "owner:create",
                "2026-03-04T21:00:00Z",
            )
            .expect("experience")
            .id
        };
        let moved = create("source", vec![act(None, WALK)]);
        let across = create("other", vec![act(None, LUNCH), act(Some("source"), WALK)]);
        let share = |facet: &str, id: &str, left_out: &[solstone_core_facets::ActivityRef]| {
            serde_json::json!({
                "link_id": "friend",
                "address": {"facet": facet, "anchor_day": SHARED_DAY, "exp_id": id},
                "mask": {"activities": left_out},
                "unlisted": [],
                "kept_by_a_newer_version": true,
            })
        };
        fs::create_dir_all(sent(root)).expect("sharing");
        let shares = serde_json::json!([
            share("source", &moved, &[]),
            share("other", &across, &[act(Some("source"), WALK)]),
            share(
                "elsewhere",
                "exp_none",
                &[act(Some("nowhere"), "nap_090000_300")]
            ),
        ]);
        fs::write(
            sent(root).join("experience-shares.json"),
            shares.to_string(),
        )
        .expect("shares");
        let older = |facet: &str, id: &str| {
            serde_json::json!({
                "space": "at:space",
                "activity": {"facet": facet, "day": SHARED_DAY, "id": id},
            })
        };
        let shares = serde_json::json!({"shares": [older("source", WALK), older("other", LUNCH)]});
        fs::write(sent(root).join("shares.json"), shares.to_string()).expect("older shares");
    }

    fn sent_file(root: &Path, name: &str) -> serde_json::Value {
        let bytes = fs::read(sent(root).join(name)).expect("share record");
        serde_json::from_slice(&bytes).expect("share record is JSON")
    }

    #[test]
    fn facet_merge_keeps_what_is_shared_and_what_was_left_out_of_it() {
        let journal = TempJournal::new();
        let root = journal.path();
        seed_shares(root);
        let shares = sent_file(root, "experience-shares.json");
        let older = sent_file(root, "shares.json");

        let outcome = facet_merge_in_journal(root, "source", "destination", false);

        assert!(
            matches!(outcome, Outcome::LocalSuccess { .. }),
            "{outcome:?}"
        );
        let mut expected = shares;
        expected[0]["address"]["facet"] = "destination".into();
        expected[1]["mask"]["activities"][0]["facet"] = "destination".into();
        assert_eq!(sent_file(root, "experience-shares.json"), expected);
        let mut expected = older;
        expected["shares"][0]["activity"]["facet"] = "destination".into();
        assert_eq!(sent_file(root, "shares.json"), expected);
        // The other facet's Experience names it the way its share leaves it out.
        let across = solstone_core_facets::load_experiences(root, "other", SHARED_DAY, true)
            .expect("experiences");
        assert_eq!(
            across[0].activities,
            [act(None, LUNCH), act(Some("destination"), WALK)]
        );
    }

    #[test]
    fn facet_merge_refuses_when_what_is_shared_cant_be_read() {
        for unreadable in [
            Path::new("social")
                .join("sent")
                .join("experience-shares.json"),
            Path::new("social").join("sent").join("shares.json"),
            day_file(Path::new(""), "source", "activities"),
        ] {
            let journal = TempJournal::new();
            let root = journal.path();
            seed_shares(root);
            fs::write(root.join(&unreadable), [0xff, 0xfe, 0x00, 0xff]).expect("damage");
            let before = without_locks(tree_bytes(root));

            let outcome = facet_merge_in_journal(root, "source", "destination", false);

            let case = unreadable.display();
            assert!(
                matches!(outcome, Outcome::LocalFailure { .. }),
                "{case}: {outcome:?}"
            );
            assert_eq!(without_locks(tree_bytes(root)), before, "{case}");
        }
    }

    #[test]
    fn facet_merge_that_fails_after_the_shares_moved_puts_them_back() {
        let journal = TempJournal::new();
        let root = journal.path();
        seed_shares(root);
        // The action log is written after the shares, and can't be.
        let log = root.join("config").join("actions");
        let _ = fs::remove_dir_all(&log);
        fs::write(log, b"block action log").expect("action log conflict");
        let before = without_locks(tree_bytes(root));

        let outcome = facet_merge_in_journal(root, "source", "destination", false);

        assert!(
            matches!(outcome, Outcome::LocalFailure { .. }),
            "{outcome:?}"
        );
        assert_eq!(without_locks(tree_bytes(root)), before);
    }

    #[test]
    fn facet_merge_makes_no_sharing_folder() {
        let journal = TempJournal::new();
        assert!(matches!(
            facet_merge_in_journal(journal.path(), "source", "destination", false),
            Outcome::LocalSuccess { .. }
        ));
        assert!(!journal.path().join("social").exists());
    }

    #[cfg(unix)]
    #[test]
    fn facet_merge_says_which_experience_day_it_couldnt_save_and_stays_done() {
        use std::os::unix::fs::PermissionsExt as _;
        let journal = TempJournal::new();
        let root = journal.path();
        seed_shares(root);
        let day = day_file(root, "other", "experiences");
        let folder = day.parent().expect("folder");
        let set = |mode| fs::set_permissions(folder, fs::Permissions::from_mode(mode)).unwrap();
        set(0o500);
        if fs::write(folder.join("probe"), b"").is_ok() {
            // Root writes anywhere.
            set(0o700);
            return;
        }

        let outcome = facet_merge_in_journal(root, "source", "destination", false);

        set(0o700);
        let Outcome::LocalFailure { stdout, stderr, .. } = outcome else {
            panic!("the day that couldn't be saved is reported");
        };
        assert!(!stdout.is_empty());
        assert!(stderr.contains("experiences"), "{stderr}");
        assert!(!root.join("facets").join("source").exists());
        assert!(merge_leftovers(root).is_empty());
        assert_eq!(
            sent_file(root, "experience-shares.json")[0]["address"]["facet"],
            "destination"
        );
        assert!(queued(root).contains(&"@scan-full".to_owned()));
    }

    fn queued(root: &Path) -> Vec<String> {
        let queue = solstone_core_indexer_store::todo::inspect(root).expect("queue");
        queue.keys.into_iter().collect()
    }

    #[test]
    fn facet_merge_brings_search_up_to_date_when_its_tidying_failed() {
        let journal = TempJournal::new();
        let root = journal.path();
        for facet in ["source", "destination"] {
            let file = root.join("facets").join(facet).join("collision.md");
            fs::write(file, facet).expect("collision");
        }
        fs::write(root.join(solstone_core_trash::TRASH_DIR), b"in the way").expect("no trash");

        let outcome = facet_merge_in_journal(root, "source", "destination", false);

        assert!(
            matches!(outcome, Outcome::LocalFailure { .. }),
            "{outcome:?}"
        );
        assert!(!root.join("facets").join("source").exists());
        let queued = queued(root);
        for key in ["@scan-full", "@reclassify", "facets/destination/entities"] {
            assert!(queued.contains(&key.to_owned()), "{key}: {queued:?}");
        }
    }

    #[test]
    fn facet_merge_keeps_every_detected_name_when_two_share_an_id() {
        for (destination, source) in [
            (&[MUNOZ, PLAIN][..], &[QUINCY][..]),
            (&[QUINCY], &[MUNOZ, PLAIN]),
            (&[MUNOZ, QUINCY], &[PLAIN]),
            (&[PLAIN], &[QUINCY, MUNOZ]),
            (&[RENAMED], &[PLAIN]),
            (&[PLAIN], &[RENAMED]),
            // One the destination has word for word is no conflict with the other name.
            (&[MUNOZ, PLAIN], &[PLAIN]),
        ] {
            let mut expected = destination.to_vec();
            expected.extend(source.iter().filter(|row| !destination.contains(row)));
            assert_eq!(
                merged_lines(&day_of("entities"), destination, source),
                (expected.iter().map(ToString::to_string).collect(), 0),
            );
        }
    }

    #[test]
    fn facet_merge_keeps_the_destinations_detection_of_one_written_name() {
        let again = r#"{"id":"munoz","type":"Person","name":" MUÑOZ ","description":"moved away"}"#;
        assert_eq!(
            merged_lines(&day_of("entities"), &[PLAIN, MUNOZ], &[again]),
            (vec![PLAIN.to_owned(), MUNOZ.to_owned()], 1),
        );
        assert_eq!(
            merged_lines(&day_of("entities"), &[again], &[MUNOZ, PLAIN]),
            (vec![again.to_owned(), PLAIN.to_owned()], 1),
        );
    }

    #[test]
    fn facet_merge_keeps_one_of_a_detection_that_arrives_twice() {
        let (lines, _) = merged_lines(&day_of("entities"), &[MUNOZ], &[QUINCY, QUINCY, PLAIN]);
        assert_eq!(lines.iter().filter(|line| *line == QUINCY).count(), 1);
    }

    #[test]
    fn facet_merge_keeps_a_friend_and_a_city_of_one_name() {
        // Rows as the store writes them.
        let stored = |kind: &str| {
            let journal = TempJournal::new();
            solstone_core_facets::upsert_detection_segment(
                journal.path(),
                "work",
                "20261002",
                &format!("20261002/{kind}/090000_300"),
                &[solstone_core_facets::DetectedEntityInput {
                    entity_type: kind.to_owned(),
                    name: "Austin".to_owned(),
                    description: format!("a {kind}"),
                }],
            )
            .expect("row");
            let day = journal.path().join("facets/work").join(day_of("entities"));
            fs::read_to_string(day).expect("day").trim().to_owned()
        };
        let (friend, city, firm) = (stored("Person"), stored("Place"), stored("Company"));
        let (friend, city, firm) = (friend.as_str(), city.as_str(), firm.as_str());
        for (destination, source) in [
            (&[friend][..], &[city][..]),
            (&[city], &[friend]),
            (&[], &[city, friend]),
            (&[friend, city], &[]),
            // The same two, in either order.
            (&[friend, city], &[city, friend]),
            (&[QUINCY], &[friend, city]),
        ] {
            let mut expected = destination.to_vec();
            expected.extend(source.iter().filter(|row| !destination.contains(row)));
            assert_eq!(
                merged_lines(&day_of("entities"), destination, source),
                (expected.iter().map(ToString::to_string).collect(), 0),
                "{destination:?} {source:?}"
            );
        }
        // A company and a place are one name's, so the destination's stays.
        for (destination, source, kept) in [
            (&[city][..], &[firm][..], &[city][..]),
            (&[firm], &[city], &[firm]),
            (&[friend, city], &[firm], &[friend, city]),
            // The firm's row is the city's, never the friend's, whichever comes first.
            (&[firm], &[friend, city], &[firm, friend]),
            (&[firm], &[city, friend], &[firm, friend]),
        ] {
            assert_eq!(
                merged_lines(&day_of("entities"), destination, source),
                (kept.iter().map(ToString::to_string).collect(), 1),
                "{destination:?} {source:?}"
            );
        }
    }

    #[test]
    fn facet_merge_drops_no_detection_for_a_row_that_isnt_one() {
        let refused = r#"{"id":"munoz","type":"AI","name":"Munoz"}"#;
        let nameless = r#"{"id":"munoz","type":"Person","name":" "}"#;
        for other in [refused, nameless] {
            assert_eq!(
                merged_lines(&day_of("entities"), &[other], &[MUNOZ]),
                (vec![other.to_owned(), MUNOZ.to_owned()], 0),
            );
            // The other way round it goes, as a second row with its id always has.
            assert_eq!(
                merged_lines(&day_of("entities"), &[MUNOZ], &[other]),
                (vec![MUNOZ.to_owned()], 1),
            );
        }
        // Without an id to share, only the same line twice is one row.
        for (first, second) in [
            (
                r#"{"type":"Person","name":"Ada","description":"one"}"#,
                r#"{"type":"Person","name":"Ada","description":"two"}"#,
            ),
            (
                r#"{"id":"","type":"Person","name":"Ada","description":"one"}"#,
                r#"{"id":"","type":"Person","name":"Ada","description":"two"}"#,
            ),
            ("not json", "[1]"),
        ] {
            assert_eq!(
                merged_lines(&day_of("entities"), &[first], &[second, first]),
                (vec![first.to_owned(), second.to_owned()], 0),
            );
        }
    }

    #[test]
    fn facet_merge_still_keeps_one_row_for_an_id_in_every_other_file() {
        for file in [
            day_of("activities"),
            day_of("logs"),
            Path::new("entities").join("loose").join("20261002.jsonl"),
            Path::new("entities").join("notes.jsonl"),
        ] {
            assert_eq!(
                merged_lines(&file, &[MUNOZ, PLAIN], &[RENAMED, QUINCY]),
                (vec![MUNOZ.to_owned(), QUINCY.to_owned()], 2),
                "{}",
                file.display(),
            );
        }
    }

    #[test]
    fn facet_merge_dry_run_lists_the_same_collisions_the_merge_then_reports() {
        let journal = TempJournal::new();
        seed_lossy_merge(&journal);

        let Outcome::LocalSuccess {
            stdout: preview, ..
        } = facet_merge_preview_in_journal(journal.path(), "source", "destination")
        else {
            panic!("dry run succeeds");
        };
        let Outcome::LocalSuccess { stdout: merged, .. } =
            facet_merge_in_journal(journal.path(), "source", "destination", false)
        else {
            panic!("merge succeeds");
        };

        let previewed = listed_after(&preview, "Files both facets have that");
        assert!(!previewed.is_empty());
        assert_eq!(
            previewed,
            listed_after(&merged, "Both facets had these files.")
        );
    }

    #[test]
    fn facet_merge_retires_the_source_name_onto_the_destination() {
        let journal = TempJournal::new();
        let Outcome::LocalSuccess { .. } =
            facet_merge_in_journal(journal.path(), "source", "destination", true)
        else {
            panic!("merge succeeds");
        };
        let entry = solstone_core_facets::retired_facet_entry(journal.path(), "source")
            .expect("record readable")
            .expect("source retired");
        assert_eq!(entry.state, solstone_core_facets::RetiredFacetState::Merged);
        assert_eq!(
            entry.id.as_deref(),
            Some("11111111-1111-4111-8111-111111111111")
        );
        assert_eq!(
            entry.successor.as_deref(),
            Some("22222222-2222-4222-8222-222222222222")
        );
        assert!(matches!(
            solstone_core_facets::create_facet(
                journal.path(),
                "source",
                "Source",
                "",
                "",
                "",
                None
            ),
            Err(solstone_core_facets::FacetWriteError::NameRetired { .. })
        ));
    }

    fn write_link(journal: &TempJournal, facet: &str, folder: &str, link: &str, notes: &str) {
        let dir = journal
            .path()
            .join("facets")
            .join(facet)
            .join("entities")
            .join(folder);
        fs::create_dir_all(&dir).expect("link folder");
        if !link.is_empty() {
            fs::write(dir.join("entity.json"), link).expect("link");
        }
        fs::write(dir.join("observations.jsonl"), notes).expect("notes");
    }

    fn notes_in(journal: &TempJournal, facet: &str, folder: &str) -> Vec<serde_json::Value> {
        fs::read_to_string(
            journal
                .path()
                .join("facets")
                .join(facet)
                .join("entities")
                .join(folder)
                .join("observations.jsonl"),
        )
        .expect("notes")
        .lines()
        .map(|line| serde_json::from_str(line).expect("note"))
        .collect()
    }

    fn folders_in(journal: &TempJournal, facet: &str) -> Vec<String> {
        let mut folders: Vec<String> =
            fs::read_dir(journal.path().join("facets").join(facet).join("entities"))
                .expect("entities")
                .map(|entry| {
                    entry
                        .expect("entry")
                        .file_name()
                        .into_string()
                        .expect("name")
                })
                .collect();
        folders.sort();
        folders
    }

    fn unique_ids(notes: &[serde_json::Value]) -> bool {
        let ids: std::collections::BTreeSet<u64> = notes
            .iter()
            .map(|note| note["id"].as_u64().expect("id"))
            .collect();
        ids.len() == notes.len()
    }

    #[test]
    fn facet_merge_combines_one_entitys_links_into_one_folder_keeping_every_note() {
        let journal = TempJournal::new();
        write_link(
            &journal,
            "source",
            "ada",
            r#"{"entity_id":"ada","attached_at":"2026-01-01"}"#,
            "{\"id\":1,\"content\":\"from source\",\"observed_at\":1}\n",
        );
        write_link(
            &journal,
            "destination",
            "ada_lovelace",
            r#"{"entity_id":"ada","attached_at":"2026-02-01","detached":true}"#,
            "{\"id\":1,\"content\":\"from destination\",\"observed_at\":2}\n",
        );
        let Outcome::LocalSuccess { stdout, .. } =
            facet_merge_preview_in_journal(journal.path(), "source", "destination")
        else {
            panic!("dry run succeeds");
        };
        assert!(
            stdout.contains("\n\n1 entity is linked in both facets; it would end up with one link"),
            "{stdout}"
        );
        assert!(
            matches!(
                facet_merge_in_journal(journal.path(), "source", "destination", false),
                Outcome::LocalSuccess { .. }
            ),
            "merge succeeds"
        );
        assert_eq!(folders_in(&journal, "destination"), ["ada"]);
        let notes = notes_in(&journal, "destination", "ada");
        assert_eq!(notes.len(), 2);
        assert!(unique_ids(&notes));
        let link: serde_json::Value = serde_json::from_slice(
            &fs::read(
                journal
                    .path()
                    .join("facets/destination/entities/ada/entity.json"),
            )
            .expect("link"),
        )
        .expect("link json");
        assert_eq!(link["attached_at"], "2026-01-01");
        assert_eq!(link.get("detached"), None, "a link still in a facet wins");
    }

    #[test]
    fn facet_merge_keeps_notes_unlinked_when_a_folded_folder_is_reused() {
        for (fail_log, folder) in [(true, "old"), (false, "old"), (false, "OLD")] {
            let journal = TempJournal::new();
            let root = journal.path();
            write_link(
                &journal,
                "destination",
                "old",
                r#"{"entity_id":"ada"}"#,
                "{\"id\":1,\"content\":\"linked\",\"observed_at\":1}\n",
            );
            write_link(
                &journal,
                "source",
                "ada",
                r#"{"entity_id":"ada"}"#,
                "{\"id\":2,\"content\":\"also linked\",\"observed_at\":2}\n",
            );
            write_link(
                &journal,
                "source",
                folder,
                "",
                "{\"id\":3,\"content\":\"unlinked\",\"observed_at\":3}\n",
            );
            if fail_log {
                fs::write(root.join("config/actions"), b"block log").unwrap();
            }
            drop(hold_facet_trust_lock(root).unwrap());
            let alias = folder == "OLD"
                && root
                    .join("facets/destination/entities/OLD/entity.json")
                    .exists();
            let before = tree_bytes(root);
            let outcome = facet_merge_in_journal(root, "source", "destination", false);
            if fail_log || alias {
                assert!(matches!(outcome, Outcome::LocalFailure { .. }));
                assert_eq!(tree_bytes(root), before);
            } else {
                assert!(matches!(outcome, Outcome::LocalSuccess { .. }));
                assert!(
                    root.join("facets/destination/entities/ada/entity.json")
                        .is_file()
                );
                assert!(
                    !root
                        .join("facets/destination/entities/old/entity.json")
                        .exists()
                );
                assert_eq!(notes_in(&journal, "destination", "ada").len(), 2);
                let notes = notes_in(&journal, "destination", folder);
                assert_eq!(notes.len(), 1);
                assert_eq!(notes[0]["content"], "unlinked");
            }
        }
    }

    #[test]
    fn facet_merge_refuses_an_alias_of_the_entity_store() {
        let journal = TempJournal::new();
        let root = journal.path();
        let entities = root.join("facets/destination/Entities");
        fs::create_dir_all(entities.join("old")).unwrap();
        fs::write(entities.join("old/entity.json"), r#"{"entity_id":"ada"}"#).unwrap();
        write_link(&journal, "source", "ada", r#"{"entity_id":"ada"}"#, "");
        write_link(
            &journal,
            "source",
            "old",
            "",
            "{\"id\":1,\"content\":\"unlinked\",\"observed_at\":1}\n",
        );
        let alias = root.join("facets/destination/entities").exists();
        drop(hold_facet_trust_lock(root).unwrap());
        let before = tree_bytes(root);
        let outcome = facet_merge_in_journal(root, "source", "destination", false);
        if alias {
            assert!(matches!(outcome, Outcome::LocalFailure { .. }));
            assert_eq!(tree_bytes(root), before);
        } else {
            assert!(matches!(outcome, Outcome::LocalSuccess { .. }));
            assert_eq!(
                notes_in(&journal, "destination", "old")[0]["content"],
                "unlinked"
            );
        }
    }

    #[test]
    fn facet_merge_never_puts_one_entitys_notes_under_another() {
        let journal = TempJournal::new();
        write_link(
            &journal,
            "source",
            "bob",
            r#"{"entity_id":"robert"}"#,
            "{\"id\":1,\"content\":\"about robert\",\"observed_at\":1}\n",
        );
        write_link(
            &journal,
            "destination",
            "bob",
            r#"{"entity_id":"bob"}"#,
            "{\"id\":1,\"content\":\"about bob\",\"observed_at\":1}\n",
        );
        assert!(matches!(
            facet_merge_in_journal(journal.path(), "source", "destination", false),
            Outcome::LocalSuccess { .. }
        ));
        assert_eq!(folders_in(&journal, "destination"), ["bob", "robert"]);
        let bob = notes_in(&journal, "destination", "bob");
        assert_eq!(bob.len(), 1);
        assert_eq!(bob[0]["content"], "about bob");
        let robert = notes_in(&journal, "destination", "robert");
        assert_eq!(robert.len(), 1);
        assert_eq!(robert[0]["content"], "about robert");
    }

    #[test]
    fn facet_merge_gives_unlinked_notes_meeting_a_link_their_own_ids() {
        let journal = TempJournal::new();
        write_link(
            &journal,
            "source",
            "ada",
            "",
            "{\"id\":1,\"content\":\"unlinked note\",\"observed_at\":1}\n",
        );
        write_link(
            &journal,
            "destination",
            "ada",
            r#"{"entity_id":"ada"}"#,
            "{\"id\":1,\"content\":\"linked note\",\"observed_at\":2}\n",
        );
        assert!(matches!(
            facet_merge_in_journal(journal.path(), "source", "destination", false),
            Outcome::LocalSuccess { .. }
        ));
        let notes = notes_in(&journal, "destination", "ada");
        assert_eq!(notes.len(), 2);
        assert!(unique_ids(&notes), "{notes:?}");
    }

    #[test]
    fn facet_merge_dry_run_says_nothing_is_lost_when_nothing_is() {
        let journal = TempJournal::new();
        // A source with no settings of its own loses nothing.
        fs::remove_file(journal.path().join("facets/source/facet.json")).expect("no settings");

        let Outcome::LocalSuccess { stdout, .. } =
            facet_merge_preview_in_journal(journal.path(), "source", "destination")
        else {
            panic!("dry run succeeds");
        };
        assert!(stdout.ends_with("would lose:\nNothing.\n"), "{stdout}");
        assert!(journal.path().join("facets/source/source.txt").exists());
    }

    type RenameCheck = Box<dyn FnMut(&Path, &Path)>;
    thread_local! {
        pub(super) static AFTER_RENAME: std::cell::RefCell<Option<RenameCheck>> = const { std::cell::RefCell::new(None) };
    }

    #[test]
    fn facet_merge_never_unpublishes_the_destination_even_during_rollback() {
        use solstone_core_facets::hidden_names::{HiddenName, encode_hidden_names};
        let journal = TempJournal::new();
        let root = journal.path();
        let dest = root.join("facets/destination");
        let source = root.join("facets/source");
        let declaration = fs::read(dest.join("facet.json")).unwrap();
        for (dir, name) in [(&source, "Alice"), (&dest, "Bob")] {
            fs::write(
                dir.join("hidden-names.json"),
                encode_hidden_names(&[HiddenName {
                    name: name.into(),
                    hidden_at: "2026-11-01T00:00:00Z".into(),
                }]),
            )
            .unwrap();
        }
        // The destination link under "a" moves to "old" only after
        // the previous "old" link has moved to "ada".
        write_link(
            &journal,
            "destination",
            "a",
            r#"{"entity_id":"old","name":"Ghost Writer","detached":true,"detached_by":"hide"}"#,
            "",
        );
        fs::write(
            dest.join("entities/20261101.jsonl"),
            "{\"type\":\"Person\",\"name\":\"Ghost Writer\"}\n",
        )
        .unwrap();
        write_link(&journal, "destination", "old", r#"{"entity_id":"ada"}"#, "");
        write_link(&journal, "source", "ada", r#"{"entity_id":"ada"}"#, "");
        write_link(
            &journal,
            "source",
            "old",
            r#"{"entity_id":"old","name":"Ghost Writer","detached":true,"detached_by":"hide"}"#,
            "",
        );
        fs::write(
            source.join("entities/20261102.jsonl"),
            "{\"type\":\"Person\",\"name\":\"Alice\"}\n{\"type\":\"Person\",\"name\":\"Ghost Writer\"}\n{\"type\":\"Person\",\"name\":\"Dana\"}\n",
        )
        .unwrap();
        fs::write(root.join("config/actions"), b"block log").unwrap();
        drop(hold_facet_trust_lock(root).unwrap());
        let before = tree_bytes(root);
        let steps = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let seen = steps.clone();
        let path = root.to_owned();
        AFTER_RENAME.set(Some(Box::new(move |_, _| {
            let inventory = solstone_core_facets::observe_declared_facet_inventory(&path).unwrap();
            assert!(inventory.enabled.iter().any(|f| f == "destination"));
            assert_eq!(fs::read(dest.join("facet.json")).unwrap(), declaration);
            let recent = solstone_core_facets::load_detected_entities_recent_at(
                &path,
                "destination",
                7,
                "2026-11-03T12:00:00Z".parse().unwrap(),
            )
            .unwrap();
            let visible = recent
                .detected
                .iter()
                .map(|r| r["name"].as_str().unwrap())
                .collect::<Vec<_>>();
            let installed = dest.join("entities/20261102.jsonl").exists();
            assert_eq!(visible, if installed { vec!["Dana"] } else { vec![] });
            seen.borrow_mut().push((source.exists(), installed));
        })));
        let outcome = facet_merge_in_journal(root, "source", "destination", false);
        AFTER_RENAME.set(None);
        assert!(matches!(outcome, Outcome::LocalFailure { .. }));
        let steps = steps.borrow();
        assert!(steps.contains(&(true, true)) && steps.contains(&(false, true)));
        assert_eq!(steps.last(), Some(&(true, false)));
        assert_eq!(tree_bytes(root), before);
        assert!(merge_leftovers(root).is_empty());
    }

    #[test]
    fn facet_merge_rejects_the_same_directory_before_moving_it() {
        let journal = TempJournal::new();
        let root = journal.path();
        drop(hold_facet_trust_lock(root).unwrap());
        let before = tree_bytes(root);
        let name = if root.join("facets/Destination").exists() {
            "Destination"
        } else {
            "destination"
        };
        let outcome = facet_merge_in_journal(root, name, "destination", false);
        assert!(matches!(outcome, Outcome::LocalFailure { .. }));
        assert_eq!(tree_bytes(root), before);
        assert!(merge_leftovers(root).is_empty());
    }

    #[test]
    fn facet_merge_keeps_recovery_bytes_if_publication_and_undo_both_fail() {
        let journal = TempJournal::new();
        let root = journal.path();
        let dest = root.join("facets/destination");
        let stage = root.join("facets/.facet-merge-test.stage");
        let backup = root.join("facets/.facet-merge-test.dest");
        fs::create_dir(&backup).unwrap();
        super::copy_tree(&dest, &stage).unwrap();
        fs::write(stage.join("destination.txt"), b"replacement").unwrap();
        fs::write(stage.join("later"), b"new").unwrap();
        let mut changes = super::FacetPublication::default();
        changes.plan(&stage, &dest).unwrap();
        fs::remove_file(stage.join("later")).unwrap();
        assert!(
            changes
                .install(
                    &stage,
                    &dest,
                    &backup,
                    &super::FacetTreeMergeReport::default()
                )
                .is_err()
        );
        assert_eq!(
            fs::read(dest.join("destination.txt")).unwrap(),
            b"replacement"
        );
        fs::remove_file(dest.join("destination.txt")).unwrap();
        fs::create_dir(dest.join("destination.txt")).unwrap();
        assert!(changes.undo().is_err());
        assert!(dest.join("facet.json").is_file());
        assert_eq!(
            fs::read(backup.join("destination.txt")).unwrap(),
            b"destination"
        );
        let (_, unique) =
            solstone_core_facets::facet_trash::sort_merge_leftovers(root, merge_leftovers(root))
                .unwrap();
        assert_eq!(unique, [".facet-merge-test.dest"]);
    }

    #[test]
    fn facet_merge_action_log_failure_restores_trees_and_config_without_staging() {
        let journal = TempJournal::new();
        fs::write(journal.path().join("config/actions"), b"block action log")
            .expect("action log conflict");
        drop(hold_facet_trust_lock(journal.path()).expect("seed trust lock"));
        let before = tree_bytes(journal.path());

        let outcome = facet_merge_in_journal(journal.path(), "source", "destination", false);

        assert!(matches!(outcome, Outcome::LocalFailure { .. }));
        assert_eq!(tree_bytes(journal.path()), before);
        let leftovers = fs::read_dir(journal.path().join("facets"))
            .expect("facet directory")
            .map(|entry| {
                entry
                    .expect("facet entry")
                    .file_name()
                    .into_string()
                    .expect("utf8")
            })
            .filter(|name| name.starts_with(".facet-merge-"))
            .collect::<Vec<_>>();
        assert!(
            leftovers.is_empty(),
            "staging artifacts remain: {leftovers:?}"
        );
    }

    fn merge_items(root: &Path) -> Vec<solstone_core_trash::Item> {
        solstone_core_trash::list(root)
            .expect("trash")
            .into_iter()
            .filter(|item| item.unit == solstone_core_removals::Unit::FacetFile)
            .collect()
    }

    fn recover_drops(root: &Path, id: &str) {
        let index = solstone_core_indexer_store::RetentionIndex::new(root);
        let drops = solstone_core_facets::facet_trash::FacetDrops::new(&index);
        solstone_core_trash::attach(
            root,
            &[&drops],
            id,
            solstone_core_removals::Action::Recover,
            solstone_core_removals::Surface::Cli,
        )
        .expect("recover");
    }

    fn merge_leftovers(root: &Path) -> Vec<String> {
        fs::read_dir(root.join("facets"))
            .expect("facets")
            .flatten()
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .filter(|name| name.starts_with(".facet-merge-"))
            .collect()
    }

    fn doctor(root: &Path, fix: bool) -> String {
        match super::facet_doctor_all(root, fix, false, false) {
            Outcome::LocalSuccess { stdout, .. } | Outcome::LocalFailure { stdout, .. } => stdout,
            _ => panic!("doctor answers"),
        }
    }

    #[test]
    fn a_merges_dropped_files_wait_in_the_trash_and_come_back_over_the_destinations() {
        let journal = TempJournal::new();
        let root = journal.path();
        fs::write(root.join("facets/source/collision.md"), b"source").expect("source copy");
        fs::write(root.join("facets/destination/collision.md"), b"destination")
            .expect("destination copy");

        let outcome = facet_merge_in_journal(root, "source", "destination", false);
        assert!(matches!(outcome, Outcome::LocalSuccess { .. }));
        assert!(merge_leftovers(root).is_empty());
        let items = merge_items(root);
        assert_eq!(items.len(), 1);
        let untouched = fs::read(root.join("facets/destination/destination.txt")).expect("kept");

        recover_drops(root, &items[0].id);
        assert_eq!(
            fs::read(root.join("facets/destination/collision.md")).expect("recovered"),
            b"source"
        );
        assert_eq!(
            fs::read(root.join("facets/destination/destination.txt")).expect("kept"),
            untouched
        );
        assert!(merge_leftovers(root).is_empty());
        let mut events: Vec<_> = solstone_core_removals::history(root, 20)
            .expect("history")
            .entries
            .into_iter()
            .map(|entry| (entry.event, entry.unit))
            .collect();
        // Entries written in the same moment come back in no promised order.
        events.sort_by_key(|event| format!("{event:?}"));
        use solstone_core_removals::{Event, Unit};
        let mut expected = vec![
            (Event::Trashed, Unit::FacetFile),
            (Event::Erased, Unit::FacetFile),
            (Event::Recovered, Unit::FacetFile),
        ];
        expected.sort_by_key(|event| format!("{event:?}"));
        assert_eq!(events, expected);
    }

    fn hidden_names(root: &Path, facet: &str) -> Vec<(String, String)> {
        match solstone_core_facets::hidden_names::read_hidden_names(root, facet) {
            solstone_core_facets::hidden_names::HiddenNames::Present(names) => names
                .into_iter()
                .map(|entry| (entry.name, entry.hidden_at))
                .collect(),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn facet_merge_unions_hidden_names_and_queues_the_destinations_detections() {
        let journal = TempJournal::new();
        let root = journal.path();
        // Written directly, so the only hint queued is the merge's own.
        use solstone_core_facets::hidden_names::{HiddenName, encode_hidden_names};
        let entry = |name: &str, at: &str| HiddenName {
            name: name.to_owned(),
            hidden_at: at.to_owned(),
        };
        fs::write(
            root.join("facets/source/hidden-names.json"),
            encode_hidden_names(&[
                entry("Bob Smith", "2026-11-02T00:00:00Z"),
                entry("Alice", "2026-11-03T00:00:00Z"),
            ]),
        )
        .expect("source hides");
        fs::write(
            root.join("facets/destination/hidden-names.json"),
            encode_hidden_names(&[entry("bob smith", "2026-11-01T00:00:00Z")]),
        )
        .expect("destination hides");
        let outcome = facet_merge_in_journal(root, "source", "destination", false);
        assert!(
            matches!(outcome, Outcome::LocalSuccess { .. }),
            "{outcome:?}"
        );
        assert_eq!(
            hidden_names(root, "destination"),
            vec![
                ("bob smith".to_owned(), "2026-11-01T00:00:00Z".to_owned()),
                ("Alice".to_owned(), "2026-11-03T00:00:00Z".to_owned()),
            ]
        );
        assert!(
            solstone_core_indexer_store::todo::inspect(root)
                .expect("queue")
                .keys
                .contains(&"facets/destination/entities".to_owned())
        );
        // Combined, not a collision: nothing of it waits in the trash.
        assert!(solstone_core_trash::list(root).expect("trash").is_empty());
    }

    #[test]
    fn facet_merge_refuses_when_either_facets_hidden_names_are_damaged() {
        for damaged in ["source", "destination"] {
            let journal = TempJournal::new();
            let root = journal.path();
            solstone_core_facets::hide_detected_name_at(
                root,
                "source",
                "Alice",
                "2026-11-03T00:00:00Z",
            )
            .expect("hide");
            fs::write(
                root.join(format!("facets/{damaged}/hidden-names.json")),
                b"{",
            )
            .expect("damage");
            let before = tree_bytes(&root.join("facets"));
            let outcome = facet_merge_in_journal(root, "source", "destination", false);
            assert!(
                matches!(outcome, Outcome::LocalFailure { .. }),
                "{damaged}: {outcome:?}"
            );
            assert_eq!(tree_bytes(&root.join("facets")), before, "{damaged}");
        }
    }

    #[test]
    fn a_merge_with_nothing_in_common_puts_nothing_in_the_trash() {
        let journal = TempJournal::new();
        let outcome = facet_merge_in_journal(journal.path(), "source", "destination", false);
        assert!(matches!(outcome, Outcome::LocalSuccess { .. }));
        assert!(
            solstone_core_trash::list(journal.path())
                .expect("trash")
                .is_empty()
        );
        assert!(merge_leftovers(journal.path()).is_empty());
    }

    #[test]
    fn a_leftover_source_goes_to_the_trash_whole_and_comes_back_as_it_was() {
        let journal = TempJournal::new();
        let root = journal.path();
        fs::write(
            root.join("facets/source/rows.jsonl"),
            b"{\"id\":\"a\",\"v\":1}\n",
        )
        .expect("source rows");
        fs::write(
            root.join("facets/destination/rows.jsonl"),
            b"{\"id\":\"b\",\"v\":2}\n",
        )
        .expect("destination rows");
        assert!(matches!(
            facet_merge_in_journal(root, "source", "destination", false),
            Outcome::LocalSuccess { .. }
        ));
        let merged = fs::read(root.join("facets/destination/rows.jsonl")).expect("merged");
        // A merge that stopped before its scratch went leaves the source.
        let leftover = root.join("facets/.facet-merge-x1.source");
        fs::create_dir_all(&leftover).expect("leftover");
        fs::write(leftover.join("rows.jsonl"), b"{\"id\":\"a\",\"v\":1}\n").expect("rows");
        fs::write(
            leftover.join("facet.json"),
            br#"{"id":"11111111-1111-4111-8111-111111111111"}"#,
        )
        .expect("declaration");
        let before = tree_bytes(&leftover);

        let report = doctor(root, false);
        assert!(!report.contains("safe to delete"), "{report}");
        assert!(report.contains(".facet-merge-x1.source"), "{report}");
        doctor(root, true);
        assert!(merge_leftovers(root).is_empty());
        let items = merge_items(root);
        assert_eq!(items.len(), 1);

        recover_drops(root, &items[0].id);
        assert_eq!(tree_bytes(&leftover), before);
        assert_eq!(
            fs::read(root.join("facets/destination/rows.jsonl")).expect("merged"),
            merged
        );
    }

    #[test]
    fn dropped_files_in_the_trash_and_a_leftover_source_are_two_items() {
        let journal = TempJournal::new();
        let root = journal.path();
        fs::write(root.join("facets/source/collision.md"), b"source").expect("source copy");
        fs::write(root.join("facets/destination/collision.md"), b"destination")
            .expect("destination copy");
        assert!(matches!(
            facet_merge_in_journal(root, "source", "destination", false),
            Outcome::LocalSuccess { .. }
        ));
        fs::create_dir_all(root.join("facets/.facet-merge-x2.source")).expect("leftover");
        fs::write(
            root.join("facets/.facet-merge-x2.source/source.txt"),
            b"source",
        )
        .expect("leftover file");
        doctor(root, true);
        assert_eq!(merge_items(root).len(), 2);
        assert!(merge_leftovers(root).is_empty());
    }

    #[test]
    fn a_leftover_copy_no_live_facet_holds_is_never_called_safe_to_delete() {
        let journal = TempJournal::new();
        let root = journal.path();
        // A copy of the live destination, and the only copy of a facet gone
        // since.
        let copy = root.join("facets/.facet-merge-x3.dest");
        fs::create_dir_all(&copy).expect("copy");
        fs::copy(
            root.join("facets/destination/facet.json"),
            copy.join("facet.json"),
        )
        .expect("copy declaration");
        let only = root.join("facets/.facet-merge-x4.dest");
        fs::create_dir_all(&only).expect("only copy");
        fs::write(
            only.join("facet.json"),
            br#"{"id":"33333333-3333-4333-8333-333333333333","title":"Gone"}"#,
        )
        .expect("only declaration");
        fs::write(only.join("notes.md"), b"only here").expect("only file");

        let report = doctor(root, false);
        let line = |name: &str| {
            report
                .lines()
                .find(|line| line.contains(name))
                .unwrap_or_default()
                .to_owned()
        };
        assert!(
            line(".facet-merge-x3.dest").contains("safe to delete"),
            "{report}"
        );
        assert!(!line(".facet-merge-x4.dest").is_empty(), "{report}");
        assert!(
            !line(".facet-merge-x4.dest").contains("safe to delete"),
            "{report}"
        );

        doctor(root, true);
        assert!(copy.is_dir(), "a copy is left for the owner");
        assert!(!only.exists());
        let items = merge_items(root);
        assert_eq!(items.len(), 1);
        recover_drops(root, &items[0].id);
        assert_eq!(fs::read(only.join("notes.md")).expect("back"), b"only here");
    }
}

#[cfg(all(test, not(target_os = "ios")))]
mod indexer_status_tests {
    use std::fs;
    use std::path::{Path, PathBuf};

    use solstone_core_indexer_store::{scan::scan_journal, todo};
    use solstone_core_system_health::{IndexFailure, IndexHealth, evaluate_index_health};

    use super::indexer_status_report;
    use crate::test_support::reserve_temp_path;

    struct TempJournal(PathBuf);

    impl TempJournal {
        fn new() -> Self {
            Self(reserve_temp_path(
                "solstone-core-journal-cli-indexer-status",
            ))
        }
    }

    impl Drop for TempJournal {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// The command's JSON and human reports, each checked against Health's value.
    fn assert_reports_agree_with_health(journal: &Path) -> IndexHealth {
        let health = evaluate_index_health(journal, jiff::Timestamp::now());
        let json: serde_json::Value =
            serde_json::from_str(&indexer_status_report(journal, true).unwrap()).unwrap();
        // How long the oldest entry has waited is read from the clock, so two
        // readings agree on whether there is one, not on the millisecond.
        let mut reported = json["health"].clone();
        let mut expected = serde_json::to_value(&health).unwrap();
        for value in [&mut reported, &mut expected] {
            let age = value["oldest_queued_age_ms"].take();
            value["oldest_queued_age_ms"] = serde_json::json!(age.is_u64());
        }
        assert_eq!(reported, expected);

        let human = indexer_status_report(journal, false).unwrap();
        assert!(
            human.starts_with(&format!(
                "status: {} ({})\n",
                health.state.as_str(),
                health.text
            )),
            "{human}"
        );
        assert!(
            human.contains(&format!(
                "queued: {}\nremovals still waiting: {}\n",
                health.queued, health.failed_deletions
            )),
            "{human}"
        );
        let at_ms = health.last_finished_check_at_ms.expect("a finished check");
        assert!(
            human.contains(&format!(
                "last search check: at {}, indexed {}, removed {}\n",
                solstone_core_time::utc_minute_display(at_ms),
                health.check_indexed,
                health.check_removed
            )),
            "{human}"
        );
        let finished = json["last_scan"]["finished_at_ms"].as_i64().unwrap();
        assert!(!human.contains(&finished.to_string()), "{human}");
        let finished = solstone_core_time::utc_minute_display(finished);
        assert!(human.contains(&format!("at {finished}")), "{human}");
        health
    }

    fn with_a_finished_check(journal: &Path) {
        let source = journal.join("chronicle/20260717/talents/note.md");
        fs::create_dir_all(source.parent().unwrap()).unwrap();
        fs::write(&source, "# Note\n\nsome words").unwrap();
        scan_journal(journal, false).unwrap();
    }

    #[test]
    fn status_reports_the_queue_and_last_check_health_reads() {
        let journal = TempJournal::new();
        with_a_finished_check(&journal.0);
        todo::enqueue_path(&journal.0, Path::new("20260717/talents/note.md")).unwrap();

        let health = assert_reports_agree_with_health(&journal.0);

        assert_eq!(health.queued, 1);
        assert_eq!(health.failure, None);
    }

    #[test]
    fn status_reports_a_failed_deletion_the_way_health_does() {
        let journal = TempJournal::new();
        with_a_finished_check(&journal.0);
        todo::enqueue_path(&journal.0, Path::new("20260101/talents/gone.md")).unwrap();
        let entry_path = fs::read_dir(journal.0.join("indexer/todo"))
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        let mut entry: todo::Entry =
            serde_json::from_slice(&fs::read(&entry_path).unwrap()).unwrap();
        entry.attempts = 3;
        entry.not_before_ms = u64::MAX;
        fs::write(entry_path, serde_json::to_vec(&entry).unwrap()).unwrap();

        let health = assert_reports_agree_with_health(&journal.0);

        assert_eq!(health.failed_deletions, 1);
        assert_eq!(health.failure, Some(IndexFailure::FailedDeletions));
        assert!(
            indexer_status_report(&journal.0, false)
                .unwrap()
                .contains("failure: failed_deletions\n")
        );
    }
}

#[cfg(test)]
mod orphan_facet_tests {
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    use super::{adopt_orphan_facet, facet_doctor_orphans, orphan_facets};

    static NEXT_TEMP_DIR: AtomicU64 = AtomicU64::new(0);

    struct TempJournal(PathBuf);

    impl TempJournal {
        fn new() -> Self {
            let sequence = NEXT_TEMP_DIR.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "solstone-core-journal-cli-orphan-facets-{}-{sequence}",
                std::process::id()
            ));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for TempJournal {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn an_orphan_is_adopted_through_the_facets_store_and_a_linked_declaration_is_unsafe() {
        let journal = TempJournal::new();
        let logs = journal.0.join("facets/work/logs/20260801.jsonl");
        fs::create_dir_all(logs.parent().unwrap()).unwrap();
        fs::write(logs, b"{\"message\":\"kept\"}\n").unwrap();
        assert_eq!(orphan_facets(&journal.0).unwrap(), vec!["work"]);

        assert_eq!(adopt_orphan_facet(&journal.0, "work", "t1").unwrap(), None);
        assert!(matches!(
            solstone_core_facets::observe_facet_destination(&journal.0, "work").unwrap(),
            solstone_core_facets::DestinationObservation::Ready { .. }
        ));
        assert_eq!(orphan_facets(&journal.0).unwrap(), Vec::<String>::new());
        // Adopting again is refused by the store, not written over.
        assert!(adopt_orphan_facet(&journal.0, "work", "t2").is_err());

        // A heal record that can't be written leaves the facet registered and
        // says so.
        let notes = journal.0.join("facets/notes/logs/20260801.jsonl");
        fs::create_dir_all(notes.parent().unwrap()).unwrap();
        fs::write(notes, b"{\"message\":\"kept\"}\n").unwrap();
        fs::remove_file(journal.0.join("logs/facet-heals.jsonl")).unwrap();
        fs::create_dir_all(journal.0.join("logs/facet-heals.jsonl")).unwrap();
        let record_failure = adopt_orphan_facet(&journal.0, "notes", "t3")
            .unwrap()
            .expect("the heal record could not be written");
        assert!(
            record_failure.contains("registered notes"),
            "{record_failure}"
        );
        assert!(matches!(
            solstone_core_facets::observe_facet_destination(&journal.0, "notes").unwrap(),
            solstone_core_facets::DestinationObservation::Ready { .. }
        ));

        #[cfg(unix)]
        {
            let other = journal.0.join("facets/other/news/20260801.md");
            fs::create_dir_all(other.parent().unwrap()).unwrap();
            fs::write(other, b"kept").unwrap();
            std::os::unix::fs::symlink(
                journal.0.join("facets/work/facet.json"),
                journal.0.join("facets/other/facet.json"),
            )
            .unwrap();
            let error = orphan_facets(&journal.0).unwrap_err();
            assert!(
                error.contains("unsafe facet declaration for other"),
                "{error}"
            );
        }
    }

    /// Search never read a folder that wasn't a facet.
    #[test]
    fn an_adopted_folder_is_read_into_search() {
        for (merge, content) in [(false, "news"), (true, "news"), (false, "experiences")] {
            let journal = TempJournal::new();
            let folder = journal.0.join("facets").join("work").join(content);
            fs::create_dir_all(&folder).unwrap();
            fs::write(folder.join("20260801.jsonl"), b"{\"id\":\"exp_a\"}\n").unwrap();
            assert_eq!(
                orphan_facets(&journal.0).unwrap(),
                vec!["work"],
                "{content}"
            );

            let outcome = facet_doctor_orphans(&journal.0, true, merge, &Default::default());

            assert!(
                matches!(outcome, crate::Outcome::LocalSuccess { .. }),
                "{outcome:?}"
            );
            assert_eq!(orphan_facets(&journal.0).unwrap(), Vec::<String>::new());
            let queue = solstone_core_indexer_todo::inspect(&journal.0).unwrap();
            for key in ["@scan-full", "@reclassify"] {
                assert!(queue.keys.contains(&key.to_owned()), "{merge}: {key}");
            }
        }
    }

    #[test]
    fn a_deleted_entry_holds_no_orphan_back_and_a_merged_one_does() {
        let journal = TempJournal::new();
        for name in ["old", "gone"] {
            let notes = journal.0.join(format!("facets/{name}/news/20260801.md"));
            fs::create_dir_all(notes.parent().unwrap()).unwrap();
            fs::write(notes, b"kept").unwrap();
        }
        fs::write(
            journal.0.join("facets/retired.json"),
            br#"{"names":{"old":{"state":"deleted","id":null},"gone":{"state":"merged","id":null,"successor":"22222222-2222-4222-8222-222222222222"}}}"#,
        )
        .unwrap();
        let (orphans, retired) = super::adoptable_orphan_facets(&journal.0).unwrap();
        assert_eq!(orphans, vec!["old"]);
        assert_eq!(retired, vec!["gone"]);
    }

    #[test]
    fn retired_facet_content_alone_is_not_repaired_into_metadata() {
        let journal = TempJournal::new();
        let retired = journal.0.join("facets/retired/todos/20260801.jsonl");
        fs::create_dir_all(retired.parent().unwrap()).unwrap();
        fs::write(&retired, b"{\"text\":\"leave it alone\"}\n").unwrap();

        assert_eq!(orphan_facets(&journal.0).unwrap(), Vec::<String>::new());
        assert!(!journal.0.join("facets/retired/facet.json").exists());

        let active = journal.0.join("facets/active/logs/20260801.jsonl");
        fs::create_dir_all(active.parent().unwrap()).unwrap();
        fs::write(active, b"{\"message\":\"still supported\"}\n").unwrap();
        assert_eq!(orphan_facets(&journal.0).unwrap(), vec!["active"]);
    }
}

/// Orphan folders that may be registered, and those under a name merged or
/// renamed into another facet, which never are. A deleted facet's name
/// doesn't hold one back.
fn adoptable_orphan_facets(journal: &Path) -> Result<(Vec<String>, Vec<String>), String> {
    let retired = solstone_core_facets::read_retired_facets(journal)
        .entries_for_write()
        .map_err(|e| facet_copy::write(&e))?;
    let (retired_orphans, orphans) = orphan_facets(journal)?
        .into_iter()
        .partition(|slug| retired.get(slug).is_some_and(|entry| entry.redirects()));
    Ok((orphans, retired_orphans))
}

fn orphan_facets(journal: &Path) -> Result<Vec<String>, String> {
    let facets = journal.join("facets");
    let entries = match fs::read_dir(&facets) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error.to_string()),
    };
    let mut orphans = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|error| error.to_string())?;
        let kind = entry.file_type().map_err(|error| error.to_string())?;
        if !kind.is_dir() {
            continue;
        }
        let Some(slug) = entry.file_name().to_str().map(str::to_owned) else {
            return Err(cli_copy::render_for(
                crate::terminal_language(),
                "journal.cli.journal.facet.name.encoding",
                &[],
            ));
        };
        if !safe_component(&slug) {
            continue;
        }
        match solstone_core_facets::facet_declaration_entry(journal, &slug)
            .map_err(|error| facet_copy::store(&error))?
        {
            Some(DirEntryKind::File) => continue,
            Some(_) => {
                return Err(cli_copy::display_for(
                    crate::terminal_language(),
                    "journal.cli.journal.facet.name.unsafe",
                    [("slug", &(slug))],
                ));
            }
            None => {}
        }
        for content in ["entities", "activities", "experiences", "news", "logs"] {
            if contains_content(&entry.path().join(content))? {
                orphans.push(slug.to_owned());
                break;
            }
        }
    }
    orphans.sort();
    Ok(orphans)
}

fn contains_content(path: &Path) -> Result<bool, String> {
    let entries = match fs::read_dir(path) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(error.to_string()),
    };
    for entry in entries {
        let entry = entry.map_err(|error| error.to_string())?;
        let kind = entry.file_type().map_err(|error| error.to_string())?;
        if kind.is_dir() {
            if contains_content(&entry.path())? {
                return Ok(true);
            }
        } else if kind.is_file() {
            let name = entry.file_name();
            if name != OsStr::new(".gitkeep") && !name.to_string_lossy().ends_with(".lock") {
                return Ok(true);
            }
        } else {
            return Err(cli_copy::display_for(
                crate::terminal_language(),
                "journal.cli.journal.facet.content.unsafe",
                [("path", &(entry.path().display()))],
            ));
        }
    }
    Ok(false)
}

#[cfg(not(target_os = "ios"))]
fn copy_tree(source: &Path, destination: &Path) -> Result<Vec<PathBuf>, String> {
    let mut copied_regular_files = Vec::new();
    copy_tree_into(
        source,
        destination,
        Path::new(""),
        &mut copied_regular_files,
    )?;
    copied_regular_files.sort();
    Ok(copied_regular_files)
}

#[cfg(not(target_os = "ios"))]
fn copy_tree_into(
    source: &Path,
    destination: &Path,
    relative: &Path,
    copied_regular_files: &mut Vec<PathBuf>,
) -> Result<(), String> {
    create_private_dir(destination).map_err(|error| error.to_string())?;
    let mut entries = fs::read_dir(source)
        .map_err(|error| error.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| error.to_string())?;
    entries.sort_by_key(fs::DirEntry::file_name);
    for entry in entries {
        let name = entry.file_name();
        let kind = entry.file_type().map_err(|error| error.to_string())?;
        let target = destination.join(&name);
        let child_relative = relative.join(&name);
        if kind.is_dir() {
            copy_tree_into(
                &entry.path(),
                &target,
                &child_relative,
                copied_regular_files,
            )?;
        } else if kind.is_file() {
            let bytes = fs::read(entry.path()).map_err(|error| error.to_string())?;
            write_bytes_exclusive(&target, &bytes, AtomicWriteOptions { mode: Some(0o600) })
                .map_err(|error| facet_copy::publication(&error))?;
            copied_regular_files.push(child_relative);
        } else {
            return Err(cli_copy::display_for(
                crate::terminal_language(),
                "journal.cli.journal.facet.entry.unsafe",
                [("path", &(entry.path().display()))],
            ));
        }
    }
    Ok(())
}

#[cfg(not(target_os = "ios"))]
#[derive(Default)]
struct FacetTreeMergeReport {
    copied_regular_files: Vec<PathBuf>,
    regular_file_collisions: Vec<PathBuf>,
    /// Per `.jsonl` file: records dropped because a different record with the
    /// same id is kept (the first one, reading the destination first).
    jsonl_records_dropped: Vec<(PathBuf, usize)>,
    /// Per `entity.json`: fields both copies set to different values. The
    /// destination's value is kept.
    entity_fields_superseded: Vec<(PathBuf, usize)>,
    /// Entity links that joined the destination's link to the same entity.
    links_combined: usize,
    // Preserve fold order. A later link can reuse an earlier link’s path.
    folded_folders: Vec<String>,
    /// Notes those links brought, and how many took a fresh id.
    link_notes_added: usize,
    link_notes_renumbered: usize,
}

#[cfg(not(target_os = "ios"))]
fn merge_tree(source: &Path, destination: &Path) -> Result<FacetTreeMergeReport, String> {
    let mut report = FacetTreeMergeReport::default();
    merge_tree_into(source, destination, Path::new(""), &mut report)?;
    report.copied_regular_files.sort();
    report.regular_file_collisions.sort();
    report.jsonl_records_dropped.sort();
    report.entity_fields_superseded.sort();
    Ok(report)
}

#[cfg(not(target_os = "ios"))]
fn merge_tree_into(
    source: &Path,
    destination: &Path,
    relative: &Path,
    report: &mut FacetTreeMergeReport,
) -> Result<(), String> {
    let mut entries = fs::read_dir(source)
        .map_err(|error| error.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| error.to_string())?;
    entries.sort_by_key(fs::DirEntry::file_name);
    for entry in entries {
        // The facet's own settings record lives only at its root. Its hidden
        // names are combined by the facets store, not copied as a file.
        if relative.as_os_str().is_empty()
            && (entry.file_name() == OsStr::new("facet.json")
                || entry.file_name()
                    == OsStr::new(solstone_core_facets::hidden_names::HIDDEN_NAMES_FILE))
        {
            continue;
        }
        let name = entry.file_name();
        let target = destination.join(&name);
        let child_relative = relative.join(&name);
        // Entity links merge by the entity they link, not by folder name.
        if relative.as_os_str().is_empty()
            && name == OsStr::new("entities")
            && entry
                .file_type()
                .map_err(|error| error.to_string())?
                .is_dir()
            && matches!(
                existing_path_kind(&target)?,
                Some(ExistingPathKind::Directory)
            )
        {
            merge_entity_links(source, destination, report)?;
            continue;
        }
        merge_tree_entry(&entry, &target, &child_relative, report)?;
    }
    Ok(())
}

#[cfg(not(target_os = "ios"))]
fn merge_tree_entry(
    entry: &fs::DirEntry,
    target: &Path,
    child_relative: &Path,
    report: &mut FacetTreeMergeReport,
) -> Result<(), String> {
    let kind = entry.file_type().map_err(|error| error.to_string())?;
    let child_relative = child_relative.to_path_buf();
    if kind.is_dir() {
        match existing_path_kind(target)? {
            Some(ExistingPathKind::Directory) => {
                merge_tree_into(&entry.path(), target, &child_relative, report)?;
            }
            None => {
                let copied = copy_tree(&entry.path(), target)?;
                report
                    .copied_regular_files
                    .extend(copied.into_iter().map(|path| child_relative.join(path)));
            }
            Some(_) => {
                return Err(cli_copy::display_for(
                    crate::terminal_language(),
                    "journal.cli.journal.facet.entry.unsafe",
                    [("path", &(target.display()))],
                ));
            }
        }
    } else if kind.is_file() {
        match existing_path_kind(target)? {
            None => {
                let bytes = fs::read(entry.path()).map_err(|error| error.to_string())?;
                write_bytes_exclusive(target, &bytes, AtomicWriteOptions { mode: Some(0o600) })
                    .map_err(|error| facet_copy::publication(&error))?;
                report.copied_regular_files.push(child_relative);
            }
            Some(ExistingPathKind::RegularFile)
                if entry.path().extension() == Some(OsStr::new("jsonl")) =>
            {
                let dropped =
                    merge_jsonl(target, &entry.path(), is_detection_day(&child_relative))?;
                if dropped > 0 {
                    report.jsonl_records_dropped.push((child_relative, dropped));
                }
            }
            Some(ExistingPathKind::RegularFile)
                if entry.file_name() == OsStr::new("entity.json") =>
            {
                let superseded = merge_json_object(target, &entry.path())?;
                if superseded > 0 {
                    report
                        .entity_fields_superseded
                        .push((child_relative, superseded));
                }
            }
            Some(ExistingPathKind::RegularFile) => {
                report.regular_file_collisions.push(child_relative);
            }
            Some(_) => {
                return Err(cli_copy::display_for(
                    crate::terminal_language(),
                    "journal.cli.journal.facet.entry.unsafe",
                    [("path", &(target.display()))],
                ));
            }
        }
    } else {
        return Err(cli_copy::display_for(
            crate::terminal_language(),
            "journal.cli.journal.facet.entry.unsafe",
            [("path", &(entry.path().display()))],
        ));
    }
    Ok(())
}

#[cfg(not(target_os = "ios"))]
/// Merge a facet's `entities/` into the staged destination's. Each entity
/// link joins the destination's link to the same entity, in the folder named
/// by its id, keeping every note. Notes under a name no link claims join a
/// link folder of that name the same way, and otherwise overlay as any other
/// files do.
fn merge_entity_links(
    source: &Path,
    destination: &Path,
    report: &mut FacetTreeMergeReport,
) -> Result<(), String> {
    use solstone_core_facets::facet_links::{FolderState, LinkDirs, LinkFieldPolicy};
    let incoming = LinkDirs::at(source, "entities");
    let staged = LinkDirs::at(destination, "entities");
    let mut entries = fs::read_dir(source.join("entities"))
        .map_err(|error| error.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| error.to_string())?;
    entries.sort_by_key(fs::DirEntry::file_name);
    // Links first, so notes under an unlinked name meet the link they belong
    // with however the folder names sort.
    let mut rest = Vec::new();
    let mut brought = std::collections::BTreeSet::new();
    for entry in entries {
        let is_dir = entry
            .file_type()
            .map_err(|error| error.to_string())?
            .is_dir();
        let name = entry.file_name();
        let link = match name.to_str() {
            Some(dir) if is_dir => match incoming.state(dir).map_err(|e| facet_copy::link(&e))? {
                // A link whose id can't name a folder overlays as it always has.
                FolderState::Link(link)
                    if solstone_core_facets::facet_links::is_folder_name(&link.entity_id) =>
                {
                    Some((dir.to_owned(), link))
                }
                _ => None,
            },
            _ => None,
        };
        let Some((dir, link)) = link else {
            rest.push(entry);
            continue;
        };
        // Joined a link the destination already had, not one this merge
        // brought in a moment ago.
        let joined = !brought.contains(&link.entity_id)
            && staged
                .find(&link.entity_id)
                .map_err(|e| facet_copy::link(&e))?
                .is_some();
        brought.insert(link.entity_id.clone());
        let mut touched = Vec::new();
        let (into, rows) = staged
            .take_in(
                &link.entity_id,
                &incoming,
                &dir,
                LinkFieldPolicy::Merge,
                &mut |folder| {
                    touched.push(folder.to_owned());
                    Ok(())
                },
            )
            .map_err(|e| facet_copy::link(&e))?;
        // A later entry can reuse a removed name for unrelated notes.
        // Remember the fold while that distinction is still observable.
        for folder in touched {
            if existing_path_kind(&destination.join(&folder))?.is_none() {
                report.folded_folders.push(folder);
            }
        }
        if joined {
            report.links_combined += 1;
        }
        if rows.fields_kept > 0 {
            report
                .entity_fields_superseded
                .push((PathBuf::from(staged.link_rel(&into)), rows.fields_kept));
        }
        report.link_notes_added += rows.added;
        report.link_notes_renumbered += rows.renumbered;
    }
    for entry in rest {
        let name = entry.file_name();
        let target = destination.join("entities").join(&name);
        let child_relative = Path::new("entities").join(&name);
        if entry
            .file_type()
            .map_err(|error| error.to_string())?
            .is_dir()
            && let Some(dir) = name.to_str()
            && incoming.state(dir).map_err(|e| facet_copy::link(&e))? == FolderState::Orphan
            && matches!(
                staged.state(dir).map_err(|e| facet_copy::link(&e))?,
                FolderState::Link(_)
            )
        {
            let rows = staged
                .fold_into(
                    &incoming,
                    dir,
                    dir,
                    LinkFieldPolicy::TargetWins,
                    &mut |_| Ok(()),
                )
                .map_err(|e| facet_copy::link(&e))?;
            report.link_notes_added += rows.added;
            report.link_notes_renumbered += rows.renumbered;
            continue;
        }
        merge_tree_entry(&entry, &target, &child_relative, report)?;
    }
    Ok(())
}

/// Whether a facet's file holds one day's detections: `entities/<YYYYMMDD>.jsonl`.
#[cfg(not(target_os = "ios"))]
fn is_detection_day(relative: &Path) -> bool {
    relative.parent() == Some(Path::new("entities"))
        && relative
            .file_stem()
            .and_then(OsStr::to_str)
            .is_some_and(solstone_core_journal_io::is_day_key)
}

#[cfg(not(target_os = "ios"))]
/// Returns how many records were dropped for a different record with the
/// same id. Identical duplicates lose nothing and are not counted. In a day of
/// `detections` two names can share an id, and one never drops the other;
/// neither do a person and a place of one name, or two rows of one file.
fn merge_jsonl(destination: &Path, source: &Path, detections: bool) -> Result<usize, String> {
    let destination_text = fs::read_to_string(destination).map_err(|error| error.to_string())?;
    let source_text = fs::read_to_string(source).map_err(|error| error.to_string())?;
    struct Line<'a> {
        text: &'a str,
        id: Option<String>,
        /// The row, when it's a detection with an id.
        detection: Option<Value>,
    }
    fn read(text: &str, detections: bool) -> Vec<Line<'_>> {
        text.lines()
            .filter(|text| !text.trim().is_empty())
            .map(|text| {
                let row = serde_json::from_str::<Value>(text).ok();
                let id = row
                    .as_ref()
                    .and_then(|row| row.get("id")?.as_str())
                    .filter(|id| !id.is_empty())
                    .map(str::to_owned);
                let detection = row.filter(|row| {
                    detections
                        && id.is_some()
                        && solstone_core_facets::detected_written_name(row).is_some()
                });
                Line {
                    text,
                    id,
                    detection,
                }
            })
            .collect()
    }
    let mut here = read(&destination_text, detections);
    let mut written = BTreeSet::new();
    here.retain(|line| line.detection.is_none() || written.insert(line.text));
    let mut arriving = read(&source_text, detections);
    let mut written = BTreeSet::new();
    arriving.retain(|line| line.detection.is_none() || written.insert(line.text));
    let (rows, row_lines): (Vec<_>, Vec<_>) = here
        .iter()
        .filter_map(|line| Some((line.detection.as_ref()?, line.text)))
        .unzip();
    let new_rows: Vec<_> = arriving
        .iter()
        .filter_map(|line| line.detection.as_ref())
        .collect();
    let mut row_of = solstone_core_facets::same_detected_rows(&rows, &new_rows).into_iter();
    let mut first_of_id: BTreeMap<&str, &str> = BTreeMap::new();
    let mut seen_lines = BTreeSet::new();
    let mut lines = Vec::new();
    let mut dropped = 0;
    let both = here
        .iter()
        .map(|line| (false, line))
        .chain(arriving.iter().map(|line| (true, line)));
    for (arrived, line) in both {
        let kept = match (&line.id, &line.detection) {
            (Some(_), Some(_)) if arrived => row_of.next().flatten().map(|row| row_lines[row]),
            (Some(_), Some(_)) => None,
            (Some(id), None) => first_of_id.get(id.as_str()).copied(),
            (None, _) => (!seen_lines.insert(line.text)).then_some(line.text),
        };
        if let Some(kept) = kept {
            dropped += usize::from(kept != line.text);
            continue;
        }
        if let Some(id) = &line.id {
            first_of_id.entry(id).or_insert(line.text);
        }
        lines.push(line.text);
    }
    let mut merged = lines.join("\n");
    if !merged.is_empty() {
        merged.push('\n');
    }
    atomic_replace(
        destination,
        merged.as_bytes(),
        AtomicWriteOptions { mode: Some(0o600) },
    )
    .map_err(|error| facet_copy::publication(&error))?;
    Ok(dropped)
}

#[cfg(not(target_os = "ios"))]
/// Returns how many source fields lost to a different destination value.
fn merge_json_object(destination: &Path, source: &Path) -> Result<usize, String> {
    let source_value: Value =
        serde_json::from_slice(&fs::read(source).map_err(|error| error.to_string())?)
            .map_err(|error| error.to_string())?;
    let destination_value: Value =
        serde_json::from_slice(&fs::read(destination).map_err(|error| error.to_string())?)
            .map_err(|error| error.to_string())?;
    let mut merged = match source_value {
        Value::Object(map) => map,
        _ => {
            return Err(cli_copy::display_for(
                crate::terminal_language(),
                "journal.cli.journal.facet.json.object",
                [("path", &(source.display()))],
            ));
        }
    };
    let Value::Object(destination_map) = destination_value else {
        return Err(cli_copy::display_for(
            crate::terminal_language(),
            "journal.cli.journal.facet.json.object",
            [("path", &(destination.display()))],
        ));
    };
    let superseded = destination_map
        .iter()
        .filter(|(key, value)| merged.get(*key).is_some_and(|source| source != *value))
        .count();
    merged.extend(destination_map);
    let mut bytes =
        serde_json::to_vec_pretty(&Value::Object(merged)).map_err(|error| error.to_string())?;
    bytes.push(b'\n');
    atomic_replace(
        destination,
        &bytes,
        AtomicWriteOptions { mode: Some(0o600) },
    )
    .map_err(|error| facet_copy::publication(&error))?;
    Ok(superseded)
}

fn default_export_path(locale: &str, journal: &Path, exported_at: &str) -> Result<PathBuf, String> {
    let parent = journal.parent().ok_or_else(|| {
        solstone_core_cli_copy::render_for(locale, "journal.cli.journal.archive.root.parent", &[])
    })?;
    let name = journal.file_name().ok_or_else(|| {
        solstone_core_cli_copy::render_for(locale, "journal.cli.journal.archive.root.name", &[])
    })?;
    let mut exports_name = name.to_os_string();
    exports_name.push(".exports");
    let exports = parent.join(exports_name);
    match fs::symlink_metadata(&exports) {
        Ok(metadata) if metadata.file_type().is_dir() => {
            #[cfg(unix)]
            fs::set_permissions(&exports, fs::Permissions::from_mode(0o700))
                .map_err(|error| error.to_string())?;
        }
        Ok(_) => {
            return Err(solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.journal.archive.exports.unsafe",
                [("path", &(exports.display()))],
            ));
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            create_private_dir(&exports).map_err(|error| error.to_string())?;
        }
        Err(error) => return Err(error.to_string()),
    }
    let filename = exported_at.replace(['-', ':'], "");
    Ok(exports.join(format!("{filename}.zip")))
}

fn reject_export_tree_output(
    locale: &str,
    journal: &Path,
    output: &Path,
    cwd: &Path,
) -> Result<(), String> {
    let absolute = if output.is_absolute() {
        output.to_owned()
    } else {
        cwd.join(output)
    };
    let parent = absolute.parent().ok_or_else(|| {
        solstone_core_cli_copy::render_for(locale, "journal.cli.journal.archive.output.parent", &[])
    })?;
    let canonical_parent = fs::canonicalize(parent).map_err(|error| error.to_string())?;
    for family in ["chronicle", "entities", "facets", "imports"] {
        let root = journal.join(family);
        if let Ok(root) = fs::canonicalize(root)
            && canonical_parent.starts_with(root)
        {
            return Err(solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.journal.archive.output.tree",
                [("family", &(family))],
            ));
        }
    }
    Ok(())
}

fn title_case_slug(slug: &str) -> String {
    slug.split(['-', '_'])
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn safe_component(value: &str) -> bool {
    let bytes = value.as_bytes();
    !bytes.is_empty()
        && bytes[0].is_ascii_alphanumeric()
        && bytes
            .iter()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
        && !matches!(value, "." | "..")
}

fn valid_day(value: &str) -> bool {
    solstone_core_time::parse_day(value).is_some()
}

fn journal_root(token: &str) -> Result<PathBuf, Outcome> {
    journal_root_for(token, solstone_core_cli_copy::terminal_locale())
}

fn journal_root_for(token: &str, requested: Option<&str>) -> Result<PathBuf, Outcome> {
    let locale = requested.unwrap_or(solstone_core_cli_copy::ENGLISH);
    let resolved = resolve_current_journal()
        .map_err(|error| failure_for(token, &error.local_message(locale), EXIT_IO, requested))?;
    let canonical = fs::canonicalize(&resolved.path)
        .map_err(|error| failure_for(token, &error.to_string(), EXIT_IO, requested))?;
    require_real_directory_for(&canonical, locale)
        .map_err(|error| failure_for(token, &error, EXIT_IO, requested))?;
    Ok(canonical)
}

#[cfg(not(target_os = "ios"))]
fn require_real_directory(path: &Path) -> Result<(), String> {
    require_real_directory_for(path, crate::terminal_language())
}

fn require_real_directory_for(path: &Path, locale: &str) -> Result<(), String> {
    let metadata = fs::symlink_metadata(path).map_err(|error| error.to_string())?;
    if metadata.file_type().is_dir() {
        Ok(())
    } else {
        Err(solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.journal.local.directory",
            [("path", &(path.display()))],
        ))
    }
}

#[cfg(not(target_os = "ios"))]
fn require_missing(path: &Path) -> Result<(), String> {
    match fs::symlink_metadata(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Ok(_) => Err(cli_copy::display_for(
            crate::terminal_language(),
            "journal.cli.journal.facet.transaction.exists",
            [("path", &(path.display()))],
        )),
        Err(error) => Err(error.to_string()),
    }
}

#[cfg(not(target_os = "ios"))]
fn create_private_dir_exclusive(path: &Path) -> io::Result<()> {
    #[cfg(unix)]
    let mut builder = DirBuilder::new();
    #[cfg(not(unix))]
    let builder = DirBuilder::new();
    #[cfg(unix)]
    builder.mode(0o700);
    builder.create(path)?;
    #[cfg(unix)]
    fs::set_permissions(path, fs::Permissions::from_mode(0o700))?;
    Ok(())
}

fn create_private_dir(path: &Path) -> io::Result<()> {
    let mut builder = DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    builder.mode(0o700);
    builder.create(path)?;
    #[cfg(unix)]
    fs::set_permissions(path, fs::Permissions::from_mode(0o700))?;
    Ok(())
}

fn transaction_id() -> String {
    format!(
        "{}-{}",
        std::process::id(),
        i64::try_from(jiff::Timestamp::now().as_nanosecond()).unwrap_or_default()
    )
}

fn target_exit(error: &solstone_core_journal_archive::ExplicitTargetError) -> u8 {
    use solstone_core_journal_archive::ExplicitTargetError;
    match error {
        ExplicitTargetError::InvalidTarget { .. } | ExplicitTargetError::UnsafeTarget { .. } => {
            EXIT_DATA
        }
        ExplicitTargetError::Collision { .. } => EXIT_FAILED,
        ExplicitTargetError::TargetIo { .. } | ExplicitTargetError::TargetChanged { .. } => EXIT_IO,
    }
}

fn support_line(locale: &str) -> String {
    let line = "journal.cli.backup.step.support";
    format!(
        "{}\n",
        solstone_core_cli_copy::render_for(locale, line, &[])
    )
}

/// An export that stopped, with what to do under its error.
fn with_way_out(locale: &str, mut stopped: Outcome) -> Outcome {
    if let Outcome::LocalFailure { stderr, .. } = &mut stopped {
        let again = "journal.cli.journal.archive.stopped.try.again";
        stderr.push_str(&solstone_core_cli_copy::render_for(locale, again, &[]));
        stderr.push('\n');
        stderr.push_str(&support_line(locale));
    }
    stopped
}

fn archive_error(source: &impl std::fmt::Display, detail: String) -> Outcome {
    // The original exit code also depends on verbatim paths in the source diagnostic.
    let message = source.to_string();
    let exit = if message.contains("unsafe") || message.contains("invalid archive") {
        EXIT_DATA
    } else {
        EXIT_IO
    };
    failure("archive export", &detail, exit)
}

#[cfg(not(target_os = "ios"))]
fn archive_merge_preview(
    locale: &str,
    source: &Path,
    journal: &Path,
    json_output: bool,
) -> Outcome {
    let plan = match plan_journal_archive(source) {
        Ok(plan) => plan,
        Err(error) => return archive_merge_json(locale, Err(error), source, true, json_output),
    };
    match preview_size(source, journal) {
        Ok(size) => archive_merge_plan(locale, &plan, source, size.skipped, json_output),
        Err(error) => archive_merge_json(locale, Err(error), source, true, json_output),
    }
}

#[cfg(not(target_os = "ios"))]
fn archive_merge_plan(
    locale: &str,
    plan: &ArchivePlan,
    source: &Path,
    skipped: usize,
    json_output: bool,
) -> Outcome {
    if !json_output {
        return success(format!(
            "{}\n",
            solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.journal.archive.preview",
                [("days", &(plan.days.join(", "))), ("skipped", &(skipped))]
            )
        ));
    }
    emit_merge_json(
        locale,
        true,
        "ok",
        source,
        true,
        Some(&plan.days),
        0,
        skipped,
        0,
        None,
        None,
        "not-requested",
        json_output,
        EXIT_FAILED,
    )
}

#[cfg(not(target_os = "ios"))]
fn archive_merge_json(
    locale: &str,
    result: Result<ArchiveMergeResult, ImportSourcesError>,
    source: &Path,
    dry_run: bool,
    json_output: bool,
) -> Outcome {
    match result {
        Ok(outcome) => {
            let committed = outcome.merge_summary.segments_copied
                + outcome.merge_summary.imports_copied
                + outcome.merge_summary.entities_created
                + outcome.merge_summary.entities_merged
                + outcome.merge_summary.facets_created
                + outcome.merge_summary.facets_merged;
            let skipped = outcome.merge_summary.segments_skipped
                + outcome.merge_summary.entities_skipped
                + outcome.merge_summary.imports_skipped;
            let failed = outcome.merge_summary.segments_errored;
            let ok = matches!(
                outcome.retry_disposition,
                RetryDisposition::Applied | RetryDisposition::IdempotentNoop
            );
            let code = match &outcome.reindex_status {
                ReindexStatus::NotAccepted { .. } => "index-rebuild-failed",
                _ if outcome.retry_disposition == RetryDisposition::Incomplete => "incomplete",
                _ => "ok",
            };
            let index_rebuild = match &outcome.reindex_status {
                ReindexStatus::Accepted => "queued",
                ReindexStatus::NotAccepted { .. } => "failed",
                ReindexStatus::NotRequested => "not-requested",
            };
            emit_merge_json(
                locale,
                ok,
                code,
                source,
                dry_run,
                None,
                committed,
                skipped,
                failed,
                Some(&outcome.decision_log_path),
                Some(&outcome.staging_path),
                index_rebuild,
                json_output,
                EXIT_FAILED,
            )
        }
        Err(error) => {
            let (code, exit) = match &error {
                ImportSourcesError::MergePublishFailed { .. } => {
                    ("merge-publish-failed", EXIT_FAILED)
                }
                ImportSourcesError::LockBusy { .. } => ("lock-busy", EXIT_IO),
                ImportSourcesError::ArchiveUnsafeEntry { .. }
                | ImportSourcesError::ArchiveInvalid { .. }
                | ImportSourcesError::ArchiveEntryEncrypted { .. } => ("merge-failed", EXIT_DATA),
                _ => ("merge-failed", EXIT_IO),
            };
            if json_output {
                emit_merge_json(
                    locale,
                    false,
                    code,
                    source,
                    dry_run,
                    None,
                    0,
                    0,
                    0,
                    None,
                    None,
                    "not-requested",
                    true,
                    exit,
                )
            } else {
                failure("archive merge", &error.terminal_message(locale), exit)
            }
        }
    }
}

#[cfg(not(target_os = "ios"))]
#[allow(clippy::too_many_arguments)] // JSON line keys are independently specified by the local-ops census.
fn emit_merge_json(
    locale: &str,
    ok: bool,
    code: &str,
    source: &Path,
    dry_run: bool,
    days: Option<&[String]>,
    committed: usize,
    skipped: usize,
    failed: usize,
    decision_log: Option<&Path>,
    staging_dir: Option<&Path>,
    index_rebuild: &str,
    json_output: bool,
    exit: u8,
) -> Outcome {
    if json_output {
        let line = json!({
            "ok": ok,
            "code": code,
            "source": source.display().to_string(),
            "dry_run": dry_run,
            "days": days,
            "committed": committed,
            "skipped": skipped,
            "failed": failed,
            "decision_log": decision_log.map(|path| path.display().to_string()),
            "staging_dir": staging_dir.map(|path| path.display().to_string()),
            "index_rebuild": index_rebuild,
            "summary": {"committed": committed, "skipped": skipped, "failed": failed}
        })
        .to_string()
            + "\n";
        if ok {
            return success(line);
        }
        return Outcome::LocalFailure {
            stdout: String::new(),
            stderr: line,
            exit,
        };
    }
    if ok {
        success(format!(
            "{}\n",
            solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.journal.archive.summary",
                [
                    ("committed", &(committed)),
                    ("skipped", &(skipped)),
                    ("failed", &(failed))
                ]
            )
        ))
    } else {
        failure(
            "archive merge",
            &solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.journal.archive.incomplete",
                [
                    ("committed", &(committed)),
                    ("skipped", &(skipped)),
                    ("failed", &(failed)),
                ],
            ),
            exit,
        )
    }
}

fn success(stdout: String) -> Outcome {
    Outcome::LocalSuccess {
        stdout,
        stderr: String::new(),
    }
}

fn usage(token: &str, message: &str) -> Outcome {
    usage_for(token, message, solstone_core_cli_copy::terminal_locale())
}

fn usage_for(token: &str, message: &str, requested: Option<&str>) -> Outcome {
    failure_for(token, message, EXIT_USAGE, requested)
}

fn failure(token: &str, message: &str, exit: u8) -> Outcome {
    failure_for(
        token,
        message,
        exit,
        solstone_core_cli_copy::terminal_locale(),
    )
}

fn failure_for(token: &str, message: &str, exit: u8, requested: Option<&str>) -> Outcome {
    Outcome::LocalFailure {
        stdout: String::new(),
        stderr: format!(
            "{}\n",
            solstone_core_cli_copy::display_for(
                requested.unwrap_or(solstone_core_cli_copy::ENGLISH),
                "journal.cli.journal.local.failure",
                [("token", &(token)), ("message", &(message))]
            )
        ),
        exit,
    }
}

#[cfg(all(test, not(target_os = "ios")))]
mod archive_merge_source_kind_tests {
    use super::*;

    #[test]
    fn missing_source_names_the_absent_path() {
        let path = PathBuf::from("/no/such/solstone-archive-source.zip");
        let error = regular_archive_file(solstone_core_cli_copy::ENGLISH, &path).unwrap_err();
        assert!(error.contains("SOURCE does not exist"), "{error}");
        assert!(error.contains("solstone-archive-source.zip"), "{error}");
        assert!(!error.contains("must be a regular file"), "{error}");
    }

    #[test]
    fn directory_source_names_a_regular_file_requirement() {
        let dir = std::env::temp_dir().join(format!(
            "solstone-archive-merge-src-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("time")
                .as_nanos()
        ));
        fs::create_dir(&dir).unwrap();
        let error = regular_archive_file(solstone_core_cli_copy::ENGLISH, &dir).unwrap_err();
        let _ = fs::remove_dir(&dir);
        assert_eq!(error, "SOURCE must be a regular file");
    }
}

#[cfg(all(test, feature = "full-tests"))]
#[cfg(not(target_os = "ios"))]
mod tests {
    use super::*;
    use solstone_core_facets::hold_facet_trust_lock;
    use std::sync::atomic::{AtomicU64, Ordering};

    static TEST_COUNTER: AtomicU64 = AtomicU64::new(0);

    #[test]
    fn archive_dry_run_counts_skipped_segments_instead_of_payload_files() {
        let (source, _) = make_test_journal();
        let base = source.parent().unwrap();
        let target = base.join("target");
        fs::create_dir(&target).unwrap();
        let segment = "chronicle/20260811/120000_60";
        fs::create_dir_all(source.join(segment)).unwrap();
        for name in ["first.txt", "second.txt"] {
            fs::write(source.join(segment).join(name), b"original").unwrap();
        }
        let archive = base.join("archive.zip");
        let archive_source = ArchiveSource::open(&source).unwrap();
        let output = acquire_explicit_output_target(&ExplicitArchiveOutputRequest::new(
            archive.clone(),
            base.to_path_buf(),
        ))
        .unwrap();
        solstone_core_journal_archive::publish_archive(
            &output,
            &EncodeArchiveRequest {
                source: &archive_source,
                solstone_version: env!("CARGO_PKG_VERSION"),
                exported_at: "2026-08-11T12:00:00Z",
                day_window: None,
            },
        )
        .unwrap();

        let assert_preview = |skipped: usize| {
            let Outcome::LocalSuccess { stdout, .. } =
                archive_merge_preview(solstone_core_cli_copy::ENGLISH, &archive, &target, true)
            else {
                panic!("archive preview failed")
            };
            let result: Value = serde_json::from_str(&stdout).unwrap();
            assert_eq!(result["dry_run"], true);
            assert_eq!(result["committed"], 0);
            assert_eq!(result["skipped"], skipped);
            assert_eq!(result["days"], json!(["20260811"]));
        };
        assert_preview(0);
        assert!(fs::read_dir(&target).unwrap().next().is_none());
        let options = ArchiveMergeOptions {
            working_root: base.join("merge-work"),
            ..Default::default()
        };
        merge_journal_archive(&archive, &target, &options, None).unwrap();
        let lock = target.join(segment).join("first.txt.lock");
        fs::write(&lock, b"retained lock").unwrap();
        assert_preview(1);
        for name in ["first.txt", "second.txt"] {
            assert_eq!(
                fs::read(target.join(segment).join(name)).unwrap(),
                b"original"
            );
        }
        assert_eq!(fs::read(lock).unwrap(), b"retained lock");
        assert!(!target.join("chronicle/20260811/120000_61").exists());
        drop(output);
        drop(archive_source);
        fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn doctor_index_failure_preserves_repair_report_and_original_failure() {
        let report = "Merged orphan facets:\n- source -> target\nRegular-file collisions:\n- source retained in archive\n";
        for prior_error in [None, Some("original repair failure\n")] {
            let outcome = match prior_error {
                None => Outcome::LocalSuccess {
                    stdout: report.to_owned(),
                    stderr: String::new(),
                },
                Some(error) => Outcome::LocalFailure {
                    stdout: report.to_owned(),
                    stderr: error.to_owned(),
                    exit: EXIT_IO,
                },
            };
            let Outcome::LocalFailure {
                stdout,
                stderr,
                exit,
            } = facet_doctor_index_failure(outcome, "index writer busy")
            else {
                panic!("index failure must be reported")
            };
            assert_eq!(stdout, report);
            assert!(stderr.ends_with(
                "the repair finished, but its search update could not be queued: index writer busy\n"
            ));
            if let Some(error) = prior_error {
                assert!(stderr.starts_with(error));
                assert_eq!(exit, EXIT_IO);
            } else {
                assert_eq!(exit, EXIT_FAILED);
            }
        }
    }

    fn make_test_journal() -> (PathBuf, PathBuf) {
        let count = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
        let base = std::env::temp_dir().join(format!(
            "solstone-doctor-adopt-test-{}-{count}",
            std::process::id()
        ));
        let journal = base.join("journal");
        let seam = base.join("seam");
        fs::create_dir_all(journal.join("facets").join("work")).expect("create work");
        fs::write(
            journal.join("facets").join("work").join("facet.json"),
            r#"{"id":"22222222-2222-4222-8222-222222222222","title":"Work"}"#,
        )
        .expect("write work facet");
        fs::create_dir_all(journal.join("facets").join("w-ork").join("activities"))
            .expect("create orphan activities");
        fs::write(
            journal
                .join("facets")
                .join("w-ork")
                .join("activities")
                .join("20260717.jsonl"),
            "{\"id\":\"note-1\",\"title\":\"A saved note\",\"description\":\"searchable doctor fixture\"}\n",
        )
        .expect("write orphan activity");
        fs::create_dir_all(&seam).expect("create seam dir");
        (journal, seam)
    }

    #[test]
    fn facet_doctor_merge_queues_under_a_held_writer_and_releases_trust() {
        let (journal, _) = make_test_journal();
        let old_path = "facets/w-ork/activities/20260717.jsonl";
        let new_path = "facets/work/activities/20260717.jsonl";
        solstone_core_indexer_store::scan::rescan_file(&journal, &journal.join(old_path)).unwrap();
        let writer = solstone_core_journal_io::locking::hold_lock(
            solstone_core_indexer_store::db::db_path(&journal),
            solstone_core_journal_io::locking::LockOptions::default(),
        )
        .unwrap();
        let outcome = facet_doctor_orphans(&journal, true, true, &Default::default());
        assert!(
            matches!(outcome, Outcome::LocalSuccess { .. }),
            "{outcome:?}"
        );
        drop(hold_facet_trust_lock(&journal).expect("producer released facet trust"));
        assert!(!journal.join("facets/w-ork").exists());
        assert!(journal.join(new_path).exists());
        let keys = solstone_core_indexer_store::todo::inspect(&journal)
            .unwrap()
            .keys;
        assert!(keys.contains(&"@scan-full".into()));
        assert!(keys.contains(&"@reclassify".into()));
        // A hint for the destination's detections, written while no indexer ran.
        assert!(keys.contains(&"facets/work/entities".into()));
        drop(writer);
        let report =
            solstone_core_indexer_store::todo::drain(&journal, Default::default()).unwrap();
        assert_eq!(report.failed, 0);
        let reader = solstone_core_indexer_store::open_index_reader(&journal).unwrap();
        let paths = reader
            .prepare("SELECT path FROM chunks WHERE chunks MATCH 'searchable'")
            .unwrap()
            .query_map([], |row| row.get::<_, String>(0))
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        assert_eq!(paths, [new_path]);
        drop(reader);
        fs::remove_dir_all(journal.parent().unwrap()).unwrap();
    }

    #[test]
    fn export_warns_before_copying_and_still_writes_the_archive() {
        let (journal, _) = make_test_journal();
        let day = journal.join("chronicle/20261010/mic");
        fs::create_dir_all(&day).unwrap();
        fs::write(day.join("one.txt"), [1; 10]).unwrap();
        for (name, free, journal_volume, expected) in [
            ("short", 9, None, true),
            ("other", 10, None, false),
            ("same", 10, Some(40), true),
            ("unknown", 10, Some(0), true),
        ] {
            let output = journal.parent().unwrap().join(format!("{name}.zip"));
            let mut warned = false;
            let result = export_with_space(
                solstone_core_cli_copy::ENGLISH,
                &journal,
                Some(output.clone()),
                false,
                true,
                Some(DayWindow {
                    from: Some("20261010".into()),
                    to: None,
                }),
                |_, destination| {
                    assert_eq!(destination, output.parent().unwrap());
                    Some((free, journal_volume))
                },
                |_| {
                    assert!(!output.exists());
                    warned = true;
                },
            );
            assert!(matches!(result, Outcome::LocalSuccess { .. }) && output.is_file());
            assert_eq!(warned, expected, "{name}");
        }
    }

    #[test]
    fn archive_export_without_processed_media_and_offload_stderr_honesty() {
        let (journal, _) = make_test_journal();
        let base = journal.parent().unwrap();
        let write = |rel: &str, bytes: &[u8]| {
            let path = journal.join(rel);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, bytes).unwrap();
        };
        write("config/journal.json", br#"{"schema":1}"#);
        write(
            "chronicle/20260811/mic/090000_60/audio.flac",
            &vec![b'A'; 4096],
        );
        write(
            "chronicle/20260811/mic/090000_60/audio.jsonl",
            format!(
                "{}\n{}\n",
                json!({
                    "_solstone_processing": {
                        "schema": "solstone.processing.v1",
                        "handler": "transcribe",
                        "state": "analyzed",
                        "input_size": 4096,
                        "attempted_at": "2026-08-11T10:00:00Z"
                    }
                }),
                json!({"start": 0.0, "end": 1.0, "text": "hello"})
            )
            .as_bytes(),
        );
        write(
            "chronicle/20260811/photos/100000_0/photo.jpg",
            b"photo-bytes",
        );
        write(
            "health/offload/20260801.jsonl",
            format!(
                "{}\n",
                json!({
                    "schema": "solstone.offload.v2",
                    "day": "20260801",
                    "path": "chronicle/20260801/mic/080000_60/audio.flac",
                    "size_bytes": 2_000_000,
                    "sha256": "a".repeat(64),
                    "offloaded_at": "2026-08-02T00:00:00Z",
                    "backup_snapshot_id": "snap-1"
                })
            )
            .as_bytes(),
        );

        let full_zip = base.join("full.zip");
        let Outcome::LocalSuccess {
            stdout: full_out,
            stderr: full_err,
        } = archive_export_for_journal(
            solstone_core_cli_copy::ENGLISH,
            &journal,
            Some(full_zip.clone()),
            false,
            false,
            None,
        )
        else {
            panic!("full export failed");
        };
        assert_eq!(full_out.trim(), full_zip.display().to_string());
        assert!(full_err.contains("only in your backup"), "{full_err}");

        let light_zip = base.join("light.zip");
        let Outcome::LocalSuccess {
            stdout: light_out,
            stderr: light_err,
        } = archive_export_for_journal(
            solstone_core_cli_copy::ENGLISH,
            &journal,
            Some(light_zip.clone()),
            true,
            false,
            None,
        )
        else {
            panic!("lighter export failed");
        };
        assert_eq!(light_out.trim(), light_zip.display().to_string());
        assert!(light_err.contains("only in your backup"), "{light_err}");
        assert!(
            light_err.contains("left out") && light_err.contains("processed audio and video"),
            "{light_err}"
        );
        // Lighter ZIP must be strictly smaller than full ZIP because processed audio.flac is omitted.
        assert!(fs::metadata(&light_zip).unwrap().len() < fs::metadata(&full_zip).unwrap().len());

        // --quiet silences BOTH stdout and stderr even with offloaded days + omitted media.
        let quiet_zip = base.join("quiet.zip");
        let Outcome::LocalSuccess { stdout, stderr } = archive_export_for_journal(
            solstone_core_cli_copy::ENGLISH,
            &journal,
            Some(quiet_zip),
            true,
            true,
            None,
        ) else {
            panic!("quiet export failed");
        };
        assert!(stdout.is_empty(), "quiet stdout must be empty: {stdout}");
        assert!(stderr.is_empty(), "quiet stderr must be empty: {stderr}");

        fs::remove_dir_all(base).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn archive_export_omits_legacy_symlinks_silently_and_notes_other_symlinks() {
        use std::os::unix::fs::symlink;

        let (journal, _) = make_test_journal();
        let base = journal.parent().unwrap();
        let write = |rel: &str, bytes: &[u8]| {
            let path = journal.join(rel);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, bytes).unwrap();
        };
        write("config/journal.json", br#"{"schema":1}"#);
        write("AGENTS.md", b"# agent guide\n");
        symlink("AGENTS.md", journal.join("CLAUDE.md")).unwrap();
        symlink("AGENTS.md", journal.join("GEMINI.md")).unwrap();

        let legacy_only_zip = base.join("legacy-only.zip");
        let Outcome::LocalSuccess { stdout, stderr } = archive_export_for_journal(
            solstone_core_cli_copy::ENGLISH,
            &journal,
            Some(legacy_only_zip.clone()),
            false,
            false,
            None,
        ) else {
            panic!("legacy-only export failed");
        };
        assert_eq!(stdout.trim(), legacy_only_zip.display().to_string());
        assert!(
            !stderr.contains("symbolic link"),
            "legacy symlinks should be silently omitted: {stderr}"
        );

        let outside = base.join("outside.txt");
        fs::write(&outside, b"outside").unwrap();
        fs::create_dir_all(journal.join("notes")).unwrap();
        symlink(&outside, journal.join("notes/link1.md")).unwrap();

        let one_link_zip = base.join("one-link.zip");
        let Outcome::LocalSuccess { stdout, stderr } = archive_export_for_journal(
            solstone_core_cli_copy::ENGLISH,
            &journal,
            Some(one_link_zip.clone()),
            false,
            false,
            None,
        ) else {
            panic!("one-link export failed");
        };
        assert_eq!(stdout.trim(), one_link_zip.display().to_string());
        assert!(
            stderr.contains("note: skipped 1 symbolic link (notes/link1.md); exports do not follow symbolic links."),
            "{stderr}"
        );

        for idx in 2..=7 {
            symlink(&outside, journal.join(format!("notes/link{idx}.md"))).unwrap();
        }
        let many_links_zip = base.join("many-links.zip");
        let Outcome::LocalSuccess { stdout, stderr } = archive_export_for_journal(
            solstone_core_cli_copy::ENGLISH,
            &journal,
            Some(many_links_zip.clone()),
            false,
            false,
            None,
        ) else {
            panic!("many-links export failed");
        };
        assert_eq!(stdout.trim(), many_links_zip.display().to_string());
        assert!(
            stderr.contains("note: skipped 7 symbolic links (notes/link1.md, notes/link2.md, notes/link3.md, notes/link4.md, notes/link5.md, and 2 more); exports do not follow symbolic links."),
            "{stderr}"
        );

        let quiet_zip = base.join("quiet-links.zip");
        let Outcome::LocalSuccess { stdout, stderr } = archive_export_for_journal(
            solstone_core_cli_copy::ENGLISH,
            &journal,
            Some(quiet_zip),
            false,
            true,
            None,
        ) else {
            panic!("quiet-links export failed");
        };
        assert!(stdout.is_empty());
        assert!(stderr.is_empty());

        fs::remove_dir_all(base).unwrap();
    }
}

#[cfg(all(test, not(target_os = "ios")))]
mod facet_doctor_retired_tests {
    use super::{Outcome, facet_doctor_all};
    use solstone_core_facets::{hold_facet_trust_lock, read_retired_facets};
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::thread;

    const JUNIPER: &str = "11111111-1111-4111-8111-111111111111";
    const CEDAR: &str = "22222222-2222-4222-8222-222222222222";

    static NEXT: AtomicU64 = AtomicU64::new(0);

    struct DoctorJournal(PathBuf);
    impl DoctorJournal {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!(
                "solstone-core-journal-cli-doctor-retired-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(path.join("config/actions")).expect("actions dir");
            Self(path)
        }
        fn path(&self) -> &Path {
            &self.0
        }
        fn declare(&self, name: &str, id: &str) {
            let dir = self.0.join("facets").join(name);
            fs::create_dir_all(&dir).expect("facet dir");
            fs::write(
                dir.join("facet.json"),
                format!(r#"{{"id":"{id}","title":"{name}"}}"#),
            )
            .expect("declaration");
        }
    }
    impl Drop for DoctorJournal {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn facet_doctor_fix_does_not_partially_rebuild_on_failed_repair_then_retries() {
        let journal = DoctorJournal::new();
        journal.declare("juniper", JUNIPER);
        journal.declare("cedar", CEDAR);
        fs::write(
            journal.path().join("config/actions/20260101.jsonl"),
            r#"{"timestamp":"2026-01-01T00:00:01Z","action":"facet_merge","params":{"source":"birch","dest":"juniper"}}
"#,
        )
        .expect("history log");

        let primary = journal.path().join("facets/retired.json");
        let prev = journal.path().join("facets/retired.json.prev");
        let damaged = b"{\"names\":{\"willow\":";
        fs::write(&primary, damaged).expect("damaged primary");
        fs::write(&prev, b"{corrupt prev").expect("malformed prev");

        let Outcome::LocalFailure { stdout, stderr, .. } =
            facet_doctor_all(journal.path(), true, false, false)
        else {
            panic!("failed repair must exit non-zero");
        };
        assert!(
            !stderr.contains("solstone journal facet doctor --fix"),
            "failed --fix must not emit recursive --fix hint: {stderr}"
        );
        assert!(
            !stdout.contains("Nothing to report."),
            "failed repair must not print Nothing to report: {stdout}"
        );
        assert_eq!(fs::read(&primary).expect("primary intact"), damaged);
        assert_eq!(fs::read(&prev).expect("prev intact"), b"{corrupt prev");

        // Restore a valid backup with two redirects and retry --fix: full rebuild succeeds.
        let good_prev = format!(
            r#"{{"names":{{"alder":{{"state":"merged","id":null,"successor":"{JUNIPER}"}},"maple":{{"state":"renamed","id":null,"successor":"{CEDAR}"}}}}}}"#
        );
        fs::write(&prev, &good_prev).expect("restore prev");
        let Outcome::LocalSuccess { stdout, .. } =
            facet_doctor_all(journal.path(), true, false, false)
        else {
            panic!("retry after fixing .prev must succeed");
        };
        assert!(stdout.contains("willow"), "{stdout}");
        let entries = read_retired_facets(journal.path()).entries();
        assert_eq!(entries["alder"].successor.as_deref(), Some(JUNIPER));
        assert_eq!(entries["maple"].successor.as_deref(), Some(CEDAR));
        assert_eq!(entries["birch"].successor.as_deref(), Some(JUNIPER));
        assert_eq!(fs::read_to_string(&prev).expect("prev kept"), good_prev);
    }

    #[test]
    fn facet_doctor_skips_history_and_fails_on_unreadable_or_lock_changed_record() {
        let journal = DoctorJournal::new();
        journal.declare("juniper", JUNIPER);
        fs::write(
            journal.path().join("config/actions/20260101.jsonl"),
            r#"{"timestamp":"2026-01-01T00:00:01Z","action":"facet_merge","params":{"source":"birch","dest":"juniper"}}
"#,
        )
        .expect("history log");

        // Cross-platform unreadable primary: directory at facets/retired.json.
        let primary = journal.path().join("facets/retired.json");
        fs::create_dir(&primary).expect("dir primary");
        for fix in [false, true] {
            let Outcome::LocalFailure { stdout, stderr, .. } =
                facet_doctor_all(journal.path(), fix, false, false)
            else {
                panic!("unreadable retired.json must exit non-zero (fix={fix})");
            };
            assert!(
                !stderr.contains("solstone journal facet doctor --fix"),
                "unreadable record must not emit --fix hint: {stderr}"
            );
            assert!(
                !stdout.contains("Recorded retired facet names"),
                "unreadable record must skip history recording: {stdout}"
            );
        }
        assert!(primary.is_dir(), "unreadable record stays untouched");
        fs::remove_dir(&primary).expect("rm dir primary");

        // Read-only mode (fix=false) on malformed primary must also exit non-zero.
        fs::write(&primary, b"{bad").expect("malformed");
        let Outcome::LocalFailure { stdout, stderr, .. } =
            facet_doctor_all(journal.path(), false, false, false)
        else {
            panic!("read-only doctor must exit non-zero on malformed retired.json");
        };
        assert!(stdout.contains("--fix"), "{stdout}");
        assert!(!stderr.is_empty(), "{stderr}");

        // State changing under trust lock from Malformed to Unreadable must skip history and fail.
        // Synchronize via the pre-repair barrier so the worker deterministically enters repair
        // while `primary` is still malformed and `trust` is held, then blocks on the trust lock.
        let trust = hold_facet_trust_lock(journal.path()).expect("lock");
        let entered = std::sync::Arc::new(std::sync::Barrier::new(2));
        let worker_entered = std::sync::Arc::clone(&entered);
        let root = journal.path().to_path_buf();
        let handle = thread::spawn(move || {
            crate::facet_names::with_before_repair(
                move || {
                    worker_entered.wait();
                },
                || facet_doctor_all(&root, true, false, false),
            )
        });
        entered.wait();
        fs::remove_file(&primary).expect("rm malformed");
        fs::create_dir(&primary).expect("replace with dir under lock");
        drop(trust);

        let Outcome::LocalFailure { stdout, stderr, .. } = handle.join().expect("join") else {
            panic!("lock-changed unreadable state must fail non-zero");
        };
        assert!(
            !stderr.contains("solstone journal facet doctor --fix"),
            "must not emit recursive --fix hint: {stderr}"
        );
        assert!(
            !stdout.contains("Recorded retired facet names"),
            "must not partially record history: {stdout}"
        );
        assert!(primary.is_dir());
    }
}

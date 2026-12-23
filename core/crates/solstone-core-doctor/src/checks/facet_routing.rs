// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc
use std::fs;
use std::path::Path;

use serde_json::Value;

use crate::{
    context::CheckContext,
    vocabulary::{Check, ExecutionError, RunnerResult, Status, make_result},
};

/// Newest chronicle days read.
const RECENT_DAYS: usize = 2;
/// Unrouted share of active segments above which the check warns. Healthy routing
/// files every active segment under a facet; 2026-09-20's regression reached 84%.
const WARN_PERCENT: usize = 10;

/// Active segments whose Sense output routed them to no facet. The owner's activity
/// lists are built from those routes, so an unrouted segment is missing from them.
pub fn run(context: &CheckContext, check: Check) -> RunnerResult {
    let days = solstone_core_journal_io::day_dirs(&context.journal_path).map_err(|error| {
        ExecutionError {
            kind: "ChronicleUnreadable".into(),
            message: error.to_string(),
            localized_message: Some(solstone_core_journal_io::cli_diagnostics::path_detail(
                solstone_core_cli_copy::cli_locale(),
                &error,
            )),
        }
    })?;
    let mut days = days.into_iter().collect::<Vec<_>>();
    days.sort();
    let days = &days[days.len().saturating_sub(RECENT_DAYS)..];
    let (mut active, mut unrouted) = (0usize, 0usize);
    for (_, day) in days {
        for (is_active, routed) in segment_routes(day) {
            if is_active {
                active += 1;
                unrouted += usize::from(!routed);
            }
        }
    }
    if active == 0 {
        return Ok(make_result(
            check,
            Status::Skip,
            solstone_core_cli_copy::text("journal.cli.doctor.facet.no.active"),
            None::<String>,
        ));
    }
    let since = days.first().map_or("", |(day, _)| day);
    if unrouted * 100 > active * WARN_PERCENT {
        Ok(make_result(
            check,
            Status::Warn,
            context.report_form.counted(
                "journal.cli.doctor.facet.unrouted",
                &[
                    ("active_quantity", active as u64),
                    ("unrouted_quantity", unrouted as u64),
                ],
                &[
                    ("active", &active),
                    ("unrouted", &unrouted),
                    ("since", &since),
                ],
            ),
            Some(context.report_form.counted(
                "journal.cli.doctor.facet.fix",
                &[("unrouted_quantity", unrouted as u64)],
                &[],
            )),
        ))
    } else {
        Ok(make_result(
            check,
            Status::Ok,
            context.report_form.counted(
                "journal.cli.doctor.facet.routed",
                &[("active_quantity", active as u64)],
                &[
                    ("routed", &(active - unrouted)),
                    ("active", &active),
                    ("since", &since),
                ],
            ),
            None::<String>,
        ))
    }
}

/// `(active, routed)` for every sensed segment under one day directory.
fn segment_routes(day: &Path) -> Vec<(bool, bool)> {
    let mut routes = Vec::new();
    for stream in fs::read_dir(day)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
    {
        for segment in fs::read_dir(stream.path())
            .into_iter()
            .flatten()
            .filter_map(Result::ok)
        {
            let talents = segment.path().join("talents");
            let Some(sense) = read_json(&talents.join("sense.json")) else {
                continue;
            };
            let is_active = sense.get("density").and_then(Value::as_str) == Some("active");
            let routed = read_json(&talents.join("facets.json"))
                .and_then(|facets| facets.as_array().map(|array| !array.is_empty()))
                .unwrap_or(false);
            routes.push((is_active, routed));
        }
    }
    routes
}

fn read_json(path: &Path) -> Option<Value> {
    serde_json::from_slice(&fs::read(path).ok()?).ok()
}

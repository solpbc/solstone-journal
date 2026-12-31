// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use crate::{
    checks::common,
    context::CheckContext,
    vocabulary::{Check, RunnerResult, Status, make_result, truncate},
};
use solstone_core_cli_copy as copy;

use solstone_core_sol_link::ledger::TransportRefusal;

/// How long a refusal stays worth mentioning. The record is never cleared, so
/// without a window one busy afternoon warns for as long as the device stays
/// paired.
const RECENT_DAYS: i64 = 7;

fn is_recent(refusal: &TransportRefusal, now: jiff::Timestamp) -> bool {
    solstone_core_time::parse_rfc3339(&refusal.latest)
        .map(|latest| {
            now.duration_since(latest.timestamp())
                <= jiff::SignedDuration::from_hours(24 * RECENT_DAYS)
        })
        // An unreadable date is shown rather than hidden.
        .unwrap_or(true)
}

fn refusal_date(refusal: &TransportRefusal) -> String {
    solstone_core_time::parse_rfc3339(&refusal.latest)
        .ok()
        .map(|timestamp| timestamp.strftime("%Y-%m-%d").to_string())
        .unwrap_or_else(|| "unknown".into())
}

/// Reports streams this journal refused because a device's connection was
/// already carrying as many requests as it accepts at once.
///
/// It exists because that refusal is invisible everywhere else: it resets one
/// stream and leaves the connection up, so the device sees a closed stream with
/// no status and reports the same network error it reports when the network
/// genuinely dies. Without this an owner cannot tell a busy connection from a
/// dead one, and neither can we.
pub fn run(context: &CheckContext, check: Check) -> RunnerResult {
    let records = match common::clients(context) {
        Ok(records) => common::enabled(records),
        Err(error) => {
            return Ok(make_result(
                check,
                Status::Skip,
                copy::display(
                    "journal.cli.doctor.devices.unavailable",
                    [("error", &error)],
                ),
                None::<String>,
            ));
        }
    };
    if records.is_empty() {
        return Ok(make_result(
            check,
            Status::Skip,
            copy::text("journal.cli.doctor.devices.absent"),
            None::<String>,
        ));
    }
    let descriptions = solstone_core_sol_link::read_descriptions(&context.journal_path).ok();
    let refused = records
        .iter()
        .filter_map(|record| {
            record
                .transport_refusal
                .as_ref()
                .filter(|refusal| is_recent(refusal, context.now))
                .map(|refusal| {
                    context.report_form.counted(
                        "journal.cli.doctor.device.refusal.count",
                        &[("quantity", refusal.active_count)],
                        &[
                            ("device", &record.display_name(descriptions.as_ref())),
                            ("reason", &refusal.reason_code),
                            ("attempts", &refusal.active_count),
                            ("last_seen", &(refusal_date(refusal))),
                        ],
                    )
                })
        })
        .collect::<Vec<_>>();
    if refused.is_empty() {
        Ok(make_result(
            check,
            Status::Ok,
            copy::text("journal.cli.doctor.client.transport.refusal.healthy"),
            None::<String>,
        ))
    } else {
        Ok(make_result(
            check,
            Status::Warn,
            truncate(&refused.join("; "), 400),
            // Deliberately not "restart the device": the refusal means the
            // device asked for more at once than one connection carries, and
            // the actionable half is knowing it was this rather than the
            // network. A device that keeps provoking it is a defect to report.
            Some(copy::text(
                "journal.cli.doctor.client.transport.refusal.repair",
            )),
        ))
    }
}

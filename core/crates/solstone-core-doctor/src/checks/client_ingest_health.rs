// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use crate::{
    checks::common,
    context::CheckContext,
    vocabulary::{Check, RunnerResult, Status, make_result, truncate},
};
use solstone_core_cli_copy as copy;

use solstone_core_sol_link::client_status::SourceDelivery;
use solstone_core_sol_link::ledger::IngestRejection;

fn rejection_date(rejection: &IngestRejection) -> String {
    solstone_core_time::parse_rfc3339(&rejection.first)
        .ok()
        .map(|timestamp| timestamp.strftime("%Y-%m-%d").to_string())
        .unwrap_or_else(|| "unknown".into())
}

fn format_rejection(device: &str, rejection: &IngestRejection) -> String {
    copy::display(
        "journal.cli.doctor.client.ingest.health.rejection",
        [
            ("device", &device),
            ("reason", &rejection.reason_code),
            ("attempts", &rejection.active_count),
            ("since", &(rejection_date(rejection))),
        ],
    )
}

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
    let mut failures = Vec::new();
    for record in &records {
        if let Some(rejection) = record.ingest_rejection.as_ref() {
            failures.push(format_rejection(
                &record.display_name(descriptions.as_ref()),
                rejection,
            ));
        }
        let mut skipped_top = false;
        for delivery in record.source_delivery.values() {
            if delivery.state != SourceDelivery::NeedsAttention {
                continue;
            }
            let Some(rejection) = delivery.ingest_rejection.as_ref() else {
                continue;
            };
            if !skipped_top && record.ingest_rejection.as_ref() == Some(rejection) {
                skipped_top = true;
                continue;
            }
            failures.push(format_rejection(
                &record.display_name(descriptions.as_ref()),
                rejection,
            ));
        }
    }
    if failures.is_empty() {
        Ok(make_result(
            check,
            Status::Ok,
            copy::text("journal.cli.doctor.client.ingest.health.healthy"),
            None::<String>,
        ))
    } else {
        Ok(make_result(
            check,
            Status::Warn,
            truncate(&failures.join("; "), 400),
            Some(copy::text("journal.cli.doctor.client.ingest.health.repair")),
        ))
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::time::Duration;

    use jiff::Timestamp;
    use solstone_core_sol_link::ledger::{AuthorizationLedger, ClientEntry, ClientRole};
    use solstone_core_sol_link::source_declarations::{self, Source, State};

    use super::*;
    use crate::vocabulary::{Platform, ReportForm, Severity};

    fn test_context(journal_path: PathBuf) -> CheckContext {
        CheckContext {
            report_form: ReportForm::Human,
            home_dir: journal_path.clone(),
            install_bin_dir: journal_path.clone(),
            callosum_socket_path: journal_path.join("health/callosum.sock"),
            journal_path,
            platform: Platform::Linux,
            now: "2026-06-01T12:00:00Z".parse::<Timestamp>().unwrap(),
            host_arch: "x86_64".to_owned(),
            hostname: "test-host".to_owned(),
            checkout_root: None,
            payload_root: None,
            port: 5015,
            service_status_timeout: Duration::from_secs(1),
            service_status_command_override: None,
            parakeet_server_probe_override: None,
            speakers_analyze_resolvers: None,
            vad_runtime_probe: None,
            free_space_bytes_override: None,
            journal_disk_status_probe: None,
            windows_service_probe: None,
        }
    }

    fn check_spec() -> Check {
        Check {
            name: "client_ingest_health",
            severity: Severity::Advisory,
            platforms: &[Platform::Linux, Platform::Darwin, Platform::Windows],
        }
    }

    #[test]
    fn doctor_client_ingest_health_clears_when_rejected_source_is_omitted_after_latest() {
        let dir = tempfile::tempdir().unwrap();
        let cid = "sha256:8888888888888888888888888888888888888888888888888888888888888888";
        let mut ledger = AuthorizationLedger::new(dir.path());
        ledger
            .add(ClientEntry::new(
                cid,
                "workstation",
                "2026-06-01T00:00:00Z",
                "instance",
                ClientRole::Roleless,
            ))
            .unwrap();
        ledger
            .record_ingest_rejection(
                cid,
                "2026-06-01T10:10:00Z",
                "journal_write_failed",
                Some(""),
            )
            .unwrap();
        let ctx = test_context(dir.path().to_path_buf());

        // Declared on -> Warn.
        source_declarations::replace(
            dir.path(),
            cid,
            vec![Source {
                source: "screen".to_owned(),
                detail: None,
                state: State::On,
            }],
            "2026-06-01T10:15:00Z".to_owned(),
        )
        .unwrap();
        assert_eq!(run(&ctx, check_spec()).unwrap().status, Status::Warn);

        // Omitted at timestamp <= latest -> Warn (fail closed).
        source_declarations::replace(dir.path(), cid, vec![], "2026-06-01T10:10:00Z".to_owned())
            .unwrap();
        assert_eq!(run(&ctx, check_spec()).unwrap().status, Status::Warn);

        // Re-declare then omit strictly after latest -> Ok.
        source_declarations::replace(
            dir.path(),
            cid,
            vec![Source {
                source: "screen".to_owned(),
                detail: None,
                state: State::On,
            }],
            "2026-06-01T10:16:00Z".to_owned(),
        )
        .unwrap();
        source_declarations::replace(dir.path(), cid, vec![], "2026-06-01T10:20:00Z".to_owned())
            .unwrap();
        assert_eq!(run(&ctx, check_spec()).unwrap().status, Status::Ok);
    }
}

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Orchestration for `journal facet-candidates`: supervisor gate, aggregation,
//! and durable upsert. CLI grammar lives in `solstone_core_cli`; this module
//! runs only after successful parsing.

use solstone_core_segment::{SupervisorRefusal, require_solstone};
use std::path::Path;
use std::process::ExitCode;

/// Run `journal facet-candidates` against the process-resolved journal root.
pub(crate) fn run(journal_path: &Path) -> ExitCode {
    if !journal_path.is_dir() {
        eprintln!(
            "{}",
            solstone_core_cli_copy::display_for(
                crate::host_locale(),
                "journal.cli.host.facet.candidates.run.facet.candidates.root.path.not",
                [("path", &journal_path.display())]
            )
        );
        return ExitCode::from(1);
    }

    match require_solstone(journal_path) {
        Ok(()) => {}
        Err(SupervisorRefusal::SpawnedUnavailable) => return ExitCode::from(75),
        Err(SupervisorRefusal::Unavailable) => {
            eprintln!(
                "{}",
                solstone_core_cli_copy::render_for(
                    crate::host_locale(),
                    "journal.cli.streams.supervisor",
                    &[]
                )
            );
            return ExitCode::from(1);
        }
    }

    let today = jiff::Timestamp::now()
        .to_zoned_datetime(solstone_core_journal_config::owner_zone(journal_path))
        .date();
    let day = solstone_core_time::day_key(today);
    let candidates = match solstone_core_facets::aggregate_speculative_facets_with_backfill(
        journal_path,
        today,
        solstone_core_facets::FACET_CANDIDATE_MIN_SEGMENTS,
    ) {
        Ok(candidates) => candidates,
        Err(error) => {
            eprintln!(
                "{}",
                solstone_core_cli_copy::display_for(
                    crate::host_locale(),
                    "journal.cli.host.facet.candidates.run.facet.candidates",
                    [("error", &error)]
                )
            );
            return ExitCode::from(1);
        }
    };

    match solstone_core_facets::record_facet_candidates(journal_path, &day, &candidates) {
        Ok(count) => {
            println!(
                "{}",
                solstone_core_cli_copy::render_for(
                    crate::host_locale(),
                    "journal.cli.host.facet.candidates.recorded",
                    &[
                        (
                            "quantity",
                            solstone_core_cli_copy::Value::Cardinal(crate::host_count_quantity(
                                count as u64
                            ))
                        ),
                        (
                            "display_count",
                            solstone_core_cli_copy::Value::String(&count.to_string())
                        )
                    ]
                )
            );
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!(
                "{}",
                solstone_core_cli_copy::display_for(
                    crate::host_locale(),
                    "journal.cli.host.facet.candidates.run.facet.candidates",
                    [("error", &error)]
                )
            );
            ExitCode::from(1)
        }
    }
}

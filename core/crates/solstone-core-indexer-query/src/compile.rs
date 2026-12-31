// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use jiff::civil::{Date, Weekday};

use crate::atomize::compile_expression;
use crate::temporal::{TemporalExtraction, extract_temporal_references};

/// The text-side result of compiling one journal search query.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CompileOutcome {
    NoInput,
    FiltersOnly,
    Compiled { expression: String },
    NoTokenizableTerm,
}

/// The complete, deterministic output of the query compiler.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct QueryCompilation {
    pub outcome: CompileOutcome,
    pub temporal: TemporalExtraction,
}

/// Resolve the country only for week phrases. Ordinary text searches and
/// each retry must not have to read settings.
pub(crate) fn journal_query(
    query: &str,
    reference_date: Date,
    journal: Option<&std::path::Path>,
) -> QueryCompilation {
    compile_query(query, reference_date, || {
        journal.map_or(
            Weekday::Monday,
            solstone_core_journal_config::owner_week_start,
        )
    })
}

/// Compile against an explicit date and first weekday.
pub fn compile_query(
    query: &str,
    reference_date: Date,
    first: impl FnOnce() -> Weekday,
) -> QueryCompilation {
    let temporal = extract_temporal_references(query, reference_date, first);
    let outcome = if query.trim().is_empty() {
        CompileOutcome::NoInput
    } else if temporal.remaining_text.trim().is_empty()
        && (temporal.day_from.is_some() || temporal.day_to.is_some())
    {
        CompileOutcome::FiltersOnly
    } else if let Some(expression) = compile_expression(&temporal.remaining_text) {
        CompileOutcome::Compiled { expression }
    } else {
        CompileOutcome::NoTokenizableTerm
    };
    QueryCompilation { outcome, temporal }
}

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Closed read-only MCP tool validation and execution.

pub(crate) mod activities;
pub(crate) mod entities;
pub(crate) mod facets;
pub(crate) mod fetch;
pub(crate) mod search;
pub(crate) mod speaker_counts;
pub(crate) mod transcripts;
pub(crate) mod week;

pub(crate) use activities::{ValidatedGetActivitySources, ValidatedListActivities};
pub(crate) use entities::{
    EntityBatchOptions, EntityNotesOrder, ValidatedGetEntity, ValidatedListEntities,
};
pub(crate) use facets::ValidatedListFacets;
pub(crate) use fetch::ValidatedFetch;
pub(crate) use search::{SearchDedup, ValidatedSearch};
pub(crate) use transcripts::{
    TranscriptRangeRequest, TranscriptReferenceRequest, ValidatedGetTranscript,
    ValidatedListTranscripts,
};
pub(crate) use week::ValidatedGetWeek;

pub(crate) const MAX_BATCH_REFERENCES: usize = 12;
pub(crate) const MAX_OPAQUE_REFERENCE_BYTES: usize = 2_048;
pub(crate) const MAX_DAY_BYTES: usize = 32;
pub(crate) const MAX_FACET_BYTES: usize = 256;

/// The day forms an agent may send, kept on canonical day schemas.
pub(crate) const DAY_PATTERN: &str = r"^([0-9]{8}|[0-9]{4}-[0-9]{2}-[0-9]{2})$";

/// Bring an agent's day argument to the journal's `YYYYMMDD` day key.
///
/// ⚠ Day filters reach the index as plain string comparisons, so a day in any
/// other shape filtered every entry out and read back as an honest-looking
/// "nothing matched". Hosted agents send ISO dates by default. Anything that
/// is not a real calendar day is refused, never passed through.
pub(crate) fn normalize_day(value: Option<String>) -> Result<Option<String>, ToolError> {
    let Some(value) = value else {
        return Ok(None);
    };
    if !(value.len() == 8 || value.len() == 10) || !value.is_ascii() {
        return Err(ToolError::InvalidInput);
    }
    let day = if value.len() == 10 {
        jiff::civil::Date::strptime("%Y-%m-%d", &value).ok()
    } else {
        solstone_core_time::parse_day(&value)
    };
    day.map(|day| Some(solstone_core_time::day_key(day)))
        .ok_or(ToolError::InvalidInput)
}

pub(crate) fn optional_string_within_limit(value: &Option<String>, maximum: usize) -> bool {
    value
        .as_ref()
        .is_none_or(|value| !value.is_empty() && value.len() <= maximum)
}

/// One validated tool call whose schema has been admitted for audit.
pub(crate) enum ValidatedTool {
    ListFacets(ValidatedListFacets),
    Search(ValidatedSearch),
    Find(crate::jsonrpc::ToolName, ValidatedSearch),
    Fetch(ValidatedFetch),
    ReadBatch {
        tool: crate::jsonrpc::ToolName,
        references: Vec<String>,
        size: Option<crate::photo_picture::PictureSize>,
        day_to: Option<String>,
        entity_options: EntityBatchOptions,
    },
    ListTranscripts(ValidatedListTranscripts),
    GetTranscript(ValidatedGetTranscript),
    ListEntities(ValidatedListEntities),
    GetEntity(ValidatedGetEntity),
    GetWeek(ValidatedGetWeek),
    ListActivities(ValidatedListActivities),
    GetActivitySources(ValidatedGetActivitySources),
    SuggestCorrection(crate::suggestions::submit::ValidatedSuggestCorrection),
}

/// A public-safe reason to reject or fail one read-only tool call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ToolError {
    InvalidInput,
    IndexAbsent,
    IndexUnreadable,
    IndexLocked,
    EmptyIndex,
    NotIndexed,
    FileUnreadable,
    AuditUnavailable,
    ReferenceNotFound,
    UseGetTranscript,
    UseFetch,
    SourceArguments,
    ActivityDayArguments,
    ActivityProjectionTooLarge,
    TranscriptTimeArguments,
    WeekRangeArguments,
    SuggestionOperationConflict,
}

impl ToolError {
    pub(crate) fn reason(self) -> &'static str {
        match self {
            Self::InvalidInput => "invalid_tool_input",
            Self::IndexAbsent => "index_absent",
            Self::IndexUnreadable => "index_unreadable",
            Self::IndexLocked => "index_locked",
            Self::EmptyIndex => "empty_index",
            Self::NotIndexed => "not_indexed",
            Self::FileUnreadable => "file_unreadable",
            Self::AuditUnavailable => "audit_unavailable",
            Self::ReferenceNotFound => "not_found",
            Self::UseGetTranscript
            | Self::UseFetch
            | Self::SourceArguments
            | Self::ActivityProjectionTooLarge
            | Self::ActivityDayArguments
            | Self::TranscriptTimeArguments
            | Self::WeekRangeArguments => "invalid_tool_input",
            Self::SuggestionOperationConflict => "suggestion_operation_conflict",
        }
    }

    /// What an agent is told, so it can retry, change the call or tell the
    /// owner. ⛔ Never names the journal's derived index "the journal index".
    pub(crate) fn agent_message(self) -> &'static str {
        match self {
            Self::InvalidInput => "the arguments were not valid for this tool",
            Self::IndexAbsent => "the search index has not been built yet, so nothing can be found",
            Self::IndexUnreadable => "the search index could not be read; try again later",
            Self::IndexLocked => "the search index is being updated; try again in a moment",
            Self::EmptyIndex => "the search index is empty, so nothing can match yet",
            Self::NotIndexed => "the requested material is not in the search index yet",
            Self::FileUnreadable => "a journal file could not be read; try again later",
            Self::AuditUnavailable => {
                "the call could not be recorded in the owner's activity log, so nothing was returned; try again"
            }
            Self::ReferenceNotFound => {
                "the reference or cursor did not resolve to anything this connection may read; pass one unchanged from a fresh result"
            }
            Self::UseGetTranscript => {
                "this reference is a segment or span from list_transcripts; pass it to get_transcript instead of fetch"
            }
            Self::UseFetch => {
                "this reference is a journal entry, not a transcript segment; pass it to fetch. if the entry lists segments, pass one of their references to get_transcript"
            }
            Self::SourceArguments => {
                "a body source needs a day and can't be combined with facet or speaker, and entry_kind needs a body source"
            }
            Self::ActivityProjectionTooLarge => {
                "one activity exceeds the page size with these fields. restart the list with fewer fields, or read full rows for that day."
            }
            Self::ActivityDayArguments => {
                "day can't be combined with day_from or day_to: send one day or a range, and day_to can't be before day_from"
            }
            Self::TranscriptTimeArguments => {
                "time_from and time_to need a day, and time_to can't be before time_from"
            }
            Self::WeekRangeArguments => {
                "pass either week for one week or both day_from and day_to for a date range (up to 366 days, with day_to on or after day_from); cursor needs day_from and day_to"
            }
            Self::SuggestionOperationConflict => {
                "an operation with this id was already processed with different arguments"
            }
        }
    }
}

/// Keep audit publication as a mandatory predecessor of native tool execution.
///
/// The admission's own value — its coordinates — comes back alongside the
/// execution result so the outcome sibling can be published against the same
/// segment, ⚠ including when the execution fails. The execution result is
/// returned rather than propagated for exactly that reason: an errored call
/// still owes the owner a record of how it ended.
pub(crate) fn execute_after_audit<A, T, E>(
    audit: impl FnOnce() -> Result<A, E>,
    executor: impl FnOnce() -> Result<T, E>,
) -> Result<(A, Result<T, E>), E> {
    let admitted = audit()?;
    Ok((admitted, executor()))
}

/// Charge the released UTF-8 JSON row and its array separator.
pub(super) fn take_json_row(row: &serde_json::Value, remaining: &mut usize) -> bool {
    let mut literal = row.clone();
    crate::dispatch::literal_journal_values(&mut literal, &[]);
    let bytes = literal.to_string().len() + 1;
    if let Some(left) = remaining.checked_sub(bytes) {
        *remaining = left;
        true
    } else {
        false
    }
}

#[cfg(all(test, not(feature = "full-tests")))]
mod tests {
    use std::cell::Cell;

    use serde_json::json;

    use super::{ToolError, execute_after_audit, normalize_day};

    #[test]
    fn a_day_argument_is_the_journal_day_key_in_either_written_form() {
        assert_eq!(normalize_day(None), Ok(None));
        assert_eq!(
            normalize_day(Some("20261005".into())),
            Ok(Some("20261005".into()))
        );
        assert_eq!(
            normalize_day(Some("2026-10-05".into())),
            Ok(Some("20261005".into()))
        );
        for refused in [
            "",
            "2026-9-05",
            "2026/10/05",
            "20261305",
            "2026-02-30",
            "yesterday",
            "２０２６１００５",
        ] {
            assert_eq!(
                normalize_day(Some(refused.into())),
                Err(ToolError::InvalidInput),
                "{refused}"
            );
        }
    }

    #[test]
    fn a_refused_combination_names_the_arguments_instead_of_blaming_a_valid_day() {
        let zone = solstone_core_time::zone("UTC").expect("UTC parses");
        for (arguments, named) in [
            (json!({"day": "20261005", "from": "20261001"}), "from"),
            (json!({"day": "20261005", "to": "20261006"}), "to"),
            (json!({"from": "20261006", "to": "20261005"}), "before"),
        ] {
            let error = super::activities::validate_list(Some(&arguments), &zone).unwrap_err();
            let message = error.agent_message();
            assert!(message.contains(named), "{arguments}: {message}");
            assert!(!message.contains("YYYYMMDD"), "{arguments}: {message}");
        }
        for (arguments, named) in [
            (json!({"time_from": "10:00"}), "day"),
            (
                json!({"day": "20261005", "time_from": "11:00", "time_to": "10:00"}),
                "before",
            ),
        ] {
            let error = super::transcripts::validate_list(Some(&arguments))
                .err()
                .expect("the combination is refused");
            let message = error.agent_message();
            assert!(message.contains(named), "{arguments}: {message}");
            assert!(!message.contains("HH:MM"), "{arguments}: {message}");
        }
    }

    #[test]
    fn audit_failure_prevents_native_execution() {
        let invoked = Cell::new(false);
        let result = execute_after_audit(
            || Err::<(), _>(ToolError::AuditUnavailable),
            || {
                invoked.set(true);
                Ok(())
            },
        );
        assert_eq!(result.err(), Some(ToolError::AuditUnavailable));
        assert!(!invoked.get());
    }

    #[test]
    fn an_admitted_call_that_fails_still_hands_back_its_admission() {
        // ⚠ The failure path is where the owner's record is easiest to lose:
        // a `?` here would drop the coordinates the outcome has to be written
        // against, and the call would read as uncertain instead of errored.
        let (admitted, executed) = execute_after_audit(
            || Ok::<_, ToolError>("coordinates"),
            || Err::<(), _>(ToolError::IndexAbsent),
        )
        .expect("admission succeeded");
        assert_eq!(admitted, "coordinates");
        assert_eq!(executed.err(), Some(ToolError::IndexAbsent));
    }
}

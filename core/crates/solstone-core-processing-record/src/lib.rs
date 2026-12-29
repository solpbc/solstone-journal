// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Shared vocabulary and lenient predicates for `_solstone_processing` records.

pub mod media;
pub mod owner_voice;
pub mod predicate;
pub mod reentry;
pub mod rows;
pub mod vocab;

#[cfg(test)]
mod test_support;

pub use media::{MediaKind, analysis_row_key, expected_handler, is_media_extension, media_kind};
pub use owner_voice::{
    OWNER_VOICE_FILTER_KEY, OWNER_VOICE_KEY, OwnerVoiceFilter, OwnerVoiceOriginal, OwnerVoicePrint,
    OwnerVoiceRecordError, owner_voice, owner_voice_filtered,
};
pub use predicate::{
    TerminalProofOutcome, evaluate_terminal_proof, is_failure_exhausted, record_attempts,
};
pub use reentry::{
    LeadingOutputEvidence, header_is_early_transcribe, header_names_transcribe, holds_speech,
    inspect_leading_output, is_header_only_note, is_transcribe_output,
    is_transcribe_output_with_sound_beside, jsonl_has_row_with_key, jsonl_has_row_with_key_from,
    output_under_another_name, outputs_naming, outputs_naming_in, read_jsonl_header,
    read_jsonl_header_from, read_processing_record_header, should_reenter_analysis_output,
    should_reenter_analysis_output_with, sound_beside, try_jsonl_has_row_with_key_from,
};
pub use rows::{LeadingRow, read_leading_rows};

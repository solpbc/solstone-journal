// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Sentence coordinates shared by the owner view and the bounded agent projection.

use std::fs;
use std::path::Path;

use serde_json::{Map, Value};

/// Count statements from the start of each source, including non-rendered starts.
/// Stored sentence_id fields are not the coordinates used by local speaker labels.
pub fn next_statement_ordinal(line: &str, ordinal: &mut u64) -> Option<i64> {
    match serde_json::from_str::<Value>(line.trim()) {
        Ok(Value::Object(record)) => next_record_ordinal(&record, ordinal),
        _ => None,
    }
}

fn next_record_ordinal(record: &Map<String, Value>, ordinal: &mut u64) -> Option<i64> {
    if !record.contains_key("start") {
        return None;
    }
    *ordinal += 1;
    i64::try_from(*ordinal).ok()
}

/// The coordinate who-spoke rows name a transcript line by: its stored
/// `sentence_id`, or its statement `ordinal` when it stores none. Transcripts
/// written before the transcriber stored sentence ids are named by ordinal; a
/// stored id that isn't an integer names no line.
pub fn line_coordinate(record: &Map<String, Value>, ordinal: Option<i64>) -> Option<i64> {
    match record.get("sentence_id") {
        None | Some(Value::Null) => ordinal,
        Some(stored) => stored.as_i64(),
    }
}

/// The next record's [`line_coordinate`], advancing `ordinal` exactly as
/// [`next_statement_ordinal`] does for the line the record parsed from.
pub fn next_line_coordinate(record: &Map<String, Value>, ordinal: &mut u64) -> Option<i64> {
    let statement = next_record_ordinal(record, ordinal);
    line_coordinate(record, statement)
}

/// An old chat export can have an audio basename (and stale voice labels).
/// Keep its authors out of every acoustic-name lookup.
pub(crate) fn may_have_voice_labels(dir: &Path, stem: &str) -> bool {
    if stem != "imported_audio" {
        return true;
    }
    use solstone_core_format::content::conversation::{ConversationMedium, file_medium};
    let name = "imported_audio.jsonl";
    let origin = solstone_core_journal_io::paths::segment_origin(dir);
    !matches!(
        file_medium(&dir.join(name), &format!("{origin}/{name}")),
        Some(ConversationMedium::Written | ConversationMedium::Unresolved)
    )
}

/// Choose a recorded source without attributing one microphone's line numbers to another.
/// The usual single-source case only lists the directory once.
pub fn speaker_label_source(dir: &Path) -> (Option<String>, bool) {
    speaker_label_source_or_io_error(dir).unwrap_or((None, false))
}

/// [`speaker_label_source`], failing when the recording folder can't be listed.
pub(crate) fn speaker_label_source_or_io_error(
    dir: &Path,
) -> std::io::Result<(Option<String>, bool)> {
    let mut audio = Vec::new();
    let mut embedded = Vec::new();
    let entries = fs::read_dir(dir)?;
    for entry in entries.flatten() {
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        let Some((stem, ext)) = name.rsplit_once('.') else {
            continue;
        };
        if !matches!(ext, "jsonl" | "npz")
            || !(stem == "audio"
                || stem.ends_with("_audio")
                || solstone_core_format::audio_archive::is_audio_archive_part_stem(stem))
            || !may_have_voice_labels(dir, stem)
        {
            continue;
        }
        if ext == "jsonl" {
            audio.push(stem.to_owned());
        } else {
            embedded.push(stem.to_owned());
        }
    }
    if embedded.len() == 1 {
        return Ok((embedded.pop(), false));
    }
    if embedded.is_empty() && audio.len() < 2 {
        return Ok((audio.pop(), false));
    }
    let binding = solstone_core_journal_io::JournalRoot::open(dir)
        .ok()
        .and_then(|root| {
            solstone_core_journal_io::read_relative_file_bounded(
                &root,
                Path::new("talents/speaker_labels.json"),
                4 * 1024 * 1024,
            )
            .ok()
            .flatten()
        })
        .and_then(|observed| serde_json::from_slice::<Value>(&observed.bytes).ok())
        .and_then(|v| v.get("source")?.as_str().map(str::to_owned));
    if let Some(source) = binding
        && audio.contains(&source)
        && (embedded.is_empty() || embedded.contains(&source))
    {
        return Ok((Some(source), false));
    }
    Ok((None, true))
}

#[cfg(test)]
mod tests {
    use serde_json::{Map, Value, json};

    fn record(value: Value) -> Map<String, Value> {
        value.as_object().cloned().unwrap()
    }

    #[test]
    fn a_line_is_named_by_its_stored_sentence_id_else_its_ordinal() {
        let mut ordinal = 0;
        let coordinates = [
            json!({"start": "00:00:01", "text": "no stored id"}),
            json!({"raw": "audio.flac"}),
            json!({"start": "00:00:02", "sentence_id": 9}),
            json!({"start": "00:00:03", "sentence_id": null}),
            json!({"start": "00:00:04", "sentence_id": "4"}),
        ]
        .map(|value| super::next_line_coordinate(&record(value), &mut ordinal));
        assert_eq!(coordinates, [Some(1), None, Some(9), Some(3), None]);
        assert_eq!(ordinal, 4);
    }

    #[test]
    fn only_start_bearing_objects_advance_the_statement_ordinal() {
        let mut ordinal = 0;
        for line in ["", "broken", "[]", "{\"raw\":\"audio.flac\"}"] {
            assert_eq!(super::next_statement_ordinal(line, &mut ordinal), None);
        }
        assert_eq!(
            super::next_statement_ordinal("{\"start\":null}", &mut ordinal),
            Some(1)
        );
        assert_eq!(
            super::next_statement_ordinal("{\"start\":1}", &mut ordinal),
            Some(2)
        );
        assert_eq!(
            super::next_statement_ordinal(
                "{\"start\":\"00:00:01\",\"sentence_id\":99}",
                &mut ordinal
            ),
            Some(3)
        );
    }
}

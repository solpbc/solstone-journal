// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Bounded JSONL evidence reads and analysis-output re-entry decisions.

use std::fs::File;
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::rows::{LeadingRow, read_leading_rows};
use crate::{analysis_row_key, is_failure_exhausted, vocab};

/// The handlers whose unfinished output is theirs to redo: one that failed
/// with attempts left, or one with no processing record and none of the
/// handler's rows.
fn reenters_on_analysis_output(handler: &str) -> bool {
    matches!(
        handler,
        vocab::HANDLER_DESCRIBE | vocab::HANDLER_DEPICT | vocab::HANDLER_TRANSCRIBE
    )
}

/// Read one bounded JSONL metadata header (the first row) as an object.
pub fn read_jsonl_header(path: &Path) -> Option<Value> {
    read_jsonl_header_from(&mut File::open(path).ok()?)
}

/// Read the same bounded metadata from a descriptor already bound by its caller.
pub fn read_jsonl_header_from(file: &mut impl Read) -> Option<Value> {
    let mut window = Vec::with_capacity(vocab::MAX_FIRST_ROW_BYTES);
    file.by_ref()
        .take(vocab::MAX_FIRST_ROW_BYTES as u64)
        .read_to_end(&mut window)
        .ok()?;
    let newline = window.iter().position(|byte| *byte == b'\n')?;
    let header = std::str::from_utf8(&window[..newline]).ok()?;
    let header @ Value::Object(_) = serde_json::from_str(header).ok()? else {
        return None;
    };
    Some(header)
}

/// Read one bounded JSONL metadata header's processing record.
pub fn read_processing_record_header(path: &Path) -> Option<Value> {
    read_jsonl_header(path)?
        .get("_solstone_processing")
        .filter(|record| record.is_object())
        .cloned()
}

/// Whether a JSONL metadata header carries transcribe's processing record.
pub fn header_names_transcribe(header: &serde_json::Map<String, Value>) -> bool {
    header
        .get("_solstone_processing")
        .and_then(|record| record.get("handler"))
        .and_then(Value::as_str)
        == Some(vocab::HANDLER_TRANSCRIBE)
}

/// Whether transcribe wrote this file, judged by its own header.
///
/// Transcribe names a transcript after its recording, so a recording that is
/// not named `audio.*` or `*_audio.*` gets a transcript that no transcript
/// name matches. Readers that know transcripts by name check this as well.
/// Only transcribe writes its processing record, so no other JSONL passes, and
/// the header stays with the transcript after its recording is released.
///
/// Transcripts from before the processing record carry no record. One still
/// counts while its recording sits beside it under the same name, its header
/// names the transcription model, and transcript rows follow that header.
///
/// At most the first two lines are read, so asking this of a large JSONL costs
/// little.
pub fn is_transcribe_output(path: &Path) -> bool {
    if path.extension().and_then(|extension| extension.to_str()) != Some("jsonl") {
        return false;
    }
    let Ok(file) = File::open(path) else {
        return false;
    };
    let mut inline = [0u8; 4096];
    let mut spilled = Vec::new();
    let Ok(line) = read_first_line_bounded(file, &mut inline, &mut spilled) else {
        return false;
    };
    let trimmed = line.trim_ascii_end();
    if !contains_ascii_needle(trimmed, b"_solstone_processing")
        && !contains_ascii_needle(trimmed, b"model")
        && !contains_ascii_needle(trimmed, br"\u")
    {
        return false;
    }
    let Some(header) =
        serde_json::from_slice::<Value>(trimmed)
            .ok()
            .and_then(|value| match value {
                Value::Object(header) => Some(header),
                _ => None,
            })
    else {
        return false;
    };
    if header.contains_key("_solstone_processing") {
        return header_names_transcribe(&header);
    }
    header_is_early_transcribe(&header)
        && sound_beside(path)
        && jsonl_has_row_with_key(path, vocab::AUDIO_TRANSCRIPT_ROW_KEY)
}

/// Read the first line (up to and including `b'\n'`), capped at
/// [`vocab::MAX_FIRST_ROW_BYTES`], without heap allocation for typical headers.
fn read_first_line_bounded<'a>(
    mut file: File,
    inline: &'a mut [u8; 4096],
    spilled: &'a mut Vec<u8>,
) -> std::io::Result<&'a [u8]> {
    let mut inline_len = 0usize;
    let mut did_spill = false;
    let mut total_read = 0usize;

    while total_read < vocab::MAX_FIRST_ROW_BYTES {
        let remaining = vocab::MAX_FIRST_ROW_BYTES - total_read;
        if !did_spill && inline_len < inline.len() {
            let cap = (inline.len() - inline_len).min(remaining);
            match file.read(&mut inline[inline_len..inline_len + cap]) {
                Ok(0) => break,
                Ok(read) => {
                    if let Some(pos) = inline[inline_len..inline_len + read]
                        .iter()
                        .position(|&byte| byte == b'\n')
                    {
                        inline_len += pos + 1;
                        return Ok(&inline[..inline_len]);
                    }
                    inline_len += read;
                    total_read += read;
                }
                Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(error) => return Err(error),
            }
        } else {
            let mut chunk = [0u8; 4096];
            let cap = chunk.len().min(remaining);
            match file.read(&mut chunk[..cap]) {
                Ok(0) => break,
                Ok(read) => {
                    if !did_spill {
                        spilled.reserve((inline_len + read).min(vocab::MAX_FIRST_ROW_BYTES));
                        spilled.extend_from_slice(&inline[..inline_len]);
                        did_spill = true;
                    }
                    if let Some(pos) = chunk[..read].iter().position(|&byte| byte == b'\n') {
                        spilled.extend_from_slice(&chunk[..=pos]);
                        break;
                    }
                    spilled.extend_from_slice(&chunk[..read]);
                    total_read += read;
                }
                Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(error) => return Err(error),
            }
        }
    }

    if did_spill {
        Ok(spilled.as_slice())
    } else {
        Ok(&inline[..inline_len])
    }
}

fn contains_ascii_needle(haystack: &[u8], needle: &[u8]) -> bool {
    haystack
        .windows(needle.len())
        .any(|window| window == needle)
}

/// Whether a JSONL header is one transcribe wrote before it kept a processing
/// record: it names the transcription model and holds no speech itself.
pub fn header_is_early_transcribe(header: &serde_json::Map<String, Value>) -> bool {
    !header.contains_key("_solstone_processing")
        && header.contains_key("model")
        && !header.contains_key(vocab::AUDIO_TRANSCRIPT_ROW_KEY)
}

/// Whether a sound file with this file's name sits beside it. A video that has
/// one isn't described: both would write one output, and words come first.
pub fn sound_beside(path: &Path) -> bool {
    crate::media::audio_extensions().any(|extension| path.with_extension(extension).is_file())
}

/// Return whether either of the first two nonblank JSONL rows carries `row_key`
/// as a top-level key.
///
/// Each row is read whole, in constant memory, so its length does not matter;
/// at most two rows are read ([`read_leading_rows`]). A row that is not one UTF-8
/// JSON object on its own line is no evidence, but still counts as one of the two.
pub fn jsonl_has_row_with_key(path: &Path, row_key: &str) -> bool {
    let Ok(file) = File::open(path) else {
        return false;
    };
    jsonl_has_row_with_key_from(file, row_key)
}

pub fn jsonl_has_row_with_key_from(file: impl Read, row_key: &str) -> bool {
    try_jsonl_has_row_with_key_from(file, row_key).unwrap_or(false)
}

/// A source-admission reader can retry an interrupted read of the recording.
pub fn try_jsonl_has_row_with_key_from(file: impl Read, row_key: &str) -> std::io::Result<bool> {
    read_leading_rows(BufReader::new(file), Some(row_key)).map(|rows| {
        rows.iter()
            .any(|row| matches!(row, LeadingRow::Object { has_key: true, .. }))
    })
}

/// Return whether an existing analysis output should be retried by `handler`.
///
/// A failed record with attempts left re-enters. So does an output with no
/// processing record and none of the handler's rows: no handler finished it,
/// whoever wrote it. A recording that arrives beside a transcript sidecar
/// holding no speech is still transcribed, and a sidecar that holds speech is
/// kept as it is. Transcribe's own skip guard asks this too (`already_processed`).
/// Describe also retries incomplete sidecars with no screen rows, even when
/// they already hold a processing header. Never one that [`holds_speech`].
pub fn should_reenter_analysis_output(
    record: Option<&Value>,
    output_path: &Path,
    handler: &str,
) -> bool {
    if handler == vocab::HANDLER_DESCRIBE {
        if holds_speech(output_path) {
            return false;
        }
        let state = record
            .and_then(|record| record.get("state"))
            .and_then(Value::as_str);
        if state == Some(vocab::STATE_FAILED) {
            return record.is_some_and(|record| !is_failure_exhausted(record));
        }
        return state != Some(vocab::STATE_EMPTY)
            && !jsonl_has_row_with_key(output_path, vocab::SCREEN_ANALYSIS_ROW_KEY);
    }
    if let Some(record) = record
        && record.get("state").and_then(Value::as_str) == Some(vocab::STATE_FAILED)
        && record
            .get("handler")
            .and_then(Value::as_str)
            .is_some_and(reenters_on_analysis_output)
        && !is_failure_exhausted(record)
    {
        return true;
    }
    record.is_none()
        && reenters_on_analysis_output(handler)
        && analysis_row_key(handler).is_some_and(|key| {
            !jsonl_has_row_with_key(output_path, key)
                // Re-entering a transcript replaces the file, so only another
                // program's one-row note is re-entered (see `is_header_only_note`).
                && (handler != vocab::HANDLER_TRANSCRIBE || is_header_only_note(output_path))
        })
}

/// Whether an output holds spoken words, or an imported note's own. A video can
/// share its name with a sound file, and describing it would replace them.
///
/// Depict's one row is shaped like speech, but describes a picture.
pub fn holds_speech(output: &Path) -> bool {
    read_processing_record_header(output)
        .is_none_or(|record| record["handler"] != vocab::HANDLER_DEPICT)
        && [vocab::AUDIO_TRANSCRIPT_ROW_KEY, "granola"]
            .iter()
            .any(|key| jsonl_has_row_with_key(output, key))
}

/// The finished transcript of `raw` when it has another name, for a `raw` with
/// none under its own.
pub fn output_under_another_name(raw: &Path) -> Option<PathBuf> {
    if raw.with_extension("jsonl").exists() {
        return None;
    }
    outputs_naming(raw).into_iter().next()
}

/// The finished transcripts with other names whose headers name `raw`.
///
/// Transcripts were once all called `audio.jsonl`, and a recording with two
/// voices' channels left a `mic_audio.jsonl` and a `sys_audio.jsonl`. Their
/// headers name the recording, so it isn't transcribed a second time. One that
/// would be opened again isn't finished.
pub fn outputs_naming(raw: &Path) -> Vec<PathBuf> {
    let (Some(name), Some(parent)) = (raw.file_name().and_then(|name| name.to_str()), raw.parent())
    else {
        return Vec::new();
    };
    let own = raw.with_extension("jsonl");
    std::fs::read_dir(parent)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            *path != own
                && path
                    .file_name()
                    .and_then(|name| name.to_str()?.strip_suffix(".jsonl")?.strip_suffix("audio"))
                    .is_some_and(|before| before.is_empty() || before.ends_with('_'))
                && read_jsonl_header(path).is_some_and(|header| header["raw"] == name)
                && jsonl_has_row_with_key(path, vocab::AUDIO_TRANSCRIPT_ROW_KEY)
                && !should_reenter_analysis_output(
                    read_processing_record_header(path).as_ref(),
                    path,
                    vocab::HANDLER_TRANSCRIBE,
                )
        })
        .collect()
}

/// Keys that make a row more than a note: speech, a processing record (a
/// header too long for the record reader still has one), and a Granola note,
/// which health counts as ready.
const NOTE_PROTECTED_KEYS: [&str; 3] = [
    vocab::AUDIO_TRANSCRIPT_ROW_KEY,
    "_solstone_processing",
    "granola",
];

/// Whether the file is one JSON object row and nothing else, holding none of
/// [`NOTE_PROTECTED_KEYS`]: a note another program left that no transcript
/// was made, or an empty file. Only such a file may be replaced by the
/// transcript, so nothing but its header is lost, and the transcript keeps
/// that. A file that cannot be read, or holds a second row, is not a note.
pub fn is_header_only_note(path: &Path) -> bool {
    let Ok(file) = File::open(path) else {
        return false;
    };
    let mut rows = BufReader::new(file)
        .lines()
        .filter(|line| line.as_ref().map_or(true, |line| !line.trim().is_empty()));
    let first = match (rows.next(), rows.next()) {
        // An empty file holds nothing to lose.
        (None, _) => return true,
        (Some(Ok(first)), None) => first,
        _ => return false,
    };
    matches!(
        serde_json::from_str::<Value>(&first),
        Ok(Value::Object(row)) if !NOTE_PROTECTED_KEYS.iter().any(|key| row.contains_key(*key))
    )
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};

    use serde_json::json;

    use super::{
        is_transcribe_output, jsonl_has_row_with_key, read_processing_record_header,
        should_reenter_analysis_output,
    };
    use crate::test_support::reserve_temp_path;
    use crate::vocab;

    fn temporary_path(name: &str) -> PathBuf {
        reserve_temp_path(&format!("solstone-processing-record-reentry-{name}.jsonl"))
    }

    fn write(path: &Path, contents: &str) {
        fs::write(path, contents).expect("write sidecar");
    }

    #[test]
    fn retryable_describe_failures_reenter_at_the_strict_bound() {
        let path = temporary_path("attempts");
        write(&path, "{}\n");
        let retryable = json!({
            "state": vocab::STATE_FAILED,
            "handler": vocab::HANDLER_DESCRIBE,
            "attempts": 2,
        });
        assert!(should_reenter_analysis_output(
            Some(&retryable),
            &path,
            vocab::HANDLER_DESCRIBE
        ));

        let exhausted = json!({
            "state": vocab::STATE_FAILED,
            "handler": vocab::HANDLER_DESCRIBE,
            "attempts": 3,
        });
        assert!(!should_reenter_analysis_output(
            Some(&exhausted),
            &path,
            vocab::HANDLER_DESCRIBE
        ));

        let corrupt = json!({
            "state": vocab::STATE_FAILED,
            "handler": vocab::HANDLER_DESCRIBE,
            "reason_code": vocab::REASON_CORRUPT_INPUT,
            "attempts": 0,
        });
        assert!(!should_reenter_analysis_output(
            Some(&corrupt),
            &path,
            vocab::HANDLER_DESCRIBE
        ));

        let transcribe = json!({
            "state": vocab::STATE_FAILED,
            "handler": vocab::HANDLER_TRANSCRIBE,
            "attempts": 2,
        });
        assert!(should_reenter_analysis_output(
            Some(&transcribe),
            &path,
            vocab::HANDLER_TRANSCRIBE
        ));
        fs::remove_file(path).expect("remove sidecar");
    }

    #[test]
    fn recordless_outputs_reenter_only_without_describe_row_evidence() {
        let path = temporary_path("recordless");
        write(&path, "{\"raw\":\"screen.webm\"}\n");
        assert!(should_reenter_analysis_output(
            None,
            &path,
            vocab::HANDLER_DESCRIBE
        ));

        write(
            &path,
            "{\"raw\":\"screen.webm\"}\n{\"frame_id\":1,\"timestamp\":0.0}\n",
        );
        assert!(!should_reenter_analysis_output(
            None,
            &path,
            vocab::HANDLER_DESCRIBE
        ));
        fs::remove_file(path).expect("remove sidecar");
    }

    /// A sidecar another program wrote beside a recording, with no speech in
    /// it, leaves the recording still to transcribe. One that holds speech,
    /// or that transcribe finished with nothing heard, is kept.
    #[test]
    fn recordless_transcripts_reenter_only_without_speech_rows() {
        let path = temporary_path("transcribe-recordless");
        write(
            &path,
            "{\"raw\":\"audio.wav\",\"model\":\"bridge-raw-audio\",\"transcript_status\":\"not_emitted\"}\n",
        );
        assert!(should_reenter_analysis_output(
            None,
            &path,
            vocab::HANDLER_TRANSCRIBE
        ));

        write(
            &path,
            "{\"raw\":\"audio.wav\",\"model\":\"bridge\"}\n{\"start\":\"00:00:00\",\"text\":\"speech\"}\n",
        );
        assert!(!should_reenter_analysis_output(
            None,
            &path,
            vocab::HANDLER_TRANSCRIBE
        ));

        // Speech after a row that holds none is still speech: the file stays.
        write(
            &path,
            "{\"raw\":\"audio.wav\"}\n{\"topics\":\"meeting\"}\n{\"start\":\"00:00:01\",\"text\":\"speech\"}\n",
        );
        assert!(!should_reenter_analysis_output(
            None,
            &path,
            vocab::HANDLER_TRANSCRIBE
        ));
        // Only a one-row note is replaced: a second row, with or without
        // speech, is another program's content, and the file stays.
        for kept in [
            "{\"raw\":\"audio.wav\"}\n{\"topics\":\"meeting\"}\n",
            "{\"raw\":\"audio.wav\"}\nnot json\n",
            "{\"granola\":{\"id\":\"note\"},\"raw\":\"audio.wav\"}\n",
            "[\"raw\"]\n",
        ] {
            write(&path, kept);
            assert!(
                !should_reenter_analysis_output(None, &path, vocab::HANDLER_TRANSCRIBE),
                "{kept}"
            );
        }
        // Blank lines around the one row are not rows, and an empty file
        // holds nothing to keep.
        for note in ["\n{\"raw\":\"audio.wav\"}\n\n", "", "\n"] {
            write(&path, note);
            assert!(
                should_reenter_analysis_output(None, &path, vocab::HANDLER_TRANSCRIBE),
                "{note:?}"
            );
        }
        // A record past what a header read takes in (64 KB) is still a record.
        let long = json!({
            "raw": "audio.wav",
            "sound_tags": "x".repeat(70 * 1024),
            "_solstone_processing": {"state": vocab::STATE_EMPTY, "handler": vocab::HANDLER_TRANSCRIBE},
        });
        write(&path, &format!("{long}\n"));
        assert!(!should_reenter_analysis_output(
            None,
            &path,
            vocab::HANDLER_TRANSCRIBE
        ));

        let empty = json!({
            "state": vocab::STATE_EMPTY,
            "handler": vocab::HANDLER_TRANSCRIBE,
        });
        write(&path, "{\"raw\":\"audio.wav\"}\n");
        assert!(!should_reenter_analysis_output(
            Some(&empty),
            &path,
            vocab::HANDLER_TRANSCRIBE
        ));
        fs::remove_file(path).expect("remove sidecar");
    }

    #[test]
    fn retryable_depict_failures_follow_the_same_bound() {
        let path = temporary_path("depict-attempts");
        write(&path, "{}\n");
        let retryable = json!({
            "state": vocab::STATE_FAILED,
            "handler": vocab::HANDLER_DEPICT,
            "attempts": 2,
        });
        assert!(should_reenter_analysis_output(
            Some(&retryable),
            &path,
            vocab::HANDLER_DEPICT
        ));

        let exhausted = json!({
            "state": vocab::STATE_FAILED,
            "handler": vocab::HANDLER_DEPICT,
            "attempts": 3,
        });
        assert!(!should_reenter_analysis_output(
            Some(&exhausted),
            &path,
            vocab::HANDLER_DEPICT
        ));

        let corrupt = json!({
            "state": vocab::STATE_FAILED,
            "handler": vocab::HANDLER_DEPICT,
            "reason_code": vocab::REASON_CORRUPT_INPUT,
            "attempts": 0,
        });
        assert!(!should_reenter_analysis_output(
            Some(&corrupt),
            &path,
            vocab::HANDLER_DEPICT
        ));
        fs::remove_file(path).expect("remove sidecar");
    }

    #[test]
    fn recordless_depict_outputs_reenter_only_without_text_row() {
        let path = temporary_path("depict-recordless");
        write(&path, "{\"raw\":\"photo.png\",\"kind\":\"image\"}\n");
        assert!(should_reenter_analysis_output(
            None,
            &path,
            vocab::HANDLER_DEPICT
        ));

        write(
            &path,
            "{\"raw\":\"photo.png\",\"kind\":\"image\"}\n{\"start\":\"00:00:00\",\"text\":\"caption\"}\n",
        );
        assert!(!should_reenter_analysis_output(
            None,
            &path,
            vocab::HANDLER_DEPICT
        ));
        fs::remove_file(path).expect("remove sidecar");
    }

    /// A header row followed by one message row that alone runs past the old
    /// header-sized window.
    #[test]
    fn row_key_is_found_in_a_row_longer_than_the_header_bound() {
        let path = temporary_path("long-row");
        let text = "a".repeat(3 * vocab::MAX_FIRST_ROW_BYTES);
        write(
            &path,
            &format!(
                "{{\"imported\":{{\"id\":\"x\"}}}}\n{}\n",
                json!({"start": "00:00:00", "speaker": "Human", "text": text})
            ),
        );
        assert!(jsonl_has_row_with_key(
            &path,
            vocab::AUDIO_TRANSCRIPT_ROW_KEY
        ));
        assert!(!jsonl_has_row_with_key(&path, "missing"));
        fs::remove_file(path).expect("remove sidecar");
    }

    /// Short rows, but a multi-byte character straddles the old window's last byte.
    #[test]
    fn row_key_is_found_when_a_later_row_splits_a_character_at_the_bound() {
        let path = temporary_path("split-char");
        let bound = vocab::MAX_FIRST_ROW_BYTES;
        let mut contents = format!(
            "{{\"imported\":{{\"id\":\"x\"}}}}\n{}\n",
            json!({"start": "00:00:00", "text": "hi"})
        );
        let filler = format!(
            "{}\n",
            json!({"start": "00:00:01", "text": "b".repeat(1000)})
        );
        while contents.len() + filler.len() < bound - 2000 {
            contents.push_str(&filler);
        }
        // Pad the last row so its four-byte character begins two bytes before the bound.
        let lead = "{\"start\":\"00:00:02\",\"text\":\"";
        let pad = "c".repeat(bound - 2 - contents.len() - lead.len());
        contents.push_str(&format!("{lead}{pad}\u{1F600}\"}}\n"));
        assert!(contents.len() > bound);
        assert!(!contents.is_char_boundary(bound));
        write(&path, &contents);
        assert!(jsonl_has_row_with_key(
            &path,
            vocab::AUDIO_TRANSCRIPT_ROW_KEY
        ));
        fs::remove_file(path).expect("remove sidecar");
    }

    #[test]
    fn row_key_evidence_reads_only_the_first_two_nonblank_rows() {
        let path = temporary_path("rows");
        let cases: [(&str, bool); 9] = [
            ("\n  \n{}\n\n{\"start\":0}\n", true),
            ("{}\n{}\n{\"start\":0}\n", false),
            ("not-json\n{\"start\":0}\n", true),
            ("[\"start\"]\n{\"other\":{\"start\":0}}\n", false),
            ("{\"start\":0} trailing\n", false),
            ("{\"start\":0}{\"start\":1}\n", false),
            ("{\"start\":0,\"text\":\"cut", false),
            ("{\"text\":\"cut\n{\"start\":0}\n", true),
            ("{\"start\":0}", true),
        ];
        for (contents, expected) in cases {
            write(&path, contents);
            assert_eq!(
                jsonl_has_row_with_key(&path, vocab::AUDIO_TRANSCRIPT_ROW_KEY),
                expected,
                "{contents:?}"
            );
        }
        fs::remove_file(&path).expect("remove sidecar");
        assert!(!jsonl_has_row_with_key(
            &path,
            vocab::AUDIO_TRANSCRIPT_ROW_KEY
        ));
    }

    #[test]
    fn non_object_header_record_is_recordless() {
        let path = temporary_path("invalid-record");
        write(&path, "{\"_solstone_processing\":[]}\n");
        assert_eq!(read_processing_record_header(&path), None);
        assert!(should_reenter_analysis_output(
            read_processing_record_header(&path).as_ref(),
            &path,
            vocab::HANDLER_DESCRIBE
        ));
        fs::remove_file(path).expect("remove sidecar");
    }

    #[test]
    fn transcribe_output_is_known_by_its_header_not_its_name() {
        // Header captured from a phone journal's `note-0.jsonl`.
        let segment = reserve_temp_path("solstone-processing-record-transcribe-output");
        fs::create_dir(&segment).expect("create segment");
        let transcript = segment.join("note-0.jsonl");
        write(
            &transcript,
            concat!(
                r#"{"raw":"note-0.wav","backend":"parakeet-cpp","duration":11.05,"_solstone_processing":{"schema":"solstone.processing.v1","state":"analyzed","reason_code":"ok","handler":"transcribe","input_size":353678,"attempted_at":"2026-10-24T15:46:08Z"}}"#,
                "\n",
                r#"{"start":"14:00:00","text":"Maya checked the orchard irrigation pump this morning."}"#,
                "\n",
            ),
        );
        assert!(is_transcribe_output(&transcript));

        let described = segment.join("camera.jsonl");
        write(
            &described,
            "{\"_solstone_processing\":{\"schema\":\"solstone.processing.v1\",\"state\":\"analyzed\",\"handler\":\"describe\"}}\n",
        );
        assert!(!is_transcribe_output(&described));

        let unrelated = segment.join("events.jsonl");
        write(
            &unrelated,
            "{\"start\":\"14:00:00\",\"text\":\"handler transcribe\"}\n",
        );
        assert!(!is_transcribe_output(&unrelated));

        let not_jsonl = transcript.with_extension("txt");
        fs::copy(&transcript, &not_jsonl).expect("copy transcript");
        assert!(!is_transcribe_output(&not_jsonl));
        assert!(!is_transcribe_output(&segment.join("absent.jsonl")));
        fs::remove_dir_all(segment).expect("remove segment");
    }

    #[test]
    fn a_transcript_from_before_the_processing_record_counts_beside_its_recording() {
        // Header shape captured from an owner journal's January `capture.jsonl`,
        // written before transcribe kept a processing record.
        let segment = reserve_temp_path("solstone-processing-record-legacy-transcript");
        fs::create_dir(&segment).expect("create segment");
        let transcript = segment.join("capture.jsonl");
        write(
            &transcript,
            concat!(
                r#"{"raw":"capture.m4a","model":"medium.en","device":"cuda","compute_type":"float32","topics":"pump, orchard","setting":"workplace"}"#,
                "\n",
                r#"{"start":"09:37:32","text":"Maya checked the orchard irrigation pump."}"#,
                "\n",
            ),
        );
        let recording = segment.join("capture.m4a");
        write(&recording, "audio");
        assert!(is_transcribe_output(&transcript));

        fs::remove_file(&recording).expect("remove recording");
        assert!(!is_transcribe_output(&transcript));

        let video = segment.join("capture.mov");
        write(&video, "video");
        assert!(!is_transcribe_output(&transcript));
        fs::remove_file(&video).expect("remove video");

        let rows_only = segment.join("note.jsonl");
        write(
            &rows_only,
            "{\"start\":\"14:00:00\",\"text\":\"not a transcript\"}\n",
        );
        write(&segment.join("note.wav"), "audio");
        assert!(!is_transcribe_output(&rows_only));

        let header_only = segment.join("noise.jsonl");
        write(
            &header_only,
            "{\"raw\":\"noise.flac\",\"model\":\"medium.en\"}\n",
        );
        write(&segment.join("noise.flac"), "audio");
        assert!(!is_transcribe_output(&header_only));
        fs::remove_dir_all(segment).expect("remove segment");
    }

    fn reference_is_transcribe_output(path: &Path) -> bool {
        use std::io::{BufRead, BufReader, Read};

        if path.extension().and_then(|extension| extension.to_str()) != Some("jsonl") {
            return false;
        }
        let Ok(file) = fs::File::open(path) else {
            return false;
        };
        let mut line = Vec::new();
        if BufReader::new(file.take(vocab::MAX_FIRST_ROW_BYTES as u64))
            .read_until(b'\n', &mut line)
            .is_err()
        {
            return false;
        }
        let Some(header) = serde_json::from_slice::<serde_json::Value>(line.trim_ascii_end())
            .ok()
            .and_then(|value| match value {
                serde_json::Value::Object(header) => Some(header),
                _ => None,
            })
        else {
            return false;
        };
        if header.contains_key("_solstone_processing") {
            return super::header_names_transcribe(&header);
        }
        super::header_is_early_transcribe(&header)
            && super::sound_beside(path)
            && jsonl_has_row_with_key(path, vocab::AUDIO_TRANSCRIPT_ROW_KEY)
    }

    #[test]
    fn transcribe_output_fast_path_matches_reference_across_edges_and_boundaries() {
        let segment = reserve_temp_path("solstone-processing-record-transcribe-parity");
        fs::create_dir(&segment).expect("create segment");

        // Common non-transcribe sidecars.
        let location = segment.join("location.jsonl");
        write(&location, r#"{"lat":40.0,"lon":-105.2,"ts":1700000000}"#);
        assert!(!is_transcribe_output(&location));
        assert_eq!(
            is_transcribe_output(&location),
            reference_is_transcribe_output(&location)
        );

        let events = segment.join("events.jsonl");
        write(&events, "{\"event\":\"ingest\",\"ts\":1700000000}\n");
        assert!(!is_transcribe_output(&events));
        assert_eq!(
            is_transcribe_output(&events),
            reference_is_transcribe_output(&events)
        );

        // Unicode-escaped `_solstone_processing` header key.
        let escaped_proc = segment.join("escaped-proc.jsonl");
        write(
            &escaped_proc,
            "{\"\\u005fsolstone_processing\":{\"handler\":\"transcribe\"}}\n",
        );
        assert!(is_transcribe_output(&escaped_proc));
        assert_eq!(
            is_transcribe_output(&escaped_proc),
            reference_is_transcribe_output(&escaped_proc)
        );

        // Unicode-escaped `model` header key beside a recording + speech row.
        let escaped_model = segment.join("escaped-model.jsonl");
        write(
            &escaped_model,
            "{\"\\u006dodel\":\"medium.en\"}\n{\"start\":\"00:00:00\",\"text\":\"hi\"}\n",
        );
        write(&segment.join("escaped-model.wav"), "audio");
        assert!(is_transcribe_output(&escaped_model));
        assert_eq!(
            is_transcribe_output(&escaped_model),
            reference_is_transcribe_output(&escaped_model)
        );

        // Non-UTF-8 bytes, both without and with `b"model"`.
        let bad_utf8_plain = segment.join("bad-utf8-plain.jsonl");
        fs::write(&bad_utf8_plain, b"{\"x\":\"\xff\xfe\"}\n").expect("write bad utf8");
        assert!(!is_transcribe_output(&bad_utf8_plain));
        assert_eq!(
            is_transcribe_output(&bad_utf8_plain),
            reference_is_transcribe_output(&bad_utf8_plain)
        );

        let bad_utf8_model = segment.join("bad-utf8-model.jsonl");
        fs::write(&bad_utf8_model, b"{\"model\":\"\xff\xfe\"}\n").expect("write bad utf8");
        assert!(!is_transcribe_output(&bad_utf8_model));
        assert_eq!(
            is_transcribe_output(&bad_utf8_model),
            reference_is_transcribe_output(&bad_utf8_model)
        );

        // Multi-chunk spill past the 4096-byte stack buffer, key starting past byte 4096.
        let spill = segment.join("spill.jsonl");
        let pad = "a".repeat(4200);
        write(
            &spill,
            &format!(
                "{{\"pad\":\"{pad}\",\"_solstone_processing\":{{\"handler\":\"transcribe\"}}}}\n"
            ),
        );
        assert!(is_transcribe_output(&spill));
        assert_eq!(
            is_transcribe_output(&spill),
            reference_is_transcribe_output(&spill)
        );

        // Exact `MAX_FIRST_ROW_BYTES` (65536) with no trailing newline -> true.
        let prefix = "{\"pad\":\"";
        let suffix = "\",\"_solstone_processing\":{\"handler\":\"transcribe\"}}";
        let exact_pad_len = vocab::MAX_FIRST_ROW_BYTES - prefix.len() - suffix.len();
        let exact_line = format!("{prefix}{}{suffix}", "x".repeat(exact_pad_len));
        assert_eq!(exact_line.len(), vocab::MAX_FIRST_ROW_BYTES);
        let exact_path = segment.join("exact-bound.jsonl");
        write(&exact_path, &exact_line);
        assert!(is_transcribe_output(&exact_path));
        assert_eq!(
            is_transcribe_output(&exact_path),
            reference_is_transcribe_output(&exact_path)
        );

        // `MAX_FIRST_ROW_BYTES + 1` (65537) negative twin -> false.
        let over_line = format!("{prefix}{}{suffix}", "x".repeat(exact_pad_len + 1));
        assert_eq!(over_line.len(), vocab::MAX_FIRST_ROW_BYTES + 1);
        let over_path = segment.join("over-bound.jsonl");
        write(&over_path, &over_line);
        assert!(!is_transcribe_output(&over_path));
        assert_eq!(
            is_transcribe_output(&over_path),
            reference_is_transcribe_output(&over_path)
        );

        fs::remove_dir_all(segment).expect("remove segment");
    }
}

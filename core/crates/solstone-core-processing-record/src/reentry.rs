// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Bounded JSONL evidence reads and analysis-output re-entry decisions.

use std::fmt;
use std::fs::File;
use std::io::{BufRead, BufReader, Cursor, Read};
use std::path::{Path, PathBuf};

use serde::de::{self, DeserializeSeed, Deserializer, IgnoredAny, MapAccess, Visitor};
use serde_json::Value;

use crate::rows::{LeadingRow, MultiLeadingRow, read_leading_rows, read_leading_rows_multi};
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
    let file = File::open(path).ok()?;
    let mut inline = [0u8; 4096];
    let mut spilled = Vec::new();
    let line = read_first_line_bounded(file, &mut inline, &mut spilled).ok()?;
    let body = line.strip_suffix(b"\n")?;
    let header = std::str::from_utf8(body).ok()?;
    let header @ Value::Object(_) = serde_json::from_str(header).ok()? else {
        return None;
    };
    Some(header)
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
    is_transcribe_output_with_sound_beside(path, || sound_beside(path))
}

/// Like [`is_transcribe_output`], using a caller-supplied `sound_beside` check
/// so callers holding a directory listing avoid extra filesystem stats while
/// retaining the line-1 needle fast path for non-transcript JSONLs.
pub fn is_transcribe_output_with_sound_beside(
    path: &Path,
    sound_beside_fn: impl FnOnce() -> bool,
) -> bool {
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
        && sound_beside_fn()
        && jsonl_has_row_with_key(path, vocab::AUDIO_TRANSCRIPT_ROW_KEY)
}

/// Leading metadata and row-key evidence extracted from a JSONL sidecar in one
/// file open.
#[derive(Clone, Debug, PartialEq)]
pub struct LeadingOutputEvidence {
    /// Exact case-sensitive `.jsonl` extension check matching [`is_transcribe_output`].
    pub is_jsonl_ext: bool,
    /// `_solstone_processing` object from raw line 1, matching [`read_processing_record_header`].
    pub header_record: Option<Value>,
    /// String value of `"raw"` from raw line 1 when bounded by `MAX_FIRST_ROW_BYTES` and newline-terminated.
    pub header_raw: Option<String>,
    /// Whether raw line 1 (within `MAX_FIRST_ROW_BYTES`, trimmed) has a `_solstone_processing` key.
    pub header_has_processing_key: bool,
    /// Whether raw line 1 carries transcribe's `_solstone_processing` record.
    pub header_names_transcribe: bool,
    /// Whether raw line 1 matches [`header_is_early_transcribe`].
    pub header_is_early_transcribe: bool,
    /// `_solstone_processing` object from the first nonblank line when that line
    /// terminates cleanly within `MAX_FIRST_ROW_BYTES` bytes from offset 0.
    pub first_nonblank_record: Option<Value>,
    /// Whether either of the first two nonblank rows carries `vocab::AUDIO_TRANSCRIPT_ROW_KEY`.
    pub has_audio_transcript_row: bool,
    /// Whether either of the first two nonblank rows carries `"granola"`.
    pub has_granola_row: bool,
    /// Whether either of the first two nonblank rows carries `vocab::SCREEN_ANALYSIS_ROW_KEY`.
    pub has_screen_analysis_row: bool,
    /// Whether either of the first two nonblank rows carries `vocab::IMAGE_ANALYSIS_ROW_KEY`.
    pub has_image_analysis_row: bool,
}

impl LeadingOutputEvidence {
    /// Whether this output holds spoken words or an imported note's own,
    /// matching [`holds_speech`].
    pub fn holds_speech(&self) -> bool {
        self.header_record
            .as_ref()
            .is_none_or(|record| record["handler"] != vocab::HANDLER_DEPICT)
            && (self.has_audio_transcript_row || self.has_granola_row)
    }

    /// Whether transcribe wrote this file, matching [`is_transcribe_output`]
    /// with a caller-supplied `sound_beside` check.
    pub fn is_transcribe_output_with(&self, sound_beside_fn: impl FnOnce() -> bool) -> bool {
        if !self.is_jsonl_ext {
            return false;
        }
        if self.header_has_processing_key {
            return self.header_names_transcribe;
        }
        self.header_is_early_transcribe && sound_beside_fn() && self.has_audio_transcript_row
    }

    /// Whether either of the first two nonblank rows carries `handler`'s
    /// analysis row key.
    pub fn has_handler_row(&self, handler: &str) -> bool {
        match handler {
            vocab::HANDLER_TRANSCRIBE => self.has_audio_transcript_row,
            vocab::HANDLER_DESCRIBE => self.has_screen_analysis_row,
            vocab::HANDLER_DEPICT => self.has_image_analysis_row,
            _ => false,
        }
    }
}

#[derive(Default)]
struct ParsedHeaderLine {
    record: Option<Value>,
    raw: Option<String>,
    has_processing_key: bool,
    has_model_key: bool,
    has_start: bool,
    has_granola: bool,
    has_timestamp: bool,
    has_text: bool,
}

impl ParsedHeaderLine {
    fn names_transcribe(&self) -> bool {
        self.record
            .as_ref()
            .and_then(|record| record.get("handler"))
            .and_then(Value::as_str)
            == Some(vocab::HANDLER_TRANSCRIBE)
    }

    fn is_early_transcribe(&self) -> bool {
        !self.has_processing_key && self.has_model_key && !self.has_start
    }
}

#[derive(Clone, Copy)]
enum HeaderFieldKey {
    Processing,
    Raw,
    Model,
    Start,
    Granola,
    Timestamp,
    Text,
    Other,
}

struct HeaderFieldKeyProbe;

impl<'de> DeserializeSeed<'de> for HeaderFieldKeyProbe {
    type Value = HeaderFieldKey;

    fn deserialize<D: Deserializer<'de>>(
        self,
        deserializer: D,
    ) -> Result<HeaderFieldKey, D::Error> {
        deserializer.deserialize_str(self)
    }
}

impl<'de> Visitor<'de> for HeaderFieldKeyProbe {
    type Value = HeaderFieldKey;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a JSON object key")
    }

    fn visit_str<E: de::Error>(self, key: &str) -> Result<HeaderFieldKey, E> {
        Ok(match key {
            "_solstone_processing" => HeaderFieldKey::Processing,
            "raw" => HeaderFieldKey::Raw,
            "model" => HeaderFieldKey::Model,
            vocab::AUDIO_TRANSCRIPT_ROW_KEY => HeaderFieldKey::Start,
            "granola" => HeaderFieldKey::Granola,
            vocab::SCREEN_ANALYSIS_ROW_KEY => HeaderFieldKey::Timestamp,
            vocab::IMAGE_ANALYSIS_ROW_KEY => HeaderFieldKey::Text,
            _ => HeaderFieldKey::Other,
        })
    }
}

struct HeaderLineProbe;

impl<'de> DeserializeSeed<'de> for HeaderLineProbe {
    type Value = ParsedHeaderLine;

    fn deserialize<D: Deserializer<'de>>(
        self,
        deserializer: D,
    ) -> Result<ParsedHeaderLine, D::Error> {
        deserializer.deserialize_map(self)
    }
}

impl<'de> Visitor<'de> for HeaderLineProbe {
    type Value = ParsedHeaderLine;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a JSON header object")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<ParsedHeaderLine, A::Error> {
        let mut out = ParsedHeaderLine::default();
        while let Some(key) = map.next_key_seed(HeaderFieldKeyProbe)? {
            match key {
                HeaderFieldKey::Processing => {
                    out.has_processing_key = true;
                    out.record = Some(map.next_value::<Value>()?).filter(Value::is_object);
                }
                HeaderFieldKey::Raw => {
                    out.raw = match map.next_value::<Value>()? {
                        Value::String(s) => Some(s),
                        _ => None,
                    };
                }
                HeaderFieldKey::Model => {
                    out.has_model_key = true;
                    map.next_value::<IgnoredAny>()?;
                }
                HeaderFieldKey::Start => {
                    out.has_start = true;
                    map.next_value::<IgnoredAny>()?;
                }
                HeaderFieldKey::Granola => {
                    out.has_granola = true;
                    map.next_value::<IgnoredAny>()?;
                }
                HeaderFieldKey::Timestamp => {
                    out.has_timestamp = true;
                    map.next_value::<IgnoredAny>()?;
                }
                HeaderFieldKey::Text => {
                    out.has_text = true;
                    map.next_value::<IgnoredAny>()?;
                }
                HeaderFieldKey::Other => {
                    map.next_value::<IgnoredAny>()?;
                }
            }
        }
        Ok(out)
    }
}

fn parse_header_line_bytes(bytes: &[u8]) -> Option<ParsedHeaderLine> {
    let text = std::str::from_utf8(bytes).ok()?;
    let mut deserializer = serde_json::Deserializer::from_str(text);
    HeaderLineProbe
        .deserialize(&mut deserializer)
        .and_then(|parsed| deserializer.end().map(|()| parsed))
        .ok()
}

/// Inspect a JSONL sidecar's header and first two nonblank rows in a single
/// file open. Returns `None` if opening or reading the first chunk fails;
/// read errors after line 1 preserve valid line-1 header fields with `false`
/// row-2 flags.
pub fn inspect_leading_output(path: &Path) -> Option<LeadingOutputEvidence> {
    let is_jsonl_ext = path.extension().and_then(|extension| extension.to_str()) == Some("jsonl");
    let file = File::open(path).ok()?;
    let mut reader = BufReader::new(file);
    let buf = reader.fill_buf().ok()?;
    if buf.is_empty() {
        return Some(LeadingOutputEvidence {
            is_jsonl_ext,
            header_record: None,
            header_raw: None,
            header_has_processing_key: false,
            header_names_transcribe: false,
            header_is_early_transcribe: false,
            first_nonblank_record: None,
            has_audio_transcript_row: false,
            has_granola_row: false,
            has_screen_analysis_row: false,
            has_image_analysis_row: false,
        });
    }

    // Fast path (~99.9% of sidecars): raw line 1 ends with `\n` within the
    // initial 8 KiB buffer and is nonblank ASCII/UTF-8 text.
    if let Some(nl) = buf.iter().position(|&byte| byte == b'\n')
        && nl < vocab::MAX_FIRST_ROW_BYTES
    {
        let raw_line1 = &buf[..nl];
        let is_blank_json = raw_line1
            .iter()
            .all(|byte| matches!(byte, b' ' | b'\t' | b'\r'));
        let is_blank_trim = std::str::from_utf8(raw_line1)
            .ok()
            .is_some_and(|s| s.trim().is_empty());
        if !is_blank_json && !is_blank_trim {
            let strict = parse_header_line_bytes(raw_line1);
            let trimmed = raw_line1.trim_ascii_end();
            let owned_transcribe_header = if strict.is_none() && trimmed.len() != raw_line1.len() {
                parse_header_line_bytes(trimmed)
            } else {
                None
            };
            let th = strict.as_ref().or(owned_transcribe_header.as_ref());

            let mut ev = LeadingOutputEvidence {
                is_jsonl_ext,
                header_record: strict.as_ref().and_then(|p| p.record.clone()),
                header_raw: strict.as_ref().and_then(|p| p.raw.clone()),
                header_has_processing_key: th.is_some_and(|p| p.has_processing_key),
                header_names_transcribe: th.is_some_and(ParsedHeaderLine::names_transcribe),
                header_is_early_transcribe: th.is_some_and(ParsedHeaderLine::is_early_transcribe),
                first_nonblank_record: strict.as_ref().and_then(|p| p.record.clone()),
                has_audio_transcript_row: strict.as_ref().is_some_and(|p| p.has_start),
                has_granola_row: strict.as_ref().is_some_and(|p| p.has_granola),
                has_screen_analysis_row: strict.as_ref().is_some_and(|p| p.has_timestamp),
                has_image_analysis_row: strict.as_ref().is_some_and(|p| p.has_text),
            };
            reader.consume(nl + 1);

            if let Ok(rows) = read_leading_rows_multi(&mut reader, 1) {
                for row in rows {
                    if let MultiLeadingRow::Object(keys) = row {
                        ev.has_audio_transcript_row |= keys.has_start;
                        ev.has_granola_row |= keys.has_granola;
                        ev.has_screen_analysis_row |= keys.has_timestamp;
                        ev.has_image_analysis_row |= keys.has_text;
                    }
                }
            }
            return Some(ev);
        }
    }

    // General path (line 1 > 8 KiB, EOF without `\n`, or leading blank line):
    // buffer up to `MAX_FIRST_ROW_BYTES` bytes until we have seen both raw line 1
    // and the first nonblank line, then stream the chained prefix + reader into
    // `read_leading_rows_multi` so arbitrarily long lines and split UTF-8 stay exact.
    let mut prefix = Vec::new();
    let mut first_nl: Option<usize> = None;
    let mut first_nonblank_done = false;
    let mut scan_line_start = 0usize;
    let mut hit_eof = false;

    while prefix.len() < vocab::MAX_FIRST_ROW_BYTES {
        let buf = match reader.fill_buf() {
            Ok(b) => b,
            Err(_) if first_nl.is_some() => break,
            Err(_) => return None,
        };
        if buf.is_empty() {
            hit_eof = true;
            break;
        }
        let remaining = vocab::MAX_FIRST_ROW_BYTES - prefix.len();
        let take = buf.len().min(remaining);
        let old_len = prefix.len();
        prefix.extend_from_slice(&buf[..take]);
        reader.consume(take);

        // Scan newly added bytes for newlines to see if raw line 1 and the
        // first nonblank line have finished.
        let mut cursor = old_len;
        while let Some(rel_nl) = prefix[cursor..].iter().position(|&b| b == b'\n') {
            let nl_pos = cursor + rel_nl;
            if first_nl.is_none() {
                first_nl = Some(nl_pos);
            }
            if !first_nonblank_done {
                let line = &prefix[scan_line_start..nl_pos];
                let is_blank = std::str::from_utf8(line)
                    .ok()
                    .is_some_and(|s| s.trim().is_empty());
                if !is_blank {
                    first_nonblank_done = true;
                }
                scan_line_start = nl_pos + 1;
            }
            cursor = nl_pos + 1;
            if first_nl.is_some() && first_nonblank_done {
                break;
            }
        }
        if first_nl.is_some() && first_nonblank_done {
            break;
        }
    }
    if !hit_eof && !first_nonblank_done && reader.fill_buf().is_ok_and(|buf| buf.is_empty()) {
        hit_eof = true;
    }

    // Raw line 1 header semantics:
    // - `read_jsonl_header`: requires `b'\n'` within `MAX_FIRST_ROW_BYTES`.
    // - `is_transcribe_output`: reads up to `MAX_FIRST_ROW_BYTES` stopping at `b'\n'` or EOF, trims ASCII end.
    let strict_line1 = first_nl.and_then(|nl| parse_header_line_bytes(&prefix[..nl]));
    let transcribe_slice = match first_nl {
        Some(nl) => &prefix[..nl],
        None => &prefix[..],
    };
    let transcribe_line1 = parse_header_line_bytes(transcribe_slice.trim_ascii_end());

    // First nonblank line record within `MAX_FIRST_ROW_BYTES` (bounded per `vocab::MAX_FIRST_ROW_BYTES`).
    let mut first_nonblank_record = None;
    let mut line_start = 0usize;
    while line_start < prefix.len() {
        if let Some(rel_nl) = prefix[line_start..].iter().position(|&b| b == b'\n') {
            let line = &prefix[line_start..line_start + rel_nl];
            line_start += rel_nl + 1;
            let Ok(text) = std::str::from_utf8(line) else {
                break;
            };
            if text.trim().is_empty() {
                continue;
            }
            first_nonblank_record = parse_header_line_bytes(line).and_then(|p| p.record);
            break;
        } else {
            // Trailing line with no `\n`: only complete if we reached EOF before hitting the 64 KiB cap.
            if hit_eof {
                let line = &prefix[line_start..];
                if let Ok(text) = std::str::from_utf8(line)
                    && !text.trim().is_empty()
                {
                    first_nonblank_record = parse_header_line_bytes(line).and_then(|p| p.record);
                }
            }
            break;
        }
    }

    let mut ev = LeadingOutputEvidence {
        is_jsonl_ext,
        header_record: strict_line1.as_ref().and_then(|p| p.record.clone()),
        header_raw: strict_line1.as_ref().and_then(|p| p.raw.clone()),
        header_has_processing_key: transcribe_line1
            .as_ref()
            .is_some_and(|p| p.has_processing_key),
        header_names_transcribe: transcribe_line1
            .as_ref()
            .is_some_and(ParsedHeaderLine::names_transcribe),
        header_is_early_transcribe: transcribe_line1
            .as_ref()
            .is_some_and(ParsedHeaderLine::is_early_transcribe),
        first_nonblank_record,
        has_audio_transcript_row: false,
        has_granola_row: false,
        has_screen_analysis_row: false,
        has_image_analysis_row: false,
    };

    // Read rows one at a time so a read error on row 2 preserves row 1's flags.
    let mut chained = Cursor::new(prefix).chain(&mut reader);
    for _ in 0..2 {
        match read_leading_rows_multi(&mut chained, 1) {
            Ok(rows) if rows.is_empty() => break,
            Ok(rows) => {
                for row in rows {
                    if let MultiLeadingRow::Object(keys) = row {
                        ev.has_audio_transcript_row |= keys.has_start;
                        ev.has_granola_row |= keys.has_granola;
                        ev.has_screen_analysis_row |= keys.has_timestamp;
                        ev.has_image_analysis_row |= keys.has_text;
                    }
                }
            }
            Err(_) => break,
        }
    }

    Some(ev)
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

/// Like [`should_reenter_analysis_output`], answering from pre-inspected
/// [`LeadingOutputEvidence`] (or `None` when `output_path` could not be opened)
/// so callers avoid re-opening the sidecar.
pub fn should_reenter_analysis_output_with(
    evidence: Option<&LeadingOutputEvidence>,
    record: Option<&Value>,
    output_path: &Path,
    handler: &str,
) -> bool {
    if handler == vocab::HANDLER_DESCRIBE {
        if evidence.is_some_and(LeadingOutputEvidence::holds_speech) {
            return false;
        }
        let state = record
            .and_then(|record| record.get("state"))
            .and_then(Value::as_str);
        if state == Some(vocab::STATE_FAILED) {
            return record.is_some_and(|record| !is_failure_exhausted(record));
        }
        return state != Some(vocab::STATE_EMPTY)
            && !evidence.is_some_and(|ev| ev.has_screen_analysis_row);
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
        && analysis_row_key(handler).is_some()
        && !evidence.is_some_and(|ev| ev.has_handler_row(handler))
        && (handler != vocab::HANDLER_TRANSCRIBE || is_header_only_note(output_path))
}

/// Like [`outputs_naming`], checking caller-supplied candidate paths through
/// `inspect` without re-listing `raw`'s parent directory or re-opening each
/// candidate multiple times.
pub fn outputs_naming_in(
    raw: &Path,
    candidates: &[PathBuf],
    mut inspect: impl FnMut(&Path) -> Option<LeadingOutputEvidence>,
) -> Vec<PathBuf> {
    let Some(name) = raw.file_name().and_then(|name| name.to_str()) else {
        return Vec::new();
    };
    let own = raw.with_extension("jsonl");
    candidates
        .iter()
        .filter(|path| {
            **path != own
                && path
                    .file_name()
                    .and_then(|name| name.to_str()?.strip_suffix(".jsonl")?.strip_suffix("audio"))
                    .is_some_and(|before| before.is_empty() || before.ends_with('_'))
                && inspect(path).is_some_and(|ev| {
                    ev.header_raw.as_deref() == Some(name)
                        && ev.has_audio_transcript_row
                        && !should_reenter_analysis_output_with(
                            Some(&ev),
                            ev.header_record.as_ref(),
                            path,
                            vocab::HANDLER_TRANSCRIBE,
                        )
                })
        })
        .cloned()
        .collect()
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

    use serde_json::{Value, json};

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

    fn reference_holds_speech(path: &Path) -> bool {
        let header = fs::File::open(path)
            .ok()
            .and_then(|mut file| super::read_jsonl_header_from(&mut file))
            .and_then(|h| {
                h.get("_solstone_processing")
                    .filter(|v| v.is_object())
                    .cloned()
            });
        header.is_none_or(|record| record["handler"] != vocab::HANDLER_DEPICT)
            && [vocab::AUDIO_TRANSCRIPT_ROW_KEY, "granola"]
                .iter()
                .any(|key| jsonl_has_row_with_key(path, key))
    }

    #[test]
    fn leading_output_evidence_matches_independent_references_across_edges() {
        let segment = reserve_temp_path("solstone-processing-record-leading-evidence");
        fs::create_dir(&segment).expect("create segment");

        // Prepare companion audio files for early-transcribe cases.
        write(&segment.join("early_with_sound.wav"), "audio");

        let exact_header_pad = {
            let lead = "{\"pad\":\"";
            let tail =
                "\",\"_solstone_processing\":{\"handler\":\"transcribe\",\"state\":\"analyzed\"}}";
            // Put `\n` at byte index 65535 (total 65536 bytes including `\n`).
            let pad = vocab::MAX_FIRST_ROW_BYTES - 1 - lead.len() - tail.len();
            format!("{lead}{}{tail}\n{{\"start\":0}}\n", "a".repeat(pad))
        };
        assert_eq!(
            exact_header_pad.find('\n'),
            Some(vocab::MAX_FIRST_ROW_BYTES - 1)
        );

        let over_header_pad = {
            let lead = "{\"pad\":\"";
            let tail =
                "\",\"_solstone_processing\":{\"handler\":\"transcribe\",\"state\":\"analyzed\"}}";
            // Put `\n` at byte index 65536 (past 64 KiB bound).
            let pad = vocab::MAX_FIRST_ROW_BYTES - lead.len() - tail.len();
            format!("{lead}{}{tail}\n{{\"start\":0}}\n", "a".repeat(pad))
        };
        assert_eq!(over_header_pad.find('\n'), Some(vocab::MAX_FIRST_ROW_BYTES));

        let exact_no_nl = {
            let lead = "{\"pad\":\"";
            let tail =
                "\",\"_solstone_processing\":{\"handler\":\"transcribe\",\"state\":\"empty\"}}";
            let pad = vocab::MAX_FIRST_ROW_BYTES - lead.len() - tail.len();
            format!("{lead}{}{tail}", "x".repeat(pad))
        };
        assert_eq!(exact_no_nl.len(), vocab::MAX_FIRST_ROW_BYTES);

        let long_line_with_start = format!(
            "{{\"start\":0,\"pad\":\"{}\"}}\n",
            "z".repeat(vocab::MAX_FIRST_ROW_BYTES + 1024)
        );

        let prefix_truncation_trap = format!(
            "{{}}{}garbage\n{{\"timestamp\":1.0}}\n",
            " ".repeat(vocab::MAX_FIRST_ROW_BYTES)
        );

        let cases: Vec<(&str, Vec<u8>)> = vec![
            (
                "timestamp_only.jsonl",
                b"{\"_solstone_processing\":{\"handler\":\"describe\",\"state\":\"analyzed\"}}\n{\"timestamp\":0.5,\"text\":\"screen\"}\n".to_vec(),
            ),
            (
                "frame_id_only.jsonl",
                b"{\"_solstone_processing\":{\"handler\":\"describe\",\"state\":\"analyzed\"}}\n{\"frame_id\":1}\n".to_vec(),
            ),
            (
                "text_only_depict.jsonl",
                b"{\"_solstone_processing\":{\"handler\":\"depict\",\"state\":\"analyzed\"}}\n{\"text\":\"caption\",\"start\":\"00:00:00\"}\n".to_vec(),
            ),
            (
                "start_only.jsonl",
                b"{\"raw\":\"clip.wav\",\"_solstone_processing\":{\"handler\":\"transcribe\",\"state\":\"analyzed\"}}\n{\"start\":\"00:00:00\"}\n".to_vec(),
            ),
            (
                "granola_only.jsonl",
                b"{\"granola\":{\"id\":\"g1\"}}\n".to_vec(),
            ),
            (
                "leading_blank.jsonl",
                b"\n{\"_solstone_processing\":{\"handler\":\"transcribe\",\"state\":\"empty\"}}\n{\"start\":0}\n".to_vec(),
            ),
            ("exact_nl_65535.jsonl", exact_header_pad.into_bytes()),
            ("over_nl_65536.jsonl", over_header_pad.into_bytes()),
            ("exact_no_nl.jsonl", exact_no_nl.into_bytes()),
            ("long_line_start.jsonl", long_line_with_start.into_bytes()),
            ("prefix_trap.jsonl", prefix_truncation_trap.into_bytes()),
            ("empty.jsonl", Vec::new()),
            (
                "dup_proc_non_obj.jsonl",
                b"{\"_solstone_processing\":{},\"_solstone_processing\":1,\"raw\":42}\n".to_vec(),
            ),
            (
                "non_utf8_line2.jsonl",
                b"{\"_solstone_processing\":{\"handler\":\"transcribe\",\"state\":\"empty\"}}\n\xff\xfe\n".to_vec(),
            ),
            (
                "not_jsonl.txt",
                b"{\"_solstone_processing\":{\"handler\":\"transcribe\",\"state\":\"analyzed\"}}\n{\"start\":0}\n".to_vec(),
            ),
            (
                "upper_ext.JSONL",
                b"{\"_solstone_processing\":{\"handler\":\"transcribe\",\"state\":\"analyzed\"}}\n{\"start\":0}\n".to_vec(),
            ),
            (
                "early_with_sound.jsonl",
                b"{\"raw\":\"early_with_sound.wav\",\"model\":\"small.en\"}\n{\"start\":0}\n".to_vec(),
            ),
            (
                "early_no_sound.jsonl",
                b"{\"raw\":\"early_no_sound.wav\",\"model\":\"small.en\"}\n{\"start\":0}\n".to_vec(),
            ),
            (
                "one_row_note.jsonl",
                b"{\"raw\":\"a.wav\",\"note\":\"external\"}\n".to_vec(),
            ),
            (
                "two_row_note.jsonl",
                b"{\"raw\":\"a.wav\"}\n{\"topics\":\"keep\"}\n".to_vec(),
            ),
        ];

        for (name, bytes) in cases {
            let path = segment.join(name);
            fs::write(&path, &bytes).expect("write case");

            let ref_header = fs::File::open(&path)
                .ok()
                .and_then(|mut file| super::read_jsonl_header_from(&mut file));
            assert_eq!(
                super::read_jsonl_header(&path),
                ref_header,
                "read_jsonl_header parity on {name}"
            );

            let ev = super::inspect_leading_output(&path).expect("readable file");
            let ref_record = ref_header
                .as_ref()
                .and_then(|h| h.get("_solstone_processing"))
                .filter(|v| v.is_object())
                .cloned();
            let ref_raw = ref_header
                .as_ref()
                .and_then(|h| h.get("raw"))
                .and_then(Value::as_str)
                .map(str::to_owned);

            assert_eq!(ev.header_record, ref_record, "header_record on {name}");
            assert_eq!(ev.header_raw, ref_raw, "header_raw on {name}");
            assert_eq!(
                ev.holds_speech(),
                reference_holds_speech(&path),
                "holds_speech on {name}"
            );
            assert_eq!(
                ev.is_transcribe_output_with(|| super::sound_beside(&path)),
                reference_is_transcribe_output(&path),
                "is_transcribe_output_with on {name}"
            );
            assert_eq!(
                ev.has_audio_transcript_row,
                jsonl_has_row_with_key(&path, vocab::AUDIO_TRANSCRIPT_ROW_KEY),
                "has_audio_transcript_row on {name}"
            );
            assert_eq!(
                ev.has_granola_row,
                jsonl_has_row_with_key(&path, "granola"),
                "has_granola_row on {name}"
            );
            assert_eq!(
                ev.has_screen_analysis_row,
                jsonl_has_row_with_key(&path, vocab::SCREEN_ANALYSIS_ROW_KEY),
                "has_screen_analysis_row on {name}"
            );
            assert_eq!(
                ev.has_image_analysis_row,
                jsonl_has_row_with_key(&path, vocab::IMAGE_ANALYSIS_ROW_KEY),
                "has_image_analysis_row on {name}"
            );

            // Check specific assertions for isolated keys and prefix trap.
            if name == "timestamp_only.jsonl" {
                assert!(ev.has_screen_analysis_row);
                assert!(!ev.has_audio_transcript_row);
            } else if name == "frame_id_only.jsonl" {
                assert!(!ev.has_screen_analysis_row);
            } else if name == "leading_blank.jsonl" {
                assert_eq!(ev.header_record, None);
                assert!(ev.first_nonblank_record.is_some());
                assert!(ev.has_audio_transcript_row);
            } else if name == "exact_no_nl.jsonl" {
                assert_eq!(ev.header_record, None);
                assert!(ev.first_nonblank_record.is_some());
                assert!(ev.header_names_transcribe);
            } else if name == "prefix_trap.jsonl" {
                assert_eq!(ev.header_record, None);
                assert_eq!(ev.first_nonblank_record, None);
                assert!(ev.has_screen_analysis_row);
                assert!(!ev.has_audio_transcript_row);
            } else if name == "non_utf8_line2.jsonl" {
                assert!(ev.header_record.is_some());
                assert!(ev.first_nonblank_record.is_some());
            }

            // Re-entry matrix across records (including STATE_FAILED with missing/unknown handler).
            let records: [Option<Value>; 6] = [
                None,
                ev.header_record.clone(),
                Some(json!({"state": vocab::STATE_FAILED, "attempts": 1})),
                Some(json!({"state": vocab::STATE_FAILED, "handler": "other", "attempts": 1})),
                Some(
                    json!({"state": vocab::STATE_FAILED, "handler": vocab::HANDLER_TRANSCRIBE, "attempts": 1}),
                ),
                Some(json!({"state": vocab::STATE_EMPTY, "handler": vocab::HANDLER_DESCRIBE})),
            ];
            for handler in [
                vocab::HANDLER_DESCRIBE,
                vocab::HANDLER_TRANSCRIBE,
                vocab::HANDLER_DEPICT,
                "unknown_handler",
            ] {
                for rec in &records {
                    assert_eq!(
                        super::should_reenter_analysis_output_with(
                            Some(&ev),
                            rec.as_ref(),
                            &path,
                            handler
                        ),
                        should_reenter_analysis_output(rec.as_ref(), &path, handler),
                        "should_reenter parity on {name} handler={handler} rec={rec:?}"
                    );
                }
            }
        }

        // Missing/unreadable path (`evidence == None`) parity across all handlers.
        let missing = segment.join("does_not_exist.jsonl");
        assert!(super::inspect_leading_output(&missing).is_none());
        for handler in [
            vocab::HANDLER_DESCRIBE,
            vocab::HANDLER_TRANSCRIBE,
            vocab::HANDLER_DEPICT,
            "unknown_handler",
        ] {
            assert_eq!(
                super::should_reenter_analysis_output_with(None, None, &missing, handler),
                should_reenter_analysis_output(None, &missing, handler),
                "missing evidence parity for handler={handler}"
            );
        }

        // `outputs_naming_in` parity with `outputs_naming`.
        let raw = segment.join("clip.m4a");
        write(&raw, "audio");
        let own = segment.join("clip.jsonl");
        write(
            &own,
            "{\"raw\":\"clip.m4a\",\"_solstone_processing\":{\"handler\":\"transcribe\",\"state\":\"analyzed\"}}\n{\"start\":0}\n",
        );
        let good = segment.join("mic_audio.jsonl");
        write(
            &good,
            "{\"raw\":\"clip.m4a\",\"_solstone_processing\":{\"handler\":\"transcribe\",\"state\":\"analyzed\"}}\n{\"start\":0}\n",
        );
        let retryable_fail = segment.join("sys_audio.jsonl");
        write(
            &retryable_fail,
            "{\"raw\":\"clip.m4a\",\"_solstone_processing\":{\"handler\":\"transcribe\",\"state\":\"failed\",\"attempts\":1}}\n{\"start\":0}\n",
        );
        let exhausted_fail = segment.join("alt_audio.jsonl");
        write(
            &exhausted_fail,
            "{\"raw\":\"clip.m4a\",\"_solstone_processing\":{\"handler\":\"transcribe\",\"state\":\"failed\",\"attempts\":3}}\n{\"start\":0}\n",
        );
        let non_string_raw = segment.join("bad_audio.jsonl");
        write(&non_string_raw, "{\"raw\":123}\n{\"start\":0}\n");
        let no_start = segment.join("empty_audio.jsonl");
        write(&no_start, "{\"raw\":\"clip.m4a\"}\n");
        let other_name = segment.join("not_audio_name.jsonl");
        write(&other_name, "{\"raw\":\"clip.m4a\"}\n{\"start\":0}\n");

        let candidates = vec![
            own,
            good,
            retryable_fail,
            exhausted_fail,
            non_string_raw,
            no_start,
            other_name,
        ];
        let mut expected = super::outputs_naming(&raw);
        expected.sort();
        let mut actual = super::outputs_naming_in(&raw, &candidates, super::inspect_leading_output);
        actual.sort();
        assert_eq!(actual, expected);

        fs::remove_dir_all(segment).expect("remove segment");
    }
}

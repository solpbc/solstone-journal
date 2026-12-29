// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Streaming reads of a JSONL file's first two nonblank rows.
//!
//! Each row is judged on its own bytes, read whole and in constant memory: keys
//! are compared and values skipped, so neither a long row nor a character cut by
//! the end of what the caller let through can spoil another row.

use std::fmt;
use std::io::{self, BufRead, Cursor, Read};

use serde::de::{self, DeserializeSeed, Deserializer, IgnoredAny, MapAccess, Visitor};
use serde_json::Value;

use crate::vocab;

/// The header key a processing record lives under.
const RECORD_KEY: &str = "_solstone_processing";

/// Upper bound on the scratch buffer used by the slice-deserialization fast
/// path before falling back to the constant-memory streaming [`LineReader`].
const FAST_LINE_LIMIT: usize = vocab::MAX_FIRST_ROW_BYTES;

/// What one of a JSONL stream's first two nonblank rows says.
#[derive(Clone, Debug, PartialEq)]
pub enum LeadingRow {
    /// Exactly one JSON object on its own line.
    Object {
        /// Whether the probed key is one of its top-level keys.
        has_key: bool,
        /// Its `_solstone_processing` value, when that is an object.
        record: Option<Value>,
    },
    /// Not one JSON object, including a row cut off where the reader ends.
    Unparsed,
    /// Bytes that are not UTF-8. A character cut off where the reader ends is not
    /// this: that row is only `Unparsed`.
    NotUtf8,
}

/// Top-level keys probed simultaneously across one JSONL row by
/// [`read_leading_rows_multi`].
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct MultiRowKeys {
    pub has_start: bool,
    pub has_granola: bool,
    pub has_timestamp: bool,
    pub has_text: bool,
}

/// Result of reading one leading row with [`read_leading_rows_multi`].
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum MultiLeadingRow {
    Object(MultiRowKeys),
    Unparsed,
    NotUtf8,
}

/// Read the first two nonblank rows from `reader`, probing each for `key`.
///
/// Reads at most two rows and stops. Bound what is read by bounding `reader`.
/// Errors are the reader's own; malformed rows are reported per row instead.
pub fn read_leading_rows(
    mut reader: impl BufRead,
    key: Option<&str>,
) -> io::Result<Vec<LeadingRow>> {
    let mut rows = Vec::with_capacity(2);
    while rows.len() < 2 && skip_blank_lines(&mut reader)? {
        let row = read_next_row(
            &mut reader,
            |s| parse_single_row_str(s, key),
            |line| parse_single_row_reader(line, key),
            |val| val,
            LeadingRow::Unparsed,
            LeadingRow::NotUtf8,
        )?;
        rows.push(row);
    }
    Ok(rows)
}

/// Read up to `max_rows` nonblank rows from `reader`, probing all analysis row
/// keys (`start`, `granola`, `timestamp`, `text`) and `_solstone_processing` in
/// one pass.
pub(crate) fn read_leading_rows_multi(
    reader: &mut impl BufRead,
    max_rows: usize,
) -> io::Result<Vec<MultiLeadingRow>> {
    let mut rows = Vec::with_capacity(max_rows);
    while rows.len() < max_rows && skip_blank_lines(reader)? {
        let row = read_next_row(
            reader,
            parse_multi_row_str,
            parse_multi_row_reader,
            MultiLeadingRow::Object,
            MultiLeadingRow::Unparsed,
            MultiLeadingRow::NotUtf8,
        )?;
        rows.push(row);
    }
    Ok(rows)
}

fn read_next_row<R, T, Out>(
    reader: &mut R,
    parse_str: impl Fn(&str) -> Option<T>,
    parse_stream: impl Fn(&mut dyn Read) -> io::Result<Option<T>>,
    wrap_object: impl Fn(T) -> Out,
    unparsed: Out,
    not_utf8: Out,
) -> io::Result<Out>
where
    R: BufRead,
{
    // Fast zero-copy path: when the whole line (ending in `\n`) is already
    // sitting in `reader`'s internal buffer — including callers passing a
    // `&[u8]` slice larger than `FAST_LINE_LIMIT` — borrow it directly without
    // allocating or reading byte-by-byte.
    let buf = reader.fill_buf()?;
    if let Some(nl) = buf.iter().position(|&byte| byte == b'\n') {
        let outcome = classify_bounded_line(
            &buf[..nl],
            true,
            &parse_str,
            &wrap_object,
            unparsed,
            not_utf8,
        );
        reader.consume(nl + 1);
        return Ok(outcome);
    }

    // Bounded accumulation path: accumulate up to `FAST_LINE_LIMIT` bytes until
    // `\n` or EOF. If the line fits, validate UTF-8 and slice-deserialize in one
    // pass; otherwise chain the raw prefix with `&mut *reader` (without calling
    // `from_utf8` on the prefix, since a multi-byte UTF-8 character may straddle
    // the boundary) into the constant-memory streaming `LineReader`.
    let mut scratch = Vec::new();
    let mut hit_newline = false;
    let mut hit_eof = false;
    while scratch.len() < FAST_LINE_LIMIT {
        let buf = reader.fill_buf()?;
        if buf.is_empty() {
            hit_eof = true;
            break;
        }
        let remaining = FAST_LINE_LIMIT - scratch.len();
        if let Some(nl) = buf.iter().position(|&byte| byte == b'\n') {
            if nl <= remaining {
                scratch.extend_from_slice(&buf[..nl]);
                reader.consume(nl + 1);
                hit_newline = true;
                break;
            }
            scratch.extend_from_slice(&buf[..remaining]);
            reader.consume(remaining);
            break;
        }
        let take = buf.len().min(remaining);
        scratch.extend_from_slice(&buf[..take]);
        reader.consume(take);
    }

    if hit_newline || hit_eof {
        return Ok(classify_bounded_line(
            &scratch,
            hit_newline,
            &parse_str,
            &wrap_object,
            unparsed,
            not_utf8,
        ));
    }

    let mut chained = Cursor::new(scratch).chain(&mut *reader);
    let mut line = LineReader {
        inner: &mut chained,
        ended: false,
        utf8: Utf8::default(),
        not_utf8: false,
    };
    let parsed = parse_stream(&mut line);
    io::copy(&mut line, &mut io::sink())?;
    Ok(if line.not_utf8 {
        not_utf8
    } else {
        match parsed {
            Ok(Some(row)) => wrap_object(row),
            Ok(None) => unparsed,
            Err(error) => return Err(error),
        }
    })
}

fn classify_bounded_line<T, Out>(
    bytes: &[u8],
    hit_newline: bool,
    parse_str: &impl Fn(&str) -> Option<T>,
    wrap_object: &impl Fn(T) -> Out,
    unparsed: Out,
    not_utf8: Out,
) -> Out {
    match std::str::from_utf8(bytes) {
        Ok(text) => match parse_str(text) {
            Some(row) => wrap_object(row),
            None => unparsed,
        },
        Err(error) => {
            if hit_newline || error.error_len().is_some() {
                not_utf8
            } else {
                // An incomplete multi-byte character cut off at EOF is `Unparsed`,
                // not `NotUtf8`.
                unparsed
            }
        }
    }
}

fn parse_single_row_str(text: &str, key: Option<&str>) -> Option<LeadingRow> {
    let mut deserializer = serde_json::Deserializer::from_str(text);
    RowProbe { key }
        .deserialize(&mut deserializer)
        .and_then(|row| deserializer.end().map(|()| row))
        .ok()
}

fn parse_single_row_reader(
    line: &mut dyn Read,
    key: Option<&str>,
) -> io::Result<Option<LeadingRow>> {
    let mut deserializer = serde_json::Deserializer::from_reader(line);
    let row = RowProbe { key }
        .deserialize(&mut deserializer)
        .and_then(|row| deserializer.end().map(|()| row));
    match row {
        Ok(row) => Ok(Some(row)),
        Err(error) if error.is_io() => Err(error.into()),
        Err(_) => Ok(None),
    }
}

fn parse_multi_row_str(text: &str) -> Option<MultiRowKeys> {
    let mut deserializer = serde_json::Deserializer::from_str(text);
    MultiRowProbe
        .deserialize(&mut deserializer)
        .and_then(|row| deserializer.end().map(|()| row))
        .ok()
}

fn parse_multi_row_reader(line: &mut dyn Read) -> io::Result<Option<MultiRowKeys>> {
    let mut deserializer = serde_json::Deserializer::from_reader(line);
    let row = MultiRowProbe
        .deserialize(&mut deserializer)
        .and_then(|row| deserializer.end().map(|()| row));
    match row {
        Ok(row) => Ok(Some(row)),
        Err(error) if error.is_io() => Err(error.into()),
        Err(_) => Ok(None),
    }
}

/// Consume JSON whitespace, including blank lines; false at end of input.
fn skip_blank_lines(reader: &mut impl BufRead) -> io::Result<bool> {
    loop {
        let buffer = reader.fill_buf()?;
        if buffer.is_empty() {
            return Ok(false);
        }
        let blank = buffer
            .iter()
            .take_while(|byte| matches!(byte, b' ' | b'\t' | b'\r' | b'\n'))
            .count();
        let more = blank < buffer.len();
        reader.consume(blank);
        if more {
            return Ok(true);
        }
    }
}

/// One line of the underlying reader, ending before its newline (which it
/// consumes), checking as it goes that the line is UTF-8.
struct LineReader<'a, R> {
    inner: &'a mut R,
    ended: bool,
    utf8: Utf8,
    not_utf8: bool,
}

impl<R: BufRead> Read for LineReader<'_, R> {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        if self.ended || out.is_empty() {
            return Ok(0);
        }
        let buffer = self.inner.fill_buf()?;
        // Search only what this call can return: the caller often reads one
        // byte at a time, and scanning the whole buffer each time is quadratic.
        let window = &buffer[..buffer.len().min(out.len())];
        let (take, newline) = match window.iter().position(|byte| *byte == b'\n') {
            Some(at) => (at, true),
            None => (window.len(), false),
        };
        let at_end = buffer.is_empty();
        out[..take].copy_from_slice(&buffer[..take]);
        self.inner.consume(take + usize::from(newline));
        for byte in &out[..take] {
            self.not_utf8 |= !self.utf8.accept(*byte);
        }
        // A character still open at a newline is broken; at the end of the
        // input it was only cut off, and the row cannot parse anyway.
        self.not_utf8 |= newline && self.utf8.open();
        self.ended = newline || at_end;
        Ok(take)
    }
}

/// Incremental UTF-8 validation, one byte at a time.
#[derive(Default)]
struct Utf8 {
    /// Continuation bytes still owed by the current character.
    owed: u8,
    /// The range the next continuation byte must fall in.
    low: u8,
    high: u8,
}

impl Utf8 {
    fn accept(&mut self, byte: u8) -> bool {
        if self.owed > 0 {
            if !(self.low..=self.high).contains(&byte) {
                self.owed = 0;
                return false;
            }
            self.owed -= 1;
            (self.low, self.high) = (0x80, 0xBF);
            return true;
        }
        let (owed, low, high) = match byte {
            0x00..=0x7F => return true,
            0xC2..=0xDF => (1, 0x80, 0xBF),
            0xE0 => (2, 0xA0, 0xBF),
            0xE1..=0xEC | 0xEE..=0xEF => (2, 0x80, 0xBF),
            0xED => (2, 0x80, 0x9F),
            0xF0 => (3, 0x90, 0xBF),
            0xF1..=0xF3 => (3, 0x80, 0xBF),
            0xF4 => (3, 0x80, 0x8F),
            _ => return false,
        };
        (self.owed, self.low, self.high) = (owed, low, high);
        true
    }

    fn open(&self) -> bool {
        self.owed > 0
    }
}

/// Visits a row's top-level keys, keeping only the processing record.
struct RowProbe<'k> {
    key: Option<&'k str>,
}

impl<'de> DeserializeSeed<'de> for RowProbe<'_> {
    type Value = LeadingRow;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<LeadingRow, D::Error> {
        deserializer.deserialize_map(self)
    }
}

impl<'de> Visitor<'de> for RowProbe<'_> {
    type Value = LeadingRow;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a JSONL row object")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<LeadingRow, A::Error> {
        let mut has_key = false;
        let mut record = None;
        while let Some(seen) = map.next_key_seed(KeyProbe { key: self.key })? {
            has_key |= seen.probed;
            if seen.record {
                // Last one wins, as when the row is parsed whole.
                record = Some(map.next_value::<Value>()?).filter(Value::is_object);
            } else {
                map.next_value::<IgnoredAny>()?;
            }
        }
        Ok(LeadingRow::Object { has_key, record })
    }
}

struct SeenKey {
    probed: bool,
    record: bool,
}

/// Classifies one key without keeping it.
struct KeyProbe<'k> {
    key: Option<&'k str>,
}

impl<'de> DeserializeSeed<'de> for KeyProbe<'_> {
    type Value = SeenKey;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<SeenKey, D::Error> {
        deserializer.deserialize_str(self)
    }
}

impl<'de> Visitor<'de> for KeyProbe<'_> {
    type Value = SeenKey;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("an object key")
    }

    fn visit_str<E: de::Error>(self, key: &str) -> Result<SeenKey, E> {
        Ok(SeenKey {
            probed: self.key == Some(key),
            record: key == RECORD_KEY,
        })
    }
}

#[derive(Clone, Copy)]
enum MultiKey {
    Start,
    Granola,
    Timestamp,
    Text,
    Other,
}

struct MultiKeyProbe;

impl<'de> DeserializeSeed<'de> for MultiKeyProbe {
    type Value = MultiKey;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<MultiKey, D::Error> {
        deserializer.deserialize_str(self)
    }
}

impl<'de> Visitor<'de> for MultiKeyProbe {
    type Value = MultiKey;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("an object key")
    }

    fn visit_str<E: de::Error>(self, key: &str) -> Result<MultiKey, E> {
        Ok(match key {
            vocab::AUDIO_TRANSCRIPT_ROW_KEY => MultiKey::Start,
            "granola" => MultiKey::Granola,
            vocab::SCREEN_ANALYSIS_ROW_KEY => MultiKey::Timestamp,
            vocab::IMAGE_ANALYSIS_ROW_KEY => MultiKey::Text,
            _ => MultiKey::Other,
        })
    }
}

struct MultiRowProbe;

impl<'de> DeserializeSeed<'de> for MultiRowProbe {
    type Value = MultiRowKeys;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<MultiRowKeys, D::Error> {
        deserializer.deserialize_map(self)
    }
}

impl<'de> Visitor<'de> for MultiRowProbe {
    type Value = MultiRowKeys;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a JSONL row object")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<MultiRowKeys, A::Error> {
        let mut keys = MultiRowKeys::default();
        while let Some(seen) = map.next_key_seed(MultiKeyProbe)? {
            match seen {
                MultiKey::Start => {
                    keys.has_start = true;
                }
                MultiKey::Granola => {
                    keys.has_granola = true;
                }
                MultiKey::Timestamp => {
                    keys.has_timestamp = true;
                }
                MultiKey::Text => {
                    keys.has_text = true;
                }
                MultiKey::Other => {}
            }
            map.next_value::<IgnoredAny>()?;
        }
        Ok(keys)
    }
}

#[cfg(test)]
mod tests {
    use std::io::{self, BufRead, BufReader, Cursor, Read};

    use serde_json::json;

    use super::{
        FAST_LINE_LIMIT, LeadingRow, LineReader, MultiLeadingRow, MultiRowKeys, Utf8,
        parse_single_row_reader, read_leading_rows, read_leading_rows_multi, skip_blank_lines,
    };

    fn rows(bytes: &[u8]) -> Vec<LeadingRow> {
        read_leading_rows(bytes, Some("start")).expect("a slice cannot fail to read")
    }

    fn reference_read_leading_rows(
        mut reader: impl BufRead,
        key: Option<&str>,
    ) -> io::Result<Vec<LeadingRow>> {
        let mut out = Vec::with_capacity(2);
        while out.len() < 2 && skip_blank_lines(&mut reader)? {
            let mut line = LineReader {
                inner: &mut reader,
                ended: false,
                utf8: Utf8::default(),
                not_utf8: false,
            };
            let parsed = parse_single_row_reader(&mut line, key);
            io::copy(&mut line, &mut io::sink())?;
            out.push(if line.not_utf8 {
                LeadingRow::NotUtf8
            } else {
                match parsed {
                    Ok(Some(row)) => row,
                    Ok(None) => LeadingRow::Unparsed,
                    Err(error) => return Err(error),
                }
            });
        }
        Ok(out)
    }

    fn object(has_key: bool) -> LeadingRow {
        LeadingRow::Object {
            has_key,
            record: None,
        }
    }

    #[test]
    fn rows_are_judged_one_line_at_a_time() {
        assert_eq!(rows(b""), []);
        assert_eq!(rows(b"\n \r\n\t\n"), []);
        assert_eq!(
            rows(b"\n{}\n\n{\"start\":0}\n{\"x\":1}\n"),
            [object(false), object(true)]
        );
        assert_eq!(
            rows(b"not-json\n{\"start\":0}"),
            [LeadingRow::Unparsed, object(true)]
        );
        assert_eq!(
            rows(b"{\"start\":0} x\n{\"start\":0}{}\n"),
            [LeadingRow::Unparsed, LeadingRow::Unparsed]
        );
        assert_eq!(
            rows(b"[\"start\"]\n{\"a\":{\"start\":0}}\n"),
            [LeadingRow::Unparsed, object(false)]
        );
        // A string broken by a newline does not swallow the next row.
        assert_eq!(
            rows(b"{\"a\":\"cut\n{\"start\":0}\n"),
            [LeadingRow::Unparsed, object(true)]
        );
        assert_eq!(rows(b"{\"start\":0,\"a\":\"cut"), [LeadingRow::Unparsed]);
    }

    #[test]
    fn the_record_is_kept_only_when_it_is_an_object() {
        let row = |text: &str| rows(text.as_bytes()).remove(0);
        assert_eq!(
            row("{\"_solstone_processing\":{\"state\":\"empty\"},\"start\":0}\n"),
            LeadingRow::Object {
                has_key: true,
                record: Some(json!({"state": "empty"})),
            }
        );
        assert_eq!(row("{\"_solstone_processing\":\"empty\"}\n"), object(false));
        assert_eq!(
            row("{\"_solstone_processing\":{},\"_solstone_processing\":1}\n"),
            object(false)
        );
    }

    #[test]
    fn broken_utf8_is_named_but_a_character_cut_at_the_end_is_not() {
        assert_eq!(
            rows(b"\xff\n{\"start\":0}\n"),
            [LeadingRow::NotUtf8, object(true)]
        );
        assert_eq!(rows(b"{\"a\":\"\xff\"}\n"), [LeadingRow::NotUtf8]);
        assert_eq!(rows(b"{\"a\":\"\xc3\"}\n"), [LeadingRow::NotUtf8]);
        assert_eq!(rows(b"{}\xc3\n"), [LeadingRow::NotUtf8]);
        assert_eq!(
            rows(b"{}\n{\"start\":\"\xf0\x9f"),
            [object(false), LeadingRow::Unparsed]
        );
        // Broken UTF-8 on an EOF-terminated final line (no trailing `\n`) must still be `NotUtf8`.
        assert_eq!(rows(b"{\"a\":\"\xff\"}"), [LeadingRow::NotUtf8]);
        assert_eq!(rows(b"{\"a\":\"\xc3\"}"), [LeadingRow::NotUtf8]);
        assert_eq!(
            rows("{\"a\":\"\u{e9}\u{1F600}\"}\n".as_bytes()),
            [object(false)]
        );
    }

    #[test]
    fn fast_path_and_streaming_handoff_match_line_reader_across_boundaries() {
        // Multi-byte UTF-8 character straddling the exact 64 KiB fallback handoff.
        let lead = "{\"start\":0,\"pad\":\"";
        let pad_len = FAST_LINE_LIMIT - lead.len() - 2;
        let mut straddle = Vec::new();
        straddle.extend_from_slice(lead.as_bytes());
        straddle.extend(std::iter::repeat_n(b'a', pad_len));
        straddle.extend_from_slice("\u{1F600}".as_bytes()); // 4-byte char starts 2 bytes before 64 KiB
        straddle.extend_from_slice(b"\"}\n{\"timestamp\":1.0}\n");
        assert!(straddle.len() > FAST_LINE_LIMIT);

        // 128 KiB single slice (retention's `READ_BOUND` shape) with a >64 KiB line.
        let mut large_slice = Vec::new();
        large_slice.extend_from_slice(b"{\"pad\":\"");
        large_slice.extend(std::iter::repeat_n(b'b', FAST_LINE_LIMIT + 4096));
        large_slice.extend_from_slice(b"\"}\n{\"start\":1}\n");

        // >64 KiB line whose 64 KiB prefix parses as valid JSON `{}` followed by garbage.
        let mut prefix_trap = Vec::new();
        prefix_trap.extend_from_slice(b"{}");
        prefix_trap.extend(std::iter::repeat_n(b' ', FAST_LINE_LIMIT));
        prefix_trap.extend_from_slice(b"garbage\n{\"start\":1}\n");

        for sample in [
            straddle.as_slice(),
            large_slice.as_slice(),
            prefix_trap.as_slice(),
        ] {
            for key in [Some("start"), Some("timestamp"), None] {
                // Direct slice BufRead (buffer > FAST_LINE_LIMIT)
                assert_eq!(
                    read_leading_rows(sample, key).unwrap(),
                    reference_read_leading_rows(sample, key).unwrap()
                );
                // Small-chunk BufReader (exercises accumulation + streaming handoff)
                let small_buf = BufReader::with_capacity(64, Cursor::new(sample));
                let ref_buf = BufReader::with_capacity(64, Cursor::new(sample));
                assert_eq!(
                    read_leading_rows(small_buf, key).unwrap(),
                    reference_read_leading_rows(ref_buf, key).unwrap()
                );
            }
        }
    }

    #[test]
    fn mid_line_io_error_propagates_as_err_not_unparsed() {
        struct FailAfter {
            prefix: &'static [u8],
            pos: usize,
        }
        impl Read for FailAfter {
            fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
                if self.pos < self.prefix.len() {
                    let n = out.len().min(self.prefix.len() - self.pos);
                    out[..n].copy_from_slice(&self.prefix[self.pos..self.pos + n]);
                    self.pos += n;
                    return Ok(n);
                }
                Err(io::Error::new(io::ErrorKind::BrokenPipe, "boom"))
            }
        }

        let reader = BufReader::with_capacity(
            8,
            FailAfter {
                prefix: b"{\"start\":0,\"text\":\"abc",
                pos: 0,
            },
        );
        let err = read_leading_rows(reader, Some("start")).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::BrokenPipe);
    }

    #[test]
    fn multi_row_probe_distinguishes_all_handler_keys() {
        let mut cursor = Cursor::new(
            b"{\"timestamp\":1.5}\n{\"text\":\"caption\",\"granola\":true}\n".as_slice(),
        );
        let parsed = read_leading_rows_multi(&mut cursor, 2).unwrap();
        assert_eq!(
            parsed,
            vec![
                MultiLeadingRow::Object(MultiRowKeys {
                    has_start: false,
                    has_granola: false,
                    has_timestamp: true,
                    has_text: false,
                }),
                MultiLeadingRow::Object(MultiRowKeys {
                    has_start: false,
                    has_granola: true,
                    has_timestamp: false,
                    has_text: true,
                }),
            ]
        );
    }

    #[test]
    fn utf8_validation_agrees_with_the_standard_library() {
        let check = |bytes: &[u8]| {
            let mut utf8 = Utf8::default();
            let mut valid = true;
            for byte in bytes {
                valid &= utf8.accept(*byte);
            }
            assert_eq!(
                valid && !utf8.open(),
                std::str::from_utf8(bytes).is_ok(),
                "{bytes:x?}"
            );
        };
        let edges = [
            0x00, 0x41, 0x7F, 0x80, 0x8F, 0x90, 0x9F, 0xA0, 0xBF, 0xC0, 0xFF,
        ];
        for first in 0..=255_u8 {
            check(&[first]);
            for second in 0..=255_u8 {
                check(&[first, second]);
                for third in edges {
                    check(&[first, second, third]);
                    for fourth in edges {
                        check(&[first, second, third, fourth]);
                    }
                }
            }
        }
    }
}

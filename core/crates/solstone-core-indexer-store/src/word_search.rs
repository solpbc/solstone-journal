// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Additive word postings for scripts the base index can't split into words:
//! those written without spaces, and Arabic, Devanagari and Telugu, whose vowel signs
//! it drops.

use std::fmt::Write as _;
use std::ops::Range;
use std::sync::LazyLock;
use std::time::{Duration, Instant};

use icu_segmenter::{WordSegmenter, options::WordBreakOptions};
use rusqlite::{Connection, TransactionBehavior, params};
use solstone_core_format::unspaced;
use unicode_normalization::UnicodeNormalization;

use crate::{StoreError, db::admit_scan_journal};

mod arabic;
mod baked;
mod devanagari;
mod telugu;
mod whole_words;

pub use arabic::is_arabic;
pub use devanagari::ascii_digits;
pub use telugu::is_telugu;
use whole_words::WholeWords;
pub use whole_words::{Form, folded_words, is_whole_word_letter, search_forms};

/// Revision of the separate word projection, independent of the base index.
pub const REVISION: i64 = 5;

/// The base shadow-table triggers disappear when an older binary rebuilds FTS.
pub const TRACKING_TRIGGERS: &str = "SELECT count(*)=4 FROM sqlite_schema WHERE type='trigger'
    AND name IN ('word_source_insert','word_source_delete','word_content_insert','word_content_delete')";
const DROP_TRIGGERS: &str = "DROP TRIGGER IF EXISTS word_source_insert;
    DROP TRIGGER IF EXISTS word_source_delete;
    DROP TRIGGER IF EXISTS word_content_insert;
    DROP TRIGGER IF EXISTS word_content_delete;";
const BATCH_ROWS: i64 = 4096;
const BATCH_BYTES: usize = 2 * 1024 * 1024;
const SCAN_BUDGET: Duration = Duration::from_secs(15);
const WORD_PREFIX: char = '\u{e000}';

#[derive(Clone, Copy, Eq, PartialEq)]
enum Script {
    Han,
    Kana,
    Thai,
    Myanmar,
    Whole(WholeWords),
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum HanMode {
    Jieba,
    Icu,
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum RunKind {
    Jieba,
    Icu,
    Whole(WholeWords),
}

const WHOLE_WORD_RANGES: [(Script, char, char); 4] = [
    (
        Script::Whole(WholeWords::Devanagari),
        devanagari::RANGES[0].0,
        devanagari::RANGES[0].1,
    ),
    (
        Script::Whole(WholeWords::Devanagari),
        devanagari::RANGES[1].0,
        devanagari::RANGES[1].1,
    ),
    (
        Script::Whole(WholeWords::Devanagari),
        devanagari::RANGES[2].0,
        devanagari::RANGES[2].1,
    ),
    (
        Script::Whole(WholeWords::Telugu),
        telugu::RANGE.0,
        telugu::RANGE.1,
    ),
];

/// The scripts whose words are looked for. Lao, Khmer and Hangul aren't.
fn split_script(script: unspaced::Script) -> Option<Script> {
    match script {
        unspaced::Script::Han | unspaced::Script::HanMark => Some(Script::Han),
        unspaced::Script::Kana => Some(Script::Kana),
        unspaced::Script::Thai => Some(Script::Thai),
        unspaced::Script::Myanmar | unspaced::Script::MyanmarPunctuation => Some(Script::Myanmar),
        unspaced::Script::Lao | unspaced::Script::Khmer | unspaced::Script::Hangul => None,
    }
}

/// The same ranges gate both the Rust projection and the older-writer queue. An
/// index already written depends on them, so another range needs a new
/// [`REVISION`].
fn script_ranges() -> impl Iterator<Item = (Script, char, char)> {
    let split = unspaced::SCRIPT_RANGES
        .iter()
        .filter_map(|&(script, start, end)| Some((split_script(script)?, start, end)));
    WHOLE_WORD_RANGES.into_iter().chain(split)
}

fn script(character: char) -> Option<Script> {
    script_ranges()
        .find(|(_, start, end)| (*start..=*end).contains(&character))
        .map(|(script, _, _)| script)
}

fn has_script(text: &str, target: Script) -> bool {
    !text.is_ascii()
        && text
            .chars()
            .any(|character| script(character) == Some(target))
}

fn run_kind(character: char, han_mode: HanMode, arabic: bool) -> Option<RunKind> {
    if arabic && is_arabic(character) {
        return Some(RunKind::Whole(WholeWords::Arabic));
    }
    match script(character)? {
        Script::Han => Some(match han_mode {
            HanMode::Jieba => RunKind::Jieba,
            HanMode::Icu => RunKind::Icu,
        }),
        Script::Kana | Script::Thai | Script::Myanmar => Some(RunKind::Icu),
        Script::Whole(script) => Some(RunKind::Whole(script)),
    }
}

/// Whether text can use the additional postings. The ordinary path remains cheap.
pub fn uses_word_search(text: &str) -> bool {
    !text.is_ascii()
        && text
            .chars()
            .any(|character| is_arabic(character) || script(character).is_some())
}

struct Replacement {
    original: Range<usize>,
    projected: Range<usize>,
}

struct Projection {
    text: String,
    replacements: Vec<Replacement>,
}

impl Projection {
    fn push_literal(&mut self, text: &str) {
        // Reserve the token prefix while preserving offsets in literal spans.
        self.text.push_str(&text.replace(WORD_PREFIX, "   "));
    }

    fn push_word(&mut self, text: &str, start: usize) {
        // NFC makes canonically equivalent spellings agree.
        self.push_token(text, &text.nfc().collect::<String>(), start);
    }

    fn push_token(&mut self, text: &str, token: &str, start: usize) {
        let before = self.text.len();
        self.text.push(' ');
        if token.is_ascii() {
            self.text.push_str(token);
        } else {
            self.text.push(WORD_PREFIX);
            // unicode61 sees this as a single token, even for words with vowel
            // signs.
            for byte in token.bytes() {
                write!(self.text, "{byte:02x}").expect("write to String");
            }
        }
        self.text.push(' ');
        self.replacements.push(Replacement {
            original: start..start + text.len(),
            projected: before..self.text.len(),
        });
    }

    fn original_offset(&self, offset: usize, end: bool) -> usize {
        let after = self
            .replacements
            .partition_point(|edit| edit.projected.end <= offset);
        if let Some(edit) = self.replacements.get(after)
            && edit.projected.start < offset
        {
            return if end {
                edit.original.end
            } else {
                edit.original.start
            };
        }
        if after == 0 {
            return offset;
        }
        let previous = &self.replacements[after - 1];
        previous.original.end + offset - previous.projected.end
    }
}

fn project_with_mode(text: &str, han_mode: HanMode, arabic: bool) -> Projection {
    static JIEBA: LazyLock<jieba_rs::Jieba> = LazyLock::new(|| {
        // Jieba 0.10.4's default dictionary, with a pure-Rust decoder.
        let compressed = &include_bytes!("word_search/data/jieba-dict.txt.gz")[..];
        let decoder = flate2::read::GzDecoder::new(compressed);
        jieba_rs::Jieba::with_dict(&mut std::io::BufReader::new(decoder))
            .expect("valid bundled Jieba dictionary")
    });
    static AUTO_SEGMENTER: LazyLock<WordSegmenter> = LazyLock::new(|| {
        WordSegmenter::try_new_auto_unstable(&baked::Provider, WordBreakOptions::default())
            .expect("compiled Southeast Asian and CJ word segmenter data")
    });
    let mut result = Projection {
        text: String::with_capacity(text.len()),
        replacements: Vec::new(),
    };
    let mut cursor = 0;
    while cursor < text.len() {
        let rest = &text[cursor..];
        let current = rest
            .chars()
            .next()
            .and_then(|ch| run_kind(ch, han_mode, arabic));
        let end = rest
            .char_indices()
            .find(|&(_, ch)| {
                run_kind(ch, han_mode, arabic) != current
                    && !matches!(current, Some(RunKind::Whole(script)) if script.continues(ch))
            })
            .map_or(text.len(), |(offset, _)| cursor + offset);
        let run = &text[cursor..end];
        match current {
            None => result.push_literal(run),
            Some(RunKind::Jieba) => {
                let mut start = cursor;
                for token in JIEBA.cut(run, true) {
                    result.push_word(token.word, start);
                    start += token.word.len();
                }
            }
            Some(RunKind::Whole(script)) => {
                let mut start = cursor;
                for (word, spelling) in script.words(run) {
                    result.push_token(word, &spelling, start);
                    start += word.len();
                }
            }
            Some(RunKind::Icu) => {
                let mut boundaries = AUTO_SEGMENTER.as_borrowed().segment_str(run);
                let mut start = boundaries.next().unwrap_or_default();
                while let Some(end) = boundaries.next() {
                    let word = &run[start..end];
                    if boundaries.is_word_like() {
                        result.push_word(word, cursor + start);
                    } else {
                        result.push_literal(word);
                    }
                    start = end;
                }
            }
        }
        cursor = end;
    }
    result
}

fn project(text: &str) -> Projection {
    project_for(text, false)
}

fn project_for(text: &str, arabic: bool) -> Projection {
    let han_mode = if has_script(text, Script::Kana) {
        HanMode::Icu
    } else {
        HanMode::Jieba
    };
    project_with_mode(text, han_mode, arabic)
}

/// The same searchable words as a stored chunk, for rechecking a shorter view.
pub fn project_content(text: &str, arabic: bool) -> String {
    project_for(text, arabic).text
}

/// Transform compiled FTS operands and keep syntax and other scripts intact.
///
/// Kana-bearing quoted phrases project with ICU4X (`cjdict`). Kanji-only
/// quoted phrases project with both Jieba (for Chinese chunks) and ICU4X
/// (for Japanese chunks containing kana), emitting a parenthesized `OR`
/// whenever the two segmentations differ so `NOT`/`AND`/`OR` precedence holds.
pub fn project_expression(expression: &str) -> String {
    project_query(expression, false)
}

pub fn project_query(expression: &str, arabic: bool) -> String {
    let bytes = expression.as_bytes();
    let mut output = String::with_capacity(expression.len());
    let mut cursor = 0;
    let push_reserved_literal = |dst: &mut String, text: &str| {
        if text.contains(WORD_PREFIX) {
            dst.push_str(&text.replace(WORD_PREFIX, "   "));
        } else {
            dst.push_str(text);
        }
    };
    let mut plain_start = 0;

    while cursor < bytes.len() {
        if bytes[cursor] != b'"' {
            cursor += 1;
            continue;
        }
        if plain_start < cursor {
            let outside = &expression[plain_start..cursor];
            if uses_word_search(outside) {
                output.push_str(&project_for(outside, arabic).text);
            } else {
                push_reserved_literal(&mut output, outside);
            }
        }
        let body_start = cursor + 1;
        let mut scan = body_start;
        let mut closed = false;
        while scan < bytes.len() {
            if bytes[scan] == b'"' {
                if scan + 1 < bytes.len() && bytes[scan + 1] == b'"' {
                    scan += 2;
                    continue;
                }
                closed = true;
                break;
            }
            scan += 1;
        }
        if !closed {
            // Unclosed quote: fall back to projecting the remainder literally.
            let rest = &expression[cursor..];
            if uses_word_search(rest) {
                output.push_str(&project_for(rest, arabic).text);
            } else {
                push_reserved_literal(&mut output, rest);
            }
            return output;
        }
        let body = &expression[body_start..scan];
        let mut next = scan + 1;
        let star = if next < bytes.len() && bytes[next] == b'*' {
            next += 1;
            "*"
        } else {
            ""
        };
        if has_script(body, Script::Kana) {
            let projected = project_with_mode(body, HanMode::Icu, arabic).text;
            let _ = write!(output, "\"{projected}\"{star}");
        } else if has_script(body, Script::Han) {
            let jieba = project_with_mode(body, HanMode::Jieba, arabic).text;
            let icu = project_with_mode(body, HanMode::Icu, arabic).text;
            if jieba == icu {
                let _ = write!(output, "\"{jieba}\"{star}");
            } else {
                let _ = write!(output, "(\"{jieba}\"{star} OR \"{icu}\"{star})");
            }
        } else if uses_word_search(body) {
            let projected = project_with_mode(body, HanMode::Jieba, arabic).text;
            let _ = write!(output, "\"{projected}\"{star}");
        } else {
            output.push('"');
            push_reserved_literal(&mut output, body);
            output.push('"');
            output.push_str(star);
        }
        cursor = next;
        plain_start = next;
    }

    if plain_start < bytes.len() {
        let tail = &expression[plain_start..];
        if uses_word_search(tail) {
            output.push_str(&project_for(tail, arabic).text);
        } else {
            push_reserved_literal(&mut output, tail);
        }
    }
    output
}

/// Map highlighted offsets in the projected text back to the stored text.
pub fn passage_spans(
    original: &str,
    marked: &str,
    projected: bool,
    arabic: bool,
) -> Vec<Range<usize>> {
    if original.contains('\u{1}') {
        return Vec::new();
    }
    let projection = projected.then(|| project_for(original, arabic));
    let mut offset = 0;
    let mut spans = Vec::new();
    for (index, text) in marked.split('\u{1}').enumerate() {
        let end = offset + text.len();
        if index % 2 == 1 {
            let span = match &projection {
                Some(projection) => {
                    projection.original_offset(offset, false)..projection.original_offset(end, true)
                }
                None => offset..end,
            };
            if !span.is_empty() && original.get(span.clone()).is_some() {
                spans.push(span);
                if spans.len() == 128 {
                    break;
                }
            }
        }
        offset = end;
    }
    spans
}

/// Read compatibility is tied to the triggers as well as the table. An older
/// reset can drop the mapping and its triggers while leaving the projection.
pub fn available(conn: &Connection) -> rusqlite::Result<bool> {
    at_revision(conn, REVISION)
}

fn at_revision(conn: &Connection, revision: i64) -> rusqlite::Result<bool> {
    let present: bool = conn.query_row(TRACKING_TRIGGERS, [], |r| r.get(0))?;
    if !present {
        return Ok(false);
    }
    conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM word_search_state WHERE id=1 AND revision=?)",
        [revision],
        |r| r.get(0),
    )
}

pub fn complete(conn: &Connection) -> rusqlite::Result<bool> {
    complete_for(conn, true)
}

pub fn complete_for(conn: &Connection, arabic: bool) -> rusqlite::Result<bool> {
    if !available(conn)? {
        return Ok(false);
    }
    conn.query_row(
        "SELECT (cursor IS NULL OR (legacy_complete AND NOT ?)) AND NOT EXISTS (SELECT 1 FROM word_search_pending)
         FROM word_search_state WHERE id=1",
        [arabic],
        |r| r.get(0),
    )
}

pub(crate) fn ensure_schema(conn: &Connection, empty_base: bool) -> rusqlite::Result<()> {
    if !empty_base && available(conn)? {
        return Ok(());
    }
    // Keep the previous corpus intact: adding unrelated rows changes BM25
    // scores and even the first page of results for other languages.
    let previous = !empty_base && at_revision(conn, 4)?;
    let legacy_complete = previous
        && conn.query_row(
            "SELECT cursor IS NULL FROM word_search_state WHERE id=1",
            [],
            |r| r.get::<_, bool>(0),
        )?;
    if !empty_base && (previous || at_revision(conn, 2)? || at_revision(conn, 3)?) {
        conn.execute_batch(DROP_TRIGGERS)?;
        // A downgrade may have left Arabic postings with stale row IDs.
        conn.execute_batch("DROP TABLE IF EXISTS arabic_chunks; DROP TABLE word_search_state;")?;
    } else {
        clear_schema(conn)?;
        conn.execute_batch(
            "CREATE VIRTUAL TABLE word_chunks USING fts5(content);
             CREATE TABLE word_search_pending(rowid INTEGER PRIMARY KEY);",
        )?;
    }
    conn.execute_batch(
        "CREATE VIRTUAL TABLE arabic_chunks USING fts5(content);
         CREATE TABLE word_search_state(id INTEGER PRIMARY KEY, revision INTEGER NOT NULL, cursor INTEGER, legacy_complete INTEGER NOT NULL);",
    )?;
    let pattern = script_pattern();
    // Bundled FTS5 stores content in chunks_content (c0 is the first column).
    // An in-place FTS UPDATE deletes and reinserts this row, even when an
    // older writer leaves the source mapping untouched. Track dirtiness in
    // an ordinary table in the same transaction.
    conn.execute_batch(&format!(
        "CREATE TRIGGER word_source_insert AFTER INSERT ON chunk_sources BEGIN
           DELETE FROM word_chunks WHERE rowid=new.rowid;
           DELETE FROM arabic_chunks WHERE rowid=new.rowid;
           INSERT OR IGNORE INTO word_search_pending
             SELECT new.rowid FROM chunks WHERE rowid=new.rowid
               AND (content GLOB '{pattern}' OR instr(content,char(0))>0);
         END;
         CREATE TRIGGER word_source_delete AFTER DELETE ON chunk_sources BEGIN
           DELETE FROM word_chunks WHERE rowid=old.rowid;
           DELETE FROM arabic_chunks WHERE rowid=old.rowid;
           DELETE FROM word_search_pending WHERE rowid=old.rowid;
         END;
         CREATE TRIGGER word_content_insert AFTER INSERT ON chunks_content
         WHEN new.c0 GLOB '{pattern}' OR instr(new.c0,char(0))>0 BEGIN
           INSERT OR IGNORE INTO word_search_pending VALUES (new.id);
         END;
         CREATE TRIGGER word_content_delete AFTER DELETE ON chunks_content
         WHEN EXISTS (SELECT 1 FROM word_chunks_docsize WHERE id=old.id)
           OR EXISTS (SELECT 1 FROM arabic_chunks_docsize WHERE id=old.id) BEGIN
           INSERT OR IGNORE INTO word_search_pending VALUES (old.id);
         END;"
    ))?;
    conn.execute(
        "INSERT OR REPLACE INTO word_search_state VALUES (1, ?, ?, ?)",
        params![REVISION, (!empty_base).then_some(i64::MAX), legacy_complete],
    )?;
    Ok(())
}

fn script_pattern() -> String {
    pattern(
        script_ranges()
            .map(|(_, start, end)| (start, end))
            .chain(arabic::RANGES),
    )
}

fn pattern(ranges: impl IntoIterator<Item = (char, char)>) -> String {
    let mut glob = String::from("*[");
    for (start, end) in ranges {
        write!(glob, "{start}-{end}").expect("write to String");
    }
    glob.push_str("]*");
    glob
}

/// Whether the additive backfill still owes any postings in this memory source.
pub fn memory_source_complete(
    conn: &Connection,
    source_key: &str,
    arabic: bool,
) -> rusqlite::Result<bool> {
    if complete_for(conn, arabic)? {
        return Ok(true);
    }
    if !available(conn)? {
        return Ok(false);
    }
    conn.query_row(
        "SELECT NOT EXISTS (
           SELECT 1 FROM memory_originals m
           CROSS JOIN chunk_sources s ON s.path=m.path AND s.stream=m.stream
           CROSS JOIN chunks c ON c.rowid=s.rowid
           WHERE m.source_key=? AND (c.content GLOB ? OR instr(c.content,char(0))>0)
             AND (EXISTS (SELECT 1 FROM word_search_state WHERE id=1 AND s.rowid<cursor
                        AND (NOT legacy_complete OR (? AND (c.content GLOB ? OR instr(c.content,char(0))>0))))
                  OR EXISTS (SELECT 1 FROM word_search_pending p WHERE p.rowid=s.rowid))
         )",
        params![source_key, script_pattern(),arabic,pattern(arabic::RANGES)],
        |r| r.get(0),
    )
}

pub(crate) fn clear_schema(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute_batch(DROP_TRIGGERS)?;
    conn.execute_batch(
        "DROP TABLE IF EXISTS word_chunks;
         DROP TABLE IF EXISTS arabic_chunks;
         DROP TABLE IF EXISTS word_search_pending;
         DROP TABLE IF EXISTS word_search_state;",
    )
}

/// Called in the same transaction as the source mapping and primary chunk.
pub(crate) fn project_new_chunk(
    conn: &Connection,
    rowid: i64,
    content: &str,
) -> rusqlite::Result<()> {
    project_stored_chunk(conn, rowid, content, true, false)?;
    conn.prepare_cached("DELETE FROM word_search_pending WHERE rowid=?")?
        .execute([rowid])?;
    Ok(())
}

fn project_stored_chunk(
    conn: &Connection,
    rowid: i64,
    content: &str,
    replace: bool,
    arabic_only: bool,
) -> rusqlite::Result<()> {
    let non_ascii = !content.is_ascii();
    if !arabic_only {
        if non_ascii && content.chars().any(|c| script(c).is_some()) {
            conn.prepare_cached("INSERT OR REPLACE INTO word_chunks(rowid,content) VALUES (?,?)")?
                .execute(params![rowid, project(content).text])?;
        } else if replace {
            conn.prepare_cached("DELETE FROM word_chunks WHERE rowid=?1 AND EXISTS (SELECT 1 FROM word_search_pending WHERE rowid=?1)")?.execute([rowid])?;
        }
    }
    if non_ascii && content.contains(is_arabic) {
        conn.prepare_cached("INSERT OR REPLACE INTO arabic_chunks(rowid,content) VALUES (?,?)")?
            .execute(params![rowid, project_for(content, true).text])?;
    } else if replace {
        conn.prepare_cached("DELETE FROM arabic_chunks WHERE rowid=?1 AND EXISTS (SELECT 1 FROM word_search_pending WHERE rowid=?1)")?.execute([rowid])?;
    }
    Ok(())
}

/// Let admitted index work make progress without making base writes depend on
/// a successful optional backfill. The regular scan has a larger time slice.
pub(crate) fn advance(
    conn: &mut Connection,
    checkpoint: &dyn Fn() -> Result<(), String>,
    scan: bool,
) {
    let started = Instant::now();
    loop {
        match advance_batch(conn, checkpoint) {
            Ok(true) if scan && started.elapsed() < SCAN_BUDGET => {}
            Ok(_) => break,
            Err(error) => {
                log::warn!(target: "solstone::indexer", "word search backfill will retry: {error}");
                break;
            }
        }
    }
}

fn advance_batch(
    conn: &mut Connection,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<bool, StoreError> {
    let (cursor, legacy_complete): (Option<i64>, bool) = conn.query_row(
        "SELECT cursor,legacy_complete FROM word_search_state WHERE id=1",
        [],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    let pending: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM word_search_pending)",
        [],
        |r| r.get(0),
    )?;
    if cursor.is_none() && !pending {
        return Ok(false);
    }
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let mut remaining_bytes = BATCH_BYTES;
    let mut statement = tx.prepare_cached(if pending {
        "SELECT p.rowid,c.content FROM word_search_pending p
         LEFT JOIN chunks c ON c.rowid=p.rowid ORDER BY p.rowid LIMIT ?1"
    } else {
        "SELECT rowid,content FROM chunks WHERE rowid<?2 ORDER BY rowid DESC LIMIT ?1"
    })?;
    let mut rows = if pending {
        statement.query([BATCH_ROWS])?
    } else {
        statement.query(params![BATCH_ROWS, cursor])?
    };
    let mut last = None;
    while remaining_bytes > 0 {
        let Some(row) = rows.next()? else {
            break;
        };
        let rowid: i64 = row.get(0)?;
        let content: Option<String> = row.get(1)?;
        remaining_bytes = remaining_bytes.saturating_sub(content.as_ref().map_or(0, String::len));
        project_stored_chunk(
            &tx,
            rowid,
            content.as_deref().unwrap_or_default(),
            pending,
            legacy_complete && !pending,
        )?;
        last = Some(rowid);
    }
    drop(rows);
    drop(statement);
    if pending {
        if let Some(last) = last {
            tx.execute("DELETE FROM word_search_pending WHERE rowid<=?", [last])?;
        }
    } else {
        tx.execute("UPDATE word_search_state SET cursor=? WHERE id=1", [last])?;
    }
    admit_scan_journal(checkpoint)?;
    tx.commit()?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_index_already_written_covers_the_same_characters() {
        assert_eq!(REVISION, 5);
        let kind = |character| match script(character) {
            Some(Script::Whole(WholeWords::Devanagari)) => "Devanagari",
            Some(Script::Whole(WholeWords::Telugu)) => "Telugu",
            Some(Script::Whole(WholeWords::Arabic)) => unreachable!(),
            Some(Script::Thai) => "Thai",
            Some(Script::Myanmar) => "Myanmar",
            Some(Script::Kana) => "Kana",
            Some(Script::Han) => "Han",
            None => "",
        };
        let mut runs: Vec<(&str, u32, u32)> = Vec::new();
        for character in '\0'..=char::MAX {
            let (kind, at) = (kind(character), u32::from(character));
            match runs.last_mut() {
                Some((before, _, end)) if *before == kind && *end + 1 == at => *end = at,
                _ => runs.push((kind, at, at)),
            }
        }
        runs.retain(|(kind, ..)| !kind.is_empty());
        assert_eq!(
            runs,
            [
                ("Devanagari", 0x0900, 0x0963),
                ("Devanagari", 0x0966, 0x096f),
                ("Devanagari", 0x0971, 0x097f),
                ("Telugu", 0x0c00, 0x0c63),
                ("Thai", 0x0e00, 0x0e7f),
                ("Myanmar", 0x1000, 0x109f),
                ("Han", 0x3005, 0x3007),
                ("Kana", 0x3041, 0x309f),
                ("Kana", 0x30a1, 0x30fa),
                ("Kana", 0x30fc, 0x30ff),
                ("Kana", 0x31f0, 0x31ff),
                ("Han", 0x3400, 0x4dbf),
                ("Han", 0x4e00, 0x9fff),
                ("Myanmar", 0xa9e0, 0xa9ff),
                ("Myanmar", 0xaa60, 0xaa7f),
                ("Han", 0xf900, 0xfaff),
                ("Kana", 0xff66, 0xff9f),
                ("Myanmar", 0x116d0, 0x116ff),
                ("Han", 0x20000, 0x2ee5f),
                ("Han", 0x2f800, 0x2fa1f),
                ("Han", 0x30000, 0x3347f),
            ]
        );
    }

    fn matches(conn: &Connection, query: &str) -> Vec<i64> {
        let expression = project_expression(&format!("\"{query}\""));
        conn.prepare("SELECT rowid FROM word_chunks WHERE word_chunks MATCH ? ORDER BY rowid")
            .unwrap()
            .query_map([expression], |row| row.get(0))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap()
    }

    #[test]
    fn projection_resumes_and_older_writes_invalidate_reused_rowids() {
        use crate::generation::read_stamp;
        let root = crate::test_support::reserve_temp_path("word-search-upgrade");
        let mut conn = crate::db::open_index(&root).unwrap();
        let original_generation = read_stamp(&conn).unwrap();
        assert_eq!(original_generation.generation, Some(1));
        assert_eq!(original_generation.user_version, 1);
        clear_schema(&conn).unwrap();
        conn.execute_batch(
            "INSERT INTO chunks(rowid,content,path,stream) VALUES
                (10,'今天的预算是1200元','a.md','notes'),
                (11,'any English text','b.md','notes'),
                (6000,'ฉันไปเที่ยวกับเพื่อนเมื่อวาน','c.md','notes');
             WITH RECURSIVE n(i) AS (SELECT 12 UNION ALL SELECT i+1 FROM n WHERE i<5000)
             INSERT INTO chunks(rowid,content,path,stream)
                SELECT i,'English filler','filler.md','notes' FROM n;
             INSERT INTO chunk_sources(rowid,path,stream) SELECT rowid,path,stream FROM chunks;",
        )
        .unwrap();
        ensure_schema(&conn, false).unwrap();
        let cursor = |conn: &Connection| {
            conn.query_row("SELECT cursor FROM word_search_state WHERE id=1", [], |r| {
                r.get::<_, Option<i64>>(0)
            })
            .unwrap()
        };

        assert!(advance_batch(&mut conn, &|| Ok(())).unwrap());
        let committed = cursor(&conn).unwrap();
        assert!(committed > 10 && committed < 6000);
        assert_eq!(matches(&conn, "เพื่อน"), [6000]);
        assert!(advance_batch(&mut conn, &|| Err("stopped".into())).is_err());
        assert_eq!(cursor(&conn), Some(committed));
        assert!(matches(&conn, "预算").is_empty());

        // An old connection reuses a previously indexed row already passed by the cursor.
        // Its trigger must admit scripts occurring after an embedded NUL too.
        conn.execute_batch(
            "BEGIN;
             DELETE FROM chunk_sources WHERE rowid=6000;
             DELETE FROM chunks WHERE rowid=6000;
             INSERT INTO chunks(rowid,content,path,stream)
                VALUES (6000,'prefix'||char(0)||'သူကျောင်းသွားတယ်','c.md','notes');
             INSERT INTO chunk_sources(rowid,path,stream) VALUES (6000,'c.md','notes');
             COMMIT;",
        )
        .unwrap();
        assert!(matches(&conn, "เพื่อน").is_empty());
        assert!(matches(&conn, "ကျောင်း").is_empty());
        assert!(!complete(&conn).unwrap());
        drop(conn);

        crate::scan::scan_journal(&root, false).unwrap();
        let conn = crate::db::open_index_reader(&root).unwrap();
        assert_eq!(matches(&conn, "预算"), [10]);
        assert_eq!(matches(&conn, "ကျောင်း"), [6000]);
        assert!(matches(&conn, "เพือน").is_empty());
        assert!(complete(&conn).unwrap());
        assert_eq!(read_stamp(&conn).unwrap(), original_generation);
        assert_eq!(
            conn.query_row(
                "SELECT rowid FROM chunks WHERE chunks MATCH 'English' AND rowid=11",
                [],
                |r| r.get::<_, i64>(0)
            )
            .unwrap(),
            11
        );
        drop(conn);
        std::fs::remove_dir_all(root).unwrap();
    }
}

#[cfg(test)]
#[test]
fn adding_a_script_keeps_the_others_searchable_while_entries_are_read_again() {
    let added = ["पुणे", "పాట"];
    // Revision 2 had neither script, and revision 3 only Devanagari.
    for (revision, missing) in [(2, "2,3"), (3, "3")] {
        let mut conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE VIRTUAL TABLE chunks USING fts5(content,path UNINDEXED,agent UNINDEXED);
             CREATE TABLE chunk_sources(rowid INTEGER PRIMARY KEY, path TEXT, stream TEXT);
             INSERT INTO chunks(rowid,content,path,agent) VALUES
                (1,'ฉันไปเที่ยวกับเพื่อนเมื่อวาน','th.md','note'), (2,'पुणे में बैठक','hi.md','note'),
                (3,'ఈ పాట బాగుంది','te.md','note');
             INSERT INTO chunk_sources SELECT rowid,path,'notes' FROM chunks;",
        )
        .unwrap();
        ensure_schema(&conn, false).unwrap();
        advance(&mut conn, &|| Ok(()), true);
        conn.execute_batch(&format!(
            "DELETE FROM word_chunks WHERE rowid IN ({missing});
             UPDATE word_search_state SET revision={revision};"
        ))
        .unwrap();
        let found = |conn: &Connection, word: &str| -> i64 {
            conn.query_row(
                "SELECT count(*) FROM word_chunks WHERE word_chunks MATCH ?",
                [project_expression(&format!("\"{word}\""))],
                |row| row.get(0),
            )
            .unwrap()
        };
        ensure_schema(&conn, false).unwrap();
        assert!(available(&conn).unwrap() && !complete(&conn).unwrap());
        assert_eq!(found(&conn, "เพื่อน"), 1);
        assert_eq!(
            added.map(|word| found(&conn, word)),
            [i64::from(revision == 3), 0]
        );
        advance(&mut conn, &|| Ok(()), true);
        assert!(complete(&conn).unwrap());
        assert_eq!(found(&conn, "เพื่อน"), 1);
        assert_eq!(added.map(|word| found(&conn, word)), [1, 1]);
    }
}

#[cfg(test)]
#[test]
fn daily_word_scan_repairs_a_calendar_row_rewritten_by_an_older_writer() {
    use rusqlite::OptionalExtension;
    let mut conn = Connection::open_in_memory().unwrap();
    conn.execute_batch(
        "CREATE VIRTUAL TABLE chunks USING fts5(content,path UNINDEXED,agent UNINDEXED);
         CREATE TABLE chunk_sources(rowid INTEGER PRIMARY KEY, path TEXT, stream TEXT);
         INSERT INTO chunks(rowid,content,path,agent) VALUES (14,'今天的预算是1200元','calendar.md','calendar');
         INSERT INTO chunk_sources VALUES (14,'calendar.md','calendar');",
    )
    .unwrap();
    ensure_schema(&conn, false).unwrap();
    advance(&mut conn, &|| Ok(()), true);
    assert!(complete(&conn).unwrap());
    for content in ["ฉันไปเที่ยวกับเพื่อนเมื่อวาน", "English replacement", "旅行安排"]
    {
        conn.execute("UPDATE chunks SET content=? WHERE rowid=14", [content])
            .unwrap();
        assert!(!complete(&conn).unwrap());
        advance(&mut conn, &|| Ok(()), true);
        assert!(complete(&conn).unwrap());
        let result: Option<String> = conn
            .query_row("SELECT content FROM word_chunks WHERE rowid=14", [], |r| {
                r.get(0)
            })
            .optional()
            .unwrap();
        assert_eq!(
            result,
            uses_word_search(content).then(|| project(content).text)
        );
    }
}

#[cfg(test)]
#[test]
fn japanese_kana_uses_icu_while_chinese_stays_on_jieba_and_not_precedence_holds() {
    let mut conn = Connection::open_in_memory().unwrap();
    conn.execute_batch(
        "CREATE VIRTUAL TABLE chunks USING fts5(content,path UNINDEXED,agent UNINDEXED);
         CREATE TABLE chunk_sources(rowid INTEGER PRIMARY KEY, path TEXT, stream TEXT);
         INSERT INTO chunks(rowid,content,path,agent) VALUES
            (1,'会議室の予約を田中さんに頼んだ。','ja1.md','note'),
            (2,'田中さんに電話した。','ja2.md','note'),
            (3,'プロジェクトの進捗を確認するミーティングを設定しました。','ja3.md','note'),
            (4,'東京都の補助金について調べた。','ja4.md','note'),
            (5,'東京駅で山田太郎さんと待ち合わせ。','ja5.md','note'),
            (6,'自転車で駅まで走った。','ja6.md','note'),
            (7,'引っ越しの荷物を運んだ。','ja7.md','note'),
            (8,'契約書にサインした。','ja8.md','note'),
            (9,'今天的会议讨论了预算。','zh1.md','note'),
            (10,'明天去东京开会。','zh2.md','note'),
            (11,'我们需要确认项目进度。','zh3.md','note');
         INSERT INTO chunk_sources SELECT rowid,path,'notes' FROM chunks;",
    )
    .unwrap();
    ensure_schema(&conn, false).unwrap();
    advance(&mut conn, &|| Ok(()), true);
    assert!(complete(&conn).unwrap());

    let query_expr = |expr: &str| -> Vec<i64> {
        let projected = project_expression(expr);
        conn.prepare("SELECT rowid FROM word_chunks WHERE word_chunks MATCH ? ORDER BY rowid")
            .unwrap()
            .query_map([projected], |row| row.get(0))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap()
    };

    for (q, expected) in [
        ("\"会議\"", vec![1]),
        ("\"会議室\"", vec![1]),
        ("\"田中\"", vec![1, 2]),
        ("\"田中さん\"", vec![1, 2]),
        ("\"プロジェクト\"", vec![3]),
        ("\"ミーティング\"", vec![3]),
        ("\"東京\"", vec![4, 5]),
        ("\"山田太郎\"", vec![5]),
        ("\"山田\"", vec![5]),
        ("\"引っ越し\"", vec![7]),
        ("\"契約\"", vec![8]),
        ("\"契約書\"", vec![8]),
        ("\"田中\" AND \"会議室\"", vec![1]),
        ("\"京都\"", vec![]),
        ("\"車\"", vec![]),
        ("\"会议\"", vec![9]),
        ("\"预算\"", vec![9]),
        ("\"东京\"", vec![10]),
        ("\"开会\"", vec![10]),
        ("\"项目\"", vec![11]),
        ("\"进度\"", vec![11]),
    ] {
        assert_eq!(query_expr(q), expected, "query={q}");
    }

    // RHS-diverged NOT must parenthesize the diverged OR branch.
    assert_eq!(query_expr("\"田中\" NOT \"会議室\""), vec![2]);

    // Mixed Korean+Japanese, diverged prefix atoms, escaped quotes, and WORD_PREFIX reservation.
    for (expr, required_fragments) in [
        ("\"서울\"* AND \"東京\"", vec!["\"서울\"* AND "]),
        (
            "(\"책\" OR \"책은\") AND \"東京\"",
            vec!["(\"책\" OR \"책은\") AND "],
        ),
        ("\"a\"\"b東京\"", vec!["\"a\"\"b"]),
        ("\"会議室\"*", vec!["\"* OR \"", "\"*)"]),
    ] {
        let projected = project_expression(expr);
        for fragment in required_fragments {
            assert!(
                projected.contains(fragment),
                "projected {expr} missing {fragment}: {projected}"
            );
        }
        let res = conn.prepare("SELECT rowid FROM word_chunks WHERE word_chunks MATCH ?");
        assert!(res.is_ok(), "invalid FTS5 SQL for {expr}: {projected}");
        let rows: rusqlite::Result<Vec<i64>> = res
            .unwrap()
            .query_map([&projected], |row| row.get(0))
            .unwrap()
            .collect();
        assert!(rows.is_ok(), "FTS5 match failed for {expr}: {projected}");
    }
    let reserved = project_expression(&format!("\"foo{WORD_PREFIX}bar\" AND \"東京\""));
    assert!(
        reserved.starts_with("\"foo   bar\" AND "),
        "WORD_PREFIX must be reserved in literal atoms: {reserved}"
    );
}

#[cfg(test)]
#[test]
fn revision_one_index_reports_unavailable_read_only_and_upgrades_additively() {
    use crate::generation::read_stamp;
    let root = crate::test_support::reserve_temp_path("word-search-rev1-upgrade");
    let conn = crate::db::open_index(&root).unwrap();
    let original_generation = read_stamp(&conn).unwrap();
    assert_eq!(original_generation.generation, Some(1));
    assert_eq!(original_generation.user_version, 1);

    // Seed a genuine revision=1 index: v1 triggers without Kana, stale Jieba
    // posting for a Japanese row, and a kana-only row absent from word_chunks.
    clear_schema(&conn).unwrap();
    let v1_pattern = "*[\u{0e00}-\u{0e7f}\u{1000}-\u{109f}\u{a9e0}-\u{a9ff}\u{aa60}-\u{aa7f}\u{116d0}-\u{116ff}\u{3005}-\u{3007}\u{3400}-\u{4dbf}\u{4e00}-\u{9fff}\u{f900}-\u{faff}\u{20000}-\u{2ee5f}\u{2f800}-\u{2fa1f}\u{30000}-\u{3347f}]*";
    conn.execute_batch(&format!(
        "CREATE VIRTUAL TABLE word_chunks USING fts5(content);
         CREATE TABLE word_search_pending(rowid INTEGER PRIMARY KEY);
         CREATE TABLE word_search_state(id INTEGER PRIMARY KEY, revision INTEGER NOT NULL, cursor INTEGER);
         CREATE TRIGGER word_source_insert AFTER INSERT ON chunk_sources BEGIN
           DELETE FROM word_chunks WHERE rowid=new.rowid;
           INSERT OR IGNORE INTO word_search_pending
             SELECT new.rowid FROM chunks WHERE rowid=new.rowid
               AND (content GLOB '{v1_pattern}' OR instr(content,char(0))>0);
         END;
         CREATE TRIGGER word_source_delete AFTER DELETE ON chunk_sources BEGIN
           DELETE FROM word_chunks WHERE rowid=old.rowid;
           DELETE FROM word_search_pending WHERE rowid=old.rowid;
         END;
         CREATE TRIGGER word_content_insert AFTER INSERT ON chunks_content
         WHEN new.c0 GLOB '{v1_pattern}' OR instr(new.c0,char(0))>0 BEGIN
           INSERT OR IGNORE INTO word_search_pending VALUES (new.id);
         END;
         CREATE TRIGGER word_content_delete AFTER DELETE ON chunks_content
         WHEN EXISTS (SELECT 1 FROM word_chunks_docsize WHERE id=old.id) BEGIN
           INSERT OR IGNORE INTO word_search_pending VALUES (old.id);
         END;
         INSERT INTO word_search_state VALUES (1, 1, NULL);"
    ))
    .unwrap();
    let stale_jieba =
        project_with_mode("東京都の補助金について調べた。", HanMode::Jieba, false).text;
    let zh_jieba = project_with_mode("今天的会议讨论了预算。", HanMode::Jieba, false).text;
    conn.execute(
        "INSERT INTO chunks(rowid,content,path,stream) VALUES
            (1,'東京都の補助金について調べた。','ja.md','notes'),
            (2,'ミーティングを設定しました','kana.md','notes'),
            (3,'今天的会议讨论了预算。','zh.md','notes')",
        [],
    )
    .unwrap();
    conn.execute_batch(
        "INSERT INTO chunk_sources(rowid,path,stream) SELECT rowid,path,stream FROM chunks;",
    )
    .unwrap();
    conn.execute("DELETE FROM word_search_pending", []).unwrap();
    conn.execute(
        "INSERT INTO word_chunks(rowid,content) VALUES (1,?)",
        [&stale_jieba],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO word_chunks(rowid,content) VALUES (3,?)",
        [&zh_jieba],
    )
    .unwrap();
    drop(conn);

    // Read-only reader sees revision=1 as unavailable.
    let ro = crate::db::open_index_reader(&root).unwrap();
    assert!(!available(&ro).unwrap());
    assert!(!complete(&ro).unwrap());
    drop(ro);

    // Next scan upgrades additively to current REVISION without bumping generation.
    crate::scan::scan_journal(&root, false).unwrap();
    let conn = crate::db::open_index_reader(&root).unwrap();
    assert!(available(&conn).unwrap());
    assert!(complete(&conn).unwrap());
    let rev: i64 = conn
        .query_row(
            "SELECT revision FROM word_search_state WHERE id=1",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(rev, REVISION);
    assert_eq!(read_stamp(&conn).unwrap(), original_generation);
    let find = |q: &str| -> Vec<i64> {
        conn.prepare("SELECT rowid FROM word_chunks WHERE word_chunks MATCH ? ORDER BY rowid")
            .unwrap()
            .query_map([project_expression(&format!("\"{q}\""))], |r| r.get(0))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap()
    };
    assert_eq!(find("東京"), vec![1]);
    assert!(find("京都").is_empty());
    assert_eq!(find("ミーティング"), vec![2]);
    assert_eq!(find("预算"), vec![3]);
    drop(conn);

    // Confirm the upgraded triggers themselves admit fresh Kana-only writes
    // (simulating an older writer inserting directly into chunks/chunk_sources).
    let rw = Connection::open(root.join(crate::db::INDEX_DIR).join(crate::db::DB_NAME)).unwrap();
    rw.execute(
        "INSERT INTO chunks(rowid,content,path,stream) VALUES (99,'スプリントのふりかえり','ja_trigger.md','notes')",
        [],
    )
    .unwrap();
    rw.execute(
        "INSERT INTO chunk_sources(rowid,path,stream) VALUES (99,'ja_trigger.md','notes')",
        [],
    )
    .unwrap();
    assert!(!complete(&rw).unwrap());
    let pending: Vec<i64> = rw
        .prepare("SELECT rowid FROM word_search_pending ORDER BY rowid")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    assert_eq!(pending, vec![99]);
    drop(rw);
    std::fs::remove_dir_all(root).unwrap();
}

#[cfg(test)]
#[test]
fn arabic_upgrade_resumes_newest_first_and_invalidates_old_writes() {
    let mut db = Connection::open_in_memory().unwrap();
    db.execute_batch("CREATE VIRTUAL TABLE chunks USING fts5(content);
        CREATE TABLE chunk_sources(rowid INTEGER PRIMARY KEY,path TEXT,stream TEXT);
        CREATE TABLE memory_originals(source_key TEXT,path TEXT,stream TEXT);
        INSERT INTO chunk_sources VALUES(1,'ar','m'),(2,'zh','m');
        INSERT INTO memory_originals VALUES('a','ar','m'),('b','zh','m');
        CREATE VIRTUAL TABLE word_chunks USING fts5(content);
        CREATE TABLE word_search_pending(rowid INTEGER PRIMARY KEY);
        CREATE TABLE word_search_state(id INTEGER PRIMARY KEY,revision INTEGER NOT NULL,cursor INTEGER);
        INSERT INTO word_search_state VALUES(1,4,NULL);
        CREATE TRIGGER word_source_insert AFTER INSERT ON chunk_sources BEGIN SELECT 1; END;
        CREATE TRIGGER word_source_delete AFTER DELETE ON chunk_sources BEGIN SELECT 1; END;
        CREATE TRIGGER word_content_insert AFTER INSERT ON chunks_content BEGIN SELECT 1; END;
        CREATE TRIGGER word_content_delete AFTER DELETE ON chunks_content BEGIN SELECT 1; END;
        INSERT INTO chunks(rowid,content) VALUES(1,'الشركة'),(5000,'شركتنا');
        WITH RECURSIVE n(i) AS (VALUES(2) UNION ALL SELECT i+1 FROM n WHERE i<4999)
        INSERT INTO chunks(rowid,content) SELECT i,'other' FROM n;
        UPDATE chunks SET content='甲' WHERE rowid=2;
        UPDATE chunks SET content='甲 甲 丙 丙' WHERE rowid=3;").unwrap();
    for (rowid, text) in [(2, "甲"), (3, "甲 甲 丙 丙")] {
        db.execute(
            "INSERT INTO word_chunks(rowid,content) VALUES(?,?)",
            params![rowid, project(text).text],
        )
        .unwrap();
    }
    let winner = |db: &Connection| {
        db.query_row(
            "SELECT rowid FROM word_chunks WHERE word_chunks MATCH ? ORDER BY rank LIMIT 1",
            [project("甲").text],
            |r| r.get::<_, i64>(0),
        )
        .unwrap()
    };
    let first = winner(&db);
    ensure_schema(&db, false).unwrap();
    let ids = |db: &Connection| {
        db.prepare("SELECT rowid FROM arabic_chunks ORDER BY rowid")
            .unwrap()
            .query_map([], |r| r.get::<_, i64>(0))
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap()
    };
    advance_batch(&mut db, &|| Ok(())).unwrap();
    assert_eq!(ids(&db), [5000]);
    assert_eq!(winner(&db), first);
    assert!(memory_source_complete(&db, "b", true).unwrap());
    assert!(memory_source_complete(&db, "a", false).unwrap());
    assert!(!memory_source_complete(&db, "a", true).unwrap());
    assert!(advance_batch(&mut db, &|| Err("pause".into())).is_err());
    assert_eq!(ids(&db), [5000]);
    ensure_schema(&db, false).unwrap();
    advance(&mut db, &|| Ok(()), true);
    assert_eq!(ids(&db), [1, 5000]);
    assert_eq!(winner(&db), first);
    db.execute("UPDATE chunks SET content='other' WHERE rowid=5000", [])
        .unwrap();
    assert!(!complete(&db).unwrap());
    advance(&mut db, &|| Ok(()), true);
    assert_eq!(ids(&db), [1]);
    db.execute("UPDATE word_search_state SET revision=4", [])
        .unwrap();
    ensure_schema(&db, false).unwrap();
    assert!(ids(&db).is_empty());
}

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Additive word postings for scripts whose words are not separated by spaces.

use std::fmt::Write as _;
use std::ops::Range;
use std::sync::LazyLock;
use std::time::{Duration, Instant};

use icu_segmenter::{WordSegmenter, options::WordBreakOptions};
use rusqlite::{Connection, TransactionBehavior, params};
use unicode_normalization::UnicodeNormalization;

use crate::{StoreError, db::admit_scan_journal};

mod baked;

/// Revision of the separate word projection, independent of the base index.
pub const REVISION: i64 = 1;

/// The base shadow-table triggers disappear when an older binary rebuilds FTS.
pub const TRACKING_TRIGGERS: &str = "SELECT count(*)=4 FROM sqlite_schema WHERE type='trigger'
    AND name IN ('word_source_insert','word_source_delete','word_content_insert','word_content_delete')";
const BATCH_ROWS: i64 = 4096;
const BATCH_BYTES: usize = 2 * 1024 * 1024;
const SCAN_BUDGET: Duration = Duration::from_secs(15);
const WORD_PREFIX: char = '\u{e000}';

#[derive(Clone, Copy, Eq, PartialEq)]
enum Script {
    Han,
    Thai,
    Myanmar,
}

// The same ranges gate both the Rust projection and the older-writer queue.
const SCRIPT_RANGES: &[(Script, char, char)] = &[
    (Script::Thai, '\u{0e00}', '\u{0e7f}'),
    (Script::Myanmar, '\u{1000}', '\u{109f}'),
    (Script::Myanmar, '\u{a9e0}', '\u{a9ff}'),
    (Script::Myanmar, '\u{aa60}', '\u{aa7f}'),
    (Script::Myanmar, '\u{116d0}', '\u{116ff}'),
    (Script::Han, '\u{3005}', '\u{3007}'),
    (Script::Han, '\u{3400}', '\u{4dbf}'),
    (Script::Han, '\u{4e00}', '\u{9fff}'),
    (Script::Han, '\u{f900}', '\u{faff}'),
    (Script::Han, '\u{20000}', '\u{2ee5f}'),
    (Script::Han, '\u{2f800}', '\u{2fa1f}'),
    (Script::Han, '\u{30000}', '\u{3347f}'),
];

fn script(character: char) -> Option<Script> {
    SCRIPT_RANGES
        .iter()
        .find(|&&(_, start, end)| (start..=end).contains(&character))
        .map(|&(script, _, _)| script)
}

/// Whether text can use the additional postings. The ordinary path remains cheap.
pub fn uses_word_search(text: &str) -> bool {
    !text.is_ascii() && text.chars().any(|character| script(character).is_some())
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
        let before = self.text.len();
        self.text.push(' ');
        self.text.push(WORD_PREFIX);
        // unicode61 sees this as a single token, even for words with vowel
        // signs. NFC makes canonically equivalent spellings agree.
        for byte in text.nfc().collect::<String>().bytes() {
            write!(self.text, "{byte:02x}").expect("write to String");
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

fn project(text: &str) -> Projection {
    static JIEBA: LazyLock<jieba_rs::Jieba> = LazyLock::new(|| {
        // Jieba 0.10.4's default dictionary, with a pure-Rust decoder.
        let compressed = &include_bytes!("word_search/data/jieba-dict.txt.gz")[..];
        let decoder = flate2::read::GzDecoder::new(compressed);
        jieba_rs::Jieba::with_dict(&mut std::io::BufReader::new(decoder))
            .expect("valid bundled Jieba dictionary")
    });
    static SEA_SEGMENTER: LazyLock<WordSegmenter> = LazyLock::new(|| {
        WordSegmenter::try_new_lstm_unstable(&baked::Provider, WordBreakOptions::default())
            .expect("compiled Southeast Asian word segmenter data")
    });
    let mut result = Projection {
        text: String::with_capacity(text.len()),
        replacements: Vec::new(),
    };
    let mut cursor = 0;
    while cursor < text.len() {
        let rest = &text[cursor..];
        let current = rest.chars().next().and_then(script);
        let end = rest
            .char_indices()
            .find(|&(_, ch)| script(ch) != current)
            .map_or(text.len(), |(offset, _)| cursor + offset);
        let run = &text[cursor..end];
        match current {
            None => result.push_literal(run),
            Some(Script::Han) => {
                let mut start = cursor;
                for token in JIEBA.cut(run, true) {
                    result.push_word(token.word, start);
                    start += token.word.len();
                }
            }
            Some(Script::Thai | Script::Myanmar) => {
                let mut boundaries = SEA_SEGMENTER.as_borrowed().segment_str(run);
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

/// Transform compiled FTS operands and keep syntax and other scripts intact.
pub fn project_expression(expression: &str) -> String {
    project(expression).text
}

/// Map highlighted offsets in the projected text back to the stored text.
pub fn passage_spans(original: &str, marked: &str, projected: bool) -> Vec<Range<usize>> {
    if original.contains('\u{1}') {
        return Vec::new();
    }
    let projection = projected.then(|| project(original));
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
    let present: bool = conn.query_row(TRACKING_TRIGGERS, [], |r| r.get(0))?;
    if !present {
        return Ok(false);
    }
    conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM word_search_state WHERE id=1 AND revision=?)",
        [REVISION],
        |r| r.get(0),
    )
}

pub fn complete(conn: &Connection) -> rusqlite::Result<bool> {
    if !available(conn)? {
        return Ok(false);
    }
    conn.query_row(
        "SELECT cursor IS NULL AND NOT EXISTS (SELECT 1 FROM word_search_pending)
         FROM word_search_state WHERE id=1",
        [],
        |r| r.get(0),
    )
}

pub(crate) fn ensure_schema(conn: &Connection, empty_base: bool) -> rusqlite::Result<()> {
    if !empty_base && available(conn)? {
        return Ok(());
    }
    clear_schema(conn)?;
    let pattern = script_pattern();
    // Bundled FTS5 stores content in chunks_content (c0 is the first column).
    // An in-place FTS UPDATE deletes and reinserts this row, even when an
    // older writer leaves the source mapping untouched. Track dirtiness in
    // an ordinary table in the same transaction.
    conn.execute_batch(&format!(
        "CREATE VIRTUAL TABLE word_chunks USING fts5(content);
         CREATE TABLE word_search_pending(rowid INTEGER PRIMARY KEY);
         CREATE TABLE word_search_state(id INTEGER PRIMARY KEY, revision INTEGER NOT NULL, cursor INTEGER);
         CREATE TRIGGER word_source_insert AFTER INSERT ON chunk_sources BEGIN
           DELETE FROM word_chunks WHERE rowid=new.rowid;
           INSERT OR IGNORE INTO word_search_pending
             SELECT new.rowid FROM chunks WHERE rowid=new.rowid
               AND (content GLOB '{pattern}' OR instr(content,char(0))>0);
         END;
         CREATE TRIGGER word_source_delete AFTER DELETE ON chunk_sources BEGIN
           DELETE FROM word_chunks WHERE rowid=old.rowid;
           DELETE FROM word_search_pending WHERE rowid=old.rowid;
         END;
         CREATE TRIGGER word_content_insert AFTER INSERT ON chunks_content
         WHEN new.c0 GLOB '{pattern}' OR instr(new.c0,char(0))>0 BEGIN
           INSERT OR IGNORE INTO word_search_pending VALUES (new.id);
         END;
         CREATE TRIGGER word_content_delete AFTER DELETE ON chunks_content
         WHEN EXISTS (SELECT 1 FROM word_chunks_docsize WHERE id=old.id) BEGIN
           INSERT OR IGNORE INTO word_search_pending VALUES (old.id);
         END;"
    ))?;
    conn.execute(
        "INSERT INTO word_search_state VALUES (1, ?, ?)",
        params![REVISION, (!empty_base).then_some(i64::MIN)],
    )?;
    Ok(())
}

fn script_pattern() -> String {
    let mut glob = String::from("*[");
    for &(_, start, end) in SCRIPT_RANGES {
        write!(glob, "{start}-{end}").expect("write to String");
    }
    glob.push_str("]*");
    glob
}

/// Whether the additive backfill still owes any postings in this memory source.
pub fn memory_source_complete(conn: &Connection, source_key: &str) -> rusqlite::Result<bool> {
    if complete(conn)? {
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
             AND (s.rowid > (SELECT cursor FROM word_search_state WHERE id=1)
                  OR EXISTS (SELECT 1 FROM word_search_pending p WHERE p.rowid=s.rowid))
         )",
        params![source_key, script_pattern()],
        |r| r.get(0),
    )
}

pub(crate) fn clear_schema(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute_batch(
        "DROP TRIGGER IF EXISTS word_source_insert;
         DROP TRIGGER IF EXISTS word_source_delete;
         DROP TRIGGER IF EXISTS word_content_insert;
         DROP TRIGGER IF EXISTS word_content_delete;
         DROP TABLE IF EXISTS word_chunks;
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
    if !project_stored_chunk(conn, rowid, Some(content))? {
        conn.prepare_cached(
            "DELETE FROM word_chunks WHERE rowid=?1 AND
             EXISTS (SELECT 1 FROM word_search_pending WHERE rowid=?1)",
        )?
        .execute([rowid])?;
    }
    conn.prepare_cached("DELETE FROM word_search_pending WHERE rowid=?")?
        .execute([rowid])?;
    Ok(())
}

fn project_stored_chunk(
    conn: &Connection,
    rowid: i64,
    content: Option<&str>,
) -> rusqlite::Result<bool> {
    let Some(content) = content.filter(|text| uses_word_search(text)) else {
        return Ok(false);
    };
    let projected = project(content).text;
    conn.prepare_cached("INSERT OR REPLACE INTO word_chunks(rowid,content) VALUES (?,?)")?
        .execute(params![rowid, projected])?;
    Ok(true)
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
    let cursor: Option<i64> =
        conn.query_row("SELECT cursor FROM word_search_state WHERE id=1", [], |r| {
            r.get(0)
        })?;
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
        "SELECT rowid,content FROM chunks WHERE rowid>?2 ORDER BY rowid LIMIT ?1"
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
        if !project_stored_chunk(&tx, rowid, content.as_deref())? && pending {
            tx.prepare_cached("DELETE FROM word_chunks WHERE rowid=?")?
                .execute([rowid])?;
        }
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
        assert_eq!(matches(&conn, "预算"), [10]);
        assert!(advance_batch(&mut conn, &|| Err("stopped".into())).is_err());
        assert_eq!(cursor(&conn), Some(committed));
        assert!(matches(&conn, "เพื่อน").is_empty());

        // An old connection reuses a previously indexed row behind the cursor.
        // Its trigger must admit scripts occurring after an embedded NUL too.
        conn.execute_batch(
            "BEGIN;
             DELETE FROM chunk_sources WHERE rowid=10;
             DELETE FROM chunks WHERE rowid=10;
             INSERT INTO chunks(rowid,content,path,stream)
                VALUES (10,'prefix'||char(0)||'သူကျောင်းသွားတယ်','a.md','notes');
             INSERT INTO chunk_sources(rowid,path,stream) VALUES (10,'a.md','notes');
             COMMIT;",
        )
        .unwrap();
        assert!(matches(&conn, "预算").is_empty());
        assert!(matches(&conn, "ကျောင်း").is_empty());
        assert!(!complete(&conn).unwrap());
        drop(conn);

        crate::scan::scan_journal(&root, false).unwrap();
        let conn = crate::db::open_index_reader(&root).unwrap();
        assert_eq!(matches(&conn, "เพื่อน"), [6000]);
        assert_eq!(matches(&conn, "ကျောင်း"), [10]);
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

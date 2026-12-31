// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Bounded read-only FTS5 lookup for visual still text matching (`material_reviewed`).

use std::collections::BTreeSet;
use std::path::Path;
use std::time::Duration;

use rusqlite::{Connection, OpenFlags, params_from_iter};

use crate::matching;

/// One FTS5 candidate hit pointing to an indexed visual still description or OCR file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VisualStillFtsHit {
    pub day: String,
    pub stream: String,
    pub segment: String,
    pub path: String,
    pub agent: String,
    pub matched_token: String,
}

fn quote_fts_phrase(token: &str) -> String {
    format!("\"{}\"", token.replace('"', "\"\""))
}

fn is_supported_still_stream(stream: &str) -> bool {
    matches!(stream, "photos" | "import.image" | "screenshots")
        || solstone_core_format::screenshots::is_screenshots_stream_name(stream)
}

fn parse_segment_from_path(path: &str) -> Option<(String, String, String)> {
    let rel = path.strip_prefix("chronicle/").unwrap_or(path);
    let mut parts = rel.split('/');
    let day = parts.next()?.trim();
    let stream = parts.next()?.trim();
    let segment = parts.next()?.trim();
    let rest = parts.next()?;
    if day.is_empty() || stream.is_empty() || segment.is_empty() || rest.is_empty() {
        return None;
    }
    if !is_supported_still_stream(stream) {
        return None;
    }
    Some((day.to_owned(), stream.to_owned(), segment.to_owned()))
}

/// Search existing FTS5 `chunks` read-only for high-specificity literal tokens inside
/// supported visual still streams (`photos`, `import.image`, `screenshots`).
///
/// Explicitly excludes `import.email` attachments and non-still streams inside SQL so
/// out-of-scope rows cannot starve `max_hits`.
///
/// - Returns `Ok(None)` when `indexer/journal.sqlite` does not exist yet.
/// - Returns `Err(...)` when the database exists but is busy or unreadable, so callers
///   can distinguish incomplete FTS5 coverage from zero hits.
pub fn find_visual_still_token_hits(
    journal_root: &Path,
    tokens: &[String],
    max_hits: usize,
) -> Result<Option<Vec<VisualStillFtsHit>>, String> {
    if tokens.is_empty() || max_hits == 0 {
        return Ok(Some(Vec::new()));
    }
    let db_path = journal_root.join("indexer").join("journal.sqlite");
    match std::fs::metadata(&db_path) {
        Ok(meta) if meta.is_file() => {}
        Ok(_) => return Err("indexer sqlite path is not a file".to_owned()),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(err) => return Err(format!("indexer sqlite metadata error: {err}")),
    }

    let conn = Connection::open_with_flags(
        &db_path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .map_err(|err| format!("failed to open indexer sqlite read-only: {err}"))?;
    conn.busy_timeout(Duration::from_millis(250))
        .map_err(|err| format!("failed to configure busy timeout: {err}"))?;

    let mut seen_segments = BTreeSet::<(String, String, String)>::new();
    let mut hits = Vec::new();
    let per_token_limit = i64::try_from(max_hits.saturating_mul(2).max(4)).unwrap_or(16);

    for token in tokens {
        let trimmed = token.trim();
        if trimmed.is_empty() {
            continue;
        }
        let expr = quote_fts_phrase(trimmed);
        let words = matching::words_available(&conn, &expr)
            .map_err(|err| format!("failed to inspect visual still FTS index: {err}"))?;
        let mut stmt = conn.prepare_cached(&format!(
            "SELECT path, agent FROM chunks
             WHERE {}
               AND agent IN ('image_transcript', 'screenshot_transcript', 'screen_text')
               AND (stream IN ('photos', 'import.image', 'screenshots') OR stream LIKE '%\\_screenshots' ESCAPE '\\')
             ORDER BY day DESC, path ASC
             LIMIT ?",
            matching::predicate(&expr, words),
        )).map_err(|err| format!("failed to prepare visual still FTS query: {err}"))?;
        let mut values = matching::bindings(&expr, words);
        values.push(per_token_limit.to_string());
        let rows = stmt
            .query_map(params_from_iter(values.iter()), |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })
            .map_err(|err| format!("visual still FTS query failed: {err}"))?;
        for row in rows {
            let (path, agent) = row.map_err(|err| format!("visual still FTS row error: {err}"))?;
            let Some((day, stream, segment)) = parse_segment_from_path(&path) else {
                continue;
            };
            let key = (day.clone(), stream.clone(), segment.clone());
            if seen_segments.insert(key) {
                hits.push(VisualStillFtsHit {
                    day,
                    stream,
                    segment,
                    path,
                    agent,
                    matched_token: trimmed.to_owned(),
                });
                if hits.len() >= max_hits {
                    return Ok(Some(hits));
                }
            }
        }
    }

    Ok(Some(hits))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    struct TempRoot(std::path::PathBuf);

    impl TempRoot {
        fn new(prefix: &str) -> Self {
            static SEQ: AtomicU64 = AtomicU64::new(0);
            let n = SEQ.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!("{prefix}-{}-{n}", std::process::id()));
            std::fs::create_dir_all(&path).unwrap();
            Self(path)
        }
        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TempRoot {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn make_index(root: &Path) -> Connection {
        let dir = root.join("indexer");
        std::fs::create_dir_all(&dir).unwrap();
        let conn = Connection::open(dir.join("journal.sqlite")).unwrap();
        conn.execute_batch(
            "CREATE VIRTUAL TABLE chunks USING fts5(\
                content, path UNINDEXED, day UNINDEXED, facet UNINDEXED, \
                agent UNINDEXED, stream UNINDEXED, idx UNINDEXED, time_bucket UNINDEXED\
             );",
        )
        .unwrap();
        conn
    }

    #[test]
    fn absent_index_returns_none() {
        let dir = TempRoot::new("solstone-visual-stills-absent");
        let res = find_visual_still_token_hits(dir.path(), &["INV-99812".to_owned()], 3).unwrap();
        assert!(res.is_none());
    }

    #[test]
    fn email_attachments_do_not_starve_still_hits() {
        let dir = TempRoot::new("solstone-visual-stills-absent");
        let conn = make_index(dir.path());
        for i in 0..5 {
            conn.execute(
                "INSERT INTO chunks (content, path, day, facet, agent, stream, idx, time_bucket) \
                 VALUES (?1, ?2, '20261110', 'work', 'image_transcript', 'import.email', 0, '20261110')",
                rusqlite::params![
                    "Invoice INV-44821 attached",
                    format!("20261110/import.email/09000{i}_1/items/att1/image_transcript.md"),
                ],
            )
            .unwrap();
        }
        conn.execute(
            "INSERT INTO chunks (content, path, day, facet, agent, stream, idx, time_bucket) \
             VALUES ('Photo showing INV-44821 on whiteboard', \
                     '20261102/photos/141200_1/image_transcript.md', \
                     '20261102', 'work', 'image_transcript', 'photos', 0, '20261102')",
            [],
        )
        .unwrap();
        let hits = find_visual_still_token_hits(dir.path(), &["INV-44821".to_owned()], 2)
            .unwrap()
            .expect("index exists");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].stream, "photos");
        assert_eq!(hits[0].day, "20261102");
        assert_eq!(hits[0].segment, "141200_1");
    }
}

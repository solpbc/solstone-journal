// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use rusqlite::Connection;
use solstone_core_indexer_store::word_search;

pub(super) const BASE_MATCH: &str = "chunks MATCH ?";
pub(super) const WORD_MATCH_PREFIX: &str = "chunks.rowid IN (SELECT word_matches.rid FROM (";

pub(super) fn words_available(connection: &Connection, text: &str) -> rusqlite::Result<bool> {
    Ok(word_search::uses_word_search(text) && word_search::available(connection)?)
}

/// Observes coverage before planning and verifies that it still describes
/// the reads which followed. An older writer can reset or dirty the projection.
pub(super) enum WordCoverage {
    Unneeded,
    Incomplete,
    CompleteAt(i64),
}

impl WordCoverage {
    pub(super) fn read(connection: &Connection, text: &str) -> rusqlite::Result<Self> {
        if !word_search::uses_word_search(text) {
            return Ok(Self::Unneeded);
        }
        let version = Self::data_version(connection)?;
        Ok(if word_search::complete(connection)? {
            Self::CompleteAt(version)
        } else {
            Self::Incomplete
        })
    }

    pub(super) fn still_complete(&self, connection: &Connection) -> rusqlite::Result<bool> {
        Ok(match self {
            Self::Unneeded => true,
            Self::Incomplete => false,
            Self::CompleteAt(version) => *version == Self::data_version(connection)?,
        })
    }

    fn data_version(connection: &Connection) -> rusqlite::Result<i64> {
        connection.query_row("PRAGMA data_version", [], |row| row.get(0))
    }
}

pub(super) fn bindings(expression: &str, words: bool) -> Vec<String> {
    if words {
        vec![
            word_search::project_expression(expression),
            expression.to_owned(),
        ]
    } else {
        vec![expression.to_owned()]
    }
}

/// Only rows covered by the new projection are matched with its vocabulary.
/// This keeps legacy coverage while older content is being projected and
/// preserves the legacy branch of mixed-language OR on monolingual rows.
/// A saved day plan also checks the triggers in the query snapshot, since
/// an older reset can replace the base rows and leave the side table behind.
pub(super) fn word_matches(ranked: bool, passages: bool) -> String {
    let (word_score, base_score) = if ranked {
        (", bm25(word_chunks) AS score", ", bm25(chunks)")
    } else {
        ("", "")
    };
    let (word_kind, base_kind) = if passages {
        (", 1 AS projected", ", 0")
    } else {
        ("", "")
    };
    let revision = word_search::REVISION;
    let tracking_triggers = word_search::TRACKING_TRIGGERS;
    format!(
        "WITH projection(active) AS MATERIALIZED (
             SELECT ({tracking_triggers})
             AND EXISTS (SELECT 1 FROM word_search_state WHERE id=1 AND revision={revision})
         )
         SELECT rowid AS rid{word_score}{word_kind} FROM word_chunks WHERE (SELECT active FROM projection) AND word_chunks MATCH ?
         AND NOT EXISTS (SELECT 1 FROM word_search_pending p WHERE p.rowid=word_chunks.rowid)
         UNION ALL SELECT rowid{base_score}{base_kind} FROM chunks WHERE chunks MATCH ?
         AND CASE WHEN (SELECT active FROM projection) THEN NOT EXISTS (
             SELECT 1 FROM word_chunks_docsize w WHERE w.id=chunks.rowid
             AND NOT EXISTS (SELECT 1 FROM word_search_pending p WHERE p.rowid=chunks.rowid)
         ) ELSE 1 END"
    )
}

pub(super) fn predicate(words: bool) -> String {
    if words {
        format!(
            "{WORD_MATCH_PREFIX}{}) AS word_matches)",
            word_matches(false, false)
        )
    } else {
        BASE_MATCH.to_owned()
    }
}

pub(super) fn row_clause(clause: &str) -> Option<&str> {
    clause.strip_prefix(WORD_MATCH_PREFIX)?;
    clause.strip_prefix(&predicate(true))
}

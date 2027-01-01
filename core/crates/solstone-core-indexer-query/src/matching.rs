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
        Ok(
            if word_search::complete_for(connection, text.contains(word_search::is_arabic))? {
                Self::CompleteAt(version)
            } else {
                Self::Incomplete
            },
        )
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
    let arabic = words && expression.contains(word_search::is_arabic);
    bindings_for(expression, words, arabic)
}

pub(super) fn bindings_for(expression: &str, words: bool, arabic: bool) -> Vec<String> {
    let unread = unread_expression(expression);
    if !words {
        return vec![unread];
    }
    if arabic {
        vec![
            word_search::project_expression(&without_forms(expression, false)),
            unread,
            word_search::project_query(expression, true),
        ]
    } else {
        vec![word_search::project_expression(expression), unread]
    }
}

/// The same search for entries the word index hasn't read yet. The base index
/// splits Devanagari and Telugu at their vowel signs, so a prefix there would
/// match the start of an unrelated next word (काम, का मतलब). A Telugu or Arabic word has
/// hundreds of forms, too many to look up as loose letters, so only the first
/// is kept: the word as typed.
fn unread_expression(expression: &str) -> String {
    without_forms(expression, true)
}

fn without_forms(expression: &str, base: bool) -> String {
    let mut kept = String::with_capacity(expression.len());
    let mut whole_word = false;
    let mut expanded = false;
    for (index, part) in expression.split('"').enumerate() {
        if index % 2 == 1 {
            if !expanded {
                expanded = kept.ends_with('(')
                    && ((base && part.contains(word_search::is_telugu))
                        || part
                            .chars()
                            .any(|c| word_search::is_arabic(c) && !c.is_numeric()));
                kept.push('"');
                kept.push_str(part);
                kept.push('"');
            }
            whole_word = base && part.contains(word_search::is_whole_word_letter);
            continue;
        }
        let part = if whole_word {
            part.strip_prefix('*').unwrap_or(part)
        } else {
            part
        };
        if expanded && part == " OR " {
            continue;
        }
        expanded = false;
        kept.push_str(part);
    }
    kept
}

#[cfg(test)]
#[test]
fn an_entry_not_read_yet_is_searched_without_prefixes_or_expanded_forms() {
    for (expression, unread) in [
        (
            r#"("काम"* OR "कामे") AND "meet"* NOT "ab""c"*"#,
            r#"("काम" OR "कामे") AND "meet"* NOT "ab""c"*"#,
        ),
        (
            r#"("పాట" OR "పాటలు" OR "పాటలో"*) AND ("రవి" OR "రవికి") OR ("회의"* OR "회의가")"#,
            r#"("పాట") AND ("రవి") OR ("회의"* OR "회의가")"#,
        ),
        (r#""పాట" OR "పేట"* NOT "a""#, r#""పాట" OR "పేట" NOT "a""#),
        (
            r#"("పాట" AND "5.00") OR ("పాట" AND "5.00"*)"#,
            r#"("పాట" AND "5.00") OR ("పాట" AND "5.00"*)"#,
        ),
    ] {
        assert_eq!(unread_expression(expression), unread);
    }
}

/// Whether an entry the word index has read may also match in the base index
/// until it is read again. A version that adds a script reads every entry again,
/// and an entry in two scripts has only the older one's words until then. The
/// scripts added so far are the ones whose words are kept whole. A search with
/// `NOT` can't take either index's word for it: one that lacks the unwanted word
/// would let the entry through.
fn reads_ahead(expression: &str) -> bool {
    expression.contains(word_search::is_whole_word_letter)
        && !expression
            .split('"')
            .step_by(2)
            .any(|syntax| syntax.contains("NOT"))
}

/// Only rows covered by the new projection are matched with its vocabulary.
/// This keeps legacy coverage while older content is being projected and
/// preserves the legacy branch of mixed-language OR on monolingual rows.
/// A saved day plan also checks the triggers in the query snapshot, since
/// an older reset can replace the base rows and leave the side table behind.
fn matches(ranked: bool, passages: bool, ahead: bool, arabic: bool) -> String {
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
    // The cursor is where the reading has got to, and NULL once it's done.
    let read = if ahead {
        " AND (SELECT legacy_complete OR cursor IS NULL OR w.id>=cursor FROM word_search_state WHERE id=1)"
    } else {
        ""
    };
    let revision = word_search::REVISION;
    let tracking_triggers = word_search::TRACKING_TRIGGERS;
    let exclude = if arabic {
        " AND NOT EXISTS (SELECT 1 FROM arabic_chunks_docsize a WHERE a.id=chunks.rowid
             AND NOT EXISTS (SELECT 1 FROM word_search_pending p WHERE p.rowid=a.id))"
    } else {
        ""
    };
    let exclude_words = exclude.replace("chunks.rowid", "word_chunks.rowid");
    let extra = if arabic {
        let score = if ranked {
            ", bm25(arabic_chunks) AS score"
        } else {
            ""
        };
        let kind = if passages { ", 2 AS projected" } else { "" };
        format!(
            " UNION ALL SELECT rowid AS rid{score}{kind} FROM arabic_chunks
          WHERE (SELECT active FROM projection) AND arabic_chunks MATCH ?
          AND NOT EXISTS (SELECT 1 FROM word_search_pending p WHERE p.rowid=arabic_chunks.rowid)"
        )
    } else {
        String::new()
    };
    let matched = format!(
        "WITH projection(active) AS MATERIALIZED (
             SELECT ({tracking_triggers})
             AND EXISTS (SELECT 1 FROM word_search_state WHERE id=1 AND revision={revision})
         )
         SELECT rowid AS rid{word_score}{word_kind} FROM word_chunks WHERE (SELECT active FROM projection) AND word_chunks MATCH ?
         AND NOT EXISTS (SELECT 1 FROM word_search_pending p WHERE p.rowid=word_chunks.rowid){exclude_words}
         UNION ALL SELECT rowid{base_score}{base_kind} FROM chunks WHERE chunks MATCH ?
         AND CASE WHEN (SELECT active FROM projection) THEN NOT EXISTS (
             SELECT 1 FROM word_chunks_docsize w WHERE w.id=chunks.rowid{read}
             AND NOT EXISTS (SELECT 1 FROM word_search_pending p WHERE p.rowid=chunks.rowid)
         ){exclude} ELSE 1 END{extra}"
    );
    if ahead && ranked {
        // Both indexes can hold one entry, which is one result.
        let kind = if passages { ", projected" } else { "" };
        format!("SELECT rid, min(score) AS score{kind} FROM ({matched}) GROUP BY rid")
    } else {
        matched
    }
}

pub(super) fn predicate(expression: &str, words: bool) -> String {
    if words {
        word_predicate(
            reads_ahead(expression),
            expression.contains(word_search::is_arabic),
        )
    } else {
        BASE_MATCH.to_owned()
    }
}

fn word_predicate(ahead: bool, arabic: bool) -> String {
    format!(
        "{WORD_MATCH_PREFIX}{}) AS word_matches)",
        matches(false, false, ahead, arabic)
    )
}

/// A hidden name may be the reason the index rejected an activity for
/// `NOT`. Keep every original score and add only missing activity candidates.
/// Full row admission checks those against the original expression.
fn with_activities(words: bool, ranked: bool, arabic: bool) -> String {
    let postings = if words {
        matches(ranked, false, false, arabic)
    } else if ranked {
        "SELECT rowid AS rid, bm25(chunks) AS score FROM chunks WHERE chunks MATCH ?".to_owned()
    } else {
        "SELECT rowid AS rid FROM chunks WHERE chunks MATCH ?".to_owned()
    };
    format!(
        "WITH original AS MATERIALIZED ({postings}), positive AS ({postings})
         SELECT * FROM original UNION ALL SELECT * FROM positive
         WHERE EXISTS (SELECT 1 FROM activity_provenance p WHERE p.rowid=positive.rid)
         AND rid NOT IN (SELECT rid FROM original)"
    )
}

pub(super) fn activity_predicate(words: bool, arabic: bool) -> String {
    format!(
        "{WORD_MATCH_PREFIX}{}) AS word_matches)",
        with_activities(words, false, arabic)
    )
}

/// A plan that matches in both indexes, taken apart.
pub(super) struct WordClause<'a> {
    /// The rest of its conditions.
    pub(super) rest: &'a str,
    ahead: bool,
    arabic: bool,
    extra_activities: Option<bool>,
}

impl<'a> WordClause<'a> {
    pub(super) fn of(clause: &'a str) -> Option<Self> {
        clause.strip_prefix(WORD_MATCH_PREFIX)?;
        for arabic in [false, true] {
            for ahead in [false, true] {
                if let Some(rest) = clause.strip_prefix(&word_predicate(ahead, arabic)) {
                    return Some(Self {
                        rest,
                        ahead,
                        arabic,
                        extra_activities: None,
                    });
                }
            }
            for words in [false, true] {
                if let Some(rest) = clause.strip_prefix(&activity_predicate(words, arabic)) {
                    return Some(Self {
                        rest,
                        ahead: false,
                        arabic,
                        extra_activities: Some(words),
                    });
                }
            }
        }
        None
    }

    pub(super) fn binding_count(&self) -> usize {
        let per = 2 + usize::from(self.arabic);
        if self.extra_activities == Some(true) {
            2 * per
        } else {
            per
        }
    }

    /// Each row it matches once, with its rank, and which index a passage of it
    /// is marked in.
    pub(super) fn ranked(&self, passages: bool) -> String {
        if let Some(words) = self.extra_activities {
            return with_activities(words, true, self.arabic);
        }
        matches(true, passages, self.ahead, self.arabic)
    }
}

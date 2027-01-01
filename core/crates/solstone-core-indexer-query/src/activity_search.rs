// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Match an activity's visible words before the first-hit probe and page limit.

use rusqlite::{Connection, functions::FunctionFlags};
use solstone_core_indexer_store::word_search;

use crate::execute::{SqlPlan, row_index};
use crate::matching;

/// What remains of the indexed text for this agent.
pub enum ActivityText {
    Unchanged,
    Visible(String),
    Unavailable,
}

/// Read one activity by path, position and the digest proved by the index.
pub type ActivityTextReader = Box<dyn FnMut(&str, i64, &[u8]) -> ActivityText + Send>;

/// True if this also supplied the plan's postings and bindings.
pub(super) fn admit(plan: &mut SqlPlan, expression: &str, query: &str, words: bool) -> bool {
    // Use this attempt's actual words, before the plan expands decimal
    // spellings for transaction rows.
    let excluded = expression
        .split('"')
        .step_by(2)
        .any(|op| op.contains("NOT"));
    let bindings = matching::bindings(expression, words);
    // Use the same side of the word index as the postings. A pending
    // projection is read in the base index until the writer catches up.
    let arabic = words && expression.contains(word_search::is_arabic);
    let projected = if arabic {
        "CASE WHEN EXISTS (SELECT 1 FROM word_search_pending WHERE rowid=chunks.rowid) THEN 0
              WHEN EXISTS (SELECT 1 FROM arabic_chunks_docsize WHERE id=chunks.rowid) THEN 2
              ELSE EXISTS (SELECT 1 FROM word_chunks_docsize WHERE id=chunks.rowid) END"
    } else if words {
        "EXISTS (SELECT 1 FROM word_chunks_docsize w WHERE w.id=chunks.rowid
         AND NOT EXISTS (SELECT 1 FROM word_search_pending p WHERE p.rowid=w.id))"
    } else {
        "0"
    };
    let again = i32::from(excluded);
    plan.where_clause.push_str(&format!(
        " AND NOT EXISTS (SELECT 1 FROM activity_provenance a WHERE a.rowid=chunks.rowid
         AND NOT solstone_activity_matches(chunks.path,chunks.idx,a.digest,chunks.content,
         {again},{projected},?,?,?))"
    ));
    plan.params.push(bindings[0].clone());
    plan.params.push(bindings[usize::from(words)].clone());
    plan.params
        .push(bindings.get(2).cloned().unwrap_or_default());
    if excluded && let Some(positive) = crate::atomize::without_exclusions(query) {
        plan.key = None;
        plan.where_clause = plan.where_clause.replacen(
            matching::BASE_MATCH,
            &matching::activity_predicate(words, arabic),
            1,
        );
        plan.params.splice(
            ..1,
            bindings
                .into_iter()
                .chain(matching::bindings_for(&positive, words, arabic)),
        );
        return true;
    }
    false
}

pub(super) fn register(connection: &Connection, read: ActivityTextReader) -> rusqlite::Result<()> {
    let read = std::cell::RefCell::new(read);
    let scratch = std::cell::RefCell::new(None);
    connection.create_scalar_function(
        "solstone_activity_matches",
        9,
        FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DIRECTONLY,
        move |args| {
            let Some(idx) = row_index(args.get_raw(1)) else {
                return Ok(false);
            };
            let path = args.get_raw(0).as_str().unwrap_or_default();
            let digest = args.get_raw(2).as_blob().unwrap_or_default();
            let text = match read.borrow_mut()(path, idx, digest) {
                ActivityText::Unavailable => return Ok(false),
                ActivityText::Unchanged if !args.get::<bool>(4)? => return Ok(true),
                ActivityText::Unchanged => args.get::<String>(3)?,
                ActivityText::Visible(text) => text,
            };
            // This is a membership test only. Ranking, references and cursors
            // continue to use the journal index.
            let mut scratch = scratch.borrow_mut();
            let db: &Connection = match &*scratch {
                Some(db) => db,
                None => {
                    let db = Connection::open_in_memory()?;
                    db.execute_batch("CREATE VIRTUAL TABLE entry USING fts5(content)")?;
                    scratch.insert(db)
                }
            };
            let projected = args.get::<u8>(5)?;
            let text = if projected != 0 {
                word_search::project_content(&text, projected == 2)
            } else {
                text
            };
            let expression = args.get::<String>(match projected {
                1 => 6,
                2 => 8,
                _ => 7,
            })?;
            db.prepare_cached("INSERT OR REPLACE INTO entry(rowid,content) VALUES(1,?)")?
                .execute([text])?;
            db.prepare_cached("SELECT EXISTS(SELECT 1 FROM entry WHERE entry MATCH ?)")?
                .query_row([expression], |row| row.get::<_, bool>(0))
        },
    )
}

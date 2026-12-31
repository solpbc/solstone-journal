// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Edges follow their inputs.
//!
//! An edge file's rows depend on its own bytes and on what it was resolved
//! against: the names it looked up, the speaker index, the owner's timezone
//! and the extractor itself. `reconcile_edges` follows the bytes by mtime.
//! This module follows the rest. A change marks only the files it reaches as
//! stale, and a bounded pass brings stale files current one file at a time,
//! newest day first, so a long journal is never rebuilt in one transaction and
//! its connections never read empty.

use std::cmp::Reverse;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use solstone_core_format::paths::CHRONICLE_DIR;
use solstone_core_format::segment::day_of;
use solstone_core_indexer::discovery::in_deleted_segment;
use solstone_core_indexer::edges::EdgeError;
use solstone_core_indexer::edges::candidates::{EdgeResolver, LookupMode, is_owner_self_pronoun};
use solstone_core_indexer::edges::registry::{EdgeSourceKind, edge_source_for_rel};

use crate::StoreError;
use crate::scan::CALENDAR_PEOPLE_EDGES_PATH;

/// The `edge_files.mtime` of a file whose rows wait to be re-extracted
/// because something it was resolved against changed. No real file has it.
pub(crate) const STALE_EDGE_MTIME: i64 = -1;

/// Raise this when extraction changes what it produces from the same inputs.
/// Every edge file is then refreshed once, progressively.
pub(crate) const EDGE_EXTRACTOR_VERSION: i64 = 2;

const EXTRACTOR_PATH: &str = "edges:extractor";
const TIMEZONE_PATH: &str = "edges:timezone";
const SPEAKER_TIERS_PATH: &str = "edges:speaker-tiers";
const RETIRE_SPEAKER_MENTIONS_PATH: &str = "edges:retire-speaker-mentions";
const PRINCIPAL_PATH: &str = "edges:principal";
const ACTIVITY_IDS_PATH: &str = "edges:activity-ids";
const SPEAKERS_PATH: &str = "edges:speakers";
const CANDIDATES_PREFIX: &str = "edges:candidates:";
const CANDIDATE_POLITE_META_PREFIX: &str = "edges:candidates:meta:";
const SPEAKER_LABELS_SUFFIX: &str = "/talents/speaker_labels.json";

/// What one invalidation found.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct EdgeInvalidation {
    /// Edge files newly marked stale.
    pub marked: usize,
    /// The journal's people changed, so calendar invitees were linked again.
    pub people_changed: bool,
}

/// What one refresh pass did.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct EdgeRefresh {
    pub refreshed: usize,
    /// Stale files no longer on disk, left for the scan's removal.
    pub missing: usize,
    pub rows_inserted: usize,
    pub drops: usize,
    /// Files skipped for an invalid segment key.
    pub skipped: usize,
    pub failed: Vec<String>,
    pub warnings: Vec<solstone_core_cli_copy::MessageDetail>,
    /// Stale files left for a later pass.
    pub remaining: usize,
}

fn markers(conn: &Connection) -> Result<std::collections::BTreeMap<String, i64>, StoreError> {
    let mut statement =
        conn.prepare("SELECT path, mtime FROM edge_files WHERE path LIKE 'edges:%'")?;
    let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

fn set_marker(conn: &Connection, path: &str, value: i64) -> Result<(), StoreError> {
    conn.execute(
        "REPLACE INTO edge_files(path, mtime) VALUES (?, ?)",
        params![path, value],
    )?;
    Ok(())
}

fn mark_where(
    conn: &Connection,
    predicate: &str,
    args: &[&dyn rusqlite::ToSql],
) -> Result<usize, StoreError> {
    Ok(conn.execute(
        &format!(
            "UPDATE edge_files SET mtime = {STALE_EDGE_MTIME} \
             WHERE path NOT LIKE 'edges:%' AND mtime != {STALE_EDGE_MTIME} AND ({predicate})"
        ),
        args,
    )?)
}

/// Compare what edge files were resolved against with what they would be
/// resolved against now, and mark the files a difference reaches as stale.
/// Resolution runs outside any write transaction; each mark commits on its own.
pub(crate) fn invalidate_edges(
    conn: &mut Connection,
    journal: &Path,
    resolver: &mut EdgeResolver,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<EdgeInvalidation, StoreError> {
    let mut report = EdgeInvalidation::default();
    let known = markers(conn)?;
    let timezone = resolver.timezone_digest().map_err(edge_error)?;

    let everything = known.get(EXTRACTOR_PATH) != Some(&EDGE_EXTRACTOR_VERSION)
        || known.get(TIMEZONE_PATH) != Some(&timezone);
    if everything {
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        report.marked += mark_where(&tx, "1", &[])?;
        set_marker(&tx, EXTRACTOR_PATH, EDGE_EXTRACTOR_VERSION)?;
        set_marker(&tx, TIMEZONE_PATH, timezone)?;
        // Calendar guests are matched the same way, and aren't in a marked file.
        // Until they are linked again, a pass that finds this gone does it.
        tx.execute(
            "DELETE FROM edge_files WHERE path = ?",
            [CALENDAR_PEOPLE_EDGES_PATH],
        )?;
        crate::db::admit_scan_journal(checkpoint)?;
        tx.commit()?;
        report.people_changed = true;
    }

    // Retire old identity edges before the bounded refresh. A missing or
    // unreadable source cannot keep a formerly tentative name in a query.
    if !known.contains_key(SPEAKER_TIERS_PATH) {
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let suffix = format!("%{SPEAKER_LABELS_SUFFIX}");
        tx.execute("DELETE FROM edges WHERE path LIKE ?", [&suffix])?;
        report.marked += mark_where(&tx, "path LIKE ?", &[&suffix])?;
        set_marker(&tx, SPEAKER_TIERS_PATH, 1)?;
        crate::db::admit_scan_journal(checkpoint)?;
        tx.commit()?;
    }

    // Retire transcript-regex mention edges immediately in one atomic transaction
    // without touching spoke-with or any other edge kind.
    if !known.contains_key(RETIRE_SPEAKER_MENTIONS_PATH) {
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute(
            "DELETE FROM edges WHERE kind = 'mentioned' AND source = 'mention'",
            [],
        )?;
        set_marker(&tx, RETIRE_SPEAKER_MENTIONS_PATH, 1)?;
        crate::db::admit_scan_journal(checkpoint)?;
        tx.commit()?;
    }

    // Activity files kept no record of the ids they connect. Extract each once
    // more so that it does, and follows an entity the owner makes a place.
    if !known.contains_key(ACTIVITY_IDS_PATH) {
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        report.marked += mark_where(&tx, "path LIKE 'facets/%/activities/%'", &[])?;
        set_marker(&tx, ACTIVITY_IDS_PATH, 1)?;
        crate::db::admit_scan_journal(checkpoint)?;
        tx.commit()?;
    }

    let principal = resolver.principal_digest().map_err(edge_error)?;
    if known.get(PRINCIPAL_PATH) != Some(&principal) {
        let asked = {
            let mut statement = conn.prepare(
                "SELECT DISTINCT name, entity_id FROM edge_lookups \
                 WHERE facet = '' AND confident = ?",
            )?;
            let rows = statement.query_map([LookupMode::MessagingSender.to_sql()], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, Option<String>>(1)?))
            })?;
            rows.collect::<Result<Vec<_>, _>>()?
        };
        let mut changed = Vec::new();
        for (name, answered) in asked {
            if !is_owner_self_pronoun(&name) {
                continue;
            }
            let answer = resolver
                .answer("", LookupMode::MessagingSender, &name)
                .map_err(edge_error)?;
            if answer != answered {
                changed.push((name, answered));
            }
        }
        // Pre-upgrade screen files stored messaging sender lookups under
        // `confident = 0`. Mark any such screen file that looked up an owner
        // self-pronoun stale once so it refreshes under `MessagingSender`.
        let legacy_screen_paths = {
            let mut statement = conn.prepare(
                "SELECT DISTINCT path, name FROM edge_lookups \
                 WHERE facet = '' AND confident = ?",
            )?;
            let rows = statement.query_map([LookupMode::Standard.to_sql()], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })?;
            let mut paths = Vec::new();
            for row in rows {
                let (path, name) = row?;
                if is_owner_self_pronoun(&name)
                    && matches!(edge_source_for_rel(&path), Ok(Some(EdgeSourceKind::Screen)))
                {
                    paths.push(path);
                }
            }
            paths
        };
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let sender_mode = LookupMode::MessagingSender.to_sql();
        for (name, answered) in &changed {
            report.marked += mark_where(
                &tx,
                "path IN (SELECT path FROM edge_lookups \
                 WHERE facet = '' AND confident = ? AND name = ? AND entity_id IS ?)",
                &[&sender_mode, name, answered],
            )?;
        }
        for path in &legacy_screen_paths {
            report.marked += mark_where(&tx, "path = ?", &[path])?;
        }
        set_marker(&tx, PRINCIPAL_PATH, principal)?;
        crate::db::admit_scan_journal(checkpoint)?;
        tx.commit()?;
        report.people_changed = true;
    }

    let speakers = resolver.speakers_digest().map_err(edge_error)?;
    if known.get(SPEAKERS_PATH) != Some(&speakers) {
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        report.marked += mark_where(&tx, "path LIKE ?", &[&format!("%{SPEAKER_LABELS_SUFFIX}")])?;
        set_marker(&tx, SPEAKERS_PATH, speakers)?;
        crate::db::admit_scan_journal(checkpoint)?;
        tx.commit()?;
        report.people_changed = true;
    }

    // Each facet resolves against its own entities. A facet whose entities
    // are unchanged answers every name as before; for one that changed, ask
    // again only the names its files looked up.
    let mut facets = {
        let mut statement = conn.prepare("SELECT DISTINCT facet FROM edge_lookups")?;
        let rows = statement.query_map([], |row| row.get::<_, String>(0))?;
        rows.collect::<Result<Vec<_>, _>>()?
    };
    if !facets.iter().any(String::is_empty) {
        facets.push(String::new());
    }
    for facet in facets {
        crate::db::admit_scan_journal(checkpoint)?;
        let marker = format!("{CANDIDATES_PREFIX}{facet}");
        let meta_marker = format!("{CANDIDATE_POLITE_META_PREFIX}{facet}");
        let digest = resolver.candidates_digest(&facet).map_err(edge_error)?;
        let meta_digest = match resolver.polite_meta_digest(&facet) {
            // Its files keep their rows, and are checked once it can be read.
            Err(error @ EdgeError::HiddenNames(_)) => {
                log::warn!(target: "solstone::indexer", "{error}");
                continue;
            }
            digest => digest.map_err(edge_error)?,
        };
        if known.get(&marker) == Some(&digest) && known.get(&meta_marker) == Some(&meta_digest) {
            continue;
        }
        let asked = {
            let mut statement = conn.prepare(
                "SELECT DISTINCT confident, name, entity_id FROM edge_lookups WHERE facet = ?",
            )?;
            let rows = statement.query_map([&facet], |row| {
                Ok((
                    LookupMode::from_sql(row.get::<_, i64>(0)?),
                    row.get::<_, String>(1)?,
                    row.get::<_, Option<String>>(2)?,
                ))
            })?;
            rows.collect::<Result<Vec<_>, _>>()?
        };
        let mut changed = Vec::new();
        for (mode, name, answered) in asked {
            let answer = resolver.answer(&facet, mode, &name).map_err(edge_error)?;
            if answer != answered {
                changed.push((mode.to_sql(), name, answered));
            }
        }
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        for (mode, name, answered) in &changed {
            report.marked += mark_where(
                &tx,
                "path IN (SELECT path FROM edge_lookups \
                 WHERE facet = ? AND confident = ? AND name = ? AND entity_id IS ?)",
                &[&facet, mode, name, answered],
            )?;
        }
        set_marker(&tx, &marker, digest)?;
        set_marker(&tx, &meta_marker, meta_digest)?;
        crate::db::admit_scan_journal(checkpoint)?;
        tx.commit()?;
        if facet.is_empty() {
            report.people_changed = true;
        }
    }

    if report.people_changed {
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        crate::calendar_schedule::relink_all_people(&tx, journal)?;
        set_marker(&tx, CALENDAR_PEOPLE_EDGES_PATH, 1)?;
        crate::db::admit_scan_journal(checkpoint)?;
        tx.commit()?;
    }
    Ok(report)
}

/// Whether an existing writable index predates speaker-mention retirement or
/// principal tracking and can safely run `invalidate_edges` on startup.
///
/// Steady-state healthy indexes return `false` from read-only SQLite lookups
/// without touching the filesystem.
pub(crate) fn needs_edge_upgrade(conn: &Connection, journal: &Path) -> bool {
    let has_edges_state = conn
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM edge_files WHERE path = ?1) \
             OR EXISTS(SELECT 1 FROM edges WHERE kind = 'mentioned' AND source = 'mention')",
            [EXTRACTOR_PATH],
            |row| row.get::<_, bool>(0),
        )
        .unwrap_or(false);
    if !has_edges_state {
        return false;
    }
    let missing_marker = conn
        .query_row(
            "SELECT (SELECT count(*) FROM edge_files WHERE path IN (?1, ?2)) < 2",
            [RETIRE_SPEAKER_MENTIONS_PATH, PRINCIPAL_PATH],
            |row| row.get::<_, bool>(0),
        )
        .unwrap_or(false);
    if !missing_marker {
        return false;
    }
    // Guard against re-enqueue loops when journal config or entities are unreadable.
    let mut resolver = EdgeResolver::new(journal);
    resolver.preflight_owner_timezone().is_ok() && resolver.principal_digest().is_ok()
}

fn edge_error(error: EdgeError) -> StoreError {
    StoreError::Io(std::io::Error::other(crate::cli_detail::edge_message(
        &error,
    )))
}

/// The stale edge files, newest day first; files without a day come last.
fn stale_paths(conn: &Connection) -> Result<Vec<String>, StoreError> {
    let mut statement = conn.prepare(&format!(
        "SELECT path FROM edge_files WHERE mtime = {STALE_EDGE_MTIME} AND path NOT LIKE 'edges:%'"
    ))?;
    let rows = statement.query_map([], |row| row.get::<_, String>(0))?;
    let mut paths = rows.collect::<Result<Vec<_>, _>>()?;
    paths.sort_by(|a, b| {
        (Reverse(day_of(a).map(str::to_owned)), a).cmp(&(Reverse(day_of(b).map(str::to_owned)), b))
    });
    Ok(paths)
}

/// Where an edge file key lives: structural sources under the journal,
/// day-rooted ones under the chronicle when the journal has one.
fn edge_source_path(journal: &Path, rel: &str) -> PathBuf {
    if rel.starts_with("facets/") {
        return journal.join(rel);
    }
    let chronicle = journal.join(CHRONICLE_DIR);
    if chronicle.is_dir() {
        chronicle.join(rel)
    } else {
        journal.join(rel)
    }
}

/// Bring stale edge files current, one file per transaction, newest day
/// first, until none are left or `budget` is spent. A file of a deleted
/// segment loses its rows. One that fails or is missing keeps them and goes
/// back to the scan, which retries a failed file every pass and removes a
/// missing one under its own rules; so one bad file never holds up the files
/// behind it.
pub(crate) fn refresh_stale_edges(
    conn: &mut Connection,
    journal: &Path,
    resolver: &mut EdgeResolver,
    checkpoint: &dyn Fn() -> Result<(), String>,
    budget: Option<Duration>,
) -> Result<EdgeRefresh, StoreError> {
    let mut report = EdgeRefresh::default();
    let paths = stale_paths(conn)?;
    // After the listing, so a long list can't use up the slice unworked.
    let started = Instant::now();
    let mut handled = 0;
    for rel in &paths {
        if budget.is_some_and(|budget| started.elapsed() >= budget) {
            break;
        }
        crate::db::admit_scan_journal(checkpoint)?;
        handled += 1;
        if in_deleted_segment(journal, rel) {
            let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
            crate::scan::delete_edges_for_path(&tx, rel)?;
            tx.commit()?;
            report.refreshed += 1;
            continue;
        }
        let path = edge_source_path(journal, rel);
        let mtime = match crate::scan::file_mtime_secs(&path) {
            Ok(mtime) => mtime,
            // A missing file is the scan's to remove, under its rules for
            // days whose files are all missing; its rows stay until then.
            Err(StoreError::Io(error)) if error.kind() == std::io::ErrorKind::NotFound => {
                hand_to_scan(conn, rel)?;
                report.missing += 1;
                continue;
            }
            Err(error) => {
                hand_to_scan(conn, rel)?;
                report.failed.push(rel.clone());
                report.warnings.push(error.diagnostic().context_slot(
                    "journal.cli.journal.indexer.edge.refresh",
                    "error",
                    [("rel", &rel)],
                ));
                continue;
            }
        };
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let result =
            crate::scan::replace_edge_file_edges(&tx, journal, rel, &path, mtime, resolver)?;
        if result.failed {
            tx.rollback()?;
            hand_to_scan(conn, rel)?;
            report.failed.push(rel.clone());
            report.warnings.extend(result.warnings);
            continue;
        }
        tx.commit()?;
        report.refreshed += 1;
        report.rows_inserted += result.rows_inserted;
        report.drops += result.drops;
        report.skipped += usize::from(result.invalid_segment);
        report.warnings.extend(result.warnings);
    }
    report.remaining = paths.len() - handled;
    Ok(report)
}

/// How many edge files wait to be refreshed.
pub(crate) fn stale_edge_count(conn: &Connection) -> Result<usize, StoreError> {
    let count: Option<i64> = conn
        .query_row(
            &format!(
                "SELECT count(*) FROM edge_files WHERE mtime = {STALE_EDGE_MTIME} AND path NOT LIKE 'edges:%'"
            ),
            [],
            |row| row.get(0),
        )
        .optional()?;
    Ok(count.unwrap_or(0) as usize)
}

/// Leave a file to the scan's changed-file pass: an mtime no file has that
/// is not the stale mark, so the scan retries it and nothing here does.
fn hand_to_scan(conn: &Connection, rel: &str) -> Result<(), StoreError> {
    conn.execute("UPDATE edge_files SET mtime = 0 WHERE path = ?", [rel])?;
    Ok(())
}

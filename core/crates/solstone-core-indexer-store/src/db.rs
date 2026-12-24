// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use rusqlite::config::DbConfig;
use rusqlite::{
    Connection, OpenFlags, OptionalExtension, Transaction, TransactionBehavior, params,
};

use crate::StoreError;
use crate::activity_provenance::{
    CREATE_ACTIVITY_MEMBERSHIP, CREATE_ACTIVITY_PROVENANCE, delete_activity_provenance,
};
use crate::calendar::{
    CREATE_CALENDAR_HITS, CREATE_CALENDAR_HITS_IDENTITY, CREATE_CALENDAR_HITS_PATH,
    CREATE_CALENDAR_NOTES, CREATE_CALENDAR_NOTES_IDENTITY, CREATE_CALENDAR_NOTES_STREAM,
    calendar_paths_in_stream, ensure_calendar_note_columns, forget_calendar_path, relist,
};
use crate::chunk_sources::{
    CHUNK_SOURCES_LOOKUP_PATHS, CREATE_CHUNK_SOURCE_READINESS, CREATE_CHUNK_SOURCES,
    CREATE_CHUNK_SOURCES_PATH_INDEX, advance_chunk_source_keys, chunk_path_lookup_ready,
    delete_chunk_source_rowids, ensure_chunk_source_keys, require_chunk_path_lookup,
    seed_path_lookup,
};
use crate::generation::stamp_if_needed;
use crate::writer_admission::IndexAdmission;

pub const INDEX_DIR: &str = "indexer";
pub const DB_NAME: &str = "journal.sqlite";

/// Counts removed by an index cleanup.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct StreamPruneCounts {
    pub chunks: u64,
    pub files: u64,
}

const CREATE_FILES: &str = "CREATE TABLE IF NOT EXISTS files(path TEXT PRIMARY KEY, mtime INTEGER, display_stamp TEXT, size INTEGER)";
const CREATE_MEMORY_ORIGINALS: &str = "CREATE TABLE IF NOT EXISTS memory_originals(\
path TEXT PRIMARY KEY, day TEXT NOT NULL, stream TEXT NOT NULL, segment TEXT NOT NULL, \
source_key TEXT NOT NULL, bytes BLOB NOT NULL, origin_json TEXT NOT NULL, digest TEXT NOT NULL, \
byte_count INTEGER NOT NULL, created_at TEXT NOT NULL, creation_label TEXT NOT NULL, chain_json TEXT NOT NULL)";
const CREATE_MEMORY_ORIGINALS_SOURCE_DAY_PATH: &str = "CREATE INDEX IF NOT EXISTS memory_originals_source_day_path ON memory_originals(source_key, day DESC, path DESC)";
const CREATE_CHUNKS: &str = "\
CREATE VIRTUAL TABLE IF NOT EXISTS chunks USING fts5(
content,
path UNINDEXED,
day UNINDEXED,
facet UNINDEXED,
agent UNINDEXED,
stream UNINDEXED,
idx UNINDEXED,
time_bucket UNINDEXED
)";
pub(crate) const EDGES_SCHEMA_PATH: &str = "edges:__schema__";
pub(crate) const EDGES_SCHEMA_VERSION: i64 = 1;
pub(crate) const INDEX_BUILD_STATE_SCHEMA_VERSION: i64 = 1;
const CREATE_EDGE_FILES: &str =
    "CREATE TABLE IF NOT EXISTS edge_files(path TEXT PRIMARY KEY, mtime INTEGER)";
const CREATE_EDGES: &str = "\
CREATE TABLE IF NOT EXISTS edges(
src TEXT NOT NULL,
dst TEXT NOT NULL,
kind TEXT NOT NULL,
directed INTEGER NOT NULL,
src_name TEXT,
dst_name TEXT,
day TEXT,
facet TEXT,
source TEXT NOT NULL,
path TEXT NOT NULL,
anchor TEXT,
label TEXT,
ts INTEGER,
weight INTEGER NOT NULL
)";
const CREATE_EDGES_PATH_INDEX: &str = "CREATE INDEX IF NOT EXISTS edges_path ON edges(path)";
/// The names each edge file resolved and who they resolved to, so an entity
/// change re-reads only the files whose answers it changes.
const CREATE_EDGE_LOOKUPS: &str = "\
CREATE TABLE IF NOT EXISTS edge_lookups(
path TEXT NOT NULL,
facet TEXT NOT NULL,
confident INTEGER NOT NULL,
name TEXT NOT NULL,
entity_id TEXT
)";
const CREATE_EDGE_LOOKUPS_PATH_INDEX: &str =
    "CREATE INDEX IF NOT EXISTS edge_lookups_path ON edge_lookups(path)";
const CREATE_EDGE_LOOKUPS_NAME_INDEX: &str =
    "CREATE INDEX IF NOT EXISTS edge_lookups_name ON edge_lookups(facet, confident, name)";
const CREATE_EDGES_SOURCE_ANCHOR_INDEX: &str =
    "CREATE INDEX IF NOT EXISTS edges_source_anchor ON edges(source, anchor)";
const CREATE_EDGES_SRC_INDEX: &str =
    "CREATE INDEX IF NOT EXISTS idx_edges_src ON edges(src, kind, day)";
const CREATE_EDGES_DST_INDEX: &str =
    "CREATE INDEX IF NOT EXISTS idx_edges_dst ON edges(dst, kind, day)";
const CREATE_INDEX_BUILD_STATE: &str = "\
CREATE TABLE IF NOT EXISTS index_build_state(
id INTEGER PRIMARY KEY CHECK (id = 1),
schema_version INTEGER NOT NULL,
state TEXT NOT NULL CHECK (state IN ('building', 'complete')),
files_count INTEGER NOT NULL CHECK (files_count >= 0),
chunks_count INTEGER NOT NULL CHECK (chunks_count >= 0)
)";
const CREATE_ENTITY_SEARCH_WATERMARK: &str = "\
CREATE TABLE IF NOT EXISTS entity_search_watermark(
id INTEGER PRIMARY KEY CHECK (id = 1),
mtime INTEGER NOT NULL,
count INTEGER NOT NULL
)";
const CREATE_SEGMENT_AGGREGATE_MIGRATION: &str = "\
CREATE TABLE IF NOT EXISTS segment_aggregate_migration(
id INTEGER PRIMARY KEY CHECK (id = 1),
cursor TEXT NOT NULL,
completed INTEGER NOT NULL CHECK (completed IN (0, 1))
)";
pub(crate) const CREATE_CHUNK_CLASSIFICATION: &str = "\
CREATE TABLE IF NOT EXISTS chunk_classification(
path TEXT PRIMARY KEY,
category TEXT,
basis TEXT,
eligible INTEGER NOT NULL CHECK (eligible IN (0, 1)),
unclassified INTEGER NOT NULL CHECK (unclassified IN (0, 1)),
CHECK (
    (eligible = 1 AND unclassified = 0
     AND category IN ('transcripts', 'entities', 'facets', 'screen_text','glows')
     AND basis IN ('facet_owned', 'segment_assigned', 'journal_wide'))
    OR (eligible = 0 AND unclassified = 0 AND category IS NULL AND basis IS NULL)
    OR (eligible = 0 AND unclassified = 1 AND category IS NULL AND basis IS NULL)
)
)";
pub(crate) const CREATE_CHUNK_GROUP_OFFSET: &str = "\
CREATE TABLE IF NOT EXISTS chunk_group_offset(
path TEXT NOT NULL,
idx INTEGER NOT NULL,
offset_ms INTEGER NOT NULL,
PRIMARY KEY(path, idx)
)";
pub(crate) const CREATE_SCREEN_TEXT_SOURCE: &str = "\
CREATE TABLE IF NOT EXISTS screen_text_source(
path TEXT PRIMARY KEY,
sha256 TEXT NOT NULL,
bytes INTEGER NOT NULL,
indexed_ms INTEGER NOT NULL
)";
pub(crate) const CREATE_CHUNK_CLASSIFICATION_FACETS: &str = "\
CREATE TABLE IF NOT EXISTS chunk_classification_facets(
path TEXT NOT NULL,
facet_id TEXT NOT NULL,
PRIMARY KEY(path, facet_id),
FOREIGN KEY(path) REFERENCES chunk_classification(path) ON DELETE CASCADE
)";
pub(crate) const CREATE_CHUNK_CLASSIFICATION_FACETS_INDEX: &str = "CREATE INDEX IF NOT EXISTS chunk_classification_facets_by_facet_path ON chunk_classification_facets(facet_id, path)";
pub(crate) const CREATE_CHUNK_CLASSIFICATION_BACKFILL: &str = "\
CREATE TABLE IF NOT EXISTS chunk_classification_backfill(
id INTEGER PRIMARY KEY CHECK (id = 1),
cursor TEXT NOT NULL,
completed INTEGER NOT NULL CHECK (completed IN (0, 1)),
stalled INTEGER NOT NULL CHECK (stalled IN (0, 1)),
stalled_path TEXT,
resume_count INTEGER NOT NULL CHECK (resume_count >= 0),
CHECK (
    (completed = 1 AND stalled = 0 AND stalled_path IS NULL)
    OR (completed = 0 AND stalled = 0 AND stalled_path IS NULL)
    OR (completed = 0 AND stalled = 1 AND stalled_path IS NOT NULL)
)
)";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IndexBuildLifecycle {
    Building,
    Complete,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct IndexBuildState {
    pub schema_version: i64,
    pub state: IndexBuildLifecycle,
    pub files_count: i64,
    pub chunks_count: i64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EntitySearchWatermark {
    pub mtime: i64,
    pub count: i64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SegmentAggregateMigration {
    pub cursor: String,
    pub completed: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ChunkClassification {
    pub path: String,
    pub category: Option<&'static str>,
    pub basis: Option<&'static str>,
    pub eligible: bool,
    pub unclassified: bool,
    pub facet_ids: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ChunkClassificationBackfill {
    pub cursor: String,
    pub completed: bool,
    pub stalled: bool,
    pub stalled_path: Option<String>,
    pub resume_count: i64,
}

pub fn db_path(journal: &Path) -> PathBuf {
    journal.join(INDEX_DIR).join(DB_NAME)
}

/// Whether an existing journal index can be opened without mutating it.
pub fn is_index_readable(journal: &Path) -> bool {
    let path = db_path(journal);
    path.is_file() && Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY).is_ok()
}

pub fn open_index_reader(journal: &Path) -> Result<Connection, StoreError> {
    let path = db_path(journal);
    if !path.is_file() {
        return Err(StoreError::MissingFile(path));
    }
    let conn = Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    conn.execute_batch("PRAGMA query_only=ON; PRAGMA busy_timeout=5000;")?;
    Ok(conn)
}

fn open_index_connection(
    journal: &Path,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<Connection, StoreError> {
    admit_scan_journal(checkpoint)?;
    let index_dir = journal.join(INDEX_DIR);
    fs::create_dir_all(&index_dir)?;
    admit_scan_journal(checkpoint)?;
    let mut conn = Connection::open(db_path(journal))?;
    #[cfg(test)]
    statement_log::attach(&mut conn);
    admit_scan_journal(checkpoint)?;
    conn.execute_batch(
        "PRAGMA busy_timeout=5000; PRAGMA journal_mode=WAL; PRAGMA synchronous=NORMAL;",
    )?;
    admit_scan_journal(checkpoint)?;
    ensure_schema(&mut conn, checkpoint)?;
    Ok(conn)
}

/// Every statement the index connections on this thread run, so a test can read
/// their query plans.
#[cfg(test)]
pub(crate) mod statement_log {
    use std::cell::RefCell;

    thread_local! {
        static LOG: RefCell<Option<Vec<String>>> = const { RefCell::new(None) };
    }

    pub(super) fn attach(conn: &mut rusqlite::Connection) {
        conn.trace_v2(
            rusqlite::trace::TraceEventCodes::SQLITE_TRACE_STMT,
            Some(record),
        )
        .expect("install the statement trace");
    }

    fn record(event: rusqlite::trace::TraceEvent<'_>) {
        if let rusqlite::trace::TraceEvent::Stmt(statement, _) = event {
            LOG.with_borrow_mut(|log| {
                if let Some(log) = log {
                    log.extend(statement.expanded_sql());
                }
            });
        }
    }

    pub(crate) fn capture<T>(run: impl FnOnce() -> T) -> (T, Vec<String>) {
        LOG.set(Some(Vec::new()));
        let result = run();
        (
            result,
            LOG.take().expect("the log stays open during capture"),
        )
    }

    /// The statements among `log` whose query plan reads all of an FTS table,
    /// or all of a table named in `tables`. SQLite prints a table's alias, so
    /// this reads the shape of the step, not the name in it: a whole FTS read
    /// has nothing after its index number, where a row id probe is `0:=`.
    pub(crate) fn whole_reads(
        conn: &rusqlite::Connection,
        log: &[String],
        tables: &[&str],
    ) -> Vec<String> {
        log.iter()
            .filter(|sql| {
                let verb = sql.split_whitespace().next().unwrap_or_default();
                ["SELECT", "INSERT", "UPDATE", "DELETE", "REPLACE"]
                    .iter()
                    .any(|planned| verb.eq_ignore_ascii_case(planned))
            })
            .filter(|sql| {
                let named = sql
                    .split(|c: char| !c.is_alphanumeric() && c != '_')
                    .any(|word| tables.contains(&word));
                let mut plan = conn
                    .prepare(&format!("EXPLAIN QUERY PLAN {sql}"))
                    .expect("explain traced statement");
                plan.query_map([], |row| row.get::<_, String>(3))
                    .expect("query plan")
                    .map(|step| step.expect("plan step"))
                    // SQLite's own catalog doesn't grow with the index.
                    .filter(|step| {
                        !step.starts_with("SCAN sqlite_") && !step.starts_with("SCAN pragma_")
                    })
                    .any(|step| {
                        if step.contains(" VIRTUAL TABLE ") {
                            step.ends_with(':')
                        } else {
                            named && step.starts_with("SCAN ") && step != "SCAN CONSTANT ROW"
                        }
                    })
            })
            .cloned()
            .collect()
    }
}

/// Fixture seeding only; not a production mutation entry point.
#[cfg(any(test, feature = "test-fixtures"))]
pub fn open_index(journal: &Path) -> Result<Connection, StoreError> {
    open_index_connection(journal, &|| Ok(()))
}

pub(crate) fn admit_scan_journal(
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<(), StoreError> {
    checkpoint().map_err(|cause| StoreError::WriterAdmission {
        operation: "scan-journal",
        cause,
    })
}

pub(crate) fn open_index_admitted(
    journal: &Path,
    _admission: &IndexAdmission,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<Connection, StoreError> {
    let mut conn = open_index_connection(journal, checkpoint)?;
    // An index built before the path lookup existed seeds it on the first
    // admitted write, so an upgraded journal keeps indexing on its own.
    if !chunk_path_lookup_ready(&conn)? {
        seed_path_lookup(&mut conn, checkpoint)?;
    }
    // Its rows' keys are filled in a batch at a time, over the next writes.
    advance_chunk_source_keys(&mut conn, checkpoint)?;
    crate::word_search::advance(&mut conn, checkpoint, false);
    Ok(conn)
}

pub fn reset_index(journal: &Path) -> Result<(), StoreError> {
    let admission = IndexAdmission::acquire(journal, "reset")?;
    reset_index_admitted(journal, &admission)
}

pub(crate) fn reset_index_admitted(
    journal: &Path,
    _admission: &IndexAdmission,
) -> Result<(), StoreError> {
    let damage = match rebuild_empty_index(journal) {
        Err(error) if error.is_corruption() => error.to_string(),
        Err(error) => return Err(error),
        // Dropping every table can succeed on a file with damage only in its
        // free pages, and the writes that refill it would then fail. A reset
        // leaves a sound file or says it couldn't.
        Ok(()) => match file_damage(&db_path(journal))? {
            Some(damage) => damage,
            None => return Ok(()),
        },
    };
    log::warn!(
        target: "solstone::indexer",
        "index file is damaged, emptying it in place before the reset: {damage}"
    );
    empty_damaged_index(&db_path(journal))?;
    rebuild_empty_index(journal)
}

/// What SQLite's own check says is wrong with the file, if anything. For an
/// owner's explicit reset, so any row at all counts: it's how they clear a file
/// the automatic path won't touch, such as one with a bad sector.
fn file_damage(path: &Path) -> Result<Option<String>, StoreError> {
    let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    conn.execute_batch("PRAGMA busy_timeout=5000;")?;
    let verdict = conn.query_row("PRAGMA integrity_check(1)", [], |row| {
        row.get::<_, String>(0)
    });
    match verdict.map_err(StoreError::from) {
        Ok(verdict) if verdict == "ok" => Ok(None),
        Ok(verdict) => Ok(Some(verdict)),
        Err(error) if error.is_corruption() => Ok(Some(error.to_string())),
        Err(error) => Err(error),
    }
}

/// Empty a damaged index file through SQLite's own reset, the documented way to
/// do this for a badly corrupted database. Deleting the file instead would pair
/// a new database with any reader still holding the old one, and an open handle
/// blocks deletion on Windows. The index is derived, so nothing is lost; the
/// caller holds the writer lease.
pub(crate) fn empty_damaged_index(path: &Path) -> Result<(), StoreError> {
    let conn = Connection::open(path)?;
    conn.execute_batch("PRAGMA busy_timeout=5000;")?;
    // Read the schema first, ignoring errors, so a file in WAL mode stays in it.
    let _ = conn.prepare("SELECT 1 FROM sqlite_master LIMIT 1");
    conn.set_db_config(DbConfig::SQLITE_DBCONFIG_RESET_DATABASE, true)?;
    let emptied = conn.execute_batch("VACUUM");
    conn.set_db_config(DbConfig::SQLITE_DBCONFIG_RESET_DATABASE, false)?;
    emptied?;
    Ok(())
}

pub(crate) fn rebuild_empty_index(journal: &Path) -> Result<(), StoreError> {
    let index_dir = journal.join(INDEX_DIR);
    fs::create_dir_all(&index_dir)?;
    let mut conn = Connection::open(db_path(journal))?;
    conn.execute_batch(
        "PRAGMA busy_timeout=5000; PRAGMA journal_mode=WAL; PRAGMA synchronous=NORMAL;",
    )?;
    let tx = conn.transaction()?;

    drop_views(&tx)?;
    tx.execute("DROP TABLE IF EXISTS speaker_edge_inputs", [])?;
    tx.execute("DROP TRIGGER IF EXISTS chunk_sources_keys", [])?;
    crate::word_search::clear_schema(&tx)?;
    if sqlite_table_exists(&tx, "chunks")? {
        tx.execute("DROP TABLE chunks", [])?;
    } else {
        for table in [
            "chunks_config",
            "chunks_docsize",
            "chunks_content",
            "chunks_idx",
            "chunks_data",
        ] {
            tx.execute(&format!("DROP TABLE IF EXISTS {table}"), [])?;
        }
    }
    tx.execute("DROP TABLE IF EXISTS chunk_sources", [])?;
    tx.execute("DROP TABLE IF EXISTS activity_provenance", [])?;
    tx.execute("DROP TABLE IF EXISTS activity_membership", [])?;
    tx.execute("DROP TABLE IF EXISTS chunk_source_readiness", [])?;
    tx.execute("DROP TABLE IF EXISTS chunk_source_keys", [])?;
    tx.execute("DROP INDEX IF EXISTS edges_path", [])?;
    tx.execute("DROP INDEX IF EXISTS edges_source_anchor", [])?;
    tx.execute("DROP INDEX IF EXISTS idx_edges_src", [])?;
    tx.execute("DROP INDEX IF EXISTS idx_edges_dst", [])?;
    tx.execute("DROP TABLE IF EXISTS edges", [])?;
    tx.execute("DROP TABLE IF EXISTS edge_lookups", [])?;
    tx.execute("DROP TABLE IF EXISTS edge_files", [])?;
    tx.execute("DROP TABLE IF EXISTS files", [])?;
    tx.execute("DROP TABLE IF EXISTS memory_originals", [])?;
    tx.execute("DROP TABLE IF EXISTS chunk_classification_facets", [])?;
    tx.execute("DROP TABLE IF EXISTS chunk_classification", [])?;
    tx.execute("DROP TABLE IF EXISTS chunk_classification_backfill", [])?;
    tx.execute("DROP TABLE IF EXISTS chunk_group_offset", [])?;
    tx.execute("DROP TABLE IF EXISTS screen_text_source", [])?;
    tx.execute("DROP TABLE IF EXISTS calendar_notes", [])?;
    tx.execute("DROP TABLE IF EXISTS calendar_hits", [])?;
    tx.execute("DROP TABLE IF EXISTS calendar_people", [])?;
    // A reset builds a new index: it carries this writer's stamp, not one the
    // gate let through because it could not be read.
    tx.execute("DROP TABLE IF EXISTS index_meta", [])?;
    create_schema(&tx)?;
    crate::word_search::ensure_schema(&tx, true)?;
    stamp_if_needed(&tx)?;
    tx.execute("DELETE FROM entity_search_watermark", [])?;
    tx.execute("DELETE FROM segment_aggregate_migration", [])?;
    tx.execute(
        "REPLACE INTO index_build_state(id, schema_version, state, files_count, chunks_count) VALUES (1, ?, 'building', 0, 0)",
        [INDEX_BUILD_STATE_SCHEMA_VERSION],
    )?;
    tx.execute(
        "REPLACE INTO chunk_source_readiness(id, ready) VALUES (1, 1)",
        [],
    )?;
    tx.commit()?;
    Ok(())
}

/// Remove indexed chunks for one stream and their corresponding file rows.
pub fn prune_chunks_by_stream(
    journal: &Path,
    stream: &str,
) -> Result<StreamPruneCounts, StoreError> {
    let admission = IndexAdmission::acquire(journal, "prune-stream")?;
    if !db_path(journal).is_file() {
        return Ok(StreamPruneCounts::default());
    }
    let mut conn = open_index_admitted(journal, &admission, &|| Ok(()))?;
    let tx = conn.transaction()?;
    let mut calendar_identities = BTreeSet::new();
    for path in calendar_paths_in_stream(&tx, stream)? {
        calendar_identities.extend(forget_calendar_path(&tx, &path)?);
    }
    let mut paths = {
        let mut statement = tx.prepare("SELECT path FROM memory_originals WHERE stream=?")?;
        statement
            .query_map([stream], |row| row.get::<_, String>(0))?
            .collect::<Result<BTreeSet<_>, _>>()?
    };
    let mut chunk_rowids = Vec::new();
    {
        let mut statement = tx.prepare("SELECT rowid, path FROM chunks WHERE stream=?")?;
        let mut rows = statement.query([stream])?;
        while let Some(row) = rows.next()? {
            chunk_rowids.push(row.get::<_, i64>(0)?);
            paths.insert(row.get::<_, String>(1)?);
        }
    }
    let chunks = if chunk_rowids.is_empty() {
        0
    } else {
        delete_activity_provenance(&tx, &chunk_rowids)?;
        delete_chunk_source_rowids(&tx, &chunk_rowids)?;
        tx.execute("DELETE FROM chunks WHERE stream=?", [stream])? as u64
    };
    tx.execute("DELETE FROM memory_originals WHERE stream=?", [stream])?;
    let mut files = 0;
    for path in paths {
        delete_chunk_classification(&tx, &path)?;
        tx.execute("DELETE FROM chunk_group_offset WHERE path=?", [&path])?;
        tx.execute("DELETE FROM screen_text_source WHERE path=?", [&path])?;
        files += tx.execute("DELETE FROM files WHERE path=?", [path])? as u64;
    }
    let relisted = relist(&tx, journal, &calendar_identities)?;
    relisted.mark_for_reindex(&tx)?;
    for warning in relisted.warnings {
        log::warn!(target: "solstone::indexer", "{warning}");
    }
    tx.commit()?;
    Ok(StreamPruneCounts { chunks, files })
}

/// Drop index rows for paths that have already been removed from the chronicle.
///
/// Each `rel` is matched in two shapes: as given, and paired with or without the
/// leading `chronicle/` component so caller-provided chronicle paths match
/// chronicle-free stored rows and vice versa. Each shape is matched exactly
/// **and** as a directory prefix with LIKE wildcards escaped, so passing a
/// segment's path clears the segment and everything that was inside it. Missing
/// rows are not an error: the caller's authority is the filesystem, and being
/// told about a path this index never held is ordinary.
///
/// ⛔ **Never call this before the paths are actually gone.** The chronicle is
/// authoritative and the two orderings fail differently: remove-then-tell leaves
/// rows whose text search returns without opening the file, and a day discovery
/// found nothing in keeps those rows until a full rescan. Telling the index first
/// would hide content that is still on disk, which is silently invisible owner
/// data surviving until someone runs a full rebuild.
///
/// ⚠ This is the inverse of the ordering a content-addressed store uses, and the
/// difference is which side is authoritative: there the index is, and the blobs are
/// derived. Here the chronicle is authoritative and the index is the cache.
///
/// Uses an `Immediate` transaction to prevent lock upgrades. Stored rows are not
/// rewritten. Returns `None` when the journal has no index without creating one:
/// a prune must never be the thing that brings an index into existence.
pub fn prune_by_paths(
    journal: &Path,
    rels: &[&str],
) -> Result<Option<StreamPruneCounts>, StoreError> {
    let admission = IndexAdmission::acquire(journal, "prune-paths")?;
    prune_by_paths_admitted(journal, rels, &admission, PruneOrigin::Explicit)
}

pub(crate) fn prune_by_paths_admitted(
    journal: &Path,
    rels: &[&str],
    admission: &IndexAdmission,
    origin: PruneOrigin,
) -> Result<Option<StreamPruneCounts>, StoreError> {
    if !db_path(journal).exists() {
        return Ok(None);
    }
    let mut conn = open_index_admitted(journal, admission, &|| Ok(()))?;
    let Some(filter) = PruneFilter::new(&conn, rels, origin)? else {
        return Ok(Some(StreamPruneCounts::default()));
    };
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let mut calendar_identities = BTreeSet::new();
    for path in filter.select::<String>(&tx, "SELECT DISTINCT path FROM calendar_notes WHERE")? {
        calendar_identities.extend(forget_calendar_path(&tx, &path)?);
    }
    let rowids = filter.select::<i64>(&tx, filter.chunk_rowids)?;
    delete_activity_provenance(&tx, &rowids)?;
    delete_chunk_source_rowids(&tx, &rowids)?;
    let mut counts = StreamPruneCounts::default();
    {
        let mut delete = tx.prepare("DELETE FROM chunks WHERE rowid=?")?;
        for id in rowids {
            counts.chunks += delete.execute([id])? as u64;
        }
    }
    for table in [
        "chunk_classification_facets",
        "chunk_classification",
        "memory_originals",
        "chunk_group_offset",
        "screen_text_source",
        "edges",
        "edge_lookups",
        "edge_files",
    ] {
        filter.delete(&tx, table)?;
    }
    counts.files = filter.delete(&tx, "files")?;
    let relisted = relist(&tx, journal, &calendar_identities)?;
    relisted.mark_for_reindex(&tx)?;
    for warning in relisted.warnings {
        log::warn!(target: "solstone::indexer", "{warning}");
    }
    tx.commit()?;
    Ok(Some(counts))
}

/// Keep cached content, but make a repeatedly failing hint visible to the next
/// scan even when its source rewrite shared the previously indexed second.
pub(crate) fn invalidate_paths_admitted(
    journal: &Path,
    rels: &[&str],
    admission: &IndexAdmission,
) -> Result<(), StoreError> {
    match std::fs::metadata(db_path(journal)) {
        Ok(_) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error.into()),
    }
    let mut conn = open_index_admitted(journal, admission, &|| Ok(()))?;
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    for rel in rels {
        if let Some(pred) = prune_path_predicate(rel) {
            for table in ["files", "edge_files"] {
                match &pred.shape2 {
                    Some((exact, prefix)) => {
                        tx.execute(
                            &format!("UPDATE {table} SET mtime=-1 WHERE path=?1 OR path LIKE ?2 ESCAPE ?5 OR path=?3 OR path LIKE ?4 ESCAPE ?5"),
                            params![&pred.shape1_exact, &pred.shape1_prefix, exact, prefix, "\\"],
                        )?;
                    }
                    None => {
                        tx.execute(
                            &format!("UPDATE {table} SET mtime=-1 WHERE path=?1 OR path LIKE ?2 ESCAPE ?3"),
                            params![&pred.shape1_exact, &pred.shape1_prefix, "\\"],
                        )?;
                    }
                }
            }
        }
    }
    tx.commit()?;
    Ok(())
}

/// SQL predicate for journal-authored chat rows, with either indexed path shape.
/// Readers exclude these rows; the index writer owns their removal.
pub const AUTHORED_CHAT_PATH_PREDICATE: &str =
    "path LIKE '________/chat/%/chat.jsonl' OR path LIKE 'chronicle/________/chat/%/chat.jsonl'";

/// Drop index rows for journal-authored `YYYYMMDD/chat/<segment>/chat.jsonl` paths.
///
/// Also matches the optional `chronicle/` prefix. Returns `None` when the journal
/// has no index and does not create one.
pub fn prune_authored_chat_paths(journal: &Path) -> Result<Option<StreamPruneCounts>, StoreError> {
    let admission = IndexAdmission::acquire(journal, "prune-authored-chat")?;
    prune_authored_chat_paths_admitted(journal, &admission, &|| Ok(()))
}

pub(crate) fn prune_authored_chat_paths_admitted(
    journal: &Path,
    _admission: &IndexAdmission,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<Option<StreamPruneCounts>, StoreError> {
    let path = db_path(journal);
    if !path.is_file() {
        return Ok(None);
    }
    let mut conn = Connection::open(&path)?;
    #[cfg(test)]
    statement_log::attach(&mut conn);
    conn.execute_batch("PRAGMA busy_timeout=5000;")?;
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let chunk_rowids = {
        let mut statement = tx.prepare(&format!(
            "SELECT rowid FROM chunks WHERE {AUTHORED_CHAT_PATH_PREDICATE}"
        ))?;
        statement
            .query_map([], |row| row.get::<_, i64>(0))?
            .collect::<Result<Vec<_>, _>>()?
    };
    let chunks = if chunk_rowids.is_empty() {
        0
    } else {
        delete_activity_provenance(&tx, &chunk_rowids)?;
        delete_chunk_source_rowids(&tx, &chunk_rowids)?;
        tx.execute(
            &format!("DELETE FROM chunks WHERE {AUTHORED_CHAT_PATH_PREDICATE}"),
            [],
        )? as u64
    };
    if chunk_classification_tables_exist(&tx)? {
        tx.execute(
            &format!(
                "DELETE FROM chunk_classification_facets WHERE path IN (SELECT path FROM chunk_classification WHERE {AUTHORED_CHAT_PATH_PREDICATE})"
            ),
            [],
        )?;
        tx.execute(
            &format!("DELETE FROM chunk_classification WHERE {AUTHORED_CHAT_PATH_PREDICATE}"),
            [],
        )?;
    }
    let files = if sqlite_table_exists(&tx, "files")? {
        tx.execute(
            &format!("DELETE FROM files WHERE {AUTHORED_CHAT_PATH_PREDICATE}"),
            [],
        )? as u64
    } else {
        0
    };
    if let Err(cause) = checkpoint() {
        drop(tx);
        return Err(StoreError::WriterAdmission {
            operation: "scan-journal",
            cause,
        });
    }
    tx.commit()?;
    Ok(Some(StreamPruneCounts { chunks, files }))
}

fn ensure_schema(
    conn: &mut Connection,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<(), StoreError> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    migrate_chunk_classification_screen_text(&tx)?;
    repair_missing_classification_facets(&tx)?;
    let chunks_existed = sqlite_table_exists(&tx, "chunks")?;
    let rebuilt = migrate_legacy_chunks(&tx)?;
    create_schema(&tx)?;
    stamp_if_needed(&tx)?;
    if rebuilt {
        tx.execute("DELETE FROM chunk_sources", [])?;
        tx.execute("DELETE FROM chunk_source_readiness", [])?;
    } else if !chunks_existed {
        tx.execute(
            "REPLACE INTO chunk_source_readiness(id, ready) VALUES (1, 1)",
            [],
        )?;
    }
    crate::word_search::ensure_schema(&tx, !chunks_existed)?;
    ensure_chunk_source_keys(&tx, !chunks_existed)?;
    admit_scan_journal(checkpoint)?;
    tx.commit()?;
    Ok(())
}

// Existing classifications cannot recover their lost memberships by creating
// an empty table. Rebuild the projection rather than trusting those classifications.
pub(crate) fn classification_facets_missing(conn: &Connection) -> Result<bool, StoreError> {
    if !sqlite_table_exists(conn, "chunk_classification")?
        || sqlite_table_exists(conn, "chunk_classification_facets")?
    {
        return Ok(false);
    }
    Ok(conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM chunk_classification)",
        [],
        |r| r.get(0),
    )?)
}

/// Discard only a broken derived classification projection. Call under the
/// caller's transaction, so readers see either the old state or an explicitly
/// incomplete projection that the ordinary bounded backfill can repopulate.
pub(crate) fn repair_missing_classification_facets(conn: &Connection) -> Result<(), StoreError> {
    if classification_facets_missing(conn)? {
        conn.execute("DELETE FROM chunk_classification", [])?;
        if sqlite_table_exists(conn, "chunk_classification_backfill")? {
            conn.execute("DELETE FROM chunk_classification_backfill", [])?;
        }
        log::warn!(target: "solstone::indexer", "rebuilding classification after missing facet memberships");
    }
    Ok(())
}

pub(crate) fn migrate_legacy_chunks(conn: &Connection) -> Result<bool, StoreError> {
    if !sqlite_table_exists(conn, "chunks")? {
        return Ok(false);
    }
    let columns = {
        let mut statement = conn.prepare("PRAGMA table_info(chunks)")?;
        statement
            .query_map([], |row| row.get::<_, String>(1))?
            .collect::<Result<Vec<_>, _>>()?
    };
    if columns.iter().any(|column| column == "time_bucket") {
        return Ok(false);
    }

    conn.execute("DROP TABLE IF EXISTS chunks_native_migration", [])?;
    conn.execute(
        "CREATE VIRTUAL TABLE chunks_native_migration USING fts5(
            content,
            path UNINDEXED,
            day UNINDEXED,
            facet UNINDEXED,
            agent UNINDEXED,
            stream UNINDEXED,
            idx UNINDEXED,
            time_bucket UNINDEXED
        )",
        [],
    )?;
    let stream = if columns.iter().any(|column| column == "stream") {
        "stream"
    } else {
        "''"
    };
    conn.execute(
        &format!(
            "INSERT INTO chunks_native_migration(content,path,day,facet,agent,stream,idx,time_bucket) \
             SELECT content,path,day,facet,agent,{stream},idx,'' FROM chunks"
        ),
        [],
    )?;
    // SQLite validates trigger bodies during rename. Remove the triggers
    // and word postings tied to the old table before replacing it.
    conn.execute("DROP TRIGGER IF EXISTS chunk_sources_keys", [])?;
    crate::word_search::clear_schema(conn)?;
    conn.execute("DROP TABLE chunks", [])?;
    conn.execute("ALTER TABLE chunks_native_migration RENAME TO chunks", [])?;
    Ok(true)
}

pub(crate) fn migrate_chunk_classification_screen_text(
    conn: &Connection,
) -> Result<(), StoreError> {
    if !sqlite_table_exists(conn, "chunk_classification")? {
        return Ok(());
    }
    let sql: Option<String> = conn
        .query_row(
            "SELECT sql FROM sqlite_master WHERE type = 'table' AND name = 'chunk_classification'",
            [],
            |r| r.get(0),
        )
        .optional()?;
    let Some(sql) = sql else {
        return Ok(());
    };
    if sql.contains("'screen_text'")
        && (!solstone_core_format::GLOW_ENABLED || sql.contains("'glows'"))
    {
        return Ok(());
    }

    conn.execute(
        "CREATE TEMPORARY TABLE temp_cc AS SELECT * FROM chunk_classification",
        [],
    )?;
    let has_facets = sqlite_table_exists(conn, "chunk_classification_facets")?;
    if has_facets {
        conn.execute(
            "CREATE TEMPORARY TABLE temp_ccf AS SELECT * FROM chunk_classification_facets",
            [],
        )?;
        conn.execute("DROP TABLE chunk_classification_facets", [])?;
    }
    conn.execute("DROP TABLE chunk_classification", [])?;
    conn.execute(CREATE_CHUNK_CLASSIFICATION, [])?;
    conn.execute(
        "INSERT INTO chunk_classification(path, category, basis, eligible, unclassified) \
         SELECT path, category, basis, eligible, unclassified FROM temp_cc",
        [],
    )?;
    conn.execute("DROP TABLE temp_cc", [])?;
    if has_facets {
        conn.execute(CREATE_CHUNK_CLASSIFICATION_FACETS, [])?;
        conn.execute(CREATE_CHUNK_CLASSIFICATION_FACETS_INDEX, [])?;
        conn.execute(
            "INSERT INTO chunk_classification_facets(path, facet_id) \
             SELECT path, facet_id FROM temp_ccf",
            [],
        )?;
        conn.execute("DROP TABLE temp_ccf", [])?;
    }
    Ok(())
}

/// The index keeps no views of its own. One an earlier development build
/// left would only pin the tables it read, so it is dropped.
fn drop_views(conn: &Connection) -> Result<(), StoreError> {
    let views = conn
        .prepare("SELECT name FROM sqlite_schema WHERE type='view'")?
        .query_map([], |row| row.get::<_, String>(0))?
        .collect::<Result<Vec<_>, _>>()?;
    for view in views {
        conn.execute(
            &format!("DROP VIEW IF EXISTS \"{}\"", view.replace('"', "\"\"")),
            [],
        )?;
    }
    Ok(())
}

fn create_schema(conn: &Connection) -> Result<(), StoreError> {
    drop_views(conn)?;
    conn.execute(CREATE_FILES, [])?;
    if !conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM pragma_table_info('files') WHERE name='display_stamp')",
        [],
        |row| row.get::<_, bool>(0),
    )? {
        conn.execute("ALTER TABLE files ADD COLUMN display_stamp TEXT", [])?;
    }
    if !conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM pragma_table_info('files') WHERE name='size')",
        [],
        |row| row.get::<_, bool>(0),
    )? {
        conn.execute("ALTER TABLE files ADD COLUMN size INTEGER", [])?;
    }
    conn.execute(CREATE_CHUNKS, [])?;
    conn.execute(CREATE_CHUNK_SOURCES, [])?;
    conn.execute(CREATE_CHUNK_SOURCES_PATH_INDEX, [])?;
    conn.execute(CREATE_CHUNK_SOURCE_READINESS, [])?;
    conn.execute(CREATE_MEMORY_ORIGINALS, [])?;
    conn.execute(CREATE_MEMORY_ORIGINALS_SOURCE_DAY_PATH, [])?;
    conn.execute(CREATE_EDGE_FILES, [])?;
    conn.execute("CREATE TABLE IF NOT EXISTS speaker_edge_inputs(path TEXT PRIMARY KEY, version TEXT NOT NULL)", [])?;
    conn.execute(CREATE_EDGES, [])?;
    conn.execute(CREATE_EDGES_PATH_INDEX, [])?;
    conn.execute(CREATE_EDGES_SOURCE_ANCHOR_INDEX, [])?;
    conn.execute(CREATE_EDGES_SRC_INDEX, [])?;
    conn.execute(CREATE_EDGES_DST_INDEX, [])?;
    conn.execute(CREATE_EDGE_LOOKUPS, [])?;
    conn.execute(CREATE_EDGE_LOOKUPS_PATH_INDEX, [])?;
    conn.execute(CREATE_EDGE_LOOKUPS_NAME_INDEX, [])?;
    conn.execute(CREATE_INDEX_BUILD_STATE, [])?;
    conn.execute(CREATE_ENTITY_SEARCH_WATERMARK, [])?;
    conn.execute(CREATE_SEGMENT_AGGREGATE_MIGRATION, [])?;
    conn.execute(CREATE_CHUNK_CLASSIFICATION, [])?;
    conn.execute(CREATE_CHUNK_CLASSIFICATION_FACETS, [])?;
    conn.execute(CREATE_CHUNK_CLASSIFICATION_FACETS_INDEX, [])?;
    conn.execute(CREATE_CHUNK_CLASSIFICATION_BACKFILL, [])?;
    conn.execute(CREATE_CHUNK_GROUP_OFFSET, [])?;
    conn.execute(CREATE_SCREEN_TEXT_SOURCE, [])?;
    conn.execute(CREATE_CALENDAR_NOTES, [])?;
    ensure_calendar_note_columns(conn)?;
    conn.execute(CREATE_CALENDAR_NOTES_IDENTITY, [])?;
    conn.execute(CREATE_CALENDAR_NOTES_STREAM, [])?;
    conn.execute(CREATE_CALENDAR_HITS, [])?;
    conn.execute(CREATE_CALENDAR_HITS_PATH, [])?;
    conn.execute(CREATE_CALENDAR_HITS_IDENTITY, [])?;
    conn.execute(crate::calendar_schedule::CREATE_CALENDAR_PEOPLE, [])?;
    conn.execute(CREATE_ACTIVITY_PROVENANCE, [])?;
    conn.execute(CREATE_ACTIVITY_MEMBERSHIP, [])?;
    conn.execute(
        "REPLACE INTO edge_files(path, mtime) VALUES (?, ?)",
        params![EDGES_SCHEMA_PATH, EDGES_SCHEMA_VERSION],
    )?;
    Ok(())
}

/// Replace one source-path authorization record in the caller's chunk transaction.
pub fn replace_chunk_classification(
    conn: &Connection,
    classification: &ChunkClassification,
) -> Result<(), StoreError> {
    delete_chunk_classification(conn, &classification.path)?;
    conn.execute(
        "INSERT INTO chunk_classification(path, category, basis, eligible, unclassified) VALUES (?, ?, ?, ?, ?)",
        params![
            classification.path,
            classification.category,
            classification.basis,
            i64::from(classification.eligible),
            i64::from(classification.unclassified),
        ],
    )?;
    for facet_id in &classification.facet_ids {
        conn.execute(
            "INSERT INTO chunk_classification_facets(path, facet_id) VALUES (?, ?)",
            params![classification.path, facet_id],
        )?;
    }
    Ok(())
}

pub fn delete_chunk_classification(conn: &Connection, path: &str) -> Result<(), StoreError> {
    conn.execute(
        "DELETE FROM chunk_classification_facets WHERE path=?",
        [path],
    )?;
    conn.execute("DELETE FROM chunk_classification WHERE path=?", [path])?;
    Ok(())
}

fn escape_like(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        if matches!(c, '%' | '_' | '\\') {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct PrunePathPredicate {
    shape1_exact: String,
    shape1_prefix: String,
    shape2: Option<(String, String)>,
}

fn prune_path_predicate(rel: &str) -> Option<PrunePathPredicate> {
    if rel.is_empty() {
        return None;
    }
    let shape1_exact = rel.to_string();
    let shape1_prefix = format!("{}/%", escape_like(rel));

    let shape2 = if rel == "chronicle" {
        None
    } else if let Some(remainder) = rel.strip_prefix("chronicle/") {
        if remainder.is_empty() {
            None
        } else {
            Some((
                remainder.to_string(),
                format!("{}/%", escape_like(remainder)),
            ))
        }
    } else {
        let paired = format!("chronicle/{rel}");
        Some((paired.clone(), format!("{}/%", escape_like(&paired))))
    };

    Some(PrunePathPredicate {
        shape1_exact,
        shape1_prefix,
        shape2,
    })
}

#[derive(Clone, Copy)]
pub(crate) enum PruneOrigin {
    /// The explicit prune API historically uses SQLite LIKE for descendants.
    Explicit,
    /// A filesystem probe establishes absence for the observed spelling only.
    Reconciliation,
}

struct PruneFilter {
    predicate: &'static str,
    /// The predicate runs once with each of these.
    args: Vec<Vec<String>>,
    /// Selects the row ids of indexed text, up to where the predicate goes.
    chunk_rowids: &'static str,
}

/// `chunks` has no index on its path, so this reads every row's text.
const CHUNK_ROWIDS_BY_READING_CHUNKS: &str = "SELECT rowid FROM chunks WHERE";

/// The same rows through the path index. A row id an older writer reused for
/// another path is left alone, so that file keeps everything filed under it.
const CHUNK_ROWIDS_BY_PATH_LOOKUP: &str = "SELECT rowid FROM chunk_sources AS s WHERE \
     NOT EXISTS (SELECT 1 FROM chunks AS c WHERE c.rowid=s.rowid AND c.path IS NOT s.path) AND";

impl PruneFilter {
    fn new(
        conn: &Connection,
        rels: &[&str],
        origin: PruneOrigin,
    ) -> Result<Option<Self>, StoreError> {
        let mut shapes = rels.iter().filter_map(|rel| prune_path_predicate(rel));
        let Some(first) = shapes.next() else {
            return Ok(None);
        };
        if matches!(origin, PruneOrigin::Reconciliation) {
            // A binary range matches literal descendants: slash and '0' are
            // adjacent bytes. One path at a time, it can use the path indexes,
            // so the cost follows the paths being removed, not the index.
            return Ok(Some(Self {
                predicate: "path=?1 OR (path>=?1||'/' AND path<?1||'0')",
                args: std::iter::once(first)
                    .chain(shapes)
                    .flat_map(|p| {
                        std::iter::once(p.shape1_exact).chain(p.shape2.map(|(exact, _)| exact))
                    })
                    .map(|exact| vec![exact])
                    .collect(),
                chunk_rowids: CHUNK_ROWIDS_BY_PATH_LOOKUP,
            }));
        }
        let Some(second) = shapes.next() else {
            let mut args = vec![first.shape1_exact, first.shape1_prefix];
            let predicate = if let Some((exact, prefix)) = first.shape2 {
                args.extend([exact, prefix]);
                "path=?1 OR path LIKE ?2 ESCAPE '\\' OR path=?3 OR path LIKE ?4 ESCAPE '\\'"
            } else {
                "path=?1 OR path LIKE ?2 ESCAPE '\\'"
            };
            return Ok(Some(Self {
                predicate,
                args: vec![args],
                chunk_rowids: CHUNK_ROWIDS_BY_READING_CHUNKS,
            }));
        };
        // Test each stored path once, however many paths were given. '=' is
        // byte-exact; SQLite LIKE on the slash-delimited prefix folds ASCII
        // letters only.
        let exact: std::collections::HashSet<String> = [first, second]
            .into_iter()
            .chain(shapes)
            .flat_map(|p| std::iter::once(p.shape1_exact).chain(p.shape2.map(|(exact, _)| exact)))
            .collect();
        let folded_prefixes = exact
            .iter()
            .map(|key| key.to_ascii_lowercase())
            .collect::<std::collections::HashSet<_>>();
        conn.create_scalar_function(
            "pruned_path",
            1,
            rusqlite::functions::FunctionFlags::SQLITE_UTF8
                | rusqlite::functions::FunctionFlags::SQLITE_DETERMINISTIC,
            move |ctx| {
                let Some(path) = ctx.get::<Option<String>>(0)? else {
                    return Ok(false);
                };
                if exact.contains(&path) {
                    return Ok(true);
                }
                let path = path.to_ascii_lowercase();
                Ok(path
                    .match_indices('/')
                    .any(|(i, _)| folded_prefixes.contains(&path[..i])))
            },
        )?;
        Ok(Some(Self {
            predicate: "pruned_path(path)",
            args: vec![vec![]],
            chunk_rowids: CHUNK_ROWIDS_BY_READING_CHUNKS,
        }))
    }

    /// Run `select`, which ends where its predicate goes. A row under two of
    /// the paths being removed comes back once for each.
    fn select<T: rusqlite::types::FromSql>(
        &self,
        conn: &Connection,
        select: &str,
    ) -> Result<Vec<T>, StoreError> {
        let mut statement = conn.prepare(&format!("{select} ({})", self.predicate))?;
        let mut found = Vec::new();
        for args in &self.args {
            let rows = statement.query_map(rusqlite::params_from_iter(args), |row| row.get(0))?;
            for row in rows {
                found.push(row?);
            }
        }
        Ok(found)
    }

    fn delete(&self, conn: &Connection, table: &str) -> Result<u64, StoreError> {
        let mut statement =
            conn.prepare(&format!("DELETE FROM {table} WHERE {}", self.predicate))?;
        let mut deleted = 0;
        for args in &self.args {
            deleted += statement.execute(rusqlite::params_from_iter(args))? as u64;
        }
        Ok(deleted)
    }
}

pub fn chunk_classification_tables_exist(conn: &Connection) -> Result<bool, StoreError> {
    Ok(sqlite_table_exists(conn, "chunk_classification")?
        && sqlite_table_exists(conn, "chunk_classification_facets")?
        && sqlite_table_exists(conn, "chunk_classification_backfill")?)
}

pub fn read_chunk_classification_backfill(
    conn: &Connection,
) -> Result<Option<ChunkClassificationBackfill>, StoreError> {
    if !chunk_classification_tables_exist(conn)? {
        return Ok(None);
    }
    conn.query_row(
        "SELECT cursor, completed, stalled, stalled_path, resume_count FROM chunk_classification_backfill WHERE id=1",
        [],
        |row| {
            Ok(ChunkClassificationBackfill {
                cursor: row.get(0)?,
                completed: row.get::<_, i64>(1)? != 0,
                stalled: row.get::<_, i64>(2)? != 0,
                stalled_path: row.get(3)?,
                resume_count: row.get(4)?,
            })
        },
    )
    .optional()
    .map_err(StoreError::from)
}

pub fn write_chunk_classification_backfill(
    conn: &Connection,
    state: &ChunkClassificationBackfill,
) -> Result<(), StoreError> {
    conn.execute(
        "REPLACE INTO chunk_classification_backfill(id, cursor, completed, stalled, stalled_path, resume_count) VALUES (1, ?, ?, ?, ?, ?)",
        params![
            state.cursor,
            i64::from(state.completed),
            i64::from(state.stalled),
            state.stalled_path,
            state.resume_count,
        ],
    )?;
    Ok(())
}

pub fn next_unclassified_chunk_paths(
    conn: &Connection,
    cursor: &str,
    limit: i64,
) -> Result<Vec<String>, StoreError> {
    require_chunk_path_lookup(conn)?;
    let mut statement = conn.prepare(CHUNK_SOURCES_LOOKUP_PATHS)?;
    Ok(statement
        .query_map(params![cursor, limit], |row| row.get(0))?
        .collect::<Result<Vec<_>, _>>()?)
}

/// Read the cursor for the one-shot segment aggregate cleanup.
///
/// Absence is normal for a database that has not started the migration yet.
pub fn read_segment_aggregate_migration(
    conn: &Connection,
) -> Result<Option<SegmentAggregateMigration>, StoreError> {
    if !sqlite_table_exists(conn, "segment_aggregate_migration")? {
        return Ok(None);
    }
    conn.query_row(
        "SELECT CAST(cursor AS TEXT), CAST(completed AS INTEGER) FROM segment_aggregate_migration WHERE id=1",
        [],
        |row| {
            Ok(SegmentAggregateMigration {
                cursor: row.get(0)?,
                completed: row.get::<_, i64>(1)? != 0,
            })
        },
    )
    .optional()
    .map_err(StoreError::from)
}

pub fn write_segment_aggregate_migration(
    conn: &Connection,
    cursor: &str,
    completed: bool,
) -> Result<(), StoreError> {
    conn.execute(
        "REPLACE INTO segment_aggregate_migration(id, cursor, completed) VALUES (1, ?, ?)",
        params![cursor, i64::from(completed)],
    )?;
    Ok(())
}

/// Read the entity-search watermark when one has been written by the native indexer.
///
/// Absence is a normal migration/reset state and lets the scanner seed it from
/// a legacy writer once.
pub fn read_entity_search_watermark(
    conn: &Connection,
) -> Result<Option<EntitySearchWatermark>, StoreError> {
    if !sqlite_table_exists(conn, "entity_search_watermark")? {
        return Ok(None);
    }
    let row = conn
        .query_row(
            "SELECT CAST(mtime AS INTEGER), CAST(count AS INTEGER) FROM entity_search_watermark WHERE id=1",
            [],
            |row| Ok((row.get::<_, Option<i64>>(0)?, row.get::<_, Option<i64>>(1)?)),
        )
        .optional()?;
    let Some((Some(mtime), Some(count))) = row else {
        return Ok(None);
    };
    Ok(Some(EntitySearchWatermark { mtime, count }))
}

pub fn write_entity_search_watermark(
    conn: &Connection,
    mtime: i64,
    count: i64,
) -> Result<(), StoreError> {
    conn.execute(
        "REPLACE INTO entity_search_watermark(id, mtime, count) VALUES (1, ?, ?)",
        params![mtime, count],
    )?;
    Ok(())
}

/// Read the index build state when this index was created by a compatible writer.
///
/// Missing, legacy, or malformed state is deliberately reported as unknown rather
/// than failing a read-only query.
pub fn read_index_build_state(conn: &Connection) -> Result<Option<IndexBuildState>, StoreError> {
    if !sqlite_table_exists(conn, "index_build_state")? {
        return Ok(None);
    }
    let row = conn
        .query_row(
            "SELECT CAST(schema_version AS INTEGER), CAST(state AS TEXT), CAST(files_count AS INTEGER), CAST(chunks_count AS INTEGER) FROM index_build_state WHERE id=1",
            [],
            |row| {
                Ok((
                    row.get::<_, Option<i64>>(0)?,
                    row.get::<_, Option<String>>(1)?,
                    row.get::<_, Option<i64>>(2)?,
                    row.get::<_, Option<i64>>(3)?,
                ))
            },
        )
        .optional()?;
    let Some((Some(schema_version), Some(state), Some(files_count), Some(chunks_count))) = row
    else {
        return Ok(None);
    };
    if schema_version != INDEX_BUILD_STATE_SCHEMA_VERSION || files_count < 0 || chunks_count < 0 {
        return Ok(None);
    }
    let state = match state.as_str() {
        "building" => IndexBuildLifecycle::Building,
        "complete" => IndexBuildLifecycle::Complete,
        _ => return Ok(None),
    };
    Ok(Some(IndexBuildState {
        schema_version,
        state,
        files_count,
        chunks_count,
    }))
}

pub(crate) fn mark_index_build_complete(
    tx: &Transaction<'_>,
    files_count: i64,
    chunks_count: i64,
) -> Result<(), StoreError> {
    tx.execute(
        "REPLACE INTO index_build_state(id, schema_version, state, files_count, chunks_count) VALUES (1, ?, 'complete', ?, ?)",
        params![INDEX_BUILD_STATE_SCHEMA_VERSION, files_count, chunks_count],
    )?;
    Ok(())
}

pub(crate) fn sqlite_table_exists(conn: &Connection, table: &str) -> Result<bool, StoreError> {
    let count: i64 = conn.query_row(
        "SELECT count(*) FROM sqlite_master WHERE type='table' AND name=?",
        [table],
        |row| row.get(0),
    )?;
    Ok(count == 1)
}

#[cfg(test)]
mod tests {
    #[cfg(all(unix, feature = "full-tests"))]
    #[test]
    fn schema_commit_cancellation_and_root_replacement_leave_initialization_incomplete() {
        for replace_root in [false, true] {
            struct TestDirectory(PathBuf);
            impl Drop for TestDirectory {
                fn drop(&mut self) {
                    let _ = fs::remove_dir_all(&self.0);
                }
            }
            let temp = TestDirectory(temp_root("schema-native-publication"));
            fs::create_dir(&temp.0).unwrap();
            let journal = temp.0.join("journal");
            std::fs::create_dir(&journal).unwrap();
            let database = journal.join("fixture.sqlite");
            let mut conn = Connection::open(&database).unwrap();
            let bound = solstone_core_journal_io::JournalRoot::open(&journal).unwrap();
            let parked = temp.0.join("parked");
            let observed = std::cell::Cell::new(false);
            let checkpoint = || {
                let observer = Connection::open(&database).unwrap();
                observer.busy_timeout(std::time::Duration::ZERO).unwrap();
                let error = observer.execute_batch("BEGIN IMMEDIATE").unwrap_err();
                assert!(
                    matches!(error, rusqlite::Error::SqliteFailure(error, _) if error.code == rusqlite::ErrorCode::DatabaseBusy)
                );
                observed.set(true);
                if replace_root {
                    std::fs::rename(&journal, &parked).unwrap();
                    std::fs::create_dir(&journal).unwrap();
                    bound
                        .revalidate_canonical_binding()
                        .map_err(|error| error.to_string())
                } else {
                    Err("declared cancellation at schema commit".to_owned())
                }
            };
            assert!(ensure_schema(&mut conn, &checkpoint).is_err());
            assert!(
                observed.get(),
                "the actual schema transaction must hold its write lock"
            );
            assert!(!sqlite_table_exists(&conn, "chunks").unwrap());
            drop(conn);
            let retained = if replace_root {
                parked.join("fixture.sqlite")
            } else {
                database
            };
            let inspected = Connection::open(&retained).unwrap();
            assert!(!sqlite_table_exists(&inspected, "chunks").unwrap());
            drop(inspected);
            if replace_root {
                assert!(std::fs::read_dir(&journal).unwrap().next().is_none());
            }
            let mut positive = Connection::open(temp.0.join("positive.sqlite")).unwrap();
            ensure_schema(&mut positive, &|| Ok(())).unwrap();
            assert!(sqlite_table_exists(&positive, "chunks").unwrap());
        }
    }

    use super::*;
    use crate::test_support::reserve_temp_path;
    use serde_json::json;

    fn temp_root(name: &str) -> PathBuf {
        reserve_temp_path(&format!("solstone-core-indexer-store-{name}"))
    }

    #[test]
    fn index_readability_does_not_create_a_missing_database() {
        let root = temp_root("index-readable");
        assert!(!is_index_readable(&root));
        assert!(!root.join(INDEX_DIR).exists());

        open_index(&root).expect("create index");
        assert!(is_index_readable(&root));
        fs::remove_dir_all(root).expect("remove test index");
    }

    #[test]
    fn reset_creates_a_building_state_row() {
        let root = temp_root("reset-building-state");
        reset_index(&root).expect("reset index");
        let conn = open_index(&root).expect("open reset index");
        assert_eq!(
            read_index_build_state(&conn).expect("read build state"),
            Some(IndexBuildState {
                schema_version: INDEX_BUILD_STATE_SCHEMA_VERSION,
                state: IndexBuildLifecycle::Building,
                files_count: 0,
                chunks_count: 0,
            })
        );
        assert_eq!(
            read_entity_search_watermark(&conn).expect("read reset entity watermark"),
            None
        );
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup reset state root");
    }

    #[test]
    fn chunk_classification_migration_adds_screen_text_and_preserves_facets() {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE chunk_classification(
                path TEXT PRIMARY KEY,
                category TEXT,
                basis TEXT,
                eligible INTEGER NOT NULL CHECK (eligible IN (0, 1)),
                unclassified INTEGER NOT NULL CHECK (unclassified IN (0, 1)),
                CHECK (
                    (eligible = 1 AND unclassified = 0
                     AND category IN ('transcripts', 'entities', 'facets')
                     AND basis IN ('facet_owned', 'segment_assigned', 'journal_wide'))
                    OR (eligible = 0 AND unclassified = 0 AND category IS NULL AND basis IS NULL)
                    OR (eligible = 0 AND unclassified = 1 AND category IS NULL AND basis IS NULL)
                )
            );
            CREATE TABLE chunk_classification_facets(
                path TEXT NOT NULL,
                facet_id TEXT NOT NULL,
                PRIMARY KEY(path, facet_id),
                FOREIGN KEY(path) REFERENCES chunk_classification(path) ON DELETE CASCADE
            );
            INSERT INTO chunk_classification VALUES ('test/path.md', 'transcripts', 'segment_assigned', 1, 0);
            INSERT INTO chunk_classification_facets VALUES ('test/path.md', 'facet-123');",
        )
        .unwrap();

        migrate_chunk_classification_screen_text(&conn).unwrap();

        let cat: String = conn
            .query_row(
                "SELECT category FROM chunk_classification WHERE path = 'test/path.md'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(cat, "transcripts");

        let facet: String = conn
            .query_row(
                "SELECT facet_id FROM chunk_classification_facets WHERE path = 'test/path.md'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(facet, "facet-123");

        conn.execute(
            "INSERT INTO chunk_classification VALUES ('screen/path.md', 'screen_text', 'segment_assigned', 1, 0)",
            [],
        )
        .unwrap();
    }

    #[test]
    fn entity_search_watermark_round_trips_and_reset_clears_it() {
        let root = temp_root("entity-search-watermark");
        let conn = open_index(&root).expect("open index");
        write_entity_search_watermark(&conn, 123, 4).expect("write entity watermark");
        assert_eq!(
            read_entity_search_watermark(&conn).expect("read entity watermark"),
            Some(EntitySearchWatermark {
                mtime: 123,
                count: 4,
            })
        );
        drop(conn);

        reset_index(&root).expect("reset index");
        let conn = open_index(&root).expect("open reset index");
        assert_eq!(
            read_entity_search_watermark(&conn).expect("read cleared entity watermark"),
            None
        );
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup entity watermark root");
    }

    #[test]
    fn open_and_stream_prune_do_not_create_a_build_state_row() {
        let root = temp_root("no-build-state-writes");
        let conn = open_index(&root).expect("open index");
        assert_eq!(read_index_build_state(&conn).expect("read state"), None);
        drop(conn);

        prune_chunks_by_stream(&root, "default").expect("prune empty stream");
        let conn = open_index(&root).expect("reopen index");
        assert_eq!(read_index_build_state(&conn).expect("read state"), None);
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup no-state root");
    }

    fn table_schema_json(conn: &Connection, table: &str) -> serde_json::Value {
        let columns = conn
            .prepare(&format!("PRAGMA table_info({table})"))
            .expect("prepare table_info")
            .query_map([], |row| {
                let name: String = row.get(1)?;
                let column_type: String = row.get(2)?;
                let notnull: i64 = row.get(3)?;
                let pk: i64 = row.get(5)?;
                Ok(json!({
                    "name": name,
                    "type": column_type,
                    "notnull": notnull,
                    "pk": pk,
                }))
            })
            .expect("query table_info")
            .collect::<Result<Vec<_>, _>>()
            .expect("collect table_info");

        let mut indexes = conn
            .prepare(&format!("PRAGMA index_list({table})"))
            .expect("prepare index_list")
            .query_map([], |row| {
                let name: String = row.get(1)?;
                let unique: i64 = row.get(2)?;
                let origin: String = row.get(3)?;
                Ok((name, unique, origin))
            })
            .expect("query index_list")
            .collect::<Result<Vec<_>, _>>()
            .expect("collect index_list")
            .into_iter()
            .map(|(name, unique, origin)| {
                let columns = conn
                    .prepare(&format!("PRAGMA index_info({name})"))
                    .expect("prepare index_info")
                    .query_map([], |row| row.get::<_, String>(2))
                    .expect("query index_info")
                    .collect::<Result<Vec<_>, _>>()
                    .expect("collect index_info");
                json!({
                    "name": name,
                    "unique": unique,
                    "origin": origin,
                    "columns": columns,
                })
            })
            .collect::<Vec<_>>();
        indexes.sort_by(|left, right| {
            left["name"]
                .as_str()
                .expect("left index name")
                .cmp(right["name"].as_str().expect("right index name"))
        });

        json!({
            "columns": columns,
            "indexes": indexes,
        })
    }

    fn edge_sentinel_json(conn: &Connection) -> serde_json::Value {
        conn.query_row("SELECT path, mtime FROM edge_files", [], |row| {
            let path: String = row.get(0)?;
            let mtime: i64 = row.get(1)?;
            Ok(json!({
                "path": path,
                "mtime": mtime,
            }))
        })
        .expect("edge schema sentinel")
    }

    fn table_exists(conn: &Connection, table: &str) -> bool {
        let count: i64 = conn
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE type='table' AND name=?",
                [table],
                |row| row.get(0),
            )
            .expect("table existence query");
        count == 1
    }

    #[test]
    fn creates_schema_and_pragmas() {
        let root = temp_root("schema");
        let conn = open_index(&root).expect("open index");
        let journal_mode: String = conn
            .query_row("PRAGMA journal_mode", [], |row| row.get(0))
            .expect("journal mode");
        assert_eq!(journal_mode, "wal");
        let synchronous: i64 = conn
            .query_row("PRAGMA synchronous", [], |row| row.get(0))
            .expect("synchronous");
        assert_eq!(synchronous, 1);
        let busy_timeout: i64 = conn
            .query_row("PRAGMA busy_timeout", [], |row| row.get(0))
            .expect("busy timeout");
        assert_eq!(busy_timeout, 5000);
        let files_sql: String = conn
            .query_row(
                "SELECT sql FROM sqlite_master WHERE type='table' AND name='files'",
                [],
                |row| row.get(0),
            )
            .expect("files schema");
        assert_eq!(
            files_sql,
            "CREATE TABLE files(path TEXT PRIMARY KEY, mtime INTEGER, display_stamp TEXT, size INTEGER)"
        );
        let chunk_cols: Vec<String> = conn
            .prepare("PRAGMA table_info(chunks)")
            .expect("prepare table_info")
            .query_map([], |row| row.get::<_, String>(1))
            .expect("query table_info")
            .collect::<Result<_, _>>()
            .expect("collect table_info");
        assert_eq!(
            chunk_cols,
            vec![
                "content",
                "path",
                "day",
                "facet",
                "agent",
                "stream",
                "idx",
                "time_bucket",
            ]
        );
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup schema root");
    }

    #[test]
    fn file_stamps_migrate_existing_rows_and_clear_on_an_older_writers_replace() {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE files(path TEXT PRIMARY KEY, mtime INTEGER);
             INSERT INTO files(path, mtime) VALUES ('document', 12);",
        )
        .unwrap();
        create_schema(&conn).unwrap();
        let read = || {
            conn.query_row(
                "SELECT mtime, display_stamp, size FROM files WHERE path='document'",
                [],
                |r| {
                    Ok((
                        r.get::<_, i64>(0)?,
                        r.get::<_, Option<String>>(1)?,
                        r.get::<_, Option<i64>>(2)?,
                    ))
                },
            )
            .unwrap()
        };
        assert_eq!(read(), (12, None, None));
        conn.execute(
            "UPDATE files SET display_stamp='current', size=42 WHERE path='document'",
            [],
        )
        .unwrap();
        assert_eq!(read(), (12, Some("current".into()), Some(42)));
        // Earlier writers name the two columns they understand when replacing a file's rows.
        conn.execute(
            "REPLACE INTO files(path, mtime) VALUES ('document', 13)",
            [],
        )
        .unwrap();
        assert_eq!(read(), (13, None, None));
    }

    #[test]
    fn open_migrates_legacy_chunks_without_losing_rows() {
        for (name, stream_column, expected_stream) in [
            ("legacy-time-bucket", ", stream UNINDEXED", "private"),
            ("legacy-stream", "", ""),
        ] {
            let root = temp_root(name);
            fs::create_dir_all(root.join(INDEX_DIR)).expect("create legacy index dir");
            let conn = Connection::open(db_path(&root)).expect("open legacy index");
            conn.execute_batch(&format!(
                "CREATE VIRTUAL TABLE chunks USING fts5(
                    content,
                    path UNINDEXED,
                    day UNINDEXED,
                    facet UNINDEXED,
                    agent UNINDEXED
                    {stream_column},
                    idx UNINDEXED
                );
                CREATE TABLE files(path TEXT PRIMARY KEY, mtime INTEGER);"
            ))
            .expect("create legacy schema");
            if stream_column.is_empty() {
                conn.execute(
                    "INSERT INTO chunks(content,path,day,facet,agent,idx) VALUES ('remember me','legacy.md','20260809','work','flow',3)",
                    [],
                )
                .expect("insert pre-stream row");
            } else {
                conn.execute(
                    "INSERT INTO chunks(content,path,day,facet,agent,stream,idx) VALUES ('remember me','legacy.md','20260809','work','flow','private',3)",
                    [],
                )
                .expect("insert pre-time-bucket row");
            }
            drop(conn);

            let conn = open_index(&root).expect("migrate legacy index");
            let row = conn
                .query_row(
                    "SELECT content,path,day,facet,agent,stream,idx,time_bucket FROM chunks",
                    [],
                    |row| {
                        Ok((
                            row.get::<_, String>(0)?,
                            row.get::<_, String>(1)?,
                            row.get::<_, String>(2)?,
                            row.get::<_, String>(3)?,
                            row.get::<_, String>(4)?,
                            row.get::<_, String>(5)?,
                            row.get::<_, i64>(6)?,
                            row.get::<_, String>(7)?,
                        ))
                    },
                )
                .expect("read migrated row");
            assert_eq!(
                row,
                (
                    "remember me".to_string(),
                    "legacy.md".to_string(),
                    "20260809".to_string(),
                    "work".to_string(),
                    "flow".to_string(),
                    expected_stream.to_string(),
                    3,
                    String::new(),
                )
            );
            drop(conn);
            fs::remove_dir_all(root).expect("cleanup legacy index");
        }
    }

    #[test]
    fn edge_schema_matches_python_golden() {
        let root = temp_root("edge-golden");
        let conn = open_index(&root).expect("open index");
        let native_tables = json!({
            "edge_files": table_schema_json(&conn, "edge_files"),
            "edges": table_schema_json(&conn, "edges"),
        });
        let native_sentinel = edge_sentinel_json(&conn);
        let native_schema_version = native_sentinel["mtime"].clone();
        let golden: serde_json::Value = serde_json::from_str(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../fixtures/edge_schema.json"
        )))
        .expect("parse edge schema golden");

        assert_eq!(native_tables, golden["tables"]);
        assert_eq!(native_sentinel, golden["sentinel"]);
        assert_eq!(native_schema_version, golden["schema_version"]);
        assert_eq!(golden["schema_version"], json!(EDGES_SCHEMA_VERSION));

        drop(conn);
        fs::remove_dir_all(root).expect("cleanup edge golden root");
    }

    #[test]
    fn edge_tables_empty_except_sentinel() {
        assert_eq!(EDGES_SCHEMA_PATH, "edges:__schema__");
        assert_eq!(EDGES_SCHEMA_VERSION, 1);

        let root = temp_root("edge-empty");
        let conn = open_index(&root).expect("open index");
        assert!(table_exists(&conn, "edge_files"));
        assert!(table_exists(&conn, "edges"));
        let edges_count: i64 = conn
            .query_row("SELECT count(*) FROM edges", [], |row| row.get(0))
            .expect("edges count");
        let edge_files_count: i64 = conn
            .query_row("SELECT count(*) FROM edge_files", [], |row| row.get(0))
            .expect("edge files count");
        let sentinel: (String, i64) = conn
            .query_row("SELECT path, mtime FROM edge_files", [], |row| {
                Ok((row.get(0)?, row.get(1)?))
            })
            .expect("edge schema sentinel");

        assert_eq!(edges_count, 0);
        assert_eq!(edge_files_count, 1);
        assert_eq!(
            sentinel,
            (EDGES_SCHEMA_PATH.to_string(), EDGES_SCHEMA_VERSION)
        );

        drop(conn);
        fs::remove_dir_all(root).expect("cleanup edge empty root");
    }

    #[test]
    fn edge_schema_ensure_is_idempotent() {
        let root = temp_root("edge-idempotent");
        let conn = open_index(&root).expect("first open index");
        drop(conn);

        let conn = open_index(&root).expect("second open index");
        let edges_count: i64 = conn
            .query_row("SELECT count(*) FROM edges", [], |row| row.get(0))
            .expect("edges count");
        let edge_files_count: i64 = conn
            .query_row("SELECT count(*) FROM edge_files", [], |row| row.get(0))
            .expect("edge files count");
        let sentinel: (String, i64) = conn
            .query_row("SELECT path, mtime FROM edge_files", [], |row| {
                Ok((row.get(0)?, row.get(1)?))
            })
            .expect("edge schema sentinel");

        assert_eq!(edges_count, 0);
        assert_eq!(edge_files_count, 1);
        assert_eq!(
            sentinel,
            (EDGES_SCHEMA_PATH.to_string(), EDGES_SCHEMA_VERSION)
        );

        drop(conn);
        fs::remove_dir_all(root).expect("cleanup edge idempotent root");
    }

    #[test]
    fn reset_rebuilds_schema_without_unlinking_database_files() {
        let root = temp_root("reset");
        let conn = open_index(&root).expect("open index");
        conn.execute(
            "INSERT INTO chunks(content, path, day, facet, agent, stream, idx, time_bucket) VALUES ('stale', 'stale.md', '', '', 'note', '', 0, '')",
            [],
        )
        .expect("seed chunk");
        conn.execute("REPLACE INTO files(path, mtime) VALUES ('stale.md', 1)", [])
            .expect("seed file");
        conn.execute(
            "INSERT INTO edges(src, dst, kind, directed, source, path, weight) VALUES ('a', 'b', 'related', 0, 'test', 'edge.jsonl', 1)",
            [],
        )
        .expect("seed edge");
        assert!(db_path(&root).is_file());
        assert!(root.join(INDEX_DIR).join("journal.sqlite-wal").is_file());
        assert!(root.join(INDEX_DIR).join("journal.sqlite-shm").is_file());
        reset_index(&root).expect("reset index");
        assert!(db_path(&root).is_file());
        assert!(root.join(INDEX_DIR).join("journal.sqlite-wal").is_file());
        assert!(root.join(INDEX_DIR).join("journal.sqlite-shm").is_file());

        let reset_conn = Connection::open(db_path(&root)).expect("open reset db");
        assert!(table_exists(&reset_conn, "files"));
        assert!(table_exists(&reset_conn, "chunks"));
        assert!(table_exists(&reset_conn, "edge_files"));
        assert!(table_exists(&reset_conn, "edges"));
        assert_eq!(count_rows(&reset_conn, "files"), 0);
        assert_eq!(count_rows(&reset_conn, "chunks"), 0);
        assert_eq!(count_rows(&reset_conn, "edges"), 0);
        assert_eq!(
            edge_sentinel_json(&reset_conn),
            json!({"path": EDGES_SCHEMA_PATH, "mtime": EDGES_SCHEMA_VERSION})
        );
        assert_sqlite_integrity(&reset_conn);
        drop(reset_conn);
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup reset root");
    }

    /// A journal with an index of real rows, checkpointed so damage reaches them.
    fn damaged_index_fixture(name: &str) -> (std::path::PathBuf, std::path::PathBuf) {
        let root = crate::test_support::reserve_temp_path(name);
        for index in 0..300 {
            let dir = root.join(format!("imports/fixture{index}"));
            fs::create_dir_all(&dir).unwrap();
            fs::write(
                dir.join("summary.md"),
                format!("# note {index}\nkestrel alpha {}\n", "word ".repeat(40)),
            )
            .unwrap();
        }
        crate::scan::scan_journal(&root, true).unwrap();
        let path = db_path(&root);
        Connection::open(&path)
            .unwrap()
            .execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")
            .unwrap();
        (root, path)
    }

    fn scribble(path: &Path, pages: &[u64]) {
        use std::io::{Seek, SeekFrom, Write};
        let mut file = fs::OpenOptions::new().write(true).open(path).unwrap();
        let noise: Vec<u8> = (0..4096u32)
            .map(|byte| (byte.wrapping_mul(2_654_435_761) >> 13) as u8)
            .collect();
        for page in pages {
            file.seek(SeekFrom::Start(page * 4096)).unwrap();
            file.write_all(&noise).unwrap();
        }
    }

    fn assert_reset_restores_everything(root: &Path) {
        reset_index(root).expect("reset a damaged index");
        let report = crate::scan::scan_journal(root, true).unwrap();
        assert_eq!(report.failed, 0);
        let conn = open_index(root).unwrap();
        let rows: i64 = conn
            .query_row(
                "SELECT count(*) FROM chunks WHERE chunks MATCH 'kestrel'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(rows, 300);
        let check: String = conn
            .query_row("PRAGMA quick_check(1)", [], |row| row.get(0))
            .unwrap();
        assert_eq!(check, "ok");
    }

    #[test]
    fn reset_empties_a_damaged_index() {
        type Damage = fn(&Path);
        let shapes: [(&str, Damage); 4] = [
            ("header", |path| scribble(path, &[0])),
            ("truncated", |path| {
                let pages = fs::metadata(path).unwrap().len() / 4096;
                let file = fs::OpenOptions::new().write(true).open(path).unwrap();
                file.set_len(pages / 2 * 4096).unwrap();
            }),
            ("pages", |path| {
                let pages = fs::metadata(path).unwrap().len() / 4096;
                scribble(path, &(2..pages).step_by(20).collect::<Vec<_>>());
            }),
            ("one-leaf", |path| {
                let pages = fs::metadata(path).unwrap().len() / 4096;
                scribble(path, &[pages * 3 / 4]);
            }),
        ];
        for (name, damage) in shapes {
            let (root, path) = damaged_index_fixture(&format!("reset-damage-{name}"));
            damage(&path);
            assert_reset_restores_everything(&root);
            fs::remove_dir_all(&root).unwrap();
        }
    }

    #[test]
    fn reset_empties_damage_that_only_free_pages_hold() {
        let (root, path) = damaged_index_fixture("reset-free-pages");
        // Enough freed pages that the free list runs to a second trunk page,
        // which dropping every table never reads.
        let conn = Connection::open(&path).unwrap();
        conn.execute_batch(
            "CREATE TABLE ballast(body BLOB);
             WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i+1 FROM n WHERE i<4000)
             INSERT INTO ballast SELECT zeroblob(4000) FROM n;
             DROP TABLE ballast;
             PRAGMA wal_checkpoint(TRUNCATE);",
        )
        .unwrap();
        drop(conn);
        let bytes = fs::read(&path).unwrap();
        let be32 = |at: usize| u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap()) as u64;
        let first_trunk = be32(32);
        let second_trunk = be32(((first_trunk - 1) * 4096) as usize);
        assert!(second_trunk > 0, "the fixture needs a second trunk page");
        scribble(&path, &[second_trunk - 1]);
        assert_reset_restores_everything(&root);
        fs::remove_dir_all(&root).unwrap();
    }

    // Waits on the wall clock, so it runs in the full gate, not the routine one.
    #[cfg(feature = "full-tests")]
    #[cfg(unix)]
    #[test]
    fn reset_leaves_other_errors_alone() {
        use std::os::unix::fs::PermissionsExt;
        let (root, path) = damaged_index_fixture("reset-other-errors");
        // Busy: another connection holds the write lock.
        let holder = Connection::open(&path).unwrap();
        holder.execute_batch("BEGIN IMMEDIATE;").unwrap();
        let error = reset_index(&root).unwrap_err();
        assert!(!error.is_corruption(), "{error}");
        holder.execute_batch("ROLLBACK;").unwrap();
        drop(holder);
        let rows = |path: &Path| -> i64 {
            Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)
                .unwrap()
                .query_row("SELECT count(*) FROM files", [], |row| row.get(0))
                .unwrap()
        };
        assert_eq!(rows(&path), 300);
        // Read-only: the same. Running as root would ignore the mode.
        let index_dir = path.parent().unwrap().to_path_buf();
        fs::set_permissions(&index_dir, fs::Permissions::from_mode(0o500)).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o400)).unwrap();
        let readonly = fs::OpenOptions::new().write(true).open(&path).is_err();
        if readonly {
            let result = reset_index(&root);
            fs::set_permissions(&index_dir, fs::Permissions::from_mode(0o700)).unwrap();
            fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
            assert!(result.is_err());
            assert!(!result.unwrap_err().is_corruption());
            assert_eq!(rows(&path), 300);
        } else {
            fs::set_permissions(&index_dir, fs::Permissions::from_mode(0o700)).unwrap();
            fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
        }
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn reset_recovers_from_orphaned_fts_shadow_tables() {
        let root = temp_root("reset-orphan-shadow");
        fs::create_dir_all(root.join(INDEX_DIR)).expect("create index dir");
        let conn = Connection::open(db_path(&root)).expect("open incomplete db");
        conn.execute_batch(
            "\
CREATE TABLE files(path TEXT PRIMARY KEY, mtime INTEGER);
CREATE TABLE chunks_config(k PRIMARY KEY, v) WITHOUT ROWID;
CREATE TABLE chunks_docsize(id INTEGER PRIMARY KEY, sz BLOB);
CREATE TABLE chunks_content(id INTEGER PRIMARY KEY, c0, c1, c2, c3, c4, c5, c6, c7);
CREATE TABLE chunks_idx(segid, term, pgno, PRIMARY KEY(segid, term)) WITHOUT ROWID;
CREATE TABLE chunks_data(id INTEGER PRIMARY KEY, block BLOB);
CREATE TABLE edge_files(path TEXT PRIMARY KEY, mtime INTEGER);
",
        )
        .expect("seed incomplete schema");
        drop(conn);

        reset_index(&root).expect("reset incomplete schema");
        let conn = Connection::open(db_path(&root)).expect("open reset db");
        assert!(table_exists(&conn, "chunks"));
        assert!(table_exists(&conn, "files"));
        assert!(table_exists(&conn, "edges"));
        assert_eq!(
            edge_sentinel_json(&conn),
            json!({"path": EDGES_SCHEMA_PATH, "mtime": EDGES_SCHEMA_VERSION})
        );
        assert_sqlite_integrity(&conn);
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup reset root");
    }

    #[test]
    fn classification_replaces_and_public_prunes_delete_sidecars() {
        let root = temp_root("classification-prunes");
        let conn = open_index(&root).expect("open index");
        let seed = |path: &str, stream: &str| {
            conn.execute(
                "INSERT INTO chunks(content, path, day, facet, agent, stream, idx, time_bucket) VALUES ('needle', ?1, '20260107', '', 'fixture', ?2, 0, '')",
                params![path, stream],
            )
            .expect("seed chunk");
            conn.execute("INSERT INTO files(path, mtime) VALUES (?1, 1)", [path])
                .expect("seed file");
            replace_chunk_classification(
                &conn,
                &ChunkClassification {
                    path: path.to_string(),
                    category: Some("transcripts"),
                    basis: Some("segment_assigned"),
                    eligible: true,
                    unclassified: false,
                    facet_ids: vec!["a1b2c3d4-e5f6-4a7b-8c9d-0e1f2a3b4c5d".to_string()],
                },
            )
            .expect("seed classification");
        };
        seed("stream.md", "remove-stream");
        seed("prefix/child.md", "keep");
        seed("20260107/chat/123456_60/chat.jsonl", "chat");

        // AC11: re-index replacement replaces rather than accumulating ids.
        replace_chunk_classification(
            &conn,
            &ChunkClassification {
                path: "stream.md".to_string(),
                category: Some("facets"),
                basis: Some("facet_owned"),
                eligible: true,
                unclassified: false,
                facet_ids: vec!["b1b2c3d4-e5f6-4a7b-8c9d-0e1f2a3b4c5d".to_string()],
            },
        )
        .expect("replace classification");
        let ids = conn
            .prepare("SELECT facet_id FROM chunk_classification_facets WHERE path='stream.md'")
            .expect("prepare ids")
            .query_map([], |row| row.get::<_, String>(0))
            .expect("query ids")
            .collect::<Result<Vec<_>, _>>()
            .expect("collect ids");
        assert_eq!(ids, vec!["b1b2c3d4-e5f6-4a7b-8c9d-0e1f2a3b4c5d"]);
        drop(conn);

        prune_chunks_by_stream(&root, "remove-stream").expect("prune stream");
        let conn = open_index(&root).expect("reopen stream");
        assert_eq!(
            conn.query_row(
                "SELECT count(*) FROM chunk_classification WHERE path='stream.md'",
                [],
                |row| row.get::<_, i64>(0),
            )
            .expect("stream classification count"),
            0
        );
        drop(conn);
        prune_by_paths(&root, &["prefix"]).expect("prune prefix");
        let conn = open_index(&root).expect("reopen prefix");
        assert_eq!(
            conn.query_row(
                "SELECT count(*) FROM chunk_classification WHERE path='prefix/child.md'",
                [],
                |row| row.get::<_, i64>(0),
            )
            .expect("prefix classification count"),
            0
        );
        drop(conn);
        prune_authored_chat_paths(&root).expect("prune chat");
        let conn = open_index(&root).expect("reopen chat");
        assert_eq!(
            conn.query_row(
                "SELECT count(*) FROM chunk_classification WHERE path='20260107/chat/123456_60/chat.jsonl'",
                [],
                |row| row.get::<_, i64>(0),
            )
            .expect("chat classification count"),
            0
        );
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup classification prunes");
    }

    #[test]
    fn prunes_only_the_requested_stream_and_its_file_rows() {
        let root = temp_root("stream-prune");
        let conn = open_index(&root).expect("open index");
        for (path, stream) in [("location.md", "location"), ("pixel.md", "pixel")] {
            conn.execute(
                "INSERT INTO chunks(content, path, day, facet, agent, stream, idx, time_bucket) VALUES ('content', ?, '', '', 'test', ?, 0, '')",
                [path, stream],
            )
            .expect("seed chunk");
            conn.execute("INSERT INTO files(path, mtime) VALUES (?, 1)", [path])
                .expect("seed file");
        }
        drop(conn);

        assert_eq!(
            prune_chunks_by_stream(&root, "location").expect("prune stream"),
            StreamPruneCounts {
                chunks: 1,
                files: 1,
            }
        );
        let conn = open_index(&root).expect("reopen index");
        assert_eq!(count_rows(&conn, "chunks"), 1);
        assert_eq!(count_rows(&conn, "files"), 1);
        let stream: String = conn
            .query_row("SELECT stream FROM chunks", [], |row| row.get(0))
            .expect("remaining stream");
        assert_eq!(stream, "pixel");
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup stream prune root");
    }

    fn full_chunk_scans(conn: &Connection, statements: &[String]) -> usize {
        let mut scans = 0;
        for sql in statements.iter().filter(|s| {
            (s.starts_with("SELECT") || s.starts_with("DELETE")) && s.contains("FROM chunks WHERE")
        }) {
            let mut plan = conn.prepare(&format!("EXPLAIN QUERY PLAN {sql}")).unwrap();
            let details = plan.query_map([], |r| r.get::<_, String>(3)).unwrap();
            scans += details
                .map(Result::unwrap)
                .filter(|detail| detail == "SCAN chunks VIRTUAL TABLE INDEX 0:")
                .count();
        }
        scans
    }

    #[test]
    fn stream_cleanup_scans_once_for_paths_and_ids_even_without_chunk_matches() {
        let root = temp_root("stream-scans");
        let db = open_index(&root).unwrap();
        db.execute_batch("
            INSERT INTO files(path) VALUES ('many.md'), ('original.md'), ('control.md');
            INSERT INTO chunks(content,path,stream) VALUES
                ('a','many.md','target'), ('b','many.md','target'),
                ('c','no-file.md','target'), ('d','control.md','keep');
            INSERT INTO chunk_sources(rowid,path,stream) SELECT rowid,path,stream FROM chunks;
            INSERT INTO activity_membership SELECT rowid,1 FROM chunks;
            INSERT INTO activity_provenance SELECT rowid,zeroblob(32),0 FROM chunks;
            INSERT INTO memory_originals VALUES ('original.md','','memory-only','','',x'','','',0,'','','');
        ").unwrap();
        let (counts, sql) =
            statement_log::capture(|| prune_chunks_by_stream(&root, "target").unwrap());
        assert_eq!((counts.chunks, counts.files), (3, 1));
        assert_eq!(full_chunk_scans(&db, &sql), 2);
        for table in [
            "chunks",
            "chunk_sources",
            "activity_membership",
            "activity_provenance",
        ] {
            let survivor = db
                .query_row(&format!("SELECT rowid FROM {table}"), [], |r| {
                    r.get::<_, i64>(0)
                })
                .unwrap();
            assert_eq!((count_rows(&db, table), survivor), (1, 4), "{table}");
        }
        let (counts, sql) =
            statement_log::capture(|| prune_chunks_by_stream(&root, "memory-only").unwrap());
        assert_eq!((counts.chunks, counts.files), (0, 1));
        assert_eq!(full_chunk_scans(&db, &sql), 1);
        assert_eq!(count_rows(&db, "memory_originals"), 0);
        assert_eq!(count_path(&db, "files", "control.md"), 1);
        drop(db);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn chat_cleanup_with_only_metadata_rolls_back_on_cancel_then_skips_an_empty_delete() {
        let root = temp_root("chat-metadata");
        let db = open_index(&root).unwrap();
        let path = "20261201/chat/thread/chat.jsonl";
        db.execute("INSERT INTO files(path) VALUES (?)", [path])
            .unwrap();
        replace_chunk_classification(
            &db,
            &ChunkClassification {
                path: path.into(),
                category: Some("facets"),
                basis: Some("facet_owned"),
                eligible: true,
                unclassified: false,
                facet_ids: vec!["work".into()],
            },
        )
        .unwrap();
        {
            let permit = IndexAdmission::acquire(&root, "prune-authored-chat").unwrap();
            let error =
                prune_authored_chat_paths_admitted(&root, &permit, &|| Err("cancel".into()))
                    .unwrap_err();
            assert!(matches!(error, StoreError::WriterAdmission { .. }));
        }
        for table in [
            "files",
            "chunk_classification",
            "chunk_classification_facets",
        ] {
            assert_eq!(count_path(&db, table, path), 1, "{table}");
        }
        let (counts, sql) =
            statement_log::capture(|| prune_authored_chat_paths(&root).unwrap().unwrap());
        assert_eq!((counts.chunks, counts.files), (0, 1));
        assert_eq!(full_chunk_scans(&db, &sql), 1);
        for table in [
            "files",
            "chunk_classification",
            "chunk_classification_facets",
        ] {
            assert_eq!(count_path(&db, table, path), 0, "{table}");
        }
        drop(db);
        fs::remove_dir_all(root).unwrap();
    }

    fn count_rows(conn: &Connection, table: &str) -> i64 {
        conn.query_row(&format!("SELECT count(*) FROM {table}"), [], |row| {
            row.get(0)
        })
        .expect("count rows")
    }

    fn assert_sqlite_integrity(conn: &Connection) {
        let integrity: String = conn
            .query_row("PRAGMA integrity_check", [], |row| row.get(0))
            .expect("integrity check");
        assert_eq!(integrity, "ok");
        conn.execute("INSERT INTO chunks(chunks) VALUES('integrity-check')", [])
            .expect("fts integrity check");
    }

    #[test]
    fn batched_prune_matches_individual_sql_predicates() {
        let db = Connection::open_in_memory().unwrap();
        db.execute("CREATE TABLE paths(path TEXT)", []).unwrap();
        for path in [
            "facets/MiX",
            "facets/mix",
            "facets/MIX/file",
            "facets/mix_more/file",
            "chronicle/facets/mix/file",
            "facets/ß_%",
            "facets/ß_%/x",
            "facets/SS_%/x",
            "facets/ß02/x",
            "Ä/file",
            "ä/file",
            "chronicle/Ä",
        ] {
            db.execute("INSERT INTO paths VALUES (?)", [path]).unwrap();
        }
        let roots = ["facets/MiX", "facets/ß_%", "chronicle/Ä"];
        let select = "SELECT path FROM paths WHERE";
        let mut expected = std::collections::BTreeSet::new();
        for root in roots {
            expected.extend(
                PruneFilter::new(&db, &[root], PruneOrigin::Explicit)
                    .unwrap()
                    .unwrap()
                    .select::<String>(&db, select)
                    .unwrap(),
            );
        }
        let actual: std::collections::BTreeSet<_> =
            PruneFilter::new(&db, &roots, PruneOrigin::Explicit)
                .unwrap()
                .unwrap()
                .select::<String>(&db, select)
                .unwrap()
                .into_iter()
                .collect();
        assert_eq!(actual, expected);
    }

    #[test]
    fn prune_by_paths_clears_a_segment_and_everything_inside_it() {
        let journal = temp_root("prune-by-paths");
        {
            let conn = open_index(&journal).unwrap();
            conn.execute(
                "INSERT INTO files(path, mtime) VALUES (?1, 1)",
                ["chronicle/20260805/field.audio/070000_17/audio.jsonl"],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO files(path, mtime) VALUES (?1, 1)",
                ["chronicle/20260805/field.audio/070100_17/audio.jsonl"],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO chunks(content, path, day, facet, agent, stream, idx, time_bucket) \
                 VALUES ('a', ?1, '20260805', '', '', 'field.audio', 0, '')",
                ["chronicle/20260805/field.audio/070000_17/audio.jsonl"],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO chunks(content, path, day, facet, agent, stream, idx, time_bucket) \
                 VALUES ('b', ?1, '20260805', '', '', 'field.audio', 0, '')",
                ["chronicle/20260805/field.audio/070100_17/audio.jsonl"],
            )
            .unwrap();
        }

        let counts = prune_by_paths(&journal, &["chronicle/20260805/field.audio/070000_17"])
            .unwrap()
            .expect("the journal has an index");
        assert_eq!(counts.chunks, 1);
        assert_eq!(counts.files, 1);

        let conn = open_index(&journal).unwrap();
        let remaining: i64 = conn
            .query_row("SELECT COUNT(*) FROM files", [], |row| row.get(0))
            .unwrap();
        assert_eq!(remaining, 1, "the sibling segment survives");
        let surviving: String = conn
            .query_row("SELECT path FROM files", [], |row| row.get(0))
            .unwrap();
        assert!(surviving.contains("070100_17"));
        drop(conn);
        fs::remove_dir_all(&journal).unwrap();
    }

    /// A path the index never held is ordinary, not an error.
    #[test]
    fn prune_by_paths_tolerates_paths_it_never_held() {
        let journal = temp_root("prune-unknown");
        open_index(&journal).unwrap();
        let counts = prune_by_paths(&journal, &["chronicle/20260805/field.audio/nosuch"])
            .unwrap()
            .expect("the journal has an index");
        assert_eq!(counts, StreamPruneCounts::default());
        fs::remove_dir_all(&journal).unwrap();
    }

    /// ⛔ A prune must never be the thing that creates an index.
    #[test]
    fn prune_by_paths_does_not_create_an_index() {
        let journal = temp_root("prune-no-index");
        // A journal that exists but has never been indexed -- the realistic case.
        fs::create_dir_all(&journal).unwrap();
        assert!(
            prune_by_paths(&journal, &["chronicle/20260805/field.audio/070000_17"])
                .unwrap()
                .is_none(),
            "a journal with no index reports no counts"
        );
        assert!(
            !db_path(&journal).exists(),
            "the prune must not have materialised a database"
        );
        fs::remove_dir_all(&journal).unwrap();
    }

    fn seed_chunk_and_file(conn: &Connection, path: &str, content: &str) {
        conn.execute("INSERT INTO files(path, mtime) VALUES (?1, 1)", [path])
            .unwrap();
        conn.execute(
            "INSERT INTO chunks(content, path, day, facet, agent, stream, idx, time_bucket) \
             VALUES (?1, ?2, '20260508', '', '', '', 0, '')",
            [content, path],
        )
        .unwrap();
    }

    fn count_path(conn: &Connection, table: &str, path: &str) -> i64 {
        conn.query_row(
            &format!("SELECT COUNT(*) FROM {table} WHERE path=?1"),
            [path],
            |row| row.get(0),
        )
        .unwrap()
    }

    #[test]
    fn prune_authored_chat_paths_deletes_both_path_shapes_and_leaves_controls() {
        let journal = temp_root("prune-authored-chat");
        let conn = open_index(&journal).unwrap();
        seed_chunk_and_file(
            &conn,
            "20260508/chat/120000_300/chat.jsonl",
            "NeedADiffNullStream",
        );
        seed_chunk_and_file(
            &conn,
            "chronicle/20260509/chat/120000_300/chat.jsonl",
            "NeedADiffChatStream",
        );
        seed_chunk_and_file(&conn, "20260508/talents/chat.md", "TalentChatMdControl");
        seed_chunk_and_file(
            &conn,
            "20260508/import.chatgpt/thread/conversation_transcript.jsonl",
            "ImportChatgptControl",
        );
        seed_chunk_and_file(
            &conn,
            "facets/chat/logs/chat.jsonl",
            "FacetsChatActionLogControl",
        );
        drop(conn);

        let counts = prune_authored_chat_paths(&journal)
            .unwrap()
            .expect("the journal has an index");
        assert_eq!(counts.chunks, 2);
        assert_eq!(counts.files, 2);

        let conn = open_index(&journal).unwrap();
        assert_eq!(
            count_path(&conn, "chunks", "20260508/chat/120000_300/chat.jsonl"),
            0
        );
        assert_eq!(
            count_path(&conn, "files", "20260508/chat/120000_300/chat.jsonl"),
            0
        );
        assert_eq!(
            count_path(
                &conn,
                "chunks",
                "chronicle/20260509/chat/120000_300/chat.jsonl"
            ),
            0
        );
        assert_eq!(
            count_path(
                &conn,
                "files",
                "chronicle/20260509/chat/120000_300/chat.jsonl"
            ),
            0
        );
        assert_eq!(count_path(&conn, "chunks", "20260508/talents/chat.md"), 1);
        assert_eq!(count_path(&conn, "files", "20260508/talents/chat.md"), 1);
        assert_eq!(
            count_path(
                &conn,
                "chunks",
                "20260508/import.chatgpt/thread/conversation_transcript.jsonl"
            ),
            1
        );
        assert_eq!(
            count_path(
                &conn,
                "files",
                "20260508/import.chatgpt/thread/conversation_transcript.jsonl"
            ),
            1
        );
        assert_eq!(
            count_path(&conn, "chunks", "facets/chat/logs/chat.jsonl"),
            1
        );
        assert_eq!(count_path(&conn, "files", "facets/chat/logs/chat.jsonl"), 1);
        drop(conn);
        fs::remove_dir_all(&journal).unwrap();
    }

    #[test]
    fn prune_authored_chat_paths_does_not_create_an_index() {
        let journal = temp_root("prune-authored-chat-no-index");
        fs::create_dir_all(&journal).unwrap();
        assert!(
            prune_authored_chat_paths(&journal).unwrap().is_none(),
            "a journal with no index reports no counts"
        );
        assert!(
            !db_path(&journal).exists(),
            "the prune must not have materialised a database"
        );
        fs::remove_dir_all(&journal).unwrap();
    }

    #[test]
    fn prune_by_paths_handles_both_shapes_and_escapes_like_wildcards_acceptance_3() {
        use crate::scan::scan_journal;

        for (door_shaped, name) in [(true, "door-shaped"), (false, "chronicle-free")] {
            let journal = temp_root(&format!("prune-acceptance-3-{name}"));
            let seg_target = journal.join("chronicle/20260805/a_b/090000_300/talents");
            let seg_sibling = journal.join("chronicle/20260805/a-b/090000_300/talents");
            fs::create_dir_all(&seg_target).unwrap();
            fs::create_dir_all(&seg_sibling).unwrap();
            fs::write(
                seg_target.join("audio.md"),
                b"# Audio\ntarget stream content\n",
            )
            .unwrap();
            fs::write(
                seg_sibling.join("audio.md"),
                b"# Audio\nsibling stream content\n",
            )
            .unwrap();

            scan_journal(&journal, false).expect("scan journal");

            let target_stored = "20260805/a_b/090000_300/talents/audio.md";
            let sibling_stored = "20260805/a-b/090000_300/talents/audio.md";

            let conn = open_index(&journal).unwrap();
            assert_eq!(count_path(&conn, "files", target_stored), 1);
            assert_eq!(count_path(&conn, "files", sibling_stored), 1);
            drop(conn);

            let prune_target = if door_shaped {
                "chronicle/20260805/a_b/090000_300/talents"
            } else {
                "20260805/a_b/090000_300"
            };
            let counts = prune_by_paths(&journal, &[prune_target])
                .unwrap()
                .expect("index exists");
            assert!(counts.files >= 1);

            let conn = open_index(&journal).unwrap();
            assert_eq!(
                count_path(&conn, "files", target_stored),
                0,
                "target a_b row must be deleted"
            );
            assert_eq!(
                count_path(&conn, "chunks", target_stored),
                0,
                "target a_b chunk must be deleted"
            );
            assert_eq!(
                count_path(&conn, "files", sibling_stored),
                1,
                "sibling a-b row must remain"
            );
            assert_eq!(
                count_path(&conn, "chunks", sibling_stored),
                1,
                "sibling a-b chunk must remain"
            );
            drop(conn);
            fs::remove_dir_all(&journal).unwrap();
        }
    }

    #[test]
    fn prune_by_paths_escapes_percent_and_backslash_in_both_shapes() {
        let journal = temp_root("prune-escapes");
        let conn = open_index(&journal).unwrap();

        // Percent in path
        seed_chunk_and_file(
            &conn,
            "20260805/stream/seg%1/talents/audio.md",
            "percent target",
        );
        seed_chunk_and_file(
            &conn,
            "20260805/stream/seg11/talents/audio.md",
            "percent sibling",
        );

        // Backslash in path (stored chronicle-prefixed)
        seed_chunk_and_file(
            &conn,
            "chronicle/20260805/stream/seg\\1/talents/audio.md",
            "backslash target",
        );
        seed_chunk_and_file(
            &conn,
            "chronicle/20260805/stream/seg_1/talents/audio.md",
            "backslash sibling",
        );
        drop(conn);

        // Prune percent target using chronicle-prefixed path
        prune_by_paths(&journal, &["chronicle/20260805/stream/seg%1"]).unwrap();

        let conn = open_index(&journal).unwrap();
        assert_eq!(
            count_path(&conn, "files", "20260805/stream/seg%1/talents/audio.md"),
            0
        );
        assert_eq!(
            count_path(&conn, "files", "20260805/stream/seg11/talents/audio.md"),
            1
        );
        drop(conn);

        // Prune backslash target using chronicle-free path
        prune_by_paths(&journal, &["20260805/stream/seg\\1"]).unwrap();

        let conn = open_index(&journal).unwrap();
        assert_eq!(
            count_path(
                &conn,
                "files",
                "chronicle/20260805/stream/seg\\1/talents/audio.md"
            ),
            0
        );
        assert_eq!(
            count_path(
                &conn,
                "files",
                "chronicle/20260805/stream/seg_1/talents/audio.md"
            ),
            1
        );
        drop(conn);
        fs::remove_dir_all(&journal).unwrap();
    }

    #[test]
    fn prune_by_paths_removes_edges_and_classifications() {
        let journal = temp_root("prune-edges-and-classifications");
        let conn = open_index(&journal).unwrap();

        let target_path = "20260805/field/070000_17/talents/audio.md";
        let sibling_path = "20260805/field/071000_17/talents/audio.md";

        seed_chunk_and_file(&conn, target_path, "target");
        seed_chunk_and_file(&conn, sibling_path, "sibling");

        // Edge row with path = target_path
        conn.execute(
            "INSERT INTO edges(src, dst, kind, directed, source, path, weight) VALUES ('src', 'dst', 'mention', 1, 'source', ?1, 1)",
            [target_path],
        )
        .unwrap();

        // Classifications for target and sibling
        conn.execute(
            "INSERT INTO chunk_classification(path, category, basis, eligible, unclassified) VALUES (?1, 'transcripts', 'segment_assigned', 1, 0)",
            [target_path],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO chunk_classification_facets(path, facet_id) VALUES (?1, 'work')",
            [target_path],
        )
        .unwrap();

        conn.execute(
            "INSERT INTO chunk_classification(path, category, basis, eligible, unclassified) VALUES (?1, 'transcripts', 'segment_assigned', 1, 0)",
            [sibling_path],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO chunk_classification_facets(path, facet_id) VALUES (?1, 'work')",
            [sibling_path],
        )
        .unwrap();
        drop(conn);

        prune_by_paths(&journal, &["chronicle/20260805/field/070000_17"]).unwrap();

        let conn = open_index(&journal).unwrap();
        // Target file and chunk are gone
        assert_eq!(count_path(&conn, "files", target_path), 0);
        assert_eq!(count_path(&conn, "chunks", target_path), 0);
        // Sibling file and chunk remain
        assert_eq!(count_path(&conn, "files", sibling_path), 1);
        assert_eq!(count_path(&conn, "chunks", sibling_path), 1);

        // Removed content must leave no edge rows
        let edge_count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM edges WHERE path=?1",
                [target_path],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(edge_count, 0, "removed content must leave no edge rows");

        // Target classification rows are gone, sibling remain
        assert_eq!(count_path(&conn, "chunk_classification", target_path), 0);
        assert_eq!(
            count_path(&conn, "chunk_classification_facets", target_path),
            0
        );
        assert_eq!(count_path(&conn, "chunk_classification", sibling_path), 1);
        assert_eq!(
            count_path(&conn, "chunk_classification_facets", sibling_path),
            1
        );

        drop(conn);
        fs::remove_dir_all(&journal).unwrap();
    }

    #[test]
    fn prune_by_paths_empty_and_bare_chronicle() {
        let journal = temp_root("prune-empty-and-bare-chronicle");
        let conn = open_index(&journal).unwrap();
        seed_chunk_and_file(&conn, "20260805/talents/flow.md", "flow");
        drop(conn);

        // Pruning "" deletes nothing
        let counts = prune_by_paths(&journal, &[""]).unwrap().unwrap();
        assert_eq!(counts.chunks, 0);
        assert_eq!(counts.files, 0);

        let conn = open_index(&journal).unwrap();
        assert_eq!(count_path(&conn, "files", "20260805/talents/flow.md"), 1);
        drop(conn);

        // Pruning "chronicle" (no remainder) does not delete chronicle-free rows
        let counts = prune_by_paths(&journal, &["chronicle"]).unwrap().unwrap();
        assert_eq!(counts.chunks, 0);
        let conn = open_index(&journal).unwrap();
        assert_eq!(count_path(&conn, "files", "20260805/talents/flow.md"), 1);
        drop(conn);
        fs::remove_dir_all(&journal).unwrap();
    }

    #[test]
    fn open_index_reader_missing_and_read_only() {
        let missing = temp_root("open-index-reader-missing");
        let result = open_index_reader(&missing);
        assert!(matches!(result, Err(StoreError::MissingFile(_))));
        assert!(!missing.join(INDEX_DIR).exists());
        assert!(!db_path(&missing).exists());
        fs::remove_dir_all(&missing).ok();

        let existing = temp_root("open-index-reader-existing");
        let writer = open_index(&existing).unwrap();
        let schema_before: Vec<String> = writer
            .prepare("SELECT sql FROM sqlite_master WHERE sql IS NOT NULL ORDER BY name")
            .unwrap()
            .query_map([], |row| row.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        drop(writer);

        let reader = open_index_reader(&existing).unwrap();
        let schema_after: Vec<String> = reader
            .prepare("SELECT sql FROM sqlite_master WHERE sql IS NOT NULL ORDER BY name")
            .unwrap()
            .query_map([], |row| row.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        assert_eq!(schema_before, schema_after);
        drop(reader);
        fs::remove_dir_all(&existing).unwrap();
    }
}

#[cfg(test)]
mod derived_recovery_tests {
    use super::*;

    #[test]
    fn failed_membership_repair_rolls_back_classification_and_cursor() {
        let mut conn = Connection::open_in_memory().unwrap();
        ensure_schema(&mut conn, &|| Ok(())).unwrap();
        conn.execute_batch("INSERT INTO chunk_classification VALUES ('p','facets','facet_owned',1,0);
            INSERT INTO chunk_classification_backfill VALUES(1,'z',1,0,NULL,2);
            DROP TABLE chunk_classification_facets;
            CREATE TRIGGER refuse_cursor_reset BEFORE DELETE ON chunk_classification_backfill BEGIN SELECT RAISE(ABORT,'injected'); END;").unwrap();
        assert!(ensure_schema(&mut conn, &|| Ok(())).is_err());
        assert_eq!(
            conn.query_row("SELECT count(*) FROM chunk_classification", [], |r| r
                .get::<_, i64>(0))
                .unwrap(),
            1
        );
        assert_eq!(
            conn.query_row(
                "SELECT cursor FROM chunk_classification_backfill",
                [],
                |r| r.get::<_, String>(0)
            )
            .unwrap(),
            "z"
        );
        assert!(!sqlite_table_exists(&conn, "chunk_classification_facets").unwrap());
        conn.execute_batch("DROP TRIGGER refuse_cursor_reset")
            .unwrap();
        ensure_schema(&mut conn, &|| Ok(())).unwrap();
        assert!(read_chunk_classification_backfill(&conn).unwrap().is_none());
    }

    #[test]
    fn missing_memberships_invalidates_only_classification_and_preserves_search() {
        let mut conn = Connection::open_in_memory().unwrap();
        ensure_schema(&mut conn, &|| Ok(())).unwrap();
        conn.execute_batch("INSERT INTO chunks(rowid,content,path) VALUES (41,'preserved','facets/work/news/20260101.md');
            INSERT INTO files(path,mtime) VALUES ('facets/work/news/20260101.md', 12);
            INSERT INTO chunk_classification VALUES ('facets/work/news/20260101.md','facets','facet_owned',1,0);
            INSERT INTO chunk_classification_backfill VALUES(1,'z',1,0,NULL,2);
            DROP TABLE chunk_classification_facets;").unwrap();
        ensure_schema(&mut conn, &|| Ok(())).expect("derived memberships recover on ordinary open");
        assert_eq!(
            conn.query_row(
                "SELECT rowid FROM chunks WHERE chunks MATCH 'preserved'",
                [],
                |r| r.get::<_, i64>(0)
            )
            .unwrap(),
            41
        );
        assert_eq!(
            conn.query_row("SELECT mtime FROM files", [], |r| r.get::<_, i64>(0))
                .unwrap(),
            12
        );
        assert_eq!(
            conn.query_row("SELECT count(*) FROM chunk_classification", [], |r| r
                .get::<_, i64>(0))
                .unwrap(),
            0
        );
        assert!(read_chunk_classification_backfill(&conn).unwrap().is_none());
        assert!(sqlite_table_exists(&conn, "chunk_classification_facets").unwrap());
        ensure_schema(&mut conn, &|| Ok(())).unwrap();
    }
}

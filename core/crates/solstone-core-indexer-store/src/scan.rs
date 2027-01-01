// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::{BTreeMap, BTreeSet, HashSet, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::types::Value as SqlValue;
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};
use solstone_core_format::agent_memory::{Coordinate, Origin, ReadyDocument, SourceKey};
use solstone_core_format::chunker::{
    LEGACY_MAX_LINE_CHARS, exceeds_legacy_line_limit, has_oversized_chunk,
    introduces_an_empty_table,
};
use solstone_core_format::content::{
    ContentResolution, Family, classify, produce_chunks, resolve_content_shape,
};
use solstone_core_format::paths::{relative_to_journal, resolve_journal_path};
use solstone_core_format::segment::{day_of, time_bucket};
use solstone_core_indexer::discovery::{
    discover_indexable_files, discover_segment_talent_markdown_files,
};
use solstone_core_indexer::edges::candidates::{EdgeLookup, EdgeResolver};
use solstone_core_indexer::edges::discovery::discover_edge_files;
use solstone_core_indexer::edges::registry::edge_source_for_rel;
use solstone_core_indexer::edges::{
    EdgeError, EdgeValue, NormalizedEdge, extract_file_edges, owner_timezone_for_journal,
};
use solstone_core_indexer::entity_search::EntitySearchBuild;
use solstone_core_indexer::entity_search::{
    ENTITY_SEARCH_WATERMARK_COUNT_PATH, ENTITY_SEARCH_WATERMARK_MTIME_PATH, EntitySearchRow,
    build_entity_search,
};
use solstone_core_indexer::metadata::{extract_path_metadata, observation_day};
use solstone_core_indexer::stream::extract_stream;
use solstone_core_indexer_todo::path_is_absent_error;
use solstone_core_memory_original::{OriginalRead, read_original};

use crate::StoreError;
use crate::activity_provenance::{
    activity_membership_current, activity_source_current, delete_activity_provenance, digest_bytes,
    hidden_flag, missing_activity_memberships, record_activity_membership,
    record_activity_provenance,
};
use crate::calendar::{
    Identity, Relisted, forget_calendar_path, index_calendar_file, listing_zone, relist,
};
use crate::chunk_sources::{
    CHUNK_SOURCES_LOOKUP_ROWIDS, chunk_path_lookup_ready, delete_chunk_source_rowids,
    record_searchable_chunk, require_chunk_path_lookup,
};
use crate::classification::{FacetDeclarationSet, classify_source};
use crate::classification_batch::{Counts, ResumeCount, classify_one_batch_checked};
use crate::db::{
    EDGES_SCHEMA_PATH, IndexBuildLifecycle, PruneOrigin, delete_chunk_classification,
    mark_index_build_complete, open_index_admitted, prune_authored_chat_paths_admitted,
    prune_by_paths_admitted, read_chunk_classification_backfill, read_entity_search_watermark,
    read_index_build_state, read_segment_aggregate_migration, replace_chunk_classification,
    sqlite_table_exists, write_entity_search_watermark, write_segment_aggregate_migration,
};
use crate::edge_refresh::STALE_EDGE_MTIME;
use crate::generation::{
    META_NOTE_DAYS, META_RETIRED_FACETS, META_TABLE_INTRODUCTIONS, ScanReceipt, WRITER_VERSION,
    record_scan,
};
use crate::hide::{FileHide, HideCache};
use crate::screen_text::screen_text_source_current;
#[cfg(test)]
use crate::screen_text::{screen_text_current_digest, screen_text_pinned_bytes_match};
use crate::writer_admission::{IndexAdmission, check_test_seam};

const MERGE_STEP: i64 = 32;
const MERGE_BUDGET: usize = 2;
const SEGMENT_AGGREGATE_MIGRATION_STEP: i64 = 32;
const SEGMENT_AGGREGATE_MIGRATION_BUDGET: usize = 2;
const CHUNK_CLASSIFICATION_BACKFILL_BUDGET: usize = 2;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ScanReport {
    pub indexed: usize,
    pub removed: usize,
    pub skipped: usize,
    pub edges_indexed: usize,
    pub edges_removed: usize,
    pub edge_rows_inserted: usize,
    pub merge_steps_spent: usize,
    pub failed: usize,
    pub warnings: Vec<solstone_core_cli_copy::MessageDetail>,
    /// Expected, non-blocking skips (e.g. a discovered file type this index
    /// does not classify). Never gates `mark_index_build_complete`; neither
    /// do `warnings`. A failed file or a retained row does.
    pub benign_skips: Vec<String>,
    /// Every counted failure: the file and the modification time it failed
    /// at, or no file for a failure of the pass itself. A file left out of
    /// search because what hides part of it can't be read is named here too,
    /// so Health says it failed, but isn't counted in `failed`, which gates a
    /// build's completion. Without those, `failed` equals its length, so the
    /// count, the receipt and the exit code agree.
    pub failures: Vec<ScanFailure>,
    /// A light scan found a large difference while a full pass is working
    /// through it, so it left the difference to that pass.
    pub deferred_to_full: bool,
    /// An upgrade's pass changed nothing, because too many days went at once.
    pub waits_for_days: bool,
    /// The days this pass found indexed and gone from disk.
    pub gone_days: GoneDays,
    /// A light pass kept the rows of gone days because too many went at once.
    pub retained_prune_guarded: bool,
}

/// What a light scan says when it leaves a large difference to a full pass.
pub const FULL_PASS_RUNNING: &str = "a full search pass is already working through these changes, so this check left them to it. run solstone journal indexer status for details.\n";

/// One failure a scan counted.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ScanFailure {
    /// Journal-relative path, or `None` for a failure of the pass itself.
    pub path: Option<String>,
    /// The file's modification time when it failed, when it could be read.
    pub mtime: Option<i64>,
}

impl ScanReport {
    fn fail(&mut self, path: Option<&str>, mtime: Option<i64>) {
        self.failed += 1;
        self.failures.push(ScanFailure {
            path: path.map(str::to_owned),
            mtime,
        });
    }

    /// A file indexed with nothing because what hides part of it can't be
    /// read. It is named, not counted: the build can still complete, and the
    /// next scan tries it again.
    fn undecided(&mut self, path: &str, mtime: i64, cause: solstone_core_cli_copy::MessageDetail) {
        log::warn!(target: "solstone::indexer", "{cause}");
        self.skipped += 1;
        self.failures.push(ScanFailure {
            path: Some(path.to_owned()),
            mtime: Some(mtime),
        });
        self.warnings.push(cause);
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct EdgeRebuildReport {
    /// Edge files refreshed.
    pub files: usize,
    pub rows: usize,
    pub drops: usize,
    pub failed: usize,
    pub skipped: usize,
    pub warnings: Vec<solstone_core_cli_copy::MessageDetail>,
    /// Edge files a change of entities, speakers, timezone or extractor marked stale.
    pub marked: usize,
    /// Stale edge files left for a later pass.
    pub remaining: usize,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
struct EdgeScanReport {
    indexed: usize,
    removed: usize,
    rows_inserted: usize,
    /// Edge rows kept for a day where discovery found no edge source.
    retained: usize,
    failures: Vec<ScanFailure>,
    warnings: Vec<solstone_core_cli_copy::MessageDetail>,
    drops: usize,
    /// Files skipped for an invalid segment key.
    skipped: usize,
    /// Files an input change marked stale this pass.
    marked: usize,
    /// Stale files left for a later pass.
    remaining: usize,
}

fn discovered_days(files: &BTreeMap<String, PathBuf>) -> HashSet<&str> {
    files.keys().filter_map(|rel| day_of(rel)).collect()
}

/// The stored rows discovery no longer finds, and per day how many of them stay
/// because too many days went at once. A deleted segment's marker is still there
/// to read, so its rows go either way.
fn removal_candidates<T>(
    journal: &Path,
    stored: &BTreeMap<String, T>,
    files: &BTreeMap<String, PathBuf>,
    prune_gone_days: bool,
) -> (Vec<String>, BTreeMap<String, usize>) {
    let discovered = files.keys().collect::<BTreeSet<_>>();
    let days = discovered_days(files);
    let mut removed = Vec::new();
    let mut retained_days = BTreeMap::new();
    for rel in stored.keys() {
        if discovered.contains(rel) {
            continue;
        }
        if prune_gone_days
            || day_of(rel).is_none_or(|day| days.contains(day))
            || solstone_core_indexer::discovery::in_deleted_segment(journal, rel)
        {
            removed.push(rel.clone());
        } else if let Some(day) = day_of(rel) {
            *retained_days.entry(day.to_string()).or_default() += 1;
        }
    }
    (removed, retained_days)
}

/// The days the index holds rows for, and how many of them discovery no
/// longer finds, as one pass saw them.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct GoneDays {
    /// Days with a search or connections row.
    pub indexed: usize,
    /// Of those, days with no file left on disk.
    pub gone: usize,
}

impl GoneDays {
    /// A deleted segment's leftover rows say nothing of a disk, so a day with
    /// only those isn't counted.
    pub(crate) fn measure<'a>(
        journal: &Path,
        stored: impl IntoIterator<Item = &'a str>,
        discovered: impl Fn(&str) -> bool,
    ) -> Self {
        let indexed = stored
            .into_iter()
            .filter_map(|rel| day_of(rel).map(|day| (rel, day)))
            .filter(|(rel, day)| {
                discovered(day)
                    || !solstone_core_indexer::discovery::in_deleted_segment(journal, rel)
            })
            .map(|(_, day)| day)
            .collect::<BTreeSet<_>>();
        Self {
            indexed: indexed.len(),
            gone: indexed.iter().filter(|&&day| !discovered(day)).count(),
        }
    }

    /// Whether a light pass keeps the rows of gone days instead of removing
    /// them. Every indexed day gone (the chronicle missing, unmounted or
    /// emptied), or a quarter or more of them gone at once, reads as a disk
    /// that went away rather than days the owner removed, so nothing is
    /// pruned. A single gone day is never that, so a small journal can lose a
    /// day: it takes two, and a quarter of the days indexed.
    #[must_use]
    pub fn guarded(self) -> bool {
        self.gone > 0
            && (self.gone == self.indexed || (self.gone >= 2 && self.gone * 4 >= self.indexed))
    }
}

/// Whether an upgrade has to leave this index alone, because its pass would
/// remove the rows of missing days. `files` is the listing the pass itself goes
/// by, so a day that leaves after this answer is still on it. One that left while
/// the listing was made may have only some of its files there, so the days are
/// looked for once more. The wait is noted, so that the pass is asked for again,
/// but not at once.
fn upgrade_waits_for_days(
    conn: &Connection,
    journal: &Path,
    files: &BTreeMap<String, PathBuf>,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<bool, StoreError> {
    if !days_missing(conn, journal, files)?
        && discovered_days(files)
            .iter()
            .all(|day| day_still_there(journal, day))
    {
        return Ok(false);
    }
    crate::db::admit_scan_journal(checkpoint)?;
    crate::generation::note_upgrade_waits(conn, now_ms())?;
    log::warn!(
        target: "solstone::indexer",
        "too many indexed days are missing from disk to upgrade the search index; their rows are kept and it waits"
    );
    Ok(true)
}

/// Whether a day that was listed still has its folder.
fn day_still_there(journal: &Path, day: &str) -> bool {
    let chronicle = journal.join(solstone_core_format::paths::CHRONICLE_DIR);
    if chronicle.is_dir() {
        chronicle.join(day).is_dir()
    } else {
        journal.join(day).is_dir()
    }
}

/// The day whose recordings decide which rows this file has. An activity made
/// from one that was removed has none.
fn activity_day(rel: &str) -> Option<&str> {
    let mut parts = rel.split('/');
    let ("facets", _, "activities", day) =
        (parts.next()?, parts.next()?, parts.next()?, parts.next()?)
    else {
        return None;
    };
    Some(day.strip_suffix(".jsonl").unwrap_or(day))
}

/// Whether so many indexed days are missing from disk that a light pass would
/// keep their rows. A full pass removes them, so only the owner starts one then.
pub(crate) fn days_missing(
    conn: &Connection,
    journal: &Path,
    files: &BTreeMap<String, PathBuf>,
) -> Result<bool, StoreError> {
    let stamps = load_file_stamps(conn)?;
    let edges = edge_file_mtimes(conn)?;
    let discovered = discovered_days(files);
    let stored = stamps.keys().chain(edges.keys()).map(String::as_str);
    Ok(GoneDays::measure(journal, stored, |day| discovered.contains(day)).guarded())
}

fn retained_day_warning(day: &str, count: usize) -> solstone_core_cli_copy::MessageDetail {
    solstone_core_cli_copy::MessageDetail::cardinal(
        "journal.cli.journal.indexer.scan.retained",
        [("count", i64::try_from(count).unwrap_or(i64::MAX))],
        format!(
            "light scan retained {count} stale row(s) for day {day}: discovery produced no files for that day; rerun with --rescan-full to remove them"
        ),
        [("day", &(day))],
    )
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RescanFileStatus {
    Indexed {
        warnings: Vec<solstone_core_cli_copy::MessageDetail>,
    },
    Declined,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SavedPublicationOutcome {
    Queued,
    Excluded,
    Declined,
    Failed,
}

impl SavedPublicationOutcome {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Queued => "queued",
            Self::Excluded => "excluded",
            Self::Declined => "declined",
            Self::Failed => "failed",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedPublicationAttempt {
    pub path: String,
    pub outcome: SavedPublicationOutcome,
    pub warnings: Vec<String>,
    pub cause: Option<String>,
}

/// Publication eligibility without opening SQLite or reading the source.
pub fn publication_path_is_indexable(journal: &Path, path: &Path) -> bool {
    solstone_core_indexer_todo::saved_relative(journal, path).is_some_and(|rel| {
        solstone_core_format::content::resolve_spec(&rel).is_some()
            || edge_source_for_rel(&rel).is_ok_and(|source| source.is_some())
    })
}

pub fn attempt_saved_publication(
    journal: &Path,
    saved: &Path,
    enqueue: impl FnOnce(&Path, &Path) -> Result<(), String>,
) -> SavedPublicationAttempt {
    let (rel, path) = match resolve_rescan_target(journal, saved) {
        Ok(pair) => pair,
        Err(error) => {
            return SavedPublicationAttempt {
                path: saved.display().to_string(),
                outcome: SavedPublicationOutcome::Failed,
                warnings: Vec::new(),
                cause: Some(error.to_string()),
            };
        }
    };
    let edge_source = match edge_source_for_rel(&rel) {
        Ok(edge) => edge,
        Err(error) => {
            return SavedPublicationAttempt {
                path: rel,
                outcome: SavedPublicationOutcome::Failed,
                warnings: Vec::new(),
                cause: Some(error.to_string()),
            };
        }
    };
    // Any indexed content family counts, whatever its disposition. The
    // disposition decides what a connection may read, not whether search holds
    // the file: a per-segment summary is indexed, just not shared with agents.
    let is_indexed = solstone_core_format::content::resolve_spec(&rel).is_some();

    if edge_source.is_some() || is_indexed {
        match enqueue(journal, &path) {
            Ok(()) => SavedPublicationAttempt {
                path: rel,
                outcome: SavedPublicationOutcome::Queued,
                warnings: Vec::new(),
                cause: None,
            },
            Err(err) => SavedPublicationAttempt {
                path: rel,
                outcome: SavedPublicationOutcome::Failed,
                warnings: Vec::new(),
                cause: Some(err),
            },
        }
    } else {
        SavedPublicationAttempt {
            path: rel,
            outcome: SavedPublicationOutcome::Excluded,
            warnings: Vec::new(),
            cause: None,
        }
    }
}

/// Delete every index row filed under one source file. For a calendar file
/// this returns the identities it held notes for; the caller relists them in
/// the same transaction.
///
/// The row ids are looked up here, in the caller's transaction. One read any
/// earlier can since have gone to another file, whose rows would go instead.
fn delete_file_chunks(conn: &Connection, path: &str) -> Result<BTreeSet<Identity>, StoreError> {
    require_chunk_path_lookup(conn)?;
    let identities = if is_calendar_note(path) {
        forget_calendar_path(conn, path)?
    } else {
        BTreeSet::new()
    };
    let rowids = conn
        .prepare_cached(CHUNK_SOURCES_LOOKUP_ROWIDS)?
        .query_map([path], |row| row.get::<_, i64>(0))?
        .collect::<Result<Vec<_>, _>>()?;
    let mut delete = conn.prepare_cached("DELETE FROM chunks WHERE rowid=? AND path=?")?;
    for id in &rowids {
        delete.execute(params![id, path])?;
    }
    delete_activity_provenance(conn, &rowids)?;
    delete_chunk_source_rowids(conn, &rowids)?;
    delete_chunk_classification(conn, path)?;
    conn.execute("DELETE FROM memory_originals WHERE path=?", [path])?;
    conn.execute("DELETE FROM chunk_group_offset WHERE path=?", [path])?;
    conn.execute("DELETE FROM screen_text_source WHERE path=?", [path])?;
    Ok(identities)
}

#[derive(Clone, Debug)]
struct ReadyMemoryOriginal {
    coordinate: Coordinate,
    source_key: SourceKey,
    bytes: Vec<u8>,
    origin: Origin,
    ready: ReadyDocument,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum MemoryScanDecision {
    Index,
    Skip,
    Cleanup,
}

fn memory_scan_decision(
    ready: bool,
    memory_row_exists: bool,
    mtime_matches: bool,
) -> MemoryScanDecision {
    if !ready {
        MemoryScanDecision::Cleanup
    } else if memory_row_exists && mtime_matches {
        MemoryScanDecision::Skip
    } else {
        MemoryScanDecision::Index
    }
}

#[allow(clippy::result_large_err)]
fn read_memory_original(journal: &Path, rel: &str) -> Result<ReadyMemoryOriginal, OriginalRead> {
    let parts = rel
        .strip_prefix("chronicle/")
        .unwrap_or(rel)
        .split('/')
        .collect::<Vec<_>>();
    let [day, stream, segment, note] = parts.as_slice() else {
        return Err(OriginalRead::Corrupt);
    };
    if *note != "note.txt" {
        return Err(OriginalRead::Corrupt);
    }
    let Some(component) = stream.strip_prefix("agent-memory-") else {
        return Err(OriginalRead::Corrupt);
    };
    let source_key =
        SourceKey::parse(format!("sha256:{component}")).map_err(|_| OriginalRead::Corrupt)?;
    let coordinate = Coordinate {
        day: (*day).to_owned(),
        stream: (*stream).to_owned(),
        segment: (*segment).to_owned(),
    };
    match read_original(journal, &source_key, &coordinate) {
        OriginalRead::Ready {
            bytes,
            origin,
            ready,
        } => Ok(ReadyMemoryOriginal {
            coordinate,
            source_key,
            bytes,
            origin,
            ready,
        }),
        other => Err(other),
    }
}

fn memory_original_exists(conn: &Connection, path: &str) -> Result<bool, StoreError> {
    Ok(conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM memory_originals WHERE path=?)",
        [path],
        |row| row.get::<_, bool>(0),
    )?)
}

pub fn scan_journal(journal: &Path, full: bool) -> Result<ScanReport, StoreError> {
    scan_journal_with_checkpoint(journal, full, &|| Ok(()))
}

pub fn scan_journal_with_checkpoint(
    journal: &Path,
    full: bool,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<ScanReport, StoreError> {
    let admission = match IndexAdmission::acquire_checked(journal, "scan", checkpoint) {
        Ok(admission) => admission,
        Err(error) => {
            crate::recovery::report_if_damage(journal, &error);
            return Err(error);
        }
    };
    let report = scan_journal_admitted(journal, full, &admission, checkpoint)?;
    drop(admission);
    // A pass classifies only two batches under its lease, which at one pass a day
    // would take years on a large journal, with health reading behind all that
    // time. A failure changes nothing about the pass: the next one tries again.
    if let Err(error) = crate::classification_batch::finish_classifications(journal, checkpoint) {
        log::warn!("search classification did not finish after this pass: {error}");
    }
    Ok(report)
}

/// A full pass run by the to-do list. It leaves a large number of missing
/// connection files to their own slices instead of extracting them under this
/// one lease.
pub(crate) fn scan_queued_admitted(
    journal: &Path,
    pass: &solstone_core_indexer_todo::Entry,
    admission: &IndexAdmission,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<ScanReport, StoreError> {
    let kind = PassKind::Queued {
        rank: pass.rank(),
        enqueued_ms: pass.enqueued_ms,
    };
    scan_journal_guarded(journal, kind, admission, checkpoint)
}

/// Whether a full pass on the list is an upgrade's, or may be. While too many
/// days are missing it changes nothing.
fn is_upgrade_pass(
    conn: &Connection,
    rank: Option<u8>,
    enqueued_ms: u64,
) -> Result<bool, StoreError> {
    match rank {
        Some(7) => Ok(true),
        Some(8) => Ok(false),
        _ => Ok(!crate::generation::pass_was_asked_for(conn, enqueued_ms)?),
    }
}

/// Why a whole-journal pass runs, which decides what it may remove.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum PassKind {
    /// The daily check. It keeps the rows of missing days when too many went at
    /// once.
    Light,
    /// A full pass at the command line.
    Full,
    /// A full pass from the to-do list, before the index says which it is.
    Queued { rank: Option<u8>, enqueued_ms: u64 },
    /// One that was asked for.
    QueuedFull,
    /// One that an upgrade needs. It doesn't start while too many days are
    /// missing.
    QueuedUpgrade,
}

impl PassKind {
    fn full(self) -> bool {
        self != Self::Light
    }

    fn queued(self) -> bool {
        !matches!(self, Self::Light | Self::Full)
    }
}

pub(crate) fn scan_journal_admitted(
    journal: &Path,
    full: bool,
    admission: &IndexAdmission,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<ScanReport, StoreError> {
    let kind = if full {
        PassKind::Full
    } else {
        PassKind::Light
    };
    scan_journal_guarded(journal, kind, admission, checkpoint)
}

fn scan_journal_guarded(
    journal: &Path,
    kind: PassKind,
    admission: &IndexAdmission,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<ScanReport, StoreError> {
    let result = scan_journal_pass(journal, kind, admission, checkpoint);
    if let Err(error) = &result {
        crate::recovery::report_if_damage(journal, error);
    }
    if let Err(error) = &result
        && !matches!(
            error,
            StoreError::WriterAdmission {
                operation: "scan-journal",
                ..
            }
        )
    {
        // A scan that stops leaves an observation too, so a pass that fails
        // every night is visible rather than an old receipt aging quietly.
        // A checkpoint refusal is not that observation: it publishes nothing,
        // including under a root the admission no longer names.
        record_failed_scan(journal, kind.full(), error, checkpoint);
    }
    result
}

fn record_failed_scan(
    journal: &Path,
    full: bool,
    error: &StoreError,
    checkpoint: &dyn Fn() -> Result<(), String>,
) {
    let path = crate::db::db_path(journal);
    if !crate::generation::has_sqlite_header(&path) {
        return;
    }
    // A newer generation is not this binary's to annotate, and a scan stopped
    // by a lock would only wait on the same lock to say so.
    let locked = matches!(
        error,
        StoreError::Sql(rusqlite::Error::SqliteFailure(failure, _))
            if matches!(
                failure.code,
                rusqlite::ErrorCode::DatabaseBusy | rusqlite::ErrorCode::DatabaseLocked
            )
    );
    if locked || matches!(error, StoreError::IndexGenerationNewer { .. }) {
        return;
    }
    let mut receipt = ScanReceipt {
        finished_at_ms: now_ms(),
        full,
        error: Some(error.to_string()),
        writer_version: WRITER_VERSION.to_owned(),
        ..ScanReceipt::default()
    };
    let recorded = Connection::open(&path)
        .map_err(StoreError::from)
        .and_then(|mut conn| {
            conn.execute_batch("PRAGMA busy_timeout=5000;")?;
            let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
            // A pass that stopped found nothing out about gone days: what the
            // last one found stands.
            if let Ok(Some(last)) = crate::generation::read_last_scan(&tx) {
                receipt.retained_prune_guarded = last.retained_prune_guarded;
                receipt.gone_days = last.gone_days;
                receipt.indexed_days = last.indexed_days;
            }
            crate::generation::record_scan_with_detail(&tx, &receipt, Some(&error.diagnostic()))?;
            if let Err(cause) = checkpoint() {
                drop(tx);
                return Err(StoreError::WriterAdmission {
                    operation: "scan-journal",
                    cause,
                });
            }
            tx.commit()?;
            Ok(())
        });
    if let Err(record_error) = recorded {
        log::warn!(target: "solstone::indexer", "failed scan not recorded: {record_error}");
    }
}

fn is_not_found(error: &StoreError) -> bool {
    matches!(error, StoreError::Io(io) if io.kind() == std::io::ErrorKind::NotFound)
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis() as i64)
        .unwrap_or_default()
}

fn commit_scanned(
    tx: rusqlite::Transaction<'_>,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<(), StoreError> {
    if let Err(cause) = checkpoint() {
        drop(tx);
        return Err(StoreError::WriterAdmission {
            operation: "scan-journal",
            cause,
        });
    }
    tx.commit()?;
    Ok(())
}

fn scan_journal_pass(
    journal: &Path,
    kind: PassKind,
    admission: &IndexAdmission,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<ScanReport, StoreError> {
    let full = kind.full();
    prune_authored_chat_paths_admitted(journal, admission, checkpoint)?;
    let mut conn = open_index_admitted(journal, admission, checkpoint)?;
    if !chunk_path_lookup_ready(&conn)? {
        return Err(StoreError::PathLookupRequired { cause: None });
    }
    let kind = match kind {
        PassKind::Queued { rank, enqueued_ms } if is_upgrade_pass(&conn, rank, enqueued_ms)? => {
            PassKind::QueuedUpgrade
        }
        PassKind::Queued { .. } => PassKind::QueuedFull,
        kind => kind,
    };
    let mut report = ScanReport::default();
    let files = discover_indexable_files(journal)?;
    if kind == PassKind::QueuedUpgrade
        && upgrade_waits_for_days(&conn, journal, &files, checkpoint)?
    {
        report.waits_for_days = true;
        return Ok(report);
    }

    mark_once_reindexes(&mut conn, journal, &files, !full, checkpoint)?;

    let db_stamps = load_file_stamps(&conn)?;
    let missing_memberships = missing_activity_memberships(&conn)?;
    let mut to_index = Vec::new();
    let mut speech_failed = false;
    for (rel, path) in &files {
        let memory_note = is_memory_note(rel);
        match FileStamp::observe(path, memory_note) {
            Ok(observed) => {
                let needs_index = if memory_note
                    || written_activity(path, rel)
                    || solstone_core_format::content::screen_text::is_screen_text_path(rel)
                    || missing_memberships.contains(rel)
                    || (full && solstone_core_format::content::is_audio_transcript_path(rel))
                {
                    // Memory readiness and activity file bytes can change inside
                    // one mtime second. Queue them and decide from the bytes.
                    // The activity decision is the written family, including a
                    // sibling shape sidecar, matching the index pass below.
                    // Full scans also verify audio transcript files whose bytes
                    // may have drifted without changing mtime.
                    true
                } else {
                    !db_stamps
                        .get(rel)
                        .is_some_and(|stamp| stamp.matches(observed))
                };
                if needs_index {
                    to_index.push((rel.clone(), path.clone(), observed));
                }
            }
            Err(error) => {
                report.skipped += 1;
                report
                    .warnings
                    .push(solstone_core_cli_copy::MessageDetail::message(
                        "journal.cli.journal.indexer.scan.mtime",
                        [("rel", &(rel)), ("error", &(error))],
                    ));
                if memory_note {
                    let unread = FileStamp {
                        mtime: 0,
                        size: None,
                    };
                    to_index.push((rel.clone(), path.clone(), unread));
                } else if !is_not_found(&error) {
                    // A file removed since discovery is gone, not failed.
                    report.fail(Some(rel), None);
                    if solstone_core_format::content::is_audio_transcript_path(rel) {
                        speech_failed = true;
                    }
                }
            }
        }
    }

    // Newest day first, in the order the to-do list serves: a mass rewrite or
    // a rebuild repairs the days the owner most likely searches first. Files
    // with no day, and facet files named by theirs, sort by that day or today.
    let today = solstone_core_time::day_key(jiff::ZonedDateTime::now().date());
    to_index.sort_by(|(a, _, _), (b, _, _)| {
        solstone_core_indexer_todo::sort_day(b, &today)
            .cmp(solstone_core_indexer_todo::sort_day(a, &today))
            .then_with(|| a.cmp(b))
    });

    // A light pass removes the rows of days that are gone, as a full one does,
    // unless so many went at once that the disk is the likelier cause.
    let edge_mtimes = edge_file_mtimes(&conn)?;
    let discovered = discovered_days(&files);
    let gone_days = GoneDays::measure(
        journal,
        db_stamps
            .keys()
            .chain(edge_mtimes.keys())
            .map(String::as_str),
        |day| discovered.contains(day),
    );

    // A rebuild is working through a large difference in turns. Indexing it here
    // would hold every save for as long as it takes. A failing token doesn't
    // count, so the daily check is never left off by one that is stuck. Nor does
    // an upgrade's while too many days are missing, because it won't run. One
    // that was put off for them goes on the list again once they are back.
    if !full && to_index.len() > crate::todo::scan_turns_min() {
        let working = || crate::todo::full_pass_working(journal, gone_days.guarded());
        let put_off = !gone_days.guarded() && crate::generation::pass_put_off(&conn)?;
        if (put_off || working()?)
            && to_index
                .iter()
                .filter(|(rel, path, observed)| {
                    !db_stamps
                        .get(rel)
                        .is_some_and(|stamp| stamp.matches(*observed))
                        && crate::status::eligible(path, rel)
                })
                .count()
                > crate::todo::scan_turns_min()
        {
            if put_off
                && let Err(error) = solstone_core_indexer_todo::enqueue_token(
                    journal,
                    solstone_core_indexer_todo::Token::ScanGuarded,
                )
            {
                log::warn!(target: "solstone::indexer", "full search pass not queued: {error}");
            }
            if working()? {
                report.deferred_to_full = true;
                return Ok(report);
            }
        }
    }

    report.gone_days = gone_days;
    report.retained_prune_guarded = !full && report.gone_days.guarded();
    let indexed_days: HashSet<&str> = db_stamps.keys().filter_map(|rel| day_of(rel)).collect();
    let prune_gone_days = !report.retained_prune_guarded;
    if report.retained_prune_guarded {
        log::warn!(
            target: "solstone::indexer",
            "{} of {} indexed day(s) are gone from disk at once; their rows are kept until the days return or a full rescan",
            report.gone_days.gone,
            report.gone_days.indexed
        );
    }
    let (removed, retained_days) = removal_candidates(journal, &db_stamps, &files, prune_gone_days);
    let mut invalid_memory_removed = 0;
    // Read once per pass. An unreadable settings file leaves calendar rows as
    // they are; the edge pass below reports that file once for the whole scan.
    let mut calendar_zone_readable: Option<bool> = None;
    let mut hides = HideCache::default();
    for (rel, path, observed) in &to_index {
        let family = match resolve_content_shape(path, rel) {
            ContentResolution::Indexed(family) => family,
            ContentResolution::Unrecognized => {
                report.skipped += 1;
                report
                    .benign_skips
                    .push(format!("unclassified discovered file skipped: {rel}"));
                continue;
            }
            ContentResolution::Unindexed(_) | ContentResolution::IndexedElsewhere => continue,
        };
        // An activity of a missing day whose rows are kept keeps its own, and
        // waits to be read again. So does one whose day left during an upgrade.
        // One that the owner hid is still taken out.
        if activity_day(rel).is_some_and(|day| {
            (kind == PassKind::QueuedUpgrade && discovered.contains(day)
                || report.retained_prune_guarded && indexed_days.contains(day))
                && !day_still_there(journal, day)
        }) && !hides.may_hide_activity(journal, rel)
        {
            report.skipped += 1;
            continue;
        }
        let memory_original = if family == Family::AgentMemory {
            match read_memory_original(journal, rel) {
                Ok(original) => Some(original),
                Err(result @ OriginalRead::Unavailable { .. }) => {
                    report.skipped += 1;
                    report.fail(Some(rel), Some(observed.mtime));
                    report
                        .warnings
                        .push(original_read_label(&result).context_slot(
                            "journal.cli.journal.indexer.original.retained",
                            "state",
                            [("rel", &rel)],
                        ));
                    continue;
                }
                // It was there when this pass listed it, so its disk may have
                // left since. The daily check decides.
                Err(OriginalRead::Absent) if kind == PassKind::QueuedUpgrade => {
                    report.skipped += 1;
                    continue;
                }
                Err(result) => {
                    let has_memory_row = memory_original_exists(&conn, rel)?;
                    debug_assert_eq!(
                        memory_scan_decision(
                            false,
                            has_memory_row,
                            db_stamps
                                .get(rel)
                                .is_some_and(|s| s.mtime == observed.mtime),
                        ),
                        MemoryScanDecision::Cleanup
                    );
                    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
                    delete_file_chunks(&tx, rel)?;
                    invalid_memory_removed +=
                        tx.execute("DELETE FROM files WHERE path=?", [rel])?;
                    commit_scanned(tx, checkpoint)?;
                    report.skipped += 1;
                    if matches!(result, OriginalRead::Corrupt) {
                        report.fail(Some(rel), Some(observed.mtime));
                        report
                            .warnings
                            .push(original_read_label(&result).context_slot(
                                "journal.cli.journal.indexer.original.incomplete",
                                "state",
                                [("rel", &rel)],
                            ));
                    } else {
                        report.benign_skips.push(format!(
                            "memory original is not ready for {rel}: {}",
                            original_read_label(&result)
                        ));
                    }
                    continue;
                }
            }
        } else {
            None
        };
        if family == Family::AgentMemory {
            let has_memory_row = memory_original_exists(&conn, rel)?;
            if memory_scan_decision(
                memory_original.is_some(),
                has_memory_row,
                db_stamps
                    .get(rel)
                    .is_some_and(|s| s.mtime == observed.mtime),
            ) == MemoryScanDecision::Skip
            {
                continue;
            }
        }
        if family == Family::Activity
            && db_stamps
                .get(rel.as_str())
                .is_some_and(|stamp| stamp.matches(*observed))
            && activity_source_current(&conn, rel, path, &hides.decide(journal, rel))?
        {
            continue;
        }
        if family == Family::ScreenText
            && db_stamps
                .get(rel.as_str())
                .is_some_and(|stamp| stamp.matches(*observed))
            && screen_text_file_current(&conn, journal, rel)?
        {
            continue;
        }
        if family == Family::Audio
            && db_stamps
                .get(rel.as_str())
                .is_some_and(|stamp| stamp.matches(*observed))
            && audio_file_chunks_current(&conn, rel, path, &hides.decide(journal, rel))?
        {
            continue;
        }
        if family == Family::Calendar
            && !*calendar_zone_readable.get_or_insert_with(|| listing_zone(journal).is_ok())
        {
            report.skipped += 1;
            continue;
        }
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let outcome = match ensure_file_current(
            &tx,
            journal,
            rel,
            path,
            observed.mtime,
            FileUpdate::IfChanged,
            family,
            memory_original.as_ref(),
            &mut hides,
        ) {
            Ok(outcome) => outcome,
            Err(StoreError::Io(error)) => {
                crate::recovery::report_if_damage_text(journal, &error.to_string());
                report.skipped += 1;
                report.fail(Some(rel), Some(observed.mtime));
                if family == Family::Audio {
                    speech_failed = true;
                }
                report.warnings.push(crate::cli_detail::io_message(&error));
                continue;
            }
            Err(error) => return Err(error),
        };
        commit_scanned(tx, checkpoint)?;
        report.warnings.extend(outcome.warnings);
        match outcome.undecidable {
            Some(cause) => {
                if family == Family::Audio {
                    speech_failed = true;
                }
                report.undecided(rel, observed.mtime, cause);
            }
            None => report.indexed += 1,
        }
    }

    // Rows this pass knows it could not reconcile: a light scan keeps them for
    // a day where discovery found nothing. They keep the build out of Complete,
    // and so do the edge rows reconcile_edges keeps the same way.
    let retained_rows = retained_days.values().sum::<usize>();
    report.warnings.extend(
        retained_days
            .into_iter()
            .map(|(day, count)| retained_day_warning(&day, count)),
    );
    let mut removed_count = 0;
    for rel in &removed {
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let forgotten = delete_file_chunks(&tx, rel)?;
        tx.execute("DELETE FROM files WHERE path=?", [rel])?;
        let relisted = relist(&tx, journal, &forgotten)?;
        relisted.mark_for_reindex(&tx)?;
        report.warnings.extend(relisted.warnings);
        commit_scanned(tx, checkpoint)?;
        removed_count += 1;
    }
    report.removed = removed_count + invalid_memory_removed;
    report
        .warnings
        .extend(migrate_segment_aggregates(&mut conn, journal, checkpoint)?);

    let search_build = build_entity_search(journal)?;
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    index_entity_search_build(&tx, journal, &search_build, full)?;
    commit_scanned(tx, checkpoint)?;

    report.warnings.extend(migrate_chunk_classifications(
        &mut conn, journal, checkpoint,
    )?);

    let edge_report = reconcile_and_queue_edges(
        &mut conn,
        journal,
        prune_gone_days,
        (kind == PassKind::QueuedUpgrade).then_some(&discovered),
        kind.queued(),
        checkpoint,
    )?;
    report.edges_indexed = edge_report.indexed;
    report.edges_removed = edge_report.removed;
    report.edge_rows_inserted = edge_report.rows_inserted;
    let retained_rows = retained_rows + edge_report.retained;
    report.failed += edge_report.failures.len();
    report.failures.extend(edge_report.failures);
    report.warnings.extend(edge_report.warnings);
    // A full pass has tried every transcript, and another would fail on the same
    // ones. Each stays listed as failed, and any later scan tries it again.
    if (full || !speech_failed)
        && retained_rows == 0
        && !crate::generation::speech_transcripts_indexed(&conn)?
    {
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        crate::generation::mark_speech_transcripts_indexed(&tx)?;
        commit_scanned(tx, checkpoint)?;
    }
    // A pass that walked every discovered path, light or full, with no failed
    // file and no row left unreconciled leaves an index that matches the
    // journal. Other warnings are reported, not gating. Only a transition
    // writes, so an index that is already Complete pays no counts here.
    if report.failed == 0 && retained_rows == 0 {
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let already_complete = read_index_build_state(&tx)?
            .is_some_and(|state| state.state == IndexBuildLifecycle::Complete);
        if !already_complete {
            let files_count = tx.query_row("SELECT count(*) FROM files", [], |row| row.get(0))?;
            let chunks_count = tx.query_row("SELECT count(*) FROM chunks", [], |row| row.get(0))?;
            mark_index_build_complete(&tx, files_count, chunks_count)?;
        }
        commit_scanned(tx, checkpoint)?;
    }
    let (merge_steps_spent, merge_warning) = run_bounded_merge(&mut conn, checkpoint)?;
    report.merge_steps_spent = merge_steps_spent;
    if let Some(warning) = merge_warning {
        report.warnings.push(warning);
    }
    if prune_gone_days {
        crate::db::admit_scan_journal(checkpoint)?;
        crate::generation::note_journal_covered(&conn, kind == PassKind::QueuedUpgrade)?;
    }
    // The receipt is an observation for status and health; failing to record it
    // never fails the scan.
    if let Err(error) = record_scan_receipt(&mut conn, &report, full, checkpoint) {
        if matches!(
            error,
            StoreError::WriterAdmission {
                operation: "scan-journal",
                ..
            }
        ) {
            return Err(error);
        }
        log::warn!(target: "solstone::indexer", "scan receipt not recorded: {error}");
    }
    crate::word_search::advance(&mut conn, checkpoint, true);
    Ok(report)
}

fn record_scan_receipt(
    conn: &mut Connection,
    report: &ScanReport,
    full: bool,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<(), StoreError> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    record_scan(
        &tx,
        &ScanReceipt {
            finished_at_ms: now_ms(),
            full,
            indexed: report.indexed,
            removed: report.removed,
            skipped: report.skipped,
            failed: report.failed,
            warnings: report.warnings.len(),
            failures: report.failures.clone(),
            error: None,
            writer_version: WRITER_VERSION.to_owned(),
            retained_prune_guarded: report.retained_prune_guarded,
            gone_days: report.gone_days.gone,
            indexed_days: report.gone_days.indexed,
        },
    )?;
    if let Err(cause) = checkpoint() {
        drop(tx);
        return Err(StoreError::WriterAdmission {
            operation: "scan-journal",
            cause,
        });
    }
    tx.commit()?;
    Ok(())
}

/// A file a rebuild's turns will index.
#[derive(Debug)]
pub(crate) struct PlannedFile {
    rel: String,
    path: PathBuf,
    /// An upgrade reads it only while this day, which its rows depend on, still
    /// has the folder it was planned with.
    day: Option<String>,
}

/// What a whole-journal pass still has to index.
#[derive(Debug)]
pub(crate) enum TurnPlan {
    Files(VecDeque<PlannedFile>),
    /// The drain was told to stop.
    Stopped,
    /// An upgrade has to leave this index alone while its days are missing.
    WaitsForDays,
}

/// What a whole-journal pass still has to index, newest day first: every file
/// the pass would give a row whose stored time differs from the file's. Files
/// decided by their content while their time matches stay out, since those
/// checks belong to the pass. `lease` is taken only to read the index: walking
/// the journal needs no lease and holds up no save. For an upgrade's `pass`,
/// missing days are looked for before anything is marked or indexed.
pub(crate) fn plan_scan_turns(
    journal: &Path,
    pass: &solstone_core_indexer_todo::Entry,
    lease: &dyn Fn() -> Result<Option<IndexAdmission>, StoreError>,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<TurnPlan, StoreError> {
    let files = discover_indexable_files(journal)?;
    let upgrade;
    let db_stamps = {
        let Some(admission) = lease()? else {
            return Ok(TurnPlan::Stopped);
        };
        let mut conn = open_index_admitted(journal, &admission, checkpoint)?;
        upgrade = is_upgrade_pass(&conn, pass.rank(), pass.enqueued_ms)?;
        if upgrade && upgrade_waits_for_days(&conn, journal, &files, checkpoint)? {
            return Ok(TurnPlan::WaitsForDays);
        }
        mark_once_reindexes(&mut conn, journal, &files, false, checkpoint)?;
        load_file_stamps(&conn)?
    };
    let days: HashSet<String> = discovered_days(&files)
        .into_iter()
        .map(str::to_owned)
        .collect();
    let mut planned = Vec::new();
    for (rel, path) in files {
        if FileStamp::observe(&path, is_memory_note(&rel)).is_ok_and(|observed| {
            !db_stamps
                .get(&rel)
                .is_some_and(|stamp| stamp.matches(observed))
        }) && crate::status::eligible(&path, &rel)
        {
            let day = activity_day(&rel)
                .filter(|day| upgrade && days.contains(*day))
                .map(str::to_owned);
            planned.push(PlannedFile { rel, path, day });
        }
    }
    let today = solstone_core_time::day_key(jiff::ZonedDateTime::now().date());
    planned.sort_by(|a, b| {
        solstone_core_indexer_todo::sort_day(&b.rel, &today)
            .cmp(solstone_core_indexer_todo::sort_day(&a.rel, &today))
            .then_with(|| a.rel.cmp(&b.rel))
    });
    Ok(TurnPlan::Files(planned.into()))
}

/// How much a turn did.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct TurnReport {
    pub(crate) committed: usize,
}

/// Index planned files under one lease until `should_yield` says to stop. A
/// turn does only what a queued save would do, with state read fresh for each
/// file: it adds or replaces what that file holds. Whatever it can't index it
/// skips without a decision, and the pass that finishes the rebuild decides.
pub(crate) fn index_scan_turn(
    journal: &Path,
    plan: &mut VecDeque<PlannedFile>,
    admission: &IndexAdmission,
    checkpoint: &dyn Fn() -> Result<(), String>,
    limits: crate::todo::ScanLimits,
    should_yield: &dyn Fn() -> bool,
) -> Result<TurnReport, StoreError> {
    const CHECK_EVERY: std::time::Duration = std::time::Duration::from_millis(250);
    let mut conn = open_index_admitted(journal, admission, checkpoint)?;
    require_chunk_path_lookup(&conn)?;
    let mut report = TurnReport::default();
    let mut calendar_zone_readable: Option<bool> = None;
    let mut hides = HideCache::default();
    let mut attempted = 0;
    let mut last_check = std::time::Instant::now();
    while let Some(file) = plan.pop_front() {
        attempted += 1;
        if index_planned_file(
            &mut conn,
            journal,
            &file,
            &mut calendar_zone_readable,
            &mut hides,
            checkpoint,
        )? {
            report.committed += 1;
        }
        if attempted >= limits.min_turn_files
            && (attempted % limits.check_every_files == 0 || last_check.elapsed() >= CHECK_EVERY)
        {
            last_check = std::time::Instant::now();
            if should_yield() {
                break;
            }
        }
    }
    Ok(report)
}

/// Whether this file was indexed.
fn index_planned_file(
    conn: &mut Connection,
    journal: &Path,
    file: &PlannedFile,
    calendar_zone_readable: &mut Option<bool>,
    hides: &mut HideCache,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<bool, StoreError> {
    let (rel, path) = (file.rel.as_str(), file.path.as_path());
    let ContentResolution::Indexed(family) = resolve_content_shape(path, rel) else {
        return Ok(false);
    };
    let Ok(observed) = FileStamp::observe(path, is_memory_note(rel)) else {
        return Ok(false);
    };
    if file
        .day
        .as_deref()
        .is_some_and(|day| !day_still_there(journal, day))
        && !hides.may_hide_activity(journal, rel)
    {
        return Ok(false);
    }
    // A queued save got here first.
    if stored_file_stamp(conn, rel)?.is_some_and(|stamp| stamp.matches(observed)) {
        return Ok(false);
    }
    let memory_original = if family == Family::AgentMemory {
        let Ok(original) = read_memory_original(journal, rel) else {
            return Ok(false);
        };
        Some(original)
    } else {
        None
    };
    if family == Family::Calendar
        && !*calendar_zone_readable.get_or_insert_with(|| listing_zone(journal).is_ok())
    {
        return Ok(false);
    }
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    match ensure_file_current(
        &tx,
        journal,
        rel,
        path,
        observed.mtime,
        FileUpdate::IfChanged,
        family,
        memory_original.as_ref(),
        hides,
    ) {
        Ok(outcome) => {
            commit_scanned(tx, checkpoint)?;
            for warning in outcome.warnings {
                log::info!(target: "solstone::indexer", "{warning}");
            }
            if let Some(cause) = outcome.undecidable {
                log::warn!(target: "solstone::indexer", "{cause}");
            }
            Ok(true)
        }
        // Left for the finishing pass, which counts it. This is also how a full
        // disk arrives: an insert error surfaces as an unreadable file.
        Err(StoreError::Io(error)) => {
            crate::recovery::report_if_damage_text(journal, &error.to_string());
            Ok(false)
        }
        Err(error) => Err(error),
    }
}

/// Incrementally classify legacy paths. State advances only with the durable
/// replacement for that source; an unreadable named declaration is a durable
/// unclassified result, not a stalled cursor.
fn migrate_chunk_classifications(
    conn: &mut Connection,
    journal: &Path,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<Vec<solstone_core_cli_copy::MessageDetail>, StoreError> {
    let existing = read_chunk_classification_backfill(conn)?;
    if let Some(ref state) = existing
        && state.completed
    {
        let status = classify_one_batch_checked(
            conn,
            journal,
            ResumeCount::Preserve,
            Counts::Terminal,
            checkpoint,
        )?;
        if status.coverage_mismatch {
            return Ok(vec![solstone_core_cli_copy::MessageDetail::cardinal(
                "journal.cli.journal.indexer.classification.missing",
                [("missing", i64::try_from(status.missing).unwrap_or(i64::MAX))],
                format!(
                    "chunk classification coverage mismatch: {} missing rows",
                    status.missing
                ),
                [],
            )]);
        }
        return Ok(Vec::new());
    }

    let resume_target = match existing {
        Some(state) => ResumeCount::Set(state.resume_count + 1),
        None => ResumeCount::Set(0),
    };

    let mut current_resume = resume_target;
    for _ in 0..CHUNK_CLASSIFICATION_BACKFILL_BUDGET {
        let status = classify_one_batch_checked(
            conn,
            journal,
            current_resume,
            Counts::Terminal,
            checkpoint,
        )?;
        if status.stalled {
            let err = status
                .stalled_error
                .unwrap_or_else(|| "facet directory read failed".to_string());
            return Ok(vec![solstone_core_cli_copy::MessageDetail::message(
                "journal.cli.journal.indexer.classification.stall",
                [("err", &(err))],
            )]);
        }
        if status.completed || status.coverage_mismatch {
            if status.coverage_mismatch {
                return Ok(vec![solstone_core_cli_copy::MessageDetail::cardinal(
                    "journal.cli.journal.indexer.classification.missing",
                    [("missing", i64::try_from(status.missing).unwrap_or(i64::MAX))],
                    format!(
                        "chunk classification coverage mismatch: {} missing rows",
                        status.missing
                    ),
                    [],
                )]);
            }
            break;
        }
        current_resume = ResumeCount::Preserve;
    }
    Ok(Vec::new())
}

fn run_bounded_merge(
    conn: &mut Connection,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<(usize, Option<solstone_core_cli_copy::MessageDetail>), StoreError> {
    let tx = match conn.transaction_with_behavior(TransactionBehavior::Immediate) {
        Ok(tx) => tx,
        Err(error) => {
            return Ok((
                0,
                Some(solstone_core_cli_copy::MessageDetail::message(
                    "journal.cli.journal.indexer.merge.start",
                    [("error", &(error))],
                )),
            ));
        }
    };
    let mut steps_spent = 0;
    for _ in 0..MERGE_BUDGET {
        let before = tx.total_changes();
        if let Err(error) = tx.execute(
            "INSERT INTO chunks(chunks, rank) VALUES('merge', ?)",
            [MERGE_STEP],
        ) {
            return Ok((
                steps_spent,
                Some(solstone_core_cli_copy::MessageDetail::message(
                    "journal.cli.journal.indexer.merge.failed",
                    [("error", &(error))],
                )),
            ));
        }
        steps_spent += 1;
        if tx.total_changes() - before < 2 {
            break;
        }
    }
    if let Err(cause) = checkpoint() {
        drop(tx);
        return Err(StoreError::WriterAdmission {
            operation: "scan-journal",
            cause,
        });
    }
    match tx.commit() {
        Ok(()) => Ok((steps_spent, None)),
        Err(error) => Ok((
            steps_spent,
            Some(solstone_core_cli_copy::MessageDetail::message(
                "journal.cli.journal.indexer.merge.commit",
                [("error", &(error))],
            )),
        )),
    }
}

pub fn rescan_file(journal: &Path, input: &Path) -> Result<RescanFileStatus, StoreError> {
    let admission = IndexAdmission::acquire(journal, "rescan-file")?;
    rescan_file_admitted(
        journal,
        input,
        &admission,
        &mut HideCache::default(),
        &mut EdgeResolver::new(journal),
    )
}

/// Reconcile a hint against current disk state. An inconclusive stat error preserves cached rows.
///
/// `edges` is shared by every path one writer admission serves, so the people
/// are read once for all of them. A person changed meanwhile queues its own
/// check of the connections, and that check runs under a later admission.
pub(crate) fn reconcile_path_admitted(
    journal: &Path,
    rel: &str,
    admission: &IndexAdmission,
    checkpoint: &dyn Fn() -> Result<(), String>,
    hides: &mut HideCache,
    edges: &mut EdgeResolver,
) -> Result<&'static str, StoreError> {
    // As in a scan, nothing in a dot folder is indexed: a stopped facet merge
    // leaves copies of a facet in one.
    let outcome = if rel.split('/').any(|part| part.starts_with('.')) {
        "declined"
    } else {
        reconcile_source(journal, rel, admission, checkpoint, hides, edges)?
    };
    if outcome != "indexed" {
        prune_by_paths_admitted(journal, &[rel], admission, PruneOrigin::Reconciliation)?;
    }
    Ok(outcome)
}

/// Classify the current source. A directory walk can prune its declined
/// children together after indexing the files it accepts.
fn reconcile_source(
    journal: &Path,
    rel: &str,
    admission: &IndexAdmission,
    checkpoint: &dyn Fn() -> Result<(), String>,
    hides: &mut HideCache,
    edges: &mut EdgeResolver,
) -> Result<&'static str, StoreError> {
    let path = resolve_journal_path(journal, rel)?;
    match reconcile_metadata(&path) {
        Err(error) if path_is_absent_error(&error) => Ok("removed"),
        Err(error) => Err(error.into()),
        Ok(metadata) if metadata.is_dir() => {
            reconcile_directory_admitted(journal, rel, &path, admission, checkpoint, hides, edges)?;
            Ok("indexed")
        }
        Ok(metadata) if metadata.is_file() => {
            match rescan_file_admitted(journal, Path::new(rel), admission, hides, edges)? {
                RescanFileStatus::Indexed { .. } => Ok("indexed"),
                RescanFileStatus::Declined => Ok("declined"),
            }
        }
        Ok(_) => Ok("declined"),
    }
}

#[cfg(all(test, feature = "full-tests"))]
thread_local! {
    static RECONCILE_STAT_ERROR: std::cell::RefCell<Option<(PathBuf, std::io::ErrorKind)>> = const { std::cell::RefCell::new(None) };
}

fn reconcile_metadata(path: &Path) -> std::io::Result<fs::Metadata> {
    #[cfg(all(test, feature = "full-tests"))]
    if let Some(kind) = RECONCILE_STAT_ERROR.with(|fault| {
        fault
            .borrow()
            .as_ref()
            .and_then(|(target, kind)| (path == target).then_some(*kind))
    }) {
        return Err(std::io::Error::new(kind, "injected source stat error"));
    }
    fs::metadata(path)
}

#[cfg(all(test, feature = "full-tests"))]
pub(crate) fn with_reconcile_stat_error<T>(
    path: &Path,
    kind: std::io::ErrorKind,
    run: impl FnOnce() -> T,
) -> T {
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            RECONCILE_STAT_ERROR.with(|fault| *fault.borrow_mut() = None);
        }
    }
    RECONCILE_STAT_ERROR.with(|fault| *fault.borrow_mut() = Some((path.to_path_buf(), kind)));
    let _reset = Reset;
    run()
}

fn reconcile_directory_admitted(
    journal: &Path,
    rel: &str,
    directory: &Path,
    admission: &IndexAdmission,
    checkpoint: &dyn Fn() -> Result<(), String>,
    hides: &mut HideCache,
    edges: &mut EdgeResolver,
) -> Result<(), StoreError> {
    let mut prune = BTreeSet::new();
    let mut directories = vec![directory.to_path_buf()];
    while let Some(directory) = directories.pop() {
        for child in fs::read_dir(directory)? {
            crate::db::admit_scan_journal(checkpoint)?;
            let child = child?;
            if child.file_name().to_string_lossy().starts_with('.') {
                continue;
            }
            let metadata = child.file_type()?;
            if metadata.is_dir() {
                directories.push(child.path());
            } else if metadata.is_file() {
                let child_rel = relative_to_journal(journal, &child.path())
                    .ok_or_else(|| StoreError::OutsideJournal(child.path()))?;
                if reconcile_source(journal, &child_rel, admission, checkpoint, hides, edges)?
                    != "indexed"
                {
                    prune.insert(child_rel);
                }
            }
        }
    }
    // Rows can survive a directory move or a file removed from the destination.
    // Enumerate stored paths, then stat each; a permission error never prunes.
    if !crate::db::db_path(journal).try_exists()? {
        return Ok(());
    }
    let conn = open_index_admitted(journal, admission, checkpoint)?;
    let paired = rel
        .strip_prefix("chronicle/")
        .map(str::to_owned)
        .unwrap_or_else(|| format!("chronicle/{rel}"));
    // '/' and '0' are adjacent bytes. These ranges include only descendants
    // and use the path indexes; `chunks` itself has none on its path.
    let paths = {
        let range = "(path >= ?1 AND path < ?2) OR (path >= ?3 AND path < ?4)";
        let mut statement = conn.prepare(&format!(
            "SELECT path FROM files WHERE {range} UNION SELECT path FROM edge_files WHERE {range}
             UNION SELECT path FROM chunk_sources WHERE {range}"
        ))?;
        statement
            .query_map(
                params![
                    format!("{rel}/"),
                    format!("{rel}0"),
                    format!("{paired}/"),
                    format!("{paired}0")
                ],
                |row| row.get::<_, String>(0),
            )?
            .collect::<Result<Vec<_>, _>>()?
    };
    drop(conn);
    let dir_prefix = format!("{rel}/");
    let paired_prefix = format!("{paired}/");
    for path in paths {
        crate::db::admit_scan_journal(checkpoint)?;
        let suffix = path
            .strip_prefix(&dir_prefix)
            .or_else(|| path.strip_prefix(&paired_prefix))
            .expect("the range selects descendants");
        let current = format!("{rel}/{suffix}");
        // A declined file may have replaced a directory in an earlier index.
        if prune.contains(&current)
            || current
                .match_indices('/')
                .any(|(i, _)| prune.contains(&current[..i]))
        {
            continue;
        }
        match reconcile_metadata(&resolve_journal_path(journal, &current)?) {
            Err(error) if path_is_absent_error(&error) => {
                prune.insert(current);
            }
            Err(error) => return Err(error.into()),
            Ok(_) => {}
        }
    }
    if !prune.is_empty() {
        crate::db::admit_scan_journal(checkpoint)?;
        let targets = prune.iter().map(String::as_str).collect::<Vec<_>>();
        prune_by_paths_admitted(journal, &targets, admission, PruneOrigin::Reconciliation)?;
    }
    Ok(())
}

pub(crate) fn update_entity_search_admitted(
    journal: &Path,
    admission: &IndexAdmission,
) -> Result<(), StoreError> {
    let build = build_entity_search(journal)?;
    let mut conn = open_index_admitted(journal, admission, &|| Ok(()))?;
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    index_entity_search_build(&tx, journal, &build, false)?;
    tx.commit()?;
    Ok(())
}

pub(crate) fn rescan_file_admitted(
    journal: &Path,
    input: &Path,
    admission: &IndexAdmission,
    hides: &mut HideCache,
    edge_resolver: &mut EdgeResolver,
) -> Result<RescanFileStatus, StoreError> {
    check_test_seam("before-source");
    let (rel, path) = resolve_rescan_target(journal, input)?;
    let resolution = resolve_content_shape(&path, &rel);
    let edge_source = edge_source_for_rel(&rel)?;
    let family = match resolution {
        ContentResolution::Indexed(family) => Some(family),
        ContentResolution::Unindexed(_)
        | ContentResolution::IndexedElsewhere
        | ContentResolution::Unrecognized => None,
    };
    if family.is_none() && edge_source.is_none() {
        return Ok(RescanFileStatus::Declined);
    }
    // Nothing under a segment the owner deleted is indexed.
    if solstone_core_indexer::discovery::in_deleted_segment(journal, &rel) {
        return Ok(RescanFileStatus::Declined);
    }
    match fs::metadata(&path) {
        Ok(metadata) if metadata.is_file() => {}
        Ok(_) => return Ok(RescanFileStatus::Declined),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Err(StoreError::MissingFile(path));
        }
        Err(error) => return Err(error.into()),
    }
    let memory_original_res = if family == Some(Family::AgentMemory) {
        Some(read_memory_original(journal, &rel))
    } else {
        None
    };
    check_test_seam("after-memory-read");
    let mut conn = open_index_admitted(journal, admission, &|| Ok(()))?;
    require_chunk_path_lookup(&conn)?;
    let memory_original = match memory_original_res {
        Some(Ok(original)) => Some(original),
        Some(Err(OriginalRead::Unavailable { detail })) => {
            return Err(StoreError::MemoryOriginalUnavailable { path, detail });
        }
        Some(Err(_)) => {
            let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
            delete_file_chunks(&tx, &rel)?;
            tx.execute("DELETE FROM files WHERE path=?", [&rel])?;
            tx.commit()?;
            return Ok(RescanFileStatus::Declined);
        }
        None => None,
    };
    if edge_source.is_some() {
        edge_resolver.preflight_owner_timezone()?;
    }
    if family == Some(Family::Calendar) {
        // Existing rows stay as they are until the settings file can be read.
        listing_zone(journal)?;
    }
    let mtime = if family == Some(Family::AgentMemory) {
        memory_file_mtime_secs(&path)?
    } else {
        file_mtime_secs(&path)?
    };
    // Immediate, not deferred: this reads current state (ensure_file_current's
    // mtime comparison) before writing. A deferred transaction's read snapshot
    // can be invalidated by a concurrent committer between that read and this
    // transaction's write-lock upgrade, surfacing SQLITE_BUSY_SNAPSHOT even
    // under a configured busy_timeout (which only retries lock acquisition,
    // never a snapshot conflict). scan_journal's own per-file write loop
    // already uses Immediate for the identical reason.
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let mut warnings = Vec::new();
    if let Some(family) = family {
        let outcome = ensure_file_current(
            &tx,
            journal,
            &rel,
            &path,
            mtime,
            FileUpdate::Force,
            family,
            memory_original.as_ref(),
            hides,
        )?;
        warnings.extend(outcome.warnings);
        if let Some(cause) = outcome.undecidable {
            log::warn!(target: "solstone::indexer", "{cause}");
            warnings.push(cause);
        }
    }
    if edge_source.is_some() {
        let result = replace_edge_file_edges(&tx, journal, &rel, &path, mtime, edge_resolver)?;
        warnings.extend(result.warnings);
        if result.failed {
            return Err(StoreError::EdgeFileFailed(
                solstone_core_cli_copy::MessageDetail::joined(warnings, "; "),
            ));
        }
    }
    tx.commit()?;
    // An unfinished migration catches up here, a batch per file. A finished one
    // costs this keyed read: looking for rows a much older binary left behind
    // reads all of `chunks`, so only the scan looks.
    if !read_segment_aggregate_migration(&conn)?.is_some_and(|state| state.completed) {
        warnings.extend(migrate_segment_aggregates(&mut conn, journal, &|| Ok(()))?);
    }
    Ok(RescanFileStatus::Indexed { warnings })
}

/// Mark the edge files a change of entities, speakers, timezone or extractor
/// reaches, and say how many files wait to be refreshed.
pub(crate) fn invalidate_edges_admitted(
    journal: &Path,
    admission: &IndexAdmission,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<usize, StoreError> {
    let mut conn = open_index_admitted(journal, admission, checkpoint)?;
    let mut resolver = EdgeResolver::new(journal);
    resolver
        .preflight_owner_timezone()
        .map_err(|error| StoreError::Io(std::io::Error::other(error.to_string())))?;
    crate::edge_refresh::invalidate_edges(&mut conn, journal, &mut resolver, checkpoint)?;
    crate::edge_refresh::stale_edge_count(&conn)
}

/// Refresh stale edge files, newest day first, one per transaction, for at
/// most `budget`. What is left stays stale for the next slice.
pub(crate) fn refresh_edges_admitted(
    journal: &Path,
    admission: &IndexAdmission,
    checkpoint: &dyn Fn() -> Result<(), String>,
    budget: std::time::Duration,
) -> Result<EdgeRebuildReport, StoreError> {
    let mut conn = open_index_admitted(journal, admission, checkpoint)?;
    let mut resolver = EdgeResolver::new(journal);
    let mut report = EdgeRebuildReport::default();
    if let Err(error) = resolver.preflight_owner_timezone() {
        report.failed = 1;
        report
            .warnings
            .push(crate::cli_detail::edge_message(&error));
        return Ok(report);
    }
    let refresh = crate::edge_refresh::refresh_stale_edges(
        &mut conn,
        journal,
        &mut resolver,
        checkpoint,
        Some(budget),
    )?;
    report.files = refresh.refreshed;
    report.rows = refresh.rows_inserted;
    report.drops = refresh.drops;
    report.skipped = refresh.skipped;
    report.failed = refresh.failed.len();
    report.remaining = refresh.remaining;
    report.warnings = refresh.warnings;
    Ok(report)
}

/// How long `--rebuild-edges` holds the writer per slice before letting
/// queued work in.
pub(crate) const REBUILD_EDGE_SLICE: std::time::Duration = std::time::Duration::from_secs(5);

/// Bring every edge file current: first new, rewritten and removed files,
/// then stale files in slices that release the writer between them, so
/// newer work never waits long behind old days. A stop keeps what was done.
fn rebuild_edges_sliced(
    journal: &Path,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<EdgeRebuildReport, StoreError> {
    let admission = IndexAdmission::acquire_checked(journal, "rebuild-edges", checkpoint)?;
    let mut conn = open_index_admitted(journal, &admission, checkpoint)?;
    let scan = reconcile_edges_with(&mut conn, journal, false, checkpoint)?;
    drop(conn);
    drop(admission);
    let mut report = EdgeRebuildReport {
        files: scan.indexed,
        rows: scan.rows_inserted,
        drops: scan.drops,
        failed: scan.failures.len(),
        skipped: scan.skipped,
        warnings: scan.warnings,
        marked: scan.marked,
        remaining: scan.remaining,
    };
    // A new resolver for every slice. A hide between two of them can be checked
    // before the next one starts, and rows that one wrote from the entities as
    // they were would never be looked at again.
    while report.remaining > 0 {
        let admission = IndexAdmission::acquire_checked(journal, "rebuild-edges", checkpoint)?;
        let slice = refresh_edges_admitted(journal, &admission, checkpoint, REBUILD_EDGE_SLICE)?;
        drop(admission);
        report.files += slice.files;
        report.rows += slice.rows;
        report.drops += slice.drops;
        report.skipped += slice.skipped;
        report.warnings.extend(slice.warnings);
        report.remaining = slice.remaining;
        report.failed += slice.failed;
        if slice.files + slice.failed == 0 {
            break;
        }
        // Let a writer waiting on the lease in before the next slice.
        std::thread::sleep(std::time::Duration::from_millis(250));
    }
    Ok(report)
}

pub fn rebuild_edges(journal: &Path) -> Result<EdgeRebuildReport, StoreError> {
    rebuild_edges_sliced(journal, &|| Ok(()))
}

pub fn rebuild_edges_with_checkpoint(
    journal: &Path,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<EdgeRebuildReport, StoreError> {
    rebuild_edges_sliced(journal, checkpoint)
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(crate) struct EdgeProcessResult {
    pub(crate) rows_inserted: usize,
    pub(crate) drops: usize,
    pub(crate) failed: bool,
    /// Left as it was until what its facet keeps hidden can be read. Not a
    /// failure, which would hold back the file's own text and a whole build.
    pub(crate) waits: bool,
    pub(crate) invalid_segment: bool,
    pub(crate) warnings: Vec<solstone_core_cli_copy::MessageDetail>,
}

#[cfg(test)]
fn reconcile_edges(
    conn: &mut Connection,
    journal: &Path,
    full: bool,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<EdgeScanReport, StoreError> {
    reconcile_and_queue_edges(conn, journal, full, None, false, checkpoint)
}

/// `prune_gone_days` removes the rows of days discovery found nothing for, as
/// a full pass does; without it they are kept. They are also kept if one of the
/// days `seen` before has gone since.
fn reconcile_and_queue_edges(
    conn: &mut Connection,
    journal: &Path,
    prune_gone_days: bool,
    seen: Option<&HashSet<&str>>,
    hand_off_edges: bool,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<EdgeScanReport, StoreError> {
    let report = reconcile_edges_handing_off(
        conn,
        journal,
        prune_gone_days,
        seen,
        hand_off_edges,
        checkpoint,
    )?;
    if report.remaining > 0
        && let Err(error) = solstone_core_indexer_todo::enqueue_token(
            journal,
            solstone_core_indexer_todo::Token::Edges,
        )
    {
        log::warn!(target: "solstone::indexer", "connections refresh not queued: {error}");
    }
    Ok(report)
}

/// Bring new, rewritten and removed edge files current, and mark the files an
/// input change reached as stale; `report.remaining` says how many wait.
fn reconcile_edges_with(
    conn: &mut Connection,
    journal: &Path,
    full: bool,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<EdgeScanReport, StoreError> {
    reconcile_edges_handing_off(conn, journal, full, None, false, checkpoint)
}

fn reconcile_edges_handing_off(
    conn: &mut Connection,
    journal: &Path,
    prune_gone_days: bool,
    seen: Option<&HashSet<&str>>,
    hand_off_edges: bool,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<EdgeScanReport, StoreError> {
    let mut resolver = EdgeResolver::new(journal);
    let mut report = EdgeScanReport::default();
    if let Err(error) = resolver.preflight_owner_timezone() {
        report.failures.push(ScanFailure::default());
        report
            .warnings
            .push(crate::cli_detail::edge_message(&error));
        return Ok(report);
    }
    // Mark what entity, speaker, timezone or extractor changes reach before
    // reading mtimes, so a marked file is refreshed once, below, and not twice.
    // Files that need unreadable entities fail on their own; this says why.
    match crate::edge_refresh::invalidate_edges(conn, journal, &mut resolver, checkpoint) {
        Ok(invalidation) => report.marked = invalidation.marked,
        Err(error @ StoreError::WriterAdmission { .. }) => return Err(error),
        // Saying so only in a warning would leave a damaged file unnoticed.
        Err(error) if error.is_corruption() => return Err(error),
        Err(error) => report.warnings.push(error.diagnostic().context_slot(
            "journal.cli.journal.indexer.scan.connections.failed",
            "error",
            [],
        )),
    }

    let files = discover_edge_files(journal)?;
    // Asked after the listing, which would be missing them.
    let prune_gone_days = prune_gone_days
        && seen.is_none_or(|days| days.iter().all(|day| day_still_there(journal, day)));

    let db_mtimes = edge_file_mtimes(conn)?;
    let inputs = conn
        .prepare("SELECT path,version FROM speaker_edge_inputs")?
        .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?
        .collect::<Result<std::collections::HashMap<_, _>, _>>()?;
    let mut to_index = Vec::new();
    let mut unreadable = Vec::new();
    for (rel, path) in &files {
        let mtime = match file_mtime_secs(path) {
            Ok(mtime) => mtime,
            Err(error) => {
                if !is_not_found(&error) {
                    unreadable.push(ScanFailure {
                        path: Some(rel.clone()),
                        mtime: None,
                    });
                }
                continue;
            }
        };
        // A stale file waits for the bounded refresh below; its bytes are unchanged.
        // A speaker label file is current only while its recording's evidence
        // matches its stamp, so one that lost its stamp is indexed again.
        match db_mtimes.get(rel) {
            Some(&stored)
                if stored == STALE_EDGE_MTIME
                    || (stored == mtime
                        && (!rel.ends_with("/talents/speaker_labels.json")
                            || inputs.get(rel)
                                == solstone_core_indexer::activity_speech::edge_inputs(
                                    journal, rel,
                                )
                                .as_ref())) => {}
            _ => to_index.push((rel.clone(), path.clone(), mtime)),
        }
    }

    // A rebuild leaves its missing connection files to the bounded refresh: they
    // are marked stale here and refreshed in slices, so this pass doesn't hold
    // the writer for all of them. Files whose rows exist still come here.
    let mut handed_off = HashSet::new();
    if hand_off_edges {
        let missing = to_index
            .iter()
            .filter(|(rel, _, _)| !db_mtimes.contains_key(rel))
            .count();
        if missing > crate::todo::scan_turns_min() {
            let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
            for (rel, _, _) in &to_index {
                if !db_mtimes.contains_key(rel) {
                    tx.execute(
                        "REPLACE INTO edge_files(path, mtime) VALUES (?, ?)",
                        params![rel, STALE_EDGE_MTIME],
                    )?;
                    handed_off.insert(rel.clone());
                }
            }
            crate::db::admit_scan_journal(checkpoint)?;
            tx.commit()?;
            to_index.retain(|(rel, _, _)| !handed_off.contains(rel));
        }
    }

    // Edges follow file mtimes, and retired plan records stay in files that no
    // longer change. Re-extract those files once so their edges are dropped.
    let plans_rechecked = retired_plan_edges_rechecked(conn)?;
    if !plans_rechecked {
        for (rel, path) in &files {
            if handed_off.contains(rel) {
                continue;
            }
            let activity_file = rel.starts_with("facets/")
                && rel.contains("/activities/")
                && rel.ends_with(".jsonl");
            let event_file =
                rel.starts_with("facets/") && rel.contains("/events/") && rel.ends_with(".jsonl");
            if (event_file
                || (activity_file
                    && fs::read_to_string(path).is_ok_and(|text| text.contains("\"anticipated\""))))
                && !to_index.iter().any(|(queued, _, _)| queued == rel)
                && let Ok(mtime) = file_mtime_secs(path)
            {
                to_index.push((rel.clone(), path.clone(), mtime));
            }
        }
    }

    // Newest day first: when a pass stops early, recent days are current.
    to_index.sort_by(|(a, _, _), (b, _, _)| {
        (std::cmp::Reverse(day_of(a)), a).cmp(&(std::cmp::Reverse(day_of(b)), b))
    });

    report.failures.extend(unreadable);
    let (removed, retained_days) = removal_candidates(journal, &db_mtimes, &files, prune_gone_days);
    report.retained = retained_days.values().sum::<usize>();
    report.warnings.extend(
        retained_days
            .into_iter()
            .map(|(day, count)| retained_day_warning(&day, count)),
    );
    for (rel, path, mtime) in &to_index {
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let result = match replace_edge_file_edges(&tx, journal, rel, path, *mtime, &mut resolver) {
            Ok(result) => result,
            Err(error) => {
                tx.rollback()?;
                report.indexed += 1;
                report.failures.push(ScanFailure {
                    path: Some(rel.clone()),
                    mtime: Some(*mtime),
                });
                report.warnings.push(error.diagnostic().context_slot(
                    "journal.cli.journal.indexer.scan.edge.skip",
                    "error",
                    [("rel", &rel)],
                ));
                continue;
            }
        };
        report.indexed += 1;
        if result.failed {
            tx.rollback()?;
            report.failures.push(ScanFailure {
                path: Some(rel.clone()),
                mtime: Some(*mtime),
            });
            report.warnings.extend(result.warnings);
            continue;
        }
        crate::db::admit_scan_journal(checkpoint)?;
        tx.commit()?;
        report.rows_inserted += result.rows_inserted;
        report.drops += result.drops;
        report.skipped += usize::from(result.invalid_segment);
        report.warnings.extend(result.warnings);
    }
    for rel in &removed {
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        delete_edges_for_path(&tx, rel)?;
        crate::db::admit_scan_journal(checkpoint)?;
        tx.commit()?;
    }
    report.removed = removed.len();
    if !calendar_people_linked(conn)? {
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        match crate::calendar_schedule::relink_all_people(&tx, journal) {
            Ok(()) => {
                tx.execute(
                    "REPLACE INTO edge_files(path, mtime) VALUES (?, 1)",
                    [CALENDAR_PEOPLE_EDGES_PATH],
                )?;
                crate::db::admit_scan_journal(checkpoint)?;
                tx.commit()?;
            }
            Err(error) => {
                tx.rollback()?;
                report.warnings.push(error.diagnostic().context_slot(
                    "journal.cli.journal.indexer.scan.calendar.invites",
                    "error",
                    [],
                ));
            }
        }
    }
    if !plans_rechecked && report.failures.is_empty() {
        conn.execute(
            "REPLACE INTO edge_files(path, mtime) VALUES (?, ?)",
            params![RETIRED_PLAN_EDGES_PATH, RETIRED_PLAN_EDGES_VERSION],
        )?;
    }
    report.remaining = crate::edge_refresh::stale_edge_count(conn)?;
    Ok(report)
}

/// The `index_meta` key marking that event files holding retired schedule
/// plans were left for a scan to index again.
const RETIRED_EVENT_PLANS_META: &str = "retired_event_plans";

/// Leave for indexing the files a change of owner addresses or a newer indexing
/// rule reaches. Each is a no-op once done. A rebuild runs these before its
/// first turn, so the pass that finishes it doesn't index those files again.
fn mark_once_reindexes(
    conn: &mut Connection,
    journal: &Path,
    files: &BTreeMap<String, PathBuf>,
    queue_full_pass: bool,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<(), StoreError> {
    // Calendar text names the owner by their addresses, so new addresses mean
    // every calendar file is written again in this pass.
    let tx = conn.transaction_with_behavior(TransactionBehavior::Deferred)?;
    if crate::calendar::reindex_calendar_if_owner_changed(&tx, journal)? {
        commit_scanned(tx, checkpoint)?;
    } else {
        tx.rollback()?;
    }
    let tx = conn.transaction_with_behavior(TransactionBehavior::Deferred)?;
    if reindex_retired_event_plans_once(&tx, journal)? {
        commit_scanned(tx, checkpoint)?;
    } else {
        tx.rollback()?;
    }
    let tx = conn.transaction_with_behavior(TransactionBehavior::Deferred)?;
    let hidden = reindex_hidden_once(&tx, journal)?;
    let markdown = reindex_long_markdown_once(&tx, files)?;
    let notes = reindex_notes_once(&tx)?;
    // This reads everyone in the journal, so only the daily light scan does it.
    let left = if queue_full_pass {
        reindex_names_left_to_others(&tx, journal)?.len()
    } else {
        0
    };
    let briefings = reindex_briefing_summary_once(&tx)?;
    if hidden.is_some() || markdown.is_some() || notes.is_some() || left > 0 || briefings.is_some()
    {
        commit_scanned(tx, checkpoint)?;
    } else {
        tx.rollback()?;
    }
    let tables = reindex_table_introductions_once(conn, files, checkpoint)?;
    reclassify_refollowed_facets_once(conn, journal, checkpoint)?;
    // Too many for one light scan to carry: a full pass takes turns with
    // saves instead.
    if queue_full_pass
        && hidden.unwrap_or(0)
            + markdown.unwrap_or(0)
            + notes.unwrap_or(0)
            + tables
            + left
            + briefings.unwrap_or(0)
            > crate::todo::scan_turns_min()
        && !days_missing(conn, journal, files)?
        && let Err(error) = solstone_core_indexer_todo::enqueue_token(
            journal,
            solstone_core_indexer_todo::Token::ScanGuarded,
        )
    {
        log::warn!(target: "solstone::indexer", "full search pass not queued: {error}");
    }
    Ok(())
}

const BRIEFING_SUMMARY_META: &str = "briefing_summary_plain";

/// An index built before the daily summary dropped `needs_attention` and
/// `coverage_preamble` still carries those strings for historical briefing
/// files that never change on disk. Mark every indexed `morning_briefing.json`
/// once so the next scan indexes them through the current plain-summary
/// formatter.
fn reindex_briefing_summary_once(conn: &Connection) -> Result<Option<usize>, StoreError> {
    if conn
        .query_row(
            "SELECT 1 FROM index_meta WHERE key=?",
            [BRIEFING_SUMMARY_META],
            |_| Ok(()),
        )
        .optional()?
        .is_some()
    {
        return Ok(None);
    }
    let marked = conn.execute(
        "UPDATE files SET mtime=-1 WHERE path GLOB '[0-9][0-9][0-9][0-9][0-9][0-9][0-9][0-9]/talents/morning_briefing.json' AND mtime != -1",
        [],
    )?;
    conn.execute(
        "INSERT INTO index_meta(key, value) VALUES (?, '1')",
        [BRIEFING_SUMMARY_META],
    )?;
    Ok(Some(marked))
}

const LONG_MARKDOWN_META: &str = "long_markdown_split";

/// The old index has no per-file record of dropped lines. An overlong line
/// needs at least 2,049 bytes, so use the source size to avoid opening small
/// files. An oversized rendered block did leave a stub, even when rendering
/// expanded a small source. Find those candidates through FTS.
fn reindex_long_markdown_once(
    conn: &Connection,
    files: &BTreeMap<String, PathBuf>,
) -> Result<Option<usize>, StoreError> {
    if conn
        .query_row(
            "SELECT 1 FROM index_meta WHERE key=?",
            [LONG_MARKDOWN_META],
            |_| Ok(()),
        )
        .optional()?
        .is_some()
    {
        return Ok(None);
    }
    let paths = conn
        .prepare("SELECT path FROM files WHERE path GLOB '*.md' AND mtime != -1")?
        .query_map([], |row| row.get::<_, String>(0))?
        .collect::<Result<Vec<_>, _>>()?;
    let stub_paths = conn
        .prepare("SELECT DISTINCT path FROM chunks WHERE chunks MATCH ? AND path GLOB '*.md'")?
        .query_map(["\"content too large to index\""], |row| {
            row.get::<_, String>(0)
        })?
        .collect::<Result<HashSet<_>, _>>()?;

    let mut marked = 0;
    let mut all_read = true;
    for rel in paths {
        let Some(path) = files.get(&rel) else {
            continue;
        };
        let select = || -> std::io::Result<bool> {
            let has_stub = stub_paths.contains(&rel);
            let metadata = fs::metadata(path)?;
            if !metadata.is_file()
                || (!has_stub && metadata.len() <= LEGACY_MAX_LINE_CHARS as u64)
                || resolve_content_shape(path, &rel) != ContentResolution::Indexed(Family::Markdown)
            {
                return Ok(false);
            }
            let text = fs::read_to_string(path)?;
            Ok(text.split('\n').any(exceeds_legacy_line_limit)
                || (has_stub && has_oversized_chunk(&text)))
        };
        match select() {
            Ok(true) => {
                marked += conn.execute("UPDATE files SET mtime=-1 WHERE path=?", [&rel])?;
            }
            Ok(false) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => {
                all_read = false;
                log::warn!(target: "solstone::indexer", "Markdown reindex could not check {rel}: {error}");
            }
        }
    }
    if all_read {
        conn.execute(
            "INSERT INTO index_meta(key, value) VALUES (?, '1')",
            [LONG_MARKDOWN_META],
        )?;
    }
    Ok(Some(marked))
}

/// Older builds gave notes on people and things no day. Leave every file that
/// holds an undated one for this scan to index again, once. Says how many files
/// it left, or nothing once done.
fn reindex_notes_once(conn: &Connection) -> Result<Option<usize>, StoreError> {
    let first = conn.execute(
        "INSERT OR IGNORE INTO index_meta(key, value) VALUES (?, '1')",
        [META_NOTE_DAYS],
    )?;
    if first == 0 {
        return Ok(None);
    }
    Ok(Some(conn.execute(
        "UPDATE files SET mtime=-1 WHERE mtime != -1 AND path IN (\
         SELECT path FROM chunk_sources \
         WHERE path GLOB ? AND COALESCE(day, '')='')",
        [solstone_core_format::content::observation_path_glob()],
    )?))
}

/// Older builds could lose track of a facet that was merged or renamed more
/// than once, and stored its segments with no facet. If this journal has one,
/// have them sorted again, once. That is queued before it is marked, so a stop
/// in between only queues it twice, and nothing is marked while the record of
/// retired facets can't be read.
fn reclassify_refollowed_facets_once(
    conn: &Connection,
    journal: &Path,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<(), StoreError> {
    let marked = conn
        .query_row(
            "SELECT 1 FROM index_meta WHERE key=?",
            [META_RETIRED_FACETS],
            |_| Ok(()),
        )
        .optional()?
        .is_some();
    if marked {
        return Ok(());
    }
    let queued = crate::classification::retired_facets_lead_elsewhere(journal).and_then(|lead| {
        if lead {
            solstone_core_indexer_todo::enqueue_token(
                journal,
                solstone_core_indexer_todo::Token::Reclassify,
            )?;
        }
        Ok(())
    });
    if let Err(error) = queued {
        log::warn!(target: "solstone::indexer", "retired facets not checked: {error}");
        return Ok(());
    }
    crate::db::admit_scan_journal(checkpoint)?;
    conn.execute(
        "REPLACE INTO index_meta(key, value) VALUES (?, '1')",
        [META_RETIRED_FACETS],
    )?;
    Ok(())
}

/// How many Markdown files the check for lost introductions reads between
/// commits.
const TABLE_INTRODUCTIONS_STEP: usize = 512;

/// What the check for lost introductions keeps while it isn't done: this, then
/// the last path it read.
const TABLE_INTRODUCTIONS_AFTER: &str = "after:";

/// Older builds left out the paragraph that introduces a table with no rows,
/// and nothing in the index shows which notes lost one. Read each indexed
/// Markdown file once and leave those for this scan to index again. That can
/// take a while, so it commits as it goes: a check that is stopped goes on from
/// its last commit. A file that can't be read is left for the scan to try again
/// by itself, so it never holds up the rest. Says how many files it left.
fn reindex_table_introductions_once(
    conn: &mut Connection,
    files: &BTreeMap<String, PathBuf>,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<usize, StoreError> {
    let mut progress = conn
        .query_row(
            "SELECT value FROM index_meta WHERE key=?",
            [META_TABLE_INTRODUCTIONS],
            |row| row.get::<_, String>(0),
        )
        .optional()?
        .unwrap_or_default();
    let mut left = 0;
    while progress != "1" {
        let after = progress
            .strip_prefix(TABLE_INTRODUCTIONS_AFTER)
            .unwrap_or_default();
        let paths = conn
            .prepare(
                "SELECT path FROM files WHERE path > ? AND path GLOB '*.md' AND mtime != -1 \
                 ORDER BY path LIMIT ?",
            )?
            .query_map(params![after, TABLE_INTRODUCTIONS_STEP as i64], |row| {
                row.get::<_, String>(0)
            })?
            .collect::<Result<Vec<_>, _>>()?;
        let mut leave = Vec::new();
        for rel in &paths {
            crate::db::admit_scan_journal(checkpoint)?;
            // One that is away, on a disk that isn't there now, is read again
            // if it comes back.
            let Some(path) = files.get(rel) else {
                leave.push(rel);
                continue;
            };
            match fs::read_to_string(path) {
                Ok(text) => {
                    if introduces_an_empty_table(&text)
                        && resolve_content_shape(path, rel)
                            == ContentResolution::Indexed(Family::Markdown)
                    {
                        leave.push(rel);
                    }
                }
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => {
                    log::warn!(target: "solstone::indexer", "Markdown reindex could not check {rel}: {error}");
                    leave.push(rel);
                }
            }
        }
        progress = match paths.last() {
            Some(last) if paths.len() == TABLE_INTRODUCTIONS_STEP => {
                format!("{TABLE_INTRODUCTIONS_AFTER}{last}")
            }
            _ => "1".to_owned(),
        };
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        for rel in leave {
            left += tx.execute("UPDATE files SET mtime=-1 WHERE path=?", [rel])?;
        }
        tx.execute(
            "REPLACE INTO index_meta(key, value) VALUES (?, ?)",
            params![META_TABLE_INTRODUCTIONS, progress],
        )?;
        commit_scanned(tx, checkpoint)?;
    }
    Ok(left)
}

/// The `index_meta` key marking that what hides kept in search before hides
/// were left out of it was left for a scan to index again.
const HIDES_META: &str = "hides_left_out";

/// An index written before hides were left out of search still holds what
/// they hide, and the files that say so may never change again. Once per
/// index, leave for this scan to index again: each activity day file with a
/// hidden record, with its connections, the outputs of those records, and
/// every entity file of a facet with a detached link (a hidden person's notes
/// and the detections their names hide). The files are only read. A file that
/// cannot be read leaves the mark unset, so a later scan looks again. Says how
/// many files it left, or nothing once done.
fn reindex_hidden_once(conn: &Connection, journal: &Path) -> Result<Option<usize>, StoreError> {
    let marked = conn
        .query_row("SELECT 1 FROM index_meta WHERE key=?", [HIDES_META], |_| {
            Ok(())
        })
        .optional()?
        .is_some();
    if marked {
        return Ok(None);
    }
    let stored = |glob: &str| -> Result<Vec<String>, StoreError> {
        Ok(conn
            .prepare("SELECT path FROM files WHERE path GLOB ? AND mtime != -1")?
            .query_map([glob], |row| row.get::<_, String>(0))?
            .collect::<Result<Vec<_>, _>>()?)
    };
    let mut every_file_read = true;
    let mut leave = BTreeSet::new();
    // Activity day files, and the ids of their hidden records by facet and day.
    let mut hidden_ids: BTreeMap<(String, String), HashSet<String>> = BTreeMap::new();
    for rel in stored("facets/*/activities/*.jsonl")? {
        let parts: Vec<&str> = rel.split('/').collect();
        let ["facets", facet, "activities", file] = parts.as_slice() else {
            continue;
        };
        let Some(day) = file.strip_suffix(".jsonl") else {
            continue;
        };
        let text = match resolve_journal_path(journal, &rel).map(fs::read_to_string) {
            Ok(Ok(text)) => text,
            Ok(Err(error)) if error.kind() == std::io::ErrorKind::NotFound => continue,
            _ => {
                every_file_read = false;
                continue;
            }
        };
        if !text.contains("\"hidden\"") {
            continue;
        }
        let ids: HashSet<String> = solstone_core_format::content::parse_jsonl_objects(&text)
            .iter()
            .filter(|record| solstone_core_format::content::is_hidden_activity(record))
            .map(|record| {
                record
                    .get("id")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or_default()
                    .to_owned()
            })
            .collect();
        if ids.is_empty() {
            continue;
        }
        conn.execute(
            "UPDATE edge_files SET mtime=? WHERE path=?",
            params![STALE_EDGE_MTIME, &rel],
        )?;
        leave.insert(rel.clone());
        hidden_ids.insert(((*facet).to_owned(), day.to_owned()), ids);
    }
    for rel in stored("facets/*/activities/*/*/*.md")? {
        let parts: Vec<&str> = rel.split('/').collect();
        if let ["facets", facet, "activities", day, id, _] = parts.as_slice()
            && hidden_ids
                .get(&((*facet).to_owned(), (*day).to_owned()))
                .is_some_and(|ids| ids.contains(*id))
        {
            leave.insert(rel);
        }
    }
    // Entity files, by facet, where the facet has a detached link.
    let mut entity_files: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for rel in stored("facets/*/entities/*")? {
        if let Some(facet) = rel.split('/').nth(1) {
            entity_files.entry(facet.to_owned()).or_default().push(rel);
        }
    }
    for (facet, files) in entity_files {
        if facet_may_hide_entities(journal, &facet) {
            leave.extend(files);
        }
    }
    for rel in &leave {
        conn.execute("UPDATE files SET mtime=-1 WHERE path=?", [rel])?;
    }
    if every_file_read {
        conn.execute(
            "REPLACE INTO index_meta(key, value) VALUES (?, '1')",
            [HIDES_META],
        )?;
    }
    Ok(Some(leave.len()))
}

/// The `index_meta` key, by facet, of the names that the people hidden there
/// left to others when its days were last left for indexing.
const LEFT_TO_OTHERS_META: &str = "names_left_to_others:";

/// Raise this when the same people hide other names than before, so that each
/// facet's days are indexed again once.
const LEFT_TO_OTHERS_RULE: u32 = 1;

/// Leave for indexing again each facet's days of detected names when other
/// names than before are hidden with the people hidden there: someone else was
/// saved under one, or is gone, or an older build hid more. No file of the
/// facet changes then. A facet whose hides can't be read keeps what it has, and
/// so does each one while the journal's people can't be. Says which days it
/// left.
pub(crate) fn reindex_names_left_to_others(
    conn: &Connection,
    journal: &Path,
) -> Result<Vec<String>, StoreError> {
    let stored = conn
        .prepare("SELECT path FROM files WHERE path GLOB 'facets/*/entities/[0-9]*.jsonl'")?
        .query_map([], |row| row.get::<_, String>(0))?
        .collect::<Result<Vec<_>, _>>()?;
    let mut days: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for rel in stored {
        let facet = match rel.split('/').collect::<Vec<_>>()[..] {
            ["facets", facet, "entities", _] => facet.to_owned(),
            _ => continue,
        };
        days.entry(facet).or_default().push(rel);
    }
    let guards = std::cell::OnceCell::new();
    let mut left = Vec::new();
    for (facet, days) in days {
        let hides = match solstone_core_entity::hidden_names::facet_hidden_keys(journal, &facet) {
            Ok(hides) => hides,
            Err(error) => {
                // A path can hold a name, so say only which kind of file it is.
                log::warn!(
                    target: "solstone::indexer",
                    "a facet's days are not checked for hidden names: {} can't be read",
                    error.what()
                );
                continue;
            }
        };
        if !hides.hides_a_person() {
            continue;
        }
        let guards = match guards
            .get_or_init(|| solstone_core_entity::load_journal_polite_guards(journal))
        {
            Ok(guards) => guards,
            Err(error) => {
                log::warn!(
                    target: "solstone::indexer",
                    "days are not checked for hidden names: people can't be listed: {error}"
                );
                break;
            }
        };
        // A digest, so that no hidden name is kept in the index.
        let names = format!("{:?}", (LEFT_TO_OTHERS_RULE, hides.left_to_others(guards)));
        let digest = <sha2::Sha256 as sha2::Digest>::digest(names);
        let changed = conn.execute(
            "INSERT INTO index_meta(key, value) VALUES (?, ?) ON CONFLICT(key) DO UPDATE \
             SET value=excluded.value WHERE value!=excluded.value",
            params![
                format!("{LEFT_TO_OTHERS_META}{facet}"),
                format!("{digest:x}")
            ],
        )?;
        if changed == 0 {
            continue;
        }
        for rel in &days {
            conn.execute("UPDATE files SET mtime=-1 WHERE path=?", [rel])?;
        }
        left.extend(days);
    }
    Ok(left)
}

/// [`reindex_names_left_to_others`] once an entity changed.
pub(crate) fn mark_names_left_to_others_admitted(
    journal: &Path,
    admission: &IndexAdmission,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<Vec<String>, StoreError> {
    let mut conn = open_index_admitted(journal, admission, checkpoint)?;
    let tx = conn.transaction_with_behavior(TransactionBehavior::Deferred)?;
    let left = reindex_names_left_to_others(&tx, journal)?;
    commit_scanned(tx, checkpoint)?;
    Ok(left)
}

/// Whether some link in the facet is detached, or can't be read: only those
/// can be a hidden entity's.
fn facet_may_hide_entities(journal: &Path, facet: &str) -> bool {
    let dirs = solstone_core_entity::facet_links::LinkDirs::for_facet(journal, facet);
    let Ok(folders) = dirs.link_folders() else {
        return true;
    };
    folders.iter().any(|folder| match dirs.read_link(folder) {
        Ok(None) => false,
        Ok(Some(link)) => link.detached(),
        Err(_) => true,
    })
}

/// An index written before retired schedule plans stopped being indexed still
/// holds their entries, and the files that carry them no longer change. Once
/// per index, leave each such event file for this scan to index again, the way
/// a calendar owner change does. The files themselves are only read. A file
/// that cannot be read leaves the mark unset, so a later scan looks again.
fn reindex_retired_event_plans_once(conn: &Connection, journal: &Path) -> Result<bool, StoreError> {
    let marked = conn
        .query_row(
            "SELECT 1 FROM index_meta WHERE key=?",
            [RETIRED_EVENT_PLANS_META],
            |_| Ok(()),
        )
        .optional()?
        .is_some();
    if marked {
        return Ok(false);
    }
    let paths = conn
        .prepare(
            "SELECT path FROM files WHERE path GLOB 'facets/*/events/*.jsonl' AND mtime != -1",
        )?
        .query_map([], |row| row.get::<_, String>(0))?
        .collect::<Result<Vec<_>, _>>()?;
    let mut every_file_read = true;
    for rel in paths {
        let text = match resolve_journal_path(journal, &rel).map(fs::read_to_string) {
            Ok(Ok(text)) => text,
            Ok(Err(error)) if error.kind() == std::io::ErrorKind::NotFound => continue,
            _ => {
                every_file_read = false;
                continue;
            }
        };
        if holds_retired_event_plan(&text) {
            conn.execute("UPDATE files SET mtime=-1 WHERE path=?", [&rel])?;
        }
    }
    if every_file_read {
        conn.execute(
            "REPLACE INTO index_meta(key, value) VALUES (?, '1')",
            [RETIRED_EVENT_PLANS_META],
        )?;
    }
    Ok(true)
}

fn holds_retired_event_plan(text: &str) -> bool {
    text.contains("\"schedule\"")
        && text.lines().any(|line| {
            serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(line.trim())
                .is_ok_and(|record| solstone_core_format::content::is_retired_event_plan(&record))
        })
}

/// Marks that files holding retired plan records had their edges re-extracted.
const RETIRED_PLAN_EDGES_PATH: &str = "edges:retired-plans";
// Version 1 covered activity plans; version 2 also covers legacy schedule events.
const RETIRED_PLAN_EDGES_VERSION: i64 = 2;

/// Marks that the people on every listed calendar event have been linked.
/// Calendar notes indexed before people links existed get theirs once.
pub(crate) const CALENDAR_PEOPLE_EDGES_PATH: &str = "edges:calendar-people";

pub(crate) fn calendar_people_linked(conn: &Connection) -> Result<bool, StoreError> {
    Ok(conn
        .query_row(
            "SELECT 1 FROM edge_files WHERE path = ?",
            [CALENDAR_PEOPLE_EDGES_PATH],
            |_| Ok(()),
        )
        .optional()?
        .is_some())
}

fn retired_plan_edges_rechecked(conn: &Connection) -> Result<bool, StoreError> {
    Ok(conn
        .query_row(
            "SELECT 1 FROM edge_files WHERE path = ? AND mtime >= ?",
            params![RETIRED_PLAN_EDGES_PATH, RETIRED_PLAN_EDGES_VERSION],
            |_| Ok(()),
        )
        .optional()?
        .is_some())
}

/// Bring one edge file's rows, lookups and mtime current, inside the caller's
/// transaction. Rows that come out the same are left as they are.
pub(crate) fn replace_edge_file_edges(
    conn: &Connection,
    journal: &Path,
    rel: &str,
    path: &Path,
    mtime: i64,
    resolver: &mut EdgeResolver,
) -> Result<EdgeProcessResult, StoreError> {
    let generation = solstone_core_indexer::activity_speech::edge_inputs(journal, rel);
    let result = process_edge_file(conn, journal, rel, path, resolver)?;
    if result.waits {
        // A time no file has, so the next scan tries it again.
        replace_edge_file_mtime(conn, rel, 0)?;
    } else if !result.failed {
        if let Some(version) = generation {
            conn.execute(
                "REPLACE INTO speaker_edge_inputs(path,version) VALUES (?,?)",
                params![rel, version],
            )?;
        } else {
            conn.execute("DELETE FROM speaker_edge_inputs WHERE path=?", [rel])?;
        }
        replace_edge_file_mtime(conn, rel, mtime)?;
    }
    Ok(result)
}

fn process_edge_file(
    conn: &Connection,
    journal: &Path,
    rel: &str,
    path: &Path,
    resolver: &mut EdgeResolver,
) -> Result<EdgeProcessResult, StoreError> {
    resolver.begin_file();
    let extracted = extract_file_edges(journal, rel, path, resolver);
    let drops = resolver.drops();
    let extracted = match extracted {
        Ok(extracted) => extracted,
        Err(error) => {
            let waits = matches!(error, EdgeError::HiddenNames(_));
            return Ok(EdgeProcessResult {
                drops,
                failed: !waits,
                waits,
                warnings: vec![crate::cli_detail::edge_message(&error).context_slot(
                    "journal.cli.journal.indexer.scan.edge.skip",
                    "error",
                    [("rel", &rel)],
                )],
                ..EdgeProcessResult::default()
            });
        }
    };
    let (rows, warnings, invalid_segment) = match &extracted.invalid_segment {
        Some(segment) => (
            &[][..],
            vec![solstone_core_cli_copy::MessageDetail::message(
                "journal.cli.journal.indexer.scan.invalid.segment",
                [("rel", &(rel)), ("segment", &(segment))],
            )],
            true,
        ),
        None => (&extracted.rows[..], extracted.warnings.clone(), false),
    };
    let rows_inserted = if stored_edges_match(conn, rel, rows)? {
        0
    } else {
        conn.execute("DELETE FROM edges WHERE path=?", [rel])?;
        match insert_normalized_edges(conn, rows) {
            Ok(inserted) => inserted,
            Err(error) => {
                return Ok(EdgeProcessResult {
                    drops,
                    failed: true,
                    warnings: vec![error.diagnostic().context_slot(
                        "journal.cli.journal.indexer.scan.edge.skip",
                        "error",
                        [("rel", &rel)],
                    )],
                    ..EdgeProcessResult::default()
                });
            }
        }
    };
    replace_edge_lookups(conn, rel, &extracted.lookups)?;
    Ok(EdgeProcessResult {
        rows_inserted,
        drops,
        invalid_segment,
        warnings,
        ..EdgeProcessResult::default()
    })
}

/// One edge row as SQLite stores it, comparable across fresh and stored rows.
fn edge_row_key(values: [SqlValue; 14]) -> String {
    format!("{values:?}")
}

fn normalized_edge_key(row: &NormalizedEdge) -> String {
    edge_row_key([
        SqlValue::Text(row.src.clone()),
        SqlValue::Text(row.dst.clone()),
        SqlValue::Text(row.kind.clone()),
        SqlValue::Integer(row.directed),
        edge_value_to_sql(&row.src_name),
        edge_value_to_sql(&row.dst_name),
        row.day.clone().map_or(SqlValue::Null, SqlValue::Text),
        row.facet.clone().map_or(SqlValue::Null, SqlValue::Text),
        SqlValue::Text(row.source.clone()),
        SqlValue::Text(row.path.clone()),
        row.anchor.clone().map_or(SqlValue::Null, SqlValue::Text),
        edge_value_to_sql(&row.label),
        edge_value_to_sql(&row.ts),
        SqlValue::Integer(row.weight),
    ])
}

/// Whether `path`'s stored rows are exactly `rows`, so a refresh need not
/// rewrite them.
fn stored_edges_match(
    conn: &Connection,
    path: &str,
    rows: &[NormalizedEdge],
) -> Result<bool, StoreError> {
    let mut statement = conn.prepare_cached(
        "SELECT src, dst, kind, directed, src_name, dst_name, day, facet, source, path, anchor, label, ts, weight \
         FROM edges WHERE path=?",
    )?;
    let mut stored = statement
        .query_map([path], |row| {
            let mut values: [SqlValue; 14] = std::array::from_fn(|_| SqlValue::Null);
            for (index, value) in values.iter_mut().enumerate() {
                *value = row.get(index)?;
            }
            Ok(edge_row_key(values))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    if stored.len() != rows.len() {
        return Ok(false);
    }
    let mut fresh = rows.iter().map(normalized_edge_key).collect::<Vec<_>>();
    stored.sort_unstable();
    fresh.sort_unstable();
    Ok(stored == fresh)
}

fn replace_edge_lookups(
    conn: &Connection,
    path: &str,
    lookups: &[EdgeLookup],
) -> Result<(), StoreError> {
    conn.prepare_cached("DELETE FROM edge_lookups WHERE path=?")?
        .execute([path])?;
    let mut insert = conn.prepare_cached(
        "INSERT INTO edge_lookups(path, facet, confident, name, entity_id) VALUES (?, ?, ?, ?, ?)",
    )?;
    for lookup in lookups {
        insert.execute(params![
            path,
            lookup.facet,
            lookup.mode.to_sql(),
            lookup.name,
            lookup.entity_id
        ])?;
    }
    Ok(())
}

fn edge_file_mtimes(conn: &Connection) -> Result<BTreeMap<String, i64>, StoreError> {
    let mut statement = conn.prepare(
        "SELECT path, mtime FROM edge_files WHERE path NOT LIKE 'edges:%' ORDER BY path",
    )?;
    let rows = statement.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
    })?;
    let mut mtimes = BTreeMap::new();
    for row in rows {
        let (path, mtime) = row?;
        mtimes.insert(path, mtime);
    }
    Ok(mtimes)
}

pub(crate) fn delete_edges_for_path(conn: &Connection, path: &str) -> Result<usize, StoreError> {
    let deleted = conn.execute("DELETE FROM edges WHERE path=?", [path])?;
    conn.execute("DELETE FROM edge_lookups WHERE path=?", [path])?;
    conn.execute("DELETE FROM speaker_edge_inputs WHERE path=?", [path])?;
    if path != EDGES_SCHEMA_PATH {
        conn.execute("DELETE FROM edge_files WHERE path=?", [path])?;
    }
    Ok(deleted)
}

fn replace_edge_file_mtime(conn: &Connection, rel: &str, mtime: i64) -> Result<(), StoreError> {
    conn.execute(
        "REPLACE INTO edge_files(path, mtime) VALUES (?, ?)",
        params![rel, mtime],
    )?;
    Ok(())
}

fn insert_normalized_edges(
    conn: &Connection,
    rows: &[NormalizedEdge],
) -> Result<usize, StoreError> {
    if rows.is_empty() {
        return Ok(0);
    }
    insert_normalized_edges_inner(conn, rows)?;
    Ok(rows.len())
}

fn insert_normalized_edges_inner(
    conn: &Connection,
    rows: &[NormalizedEdge],
) -> Result<(), StoreError> {
    for row in rows {
        let src_name = edge_value_to_sql(&row.src_name);
        let dst_name = edge_value_to_sql(&row.dst_name);
        let label = edge_value_to_sql(&row.label);
        let ts = edge_value_to_sql(&row.ts);
        conn.execute(
            "INSERT INTO edges(src, dst, kind, directed, src_name, dst_name, day, facet, source, path, anchor, label, ts, weight) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            params![
                row.src.as_str(),
                row.dst.as_str(),
                row.kind.as_str(),
                row.directed,
                src_name,
                dst_name,
                row.day.as_deref(),
                row.facet.as_deref(),
                row.source.as_str(),
                row.path.as_str(),
                row.anchor.as_deref(),
                label,
                ts,
                row.weight,
            ],
        )?;
    }
    Ok(())
}

fn edge_value_to_sql(value: &EdgeValue) -> SqlValue {
    match value {
        EdgeValue::Null => SqlValue::Null,
        EdgeValue::Text(value) => SqlValue::Text(value.clone()),
        EdgeValue::Int(value) => SqlValue::Integer(*value),
        EdgeValue::Float(value) => SqlValue::Real(*value),
    }
}

/// How the index tells whether a file changed since it was indexed. The scan
/// and the read-only status both compare it, so they agree on what is waiting.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct FileStamp {
    pub(crate) mtime: i64,
    /// `None` for an agent-memory note, whose time also covers its sidecars,
    /// and for a row written before sizes were recorded.
    pub(crate) size: Option<i64>,
}

impl FileStamp {
    /// The stamp of a file on disk now.
    pub(crate) fn observe(path: &Path, memory_note: bool) -> Result<Self, StoreError> {
        if memory_note {
            return Ok(Self {
                mtime: memory_file_mtime_secs(path)?,
                size: None,
            });
        }
        let (mtime, size) = file_mtime_and_size(path)?;
        Ok(Self {
            mtime,
            size: Some(size),
        })
    }

    /// The same time, and the same size where both sides have one.
    pub(crate) fn matches(self, observed: Self) -> bool {
        self.mtime == observed.mtime
            && match (self.size, observed.size) {
                (Some(stored), Some(observed)) => stored == observed,
                _ => true,
            }
    }
}

/// Every indexed file's stored stamp. The status opens an index read-only, so
/// it can meet one from before `files` had a size column.
pub(crate) fn load_file_stamps(
    conn: &Connection,
) -> Result<BTreeMap<String, FileStamp>, StoreError> {
    let size = if crate::db::files_has_column(conn, "size")? {
        "size"
    } else {
        "NULL"
    };
    let mut statement = conn.prepare(&format!(
        "SELECT path, mtime, {size} FROM files WHERE path NOT LIKE 'entity_search:%'"
    ))?;
    let rows = statement.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            FileStamp {
                mtime: row.get(1)?,
                size: row.get(2)?,
            },
        ))
    })?;
    let mut stamps = BTreeMap::new();
    for row in rows {
        let (path, stamp) = row?;
        stamps.insert(path, stamp);
    }
    Ok(stamps)
}

fn stored_file_stamp(conn: &Connection, rel: &str) -> Result<Option<FileStamp>, StoreError> {
    Ok(conn
        .query_row("SELECT mtime, size FROM files WHERE path=?", [rel], |row| {
            Ok(FileStamp {
                mtime: row.get(0)?,
                size: row.get(1)?,
            })
        })
        .optional()?)
}

enum SegmentMigrationOutcome {
    Complete(Vec<solstone_core_cli_copy::MessageDetail>),
    Blocked(solstone_core_cli_copy::MessageDetail),
}

/// Retire legacy aggregate rows without ever making a live segment invisible.
/// Each segment transitions in its own transaction: current talent children are
/// ensured first, then its aggregate rows and cursor update commit together.
fn migrate_segment_aggregates(
    conn: &mut Connection,
    journal: &Path,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<Vec<solstone_core_cli_copy::MessageDetail>, StoreError> {
    let mut state = read_segment_aggregate_migration(conn)?.unwrap_or_else(|| {
        crate::db::SegmentAggregateMigration {
            cursor: String::new(),
            completed: false,
        }
    });
    let mut warnings = Vec::new();

    if state.completed {
        if !has_legacy_segment_aggregates(conn)? {
            return Ok(warnings);
        }
        state.cursor.clear();
        state.completed = false;
        // Durable before the first segment, which may block: the per-file path
        // only resumes a migration it can see is unfinished.
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        crate::db::admit_scan_journal(checkpoint)?;
        write_segment_aggregate_migration(&tx, "", false)?;
        tx.commit()?;
    }

    for _ in 0..SEGMENT_AGGREGATE_MIGRATION_BUDGET {
        let paths = legacy_segment_aggregate_paths(conn, &state.cursor)?;
        if paths.is_empty() {
            if !has_legacy_segment_aggregates(conn)? {
                let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
                crate::db::admit_scan_journal(checkpoint)?;
                write_segment_aggregate_migration(&tx, "", true)?;
                tx.commit()?;
                break;
            }
            state.cursor.clear();
            let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
            crate::db::admit_scan_journal(checkpoint)?;
            write_segment_aggregate_migration(&tx, "", false)?;
            tx.commit()?;
            continue;
        }
        for rel_segment in paths {
            match migrate_segment_aggregate(conn, journal, &rel_segment, checkpoint) {
                Ok(SegmentMigrationOutcome::Complete(mut segment_warnings)) => {
                    warnings.append(&mut segment_warnings);
                    state.cursor = rel_segment;
                }
                Ok(SegmentMigrationOutcome::Blocked(warning)) => {
                    warnings.push(warning);
                    return Ok(warnings);
                }
                Err(error) => return Err(error),
            }
        }
    }
    Ok(warnings)
}

fn has_legacy_segment_aggregates(conn: &Connection) -> Result<bool, StoreError> {
    conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM chunks WHERE agent='segment')",
        [],
        |row| row.get::<_, i64>(0),
    )
    .map(|value| value != 0)
    .map_err(StoreError::from)
}

fn legacy_segment_aggregate_paths(
    conn: &Connection,
    cursor: &str,
) -> Result<Vec<String>, StoreError> {
    let mut statement = conn.prepare(
        "SELECT DISTINCT path FROM chunks WHERE agent='segment' AND path>? ORDER BY path LIMIT ?",
    )?;
    statement
        .query_map(params![cursor, SEGMENT_AGGREGATE_MIGRATION_STEP], |row| {
            row.get(0)
        })?
        .collect::<Result<Vec<_>, _>>()
        .map_err(StoreError::from)
}

fn migrate_segment_aggregate(
    conn: &mut Connection,
    journal: &Path,
    rel_segment: &str,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<SegmentMigrationOutcome, StoreError> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let talent_files = match discover_segment_talent_markdown_files(journal, rel_segment) {
        Ok(files) => files,
        Err(error) => {
            tx.rollback()?;
            return Ok(SegmentMigrationOutcome::Blocked(
                StoreError::Discovery(error).diagnostic().context_slot(
                    "journal.cli.journal.indexer.migration.discovery",
                    "error",
                    [("rel_segment", &rel_segment)],
                ),
            ));
        }
    };
    let mut warnings = Vec::new();
    let mut hides = HideCache::default();
    for (rel, path) in talent_files {
        let mtime = match file_mtime_secs(&path) {
            Ok(mtime) => mtime,
            Err(error) => {
                tx.rollback()?;
                return Ok(SegmentMigrationOutcome::Blocked(
                    solstone_core_cli_copy::MessageDetail::message(
                        "journal.cli.journal.indexer.migration.mtime",
                        [
                            ("rel_segment", &(rel_segment)),
                            ("rel", &(rel)),
                            ("error", &(error)),
                        ],
                    ),
                ));
            }
        };
        let family = match classify(&rel) {
            ContentResolution::Indexed(Family::Markdown) => Family::Markdown,
            ContentResolution::Indexed(Family::ScreenText) => Family::ScreenText,
            _ => {
                tx.rollback()?;
                return Ok(SegmentMigrationOutcome::Blocked(
                    solstone_core_cli_copy::MessageDetail::message(
                        "journal.cli.journal.indexer.migration.unclassified",
                        [("rel_segment", &(rel_segment)), ("rel", &(rel))],
                    ),
                ));
            }
        };
        match ensure_file_current(
            &tx,
            journal,
            &rel,
            &path,
            mtime,
            FileUpdate::IfChanged,
            family,
            None,
            &mut hides,
        ) {
            Ok(mut outcome) => warnings.append(&mut outcome.warnings),
            Err(StoreError::Io(error)) => {
                tx.rollback()?;
                return Ok(SegmentMigrationOutcome::Blocked(
                    crate::cli_detail::io_message(&error).context_slot(
                        "journal.cli.journal.indexer.migration.retained",
                        "error",
                        [("rel", &rel)],
                    ),
                ));
            }
            Err(error) => return Err(error),
        }
        let stored_mtime = tx
            .query_row("SELECT mtime FROM files WHERE path=?", [&rel], |row| {
                row.get(0)
            })
            .optional()?;
        if stored_mtime != Some(mtime) {
            tx.rollback()?;
            return Ok(SegmentMigrationOutcome::Blocked(
                solstone_core_cli_copy::MessageDetail::message(
                    "journal.cli.journal.indexer.migration.child",
                    [("rel_segment", &(rel_segment)), ("rel", &(rel))],
                ),
            ));
        }
    }
    let segment_rowids = {
        let mut statement =
            tx.prepare("SELECT rowid FROM chunks WHERE path=? AND agent='segment'")?;
        statement
            .query_map([rel_segment], |row| row.get::<_, i64>(0))?
            .collect::<Result<Vec<_>, _>>()?
    };
    delete_activity_provenance(&tx, &segment_rowids)?;
    delete_chunk_source_rowids(&tx, &segment_rowids)?;
    tx.execute(
        "DELETE FROM chunks WHERE path=? AND agent='segment'",
        [rel_segment],
    )?;
    crate::db::admit_scan_journal(checkpoint)?;
    write_segment_aggregate_migration(&tx, rel_segment, false)?;
    tx.commit()?;
    Ok(SegmentMigrationOutcome::Complete(warnings))
}

#[cfg(test)]
fn index_entity_search(
    conn: &Transaction<'_>,
    journal: &Path,
    force: bool,
) -> Result<(), StoreError> {
    let build = build_entity_search(journal)?;
    index_entity_search_build(conn, journal, &build, force)
}

fn index_entity_search_build(
    conn: &Transaction<'_>,
    journal: &Path,
    build: &EntitySearchBuild,
    force: bool,
) -> Result<(), StoreError> {
    let watermark = read_entity_search_watermark(conn)?;
    let (stored_mtime, stored_count, migrating) = match watermark {
        Some(watermark) => (watermark.mtime, watermark.count, false),
        None => (
            stored_entity_search_mtime(conn)?,
            stored_entity_search_count(conn)?,
            true,
        ),
    };
    let built_rows = group_entity_search_rows(build.rows.iter().cloned());
    let StoredEntitySearchRows {
        rows: stored_rows,
        row_ids,
    } = stored_entity_search_rows(conn)?;
    // Whole rows, not just their paths: a row whose content changed under the
    // same path (a link keyed anew, an edited description) is stale too.
    let complete = built_rows == stored_rows;

    let entity_changed = force
        || build.watermark_mtime_secs > stored_mtime
        || build.count != stored_count
        || (build.count > 0 && !complete);
    if entity_changed {
        let paths = built_rows
            .keys()
            .chain(stored_rows.keys())
            .cloned()
            .collect::<BTreeSet<_>>();
        let mut delete =
            conn.prepare("DELETE FROM chunks WHERE rowid=? AND agent='entity' AND path=?")?;
        for path in paths {
            let built = built_rows.get(&path);
            let stored = stored_rows.get(&path);
            if built == stored {
                continue;
            }
            // FTS5 indexes rowids, not path equality. Keep the IDs from the
            // existing transaction's read instead of scanning all chunks for
            // every changed entity. A new entity has nothing to delete.
            if let Some(ids) = row_ids.get(&path) {
                for id in ids {
                    delete.execute(params![id, path])?;
                }
                delete_activity_provenance(conn, ids)?;
                delete_chunk_source_rowids(conn, ids)?;
            }
            delete_chunk_classification(conn, &path)?;
            if let Some(rows) = built {
                insert_entity_search_rows(conn, rows)?;
                replace_chunk_classification(
                    conn,
                    &classify_source(journal, &path, None, &FacetDeclarationSet::default()),
                )?;
            }
        }
        let legacy_entity_rowids = {
            let mut statement =
                conn.prepare("SELECT rowid FROM chunks WHERE path LIKE 'entities/%/entity.json'")?;
            statement
                .query_map([], |row| row.get::<_, i64>(0))?
                .collect::<Result<Vec<_>, _>>()?
        };
        delete_activity_provenance(conn, &legacy_entity_rowids)?;
        delete_chunk_source_rowids(conn, &legacy_entity_rowids)?;
        conn.execute(
            "DELETE FROM chunks WHERE path LIKE 'entities/%/entity.json'",
            [],
        )?;
        conn.execute(
            "DELETE FROM chunk_classification_facets WHERE path IN (SELECT path FROM chunk_classification WHERE path LIKE 'entities/%/entity.json')",
            [],
        )?;
        conn.execute(
            "DELETE FROM chunk_classification WHERE path LIKE 'entities/%/entity.json'",
            [],
        )?;
        write_entity_search_watermark(conn, build.watermark_mtime_secs, build.count)?;
    } else if migrating {
        write_entity_search_watermark(conn, stored_mtime, stored_count)?;
    }
    if migrating {
        conn.execute(
            "DELETE FROM files WHERE path IN (?, ?)",
            [
                ENTITY_SEARCH_WATERMARK_MTIME_PATH,
                ENTITY_SEARCH_WATERMARK_COUNT_PATH,
            ],
        )?;
    }
    Ok(())
}

fn group_entity_search_rows(
    rows: impl IntoIterator<Item = EntitySearchRow>,
) -> BTreeMap<String, Vec<EntitySearchRow>> {
    let mut grouped = BTreeMap::new();
    for row in rows {
        grouped
            .entry(row.path.clone())
            .or_insert_with(Vec::new)
            .push(row);
    }
    grouped
}

struct StoredEntitySearchRows {
    rows: BTreeMap<String, Vec<EntitySearchRow>>,
    row_ids: BTreeMap<String, Vec<i64>>,
}

fn stored_entity_search_rows(conn: &Connection) -> Result<StoredEntitySearchRows, StoreError> {
    let mut statement = conn.prepare(
        "SELECT path, content, day, facet, agent, stream, idx, time_bucket, rowid FROM chunks WHERE agent='entity' ORDER BY path, idx",
    )?;
    let rows = statement.query_map([], |row| {
        Ok((
            row.get::<_, i64>(8)?,
            EntitySearchRow {
                path: row.get(0)?,
                content: row.get(1)?,
                day: row.get(2)?,
                facet: row.get(3)?,
                agent: row.get(4)?,
                stream: row.get(5)?,
                idx: row.get(6)?,
                time_bucket: row.get(7)?,
            },
        ))
    })?;
    let mut grouped = BTreeMap::new();
    let mut row_ids = BTreeMap::new();
    for row in rows {
        let (id, row) = row?;
        row_ids
            .entry(row.path.clone())
            .or_insert_with(Vec::new)
            .push(id);
        grouped
            .entry(row.path.clone())
            .or_insert_with(Vec::new)
            .push(row);
    }
    Ok(StoredEntitySearchRows {
        rows: grouped,
        row_ids,
    })
}

fn insert_entity_search_rows(
    conn: &Connection,
    rows: &[EntitySearchRow],
) -> Result<(), StoreError> {
    for row in rows {
        conn.execute(
            "INSERT INTO chunks(content, path, day, facet, agent, stream, idx, time_bucket) VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
            params![
                row.content,
                row.path,
                row.day,
                row.facet,
                row.agent,
                row.stream,
                row.idx,
                row.time_bucket,
            ],
        )?;
        record_searchable_chunk(
            conn,
            conn.last_insert_rowid(),
            Some(row.path.as_str()),
            Some(row.stream.as_str()),
            &row.content,
        )?;
    }
    Ok(())
}

fn stored_entity_search_mtime(conn: &Connection) -> Result<i64, StoreError> {
    let stored = conn
        .query_row(
            "SELECT mtime FROM files WHERE path=?",
            [ENTITY_SEARCH_WATERMARK_MTIME_PATH],
            |row| row.get::<_, f64>(0),
        )
        .optional()?;
    Ok(stored.map(|value| value.trunc() as i64).unwrap_or(0))
}

fn stored_entity_search_count(conn: &Connection) -> Result<i64, StoreError> {
    let stored = conn
        .query_row(
            "SELECT mtime FROM files WHERE path=?",
            [ENTITY_SEARCH_WATERMARK_COUNT_PATH],
            |row| row.get::<_, i64>(0),
        )
        .optional()?;
    Ok(stored.unwrap_or(0))
}

fn hex_encode(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        let _ = write!(s, "{:02x}", b);
    }
    s
}

fn screen_text_file_current(
    conn: &Connection,
    journal: &Path,
    rel: &str,
) -> Result<bool, StoreError> {
    if !screen_text_source_current(conn, journal, rel)? {
        return Ok(false);
    }
    if !sqlite_table_exists(conn, "chunk_classification")? {
        return Ok(false);
    }
    // A withheld category is null. The file is classified again, as one with none is.
    let category = conn
        .query_row(
            "SELECT category FROM chunk_classification WHERE path=?",
            [rel],
            |row| row.get::<_, Option<String>>(0),
        )
        .optional()?
        .flatten();
    Ok(category.as_deref() == Some("screen_text"))
}

fn audio_file_chunks_current(
    conn: &Connection,
    rel: &str,
    path: &Path,
    hide: &FileHide,
) -> Result<bool, StoreError> {
    let mut stmt = conn.prepare(
        "SELECT c.idx, c.content FROM chunk_sources cs \
         JOIN chunks c ON c.rowid = cs.rowid \
         WHERE cs.path = ? ORDER BY c.idx",
    )?;
    let stored = stmt
        .query_map([rel], |row| {
            Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    match hide {
        FileHide::Undecidable(_) => Ok(false),
        FileHide::Skip => Ok(stored.is_empty()),
        _ => {
            let Ok(text) = fs::read_to_string(path) else {
                return Ok(false);
            };
            let produced = produce_chunks(Family::Audio, rel, &text);
            let expected: Vec<(i64, &str)> = produced
                .chunks
                .iter()
                .enumerate()
                .filter(|(_, chunk)| hide.keeps(Family::Audio, chunk))
                .map(|(idx, chunk)| (idx as i64, chunk.content.trim()))
                .collect();
            if stored.len() != expected.len() {
                return Ok(false);
            }
            Ok(stored.iter().zip(expected.iter()).all(
                |((s_idx, s_content), (e_idx, e_content))| {
                    s_idx == e_idx && s_content.as_str() == *e_content
                },
            ))
        }
    }
}

enum FileUpdate {
    Force,
    IfChanged,
}

/// Make one child file current. The main scan and legacy aggregate migration
/// share this path so an mtime match has one meaning everywhere.
// The parameter list is the shared state both callers must agree on; grouping it
// into a struct would move the same fields behind a name without reducing what a
// caller has to get right. Accepted deliberately and scoped to this item.
#[allow(clippy::too_many_arguments)]
fn ensure_file_current(
    conn: &Connection,
    journal: &Path,
    rel: &str,
    path: &Path,
    mtime: i64,
    update: FileUpdate,
    family: Family,
    memory_original: Option<&ReadyMemoryOriginal>,
    hides: &mut HideCache,
) -> Result<FileOutcome, StoreError> {
    let observed = FileStamp {
        mtime,
        size: (!is_memory_note(rel))
            .then(|| file_size_bytes(path).ok())
            .flatten(),
    };
    let stored_stamp = stored_file_stamp(conn, rel)?;
    if family != Family::Glow
        && !matches!(update, FileUpdate::Force)
        && stored_stamp.is_some_and(|stamp| stamp.matches(observed))
        && activity_membership_current(conn, rel)?
        && (family != Family::Activity
            || activity_source_current(conn, rel, path, &hides.decide(journal, rel))?)
        && (family != Family::AgentMemory
            || (memory_original.is_some() && memory_original_exists(conn, rel)?))
        && (family != Family::ScreenText || screen_text_file_current(conn, journal, rel)?)
        && (family != Family::Audio
            || audio_file_chunks_current(conn, rel, path, &hides.decide(journal, rel))?)
    {
        return Ok(FileOutcome::default());
    }
    let forgotten = delete_file_chunks(conn, rel)?;
    let indexed = if family == Family::Calendar {
        index_calendar_source(conn, journal, rel, path, forgotten)
    } else {
        index_file(conn, journal, rel, path, family, memory_original, hides)
            .map(|outcome| (outcome, None))
    };
    let (outcome, relisted) = indexed.map_err(|warning| {
        StoreError::Io(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            warning,
        ))
    })?;
    // A file whose hide can't be read keeps no rows, and one with a note that
    // can't be dated keeps it with no day. Neither is current, so every scan
    // tries it again until what it needs reads.
    let stored = if outcome.undecidable.is_some() {
        FileStamp {
            mtime: UNDECIDED_MTIME,
            size: None,
        }
    } else {
        observed
    };
    conn.execute(
        "REPLACE INTO files(path, mtime, size) VALUES (?, ?, ?)",
        params![rel, stored.mtime, stored.size],
    )?;
    if let Some(stamp) = &outcome.display_stamp {
        conn.execute(
            "UPDATE files SET display_stamp=? WHERE path=?",
            params![stamp, rel],
        )?;
    }
    // After this file's own row, so a file left to index again stays marked.
    if let Some(relisted) = relisted {
        relisted.mark_for_reindex(conn)?;
    }
    Ok(outcome)
}

/// The stored time of a file that isn't current, as a hint's invalidation
/// leaves it.
const UNDECIDED_MTIME: i64 = -1;

/// What making one file current did.
#[derive(Debug, Default)]
struct FileOutcome {
    display_stamp: Option<String>,
    warnings: Vec<solstone_core_cli_copy::MessageDetail>,
    /// The file was left not current. What hides part of it couldn't be read,
    /// so it has no rows or only the ones a hide could decide, or the owner's
    /// timezone couldn't, so a note has no day yet. Says what couldn't be read.
    undecidable: Option<solstone_core_cli_copy::MessageDetail>,
}

fn index_file(
    conn: &Connection,
    journal: &Path,
    rel: &str,
    path: &Path,
    family: Family,
    memory_original: Option<&ReadyMemoryOriginal>,
    hides: &mut HideCache,
) -> Result<FileOutcome, solstone_core_cli_copy::MessageDetail> {
    let hide = hides.decide(journal, rel);
    if let FileHide::Undecidable(cause) = hide {
        return Ok(FileOutcome {
            warnings: Vec::new(),
            display_stamp: None,
            undecidable: Some(cause.context_slot(
                "journal.cli.journal.indexer.files.hidden",
                "cause",
                [("rel", &rel)],
            )),
        });
    }
    let text = if family == Family::AgentMemory {
        let original = memory_original.ok_or_else(|| {
            solstone_core_cli_copy::MessageDetail::message(
                "journal.cli.journal.indexer.files.memory.missing",
                [("rel", &(rel))],
            )
        })?;
        String::from_utf8(original.bytes.clone()).map_err(|error| {
            solstone_core_cli_copy::MessageDetail::message(
                "journal.cli.journal.indexer.files.memory.utf",
                [("rel", &(rel)), ("error", &(error))],
            )
        })?
    } else if solstone_core_format::content::segment_items::coordinate(rel).is_some() {
        let file = path
            .strip_prefix(journal)
            .ok()
            .and_then(Path::to_str)
            .and_then(|relative| {
                solstone_core_format::content::segment_items::read_file(
                    journal,
                    relative,
                    32 * 1024 * 1024,
                )
            })
            .and_then(|bytes| String::from_utf8(bytes).ok());
        file.filter(|_| solstone_core_format::content::segment_items::is_published_path(path, rel))
            .ok_or_else(|| {
                solstone_core_cli_copy::MessageDetail::message(
                    "journal.cli.journal.indexer.files.content.read",
                    [("rel", &rel), ("error", &"unavailable item")],
                )
            })?
    } else {
        fs::read_to_string(path).map_err(|error| {
            solstone_core_cli_copy::MessageDetail::message(
                "journal.cli.journal.indexer.files.content.read",
                [("rel", &(rel)), ("error", &(error))],
            )
        })?
    };
    let activity_digest = (family == Family::Activity).then(|| digest_bytes(text.as_bytes()));
    let mut produced = produce_chunks(family, rel, &text);
    if family == Family::Glow {
        produced.chunks = path
            .parent()
            .and_then(solstone_core_segment::glow::chunks)
            .unwrap_or_default();
        produced.agent_override = Some("glow".into());
    }
    let metadata = extract_path_metadata(rel);
    let facet = metadata.facet.to_lowercase();
    let agent = produced
        .agent_override
        .clone()
        .unwrap_or_else(|| metadata.agent.clone())
        .to_lowercase();
    let stream_lookup = extract_stream(journal, rel);
    let stream = stream_lookup.stream;
    let declarations = FacetDeclarationSet::from_journal(journal).map_err(|error| {
        error.diagnostic().context_slot(
            "journal.cli.journal.indexer.files.facet",
            "error",
            [("rel", &rel)],
        )
    })?;
    let classification = classify_source(journal, rel, stream.as_deref(), &declarations);
    let mut bucket = time_bucket(rel);
    // A date-only purchase can share the noon segment with a timed one.
    // The summary describes both, so it needs clocks on every row.
    if path
        .file_name()
        .is_some_and(|name| name == solstone_core_format::content::transactions::SUMMARY)
    {
        let timed = solstone_core_journal_io::read_regular_file_capped(
            path.with_file_name("transaction_timing.json"),
            1024,
        )
        .ok()
        .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok())
        .is_some_and(|value| value["timing"] == "timed");
        if !timed {
            bucket.clear();
        }
    }
    let mut warnings = produced.warnings;
    warnings.extend(stream_lookup.warning);
    let owner_zone = std::cell::OnceCell::new();
    let mut undated = None;

    for (idx, chunk) in produced.chunks.iter().enumerate() {
        // A chunk left out keeps its index, so every other entry keeps its own.
        if !hide.keeps(family, chunk) {
            continue;
        }
        let content = chunk.content.trim();
        let bucket = if family == Family::TransactionRows {
            chunk
                .source
                .as_ref()
                .and_then(|fields| fields.get("time"))
                .and_then(serde_json::Value::as_str)
                .and_then(|time| time.parse::<jiff::civil::Time>().ok())
                .map(|time| solstone_core_format::segment::hour_bucket(time.hour() as u32))
                .unwrap_or_default()
        } else {
            bucket.as_str()
        };
        let day = match &chunk.source {
            Some(note) if family == Family::Observation => {
                observation_day(note, jiff::Timestamp::now(), || {
                    owner_zone
                        .get_or_init(|| {
                            owner_timezone_for_journal(journal)
                                .map_err(|error| crate::cli_detail::edge_message(&error))
                        })
                        .clone()
                })
                .unwrap_or_else(|cause| {
                    undated = Some(cause);
                    String::new()
                })
            }
            _ => metadata.day.clone(),
        };
        conn.execute(
            "INSERT INTO chunks(content, path, day, facet, agent, stream, idx, time_bucket) VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
            params![
                content,
                rel,
                day,
                facet,
                agent,
                stream.as_deref(),
                idx as i64,
                bucket,
            ],
        )
        .map_err(|error| solstone_core_cli_copy::MessageDetail::message("journal.cli.journal.indexer.files.chunk.insert", [("rel", &(rel)), ("error", &(error))]))?;
        let rowid = conn.last_insert_rowid();
        record_activity_membership(conn, rowid, family == Family::Activity).map_err(|error| {
            solstone_core_cli_copy::MessageDetail::message(
                "journal.cli.journal.indexer.files.activity.membership.insert",
                [("rel", &(rel)), ("error", &(error))],
            )
        })?;
        if let Some(digest) = activity_digest {
            record_activity_provenance(conn, rowid, &digest, hidden_flag(chunk.source.as_ref()))
                .map_err(|error| {
                    solstone_core_cli_copy::MessageDetail::message(
                        "journal.cli.journal.indexer.files.activity.provenance.insert",
                        [("rel", &(rel)), ("error", &(error))],
                    )
                })?;
        }
        if let Some(offset_ms) = chunk.group_offset_ms {
            conn.execute(
                "INSERT INTO chunk_group_offset(path, idx, offset_ms) VALUES (?, ?, ?)",
                params![rel, idx as i64, offset_ms],
            )
            .map_err(|error| {
                solstone_core_cli_copy::MessageDetail::message(
                    "journal.cli.journal.indexer.files.chunk.group.offset.insert",
                    [("rel", &(rel)), ("error", &(error))],
                )
            })?;
        }
        record_searchable_chunk(conn, rowid, Some(rel), stream.as_deref(), content).map_err(
            |error| {
                solstone_core_cli_copy::MessageDetail::message(
                    "journal.cli.journal.indexer.files.chunk.source.mapping",
                    [("rel", &(rel)), ("error", &(error))],
                )
            },
        )?;
    }
    replace_chunk_classification(conn, &classification).map_err(|error| {
        error.diagnostic().context_slot(
            "journal.cli.journal.indexer.files.classification.insert",
            "error",
            [("rel", &rel)],
        )
    })?;
    if family == Family::ScreenText {
        let digest = digest_bytes(text.as_bytes());
        let hash_hex = hex_encode(&digest);
        let byte_len = text.len() as i64;
        let now_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as i64)
            .unwrap_or(0);
        conn.execute(
            "REPLACE INTO screen_text_source(path, sha256, bytes, indexed_ms) VALUES (?, ?, ?, ?)",
            params![rel, hash_hex, byte_len, now_ms],
        )
        .map_err(|error| {
            solstone_core_cli_copy::MessageDetail::message(
                "journal.cli.journal.indexer.files.screen.text.source.insert",
                [("rel", &(rel)), ("error", &(error))],
            )
        })?;
    }
    if let Some(original) = memory_original {
        let origin_json = serde_json::to_string(&original.origin).map_err(|error| {
            solstone_core_cli_copy::MessageDetail::message(
                "journal.cli.journal.indexer.files.memory.origin.serialization",
                [("rel", &(rel)), ("error", &(error))],
            )
        })?;
        let chain_json = serde_json::to_string(&original.ready.chain).map_err(|error| {
            solstone_core_cli_copy::MessageDetail::message(
                "journal.cli.journal.indexer.files.memory.chain.serialization",
                [("rel", &(rel)), ("error", &(error))],
            )
        })?;
        conn.execute(
            "INSERT INTO memory_originals(path, day, stream, segment, source_key, bytes, origin_json, digest, byte_count, created_at, creation_label, chain_json) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            params![
                rel,
                original.coordinate.day,
                original.coordinate.stream,
                original.coordinate.segment,
                original.source_key.as_str(),
                original.bytes,
                origin_json,
                original.ready.digest,
                original.ready.byte_count as i64,
                solstone_core_time::utc_rfc3339(original.ready.created_at),
                original.origin.creation_label,
                chain_json,
            ],
        )
        .map_err(|error| solstone_core_cli_copy::MessageDetail::message("journal.cli.journal.indexer.files.memory.original.insert", [("rel", &(rel)), ("error", &(error))]))?;
    }
    // Kept rows stay; a row that couldn't be decided is tried again on the
    // next scan. A file with no such row is current.
    let held_back = produced.chunks.iter().any(|chunk| {
        solstone_core_format::content::indexed(family, chunk) && !hide.keeps(family, chunk)
    });
    let undecidable = hide
        .retry()
        .filter(|_| held_back)
        .map(|cause| {
            cause.clone().context_slot(
                "journal.cli.journal.indexer.files.partial",
                "cause",
                [("rel", &rel)],
            )
        })
        .or(undated);
    Ok(FileOutcome {
        display_stamp: solstone_core_format::talent_display::index_stamp(
            journal,
            path,
            rel,
            text.as_bytes(),
        )
        .or_else(|| solstone_core_format::stored_markdown::index_stamp(journal, path, &text))
        .or_else(|| solstone_core_format::structured_display::index_stamp(rel, text.as_bytes())),
        warnings,
        undecidable,
    })
}

/// Index one calendar file's notes on the day they were stored, then relist
/// every identity it holds now or held before, in the caller's transaction.
fn index_calendar_source(
    conn: &Connection,
    journal: &Path,
    rel: &str,
    path: &Path,
    mut identities: BTreeSet<Identity>,
) -> Result<(FileOutcome, Option<Relisted>), solstone_core_cli_copy::MessageDetail> {
    let text = fs::read_to_string(path).map_err(|error| {
        solstone_core_cli_copy::MessageDetail::message(
            "journal.cli.journal.indexer.files.content.read",
            [("rel", &(rel)), ("error", &(error))],
        )
    })?;
    let metadata = extract_path_metadata(rel);
    let stream_lookup = extract_stream(journal, rel);
    let declarations = FacetDeclarationSet::from_journal(journal).map_err(|error| {
        error.diagnostic().context_slot(
            "journal.cli.journal.indexer.files.facet",
            "error",
            [("rel", &rel)],
        )
    })?;
    let classification =
        classify_source(journal, rel, stream_lookup.stream.as_deref(), &declarations);
    let (indexed, mut warnings) = index_calendar_file(
        conn,
        journal,
        rel,
        &text,
        &metadata.day,
        stream_lookup.stream.as_deref(),
        &time_bucket(rel),
    )
    .map_err(|error| {
        error.diagnostic().context_slot(
            "journal.cli.journal.indexer.files.calendar.note.insert",
            "error",
            [("rel", &rel)],
        )
    })?;
    warnings.extend(stream_lookup.warning);
    identities.extend(indexed);
    replace_chunk_classification(conn, &classification).map_err(|error| {
        error.diagnostic().context_slot(
            "journal.cli.journal.indexer.files.classification.insert",
            "error",
            [("rel", &rel)],
        )
    })?;
    let mut relisted = relist(conn, journal, &identities).map_err(|error| {
        error.diagnostic().context_slot(
            "journal.cli.journal.indexer.files.calendar.listing",
            "error",
            [("rel", &rel)],
        )
    })?;
    warnings.append(&mut relisted.warnings);
    Ok((
        FileOutcome {
            warnings,
            display_stamp: Some(crate::calendar::display_stamp(text.as_bytes())),
            undecidable: None,
        },
        Some(relisted),
    ))
}

fn resolve_rescan_target(journal: &Path, input: &Path) -> Result<(String, PathBuf), StoreError> {
    if input.is_absolute() {
        let journal_abs = fs::canonicalize(journal)?;
        let abs = fs::canonicalize(input)
            .map_err(|_error| StoreError::MissingFile(input.to_path_buf()))?;
        let rel = relative_to_journal(&journal_abs, &abs)
            .ok_or_else(|| StoreError::OutsideJournal(abs.clone()))?;
        // Readers place a file by taking the journal off as it was given. The
        // canonical path has another start when the journal is reached through
        // a symlink, and always on Windows, where it begins `\\?\`.
        let path = abs
            .strip_prefix(&journal_abs)
            .map_or_else(|_| abs.clone(), |inside| journal.join(inside));
        Ok((rel, path))
    } else {
        let rel = input
            .to_str()
            .ok_or_else(|| StoreError::NonUtf8Path(input.to_path_buf()))?;
        let path = resolve_journal_path(journal, rel)?;
        Ok((rel.to_string(), path))
    }
}

pub(crate) fn file_mtime_secs(path: &Path) -> Result<i64, StoreError> {
    file_mtime_and_size(path).map(|(mtime, _)| mtime)
}

fn file_mtime_and_size(path: &Path) -> Result<(i64, i64), StoreError> {
    let meta = fs::metadata(path)?;
    let duration = meta
        .modified()?
        .duration_since(UNIX_EPOCH)
        .map_err(|error| {
            StoreError::Io(std::io::Error::new(std::io::ErrorKind::InvalidData, error))
        })?;
    let size = i64::try_from(meta.len()).unwrap_or(i64::MAX);
    // A transaction can be edited more than once in a second with no
    // change of length. Retain the filesystem precision for those files.
    let stamp = if path
        .file_name()
        .and_then(|n| n.to_str())
        .is_some_and(solstone_core_format::content::transactions::is_transaction)
    {
        i64::try_from(duration.as_nanos()).unwrap_or(i64::MAX)
    } else {
        duration.as_secs() as i64
    };
    Ok((stamp, size))
}

fn file_size_bytes(path: &Path) -> Result<i64, StoreError> {
    Ok(i64::try_from(fs::metadata(path)?.len()).unwrap_or(i64::MAX))
}

fn written_activity(path: &Path, rel: &str) -> bool {
    resolve_content_shape(path, rel) == ContentResolution::Indexed(Family::Activity)
}

fn is_calendar_note(rel: &str) -> bool {
    solstone_core_format::content::resolve_spec(rel)
        .is_some_and(|spec| spec.family == Family::Calendar)
}

pub(crate) fn is_memory_note(rel: &str) -> bool {
    solstone_core_format::content::resolve_spec(rel)
        .is_some_and(|spec| spec.family == Family::AgentMemory)
}

fn memory_file_mtime_secs(path: &Path) -> Result<i64, StoreError> {
    let segment = path
        .parent()
        .ok_or_else(|| StoreError::MissingFile(path.to_path_buf()))?;
    let mut newest = None;
    for candidate in [
        path.to_path_buf(),
        segment.join("origin.json"),
        segment.join("ready.json"),
        segment.join("stream.json"),
    ] {
        match fs::symlink_metadata(&candidate) {
            Ok(metadata) => {
                let duration =
                    metadata
                        .modified()?
                        .duration_since(UNIX_EPOCH)
                        .map_err(|error| {
                            StoreError::Io(std::io::Error::new(
                                std::io::ErrorKind::InvalidData,
                                error,
                            ))
                        })?;
                let seconds = duration.as_secs() as i64;
                newest = Some(newest.map_or(seconds, |current: i64| current.max(seconds)));
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(StoreError::Io(error)),
        }
    }
    Ok(newest.unwrap_or_default())
}

fn original_read_label(read: &OriginalRead) -> solstone_core_cli_copy::MessageDetail {
    match read {
        OriginalRead::Absent => solstone_core_cli_copy::MessageDetail::message(
            "journal.cli.journal.indexer.original.state.absent",
            [],
        ),
        OriginalRead::Unready => solstone_core_cli_copy::MessageDetail::message(
            "journal.cli.journal.indexer.original.state.unready",
            [],
        ),
        OriginalRead::Deleted => solstone_core_cli_copy::MessageDetail::message(
            "journal.cli.journal.indexer.original.state.deleted",
            [],
        ),
        OriginalRead::Staged => solstone_core_cli_copy::MessageDetail::message(
            "journal.cli.journal.indexer.original.state.staged",
            [],
        ),
        OriginalRead::Corrupt => solstone_core_cli_copy::MessageDetail::message(
            "journal.cli.journal.indexer.original.state.corrupt",
            [],
        ),
        OriginalRead::Unavailable { detail } => solstone_core_cli_copy::MessageDetail::message(
            "journal.cli.journal.indexer.original.state.unavailable",
            [("detail", &(detail))],
        ),
        OriginalRead::Ready { .. } => solstone_core_cli_copy::MessageDetail::message(
            "journal.cli.journal.indexer.original.state.ready",
            [],
        ),
    }
}

/// The projection and identity of the same observed purchase.
pub struct TransactionRead {
    pub text: String,
    pub fingerprint: String,
}

pub fn read_transaction_row(
    root: &Path,
    path: &str,
    idx: i64,
    indexed: &str,
    location: &dyn Fn(f64, f64) -> Option<String>,
) -> Option<TransactionRead> {
    let row = verified_transaction_row(root, path, idx, indexed)?;
    let text = solstone_core_format::content::transactions::read_row(&row, location)?;
    let id = row.get("id").and_then(serde_json::Value::as_i64);
    let fingerprint = hex_encode(&digest_bytes(&serde_json::to_vec(&(id, indexed)).ok()?));
    Some(TransactionRead { text, fingerprint })
}

fn verified_transaction_row(
    root: &Path,
    path: &str,
    idx: i64,
    indexed: &str,
) -> Option<solstone_core_format::content::JsonObject> {
    use solstone_core_format::content::transactions::{ROWS, current_row};
    use solstone_core_journal_io::{JournalRoot, read_relative_file_bounded};
    let rel = path.strip_prefix("chronicle/").unwrap_or(path);
    let (dir, name) = rel.rsplit_once('/')?;
    if name != ROWS {
        return None;
    }
    let directory = Path::new("chronicle").join(dir);
    let journal = JournalRoot::open(root).ok()?;
    let observed =
        read_relative_file_bounded(&journal, &directory.join(name), 16 * 1024 * 1024).ok()??;
    let row = current_row(
        std::str::from_utf8(&observed.bytes).ok()?,
        usize::try_from(idx).ok()?,
        indexed,
    )?;
    if solstone_core_segment::owner_deleted(&root.join(directory)).ok()? {
        return None;
    }
    Some(row)
}

/// A search row can lag behind a source edit, rebucketing or deletion.
pub fn current_transaction_chunk(
    root: &Path,
    path: &str,
    idx: i64,
    text: &str,
    amount: Option<&str>,
) -> bool {
    use solstone_core_format::content::transactions::{LEGACY, ROWS, SUMMARY};
    use solstone_core_journal_io::{JournalRoot, read_relative_file_bounded};
    let rel = path.strip_prefix("chronicle/").unwrap_or(path);
    let Some((dir, name)) = rel.rsplit_once('/') else {
        return false;
    };
    let family = match name {
        ROWS => {
            return verified_transaction_row(root, path, idx, text).is_some_and(|row| {
                amount.is_none_or(|expected| {
                    row.get("amount")
                        .and_then(serde_json::Value::as_str)
                        .and_then(solstone_core_format::content::transactions::canonical_amount)
                        .as_deref()
                        == Some(expected)
                })
            });
        }
        SUMMARY if amount.is_some() => return false,
        SUMMARY | LEGACY => Family::Markdown,
        _ => return false,
    };
    let Ok(journal) = JournalRoot::open(root) else {
        return false;
    };
    let directory = Path::new("chronicle").join(dir);
    let read = |file: &str| {
        read_relative_file_bounded(&journal, &directory.join(file), 16 * 1024 * 1024)
            .ok()
            .flatten()
    };
    if name == SUMMARY && read(ROWS).is_none_or(|row| row.bytes.is_empty()) {
        return false;
    }
    let Some(observed) = read(name) else {
        return false;
    };
    let Ok(source) = std::str::from_utf8(&observed.bytes) else {
        return false;
    };
    solstone_core_format::content::produce_chunks(family, rel, source)
        .chunks
        .get(idx as usize)
        .is_some_and(|chunk| chunk.content.trim() == text)
        && matches!(
            solstone_core_segment::owner_deleted(&root.join(directory)),
            Ok(false)
        )
}

/// Validate before ranking or counting. A stale row cannot stand in for
/// a missing, changed, or removed recording.
pub fn current_glow_chunk(root: &Path, rel: &str, idx: i64, content: &str) -> bool {
    let mut dir = root.join("chronicle");
    let parts = rel.split('/').collect::<Vec<_>>();
    let [day, stream, key, "glow.json"] = parts.as_slice() else {
        return false;
    };
    for s in [*day, *stream, *key] {
        if s.contains(['\\', ':']) || Path::new(s).file_name().and_then(|v| v.to_str()) != Some(s) {
            return false;
        }
        dir.push(s);
    }
    solstone_core_segment::glow::chunks(&dir).is_some_and(|rows| {
        rows.get(idx as usize)
            .is_some_and(|r| r.content.trim() == content)
    })
}

#[cfg(test)]
#[path = "scan_upgrade_tests.rs"]
mod upgrade_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{
        ChunkClassification, EntitySearchWatermark, IndexBuildLifecycle, IndexBuildState, db_path,
        open_index, read_chunk_classification_backfill, read_entity_search_watermark,
        read_index_build_state, read_segment_aggregate_migration, replace_chunk_classification,
        reset_index, write_entity_search_watermark, write_segment_aggregate_migration,
    };
    use crate::test_support::reserve_temp_path;
    use rusqlite::{Connection, params};
    use solstone_core_format::content::RawPerceptFamily;

    fn temp_root(name: &str) -> PathBuf {
        reserve_temp_path(&format!("solstone-core-indexer-store-scan-{name}"))
    }

    fn write(root: &Path, rel: &str, text: &str) {
        let path = root.join(rel);
        fs::create_dir_all(path.parent().expect("test path should have parent"))
            .expect("create parent");
        fs::write(path, text).expect("write test file");
    }

    #[test]
    fn unready_memory_is_never_a_current_index_row() {
        assert_eq!(
            memory_scan_decision(false, false, false),
            MemoryScanDecision::Cleanup
        );
        assert_eq!(
            memory_scan_decision(true, false, true),
            MemoryScanDecision::Index
        );
        assert_eq!(
            memory_scan_decision(true, true, true),
            MemoryScanDecision::Skip
        );

        let connection = Connection::open_in_memory().unwrap();
        connection
            .execute_batch(
                "CREATE TABLE files(path TEXT PRIMARY KEY, mtime INTEGER);
                 CREATE TABLE memory_originals(path TEXT PRIMARY KEY);",
            )
            .unwrap();
        assert_eq!(
            connection
                .query_row("SELECT count(*) FROM files", [], |row| row.get::<_, i64>(0))
                .unwrap(),
            0
        );
        assert_eq!(
            connection
                .query_row("SELECT count(*) FROM memory_originals", [], |row| row
                    .get::<_, i64>(0))
                .unwrap(),
            0
        );
        if memory_scan_decision(false, false, false) == MemoryScanDecision::Cleanup {
            connection
                .execute("DELETE FROM files WHERE path=?", ["unready/note.txt"])
                .unwrap();
            connection
                .execute(
                    "DELETE FROM memory_originals WHERE path=?",
                    ["unready/note.txt"],
                )
                .unwrap();
        }
        assert_eq!(
            connection
                .query_row("SELECT count(*) FROM files", [], |row| row.get::<_, i64>(0))
                .unwrap(),
            0
        );
    }

    #[test]
    fn delete_file_chunks_deletes_its_classification_in_the_same_transaction() {
        let root = temp_root("delete-file-classification");
        let conn = open_index(&root).expect("open index");
        conn.execute(
            "INSERT INTO chunks(content, path, day, facet, agent, stream, idx, time_bucket) VALUES ('needle', 'gone.md', '', '', '', '', 0, '')",
            [],
        )
        .expect("seed chunk");
        replace_chunk_classification(
            &conn,
            &ChunkClassification {
                path: "gone.md".to_string(),
                category: Some("transcripts"),
                basis: Some("segment_assigned"),
                eligible: true,
                unclassified: false,
                facet_ids: Vec::new(),
            },
        )
        .expect("seed classification");
        delete_file_chunks(&conn, "gone.md").expect("delete file chunks");
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM chunk_classification WHERE path='gone.md'"
            ),
            0
        );
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup delete file classification");
    }

    #[test]
    fn a_rescan_finishes_the_classification_walk_past_its_bounded_batches() {
        let root = temp_root("classification-finished-by-rescan");
        let conn = open_index(&root).expect("open index");
        let step = crate::classification_batch::CHUNK_CLASSIFICATION_BACKFILL_STEP as usize;
        for index in 0..(5 * step) {
            conn.execute(
                "INSERT INTO chunks(content, path, day, facet, agent, stream, idx, time_bucket) VALUES ('legacy', ?1, '', '', '', '', 0, '')",
                [format!("legacy-{index:04}.md")],
            )
            .expect("seed legacy chunk");
        }
        crate::chunk_sources::apply_path_lookup(&root).expect("apply path lookup");
        drop(conn);

        scan_journal(&root, false).expect("rescan");

        let conn = open_index(&root).expect("reopen index");
        let backfill = read_chunk_classification_backfill(&conn)
            .expect("read state")
            .expect("state");
        assert!(backfill.completed);
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[test]
    fn classification_backfill_is_bounded_resumable_and_stall_explicit() {
        let root = temp_root("classification-backfill");
        let mut conn = open_index(&root).expect("open index");
        let step = crate::classification_batch::CHUNK_CLASSIFICATION_BACKFILL_STEP as usize;
        let seeded = 2 * step + 1;
        for index in 0..seeded {
            conn.execute(
                "INSERT INTO chunks(content, path, day, facet, agent, stream, idx, time_bucket) VALUES ('legacy', ?1, '', '', '', '', 0, '')",
                [format!("legacy-{index:03}.md")],
            )
            .expect("seed legacy chunk");
        }
        crate::chunk_sources::apply_path_lookup(&root).expect("apply path lookup");
        // AC20: two step-sized pages make bounded progress and leave an
        // assertable running cursor; the resumed invocation alone increments.
        assert!(
            migrate_chunk_classifications(&mut conn, &root, &|| Ok(()))
                .expect("first migration")
                .is_empty()
        );
        let running = read_chunk_classification_backfill(&conn)
            .expect("read running state")
            .expect("running state");
        assert!(!running.completed);
        assert!(!running.stalled);
        assert_eq!(running.resume_count, 0);
        assert_eq!(
            count(&conn, "SELECT count(*) FROM chunk_classification"),
            2 * step as i64
        );

        migrate_chunk_classifications(&mut conn, &root, &|| Ok(())).expect("resume migration");
        let complete = read_chunk_classification_backfill(&conn)
            .expect("read complete state")
            .expect("complete state");
        assert!(complete.completed);
        assert!(!complete.stalled);
        assert_eq!(complete.resume_count, 1);
        assert_eq!(
            count(&conn, "SELECT count(*) FROM chunk_classification"),
            seeded as i64
        );
        migrate_chunk_classifications(&mut conn, &root, &|| Ok(())).expect("idempotent migration");
        assert_eq!(
            read_chunk_classification_backfill(&conn).expect("read idempotent state"),
            Some(complete)
        );
        drop(conn);

        let stalled_root = temp_root("classification-backfill-stalled");
        let mut stalled_conn = open_index(&stalled_root).expect("open stalled index");
        stalled_conn
            .execute(
                "INSERT INTO chunks(content, path) VALUES ('legacy', 'legacy.md')",
                [],
            )
            .expect("seed stalled chunk");
        crate::chunk_sources::apply_path_lookup(&stalled_root).expect("apply path lookup");
        fs::write(stalled_root.join("facets"), "not a directory").expect("block facets scan");
        assert!(
            !migrate_chunk_classifications(&mut stalled_conn, &stalled_root, &|| Ok(()))
                .expect("stalled migration is a warning")
                .is_empty()
        );
        let stalled = read_chunk_classification_backfill(&stalled_conn)
            .expect("read stalled state")
            .expect("stalled state");
        assert!(!stalled.completed);
        assert!(stalled.stalled);
        assert_eq!(stalled.cursor, "");
        assert_eq!(stalled.resume_count, 0);
        drop(stalled_conn);
        fs::remove_dir_all(root).expect("cleanup bounded backfill");
        fs::remove_dir_all(stalled_root).expect("cleanup stalled backfill");
    }

    /// Every row filed under a source file, in every table a deletion clears.
    fn filed_rows(conn: &Connection) -> Vec<String> {
        [
            "chunks",
            "chunk_sources",
            "word_chunks",
            "arabic_chunks",
            "activity_membership",
            "activity_provenance",
            "calendar_notes",
            "calendar_hits",
            "chunk_classification",
            "memory_originals",
            "chunk_group_offset",
            "screen_text_source",
            "files",
        ]
        .into_iter()
        .flat_map(|table| {
            let mut statement = conn
                .prepare(&format!("SELECT rowid, * FROM {table} ORDER BY rowid"))
                .expect("prepare");
            let columns = statement.column_count();
            statement
                .query_map([], |row| {
                    let values = (0..columns)
                        .map(|column| row.get::<_, SqlValue>(column))
                        .collect::<Result<Vec<_>, _>>()?;
                    Ok(format!("{table} {values:?}"))
                })
                .expect("read table")
                .collect::<Result<Vec<_>, _>>()
                .expect("rows")
        })
        .collect()
    }

    #[test]
    fn a_deletion_finds_its_rows_after_another_writer_reused_an_id() {
        let root = temp_root("delete-after-other-writer");
        let mut conn = open_index(&root).expect("open");
        conn.execute(
            "INSERT INTO chunks(rowid, content, path) VALUES (1, 'first', 'a'), (2, 'old', 'b')",
            [],
        )
        .expect("seed");
        crate::chunk_sources::apply_path_lookup(&root).expect("apply path lookup");
        let other = open_index(&root).expect("other writer");
        other
            .busy_timeout(std::time::Duration::ZERO)
            .expect("no wait");
        let blocked = "INSERT INTO chunks(content, path) VALUES ('blocked', 'c')";
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .expect("begin a");
        delete_file_chunks(&tx, "a").expect("delete a");
        assert!(other.execute(blocked, []).is_err());
        tx.execute(
            "INSERT INTO chunks(content, path) VALUES ('replacement', 'a')",
            [],
        )
        .expect("own replacement");
        crate::chunk_sources::record_chunk_source(&tx, None, Some("a"), None)
            .expect("record chunk source");
        tx.commit().expect("commit a");
        // Between this connection's transactions, another one moves `b` to a
        // new row and gives its old id to a different file.
        other
            .execute_batch(
                "BEGIN IMMEDIATE;
                 DELETE FROM chunks WHERE rowid=2;
                 DELETE FROM chunk_sources WHERE rowid=2;
                 INSERT INTO chunks(rowid, content, path) VALUES (2, 'unrelated', 'elsewhere'), (4, 'new', 'b');
                 INSERT INTO chunk_sources(rowid, path) VALUES (2, 'elsewhere'), (4, 'b');
                 COMMIT;",
            )
            .expect("other writer");
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .expect("begin b");
        delete_file_chunks(&tx, "b").expect("delete b");
        tx.commit().expect("commit b");
        for table in ["chunks", "chunk_sources"] {
            let paths = conn
                .prepare(&format!("SELECT path FROM {table} ORDER BY path"))
                .expect("prepare")
                .query_map([], |row| row.get::<_, String>(0))
                .expect("query")
                .collect::<Result<Vec<_>, _>>()
                .expect("paths");
            assert_eq!(paths, ["a", "elsewhere"], "{table}");
        }
        conn.execute("INSERT INTO chunks(chunks) VALUES ('integrity-check')", [])
            .expect("FTS integrity");
        drop(other);
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[test]
    fn a_deletion_takes_only_the_exact_path() {
        let root = temp_root("delete-exact-path");
        let conn = open_index(&root).expect("open");
        conn.execute("INSERT INTO chunks(content, path) VALUES ('one', 'a_%'), ('two', 'a_%'), ('other', 'abc'), ('no path', NULL)", []).expect("seed");
        crate::chunk_sources::apply_path_lookup(&root).expect("apply path lookup");
        delete_file_chunks(&conn, "missing").expect("nothing to delete");
        assert_eq!(count(&conn, "SELECT count(*) FROM chunks"), 4);
        delete_file_chunks(&conn, "a_%").expect("delete");
        for table in ["chunks", "chunk_sources"] {
            assert_eq!(
                count(
                    &conn,
                    &format!("SELECT count(*) FROM {table} WHERE path IS NULL OR path='abc'")
                ),
                2,
                "{table}"
            );
            assert_eq!(
                count(&conn, &format!("SELECT count(*) FROM {table}")),
                2,
                "{table}"
            );
        }
        // An older writer gave this file's text a row id still listed under
        // another path. The text stays.
        conn.execute("UPDATE chunk_sources SET path='stale' WHERE path='abc'", [])
            .expect("stale mapping");
        delete_file_chunks(&conn, "stale").expect("delete by a stale mapping");
        assert_eq!(
            count(&conn, "SELECT count(*) FROM chunks WHERE path='abc'"),
            1
        );
        conn.execute("INSERT INTO chunks(chunks) VALUES ('integrity-check')", [])
            .expect("FTS integrity");
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[test]
    fn a_scan_with_one_changed_file_reads_no_table_an_unchanged_scan_does_not() {
        let root = temp_root("scan-one-changed-reads");
        for index in 0..4 {
            write(
                &root,
                &format!("chronicle/2026071{index}/talents/note.md"),
                "# Note\n\nwords",
            );
        }
        scan_journal(&root, true).expect("scan");
        scan_journal(&root, false).expect("settle");
        let whole = |changed: usize| {
            let (report, log) = crate::db::statement_log::capture(|| {
                scan_journal(&root, false).expect("light scan")
            });
            assert_eq!(report.indexed, changed);
            let conn = Connection::open(db_path(&root)).expect("open index");
            crate::db::statement_log::whole_reads(&conn, &log, &["chunk_sources"])
        };
        let unchanged = whole(0);
        // Nor does an unchanged scan read every mapping.
        assert!(
            !unchanged.iter().any(|sql| sql.contains("chunk_sources")),
            "{unchanged:?}"
        );
        write(
            &root,
            "chronicle/20260711/talents/note.md",
            "# Note\n\nother, longer words",
        );
        let mut changed = whole(1);
        changed.retain(|sql| !unchanged.contains(sql));
        assert_eq!(changed, Vec::<String>::new());

        // The instrument sees the read this keeps out.
        let every_mapping = "SELECT rowid, path FROM chunk_sources";
        let conn = open_index(&root).expect("open index");
        assert_eq!(
            crate::db::statement_log::whole_reads(
                &conn,
                &[every_mapping.to_owned()],
                &["chunk_sources"]
            ),
            [every_mapping]
        );
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[test]
    fn a_scan_stopped_partway_and_run_again_matches_one_never_stopped() {
        let indexed = |stop: bool| {
            let root = temp_root(if stop {
                "scan-stopped"
            } else {
                "scan-unstopped"
            });
            let save = |text: &str| {
                for index in 0..4 {
                    write(
                        &root,
                        &format!("chronicle/2026071{index}/talents/note.md"),
                        &format!("# Note {index}\n\n{text}"),
                    );
                }
            };
            save("first");
            scan_journal(&root, true).expect("first scan");
            save("second, longer");
            fs::remove_file(root.join("chronicle/20260710/talents/note.md")).expect("remove one");
            if stop {
                // Refused once two of the three changed files are saved.
                let saved = || {
                    let conn = Connection::open(db_path(&root)).expect("open index");
                    count(
                        &conn,
                        "SELECT count(*) FROM chunks WHERE chunks MATCH 'second'",
                    )
                };
                let stopped = scan_journal_with_checkpoint(&root, true, &|| {
                    if saved() < 2 {
                        Ok(())
                    } else {
                        Err("stopped".to_owned())
                    }
                });
                assert!(stopped.is_err());
                assert_eq!(saved(), 2);
            }
            scan_journal(&root, true).expect("scan");
            let conn = open_index(&root).expect("open");
            let rows = conn
                .prepare(
                    "SELECT c.path, c.content, s.path, m.is_activity FROM chunks c \
                     LEFT JOIN chunk_sources s ON s.rowid=c.rowid \
                     LEFT JOIN activity_membership m ON m.rowid=c.rowid ORDER BY c.path, c.idx",
                )
                .expect("prepare")
                .query_map([], |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, Option<String>>(2)?,
                        row.get::<_, Option<i64>>(3)?,
                    ))
                })
                .expect("query")
                .collect::<Result<Vec<_>, _>>()
                .expect("rows");
            drop(conn);
            fs::remove_dir_all(root).expect("cleanup");
            rows
        };
        let whole = indexed(false);
        assert_eq!(whole.len(), 3);
        assert_eq!(indexed(true), whole);
    }

    #[test]
    fn a_deletion_without_the_path_lookup_refuses_and_leaves_every_row() {
        let root = temp_root("delete-lookup-not-ready");
        let note = "20260717/talents/note.md";
        let calendar = "20261019/phone_calendar/094000_300/calendar_note.jsonl";
        write(&root, &format!("chronicle/{note}"), "# Note\n\nwords");
        write(
            &root,
            &format!("chronicle/{calendar}"),
            include_str!("../../../fixtures/calendar_notes/golden.jsonl")
                .lines()
                .next()
                .expect("golden line"),
        );
        write_stream(&root, "20261019", "phone_calendar", "094000_300");
        write(
            &root,
            "streams/phone_calendar.json",
            &serde_json::json!({
                "name": "phone_calendar", "kind": "observer", "host": null, "platform": null,
                "created_at": 0, "last_day": null, "last_segment": null, "seq": 1,
                "cid": format!("sha256:{}", "a".repeat(64)), "source": "calendar",
            })
            .to_string(),
        );
        write_owner_zone(&root);
        scan_journal(&root, true).expect("scan");
        let conn = open_index(&root).expect("open");
        assert!(count(&conn, "SELECT count(*) FROM calendar_notes") > 0);
        conn.execute("UPDATE chunk_source_readiness SET ready=0 WHERE id=1", [])
            .expect("lookup not ready");
        let before = filed_rows(&conn);
        for path in [note, calendar] {
            // No transaction, so anything deleted before the refusal stays gone.
            assert!(delete_file_chunks(&conn, path).is_err(), "{path}");
            assert_eq!(filed_rows(&conn), before, "{path}");
        }
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup");
    }

    fn write_stream(root: &Path, day: &str, stream: &str, segment: &str) {
        write_stream_marker(root, day, stream, segment, stream);
    }

    fn write_stream_marker(
        root: &Path,
        day: &str,
        stream_dir: &str,
        segment: &str,
        marker_stream: &str,
    ) {
        let dir = root
            .join("chronicle")
            .join(day)
            .join(stream_dir)
            .join(segment);
        fs::create_dir_all(&dir).expect("create stream dir");
        fs::write(
            dir.join("stream.json"),
            format!(r#"{{"stream":"{marker_stream}"}}"#),
        )
        .expect("write stream marker");
    }

    fn count(conn: &Connection, sql: &str) -> i64 {
        conn.query_row(sql, [], |row| row.get(0)).expect("count")
    }

    fn chunk_row(
        conn: &Connection,
        path: &str,
    ) -> (String, String, String, Option<String>, String, String) {
        conn.query_row(
            "SELECT day, facet, agent, stream, time_bucket, content FROM chunks WHERE path=? ORDER BY idx LIMIT 1",
            [path],
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                    row.get(5)?,
                ))
            },
        )
        .expect("chunk metadata row")
    }

    fn chunk_content(conn: &Connection, path: &str) -> String {
        conn.prepare("SELECT content FROM chunks WHERE path=? ORDER BY idx")
            .expect("prepare chunk content")
            .query_map([path], |row| row.get::<_, String>(0))
            .expect("query chunk content")
            .map(|row| row.expect("chunk content row"))
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn file_mtime(conn: &Connection, path: &str) -> i64 {
        conn.query_row("SELECT mtime FROM files WHERE path=?", [path], |row| {
            row.get(0)
        })
        .expect("file mtime row")
    }

    fn seed_legacy_segment_aggregate(conn: &Connection, segment: &str) {
        conn.execute(
            "INSERT INTO chunks(content, path, day, facet, agent, stream, idx, time_bucket) VALUES (?, ?, ?, '', 'segment', '', 0, '')",
            params!["legacy segment aggregate", segment, &segment[..8]],
        )
        .expect("seed legacy segment aggregate");
    }

    fn reset_segment_aggregate_migration(conn: &Connection) {
        write_segment_aggregate_migration(conn, "", false)
            .expect("reset segment aggregate migration");
    }

    /// path, day, facet, agent, content, stream, idx, time_bucket
    type NonAggregateRow = (
        String,
        String,
        String,
        String,
        String,
        Option<String>,
        i64,
        String,
    );

    fn non_aggregate_rows(conn: &Connection) -> Vec<NonAggregateRow> {
        conn.prepare(
            "SELECT path, day, facet, agent, content, stream, idx, time_bucket FROM chunks WHERE agent!='segment' ORDER BY path, idx",
        )
        .expect("prepare non-aggregate rows")
        .query_map([], |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
                row.get(5)?,
                row.get(6)?,
                row.get(7)?,
            ))
        })
        .expect("query non-aggregate rows")
        .map(|row| row.expect("non-aggregate row"))
        .collect()
    }

    fn file_rows(conn: &Connection) -> Vec<(String, i64)> {
        conn.prepare("SELECT path, mtime FROM files ORDER BY path")
            .expect("prepare file rows")
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
            .expect("query file rows")
            .map(|row| row.expect("file row"))
            .collect()
    }

    fn entity_watermark(conn: &Connection) -> EntitySearchWatermark {
        read_entity_search_watermark(conn)
            .expect("read entity watermark")
            .expect("entity watermark row")
    }

    fn entity_rowids(conn: &Connection) -> BTreeMap<String, Vec<i64>> {
        let mut statement = conn
            .prepare("SELECT path, rowid FROM chunks WHERE agent='entity' ORDER BY path, idx")
            .expect("prepare entity rowids");
        let rows = statement
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
            })
            .expect("query entity rowids");
        let mut result = BTreeMap::new();
        for row in rows {
            let (path, rowid) = row.expect("entity rowid");
            result.entry(path).or_insert_with(Vec::new).push(rowid);
        }
        result
    }

    fn fts_segment_count(conn: &Connection) -> i64 {
        conn.query_row("SELECT count(DISTINCT segid) FROM chunks_idx", [], |row| {
            row.get(0)
        })
        .expect("count FTS segments")
    }

    fn seed_fragmented_chunks(conn: &mut Connection) {
        conn.execute(
            "INSERT INTO chunks(chunks, rank) VALUES('automerge', 0)",
            [],
        )
        .expect("disable FTS automatic merge");
        for rewrite in 0..20 {
            let tx = conn
                .unchecked_transaction()
                .expect("start fragmented rewrite");
            for path_index in 0..50 {
                let path = format!("fragment:{path_index}");
                let content = (0..300)
                    .map(|term| format!("rewrite{rewrite}_path{path_index}_term{term}"))
                    .collect::<Vec<_>>()
                    .join(" ");
                tx.execute("DELETE FROM chunks WHERE path=?", [&path])
                    .expect("delete fragmented path");
                tx.execute(
                    "INSERT INTO chunks(content, path, day, facet, agent, stream, idx, time_bucket) VALUES (?, ?, '', '', 'fragment', '', 0, '')",
                    params![content, path],
                )
                .expect("insert fragmented path");
            }
            tx.commit().expect("commit fragmented rewrite");
        }
    }

    fn edge_file_mtime(conn: &Connection, path: &str) -> Option<i64> {
        conn.query_row("SELECT mtime FROM edge_files WHERE path=?", [path], |row| {
            row.get(0)
        })
        .optional()
        .expect("edge file mtime query")
    }

    fn create_abort_trigger(
        conn: &Connection,
        name: &str,
        timing: &str,
        event: &str,
        table: &str,
        when_clause: Option<&str>,
    ) {
        let when_sql = when_clause
            .map(|clause| format!(" WHEN {clause}"))
            .unwrap_or_default();
        conn.execute(
            &format!(
                "CREATE TRIGGER {name} {timing} {event} ON {table}{when_sql} BEGIN SELECT RAISE(ABORT, '{name}'); END"
            ),
            [],
        )
        .expect("create abort trigger");
    }

    fn drop_trigger(conn: &Connection, name: &str) {
        conn.execute(&format!("DROP TRIGGER IF EXISTS {name}"), [])
            .expect("drop trigger");
    }

    fn assert_sqlite_and_fts_integrity(conn: &Connection) {
        let integrity: String = conn
            .query_row("PRAGMA integrity_check", [], |row| row.get(0))
            .expect("integrity check");
        assert_eq!(integrity, "ok");
        conn.execute("INSERT INTO chunks(chunks) VALUES('integrity-check')", [])
            .expect("fts integrity check");
    }

    fn seed_edge_entity(root: &Path, entity_id: &str, name: &str) {
        write(
            root,
            &format!("entities/{entity_id}/entity.json"),
            &format!(r#"{{"name":"{name}","type":"Person"}}"#),
        );
        write(
            root,
            &format!("facets/work/entities/{entity_id}/entity.json"),
            "{}",
        );
    }

    fn edge_rows(conn: &Connection) -> Vec<(String, String, i64, String, String)> {
        conn.prepare(
            "SELECT src, dst, weight, anchor, path FROM edges ORDER BY path, src, dst, weight",
        )
        .expect("prepare edge rows")
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, i64>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
            ))
        })
        .expect("query edge rows")
        .map(|row| row.expect("edge row"))
        .collect()
    }

    /// Edge source files and the scan's own markers; the input digests the
    /// refresh keeps are left out.
    fn edge_file_paths(conn: &Connection) -> Vec<String> {
        conn.prepare(
            "SELECT path FROM edge_files WHERE path NOT IN ('edges:extractor', 'edges:timezone', 'edges:speakers', 'edges:principal') \
             AND path NOT LIKE 'edges:candidates:%' ORDER BY path",
        )
            .expect("prepare edge files")
            .query_map([], |row| row.get::<_, String>(0))
            .expect("query edge files")
            .map(|row| row.expect("edge file row"))
            .collect()
    }

    /// Record what edges are resolved against as current, as a journal
    /// scanned by this version would have, so rows a test seeds are not
    /// refreshed as stale on its first scan.
    fn record_edge_inputs(conn: &mut Connection, root: &Path) {
        let _ = crate::edge_refresh::invalidate_edges(
            conn,
            root,
            &mut EdgeResolver::new(root),
            &|| Ok(()),
        );
    }

    type EdgeValueStorageRow = (
        String,
        String,
        String,
        String,
        String,
        String,
        String,
        String,
        String,
    );

    fn normalized_edge(
        path: &str,
        src_name: EdgeValue,
        dst_name: EdgeValue,
        label: EdgeValue,
        ts: EdgeValue,
    ) -> NormalizedEdge {
        NormalizedEdge {
            src: "alice".to_string(),
            dst: "bob".to_string(),
            kind: "works-with".to_string(),
            directed: 0,
            src_name,
            dst_name,
            day: Some("20260430".to_string()),
            facet: Some("work".to_string()),
            source: "observation".to_string(),
            path: path.to_string(),
            anchor: Some("anchor".to_string()),
            label,
            ts,
            weight: 1,
        }
    }

    #[test]
    fn clean_full_scan_marks_build_state_complete_with_live_counts() {
        let root = temp_root("complete-build-state");
        let rel = "20260717/talents/flow.md";
        write(
            &root,
            &format!("chronicle/{rel}"),
            "# Flow\n\ncomplete state",
        );
        reset_index(&root).expect("reset index");

        let report = scan_journal(&root, true).expect("clean full scan");
        assert_eq!(report.failed, 0);
        assert!(report.warnings.is_empty());
        let conn = open_index(&root).expect("open completed index");
        assert_eq!(
            read_index_build_state(&conn).expect("read build state"),
            Some(IndexBuildState {
                schema_version: 1,
                state: IndexBuildLifecycle::Complete,
                files_count: count(&conn, "SELECT count(*) FROM files"),
                chunks_count: count(&conn, "SELECT count(*) FROM chunks"),
            })
        );
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup complete build state root");
    }

    #[test]
    fn failed_full_scan_leaves_build_state_unchanged() {
        let root = temp_root("failed-build-state");
        let rel = "20260717/talents/flow.md";
        write(
            &root,
            &format!("chronicle/{rel}"),
            "# Flow\n\ninterrupted state",
        );
        reset_index(&root).expect("reset index");
        let conn = open_index(&root).expect("open reset index");
        create_abort_trigger(
            &conn,
            "abort_build_state_completion",
            "BEFORE",
            "INSERT",
            "files",
            Some("NEW.path='20260717/talents/flow.md'"),
        );
        drop(conn);

        scan_journal(&root, true).expect_err("trigger aborts full scan");
        let conn = open_index(&root).expect("open interrupted index");
        assert_eq!(
            read_index_build_state(&conn).expect("read build state"),
            Some(IndexBuildState {
                schema_version: 1,
                state: IndexBuildLifecycle::Building,
                files_count: 0,
                chunks_count: 0,
            })
        );
        drop_trigger(&conn, "abort_build_state_completion");
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup failed build state root");
    }

    #[test]
    fn full_scan_completion_gate_distinguishes_a_benign_skip_from_a_real_failure() {
        // Case 1: a benign, expected skip (an unclassified discovered file,
        // via a corrupt/unusable shape.json sidecar) does not block
        // completion — it now lands in benign_skips, not warnings.
        let root = temp_root("build-state-benign-skip-completes");
        write_discovered_shape_segment(&root, Some("not valid json"));
        let report = scan_journal(&root, true).expect("scan with benign skip");
        assert_eq!(report.failed, 0);
        assert!(
            report.warnings.is_empty(),
            "a benign skip must not warn: {:?}",
            report.warnings
        );
        assert_eq!(report.benign_skips.len(), 1);
        assert!(report.benign_skips[0].starts_with("unclassified discovered file skipped:"));
        let conn = open_index(&root).expect("open index");
        assert_eq!(
            read_index_build_state(&conn).expect("read build state"),
            Some(IndexBuildState {
                schema_version: 1,
                state: IndexBuildLifecycle::Complete,
                files_count: 0,
                chunks_count: 0,
            }),
            "a benign skip alone must still let a full build reach Complete"
        );
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup benign skip root");

        // Case 2: a genuine per-file content failure (invalid UTF-8, so
        // fs::read_to_string fails inside index_file) still blocks
        // completion — deliberately not reclassified by this change — even
        // alongside an unrelated benign skip in the same run.
        let root = temp_root("build-state-real-failure-blocks");
        write_discovered_shape_segment(&root, Some("not valid json"));
        let bad_path = root.join("chronicle/20260717/talents/flow.md");
        fs::create_dir_all(bad_path.parent().expect("test path should have parent"))
            .expect("create parent");
        fs::write(&bad_path, [0xFFu8, 0xFE, 0x00, 0xFF]).expect("write invalid utf8 content");
        let report = scan_journal(&root, true).expect("scan with real failure");
        assert_eq!(
            report.failed, 1,
            "a content read failure is a skip, a warning and a failed file"
        );
        assert_eq!(
            report.benign_skips.len(),
            1,
            "the unrelated benign skip is unaffected by the real failure"
        );
        assert_eq!(report.warnings.len(), 1);
        assert!(
            report.warnings[0]
                .to_string()
                .starts_with("content read failed for"),
            "unexpected warning: {}",
            report.warnings[0]
        );
        let conn = open_index(&root).expect("open index");
        assert_eq!(
            read_index_build_state(&conn).expect("read build state"),
            None,
            "a genuine failure must keep the build out of Complete, unlike the benign-only case above"
        );
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup real failure root");
    }

    #[test]
    fn light_scan_leaves_complete_build_state_unchanged() {
        let root = temp_root("light-build-state");
        write(
            &root,
            "chronicle/20260717/talents/flow.md",
            "# Flow\n\ncomplete state",
        );
        reset_index(&root).expect("reset index");
        scan_journal(&root, true).expect("clean full scan");
        let conn = open_index(&root).expect("open completed index");
        let before = read_index_build_state(&conn)
            .expect("read completed state")
            .expect("completed state row");
        drop(conn);

        // A new file arrives; the light scan indexes it but does not rewrite an
        // index that is already Complete, so the recorded counts stay put.
        write(
            &root,
            "chronicle/20260718/talents/flow.md",
            "# Flow\n\nlater",
        );
        let report = scan_journal(&root, false).expect("light scan");
        assert_eq!(report.indexed, 1);
        let conn = open_index(&root).expect("open light-scanned index");
        assert_eq!(
            read_index_build_state(&conn).expect("read state after light scan"),
            Some(before)
        );
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup light build state root");
    }

    #[test]
    fn clean_light_scan_marks_a_fresh_index_complete() {
        // Ordinary operation only ever light-scans, so this is how a fresh
        // journal's index becomes usable for recall and entity search.
        let root = temp_root("light-completes-fresh");
        write(
            &root,
            "chronicle/20260717/talents/flow.md",
            "# Flow\n\nfresh journal",
        );
        let report = scan_journal(&root, false).expect("light scan");
        assert_eq!(report.failed, 0);
        let conn = open_index(&root).expect("open light-scanned index");
        assert_eq!(
            read_index_build_state(&conn).expect("read build state"),
            Some(IndexBuildState {
                schema_version: 1,
                state: IndexBuildLifecycle::Complete,
                files_count: count(&conn, "SELECT count(*) FROM files"),
                chunks_count: count(&conn, "SELECT count(*) FROM chunks"),
            })
        );
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup light completes root");
    }

    #[test]
    fn a_failed_file_keeps_a_light_scan_out_of_complete_until_it_is_repaired() {
        let root = temp_root("light-failed-file");
        write(
            &root,
            "chronicle/20260716/talents/flow.md",
            "# Flow\n\nday one",
        );
        let bad_path = root.join("chronicle/20260717/talents/flow.md");
        fs::create_dir_all(bad_path.parent().expect("test path should have parent"))
            .expect("create parent");
        fs::write(&bad_path, [0xFFu8, 0xFE, 0x00, 0xFF]).expect("write invalid utf8 content");

        let report = scan_journal(&root, false).expect("light scan with a failure");
        assert_eq!(report.failed, 1);
        let conn = open_index(&root).expect("open index");
        assert_eq!(read_index_build_state(&conn).expect("read state"), None);
        drop(conn);

        fs::write(&bad_path, "# Flow\n\nday two").expect("repair content");
        let report = scan_journal(&root, false).expect("light scan after repair");
        assert_eq!(report.failed, 0);
        let conn = open_index(&root).expect("open index");
        assert_eq!(
            read_index_build_state(&conn)
                .expect("read state")
                .map(|state| state.state),
            Some(IndexBuildLifecycle::Complete)
        );
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup light failed file root");
    }

    /// Whether the check that runs every half minute leaves a full pass queued,
    /// an upgrade's or one that was asked for.
    fn queues_a_full_pass(root: &Path) -> bool {
        crate::todo::queue_upgrade_if_needed(root).expect("check for an upgrade");
        let queued = crate::todo::inspect(root).expect("read the queue").keys;
        [
            crate::todo::Token::ScanFull,
            crate::todo::Token::ScanGuarded,
        ]
        .iter()
        .any(|pass| queued.iter().any(|key| key == pass.key()))
    }

    fn speech_is_marked(root: &Path) -> bool {
        let conn = open_index(root).expect("open index");
        crate::generation::speech_transcripts_indexed(&conn).expect("read the speech mark")
    }

    fn says(words: &str) -> String {
        format!("{{\"start\":\"09:01:14\",\"speaker\":1,\"text\":\"{words}\"}}\n")
    }

    /// The transcripts in search, of these two.
    fn searchable(root: &Path) -> BTreeSet<String> {
        let conn = open_index(root).expect("open index");
        let mut read = conn
            .prepare("SELECT DISTINCT path FROM chunks WHERE path LIKE '%/audio.jsonl'")
            .expect("prepare");
        let rows = read.query_map([], |row| row.get(0)).expect("query");
        rows.map(|row| row.expect("path")).collect()
    }

    const HEARD: &str = "20260717/talk/090000_300/audio.jsonl";
    const UNREADABLE: &str = "20260717/talk/091000_300/audio.jsonl";

    fn two_transcripts_one_unreadable(root: &Path) {
        write(
            root,
            &format!("chronicle/{HEARD}"),
            &says("two cloaks by dusk"),
        );
        write(root, &format!("chronicle/{UNREADABLE}"), "");
        let path = root.join("chronicle").join(UNREADABLE);
        fs::write(path, [0xFFu8, 0xFE, 0x00, 0xFF]).expect("write bytes that aren't text");
    }

    #[test]
    fn a_full_pass_with_an_unreadable_transcript_is_the_last_one_it_needs() {
        let root = temp_root("speech-unreadable-full");
        two_transcripts_one_unreadable(&root);
        assert!(crate::todo::queue_build_if_absent(&root).expect("queue the build"));
        crate::todo::drain_now(&root).expect("run the full pass");

        assert_eq!(searchable(&root), BTreeSet::from([HEARD.to_owned()]));
        let status = crate::status::inspect_index(&root).expect("index status");
        assert_eq!(status.failed, BTreeSet::from([UNREADABLE.to_owned()]));
        let conn = open_index(&root).expect("open index");
        let state = read_index_build_state(&conn).expect("read build state");
        assert!(state.is_none_or(|state| state.state != IndexBuildLifecycle::Complete));
        drop(conn);
        // Agents aren't told that transcripts are still to come, and no later
        // version reads the whole journal again for this one.
        assert!(
            speech_is_marked(&root),
            "the full pass tried every transcript"
        );
        assert!(!queues_a_full_pass(&root));

        // Once it can be read, a light pass is enough.
        let words = says("false beards in the tiring house");
        write(&root, &format!("chronicle/{UNREADABLE}"), &words);
        let report = scan_journal(&root, false).expect("light scan");
        assert_eq!(report.failed, 0, "{report:?}");
        assert_eq!(searchable(&root).len(), 2);
        let status = crate::status::inspect_index(&root).expect("index status");
        assert!(status.failed.is_empty());
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[test]
    fn a_light_pass_with_an_unreadable_transcript_queues_one_full_pass() {
        let root = temp_root("speech-unreadable-light");
        two_transcripts_one_unreadable(&root);
        scan_journal(&root, false).expect("light scan");
        assert!(!speech_is_marked(&root));
        assert!(queues_a_full_pass(&root));
        crate::todo::drain_now(&root).expect("run the full pass");
        assert!(speech_is_marked(&root));
        assert!(!queues_a_full_pass(&root));
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[test]
    fn a_light_pass_that_keeps_a_missing_day_never_marks_the_speech_read() {
        let root = temp_root("speech-missing-day");
        write(
            &root,
            &format!("chronicle/{HEARD}"),
            &says("two cloaks by dusk"),
        );
        let missing = "20260716/talk/090000_300/audio.jsonl";
        write(
            &root,
            &format!("chronicle/{missing}"),
            &says("the day before"),
        );
        rescan_file(&root, Path::new(missing)).expect("index one file");
        fs::remove_dir_all(root.join("chronicle").join("20260716")).expect("remove the day");
        scan_journal(&root, false).expect("light scan");
        assert!(
            searchable(&root).contains(missing),
            "the day's rows are kept"
        );
        assert!(!speech_is_marked(&root));
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[test]
    fn a_retained_day_keeps_a_light_scan_out_of_complete_and_a_full_scan_clears_it() {
        // Built the way most indexes are: by single-file updates, never a scan.
        let root = temp_root("light-retained-day");
        write(
            &root,
            "chronicle/20260716/talents/flow.md",
            "# Flow\n\nday one",
        );
        write(
            &root,
            "chronicle/20260717/talents/flow.md",
            "# Flow\n\nday two",
        );
        rescan_file(&root, Path::new("20260716/talents/flow.md")).expect("index day one");
        fs::remove_dir_all(root.join("chronicle/20260716")).expect("remove day one");

        let report = scan_journal(&root, false).expect("light scan with a retained day");
        assert_eq!(report.failed, 0);
        assert!(
            report
                .warnings
                .iter()
                .any(|warning| warning.to_string().starts_with("light scan retained")),
            "expected a retained-day warning: {:?}",
            report.warnings
        );
        let conn = open_index(&root).expect("open index");
        assert_eq!(read_index_build_state(&conn).expect("read state"), None);
        drop(conn);

        scan_journal(&root, true).expect("full scan");
        let conn = open_index(&root).expect("open index");
        assert_eq!(
            read_index_build_state(&conn)
                .expect("read state")
                .map(|state| state.state),
            Some(IndexBuildLifecycle::Complete)
        );
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup light retained root");
    }

    #[test]
    fn a_warning_without_a_failure_does_not_keep_a_light_scan_out_of_complete() {
        let root = temp_root("light-warning-completes");
        write(
            &root,
            "chronicle/20260717/default/090000_300/talents/flow.md",
            "# Flow\n\nwarned",
        );
        write(
            &root,
            "chronicle/20260717/default/090000_300/stream.json",
            "not json",
        );
        let report = scan_journal(&root, false).expect("light scan with a warning");
        assert_eq!(report.failed, 0);
        assert!(
            report
                .warnings
                .iter()
                .any(|warning| warning.to_string().starts_with("stream marker JSON failed")),
            "expected a stream marker warning: {:?}",
            report.warnings
        );
        let conn = open_index(&root).expect("open index");
        assert_eq!(
            read_index_build_state(&conn)
                .expect("read state")
                .map(|state| state.state),
            Some(IndexBuildLifecycle::Complete)
        );
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup light warning root");
    }

    #[test]
    fn a_light_scan_finishes_an_interrupted_reset_and_an_aborted_one_changes_nothing() {
        let root = temp_root("light-after-reset");
        write(
            &root,
            "chronicle/20260717/talents/flow.md",
            "# Flow\n\nreset",
        );
        reset_index(&root).expect("reset index");
        let conn = open_index(&root).expect("open reset index");
        create_abort_trigger(
            &conn,
            "abort_light_after_reset",
            "BEFORE",
            "INSERT",
            "files",
            Some("NEW.path='20260717/talents/flow.md'"),
        );
        drop(conn);
        scan_journal(&root, false).expect_err("trigger aborts light scan");
        let conn = open_index(&root).expect("open aborted index");
        assert_eq!(
            read_index_build_state(&conn)
                .expect("read state")
                .map(|state| state.state),
            Some(IndexBuildLifecycle::Building)
        );
        drop_trigger(&conn, "abort_light_after_reset");
        drop(conn);

        scan_journal(&root, false).expect("light scan after reset");
        let conn = open_index(&root).expect("open rebuilt index");
        assert_eq!(
            read_index_build_state(&conn).expect("read state"),
            Some(IndexBuildState {
                schema_version: 1,
                state: IndexBuildLifecycle::Complete,
                files_count: count(&conn, "SELECT count(*) FROM files"),
                chunks_count: count(&conn, "SELECT count(*) FROM chunks"),
            })
        );
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup light after reset root");
    }

    #[test]
    fn insert_normalized_edges_binds_edge_value_variants() {
        let root = temp_root("edge-value-bind");
        let conn = open_index(&root).expect("open index");
        let rows = vec![
            normalized_edge(
                "row-null-text-int-float",
                EdgeValue::Null,
                EdgeValue::Text("target".to_string()),
                EdgeValue::Int(12),
                EdgeValue::Float(1.5),
            ),
            normalized_edge(
                "row-int-float-text-text",
                EdgeValue::Int(7),
                EdgeValue::Float(2.5),
                EdgeValue::Text("label".to_string()),
                EdgeValue::Text("not-a-time".to_string()),
            ),
            normalized_edge(
                "row-text-null-null-int",
                EdgeValue::Text("source".to_string()),
                EdgeValue::Null,
                EdgeValue::Null,
                EdgeValue::Int(42),
            ),
        ];

        assert_eq!(
            insert_normalized_edges(&conn, &rows).expect("insert normalized edges"),
            3
        );
        let stored: Vec<EdgeValueStorageRow> = conn
            .prepare(
                "SELECT path, typeof(src_name), quote(src_name), typeof(dst_name), quote(dst_name), typeof(label), quote(label), typeof(ts), quote(ts) FROM edges ORDER BY path",
            )
            .expect("prepare edge value query")
            .query_map([], |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                    row.get(5)?,
                    row.get(6)?,
                    row.get(7)?,
                    row.get(8)?,
                ))
            })
            .expect("query edge values")
            .map(|row| row.expect("edge value row"))
            .collect();
        assert_eq!(
            stored,
            vec![
                (
                    "row-int-float-text-text".to_string(),
                    "text".to_string(),
                    "'7'".to_string(),
                    "text".to_string(),
                    "'2.5'".to_string(),
                    "text".to_string(),
                    "'label'".to_string(),
                    "text".to_string(),
                    "'not-a-time'".to_string(),
                ),
                (
                    "row-null-text-int-float".to_string(),
                    "null".to_string(),
                    "NULL".to_string(),
                    "text".to_string(),
                    "'target'".to_string(),
                    "text".to_string(),
                    "'12'".to_string(),
                    "real".to_string(),
                    "1.5".to_string(),
                ),
                (
                    "row-text-null-null-int".to_string(),
                    "text".to_string(),
                    "'source'".to_string(),
                    "null".to_string(),
                    "NULL".to_string(),
                    "null".to_string(),
                    "NULL".to_string(),
                    "integer".to_string(),
                    "42".to_string(),
                ),
            ]
        );
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup edge value bind root");
    }

    #[test]
    fn scan_observation_container_passthrough_fails_before_partial_insert() {
        let root = temp_root("edge-observation-container-failure");
        let rel = "facets/work/entities/source/observations.jsonl";
        let expected_warning = "Skipping edge extraction for facets/work/entities/source/observations.jsonl: edge field label does not support object";
        write(
            &root,
            rel,
            r#"{"observed_at":1777556000000,"source_day":"20260430","relation":{"kind":"works-with","target_entity_id":"target","target_name":"Target","note":"valid"}}
{"observed_at":1777556100000,"source_day":"20260430","relation":{"kind":"works-with","target_entity_id":"other","target_name":"Other","note":{"bad":true}}}
"#,
        );

        let report = scan_journal(&root, true).expect("scan observation failure");
        assert_eq!(report.edges_indexed, 1);
        assert_eq!(report.edge_rows_inserted, 0);
        assert_eq!(report.failed, 1);
        assert!(
            report
                .warnings
                .iter()
                .any(|warning| { warning.to_string() == expected_warning })
        );
        let conn = Connection::open(db_path(&root)).expect("open db");
        assert_eq!(count(&conn, "SELECT count(*) FROM edges"), 0);
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM edge_files WHERE path='facets/work/entities/source/observations.jsonl'"
            ),
            0
        );
        assert_sqlite_and_fts_integrity(&conn);
        drop(conn);

        let retry = scan_journal(&root, true).expect("retry observation failure");
        assert_eq!(retry.edges_indexed, 1);
        assert_eq!(retry.edge_rows_inserted, 0);
        assert_eq!(retry.failed, 1);
        assert!(
            retry
                .warnings
                .iter()
                .any(|warning| warning.to_string() == expected_warning)
        );
        let conn = Connection::open(db_path(&root)).expect("open db after retry");
        assert_eq!(count(&conn, "SELECT count(*) FROM edges"), 0);
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM edge_files WHERE path='facets/work/entities/source/observations.jsonl'",
            ),
            0
        );
        assert_sqlite_and_fts_integrity(&conn);
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup observation failure root");
    }

    #[test]
    fn a_speaker_label_file_indexed_without_a_stamp_is_stamped_once_its_recording_reads() {
        let root = temp_root("label-stamp-heals");
        let rel = "20240101/default/090000_300/talents/speaker_labels.json";
        write(&root, &format!("chronicle/{rel}"), "{}");
        // An audio name that isn't a file leaves the recording's evidence unreadable.
        let audio = root.join("chronicle/20240101/default/090000_300/audio.jsonl");
        fs::create_dir_all(&audio).expect("unreadable audio");
        let stamp = |root: &Path| {
            Connection::open(db_path(root))
                .expect("open db")
                .query_row(
                    "SELECT version FROM speaker_edge_inputs WHERE path=?",
                    [rel],
                    |row| row.get::<_, String>(0),
                )
                .optional()
                .expect("stamp query")
        };

        assert_eq!(
            scan_journal(&root, false)
                .expect("first scan")
                .edges_indexed,
            1
        );
        assert_eq!(stamp(&root), None);
        let conn = Connection::open(db_path(&root)).expect("open db");
        assert_eq!(
            edge_file_mtime(&conn, rel),
            Some(file_mtime_secs(&root.join(format!("chronicle/{rel}"))).expect("label mtime"))
        );
        drop(conn);

        // While the evidence stays unreadable there is nothing to stamp, so the
        // file is not indexed again on every scan.
        assert_eq!(
            scan_journal(&root, false)
                .expect("unchanged scan")
                .edges_indexed,
            0
        );
        assert_eq!(stamp(&root), None);

        fs::remove_dir(&audio).expect("readable audio");
        let expected = solstone_core_indexer::activity_speech::edge_inputs(&root, rel);
        assert!(expected.is_some());
        assert_eq!(
            scan_journal(&root, false)
                .expect("healing scan")
                .edges_indexed,
            1
        );
        assert_eq!(stamp(&root), expected);
        assert_eq!(
            scan_journal(&root, false)
                .expect("settled scan")
                .edges_indexed,
            0
        );
        fs::remove_dir_all(root).expect("cleanup label stamp root");
    }

    #[test]
    fn scan_indexes_copresence_edges_and_second_scan_is_zero_delta() {
        let root = temp_root("edge-copresence");
        seed_edge_entity(&root, "alice", "Alice Edge");
        seed_edge_entity(&root, "bob", "Bob Edge");
        seed_edge_entity(&root, "cora", "Cora Edge");
        write(
            &root,
            "facets/work/entities/20260304.jsonl",
            r#"{"name":"Alice Edge","segments":["20260304/default/090000_300","20260304/default/090500_300"]}
{"name":"Bob Edge","segments":["20260304/default/090000_300","20260304/default/090500_300"]}
{"name":"Cora Edge","segments":["20260304/default/090500_300"]}
"#,
        );

        let report = scan_journal(&root, true).expect("scan edge copresence");
        assert_eq!(report.edges_indexed, 1);
        assert_eq!(report.edge_rows_inserted, 3);
        let conn = Connection::open(db_path(&root)).expect("open db");
        assert_eq!(
            edge_rows(&conn),
            vec![
                (
                    "alice".to_string(),
                    "bob".to_string(),
                    2,
                    "20260304/default/090000_300".to_string(),
                    "facets/work/entities/20260304.jsonl".to_string(),
                ),
                (
                    "alice".to_string(),
                    "cora".to_string(),
                    1,
                    "20260304/default/090500_300".to_string(),
                    "facets/work/entities/20260304.jsonl".to_string(),
                ),
                (
                    "bob".to_string(),
                    "cora".to_string(),
                    1,
                    "20260304/default/090500_300".to_string(),
                    "facets/work/entities/20260304.jsonl".to_string(),
                ),
            ]
        );
        drop(conn);

        let second = scan_journal(&root, true).expect("second edge scan");
        assert_eq!(second.edges_indexed, 0);
        assert_eq!(second.edge_rows_inserted, 0);
        let conn = Connection::open(db_path(&root)).expect("open db after second scan");
        assert_eq!(count(&conn, "SELECT count(*) FROM edges"), 3);
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup edge copresence root");
    }

    #[test]
    fn scan_edge_failure_preserves_prior_rows_mtime_and_keeps_sibling() {
        let root = temp_root("edge-failure");
        seed_edge_entity(&root, "alice", "Alice Edge");
        seed_edge_entity(&root, "bob", "Bob Edge");
        write(
            &root,
            "facets/work/entities/20260304.jsonl",
            r#"{"name":"Alice Edge","segments":["s1"]}
{"name":"Bob Edge","segments":["s1"]}
"#,
        );
        write(
            &root,
            "facets/work/entities/20260230.jsonl",
            r#"{"name":"Alice Edge","segments":["s2"]}
{"name":"Bob Edge","segments":["s2"]}
"#,
        );
        let mut conn = open_index(&root).expect("open index");
        record_edge_inputs(&mut conn, &root);
        conn.execute(
            "INSERT INTO edges(src, dst, kind, directed, source, path, weight) VALUES (?, ?, ?, ?, ?, ?, ?)",
            params![
                "stale",
                "edge",
                "co-present",
                0_i64,
                "co-presence",
                "facets/work/entities/20260230.jsonl",
                1_i64,
            ],
        )
        .expect("seed stale edge");
        conn.execute(
            "REPLACE INTO edge_files(path, mtime) VALUES (?, ?)",
            params!["facets/work/entities/20260230.jsonl", 0_i64],
        )
        .expect("seed stale edge mtime");
        drop(conn);

        let report = scan_journal(&root, true).expect("scan edge failure");
        assert_eq!(report.edges_indexed, 2);
        assert_eq!(report.edge_rows_inserted, 1);
        assert_eq!(report.failed, 1);
        assert!(report.warnings.iter().any(|warning| {
            warning
                .to_string()
                .starts_with("Skipping edge extraction for facets/work/entities/20260230.jsonl")
        }));
        let conn = Connection::open(db_path(&root)).expect("open db");
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM edges WHERE path='facets/work/entities/20260230.jsonl'"
            ),
            1
        );
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM edges WHERE path='facets/work/entities/20260304.jsonl'"
            ),
            1
        );
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM edge_files WHERE path='facets/work/entities/20260230.jsonl'"
            ),
            1
        );
        assert_eq!(
            edge_file_mtime(&conn, "facets/work/entities/20260230.jsonl"),
            Some(0)
        );
        assert_sqlite_and_fts_integrity(&conn);
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup edge failure root");
    }

    #[test]
    fn scan_candidate_load_failure_preserves_stale_rows_and_retries() {
        let root = temp_root("edge-candidate-load-failure");
        write(&root, "entities", "not a directory");
        write(&root, "facets/work/entities/alice/entity.json", "{}");
        write(
            &root,
            "facets/work/entities/20260304.jsonl",
            r#"{"name":"Alice Edge","segments":["s1"]}
{"name":"Bob Edge","segments":["s1"]}
"#,
        );
        let mut conn = open_index(&root).expect("open index");
        record_edge_inputs(&mut conn, &root);
        conn.execute(
            "INSERT INTO edges(src, dst, kind, directed, source, path, weight) VALUES (?, ?, ?, ?, ?, ?, ?)",
            params![
                "stale",
                "edge",
                "co-present",
                0_i64,
                "co-presence",
                "facets/work/entities/20260304.jsonl",
                1_i64,
            ],
        )
        .expect("seed stale edge");
        conn.execute(
            "REPLACE INTO edge_files(path, mtime) VALUES (?, ?)",
            params!["facets/work/entities/20260304.jsonl", 0_i64],
        )
        .expect("seed stale edge mtime");
        drop(conn);

        let report = scan_journal(&root, true).expect("scan candidate load failure");
        assert_eq!(report.edges_indexed, 1);
        assert_eq!(report.edge_rows_inserted, 0);
        assert_eq!(report.failed, 1);
        assert!(report.warnings.iter().any(|warning| {
            warning
                .to_string()
                .starts_with("Skipping edge extraction for facets/work/entities/20260304.jsonl")
                && warning.to_string().contains("candidate load failed")
        }));
        let conn = Connection::open(db_path(&root)).expect("open db");
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM edges WHERE path='facets/work/entities/20260304.jsonl'"
            ),
            1
        );
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM edge_files WHERE path='facets/work/entities/20260304.jsonl'"
            ),
            1
        );
        assert_eq!(
            edge_file_mtime(&conn, "facets/work/entities/20260304.jsonl"),
            Some(0)
        );
        assert_sqlite_and_fts_integrity(&conn);
        drop(conn);

        fs::remove_file(root.join("entities")).expect("remove blocking entities file");
        seed_edge_entity(&root, "alice", "Alice Edge");
        seed_edge_entity(&root, "bob", "Bob Edge");
        let retry = scan_journal(&root, true).expect("retry candidate load");
        assert_eq!(retry.edges_indexed, 1);
        assert_eq!(retry.edge_rows_inserted, 1);
        assert_eq!(retry.failed, 0);
        let conn = Connection::open(db_path(&root)).expect("open db after retry");
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM edges WHERE path='facets/work/entities/20260304.jsonl'"
            ),
            1
        );
        assert!(edge_file_mtime(&conn, "facets/work/entities/20260304.jsonl").unwrap() > 0);
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup candidate load failure root");
    }

    #[test]
    fn scan_invalid_segment_edge_file_skips_and_advances_mtime() {
        let root = temp_root("edge-invalid-segment");
        write(
            &root,
            "facets/999999_300/entities/20260304.jsonl",
            r#"{"name":"Nobody","segments":["s1"]}"#,
        );
        let report = scan_journal(&root, true).expect("scan invalid segment");
        assert_eq!(report.edges_indexed, 1);
        assert_eq!(report.edge_rows_inserted, 0);
        assert!(
            report
                .warnings
                .iter()
                .any(|warning| warning.to_string().starts_with(
                    "Skipping edge extraction for facets/999999_300/entities/20260304.jsonl"
                ))
        );
        let conn = Connection::open(db_path(&root)).expect("open db");
        assert_eq!(count(&conn, "SELECT count(*) FROM edges"), 0);
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM edge_files WHERE path='facets/999999_300/entities/20260304.jsonl'"
            ),
            1
        );
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup invalid segment edge root");
    }

    #[test]
    fn rebuild_edges_reports_invalid_segments_as_skipped_and_json_errors_as_failed() {
        let root = temp_root("edge-rebuild-counters");
        write(
            &root,
            "chronicle/20260430/default/999999_300/screen.jsonl",
            r#"{"content":{}}"#,
        );
        write(
            &root,
            "chronicle/20260430/default/090000_300/talents/documents.json",
            "{not json",
        );

        write(
            &root,
            "chronicle/20260430/default/083259_draft/screen.jsonl",
            "{}",
        );
        write(
            &root,
            "chronicle/20260430/default/090000_300_extra/talents/documents.json",
            "{}",
        );
        let report = rebuild_edges(&root).expect("rebuild invalid and failed edges");
        assert_eq!(report.files, 4);
        assert_eq!(report.rows, 0);
        assert_eq!(report.skipped, 3);
        assert_eq!(report.failed, 1);
        assert!(report.warnings.iter().any(|warning| {
            warning.to_string().starts_with(
                "Skipping edge extraction for 20260430/default/999999_300/screen.jsonl",
            ) && warning
                .to_string()
                .contains("invalid segment key 999999_300")
        }));
        assert!(report.warnings.iter().any(|warning| {
            warning.to_string().starts_with(
                "Skipping edge extraction for 20260430/default/090000_300/talents/documents.json",
            ) && warning
                .to_string()
                .contains("edge source JSON parse failed")
        }));
        fs::remove_dir_all(root).expect("cleanup edge rebuild counters root");
    }

    #[test]
    fn scan_removed_edge_file_deletes_rows_and_mtime() {
        let root = temp_root("edge-removed-file");
        seed_edge_entity(&root, "alice", "Alice Edge");
        seed_edge_entity(&root, "bob", "Bob Edge");
        let rel = "facets/work/entities/20260304.jsonl";
        write(
            &root,
            rel,
            r#"{"name":"Alice Edge","segments":["s1"]}
{"name":"Bob Edge","segments":["s1"]}
"#,
        );
        let report = scan_journal(&root, true).expect("initial edge scan");
        assert_eq!(report.edges_indexed, 1);
        assert_eq!(report.edge_rows_inserted, 1);
        let conn = Connection::open(db_path(&root)).expect("open db");
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM edges WHERE path='facets/work/entities/20260304.jsonl'"
            ),
            1
        );
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM edge_files WHERE path='facets/work/entities/20260304.jsonl'"
            ),
            1
        );
        drop(conn);

        fs::remove_file(root.join(rel)).expect("remove edge source");
        let report = scan_journal(&root, true).expect("scan removed edge source");
        assert_eq!(report.edges_removed, 1);
        let conn = Connection::open(db_path(&root)).expect("open db after remove");
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM edges WHERE path='facets/work/entities/20260304.jsonl'"
            ),
            0
        );
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM edge_files WHERE path='facets/work/entities/20260304.jsonl'"
            ),
            0
        );
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup removed edge file root");
    }

    #[test]
    fn scan_removed_edge_trigger_failure_preserves_rows_and_mtime() {
        let root = temp_root("edge-removal-trigger-rollback");
        seed_edge_entity(&root, "alice", "Alice Edge");
        seed_edge_entity(&root, "bob", "Bob Edge");
        let rel = "facets/work/entities/20260304.jsonl";
        write(
            &root,
            rel,
            r#"{"name":"Alice Edge","segments":["s1"]}
{"name":"Bob Edge","segments":["s1"]}
"#,
        );
        scan_journal(&root, true).expect("initial edge scan");
        let conn = open_index(&root).expect("open index");
        let prior_mtime = edge_file_mtime(&conn, rel).expect("prior edge mtime");
        create_abort_trigger(
            &conn,
            "abort_edge_file_delete",
            "BEFORE",
            "DELETE",
            "edge_files",
            Some("OLD.path='facets/work/entities/20260304.jsonl'"),
        );
        drop(conn);
        fs::remove_file(root.join(rel)).expect("remove edge source");

        let error = scan_journal(&root, true).expect_err("trigger aborts edge removal");
        assert!(error.to_string().contains("abort_edge_file_delete"));
        let conn = Connection::open(db_path(&root)).expect("open db after failed edge removal");
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM edges WHERE path='facets/work/entities/20260304.jsonl'"
            ),
            1
        );
        assert_eq!(edge_file_mtime(&conn, rel), Some(prior_mtime));
        assert_sqlite_and_fts_integrity(&conn);
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup edge removal trigger root");
    }

    #[test]
    fn scan_changed_edge_file_replaces_rows() {
        let root = temp_root("edge-changed-file");
        seed_edge_entity(&root, "alice", "Alice Edge");
        seed_edge_entity(&root, "bob", "Bob Edge");
        seed_edge_entity(&root, "cora", "Cora Edge");
        let rel = "facets/work/entities/20260304.jsonl";
        write(
            &root,
            rel,
            r#"{"name":"Alice Edge","segments":["s1"]}
{"name":"Bob Edge","segments":["s1"]}
"#,
        );
        scan_journal(&root, true).expect("initial edge scan");
        let conn = open_index(&root).expect("open index");
        assert_eq!(
            edge_rows(&conn),
            vec![(
                "alice".to_string(),
                "bob".to_string(),
                1,
                "s1".to_string(),
                "facets/work/entities/20260304.jsonl".to_string(),
            )]
        );
        conn.execute("UPDATE edge_files SET mtime=0 WHERE path=?", [rel])
            .expect("force edge reextract");
        drop(conn);
        write(
            &root,
            rel,
            r#"{"name":"Alice Edge","segments":["s2"]}
{"name":"Cora Edge","segments":["s2"]}
"#,
        );

        let report = scan_journal(&root, true).expect("changed edge scan");
        assert_eq!(report.edges_indexed, 1);
        assert_eq!(report.edge_rows_inserted, 1);
        let conn = Connection::open(db_path(&root)).expect("open db after changed scan");
        assert_eq!(
            edge_rows(&conn),
            vec![(
                "alice".to_string(),
                "cora".to_string(),
                1,
                "s2".to_string(),
                "facets/work/entities/20260304.jsonl".to_string(),
            )]
        );
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup changed edge file root");
    }

    #[test]
    fn scan_edge_trigger_failure_rolls_back_one_file_and_keeps_sibling() {
        let root = temp_root("edge-trigger-rollback");
        seed_edge_entity(&root, "alice", "Alice Edge");
        seed_edge_entity(&root, "bob", "Bob Edge");
        seed_edge_entity(&root, "cora", "Cora Edge");
        let failed_rel = "facets/work/entities/20260304.jsonl";
        let sibling_rel = "facets/work/entities/20260305.jsonl";
        write(
            &root,
            failed_rel,
            r#"{"name":"Alice Edge","segments":["old-failed"]}
{"name":"Bob Edge","segments":["old-failed"]}
"#,
        );
        write(
            &root,
            sibling_rel,
            r#"{"name":"Alice Edge","segments":["old-sibling"]}
{"name":"Cora Edge","segments":["old-sibling"]}
"#,
        );
        scan_journal(&root, true).expect("initial edge scan");
        let conn = open_index(&root).expect("open index");
        conn.execute(
            "UPDATE edge_files SET mtime=0 WHERE path IN (?, ?)",
            params![failed_rel, sibling_rel],
        )
        .expect("force edge reindex");
        create_abort_trigger(
            &conn,
            "abort_failed_edge_mtime",
            "BEFORE",
            "INSERT",
            "edge_files",
            Some("NEW.path='facets/work/entities/20260304.jsonl'"),
        );
        drop(conn);
        write(
            &root,
            failed_rel,
            r#"{"name":"Alice Edge","segments":["new-failed"]}
{"name":"Cora Edge","segments":["new-failed"]}
"#,
        );
        write(
            &root,
            sibling_rel,
            r#"{"name":"Bob Edge","segments":["new-sibling"]}
{"name":"Cora Edge","segments":["new-sibling"]}
"#,
        );

        let report = scan_journal(&root, true).expect("edge trigger scan");
        assert_eq!(report.edges_indexed, 2);
        assert_eq!(report.edge_rows_inserted, 1);
        assert_eq!(report.failed, 1);
        assert!(report.warnings.iter().any(|warning| {
            warning
                .to_string()
                .contains("facets/work/entities/20260304.jsonl")
                && warning.to_string().contains("abort_failed_edge_mtime")
        }));
        let conn = Connection::open(db_path(&root)).expect("open db after failed edge scan");
        let rows = edge_rows(&conn);
        assert!(rows.iter().any(|row| {
            row.0 == "alice" && row.1 == "bob" && row.3 == "old-failed" && row.4 == failed_rel
        }));
        assert!(rows.iter().any(|row| {
            row.0 == "bob" && row.1 == "cora" && row.3 == "new-sibling" && row.4 == sibling_rel
        }));
        assert_eq!(edge_file_mtime(&conn, failed_rel), Some(0));
        assert!(edge_file_mtime(&conn, sibling_rel).unwrap() > 0);
        assert_sqlite_and_fts_integrity(&conn);
        drop_trigger(&conn, "abort_failed_edge_mtime");
        drop(conn);

        let retry = scan_journal(&root, true).expect("edge trigger retry");
        assert_eq!(retry.edges_indexed, 1);
        assert_eq!(retry.edge_rows_inserted, 1);
        assert_eq!(retry.failed, 0);
        let conn = Connection::open(db_path(&root)).expect("open db after edge retry");
        let rows = edge_rows(&conn);
        assert!(rows.iter().any(|row| {
            row.0 == "alice" && row.1 == "cora" && row.3 == "new-failed" && row.4 == failed_rel
        }));
        assert!(rows.iter().any(|row| {
            row.0 == "bob" && row.1 == "cora" && row.3 == "new-sibling" && row.4 == sibling_rel
        }));
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup edge trigger root");
    }

    #[test]
    fn scan_edge_interruption_rolls_back_target_savepoint_and_retries() {
        let root = temp_root("edge-interruption");
        seed_edge_entity(&root, "alice", "Alice Edge");
        seed_edge_entity(&root, "bob", "Bob Edge");
        seed_edge_entity(&root, "cora", "Cora Edge");
        let first = "facets/work/entities/20260304.jsonl";
        let target = "facets/work/entities/20260305.jsonl";
        let last = "facets/work/entities/20260306.jsonl";
        write(
            &root,
            first,
            r#"{"name":"Alice Edge","segments":["first"]}
{"name":"Bob Edge","segments":["first"]}
"#,
        );
        write(
            &root,
            target,
            r#"{"name":"Alice Edge","segments":["target"]}
{"name":"Cora Edge","segments":["target"]}
"#,
        );
        write(
            &root,
            last,
            r#"{"name":"Bob Edge","segments":["last"]}
{"name":"Cora Edge","segments":["last"]}
"#,
        );
        let conn = open_index(&root).expect("open index");
        create_abort_trigger(
            &conn,
            "abort_middle_edge_file",
            "BEFORE",
            "INSERT",
            "edge_files",
            Some("NEW.path='facets/work/entities/20260305.jsonl'"),
        );
        drop(conn);

        let report = scan_journal(&root, true).expect("edge scan survives savepoint rollback");
        assert_eq!(report.edges_indexed, 3);
        assert_eq!(report.edge_rows_inserted, 2);
        assert_eq!(report.failed, 1);
        let conn = Connection::open(db_path(&root)).expect("open db after interruption");
        assert!(edge_file_mtime(&conn, first).is_some());
        assert_eq!(edge_file_mtime(&conn, target), None);
        assert!(edge_file_mtime(&conn, last).is_some());
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM edges WHERE path='facets/work/entities/20260305.jsonl'"
            ),
            0
        );
        drop_trigger(&conn, "abort_middle_edge_file");
        drop(conn);

        let retry = scan_journal(&root, true).expect("retry target edge file");
        assert_eq!(retry.edges_indexed, 1);
        assert_eq!(retry.edge_rows_inserted, 1);
        let conn = Connection::open(db_path(&root)).expect("open db after retry");
        assert!(edge_file_mtime(&conn, target).is_some());
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup edge interruption root");
    }

    fn edge_rowids(conn: &Connection, path: &str) -> Vec<i64> {
        conn.prepare("SELECT rowid FROM edges WHERE path=? ORDER BY rowid")
            .expect("prepare edge rowids")
            .query_map([path], |row| row.get(0))
            .expect("query edge rowids")
            .map(|row| row.expect("edge rowid"))
            .collect()
    }

    #[test]
    fn a_new_alias_reaches_an_unchanged_day_through_only_the_files_that_named_it() {
        let root = temp_root("edge-alias-refresh");
        seed_edge_entity(&root, "alice", "Alice Edge");
        seed_edge_entity(&root, "bob", "Bob Edge");
        let named = "facets/work/entities/20260304.jsonl";
        let other = "facets/work/entities/20260305.jsonl";
        write(
            &root,
            named,
            r#"{"name":"Ally","segments":["s1"]}
{"name":"Bob Edge","segments":["s1"]}
"#,
        );
        write(
            &root,
            other,
            r#"{"name":"Alice Edge","segments":["s2"]}
{"name":"Bob Edge","segments":["s2"]}
"#,
        );
        scan_journal(&root, true).expect("scan before alias");
        let conn = Connection::open(db_path(&root)).expect("open db");
        assert!(edge_rowids(&conn, named).is_empty());
        let other_rows = edge_rowids(&conn, other);
        assert_eq!(other_rows.len(), 1);
        drop(conn);

        write(
            &root,
            "entities/alice/entity.json",
            r#"{"name":"Alice Edge","type":"Person","aka":["Ally"]}"#,
        );
        // An entity change marks only the file that named the alias, and its
        // rows stay as they were until a refresh reaches it.
        let admission = IndexAdmission::acquire(&root, "test").expect("admission");
        let stale = invalidate_edges_admitted(&root, &admission, &|| Ok(())).expect("invalidate");
        drop(admission);
        assert_eq!(stale, 1);
        let conn = Connection::open(db_path(&root)).expect("open db after marking");
        assert!(edge_rowids(&conn, named).is_empty());
        drop(conn);

        let report = rebuild_edges(&root).expect("refresh after alias");
        assert_eq!((report.files, report.rows, report.remaining), (1, 1, 0));
        let conn = Connection::open(db_path(&root)).expect("open db after alias");
        assert_eq!(
            edge_rows(&conn)
                .into_iter()
                .filter(|row| row.4 == named)
                .map(|row| (row.0, row.1))
                .collect::<Vec<_>>(),
            vec![("alice".to_string(), "bob".to_string())]
        );
        assert_eq!(edge_rowids(&conn, other), other_rows);
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup alias refresh root");
    }

    #[test]
    fn an_entity_made_a_place_leaves_the_activities_it_was_connected_in() {
        let root = temp_root("edge-refresh-made-a-place");
        seed_edge_entity(&root, "austin", "Austin");
        seed_edge_entity(&root, "priya", "Priya");
        let met = "facets/work/activities/20260304.jsonl";
        let alone = "facets/work/activities/20260305.jsonl";
        write(
            &root,
            met,
            "{\"id\":\"a\",\"activity\":\"meeting\",\"participation\":[\
             {\"role\":\"attendee\",\"entity_id\":\"austin\"},\
             {\"role\":\"attendee\",\"entity_id\":\"priya\"}]}\n",
        );
        write(
            &root,
            alone,
            "{\"id\":\"b\",\"activity\":\"meeting\",\"participation\":[\
             {\"role\":\"attendee\",\"entity_id\":\"priya\"},\
             {\"role\":\"attendee\",\"entity_id\":\"sam\"}]}\n",
        );
        scan_journal(&root, true).expect("scan");
        let conn = Connection::open(db_path(&root)).expect("open db");
        assert_eq!(edge_rowids(&conn, met).len(), 1);
        // An index from before activity files kept the ids they connect.
        conn.execute("DELETE FROM edge_lookups", [])
            .expect("forget");
        conn.execute(
            "DELETE FROM edge_files WHERE path = 'edges:activity-ids'",
            [],
        )
        .expect("forget the marker");
        drop(conn);
        let stale = || {
            let admission = IndexAdmission::acquire(&root, "test").expect("admission");
            invalidate_edges_admitted(&root, &admission, &|| Ok(())).expect("invalidate")
        };
        assert_eq!(stale(), 2);
        rebuild_edges(&root).expect("refresh once");
        assert_eq!(stale(), 0);

        // Only the type changes: neither activity's own file does.
        write(
            &root,
            "entities/austin/entity.json",
            r#"{"name":"Austin","type":"Place"}"#,
        );
        assert_eq!(stale(), 1);
        rebuild_edges(&root).expect("refresh after the change");
        let conn = Connection::open(db_path(&root)).expect("open db after the change");
        assert_eq!(edge_rowids(&conn, met).len(), 0);
        assert_eq!(edge_rowids(&conn, alone).len(), 1);
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup made-a-place root");
    }

    #[test]
    fn editing_entity_type_refreshes_polite_edge_lookups_even_when_names_are_unchanged() {
        let root = temp_root("edge-refresh-polite-type");
        write(
            &root,
            "entities/tanaka/entity.json",
            r#"{"name":"田中","type":"Company"}"#,
        );
        write(
            &root,
            "facets/work/entities/tanaka/entity.json",
            r#"{"entity_id":"tanaka"}"#,
        );
        seed_edge_entity(&root, "bob", "Bob Edge");
        let named = "facets/work/entities/20260304.jsonl";
        write(
            &root,
            named,
            "{\"name\":\"田中さん\",\"segments\":[\"s1\"]}\n{\"name\":\"Bob Edge\",\"segments\":[\"s1\"]}\n",
        );

        scan_journal(&root, true).expect("scan before type change");
        let conn = Connection::open(db_path(&root)).expect("open db");
        assert!(edge_rowids(&conn, named).is_empty());
        drop(conn);

        // Changing only `type` ("Company" -> "Person") leaves `candidates_digest`
        // unchanged yet must invalidate via `polite_meta_digest`.
        write(
            &root,
            "entities/tanaka/entity.json",
            r#"{"name":"田中","type":"Person"}"#,
        );
        let admission = IndexAdmission::acquire(&root, "test").expect("admission");
        let stale = invalidate_edges_admitted(&root, &admission, &|| Ok(())).expect("invalidate");
        drop(admission);
        assert_eq!(stale, 1);

        let report = rebuild_edges(&root).expect("refresh after type change");
        assert_eq!((report.files, report.rows, report.remaining), (1, 1, 0));
        let conn = Connection::open(db_path(&root)).expect("open db after type change");
        assert_eq!(edge_rowids(&conn, named).len(), 1);
        drop(conn);

        // Non-Person co-presence row ("鈴木", type: "Company") must NOT link to
        // saved Person("鈴木さん"), and must not pollute the Person cache key.
        write(
            &root,
            "entities/suzuki_person/entity.json",
            r#"{"name":"鈴木さん","type":"Person"}"#,
        );
        write(
            &root,
            "facets/work/entities/suzuki_person/entity.json",
            r#"{"entity_id":"suzuki_person"}"#,
        );
        let typed_file = "facets/work/entities/20260305.jsonl";
        write(
            &root,
            typed_file,
            "{\"name\":\"鈴木\",\"type\":\"Company\",\"segments\":[\"s1\"]}\n{\"name\":\"Bob Edge\",\"type\":\"Person\",\"segments\":[\"s1\"]}\n",
        );
        let person_file = "facets/work/entities/20260306.jsonl";
        write(
            &root,
            person_file,
            "{\"name\":\"鈴木\",\"type\":\"Person\",\"segments\":[\"s1\"]}\n{\"name\":\"Bob Edge\",\"type\":\"Person\",\"segments\":[\"s1\"]}\n",
        );

        // Cross-facet guard & invalidation: Person("山田", aka:["山田部長"]) linked in
        // `work` resolves "山田さん" initially, then invalidates and drops its edge once
        // conflicting Person("山田課長") is added in `home`.
        write(
            &root,
            "entities/yamada_bucho/entity.json",
            r#"{"name":"山田","aka":["山田部長"],"type":"Person"}"#,
        );
        write(
            &root,
            "facets/work/entities/yamada_bucho/entity.json",
            r#"{"entity_id":"yamada_bucho"}"#,
        );
        let yamada_file = "facets/work/entities/20260307.jsonl";
        write(
            &root,
            yamada_file,
            "{\"name\":\"山田さん\",\"type\":\"Person\",\"segments\":[\"s1\"]}\n{\"name\":\"Bob Edge\",\"type\":\"Person\",\"segments\":[\"s1\"]}\n",
        );

        scan_journal(&root, true).expect("scan typed and yamada copresence");
        let conn = Connection::open(db_path(&root)).expect("open db for typed/yamada");
        assert!(edge_rowids(&conn, typed_file).is_empty());
        assert_eq!(edge_rowids(&conn, person_file).len(), 1);
        assert_eq!(edge_rowids(&conn, yamada_file).len(), 1);
        drop(conn);

        // Add conflicting colleague in `home` only (no change in `work`'s links).
        write(
            &root,
            "entities/yamada_kacho/entity.json",
            r#"{"name":"山田課長","type":"Person"}"#,
        );
        write(
            &root,
            "facets/home/entities/yamada_kacho/entity.json",
            r#"{"entity_id":"yamada_kacho"}"#,
        );
        let admission = IndexAdmission::acquire(&root, "test").expect("admission cross-facet");
        let stale = invalidate_edges_admitted(&root, &admission, &|| Ok(()))
            .expect("invalidate cross-facet");
        drop(admission);
        assert_eq!(stale, 1);

        let report = rebuild_edges(&root).expect("rebuild after cross-facet conflict");
        assert_eq!((report.files, report.rows, report.remaining), (1, 0, 0));
        let conn = Connection::open(db_path(&root)).expect("open db after cross-facet conflict");
        assert!(edge_rowids(&conn, yamada_file).is_empty());
        drop(conn);

        fs::remove_dir_all(root).expect("cleanup polite type refresh root");
    }

    #[test]
    fn a_refresh_that_reads_the_same_rows_leaves_them_unwritten() {
        let root = temp_root("edge-refresh-unchanged");
        seed_edge_entity(&root, "alice", "Alice Edge");
        seed_edge_entity(&root, "bob", "Bob Edge");
        let rel = "facets/work/entities/20260304.jsonl";
        write(
            &root,
            rel,
            r#"{"name":"Alice Edge","segments":["s1"]}
{"name":"Bob Edge","segments":["s1"]}
"#,
        );
        scan_journal(&root, true).expect("scan");
        let conn = Connection::open(db_path(&root)).expect("open db");
        let before = edge_rowids(&conn, rel);
        // A new extractor version refreshes every file.
        conn.execute(
            "UPDATE edge_files SET mtime = 0 WHERE path = 'edges:extractor'",
            [],
        )
        .expect("age the extractor marker");
        drop(conn);

        let report = rebuild_edges(&root).expect("refresh every file");
        assert_eq!((report.marked, report.files, report.rows), (1, 1, 0));
        let conn = Connection::open(db_path(&root)).expect("open db after refresh");
        assert_eq!(edge_rowids(&conn, rel), before);
        assert!(edge_file_mtime(&conn, rel).is_some_and(|mtime| mtime > 0));
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup unchanged refresh root");
    }

    #[test]
    fn a_light_rescan_looks_again_once_at_what_an_older_version_connected() {
        let root = temp_root("edge-older-version");
        seed_edge_entity(&root, "alice", "Alice Edge");
        seed_edge_entity(&root, "bob", "Bob Edge");
        let rel = "facets/work/entities/20260304.jsonl";
        write(
            &root,
            rel,
            r#"{"name":"Alice Edge","segments":["s1"]}
{"name":"Bob Edge","segments":["s1"]}
"#,
        );
        scan_journal(&root, true).expect("scan");
        // The first version of the extractor, which read a name differently.
        let conn = Connection::open(db_path(&root)).expect("open db");
        conn.execute("DELETE FROM edges WHERE path = ?", [rel])
            .expect("lose the connection");
        let aged = conn
            .execute(
                "UPDATE edge_files SET mtime = 1 WHERE path = 'edges:extractor'",
                [],
            )
            .expect("age the extractor marker");
        assert_eq!(aged, 1);
        drop(conn);

        scan_journal(&root, false).expect("light rescan");
        let conn = Connection::open(db_path(&root)).expect("open db after rescan");
        let waiting = edge_file_mtime(&conn, rel) == Some(crate::edge_refresh::STALE_EDGE_MTIME);
        assert!(waiting || edge_rowids(&conn, rel).len() == 1);
        drop(conn);
        rebuild_edges(&root).expect("refresh what waits");
        let conn = Connection::open(db_path(&root)).expect("open db after refresh");
        let rows = edge_rowids(&conn, rel);
        assert_eq!(rows.len(), 1);
        drop(conn);

        scan_journal(&root, false).expect("second light rescan");
        let conn = Connection::open(db_path(&root)).expect("open db after second rescan");
        assert_eq!(edge_rowids(&conn, rel), rows);
        assert!(edge_file_mtime(&conn, rel).is_some_and(|mtime| mtime > 0));
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup older version root");
    }

    #[test]
    fn a_failing_stale_file_goes_back_to_the_scan_and_holds_up_nothing() {
        let root = temp_root("edge-refresh-failure-handoff");
        seed_edge_entity(&root, "alice", "Alice Edge");
        seed_edge_entity(&root, "bob", "Bob Edge");
        let broken = "20260430/default/090000_300/talents/documents.json";
        let good = "facets/work/entities/20260304.jsonl";
        write(&root, &format!("chronicle/{broken}"), "{}");
        write(
            &root,
            good,
            r#"{"name":"Alice Edge","segments":["s1"]}
{"name":"Bob Edge","segments":["s1"]}
"#,
        );
        scan_journal(&root, true).expect("scan");
        // The newest day now fails to read, with bytes the index already
        // recorded; then a new extractor marks every file stale.
        let source = root.join(format!("chronicle/{broken}"));
        write(&root, &format!("chronicle/{broken}"), "{not json");
        let conn = Connection::open(db_path(&root)).expect("open db");
        conn.execute(
            "UPDATE edge_files SET mtime = ? WHERE path = ?",
            params![file_mtime_secs(&source).expect("broken mtime"), broken],
        )
        .expect("record the broken bytes as read");
        conn.execute(
            "UPDATE edge_files SET mtime = 0 WHERE path = 'edges:extractor'",
            [],
        )
        .expect("age the extractor marker");
        drop(conn);

        let report = rebuild_edges(&root).expect("refresh");
        assert_eq!((report.files, report.failed, report.remaining), (1, 1, 0));
        let conn = Connection::open(db_path(&root)).expect("open db after refresh");
        assert_eq!(edge_file_mtime(&conn, broken), Some(0));
        assert!(edge_file_mtime(&conn, good).is_some_and(|mtime| mtime > 0));
        assert_eq!(edge_rowids(&conn, good).len(), 1);
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup failure handoff root");
    }

    #[test]
    fn rebuild_edges_on_a_current_index_reads_nothing_and_preserves_tables() {
        let root = temp_root("edge-rebuild");
        seed_edge_entity(&root, "alice", "Alice Edge");
        seed_edge_entity(&root, "bob", "Bob Edge");
        write(
            &root,
            "chronicle/20260717/talents/flow.md",
            "# Flow\n\ncontent",
        );
        write(
            &root,
            "facets/work/entities/20260304.jsonl",
            r#"{"name":"Alice Edge","segments":["s1"]}
{"name":"Bob Edge","segments":["s1"]}
"#,
        );
        scan_journal(&root, true).expect("scan before rebuild");
        let conn = Connection::open(db_path(&root)).expect("open db before rebuild");
        let chunk_count = count(&conn, "SELECT count(*) FROM chunks");
        let files_count = count(&conn, "SELECT count(*) FROM files");
        let before_rows = edge_rows(&conn);
        drop(conn);

        // A scanned journal is current: the rebuild reads nothing again.
        let first = rebuild_edges(&root).expect("first rebuild edges");
        assert_eq!((first.files, first.rows, first.marked), (0, 0, 0));
        let conn = Connection::open(db_path(&root)).expect("open db after rebuild");
        assert_eq!(count(&conn, "SELECT count(*) FROM chunks"), chunk_count);
        assert_eq!(count(&conn, "SELECT count(*) FROM files"), files_count);
        assert_eq!(edge_rows(&conn), before_rows);
        let sentinel: i64 = conn
            .query_row(
                "SELECT mtime FROM edge_files WHERE path='edges:__schema__'",
                [],
                |row| row.get(0),
            )
            .expect("edge schema sentinel");
        assert_eq!(sentinel, 1);
        drop(conn);

        let second = rebuild_edges(&root).expect("second rebuild edges");
        assert_eq!((second.files, second.rows, second.marked), (0, 0, 0));
        let conn = Connection::open(db_path(&root)).expect("open db after second rebuild");
        assert_eq!(edge_rows(&conn), before_rows);
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup edge rebuild root");
    }

    #[test]
    fn rebuild_edges_trigger_failure_keeps_that_files_rows() {
        let root = temp_root("edge-rebuild-trigger-rollback");
        seed_edge_entity(&root, "alice", "Alice Edge");
        seed_edge_entity(&root, "bob", "Bob Edge");
        let rel = "facets/work/entities/20260304.jsonl";
        write(
            &root,
            rel,
            r#"{"name":"Alice Edge","segments":["fresh"]}
{"name":"Bob Edge","segments":["fresh"]}
"#,
        );
        let mut conn = open_index(&root).expect("open index");
        record_edge_inputs(&mut conn, &root);
        conn.execute(
            "INSERT INTO edges(src, dst, kind, directed, source, path, anchor, weight) VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
            params![
                "stale",
                "edge",
                "co-present",
                0_i64,
                "co-presence",
                rel,
                "stale-anchor",
                1_i64,
            ],
        )
        .expect("seed stale edge");
        conn.execute(
            "REPLACE INTO edge_files(path, mtime) VALUES (?, ?)",
            params![rel, 0_i64],
        )
        .expect("seed stale edge mtime");
        create_abort_trigger(
            &conn,
            "abort_rebuild_edge_insert",
            "BEFORE",
            "INSERT",
            "edges",
            None,
        );
        drop(conn);

        let report = rebuild_edges(&root).expect("rebuild reports trigger failure");
        assert_eq!(report.failed, 1);
        assert!(report.warnings.iter().any(|warning| {
            warning
                .to_string()
                .contains("facets/work/entities/20260304.jsonl")
                && warning.to_string().contains("abort_rebuild_edge_insert")
        }));
        let conn = Connection::open(db_path(&root)).expect("open db after failed rebuild");
        assert_eq!(
            edge_rows(&conn),
            vec![(
                "stale".to_string(),
                "edge".to_string(),
                1,
                "stale-anchor".to_string(),
                rel.to_string(),
            )]
        );
        assert_eq!(edge_file_mtime(&conn, rel), Some(0));
        assert_sqlite_and_fts_integrity(&conn);
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup edge rebuild trigger root");
    }

    #[test]
    fn rebuild_edges_corrupt_config_reports_once_and_preserves_existing_rows() {
        let root = temp_root("edge-rebuild-corrupt-config");
        let rel = "facets/work/entities/20260304.jsonl";
        let conn = open_index(&root).expect("open index");
        conn.execute(
            "INSERT INTO edges(src, dst, kind, directed, source, path, anchor, weight) VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
            params![
                "stale",
                "edge",
                "co-present",
                0_i64,
                "co-presence",
                rel,
                "stale-anchor",
                1_i64,
            ],
        )
        .expect("seed stale edge");
        conn.execute(
            "REPLACE INTO edge_files(path, mtime) VALUES (?, ?)",
            params![rel, 0_i64],
        )
        .expect("seed stale edge mtime");
        let before_rows = edge_rows(&conn);
        let before_mtime = edge_file_mtime(&conn, rel);
        drop(conn);
        write(
            &root,
            "config/journal.json",
            r#"{"identity":{"timezone":NaN}}"#,
        );

        let report = rebuild_edges(&root).expect("corrupt config is reported in rebuild report");
        assert_eq!(report.rows, 0);
        assert!(report.failed >= 1);
        assert_eq!(report.warnings.len(), 1);
        assert!(
            report.warnings[0]
                .to_string()
                .starts_with("your settings file")
        );
        assert!(
            !report.warnings[0]
                .to_string()
                .starts_with("Skipping edge extraction for")
        );
        let conn = Connection::open(db_path(&root)).expect("open index after corrupt rebuild");
        assert_eq!(edge_rows(&conn), before_rows);
        assert_eq!(edge_file_mtime(&conn, rel), before_mtime);
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup corrupt rebuild root");
    }

    #[test]
    fn scan_corrupt_timezone_reports_once_without_per_file_warning() {
        let root = temp_root("edge-scan-corrupt-config");
        for rel in [
            "chronicle/20260430/default/090000_300/screen.jsonl",
            "chronicle/20260430/default/090000_300/talents/documents.json",
            "chronicle/20260430/default/090000_300/talents/speakers.json",
        ] {
            write(&root, rel, "{}");
        }
        write(
            &root,
            "config/journal.json",
            r#"{"identity":{"timezone":NaN}}"#,
        );

        let report = scan_journal(&root, true).expect("corrupt timezone scan is reported");
        assert_eq!(report.failed, 1);
        assert_eq!(report.warnings.len(), 1);
        assert!(
            report.warnings[0]
                .to_string()
                .starts_with("your settings file")
        );
        assert!(
            !report.warnings[0]
                .to_string()
                .contains("Skipping edge extraction for")
        );
        fs::remove_dir_all(root).expect("cleanup corrupt scan root");
    }

    #[test]
    fn rescan_file_indexes_edge_rows_for_facet_entity_file() {
        let root = temp_root("edge-rescan-file");
        seed_edge_entity(&root, "alice", "Alice Edge");
        seed_edge_entity(&root, "bob", "Bob Edge");
        write(
            &root,
            "facets/work/entities/20260304.jsonl",
            r#"{"name":"Alice Edge","segments":["s1"]}
{"name":"Bob Edge","segments":["s1"]}
"#,
        );

        assert_eq!(
            rescan_file(&root, Path::new("facets/work/entities/20260304.jsonl"))
                .expect("rescan edge file"),
            RescanFileStatus::Indexed {
                warnings: Vec::new()
            }
        );
        let conn = Connection::open(db_path(&root)).expect("open db");
        assert_eq!(count(&conn, "SELECT count(*) FROM edges"), 1);
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM edge_files WHERE path='facets/work/entities/20260304.jsonl'"
            ),
            1
        );
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup edge rescan file root");
    }

    #[test]
    fn rescan_edge_with_corrupt_config_preserves_prior_rows() {
        let root = temp_root("edge-rescan-corrupt-config");
        seed_edge_entity(&root, "alice", "Alice Edge");
        seed_edge_entity(&root, "bob", "Bob Edge");
        let rel = "facets/work/entities/20260304.jsonl";
        write(
            &root,
            rel,
            r#"{"name":"Alice Edge","segments":["s1"]}
{"name":"Bob Edge","segments":["s1"]}
"#,
        );
        scan_journal(&root, true).expect("initial edge scan");
        let conn = Connection::open(db_path(&root)).expect("open index before corrupt rescan");
        let before_rows = edge_rows(&conn);
        let before_mtime = edge_file_mtime(&conn, rel);
        drop(conn);
        write(
            &root,
            "config/journal.json",
            r#"{"identity":{"timezone":NaN}}"#,
        );

        assert!(matches!(
            rescan_file(&root, Path::new(rel)),
            Err(StoreError::Edge(
                solstone_core_indexer::edges::EdgeError::JournalConfigCorrupt { .. }
            ))
        ));
        let conn = Connection::open(db_path(&root)).expect("open index after corrupt rescan");
        assert_eq!(edge_rows(&conn), before_rows);
        assert_eq!(edge_file_mtime(&conn, rel), before_mtime);
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup corrupt edge rescan root");
    }

    #[test]
    fn rescan_file_edge_failure_returns_error_and_preserves_prior_rows() {
        let root = temp_root("edge-rescan-file-failure");
        seed_edge_entity(&root, "alice", "Alice Edge");
        seed_edge_entity(&root, "bob", "Bob Edge");
        let rel = "facets/work/entities/20260230.jsonl";
        write(
            &root,
            rel,
            r#"{"name":"Alice Edge","segments":["s1"]}
{"name":"Bob Edge","segments":["s1"]}
"#,
        );
        let conn = open_index(&root).expect("open index");
        conn.execute(
            "INSERT INTO edges(src, dst, kind, directed, source, path, anchor, weight) VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
            params![
                "stale",
                "edge",
                "co-present",
                0_i64,
                "co-presence",
                rel,
                "stale-anchor",
                1_i64,
            ],
        )
        .expect("seed stale edge");
        conn.execute(
            "REPLACE INTO edge_files(path, mtime) VALUES (?, ?)",
            params![rel, 0_i64],
        )
        .expect("seed stale edge mtime");
        drop(conn);
        write(
            &root,
            rel,
            r#"{"name":"Alice Edge","segments":["s2"]}
{"name":"Bob Edge","segments":["s2"]}
"#,
        );

        let error = rescan_file(&root, Path::new(rel)).expect_err("rescan edge failure");
        assert!(error.to_string().contains("Skipping edge extraction"));
        let conn = Connection::open(db_path(&root)).expect("open db after failed edge rescan");
        assert_eq!(
            edge_rows(&conn),
            vec![(
                "stale".to_string(),
                "edge".to_string(),
                1,
                "stale-anchor".to_string(),
                rel.to_string(),
            )]
        );
        assert_eq!(edge_file_mtime(&conn, rel), Some(0));
        assert_sqlite_and_fts_integrity(&conn);
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup edge rescan failure root");
    }

    #[test]
    fn scan_skips_reindexes_and_deletes_missing() {
        let root = temp_root("mtime");
        write(&root, "chronicle/20260717/talents/flow.md", "# Flow\n\none");
        let report = scan_journal(&root, true).expect("first scan");
        assert_eq!(report.indexed, 1);
        let conn = Connection::open(db_path(&root)).expect("open db after first scan");
        let stream: Option<String> = conn
            .query_row(
                "SELECT stream FROM chunks WHERE path='20260717/talents/flow.md'",
                [],
                |row| row.get(0),
            )
            .expect("stream value");
        assert_eq!(stream, None);
        drop(conn);
        let report = scan_journal(&root, true).expect("second scan");
        assert_eq!(report.indexed, 0);

        let conn = open_index(&root).expect("open index");
        conn.execute(
            "UPDATE files SET mtime=0 WHERE path='20260717/talents/flow.md'",
            [],
        )
        .expect("force reindex");
        drop(conn);
        write(&root, "chronicle/20260717/talents/flow.md", "# Flow\n\ntwo");
        let report = scan_journal(&root, true).expect("third scan");
        assert_eq!(report.indexed, 1);

        fs::remove_file(root.join("chronicle/20260717/talents/flow.md")).expect("remove file");
        let report = scan_journal(&root, true).expect("remove scan");
        assert_eq!(report.removed, 1);
        let conn = Connection::open(db_path(&root)).expect("open db");
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM files WHERE path NOT LIKE 'entity_search:%'"
            ),
            0
        );
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup mtime root");
    }

    #[test]
    fn scan_propagates_markdown_whitespace_collapse_warning() {
        let root = temp_root("markdown-sanitize-warning");
        let rel = "20260717/talents/flow.md";
        write(
            &root,
            &format!("chronicle/{rel}"),
            &format!("# Flow\n\nleft{}right", " ".repeat(100_000)),
        );
        let report = scan_journal(&root, true).expect("scan markdown warning");
        assert_eq!(report.indexed, 1);
        assert!(
            report
                .warnings
                .iter()
                .any(|warning| warning.to_string().contains("Collapsed whitespace"))
        );
        let conn = Connection::open(db_path(&root)).expect("open db");
        assert_eq!(chunk_content(&conn, rel), "# Flow\n\nleft right");
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup markdown warning root");
    }

    #[test]
    fn scan_content_trigger_failure_rolls_back_chunks_and_mtime_then_retries() {
        let root = temp_root("content-trigger-rollback");
        let rel = "20260717/talents/flow.md";
        write(&root, &format!("chronicle/{rel}"), "# Flow\n\nold content");
        scan_journal(&root, true).expect("initial scan");
        let conn = open_index(&root).expect("open index");
        conn.execute("UPDATE files SET mtime=0 WHERE path=?", [rel])
            .expect("force reindex");
        create_abort_trigger(
            &conn,
            "abort_content_file_mtime",
            "BEFORE",
            "INSERT",
            "files",
            Some("NEW.path='20260717/talents/flow.md'"),
        );
        drop(conn);
        write(&root, &format!("chronicle/{rel}"), "# Flow\n\nnew content");

        let error = scan_journal(&root, true).expect_err("trigger aborts scan");
        assert!(error.to_string().contains("abort_content_file_mtime"));
        let conn = Connection::open(db_path(&root)).expect("open db after failed scan");
        assert_eq!(chunk_content(&conn, rel), "# Flow\n\nold content");
        assert_eq!(file_mtime(&conn, rel), 0);
        assert_sqlite_and_fts_integrity(&conn);
        drop_trigger(&conn, "abort_content_file_mtime");
        drop(conn);

        let retry = scan_journal(&root, true).expect("retry content scan");
        assert_eq!(retry.indexed, 1);
        let conn = Connection::open(db_path(&root)).expect("open db after retry");
        assert_eq!(chunk_content(&conn, rel), "# Flow\n\nnew content");
        assert!(file_mtime(&conn, rel) > 0);
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup content trigger root");
    }

    #[test]
    fn scan_content_interruption_keeps_prior_file_and_retries_target() {
        let root = temp_root("content-interruption");
        let first = "20260717/talents/a.md";
        let target = "20260717/talents/b.md";
        write(&root, &format!("chronicle/{first}"), "# A\n\nfirst");
        write(&root, &format!("chronicle/{target}"), "# B\n\ntarget");
        let conn = open_index(&root).expect("open index");
        create_abort_trigger(
            &conn,
            "abort_second_content_file",
            "BEFORE",
            "INSERT",
            "files",
            Some("NEW.path='20260717/talents/b.md'"),
        );
        drop(conn);

        let error = scan_journal(&root, false).expect_err("trigger aborts target file");
        assert!(error.to_string().contains("abort_second_content_file"));
        let conn = Connection::open(db_path(&root)).expect("open db after interruption");
        assert!(file_mtime(&conn, first) > 0);
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM files WHERE path='20260717/talents/b.md'"
            ),
            0
        );
        drop_trigger(&conn, "abort_second_content_file");
        drop(conn);

        let retry = scan_journal(&root, false).expect("retry target file");
        assert_eq!(retry.indexed, 1);
        let conn = Connection::open(db_path(&root)).expect("open db after retry");
        assert!(file_mtime(&conn, target) > 0);
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup content interruption root");
    }

    #[test]
    fn rescan_file_trigger_failure_rolls_back_chunks_and_mtime() {
        let root = temp_root("rescan-trigger-rollback");
        let rel = "20260717/talents/flow.md";
        write(&root, &format!("chronicle/{rel}"), "# Flow\n\nold content");
        scan_journal(&root, true).expect("initial scan");
        let conn = open_index(&root).expect("open index");
        conn.execute("UPDATE files SET mtime=0 WHERE path=?", [rel])
            .expect("force reindex");
        create_abort_trigger(
            &conn,
            "abort_rescan_file_mtime",
            "BEFORE",
            "INSERT",
            "files",
            Some("NEW.path='20260717/talents/flow.md'"),
        );
        drop(conn);
        write(&root, &format!("chronicle/{rel}"), "# Flow\n\nnew content");

        let error = rescan_file(&root, Path::new(rel)).expect_err("trigger aborts rescan file");
        assert!(error.to_string().contains("abort_rescan_file_mtime"));
        let conn = Connection::open(db_path(&root)).expect("open db after failed rescan");
        assert_eq!(chunk_content(&conn, rel), "# Flow\n\nold content");
        assert_eq!(file_mtime(&conn, rel), 0);
        assert_sqlite_and_fts_integrity(&conn);
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup rescan trigger root");
    }

    #[test]
    fn scan_removed_content_trigger_failure_preserves_chunks_and_mtime() {
        let root = temp_root("content-removal-trigger-rollback");
        let rel = "20260717/talents/flow.md";
        write(&root, &format!("chronicle/{rel}"), "# Flow\n\nremove me");
        scan_journal(&root, true).expect("initial scan");
        let conn = open_index(&root).expect("open index");
        create_abort_trigger(
            &conn,
            "abort_content_file_delete",
            "BEFORE",
            "DELETE",
            "files",
            Some("OLD.path='20260717/talents/flow.md'"),
        );
        drop(conn);
        fs::remove_file(root.join(format!("chronicle/{rel}"))).expect("remove source");

        let error = scan_journal(&root, true).expect_err("trigger aborts removal");
        assert!(error.to_string().contains("abort_content_file_delete"));
        let conn = Connection::open(db_path(&root)).expect("open db after failed removal");
        assert_eq!(chunk_content(&conn, rel), "# Flow\n\nremove me");
        assert!(file_mtime(&conn, rel) > 0);
        assert_sqlite_and_fts_integrity(&conn);
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup content removal trigger root");
    }

    #[test]
    fn segment_aggregate_migration_preserves_current_children_and_file_markers() {
        let root = temp_root("segment-migration-preserves-children");
        let segments = [
            ("20260711", "090000_300", "unheaded markdown text"),
            (
                "20260712",
                "091000_300",
                "- bare list body\n- stays searchable",
            ),
            ("20260713", "092000_300", "# Nested\n\nnested talent text"),
            ("20260714", "093000_300", "# Fourth\n\nfourth child text"),
            ("20260715", "094000_300", "# Fifth\n\nfifth child text"),
        ];
        for (index, (day, segment, content)) in segments.iter().enumerate() {
            let suffix = if index == 2 {
                "talents/work/nested.md"
            } else {
                "talents/audio.md"
            };
            write(
                &root,
                &format!("chronicle/{day}/default/{segment}/{suffix}"),
                content,
            );
        }
        scan_journal(&root, true).expect("initial real scan");
        let conn = open_index(&root).expect("open index");
        let before_rows = non_aggregate_rows(&conn);
        let before_files = file_rows(&conn);
        for (day, segment, _) in segments {
            seed_legacy_segment_aggregate(&conn, &format!("{day}/default/{segment}"));
        }
        reset_segment_aggregate_migration(&conn);
        drop(conn);

        scan_journal(&root, false).expect("migrate legacy aggregates");
        let conn = Connection::open(db_path(&root)).expect("open migrated index");
        assert_eq!(
            count(&conn, "SELECT count(*) FROM chunks WHERE agent='segment'"),
            0
        );
        assert_eq!(non_aggregate_rows(&conn), before_rows);
        assert_eq!(file_rows(&conn), before_files);
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup migration preservation root");
    }

    #[test]
    fn segment_aggregate_migration_indexes_children_before_deleting_aggregate() {
        let root = temp_root("segment-migration-catches-up-children");
        let segment = "20260717/default/101000_300";
        let first = "20260717/default/101000_300/talents/audio.md";
        let nested = "20260717/default/101000_300/talents/work/brief.md";
        write(
            &root,
            &format!("chronicle/{first}"),
            "# Audio\n\nfirst child",
        );
        write(
            &root,
            &format!("chronicle/{nested}"),
            "# Brief\n\nnested child",
        );
        scan_journal(&root, true).expect("initial real scan");
        let conn = open_index(&root).expect("open index");
        conn.execute(
            "DELETE FROM chunks WHERE path IN (?, ?)",
            params![first, nested],
        )
        .expect("remove child rows to mimic legacy index");
        conn.execute(
            "DELETE FROM files WHERE path IN (?, ?)",
            params![first, nested],
        )
        .expect("remove child markers to mimic legacy index");
        seed_legacy_segment_aggregate(&conn, segment);
        reset_segment_aggregate_migration(&conn);
        create_abort_trigger(
            &conn,
            "assert_children_before_aggregate_delete",
            "BEFORE",
            "INSERT",
            "segment_aggregate_migration",
            Some(&format!(
                "NEW.cursor='{segment}' AND (NOT EXISTS(SELECT 1 FROM chunks WHERE path='{first}' AND agent!='segment') OR NOT EXISTS(SELECT 1 FROM chunks WHERE path='{nested}' AND agent!='segment'))"
            )),
        );
        drop(conn);

        scan_journal(&root, true).expect("scan catches up children before deleting aggregate");
        let conn = Connection::open(db_path(&root)).expect("open migrated index");
        assert!(
            count(
                &conn,
                &format!("SELECT count(*) FROM chunks WHERE path='{first}'")
            ) > 0
        );
        assert!(
            count(
                &conn,
                &format!("SELECT count(*) FROM chunks WHERE path='{nested}'")
            ) > 0
        );
        assert_eq!(
            count(&conn, "SELECT count(*) FROM chunks WHERE agent='segment'"),
            0
        );
        drop_trigger(&conn, "assert_children_before_aggregate_delete");
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup migration catch-up root");
    }

    #[test]
    fn segment_aggregate_migration_rescan_file_catches_up_unrelated_legacy_segment() {
        let root = temp_root("segment-migration-rescan-file");
        let segment = "20260717/default/101500_300";
        let child = "20260717/default/101500_300/talents/audio.md";
        let unrelated = "20260717/talents/unrelated.md";
        write(
            &root,
            &format!("chronicle/{child}"),
            "# Audio\n\nlegacy child content",
        );
        write(
            &root,
            &format!("chronicle/{unrelated}"),
            "# Unrelated\n\nrescan target",
        );
        scan_journal(&root, true).expect("initial real scan");
        let conn = open_index(&root).expect("open index");
        conn.execute("DELETE FROM chunks WHERE path=?", [child])
            .expect("remove legacy child rows");
        conn.execute("DELETE FROM files WHERE path=?", [child])
            .expect("remove legacy child marker");
        seed_legacy_segment_aggregate(&conn, segment);
        reset_segment_aggregate_migration(&conn);
        drop(conn);

        assert_eq!(
            rescan_file(&root, Path::new(unrelated)).expect("rescan unrelated file"),
            RescanFileStatus::Indexed {
                warnings: Vec::new()
            }
        );
        let conn = Connection::open(db_path(&root)).expect("open migrated index");
        assert_eq!(
            file_mtime(&conn, child),
            file_mtime_secs(&root.join(format!("chronicle/{child}"))).expect("legacy child mtime")
        );
        assert!(chunk_content(&conn, child).contains("legacy child content"));
        assert_eq!(
            count(
                &conn,
                &format!("SELECT count(*) FROM chunks WHERE path='{segment}' AND agent='segment'")
            ),
            0
        );
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup migration rescan-file root");
    }

    #[test]
    fn segment_aggregate_migration_abort_retains_aggregate_until_retry() {
        let root = temp_root("segment-migration-abort");
        let segment = "20260717/default/102000_300";
        let child = "20260717/default/102000_300/talents/audio.md";
        write(
            &root,
            &format!("chronicle/{child}"),
            "# Audio\n\nabort-safe child",
        );
        scan_journal(&root, true).expect("initial real scan");
        let conn = open_index(&root).expect("open index");
        conn.execute("DELETE FROM chunks WHERE path=?", [child])
            .expect("remove child rows to mimic legacy index");
        conn.execute("DELETE FROM files WHERE path=?", [child])
            .expect("remove child marker to mimic legacy index");
        seed_legacy_segment_aggregate(&conn, segment);
        reset_segment_aggregate_migration(&conn);
        create_abort_trigger(
            &conn,
            "abort_segment_aggregate_migration_delete",
            "BEFORE",
            "INSERT",
            "segment_aggregate_migration",
            Some(&format!("NEW.cursor='{segment}'")),
        );
        drop(conn);

        let error =
            scan_journal(&root, true).expect_err("aggregate delete trigger aborts migration");
        assert!(
            error
                .to_string()
                .contains("abort_segment_aggregate_migration_delete")
        );
        let conn = Connection::open(db_path(&root)).expect("open aborted index");
        assert!(
            count(
                &conn,
                &format!("SELECT count(*) FROM chunks WHERE path='{segment}' AND agent='segment'")
            ) > 0
        );
        assert!(
            count(
                &conn,
                &format!("SELECT count(*) FROM chunks WHERE path='{child}' AND agent!='segment'")
            ) > 0
        );
        drop_trigger(&conn, "abort_segment_aggregate_migration_delete");
        drop(conn);

        scan_journal(&root, true).expect("retry migration");
        let conn = Connection::open(db_path(&root)).expect("open retried index");
        assert_eq!(
            count(&conn, "SELECT count(*) FROM chunks WHERE agent='segment'"),
            0
        );
        assert!(
            count(
                &conn,
                &format!("SELECT count(*) FROM chunks WHERE path='{child}'")
            ) > 0
        );
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup migration abort root");
    }

    #[test]
    fn segment_aggregate_migration_resumes_with_bounded_progress() {
        let root = temp_root("segment-migration-bounded");
        for index in 0..65 {
            let segment = format!("20260717/default/{index:06}_300");
            write(
                &root,
                &format!("chronicle/{segment}/talents/audio.md"),
                "# Audio\n\nbounded migration child",
            );
        }
        scan_journal(&root, true).expect("initial real scan");
        let conn = open_index(&root).expect("open index");
        for index in 0..65 {
            seed_legacy_segment_aggregate(&conn, &format!("20260717/default/{index:06}_300"));
        }
        reset_segment_aggregate_migration(&conn);
        drop(conn);

        scan_journal(&root, false).expect("first bounded migration pass");
        let conn = Connection::open(db_path(&root)).expect("open partially migrated index");
        assert_eq!(
            count(&conn, "SELECT count(*) FROM chunks WHERE agent='segment'"),
            1
        );
        let state = read_segment_aggregate_migration(&conn)
            .expect("read migration marker")
            .expect("migration marker");
        assert!(!state.completed);
        assert_eq!(state.cursor, "20260717/default/000063_300");
        drop(conn);

        scan_journal(&root, false).expect("resume migration");
        let conn = Connection::open(db_path(&root)).expect("open completed migration");
        assert_eq!(
            count(&conn, "SELECT count(*) FROM chunks WHERE agent='segment'"),
            0
        );
        assert!(
            read_segment_aggregate_migration(&conn)
                .expect("read completed marker")
                .expect("completed marker")
                .completed
        );
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup bounded migration root");
    }

    #[test]
    fn light_mode_indexes_historical_talent() {
        let root = temp_root("light-historical-talent");
        let rel = "20240101/default/090000_300/talents/flow.md";
        write_stream(&root, "20240101", "default", "090000_300");
        write(
            &root,
            &format!("chronicle/{rel}"),
            "# Flow\n\nhistorical text",
        );
        let report = scan_journal(&root, false).expect("light scan");
        assert_eq!(report.indexed, 1);
        let conn = Connection::open(db_path(&root)).expect("open db");
        assert!(file_mtime(&conn, rel) > 0);
        assert!(chunk_content(&conn, rel).contains("historical text"));
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup historical talent root");
    }

    #[test]
    fn light_mode_retains_edge_rows_when_day_has_no_discovered_files() {
        let root = temp_root("edge-light-removed");
        let rel = "20240101/default/090000_300/talents/speaker_labels.json";
        let conn = open_index(&root).expect("open index");
        conn.execute(
            "INSERT INTO edges(src, dst, kind, directed, source, path, weight) VALUES (?, ?, ?, ?, ?, ?, ?)",
            params![
                "alice",
                "bob",
                "spoke-with",
                0_i64,
                "speaker-labels",
                rel,
                1_i64,
            ],
        )
        .expect("seed historical edge");
        conn.execute(
            "REPLACE INTO edge_files(path, mtime) VALUES (?, ?)",
            params![rel, 1_i64],
        )
        .expect("seed historical edge mtime");
        drop(conn);

        let light = scan_journal(&root, false).expect("light scan");
        assert_eq!(light.edges_removed, 0);
        assert_eq!(
            light
                .warnings
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>(),
            vec![
                "light scan retained 1 stale row(s) for day 20240101: discovery produced no files for that day; rerun with --rescan-full to remove them"
            ]
        );
        let conn = Connection::open(db_path(&root)).expect("open db after light scan");
        // A pre-tier voice edge cannot be served while its source is missing.
        // Its tracked source still keeps the light build out of Complete.
        assert_eq!(read_index_build_state(&conn).expect("read state"), None);
        assert_eq!(count(&conn, "SELECT count(*) FROM edges"), 0);
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM edge_files WHERE path='20240101/default/090000_300/talents/speaker_labels.json'"
            ),
            1
        );
        drop(conn);

        let full = scan_journal(&root, true).expect("full scan");
        assert_eq!(full.edges_removed, 1);
        let conn = Connection::open(db_path(&root)).expect("open db after full scan");
        assert_eq!(count(&conn, "SELECT count(*) FROM edges"), 0);
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM edge_files WHERE path='20240101/default/090000_300/talents/speaker_labels.json'"
            ),
            0
        );
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup edge light removed root");
    }

    #[test]
    fn light_mode_indexes_historical_edge_sources() {
        let root = temp_root("light-historical-edges");
        let first = "20240101/default/090000_300/screen.jsonl";
        let second = "20240101/default/090000_300/left_screen.jsonl";
        write(&root, &format!("chronicle/{first}"), r#"{"content":{}}"#);
        write(&root, &format!("chronicle/{second}"), r#"{"content":{}}"#);

        let report = scan_journal(&root, false).expect("light scan");
        assert_eq!(report.edges_indexed, 2);
        fs::remove_dir_all(root).expect("cleanup historical edges root");
    }

    #[test]
    fn light_mode_removes_historical_edge_rows_with_a_sibling() {
        let root = temp_root("light-historical-edge-removal");
        let removed = "20240101/default/090000_300/talents/speaker_labels.json";
        let sibling = "20240101/default/091000_300/talents/speaker_labels.json";
        write(&root, &format!("chronicle/{removed}"), "{}");
        write(&root, &format!("chronicle/{sibling}"), "{}");

        let mut conn = open_index(&root).expect("open index");
        record_edge_inputs(&mut conn, &root);
        for (rel, src, dst) in [(removed, "alice", "bob"), (sibling, "cora", "dan")] {
            conn.execute(
                "INSERT INTO edges(src, dst, kind, directed, source, path, weight) VALUES (?, ?, ?, ?, ?, ?, ?)",
                params![src, dst, "spoke-with", 0_i64, "speaker-labels", rel, 1_i64],
            )
            .expect("seed historical edge");
            conn.execute(
                "REPLACE INTO edge_files(path, mtime) VALUES (?, ?)",
                params![
                    rel,
                    file_mtime_secs(&root.join(format!("chronicle/{rel}")))
                        .expect("edge source mtime")
                ],
            )
            .expect("seed historical edge mtime");
        }
        // A scanned journal stamps each label file with its recording's evidence.
        conn.execute(
            "REPLACE INTO speaker_edge_inputs(path,version) VALUES (?,?)",
            params![
                sibling,
                solstone_core_indexer::activity_speech::edge_inputs(&root, sibling)
                    .expect("sibling evidence")
            ],
        )
        .expect("seed sibling stamp");
        drop(conn);
        fs::remove_file(root.join(format!("chronicle/{removed}"))).expect("remove edge source");

        let report = scan_journal(&root, false).expect("light removal scan");
        assert_eq!(report.edges_removed, 1);
        let conn = Connection::open(db_path(&root)).expect("open db");
        assert_eq!(edge_file_mtime(&conn, removed), None);
        assert!(edge_file_mtime(&conn, sibling).is_some());
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM edges WHERE path='20240101/default/090000_300/talents/speaker_labels.json'"
            ),
            0
        );
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM edges WHERE path='20240101/default/091000_300/talents/speaker_labels.json'"
            ),
            1
        );
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup historical edge removal root");
    }

    #[test]
    fn light_mode_removes_missing_historical_content_with_a_sibling() {
        let root = temp_root("light-historical-content");
        let removed = "20240101/talents/old.md";
        let sibling = "20240101/talents/keep.md";
        write(&root, &format!("chronicle/{removed}"), "# Old\n\nold");
        write(&root, &format!("chronicle/{sibling}"), "# Keep\n\nkeep");
        scan_journal(&root, true).expect("full populate");
        fs::remove_file(root.join(format!("chronicle/{removed}"))).expect("remove content source");

        let report = scan_journal(&root, false).expect("light removal scan");
        assert_eq!(report.removed, 1);
        let conn = Connection::open(db_path(&root)).expect("open db");
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM files WHERE path='20240101/talents/old.md'"
            ),
            0
        );
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM files WHERE path='20240101/talents/keep.md'"
            ),
            1
        );
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM chunks WHERE path='20240101/talents/old.md'"
            ),
            0
        );
        assert!(
            count(
                &conn,
                "SELECT count(*) FROM chunks WHERE path='20240101/talents/keep.md'"
            ) > 0
        );
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup historical content root");
    }

    #[test]
    fn light_mode_retains_undiscoverable_day_and_full_scan_removes_it() {
        let root = temp_root("light-undiscoverable-day");
        let rel = "20260717/talents/today.md";
        write(&root, &format!("chronicle/{rel}"), "# Today\n\ntoday");
        scan_journal(&root, true).expect("full populate");
        fs::remove_dir_all(root.join("chronicle/20260717")).expect("remove day");

        let light = scan_journal(&root, false).expect("light scan");
        assert_eq!(light.removed, 0);
        assert_eq!(
            light
                .warnings
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>(),
            vec![
                "light scan retained 1 stale row(s) for day 20260717: discovery produced no files for that day; rerun with --rescan-full to remove them"
            ]
        );
        let full = scan_journal(&root, true).expect("full removal scan");
        assert_eq!(full.removed, 1);
        fs::remove_dir_all(root).expect("cleanup undiscoverable day root");
    }

    /// A journal of `count` indexed days, one note each, and the days.
    fn indexed_days(name: &str, count: usize) -> (PathBuf, Vec<String>) {
        let root = temp_root(name);
        let days = (1..=count)
            .map(|day| format!("202607{day:02}"))
            .collect::<Vec<_>>();
        for day in &days {
            write(
                &root,
                &format!("chronicle/{day}/talents/flow.md"),
                &format!("# Flow\n\n{day}"),
            );
        }
        scan_journal(&root, true).expect("full populate");
        (root, days)
    }

    /// A connection row filed under a source on `day`.
    fn seed_day_edge(root: &Path, day: &str) {
        let rel = format!("{day}/default/090000_300/talents/speaker_labels.json");
        let conn = Connection::open(db_path(root)).expect("open db");
        conn.execute(
            "INSERT INTO edges(src, dst, kind, directed, source, path, weight) VALUES (?, ?, ?, ?, ?, ?, ?)",
            params!["alice", "bob", "spoke-with", 0_i64, "speaker-labels", rel, 1_i64],
        )
        .expect("seed edge");
        conn.execute(
            "REPLACE INTO edge_files(path, mtime) VALUES (?, ?)",
            params![rel, 1_i64],
        )
        .expect("seed edge file");
    }

    /// Search files, chunks, connection files and connections filed under `day`.
    fn day_rows(root: &Path, day: &str) -> [i64; 4] {
        let conn = Connection::open(db_path(root)).expect("open db");
        let like = format!("{day}/%");
        ["files", "chunks", "edge_files", "edges"].map(|table| {
            conn.query_row(
                &format!("SELECT count(*) FROM {table} WHERE path LIKE ?"),
                [&like],
                |row| row.get(0),
            )
            .expect("count day rows")
        })
    }

    fn retained_warning(report: &ScanReport) -> bool {
        report
            .warnings
            .iter()
            .any(|warning| warning.to_string().starts_with("light scan retained"))
    }

    #[test]
    fn gone_days_are_guarded_from_two_and_a_quarter_or_all_of_them() {
        let guarded = |indexed, gone| GoneDays { indexed, gone }.guarded();
        assert!(!guarded(0, 0));
        assert!(!guarded(8, 0));
        // A single day is never a disk going away, unless it was the only one.
        assert!(!guarded(2, 1));
        assert!(!guarded(4, 1));
        assert!(guarded(1, 1));
        assert!(guarded(8, 2));
        assert!(!guarded(9, 2));
        assert!(guarded(3, 2));
        assert!(guarded(40, 10));
        assert!(!guarded(40, 9));
    }

    #[test]
    fn one_day_gone_out_of_many_has_its_search_and_connection_rows_pruned_by_a_light_scan() {
        let (root, days) = indexed_days("prune-one-day", 8);
        seed_day_edge(&root, &days[0]);
        fs::remove_dir_all(root.join("chronicle").join(&days[0])).expect("remove a day");

        let report = scan_journal(&root, false).expect("light scan");
        assert!(!report.retained_prune_guarded);
        assert_eq!(
            report.gone_days,
            GoneDays {
                indexed: 8,
                gone: 1
            }
        );
        assert_eq!((report.removed, report.edges_removed), (1, 1));
        assert!(!retained_warning(&report), "{:?}", report.warnings);
        assert_eq!(day_rows(&root, &days[0]), [0, 0, 0, 0]);
        assert_eq!(day_rows(&root, &days[1])[0], 1);

        let status = crate::status::inspect_index(&root).expect("status");
        assert!(status.retained.is_empty() && status.orphaned.is_empty());
        let receipt = status.last_scan.expect("receipt");
        assert!(!receipt.retained_prune_guarded);
        assert_eq!((receipt.gone_days, receipt.indexed_days), (1, 8));
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[test]
    fn a_quarter_of_the_days_gone_at_once_prunes_nothing_until_they_come_back() {
        let (root, days) = indexed_days("prune-guarded", 8);
        seed_day_edge(&root, &days[0]);
        let saved = fs::read(root.join(format!("chronicle/{}/talents/flow.md", days[1])))
            .expect("read a note");
        for day in &days[..2] {
            fs::remove_dir_all(root.join("chronicle").join(day)).expect("remove a day");
        }

        let report = scan_journal(&root, false).expect("guarded light scan");
        assert!(report.retained_prune_guarded);
        assert_eq!(
            report.gone_days,
            GoneDays {
                indexed: 8,
                gone: 2
            }
        );
        assert_eq!((report.removed, report.edges_removed), (0, 0));
        assert!(retained_warning(&report), "{:?}", report.warnings);
        let [files, chunks, edge_files, edges] = day_rows(&root, &days[0]);
        assert!(files == 1 && chunks > 0 && edge_files == 1 && edges == 1);
        let [files, chunks, ..] = day_rows(&root, &days[1]);
        assert!(files == 1 && chunks > 0);

        let status = crate::status::inspect_index(&root).expect("status");
        assert_eq!(status.retained.len(), 2);
        assert!(status.orphaned.is_empty());
        let json = status.to_json_value();
        assert_eq!(json["last_scan"]["retained_prune_guarded"], true);
        assert_eq!(json["last_scan"]["gone_days"], 2);
        assert_eq!(json["last_scan"]["indexed_days"], 8);

        // Asking again changes nothing while the days stay away.
        let again = scan_journal(&root, false).expect("guarded again");
        assert!(again.retained_prune_guarded);
        assert_eq!(day_rows(&root, &days[0])[0], 1);

        // One day comes back: one gone of eight is the owner's, so the next
        // light scan prunes it and clears the signal.
        write(
            &root,
            &format!("chronicle/{}/talents/flow.md", days[1]),
            std::str::from_utf8(&saved).expect("utf-8 note"),
        );
        let report = scan_journal(&root, false).expect("light scan after a day came back");
        assert!(!report.retained_prune_guarded);
        assert_eq!(
            report.gone_days,
            GoneDays {
                indexed: 8,
                gone: 1
            }
        );
        assert_eq!(day_rows(&root, &days[0]), [0, 0, 0, 0]);
        assert_eq!(day_rows(&root, &days[1])[0], 1);
        let status = crate::status::inspect_index(&root).expect("status after");
        assert!(status.retained.is_empty());
        assert!(!status.last_scan.expect("receipt").retained_prune_guarded);
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[test]
    fn a_small_journal_loses_a_day_but_a_missing_chronicle_keeps_every_row() {
        let (root, days) = indexed_days("prune-small", 2);
        fs::remove_dir_all(root.join("chronicle").join(&days[0])).expect("remove a day");
        let report = scan_journal(&root, false).expect("light scan");
        assert!(!report.retained_prune_guarded);
        assert_eq!(report.removed, 1);

        fs::remove_dir_all(root.join("chronicle")).expect("remove the chronicle");
        let report = scan_journal(&root, false).expect("light scan without a chronicle");
        assert!(report.retained_prune_guarded);
        assert_eq!(
            report.gone_days,
            GoneDays {
                indexed: 1,
                gone: 1
            }
        );
        assert_eq!(report.removed, 0);
        assert_eq!(day_rows(&root, &days[1])[0], 1);
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[test]
    fn a_pass_that_stops_keeps_the_last_guard_finding() {
        let (root, days) = indexed_days("prune-stopped", 4);
        for day in &days[..2] {
            fs::remove_dir_all(root.join("chronicle").join(day)).expect("remove a day");
        }
        assert!(
            scan_journal(&root, false)
                .expect("guarded scan")
                .retained_prune_guarded
        );
        record_failed_scan(
            &root,
            false,
            &StoreError::Io(std::io::Error::other("stopped")),
            &|| Ok(()),
        );
        let receipt = crate::status::inspect_index(&root)
            .expect("status")
            .last_scan
            .expect("receipt");
        assert!(receipt.error.is_some());
        assert!(receipt.retained_prune_guarded);
        assert_eq!((receipt.gone_days, receipt.indexed_days), (2, 4));
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[test]
    fn invalid_markdown_isolated_during_scan() {
        let root = temp_root("invalid");
        write(&root, "chronicle/20260717/talents/flow.md", "# Flow\n\nok");
        let invalid = root.join("chronicle/20260717/talents/bad.md");
        fs::create_dir_all(invalid.parent().expect("invalid parent")).expect("create parent");
        fs::write(invalid, [0xff]).expect("write invalid utf8");
        let report = scan_journal(&root, true).expect("scan with invalid");
        assert_eq!(report.indexed, 1);
        assert_eq!(report.skipped, 1);
        assert_eq!(report.warnings.len(), 1);
        fs::remove_dir_all(root).expect("cleanup invalid root");
    }

    #[test]
    fn rescan_file_indexes_classified_families_and_declines_other_paths() {
        let root = temp_root("rescan-file");
        write(
            &root,
            "chronicle/20260717/default/234567_300/talents/audio.md",
            "# Audio\n\nbad time",
        );
        write_stream(&root, "20260717", "default", "234567_300");
        assert_eq!(
            rescan_file(
                &root,
                Path::new("20260717/default/234567_300/talents/audio.md")
            )
            .expect("rescan markdown"),
            RescanFileStatus::Indexed {
                warnings: Vec::new()
            }
        );
        let conn = Connection::open(db_path(&root)).expect("open db");
        let row: (String, String) = conn
            .query_row(
                "SELECT stream, time_bucket FROM chunks WHERE path='20260717/default/234567_300/talents/audio.md'",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .expect("metadata row");
        assert_eq!(row, ("default".to_string(), String::new()));
        drop(conn);

        write(
            &root,
            "facets/work/events/20240101.jsonl",
            r#"{"type":"meeting","title":"Standup"}
"#,
        );
        assert_eq!(
            rescan_file(&root, Path::new("facets/work/events/20240101.jsonl"))
                .expect("rescan event jsonl"),
            RescanFileStatus::Indexed {
                warnings: Vec::new()
            }
        );
        let conn = Connection::open(db_path(&root)).expect("open db after event rescan");
        let event_agent: String = conn
            .query_row(
                "SELECT agent FROM chunks WHERE path='facets/work/events/20240101.jsonl'",
                [],
                |row| row.get(0),
            )
            .expect("event agent row");
        assert_eq!(event_agent, "event");
        drop(conn);

        write(&root, "notes/foo.txt", "unsupported");
        assert_eq!(
            rescan_file(&root, Path::new("notes/foo.txt")).expect("decline unsupported"),
            RescanFileStatus::Declined
        );
        fs::remove_dir_all(root).expect("cleanup rescan root");
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn rescan_file_waits_out_a_concurrent_writer_instead_of_erroring() {
        // Immediate-mode admission (not deferred) means rescan_file's own
        // transaction acquires the write lock (RESERVED) up front, at BEGIN,
        // rather than only discovering contention when it later tries to
        // escalate a read snapshot to a write -- the point at which the
        // deferred behavior could surface SQLITE_BUSY_SNAPSHOT regardless of
        // busy_timeout (which retries lock *acquisition*, never a stale
        // snapshot). A held BEGIN IMMEDIATE lock is a real, general-purpose
        // stand-in for "some other writer got there first": rescan_file must
        // wait behind it and then succeed, not surface a busy error --
        // asserting only "succeeds or fails with a visible warning" would
        // still pass against the unfixed deferred behavior and prove
        // nothing about the concurrency fix itself.
        let root = temp_root("rescan-waits-out-holder");
        let rel = "20260717/default/100000_300/talents/audio.md";
        write(
            &root,
            &format!("chronicle/{rel}"),
            "# Audio\n\nconcurrent holder present",
        );
        write_stream(&root, "20260717", "default", "100000_300");

        let mut holder_conn = open_index(&root).expect("pre-create index for holder");
        let barrier = std::sync::Arc::new(std::sync::Barrier::new(2));
        let holder_barrier = std::sync::Arc::clone(&barrier);
        let holder = std::thread::spawn(move || {
            let tx = holder_conn
                .transaction_with_behavior(TransactionBehavior::Immediate)
                .expect("holder acquires the write lock first");
            holder_barrier.wait();
            std::thread::sleep(std::time::Duration::from_millis(300));
            tx.commit().expect("holder releases the write lock");
        });

        barrier.wait();
        let started = std::time::Instant::now();
        let result = rescan_file(&root, Path::new(rel));
        let elapsed = started.elapsed();
        holder.join().expect("holder thread panicked");

        match result {
            Ok(RescanFileStatus::Indexed { warnings }) => {
                assert!(warnings.is_empty(), "unexpected warnings: {warnings:?}")
            }
            other => panic!(
                "rescan_file must wait out a concurrent writer and succeed, never surface a busy/snapshot error: {other:?}"
            ),
        }
        assert!(
            elapsed >= std::time::Duration::from_millis(250),
            "rescan_file returned in {elapsed:?}, faster than the holder's 300ms hold -- \
             it did not actually wait for the lock, so this run did not exercise contention"
        );

        fs::remove_dir_all(root).expect("cleanup rescan-waits-out-holder root");
    }

    #[test]
    fn raw_percept_patterns_remain_unindexed_without_content_chunks() {
        for (suffix, rel, family, edge_source) in [
            (
                "screen",
                "20260717/default/090000_300/screen.jsonl",
                RawPerceptFamily::RawScreen,
                true,
            ),
            (
                "split-screen",
                "20260717/default/090000_300/monitor_1_screen.jsonl",
                RawPerceptFamily::RawScreen,
                true,
            ),
        ] {
            let root = temp_root(&format!("raw-percept-{suffix}"));
            write(&root, &format!("chronicle/{rel}"), "{}\n");
            assert_eq!(classify(rel), ContentResolution::Unindexed(family), "{rel}");

            let report = scan_journal(&root, true).expect("scan raw percept");
            assert_eq!(report.indexed, 0, "{rel}");
            assert_eq!(report.skipped, 0, "{rel}");
            assert!(report.warnings.is_empty(), "{rel}");
            let conn = Connection::open(db_path(&root)).expect("open db after raw scan");
            assert_eq!(
                count(
                    &conn,
                    &format!("SELECT COUNT(*) FROM chunks WHERE path='{rel}'")
                ),
                0,
                "{rel}: scan inserted content chunks"
            );
            drop(conn);

            let status = rescan_file(&root, Path::new(rel)).expect("rescan raw percept");
            if edge_source {
                assert!(
                    matches!(status, RescanFileStatus::Indexed { warnings } if warnings.is_empty()),
                    "{rel}: screen edge source should rescan without content indexing"
                );
            } else {
                assert_eq!(status, RescanFileStatus::Declined, "{rel}");
            }
            let conn = Connection::open(db_path(&root)).expect("open db after raw rescan");
            assert_eq!(
                count(
                    &conn,
                    &format!("SELECT COUNT(*) FROM chunks WHERE path='{rel}'")
                ),
                0,
                "{rel}: rescan inserted content chunks"
            );
            drop(conn);
            fs::remove_dir_all(root).expect("cleanup raw percept root");
        }
    }

    #[test]
    fn scan_indexes_child_with_marker_stream_and_no_segment_file_row() {
        let root = temp_root("segment-marker-stream");
        let child = "20260717/stream-dir/090000_300/talents/audio.md";
        write_stream_marker(
            &root,
            "20260717",
            "stream-dir",
            "090000_300",
            "marker-stream",
        );
        write(
            &root,
            "chronicle/20260717/stream-dir/090000_300/talents/audio.md",
            "# Audio\n\nMarker-derived stream text",
        );

        let report = scan_journal(&root, true).expect("scan child");
        assert_eq!(report.indexed, 1);
        let conn = Connection::open(db_path(&root)).expect("open db");
        let row = chunk_row(&conn, child);
        assert_eq!(row.0, "20260717");
        assert_eq!(row.1, "");
        assert_eq!(row.2, "audio");
        assert_eq!(row.3, Some("marker-stream".to_string()));
        assert_eq!(row.4, "morning");
        assert!(chunk_content(&conn, child).contains("Marker-derived stream text"));
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM files WHERE path='20260717/stream-dir/090000_300'"
            ),
            0
        );
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup marker-stream root");
    }

    #[test]
    fn scan_indexes_jsonl_families_with_path_metadata() {
        let root = temp_root("jsonl-families");
        write(
            &root,
            "config/actions/20240101.jsonl",
            r#"{"action":"identity_update","actor":"settings","source":"app","timestamp":"2025-12-16T07:33:05.135587+00:00","params":{"name":"Alice"}}
"#,
        );
        write(
            &root,
            "facets/Work/events/20240101.jsonl",
            r#"{"type":"meeting","title":"Standup","start":"09:00:00","end":"09:30:00","participants":["Alice","Bob"],"summary":"Daily sync"}
"#,
        );
        write(
            &root,
            "facets/Work/activities/20240101.jsonl",
            r#"{}
{"id":"coding_090000_300","segments":["090000_300"]}
"#,
        );
        write(
            &root,
            "facets/Work/logs/20240101.jsonl",
            r#"{"action":"activity_update","actor":"activities","source":"app","params":{"id":"coding"}}
"#,
        );

        let report = scan_journal(&root, true).expect("scan jsonl families");
        assert_eq!(report.indexed, 4);
        let conn = Connection::open(db_path(&root)).expect("open db");
        let config_row: (String, String, String, Option<String>, String, String) = conn
            .query_row(
                "SELECT day, facet, agent, stream, time_bucket, content FROM chunks WHERE path='config/actions/20240101.jsonl'",
                [],
                |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                        row.get(5)?,
                    ))
                },
            )
            .expect("config action row");
        assert_eq!(
            config_row,
            (
                "20240101".to_string(),
                String::new(),
                "action".to_string(),
                None,
                String::new(),
                "### Identity Update by settings\n\n**Source:** app | **Time:** 07:33:05\n\n**Parameters:**\n- name: Alice".to_string(),
            )
        );

        let event_row: (String, String, String, String) = conn
            .query_row(
                "SELECT day, facet, agent, content FROM chunks WHERE path='facets/Work/events/20240101.jsonl'",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )
            .expect("event row");
        assert_eq!(event_row.0, "20240101");
        assert_eq!(event_row.1, "work");
        assert_eq!(event_row.2, "event");
        assert!(event_row.3.contains("### Meeting: Standup"));
        assert!(event_row.3.contains("**Participants:** Alice, Bob"));

        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM chunks WHERE path='facets/Work/activities/20240101.jsonl' AND agent='activity'"
            ),
            2
        );
        let activity_content: String = conn
            .query_row(
                "SELECT content FROM chunks WHERE path='facets/Work/activities/20240101.jsonl' AND idx=1",
                [],
                |row| row.get(0),
            )
            .expect("activity content");
        assert!(activity_content.contains("### Coding 090000 300"));
        assert!(activity_content.contains("- Time: 09:00-09:05"));

        let action_log_agent: String = conn
            .query_row(
                "SELECT agent FROM chunks WHERE path='facets/Work/logs/20240101.jsonl'",
                [],
                |row| row.get(0),
            )
            .expect("facet log row");
        assert_eq!(action_log_agent, "action");
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup jsonl families root");
    }

    #[test]
    fn scan_indexes_facet_entities_and_observations() {
        let root = temp_root("facet-entities-observations");
        write(
            &root,
            "facets/work/entities/20260304.jsonl",
            r#"{"type":"Person","name":"Romeo Montague","description":"Met Juliet at Denver Tech Summit","tags":["summit"],"aka":["Romeo"],"role":"Engineer"}
"#,
        );
        write(
            &root,
            "facets/work/entities/123.jsonl",
            r#"{"type":"Person","name":"Short Stem","description":"Short digit stem"}
"#,
        );
        write(
            &root,
            "facets/work/entities/99999999.jsonl",
            r#"{"type":"Person","name":"Invalid Day","description":"Invalid calendar day"}
"#,
        );
        write(
            &root,
            "facets/work/entities/some-slug.jsonl",
            r#"{"type":"Project","name":"Attached Shape","description":"Slug-shaped jsonl"}
"#,
        );
        write(
            &root,
            "facets/work/entities/romeo_montague/observations.jsonl",
            r#"{"content":"Prefers morning product reviews","observed_at":1772658000000,"source_day":"20260304"}
"#,
        );
        write(&root, "facets/work/entities/empty.jsonl", "");
        write(
            &root,
            "facets/work/entities/empty_person/observations.jsonl",
            "",
        );

        let report = scan_journal(&root, true).expect("scan facet entities");
        assert_eq!(report.indexed, 7);
        let conn = Connection::open(db_path(&root)).expect("open db");

        for (path, expected_agent, expected_day) in [
            (
                "facets/work/entities/20260304.jsonl",
                "entity:detected",
                "20260304",
            ),
            // This fails if the agent predicate is implemented via is_date_key.
            ("facets/work/entities/123.jsonl", "entity:detected", ""),
            (
                "facets/work/entities/99999999.jsonl",
                "entity:detected",
                "99999999",
            ),
            (
                "facets/work/entities/some-slug.jsonl",
                "entity:attached",
                "",
            ),
        ] {
            let row = chunk_row(&conn, path);
            assert_eq!(row.0, expected_day, "{path}");
            assert_eq!(row.1, "work", "{path}");
            assert_eq!(row.2, expected_agent, "{path}");
            assert_eq!(row.3, None, "{path}");
            assert_eq!(row.4, "", "{path}");
        }

        let entity_row = chunk_row(&conn, "facets/work/entities/20260304.jsonl");
        assert!(entity_row.5.contains("### Person: Romeo Montague"));
        assert!(entity_row.5.contains("Met Juliet at Denver Tech Summit"));
        assert!(entity_row.5.contains("**Tags:** summit"));
        assert!(entity_row.5.contains("**Role:** Engineer"));

        let observation_row = chunk_row(
            &conn,
            "facets/work/entities/romeo_montague/observations.jsonl",
        );
        assert_eq!(observation_row.0, "20260304");
        assert_eq!(observation_row.1, "work");
        assert_eq!(observation_row.2, "observation");
        assert_eq!(observation_row.3, None);
        assert_eq!(observation_row.4, "");
        assert!(
            observation_row
                .5
                .contains("- Prefers morning product reviews (observed: 20260304)")
        );

        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM chunks WHERE path='facets/work/entities/empty.jsonl'"
            ),
            0
        );
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM files WHERE path='facets/work/entities/empty.jsonl'"
            ),
            1
        );
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM chunks WHERE path='facets/work/entities/empty_person/observations.jsonl'"
            ),
            0
        );
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM files WHERE path='facets/work/entities/empty_person/observations.jsonl'"
            ),
            1
        );

        assert_eq!(count(&conn, "SELECT count(*) FROM edges"), 0);
        assert_eq!(report.edges_indexed, 7);
        assert_eq!(report.edge_rows_inserted, 0);
        assert_eq!(
            edge_file_paths(&conn),
            vec![
                "edges:__schema__".to_string(),
                "edges:activity-ids".to_string(),
                "edges:calendar-people".to_string(),
                "edges:retire-speaker-mentions".to_string(),
                "edges:retired-plans".to_string(),
                "edges:speaker-tiers".to_string(),
                "facets/work/entities/123.jsonl".to_string(),
                "facets/work/entities/20260304.jsonl".to_string(),
                "facets/work/entities/99999999.jsonl".to_string(),
                "facets/work/entities/empty.jsonl".to_string(),
                "facets/work/entities/empty_person/observations.jsonl".to_string(),
                "facets/work/entities/romeo_montague/observations.jsonl".to_string(),
                "facets/work/entities/some-slug.jsonl".to_string(),
            ]
        );
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup facet entities root");
    }

    #[test]
    fn scan_indexes_entity_search_rows_and_watermarks() {
        let root = temp_root("entity-search");
        write(
            &root,
            "entities/alice/entity.json",
            r#"{"name":"Alice Johnson","type":"Person","aka":["AJ"],"created_at":1767249000000}"#,
        );
        write(
            &root,
            "facets/work/entities/alice/entity.json",
            r#"{"description":"Works on native search","tags":["rust"],"last_seen":"20260102"}"#,
        );

        let report = scan_journal(&root, true).expect("scan entity search");
        assert_eq!(report.indexed, 0);
        assert_eq!(report.removed, 0);

        let conn = Connection::open(db_path(&root)).expect("open db");
        let row: (String, String, String, String, String, String, i64, String) = conn
            .query_row(
                "SELECT content, path, day, facet, agent, stream, idx, time_bucket FROM chunks WHERE agent='entity'",
                [],
                |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                        row.get(5)?,
                        row.get(6)?,
                        row.get(7)?,
                    ))
                },
            )
            .expect("entity search row");
        assert_eq!(
            row,
            (
                "Alice Johnson (Person)\nAlso known as: AJ\nWorks on native search\nTags: rust"
                    .to_string(),
                "entity_search:alice".to_string(),
                "20260102".to_string(),
                "work".to_string(),
                "entity".to_string(),
                String::new(),
                0,
                String::new(),
            )
        );
        assert_eq!(
            read_entity_search_watermark(&conn).expect("read entity watermark"),
            Some(EntitySearchWatermark {
                mtime: build_entity_search(&root)
                    .expect("rebuild entity search")
                    .watermark_mtime_secs,
                count: 2,
            })
        );
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM files WHERE path LIKE 'entity_search:%'"
            ),
            0
        );
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup entity search root");
    }

    #[test]
    fn entity_search_incremental_with_zero_sources_writes_no_watermarks() {
        let root = temp_root("entity-search-empty");
        let report = scan_journal(&root, false).expect("scan empty journal");
        assert_eq!(report.indexed, 0);
        assert_eq!(report.removed, 0);

        let conn = Connection::open(db_path(&root)).expect("open db");
        assert_eq!(
            read_entity_search_watermark(&conn).expect("read empty watermark"),
            Some(EntitySearchWatermark { mtime: 0, count: 0 })
        );
        assert_eq!(
            count(&conn, "SELECT count(*) FROM chunks WHERE agent='entity'"),
            0
        );
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup empty entity search root");
    }

    #[test]
    fn entity_search_trigger_failure_rolls_back_rows_and_watermarks_then_retries() {
        let root = temp_root("entity-search-trigger-rollback");
        write(
            &root,
            "entities/alice/entity.json",
            r#"{"name":"Alice Old","type":"Person"}"#,
        );
        scan_journal(&root, true).expect("initial entity search scan");
        let conn = open_index(&root).expect("open index");
        assert_eq!(
            chunk_content(&conn, "entity_search:alice"),
            "Alice Old (Person)"
        );
        let initial_watermark = entity_watermark(&conn);
        create_abort_trigger(
            &conn,
            "abort_entity_search_watermark",
            "BEFORE",
            "INSERT",
            "entity_search_watermark",
            None,
        );
        drop(conn);
        write(
            &root,
            "entities/alice/entity.json",
            r#"{"name":"Alice New","type":"Person"}"#,
        );

        let error = scan_journal(&root, true).expect_err("entity trigger aborts");
        assert!(error.to_string().contains("abort_entity_search_watermark"));
        let conn = Connection::open(db_path(&root)).expect("open db after failed entity search");
        assert_eq!(
            chunk_content(&conn, "entity_search:alice"),
            "Alice Old (Person)"
        );
        assert_eq!(
            read_entity_search_watermark(&conn).expect("read preserved watermark"),
            Some(initial_watermark)
        );
        assert_sqlite_and_fts_integrity(&conn);
        drop_trigger(&conn, "abort_entity_search_watermark");
        drop(conn);

        let retry = scan_journal(&root, true).expect("retry entity search");
        assert_eq!(retry.failed, 0);
        let conn = Connection::open(db_path(&root)).expect("open db after entity retry");
        assert_eq!(
            chunk_content(&conn, "entity_search:alice"),
            "Alice New (Person)"
        );
        assert_eq!(
            read_entity_search_watermark(&conn).expect("read retry watermark"),
            Some(EntitySearchWatermark {
                mtime: build_entity_search(&root)
                    .expect("read retry entity build")
                    .watermark_mtime_secs,
                count: 1,
            })
        );
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup entity trigger root");
    }

    #[test]
    fn entity_search_excludes_python_real_watermark_from_file_mtimes() {
        let root = temp_root("entity-search-python-real");
        let conn = open_index(&root).expect("open index");
        conn.execute(
            "REPLACE INTO files(path, mtime) VALUES ('entity_search:__mtime__', 1784360332.93201)",
            [],
        )
        .expect("seed python mtime watermark");
        conn.execute(
            "REPLACE INTO files(path, mtime) VALUES ('entity_search:__count__', 73.0)",
            [],
        )
        .expect("seed python count watermark");
        drop(conn);

        let report = scan_journal(&root, false).expect("scan with real watermark");
        assert_eq!(report.indexed, 0);
        assert_eq!(report.removed, 0);

        let conn = Connection::open(db_path(&root)).expect("open db");
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM files WHERE path IN ('entity_search:__mtime__', 'entity_search:__count__')"
            ),
            0
        );
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM files WHERE path LIKE 'entity_search:%' AND typeof(mtime)='integer'"
            ),
            0
        );
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup python real root");
    }

    #[test]
    fn entity_search_incremental_repairs_stale_rows_and_then_leaves_them_alone() {
        let root = temp_root("entity-search-full-force");
        write(
            &root,
            "entities/alice/entity.json",
            r#"{"name":"Alice Johnson","type":"Person"}"#,
        );
        write(
            &root,
            "facets/work/entities/alice/entity.json",
            r#"{"description":"Fresh content"}"#,
        );

        scan_journal(&root, true).expect("initial full scan");
        let conn = Connection::open(db_path(&root)).expect("open db");
        conn.execute(
            "UPDATE chunks SET content='stale content' WHERE agent='entity'",
            [],
        )
        .expect("make entity chunk stale");
        drop(conn);

        // Rows that differ from what the journal says are rewritten even though
        // no entity file changed.
        scan_journal(&root, false).expect("incremental scan");
        let conn = Connection::open(db_path(&root)).expect("open db after incremental");
        let (content, rowid): (String, i64) = conn
            .query_row(
                "SELECT content, rowid FROM chunks WHERE agent='entity'",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .expect("entity content after incremental");
        assert_eq!(content, "Alice Johnson (Person)\nFresh content");
        drop(conn);

        // Rows that match are left as they are. A rewrite would take a rowid
        // above the probe's, so an unchanged rowid means no rewrite.
        let conn = Connection::open(db_path(&root)).expect("open db for probe");
        conn.execute(
            "INSERT INTO chunks(rowid, content, path, agent) VALUES (?, 'probe', 'probe', 'probe')",
            [rowid + 1000],
        )
        .expect("insert probe row");
        drop(conn);
        scan_journal(&root, false).expect("second incremental scan");
        let conn = Connection::open(db_path(&root)).expect("open db after second incremental");
        let unchanged: i64 = conn
            .query_row("SELECT rowid FROM chunks WHERE agent='entity'", [], |row| {
                row.get(0)
            })
            .expect("entity rowid after second incremental");
        assert_eq!(unchanged, rowid);
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup full force root");
    }

    #[test]
    fn entity_search_entity_data_mtime_change_rebuilds_incrementally() {
        let root = temp_root("entity-search-data-change");
        write(
            &root,
            "entities/alice/entity.json",
            r#"{"name":"Alice Johnson","type":"Person"}"#,
        );
        write(
            &root,
            "facets/work/entities/alice/entity.json",
            r#"{"description":"Original description"}"#,
        );

        scan_journal(&root, true).expect("initial full scan");
        let conn = Connection::open(db_path(&root)).expect("open db");
        let initial = read_entity_search_watermark(&conn)
            .expect("read initial entity watermark")
            .expect("initial entity watermark");
        assert_eq!(initial.count, 2);
        write_entity_search_watermark(&conn, 0, initial.count)
            .expect("age stored entity search mtime");
        drop(conn);

        write(
            &root,
            "entities/alice/entity.json",
            r#"{"name":"Alice Updated","type":"Person"}"#,
        );
        let report = scan_journal(&root, false).expect("incremental rebuild");
        assert_eq!(report.indexed, 0);
        assert_eq!(report.removed, 0);

        let conn = Connection::open(db_path(&root)).expect("open db after rebuild");
        let row = chunk_row(&conn, "entity_search:alice");
        assert_eq!(row.5, "Alice Updated (Person)\nOriginal description");
        let watermark = read_entity_search_watermark(&conn)
            .expect("read rebuilt watermark")
            .expect("rebuilt watermark");
        assert!(watermark.mtime > 0);
        assert_eq!(watermark.count, initial.count);
        assert!(initial.mtime > 0);
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup data change root");
    }

    #[test]
    fn entity_search_removing_all_sources_rebuilds_to_zero_watermarks() {
        let root = temp_root("entity-search-remove-all");
        write(
            &root,
            "entities/alice/entity.json",
            r#"{"name":"Alice Johnson","type":"Person"}"#,
        );
        write(
            &root,
            "facets/work/entities/alice/entity.json",
            r#"{"description":"Will be removed"}"#,
        );

        scan_journal(&root, true).expect("initial full scan");
        fs::remove_file(root.join("entities/alice/entity.json")).expect("remove identity");
        fs::remove_file(root.join("facets/work/entities/alice/entity.json"))
            .expect("remove relationship");

        scan_journal(&root, false).expect("incremental remove all");
        let conn = Connection::open(db_path(&root)).expect("open db after remove all");
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM chunks WHERE path LIKE 'entity_search:%' OR agent='entity'"
            ),
            0
        );
        assert_eq!(
            read_entity_search_watermark(&conn).expect("read zero watermark"),
            Some(EntitySearchWatermark { mtime: 0, count: 0 })
        );
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup remove all root");
    }

    #[test]
    fn entity_search_blocked_only_stops_rebuilding_after_first_incremental_scan() {
        let root = temp_root("entity-search-blocked-only");
        write(
            &root,
            "entities/blocked/entity.json",
            r#"{"name":"Blocked Person","type":"Person","blocked":true}"#,
        );

        scan_journal(&root, false).expect("first blocked-only scan");
        let conn = Connection::open(db_path(&root)).expect("open db after first blocked scan");
        assert_eq!(
            read_entity_search_watermark(&conn).expect("read blocked watermark"),
            Some(EntitySearchWatermark {
                mtime: build_entity_search(&root)
                    .expect("build blocked entity search")
                    .watermark_mtime_secs,
                count: 1,
            })
        );
        assert_eq!(
            count(&conn, "SELECT count(*) FROM chunks WHERE agent='entity'"),
            0
        );
        conn.execute(
            "INSERT INTO chunks(content, path, day, facet, agent, stream, idx, time_bucket) VALUES ('stale blocked rebuild probe', 'entity_search:stale', '', '', 'legacy', '', 0, '')",
            [],
        )
        .expect("seed stale non-entity chunk");
        drop(conn);

        scan_journal(&root, false).expect("second blocked-only scan");
        let conn = Connection::open(db_path(&root)).expect("open db after second blocked scan");
        assert!(
            read_entity_search_watermark(&conn)
                .expect("read stable blocked watermark")
                .is_some()
        );
        assert_eq!(
            count(&conn, "SELECT count(*) FROM chunks WHERE agent='entity'"),
            0
        );
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM chunks WHERE content='stale blocked rebuild probe'"
            ),
            1
        );
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup blocked-only root");
    }

    #[test]
    fn entity_search_clean_rebuild_clears_stale_entity_rows() {
        let root = temp_root("entity-search-clean-rebuild");
        write(
            &root,
            "entities/alice/entity.json",
            r#"{"name":"Alice Johnson","type":"Person"}"#,
        );
        write(
            &root,
            "facets/work/entities/alice/entity.json",
            r#"{"description":"Fresh row"}"#,
        );
        let conn = open_index(&root).expect("open index");
        conn.execute(
            "INSERT INTO chunks(content, path, day, facet, agent, stream, idx, time_bucket) VALUES ('stale entity-search row', 'entity_search:stale', '', '', 'entity', '', 0, '')",
            [],
        )
        .expect("seed stale entity-search row");
        conn.execute(
            "INSERT INTO chunks(content, path, day, facet, agent, stream, idx, time_bucket) VALUES ('stale legacy entity row', 'entities/stale/entity.json', '', '', 'legacy', '', 0, '')",
            [],
        )
        .expect("seed stale legacy entity row");
        drop(conn);

        scan_journal(&root, false).expect("clean rebuild scan");
        let conn = Connection::open(db_path(&root)).expect("open db after clean rebuild");
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM chunks WHERE content IN ('stale entity-search row', 'stale legacy entity row')"
            ),
            0
        );
        assert_eq!(count(&conn, "SELECT count(*) FROM chunks"), 1);
        let row = chunk_row(&conn, "entity_search:alice");
        assert_eq!(row.2, "entity");
        assert_eq!(row.5, "Alice Johnson (Person)\nFresh row");
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup clean rebuild root");
    }

    #[test]
    fn entity_search_replacement_removes_all_old_chunks_but_preserves_other_agents() {
        let root = temp_root("entity-search-duplicate-chunks");
        write(
            &root,
            "entities/alice/entity.json",
            r#"{"name":"Alice","type":"Person"}"#,
        );
        let mut conn = open_index(&root).expect("open index");
        for (path, agent, content) in [
            ("entity_search:alice", "entity", "old first"),
            ("entity_search:alice", "entity", "old duplicate"),
            ("entity_search:alice", "other", "unrelated"),
            ("entity_search:removed", "entity", "removed entity"),
            ("entity_search:removed", "other", "unrelated removed path"),
        ] {
            conn.execute(
                "INSERT INTO chunks(content,path,day,facet,agent,stream,idx,time_bucket) VALUES (?,?,'','',?,'',0,'')",
                params![content, path, agent],
            ).expect("seed mixed rows");
        }
        let tx = conn.transaction().expect("start entity update");
        index_entity_search(&tx, &root, true).expect("replace entity rows");
        tx.commit().expect("commit entity update");
        assert_eq!(
            count(&conn, "SELECT count(*) FROM chunks WHERE agent='entity'"),
            1
        );
        assert_eq!(
            count(&conn, "SELECT count(*) FROM chunks WHERE agent='other'"),
            2
        );
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM chunks WHERE content='Alice (Person)' AND path='entity_search:alice' AND agent='entity'"
            ),
            1
        );
        assert_sqlite_and_fts_integrity(&conn);
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup mixed entity rows root");
    }

    #[test]
    fn entity_search_rewrites_only_changed_entity_rows() {
        let root = temp_root("entity-search-per-entity-diff");
        write(
            &root,
            "entities/alice/entity.json",
            r#"{"name":"Alice Old","type":"Person"}"#,
        );
        write(
            &root,
            "entities/bob/entity.json",
            r#"{"name":"Bob","type":"Person"}"#,
        );
        scan_journal(&root, false).expect("initial entity scan");
        let conn = open_index(&root).expect("open initial index");
        let initial_rowids = entity_rowids(&conn);
        let watermark = entity_watermark(&conn);
        write_entity_search_watermark(&conn, 0, watermark.count).expect("age watermark");
        drop(conn);

        write(
            &root,
            "entities/alice/entity.json",
            r#"{"name":"Alice New","type":"Person"}"#,
        );
        scan_journal(&root, false).expect("incremental entity diff");
        let conn = Connection::open(db_path(&root)).expect("open updated index");
        let updated_rowids = entity_rowids(&conn);
        assert_ne!(
            updated_rowids["entity_search:alice"],
            initial_rowids["entity_search:alice"]
        );
        assert_eq!(
            updated_rowids["entity_search:bob"],
            initial_rowids["entity_search:bob"]
        );
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup per-entity diff root");
    }

    #[test]
    fn entity_search_rename_with_preserved_mtime_repairs_paths() {
        let root = temp_root("entity-search-rename");
        write(
            &root,
            "entities/alice/entity.json",
            r#"{"name":"Alice","type":"Person"}"#,
        );
        write(
            &root,
            "facets/work/entities/alice/entity.json",
            r#"{"description":"Renamed relationship"}"#,
        );
        scan_journal(&root, false).expect("initial entity scan");
        fs::rename(root.join("entities/alice"), root.join("entities/alicia"))
            .expect("rename canonical entity without rewriting it");
        fs::rename(
            root.join("facets/work/entities/alice"),
            root.join("facets/work/entities/alicia"),
        )
        .expect("rename relationship without rewriting it");

        scan_journal(&root, false).expect("rename reconciliation scan");
        let conn = Connection::open(db_path(&root)).expect("open renamed index");
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM chunks WHERE path='entity_search:alice'"
            ),
            0
        );
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM chunks WHERE path='entity_search:alicia'"
            ),
            1
        );
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup rename root");
    }

    #[test]
    fn entity_search_repairs_a_deleted_entity_chunk_on_light_scan() {
        let root = temp_root("entity-search-repair-partial");
        write(
            &root,
            "entities/alice/entity.json",
            r#"{"name":"Alice","type":"Person"}"#,
        );
        scan_journal(&root, false).expect("initial entity scan");
        let conn = open_index(&root).expect("open initial index");
        conn.execute(
            "DELETE FROM chunks WHERE agent='entity' AND path='entity_search:alice'",
            [],
        )
        .expect("delete one entity path");
        drop(conn);

        scan_journal(&root, false).expect("repair light scan");
        let conn = Connection::open(db_path(&root)).expect("open repaired index");
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM chunks WHERE agent='entity' AND path='entity_search:alice'"
            ),
            1
        );
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup repair root");
    }

    #[test]
    fn entity_search_full_recovery_matches_a_from_empty_build() {
        let root = temp_root("entity-search-full-recovery");
        write(
            &root,
            "entities/alice/entity.json",
            r#"{"name":"Alice","type":"Person"}"#,
        );
        write(
            &root,
            "entities/bob/entity.json",
            r#"{"name":"Bob","type":"Person"}"#,
        );
        scan_journal(&root, false).expect("initial entity scan");
        let conn = open_index(&root).expect("open corruptible index");
        conn.execute(
            "INSERT INTO chunks(content, path, day, facet, agent, stream, idx, time_bucket) VALUES ('stale', 'entity_search:stale', '', '', 'entity', '', 0, '')",
            [],
        )
        .expect("seed stale entity row");
        drop(conn);

        scan_journal(&root, true).expect("full recovery scan");
        let conn = Connection::open(db_path(&root)).expect("open recovered index");
        let recovered = stored_entity_search_rows(&conn)
            .expect("read recovered rows")
            .rows;
        drop(conn);

        reset_index(&root).expect("reset index for from-empty comparison");
        scan_journal(&root, true).expect("from-empty full scan");
        let conn = Connection::open(db_path(&root)).expect("open from-empty index");
        assert_eq!(
            stored_entity_search_rows(&conn)
                .expect("read from-empty rows")
                .rows,
            recovered
        );
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup full recovery root");
    }

    #[test]
    fn entity_search_removes_deleted_entities_and_adds_new_ones_without_orphans() {
        let root = temp_root("entity-search-delete-add");
        write(
            &root,
            "entities/alice/entity.json",
            r#"{"name":"Alice","type":"Person"}"#,
        );
        scan_journal(&root, false).expect("initial entity scan");
        fs::remove_file(root.join("entities/alice/entity.json")).expect("remove alice");
        write(
            &root,
            "entities/bob/entity.json",
            r#"{"name":"Bob","type":"Person"}"#,
        );

        scan_journal(&root, false).expect("delete/add light scan");
        let conn = Connection::open(db_path(&root)).expect("open delete/add index");
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM chunks WHERE agent='entity' AND path='entity_search:alice'"
            ),
            0
        );
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM chunks WHERE agent='entity' AND path='entity_search:bob'"
            ),
            1
        );
        assert_eq!(
            count(&conn, "SELECT count(*) FROM chunks WHERE agent='entity'"),
            1
        );
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup delete/add root");
    }

    #[test]
    fn reset_then_light_scan_rebuilds_entity_search_and_watermark() {
        let root = temp_root("entity-search-reset-light");
        write(
            &root,
            "entities/alice/entity.json",
            r#"{"name":"Alice","type":"Person"}"#,
        );
        scan_journal(&root, false).expect("initial entity scan");
        reset_index(&root).expect("reset index");
        let conn = Connection::open(db_path(&root)).expect("open reset index");
        assert_eq!(
            read_entity_search_watermark(&conn).expect("read reset watermark"),
            None
        );
        drop(conn);

        scan_journal(&root, false).expect("light scan after reset");
        let conn = Connection::open(db_path(&root)).expect("open rebuilt index");
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM chunks WHERE agent='entity' AND path='entity_search:alice'"
            ),
            1
        );
        assert_eq!(entity_watermark(&conn).count, 1);
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup reset light root");
    }

    #[test]
    fn entity_search_migrates_legacy_watermarks_once_without_rebuilding_rows() {
        let root = temp_root("entity-search-legacy-migration");
        write(
            &root,
            "entities/alice/entity.json",
            r#"{"name":"Alice","type":"Person"}"#,
        );
        let build = build_entity_search(&root).expect("build legacy entity rows");
        let conn = open_index(&root).expect("open legacy index");
        insert_entity_search_rows(&conn, &build.rows).expect("seed legacy entity rows");
        conn.execute(
            "REPLACE INTO files(path, mtime) VALUES (?, ?)",
            params![
                ENTITY_SEARCH_WATERMARK_MTIME_PATH,
                build.watermark_mtime_secs as f64 + 0.93201
            ],
        )
        .expect("seed legacy real mtime");
        conn.execute(
            "REPLACE INTO files(path, mtime) VALUES (?, ?)",
            params![ENTITY_SEARCH_WATERMARK_COUNT_PATH, build.count],
        )
        .expect("seed legacy count");
        let rowids_before = entity_rowids(&conn);
        drop(conn);

        scan_journal(&root, false).expect("migrate legacy watermark");
        let conn = Connection::open(db_path(&root)).expect("open migrated index");
        assert_eq!(
            entity_watermark(&conn),
            EntitySearchWatermark {
                mtime: build.watermark_mtime_secs,
                count: build.count,
            }
        );
        assert_eq!(entity_rowids(&conn), rowids_before);
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM files WHERE path LIKE 'entity_search:%'"
            ),
            0
        );
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup legacy migration root");
    }

    #[test]
    fn scan_indexes_structured_imports_with_formatter_agent() {
        let root = temp_root("structured-import");
        write(
            &root,
            "chronicle/20260101/import.ics/imported.jsonl",
            r#"{"import":{"source":"ICS"},"entry_count":2}
{"type":"calendar_event","title":"Planning Session","ts":"2026-01-01T09:30:00-07:00","duration_minutes":30}
{"type":"generic"}
"#,
        );

        let report = scan_journal(&root, true).expect("scan structured import");
        assert_eq!(report.indexed, 1);
        let conn = Connection::open(db_path(&root)).expect("open db");
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM chunks WHERE path='20260101/import.ics/imported.jsonl'"
            ),
            1
        );
        let row: (
            String,
            String,
            String,
            Option<String>,
            String,
            String,
        ) = conn
            .query_row(
                "SELECT day, facet, agent, stream, time_bucket, content FROM chunks WHERE path='20260101/import.ics/imported.jsonl'",
                [],
                |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                        row.get(5)?,
                    ))
                },
            )
            .expect("structured import row");
        assert_eq!(row.0, "20260101");
        assert_eq!(row.1, "");
        assert_eq!(row.2, "import.ics");
        assert_eq!(row.3, None);
        assert_eq!(row.4, "");
        assert!(row.5.contains("Planning Session"));
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup structured import root");
    }

    #[test]
    fn scan_indexes_ai_chat_imports_without_metadata_facet() {
        let root = temp_root("ai-chat-import");
        write(
            &root,
            "chronicle/20260101/import.claude/thread_a/conversation_transcript.jsonl",
            r#"{"model":"claude-3","imported":{"facet":"work"}}
{"start":"00:00:01","speaker":"User","text":"Hello"}
{"start":"00:00:02","speaker":"Assistant","text":"Hi there"}
{"start":"00:00:03","speaker":"Assistant","text":""}
"#,
        );

        let report = scan_journal(&root, true).expect("scan ai chat import");
        assert_eq!(report.indexed, 1);
        let conn = Connection::open(db_path(&root)).expect("open db");
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM chunks WHERE path='20260101/import.claude/thread_a/conversation_transcript.jsonl'"
            ),
            2
        );
        let row: (
            String,
            String,
            String,
            Option<String>,
            String,
            String,
        ) = conn
            .query_row(
                "SELECT day, facet, agent, stream, time_bucket, content FROM chunks WHERE path='20260101/import.claude/thread_a/conversation_transcript.jsonl' ORDER BY idx LIMIT 1",
                [],
                |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                        row.get(5)?,
                    ))
                },
            )
            .expect("ai chat import row");
        assert_eq!(row.0, "20260101");
        assert_eq!(row.1, "");
        assert_eq!(row.2, "import.claude");
        assert_eq!(row.3, None);
        assert_eq!(row.4, "");
        assert!(row.5.contains("**User:**"));
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup ai chat import root");
    }

    #[test]
    fn scan_indexes_generic_text_import_transcripts() {
        let root = temp_root("import-text");
        write(
            &root,
            "chronicle/20260818/import.text/065323_5/conversation_transcript.jsonl",
            r#"{"imported":{"id":"20260818_065323"},"raw":"../../../imports/20260818_065323/rung4.md"}
{"start":"00:00:00","text":"The zarquon threshold for segment indexing needs a verbatim check.","source":"import"}
"#,
        );

        let report = scan_journal(&root, true).expect("scan generic text import");
        assert_eq!(report.indexed, 1);
        let conn = Connection::open(db_path(&root)).expect("open db");
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM chunks WHERE path='20260818/import.text/065323_5/conversation_transcript.jsonl'"
            ),
            1
        );
        let content: String = conn
            .query_row(
                "SELECT content FROM chunks WHERE path='20260818/import.text/065323_5/conversation_transcript.jsonl'",
                [],
                |row| row.get(0),
            )
            .expect("generic text import chunk");
        assert!(
            content.contains("zarquon threshold"),
            "indexed chunk must carry the owner's text, got {content}"
        );
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup generic text import root");
    }

    #[test]
    fn scan_writes_file_row_for_zero_chunk_ai_chat_import() {
        let root = temp_root("zero-ai-chat-import");
        write(
            &root,
            "chronicle/20260101/import.gemini/thread_a/conversation_transcript.jsonl",
            r#"{"model":"gemini"}
{"start":"00:00:01","speaker":"User","text":""}
{"start":"00:00:02","speaker":"Assistant","text":""}
"#,
        );

        let report = scan_journal(&root, true).expect("scan zero ai chat import");
        assert_eq!(report.indexed, 1);
        let conn = Connection::open(db_path(&root)).expect("open db");
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM chunks WHERE path='20260101/import.gemini/thread_a/conversation_transcript.jsonl'"
            ),
            0
        );
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM files WHERE path='20260101/import.gemini/thread_a/conversation_transcript.jsonl'"
            ),
            1
        );
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup zero ai chat import root");
    }

    #[test]
    fn scan_indexes_at_least_one_chunk_for_every_content_family() {
        let root = temp_root("all-content-families");
        for (rel, text) in [
            ("chronicle/20260101/talents/flow.md", "# Flow\n\nBody\n"),
            (
                "facets/work/events/20260101.jsonl",
                r#"{"type":"meeting","title":"Standup","start":"09:00:00"}
"#,
            ),
            (
                "facets/work/activities/20260101.jsonl",
                r#"{"id":"coding","created_at":1}
"#,
            ),
            (
                "config/actions/20260101.jsonl",
                r#"{"action":"identity_update","timestamp":"2026-01-01T00:00:00+00:00"}
"#,
            ),
            (
                "chronicle/20260101/import.ics/imported.jsonl",
                r#"{"import":{"source":"ics"}}
{"type":"calendar_event","title":"Planning","ts":"2026-01-01T09:30:00-07:00"}
"#,
            ),
            (
                "chronicle/20260101/import.claude/thread/conversation_transcript.jsonl",
                r#"{"model":"claude"}
{"start":"00:00:01","speaker":"User","text":"Hello"}
"#,
            ),
            (
                "chronicle/20260101/default/090000_300/browser_example.jsonl",
                r#"{"t":"segment_start","ts":1,"url":"https://example.com","blocks":[{"type":"text","text":"Page"}]}
"#,
            ),
            (
                "chronicle/20260101/talents/pulse.jsonl",
                r#"{"ts":1,"summary":"steady"}
"#,
            ),
            (
                "facets/work/entities/20260101.jsonl",
                r#"{"type":"Person","name":"Alice"}
"#,
            ),
            (
                "facets/work/entities/alice/observations.jsonl",
                r#"{"content":"Observation","observed_at":1}
"#,
            ),
            (
                "chronicle/20260101/default/090000_300/talents/documents.json",
                r#"{"documents":[{"title":"Contract","summary":"Signed","kind":"pdf"}]}
"#,
            ),
            (
                "chronicle/20260101/default/090000_300/talents/screen.json",
                r#"{"summary":"Editor open","applications":["nvim"]}
"#,
            ),
            (
                "chronicle/20260101/default/090000_300/talents/sense.json",
                r#"{"entities":[{"name":"Alice","type":"Person"}]}
"#,
            ),
            (
                "chronicle/20260101/talents/morning_briefing.json",
                r#"{"greeting":"Morning","sections":[{"title":"Today","items":["Ship"]}]}
"#,
            ),
        ] {
            write(&root, rel, text);
        }

        let report = scan_journal(&root, true).expect("scan every content family");
        assert_eq!(report.indexed, 14);
        let conn = Connection::open(db_path(&root)).expect("open db");
        for rel in [
            "20260101/talents/flow.md",
            "facets/work/events/20260101.jsonl",
            "facets/work/activities/20260101.jsonl",
            "config/actions/20260101.jsonl",
            "20260101/import.ics/imported.jsonl",
            "20260101/import.claude/thread/conversation_transcript.jsonl",
            "20260101/default/090000_300/browser_example.jsonl",
            "20260101/talents/pulse.jsonl",
            "facets/work/entities/20260101.jsonl",
            "facets/work/entities/alice/observations.jsonl",
            "20260101/default/090000_300/talents/documents.json",
            "20260101/default/090000_300/talents/screen.json",
            "20260101/default/090000_300/talents/sense.json",
            "20260101/talents/morning_briefing.json",
        ] {
            assert!(
                count(
                    &conn,
                    &format!("SELECT count(*) FROM chunks WHERE path='{rel}'")
                ) > 0,
                "{rel} did not produce a chunk"
            );
        }
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup all families root");
    }

    #[test]
    fn a_deleted_segment_is_not_indexed_and_its_leftovers_clear_on_the_next_pass() {
        let root = temp_root("deleted-segment");
        let live = "20260101/default/090000_300/talents/sense.json";
        let deleted = "20260101/phone_screenshots/093311_1/talents/sense.json";
        write(
            &root,
            &format!("chronicle/{live}"),
            r#"{"density":"active","content_type":"work"}"#,
        );
        write(
            &root,
            &format!("chronicle/{deleted}"),
            r#"{"density":"idle","content_type":"idle"}"#,
        );
        scan_journal(&root, true).expect("first pass");
        let chunks = |rel: &str| {
            let conn = Connection::open(db_path(&root)).expect("open db");
            count(
                &conn,
                &format!("SELECT count(*) FROM chunks WHERE path='{rel}'"),
            ) + count(
                &conn,
                &format!("SELECT count(*) FROM files WHERE path='{rel}'"),
            )
        };
        assert!(
            chunks(deleted) > 0,
            "the leftover is indexed before its tombstone"
        );

        // The owner deletes it: the trash leaves a tombstone, and a late writer's
        // file beside it is a leftover.
        write(
            &root,
            "chronicle/20260101/phone_screenshots/093311_1/tombstone.json",
            "{}",
        );
        scan_journal(&root, false).expect("light pass");
        assert_eq!(chunks(deleted), 0, "the leftover clears on the next pass");
        assert!(chunks(live) > 0, "a live segment stays");

        // A file written there later is declined, not indexed.
        assert_eq!(
            rescan_file(&root, Path::new(deleted)).expect("rescan"),
            RescanFileStatus::Declined
        );
        assert_eq!(chunks(deleted), 0);
        fs::remove_dir_all(root).expect("cleanup deleted segment root");
    }

    const LIVE_DOCUMENT: &str = "20260101/default/090000_300/talents/documents.json";
    const DELETED_DOCUMENT: &str = "20260102/phone/100000_300/talents/documents.json";
    const DELETED_MARKER: &str = "chronicle/20260102/phone/100000_300/tombstone.json";

    /// A document naming the same two people.
    fn write_shared_document(root: &Path, rel: &str) {
        write(
            root,
            &format!("chronicle/{rel}"),
            r#"{"parties":[{"name":"Ada Edge"},{"name":"Byron Edge"}]}"#,
        );
    }

    fn seed_shared_documents(root: &Path, rels: &[&str]) {
        write_owner_zone(root);
        for (id, name) in [("edge_ada", "Ada Edge"), ("edge_byron", "Byron Edge")] {
            write(
                root,
                &format!("entities/{id}/entity.json"),
                &serde_json::json!({"id": id, "name": name, "type": "Person"}).to_string(),
            );
        }
        for rel in rels {
            write_shared_document(root, rel);
        }
    }

    /// The files behind the two people's connections, and the files tracked for them.
    fn connected_documents(root: &Path) -> (Vec<String>, Vec<String>) {
        let conn = Connection::open(db_path(root)).unwrap();
        let paths = |sql: &str| {
            conn.prepare(sql)
                .unwrap()
                .query_map([], |row| row.get::<_, String>(0))
                .unwrap()
                .collect::<Result<Vec<_>, _>>()
                .unwrap()
        };
        (
            paths("SELECT path FROM edges WHERE source='document' ORDER BY path"),
            paths("SELECT path FROM edge_files WHERE path LIKE '%documents.json' ORDER BY path"),
        )
    }

    fn both(rels: &[&str]) -> (Vec<String>, Vec<String>) {
        let rels = rels.iter().map(|rel| (*rel).to_owned()).collect::<Vec<_>>();
        (rels.clone(), rels)
    }

    #[test]
    fn a_deleted_recording_connects_no_one_until_it_is_restored() {
        for full in [false, true] {
            let root = temp_root(&format!("deleted-connection-{full}"));
            seed_shared_documents(&root, &[LIVE_DOCUMENT, DELETED_DOCUMENT]);
            scan_journal(&root, true).unwrap();
            assert_eq!(
                connected_documents(&root),
                both(&[LIVE_DOCUMENT, DELETED_DOCUMENT])
            );

            write(&root, DELETED_MARKER, "{}");
            scan_journal(&root, full).unwrap();
            assert_eq!(connected_documents(&root), both(&[LIVE_DOCUMENT]));

            // A late writer finishes after the delete.
            write_shared_document(&root, DELETED_DOCUMENT);
            scan_journal(&root, full).unwrap();
            assert_eq!(connected_documents(&root), both(&[LIVE_DOCUMENT]));

            fs::remove_file(root.join(DELETED_MARKER)).unwrap();
            scan_journal(&root, full).unwrap();
            assert_eq!(
                connected_documents(&root),
                both(&[LIVE_DOCUMENT, DELETED_DOCUMENT])
            );
            fs::remove_dir_all(root).unwrap();
        }
    }

    #[test]
    fn a_light_scan_clears_the_only_recording_when_it_is_deleted_and_not_when_its_disk_goes() {
        let root = temp_root("deleted-only-connection");
        seed_shared_documents(&root, &[DELETED_DOCUMENT]);
        scan_journal(&root, true).unwrap();
        assert_eq!(connected_documents(&root), both(&[DELETED_DOCUMENT]));

        fs::rename(root.join("chronicle"), root.join("away")).unwrap();
        let report = scan_journal(&root, false).unwrap();
        assert!(report.retained_prune_guarded);
        assert_eq!(connected_documents(&root), both(&[DELETED_DOCUMENT]));

        fs::rename(root.join("away"), root.join("chronicle")).unwrap();
        write(&root, DELETED_MARKER, "{}");
        let status = crate::status::inspect_index(&root).unwrap();
        assert!(status.retained.is_empty(), "{:?}", status.retained);
        let report = scan_journal(&root, false).unwrap();
        assert!(!report.retained_prune_guarded);
        assert_eq!(report.gone_days, GoneDays::default());
        assert_eq!(connected_documents(&root), both(&[]));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_deleted_recording_goes_while_missing_days_keep_their_rows() {
        let root = temp_root("deleted-beside-missing-days");
        let missing = ["20260103", "20260104"]
            .map(|day| format!("{day}/default/090000_300/talents/documents.json"));
        let seeded = [LIVE_DOCUMENT, DELETED_DOCUMENT, &missing[0], &missing[1]];
        seed_shared_documents(&root, &seeded);
        scan_journal(&root, true).unwrap();
        assert_eq!(connected_documents(&root), both(&seeded));

        fs::create_dir_all(root.join("away")).unwrap();
        for day in ["20260103", "20260104"] {
            fs::rename(
                root.join("chronicle").join(day),
                root.join("away").join(day),
            )
            .unwrap();
        }
        write(&root, DELETED_MARKER, "{}");
        let status = crate::status::inspect_index(&root).unwrap();
        assert_eq!(
            status.orphaned,
            BTreeSet::from([DELETED_DOCUMENT.to_owned()])
        );
        assert_eq!(status.retained, BTreeSet::from(missing.clone()));
        let report = scan_journal(&root, false).unwrap();
        assert!(report.retained_prune_guarded);
        assert_eq!(
            connected_documents(&root),
            both(&[LIVE_DOCUMENT, &missing[0], &missing[1]])
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn rebuilding_connections_leaves_out_a_deleted_recording() {
        let root = temp_root("deleted-rebuilt-connection");
        seed_shared_documents(&root, &[LIVE_DOCUMENT, DELETED_DOCUMENT]);
        scan_journal(&root, true).unwrap();
        write(&root, DELETED_MARKER, "{}");
        rebuild_edges(&root).unwrap();
        assert_eq!(connected_documents(&root), both(&[LIVE_DOCUMENT]));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_waiting_refresh_clears_a_deleted_recording_and_keeps_one_whose_file_is_missing() {
        let root = temp_root("deleted-stale-connection");
        seed_shared_documents(&root, &[LIVE_DOCUMENT, DELETED_DOCUMENT]);
        scan_journal(&root, true).unwrap();
        write(&root, DELETED_MARKER, "{}");
        fs::remove_file(root.join("chronicle").join(LIVE_DOCUMENT)).unwrap();

        let mut conn = open_index(&root).unwrap();
        conn.execute(
            "UPDATE edge_files SET mtime=? WHERE path LIKE '%documents.json'",
            [STALE_EDGE_MTIME],
        )
        .unwrap();
        let report = crate::edge_refresh::refresh_stale_edges(
            &mut conn,
            &root,
            &mut EdgeResolver::new(&root),
            &|| Ok(()),
            None,
        )
        .unwrap();
        assert_eq!((report.refreshed, report.missing), (1, 1));
        drop(conn);
        assert_eq!(connected_documents(&root), both(&[LIVE_DOCUMENT]));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn scan_indexes_browser_streams_with_marker_stream() {
        let root = temp_root("browser-stream");
        write_stream(&root, "20260703", "suze.browser", "000141_317");
        write(
            &root,
            "chronicle/20260703/suze.browser/000141_317/browser_mail-google-com.jsonl",
            r#"{"t":"segment_start","ts":1783046501000,"site":"mail.google.com","url":"https://mail.google.com/mail/u/0/#inbox","title":"Inbox - Gmail","adapter":"gmail","blocks":[{"type":"heading","text":"Inbox"},{"type":"row","text":"Ari Patel - Browser stream contract review"},{"type":"link","text":"Open pull request"}]}
{"t":"delta","ts":1783046509120,"op":"add","block":{"type":"row","text":"Status toast: All changes saved"}}
{"t":"segment_start","ts":1783046594000,"url":"https://example.com/fallback","blocks":[{"type":"text","text":"Fallback page text"}]}
{"t":"delta","ts":1783046530100,"op":"remove","block":{"type":"row","text":"Promotions tab collapsed"}}
"#,
        );

        let report = scan_journal(&root, true).expect("scan browser stream");
        assert_eq!(report.indexed, 1);
        let conn = Connection::open(db_path(&root)).expect("open db");
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM chunks WHERE path='20260703/suze.browser/000141_317/browser_mail-google-com.jsonl'"
            ),
            3
        );
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM files WHERE path='20260703/suze.browser/000141_317/browser_mail-google-com.jsonl'"
            ),
            1
        );
        let row: (String, String, String, String, String, String) = conn
            .query_row(
                "SELECT day, facet, agent, stream, time_bucket, content FROM chunks WHERE path='20260703/suze.browser/000141_317/browser_mail-google-com.jsonl' ORDER BY idx LIMIT 1",
                [],
                |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                        row.get(5)?,
                    ))
                },
            )
            .expect("browser metadata row");
        assert_eq!(row.0, "20260703");
        assert_eq!(row.1, "");
        assert_eq!(row.2, "browser");
        assert_eq!(row.3, "suze.browser");
        assert_eq!(row.4, "night");
        assert!(row.5.contains("Inbox - Gmail"));
        assert!(row.5.contains("Ari Patel - Browser stream contract review"));

        let all_content: String = conn
            .prepare(
                "SELECT content FROM chunks WHERE path='20260703/suze.browser/000141_317/browser_mail-google-com.jsonl' ORDER BY idx",
            )
            .expect("prepare browser contents")
            .query_map([], |row| row.get::<_, String>(0))
            .expect("query browser contents")
            .map(|row| row.expect("browser content row"))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(all_content.contains("https://example.com/fallback"));
        assert!(all_content.contains("Fallback page text"));
        assert!(all_content.contains("Status toast: All changes saved"));
        assert!(!all_content.contains("Promotions tab collapsed"));
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup browser stream root");
    }

    #[test]
    fn scan_indexes_day_accumulator_records_with_file_stem_agent() {
        let root = temp_root("day-accumulator");
        write(
            &root,
            "chronicle/20260304/talents/pulse.jsonl",
            r#"{"ts":10,"summary":"Clear morning","needs_you":[{"text":"Review proposal"}]}
{"title":"Second pulse","detail":"afternoon check"}
"#,
        );

        let report = scan_journal(&root, true).expect("scan day accumulator");
        assert_eq!(report.indexed, 1);
        let conn = Connection::open(db_path(&root)).expect("open db");
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM chunks WHERE path='20260304/talents/pulse.jsonl'"
            ),
            2
        );
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM files WHERE path='20260304/talents/pulse.jsonl'"
            ),
            1
        );
        let row: (String, String, String, Option<String>, String, String) = conn
            .query_row(
                "SELECT day, facet, agent, stream, time_bucket, content FROM chunks WHERE path='20260304/talents/pulse.jsonl' ORDER BY idx LIMIT 1",
                [],
                |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                        row.get(5)?,
                    ))
                },
            )
            .expect("day accumulator row");
        assert_eq!(row.0, "20260304");
        assert_eq!(row.1, "");
        assert_eq!(row.2, "pulse");
        assert_eq!(row.3, None);
        assert_eq!(row.4, "");
        assert!(row.5.contains(r#""summary":"Clear morning""#));
        assert!(row.5.contains(r#""needs_you""#));

        let second: String = conn
            .query_row(
                "SELECT content FROM chunks WHERE path='20260304/talents/pulse.jsonl' AND idx=1",
                [],
                |row| row.get(0),
            )
            .expect("second day accumulator row");
        assert!(second.contains(r#""title":"Second pulse""#));
        assert!(second.contains(r#""detail":"afternoon check""#));
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup day accumulator root");
    }

    #[test]
    fn scan_indexes_talent_json_families_with_static_agents_and_metadata() {
        let root = temp_root("talent-json");
        write_stream(&root, "20260717", "default", "090000_300");
        write(
            &root,
            "chronicle/20260717/default/090000_300/talents/documents.json",
            r#"{"overview":"Trust update.","parties":[{"name":"Priya Shah","role":"trustee"}],"key_provisions":[{"text":"Trustee may distribute assets."}],"assets":[{"name":"Brokerage Account"}],"conditions":[{"trigger":"Settlor's death","effect":"Successor trustee takes office."}],"important_dates":[{"date":"2026-07-17","meaning":"Effective date."}],"summary":"Summary."}"#,
        );
        write(
            &root,
            "chronicle/20260717/default/090000_300/talents/screen.json",
            r#"{"narrative":"Viewed the release dashboard.","entities":[{"type":"Tool","name":"Grafana","context":"Latency dashboard."}]}"#,
        );
        write(
            &root,
            "chronicle/20260717/default/090000_300/talents/sense.json",
            r#"{"content_type":"meeting","activity_summary":"Reviewed launch status.","entities":[{"type":"Person","name":"Alice"}],"facets":[{"facet":"work","activity":"launch","level":"high"}],"meeting_detected":true,"speakers":["Alice"]}"#,
        );
        write(
            &root,
            "chronicle/20260717/talents/morning_briefing.json",
            r#"{"metadata":{"coverage_preamble":"Daily briefing."},"your_day":[{"start":"09:00","end":"09:00","text":"Meet Alice."}],"yesterday":["Shipped."],"needs_attention":[{"text":"Review."}],"forward_look":["Prepare."],"reading":[{"facet":"work","summary":"News."}]}"#,
        );

        let report = scan_journal(&root, true).expect("scan talent json");
        assert_eq!(report.indexed, 4);
        let conn = Connection::open(db_path(&root)).expect("open db");

        for (path, agent) in [
            (
                "20260717/default/090000_300/talents/documents.json",
                "documents",
            ),
            ("20260717/default/090000_300/talents/screen.json", "screen"),
            ("20260717/default/090000_300/talents/sense.json", "sense"),
        ] {
            let row: (String, String, String, String, String) = conn
                .query_row(
                    "SELECT day, facet, agent, stream, time_bucket FROM chunks WHERE path=? ORDER BY idx LIMIT 1",
                    [path],
                    |row| {
                        Ok((
                            row.get(0)?,
                            row.get(1)?,
                            row.get(2)?,
                            row.get(3)?,
                            row.get(4)?,
                        ))
                    },
                )
                .expect("segment talent json metadata row");
            assert_eq!(
                row,
                (
                    "20260717".to_string(),
                    String::new(),
                    agent.to_string(),
                    "default".to_string(),
                    "morning".to_string(),
                ),
                "{path}"
            );
            assert_eq!(
                count(
                    &conn,
                    &format!("SELECT count(*) FROM files WHERE path='{path}'")
                ),
                1,
                "{path}"
            );
        }

        let morning_row: (String, String, String, Option<String>, String, String) = conn
            .query_row(
                "SELECT day, facet, agent, stream, time_bucket, content FROM chunks WHERE path='20260717/talents/morning_briefing.json' ORDER BY idx LIMIT 1",
                [],
                |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                        row.get(5)?,
                    ))
                },
            )
            .expect("morning briefing row");
        assert_eq!(morning_row.0, "20260717");
        assert_eq!(morning_row.1, "");
        assert_eq!(morning_row.2, "morning_briefing");
        assert_eq!(morning_row.3, None);
        assert_eq!(morning_row.4, "");
        assert!(morning_row.5.contains("- Shipped."));
        // Stored briefings' retired sections and coverage preamble are not indexed.
        assert!(!morning_row.5.contains("Meet Alice."));
        assert!(!morning_row.5.contains("Review."));
        assert!(!morning_row.5.contains("Daily briefing."));
        assert!(!morning_row.5.contains("Prepare."));
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup talent json root");
    }

    #[test]
    fn existing_briefing_index_drops_needs_attention_and_preamble_once_on_rescan() {
        let root = temp_root("briefing-reindex-once");
        let rel = "20260717/talents/morning_briefing.json";
        write(
            &root,
            &format!("chronicle/{rel}"),
            r#"{"metadata":{"coverage_preamble":"Legacy preamble needle."},"yesterday":["Shipped the kestrel."],"needs_attention":[{"text":"Legacy todo needle."}]}"#,
        );

        // Initial scan creates schema and indexes through the current formatter.
        scan_journal(&root, true).unwrap();

        // Simulate a pre-upgrade index that still holds needs_attention and
        // coverage_preamble chunks, with the migration mark absent.
        {
            let conn = Connection::open(db_path(&root)).unwrap();
            conn.execute(
                "DELETE FROM index_meta WHERE key=?",
                [BRIEFING_SUMMARY_META],
            )
            .unwrap();
            conn.execute(
                "UPDATE chunks SET content=? WHERE path=?",
                [
                    "> Legacy preamble needle.\n\n## Yesterday\n\n- Shipped the kestrel.\n\n## Needs Attention\n\n- Legacy todo needle.",
                    rel,
                ],
            )
            .unwrap();
            let pre_todo: i64 = conn
                .query_row(
                    "SELECT count(*) FROM chunks WHERE chunks MATCH '\"Legacy todo needle\"'",
                    [],
                    |row| row.get(0),
                )
                .unwrap();
            let pre_preamble: i64 = conn
                .query_row(
                    "SELECT count(*) FROM chunks WHERE chunks MATCH '\"Legacy preamble needle\"'",
                    [],
                    |row| row.get(0),
                )
                .unwrap();
            assert_eq!(
                pre_todo, 1,
                "fixture must start with indexed needs_attention"
            );
            assert_eq!(pre_preamble, 1, "fixture must start with indexed preamble");
        }

        // First scan after upgrade reindexes the file once and drops retired text.
        let report = scan_journal(&root, true).unwrap();
        assert_eq!(report.indexed, 1);
        {
            let conn = Connection::open(db_path(&root)).unwrap();
            let after_todo: i64 = conn
                .query_row(
                    "SELECT count(*) FROM chunks WHERE chunks MATCH '\"Legacy todo needle\"'",
                    [],
                    |row| row.get(0),
                )
                .unwrap();
            let after_preamble: i64 = conn
                .query_row(
                    "SELECT count(*) FROM chunks WHERE chunks MATCH '\"Legacy preamble needle\"'",
                    [],
                    |row| row.get(0),
                )
                .unwrap();
            let after_kept: i64 = conn
                .query_row(
                    "SELECT count(*) FROM chunks WHERE chunks MATCH '\"Shipped the kestrel\"'",
                    [],
                    |row| row.get(0),
                )
                .unwrap();
            assert_eq!(after_todo, 0);
            assert_eq!(after_preamble, 0);
            assert_eq!(after_kept, 1);
            let marked: i64 = conn
                .query_row(
                    "SELECT count(*) FROM index_meta WHERE key=?",
                    [BRIEFING_SUMMARY_META],
                    |row| row.get(0),
                )
                .unwrap();
            assert_eq!(marked, 1);
        }

        // A second scan is a no-op once the mark is set.
        let second = scan_journal(&root, true).unwrap();
        assert_eq!(second.indexed, 0);
        fs::remove_dir_all(root).expect("cleanup briefing reindex root");
    }

    #[test]
    fn briefing_reindex_queues_full_pass_when_marked_count_exceeds_light_turn_threshold() {
        let root = temp_root("briefing-reindex-full-pass");
        let count_needed = crate::todo::scan_turns_min() + 2;
        for i in 0..count_needed {
            let day = format!("2026{:02}{:02}", 1 + (i / 28), 1 + (i % 28));
            write(
                &root,
                &format!("chronicle/{day}/talents/morning_briefing.json"),
                r#"{"metadata":{},"yesterday":["Kept item."]}"#,
            );
        }
        scan_journal(&root, true).unwrap();
        {
            let conn = Connection::open(db_path(&root)).unwrap();
            conn.execute(
                "DELETE FROM index_meta WHERE key=?",
                [BRIEFING_SUMMARY_META],
            )
            .unwrap();
        }
        // Incremental scan (`full = false`) marks all briefings and queues a full pass.
        let _ = scan_journal(&root, false).unwrap();
        let pending = crate::todo::inspect(&root).unwrap();
        assert!(
            pending
                .keys
                .iter()
                .any(|key| key == solstone_core_indexer_todo::Token::ScanGuarded.key()),
            "expected a full pass queued when briefing reindex count ({count_needed}) exceeds scan_turns_min(): {pending:?}"
        );
        fs::remove_dir_all(root).expect("cleanup briefing full-pass root");
    }

    #[test]
    fn scan_writes_file_rows_for_invalid_or_non_object_talent_json() {
        let root = temp_root("invalid-talent-json");
        for segment in ["090000_300", "100000_300", "110000_300", "120000_300"] {
            write_stream(&root, "20260717", "default", segment);
        }
        let cases = [
            (
                "chronicle/20260717/default/090000_300/talents/documents.json",
                "{",
            ),
            (
                "chronicle/20260717/default/100000_300/talents/screen.json",
                "null",
            ),
            (
                "chronicle/20260717/default/110000_300/talents/sense.json",
                "42",
            ),
            (
                "chronicle/20260717/default/120000_300/talents/documents.json",
                "[]",
            ),
            ("chronicle/20260717/talents/morning_briefing.json", ""),
        ];
        for (path, text) in cases {
            write(&root, path, text);
        }

        let report = scan_journal(&root, true).expect("scan invalid talent json");
        assert_eq!(report.indexed, 5);
        assert_eq!(report.skipped, 0);
        let conn = Connection::open(db_path(&root)).expect("open db");
        for path in [
            "20260717/default/090000_300/talents/documents.json",
            "20260717/default/100000_300/talents/screen.json",
            "20260717/default/110000_300/talents/sense.json",
            "20260717/default/120000_300/talents/documents.json",
            "20260717/talents/morning_briefing.json",
        ] {
            assert_eq!(
                count(
                    &conn,
                    &format!("SELECT count(*) FROM chunks WHERE path='{path}'")
                ),
                0,
                "{path}"
            );
            assert_eq!(
                count(
                    &conn,
                    &format!("SELECT count(*) FROM files WHERE path='{path}'")
                ),
                1,
                "{path}"
            );
        }
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup invalid talent json root");
    }

    #[test]
    fn scan_preserves_empty_object_chunk_counts_by_talent_json_family() {
        let root = temp_root("empty-talent-json");
        write_stream(&root, "20260717", "default", "090000_300");
        write(
            &root,
            "chronicle/20260717/default/090000_300/talents/documents.json",
            "{}",
        );
        write(
            &root,
            "chronicle/20260717/default/090000_300/talents/screen.json",
            "{}",
        );
        write(
            &root,
            "chronicle/20260717/default/090000_300/talents/sense.json",
            "{}",
        );
        write(
            &root,
            "chronicle/20260717/talents/morning_briefing.json",
            "{}",
        );

        let report = scan_journal(&root, true).expect("scan empty talent json");
        assert_eq!(report.indexed, 4);
        let conn = Connection::open(db_path(&root)).expect("open db");
        for (path, chunks) in [
            ("20260717/default/090000_300/talents/documents.json", 1),
            ("20260717/default/090000_300/talents/screen.json", 1),
            ("20260717/default/090000_300/talents/sense.json", 0),
            ("20260717/talents/morning_briefing.json", 1),
        ] {
            assert_eq!(
                count(
                    &conn,
                    &format!("SELECT count(*) FROM chunks WHERE path='{path}'")
                ),
                chunks,
                "{path}"
            );
            assert_eq!(
                count(
                    &conn,
                    &format!("SELECT count(*) FROM files WHERE path='{path}'")
                ),
                1,
                "{path}"
            );
        }
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup empty talent json root");
    }

    #[test]
    fn scan_writes_files_rows_for_zero_chunk_jsonl() {
        let root = temp_root("zero-jsonl");
        write(
            &root,
            "facets/work/events/20240101.jsonl",
            r#"{"type":"meeting"}
{"title":""}
"#,
        );
        write(
            &root,
            "facets/work/logs/20240101.jsonl",
            r#"{"actor":"settings"}
{"action":""}
"#,
        );

        let report = scan_journal(&root, true).expect("scan zero jsonl");
        assert_eq!(report.indexed, 2);
        let conn = Connection::open(db_path(&root)).expect("open db");
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM chunks WHERE path='facets/work/events/20240101.jsonl'"
            ),
            0
        );
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM chunks WHERE path='facets/work/logs/20240101.jsonl'"
            ),
            0
        );
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM files WHERE path='facets/work/events/20240101.jsonl'"
            ),
            1
        );
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM files WHERE path='facets/work/logs/20240101.jsonl'"
            ),
            1
        );
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup zero jsonl root");
    }

    #[test]
    fn scan_skips_non_object_jsonl_lines_and_keeps_file_row() {
        let root = temp_root("non-object-jsonl");
        write(
            &root,
            "facets/work/events/20240101.jsonl",
            r#"42
["not", "object"]
not json
{"type":"meeting","title":"Planning"}
"#,
        );

        let report = scan_journal(&root, true).expect("scan non-object jsonl");
        assert_eq!(report.indexed, 1);
        let conn = Connection::open(db_path(&root)).expect("open db");
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM chunks WHERE path='facets/work/events/20240101.jsonl'"
            ),
            1
        );
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM files WHERE path='facets/work/events/20240101.jsonl'"
            ),
            1
        );
        let content: String = conn
            .query_row(
                "SELECT content FROM chunks WHERE path='facets/work/events/20240101.jsonl'",
                [],
                |row| row.get(0),
            )
            .expect("event content");
        assert!(content.contains("### Meeting: Planning"));
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup non-object jsonl root");
    }

    #[test]
    fn short_segment_length_resolves_stream_and_bucket() {
        let root = temp_root("short-segment");
        write(
            &root,
            "chronicle/20260717/default/143022_60/talents/audio.md",
            "# Audio\n\nshort segment",
        );
        write_stream(&root, "20260717", "default", "143022_60");
        let report = scan_journal(&root, true).expect("scan short segment");
        assert_eq!(report.indexed, 1);
        let conn = Connection::open(db_path(&root)).expect("open db");
        let row: (String, String) = conn
            .query_row(
                "SELECT stream, time_bucket FROM chunks WHERE path='20260717/default/143022_60/talents/audio.md'",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .expect("short segment metadata row");
        assert_eq!(row, ("default".to_string(), "afternoon".to_string()));
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup short segment root");
    }

    #[test]
    fn scan_lowercases_facet_and_agent_at_insert() {
        let root = temp_root("lowercase");
        write(
            &root,
            "apps/MyApp/talents/Digest.md",
            "# Digest\n\napp content",
        );
        write(
            &root,
            "facets/Work/activities/20260101.jsonl",
            "{\"title\":\"Planning\"}\n",
        );
        let report = scan_journal(&root, true).expect("scan mixed case");
        assert_eq!(report.indexed, 2);
        let conn = Connection::open(db_path(&root)).expect("open db");
        let app_agent: String = conn
            .query_row(
                "SELECT agent FROM chunks WHERE path='apps/MyApp/talents/Digest.md'",
                [],
                |row| row.get(0),
            )
            .expect("app agent row");
        assert_eq!(app_agent, "myapp:digest");
        let activity_row: (String, String) = conn
            .query_row(
                "SELECT facet, agent FROM chunks WHERE path='facets/Work/activities/20260101.jsonl'",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .expect("activity metadata row");
        assert_eq!(activity_row, ("work".to_string(), "activity".to_string()));
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup lowercase root");
    }

    #[test]
    fn news_markdown_is_unindexed_and_absent_from_index_after_light_scan() {
        let root = temp_root("unindexed-news");
        let news_path = "facets/work/news/20260101.md";
        let activity_path = "facets/work/activities/20260101.jsonl";
        let news_bytes = b"# Work News\n\nSome news content\n";
        write(&root, news_path, std::str::from_utf8(news_bytes).unwrap());
        write(
            &root,
            activity_path,
            "{\"id\":\"act-1\",\"title\":\"Admitted planning\",\"source\":\"user\"}\n",
        );

        let report = scan_journal(&root, false).expect("ordinary light scan");
        assert_eq!(report.indexed, 1);

        assert_eq!(
            fs::read(root.join(news_path)).expect("read news file"),
            news_bytes,
            "news bytes unchanged"
        );

        let conn = Connection::open(db_path(&root)).expect("open db");
        let news_files: i64 = conn
            .query_row(
                "SELECT count(*) FROM files WHERE path=?",
                [news_path],
                |row| row.get(0),
            )
            .expect("query news files");
        assert_eq!(news_files, 0, "news path absent from files index");

        let news_chunks: i64 = conn
            .query_row(
                "SELECT count(*) FROM chunks WHERE path=? OR agent='news'",
                [news_path],
                |row| row.get(0),
            )
            .expect("query news chunks");
        assert_eq!(
            news_chunks, 0,
            "search by that path or agent='news' returns no row"
        );

        let activity_rows: i64 = conn
            .query_row(
                "SELECT count(*) FROM chunks WHERE path=?",
                [activity_path],
                |row| row.get(0),
            )
            .expect("query activity chunks");
        assert!(activity_rows >= 1, "activity row still present");

        conn.execute(
            "REPLACE INTO files(path, mtime) VALUES (?, ?)",
            params![news_path, 1],
        )
        .expect("insert files row");
        conn.execute(
            "INSERT INTO chunks(content, path, day, facet, agent, stream, idx, time_bucket) VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
            params!["# Work News", news_path, "20260101", "work", "news", "", 0, ""],
        )
        .expect("insert chunks row");
        drop(conn);

        crate::chunk_sources::apply_path_lookup(&root).expect("apply path lookup");

        scan_journal(&root, false).expect("second light scan");

        assert_eq!(
            fs::read(root.join(news_path)).expect("read news file"),
            news_bytes,
            "news bytes unchanged"
        );

        let conn = Connection::open(db_path(&root)).expect("open db");
        let news_files: i64 = conn
            .query_row(
                "SELECT count(*) FROM files WHERE path=?",
                [news_path],
                |row| row.get(0),
            )
            .expect("query news files");
        assert_eq!(news_files, 0, "news path absent from files index");

        let news_chunks: i64 = conn
            .query_row(
                "SELECT count(*) FROM chunks WHERE path=? OR agent='news'",
                [news_path],
                |row| row.get(0),
            )
            .expect("query news chunks");
        assert_eq!(
            news_chunks, 0,
            "search by that path or agent='news' returns no row"
        );

        let activity_rows: i64 = conn
            .query_row(
                "SELECT count(*) FROM chunks WHERE path=?",
                [activity_path],
                |row| row.get(0),
            )
            .expect("query activity chunks");
        assert!(activity_rows >= 1, "activity row still present");

        drop(conn);
        fs::remove_dir_all(root).expect("cleanup unindexed news root");
    }

    #[test]
    fn scan_runs_a_bounded_fts_merge_budget_until_converged() {
        let root = temp_root("bounded-fts-merge");
        let mut conn = open_index(&root).expect("open fragmented index");
        // Seed legacy FTS segments before installing the projection triggers.
        // SQLite batches shadow-table writes differently once triggers exist.
        crate::word_search::clear_schema(&conn).expect("seed the legacy layout");
        seed_fragmented_chunks(&mut conn);
        let before = fts_segment_count(&conn);
        assert!(before > 2, "fragmented bed has multiple FTS segments");
        drop(conn);

        let first = scan_journal(&root, false).expect("first bounded merge scan");
        assert_eq!(first.merge_steps_spent, MERGE_BUDGET);
        let mut conn = open_index(&root).expect("open after first merge scan");
        let after_first = fts_segment_count(&conn);
        assert!(after_first < before, "first scan makes structural progress");

        let tx = conn.transaction().expect("start probe merge transaction");
        let changes_before = tx.total_changes();
        tx.execute(
            "INSERT INTO chunks(chunks, rank) VALUES('merge', ?)",
            [MERGE_STEP],
        )
        .expect("probe merge");
        assert!(
            tx.total_changes() - changes_before >= 2,
            "a merge remains after exhausting the first scan budget"
        );
        tx.rollback().expect("discard probe merge");
        drop(conn);

        let second = scan_journal(&root, false).expect("second bounded merge scan");
        assert_eq!(second.merge_steps_spent, MERGE_BUDGET);
        let conn = open_index(&root).expect("open after second merge scan");
        let after_second = fts_segment_count(&conn);
        assert!(
            after_second < after_first,
            "second scan progresses to the floor"
        );
        drop(conn);

        let third = scan_journal(&root, false).expect("converged merge scan");
        assert!(third.merge_steps_spent < MERGE_BUDGET);
        let conn = open_index(&root).expect("open converged index");
        assert_eq!(fts_segment_count(&conn), after_second);
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup bounded merge root");
    }

    #[test]
    fn merge_failure_is_informational_and_does_not_undo_prior_index_rows() {
        let root = temp_root("merge-failure-isolation");
        write(
            &root,
            "chronicle/20260717/talents/flow.md",
            "# Flow\n\nindexed before merge failure",
        );
        seed_edge_entity(&root, "alice", "Alice");
        seed_edge_entity(&root, "bob", "Bob");
        write(
            &root,
            "facets/work/entities/20260304.jsonl",
            r#"{"name":"Alice","segments":["s1"]}
{"name":"Bob","segments":["s1"]}
"#,
        );
        scan_journal(&root, false).expect("seed indexed rows");

        let mut conn = open_index(&root).expect("open fragmented index");
        seed_fragmented_chunks(&mut conn);
        create_abort_trigger(
            &conn,
            "abort_fts_merge",
            "BEFORE",
            "INSERT",
            "chunks_idx",
            None,
        );
        drop(conn);

        let report = scan_journal(&root, false).expect("merge failure remains nonfatal");
        assert!(report.warnings.iter().any(|warning| {
            warning
                .to_string()
                .contains("correct and merely uncompacted")
        }));
        let conn = Connection::open(db_path(&root)).expect("open after merge failure");
        assert_eq!(
            chunk_content(&conn, "20260717/talents/flow.md"),
            "# Flow\n\nindexed before merge failure"
        );
        assert_eq!(
            chunk_content(&conn, "entity_search:alice"),
            "Alice (Person)"
        );
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM files WHERE path='20260717/talents/flow.md'"
            ),
            1
        );
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM edges WHERE path='facets/work/entities/20260304.jsonl'"
            ),
            1
        );
        drop_trigger(&conn, "abort_fts_merge");
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup merge failure root");
    }

    #[test]
    fn reset_then_full_scan_reindexes_from_empty() {
        let root = temp_root("reset-scan");
        seed_edge_entity(&root, "alice", "Alice Edge");
        seed_edge_entity(&root, "bob", "Bob Edge");
        write(
            &root,
            "chronicle/20260717/talents/flow.md",
            "# Flow\n\nbefore",
        );
        write(
            &root,
            "facets/work/entities/20260304.jsonl",
            r#"{"name":"Alice Edge","segments":["s1"]}
{"name":"Bob Edge","segments":["s1"]}
"#,
        );
        scan_journal(&root, true).expect("initial scan before reset");
        let conn = Connection::open(db_path(&root)).expect("open db before reset");
        assert!(count(&conn, "SELECT count(*) FROM chunks") > 0);
        assert!(count(&conn, "SELECT count(*) FROM edges") > 0);
        drop(conn);

        reset_index(&root).expect("reset index");
        let conn = Connection::open(db_path(&root)).expect("open db after reset");
        assert_eq!(count(&conn, "SELECT count(*) FROM chunks"), 0);
        assert_eq!(count(&conn, "SELECT count(*) FROM edges"), 0);
        drop(conn);

        let report = scan_journal(&root, true).expect("full scan after reset");
        assert_eq!(report.indexed, 2);
        assert_eq!(report.edges_indexed, 1);
        assert_eq!(report.edge_rows_inserted, 1);
        let conn = Connection::open(db_path(&root)).expect("open db after full rescan");
        assert!(count(&conn, "SELECT count(*) FROM chunks") > 0);
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM edges WHERE path='facets/work/entities/20260304.jsonl'"
            ),
            1
        );
        assert_sqlite_and_fts_integrity(&conn);
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup reset root");
    }

    const CHAT_BROWSER_LINE: &str = r#"{"kind":"owner_message","text":"Need a diff","t":"segment_start","title":"Inbox - Gmail","ts":1}
"#;
    const CHAT_REL: &str = "20260804/chat/120000_60/chat.jsonl";
    const SHAPE_SCAN_REL: &str = "20260804/workstation/120000_60/talents/sense.json";

    fn write_chat_segment(root: &Path, sidecar: Option<&str>) {
        write_stream(root, "20260804", "chat", "120000_60");
        write(root, &format!("chronicle/{CHAT_REL}"), CHAT_BROWSER_LINE);
        if let Some(sidecar) = sidecar {
            write(
                root,
                "chronicle/20260804/chat/120000_60/shape.json",
                sidecar,
            );
        }
    }

    fn write_discovered_shape_segment(root: &Path, sidecar: Option<&str>) {
        write_stream(root, "20260804", "workstation", "120000_60");
        write(
            root,
            &format!("chronicle/{SHAPE_SCAN_REL}"),
            CHAT_BROWSER_LINE,
        );
        if let Some(sidecar) = sidecar {
            write(
                root,
                "chronicle/20260804/workstation/120000_60/talents/shape.json",
                sidecar,
            );
        }
    }

    #[test]
    fn scan_journal_uses_written_shape_over_path() {
        let root = temp_root("scan-written-browser");
        write_discovered_shape_segment(&root, Some(r#"{"sense.json":"Browser"}"#));
        let report = scan_journal(&root, true).expect("scan written browser");
        assert_eq!(report.indexed, 1);
        let conn = Connection::open(db_path(&root)).expect("open db");
        assert_eq!(chunk_content(&conn, SHAPE_SCAN_REL), "## Inbox - Gmail");
        let row = chunk_row(&conn, SHAPE_SCAN_REL);
        assert_eq!(row.2, "browser");
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup scan written browser");
    }

    #[test]
    fn rescan_file_uses_written_shape_over_path() {
        let root = temp_root("rescan-written-browser");
        write_chat_segment(&root, Some(r#"{"chat.jsonl":"Browser"}"#));
        assert_eq!(
            rescan_file(&root, Path::new(CHAT_REL)).expect("rescan written browser"),
            RescanFileStatus::Indexed {
                warnings: Vec::new()
            }
        );
        let conn = Connection::open(db_path(&root)).expect("open db");
        assert_eq!(chunk_content(&conn, CHAT_REL), "## Inbox - Gmail");
        let row = chunk_row(&conn, CHAT_REL);
        assert_eq!(row.2, "browser");
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup rescan written browser");
    }

    #[test]
    fn rescan_file_still_declines_unresolvable_paths() {
        let root = temp_root("rescan-decline-unresolvable");
        write(&root, "notes/foo.txt", "unsupported");
        assert_eq!(
            rescan_file(&root, Path::new("notes/foo.txt")).expect("decline unsupported"),
            RescanFileStatus::Declined
        );
        fs::remove_dir_all(root).expect("cleanup decline root");
    }

    #[test]
    fn scan_journal_does_not_index_chat_when_sidecar_is_unusable() {
        for (label, sidecar) in [
            ("array", "[]"),
            ("unknown-spelling", r#"{"sense.json":"Nonsense"}"#),
        ] {
            let root = temp_root(&format!("scan-unusable-{label}"));
            write_discovered_shape_segment(&root, Some(sidecar));
            let report = scan_journal(&root, true).expect("scan unusable sidecar");
            assert_eq!(report.indexed, 0, "{label}");
            assert!(report.skipped >= 1, "{label}");
            let conn = Connection::open(db_path(&root)).expect("open db");
            assert_eq!(
                count(
                    &conn,
                    &format!("SELECT count(*) FROM chunks WHERE path='{SHAPE_SCAN_REL}'")
                ),
                0,
                "{label}"
            );
            assert!(
                !chunk_contents_contain(&conn, "**Owner** Need a diff"),
                "{label}"
            );
            drop(conn);
            fs::remove_dir_all(root).expect("cleanup unusable scan");
        }
    }

    #[test]
    fn per_file_reconcile_matches_rebuild_edges_fingerprint() {
        use crate::merge::fingerprint_edge_rows;

        let root = temp_root("per-file-reconcile");
        seed_edge_entity(&root, "alice", "Alice Edge");
        seed_edge_entity(&root, "bob", "Bob Edge");
        seed_edge_entity(&root, "carol", "Carol Edge");

        // 1. Initial files
        write(
            &root,
            "facets/work/entities/20260304.jsonl",
            r#"{"name":"Alice Edge","segments":["s1"]}
{"name":"Bob Edge","segments":["s1"]}
"#,
        );
        write(
            &root,
            "facets/work/entities/20260305.jsonl",
            r#"{"name":"Bob Edge","segments":["s2"]}
{"name":"Carol Edge","segments":["s2"]}
"#,
        );
        write(
            &root,
            "facets/work/entities/20260306.jsonl",
            r#"{"name":"Alice Edge","segments":["s3"]}
{"name":"Carol Edge","segments":["s3"]}
"#,
        );

        scan_journal(&root, true).expect("initial full scan");

        // 2. Modify one file, remove one file, leave one file unchanged
        // Modify 20260304:
        write(
            &root,
            "facets/work/entities/20260304.jsonl",
            r#"{"name":"Alice Edge","segments":["s1"]}
{"name":"Carol Edge","segments":["s1"]}
"#,
        );
        let conn = open_index(&root).expect("open index");
        conn.execute(
            "UPDATE edge_files SET mtime=0 WHERE path='facets/work/entities/20260304.jsonl'",
            [],
        )
        .expect("invalidate mtime");
        drop(conn);
        // Remove 20260306:
        let _ = fs::remove_file(root.join("facets/work/entities/20260306.jsonl"));

        // Incremental scan using per-file reconcile
        scan_journal(&root, false).expect("incremental scan");
        let fp_incremental = fingerprint_edge_rows(&root).expect("incremental fingerprint");

        // Full rebuild
        rebuild_edges(&root).expect("rebuild edges");
        let fp_rebuild = fingerprint_edge_rows(&root).expect("rebuild fingerprint");

        assert_eq!(fp_incremental, fp_rebuild);
        fs::remove_dir_all(root).expect("cleanup reconcile test root");
    }

    #[test]
    fn scan_journal_reconcile_handles_concurrent_write_without_busy_snapshot() {
        let root = temp_root("concurrent-reconcile");
        seed_edge_entity(&root, "alice", "Alice Edge");
        seed_edge_entity(&root, "bob", "Bob Edge");

        for i in 0..10 {
            write(
                &root,
                &format!("facets/work/entities/202603{i:02}.jsonl"),
                &format!(
                    "{{\"name\":\"Alice Edge\",\"segments\":[\"s{i}\"]}}\n{{\"name\":\"Bob Edge\",\"segments\":[\"s{i}\"]}}\n"
                ),
            );
        }

        scan_journal(&root, true).expect("initial full scan");

        // Now modify multiple files
        for i in 0..10 {
            write(
                &root,
                &format!("facets/work/entities/202603{i:02}.jsonl"),
                &format!("{{\"name\":\"Alice Edge\",\"segments\":[\"s{i}_updated\"]}}\n"),
            );
        }

        let mut conn2 = open_index(&root).expect("open index for concurrent write");
        let write_handle = std::thread::spawn(move || {
            for _ in 0..5 {
                let tx = conn2.transaction_with_behavior(TransactionBehavior::Immediate);
                if let Ok(tx) = tx {
                    let _ = tx.execute(
                        "UPDATE index_build_state SET files_count = files_count + 0 WHERE id=1",
                        [],
                    );
                    let _ = tx.commit();
                }
                std::thread::sleep(std::time::Duration::from_millis(2));
            }
        });

        let res = scan_journal(&root, false);
        write_handle.join().unwrap();
        assert!(
            res.is_ok(),
            "scan_journal must succeed under concurrent writes without SQLITE_BUSY_SNAPSHOT"
        );

        fs::remove_dir_all(root).expect("cleanup concurrent test root");
    }

    #[test]
    fn attempt_saved_publication_outcomes() {
        let root = temp_root("attempt-saved-pub");
        let chronicle_dir = root.join("chronicle/20260101/stream/120000_60/talents");
        fs::create_dir_all(&chronicle_dir).unwrap();

        let note_path = chronicle_dir.join("note.md");
        fs::write(&note_path, "# Notes\nContent").unwrap();

        let sense_path = chronicle_dir.join("sense.json");
        fs::write(&sense_path, "{}").unwrap();

        let facets_path = chronicle_dir.join("facets.json");
        fs::write(&facets_path, "[]").unwrap();

        // 1. Admitted note.md calls closure and returns Indexed with warnings
        let mut called = false;
        let attempt = attempt_saved_publication(&root, &note_path, |_j, _p| {
            called = true;
            Ok(())
        });
        assert!(called);
        assert_eq!(attempt.outcome, SavedPublicationOutcome::Queued);
        assert!(attempt.warnings.is_empty());
        assert_eq!(attempt.path, "20260101/stream/120000_60/talents/note.md");
        assert!(!attempt.path.starts_with("chronicle/"));

        // 2. sense.json is indexed content even though agents never read it,
        // so a saved summary is indexed at publication
        let mut called = false;
        let attempt = attempt_saved_publication(&root, &sense_path, |_j, _p| {
            called = true;
            Ok(())
        });
        assert!(called);
        assert_eq!(attempt.outcome, SavedPublicationOutcome::Queued);
        assert_eq!(attempt.path, "20260101/stream/120000_60/talents/sense.json");
        assert!(!attempt.path.starts_with("chronicle/"));

        // 3. facets.json returns Excluded and does not call closure
        let mut called = false;
        let attempt = attempt_saved_publication(&root, &facets_path, |_j, _p| {
            called = true;
            Ok(())
        });
        assert!(!called);
        assert_eq!(attempt.outcome, SavedPublicationOutcome::Excluded);
        assert_eq!(
            attempt.path,
            "20260101/stream/120000_60/talents/facets.json"
        );
        assert!(!attempt.path.starts_with("chronicle/"));

        // 5. Closure Err returns failed with cause
        let attempt = attempt_saved_publication(&root, &note_path, |_j, _p| {
            Err("sqlite lock error".to_owned())
        });
        assert_eq!(attempt.outcome, SavedPublicationOutcome::Failed);
        assert_eq!(attempt.cause.as_deref(), Some("sqlite lock error"));
        assert_eq!(attempt.path, "20260101/stream/120000_60/talents/note.md");

        fs::remove_dir_all(root).expect("cleanup test root");
    }

    #[test]
    fn a_saved_segment_summary_is_searchable_at_publication() {
        // Before the nightly scan: a summary saved by segment processing is in
        // search as soon as it is published.
        let root = temp_root("summary-at-publication");
        let rel = "chronicle/20260717/default/090000_300/talents/sense.json";
        write(
            &root,
            rel,
            r#"{"content_type":"meeting","activity_summary":"Reviewed the quarterly kestrel launch.","entities":[]}"#,
        );
        let attempt = attempt_saved_publication(&root, &root.join(rel), |journal, path| {
            crate::todo::enqueue_path(journal, path).map_err(|error| error.to_string())
        });
        assert_eq!(attempt.outcome, SavedPublicationOutcome::Queued);
        crate::todo::drain_now(&root).unwrap();
        let conn = Connection::open(db_path(&root)).expect("open db");
        assert!(chunk_contents_contain(&conn, "kestrel"));
        // Searchable by the owner, still not by a connection.
        let eligible: i64 = conn
            .query_row(
                "SELECT eligible FROM chunk_classification WHERE path=?",
                ["20260717/default/090000_300/talents/sense.json"],
                |row| row.get(0),
            )
            .expect("classification row");
        assert_eq!(eligible, 0);
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup summary root");
    }

    fn chunk_contents_contain(conn: &Connection, needle: &str) -> bool {
        conn.prepare("SELECT content FROM chunks")
            .expect("prepare chunk contents")
            .query_map([], |row| row.get::<_, String>(0))
            .expect("query chunk contents")
            .any(|row| row.expect("chunk content row").contains(needle))
    }

    #[test]
    fn index_receipt_fence_refusal_skips_failure_receipt() {
        use std::sync::atomic::{AtomicUsize, Ordering};

        let root = temp_root("index-receipt-fence-refusal");
        open_index(&root).unwrap();
        let calls = AtomicUsize::new(0);
        let error = scan_journal_with_checkpoint(&root, false, &|| {
            calls.fetch_add(1, Ordering::SeqCst);
            Err("stopped".into())
        })
        .unwrap_err();
        assert!(matches!(
            error,
            StoreError::WriterAdmission {
                operation: "scan-journal",
                ..
            }
        ));
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        let conn = open_index(&root).unwrap();
        assert!(crate::generation::read_last_scan(&conn).unwrap().is_none());
    }

    #[test]
    fn index_receipt_fence_failed_scan_skips_replacement() {
        let root = temp_root("index-receipt-fence-replacement");
        open_index(&root).unwrap();
        let parked = root.with_extension("original");
        fs::rename(&root, &parked).unwrap();
        fs::create_dir_all(&root).unwrap();
        open_index(&root).unwrap();
        record_failed_scan(
            &root,
            false,
            &StoreError::Io(std::io::Error::other("later real error")),
            &|| Err("stopped".into()),
        );
        let replacement = open_index(&root).unwrap();
        assert!(
            crate::generation::read_last_scan(&replacement)
                .unwrap()
                .is_none()
        );
        let original = Connection::open(db_path(&parked)).unwrap();
        assert!(
            crate::generation::read_last_scan(&original)
                .unwrap()
                .is_none()
        );
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn index_receipt_fence_cancelled_while_blocked() {
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::sync::{Arc, mpsc};
        use std::thread;

        let root = temp_root("index-receipt-fence-blocked");
        let (opened_tx, opened_rx) = mpsc::channel();
        let proceed = Arc::new(AtomicBool::new(false));
        let started = Arc::new(AtomicBool::new(false));
        let cancel = Arc::new(AtomicBool::new(false));
        let allowed = Arc::new(AtomicBool::new(false));
        let proceed_flag = Arc::clone(&proceed);
        let started_flag = Arc::clone(&started);
        let cancel_flag = Arc::clone(&cancel);
        let allowed_flag = Arc::clone(&allowed);
        let journal = root.clone();
        let worker = thread::spawn(move || {
            let mut conn = open_index(&journal).unwrap();
            opened_tx.send(()).unwrap();
            while !proceed_flag.load(Ordering::Acquire) {
                thread::yield_now();
            }
            started_flag.store(true, Ordering::Release);
            record_scan_receipt(&mut conn, &ScanReport::default(), false, &|| {
                if cancel_flag.load(Ordering::Acquire) {
                    Err("stopped".into())
                } else {
                    allowed_flag.store(true, Ordering::Release);
                    Ok(())
                }
            })
        });
        opened_rx.recv().unwrap();
        let mut holder = Connection::open(db_path(&root)).unwrap();
        let tx = holder
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .unwrap();
        proceed.store(true, Ordering::Release);
        while !started.load(Ordering::Acquire) {
            thread::yield_now();
        }
        for _ in 0..1_000 {
            assert!(
                !allowed.load(Ordering::Acquire),
                "receipt checkpoint ran before its transaction"
            );
            thread::yield_now();
        }
        assert!(!cancel.load(Ordering::Acquire));
        cancel.store(true, Ordering::Release);
        drop(tx);
        let error = worker.join().unwrap().unwrap_err();
        assert!(matches!(
            error,
            StoreError::WriterAdmission {
                operation: "scan-journal",
                ..
            }
        ));
        assert!(!allowed.load(Ordering::Acquire));
        let conn = open_index(&root).unwrap();
        assert!(crate::generation::read_last_scan(&conn).unwrap().is_none());
    }

    const GHOST_EDGE: &str = "ghost/not-on-disk.jsonl";

    fn write_owner_zone(root: &Path) {
        fs::create_dir_all(root.join("config")).unwrap();
        fs::write(
            root.join("config/journal.json"),
            r#"{"identity":{"timezone":"UTC"}}"#,
        )
        .unwrap();
    }

    fn seed_ghost_edge(conn: &Connection) {
        conn.execute(
            "INSERT INTO edges(src, dst, kind, directed, source, path, weight) VALUES ('a', 'b', 'seen', 0, 'screen', ?1, 1)",
            [GHOST_EDGE],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO edge_files(path, mtime) VALUES (?1, 1)",
            [GHOST_EDGE],
        )
        .unwrap();
    }

    fn ghost_edge_count(conn: &Connection) -> i64 {
        conn.query_row(
            "SELECT count(*) FROM edges WHERE path=?1",
            [GHOST_EDGE],
            |row| row.get(0),
        )
        .unwrap()
    }

    /// Keeps a test's write transaction open while its worker blocks on it. Bound
    /// by time, not a count of yields: on a busy machine a count can outlast the
    /// worker's 5 s busy timeout, and the worker then fails on the lock instead of
    /// the refusal the test is checking.
    #[cfg(feature = "full-tests")]
    fn hold_the_writer_while_blocked(still_blocked: impl Fn()) {
        let until = std::time::Instant::now() + std::time::Duration::from_millis(200);
        while std::time::Instant::now() < until {
            still_blocked();
            std::thread::yield_now();
        }
    }

    #[cfg(feature = "full-tests")]
    fn assert_scan_journal_refusal(error: &StoreError) {
        assert!(matches!(
            error,
            StoreError::WriterAdmission {
                operation: "scan-journal",
                ..
            }
        ));
    }

    #[test]
    fn an_index_holding_legacy_schedule_plans_drops_them_on_one_ordinary_scan() {
        let root = temp_root("legacy-event-plans");
        let rel = "facets/work/events/20290101.jsonl";
        let pinned = |root: &Path| {
            fs::File::options()
                .write(true)
                .open(root.join(rel))
                .expect("open events")
                .set_modified(UNIX_EPOCH + std::time::Duration::from_secs(1_700_000_000))
                .expect("pin mtime");
        };
        let rows = |agent: &str| {
            format!(
                concat!(
                    "{{\"title\":\"Q-Day\",\"type\":\"deadline\",\"agent\":\"{}\",\"occurred\":false}}\n",
                    "{{\"title\":\"Launch\",\"type\":\"milestone\",\"agent\":\"timeline\",\"occurred\":false}}\n",
                    "{{\"title\":\"Standup\",\"type\":\"meeting\",\"agent\":\"schedule\",\"occurred\":true}}\n",
                ),
                agent
            )
        };
        let contents = |root: &Path| {
            let conn = Connection::open(db_path(root)).expect("open index");
            let mut statement = conn
                .prepare("SELECT content FROM chunks WHERE path=? ORDER BY idx")
                .expect("prepare");
            statement
                .query_map([rel], |row| row.get::<_, String>(0))
                .expect("query")
                .collect::<Result<Vec<_>, _>>()
                .expect("contents")
        };

        // Model an index written before these plans stopped being indexed: it
        // holds the plan's entry, and the same file now names the old writer.
        write(&root, rel, &rows("timeline"));
        pinned(&root);
        scan_journal(&root, false).expect("first scan");
        assert_eq!(contents(&root).len(), 3);
        let source = rows("schedule");
        write(&root, rel, &source);
        pinned(&root);
        let mtime = file_mtime_secs(&root.join(rel)).expect("mtime");
        let conn = Connection::open(db_path(&root)).expect("open index");
        conn.execute(
            "DELETE FROM index_meta WHERE key=?",
            [RETIRED_EVENT_PLANS_META],
        )
        .expect("clear mark");
        drop(conn);

        let report = scan_journal(&root, false).expect("upgrade scan");
        assert!(report.failures.is_empty(), "{report:?}");
        let kept = contents(&root);
        assert_eq!(kept.len(), 2, "{kept:?}");
        assert!(
            kept[0].contains("### Planned Milestone: Launch"),
            "{kept:?}"
        );
        assert!(kept[1].contains("### Meeting: Standup"), "{kept:?}");
        assert!(!kept.iter().any(|content| content.contains("Q-Day")));
        // The source is only read.
        assert_eq!(fs::read_to_string(root.join(rel)).expect("read"), source);
        assert_eq!(file_mtime_secs(&root.join(rel)).expect("mtime"), mtime);

        // Once: the next scan has nothing to do for the file.
        let again = scan_journal(&root, false).expect("next scan");
        assert_eq!(again.indexed, 0, "{again:?}");
        assert_eq!(contents(&root), kept);
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[test]
    fn legacy_plan_edge_upgrade_retries_unchanged_files_and_preserves_history() {
        let root = temp_root("legacy-plan-upgrade");
        write_owner_zone(&root);
        seed_edge_entity(&root, "alice", "Alice Edge");
        seed_edge_entity(&root, "bob", "Bob Edge");
        let legacy = "facets/work/events/20260416.jsonl";
        let source = concat!(
            "{\"title\":\"planned\",\"agent\":\"schedule\",\"occurred\":false,\"participants\":[\"Alice Edge\",\"Bob Edge\"]}\n",
            "{\"title\":\"history\",\"agent\":\"timeline\",\"occurred\":false,\"participants\":[\"Alice Edge\",\"Bob Edge\"]}\n"
        );
        write(&root, legacy, source);
        let activity = "facets/work/activities/20260416.jsonl";
        let activity_source = "{\"id\":\"meeting\",\"activity\":\"review\",\"participation\":[{\"entity_id\":\"alice\",\"role\":\"attendee\"},{\"entity_id\":\"bob\",\"role\":\"attendee\"}]}\n";
        write(&root, activity, activity_source);
        let mut conn = open_index(&root).unwrap();
        let initial = reconcile_edges(&mut conn, &root, false, &|| Ok(())).unwrap();
        assert!(initial.failures.is_empty());
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM edges WHERE source='participation'"
            ),
            1
        );
        let mtime = file_mtime_secs(&root.join(legacy)).unwrap();
        // Model an index built before plans were excluded from legacy events.
        conn.execute("DELETE FROM edges WHERE path=?", [legacy])
            .unwrap();
        for label in ["planned", "history"] {
            conn.execute(
                "INSERT INTO edges(src, dst, kind, directed, source, path, label, anchor, weight) VALUES ('alice', 'bob', 'attended-with', 0, 'event-legacy', ?, ?, '', 1)",
                params![legacy, label],
            ).unwrap();
        }
        conn.execute(
            "REPLACE INTO edge_files(path, mtime) VALUES (?, 1)",
            [RETIRED_PLAN_EDGES_PATH],
        )
        .unwrap();
        let activity_edges = edge_rows(&conn)
            .into_iter()
            .filter(|row| row.4 == activity)
            .collect::<Vec<_>>();
        conn.execute_batch(
            "CREATE TRIGGER reject_legacy_edge BEFORE INSERT ON edges
             WHEN NEW.source='event-legacy'
             BEGIN SELECT RAISE(FAIL, 'legacy edge write refused'); END;",
        )
        .unwrap();

        let failed = reconcile_edges(&mut conn, &root, false, &|| Ok(())).unwrap();
        assert_eq!(failed.failures.len(), 1);
        assert_eq!(failed.failures[0].path.as_deref(), Some(legacy));
        assert!(
            failed
                .warnings
                .iter()
                .any(|warning| warning.to_string().contains("legacy edge write refused"))
        );
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM edges WHERE source='event-legacy'"
            ),
            2
        );
        let marker = |conn: &Connection| {
            conn.query_row(
                "SELECT mtime FROM edge_files WHERE path=?",
                [RETIRED_PLAN_EDGES_PATH],
                |row| row.get::<_, i64>(0),
            )
            .unwrap()
        };
        assert_eq!(marker(&conn), 1);
        assert_eq!(edge_file_mtimes(&conn).unwrap()[legacy], mtime);
        conn.execute_batch("DROP TRIGGER reject_legacy_edge")
            .unwrap();

        // Removing the failure changes neither source bytes nor source mtime.
        let upgraded = reconcile_edges(&mut conn, &root, false, &|| Ok(())).unwrap();
        assert!(upgraded.failures.is_empty());
        assert_eq!(upgraded.indexed, 1);
        assert_eq!(
            count(&conn, "SELECT count(*) FROM edges WHERE label='planned'"),
            0
        );
        assert_eq!(
            count(&conn, "SELECT count(*) FROM edges WHERE label='history'"),
            1
        );
        assert!(marker(&conn) >= 2);
        assert_eq!(
            edge_rows(&conn)
                .into_iter()
                .filter(|row| row.4 == activity)
                .collect::<Vec<_>>(),
            activity_edges
        );
        assert_eq!(fs::read_to_string(root.join(legacy)).unwrap(), source);
        assert_eq!(file_mtime_secs(&root.join(legacy)).unwrap(), mtime);
        assert_eq!(
            fs::read_to_string(root.join(activity)).unwrap(),
            activity_source
        );
        let repeated = reconcile_edges(&mut conn, &root, false, &|| Ok(())).unwrap();
        assert!(repeated.failures.is_empty());
        assert_eq!(repeated.indexed, 0);
        assert_eq!(repeated.removed, 0);
        drop(conn);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn edge_owner_removes_a_file_that_is_gone() {
        let root = temp_root("edge-owner-removes");
        write_owner_zone(&root);
        let mut conn = open_index(&root).unwrap();
        seed_ghost_edge(&conn);
        let report = reconcile_edges(&mut conn, &root, true, &|| Ok(())).unwrap();
        assert!(report.removed >= 1);
        assert_eq!(ghost_edge_count(&conn), 0);
    }

    fn whole_chunk_scans(root: &Path, log: &[String]) -> Vec<String> {
        let conn = Connection::open(db_path(root)).expect("open index");
        crate::db::statement_log::whole_reads(&conn, log, &[])
    }

    #[test]
    fn indexing_a_file_after_the_migration_finished_does_not_read_all_of_chunks() {
        let root = temp_root("per-file-no-chunk-scan");
        for (rel, text) in [
            (
                "chronicle/20260717/talents/note.md",
                "# Note\n\nfirst words",
            ),
            (
                "facets/work/activities/20260717.jsonl",
                "{\"id\":\"a\",\"activity\":\"coding\",\"description\":\"words\"}\n",
            ),
        ] {
            write(&root, rel, text);
        }
        scan_journal(&root, true).expect("scan");
        let conn = open_index(&root).expect("open index");
        assert!(
            read_segment_aggregate_migration(&conn)
                .expect("read migration")
                .expect("migration state")
                .completed
        );
        drop(conn);

        for rel in [
            "20260717/talents/note.md",
            "facets/work/activities/20260717.jsonl",
        ] {
            let (status, log) = crate::db::statement_log::capture(|| {
                rescan_file(&root, Path::new(rel)).expect("rescan file")
            });
            assert!(matches!(status, RescanFileStatus::Indexed { .. }), "{rel}");
            assert_eq!(
                whole_chunk_scans(&root, &log),
                Vec::<String>::new(),
                "{rel}"
            );
        }

        // The instrument sees the statement it is here to keep off this path.
        let (_, log) = crate::db::statement_log::capture(|| {
            let mut conn = open_index(&root).expect("open index");
            migrate_segment_aggregates(&mut conn, &root, &|| Ok(())).expect("migrate")
        });
        assert_eq!(
            whole_chunk_scans(&root, &log),
            vec!["SELECT EXISTS(SELECT 1 FROM chunks WHERE agent='segment')".to_owned()]
        );
    }

    #[test]
    fn legacy_rows_after_a_finished_migration_wait_for_the_scan_and_then_clear() {
        let root = temp_root("finished-migration-rearm");
        let segment = "20260717/default/101500_300";
        let child = "20260717/default/101500_300/talents/audio.md";
        let unrelated = "20260717/talents/unrelated.md";
        write(
            &root,
            &format!("chronicle/{child}"),
            "# Audio\n\nkept words",
        );
        write(&root, &format!("chronicle/{unrelated}"), "# Other\n\nwords");
        scan_journal(&root, true).expect("scan");
        let legacy = "SELECT count(*) FROM chunks WHERE agent='segment'";
        let conn = open_index(&root).expect("open index");
        seed_legacy_segment_aggregate(&conn, segment);
        drop(conn);

        rescan_file(&root, Path::new(unrelated)).expect("rescan file");
        let conn = open_index(&root).expect("open index");
        assert_eq!(count(&conn, legacy), 1);
        drop(conn);

        scan_journal(&root, false).expect("scan re-arms");
        let conn = open_index(&root).expect("open index");
        assert_eq!(count(&conn, legacy), 0);
        assert!(chunk_content(&conn, child).contains("kept words"));
        assert!(
            read_segment_aggregate_migration(&conn)
                .expect("read migration")
                .expect("migration state")
                .completed
        );
    }

    #[test]
    fn a_rearmed_migration_that_blocks_stays_visible_to_the_per_file_path() {
        let root = temp_root("rearm-blocked");
        let mut conn = open_index(&root).expect("open index");
        write_segment_aggregate_migration(&conn, "", true).expect("mark finished");
        // Talent discovery refuses a path outside the journal, so this segment blocks.
        seed_legacy_segment_aggregate(&conn, "../outside");

        let warnings = migrate_segment_aggregates(&mut conn, &root, &|| Ok(())).expect("migrate");

        assert!(
            warnings
                .iter()
                .any(|warning| warning.to_string().contains("retained")),
            "{warnings:?}"
        );
        assert!(
            !read_segment_aggregate_migration(&conn)
                .expect("read migration")
                .expect("migration state")
                .completed
        );
    }

    #[test]
    fn aggregate_owner_marks_migration_complete() {
        let root = temp_root("aggregate-owner-complete");
        let mut conn = open_index(&root).unwrap();
        assert!(read_segment_aggregate_migration(&conn).unwrap().is_none());
        migrate_segment_aggregates(&mut conn, &root, &|| Ok(())).unwrap();
        let state = read_segment_aggregate_migration(&conn).unwrap().unwrap();
        assert!(state.completed);
        assert!(state.cursor.is_empty());
    }

    #[test]
    fn path_lookup_owner_seeds_readiness() {
        let root = temp_root("path-lookup-owner");
        let mut conn = open_index(&root).unwrap();
        conn.execute("DELETE FROM chunk_source_readiness", [])
            .unwrap();
        assert!(!chunk_path_lookup_ready(&conn).unwrap());
        crate::chunk_sources::seed_path_lookup(&mut conn, &|| Ok(())).unwrap();
        assert!(chunk_path_lookup_ready(&conn).unwrap());
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn edge_removal_refusal_while_the_commit_is_blocked_leaves_the_row() {
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::sync::{Arc, mpsc};
        use std::thread;

        let root = temp_root("edge-removal-blocked");
        write_owner_zone(&root);
        {
            let conn = open_index(&root).unwrap();
            seed_ghost_edge(&conn);
        }
        let (opened_tx, opened_rx) = mpsc::channel();
        let proceed = Arc::new(AtomicBool::new(false));
        let cancel = Arc::new(AtomicBool::new(false));
        let allowed = Arc::new(AtomicBool::new(false));
        let proceed_flag = Arc::clone(&proceed);
        let cancel_flag = Arc::clone(&cancel);
        let allowed_flag = Arc::clone(&allowed);
        let journal = root.clone();
        let worker = thread::spawn(move || {
            let mut conn = open_index(&journal).unwrap();
            opened_tx.send(()).unwrap();
            while !proceed_flag.load(Ordering::Acquire) {
                thread::yield_now();
            }
            reconcile_edges(&mut conn, &journal, true, &|| {
                if cancel_flag.load(Ordering::Acquire) {
                    Err("stopped".into())
                } else {
                    allowed_flag.store(true, Ordering::Release);
                    Ok(())
                }
            })
        });
        opened_rx.recv().unwrap();
        let mut holder = Connection::open(db_path(&root)).unwrap();
        let tx = holder
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .unwrap();
        proceed.store(true, Ordering::Release);
        hold_the_writer_while_blocked(|| {
            assert!(
                !allowed.load(Ordering::Acquire),
                "edge checkpoint ran before its transaction"
            );
        });
        cancel.store(true, Ordering::Release);
        drop(tx);
        let error = worker.join().unwrap().unwrap_err();
        assert_scan_journal_refusal(&error);
        let conn = open_index(&root).unwrap();
        assert_eq!(ghost_edge_count(&conn), 1);
        assert!(crate::generation::read_last_scan(&conn).unwrap().is_none());
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn aggregate_cursor_refusal_while_blocked_leaves_the_cursor() {
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::sync::{Arc, mpsc};
        use std::thread;

        let root = temp_root("aggregate-cursor-blocked");
        {
            let conn = open_index(&root).unwrap();
            conn.execute(
                "INSERT INTO chunks(content, path, day, facet, agent, stream, idx, time_bucket) VALUES ('legacy segment', 'chronicle/20260808/main/120000_300', '20260808', '', 'segment', 'main', 0, '')",
                [],
            )
            .unwrap();
            write_segment_aggregate_migration(&conn, "zzz", false).unwrap();
        }
        let (opened_tx, opened_rx) = mpsc::channel();
        let proceed = Arc::new(AtomicBool::new(false));
        let cancel = Arc::new(AtomicBool::new(false));
        let allowed = Arc::new(AtomicBool::new(false));
        let proceed_flag = Arc::clone(&proceed);
        let cancel_flag = Arc::clone(&cancel);
        let allowed_flag = Arc::clone(&allowed);
        let journal = root.clone();
        let worker = thread::spawn(move || {
            let mut conn = open_index(&journal).unwrap();
            opened_tx.send(()).unwrap();
            while !proceed_flag.load(Ordering::Acquire) {
                thread::yield_now();
            }
            migrate_segment_aggregates(&mut conn, &journal, &|| {
                if cancel_flag.load(Ordering::Acquire) {
                    Err("stopped".into())
                } else {
                    allowed_flag.store(true, Ordering::Release);
                    Ok(())
                }
            })
        });
        opened_rx.recv().unwrap();
        let mut holder = Connection::open(db_path(&root)).unwrap();
        let tx = holder
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .unwrap();
        proceed.store(true, Ordering::Release);
        hold_the_writer_while_blocked(|| assert!(!allowed.load(Ordering::Acquire)));
        cancel.store(true, Ordering::Release);
        drop(tx);
        let error = worker.join().unwrap().unwrap_err();
        assert_scan_journal_refusal(&error);
        let conn = open_index(&root).unwrap();
        let state = read_segment_aggregate_migration(&conn).unwrap().unwrap();
        assert_eq!(state.cursor, "zzz");
        assert!(!state.completed);
        assert!(crate::generation::read_last_scan(&conn).unwrap().is_none());
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn path_lookup_seed_refusal_while_blocked_leaves_readiness_unset() {
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::sync::{Arc, mpsc};
        use std::thread;

        let root = temp_root("path-seed-blocked");
        open_index(&root).unwrap();
        let (opened_tx, opened_rx) = mpsc::channel();
        let proceed = Arc::new(AtomicBool::new(false));
        let cancel = Arc::new(AtomicBool::new(false));
        let allowed = Arc::new(AtomicBool::new(false));
        let proceed_flag = Arc::clone(&proceed);
        let cancel_flag = Arc::clone(&cancel);
        let allowed_flag = Arc::clone(&allowed);
        let journal = root.clone();
        let worker = thread::spawn(move || {
            let mut conn = open_index(&journal).unwrap();
            opened_tx.send(()).unwrap();
            while !proceed_flag.load(Ordering::Acquire) {
                thread::yield_now();
            }
            crate::chunk_sources::seed_path_lookup(&mut conn, &|| {
                if cancel_flag.load(Ordering::Acquire) {
                    Err("stopped".into())
                } else {
                    allowed_flag.store(true, Ordering::Release);
                    Ok(())
                }
            })
        });
        opened_rx.recv().unwrap();
        {
            let conn = Connection::open(db_path(&root)).unwrap();
            conn.execute("DELETE FROM chunk_source_readiness", [])
                .unwrap();
        }
        let mut holder = Connection::open(db_path(&root)).unwrap();
        let tx = holder
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .unwrap();
        proceed.store(true, Ordering::Release);
        hold_the_writer_while_blocked(|| assert!(!allowed.load(Ordering::Acquire)));
        cancel.store(true, Ordering::Release);
        drop(tx);
        let error = worker.join().unwrap().unwrap_err();
        assert_scan_journal_refusal(&error);
        let conn = open_index(&root).unwrap();
        assert!(!chunk_path_lookup_ready(&conn).unwrap());
        assert!(crate::generation::read_last_scan(&conn).unwrap().is_none());
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn edge_removal_refusal_after_root_replacement_writes_neither_root() {
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::sync::{Arc, mpsc};
        use std::thread;

        let parent = temp_root("edge-root-replacement");
        fs::create_dir_all(&parent).unwrap();
        let journal = parent.join("journal");
        fs::create_dir_all(&journal).unwrap();
        write_owner_zone(&journal);
        {
            let conn = open_index(&journal).unwrap();
            seed_ghost_edge(&conn);
        }
        let bound = solstone_core_journal_io::JournalRoot::open(&journal).unwrap();
        let (opened_tx, opened_rx) = mpsc::channel();
        let proceed = Arc::new(AtomicBool::new(false));
        let called = Arc::new(AtomicBool::new(false));
        let proceed_flag = Arc::clone(&proceed);
        let called_flag = Arc::clone(&called);
        let journal_for_worker = journal.clone();
        let worker = thread::spawn(move || {
            let mut conn = open_index(&journal_for_worker).unwrap();
            opened_tx.send(()).unwrap();
            while !proceed_flag.load(Ordering::Acquire) {
                thread::yield_now();
            }
            reconcile_edges(&mut conn, &journal_for_worker, true, &|| {
                called_flag.store(true, Ordering::Release);
                bound
                    .revalidate_canonical_binding()
                    .map_err(|error| error.to_string())
            })
        });
        opened_rx.recv().unwrap();
        let mut holder = Connection::open(db_path(&journal)).unwrap();
        let tx = holder
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .unwrap();
        proceed.store(true, Ordering::Release);
        hold_the_writer_while_blocked(|| assert!(!called.load(Ordering::Acquire)));
        let parked = parent.join("parked");
        match fs::rename(&journal, &parked) {
            Ok(()) => {}
            // Windows refuses to rename a root while the index is open inside it,
            // so the replacement cannot begin and the removal commits to the only
            // root.
            Err(error) if cfg!(windows) && error.kind() == std::io::ErrorKind::PermissionDenied => {
                drop(tx);
                worker
                    .join()
                    .unwrap()
                    .expect("the removal still names the only root");
                assert!(!parked.exists());
                assert_eq!(ghost_edge_count(&holder), 0);
                return;
            }
            Err(error) => panic!("stage the replacement: {error}"),
        }
        fs::create_dir(&journal).unwrap();
        drop(tx);
        let error = worker.join().unwrap().unwrap_err();
        assert_scan_journal_refusal(&error);
        let parked_conn = Connection::open(db_path(&parked)).unwrap();
        assert_eq!(ghost_edge_count(&parked_conn), 1);
        assert!(
            crate::generation::read_last_scan(&parked_conn)
                .unwrap()
                .is_none()
        );
        assert!(!db_path(&journal).exists());
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn edge_removal_deadline_while_the_commit_is_blocked_leaves_the_row() {
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::sync::{Arc, mpsc};
        use std::thread;
        use std::time::{Duration, Instant};

        let root = temp_root("edge-removal-deadline");
        write_owner_zone(&root);
        {
            let conn = open_index(&root).unwrap();
            seed_ghost_edge(&conn);
        }
        let (opened_tx, opened_rx) = mpsc::channel();
        let proceed = Arc::new(AtomicBool::new(false));
        let allowed = Arc::new(AtomicBool::new(false));
        let proceed_flag = Arc::clone(&proceed);
        let allowed_flag = Arc::clone(&allowed);
        let deadline = Instant::now() + Duration::from_millis(80);
        let journal = root.clone();
        let worker = thread::spawn(move || {
            let mut conn = open_index(&journal).unwrap();
            opened_tx.send(()).unwrap();
            while !proceed_flag.load(Ordering::Acquire) {
                thread::yield_now();
            }
            reconcile_edges(&mut conn, &journal, true, &|| {
                if Instant::now() >= deadline {
                    Err("deadline".into())
                } else {
                    allowed_flag.store(true, Ordering::Release);
                    Ok(())
                }
            })
        });
        opened_rx.recv().unwrap();
        let mut holder = Connection::open(db_path(&root)).unwrap();
        let tx = holder
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .unwrap();
        proceed.store(true, Ordering::Release);
        while Instant::now() < deadline {
            assert!(!allowed.load(Ordering::Acquire));
            thread::yield_now();
        }
        drop(tx);
        let error = worker.join().unwrap().unwrap_err();
        assert_scan_journal_refusal(&error);
        let conn = open_index(&root).unwrap();
        assert_eq!(ghost_edge_count(&conn), 1);
        assert!(crate::generation::read_last_scan(&conn).unwrap().is_none());
    }

    #[test]
    fn screen_text_pin_matches_release_bytes_without_a_file_and_stale_category_is_not_current() {
        use solstone_core_format::content::{AdmittedCategory, ScopeBasis};

        let root = temp_root("screen-text-pin-matches");
        let conn = open_index(&root).expect("open index");

        let rel = "20260914/default/090000_300/talents/screen_text.md";
        let visible_bytes = b"visible";
        let visible_sha256 = hex_encode(&digest_bytes(visible_bytes));
        conn.execute(
            "INSERT INTO screen_text_source(path, sha256, bytes, indexed_ms) VALUES (?1, ?2, ?3, 1000)",
            params![rel, visible_sha256, visible_bytes.len() as i64],
        )
        .unwrap();

        assert!(
            screen_text_pinned_bytes_match(&conn, rel, visible_bytes, &visible_sha256).unwrap()
        );
        assert!(!screen_text_pinned_bytes_match(&conn, rel, b"other", &visible_sha256).unwrap());

        assert_eq!(screen_text_current_digest(&conn, &root, rel).unwrap(), None);

        let file_path = root.join("chronicle").join(rel);
        std::fs::create_dir_all(file_path.parent().unwrap()).unwrap();
        std::fs::write(&file_path, visible_bytes).unwrap();

        replace_chunk_classification(
            &conn,
            &ChunkClassification {
                path: rel.to_string(),
                category: Some(crate::classification::category_name(
                    AdmittedCategory::Transcripts,
                )),
                basis: Some(crate::classification::basis_name(
                    ScopeBasis::SegmentAssigned,
                )),
                eligible: true,
                unclassified: false,
                facet_ids: Vec::new(),
            },
        )
        .unwrap();

        assert!(!screen_text_file_current(&conn, &root, rel).unwrap());

        replace_chunk_classification(
            &conn,
            &ChunkClassification {
                path: rel.to_string(),
                category: Some(crate::classification::category_name(
                    AdmittedCategory::ScreenText,
                )),
                basis: Some(crate::classification::basis_name(
                    ScopeBasis::SegmentAssigned,
                )),
                eligible: true,
                unclassified: false,
                facet_ids: Vec::new(),
            },
        )
        .unwrap();

        assert!(screen_text_file_current(&conn, &root, rel).unwrap());

        drop(conn);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The stored category of a screen record and whether a connection can be
    /// given it.
    fn screen_text_access(root: &Path, rel: &str) -> (Option<String>, bool) {
        Connection::open(db_path(root))
            .unwrap()
            .query_row(
                "SELECT category, eligible FROM chunk_classification WHERE path=?",
                [rel],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap()
    }

    #[test]
    fn a_screen_record_with_no_settled_facet_stays_restricted_and_stops_no_scan() {
        const WORK: &str = "00000000-0000-4000-8000-000000000001";
        const HOME: &str = "00000000-0000-4000-8000-000000000002";
        let rel = "20260914/default/090000_300/talents/screen_text.md";
        let control = "20260915/default/090000_300/talents/screen_text.md";
        for case in ["duplicate", "unreadable"] {
            let root = temp_root(&format!("screen-text-withheld-{case}"));
            let declare = |name: &str, id: &str| {
                write(
                    &root,
                    &format!("facets/{name}/facet.json"),
                    &serde_json::json!({"id": id, "title": name}).to_string(),
                );
            };
            if case == "duplicate" {
                declare("work", WORK);
                declare("home", WORK);
            } else {
                // A folder in its place can't be read as a file on any system.
                fs::create_dir_all(root.join("facets/work/facet.json")).unwrap();
            }
            write(&root, &format!("chronicle/{rel}"), "visible words");
            write(
                &root,
                "chronicle/20260914/default/090000_300/talents/facets.json",
                r#"[{"facet":"work"}]"#,
            );
            write(&root, &format!("chronicle/{control}"), "control words");

            for (pass, full) in [true, true, false, false].into_iter().enumerate() {
                let report = scan_journal(&root, full)
                    .unwrap_or_else(|error| panic!("{case} pass {pass}: {error}"));
                assert_eq!(
                    screen_text_access(&root, rel),
                    (None, false),
                    "{case} {pass}"
                );
                assert_eq!(
                    screen_text_access(&root, control),
                    (Some("screen_text".to_owned()), true),
                    "{case} {pass}"
                );
                // The control is indexed once. The other is tried every time.
                assert_eq!(
                    report.indexed,
                    if pass == 0 { 2 } else { 1 },
                    "{case} {pass}"
                );
            }

            if case == "duplicate" {
                declare("home", HOME);
            } else {
                fs::remove_dir(root.join("facets/work/facet.json")).unwrap();
                declare("work", WORK);
            }
            scan_journal(&root, false).unwrap();
            assert_eq!(
                screen_text_access(&root, rel),
                (Some("screen_text".to_owned()), true),
                "{case}"
            );
            assert_eq!(scan_journal(&root, false).unwrap().indexed, 0, "{case}");
            fs::remove_dir_all(root).unwrap();
        }
    }

    #[test]
    fn a_classification_that_cant_be_read_still_fails_the_screen_text_check() {
        let root = temp_root("screen-text-classification-error");
        let rel = "20260914/default/090000_300/talents/screen_text.md";
        write(&root, &format!("chronicle/{rel}"), "visible words");
        scan_journal(&root, true).unwrap();
        let conn = Connection::open(db_path(&root)).unwrap();
        assert!(screen_text_file_current(&conn, &root, rel).unwrap());
        conn.execute_batch(
            "DROP TABLE chunk_classification; CREATE TABLE chunk_classification(path TEXT);",
        )
        .unwrap();
        assert!(screen_text_file_current(&conn, &root, rel).is_err());
        drop(conn);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn scan_journal_reindexes_mtime_preserved_size_change_on_incremental_scan() {
        let root =
            std::env::temp_dir().join(format!("solstone-scan-size-drift-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let seg = root.join("chronicle/20261119/talk/193000_720");
        std::fs::create_dir_all(&seg).unwrap();
        let audio = seg.join("audio.jsonl");
        std::fs::write(
            &audio,
            "{\"raw\":\"audio.flac\"}\n{\"start\":\"19:30:05\",\"speaker\":1,\"text\":\"short line\"}\n",
        )
        .unwrap();

        let first = scan_journal(&root, true).expect("initial scan");
        assert_eq!(first.indexed, 1);

        // Rewrite with different length while preserving exact mtime.
        let modified = std::fs::metadata(&audio).unwrap().modified().unwrap();
        std::fs::write(
            &audio,
            "{\"raw\":\"audio.flac\"}\n{\"start\":\"19:30:05\",\"speaker\":1,\"text\":\"much longer updated line\"}\n",
        )
        .unwrap();
        std::fs::File::options()
            .write(true)
            .open(&audio)
            .unwrap()
            .set_modified(modified)
            .unwrap();

        let second = scan_journal(&root, false).expect("incremental scan detects size change");
        assert_eq!(second.indexed, 1);

        let conn = open_index(&root).unwrap();
        let content: String = conn
            .query_row(
                "SELECT content FROM chunks WHERE path='20261119/talk/193000_720/audio.jsonl'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert!(content.contains("much longer updated line"), "{content}");

        let third = scan_journal(&root, false).expect("clean incremental scan");
        assert_eq!(third.indexed, 0);

        drop(conn);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn scan_journal_full_reindexes_same_size_mtime_preserved_audio_drift_and_skips_clean_audio() {
        let root = std::env::temp_dir().join(format!(
            "solstone-scan-audio-full-drift-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        let seg_a = root.join("chronicle/20261119/talk/193000_720");
        let seg_b = root.join("chronicle/20261119/talk/203000_720");
        std::fs::create_dir_all(&seg_a).unwrap();
        std::fs::create_dir_all(&seg_b).unwrap();
        let audio_a = seg_a.join("audio.jsonl");
        let audio_b = seg_b.join("audio.jsonl");
        std::fs::write(
            &audio_a,
            "{\"raw\":\"audio.flac\"}\n{\"start\":\"19:30:20\",\"speaker\":1,\"text\":\"twenty pounds before noon\"}\n",
        )
        .unwrap();
        std::fs::write(
            &audio_b,
            "{\"raw\":\"audio.flac\"}\n{\"start\":\"20:30:20\",\"speaker\":1,\"text\":\"unchanged audio file\"}\n",
        )
        .unwrap();

        let first = scan_journal(&root, true).expect("initial full scan");
        assert_eq!(first.indexed, 2);

        // Simulate legacy DB with NULL size and an mtime-preserved, same-byte-length clock rewrite on seg_a.
        {
            let conn = open_index(&root).unwrap();
            conn.execute("UPDATE files SET size = NULL", []).unwrap();
        }
        let modified_a = std::fs::metadata(&audio_a).unwrap().modified().unwrap();
        std::fs::write(
            &audio_a,
            "{\"raw\":\"audio.flac\"}\n{\"start\":\"19:30:52\",\"speaker\":1,\"text\":\"twenty pounds before noon\"}\n",
        )
        .unwrap();
        std::fs::File::options()
            .write(true)
            .open(&audio_a)
            .unwrap()
            .set_modified(modified_a)
            .unwrap();

        let full_rescan = scan_journal(&root, true).expect("full rescan repairs drifted audio");
        assert_eq!(full_rescan.indexed, 1);

        let conn = open_index(&root).unwrap();
        let content_a: String = conn
            .query_row(
                "SELECT content FROM chunks WHERE path='20261119/talk/193000_720/audio.jsonl'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert!(content_a.contains("[19:30:52]"), "{content_a}");
        drop(conn);

        // A second full rescan skips both clean files.
        let clean_full = scan_journal(&root, true).expect("second full rescan");
        assert_eq!(clean_full.indexed, 0);

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn retire_speaker_mentions_purges_once_and_preserves_other_edges() {
        let root = temp_root("retire-speaker-mentions");
        let mut conn = open_index(&root).expect("open index");
        conn.execute(
            "INSERT INTO edges(src, dst, kind, directed, source, path, weight) VALUES \
             ('alice', 'just', 'mentioned', 1, 'mention', '20260430/default/120000_300/talents/speaker_labels.json', 4), \
             ('alice', 'bob', 'spoke-with', 0, 'speaker', '20260430/default/120000_300/talents/speaker_labels.json', 1), \
             ('alice', 'bob', 'messaged-with', 0, 'messaging', '20260430/default/120000_300/screen.jsonl', 2), \
             ('alice', 'carol', 'mentioned', 1, 'other-source', 'facets/work/activities/20260430.jsonl', 1)",
            [],
        )
        .expect("seed edges");
        // Seed speaker-tiers so only the new mention-retirement migration fires.
        conn.execute(
            "REPLACE INTO edge_files(path, mtime) VALUES ('edges:speaker-tiers', 1)",
            [],
        )
        .expect("seed speaker-tiers marker");

        let mut resolver = EdgeResolver::new(&root);
        crate::edge_refresh::invalidate_edges(&mut conn, &root, &mut resolver, &|| Ok(()))
            .expect("first invalidation");

        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM edges WHERE kind = 'mentioned' AND source = 'mention'"
            ),
            0
        );
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM edges WHERE kind = 'spoke-with'"
            ),
            1
        );
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM edges WHERE kind = 'messaged-with'"
            ),
            1
        );
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM edges WHERE kind = 'mentioned' AND source = 'other-source'"
            ),
            1
        );
        assert_eq!(
            edge_file_mtime(&conn, "edges:retire-speaker-mentions"),
            Some(1)
        );

        // Prove the purge is marker-gated rather than an unconditional delete.
        conn.execute(
            "INSERT INTO edges(src, dst, kind, directed, source, path, weight) VALUES \
             ('alice', 'probe', 'mentioned', 1, 'mention', '20260430/default/120000_300/talents/speaker_labels.json', 1)",
            [],
        )
        .expect("re-seed probe mention row");
        let mut resolver = EdgeResolver::new(&root);
        crate::edge_refresh::invalidate_edges(&mut conn, &root, &mut resolver, &|| Ok(()))
            .expect("second invalidation");
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM edges WHERE kind = 'mentioned' AND source = 'mention' AND dst = 'probe'"
            ),
            1,
            "marker-gated migration must not re-run once recorded"
        );
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup retire speaker mentions root");
    }

    /// A calendar note of Bob asking Alice, whose journal it is, to meet.
    fn write_invite(root: &Path) {
        write(
            root,
            "streams/phone_calendar.json",
            r#"{"name":"phone_calendar","kind":"observer","host":null,"platform":null,"created_at":0,"last_day":null,"last_segment":null,"seq":1,"cid":"sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","source":"calendar"}"#,
        );
        write(
            root,
            "chronicle/20261019/phone_calendar/094200_60/stream.json",
            r#"{"stream":"phone_calendar","prev_day":null,"prev_segment":null,"seq":1}"#,
        );
        write(
            root,
            "chronicle/20261019/phone_calendar/094200_60/calendar_test.jsonl",
            "{\"all_day\":false,\"attendees\":[{\"email\":\"bob@example.com\",\"name\":\"Bob Colleague\",\"status\":\"accepted\",\"you\":false},{\"email\":\"alice@example.com\",\"name\":null,\"status\":\"accepted\",\"you\":true}],\"calendar\":\"Work\",\"change\":\"added\",\"changed_at\":\"2026-10-19T09:42:00-06:00\",\"end\":\"2026-10-27T11:00:00-06:00\",\"event\":\"6CF25C80-68D2-44D9-B52C-6CAD5BEC8C10\",\"location\":null,\"notes\":null,\"occurrence\":null,\"organizer\":{\"email\":\"bob@example.com\",\"name\":\"Bob Colleague\"},\"repeats\":null,\"start\":\"2026-10-27T10:00:00-06:00\",\"time_zone\":\"America/Denver\",\"title\":\"Sync\",\"url\":null,\"v\":1}\n",
        );
    }

    #[test]
    fn principal_lifecycle_invalidates_messaging_me_lookups_and_relinks_calendar_people() {
        let root = temp_root("principal-messaging-lifecycle");
        write(
            &root,
            "config/journal.json",
            r#"{"identity":{"timezone":"America/Denver","email_addresses":["alice@example.com"]}}"#,
        );
        write(
            &root,
            "entities/alice/entity.json",
            r#"{"name":"Alice Owner","type":"Person","emails":["alice@example.com"]}"#,
        );
        write(
            &root,
            "entities/bob/entity.json",
            r#"{"name":"Bob Colleague","type":"Person","emails":["bob@example.com"]}"#,
        );
        write(
            &root,
            "entities/me/entity.json",
            r#"{"name":"Me","type":"Person"}"#,
        );
        let screen_rel = "20260430/default/090000_300/screen.jsonl";
        write(
            &root,
            &format!("chronicle/{screen_rel}"),
            r#"{"content":{"messaging":{"view":"conversation","app":"Messages","thread":"Bob","messages":[{"sender":"Me","timestamp":1,"text":"hi"},{"sender":"Bob Colleague","timestamp":2,"text":"hey"}]}}}
"#,
        );

        write_invite(&root);

        // Initial scan without a principal: "Me" drops (never binds to entities/me),
        // and the calendar note cannot emit scheduled-with yet because there is no principal.
        scan_journal(&root, true).expect("initial scan without principal");
        let conn = Connection::open(db_path(&root)).expect("open db");
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM edges WHERE kind = 'messaged-with'"
            ),
            0
        );
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM edges WHERE kind = 'scheduled-with'"
            ),
            0
        );
        drop(conn);

        // 1. Grant is_principal: true without changing name/aka/emails.
        write(
            &root,
            "entities/alice/entity.json",
            r#"{"name":"Alice Owner","type":"Person","emails":["alice@example.com"],"is_principal":true}"#,
        );
        let report = rebuild_edges(&root).expect("refresh after principal grant");
        assert_eq!(report.marked, 1);
        assert_eq!(report.files, 1);
        let conn = Connection::open(db_path(&root)).expect("open db after grant");
        let messaging: Vec<(String, String)> = conn
            .prepare("SELECT src, dst FROM edges WHERE kind = 'messaged-with'")
            .unwrap()
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        assert_eq!(messaging, vec![("alice".to_owned(), "bob".to_owned())]);
        let scheduled: Vec<(String, String)> = conn
            .prepare("SELECT src, dst FROM edges WHERE kind = 'scheduled-with'")
            .unwrap()
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        assert_eq!(scheduled, vec![("alice".to_owned(), "bob".to_owned())]);
        drop(conn);

        // 2. Adding a second live principal makes identity ambiguous -> drops "Me" edge.
        write(
            &root,
            "entities/carol/entity.json",
            r#"{"name":"Carol Second","type":"Person","is_principal":true}"#,
        );
        let report = rebuild_edges(&root).expect("refresh after second principal");
        assert_eq!(report.marked, 1);
        let conn = Connection::open(db_path(&root)).expect("open db after second principal");
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM edges WHERE kind = 'messaged-with'"
            ),
            0
        );
        drop(conn);

        // 3. Removing the second principal restores alice -> messaging edge returns.
        fs::remove_dir_all(root.join("entities/carol")).expect("remove second principal");
        rebuild_edges(&root).expect("refresh after removing second principal");
        let conn = Connection::open(db_path(&root)).expect("open db after restore");
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM edges WHERE kind = 'messaged-with' AND src = 'alice' AND dst = 'bob'"
            ),
            1
        );
        drop(conn);

        // 4. Blocking alice revokes principal -> drops messaging edge (never binds entities/me).
        write(
            &root,
            "entities/alice/entity.json",
            r#"{"name":"Alice Owner","type":"Person","emails":["alice@example.com"],"is_principal":true,"blocked":true}"#,
        );
        rebuild_edges(&root).expect("refresh after blocking principal");
        let conn = Connection::open(db_path(&root)).expect("open db after block");
        assert_eq!(
            count(
                &conn,
                "SELECT count(*) FROM edges WHERE kind = 'messaged-with'"
            ),
            0
        );
        drop(conn);

        fs::remove_dir_all(root).expect("cleanup principal lifecycle root");
    }

    #[test]
    fn calendar_people_are_linked_again_after_a_new_extractor_was_cut_short() {
        let root = temp_root("extractor-cut-short");
        write(
            &root,
            "config/journal.json",
            r#"{"identity":{"timezone":"America/Denver","email_addresses":["alice@example.com"]}}"#,
        );
        write(
            &root,
            "entities/alice/entity.json",
            r#"{"name":"Alice Owner","type":"Person","emails":["alice@example.com"],"is_principal":true}"#,
        );
        write(
            &root,
            "entities/bob/entity.json",
            r#"{"name":"Bob Colleague","type":"Person","emails":["bob@example.com"]}"#,
        );
        write_invite(&root);
        let guests = "SELECT count(*) FROM edges WHERE kind = 'scheduled-with'";
        scan_journal(&root, true).expect("scan");
        let mut conn = open_index(&root).expect("open index");
        assert_eq!(count(&conn, guests), 1);

        // An older build's index, whose guests were matched its way.
        conn.execute_batch(
            "UPDATE edge_files SET mtime = 1 WHERE path = 'edges:extractor'; \
             DELETE FROM edges WHERE kind = 'scheduled-with';",
        )
        .expect("age the index");
        let asked = std::cell::Cell::new(0);
        let stop_after_the_first_change = || {
            asked.set(asked.get() + 1);
            if asked.get() > 1 {
                return Err("stopping".to_owned());
            }
            Ok(())
        };
        crate::edge_refresh::invalidate_edges(
            &mut conn,
            &root,
            &mut EdgeResolver::new(&root),
            &stop_after_the_first_change,
        )
        .expect_err("cut short");
        assert_eq!(
            edge_file_mtime(&conn, "edges:extractor"),
            Some(crate::edge_refresh::EDGE_EXTRACTOR_VERSION)
        );
        assert_eq!(count(&conn, guests), 0);
        drop(conn);

        scan_journal(&root, false).expect("next scan");
        let conn = open_index(&root).expect("open index");
        assert_eq!(count(&conn, guests), 1);
        drop(conn);
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[test]
    fn a_saved_file_is_checked_the_same_way_by_any_name_for_it() {
        let root = temp_root("publication-same-key");
        let outside = temp_root("publication-same-key-outside");
        fs::create_dir_all(&root).expect("create inside root");
        fs::create_dir_all(&outside).expect("create outside root");
        for (rel, wanted) in [
            ("20260501/desk/120000_300/talents/note.md", true),
            ("imports/20260501_120000/summary.md", true),
            // Searched for its connections only.
            ("20260501/desk/120000_300/talents/speaker_labels.json", true),
            ("20260501/desk/120000_300/unknown.bin", false),
            ("@scan-full", false),
        ] {
            let saved = if rel.starts_with("2026") {
                root.join("chronicle").join(rel)
            } else {
                root.join(rel)
            };
            // Never made, then saved, then deleted.
            assert_eq!(
                publication_path_is_indexable(&root, &saved),
                wanted,
                "{rel}"
            );
            fs::create_dir_all(saved.parent().expect("parent")).expect("create folder");
            fs::write(&saved, "words").expect("save");
            assert_eq!(
                publication_path_is_indexable(&root, &saved),
                wanted,
                "{rel}"
            );
            fs::remove_file(&saved).expect("delete");
            assert_eq!(
                publication_path_is_indexable(&root, &saved),
                wanted,
                "{rel}"
            );
            // Relative names are taken as they are.
            assert_eq!(
                publication_path_is_indexable(&root, Path::new(rel)),
                wanted,
                "{rel}"
            );
            assert!(
                !publication_path_is_indexable(&root, &outside.join(rel)),
                "{rel}"
            );
        }
        // Unlike the list of files waiting for search, this takes a relative
        // `chronicle/` name as it is, and no saved file is known by one.
        assert!(!publication_path_is_indexable(
            &root,
            Path::new("chronicle/20260501/desk/120000_300/talents/note.md")
        ));
        fs::remove_dir_all(&outside).expect("cleanup outside root");
        fs::remove_dir_all(&root).expect("cleanup inside root");
    }

    #[test]
    fn publication_path_is_indexable_accepts_resolved_and_alias_spellings() {
        let root = temp_root("publication-indexable-inside");
        let outside = temp_root("publication-indexable-outside");
        fs::create_dir_all(&root).expect("create inside root");
        fs::create_dir_all(&outside).expect("create outside root");
        let rel = "chronicle/20260501/import.bluesky.abc/120000_1/social_transcript.md";
        let resolved = solstone_core_journal_io::contained_path(&root, rel).expect("contained");

        assert!(publication_path_is_indexable(&root, &resolved));
        assert!(!publication_path_is_indexable(&root, &outside.join(rel)));

        #[cfg(unix)]
        {
            let alias = root.with_file_name(format!(
                "{}-alias",
                root.file_name().expect("root name").to_str().expect("utf8")
            ));
            std::os::unix::fs::symlink(&root, &alias).expect("symlink alias");
            let via_alias =
                solstone_core_journal_io::contained_path(&alias, rel).expect("contained via alias");
            assert!(!via_alias.starts_with(&alias));
            assert!(publication_path_is_indexable(&alias, &via_alias));
            fs::remove_file(&alias).expect("remove symlink alias");
        }

        #[cfg(windows)]
        {
            let verbatim = PathBuf::from(format!(r"\\?\{}", root.display()));
            let suffix = r"chronicle\20260501\import.bluesky.abc\120000_1\social_transcript.md";
            assert!(publication_path_is_indexable(&root, &verbatim.join(suffix)));
            assert!(publication_path_is_indexable(&verbatim, &root.join(suffix)));
        }

        fs::remove_dir_all(&outside).expect("cleanup outside root");
        fs::remove_dir_all(&root).expect("cleanup inside root");
    }
}

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The index generation stamp.
//!
//! `journal.sqlite` carries three marks: `PRAGMA application_id` (this file is a
//! journal search index), `PRAGMA user_version` (its generation) and the
//! `index_meta` rows `generation`, `last_compatible_generation` and
//! `writer_version`. A binary never writes an index whose generation is newer
//! than the one it knows. An unstamped index is generation 1.
//!
//! Stamping is metadata only: it never rebuilds, rewrites or reads chunks. It
//! happens only on paths that already hold the writer lease, and only when a
//! value differs, so a steady-state writer adds no write. Readers never stamp.
//!
//! An older binary never reads or writes these marks: it ignores `index_meta`
//! and leaves the header values in place, so its writes are harmless to the
//! stamp. `writer_version` therefore names the last *stamping* writer, not
//! necessarily the last writer.

use std::io::Read;
use std::path::Path;

use rusqlite::{Connection, OpenFlags, OptionalExtension, TransactionBehavior, params};

use crate::StoreError;
use crate::db::sqlite_table_exists;
use crate::scan::ScanFailure;

/// `PRAGMA application_id` of a journal search index ("SSJI").
pub const INDEX_APPLICATION_ID: i32 = 0x5353_4A49;
/// The index generation this binary reads and writes.
pub const INDEX_GENERATION: i64 = 1;
/// The oldest generation a binary may know and still read what this one writes.
pub const INDEX_LAST_COMPATIBLE_GENERATION: i64 = 1;
/// The version recorded by every admitted write.
pub const WRITER_VERSION: &str = env!("CARGO_PKG_VERSION");

const CREATE_INDEX_META: &str =
    "CREATE TABLE IF NOT EXISTS index_meta(key TEXT PRIMARY KEY, value TEXT NOT NULL)";
const META_GENERATION: &str = "generation";
const META_LAST_COMPATIBLE: &str = "last_compatible_generation";
const META_WRITER_VERSION: &str = "writer_version";
const META_LAST_SCAN: &str = "last_scan";
pub const META_SPEECH_TRANSCRIPTS_INDEXED: &str = "speech_transcripts_indexed";
/// Set once the notes on people and things that older builds gave no day were
/// left for a scan to index again.
pub(crate) const META_NOTE_DAYS: &str = "note_days";
/// Set to `1` once every Markdown file was checked for a table whose
/// introduction older builds left out, and before that to how far the check is.
pub(crate) const META_TABLE_INTRODUCTIONS: &str = "table_introductions";
/// When a pass that was put off for missing days may be asked for again, in
/// milliseconds. It stays until a pass has covered the journal.
const META_UPGRADE_NOT_BEFORE: &str = "upgrade_not_before";
/// The version whose upgrade pass finished with something left over.
const META_UPGRADE_TRIED: &str = "upgrade_tried";
/// Since when a plain full pass on the list is one that was asked for, in
/// milliseconds. Older builds queued an upgrade's the same way.
const META_ASKED_SINCE: &str = "asked_passes_since";
/// How long an upgrade waits for missing days before it looks again.
const UPGRADE_DAYS_WAIT_MS: i64 = 60 * 60 * 1000;
/// Set once segments that older builds lost the facet of were left to be sorted
/// again, or there were none.
pub(crate) const META_RETIRED_FACETS: &str = "retired_facets_followed";

/// The stamp as found in a file, before any defaulting.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct IndexStamp {
    pub application_id: i32,
    pub user_version: i64,
    pub generation: Option<i64>,
    pub last_compatible_generation: Option<i64>,
    pub writer_version: Option<String>,
}

impl IndexStamp {
    /// Whether any mark has been written.
    #[must_use]
    pub fn is_stamped(&self) -> bool {
        self.application_id != 0
            || self.user_version != 0
            || self.generation.is_some()
            || self.last_compatible_generation.is_some()
            || self.writer_version.is_some()
    }

    /// The file's generation. Unstamped is generation 1; when the header and
    /// the metadata row disagree, the newer one wins.
    #[must_use]
    pub fn effective_generation(&self) -> i64 {
        self.user_version.max(self.generation.unwrap_or(0)).max(1)
    }

    /// The oldest generation that may still read this file.
    #[must_use]
    pub fn effective_last_compatible_generation(&self) -> i64 {
        self.last_compatible_generation
            .unwrap_or_else(|| self.effective_generation())
    }

    /// Whether this binary may write the file.
    #[must_use]
    pub fn writable(&self) -> bool {
        self.effective_generation() <= INDEX_GENERATION
    }

    /// Whether this binary may read the file.
    #[must_use]
    pub fn readable(&self) -> bool {
        self.effective_last_compatible_generation() <= INDEX_GENERATION
    }

    fn current(&self) -> bool {
        self.application_id == INDEX_APPLICATION_ID
            && self.user_version == INDEX_GENERATION
            && self.generation == Some(INDEX_GENERATION)
            && self.last_compatible_generation == Some(INDEX_LAST_COMPATIBLE_GENERATION)
            && self.writer_version.as_deref() == Some(WRITER_VERSION)
    }
}

/// Read the stamp without writing.
pub fn read_stamp(conn: &Connection) -> Result<IndexStamp, StoreError> {
    let application_id = conn.query_row("PRAGMA application_id", [], |row| row.get(0))?;
    let user_version = conn.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    let mut stamp = IndexStamp {
        application_id,
        user_version,
        ..IndexStamp::default()
    };
    let meta = (|| -> Result<_, StoreError> {
        if !sqlite_table_exists(conn, "index_meta")? {
            return Ok((None, None, None));
        }
        Ok((
            read_meta(conn, META_GENERATION)?.and_then(|v| v.parse().ok()),
            read_meta(conn, META_LAST_COMPATIBLE)?.and_then(|v| v.parse().ok()),
            read_meta(conn, META_WRITER_VERSION)?,
        ))
    })();
    match meta {
        Ok((generation, last_compatible_generation, writer_version)) => {
            stamp.generation = generation;
            stamp.last_compatible_generation = last_compatible_generation;
            stamp.writer_version = writer_version;
            Ok(stamp)
        }
        // The header alone already says the file is from a newer generation,
        // whatever shape that generation gave its metadata.
        Err(_) if user_version > INDEX_GENERATION => Ok(stamp),
        Err(error) => Err(error),
    }
}

fn read_meta(conn: &Connection, key: &str) -> Result<Option<String>, StoreError> {
    Ok(conn
        .query_row("SELECT value FROM index_meta WHERE key=?", [key], |row| {
            row.get(0)
        })
        .optional()?)
}

/// Whether this index has completed a scan since speech transcript indexing was introduced.
pub fn speech_transcripts_indexed(conn: &Connection) -> Result<bool, StoreError> {
    if !sqlite_table_exists(conn, "index_meta")? {
        return Ok(false);
    }
    Ok(read_meta(conn, META_SPEECH_TRANSCRIPTS_INDEXED)?.as_deref() == Some("1"))
}

/// Whether a scan has already found every file that older builds indexed
/// without its days or its tables' introductions.
pub(crate) fn older_files_found(conn: &Connection) -> Result<bool, StoreError> {
    if !sqlite_table_exists(conn, "index_meta")? {
        return Ok(false);
    }
    for key in [META_NOTE_DAYS, META_TABLE_INTRODUCTIONS] {
        if read_meta(conn, key)?.as_deref() != Some("1") {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Whether this index predates something that a pass over the whole journal
/// brings it. Reads the marks alone.
pub(crate) fn upgrade_wanted(conn: &Connection) -> bool {
    matches!(speech_transcripts_indexed(conn), Ok(false))
        || matches!(older_files_found(conn), Ok(false))
}

/// Whether to ask for an upgrade's pass now: one that was put off, an hour
/// later, or one this index needs and this version hasn't tried. A time further
/// ahead than an hour means a clock moved.
pub(crate) fn upgrade_due(conn: &Connection, now_ms: i64) -> bool {
    let read = |key| {
        matches!(sqlite_table_exists(conn, "index_meta"), Ok(true))
            .then(|| read_meta(conn, key).ok().flatten())
            .flatten()
    };
    match read(META_UPGRADE_NOT_BEFORE) {
        Some(at) => !at
            .parse::<i64>()
            .is_ok_and(|at| at > now_ms && at - now_ms <= UPGRADE_DAYS_WAIT_MS),
        None => upgrade_wanted(conn) && read(META_UPGRADE_TRIED).as_deref() != Some(WRITER_VERSION),
    }
}

/// Whether an upgrade's pass was put off and none has covered the journal since.
pub(crate) fn pass_put_off(conn: &Connection) -> Result<bool, StoreError> {
    Ok(read_meta(conn, META_UPGRADE_NOT_BEFORE)?.is_some())
}

/// Record that an upgrade found days missing, so it looks again in an hour.
pub(crate) fn note_upgrade_waits(conn: &Connection, now_ms: i64) -> Result<(), StoreError> {
    let at = now_ms.saturating_add(UPGRADE_DAYS_WAIT_MS).to_string();
    write_meta(conn, META_UPGRADE_NOT_BEFORE, &at)
}

/// Record that a pass covered the journal, so none is put off any more. What an
/// upgrade's own pass leaves over, such as a transcript it can't read, the daily
/// check tries again: another pass would do no better.
pub(crate) fn note_journal_covered(conn: &Connection, upgrade: bool) -> Result<(), StoreError> {
    if read_meta(conn, META_UPGRADE_NOT_BEFORE)?.is_some() {
        conn.execute(
            "DELETE FROM index_meta WHERE key=?",
            [META_UPGRADE_NOT_BEFORE],
        )?;
    }
    if upgrade && upgrade_wanted(conn) {
        write_meta(conn, META_UPGRADE_TRIED, WRITER_VERSION)?;
    }
    Ok(())
}

/// Whether a plain full pass queued at `enqueued_ms` was asked for. One from
/// before this index was first written by a build that tells the two apart may
/// be an upgrade's.
pub(crate) fn pass_was_asked_for(conn: &Connection, enqueued_ms: u64) -> Result<bool, StoreError> {
    if let Some(since) = read_meta(conn, META_ASKED_SINCE)? {
        return Ok(since.parse::<u64>().is_ok_and(|since| enqueued_ms >= since));
    }
    write_asked_since(conn)?;
    Ok(false)
}

fn write_asked_since(conn: &Connection) -> Result<(), StoreError> {
    conn.execute(
        "INSERT OR IGNORE INTO index_meta(key, value) VALUES (?, ?)",
        [
            META_ASKED_SINCE,
            &solstone_core_indexer_todo::now_ms().to_string(),
        ],
    )?;
    Ok(())
}

fn write_meta(conn: &Connection, key: &str, value: &str) -> Result<(), StoreError> {
    conn.execute(CREATE_INDEX_META, [])?;
    conn.execute(
        "REPLACE INTO index_meta(key, value) VALUES (?, ?)",
        [key, value],
    )?;
    Ok(())
}

/// Whether the last light scan kept the rows of days gone from disk.
pub(crate) fn gone_days_kept(conn: &Connection) -> bool {
    matches!(read_last_scan(conn), Ok(Some(scan)) if scan.retained_prune_guarded)
}

/// Record that this index has completed a scan with speech transcript indexing active.
pub(crate) fn mark_speech_transcripts_indexed(conn: &Connection) -> Result<(), StoreError> {
    conn.execute(CREATE_INDEX_META, [])?;
    conn.execute(
        "INSERT OR IGNORE INTO index_meta(key, value) VALUES (?, '1')",
        [META_SPEECH_TRANSCRIPTS_INDEXED],
    )?;
    Ok(())
}

/// Refuse a newer generation, else bring the stamp current. Writes only when a
/// value differs. The caller holds the writer lease and owns the transaction.
pub(crate) fn stamp_if_needed(conn: &Connection) -> Result<(), StoreError> {
    let stamp = read_stamp(conn)?;
    if !stamp.writable() {
        return Err(StoreError::IndexGenerationNewer {
            found: stamp.effective_generation(),
            known: INDEX_GENERATION,
        });
    }
    if stamp.current() {
        return Ok(());
    }
    if stamp.application_id != INDEX_APPLICATION_ID {
        conn.execute_batch(&format!("PRAGMA application_id={INDEX_APPLICATION_ID}"))?;
    }
    if stamp.user_version != INDEX_GENERATION {
        conn.execute_batch(&format!("PRAGMA user_version={INDEX_GENERATION}"))?;
    }
    conn.execute(CREATE_INDEX_META, [])?;
    for (key, value) in [
        (META_GENERATION, INDEX_GENERATION.to_string()),
        (
            META_LAST_COMPATIBLE,
            INDEX_LAST_COMPATIBLE_GENERATION.to_string(),
        ),
        (META_WRITER_VERSION, WRITER_VERSION.to_owned()),
    ] {
        conn.execute(
            "INSERT INTO index_meta(key, value) VALUES (?, ?) \
             ON CONFLICT(key) DO UPDATE SET value=excluded.value WHERE value != excluded.value",
            params![key, value],
        )?;
    }
    write_asked_since(conn)
}

/// The writer-lease gate for an index file that already exists.
///
/// A newer generation refuses the write, and so does a stamp that cannot be
/// read or brought current: a writer that cannot tell the generation does not
/// write. Reset and corruption recovery may proceed past a damaged stamp
/// to rebuild the index with a fresh stamp.
pub(crate) fn admit_writer(
    db_path: &Path,
    operation: &str,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<(), StoreError> {
    crate::db::admit_scan_journal(checkpoint)?;
    // A file that is not a SQLite database has nothing to stamp, and opening
    // one, even read-only, can create sidecars beside it.
    if !has_sqlite_header(db_path) {
        return Ok(());
    }
    match stamp_existing(db_path, checkpoint) {
        Ok(()) => Ok(()),
        Err(
            error @ (StoreError::IndexGenerationNewer { .. } | StoreError::WriterAdmission { .. }),
        ) => Err(error),
        Err(error) if matches!(operation, "reset" | "index-recover") => {
            log::warn!(
                target: "solstone::indexer",
                "index generation stamp unreadable, proceeding with {operation} path={} cause={error}",
                db_path.display()
            );
            Ok(())
        }
        Err(error) => Err(error),
    }
}

/// Whether the file begins with the SQLite header. Reads 16 bytes, opens nothing.
pub fn has_sqlite_header(db_path: &Path) -> bool {
    let mut header = [0_u8; 16];
    std::fs::File::open(db_path)
        .and_then(|mut file| file.read_exact(&mut header))
        .is_ok_and(|()| &header == b"SQLite format 3\0")
}

fn stamp_existing(
    db_path: &Path,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<(), StoreError> {
    // Read first through a read-only connection, so an index whose stamp is
    // already current, or newer, is never opened for writing here.
    let stamp = {
        let conn = Connection::open_with_flags(db_path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        conn.execute_batch("PRAGMA query_only=ON; PRAGMA busy_timeout=5000;")?;
        read_stamp(&conn)?
    };
    if !stamp.writable() {
        return Err(StoreError::IndexGenerationNewer {
            found: stamp.effective_generation(),
            known: INDEX_GENERATION,
        });
    }
    if stamp.current() {
        return Ok(());
    }
    crate::db::admit_scan_journal(checkpoint)?;
    let mut conn = Connection::open_with_flags(db_path, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
    conn.execute_batch("PRAGMA busy_timeout=5000;")?;
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    crate::db::admit_scan_journal(checkpoint)?;
    stamp_if_needed(&tx)?;
    crate::db::admit_scan_journal(checkpoint)?;
    tx.commit()?;
    Ok(())
}

/// What the last completed scan reported. Written by the scan, under the lease.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ScanReceipt {
    pub finished_at_ms: i64,
    pub full: bool,
    pub indexed: usize,
    pub removed: usize,
    pub skipped: usize,
    pub failed: usize,
    pub warnings: usize,
    /// The failures the scan attributed to a file, at most
    /// [`RECEIPT_FAILED_PATHS`]. `failed` beyond these is unattributed.
    pub failures: Vec<ScanFailure>,
    /// Why the scan stopped, when it did not finish.
    pub error: Option<String>,
    pub writer_version: String,
    /// A light pass found too many indexed days gone at once and kept their
    /// rows. The next pass that finds fewer gone prunes them and clears this;
    /// a pass that stops keeps the last one's finding.
    pub retained_prune_guarded: bool,
    /// Indexed days with no file left on disk, as the pass counted them.
    pub gone_days: usize,
    /// Days the index held rows for, as the pass counted them.
    pub indexed_days: usize,
}

/// The most failed paths one receipt names; the count is always exact.
pub const RECEIPT_FAILED_PATHS: usize = 1000;

pub(crate) fn record_scan(conn: &Connection, receipt: &ScanReceipt) -> Result<(), StoreError> {
    record_scan_with_detail(conn, receipt, None)
}

pub(crate) fn record_scan_with_detail(
    conn: &Connection,
    receipt: &ScanReceipt,
    detail: Option<&solstone_core_cli_copy::MessageDetail>,
) -> Result<(), StoreError> {
    conn.execute(CREATE_INDEX_META, [])?;
    let mut value = serde_json::json!({
        "finished_at_ms": receipt.finished_at_ms,
        "full": receipt.full,
        "indexed": receipt.indexed,
        "removed": receipt.removed,
        "skipped": receipt.skipped,
        "failed": receipt.failed,
        "warnings": receipt.warnings,
        "failures": receipt
            .failures
            .iter()
            .filter_map(|failure| {
                failure
                    .path
                    .as_ref()
                    .map(|path| serde_json::json!({"path": path, "mtime": failure.mtime}))
            })
            .take(RECEIPT_FAILED_PATHS)
            .collect::<Vec<_>>(),
        "error": receipt.error,
        "writer_version": receipt.writer_version,
        "retained_prune_guarded": receipt.retained_prune_guarded,
        "gone_days": receipt.gone_days,
        "indexed_days": receipt.indexed_days,
    });
    if let Some((code, args)) =
        detail.and_then(solstone_core_cli_copy::MessageDetail::catalog_fields)
    {
        value["error_copy"] = serde_json::json!({
            "code": code,
            "args": args.iter().map(|(k, v)| (*k, v.as_str())).collect::<std::collections::BTreeMap<_, _>>(),
        });
    }
    conn.execute(
        "REPLACE INTO index_meta(key, value) VALUES (?, ?)",
        params![META_LAST_SCAN, value.to_string()],
    )?;
    if !receipt.full && receipt.error.is_none() {
        conn.execute(
            "REPLACE INTO index_meta(key, value) VALUES ('last_finished_check', ?)",
            [value.to_string()],
        )?;
    }
    Ok(())
}

/// Read the last scan receipt, if a stamping writer recorded one.
pub fn read_last_scan(conn: &Connection) -> Result<Option<ScanReceipt>, StoreError> {
    read_receipt(conn, META_LAST_SCAN, None)
}

/// The latest light pass that finished, preserved when a later pass stops.
pub fn read_last_finished_check(conn: &Connection) -> Result<Option<ScanReceipt>, StoreError> {
    read_receipt(conn, "last_finished_check", None)
}

pub(crate) fn read_last_scan_in(
    conn: &Connection,
    locale: &str,
) -> Result<Option<ScanReceipt>, StoreError> {
    read_receipt(conn, META_LAST_SCAN, Some(locale))
}

fn receipt_error(value: &serde_json::Value, locale: Option<&str>) -> Option<String> {
    let english = value.get("error")?.as_str()?;
    let render = || {
        let locale = locale.filter(|locale| *locale != solstone_core_cli_copy::ENGLISH)?;
        let stored = value.get("error_copy")?;
        let code = stored.get("code")?.as_str()?;
        let fields = stored.get("args")?.as_object()?;
        if code == "journal.window.facets.awareness.response.detail.unreadable.settings" {
            if fields.len() != 1 {
                return None;
            }
            let message = solstone_core_cli_copy::MessageDetail::window(
                "journal.window.facets.awareness.response.detail.unreadable.settings",
                [("settings_path", &fields.get("settings_path")?.as_str()?)],
            );
            return (message.to_string() == english).then(|| message.render(locale));
        }
        let group = code
            .strip_prefix("journal.cli.journal.indexer.")?
            .split('.')
            .next()?;
        if !matches!(
            group,
            "store" | "discovery" | "rel" | "edge" | "files" | "migration"
        ) {
            return None;
        }
        let args: Vec<_> = fields
            .iter()
            .map(|(key, value)| {
                Some((
                    key.as_str(),
                    solstone_core_cli_copy::Value::String(value.as_str()?),
                ))
            })
            .collect::<Option<_>>()?;
        if solstone_core_cli_copy::try_render_for(solstone_core_cli_copy::ENGLISH, code, &args)?
            != english
        {
            return None;
        }
        solstone_core_cli_copy::try_render_for(locale, code, &args)
    };
    Some(render().unwrap_or_else(|| english.to_owned()))
}

fn read_receipt(
    conn: &Connection,
    key: &str,
    locale: Option<&str>,
) -> Result<Option<ScanReceipt>, StoreError> {
    if !sqlite_table_exists(conn, "index_meta")? {
        return Ok(None);
    }
    let Some(raw) = read_meta(conn, key)? else {
        return Ok(None);
    };
    let Ok(value) = serde_json::from_str::<serde_json::Value>(&raw) else {
        return Ok(None);
    };
    let count = |key: &str| value[key].as_u64().unwrap_or(0) as usize;
    let Some(finished_at_ms) = value["finished_at_ms"].as_i64() else {
        return Ok(None);
    };
    Ok(Some(ScanReceipt {
        finished_at_ms,
        full: value["full"].as_bool().unwrap_or(false),
        indexed: count("indexed"),
        removed: count("removed"),
        skipped: count("skipped"),
        failed: count("failed"),
        warnings: count("warnings"),
        failures: value["failures"]
            .as_array()
            .map(|failures| {
                failures
                    .iter()
                    .filter_map(|failure| {
                        Some(ScanFailure {
                            path: Some(failure["path"].as_str()?.to_owned()),
                            mtime: failure["mtime"].as_i64(),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default(),
        error: receipt_error(&value, locale),
        writer_version: value["writer_version"].as_str().unwrap_or("").to_owned(),
        retained_prune_guarded: value["retained_prune_guarded"].as_bool().unwrap_or(false),
        gone_days: count("gone_days"),
        indexed_days: count("indexed_days"),
    }))
}

#[cfg(all(test, feature = "full-tests"))]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use super::*;
    use crate::db::{db_path, prune_by_paths, reset_index};
    use crate::scan::{rescan_file, scan_journal};
    use crate::status::inspect_index;
    use crate::test_support::reserve_temp_path;

    struct Journal(PathBuf);

    impl Journal {
        fn with_one_note(name: &str) -> Self {
            let root = reserve_temp_path(&format!("solstone-core-indexer-store-generation-{name}"));
            let path = root.join("chronicle/20260717/talents/flow.md");
            fs::create_dir_all(path.parent().expect("parent")).expect("create parent");
            fs::write(path, "# Flow\n\none").expect("write note");
            Self(root)
        }
    }

    impl Drop for Journal {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[cfg(unix)]
    #[test]
    fn checked_admission_cancellation_and_root_loss_do_not_stamp_legacy_index() {
        for replace_root in [false, true] {
            let journal = Journal::with_one_note("checked-legacy-stamp");
            scan_journal(&journal.0, true).unwrap();
            let database = db_path(&journal.0);
            // Match the existing legacy-index control: retain a complete real
            // index and remove only the generation marks.
            let seed = Connection::open(&database).unwrap();
            seed.execute_batch(
                "DROP TABLE index_meta; PRAGMA user_version=0; PRAGMA application_id=0;",
            )
            .unwrap();
            drop(seed);
            let before = fs::read(&database).unwrap();
            let bound = solstone_core_journal_io::JournalRoot::open(&journal.0).unwrap();
            let parked = Journal(journal.0.with_extension("parked"));
            let locked_checks = std::cell::Cell::new(0);
            let checkpoint = || {
                let observer = Connection::open(&database).unwrap();
                observer.busy_timeout(std::time::Duration::ZERO).unwrap();
                match observer.execute_batch("BEGIN IMMEDIATE") {
                    Ok(()) => observer.execute_batch("ROLLBACK").unwrap(),
                    Err(rusqlite::Error::SqliteFailure(error, _))
                        if error.code == rusqlite::ErrorCode::DatabaseBusy =>
                    {
                        locked_checks.set(locked_checks.get() + 1);
                        // The second locked check is after stamp_if_needed,
                        // immediately before its actual transaction commit.
                        if locked_checks.get() == 2 {
                            drop(observer);
                            if replace_root {
                                fs::rename(&journal.0, &parked.0).unwrap();
                                fs::create_dir_all(journal.0.join("indexer")).unwrap();
                                fs::write(&database, &before).unwrap();
                                return bound
                                    .revalidate_canonical_binding()
                                    .map_err(|error| error.to_string());
                            }
                            return Err("declared cancellation before legacy stamp commit".into());
                        }
                    }
                    other => panic!("unexpected lock observation: {other:?}"),
                }
                Ok(())
            };
            let result = crate::writer_admission::IndexAdmission::acquire_checked(
                &journal.0,
                "scan",
                &checkpoint,
            );
            assert!(matches!(result, Err(StoreError::WriterAdmission { .. })));
            assert_eq!(
                locked_checks.get(),
                2,
                "must reach the real generation commit boundary"
            );
            let original = if replace_root {
                db_path(&parked.0)
            } else {
                database.clone()
            };
            assert!(
                !read_stamp(&Connection::open(&original).unwrap())
                    .unwrap()
                    .is_stamped()
            );
            assert!(
                !read_stamp(&Connection::open(&database).unwrap())
                    .unwrap()
                    .is_stamped()
            );
            let admitted = crate::writer_admission::IndexAdmission::acquire_checked(
                &journal.0,
                "scan",
                &|| Ok(()),
            )
            .unwrap();
            assert!(
                read_stamp(&Connection::open(&database).unwrap())
                    .unwrap()
                    .current()
            );
            drop(admitted);
            scan_journal(&journal.0, false).unwrap();
        }
    }

    fn chunks(journal: &Path) -> Vec<(i64, String, String)> {
        let conn = Connection::open(db_path(journal)).expect("open");
        let mut statement = conn
            .prepare("SELECT rowid, path, content FROM chunks ORDER BY rowid")
            .expect("prepare");
        statement
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
            .expect("query")
            .collect::<Result<_, _>>()
            .expect("rows")
    }

    #[test]
    fn an_unstamped_index_is_generation_one_and_stamping_touches_no_chunk() {
        let journal = Journal::with_one_note("unstamped");
        scan_journal(&journal.0, true).expect("scan");
        // What an index written before the stamp existed looks like.
        Connection::open(db_path(&journal.0))
            .expect("open")
            .execute_batch("DROP TABLE index_meta; PRAGMA user_version=0; PRAGMA application_id=0;")
            .expect("strip stamp");
        let unstamped =
            read_stamp(&Connection::open(db_path(&journal.0)).expect("open")).expect("read stamp");
        assert!(!unstamped.is_stamped());
        assert_eq!(unstamped.effective_generation(), 1);
        let before = chunks(&journal.0);

        // The smallest admitted write: it takes the lease and changes nothing else.
        prune_by_paths(&journal.0, &[]).expect("admitted write");

        let stamp =
            read_stamp(&Connection::open(db_path(&journal.0)).expect("open")).expect("read stamp");
        assert_eq!(stamp.application_id, INDEX_APPLICATION_ID);
        assert_eq!(stamp.user_version, 1);
        assert_eq!(stamp.generation, Some(1));
        assert_eq!(stamp.last_compatible_generation, Some(1));
        assert_eq!(stamp.writer_version.as_deref(), Some(WRITER_VERSION));
        assert_eq!(chunks(&journal.0), before);
    }

    #[test]
    fn a_stamp_that_cannot_be_read_refuses_writes_except_the_rebuilding_reset() {
        let journal = Journal::with_one_note("unreadable-stamp");
        scan_journal(&journal.0, true).expect("scan");
        // A metadata table this binary cannot read the stamp from.
        Connection::open(db_path(&journal.0))
            .expect("open")
            .execute_batch("DROP TABLE index_meta; CREATE TABLE index_meta(key TEXT PRIMARY KEY);")
            .expect("damage the stamp table");
        let before = fs::read(db_path(&journal.0)).expect("bytes");

        assert!(matches!(
            scan_journal(&journal.0, false),
            Err(StoreError::Sql(_))
        ));
        assert_eq!(fs::read(db_path(&journal.0)).expect("bytes"), before);
        // Search and the file table still read, so status keeps its counts.
        let status = inspect_index(&journal.0).expect("status");
        assert!(status.stamp_error.is_some());
        assert_eq!((status.current, status.missing.len()), (1, 0));

        reset_index(&journal.0).expect("a reset rebuilds past a damaged stamp");
        let stamp = read_stamp(&Connection::open(db_path(&journal.0)).expect("open"))
            .expect("read the fresh stamp");
        assert_eq!(stamp.generation, Some(1));
        assert_eq!(stamp.writer_version.as_deref(), Some(WRITER_VERSION));
    }

    #[test]
    fn a_newer_generation_refuses_every_write_and_stays_readable() {
        let journal = Journal::with_one_note("newer");
        scan_journal(&journal.0, true).expect("scan");
        Connection::open(db_path(&journal.0))
            .expect("open")
            .execute_batch("PRAGMA user_version=2;")
            .expect("simulate a newer writer");
        let before = fs::read(db_path(&journal.0)).expect("bytes");

        let refused = |result: Result<(), StoreError>| {
            assert!(
                matches!(
                    result,
                    Err(StoreError::IndexGenerationNewer { found: 2, known: 1 })
                ),
                "{result:?}"
            );
        };
        refused(scan_journal(&journal.0, false).map(|_| ()));
        refused(
            rescan_file(
                &journal.0,
                &journal.0.join("chronicle/20260717/talents/flow.md"),
            )
            .map(|_| ()),
        );
        refused(reset_index(&journal.0));
        assert_eq!(fs::read(db_path(&journal.0)).expect("bytes"), before);

        let status = inspect_index(&journal.0).expect("status still reads");
        let stamp = status.stamp.expect("stamp");
        assert!(!stamp.writable());
        assert!(stamp.readable());
        assert_eq!(status.current, 1);

        // The header decides even when the newer metadata cannot be parsed.
        Connection::open(db_path(&journal.0))
            .expect("open")
            .execute_batch("DROP TABLE index_meta; CREATE TABLE index_meta(key TEXT PRIMARY KEY);")
            .expect("give the newer generation a metadata shape this binary cannot read");
        let newer_shape = fs::read(db_path(&journal.0)).expect("bytes");
        refused(reset_index(&journal.0));
        assert_eq!(fs::read(db_path(&journal.0)).expect("bytes"), newer_shape);
    }
}

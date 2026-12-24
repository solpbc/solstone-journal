// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Read-only index status: how far the index is from the files on disk.
//!
//! Opens the index read-only, never creates it, never takes the writer lease and
//! never writes. Walks the journal with the status walk and the scan's file stamp
//! and compares against the `files` table. Reads no journal content: the only
//! bytes read besides the index are per-directory `shape.json` sidecars, and
//! only for discovered paths the index has no row for.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use rusqlite::{Connection, OpenFlags};
use serde_json::json;
use solstone_core_format::content::{ContentResolution, resolve_content_shape};
use solstone_core_format::segment::day_of;
use solstone_core_indexer::discovery::{discover_index_status_files, in_deleted_segment};

use crate::StoreError;
use crate::chunk_sources::chunk_path_lookup_ready;
use crate::db::{
    IndexBuildLifecycle, classification_facets_missing, db_path,
    read_chunk_classification_backfill, read_index_build_state,
};
use crate::generation::{
    INDEX_GENERATION, IndexStamp, ScanReceipt, WRITER_VERSION, has_sqlite_header, read_stamp,
};
use crate::scan::{FileStamp, is_memory_note, load_file_stamps};

const SAMPLE_LIMIT: usize = 5;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum IndexDatabase {
    Absent,
    Unreadable(String),
    Present,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ClassificationProgress {
    /// No classification tables yet.
    Absent,
    Complete,
    Incomplete,
    Stalled {
        path: Option<String>,
    },
}

/// The index measured against the disk.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IndexStatus {
    pub database: IndexDatabase,
    pub stamp: Option<IndexStamp>,
    /// `None` when the index has no recognizable build-state row.
    pub build: Option<IndexBuildLifecycle>,
    pub last_scan: Option<ScanReceipt>,
    pub classification: ClassificationProgress,
    /// Classification memberships are missing: every write refuses until a reset.
    pub memberships_missing: bool,
    pub path_lookup_ready: bool,
    /// Indexable files found on disk.
    pub discovered: usize,
    /// Rows in the index's file table.
    pub indexed: usize,
    /// On disk and indexed, with the same modification time and, where the
    /// index recorded one, the same size.
    pub current: usize,
    /// On disk, indexed, but modified since.
    pub stale: BTreeSet<String>,
    /// On disk, eligible, not indexed.
    pub missing: BTreeSet<String>,
    /// Indexed, no longer on disk; the next scan removes these.
    pub orphaned: BTreeSet<String>,
    /// Indexed, no longer on disk, on a day where nothing else was found,
    /// while so many indexed days are gone at once that a light scan keeps
    /// their rows (see [`crate::scan::GoneDays::guarded`]). Only those days
    /// returning, or a full rescan, removes them. Fewer gone days are
    /// `orphaned`: the next scan removes them.
    pub retained: BTreeSet<String>,
    /// Named failed by the last scan receipt and unchanged since: discovered
    /// files at the modification time they failed at (or one that cannot be
    /// read), and named files outside this walk, such as edge sources.
    pub failed: BTreeSet<String>,
    /// Failures the last scan counted without a file (a failure of the pass
    /// itself), plus any beyond the receipt's list.
    pub unattributed_failures: usize,
    /// The stamp could not be read: every admitted write refuses.
    pub stamp_error: Option<String>,
    /// Indexed, modified since, and no longer indexable: the scan neither
    /// updates nor removes these rows.
    pub ineligible_rows: usize,
    /// On disk, but its modification time could not be read.
    pub unreadable: BTreeSet<String>,
    /// On disk, not indexed, and not meant to be (raw media, an unready note).
    pub ineligible: usize,
}

impl IndexStatus {
    /// Changes on disk the next scan takes in.
    #[must_use]
    pub fn pending(&self) -> usize {
        self.stale.len() + self.missing.len() + self.orphaned.len()
    }

    /// Whether this binary may write the index.
    #[must_use]
    pub fn writable(&self) -> bool {
        self.stamp_error.is_none() && self.stamp.as_ref().is_none_or(IndexStamp::writable)
    }

    #[must_use]
    pub fn to_json_value(&self) -> serde_json::Value {
        let database = match &self.database {
            IndexDatabase::Absent => json!({"state": "absent"}),
            IndexDatabase::Unreadable(reason) => json!({"state": "unreadable", "reason": reason}),
            IndexDatabase::Present => json!({"state": "present"}),
        };
        let generation = self.stamp.as_ref().map(|stamp| {
            json!({
                "generation": stamp.effective_generation(),
                "last_compatible_generation": stamp.effective_last_compatible_generation(),
                "stamped": stamp.is_stamped(),
                "writer_version": stamp.writer_version,
                "known_generation": INDEX_GENERATION,
                "this_version": WRITER_VERSION,
                "readable": stamp.readable(),
                "writable": stamp.writable(),
            })
        });
        let classification = match &self.classification {
            ClassificationProgress::Absent => json!({"state": "absent"}),
            ClassificationProgress::Complete => json!({"state": "complete"}),
            ClassificationProgress::Incomplete => json!({"state": "incomplete"}),
            ClassificationProgress::Stalled { path } => json!({"state": "stalled", "path": path}),
        };
        let last_scan = self.last_scan.as_ref().map(|scan| {
            json!({
                "finished_at_ms": scan.finished_at_ms,
                "full": scan.full,
                "indexed": scan.indexed,
                "removed": scan.removed,
                "skipped": scan.skipped,
                "failed": scan.failed,
                "warnings": scan.warnings,
                "error": scan.error,
                "writer_version": scan.writer_version,
                "retained_prune_guarded": scan.retained_prune_guarded,
                "gone_days": scan.gone_days,
                "indexed_days": scan.indexed_days,
            })
        });
        json!({
            "database": database,
            "generation": generation,
            "build": self.build.map(|build| match build {
                IndexBuildLifecycle::Building => "building",
                IndexBuildLifecycle::Complete => "complete",
            }),
            "last_scan": last_scan,
            "classification": classification,
            "memberships_missing": self.memberships_missing,
            "stamp_error": self.stamp_error,
            "path_lookup_ready": self.path_lookup_ready,
            "files": {
                "discovered": self.discovered,
                "indexed": self.indexed,
                "current": self.current,
                "stale": self.stale.len(),
                "missing": self.missing.len(),
                "orphaned": self.orphaned.len(),
                "retained": self.retained.len(),
                "failed": self.failed.len(),
                "unattributed_failures": self.unattributed_failures,
                "ineligible_rows": self.ineligible_rows,
                "unreadable": self.unreadable.len(),
                "ineligible": self.ineligible,
            },
            "samples": {
                "stale": sample(&self.stale),
                "missing": sample(&self.missing),
                "orphaned": sample(&self.orphaned),
                "retained": sample(&self.retained),
                "failed": sample(&self.failed),
                "unreadable": sample(&self.unreadable),
            },
        })
    }

    #[must_use]
    pub fn format_human(&self) -> String {
        self.format_human_in(solstone_core_cli_copy::ENGLISH)
    }

    #[must_use]
    pub fn format_human_in(&self, locale: &str) -> String {
        let mut out = String::new();
        match &self.database {
            IndexDatabase::Absent => out.push_str(&format!(
                "{}\n",
                solstone_core_cli_copy::render_for(
                    locale,
                    "journal.cli.journal.indexer.database.absent",
                    &[]
                )
            )),
            IndexDatabase::Present => out.push_str(&format!(
                "{}\n",
                solstone_core_cli_copy::render_for(
                    locale,
                    "journal.cli.journal.indexer.database.present",
                    &[]
                )
            )),
            IndexDatabase::Unreadable(reason) => out.push_str(&format!(
                "{}\n",
                solstone_core_cli_copy::display_for(
                    locale,
                    "journal.cli.journal.indexer.database.unreadable",
                    [("reason", &(reason))]
                )
            )),
        }
        if let Some(stamp) = &self.stamp {
            let line = if stamp.writable() {
                format!(
                    "{}\n",
                    solstone_core_cli_copy::display_for(
                        locale,
                        "journal.cli.journal.indexer.generation.writable",
                        [
                            ("generation", &(stamp.effective_generation())),
                            ("known", &(INDEX_GENERATION))
                        ]
                    )
                )
            } else {
                format!(
                    "{}\n",
                    solstone_core_cli_copy::display_for(
                        locale,
                        "journal.cli.journal.indexer.generation.locked",
                        [
                            ("generation", &(stamp.effective_generation())),
                            ("known", &(INDEX_GENERATION))
                        ]
                    )
                )
            };
            out.push_str(&line);
        }
        out.push_str(&format!(
            "{}\n",
            solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.journal.indexer.database.files",
                [
                    ("discovered", &(self.discovered)),
                    ("indexed", &(self.indexed)),
                    ("current", &(self.current)),
                    ("stale", &(self.stale.len())),
                    ("missing", &(self.missing.len())),
                    ("failed", &(self.failed.len())),
                    ("orphaned", &(self.orphaned.len())),
                    ("retained", &(self.retained.len())),
                    ("ineligible_rows", &(self.ineligible_rows)),
                    ("unreadable", &(self.unreadable.len())),
                    ("ineligible", &(self.ineligible))
                ]
            )
        ));
        out.push_str(&match self.build {
            Some(IndexBuildLifecycle::Building) => format!(
                "{}\n",
                solstone_core_cli_copy::render_for(
                    locale,
                    "journal.cli.journal.indexer.build.building",
                    &[]
                )
            ),
            Some(IndexBuildLifecycle::Complete) => format!(
                "{}\n",
                solstone_core_cli_copy::render_for(
                    locale,
                    "journal.cli.journal.indexer.build.complete",
                    &[]
                )
            ),
            None => format!(
                "{}\n",
                solstone_core_cli_copy::render_for(
                    locale,
                    "journal.cli.journal.indexer.build.unknown",
                    &[]
                )
            ),
        });
        out.push_str(&match &self.classification {
            ClassificationProgress::Absent => format!(
                "{}\n",
                solstone_core_cli_copy::render_for(
                    locale,
                    "journal.cli.journal.indexer.progress.absent",
                    &[]
                )
            ),
            ClassificationProgress::Complete => format!(
                "{}\n",
                solstone_core_cli_copy::render_for(
                    locale,
                    "journal.cli.journal.indexer.progress.complete",
                    &[]
                )
            ),
            ClassificationProgress::Incomplete => format!(
                "{}\n",
                solstone_core_cli_copy::render_for(
                    locale,
                    "journal.cli.journal.indexer.progress.incomplete",
                    &[]
                )
            ),
            ClassificationProgress::Stalled { path: None } => format!(
                "{}\n",
                solstone_core_cli_copy::render_for(
                    locale,
                    "journal.cli.journal.indexer.progress.unknown",
                    &[]
                )
            ),
            ClassificationProgress::Stalled { path: Some(path) } => format!(
                "{}\n",
                solstone_core_cli_copy::display_for(
                    locale,
                    "journal.cli.journal.indexer.progress.stalled",
                    [("path", &(path))]
                )
            ),
        });
        out.push_str(&match &self.last_scan {
            Some(scan) => match (scan.full, &scan.error) {
                (true, Some(error)) => format!(
                    "{}\n",
                    solstone_core_cli_copy::display_for(
                        locale,
                        "journal.cli.journal.indexer.receipt.full.stopped",
                        [("time", &finished(scan)), ("error", &(error))]
                    )
                ),
                (true, None) => format!(
                    "{}\n",
                    solstone_core_cli_copy::display_for(
                        locale,
                        "journal.cli.journal.indexer.receipt.full.finished",
                        [
                            ("time", &finished(scan)),
                            ("indexed", &(scan.indexed)),
                            ("removed", &(scan.removed)),
                            ("failed", &(scan.failed))
                        ]
                    )
                ),
                (false, Some(error)) => format!(
                    "{}\n",
                    solstone_core_cli_copy::display_for(
                        locale,
                        "journal.cli.journal.indexer.receipt.light.stopped",
                        [("time", &finished(scan)), ("error", &(error))]
                    )
                ),
                (false, None) => format!(
                    "{}\n",
                    solstone_core_cli_copy::display_for(
                        locale,
                        "journal.cli.journal.indexer.receipt.light.finished",
                        [
                            ("time", &finished(scan)),
                            ("indexed", &(scan.indexed)),
                            ("removed", &(scan.removed)),
                            ("failed", &(scan.failed))
                        ]
                    )
                ),
            },
            None => format!(
                "{}\n",
                solstone_core_cli_copy::render_for(
                    locale,
                    "journal.cli.journal.indexer.receipt.absent",
                    &[]
                )
            ),
        });
        out
    }
}

fn finished(scan: &ScanReceipt) -> String {
    solstone_core_time::utc_minute_display(scan.finished_at_ms)
}

fn sample(paths: &BTreeSet<String>) -> Vec<&str> {
    paths
        .iter()
        .take(SAMPLE_LIMIT)
        .map(String::as_str)
        .collect()
}

/// Measure the index against the disk without changing either.
pub fn inspect_index(journal: &Path) -> Result<IndexStatus, StoreError> {
    inspect_index_in(journal, solstone_core_cli_copy::ENGLISH)
}

pub fn inspect_index_in(journal: &Path, locale: &str) -> Result<IndexStatus, StoreError> {
    let files = discover_index_status_files(journal)?;
    let mut status = IndexStatus {
        database: IndexDatabase::Absent,
        stamp: None,
        build: None,
        last_scan: None,
        classification: ClassificationProgress::Absent,
        memberships_missing: false,
        path_lookup_ready: false,
        discovered: files.len(),
        indexed: 0,
        current: 0,
        stale: BTreeSet::new(),
        missing: BTreeSet::new(),
        orphaned: BTreeSet::new(),
        retained: BTreeSet::new(),
        failed: BTreeSet::new(),
        unattributed_failures: 0,
        stamp_error: None,
        ineligible_rows: 0,
        unreadable: BTreeSet::new(),
        ineligible: 0,
    };

    let path = db_path(journal);
    let mut edge_paths = Vec::new();
    let stored = if path.is_file() && !has_sqlite_header(&path) {
        // Opening a file that is not a database, even read-only, can leave
        // sidecars beside it; a status never does.
        status.database = IndexDatabase::Unreadable(solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.journal.indexer.database.sqlite",
            &[],
        ));
        BTreeMap::new()
    } else if path.is_file() {
        match read_index(&path, &mut status, locale, &mut edge_paths) {
            Ok(stored) => {
                status.database = IndexDatabase::Present;
                stored
            }
            Err(error) => {
                status.database = IndexDatabase::Unreadable(error.cli_detail(locale));
                BTreeMap::new()
            }
        }
    } else {
        BTreeMap::new()
    };
    status.indexed = stored.len();

    // What the last scan failed on, and at which modification time. A file
    // changed since is an ordinary pending change: the next scan retries it.
    let mut failed_at = BTreeMap::new();
    if let Some(scan) = &status.last_scan {
        for failure in &scan.failures {
            if let Some(path) = &failure.path {
                failed_at.insert(path.clone(), failure.mtime);
            }
        }
        status.unattributed_failures = scan.failed.saturating_sub(failed_at.len());
    }

    for (rel, path) in &files {
        let observed = match FileStamp::observe(path, is_memory_note(rel)) {
            Ok(observed) => observed,
            // Removed since discovery: gone, as the next walk will show.
            Err(StoreError::Io(error)) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(_) => {
                if failed_at.remove(rel).is_some() {
                    status.failed.insert(rel.clone());
                } else {
                    status.unreadable.insert(rel.clone());
                }
                continue;
            }
        };
        if let Some(failed_mtime) = failed_at.remove(rel)
            && failed_mtime.is_none_or(|mtime| mtime == observed.mtime)
        {
            status.failed.insert(rel.clone());
            continue;
        }
        match stored.get(rel) {
            Some(stamp) if stamp.matches(observed) => status.current += 1,
            Some(_) if eligible(path, rel) => {
                status.stale.insert(rel.clone());
            }
            Some(_) => status.ineligible_rows += 1,
            None if eligible(path, rel) => {
                status.missing.insert(rel.clone());
            }
            None => status.ineligible += 1,
        }
    }
    // The scan's own removal rule: a light scan keeps an undiscovered row of
    // a day with no discovered file only while too many days are gone at once,
    // and never one of a deleted segment.
    let days = files
        .keys()
        .filter_map(|rel| day_of(rel))
        .collect::<BTreeSet<_>>();
    let guarded = crate::scan::GoneDays::measure(
        journal,
        stored
            .keys()
            .map(String::as_str)
            .chain(edge_paths.iter().map(String::as_str)),
        |day| days.contains(day),
    )
    .guarded();
    for rel in stored.keys() {
        if files.contains_key(rel) {
            continue;
        }
        if !guarded
            || day_of(rel).is_none_or(|day| days.contains(day))
            || in_deleted_segment(journal, rel)
        {
            status.orphaned.insert(rel.clone());
        } else {
            status.retained.insert(rel.clone());
        }
    }
    // Named files this walk does not cover (edge sources outside it, or files
    // removed since): failed until the next scan retries or forgets them.
    status
        .failed
        .extend(failed_at.into_keys().filter(|rel| !files.contains_key(rel)));
    Ok(status)
}

/// Whether the scan would give this discovered path a `files` row.
pub(crate) fn eligible(path: &Path, rel: &str) -> bool {
    if !matches!(
        resolve_content_shape(path, rel),
        ContentResolution::Indexed(_)
    ) {
        return false;
    }
    // An agent-memory note is indexed only once its original is ready; the
    // scan skips an unready one without a row.
    if is_memory_note(rel) {
        return path
            .parent()
            .is_some_and(|segment| segment.join("ready.json").is_file());
    }
    true
}

fn read_index(
    path: &Path,
    status: &mut IndexStatus,
    locale: &str,
    edge_paths: &mut Vec<String>,
) -> Result<BTreeMap<String, FileStamp>, StoreError> {
    let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    conn.execute_batch("PRAGMA query_only=ON; PRAGMA busy_timeout=5000;")?;
    // A stamp that cannot be read refuses every write, but search and the
    // file table still read: keep measuring.
    match read_stamp(&conn) {
        Ok(stamp) => status.stamp = Some(stamp),
        Err(error) => status.stamp_error = Some(error.to_string()),
    }
    status.build = read_index_build_state(&conn)?.map(|build| build.state);
    // The receipt lives in the same metadata table as the stamp.
    status.last_scan = crate::generation::read_last_scan_in(&conn, locale).unwrap_or(None);
    status.memberships_missing = classification_facets_missing(&conn)?;
    status.path_lookup_ready = chunk_path_lookup_ready(&conn)?;
    status.classification = match read_chunk_classification_backfill(&conn)? {
        None => ClassificationProgress::Absent,
        Some(backfill) if backfill.stalled => ClassificationProgress::Stalled {
            path: backfill.stalled_path,
        },
        Some(backfill) if backfill.completed => ClassificationProgress::Complete,
        Some(_) => ClassificationProgress::Incomplete,
    };
    if crate::db::sqlite_table_exists(&conn, "edge_files")? {
        let mut statement =
            conn.prepare("SELECT path FROM edge_files WHERE path NOT LIKE 'edges:%'")?;
        *edge_paths = statement
            .query_map([], |row| row.get(0))?
            .collect::<Result<_, _>>()?;
    }
    if !crate::db::sqlite_table_exists(&conn, "files")? {
        return Ok(BTreeMap::new());
    }
    load_file_stamps(&conn)
}

#[cfg(all(test, feature = "full-tests"))]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use rusqlite::Connection;

    use super::*;
    use crate::scan::scan_journal;
    use crate::test_support::reserve_temp_path;

    struct Journal(PathBuf);

    impl Journal {
        fn new(name: &str) -> Self {
            Self(reserve_temp_path(&format!(
                "solstone-core-indexer-store-status-{name}"
            )))
        }

        fn write(&self, rel: &str, text: &str) {
            let path = self.0.join(rel);
            fs::create_dir_all(path.parent().expect("parent")).expect("create parent");
            fs::write(path, text).expect("write file");
        }
    }

    impl Drop for Journal {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn status_diffs_the_index_against_the_disk_without_writing() {
        let journal = Journal::new("diff");
        journal.write("chronicle/20260717/talents/flow.md", "# Flow\n\none");
        journal.write("chronicle/20260717/talents/plan.md", "# Plan\n\none");
        journal.write("chronicle/20260717/talents/gone.md", "# Gone\n\none");

        let absent = inspect_index(&journal.0).expect("status before any index");
        assert_eq!(absent.database, IndexDatabase::Absent);
        assert_eq!(absent.missing.len(), 3);
        assert!(
            !db_path(&journal.0).exists(),
            "a status never creates the index"
        );

        scan_journal(&journal.0, true).expect("scan");
        let clean = inspect_index(&journal.0).expect("status after scan");
        assert_eq!(clean.database, IndexDatabase::Present);
        assert_eq!((clean.current, clean.pending()), (3, 0));
        assert!(clean.last_scan.as_ref().is_some_and(|scan| scan.full));

        // An index row older than its file, a new eligible file, a removed file,
        // and a discovered file the scan skips (an unusable shape sidecar).
        Connection::open(db_path(&journal.0))
            .expect("open for seeding")
            .execute(
                "UPDATE files SET mtime=0 WHERE path='20260717/talents/flow.md'",
                [],
            )
            .expect("age one row");
        journal.write("chronicle/20260717/talents/new.md", "# New\n\none");
        fs::remove_file(journal.0.join("chronicle/20260717/talents/gone.md")).expect("remove");
        journal.write(
            "chronicle/20260717/default/090000_300/talents/odd.md",
            "# Odd",
        );
        journal.write(
            "chronicle/20260717/default/090000_300/talents/shape.json",
            "not json",
        );

        let before = fs::read(db_path(&journal.0)).expect("index bytes");
        let status = inspect_index(&journal.0).expect("status");
        assert_eq!(fs::read(db_path(&journal.0)).expect("index bytes"), before);

        assert_eq!(
            status.stale.iter().collect::<Vec<_>>(),
            ["20260717/talents/flow.md"]
        );
        assert_eq!(
            status.missing.iter().collect::<Vec<_>>(),
            ["20260717/talents/new.md"]
        );
        assert_eq!(
            status.orphaned.iter().collect::<Vec<_>>(),
            ["20260717/talents/gone.md"]
        );
        assert_eq!(status.ineligible, 1);
        assert_eq!(status.current, 1);
        let json = status.to_json_value();
        assert_eq!(json["files"]["stale"], 1);
        assert_eq!(json["generation"]["generation"], 1);
    }

    /// Rewrite a file without moving its time.
    fn rewrite_at_the_same_time(journal: &Journal, rel: &str, text: impl AsRef<[u8]>) {
        let path = journal.0.join(rel);
        let modified = fs::metadata(&path)
            .and_then(|metadata| metadata.modified())
            .expect("modification time");
        fs::write(&path, text).expect("rewrite");
        fs::File::options()
            .write(true)
            .open(&path)
            .and_then(|file| file.set_modified(modified))
            .expect("restore modification time");
    }

    fn stale(journal: &Journal) -> Vec<String> {
        let status = inspect_index(&journal.0).expect("status");
        assert_eq!(status.pending(), status.stale.len());
        status.stale.into_iter().collect()
    }

    #[test]
    fn a_file_rewritten_at_another_length_is_stale_until_the_next_scan() {
        let journal = Journal::new("size");
        journal.write("chronicle/20260717/talents/flow.md", "# Flow\n\none");
        scan_journal(&journal.0, true).expect("scan");
        assert!(stale(&journal).is_empty());

        rewrite_at_the_same_time(
            &journal,
            "chronicle/20260717/talents/flow.md",
            "# Flow\n\none and more",
        );
        assert_eq!(stale(&journal), ["20260717/talents/flow.md"]);
        assert_eq!(scan_journal(&journal.0, false).expect("scan").indexed, 1);
        assert!(stale(&journal).is_empty());

        // Rewritten at another length into something the scan cannot read: what
        // the last scan failed on is named failed, not stale.
        rewrite_at_the_same_time(&journal, "chronicle/20260717/talents/flow.md", [0xff]);
        assert_eq!(scan_journal(&journal.0, false).expect("scan").failed, 1);
        let status = inspect_index(&journal.0).expect("status");
        assert_eq!((status.failed.len(), status.stale.len()), (1, 0));
    }

    /// Before sizes were kept, a row had only a time to compare.
    #[test]
    fn a_row_without_a_size_compares_on_time_alone() {
        let journal = Journal::new("no-size");
        journal.write("chronicle/20260717/talents/flow.md", "# Flow\n\none");
        scan_journal(&journal.0, true).expect("scan");
        rewrite_at_the_same_time(
            &journal,
            "chronicle/20260717/talents/flow.md",
            "# Flow\n\none and more",
        );
        let conn = Connection::open(db_path(&journal.0)).expect("open");
        conn.execute("UPDATE files SET size = NULL", [])
            .expect("clear sizes");
        assert!(stale(&journal).is_empty());

        conn.execute("ALTER TABLE files DROP COLUMN size", [])
            .expect("an index from before the column");
        let status = inspect_index(&journal.0).expect("status");
        assert_eq!(status.database, IndexDatabase::Present);
        assert_eq!((status.current, status.pending()), (1, 0));
        assert!(!crate::db::files_has_column(&conn, "size").expect("columns"));
    }

    /// A ledger's stamp keeps nanoseconds. An agent-memory note's has no size,
    /// and its time is the newest of the note and its sidecars.
    #[test]
    fn ledgers_and_memory_notes_compare_their_own_stamps() {
        let journal = Journal::new("own-stamps");
        let set = |rel: &str, seconds, nanos| {
            let time = std::time::UNIX_EPOCH + std::time::Duration::new(seconds, nanos);
            fs::File::options()
                .write(true)
                .open(journal.0.join("chronicle").join(rel))
                .and_then(|file| file.set_modified(time))
                .expect("set modification time");
        };
        let ledger = "20260717/default/090000_300/transaction_rows.jsonl";
        journal.write(&format!("chronicle/{ledger}"), "{}\n");
        set(ledger, 1_784_000_000, 100);
        let memory = format!("20260717/agent-memory-{}/100000_300", "a".repeat(64));
        let (note, ready) = (format!("{memory}/note.txt"), format!("{memory}/ready.json"));
        journal.write(&format!("chronicle/{note}"), "short");
        journal.write(&format!("chronicle/{ready}"), "{}");
        set(&note, 1_784_000_000, 0);
        set(&ready, 1_784_000_060, 0);
        // The rows a scan stores for them.
        let conn = crate::db::open_index(&journal.0).expect("create index");
        conn.execute(
            "INSERT INTO files(path, mtime, size)
             VALUES (?1, 1784000000000000100, 3), (?2, 1784000060, NULL)",
            [ledger, note.as_str()],
        )
        .expect("seed rows");
        drop(conn);
        assert_eq!(inspect_index(&journal.0).expect("status").current, 2);

        rewrite_at_the_same_time(&journal, &format!("chronicle/{note}"), "a longer note");
        assert_eq!(inspect_index(&journal.0).expect("status").current, 2);

        // Edited again within the second, at the same length.
        set(ledger, 1_784_000_000, 900);
        assert_eq!(stale(&journal), [ledger]);
    }

    #[test]
    fn status_separates_what_the_next_scan_repairs_from_what_it_never_will() {
        let journal = Journal::new("repairs");
        journal.write("chronicle/20260717/talents/flow.md", "# Flow\n\none");
        journal.write("chronicle/20260718/talents/solo.md", "# Solo\n\none");
        journal.write(
            "chronicle/20260717/default/090000_300/talents/odd.md",
            "# Odd",
        );
        let bad = journal.0.join("chronicle/20260717/talents/bad.md");
        fs::write(&bad, [0xff]).expect("write invalid utf8");
        journal.write("chronicle/20260717/talents/later.md", "# Later\n\none");
        scan_journal(&journal.0, false).expect("scan");
        // An indexed file rewritten into something the scan cannot read keeps
        // its old row and old mtime: named failed, not stale.
        fs::write(
            journal.0.join("chronicle/20260717/talents/later.md"),
            [0xff],
        )
        .expect("rewrite as invalid utf8");
        let row = Connection::open(db_path(&journal.0)).expect("open");
        row.execute(
            "UPDATE files SET mtime=0 WHERE path='20260717/talents/later.md'",
            [],
        )
        .expect("make the row older than the file");
        drop(row);

        // A removed day: one gone of two is not a disk going away, so a light
        // scan removes its rows. A file the scan could not index: named by the
        // receipt. A row whose file is no longer indexable.
        fs::remove_file(journal.0.join("chronicle/20260718/talents/solo.md")).expect("remove");
        scan_journal(&journal.0, false).expect("light scan removes the day's rows");
        journal.write(
            "chronicle/20260717/default/090000_300/talents/shape.json",
            "not json",
        );
        let conn = Connection::open(db_path(&journal.0)).expect("open for seeding");
        conn.execute(
            "REPLACE INTO files(path, mtime) VALUES ('20260717/default/090000_300/talents/odd.md', 0)",
            [],
        )
        .expect("seed a row for the now-unindexable file");
        drop(conn);

        let status = inspect_index(&journal.0).expect("status");
        assert!(status.retained.is_empty());
        assert!(status.orphaned.is_empty());
        assert_eq!(
            status.failed.iter().collect::<Vec<_>>(),
            ["20260717/talents/bad.md", "20260717/talents/later.md"]
        );
        assert!(status.missing.is_empty());
        assert_eq!(status.ineligible_rows, 1);
        assert!(status.stale.is_empty());
        assert_eq!(status.pending(), 0);

        // Fixed since they failed: pending again, and the next scan clears them.
        // (Modification times are whole seconds, so the fix moves them.)
        for rel in ["talents/bad.md", "talents/later.md"] {
            journal.write(&format!("chronicle/20260717/{rel}"), "# Fixed\n\nfixed");
            fs::File::options()
                .write(true)
                .open(journal.0.join(format!("chronicle/20260717/{rel}")))
                .expect("open fixed file")
                .set_modified(std::time::SystemTime::now() + std::time::Duration::from_secs(10))
                .expect("move its modification time");
        }
        let fixed = inspect_index(&journal.0).expect("status after the fix");
        assert!(fixed.failed.is_empty());
        assert_eq!(fixed.pending(), 2);
        scan_journal(&journal.0, false).expect("scan after the fix");
        let clean = inspect_index(&journal.0).expect("status after the scan");
        assert!(clean.failed.is_empty());
        assert_eq!(clean.pending(), 0);
        let receipt = clean.last_scan.expect("receipt");
        assert!(receipt.failures.is_empty() && receipt.error.is_none());
    }

    #[test]
    fn every_failure_a_scan_counts_is_one_the_status_reports() {
        let journal = Journal::new("edge-failure");
        journal.write("chronicle/20260717/talents/flow.md", "# Flow\n\none");
        // An observation whose relation note is an object fails edge extraction.
        journal.write(
            "facets/work/entities/source/observations.jsonl",
            r#"{"observed_at":1777556100000,"source_day":"20260430","relation":{"kind":"works-with","target_entity_id":"other","target_name":"Other","note":{"bad":true}}}
"#,
        );
        let report = scan_journal(&journal.0, true).expect("scan");
        assert_eq!(report.failed, 1);
        assert_eq!(report.failed, report.failures.len());
        let status = inspect_index(&journal.0).expect("status");
        assert_eq!(
            status.failed.iter().collect::<Vec<_>>(),
            ["facets/work/entities/source/observations.jsonl"]
        );
        assert_eq!(status.unattributed_failures, 0);
    }

    #[test]
    fn a_scan_that_stops_leaves_a_receipt_naming_why() {
        let journal = Journal::new("stopped");
        journal.write("chronicle/20260717/talents/flow.md", "# Flow\n\none");
        scan_journal(&journal.0, true).expect("scan");
        // A storage failure during repair stops the scan and leaves a receipt.
        Connection::open(db_path(&journal.0))
            .expect("open")
            .execute_batch("DROP TABLE chunk_classification_facets; CREATE TRIGGER refuse_repair BEFORE DELETE ON chunk_classification BEGIN SELECT RAISE(ABORT,'injected membership repair failure'); END;")
            .expect("drop memberships");
        assert!(scan_journal(&journal.0, false).is_err());
        let status = inspect_index(&journal.0).expect("status");
        let scan = status.last_scan.expect("receipt");
        assert!(!scan.full);
        assert!(
            scan.error
                .is_some_and(|error| error.contains("membership repair failure"))
        );
    }

    #[test]
    fn a_file_that_is_not_a_database_is_reported_unreadable_and_left_alone() {
        let journal = Journal::new("not-a-database");
        journal.write("indexer/journal.sqlite", "not a database");
        let status = inspect_index(&journal.0).expect("status");
        assert!(matches!(status.database, IndexDatabase::Unreadable(_)));
        let mut names = fs::read_dir(journal.0.join("indexer"))
            .expect("index dir")
            .map(|entry| entry.expect("entry").file_name())
            .collect::<Vec<_>>();
        names.sort();
        assert_eq!(names, ["journal.sqlite"]);
    }
}

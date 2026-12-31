// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#![allow(clippy::disallowed_methods, clippy::disallowed_types)]

use super::*;
use crate::db::{db_path, open_index};
use crate::scan::{scan_journal, with_reconcile_stat_error};
use solstone_core_journal_io::locking::hold_lock;
use std::path::PathBuf;

struct Journal(PathBuf);
impl Journal {
    fn new() -> Self {
        let root = crate::test_support::reserve_temp_path("index-todo");
        fs::create_dir_all(root.join("config")).unwrap();
        fs::write(
            root.join("config/journal.json"),
            r#"{"identity":{"timezone":"UTC"}}"#,
        )
        .unwrap();
        Self(root)
    }
    fn path(&self) -> &Path {
        &self.0
    }
    fn save(&self, rel: &str, text: &str) -> PathBuf {
        let path = solstone_core_format::paths::resolve_journal_path(self.path(), rel).unwrap();
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, text).unwrap();
        path
    }
}
impl Drop for Journal {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

const NOTE: &str = "20260101/desktop/120000_300/talents/activity.md";

/// Index text under a path the way a writer does, file or no file.
fn seed_text(conn: &rusqlite::Connection, path: &str, text: &str) {
    conn.execute(
        "INSERT INTO chunks(content,path) VALUES (?,?)",
        [text, path],
    )
    .unwrap();
    crate::chunk_sources::record_chunk_source(conn, None, Some(path), None).unwrap();
}

#[test]
fn screen_text_path_hints_build_timed_pins_and_remove_all_derived_rows() {
    let journal = Journal::new();
    let rel = "20260101/desktop/120000_300/talents/screen_text.md";
    let source = journal.save(
        rel,
        "# screen text\n\n## 00:12 · terminal\n- queued literal\n",
    );
    let lease = hold_lock(db_path(journal.path()), Default::default()).unwrap();
    enqueue_path(journal.path(), &source).unwrap();
    assert!(!db_path(journal.path()).exists());
    assert_eq!(inspect(journal.path()).unwrap().keys, [rel]);
    drop(lease);

    let report = drain_now(journal.path()).unwrap();
    assert_eq!((report.processed, report.failed), (1, 0));
    let conn = open_index(journal.path()).unwrap();
    let category: String = conn
        .query_row(
            "SELECT category FROM chunk_classification WHERE path=?",
            [rel],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(category, "screen_text");
    let offset_ms: i64 = conn
        .query_row(
            "SELECT offset_ms FROM chunk_group_offset WHERE path=?",
            [rel],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(offset_ms, 12_000);
    assert!(crate::screen_text_source_current(&conn, journal.path(), rel).unwrap());
    drop(conn);

    fs::remove_file(&source).unwrap();
    enqueue_path(journal.path(), &source).unwrap();
    assert_eq!(drain_now(journal.path()).unwrap().failed, 0);
    let conn = open_index(journal.path()).unwrap();
    for table in [
        "files",
        "chunks",
        "chunk_classification",
        "chunk_group_offset",
        "screen_text_source",
    ] {
        let remaining: i64 = conn
            .query_row(
                &format!("SELECT count(*) FROM {table} WHERE path=?"),
                [rel],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(remaining, 0, "removal retained rows in {table}");
    }
}

#[test]
fn observation_save_and_removal_queue_without_the_index_writer() {
    let journal = Journal::new();
    journal.save("facets/work/entities/alice/entity.json", "{}");
    let rel = "facets/work/entities/alice/observations.jsonl";
    let lease = hold_lock(db_path(journal.path()), Default::default()).unwrap();
    solstone_core_entity::apply_observation_change(
        journal.path(),
        "work",
        "alice",
        solstone_core_entity::ObservationChange::Append {
            content: "kestrel observation".into(),
            source_day: None,
            relation: None,
            actor: "fixture",
        },
    )
    .unwrap();
    assert_eq!(
        inspect(journal.path()).unwrap().keys,
        ["@entity-search", rel]
    );
    assert!(!db_path(journal.path()).exists());
    drop(lease);
    assert_eq!(drain_now(journal.path()).unwrap().failed, 0);
    // The entity change queued its connections refresh for the next drain.
    assert_eq!(drain_now(journal.path()).unwrap().failed, 0);
    assert!(
        chunks(journal.path(), rel)
            .iter()
            .any(|text| text.contains("kestrel"))
    );
    let check = scan_journal(journal.path(), false).unwrap();
    assert_eq!((check.indexed, check.removed), (0, 0));
    let lease = hold_lock(db_path(journal.path()), Default::default()).unwrap();
    solstone_core_entity::apply_observation_change(
        journal.path(),
        "work",
        "alice",
        solstone_core_entity::ObservationChange::RemoveFile,
    )
    .unwrap();
    assert_eq!(
        inspect(journal.path()).unwrap().keys,
        ["@entity-search", rel]
    );
    drop(lease);
    assert_eq!(drain_now(journal.path()).unwrap().failed, 0);
    assert!(chunks(journal.path(), rel).is_empty());
    let check = scan_journal(journal.path(), false).unwrap();
    assert_eq!((check.indexed, check.removed), (0, 0));
}

fn listed(journal: &Path) -> Vec<Entry> {
    entry_paths(&root(journal))
        .unwrap()
        .iter()
        .filter_map(|p| read_entry(p, false).unwrap())
        .collect()
}

fn chunks(journal: &Path, path: &str) -> Vec<String> {
    let conn = open_index(journal).unwrap();
    conn.prepare("SELECT content FROM chunks WHERE path=? ORDER BY content")
        .unwrap()
        .query_map([path], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

#[test]
fn a_missing_index_queues_the_full_pass_that_builds_it() {
    let journal = Journal::new();
    // Nothing to index: nothing is queued and no index is made.
    assert!(!queue_build_if_absent(journal.path()).unwrap());
    assert!(listed(journal.path()).is_empty());
    journal.save(NOTE, "the kestrel came back");
    journal.save(
        "20260102/desktop/120000_300/talents/activity.md",
        "a second day",
    );
    assert!(queue_build_if_absent(journal.path()).unwrap());
    assert_eq!(
        inspect(journal.path()).unwrap().keys,
        [Token::ScanFull.key()]
    );
    // Listed once, however often it is asked.
    assert!(!queue_build_if_absent(journal.path()).unwrap());
    assert_eq!(listed(journal.path()).len(), 1);
    assert!(has_due(journal.path(), now_ms()).unwrap());

    assert_eq!(drain_now(journal.path()).unwrap().failed, 0);
    assert!(listed(journal.path()).is_empty());
    assert!(!chunks(journal.path(), NOTE).is_empty());
    assert!(
        !chunks(
            journal.path(),
            "20260102/desktop/120000_300/talents/activity.md"
        )
        .is_empty()
    );
    assert!(!queue_build_if_absent(journal.path()).unwrap());

    // Gone again, it is built again.
    fs::remove_file(db_path(journal.path())).unwrap();
    assert!(queue_build_if_absent(journal.path()).unwrap());
}

#[test]
fn enqueue_does_not_wait_on_sqlite_and_resaves_preserve_retry_state() {
    let journal = Journal::new();
    let source = journal.save(NOTE, "a kestrel meeting");
    let lease = hold_lock(db_path(journal.path()), LockOptions::default()).unwrap();
    enqueue_path(journal.path(), &source).unwrap();
    assert!(
        !db_path(journal.path()).exists(),
        "enqueue must not open SQLite"
    );
    let mut entry = listed(journal.path()).pop().unwrap();
    assert_eq!(entry.key, NOTE);
    entry.attempts = 2;
    entry.not_before_ms = now_ms() + RETRY_MS;
    rewrite(&root(journal.path()).join(entry.filename()), &entry).unwrap();
    enqueue_path(journal.path(), Path::new(NOTE)).unwrap();
    assert_eq!(listed(journal.path()), vec![entry]);
    drop(lease);
    let report = drain_now(journal.path()).unwrap();
    assert_eq!(report.processed, 1);
    assert_eq!(report.failed, 0);
    assert!(!chunks(journal.path(), NOTE).is_empty());
    let scan = scan_journal(journal.path(), false).unwrap();
    assert_eq!((scan.indexed, scan.removed), (0, 0));
}

#[test]
fn a_corrupt_existing_hint_cannot_report_enqueue_success() {
    let journal = Journal::new();
    enqueue_path(journal.path(), Path::new(NOTE)).unwrap();
    let entry = listed(journal.path()).pop().unwrap();
    let path = root(journal.path()).join(entry.filename());
    fs::write(&path, b"{").unwrap();
    assert_eq!(
        enqueue_path(journal.path(), Path::new(NOTE))
            .unwrap_err()
            .kind(),
        io::ErrorKind::InvalidData
    );
    assert_eq!(fs::read(path).unwrap(), b"{");
}

#[test]
fn removal_reports_a_failed_enqueue_after_the_content_is_gone() {
    let journal = Journal::new();
    journal.save(NOTE, "owner content");
    let target = solstone_core_retention::Target {
        day: "20260101".into(),
        stream: "desktop".into(),
        dir: "120000_300".into(),
    };
    let outcome = solstone_core_retention::door::remove_segments(
        journal.path(),
        &[target],
        "2026-01-02T00:00:00Z",
        solstone_core_retention::tombstone::RemovalReason::OwnerSegmentDelete,
        "fixture",
    );
    assert!(
        !outcome.removed_paths().collect::<Vec<_>>().is_empty(),
        "{outcome:?}"
    );
    assert!(!journal.path().join("chronicle").join(NOTE).exists());
    fs::create_dir_all(journal.path().join("indexer")).unwrap();
    fs::write(journal.path().join("indexer/todo"), "blocked directory").unwrap();
    let error = solstone_core_retention::door::notify_index(
        &crate::retention::RetentionIndex::new(journal.path()),
        &outcome,
    )
    .unwrap_err();
    assert!(error.reason.contains("could not be queued"));
}

#[test]
fn deletion_prunes_every_family_both_path_shapes_and_only_the_directory_prefix() {
    let journal = Journal::new();
    let source = journal.save(NOTE, "removed kestrel");
    let sibling = NOTE.replace("120000_300/", "120000_3000/");
    let sibling_file = journal.save(&sibling, "retained osprey");
    enqueue_path(journal.path(), &source).unwrap();
    enqueue_path(journal.path(), &sibling_file).unwrap();
    assert_eq!(drain_now(journal.path()).unwrap().failed, 0);
    {
        let conn = open_index(journal.path()).unwrap();
        for path in [NOTE.to_owned(), format!("chronicle/{NOTE}")] {
            conn.execute(
                "INSERT INTO files(path,mtime) VALUES (?1,0) ON CONFLICT(path) DO NOTHING",
                [&path],
            )
            .unwrap();
            seed_text(&conn, &path, "old alternate shape");
            conn.execute("INSERT INTO edge_files(path,mtime) VALUES (?1,0)", [&path])
                .unwrap();
            conn.execute("INSERT INTO edges(src,dst,kind,directed,source,path,weight) VALUES ('a','b','cooccur',0,'fixture',?1,1)", [&path]).unwrap();
        }
    }
    let lease = hold_lock(db_path(journal.path()), Default::default()).unwrap();
    let removed = solstone_core_retention::door::remove_segments(
        journal.path(),
        &[solstone_core_retention::Target {
            day: "20260101".into(),
            stream: "desktop".into(),
            dir: "120000_300".into(),
        }],
        "2026-01-02T00:00:00Z",
        solstone_core_retention::tombstone::RemovalReason::OwnerSegmentDelete,
        "fixture",
    );
    solstone_core_retention::door::notify_index(
        &crate::retention::RetentionIndex::new(journal.path()),
        &removed,
    )
    .unwrap();
    let mut expected = removed
        .removed_paths()
        .map(|path| {
            path.as_str()
                .strip_prefix("chronicle/")
                .unwrap_or(path.as_str())
                .to_owned()
        })
        .collect::<Vec<_>>();
    expected.sort();
    expected.dedup();
    assert!(!expected.is_empty());
    assert_eq!(inspect(journal.path()).unwrap().keys, expected);
    drop(lease);
    assert_eq!(drain_now(journal.path()).unwrap().failed, 0);
    let conn = open_index(journal.path()).unwrap();
    for table in [
        "chunks",
        "files",
        "memory_originals",
        "edges",
        "edge_files",
        "chunk_classification",
        "chunk_sources",
    ] {
        let count: i64 = conn
            .query_row(
                &format!("SELECT count(*) FROM {table} WHERE path=?1 OR path=?2"),
                [NOTE, &format!("chronicle/{NOTE}")],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(count, 0, "stale {table} rows");
    }
    assert!(!chunks(journal.path(), &sibling).is_empty());
    let check = scan_journal(journal.path(), false).unwrap();
    assert_eq!((check.indexed, check.removed), (0, 0));
}

#[test]
fn a_recreated_path_is_indexed_and_a_present_directory_drops_only_missing_children() {
    let journal = Journal::new();
    let source = journal.save(NOTE, "old kestrel");
    enqueue_path(journal.path(), &source).unwrap();
    drain_now(journal.path()).unwrap();
    fs::remove_file(&source).unwrap();
    enqueue_path(journal.path(), &source).unwrap();
    fs::write(&source, "new osprey").unwrap();
    drain_now(journal.path()).unwrap();
    assert!(
        chunks(journal.path(), NOTE)
            .iter()
            .any(|text| text.contains("new osprey"))
    );
    fs::remove_file(&source).unwrap();
    let other = NOTE.replace("activity.md", "brief.md");
    journal.save(&other, "heron notes");
    enqueue_path(journal.path(), Path::new("20260101/desktop/120000_300")).unwrap();
    drain_now(journal.path()).unwrap();
    assert!(chunks(journal.path(), NOTE).is_empty());
    assert!(!chunks(journal.path(), &other).is_empty());
}

#[test]
fn directory_retries_then_prunes_declined_and_missing_paths_in_one_pass() {
    let journal = Journal::new();
    let directory = "facets/work/entities";
    let declined = format!("{directory}/aux_%.lock");
    let gone = format!("chronicle/{directory}/gone.lock");
    let retained = format!("{directory}/.staging/preserved");
    journal.save(&declined, "lock");
    journal.save(&retained, "outside discovery");
    for i in 0..16 {
        journal.save(&format!("{directory}/extra-{i}.lock"), "lock");
    }
    let conn = open_index(journal.path()).unwrap();
    for path in [&declined, &gone, &retained] {
        seed_text(&conn, path, "text with no file row");
    }
    // The one-time check for old segment rows, which reads all of `chunks`.
    crate::db::write_segment_aggregate_migration(&conn, "", true).unwrap();
    drop(conn);
    enqueue_path(journal.path(), Path::new(directory)).unwrap();
    let checks = std::cell::Cell::new(0);
    let stopped = drain_with_checkpoint(journal.path(), DrainOptions::default(), &|| {
        if root(journal.path())
            .join("claimed")
            .read_dir()
            .is_ok_and(|mut claims| claims.next().is_some())
        {
            checks.set(checks.get() + 1);
        }
        if checks.get() >= 4 {
            Err("test stop".into())
        } else {
            Ok(())
        }
    })
    .unwrap();
    assert!(stopped.timed_out);
    assert_eq!(listed(journal.path())[0].attempts, 0);
    let note = journal.save(NOTE, "resume kestrel");
    enqueue_path(journal.path(), &note).unwrap();
    let (report, sql) = crate::db::statement_log::capture(|| drain_now(journal.path()).unwrap());
    assert_eq!(
        (report.processed, report.failed, report.remaining.keys.len()),
        (2, 0, 0)
    );
    assert!(chunks(journal.path(), &declined).is_empty());
    assert!(chunks(journal.path(), &gone).is_empty());
    assert_eq!(chunks(journal.path(), &retained).len(), 1);
    assert!(
        chunks(journal.path(), NOTE)
            .iter()
            .any(|s| s.contains("resume kestrel"))
    );
    let conn = open_index(journal.path()).unwrap();
    assert_eq!(
        crate::db::statement_log::whole_reads(&conn, &sql, &PRUNED_TABLES),
        Vec::<String>::new()
    );
}

const PRUNED_TABLES: [&str; 14] = [
    "chunk_sources",
    "activity_provenance",
    "activity_membership",
    "calendar_notes",
    "calendar_hits",
    "chunk_classification_facets",
    "chunk_classification",
    "memory_originals",
    "chunk_group_offset",
    "screen_text_source",
    "edges",
    "edge_lookups",
    "edge_files",
    "files",
];

#[test]
fn queued_removals_cost_the_same_however_large_the_index_is() {
    let journal = Journal::new();
    let kept = journal.save(&NOTE.replace("120000", "130000"), "retained heron");
    let removed = journal.save(NOTE, "removed kestrel");
    let folder = "20260101/desktop/140000_300";
    let inside = journal.save(&format!("{folder}/talents/brief.md"), "folder osprey");
    for path in [&kept, &removed, &inside] {
        enqueue_path(journal.path(), path).unwrap();
    }
    assert_eq!(drain_now(journal.path()).unwrap().processed, 3);

    // Text indexed under paths that hold nothing to index any more: one queued
    // by itself, and several inside a folder that is still there.
    let alone = "facets/home/entities/alone.lock";
    let present = "facets/work/entities";
    let children = ["a.lock", "b.lock", "gone-a.md", "gone-b.md"].map(|c| format!("{present}/{c}"));
    for path in [alone, &children[0], &children[1]] {
        journal.save(path, "lock");
    }
    let conn = open_index(journal.path()).unwrap();
    for path in children.iter().map(String::as_str).chain([alone]) {
        seed_text(&conn, path, "stale plover");
    }
    let matches = |word: &str| -> i64 {
        conn.query_row(
            "SELECT count(*) FROM chunks WHERE chunks MATCH ?",
            [word],
            |row| row.get(0),
        )
        .unwrap()
    };
    assert_eq!(matches("kestrel"), 1);
    assert_eq!(matches("osprey"), 1);
    assert_eq!(matches("plover"), 5);

    fs::remove_file(&removed).unwrap();
    fs::remove_dir_all(inside.parent().unwrap().parent().unwrap()).unwrap();
    let never_held = "20260101/desktop/150000_300/talents/activity.md";
    for path in [NOTE, folder, never_held, alone, present] {
        enqueue_path(journal.path(), Path::new(path)).unwrap();
    }
    let (report, sql) = crate::db::statement_log::capture(|| drain_now(journal.path()).unwrap());
    assert_eq!((report.processed, report.failed), (5, 0));
    for word in ["kestrel", "osprey", "plover"] {
        assert_eq!(matches(word), 0, "{word} is still found");
    }
    assert_eq!(matches("heron"), 1);
    assert_eq!(
        crate::db::statement_log::whole_reads(&conn, &sql, &PRUNED_TABLES),
        Vec::<String>::new()
    );

    // The check sees the reads it is here to keep out.
    let whole = [
        "SELECT c.rowid FROM chunks AS c WHERE c.path='a'",
        "SELECT c.rowid FROM chunks AS c WHERE c.path='a' ORDER BY c.rowid DESC",
        "SELECT s.rowid FROM chunk_sources AS s WHERE s.path LIKE 'a%'",
    ]
    .map(str::to_owned);
    assert_eq!(
        crate::db::statement_log::whole_reads(&conn, &whole, &PRUNED_TABLES),
        whole
    );
}

#[test]
fn a_removal_leaves_a_row_an_older_writer_filed_under_another_path() {
    let journal = Journal::new();
    let source = journal.save(NOTE, "current kestrel");
    enqueue_path(journal.path(), &source).unwrap();
    drain_now(journal.path()).unwrap();
    // A writer from before the path lookup gave this file a row id the lookup
    // still lists under a file that is gone.
    let gone = NOTE.replace("activity.md", "gone.md");
    let conn = open_index(journal.path()).unwrap();
    conn.execute(
        "UPDATE chunk_sources SET path=? WHERE path=?",
        [&gone, NOTE],
    )
    .unwrap();
    conn.execute_batch(
        "INSERT OR IGNORE INTO activity_membership SELECT rowid,0 FROM chunks;
         INSERT OR IGNORE INTO activity_provenance SELECT rowid,zeroblob(32),0 FROM chunks;",
    )
    .unwrap();
    let rows = || {
        [
            "chunks",
            "chunk_sources",
            "activity_membership",
            "activity_provenance",
        ]
        .map(|table| {
            conn.query_row(&format!("SELECT count(*) FROM {table}"), [], |row| {
                row.get::<_, i64>(0)
            })
            .unwrap()
        })
    };
    let before = rows();
    assert!(before.iter().all(|count| *count > 0), "{before:?}");
    enqueue_path(journal.path(), Path::new(&gone)).unwrap();
    assert_eq!(drain_now(journal.path()).unwrap().processed, 1);
    assert_eq!(rows(), before);
    assert!(!chunks(journal.path(), NOTE).is_empty());
}

/// A stopped facet merge leaves copies of a facet in dot folders, and a merge
/// of two people queues what it changed there too.
#[test]
fn a_queued_path_in_a_dot_folder_adds_nothing() {
    let journal = Journal::new();
    let note = "{\"content\":\"a note\",\"observed_at\":1}\n";
    let scratch = "facets/.facet-merge-a.source/entities/bob";
    let copied = format!("{scratch}/observations.jsonl");
    let live = "facets/work/entities/bob/observations.jsonl";
    for rel in [copied.as_str(), live] {
        journal.save(rel, note);
    }
    for rel in [scratch, copied.as_str(), live] {
        enqueue_path(journal.path(), Path::new(rel)).unwrap();
    }
    let report = drain_now(journal.path()).unwrap();
    assert_eq!((report.processed, report.failed), (3, 0));
    assert_eq!(chunks(journal.path(), live).len(), 1);
    assert_eq!(chunks(journal.path(), &copied), Vec::<String>::new());
}

#[test]
fn a_directory_replaced_by_a_file_retires_its_old_search_results() {
    let old = format!("{NOTE}/old.md");
    let sibling = NOTE.replace("activity.md", "brief.md");
    let parent = Path::new(NOTE).parent().unwrap();
    for hint in [Path::new(&old), parent] {
        let journal = Journal::new();
        let replacement = journal.save(NOTE, "replacement kestrel");
        let alternate = replacement.with_file_name("Activity.md");
        let distinct = !alternate.try_exists().unwrap();
        let alternate_child = format!(
            "{}/old.md/.private/keep",
            NOTE.replace("activity.md", "Activity.md")
        );
        if distinct {
            journal.save(&alternate_child, "case-distinct sibling");
        }
        // Give the directory sweep more than one path to remove.
        journal.save(&NOTE.replace("activity.md", "scratch_%.lock"), "unindexed");
        let control = journal.save(&sibling, "retained heron");
        enqueue_path(journal.path(), &control).unwrap();
        if hint != parent {
            enqueue_path(journal.path(), &replacement).unwrap();
        }
        drain_now(journal.path()).unwrap();
        assert_eq!(chunks(journal.path(), NOTE).is_empty(), hint == parent);
        let cached = open_index(journal.path()).unwrap();
        seed_text(&cached, &old, "old result");
        let legacy = format!("chronicle/{old}");
        seed_text(&cached, &legacy, "prefixed result");
        if distinct || hint == parent {
            seed_text(&cached, &alternate_child, "alternate spelling");
        }
        drop(cached);
        assert_eq!(chunks(journal.path(), &old), ["old result"]);

        enqueue_path(journal.path(), hint).unwrap();
        let report = drain_now(journal.path()).unwrap();
        assert_eq!(
            (report.processed, report.failed, report.remaining.keys.len()),
            (1, 0, 0),
            "{hint:?}"
        );
        assert!(chunks(journal.path(), &legacy).is_empty());
        assert_eq!(
            !chunks(journal.path(), &alternate_child).is_empty(),
            distinct
        );
        assert!(chunks(journal.path(), &old).is_empty());
        assert!(
            chunks(journal.path(), NOTE)
                .iter()
                .any(|s| s.contains("replacement kestrel"))
        );
        assert!(
            chunks(journal.path(), &sibling)
                .iter()
                .any(|s| s.contains("retained heron"))
        );
    }
}

#[test]
fn a_directory_sweep_keeps_unreadable_cached_children_for_retry() {
    let journal = Journal::new();
    let source = journal.save(NOTE, "cached kestrel");
    enqueue_path(journal.path(), &source).unwrap();
    drain_now(journal.path()).unwrap();
    fs::remove_file(&source).unwrap();
    enqueue_path(journal.path(), Path::new(NOTE).parent().unwrap()).unwrap();
    let report = with_reconcile_stat_error(&source, io::ErrorKind::PermissionDenied, || {
        drain_now(journal.path()).unwrap()
    });
    assert_eq!(report.failed, 1);
    assert_eq!(listed(journal.path())[0].attempts, 1);
    assert!(!chunks(journal.path(), NOTE).is_empty());
    assert_eq!(drain_now(journal.path()).unwrap().processed, 1);
    assert!(chunks(journal.path(), NOTE).is_empty());
}

#[test]
fn failed_deletion_below_a_file_survives_until_cleanup_commits() {
    let journal = Journal::new();
    let source = journal.save(NOTE, "old kestrel");
    enqueue_path(journal.path(), &source).unwrap();
    drain_now(journal.path()).unwrap();
    let parent = source.parent().unwrap();
    fs::remove_dir_all(parent).unwrap();
    fs::write(parent, "replacement file").unwrap();
    enqueue_path(journal.path(), &source).unwrap();
    let db = open_index(journal.path()).unwrap();
    db.execute_batch("CREATE TRIGGER refuse_delete BEFORE DELETE ON files BEGIN SELECT RAISE(ABORT,'fixture deletion refusal'); END;").unwrap();
    for _ in 0..3 {
        assert_eq!(drain_now(journal.path()).unwrap().failed, 1);
    }
    let status = inspect(journal.path()).unwrap();
    assert_eq!(
        (status.failed_deletions, status.keys),
        (1, vec![NOTE.to_owned()])
    );
    assert_eq!(listed(journal.path())[0].attempts, 3);
    assert!(!chunks(journal.path(), NOTE).is_empty());
    db.execute_batch("DROP TRIGGER refuse_delete").unwrap();
    assert_eq!(drain_now(journal.path()).unwrap().processed, 1);
    assert_eq!(inspect(journal.path()).unwrap().failed_deletions, 0);
    assert!(chunks(journal.path(), NOTE).is_empty());
}

#[test]
fn non_notfound_stat_errors_keep_rows_then_drop_as_a_present_file_after_three_tries() {
    let journal = Journal::new();
    let source = journal.save(NOTE, "kestrel retained");
    enqueue_path(journal.path(), &source).unwrap();
    drain_now(journal.path()).unwrap();
    enqueue_path(journal.path(), &source).unwrap();
    for attempt in 1..=3 {
        let report = with_reconcile_stat_error(&source, io::ErrorKind::PermissionDenied, || {
            drain_now(journal.path()).unwrap()
        });
        assert_eq!(report.failed, 1);
        assert!(!chunks(journal.path(), NOTE).is_empty());
        if attempt < 3 {
            assert_eq!(listed(journal.path())[0].attempts, attempt);
        }
    }
    assert!(listed(journal.path()).is_empty());
    assert_eq!(inspect(journal.path()).unwrap().failed_deletions, 0);
    let logs = journal
        .path()
        .join("chronicle")
        .join(solstone_core_time::day_key(
            jiff::ZonedDateTime::now().date(),
        ))
        .join("health/indexer.jsonl");
    let events = fs::read_to_string(logs).unwrap();
    assert!(events.contains("injected source stat error"));
    assert_eq!(
        events
            .lines()
            .filter(|line| line.contains("\"outcome\":\"failed\""))
            .count(),
        3
    );
}

#[test]
fn failed_invalidation_keeps_the_last_attempt_unclaimed() {
    let journal = Journal::new();
    let source = journal.save(NOTE, "cached kestrel");
    scan_journal(journal.path(), false).unwrap();
    enqueue_path(journal.path(), &source).unwrap();
    let mut entry = listed(journal.path()).pop().unwrap();
    entry.attempts = 2;
    rewrite(&root(journal.path()).join(entry.filename()), &entry).unwrap();
    let conn = open_index(journal.path()).unwrap();
    conn.execute_batch("CREATE TRIGGER refuse_invalidation BEFORE UPDATE OF mtime ON files BEGIN SELECT RAISE(ABORT, 'fixture metadata failure'); END").unwrap();
    assert!(drain_now(journal.path()).is_err());
    assert_eq!(listed(journal.path()), [entry]);
    assert_eq!(inspect(journal.path()).unwrap().claimed, 0);
    assert!(!chunks(journal.path(), NOTE).is_empty());
    conn.execute_batch("DROP TRIGGER refuse_invalidation")
        .unwrap();
    assert_eq!(drain_now(journal.path()).unwrap().processed, 1);
    assert!(listed(journal.path()).is_empty());
}

#[test]
fn failed_deletions_survive_three_tries_and_an_empty_day_catch_all() {
    let journal = Journal::new();
    let source = journal.save(NOTE, "remove this kestrel");
    enqueue_path(journal.path(), &source).unwrap();
    drain_now(journal.path()).unwrap();
    fs::remove_dir_all(journal.path().join("chronicle/20260101")).unwrap();
    enqueue_path(journal.path(), &source).unwrap();
    open_index(journal.path()).unwrap().execute_batch("CREATE TRIGGER refuse_delete BEFORE DELETE ON files BEGIN SELECT RAISE(ABORT,'fixture deletion refusal'); END;").unwrap();
    for _ in 0..3 {
        assert_eq!(drain_now(journal.path()).unwrap().failed, 1);
    }
    assert_eq!(inspect(journal.path()).unwrap().failed_deletions, 1);
    let entry = listed(journal.path()).pop().unwrap();
    assert!(entry.not_before_ms > now_ms() + RETRY_MS);
    scan_journal(journal.path(), false).unwrap();
    assert_eq!(listed(journal.path()), vec![entry]);
    open_index(journal.path())
        .unwrap()
        .execute_batch("DROP TRIGGER refuse_delete;")
        .unwrap();
    assert_eq!(drain_now(journal.path()).unwrap().processed, 1);
    assert_eq!(inspect(journal.path()).unwrap().failed_deletions, 0);
    assert!(chunks(journal.path(), NOTE).is_empty());
}

#[test]
fn a_fresh_entry_keeps_due_now_and_inherits_failed_or_crashed_claim_attempts() {
    let journal = Journal::new();
    let source = journal.save(NOTE, "present kestrel");
    let claims = root(journal.path()).join("claimed");
    fs::create_dir_all(&claims).unwrap();
    for attempt in 1..=3 {
        enqueue_path(journal.path(), &source).unwrap();
        let entry = listed(journal.path()).pop().unwrap();
        assert_eq!(entry.attempts, attempt - 1);
        let path = root(journal.path()).join(entry.filename());
        let claim = claims.join(entry.filename());
        fs::rename(path, &claim).unwrap();
        enqueue_path(journal.path(), &source).unwrap();
        return_failed(journal.path(), entry, &claim, "fixture crash").unwrap();
        if attempt < 3 {
            let entry = listed(journal.path()).pop().unwrap();
            assert_eq!((entry.attempts, entry.not_before_ms), (attempt, 0));
        }
    }
    assert!(
        listed(journal.path()).is_empty(),
        "re-saves must not make a crash loop immortal"
    );
}

#[test]
fn recovery_carries_the_counter_from_a_partly_returned_failure() {
    let journal = Journal::new();
    journal.save(NOTE, "saved kestrel");
    enqueue_path(journal.path(), Path::new(NOTE)).unwrap();
    let original = listed(journal.path()).pop().unwrap();
    let claim = root(journal.path())
        .join("claimed")
        .join(original.filename());
    fs::create_dir_all(claim.parent().unwrap()).unwrap();
    publish_if_absent(&claim, &original).unwrap();
    let destination = root(journal.path()).join(original.filename());
    let mut returned = original;
    returned.attempts = 1;
    rewrite(&destination, &returned).unwrap();
    let _lock = hold_lock(journal.path().join("indexer/drain"), Default::default()).unwrap();
    let recovered = read_entry(&claim, false).unwrap().unwrap();
    return_failed(
        journal.path(),
        recovered,
        &claim,
        "interrupted failure return",
    )
    .unwrap();
    assert_eq!(listed(journal.path())[0].attempts, 2);
}

#[test]
fn unknown_kinds_fields_temps_and_set_asides_are_untouched_and_never_due() {
    let journal = Journal::new();
    enqueue_path(journal.path(), Path::new(NOTE)).unwrap();
    let entry = listed(journal.path()).pop().unwrap();
    let path = root(journal.path()).join(entry.filename());
    for extra_field in [false, true] {
        let mut value = serde_json::to_value(&entry).unwrap();
        if extra_field {
            value["new_version_field"] = serde_json::json!(true);
        } else {
            value["kind"] = serde_json::json!("new-kind");
        }
        let bytes = serde_json::to_vec(&value).unwrap();
        fs::write(&path, &bytes).unwrap();
        fs::write(root(journal.path()).join(".partial.json"), b"{").unwrap();
        fs::write(root(journal.path()).join("old.wedged-123.json"), b"{}").unwrap();
        fs::create_dir_all(root(journal.path()).join("claimed")).unwrap();
        enqueue_path(journal.path(), Path::new(NOTE)).unwrap();
        assert!(!has_due(journal.path(), u64::MAX).unwrap());
        assert_eq!(drain_now(journal.path()).unwrap().processed, 0);
        assert_eq!(fs::read(&path).unwrap(), bytes);
    }
    // Re-upgrading to the version that recognizes the entry sees its original attempts.
    rewrite(&path, &entry).unwrap();
    journal.save(NOTE, "upgraded kestrel");
    assert_eq!(drain_now(journal.path()).unwrap().processed, 1);
}

#[test]
fn a_busy_admission_is_bounded_and_does_not_spend_an_attempt() {
    let journal = Journal::new();
    journal.save(NOTE, "kestrel");
    enqueue_path(journal.path(), Path::new(NOTE)).unwrap();
    let lease = hold_lock(db_path(journal.path()), LockOptions::default()).unwrap();
    let started = Instant::now();
    let report = drain(
        journal.path(),
        DrainOptions {
            force: true,
            budget: Duration::from_millis(100),
        },
    )
    .unwrap();
    assert!(report.timed_out);
    assert!(started.elapsed() < Duration::from_secs(2));
    assert_eq!(listed(journal.path())[0].attempts, 0);
    drop(lease);
    assert_eq!(drain_now(journal.path()).unwrap().processed, 1);
}

#[test]
fn a_second_drain_cannot_recover_an_active_claim() {
    let journal = Journal::new();
    journal.save(NOTE, "kestrel");
    enqueue_path(journal.path(), Path::new(NOTE)).unwrap();
    let entry = listed(journal.path()).pop().unwrap();
    let lease = hold_lock(journal.path().join("indexer/drain"), LockOptions::default()).unwrap();
    fs::create_dir_all(root(journal.path()).join("claimed")).unwrap();
    let claim = root(journal.path()).join("claimed").join(entry.filename());
    fs::rename(root(journal.path()).join(entry.filename()), &claim).unwrap();
    let other = drain(
        journal.path(),
        DrainOptions {
            force: true,
            budget: Duration::from_millis(100),
        },
    )
    .unwrap();
    assert!(other.timed_out);
    assert_eq!(other.recovered, 0);
    assert_eq!(read_entry(&claim, false).unwrap().unwrap().attempts, 0);
    drop(lease);
    let recovered = drain_now(journal.path()).unwrap();
    assert_eq!((recovered.recovered, recovered.processed), (1, 1));
}

#[test]
fn path_only_incremental_queries_equal_a_full_rebuild() {
    let journal = Journal::new();
    drop(open_index(journal.path()).unwrap());
    let empty_edges = crate::merge::fingerprint_edge_rows(journal.path()).unwrap();
    let lease = hold_lock(db_path(journal.path()), Default::default()).unwrap();
    for (entity, name) in [("alice", "Alice Edge"), ("bob", "Bob Edge")] {
        solstone_core_entity::save_entity_identity(
            journal.path(),
            entity,
            &serde_json::json!({"id":entity,"name":name,"type":"Person"}),
            None,
        )
        .unwrap();
        journal.save(&format!("facets/work/entities/{entity}/entity.json"), "{}");
    }
    assert_eq!(inspect(journal.path()).unwrap().keys, ["@entity-search"]);
    drop(lease);
    let edge = journal.save("facets/work/entities/20260101.jsonl", "{\"name\":\"Alice Edge\",\"segments\":[\"s1\"]}\n{\"name\":\"Bob Edge\",\"segments\":[\"s1\"]}\n");
    enqueue_path(journal.path(), &edge).unwrap();
    let source = journal.save(NOTE, "kestrel planning");
    enqueue_path(journal.path(), &source).unwrap();
    drain_now(journal.path()).unwrap();
    journal.save(NOTE, "osprey planning");
    enqueue_path(journal.path(), &source).unwrap();
    let other = NOTE.replace("activity.md", "brief.md");
    let other_path = journal.save(&other, "heron notes");
    enqueue_path(journal.path(), &other_path).unwrap();
    drain_now(journal.path()).unwrap();
    fs::remove_file(&other_path).unwrap();
    enqueue_path(journal.path(), &other_path).unwrap();
    journal.save(&other, "wren notes");
    drain_now(journal.path()).unwrap();
    let contents = |journal: &Path| {
        let conn = open_index(journal).unwrap();
        conn.prepare("SELECT path,content FROM chunks ORDER BY path,content")
            .unwrap()
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap()
    };
    let incremental = contents(journal.path());
    assert!(!incremental.is_empty());
    assert!(
        incremental
            .iter()
            .any(|(path, _)| path.starts_with("entity_search:"))
    );
    let edges = crate::merge::fingerprint_edge_rows(journal.path()).unwrap();
    assert_ne!(edges, empty_edges);
    crate::db::reset_index(journal.path()).unwrap();
    scan_journal(journal.path(), true).unwrap();
    assert_eq!(incremental, contents(journal.path()));
    assert_eq!(
        edges,
        crate::merge::fingerprint_edge_rows(journal.path()).unwrap()
    );
}

#[test]
fn a_finished_light_receipt_survives_a_failed_later_pass() {
    let journal = Journal::new();
    journal.save(NOTE, "kestrel");
    scan_journal(journal.path(), false).unwrap();
    let conn = open_index(journal.path()).unwrap();
    let finished = crate::generation::read_last_finished_check(&conn)
        .unwrap()
        .unwrap();
    crate::generation::record_scan(
        &conn,
        &crate::generation::ScanReceipt {
            finished_at_ms: finished.finished_at_ms + 1,
            error: Some("fixture crash".into()),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(
        crate::generation::read_last_finished_check(&conn).unwrap(),
        Some(finished)
    );
}

struct DrainChild(std::process::Child);
impl Drop for DrainChild {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn child_drain(test: &str, journal: &Path, seam: &Path, pause: &str) -> DrainChild {
    DrainChild(
        std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", test, "--nocapture"])
            .env("SOLSTONE_TEST_TODO_CHILD", journal)
            .env("SOLSTONE_TEST_INDEX_WRITER_SEAM", seam)
            .env("SOLSTONE_TEST_INDEX_WRITER_PAUSE", pause)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .unwrap(),
    )
}

fn wait_for(path: &Path) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while !path.exists() {
        assert!(
            Instant::now() < deadline,
            "missing witness {}",
            path.display()
        );
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn run_child_drain() -> bool {
    let Some(journal) = std::env::var_os("SOLSTONE_TEST_TODO_CHILD") else {
        return false;
    };
    let journal = PathBuf::from(journal);
    let report = drain_now(&journal).unwrap();
    fs::write(
        journal.join("drain-report.json"),
        serde_json::to_vec(&report).unwrap(),
    )
    .unwrap();
    true
}

#[test]
fn a_killed_claim_is_recovered_and_counted_before_it_is_processed() {
    if run_child_drain() {
        return;
    }
    let journal = Journal::new();
    journal.save(NOTE, "kestrel after a crash");
    enqueue_path(journal.path(), Path::new(NOTE)).unwrap();
    let entry = listed(journal.path()).pop().unwrap();
    let seam = journal.path().join("seam");
    fs::create_dir_all(&seam).unwrap();
    let mut child = child_drain(
        "todo::tests::a_killed_claim_is_recovered_and_counted_before_it_is_processed",
        journal.path(),
        &seam,
        "todo-claimed",
    );
    wait_for(&seam.join("todo-claimed.ready"));
    let claim = root(journal.path()).join("claimed").join(entry.filename());
    assert_eq!(read_entry(&claim, false).unwrap().unwrap().attempts, 0);
    child.0.kill().unwrap();
    assert!(!child.0.wait().unwrap().success());
    let report = drain_now(journal.path()).unwrap();
    assert_eq!((report.recovered, report.processed), (1, 1));
    assert!(!claim.exists());
    assert!(!chunks(journal.path(), NOTE).is_empty());
    let logs = journal
        .path()
        .join("chronicle")
        .join(solstone_core_time::day_key(
            jiff::ZonedDateTime::now().date(),
        ))
        .join("health/indexer.jsonl");
    assert!(
        fs::read_to_string(logs)
            .unwrap()
            .contains("previous index task stopped")
    );
}

#[test]
fn three_killed_claims_with_resaves_leave_same_second_content_for_the_catch_all() {
    if run_child_drain() {
        return;
    }
    let journal = Journal::new();
    let source = journal.save(NOTE, "previous kestrel");
    scan_journal(journal.path(), false).unwrap();
    let modified = fs::metadata(&source).unwrap().modified().unwrap();
    fs::write(&source, "latest kestrel").unwrap();
    // Setting a time needs a writable handle on Windows.
    fs::OpenOptions::new()
        .write(true)
        .open(&source)
        .unwrap()
        .set_modified(modified)
        .unwrap();
    enqueue_path(journal.path(), &source).unwrap();
    let entry = listed(journal.path()).pop().unwrap();
    let claim = root(journal.path()).join("claimed").join(entry.filename());
    let seam = journal.path().join("seam");
    fs::create_dir_all(&seam).unwrap();
    for attempt in 0..3 {
        let ready = seam.join("todo-claimed.ready");
        if ready.exists() {
            fs::remove_file(&ready).unwrap();
        }
        let mut child = child_drain(
            "todo::tests::three_killed_claims_with_resaves_leave_same_second_content_for_the_catch_all",
            journal.path(),
            &seam,
            "todo-claimed",
        );
        wait_for(&ready);
        assert_eq!(
            read_entry(&claim, false).unwrap().unwrap().attempts,
            attempt
        );
        enqueue_path(journal.path(), &source).unwrap();
        child.0.kill().unwrap();
        assert!(!child.0.wait().unwrap().success());
    }
    let recovered = drain_now(journal.path()).unwrap();
    assert_eq!((recovered.recovered, recovered.processed), (1, 0));
    assert!(inspect(journal.path()).unwrap().keys.is_empty());
    assert!(
        chunks(journal.path(), NOTE)
            .iter()
            .any(|text| text.contains("previous"))
    );
    let check = scan_journal(journal.path(), false).unwrap();
    assert_eq!((check.indexed, check.failed), (1, 0));
    assert!(
        chunks(journal.path(), NOTE)
            .iter()
            .any(|text| text.contains("latest"))
    );
}

#[test]
fn a_competing_writer_can_acquire_between_drain_batches() {
    if run_child_drain() {
        return;
    }
    let journal = Journal::new();
    // One full batch, which a snapshot may bound, and one entry after it.
    let batch = BATCH_SIZE.min(SNAPSHOT_ENTRIES);
    for n in 0..batch + 1 {
        let path = NOTE.replace("120000_300", &format!("12{n:04}_300"));
        journal.save(&path, "kestrel batch");
        enqueue_path(journal.path(), Path::new(&path)).unwrap();
    }
    let seam = journal.path().join("seam");
    fs::create_dir_all(&seam).unwrap();
    let mut child = child_drain(
        "todo::tests::a_competing_writer_can_acquire_between_drain_batches",
        journal.path(),
        &seam,
        "todo-batch-released",
    );
    wait_for(&seam.join("todo-batch-released.ready"));
    let other = IndexAdmission::acquire(journal.path(), "fixture-between-batches").unwrap();
    assert_eq!(listed(journal.path()).len(), 1);
    fs::write(seam.join("todo-batch-released.release"), b"continue").unwrap();
    drop(other);
    assert!(child.0.wait().unwrap().success());
    let report: serde_json::Value =
        serde_json::from_slice(&fs::read(journal.path().join("drain-report.json")).unwrap())
            .unwrap();
    assert_eq!(report["batches"], 2);
    assert_eq!(report["processed"], batch + 1);
}

mod calendar_delete {
    use super::*;
    use sha2::Digest;

    const GOLDEN: &str = include_str!("../../../fixtures/calendar_notes/golden.jsonl");
    const MEETING: &str = "6CF25C80-68D2-44D9-B52C-6CAD5BEC8C10";

    fn calendar_journal() -> Journal {
        let journal = Journal::new();
        fs::create_dir_all(journal.path().join("streams")).unwrap();
        fs::write(
            journal.path().join("streams/phone_calendar.json"),
            serde_json::json!({
                "name": "phone_calendar", "kind": "observer", "host": null, "platform": null,
                "created_at": 0, "last_day": null, "last_segment": null, "seq": 1,
                "cid": "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
                "source": "calendar",
            })
            .to_string(),
        )
        .unwrap();
        journal
    }

    /// Store one calendar note file the way ingest does, and queue it.
    fn store(journal: &Journal, day: &str, segment: &str, line: &str) -> String {
        let bytes = format!("{line}\n");
        let name = format!(
            "calendar_{:x}.jsonl",
            sha2::Sha256::digest(bytes.as_bytes())
        );
        let rel = format!("{day}/phone_calendar/{segment}/{name}");
        journal.save(
            &format!("{day}/phone_calendar/{segment}/stream.json"),
            r#"{"stream":"phone_calendar","prev_day":null,"prev_segment":null,"seq":1}"#,
        );
        let source = journal.save(&rel, &bytes);
        enqueue_path(journal.path(), &source).unwrap();
        rel
    }

    fn owner_deletes(journal: &Journal, day: &str, segment: &str) {
        let removed = solstone_core_retention::door::remove_segments(
            journal.path(),
            &[solstone_core_retention::Target {
                day: day.into(),
                stream: "phone_calendar".into(),
                dir: segment.into(),
            }],
            "2026-10-23T00:00:00Z",
            solstone_core_retention::tombstone::RemovalReason::OwnerSegmentDelete,
            "fixture",
        );
        assert!(removed.removed_paths().next().is_some(), "{removed:?}");
        solstone_core_retention::door::notify_index(
            &crate::retention::RetentionIndex::new(journal.path()),
            &removed,
        )
        .unwrap();
        assert_eq!(drain_now(journal.path()).unwrap().failed, 0);
    }

    fn listed(journal: &Journal) -> Vec<(String, String)> {
        let conn = open_index(journal.path()).unwrap();
        let mut statement = conn
            .prepare(
                "SELECT c.day, c.path FROM chunks c JOIN calendar_hits h ON h.rowid=c.rowid \
                 WHERE h.version='latest' AND h.event=? ORDER BY c.day",
            )
            .unwrap();
        statement
            .query_map([MEETING], |row| Ok((row.get(0)?, row.get(1)?)))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    }

    fn text_left(journal: &Journal, word: &str) -> i64 {
        let conn = open_index(journal.path()).unwrap();
        let tables = {
            let mut statement = conn
                .prepare("SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'chunks%' AND name NOT LIKE 'sqlite_%'")
                .unwrap();
            statement
                .query_map([], |row| row.get::<_, String>(0))
                .unwrap()
                .collect::<Result<Vec<_>, _>>()
                .unwrap()
        };
        let mut found = 0;
        for table in tables {
            let mut statement = conn.prepare(&format!("SELECT * FROM {table}")).unwrap();
            let columns = statement.column_count();
            let mut rows = statement.query([]).unwrap();
            while let Some(row) = rows.next().unwrap() {
                for column in 0..columns {
                    if let rusqlite::types::ValueRef::Text(bytes) = row.get_ref(column).unwrap()
                        && String::from_utf8_lossy(bytes).contains(word)
                    {
                        found += 1;
                    }
                }
            }
        }
        found
            + conn
                .query_row(
                    "SELECT count(*) FROM chunks WHERE chunks MATCH ?",
                    [word],
                    |row| row.get::<_, i64>(0),
                )
                .unwrap()
    }

    #[test]
    fn an_owner_delete_through_the_work_list_falls_back_in_both_orders() {
        let added = GOLDEN.lines().next().unwrap();
        let moved = added
            .replace(r#""change":"added""#, r#""change":"changed""#)
            .replace("2026-10-19T09:42:00-06:00", "2026-10-20T08:01:00-06:00")
            .replace("2026-10-27T10:00:00-06:00", "2026-10-28T14:00:00-06:00")
            .replace("2026-10-27T11:00:00-06:00", "2026-10-28T15:00:00-06:00")
            .replace("design review", "design review in the ocelot room");
        for reverse in [false, true] {
            let journal = calendar_journal();
            let mut stores = vec![
                ("20261019", "094000_300", added.to_owned()),
                ("20261020", "080000_300", moved.clone()),
            ];
            if reverse {
                stores.reverse();
            }
            let mut files = Vec::new();
            for (day, segment, line) in &stores {
                files.push(store(&journal, day, segment, line));
                assert_eq!(drain_now(journal.path()).unwrap().failed, 0);
            }
            if reverse {
                files.reverse();
            }
            // The journal keeps days in UTC here: 14:00 at -06:00 is 20:00.
            assert_eq!(
                listed(&journal),
                [("20261028".to_owned(), files[1].clone())]
            );
            assert!(text_left(&journal, "ocelot") > 0);
            owner_deletes(&journal, "20261020", "080000_300");
            assert_eq!(
                listed(&journal),
                [("20261027".to_owned(), files[0].clone())],
                "reverse {reverse}"
            );
            assert_eq!(text_left(&journal, "ocelot"), 0);
        }
    }

    #[test]
    fn deleting_a_removal_through_the_work_list_brings_the_meeting_back() {
        let journal = calendar_journal();
        let lines = GOLDEN.lines().collect::<Vec<_>>();
        store(&journal, "20261022", "080500_300", lines[4]);
        store(&journal, "20261019", "094000_300", lines[0]);
        assert_eq!(drain_now(journal.path()).unwrap().failed, 0);
        assert!(listed(&journal).is_empty());
        // Deleting a segment that holds only an older note changes nothing.
        let older = lines[0]
            .replace("2026-10-19T09:42:00-06:00", "2026-10-18T10:00:00-06:00")
            .replace("2026-10-27T10:00", "2026-10-26T10:00")
            .replace("2026-10-27T11:00", "2026-10-26T11:00");
        store(&journal, "20261018", "100000_300", &older);
        assert_eq!(drain_now(journal.path()).unwrap().failed, 0);
        owner_deletes(&journal, "20261018", "100000_300");
        assert!(listed(&journal).is_empty());
        owner_deletes(&journal, "20261022", "080500_300");
        assert_eq!(listed(&journal).len(), 1);
        assert_eq!(listed(&journal)[0].0, "20261027");
    }
}

#[test]
fn an_entity_change_brings_the_connections_it_reaches_current() {
    let journal = Journal::new();
    for (id, name) in [("alice", "Alice Edge"), ("bob", "Bob Edge")] {
        journal.save(
            &format!("entities/{id}/entity.json"),
            &format!(r#"{{"name":"{name}","type":"Person"}}"#),
        );
        journal.save(&format!("facets/work/entities/{id}/entity.json"), "{}");
    }
    let rel = "facets/work/entities/20260304.jsonl";
    journal.save(
        rel,
        "{\"name\":\"Ally\",\"segments\":[\"s1\"]}\n{\"name\":\"Bob Edge\",\"segments\":[\"s1\"]}\n",
    );
    scan_journal(journal.path(), true).unwrap();
    let edges = |journal: &Journal| -> i64 {
        open_index(journal.path())
            .unwrap()
            .query_row("SELECT count(*) FROM edges WHERE path=?", [rel], |row| {
                row.get(0)
            })
            .unwrap()
    };
    assert_eq!(edges(&journal), 0);

    journal.save(
        "entities/alice/entity.json",
        r#"{"name":"Alice Edge","type":"Person","aka":["Ally"]}"#,
    );
    solstone_core_indexer_todo::enqueue_token(
        journal.path(),
        solstone_core_indexer_todo::Token::EntitySearch,
    )
    .unwrap();
    // The entity change marks the day; its refresh waits behind everything
    // else and runs once, last, before the drain ends.
    let report = drain_now(journal.path()).unwrap();
    assert_eq!((report.processed, report.failed), (2, 0));
    assert_eq!(edges(&journal), 1);
    assert!(inspect(journal.path()).unwrap().keys.is_empty());
}

/// Keys in the order this drain attempted them today, with each event.
fn attempts(journal: &Journal) -> Vec<serde_json::Value> {
    let log = journal
        .path()
        .join("chronicle")
        .join(solstone_core_time::day_key(
            jiff::ZonedDateTime::now().date(),
        ))
        .join("health/indexer.jsonl");
    fs::read_to_string(log)
        .unwrap_or_default()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

fn attempts_of(journal: &Journal, key: &str) -> usize {
    attempts(journal)
        .iter()
        .filter(|event| event["path"] == key)
        .count()
}

/// `count` queued removals for days long past: a backlog that is cheap to drain.
fn old_backlog(journal: &Journal, count: usize, tag: &str) {
    for index in 0..count {
        let key = format!(
            "2025{:02}{:02}/desktop/{tag}{index:06}_300/talents/a.md",
            index % 12 + 1,
            index % 28 + 1
        );
        enqueue_path(journal.path(), Path::new(&key)).unwrap();
    }
}

fn forced() -> DrainOptions {
    DrainOptions {
        force: true,
        ..DrainOptions::default()
    }
}

#[test]
fn a_save_during_a_long_backlog_is_served_within_one_snapshot() {
    let journal = Journal::new();
    old_backlog(&journal, 3 * SNAPSHOT_ENTRIES, "1");
    let today = solstone_core_time::day_key(jiff::ZonedDateTime::now().date());
    let fresh = format!("{today}/desktop/120000_300/talents/activity.md");
    let saved = std::cell::Cell::new(false);
    let report = drain_with_checkpoint(journal.path(), forced(), &|| {
        // Once the first snapshot is under way.
        if !saved.get() && !attempts(&journal).is_empty() {
            saved.set(true);
            journal.save(&fresh, "a fresh kestrel note");
            enqueue_path(
                journal.path(),
                &journal.path().join("chronicle").join(&fresh),
            )
            .map_err(|error| error.to_string())?;
        }
        Ok(())
    })
    .unwrap();
    assert_eq!(
        (report.processed, report.failed),
        (3 * SNAPSHOT_ENTRIES + 1, 0)
    );
    let order = attempts(&journal);
    let position = order
        .iter()
        .position(|event| event["path"] == fresh.as_str());
    // The first snapshot was already fixed; the save leads the next one.
    assert_eq!(position, Some(SNAPSHOT_ENTRIES));
    // Every search attempt says how long it waited.
    assert!(order.iter().all(|event| event["queued_ms"].is_u64()));
}

#[test]
fn a_failing_token_is_kept_and_served_once_per_drain_under_a_backlog() {
    let journal = Journal::new();
    // Entity search cannot record what it wrote: it fails every time.
    scan_journal(journal.path(), false).unwrap();
    open_index(journal.path())
        .unwrap()
        .execute_batch("CREATE TRIGGER refuse_entity_search BEFORE INSERT ON entity_search_watermark BEGIN SELECT RAISE(ABORT, 'fixture entity search refusal'); END;")
        .unwrap();
    journal.save(
        "entities/alice/entity.json",
        r#"{"name":"Alice Kestrel","type":"Person"}"#,
    );
    enqueue_token(journal.path(), Token::EntitySearch).unwrap();
    for attempt in 1..=3 {
        assert_eq!(drain(journal.path(), forced()).unwrap().failed, 1);
        assert_eq!(listed(journal.path())[0].attempts, attempt);
    }
    // Kept after three failures, waiting an hour, and counted.
    let kept = listed(journal.path()).pop().unwrap();
    assert_eq!(kept.key, "@entity-search");
    assert!(kept.not_before_ms > now_ms() + RETRY_MS);
    assert_eq!(inspect(journal.path()).unwrap().failed_tokens, 1);
    // An ordinary drain leaves it waiting.
    drain(journal.path(), DrainOptions::default()).unwrap();
    assert_eq!(attempts_of(&journal, "@entity-search"), 3);

    // Under a backlog that keeps growing, a forced drain still serves it,
    // once, and returns.
    old_backlog(&journal, 4 * SNAPSHOT_ENTRIES, "1");
    let added = std::cell::Cell::new(0);
    let report = drain_with_checkpoint(journal.path(), forced(), &|| {
        added.set(added.get() + 1);
        if added.get() % 3 == 0 && added.get() < 60 {
            let key = format!("20250101/desktop/9{:06}_300/talents/a.md", added.get());
            enqueue_path(journal.path(), Path::new(&key)).map_err(|error| error.to_string())?;
        }
        Ok(())
    })
    .unwrap();
    assert_eq!(report.failed, 1);
    assert_eq!(attempts_of(&journal, "@entity-search"), 4);
    assert_eq!(listed(journal.path())[0].attempts, 4);
}

#[test]
fn a_kept_token_queued_again_by_its_own_cause_keeps_its_delay() {
    let journal = Journal::new();
    let claims = root(journal.path()).join("claimed");
    fs::create_dir_all(&claims).unwrap();
    // A producer queues the token again while its third failing run holds it.
    enqueue_token(journal.path(), Token::Reclassify).unwrap();
    let mut entry = listed(journal.path()).pop().unwrap();
    entry.attempts = 2;
    let claim = claims.join(entry.filename());
    fs::remove_file(root(journal.path()).join(entry.filename())).unwrap();
    rewrite(&claim, &entry).unwrap();
    enqueue_token(journal.path(), Token::Reclassify).unwrap();
    return_failed(journal.path(), entry.clone(), &claim, "fixture failure").unwrap();
    let kept = listed(journal.path()).pop().unwrap();
    assert_eq!(kept.attempts, 3);
    assert!(kept.not_before_ms > now_ms() + RETRY_MS);

    // A third failure found by claim recovery keeps it too.
    fs::remove_file(root(journal.path()).join(entry.filename())).unwrap();
    rewrite(&claim, &entry).unwrap();
    let report = drain(journal.path(), DrainOptions::default()).unwrap();
    assert_eq!(report.recovered, 1);
    let kept = listed(journal.path()).pop().unwrap();
    assert_eq!((kept.key.as_str(), kept.attempts), ("@reclassify", 3));
}

#[test]
fn connections_run_once_and_last_however_often_they_are_queued() {
    let journal = Journal::new();
    old_backlog(&journal, 40, "1");
    enqueue_token(journal.path(), Token::Edges).unwrap();
    // The refresh re-queues itself; so does this checkpoint, every call.
    let report = drain_with_checkpoint(journal.path(), forced(), &|| {
        enqueue_token(journal.path(), Token::Edges).map_err(|error| error.to_string())
    })
    .unwrap();
    assert_eq!(report.failed, 0);
    let order = attempts(&journal);
    assert_eq!(attempts_of(&journal, "@edges"), 1);
    assert_eq!(order.last().unwrap()["path"], "@edges");
    // A connections refresh waiting is not search lag.
    assert!(order.last().unwrap().get("queued_ms").is_none());
    assert_eq!(inspect(journal.path()).unwrap().keys, ["@edges"]);
}

#[test]
fn a_stop_by_the_drains_own_budget_spends_no_attempt() {
    let journal = Journal::new();
    journal.save(NOTE, "kestrel");
    enqueue_token(journal.path(), Token::ScanFull).unwrap();
    let claims = root(journal.path()).join("claimed");
    // The checkpoint refuses once the token is claimed, as an expiring budget does.
    let report = drain_with_checkpoint(journal.path(), forced(), &|| {
        if fs::read_dir(&claims).is_ok_and(|mut entries| entries.next().is_some()) {
            Err("index work wait expired".into())
        } else {
            Ok(())
        }
    })
    .unwrap();
    assert!(report.timed_out);
    assert_eq!(report.failed, 0);
    let entry = listed(journal.path()).pop().unwrap();
    assert_eq!((entry.key.as_str(), entry.attempts), ("@scan-full", 0));
    assert_eq!(inspect(journal.path()).unwrap().claimed, 0);
}

#[test]
fn a_full_scan_with_one_bad_file_is_done_and_the_file_stays_failed() {
    let journal = Journal::new();
    journal.save("imports/fixture/summary.md", "kestrel");
    fs::write(journal.path().join("imports/fixture/summary.md"), [0xff]).unwrap();
    enqueue_token(journal.path(), Token::ScanFull).unwrap();
    let report = drain(journal.path(), forced()).unwrap();
    assert_eq!((report.processed, report.failed), (1, 0));
    assert!(listed(journal.path()).is_empty());
    let status = crate::status::inspect_index(journal.path()).unwrap();
    assert!(status.failed.contains("imports/fixture/summary.md"));
    // The daily check tries it again.
    assert_eq!(scan_journal(journal.path(), false).unwrap().failed, 1);
}

#[test]
fn a_catch_all_starts_with_the_newest_day() {
    let journal = Journal::new();
    for day in ["20240105", "20261101", "20250610"] {
        journal.save(
            &format!("{day}/desktop/120000_300/talents/activity.md"),
            "kestrel",
        );
    }
    scan_journal(journal.path(), false).unwrap();
    let first: String = open_index(journal.path())
        .unwrap()
        .query_row(
            "SELECT path FROM chunk_sources ORDER BY rowid LIMIT 1",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert!(first.contains("20261101"), "{first}");
}

/// Run by hand: `cargo test -p solstone-core-indexer-store --features full-tests
/// --lib -- --ignored --nocapture high_water`.
#[test]
#[ignore]
fn high_water_list_cost() {
    let count: usize = std::env::var("HIGH_WATER")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(300_000);
    let journal = Journal::new();
    let started = Instant::now();
    // Written directly: a producer's durable publication flushes each entry,
    // which is the producer's cost, not the list's.
    let directory = root(journal.path());
    fs::create_dir_all(&directory).unwrap();
    for index in 0..count {
        let entry = Entry {
            key: format!(
                "2025{:02}{:02}/desktop/1{index:06}_300/talents/a.md",
                index % 12 + 1,
                index % 28 + 1
            ),
            kind: "path".to_owned(),
            enqueued_ms: now_ms(),
            attempts: 0,
            // Due at any real time, not at time zero: the nothing-due probe
            // below asks at zero, and forced drains ignore the delay.
            not_before_ms: 1,
        };
        fs::write(
            directory.join(entry.filename()),
            serde_json::to_vec(&entry).unwrap(),
        )
        .unwrap();
    }
    eprintln!("write {count} entries: {:?}", started.elapsed());
    let time = |label: &str, run: &dyn Fn()| {
        let started = Instant::now();
        run();
        eprintln!("{label}: {:?}", started.elapsed());
    };
    time("inspect (Health, status)", &|| {
        assert_eq!(inspect(journal.path()).unwrap().pending, count);
    });
    time("has_due, first entry due", &|| {
        assert!(has_due(journal.path(), now_ms()).unwrap());
    });
    time("has_due, nothing due", &|| {
        assert!(!has_due(journal.path(), 0).unwrap());
    });
    // The drain's own list work for one whole pass at the production
    // snapshot size: every listing and selection, no index writes.
    const PRODUCTION_SNAPSHOT: usize = 256;
    let mut list = WorkList::default();
    let started = Instant::now();
    let first = list
        .next_snapshot(journal.path(), true, true, PRODUCTION_SNAPSHOT)
        .unwrap();
    eprintln!(
        "first snapshot (decodes every entry): {:?}",
        started.elapsed()
    );
    for entry in &first {
        list.served(entry);
    }
    let started = Instant::now();
    let mut snapshots = 1;
    loop {
        let next = list
            .next_snapshot(journal.path(), true, true, PRODUCTION_SNAPSHOT)
            .unwrap();
        if next.is_empty() {
            break;
        }
        snapshots += 1;
        for entry in &next {
            list.served(entry);
        }
    }
    eprintln!(
        "remaining {} snapshots of {PRODUCTION_SNAPSHOT}: {:?} (listing and selection only)",
        snapshots - 1,
        started.elapsed()
    );
    let started = Instant::now();
    let report = drain(
        journal.path(),
        DrainOptions {
            force: true,
            budget: Duration::from_secs(60),
        },
    )
    .unwrap();
    eprintln!(
        "60 s forced drain at high water: {} removals applied in {:?}",
        report.processed,
        started.elapsed()
    );
}

#[test]
fn a_file_saved_again_after_its_turn_leads_the_next_drain() {
    let journal = Journal::new();
    old_backlog(&journal, 4 * SNAPSHOT_ENTRIES, "1");
    let today = solstone_core_time::day_key(jiff::ZonedDateTime::now().date());
    let hot = format!("{today}/desktop/120000_300/talents/activity.md");
    let source = journal.save(&hot, "the note the owner is editing");
    enqueue_path(journal.path(), &source).unwrap();
    let saved = std::cell::Cell::new(false);
    let first = drain_with_checkpoint(journal.path(), forced(), &|| {
        if !saved.get() && attempts_of(&journal, &hot) == 1 {
            saved.set(true);
            enqueue_path(journal.path(), &source).map_err(|error| error.to_string())?;
            // Past the drain's slice, so it yields at the next snapshot.
            std::thread::sleep(DRAIN_SLICE + Duration::from_millis(50));
        }
        Ok(())
    })
    .unwrap();
    assert!(first.processed < 4 * SNAPSHOT_ENTRIES + 1, "{first:?}");
    assert!(!first.timed_out);
    drain(journal.path(), forced()).unwrap();
    let order = attempts(&journal);
    assert_eq!(order[0]["path"], hot.as_str());
    assert_eq!(order[first.processed]["path"], hot.as_str());
}

#[test]
fn speech_transcript_patterns_index_line_by_line_under_transcripts_category() {
    let journal = Journal::new();
    let audio_rel = "20260717/talk/090000_300/audio.jsonl";
    let mic_rel = "20260717/talk/091000_300/mic_audio.jsonl";
    let sys_rel = "20260717/talk/091000_300/sys_audio.jsonl";
    let imported_rel = "20260717/import.audio/092000_300/imported_audio.jsonl";
    let transcript_rel = "20260717/talk/093000_300/session_transcript.jsonl";

    journal.save(
        audio_rel,
        concat!(
            "{\"raw\":\"audio.flac\"}\n",
            "{\"start\":\"09:00:10\",\"speaker\":1,\"text\":\"false beards in the tiring house\"}\n",
            "{\"start\":\"09:00:25\",\"speaker\":2,\"text\":\"two cloaks by dusk\"}\n",
        ),
    );
    journal.save(
        mic_rel,
        "{\"start\":\"09:10:05\",\"speaker\":1,\"text\":\"mic side remark\"}\n",
    );
    journal.save(
        sys_rel,
        "{\"start\":\"09:10:12\",\"text\":\"remote side remark\"}\n",
    );
    journal.save(
        imported_rel,
        "{\"start\":\"09:20:00\",\"speaker\":1,\"text\":\"imported voice memo line\"}\n",
    );
    journal.save(
        transcript_rel,
        "{\"start\":\"09:30:04\",\"speaker\":1,\"text\":\"named transcript line\"}\n",
    );

    let report = scan_journal(journal.path(), true).unwrap();
    assert_eq!(report.failed, 0, "{report:?}");

    let conn = open_index(journal.path()).unwrap();
    assert!(crate::generation::speech_transcripts_indexed(&conn).unwrap());
    for (rel, expected_chunks) in [
        (audio_rel, 2_i64),
        (mic_rel, 1_i64),
        (sys_rel, 1_i64),
        (imported_rel, 1_i64),
        (transcript_rel, 1_i64),
    ] {
        let count: i64 = conn
            .query_row("SELECT count(*) FROM chunks WHERE path=?", [rel], |r| {
                r.get(0)
            })
            .unwrap();
        assert_eq!(count, expected_chunks, "{rel}");
        let category: String = conn
            .query_row(
                "SELECT category FROM chunk_classification WHERE path=?",
                [rel],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(category, "transcripts", "{rel}");
    }
}

#[test]
fn pre_upgrade_index_automatically_queues_full_scan_once_and_marks_upgraded() {
    let journal = Journal::new();
    let note_rel = "20260717/talk/090000_300/talents/activity.md";
    let audio_rel = "20260717/talk/090000_300/audio.jsonl";
    journal.save(note_rel, "morning walk around the yard");
    journal.save(
        audio_rel,
        concat!(
            "{\"raw\":\"audio.flac\"}\n",
            "{\"start\":\"09:01:14\",\"speaker\":1,\"text\":\"benchers knew the verses by heart\"}\n",
        ),
    );
    scan_journal(journal.path(), true).unwrap();

    // Roll the index back to a pre-upgrade 2.0.90 state: note indexed, speech
    // transcript never indexed, upgrade marker absent from index_meta.
    {
        let conn = open_index(journal.path()).unwrap();
        conn.execute("DELETE FROM chunk_sources WHERE path=?", [audio_rel])
            .unwrap();
        conn.execute("DELETE FROM chunk_classification WHERE path=?", [audio_rel])
            .unwrap();
        conn.execute("DELETE FROM chunks WHERE path=?", [audio_rel])
            .unwrap();
        conn.execute("DELETE FROM files WHERE path=?", [audio_rel])
            .unwrap();
        conn.execute(
            "DELETE FROM index_meta WHERE key=?",
            [crate::generation::META_SPEECH_TRANSCRIPTS_INDEXED],
        )
        .unwrap();
        assert!(!crate::generation::speech_transcripts_indexed(&conn).unwrap());
    }

    assert!(queue_upgrade_if_needed(journal.path()).unwrap());
    assert_eq!(
        inspect(journal.path()).unwrap().keys,
        [Token::ScanGuarded.key()]
    );
    // Repeated ticks do not double-queue while the upgrade pass is pending.
    assert!(!queue_upgrade_if_needed(journal.path()).unwrap());

    let report = drain_now(journal.path()).unwrap();
    assert_eq!(report.failed, 0, "{report:?}");

    let conn = open_index(journal.path()).unwrap();
    assert!(crate::generation::speech_transcripts_indexed(&conn).unwrap());
    let speech_chunks: i64 = conn
        .query_row(
            "SELECT count(*) FROM chunks WHERE path=?",
            [audio_rel],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(speech_chunks, 1);
    drop(conn);

    // Steady state: once upgraded, queue_upgrade_if_needed is a no-op.
    assert!(!queue_upgrade_if_needed(journal.path()).unwrap());
    assert!(listed(journal.path()).is_empty());
}

/// A journal with a note on Ann, indexed as a build that gave notes no day
/// left it.
fn journal_with_an_undated_note() -> (Journal, impl Fn(&Journal) -> String) {
    let journal = Journal::new();
    journal.save("20260717/talk/090000_300/talents/activity.md", "a walk");
    let rel = "facets/work/entities/ann/observations.jsonl";
    let path = rel
        .split('/')
        .fold(journal.path().to_path_buf(), |path, part| path.join(part));
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(
        path,
        "{\"content\":\"Likes tea\",\"source_day\":\"20260401\"}\n",
    )
    .unwrap();
    scan_journal(journal.path(), true).unwrap();
    let day = move |journal: &Journal| -> String {
        open_index(journal.path())
            .unwrap()
            .query_row("SELECT day FROM chunks WHERE path=?", [rel], |row| {
                row.get(0)
            })
            .unwrap()
    };
    (journal, day)
}

fn forget_note_days(journal: &Journal) {
    open_index(journal.path())
        .unwrap()
        .execute_batch(
            "UPDATE chunks SET day='' WHERE path GLOB 'facets/*/entities/*/observations.jsonl';
             UPDATE chunk_sources SET day='' WHERE path GLOB 'facets/*/entities/*/observations.jsonl';
             DELETE FROM index_meta WHERE key='note_days';",
        )
        .unwrap();
}

#[test]
fn an_index_from_before_notes_had_days_is_upgraded_without_waiting_and_once() {
    let (journal, day) = journal_with_an_undated_note();
    let root = journal.path();
    assert!(!queue_upgrade_if_needed(root).unwrap());
    forget_note_days(&journal);

    assert!(queue_upgrade_if_needed(root).unwrap());
    assert_eq!(inspect(root).unwrap().keys, [Token::ScanGuarded.key()]);
    assert!(!queue_upgrade_if_needed(root).unwrap());
    let report = drain_now(root).unwrap();
    assert_eq!(report.failed, 0, "{report:?}");
    assert_eq!(day(&journal), "20260401");
    assert!(!queue_upgrade_if_needed(root).unwrap());
    assert!(listed(root).is_empty());

    // A table check that was stopped is picked up too.
    open_index(root)
        .unwrap()
        .execute(
            "UPDATE index_meta SET value='after:20260717/' WHERE key='table_introductions'",
            [],
        )
        .unwrap();
    assert!(queue_upgrade_if_needed(root).unwrap());
    drain_now(root).unwrap();
    assert!(!queue_upgrade_if_needed(root).unwrap());
}

#[test]
fn an_upgrade_starts_no_full_pass_while_the_rows_of_missing_days_are_kept() {
    let (journal, day) = journal_with_an_undated_note();
    let root = journal.path();
    let chronicle = root.join("chronicle");
    let away = root.join("away");
    fs::rename(&chronicle, &away).unwrap();
    forget_note_days(&journal);

    // Before a scan has said so, the pass itself finds out; after, none is asked
    // for.
    assert!(queue_upgrade_if_needed(root).unwrap());
    let receipt =
        |root: &Path| crate::generation::read_last_scan(&open_index(root).unwrap()).unwrap();
    let before = receipt(root);
    assert_eq!(drain_now(root).unwrap().failed, 0);
    assert_eq!(receipt(root), before);
    assert!(listed(root).is_empty());
    assert!(!queue_upgrade_if_needed(root).unwrap());
    assert!(scan_journal(root, false).unwrap().retained_prune_guarded);
    forget_note_days(&journal);
    assert!(!queue_upgrade_if_needed(root).unwrap());
    // The daily light scan does the work, and still keeps those rows.
    assert!(scan_journal(root, false).unwrap().retained_prune_guarded);
    assert_eq!(day(&journal), "20260401");
    let kept: i64 = open_index(root)
        .unwrap()
        .query_row(
            "SELECT count(*) FROM chunks WHERE path GLOB '20260717/*'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(kept, 1);
    assert!(listed(root).is_empty());
}

#[test]
fn a_segment_an_older_build_left_without_its_facet_regains_it_once() {
    const LIVE: &str = "22222222-2222-4222-8222-222222222222";
    const MERGED: &str = "77777777-7777-4777-8777-777777777777";
    let journal = Journal::new();
    let root = journal.path();
    let facets_dir = root.join("facets");
    fs::create_dir_all(facets_dir.join("studio")).unwrap();
    fs::write(
        facets_dir.join("studio").join("facet.json"),
        format!(r#"{{"id":"{LIVE}","title":"Studio"}}"#),
    )
    .unwrap();
    let retired = |decoy: &str| {
        fs::write(
            facets_dir.join("retired.json"),
            format!(
                r#"{{"names":{{
                    "atelier":{{"state":"merged","id":null,"successor":"{MERGED}"}},
                    {decoy}
                    "shop":{{"state":"merged","id":"{MERGED}","successor":"{LIVE}"}}
                }}}}"#
            ),
        )
        .unwrap();
    };
    retired(&format!(
        r#""barn":{{"state":"renamed","id":"{MERGED}","successor":"{MERGED}"}},"#
    ));
    let rel = "20260717/talk/090000_300/talents/activity.md";
    journal.save(rel, "a morning at the bench");
    journal.save(
        "20260717/talk/090000_300/talents/facets.json",
        r#"[{"facet":"atelier"}]"#,
    );
    scan_journal(root, true).unwrap();
    let facets = || -> Vec<String> {
        open_index(root)
            .unwrap()
            .prepare("SELECT facet_id FROM chunk_classification_facets WHERE path=?")
            .unwrap()
            .query_map([rel], |row| row.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    };
    let as_an_older_build_left_it = || {
        let conn = open_index(root).unwrap();
        conn.execute(
            "DELETE FROM chunk_classification_facets WHERE path=?",
            [rel],
        )
        .unwrap();
        conn.execute(
            "DELETE FROM index_meta WHERE key='retired_facets_followed'",
            [],
        )
        .unwrap();
    };
    let reclassify_listed = || listed_attempts(root, Token::Reclassify).unwrap().is_some();

    drain_now(root).unwrap();
    as_an_older_build_left_it();
    scan_journal(root, false).unwrap();
    assert!(reclassify_listed());
    let report = drain_now(root).unwrap();
    assert_eq!(report.failed, 0, "{report:?}");
    assert_eq!(facets(), [LIVE]);
    scan_journal(root, false).unwrap();
    assert!(!reclassify_listed(), "once is enough");

    // Nothing to do when no entry leads anywhere new.
    retired("");
    as_an_older_build_left_it();
    scan_journal(root, false).unwrap();
    assert!(!reclassify_listed());

    // And nothing is decided while the record can't be read.
    fs::write(facets_dir.join("retired.json"), "{").unwrap();
    as_an_older_build_left_it();
    scan_journal(root, false).unwrap();
    assert!(!reclassify_listed());
    retired(&format!(r#""barn":{{"state":"deleted","id":"{MERGED}"}},"#));
    scan_journal(root, false).unwrap();
    assert!(reclassify_listed());
}

#[test]
fn missing_facet_owned_memberships_self_heal_via_upgrade_queue_and_scan_without_looping() {
    const WORK_ID: &str = "11111111-1111-4111-8111-111111111111";

    let journal = Journal::new();
    let root = journal.path();
    let work_dir = root.join("facets/work");
    fs::create_dir_all(work_dir.join("entities/alice")).unwrap();
    fs::create_dir_all(work_dir.join("activities")).unwrap();
    // Initial declaration lacks a UUID id, simulating files indexed before id assignment.
    fs::write(work_dir.join("facet.json"), r#"{"title":"Work"}"#).unwrap();
    fs::write(
        work_dir.join("entities/alice/observations.jsonl"),
        "{\"content\":\"Met Alice about the studio build\",\"source_day\":\"20260401\"}\n",
    )
    .unwrap();
    fs::write(
        work_dir.join("activities/20260401.jsonl"),
        "{\"id\":\"a1\",\"title\":\"Studio review\",\"summary\":\"Checked plans with Alice\"}\n",
    )
    .unwrap();

    scan_journal(root, true).unwrap();

    let obs_rel = "facets/work/entities/alice/observations.jsonl";
    let act_rel = "facets/work/activities/20260401.jsonl";
    let facet_ids_for = |path: &str| -> Vec<String> {
        let conn = open_index(root).unwrap();
        let mut stmt = conn
            .prepare(
                "SELECT facet_id FROM chunk_classification_facets WHERE path=? ORDER BY facet_id",
            )
            .unwrap();
        stmt.query_map([path], |r| r.get::<_, String>(0))
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap()
    };

    // Indexed while id-less: classified as eligible facet_owned with zero memberships.
    {
        let conn = open_index(root).unwrap();
        let completed: i64 = conn
            .query_row(
                "SELECT completed FROM chunk_classification_backfill WHERE id=1",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(completed, 1);
        for rel in [obs_rel, act_rel] {
            let (basis, eligible): (String, i64) = conn
                .query_row(
                    "SELECT basis, eligible FROM chunk_classification WHERE path=?",
                    [rel],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .unwrap();
            assert_eq!((basis.as_str(), eligible), ("facet_owned", 1), "{rel}");
            assert!(facet_ids_for(rel).is_empty(), "{rel}");
        }
    }

    // Negative control: while facet.json still has no id, queue_upgrade_if_needed must not loop.
    assert!(!queue_upgrade_if_needed(root).unwrap());
    assert!(listed(root).is_empty());

    // Now assign a live UUID id to facet.json without touching file mtimes.
    fs::write(
        work_dir.join("facet.json"),
        format!(r#"{{"id":"{WORK_ID}","title":"Work"}}"#),
    )
    .unwrap();

    // Startup/tick upgrade check detects the healable gap and queues Reclassify once.
    assert!(queue_upgrade_if_needed(root).unwrap());
    assert_eq!(inspect(root).unwrap().keys, [Token::Reclassify.key()]);
    assert!(!queue_upgrade_if_needed(root).unwrap());

    let report = drain_now(root).unwrap();
    assert_eq!(report.failed, 0, "{report:?}");
    assert_eq!(facet_ids_for(obs_rel), vec![WORK_ID.to_owned()]);
    assert_eq!(facet_ids_for(act_rel), vec![WORK_ID.to_owned()]);

    // Steady state after healing: queue_upgrade_if_needed is a clean no-op.
    assert!(!queue_upgrade_if_needed(root).unwrap());
    assert!(listed(root).is_empty());

    // Ordinary incremental scan_journal(root, false) also self-heals missing facet_owned
    // memberships even when file stamps match and backfill.completed == 1.
    {
        let conn = open_index(root).unwrap();
        conn.execute("DELETE FROM chunk_classification_facets", [])
            .unwrap();
    }
    assert!(facet_ids_for(obs_rel).is_empty());
    assert!(facet_ids_for(act_rel).is_empty());

    scan_journal(root, false).unwrap();
    assert_eq!(facet_ids_for(obs_rel), vec![WORK_ID.to_owned()]);
    assert_eq!(facet_ids_for(act_rel), vec![WORK_ID.to_owned()]);
}

/// Speaker labels saved for `segments` of one day, each naming the same two
/// people, with their paths queued.
fn queue_speaker_labels(journal: &Journal, segments: &[&str]) {
    for segment in segments {
        let source = journal.save(
            &format!("20260101/desktop/{segment}/talents/speaker_labels.json"),
            r#"{"labels":[{"method":"user_assigned","confidence":"high","speaker":"one"},{"method":"user_assigned","confidence":"high","speaker":"two"}]}"#,
        );
        enqueue_path(journal.path(), &source).unwrap();
    }
}

/// The people a batch read stand for that batch only. Were they kept for the
/// whole drain, files served after a person changed would still be read
/// against the people as they were when the drain began.
#[test]
fn a_person_changed_between_batches_is_seen_by_the_next_batch() {
    if run_child_drain() {
        return;
    }
    let journal = Journal::new();
    let person = |id: &str, more: &str| {
        let dir = journal.path().join("entities").join(id);
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("entity.json"),
            format!(r#"{{"id":"{id}","name":"{id}","type":"Person"{more}}}"#),
        )
        .unwrap();
    };
    person("one", "");
    person("two", "");
    // More files than one batch holds.
    let segments: Vec<String> = (10..22).map(|hour| format!("{hour}0000_300")).collect();
    queue_speaker_labels(
        &journal,
        &segments.iter().map(String::as_str).collect::<Vec<_>>(),
    );
    let pairs = || -> usize {
        let conn = open_index(journal.path()).unwrap();
        let pairs: i64 = conn
            .query_row(
                "SELECT count(*) FROM edges WHERE kind='spoke-with'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        pairs as usize
    };
    let seam = journal.path().join("seam");
    fs::create_dir_all(&seam).unwrap();
    let mut child = child_drain(
        "todo::tests::a_person_changed_between_batches_is_seen_by_the_next_batch",
        journal.path(),
        &seam,
        "todo-batch-released",
    );
    wait_for(&seam.join("todo-batch-released.ready"));
    // The first batch found both people in each of its files.
    let first = pairs();
    assert!(0 < first && first < segments.len(), "{first}");
    // One of them may no longer be named; nothing queues a check of it.
    person("two", r#","blocked":true"#);
    fs::write(seam.join("todo-batch-released.release"), b"go").unwrap();
    assert!(child.0.wait().unwrap().success());

    let report: serde_json::Value =
        serde_json::from_slice(&fs::read(journal.path().join("drain-report.json")).unwrap())
            .unwrap();
    assert_eq!(report["processed"], segments.len(), "{report}");
    assert_eq!(pairs(), first, "the rest were read against the people now");
}

#[test]
fn a_batch_of_speaker_labels_reads_the_people_once() {
    // Listings of `entities/` while one drain serves `segments`.
    let listings = |segments: &[&str]| {
        let journal = Journal::new();
        for (id, name) in [("one", "One"), ("two", "Two")] {
            let dir = journal.path().join("entities").join(id);
            fs::create_dir_all(&dir).unwrap();
            fs::write(
                dir.join("entity.json"),
                format!(r#"{{"id":"{id}","name":"{name}","type":"Person"}}"#),
            )
            .unwrap();
        }
        queue_speaker_labels(&journal, segments);
        solstone_core_entity::reset_test_counters();
        let report = drain_now(journal.path()).unwrap();
        let listings = solstone_core_entity::entities_dir_listing_count();
        assert_eq!(
            (report.processed, report.failed),
            (segments.len(), 0),
            "{report:?}"
        );
        let conn = open_index(journal.path()).unwrap();
        let pairs: i64 = conn
            .query_row(
                "SELECT count(*) FROM edges WHERE kind='spoke-with'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(pairs as usize, segments.len(), "one pair a segment");
        listings
    };
    let one = listings(&["120000_300"]);
    assert!(one > 0, "the people are read");
    assert_eq!(
        listings(&["120000_300", "121000_300", "122000_300", "123000_300"]),
        one,
        "four files in a batch read the people as often as one"
    );
}

#[test]
fn upgrade_queue_purges_legacy_mentions_and_refreshes_legacy_me_screen_edges_without_looping() {
    let journal = Journal::new();
    let root = journal.path();
    fs::create_dir_all(root.join("entities/alice")).unwrap();
    fs::write(
        root.join("entities/alice/entity.json"),
        r#"{"name":"Alice Owner","type":"Person","is_principal":true}"#,
    )
    .unwrap();
    fs::create_dir_all(root.join("entities/bob")).unwrap();
    fs::write(
        root.join("entities/bob/entity.json"),
        r#"{"name":"Bob Colleague","type":"Person"}"#,
    )
    .unwrap();
    fs::create_dir_all(root.join("entities/me")).unwrap();
    fs::write(
        root.join("entities/me/entity.json"),
        r#"{"name":"Me","type":"Person"}"#,
    )
    .unwrap();
    let screen_rel = "20260430/default/090000_300/screen.jsonl";
    let screen_path = root.join("chronicle").join(screen_rel);
    fs::create_dir_all(screen_path.parent().unwrap()).unwrap();
    fs::write(
        &screen_path,
        r#"{"content":{"messaging":{"view":"conversation","app":"Messages","thread":"Bob","messages":[{"sender":"Me","timestamp":1,"text":"hi"},{"sender":"Bob Colleague","timestamp":2,"text":"hey"}]}}}
"#,
    )
    .unwrap();

    scan_journal(root, true).unwrap();

    // Simulate a pre-upgrade index: remove the two new markers, inject a legacy
    // speaker mention row, and downgrade the screen lookup + edge to legacy ("Me" -> "me").
    {
        let conn = open_index(root).unwrap();
        conn.execute(
            "DELETE FROM edge_files WHERE path IN ('edges:retire-speaker-mentions', 'edges:principal')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO edges(src, dst, kind, directed, source, path, weight) VALUES \
             ('alice', 'just', 'mentioned', 1, 'mention', '20260430/default/090000_300/talents/speaker_labels.json', 9)",
            [],
        )
        .unwrap();
        conn.execute("DELETE FROM edges WHERE path = ?", [screen_rel])
            .unwrap();
        conn.execute(
            "INSERT INTO edges(src, dst, kind, directed, source, path, weight) VALUES \
             ('bob', 'me', 'messaged-with', 0, 'messaging', ?, 2)",
            [screen_rel],
        )
        .unwrap();
        conn.execute(
            "UPDATE edge_lookups SET confident = 0, entity_id = 'me' WHERE path = ? AND name = 'Me'",
            [screen_rel],
        )
        .unwrap();
    }

    // Corrupt journal config must not loop queue_upgrade_if_needed.
    fs::create_dir_all(root.join("config")).unwrap();
    fs::write(root.join("config/journal.json"), "{corrupt").unwrap();
    assert!(!queue_upgrade_if_needed(root).unwrap());
    assert!(listed(root).is_empty());
    fs::remove_file(root.join("config/journal.json")).unwrap();

    // Healthy config: queues EntitySearch once, does not double-queue.
    assert!(queue_upgrade_if_needed(root).unwrap());
    assert_eq!(inspect(root).unwrap().keys, [Token::EntitySearch.key()]);
    assert!(!queue_upgrade_if_needed(root).unwrap());

    // First drain runs EntitySearch (purges mentions, marks screen file stale, queues Edges);
    // second drain runs Edges (re-extracts screen file onto alice).
    let report = drain_now(root).unwrap();
    assert_eq!(report.failed, 0, "{report:?}");
    let report = drain_now(root).unwrap();
    assert_eq!(report.failed, 0, "{report:?}");

    let conn = open_index(root).unwrap();
    let legacy_mentions: i64 = conn
        .query_row(
            "SELECT count(*) FROM edges WHERE kind = 'mentioned' AND source = 'mention'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(legacy_mentions, 0);
    let messaging: Vec<(String, String)> = conn
        .prepare("SELECT src, dst FROM edges WHERE kind = 'messaged-with' AND path = ?")
        .unwrap()
        .query_map([screen_rel], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(messaging, vec![("alice".to_owned(), "bob".to_owned())]);
    let upgraded_mode: i64 = conn
        .query_row(
            "SELECT confident FROM edge_lookups WHERE path = ? AND name = 'Me'",
            [screen_rel],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(upgraded_mode, 2);
    drop(conn);

    // Steady state: no further upgrade queued.
    assert!(!queue_upgrade_if_needed(root).unwrap());
    assert!(listed(root).is_empty());
}

#[test]
fn excluded_written_chats_from_an_older_index_heal_via_upgrade_queue_without_looping() {
    let journal = Journal::new();
    let root = journal.path();
    let chat = root.join("chronicle/20260804/laptop/120000_300/claude_code_transcript.jsonl");
    fs::create_dir_all(chat.parent().unwrap()).unwrap();
    fs::write(
        &chat,
        concat!(
            "{\"source\":\"claude_code\",\"first_sent_at\":\"2026-08-04T18:00:00Z\",\"last_sent_at\":\"2026-08-04T18:00:00Z\"}\n",
            "{\"start\":null,\"text\":\"Here is the plan.\",\"speaker\":\"Assistant\",\"is_owner\":false,\"source\":\"claude_code\",\"sent_at\":null}\n",
            "{\"start\":\"12:00:00\",\"text\":\"rename the zyzzogeton module\",\"speaker\":\"You\",\"is_owner\":true,\"source\":\"claude_code\",\"sent_at\":\"2026-08-04T18:00:00Z\"}\n",
        ),
    )
    .unwrap();
    // A generic text conversation stays excluded; it must never make the check loop.
    let text = root.join("chronicle/20260804/import.text/130000_300/conversation_transcript.jsonl");
    fs::create_dir_all(text.parent().unwrap()).unwrap();
    fs::write(
        &text,
        "{\"start\":\"13:00:00\",\"text\":\"a pasted note\",\"speaker\":\"You\"}\n",
    )
    .unwrap();

    scan_journal(root, true).unwrap();

    let row = |glob: &str| -> (String, Option<String>, i64, i64) {
        let conn = open_index(root).unwrap();
        conn.query_row(
            "SELECT path, basis, eligible, (SELECT COUNT(*) FROM chunks WHERE chunks.path = c.path) \
             FROM chunk_classification c WHERE path GLOB ?",
            [glob],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .unwrap()
    };
    let (chat_rel, basis, eligible, chunks_before) = row("*claude_code_transcript.jsonl");
    assert_eq!((basis.as_deref(), eligible), (Some("segment_assigned"), 1));
    assert!(chunks_before > 0);
    let (_, text_basis, text_eligible, _) = row("*import.text/*conversation_transcript.jsonl");
    assert_eq!((text_basis, text_eligible), (None, 0));

    // Simulate an index built before chats were admissible: the literal stored shape.
    {
        let conn = open_index(root).unwrap();
        conn.execute(
            "DELETE FROM chunk_classification_facets WHERE path = ?",
            [&chat_rel],
        )
        .unwrap();
        conn.execute(
            "UPDATE chunk_classification SET category = NULL, basis = NULL, eligible = 0, unclassified = 0 WHERE path = ?",
            [&chat_rel],
        )
        .unwrap();
    }

    assert!(queue_upgrade_if_needed(root).unwrap());
    assert_eq!(inspect(root).unwrap().keys, [Token::Reclassify.key()]);
    assert!(!queue_upgrade_if_needed(root).unwrap());

    let report = drain_now(root).unwrap();
    assert_eq!(report.failed, 0, "{report:?}");
    let (_, basis, eligible, chunks_after) = row("*claude_code_transcript.jsonl");
    assert_eq!((basis.as_deref(), eligible), (Some("segment_assigned"), 1));
    assert_eq!(chunks_after, chunks_before, "reclassifying never re-chunks");

    // Healed, and the still-excluded text import does not re-queue anything.
    assert!(!queue_upgrade_if_needed(root).unwrap());
    assert!(listed(root).is_empty());
    let (_, text_basis, text_eligible, _) = row("*import.text/*conversation_transcript.jsonl");
    assert_eq!((text_basis, text_eligible), (None, 0));
}

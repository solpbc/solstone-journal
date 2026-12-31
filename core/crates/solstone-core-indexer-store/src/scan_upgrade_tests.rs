// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What a scan reads again, once, because an older build indexed it without
//! something this one keeps.

#![allow(clippy::disallowed_methods, clippy::disallowed_types)]

use std::cell::Cell;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use rusqlite::params;
use serde_json::{Value, json};

use crate::hide_tests::Journal;

/// 2026-03-07 03:00 UTC, still the evening of the 6th in Denver.
const EVENING_MS: i64 = 1_772_852_400_000;

fn denver(name: &str) -> Journal {
    let journal = Journal::new(name);
    set_denver(&journal);
    journal
}

fn set_denver(journal: &Journal) {
    journal.write(
        "config/journal.json",
        r#"{"identity":{"timezone":"America/Denver"}}"#,
    );
}

fn save_notes(journal: &Journal, folder: &str, rows: &[Value]) -> String {
    let rel = format!("facets/work/entities/{folder}/observations.jsonl");
    journal.lines(&rel, rows);
    rel
}

/// Where a journal file named with slashes is, on any system.
fn file(root: &Path, rel: &str) -> PathBuf {
    rel.split('/')
        .fold(root.to_path_buf(), |path, part| path.join(part))
}

/// The day of each entry of a file, by position, as search and its lookup hold
/// it. The two must agree.
fn days(journal: &Journal, rel: &str) -> Vec<String> {
    let conn = journal.conn();
    let mut statement = conn
        .prepare(
            "SELECT c.day, s.day FROM chunks c JOIN chunk_sources s ON s.rowid = c.rowid \
             WHERE c.path=? ORDER BY c.idx",
        )
        .unwrap();
    let rows = statement
        .query_map([rel], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    rows.into_iter()
        .map(|(day, lookup)| {
            assert_eq!(day, lookup, "{rel}");
            day
        })
        .collect()
}

/// Leave the index as a build that gave notes no day left it.
fn forget_note_days(journal: &Journal) {
    journal
        .conn()
        .execute_batch(
            "UPDATE chunks SET day='' WHERE path GLOB 'facets/*/entities/*/observations.jsonl';
             UPDATE chunk_sources SET day='' WHERE path GLOB 'facets/*/entities/*/observations.jsonl';
             DELETE FROM index_meta WHERE key='note_days';",
        )
        .unwrap();
}

#[test]
fn each_note_is_indexed_on_its_own_day() {
    let journal = denver("note-days");
    let rel = save_notes(
        &journal,
        "ann",
        &[
            json!({"content": "compact", "source_day": "20260304", "observed_at": EVENING_MS}),
            json!({"content": "dashed", "source_day": "2026-03-05", "observed_at": EVENING_MS}),
            json!({"content": "number", "observed_at": EVENING_MS}),
            json!({"content": "numeric text", "observed_at": EVENING_MS.to_string()}),
            json!({"content": "written time", "observed_at": "2026-03-08T02:30:00Z"}),
            json!({"content": "no such day", "source_day": "20261399", "observed_at": EVENING_MS}),
            json!({"content": "still to come", "source_day": "99990101", "observed_at": EVENING_MS}),
            json!({"content": "neither"}),
            json!({"content": "unreadable", "source_day": "soon", "observed_at": "soon"}),
            json!({"content": "only to come", "source_day": "99990101"}),
        ],
    );
    let report = journal.scan(true);
    assert_eq!(report.failed, 0, "{report:?}");
    assert_eq!(
        days(&journal, &rel),
        [
            "20260304", "20260305", "20260306", "20260306", "20260307", "20260306", "20260306", "",
            "", ""
        ]
    );
}

#[test]
fn a_note_waits_for_its_day_while_settings_cant_be_read() {
    let journal = denver("note-days-settings");
    let dated = save_notes(
        &journal,
        "ann",
        &[json!({"content": "annnoteneedle", "source_day": "20260304"})],
    );
    let written = save_notes(
        &journal,
        "bob",
        &[
            json!({"content": "bobnoteneedle", "observed_at": EVENING_MS}),
            json!({"content": "named", "source_day": "20260304"}),
        ],
    );
    journal.write("config/journal.json", "{ damaged");
    journal.scan(false);
    // Nothing is guessed, and nothing leaves search meanwhile.
    assert_eq!(days(&journal, &written), ["", "20260304"]);
    assert_eq!(journal.search("bobnoteneedle"), [(written.clone(), 0)]);
    assert_eq!(journal.stored_mtime(&written), Some(-1));
    assert!(journal.failures_named().contains(&written));
    // A note that names its own day needs no settings.
    assert_eq!(days(&journal, &dated), ["20260304"]);
    assert!(journal.stored_mtime(&dated).is_some_and(|mtime| mtime > 0));

    set_denver(&journal);
    journal.scan(false);
    assert_eq!(days(&journal, &written), ["20260306", "20260304"]);
    assert!(
        journal
            .stored_mtime(&written)
            .is_some_and(|mtime| mtime > 0)
    );
}

#[test]
fn notes_an_older_build_indexed_gain_their_days_once() {
    let journal = denver("note-days-upgrade");
    let rel = save_notes(
        &journal,
        "ann",
        &[
            json!({"content": "named", "source_day": "20260304"}),
            json!({"content": "written", "observed_at": EVENING_MS}),
        ],
    );
    journal.scan(true);
    forget_note_days(&journal);

    let report = journal.scan(false);
    assert_eq!(report.failed, 0, "{report:?}");
    assert_eq!(days(&journal, &rel), ["20260304", "20260306"]);
    assert_eq!(report.indexed, 1, "{report:?}");
    assert_eq!(journal.scan(false).indexed, 0);
}

#[test]
fn notes_on_days_with_no_other_file_stay_when_days_go() {
    let journal = denver("note-days-gone");
    let walk = "chronicle/20260304/default/090000_300/talents/walk.md";
    journal.write(walk, "A walk by the river.\n");
    let rel = save_notes(
        &journal,
        "ann",
        &[
            json!({"content": "that day", "source_day": "20260304"}),
            json!({"content": "a day of its own", "source_day": "20260110"}),
        ],
    );
    journal.scan(true);
    fs::remove_dir_all(journal.path().join("chronicle").join("20260304")).unwrap();
    for full in [false, true] {
        journal.scan(full);
        assert_eq!(journal.rows(&rel).len(), 2, "full: {full}");
    }
}

#[test]
fn notes_of_someone_hidden_deleted_or_merged_stay_out_when_read_again() {
    let journal = denver("note-days-hidden");
    let folders = ["ann", "bob", "cam", "dan"];
    for folder in folders {
        journal.entity(folder, folder, false);
        journal.link("work", folder, json!({"entity_id": folder}));
    }
    let [ann, bob, cam, dan] =
        folders.map(|folder| journal.notes("work", folder, &format!("{folder}noteneedle")));
    journal.scan(true);
    // Hidden, deleted, and merged into Ann.
    journal.entity("bob", "bob", true);
    journal.link(
        "work",
        "bob",
        json!({"entity_id": "bob", "detached": true, "detached_by": "hide"}),
    );
    journal.rescan(&bob);
    for gone in ["cam", "dan"] {
        let link = file(journal.path(), &format!("facets/work/entities/{gone}"));
        fs::remove_dir_all(link).unwrap();
        fs::remove_dir_all(journal.path().join("entities").join(gone)).unwrap();
    }
    save_notes(
        &journal,
        "ann",
        &[
            json!({"content": "annnoteneedle", "source_day": "20260304"}),
            json!({"content": "dannoteneedle", "source_day": "20260305"}),
        ],
    );
    let stay_out = || {
        for rel in [&bob, &cam, &dan] {
            assert!(journal.rows(rel).is_empty(), "{rel}");
        }
        assert!(journal.search("bobnoteneedle").is_empty());
        assert!(journal.search("camnoteneedle").is_empty());
        assert_eq!(journal.search("dannoteneedle"), [(ann.clone(), 1)]);
    };
    journal.scan(false);
    stay_out();

    forget_note_days(&journal);
    journal
        .conn()
        .execute(
            "UPDATE files SET mtime=-1 WHERE path GLOB 'facets/*/entities/*/observations.jsonl'",
            [],
        )
        .unwrap();
    journal.scan(false);
    stay_out();
}

const LOST: &str = "chronicle/20260304/default/090000_300/talents/packing.md";
const WITH_LOST_INTRODUCTION: &str =
    "# Camping\n\nBring the tentneedle.\n\n| Item | Count |\n| --- | --- |\n";

/// A journal of notes with and without tables, only the first of which an
/// older build indexed without its introduction.
fn journal_with_tables(name: &str) -> Journal {
    let journal = denver(name);
    let talents = "chronicle/20260304/default/090000_300/talents";
    journal.write(LOST, WITH_LOST_INTRODUCTION);
    journal.write(
        &format!("{talents}/rows.md"),
        "Bring these.\n\n| Item | Count |\n| --- | --- |\n| rope | 2 |\n",
    );
    journal.write(
        &format!("{talents}/untitled.md"),
        "# Camping\n\n| Item | Count |\n| --- | --- |\n",
    );
    journal.write(&format!("{talents}/plain.md"), "A walk by the river.\n");
    let report = journal.scan(true);
    assert_eq!(report.failed, 0, "{report:?}");
    journal
}

fn indexed_as(rel: &str) -> &str {
    rel.strip_prefix("chronicle/").unwrap()
}

/// Leave the index as a build that dropped the introduction left it.
fn forget_table_introductions(journal: &Journal) {
    let conn = journal.conn();
    for table in ["chunk_sources", "chunks"] {
        conn.execute(
            &format!("DELETE FROM {table} WHERE path=?"),
            [indexed_as(LOST)],
        )
        .unwrap();
    }
    conn.execute("DELETE FROM index_meta WHERE key='table_introductions'", [])
        .unwrap();
}

#[test]
fn only_notes_that_lost_a_tables_introduction_are_read_again_and_only_once() {
    let journal = journal_with_tables("table-upgrade");
    forget_table_introductions(&journal);

    let report = journal.scan(false);
    assert_eq!(report.failed, 0, "{report:?}");
    assert_eq!(
        journal.search("tentneedle"),
        [(indexed_as(LOST).to_owned(), 0)]
    );
    assert_eq!(report.indexed, 1, "{report:?}");
    assert_eq!(journal.scan(false).indexed, 0);
}

#[test]
fn one_unreadable_note_doesnt_make_the_table_check_start_over() {
    let journal = journal_with_tables("table-upgrade-unreadable");
    forget_table_introductions(&journal);
    let path = file(journal.path(), LOST);
    let modified = fs::metadata(&path).unwrap().modified().unwrap();
    let damage = |bytes: &[u8]| {
        fs::write(&path, bytes).unwrap();
        fs::File::options()
            .write(true)
            .open(&path)
            .unwrap()
            .set_modified(modified)
            .unwrap();
    };
    let mut damaged = WITH_LOST_INTRODUCTION.as_bytes().to_vec();
    let last = damaged.len() - 1;
    damaged[last] = 0xff;
    damage(&damaged);

    journal.scan(false);
    // Only that note is left to try again; the check itself is over.
    assert_eq!(journal.stored_mtime(indexed_as(LOST)), Some(-1));
    let done: String = journal
        .conn()
        .query_row(
            "SELECT value FROM index_meta WHERE key='table_introductions'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(done, "1");

    damage(WITH_LOST_INTRODUCTION.as_bytes());
    let report = journal.scan(false);
    assert_eq!(report.indexed, 1, "{report:?}");
    assert_eq!(
        journal.search("tentneedle"),
        [(indexed_as(LOST).to_owned(), 0)]
    );
}

#[test]
fn notes_away_during_the_table_check_are_read_again_when_they_return() {
    let journal = journal_with_tables("table-upgrade-away");
    forget_table_introductions(&journal);
    let chronicle = journal.path().join("chronicle");
    let away = journal.path().join("away");
    fs::rename(&chronicle, &away).unwrap();
    assert!(journal.scan(false).retained_prune_guarded);

    fs::rename(&away, &chronicle).unwrap();
    let report = journal.scan(false);
    assert_eq!(report.failed, 0, "{report:?}");
    assert_eq!(
        journal.search("tentneedle"),
        [(indexed_as(LOST).to_owned(), 0)]
    );
    assert_eq!(journal.scan(false).indexed, 0);
}

#[test]
fn a_table_check_stopped_partway_goes_on_from_there() {
    let journal = denver("table-upgrade-stopped");
    journal.scan(true);
    let mut conn = journal.conn();
    conn.execute("DELETE FROM index_meta WHERE key='table_introductions'", [])
        .unwrap();
    let step = super::TABLE_INTRODUCTIONS_STEP;
    let mut files = BTreeMap::new();
    for index in 0..step + 40 {
        let rel = format!("20260304/default/090000_300/talents/note-{index:04}.md");
        // One before the first commit, and one the check stops short of.
        let lost = index == 3 || index == step + 30;
        let text = if lost {
            WITH_LOST_INTRODUCTION
        } else {
            "Plain.\n"
        };
        journal.write(&format!("chronicle/{rel}"), text);
        conn.execute(
            "INSERT INTO files(path, mtime) VALUES (?, ?)",
            params![rel, 7],
        )
        .unwrap();
        let path = file(&journal.path().join("chronicle"), &rel);
        files.insert(rel, path);
    }
    let calls = Cell::new(0);
    let mut check = |stop_after: usize| {
        calls.set(0);
        super::reindex_table_introductions_once(&mut conn, &files, &|| {
            calls.set(calls.get() + 1);
            if calls.get() > stop_after {
                Err("stopped".to_owned())
            } else {
                Ok(())
            }
        })
    };
    assert!(check(step + 10).is_err());
    // What was found before the stop stays found, and the rest is read once.
    assert_eq!(check(usize::MAX).unwrap(), 1);
    assert!(calls.get() < step, "{}", calls.get());
    assert_eq!(check(usize::MAX).unwrap(), 0);
    assert_eq!(calls.get(), 0);
    let left: i64 = conn
        .query_row("SELECT count(*) FROM files WHERE mtime=-1", [], |row| {
            row.get(0)
        })
        .unwrap();
    assert_eq!(left, 2);
}

/// A saved item and a document with a display receipt, both read again by
/// their full path through `root`.
fn read_again_by_full_path(journal: &Journal, root: &Path) {
    use sha2::{Digest, Sha256};
    let segment = "20260304/import.email/090000_300";
    journal.write(
        &format!("chronicle/{segment}/conversation_transcript.jsonl"),
        "{\"start\":\"09:00:00\",\"text\":\"see attached\",\"speaker\":\"You\"}\n",
    );
    let item = format!("{segment}/items/{}/note_transcript.md", "a".repeat(64));
    journal.write(&format!("chronicle/{item}"), "The itemneedle.\n");
    let topics = "20260304/default/090000_300/talents/topics.md";
    let text = "The topicneedle.\n";
    journal.write(&format!("chronicle/{topics}"), text);
    journal.json(
        &format!("chronicle/{topics}.display"),
        json!({
            "version": 1,
            "source_sha256": format!("{:x}", Sha256::digest(text)),
            "spans": [],
        }),
    );
    for rel in [item.as_str(), topics] {
        let path = file(&root.join("chronicle"), rel);
        let status = crate::scan::rescan_file(root, &path).unwrap();
        assert!(
            matches!(status, crate::scan::RescanFileStatus::Indexed { .. }),
            "{rel}: {status:?}"
        );
    }
    assert_eq!(journal.search("itemneedle"), [(item, 0)]);
    let stamp: Option<String> = journal
        .conn()
        .query_row(
            "SELECT display_stamp FROM files WHERE path=?",
            [topics],
            |row| row.get(0),
        )
        .unwrap();
    assert!(stamp.is_some(), "its display receipt reads");
}

#[test]
fn a_saved_file_is_read_again_by_its_full_path() {
    let journal = denver("full-path");
    read_again_by_full_path(&journal, journal.path());
}

#[cfg(unix)]
#[test]
fn a_saved_file_is_read_again_by_its_full_path_when_the_journals_path_is_a_symlink() {
    let journal = denver("full-path-linked");
    let link = crate::test_support::reserve_temp_path("solstone-hide-full-path-link");
    std::os::unix::fs::symlink(journal.path(), &link).unwrap();
    read_again_by_full_path(&journal, &link);
    fs::remove_file(link).unwrap();
}

#[test]
fn labels_reach_an_older_index_and_never_a_connection() {
    let journal = denver("labels");
    journal.json(
        "entities/ann/entity.json",
        json!({
            "id": "ann", "name": "Ann Lee", "type": "Company",
            "label": {"text": "labelneedle", "set_by": "owner"},
        }),
    );
    journal.scan(true);
    // An older build wrote the entry without its label.
    let conn = journal.conn();
    let content = "UPDATE chunks SET content=? WHERE path='entity_search:ann'";
    assert_eq!(conn.execute(content, ["Ann Lee (Company)"]).unwrap(), 1);
    drop(conn);

    journal.scan(false);
    let found: Vec<String> = journal
        .conn()
        .prepare("SELECT path FROM chunks WHERE chunks MATCH 'labelneedle'")
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(found, ["entity_search:ann"]);
    // A connection's search takes only what is marked eligible here.
    let shared: i64 = journal
        .conn()
        .query_row(
            "SELECT count(*) FROM chunk_classification \
             WHERE path GLOB 'entity_search:*' AND eligible=1",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(shared, 0);
}

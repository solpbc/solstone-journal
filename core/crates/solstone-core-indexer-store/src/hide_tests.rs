// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What a hide keeps out of search, and what it leaves there.

#![allow(clippy::disallowed_methods, clippy::disallowed_types)]

use std::fs::{self, File};
use std::path::{Path, PathBuf};

use rusqlite::Connection;
use serde_json::{Value, json};

use crate::db::{db_path, reset_index};
use crate::generation::read_last_scan;
use crate::scan::{RescanFileStatus, ScanReport, rescan_file, scan_journal};

pub(crate) struct Journal(pub(crate) PathBuf);

impl Journal {
    pub(crate) fn new(name: &str) -> Self {
        let root = crate::test_support::reserve_temp_path(&format!("solstone-hide-{name}"));
        let journal = Self(root);
        journal.write("config/journal.json", r#"{"identity":{"timezone":"UTC"}}"#);
        journal
    }

    pub(crate) fn path(&self) -> &Path {
        &self.0
    }

    pub(crate) fn write(&self, rel: &str, text: &str) {
        self.write_bytes(rel, text.as_bytes());
    }

    pub(crate) fn write_bytes(&self, rel: &str, bytes: &[u8]) {
        let path = self.0.join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }

    /// Change a file's bytes and keep its modification time, as a store
    /// written in the same second, or an index older than its rules, sees it.
    pub(crate) fn rewrite_keeping_time(&self, rel: &str, text: &str) {
        let path = self.0.join(rel);
        let modified = fs::metadata(&path).unwrap().modified().unwrap();
        fs::write(&path, text).unwrap();
        File::options()
            .write(true)
            .open(&path)
            .unwrap()
            .set_modified(modified)
            .unwrap();
    }

    pub(crate) fn json(&self, rel: &str, value: Value) {
        self.write(rel, &value.to_string());
    }

    pub(crate) fn lines(&self, rel: &str, rows: &[Value]) {
        let text: String = rows.iter().map(|row| format!("{row}\n")).collect();
        self.write(rel, &text);
    }

    pub(crate) fn hide_names(&self, facet: &str, names: &[&str]) {
        let names: Vec<Value> = names
            .iter()
            .map(|name| json!({"name": name, "hidden_at": "2026-11-11T07:00:00Z"}))
            .collect();
        self.json(
            &format!("facets/{facet}/hidden-names.json"),
            json!({ "names": names }),
        );
    }

    pub(crate) fn entity(&self, id: &str, name: &str, blocked: bool) {
        self.json(
            &format!("entities/{id}/entity.json"),
            json!({"id": id, "name": name, "blocked": blocked}),
        );
    }

    pub(crate) fn link(&self, facet: &str, folder: &str, link: Value) {
        self.json(
            &format!("facets/{facet}/entities/{folder}/entity.json"),
            link,
        );
    }

    pub(crate) fn notes(&self, facet: &str, folder: &str, text: &str) -> String {
        let rel = format!("facets/{facet}/entities/{folder}/observations.jsonl");
        self.lines(
            &rel,
            &[json!({"content": text, "observed_at": 1772658000000_i64, "source_day": "20260304"})],
        );
        rel
    }

    pub(crate) fn detected(&self, facet: &str, day: &str, names: &[&str]) -> String {
        let rel = format!("facets/{facet}/entities/{day}.jsonl");
        let rows: Vec<Value> = names
            .iter()
            .map(|name| json!({"type": "Person", "name": name, "description": format!("{name} was here")}))
            .collect();
        self.lines(&rel, &rows);
        rel
    }

    pub(crate) fn scan(&self, full: bool) -> ScanReport {
        scan_journal(&self.0, full).unwrap()
    }

    pub(crate) fn rescan(&self, rel: &str) -> RescanFileStatus {
        rescan_file(&self.0, Path::new(rel)).unwrap()
    }

    pub(crate) fn conn(&self) -> Connection {
        Connection::open(db_path(&self.0)).unwrap()
    }

    /// The indexed entries of a file, by position.
    pub(crate) fn rows(&self, rel: &str) -> Vec<(i64, String)> {
        let conn = self.conn();
        let mut statement = conn
            .prepare("SELECT idx, content FROM chunks WHERE path=? ORDER BY idx")
            .unwrap();
        statement
            .query_map([rel], |row| Ok((row.get(0)?, row.get(1)?)))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    }

    /// Every indexed entry of a journal file that holds `word`. The entity
    /// search's own rows aren't files and aren't counted.
    pub(crate) fn search(&self, word: &str) -> Vec<(String, i64)> {
        let conn = self.conn();
        let mut statement = conn
            .prepare(
                "SELECT path, idx FROM chunks WHERE chunks MATCH ? \
                 AND path NOT LIKE 'entity_search:%' ORDER BY path, idx",
            )
            .unwrap();
        statement
            .query_map([word], |row| Ok((row.get(0)?, row.get(1)?)))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    }

    pub(crate) fn stored_mtime(&self, rel: &str) -> Option<i64> {
        use rusqlite::OptionalExtension;
        self.conn()
            .query_row("SELECT mtime FROM files WHERE path=?", [rel], |row| {
                row.get(0)
            })
            .optional()
            .unwrap()
    }

    pub(crate) fn failures_named(&self) -> Vec<String> {
        read_last_scan(&self.conn())
            .unwrap()
            .map(|receipt| {
                receipt
                    .failures
                    .into_iter()
                    .filter_map(|f| f.path)
                    .collect()
            })
            .unwrap_or_default()
    }
}

impl Drop for Journal {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn activity(id: &str, title: &str, hidden: bool) -> Value {
    json!({"id": id, "title": title, "created_at": 1772658000000_i64, "hidden": hidden})
}

fn body_record(id: &str, title: &str) -> Value {
    json!({
        "id": id,
        "source": "body",
        "activity": "walk",
        "title": title,
        "created_at": 1772658000000_i64,
        "edits": [{"actor": "owner:page", "fields": ["title"], "timestamp": "2026-03-04T10:00:00Z"}],
    })
}

const ACTIVITIES: &str = "facets/work/activities/20260304.jsonl";

#[test]
fn a_hidden_activity_leaves_search_and_every_other_entry_keeps_its_position() {
    let journal = Journal::new("positions");
    journal.lines(
        ACTIVITIES,
        &[
            activity("a", "alphaneedle", false),
            activity("b", "bravoneedle", true),
            activity("c", "charlieneedle", false),
            body_record("d", "deltaneedle"),
        ],
    );
    let report = journal.scan(true);
    assert_eq!(report.failed, 0, "{report:?}");
    let positions: Vec<i64> = journal.rows(ACTIVITIES).iter().map(|row| row.0).collect();
    assert_eq!(positions, [0, 2, 3]);
    assert!(journal.search("bravoneedle").is_empty());
    assert_eq!(
        journal.search("charlieneedle"),
        [(ACTIVITIES.to_owned(), 2)]
    );
    assert_eq!(journal.search("deltaneedle"), [(ACTIVITIES.to_owned(), 3)]);

    // Unhidden, it is back at its own position and nothing else moved.
    journal.lines(
        ACTIVITIES,
        &[
            activity("a", "alphaneedle", false),
            activity("b", "bravoneedle", false),
            activity("c", "charlieneedle", false),
            body_record("d", "deltaneedle"),
        ],
    );
    journal.rescan(ACTIVITIES);
    assert_eq!(journal.search("bravoneedle"), [(ACTIVITIES.to_owned(), 1)]);
    assert_eq!(journal.search("deltaneedle"), [(ACTIVITIES.to_owned(), 3)]);
}

#[test]
fn a_hidden_body_entry_leaves_search() {
    let journal = Journal::new("hidden-body");
    let mut hidden = body_record("d", "deltaneedle");
    hidden["hidden"] = json!(true);
    journal.lines(
        ACTIVITIES,
        &[
            activity("a", "alphaneedle", false),
            hidden,
            body_record("e", "echoneedle"),
        ],
    );
    journal.scan(true);
    assert!(journal.search("deltaneedle").is_empty());
    assert_eq!(journal.search("echoneedle"), [(ACTIVITIES.to_owned(), 2)]);
}

#[test]
fn a_day_of_only_hidden_rows_is_current_on_the_next_scan() {
    let journal = Journal::new("all-hidden");
    journal.lines(
        ACTIVITIES,
        &[
            activity("a", "alphaneedle", true),
            activity("b", "bravoneedle", true),
        ],
    );
    let retired = "facets/work/activities/20260305.jsonl";
    journal.lines(
        retired,
        &[
            json!({"id": "p", "title": "plannedneedle", "source": "anticipated", "created_at": 1}),
            activity("q", "quietneedle", true),
        ],
    );
    let first = journal.scan(true);
    assert_eq!(first.failed, 0, "{first:?}");
    assert!(journal.rows(ACTIVITIES).is_empty());
    assert!(journal.rows(retired).is_empty());
    let second = journal.scan(false);
    assert_eq!(second.indexed, 0, "{second:?}");
    let third = journal.scan(true);
    assert_eq!(third.indexed, 0, "{third:?}");
}

#[test]
fn a_name_hidden_after_indexing_leaves_search_and_its_neighbours_keep_their_positions() {
    let journal = Journal::new("name-after");
    let day = journal.detected("work", "20260304", &["Bob Smith", "Alice Jones"]);
    journal.scan(true);
    assert_eq!(journal.search("Bob").len(), 1);

    journal.hide_names("work", &["bob smith"]);
    // The hide's hint re-renders the day: a forced rescan of the same bytes.
    journal.rescan(&day);
    assert!(journal.search("Bob").is_empty());
    // Alice keeps the position the Entities search reads her name back from.
    assert_eq!(journal.search("Alice"), [(day.clone(), 1)]);

    // A new day that names Bob lands hidden.
    let later = journal.detected("work", "20260310", &["Bob Smith", "Carol"]);
    journal.scan(false);
    assert!(journal.search("Bob").is_empty());
    assert_eq!(journal.search("Carol"), [(later.clone(), 1)]);
    // Another facet has hidden nothing.
    let elsewhere = journal.detected("home", "20260304", &["Bob Smith"]);
    journal.scan(false);
    assert_eq!(journal.search("Bob"), [(elsewhere, 0)]);

    // Unhidden, Bob is back where he was.
    journal.hide_names("work", &[]);
    journal.rescan(&day);
    journal.rescan(&later);
    assert!(journal.search("Bob").contains(&(day, 0)));
    assert!(journal.search("Bob").contains(&(later, 0)));
}

/// A hidden entity, linked in a facet: its notes and the detections that name
/// it leave that facet's search; a visible person beside it stays.
fn hidden_entity_journal(name: &str, link: Value, blocked: bool) -> (Journal, String, String) {
    let journal = Journal::new(name);
    journal.entity("bob", "Bob Smith", blocked);
    journal.link("work", "bob", link);
    let bob_notes = journal.notes("work", "bob", "bobnoteneedle");
    journal.entity("ann", "Ann Lee", false);
    journal.link("work", "ann", json!({"entity_id": "ann"}));
    let ann_notes = journal.notes("work", "ann", "annnoteneedle");
    journal.detected("work", "20260304", &["Bob Smith", "Alice Jones"]);
    (journal, bob_notes, ann_notes)
}

fn assert_bob_hidden(journal: &Journal, ann_notes: &str) {
    assert!(journal.search("bobnoteneedle").is_empty());
    assert!(journal.search("Bob").is_empty());
    assert_eq!(journal.search("annnoteneedle"), [(ann_notes.to_owned(), 0)]);
    assert_eq!(
        journal.search("Alice"),
        [("facets/work/entities/20260304.jsonl".to_owned(), 1)]
    );
}

#[test]
fn a_link_the_hide_marked_hides_its_notes_and_detections() {
    let (journal, _, ann_notes) = hidden_entity_journal(
        "marked",
        json!({"entity_id": "bob", "detached": true, "detached_by": "hide"}),
        true,
    );
    let report = journal.scan(true);
    assert_eq!(report.failed, 0, "{report:?}");
    assert_bob_hidden(&journal, &ann_notes);
}

#[test]
fn an_owner_detached_link_of_a_hidden_entity_hides_like_a_marked_one() {
    // Detached by the owner first and hidden after, or hidden before the hide
    // marked links: the link carries no mark, the entity says blocked.
    let (journal, _, ann_notes) = hidden_entity_journal(
        "owner-detached",
        json!({"entity_id": "bob", "detached": true}),
        true,
    );
    journal.scan(true);
    assert_bob_hidden(&journal, &ann_notes);
}

#[test]
fn an_owner_detached_link_of_a_visible_entity_stays_in_search() {
    let (journal, bob_notes, _) = hidden_entity_journal(
        "owner-detached-visible",
        json!({"entity_id": "bob", "detached": true}),
        false,
    );
    journal.scan(true);
    assert_eq!(journal.search("bobnoteneedle"), [(bob_notes, 0)]);
    assert_eq!(journal.search("Bob").len(), 1);
}

/// Deleting, merging or moving a person takes their notes away before the
/// index hears of it.
#[test]
fn an_entry_whose_notes_are_gone_is_out() {
    let journal = Journal::new("notes-gone");
    for id in ["ann", "bob", "cam"] {
        journal.entity(id, id, false);
        journal.link("work", id, json!({"entity_id": id}));
    }
    // Notes under a name nobody linked.
    let people = ["ann", "bob", "cam", "quinn"];
    let notes = people.map(|folder| journal.notes("work", folder, "a note"));
    journal.scan(true);
    let entries = notes.map(|rel| {
        let (idx, text) = journal.rows(&rel).remove(0);
        (rel, idx, text)
    });
    let shown = || {
        let mut visibility = crate::SearchVisibility::default();
        people
            .into_iter()
            .zip(&entries)
            .filter(|(_, (rel, idx, text))| visibility.admits(journal.path(), rel, *idx, text))
            .map(|(folder, _)| folder)
            .collect::<Vec<_>>()
    };
    assert_eq!(shown(), people);
    fs::remove_dir_all(journal.path().join("facets/work/entities/bob")).unwrap();
    assert_eq!(shown(), ["ann", "cam", "quinn"]);
    // A move can leave a link behind that keeps the person out of the facet.
    fs::remove_file(
        journal
            .path()
            .join("facets/work/entities/cam/observations.jsonl"),
    )
    .unwrap();
    journal.link("work", "cam", json!({"entity_id": "cam", "detached": true}));
    assert_eq!(shown(), ["ann", "quinn"]);
}

#[test]
fn a_damaged_entity_of_an_attached_link_decides_nothing_and_indexes() {
    let (journal, bob_notes, _) =
        hidden_entity_journal("attached-damaged", json!({"entity_id": "bob"}), false);
    journal.write("entities/bob/entity.json", "{ damaged");
    let report = journal.scan(true);
    assert_eq!(report.failed, 0, "{report:?}");
    assert!(journal.failures_named().is_empty());
    assert_eq!(journal.search("bobnoteneedle"), [(bob_notes, 0)]);
    assert_eq!(journal.search("Bob").len(), 1);
}

#[test]
fn a_damaged_entity_of_an_owner_detached_link_holds_its_notes_and_the_facets_detections() {
    let (journal, bob_notes, ann_notes) = hidden_entity_journal(
        "detached-damaged",
        json!({"entity_id": "bob", "detached": true}),
        false,
    );
    journal.write("entities/bob/entity.json", "{ damaged");
    let report = journal.scan(true);
    assert_eq!(report.failed, 0, "{report:?}");
    let day = "facets/work/entities/20260304.jsonl";
    assert!(journal.search("Alice").is_empty());
    assert!(journal.search("bobnoteneedle").is_empty());
    assert_eq!(journal.stored_mtime(day), Some(-1));
    assert_eq!(journal.stored_mtime(&bob_notes), Some(-1));
    let named = journal.failures_named();
    assert!(named.contains(&day.to_owned()), "{named:?}");
    assert!(named.contains(&bob_notes), "{named:?}");
    // Another folder's notes are decided on their own.
    assert_eq!(journal.search("annnoteneedle"), [(ann_notes, 0)]);
}

#[test]
fn a_damaged_entity_of_a_marked_link_hides_its_notes_and_holds_the_facets_detections() {
    let (journal, bob_notes, ann_notes) = hidden_entity_journal(
        "marked-damaged",
        json!({"entity_id": "bob", "detached": true, "detached_by": "hide"}),
        true,
    );
    journal.write("entities/bob/entity.json", "{ damaged");
    journal.scan(true);
    let day = "facets/work/entities/20260304.jsonl";
    assert!(journal.search("Alice").is_empty());
    assert_eq!(journal.stored_mtime(day), Some(-1));
    assert!(journal.search("bobnoteneedle").is_empty());
    assert!(
        journal
            .stored_mtime(&bob_notes)
            .is_some_and(|mtime| mtime > 0),
        "the notes are decided: hidden"
    );
    assert_eq!(journal.search("annnoteneedle"), [(ann_notes, 0)]);
}

#[test]
fn an_unreadable_link_holds_its_notes_and_the_facets_detections_only() {
    let (journal, _, ann_notes) =
        hidden_entity_journal("link-damaged", json!({"entity_id": "bob"}), false);
    journal.write("facets/work/entities/bob/entity.json", "{ damaged");
    journal.scan(true);
    let day = "facets/work/entities/20260304.jsonl";
    assert_eq!(journal.stored_mtime(day), Some(-1));
    assert_eq!(
        journal.stored_mtime("facets/work/entities/bob/observations.jsonl"),
        Some(-1)
    );
    assert_eq!(journal.search("annnoteneedle"), [(ann_notes, 0)]);
}

#[test]
fn a_damaged_hidden_names_file_holds_the_facets_detections_until_it_reads_again() {
    let journal = Journal::new("names-damaged");
    let day = journal.detected("work", "20260304", &["Bob Smith", "Alice Jones"]);
    let notes = journal.notes("work", "ann", "annnoteneedle");
    let other = journal.detected("home", "20260304", &["Dana"]);
    journal.write("facets/work/hidden-names.json", "{ damaged");
    let report = journal.scan(true);
    assert_eq!(report.failed, 0, "{report:?}");
    assert!(
        report
            .warnings
            .iter()
            .any(|warning| warning.to_string().contains("hidden-names.json")),
        "{report:?}"
    );
    assert!(journal.search("Alice").is_empty());
    assert_eq!(journal.stored_mtime(&day), Some(-1));
    assert_eq!(journal.failures_named(), std::slice::from_ref(&day));
    // The build still completes: an undecided file is named, not counted.
    let state = crate::db::read_index_build_state(&journal.conn())
        .unwrap()
        .unwrap();
    assert_eq!(state.state, crate::db::IndexBuildLifecycle::Complete);
    // The notes and another facet's detections don't depend on it.
    assert_eq!(journal.search("annnoteneedle"), [(notes, 0)]);
    assert_eq!(journal.search("Dana"), [(other, 0)]);

    // Every scan tries again; once it reads, the day indexes without being
    // written.
    let day_bytes = fs::read(journal.path().join(&day)).unwrap();
    journal.scan(false);
    assert_eq!(journal.stored_mtime(&day), Some(-1));
    journal.hide_names("work", &["Bob Smith"]);
    let repaired = journal.scan(false);
    assert_eq!(repaired.failed, 0, "{repaired:?}");
    assert!(journal.stored_mtime(&day).is_some_and(|mtime| mtime > 0));
    assert_eq!(journal.search("Alice"), [(day.clone(), 1)]);
    assert!(journal.search("Bob").is_empty());
    assert_eq!(fs::read(journal.path().join(&day)).unwrap(), day_bytes);
    assert!(journal.failures_named().is_empty());
}

#[test]
fn a_hidden_day_made_undecidable_before_its_hint_keeps_nothing_and_is_retried() {
    let journal = Journal::new("hidden-then-damaged");
    let day = journal.detected("work", "20260304", &["Bob Smith", "Alice Jones"]);
    journal.scan(true);
    journal.hide_names("work", &["Bob Smith"]);
    journal.write("facets/work/hidden-names.json", "{ damaged");
    let RescanFileStatus::Indexed { warnings } = journal.rescan(&day) else {
        panic!("declined");
    };
    assert!(
        warnings
            .iter()
            .any(|warning| warning.to_string().contains("hidden-names.json")),
        "{warnings:?}"
    );
    assert!(journal.rows(&day).is_empty());
    assert_eq!(journal.stored_mtime(&day), Some(-1));
    // The next scan retries it.
    journal.hide_names("work", &["Bob Smith"]);
    journal.scan(false);
    assert_eq!(journal.search("Alice"), [(day, 1)]);
    assert!(journal.search("Bob").is_empty());
}

#[test]
fn the_outputs_of_a_hidden_activity_leave_search() {
    let journal = Journal::new("outputs");
    let mut cancelled = activity("b", "bravoneedle", true);
    cancelled["hidden_reason"] = json!("cancelled");
    journal.lines(
        ACTIVITIES,
        &[activity("a", "alphaneedle", false), cancelled],
    );
    let shown = "facets/work/activities/20260304/a/story.md";
    let muted = "facets/work/activities/20260304/b/story.md";
    let orphan = "facets/work/activities/20260304/z/story.md";
    journal.write(shown, "# Story\n\nshownoutputneedle\n");
    journal.write(muted, "# Story\n\nmutedoutputneedle\n");
    journal.write(orphan, "# Story\n\norphanoutputneedle\n");
    let report = journal.scan(true);
    assert_eq!(report.failed, 0, "{report:?}");
    assert!(journal.search("mutedoutputneedle").is_empty());
    assert_eq!(journal.search("shownoutputneedle").len(), 1);
    assert_eq!(journal.search("orphanoutputneedle").len(), 1);

    // Unhidden, its outputs come back when its folder's hint is served.
    journal.lines(
        ACTIVITIES,
        &[
            activity("a", "alphaneedle", false),
            activity("b", "bravoneedle", false),
        ],
    );
    journal.rescan(muted);
    assert_eq!(journal.search("mutedoutputneedle").len(), 1);
}

#[test]
fn an_unreadable_day_holds_the_outputs_it_might_hide() {
    let journal = Journal::new("outputs-unreadable");
    let output = "facets/work/activities/20260304/b/story.md";
    journal.write(output, "# Story\n\nmutedoutputneedle\n");
    journal.write_bytes(ACTIVITIES, b"{\"id\":\"b\",\"hidden\":tr\xff}\n");
    journal.scan(true);
    assert!(journal.search("mutedoutputneedle").is_empty());
    assert_eq!(journal.stored_mtime(output), Some(-1));
    assert!(journal.failures_named().contains(&output.to_owned()));

    // A line that isn't a record could be any id's row; a readable row decides.
    journal.write(
        ACTIVITIES,
        &format!("not a record\n{}\n", activity("a", "alphaneedle", false)),
    );
    let shown = "facets/work/activities/20260304/a/story.md";
    journal.write(shown, "# Story\n\nshownoutputneedle\n");
    journal.scan(false);
    assert_eq!(journal.stored_mtime(output), Some(-1));
    assert_eq!(journal.search("shownoutputneedle").len(), 1);

    journal.lines(ACTIVITIES, &[activity("b", "bravoneedle", false)]);
    journal.scan(false);
    assert_eq!(journal.search("mutedoutputneedle").len(), 1);
}

const WEEK: &str = "reflections/weekly/20260301.md";

fn week_journal(name: &str) -> Journal {
    let journal = Journal::new(name);
    journal.write(WEEK, "# Your week\n\nkestrelmemory came back on monday.\n");
    journal.json(
        "reflections/weekly/20260301.json",
        json!({
            "memories": [{"key": "m1", "day": "20260302", "text": "kestrelmemory came back"}],
            "said": [{"key": "s1", "quote": "a quote"}],
        }),
    );
    journal
}

#[test]
fn a_week_page_with_anything_left_out_leaves_search_whole() {
    let journal = week_journal("week");
    journal.scan(true);
    assert_eq!(journal.search("kestrelmemory").len(), 1);

    // A key of another week leaves this page as it is.
    journal.json("health/week-left-out.json", json!({"keys": ["elsewhere"]}));
    journal.rescan(WEEK);
    assert_eq!(journal.search("kestrelmemory").len(), 1);

    journal.json("health/week-left-out.json", json!({"keys": ["s1"]}));
    journal.rescan(WEEK);
    assert!(journal.rows(WEEK).is_empty());
    assert!(journal.stored_mtime(WEEK).is_some_and(|mtime| mtime > 0));

    // Undo puts the page back.
    journal.json("health/week-left-out.json", json!({"keys": []}));
    journal.rescan(WEEK);
    assert_eq!(journal.search("kestrelmemory").len(), 1);
}

#[test]
fn a_week_page_waits_while_what_is_left_out_of_it_cant_be_read() {
    let journal = week_journal("week-undecided");
    journal.write("health/week-left-out.json", "{ damaged");
    journal.scan(true);
    assert!(journal.rows(WEEK).is_empty());
    assert_eq!(journal.stored_mtime(WEEK), Some(-1));

    // A later version's store may leave out more than this one reads.
    for later in [
        json!({"keys": [], "more": 1}),
        json!({"keys": ["elsewhere", {"week": "20260301"}]}),
    ] {
        journal.json("health/week-left-out.json", later);
        journal.scan(false);
        assert!(journal.rows(WEEK).is_empty());
        assert_eq!(journal.stored_mtime(WEEK), Some(-1));
    }

    // Something is left out and the page's own keys can't be read.
    journal.json("health/week-left-out.json", json!({"keys": ["m1"]}));
    journal.write("reflections/weekly/20260301.json", "{ damaged");
    journal.scan(false);
    assert_eq!(journal.stored_mtime(WEEK), Some(-1));
    fs::remove_file(journal.path().join("reflections/weekly/20260301.json")).unwrap();
    journal.scan(false);
    assert_eq!(journal.stored_mtime(WEEK), Some(-1));

    // Nothing left out: the page needs no keys.
    fs::remove_file(journal.path().join("health/week-left-out.json")).unwrap();
    journal.scan(false);
    assert_eq!(journal.search("kestrelmemory").len(), 1);
}

/// An index from before hides were left out of search: the hidden things are
/// in it, under the times of files that will not change again.
fn plant_an_older_index(journal: &Journal) {
    let conn = journal.conn();
    // Each indexed activity file's proof names the bytes now on disk, as an
    // older build that indexed hidden records left it.
    let digest = crate::activity_provenance::digest_bytes(
        &fs::read(journal.path().join(ACTIVITIES)).unwrap(),
    );
    conn.execute(
        "UPDATE activity_provenance SET digest=? WHERE rowid IN \
         (SELECT rowid FROM chunk_sources WHERE path=?)",
        rusqlite::params![digest.as_slice(), ACTIVITIES],
    )
    .unwrap();
    conn.execute("DELETE FROM index_meta WHERE key='hides_left_out'", [])
        .unwrap();
}

fn upgrade_journal(name: &str) -> Journal {
    let journal = Journal::new(name);
    let people = json!([
        {"role": "attendee", "entity_id": "edge_zoe"},
        {"role": "attendee", "entity_id": "edge_ada"}
    ]);
    let mut a = activity("a", "alphaneedle", false);
    a["participation"] = people.clone();
    let mut b = activity("b", "bravoneedle", false);
    b["participation"] = people;
    journal.lines(ACTIVITIES, &[a, b]);
    journal.write(
        "facets/work/activities/20260304/a/story.md",
        "# Story\n\nshownoutputneedle\n",
    );
    journal.write(
        "facets/work/activities/20260304/b/story.md",
        "# Story\n\nmutedoutputneedle\n",
    );
    journal.entity("bob", "Bob Smith", false);
    journal.link("work", "bob", json!({"entity_id": "bob"}));
    journal.notes("work", "bob", "bobnoteneedle");
    journal.entity("ann", "Ann Lee", false);
    journal.link("work", "ann", json!({"entity_id": "ann"}));
    journal.notes("work", "ann", "annnoteneedle");
    journal.detected("work", "20260304", &["Bob Smith", "Alice Jones"]);
    let report = journal.scan(true);
    assert_eq!(report.failed, 0, "{report:?}");
    crate::scan::rebuild_edges(journal.path()).unwrap();
    assert_eq!(journal.search("bravoneedle").len(), 1);
    journal
}

/// Hide the activity and the person the way an older build left them: the
/// stores say hidden, and no file the index has a time for changed.
fn hide_under_an_older_index(journal: &Journal) {
    let mut a = activity("a", "alphaneedle", false);
    let mut b = activity("b", "bravoneedle", true);
    let people = json!([
        {"role": "attendee", "entity_id": "edge_zoe"},
        {"role": "attendee", "entity_id": "edge_ada"}
    ]);
    a["participation"] = people.clone();
    b["participation"] = people;
    let text = format!("{a}\n{b}\n");
    journal.rewrite_keeping_time(ACTIVITIES, &text);
    journal.entity("bob", "Bob Smith", true);
    journal.link(
        "work",
        "bob",
        json!({"entity_id": "bob", "detached": true, "detached_by": "hide"}),
    );
    plant_an_older_index(journal);
}

fn edge_anchors(journal: &Journal) -> Vec<String> {
    let conn = journal.conn();
    let mut statement = conn
        .prepare("SELECT DISTINCT anchor FROM edges WHERE path=? ORDER BY anchor")
        .unwrap();
    statement
        .query_map([ACTIVITIES], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

#[test]
fn the_first_scan_after_upgrade_drops_what_older_hides_left_in_search() {
    let journal = upgrade_journal("upgrade");
    assert_eq!(edge_anchors(&journal), ["a", "b"]);
    hide_under_an_older_index(&journal);

    let report = journal.scan(false);
    assert_eq!(report.failed, 0, "{report:?}");
    crate::scan::rebuild_edges(journal.path()).unwrap();
    assert!(journal.search("bravoneedle").is_empty());
    assert!(journal.search("mutedoutputneedle").is_empty());
    assert!(journal.search("bobnoteneedle").is_empty());
    assert!(journal.search("Bob").is_empty());
    assert_eq!(edge_anchors(&journal), ["a"]);
    // Visible siblings stay.
    assert_eq!(journal.search("alphaneedle").len(), 1);
    assert_eq!(journal.search("shownoutputneedle").len(), 1);
    assert_eq!(journal.search("annnoteneedle").len(), 1);
    assert_eq!(journal.search("Alice").len(), 1);

    // Once only: a later scan reindexes nothing.
    assert_eq!(journal.scan(false).indexed, 0);
}

#[test]
fn without_the_upgrade_mark_an_older_index_keeps_what_it_held() {
    // The positive control: the mark, not the scan, is what drops them.
    let journal = upgrade_journal("upgrade-control");
    hide_under_an_older_index(&journal);
    journal
        .conn()
        .execute(
            "REPLACE INTO index_meta(key, value) VALUES ('hides_left_out', '1')",
            [],
        )
        .unwrap();
    journal.scan(false);
    assert_eq!(journal.search("mutedoutputneedle").len(), 1);
    assert_eq!(journal.search("bobnoteneedle").len(), 1);
}

#[test]
fn an_upgrade_that_leaves_more_than_a_light_scan_carries_queues_a_full_pass() {
    use crate::todo::{ScanLimits, TEST_SCAN_LIMITS};
    use solstone_core_indexer_todo::{Token, listed_attempts};
    let journal = Journal::new("upgrade-many");
    let days: Vec<String> = (1..=6)
        .map(|day| format!("facets/work/activities/202603{day:02}.jsonl"))
        .collect();
    for rel in &days {
        journal.lines(rel, &[activity("a", "alphaneedle", false)]);
    }
    journal.scan(true);
    let conn = journal.conn();
    for rel in &days {
        journal.rewrite_keeping_time(rel, &format!("{}\n", activity("a", "alphaneedle", true)));
        let digest =
            crate::activity_provenance::digest_bytes(&fs::read(journal.path().join(rel)).unwrap());
        conn.execute(
            "UPDATE activity_provenance SET digest=? WHERE rowid IN \
             (SELECT rowid FROM chunk_sources WHERE path=?)",
            rusqlite::params![digest.as_slice(), rel],
        )
        .unwrap();
    }
    conn.execute("DELETE FROM index_meta WHERE key='hides_left_out'", [])
        .unwrap();
    drop(conn);
    TEST_SCAN_LIMITS.set(Some(ScanLimits {
        turns_min: 2,
        turn: std::time::Duration::from_secs(60),
        run: std::time::Duration::from_secs(3_600),
        min_turn_files: 2,
        check_every_files: 2,
    }));
    let report = scan_journal(journal.path(), false);
    TEST_SCAN_LIMITS.set(None);
    let report = report.unwrap();
    assert!(
        listed_attempts(journal.path(), Token::ScanGuarded)
            .unwrap()
            .is_some()
    );
    // The light scan leaves them to that pass.
    assert!(report.deferred_to_full, "{report:?}");
}

#[test]
fn an_upgrade_a_light_scan_can_carry_queues_nothing() {
    use solstone_core_indexer_todo::{Token, listed_attempts};
    let journal = upgrade_journal("upgrade-few");
    hide_under_an_older_index(&journal);
    journal.scan(false);
    for token in [Token::ScanFull, Token::ScanGuarded] {
        assert!(listed_attempts(journal.path(), token).unwrap().is_none());
    }
}

/// A journal holding one of each hide.
fn hide_everything(journal: &Journal) {
    journal.lines(
        ACTIVITIES,
        &[
            activity("a", "alphaneedle", false),
            activity("b", "bravoneedle", true),
        ],
    );
    journal.entity("bob", "Bob Smith", true);
    journal.link(
        "work",
        "bob",
        json!({"entity_id": "bob", "detached": true, "detached_by": "hide"}),
    );
    journal.hide_names("work", &["Carol"]);
    journal.json("health/week-left-out.json", json!({"keys": ["m1"]}));
}

fn restore_journal(name: &str) -> Journal {
    let journal = week_journal(name);
    journal.lines(
        ACTIVITIES,
        &[
            activity("a", "alphaneedle", false),
            activity("b", "bravoneedle", false),
        ],
    );
    journal.entity("bob", "Bob Smith", false);
    journal.link("work", "bob", json!({"entity_id": "bob"}));
    journal.notes("work", "bob", "bobnoteneedle");
    journal.detected("work", "20260304", &["Bob Smith", "Carol", "Alice Jones"]);
    journal
}

fn assert_every_hide_out_of_search(journal: &Journal) {
    for hidden in [
        "bravoneedle",
        "bobnoteneedle",
        "Bob",
        "Carol",
        "kestrelmemory",
    ] {
        assert!(journal.search(hidden).is_empty(), "{hidden}");
    }
    for visible in ["alphaneedle", "Alice"] {
        assert_eq!(journal.search(visible).len(), 1, "{visible}");
    }
}

#[test]
fn an_index_rebuilt_from_a_journal_with_every_hide_leaves_each_out() {
    let journal = restore_journal("restore");
    hide_everything(&journal);
    reset_index(journal.path()).unwrap();
    let report = journal.scan(true);
    assert_eq!(report.failed, 0, "{report:?}");
    assert_every_hide_out_of_search(&journal);
}

#[test]
fn an_index_rebuilt_after_hides_made_since_it_was_built_leaves_each_out() {
    let journal = restore_journal("restore-after");
    journal.scan(true);
    for visible in ["bravoneedle", "bobnoteneedle", "Carol", "kestrelmemory"] {
        assert_eq!(journal.search(visible).len(), 1, "{visible}");
    }
    hide_everything(&journal);
    // A whole-journal restore starts the index from empty.
    reset_index(journal.path()).unwrap();
    journal.scan(true);
    assert_every_hide_out_of_search(&journal);
}

const DAY: &str = "facets/work/entities/20260304.jsonl";

/// A day that found Hùng, who is hidden, Hưng, Hung and Alice, in an index
/// that leaves out every name reading like Hùng's id, as an older build did.
fn index_that_hides_by_id(name: &str, detached: bool) -> Journal {
    let journal = Journal::new(name);
    let link = if detached {
        json!({"entity_id": "hung", "detached": true, "detached_by": "hide"})
    } else {
        json!({"entity_id": "hung"})
    };
    journal.link("work", "hung", link);
    // By a name the id wasn't read from, they hide all the id reads like.
    journal.entity("hung", "Grace", true);
    journal.detected("work", "20260304", &["Hùng", "Hưng", "Hung", "Alice"]);
    journal.scan(true);
    assert_eq!(found(&journal), ["Alice"]);
    journal.entity("hung", "Hùng", true);
    journal
}

/// The names of the day that are in the index.
fn found(journal: &Journal) -> Vec<&'static str> {
    let names = ["Hùng", "Hưng", "Hung", "Alice"];
    let rows = journal.rows(DAY);
    rows.iter().map(|(at, _)| names[*at as usize]).collect()
}

/// Whether search shows the entry it holds for Hung.
fn search_shows_hung(journal: &Journal) -> bool {
    let rows = journal.rows(DAY);
    let (at, text) = rows.iter().find(|(at, _)| *at == 2).unwrap();
    crate::SearchVisibility::default().admits(journal.path(), DAY, *at, text)
}

#[test]
fn days_hidden_with_someone_else_come_back_after_an_upgrade() {
    for (detached, earlier_step_ran) in [(true, true), (true, false), (false, true)] {
        let case = format!("{detached}-{earlier_step_ran}");
        let journal = index_that_hides_by_id(&format!("freed-{case}"), detached);
        if !earlier_step_ran {
            journal
                .conn()
                .execute("DELETE FROM index_meta WHERE key='hides_left_out'", [])
                .unwrap();
        }
        journal.scan(false);
        assert_eq!(found(&journal), ["Hưng", "Alice"], "{case}");
        assert_eq!(journal.scan(false).indexed, 0, "once only: {case}");
    }
}

#[test]
fn a_saved_persons_days_come_and_go_with_them() {
    let journal = index_that_hides_by_id("freed-saved", true);
    journal.scan(false);
    // Neither someone new nor a name that is shown already changes a day.
    journal.entity("alice", "Alice", false);
    journal.entity("hung_3", "Hưng", false);
    assert_eq!(journal.scan(false).indexed, 0);

    journal.entity("hung_2", "Hung", false);
    journal.scan(false);
    assert_eq!(found(&journal), ["Hưng", "Hung", "Alice"]);
    assert!(search_shows_hung(&journal));
    assert_eq!(journal.scan(false).indexed, 0);

    // Search leaves them out at once, and the next scan the index.
    fs::remove_dir_all(journal.path().join("entities/hung_2")).unwrap();
    assert!(!search_shows_hung(&journal));
    journal.scan(false);
    assert_eq!(found(&journal), ["Hưng", "Alice"]);
}

#[cfg(unix)]
#[test]
fn a_day_waits_while_a_hidden_persons_file_cant_be_read() {
    let journal = index_that_hides_by_id("freed-unread", true);
    journal.entity("hung_2", "Hung", false);
    journal.scan(false);
    assert_eq!(found(&journal), ["Hưng", "Hung", "Alice"]);
    let entities = journal.path().join("entities");
    let outside = journal.path().with_extension("people");
    fs::rename(&entities, &outside).unwrap();
    std::os::unix::fs::symlink(&outside, &entities).unwrap();
    let _ = scan_journal(journal.path(), false);
    fs::remove_file(&entities).unwrap();
    fs::rename(&outside, &entities).unwrap();
    assert_eq!(journal.scan(false).indexed, 0);
    assert_eq!(found(&journal), ["Hưng", "Hung", "Alice"]);
}

#[cfg(unix)]
#[test]
fn a_day_waits_while_the_journals_people_cant_be_listed() {
    use std::os::unix::fs::PermissionsExt;
    let journal = index_that_hides_by_id("freed-unlisted", true);
    journal.entity("hung_2", "Hung", false);
    journal.scan(false);
    let entities = journal.path().join("entities");
    let allow = |mode| fs::set_permissions(&entities, fs::Permissions::from_mode(mode)).unwrap();
    // Each person's own file can still be read, the hidden one's too.
    allow(0o300);
    let left = crate::scan::reindex_names_left_to_others(&journal.conn(), journal.path());
    allow(0o700);
    assert!(left.unwrap().is_empty());
    assert_eq!(journal.scan(false).indexed, 0);
    assert_eq!(found(&journal), ["Hưng", "Hung", "Alice"]);
}

/// Hides served by the drain: a directory hint, and a full pass taking turns.
#[cfg(feature = "full-tests")]
mod drained {
    use super::*;
    use crate::todo::{ScanLimits, TEST_SCAN_LIMITS, drain_now};
    use solstone_core_indexer_todo::{Token, enqueue_path, enqueue_token};
    use std::time::Duration;

    #[test]
    fn a_hint_with_a_damaged_hidden_names_file_still_reconciles_the_facets_notes() {
        let journal = Journal::new("hint-damaged");
        let day = journal.detected("work", "20260304", &["Bob Smith", "Alice Jones"]);
        let notes = journal.notes("work", "ann", "annnoteneedle");
        journal.scan(true);
        journal.write("facets/work/hidden-names.json", "{ damaged");
        // Saved after the damage, beside the days that wait on it.
        let later = journal.notes("work", "cid", "cidnoteneedle");
        enqueue_path(journal.path(), &journal.path().join("facets/work/entities")).unwrap();
        let report = drain_now(journal.path()).unwrap();
        assert_eq!(report.failed, 0, "{report:?}");
        assert!(journal.rows(&day).is_empty());
        assert_eq!(journal.stored_mtime(&day), Some(-1));
        assert_eq!(journal.search("annnoteneedle"), [(notes, 0)]);
        assert_eq!(journal.search("cidnoteneedle"), [(later, 0)]);
    }

    #[test]
    fn a_saved_persons_days_come_back_with_the_next_entity_update() {
        let journal = index_that_hides_by_id("freed-update", true);
        let update = || {
            enqueue_token(journal.path(), Token::EntitySearch).unwrap();
            // The update queues the days it finds; the next drain does them.
            for _ in 0..2 {
                let report = drain_now(journal.path()).unwrap();
                assert_eq!(report.failed, 0, "{report:?}");
            }
        };
        update();
        assert_eq!(found(&journal), ["Hưng", "Alice"]);
        journal.entity("hung_2", "Hung", false);
        update();
        assert_eq!(found(&journal), ["Hưng", "Hung", "Alice"]);
        fs::remove_dir_all(journal.path().join("entities/hung_2")).unwrap();
        update();
        assert_eq!(found(&journal), ["Hưng", "Alice"]);
    }

    #[test]
    fn an_entity_update_reads_only_the_days_it_changes_unless_there_are_many() {
        for (turns_min, full_pass) in [(1, false), (0, true)] {
            let journal = index_that_hides_by_id(&format!("freed-queue-{turns_min}"), true);
            // In the same folder, and in no hint: only a full pass reads it.
            journal.notes("work", "ann", "annnoteneedle");
            enqueue_token(journal.path(), Token::EntitySearch).unwrap();
            TEST_SCAN_LIMITS.set(Some(ScanLimits { turns_min, ..TURNS }));
            let reports = [drain_now(journal.path()), drain_now(journal.path())];
            TEST_SCAN_LIMITS.set(None);
            for report in reports {
                assert_eq!(report.unwrap().failed, 0);
            }
            assert_eq!(found(&journal), ["Hưng", "Alice"]);
            assert_eq!(
                journal.search("annnoteneedle").len(),
                usize::from(full_pass)
            );
        }
    }

    #[test]
    fn an_entity_update_over_many_days_keeps_the_rows_of_missing_ones() {
        let journal = index_that_hides_by_id("freed-missing", true);
        for day in 1..=4 {
            let rel = format!("chronicle/2026050{day}/desktop/120000_300/talents/activity.md");
            journal.write(&rel, "a kestrel came by");
        }
        let days = || journal.search("kestrel").len();
        for rel in 1..=4 {
            let rel = format!("2026050{rel}/desktop/120000_300/talents/activity.md");
            journal.rescan(&rel);
        }
        assert_eq!(days(), 4);
        fs::rename(
            journal.path().join("chronicle"),
            journal.path().join("away"),
        )
        .unwrap();
        enqueue_token(journal.path(), Token::EntitySearch).unwrap();
        TEST_SCAN_LIMITS.set(Some(ScanLimits {
            turns_min: 0,
            ..TURNS
        }));
        let reports = [drain_now(journal.path()), drain_now(journal.path())];
        TEST_SCAN_LIMITS.set(None);
        for report in reports {
            assert_eq!(report.unwrap().failed, 0);
        }
        assert_eq!(days(), 4);
    }

    const TURNS: ScanLimits = ScanLimits {
        turns_min: 4,
        turn: Duration::from_secs(60),
        run: Duration::from_secs(3_600),
        min_turn_files: 2,
        check_every_files: 2,
    };

    /// Strict entity reads of a full rebuild that takes turns, over a journal
    /// of two facets with `days` detected days each, where `hidden` of the
    /// linked people are hidden.
    fn rebuild_reads(days: usize, hidden: usize) -> usize {
        const ENTITIES: usize = 40;
        const LINKED: usize = 8;
        let journal = Journal::new(&format!("reads-{days}-{hidden}"));
        for index in 0..ENTITIES {
            let id = format!("person{index:02}");
            journal.entity(&id, &format!("Person {index:02}"), index < hidden);
        }
        for facet in ["work", "home"] {
            for index in 0..LINKED {
                let id = format!("person{index:02}");
                let link = if index < hidden {
                    json!({"entity_id": id, "detached": true, "detached_by": "hide"})
                } else {
                    json!({"entity_id": id})
                };
                journal.link(facet, &id, link);
                journal.notes(facet, &id, &format!("noteneedle{index:02}"));
            }
            for day in 0..days {
                journal.detected(
                    facet,
                    &format!("202603{:02}", day + 1),
                    &["Person 00", "Person 07", "Walker"],
                );
            }
        }
        TEST_SCAN_LIMITS.set(Some(TURNS));
        solstone_core_entity::reset_test_counters();
        enqueue_token(journal.path(), Token::ScanFull).unwrap();
        let report = drain_now(journal.path());
        let reads = solstone_core_entity::identity_read_count();
        TEST_SCAN_LIMITS.set(None);
        let report = report.unwrap();
        assert_eq!(report.failed, 0, "{report:?}");
        // The rebuild indexed every visible thing and nothing hidden.
        assert_eq!(journal.search("Walker").len(), 2 * days);
        assert_eq!(
            journal.search("noteneedle07").len(),
            2,
            "a visible person's notes"
        );
        if hidden > 0 {
            assert!(journal.search("noteneedle00").is_empty());
            // Person 00 is hidden; Person 07 and Walker keep their positions.
            let positions: Vec<i64> = journal
                .rows("facets/home/entities/20260301.jsonl")
                .iter()
                .map(|row| row.0)
                .collect();
            assert_eq!(positions, [1, 2]);
        }
        reads
    }

    #[test]
    fn a_rebuild_reads_each_hidden_entity_once_a_facet_however_many_days() {
        const HIDDEN: usize = 6;
        let hidden = rebuild_reads(4, HIDDEN);
        // Twice the days read no entity more.
        assert_eq!(rebuild_reads(8, HIDDEN), hidden);
        // Over the same rebuild with nothing hidden, the hides add at most
        // one read for each hidden person's link in each facet, and a few.
        let baseline = rebuild_reads(4, 0);
        let links = 2 * HIDDEN;
        assert!(
            hidden <= baseline + links + 4,
            "{hidden} strict entity reads, {baseline} with nothing hidden, {links} hidden links"
        );
    }
}

const HIDDEN_DAYS: &str = "solstone/apps/body/hidden-days.json";

/// A day of body data on `day` from all three sources, each holding `word`,
/// with its body document; returns the four index paths.
fn body_day(journal: &Journal, day: &str, word: &str) -> [String; 4] {
    use solstone_core_format::content::body_records::{BodyRow, RowKind, encode_rows};
    let row = |source: &str| {
        let mut row = BodyRow::new(
            RowKind::Experience,
            format!("{source}-{word}"),
            source,
            "workout",
            format!("{word} {source} walk"),
        );
        row.experience = Some("workout".into());
        row.start = Some(format!(
            "{}-{}-{} 08:00:00 +0000",
            &day[..4],
            &day[4..6],
            &day[6..]
        ));
        row.end = Some(format!(
            "{}-{}-{} 08:30:00 +0000",
            &day[..4],
            &day[4..6],
            &day[6..]
        ));
        encode_rows(&[row])
    };
    let apple = format!("{day}/import.apple_health/080000_300/body.jsonl");
    let oura = format!("{day}/import.oura/080000_300/body.jsonl");
    journal.write(&format!("chronicle/{apple}"), &row("apple_health"));
    journal.write(&format!("chronicle/{oura}"), &row("oura"));
    let strava = format!("{day}/import.strava/080000_300/workout.json");
    journal.json(
        &format!("chronicle/{strava}"),
        json!({
            "schema": "solstone.import.strava.tile.v1",
            "import_id": "20261004T120000",
            "activity_id": 9,
            "zone": "UTC",
            "tile": {"index": 0, "count": 6},
            "workout": {
                "name": format!("{word} strava run"),
                "type": "Run",
                "start": format!("{}-{}-{}T08:00:00+00:00", &day[..4], &day[4..6], &day[6..]),
                "elapsed_seconds": 1800,
                "moving_seconds": 1700,
                "distance_m": 5000.0,
                "commute": false,
                "entered_by_hand": false,
                "strava_fields": {}
            }
        }),
    );
    let document = format!("{day}/body.md");
    journal.write(
        &format!("chronicle/{document}"),
        &format!("# body\n\n{word} walk\n"),
    );
    [apple, oura, strava, document]
}

#[test]
fn a_hidden_day_of_body_data_leaves_search_and_the_day_before_stays() {
    let journal = Journal::new("hidden-body-day");
    let hidden = body_day(&journal, "20260304", "wrenneedle");
    let before = body_day(&journal, "20260303", "ternneedle");
    journal.scan(true);
    for rel in &hidden {
        assert!(!journal.rows(rel).is_empty(), "{rel}");
    }

    // The owner hides the day; its files are queued, as the writer does, and
    // one drain takes every one of them out of search.
    journal.json(HIDDEN_DAYS, json!({"days": ["20260304"]}));
    for rel in &hidden {
        crate::todo::enqueue_path(journal.path(), &journal.path().join("chronicle").join(rel))
            .unwrap();
    }
    crate::todo::drain_now(journal.path()).unwrap();
    assert!(journal.search("wrenneedle").is_empty());
    for rel in &hidden {
        assert!(journal.rows(rel).is_empty(), "{rel}");
        assert!(
            journal.stored_mtime(rel).is_some_and(|mtime| mtime > 0),
            "{rel}"
        );
    }
    // The day before keeps every entry, through a full scan too.
    journal.scan(true);
    for rel in &before {
        assert!(!journal.rows(rel).is_empty(), "{rel}");
    }
    assert!(journal.search("wrenneedle").is_empty());

    // Unhidden, it comes back.
    journal.json(HIDDEN_DAYS, json!({"days": []}));
    for rel in &hidden {
        crate::todo::enqueue_path(journal.path(), &journal.path().join("chronicle").join(rel))
            .unwrap();
    }
    crate::todo::drain_now(journal.path()).unwrap();
    for rel in &hidden {
        assert!(!journal.rows(rel).is_empty(), "{rel}");
    }
}

#[test]
fn body_files_wait_while_the_hidden_days_cant_be_read_and_other_files_dont() {
    let journal = Journal::new("hidden-body-day-damaged");
    let hidden = body_day(&journal, "20260304", "wrenneedle");
    journal.lines(
        ACTIVITIES,
        &[
            activity("a", "alphaneedle", false),
            body_record("e", "echoneedle"),
        ],
    );
    journal.write(HIDDEN_DAYS, "{ damaged");
    journal.scan(true);
    for rel in &hidden {
        assert!(journal.rows(rel).is_empty(), "{rel}");
        assert_eq!(journal.stored_mtime(rel), Some(-1), "{rel}");
    }
    // An ordinary activity beside a body record is found as ever.
    assert_eq!(journal.search("alphaneedle").len(), 1);

    // A later version's store may hide more days than this one reads: no body
    // file is indexed, on a day it names or any other.
    for later in [
        json!({"days": [], "more": 1}),
        json!({"days": ["20260101", {"from": "20260301"}]}),
    ] {
        journal.json(HIDDEN_DAYS, later.clone());
        journal.scan(false);
        for rel in &hidden {
            assert!(journal.rows(rel).is_empty(), "{rel} {later}");
            assert_eq!(journal.stored_mtime(rel), Some(-1), "{rel} {later}");
        }
        assert!(journal.search("wrenneedle").is_empty(), "{later}");
    }

    journal.json(HIDDEN_DAYS, json!({"days": []}));
    journal.scan(false);
    assert_eq!(journal.search("wrenneedle").len(), 4);
}

#[test]
fn a_hidden_days_body_entries_leave_its_activity_file_and_ordinary_ones_stay() {
    let journal = Journal::new("hidden-body-day-activities");
    let strava =
        json!({"id": "s", "title": "sternneedle", "stream": "import.strava", "created_at": 1});
    journal.lines(
        ACTIVITIES,
        &[
            activity("a", "alphaneedle", false),
            strava,
            body_record("e", "echoneedle"),
        ],
    );
    journal.scan(true);
    let echo = journal.search("echoneedle");
    assert_eq!(echo.len(), 1);
    assert_eq!(journal.search("sternneedle").len(), 1);

    journal.json(HIDDEN_DAYS, json!({"days": ["20260304"]}));
    crate::todo::enqueue_path(journal.path(), &journal.path().join(ACTIVITIES)).unwrap();
    crate::todo::drain_now(journal.path()).unwrap();
    assert!(journal.search("echoneedle").is_empty());
    assert!(journal.search("sternneedle").is_empty());
    // The ordinary activity keeps its entry, at its position.
    assert_eq!(journal.search("alphaneedle"), [(ACTIVITIES.to_owned(), 0)]);
    assert!(
        journal
            .stored_mtime(ACTIVITIES)
            .is_some_and(|mtime| mtime > 0)
    );

    // Can't tell which days are hidden: the body entry stays out, the ordinary
    // one stays in, and the file is tried again.
    journal.write(HIDDEN_DAYS, "{ damaged");
    journal.rescan(ACTIVITIES);
    assert!(journal.search("echoneedle").is_empty());
    assert_eq!(journal.search("alphaneedle").len(), 1);
    assert_eq!(journal.stored_mtime(ACTIVITIES), Some(-1));

    // Unhidden, the entry comes back where it was.
    journal.json(HIDDEN_DAYS, json!({"days": []}));
    journal.scan(false);
    assert_eq!(journal.search("echoneedle"), echo);
}

#[test]
fn a_damaged_hidden_days_store_leaves_a_file_with_no_body_entry_current() {
    let journal = Journal::new("hidden-body-day-ordinary");
    journal.lines(ACTIVITIES, &[activity("a", "alphaneedle", false)]);
    journal.write(HIDDEN_DAYS, "{ damaged");
    let report = journal.scan(true);
    assert_eq!(journal.search("alphaneedle").len(), 1);
    assert!(
        journal
            .stored_mtime(ACTIVITIES)
            .is_some_and(|mtime| mtime > 0)
    );
    assert_eq!(report.failed, 0, "{report:?}");
}

#[test]
fn a_hidden_days_activity_file_of_only_body_entries_is_current_once_indexed() {
    let journal = Journal::new("hidden-body-day-only-body");
    journal.lines(ACTIVITIES, &[body_record("e", "echoneedle")]);
    journal.json(HIDDEN_DAYS, json!({"days": ["20260304"]}));
    journal.scan(true);
    assert!(journal.search("echoneedle").is_empty());
    let again = journal.scan(false);
    assert_eq!(again.indexed, 0, "{again:?}");
    let full = journal.scan(true);
    assert_eq!(full.indexed, 0, "{full:?}");
}

#[test]
fn what_thinking_once_wrote_under_a_hidden_days_workout_leaves_search() {
    let journal = Journal::new("hidden-body-day-talents");
    let rel = "20260304/import.strava/080000_300/talents/activity.md";
    journal.write(
        &format!("chronicle/{rel}"),
        "# A run\n\nplovertalent along the river\n",
    );
    journal.write(
        "chronicle/20260303/import.strava/080000_300/talents/activity.md",
        "# A run\n\nplovertalent the day before\n",
    );
    journal.scan(true);
    assert_eq!(journal.search("plovertalent").len(), 2);
    journal.json(HIDDEN_DAYS, json!({"days": ["20260304"]}));
    crate::todo::enqueue_path(
        journal.path(),
        &journal.path().join("chronicle/20260304/import.strava"),
    )
    .unwrap();
    crate::todo::drain_now(journal.path()).unwrap();
    let left: Vec<String> = journal
        .search("plovertalent")
        .into_iter()
        .map(|(path, _)| path)
        .collect();
    assert_eq!(
        left,
        ["20260303/import.strava/080000_300/talents/activity.md"]
    );
}

/// A recording of `laptop` on 2026-03-04, in the journal or gone to the trash.
fn recording(journal: &Journal, key: &str, trashed: bool) {
    let dir = format!("chronicle/20260304/laptop/{key}");
    if trashed {
        journal.write(&format!("{dir}/tombstone.json"), "{}");
    } else {
        journal.write(&format!("{dir}/audio.flac"), "x");
    }
}

fn over(id: &str, title: &str, segments: &[&str]) -> Value {
    json!({"id": id, "title": title, "created_at": 1772658000000_i64,
        "stream": "laptop", "segments": segments})
}

#[test]
fn an_activity_naming_a_recording_that_went_to_the_trash_leaves_search_with_its_outputs() {
    let journal = Journal::new("made-from");
    recording(&journal, "090000_300", false);
    recording(&journal, "090500_300", true);
    journal.lines(
        ACTIVITIES,
        &[
            over("a", "alphaneedle", &["090000_300"]),
            over("b", "bravoneedle", &["090000_300", "090500_300"]),
            over("c", "charlieneedle", &["090000_300"]),
        ],
    );
    let story = "facets/work/activities/20260304/b/story.md";
    journal.write(story, "# Story\n\nbravostory was told.\n");
    let report = journal.scan(true);
    assert_eq!(report.failed, 0, "{report:?}");
    assert!(journal.search("bravoneedle").is_empty());
    assert!(journal.search("bravostory").is_empty());
    assert_eq!(
        journal.search("charlieneedle"),
        [(ACTIVITIES.to_owned(), 2)]
    );

    // Made again from what remains, it is back at its own position.
    journal.lines(
        ACTIVITIES,
        &[
            over("a", "alphaneedle", &["090000_300"]),
            over("b", "bravoneedle", &["090000_300"]),
            over("c", "charlieneedle", &["090000_300"]),
        ],
    );
    journal.rescan(ACTIVITIES);
    assert_eq!(journal.search("bravoneedle"), [(ACTIVITIES.to_owned(), 1)]);
}

#[test]
fn an_activity_whose_recordings_are_not_on_disk_stays_in_search_when_its_day_is_rewritten() {
    let journal = Journal::new("made-from-missing");
    // No recording of that day is on disk, as when the day is on storage that isn't there.
    journal.lines(
        ACTIVITIES,
        &[
            over("a", "deltaneedle", &["090000_300"]),
            over("b", "echoneedle", &["090500_300"]),
        ],
    );
    let report = journal.scan(true);
    assert_eq!(report.failed, 0, "{report:?}");
    assert_eq!(journal.search("deltaneedle"), [(ACTIVITIES.to_owned(), 0)]);

    // Hiding one rewrites the day's list; the other stays findable.
    let mut hidden = over("a", "deltaneedle", &["090000_300"]);
    hidden["hidden"] = json!(true);
    journal.lines(
        ACTIVITIES,
        &[hidden, over("b", "echoneedle", &["090500_300"])],
    );
    journal.rescan(ACTIVITIES);
    assert_eq!(journal.search("echoneedle"), [(ACTIVITIES.to_owned(), 1)]);
}

#[test]
fn a_streamless_named_stream_activity_leaves_search_with_its_story_and_returns_when_narrowed() {
    let journal = Journal::new("made-from-streamless");
    recording(&journal, "090000_300", false);
    recording(&journal, "090500_300", true);
    let streamless = |id: &str, title: &str, segments: &[&str]| {
        json!({
            "id": id,
            "title": title,
            "created_at": 1772658000000_i64,
            "segments": segments
        })
    };
    journal.lines(
        ACTIVITIES,
        &[
            streamless("a", "slalphaneedle", &["090000_300"]),
            streamless("b", "slbravoneedle", &["090000_300", "090500_300"]),
        ],
    );
    let story_a = "facets/work/activities/20260304/a/story.md";
    let story_b = "facets/work/activities/20260304/b/story.md";
    journal.write(story_a, "# Story\n\nslalphastory stayed visible.\n");
    journal.write(story_b, "# Story\n\nslbravostory was hidden.\n");

    let report = journal.scan(true);
    assert_eq!(report.failed, 0, "{report:?}");
    assert!(journal.search("slbravoneedle").is_empty());
    assert!(journal.search("slbravostory").is_empty());
    assert_eq!(
        journal.search("slalphaneedle"),
        [(ACTIVITIES.to_owned(), 0)]
    );
    assert_eq!(journal.search("slalphastory").len(), 1);

    // Narrowed row and its regenerated story.md return while the tombstone stays on disk.
    journal.lines(
        ACTIVITIES,
        &[
            streamless("a", "slalphaneedle", &["090000_300"]),
            streamless("b", "slbravoneedle", &["090000_300"]),
        ],
    );
    journal.write(story_b, "# Story\n\nslbravostory regenerated.\n");
    journal.rescan(ACTIVITIES);
    journal.rescan(story_b);
    assert_eq!(
        journal.search("slbravoneedle"),
        [(ACTIVITIES.to_owned(), 1)]
    );
    assert_eq!(journal.search("slbravostory").len(), 1);
}

#[test]
fn a_days_briefing_and_its_weeks_page_are_out_while_the_journal_makes_them_again() {
    use crate::hide::{FileHide, HideCache};
    let journal = Journal::new("made-again");
    let briefing = "20260304/talents/morning_briefing.json";
    let week = "reflections/weekly/20260301.md";
    let decide = |rel: &str| HideCache::default().decide(journal.path(), rel);
    assert!(matches!(decide(briefing), FileHide::Index));
    assert!(matches!(decide(week), FileHide::Index));
    let ask = |thaw_done: bool, week_ended: Value| {
        json!({"version": 1, "asks": {"a": {"day": "20260304", "cause": "trash:op",
            "thaw": true, "thaw_done": thaw_done, "week": {"ended": week_ended}}}})
    };
    journal.json("health/owner-asks.json", ask(false, Value::Null));
    assert!(matches!(decide(briefing), FileHide::Skip));
    assert!(matches!(decide(week), FileHide::Skip));
    // Another day's briefing, and another week's page, are not.
    assert!(matches!(
        decide("20260310/talents/morning_briefing.json"),
        FileHide::Index
    ));
    assert!(matches!(
        decide("reflections/weekly/20260308.md"),
        FileHide::Index
    ));
    // The briefing is back once a current one is made; the page once its week is.
    journal.json("health/owner-asks.json", ask(true, Value::Null));
    assert!(matches!(decide(briefing), FileHide::Index));
    assert!(matches!(decide(week), FileHide::Skip));
    journal.json("health/owner-asks.json", ask(true, json!("built")));
    assert!(matches!(decide(week), FileHide::Index));
    // A store that can't be read keeps them out and is tried again.
    journal.write("health/owner-asks.json", "{");
    assert!(matches!(decide(briefing), FileHide::Undecidable(_)));
    assert!(matches!(decide(week), FileHide::Undecidable(_)));
}

#[test]
fn a_pulse_is_out_on_a_day_or_the_day_after_a_recording_went_to_the_trash() {
    use crate::hide::{FileHide, HideCache};
    let journal = Journal::new("pulse");
    let decide = |rel: &str| HideCache::default().decide(journal.path(), rel);
    recording(&journal, "090000_300", false);
    assert!(matches!(
        decide("20260304/talents/pulse.jsonl"),
        FileHide::Index
    ));
    recording(&journal, "090500_300", true);
    assert!(matches!(
        decide("20260304/talents/pulse.jsonl"),
        FileHide::Skip
    ));
    assert!(matches!(
        decide("20260305/talents/pulse.jsonl"),
        FileHide::Skip
    ));
    assert!(matches!(
        decide("20260306/talents/pulse.jsonl"),
        FileHide::Index
    ));
    assert!(matches!(
        decide("20260303/talents/pulse.jsonl"),
        FileHide::Index
    ));
}

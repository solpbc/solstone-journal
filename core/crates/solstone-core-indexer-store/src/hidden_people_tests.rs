// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Connections found by name, when someone the owner has hidden goes by a name
//! like someone else's.

#![allow(clippy::disallowed_methods, clippy::disallowed_types)]

use std::fs;

use rusqlite::Connection;
use serde_json::{Value, json};
use solstone_core_entity::{reset_test_counters, total_relationship_read_count};
use solstone_core_indexer::edges::candidates::EdgeResolver;

use crate::db::db_path;
use crate::hide_tests::Journal;
use crate::scan::{rebuild_edges, scan_journal};

fn person(journal: &Journal, facet: &str, id: &str, name: &str) {
    journal.write(
        &format!("entities/{id}/entity.json"),
        &json!({"id": id, "name": name, "type": "Person"}).to_string(),
    );
    journal.write(
        &format!("facets/{facet}/entities/{id}/entity.json"),
        &json!({"entity_id": id}).to_string(),
    );
}

/// Write Sam Rivera as the owner's hide, or unhide, leaves them.
fn set_sam_rivera_hidden(journal: &Journal, hidden: bool) {
    let mut entity = json!({"id": "sam_rivera", "name": "Sam Rivera", "type": "Person"});
    let mut link = json!({"entity_id": "sam_rivera"});
    if hidden {
        entity["blocked"] = json!(true);
        link["detached"] = json!(true);
        link["detached_by"] = json!("hide");
    }
    journal.write("entities/sam_rivera/entity.json", &entity.to_string());
    journal.write(
        "facets/work/entities/sam_rivera/entity.json",
        &link.to_string(),
    );
}

fn day_entry(names: [&str; 2]) -> String {
    names
        .map(|name| json!({"type": "Person", "name": name, "segments": ["090000_300"]}).to_string())
        .join("\n")
        + "\n"
}

/// Every kind of file that connects two people by name alone, each on a day of
/// its own.
fn write_files(journal: &Journal, month: &str, names: [&str; 2]) {
    let [one, other] = names;
    journal.write(
        &format!("facets/work/entities/{month}01.jsonl"),
        &day_entry(names),
    );
    journal.write(
        &format!("facets/work/events/{month}02.jsonl"),
        &format!(
            "{}\n",
            json!({"title": "Planning", "start": "09:00:00", "participants": names})
        ),
    );
    journal.write(
        &format!("chronicle/{month}03/default/090000_300/talents/documents.json"),
        &json!({"parties": [{"name": one}, {"name": other}]}).to_string(),
    );
    journal.write(
        &format!("chronicle/{month}04/default/090000_300/screen.jsonl"),
        &format!(
            "{}\n",
            json!({"content": {"messaging": {
                "view": "conversation", "app": "Messages", "thread": "Planning",
                "messages": [
                    {"sender": one, "timestamp": 1, "text": "hi"},
                    {"sender": other, "timestamp": 2, "text": "hey"},
                ],
            }}})
        ),
    );
}

/// The days that connect Ada with `id`, each once, in order.
fn days_with(journal: &Journal, id: &str) -> Vec<String> {
    let conn = Connection::open(db_path(journal.path())).unwrap();
    let mut statement = conn
        .prepare(
            "SELECT DISTINCT day FROM edges \
             WHERE (src='ada' AND dst=?1) OR (src=?1 AND dst='ada') ORDER BY day",
        )
        .unwrap();
    statement
        .query_map([id], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

fn days(month: &str) -> Vec<String> {
    (1..=4).map(|day| format!("{month}0{day}")).collect()
}

fn refresh(journal: &Journal) {
    let report = rebuild_edges(journal.path()).unwrap();
    assert_eq!((report.failed, report.remaining), (0, 0), "{report:?}");
}

#[test]
fn hiding_someone_gives_their_connections_to_no_one_until_they_are_back() {
    let journal = Journal::new("connections-by-name");
    person(&journal, "work", "ada", "Ada Stone");
    person(&journal, "work", "sam", "Sam");
    set_sam_rivera_hidden(&journal, false);
    write_files(&journal, "202605", ["Ada Stone", "Sam Rivera"]);
    write_files(&journal, "202606", ["Ada Stone", "Sam"]);
    scan_journal(journal.path(), true).unwrap();
    assert_eq!(days_with(&journal, "sam_rivera"), days("202605"));
    assert_eq!(days_with(&journal, "sam"), days("202606"));

    set_sam_rivera_hidden(&journal, true);
    refresh(&journal);
    assert_eq!(days_with(&journal, "sam_rivera"), Vec::<String>::new());
    assert_eq!(days_with(&journal, "sam"), days("202606"));

    set_sam_rivera_hidden(&journal, false);
    refresh(&journal);
    assert_eq!(days_with(&journal, "sam_rivera"), days("202605"));
    assert_eq!(days_with(&journal, "sam"), days("202606"));
}

/// Earlier versions matched names as if a hidden person weren't there. The
/// index here is built before they are, which stores just what those versions
/// stored: the same rows, lookups and digests.
#[test]
fn connections_already_given_to_someone_else_are_put_right_once() {
    let journal = Journal::new("connections-put-right");
    person(&journal, "work", "ada", "Ada Stone");
    person(&journal, "work", "sam", "Sam");
    write_files(&journal, "202605", ["Ada Stone", "Sam Rivera"]);
    write_files(&journal, "202606", ["Ada Stone", "Sam"]);
    scan_journal(journal.path(), true).unwrap();
    let given = [days("202605"), days("202606")].concat();
    assert_eq!(days_with(&journal, "sam"), given);

    set_sam_rivera_hidden(&journal, true);
    // The daily pass finds them, with no file or entity changed since.
    let report = scan_journal(journal.path(), false).unwrap();
    assert!(report.failures.is_empty(), "{report:?}");
    refresh(&journal);
    assert_eq!(days_with(&journal, "sam"), days("202606"));
    let again = rebuild_edges(journal.path()).unwrap();
    assert_eq!((again.marked, again.files), (0, 0), "{again:?}");
}

#[test]
fn a_facet_whose_hidden_names_cannot_be_read_waits_and_holds_up_no_other() {
    let journal = Journal::new("connections-unreadable-names");
    person(&journal, "work", "ada", "Ada Stone");
    person(&journal, "work", "sam", "Sam");
    for id in ["ada", "sam"] {
        journal.write(
            &format!("facets/home/entities/{id}/entity.json"),
            &json!({"entity_id": id}).to_string(),
        );
    }
    let names = "facets/work/hidden-names.json";
    journal.write(
        "facets/work/entities/20260501.jsonl",
        &day_entry(["Ada Stone", "Sam Rivera"]),
    );
    journal.write(
        "facets/home/entities/20260502.jsonl",
        &day_entry(["Ada Stone", "Sammy"]),
    );
    scan_journal(journal.path(), true).unwrap();
    assert_eq!(days_with(&journal, "sam"), ["20260501"]);

    journal.write(names, "{");
    // Both facets have something new to check: another name for Sam.
    let sam = "entities/sam/entity.json";
    let mut entity: Value =
        serde_json::from_str(&fs::read_to_string(journal.path().join(sam)).unwrap()).unwrap();
    entity["aka"] = json!(["Sammy"]);
    journal.write(sam, &entity.to_string());
    refresh(&journal);
    assert_eq!(days_with(&journal, "sam"), ["20260501", "20260502"]);

    // A new file there can't say whose the name is yet, so it waits too. That
    // fails nothing, or a rebuilt index would never be complete.
    journal.write(
        "facets/work/entities/20260503.jsonl",
        &day_entry(["Ada Stone", "Sam Rivera"]),
    );
    journal.write(
        "facets/work/events/20260504.jsonl",
        "{\"title\":\"Quarry walk\",\"participants\":[\"Ada Stone\",\"Sam Rivera\"]}\n",
    );
    let report = scan_journal(journal.path(), false).unwrap();
    assert_eq!(report.failed, 0, "{report:?}");
    assert_eq!(days_with(&journal, "sam"), ["20260501", "20260502"]);

    journal.write(
        names,
        r#"{"names":[{"name":"Sam Rivera","hidden_at":"2026-05-01T07:00:00Z"}]}"#,
    );
    refresh(&journal);
    assert_eq!(days_with(&journal, "sam"), ["20260502"]);
}

/// Once their entity is lost or damaged, only the mark on their link still
/// says that they're hidden.
#[test]
fn losing_a_hidden_persons_entity_gives_their_connections_to_no_one() {
    let entity = "entities/sam_rivera/entity.json";
    for left in [None, Some("{")] {
        let journal = Journal::new("connections-lost-entity");
        person(&journal, "work", "ada", "Ada Stone");
        person(&journal, "work", "sam", "Sam");
        set_sam_rivera_hidden(&journal, true);
        for (day, name) in [("20260501", "Sam Rivera"), ("20260502", "Sam")] {
            journal.write(
                &format!("facets/work/entities/{day}.jsonl"),
                &day_entry(["Ada Stone", name]),
            );
        }
        scan_journal(journal.path(), true).unwrap();
        refresh(&journal);
        assert_eq!(days_with(&journal, "sam"), ["20260502"]);

        match left {
            Some(text) => journal.write(entity, text),
            None => fs::remove_file(journal.path().join(entity)).unwrap(),
        }
        refresh(&journal);
        assert_eq!(days_with(&journal, "sam"), ["20260502"], "{left:?}");
    }
}

/// A facet can have thousands of links, and every change of an entity checks
/// it again.
#[test]
fn a_check_reads_each_link_of_a_facet_once() {
    let journal = Journal::new("connections-links-once");
    person(&journal, "work", "ada", "Ada Stone");
    person(&journal, "work", "sam", "Sam");
    reset_test_counters();
    EdgeResolver::new(journal.path())
        .polite_meta_digest("work")
        .unwrap();
    assert_eq!(total_relationship_read_count(), 2);
}

/// A rebuild lets other work in between its slices, and the check that a hide
/// queues can be that work. No later check looks at the facet again, so a
/// slice that went by what was hidden before it would leave wrong rows.
#[cfg(feature = "full-tests")]
#[test]
fn a_hide_between_two_slices_of_a_rebuild_reaches_the_files_still_waiting() {
    use std::cell::Cell;

    use crate::edge_refresh::{STALE_EDGE_MTIME, stale_edge_count};
    use crate::scan::{
        REBUILD_EDGE_SLICE, invalidate_edges_admitted, rebuild_edges_with_checkpoint,
    };
    use crate::writer_admission::IndexAdmission;

    let journal = Journal::new("connections-mid-rebuild");
    person(&journal, "work", "ada", "Ada Stone");
    person(&journal, "work", "sam", "Sam");
    for day in ["20260501", "20260502"] {
        journal.write(
            &format!("facets/work/entities/{day}.jsonl"),
            &day_entry(["Ada Stone", "Sam Rivera"]),
        );
    }
    scan_journal(journal.path(), true).unwrap();
    refresh(&journal);
    let conn = Connection::open(db_path(journal.path())).unwrap();
    let step = Cell::new(0);
    let rebuild = |at_step: &dyn Fn()| {
        conn.execute(
            "UPDATE edge_files SET mtime=?1 WHERE path NOT LIKE 'edges:%'",
            [STALE_EDGE_MTIME],
        )
        .unwrap();
        assert_eq!(stale_edge_count(&conn).unwrap(), 2);
        step.set(0);
        rebuild_edges_with_checkpoint(journal.path(), &|| {
            step.set(step.get() + 1);
            at_step();
            Ok(())
        })
        .unwrap();
    };

    // In one slice, the last four steps are the two files, each asked about
    // before it is read and before its rows are kept.
    rebuild(&|| {});
    let last = step.get();
    rebuild(&|| {
        if step.get() == last - 3 {
            // The first takes a whole slice, which leaves the second waiting.
            std::thread::sleep(REBUILD_EDGE_SLICE);
        } else if step.get() == last - 1 {
            assert_eq!(stale_edge_count(&conn).unwrap(), 1);
            set_sam_rivera_hidden(&journal, true);
            let admission = IndexAdmission::acquire(journal.path(), "scan").unwrap();
            invalidate_edges_admitted(journal.path(), &admission, &|| Ok(())).unwrap();
        }
    });
    assert_eq!(days_with(&journal, "sam"), Vec::<String>::new());
}

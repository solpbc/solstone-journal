// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What an interrupted refresh of connections leaves, and what picks it up.

#![allow(clippy::disallowed_methods, clippy::disallowed_types)]

use std::cell::Cell;
use std::fs;

use serde_json::json;
use sha2::{Digest, Sha256};
use solstone_core_indexer_todo::{Token, enqueue_token, listed_attempts};

use super::*;
use crate::hide_tests::Journal;
use crate::todo::{drain_now, queue_upgrade_if_needed};

const CALENDAR: &str = "phone_calendar";

/// A checkpoint that refuses once it has been asked `allowed` times.
fn stop_after(allowed: usize) -> impl Fn() -> Result<(), String> {
    let asked = Cell::new(0);
    move || {
        asked.set(asked.get() + 1);
        if asked.get() > allowed {
            Err("stopped".to_owned())
        } else {
            Ok(())
        }
    }
}

fn person(journal: &Journal, id: &str, name: &str, email: &str, principal: bool) {
    let mut identity = json!({"id": id, "name": name, "type": "Person", "emails": [email]});
    if principal {
        identity["is_principal"] = json!(true);
    }
    journal.json(&format!("entities/{id}/entity.json"), identity);
}

/// An indexed journal holding a meeting with Alex, before the journal knows
/// either Alex or its owner.
fn journal_with_a_meeting(name: &str) -> Journal {
    let journal = Journal::new(name);
    journal.write(
        "config/journal.json",
        r#"{"identity":{"timezone":"America/Denver","email_addresses":["owner@example.com"]}}"#,
    );
    journal.json(
        &format!("streams/{CALENDAR}.json"),
        json!({
            "name": CALENDAR, "kind": "observer", "host": null, "platform": null,
            "created_at": 0, "last_day": null, "last_segment": null, "seq": 1,
            "cid": format!("sha256:{}", "a".repeat(64)), "source": "calendar",
        }),
    );
    let segment = format!("chronicle/20261019/{CALENDAR}/094200_300");
    journal.json(
        &format!("{segment}/stream.json"),
        json!({"stream": CALENDAR, "prev_day": null, "prev_segment": null, "seq": 1}),
    );
    // A meeting on 2026-10-27, organized by Alex, with the owner invited.
    let golden = include_str!("../../../fixtures/calendar_notes/golden.jsonl");
    let line = format!("{}\n", golden.lines().next().unwrap());
    journal.write(
        &format!("{segment}/calendar_{:x}.jsonl", Sha256::digest(&line)),
        &line,
    );
    let report = journal.scan(true);
    assert_eq!(report.failed, 0, "{report:?}");
    assert_eq!(guests(&journal), Vec::<String>::new());
    journal
}

fn guests(journal: &Journal) -> Vec<String> {
    let conn = journal.conn();
    let mut statement = conn
        .prepare("SELECT dst FROM edges WHERE kind='scheduled-with' ORDER BY dst")
        .unwrap();
    statement
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

#[test]
fn a_refresh_stopped_at_any_point_still_links_calendar_guests_the_next_time() {
    let mut stops = 0;
    loop {
        let journal = journal_with_a_meeting("guests-stopped");
        // Changes who the owner is, whom speakers match and the candidates.
        person(&journal, "owner", "Jordan Lee", "owner@example.com", true);
        person(&journal, "alex", "Alex Rivera", "alex@example.com", false);
        let mut conn = journal.conn();
        let mut resolver = EdgeResolver::new(journal.path());
        let stopped =
            invalidate_edges(&mut conn, journal.path(), &mut resolver, &stop_after(stops)).is_err();
        drop(conn);
        if !stopped {
            assert_eq!(guests(&journal), ["alex"]);
            break;
        }
        // The route a saved person takes. It never reaches the scan's own link.
        enqueue_token(journal.path(), Token::EntitySearch).unwrap();
        let report = drain_now(journal.path()).unwrap();
        assert_eq!(report.failed, 0, "{report:?}");
        assert_eq!(guests(&journal), ["alex"], "stopped after {stops}");
        stops += 1;
    }
    // The owner's mark, the speakers' and the candidates' each committed alone.
    assert!(stops >= 4, "{stops}");
}

/// Two people connected by name in `work`, on files of each kind.
fn connected_journal(name: &str) -> Journal {
    let journal = Journal::new(name);
    for (id, name) in [("ada", "Ada Stone"), ("sam", "Sam Rivera")] {
        journal.entity(id, name, false);
        journal.link("work", id, json!({"entity_id": id}));
    }
    journal.lines(
        "facets/work/entities/20260501.jsonl",
        &["Ada Stone", "Sam Rivera"]
            .map(|name| json!({"type": "Person", "name": name, "segments": ["090000_300"]})),
    );
    for rel in [LIVE, DELETED, MISSING] {
        journal.json(
            &format!("chronicle/{rel}"),
            json!({"parties": [{"name": "Ada Stone"}, {"name": "Sam Rivera"}]}),
        );
    }
    let report = journal.scan(true);
    assert_eq!(report.failed, 0, "{report:?}");
    // The names those files looked up are first checked by the pass after.
    journal.scan(false);
    journal
}

const LIVE: &str = "20260502/default/090000_300/talents/documents.json";
const DELETED: &str = "20260503/default/090000_300/talents/documents.json";
const MISSING: &str = "20260504/default/090000_300/talents/documents.json";

#[test]
fn an_index_missing_only_a_later_upgrade_asks_for_it_and_a_healthy_one_doesnt() {
    let journal = connected_journal("connections-upgrade");
    let root = journal.path();
    assert!(!queue_upgrade_if_needed(root).unwrap());
    for mark in ["edges:activity-ids", "edges:candidates:meta:work"] {
        let forgotten = journal
            .conn()
            .execute("DELETE FROM edge_files WHERE path=?", [mark])
            .unwrap();
        assert_eq!(forgotten, 1, "{mark}");
        assert!(queue_upgrade_if_needed(root).unwrap(), "{mark}");
        assert!(
            listed_attempts(root, Token::EntitySearch)
                .unwrap()
                .is_some()
        );
        for _ in 0..2 {
            let report = drain_now(root).unwrap();
            assert_eq!(report.failed, 0, "{report:?}");
        }
        assert!(!queue_upgrade_if_needed(root).unwrap(), "{mark}");
    }
}

#[test]
fn a_facet_whose_hidden_names_cant_be_read_doesnt_ask_for_an_upgrade_until_they_can() {
    let journal = connected_journal("connections-upgrade-unreadable");
    let root = journal.path();
    journal
        .conn()
        .execute(
            "DELETE FROM edge_files WHERE path='edges:candidates:meta:work'",
            [],
        )
        .unwrap();
    journal.write("facets/work/hidden-names.json", "{");
    assert!(!queue_upgrade_if_needed(root).unwrap());
    journal.hide_names("work", &["Quinn"]);
    assert!(queue_upgrade_if_needed(root).unwrap());
}

/// Every edge row and stored time, to see that nothing changed.
fn everything(journal: &Journal) -> (Vec<(String, i64)>, i64) {
    let conn = journal.conn();
    let mut statement = conn
        .prepare("SELECT path, mtime FROM edge_files ORDER BY path")
        .unwrap();
    let files = statement
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    let rows = conn
        .query_row("SELECT count(*) FROM edges", [], |row| row.get(0))
        .unwrap();
    (files, rows)
}

#[test]
fn a_refresh_commits_nothing_after_its_checkpoint_refuses() {
    let journal = connected_journal("connections-refused");
    journal.write("chronicle/20260503/default/090000_300/tombstone.json", "{}");
    let missing = MISSING
        .split('/')
        .fold(journal.path().join("chronicle"), |path, part| {
            path.join(part)
        });
    fs::remove_file(missing).unwrap();
    for rel in [LIVE, DELETED, MISSING] {
        let marked = journal
            .conn()
            .execute("UPDATE edge_files SET mtime=-1 WHERE path=?", [rel])
            .unwrap();
        assert_eq!(marked, 1, "{rel}");
        let before = everything(&journal);
        let mut conn = journal.conn();
        let mut resolver = EdgeResolver::new(journal.path());
        // The file is let in, then the writer is needed elsewhere.
        let refused = refresh_stale_edges(
            &mut conn,
            journal.path(),
            &mut resolver,
            &stop_after(1),
            None,
        );
        assert!(
            matches!(refused, Err(StoreError::WriterAdmission { .. })),
            "{rel}: {refused:?}"
        );
        assert_eq!(everything(&journal), before, "{rel}");
        refresh_stale_edges(&mut conn, journal.path(), &mut resolver, &|| Ok(()), None).unwrap();
        assert_ne!(everything(&journal), before, "{rel}");
    }
}

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What is shared of an Experience is brought up to date after each change to it.

#![cfg(all(test, feature = "full-tests"))]

use std::io::{ErrorKind, Read};
use std::os::unix::net::UnixListener;
use std::time::Duration;

use serde_json::{Value, json};
use solstone_core_facets::{append_activity_record, create_facet};

use super::{execute, parse};

/// Every line sent to the journal's bus since the last call. A sender has closed
/// its end before the command that sent it returns, so nothing here waits for one.
fn sent(bus: &UnixListener) -> Vec<Value> {
    let mut lines = Vec::new();
    loop {
        match bus.accept() {
            Ok((mut stream, _)) => {
                stream.set_nonblocking(false).unwrap();
                let limit = Some(Duration::from_secs(5));
                stream.set_read_timeout(limit).unwrap();
                let mut text = String::new();
                stream.read_to_string(&mut text).unwrap();
                lines.extend(text.lines().map(|line| serde_json::from_str(line).unwrap()));
            }
            Err(error) if error.kind() == ErrorKind::WouldBlock => return lines,
            Err(error) => panic!("{error}"),
        }
    }
}

#[test]
fn sharing_hears_of_a_change_once_even_when_no_new_story_can_be_asked_for() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    create_facet(root, "garden", "Garden", "", "#6366f1", "", None).unwrap();
    for id in ["dinner", "walk"] {
        let row = json!({"id": id, "stream": "watch", "activity": "social", "title": id});
        let row = row.as_object().unwrap().clone();
        let _ = append_activity_record(root, "garden", "20260304", row).unwrap();
    }
    let run = |args: &[&str]| -> Value {
        let args = args.iter().map(Into::into).collect::<Vec<_>>();
        let run = execute(parse(&args), root, None, None);
        assert_eq!(run.exit_code, 0, "{args:?}: {}", run.stderr);
        serde_json::from_str(&run.stdout).unwrap()
    };
    let dinner = "20260304:watch:dinner";
    let created = run(&[
        "create",
        "--facet",
        "garden",
        "--activity",
        dinner,
        "--title",
        "Dinner out",
        "--json",
    ]);
    let id = created["experience"]["id"].as_str().unwrap();

    std::fs::create_dir_all(root.join("social/sent")).unwrap();
    std::fs::write(root.join("social/sent/experience-shares.json"), "{}").unwrap();
    std::fs::create_dir_all(root.join("health")).unwrap();
    std::fs::write(root.join("health/owner-asks.json"), "{ damaged").unwrap();
    let bus = UnixListener::bind(root.join("health/callosum.sock")).unwrap();
    bus.set_nonblocking(true).unwrap();

    let walk = "20260304:watch:walk";
    for (verb, change) in [
        ("add-activity", ["--activity", walk]),
        ("remove-activity", ["--activity", walk]),
        ("update", ["--title", "Dinner with friends"]),
        ("update", ["--release-hold", "title"]),
    ] {
        let mut args = vec![verb, "--day", "20260304", "--facet", "garden", "--id", id];
        args.extend(change);
        args.push("--json");
        assert_eq!(run(&args)["asked"], false, "{change:?}");
        let heard = sent(&bus)
            .iter()
            .filter(|line| line["tract"] == "social" && line["event"] == "experience_changed")
            .count();
        assert_eq!(heard, 1, "{verb} {change:?}");
    }
}

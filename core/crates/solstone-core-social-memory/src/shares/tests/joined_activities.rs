// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What a share sends once later evidence joins two of its activities into one.

use super::facet_merges::Journal;
use super::*;
use solstone_core_facets::JoinedActivity;

const DAY: &str = "20261120";
const EARLY: &str = "Early half";
const LATE: &str = "Later half";
const WHOLE: &str = "All of it";

struct Joined {
    journal: Journal,
    early: ActivityRef,
    late: ActivityRef,
}

impl Joined {
    fn new() -> Self {
        let journal = Journal::new();
        Self {
            early: journal.add("personal", "act_early", EARLY, "070000_600"),
            late: journal.add("personal", "act_late", LATE, "071000_600"),
            journal,
        }
    }

    /// The activity `into` holds both recordings now, by the steps the journal takes.
    fn join(&self, into: &str) -> ActivityRef {
        let root = self.journal.root();
        let days = root.join("facets").join("personal").join("activities");
        let day = days.join(format!("{DAY}.jsonl"));
        let rows = std::fs::read_to_string(&day).unwrap();
        let rows: Vec<Value> = rows
            .lines()
            .map(|row| serde_json::from_str(row).unwrap())
            .collect();
        let is = |row: &Value, id: &str| row["id"] == id;
        let mut whole = rows
            .iter()
            .find(|row| is(row, "act_early"))
            .unwrap()
            .clone();
        whole["id"] = json!(into);
        whole["title"] = json!(WHOLE);
        whole["description"] = json!(format!("Details of {WHOLE}"));
        whole["segments"] = json!(["070000_600", "071000_600"]);
        let absorbed = ["act_early", "act_late"]
            .into_iter()
            .filter(|id| *id != into);
        let absorbed: Vec<String> = absorbed.map(str::to_owned).collect();
        let write = |rows: &[Value]| {
            let lines: String = rows.iter().map(|row| format!("{row}\n")).collect();
            std::fs::write(&day, lines).unwrap();
        };
        let mut rows: Vec<_> = rows.into_iter().filter(|row| !is(row, into)).collect();
        rows.push(whole);
        write(&rows);
        let joined = JoinedActivity {
            facet: "personal",
            day: DAY,
            into,
            absorbed: &absorbed,
        };
        joined
            .follow_in_experiences(root, "2026-11-20T21:30:00Z")
            .unwrap();
        rows.retain(|row| !absorbed.iter().any(|id| is(row, id)));
        write(&rows);
        ActivityRef {
            id: into.into(),
            ..self.early.clone()
        }
    }
}

#[test]
fn a_joined_activity_the_owner_hasnt_seen_waits() {
    for (into, both) in [("act_whole", true), ("act_early", false)] {
        let joined = Joined::new();
        let journal = &joined.journal;
        let mut held = vec![journal.coffee.clone(), joined.late.clone()];
        if both {
            held.push(joined.early.clone());
        }
        let shared = journal.create("personal", "A morning", held);
        journal.share(&shared, &[]);
        assert_eq!(journal.sent().0.len(), 1);

        joined.join(into);

        let (writes, deletes) = journal.sync();
        assert!(deletes.is_empty(), "{into}");
        let [(_, record)] = writes.as_slice() else {
            panic!("the smaller activities leave the copy: {writes:?}");
        };
        let sent = record.to_string();
        assert!(sent.contains("Morning coffee"), "{sent}");
        for gone in [WHOLE, EARLY, LATE] {
            assert!(!sent.contains(gone), "{into}: {sent}");
        }
        assert!(journal.waiting(&shared).contains(WHOLE), "{into}");

        journal.share(&shared, &[]);
        assert!(journal.sent().0[0].1.to_string().contains(WHOLE), "{into}");
    }
}

#[test]
fn a_shared_experience_of_only_joined_activities_comes_back_where_it_was() {
    let joined = Joined::new();
    let journal = &joined.journal;
    let held = vec![joined.early.clone(), joined.late.clone()];
    let shared = journal.create("personal", "A morning", held);
    journal.share(&shared, &[]);
    let at = journal.sent().0.remove(0).0;

    joined.join("act_whole");

    let (writes, deletes) = journal.sync();
    assert_eq!((writes.len(), deletes.len()), (0, 1));
    journal.share(&shared, &[]);
    let (writes, _) = journal.sent();
    assert_eq!(writes[0].0, at);
    assert!(writes[0].1.to_string().contains(WHOLE));
}

#[test]
fn an_activity_the_owner_shared_stays_shared_as_it_grows() {
    for leaves_out in [false, true] {
        let joined = Joined::new();
        let journal = &joined.journal;
        let coffee = journal.coffee.clone();
        let held = vec![coffee.clone(), joined.early.clone(), joined.late.clone()];
        let shared = journal.create("personal", "A morning", held);
        let out = if leaves_out { vec![coffee] } else { Vec::new() };
        journal.share(&shared, &out);
        journal.sent();

        joined.join("act_early");

        let (writes, deletes) = journal.sync();
        assert!(deletes.is_empty());
        let sent = writes[0].1.to_string();
        assert_eq!(sent.contains("Morning coffee"), !leaves_out, "{sent}");
        assert!(!sent.contains(LATE), "{sent}");
        assert!(
            sent.contains("2026-11-20T07:20:00Z"),
            "its longer times: {sent}"
        );
        // Its new words can tell of what was left out, so then they wait.
        assert_eq!(sent.contains(WHOLE), !leaves_out, "{sent}");
    }
}

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#![allow(clippy::disallowed_methods)]

use std::cell::{Cell, RefCell};

use solstone_core_entity::{EntityLabel, read_entity_identity, save_entity_identity};

use super::*;

struct Journal(tempfile::TempDir);

impl Journal {
    fn new() -> Self {
        let journal = Self(tempfile::tempdir().unwrap());
        for facet in ["home", "work"] {
            solstone_core_facets::create_facet(journal.root(), facet, facet, "", "", "", None)
                .unwrap();
        }
        journal
    }

    fn root(&self) -> &Path {
        self.0.path()
    }

    fn write(&self, path: &str, text: &str) {
        let path = self.root().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn entity(&self, id: &str, identity: Value) {
        let mut identity = identity;
        identity["id"] = json!(id);
        save_entity_identity(self.root(), id, &identity, None).unwrap();
        self.write(
            &format!("facets/home/entities/{id}/entity.json"),
            &json!({"entity_id": id, "description": format!("Saved about {id}")}).to_string(),
        );
    }

    fn day(&self, facet: &str, day: &str, rows: &[(&str, &str, &str)]) {
        let lines: String = rows
            .iter()
            .map(|(kind, name, text)| {
                format!(
                    "{}\n",
                    json!({"type": kind, "name": name, "description": text})
                )
            })
            .collect();
        self.write(&format!("facets/{facet}/entities/{day}.jsonl"), &lines);
    }

    fn label(&self, id: &str) -> Option<EntityLabel> {
        entity_label(read_entity_identity(self.root(), id).unwrap()?.value())
    }

    fn text(&self, id: &str) -> Option<String> {
        self.label(id).map(|label| label.text)
    }
}

fn answer(label: &str) -> Option<String> {
    Some(json!({"shown": "", "relation_to": "none", "label": label}).to_string())
}

/// Run `day` with `ask` as the model, and return the entries it was sent.
fn run(
    journal: &Journal,
    day: &str,
    ask: impl Fn(&str) -> Option<String>,
) -> (Outcome, Vec<String>) {
    let sent = RefCell::new(Vec::new());
    let outcome = tend(
        journal.root(),
        day,
        &Run {
            now_ms: &|| 1_800_000_000_000,
            stop: &|| false,
            admits: &|_| true,
            ask: &|request| {
                let ContentPart::Text { text } = &request.contents[0] else {
                    panic!("a label is asked for in text");
                };
                let entry = text.split_once("## Entry\n\n").unwrap().1.to_owned();
                sent.borrow_mut().push(entry.clone());
                ask(&entry)
            },
        },
    );
    (outcome, sent.into_inner())
}

#[test]
fn the_first_run_labels_every_entity_that_may_have_one() {
    let journal = Journal::new();
    journal.entity(
        "pepper",
        json!({"name": "Pepper", "type": "Person", "aka": ["Pep"]}),
    );
    journal.entity("rosa", json!({"name": "Rosa", "type": "Person"}));
    journal.entity(
        "me",
        json!({"name": "Ines", "type": "Person", "is_principal": true}),
    );
    journal.entity(
        "gone",
        json!({"name": "Omar", "type": "Person", "blocked": true}),
    );
    journal.entity(
        "hugo",
        json!({"name": "Hugo", "type": "Person", "label": {"text": "friend", "set_by": "owner", "at": 1}}),
    );
    for (day, text) in [
        ("20260101", "too old to read"),
        ("20260102", "Slept on the desk"),
        ("20260103", "Knocked a glass over"),
        ("20260104", "Asked for  dinner\ntwice"),
        ("20260105", "Sat in a box"),
        ("20260106", "The cat purred"),
        ("20260107", "from a later day"),
    ] {
        journal.day("home", day, &[("Person", "Pep", text)]);
    }

    let (outcome, sent) = run(&journal, "20260106", |entry| {
        answer(if entry.contains("Pepper") { "cat" } else { "" })
    });

    assert_eq!((outcome.calls, outcome.written, outcome.failed), (2, 1, 0));
    assert_eq!(
        sent[0],
        "### Pepper\nType: Person\nSaved description: Saved about pepper\nAlso written: Pep\nWhat happened:\n\
         - 20260102: Slept on the desk\n- 20260103: Knocked a glass over\n- 20260104: Asked for dinner twice\n\
         - 20260105: Sat in a box\n- 20260106: The cat purred"
    );
    assert!(sent[1].starts_with("### Rosa\n"));
    assert_eq!(
        journal.label("pepper"),
        Some(EntityLabel {
            text: "cat".to_owned(),
            set_by_owner: false
        })
    );
    assert_eq!(journal.text("rosa"), None);

    let (outcome, _) = run(&journal, "20260106", |_| panic!("nothing is due again"));
    assert_eq!(outcome.calls, 0);
}

#[test]
fn a_different_label_waits_for_a_second_day_to_agree() {
    let journal = Journal::new();
    journal.entity("pepper", json!({"name": "Pepper", "type": "Person"}));
    let on = |day: &str, label: &'static str| {
        journal.day("home", day, &[("Person", "Pepper", "Slept")]);
        run(&journal, day, |_| answer(label));
        journal.text("pepper")
    };
    let is = |text: &str| Some(text.to_owned());
    assert_eq!(on("20260101", "dog"), is("dog"));
    assert_eq!(on("20260102", "cat"), is("dog"), "one day isn't enough");
    assert_eq!(on("20260103", "fox"), is("dog"), "nor are two that differ");
    assert_eq!(on("20260104", "cat"), is("dog"));
    assert_eq!(on("20260105", "cat"), is("cat"));
    assert_eq!(
        on("20260106", ""),
        is("cat"),
        "an empty answer removes nothing"
    );

    // Cleared by the owner: a word needs two days to come back.
    let mut identity = read_entity_identity(journal.root(), "pepper")
        .unwrap()
        .unwrap()
        .value()
        .clone();
    solstone_core_entity::set_owner_label(identity.as_object_mut().unwrap(), "", 1).unwrap();
    save_entity_identity(journal.root(), "pepper", &identity, None).unwrap();
    assert_eq!(on("20260107", "cat"), None);
    assert_eq!(on("20260108", "cat"), is("cat"));

    // Typed by the owner: never asked about again.
    solstone_core_entity::set_owner_label(identity.as_object_mut().unwrap(), "tabby", 1).unwrap();
    save_entity_identity(journal.root(), "pepper", &identity, None).unwrap();
    journal.day("home", "20260109", &[("Person", "Pepper", "Slept")]);
    run(&journal, "20260109", |_| panic!("the owner's label stands"));
    assert_eq!(journal.text("pepper"), is("tabby"));
}

#[test]
fn a_day_the_owner_hid_is_never_sent() {
    let journal = Journal::new();
    journal.entity("pepper", json!({"name": "Pepper", "type": "Person"}));
    journal.day("home", "20260101", &[("Person", "Pepper", "seen")]);
    journal.day("home", "20260102", &[("Person", "Pepper", "hidden")]);
    let hide = |text: &str| journal.write("solstone/apps/body/hidden-days.json", text);

    hide("not a list");
    let (outcome, _) = run(&journal, "20260102", |_| panic!("unknown days wait"));
    assert_eq!(outcome.calls, 0);

    hide(r#"{"days": ["20260102"]}"#);
    let (_, sent) = run(&journal, "20260102", |_| answer("cat"));
    assert!(
        sent[0].contains("seen") && !sent[0].contains("hidden"),
        "{sent:?}"
    );

    // Coming up on a day the owner hid is no reason to ask again.
    let journal = Journal::new();
    journal.entity("pepper", json!({"name": "Pepper", "type": "Person"}));
    journal.day("home", "20260101", &[("Person", "Pepper", "seen")]);
    run(&journal, "20260101", |_| answer("cat"));
    journal.day("home", "20260102", &[("Person", "Pepper", "hidden")]);
    journal.write(
        "solstone/apps/body/hidden-days.json",
        r#"{"days": ["20260102"]}"#,
    );
    let (_, sent) = run(&journal, "20260102", |_| answer("cat"));
    assert!(sent.is_empty(), "{sent:?}");

    // Hidden while the run is under way.
    let journal = Journal::new();
    for (id, name) in [("a", "Ada"), ("b", "Bo")] {
        journal.entity(id, json!({"name": name, "type": "Person"}));
    }
    journal.day(
        "home",
        "20260102",
        &[("Person", "Ada", "hidden"), ("Person", "Bo", "hidden")],
    );
    let (_, sent) = run(&journal, "20260102", |_| {
        journal.write(
            "solstone/apps/body/hidden-days.json",
            r#"{"days": ["20260102"]}"#,
        );
        answer("friend")
    });
    assert!(
        sent[0].contains("hidden") && !sent[1].contains("hidden"),
        "{sent:?}"
    );
}

const HIDES: &str = "facets/home/hidden-names.json";
const HIDDEN_PEPPER: &str =
    r#"{"names": [{"name": "Pepper", "hidden_at": "2026-01-01T00:00:00Z"}]}"#;
const PEPPER_LINK: &str = "facets/home/entities/pepper/entity.json";

#[test]
fn what_the_owner_hid_or_took_out_of_a_facet_is_never_sent() {
    let link = |by: Value| {
        json!({"entity_id": "pepper", "description": "Saved about pepper",
            "detached": true, "detached_by": by})
        .to_string()
    };
    for (path, text) in [
        (HIDES, HIDDEN_PEPPER.to_owned()),
        (HIDES, "not a list".to_owned()),
        (PEPPER_LINK, link(json!("hide"))),
        (PEPPER_LINK, link(Value::Null)),
    ] {
        let journal = Journal::new();
        journal.entity("pepper", json!({"name": "Pepper", "type": "Person"}));
        journal.day("home", "20260101", &[("Person", "Pepper", "set aside")]);
        journal.day("work", "20260101", &[("Person", "Pepper", "still there")]);
        journal.write(path, &text);
        let (_, sent) = run(&journal, "20260101", |_| answer("cat"));
        assert_eq!(sent.len(), 1, "{text}");
        assert!(sent[0].contains("still there"), "{text}: {}", sent[0]);
        assert!(!sent[0].contains("set aside"), "{text}: {}", sent[0]);
        assert!(!sent[0].contains("Saved about"), "{text}: {}", sent[0]);
        // Coming up there again is no reason to ask again.
        journal.day("home", "20260102", &[("Person", "Pepper", "set aside")]);
        let (_, sent) = run(&journal, "20260102", |_| answer("cat"));
        assert!(sent.is_empty(), "{text}: {sent:?}");
    }

    // Hidden while the run is under way.
    let journal = Journal::new();
    journal.entity("ada", json!({"name": "Ada", "type": "Person"}));
    journal.entity("pepper", json!({"name": "Pepper", "type": "Person"}));
    journal.day("home", "20260101", &[("Person", "Pepper", "set aside")]);
    journal.day("home", "20260102", &[("Person", "Ada", "Came by")]);
    let (_, sent) = run(&journal, "20260102", |_| {
        journal.write(HIDES, HIDDEN_PEPPER);
        answer("friend")
    });
    assert!(sent[0].starts_with("### Ada\n"), "{sent:?}");
    assert_eq!(sent.len(), 1, "{sent:?}");
}

#[test]
fn a_polite_name_counts_for_the_person_it_names() {
    for (saved, noted, counts) in [
        (&[("a", "田中", "Person")][..], "田中さん", true),
        (&[("a", "김민수", "Person")], "김민수님", true),
        (&[("a", "田中", "Company")], "田中さん", false),
        (&[("a", "田中部長", "Person")], "田中課長", false),
        (
            &[("a", "田中", "Person"), ("b", "田中様", "Person")],
            "田中さん",
            false,
        ),
    ] {
        let journal = Journal::new();
        for (id, name, kind) in saved {
            journal.entity(id, json!({"name": name, "type": kind}));
        }
        journal.day("home", "20260101", &[("Person", noted, "came by")]);
        let (_, sent) = run(&journal, "20260101", |_| answer(""));
        assert_eq!(
            sent.iter().any(|entry| entry.contains("came by")),
            counts,
            "{saved:?} {noted}"
        );
    }
}

/// Answer every completion with a label, telling `asked` what it was sent.
#[cfg(all(test, feature = "full-tests"))]
fn model(asked: impl Fn(&str) + Send + 'static) -> String {
    use std::io::{BufRead, BufReader, Read, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut first = String::new();
            reader.read_line(&mut first).unwrap();
            let mut length = 0;
            loop {
                let mut line = String::new();
                if reader.read_line(&mut line).unwrap() == 0 || line == "\r\n" {
                    break;
                }
                if let Some((name, value)) = line.split_once(':')
                    && name.eq_ignore_ascii_case("content-length")
                {
                    length = value.trim().parse().unwrap();
                }
            }
            let mut body = vec![0; length];
            reader.read_exact(&mut body).unwrap();
            let (status, reply) = if first.contains("/chat/completions") {
                asked(&String::from_utf8(body).unwrap());
                let reply = json!({"choices": [{"index": 0, "finish_reason": "stop",
                    "message": {"role": "assistant", "content": answer("cat").unwrap()}}],
                    "usage": {"prompt_tokens": 1, "completion_tokens": 1, "total_tokens": 2}});
                ("200 OK", reply.to_string())
            } else {
                ("404 Not Found", "{}".to_owned())
            };
            let _ = write!(
                stream,
                "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{reply}",
                reply.len()
            );
        }
    });
    format!("http://{address}")
}

#[cfg(all(test, feature = "full-tests"))]
#[test]
fn a_label_is_asked_for_on_this_journals_settings_until_the_day_stops() {
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicBool, Ordering};
    for stops in [false, true] {
        let journal = Journal::new();
        journal.entity("pepper", json!({"name": "Pepper", "type": "Person"}));
        journal.day("home", "20260101", &[("Person", "Pepper", "Purred")]);
        let sent = Arc::new(Mutex::new(Vec::new()));
        let stopped = Arc::new(AtomicBool::new(false));
        let (seen, stop) = (sent.clone(), stopped.clone());
        let address = model(move |body| {
            seen.lock().unwrap().push(body.to_owned());
            stop.store(stops, Ordering::SeqCst);
        });
        journal.write(
            "config/journal.json",
            &json!({
                "identity": {"timezone": "UTC"},
                "providers": {
                    "active": {"provider": "local"},
                    "local": {"endpoint_url": address, "served_model_id": "m",
                        "served_context_window": 8192},
                },
            })
            .to_string(),
        );
        let noon = Date::constant(2026, 1, 2)
            .at(12, 0, 0, 0)
            .in_tz("UTC")
            .unwrap()
            .timestamp()
            .as_millisecond();
        after_daily(
            journal.root(),
            "20260101",
            Arc::new(move || noon),
            Arc::new(move || stopped.load(Ordering::SeqCst)),
            None,
            |_| panic!("the owner's own endpoint needs no local engine"),
        );
        let sent = sent.lock().unwrap();
        assert_eq!(sent.len(), 1, "stops {stops}");
        assert!(sent[0].contains("### Pepper"), "{}", sent[0]);
        assert_eq!(
            journal.text("pepper").as_deref(),
            (!stops).then_some("cat"),
            "stops {stops}"
        );
    }
}

#[test]
fn a_muted_facet_says_nothing_and_a_shared_name_goes_by_type() {
    let journal = Journal::new();
    journal.entity("cooley", json!({"name": "Cooley", "type": "Company"}));
    journal.entity("cooley_2", json!({"name": "Cooley", "type": "Person"}));
    journal.day(
        "home",
        "20260101",
        &[
            ("Company", "Cooley", "Sent the contract"),
            ("Person", "Cooley", "Fixed the sink"),
            ("Tool", "Cooley", "Neither one"),
        ],
    );
    journal.day("work", "20260101", &[("Company", "Cooley", "set aside")]);
    let mut work = solstone_core_facets::observe_facet_declaration(journal.root(), "work")
        .unwrap()
        .unwrap()
        .value()
        .clone();
    work["muted"] = json!(true);
    journal.write("facets/work/facet.json", &work.to_string());
    let (_, sent) = run(&journal, "20260101", |_| answer(""));
    let all = sent.join("\n");
    assert!(
        !all.contains("Neither one") && !all.contains("set aside"),
        "{all}"
    );
    let of = |kind: &str| {
        sent.iter()
            .find(|entry| entry.contains(&format!("Type: {kind}")))
    };
    assert!(of("Company").unwrap().contains("Sent the contract"));
    assert!(of("Person").unwrap().contains("Fixed the sink"));
}

#[test]
fn a_friends_notes_never_label_the_city_of_that_name() {
    for (saved, other) in [("Place", "Person"), ("Person", "Place")] {
        let journal = Journal::new();
        journal.entity("austin", json!({"name": "Austin", "type": saved}));
        journal.day(
            "home",
            "20260101",
            &[(other, "Austin", "said of the other")],
        );
        journal.day("home", "20260102", &[(saved, "Austin", "said of this one")]);
        let (_, sent) = run(&journal, "20260102", |_| answer(""));
        assert_eq!(sent.len(), 1, "{saved}");
        assert!(sent[0].contains("said of this one"), "{}", sent[0]);
        assert!(!sent[0].contains("said of the other"), "{}", sent[0]);
    }
}

#[test]
fn a_run_stops_when_told_and_carries_on_the_next_day() {
    let journal = Journal::new();
    for (id, name) in [("a", "Ada"), ("b", "Bo"), ("c", "Cy")] {
        journal.entity(id, json!({"name": name, "type": "Person"}));
    }
    journal.day("home", "20260101", &[("Person", "Cy", "Came by")]);
    let calls = Cell::new(0);
    let tend_with = |stop: &dyn Fn() -> bool, admits: &dyn Fn(WorkBand) -> bool| {
        tend(
            journal.root(),
            "20260101",
            &Run {
                now_ms: &|| 1,
                stop,
                admits,
                ask: &|_| {
                    calls.set(calls.get() + 1);
                    answer("friend")
                },
            },
        )
    };
    // Older entries wait for an owner who hasn't agreed to work on history.
    assert_eq!(
        tend_with(&|| false, &|band| band == WorkBand::Recent).calls,
        1
    );
    assert_eq!(journal.text("c").as_deref(), Some("friend"));
    assert_eq!(tend_with(&|| calls.get() == 2, &|_| true).calls, 1);
    assert_eq!(tend_with(&|| false, &|_| true).calls, 1);
    assert!(["a", "b"].iter().all(|id| journal.text(id).is_some()));

    // A model that isn't answering ends the run, and what failed is tried again.
    let journal = Journal::new();
    for at in 0..9 {
        journal.entity(
            &format!("e{at}"),
            json!({"name": format!("Entry {at}"), "type": "Tool"}),
        );
    }
    let (outcome, _) = run(&journal, "20260101", |_| None);
    assert_eq!(
        (outcome.calls, outcome.failed),
        (FAILURES_IN_A_ROW, FAILURES_IN_A_ROW)
    );
    let (outcome, _) = run(&journal, "20260102", |_| answer("app"));
    assert_eq!((outcome.calls, outcome.written), (9, 9));
}

#[test]
fn a_run_ends_at_its_time_limit_and_the_next_one_goes_on() {
    let journal = Journal::new();
    for (id, name) in [("a", "Ada"), ("b", "Bo"), ("c", "Cy"), ("d", "Di")] {
        journal.entity(id, json!({"name": name, "type": "Person"}));
    }
    journal.day("home", "20260101", &[("Person", "Di", "Came by")]);
    journal.day("home", "20260102", &[("Person", "Bo", "Came by")]);
    let clock = Cell::new(0);
    let asked = RefCell::new(Vec::new());
    let run_on = |day: &str| {
        tend(
            journal.root(),
            day,
            &Run {
                now_ms: &|| clock.get(),
                stop: &|| false,
                admits: &|_| true,
                ask: &|request| {
                    let ContentPart::Text { text } = &request.contents[0] else {
                        panic!("a label is asked for in text");
                    };
                    let entry = text.split_once("### ").unwrap().1;
                    asked
                        .borrow_mut()
                        .push(entry.lines().next().unwrap().to_owned());
                    clock.set(clock.get() + RUN_LIMIT_MS / 2);
                    answer("friend")
                },
            },
        )
        .calls
    };
    assert_eq!(run_on("20260102"), 2);
    assert_eq!(run_on("20260103"), 2);
    assert_eq!(run_on("20260104"), 0);
    // What came up that day, then what was noted most recently, then the rest.
    assert_eq!(asked.into_inner(), ["Bo", "Di", "Ada", "Cy"]);
}

#[test]
fn a_first_label_goes_before_a_second_look() {
    let journal = Journal::new();
    for (id, name) in [("a", "Ada"), ("b", "Bo"), ("c", "Cy")] {
        journal.entity(id, json!({"name": name, "type": "Person"}));
    }
    journal.day("home", "20260101", &[("Person", "Ada", "Came by")]);
    run(&journal, "20260101", |_| answer("friend"));
    journal.entity("d", json!({"name": "Di", "type": "Person"}));
    journal.day(
        "home",
        "20260102",
        &[("Person", "Ada", "Came by"), ("Person", "Di", "Came by")],
    );
    let (_, sent) = run(&journal, "20260102", |_| answer("friend"));
    assert!(sent[0].starts_with("### Di") && sent[1].starts_with("### Ada"));
}

#[test]
fn what_the_owner_changes_during_a_run_holds_at_once() {
    let new_journal = || {
        let journal = Journal::new();
        for (id, name) in [("a", "Ada"), ("b", "Bo"), ("c", "Cy")] {
            journal.entity(id, json!({"name": name, "type": "Person"}));
        }
        journal
    };
    let change = |journal: &Journal, id: &str, field: &str, value: Value| {
        let mut identity = read_entity_identity(journal.root(), id)
            .unwrap()
            .unwrap()
            .value()
            .clone();
        identity[field] = value;
        save_entity_identity(journal.root(), id, &identity, None).unwrap();
    };

    // Hidden, or labeled by the owner, while an earlier entry was asked about.
    let journal = new_journal();
    let (outcome, _) = run(&journal, "20260101", |entry| {
        assert!(entry.starts_with("### Ada"), "{entry}");
        change(&journal, "b", "blocked", json!(true));
        change(
            &journal,
            "c",
            "label",
            json!({"text": "aunt", "set_by": "owner", "at": 1}),
        );
        answer("friend")
    });
    assert_eq!((outcome.calls, outcome.written), (1, 1));

    // Renamed while the model was answering: that answer isn't kept, and the
    // entity still gets its first label the next time.
    let journal = new_journal();
    let (outcome, _) = run(&journal, "20260101", |entry| {
        if entry.starts_with("### Ada") {
            change(&journal, "a", "name", json!("Ada Lark"));
        }
        answer("friend")
    });
    assert_eq!((outcome.calls, outcome.written), (3, 2));
    let (outcome, sent) = run(&journal, "20260102", |_| answer("singer"));
    assert_eq!((outcome.calls, outcome.written), (1, 1));
    assert!(sent[0].starts_with("### Ada Lark"));

    // The same when the answer was empty, and for one renamed before its turn:
    // its notes were found by the old name.
    let journal = new_journal();
    let (outcome, _) = run(&journal, "20260101", |entry| {
        if entry.starts_with("### Ada") {
            change(&journal, "a", "name", json!("Ada Lark"));
            change(&journal, "b", "aka", json!(["Bobo"]));
            return answer("");
        }
        answer("friend")
    });
    assert_eq!((outcome.calls, outcome.written), (2, 1));
    let (outcome, sent) = run(&journal, "20260102", |_| answer("singer"));
    assert_eq!((outcome.calls, outcome.written), (2, 2));
    assert!(sent[0].starts_with("### Ada Lark") && sent[1].starts_with("### Bo"));

    // A facet muted during the run ends it.
    let journal = new_journal();
    let (outcome, _) = run(&journal, "20260101", |_| {
        let mut home = solstone_core_facets::observe_facet_declaration(journal.root(), "home")
            .unwrap()
            .unwrap()
            .value()
            .clone();
        home["muted"] = json!(true);
        journal.write("facets/home/facet.json", &home.to_string());
        answer("friend")
    });
    assert_eq!(outcome.calls, 1);
}

#[test]
fn a_journal_in_another_language_asks_for_labels_in_it() {
    let entry = Entry {
        id: "pepper".to_owned(),
        folder: String::new(),
        identity: json!({"name": "Pepper", "type": "Person"}),
        descriptions: Vec::new(),
        notes: Vec::new(),
    };
    for in_english in [true, false] {
        let ContentPart::Text { text } = &request(&entry, in_english).contents[0] else {
            panic!("a label is asked for in text");
        };
        assert_eq!(text.contains(LANGUAGE), !in_english);
        assert!(text.ends_with("## Entry\n\n### Pepper\nType: Person"));
    }
}

#[test]
fn only_the_day_that_just_ended_is_read() {
    let today = Date::constant(2026, 1, 1);
    assert!(is_yesterday("20251231", today));
    assert!(!is_yesterday("20251230", today));
    assert!(!is_yesterday("20260101", today));
}

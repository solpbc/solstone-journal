// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#![cfg(unix)]

//! `journal __bundles`, through both programs it takes.

mod support;

use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

use nix::sys::signal::{Signal, kill};
use nix::unistd::Pid;
use serde_json::{Value, json};

struct Programs {
    folder: tempfile::TempDir,
}

impl Programs {
    fn new() -> Self {
        let folder = tempfile::tempdir().unwrap();
        for (name, from) in [
            (
                "solstone-core-journal",
                Path::new(env!("CARGO_BIN_EXE_solstone-core-journal")),
            ),
            ("solstone-core", support::core_binary()),
        ] {
            let program = folder.path().join(name);
            fs::copy(from, &program).unwrap();
            fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
        }
        fs::create_dir_all(folder.path().join("journal/config")).unwrap();
        Self { folder }
    }

    fn journal(&self) -> PathBuf {
        self.folder.path().join("journal")
    }

    fn set(&self, config: &str) {
        fs::write(self.journal().join("config/journal.json"), config).unwrap();
    }

    fn command(&self, program: &str, args: &[&str]) -> Command {
        let mut command = Command::new(self.folder.path().join(program));
        command
            .args(args)
            .env("HOME", self.folder.path().join("home"))
            .env("SOLSTONE_JOURNAL", self.journal());
        command
    }

    fn run(&self, program: &str, args: &[&str]) -> Output {
        self.command(program, args).output().unwrap()
    }

    fn bundles(&self, args: &[&str]) -> (Option<i32>, Value) {
        let args = [&["__bundles"], args].concat();
        let output = self.run("solstone-core-journal", &args);
        assert!(output.stderr.is_empty(), "{output:?}");
        let answer = serde_json::from_slice(&output.stdout).unwrap();
        (output.status.code(), answer)
    }
}

fn everything_in(folder: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let (mut files, mut folders) = (BTreeMap::new(), vec![folder.to_path_buf()]);
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                files.insert(path.clone(), Vec::new());
                folders.push(path);
            } else {
                files.insert(path.clone(), fs::read(&path).unwrap());
            }
        }
    }
    files
}

#[test]
fn it_isnt_there_until_the_journal_has_bundles() {
    let programs = Programs::new();
    let source = programs.folder.path().join("letters");
    fs::create_dir(&source).unwrap();
    fs::write(source.join("letter.txt"), "a letter").unwrap();
    let source = source.to_str().unwrap();
    let id = "0123456789abcdef0123456789abcdef";
    let journal = programs.journal();
    for config in [
        None,
        Some("{}"),
        Some(r#"{"bundles":{"released":false}}"#),
        Some(r#"{"bundles":{"released":"true"}}"#),
        Some(r#"{"bundles":{"released":1}}"#),
        Some(r#"{"bundles":{"released":true}"#),
    ] {
        if let Some(config) = config {
            programs.set(config);
        }
        let before = everything_in(&journal);
        for args in [
            &[][..],
            &["add", source],
            &["resume", id],
            &["list"],
            &["show", id],
            &["files", id],
            &["stop", id],
            &["save", id, id],
            &["saved"],
            &["place", "add", source],
            &["place", "list"],
            &["check", id],
            &["recover", source, "--to", source],
            &["find", "letter"],
            &["copies"],
            &["copies", id],
            &["inside", id, "0"],
            &["preview", id, "0", source],
            &["work"],
            &["--help"],
        ] {
            for program in ["solstone-core-journal", "solstone-core"] {
                let answer = programs.run(program, &[&["__bundles"], args].concat());
                let unknown = programs.run(program, &[&["__nothing"], args].concat());
                let hides = |output: &[u8]| {
                    String::from_utf8_lossy(output).replace("__nothing", "__bundles")
                };
                assert_eq!(answer.status.code(), unknown.status.code());
                assert_ne!(answer.status.code(), Some(0));
                assert_eq!(hides(&answer.stdout), hides(&unknown.stdout));
                assert_eq!(hides(&answer.stderr), hides(&unknown.stderr));
            }
        }
        assert_eq!(everything_in(&journal), before, "{config:?}");
    }
}

#[test]
fn bringing_a_bundle_in_and_clearing_it() {
    let programs = Programs::new();
    programs.set(r#"{"bundles":{"released":true}}"#);
    let source = programs.folder.path().join("canary-source");
    fs::create_dir(&source).unwrap();
    fs::write(source.join("canary-one.txt"), "one").unwrap();
    fs::write(source.join("canary-two.jpg"), "two").unwrap();
    // One with something wrong inside it, for what's said about that.
    fs::write(source.join("canary-wrong.zip"), "PK\x03\x04canary").unwrap();
    let dates = || {
        let names = ["", "canary-one.txt", "canary-two.jpg", "canary-wrong.zip"];
        names.map(|name| fs::metadata(source.join(name)).unwrap().modified().unwrap())
    };
    let before = (everything_in(&source), dates());

    assert_eq!(
        programs.bundles(&["list"]),
        (Some(0), json!({"bundles": []}))
    );
    let usage = json!({"error": {"code": "usage"}});
    assert_eq!(programs.bundles(&["add"]), (Some(64), usage));
    let nowhere = programs.bundles(&["add", "canary-nowhere"]);
    let not_there = json!({"error": {"code": "source_not_there"}});
    assert_eq!(nowhere, (Some(1), not_there));

    let path = source.to_str().unwrap();
    let (code, added) = programs.bundles(&["add", path, "--name", "letters"]);
    assert_eq!(code, Some(0));
    let bundle = &added["bundle"];
    assert_eq!(
        (&bundle["state"], &bundle["name"]),
        (&json!("listed"), &json!("letters"))
    );
    let files = json!({"bundle": 1, "document": 1, "photo": 1});
    assert_eq!(bundle["counts"]["files"], files);
    assert_eq!(bundle["counts"]["bytes"], 16);
    assert_eq!(bundle["counts"]["problems"], json!({"damaged": 1}));
    let id = bundle["id"].as_str().unwrap();
    assert_eq!(programs.bundles(&["show", id]).1, added);
    let (_, page) = programs.bundles(&["files", id, "--limit", "1"]);
    assert_eq!(page["entries"][0]["path"], "canary-one.txt");
    let next = page["next"].to_string();
    let (_, page) = programs.bundles(&["files", id, "--after", &next]);
    assert_eq!(page["entries"][0]["path"], "canary-two.jpg");
    assert_eq!(page["entries"][1]["problem"], "damaged");
    assert_eq!(page["next"], Value::Null);
    let again = json!({"error": {"code": "already_listed"}});
    assert_eq!(programs.bundles(&["resume", id]), (Some(1), again));

    // It's only searched once it's saved.
    let (code, hits) = programs.bundles(&["find", "canary"]);
    assert_eq!((code, &hits["hits"]), (Some(0), &json!([])));
    assert_eq!(hits["waiting"], 1);
    let (code, copies) = programs.bundles(&["copies"]);
    assert_eq!((code, &copies["pairs"]), (Some(0), &json!([])));
    let no_such = json!({"error": {"code": "no_such_bundle"}});
    assert_eq!(programs.bundles(&["copies", id]), (Some(1), no_such));

    // What's in a bundle is only ever in the bundle.
    for (path, contents) in everything_in(&programs.journal()) {
        if !path.starts_with(programs.journal().join("bundles/.workspace").join(id)) {
            let text = String::from_utf8_lossy(&contents);
            assert!(!text.contains("canary"), "{}", path.display());
        }
    }
    assert_eq!(
        programs.bundles(&["stop", id]),
        (Some(0), json!({"stopped": id}))
    );
    assert_eq!(programs.bundles(&["list"]).1, json!({"bundles": []}));
    let gone = json!({"error": {"code": "no_such_bundle"}});
    assert_eq!(programs.bundles(&["show", id]), (Some(1), gone));
    assert_eq!((everything_in(&source), dates()), before);
}

/// A saved bundle as the journal keeps it, with two files.
fn put_a_bundle(journal: &Path) -> &'static str {
    use sha2::{Digest, Sha256};

    let id = "0123456789abcdef0123456789abcdef";
    let batch = journal.join("bundles").join(id).join("batches/1");
    fs::create_dir_all(&batch).unwrap();
    let added = "2026-01-01T00:00:00Z";
    let about = json!({
        "version": 1, "id": id, "name": "canaryname", "added": added, "left_out_journal": false,
        "as_is": [],
    });
    fs::write(batch.join("../../bundle.json"), about.to_string()).unwrap();
    let mut record = json!({
        "version": 1, "number": 1, "saved": added, "files": 2, "bytes": 2, "changed": 0,
        "not_saved": 0, "counts": {"bytes": 2, "entries": 2, "files": {}, "problems": {}},
        "nothing": {}, "shown": [], "lists": [],
    });
    let file = |id: u64, path: &str| {
        let sha256 = "0".repeat(64);
        json!({"id": id, "path": path, "what": "file", "size": 1, "kind": "document", "sha256": sha256})
    };
    let lines = |lines: [Value; 2]| lines.map(|line| format!("{line}\n")).concat();
    let contents = lines([file(0, "canaryfile.md"), file(1, "chronicle/canary.md")]);
    let words = "canaryword in the bundle";
    let insides = lines([
        json!({"id": 0, "text": words}),
        json!({"id": 1, "text": words}),
    ]);
    for (name, bytes) in [
        ("contents", contents),
        ("insides", insides),
        ("previews", String::new()),
        ("pieces", String::new()),
    ] {
        let sha256 = Sha256::digest(&bytes);
        let sha256: String = sha256.iter().map(|byte| format!("{byte:02x}")).collect();
        record[name] = json!({"length": bytes.len(), "sha256": sha256});
        fs::write(batch.join(name), bytes).unwrap();
    }
    fs::write(batch.join("batch.json"), record.to_string()).unwrap();
    id
}

/// Whatever is in a bundle, the journal's own index and answers are the ones
/// of a journal that has no bundles.
#[test]
fn the_journals_own_search_knows_nothing_of_it() {
    let answers = [false, true].map(|with| {
        let programs = Programs::new();
        programs.set(r#"{"bundles":{"released":true}}"#);
        let journal = programs.journal();
        let day = journal.join("chronicle/20240101/default/123456_300/talents");
        fs::create_dir_all(&day).unwrap();
        fs::write(
            day.join("audio.md"),
            "# A walk\n\nWe saw a plainword there.\n",
        )
        .unwrap();
        if with {
            let id = put_a_bundle(&journal);
            let (code, found) = programs.bundles(&["find", "canaryword"]);
            assert_eq!(
                (code, &found["bundles"]),
                (Some(0), &json!([{"bundle": id, "files": 2}]))
            );
            assert_eq!(
                programs.bundles(&["find", "plainword"]).1["hits"],
                json!([])
            );
        }
        let ask = |args: &[&str]| {
            let output = programs.run("solstone-core", &[&["indexer"], args].concat());
            assert_eq!(output.status.code(), Some(0), "{output:?}");
            serde_json::from_slice::<Value>(&output.stdout).unwrap()
        };
        let scanned = ask(&["--rescan-full", "--json"]);
        assert_eq!(scanned["indexed"], 1);
        let own = ask(&["search", "plainword", "--json"]);
        assert!(own.to_string().contains("plainword"));
        let words = ["canaryword", "canaryname", "canaryfile"];
        let others = words.map(|word| ask(&["search", word, "--json"]));
        for (word, other) in words.iter().zip(&others) {
            assert_eq!(
                other["results"].as_array().map(Vec::len),
                Some(0),
                "{word} {other}"
            );
        }
        // And nothing of it is in the journal's own index.
        let index = rusqlite::Connection::open(journal.join("indexer/journal.sqlite")).unwrap();
        let tables = "SELECT name FROM sqlite_schema WHERE type = 'table' ORDER BY name";
        let mut tables = index.prepare(tables).unwrap();
        let tables = tables.query_map([], |row| row.get::<_, String>(0)).unwrap();
        let rows = |table: String| {
            let count = format!("SELECT count(*) FROM \"{table}\"");
            let count = index.query_row(&count, [], |row| row.get::<_, i64>(0));
            (table, count.unwrap())
        };
        let rows: Vec<_> = tables.map(|table| rows(table.unwrap())).collect();
        (scanned, own, others, rows)
    });
    assert_eq!(answers[0], answers[1]);
}

/// A real second drive isn't there in a test. That one on the journal's own
/// disk is refused is all that can be seen here.
#[test]
fn a_folder_on_the_journals_disk_is_no_drive() {
    let programs = Programs::new();
    programs.set(r#"{"bundles":{"released":true}}"#);
    let folder = programs.folder.path().join("canary-drive");
    fs::create_dir(&folder).unwrap();
    let before = everything_in(&programs.journal());
    let (code, answer) = programs.bundles(&["place", "add", folder.to_str().unwrap()]);
    let answer = answer["error"]["code"].as_str().unwrap();
    assert_eq!(code, Some(1));
    // Some build hosts' disks can't be told apart, and that's a no as well.
    assert!(matches!(
        answer,
        "place_on_journal_disk" | "place_disk_unknown"
    ));
    assert!(everything_in(&folder).is_empty());
    assert_eq!(
        programs.bundles(&["place", "list"]).1,
        json!({"places": []})
    );
    assert_eq!(programs.bundles(&["saved"]).1, json!({"saved": []}));
    let nowhere = programs.bundles(&["check", "canary"]);
    assert_eq!(nowhere.1, json!({"error": {"code": "no_such_place"}}));
    let recover = programs.bundles(&["recover", folder.to_str().unwrap(), "--to", "canary"]);
    assert_eq!(recover.1, json!({"error": {"code": "wrong_recovery_key"}}));
    let mut after = everything_in(&programs.journal());
    // Only the folder with the lease is new.
    let new = programs.journal().join("bundles");
    after.retain(|path, _| *path != new && !path.starts_with(new.join(".workspace")));
    assert_eq!(after, before);
}

/// Ctrl-C, and what a service manager sends.
#[test]
fn a_signal_stops_it_where_it_can_carry_on() {
    let programs = Programs::new();
    programs.set(r#"{"bundles":{"released":true}}"#);
    let source = programs.folder.path().join("big");
    fs::create_dir(&source).unwrap();
    // Nothing but a hole, and it still takes a while to read.
    fs::write(source.join("1.txt"), "one").unwrap();
    let big = fs::File::create(source.join("2.bin")).unwrap();
    big.set_len(64 << 30).unwrap();
    let path = source.to_str().unwrap();
    let mut id: Option<String> = None;
    for signal in [Signal::SIGINT, Signal::SIGTERM] {
        let args = match &id {
            None => vec!["__bundles", "add", path],
            Some(id) => vec!["__bundles", "resume", id.as_str()],
        };
        let mut command = programs.command("solstone-core-journal", &args);
        let process = command.stdout(Stdio::piped()).spawn().unwrap();
        let pid = Pid::from_raw(process.id().try_into().unwrap());
        let reading = || {
            let bundles = programs.bundles(&["list"]).1;
            bundles["bundles"][0]["reading"] == json!(true)
        };
        let began = Instant::now();
        while !reading() {
            assert!(began.elapsed() < Duration::from_secs(60), "it never began");
            std::thread::sleep(Duration::from_millis(5));
        }
        kill(pid, signal).unwrap();
        let output = process.wait_with_output().unwrap();
        assert_eq!(output.status.code(), Some(0), "{signal}");
        let answer: Value = serde_json::from_slice(&output.stdout).unwrap();
        let bundle = &answer["bundle"];
        assert_eq!(
            (&bundle["state"], &bundle["reason"]),
            (&json!("paused"), &json!("stopped"))
        );
        assert_eq!(bundle["reading"], false);
        id = bundle["id"].as_str().map(str::to_owned);
    }
}

/// What nobody waits for goes on where it was, whether it was asked to end or
/// killed, and it says nothing to whoever started it.
#[test]
fn the_background_work_goes_on_after_any_end() {
    let programs = Programs::new();
    programs.set(r#"{"bundles":{"released":true}}"#);
    let source = programs.folder.path().join("canary-big");
    fs::create_dir(&source).unwrap();
    fs::write(source.join("canary-wrong.zip"), "PK\x03\x04canary").unwrap();
    // Nothing but a hole, and it still takes a while to read.
    let big = fs::File::create(source.join("canary.bin")).unwrap();
    big.set_len(64 << 30).unwrap();
    let id = "0123456789abcdef0123456789abcdef";
    let asks = programs.journal().join("bundles/.workspace/asks");
    fs::create_dir_all(&asks).unwrap();
    let ask = json!({"ask": "take_on", "id": id, "paths": [source]});
    let file = asks.join(format!("{:020}-{id}.json", 1));
    fs::write(&file, ask.to_string()).unwrap();

    let shown = || programs.bundles(&["list"]).1["bundles"][0].clone();
    for signal in [Signal::SIGTERM, Signal::SIGKILL, Signal::SIGINT] {
        let mut command = programs.command("solstone-core-journal", &["__bundles", "work"]);
        let (out, err) = (Stdio::piped(), Stdio::piped());
        let process = command.stdout(out).stderr(err).spawn().unwrap();
        let pid = Pid::from_raw(process.id().try_into().unwrap());
        let began = Instant::now();
        while shown()["reading"] != json!(true) {
            assert!(began.elapsed() < Duration::from_secs(60), "it never began");
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(!file.exists());
        // Another one has nothing to do.
        let other = programs.run("solstone-core", &["__bundles", "work"]);
        assert_eq!(other.status.code(), Some(0));
        let ends = Instant::now();
        kill(pid, signal).unwrap();
        let output = process.wait_with_output().unwrap();
        assert!(ends.elapsed() < Duration::from_secs(8), "{signal}");
        let code = (signal != Signal::SIGKILL).then_some(0);
        assert_eq!(output.status.code(), code, "{signal}");
        assert!(output.stdout.is_empty() && output.stderr.is_empty());
        assert_eq!(shown()["id"], json!(id));
    }
    // A smaller one, and then there's nothing more to do.
    big.set_len(1 << 20).unwrap();
    let ask = json!({"ask": "go_on", "bundle": id});
    fs::write(&file, ask.to_string()).unwrap();
    let done = programs.run("solstone-core-journal", &["__bundles", "work"]);
    assert_eq!(done.status.code(), Some(0));
    assert!(done.stdout.is_empty() && done.stderr.is_empty());
    assert!(!file.exists());
    for (path, contents) in everything_in(&programs.journal().join("bundles/.workspace")) {
        let is_record = path
            .extension()
            .is_some_and(|extension| extension == "json");
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        assert!(!name.contains("canary"), "{name}");
        // Only a bundle's own records have names in them.
        if is_record && !path.to_string_lossy().contains(id) {
            assert!(
                !String::from_utf8_lossy(&contents).contains("canary"),
                "{name}"
            );
        }
    }
}

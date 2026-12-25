// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::{CliRun, RegistryDispatch, RegistrySource, run_bound};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    path::{Path, PathBuf},
};

const FIRST: &str = "20261203_010000";
const SECOND: &str = "20261203_020000";
fn dispatch(media: &Path, id: &str, choices: &[(&str, &str)], dry_run: bool) -> RegistryDispatch {
    RegistryDispatch {
        media: media.into(),
        source: RegistrySource::Whatsapp,
        timestamp: id.into(),
        dry_run,
        json: true,
        force: false,
        owner_timestamp: None,
        fallback_timestamp: None,
        facet: Default::default(),
        listed_moves_shown: None,
        bulk_selection: selection(choices),
    }
}

fn run(journal: &Path, media: &Path, id: &str, choices: &[(&str, &str)], dry_run: bool) -> CliRun {
    run_bound(dispatch(media, id, choices, dry_run), journal).0
}

fn selection(choices: &[(&str, &str)]) -> BTreeMap<String, String> {
    choices
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect()
}

type Run = fn(&Path, &Path, &str, &[(&str, &str)], bool) -> CliRun;

fn review(journal: &Path, media: &Path, id: &str, choices: &[(&str, &str)]) -> Value {
    review_with(run, journal, media, id, choices)
}

fn review_with(
    run: Run,
    journal: &Path,
    media: &Path,
    id: &str,
    choices: &[(&str, &str)],
) -> Value {
    let result = run(journal, media, id, choices, true);
    assert_eq!(result.exit_code, 0, "{}", result.stderr);
    serde_json::from_str(&result.stdout).unwrap()
}

fn bring_in_export_with(
    run: Run,
    journal: &Path,
    id: &str,
    choices: &[(&str, &str)],
    make: impl Fn(&Path),
) -> Value {
    let dir = journal.join("imports").join(id);
    fs::create_dir_all(&dir).unwrap();
    let file = dir.join("whatsapp.zip");
    make(&file);
    let mut meta = json!({"source_type": "whatsapp", "source_hint": "whatsapp", "timestamp": id,
        "file_path": file, "source_hash": solstone_core_import::hash_source(&file).unwrap().as_str(),
        "confirmation_required": true, "bulk_selection": selection(choices)});
    let fields = meta.as_object_mut().unwrap();
    solstone_core_import::originals::record_staged_upload(fields, &file);
    let write = |meta: &Value| {
        fs::write(dir.join("import.json"), serde_json::to_vec(meta).unwrap()).unwrap();
    };
    write(&meta);
    let snapshot = solstone_core_import::snapshot::create(journal, id, &file).unwrap();
    let media = dir.join(&snapshot.relative);
    let size = review_with(run, journal, &media, id, choices);
    meta["preview"] = json!({"size": size, "source": file, "relative": snapshot.relative,
        "digest": snapshot.digest, "token": "reviewed"});
    write(&meta);
    let saved = run(journal, &media, id, choices, false);
    assert_eq!(saved.exit_code, 0, "{}\n{size}", saved.stderr);
    // Another ZIP can only be added before the import runs.
    assert!(!saved.stdout.contains("another ZIP"), "{}", saved.stdout);
    assert!(!file.exists(), "the uploaded export is still on disk");
    assert!(!media.exists(), "the reviewed copy is still on disk");
    size
}

fn segments(journal: &Path, stream: &str) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for day in fs::read_dir(journal.join("chronicle")).unwrap().flatten() {
        if let Ok(rows) = fs::read_dir(day.path().join(stream)) {
            found.extend(rows.flatten().map(|row| row.path()).filter(|p| p.is_dir()));
        }
    }
    found.sort();
    found
}

const PHOTO: &[u8] = b"\xff\xd8\xffan image";
const EARLY: &str =
    "18/03/22, 10:00 - Mira: first\n18/03/22, 10:00 - Kay: echo\n18/03/22, 10:00 - Kay: echo\n";

fn make(path: &Path, rows: &str) {
    let mut z = zip::ZipWriter::new(fs::File::create(path).unwrap());
    for (name, data) in [("_chat.txt", rows.as_bytes()), ("one.jpg", PHOTO)] {
        z.start_file(name, zip::write::SimpleFileOptions::default())
            .unwrap();
        z.write_all(data).unwrap();
    }
    z.finish().unwrap();
}

fn option<'a>(asked: &'a Value, key: &str, i: usize) -> &'a str {
    asked["bulk_choices"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["key"] == key)
        .unwrap_or_else(|| panic!("{asked}"))["options"][i]["value"]
        .as_str()
        .unwrap()
}
fn rows(journal: &Path, stream: &str) -> Vec<Value> {
    let mut rows = vec![];
    for dir in segments(journal, stream) {
        let text = fs::read_to_string(dir.join("conversation_transcript.jsonl")).unwrap();
        for line in text.lines().skip(1) {
            let row: Value = serde_json::from_str(line).unwrap();
            if let Some(id) = row["attachments"][0]["attachment_id"].as_str() {
                assert_eq!(fs::read(dir.join(format!("att_{id}.jpg"))).unwrap(), PHOTO);
            }
            rows.push(row);
        }
    }
    rows
}
#[test]
fn whatsapp_review_overlap_edit_and_later_photos() {
    assert!(RegistrySource::from_name("whatsapp").is_none());
    let d = tempfile::tempdir().unwrap();
    let root = d.path();
    let probe = root.join("probe.zip");
    make(&probe, EARLY);
    let asked = review(root, &probe, FIRST, &[]);
    let choices = [("you", option(&asked, "you", 2)), ("chats", "all")];
    assert!(!root.join("chronicle").exists());
    bring_in_export_with(run, root, FIRST, &choices, |p| make(p, EARLY));
    let stream = fs::read_dir(root.join("chronicle/20220318"))
        .unwrap()
        .flatten()
        .find_map(|e| {
            let name = e.file_name().into_string().unwrap();
            name.starts_with("import.whatsapp.").then_some(name)
        })
        .unwrap();
    let initial = rows(root, &stream);
    assert_eq!(initial.len(), 3);
    assert_eq!(initial[0]["is_owner"], true);
    assert_ne!(initial[1]["is_owner"], true);
    let later = format!(
        "{EARLY}18/03/22, 10:00 - Kay: echo\n18/03/22, 10:00 - Mira: changed\n18/03/22, 10:00 - Mira: one.jpg (file attached)\n"
    );
    make(&probe, &later);
    let asked = review(root, &probe, SECOND, &choices);
    let same = [choices[0], choices[1], ("chat", option(&asked, "chat", 2))];
    bring_in_export_with(run, root, SECOND, &same, |p| make(p, &later));
    let all = rows(root, &stream);
    assert_eq!(all.len(), 6, "{all:?}");
    for (body, n) in [("echo", 3), ("first", 1), ("changed", 1)] {
        assert_eq!(all.iter().filter(|r| r["text"] == body).count(), n);
    }
    assert_eq!(
        all.iter()
            .filter(|r| r["attachments"][0].is_object())
            .count(),
        1
    );
    let third = "20261203_030000";
    let replay = review(root, &probe, third, &same);
    assert_eq!(replay["entries"], 0, "{replay}");
    let other = [choices[0], choices[1], ("chat", "new")];
    assert_eq!(review(root, &probe, third, &other)["entries"], 6);
    fs::remove_dir_all(&segments(root, &stream)[0]).unwrap();
    assert_eq!(review(root, &probe, third, &same)["entries"], 3);
    bring_in_export_with(run, root, third, &same, |p| make(p, &later));
    make(&probe, &format!("{later}18/03/22, 10:00 - Kay: echo\n"));
    let fourth = "20261203_040000";
    assert_eq!(review(root, &probe, fourth, &same)["entries"], 1);
    bring_in_export_with(run, root, fourth, &other, |p| make(p, EARLY));
    let asked = review(root, &probe, "20261203_050000", &choices);
    let chat = asked["bulk_choices"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["key"] == "chat")
        .unwrap();
    assert_ne!(chat["options"][2]["label"], chat["options"][3]["label"]);
}

#[test]
fn whatsapp_a_wider_range_and_overflow_retry_only_bring_in_what_is_left() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path();
    let probe = root.join("probe.zip");
    let today = jiff::Timestamp::now()
        .to_zoned_datetime(jiff::tz::TimeZone::UTC)
        .date();
    let recent = today.checked_sub(jiff::Span::new().days(7)).unwrap();
    let picture = format!("{recent}, 10:02 - Mira: one.jpg (file attached)\n");
    let text = format!("{EARLY}{}", picture.repeat(21));
    make(&probe, &text);
    let asked = review(root, &probe, FIRST, &[]);
    let choices = [("you", option(&asked, "you", 2)), ("chats", "1")];
    let initial = bring_in_export_with(run, root, FIRST, &choices, |p| make(p, &text));
    assert_eq!(initial["entries"], 20, "{initial}");
    let asked = review(root, &probe, SECOND, &choices);
    let same = [
        choices[0],
        ("chats", "all"),
        ("chat", option(&asked, "chat", 2)),
    ];
    let next = bring_in_export_with(run, root, SECOND, &same, |p| make(p, &text));
    assert_eq!(next["entries"], 4, "{next}");
    let replay = review(root, &probe, "20261203_030000", &same);
    assert_eq!(replay["entries"], 0, "{replay}");
}

#[test]
fn whatsapp_a_trimmed_group_update_keeps_its_other_writers() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path();
    let probe = root.join("probe.zip");
    let group = format!("{EARLY}18/03/22, 10:03 - Lee: dinner\n");
    make(&probe, &group);
    let asked = review(root, &probe, FIRST, &[]);
    let choices = [("you", option(&asked, "you", 3)), ("chats", "all")];
    bring_in_export_with(run, root, FIRST, &choices, |p| make(p, &group));
    let update = "18/03/22, 10:30 - Kay: lunch\n18/03/22, 11:02 - Mira: fine";
    make(&probe, update);
    let asked = review(root, &probe, SECOND, &choices);
    let chat = option(&asked, "chat", 2);
    let same = [choices[0], choices[1], ("chat", chat)];
    bring_in_export_with(run, root, SECOND, &same, |p| make(p, update));
    let dirs = segments(root, &format!("import.whatsapp.{chat}"));
    assert_eq!(dirs.len(), 3);
    let text =
        fs::read_to_string(dirs.last().unwrap().join("conversation_transcript.jsonl")).unwrap();
    let header: Value = serde_json::from_str(text.lines().next().unwrap()).unwrap();
    assert_eq!(header["people"], json!(["Kay", "Lee"]));
}

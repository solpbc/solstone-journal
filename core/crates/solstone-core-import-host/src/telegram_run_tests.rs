// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::{CliRun, RegistryDispatch, RegistrySource, run_bound};
use serde_json::{Value, json};
use solstone_core_import::{hash_source, originals, snapshot};
use std::{fs, io::Write, path::Path};

const FIRST: &str = "20261203_010000";
const SECOND: &str = "20261203_020000";

fn run(journal: &Path, media: &Path, id: &str, dry_run: bool, choices: &[(&str, &str)]) -> CliRun {
    run_bound(
        RegistryDispatch {
            media: media.into(),
            source: RegistrySource::Telegram,
            timestamp: id.into(),
            dry_run,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: Default::default(),
            listed_moves_shown: None,
            bulk_selection: choices
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
        },
        journal,
    )
    .0
}

fn preview(journal: &Path, media: &Path, id: &str, choices: &[(&str, &str)]) -> Value {
    let cli = run(journal, media, id, true, choices);
    assert_eq!(cli.exit_code, 0, "{}", cli.stderr);
    serde_json::from_str(&cli.stdout).unwrap()
}

fn archive(path: &Path, data: &Value) {
    let mut zip = zip::ZipWriter::new(fs::File::create(path).unwrap());
    let opts =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    zip.start_file("DataExport/result.json", opts).unwrap();
    zip.write_all(&serde_json::to_vec(data).unwrap()).unwrap();
    zip.start_file("DataExport/chats/chat_01/photos/a.jpg", opts)
        .unwrap();
    zip.write_all(b"\xff\xd8\xff\xe0picture").unwrap();
    zip.finish().unwrap();
}

fn commit(journal: &Path, file: &Path, id: &str, choices: &[(&str, &str)]) -> Value {
    let dir = journal.join("imports").join(id);
    fs::create_dir_all(&dir).unwrap();
    let upload = dir.join(file.file_name().unwrap());
    fs::copy(file, &upload).unwrap();
    let mut meta = json!({"source_type":"telegram","source_hint":"telegram","timestamp":id,"file_path":upload,
        "source_hash":hash_source(&upload).unwrap().as_str(),"confirmation_required":true,
        "bulk_selection":choices.iter().copied().collect::<std::collections::BTreeMap<_,_>>()});
    originals::record_staged_upload(meta.as_object_mut().unwrap(), &upload);
    let write = |v: &Value| fs::write(dir.join("import.json"), v.to_string()).unwrap();
    write(&meta);
    let snapshot = snapshot::create(journal, id, &upload).unwrap();
    let media = dir.join(&snapshot.relative);
    let size = preview(journal, &media, id, choices);
    assert_eq!(size["ready"], true, "{size}");
    meta["preview"] = json!({"size":size,"source":upload,"relative":snapshot.relative,"digest":snapshot.digest,"token":"reviewed"});
    write(&meta);
    let mut changed = vec![("chats", "none")];
    if choices.contains(&("pictures", "yes")) {
        let without = [("chats", "all"), ("pictures", "no")];
        let alternate = preview(journal, &media, id, &without);
        if alternate["ready"] == true {
            assert_ne!(alternate["plan_digest"], size["plan_digest"]);
            changed = without.to_vec();
        }
    }
    let before = rows(journal);
    let stale = run(journal, &media, id, false, &changed);
    assert_eq!(rows(journal), before);
    assert_ne!(stale.exit_code, 0);
    assert!(!dir.join("takeout-telegram.json").exists());
    let saved = run(journal, &media, id, false, choices);
    assert_eq!(saved.exit_code, 0, "{}", saved.stderr);
    assert!(!media.exists() && !upload.exists());
    assert!(file.is_file());
    size
}

fn row(id: i64, sender: &str, words: &str) -> Value {
    json!({"type":"message","id":id,"date_unixtime":"1704067201","from":"Sam","from_id":sender,"text":words})
}

fn chat(messages: Vec<Value>) -> Value {
    json!({"name":"Bayside","type":"private_supergroup","id":5555555555_i64,"messages":messages})
}

fn full(chats: Vec<Value>) -> Value {
    json!({"personal_information":{"user_id":7},"chats":{"list":chats}})
}

fn rows(journal: &Path) -> Vec<Value> {
    let mut rows = Vec::new();
    if !journal.join("chronicle").exists() {
        return rows;
    }
    for day in fs::read_dir(journal.join("chronicle")).unwrap().flatten() {
        if !day.file_type().unwrap().is_dir() {
            continue;
        }
        for stream in fs::read_dir(day.path()).unwrap().flatten() {
            if !stream
                .file_name()
                .to_string_lossy()
                .starts_with("import.telegram.")
            {
                continue;
            }
            for segment in fs::read_dir(stream.path()).unwrap().flatten() {
                let file = segment.path().join("conversation_transcript.jsonl");
                if !file.exists() {
                    continue;
                }
                let transcript = fs::read_to_string(file).unwrap();
                let mut lines = transcript.lines();
                let header: Value = serde_json::from_str(lines.next().unwrap()).unwrap();
                // These are all groups, even when just one other sender is visible.
                assert_ne!(header["others"], 1);
                for line in lines {
                    let row: Value = serde_json::from_str(line).unwrap();
                    if let Some(id) = row["attachments"][0]["attachment_id"].as_str() {
                        assert!(
                            segment
                                .path()
                                .join("items")
                                .join(id)
                                .join("input.json")
                                .is_file()
                        );
                    }
                    rows.push(row);
                }
            }
        }
    }
    rows
}

#[test]
fn telegram_single_then_account_keeps_edits_repeats_and_late_pictures() {
    let root = tempfile::tempdir().unwrap();
    let j = root.path();
    let single = j.join("result.json");
    let mut first = row(1, "user7", "");
    first["text"] = json!(["Meet ",{"type":"bold","text":"here"}]);
    first["photo"] = json!("photos/a.jpg");
    let same = row(2, "user8", "hello");
    fs::write(&single, chat(vec![first.clone(), same.clone()]).to_string()).unwrap();
    assert_eq!(RegistrySource::from_name("telegram"), None);
    assert!(
        !solstone_core_import_sources::registry::claims(RegistrySource::Telegram, &single).unwrap()
    );
    let ask = preview(j, &single, FIRST, &[("chats", "all")]);
    assert_eq!(ask["ready"], false);
    let who = ask["bulk_choices"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["key"] == "you")
        .unwrap();
    let options = who["options"].as_array().unwrap();
    assert_eq!(options.len(), 3);
    assert_ne!(options[1]["value"], options[2]["value"]);
    let me = options[1]["value"].as_str().unwrap();
    let single_review = commit(j, &single, FIRST, &[("chats", "all"), ("you", me)]);
    assert_eq!(single_review["entries"], 2);
    let lines = single_review["review_lines"].as_array().unwrap();
    let detail = |id| json!(solstone_core_cli_copy::strings(id, [("value", "1")]));
    assert!(lines.contains(&detail("journal.cli.importer.facebook.picturesmissing")));
    assert!(!lines.contains(&detail("journal.cli.importer.telegram.omitted")));
    assert!(lines.contains(&json!(solstone_core_cli_copy::text(
        "journal.cli.importer.telegram.loose"
    ))));
    let mut second = row(3, "user8", "hello");
    let photo = "chats/chat_01/photos/a.jpg";
    second["photo"] = json!(photo);
    second["from"] = json!("You");
    first["photo"] = json!(photo);
    let mut picture = row(4, "user7", "");
    picture["photo"] = json!(photo);
    let mut only = chat(vec![picture]);
    only["id"] = json!(9);
    let mut ignored = chat(vec![
        row(5, "channel7", "unrelated"),
        json!({"id":6,"type":"service","from_id":"user7"}),
    ]);
    ignored["id"] = json!(10);
    let zip = j.join("folder.zip");
    archive(
        &zip,
        &full(vec![
            chat(vec![first, same, second, row(1, "user7", "Meet there")]),
            only,
            ignored,
        ]),
    );
    let choices = [("chats", "all"), ("pictures", "yes")];
    let without = preview(j, &zip, SECOND, &[("chats", "all")]);
    assert_eq!(without["entries"], 2);
    assert_eq!(without["ready"], true);
    assert_eq!(commit(j, &zip, SECOND, &choices)["entries"], 4);
    let saved = rows(j);
    assert_eq!(saved.len(), 6);
    for (text, count) in [
        ("Meet here", 1),
        ("Meet there", 1),
        ("hello", 2),
        ("unrelated", 0),
    ] {
        assert_eq!(saved.iter().filter(|m| m["text"] == text).count(), count);
    }
    assert_eq!(
        saved.iter().filter(|m| m["attachments"].is_array()).count(),
        3
    );
    for m in &saved {
        assert_eq!(m["is_owner"], m["text"] != "hello");
        assert_eq!(m["speaker"] == "You", m["is_owner"] == true);
        assert_eq!(m["sent_at"], "2024-01-01T00:00:01Z");
    }
    assert_eq!(
        preview(j, &zip, "20261203_030000", &choices)["nothing_new"],
        true
    );
    assert_eq!(
        preview(
            j,
            &single,
            "20261203_040000",
            &[("chats", "all"), ("you", me)]
        )["nothing_new"],
        true
    );
}

#[test]
fn telegram_picture_limit_leaves_only_the_unplaced_picture_for_retry() {
    let root = tempfile::tempdir().unwrap();
    let j = root.path();
    let zip = j.join("photos.zip");
    let messages = (1..=21)
        .map(|id| {
            let mut m = row(id, "user7", "caption");
            m["photo"] = json!("chats/chat_01/photos/a.jpg");
            m
        })
        .collect();
    archive(&zip, &full(vec![chat(messages)]));
    let choices = [("chats", "all"), ("pictures", "yes")];
    commit(j, &zip, FIRST, &choices);
    let saved = rows(j);
    assert_eq!(saved.len(), 21);
    assert_eq!(
        saved.iter().filter(|m| m["attachments"].is_array()).count(),
        20
    );
    assert_eq!(commit(j, &zip, SECOND, &choices)["entries"], 1);
    assert_eq!(
        rows(j).iter().filter(|m| m["text"] == "caption").count(),
        21
    );
    assert_eq!(
        preview(j, &zip, "20261203_030000", &choices)["nothing_new"],
        true
    );
}

#[test]
fn telegram_later_slice_needs_live_participation() {
    use solstone_core_indexer_store::retention::RetentionIndex;
    use solstone_core_removals::{Action, Page, Surface};
    use solstone_core_retention::made_from::NothingMade;
    let root = tempfile::tempdir().unwrap();
    let j = root.path();
    let input = j.join("result.json");
    let later = j.join("later.json");
    fs::write(
        &input,
        full(vec![chat(vec![row(1, "user7", "original")])]).to_string(),
    )
    .unwrap();
    let slice = json!({"personal_information":{"user_id":7},
        "left_chats":{"list":[chat(vec![row(2,"user8","answer")])]}});
    fs::write(&later, slice.to_string()).unwrap();
    let choices = [("chats", "all")];
    assert_eq!(preview(j, &later, SECOND, &choices)["entries"], 0);
    commit(j, &input, FIRST, &choices);
    assert_eq!(preview(j, &later, SECOND, &choices)["entries"], 1);
    solstone_core_import::import_trash::Imports::new(&RetentionIndex::new(j), &NothingMade)
        .trash(
            j,
            FIRST,
            Action::ImportDelete,
            Surface::Web { page: Page::Import },
        )
        .unwrap();
    assert_eq!(preview(j, &later, SECOND, &choices)["entries"], 0);
    assert_eq!(preview(j, &input, SECOND, &choices)["entries"], 1);
}

#[test]
fn telegram_bad_picture_keeps_caption_and_retries_the_picture_only() {
    let root = tempfile::tempdir().unwrap();
    let j = root.path();
    let zip = j.join("photos.zip");
    let mut m = row(8, "user7", "caption");
    m["photo"] = json!("chats/chat_01/photos/a.jpg");
    let data = full(vec![chat(vec![m])]);
    archive(&zip, &data);
    let good = fs::read(&zip).unwrap();
    let mut bad = good.clone();
    let at = bad.windows(7).position(|s| s == b"picture").unwrap();
    bad[at] = b'P';
    fs::write(&zip, bad).unwrap();
    let choices = [("chats", "all"), ("pictures", "yes")];
    commit(j, &zip, FIRST, &choices);
    assert!(rows(j)[0]["attachments"].is_null());
    fs::write(&zip, good).unwrap();
    commit(j, &zip, SECOND, &choices);
    let saved = rows(j);
    assert_eq!(
        saved.iter().filter(|m| m["attachments"].is_array()).count(),
        1
    );
    assert_eq!(saved.iter().filter(|m| m["text"] == "caption").count(), 1);
}

#[test]
fn telegram_refuses_html_unsafe_archives_and_ambiguous_roots() {
    let root = tempfile::tempdir().unwrap();
    let j = root.path();
    let file = j.join("export.zip");
    let choices = [("chats", "all")];
    fs::write(&file, "<html>messages</html>").unwrap();
    assert_ne!(run(j, &file, FIRST, true, &choices).exit_code, 0);
    for other in ["../a.jpg", "other/result.json"] {
        let mut zip = zip::ZipWriter::new(fs::File::create(&file).unwrap());
        for name in ["result.json", other] {
            zip.start_file(name, zip::write::SimpleFileOptions::default())
                .unwrap();
            zip.write_all(
                full(vec![chat(vec![row(1, "user7", "hello")])])
                    .to_string()
                    .as_bytes(),
            )
            .unwrap();
        }
        zip.finish().unwrap();
        assert_ne!(run(j, &file, FIRST, true, &choices).exit_code, 0);
    }
    assert!(!j.join("chronicle").exists());
}

#[test]
fn telegram_a_missing_segment_neither_blocks_retry_nor_establishes_participation() {
    let root = tempfile::tempdir().unwrap();
    let j = root.path();
    let input = j.join("result.json");
    let mut sibling = chat(vec![row(1, "user7", "survives")]);
    sibling["id"] = json!(99);
    let removed = chat(vec![row(1, "user7", "restore")]);
    fs::write(&input, full(vec![removed, sibling]).to_string()).unwrap();
    let choices = [("chats", "all")];
    commit(j, &input, FIRST, &choices);
    let receipt: Vec<Value> = serde_json::from_slice(
        &fs::read(j.join("imports").join(FIRST).join("takeout-telegram.json")).unwrap(),
    )
    .unwrap();
    for record in receipt {
        let folder = j
            .join("chronicle")
            .join(record["day"].as_str().unwrap())
            .join(format!(
                "import.telegram.{}",
                &record["chat"].as_str().unwrap()[..12]
            ))
            .join(record["segment"].as_str().unwrap());
        let file = folder.join("conversation_transcript.jsonl");
        if fs::read_to_string(&file).unwrap().contains("restore") {
            fs::remove_file(file).unwrap();
            fs::write(folder.join("tombstone.json"), "{}").unwrap();
        }
    }
    assert_eq!(rows(j).len(), 1);
    let later = j.join("later.json");
    fs::write(
        &later,
        full(vec![chat(vec![row(2, "user8", "reply")])]).to_string(),
    )
    .unwrap();
    assert_eq!(preview(j, &later, SECOND, &choices)["entries"], 0);
    assert_eq!(commit(j, &input, SECOND, &choices)["entries"], 1);
    assert_eq!(rows(j).len(), 2);
}

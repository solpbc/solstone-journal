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
const T: i64 = 1_500_000_000;

/// Two posts in one second, one an hour on, two events at one start, a reaction
/// and a sign-in cookie.
fn export(path: &Path, extra: Option<&str>) {
    let mut posts = vec![
        json!({"timestamp": T, "data": [{"post": "We took the ferry."}]}),
        json!({"timestamp": T, "data": [{"post": "The sea was calm."}]}),
        json!({"timestamp": T + 3600, "data": [{"post": "Home again."}]}),
    ];
    if let Some(words) = extra {
        posts.push(json!({"timestamp": T + 7200, "data": [{"post": words}]}));
    }
    let start = T + 86_400;
    let files = [
        (
            "your_facebook_activity/posts/your_posts__check_ins__photos_and_videos_1.json",
            json!(posts),
        ),
        (
            "your_facebook_activity/events/your_event_responses.json",
            json!({"event_responses_v2": {"events_joined": [
                {"name": "Harbour walk", "start_timestamp": start, "end_timestamp": start + 3600},
                {"name": "Book club", "start_timestamp": start, "end_timestamp": 0},
            ]}}),
        ),
        (
            "your_facebook_activity/comments_and_reactions/likes_and_reactions_1.json",
            json!([{"timestamp": T + 60, "title": "Ada Example liked a post.",
                "data": [{"reaction": {"reaction": "LIKE", "actor": "Ada Example"}}]}]),
        ),
        (
            "security_and_login_information/browser_cookies.json",
            json!("sign-in-cookie"),
        ),
    ];
    let mut zip = zip::ZipWriter::new(fs::File::create(path).unwrap());
    for (name, value) in files {
        zip.start_file(name, zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.write_all(value.to_string().as_bytes()).unwrap();
    }
    zip.finish().unwrap();
}

fn run(journal: &Path, media: &Path, id: &str, choices: &[(&str, &str)], dry_run: bool) -> CliRun {
    run_bound(
        RegistryDispatch {
            media: media.into(),
            source: RegistrySource::Facebook,
            timestamp: id.into(),
            dry_run,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: Default::default(),
            listed_moves_shown: None,
            bulk_selection: selection(choices),
        },
        journal,
    )
    .0
}

fn selection(choices: &[(&str, &str)]) -> BTreeMap<String, String> {
    choices
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect()
}

fn review(journal: &Path, media: &Path, id: &str, choices: &[(&str, &str)]) -> Value {
    let result = run(journal, media, id, choices, true);
    assert_eq!(result.exit_code, 0, "{}", result.stderr);
    serde_json::from_str(&result.stdout).unwrap()
}

/// An uploaded export, reviewed and started as the Import page does it.
fn bring_in(journal: &Path, id: &str, extra: Option<&str>, choices: &[(&str, &str)]) -> Value {
    let dir = journal.join("imports").join(id);
    fs::create_dir_all(&dir).unwrap();
    let file = dir.join("facebook.zip");
    export(&file, extra);
    let mut meta = json!({"source_type": "facebook", "source_hint": "facebook", "timestamp": id,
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
    let size = review(journal, &media, id, choices);
    meta["preview"] = json!({"size": size, "source": file, "relative": snapshot.relative,
        "digest": snapshot.digest, "token": "reviewed"});
    write(&meta);
    let saved = run(journal, &media, id, choices, false);
    assert_eq!(saved.exit_code, 0, "{}", saved.stderr);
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

fn assert_nothing_holds(root: &Path, secret: &str) {
    for entry in fs::read_dir(root).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            assert_nothing_holds(&path, secret);
        } else {
            let bytes = fs::read(&path).unwrap();
            assert!(
                !String::from_utf8_lossy(&bytes).contains(secret),
                "{}",
                path.display()
            );
        }
    }
}

#[test]
fn an_export_lands_once_in_two_streams_and_its_upload_goes() {
    let tmp = tempfile::tempdir().unwrap();
    let journal = tmp.path();
    let size = bring_in(journal, FIRST, None, &[]);
    assert_eq!(size["entries"], 5, "{size}");
    let posts = segments(journal, "import.facebook");
    let events = segments(journal, "import.ics");
    assert_eq!((posts.len(), events.len()), (2, 2));
    let words: String = posts
        .iter()
        .map(|dir| fs::read_to_string(dir.join("social_transcript.md")).unwrap())
        .collect();
    for said in ["We took the ferry.", "The sea was calm.", "Home again."] {
        assert_eq!(words.matches(said).count(), 1, "{words}");
    }
    assert!(!words.contains("liked a post"), "{words}");
    assert!(posts.iter().all(|dir| dir.join("social.json").is_file()));
    assert!(
        events
            .iter()
            .all(|dir| dir.join("event_transcript.md").is_file())
    );
    let import = journal.join("imports").join(FIRST);
    assert!(import.join("takeout-facebook.json").is_file());
    assert!(import.join("takeout-ics.json").is_file());
    let finish = fs::read_to_string(import.join("finish.txt")).unwrap();
    assert!(
        finish.starts_with("posts, comments and events added: 5"),
        "{finish}"
    );
    let rows = fs::read_to_string(import.join("content_manifest.jsonl")).unwrap();
    assert!(rows.contains("import.facebook") && rows.contains("import.ics"));
    assert_nothing_holds(journal, "sign-in-cookie");

    let again = tmp.path().join("again.zip");
    export(&again, None);
    let repeat = review(journal, &again, SECOND, &[]);
    assert_eq!(repeat["entries"], 0, "{repeat}");
    assert_eq!(repeat["estimated_thoughts"], 0);
    export(&again, Some("A later post."));
    assert_eq!(review(journal, &again, SECOND, &[])["entries"], 1);
    assert_eq!(
        review(journal, &again, SECOND, &[("small", "yes")])["entries"],
        2
    );
}

#[test]
fn what_the_owner_deletes_stays_deleted_until_the_import_goes() {
    use solstone_core_import::import_trash::Imports;
    use solstone_core_removals::{Action, Page, Surface};
    use solstone_core_retention::{NoIndex, made_from::NothingMade};

    let tmp = tempfile::tempdir().unwrap();
    let journal = tmp.path();
    bring_in(journal, FIRST, None, &[]);
    let post = segments(journal, "import.facebook").remove(0);
    let event = segments(journal, "import.ics").remove(0);
    fs::remove_dir_all(&post).unwrap();
    fs::remove_dir_all(&event).unwrap();
    let again = tmp.path().join("again.zip");
    export(&again, None);
    assert_eq!(review(journal, &again, SECOND, &[])["entries"], 0);
    bring_in(journal, SECOND, Some("A later post."), &[]);
    assert!(!post.exists() && !event.exists());

    let imports = Imports::new(&NoIndex, &NothingMade);
    imports
        .trash(
            journal,
            FIRST,
            Action::ImportDelete,
            Surface::Web { page: Page::Import },
        )
        .unwrap();
    assert_eq!(
        review(journal, &again, "20261203_030000", &[])["entries"],
        5
    );
}

#[test]
fn a_calendar_import_at_the_same_second_leaves_both_events_whole() {
    let day_file = |journal: &Path| {
        let file = journal.join("work.ics");
        // The second the export's two events start.
        fs::write(&file, "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:trip\r\nDTSTART:20170715T024000Z\r\nDTEND:20170715T034000Z\r\nSUMMARY:Dentist\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n").unwrap();
        file
    };
    let calendar = |journal: &Path| {
        let file = day_file(journal);
        let (result, _) = run_bound(
            RegistryDispatch {
                media: file,
                source: RegistrySource::Ics,
                timestamp: SECOND.into(),
                dry_run: false,
                json: true,
                force: false,
                owner_timestamp: None,
                fallback_timestamp: None,
                facet: Default::default(),
                listed_moves_shown: None,
                bulk_selection: BTreeMap::new(),
            },
            journal,
        );
        assert_eq!(result.exit_code, 0, "{}", result.stderr);
    };
    for calendar_first in [true, false] {
        let tmp = tempfile::tempdir().unwrap();
        let journal = tmp.path();
        fs::create_dir_all(journal.join("imports")).unwrap();
        if calendar_first {
            calendar(journal);
        }
        bring_in(journal, FIRST, None, &[]);
        if !calendar_first {
            calendar(journal);
        }
        let texts: Vec<String> = segments(journal, "import.ics")
            .iter()
            .filter_map(|dir| fs::read_to_string(dir.join("event_transcript.md")).ok())
            .collect();
        for name in ["Harbour walk", "Book club", "Dentist"] {
            assert_eq!(
                texts.iter().filter(|text| text.contains(name)).count(),
                1,
                "{name} {calendar_first} {texts:?}"
            );
        }
    }
}

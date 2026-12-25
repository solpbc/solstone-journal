// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::{
    CliRun, IndexScan, RegistryDispatch, RegistrySource, SourceSeams, run_bound, run_with_seams,
};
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

fn dispatch(media: &Path, id: &str, choices: &[(&str, &str)], dry_run: bool) -> RegistryDispatch {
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
    }
}

/// The encrypted download is offered here, held or not.
fn run(journal: &Path, media: &Path, id: &str, choices: &[(&str, &str)], dry_run: bool) -> CliRun {
    run_bound(dispatch(media, id, choices, dry_run), journal).0
}

fn selection(choices: &[(&str, &str)]) -> BTreeMap<String, String> {
    choices
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect()
}

/// The encrypted download is offered or held as an owner finds it.
fn run_as_shipped(
    journal: &Path,
    media: &Path,
    id: &str,
    choices: &[(&str, &str)],
    dry_run: bool,
) -> CliRun {
    let seams = SourceSeams {
        pdf: &solstone_core_import_sources::NullPdfWorker,
        model: &solstone_core_import_sources::NullDocumentModelClient,
        image: &solstone_core_import_sources::NullWireClient,
        reindex: &IndexScan {
            journal: journal.into(),
        },
    };
    run_with_seams(dispatch(media, id, choices, dry_run), journal, &seams).0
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

/// An uploaded export, reviewed and started as the Import page does it.
fn bring_in(journal: &Path, id: &str, extra: Option<&str>, choices: &[(&str, &str)]) -> Value {
    bring_in_export(journal, id, choices, |file| export(file, extra))
}

fn bring_in_export(
    journal: &Path,
    id: &str,
    choices: &[(&str, &str)],
    make: impl Fn(&Path),
) -> Value {
    bring_in_export_with(run, journal, id, choices, make)
}

fn bring_in_export_with(
    run: Run,
    journal: &Path,
    id: &str,
    choices: &[(&str, &str)],
    make: impl Fn(&Path),
) -> Value {
    bring_social("facebook", run, journal, id, choices, make)
}

fn bring_social(
    source: &str,
    run: Run,
    journal: &Path,
    id: &str,
    choices: &[(&str, &str)],
    make: impl Fn(&Path),
) -> Value {
    let dir = journal.join("imports").join(id);
    fs::create_dir_all(&dir).unwrap();
    let file = dir.join(format!("{source}.zip"));
    make(&file);
    let mut meta = json!({"source_type": source, "source_hint": source, "timestamp": id,
        "file_path": file, "source_hash": solstone_core_import::hash_source(&file).unwrap().as_str(),
        "confirmation_required": true, "bulk_selection": selection(choices)});
    if source == "instagram" {
        meta["bulk_keep_original"] = json!(true);
    }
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
    if source == "instagram" {
        let stale = run(journal, &media, id, &[("chats", "none")], false);
        assert_ne!(stale.exit_code, 0);
        assert!(!dir.join("imported.json").exists());
    }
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

const PIXEL: &[u8] = b"\xff\xd8\xff\xe0\x00\x10JFIF\x00 not decoded here";

fn pictured_export(path: &Path) {
    let picture = |name: &str| json!({"media": {"uri": format!("photos_and_videos/{name}")}});
    let posts = json!([
        {"timestamp": T, "data": [{"post": "We took the ferry."}],
            "attachments": [{"data": [picture("a.jpg"), picture("gone.jpg")]}]},
        {"timestamp": T + 3600, "data": [{"post": "Home again."}],
            "attachments": [{"data": [picture("b.jpg")]}]},
    ]);
    let mut zip = zip::ZipWriter::new(fs::File::create(path).unwrap());
    let stored = zip::write::SimpleFileOptions::default();
    zip.start_file(
        "your_facebook_activity/posts/your_posts__check_ins__photos_and_videos_1.json",
        stored,
    )
    .unwrap();
    zip.write_all(posts.to_string().as_bytes()).unwrap();
    for name in ["a.jpg", "b.jpg"] {
        zip.start_file(format!("photos_and_videos/{name}"), stored)
            .unwrap();
        zip.write_all(PIXEL).unwrap();
    }
    zip.finish().unwrap();
}

fn raw_pictures(dir: &Path) -> Vec<PathBuf> {
    fs::read_dir(dir)
        .unwrap()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.file_name()
                .is_some_and(|name| name.to_string_lossy().starts_with("att_"))
        })
        .collect()
}

#[test]
fn pictures_land_with_their_posts_once_and_go_with_the_import() {
    let tmp = tempfile::tempdir().unwrap();
    let journal = tmp.path();
    let size = bring_in_export(journal, FIRST, &[], |file| {
        // What a process that stopped while copying pictures leaves.
        let left = file.with_file_name(".takeout-stage-left/chronicle/20170714");
        fs::create_dir_all(&left).unwrap();
        fs::write(left.join("att_half.jpg"), PIXEL).unwrap();
        pictured_export(file);
    });
    assert_eq!(size["entries"], 2, "{size}");
    let posts = segments(journal, "import.facebook");
    assert_eq!(posts.len(), 2);
    for dir in &posts {
        let raws = raw_pictures(dir);
        assert_eq!(raws.len(), 1, "{}", dir.display());
        assert_eq!(fs::read(&raws[0]).unwrap(), PIXEL);
        assert!(dir.join("pictures.json").is_file());
    }
    let import = journal.join("imports").join(FIRST);
    assert!(
        !fs::read_dir(&import)
            .unwrap()
            .flatten()
            .any(|entry| entry.file_name().to_string_lossy().starts_with(".takeout"))
    );
    let finish = fs::read_to_string(import.join("finish.txt")).unwrap();
    assert!(
        finish.contains("pictures included with your posts: 2")
            && finish.contains("because they weren't found: 1"),
        "{finish}"
    );
    // No path from the export is kept.
    assert_nothing_holds(journal, "photos_and_videos/");

    let again = journal.join("again.zip");
    pictured_export(&again);
    let size = review(journal, &again, SECOND, &[]);
    assert_eq!(size["entries"], 0, "{size}");
    assert_eq!(size["ready"], false, "{size}");

    use solstone_core_import::import_trash::Imports;
    use solstone_core_removals::{Action, Page, Surface};
    use solstone_core_retention::{NoIndex, made_from::NothingMade};
    Imports::new(&NoIndex, &NothingMade)
        .trash(
            journal,
            FIRST,
            Action::ImportDelete,
            Surface::Web { page: Page::Import },
        )
        .unwrap();
    // Only the record that something was deleted here.
    for dir in &posts {
        let left: Vec<_> = fs::read_dir(dir).unwrap().flatten().collect();
        assert_eq!(left.len(), 1, "{left:?}");
        assert_eq!(left[0].file_name(), "tombstone.json");
    }
    assert_eq!(review(journal, &again, SECOND, &[])["entries"], 2);
}

fn album_export(path: &Path) {
    album_export_named(path, "");
}

/// One picture on a post and in an album, and three only in the album, the first of
/// them missing from the ZIP.
fn album_export_named(path: &Path, prefix: &str) {
    let picture = |name: &str| format!("photos_and_videos/{prefix}{name}.jpg");
    let listed = |name: &str, at: i64| json!({"uri": picture(name), "creation_timestamp": at});
    let files = [
        (
            "your_facebook_activity/posts/your_posts__check_ins__photos_and_videos_1.json",
            json!([{"timestamp": T, "data": [{"post": "We took the ferry."}],
                "attachments": [{"data": [{"media": {"uri": picture("a")}}]}]}]),
        ),
        (
            "your_facebook_activity/posts/album/0.json",
            json!({"name": "Harbour", "photos":
                [listed("a", T), listed("gone", T + 86_400),
                 listed("b", T + 86_400), listed("c", T + 86_400)]}),
        ),
    ];
    let mut zip = zip::ZipWriter::new(fs::File::create(path).unwrap());
    let stored = zip::write::SimpleFileOptions::default();
    for (name, value) in files {
        zip.start_file(name, stored).unwrap();
        zip.write_all(value.to_string().as_bytes()).unwrap();
    }
    for name in ["a", "b", "c"] {
        zip.start_file(picture(name), stored).unwrap();
        zip.write_all(PIXEL).unwrap();
    }
    zip.finish().unwrap();
}

#[test]
fn an_albums_own_pictures_land_once_and_go_with_the_import() {
    let tmp = tempfile::tempdir().unwrap();
    let journal = tmp.path();
    let size = bring_in_export(journal, FIRST, &[], album_export);
    assert_eq!(size["entries"], 2, "{size}");
    let found = segments(journal, "import.facebook");
    let raws: Vec<_> = found.iter().map(|dir| raw_pictures(dir).len()).collect();
    assert_eq!(raws, [1, 2], "{found:?}");
    let import = journal.join("imports").join(FIRST);
    let finish = fs::read_to_string(import.join("finish.txt")).unwrap();
    assert!(
        finish.contains("pictures included with your posts: 1")
            && finish.contains("added to Facebook: 2"),
        "{finish}"
    );
    assert_nothing_holds(journal, "photos_and_videos/");

    let again = journal.join("again.zip");
    album_export(&again);
    let size = review(journal, &again, SECOND, &[]);
    assert_eq!(size["entries"], 0, "{size}");
    // With every file named differently, the missing one isn't taken for one that
    // came in, which would bring that one in twice.
    let renamed = journal.join("renamed.zip");
    album_export_named(&renamed, "new-");
    let size = review(journal, &renamed, SECOND, &[]);
    assert_eq!(size["entries"], 0, "{size}");

    use solstone_core_import::import_trash::Imports;
    use solstone_core_removals::{Action, Page, Surface};
    use solstone_core_retention::{NoIndex, made_from::NothingMade};
    Imports::new(&NoIndex, &NothingMade)
        .trash(
            journal,
            FIRST,
            Action::ImportDelete,
            Surface::Web { page: Page::Import },
        )
        .unwrap();
    assert!(found.iter().all(|dir| raw_pictures(dir).is_empty()));
    assert_eq!(review(journal, &again, SECOND, &[])["entries"], 2);
}

#[test]
fn posts_brought_in_without_pictures_do_not_gain_them_later() {
    let tmp = tempfile::tempdir().unwrap();
    let journal = tmp.path();
    bring_in_export(journal, FIRST, &[("pictures", "none")], pictured_export);
    let posts = segments(journal, "import.facebook");
    assert!(posts.iter().all(|dir| raw_pictures(dir).is_empty()));
    let again = journal.join("again.zip");
    pictured_export(&again);
    let size = review(journal, &again, SECOND, &[]);
    assert_eq!(size["entries"], 0, "{size}");
    assert!(
        size.to_string()
            .contains("their posts were brought in before: 3"),
        "{size}"
    );
    // One of them is in neither file. No other ZIP is offered for it now, though
    // one is where the post is new.
    assert_eq!(size["bulk_elsewhere"], Value::Null, "{size}");
    let fresh = tempfile::tempdir().unwrap();
    let new = review(fresh.path(), &again, SECOND, &[]);
    assert_eq!(new["bulk_elsewhere"], 1, "{new}");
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
    assert!(finish.starts_with("items added: 5"), "{finish}");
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

/// A post, and two chats that overlap in time. `more` adds a message to the first.
fn chats(path: &Path, more: bool) {
    let chat = |who: &str, folder: &str, said: &[(i64, &str, &str)]| {
        let said: Vec<_> = said
            .iter()
            .rev()
            .map(|(at, who, words)| {
                json!({"sender_name": who, "timestamp_ms": (T + at) * 1000 + 7, "content": words})
            })
            .collect();
        (
            format!("your_facebook_activity/messages/inbox/{folder}/message_1.json"),
            json!({"participants": [{"name": who}, {"name": "Robin Vale"}],
                "title": who, "messages": said}),
        )
    };
    let mut sam = vec![
        (0, "Sam Reyes", "are you coming on Friday?"),
        (60, "Robin Vale", "yes, seven at the harbour"),
        (700, "Sam Reyes", "see you there"),
    ];
    if more {
        sam.push((90_000, "Sam Reyes", "that was fun"));
    }
    let files = [
        (
            "your_facebook_activity/personal_information/profile_information/profile_information.json".to_owned(),
            json!({"profile_v2": {"name": {"full_name": "Robin Vale"}}}),
        ),
        (
            "your_facebook_activity/posts/your_posts_1.json".to_owned(),
            json!([{"timestamp": T, "data": [{"post": "We took the ferry."}]}]),
        ),
        chat("Sam Reyes", "samreyes_77", &sam),
        chat(
            "Dana Fox",
            "danafox_78",
            &[
                (30, "Dana Fox", "did the parcel arrive?"),
                (90, "Robin Vale", "this morning"),
            ],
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

/// Every chat in the journal: its stream and what each file says.
fn chat_streams(journal: &Path) -> BTreeMap<String, String> {
    expected_chats(
        journal,
        solstone_core_format::content::segment_items::messenger_stream,
    )
}

fn expected_chats(journal: &Path, accept: fn(&str) -> bool) -> BTreeMap<String, String> {
    let mut found: BTreeMap<String, String> = BTreeMap::new();
    let Ok(days) = fs::read_dir(journal.join("chronicle")) else {
        return found;
    };
    for stream in days
        .flatten()
        .filter_map(|day| fs::read_dir(day.path()).ok())
        .flat_map(|rows| rows.flatten())
    {
        let name = stream.file_name().into_string().unwrap();
        if !solstone_core_format::content::segment_items::chat_stream(&name) {
            continue;
        }
        assert!(accept(&name), "chat in the wrong service: {name}");
        for segment in fs::read_dir(stream.path()).unwrap().flatten() {
            if let Ok(text) =
                fs::read_to_string(segment.path().join("conversation_transcript.jsonl"))
            {
                found.entry(name.clone()).or_default().push_str(&text);
            }
        }
    }
    found
}

const ALL: &[(&str, &str)] = &[("chats", "all")];

#[test]
fn chats_land_in_a_stream_each_and_only_new_messages_follow() {
    let tmp = tempfile::tempdir().unwrap();
    let journal = tmp.path();
    let size = bring_in_export(journal, FIRST, ALL, |file| chats(file, false));
    assert_eq!(size["entries"], 6, "{size}");
    let held = chat_streams(journal);
    assert_eq!(held.len(), 2);
    let sam = held
        .iter()
        .find(|(_, text)| text.contains("Friday"))
        .unwrap();
    assert!(!sam.1.contains("parcel"));
    let said: Vec<Value> = sam
        .1
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .filter(|line: &Value| line.get("text").is_some())
        .collect();
    assert_eq!(said.len(), 3);
    for line in &said {
        let mine = line["text"] == "yes, seven at the harbour";
        assert_eq!(line["speaker"], if mine { "You" } else { "Sam Reyes" });
        assert_eq!(line["is_owner"], mine);
    }

    let import = journal.join("imports").join(FIRST);
    let finish = fs::read_to_string(import.join("finish.txt")).unwrap();
    assert!(
        finish.contains("messages added: 5") && finish.contains("items added: 1"),
        "{finish}"
    );
    for name in [
        "finish.txt",
        "takeout-facebook_messenger.json",
        "imported.json",
    ] {
        if let Ok(text) = fs::read_to_string(import.join(name)) {
            for private in ["Sam", "Reyes", "Dana", "Robin", "Friday", "parcel"] {
                assert!(!text.contains(private), "{name}: {text}");
            }
        }
    }
    let rows = fs::read_to_string(import.join("content_manifest.jsonl")).unwrap();
    assert!(held.keys().all(|stream| rows.contains(stream)));

    let file = tmp.path().join("again.zip");
    chats(&file, false);
    assert_eq!(review(journal, &file, SECOND, ALL)["entries"], 0);
    bring_in_export(journal, SECOND, ALL, |file| chats(file, true));
    let after = chat_streams(journal);
    assert_eq!(after.len(), 2);
    assert_eq!(after[sam.0].matches("that was fun").count(), 1);
    assert_eq!(after[sam.0].matches("Friday").count(), 1);

    // Removing the first import takes its messages, and a later one restores them.
    use solstone_core_import::import_trash::Imports;
    use solstone_core_removals::{Action, Page, Surface};
    use solstone_core_retention::{NoIndex, made_from::NothingMade};
    Imports::new(&NoIndex, &NothingMade)
        .trash(
            journal,
            FIRST,
            Action::ImportDelete,
            Surface::Web { page: Page::Import },
        )
        .unwrap();
    let left = chat_streams(journal);
    assert_eq!(left.len(), 1, "{left:?}");
    assert!(!left[sam.0].contains("Friday"));
    chats(&file, true);
    assert_eq!(review(journal, &file, "20261203_030000", ALL)["entries"], 6);
}

#[test]
fn chat_pictures_land_with_their_messages_once_and_go_with_the_import() {
    let make = |path: &Path| {
        let picture = |name: &str| json!([{"uri": format!("your_facebook_activity/messages/inbox/samreyes_77/photos/{name}")}]);
        let chat = json!({"participants": [{"name": "Sam Reyes"}, {"name": "Robin Vale"}],
        "title": "Sam Reyes", "messages": [
            {"sender_name": "Robin Vale", "timestamp_ms": (T + 60) * 1000 + 7, "content": "lovely"},
            {"sender_name": "Sam Reyes", "timestamp_ms": (T + 30) * 1000 + 7, "photos": picture("b.jpg")},
            {"sender_name": "Sam Reyes", "timestamp_ms": T * 1000 + 7,
                "content": "the harbour today", "photos": picture("a.jpg")},
        ]});
        let mut zip = zip::ZipWriter::new(fs::File::create(path).unwrap());
        let stored = zip::write::SimpleFileOptions::default();
        for (name, value) in [
            (
                "your_facebook_activity/personal_information/profile_information/profile_information.json",
                json!({"profile_v2": {"name": {"full_name": "Robin Vale"}}}),
            ),
            (
                "your_facebook_activity/messages/inbox/samreyes_77/message_1.json",
                chat,
            ),
        ] {
            zip.start_file(name, stored).unwrap();
            zip.write_all(value.to_string().as_bytes()).unwrap();
        }
        for (name, last) in [("a.jpg", 1u8), ("b.jpg", 2)] {
            zip.start_file(
                format!("your_facebook_activity/messages/inbox/samreyes_77/photos/{name}"),
                stored,
            )
            .unwrap();
            zip.write_all(PIXEL).unwrap();
            zip.write_all(&[last]).unwrap();
        }
        zip.finish().unwrap();
    };
    let tmp = tempfile::tempdir().unwrap();
    let journal = tmp.path();
    let both = [("chats", "all"), ("pictures", "chats")];
    let size = bring_in_export(journal, FIRST, &both, make);
    assert_eq!(size["entries"], 3, "{size}");
    let held = chat_streams(journal);
    let (stream, text) = held.iter().next().unwrap();
    let dirs = segments(journal, stream);
    assert_eq!(dirs.len(), 1);
    assert_eq!(raw_pictures(&dirs[0]).len(), 2);
    assert!(!dirs[0].join("pictures.json").exists());
    let mut pictured = 0;
    for row in text.lines().skip(1) {
        let row: Value = serde_json::from_str(row).unwrap();
        for picture in row["attachments"].as_array().into_iter().flatten() {
            let id = picture["attachment_id"].as_str().unwrap();
            assert!(dirs[0].join(format!("att_{id}.jpg")).is_file());
            assert_eq!(picture["sender"], "Sam Reyes");
            let last = if row["text"] == "the harbour today" {
                1
            } else {
                2
            };
            let bytes = fs::read(dirs[0].join(format!("att_{id}.jpg"))).unwrap();
            assert_eq!(bytes, [PIXEL, &[last]].concat());
            pictured += 1;
        }
    }
    assert_eq!(pictured, 2);
    // No path from the export is kept.
    assert_nothing_holds(journal, "samreyes_77");

    let again = journal.join("again.zip");
    make(&again);
    let size = review(journal, &again, SECOND, &both);
    assert_eq!(size["entries"], 0, "{size}");
    assert_eq!(size["ready"], false, "{size}");
    assert_eq!(size["nothing_new"], true, "{size}");

    use solstone_core_import::import_trash::Imports;
    use solstone_core_removals::{Action, Page, Surface};
    use solstone_core_retention::{NoIndex, made_from::NothingMade};
    Imports::new(&NoIndex, &NothingMade)
        .trash(
            journal,
            FIRST,
            Action::ImportDelete,
            Surface::Web { page: Page::Import },
        )
        .unwrap();
    let left: Vec<_> = fs::read_dir(&dirs[0]).unwrap().flatten().collect();
    assert_eq!(left.len(), 1, "{left:?}");
    assert_eq!(left[0].file_name(), "tombstone.json");
    assert_eq!(review(journal, &again, SECOND, &both)["entries"], 3);
}

/// Two friends' pictures at the same place in the same five minutes, and two
/// downloads that each call theirs `./media/photo.jpg`.
#[test]
fn each_chat_picture_lands_in_the_chat_that_named_it() {
    let friends = ["Sam Reyes", "Dana Fox"];
    let bytes_of = |friend: &str| [PIXEL, friend.as_bytes()].concat();
    let write = |path: &Path, files: Vec<(String, Vec<u8>)>| {
        let mut zip = zip::ZipWriter::new(fs::File::create(path).unwrap());
        for (name, bytes) in files {
            zip.start_file(name, zip::write::SimpleFileOptions::default())
                .unwrap();
            zip.write_all(&bytes).unwrap();
        }
        zip.finish().unwrap();
    };
    let main = |path: &Path| {
        let mut files = vec![(
            "your_facebook_activity/personal_information/profile_information/profile_information.json".to_owned(),
            json!({"profile_v2": {"name": {"full_name": "Robin Vale"}}})
                .to_string()
                .into_bytes(),
        )];
        for (n, friend) in friends.iter().enumerate() {
            let folder = format!("your_facebook_activity/messages/inbox/friend_{n}");
            let chat = json!({"participants": [{"name": friend}, {"name": "Robin Vale"}],
            "title": friend, "messages": [
                {"sender_name": "Robin Vale", "timestamp_ms": (T + 60) * 1000 + n as i64,
                    "content": format!("thanks {friend}")},
                {"sender_name": friend, "timestamp_ms": T * 1000 + n as i64,
                    "content": format!("from {friend}"),
                    "photos": [{"uri": format!("{folder}/photos/photo.jpg")}]},
            ]});
            files.push((
                format!("{folder}/message_1.json"),
                chat.to_string().into_bytes(),
            ));
            files.push((format!("{folder}/photos/photo.jpg"), bytes_of(friend)));
        }
        write(path, files);
    };
    let encrypted = |path: &Path, friend: &str| {
        // The same moments in two chats would make it ask if they are one.
        let at = T * 1000 + friend.len() as i64;
        let chat = json!({"participants": [friend, "Robin Vale"], "threadName": friend,
        "messages": [
            {"senderName": friend, "timestamp": at, "text": format!("from {friend}"),
                "media": [{"uri": "./media/photo.jpg"}], "type": "media", "isUnsent": false},
            {"senderName": "Robin Vale", "timestamp": at + 60_000,
                "text": format!("thanks {friend}"), "type": "Generic", "isUnsent": false},
        ]});
        write(
            path,
            vec![
                (
                    format!("messages/{friend}_1.json"),
                    chat.to_string().into_bytes(),
                ),
                ("messages/media/photo.jpg".to_owned(), bytes_of(friend)),
            ],
        );
    };
    let check = |journal: &Path| {
        let mut seen = Vec::new();
        for stream in chat_streams(journal).keys() {
            for dir in segments(journal, stream) {
                let text = fs::read_to_string(dir.join("conversation_transcript.jsonl")).unwrap();
                for row in text.lines().skip(1) {
                    let row: Value = serde_json::from_str(row).unwrap();
                    let Some(picture) = row["attachments"].get(0) else {
                        continue;
                    };
                    let friend = row["text"].as_str().unwrap().strip_prefix("from ").unwrap();
                    let id = picture["attachment_id"].as_str().unwrap();
                    let bytes = fs::read(dir.join(format!("att_{id}.jpg"))).unwrap();
                    assert_eq!(bytes, bytes_of(friend), "{friend}");
                    seen.push(friend.to_owned());
                }
            }
        }
        seen.sort();
        assert_eq!(seen, ["Dana Fox", "Sam Reyes"]);
    };
    let both = [("chats", "all"), ("pictures", "chats")];
    let one = tempfile::tempdir().unwrap();
    bring_in_export(one.path(), FIRST, &both, main);
    check(one.path());

    let two = tempfile::tempdir().unwrap();
    for (id, friend) in [(FIRST, friends[0]), (SECOND, friends[1])] {
        let probe = two.path().join("probe.zip");
        encrypted(&probe, friend);
        let asked = review(two.path(), &probe, id, &both);
        let you = asked["bulk_choices"]
            .as_array()
            .unwrap()
            .iter()
            .find(|choice| choice["key"] == "you")
            .and_then(|choice| {
                choice["options"].as_array()?.iter().find(|option| {
                    option["label"]
                        .as_str()
                        .is_some_and(|l| l.contains("Robin"))
                })
            })
            .and_then(|option| option["value"].as_str())
            .unwrap_or_else(|| panic!("asks who the owner is: {asked}"))
            .to_owned();
        let choices = [both[0], both[1], ("you", you.as_str())];
        bring_in_export(two.path(), id, &choices, |path| encrypted(path, friend));
    }
    check(two.path());
}

#[test]
fn chats_wait_for_how_far_back_and_never_start_without_it() {
    let tmp = tempfile::tempdir().unwrap();
    let journal = tmp.path().join("journal");
    fs::create_dir_all(&journal).unwrap();
    let file = tmp.path().join("facebook.zip");
    chats(&file, false);
    let size = review(&journal, &file, FIRST, &[]);
    assert_eq!(size["ready"], false, "{size}");
    let started = run(&journal, &file, FIRST, &[], false);
    assert_ne!(started.exit_code, 0);
    assert!(!journal.join("chronicle").exists());
    let none = review(&journal, &file, FIRST, &[("chats", "none")]);
    assert_eq!(none["entries"], 1, "{none}");
    let reviewed = review(&journal, &file, FIRST, ALL);
    assert_eq!(reviewed, review(&journal, &file, FIRST, ALL));
    assert!(reviewed["plan_digest"].is_string() && reviewed["ready"] == true);
}

#[test]
fn a_message_is_found_with_the_name_of_who_sent_it() {
    let tmp = tempfile::tempdir().unwrap();
    let journal = tmp.path();
    bring_in_export(journal, FIRST, ALL, |file| chats(file, false));
    solstone_core_indexer_store::scan::scan_journal(journal, true).unwrap();
    for (words, who, other) in [
        ("Friday", "Sam Reyes", "Dana Fox"),
        ("parcel", "Dana Fox", "Sam Reyes"),
    ] {
        let found = solstone_core_indexer_query::search(
            journal,
            solstone_core_indexer_query::OwnerBoundary,
            &solstone_core_indexer_query::SearchRequest {
                query: words.to_owned(),
                limit: 10,
                ..Default::default()
            },
            jiff::civil::date(2026, 12, 3),
        )
        .unwrap();
        let shown = format!("{found:?}");
        assert!(shown.contains(who) && !shown.contains(other), "{shown}");
    }
}

/// The same chat under a new number: the owner says which one it is, and that
/// is saved although there is nothing to add.
#[test]
fn an_answer_that_adds_nothing_is_saved_and_names_the_chat() {
    let tmp = tempfile::tempdir().unwrap();
    let journal = tmp.path();
    let export = |path: &Path, number: u32| {
        let said = json!([{"sender_name": "Robin Vale", "timestamp_ms": T * 1000 + 60_000, "content": "yes"},
            {"sender_name": "Sam Reyes", "timestamp_ms": T * 1000, "content": "Friday?"}]);
        let mut zip = zip::ZipWriter::new(fs::File::create(path).unwrap());
        for (name, value) in [
            (
                "your_facebook_activity/personal_information/profile_information/profile_information.json".to_owned(),
                json!({"profile_v2": {"name": {"full_name": "Robin Vale"}}}),
            ),
            (
                format!("your_facebook_activity/messages/inbox/sam_{number}/message_1.json"),
                json!({"participants": [{"name": "Sam Reyes"}, {"name": "Robin Vale"}],
                    "title": "Sam Reyes", "messages": said}),
            ),
        ] {
            zip.start_file(name, zip::write::SimpleFileOptions::default())
                .unwrap();
            zip.write_all(value.to_string().as_bytes()).unwrap();
        }
        zip.finish().unwrap();
    };
    bring_in_export(journal, FIRST, ALL, |file| export(file, 1));
    let file = tmp.path().join("again.zip");
    export(&file, 9);
    let asked = review(journal, &file, SECOND, ALL);
    assert_eq!(asked["ready"], false);
    assert_eq!(asked["nothing_new"], false, "a question is waiting");
    let choice = asked["bulk_choices"].as_array().unwrap().last().unwrap();
    let offer = &choice["options"][1];
    // The day depends on the zone of the machine running the test.
    assert!(
        offer["label"]
            .as_str()
            .unwrap()
            .contains("Sam Reyes (2017-07-1"),
        "{offer}"
    );
    let choices = [
        ("chats", "all"),
        (
            choice["key"].as_str().unwrap(),
            offer["value"].as_str().unwrap(),
        ),
    ];
    let saved = bring_in_export(journal, SECOND, &choices, |file| export(file, 9));
    assert_eq!(
        (&saved["entries"], &saved["ready"]),
        (&json!(0), &json!(true))
    );
    let after = review(journal, &file, "20261203_030000", ALL);
    assert!(
        !after["bulk_choices"].to_string().contains("chat_"),
        "{after}"
    );
    assert_eq!(chat_streams(journal).len(), 1);
}

/// What an owner is offered while `held::ENCRYPTED_MESSENGER` is on: the chats in
/// an export, and only a count of those in the separate download.
#[test]
fn a_held_encrypted_download_is_counted_and_an_exports_chats_are_offered() {
    let tmp = tempfile::tempdir().unwrap();
    let journal = tmp.path().join("journal");
    fs::create_dir_all(&journal).unwrap();
    let offered = |media: &Path, choices: &[(&str, &str)]| {
        review_with(run_as_shipped, &journal, media, FIRST, choices)
    };
    let asked = |size: &Value| -> Vec<String> {
        size["bulk_choices"]
            .as_array()
            .unwrap()
            .iter()
            .map(|choice| choice["key"].as_str().unwrap().to_owned())
            .collect()
    };
    let write = |path: &Path, files: &[(&str, Value)]| {
        let mut zip = zip::ZipWriter::new(fs::File::create(path).unwrap());
        for (name, value) in files {
            zip.start_file(*name, zip::write::SimpleFileOptions::default())
                .unwrap();
            zip.write_all(value.to_string().as_bytes()).unwrap();
        }
        zip.finish().unwrap();
    };
    let counts = |size: &Value, n: &str| {
        let line =
            solstone_core_cli_copy::strings("journal.cli.importer.facebook.chats", [("value", n)]);
        let lines = size["review_lines"].as_array().unwrap();
        assert!(lines.contains(&json!(line)), "{size}");
    };
    let encrypted = |who: &str, said: &str| {
        json!({"participants": [who, "Robin Vale"], "threadName": who, "messages": [
            {"senderName": "Robin Vale", "timestamp": T * 1000, "text": said,
                "type": "Generic", "isUnsent": false}]})
    };

    let alone = tmp.path().join("messages.zip");
    write(
        &alone,
        &[
            (
                "messages/Dana Fox_1.json",
                encrypted("Dana Fox", "a secret"),
            ),
            ("messages/Kit Moss_1.json", encrypted("Kit Moss", "another")),
        ],
    );
    // Answers no one was asked for change nothing.
    for choices in [&[][..], &[("chats", "all"), ("pictures", "chats")]] {
        let size = offered(&alone, choices);
        assert_eq!(asked(&size), ["from", "through"], "{size}");
        assert_eq!(
            (&size["entries"], &size["ready"], &size["nothing_new"]),
            (&json!(0), &json!(false), &json!(true)),
            "{size}"
        );
        counts(&size, "2");
    }

    // Both downloads in one ZIP, started: only the export's own chat lands.
    let both = |file: &Path| {
        let root = "your_facebook_activity";
        let profile = json!({"profile_v2": {"name": {"full_name": "Robin Vale"}}});
        let chat = json!({"participants": [{"name": "Sam Reyes"}, {"name": "Robin Vale"}],
            "title": "Sam Reyes", "messages": [
                {"sender_name": "Robin Vale", "timestamp_ms": T * 1000, "content": "Friday then"}]});
        write(
            file,
            &[
                (
                    &format!(
                        "{root}/personal_information/profile_information/profile_information.json"
                    ),
                    profile,
                ),
                (&format!("{root}/messages/inbox/sam_1/message_1.json"), chat),
                (
                    &format!("{root}/messages/Dana Fox_1.json"),
                    encrypted("Dana Fox", "a secret"),
                ),
            ],
        );
    };
    let size = bring_in_export_with(run_as_shipped, &journal, FIRST, &[("chats", "all")], both);
    assert!(asked(&size).contains(&"chats".to_owned()), "{size}");
    assert_eq!(size["entries"], 1, "{size}");
    counts(&size, "1");
    assert_eq!(chat_streams(&journal).len(), 1);
    for words in ["a secret", "Dana Fox"] {
        assert_nothing_holds(&journal, words);
    }
}

/// Every file under `dir`, by its path there.
fn tree(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut found = BTreeMap::new();
    let mut folders = vec![dir.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for path in fs::read_dir(folder)
            .unwrap()
            .flatten()
            .map(|row| row.path())
        {
            if path.is_dir() {
                folders.push(path);
            } else {
                let name = path.strip_prefix(dir).unwrap().to_owned();
                found.insert(name, fs::read(&path).unwrap());
            }
        }
    }
    found
}

/// The words in one ZIP and the pictures in two others: a post, a message and
/// one with no words each have an album in both, and one chat is there twice
/// with pictures only its second copy names.
#[test]
fn an_export_in_three_zips_lands_as_one_would() {
    const INBOX: &str = "your_facebook_activity/messages/inbox/samreyes_77";
    let uri = |name: &str| match name {
        "a" | "b" => format!("your_facebook_activity/posts/media/{name}.jpg"),
        _ => format!("{INBOX}/photos/{name}.jpg"),
    };
    let named = |names: &[&str]| -> Vec<Value> {
        names.iter().map(|name| json!({"uri": uri(name)})).collect()
    };
    let chat = |worded: &[&str], wordless: &[&str]| {
        json!({"participants": [{"name": "Sam Reyes"}, {"name": "Robin Vale"}],
        "title": "Sam Reyes", "messages": [
            {"sender_name": "Robin Vale", "timestamp_ms": (T + 900) * 1000, "content": "lovely"},
            {"sender_name": "Sam Reyes", "timestamp_ms": (T + 30) * 1000, "photos": named(wordless)},
            {"sender_name": "Sam Reyes", "timestamp_ms": T * 1000,
                "content": "the harbour today", "photos": named(worded)}]})
        .to_string()
        .into_bytes()
    };
    let album: Vec<Value> = named(&["a", "b"])
        .into_iter()
        .map(|media| json!({"media": media}))
        .collect();
    let words = vec![
        (
            "your_facebook_activity/personal_information/profile_information/profile_information.json"
                .to_owned(),
            json!({"profile_v2": {"name": {"full_name": "Robin Vale"}}})
                .to_string()
                .into_bytes(),
        ),
        (
            "your_facebook_activity/posts/your_posts_1.json".to_owned(),
            json!([{"timestamp": T, "data": [{"post": "We took the ferry."}],
                "attachments": [{"data": album}]}])
            .to_string()
            .into_bytes(),
        ),
        (format!("{INBOX}/message_1.json"), chat(&[], &[])),
        (
            format!("{}/message_1.json", INBOX.replace("inbox", "e2ee_cutover")),
            chat(&["c", "d"], &["e", "f"]),
        ),
    ];
    let pictures = |names: &[&str]| -> Vec<(String, Vec<u8>)> {
        names
            .iter()
            .map(|name| (uri(name), [PIXEL, name.as_bytes()].concat()))
            .collect()
    };
    let write = |path: &Path, files: &[(String, Vec<u8>)]| {
        let mut zip = zip::ZipWriter::new(fs::File::create(path).unwrap());
        for (name, bytes) in files {
            zip.start_file(name, zip::write::SimpleFileOptions::default())
                .unwrap();
            zip.write_all(bytes).unwrap();
        }
        zip.finish().unwrap();
    };
    let tmp = tempfile::tempdir().unwrap();
    let at = |name: &str| tmp.path().join(name);
    let both = [("chats", "all"), ("pictures", "chats")];
    write(&at("words.zip"), &words);
    write(&at("two.zip"), &pictures(&["a", "c", "e"]));
    write(&at("three.zip"), &pictures(&["b", "d", "f"]));

    let landed = |zip: &Path| {
        let journal = tempfile::tempdir().unwrap();
        bring_in_export(journal.path(), FIRST, &both, |file| {
            fs::copy(zip, file).unwrap();
        });
        tree(&journal.path().join("chronicle"))
    };
    write(
        &at("whole.zip"),
        &[words, pictures(&["a", "b", "c", "d", "e", "f"])].concat(),
    );
    let whole = landed(&at("whole.zip"));
    let raw = |tree: &BTreeMap<PathBuf, Vec<u8>>| {
        let raw = |path: &&PathBuf| {
            path.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("att_")
        };
        tree.keys().filter(raw).count()
    };
    assert_eq!(raw(&whole), 6);

    let empty = tempfile::tempdir().unwrap();
    let elsewhere =
        |zip: &str| review(empty.path(), &at(zip), SECOND, &both)["bulk_elsewhere"].clone();
    assert_eq!(elsewhere("words.zip"), 6);
    for (order, [then, last]) in [["two.zip", "three.zip"], ["three.zip", "two.zip"]]
        .into_iter()
        .enumerate()
    {
        let (half, all) = (format!("half{order}.zip"), format!("all{order}.zip"));
        for (from, added, to) in [("words.zip", then, &half), (&half, last, &all)] {
            let added = solstone_core_import_sources::facebook::combine(
                &at(from),
                &at(added),
                &at(to),
                &selection(&both),
                &jiff::tz::TimeZone::UTC,
            );
            assert_eq!(added.unwrap(), Ok(3));
        }
        assert_eq!(elsewhere(&half), 3);
        assert_eq!(elsewhere(&all), Value::Null);
        assert_eq!(landed(&at(&all)), whole);
    }
}

fn run_ig(
    journal: &Path,
    media: &Path,
    id: &str,
    choices: &[(&str, &str)],
    dry_run: bool,
) -> CliRun {
    let mut d = dispatch(media, id, choices, dry_run);
    d.source = RegistrySource::Instagram;
    run_bound(d, journal).0
}

#[test]
fn instagram_review_publishes_pictures_and_extends_only_chats_the_owner_wrote_in() {
    use solstone_core_format::content::segment_items::{
        instagram_chat_stream, pending_raw_attachments,
    };
    let make = |path: &Path, later: bool| {
        let mut zip = zip::ZipWriter::new(fs::File::create(path).unwrap());
        let stored = zip::write::SimpleFileOptions::default();
        let message = |sender: &str, text: &str, offset: i64| json!({"sender_name":sender,"content":text,"timestamp_ms":T*1000+offset});
        let mut messages = vec![message("Kai", "opening soon", 250)];
        messages[0]["photos"] = json!([{"uri":"media/chat.jpg"}]);
        if later {
            messages.insert(0, message("Kai", "doors open", 1250));
        }
        let thread = "your_instagram_activity/messages/inbox/kai_42";
        let (posts, rows) = if later {
            (
                "your_instagram_activity/media/posts.json",
                json!([
                    {"timestamp":T,"label_values":[{"label":"Caption","value":"new neighbor"},{"label":"Media","media":[{"uri":"media/new.jpg"}]}]},
                    {"timestamp":T,"label_values":[{"label":"Caption","value":"changed caption"},{"label":"Media","media":[{"uri":"media/first.jpg"}]}]}
                ]),
            )
        } else {
            (
                "your_instagram_activity/content/posts_1.json",
                json!([{"media":[{"uri":"media/first.jpg","creation_timestamp":T,"title":"first caption"}]}]),
            )
        };
        for (name, value) in [
            (posts, rows),
            (
                "personal_information/personal_information/personal_information.json",
                json!({"profile_user":[{"string_map_data":{"Name":{"value":"Kit"}}}]}),
            ),
            (
                &format!("{thread}/message_1.json"),
                json!({"title":"Kai","participants":[{"name":"Kai"},{"name":"Kit"}],"messages":messages}),
            ),
            (
                &format!("{thread}/message_2.json"),
                json!({"messages":[message("Kit","on my way",5)]}),
            ),
            (
                "your_instagram_activity/messages/message_requests/other_53/message_1.json",
                json!({"participants":[{"name":"Kit"},{"name":"Other"}],"messages":[message("Other","incoming only",11)]}),
            ),
        ] {
            zip.start_file(name, stored).unwrap();
            zip.write_all(value.to_string().as_bytes()).unwrap();
        }
        for (name, mark) in [("first", 1u8), ("chat", 2), ("new", 3)] {
            zip.start_file(format!("media/{name}.jpg"), stored).unwrap();
            zip.write_all(PIXEL).unwrap();
            zip.write_all(&[mark]).unwrap();
        }
        zip.finish().unwrap();
    };
    let temp = tempfile::tempdir().unwrap();
    let j = temp.path();
    let choices = &[("chats", "all"), ("pictures", "chats")];
    let first = bring_social("instagram", run_ig, j, FIRST, choices, |p| make(p, false));
    assert_eq!(first["entries"], 3, "{first}");
    let held = expected_chats(j, instagram_chat_stream);
    assert_eq!(held.len(), 1);
    let (stream, text) = held.first_key_value().unwrap();
    assert!(
        text.contains("opening soon")
            && text.contains("on my way")
            && !text.contains("incoming only")
    );
    for (stream, mark) in [("import.instagram", 1u8), (stream.as_str(), 2)] {
        let dirs = segments(j, stream);
        assert_eq!(dirs.len(), 1);
        assert_eq!(pending_raw_attachments(&dirs[0]).unread.len(), 1);
        assert_eq!(
            fs::read(&raw_pictures(&dirs[0])[0]).unwrap().last(),
            Some(&mark)
        );
    }
    let repeat = j.join("again.zip");
    make(&repeat, false);
    let same = review_with(run_ig, j, &repeat, SECOND, choices);
    assert_eq!(same["entries"], 0, "{same}");
    let later = bring_social("instagram", run_ig, j, SECOND, choices, |p| make(p, true));
    assert_eq!(later["entries"], 2, "{later}");
    let finish = fs::read_to_string(j.join("imports").join(SECOND).join("finish.txt")).unwrap();
    assert!(finish.contains("kept as they were: 1"), "{finish}");
    let mut words = Vec::new();
    for dir in segments(j, "import.instagram") {
        let passage = fs::read_to_string(dir.join("social_transcript.md")).unwrap();
        let mark = *fs::read(&raw_pictures(&dir)[0]).unwrap().last().unwrap();
        words.push((mark, passage));
    }
    words.sort();
    assert_eq!(words.len(), 2);
    assert!(words[0].0 == 1 && words[0].1.contains("first caption"));
    assert!(words[1].0 == 3 && words[1].1.contains("new neighbor"));
    let messages = expected_chats(j, instagram_chat_stream);
    assert_eq!(messages.len(), 1);
    assert_eq!(messages[stream].matches("opening soon").count(), 1);
    assert!(messages[stream].contains("doors open"));
    make(&repeat, true);
    assert_eq!(
        review_with(run_ig, j, &repeat, "20261203_030000", choices)["entries"],
        0
    );
}

#[test]
fn instagram_does_not_reuse_facebook_receipts_or_equate_different_pictures() {
    let temp = tempfile::tempdir().unwrap();
    let j = temp.path();
    bring_in_export(j, FIRST, ALL, |file| chats(file, false));
    let make = |path: &Path, picture: &str| {
        let mut zip = zip::ZipWriter::new(fs::File::create(path).unwrap());
        let stored = zip::write::SimpleFileOptions::default();
        for (name, value) in [
            (
                "your_instagram_activity/content/posts_1.json",
                json!([{"creation_timestamp":T,"title":"We took the ferry.","uri":picture}]),
            ),
            (
                "personal_information/personal_information.json",
                json!({"profile_user":[{"string_map_data":{"Name":{"value":"Robin Vale"}}}]}),
            ),
            (
                "your_instagram_activity/messages/inbox/samreyes_77/message_1.json",
                json!({
                    "title":"Sam Reyes","participants":[{"name":"Sam Reyes"},{"name":"Robin Vale"}],
                    "messages":[{"timestamp_ms": (T+60)*1000+7, "sender_name":"Robin Vale","content":"yes, seven at the harbour"}]
                }),
            ),
        ] {
            zip.start_file(name, stored).unwrap();
            zip.write_all(value.to_string().as_bytes()).unwrap();
        }
        zip.start_file(picture, stored).unwrap();
        zip.write_all(PIXEL).unwrap();
        zip.write_all(picture.as_bytes()).unwrap();
        zip.finish().unwrap();
    };
    let first = bring_social("instagram", run_ig, j, SECOND, ALL, |p| {
        make(p, "media/a.jpg")
    });
    assert_eq!(first["entries"], 2, "{first}");
    for (id, products) in [
        (FIRST, ["facebook", "facebook_messenger"]),
        (SECOND, ["instagram", "instagram_messages"]),
    ] {
        for product in products {
            assert!(
                j.join("imports")
                    .join(id)
                    .join(format!("takeout-{product}.json"))
                    .is_file()
            );
        }
    }
    let next = bring_social("instagram", run_ig, j, "20261203_030000", ALL, |p| {
        make(p, "media/b.jpg")
    });
    assert_eq!(next["entries"], 1, "{next}");
    assert_eq!(segments(j, "import.instagram").len(), 2);
}

#[test]
fn instagram_matches_caption_only_receipts_before_pairing_edits_in_either_order() {
    let tmp = tempfile::tempdir().unwrap();
    let j = tmp.path();
    let make = |path: &Path, later: Option<bool>| {
        let mut zip = zip::ZipWriter::new(fs::File::create(path).unwrap());
        let stored = zip::write::SimpleFileOptions::default();
        zip.start_file("your_instagram_activity/content/posts_1.json", stored)
            .unwrap();
        let mut rows = vec![json!({"creation_timestamp": T, "title": "first"})];
        if let Some(reverse) = later {
            rows[0]["uri"] = json!("old/a.jpg");
            rows.push(json!({"creation_timestamp": T, "title": "neighbor"}));
            if reverse {
                rows.reverse();
            }
        }
        zip.write_all(&serde_json::to_vec(&rows).unwrap()).unwrap();
        if later.is_some() {
            zip.start_file("your_instagram_activity/media/posts.json", stored)
                .unwrap();
            let rows = json!([{"timestamp":T,"title":"first","uri":"media/a.jpg"}]);
            zip.write_all(rows.to_string().as_bytes()).unwrap();
            zip.start_file("media/a.jpg", stored).unwrap();
            zip.write_all(PIXEL).unwrap();
        }
        zip.finish().unwrap();
    };
    let first = bring_social("instagram", run_ig, j, FIRST, &[], |p| make(p, None));
    assert_eq!(first["entries"], 1);
    for reverse in [false, true] {
        let journal = tempfile::tempdir().unwrap();
        let path = j.join("next.zip");
        make(&path, Some(reverse));
        let size = review_with(run_ig, j, &path, SECOND, &[]);
        assert_eq!(size["entries"], 1, "{size}");
        let both = bring_social("instagram", run_ig, journal.path(), FIRST, &[], |p| {
            make(p, Some(reverse))
        });
        assert_eq!(both["entries"], 2);
        let dirs = segments(journal.path(), "import.instagram");
        assert_eq!(fs::read(&raw_pictures(&dirs[0])[0]).unwrap(), PIXEL);
    }
    let next = bring_social("instagram", run_ig, j, SECOND, &[], |p| make(p, Some(true)));
    assert_eq!(next["entries"], 1);
    let content = fs::read_to_string(
        j.join("imports")
            .join(SECOND)
            .join("content_manifest.jsonl"),
    )
    .unwrap();
    assert!(
        content.contains("neighbor") && !content.contains("first"),
        "{content}"
    );
}

#[test]
fn instagram_counts_an_edit_when_only_one_export_names_the_picture() {
    for named_first in [true, false] {
        let tmp = tempfile::tempdir().unwrap();
        let j = tmp.path();
        let make = |path: &Path, later: bool| {
            let mut zip = zip::ZipWriter::new(fs::File::create(path).unwrap());
            zip.start_file(
                "content/posts_1.json",
                zip::write::SimpleFileOptions::default(),
            )
            .unwrap();
            let title = if later { "changed" } else { "original" };
            let mut rows = vec![json!({"title":title,"creation_timestamp":T})];
            if named_first != later {
                rows[0]["uri"] = json!("media/original.jpg");
            }
            if later {
                rows.push(json!({"title":"next","creation_timestamp":T,"uri":"media/next.jpg"}));
            }
            zip.write_all(serde_json::to_string(&rows).unwrap().as_bytes())
                .unwrap();
            zip.finish().unwrap();
        };
        bring_social("instagram", run_ig, j, FIRST, &[], |p| make(p, false));
        let later = bring_social("instagram", run_ig, j, SECOND, &[], |p| make(p, true));
        assert_eq!(later["entries"], 1, "{later}");
        let dir = j.join("imports").join(SECOND);
        let finish = fs::read_to_string(dir.join("finish.txt")).unwrap();
        assert!(finish.contains("kept as they were: 1"), "{finish}");
        let content = fs::read_to_string(dir.join("content_manifest.jsonl")).unwrap();
        assert!(
            content.contains("next") && !content.contains("changed"),
            "{content}"
        );
        let repeat = j.join("repeat.zip");
        make(&repeat, true);
        assert_eq!(
            review_with(run_ig, j, &repeat, "20261203_030000", &[])["entries"],
            0
        );
    }
}

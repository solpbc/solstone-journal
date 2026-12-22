// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::{CliRun, RegistryDispatch, RegistrySource, run_bound};
use serde_json::{Value, json};
use solstone_core_entity::linkedin::{self, CONNECTIONS_FILE, CONNECTIONS_PASSAGE, STREAM};
use solstone_core_import::{segment_trash::trash_segment, trash_kinds::with_kinds};
use solstone_core_indexer_store::retention::RetentionIndex;
use solstone_core_journal_io::health_marker::{
    HealthMarkerKind, bump_stream_marker, read_health_marker,
};
use solstone_core_removals::{Action, Page, Surface, Unit};
use solstone_core_retention::made_from::NothingMade;
use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    path::{Path, PathBuf},
};

const FIRST: &str = "20261203_010000";
const SECOND: &str = "20261203_020000";
const THIRD: &str = "20261203_030000";
const FOURTH: &str = "20261203_040000";
const BASIC: &str = "Basic_LinkedInDataExport_12-01-2026.zip";
const COMPLETE: &str = "Complete_LinkedInDataExport_12-03-2026.zip";
/// Held only by files an import never opens.
const SECRET: &str = "never-opened-canary";
const CONNECTIONS: (&str, &str) = (
    "Connections.csv",
    "First Name,Last Name,URL,Email Address,Company,Position,Connected On\n\
     Theo,Park,https://www.linkedin.com/in/theo-park,,Fen & Co,Editor,05 Jan 2023\n\
     Ines,Vale,https://www.linkedin.com/in/ines-vale,,,,05 Jan 2023\n\
     Oda,Lind,https://www.linkedin.com/in/oda-lind,,,,07 Feb 2023\n",
);
const POSITIONS: (&str, &str) = (
    "Positions.csv",
    "Company Name,Title,Started On,Finished On\nAlder,Lead,Jan 2020,\n",
);
const REST: &[(&str, &str)] = &[
    (
        "Comments_90000001.csv",
        "Date,Link,Message\n2023-02-07 12:00:00,,Lovely harbour\n",
    ),
    (
        "Events.csv",
        "Event Name,Event Time,Status,External Url\n\
         Tide talk,\"Jan 9, 2023 1:00 PM - Jan 9, 2023 2:00 PM\",APPROVED,\n",
    ),
    ("messages.csv", SECRET),
];

fn basic() -> Vec<(&'static str, &'static str)> {
    vec![CONNECTIONS, POSITIONS]
}

fn complete() -> Vec<(&'static str, &'static str)> {
    let mut files = basic();
    files.extend_from_slice(REST);
    files
}

fn export(path: &Path, files: &[(&str, &str)]) {
    let mut zip = zip::ZipWriter::new(fs::File::create(path).unwrap());
    for (name, text) in files {
        zip.start_file(*name, zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.write_all(text.as_bytes()).unwrap();
    }
    zip.finish().unwrap();
}

fn run(journal: &Path, media: &Path, id: &str, dry_run: bool) -> CliRun {
    run_bound(
        RegistryDispatch {
            media: media.into(),
            source: RegistrySource::Linkedin,
            timestamp: id.into(),
            dry_run,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: Default::default(),
            listed_moves_shown: None,
            bulk_selection: BTreeMap::new(),
        },
        journal,
    )
    .0
}

fn review(journal: &Path, media: &Path, id: &str) -> Value {
    let result = run(journal, media, id, true);
    assert_eq!(result.exit_code, 0, "{}", result.stderr);
    serde_json::from_str(&result.stdout).unwrap()
}

/// An uploaded export, reviewed and started as the Import page does it.
fn bring_in(journal: &Path, id: &str, name: &str, files: &[(&str, &str)]) -> Value {
    let dir = journal.join("imports").join(id);
    fs::create_dir_all(&dir).unwrap();
    let file = dir.join(name);
    export(&file, files);
    let mut meta = json!({"source_type": "linkedin", "source_hint": "linkedin", "timestamp": id,
        "file_path": file, "source_hash": solstone_core_import::hash_source(&file).unwrap().as_str(),
        "confirmation_required": true, "bulk_selection": {}});
    solstone_core_import::originals::record_staged_upload(meta.as_object_mut().unwrap(), &file);
    let write = |meta: &Value| {
        fs::write(dir.join("import.json"), serde_json::to_vec(meta).unwrap()).unwrap();
    };
    write(&meta);
    let snapshot = solstone_core_import::snapshot::create(journal, id, &file).unwrap();
    let media = dir.join(&snapshot.relative);
    let size = review(journal, &media, id);
    meta["preview"] = json!({"size": size, "source": file, "relative": snapshot.relative,
        "digest": snapshot.digest, "token": "reviewed"});
    write(&meta);
    let saved = run(journal, &media, id, false);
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

fn connection_segments(journal: &Path) -> Vec<PathBuf> {
    let mut found = segments(journal, STREAM);
    found.retain(|dir| dir.join(CONNECTIONS_PASSAGE).is_file());
    found
}

/// Every text an import left in the journal, wherever it put it.
fn texts(journal: &Path) -> Vec<String> {
    let mut found: Vec<String> = [STREAM, "import.ics"]
        .iter()
        .flat_map(|stream| segments(journal, stream))
        .flat_map(|dir| fs::read_dir(dir).unwrap().flatten())
        .filter(|file| file.file_name().to_string_lossy().ends_with(".md"))
        .map(|file| fs::read_to_string(file.path()).unwrap())
        .map(|text| {
            // The two archives have their own days.
            text.replace("2026-12-01", "DAY")
                .replace("2026-12-03", "DAY")
        })
        .collect();
    found.sort();
    found
}

fn holds(root: &Path, words: &str) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in fs::read_dir(root).unwrap().flatten() {
        let path = entry.path();
        if path.ends_with("indexer") {
            // A dropped row's bytes stay in the index file until SQLite writes
            // over them, whatever was deleted, so ask it instead.
            assert!(!search_finds(root, words), "search still finds {words}");
        } else if path.is_dir() {
            found.extend(holds(&path, words));
        } else if String::from_utf8_lossy(&fs::read(&path).unwrap()).contains(words) {
            found.push(path);
        }
    }
    found
}

/// Whether the owner's own search finds these words in anything imported.
fn search_finds(journal: &Path, words: &str) -> bool {
    solstone_core_indexer_store::todo::drain(
        journal,
        solstone_core_indexer_store::todo::DrainOptions {
            force: true,
            ..Default::default()
        },
    )
    .unwrap();
    solstone_core_indexer_store::scan::scan_journal(journal, false).unwrap();
    let request = solstone_core_indexer_query::SearchRequest {
        query: format!("\"{words}\""),
        limit: 50,
        ..Default::default()
    };
    solstone_core_indexer_query::search(
        journal,
        solstone_core_indexer_query::OwnerBoundary,
        &request,
        jiff::civil::date(2026, 12, 3),
    )
    .unwrap()
    .results
    .iter()
    .any(|hit| hit.id.contains(STREAM))
}

fn person(journal: &Path, id: &str, name: &str) {
    let dir = journal.join("entities").join(id);
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("entity.json"),
        json!({"id": id, "type": "Person", "name": name}).to_string(),
    )
    .unwrap();
}

fn known(journal: &Path) -> bool {
    linkedin::fact(journal, "theo").unwrap().is_some()
}

fn page() -> Surface {
    Surface::Web { page: Page::Import }
}

fn delete_import(journal: &Path, id: &str) -> String {
    solstone_core_import::import_trash::Imports::new(&RetentionIndex::new(journal), &NothingMade)
        .trash(journal, id, Action::ImportDelete, page())
        .unwrap()
        .id
}

fn recover(journal: &Path, item: &str) {
    with_kinds(journal, |kinds| {
        solstone_core_trash::attach(journal, kinds, item, Action::Recover, page())
    })
    .unwrap();
}

fn erase(journal: &Path, item: &str) {
    with_kinds(journal, |kinds| {
        solstone_core_trash::erase(journal, kinds, item, Action::Erase, page())
    })
    .unwrap();
}

fn delete_segment(journal: &Path, dir: &Path) -> String {
    let rel = dir.strip_prefix(journal).unwrap();
    let parts: Vec<String> = rel
        .iter()
        .map(|part| part.to_string_lossy().into_owned())
        .collect();
    let unit = Unit::Segment {
        day: parts[1].clone(),
        stream: parts[2].clone(),
        segment: parts[3].clone(),
    };
    trash_segment(
        journal,
        &RetentionIndex::new(journal),
        &NothingMade,
        unit,
        parts.join("/"),
        Action::SegmentDelete,
        page(),
    )
    .unwrap()
    .0
    .id
}

#[test]
fn both_archives_in_either_order_bring_in_the_same_things_once() {
    let mut orders = Vec::new();
    for basic_first in [true, false] {
        let tmp = tempfile::tempdir().unwrap();
        let journal = tmp.path();
        let (one, two) = ((BASIC, basic()), (COMPLETE, complete()));
        let (first, second) = if basic_first { (one, two) } else { (two, one) };
        let before = bring_in(journal, FIRST, first.0, &first.1);
        assert_eq!(before["entries"], if basic_first { 4 } else { 6 });
        if basic_first {
            let after = bring_in(journal, SECOND, second.0, &second.1);
            assert_eq!(after["entries"], 2);
        } else {
            // Nothing new is nothing to start.
            let elsewhere = tempfile::tempdir().unwrap();
            let media = elsewhere.path().join(second.0);
            export(&media, &second.1);
            let after = review(journal, &media, SECOND);
            assert_eq!(
                (&after["entries"], &after["ready"]),
                (&json!(0), &json!(false))
            );
        }
        assert_eq!(connection_segments(journal).len(), 2);
        assert_eq!(holds(journal, SECRET), Vec::<PathBuf>::new());
        assert_eq!(holds(journal, "90000001"), Vec::<PathBuf>::new());
        orders.push(texts(journal));
    }
    assert_eq!(orders[0], orders[1]);
    let all = orders[0].concat();
    for once in ["Alder", "Lovely harbour", "Tide talk", "Ines Vale"] {
        assert_eq!(all.matches(once).count(), 1, "{once}: {all}");
    }
}

#[test]
fn connections_are_never_thought_about_and_leave_a_finished_day_finished() {
    let tmp = tempfile::tempdir().unwrap();
    let journal = tmp.path();
    // The day two people were added, and one with a comment and a connection.
    let (quiet, busy) = ("20230105", "20230207");
    for day in [quiet, busy] {
        fs::create_dir_all(journal.join("chronicle").join(day)).unwrap();
        bump_stream_marker(journal, day).unwrap();
    }
    let marker = |day: &str| {
        format!(
            "{:?}",
            read_health_marker(journal, day, HealthMarkerKind::Stream).unwrap()
        )
    };
    let (quiet_before, busy_before) = (marker(quiet), marker(busy));
    let size = bring_in(journal, FIRST, COMPLETE, &complete());
    // The comment, the profile and the event are all there is to think about.
    assert_eq!(size["estimated_thoughts"], 3, "{size}");
    for dir in connection_segments(journal) {
        assert!(solstone_core_segment::is_deterministic_dir(&dir));
        assert!(dir.join(CONNECTIONS_FILE).is_file());
    }
    assert_eq!(marker(quiet), quiet_before);
    assert_ne!(marker(busy), busy_before);
    // Nor is any of it left owing, which would read as unfinished for good.
    let owed = solstone_core_import::thinking::read(journal).unwrap();
    assert!(owed.unreadable.is_empty());
    let [owed] = &owed.imports[..] else {
        panic!("{:?}", owed.imports)
    };
    assert_eq!(owed.segments.len(), 3, "{owed:?}");
    assert!(owed.segments.iter().all(|at| at.segment != "120000_299"));
    assert!(!owed.days.contains(quiet) && owed.days.contains(busy));

    let item = delete_import(journal, FIRST);
    for dir in segments(journal, STREAM) {
        assert_eq!(
            solstone_core_segment::is_deterministic_dir(&dir),
            dir.ends_with("120000_299"),
            "{}",
            dir.display()
        );
    }
    assert_eq!(marker(quiet), quiet_before);
    recover(journal, &item);
    assert_eq!(marker(quiet), quiet_before);
    let dir = connection_segments(journal).remove(0);
    let item = delete_segment(journal, &dir);
    assert_eq!(marker(quiet), quiet_before);
    recover(journal, &item);
    assert_eq!(marker(quiet), quiet_before);
}

#[test]
fn a_persons_fact_comes_and_goes_with_its_import() {
    let tmp = tempfile::tempdir().unwrap();
    let journal = tmp.path();
    person(journal, "theo", "Theo Park");
    let identity = fs::read(journal.join("entities/theo/entity.json")).unwrap();
    let size = bring_in(journal, FIRST, BASIC, &basic());
    assert!(
        size["review_lines"]
            .to_string()
            .contains("full name as a connection: 1"),
        "{size}"
    );
    let fact = linkedin::fact(journal, "theo").unwrap().unwrap();
    assert_eq!(fact.connection.company, "Fen & Co");
    assert_eq!(fact.connection.exported, "20261201");
    assert_eq!(
        (fact.day.as_str(), fact.segment.as_str()),
        ("20230105", "120000_299")
    );

    let dir = connection_segments(journal).remove(0);
    let item = delete_segment(journal, &dir);
    assert!(!known(journal));
    recover(journal, &item);
    assert!(known(journal));

    let item = delete_import(journal, FIRST);
    assert!(!known(journal));
    recover(journal, &item);
    assert!(known(journal));

    assert!(linkedin::not_them(journal, "theo").unwrap());
    let item = delete_import(journal, FIRST);
    recover(journal, &item);
    assert!(
        !known(journal),
        "the answer outlives a delete and a restore"
    );
    assert!(search_finds(journal, "Ines"));
    let item = delete_import(journal, FIRST);
    erase(journal, &item);
    for gone in ["theo-park", "Ines", "ines-vale", "Fen & Co"] {
        assert_eq!(holds(journal, gone), Vec::<PathBuf>::new(), "{gone}");
    }
    bring_in(journal, SECOND, BASIC, &basic());
    assert!(known(journal), "an erase takes the answer with it");
    assert_eq!(
        fs::read(journal.join("entities/theo/entity.json")).unwrap(),
        identity
    );
    assert_eq!(
        fs::read_dir(journal.join("entities/theo")).unwrap().count(),
        1
    );
}

#[test]
fn an_erased_day_of_connections_leaves_no_name_and_stays_gone() {
    let tmp = tempfile::tempdir().unwrap();
    let journal = tmp.path();
    bring_in(journal, FIRST, BASIC, &basic());
    let dir = connection_segments(journal).remove(0);
    let item = delete_segment(journal, &dir);
    erase(journal, &item);
    let nothing_left = || {
        for gone in ["Theo", "theo-park", "Ines", "ines-vale", "Fen & Co"] {
            assert_eq!(holds(journal, gone), Vec::<PathBuf>::new(), "{gone}");
        }
    };
    nothing_left();
    let again = tempfile::tempdir().unwrap();
    let media = again.path().join(COMPLETE);
    export(&media, &basic());
    assert_eq!(review(journal, &media, SECOND)["entries"], 0);
    bring_in(journal, SECOND, COMPLETE, &complete());
    nothing_left();
}

#[test]
fn erasing_an_old_import_keeps_an_answer_a_newer_one_still_needs() {
    let tmp = tempfile::tempdir().unwrap();
    let journal = tmp.path();
    person(journal, "theo", "Theo Park");
    bring_in(journal, FIRST, BASIC, &basic());
    assert!(linkedin::not_them(journal, "theo").unwrap());
    let old = delete_import(journal, FIRST);
    bring_in(journal, SECOND, BASIC, &basic());
    assert!(!known(journal));
    erase(journal, &old);
    assert!(!known(journal), "the newer import still holds them");
    // One in the trash can come back, so it counts too.
    let newer = delete_import(journal, SECOND);
    bring_in(journal, THIRD, BASIC, &basic());
    let last = delete_import(journal, THIRD);
    erase(journal, &last);
    recover(journal, &newer);
    assert!(!known(journal), "a restored import still holds them");
    let newer = delete_import(journal, SECOND);
    erase(journal, &newer);
    bring_in(journal, FOURTH, BASIC, &basic());
    assert!(known(journal));
}

/// A post's address carries the time it was made.
fn post(text: &str) -> String {
    let at: jiff::Timestamp = format!("{}Z", text.replace(' ', "T")).parse().unwrap();
    format!(
        "https://www.linkedin.com/feed/update/urn%3Ali%3Ashare%3A{}",
        ((at.as_second() * 1000 + 400) << 22) | 77
    )
}

#[test]
fn a_later_export_adds_only_what_is_new_and_counts_what_was_edited() {
    let tmp = tempfile::tempdir().unwrap();
    let journal = tmp.path();
    let old = post("2024-03-05 16:20:00");
    let shares = |first: &str, more: &str| {
        format!(
            "Date,ShareLink,ShareCommentary,SharedUrl,MediaUrl,Visibility\n\
             2024-03-05 16:20:00,{old},{first},,,MEMBER_NETWORK\n{more}"
        )
    };
    let comments = |first: &str, more: &str| {
        format!("Date,Link,Message\n2024-04-05 12:00:00,{old},{first}\n{more}")
    };
    let connections = |rows: &str| format!("First Name,Last Name,URL,Connected On\n{rows}");
    let theo = "https://www.linkedin.com/in/theo-park";
    let ines = "https://www.linkedin.com/in/ines-vale";
    let first = [
        shares("Shipping day!", ""),
        comments("Lovely harbour", ""),
        connections(&format!(
            "Theo,Park,{theo},05 Jan 2023\nInes,Vale,{ines},05 Jan 2023\n"
        )),
    ];
    let new = post("2026-11-02 18:00:00");
    let later = [
        shares(
            "Shipping day (edited)",
            &format!("2026-11-02 18:00:00,{new},A new post,,,MEMBER_NETWORK\n"),
        ),
        comments(
            "Lovely harbour (edited)",
            "2026-11-03 07:00:00,,A new comment\n",
        ),
        // One address changed, and someone else of the same name and day.
        connections(&format!(
            "Theo,Park,{theo}-2,05 Jan 2023\nInes,Vale,{ines},05 Jan 2023\n\
             Ines,Vale,{ines}-other,05 Jan 2023\n"
        )),
    ];
    fn files(texts: &[String; 3]) -> Vec<(&'static str, &str)> {
        ["Shares.csv", "Comments.csv", "Connections.csv"]
            .into_iter()
            .zip(texts.iter().map(String::as_str))
            .collect()
    }
    person(journal, "ines", "Ines Vale");
    let ines_known = || linkedin::fact(journal, "ines").unwrap().is_some();
    let size = bring_in(journal, FIRST, BASIC, &files(&first));
    assert_eq!(size["entries"], 4, "{size}");
    assert!(ines_known());
    let size = bring_in(journal, SECOND, COMPLETE, &files(&later));
    assert_eq!(size["entries"], 3, "{size}");
    let lines = size["review_lines"].to_string();
    for line in [
        "new LinkedIn connections: 1",
        "edited since you first brought them in, kept as they were: 2",
    ] {
        assert!(lines.contains(line), "{line} in {lines}");
    }
    assert!(!ines_known(), "two people have that name now");
    let kept = texts(journal).join("\n");
    assert!(kept.contains("Shipping day!") && !kept.contains("(edited)"));
}

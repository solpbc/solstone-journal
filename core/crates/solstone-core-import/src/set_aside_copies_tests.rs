// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What a restore set aside goes when its recording is erased for good, through
//! the kinds the trash really runs with.

use std::time::{Duration, SystemTime};

use jiff::Timestamp;
use solstone_core_journal_io::media::digest_reader;
use solstone_core_removals::{Event, history};
use solstone_core_retention::original_trash::trash_originals;
use solstone_core_retention::receipt::Target;
use solstone_core_trash::{State, TRASH_DIR};

use super::*;

const DAY: &str = "20260801";
const DIR: &str = "090000_300";
const RECORDING: &str = "chronicle/20260801/camera/090000_300";
const SOUND: &[u8] = b"sound";
const EARLIER: i64 = -3600;
const LATER: i64 = 3600;

/// A journal with one recording from no import, and its two originals.
fn recorded() -> TempDir {
    let root = journal(&[FIRST, LAST]);
    write(root.path(), &format!("{RECORDING}/audio.flac"), SOUND);
    write(root.path(), &format!("{RECORDING}/screen.webm"), b"screen");
    root
}

/// What a restore called the folder numbered `number` that was at `place`.
fn kept(place: &str, number: u32) -> String {
    format!("health/offload/{place}tmp-offload-{number:032x}.wedged-1792000000")
}

/// An original an approval had moved aside `after` seconds from now, kept.
fn original(root: &Path, place: &str, number: u32, source: &str, name: &str, after: i64) -> String {
    let folder = kept(place, number);
    let digest = digest_reader(&mut &SOUND[..]).unwrap();
    let record = json!({"version": 1, "source": source, "name": name, "digest": digest});
    write(
        root,
        &format!("{folder}/removal-record"),
        record.to_string().as_bytes(),
    );
    write(root, &format!("{folder}/removal-original"), SOUND);
    let step = Duration::from_secs(after.unsigned_abs());
    let now = SystemTime::now();
    fs::File::options()
        .write(true)
        .open(root.join(&folder).join("removal-record"))
        .unwrap()
        .set_modified(if after < 0 { now - step } else { now + step })
        .unwrap();
    folder
}

/// Which of `folders` are still in the journal. One that isn't is nowhere.
fn left<'f>(root: &Path, folders: &'f [String]) -> Vec<&'f str> {
    let trash = files_under(&root.join(TRASH_DIR));
    folders
        .iter()
        .filter(|folder| {
            let here = root.join(folder).is_dir();
            let name = folder.rsplit('/').next().unwrap();
            assert!(
                here || !trash.iter().any(|path| path.contains(name)),
                "{folder}: {trash:?}"
            );
            here
        })
        .map(String::as_str)
        .collect()
}

fn files_under(folder: &Path) -> Vec<String> {
    let mut found = Vec::new();
    for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
        found.push(entry.path().display().to_string());
        found.extend(files_under(&entry.path()));
    }
    found
}

fn release(root: &Path, files: &[&str]) -> Item {
    trash_originals(
        root,
        &Target {
            day: DAY.into(),
            stream: "camera".into(),
            dir: DIR.into(),
        },
        files.iter().map(|&file| file.to_owned()).collect(),
        Action::OriginalsRelease,
        surface(),
        &|| Ok(()),
    )
    .unwrap()
}

#[test]
fn a_recording_takes_the_originals_that_name_it() {
    for (path, place) in [
        (RECORDING, "20260801.camera."),
        // Made by an import, in a stream with a dot in its name.
        (FIRST, "20260801.import.audio."),
        // In the first stream, which has no folder of its own.
        ("chronicle/20260801/090000_300", "20260801."),
    ] {
        let journal = recorded();
        let root = journal.path();
        write(root, "chronicle/20260801/090000_300/audio.flac", SOUND);
        let ours = original(root, place, 1, DIR, "audio.flac", EARLIER);
        let others = [
            original(root, place, 2, "100000_300", "audio.flac", EARLIER),
            original(root, "20260802.camera.", 3, DIR, "audio.flac", EARLIER),
            original(root, "20260801.desk.", 4, DIR, "audio.flac", EARLIER),
            // Moved aside after this recording was deleted, so it is a later one's.
            original(root, place, 5, DIR, "audio.flac", LATER),
            // Nothing says where it was.
            original(root, "", 6, DIR, "audio.flac", EARLIER),
        ];
        let (day, stream, dir) = solstone_core_retention::layout::parse_segment_rel(path).unwrap();
        let (item, took) = trash_segment(
            root,
            &NoIndex,
            &solstone_core_retention::made_from::NothingMade,
            Unit::Segment {
                day,
                stream,
                segment: dir,
            },
            path.to_owned(),
            Action::SegmentDelete,
            surface(),
        )
        .unwrap();
        assert_eq!(took, None);
        assert!(
            root.join(&ours).is_dir(),
            "waiting in the trash isn't erased"
        );
        erase(root, &item.id);
        assert_eq!(left(root, &[ours]), Vec::<&str>::new(), "{path}");
        assert_eq!(left(root, &others), others, "{path}");
    }
}

#[test]
fn what_isnt_plainly_the_recordings_stays() {
    let journal = recorded();
    let root = journal.path();
    let place = "20260801.camera.";
    let more = original(root, place, 1, DIR, "audio.flac", EARLIER);
    write(root, &format!("{more}/another"), b"file");
    let unreadable = original(root, place, 2, DIR, "audio.flac", EARLIER);
    write(
        root,
        &format!("{unreadable}/removal-record"),
        b"{\"version\":1,",
    );
    let path = original(root, place, 3, DIR, "../090000_300/audio.flac", EARLIER);
    let around = format!("{DIR}/../{DIR}");
    let source = original(root, place, 8, &around, "audio.flac", EARLIER);
    let newer = original(root, place, 9, DIR, "audio.flac", EARLIER);
    let record = fs::read_to_string(root.join(&newer).join("removal-record")).unwrap();
    let record = record.replace("\"version\":1", "\"version\":2");
    write(root, &format!("{newer}/removal-record"), record.as_bytes());
    let alone = kept(place, 4);
    write(root, &format!("{alone}/removal-record"), b"{}");
    let download = kept(place, 5);
    write(root, &format!("{download}/audio.flac"), SOUND);
    let folder = kept(place, 6);
    write(root, &format!("{folder}/removal-original/x"), SOUND);
    // Not a name a restore gives.
    let named = original(root, place, 7, DIR, "audio.flac", EARLIER);
    let renamed = named.replace(".wedged-1792000000", ".wedged-1792000000-old");
    fs::rename(root.join(&named), root.join(&renamed)).unwrap();
    let another = kept("", 10).replace("tmp-offload-0", "tmp-offload-x");
    write(root, &format!("{another}/audio.flac"), SOUND);
    // The offload record's own cut lines, which turning off a backup waits for.
    let cut = "health/offload/20260801.wedged-1792000000-cut.txt";
    write(root, cut, b"{\"half a line");
    let (item, _) = delete(root, RECORDING);
    erase(root, &item.id);
    let all = [
        more, unreadable, path, source, newer, alone, download, folder, renamed, another,
    ];
    assert_eq!(left(root, &all), all);
    assert!(root.join(cut).is_file());
}

#[test]
fn an_original_takes_its_own_copy_and_leaves_its_recordings_others() {
    let journal = recorded();
    let root = journal.path();
    let place = "20260801.camera.";
    let ours = original(root, place, 1, DIR, "audio.flac", EARLIER);
    let other = original(root, place, 2, DIR, "screen.webm", EARLIER);
    // It isn't what its own record says, so it isn't what was erased either.
    let changed = original(root, place, 3, DIR, "audio.flac", EARLIER);
    write(root, &format!("{changed}/removal-original"), b"noise");
    let released = release(root, &["audio.flac"]);
    erase(root, &released.id);
    assert_eq!(left(root, &[ours]), Vec::<&str>::new());
    assert_eq!(left(root, std::slice::from_ref(&changed)), [&changed]);
    // The file at this name is not the one the record was written for.
    let released = release(root, &["screen.webm"]);
    erase(root, &released.id);
    assert_eq!(left(root, std::slice::from_ref(&other)), [&other]);
    // The recording it names is still the owner's to erase.
    let (item, _) = delete(root, RECORDING);
    erase(root, &item.id);
    assert_eq!(left(root, &[other, changed]), Vec::<&str>::new());
}

#[test]
fn a_copy_stays_while_the_trash_can_still_bring_its_original_back() {
    let journal = recorded();
    let root = journal.path();
    let ours = original(root, "20260801.camera.", 1, DIR, "audio.flac", EARLIER);
    let (first, _) = delete(root, RECORDING);
    // It arrives again and is deleted again.
    fs::remove_dir_all(root.join(RECORDING)).unwrap();
    write(root, &format!("{RECORDING}/audio.flac"), SOUND);
    let (second, _) = delete(root, RECORDING);
    erase(root, &first.id);
    assert_eq!(left(root, std::slice::from_ref(&ours)), [&ours]);
    erase(root, &second.id);
    assert_eq!(left(root, &[ours]), Vec::<&str>::new());
}

#[test]
fn a_copy_stays_while_its_recording_is_here_again() {
    let journal = recorded();
    let root = journal.path();
    let ours = original(root, "20260801.camera.", 1, DIR, "audio.flac", EARLIER);
    let (item, _) = delete(root, RECORDING);
    fs::remove_dir_all(root.join(RECORDING)).unwrap();
    write(root, &format!("{RECORDING}/audio.flac"), SOUND);
    erase(root, &item.id);
    assert_eq!(left(root, std::slice::from_ref(&ours)), [&ours]);
}

#[test]
fn an_older_recording_in_the_trash_doesnt_hold_a_later_ones_copy() {
    let journal = recorded();
    let root = journal.path();
    let (first, _) = delete(root, RECORDING);
    fs::remove_dir_all(root.join(RECORDING)).unwrap();
    write(root, &format!("{RECORDING}/audio.flac"), SOUND);
    std::thread::sleep(Duration::from_millis(5));
    let ours = original(root, "20260801.camera.", 1, DIR, "audio.flac", 0);
    std::thread::sleep(Duration::from_millis(5));
    let (second, _) = delete(root, RECORDING);
    erase(root, &second.id);
    assert_eq!(left(root, &[ours]), Vec::<&str>::new());
    assert!(
        solstone_core_trash::item(root, &first.id)
            .unwrap()
            .is_some()
    );
}

#[test]
fn a_copy_stays_while_its_original_waits_by_itself() {
    let journal = recorded();
    let root = journal.path();
    let ours = original(root, "20260801.camera.", 1, DIR, "audio.flac", EARLIER);
    let released = release(root, &["audio.flac"]);
    let (item, _) = delete(root, RECORDING);
    erase(root, &item.id);
    assert_eq!(left(root, std::slice::from_ref(&ours)), [&ours]);
    erase(root, &released.id);
    assert_eq!(left(root, &[ours]), Vec::<&str>::new());
}

/// Items that say they hold an original of that name, and hold another one.
#[test]
fn an_original_let_go_of_by_itself_is_told_by_what_is_in_it() {
    // Another file took its name, and was let go of too.
    let journal = recorded();
    let root = journal.path();
    let ours = original(root, "20260801.camera.", 1, DIR, "audio.flac", EARLIER);
    let first = release(root, &["audio.flac"]);
    write(root, &format!("{RECORDING}/audio.flac"), b"noise");
    let second = release(root, &["audio.flac"]);
    let kept = std::slice::from_ref(&ours);
    erase(root, &second.id);
    assert_eq!(left(root, kept), [&ours]);
    write(root, &format!("{RECORDING}/audio.flac"), b"noise");
    release(root, &["audio.flac"]);
    erase(root, &first.id);
    assert_eq!(left(root, kept), Vec::<&str>::new());

    // Its recording was deleted after it, so without it.
    for contents in [SOUND, b"noise"] {
        let journal = recorded();
        let root = journal.path();
        write(root, &format!("{RECORDING}/audio.flac"), contents);
        let ours = original(root, "20260801.camera.", 1, DIR, "audio.flac", EARLIER);
        let released = release(root, &["audio.flac"]);
        let (item, _) = delete(root, RECORDING);
        erase(root, &released.id);
        let gone = contents == SOUND;
        assert_eq!(left(root, std::slice::from_ref(&ours)).is_empty(), gone);
        erase(root, &item.id);
        assert_eq!(left(root, &[ours]), Vec::<&str>::new());
    }

    // It came back before its recording was deleted, so that has it too.
    let journal = recorded();
    let root = journal.path();
    let ours = original(root, "20260801.camera.", 1, DIR, "audio.flac", EARLIER);
    let released = release(root, &["audio.flac"]);
    write(root, &format!("{RECORDING}/audio.flac"), SOUND);
    delete(root, RECORDING);
    erase(root, &released.id);
    assert_eq!(left(root, std::slice::from_ref(&ours)), [&ours]);
}

/// Two erases can run at once, and neither can bring the original back.
#[test]
fn another_item_being_erased_doesnt_hold_a_copy() {
    let journal = recorded();
    let root = journal.path();
    let ours = original(root, "20260801.camera.", 1, DIR, "audio.flac", EARLIER);
    let (first, _) = delete(root, RECORDING);
    fs::remove_dir_all(root.join(RECORDING)).unwrap();
    write(root, &format!("{RECORDING}/audio.flac"), SOUND);
    let (second, _) = delete(root, RECORDING);
    let record = format!("{TRASH_DIR}/{}/item.json", first.id);
    let mut other: Value = serde_json::from_slice(&fs::read(root.join(&record)).unwrap()).unwrap();
    other["state"] = json!("erasing");
    write(root, &record, other.to_string().as_bytes());
    erase(root, &second.id);
    assert_eq!(left(root, &[ours]), Vec::<&str>::new());
}

#[cfg(unix)]
#[test]
fn nothing_says_erased_while_a_copy_is_still_in_the_trash() {
    use std::os::unix::fs::PermissionsExt as _;

    let journal = recorded();
    let root = journal.path();
    let (item, _) = delete(root, RECORDING);
    let shut = root.join(format!("{TRASH_DIR}/{}/displaced/shut", item.id));
    write(&shut, "copy", SOUND);
    let mode = |mode| fs::set_permissions(&shut, fs::Permissions::from_mode(mode)).unwrap();
    mode(0o500);
    let erased = || {
        let entries = history(root, 100).unwrap().entries;
        entries.iter().any(|entry| entry.event == Event::Erased)
    };
    crate::trash_kinds::with_kinds(root, |kinds| {
        solstone_core_trash::erase(root, kinds, &item.id, Action::Erase, surface())
    })
    .unwrap_err();
    assert!(!erased());
    mode(0o700);
    let swept = crate::trash_kinds::sweep(root, Timestamp::now());
    assert!(swept.failed.is_empty(), "{:?}", swept.failed);
    assert!(erased());
    assert!(!shut.exists());
}

#[test]
fn a_copy_stays_when_the_trash_or_its_recording_cant_be_read() {
    let journal = recorded();
    let root = journal.path();
    let ours = original(root, "20260801.camera.", 1, DIR, "audio.flac", EARLIER);
    let (item, _) = delete(root, RECORDING);
    write(root, &format!("{TRASH_DIR}/another/item.json"), b"{");
    erase(root, &item.id);
    assert_eq!(left(root, &[ours]).len(), 1);

    let journal = recorded();
    let root = journal.path();
    let ours = original(root, "20260801.camera.", 1, DIR, "audio.flac", EARLIER);
    let released = release(root, &["audio.flac"]);
    fs::remove_dir_all(root.join(RECORDING)).unwrap();
    write(root, RECORDING, b"no folder");
    erase(root, &released.id);
    assert_eq!(left(root, &[ours]).len(), 1);
}

#[test]
fn what_a_system_leaves_in_a_folder_doesnt_hold_it() {
    let journal = recorded();
    let root = journal.path();
    let folders = [
        original(root, "20260801.camera.", 1, DIR, "audio.flac", EARLIER),
        kept("", 2),
    ];
    write(root, &format!("{}/audio.flac", folders[1]), SOUND);
    for folder in &folders {
        write(root, &format!("{folder}/.DS_Store"), b"view");
        write(root, &format!("{folder}/._audio.flac"), b"more");
        write(root, &format!("{folder}/Thumbs.db"), b"small");
    }
    let (item, _) = delete(root, RECORDING);
    erase(root, &item.id);
    assert!(left(root, &folders).is_empty());
}

#[test]
fn another_original_in_the_trash_doesnt_hold_a_copy() {
    let journal = recorded();
    let root = journal.path();
    let ours = original(root, "20260801.camera.", 1, DIR, "audio.flac", EARLIER);
    release(root, &["screen.webm"]);
    let (item, _) = delete(root, RECORDING);
    erase(root, &item.id);
    assert_eq!(left(root, &[ours]), Vec::<&str>::new());
}

#[test]
fn a_copy_that_names_nothing_goes_by_name_and_contents() {
    for by_original in [false, true] {
        let journal = recorded();
        let root = journal.path();
        let same = kept("", 1);
        write(root, &format!("{same}/audio.flac"), SOUND);
        let another_name = kept("", 2);
        write(root, &format!("{another_name}/b.flac"), SOUND);
        let other_contents = kept("", 3);
        write(root, &format!("{other_contents}/audio.flac"), b"other");
        let more = kept("", 4);
        write(root, &format!("{more}/audio.flac"), SOUND);
        write(root, &format!("{more}/screen.webm"), b"screen");
        let longer = kept("", 5);
        write(root, &format!("{longer}/audio.flac"), b"sound and more");
        let empty = kept("", 6);
        fs::create_dir_all(root.join(&empty)).unwrap();
        let item = if by_original {
            release(root, &["audio.flac"])
        } else {
            delete(root, RECORDING).0
        };
        erase(root, &item.id);
        assert_eq!(left(root, &[same]), Vec::<&str>::new());
        let others = [another_name, other_contents, more, longer, empty];
        assert_eq!(left(root, &others), others);
    }
}

#[test]
fn an_import_takes_the_copies_of_every_recording_it_made() {
    let journal = journal(&[FIRST, LAST]);
    let root = journal.path();
    let place = "20260801.import.audio.";
    let first = original(root, place, 1, "090000_300", "audio.flac", EARLIER);
    let last = original(root, place, 2, "090500_300", "audio.flac", EARLIER);
    let (_, took) = delete(root, FIRST);
    assert_eq!(took, None);
    // Deleting the last one deletes the import, and erasing the import erases
    // what was deleted from it before.
    let (import, took) = delete(root, LAST);
    assert_eq!(took.as_deref(), Some(ID));
    erase(root, &import.id);
    assert!(left(root, &[first, last]).is_empty());
}

/// An import can hold one file of its own in an hour it shares.
#[test]
fn an_imports_own_file_leaves_the_rest_of_its_hour() {
    let journal = journal(&[FIRST, LAST]);
    let root = journal.path();
    let hour = "chronicle/20260801/import.ics/110000_300";
    let own = format!("{hour}/calendar_{OTHER}.jsonl");
    let place = "20260801.import.ics.";
    let other = original(root, place, 1, "110000_300", "audio.flac", EARLIER);
    write(
        root,
        &format!("{TRASH_DIR}/item/item.json"),
        json!({"schema": 1, "id": "item", "state": "trashed",
            "unit": Unit::Import { source: "ics".into(), id: OTHER.into() },
            "action": "import_delete", "surface": "web", "page": "import",
            "trashed_at": Timestamp::now().to_string(),
            "erase_at": "2126-11-09T00:00:00.000Z", "paths": [own], "bytes": 1})
        .to_string()
        .as_bytes(),
    );
    write(root, &format!("{TRASH_DIR}/item/files/{own}"), b"{}\n");
    erase(root, "item");
    assert_eq!(left(root, std::slice::from_ref(&other)), [&other]);
}

#[test]
fn an_erase_that_cant_take_a_copy_finishes_on_the_next_sweep() {
    let journal = recorded();
    let root = journal.path();
    let place = "20260801.camera.";
    let folders = [
        original(root, place, 1, DIR, "audio.flac", EARLIER),
        original(root, place, 2, DIR, "screen.webm", EARLIER),
    ];
    let (item, _) = delete(root, RECORDING);
    let blocked = format!("{TRASH_DIR}/{}/displaced/{}", item.id, folders[1]);
    write(root, &blocked, b"in the way");
    crate::trash_kinds::with_kinds(root, |kinds| {
        solstone_core_trash::erase(root, kinds, &item.id, Action::Erase, surface())
    })
    .unwrap_err();
    // One had moved. It isn't erased, and nothing says it is: its own files
    // wait too.
    assert!(!root.join(&folders[0]).exists());
    let erased = || {
        history(root, 100)
            .unwrap()
            .entries
            .into_iter()
            .filter(|entry| entry.event == Event::Erased)
            .count()
    };
    assert_eq!(erased(), 0);
    let stopped = solstone_core_trash::item(root, &item.id).unwrap().unwrap();
    assert_eq!(stopped.state, State::Erasing);
    let own = format!("{TRASH_DIR}/{}/files/{RECORDING}/audio.flac", item.id);
    assert!(root.join(&own).is_file());
    assert!(root.join(&folders[1]).is_dir());
    fs::remove_file(root.join(&blocked)).unwrap();
    let swept = crate::trash_kinds::sweep(root, Timestamp::now());
    assert!(swept.failed.is_empty(), "{:?}", swept.failed);
    assert!(left(root, &folders).is_empty());
    assert!(!root.join(&own).exists());
    assert_eq!(erased(), 1);
}

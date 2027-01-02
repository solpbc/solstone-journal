// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Bringing a list into the workspace, and what's left of it after a crash.

use std::cell::{Cell, RefCell};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use solstone_core_bundles::{
    Entry, Handed, Pause, Problem, Rest, Room, Wait, WorkError, Workspace, new_id,
};
use solstone_core_journal_io::lease::{LeaseOptions, acquire_file_lease};
use tempfile::TempDir;

use crate::kit::{Bundle, MIB, SIBLING, gzip, limits, list_with, read_fixture, tar_of, zip_of};

/// Free space that the test decides, and a look at the workspace each time
/// it's asked for. That's at the start, and after every mark.
struct Asked<'a> {
    spare: Cell<i64>,
    then: Box<dyn Fn() + 'a>,
}

impl Asked<'_> {
    fn plenty() -> Self {
        Self::and(|| {})
    }
}

impl<'a> Asked<'a> {
    fn and(then: impl Fn() + 'a) -> Self {
        Self {
            spare: Cell::new(1 << 40),
            then: Box::new(then),
        }
    }
}

impl Room for Asked<'_> {
    fn spare(&self) -> io::Result<i64> {
        (self.then)();
        Ok(self.spare.get())
    }
}

fn open<'a>(journal: &TempDir, room: &'a dyn Room) -> Workspace<'a> {
    Workspace::new(journal.path(), room, Arc::default()).saving_every(Duration::ZERO)
}

fn folder(journal: &TempDir, id: &str) -> PathBuf {
    journal.path().join("bundles/.workspace").join(id)
}

fn only(journal: &TempDir) -> PathBuf {
    let bundles = open(journal, &Asked::plenty()).list().unwrap();
    let [bundle] = &bundles[..] else {
        panic!("{} bundles", bundles.len())
    };
    folder(journal, &bundle.id)
}

fn entries(folder: &Path) -> Vec<Entry> {
    let lines = std::fs::read_to_string(folder.join("entries.jsonl")).unwrap();
    lines
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

/// Nothing in these is read for its text, so that there's a mark after each.
fn mixed() -> Bundle {
    let inner = zip_of(&[("a.bin", b"a"), ("b.bin", b"b")]);
    let tar = tar_of(&[
        ("inner.zip", &inner),
        ("c.bin", b"c"),
        ("again.zip", &inner),
    ]);
    Bundle::new(&[
        // Nothing reads these, so there's a mark after each, however busy the
        // computer is.
        ("01.bin", b"any"),
        ("02.bin", b"any"),
        ("03.bin", b"any"),
        ("04.bin", b"any"),
        ("05.bin", b"any"),
        ("06.bin", b"any"),
        ("07.bin", b"any"),
        ("1.bin", b"one"),
        ("2.tar.gz", &gzip(&tar)),
        ("3.zip", &read_fixture("infozip.zip")),
        ("folder/4.zip", &inner),
        ("folder/kinds.zip", &read_fixture("kinds.zip")),
        ("folder/5.bin", b"five"),
    ])
}

fn paused(folder: &Path) {
    let path = folder.join("job.json");
    let job = std::fs::read_to_string(&path).unwrap();
    let listed = r#""rest":{"state":"listed"}"#;
    assert!(job.contains(listed));
    let job = job.replace(listed, r#""rest":{"state":"paused","reason":"stopped"}"#);
    std::fs::write(path, job).unwrap();
}

#[test]
fn the_list_is_what_the_readers_say() {
    let (journal, bundle) = (tempfile::tempdir().unwrap(), mixed());
    let direct = list_with(&bundle.source(), limits());
    let room = Asked::plenty();
    let workspace = open(&journal, &room);
    let shown = workspace
        .add(&[bundle.folder.path().into()], None, false)
        .unwrap();
    assert_eq!(shown.rest, Rest::Listed);
    let folder = folder(&journal, &shown.id);
    assert_eq!(entries(&folder), direct.entries);
    // Only what's meant to stay.
    let mut names: Vec<_> = std::fs::read_dir(&folder)
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    names.sort();
    let meant = [
        "entries.jsonl",
        "insides",
        "job.json",
        "mark.json",
        "previews",
        "reading",
    ];
    assert_eq!(names, meant);
    let top = direct.entries.iter().filter(|entry| entry.parent.is_none());
    let bytes: u64 = top.filter_map(|entry| entry.size).sum();
    assert_eq!(
        (shown.counts.entries, shown.counts.bytes),
        (direct.entries.len() as u64, bytes)
    );
    let again = workspace.resume(&shown.id);
    assert!(matches!(again, Err(WorkError::AlreadyListed)));
    #[cfg(unix)]
    for name in [""].iter().chain(&meant) {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(folder.join(name))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o077, 0, "{name}");
    }
}

/// What can't be read right now is nothing to somebody who only looks. Whoever
/// changes it would lose what's in it.
#[cfg(unix)]
#[test]
fn what_cannot_be_read_is_not_written_over() {
    let journal = tempfile::tempdir().unwrap();
    let room = Asked::plenty();
    let workspace = open(&journal, &room);
    let only = journal.path().join("bundles/.workspace/only.json");
    std::fs::create_dir_all(only.parent().unwrap()).unwrap();
    let look = || workspace.kept::<Vec<u64>>("only.json").unwrap();
    let change = || workspace.kept_to_change::<Vec<u64>>("only.json");
    assert_eq!((look(), change().unwrap()), (vec![], vec![]));
    workspace.keep("only.json", &[1, 2]).unwrap();
    assert_eq!((look(), change().unwrap()), (vec![1, 2], vec![1, 2]));
    // Whatever it says, it can't be anything of ours any more.
    std::fs::write(&only, "{").unwrap();
    assert_eq!((look(), change().unwrap()), (vec![], vec![]));
    std::fs::remove_file(&only).unwrap();
    std::os::unix::fs::symlink(&only, &only).unwrap();
    assert!(look().is_empty() && change().is_err());
}

/// Each mark there ever was, with the entries as they can be at that moment:
/// all there, or with some of what came after, down to half a line.
#[test]
fn a_crash_at_any_moment_changes_nothing() {
    let (journal, bundle) = (tempfile::tempdir().unwrap(), mixed());
    let marks = RefCell::new(Vec::new());
    let room = Asked::and(|| {
        let folder = only(&journal);
        if let Ok(mark) = std::fs::read(folder.join("mark.json")) {
            // What a mark counts is on the disk before the mark is.
            let length = |name: &str| std::fs::read(folder.join(name)).unwrap().len();
            let insides = ["insides", "previews"].map(length);
            marks
                .borrow_mut()
                .push((mark, length("entries.jsonl"), insides));
        }
    });
    let source = [bundle.folder.path().into()];
    let shown = open(&journal, &room).add(&source, None, false).unwrap();
    let folder = folder(&journal, &shown.id);
    let whole = std::fs::read(folder.join("entries.jsonl")).unwrap();
    let found = ["insides", "previews"].map(|name| std::fs::read(folder.join(name)).unwrap());
    assert!(found.iter().all(|found| !found.is_empty()));
    let marks = marks.borrow();
    assert!(marks.len() > 7, "{}", marks.len());
    let plenty = Asked::plenty();
    let resume = |mark: Option<&[u8]>, entries: &[u8]| {
        paused(&folder);
        std::fs::write(folder.join("entries.jsonl"), entries).unwrap();
        match mark {
            Some(mark) => std::fs::write(folder.join("mark.json"), mark).unwrap(),
            None => std::fs::remove_file(folder.join("mark.json")).unwrap(),
        }
        std::fs::create_dir_all(folder.join("scratch/left")).unwrap();
        let again = Workspace::new(journal.path(), &plenty, Arc::default());
        let done = again.resume(&shown.id).unwrap();
        assert_eq!(
            (done.rest, done.counts),
            (Rest::Listed, shown.counts.clone())
        );
        assert!(std::fs::read(folder.join("entries.jsonl")).unwrap() == whole);
        for (name, found) in ["insides", "previews"].iter().zip(&found) {
            assert!(
                std::fs::read(folder.join(name)).unwrap() == *found,
                "{name}"
            );
        }
        assert!(!folder.join("scratch").exists());
    };
    for (mark, length, lengths) in marks.iter() {
        // What was found is cut off at any point too, before the mark or after.
        for (n, name) in ["insides", "previews"].iter().enumerate() {
            let (length, all) = (lengths[n], &found[n]);
            for end in [length, length + 1, length + 90, length.saturating_sub(1)] {
                std::fs::write(folder.join(name), &all[..end.min(all.len())]).unwrap();
                resume(Some(mark), &whole);
            }
        }
        for more in [0, 1, 40, 700] {
            resume(Some(mark), &whole[..(length + more).min(whole.len())]);
        }
        let odd = [&whole[..*length], &[0; 300]].concat();
        resume(Some(mark), &odd);
        // None of these add up, so the list starts again.
        resume(Some(mark), &whole[..length - 1]);
        let mut zeros = whole[..*length].to_vec();
        zeros[length / 2..].fill(0);
        resume(Some(mark), &zeros);
        // Another size for a file, in as many digits.
        let text = std::str::from_utf8(&whole[..*length]).unwrap();
        let other = text.replacen(r#""size":3,"#, r#""size":4,"#, 1);
        assert_ne!(text, other);
        resume(Some(mark), other.as_bytes());
        let mark = String::from_utf8(mark.clone()).unwrap();
        resume(Some(&mark.as_bytes()[..mark.len() / 2]), &whole);
        resume(
            Some(mark.replace(r#""version":1"#, r#""version":2"#).as_bytes()),
            &whole,
        );
    }
    resume(None, &whole);
    resume(None, b"");
}

#[test]
fn stopping_and_carrying_on() {
    let (journal, bundle) = (tempfile::tempdir().unwrap(), mixed());
    let direct = list_with(&bundle.source(), limits());
    let stop = Arc::new(AtomicBool::new(true));
    let room = Asked::plenty();
    let workspace =
        || Workspace::new(journal.path(), &room, Arc::clone(&stop)).saving_every(Duration::ZERO);
    let shown = workspace()
        .add(&[bundle.folder.path().into()], None, false)
        .unwrap();
    assert_eq!(shown.rest, Rest::Paused(Pause::Stopped));
    // Now after every mark.
    let after = Asked::and(|| stop.store(true, Ordering::Relaxed));
    let mut turns = 0;
    loop {
        // The first time it's asked for is before the work begins.
        let asked = Cell::new(false);
        let once = Asked::and(|| {
            if asked.replace(true) {
                (after.then)();
            }
        });
        stop.store(false, Ordering::Relaxed);
        let workspace = Workspace::new(journal.path(), &once, Arc::clone(&stop));
        let shown = workspace
            .saving_every(Duration::ZERO)
            .resume(&shown.id)
            .unwrap();
        turns += 1;
        if shown.rest == Rest::Listed {
            break;
        }
        assert_eq!(shown.rest, Rest::Paused(Pause::Stopped));
    }
    assert!(turns > 7, "{turns}");
    assert_eq!(entries(&folder(&journal, &shown.id)), direct.entries);
}

/// Asked to end soon, it keeps all it has read, and every run gets further.
#[test]
fn ending_soon_loses_nothing() {
    let (journal, bundle) = (tempfile::tempdir().unwrap(), mixed());
    let direct = list_with(&bundle.source(), limits());
    let room = Asked::plenty();
    let soon = Arc::new(AtomicBool::new(true));
    // The marks would be far apart.
    let workspace = Workspace::new(journal.path(), &room, Arc::default()).ending_with(soon);
    let given = [bundle.folder.path().to_path_buf()];
    let shown = workspace.add(&given, None, false).unwrap();
    let length = || {
        let list = folder(&journal, &shown.id).join("entries.jsonl");
        std::fs::metadata(list).unwrap().len()
    };
    let (mut rest, mut before, mut turns) = (shown.rest.clone(), 0, 1);
    while rest != Rest::Listed {
        assert_eq!(rest, Rest::Paused(Pause::Stopped));
        assert!(length() > before, "{turns}");
        before = length();
        // Nothing comes after the mark that would have to be read again.
        let mark = folder(&journal, &shown.id).join("mark.json");
        let mark = std::fs::read(mark).unwrap();
        let mark: serde_json::Value = serde_json::from_slice(&mark).unwrap();
        assert_eq!(mark["length"], before);
        rest = workspace.resume(&shown.id).unwrap().rest;
        turns += 1;
    }
    assert!(turns > 7, "{turns}");
    assert_eq!(entries(&folder(&journal, &shown.id)), direct.entries);
}

#[test]
fn a_source_that_goes_or_isnt_the_same_one() {
    let (journal, bundle) = (tempfile::tempdir().unwrap(), mixed());
    let away = tempfile::tempdir().unwrap();
    let (here, there) = (bundle.folder.path(), away.path().join("drive"));
    let direct = list_with(&bundle.source(), limits());
    // It goes at each mark in turn, the last one included.
    for at in 1.. {
        let asked = Cell::new(0);
        let pull = Asked::and(|| {
            asked.set(asked.get() + 1);
            if asked.get() > at && !there.exists() {
                // Windows only does this once no file in it is open.
                let gone = std::fs::rename(here, &there);
                assert!(gone.is_ok() || cfg!(windows), "{gone:?}");
            }
        });
        let shown = open(&journal, &pull)
            .add(&[here.into()], None, false)
            .unwrap();
        // After the last mark, nothing needs it any more.
        if shown.rest == Rest::Listed {
            assert!(at > 7, "{at}");
            break;
        }
        assert_eq!(shown.rest, Rest::Waiting(Wait::SourceGone), "{at}");
        let folder = folder(&journal, &shown.id);
        let kept = || std::fs::read(folder.join("mark.json")).unwrap();
        let before = kept();
        let plenty = Asked::plenty();
        let resume = || open(&journal, &plenty).resume(&shown.id).unwrap().rest;
        assert_eq!(resume(), Rest::Waiting(Wait::SourceGone));
        // The empty folder it was mounted over, then another drive.
        std::fs::create_dir(here).unwrap();
        assert_eq!(resume(), Rest::Waiting(Wait::SourceChanged), "{at}");
        std::fs::write(here.join("9.bin"), "another").unwrap();
        std::fs::write(here.join("1.bin"), "another one").unwrap();
        assert_eq!(resume(), Rest::Waiting(Wait::SourceChanged), "{at}");
        assert!(kept() == before);
        std::fs::remove_dir_all(here).unwrap();
        std::fs::rename(&there, here).unwrap();
        assert_eq!(resume(), Rest::Listed);
        assert_eq!(entries(&folder), direct.entries);
        open(&journal, &plenty).stop(&shown.id).unwrap();
    }
}

/// Two drives handed over together. What they're in never goes.
#[test]
fn one_of_two_that_goes() {
    let (journal, around) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let path = |name: &str| around.path().join(name);
    let given = [path("1"), path("2")];
    for (folder, letters) in given.iter().zip(["ab", "cd"]) {
        std::fs::create_dir(folder).unwrap();
        for letter in letters.chars() {
            std::fs::write(folder.join(format!("{letter}.txt")), letter.to_string()).unwrap();
        }
    }
    let plenty = Asked::plenty();
    let whole = open(&journal, &plenty).add(&given, None, false).unwrap();
    assert_eq!((whole.rest, whole.counts.bytes), (Rest::Listed, 4));
    let entries_of = |id: &str| entries(&folder(&journal, id));
    // At the first mark, while the first one is being read.
    for gone in &given {
        let asked = Cell::new(0);
        let pull = Asked::and(|| {
            asked.set(asked.get() + 1);
            if asked.get() == 2 {
                std::fs::rename(gone, path("away")).unwrap();
            }
        });
        let shown = open(&journal, &pull).add(&given, None, false).unwrap();
        assert_eq!(shown.rest, Rest::Waiting(Wait::SourceGone));
        let resume = || open(&journal, &plenty).resume(&shown.id).unwrap().rest;
        assert_eq!(resume(), Rest::Waiting(Wait::SourceGone));
        std::fs::rename(path("away"), gone).unwrap();
        assert_eq!(resume(), Rest::Listed);
        assert_eq!(entries_of(&shown.id), entries_of(&whole.id));
    }
}

/// Before there was a mark, so nothing but the zip itself can say so.
#[test]
fn a_zip_that_was_moved_while_it_waited() {
    let (journal, bundle) = (tempfile::tempdir().unwrap(), mixed());
    let zip = bundle.folder.path().join("3.zip");
    let room = Asked::plenty();
    let stopped = Workspace::new(journal.path(), &room, Arc::new(AtomicBool::new(true)));
    let shown = stopped
        .add(std::slice::from_ref(&zip), None, false)
        .unwrap();
    assert_eq!(shown.rest, Rest::Paused(Pause::Stopped));
    assert!(!folder(&journal, &shown.id).join("mark.json").exists());
    let resume = || open(&journal, &room).resume(&shown.id).unwrap();
    let elsewhere = zip.with_extension("moved");
    std::fs::rename(&zip, &elsewhere).unwrap();
    assert_eq!(resume().rest, Rest::Waiting(Wait::SourceGone));
    std::fs::rename(&elsewhere, &zip).unwrap();
    let whole = resume();
    assert_eq!(whole.rest, Rest::Listed);
    assert!(whole.counts.entries > 1 && whole.counts.problems.is_empty());
}

/// The empty folder that a drive was mounted over isn't the drive.
#[test]
fn a_drive_that_isnt_mounted_any_more() {
    let (journal, bundle) = (tempfile::tempdir().unwrap(), mixed());
    let room = Asked::plenty();
    let source = std::fs::canonicalize(bundle.folder.path()).unwrap();
    // Stopped before the first mark, and after some of them.
    for marks in [0, 3] {
        let (asked, stop) = (Cell::new(0), Arc::new(AtomicBool::new(marks == 0)));
        let then = Asked::and(|| {
            asked.set(asked.get() + 1);
            if asked.get() == marks + 1 {
                stop.store(true, Ordering::Relaxed);
            }
        });
        let workspace = Workspace::new(journal.path(), &then, Arc::clone(&stop));
        let workspace = workspace.saving_every(Duration::ZERO);
        let shown = workspace
            .add(std::slice::from_ref(&source), None, false)
            .unwrap();
        assert_eq!(shown.rest, Rest::Paused(Pause::Stopped));
        // As if it had been a drive of its own when it was handed over.
        let job = folder(&journal, &shown.id).join("job.json");
        let mut said: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&job).unwrap()).unwrap();
        assert_eq!(said["drives"], serde_json::json!([]));
        said["drives"] = serde_json::json!([source]);
        std::fs::write(&job, said.to_string()).unwrap();
        let again = open(&journal, &room).resume(&shown.id).unwrap();
        assert_eq!(again.rest, Rest::Waiting(Wait::SourceGone));
        assert_eq!(again.counts, shown.counts);
        assert_eq!(shown.counts.entries > 0, marks > 0);
    }
}

/// Whoever asks for a bundle picks its id, so asking again changes nothing.
#[test]
fn taken_on_now_and_listed_later() {
    let journal = tempfile::tempdir().unwrap();
    let room = Asked::plenty();
    let workspace = open(&journal, &room);
    let bundle = mixed();
    let given = [bundle.folder.path().to_path_buf()];
    let id = new_id().unwrap();
    let names = |id: &str| std::fs::read_dir(folder(&journal, id)).unwrap().count();
    // What a crash right before the end of it leaves.
    let half = folder(&journal, &format!(".removing_{id}"));
    std::fs::create_dir_all(&half).unwrap();
    std::fs::write(half.join("job.json"), "{").unwrap();
    let handed = |id: &str, paths: &[PathBuf]| Handed {
        id: id.into(),
        paths: paths.into(),
        ..Handed::default()
    };
    let take_on = |name: &str| {
        workspace.take_on(Handed {
            name: Some(name.into()),
            ..handed(&id, &given)
        })
    };
    take_on("mine").unwrap();
    let taken = workspace.show(&id).unwrap();
    assert_eq!(taken.rest, Rest::Paused(Pause::Stopped));
    assert_eq!((taken.name.as_str(), names(&id)), ("mine", 1));
    take_on("another").unwrap();
    assert_eq!(workspace.show(&id).unwrap().name, "mine");
    let listed = workspace.resume(&id).unwrap();
    assert_eq!((listed.rest, listed.added), (Rest::Listed, taken.added));
    take_on("another").unwrap();
    let at_once = workspace.add(&given, None, false).unwrap();
    let both = [&id, &at_once.id].map(|id| entries(&folder(&journal, id)));
    assert_eq!(both[0], both[1]);
    assert_eq!(workspace.list().unwrap().len(), 2);

    let nowhere = workspace.take_on(handed(&new_id().unwrap(), &[given[0].join("no")]));
    assert!(matches!(nowhere, Err(WorkError::SourceNotThere)));
    for id in ["", "../up", "ABC", "0"] {
        let refused = workspace.take_on(handed(id, &given));
        assert!(matches!(refused, Err(WorkError::NoSuchBundle)), "{id}");
    }
    assert_eq!(workspace.list().unwrap().len(), 2);
}

#[test]
fn what_waits_before_anything_is_read() {
    let journal = tempfile::tempdir().unwrap();
    let room = Asked::plenty();
    let workspace = open(&journal, &room);
    let part = |number| format!("takeout-20261230T010203Z-00{number}.zip");
    let zip = zip_of(&[("a.txt", b"a")]);
    let locked = read_fixture("locked-aes.zip");
    let bundle = Bundle::new(&[
        ("locked.zip", &locked),
        ("parts/more/letter.txt", b"letter"),
        (&part(1), &zip),
        (&part(3), &zip_of(&[("c.txt", b"c")])),
    ]);
    let path = |name: &str| bundle.folder.path().join(name);
    let names = |id: &str| {
        let names = std::fs::read_dir(folder(&journal, id)).unwrap();
        names
            .map(|name| name.unwrap().file_name())
            .collect::<Vec<_>>()
    };
    let waiting = workspace.add(&[path("locked.zip")], None, false).unwrap();
    assert_eq!(waiting.rest, Rest::Waiting(Wait::Locked));
    assert_eq!(names(&waiting.id), ["job.json"]);
    // Going ahead anyway is about missing parts.
    let still = workspace.add(&[path("locked.zip")], None, true).unwrap();
    assert_eq!(still.rest, Rest::Waiting(Wait::Locked));
    assert_eq!(workspace.resume(&still.id).unwrap().rest, still.rest);
    // Nothing here opens this one, so nobody is asked for a password.
    let mut closed = locked.clone();
    let list = closed.windows(4).position(|four| four == b"PK\x01\x02");
    closed[list.unwrap() + 8] |= 1 << 6;
    std::fs::write(path("closed.zip"), closed).unwrap();
    let out = workspace.add(&[path("closed.zip")], None, false).unwrap();
    assert_eq!(out.rest, Rest::Waiting(Wait::UnknownLock));
    workspace.go_on(&out.id, None).unwrap();
    assert_eq!(workspace.resume(&out.id).unwrap().rest, out.rest);
    workspace.stop(&out.id).unwrap();
    std::fs::remove_file(path("closed.zip")).unwrap();

    let parts = [path(&part(3)), path(&part(1))];
    let waiting = workspace.add(&parts, None, false).unwrap();
    let missing = vec![part(2)];
    let wait = Wait::MissingPart {
        names: missing.clone(),
    };
    assert_eq!(
        (waiting.rest, names(&waiting.id).len()),
        (Rest::Waiting(wait), 1)
    );
    let gone_ahead = workspace.add(&parts, Some("mine".into()), true).unwrap();
    assert_eq!((gone_ahead.rest, gone_ahead.as_is), (Rest::Listed, missing));
    assert_eq!(gone_ahead.name, "mine");
    let entries = entries(&folder(&journal, &gone_ahead.id));
    let paths: Vec<_> = entries.iter().map(|entry| entry.path.as_str()).collect();
    assert_eq!(paths, ["a.txt", &part(1), "c.txt", &part(3)]);

    // Among other files, a locked zip doesn't hold the rest up.
    let all = workspace
        .add(&[bundle.folder.path().into()], None, false)
        .unwrap();
    assert_eq!(all.rest, Rest::Listed);
    assert_eq!(all.counts.problems[&Problem::Locked], 1);

    let nowhere = workspace.add(&[path("nowhere")], None, false);
    assert!(matches!(nowhere, Err(WorkError::SourceNotThere)));
    let inside = workspace.add(&[journal.path().join("bundles")], None, false);
    assert!(matches!(inside, Err(WorkError::SourceInJournal)));
    assert_eq!(workspace.list().unwrap().len(), 5);
}

#[test]
fn the_journal_is_left_out_of_what_holds_it() {
    let bundle = Bundle::new(&[
        ("beside.txt", b"beside"),
        ("mine/config/journal.json", b"{}"),
    ]);
    let journal = bundle.folder.path().join("mine");
    let room = Asked::plenty();
    let workspace = Workspace::new(&journal, &room, Arc::default());
    let shown = workspace
        .add(&[bundle.folder.path().into()], None, false)
        .unwrap();
    assert!(shown.left_out_journal);
    let entries = entries(&journal.join("bundles/.workspace").join(&shown.id));
    let paths: Vec<_> = entries.iter().map(|entry| entry.path.as_str()).collect();
    assert_eq!(paths, ["beside.txt", "sibling.txt", SIBLING]);
}

/// Or no drive could ever be told from the journal's own disk.
#[cfg(target_os = "macos")]
#[test]
fn this_mac_says_which_disk_a_folder_is_on() {
    use solstone_core_bundles::{Disks, ThisComputer};
    let here = tempfile::tempdir().unwrap();
    assert_eq!(ThisComputer.share(here.path(), here.path()), Some(true));
}

/// Everything on a Mac is also there under another path.
#[cfg(target_os = "macos")]
#[test]
fn the_journal_is_left_out_however_its_reached() {
    let bundle = Bundle::new(&[("mine/config/journal.json", b"{}")]);
    let journal = bundle.folder.path().join("mine");
    let whole = std::fs::canonicalize(bundle.folder.path()).unwrap();
    let whole = Path::new("/System/Volumes/Data").join(whole.strip_prefix("/").unwrap());
    let room = Asked::plenty();
    let workspace = Workspace::new(&journal, &room, Arc::default());
    let inside = workspace.add(&[whole.join("mine/config")], None, false);
    assert!(matches!(inside, Err(WorkError::SourceInJournal)));
    let shown = workspace.add(&[whole], None, false).unwrap();
    assert!(shown.left_out_journal);
    assert_eq!(shown.counts.entries, 2);
}

const KILLED: [&str; 2] = ["BUNDLES_TEST_KILLED_JOURNAL", "BUNDLES_TEST_KILLED_SOURCE"];

/// Not a test by itself. It's the process that the next one kills.
#[test]
fn the_process_that_is_killed() {
    let [Some(journal), Some(source)] = KILLED.map(std::env::var_os) else {
        return;
    };
    let room = Asked::plenty();
    let workspace = Workspace::new(Path::new(&journal), &room, Arc::default());
    let workspace = workspace.saving_every(Duration::ZERO);
    let done = match workspace.list().unwrap().first() {
        Some(bundle) => workspace.resume(&bundle.id),
        None => workspace.add(&[source.into()], None, false),
    };
    assert_eq!(done.unwrap().rest, Rest::Listed);
}

#[test]
fn a_real_process_killed_again_and_again() {
    let journal = tempfile::tempdir().unwrap();
    let names: Vec<_> = (0..400).map(|n| format!("{n:03}.txt")).collect();
    let files: Vec<_> = names.iter().map(|n| (n.as_str(), n.as_bytes())).collect();
    let (tar, zip) = (tar_of(&files), zip_of(&files));
    let bundle = Bundle::new(&[("1.tar", &tar), ("2.zip", &zip), ("3.zip", &zip)]);
    let direct = list_with(&bundle.source(), limits());
    let mut lengths = std::collections::BTreeSet::new();
    for turn in 0u64.. {
        let mut process = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "workspace::the_process_that_is_killed"])
            .env(KILLED[0], journal.path())
            .env(KILLED[1], bundle.folder.path())
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap();
        // Longer each time, so that it gets to the end some day.
        std::thread::sleep(Duration::from_millis(2 + 2 * turn));
        process.kill().unwrap();
        process.wait().unwrap();
        let room = Asked::plenty();
        let bundles = open(&journal, &room).list().unwrap();
        let Some(shown) = bundles.first() else {
            continue;
        };
        assert!(bundles.len() == 1 && !shown.reading);
        lengths.insert(shown.counts.entries);
        if shown.rest == Rest::Listed {
            break;
        }
        assert_eq!(shown.rest, Rest::Paused(Pause::Stopped));
    }
    assert!(lengths.len() > 3, "{lengths:?}");
    assert_eq!(entries(&only(&journal)), direct.entries);
}

/// Another program has the list just then, and nobody else can open it.
#[cfg(windows)]
#[test]
fn a_file_that_is_held_for_a_moment() {
    use std::os::windows::fs::OpenOptionsExt;
    let (journal, bundle) = (tempfile::tempdir().unwrap(), mixed());
    let none = Asked::plenty();
    none.spare.set(-5);
    let source = [bundle.folder.path().into()];
    let id = open(&journal, &none).add(&source, None, false).unwrap().id;
    let list = folder(&journal, &id).join("entries.jsonl");
    let hold = || {
        let mut options = std::fs::OpenOptions::new();
        options.create(true).truncate(false).write(true);
        options.share_mode(0).open(&list).unwrap()
    };
    let room = Asked::plenty();
    let held = hold();
    let rest = open(&journal, &room).resume(&id);
    assert!(matches!(rest, Err(WorkError::Workspace(_))), "{rest:?}");
    let shown = open(&journal, &room).list().unwrap();
    assert!(matches!(shown[0].rest, Rest::Waiting(Wait::Failed { .. })));
    let soon = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(600));
        drop(held);
    });
    let shown = open(&journal, &room).resume(&id).unwrap();
    assert_eq!(shown.rest, Rest::Listed);
    soon.join().unwrap();
}

#[test]
fn it_stays_above_what_the_journal_keeps_free() {
    let (journal, bundle) = (tempfile::tempdir().unwrap(), mixed());
    let direct = list_with(&bundle.source(), limits());
    let source = [bundle.folder.path().into()];
    let none = Asked::plenty();
    none.spare.set(-5);
    let shown = open(&journal, &none).add(&source, None, false).unwrap();
    let free_up = 64 * MIB + 5;
    assert_eq!(shown.rest, Rest::Paused(Pause::NoRoom { free_up }));
    assert!(!folder(&journal, &shown.id).join("entries.jsonl").exists());

    // It fills up at the third mark.
    let asked = Cell::new(0);
    let fills = Fills(&asked);
    let shown = open(&journal, &fills).resume(&shown.id).unwrap();
    let free_up = 64 * MIB + 1;
    assert_eq!(shown.rest, Rest::Paused(Pause::NoRoom { free_up }));
    // The last time is for what it says about how it ended.
    assert_eq!(asked.get(), 5);
    let folder = folder(&journal, &shown.id);
    assert_eq!(entries(&folder).len() as u64, shown.counts.entries);
    let shown = open(&journal, &Asked::plenty()).resume(&shown.id).unwrap();
    assert_eq!(shown.rest, Rest::Listed);
    assert_eq!(entries(&folder), direct.entries);
}

struct Fills<'a>(&'a Cell<u32>);

impl Room for Fills<'_> {
    fn spare(&self) -> io::Result<i64> {
        self.0.set(self.0.get() + 1);
        Ok(if self.0.get() > 3 { -1 } else { 1 << 40 })
    }
}

#[test]
fn a_nested_container_only_gets_the_room_there_is() {
    let journal = tempfile::tempdir().unwrap();
    // Too big for memory, and packed small.
    let inner = zip_of(&[("zeros", &vec![0; 1 << 10])]);
    let inner = [vec![0; 60 << 20], inner].concat();
    let outer = zip_of(&[("inner.zip", &inner), ("after.txt", b"after")]);
    let bundle = Bundle::new(&[("outer.zip", &outer)]);
    let source = [bundle.folder.path().into()];
    let little = Asked::plenty();
    little.spare.set(64 << 20);
    let shown = open(&journal, &little).add(&source, None, false).unwrap();
    assert_eq!(shown.rest, Rest::Listed);
    assert_eq!(shown.counts.problems, [(Problem::NoRoom, 1)].into());
    let shown = open(&journal, &Asked::plenty())
        .add(&source, None, false)
        .unwrap();
    assert!(shown.counts.problems.is_empty());
}

#[test]
fn one_at_a_time() {
    // Nothing that's read for its text, so every mark is ready at once.
    let inner = zip_of(&[("a.bin", b"a"), ("b.bin", b"b")]);
    let bundle = Bundle::new(&[
        ("1.bin", b"one"),
        ("2.zip", &inner),
        ("3.zip", &inner),
        ("4.bin", b"four"),
    ]);
    let journal = tempfile::tempdir().unwrap();
    let source: [PathBuf; 1] = [bundle.folder.path().into()];
    let seen = Cell::new(0);
    let plenty = Asked::plenty();
    let meanwhile = Asked::and(|| {
        let other = open(&journal, &plenty);
        let shown = other.list().unwrap().remove(0);
        assert!(shown.reading);
        // Each of these waits a moment first.
        if seen.get() == 0 {
            assert!(matches!(
                other.add(&source, None, false),
                Err(WorkError::Busy)
            ));
            assert!(matches!(other.resume(&shown.id), Err(WorkError::Busy)));
            assert!(matches!(other.stop(&shown.id), Err(WorkError::Busy)));
        }
        // Everything up to the mark can be looked at, and nothing after it.
        let page = other.files(&shown.id, None, 0, 1000).unwrap();
        seen.set(seen.get().max(page.entries.len()));
        assert!(page.entries.len() as u64 <= shown.counts.entries);
    });
    let shown = open(&journal, &meanwhile)
        .add(&source, None, false)
        .unwrap();
    assert!(!shown.reading && seen.get() > 3);
    assert_eq!(shown.rest, Rest::Listed);
    // Whoever has the lease next isn't working on this one.
    let lease = journal.path().join("bundles/.workspace/lease");
    let take = || acquire_file_lease(&lease, LeaseOptions::default()).unwrap();
    let working = lease.with_file_name("working");
    let reading = |id: &str| open(&journal, &plenty).show(id).unwrap().reading;
    let stopped = Workspace::new(journal.path(), &plenty, Arc::new(AtomicBool::new(true)));
    let stopped = stopped.add(&source, None, false).unwrap();
    assert_eq!(stopped.rest, Rest::Paused(Pause::Stopped));
    let held = take().unwrap();
    assert!(!reading(&shown.id) && !reading(&stopped.id));
    // Its job says how it ended before its name goes.
    std::fs::write(&working, &shown.id).unwrap();
    assert!(!reading(&shown.id));
    drop(held);
    // And not when a crash left its name behind.
    std::fs::write(&working, &shown.id).unwrap();
    let again = open(&journal, &plenty).resume(&shown.id);
    assert!(matches!(again, Err(WorkError::AlreadyListed)));
    assert!(!working.exists());
    // Someone who only asks holds it for a moment, and that isn't work.
    let after_a_moment = (0..20).any(|_| {
        let held = take().unwrap();
        std::thread::scope(|scope| {
            scope.spawn(move || {
                std::thread::sleep(Duration::from_millis(20));
                drop(held);
            });
            let again = open(&journal, &plenty).resume(&shown.id);
            matches!(again, Err(WorkError::AlreadyListed))
        })
    });
    assert!(after_a_moment);
}

/// It would write to wherever the link leads.
#[cfg(unix)]
#[test]
fn a_workspace_that_is_a_link() {
    let bundle = mixed();
    let source = [bundle.folder.path().into()];
    for link in ["bundles", "bundles/.workspace"] {
        let (journal, elsewhere) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let link = journal.path().join(link);
        std::fs::create_dir_all(link.parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(elsewhere.path(), &link).unwrap();
        let asked = Cell::new(false);
        let room = Asked::and(|| asked.set(true));
        let refused = open(&journal, &room).add(&source, None, false);
        assert!(matches!(refused, Err(WorkError::Workspace(_))));
        assert!(!asked.get());
        assert_eq!(std::fs::read_dir(elsewhere.path()).unwrap().count(), 0);
    }
}

#[test]
fn clearing_a_bundle() {
    let (journal, bundle) = (tempfile::tempdir().unwrap(), mixed());
    let room = Asked::plenty();
    let workspace = open(&journal, &room);
    let add = || {
        workspace
            .add(&[bundle.folder.path().into()], None, false)
            .unwrap()
            .id
    };
    let (first, second) = (add(), add());
    let elsewhere = tempfile::tempdir().unwrap();
    std::fs::write(elsewhere.path().join("keep.txt"), "keep").unwrap();
    let shared = journal.path().join("bundles/.workspace");
    for id in [
        "",
        ".",
        "..",
        "lease",
        "../..",
        &first[1..],
        &first.to_uppercase(),
    ] {
        assert!(
            matches!(workspace.stop(id), Err(WorkError::NoSuchBundle)),
            "{id}"
        );
    }
    #[cfg(unix)]
    {
        let link = "0123456789abcdef0123456789abcdef";
        std::os::unix::fs::symlink(elsewhere.path(), shared.join(link)).unwrap();
        assert!(matches!(workspace.stop(link), Err(WorkError::NoSuchBundle)));
        std::fs::remove_file(shared.join(link)).unwrap();
        std::os::unix::fs::symlink(elsewhere.path(), shared.join(&first).join("out")).unwrap();
    }
    workspace.stop(&first).unwrap();
    assert!(!shared.join(&first).exists());
    assert!(elsewhere.path().join("keep.txt").exists());
    // A crash in the middle of it.
    let half = shared.join(format!(".removing_{first}"));
    // Asking again finishes it, and so does whatever comes next.
    for next in [&first, &second] {
        std::fs::create_dir(&half).unwrap();
        std::fs::write(half.join("entries.jsonl"), "").unwrap();
        assert_eq!(workspace.list().unwrap().len(), 1);
        workspace.stop(next).unwrap();
        assert!(!half.exists());
    }
    assert!(matches!(
        workspace.stop(&first),
        Err(WorkError::NoSuchBundle)
    ));
    assert!(workspace.list().unwrap().is_empty());
    assert!(bundle.folder.path().join("1.bin").exists());
}

#[test]
fn a_job_that_cant_be_read() {
    let (journal, bundle) = (tempfile::tempdir().unwrap(), mixed());
    let room = Asked::plenty();
    let workspace = open(&journal, &room);
    let shown = workspace
        .add(&[bundle.folder.path().into()], None, false)
        .unwrap();
    std::fs::write(folder(&journal, &shown.id).join("job.json"), "{").unwrap();
    assert_eq!(workspace.show(&shown.id).unwrap().rest, Rest::Damaged);
    assert_eq!(workspace.list().unwrap()[0].rest, Rest::Damaged);
    assert!(matches!(
        workspace.resume(&shown.id),
        Err(WorkError::Damaged)
    ));
    workspace.stop(&shown.id).unwrap();
}

/// Something can happen to a finished list as well.
#[test]
fn a_finished_list_with_a_part_gone() {
    let (journal, bundle) = (tempfile::tempdir().unwrap(), mixed());
    let empty = tempfile::tempdir().unwrap();
    let room = Asked::plenty();
    let workspace = open(&journal, &room);
    let nothing = workspace.add(&[empty.path().into()], None, false).unwrap();
    assert_eq!((nothing.rest, nothing.counts.entries), (Rest::Listed, 0));
    let whole = workspace
        .add(&[bundle.folder.path().into()], None, false)
        .unwrap();
    let folder = folder(&journal, &whole.id);
    let (entries, mark) = (folder.join("entries.jsonl"), folder.join("mark.json"));
    let list = std::fs::read(&entries).unwrap();
    let newer = std::fs::read_to_string(&mark).unwrap();
    let newer = newer.replace(r#""version":1"#, r#""version":2"#);
    let [insides, previews] = ["insides", "previews"].map(|name| {
        let path = folder.join(name);
        let found = std::fs::read(&path).unwrap();
        assert!(!found.is_empty());
        (path, found)
    });
    let cut = |(path, found): &(PathBuf, Vec<u8>)| {
        std::fs::write(path, &found[..found.len() - 1]).unwrap();
    };
    let breaks: [&dyn Fn(); 10] = [
        &|| cut(&insides),
        &|| cut(&previews),
        &|| std::fs::remove_file(&insides.0).unwrap(),
        &|| std::fs::remove_file(&previews.0).unwrap(),
        &|| std::fs::write(&mark, &newer).unwrap(),
        &|| {
            std::fs::remove_file(&mark).unwrap();
            std::fs::write(&entries, "").unwrap();
        },
        &|| std::fs::remove_file(&mark).unwrap(),
        &|| std::fs::write(&mark, "{").unwrap(),
        &|| std::fs::remove_file(&entries).unwrap(),
        &|| std::fs::write(&entries, &list[..list.len() - 1]).unwrap(),
    ];
    for damage in breaks {
        assert!(matches!(
            workspace.resume(&whole.id),
            Err(WorkError::AlreadyListed)
        ));
        damage();
        let shown = workspace.show(&whole.id).unwrap();
        assert_eq!(shown.rest, Rest::Paused(Pause::Stopped));
        let again = workspace.resume(&whole.id).unwrap();
        assert_eq!(
            (again.rest, again.counts),
            (Rest::Listed, whole.counts.clone())
        );
        assert_eq!(std::fs::read(&entries).unwrap(), list);
        for (path, found) in [&insides, &previews] {
            assert!(std::fs::read(path).unwrap() == *found);
        }
    }
}

#[test]
fn going_through_a_long_list() {
    let journal = tempfile::tempdir().unwrap();
    let names: Vec<_> = (0..200_000).map(|n| format!("{n:06}.txt")).collect();
    let files: Vec<_> = names.iter().map(|name| (name.as_str(), &b""[..])).collect();
    let bundle = Bundle::new(&[("all.tar", &tar_of(&files)), ("beside.txt", b"beside")]);
    let room = Asked::plenty();
    let workspace = Workspace::new(journal.path(), &room, Arc::default());
    let shown = workspace
        .add(&[bundle.folder.path().into()], None, false)
        .unwrap();
    let top = workspace.files(&shown.id, None, 0, 10).unwrap();
    let paths: Vec<_> = top
        .entries
        .iter()
        .map(|entry| entry.path.as_str())
        .collect();
    assert_eq!(
        (paths, top.next),
        (vec!["all.tar", "beside.txt", SIBLING], None)
    );
    let tar = Some(top.entries[0].id);
    let (mut seen, mut after) = (Vec::new(), 0);
    loop {
        let page = workspace.files(&shown.id, tar, after, 7000).unwrap();
        assert!(page.entries.len() <= 7000);
        seen.extend(page.entries.into_iter().map(|entry| entry.path));
        let Some(next) = page.next else { break };
        after = next;
    }
    assert_eq!(seen, names);
    assert!(workspace.files(&shown.id, tar, after + 1, 10).is_err());
    assert_eq!(shown.counts.entries, 200_004);
}

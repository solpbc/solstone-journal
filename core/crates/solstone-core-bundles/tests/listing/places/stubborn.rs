// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What goes wrong the same way each time, and what looks right and isn't:
//! another card in the same slot, a run that ends everything, and a question
//! that nobody here understands.

use super::*;
use solstone_core_bundles::{Ask, Handed, Todo, new_id};

const GONE: Rest = Rest::Waiting(Wait::SourceGone);

/// Two cards from one camera have the same names and folders, and get mounted
/// in the same place.
#[test]
fn another_card_while_its_listed() {
    let (desk, drives) = (Desk::new(), Drives::new());
    small_bundle(&desk);
    let workspace = desk.workspace(&drives);
    let taken = || {
        let handed = Handed {
            id: new_id().unwrap(),
            paths: vec![desk.source.path().into()],
            ..Handed::default()
        };
        workspace.take_on(handed.clone()).unwrap();
        handed.id
    };
    let id = taken();
    for called in [Some("another"), None] {
        drives.called.replace(called.map(str::to_owned));
        assert_eq!(workspace.resume(&id).unwrap().rest, GONE, "{called:?}");
    }
    drives.called.replace(Some("one".into()));
    assert_eq!(workspace.resume(&id).unwrap().rest, Rest::Listed);

    // One that never said what it is can't be told from another.
    drives.called.replace(None);
    let id = taken();
    drives.called.replace(Some("one".into()));
    assert_eq!(workspace.resume(&id).unwrap().rest, Rest::Listed);
}

#[test]
fn another_card_while_its_saved() {
    let (desk, drives) = (Desk::new(), Drives::new());
    small_bundle(&desk);
    let place = desk.place(&drives);
    let id = desk.list(&drives);
    let other = |n: u64| noise(500 + n, 5 * KIB);
    let confirmed = Cell::new(0);
    let acting = drives.at_each(|step, _| {
        confirmed.set(confirmed.get() + usize::from(step == Step::Confirmed));
        if step == Step::Confirmed && confirmed.get() == 1 {
            drives.called.replace(Some("another".into()));
            for n in 0..30 {
                desk.put(&format!("many/{n:03}.jpg"), other(n));
            }
        }
        Ok(())
    });
    assert_eq!(desk.save(&acting, &id, &place), Some(GONE));
    // It's still there, and nothing of it is taken for the first one's.
    assert_eq!(desk.save(&drives, &id, &place), Some(GONE));
    drives.called.replace(Some("one".into()));
    for n in 0..30 {
        desk.put(&format!("many/{n:03}.jpg"), noise(100 + n, 5 * KIB));
    }
    let _ = desk.save(&drives, &id, &place);
    if let Some(rest) = desk.rests(&drives, &id) {
        // They were written again, so they're as new as that.
        assert_eq!(rest, Rest::Waiting(Wait::CouldNotRead));
        let yes = desk.yes(&drives, &id);
        assert_eq!(desk.save_without(&drives, &id, &place, &yes), None);
    }
    desk.assert_saved(&drives, &id, &place);
}

/// One of the files that were handed over is gone, and another one isn't what
/// it was. That's no other card, and the owner can go on without the first.
#[test]
fn one_is_gone_and_another_has_changed() {
    let (desk, drives) = (Desk::new(), Drives::new());
    let names = ["a.txt", "b.txt", "c.txt"];
    for name in names {
        desk.put(name, name);
    }
    let place = desk.place(&drives);
    let files = names.map(|name| desk.source.path().join(name));
    let id = desk.workspace(&drives).add(&files, None, false).unwrap().id;
    desk.put("a.txt", "something else");
    fs::remove_file(&files[1]).unwrap();
    for _ in 0..2 {
        assert_eq!(desk.save(&drives, &id, &place), Some(GONE));
        let (count, left) = desk.left(&drives, &id);
        assert_eq!((count, left.len()), (1, 1), "{left:?}");
        assert!(left[0].0.ends_with("b.txt"));
    }
    let yes = desk.yes(&drives, &id);
    assert_eq!(desk.save_without(&drives, &id, &place, &yes), None);
    let saved = desk.saved(&drives, &id);
    assert_eq!((saved.files, saved.changed, saved.not_saved), (2, 1, 1));
}

/// Reading again what's on the drive takes days for a large one. Ends in
/// between don't add up to giving up, as long as each run gets further.
#[test]
fn reading_again_gets_somewhere() {
    let (desk, drives) = (Desk::new(), Drives::new());
    let place = desk.place(&drives);
    let id = desk.half_a_film(&drives, &place);
    let workspace = desk.workspace(&drives);
    let save = Todo::Save {
        bundle: id.clone(),
        place: place.clone(),
    };
    let reads = Cell::new(0);
    let at_second_read = |step| {
        reads.set(reads.get() + usize::from(step == Step::Read));
        reads.get() == 2
    };
    let before = workspace.how_far(&save);
    desk.cut_off(&drives, &id, &place, at_second_read);
    let after = workspace.how_far(&save);
    assert_ne!(before, after);
    // The same one again, and nothing new.
    desk.cut_off(&drives, &id, &place, |step| step == Step::Read);
    assert_eq!(workspace.how_far(&save), after);
    assert_eq!(desk.save(&drives, &id, &place), None);
    desk.assert_saved(&drives, &id, &place);
}

/// Writing the same piece again and again is no progress, however much of it
/// is written down.
#[test]
fn cut_off_the_same_way_it_gets_nowhere() {
    let (desk, drives) = (Desk::new(), Drives::new());
    let place = desk.place(&drives);
    let id = desk.half_a_film(&drives, &place);
    let workspace = desk.workspace(&drives);
    let save = Todo::Save {
        bundle: id.clone(),
        place: place.clone(),
    };
    let steps = Cell::new(0);
    let at_third_write = |step| {
        steps.set(steps.get() + usize::from(step == Step::Write));
        steps.get() == 3
    };
    desk.cut_off(&drives, &id, &place, at_third_write);
    let far = workspace.how_far(&save);
    for _ in 0..3 {
        desk.cut_off(&drives, &id, &place, |step| step == Step::Write);
        assert_eq!(workspace.how_far(&save), far);
    }
    steps.set(0);
    desk.cut_off(&drives, &id, &place, |step| {
        steps.set(steps.get() + usize::from(step == Step::Confirmed));
        steps.get() == 1
    });
    assert_ne!(workspace.how_far(&save), far);
    assert_eq!(desk.save(&drives, &id, &place), None);
    desk.assert_saved(&drives, &id, &place);
}

/// After a crash the parts of a split file are read again once, and not by
/// every run after that.
#[test]
fn the_parts_of_a_film_are_read_again_once() {
    let (desk, drives) = (Desk::new(), Drives::new());
    let place = desk.place(&drives);
    let id = desk.half_a_film(&drives, &place);
    let old = confirmed(&desk, &id);
    assert_eq!(old.len(), 2);
    let reads: RefCell<BTreeMap<PathBuf, usize>> = RefCell::default();
    let acting = drives.at_each(|step, path| {
        if step == Step::Read {
            *reads.borrow_mut().entry(path.into()).or_default() += 1;
        }
        Ok(())
    });
    let mut runs = 0;
    while desk.workspace(&drives).show(&id).is_ok() {
        let soon = Arc::new(AtomicBool::new(true));
        let workspace = desk.workspace(&acting).ending_with(soon);
        workspace.save_to(&id, &place).unwrap();
        runs += 1;
        assert!(runs < 50);
    }
    assert!(runs > 2, "{runs}");
    for (path, times) in reads.borrow().iter() {
        let is_old = old.iter().any(|name| path.ends_with(name));
        assert!(!is_old || *times == 1, "{times} of {runs}");
    }
    desk.assert_saved(&drives, &id, &place);
}

/// Another version can have written it, and that one still knows what it is.
#[test]
fn a_question_from_another_version_stays() {
    let (desk, drives) = (Desk::new(), Drives::new());
    let workspace = desk.workspace(&drives);
    workspace.ask(&Ask::Off).unwrap();
    let asks = desk.journal.folder.path().join("bundles/.workspace/asks");
    let named = |number| asks.join(format!("{number:020}-{}.json", new_id().unwrap()));
    let (unknown, torn) = (named(7), named(8));
    fs::write(&unknown, r#"{"dance": {"with": "them"}}"#).unwrap();
    fs::write(&torn, r#"{"off"#).unwrap();
    let known = || workspace.asks().unwrap().len();
    assert_eq!((known(), known()), (1, 1));
    assert!(unknown.exists() && torn.exists());
    // New ones still come after them.
    workspace.ask(&Ask::Off).unwrap();
    assert_eq!(known(), 2);

    // One that can't be read stays too, and it keeps nothing else waiting.
    let unread = named(9);
    fs::create_dir(&unread).unwrap();
    assert_eq!(known(), 2);
    assert!(unread.exists() && unknown.exists());
}

/// The pieces of a save that never got anywhere go with the drive that gives
/// way.
#[test]
fn nothing_stays_on_a_drive_that_gives_way() {
    let (desk, drives) = (Desk::new(), Drives::new());
    let place = desk.place(&drives);
    let id = desk.half_a_film(&drives, &place);
    assert!(!desk.pieces().is_empty());
    let other = tempfile::tempdir_in(desk.drive.path().parent().unwrap()).unwrap();
    let workspace = desk.workspace(&drives);
    let chosen = workspace.choose_place(other.path(), DriveKind::External, None, 1, None, false);
    let chosen = chosen.unwrap().id;
    assert!(!desk.drive.path().join("solstone-archive").exists());
    assert_eq!(workspace.places().unwrap().len(), 1);
    workspace.save_to(&id, &chosen).unwrap();
    assert_eq!(desk.saved(&drives, &id).places, [chosen]);
}

/// An importer that takes the whole process with it is asked about a file
/// twice, and then that file is left alone.
#[test]
fn nobody_is_asked_a_third_time() {
    let (desk, drives) = (Desk::new(), Drives::new());
    desk.put("a.json", "{}");
    desk.list(&drives);
    let workspace = desk.workspace(&drives);
    for _ in 0..3 {
        assert!(workspace.asks_about("fine").unwrap());
        workspace.was_answered().unwrap();
    }
    // Ends that it had nothing to do with don't count.
    assert!(workspace.asks_about("slow").unwrap());
    for _ in 0..3 {
        assert!(workspace.asks_about("slow").unwrap());
        workspace.was_asked_to_end().unwrap();
        assert!(workspace.asks_about("slow").unwrap());
        workspace.was_answered().unwrap();
    }
    let stop = Arc::new(AtomicBool::new(true));
    for _ in 0..3 {
        let stopping = desk.stopping(&drives, Arc::clone(&stop));
        assert!(stopping.asks_about("slow").unwrap());
    }
    assert!(workspace.asks_about("bad").unwrap());
    assert!(workspace.asks_about("bad").unwrap());
    assert!(!workspace.asks_about("bad").unwrap());
    workspace.was_answered().unwrap();
    assert!(workspace.asks_about("fine").unwrap());
    workspace.was_answered().unwrap();
    assert!(!workspace.asks_about("bad").unwrap());
}

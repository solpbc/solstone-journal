// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A bundle that the journal's Trash has, or has erased. The Trash moves the
//! journal's folder of it and writes a mark, which is done by hand here.

use super::*;

struct Shelf {
    desk: Desk,
    drives: Drives,
    place: String,
    /// In the order in which a check reads them.
    ids: Vec<String>,
}

impl Shelf {
    fn of(bundles: u64) -> Self {
        let (desk, drives) = (Desk::new(), Drives::new());
        let place = desk.place(&drives);
        let mut ids = Vec::new();
        for n in 0..bundles {
            desk.put("film.mov", noise(n + 1, 200 * KIB));
            desk.put("a.txt", format!("{n}"));
            let id = desk.list(&drives);
            assert_eq!(desk.save(&drives, &id, &place), None);
            ids.push(id);
        }
        ids.sort();
        Self {
            desk,
            drives,
            place,
            ids,
        }
    }

    fn folder(&self, id: &str) -> PathBuf {
        self.desk.journal.folder.path().join("bundles").join(id)
    }

    fn trash(&self, id: &str) -> PathBuf {
        self.desk.journal.folder.path().join(id)
    }

    fn move_to_the_trash(&self, id: &str) {
        self.desk.workspace(&self.drives).note_pieces(id).unwrap();
        fs::rename(self.folder(id), self.trash(id)).unwrap();
    }

    fn mark(&self, id: &str) {
        let marks = self.folder("erased");
        fs::create_dir_all(&marks).unwrap();
        fs::write(marks.join(id), "").unwrap();
    }

    fn of_a_bundle(&self, id: &str) -> HashSet<PathBuf> {
        let folder = [self.folder(id), self.trash(id)];
        let folder = folder.iter().find(|folder| folder.exists()).unwrap();
        let of = |text: String| -> Vec<String> {
            text.split("\"name\":\"")
                .skip(1)
                .map(|rest| rest.split('"').next().unwrap().to_owned())
                .collect()
        };
        let mut names = of(fs::read_to_string(folder.join("batches/1/pieces")).unwrap());
        names.extend(of(
            fs::read_to_string(folder.join("batches/1/batch.json")).unwrap()
        ));
        let has = |path: &PathBuf| {
            let name = path.file_stem().unwrap().to_str().unwrap();
            names.iter().any(|known| known == name)
        };
        self.desk.pieces().into_iter().filter(has).collect()
    }

    fn there(&self) -> HashSet<PathBuf> {
        self.desk.pieces().into_iter().collect()
    }

    /// The bundles that it read, and what it said in the end.
    fn check_until(&self, last: Option<&str>) -> (HashSet<String>, solstone_core_bundles::Checked) {
        let of: Vec<_> = self
            .ids
            .iter()
            .filter(|id| self.folder(id).exists())
            .map(|id| (id.clone(), self.of_a_bundle(id)))
            .collect();
        let (read, stop) = (
            RefCell::new(HashSet::new()),
            Arc::new(AtomicBool::new(false)),
        );
        let acting = self.drives.at_each(|step, path| {
            if step == Step::Read
                && let Some((id, _)) = of.iter().find(|(_, pieces)| pieces.contains(path))
            {
                // It stops as soon as it gets to the next one.
                let is_past = last.is_some_and(|last| id.as_str() > last);
                stop.store(is_past, Ordering::Relaxed);
                if !is_past {
                    read.borrow_mut().insert(id.clone());
                }
            }
            Ok(())
        });
        let workspace = self.desk.stopping(&acting, Arc::clone(&stop));
        let checked = workspace.check_place(&self.place).unwrap();
        assert!(
            checked.bad.is_empty() && checked.unknown == 0,
            "{checked:?}"
        );
        assert!(checked.no_key.is_empty() && checked.no_record.is_empty());
        (read.into_inner(), checked)
    }
}

/// Which ones it read is known by their names, and not by how far it got.
#[test]
fn a_paused_check_and_the_trash() {
    let shelf = Shelf::of(4);
    let [a, b, c, d] = &shelf.ids[..] else {
        unreachable!()
    };
    let all = |ids: &[&String]| ids.iter().map(|id| (*id).clone()).collect::<HashSet<_>>();
    // Paused after two, and one of those goes.
    let (read, checked) = shelf.check_until(Some(b));
    assert_eq!((read, checked.done), (all(&[a, b]), false));
    shelf.move_to_the_trash(a);
    let (read, checked) = shelf.check_until(Some(c));
    assert_eq!((read, checked.done), (all(&[c]), false));
    // It's back, and it's before the ones that were read.
    fs::rename(shelf.trash(a), shelf.folder(a)).unwrap();
    let (read, checked) = shelf.check_until(None);
    assert_eq!(
        (read, checked.done, checked.batches),
        (all(&[a, d]), true, 4)
    );
    // One goes that wasn't read yet, and it's gone when that ends.
    let (_, checked) = shelf.check_until(Some(b));
    assert!(!checked.done);
    shelf.move_to_the_trash(d);
    let (read, checked) = shelf.check_until(None);
    assert_eq!((read, checked.done, checked.batches), (all(&[c]), true, 3));
}

/// It was in the middle of one when another came back that's read before it.
#[test]
fn a_paused_check_goes_on_where_it_was() {
    let shelf = Shelf::of(2);
    let [a, b] = &shelf.ids[..] else {
        unreachable!()
    };
    shelf.move_to_the_trash(a);
    let record = fs::read_to_string(shelf.folder(b).join("batches/1/pieces")).unwrap();
    let first = record.split("\"name\":\"").nth(1).unwrap();
    let first = first.split('"').next().unwrap();
    let of_b = shelf.of_a_bundle(b);
    let bad = of_b
        .iter()
        .find(|piece| piece.file_stem().unwrap() == first);
    fs::write(bad.unwrap(), "bad").unwrap();
    let check = |most: usize| {
        let (read, stop) = (
            RefCell::new(HashSet::new()),
            Arc::new(AtomicBool::new(false)),
        );
        let acting = shelf.drives.at_each(|step, path| {
            if step == Step::Read && of_b.contains(path) {
                let is_past = !read.borrow().contains(path) && read.borrow().len() == most;
                stop.store(is_past, Ordering::Relaxed);
                if !is_past {
                    read.borrow_mut().insert(path.to_path_buf());
                }
            }
            Ok(())
        });
        let workspace = shelf.desk.stopping(&acting, Arc::clone(&stop));
        let checked = workspace.check_place(&shelf.place).unwrap();
        assert_eq!(checked.bad[b], [first]);
        (checked.done, read.into_inner())
    };
    let (done, before) = check(2);
    assert_eq!((done, before.len()), (false, 2));
    fs::rename(shelf.trash(a), shelf.folder(a)).unwrap();
    let (done, after) = check(usize::MAX);
    assert!(done && before.is_disjoint(&after));
    assert_eq!(before.len() + after.len(), of_b.len());
}

/// Cut off at any step of whatever is the next to use the drive.
#[test]
fn its_pieces_go_and_no_others() {
    everywhere(|at| {
        let shelf = Shelf::of(2);
        let [gone, stays] = &shelf.ids[..] else {
            unreachable!()
        };
        let (of_gone, of_stays) = (shelf.of_a_bundle(gone), shelf.of_a_bundle(stays));
        let third = {
            shelf.desk.put("b.txt", "b");
            shelf.desk.list(&shelf.drives)
        };
        shelf.move_to_the_trash(gone);
        let steps = &Cell::new(0);
        let killing = |erased: bool| {
            shelf.drives.at_each(move |_, _| {
                steps.set(steps.get() + usize::from(erased));
                match steps.get() == at {
                    true => resume_unwind(Box::new(Killed)),
                    false => Ok(()),
                }
            })
        };
        // While it's in the Trash, everything stays.
        let before = killing(false);
        shelf
            .desk
            .workspace(&before)
            .check_place(&shelf.place)
            .unwrap();
        assert!(of_gone.is_subset(&shelf.there()));
        fs::remove_dir_all(shelf.trash(gone)).unwrap();
        shelf
            .desk
            .workspace(&before)
            .check_place(&shelf.place)
            .unwrap();
        assert!(of_gone.is_subset(&shelf.there()), "there's no mark yet");
        shelf.mark(gone);
        let acting = killing(true);
        let done = killed(|| match at % 2 {
            0 => shelf.desk.save(&acting, &third, &shelf.place),
            _ => {
                let checked = shelf.desk.workspace(&acting).check_place(&shelf.place);
                assert!(checked.unwrap().done);
                None
            }
        });
        assert!(of_stays.is_subset(&shelf.there()));
        // It can have been cut off right after the journal had it as saved.
        let again = shelf.desk.workspace(&shelf.drives);
        match again.save_to(&third, &shelf.place) {
            Ok(_) => assert_eq!(shelf.desk.rests(&shelf.drives, &third), None),
            Err(WorkError::AlreadySaved) => assert_eq!(at % 2, 0),
            Err(error) => panic!("{error}"),
        }
        assert!(of_gone.is_disjoint(&shelf.there()));
        assert!(of_stays.is_subset(&shelf.there()));
        let checked = shelf.desk.check(&shelf.drives, &shelf.place);
        assert!(checked.done && checked.bad.is_empty() && checked.unknown == 0);
        assert_eq!(checked.batches, 2);
        let places = shelf.desk.workspace(&shelf.drives).places().unwrap();
        assert_eq!((places[0].left.bundles, places[0].left.pieces), (0, 0));
        // The longer one of the two has to get to its end.
        at % 2 == 1 || done.is_none()
    });
}

/// It was cut off right after the journal got it, and then it goes at once.
#[test]
fn what_a_save_left_in_the_workspace() {
    everywhere(|at| {
        let (desk, drives) = (Desk::new(), Drives::new());
        small_bundle(&desk);
        let place = desk.place(&drives);
        let id = desk.list(&drives);
        let steps = Cell::new(0);
        let acting = drives.at_each(|_, _| {
            steps.set(steps.get() + 1);
            match steps.get() == at {
                true => resume_unwind(Box::new(Killed)),
                false => Ok(()),
            }
        });
        let done = killed(|| desk.save(&acting, &id, &place));
        let journal = desk.journal.folder.path();
        let (folder, left) = (
            journal.join("bundles").join(&id),
            journal.join("bundles/.workspace").join(&id),
        );
        let workspace = desk.workspace(&drives);
        match folder.exists() {
            false => {
                let error = workspace.note_pieces(&id).unwrap_err();
                assert!(matches!(error, WorkError::NoSuchBundle));
            }
            true => {
                workspace.note_pieces(&id).unwrap();
                assert!(!left.exists());
                fs::remove_dir_all(&folder).unwrap();
                fs::create_dir_all(journal.join("bundles/erased")).unwrap();
                fs::write(journal.join("bundles/erased").join(&id), "").unwrap();
                let checked = desk.check(&drives, &place);
                assert!(checked.done && checked.unknown == 0);
                assert!(desk.pieces().is_empty());
            }
        }
        done.is_none()
    });
}

/// The journal didn't get it, so there's nothing that it lost.
#[test]
fn stopped_right_before_the_journal_got_it() {
    let (desk, drives) = (Desk::new(), Drives::new());
    small_bundle(&desk);
    let place = desk.place(&drives);
    let id = desk.list(&drives);
    desk.cut_off(&drives, &id, &place, |step| step == Step::Recorded);
    let elsewhere = || {
        let places = desk.workspace(&drives).places().unwrap();
        (places[0].elsewhere, places[0].left.bundles)
    };
    assert_eq!(elsewhere(), (0, 0));
    let away = desk.drive.path().with_extension("away");
    fs::rename(desk.drive.path(), &away).unwrap();
    desk.workspace(&drives).stop(&id).unwrap();
    assert_eq!(elsewhere(), (0, 1));
    fs::rename(&away, desk.drive.path()).unwrap();
    desk.check(&drives, &place);
    assert!(desk.pieces().is_empty());
    assert_eq!(elsewhere(), (0, 0));
}

/// It can't say afterwards that something went wrong.
#[test]
fn a_stop_does_it_or_not() {
    let (desk, drives) = (Desk::new(), Drives::new());
    small_bundle(&desk);
    let place = desk.place(&drives);
    let id = desk.list(&drives);
    let record = desk.journal.folder.path().join("bundles/places");
    let record = record.join(&place).with_extension("json");
    let was = fs::read(&record).unwrap();
    fs::write(&record, "x").unwrap();
    let workspace = desk.workspace(&drives);
    assert!(matches!(workspace.stop(&id), Err(WorkError::Damaged)));
    assert!(workspace.show(&id).is_ok());
    fs::write(&record, was).unwrap();
    workspace.stop(&id).unwrap();
    assert!(matches!(workspace.show(&id), Err(WorkError::NoSuchBundle)));
}

/// Something is where it was, even if it isn't a bundle any more.
#[test]
fn only_what_isnt_there_is_gone() {
    let shelf = Shelf::of(1);
    let id = &shelf.ids[0];
    let there = shelf.there();
    shelf.move_to_the_trash(id);
    shelf.mark(id);
    match cfg!(windows) {
        true => fs::write(shelf.folder(id), "").unwrap(),
        false => symlink("nowhere", shelf.folder(id)).unwrap(),
    }
    shelf.desk.check(&shelf.drives, &shelf.place);
    assert_eq!(shelf.there(), there);
    fs::remove_file(shelf.folder(id)).unwrap();
    shelf.desk.check(&shelf.drives, &shelf.place);
    assert!(shelf.there().is_empty());
}

/// Without the list of its pieces they'd stay on a drive that's in use for good.
#[test]
fn nobody_knows_its_pieces() {
    for is_all in [true, false] {
        let (desk, drives) = (Desk::new(), Drives::new());
        small_bundle(&desk);
        let place = desk.place(&drives);
        let id = desk.list(&drives);
        assert_eq!(desk.save(&drives, &id, &place), None);
        let bundle = desk.journal.folder.path().join("bundles").join(&id);
        match is_all {
            true => fs::remove_dir_all(bundle.join("batches")).unwrap(),
            false => fs::remove_file(bundle.join("batches/1/pieces")).unwrap(),
        }
        let workspace = desk.workspace(&drives);
        let noted = workspace.note_pieces(&id);
        assert!(matches!(noted, Err(WorkError::Damaged)), "{noted:?}");
        workspace
            .lose_place(&place, "2027-01-02T03:04:05Z")
            .unwrap();
        workspace.note_pieces(&id).unwrap();
    }
}

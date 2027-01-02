// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A drive that's lost or dead, and another one instead of it.

use std::collections::BTreeSet;

use super::*;
use solstone_core_bundles::{KnownPlace, Todo};

use crate::take::{contents, take};

const DAY: &str = "2027-01-02T03:04:05Z";

impl Desk {
    /// A place with one bundle that's saved on it and one that's half there.
    fn one_and_a_half(&self, drives: &Drives) -> (String, String, String) {
        small_bundle(self);
        let place = self.place(drives);
        let saved = self.list(drives);
        assert_eq!(self.save(drives, &saved, &place), None);
        self.put("more/long.mov", noise(9, 600 * KIB));
        let half = self.list(drives);
        let sure = Cell::new(0);
        self.cut_off(drives, &half, &place, |step| {
            sure.set(sure.get() + usize::from(step == Step::Confirmed));
            sure.get() == 2
        });
        (place, saved, half)
    }

    fn all_known(&self, drives: &dyn Disks) -> Vec<KnownPlace> {
        self.workspace(drives).known_places().unwrap()
    }

    fn pick(&self, drives: &dyn Disks, folder: &Path) -> Result<String, WorkError> {
        let workspace = self.workspace(drives);
        let chosen = workspace.choose_place(folder, DriveKind::External, None, 1, None, false);
        chosen.map(|place| place.id)
    }
}

fn another() -> TempDir {
    tempfile::tempdir_in(std::env::temp_dir().canonicalize().unwrap()).unwrap()
}

#[test]
fn another_one_instead() {
    let (desk, drives) = (Desk::new(), Drives::new());
    let (old, saved, half) = desk.one_and_a_half(&drives);
    let before = tree(desk.drive.path());
    let workspace = desk.workspace(&drives);
    workspace.lose_place(&old, DAY).unwrap();
    // Said twice, it's still that day.
    workspace.lose_place(&old, "2027-02-02T03:04:05Z").unwrap();
    let known = desk.all_known(&drives);
    assert_eq!(known[0].lost.as_deref(), Some(DAY));
    assert!(known[0].holds.contains_key(&saved));
    assert!(desk.saved(&drives, &saved).places.is_empty());
    // Nothing is done with it.
    assert_eq!(desk.todo(&drives), []);
    for refused in [
        workspace.save_to(&half, &old),
        workspace.want_check(&old),
        workspace.check_place(&old).map(drop),
        workspace.tidy_place(&old),
    ] {
        assert!(matches!(refused, Err(WorkError::PlaceLost)), "{refused:?}");
    }

    let other = another();
    let new = desk.pick(&drives, other.path()).unwrap();
    let save = Todo::Save {
        bundle: half.clone(),
        place: new.clone(),
    };
    assert_eq!(desk.todo(&drives), [save]);
    assert_eq!(desk.save(&drives, &half, &new), None);
    assert_eq!(desk.saved(&drives, &half).places, [&*new]);
    let out = tempfile::tempdir().unwrap();
    let back = recover(other.path(), out.path(), KEY, &AtomicBool::new(false)).unwrap();
    assert_eq!((back.missing, back.not_written), (0, 0));
    same(
        &tree(desk.source.path()),
        &tree(&out.path().join(&half).join("files")),
    );
    // All that time nobody wrote on the old one.
    same(&before, &tree(desk.drive.path()));

    // It still gives things back, for as long as it's there.
    let all = contents(&workspace, &saved);
    let letter = all.iter().find(|entry| entry.path == "a.txt").unwrap().id;
    assert_eq!(take(&workspace, &saved, letter), Ok(b"a".to_vec()));
    let refused = desk.pick(&drives, desk.drive.path());
    assert!(matches!(refused, Err(WorkError::PlaceInUse)), "{refused:?}");
    assert!(desk.all_known(&drives)[0].lost.is_some());
    let away = desk.drive.path().with_extension("away");
    fs::rename(desk.drive.path(), &away).unwrap();
    assert_eq!(
        take(&workspace, &saved, letter),
        Err("place_gone".to_owned())
    );
    fs::rename(&away, desk.drive.path()).unwrap();
}

/// With no other one in use, it goes on with what it had. That counts once it
/// was read again.
#[test]
fn the_same_one_again() {
    let (desk, drives) = (Desk::new(), Drives::new());
    let (place, saved, half) = desk.one_and_a_half(&drives);
    let sure = confirmed(&desk, &half);
    assert!(!sure.is_empty());
    let workspace = desk.workspace(&drives);
    workspace.lose_place(&place, DAY).unwrap();
    assert_eq!(desk.pick(&drives, desk.drive.path()).unwrap(), place);
    let known = &desk.all_known(&drives)[0];
    assert!(known.lost.is_none() && known.holds[&saved].stale);
    let save = Todo::Save {
        bundle: half.clone(),
        place: place.clone(),
    };
    assert_eq!(desk.todo(&drives), [save, Todo::Check(place.clone())]);
    assert_eq!(desk.save(&drives, &half, &place), None);
    let there = desk.pieces();
    for name in sure {
        assert!(there.iter().any(|path| path.ends_with(&name)));
    }
    assert!(desk.all_known(&drives)[0].holds[&saved].stale);
    let checked = desk.check(&drives, &place);
    assert!(checked.done && checked.bad.is_empty());
    assert_eq!(checked.unknown, 0);
    let known = &desk.all_known(&drives)[0];
    assert!(known.holds.len() == 2 && known.holds.values().all(|held| held.full && !held.stale));
}

/// Another one was picked in between and nothing was saved on it, so the save
/// begins anew. What it had put on the first one isn't of use to anybody.
#[test]
fn back_to_the_first_one() {
    let (desk, drives) = (Desk::new(), Drives::new());
    let (place, _, half) = desk.one_and_a_half(&drives);
    let before = desk.pieces().len();
    let numbers = |pieces: &[serde_json::Value]| -> BTreeSet<u64> {
        let held = pieces.iter().filter_map(|piece| piece["holds"].as_array());
        let parts = held.flatten().map(|held| &held["part"]["number"]);
        parts.filter_map(serde_json::Value::as_u64).collect()
    };
    let log = json_lines(&workspace_file(&desk, &half, "pieces"));
    let log: Vec<_> = log.into_iter().map(|line| line["piece"].clone()).collect();
    let used = numbers(&log);
    assert!(!used.is_empty());
    desk.workspace(&drives).lose_place(&place, DAY).unwrap();
    let other = another();
    desk.pick(&drives, other.path()).unwrap();
    assert_eq!(desk.pick(&drives, desk.drive.path()).unwrap(), place);
    assert_eq!(desk.all_known(&drives).len(), 1);
    assert!(tree(other.path()).is_empty());
    assert!(desk.pieces().len() < before);
    assert_eq!(desk.save(&drives, &half, &place), None);
    // A piece that stayed there can't be taken for a part of one of these.
    let now = numbers(&json_lines(&batch_file(&desk, &half, "pieces")));
    assert!(
        !now.is_empty() && now.is_disjoint(&used),
        "{now:?} {used:?}"
    );
    let checked = desk.check(&drives, &place);
    assert!(checked.done && checked.bad.is_empty());
    assert_eq!(checked.unknown, 0);
}

/// Its pieces are on record as ones to remove, and the save is still the one
/// that they belong to. That's as far as it got when it was cut off.
#[test]
fn what_a_save_still_needs_stays() {
    let (desk, drives) = (Desk::new(), Drives::new());
    let (place, _, half) = desk.one_and_a_half(&drives);
    let log = workspace_file(&desk, &half, "pieces");
    let kept = fs::read(&log).unwrap();
    let workspace = desk.workspace(&drives);
    workspace.lose_place(&place, DAY).unwrap();
    let other = another();
    desk.pick(&drives, other.path()).unwrap();
    fs::write(&log, kept).unwrap();
    let before = desk.pieces();
    assert_eq!(desk.pick(&drives, desk.drive.path()).unwrap(), place);
    assert_eq!(desk.pieces(), before);
    assert_eq!(desk.save(&drives, &half, &place), None);
    let checked = desk.check(&drives, &place);
    assert!(checked.done && checked.bad.is_empty());
}

#[test]
fn one_with_nothing_on_it_is_forgotten() {
    let (desk, drives) = (Desk::new(), Drives::new());
    let old = desk.place(&drives);
    desk.workspace(&drives).lose_place(&old, DAY).unwrap();
    let before = tree(desk.drive.path());
    let other = another();
    let new = desk.pick(&drives, other.path()).unwrap();
    let known = desk.all_known(&drives);
    assert!(known.len() == 1 && known[0].id == new);
    same(&before, &tree(desk.drive.path()));
}

/// The one with the half is saved somewhere else by the time that the first
/// drive is there again. What it had put there isn't of use to anybody.
#[test]
fn what_was_left_on_it_goes_when_its_found() {
    for is_removed in [false, true] {
        let (desk, drives) = (Desk::new(), Drives::new());
        let (old, saved, half) = desk.one_and_a_half(&drives);
        assert!(!confirmed(&desk, &half).is_empty());
        let workspace = desk.workspace(&drives);
        workspace.lose_place(&old, DAY).unwrap();
        let other = another();
        let new = desk.pick(&drives, other.path()).unwrap();
        assert_eq!(desk.save(&drives, &half, &new), None);
        if is_removed {
            workspace.note_pieces(&half).unwrap();
            let bundles = desk.journal.folder.path().join("bundles");
            fs::remove_dir_all(bundles.join(&half)).unwrap();
            fs::create_dir_all(bundles.join("erased")).unwrap();
            fs::write(bundles.join("erased").join(&half), "").unwrap();
        }
        workspace.lose_place(&new, DAY).unwrap();
        assert_eq!(desk.pick(&drives, desk.drive.path()).unwrap(), old);
        if desk.todo(&drives).contains(&Todo::Tidy(old.clone())) {
            workspace.tidy_place(&old).unwrap();
        }
        desk.assert_tidy(&saved);
        let checked = desk.check(&drives, &old);
        assert!(checked.done && checked.bad.is_empty());
        assert_eq!(checked.unknown, 0);
        let known = desk.all_known(&drives);
        let known = known.iter().find(|place| place.id == old).unwrap();
        assert_eq!(known.holds.keys().collect::<Vec<_>>(), [&saved]);
        assert_eq!((known.left.bundles, known.left.pieces), (0, 0));
    }
}

/// Which pieces a save still needs can't be read any more, so all of them stay.
#[test]
fn nothing_goes_that_may_still_be_needed() {
    let (desk, drives) = (Desk::new(), Drives::new());
    let (place, _, half) = desk.one_and_a_half(&drives);
    let log = workspace_file(&desk, &half, "pieces");
    let kept = fs::read_to_string(&log).unwrap();
    desk.workspace(&drives).lose_place(&place, DAY).unwrap();
    let other = another();
    desk.pick(&drives, other.path()).unwrap();
    fs::write(&log, kept.replacen("{\"piece\"", "{\"pie", 1)).unwrap();
    let before = desk.pieces();
    assert_eq!(desk.pick(&drives, desk.drive.path()).unwrap(), place);
    assert_eq!(desk.pieces(), before);
}

/// Picking another one ended right after that one was ready.
#[test]
fn a_save_to_a_lost_one_begins_again() {
    let (desk, drives) = (Desk::new(), Drives::new());
    let (old, _, half) = desk.one_and_a_half(&drives);
    let before = tree(desk.drive.path());
    let workspace = desk.workspace(&drives);
    workspace.lose_place(&old, DAY).unwrap();
    assert_eq!(desk.todo(&drives), []);
    let other = another();
    let new = workspace.add_place(other.path(), DriveKind::External);
    let new = new.unwrap().id;
    let save = Todo::Save {
        bundle: half.clone(),
        place: new.clone(),
    };
    assert_eq!(desk.todo(&drives), [save]);
    assert_eq!(desk.save(&drives, &half, &new), None);
    assert_eq!(desk.saved(&drives, &half).places, [&*new]);
    assert_eq!(desk.todo(&drives), []);
    let checked = desk.check(&drives, &new);
    assert!(checked.done && checked.bad.is_empty());
    assert_eq!(checked.unknown, 0);
    same(&before, &tree(desk.drive.path()));
}

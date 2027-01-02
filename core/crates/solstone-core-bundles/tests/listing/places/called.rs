// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What bundles are called by now, in the one file that a drive has for it.

use std::rc::Rc;

use solstone_core_bundles::{Checked, Todo};

use super::renewed::{NEW, put_back, text_of};
use super::*;

impl Desk {
    /// As the journal's own pages write it down.
    pub(super) fn calls(&self, names: &[(&str, &str)]) {
        let names = names.iter().map(|(id, name)| {
            (
                id.to_string(),
                serde_json::json!({"name": name, "asked": "x"}),
            )
        });
        let bundles: serde_json::Map<_, _> = names.collect();
        let words = serde_json::json!({"places": {}, "bundles": bundles});
        let file = self.journal.folder.path().join("bundles/owner.json");
        fs::write(file, words.to_string()).unwrap();
    }

    pub(super) fn names_file(&self) -> PathBuf {
        self.ours().join("names.age")
    }

    /// What somebody reads who opens it by hand. None when it isn't there, or
    /// it's for another recovery key.
    pub(super) fn names(&self, key: &str) -> Option<Vec<(String, String)>> {
        let file = self.names_file();
        let text = file.exists().then(|| text_of(&file, key))??;
        let lines = text.lines().map(|line| line.split_once(' ').unwrap());
        Some(
            lines
                .map(|(id, name)| (id.to_owned(), name.to_owned()))
                .collect(),
        )
    }

    pub(super) fn erase(&self, drives: &dyn Disks, id: &str) {
        let bundles = self.journal.folder.path().join("bundles");
        self.workspace(drives).note_pieces(id).unwrap();
        fs::remove_dir_all(bundles.join(id)).unwrap();
        fs::create_dir_all(bundles.join("erased")).unwrap();
        fs::write(bundles.join("erased").join(id), "").unwrap();
    }
}

fn of(names: &[(&str, &str)]) -> Option<Vec<(String, String)>> {
    let names = names.iter();
    let mut names: Vec<_> = names
        .map(|(id, name)| (id.to_string(), name.to_string()))
        .collect();
    names.sort();
    Some(names)
}

fn is_fine(checked: &Checked) -> bool {
    checked.done && checked.bad.is_empty() && checked.unknown == 0
}

/// It gets there by itself, or with whatever else is done there first.
#[test]
fn a_later_name_gets_there() {
    let two = Two::new();
    let (desk, drives, place) = (&two.desk, &two.drives, &two.place);
    let [one, other] = two.ids.each_ref().map(String::as_str);
    assert!(is_fine(&desk.check(drives, place)));
    assert!(!desk.names_file().exists());

    let wanted = [Todo::Tidy(place.clone())];
    desk.calls(&[(one, "The ferry, 2019 · öre")]);
    assert_eq!(desk.todo(drives), wanted);
    desk.workspace(drives).tidy_place(place).unwrap();
    assert_eq!(desk.names(KEY), of(&[(one, "The ferry, 2019 · öre")]));
    // It's written once, and there's nothing else of it.
    assert_eq!(desk.todo(drives), []);
    let there = tree(desk.drive.path());
    assert!(is_fine(&desk.check(drives, place)));
    desk.renew(drives, place).unwrap();
    desk.workspace(drives).tidy_place(place).unwrap();
    same(&there, &tree(desk.drive.path()));

    // One that got its name on the way, and another that got a new one.
    desk.put("name.txt", "three");
    let third = desk.list(drives);
    let names = [(one, "The ferry"), (&*third, "Third"), ("x", "nobody's")];
    desk.calls(&names);
    assert_eq!(desk.save(drives, &third, place), None);
    assert_eq!(desk.names(KEY), of(&names[..2]));
    assert_eq!(desk.todo(drives), []);

    // It's away, and gets it when it's back.
    let away = desk.drive.path().join("away");
    fs::rename(desk.ours(), &away).unwrap();
    let names = [(one, "The ferry, again"), (&*third, "Third")];
    desk.calls(&names);
    assert!(desk.workspace(drives).tidy_place(place).is_err());
    assert_eq!(desk.todo(drives), []);
    fs::rename(&away, desk.ours()).unwrap();
    drives.volumes.replace(vec![desk.drive.path().into()]);
    // Its check is due too, and that's after it.
    assert_eq!(desk.todo(drives)[..1], wanted);
    desk.workspace(drives).tidy_place(place).unwrap();
    assert_eq!(desk.names(KEY), of(&names));

    // One that's gone for good takes its name along, and the last one the file.
    desk.erase(drives, one);
    desk.workspace(drives).tidy_place(place).unwrap();
    assert_eq!(desk.names(KEY), of(&names[1..2]));
    desk.erase(drives, &third);
    desk.workspace(drives).tidy_place(place).unwrap();
    assert!(!desk.names_file().exists());
    desk.calls(&[(other, "Other")]);
    desk.workspace(drives).tidy_place(place).unwrap();
    assert_eq!(desk.names(KEY), of(&[(other, "Other")]));
    assert!(!desk.todo(drives).contains(&wanted[0]));
}

/// What was stopped right before the journal had it leaves no name behind.
#[test]
fn a_bundle_that_was_stopped_has_no_name() {
    let (desk, drives) = (Desk::new(), Drives::new());
    small_bundle(&desk);
    let place = desk.place(&drives);
    let id = desk.list(&drives);
    desk.calls(&[(&*id, "Stopped")]);
    let acting = drives.at_each(|step, _| match step {
        Step::Recorded => resume_unwind(Box::new(Killed)),
        _ => Ok(()),
    });
    assert!(killed(|| desk.save(&acting, &id, &place)).is_none());
    desk.workspace(&drives).tidy_place(&place).unwrap();
    assert!(!desk.names_file().exists());
    desk.workspace(&drives).clear(&id).unwrap();
    desk.workspace(&drives).tidy_place(&place).unwrap();
    assert!(desk.pieces().is_empty() && !desk.names_file().exists());
    assert_eq!(desk.todo(&drives), []);
}

/// A backup was restored that's from before something was renamed.
#[test]
fn a_drive_can_know_more_names() {
    let two = Two::new();
    let (desk, drives, place) = (&two.desk, &two.drives, &two.place);
    let [one, other] = two.ids.each_ref().map(String::as_str);
    let bundles = desk.journal.folder.path().join("bundles");
    let before = tree(&bundles);
    desk.calls(&[(one, "One"), (other, "Other")]);
    desk.check(drives, place);

    put_back(&bundles, &before);
    desk.check(drives, place);
    assert_eq!(desk.names(KEY), of(&[(one, "One"), (other, "Other")]));
    desk.calls(&[(other, "Another")]);
    desk.check(drives, place);
    assert_eq!(desk.names(KEY), of(&[(one, "One"), (other, "Another")]));

    // And from when it was called something else. That one stays, whatever else
    // gets a new name then.
    desk.calls(&[(one, "One"), (other, "Another")]);
    desk.check(drives, place);
    let before = tree(&bundles);
    desk.calls(&[(one, "One, later"), (other, "Another")]);
    desk.check(drives, place);
    put_back(&bundles, &before);
    desk.check(drives, place);
    let later = [(one, "One, later"), (other, "Another")];
    assert_eq!(desk.names(KEY), of(&later));
    desk.calls(&[(one, "One"), (other, "The other")]);
    let file = desk.names_file();
    let full = drives.at_each(|step, path| match step {
        Step::Write if path == file => Err(io::ErrorKind::StorageFull.into()),
        _ => Ok(()),
    });
    desk.workspace(&full).tidy_place(place).unwrap();
    assert_eq!(desk.names(KEY), of(&later));
    desk.workspace(drives).tidy_place(place).unwrap();
    assert_eq!(
        desk.names(KEY),
        of(&[(one, "One, later"), (other, "The other")])
    );
    desk.calls(&[(one, "One, again"), (other, "Another")]);
    desk.workspace(drives).tidy_place(place).unwrap();
    assert_eq!(
        desk.names(KEY),
        of(&[(one, "One, again"), (other, "Another")])
    );
    // What nobody can read any more says nothing.
    fs::write(bundles.join("owner.json"), "{").unwrap();
    desk.check(drives, place);
    assert_eq!(
        desk.names(KEY),
        of(&[(one, "One, again"), (other, "Another")])
    );
}

/// Something gets a new name while another drive has this one's spot. That's no
/// reason to doubt what's known of this one.
#[test]
fn a_new_name_while_another_drive_is_there() {
    let two = Two::new();
    let (desk, drives, place) = (&two.desk, &two.drives, &two.place);
    let one = &*two.ids[0];
    let top = desk.known(drives).top.unwrap();
    drives.volumes.replace(vec![top.clone()]);
    desk.check(drives, place);
    let known = || {
        let mut known = serde_json::to_value(desk.known(drives)).unwrap();
        // That it's away is all there is to it.
        let there = known.as_object_mut().unwrap().remove("there").unwrap();
        (there.as_bool().unwrap(), known)
    };
    let (is_there, before) = known();
    assert!(is_there);
    let (away, label) = (
        desk.drive.path().join("away"),
        desk.ours().join("label.json"),
    );
    fs::rename(desk.ours(), &away).unwrap();
    let another = Desk::new();
    let workspace = another.workspace(drives);
    let added = workspace.add_place(desk.drive.path(), DriveKind::External);
    added.unwrap();
    let there = fs::read(&label).unwrap();
    desk.calls(&[(one, "One")]);
    assert_eq!(desk.todo(drives), [Todo::Tidy(place.clone())]);
    assert!(desk.workspace(drives).tidy_place(place).is_err());
    assert_eq!(desk.todo(drives), []);
    assert_eq!(known(), (false, before));
    assert_eq!(fs::read(&label).unwrap(), there);
    assert!(!desk.names_file().exists());

    fs::remove_dir_all(desk.ours()).unwrap();
    fs::rename(&away, desk.ours()).unwrap();
    drives.volumes.replace(vec![top, "/other".into()]);
    assert_eq!(desk.todo(drives)[..1], [Todo::Tidy(place.clone())]);
    desk.workspace(drives).tidy_place(place).unwrap();
    assert_eq!(desk.names(KEY), of(&[(one, "One")]));
}

/// The recovery key changes while a drive is read. What began before that seals
/// nothing more there.
#[test]
fn a_recovery_key_that_changes_during_a_check() {
    let two = Two::new();
    let (desk, drives, place) = (&two.desk, &two.drives, &two.place);
    let [one, other] = two.ids.each_ref().map(String::as_str);
    desk.calls(&[(one, "One")]);
    desk.check(drives, place);
    desk.calls(&[(one, "One"), (other, "Other")]);
    let changed = Cell::new(false);
    let acting = drives.at_each(|step, _| {
        if step == Step::Read && !changed.replace(true) {
            desk.gets_key(NEW, 1);
        }
        Ok(())
    });
    let _ = desk.workspace(&acting).check_place(place);
    assert!(changed.get());
    assert_eq!(desk.names(KEY), of(&[(one, "One")]));
}

/// It can't be written, or it can't be read. That's nobody's trouble, and the next
/// time it's tried again.
#[test]
fn nothing_goes_wrong_without_it() {
    let two = Two::new();
    let (desk, drives, place) = (&two.desk, &two.drives, &two.place);
    let [one, other] = two.ids.each_ref().map(String::as_str);
    desk.calls(&[(one, "One"), (other, "Other")]);
    desk.check(drives, place);
    let known = || {
        let mut known = desk.known(drives);
        (known.check, known.seen) = (None, String::new());
        known.checks.whole = None;
        let held = known.holds.values_mut();
        held.for_each(|held| held.checked.clear());
        serde_json::to_value(known).unwrap()
    };
    let (before, file) = (known(), desk.names_file());
    let wanted = [Todo::Tidy(place.clone())];
    for error in [io::ErrorKind::StorageFull, io::ErrorKind::Other] {
        desk.calls(&[(one, "New"), (other, "Other")]);
        let acting = drives.at_each(|step, path| match step {
            Step::Write if path == file => Err(error.into()),
            _ => Ok(()),
        });
        assert!(is_fine(&desk.check(&acting, place)));
        assert_eq!(desk.names(KEY), of(&[(one, "One"), (other, "Other")]));
        assert_eq!(desk.todo(drives), wanted);
        desk.put("name.txt", "three");
        let third = desk.list(drives);
        assert_eq!(desk.save(&acting, &third, place), None);
        desk.erase(drives, &third);
        desk.workspace(&acting).tidy_place(place).unwrap();
        assert_eq!(desk.names(KEY), of(&[(one, "One"), (other, "Other")]));
        assert_eq!(known(), before);
    }
    // Damaged, cut off, or not a file at all.
    for (n, damage) in ["junk", "", "folder"].into_iter().enumerate() {
        fs::remove_file(&file).unwrap();
        match damage {
            "folder" => fs::create_dir(&file).unwrap(),
            bytes => fs::write(&file, bytes).unwrap(),
        }
        assert!(is_fine(&desk.check(drives, place)));
        assert_eq!(known(), before);
        if n < 2 {
            assert_eq!(desk.names(KEY), of(&[(one, "New"), (other, "Other")]));
        }
    }
}

/// What's gone for good isn't named there any longer, also when there's no room
/// to say what the others are called.
#[test]
fn without_room_what_is_gone_still_goes() {
    let two = Two::new();
    let (desk, drives, place) = (&two.desk, &two.drives, &two.place);
    let [one, other] = two.ids.each_ref().map(String::as_str);
    desk.calls(&[(one, "One"), (other, "Other")]);
    desk.check(drives, place);
    desk.erase(drives, one);
    let file = desk.names_file();
    let acting = drives.at_each(|step, path| match step {
        Step::Write if path == file => Err(io::ErrorKind::StorageFull.into()),
        _ => Ok(()),
    });
    desk.workspace(&acting).tidy_place(place).unwrap();
    assert!(!file.exists());
    desk.check(drives, place);
    assert_eq!(desk.names(KEY), of(&[(other, "Other")]));
}

/// Wherever it's cut off. Once the journal says that the drive is on the new key,
/// the one before opens no names there, and not half of them either.
#[test]
fn a_new_recovery_key_opens_the_names() {
    everywhere(|at| {
        let two = Two::new();
        let (desk, drives, place) = (&two.desk, &two.drives, &two.place);
        let [one, other] = two.ids.each_ref().map(String::as_str);
        desk.calls(&[(one, "One")]);
        desk.check(drives, place);
        desk.calls(&[(one, "One"), (other, "Other")]);
        // From a time when the power went.
        let half = desk.names_file().with_extension("part");
        fs::copy(desk.names_file(), &half).unwrap();

        // Nobody has typed it in yet.
        desk.gets_key(NEW, 1);
        let there = fs::read(desk.names_file()).unwrap();
        desk.check(drives, place);
        desk.renew(drives, place).unwrap();
        desk.workspace(drives).tidy_place(place).unwrap();
        assert_eq!(fs::read(desk.names_file()).unwrap(), there);

        desk.journal.typed_in.set(true);
        let steps = Cell::new(0);
        let acting = drives.at_each(|_, _| {
            steps.set(steps.get() + 1);
            if steps.get() == at {
                resume_unwind(Box::new(Killed));
            }
            Ok(())
        });
        let done = killed(|| desk.renew(&acting, place).unwrap());
        let both = of(&[(one, "One"), (other, "Other")]);
        match desk.names(NEW) {
            Some(names) => assert_eq!(Some(names), both, "{at}"),
            None => assert_eq!(desk.names(KEY), of(&[(one, "One")]), "{at}"),
        }
        if desk.known(drives).key.is_none() {
            assert!(desk.names(KEY).is_none() && !half.exists(), "{at}");
        }
        desk.renew(drives, place).unwrap();
        assert_eq!((desk.names(NEW), desk.names(KEY)), (both, None), "{at}");
        assert!(desk.known(drives).key.is_none() && !half.exists());
        done.is_none()
    });
}

/// There's no room for it, or the journal doesn't know these names. The new key
/// doesn't wait for that, and the old one opens nothing.
#[test]
fn a_new_recovery_key_without_room_for_names() {
    for (was_there, is_half, is_full) in [
        (false, false, true),
        (true, false, true),
        (true, true, true),
        (true, true, false),
    ] {
        let two = Two::new();
        let (desk, drives, place) = (&two.desk, &two.drives, &two.place);
        let [one, _] = two.ids.each_ref().map(String::as_str);
        desk.calls(&[(one, "One")]);
        if was_there {
            desk.check(drives, place);
        }
        let (file, half) = (desk.names_file(), desk.names_file().with_extension("part"));
        if is_half {
            fs::rename(&file, &half).unwrap();
            desk.calls(&[]);
        }
        desk.gets_key(NEW, 1);
        desk.journal.typed_in.set(true);
        let acting = drives.at_each(|step, path| match step {
            Step::Write if path == file && is_full => Err(io::ErrorKind::StorageFull.into()),
            _ => Ok(()),
        });
        desk.renew(&acting, place).unwrap();
        assert!(!file.exists() && !half.exists());
        assert_eq!(desk.known(drives).key, None);
        assert_eq!(
            (desk.files_with(KEY), desk.files_with(NEW)),
            (None, Some(4))
        );
        desk.calls(&[(one, "One")]);
        assert_eq!(desk.todo(drives), [Todo::Tidy(place.clone())]);
        desk.workspace(drives).tidy_place(place).unwrap();
        assert_eq!(desk.names(NEW), of(&[(one, "One")]));
        assert_eq!(desk.todo(drives), []);
    }
}

/// Another drive comes in its place in the middle of it. What's on record then is
/// about the right one. That it's asked and then written to in the same moment is
/// all that's left.
#[test]
fn a_new_recovery_key_while_the_drives_are_swapped() {
    let swapped_at = |at: usize, knows: bool| {
        let two = Two::new();
        let (desk, drives, place) = (&two.desk, &two.drives, &two.place);
        let one = &*two.ids[0];
        desk.calls(&[(one, "One")]);
        desk.check(drives, place);
        if !knows {
            // All that there is of it is on the drive.
            desk.calls(&[]);
        }
        // Later than what both labels say, so that one is written anew.
        desk.gets_key(NEW, 4_000_000_000);
        desk.journal.typed_in.set(true);
        let away = desk.drive.path().join("away");
        fs::rename(desk.ours(), &away).unwrap();
        let another = Desk::new();
        *another.journal.key.borrow_mut() = Some(KEY.replace('Z', "Y"));
        let workspace = another.workspace(drives);
        let added = workspace.add_place(desk.drive.path(), DriveKind::External);
        added.unwrap();
        let other = desk.drive.path().join("other");
        // That one has names too, and neither they nor its label are touched.
        let names = desk.ours().join("names.age");
        fs::write(&names, "another one's").unwrap();
        let theirs = || ["names.age", "label.json"].map(|name| fs::read(other.join(name)).unwrap());
        fs::rename(desk.ours(), &other).unwrap();
        let before = theirs();
        fs::rename(&away, desk.ours()).unwrap();

        let (steps, is_swapped) = (Cell::new(0), Rc::new(Cell::new(false)));
        let swap = {
            let (ours, away, other) = (desk.ours(), away.clone(), other.clone());
            let is_swapped = Rc::clone(&is_swapped);
            Rc::new(move |is_written: bool| {
                steps.set(steps.get() + 1);
                if steps.get() >= at && !is_written && !is_swapped.replace(true) {
                    fs::rename(&ours, &away).unwrap();
                    fs::rename(&other, &ours).unwrap();
                }
            })
        };
        let acting = drives.at_each(|step, path| {
            let is_written = matches!(step, Step::Write | Step::Remove);
            swap(is_written && path.starts_with(desk.ours()));
            Ok(())
        });
        #[cfg(feature = "full-tests")]
        {
            let swap = Rc::clone(&swap);
            solstone_core_bundles::at_each_record(Some(Box::new(move |_| swap(false))));
        }
        let _ = desk.renew(&acting, place);
        #[cfg(feature = "full-tests")]
        solstone_core_bundles::at_each_record(None);
        if is_swapped.get() {
            fs::rename(desk.ours(), &other).unwrap();
            fs::rename(&away, desk.ours()).unwrap();
        }
        assert_eq!(theirs(), before, "{at}");
        drives.volumes.replace(vec![desk.drive.path().into()]);
        if desk.known(drives).key.is_none() {
            assert!(desk.names(KEY).is_none(), "{at}");
            assert_eq!(desk.files_with(KEY), None, "{at}");
        }
        desk.renew(drives, place).unwrap();
        assert!(desk.known(drives).key.is_none(), "{at}");
        assert_eq!(
            (desk.names(NEW), desk.names(KEY)),
            (of(&[(one, "One")]), None)
        );
        assert_eq!(
            (desk.files_with(KEY), desk.files_with(NEW)),
            (None, Some(4))
        );
        is_swapped.get()
    };
    everywhere(|at| swapped_at(at, false) | swapped_at(at, true));
}

/// Names of nothing that's there don't keep a drive from being given up.
#[test]
fn a_drive_that_had_names_is_given_up() {
    let two = Two::new();
    let (desk, drives, place) = (&two.desk, &two.drives, &two.place);
    let [one, other] = two.ids.each_ref().map(String::as_str);
    desk.calls(&[(one, "One"), (other, "Other")]);
    desk.check(drives, place);
    let names = fs::read(desk.names_file()).unwrap();
    for id in [one, other] {
        desk.erase(drives, id);
    }
    desk.workspace(drives).tidy_place(place).unwrap();
    assert!(!desk.names_file().exists());
    for name in ["names.age", "names.part"] {
        fs::write(desk.ours().join(name), &names).unwrap();
    }
    let other = tempfile::tempdir().unwrap();
    let workspace = desk.workspace(drives);
    let chosen = workspace.choose_place(other.path(), DriveKind::External, None, 1, None, false);
    chosen.unwrap();
    assert!(!desk.ours().exists());
    desk.place(drives);
}

/// Its setup was cut off while a list of keys was written, and then the owner
/// picks another drive. Nothing stays on the first one that would keep it from
/// being picked again.
#[test]
fn half_of_a_list_doesnt_keep_the_folder() {
    let (desk, drives) = (Desk::new(), Drives::new());
    let pulled_out = drives.at_each(|step, path| {
        if step == Step::Write && path.parent().is_some_and(|folder| folder.ends_with("keys")) {
            fs::write(path.with_extension("part"), "half")?;
            return Err(io::ErrorKind::NotConnected.into());
        }
        Ok(())
    });
    let workspace = desk.workspace(&pulled_out);
    let tried = workspace.add_place(desk.drive.path(), DriveKind::External);
    assert!(tried.is_err() && desk.lists_of_keys() == 1, "{tried:?}");
    let other = tempfile::tempdir().unwrap();
    let workspace = desk.workspace(&drives);
    let picks_other = || {
        let chosen =
            workspace.choose_place(other.path(), DriveKind::External, None, 1, None, false);
        chosen.unwrap();
    };
    picks_other();
    assert!(!desk.ours().exists());
    desk.place(&drives);

    // Nobody knows what's in this one. So all of it stays, and with the label and
    // the lists, it can still be picked.
    let strange = desk.ours().join("keys").join("1".repeat(32));
    let strange = strange.with_extension("part");
    fs::write(&strange, b"age-encryption.org/v1").unwrap();
    picks_other();
    assert!(strange.exists() && desk.lists_of_keys() == 3);
    desk.place(&drives);
}

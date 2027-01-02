// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A drive that goes from one journal to another, and what's on it comes along.

mod unlisted;

use std::collections::BTreeSet;
use std::rc::Rc;

use solstone_core_bundles::{Ask, Coming, OwnKey, Todo, Typed, WhoseKey, at_each_record};

use super::passwords::PASSWORD;
use super::renewed::{NEW, THIRD, makes_unreadable, put_back, text_of};
use super::*;
use crate::take::assert_all;

const SPARE: i64 = 64 << 20;

impl Desk {
    /// The drive is at this one now.
    fn gets_drive(&mut self, from: &mut Self) {
        std::mem::swap(&mut self.drive, &mut from.drive);
    }

    /// The disk that its folder is on is there.
    fn plugs_in(&self, drives: &Drives) {
        let top = self.known(drives).top.unwrap();
        drives.volumes.replace(vec![top]);
    }

    /// The journal's folder for bundles is as it was in a backup, which leaves
    /// out what's only for now.
    fn is_restored(&self, before: &BTreeMap<PathBuf, Is>) {
        let bundles = self.journal.folder.path().join("bundles");
        put_back(&bundles, before);
        let _ = fs::remove_dir_all(bundles.join(".workspace"));
    }

    /// What a key opens there, as the owner's own page has it.
    fn typed(&self, drives: &dyn Disks, key: &str) -> Typed {
        let workspace = self.workspace(drives);
        let sealed = workspace.sealed_on(self.drive.path()).unwrap().unwrap();
        assert_eq!(sealed.open(key), Ok(()));
        workspace.typed(&sealed, key).unwrap()
    }

    /// Whose it is, and what has to be done about the journal's own key.
    fn archive(&self, drives: &dyn Disks) -> Option<(WhoseKey, Option<OwnKey>)> {
        let workspace = self.workspace(drives);
        let sealed = workspace.sealed_on(self.drive.path()).unwrap()?;
        let archive = workspace.archive(&sealed).unwrap();
        Some((archive.key, archive.own))
    }

    fn picks(&self, drives: &dyn Disks, typed: Option<&Typed>) -> Result<String, WorkError> {
        let workspace = self.workspace(drives);
        let at = self.drive.path();
        let chosen = workspace.choose_place(at, DriveKind::External, None, 1, typed, false);
        Ok(chosen?.id)
    }

    /// As its owner does it, who has this key and types it in when it's needed.
    fn picks_with(&self, drives: &dyn Disks, key: &str) -> String {
        let is_same = self
            .archive(drives)
            .is_none_or(|(whose, _)| whose == WhoseKey::Same);
        let typed = (!is_same).then(|| self.typed(drives, key));
        self.picks(drives, typed.as_ref()).unwrap()
    }

    fn takes_in(&self, drives: &dyn Disks, place: &str) {
        let workspace = self.workspace(drives);
        workspace.take_in(place, &HashSet::new()).unwrap();
    }

    fn joins(&self, drives: &dyn Disks, key: &str) -> String {
        let place = self.picks_with(drives, key);
        self.takes_in(drives, &place);
        place
    }

    /// Does everything there is to do with the drive. Nothing of it may fail.
    fn works(&self, drives: &dyn Disks) {
        for _ in 0..20 {
            let mut done = 0;
            for todo in self.todo(drives) {
                let workspace = self.workspace(drives);
                match &todo {
                    Todo::Save { bundle, place } => workspace.save_to(bundle, place).unwrap(),
                    Todo::Renew(place) => workspace.renew_place(place).unwrap(),
                    Todo::TakeIn(place) => workspace.take_in(place, &HashSet::new()).unwrap(),
                    Todo::ReadRest(place) => workspace.read_rest(place, &HashSet::new()).unwrap(),
                    Todo::Tidy(place) => workspace.tidy_place(place).unwrap(),
                    Todo::Check(place) => assert!(workspace.check_place(place).unwrap().done),
                    _ => continue,
                }
                done += 1;
                break;
            }
            if done == 0 {
                return;
            }
        }
        panic!("it never ends: {:?}", self.todo(drives));
    }

    fn has(&self, drives: &dyn Disks) -> BTreeSet<String> {
        let saved = self.workspace(drives).saved_bundles().unwrap().saved;
        saved.into_iter().map(|bundle| bundle.id).collect()
    }

    fn saves_one(&self, drives: &dyn Disks, place: &str, name: &str) -> String {
        self.put("name.txt", name);
        let id = self.list(drives);
        assert_eq!(self.save(drives, &id, place), None);
        id
    }

    /// The names of the lists of keys that this journal knows of.
    fn known_lists(&self, place: &str) -> BTreeSet<String> {
        let place = self.place_file(place);
        let lists = place["lists"].as_array().unwrap().iter();
        lists
            .map(|list| list["name"].as_str().unwrap().to_owned())
            .collect()
    }

    fn lists_there(&self) -> BTreeSet<String> {
        let lists = fs::read_dir(self.ours().join("keys")).unwrap();
        let name = |list: fs::DirEntry| list.path().file_stem().unwrap().to_owned();
        lists
            .map(|list| name(list.unwrap()).into_string().unwrap())
            .collect()
    }

    fn label(&self) -> serde_json::Value {
        serde_json::from_slice(&fs::read(self.ours().join("label.json")).unwrap()).unwrap()
    }

    /// Everything that's sealed for a recovery key there, and not for a bundle's
    /// own, opens with this one.
    fn is_all_sealed_for(&self, key: &str) -> bool {
        let sealed = tree(&self.ours()).into_iter();
        let mut sealed = sealed.filter(|(path, is)| {
            let is_piece = path.starts_with("pieces");
            matches!(is, Is::File(..))
                && !is_piece
                && path.extension().is_some_and(|to| to == "age")
        });
        sealed.all(|(path, _)| text_of(&self.ours().join(path), key).is_some())
    }
}

/// Runs this, and ends it at the step or the record with this number, as a crash
/// would. None when it was ended.
fn ends_at<T>(drives: &Drives, at: usize, run: impl FnOnce(&dyn Disks) -> T) -> Option<T> {
    let one = move |steps: &Cell<usize>| {
        steps.set(steps.get() + 1);
        if steps.get() == at {
            resume_unwind(Box::new(Killed));
        }
    };
    let steps = Rc::new(Cell::new(0));
    let count = Rc::clone(&steps);
    at_each_record(Some(Box::new(move |_| one(&count))));
    let acting = drives.at_each(|_, _| {
        one(&steps);
        Ok(())
    });
    let done = killed(|| run(&acting));
    at_each_record(None);
    done
}

/// Two journals with a key each, and a drive that's at the first one.
struct Pair {
    one: Desk,
    other: Desk,
    drives: Drives,
    /// The first one's.
    place: String,
    ids: BTreeSet<String>,
    /// It had a password, and another has a name that it got later.
    locked: String,
    named: String,
}

impl Pair {
    fn new() -> Self {
        let Two {
            desk: one,
            drives,
            place,
            ids: [named, second],
            ..
        } = Two::new();
        let locked = one.unlocked(&drives, true);
        assert_eq!(one.save(&drives, &locked, &place), None);
        one.calls(&[(&*named, "The ferry")]);
        one.workspace(&drives).tidy_place(&place).unwrap();
        Self {
            one,
            other: Desk::with_key(NEW),
            drives,
            place,
            ids: BTreeSet::from([named.clone(), second, locked.clone()]),
            locked,
            named,
        }
    }

    fn swap(&mut self) {
        self.one.gets_drive(&mut self.other);
    }

    /// It's all there, with what it's called and its password.
    fn has_all(&self, desk: &Desk, place: &str) {
        let drives = &self.drives;
        desk.plugs_in(drives);
        assert_eq!(desk.has(drives), self.ids);
        // The first one's owner calls it that, and it has the name it came with.
        let name = desk.saved(drives, &self.named).name;
        let names = desk.names(desk.journal.key.borrow().as_ref().unwrap());
        let called = names.unwrap().into_iter().find(|(id, _)| *id == self.named);
        assert_eq!(called.unwrap().1, "The ferry");
        assert!(
            name == "The ferry" || std::ptr::eq(desk, &self.one),
            "{name}"
        );
        let password = desk.shown(drives, &self.locked);
        assert_eq!(password.as_deref(), Some(PASSWORD));
        for id in &self.ids {
            assert_all(&desk.workspace(drives), id);
        }
        desk.assert_reads_all(drives, place);
        let known = desk.known(drives);
        assert!(known.unlisted.is_empty() && known.unknown_pieces == 0);
        assert!(known.coming.is_none() && known.key.is_none() && known.there);
        let held = |id| {
            known
                .holds
                .get(id)
                .is_some_and(|held| held.full && !held.stale)
        };
        assert!(self.ids.iter().all(held), "{:?}", known.holds);
    }
}

fn is_taken_over<T>(done: Result<T, WorkError>) -> bool {
    matches!(done, Err(WorkError::TakenOver))
}

#[test]
fn typed_once_everything_is_here() {
    let mut pair = Pair::new();
    let pieces = pair.one.sealed_pieces();
    let files = pair.one.files_with(KEY);
    pair.swap();
    let Pair { other, drives, .. } = &pair;
    let before = tree(other.drive.path());
    // It was typed in just now.
    assert_eq!(other.archive(drives), Some((WhoseKey::Other, None)));
    assert!(matches!(
        other.picks(drives, None),
        Err(WorkError::NeedsKey)
    ));
    let sealed = other.workspace(drives).sealed_on(other.drive.path());
    let sealed = sealed.unwrap().unwrap();
    assert!(sealed.is_all_for(KEY) && !sealed.is_all_for(NEW));
    for key in [NEW, THIRD] {
        assert_eq!(
            sealed.open(key),
            Err(solstone_core_bundles::NotOpened::WrongKey)
        );
        assert!(other.workspace(drives).typed(&sealed, key).is_err());
    }
    same(&before, &tree(other.drive.path()));

    let place = other.picks_with(drives, KEY);
    assert_eq!(
        (other.files_with(KEY), other.files_with(NEW)),
        (None, files)
    );
    assert!(other.is_all_sealed_for(NEW));
    assert_eq!(other.sealed_pieces(), pieces);
    let label = other.label();
    assert_eq!(
        (&label["id"], &label["was"]),
        (&place.clone().into(), &[&*pair.place].into())
    );
    assert!(place != pair.place && other.lists_of_keys() == 2);
    // None of it is the journal's yet.
    assert!(other.has(drives).is_empty() && other.known(drives).coming.is_some());
    assert_eq!(other.todo(drives)[..1], [Todo::TakeIn(place.clone())]);

    let there = tree(other.drive.path());
    other.takes_in(drives, &place);
    same(&there, &tree(other.drive.path()));
    let known = other.known(drives);
    assert!(known.coming.is_none() && known.holds.len() == 3);
    // Nobody read all of it yet.
    assert!(known.holds.values().all(|held| held.stale));
    other.works(drives);
    pair.has_all(other, &place);
    same(&there, &tree(other.drive.path()));
    assert_eq!(other.todo(drives), []);
}

/// A journal without a key only takes this one when nothing there can be for one
/// that came after it. So whatever can't be read speaks against that.
#[test]
fn every_list_there_says_who_its_for() {
    let mut pair = Pair::new();
    pair.swap();
    let (other, drives) = (&pair.other, &pair.drives);
    let is_all_for = |key: &str| {
        let sealed = other.workspace(drives).sealed_on(other.drive.path());
        let sealed = sealed.unwrap().unwrap();
        assert_eq!(sealed.open(KEY), Ok(()));
        sealed.is_all_for(key)
    };
    assert!(is_all_for(KEY) && !is_all_for(NEW));
    let keys = other.ours().join("keys");
    let first = fs::read_dir(&keys).unwrap().next().unwrap().unwrap().path();
    let own = fs::read(first).unwrap();
    let theirs = {
        let desk = Desk::with_key(NEW);
        desk.put("a.txt", "a");
        let (drives, id) = (Drives::new(), desk.list(&Drives::new()));
        let place = desk.place(&drives);
        assert_eq!(desk.save(&drives, &id, &place), None);
        fs::read(desk.own_keys()).unwrap()
    };
    let last = own.len() - 5;
    let damaged = [&own[..last], b"12345"].concat();
    for (to, bytes, is_fine) in [
        ("age", Vec::new(), false),
        ("age", vec![0; own.len()], false),
        ("age", own[..50].to_vec(), false),
        ("age", theirs.clone(), false),
        ("age", theirs[..last.min(theirs.len() - 5)].to_vec(), false),
        ("age", own[..last].to_vec(), true),
        ("age", damaged, true),
        // The drive was pulled out while it was written.
        ("part", Vec::new(), false),
        ("part", theirs.clone(), false),
        ("part", own[..last].to_vec(), true),
        ("txt", Vec::new(), true),
    ] {
        let path = keys.join("0".repeat(32)).with_extension(to);
        fs::write(&path, &bytes).unwrap();
        assert_eq!(is_all_for(KEY), is_fine, "{to}, {} bytes", bytes.len());
        fs::remove_file(path).unwrap();
    }
    fs::create_dir(keys.join("0".repeat(32)).with_extension("age")).unwrap();
    assert!(!is_all_for(KEY));
}

/// What's worked out from the key goes with what was asked, also when nobody can
/// write down how that ended. So does what was cut off before it was there.
#[test]
fn what_was_typed_goes_whatever_else_fails() {
    let mut pair = Pair::new();
    pair.swap();
    let (other, drives) = (&pair.other, &pair.drives);
    let workspace = other.workspace(drives);
    let asks = other.journal.folder.path().join("bundles/.workspace/asks");
    fs::create_dir_all(&asks).unwrap();
    let cut_off = asks.join(".tmp_1_2.tmp");
    fs::write(&cut_off, "{").unwrap();
    fs::write(asks.join("ended"), "not a folder").unwrap();
    let typed = other.typed(drives, KEY);
    let ask = Ask::Place {
        folder: other.drive.path().into(),
        kind: DriveKind::External,
        volume: None,
        number: 1,
        typed: Some(typed),
        joins: true,
    };
    workspace.ask(&ask).unwrap();
    assert!(!cut_off.exists());
    let asked = workspace.asks().unwrap().remove(0);
    assert!(workspace.is_done(&asked, Ok(None)).is_err());
    assert!(workspace.asks().unwrap().is_empty());
}

/// It leaves the drive alone, and has everything of its own.
#[test]
fn the_journal_before_changes_nothing() {
    let mut pair = Pair::new();
    let late = {
        pair.one.put("name.txt", "late");
        pair.one.list(&pair.drives)
    };
    pair.swap();
    pair.other.joins(&pair.drives, KEY);
    pair.swap();
    let Pair {
        one, drives, place, ..
    } = &pair;
    let there = tree(one.drive.path());
    drives.volumes.replace(vec![one.drive.path().into()]);
    let workspace = one.workspace(drives);
    assert!(is_taken_over(workspace.check_place(place)));
    assert!(is_taken_over(workspace.save_to(&late, place)));
    let known = one.known(drives);
    assert!(known.taken_over && !known.there && known.key.is_none());
    assert!(known.is_out_of_reach() && !known.has_newer_key());
    // What it has of its own can go, and what's there stays.
    one.erase(drives, &pair.named);
    assert!(is_taken_over(workspace.tidy_place(place)));
    assert!(is_taken_over(workspace.renew_place(place)));
    assert!(
        one.todo(drives)
            .iter()
            .all(|todo| !matches!(todo, Todo::Tidy(_) | Todo::Check(_)))
    );
    assert_eq!(one.has(drives).len(), 2);
    assert!(matches!(one.picks(drives, None), Err(WorkError::NeedsKey)));
    assert_eq!(
        one.archive(drives),
        Some((WhoseKey::Other, Some(OwnKey::Change)))
    );
    same(&there, &tree(one.drive.path()));

    // Without the label, it can't say whose it is, and does nothing either.
    fs::write(one.ours().join("label.json"), "{").unwrap();
    let there = tree(one.drive.path());
    for done in [
        workspace.check_place(place).map(drop),
        workspace.tidy_place(place),
        workspace.renew_place(place),
        workspace.save_to(&late, place).map(drop),
        one.picks(drives, None).map(drop),
    ] {
        assert!(done.is_err());
    }
    same(&there, &tree(one.drive.path()));
    pair.swap();
    pair.other
        .assert_reads_all(&pair.drives, &pair.other.known(&pair.drives).id);
}

/// Wherever it's cut off, one of the two keys opens everything. The journal
/// before goes on, when it can, and then it's done again.
#[test]
fn stopped_anywhere_one_key_opens_everything() {
    let (went_on, gone) = (AtomicUsize::new(0), AtomicUsize::new(0));
    let steps = steps_of(|at| {
        let mut pair = Pair::new();
        let files = pair.one.files_with(KEY).unwrap();
        pair.swap();
        let typed = pair.other.typed(&pair.drives, KEY);
        let done = ends_at(&pair.drives, at, |disks| {
            pair.other.picks(disks, Some(&typed)).unwrap()
        });
        let opens = [KEY, NEW].map(|key| pair.other.files_with(key) == Some(files));
        assert!(opens[0] || opens[1], "{at}");
        if done.is_none() {
            // Nothing that it has counts for anything.
            let known = pair.other.workspace(&pair.drives).known_places().unwrap();
            assert!(known.iter().all(|place| place.holds.is_empty()), "{at}");
        }

        // The drive goes back, and its journal saves something there, calls it
        // something and takes something away.
        pair.swap();
        let Pair {
            one, drives, place, ..
        } = &pair;
        let lists = one.lists_there();
        let (mut more, mut goes) = (None, None);
        match one.workspace(drives).check_place(place) {
            Ok(checked) => {
                assert!(checked.done && checked.bad.is_empty() && checked.no_key.is_empty());
                assert!(opens[0], "{at}");
                let id = one.saves_one(drives, place, "more");
                one.calls(&[(&*pair.named, "The ferry"), (&*id, "More")]);
                one.works(drives);
                let second = pair.ids.iter();
                let mut second = second.filter(|id| **id != pair.named && **id != pair.locked);
                let second = second.next().unwrap().clone();
                one.erase(drives, &second);
                one.works(drives);
                (more, goes) = (Some(id), Some(second));
                went_on.fetch_add(1, Ordering::Relaxed);
            }
            Err(WorkError::TakenOver) => {
                assert_eq!(one.lists_there(), lists, "{at}");
                gone.fetch_add(1, Ordering::Relaxed);
            }
            Err(error) => panic!("{error} at {at}"),
        }
        pair.ids.extend(more.clone());
        pair.ids.retain(|id| Some(id) != goes.as_ref());

        pair.swap();
        let (other, drives) = (&pair.other, &pair.drives);
        let place = other.picks_with(drives, KEY);
        assert!(other.files_with(NEW).is_some() && other.files_with(KEY).is_none());
        assert!(other.is_all_sealed_for(NEW) && other.lists_of_keys() == 2);
        other.works(drives);
        pair.has_all(other, &place);
        if let Some(more) = &more {
            assert_eq!(other.saved(drives, more).name, "More");
        }
        // None of the lists there has a name that the journal before knows.
        assert!(
            pair.one
                .known_lists(&pair.place)
                .is_disjoint(&other.lists_there()),
            "{at}"
        );

        pair.swap();
        let (one, drives) = (&pair.one, &pair.drives);
        fs::write(one.ours().join("label.json"), "").unwrap();
        let there = one.lists_there();
        assert!(
            one.workspace(drives).check_place(&pair.place).is_err(),
            "{at}"
        );
        assert!(
            one.workspace(drives).renew_place(&pair.place).is_err(),
            "{at}"
        );
        assert_eq!(one.lists_there(), there, "{at}");
        done.is_none()
    });
    assert!(steps > 10, "{steps}");
    let (went_on, gone) = (went_on.into_inner(), gone.into_inner());
    assert!(went_on > 2 && gone > 5, "{went_on} {gone}");
}

/// Pulled out while a list is written, the drive has half of it, or all of it
/// under the name it had until then. Each try has names of its own, so none of
/// those is written again. It goes with the next try.
#[test]
fn half_of_a_list_goes() {
    let mut pair = Pair::new();
    // The journal before was about to save something. Its key is in no other
    // list there.
    pair.one.put("late.txt", "late");
    let late = pair.one.list(&pair.drives);
    let theirs = RefCell::new(PathBuf::new());
    let pulled_out = pair.drives.at_each(|step, path| {
        if step == Step::Written && path.parent().is_some_and(|folder| folder.ends_with("keys")) {
            let half = path.with_extension("part");
            fs::rename(path, &half)?;
            theirs.replace(half);
            return Err(io::ErrorKind::NotConnected.into());
        }
        Ok(())
    });
    let saved = pair.one.workspace(&pulled_out);
    let _ = saved.save_to(&late, &pair.place);
    assert!(pair.one.rests(&pair.drives, &late).is_some());
    let theirs = theirs.into_inner();
    let theirs = theirs.file_name().unwrap();
    assert_eq!(pair.one.lists_of_keys(), 3);
    pair.swap();
    let (other, drives) = (&pair.other, &pair.drives);
    let keys = other.ours().join("keys");
    let whole = fs::read(keys.join(theirs)).unwrap();
    let theirs = keys.join(theirs);
    assert!(text_of(&theirs, KEY).is_some());
    // Nobody here knows what's in this one.
    let strange = keys.join("1".repeat(32)).with_extension("part");
    fs::write(&strange, b"age-encryption.org/v1").unwrap();
    let typed = other.typed(drives, KEY);
    let halves = RefCell::new(Vec::new());
    for cut_off in [&b"age-encryption.org/v1\n-> scr"[..], &whole] {
        let pulled_out = drives.at_each(|step, path| {
            if step == Step::Write && path.starts_with(&keys) {
                let half = path.with_extension("part");
                fs::write(&half, cut_off)?;
                halves.borrow_mut().push(half);
                return Err(io::ErrorKind::NotConnected.into());
            }
            Ok(())
        });
        assert!(other.picks(&pulled_out, Some(&typed)).is_err());
        assert!(!theirs.exists() && strange.exists());
    }
    let halves = halves.into_inner();
    assert_eq!(halves.len(), 2);
    assert!(!halves[0].exists() && halves[1].exists());

    let place = other.joins(drives, KEY);
    assert!(!halves[1].exists() && strange.exists());
    assert_eq!(other.lists_of_keys(), 3);
    pair.has_all(other, &place);
}

/// The first one gets it back, with another key, and whatever was done there in
/// the meantime. Then it goes the other way once more. Each is stopped anywhere.
#[test]
fn back_and_forth() {
    let steps = steps_of(|at| {
        let mut pair = Pair::new();
        pair.swap();
        let theirs = pair.other.joins(&pair.drives, KEY);
        let more = pair.other.saves_one(&pair.drives, &theirs, "more");
        let locked = pair.other.unlocked(&pair.drives, true);
        assert_eq!(pair.other.save(&pair.drives, &locked, &theirs), None);
        pair.other.calls(&[(&*more, "More")]);
        pair.other.works(&pair.drives);
        pair.ids.extend([more.clone(), locked.clone()]);

        pair.swap();
        pair.one.gets_key(THIRD, 4_000_000_000);
        pair.one.journal.typed_in.set(true);
        let typed = pair.one.typed(&pair.drives, NEW);
        let done = ends_at(&pair.drives, at, |disks| {
            pair.one.picks(disks, Some(&typed)).unwrap()
        });
        let opens = [NEW, THIRD].map(|key| pair.one.files_with(key).is_some());
        assert!(opens[0] || opens[1], "{at}");
        if done.is_none() {
            let known = pair.one.known(&pair.drives);
            // What it had there doesn't count before it was read again.
            let is_stale = known.holds.values().all(|held| held.stale);
            assert!(!known.there, "{at}");
            assert!(!is_stale || known.key.is_none(), "{at}");
            assert!(
                is_stale || known.taken_over || opens == [true, false],
                "{at}"
            );
        }
        assert_eq!(pair.one.picks_with(&pair.drives, NEW), pair.place);
        assert_eq!(pair.one.files_with(NEW), None);
        pair.one.works(&pair.drives);
        pair.has_all(&pair.one, &pair.place);
        let (one, drives) = (&pair.one, &pair.drives);
        assert_eq!(one.saved(drives, &more).name, "More");
        assert_eq!(one.shown(drives, &locked).as_deref(), Some(PASSWORD));
        assert!(one.is_all_sealed_for(THIRD));
        let label = one.label();
        assert_eq!(label["id"], pair.place.as_str());
        assert!(
            label["was"]
                .as_array()
                .unwrap()
                .contains(&theirs.clone().into())
        );

        pair.swap();
        let there = tree(pair.other.drive.path());
        assert!(is_taken_over(
            pair.other.workspace(&pair.drives).check_place(&theirs)
        ));
        same(&there, &tree(pair.other.drive.path()));
        // It needs another key of its own, because this one opened it before.
        let wants = Some((WhoseKey::Other, Some(OwnKey::Change)));
        assert_eq!(pair.other.archive(&pair.drives), wants);
        pair.other.gets_key(KEY, 4_000_000_000);
        pair.other.journal.typed_in.set(true);
        assert_eq!(pair.other.joins(&pair.drives, THIRD), theirs);
        assert_eq!(pair.other.has(&pair.drives), pair.ids);
        pair.other.assert_reads_all(&pair.drives, &theirs);
        done.is_none()
    });
    assert!(steps > 10, "{steps}");
}

/// It was on record here, and it's pulled out at any write. Nothing of it counts
/// before it's back, and then all that's asked for is its key.
#[test]
fn pulled_out_at_any_write() {
    let steps = steps_of(|at| {
        let mut pair = Pair::new();
        pair.one.put("name.txt", "late");
        let late = pair.one.list(&pair.drives);
        pair.swap();
        pair.other.joins(&pair.drives, KEY);
        pair.swap();
        let (one, drives, place) = (&pair.one, &pair.drives, &pair.place);
        assert!(one.workspace(drives).save_to(&late, place).is_err());
        one.gets_key(THIRD, 4_000_000_000);
        one.journal.typed_in.set(true);

        let typed = one.typed(drives, NEW);
        let (steps, away) = (Cell::new(0), one.drive.path().with_extension("away"));
        let pulls = drives.at_each(|_, _| {
            steps.set(steps.get() + 1);
            if steps.get() == at {
                fs::rename(one.drive.path(), &away)?;
            }
            Ok(())
        });
        let picked = one.picks(&pulls, Some(&typed));
        let is_over = steps.get() < at;
        if away.exists() {
            // A folder that's made where it was would be on this computer's disk.
            assert!(!one.drive.path().exists(), "{at}");
            fs::rename(&away, one.drive.path()).unwrap();
        }
        assert!(is_over || picked.is_err(), "{at}");
        assert!(
            [NEW, THIRD].iter().any(|key| one.files_with(key).is_some()),
            "{at}"
        );
        if picked.is_err() {
            assert!(!one.known(drives).there, "{at}");
            assert!(one.archive(drives).unwrap().1.is_none(), "{at}");
        }
        // By itself after a restart, or its owner picks it once more.
        let again = match at % 2 {
            0 => one.picks(drives, Some(&typed)).unwrap(),
            _ => one.picks_with(drives, NEW),
        };
        assert_eq!(again, *place);
        one.works(drives);
        // What waited for it is saved too.
        assert_eq!(one.rests(drives, &late), None, "{at}");
        pair.ids.insert(late);
        pair.has_all(&pair.one, &pair.place);
        !is_over
    });
    assert!(steps > 5, "{steps}");
}

/// Something else is plugged in where it was. That stays as it is.
#[test]
fn another_drive_in_its_spot() {
    let mut pair = Pair::new();
    let third = Two::new();
    pair.swap();
    let (other, drives) = (&mut pair.other, &pair.drives);
    let typed = other.typed(drives, KEY);
    let mut spare = Desk::new();

    // An empty one, before anything was written.
    other.gets_drive(&mut spare);
    assert!(matches!(
        other.picks(drives, Some(&typed)),
        Err(WorkError::NeedsKey)
    ));
    assert!(tree(other.drive.path()).is_empty());
    // And one that has an archive of its own, with the same key even.
    let mut stranger = third.desk;
    other.gets_drive(&mut stranger);
    let there = tree(other.drive.path());
    assert!(matches!(
        other.picks(drives, Some(&typed)),
        Err(WorkError::NeedsKey)
    ));
    same(&there, &tree(other.drive.path()));
    assert!(other.workspace(drives).known_places().unwrap().is_empty());

    // Right after the journal's own list was written, and before anything there
    // was. First `stranger` has the empty one, and `spare` the right one.
    other.gets_drive(&mut spare);
    let (at, right) = (other.drive.path(), tree(other.drive.path()));
    let (away, wrong) = (at.with_extension("away"), spare.drive.path());
    let typed = other.typed(drives, KEY);
    let swaps = drives.at_each(|step, _| {
        if step == Step::OwnKeys {
            fs::rename(at, &away)?;
            fs::rename(wrong, at)?;
        }
        Ok(())
    });
    assert!(other.picks(&swaps, Some(&typed)).is_err());
    same(&there, &tree(at));
    same(&right, &tree(&away));
    assert!(other.workspace(drives).known_places().unwrap().is_empty());
    fs::rename(at, wrong).unwrap();
    fs::rename(&away, at).unwrap();

    // An empty one that's picked now has nothing to do with any of this.
    other.gets_drive(&mut stranger);
    let place = other.picks(drives, None).unwrap();
    assert_eq!(other.label()["id"], place.as_str());
    assert!(other.label().get("was").is_none());
    assert!(other.known(drives).coming.is_none());
}

/// Nothing is lost when there's no room for two more lists.
#[test]
fn a_drive_thats_full() {
    let mut pair = Pair::new();
    pair.swap();
    let (other, drives) = (&pair.other, &pair.drives);
    let files = other.files_with(KEY);
    let keys = other.ours().join("keys");
    let full = drives.at_each(|step, path| match step {
        Step::Write if path.starts_with(&keys) => Err(io::ErrorKind::StorageFull.into()),
        _ => Ok(()),
    });
    let typed = other.typed(drives, KEY);
    assert!(matches!(
        other.picks(&full, Some(&typed)),
        Err(WorkError::PlaceFull)
    ));
    assert_eq!(other.files_with(KEY), files);
    assert!(other.workspace(drives).known_places().unwrap().is_empty());
    let place = other.joins(drives, KEY);
    pair.has_all(&pair.other, &place);
}

/// It had been erased in the journal before. The one that has the drive now
/// doesn't know that, and when it goes back, it's all there again.
#[test]
fn what_was_erased_meanwhile_is_back() {
    let mut pair = Pair::new();
    pair.swap();
    let theirs = pair.other.joins(&pair.drives, KEY);
    let names = [(&*pair.named, "The ferry"), (&*pair.locked, "Locked")];
    pair.other.calls(&names);
    pair.other.works(&pair.drives);
    // It doesn't know yet that the drive isn't its own.
    for id in [&pair.named, &pair.locked] {
        pair.one.erase(&pair.drives, id);
    }
    pair.swap();
    assert!(is_taken_over(
        pair.one.workspace(&pair.drives).tidy_place(&pair.place)
    ));
    pair.one.gets_key(THIRD, 4_000_000_000);
    pair.one.journal.typed_in.set(true);
    pair.one.joins(&pair.drives, NEW);
    pair.one.works(&pair.drives);
    pair.has_all(&pair.one, &pair.place);
    let (one, drives) = (&pair.one, &pair.drives);
    assert_eq!(one.saved(drives, &pair.locked).name, "Locked");
    assert!(!one.workspace(drives).is_erased(&pair.named));
    assert!(one.on_drive(&pair.locked).exists());

    // What's erased from here on is gone, there and everywhere.
    let pieces = one.pieces().len();
    for id in [&pair.named, &pair.locked] {
        one.erase(drives, id);
    }
    one.works(drives);
    assert!(one.pieces().len() < pieces && !one.on_drive(&pair.locked).exists());
    assert!(!one.names_file().exists());
    one.works(drives);
    assert!(one.check(drives, &pair.place).done);
    assert_eq!(one.has(drives).len(), 1);
    assert!(one.known(drives).coming.is_none());

    pair.swap();
    let other = &pair.other;
    assert!(is_taken_over(
        other.workspace(&pair.drives).check_place(&theirs)
    ));
    assert_eq!(other.has(&pair.drives).len(), 3);
}

/// One that's in the Trash here doesn't come in, and goes with the Trash.
#[test]
fn what_lies_in_the_trash_stays_there() {
    let mut pair = Pair::new();
    pair.swap();
    pair.other.joins(&pair.drives, KEY);
    let bundles = pair.one.journal.folder.path().join("bundles");
    let trash = pair.one.journal.folder.path().join("trashed");
    pair.one
        .workspace(&pair.drives)
        .note_pieces(&pair.locked)
        .unwrap();
    fs::rename(bundles.join(&pair.locked), &trash).unwrap();
    pair.swap();
    let (one, drives, place) = (&pair.one, &pair.drives, &pair.place);
    one.gets_key(THIRD, 4_000_000_000);
    one.journal.typed_in.set(true);
    one.picks_with(drives, NEW);
    let trashed = HashSet::from([pair.locked.clone()]);
    one.workspace(drives).take_in(place, &trashed).unwrap();
    assert_eq!(one.has(drives).len(), 2);
    assert!(one.known(drives).unlisted.is_empty());
    let there = tree(one.drive.path());
    one.works(drives);
    same(&there, &tree(one.drive.path()));
    // Its owner has it back, and puts it there again.
    fs::rename(&trash, bundles.join(&pair.locked)).unwrap();
    one.works(drives);
    assert_eq!(one.has(drives), pair.ids);
    assert_all(&one.workspace(drives), &pair.locked);
    one.workspace(drives).note_pieces(&pair.locked).unwrap();
    fs::rename(bundles.join(&pair.locked), &trash).unwrap();

    fs::create_dir_all(bundles.join("erased")).unwrap();
    fs::write(bundles.join("erased").join(&pair.locked), "").unwrap();
    fs::remove_dir_all(trash).unwrap();
    one.works(drives);
    assert!(!one.on_drive(&pair.locked).exists());
    assert!(one.pieces().len() < there.len());
    one.assert_reads_all(drives, place);
    assert_eq!(one.has(drives).len(), 2);
    // Nothing of it's left after the next one that's saved.
    one.saves_one(drives, place, "more");
    let mut lists = one.lists_there().into_iter();
    assert!(lists.all(|list| {
        let list = one.ours().join("keys").join(list).with_extension("age");
        !text_of(&list, THIRD).unwrap().contains(&pair.locked)
    }));
    let own = text_of(&one.own_keys(), THIRD).unwrap();
    assert!(!own.contains(&pair.locked));
}

/// It goes on wherever it was stopped, and nothing on the drive changes.
#[test]
fn stopped_while_it_comes_in() {
    everywhere(|at| {
        let mut pair = Pair::new();
        pair.swap();
        let (other, drives) = (&pair.other, &pair.drives);
        let place = other.picks_with(drives, KEY);
        let there = tree(other.drive.path());
        let done = ends_at(drives, at, |disks| other.takes_in(disks, &place));
        // All that's in the journal already is whole.
        for id in other.has(drives) {
            assert_all(&other.workspace(drives), &id);
        }
        other.works(drives);
        pair.has_all(other, &place);
        same(&there, &tree(other.drive.path()));
        let left = other.journal.folder.path().join("bundles/.workspace/join");
        assert!(tree(&left).is_empty(), "{at}");
        done.is_none()
    });
}

/// One that there's no room for doesn't keep the others out.
#[test]
fn without_room_for_one_of_them() {
    let mut pair = Pair::new();
    for n in 0..800 {
        pair.one.put(&format!("many/{n:04}.txt"), "");
    }
    let large = pair.one.saves_one(&pair.drives, &pair.place, "large");
    let list = |id: &String| {
        let batch = fs::read(batch_file(&pair.one, id, "batch.json")).unwrap();
        let batch: serde_json::Value = serde_json::from_slice(&batch).unwrap();
        let lists = batch["lists"].as_array().unwrap().iter();
        let lists = lists.map(|list| list["length"].as_i64().unwrap());
        lists.collect::<Vec<_>>()
    };
    let small = pair.ids.iter().flat_map(list).max().unwrap();
    // It's in several pieces, and there's room for some of them.
    let most = list(&large);
    assert!(
        most.len() > 2 && most.iter().sum::<i64>() > 4 * small,
        "{most:?}"
    );
    pair.swap();
    let (other, drives) = (&pair.other, &pair.drives);
    let place = other.picks_with(drives, KEY);
    let spare = &other.journal.spare;
    let enough = spare.get();
    let needs = || match other.known(drives).coming.unwrap() {
        Coming {
            rest: Rest::Paused(Pause::NoRoom { free_up }),
            done,
            of,
            ..
        } if done == of => free_up as i64,
        coming => panic!("{coming:?}"),
    };
    spare.set(SPARE + most.iter().sum::<i64>());
    other.takes_in(drives, &place);
    assert_eq!(other.has(drives), pair.ids);
    // It waits for that, and for no more than it needs. What it found out about
    // each piece so far takes some room as well.
    let left = || spare.get() - other.journal.spare().unwrap();
    let longest = most.iter().max().unwrap();
    assert_eq!(needs(), longest + left(), "{most:?}");
    let goes_on = || other.todo(drives).contains(&Todo::TakeIn(place.clone()));
    let half = needs() / 2;
    spare.set(spare.get() + half);
    assert!(!goes_on());
    other.takes_in(drives, &place);
    assert_eq!(needs(), longest + left() - half);
    spare.set(spare.get() + needs());
    assert!(goes_on());
    other.takes_in(drives, &place);
    pair.ids.insert(large);
    assert_eq!(other.has(drives), pair.ids);
    assert!(other.known(drives).coming.is_none());
    spare.set(enough);
    other.works(drives);
    pair.has_all(other, &place);
}

/// Nothing that the journal doesn't know is ever removed, and it's counted.
#[test]
fn what_it_doesnt_know_stays() {
    let mut pair = Pair::new();
    let batch = batch_file(&pair.one, &pair.named, "batch.json");
    let batch: serde_json::Value = serde_json::from_slice(&fs::read(batch).unwrap()).unwrap();
    let list = batch["lists"][0]["name"].as_str().unwrap();
    let list = pair
        .one
        .pieces()
        .into_iter()
        .find(|piece| piece.file_stem().unwrap() == list);
    let list = list
        .unwrap()
        .strip_prefix(pair.one.drive.path())
        .unwrap()
        .to_owned();
    pair.swap();
    let at = pair.other.drive.path().join(&list);
    let length = fs::metadata(&at).unwrap().len();
    fs::File::options()
        .write(true)
        .open(&at)
        .unwrap()
        .set_len(length / 2)
        .unwrap();
    // A piece of somebody else's, and something that was never ours.
    let name = solstone_core_bundles::new_id().unwrap();
    let strange = pair.other.ours().join("pieces").join(&name[..2]);
    fs::create_dir_all(&strange).unwrap();
    fs::write(strange.join(format!("{name}.age")), noise(5, 5000)).unwrap();
    fs::write(pair.other.ours().join("mine.txt"), "mine").unwrap();

    let (other, drives) = (&pair.other, &pair.drives);
    let place = other.picks_with(drives, KEY);
    let there = tree(other.drive.path());
    other.works(drives);
    let known = other.known(drives);
    // It can't say whose the damaged one is either.
    assert!(
        known.coming.is_none() && known.unknown_pieces == 2,
        "{known:?}"
    );
    // Whose bundle that list was is in all of its other pieces.
    assert!(known.unlisted.is_empty());
    assert_eq!(other.has(drives), pair.ids);
    assert!(other.saved(drives, &pair.named).no_list.is_some());
    // Saving and erasing others there changes nothing of it.
    let id = other.saves_one(drives, &place, "more");
    other.erase(drives, &id);
    other.works(drives);
    other.gets_key(THIRD, 4_000_000_000);
    other.journal.typed_in.set(true);
    other.works(drives);
    assert_eq!(other.files_with(NEW), None);
    let after = tree(other.drive.path());
    for (path, is) in &there {
        let is_sealed = path.starts_with("solstone-archive/pieces") && matches!(is, Is::File(..));
        assert!(!is_sealed || after.get(path) == Some(is), "{path:?}");
    }
    assert!(other.ours().join("mine.txt").exists());
    assert_eq!(other.files_with(KEY), None);
    let keys = text_of(&other.own_keys(), THIRD).unwrap();
    assert!(keys.contains(&pair.named), "its key has to stay");
}

/// The journal was restored from before its last bundle. That's the same drive,
/// with the same key, and the bundle comes back by itself.
#[test]
fn restored_from_before_the_newest() {
    let pair = Pair::new();
    let (one, drives, place) = (&pair.one, &pair.drives, &pair.place);
    let bundles = one.journal.folder.path().join("bundles");
    let before = tree(&bundles);
    let newest = one.saves_one(drives, place, "newest");
    one.calls(&[(&*pair.named, "The ferry"), (&*newest, "Newest")]);
    one.works(drives);
    one.is_restored(&before);
    let there = tree(one.drive.path());
    assert_eq!(one.archive(drives), None);
    // The first time, nobody can read what the new one's key is in.
    let lists = one.lists_there().into_iter();
    let keys = one.ours().join("keys");
    let lists = lists.map(|list| keys.join(list).with_extension("age"));
    let lists: Vec<_> = lists.map(|list| (makes_unreadable(&list), list)).collect();
    let tidies = Todo::Tidy(place.clone());
    assert!(one.todo(drives).contains(&tidies));
    let _ = one.workspace(drives).tidy_place(place);
    assert!(one.known(drives).coming.is_none());
    assert!(one.todo(drives).contains(&tidies));
    for (bytes, list) in &lists {
        fs::write(list, bytes).unwrap();
    }
    // Nothing there counts before it's all looked through.
    let stale = |is: bool| {
        one.known(drives)
            .holds
            .values()
            .all(|held| held.stale == is)
    };
    assert!(stale(false));
    one.workspace(drives).tidy_place(place).unwrap();
    assert!(one.known(drives).coming.is_some() && stale(true));
    assert!(one.todo(drives).contains(&Todo::TakeIn(place.clone())));
    one.works(drives);
    assert!(stale(false));
    assert_eq!(one.has(drives).len(), 4);
    assert_eq!(one.saved(drives, &newest).name, "Newest");
    one.assert_reads_all(drives, place);
    let pieces = |tree: &BTreeMap<PathBuf, Is>| {
        let is_piece = |path: &&PathBuf| path.starts_with("solstone-archive/pieces");
        tree.keys().filter(is_piece).cloned().collect::<Vec<_>>()
    };
    assert_eq!(pieces(&there), pieces(&tree(one.drive.path())));
}

/// What opens another's drive is for right now, and for that drive.
#[test]
fn what_was_typed_is_over_after_a_day() {
    let mut pair = Pair::new();
    pair.swap();
    let (other, drives) = (&pair.other, &pair.drives);
    let typed = other.typed(drives, KEY);
    let mut old = serde_json::to_value(&typed).unwrap();
    assert!(!old.to_string().to_uppercase().contains(KEY));
    assert!(!old.to_string().contains(&*bundle_secret(KEY)));
    let day = Duration::from_secs(24 * 60 * 60 + 1);
    old["at"] = (jiff::Timestamp::now() - day).to_string().into();
    let there = tree(other.drive.path());
    let old: Typed = serde_json::from_value(old).unwrap();
    assert!(matches!(
        other.picks(drives, Some(&old)),
        Err(WorkError::NeedsKey)
    ));
    // Another journal can't open it either.
    let mut third = Desk::with_key(THIRD);
    third.gets_drive(&mut pair.other);
    assert!(matches!(
        third.picks(drives, Some(&typed)),
        Err(WorkError::NeedsKey)
    ));
    same(&there, &tree(third.drive.path()));
}

/// The journal's own keys from before open nothing there afterwards.
#[test]
fn nothing_is_sealed_for_a_key_from_before() {
    let mut pair = Pair::new();
    *pair.other.journal.key.borrow_mut() = Some(THIRD.to_owned());
    pair.other.gets_key(NEW, 1_800_000_000);
    pair.swap();
    let (other, drives) = (&pair.other, &pair.drives);
    // Nobody showed that they have the new one.
    let typed = other.typed(drives, KEY);
    let there = tree(other.drive.path());
    assert!(other.picks(drives, Some(&typed)).is_err());
    same(&there, &tree(other.drive.path()));
    other.journal.typed_in.set(true);
    let place = other.joins(drives, KEY);
    other.works(drives);
    assert!(other.is_all_sealed_for(NEW));
    for file in [other.names_file(), other.on_drive(&pair.locked)] {
        let opens = [KEY, THIRD, NEW].map(|key| text_of(&file, key).is_some());
        assert_eq!(opens, [false, false, true]);
    }
    pair.has_all(other, &place);
}

impl Desk {
    /// What's laid out for a bundle, by name.
    fn laid_out(&self, id: &str) -> BTreeMap<PathBuf, Vec<u8>> {
        let bundle = self.journal.folder.path().join("bundles").join(id);
        let files = tree(&bundle).into_iter();
        let files = files.filter_map(|(path, is)| match is {
            Is::File(bytes, ..) => Some((path, bytes)),
            _ => None,
        });
        files
            .filter(|(path, _)| !path.ends_with("password.age"))
            .collect()
    }
}

/// Every record of a bundle is byte for byte what the journal before has.
#[test]
fn the_same_as_in_the_journal_before() {
    let mut pair = Pair::new();
    let (one, drives) = (&pair.one, &pair.drives);
    fs::remove_dir_all(one.source.path()).unwrap();
    a_bit_of_everything(one);
    one.put("deep.zip", crate::take::deep());
    one.put("left out.txt", "left out");
    // A pipe, and another name for a file.
    let mut tar = tar::Builder::new(Vec::new());
    for (kind, name) in [(b'0', "letter.txt"), (b'6', "pipe"), (b'1', "the same")] {
        let mut header = tar::Header::new_gnu();
        header.set_entry_type(tar::EntryType::new(kind));
        header.set_mode(0o644);
        if kind == b'1' {
            header.set_link_name("letter.txt").unwrap();
        }
        header.set_size(0);
        tar.append_data(&mut header, name, &b""[..]).unwrap();
    }
    one.put("old.tar", tar.into_inner().unwrap());
    let root = one.source.path();
    let rich = one.list(drives);
    fs::remove_file(root.join("left out.txt")).unwrap();
    // It gets longer while it's saved, and is saved as it was then.
    let grows = Cell::new(false);
    let acting = drives.at_each(|step, path| {
        if step == Step::Source && path.ends_with("just alone.bin") && !grows.replace(true) {
            fs::write(path, noise(9, 20 * KIB))?;
        }
        Ok(())
    });
    assert!(one.save(&acting, &rich, &pair.place).is_some());
    let yes = one.yes(drives, &rich);
    assert_eq!(one.save_without(drives, &rich, &pair.place, &yes), None);
    pair.ids.insert(rich.clone());
    pair.swap();
    pair.other.joins(&pair.drives, KEY);
    pair.other.works(&pair.drives);
    assert_eq!(pair.other.has(&pair.drives), pair.ids);
    for id in &pair.ids {
        let (mut theirs, mut ours) = (pair.one.laid_out(id), pair.other.laid_out(id));
        // Its name is the one it had last.
        let about = Path::new("bundle.json");
        let (before, now) = (theirs.remove(about), ours.remove(about));
        let parse = |about: Option<Vec<u8>>| {
            serde_json::from_slice::<serde_json::Value>(&about.unwrap()).unwrap()
        };
        let (mut before, now) = (parse(before), parse(now));
        if *id == pair.named {
            before["name"] = "The ferry".into();
        }
        assert_eq!(before, now);
        let names = |of: &BTreeMap<PathBuf, Vec<u8>>| of.keys().cloned().collect::<Vec<_>>();
        assert_eq!(names(&theirs), names(&ours));
        for (path, bytes) in &theirs {
            assert!(ours[path] == *bytes, "{path:?} of {id}");
        }
    }
    let saved = pair.other.saved(&pair.drives, &rich);
    assert!(saved.not_saved >= 1, "{saved:?}");
}

/// Whatever is missing because the drive isn't there isn't damaged.
#[test]
fn pulled_out_while_it_comes_in() {
    everywhere(|at| {
        let mut pair = Pair::new();
        pair.swap();
        let (other, drives) = (&pair.other, &pair.drives);
        let place = other.picks_with(drives, KEY);
        let (steps, away) = (Cell::new(0), other.drive.path().with_extension("away"));
        let pulls = drives.at_each(|_, _| {
            steps.set(steps.get() + 1);
            if steps.get() == at {
                fs::rename(other.drive.path(), &away)?;
                // Sometimes the folder it was on stays.
                if at.is_multiple_of(2) {
                    fs::create_dir(other.drive.path())?;
                }
            }
            Ok(())
        });
        let took = other.workspace(&pulls).take_in(&place, &HashSet::new());
        let is_over = steps.get() < at;
        if away.exists() {
            let _ = fs::remove_dir(other.drive.path());
            assert!(!other.drive.path().exists(), "{at}");
            fs::rename(&away, other.drive.path()).unwrap();
        }
        let known = other.known(drives);
        assert!(
            known.unlisted.is_empty() && known.unknown_pieces == 0,
            "{at}"
        );
        assert!(
            known
                .holds
                .values()
                .all(|held| held.stale && held.unreadable == 0)
        );
        assert!(took.is_ok() || known.coming.is_some(), "{at}");
        // It's plugged in again, and that's all.
        other.workspace(drives).want_check(&place).unwrap();
        drives.volumes.replace(vec![other.drive.path().into()]);
        other.takes_in(drives, &place);
        other.works(drives);
        pair.has_all(other, &place);
        !is_over
    });
}

/// The journal before had the drive in between, and only then does the other one
/// get to what was asked for before that. What was typed in opens nothing there
/// any more, and nothing is done without it.
#[test]
fn too_late_for_what_was_typed() {
    let went_on = AtomicUsize::new(0);
    let steps = steps_of(|at| {
        let mut pair = Pair::new();
        pair.swap();
        let typed = pair.other.typed(&pair.drives, KEY);
        let done = ends_at(&pair.drives, at, |disks| {
            pair.other.picks(disks, Some(&typed)).unwrap()
        });
        pair.swap();
        let is_its_own = pair.one.archive(&pair.drives).is_none();
        let key = match is_its_own {
            true => KEY,
            false => THIRD,
        };
        if is_its_own {
            went_on.fetch_add(1, Ordering::Relaxed);
        } else {
            pair.one.gets_key(THIRD, 4_000_000_000);
            pair.one.journal.typed_in.set(true);
        }
        pair.one.picks_with(&pair.drives, NEW);
        pair.one.works(&pair.drives);
        let more = pair.one.saves_one(&pair.drives, &pair.place, "more");
        pair.one.works(&pair.drives);
        pair.ids.insert(more);

        pair.swap();
        let (other, drives) = (&pair.other, &pair.drives);
        let there = tree(other.drive.path());
        for typed in [Some(&typed), None] {
            let picked = other.picks(drives, typed);
            assert!(
                matches!(picked, Err(WorkError::NeedsKey)),
                "{at}: {picked:?}"
            );
        }
        same(&there, &tree(other.drive.path()));
        if !is_its_own {
            // No drive goes back to a key that it had before.
            other.gets_key(KEY, 4_000_000_000);
            other.journal.typed_in.set(true);
        }
        let place = other.picks_with(drives, key);
        other.works(drives);
        pair.has_all(other, &place);
        done.is_none()
    });
    assert!(steps > 10 && went_on.into_inner() > 2, "{steps}");
}

/// The journal doesn't know the drive's newer key, and its owner types it in.
/// That's enough, whatever else there is that doesn't open.
#[test]
fn a_newer_key_beside_something_that_doesnt_open() {
    for is_damaged in [true, false] {
        let two = Two::new();
        let (desk, drives, place) = (&two.desk, &two.drives, &two.place);
        let bundles = desk.journal.folder.path().join("bundles");
        let before = tree(&bundles);
        desk.gets_key(NEW, 4_000_000_000);
        desk.journal.typed_in.set(true);
        desk.renew(drives, place).unwrap();
        // It's a copy from before that, and then it gets a key of its own.
        put_back(&bundles, &before);
        *desk.journal.key.borrow_mut() = Some(KEY.to_owned());
        desk.journal.earlier.take();
        desk.gets_key(THIRD, 4_000_000_100);
        desk.journal.typed_in.set(true);
        let strange = Desk::with_key(&KEY.replace('Z', "Y"));
        strange.place(&Drives::new());
        let from = match is_damaged {
            true => desk,
            false => &strange,
        };
        let list = from.lists_there().pop_first().unwrap();
        let list = from.ours().join("keys").join(list);
        let mut list = fs::read(list.with_extension("age")).unwrap();
        list.truncate(list.len() - usize::from(is_damaged));
        let name = solstone_core_bundles::new_id().unwrap();
        let path = desk.ours().join("keys").join(name).with_extension("age");
        fs::write(&path, &list).unwrap();
        let newer = desk.workspace(drives).check_place(place);
        assert!(
            matches!(newer, Err(WorkError::NewerKey { .. })),
            "{newer:?}"
        );
        // That key's date is in the future, so nobody knows which came first.
        let wants = Some((WhoseKey::Other, Some(OwnKey::Type)));
        assert_eq!(desk.archive(drives), wants);
        let typed = desk.typed(drives, NEW);
        assert_eq!(desk.picks(drives, Some(&typed)).unwrap(), *place);
        desk.works(drives);
        desk.assert_reads_all(drives, place);
        // A damaged list for it is still there, and that's all it can say.
        let nothing = desk.back_with(NEW).map(drop).unwrap_err();
        let is_for_it = matches!(nothing, RecoverError::KeysDamaged);
        assert_eq!(is_for_it, is_damaged, "{nothing}");
        assert!(is_for_it || matches!(nothing, RecoverError::WrongKey));
        assert!(fs::read(&path).unwrap() == list);
    }
}

/// Whose the drive is by now is looked at once after something was mounted, and
/// nothing on it changes by that.
#[test]
fn looked_for_once_after_each_mount() {
    let mut pair = Pair::new();
    let has_to = |desk: &Desk, drives: &Drives| {
        let workspace = desk.workspace(drives);
        workspace.has_to_look_for_drives().unwrap()
    };
    let look = |desk: &Desk, drives: &Drives| {
        let there = tree(desk.drive.path());
        desk.workspace(drives).look_for_drives().unwrap();
        assert!(tree(desk.drive.path()) == there);
        assert!(!has_to(desk, drives));
        desk.known(drives).taken_over
    };
    pair.one.plugs_in(&pair.drives);
    assert!(has_to(&pair.one, &pair.drives));
    assert!(!look(&pair.one, &pair.drives));

    // It goes, and comes back from another journal.
    pair.drives.volumes.take();
    assert!(!has_to(&pair.one, &pair.drives));
    pair.swap();
    let other = pair.other.joins(&pair.drives, KEY);
    pair.swap();
    assert!(!has_to(&pair.one, &pair.drives));
    pair.one.plugs_in(&pair.drives);
    assert!(has_to(&pair.one, &pair.drives));
    assert!(look(&pair.one, &pair.drives));

    // The journal was off, so the drive can have been anywhere.
    pair.one.workspace(&pair.drives).forget_looks().unwrap();
    assert!(has_to(&pair.one, &pair.drives));
    assert!(look(&pair.one, &pair.drives));

    // A drive that isn't there ends the look, and it isn't done over and over.
    pair.other.workspace(&pair.drives).forget_looks().unwrap();
    assert!(has_to(&pair.other, &pair.drives));
    assert!(!look(&pair.other, &pair.drives));
    // One that's given up, or lost, isn't looked for at all.
    let workspace = pair.other.workspace(&pair.drives);
    workspace.forget_looks().unwrap();
    workspace
        .lose_place(&other, "2026-12-30T12:00:00Z")
        .unwrap();
    assert!(!has_to(&pair.other, &pair.drives));
    let workspace = pair.one.workspace(&pair.drives);
    workspace.forget_looks().unwrap();
    workspace.turn_off().unwrap();
    assert!(!has_to(&pair.one, &pair.drives));
}

/// A restored journal looks before it does anything else, and what it found then
/// isn't forgotten when there's another drive in the same spot.
#[test]
fn taken_over_and_then_restored() {
    let mut pair = Pair::new();
    let before = tree(&pair.one.journal.folder.path().join("bundles"));
    pair.swap();
    pair.other.joins(&pair.drives, KEY);
    pair.swap();
    let (one, drives, place) = (&pair.one, &pair.drives, &pair.place);
    one.is_restored(&before);
    let plugs_in = || {
        drives.volumes.take();
        one.workspace(drives).mounts().unwrap();
        one.plugs_in(drives);
        one.workspace(drives).look_for_drives().unwrap();
    };
    plugs_in();
    assert!(one.known(drives).taken_over);
    let away = one.source.path().with_extension("away");
    fs::rename(one.drive.path(), &away).unwrap();
    fs::create_dir_all(one.ours()).unwrap();
    plugs_in();
    for todo in one.todo(drives) {
        let workspace = one.workspace(drives);
        let _ = match &todo {
            Todo::Tidy(place) => workspace.tidy_place(place),
            Todo::Check(place) => workspace.check_place(place).map(drop),
            _ => continue,
        };
    }
    let known = one.known(drives);
    assert!(known.taken_over || known.another, "{known:?}");
    assert_eq!(known.id, *place);
    fs::remove_dir_all(away).unwrap();
}

/// That can be the first thing a restored journal writes there, and its folder
/// is as private as ever. Nothing is written through a link.
#[cfg(unix)]
#[test]
fn a_look_in_a_restored_journal() {
    let pair = Pair::new();
    let (one, drives) = (&pair.one, &pair.drives);
    let bundles = one.journal.folder.path().join("bundles");
    one.is_restored(&tree(&bundles));
    let folder = bundles.join(".workspace");
    assert!(!folder.exists());
    let has_to = || one.workspace(drives).has_to_look_for_drives().unwrap();
    assert!(has_to());
    let mode = fs::metadata(&folder).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o700);
    assert!(has_to());

    let elsewhere = tempfile::tempdir().unwrap();
    let moved = elsewhere.path().join("bundles");
    fs::rename(&bundles, &moved).unwrap();
    symlink(&moved, &bundles).unwrap();
    let before = tree(&moved);
    assert!(!has_to());
    assert!(tree(&moved) == before);
}

/// Each try costs a good part of a second, and nobody waits long for a drive to
/// say something about itself.
#[test]
fn each_key_is_tried_once_on_what_is_there() {
    let mut pair = Pair::new();
    pair.swap();
    pair.other.joins(&pair.drives, KEY);
    pair.swap();
    let (one, drives) = (&pair.one, &pair.drives);
    one.gets_key(THIRD, 4_000_000_000);
    let workspace = one.workspace(drives).for_a_question();
    let before = solstone_core_bundles::lists_tried();
    let there = workspace.drive(one.drive.path()).unwrap().archive.unwrap();
    assert_eq!(there.key, WhoseKey::Other);
    // It had two keys, and the two lists there are the same.
    assert_eq!(solstone_core_bundles::lists_tried() - before, 2);
}

/// One of the lists from the journal before couldn't be read at the end, and it
/// reads again later. Everything in it is known, unless it's not what it was.
#[test]
fn a_list_from_before_that_reads_again() {
    let (went, stayed) = (AtomicUsize::new(0), AtomicUsize::new(0));
    let steps = steps_of(|at| {
        let mut pair = Pair::new();
        let list = pair.one.lists_there().pop_first().unwrap();
        pair.swap();
        let (other, drives) = (&pair.other, &pair.drives);
        let list = other.ours().join("keys").join(list).with_extension("age");
        let typed = other.typed(drives, KEY);
        let done = ends_at(drives, at, |disks| {
            other.picks(disks, Some(&typed)).unwrap()
        });
        if done.is_some() || !list.exists() {
            return done.is_none();
        }
        let mut bytes = makes_unreadable(&list);
        let place = match other.picks(drives, Some(&typed)) {
            Ok(place) => place,
            // It's the last one there that the typed key opens.
            Err(WorkError::NeedsKey) => return true,
            Err(error) => panic!("{error} at {at}"),
        };
        let known = other.known_lists(&place);
        let name = list.file_stem().unwrap().to_str().unwrap();
        // As long as nobody can read it, the other journal's key may open it.
        // One that isn't on record is only noticed once it reads again.
        let may_open = other.known(drives).key.is_some();
        assert_eq!(may_open, known.contains(name), "{at}");
        let is_whole = at % 2 == 0;
        bytes.truncate(bytes.len() - usize::from(!is_whole));
        fs::write(&list, bytes).unwrap();
        other.works(drives);
        pair.has_all(other, &place);
        other.saves_one(drives, &place, "more");
        if known.contains(name) {
            assert_eq!(list.exists(), !is_whole, "{at}");
            assert_eq!(other.known(drives).key, None, "{at}");
            let so = if is_whole { &went } else { &stayed };
            so.fetch_add(1, Ordering::Relaxed);
        }
        true
    });
    let (went, stayed) = (went.into_inner(), stayed.into_inner());
    assert!(
        steps > 10 && went > 0 && stayed > 0,
        "{steps} {went} {stayed}"
    );
}

/// The same, and by then every list of this journal's own is gone or damaged.
/// Nobody else has those keys any more, so it stays. That's so before anything
/// there was looked at, and after that when nothing could come in.
#[test]
fn a_list_from_before_that_is_the_last_one() {
    for is_over in [false, true] {
        let (pair, place, list, bytes) = (1..200)
            .step_by(4)
            .find_map(|at| unread_at_the_end(at, is_over))
            .unwrap();
        let (other, drives) = (&pair.other, &pair.drives);
        if is_over {
            other.takes_in(drives, &place);
            assert!(other.known(drives).coming.is_none());
        }
        fs::write(&list, &bytes).unwrap();
        fs::remove_file(other.own_keys()).unwrap();
        for (path, bytes) in other.keys() {
            if path != list {
                fs::write(&path, &bytes[..bytes.len() - 1]).unwrap();
            }
        }
        for _ in 0..2 {
            let _ = other.workspace(drives).check_place(&place);
            assert!(fs::read(&list).unwrap() == bytes, "{is_over}");
        }
        // And the other journal's key may still be needed.
        assert!(other.known(drives).key.is_some());
        other.saves_one(drives, &place, "more");
        assert!(fs::read(&list).unwrap() == bytes, "{is_over}");
        assert!(other.known(drives).key.is_some());
        assert!(other.files_with(KEY).is_some());
    }
}

/// One that was taken over while a list of the other journal's couldn't be read,
/// with that list. None when it wasn't on record by then. With `all_damaged`,
/// keys are all that's whole there.
fn unread_at_the_end(at: usize, all_damaged: bool) -> Option<(Pair, String, PathBuf, Vec<u8>)> {
    let mut pair = Pair::new();
    for piece in pair.one.pieces().into_iter().filter(|_| all_damaged) {
        fs::write(piece, noise(5, 5000)).unwrap();
    }
    let name = pair.one.lists_there().pop_first().unwrap();
    pair.swap();
    let list = pair.other.ours().join("keys").join(&name);
    let list = list.with_extension("age");
    let typed = pair.other.typed(&pair.drives, KEY);
    let done = ends_at(&pair.drives, at, |disks| {
        pair.other.picks(disks, Some(&typed)).unwrap()
    });
    assert!(done.is_none() && list.exists(), "{at}");
    let bytes = makes_unreadable(&list);
    let place = pair.other.picks(&pair.drives, Some(&typed)).ok()?;
    let is_recorded = pair.other.known_lists(&place).contains(&name);
    is_recorded.then_some((pair, place, list, bytes))
}

/// It was pulled out before the work began, and the folder that it was mounted on
/// is still there. That's no drive to begin an archive on.
#[test]
fn only_the_folder_is_left() {
    let mut pair = Pair::new();
    pair.swap();
    let (other, drives) = (&pair.other, &pair.drives);
    let typed = other.typed(drives, KEY);
    let left = tempfile::tempdir_in(other.drive.path().parent().unwrap()).unwrap();
    for typed in [None, Some(&typed)] {
        let workspace = other.workspace(drives);
        let chosen = workspace.choose_place(left.path(), DriveKind::External, None, 1, typed, true);
        assert!(matches!(chosen, Err(WorkError::PlaceGone)), "{chosen:?}");
        assert!(fs::read_dir(left.path()).unwrap().next().is_none());
        assert!(other.workspace(drives).places().unwrap().is_empty());
    }
    other.joins(drives, KEY);
}

/// The same, and it's pulled out once the work has begun to read it.
#[test]
fn only_the_folder_is_left_by_then() {
    /// That's asked for after it was there, and before its lists are read.
    struct Pulls<'a>(&'a Journal, PathBuf, PathBuf);
    impl Recovery for Pulls<'_> {
        fn key(&self) -> io::Result<Option<String>> {
            let _ = fs::rename(&self.1, &self.2);
            self.0.key()
        }
        fn typed_at(&self) -> io::Result<Option<i64>> {
            self.0.typed_at()
        }
        fn bind(&self) -> Result<String, NotBound> {
            self.0.bind()
        }
    }
    for was_tried in [false, true] {
        let mut pair = Pair::new();
        // This one needs nothing typed in.
        pair.other = Desk::with_key(KEY);
        pair.swap();
        let (other, drives) = (&pair.other, &pair.drives);
        let (ours, away) = (other.ours(), other.drive.path().join("away"));
        let at = other.drive.path();
        let on_record = || {
            let places = other.journal.folder.path().join("bundles/places");
            fs::read_dir(places).map_or(0, Iterator::count)
        };
        if was_tried {
            // Another drive was there once, and setting it up went wrong.
            fs::rename(&ours, &away).unwrap();
            let full = drives.at_each(|step, _| match step {
                Step::Write => Err(io::ErrorKind::StorageFull.into()),
                _ => Ok(()),
            });
            let tried = other.workspace(&full).add_place(at, DriveKind::External);
            assert!(tried.is_err() && on_record() == 1, "{tried:?}");
            fs::remove_dir(&ours).unwrap();
            fs::rename(&away, &ours).unwrap();
        }
        let pulls = Pulls(&other.journal, ours.clone(), away.clone());
        let workspace = Workspace::new(other.journal.folder.path(), &other.journal, Arc::default());
        let workspace = workspace.with_places(drives, &pulls);
        let chosen = workspace.choose_place(at, DriveKind::External, None, 1, None, true);
        assert!(
            matches!(chosen, Err(WorkError::PlaceGone)),
            "{was_tried} {chosen:?}"
        );
        assert!(away.exists() && !ours.exists(), "{was_tried}");
        assert_eq!(on_record(), usize::from(was_tried));
        fs::rename(&away, &ours).unwrap();
        other.picks(drives, None).unwrap();
    }
}

/// All that's left there is keys. Then the journal can have another drive.
#[test]
fn only_its_keys_are_left() {
    let mut pair = Pair::new();
    let pieces = pair.one.ours().join("pieces");
    fs::remove_dir_all(&pieces).unwrap();
    fs::create_dir(&pieces).unwrap();
    pair.swap();
    let place = pair.other.joins(&pair.drives, KEY);
    let known = pair.other.known(&pair.drives);
    assert!(known.coming.is_none() && known.unlisted.is_empty() && !known.in_use);
    let mut spare = Desk::new();
    pair.other.gets_drive(&mut spare);
    let there = tree(spare.drive.path());
    assert_ne!(pair.other.picks(&pair.drives, None).unwrap(), place);
    same(&there, &tree(spare.drive.path()));
}

/// The same with pieces that nobody can open. They can be of the bundles whose
/// keys are there, so the drive isn't forgotten.
#[test]
fn only_its_keys_open() {
    let mut pair = Pair::new();
    for piece in pair.one.pieces() {
        fs::write(piece, noise(5, 5000)).unwrap();
    }
    pair.swap();
    pair.other.joins(&pair.drives, KEY);
    let known = pair.other.known(&pair.drives);
    assert!(known.coming.is_none() && known.unlisted.is_empty() && known.unknown_pieces > 0);
    assert!(known.in_use);
    let mut spare = Desk::new();
    pair.other.gets_drive(&mut spare);
    let another = pair.other.picks(&pair.drives, None);
    assert!(matches!(another, Err(WorkError::PlaceInUse)), "{another:?}");
}

/// It has lists for two keys. Each opens what it's for, and what the other is
/// for stays as it is.
#[test]
fn lists_for_two_keys() {
    let mut pair = Pair::new();
    let strange = Two::new();
    strange.desk.gets_key(THIRD, 1);
    strange.desk.journal.typed_in.set(true);
    strange.desk.renew(&strange.drives, &strange.place).unwrap();
    let keys = pair.one.ours().join("keys");
    let mut theirs = BTreeMap::new();
    for list in strange.desk.lists_there() {
        let file = format!("{list}.age");
        let list = fs::read(strange.desk.ours().join("keys").join(&file)).unwrap();
        fs::write(keys.join(&file), &list).unwrap();
        theirs.insert(keys.join(file), list);
    }
    pair.swap();
    let (other, drives) = (&pair.other, &pair.drives);
    let sealed = other.workspace(drives).sealed_on(other.drive.path());
    let sealed = sealed.unwrap().unwrap();
    for key in [KEY, THIRD] {
        assert!(sealed.open(key).is_ok() && !sealed.is_all_for(key));
    }
    let place = other.joins(drives, KEY);
    assert!(other.known(drives).other_keys);
    other.works(drives);
    assert_eq!(other.has(drives), pair.ids);
    other.saves_one(drives, &place, "more");
    other.works(drives);
    for (path, bytes) in &theirs {
        let path = other.ours().join("keys").join(path.file_name().unwrap());
        assert!(fs::read(path).unwrap() == *bytes);
    }
    assert_eq!((other.lists_of_keys(), other.files_with(KEY)), (4, None));
    other.plugs_in(drives);
    assert!(other.known(drives).other_keys && other.known(drives).there);
    // They're nothing new, so it's still this journal's drive.
    assert_eq!(other.archive(drives), None);
    other.workspace(drives).turn_off().unwrap();
    assert_eq!(other.picks(drives, None).unwrap(), place);
    other.works(drives);
    other.assert_reads_all(drives, &place);
}

/// One thing after the other is damaged there, and all the bundles are here.
#[test]
fn with_some_of_it_damaged() {
    let half = |path: PathBuf| {
        let bytes = fs::read(&path).unwrap();
        fs::write(&path, &bytes[..bytes.len() / 2]).unwrap();
    };
    for what in [
        "one list",
        "its start",
        "label",
        "readme",
        "names",
        "password",
        "both",
    ] {
        let mut pair = Pair::new();
        let ours = pair.one.ours();
        let lists = pair.one.lists_there();
        let list = |at: usize| {
            let name = lists.iter().nth(at).unwrap();
            ours.join("keys").join(format!("{name}.age"))
        };
        match what {
            "one list" => half(list(0)),
            "its start" => fs::write(list(1), noise(4, 900)).unwrap(),
            "label" => half(ours.join("label.json")),
            "readme" => fs::remove_file(ours.join("README.txt")).unwrap(),
            "names" => half(pair.one.names_file()),
            "password" => half(pair.one.on_drive(&pair.locked)),
            _ => [0, 1].into_iter().for_each(|at| half(list(at))),
        }
        pair.swap();
        let (other, drives) = (&pair.other, &pair.drives);
        if what == "both" {
            let sealed = other.workspace(drives).sealed_on(other.drive.path());
            let opened = sealed.unwrap().unwrap().open(KEY);
            assert_eq!(opened, Err(solstone_core_bundles::NotOpened::Damaged));
            continue;
        }
        let place = other.joins(drives, KEY);
        other.works(drives);
        assert_eq!(other.has(drives), pair.ids, "{what}");
        other.assert_reads_all(drives, &place);
        let name = other.saved(drives, &pair.named).name;
        assert_eq!(name == "The ferry", what != "names", "{what}: {name}");
        let password = other.shown(drives, &pair.locked);
        assert_eq!(password.is_some(), what != "password", "{what}");
        // What a damaged one has may be nowhere else, so that stays.
        let stays = usize::from(["one list", "its start"].contains(&what));
        assert_eq!(other.lists_of_keys(), 2 + stays, "{what}");
        let old = other.back_with(KEY).map(drop);
        assert!(
            matches!(old, Err(RecoverError::WrongKey | RecoverError::KeysDamaged)),
            "{what}: {old:?}"
        );
        assert!(other.ours().join("README.txt").exists(), "{what}");
        assert_eq!(other.label()["id"], place.as_str(), "{what}");

        // The label is written again with the ids it had, and the journal before
        // sees from it whose it is.
        fs::write(other.ours().join("label.json"), "{").unwrap();
        other.check(drives, &place);
        let was = other.label()["was"].clone();
        let knows = what != "label";
        assert_eq!(
            was.as_array()
                .is_some_and(|was| was.contains(&pair.place.clone().into())),
            knows
        );
        pair.swap();
        let checked = pair.one.workspace(&pair.drives).check_place(&pair.place);
        assert!(
            checked.is_err() && is_taken_over(checked) == knows,
            "{what}"
        );
    }
}

/// It ended halfway, and then its owner takes another drive. The first one isn't
/// touched by that.
#[test]
fn halfway_and_then_another_drive() {
    let steps = steps_of(|at| {
        let mut pair = Pair::new();
        let files = pair.one.files_with(KEY);
        pair.swap();
        let typed = pair.other.typed(&pair.drives, KEY);
        let done = ends_at(&pair.drives, at, |disks| {
            pair.other.picks(disks, Some(&typed)).unwrap()
        });
        let there = tree(pair.other.drive.path());
        let mut spare = Desk::new();
        pair.other.gets_drive(&mut spare);
        let picked = pair.other.picks(&pair.drives, None);
        if done.is_some() {
            // Bundles are coming in from that one, so it's in use.
            assert!(matches!(picked, Err(WorkError::PlaceInUse)));
        } else if let Ok(place) = &picked {
            let known = pair.other.known(&pair.drives);
            assert!(known.id == *place && known.coming.is_none(), "{at}");
            pair.other.put("name.txt", "here");
            let id = pair.other.list(&pair.drives);
            assert_eq!(pair.other.save(&pair.drives, &id, place), None, "{at}");
        } else {
            // All of it was done, but for writing that down.
            assert!(matches!(picked, Err(WorkError::PlaceInUse)), "{at}");
        }
        pair.other.gets_drive(&mut spare);
        same(&there, &tree(pair.other.drive.path()));
        let opens = [KEY, NEW].map(|key| pair.other.files_with(key));
        assert!(opens.contains(&files), "{at}");
        done.is_none()
    });
    assert!(steps > 10, "{steps}");
}

/// Its owner is faster than the work in the background, and picks the drive that
/// the journal already has.
#[test]
fn picked_by_hand_after_a_restore() {
    let pair = Pair::new();
    let (one, drives, place) = (&pair.one, &pair.drives, &pair.place);
    let bundles = one.journal.folder.path().join("bundles");
    let before = tree(&bundles);
    let newest = one.saves_one(drives, place, "newest");
    one.is_restored(&before);
    assert_eq!(one.picks(drives, None).unwrap(), *place);
    assert!(one.known(drives).coming.is_some());
    one.works(drives);
    assert!(one.has(drives).contains(&newest));
    one.assert_reads_all(drives, place);
    assert_eq!(one.label()["id"], place.as_str());
}

/// It was restored from before it ever had the drive.
#[test]
fn restored_from_before_the_drive() {
    let pair = Pair::new();
    let (one, drives) = (&pair.one, &pair.drives);
    one.is_restored(&BTreeMap::new());
    assert_eq!(one.archive(drives), Some((WhoseKey::Same, None)));
    let place = one.picks(drives, None).unwrap();
    assert_eq!(one.label()["was"], serde_json::json!([pair.place]));
    one.works(drives);
    pair.has_all(one, &place);
}

/// With one key for both, nothing is ever typed, and still only one of them uses
/// the drive.
#[test]
fn both_have_the_same_key() {
    let (went_on, gone) = (AtomicUsize::new(0), AtomicUsize::new(0));
    let steps = steps_of(|at| {
        let mut pair = Pair::new();
        pair.other = Desk::new();
        let files = pair.one.files_with(KEY);
        pair.swap();
        let same_key = Some((WhoseKey::Same, None));
        assert_eq!(pair.other.archive(&pair.drives), same_key);
        let done = ends_at(&pair.drives, at, |disks| {
            pair.other.picks(disks, None).unwrap()
        });
        assert_eq!(pair.other.files_with(KEY), files, "{at}");

        pair.swap();
        let (one, drives) = (&pair.one, &pair.drives);
        match one.workspace(drives).check_place(&pair.place) {
            Ok(checked) => {
                assert!(checked.done && checked.bad.is_empty() && checked.no_key.is_empty());
                let more = one.saves_one(drives, &pair.place, "more");
                one.works(drives);
                pair.ids.insert(more);
                went_on.fetch_add(1, Ordering::Relaxed);
            }
            Err(WorkError::TakenOver) => {
                assert!(one.known(drives).taken_over);
                gone.fetch_add(1, Ordering::Relaxed);
            }
            Err(error) => panic!("{error} at {at}"),
        }

        pair.swap();
        let place = pair.other.picks_with(&pair.drives, KEY);
        pair.other.works(&pair.drives);
        pair.has_all(&pair.other, &place);
        pair.swap();
        let checked = pair.one.workspace(&pair.drives).check_place(&pair.place);
        assert!(is_taken_over(checked), "{at}");
        assert_eq!(pair.one.archive(&pair.drives), same_key);
        assert_eq!(pair.one.picks(&pair.drives, None).unwrap(), pair.place);
        pair.one.works(&pair.drives);
        pair.has_all(&pair.one, &pair.place);
        done.is_none()
    });
    assert!(steps > 10, "{steps}");
    let (went_on, gone) = (went_on.into_inner(), gone.into_inner());
    assert!(went_on > 2 && gone > 2, "{went_on} {gone}");
}

/// Its own key only counts as known when it was typed in after the drive got the
/// key that it has.
#[test]
fn when_the_own_key_has_to_be_typed() {
    let mut pair = Pair::new();
    pair.swap();
    let (other, drives) = (&pair.other, &pair.drives);
    let label = other.ours().join("label.json");
    let good = fs::read(&label).unwrap();
    let wants = |own| assert_eq!(other.archive(drives), Some((WhoseKey::Other, own)));
    wants(None);
    other.journal.typed_in.set(false);
    wants(Some(OwnKey::Type));
    other.journal.typed_in.set(true);
    // The clock was ahead where it was written, or nobody can read it.
    let mut ahead: serde_json::Value = serde_json::from_slice(&good).unwrap();
    ahead["key_since"] = "2199-01-01T00:00:00Z".into();
    for label_there in [ahead.to_string(), "{".to_owned()] {
        fs::write(&label, label_there).unwrap();
        wants(Some(OwnKey::Type));
    }
    fs::write(&label, good).unwrap();
    wants(None);
}

/// It's plugged in at another spot after that, and goes on by itself.
#[test]
fn it_goes_on_somewhere_else() {
    let mut pair = Pair::new();
    pair.swap();
    let at = pair.other.drive.path().into();
    pair.drives.volumes.replace(vec![at]);
    let place = pair.other.picks_with(&pair.drives, KEY);
    let mut spare = Desk::new();
    let (old, new) = (pair.other.drive.path().to_owned(), spare.drive.path());
    fs::remove_dir(new).unwrap();
    fs::rename(&old, new).unwrap();
    fs::create_dir(&old).unwrap();
    pair.drives.volumes.replace(vec![old, new.to_owned()]);
    pair.other.gets_drive(&mut spare);
    pair.other.works(&pair.drives);
    assert_eq!(pair.other.has(&pair.drives), pair.ids);
    pair.other.assert_reads_all(&pair.drives, &place);
}

type Parts = BTreeMap<String, Vec<u8>>;

/// Somebody who has a bundle's key writes another list of it, and it all fits
/// together.
fn lists_anew(desk: &Desk, id: &str, change: &dyn Fn(&mut Parts)) {
    use std::io::{Read as _, Write as _};

    use sha2::Digest as _;

    let batch = fs::read(batch_file(desk, id, "batch.json")).unwrap();
    let batch: serde_json::Value = serde_json::from_slice(&batch).unwrap();
    let lists = batch["lists"].as_array().unwrap();
    assert_eq!(lists.len(), 1);
    let mut pieces = desk.pieces().into_iter();
    let name = lists[0]["name"].as_str().unwrap();
    let piece = pieces.find(|piece| piece.file_stem().unwrap() == name);
    let piece = piece.unwrap();
    let keys = text_of(&desk.own_keys(), KEY).unwrap();
    let key = keys.split(id).nth(1).unwrap().lines().nth(1).unwrap();
    let key: age::pq::Identity = key.parse().unwrap();
    let sealed = fs::read(&piece).unwrap();
    let sealed = age::Decryptor::new(&sealed[..]).unwrap();
    let opened = sealed.decrypt([&key as _].into_iter()).unwrap();
    let mut parts = Parts::new();
    for member in tar::Archive::new(opened).entries().unwrap() {
        let mut member = member.unwrap();
        let name = member.path().unwrap().file_name().unwrap().to_owned();
        let mut bytes = Vec::new();
        member.read_to_end(&mut bytes).unwrap();
        parts.insert(name.into_string().unwrap(), bytes);
    }
    change(&mut parts);
    let mut batch: serde_json::Value = serde_json::from_slice(&parts["batch.json"]).unwrap();
    for kind in ["contents", "pieces", "insides", "previews"] {
        let all = parts.iter().filter(|(name, _)| name.starts_with(kind));
        let all: Vec<u8> = all.flat_map(|(_, bytes)| bytes.clone()).collect();
        let print = sha2::Sha256::digest(&all);
        let print: String = print.iter().map(|byte| format!("{byte:02x}")).collect();
        batch[kind] = serde_json::json!({"length": all.len(), "sha256": print});
    }
    parts.insert("batch.json".to_owned(), batch.to_string().into_bytes());
    let to = key.to_public();
    let sealed = age::Encryptor::with_recipients(std::iter::once(&to as _)).unwrap();
    let mut sealed = sealed.wrap_output(File::create(piece).unwrap()).unwrap();
    let mut tar = tar::Builder::new(Vec::new());
    for (name, bytes) in &parts {
        let mut header = tar::Header::new_ustar();
        header.set_entry_type(tar::EntryType::Regular);
        header.set_uid(0);
        header.set_gid(0);
        header.set_size(bytes.len() as u64);
        header.set_mode(0o600);
        header.set_mtime(1_798_800_000);
        let path = format!("{id}/list/1/{name}");
        tar.append_data(&mut header, path, &bytes[..]).unwrap();
    }
    sealed.write_all(&tar.into_inner().unwrap()).unwrap();
    sealed.finish().unwrap();
}

/// Changes the line with this number in the only part of something.
fn on_line(parts: &mut Parts, kind: &str, at: usize, change: &dyn Fn(&mut serde_json::Value)) {
    let (_, bytes) = parts
        .iter_mut()
        .find(|(name, _)| name.starts_with(kind))
        .unwrap();
    let text = String::from_utf8(bytes.clone()).unwrap();
    let lines = text.lines().enumerate().map(|(number, line)| {
        let mut line: serde_json::Value = serde_json::from_str(line).unwrap();
        if number == at {
            change(&mut line);
        }
        format!("{line}\n")
    });
    *bytes = lines.collect::<String>().into_bytes();
}

/// Nothing of what no save could have written comes in. That bundle does, by
/// what its pieces have, and the others are as they were.
#[test]
fn a_list_that_somebody_made_up() {
    type Lie = dyn Fn(&mut Parts) + Sync;
    let lies: [(&str, bool, Box<Lie>); 8] = [
        ("none", true, Box::new(|_| ())),
        (
            "out of its folder",
            false,
            Box::new(|parts| {
                on_line(parts, "pieces", 0, &|line| {
                    line["holds"][0]["path"] = "files/../../../../out.txt".into();
                });
            }),
        ),
        (
            "two with one number",
            false,
            Box::new(|parts| {
                on_line(parts, "contents", 1, &|line| line["id"] = 1.into());
                on_line(parts, "contents", 0, &|line| line["id"] = 1.into());
            }),
        ),
        (
            "in something that isn't there",
            false,
            Box::new(|parts| {
                on_line(parts, "contents", 0, &|line| {
                    (line["id"], line["parent"]) = (900.into(), 800.into());
                });
            }),
        ),
        (
            "longer than its piece",
            false,
            Box::new(|parts| {
                on_line(parts, "pieces", 0, &|line| {
                    line["holds"][0]["size"] = (1_u64 << 50).into();
                });
            }),
        ),
        (
            "more parts than there ever are",
            false,
            Box::new(|parts| {
                // All of them are there, and it's only too many.
                let first = parts.remove("previews-00001-of-00001").unwrap();
                for number in 1..=10_001 {
                    let name = format!("previews-{number:05}-of-10001");
                    parts.insert(name, Vec::new());
                }
                parts.insert("previews-00001-of-10001".to_owned(), first);
            }),
        ),
        (
            "another bundle's",
            false,
            Box::new(|parts| {
                let about = parts.get_mut("bundle.json").unwrap();
                let mut line: serde_json::Value = serde_json::from_slice(about).unwrap();
                line["id"] = "0".repeat(32).into();
                *about = line.to_string().into_bytes();
            }),
        ),
        (
            "a part that isn't there",
            false,
            Box::new(|parts| {
                let (name, bytes) = parts.pop_first().unwrap();
                assert_eq!(name, "batch.json");
                let contents = parts.remove("contents-00001-of-00001").unwrap();
                parts.insert("contents-00001-of-00002".to_owned(), contents);
                parts.insert(name, bytes);
            }),
        ),
    ];
    for (what, is_true, lie) in &lies {
        let mut pair = Pair::new();
        pair.one.put("b.txt", "b");
        let bundle = pair.one.list(&pair.drives);
        assert_eq!(pair.one.save(&pair.drives, &bundle, &pair.place), None);
        lists_anew(&pair.one, &bundle, lie);
        pair.swap();
        let (other, drives) = (&pair.other, &pair.drives);
        let place = other.joins(drives, KEY);
        other.works(drives);
        let mut wants = pair.ids.clone();
        wants.insert(bundle.clone());
        assert_eq!(other.has(drives), wants, "{what}");
        let known = other.known(drives);
        assert_eq!((&known.coming, known.unknown_pieces), (&None, 0), "{what}");
        assert!(known.unlisted.is_empty(), "{what}");
        let no_list = other.saved(drives, &bundle).no_list;
        assert_eq!(no_list.is_none(), *is_true, "{what}");
        assert_all(&other.workspace(drives), &bundle);
        let journal = tree(other.journal.folder.path());
        for (path, is) in &journal {
            let path = path.to_str().unwrap();
            assert!(!path.contains("out.txt"), "{what}: {path}");
            let Is::File(bytes, ..) = is else { continue };
            let text = String::from_utf8_lossy(bytes);
            assert!(!text.contains("out.txt"), "{what}: {path}");
        }
        let keys = text_of(&other.own_keys(), NEW).unwrap();
        assert!(keys.contains(&bundle), "{what}");
        for id in &pair.ids {
            assert_all(&other.workspace(drives), id);
        }
        assert!(other.known(drives).id == place);
    }
}

/// A list can say that other pieces are its bundle's. When that one is erased,
/// only what's really its own goes.
#[test]
fn what_a_made_up_list_calls_its_own_stays() {
    use std::io::Write as _;

    let mut pair = Pair::new();
    pair.one.put("b.txt", "b");
    let bundle = pair.one.list(&pair.drives);
    let before = pair.one.pieces();
    assert_eq!(pair.one.save(&pair.drives, &bundle, &pair.place), None);
    let mut own = pair.one.pieces();
    own.retain(|piece| !before.contains(piece));
    assert!(own.len() > 1);
    // Nobody has this one's key.
    let strange = solstone_core_bundles::new_id().unwrap();
    let folder = pair.one.ours().join("pieces").join(&strange[..2]);
    fs::create_dir_all(&folder).unwrap();
    let to = age::pq::Identity::generate().to_public();
    let sealed = age::Encryptor::with_recipients(std::iter::once(&to as _)).unwrap();
    let strange = File::create(folder.join(strange).with_extension("age")).unwrap();
    let mut sealed = sealed.wrap_output(strange).unwrap();
    sealed.write_all(&noise(6, 3000)).unwrap();
    sealed.finish().unwrap();
    let mut stays = pair.one.pieces();
    stays.retain(|piece| !own.contains(piece));
    assert_eq!(stays.len(), before.len() + 1);
    lists_anew(&pair.one, &bundle, &|parts| {
        let (_, bytes) = parts
            .iter_mut()
            .find(|(name, _)| name.starts_with("pieces"))
            .unwrap();
        for piece in &stays {
            let line = serde_json::json!({
                "name": piece.file_stem().unwrap().to_str().unwrap(),
                "length": 5000,
                "sha256": "0".repeat(64),
                "holds": [],
            });
            bytes.extend(format!("{line}\n").into_bytes());
        }
    });
    let inside = |desk: &Desk, pieces: &[PathBuf]| -> Vec<PathBuf> {
        let pieces = pieces.iter().map(|piece| {
            let (pieces, name) = (piece.ancestors().nth(2).unwrap(), piece);
            let name = name.strip_prefix(pieces).unwrap();
            desk.ours().join("pieces").join(name)
        });
        pieces.collect()
    };
    pair.swap();
    let (other, drives) = (&pair.other, &pair.drives);
    let (own, stays) = (inside(other, &own), inside(other, &stays));
    let read = || stays.iter().map(|piece| fs::read(piece).unwrap());
    let there: Vec<_> = read().collect();
    let place = other.joins(drives, KEY);
    let mut all = pair.ids.clone();
    all.insert(bundle.clone());
    assert_eq!(other.has(drives), all);
    other.erase(drives, &bundle);
    other.works(drives);
    assert!(own.iter().all(|piece| !piece.exists()));
    assert!(read().eq(there));
    assert_eq!(other.has(drives), pair.ids);
    let checked = other.check(drives, &place);
    assert!(checked.done && checked.bad.is_empty() && checked.unknown == 1);
    for id in &pair.ids {
        assert_all(&other.workspace(drives), id);
    }
}

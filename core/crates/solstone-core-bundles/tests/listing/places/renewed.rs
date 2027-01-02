// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A new recovery key, while there are saved bundles.

use std::collections::BTreeSet;
use std::io::Read as _;

use solstone_core_bundles::{Archive, LeftThere, OwnKey, Todo, WhichKey, WhoseKey};

use super::*;

pub(super) const NEW: &str = "ABCDEFGHJKMNPQRSTVWXYZ0123456789ABCDEFGHJKMNPQRSTVWXYZ0123456789";
pub(super) const THIRD: &str = "ZYXWVTSRQPNMKJHGFEDCBA9876543210ZYXWVTSRQPNMKJHGFEDCBA9876543210";

/// What's sealed for a recovery key. None when this isn't the one.
pub(super) fn text_of(path: &Path, key: &str) -> Option<String> {
    let sealed = fs::read(path).unwrap();
    let secret = age::scrypt::Identity::new(bundle_secret(key).into());
    let sealed = age::Decryptor::new(&sealed[..]).unwrap();
    let mut opened = sealed.decrypt([&secret as _].into_iter()).ok()?;
    let mut text = String::new();
    opened.read_to_string(&mut text).unwrap();
    Some(text)
}

/// The journal's folder for bundles is as it was before.
pub(super) fn put_back(bundles: &Path, before: &BTreeMap<PathBuf, Is>) {
    fs::remove_dir_all(bundles).unwrap();
    fs::create_dir(bundles).unwrap();
    for (path, is) in before {
        match is {
            Is::File(bytes, ..) => fs::write(bundles.join(path), bytes).unwrap(),
            _ => fs::create_dir_all(bundles.join(path)).unwrap(),
        }
    }
}

impl Desk {
    /// Its owner has a new one, and hasn't shown that yet.
    pub(super) fn gets_key(&self, new: &str, at: i64) {
        let old = self.journal.key.replace(Some(new.to_owned())).unwrap();
        let secret = bundle_secret(&old);
        let mut earlier = self.journal.earlier.borrow_mut();
        earlier.push(EarlierSecret { until: at, secret });
        self.journal.typed_in.set(false);
    }

    pub(super) fn renew(&self, drives: &dyn Disks, place: &str) -> Result<(), WorkError> {
        self.workspace(drives).renew_place(place)
    }

    pub(super) fn opened_by(&self, drives: &dyn Disks) -> Option<WhichKey> {
        self.known(drives).key.map(|key| key.is)
    }

    /// How many files come back with nothing but this key. None when it opens
    /// nothing.
    pub(super) fn files_with(&self, key: &str) -> Option<u64> {
        match self.back_with(key) {
            Ok((_, back)) => {
                assert_eq!(back.missing, 0);
                Some(back.files)
            }
            Err(RecoverError::WrongKey) => None,
            Err(error) => panic!("{error}"),
        }
    }

    /// Every sealed piece, as it is.
    pub(super) fn sealed_pieces(&self) -> Vec<(PathBuf, Vec<u8>)> {
        let pieces = self.pieces().into_iter();
        let read = |path: PathBuf| (path.clone(), fs::read(path).unwrap());
        pieces.map(read).collect()
    }

    /// The bundles that a list has keys for, on the drive or in the journal.
    /// None when this doesn't open it.
    fn bundles_in(&self, list: &Path, key: &str) -> Option<BTreeSet<String>> {
        let text = text_of(list, key)?;
        let of = text
            .lines()
            .filter_map(|line| line.strip_prefix("# bundle "));
        let of = of.map(|of| of.split(' ').next().unwrap().to_owned());
        Some(of.collect())
    }

    /// The same, for all the lists that this key opens anywhere.
    fn bundles_with(&self, key: &str) -> Vec<BTreeSet<String>> {
        let lists = fs::read_dir(self.ours().join("keys")).unwrap();
        let lists = lists.map(|list| list.unwrap().path());
        let all = lists.chain([self.own_keys()]);
        all.filter_map(|list| self.bundles_in(&list, key)).collect()
    }

    pub(super) fn assert_reads_all(&self, drives: &dyn Disks, place: &str) {
        let checked = self.check(drives, place);
        assert!(checked.done && checked.bad.is_empty() && checked.no_key.is_empty());
        assert_eq!(checked.unknown, 0);
    }
}

/// Typed in, the new key opens everything there, and the one before nothing. No
/// piece is written again for that.
#[test]
fn a_new_key_opens_everything_and_the_old_one_nothing() {
    let two = Two::new();
    let (desk, drives, place) = (&two.desk, &two.drives, &two.place);
    assert_eq!(desk.known(drives).key, None);
    let pieces = desk.sealed_pieces();
    desk.gets_key(NEW, 1_800_000_000);

    // Nobody has shown yet that they have it, so the drive stays as it is.
    // Everything can still be read.
    let before = tree(desk.drive.path());
    let key = desk.known(drives).key.unwrap();
    assert_eq!(key.is, WhichKey::Earlier);
    assert_eq!(key.before, [Some("2027-01-15T08:00:00Z".to_owned())]);
    desk.assert_reads_all(drives, place);
    desk.renew(drives, place).unwrap();
    same(&before, &tree(desk.drive.path()));
    desk.put("name.txt", "three");
    let third = desk.list(drives);
    let waits = desk.save(drives, &third, place);
    assert_eq!(waits, Some(Rest::Paused(Pause::Stopped)));
    assert_eq!(desk.sealed_pieces(), pieces);
    assert_eq!(desk.opened_by(drives), Some(WhichKey::Earlier));
    assert_eq!(
        (desk.files_with(KEY), desk.files_with(NEW)),
        (Some(4), None)
    );

    desk.journal.typed_in.set(true);
    desk.renew(drives, place).unwrap();
    assert_eq!(desk.known(drives).key, None);
    assert_eq!(desk.sealed_pieces(), pieces);
    assert_eq!(desk.lists_of_keys(), 2);
    let all = (desk.files_with(KEY), desk.files_with(NEW));
    assert_eq!(all, (None, Some(4)));
    // Again and again is no more.
    assert!(!desk.todo(drives).contains(&Todo::Renew(place.clone())));
    let there = tree(desk.drive.path());
    desk.renew(drives, place).unwrap();
    same(&there, &tree(desk.drive.path()));
    assert_eq!(desk.save(drives, &third, place), None);
    desk.assert_reads_all(drives, place);
    assert_eq!((desk.lists_of_keys(), desk.opened_by(drives)), (2, None));
    let all = (desk.files_with(KEY), desk.files_with(NEW));
    assert_eq!(all, (None, Some(6)));
}

/// Wherever it's cut off, one of the keys opens everything, and the journal
/// never says too much. Then it goes on.
#[test]
fn killed_at_any_step_one_key_opens_everything() {
    let steps = steps_of(|at| {
        let two = Two::new();
        let (desk, drives, place) = (&two.desk, &two.drives, &two.place);
        desk.gets_key(NEW, 1);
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
        let (old, new) = (desk.files_with(KEY), desk.files_with(NEW));
        // What its owner is told to have opens everything.
        let known = desk.known(drives);
        let is_behind = known.is_behind();
        match known.key {
            None => assert_eq!((old, new), (None, Some(4)), "{at}"),
            Some(key) => {
                assert_eq!(key.is, WhichKey::Earlier);
                assert_eq!(key.before, [Some("1970-01-01T00:00:01Z".to_owned())]);
                let opens = if is_behind { old } else { new };
                assert_eq!(opens, Some(4), "{at}");
            }
        }
        // The journal can still read it, whatever there is.
        desk.assert_reads_all(drives, place);
        desk.renew(drives, place).unwrap();
        assert_eq!(desk.known(drives).key, None, "{at}");
        let all = (desk.files_with(KEY), desk.files_with(NEW));
        assert_eq!(all, (None, Some(4)), "{at}");
        assert_eq!(desk.lists_of_keys(), 2);
        fs::remove_file(desk.own_keys()).unwrap();
        desk.assert_reads_all(drives, place);
        done.is_none()
    });
    // Two lists go, whatever else there is to do.
    assert!(steps > 2, "{steps}");
}

/// Wherever it's cut off, a journal from before the change can still read all of
/// it, or it says that there's a newer key. It never takes it for another drive.
#[test]
fn killed_at_any_step_a_journal_from_before_knows() {
    let newer = AtomicUsize::new(0);
    everywhere(|at| {
        let two = Two::new();
        let (desk, drives, place) = (&two.desk, &two.drives, &two.place);
        let bundles = desk.journal.folder.path().join("bundles");
        let before = tree(&bundles);
        desk.gets_key(NEW, 4_000_000_000);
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
        put_back(&bundles, &before);
        *desk.journal.key.borrow_mut() = Some(KEY.to_owned());
        desk.journal.earlier.take();
        match desk.workspace(drives).check_place(place) {
            Ok(checked) => {
                assert!(checked.done && checked.bad.is_empty() && checked.no_key.is_empty());
                assert_eq!(desk.files_with(KEY), Some(4), "{at}");
            }
            Err(WorkError::NewerKey { .. }) => {
                newer.fetch_add(1, Ordering::Relaxed);
                assert_eq!(desk.files_with(NEW), Some(4), "{at}");
            }
            Err(error) => panic!("{error} at {at}"),
        }
        done.is_none()
    });
    assert!(newer.into_inner() > 2);
}

/// The drive says no, in every way. What's on it stays good, and it doesn't
/// fill up with lists.
#[test]
fn a_drive_that_wont_take_the_new_keys() {
    let two = Two::new();
    let (desk, drives, place) = (&two.desk, &two.drives, &two.place);
    desk.gets_key(NEW, 1);
    desk.journal.typed_in.set(true);
    let keys = desk.ours().join("keys");
    for n in 0..9 {
        let acting = drives.at_each(|step, path| {
            let is_list = path.starts_with(&keys);
            match (step, n % 3) {
                (Step::Written, 1) if is_list => {
                    let bytes = fs::read(path)?;
                    fs::write(path, &bytes[..bytes.len() / 2])
                }
                (Step::Write, 0) if is_list => Err(io::Error::other("no")),
                (Step::Write, 2) if is_list => Err(io::ErrorKind::StorageFull.into()),
                _ => Ok(()),
            }
        });
        let (renewed, is_full) = (desk.renew(&acting, place), n % 3 == 2);
        match is_full {
            true => assert!(matches!(renewed, Err(WorkError::PlaceFull)), "{n}"),
            false => assert!(matches!(renewed, Err(WorkError::PlaceFailing)), "{n}"),
        }
        let key = desk.known(drives).key.unwrap();
        assert_eq!(key.is, WhichKey::Earlier);
        let why = if is_full {
            "place_full"
        } else {
            "place_failing"
        };
        assert_eq!(key.code.as_deref(), Some(why));
        assert_eq!(desk.files_with(KEY), Some(4), "{n}");
        assert!(desk.lists_of_keys() <= 4, "{n}");
    }
    desk.renew(drives, place).unwrap();
    assert_eq!((desk.lists_of_keys(), desk.opened_by(drives)), (2, None));
    let all = (desk.files_with(KEY), desk.files_with(NEW));
    assert_eq!(all, (None, Some(4)));
}

/// A try for the key in between left nothing that opens, and nobody knew. The
/// one before it is still named, because its lists are whole.
#[test]
fn what_a_try_in_between_left_is_damaged() {
    let two = Two::new();
    let (desk, drives, place) = (&two.desk, &two.drives, &two.place);
    let keys = desk.ours().join("keys");
    let tears = drives.at_each(|step, path| {
        if step == Step::Written && path.starts_with(&keys) {
            let bytes = fs::read(path)?;
            fs::write(path, &bytes[..bytes.len() / 2])?;
        }
        Ok(())
    });
    desk.gets_key(NEW, 1);
    desk.journal.typed_in.set(true);
    assert!(desk.renew(&tears, place).is_err());
    desk.gets_key(THIRD, 2);
    let back = desk.back_with(NEW).err();
    assert!(matches!(back, Some(RecoverError::KeysDamaged)), "{back:?}");
    let key = desk.known(drives).key.unwrap();
    let before = |second: i64| Some(format!("1970-01-01T00:00:0{second}Z"));
    assert_eq!(key.is, WhichKey::Earlier);
    // The one that opens it comes first.
    assert_eq!(key.before, [before(1), before(2)]);
    assert_eq!(desk.files_with(KEY), Some(4));
    // Then there's nothing left of either.
    desk.journal.typed_in.set(true);
    desk.renew(drives, place).unwrap();
    assert_eq!((desk.lists_of_keys(), desk.opened_by(drives)), (2, None));
    let all = [KEY, THIRD].map(|key| desk.files_with(key));
    assert_eq!(all, [None, Some(4)]);
}

/// Damaged lists go with the key before, like any other. Each bundle has its key
/// in the journal's own.
#[test]
fn what_is_damaged_goes_too() {
    let two = Two::new();
    let (desk, drives, place) = (&two.desk, &two.drives, &two.place);
    for list in fs::read_dir(desk.ours().join("keys")).unwrap() {
        let list = list.unwrap().path();
        let bytes = fs::read(&list).unwrap();
        fs::write(&list, &bytes[..bytes.len() / 2]).unwrap();
    }
    desk.gets_key(NEW, 1);
    desk.journal.typed_in.set(true);
    let renew = Todo::Renew(place.clone());
    assert!(desk.todo(drives).contains(&renew));
    desk.renew(drives, place).unwrap();
    assert_eq!((desk.lists_of_keys(), desk.opened_by(drives)), (2, None));
    assert!(!desk.todo(drives).contains(&renew));
}

/// Before the record says that the old ones are gone, the drive has that for
/// good. One that came back would open it, and nobody would know.
#[test]
fn its_safe_before_the_record_says_so() {
    let two = Two::new();
    let (desk, drives, place) = (&two.desk, &two.drives, &two.place);
    let keys = desk.ours().join("keys");
    desk.gets_key(NEW, 1);
    desk.journal.typed_in.set(true);
    let (label, aside) = (desk.ours().join("label.json"), desk.ours().join("aside"));
    for (is_pulled, is_silent) in [(true, false), (false, true), (false, false)] {
        let (gone, safe) = (Cell::new(0), Cell::new(false));
        let looks = drives.at_each(|step, path| {
            match step {
                Step::Remove if path.starts_with(&keys) => gone.set(gone.get() + 1),
                Step::Synced => {
                    safe.set(true);
                    assert_eq!(desk.opened_by(drives), Some(WhichKey::Earlier));
                    if is_pulled {
                        return Err(io::Error::other("no"));
                    }
                    // Some disks say that it went well when they aren't there.
                    if is_silent {
                        fs::rename(&label, &aside).unwrap();
                    }
                }
                _ => {}
            }
            Ok(())
        });
        let renewed = desk.renew(&looks, place);
        assert_eq!(renewed.is_err(), is_pulled || is_silent);
        assert!(safe.get() && gone.get() == if is_pulled { 2 } else { 0 });
        if is_silent {
            assert!(matches!(renewed, Err(WorkError::PlaceGone)));
            fs::rename(&aside, &label).unwrap();
            assert_eq!(desk.opened_by(drives), Some(WhichKey::Earlier));
            continue;
        }
        // All of it opens, so that counts.
        assert!(!desk.known(drives).is_behind());
        // Nobody knows whether they're gone, so that's looked at again.
        let comes_back = desk.todo(drives).contains(&Todo::Renew(place.clone()));
        assert_eq!(comes_back, is_pulled);
    }
    assert_eq!(desk.opened_by(drives), None);
}

/// Cut off right after the old lists went, nothing may still say that the key
/// before is the one that opens the drive.
#[test]
fn its_on_record_before_the_old_ones_go() {
    let two = Two::new();
    let (desk, drives, place) = (&two.desk, &two.drives, &two.place);
    let keys = desk.ours().join("keys");
    desk.gets_key(NEW, 1);
    desk.journal.typed_in.set(true);
    assert_eq!(desk.opened_by(drives), Some(WhichKey::Earlier));
    let gone = Cell::new(0);
    let looks = drives.at_each(|step, path| {
        if step == Step::Remove && path.starts_with(&keys) {
            gone.set(gone.get() + 1);
            assert!(!desk.known(drives).is_behind());
        }
        Ok(())
    });
    desk.renew(&looks, place).unwrap();
    assert_eq!((gone.get(), desk.opened_by(drives)), (2, None));
}

/// The key changed twice while the drive was away.
#[test]
fn an_old_drive_needs_the_key_from_then() {
    let two = Two::new();
    let (desk, drives, place) = (&two.desk, &two.drives, &two.place);
    let days = |n: i64| 1_800_000_000 + n * 86_400;
    desk.gets_key(NEW, days(0));
    desk.gets_key(THIRD, days(7));
    let needs = |day: &str| [Some(format!("2027-01-{day}T08:00:00Z"))];
    // It can be on the one in between, if all of this is from a backup.
    let before = desk.known(drives).key.unwrap().before;
    assert_eq!(before, [needs("15"), needs("22")].concat());
    desk.journal.typed_in.set(true);
    desk.renew(drives, place).unwrap();
    assert_eq!(desk.known(drives).key, None);
    let all = [KEY, NEW, THIRD].map(|key| desk.files_with(key));
    assert_eq!(all, [None, None, Some(4)]);

    // This time it was there in between, so that one is enough.
    desk.gets_key(NEW, days(14));
    let key = desk.known(drives).key.unwrap();
    assert_eq!(
        (key.is, &key.before[..]),
        (WhichKey::Earlier, &needs("29")[..])
    );
    desk.journal.typed_in.set(true);
    desk.renew(drives, place).unwrap();
    let all = [KEY, NEW, THIRD].map(|key| desk.files_with(key));
    assert_eq!(all, [None, Some(4), None]);
}

/// Everything in the journal is from before the change, its settings too. It
/// never puts an old key back, and it doesn't call the drive a stranger's.
#[test]
fn a_journal_from_before_the_change() {
    let two = Two::new();
    let (desk, drives, place) = (&two.desk, &two.drives, &two.place);
    let bundles = desk.journal.folder.path().join("bundles");
    let before = tree(&bundles);
    desk.gets_key(NEW, 4_000_000_000);
    desk.journal.typed_in.set(true);
    desk.renew(drives, place).unwrap();
    let there = tree(desk.drive.path());

    put_back(&bundles, &before);
    *desk.journal.key.borrow_mut() = Some(KEY.to_owned());
    let earlier = desk.journal.earlier.take();
    desk.journal.typed_in.set(true);
    let workspace = desk.workspace(drives);
    let is_newer = |error: Option<WorkError>| {
        let since = "2096-10-02T07:06:40Z";
        matches!(error, Some(WorkError::NewerKey { since: of }) if of == since)
    };
    assert!(is_newer(workspace.check_place(place).err()));
    assert!(is_newer(desk.renew(drives, place).err()));
    let added = workspace.add_place(desk.drive.path(), DriveKind::External);
    assert!(is_newer(added.err()));
    let chosen =
        workspace.choose_place(desk.drive.path(), DriveKind::External, None, 1, None, false);
    assert!(is_newer(chosen.err()));
    desk.put("name.txt", "three");
    let third = desk.list(drives);
    assert!(is_newer(
        desk.workspace(drives).save_to(&third, place).err()
    ));
    let waits = Some(Rest::Waiting(Wait::PlaceGone));
    assert_eq!(desk.rests(drives, &third), waits);
    same(&there, &tree(desk.drive.path()));
    let key = desk.known(drives).key.unwrap();
    assert_eq!(key.is, WhichKey::Newer);
    assert!(key.since.is_some());

    // Without the drive, that's as true as it was. It's looked for when
    // another one is plugged in.
    let away = desk.source.path().with_extension("away");
    fs::rename(desk.drive.path(), &away).unwrap();
    drives.volumes.replace(vec!["/".into()]);
    let gone = desk.workspace(drives).check_place(place);
    assert!(matches!(gone, Err(WorkError::PlaceGone)));
    assert_eq!(desk.opened_by(drives), Some(WhichKey::Newer));
    fs::rename(&away, desk.drive.path()).unwrap();
    assert!(is_newer(desk.renew(drives, place).err()));

    // With the settings of now, all of it goes on. Nobody has to ask the
    // drive before this journal knows that key.
    *desk.journal.key.borrow_mut() = Some(NEW.to_owned());
    *desk.journal.earlier.borrow_mut() = earlier;
    assert_eq!(desk.opened_by(drives), Some(WhichKey::Earlier));
    desk.renew(drives, place).unwrap();
    assert_eq!(desk.known(drives).key, None);
    desk.assert_reads_all(drives, place);
    assert_eq!(
        (desk.files_with(KEY), desk.files_with(NEW)),
        (None, Some(4))
    );
}

/// Somebody restores a backup. It has nothing of what was under way, and what it
/// says about the drives can be older than what's on them.
#[test]
fn a_restored_journal_looks_at_its_drives() {
    for is_newer in [false, true] {
        let two = Two::new();
        let (desk, drives, place) = (&two.desk, &two.drives, &two.place);
        assert_eq!(desk.todo(drives), []);
        let bundles = desk.journal.folder.path().join("bundles");
        let before = tree(&bundles);
        if is_newer {
            desk.gets_key(NEW, 4_000_000_000);
            desk.journal.typed_in.set(true);
            desk.renew(drives, place).unwrap();
        }
        two.restored(&before);
        *desk.journal.key.borrow_mut() = Some(KEY.to_owned());
        desk.journal.earlier.take();
        desk.journal.typed_in.set(true);
        let there = tree(desk.drive.path());

        // Until somebody looks, it only has what the backup says.
        let look = [Todo::Tidy(place.clone())];
        assert_eq!(desk.known(drives).key, None);
        assert_eq!(desk.todo(drives), look);

        // Without the drive there's nothing to see, until another one comes.
        let away = desk.source.path().with_extension("away");
        fs::rename(desk.drive.path(), &away).unwrap();
        let gone = desk.workspace(drives).tidy_place(place);
        assert!(matches!(gone, Err(WorkError::PlaceGone)));
        assert_eq!(desk.todo(drives), []);
        fs::rename(&away, desk.drive.path()).unwrap();
        drives.volumes.replace(vec!["/".into()]);
        assert_eq!(desk.todo(drives), look);

        let looked = desk.workspace(drives).tidy_place(place);
        assert_eq!(
            matches!(looked, Err(WorkError::NewerKey { .. })),
            is_newer,
            "{looked:?}"
        );
        assert_eq!(looked.is_ok(), !is_newer);
        let newer = is_newer.then_some(WhichKey::Newer);
        assert_eq!(desk.known(drives).key.map(|key| key.is), newer);
        assert_eq!(desk.todo(drives), []);
        same(&there, &tree(desk.drive.path()));
    }
}

impl Two {
    /// Somebody restores a backup of the journal, with what it says of its drive.
    fn restored(&self, before: &BTreeMap<PathBuf, Is>) {
        let bundles = self.desk.journal.folder.path().join("bundles");
        put_back(&bundles, before);
        fs::remove_dir_all(bundles.join(".workspace")).unwrap();
    }
}

/// The drive was away when the backup was made. The restored journal counts what's
/// plugged in from the beginning again, and that says nothing of then.
#[test]
fn a_drive_that_was_away_before_a_restore() {
    let two = Two::new();
    let (desk, drives, place) = (&two.desk, &two.drives, &two.place);
    let bundles = desk.journal.folder.path().join("bundles");
    let away = desk.source.path().with_extension("away");
    fs::rename(desk.drive.path(), &away).unwrap();
    let gone = desk.workspace(drives).tidy_place(place);
    assert!(matches!(gone, Err(WorkError::PlaceGone)));
    let before = tree(&bundles);
    fs::rename(&away, desk.drive.path()).unwrap();

    let top = desk.known(drives).top.unwrap();
    let look = [Todo::Tidy(place.clone())];
    for volumes in [vec![], vec!["/other".into()]] {
        drives.volumes.replace(volumes);
        two.restored(&before);
        assert_eq!(desk.todo(drives), look);
        // Also once it's away again, until something is plugged in.
        fs::rename(desk.drive.path(), &away).unwrap();
        let gone = desk.workspace(drives).tidy_place(place);
        assert!(matches!(gone, Err(WorkError::PlaceGone)));
        assert_eq!(desk.todo(drives), []);
        assert_eq!(desk.todo(drives), []);
        fs::rename(&away, desk.drive.path()).unwrap();
        drives.volumes.borrow_mut().push(top.clone());
        assert_eq!(desk.todo(drives), look);
        desk.workspace(drives).tidy_place(place).unwrap();
        assert!(desk.known(drives).there);
        assert_eq!(desk.todo(drives), []);
    }
}

/// On the computer that it's restored on, there's something else in the same spot.
/// That says nothing of what's saved.
#[test]
fn something_else_is_there_after_a_restore() {
    let two = Two::new();
    let (desk, drives, place) = (&two.desk, &two.drives, &two.place);
    let top = desk.known(drives).top.unwrap();
    drives.volumes.replace(vec![top]);
    desk.workspace(drives).check_place(place).unwrap();
    let before = tree(&desk.journal.folder.path().join("bundles"));
    let saved = || {
        let saved = desk.workspace(drives).saved_bundles().unwrap().saved;
        saved
            .into_iter()
            .map(|bundle| bundle.places)
            .collect::<Vec<_>>()
    };
    let has = saved();
    assert!(
        !has.is_empty()
            && has
                .iter()
                .all(|places| places == std::slice::from_ref(place))
    );
    let away = desk.source.path().with_extension("away");
    fs::rename(desk.drive.path(), &away).unwrap();
    for is_restored in [true, false] {
        if is_restored {
            two.restored(&before);
        }
        fs::create_dir_all(desk.ours()).unwrap();
        let workspace = desk.workspace(drives);
        // What's tidied after that is only names, and for those nobody has to
        // read all of it again.
        let other = match is_restored {
            true => workspace.tidy_place(place),
            false => workspace.check_place(place).map(drop),
        };
        assert!(matches!(other, Err(WorkError::PlaceIsAnother)));
        let known = desk.known(drives);
        assert!(!known.there);
        assert_eq!(known.another, !is_restored);
        assert_eq!(known.checks.whole.is_some(), is_restored);
        assert_eq!(saved() == has, is_restored);
        // The right one comes, and from then on it does say something.
        fs::remove_dir_all(desk.drive.path()).unwrap();
        fs::rename(&away, desk.drive.path()).unwrap();
        desk.workspace(drives).tidy_place(place).unwrap();
        fs::rename(desk.drive.path(), &away).unwrap();
    }
}

/// What the look found can't be written down. Then it's for another time.
#[cfg(unix)]
#[test]
fn a_look_that_isnt_on_record_is_taken_again() {
    let two = Two::new();
    let (desk, drives, place) = (&two.desk, &two.drives, &two.place);
    let bundles = desk.journal.folder.path().join("bundles");
    let before = tree(&bundles);
    desk.gets_key(NEW, 4_000_000_000);
    desk.journal.typed_in.set(true);
    desk.renew(drives, place).unwrap();
    two.restored(&before);
    *desk.journal.key.borrow_mut() = Some(KEY.to_owned());
    desk.journal.earlier.take();
    desk.journal.typed_in.set(true);
    let look = [Todo::Tidy(place.clone())];
    assert_eq!(desk.todo(drives), look);
    let can_write = |can: bool| {
        let mode = fs::Permissions::from_mode(if can { 0o700 } else { 0o500 });
        fs::set_permissions(bundles.join("places"), mode).unwrap();
    };
    can_write(false);
    let looked = desk.workspace(drives).tidy_place(place);
    can_write(true);
    assert!(matches!(looked, Err(WorkError::Workspace(_))), "{looked:?}");
    assert_eq!(desk.todo(drives), look);
    let looked = desk.workspace(drives).tidy_place(place);
    assert!(matches!(looked, Err(WorkError::NewerKey { .. })));
    assert_eq!(
        desk.known(drives).key.map(|key| key.is),
        Some(WhichKey::Newer)
    );
    assert_eq!(desk.todo(drives), []);
}

/// The journal's own files are from before the change, and its settings aren't.
/// One of the drive's lists doesn't open because it's damaged.
#[test]
fn a_damaged_list_is_for_no_newer_key() {
    let two = Two::new();
    let (desk, drives, place) = (&two.desk, &two.drives, &two.place);
    let places = desk.journal.folder.path().join("bundles/places");
    let record = places.join(place).with_extension("json");
    let before = fs::read(&record).unwrap();
    desk.gets_key(NEW, 4_000_000_000);
    desk.journal.typed_in.set(true);
    desk.renew(drives, place).unwrap();
    fs::write(&record, before).unwrap();
    let lists = fs::read_dir(desk.ours().join("keys")).unwrap();
    let mut lists = lists.map(|list| list.unwrap().path());
    let damaged = lists.find(|list| text_of(list, NEW).is_some()).unwrap();
    let whole = fs::read(&damaged).unwrap();
    fs::write(&damaged, &whole[..whole.len() - 1]).unwrap();

    desk.assert_reads_all(drives, place);
    desk.renew(drives, place).unwrap();
    assert_eq!(desk.opened_by(drives), None);
    assert_eq!(
        (desk.files_with(KEY), desk.files_with(NEW)),
        (None, Some(4))
    );
}

/// Nobody reads one that's this long. Gives back what was in it.
pub(super) fn makes_unreadable(list: &Path) -> Vec<u8> {
    let bytes = fs::read(list).unwrap();
    let file = fs::File::options().write(true).open(list).unwrap();
    file.set_len(17 * 1024 * KIB as u64).unwrap();
    bytes
}

/// A bundle's key is only in lists that can't be read at the moment. So what
/// opens those is still named, until they can be read again.
#[test]
fn a_list_that_cant_be_read_may_have_the_last_key() {
    let (desk, drives) = (Desk::new(), Drives::new());
    desk.put("a.txt", "a");
    let place = desk.place(&drives);
    let first = desk.list(&drives);
    assert_eq!(desk.save(&drives, &first, &place), None);
    let own = fs::read(desk.own_keys()).unwrap();
    desk.put("b.txt", "b");
    let second = desk.list(&drives);
    assert_eq!(desk.save(&drives, &second, &place), None);
    // Half a backup.
    fs::write(desk.own_keys(), own).unwrap();
    let lists = fs::read_dir(desk.ours().join("keys")).unwrap();
    let lists = lists.map(|list| list.unwrap().path());
    let lists: Vec<_> = lists.map(|list| (makes_unreadable(&list), list)).collect();
    let is_there = |(_, list): &(_, PathBuf)| fs::metadata(list).unwrap().len() > 1 << 24;
    desk.gets_key(NEW, 1);
    desk.journal.typed_in.set(true);
    for is_first in [true, false] {
        desk.renew(&drives, &place).unwrap();
        let known = desk.known(&drives);
        // The new one opens whatever there's a key for, and nobody may take that
        // for all there is.
        assert!(!known.is_behind());
        assert_eq!(known.checks.wanted, is_first);
        assert!(!desk.check(&drives, &place).no_key.is_empty());
        let key = known.key.unwrap();
        assert_eq!((key.is, key.before.len()), (WhichKey::Earlier, 1));
        assert_eq!(key.code.as_deref(), Some("place_failing"));
        assert!(lists.iter().all(is_there) && desk.lists_of_keys() == 4);
        // Somebody looks again some time, without being asked to.
        assert!(desk.todo(&drives).contains(&Todo::Renew(place.clone())));
    }
    // A check found no key, and was cut off after that.
    let places = desk.journal.folder.path().join("bundles/places");
    let record = places.join(&place).with_extension("json");
    let mut begun: serde_json::Value = serde_json::from_slice(&fs::read(&record).unwrap()).unwrap();
    begun["check"] = serde_json::json!({
        "read": {}, "bundle": "", "batch": 0, "pieces": 0, "since": "",
        "bad": {}, "no_key": [second], "no_record": [],
    });
    fs::write(&record, begun.to_string()).unwrap();
    // One of the two is enough, because they have the same in them.
    for (short, (bytes, list)) in lists.iter().enumerate() {
        fs::write(list, &bytes[..bytes.len() - short]).unwrap();
    }
    desk.renew(&drives, &place).unwrap();
    let known = desk.known(&drives);
    assert!(known.key.is_none() && known.checks.wanted);
    assert_eq!(desk.lists_of_keys(), 2);
    desk.assert_reads_all(&drives, &place);
    let has_both = |keys: BTreeSet<String>| keys.contains(&first) && keys.contains(&second);
    assert!(desk.bundles_with(NEW).into_iter().all(has_both));
}

/// The drive has a bundle that this journal doesn't know, and its key is only in
/// lists that can't be read at the moment. Wherever it's cut off, and when there's
/// no room, they're still there.
#[test]
fn killed_at_any_step_what_cant_be_read_stays() {
    let tries = |at: usize, is_full: bool| {
        let two = Two::new();
        let (desk, drives, place) = (&two.desk, &two.drives, &two.place);
        let bundles = desk.journal.folder.path().join("bundles");
        let unknown = &two.ids[1];
        fs::write(desk.own_keys(), &two.first_keys.last().unwrap().1).unwrap();
        fs::remove_dir_all(bundles.join(unknown)).unwrap();
        let record = bundles.join("places").join(place).with_extension("json");
        let mut old: serde_json::Value =
            serde_json::from_slice(&fs::read(&record).unwrap()).unwrap();
        let holds = old["holds"].as_object_mut().unwrap();
        assert!(holds.remove(unknown).is_some());
        fs::write(&record, old.to_string()).unwrap();
        let lists = fs::read_dir(desk.ours().join("keys")).unwrap();
        let lists = lists.map(|list| list.unwrap().path());
        let lists: Vec<_> = lists.map(|list| (makes_unreadable(&list), list)).collect();

        desk.gets_key(NEW, 1);
        desk.journal.typed_in.set(true);
        let keys = desk.ours().join("keys");
        let steps = Cell::new(0);
        let acting = drives.at_each(|step, path| {
            steps.set(steps.get() + 1);
            if steps.get() == at {
                resume_unwind(Box::new(Killed));
            }
            match step {
                Step::Write if is_full && path.starts_with(&keys) => {
                    Err(io::ErrorKind::StorageFull.into())
                }
                _ => Ok(()),
            }
        });
        let done = killed(|| drop(desk.renew(&acting, place)));
        let are_there = || {
            let is_there = |(_, list): &(_, PathBuf)| {
                fs::metadata(list).is_ok_and(|there| there.len() > 1 << 24)
            };
            lists.len() == 2 && lists.iter().all(is_there)
        };
        assert!(are_there(), "{at}");
        let key = desk.known(drives).key.unwrap();
        assert_eq!(key.before, [Some("1970-01-01T00:00:01Z".to_owned())]);
        // Everything else goes on there.
        assert!(desk.check(drives, place).done, "{at}");
        desk.renew(drives, place).unwrap();
        desk.put("name.txt", "three");
        let third = desk.list(drives);
        assert_eq!(desk.save(drives, &third, place), None, "{at}");
        assert!(are_there() && !desk.known(drives).is_behind(), "{at}");

        for (bytes, list) in &lists {
            fs::write(list, bytes).unwrap();
        }
        desk.renew(drives, place).unwrap();
        assert_eq!((desk.lists_of_keys(), desk.opened_by(drives)), (2, None));
        assert_eq!(desk.files_with(NEW), Some(6), "{at}");
        done.is_none()
    };
    assert!(!tries(usize::MAX, true));
    everywhere(|at| tries(at, false));
}

/// Its key is the only one to keep, however many come after it.
#[test]
fn an_old_list_that_cant_be_read_is_one_key() {
    let two = Two::new();
    let (desk, drives, place) = (&two.desk, &two.drives, &two.place);
    let lists = fs::read_dir(desk.ours().join("keys")).unwrap();
    for list in lists {
        makes_unreadable(&list.unwrap().path());
    }
    for (new, at) in [(NEW, 1), (THIRD, 2)] {
        desk.gets_key(new, at);
        desk.journal.typed_in.set(true);
        desk.renew(drives, place).unwrap();
        let key = desk.known(drives).key.unwrap();
        let before = vec![Some("1970-01-01T00:00:01Z".to_owned())];
        assert_eq!((key.is, key.before), (WhichKey::Earlier, before), "{at}");
        assert_eq!(key.code.as_deref(), Some("place_failing"), "{at}");
    }
}

/// The journal's own files are from a backup, from before the drive was moved on
/// to the key in between. So that one has to be kept too, until the drive has
/// been read again.
#[test]
fn a_drive_can_be_on_a_later_key_than_the_record_says() {
    let two = Two::new();
    let (desk, drives, place) = (&two.desk, &two.drives, &two.place);
    let places = desk.journal.folder.path().join("bundles/places");
    let record = places.join(place).with_extension("json");
    let before = fs::read(&record).unwrap();
    desk.gets_key(NEW, 4_000_000_000);
    desk.journal.typed_in.set(true);
    desk.renew(drives, place).unwrap();
    fs::write(&record, before).unwrap();
    desk.gets_key(THIRD, 4_000_000_001);

    let all = [KEY, NEW, THIRD].map(|key| desk.files_with(key));
    assert_eq!(all, [None, Some(4), None]);
    let at = |second: i64| Some(format!("2096-10-02T07:06:4{second}Z"));
    let keeps = || {
        let key = desk.known(drives).key.unwrap();
        (key.is, key.before)
    };
    let both = (WhichKey::Earlier, vec![at(0), at(1)]);
    assert_eq!(keeps(), both);
    // For a while, the settings were from back then too.
    let now = desk.journal.key.replace(Some(KEY.to_owned()));
    let earlier = desk.journal.earlier.take();
    assert!(desk.workspace(drives).check_place(place).is_err());
    assert_eq!(desk.opened_by(drives), Some(WhichKey::Newer));
    desk.journal.key.replace(now);
    desk.journal.earlier.replace(earlier);
    assert_eq!(keeps(), both);
    // It was there since, and nobody looked at its lists.
    desk.workspace(drives).tidy_place(place).unwrap();
    assert_eq!(keeps(), both);
    // Nobody is asked to keep more and more of them for one that's lost.
    let workspace = desk.workspace(drives);
    let whole = fs::read(&record).unwrap();
    workspace.lose_place(place, "2027-01-02T03:04:05Z").unwrap();
    let known = workspace.known_places().unwrap();
    let lost = known.iter().find(|known| known.id == *place).unwrap();
    assert_eq!(lost.key.as_ref().unwrap().before, [at(0)]);
    drop(workspace);
    fs::write(&record, whole).unwrap();

    desk.journal.typed_in.set(true);
    desk.renew(drives, place).unwrap();
    assert_eq!(desk.known(drives).key, None);
    let all = [NEW, THIRD].map(|key| desk.files_with(key));
    assert_eq!(all, [None, Some(4)]);
}

/// The same, and the lists for the key in between can't be read. Nobody knows
/// what they have, so that key is still named.
#[test]
fn a_list_nobody_knows_that_cant_be_read() {
    let two = Two::new();
    let (desk, drives, place) = (&two.desk, &two.drives, &two.place);
    let places = desk.journal.folder.path().join("bundles/places");
    let record = places.join(place).with_extension("json");
    let before = fs::read(&record).unwrap();
    desk.gets_key(NEW, 1);
    desk.journal.typed_in.set(true);
    desk.renew(drives, place).unwrap();
    let lists = fs::read_dir(desk.ours().join("keys")).unwrap();
    let lists = lists.map(|list| list.unwrap().path());
    let lists = lists.filter(|list| text_of(list, NEW).is_some());
    let lists: Vec<_> = lists.map(|list| (makes_unreadable(&list), list)).collect();
    assert_eq!(lists.len(), 2);
    fs::write(&record, before).unwrap();

    desk.gets_key(THIRD, 2);
    desk.journal.typed_in.set(true);
    desk.renew(drives, place).unwrap();
    let at = |second: i64| Some(format!("1970-01-01T00:00:0{second}Z"));
    let known = desk.known(drives);
    assert!(!known.is_behind());
    let key = known.key.unwrap();
    assert_eq!(
        (key.is, key.before),
        (WhichKey::Earlier, vec![at(2), at(1)])
    );
    assert_eq!(key.code.as_deref(), Some("place_failing"));
    assert!(desk.todo(drives).contains(&Todo::Renew(place.clone())));

    for (bytes, list) in lists {
        fs::write(list, bytes).unwrap();
    }
    desk.renew(drives, place).unwrap();
    assert!(desk.known(drives).key.is_none());
    assert_eq!(desk.lists_of_keys(), 2);
}

/// Each opens everything in its turn, and none before it opens anything.
#[test]
fn one_new_key_after_another() {
    let two = Two::new();
    let (desk, drives, place) = (&two.desk, &two.drives, &two.place);
    let keys = (1..4).map(|n| format!("{n}{}", &NEW[1..]));
    let keys: Vec<_> = [KEY.to_owned()].into_iter().chain(keys).collect();
    for (key, at) in keys[1..].iter().zip(1..) {
        desk.gets_key(key, at);
        desk.journal.typed_in.set(true);
        desk.renew(drives, place).unwrap();
        assert_eq!((desk.lists_of_keys(), desk.opened_by(drives)), (2, None));
        for other in &keys {
            let opens = (other == key).then_some(4);
            assert_eq!(desk.files_with(other), opens, "{other} for {key}");
        }
    }
}

/// The journal's own list is damaged. The drive has all of it, for the key
/// before too, and reading is enough to get it back.
#[test]
fn a_damaged_list_comes_back_from_the_drive() {
    for is_typed_in in [false, true] {
        let two = Two::new();
        let (desk, drives, place) = (&two.desk, &two.drives, &two.place);
        desk.gets_key(NEW, 1);
        desk.journal.typed_in.set(is_typed_in);
        for n in 1..3 {
            let mut bytes = fs::read(desk.own_keys()).unwrap();
            let last = bytes.len() - 1;
            bytes[last] ^= 1;
            fs::write(desk.own_keys(), &bytes).unwrap();
            desk.assert_reads_all(drives, place);
            let aside = format!("keys.unopened.{n}.age");
            let aside = desk.own_keys().with_file_name(aside);
            assert_eq!(fs::read(aside).unwrap(), bytes);
            assert_ne!(fs::read(desk.own_keys()).unwrap(), bytes);
        }
        let old = desk.files_with(KEY);
        assert_eq!(old.is_none(), is_typed_in);
    }
}

/// Another key comes while something is being saved. What was begun for the one
/// before doesn't go on, and nothing is lost. Whoever has the one before, and a
/// copy of its lists, can open what was there by then, and nothing that came
/// later.
#[test]
fn a_new_key_in_the_middle_of_a_save() {
    let went_on = AtomicUsize::new(0);
    everywhere(|at| {
        let (desk, drives) = (Desk::new(), Drives::new());
        small_bundle(&desk);
        let place = desk.place(&drives);
        let id = desk.list(&drives);
        let names = || {
            let pieces = desk.pieces().into_iter();
            let names = pieces.map(|path| path.file_stem().unwrap().to_str().unwrap().to_owned());
            names.collect::<BTreeSet<_>>()
        };
        let (steps, then) = (Cell::new(0), RefCell::default());
        let acting = drives.at_each(|_, _| {
            steps.set(steps.get() + 1);
            if steps.get() == at {
                desk.gets_key(NEW, 1);
                desk.journal.typed_in.set(true);
                then.replace(names());
            }
            Ok(())
        });
        let rest = desk.save(&acting, &id, &place);
        let was_there = steps.get() >= at;
        // The one that was on its way there, and no more.
        let sealed_before = names();
        let on_its_way = sealed_before.difference(&then.borrow()).count();
        assert!(!was_there || on_its_way < 2, "{at}");
        let mut copied = desk.keys();
        copied.retain(|(list, _)| list.starts_with(desk.ours()));
        if was_there {
            desk.renew(&drives, &place).unwrap();
        }
        if rest.is_some() {
            assert_eq!(desk.save(&drives, &id, &place), None, "{at}");
        }
        desk.assert_reads_all(&drives, &place);
        let key = if was_there { NEW } else { KEY };
        let (out, back) = desk.back_with(key).unwrap();
        assert_eq!((back.missing, back.not_written), (0, 0), "{at}");
        assert!(back.damaged_pieces.is_empty() && back.unlisted.is_empty());
        let files = tree(&out.path().join(&id).join("files"));
        same(&tree(desk.source.path()), &files);
        if was_there {
            let later: BTreeSet<_> = names().difference(&sealed_before).cloned().collect();
            // At the very end, all that it needs is there already.
            went_on.fetch_add(usize::from(!later.is_empty()), Ordering::Relaxed);
            for (list, bytes) in copied {
                fs::write(list, bytes).unwrap();
            }
            let opened = match desk.back_with(KEY) {
                Ok((_, back)) => {
                    let closed: BTreeSet<_> = back.damaged_pieces.into_iter().collect();
                    names().difference(&closed).cloned().collect()
                }
                Err(RecoverError::WrongKey) => BTreeSet::new(),
                Err(error) => panic!("{error}"),
            };
            assert!(opened.is_disjoint(&later), "{at}");
        }
        was_there
    });
    assert!(went_on.into_inner() > 5);
}

/// The pair of a bundle that's gone for good goes with the key before, and no
/// other one does.
#[test]
fn what_is_gone_has_no_key_any_more() {
    let two = Two::new();
    let (desk, drives, place) = (&two.desk, &two.drives, &two.place);
    let bundles = desk.journal.folder.path().join("bundles");
    let [gone, in_trash] = &two.ids;
    for id in [gone, in_trash] {
        desk.workspace(drives).note_pieces(id).unwrap();
        let trash = desk.journal.folder.path().join(id);
        fs::rename(bundles.join(id), trash).unwrap();
    }
    fs::remove_dir_all(desk.journal.folder.path().join(gone)).unwrap();
    fs::create_dir_all(bundles.join("erased")).unwrap();
    fs::write(bundles.join("erased").join(gone), "").unwrap();

    desk.gets_key(NEW, 1);
    desk.journal.typed_in.set(true);
    let both = BTreeSet::from([gone.clone(), in_trash.clone()]);
    let one = BTreeSet::from([in_trash.clone()]);
    assert_eq!(desk.bundles_with(KEY), vec![both; 3]);
    // Its pieces go first, and then nothing needs it.
    let pieces = desk.pieces().len();
    desk.renew(drives, place).unwrap();
    assert!(desk.pieces().len() < pieces);
    assert_eq!(desk.known(drives).left, LeftThere::default());
    assert_eq!(desk.bundles_with(NEW), vec![one.clone(); 3]);

    desk.gets_key(THIRD, 2);
    desk.journal.typed_in.set(true);
    desk.renew(drives, place).unwrap();
    assert_eq!(desk.bundles_with(THIRD), vec![one; 3]);
    assert!(desk.bundles_with(NEW).is_empty());
}

/// Wherever that's cut off, whatever is still there opens with a key that its
/// owner is told to have. In the end, what's gone has none.
#[test]
fn killed_at_any_step_the_trash_still_opens() {
    everywhere(|at| {
        let two = Two::new();
        let (desk, drives, place) = (&two.desk, &two.drives, &two.place);
        let bundles = desk.journal.folder.path().join("bundles");
        let [gone, in_trash] = &two.ids;
        for id in [gone, in_trash] {
            desk.workspace(drives).note_pieces(id).unwrap();
            let trash = desk.journal.folder.path().join(id);
            fs::rename(bundles.join(id), trash).unwrap();
        }
        fs::create_dir_all(bundles.join("erased")).unwrap();
        fs::write(bundles.join("erased").join(gone), "").unwrap();

        desk.gets_key(NEW, 1);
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
        let is_behind = desk.known(drives).is_behind();
        let has = if is_behind { KEY } else { NEW };
        let (out, back) = desk.back_with(has).unwrap();
        assert!(back.damaged_pieces.is_empty(), "{at}");
        let files = tree(&out.path().join(in_trash).join("files"));
        assert_eq!(files.len(), 2, "{at}");
        desk.renew(drives, place).unwrap();
        let one = BTreeSet::from([in_trash.clone()]);
        assert_eq!(desk.bundles_with(NEW), vec![one; 3], "{at}");
        assert_eq!(desk.files_with(NEW), Some(2));
        done.is_none()
    });
}

/// A lost drive can be found again, and then somebody has to be able to open
/// what's on it, to take it away.
#[test]
fn what_a_lost_drive_has_keeps_its_key() {
    let two = Two::new();
    let (desk, drives, old) = (&two.desk, &two.drives, &two.place);
    let bundles = desk.journal.folder.path().join("bundles");
    let gone = &two.ids[0];
    desk.workspace(drives)
        .lose_place(old, "2027-01-02T03:04:05Z")
        .unwrap();
    let other = tempfile::tempdir_in(std::env::temp_dir().canonicalize().unwrap()).unwrap();
    let workspace = desk.workspace(drives);
    let new = workspace.choose_place(other.path(), DriveKind::External, None, 1, None, false);
    let new = new.unwrap().id;
    desk.workspace(drives).note_pieces(gone).unwrap();
    fs::remove_dir_all(bundles.join(gone)).unwrap();
    fs::create_dir_all(bundles.join("erased")).unwrap();
    fs::write(bundles.join("erased").join(gone), "").unwrap();

    desk.gets_key(NEW, 1);
    desk.journal.typed_in.set(true);
    desk.renew(drives, &new).unwrap();
    let own = desk.bundles_in(&desk.own_keys(), NEW).unwrap();
    assert!(own.contains(gone), "{own:?}");
    // The one that's lost isn't touched, and the key from then opens it.
    assert_eq!(desk.files_with(KEY), Some(4));
    let known = desk.workspace(drives).known_places().unwrap();
    let lost = known.iter().find(|place| place.lost.is_some()).unwrap();
    let key = lost.key.as_ref().unwrap();
    assert_eq!((key.is, key.before.len()), (WhichKey::Earlier, 1));
}

/// It doesn't wait for the drive to be plugged in again, which is there.
#[test]
fn what_waited_for_the_new_key_goes_on() {
    let two = Two::new();
    let (desk, drives, place) = (&two.desk, &two.drives, &two.place);
    drives
        .volumes
        .replace(vec!["/".into(), desk.drive.path().into()]);
    desk.gets_key(NEW, 1);
    desk.put("name.txt", "three");
    let third = desk.list(drives);
    assert!(desk.save(drives, &third, place).is_some());
    let save = Todo::Save {
        bundle: third.clone(),
        place: place.clone(),
    };
    assert!(!desk.todo(drives).contains(&save));
    desk.journal.typed_in.set(true);
    let todo = desk.todo(drives);
    assert_eq!(todo.first(), Some(&Todo::Renew(place.clone())), "{todo:?}");
    desk.renew(drives, place).unwrap();
    let todo = desk.todo(drives);
    assert!(!todo.contains(&Todo::Renew(place.clone())), "{todo:?}");
    assert!(todo.contains(&save), "{todo:?}");
    assert_eq!(desk.save(drives, &third, place), None);
}

/// What the program wrote before it knew of any change doesn't say which key
/// it's for. It opens all the same, and a change finds it.
#[test]
fn what_says_nothing_about_its_key() {
    let two = Two::new();
    let (desk, drives, place) = (&two.desk, &two.drives, &two.place);
    let bundles = desk.journal.folder.path().join("bundles");
    let record = bundles.join("places").join(place).with_extension("json");
    let mut old: serde_json::Value = serde_json::from_slice(&fs::read(&record).unwrap()).unwrap();
    old.as_object_mut().unwrap().remove("opens").unwrap();
    for list in old["lists"].as_array_mut().unwrap() {
        list.as_object_mut().unwrap().remove("key").unwrap();
    }
    fs::write(&record, old.to_string()).unwrap();
    // Nothing has changed yet, so it isn't for an earlier one.
    desk.assert_reads_all(drives, place);
    assert_eq!(desk.known(drives).key, None);
    fs::write(&record, old.to_string()).unwrap();
    desk.gets_key(NEW, 1);
    desk.journal.typed_in.set(true);
    assert_eq!(desk.opened_by(drives), Some(WhichKey::Earlier));
    desk.renew(drives, place).unwrap();
    assert_eq!(desk.known(drives).key, None);
    assert_eq!(
        (desk.files_with(KEY), desk.files_with(NEW)),
        (None, Some(4))
    );
}

/// The journal has the keys, and nothing on record about any drive. Until its
/// owner has typed in the new key, the one that turns up isn't written to.
#[test]
fn a_drive_that_isnt_on_record() {
    let two = Two::new();
    let (desk, drives) = (&two.desk, &two.drives);
    fs::remove_dir_all(desk.journal.folder.path().join("bundles/places")).unwrap();
    desk.gets_key(NEW, 1);
    let there = tree(desk.drive.path());
    let adds = || {
        let workspace = desk.workspace(drives);
        workspace.add_place(desk.drive.path(), DriveKind::External)
    };
    assert!(matches!(adds(), Err(WorkError::KeyNotConfirmed)));
    same(&there, &tree(desk.drive.path()));
    let known = desk.workspace(drives).known_places().unwrap();
    assert!(known.is_empty());

    desk.journal.typed_in.set(true);
    let place = adds().unwrap().id;
    assert_eq!(desk.opened_by(drives), None);
    let all = (desk.files_with(KEY), desk.files_with(NEW));
    assert_eq!(all, (None, Some(4)));
    let checked = desk.check(drives, &place);
    assert!(checked.done && checked.bad.is_empty() && checked.no_key.is_empty());
}

/// The journal is from before the change, and from before it had the drive on
/// record too. The change was cut off, so there are lists for both keys. What's
/// there for the newer one is left alone.
#[test]
fn a_drive_that_isnt_on_record_has_a_newer_key() {
    let two = Two::new();
    let (desk, drives, place) = (&two.desk, &two.drives, &two.place);
    desk.gets_key(NEW, 1);
    desk.journal.typed_in.set(true);
    let keys = desk.ours().join("keys");
    let stays = drives.at_each(|step, path| match step {
        Step::Remove if path.starts_with(&keys) => Err(io::Error::other("no")),
        _ => Ok(()),
    });
    assert!(desk.renew(&stays, place).is_err());
    assert_eq!(desk.lists_of_keys(), 4);
    fs::remove_dir_all(desk.journal.folder.path().join("bundles/places")).unwrap();
    *desk.journal.key.borrow_mut() = Some(KEY.to_owned());
    let earlier = desk.journal.earlier.take();
    desk.journal.typed_in.set(true);
    let there = tree(desk.drive.path());
    let workspace = desk.workspace(drives);
    let added = workspace.add_place(desk.drive.path(), DriveKind::External);
    assert!(matches!(added, Err(WorkError::NewerKey { .. })));
    let shown = workspace.drive(desk.drive.path()).unwrap();
    let newer = Archive {
        key: WhoseKey::Newer,
        own: Some(OwnKey::Change),
    };
    assert_eq!((shown.refused, shown.archive), (None, Some(newer)));
    same(&there, &tree(desk.drive.path()));

    // With the settings of now, or when the others there are only damaged, it's
    // as good as any.
    *desk.journal.key.borrow_mut() = Some(NEW.to_owned());
    *desk.journal.earlier.borrow_mut() = earlier;
    let shown = workspace.drive(desk.drive.path()).unwrap();
    let same_key = Archive {
        key: WhoseKey::Same,
        own: None,
    };
    assert_eq!((shown.refused, shown.archive), (None, Some(same_key)));
    *desk.journal.key.borrow_mut() = Some(KEY.to_owned());
    desk.journal.earlier.take();
    let lists = fs::read_dir(desk.ours().join("keys")).unwrap();
    let mut lists = lists.map(|list| list.unwrap().path());
    let one = lists.find(|list| text_of(list, NEW).is_some()).unwrap();
    let whole = fs::read(&one).unwrap();
    fs::write(&one, &whole[..whole.len() - 1]).unwrap();
    let shown = workspace.drive(desk.drive.path()).unwrap();
    let same_key = Archive {
        key: WhoseKey::Same,
        own: None,
    };
    assert_eq!((shown.refused, shown.archive), (None, Some(same_key)));
}

/// It's turned off, so nothing there changes. Its owner still has to know which
/// key it needs.
#[test]
fn a_drive_that_is_off_needs_the_key_from_then() {
    let two = Two::new();
    let (desk, drives) = (&two.desk, &two.drives);
    desk.workspace(drives).turn_off().unwrap();
    desk.gets_key(NEW, 1);
    desk.journal.typed_in.set(true);
    let known = desk.known(drives);
    assert!(known.off && desk.todo(drives).is_empty());
    let key = known.key.unwrap();
    assert_eq!((key.is, key.before.len()), (WhichKey::Earlier, 1));
    assert_eq!(desk.files_with(KEY), Some(4));
}

/// The key of a bundle is in nothing but damaged lists. They stay, and so does
/// what their owner has to keep for them.
#[test]
fn a_damaged_list_can_be_all_there_is() {
    let two = Two::new();
    let (desk, drives, place) = (&two.desk, &two.drives, &two.place);
    let (_, first) = two.first_keys.last().unwrap();
    fs::write(desk.own_keys(), first).unwrap();
    let mut damaged = Vec::new();
    for list in fs::read_dir(desk.ours().join("keys")).unwrap() {
        let list = list.unwrap().path();
        let mut bytes = fs::read(&list).unwrap();
        let last = bytes.len() - 1;
        bytes[last] ^= 1;
        fs::write(&list, &bytes).unwrap();
        damaged.push((list, bytes));
    }
    desk.gets_key(NEW, 1);
    desk.journal.typed_in.set(true);
    for is_first in [true, false] {
        desk.renew(drives, place).unwrap();
        let known = desk.known(drives);
        assert!(!known.is_behind());
        // Only reading all of it shows which bundle that is.
        assert_eq!(known.checks.wanted, is_first);
        assert!(!desk.check(drives, place).no_key.is_empty());
        let key = known.key.unwrap();
        assert_eq!((key.is, key.before.len()), (WhichKey::Earlier, 1));
        assert_eq!(key.code.as_deref(), Some("damaged"));
        assert_eq!(desk.lists_of_keys(), 4);
        for (list, bytes) in &damaged {
            assert_eq!(fs::read(list).unwrap(), *bytes);
        }
    }

    // And so it goes on, whatever comes after it.
    desk.gets_key(THIRD, 2);
    let keeps = || {
        let key = desk.known(drives).key.unwrap();
        let before = key.before.into_iter().flatten();
        let before = before.map(|at| at.strip_prefix("1970-01-01T00:00:0").unwrap().to_owned());
        (key.is, before.collect::<Vec<_>>())
    };
    let both = ["2Z".to_owned(), "1Z".to_owned()];
    assert_eq!(keeps(), (WhichKey::Earlier, both.to_vec()));
    desk.journal.typed_in.set(true);
    desk.renew(drives, place).unwrap();
    assert_eq!(keeps(), (WhichKey::Earlier, both[1..].to_vec()));
    for (list, bytes) in &damaged {
        assert_eq!(fs::read(list).unwrap(), *bytes);
    }
}

/// The lists couldn't be read when a bundle that only they had a key for got
/// another one. Then they turn out to be damaged, and by that time nothing else
/// says that a key was lost.
#[test]
fn damaged_once_it_can_be_read() {
    let (desk, drives) = (Desk::new(), Drives::new());
    desk.put("a.txt", "a");
    let place = desk.place(&drives);
    let first = desk.list(&drives);
    assert_eq!(desk.save(&drives, &first, &place), None);
    let own = fs::read(desk.own_keys()).unwrap();
    desk.put("more.bin", noise(1, 300 * KIB));
    let id = desk.list(&drives);
    let acting = drives.at_each(|step, _| match step {
        Step::Confirmed => resume_unwind(Box::new(Killed)),
        _ => Ok(()),
    });
    assert!(killed(|| desk.save(&acting, &id, &place)).is_none());
    fs::write(desk.own_keys(), own).unwrap();
    let lists = fs::read_dir(desk.ours().join("keys")).unwrap();
    let lists = lists.map(|list| list.unwrap().path());
    let lists: Vec<_> = lists.map(|list| (makes_unreadable(&list), list)).collect();
    desk.gets_key(NEW, 1);
    desk.journal.typed_in.set(true);
    desk.save(&drives, &id, &place);
    let has = |keys: BTreeSet<String>| keys.contains(&id);
    let with_new = desk.bundles_with(NEW);
    assert!(with_new.len() == 3 && with_new.into_iter().all(has));
    for (bytes, list) in &lists {
        fs::write(list, &bytes[..bytes.len() - 1]).unwrap();
    }
    for _ in 0..2 {
        desk.renew(&drives, &place).unwrap();
        for (bytes, list) in &lists {
            assert_eq!(fs::read(list).unwrap(), bytes[..bytes.len() - 1]);
        }
        let key = desk.known(&drives).key.unwrap();
        assert_eq!(key.code.as_deref(), Some("damaged"));
    }
}

/// A bundle is on its way to the drive, and its key is in nothing but damaged
/// lists for the key before. It gets another for what comes later. Wherever
/// that's cut off, the damaged ones stay.
#[test]
fn killed_at_any_step_a_damaged_list_stays() {
    everywhere(|at| {
        let (desk, drives) = (Desk::new(), Drives::new());
        desk.put("a.txt", "a");
        let place = desk.place(&drives);
        let first = desk.list(&drives);
        assert_eq!(desk.save(&drives, &first, &place), None);
        let own = fs::read(desk.own_keys()).unwrap();
        desk.put("more.bin", noise(1, 300 * KIB));
        let id = desk.list(&drives);
        let acting = drives.at_each(|step, _| match step {
            Step::Confirmed => resume_unwind(Box::new(Killed)),
            _ => Ok(()),
        });
        assert!(killed(|| desk.save(&acting, &id, &place)).is_none());
        fs::write(desk.own_keys(), own).unwrap();
        let lists = fs::read_dir(desk.ours().join("keys")).unwrap();
        let damaged = lists.map(|list| {
            let list = list.unwrap().path();
            let bytes = fs::read(&list).unwrap();
            fs::write(&list, &bytes[..bytes.len() - 1]).unwrap();
            (list, bytes[..bytes.len() - 1].to_vec())
        });
        let damaged: Vec<_> = damaged.collect();
        desk.gets_key(NEW, 1);
        desk.journal.typed_in.set(true);

        let steps = Cell::new(0);
        let acting = drives.at_each(|_, _| {
            steps.set(steps.get() + 1);
            if steps.get() == at {
                resume_unwind(Box::new(Killed));
            }
            Ok(())
        });
        let done = killed(|| desk.save(&acting, &id, &place));
        match desk.workspace(&drives).save_to(&id, &place) {
            // It was over, and only cleaning up was cut off.
            Ok(()) | Err(WorkError::AlreadySaved) => {}
            Err(error) => panic!("{at}: {error}"),
        }
        for (list, bytes) in &damaged {
            assert_eq!(fs::read(list).unwrap(), *bytes, "{at}");
        }
        let has = |keys: BTreeSet<String>| keys.contains(&id);
        assert!(desk.bundles_with(NEW).into_iter().all(has), "{at}");
        assert_eq!(desk.opened_by(&drives), Some(WhichKey::Earlier), "{at}");
        done.is_none()
    });
}

/// Wherever the journal still knows that bundle from, and also once it has
/// another key for what came later.
#[test]
fn a_damaged_list_stays_for_whoever_needs_it() {
    for from in ["its folder", "the drive's record", "a save that isn't over"] {
        let (desk, drives) = (Desk::new(), Drives::new());
        desk.put("a.txt", "a");
        let place = desk.place(&drives);
        let first = desk.list(&drives);
        assert_eq!(desk.save(&drives, &first, &place), None);
        let own = fs::read(desk.own_keys()).unwrap();
        desk.put("more.bin", noise(1, 300 * KIB));
        let id = desk.list(&drives);
        let is_half = from.starts_with("a save");
        if is_half {
            let acting = drives.at_each(|step, _| match step {
                Step::Confirmed => resume_unwind(Box::new(Killed)),
                _ => Ok(()),
            });
            assert!(killed(|| desk.save(&acting, &id, &place)).is_none());
        } else {
            assert_eq!(desk.save(&drives, &id, &place), None);
        }
        if from.ends_with("record") {
            let bundles = desk.journal.folder.path().join("bundles");
            fs::remove_dir_all(bundles.join(&id)).unwrap();
        }
        fs::write(desk.own_keys(), own).unwrap();
        let lists = fs::read_dir(desk.ours().join("keys")).unwrap();
        let damaged = lists.map(|list| {
            let list = list.unwrap().path();
            let bytes = fs::read(&list).unwrap();
            fs::write(&list, &bytes[..bytes.len() - 1]).unwrap();
            (list, bytes.len() as u64 - 1)
        });
        let damaged: Vec<_> = damaged.collect();
        let are_there = || {
            let is_there = |(list, size): &(PathBuf, u64)| {
                fs::metadata(list).is_ok_and(|there| there.len() == *size)
            };
            damaged.len() == 2 && damaged.iter().all(is_there)
        };
        desk.gets_key(NEW, 1);
        desk.journal.typed_in.set(true);
        desk.renew(&drives, &place).unwrap();
        let key = desk.known(&drives).key.unwrap();
        assert_eq!(key.code.as_deref(), Some("damaged"), "{from}");
        assert!(are_there(), "{from}");
        if is_half {
            desk.save(&drives, &id, &place);
            let has = |keys: BTreeSet<String>| keys.contains(&id);
            assert!(desk.bundles_with(NEW).into_iter().all(has));
        }
        desk.renew(&drives, &place).unwrap();
        assert!(are_there(), "{from}");
        let key = desk.known(&drives).key.unwrap();
        assert_eq!(key.code.as_deref(), Some("damaged"), "{from}");
    }
}

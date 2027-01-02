// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The password of a locked zip, from when it's given until it's gone from
//! everywhere.

use std::io::{Cursor, Write as _};
use std::rc::Rc;

use zip::unstable::write::FileOptionsExt as _;
use zip::write::{SimpleFileOptions, ZipWriter};

use super::renewed::{NEW, THIRD, text_of};
use super::taking::number;
use super::*;
use crate::take::{assert_all, contents, take};
use solstone_core_bundles::{ExposeSecret, Handed, Password, at_each_record, new_id};

pub(super) const PASSWORD: &str = "open sesame";
const FOURTH: &str = "456789ABCDEFGHJKMNPQRSTVWXYZ0123456789ABCDEFGHJKMNPQRSTVWXYZ0123";

/// The password that's sealed there for a recovery key. None when this isn't the
/// one.
fn password_in(path: &Path, key: &str) -> Option<String> {
    let text = text_of(path, key)?;
    text.lines().next().map(str::to_owned)
}

impl Desk {
    /// Puts these into the source, each with what's in the fixture, or with its
    /// own name.
    fn pick_of(&self, files: &[(&str, Option<&str>)]) -> Vec<PathBuf> {
        let put = |(name, fixture): &(&str, Option<&str>)| {
            let bytes = fixture.map_or_else(|| name.as_bytes().to_vec(), read_fixture);
            self.put(name, bytes);
            self.source.path().join(name)
        };
        files.iter().map(put).collect()
    }

    fn takes_on(&self, drives: &Drives, id: &str, paths: &[PathBuf]) {
        let handed = Handed {
            id: id.to_owned(),
            paths: paths.to_vec(),
            name: Some("mine".to_owned()),
            ..Handed::default()
        };
        self.workspace(drives).take_on(handed).unwrap();
    }

    fn locked(&self, drives: &dyn Disks) -> String {
        let zip = self.source.path().join("a.zip");
        fs::write(&zip, read_fixture("passwords/7z-AES256.zip")).unwrap();
        let bundle = self.workspace(drives).add(&[zip], None, false).unwrap();
        assert_eq!(bundle.rest, Rest::Waiting(Wait::Locked));
        bundle.id
    }

    fn sealed(&self, drives: &dyn Disks, id: &str) -> String {
        let workspace = self.workspace(drives);
        let wrong = Password::new("open sesamE".to_owned().into());
        assert!(workspace.is_its_password(id, &wrong).unwrap().is_none());
        let typed = Password::new(PASSWORD.to_owned().into());
        let right = workspace.is_its_password(id, &typed).unwrap().unwrap();
        workspace.seal_password(&right).unwrap()
    }

    /// A locked zip that was given its password, and is listed.
    pub(super) fn unlocked(&self, drives: &dyn Disks, save: bool) -> String {
        let id = self.locked(drives);
        let sealed = self.sealed(drives, &id);
        let workspace = self.workspace(drives);
        workspace.unlock(&id, save, &sealed).unwrap();
        assert_eq!(workspace.resume(&id).unwrap().rest, Rest::Listed);
        id
    }

    fn in_journal(&self, id: &str) -> PathBuf {
        let bundles = self.journal.folder.path().join("bundles");
        bundles.join(id).join("password.age")
    }

    pub(super) fn on_drive(&self, id: &str) -> PathBuf {
        let ours = self.drive.path().join("solstone-archive/passwords");
        ours.join(format!("{id}.age"))
    }

    /// Everything that's in the drive's folder for them.
    fn passwords(&self) -> Vec<PathBuf> {
        let folder = self.drive.path().join("solstone-archive/passwords");
        tree(&folder).into_keys().collect()
    }

    pub(super) fn shown(&self, drives: &dyn Disks, id: &str) -> Option<String> {
        let password = self.workspace(drives).saved_password(id).unwrap();
        password.map(|password| password.expose_secret().to_owned())
    }

    /// It's nowhere as it was typed.
    fn assert_sealed(&self, at: usize) {
        for root in [self.journal.folder.path(), self.drive.path()] {
            for (path, is) in tree(root) {
                let Is::File(bytes, mode, _) = is else {
                    continue;
                };
                let mut parts = bytes.windows(PASSWORD.len());
                let has = parts.any(|part| part == PASSWORD.as_bytes());
                assert!(!has, "{} at {at}", path.display());
                let is_private = mode == 0o600 || cfg!(windows);
                assert!(is_private || !path.ends_with("password.age"));
            }
        }
    }

    /// What else there is on the drive.
    fn rest_of_drive(&self) -> BTreeMap<PathBuf, Vec<u8>> {
        let files = tree(self.drive.path()).into_iter();
        let files = files.filter_map(|(path, is)| match is {
            Is::File(bytes, ..) => Some((path, bytes)),
            _ => None,
        });
        let ours = Path::new("solstone-archive/passwords");
        files.filter(|(path, _)| !path.starts_with(ours)).collect()
    }

    fn to_go(&self, drives: &dyn Disks) -> Vec<String> {
        let places = self.workspace(drives).known_places().unwrap();
        places
            .into_iter()
            .flat_map(|place| place.passwords_to_go)
            .collect()
    }
}

/// The password, and the bundle that it was saved with. Only one test on Linux asks.
#[cfg(all(target_os = "linux", feature = "full-tests"))]
pub(super) fn saved_with_it(desk: &Desk, drives: &Drives, place: &str) -> (&'static str, String) {
    let id = desk.unlocked(drives, true);
    assert_eq!(desk.save(drives, &id, place), None);
    fs::remove_file(desk.source.path().join("a.zip")).unwrap();
    (PASSWORD, id)
}

/// Counts what's done with the drive and what's written down in the journal,
/// and all ends at one of them.
struct Ends {
    at: usize,
    steps: Rc<Cell<usize>>,
    /// Nothing else that a test does is counted.
    is_on: Rc<Cell<bool>>,
}

impl Ends {
    fn at(at: usize) -> Self {
        let (steps, is_on) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(false)));
        let (count, counts) = (Rc::clone(&steps), Rc::clone(&is_on));
        at_each_record(Some(Box::new(move |_| {
            if counts.get() {
                Self::one(&count, at);
            }
        })));
        Self { at, steps, is_on }
    }

    fn killed<T>(&self, run: impl FnOnce() -> T) -> Option<T> {
        self.is_on.set(true);
        let done = killed(run);
        self.is_on.set(false);
        done
    }

    fn one(steps: &Cell<usize>, at: usize) {
        steps.set(steps.get() + 1);
        if steps.get() == at {
            resume_unwind(Box::new(Killed));
        }
    }

    fn step(&self) -> io::Result<()> {
        if self.is_on.get() {
            Self::one(&self.steps, self.at);
        }
        Ok(())
    }

    /// Whether it got that far.
    fn over(self) -> bool {
        at_each_record(None);
        self.steps.get() >= self.at
    }
}

/// Killed anywhere from giving it to the end of the save, it goes on, nobody
/// gives it twice, and it's never anywhere as it was typed.
#[test]
fn nobody_finds_it() {
    for save in [false, true] {
        everywhere(|at| {
            let (desk, drives) = (Desk::new(), Drives::new());
            let place = desk.place(&drives);
            let id = desk.locked(&drives);
            let sealed = desk.sealed(&drives, &id);
            let ends = Ends::at(at);
            let acting = drives.at_each(|_, _| ends.step());
            let done = |does: &dyn Fn(&Workspace<'_>) -> Result<(), WorkError>| {
                let first = ends.killed(|| does(&desk.workspace(&acting)));
                desk.assert_sealed(at);
                match first.unwrap_or_else(|| does(&desk.workspace(&acting))) {
                    Ok(()) | Err(WorkError::AlreadyListed | WorkError::AlreadySaved) => {}
                    Err(error) => panic!("{error} at {at}"),
                }
            };
            done(&|workspace| workspace.unlock(&id, save, &sealed));
            done(&|workspace| workspace.resume(&id).map(drop));
            done(&|workspace| workspace.save_to(&id, &place));
            let was_there = ends.over();
            assert_eq!(desk.rests(&drives, &id), None, "{at}");
            desk.assert_saved(&drives, &id, &place);
            desk.assert_sealed(at);

            // Only where its owner wanted it.
            assert_eq!(desk.saved(&drives, &id).has_password, save, "{at}");
            assert_eq!(desk.shown(&drives, &id).is_some(), save, "{at}");
            assert_eq!(desk.in_journal(&id).exists(), save, "{at}");
            assert_eq!(desk.passwords().len(), usize::from(save), "{at}");
            let workspace = desk.journal.folder.path().join("bundles/.workspace");
            let left = tree(&workspace).into_keys();
            let left = left.filter(|path| path.ends_with("password.age"));
            assert_eq!(left.count(), 0, "{at}");
            let (out, back) = desk.back();
            assert_eq!(back.passwords, u64::from(save), "{at}");
            let given = fs::read_to_string(out.path().join(&id).join("password.txt")).ok();
            assert_eq!(given.is_some(), save);
            assert!(given.is_none_or(|given| given == format!("{PASSWORD}\n")));
            was_there
        });
    }
}

/// How a drive is while its owner removes a password.
#[derive(Debug, Clone, Copy, PartialEq)]
enum While {
    Here,
    Away,
    Lost,
    /// The bundle goes to the Trash first, and comes back after it.
    InTrash,
}

#[test]
fn removed_it_goes_from_everywhere() {
    for how in [While::Here, While::Away, While::Lost, While::InTrash] {
        everywhere(|at| {
            let (desk, drives) = (Desk::new(), Drives::new());
            let place = desk.place(&drives);
            let id = desk.unlocked(&drives, true);
            assert_eq!(desk.save(&drives, &id, &place), None);
            assert_eq!(desk.shown(&drives, &id).as_deref(), Some(PASSWORD));
            assert!(desk.on_drive(&id).exists());
            let rest = desk.rest_of_drive();
            let ours = desk.drive.path().to_path_buf();
            let away = ours.with_extension("away");
            let is_gone = matches!(how, While::Away | While::Lost);
            if is_gone {
                fs::rename(&ours, &away).unwrap();
            }
            if how == While::Lost {
                let lost = desk.workspace(&drives);
                lost.lose_place(&place, "2027-01-02T03:04:05Z").unwrap();
            }

            let ends = Ends::at(at);
            let acting = drives.at_each(|_, _| ends.step());
            let again = |does: &dyn Fn(&Workspace<'_>) -> Result<(), WorkError>| {
                let first = ends.killed(|| does(&desk.workspace(&acting)));
                first.unwrap_or_else(|| does(&desk.workspace(&acting)))
            };
            again(&|workspace| workspace.remove_password(&id)).unwrap();
            assert!(!desk.in_journal(&id).exists(), "{at}");
            assert_eq!(desk.shown(&drives, &id), None, "{at}");
            assert!(!desk.saved(&drives, &id).has_password, "{at}");
            assert_eq!(desk.to_go(&drives), [id.as_str()], "{at} {how:?}");
            let bundles = desk.journal.folder.path().join("bundles");
            let trash = desk.journal.folder.path().join("trash");
            match how {
                While::Here => {}
                While::Away => {
                    // An empty folder isn't the drive, and says nothing.
                    let tidied = again(&|workspace| workspace.tidy_place(&place));
                    assert!(matches!(tidied, Err(WorkError::PlaceGone)), "{at}");
                    fs::create_dir(&ours).unwrap();
                    assert!(again(&|workspace| workspace.tidy_place(&place)).is_err());
                    assert_eq!(desk.to_go(&drives), [id.as_str()], "{at}");
                    fs::remove_dir(&ours).unwrap();
                    fs::rename(&away, &ours).unwrap();
                }
                While::Lost => {
                    fs::rename(&away, &ours).unwrap();
                    let found = |workspace: &Workspace<'_>| {
                        let found = workspace.add_place(desk.drive.path(), DriveKind::External);
                        found.map(drop)
                    };
                    again(&found).unwrap();
                }
                While::InTrash => {
                    again(&|workspace| workspace.note_pieces(&id)).unwrap();
                    fs::rename(bundles.join(&id), &trash).unwrap();
                }
            }
            // With nothing else to do there, this is what begins by itself.
            if !desk.to_go(&drives).is_empty() {
                again(&|workspace| workspace.tidy_place(&place)).unwrap();
            }
            let was_there = ends.over();
            if how == While::InTrash {
                fs::rename(&trash, bundles.join(&id)).unwrap();
            }
            assert_eq!(desk.passwords(), [] as [PathBuf; 0], "{at} {how:?}");
            assert!(desk.to_go(&drives).is_empty(), "{at} {how:?}");
            assert!(desk.rest_of_drive() == rest, "{at} {how:?}");
            if is_gone {
                // Nothing on it counts before it was read.
                desk.check(&drives, &place);
            }
            desk.assert_saved(&drives, &id, &place);
            assert!(desk.passwords().is_empty() && !desk.in_journal(&id).exists());
            was_there
        });
    }
}

/// Its owner has second thoughts while it's being saved, or stops the save.
#[test]
fn second_thoughts() {
    for stops in [false, true] {
        everywhere(|at| {
            let (desk, drives) = (Desk::new(), Drives::new());
            let place = desk.place(&drives);
            let id = desk.unlocked(&drives, true);
            let ends = Ends::at(at);
            let acting = drives.at_each(|_, _| ends.step());
            let saved = ends.killed(|| desk.save(&acting, &id, &place));
            let was_there = ends.over();
            let workspace = desk.workspace(&drives);
            if stops && saved.is_none() && workspace.stop(&id).is_ok() {
                assert!(workspace.show(&id).is_err(), "{at}");
                desk.check(&drives, &place);
                assert!(desk.pieces().is_empty(), "{at}");
            } else {
                workspace.remove_password(&id).unwrap();
                let went_on = workspace.save_to(&id, &place);
                assert!(
                    matches!(went_on, Ok(()) | Err(WorkError::AlreadySaved)),
                    "{at}"
                );
                if !desk.to_go(&drives).is_empty() {
                    workspace.tidy_place(&place).unwrap();
                }
                desk.assert_saved(&drives, &id, &place);
                assert_eq!(desk.shown(&drives, &id), None, "{at}");
            }
            assert_eq!(desk.passwords(), [] as [PathBuf; 0], "{at} {stops}");
            assert!(desk.to_go(&drives).is_empty(), "{at} {stops}");
            was_there
        });
    }
}

#[test]
fn a_check_mends_it() {
    let (desk, drives) = (Desk::new(), Drives::new());
    let place = desk.place(&drives);
    let id = desk.unlocked(&drives, true);
    assert_eq!(desk.save(&drives, &id, &place), None);
    let (own, there) = (desk.in_journal(&id), desk.on_drive(&id));
    let whole = fs::read(&own).unwrap();
    assert!(whole == fs::read(&there).unwrap());
    let checks = |drives: &dyn Disks| {
        let checked = desk.check(drives, &place);
        assert!(checked.done && checked.bad.is_empty() && checked.no_key.is_empty());
        assert_eq!(checked.unknown, 0);
        let known = desk.workspace(drives).known_places().unwrap();
        assert!(known[0].holds[&id].full && known[0].passwords_to_go.is_empty());
    };
    let is_whole = || fs::read(&own).unwrap() == whole && fs::read(&there).unwrap() == whole;
    let hurt = |path: &Path| {
        let mut bytes = whole.clone();
        *bytes.last_mut().unwrap() ^= 1;
        fs::write(path, bytes).unwrap();
    };
    for path in [&own, &there] {
        hurt(path);
        checks(&drives);
        assert!(is_whole());
        fs::remove_file(path).unwrap();
        assert!(desk.saved(&drives, &id).has_password);
        checks(&drives);
        assert!(is_whole());
    }
    if cfg!(not(windows)) {
        // The journal's own can't be read.
        fs::set_permissions(&own, fs::Permissions::from_mode(0o000)).unwrap();
        checks(&drives);
        assert!(is_whole());
    }
    // It isn't the drive's fault, and it isn't worth anything else going wrong.
    hurt(&there);
    let full = drives.at_each(|step, path| {
        let is_it = step == Step::Write && path.to_string_lossy().contains("passwords");
        match is_it {
            true => Err(io::ErrorKind::StorageFull.into()),
            false => Ok(()),
        }
    });
    checks(&full);
    assert_eq!(desk.shown(&drives, &id).as_deref(), Some(PASSWORD));
    checks(&drives);
    assert!(is_whole());

    hurt(&own);
    hurt(&there);
    checks(&drives);
    let shown = desk.workspace(&drives).saved_password(&id);
    assert!(matches!(shown, Err(WorkError::NeedsPassword)));
    let (_, back) = desk.back();
    assert_eq!((back.files, back.passwords), (1, 0));
    assert_eq!(back.damaged_pieces, [format!("passwords/{id}")]);
    // One that can't even be read doesn't end it either.
    let sealed = fs::read(&there).unwrap();
    fs::remove_file(&there).unwrap();
    fs::create_dir(&there).unwrap();
    let (_, back) = desk.back();
    assert_eq!((back.files, back.passwords), (1, 0));
    assert_eq!(back.damaged_pieces, [format!("passwords/{id}")]);
    fs::remove_dir(&there).unwrap();
    fs::write(&there, sealed).unwrap();
    desk.workspace(&drives).remove_password(&id).unwrap();
    desk.workspace(&drives).tidy_place(&place).unwrap();
    assert!(desk.passwords().is_empty() && !own.exists());

    // A copy of the drive from before that doesn't bring it back.
    assert!(!there.parent().unwrap().exists());
    fs::create_dir(there.parent().unwrap()).unwrap();
    fs::write(&there, &whole).unwrap();
    checks(&drives);
    assert!(!own.exists() && !desk.saved(&drives, &id).has_password);
    assert_eq!(desk.shown(&drives, &id), None);
}

/// The drive is full when everything but the password is on it.
#[test]
fn no_room_for_the_last_bit() {
    let (desk, drives) = (Desk::new(), Drives::new());
    let place = desk.place(&drives);
    let id = desk.unlocked(&drives, true);
    let full = drives.at_each(|step, path| {
        let is_it = step == Step::Write && path.to_string_lossy().contains("passwords");
        match is_it {
            true => Err(io::ErrorKind::StorageFull.into()),
            false => Ok(()),
        }
    });
    let rest = desk.save(&full, &id, &place);
    assert!(
        matches!(rest, Some(Rest::Waiting(Wait::PlaceFull { .. }))),
        "{rest:?}"
    );
    assert_eq!(desk.save(&drives, &id, &place), None);
    desk.assert_saved(&drives, &id, &place);
    assert_eq!(desk.shown(&drives, &id).as_deref(), Some(PASSWORD));
}

/// When the last bundle is erased, nothing of ours stays on a drive that isn't
/// used any more, and it can be picked again.
#[test]
fn nothing_keeps_the_folder() {
    let (desk, drives) = (Desk::new(), Drives::new());
    let place = desk.place(&drives);
    let id = desk.unlocked(&drives, true);
    assert_eq!(desk.save(&drives, &id, &place), None);
    let journal = desk.journal.folder.path().to_path_buf();
    desk.workspace(&drives).note_pieces(&id).unwrap();
    fs::rename(journal.join("bundles").join(&id), journal.join("trash")).unwrap();
    desk.check(&drives, &place);
    assert_eq!(desk.passwords().len(), 1);
    fs::create_dir_all(journal.join("bundles/erased")).unwrap();
    fs::write(journal.join("bundles/erased").join(&id), "").unwrap();
    assert_eq!(desk.to_go(&drives), [id.as_str()]);
    desk.workspace(&drives).tidy_place(&place).unwrap();
    assert!(desk.passwords().is_empty() && desk.pieces().is_empty());

    let other = tempfile::tempdir_in(desk.drive.path().parent().unwrap()).unwrap();
    for folder in [other.path(), desk.drive.path()] {
        let workspace = desk.workspace(&drives);
        let chosen = workspace.choose_place(folder, DriveKind::External, None, 1, None, false);
        chosen.unwrap();
        let unused = [other.path(), desk.drive.path()];
        let unused = unused.into_iter().find(|unused| *unused != folder).unwrap();
        assert!(tree(unused).is_empty(), "{:?}", tree(unused).keys());
    }
}

/// What somebody else put there stays, and nothing of ours does.
#[test]
fn a_file_that_isnt_ours() {
    let (desk, drives) = (Desk::new(), Drives::new());
    desk.place(&drives);
    let folder = desk.drive.path().join("solstone-archive/passwords");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("notes.txt"), "theirs").unwrap();
    let other = tempfile::tempdir_in(desk.drive.path().parent().unwrap()).unwrap();
    let workspace = desk.workspace(&drives);
    let chosen = workspace.choose_place(other.path(), DriveKind::External, None, 1, None, false);
    chosen.unwrap();
    let left = tree(desk.drive.path());
    let left: Vec<_> = left.into_keys().collect();
    let ours = PathBuf::from("solstone-archive");
    let passwords = ours.join("passwords");
    let notes = passwords.join("notes.txt");
    assert_eq!(left, [ours, passwords, notes]);
}

/// A name can be in a zip twice, and only one of the two locked.
#[test]
fn the_one_that_isnt_locked() {
    let (desk, drives) = (Desk::new(), Drives::new());
    let place = desk.place(&drives);
    let plain = SimpleFileOptions::default();
    let locked = plain.with_deprecated_encryption(PASSWORD.as_bytes());
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, options) in [("a.txt", locked.unwrap()), ("b.txt", plain)] {
        zip.start_file(name, options).unwrap();
        zip.write_all(b"the same").unwrap();
    }
    let mut zip = zip.finish().unwrap().into_inner();
    for at in 0..zip.len() {
        if zip[at..].starts_with(b"b.txt") {
            zip[at] = b'a';
        }
    }
    desk.put("a.zip", zip);
    let path = desk.source.path().join("a.zip");
    let id = desk
        .workspace(&drives)
        .add(&[path], None, false)
        .unwrap()
        .id;
    let sealed = desk.sealed(&drives, &id);
    desk.workspace(&drives).unlock(&id, false, &sealed).unwrap();
    assert_eq!(
        desk.workspace(&drives).resume(&id).unwrap().rest,
        Rest::Listed
    );
    assert_eq!(desk.save(&drives, &id, &place), None);
    let workspace = desk.workspace(&drives);
    let all = contents(&workspace, &id).into_iter();
    let both: Vec<_> = all.filter(|entry| entry.path.ends_with("a.txt")).collect();
    assert_eq!(both.len(), 2);
    for entry in both {
        let taken = take(&workspace, &id, entry.id);
        match entry.behind_password {
            true => assert_eq!(taken.unwrap_err(), "needs_password"),
            false => assert_eq!(taken.unwrap(), b"the same"),
        }
    }
}

/// While the password is there, a file comes out like any other. After that,
/// nobody can open it, and the zip itself is still as it was.
#[test]
fn one_file_out_of_it() {
    for save in [false, true] {
        let (desk, drives) = (Desk::new(), Drives::new());
        let place = desk.place(&drives);
        let id = desk.unlocked(&drives, save);
        let inside = number(&desk, &drives, &id, "a.txt");
        let itself = number(&desk, &drives, &id, "a.zip");
        let before = take(&desk.workspace(&drives), &id, inside).unwrap();
        assert!(!before.is_empty());
        assert_eq!(desk.save(&drives, &id, &place), None);
        let after = take(&desk.workspace(&drives), &id, inside);
        match save {
            true => assert_eq!(after.unwrap(), before),
            false => assert_eq!(after.unwrap_err(), "needs_password"),
        }
        let zip = take(&desk.workspace(&drives), &id, itself).unwrap();
        assert!(zip == read_fixture("passwords/7z-AES256.zip"));
    }
}

/// What was listed stays, and the journal asks again.
#[test]
fn damaged_while_it_is_listed() {
    let (desk, drives) = (Desk::new(), Drives::new());
    let id = desk.locked(&drives);
    let sealed = desk.sealed(&drives, &id);
    let workspace = desk.workspace(&drives);
    workspace.unlock(&id, true, &sealed).unwrap();
    let on_way = desk.journal.folder.path().join("bundles/.workspace");
    fs::write(on_way.join(&id).join("password.age"), "junk").unwrap();
    let rest = workspace.resume(&id).unwrap().rest;
    assert_eq!(rest, Rest::Waiting(Wait::Locked));
    workspace.unlock(&id, true, &sealed).unwrap();
    assert_eq!(workspace.resume(&id).unwrap().rest, Rest::Listed);
    let other = Password::new("another".to_owned().into());
    let late = workspace.is_its_password(&id, &other);
    assert!(matches!(late, Err(WorkError::NotWaiting)));
}

/// Each has its own password, so its owner says what happens, and is asked at
/// once. Until then all of it stays as it was picked.
#[test]
fn picked_with_others() {
    let (desk, drives) = (Desk::new(), Drives::new());
    let pick = desk.pick_of(&[
        ("a.txt", None),
        ("one.zip", Some("passwords/7z-AES256.zip")),
        ("z.zip", Some("plain.zip")),
        ("two.zip", Some("passwords/zip-e.zip")),
    ]);
    let place = desk.place(&drives);
    let workspace = desk.workspace(&drives);
    let id = new_id().unwrap();
    desk.takes_on(&drives, &id, &pick);
    let waits = Rest::Waiting(Wait::LockedWithOthers { at: vec![1, 3] });
    assert_eq!(workspace.show(&id).unwrap().rest, waits);
    workspace.go_on(&id, None).unwrap();
    assert_eq!(workspace.resume(&id).unwrap().rest, waits);
    assert!(matches!(
        workspace.save_to(&id, &place),
        Err(WorkError::NotListed)
    ));
    let all = pick.iter().map(|path| path.canonicalize().unwrap());
    assert_eq!(workspace.show(&id).unwrap().paths, all.collect::<Vec<_>>());
    assert_eq!(workspace.list().unwrap().len(), 1);
}

/// A book is one file to whoever has it, and comes along as it is.
#[test]
fn a_book_that_is_a_locked_zip() {
    let (desk, drives) = (Desk::new(), Drives::new());
    let pick = desk.pick_of(&[("a.txt", None), ("a.cbz", Some("passwords/zip-e.zip"))]);
    for pick in [&pick[..], &pick[1..]] {
        let bundle = desk.workspace(&drives).add(pick, None, false).unwrap();
        assert_eq!(bundle.rest, Rest::Listed);
    }
}

#[test]
fn only_locked_ones() {
    let (desk, drives) = (Desk::new(), Drives::new());
    let pick = desk.pick_of(&[
        ("two.zip", Some("passwords/zip-e.zip")),
        ("one.zip", Some("passwords/7z-AES256.zip")),
    ]);
    let workspace = desk.workspace(&drives);
    let id = workspace.add(&pick, None, false).unwrap().id;
    let waits = Rest::Waiting(Wait::LockedWithOthers { at: vec![0, 1] });
    assert_eq!(workspace.show(&id).unwrap().rest, waits);
    workspace.stop(&id).unwrap();
    assert!(workspace.list().unwrap().is_empty());
}

/// Nobody can tell whether a zip is locked when it can't be read. So nothing of
/// a pick goes on until that can be told, and none of it is torn apart.
#[test]
fn a_zip_that_cant_be_read() {
    let (desk, drives) = (Desk::new(), Drives::new());
    let part = |n: u32| format!("takeout-20261230T010203Z-00{n}.zip");
    let parts = [part(1), part(2), part(3)];
    let pick = desk.pick_of(&[
        (&parts[0], Some("plain.zip")),
        (&parts[1], Some("passwords/zip-e.zip")),
        (&parts[2], Some("plain.zip")),
    ]);
    #[cfg(unix)]
    let can_be_read = |can: bool| {
        let mode = fs::Permissions::from_mode(if can { 0o644 } else { 0o000 });
        fs::set_permissions(&pick[1], mode).unwrap();
    };
    #[cfg(windows)]
    let held = RefCell::default();
    #[cfg(windows)]
    let can_be_read = |can: bool| {
        held.take();
        held.replace((!can).then(|| crate::kit::windows::held(&pick[1])));
    };
    can_be_read(false);
    if fs::read(&pick[1]).is_ok() {
        // Whoever runs this can read everything.
        return;
    }
    let place = desk.place(&drives);
    let workspace = desk.workspace(&drives);
    let names = vec![parts[1].clone()];
    let unread = Rest::Waiting(Wait::UnreadZips { names });
    for pick in [&pick[1..2], &pick[..]] {
        can_be_read(false);
        let id = new_id().unwrap();
        desk.takes_on(&drives, &id, pick);
        if pick.len() == 1 {
            // Another part is missing, and its owner goes on without it.
            let names = vec![parts[0].clone()];
            let missing = Rest::Waiting(Wait::MissingPart { names });
            assert_eq!(workspace.show(&id).unwrap().rest, missing);
            workspace.stop(&id).unwrap();
            let handed = Handed {
                id: id.clone(),
                paths: pick.to_vec(),
                name: Some("mine".to_owned()),
                as_is: true,
                ..Handed::default()
            };
            workspace.take_on(handed).unwrap();
        }
        // However often it's tried, it's neither listed nor saved.
        for _ in 0..2 {
            assert_eq!(workspace.resume(&id).unwrap().rest, unread);
            workspace.go_on(&id, None).unwrap();
        }
        assert!(matches!(
            workspace.save_to(&id, &place),
            Err(WorkError::NotListed)
        ));
        assert_eq!(workspace.list().unwrap().len(), 1);
        assert_eq!(workspace.show(&id).unwrap().paths.len(), pick.len());
        can_be_read(true);
        let locked = match pick.len() {
            1 => Wait::Locked,
            _ => Wait::LockedWithOthers { at: vec![1] },
        };
        let rest = workspace.resume(&id).unwrap().rest;
        assert_eq!(rest, Rest::Waiting(locked));
        workspace.stop(&id).unwrap();
    }
}

/// A part that's added to a pick, which then takes its place, takes nothing
/// away from it.
#[test]
fn a_part_is_added_to_a_locked_one() {
    let (desk, drives) = (Desk::new(), Drives::new());
    let part = |n: u32| format!("takeout-20261230T010203Z-00{n}.zip");
    let (first, second) = (part(1), part(2));
    let pick = desk.pick_of(&[
        (&first, Some("plain.zip")),
        (&second, Some("passwords/zip-e.zip")),
    ]);
    let workspace = desk.workspace(&drives);
    let old = new_id().unwrap();
    desk.takes_on(&drives, &old, &pick[1..]);
    let id = new_id().unwrap();
    let handed = Handed {
        id: id.clone(),
        paths: pick.clone(),
        replaces: Some(old.clone()),
        ..Handed::default()
    };
    workspace.take_on(handed).unwrap();
    workspace.clear(&old).unwrap();
    let waits = Rest::Waiting(Wait::LockedWithOthers { at: vec![1] });
    assert_eq!(workspace.show(&id).unwrap().rest, waits);
}

/// Wherever it's cut off, one of the two recovery keys opens it, and the journal
/// knows which. In the end that's the new one.
#[test]
fn a_new_recovery_key_opens_it_too() {
    everywhere(|at| {
        let (desk, drives) = (Desk::new(), Drives::new());
        let place = desk.place(&drives);
        let id = desk.unlocked(&drives, true);
        assert_eq!(desk.save(&drives, &id, &place), None);
        desk.gets_key(NEW, 1);
        desk.journal.typed_in.set(true);
        let ends = Ends::at(at);
        let acting = drives.at_each(|_, _| ends.step());
        ends.killed(|| desk.renew(&acting, &place).unwrap());

        let opens = |path: PathBuf, key| password_in(&path, key).is_some_and(|is| is == PASSWORD);
        let (old, new) = (
            opens(desk.on_drive(&id), KEY),
            opens(desk.on_drive(&id), NEW),
        );
        assert!(old != new, "{at}");
        if !desk.known(&drives).is_behind() {
            assert!(new, "{at}");
        }
        assert_eq!(desk.shown(&drives, &id).as_deref(), Some(PASSWORD));
        desk.renew(&drives, &place).unwrap();
        assert!(opens(desk.on_drive(&id), NEW), "{at}");
        assert!(opens(desk.in_journal(&id), NEW), "{at}");
        assert_eq!(desk.known(&drives).key, None, "{at}");
        assert_eq!(desk.passwords().len(), 1);
        desk.assert_sealed(at);
        ends.over()
    });
}

/// It has lists and a password for the key before again, and the record says
/// that all of it is done. That's a copy from before the change, or a drive that
/// forgot what it had written last.
#[test]
fn what_was_there_before_the_new_key_comes_back() {
    for is_copy in [true, false] {
        let (desk, drives) = (Desk::new(), Drives::new());
        let place = desk.place(&drives);
        let id = desk.unlocked(&drives, true);
        assert_eq!(desk.save(&drives, &id, &place), None);
        let before = tree(&desk.ours());
        desk.gets_key(NEW, 1);
        desk.journal.typed_in.set(true);
        desk.renew(&drives, &place).unwrap();
        assert_eq!(desk.known(&drives).key, None);
        let now = tree(&desk.ours());
        super::renewed::put_back(&desk.ours(), &before);
        if !is_copy {
            for (path, is) in &now {
                if let Is::File(bytes, ..) = is
                    && !before.contains_key(path)
                {
                    fs::write(desk.ours().join(path), bytes).unwrap();
                }
            }
        }
        let opens = |key| password_in(&desk.on_drive(&id), key).is_some();
        assert!(opens(KEY) && !opens(NEW));

        desk.renew(&drives, &place).unwrap();
        assert!(!opens(KEY) && opens(NEW), "{is_copy}");
        assert_eq!(desk.known(&drives).key, None);
        assert_eq!(
            (desk.files_with(KEY), desk.files_with(NEW)),
            (None, Some(1))
        );
        assert_eq!(desk.shown(&drives, &id).as_deref(), Some(PASSWORD));
    }
}

/// The same copy, and moving it on is cut off wherever it is. Then it's away for
/// the next key. What its owner is told to keep opens all of it.
#[test]
fn a_copy_from_before_is_cut_off_too() {
    everywhere(|at| {
        let (desk, drives) = (Desk::new(), Drives::new());
        let place = desk.place(&drives);
        let id = desk.unlocked(&drives, true);
        assert_eq!(desk.save(&drives, &id, &place), None);
        let before = tree(&desk.ours());
        desk.gets_key(NEW, 1);
        desk.journal.typed_in.set(true);
        desk.renew(&drives, &place).unwrap();
        super::renewed::put_back(&desk.ours(), &before);
        let copy = tree(&desk.ours());
        let ends = Ends::at(at);
        let acting = drives.at_each(|_, _| ends.step());
        ends.killed(|| desk.renew(&acting, &place).unwrap());

        let opens = |key: &str| {
            let password = password_in(&desk.on_drive(&id), key);
            desk.files_with(key) == Some(1) && password.as_deref() == Some(PASSWORD)
        };
        let is_done = !desk.known(&drives).is_behind();
        // Until somebody has written down what's there, nothing there changes.
        let is_new_to_it = is_done && tree(&desk.ours()) == copy;
        assert!(is_new_to_it || !is_done || opens(NEW), "{at}");
        desk.gets_key(THIRD, 2);
        if !is_new_to_it {
            let named = desk.known(&drives).key.unwrap().before;
            let is_named =
                |second: i32| named.contains(&Some(format!("1970-01-01T00:00:0{second}Z")));
            let kept = [(KEY, 1), (NEW, 2)]
                .into_iter()
                .filter(|(_, at)| is_named(*at));
            let kept: Vec<_> = kept.map(|(key, _)| key).collect();
            assert!(
                kept.iter().any(|key| desk.files_with(key) == Some(1)),
                "{at}"
            );
            let password = |key: &&str| password_in(&desk.on_drive(&id), key).is_some();
            assert!(kept.iter().any(password), "{at}: {kept:?}");
        }
        desk.journal.typed_in.set(true);
        desk.renew(&drives, &place).unwrap();
        assert!(desk.known(&drives).key.is_none() && opens(THIRD), "{at}");
        ends.over()
    });
}

/// Nothing else that's saved there waits for it.
#[test]
fn one_that_cant_be_read_is_in_nobodys_way() {
    let (desk, drives) = (Desk::new(), Drives::new());
    let place = desk.place(&drives);
    let id = desk.unlocked(&drives, true);
    assert_eq!(desk.save(&drives, &id, &place), None);
    fs::remove_file(desk.on_drive(&id)).unwrap();
    fs::create_dir(desk.on_drive(&id)).unwrap();
    fs::remove_file(desk.source.path().join("a.zip")).unwrap();
    desk.put("b.txt", "b");
    let other = desk.list(&drives);
    assert_eq!(desk.save(&drives, &other, &place), None);
    assert_eq!(desk.files_with(KEY), Some(2));
}

/// The first change was cut off wherever it was, and the drive was away for the
/// next two. What its owner is told to keep opens all of it, also when a clock
/// was wrong at the time.
#[test]
fn cut_off_and_then_away_for_two_more_keys() {
    for clock in [[1, 2, 3], [3, 1, 2]] {
        everywhere(|at| {
            let (desk, drives) = (Desk::new(), Drives::new());
            let place = desk.place(&drives);
            let id = desk.unlocked(&drives, true);
            assert_eq!(desk.save(&drives, &id, &place), None);
            desk.gets_key(NEW, clock[0]);
            desk.journal.typed_in.set(true);
            let ends = Ends::at(at);
            let acting = drives.at_each(|_, _| ends.step());
            ends.killed(|| desk.renew(&acting, &place).unwrap());

            desk.gets_key(THIRD, clock[1]);
            desk.gets_key(FOURTH, clock[2]);
            let named = desk.known(&drives).key.unwrap().before;
            let keys = [KEY, NEW, THIRD].into_iter().zip(clock);
            let kept = keys.filter(|(_, until)| {
                let until = format!("1970-01-01T00:00:0{until}Z");
                named.contains(&Some(until))
            });
            let kept: Vec<_> = kept.map(|(key, _)| key).collect();
            let opens = |key: &&str| desk.files_with(key) == Some(1);
            assert!(kept.iter().any(opens), "{at}: {kept:?}");
            let sealed = desk.on_drive(&id);
            let opens = |key: &&str| password_in(&sealed, key).as_deref() == Some(PASSWORD);
            assert!(kept.iter().any(opens), "{at}: {kept:?}");

            desk.journal.typed_in.set(true);
            desk.renew(&drives, &place).unwrap();
            assert_eq!(desk.known(&drives).key, None);
            assert_eq!(desk.files_with(FOURTH), Some(1));
            assert!(opens(&FOURTH));
            ends.over()
        });
    }
}

/// The journal's record of the drive is from before the password was saved
/// there, and so is everything else it has of it.
#[test]
fn one_that_only_the_drive_knows_of() {
    let (desk, drives) = (Desk::new(), Drives::new());
    let place = desk.place(&drives);
    let id = desk.unlocked(&drives, true);
    assert_eq!(desk.save(&drives, &id, &place), None);
    let places = desk.journal.folder.path().join("bundles/places");
    let record = places.join(&place).with_extension("json");
    let mut old: serde_json::Value = serde_json::from_slice(&fs::read(&record).unwrap()).unwrap();
    let known = old.as_object_mut().unwrap().remove("passwords").unwrap();
    assert!(known.get(&id).is_some(), "{known}");
    fs::write(&record, old.to_string()).unwrap();
    let other = Password::new("not this one".to_owned().into());
    let sealed = desk.workspace(&drives).seal_password(&other).unwrap();
    let digits = sealed.as_bytes().chunks(2);
    let digits = digits.map(|two| std::str::from_utf8(two).unwrap());
    let own: Vec<_> = digits
        .map(|two| u8::from_str_radix(two, 16).unwrap())
        .collect();
    fs::write(desk.in_journal(&id), &own).unwrap();

    desk.gets_key(NEW, 1);
    desk.journal.typed_in.set(true);
    desk.renew(&drives, &place).unwrap();
    assert_eq!(desk.known(&drives).key, None);
    let sealed = desk.on_drive(&id);
    assert_eq!(password_in(&sealed, NEW).as_deref(), Some(PASSWORD));
    assert_eq!(fs::read(desk.in_journal(&id)).unwrap(), own);
}

/// Until its owner has typed in the new key, whatever else goes on there leaves
/// the lists and the passwords as they are. The journal still gets its own copy
/// back from there.
#[test]
fn nothing_there_is_for_a_key_that_wasnt_typed_in() {
    let (desk, drives) = (Desk::new(), Drives::new());
    let place = desk.place(&drives);
    let id = desk.unlocked(&drives, true);
    assert_eq!(desk.save(&drives, &id, &place), None);
    fs::remove_file(desk.source.path().join("a.zip")).unwrap();
    desk.put("b.txt", "b");
    let gone = desk.list(&drives);
    assert_eq!(desk.save(&drives, &gone, &place), None);
    desk.workspace(&drives).note_pieces(&gone).unwrap();
    let bundles = desk.journal.folder.path().join("bundles");
    fs::remove_dir_all(bundles.join(&gone)).unwrap();
    fs::create_dir_all(bundles.join("erased")).unwrap();
    fs::write(bundles.join("erased").join(&gone), "").unwrap();

    desk.gets_key(NEW, 1);
    fs::write(desk.in_journal(&id), "damaged").unwrap();
    let sealed = || ["keys", "passwords"].map(|folder| tree(&desk.ours().join(folder)));
    let (before, pieces) = (sealed(), desk.pieces().len());
    let workspace = desk.workspace(&drives);
    assert!(desk.check(&drives, &place).done);
    workspace.tidy_place(&place).unwrap();
    assert!(desk.pieces().len() < pieces);
    assert!(assert_all(&workspace, &id) > 0);
    desk.put("c.txt", "c");
    let third = desk.list(&drives);
    let waits = desk.save(&drives, &third, &place);
    assert_eq!(waits, Some(Rest::Paused(Pause::Stopped)));
    desk.renew(&drives, &place).unwrap();
    for (before, now) in before.iter().zip(sealed()) {
        assert!(!before.is_empty());
        same(before, &now);
    }
    assert_eq!(desk.files_with(NEW), None);
    assert!(password_in(&desk.on_drive(&id), NEW).is_none());
    let copies = [desk.in_journal(&id), desk.on_drive(&id)].map(|copy| fs::read(copy).unwrap());
    assert_eq!(copies[0], copies[1]);
}

/// It was typed in before the key changed, and the bundle is saved after that.
#[test]
fn one_from_right_before_the_new_recovery_key() {
    let (desk, drives) = (Desk::new(), Drives::new());
    let place = desk.place(&drives);
    let id = desk.locked(&drives);
    let sealed = desk.sealed(&drives, &id);
    desk.gets_key(NEW, 1);
    let workspace = desk.workspace(&drives);
    workspace.unlock(&id, true, &sealed).unwrap();
    assert_eq!(workspace.resume(&id).unwrap().rest, Rest::Listed);
    desk.journal.typed_in.set(true);
    desk.renew(&drives, &place).unwrap();
    assert_eq!(desk.save(&drives, &id, &place), None);
    for path in [desk.on_drive(&id), desk.in_journal(&id)] {
        assert_eq!(password_in(&path, NEW).as_deref(), Some(PASSWORD));
    }
    assert_eq!(desk.shown(&drives, &id).as_deref(), Some(PASSWORD));
}

/// The journal's own files were put back from before the change, and its
/// settings are the ones of now.
#[test]
fn an_older_one_comes_back_to_the_journal() {
    let (desk, drives) = (Desk::new(), Drives::new());
    let place = desk.place(&drives);
    let id = desk.unlocked(&drives, true);
    assert_eq!(desk.save(&drives, &id, &place), None);
    let bundles = desk.journal.folder.path().join("bundles");
    let before = tree(&bundles);
    desk.gets_key(NEW, 1);
    desk.journal.typed_in.set(true);
    desk.renew(&drives, &place).unwrap();
    for (path, is) in &before {
        if let Is::File(bytes, ..) = is {
            fs::write(bundles.join(path), bytes).unwrap();
        }
    }
    assert!(password_in(&desk.in_journal(&id), KEY).is_some());
    assert!(desk.check(&drives, &place).done);
    desk.renew(&drives, &place).unwrap();
    for path in [desk.on_drive(&id), desk.in_journal(&id)] {
        assert_eq!(password_in(&path, NEW).as_deref(), Some(PASSWORD));
    }
    assert_eq!(desk.known(&drives).key, None);
}

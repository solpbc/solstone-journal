// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Saving a bundle to a drive, and getting it back. The drive is a folder
//! that can be told to go wrong.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, HashSet};
use std::fs::{self, File, FileTimes};
use std::io;
#[cfg(unix)]
use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::{Duration, SystemTime};

use solstone_core_backup::{EarlierSecret, bundle_secret};
use solstone_core_bundles::{
    Disks, DriveKind, Found, NotBound, Pause, Problem, RecoverError, Recovered, Recovery, Rest,
    Room, Saved, Step, Wait, Why, WorkError, Workspace, recover,
};
use tempfile::TempDir;

#[cfg(windows)]
use crate::kit::windows::{MetadataExt, PermissionsExt, symlink};
use crate::kit::{pull_out, read_fixture, to_date};

mod called;
mod ending;
mod erased;
#[cfg(feature = "full-tests")]
mod joined;
#[cfg(feature = "full-tests")]
mod killed;
mod knowing;
mod lost;
mod out;
#[cfg(feature = "full-tests")]
mod passwords;
mod rare;
mod renewed;
mod stubborn;
mod taking;

const KEY: &str = "0123456789ABCDEFGHJKMNPQRSTVWXYZ0123456789ABCDEFGHJKMNPQRSTVWXYZ";
const KIB: usize = 1024;

struct Journal {
    folder: TempDir,
    spare: Cell<i64>,
    key: RefCell<Option<String>>,
    earlier: RefCell<Vec<EarlierSecret>>,
    typed_in: Cell<bool>,
    bound: Cell<bool>,
}

impl Room for Journal {
    fn spare(&self) -> io::Result<i64> {
        // What's coming in takes some of it, until it's in or given up.
        let coming = tree(&self.folder.path().join("bundles/.workspace/join"));
        let taken = coming.values().map(|is| match is {
            Is::File(bytes, ..) => bytes.len() as i64,
            _ => 0,
        });
        Ok(self.spare.get() - taken.sum::<i64>())
    }
}

impl Recovery for Journal {
    fn key(&self) -> io::Result<Option<String>> {
        Ok(self.key.borrow().clone())
    }

    fn earlier(&self) -> io::Result<Vec<EarlierSecret>> {
        Ok(self.earlier.borrow().clone())
    }

    fn typed_at(&self) -> io::Result<Option<i64>> {
        let now = jiff::Timestamp::now().as_second();
        Ok(self.typed_in.get().then_some(now))
    }

    fn bind(&self) -> Result<String, NotBound> {
        if !self.typed_in.get() {
            return Err(NotBound::NotConfirmed);
        }
        self.bound.set(true);
        self.key.borrow().clone().ok_or(NotBound::NotConfirmed)
    }
}

struct Drives {
    share: Cell<Option<bool>>,
    free: Cell<u64>,
    volumes: RefCell<Vec<PathBuf>>,
    /// What every volume calls itself.
    called: RefCell<Option<String>>,
    /// The longest file that one takes, when it's known.
    longest: Cell<Option<u64>>,
}

impl Disks for Drives {
    fn share(&self, _: &Path, _: &Path) -> Option<bool> {
        self.share.get()
    }

    fn free(&self, _: &Path) -> io::Result<u64> {
        Ok(self.free.get())
    }

    fn volumes(&self) -> Vec<PathBuf> {
        self.volumes.borrow().clone()
    }

    fn volume(&self, path: &Path) -> Option<String> {
        // What isn't there isn't on any.
        path.exists().then(|| self.called.borrow().clone())?
    }

    fn longest(&self, _: &Path) -> Option<u64> {
        self.longest.get()
    }
}

/// The same drives, with something that happens at each step.
struct Acting<'a, F>(&'a Drives, F, Option<&'a dyn Fn()>);

impl<F: Fn(Step, &Path) -> io::Result<()>> Disks for Acting<'_, F> {
    fn share(&self, one: &Path, other: &Path) -> Option<bool> {
        self.0.share(one, other)
    }

    fn free(&self, folder: &Path) -> io::Result<u64> {
        self.0.free(folder)
    }

    fn volumes(&self) -> Vec<PathBuf> {
        self.0.volumes()
    }

    fn volume(&self, path: &Path) -> Option<String> {
        self.0.volume(path)
    }

    fn longest(&self, folder: &Path) -> Option<u64> {
        self.0.longest(folder)
    }

    fn settle(&self) {
        self.2.iter().for_each(|settle| settle());
    }

    fn step(&self, step: Step, path: &Path) -> io::Result<()> {
        self.1(step, path)
    }
}

impl<'a, F> Acting<'a, F> {
    /// What happens while it waits for the system to notice something.
    fn settling(self, settle: &'a dyn Fn()) -> Self {
        Self(self.0, self.1, Some(settle))
    }
}

impl Drives {
    fn new() -> Self {
        Self {
            share: Cell::new(Some(false)),
            free: Cell::new(1 << 40),
            volumes: RefCell::default(),
            called: RefCell::new(Some("one".to_owned())),
            longest: Cell::default(),
        }
    }

    fn at_each<F: Fn(Step, &Path) -> io::Result<()>>(&self, act: F) -> Acting<'_, F> {
        Acting(self, act, None)
    }
}

/// A journal, a drive, and something to save.
struct Desk {
    journal: Journal,
    drive: TempDir,
    source: TempDir,
}

impl Desk {
    fn new() -> Self {
        solstone_core_bundles::lock_lists_cheaply();
        // A Mac's own folder for them is behind a link, and a place's path isn't.
        let within = std::env::temp_dir().canonicalize().unwrap();
        let folder = || tempfile::tempdir_in(&within).unwrap();
        Self {
            journal: Journal {
                folder: folder(),
                spare: Cell::new(1 << 40),
                key: RefCell::new(Some(KEY.to_owned())),
                earlier: RefCell::default(),
                typed_in: Cell::new(true),
                bound: Cell::new(false),
            },
            drive: folder(),
            source: folder(),
        }
    }

    /// Small pieces, so that there are many.
    fn workspace<'a>(&'a self, drives: &'a dyn Disks) -> Workspace<'a> {
        self.stopping(drives, Arc::default())
    }

    fn stopping<'a>(&'a self, drives: &'a dyn Disks, stop: Arc<AtomicBool>) -> Workspace<'a> {
        Workspace::new(self.journal.folder.path(), &self.journal, stop)
            .with_places(drives, &self.journal)
            .in_pieces_of(128 * KIB as u64, 16 * KIB as u64, 20)
    }

    fn put(&self, path: &str, contents: impl AsRef<[u8]>) {
        let path = self.source.path().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, contents).unwrap();
    }

    fn place(&self, drives: &dyn Disks) -> String {
        let place = self
            .workspace(drives)
            .add_place(self.drive.path(), DriveKind::External);
        place.unwrap().id
    }

    fn list(&self, drives: &dyn Disks) -> String {
        let source = [self.source.path().to_path_buf()];
        let bundle = self.workspace(drives).add(&source, None, false).unwrap();
        assert_eq!(bundle.rest, Rest::Listed);
        bundle.id
    }

    fn save(&self, drives: &dyn Disks, id: &str, place: &str) -> Option<Rest> {
        self.workspace(drives).save_to(id, place).unwrap();
        self.rests(drives, id)
    }

    fn save_without(&self, drives: &dyn Disks, id: &str, place: &str, yes: &str) -> Option<Rest> {
        let workspace = self.workspace(drives);
        workspace.save_without(id, place, yes).unwrap();
        self.rests(drives, id)
    }

    /// The owner goes on without what they were just shown.
    fn yes(&self, drives: &dyn Disks, id: &str) -> String {
        let saving = self.workspace(drives).show(id).unwrap().saving.unwrap();
        saving.left.unwrap().id.unwrap()
    }

    /// How many files a save is waiting for, and which.
    fn left(&self, drives: &dyn Disks, id: &str) -> (u64, Vec<(String, Option<Problem>)>) {
        let workspace = self.workspace(drives);
        let saving = workspace.show(id).unwrap().saving.unwrap();
        let names = workspace.left(id, 0, 1000).unwrap();
        let names = names.into_iter().map(|named| (named.path, named.why));
        (saving.left.map_or(0, |left| left.count), names.collect())
    }

    /// None once it's saved.
    fn rests(&self, drives: &dyn Disks, id: &str) -> Option<Rest> {
        match self.workspace(drives).show(id) {
            Ok(bundle) => Some(bundle.saving.unwrap().rest),
            Err(WorkError::NoSuchBundle) => None,
            Err(error) => panic!("{error}"),
        }
    }

    fn saved(&self, drives: &dyn Disks, id: &str) -> Saved {
        let saved = self.workspace(drives).saved_bundles().unwrap().saved;
        saved.into_iter().find(|bundle| bundle.id == id).unwrap()
    }

    /// Everything on the drive, unpacked with nothing but the drive.
    fn back(&self) -> (TempDir, Recovered) {
        self.back_with(KEY).unwrap()
    }

    /// The same with any recovery key.
    fn back_with(&self, key: &str) -> Result<(TempDir, Recovered), RecoverError> {
        let out = tempfile::tempdir().unwrap();
        let back = recover(self.drive.path(), out.path(), key, &AtomicBool::new(false));
        Ok((out, back?))
    }

    fn pieces(&self) -> Vec<PathBuf> {
        let root = self.drive.path().join("solstone-archive/pieces");
        let mut pieces: Vec<_> = tree(&root)
            .into_iter()
            .filter(|(_, is)| matches!(is, Is::File(..)))
            .map(|(path, _)| root.join(path))
            .collect();
        pieces.sort();
        pieces
    }

    /// Every piece the journal says there is, and no other. Everything is in
    /// them once.
    fn assert_tidy(&self, id: &str) {
        let batch = self
            .journal
            .folder
            .path()
            .join("bundles")
            .join(id)
            .join("batches/1");
        let (mut names, mut once) = (Vec::new(), HashSet::new());
        let pieces = fs::read_to_string(batch.join("pieces")).unwrap();
        for line in pieces.lines() {
            let piece: serde_json::Value = serde_json::from_str(line).unwrap();
            names.push(piece["name"].as_str().unwrap().to_owned());
            for held in piece["holds"].as_array().unwrap() {
                let start = held["part"]["start"].as_u64();
                assert!(once.insert((held["path"].to_string(), start)), "{held}");
            }
        }
        let record = fs::read_to_string(batch.join("batch.json")).unwrap();
        let record: serde_json::Value = serde_json::from_str(&record).unwrap();
        for piece in record["lists"].as_array().unwrap() {
            names.push(piece["name"].as_str().unwrap().to_owned());
        }
        names.sort();
        let there: Vec<_> = self
            .pieces()
            .iter()
            .map(|path| path.file_stem().unwrap().to_str().unwrap().to_owned())
            .collect();
        let mut there = there;
        there.sort();
        assert_eq!(there, names);
    }

    fn check(&self, drives: &dyn Disks, place: &str) -> solstone_core_bundles::Checked {
        self.workspace(drives).check_place(place).unwrap()
    }

    /// It's saved, whole, and what comes back from it is what's in the source.
    fn assert_saved(&self, drives: &dyn Disks, id: &str, place: &str) {
        assert_eq!(self.saved(drives, id).places, [place]);
        self.assert_tidy(id);
        let checked = self.check(drives, place);
        assert!(checked.done && checked.bad.is_empty() && checked.no_key.is_empty());
        assert_eq!(checked.unknown, 0);
        let (out, back) = self.back();
        assert_eq!((back.missing, back.not_written), (0, 0));
        assert!(back.damaged_pieces.is_empty() && back.unlisted.is_empty());
        assert!(!out.path().join(id).join("parts").exists());
        same(
            &tree(self.source.path()),
            &tree(&out.path().join(id).join("files")),
        );
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Is {
    File(Vec<u8>, u32, SystemTime),
    Folder(u32, SystemTime),
    Link(PathBuf),
}

fn tree(root: &Path) -> BTreeMap<PathBuf, Is> {
    let (mut all, mut open) = (BTreeMap::new(), vec![root.to_path_buf()]);
    while let Some(folder) = open.pop() {
        for entry in fs::read_dir(&folder).into_iter().flatten() {
            let path = entry.unwrap().path();
            let metadata = fs::symlink_metadata(&path).unwrap();
            let (mode, at) = (metadata.mode() & 0o777, metadata.modified().unwrap());
            let is = if metadata.is_symlink() {
                Is::Link(fs::read_link(&path).unwrap())
            } else if metadata.is_dir() {
                open.push(path.clone());
                Is::Folder(mode | 0o700, at)
            } else {
                Is::File(fs::read(&path).unwrap_or_default(), mode, at)
            };
            all.insert(path.strip_prefix(root).unwrap().to_path_buf(), is);
        }
    }
    all
}

fn same(one: &BTreeMap<PathBuf, Is>, other: &BTreeMap<PathBuf, Is>) {
    let names = |tree: &BTreeMap<PathBuf, Is>| tree.keys().cloned().collect::<Vec<_>>();
    assert_eq!(names(one), names(other));
    for (path, is) in one {
        assert!(*is == other[path], "{path:?}");
    }
}

/// Nothing in it repeats, so that a part in the wrong place shows.
fn noise(seed: u64, length: usize) -> Vec<u8> {
    let mut x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    let next = || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        (x >> 32) as u8
    };
    std::iter::repeat_with(next).take(length).collect()
}

fn dated(path: &Path, seconds: i64, nanos: u32) {
    let from = Duration::from_secs(seconds.unsigned_abs());
    let at = match seconds < 0 {
        true => SystemTime::UNIX_EPOCH - from,
        false => SystemTime::UNIX_EPOCH + from,
    };
    let times = FileTimes::new().set_modified(at + Duration::from_nanos(nanos.into()));
    to_date(path).set_times(times).unwrap();
}

/// One of everything.
fn a_bit_of_everything(desk: &Desk) {
    desk.put("letters/Dear Ada.txt", "Dear Ada");
    desk.put("letters/été/日本 😀.txt", "names");
    desk.put(
        &format!("{}/{}.txt", "d".repeat(120), "n".repeat(200)),
        "long",
    );
    if cfg!(not(windows)) {
        desk.put("line\nbreak/tab\there", "odd");
    }
    desk.put("-rf", "a name like an option");
    desk.put("empty.txt", "");
    desk.put("just alone.bin", noise(1, 16 * KIB + 1));
    desk.put("a piece.bin", noise(2, 100 * KIB));
    desk.put("film.mov", noise(3, 700 * KIB));
    desk.put("another film.mov", noise(4, 300 * KIB + 7));
    for n in 0..70 {
        desk.put(&format!("many/{n:03}.jpg"), noise(100 + n, 3 * KIB));
    }
    let root = desk.source.path();
    fs::create_dir_all(root.join("nothing/in here")).unwrap();
    if cfg!(not(windows)) {
        symlink("letters/Dear Ada.txt", root.join("shortcut")).unwrap();
        symlink("../nowhere/../at all", root.join("many/broken")).unwrap();
        symlink("x".repeat(180), root.join("long link")).unwrap();
    }
    fs::set_permissions(root.join("-rf"), fs::Permissions::from_mode(0o444)).unwrap();
    fs::set_permissions(root.join("film.mov"), fs::Permissions::from_mode(0o755)).unwrap();
    dated(
        &root.join("letters/Dear Ada.txt"),
        1_000_000_000,
        123_456_789,
    );
    dated(&root.join("empty.txt"), -86_400 * 365, 0);
    dated(&root.join("film.mov"), 1_234_567_890, 5);
    dated(&root.join("letters/été"), 1_111_111_111, 0);
    dated(&root.join("letters"), 1_222_222_222, 0);
}

#[test]
fn everything_comes_back() {
    let (desk, drives) = (Desk::new(), Drives::new());
    a_bit_of_everything(&desk);
    let place = desk.place(&drives);
    assert!(desk.journal.bound.get());
    let id = desk.list(&drives);
    assert_eq!(desk.save(&drives, &id, &place), None);
    desk.assert_saved(&drives, &id, &place);
    let saved = desk.saved(&drives, &id);
    let files = if cfg!(windows) { 79 } else { 80 };
    assert_eq!((saved.files, saved.changed, saved.not_saved), (files, 0, 0));
    let sizes = tree(desk.source.path()).into_values().map(|is| match is {
        Is::File(contents, ..) => contents.len() as u64,
        _ => 0,
    });
    assert_eq!(saved.bytes, sizes.sum::<u64>());

    // Nothing of it is on the drive, but sealed.
    let drive = tree(desk.drive.path());
    let names: Vec<_> = drive.keys().map(|path| path.to_string_lossy()).collect();
    let plain = |path: &str| path.ends_with("label.json") || path.ends_with("README.txt");
    for (path, is) in &drive {
        // Another user, on another computer, can read it.
        let Is::File(contents, mode, _) = is else {
            assert!(matches!(is, Is::Folder(0o755, _)), "{path:?}");
            continue;
        };
        assert_eq!(*mode, 0o644, "{path:?}");
        let path = path.to_string_lossy();
        assert!(plain(&path) || contents.starts_with(b"age-encryption.org/v1\n"));
        for secret in ["Dear Ada", "film.mov", &id, KEY, "AGE-SECRET-KEY", "age1pq"] {
            let found = contents
                .windows(secret.len())
                .any(|w| w == secret.as_bytes());
            assert!(
                !found || plain(&path) && secret == KEY,
                "{secret} in {path}"
            );
        }
    }
    assert!(names.iter().all(|name| !name.contains(&id)));
    // No key is in the journal's own copy of all this, but sealed.
    for (path, is) in tree(desk.journal.folder.path()) {
        let Is::File(contents, ..) = is else { continue };
        for secret in [KEY, "AGE-SECRET-KEY", "age1pq"] {
            let found = contents.windows(secret.len());
            let found = found.into_iter().any(|w| w == secret.as_bytes());
            assert!(!found, "{secret} in {}", path.display());
        }
    }
    // It isn't saved again, and there's nothing to stop.
    let workspace = desk.workspace(&drives);
    let again = workspace.save_to(&id, &place);
    assert!(matches!(again, Err(WorkError::AlreadySaved)));
}

/// Whole drives have no names, and this is what two of them look like on
/// Windows.
// On Windows these are the drives of whoever runs this.
#[cfg(unix)]
#[test]
fn two_whole_drives() {
    let (desk, drives) = (Desk::new(), Drives::new());
    let at = |path: &str| desk.source.path().join(path);
    for n in 0..30 {
        desk.put(&format!("D:\\/many/{n}.jpg"), noise(n, 5 * KIB));
        desk.put(&format!("E:\\/many/{n}.jpg"), noise(50 + n, 5 * KIB));
    }
    let place = desk.place(&drives);
    desk.put("D:\\/letter.txt", "from one");
    desk.put("E:\\/letter.txt", "from the other");
    let both = [at("D:\\"), at("E:\\")];
    let given = desk.workspace(&drives).add(&both, None, false).unwrap();
    assert_eq!(desk.save(&drives, &given.id, &place), None);
    let saved = desk.saved(&drives, &given.id);
    assert_eq!((saved.files, saved.not_saved), (62, 0));
    let (out, _) = desk.back();
    let read = |path: &str| fs::read(out.path().join(&given.id).join(path)).unwrap();
    assert_eq!(read("files/drive/letter.txt"), b"from one");
    assert_eq!(read("again/1/drive/letter.txt"), b"from the other");
    assert_eq!(read("files/drive/many/7.jpg"), noise(7, 5 * KIB));
    assert_eq!(read("again/1/drive/many/7.jpg"), noise(57, 5 * KIB));
    desk.assert_tidy(&given.id);
}

/// Two bundles on one drive can have the same names, and so can two files of
/// one bundle.
#[test]
fn names_that_come_up_twice() {
    let (desk, drives) = (Desk::new(), Drives::new());
    for (path, contents) in [
        ("one/photo.jpg", "first"),
        ("two/photo.jpg", "second"),
        ("three/PHOTO.JPG", "third"),
        ("one/album/photo.jpg", "inside"),
        ("two/album/photo.jpg", "inside too"),
    ] {
        desk.put(path, contents);
    }
    desk.put("one/film.mov", noise(1, 300 * KIB));
    desk.put("two/film.mov", noise(2, 300 * KIB));
    let place = desk.place(&drives);
    let whole = desk.list(&drives);
    assert_eq!(desk.save(&drives, &whole, &place), None);
    let at = |path: &str| desk.source.path().join(path);
    let paths = [
        at("one/photo.jpg"),
        at("two/photo.jpg"),
        at("three/PHOTO.JPG"),
        at("one/album"),
        at("two/album"),
        at("one/film.mov"),
        at("two/film.mov"),
    ];
    let given = desk.workspace(&drives).add(&paths, None, false).unwrap();
    assert_eq!(desk.save(&drives, &given.id, &place), None);
    let (out, back) = desk.back();
    assert_eq!((back.missing, back.not_written, back.files), (0, 0, 14));
    let read = |path: &str| fs::read(out.path().join(&given.id).join(path)).unwrap();
    assert_eq!(read("files/photo.jpg"), b"first");
    assert_eq!(read("again/1/photo.jpg"), b"second");
    assert_eq!(read("again/2/PHOTO.JPG"), b"third");
    assert_eq!(read("files/album/photo.jpg"), b"inside");
    assert_eq!(read("again/3/album/photo.jpg"), b"inside too");
    assert_eq!(read("files/film.mov"), noise(1, 300 * KIB));
    assert_eq!(read("again/4/film.mov"), noise(2, 300 * KIB));
    let files = out.path().join(&whole).join("files");
    same(&tree(desk.source.path()), &tree(&files));
}

/// What a test throws to end a run where it is, as a crash would.
struct Killed;

fn killed<T>(run: impl FnOnce() -> T) -> Option<T> {
    match catch_unwind(AssertUnwindSafe(run)) {
        Ok(done) => Some(done),
        Err(error) if error.is::<Killed>() => None,
        Err(error) => resume_unwind(error),
    }
}

/// Runs a test for step 1, 2 and so on, until it says that there's no such
/// step any more.
fn everywhere(test: impl Fn(usize) -> bool + Sync) {
    assert!(steps_of(test) > 5);
}

/// The same, and how many there are.
fn steps_of(test: impl Fn(usize) -> bool + Sync) -> usize {
    let (next, last) = (AtomicUsize::new(1), AtomicUsize::new(usize::MAX));
    // Other tests run next to this one.
    let half = std::thread::available_parallelism().map_or(1, |all| all.get() / 2);
    std::thread::scope(|scope| {
        for _ in 0..half.clamp(1, 8) {
            scope.spawn(|| {
                loop {
                    let at = next.fetch_add(1, Ordering::Relaxed);
                    if at > last.load(Ordering::Relaxed) {
                        break;
                    }
                    // Whatever prints a panic by then may only say where.
                    let done = catch_unwind(AssertUnwindSafe(|| test(at)));
                    let goes_on = done.unwrap_or_else(|why| {
                        let text = why.downcast_ref::<String>().map(String::as_str);
                        let text = text.or(why.downcast_ref().copied());
                        eprintln!("step {at}: {}", text.unwrap_or("?"));
                        resume_unwind(why)
                    });
                    if !goes_on {
                        last.fetch_min(at, Ordering::Relaxed);
                    }
                }
            });
        }
    });
    last.into_inner()
}

fn small_bundle(desk: &Desk) {
    desk.put("a.txt", "a");
    desk.put("film.mov", noise(3, 300 * KIB));
    for n in 0..30 {
        desk.put(&format!("many/{n:03}.jpg"), noise(100 + n, 5 * KIB));
    }
    desk.put("z.txt", "z");
}

#[test]
fn killed_at_any_step_it_carries_on() {
    everywhere(|at| {
        let steps = Cell::new(0);
        let (desk, drives) = (Desk::new(), Drives::new());
        small_bundle(&desk);
        let place = desk.place(&drives);
        let id = desk.list(&drives);
        let acting = drives.at_each(|_, _| {
            steps.set(steps.get() + 1);
            if steps.get() == at {
                resume_unwind(Box::new(Killed));
            }
            Ok(())
        });
        let done = killed(|| desk.save(&acting, &id, &place));
        let confirmed = confirmed(&desk, &id);
        if done.is_none() && desk.workspace(&drives).show(&id).is_ok() {
            // It's found as it was, and not as if it were still going on.
            let saving = desk.workspace(&drives).show(&id).unwrap().saving;
            assert!(saving.is_none_or(|saving| !saving.now));
            match desk.workspace(&drives).save_to(&id, &place) {
                Ok(()) => assert_eq!(desk.rests(&drives, &id), None, "at {at}"),
                // The journal had it already.
                Err(WorkError::AlreadySaved) => {}
                Err(error) => panic!("{error} at {at}"),
            }
        }
        desk.assert_saved(&drives, &id, &place);
        // What was fine keeps its name.
        let there = desk.pieces();
        for name in confirmed {
            assert!(there.iter().any(|path| path.ends_with(&name)), "at {at}");
        }
        done.is_none()
    });
}

/// The names of the files' pieces that a save has confirmed.
fn confirmed(desk: &Desk, id: &str) -> Vec<String> {
    let journal = desk.journal.folder.path();
    let log = journal.join("bundles/.workspace").join(id).join("pieces");
    let log = fs::read_to_string(log).unwrap_or_default();
    let lines = log.lines().map(|line| serde_json::from_str(line).unwrap());
    let lines: Vec<serde_json::Value> = lines.collect();
    let sure: Vec<_> = lines.iter().filter_map(|line| line.get("sure")).collect();
    let pieces = lines.iter().filter_map(|line| {
        let piece = line
            .get("piece")
            .filter(|piece| piece.get("list").is_none())?;
        let is_sure = sure.contains(&&piece["name"]);
        is_sure.then(|| Some(format!("{}.age", piece["name"].as_str()?)))?
    });
    pieces.collect()
}

fn workspace_file(desk: &Desk, id: &str, name: &str) -> PathBuf {
    let journal = desk.journal.folder.path();
    journal.join("bundles/.workspace").join(id).join(name)
}

fn batch_file(desk: &Desk, id: &str, name: &str) -> PathBuf {
    let journal = desk.journal.folder.path();
    journal
        .join("bundles")
        .join(id)
        .join("batches/1")
        .join(name)
}

fn json_lines(path: &Path) -> Vec<serde_json::Value> {
    let lines = fs::read_to_string(path).unwrap();
    lines
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

fn line_of(lines: &[serde_json::Value], path: &str) -> serde_json::Value {
    let mut lines = lines.iter().filter(|line| line["path"] == path);
    lines.next().unwrap().clone()
}

/// Whatever else goes wrong, nothing is called saved before all of it is.
#[test]
fn nothing_counts_too_early() {
    let (desk, drives) = (Desk::new(), Drives::new());
    small_bundle(&desk);
    let place = desk.place(&drives);
    let id = desk.list(&drives);
    let (sealed, saved) = (
        workspace_file(&desk, &id, "piece.age"),
        batch_file(&desk, &id, ""),
    );
    let (most, last) = (Cell::new(0), Cell::new(None));
    let acting = drives.at_each(|step, path| {
        let name = path.file_stem().unwrap().to_str().unwrap().to_owned();
        let size = fs::metadata(&sealed).map_or(0, |metadata| metadata.len());
        most.set(size.max(most.get()));
        let log = fs::read_to_string(workspace_file(&desk, &id, "pieces")).unwrap_or_default();
        match step {
            Step::Write if path.starts_with(desk.drive.path().join("solstone-archive/pieces")) => {
                assert!(size > 0 && log.contains(&format!("{{\"piece\":{{\"name\":\"{name}\"")));
            }
            Step::Confirmed => assert!(size > 0),
            _ => {}
        }
        assert_eq!(step == Step::Moved, saved.exists());
        if step == Step::Recorded {
            // All of it can be had from the drive already.
            assert_eq!((desk.back().1.files, desk.back().1.missing), (33, 0));
        }
        let holds = desk.workspace(&drives).places().unwrap()[0].holds;
        assert_eq!(holds, usize::from(step == Step::Moved));
        last.set(Some(step));
        Ok(())
    });
    assert_eq!(desk.save(&acting, &id, &place), None);
    assert_eq!(last.get(), Some(Step::Moved));
    // Never more than one piece at a time.
    assert!((64 * KIB as u64..130 * KIB as u64).contains(&most.get()));
}

/// What a drive can do with a piece it was given.
#[derive(Debug, Clone, Copy)]
enum Bad {
    Flips,
    Shortens,
    Forgets,
    Refuses,
    /// It's pulled out.
    Goes,
    Full,
}

/// What was found in the files is on the drive too, for the ones that are
/// still what was read, and that are there.
#[test]
fn what_was_found_goes_along() {
    let (desk, drives) = (Desk::new(), Drives::new());
    desk.put("kinds.zip", read_fixture("kinds.zip"));
    for name in ["a.txt", "gone.txt", "later.txt", "passwords.txt"] {
        desk.put(name, format!("what {name} says"));
    }
    let place = desk.place(&drives);
    let id = desk.list(&drives);
    let found = json_lines(&workspace_file(&desk, &id, "insides"));
    assert_eq!(found.len(), 4 + 26);
    desk.put("later.txt", "something else");
    fs::remove_file(desk.source.path().join("gone.txt")).unwrap();
    let rest = desk.save(&drives, &id, &place);
    assert_eq!(rest, Some(Rest::Waiting(Wait::CouldNotRead)));
    let yes = desk.yes(&drives, &id);
    assert_eq!(desk.save_without(&drives, &id, &place, &yes), None);

    let contents = json_lines(&batch_file(&desk, &id, "contents"));
    let path = |found: &Found| {
        let entry = contents.iter().find(|entry| entry["id"] == found.id);
        entry.unwrap()["path"].as_str().unwrap().to_owned()
    };
    let insides = fs::read_to_string(batch_file(&desk, &id, "insides")).unwrap();
    let previews = fs::read(batch_file(&desk, &id, "previews")).unwrap();
    let lines = insides.lines().map(serde_json::from_str);
    let found: Vec<Found> = lines.collect::<Result<_, _>>().unwrap();
    assert_eq!(found.len(), 2 + 26);
    let (mut at, mut texts) = (0, 0);
    for found in &found {
        let path = path(found);
        assert!(!["gone.txt", "later.txt"].contains(&path.as_str()));
        texts += u64::from(found.text.is_some());
        if let Some((start, length)) = found.preview {
            assert_eq!(start, at, "{path}");
            at += length;
            let preview = &previews[usize::try_from(start).unwrap()..usize::try_from(at).unwrap()];
            assert!(image::load_from_memory(preview).is_ok(), "{path}");
        }
    }
    assert_eq!(at, previews.len() as u64);
    assert!(!insides.contains("what passwords.txt says"));
    // Photos count for when they were taken, and the one that isn't there
    // doesn't count at all.
    let years = desk.saved(&drives, &id).years.0;
    assert_eq!((years[&2004], years[&2019]), (4, 2));
    assert_eq!(years.values().sum::<u64>(), 3 + 26);
    let nothing = desk.saved(&drives, &id).nothing;
    assert_eq!(
        (nothing.no_text, texts),
        ([(Why::HeldBack, 1)].into(), 1 + 19)
    );
    assert_eq!(nothing.no_preview, [(Why::NoReader, 2)].into());

    let whole = |out: &TempDir, name: &str| {
        let list = out.path().join(&id).join("list/1");
        let mut parts: Vec<_> = tree(&list).into_iter().collect();
        parts.retain(|(path, _)| path.to_str().unwrap().starts_with(name));
        let parts = parts.into_iter().map(|(_, is)| match is {
            Is::File(contents, ..) => contents,
            other => panic!("{other:?}"),
        });
        parts.collect::<Vec<_>>().concat()
    };
    let (out, back) = desk.back();
    assert!(back.unlisted.is_empty() && back.damaged_pieces.is_empty());
    assert!(whole(&out, "insides-") == insides.as_bytes());
    assert!(whole(&out, "previews-") == previews);
    // And so does what the journal keeps about it, but for where the list is.
    let same = |name: &str| fs::read(out.path().join(&id).join("list/1").join(name)).unwrap();
    assert!(same("bundle.json") == fs::read(batch_file(&desk, &id, "../../bundle.json")).unwrap());
    let there: serde_json::Value = serde_json::from_slice(&same("batch.json")).unwrap();
    let kept = fs::read_to_string(batch_file(&desk, &id, "batch.json")).unwrap();
    let mut kept: serde_json::Value = serde_json::from_str(&kept).unwrap();
    let kept = kept.as_object_mut().unwrap();
    assert!(!kept.remove("lists").unwrap().as_array().unwrap().is_empty());
    let saved = kept.remove("saved").unwrap();
    let saved: jiff::Timestamp = saved.as_str().unwrap().parse().unwrap();
    assert_eq!(there.as_object().unwrap(), kept);
    let written = fs::metadata(out.path().join(&id).join("list/1/batch.json")).unwrap();
    let written = jiff::Timestamp::try_from(written.modified().unwrap()).unwrap();
    // Not every disk keeps billionths.
    let apart = written.duration_since(saved).abs();
    assert!(apart < jiff::SignedDuration::from_micros(1), "{apart}");
    // Any part of it that's lost is said.
    let record = fs::read_to_string(batch_file(&desk, &id, "batch.json")).unwrap();
    let record: serde_json::Value = serde_json::from_str(&record).unwrap();
    for list in record["lists"].as_array().unwrap() {
        let name = list["name"].as_str().unwrap();
        let mut pieces = desk.pieces().into_iter();
        let piece = pieces.find(|path| path.file_stem().unwrap() == name);
        let piece = piece.unwrap();
        let sealed = fs::read(&piece).unwrap();
        fs::remove_file(&piece).unwrap();
        assert_eq!(desk.back().1.unlisted, std::slice::from_ref(&id));
        fs::write(&piece, sealed).unwrap();
    }
}

#[test]
fn a_drive_that_goes_wrong() {
    use Bad::{Flips, Forgets, Full, Goes, Refuses, Shortens};
    for bad in [Flips, Shortens, Forgets, Refuses, Goes, Full] {
        for once in [true, false] {
            let (at, away) = (Cell::new(0), tempfile::tempdir().unwrap());
            let away = away.path().join("away");
            let (desk, drives) = (Desk::new(), Drives::new());
            small_bundle(&desk);
            let place = desk.place(&drives);
            let id = desk.list(&drives);
            let ours = desk.drive.path().join("solstone-archive");
            let acting = drives.at_each(|step, path| {
                if step != Step::Written || !path.starts_with(ours.join("pieces")) {
                    return Ok(());
                }
                at.set(at.get() + 1);
                if at.get() < 2 || once && at.get() > 2 {
                    return Ok(());
                }
                let mut contents = fs::read(path)?;
                match bad {
                    Flips => {
                        let middle = contents.len() / 2;
                        contents[middle] ^= 1;
                        fs::write(path, contents)
                    }
                    Shortens => fs::write(path, &contents[..contents.len() - 1]),
                    Forgets => fs::remove_file(path),
                    Refuses => Err(io::Error::other("no")),
                    Goes => fs::rename(&ours, &away),
                    Full => Err(io::ErrorKind::StorageFull.into()),
                }
            });
            let rest = desk.save(&acting, &id, &place);
            let name = format!("{bad:?} {once}");
            match (bad, rest) {
                (Goes, Some(Rest::Waiting(Wait::PlaceGone))) => fs::rename(&away, &ours).unwrap(),
                (Full, Some(Rest::Waiting(Wait::PlaceFull { free_up }))) => assert!(free_up > 0),
                (_, Some(Rest::Waiting(Wait::PlaceFailing))) if !once => {}
                (_, None) if once => {}
                (_, rest) => panic!("{name} {rest:?}"),
            }
            assert_eq!(
                confirmed(&desk, &id).len(),
                usize::from(!once || matches!(bad, Goes | Full)),
                "{name}"
            );
            if desk.rests(&drives, &id).is_some() {
                assert_eq!(desk.save(&drives, &id, &place), None, "{name}");
            }
            desk.assert_saved(&drives, &id, &place);
        }
    }
}

#[test]
fn a_drive_without_room_for_it() {
    let (desk, drives) = (Desk::new(), Drives::new());
    small_bundle(&desk);
    let place = desk.place(&drives);
    let id = desk.list(&drives);
    drives.free.set(100 * KIB as u64);
    let Some(Rest::Waiting(Wait::PlaceFull { free_up })) = desk.save(&drives, &id, &place) else {
        panic!()
    };
    assert!(desk.pieces().is_empty());
    drives.free.set(100 * KIB as u64 + free_up);
    assert_eq!(desk.save(&drives, &id, &place), None);
    // And it was enough.
    let sizes = desk
        .pieces()
        .into_iter()
        .map(|path| fs::metadata(path).unwrap().len());
    let sizes: u64 = sizes.sum();
    assert!(sizes <= 100 * KIB as u64 + free_up, "{sizes} {free_up}");
}

/// The journal's own disk, with everything on the drive already.
#[test]
fn without_room_for_the_lists_it_waits() {
    let (desk, drives) = (Desk::new(), Drives::new());
    small_bundle(&desk);
    let place = desk.place(&drives);
    let id = desk.list(&drives);
    desk.journal.spare.set(10 << 20);
    let rest = desk.save(&drives, &id, &place);
    let Some(Rest::Paused(Pause::NoRoom { free_up })) = rest else {
        panic!("{rest:?}")
    };
    let pieces = desk.pieces();
    assert!(!pieces.is_empty());
    assert!(!workspace_file(&desk, &id, "done").exists());
    desk.journal.spare.set((10 << 20) + free_up as i64 - 1);
    let rest = desk.save(&drives, &id, &place);
    let one = Pause::NoRoom { free_up: 1 };
    assert_eq!(rest, Some(Rest::Paused(one)));
    desk.journal.spare.set((10 << 20) + free_up as i64);
    assert_eq!(desk.save(&drives, &id, &place), None);
    desk.assert_saved(&drives, &id, &place);
    let now = desk.pieces();
    assert!(pieces.iter().all(|piece| now.contains(piece)));
}

#[test]
fn without_room_for_a_piece_it_waits() {
    let (desk, drives) = (Desk::new(), Drives::new());
    small_bundle(&desk);
    let place = desk.place(&drives);
    let id = desk.list(&drives);
    desk.journal.spare.set(100 * KIB as i64);
    let rest = desk.save(&drives, &id, &place);
    assert!(
        matches!(rest, Some(Rest::Paused(Pause::NoRoom { free_up })) if free_up > 0),
        "{rest:?}"
    );
    assert!(desk.pieces().is_empty());
    desk.journal.spare.set(1 << 40);
    assert_eq!(desk.save(&drives, &id, &place), None);
    desk.assert_saved(&drives, &id, &place);
}

/// Whatever went bad since it was confirmed goes from the drive once all that's
/// in it was sealed again.
#[test]
fn a_last_look_finds_what_went_bad() {
    for part in [false, true] {
        let steps = RefCell::new(Vec::new());
        let (desk, drives) = (Desk::new(), Drives::new());
        small_bundle(&desk);
        let place = desk.place(&drives);
        let id = desk.list(&drives);
        let bad = RefCell::new(PathBuf::new());
        let acting = drives.at_each(|step, path| {
            steps.borrow_mut().push((step, path.to_path_buf()));
            let pieces = desk.pieces();
            if step == Step::Confirmed && pieces.len() == 4 && bad.borrow().as_os_str().is_empty() {
                let log = json_lines(&workspace_file(&desk, &id, "pieces"));
                let mut found = log.iter().filter_map(|line| line.get("piece"));
                let found = found.find(|piece| piece["holds"][0].get("part").is_some() == part);
                let name = found.unwrap()["name"].as_str().unwrap().to_owned();
                let path = pieces
                    .iter()
                    .find(|path| path.ends_with(format!("{name}.age")));
                *bad.borrow_mut() = path.unwrap().clone();
                let file = File::options().write(true).open(path.unwrap()).unwrap();
                file.set_len(1000).unwrap();
            }
            Ok(())
        });
        assert_eq!(desk.save(&acting, &id, &place), None);
        desk.assert_saved(&drives, &id, &place);
        assert!(!bad.borrow().exists());
        let steps = steps.borrow();
        let gone = steps
            .iter()
            .position(|(step, path)| *step == Step::Remove && *path == *bad.borrow());
        let named = |(step, _): &&(Step, PathBuf)| *step == Step::Named;
        // Only the list comes after that.
        assert_eq!(steps[gone.unwrap()..].iter().filter(named).count(), 1);
    }
}

/// A film that's still being written to.
#[test]
fn a_split_file_that_changes_is_never_two_halves() {
    for crash in [true, false] {
        for longer in [true, false] {
            let (desk, drives) = (Desk::new(), Drives::new());
            small_bundle(&desk);
            let film = desk.source.path().join("film.mov");
            dated(&film, 1_000_000_000, 0);
            let place = desk.place(&drives);
            let id = desk.list(&drives);
            let now = noise(9, 300 * KIB + usize::from(longer) * 100 * KIB);
            let first = Cell::new(true);
            let acting = drives.at_each(|step, _| {
                let log = fs::read_to_string(workspace_file(&desk, &id, "pieces"));
                let part = log.is_ok_and(|log| log.contains("\"part\""));
                if step == Step::Confirmed && part && first.replace(false) {
                    fs::write(&film, &now).unwrap();
                    dated(&film, 1_100_000_000, 0);
                    if crash {
                        resume_unwind(Box::new(Killed));
                    }
                }
                Ok(())
            });
            let done = killed(|| desk.save(&acting, &id, &place));
            assert_eq!(done, (!crash).then_some(None));
            if crash {
                assert_eq!(desk.save(&drives, &id, &place), None);
            }
            desk.assert_saved(&drives, &id, &place);
            assert_eq!(desk.saved(&drives, &id).changed, 1);
            let line = line_of(&json_lines(&batch_file(&desk, &id, "contents")), "film.mov");
            assert_eq!(line["problem"], "changed");
            assert_eq!(line["size"], now.len());
            // Nothing of the older one is left.
            let pieces = json_lines(&batch_file(&desk, &id, "pieces"));
            let holds = pieces
                .iter()
                .flat_map(|piece| piece["holds"].as_array().unwrap());
            let numbers = holds.filter_map(|held| held["part"]["number"].as_u64());
            assert_eq!(numbers.collect::<HashSet<_>>().len(), 1);
        }
    }
}

#[test]
fn what_cant_be_read_or_changed_is_named() {
    for crash in [true, false] {
        let (desk, drives) = (Desk::new(), Drives::new());
        desk.put(
            "album.zip",
            crate::kit::zip_of(&[("a.txt", b"a"), ("b.txt", b"b")]),
        );
        desk.put("gone.zip", crate::kit::zip_of(&[("c.txt", b"c")]));
        small_bundle(&desk);
        let place = desk.place(&drives);
        let id = desk.list(&drives);
        let root = desk.source.path();
        fs::remove_file(root.join("gone.zip")).unwrap();
        fs::write(root.join("album.zip"), "not a zip any more").unwrap();
        let acting = drives.at_each(|step, _| {
            let log = fs::read_to_string(workspace_file(&desk, &id, "pieces")).unwrap_or_default();
            if crash && step == Step::Confirmed && log.contains("album.zip") {
                resume_unwind(Box::new(Killed));
            }
            Ok(())
        });
        let waits = Some(Rest::Waiting(Wait::CouldNotRead));
        let done = killed(|| desk.save(&acting, &id, &place));
        assert_eq!(done, (!crash).then_some(waits.clone()));
        if crash {
            assert_eq!(desk.save(&drives, &id, &place), waits);
        }
        let gone = ("gone.zip".to_owned(), Some(Problem::CouldNotRead));
        assert_eq!(desk.left(&drives, &id), (1, vec![gone]));
        // It's for its owner to say, and only for the list they know of.
        assert_eq!(desk.save_without(&drives, &id, &place, "1"), waits);
        let yes = desk.yes(&drives, &id);
        assert_eq!(desk.save_without(&drives, &id, &place, &yes), None);
        desk.assert_saved(&drives, &id, &place);
        let saved = desk.saved(&drives, &id);
        assert_eq!((saved.files, saved.changed, saved.not_saved), (34, 1, 1));
        let contents = json_lines(&batch_file(&desk, &id, "contents"));
        let (album, gone) = (
            line_of(&contents, "album.zip"),
            line_of(&contents, "gone.zip"),
        );
        assert_eq!(album["problem"], "changed");
        let sha256 = crate::kit::sha256(b"not a zip any more");
        assert_eq!(album["sha256"], sha256);
        assert_eq!(
            (&gone["not_saved"], &gone["problem"]),
            (&true.into(), &"could_not_read".into())
        );
        // What was in them says nothing any more.
        assert!(contents.iter().all(|line| line["parent"].is_null()));
        assert_eq!(saved.counts.files.values().sum::<u64>(), 35);
    }
}

#[test]
fn nothing_that_can_be_read_is_no_bundle() {
    let (desk, drives) = (Desk::new(), Drives::new());
    desk.put("only.txt", "only");
    let place = desk.place(&drives);
    let id = desk.list(&drives);
    fs::remove_file(desk.source.path().join("only.txt")).unwrap();
    let rest = desk.save(&drives, &id, &place);
    assert_eq!(rest, Some(Rest::Waiting(Wait::NothingSaved)));
    let saving = desk.workspace(&drives).show(&id).unwrap().saving.unwrap();
    assert_eq!(saving.left.unwrap().id, None);
    let rest = desk.save_without(&drives, &id, &place, "");
    assert_eq!(rest, Some(Rest::Waiting(Wait::NothingSaved)));
    assert!(desk.pieces().is_empty());
    // It's back.
    desk.put("only.txt", "only");
    assert_eq!(desk.save(&drives, &id, &place), None);
    assert_eq!(desk.saved(&drives, &id).not_saved, 0);
    desk.assert_saved(&drives, &id, &place);
}

#[test]
fn a_source_that_goes_away() {
    let (desk, drives) = (Desk::new(), Drives::new());
    small_bundle(&desk);
    let place = desk.place(&drives);
    let id = desk.list(&drives);
    let (root, away) = (desk.source.path(), tempfile::tempdir().unwrap());
    let away = away.path().join("away");
    let first = Cell::new(true);
    let acting = drives.at_each(|step, _| {
        if step == Step::Confirmed && first.replace(false) {
            pull_out(root, &away);
        }
        Ok(())
    });
    assert_eq!(
        desk.save(&acting, &id, &place),
        Some(Rest::Waiting(Wait::SourceGone))
    );
    assert_eq!(
        desk.save(&drives, &id, &place),
        Some(Rest::Waiting(Wait::SourceGone))
    );
    assert_eq!(confirmed(&desk, &id).len(), 1);
    let (left, names) = desk.left(&drives, &id);
    assert!(left > 0 && names.iter().all(|(_, why)| why.is_none()));
    fs::rename(&away, root).unwrap();
    assert_eq!(desk.save(&drives, &id, &place), None);
    assert_eq!(desk.saved(&drives, &id).not_saved, 0);
    desk.assert_saved(&drives, &id, &place);
}

struct Two {
    desk: Desk,
    drives: Drives,
    place: String,
    /// Two saved bundles, and the lists of keys from when there was only one.
    ids: [String; 2],
    first_keys: Vec<(PathBuf, Vec<u8>)>,
}

impl Two {
    fn new() -> Self {
        let (desk, drives) = (Desk::new(), Drives::new());
        desk.put("a.txt", "a");
        let place = desk.place(&drives);
        let mut first_keys = Vec::new();
        let ids = ["one", "two"].map(|name| {
            desk.put("name.txt", name);
            let id = desk.list(&drives);
            assert_eq!(desk.save(&drives, &id, &place), None);
            if name == "one" {
                first_keys = desk.keys();
            }
            id
        });
        Self {
            desk,
            drives,
            place,
            ids,
            first_keys,
        }
    }
}

impl Desk {
    fn own_keys(&self) -> PathBuf {
        self.journal.folder.path().join("bundles/keys.age")
    }

    /// Both lists on the drive, then the journal's own.
    fn keys(&self) -> Vec<(PathBuf, Vec<u8>)> {
        let mut keys = Vec::new();
        for entry in fs::read_dir(self.drive.path().join("solstone-archive/keys")).unwrap() {
            keys.push(entry.unwrap().path());
        }
        keys.sort();
        keys.push(self.own_keys());
        let read = |path: PathBuf| fs::read(&path).ok().map(|bytes| (path, bytes));
        keys.into_iter().filter_map(read).collect()
    }
}

#[test]
fn a_key_that_is_anywhere_is_everywhere_again() {
    let torn = |keys: &(PathBuf, Vec<u8>)| fs::write(&keys.0, &keys.1[..100]).unwrap();
    let flipped = |keys: &(PathBuf, Vec<u8>)| {
        let mut bytes = keys.1.clone();
        let middle = bytes.len() / 2;
        bytes[middle] ^= 1;
        fs::write(&keys.0, bytes).unwrap();
    };
    let gone = |keys: &(PathBuf, Vec<u8>)| fs::remove_file(&keys.0).unwrap();
    type Harm<'a> = &'a dyn Fn(&(PathBuf, Vec<u8>));
    let harms: [Harm<'_>; 3] = [&torn, &flipped, &gone];
    // Any two of the three lists, in every way.
    for (n, harm) in harms.into_iter().enumerate() {
        for left in 0..3 {
            let two = Two::new();
            let (desk, drives) = (&two.desk, &two.drives);
            for (at, keys) in desk.keys().iter().enumerate() {
                if at != left && !(at == 2 && n < 2) {
                    harm(keys);
                }
            }
            let checked = desk.check(drives, &two.place);
            assert!(
                checked.no_key.is_empty() && checked.bad.is_empty(),
                "{n} {left}"
            );
            assert_eq!(desk.keys().len(), 3);
            fs::remove_file(desk.own_keys()).unwrap();
            assert_eq!(desk.back().1.files, 4);
        }
    }
}

#[test]
fn an_older_list_of_keys_loses_nothing() {
    // The journal's comes back from a backup.
    let two = Two::new();
    let (desk, drives) = (&two.desk, &two.drives);
    fs::write(desk.own_keys(), &two.first_keys[2].1).unwrap();
    assert!(desk.check(drives, &two.place).no_key.is_empty());
    assert_eq!(fs::read(desk.own_keys()).unwrap(), desk.keys()[0].1);
    // The drive's folder comes back from a copy.
    for (path, _) in desk.keys() {
        if path != desk.own_keys() {
            fs::remove_file(path).unwrap();
        }
    }
    for (path, bytes) in &two.first_keys[..2] {
        fs::write(path, bytes).unwrap();
    }
    desk.put("name.txt", "three");
    let third = desk.list(drives);
    assert_eq!(desk.save(drives, &third, &two.place), None);
    assert_eq!(desk.keys().len(), 3);
    let (out, back) = desk.back();
    assert_eq!((back.files, back.missing), (6, 0));
    for (id, name) in two.ids.iter().chain([&third]).zip(["one", "two", "three"]) {
        let path = out.path().join(id).join("files/name.txt");
        assert_eq!(fs::read(path).unwrap(), name.as_bytes());
    }
}

#[test]
fn a_key_that_is_gone_is_said_by_name() {
    let two = Two::new();
    let (desk, drives) = (&two.desk, &two.drives);
    for (path, _) in desk.keys() {
        fs::remove_file(path).unwrap();
    }
    fs::write(&two.first_keys[0].0, &two.first_keys[0].1).unwrap();
    let checked = desk.check(drives, &two.place);
    assert_eq!(checked.no_key, [two.ids[1].clone()]);
    assert!(checked.bad.is_empty() && checked.done && checked.unknown == 0);
    let shown = desk.workspace(drives).places().unwrap();
    assert_eq!((shown[0].holds, shown[0].lacks), (1, 1));
    assert!(desk.saved(drives, &two.ids[1]).places.is_empty());
}

/// The list is whole and doesn't open: somebody else's recovery key made it,
/// or ours from another time. Nothing of it is touched.
#[test]
fn keys_that_another_recovery_key_opens() {
    let two = Two::new();
    let (desk, drives) = (&two.desk, &two.drives);
    let other = KEY.replace('Z', "Y");
    let before = tree(desk.drive.path());
    *desk.journal.key.borrow_mut() = Some(other.clone());
    let workspace = desk.workspace(drives);
    let checked = workspace.check_place(&two.place);
    assert!(matches!(checked, Err(WorkError::KeysNeedAnotherKey)));
    fs::remove_file(desk.own_keys()).unwrap();
    let checked = workspace.check_place(&two.place);
    assert!(matches!(checked, Err(WorkError::KeysNeedAnotherKey)));
    // A journal that knows nothing of this drive.
    let stranger = Desk::new();
    *stranger.journal.key.borrow_mut() = Some(other);
    let added = stranger
        .workspace(drives)
        .add_place(desk.drive.path(), DriveKind::External);
    assert!(matches!(added, Err(WorkError::NeedsKey)));
    assert!(!stranger.journal.bound.get());
    assert!(
        !stranger
            .journal
            .folder
            .path()
            .join("bundles/places")
            .exists()
    );
    same(&before, &tree(desk.drive.path()));
    // Ours, after everything in the journal is gone. The drive has its keys.
    let fresh = Desk::new();
    let place = fresh
        .workspace(drives)
        .add_place(desk.drive.path(), DriveKind::External);
    // The drive is that journal's now, and says so to the one that had it.
    assert_ne!(place.unwrap().id, two.place);
    let checked = desk.workspace(drives).check_place(&two.place);
    assert!(matches!(checked, Err(WorkError::TakenOver)));
    assert_eq!(desk.back().1.files, 4);
}

/// The same when one list there does open. It only has its own keys in it, so
/// the others stay, whoever they're for.
#[test]
fn keys_that_another_recovery_key_opens_beside_one_that_opens() {
    let two = Two::new();
    let (desk, drives) = (&two.desk, &two.drives);
    let other = KEY.replace('Z', "Y");
    let strange = Desk::with_key(&other);
    strange.place(drives);
    let (list, _) = strange
        .keys()
        .into_iter()
        .find(|(path, _)| *path != strange.own_keys())
        .unwrap();
    let keys = desk.drive.path().join("solstone-archive/keys");
    fs::copy(&list, keys.join(list.file_name().unwrap())).unwrap();
    *desk.journal.key.borrow_mut() = Some(other);
    desk.journal.typed_in.set(true);
    let before = tree(desk.drive.path());
    for is_own_list_there in [true, false] {
        if !is_own_list_there {
            fs::remove_file(desk.own_keys()).unwrap();
        }
        let workspace = desk.workspace(drives);
        for done in [
            workspace.renew_place(&two.place),
            workspace.check_place(&two.place).map(drop),
        ] {
            // The two that don't open are the same, so they aren't damaged. Next
            // to its own list, which doesn't open either, they're from a change
            // that this journal doesn't know.
            let is_right = match done {
                Err(WorkError::NewerKey { .. }) => is_own_list_there,
                Err(WorkError::KeysNeedAnotherKey) => !is_own_list_there,
                _ => false,
            };
            assert!(is_right, "{is_own_list_there} {done:?}");
        }
        same(&before, &tree(desk.drive.path()));
    }
    *desk.journal.key.borrow_mut() = Some(KEY.to_owned());
    assert_eq!(desk.back().1.files, 4);
}

#[test]
fn stray_files_are_left_alone() {
    let (desk, drives) = (Desk::new(), Drives::new());
    let place = desk.place(&drives);
    let ours = desk.drive.path().join("solstone-archive");
    let strays = [
        "keys/notes.txt",
        "keys/00000000000000000000000000000000.age",
        "pieces/ab/abababababababababababababababab.age",
        "pieces/readme.txt",
        "holiday.jpg",
    ];
    for path in strays {
        fs::create_dir_all(ours.join(path).parent().unwrap()).unwrap();
        fs::write(ours.join(path), "not ours").unwrap();
    }
    desk.put("a.txt", "a");
    let id = desk.list(&drives);
    assert_eq!(desk.save(&drives, &id, &place), None);
    let checked = desk.check(&drives, &place);
    assert_eq!((checked.unknown, checked.bad.len()), (1, 0));
    for path in strays {
        assert_eq!(fs::read(ours.join(path)).unwrap(), b"not ours", "{path}");
    }
    assert_eq!(desk.back().1.files, 1);
}

#[test]
fn a_check_finds_every_wrong_piece() {
    let (desk, drives) = (Desk::new(), Drives::new());
    small_bundle(&desk);
    let place = desk.place(&drives);
    let id = desk.list(&drives);
    assert_eq!(desk.save(&drives, &id, &place), None);
    let first = desk.pieces();
    desk.put("other.txt", "another bundle");
    let other = desk.list(&drives);
    assert_eq!(desk.save(&drives, &other, &place), None);
    let own: Vec<_> = first
        .iter()
        .map(|path| (path, fs::read(path).unwrap()))
        .collect();
    let theirs = desk
        .pieces()
        .into_iter()
        .find(|path| !first.contains(path))
        .unwrap();
    let theirs = fs::read(theirs).unwrap();
    let name = |path: &Path| path.file_stem().unwrap().to_str().unwrap().to_owned();
    let (path, contents) = &own[0];
    let mut flipped = contents.clone();
    *flipped.last_mut().unwrap() ^= 1;
    let mut longer = contents.clone();
    longer.push(0);
    let half = contents[..contents.len() / 2].to_vec();
    let harms = [
        flipped,
        longer,
        half,
        Vec::new(),
        b"junk".repeat(9000),
        own[1].1.clone(),
        theirs,
    ];
    for (n, harm) in harms.into_iter().enumerate() {
        fs::write(path, harm).unwrap();
        let checked = desk.check(&drives, &place);
        assert!(checked.done, "{n}");
        assert_eq!(
            checked.bad,
            BTreeMap::from([(id.clone(), vec![name(path)])]),
            "{n}"
        );
        assert!(desk.saved(&drives, &id).places.is_empty());
        assert_eq!(
            desk.saved(&drives, &other).places,
            std::slice::from_ref(&place)
        );
    }
    fs::remove_file(path).unwrap();
    assert_eq!(desk.check(&drives, &place).bad[&id], [name(path)]);
    fs::write(path, contents).unwrap();
    assert!(desk.check(&drives, &place).bad.is_empty());
    assert_eq!(desk.saved(&drives, &id).places, [place]);
}

/// Everything that isn't hurt comes back, and what doesn't is said.
#[test]
fn a_badly_hurt_drive_gives_back_the_rest() {
    let (desk, drives) = (Desk::new(), Drives::new());
    small_bundle(&desk);
    let place = desk.place(&drives);
    let id = desk.list(&drives);
    assert_eq!(desk.save(&drives, &id, &place), None);
    let ours = desk.drive.path().join("solstone-archive");
    fs::remove_file(ours.join("label.json")).unwrap();
    fs::write(&desk.keys()[0].0, "junk").unwrap();
    let pieces = json_lines(&batch_file(&desk, &id, "pieces"));
    let harmed = pieces
        .iter()
        .find(|piece| piece["holds"][0]["path"] == "files/many/000.jpg");
    let harmed = harmed.unwrap_or(&pieces[0]);
    let path = |piece: &serde_json::Value| {
        let name = piece["name"].as_str().unwrap();
        ours.join("pieces")
            .join(&name[..2])
            .join(format!("{name}.age"))
    };
    fs::write(path(harmed), "junk").unwrap();
    let lost = harmed["holds"].as_array().unwrap().len();
    let (_, back) = desk.back();
    assert_eq!(
        (back.files as usize, back.missing as usize),
        (33 - lost, lost)
    );
    assert_eq!(back.missing_names.len(), lost);
    assert_eq!(back.damaged_pieces, [harmed["name"].as_str().unwrap()]);
    // Without its list, too.
    let record = fs::read_to_string(batch_file(&desk, &id, "batch.json")).unwrap();
    let record: serde_json::Value = serde_json::from_str(&record).unwrap();
    for piece in record["lists"].as_array().unwrap() {
        fs::write(path(piece), "junk").unwrap();
    }
    let (_, back) = desk.back();
    assert_eq!((back.files as usize, back.missing), (33 - lost, 0));
    assert_eq!(back.unlisted, [id]);
}

#[test]
fn stopped_half_way_nothing_is_left() {
    for away in [false, true] {
        everywhere(|at| {
            let steps = Cell::new(0);
            let (desk, drives) = (Desk::new(), Drives::new());
            desk.put("a.txt", "a");
            desk.put("b.bin", noise(1, 20 * KIB));
            desk.put("c.txt", "c");
            let place = desk.place(&drives);
            let id = desk.list(&drives);
            let acting = drives.at_each(|_, _| {
                steps.set(steps.get() + 1);
                if steps.get() == at {
                    resume_unwind(Box::new(Killed));
                }
                Ok(())
            });
            let done = killed(|| desk.save(&acting, &id, &place)).is_some();
            let finished = desk.workspace(&drives).saved_bundles().unwrap().saved.len() == 1;
            let ours = desk.drive.path().join("solstone-archive");
            let elsewhere = desk.drive.path().join("elsewhere");
            if away {
                fs::rename(&ours, &elsewhere).unwrap();
            }
            let stopped = desk.workspace(&drives).stop(&id);
            if finished {
                // Too late, and nothing of it goes.
                let late = matches!(
                    stopped,
                    Err(WorkError::AlreadySaved | WorkError::NoSuchBundle)
                );
                assert!(late, "{at} {stopped:?}");
            } else {
                stopped.unwrap();
            }
            if away {
                fs::rename(&elsewhere, &ours).unwrap();
            }
            let checked = desk.check(&drives, &place);
            assert!(
                checked.done && checked.bad.is_empty() && checked.unknown == 0,
                "{at}"
            );
            if finished {
                desk.assert_saved(&drives, &id, &place);
            } else {
                assert!(desk.pieces().is_empty(), "{at} {away}");
                let left = |path: &Path| path.extension().is_some_and(|end| end == "part");
                assert!(
                    !tree(&ours.join("pieces")).keys().any(|path| left(path)),
                    "{at}"
                );
                assert!(desk.workspace(&drives).list().unwrap().is_empty());
            }
            !done
        });
    }
}

/// `stop` itself can be cut off anywhere.
#[test]
fn a_stop_that_is_cut_off_is_finished_later() {
    everywhere(|at| {
        let (steps, confirmed) = (Cell::new(0), Cell::new(0));
        let (desk, drives) = (Desk::new(), Drives::new());
        for n in 0..4 {
            desk.put(&format!("{n}.bin"), noise(n, 20 * KIB));
        }
        let place = desk.place(&drives);
        let id = desk.list(&drives);
        let acting = drives.at_each(|step, _| {
            confirmed.set(confirmed.get() + usize::from(step == Step::Confirmed));
            match confirmed.get() == 4 {
                true => resume_unwind(Box::new(Killed)),
                false => Ok(()),
            }
        });
        assert!(killed(|| desk.save(&acting, &id, &place)).is_none());
        let acting = drives.at_each(|_, _| {
            steps.set(steps.get() + 1);
            if steps.get() == at {
                resume_unwind(Box::new(Killed));
            }
            Ok(())
        });
        let done = killed(|| desk.workspace(&acting).stop(&id).unwrap());
        assert!(desk.check(&drives, &place).done);
        assert!(desk.pieces().is_empty(), "{at}");
        assert!(desk.workspace(&drives).list().unwrap().is_empty());
        done.is_none() || at < 11
    });
}

#[test]
fn a_check_carries_on_where_it_was() {
    let (desk, drives) = (Desk::new(), Drives::new());
    small_bundle(&desk);
    let place = desk.place(&drives);
    let id = desk.list(&drives);
    assert_eq!(desk.save(&drives, &id, &place), None);
    let stop = Arc::new(AtomicBool::new(true));
    let checked = desk.stopping(&drives, stop).check_place(&place).unwrap();
    assert!(!checked.done && checked.bad.is_empty());
    assert_eq!(
        desk.saved(&drives, &id).places,
        std::slice::from_ref(&place)
    );
    assert!(desk.check(&drives, &place).done);

    // Pulled out in the middle of it: nothing is called bad for that.
    let ours = desk.drive.path().join("solstone-archive");
    let away = desk.drive.path().join("away");
    let reads = Cell::new(0);
    let acting = drives.at_each(|step, _| {
        reads.set(reads.get() + usize::from(step == Step::Read));
        if step == Step::Read && reads.get() == 3 {
            pull_out(&ours, &away);
        }
        Ok(())
    });
    let checked = desk.workspace(&acting).check_place(&place);
    assert!(matches!(checked, Err(WorkError::PlaceGone)));
    fs::rename(&away, &ours).unwrap();
    assert_eq!(
        desk.saved(&drives, &id).places,
        std::slice::from_ref(&place)
    );
    // It goes on with the third one. One that can't be read at first is read
    // again.
    reads.set(0);
    let acting = drives.at_each(|step, _| {
        reads.set(reads.get() + usize::from(step == Step::Read));
        match step == Step::Read && reads.get() == 2 {
            true => Err(io::Error::other("no")),
            false => Ok(()),
        }
    });
    let checked = desk.workspace(&acting).check_place(&place).unwrap();
    assert!(checked.done && checked.bad.is_empty());
    assert_eq!(reads.get(), desk.pieces().len() - 2 + 1);
}

/// What's on the drive of a split file is taken from there. The source can
/// have got worse since.
#[test]
fn a_split_file_goes_on_from_the_drive() {
    let (desk, drives) = (Desk::new(), Drives::new());
    let contents = noise(1, 300 * KIB);
    desk.put("film.mov", &contents);
    let film = desk.source.path().join("film.mov");
    dated(&film, 1_000_000_000, 0);
    let place = desk.place(&drives);
    let id = desk.list(&drives);
    let acting = drives.at_each(|step, _| match step {
        Step::Confirmed => resume_unwind(Box::new(Killed)),
        _ => Ok(()),
    });
    assert!(killed(|| desk.save(&acting, &id, &place)).is_none());
    let first = desk.pieces();
    let mut worse = contents.clone();
    worse[..100 * KIB].fill(0);
    fs::write(&film, worse).unwrap();
    dated(&film, 1_000_000_000, 0);
    assert_eq!(desk.save(&drives, &id, &place), None);
    assert!(desk.pieces().contains(&first[0]));
    let saved = desk.saved(&drives, &id);
    assert_eq!((saved.files, saved.changed), (1, 0));
    let (out, _) = desk.back();
    assert!(fs::read(out.path().join(&id).join("files/film.mov")).unwrap() == contents);
}

#[test]
fn a_drive_is_found_wherever_it_is() {
    let (desk, drives) = (Desk::new(), Drives::new());
    desk.put("a.txt", "a");
    let top = tempfile::tempdir().unwrap();
    let place = desk.place(&drives);
    let id = desk.list(&drives);
    // It comes up under another name.
    let record = desk
        .journal
        .folder
        .path()
        .join(format!("bundles/places/{place}.json"));
    let inside = fs::read_to_string(&record).unwrap();
    let inside: serde_json::Value = serde_json::from_str(&inside).unwrap();
    let there = top.path().join(inside["inside"].as_str().unwrap());
    fs::create_dir_all(there.parent().unwrap()).unwrap();
    fs::rename(desk.drive.path(), &there).unwrap();
    assert!(!desk.workspace(&drives).places().unwrap()[0].there);
    let gone = desk.save(&drives, &id, &place);
    assert_eq!(gone, Some(Rest::Waiting(Wait::PlaceGone)));
    drives
        .volumes
        .replace(vec![desk.source.path().into(), top.path().into()]);
    assert!(desk.workspace(&drives).places().unwrap()[0].there);
    assert_eq!(desk.save(&drives, &id, &place), None);
    assert!(there.join("solstone-archive/pieces").exists());
    assert!(desk.check(&drives, &place).bad.is_empty());
}

#[test]
fn a_drive_that_was_wiped_or_swapped() {
    for swapped in [false, true] {
        let (desk, drives) = (Desk::new(), Drives::new());
        desk.put("a.txt", "a");
        let place = desk.place(&drives);
        let id = desk.list(&drives);
        assert_eq!(desk.save(&drives, &id, &place), None);
        let ours = desk.drive.path().join("solstone-archive");
        fs::rename(&ours, desk.drive.path().join("away")).unwrap();
        if swapped {
            // Another journal's, with another recovery key.
            let other = Desk::new();
            *other.journal.key.borrow_mut() = Some(KEY.replace('Z', "Y"));
            let workspace = other.workspace(&drives);
            workspace
                .add_place(desk.drive.path(), DriveKind::External)
                .unwrap();
        } else {
            fs::create_dir(&ours).unwrap();
        }
        let before = tree(&ours);
        let checked = desk.workspace(&drives).check_place(&place);
        assert!(matches!(checked, Err(WorkError::PlaceIsAnother)));
        assert!(desk.saved(&drives, &id).places.is_empty());
        desk.put("b.txt", "b");
        let next = desk.list(&drives);
        let error = desk.workspace(&drives).save_to(&next, &place);
        assert!(matches!(error, Err(WorkError::PlaceIsAnother)), "{error:?}");
        same(&before, &tree(&ours));
        // The right one is back.
        fs::remove_dir_all(&ours).unwrap();
        fs::rename(desk.drive.path().join("away"), &ours).unwrap();
        assert!(desk.check(&drives, &place).bad.is_empty());
        assert_eq!(
            desk.saved(&drives, &id).places,
            std::slice::from_ref(&place)
        );
    }
}

#[test]
fn a_place_has_to_be_another_disk() {
    let (desk, drives) = (Desk::new(), Drives::new());
    desk.put("a.txt", "a");
    let add = || {
        desk.workspace(&drives)
            .add_place(desk.drive.path(), DriveKind::External)
    };
    drives.share.set(Some(true));
    assert!(matches!(add(), Err(WorkError::PlaceOnJournalDisk)));
    drives.share.set(None);
    assert!(matches!(add(), Err(WorkError::PlaceDiskUnknown)));
    let nowhere = desk.workspace(&drives);
    let nowhere = nowhere.add_place(Path::new("/not/there"), DriveKind::External);
    assert!(matches!(nowhere, Err(WorkError::PlaceNotThere)));
    drives.share.set(Some(false));
    *desk.journal.key.borrow_mut() = None;
    assert!(matches!(add(), Err(WorkError::KeyNotConfirmed)));
    assert!(tree(desk.drive.path()).is_empty() && !desk.journal.bound.get());
    assert!(!desk.journal.folder.path().join("bundles/places").exists());
    *desk.journal.key.borrow_mut() = Some(KEY.to_owned());
    let place = add().unwrap().id;
    // Again is the same one.
    assert_eq!(add().unwrap().id, place);
    assert_eq!(desk.workspace(&drives).places().unwrap().len(), 1);
}

/// Windows takes no more than 260 characters, unless a path says otherwise.
#[test]
fn a_place_that_is_deep_down() {
    let around = tempfile::tempdir().unwrap();
    let within = around.path().canonicalize().unwrap();
    let within = within.join("d".repeat(150)).join("e".repeat(150));
    fs::create_dir_all(&within).unwrap();
    let drives = Drives::new();
    let desk = Desk {
        drive: tempfile::tempdir_in(&within).unwrap(),
        ..Desk::new()
    };
    a_bit_of_everything(&desk);
    let place = desk.place(&drives);
    let id = desk.list(&drives);
    assert_eq!(desk.save(&drives, &id, &place), None);
    assert!(desk.check(&drives, &place).done);
    let (out, back) = desk.back();
    assert_eq!((back.missing, back.not_written), (0, 0));
    let files = tree(&out.path().join(&id).join("files"));
    same(&tree(desk.source.path()), &files);
}

/// What's on the drive itself: links don't lead us anywhere.
#[test]
fn links_on_a_drive_arent_followed() {
    for link in ["", "pieces", "keys"] {
        let (desk, drives) = (Desk::new(), Drives::new());
        let elsewhere = tempfile::tempdir().unwrap();
        desk.put("a.txt", "a");
        let place = desk.place(&drives);
        let id = desk.list(&drives);
        let path = desk.drive.path().join("solstone-archive").join(link);
        let moved = elsewhere.path().join("moved");
        if path.exists() {
            fs::rename(&path, &moved).unwrap();
        } else {
            fs::create_dir(&moved).unwrap();
        }
        let path = path.components().collect::<PathBuf>();
        symlink(&moved, &path).unwrap();
        let before = tree(elsewhere.path());
        let saved = desk.workspace(&drives).save_to(&id, &place);
        assert!(
            saved.is_err() || desk.rests(&drives, &id).is_some(),
            "{link}"
        );
        same(&before, &tree(elsewhere.path()));
    }
}

/// None of this was made by us, and it's as large as anyone likes.
#[test]
fn a_drive_made_by_somebody_else() {
    let (desk, drives) = (Desk::new(), Drives::new());
    let ours = desk.drive.path().join("solstone-archive");
    fs::create_dir_all(ours.join("keys")).unwrap();
    fs::create_dir_all(ours.join("pieces/00")).unwrap();
    // Windows sets aside all of it.
    let size = if cfg!(windows) { 1 << 24 } else { 1 << 34 };
    let huge = |path: PathBuf| File::create(path).unwrap().set_len(size).unwrap();
    huge(ours.join("label.json"));
    for n in 0..40 {
        huge(ours.join(format!("keys/{n:032x}.age")));
        huge(ours.join(format!("pieces/00/{n:032x}.age")));
    }
    let began = std::time::Instant::now();
    let added = desk
        .workspace(&drives)
        .add_place(desk.drive.path(), DriveKind::External);
    assert!(matches!(added, Err(WorkError::NeedsKey)));
    let out = tempfile::tempdir().unwrap();
    let back = recover(desk.drive.path(), out.path(), KEY, &AtomicBool::new(false));
    assert!(matches!(
        back,
        Err(solstone_core_bundles::RecoverError::KeysDamaged)
    ));
    // A drive of ours that all of that was put on.
    let (desk, drives) = (Desk::new(), Drives::new());
    desk.put("a.txt", "a");
    let place = desk.place(&drives);
    let id = desk.list(&drives);
    assert_eq!(desk.save(&drives, &id, &place), None);
    let ours = desk.drive.path().join("solstone-archive");
    fs::create_dir_all(ours.join("pieces/00")).unwrap();
    huge(ours.join("label.json"));
    for n in 0..40 {
        huge(ours.join(format!("keys/{n:032x}.age")));
        huge(ours.join(format!("pieces/00/{n:032x}.age")));
    }
    let checked = desk.check(&drives, &place);
    assert_eq!(
        (checked.unknown, checked.bad.len(), checked.no_key.len()),
        (40, 0, 0)
    );
    let (_, back) = desk.back();
    assert_eq!((back.files, back.damaged_pieces.len()), (1, 40));
    assert!(
        began.elapsed() < Duration::from_secs(60),
        "{:?}",
        began.elapsed()
    );
}

/// The commands in the text on the drive, step by step, as they'd be typed.
#[cfg(all(target_os = "linux", feature = "full-tests"))]
fn steps_by_hand(text: &str) -> Vec<String> {
    let mut steps = Vec::new();
    for line in text.lines() {
        let number = line
            .split_once(". ")
            .map(|(number, _)| number.parse::<usize>());
        if number.is_some_and(|number| number == Ok(steps.len() + 1)) {
            steps.push(String::new());
        } else if let (Some(command), Some(step)) = (line.strip_prefix("     "), steps.last_mut()) {
            step.push_str(command);
            step.push('\n');
        } else if steps.len() == 15 && line.starts_with("==") {
            break;
        }
    }
    assert_eq!(steps.len(), 15);
    steps
}

/// What a terminal shows when somebody types these into it. The program only
/// takes a passphrase from one.
#[cfg(all(target_os = "linux", feature = "full-tests"))]
fn typed_by_hand(steps: &[String], at: &Path, home: &Path, typed: &str) -> String {
    use std::io::Write as _;
    use std::process::{Command, Stdio};
    let all = home.join("steps.sh");
    fs::write(&all, steps.concat()).unwrap();
    let mut terminal = Command::new("python3");
    terminal
        .args(["-c", "import pty, sys; pty.spawn(sys.argv[1:])", "bash"])
        .arg(&all)
        .current_dir(at)
        .env_clear()
        .env(
            "PATH",
            format!("{}:/usr/bin:/bin", home.join("programs").display()),
        )
        .env("HOME", home)
        .env("LC_ALL", "C.UTF-8")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped());
    let mut terminal = terminal.spawn().unwrap();
    let mut keyboard = terminal.stdin.take().unwrap();
    write!(keyboard, "{typed}").unwrap();
    let shown = terminal.wait_with_output().unwrap();
    drop(keyboard);
    String::from_utf8_lossy(&shown.stdout).into_owned()
}

/// With only what's on the drive, the recovery key as somebody would type it,
/// and the official program. When the key has changed, the one before opens
/// nothing.
#[cfg(all(target_os = "linux", feature = "full-tests"))]
#[test]
#[ignore = "requires the official age, 1.3 or later; set SOLSTONE_NATIVE_AGE"]
fn by_hand_with_the_official_program() {
    use std::io::Write as _;
    use std::process::{Command, Stdio};
    let age = PathBuf::from(std::env::var_os("SOLSTONE_NATIVE_AGE").unwrap());
    let version = Command::new(&age).arg("--version").output().unwrap();
    println!("age {}", String::from_utf8_lossy(&version.stdout));
    let new = renewed::NEW;
    for (hurt, changed, key) in [
        (false, false, KEY),
        (true, false, KEY),
        (false, true, new),
        (false, true, KEY),
    ] {
        let (desk, drives) = (Desk::new(), Drives::new());
        // The steps are the same in every language.
        let language = if hurt { "ja" } else { "en-US" };
        let config = desk.journal.folder.path().join("config");
        fs::create_dir_all(&config).unwrap();
        let config = config.join("journal.json");
        let text = fs::read_to_string(&config).unwrap_or_else(|_| "{}".to_owned());
        let mut all: serde_json::Value = serde_json::from_str(&text).unwrap();
        all["identity"]["language"] = language.into();
        fs::write(&config, all.to_string()).unwrap();
        a_bit_of_everything(&desk);
        let place = desk.place(&drives);
        let whole = desk.list(&drives);
        assert_eq!(desk.save(&drives, &whole, &place), None);
        let given = tempfile::tempdir().unwrap();
        fs::create_dir(given.path().join("one")).unwrap();
        fs::write(given.path().join("one/film.mov"), noise(5, 300 * KIB)).unwrap();
        fs::write(given.path().join("film.mov"), noise(6, 300 * KIB)).unwrap();
        fs::write(given.path().join("one.txt"), "one").unwrap();
        let paths = ["one/film.mov", "film.mov", "one.txt"].map(|path| given.path().join(path));
        let second = desk.workspace(&drives).add(&paths, None, false).unwrap().id;
        assert_eq!(desk.save(&drives, &second, &place), None);
        // It asks once for each of these.
        let locked = [(); 2].map(|()| passwords::saved_with_it(&desk, &drives, &place));
        desk.calls(&[(&*whole, "The ferry, 2019 · öre"), (&*second, "Two films")]);
        desk.workspace(&drives).tidy_place(&place).unwrap();
        if changed {
            desk.gets_key(new, 1);
            desk.journal.typed_in.set(true);
            desk.renew(&drives, &place).unwrap();
            assert_eq!(desk.lists_of_keys(), 2);
        }
        let ours = desk.drive.path().join("solstone-archive");
        let mut lost = Vec::new();
        if hurt {
            fs::write(ours.join("label.json"), "junk").unwrap();
            // Any other letter there, and the passphrase doesn't open it.
            let password = ours.join(format!("passwords/{}.age", locked[0].1));
            let mut sealed = fs::read(&password).unwrap();
            sealed[60] = if sealed[60] == b'A' { b'B' } else { b'A' };
            fs::write(&password, sealed).unwrap();
            let mut keys = desk.keys();
            keys.pop();
            fs::write(&keys[0].0, &keys[0].1[..keys[0].1.len() - 5]).unwrap();
            let pieces = json_lines(&batch_file(&desk, &whole, "pieces"));
            let harmed = pieces
                .iter()
                .find(|piece| piece["holds"][0].get("part").is_none());
            let name = harmed.unwrap()["name"].as_str().unwrap();
            let path = ours
                .join("pieces")
                .join(&name[..2])
                .join(format!("{name}.age"));
            let mut contents = fs::read(&path).unwrap();
            let middle = contents.len() / 2;
            contents[middle] ^= 1;
            fs::write(&path, contents).unwrap();
            for held in harmed.unwrap()["holds"].as_array().unwrap() {
                lost.push(held["path"].as_str().unwrap().to_owned());
            }
        }

        let home = tempfile::tempdir().unwrap();
        let text = fs::read_to_string(ours.join("README.txt")).unwrap();
        let steps = steps_by_hand(&text);
        let programs = home.path().join("programs");
        fs::create_dir(&programs).unwrap();
        symlink(&age, programs.join("age")).unwrap();
        let typed = match key == KEY {
            true => {
                "0123 4567 89ab cdef ghjk mnpq rstv wxyz  oi23-4567-89AB-CDEF GHJK MNPQ RSTV WXYZ"
            }
            // The terminal shows what's typed before it's asked for.
            false => &key.to_lowercase(),
        };
        // The passphrase is what step 4 shows for it.
        let mut shell = Command::new("bash");
        shell.args(["-c", &format!("{}{}", steps[2], steps[3])]);
        shell.stdin(Stdio::piped()).stdout(Stdio::piped());
        let mut shell = shell.spawn().unwrap();
        writeln!(shell.stdin.take().unwrap(), "{typed}").unwrap();
        let shown = String::from_utf8(shell.wait_with_output().unwrap().stdout).unwrap();
        assert!(shown.contains("64 characters"), "{shown}");
        let passphrase = shown
            .lines()
            .last()
            .unwrap()
            .strip_suffix("  -")
            .unwrap()
            .to_owned();
        assert_eq!(text.contains(&passphrase), key == KEY);

        let is_closed = changed && key == KEY;
        // Once for each list until one opens, for the names, and for each password.
        let again = format!("{passphrase}\n").repeat(6);
        let all = format!("{typed}\n{again}");
        let first = typed_by_hand(&steps[..8], &ours, home.path(), &all);
        // In another window, where nobody typed the key.
        let others = typed_by_hand(&steps[8..], &ours, home.path(), "");
        assert_eq!(
            others.contains("not everything came out of"),
            hurt || is_closed,
            "{others}"
        );
        assert!(!others.contains(&passphrase));
        let shown = first + &others;
        assert!([KEY, new].iter().all(|key| !shown.contains(key)));
        assert!(!shown.contains("AGE-SECRET-KEY"));

        let out = home.path().join("recovered");
        for gone in ["keys.txt", "piece.tar", "pieces.txt"] {
            assert!(!out.join(gone).exists(), "{gone}");
        }
        if is_closed {
            let is_empty = |is: &Is| !matches!(is, Is::File(text, ..) if !text.is_empty());
            assert!(tree(&out).values().all(is_empty), "{shown}");
            continue;
        }
        let back = tree(&out.join(&whole).join("files"));
        for (path, is) in tree(desk.source.path()) {
            let name = format!("files/{}", path.display());
            if lost.contains(&name) {
                continue;
            }
            let found = back.get(&path).unwrap_or_else(|| panic!("{name}\n{shown}"));
            match (&is, found) {
                // Its folder's date is from when the last piece went into it.
                (Is::Folder(..), Is::Folder(..)) => {}
                (Is::File(one, mode, at), Is::File(other, found, then)) => {
                    assert!(one == other && at == then, "{name}");
                    let split = one.len() > 100 * KIB;
                    assert!(split || mode == found, "{name}");
                }
                _ => assert!(is == *found, "{name}"),
            }
        }
        assert_eq!(back.len() + lost.len(), tree(desk.source.path()).len());
        // It says the same of one that's damaged as of a wrong passphrase.
        assert_eq!(shown.contains("incorrect passphrase"), hurt, "{shown}");
        for (at, (password, id)) in locked.iter().enumerate() {
            let given = fs::read_to_string(out.join(id).join("password.txt"));
            let whole = if hurt && at == 0 {
                String::new()
            } else {
                format!("{password}\n")
            };
            assert_eq!(given.unwrap(), whole, "{shown}");
        }
        let mut names = [
            format!("{whole} The ferry, 2019 · öre\n"),
            format!("{second} Two films\n"),
        ];
        names.sort();
        let found = fs::read_to_string(out.join("names.txt")).unwrap();
        assert_eq!(found, names.concat(), "{shown}");
        let out = out.join(&second);
        assert!(fs::read(out.join("files/film.mov")).unwrap() == noise(5, 300 * KIB));
        assert!(fs::read(out.join("again/1/film.mov")).unwrap() == noise(6, 300 * KIB));
        assert_eq!(fs::read(out.join("files/one.txt")).unwrap(), b"one");
    }
}

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Taking things out of Archive again, into a folder of the owner's.

use std::io::Write;

use super::*;
use crate::kit::{stored_zip_of, zip_of};
use crate::take::contents;
use solstone_core_bundles::{
    Behind, Missing, MissingOne, NotIn, NotOut, Out, OutAsked, OutRest, OutWait, RenamedOne,
    TakeOut, Told, What, Words, new_id,
};

/// Enough to see what was said.
struct Said;

impl Words for Said {
    fn write(&self, told: &Told<'_>, to: &mut dyn Write) -> io::Result<()> {
        writeln!(to, "{} {} of {}", told.name, told.files, told.of)?;
        if told.is_many {
            writeln!(to, "bundles {} of {}", told.bundles, told.of_bundles)?;
        }
        for one in told.not_in {
            writeln!(to, "{}: {:?}", one.name, one.why)?;
        }
        for one in told.missing()? {
            let one = one?;
            writeln!(to, "{}: {:?}", one.path, one.why)?;
        }
        for one in told.renamed()? {
            let one = one?;
            writeln!(to, "{} is {}", one.path, one.now)?;
        }
        Ok(())
    }
}

/// What's missing when all of this bundle is taken out, and why.
pub(super) fn missing_of(
    desk: &Desk,
    drives: &Drives,
    id: &str,
) -> Result<Vec<(String, NotOut)>, WorkError> {
    let to = tempfile::tempdir_in(desk.drive.path().parent().unwrap()).unwrap();
    let workspace = desk.workspace(drives);
    let bundle = id.to_owned();
    let asked = OutAsked {
        id: new_id().unwrap(),
        bundles: vec![(bundle.clone(), "photos".to_owned())],
        what: TakeOut::Bundle { bundle },
        to: workspace.can_go_to(to.path()).unwrap(),
        name: "photos".to_owned(),
        not_in: Vec::new(),
        at: "2027-01-14T08:00:00Z".to_owned(),
        locale: String::new(),
    };
    workspace.take_out(&asked)?;
    workspace.go_on_out(&asked.id, &Said).unwrap();
    assert_eq!(workspace.out(&asked.id).unwrap().rest, OutRest::Done);
    let missing = workspace.out_missing(&asked.id, 0, 10_000).unwrap();
    let mut all: Vec<_> = missing.into_iter().map(|one| (one.path, one.why)).collect();
    all.sort_by(|(one, _), (other, _)| one.cmp(other));
    Ok(all)
}

/// A desk, and the folder that things go to.
struct Outside {
    desk: Desk,
    drives: Drives,
    to: TempDir,
    place: String,
}

impl Outside {
    fn with(fill: impl FnOnce(&Desk)) -> (Self, String) {
        let (desk, drives) = (Desk::new(), Drives::new());
        fill(&desk);
        let place = desk.place(&drives);
        let within = desk.drive.path().parent().unwrap();
        let to = tempfile::tempdir_in(within).unwrap();
        let outside = Self {
            desk,
            drives,
            to,
            place,
        };
        let id = outside.saves();
        (outside, id)
    }

    /// Many small files, and many of them in each piece.
    fn with_large_pieces(files: u64) -> (Self, String) {
        let (outside, _) = Self::with(|desk| desk.put("000.txt", "first"));
        for n in 0..files {
            outside.desk.put(&format!("{n:03}.txt"), noise(n, KIB));
        }
        let workspace = outside.desk.workspace(&outside.drives);
        let workspace = workspace.in_pieces_of(256 * KIB as u64, 16 * KIB as u64, 1000);
        let source = [outside.desk.source.path().to_path_buf()];
        let id = workspace.add(&source, None, false).unwrap().id;
        workspace.save_to(&id, &outside.place).unwrap();
        (outside, id)
    }

    /// What's in our folder there by now.
    fn so_far(&self) -> usize {
        let ours = tree(&self.to.path().join("photos.part/files"));
        let files = ours.values().filter(|is| matches!(is, Is::File(..)));
        files.count()
    }

    /// Saves what's in the source now.
    fn saves(&self) -> String {
        let id = self.desk.list(&self.drives);
        assert_eq!(self.desk.save(&self.drives, &id, &self.place), None);
        id
    }

    fn number(&self, id: &str, path: &str) -> u64 {
        let all = contents(&self.desk.workspace(&self.drives), id);
        all.iter().find(|entry| entry.path == path).unwrap().id
    }

    fn asked(&self, what: TakeOut, name: &str, bundles: &[(&str, &str)]) -> OutAsked {
        let own = |(id, name): &(&str, &str)| ((*id).to_owned(), (*name).to_owned());
        OutAsked {
            id: new_id().unwrap(),
            what,
            to: self
                .desk
                .workspace(&self.drives)
                .can_go_to(self.to.path())
                .unwrap(),
            name: name.to_owned(),
            bundles: bundles.iter().map(own).collect(),
            not_in: Vec::new(),
            at: "2027-01-14T08:00:00Z".to_owned(),
            locale: String::new(),
        }
    }

    fn whole(&self, id: &str) -> OutAsked {
        let bundle = id.to_owned();
        self.asked(TakeOut::Bundle { bundle }, "photos", &[(id, "photos")])
    }

    fn one(&self, id: &str, path: &str) -> OutAsked {
        let (bundle, file) = (id.to_owned(), self.number(id, path));
        self.asked(TakeOut::File { bundle, file }, path, &[(id, "photos")])
    }

    fn takes(&self, asked: &OutAsked) -> Out {
        self.takes_with(&self.drives, asked)
    }

    fn takes_with(&self, drives: &dyn Disks, asked: &OutAsked) -> Out {
        self.desk.workspace(drives).take_out(asked).unwrap();
        self.goes_on(drives, asked)
    }

    fn goes_on(&self, drives: &dyn Disks, asked: &OutAsked) -> Out {
        let workspace = self.desk.workspace(drives);
        workspace.go_on_out(&asked.id, &Said).unwrap();
        workspace.out(&asked.id).unwrap()
    }

    /// It's done, and that's all there is in the folder.
    fn is_done(&self, out: &Out, names: &[&str]) -> PathBuf {
        assert_eq!(out.rest, OutRest::Done, "{out:?}");
        assert_eq!(out.part, None);
        assert_eq!(self.there(), names);
        self.to.path().join(out.called.as_ref().unwrap())
    }

    fn there(&self) -> Vec<String> {
        let names = fs::read_dir(self.to.path()).unwrap();
        let names = names.map(|name| name.unwrap().file_name().to_string_lossy().into_owned());
        let mut names: Vec<_> = names.collect();
        names.sort();
        names
    }

    fn missing(&self, out: &Out) -> Vec<(String, NotOut)> {
        let workspace = self.desk.workspace(&self.drives);
        let missing = workspace.out_missing(&out.asked.id, 0, 10_000).unwrap();
        let named = |one: MissingOne| {
            let bundle = one.bundle.map_or_else(String::new, |bundle| bundle + "/");
            (bundle + &one.path, one.why)
        };
        missing.into_iter().map(named).collect()
    }

    fn renamed(&self, out: &Out) -> Vec<(String, String)> {
        let workspace = self.desk.workspace(&self.drives);
        let renamed = workspace.out_renamed(&out.asked.id, 0, 10_000).unwrap();
        let named = |one: RenamedOne| {
            let bundle = one.bundle.map_or_else(String::new, |bundle| bundle + "/");
            (bundle + &one.path, one.now)
        };
        renamed.into_iter().map(named).collect()
    }

    /// What gets its final name, and isn't ours to look into before it has it.
    fn is_result(&self, step: Step, path: &Path) -> bool {
        let folder = self.to.path().canonicalize().unwrap();
        let is_ours = path.extension().is_some_and(|part| part == "part");
        step == Step::Make && path.parent() == Some(&folder) && !is_ours
    }

    fn away(&self) -> PathBuf {
        self.desk.drive.path().with_extension("away")
    }

    /// The bytes of something in the workspace for this.
    fn record(&self, asked: &OutAsked) -> PathBuf {
        let journal = self.desk.journal.folder.path();
        journal.join("bundles/.workspace/out").join(&asked.id)
    }
}

/// All there can be in one, but what no folder can have twice.
fn all_sorts(desk: &Desk) {
    a_bit_of_everything(desk);
    let root = desk.source.path();
    desk.put(
        "parts/one.txt",
        "a folder with a name that's ours elsewhere",
    );
    fs::create_dir(root.join("again")).unwrap();
    desk.put("locked/inside/a.txt", "read only");
    for folder in ["locked/inside", "locked"] {
        fs::set_permissions(root.join(folder), fs::Permissions::from_mode(0o555)).unwrap();
    }
    dated(&root.join("locked"), 1_333_333_333, 0);
}

fn unlock(desk: &Desk) {
    for folder in ["locked", "locked/inside"] {
        let folder = desk.source.path().join(folder);
        fs::set_permissions(folder, fs::Permissions::from_mode(0o755)).unwrap();
    }
}

#[test]
fn a_bundle_comes_out_as_it_went_in() {
    let (outside, id) = Outside::with(all_sorts);
    let (now, before) = (
        tree(outside.desk.source.path()),
        tree(outside.desk.drive.path()),
    );
    let out = outside.takes(&outside.whole(&id));
    let photos = outside.is_done(&out, &["photos"]);
    same(&now, &tree(&photos));
    assert_eq!((out.done, out.missing), (out.of, Missing::default()));
    assert_eq!(out.renamed, 0);
    // Its owner can do what they like with every folder.
    let locked = fs::metadata(photos.join("locked")).unwrap();
    assert!(cfg!(windows) || locked.mode() & 0o777 == 0o755);
    same(&before, &tree(outside.desk.drive.path()));
    unlock(&outside.desk);
    // Once more, it gets another name, and nothing else is touched.
    let again = outside.takes(&outside.whole(&id));
    let other = outside.is_done(&again, &["photos", "photos (2)"]);
    same(&tree(&photos), &tree(&other));
    // It's asked for twice with one id, and nothing happens.
    assert_eq!(outside.takes(&again.asked), again);
    let workspace = outside.desk.workspace(&outside.drives);
    for out in [&out, &again] {
        workspace.forget_out(&out.asked.id).unwrap();
    }
    assert!(workspace.outs().unwrap().is_empty());
}

#[test]
fn two_things_with_one_name() {
    let (outside, _) = Outside::with(|desk| {
        desk.put("one/photo.jpg", "first");
        desk.put("two/photo.jpg", "second");
        desk.put("three/photo (2).jpg", "third");
        desk.put("one/album/photo.jpg", "inside");
        desk.put("two/album/photo.jpg", "inside too");
        desk.put("one/film.mov", noise(1, 300 * KIB));
        desk.put("two/film.mov", noise(2, 300 * KIB));
    });
    let at = |path: &str| outside.desk.source.path().join(path);
    let paths = [
        "one/photo.jpg",
        "two/photo.jpg",
        "three/photo (2).jpg",
        "one/album",
        "two/album",
        "one/film.mov",
        "two/film.mov",
    ];
    let paths = paths.map(at);
    let workspace = outside.desk.workspace(&outside.drives);
    let given = workspace.add(&paths, None, false).unwrap().id;
    let saved = outside.desk.save(&outside.drives, &given, &outside.place);
    assert_eq!(saved, None);
    let out = outside.takes(&outside.whole(&given));
    let photos = outside.is_done(&out, &["photos"]);
    let all: Vec<_> = tree(&photos).into_iter().collect();
    let read = |path: &str| fs::read(photos.join(path)).unwrap();
    assert_eq!(
        all.len(),
        9,
        "{:?}",
        all.iter().map(|one| &one.0).collect::<Vec<_>>()
    );
    assert_eq!(read("photo.jpg"), b"first");
    assert_eq!(read("photo (2).jpg"), b"second");
    assert_eq!(read("photo (2) (2).jpg"), b"third");
    assert_eq!(read("album/photo.jpg"), b"inside");
    assert_eq!(read("album (2)/photo.jpg"), b"inside too");
    assert_eq!(read("film.mov"), noise(1, 300 * KIB));
    assert_eq!(read("film (2).mov"), noise(2, 300 * KIB));
    let mut renamed = outside.renamed(&out);
    renamed.sort();
    let pair = |path: &str, now: &str| (path.to_owned(), now.to_owned());
    let expected = [
        pair("album", "album (2)"),
        pair("film.mov", "film (2).mov"),
        pair("photo (2).jpg", "photo (2) (2).jpg"),
        pair("photo.jpg", "photo (2).jpg"),
    ];
    assert_eq!(renamed, expected);
}

/// A plain one, one in many pieces, one that's in a zip in a zip, and one whose
/// name isn't text.
#[test]
fn one_file() {
    #[cfg(unix)]
    let odd = <std::ffi::OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(b"caf\xe9.txt");
    // Nothing has this name.
    #[cfg(windows)]
    let odd = std::ffi::OsStr::new("a:b?");
    let (outside, id) = Outside::with(|desk| {
        a_bit_of_everything(desk);
        let inner = zip_of(&[("deep/last.txt", b"right at the end")]);
        let big = stored_zip_of(&[("filler.bin", &noise(7, 400 * KIB)), ("in it.zip", &inner)]);
        desk.put("big.zip", big);
        dated(&desk.source.path().join("big.zip"), 1_444_444_444, 0);
        // A Mac's own disk has no such names.
        let _ = fs::write(desk.source.path().join(odd), "odd");
    });
    let film = outside.takes(&outside.one(&id, "film.mov"));
    let film = outside.is_done(&film, &["film.mov"]);
    assert_eq!(fs::read(&film).unwrap(), noise(3, 700 * KIB));
    let letter = outside.takes(&outside.one(&id, "letters/Dear Ada.txt"));
    let letter = outside.is_done(&letter, &["Dear Ada.txt", "film.mov"]);
    let zip = outside.takes(&outside.one(&id, "big.zip"));
    let zip = outside.is_done(&zip, &["Dear Ada.txt", "big.zip", "film.mov"]);
    let all = [
        ("film.mov", &film),
        ("letters/Dear Ada.txt", &letter),
        ("big.zip", &zip),
    ];
    for (path, out) in all {
        let was = fs::metadata(outside.desk.source.path().join(path)).unwrap();
        let is = fs::metadata(out).unwrap();
        assert_eq!(is.modified().unwrap(), was.modified().unwrap());
        assert_eq!(is.mode() & 0o777, was.mode() & 0o777);
    }
    fs::remove_file(zip).unwrap();
    let last = outside.takes(&outside.one(&id, "deep/last.txt"));
    let last = outside.is_done(&last, &["Dear Ada.txt", "film.mov", "last.txt"]);
    assert_eq!(fs::read(last).unwrap(), b"right at the end");
    if outside.desk.source.path().join(odd).exists() {
        let all = contents(&outside.desk.workspace(&outside.drives), &id);
        let path = all.iter().find(|entry| entry.raw_path.is_some()).unwrap();
        let out = outside.takes(&outside.one(&id, &path.path));
        assert_eq!(out.rest, OutRest::Done);
        assert_eq!(fs::read(outside.to.path().join(odd)).unwrap(), b"odd");
    }
}

/// Each bundle has a folder, whatever it's called.
#[test]
fn everything() {
    let (outside, first) = Outside::with(small_bundle);
    fs::remove_dir_all(outside.desk.source.path()).unwrap();
    let second = {
        outside.desk.put("b.txt", "b");
        outside.saves()
    };
    let long = "\u{1f600}".repeat(200);
    let names = ["/x", "a/b", "..", &long, "a/b", ""];
    let ids = [&first, &second, &second, &second, &second, &second];
    let bundles = ids.iter().zip(names).map(|(id, name)| (id.as_str(), name));
    let bundles: Vec<_> = bundles.collect();
    let mut asked = outside.asked(TakeOut::Everything, "archive 2027-01-14", &bundles);
    let stays = |name: &str, why| NotIn {
        name: name.to_owned(),
        why,
        place: None,
    };
    asked.not_in = vec![stays("phone", Behind::OnItsWay)];
    asked.bundles.push((new_id().unwrap(), "gone".to_owned()));
    let out = outside.takes(&asked);
    let all = outside.is_done(&out, &["archive 2027-01-14"]);
    let short = "\u{1f600}".repeat(63);
    let mut expected = [
        "_x",
        "a_b",
        "a_b (2)",
        "bundle",
        "bundle (2)",
        "missing.txt",
    ]
    .map(str::to_owned)
    .to_vec();
    let mut there: Vec<_> = fs::read_dir(&all)
        .unwrap()
        .map(|name| name.unwrap().file_name().into_string().unwrap())
        .collect();
    there.sort();
    let cut = there
        .iter()
        .find(|name| name.starts_with('\u{1f600}'))
        .unwrap();
    assert!(short.starts_with(cut.as_str()) && cut.len() > 200, "{cut}");
    expected.push(cut.clone());
    expected.sort();
    assert_eq!(there, expected);
    for folder in ["a_b", "a_b (2)", "bundle", "bundle (2)", cut] {
        assert_eq!(fs::read(all.join(folder).join("b.txt")).unwrap(), b"b");
    }
    assert_eq!(
        fs::read(all.join("_x/film.mov")).unwrap(),
        noise(3, 300 * KIB)
    );
    let said = fs::read_to_string(all.join("missing.txt")).unwrap();
    assert!(
        said.contains("phone: OnItsWay") && said.contains("gone: InTrash"),
        "{said}"
    );
    assert!(
        said.contains("a/b is a_b (2)") && said.contains("/x is _x"),
        "{said}"
    );
}

/// What was there stays as it was, also when it has the name.
#[test]
fn nothing_of_the_owners_is_touched() {
    let (outside, id) = Outside::with(small_bundle);
    let at = |name: &str| outside.to.path().join(name);
    fs::create_dir(at("photos")).unwrap();
    fs::write(at("photos/mine.txt"), "mine").unwrap();
    fs::write(at("photos (2)"), "").unwrap();
    match cfg!(windows) {
        true => fs::create_dir(at("photos (3)")).unwrap(),
        false => symlink("photos", at("photos (3)")).unwrap(),
    }
    fs::create_dir(at("photos (4)")).unwrap();
    fs::write(at("photos.part"), "").unwrap();
    fs::create_dir(at("photos (2).part")).unwrap();
    fs::write(at("photos (2).part/files"), "mine too").unwrap();
    let before = tree(outside.to.path());
    let out = outside.takes(&outside.whole(&id));
    assert_eq!(out.rest, OutRest::Done);
    assert_eq!(out.called.as_deref(), Some("photos (5)"));
    let mut after = tree(outside.to.path());
    after.retain(|path, _| !path.starts_with("photos (5)"));
    same(&before, &after);
    same(&tree(outside.desk.source.path()), &tree(&at("photos (5)")));
}

/// Something gets the name right before the result does.
#[test]
fn the_name_is_taken_just_then() {
    let fill = |desk: &Desk| desk.put("a.txt", "a");
    let taken: [fn(&Path); 5] = [
        |path| fs::write(path, "mine").unwrap(),
        |path| fs::create_dir(path).unwrap(),
        |path| match cfg!(windows) {
            true => fs::write(path, "not a link").unwrap(),
            false => symlink("nowhere", path).unwrap(),
        },
        |path| fs::write(path, "").unwrap(),
        |path| {
            fs::create_dir(path).unwrap();
            fs::write(path.join("a.txt"), "mine").unwrap();
        },
    ];
    for (is_file, refuses, takes) in [false, true]
        .into_iter()
        .flat_map(|is_file| [(is_file, false), (is_file, true)])
        .flat_map(|(is_file, refuses)| taken.map(|takes| (is_file, refuses, takes)))
    {
        let (outside, id) = Outside::with(fill);
        let (asked, name, other) = match is_file {
            true => (outside.one(&id, "a.txt"), "a.txt", "a (2).txt"),
            false => (outside.whole(&id), "photos", "photos (2)"),
        };
        let was = RefCell::new(BTreeMap::new());
        let acting = outside.drives.at_each(|step, path| {
            if !outside.is_result(step, path) {
                return Ok(());
            }
            if path.ends_with(name) {
                takes(path);
                let mut all = tree(outside.to.path());
                all.retain(|path, _| path.starts_with(name));
                was.replace(all);
            }
            match refuses {
                true => Ok(()),
                false => Err(io::ErrorKind::Unsupported.into()),
            }
        });
        let out = outside.takes_with(&acting, &asked);
        let mut names = [name, other];
        names.sort_unstable();
        let out = outside.is_done(&out, &names);
        let mut now = tree(outside.to.path());
        now.retain(|path, _| path.starts_with(name));
        assert!(!now.is_empty());
        same(&was.borrow(), &now);
        match is_file {
            true => assert_eq!(fs::read(out).unwrap(), b"a"),
            false => same(&tree(outside.desk.source.path()), &tree(&out)),
        }
    }
}

/// Ends it at every step, one run after the other, and then goes on.
fn ended_everywhere(
    fill: fn(&Desk),
    ask: impl Fn(&Outside, &str) -> OutAsked + Sync,
    is_right: impl Fn(&Outside, &str, &Out) + Sync,
) {
    everywhere(|at| {
        let (outside, id) = Outside::with(fill);
        // Another one that's the owner's.
        fs::create_dir(outside.to.path().join("photos")).unwrap();
        let asked = ask(&outside, &id);
        outside
            .desk
            .workspace(&outside.drives)
            .take_out(&asked)
            .unwrap();
        let steps = Cell::new(0);
        // Some disks don't know how to rename only where nothing is.
        let acting = outside.drives.at_each(|step, path| {
            steps.set(steps.get() + 1);
            match steps.get() == at {
                true if at % 2 == 0 => Err(io::ErrorKind::Interrupted.into()),
                true => resume_unwind(Box::new(Killed)),
                false if at % 3 == 0 && outside.is_result(step, path) => {
                    Err(io::ErrorKind::Unsupported.into())
                }
                false => Ok(()),
            }
        });
        let _ = killed(|| outside.goes_on(&acting, &asked));
        let is_over = steps.get() < at;
        // Nobody takes half of it for all of it.
        let mut early = tree(outside.to.path());
        let first = |path: &Path| path.iter().next().unwrap().to_str().unwrap().to_owned();
        early.retain(|path, _| !first(path).ends_with(".part") && first(path) != "photos");
        let out = outside.goes_on(&outside.drives, &asked);
        let mut all = tree(outside.to.path());
        let has_name = !early.is_empty();
        all.retain(|path, _| has_name && first(path) != "photos");
        same(&early, &all);
        assert_eq!(out.rest, OutRest::Done, "{at}: {out:?}");
        assert_eq!((out.part.as_ref(), out.missing), (None, Missing::default()));
        is_right(&outside, &id, &out);
        unlock_if_there(&outside.desk);
        !is_over
    });
}

fn unlock_if_there(desk: &Desk) {
    if desk.source.path().join("locked").exists() {
        unlock(desk);
    }
}

#[test]
fn a_bundle_ended_at_any_step() {
    ended_everywhere(all_sorts, Outside::whole, |outside, _, out| {
        assert_eq!(outside.there(), ["photos", "photos (2)"]);
        assert_eq!(out.called.as_deref(), Some("photos (2)"));
        let out = outside.to.path().join("photos (2)");
        same(&tree(outside.desk.source.path()), &tree(&out));
    });
}

#[test]
fn a_file_ended_at_any_step() {
    let fill = |desk: &Desk| {
        let inner = zip_of(&[("last.txt", b"right at the end")]);
        desk.put(
            "big.zip",
            stored_zip_of(&[("filler.bin", &noise(7, 300 * KIB)), ("in it.zip", &inner)]),
        );
        desk.put("film.mov", noise(3, 300 * KIB));
    };
    for (path, contents) in [
        ("film.mov", noise(3, 300 * KIB)),
        ("last.txt", b"right at the end".to_vec()),
    ] {
        ended_everywhere(
            fill,
            |outside, id| outside.one(id, path),
            |outside, _, _| {
                assert_eq!(outside.there(), [path, "photos"]);
                assert_eq!(fs::read(outside.to.path().join(path)).unwrap(), contents);
            },
        );
    }
}

#[test]
fn everything_ended_at_any_step() {
    let ask = |outside: &Outside, id: &str| {
        let bundles = [(id, "a/b"), (id, "a/b"), (id, "c")];
        let mut asked = outside.asked(TakeOut::Everything, "photos", &bundles);
        asked.not_in.push(NotIn {
            name: "phone".to_owned(),
            why: Behind::OnItsWay,
            place: None,
        });
        asked
    };
    let fill = |desk: &Desk| {
        desk.put("a.txt", "a");
        desk.put("film.mov", noise(3, 200 * KIB));
        desk.put("many/b.jpg", "b");
    };
    ended_everywhere(fill, ask, |outside, _, _| {
        assert_eq!(outside.there(), ["photos", "photos (2)"]);
        let all = outside.to.path().join("photos (2)");
        let source = tree(outside.desk.source.path());
        for name in ["a_b", "a_b (2)", "c"] {
            same(&source, &tree(&all.join(name)));
        }
        assert_eq!(fs::read_dir(&all).unwrap().count(), 4);
        assert!(all.join("missing.txt").exists());
    });
}

/// The drive goes at every step, and so does the disk that it goes to. Nothing
/// is called damaged for that.
#[test]
fn what_it_needs_goes_away() {
    for is_target in [false, true] {
        everywhere(|at| {
            let (outside, id) = Outside::with(small_bundle);
            let asked = outside.whole(&id);
            let gone = match is_target {
                true => outside.to.path().to_path_buf(),
                false => outside.desk.drive.path().to_path_buf(),
            };
            let (steps, away) = (Cell::new(0), gone.with_extension("away"));
            let acting = outside.drives.at_each(|_, _| {
                steps.set(steps.get() + 1);
                if steps.get() == at {
                    pull_out(&gone, &away);
                }
                Ok(())
            });
            let out = outside.takes_with(&acting, &asked);
            let was_gone = away.exists();
            if was_gone {
                match &out.rest {
                    OutRest::Waits(OutWait::TargetGone) => assert!(is_target, "{at}"),
                    OutRest::Waits(OutWait::PlaceGone { place }) => {
                        assert!(!is_target && *place == outside.place, "{at}");
                    }
                    // It had all it needed by then.
                    OutRest::Done => {}
                    rest => panic!("{rest:?} at {at}"),
                }
                fs::rename(&away, &gone).unwrap();
            }
            let done = outside.goes_on(&outside.drives, &asked);
            assert_eq!(done.rest, OutRest::Done, "{at}");
            assert_eq!(done.missing, Missing::default(), "{at}");
            let photos = outside.to.path().join("photos");
            same(&tree(outside.desk.source.path()), &tree(&photos));
            let known = outside.desk.workspace(&outside.drives).known_places();
            assert!(!known.unwrap()[0].checks.wanted, "{at}");
            was_gone
        });
    }
}

/// The drive doesn't come back, and the owner takes what there is.
#[test]
fn a_drive_that_dies_in_the_middle() {
    everywhere(|at| {
        let (outside, id) = Outside::with(small_bundle);
        let asked = outside.whole(&id);
        let (steps, drive) = (Cell::new(0), outside.desk.drive.path().to_path_buf());
        let acting = outside.drives.at_each(|_, _| {
            steps.set(steps.get() + 1);
            if steps.get() == at {
                pull_out(&drive, outside.away());
                if at % 2 == 0 {
                    resume_unwind(Box::new(Killed));
                }
            }
            Ok(())
        });
        let workspace = outside.desk.workspace(&outside.drives);
        let _ = killed(|| outside.takes_with(&acting, &asked));
        if steps.get() < at {
            return false;
        }
        if at % 3 == 0 {
            let lost = workspace.lose_place(&outside.place, "2027-01-02T03:04:05Z");
            lost.unwrap();
        }
        let out = outside.goes_on(&outside.drives, &asked);
        if out.rest != OutRest::Done {
            let gone = OutWait::PlaceGone {
                place: outside.place.clone(),
            };
            assert_eq!(out.rest, OutRest::Waits(gone), "{at}");
            workspace.finish_out(&asked.id).unwrap();
        }
        let out = outside.goes_on(&outside.drives, &asked);
        assert_eq!(out.rest, OutRest::Done, "{at}");
        let source = tree(outside.desk.source.path());
        let missing = outside.missing(&out);
        assert!(missing.iter().all(|(_, why)| *why == NotOut::PlaceGone));
        let missing: HashSet<_> = missing
            .iter()
            .map(|(path, _)| PathBuf::from(path))
            .collect();
        let Some(name) = &out.called else {
            assert_eq!(outside.there(), [""; 0], "{at}");
            return true;
        };
        let mut there = tree(&outside.to.path().join(name));
        let said = there.remove(Path::new("missing.txt"));
        assert_eq!(said.is_some(), !missing.is_empty(), "{at}");
        // Whatever is there is whole, and everything else is named.
        for (path, is) in &source {
            match (there.remove(path), is) {
                (Some(Is::Folder(..)), Is::Folder(..)) => {}
                (Some(there), is) => assert!(there == *is, "{path:?} at {at}"),
                (None, _) => assert!(missing.contains(path), "{path:?} at {at}"),
            }
        }
        assert!(there.is_empty(), "{at}");
        true
    });
}

/// It goes to the Trash while it waits, and what came out of it is all there is.
#[test]
fn a_bundle_that_was_removed_meanwhile() {
    let (outside, id) = Outside::with(small_bundle);
    let asked = outside.whole(&id);
    let (steps, drive) = (Cell::new(0), outside.desk.drive.path().to_path_buf());
    let acting = outside.drives.at_each(|step, _| {
        steps.set(steps.get() + usize::from(step == Step::Noted));
        if steps.get() == 2 && drive.exists() {
            pull_out(&drive, outside.away());
        }
        Ok(())
    });
    let out = outside.takes_with(&acting, &asked);
    assert!(matches!(
        out.rest,
        OutRest::Waits(OutWait::PlaceGone { .. })
    ));
    let journal = outside.desk.journal.folder.path();
    fs::rename(journal.join("bundles").join(&id), journal.join("trash")).unwrap();
    let out = outside.goes_on(&outside.drives, &asked);
    let photos = outside.is_done(&out, &["photos"]);
    assert!(out.done.files > 0 && out.missing.files > 0);
    let missing = outside.missing(&out);
    assert!(missing.iter().all(|(_, why)| *why == NotOut::InTrash));
    assert!(photos.join("missing.txt").exists());
}

/// Somebody takes something of ours while it waits. It's made again, or the
/// owner hears of it.
#[test]
fn somebody_takes_what_came_out() {
    let (outside, id) = Outside::with(small_bundle);
    let source = tree(outside.desk.source.path());
    let waits_at = |asked: &OutAsked, at: usize| {
        let (notes, drive) = (Cell::new(0), outside.desk.drive.path().to_path_buf());
        let acting = outside.drives.at_each(|step, _| {
            notes.set(notes.get() + usize::from(step == Step::Noted));
            if notes.get() == at && drive.exists() {
                pull_out(&drive, outside.away());
            }
            Ok(())
        });
        let out = outside.takes_with(&acting, asked);
        assert!(matches!(
            out.rest,
            OutRest::Waits(OutWait::PlaceGone { .. })
        ));
        fs::rename(outside.away(), &drive).unwrap();
        outside.to.path().join("photos.part")
    };
    for (at, path) in [
        (1, "files/a.txt"),
        (2, "files/film.mov"),
        (3, "files/film.mov"),
        (4, "files/many"),
        (4, "files"),
    ] {
        let asked = outside.whole(&id);
        let part = waits_at(&asked, at);
        let path = part.join(path);
        match path.is_dir() {
            true => fs::remove_dir_all(&path).unwrap(),
            // Not every one is out by then.
            false => drop(fs::remove_file(&path)),
        }
        let out = outside.goes_on(&outside.drives, &asked);
        let photos = outside.is_done(&out, &["photos"]);
        assert_eq!(out.missing, Missing::default(), "{path:?}");
        same(&source, &tree(&photos));
        fs::remove_dir_all(photos).unwrap();
    }
    // All of it.
    let asked = outside.whole(&id);
    let part = waits_at(&asked, 2);
    fs::remove_dir_all(&part).unwrap();
    let out = outside.goes_on(&outside.drives, &asked);
    assert_eq!(out.rest, OutRest::Waits(OutWait::TargetGone));
    let workspace = outside.desk.workspace(&outside.drives);
    workspace.try_out_again(&asked.id).unwrap();
    let out = outside.goes_on(&outside.drives, &asked);
    let photos = outside.is_done(&out, &["photos"]);
    same(&source, &tree(&photos));
    fs::remove_dir_all(photos).unwrap();
    // The result itself, right before it gets its name.
    let asked = outside.whole(&id);
    let inside = outside.to.path().join("photos.part/files");
    let acting = outside.drives.at_each(|step, path| {
        if step == Step::Make && path.ends_with("photos") {
            fs::remove_dir_all(&inside).unwrap();
        }
        Ok(())
    });
    let out = outside.takes_with(&acting, &asked);
    assert!(matches!(out.rest, OutRest::Waits(_)), "{out:?}");
    // Everything comes out once more.
    let out = outside.goes_on(&outside.drives, &asked);
    let photos = outside.is_done(&out, &["photos"]);
    assert_eq!((out.missing, out.done), (Missing::default(), out.of));
    same(&source, &tree(&photos));
}

/// Two names that are one on that disk, or that it doesn't take.
#[test]
fn a_disk_with_other_names() {
    let fill = |desk: &Desk| {
        desk.put("A.jpg", "upper");
        desk.put("a.jpg", "lower");
        desk.put("BUILD", "a file");
        desk.put("build/b.txt", "in a folder");
        desk.put("what?.txt", "one");
        desk.put("what*.txt", "two");
        for (at, name) in ["Photos", "photos", "photos (2)"].iter().enumerate() {
            desk.put(&format!("{name}/a.txt"), format!("{at}"));
            desk.put(&format!("{name}/b.txt"), format!("{at}"));
        }
    };
    // The disk of a Mac or a Windows computer has only one of each.
    if cfg!(not(target_os = "linux")) {
        return;
    }
    everywhere(|at| {
        let (outside, id) = Outside::with(fill);
        let asked = outside.whole(&id);
        let steps = Cell::new(0);
        let folds = |step, path: &Path| {
            steps.set(steps.get() + 1);
            if steps.get() == at {
                resume_unwind(Box::new(Killed));
            }
            let (Step::Make, Some(name)) = (step, path.file_name()) else {
                return Ok(());
            };
            let name = name.to_str().unwrap();
            if name.contains(['?', '*', ':']) {
                return Err(io::ErrorKind::InvalidInput.into());
            }
            let all = fs::read_dir(path.parent().unwrap()).into_iter().flatten();
            let all = all.map(|one| one.unwrap().file_name().into_string().unwrap());
            let mut others = all.filter(|other| other != name);
            match others.any(|other| other.to_lowercase() == name.to_lowercase()) {
                true => Err(io::ErrorKind::AlreadyExists.into()),
                false => Ok(()),
            }
        };
        let acting = outside.drives.at_each(folds);
        let first = killed(|| outside.takes_with(&acting, &asked));
        let out = outside.takes_with(&acting, &asked);
        let photos = outside.is_done(&out, &["photos"]);
        assert_eq!(out.missing, Missing::default());
        let there = tree(&photos);
        let files = |tree: &BTreeMap<PathBuf, Is>| {
            let files = tree.values().filter_map(|is| match is {
                Is::File(contents, ..) => Some(contents.clone()),
                _ => None,
            });
            let mut files: Vec<_> = files.collect();
            files.sort();
            files
        };
        assert_eq!(files(&there), files(&tree(outside.desk.source.path())));
        let lower = there
            .keys()
            .map(|path| path.to_str().unwrap().to_lowercase());
        assert_eq!(lower.collect::<HashSet<_>>().len(), there.len(), "{at}");
        // Both files of a folder stay together.
        for folder in fs::read_dir(&photos).unwrap() {
            let folder = folder.unwrap().path();
            if let (Ok(a), Ok(b)) = (
                fs::read(folder.join("a.txt")),
                fs::read(folder.join("b.txt")),
            ) {
                assert_eq!(a, b);
            }
        }
        assert!(
            outside.renamed(&out).len() >= 4,
            "{:?}",
            outside.renamed(&out)
        );
        first.is_none()
    });
}

/// One that takes no long names, because it keeps them encrypted.
#[test]
fn a_disk_with_short_names() {
    let long = |n: usize| format!("{n} {}", "long ".repeat(35));
    let (outside, id) = Outside::with(|desk| {
        for n in 0..3 {
            desk.put(&format!("{}/{}.txt", long(n), long(n)), format!("{n}"));
        }
        desk.put("a.txt", "a");
    });
    let refuses = outside.drives.at_each(|step, path| {
        let name = path.file_name().unwrap_or_default();
        match matches!(step, Step::Make | Step::Look) && name.len() > 143 {
            true => Err(io::ErrorKind::InvalidFilename.into()),
            false => Ok(()),
        }
    });
    let mut asked = outside.whole(&id);
    asked.name = long(7);
    for n in 0..2 {
        asked.id = new_id().unwrap();
        let out = outside.takes_with(&refuses, &asked);
        assert_eq!((&out.rest, out.missing.files), (&OutRest::Done, 0));
        assert_eq!(outside.there().len(), n + 1);
        let all = tree(&outside.to.path().join(out.called.as_ref().unwrap()));
        let files = all.values().filter(|is| matches!(is, Is::File(..)));
        assert_eq!(files.count(), 4);
        assert_eq!(outside.renamed(&out).len(), 6);
    }
    let mut asked = outside.one(&id, &format!("{}/{}.txt", long(1), long(1)));
    asked.id = new_id().unwrap();
    let out = outside.takes_with(&refuses, &asked);
    assert!(out.called.as_ref().unwrap().ends_with(".txt"), "{out:?}");
}

/// A disk that only gives errors seems to have every name there is. It waits
/// then, and doesn't look for another one forever.
#[test]
fn a_disk_that_doesnt_answer() {
    for is_over in [false, true] {
        let (outside, id) = Outside::with(small_bundle);
        let asked = outside.whole(&id);
        let fails = outside.drives.at_each(|step, path| {
            let is_ours = path.extension().is_some_and(|part| part == "part");
            let to = outside.to.path().canonicalize().unwrap();
            let is_name = step == Step::Look && path.parent() == Some(&to);
            match is_name && is_ours != is_over {
                // The one for a cable that's loose.
                true => Err(io::Error::from_raw_os_error(5)),
                false => Ok(()),
            }
        });
        let out = outside.takes_with(&fails, &asked);
        let code = "cannot_write".to_owned();
        assert_eq!(out.rest, OutRest::Waits(OutWait::Failed { code }));
        let out = outside.goes_on(&outside.drives, &asked);
        let photos = outside.is_done(&out, &["photos"]);
        same(&tree(outside.desk.source.path()), &tree(&photos));
    }
}

/// It waits for room before it writes, and on the journal's own disk it leaves
/// some for the journal.
#[test]
fn where_there_is_no_room() {
    let (outside, id) = Outside::with(small_bundle);
    let source = tree(outside.desk.source.path());
    let asked = outside.whole(&id);
    outside.drives.free.set(100 * KIB as u64);
    let out = outside.takes(&asked);
    let OutRest::Waits(OutWait::TargetFull { free_up }) = out.rest else {
        panic!("{out:?}");
    };
    assert!(free_up > 300 * KIB as u64 && free_up < 1000 * KIB as u64);
    outside.drives.free.set(free_up + 100 * KIB as u64);
    // The journal's own disk can be as full as it likes.
    outside.desk.journal.spare.set(-5);
    let out = outside.goes_on(&outside.drives, &asked);
    same(&source, &tree(&outside.is_done(&out, &["photos"])));

    outside.drives.free.set(1 << 40);
    outside.drives.share.set(Some(true));
    let asked = outside.whole(&id);
    outside
        .desk
        .workspace(&outside.drives)
        .take_out(&asked)
        .unwrap();
    // The drive is on no disk of the journal's, and the folder is.
    let drive = outside.desk.drive.path().to_path_buf();
    let on_it = OnJournalsDisk(&outside.drives, drive);
    for spare in [-5, 0, 1 << 29, 1 << 30] {
        outside.desk.journal.spare.set(spare);
        let out = outside.goes_on(&on_it, &asked);
        let OutRest::Waits(OutWait::NoRoom { free_up }) = out.rest else {
            panic!("{out:?} with {spare}");
        };
        let fits = spare + i64::try_from(free_up).unwrap();
        assert!(fits > 1 << 30 && fits < (1 << 30) + (1 << 20), "{spare}");
    }
    outside.desk.journal.spare.set((1 << 30) + (1 << 20));
    let out = outside.goes_on(&on_it, &asked);
    same(
        &source,
        &tree(&outside.is_done(&out, &["photos", "photos (2)"])),
    );
}

struct OnJournalsDisk<'a>(&'a Drives, PathBuf);

impl Disks for OnJournalsDisk<'_> {
    fn share(&self, one: &Path, _: &Path) -> Option<bool> {
        Some(!one.starts_with(&self.1))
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
}

/// One wrong byte costs what's in that block, and no more.
#[test]
fn a_damaged_piece() {
    let (outside, id) = Outside::with(|desk| {
        for n in 0..100 {
            desk.put(&format!("{n:03}.txt"), noise(n, 5 * KIB));
        }
        desk.put("film.mov", noise(3, 300 * KIB));
    });
    let whole = |path: &PathBuf| fs::read(path).unwrap();
    let pieces: Vec<_> = outside.desk.pieces();
    let (mut lost_small, mut lost_film) = (0, 0);
    for piece in &pieces {
        let was = whole(piece);
        let mut broken = was.clone();
        broken[was.len() / 2] ^= 1;
        fs::write(piece, broken).unwrap();
        let out = outside.takes(&outside.whole(&id));
        let photos = outside.is_done(&out, &["photos"]);
        let missing = outside.missing(&out);
        for (path, why) in &missing {
            assert_eq!(*why, NotOut::Damaged);
            assert!(!photos.join(path).exists(), "{path}");
            match path.as_str() {
                "film.mov" => lost_film += 1,
                _ => lost_small += 1,
            }
        }
        // Everything else is there, and whole.
        let mut there = tree(&photos);
        assert_eq!(
            there.remove(Path::new("missing.txt")).is_some(),
            !missing.is_empty()
        );
        let source = tree(outside.desk.source.path());
        assert_eq!(there.len() + missing.len(), source.len());
        for (path, is) in &there {
            assert!(source[path] == *is, "{path:?}");
        }
        let workspace = outside.desk.workspace(&outside.drives);
        let wanted = workspace.known_places().unwrap()[0].checks.wanted;
        assert_eq!(wanted, !missing.is_empty());
        workspace.stop_check(&outside.place).unwrap();
        fs::write(piece, was).unwrap();
        fs::remove_dir_all(photos).unwrap();
    }
    assert!(lost_film >= 3, "{lost_film}");
    assert!((1..=70).contains(&lost_small), "{lost_small}");

    // One that can't be had at all leaves nothing behind.
    for piece in &pieces {
        fs::write(piece, "nothing of ours").unwrap();
    }
    for path in ["film.mov", "007.txt"] {
        let out = outside.takes(&outside.one(&id, path));
        assert_eq!(
            (out.rest.clone(), out.called.clone()),
            (OutRest::Done, None)
        );
        assert_eq!(outside.missing(&out), [(path.to_owned(), NotOut::Damaged)]);
        assert_eq!(out.missing.files, 1);
        assert_eq!(outside.there(), [""; 0]);
    }
}

/// The blocks of a piece that are damaged, and how much of it is lost with them.
#[test]
fn damaged_next_to_each_other() {
    const BLOCK: usize = 64 << 10;
    let (outside, id) = Outside::with_large_pieces(400);
    let pieces = outside.desk.pieces();
    let size = |piece: &&PathBuf| fs::metadata(piece).unwrap().len();
    let large = pieces.iter().max_by_key(size);
    let (large, was) = (large.unwrap(), fs::read(large.unwrap()).unwrap());
    for blocks in [vec![0], vec![1], vec![0, 1]] {
        let mut broken = was.clone();
        for block in &blocks {
            broken[BLOCK + block * (BLOCK + 16)] ^= 1;
        }
        fs::write(large, &broken).unwrap();
        let out = outside.takes(&outside.whole(&id));
        let photos = outside.is_done(&out, &["photos"]);
        let missing = outside.missing(&out);
        let most = (blocks.len() * BLOCK) / (KIB + KIB / 2) + 2 * blocks.len();
        let lost = missing.len();
        assert!(
            (1..=most).contains(&lost),
            "{lost} of {most} with {blocks:?}"
        );
        let source = tree(outside.desk.source.path());
        let mut there = tree(&photos);
        there.remove(Path::new("missing.txt"));
        assert_eq!(there.len() + missing.len(), source.len());
        assert!(there.iter().all(|(path, is)| source[path] == *is));
        fs::remove_dir_all(photos).unwrap();
    }
}

/// The drive goes when a piece is open already, and the file is in the middle of
/// it. That's not damage.
#[test]
fn gone_with_a_piece_open() {
    let (outside, id) = Outside::with_large_pieces(200);
    let ours = outside.desk.drive.path().join("solstone-archive");
    let away = ours.with_extension("away");
    let goes = outside.drives.at_each(|step, path| {
        if step == Step::Read && path.starts_with(ours.join("pieces")) && !away.exists() {
            let mut piece = fs::read(path).unwrap();
            // That's as far as it was read.
            piece.truncate(70 << 10);
            pull_out(&ours, &away);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, piece).unwrap();
        }
        Ok(())
    });
    let asked = outside.one(&id, "100.txt");
    let out = outside.takes_with(&goes, &asked);
    assert!(away.exists());
    let gone = matches!(out.rest, OutRest::Waits(OutWait::PlaceGone { .. }));
    assert!(gone, "{out:?}");
    fs::remove_dir_all(&ours).unwrap();
    fs::rename(&away, &ours).unwrap();
    let out = outside.goes_on(&outside.drives, &asked);
    let file = outside.is_done(&out, &["100.txt"]);
    assert_eq!(fs::read(file).unwrap(), noise(100, KIB));
    let known = outside
        .desk
        .workspace(&outside.drives)
        .known_places()
        .unwrap();
    assert!(!known[0].checks.wanted);
}

/// The drive is there again before anybody asks for it. What was open stays
/// broken, so it's opened once more.
#[test]
fn away_for_a_moment() {
    let (outside, id) = Outside::with_large_pieces(200);
    let pieces = outside.desk.drive.path().join("solstone-archive/pieces");
    let (kept, reads) = (outside.away(), Cell::new(0));
    let blinks = outside.drives.at_each(|step, path| {
        if step != Step::Read || !path.starts_with(&pieces) {
            return Ok(());
        }
        reads.set(reads.get() + 1);
        if reads.get() == 1 {
            let piece = fs::read(path).unwrap();
            fs::rename(path, &kept).unwrap();
            fs::write(path, &piece[..70 << 10]).unwrap();
        } else if kept.exists() {
            fs::rename(&kept, path).unwrap();
        }
        Ok(())
    });
    let out = outside.takes_with(&blinks, &outside.whole(&id));
    let photos = outside.is_done(&out, &["photos"]);
    assert_eq!(out.missing, Missing::default());
    same(&tree(outside.desk.source.path()), &tree(&photos));
    let workspace = outside.desk.workspace(&outside.drives);
    assert!(!workspace.known_places().unwrap()[0].checks.wanted);
}

/// One block is bad, and a while later the drive is gone for good, all in one
/// piece. What was whole in between stays.
#[test]
fn whole_ones_behind_a_damaged_one() {
    for comes_back in [false, true] {
        let (outside, id) = Outside::with_large_pieces(200);
        let ours = outside.desk.drive.path().join("solstone-archive");
        let (away, was) = (outside.away(), RefCell::new(None));
        let made = Cell::new(0);
        let dies = outside.drives.at_each(|step, path| {
            if step == Step::Read && path.starts_with(ours.join("pieces")) && was.borrow().is_none()
            {
                let whole = fs::read(path).unwrap();
                let mut piece = whole[..170 << 10].to_vec();
                piece[10 << 10] ^= 1;
                fs::write(path, piece).unwrap();
                was.replace(Some((path.to_path_buf(), whole)));
            }
            let is_file = path.extension().is_some_and(|ending| ending == "txt");
            if step == Step::Make && is_file {
                made.set(made.get() + 1);
                if made.get() == 10 {
                    pull_out(&ours, &away);
                }
            }
            Ok(())
        });
        let asked = outside.whole(&id);
        let out = outside.takes_with(&dies, &asked);
        let gone = matches!(out.rest, OutRest::Waits(OutWait::PlaceGone { .. }));
        assert!(gone, "{out:?}");
        let so_far = outside.so_far();
        assert!((10..64).contains(&so_far), "{so_far}");
        assert_eq!(out.done.files, so_far as u64);
        // Another try that gets no further loses none of it.
        let out = outside.goes_on(&outside.drives, &asked);
        let gone = matches!(out.rest, OutRest::Waits(OutWait::PlaceGone { .. }));
        assert!(gone && out.done.files == so_far as u64, "{out:?}");

        if comes_back {
            fs::rename(&away, &ours).unwrap();
            let (path, whole) = was.take().unwrap();
            fs::write(path, whole).unwrap();
        } else {
            let workspace = outside.desk.workspace(&outside.drives);
            workspace.finish_out(&asked.id).unwrap();
        }
        let out = outside.goes_on(&outside.drives, &asked);
        let photos = outside.is_done(&out, &["photos"]);
        let missing = outside.missing(&out);
        let source = tree(outside.desk.source.path());
        let mut there = tree(&photos);
        assert!(there.remove(Path::new("missing.txt")).is_some());
        assert!(there.iter().all(|(path, is)| source[path] == *is));
        assert_eq!(there.len() + missing.len(), source.len());
        let damaged = missing.iter().filter(|(_, why)| *why == NotOut::Damaged);
        let damaged = damaged.count();
        assert!((1..50).contains(&damaged), "{damaged}");
        match comes_back {
            true => assert_eq!(damaged, missing.len()),
            false => assert_eq!(there.len(), so_far),
        }
        // What can't be read never will be. What was left behind may.
        assert_eq!(out.came.contains(&id), comes_back);
    }
}

/// The disk it goes to is away when it's looked whether all of it is there, and
/// its drive never comes back. Nothing that came out is lost for that.
#[test]
fn away_while_its_looked_at() {
    for is_early in [false, true] {
        let mut looks = 0;
        for at in 1.. {
            let (outside, id) = Outside::with(small_bundle);
            let (asked, to) = (outside.whole(&id), outside.to.path().to_path_buf());
            let (drive, away) = (outside.desk.drive.path(), to.with_extension("away"));
            let all = tree(outside.desk.source.path()).len() - 1;
            if is_early {
                let dies = outside.drives.at_each(|step, _| {
                    if step == Step::Noted && !outside.away().exists() && outside.so_far() > 5 {
                        pull_out(drive, outside.away());
                    }
                    Ok(())
                });
                let out = outside.takes_with(&dies, &asked);
                let gone = matches!(out.rest, OutRest::Waits(OutWait::PlaceGone { .. }));
                assert!(gone, "{out:?}");
                let workspace = outside.desk.workspace(&outside.drives);
                workspace.finish_out(&asked.id).unwrap();
            }
            let (before, looked) = (outside.so_far(), Cell::new(0));
            let goes = outside.drives.at_each(|step, _| {
                let is_all = || is_early || outside.so_far() == all;
                if step == Step::Look && !away.exists() && is_all() {
                    looked.set(looked.get() + 1);
                    if looked.get() == at {
                        pull_out(&to, &away);
                    }
                }
                Ok(())
            });
            let out = outside.takes_with(&goes, &asked);
            if !away.exists() {
                assert_eq!(out.rest, OutRest::Done);
                break;
            }
            looks = at;
            let rest = OutRest::Waits(OutWait::TargetGone);
            assert_eq!(out.rest, rest, "{at} {is_early}");
            fs::rename(&away, &to).unwrap();
            if drive.exists() {
                fs::rename(drive, outside.away()).unwrap();
            }
            let out = outside.goes_on(&outside.drives, &asked);
            let photos = outside.is_done(&out, &["photos"]);
            let mut there = tree(&photos);
            let source = tree(outside.desk.source.path());
            if is_early {
                assert!(there.remove(Path::new("missing.txt")).is_some());
                assert!(there.iter().all(|(path, is)| source[path] == *is));
                assert_eq!(out.done.files, before as u64, "{at}");
                assert_eq!(out.missing.files, (all - before) as u64, "{at}");
            } else {
                same(&source, &there);
                assert_eq!(out.missing, Missing::default());
            }
        }
        assert!(looks >= 2, "{looks}");
    }
}

/// One that's in a zip, and the zip can't be had.
#[test]
fn a_file_in_a_damaged_zip() {
    let (outside, id) = Outside::with(|desk| {
        let inner = zip_of(&[("last.txt", b"right at the end")]);
        let files: [(&str, &[u8]); 2] = [("filler.bin", &noise(7, 300 * KIB)), ("in.zip", &inner)];
        desk.put("big.zip", stored_zip_of(&files));
    });
    let asked = outside.one(&id, "last.txt");
    for piece in &outside.desk.pieces() {
        fs::write(piece, "nothing of ours").unwrap();
    }
    let out = outside.takes(&asked);
    assert_eq!(
        (out.rest.clone(), out.called.clone()),
        (OutRest::Done, None)
    );
    let missing = outside.missing(&out);
    assert_eq!(missing, [("last.txt".to_owned(), NotOut::Damaged)]);
    assert_eq!(outside.there(), [""; 0]);
}

/// The same disks, with something that happens when somebody asks for room.
struct AtFree<'a, F>(&'a Drives, F);

impl<F: Fn()> Disks for AtFree<'_, F> {
    fn share(&self, one: &Path, other: &Path) -> Option<bool> {
        self.0.share(one, other)
    }

    fn free(&self, folder: &Path) -> io::Result<u64> {
        self.1();
        self.0.free(folder)
    }

    fn volumes(&self) -> Vec<PathBuf> {
        self.0.volumes()
    }

    fn volume(&self, path: &Path) -> Option<String> {
        self.0.volume(path)
    }
}

/// The disk goes while the file is unpacked. That says nothing of the file.
#[test]
fn a_file_in_a_zip_and_its_disk_goes() {
    let mut went = 0;
    for at in 1.. {
        let (outside, id) = Outside::with(|desk| {
            let inner = zip_of(&[("last.txt", b"right at the end")]);
            desk.put("big.zip", stored_zip_of(&[("in.zip", &inner)]));
        });
        let asked = outside.one(&id, "last.txt");
        let to = outside.to.path().to_path_buf();
        let (away, asks) = (to.with_extension("away"), Cell::new(0));
        let goes = AtFree(&outside.drives, || {
            asks.set(asks.get() + 1);
            if asks.get() == at {
                pull_out(&to, &away);
            }
        });
        let out = outside.takes_with(&goes, &asked);
        let was_there = !away.exists();
        if !was_there {
            went = at;
            assert_eq!(out.rest, OutRest::Waits(OutWait::TargetGone), "{at}");
            fs::rename(&away, &to).unwrap();
        }
        let out = outside.goes_on(&outside.drives, &asked);
        let file = outside.is_done(&out, &["last.txt"]);
        assert_eq!(out.missing, Missing::default(), "{at}");
        assert_eq!(fs::read(file).unwrap(), b"right at the end");
        if was_there {
            break;
        }
    }
    assert!(went >= 4, "{went}");
}

/// What a file is in can be the last one there is. So when that disk says no
/// once, and is fine again right after, it stays, and there's another try.
#[cfg(target_os = "linux")]
#[test]
fn it_says_no_once() {
    for is_early in [false, true] {
        let (outside, id) = Outside::with(|desk| {
            let zip = stored_zip_of(&[("last.txt", b"right at the end")]);
            desk.put("big.zip", zip);
        });
        let asked = outside.one(&id, "last.txt");
        let paths = RefCell::new(Vec::new());
        let refuses = outside.drives.at_each(|step, path| {
            if step == Step::Make && path.ends_with("found") {
                // It takes a number and nothing else, and then it's an error
                // that says nothing about the disk.
                symlink("/proc/self/oom_score_adj", path)?;
            }
            if step == Step::Make {
                paths.borrow_mut().push(path.to_path_buf());
            }
            Ok(())
        });
        let out = outside.takes_with(&refuses, &asked);
        let code = "cannot_write".to_owned();
        assert_eq!(out.rest, OutRest::Waits(OutWait::Failed { code }));
        // It counts that file, and not what it's in.
        assert!(out.done.files == 0 && out.done.bytes <= out.of.bytes);
        let made = |name: &str| {
            let paths = paths.borrow();
            paths.iter().find(|path| path.ends_with(name)).cloned()
        };
        assert!(made("big.zip").unwrap().exists());
        fs::remove_file(made("found").unwrap()).unwrap();
        let workspace = outside.desk.workspace(&outside.drives);
        match is_early {
            true => workspace.finish_out(&asked.id).unwrap(),
            false => workspace.try_out_again(&asked.id).unwrap(),
        }
        let out = outside.goes_on(&outside.drives, &asked);
        let file = outside.is_done(&out, &["last.txt"]);
        assert_eq!(out.missing, Missing::default());
        assert_eq!((out.done.files, out.done.bytes), (1, out.of.bytes));
        assert_eq!(fs::read(file).unwrap(), b"right at the end");
    }
}

/// It waits for room, and its owner makes some by removing the zip that was
/// taken out on the way. Nobody has to stop it for that. They can also end it,
/// with that zip there or not.
#[test]
fn what_it_was_in_is_removed() {
    for (is_early, is_removed) in [(false, true), (true, true), (true, false)] {
        let (outside, id) = Outside::with(|desk| {
            let zip = stored_zip_of(&[("last.txt", b"right at the end")]);
            desk.put("big.zip", zip);
        });
        let asked = outside.one(&id, "last.txt");
        let zip = RefCell::new(None);
        let fills = outside.drives.at_each(|step, path| {
            if step == Step::Make && path.ends_with("big.zip") {
                zip.replace(Some(path.to_path_buf()));
                outside.drives.free.set(0);
            }
            Ok(())
        });
        let out = outside.takes_with(&fills, &asked);
        let waits = matches!(out.rest, OutRest::Waits(OutWait::TargetFull { .. }));
        assert!(waits, "{out:?}");
        assert!(out.done.files == 0 && out.done.bytes <= out.of.bytes);
        if is_removed {
            fs::remove_file(zip.take().unwrap()).unwrap();
            outside.drives.free.set(1 << 40);
        }
        if is_early {
            let workspace = outside.desk.workspace(&outside.drives);
            workspace.finish_out(&asked.id).unwrap();
        }
        let out = outside.goes_on(&outside.drives, &asked);
        if is_early {
            assert!(out.rest == OutRest::Done && outside.there().is_empty());
            let last = ("last.txt".to_owned(), NotOut::EndedEarly);
            assert_eq!(outside.missing(&out), [last]);
            continue;
        }
        let file = outside.is_done(&out, &["last.txt"]);
        assert_eq!(out.missing, Missing::default());
        assert_eq!(fs::read(file).unwrap(), b"right at the end");
    }
}

/// They want it to end while its disk isn't there, and then they want it after
/// all. What they said last goes, so the zip stays while there's no room.
#[test]
fn ended_and_then_not() {
    let (outside, id) = Outside::with(|desk| {
        let zip = stored_zip_of(&[("last.txt", b"right at the end")]);
        desk.put("big.zip", zip);
    });
    let asked = outside.one(&id, "last.txt");
    let fills = outside.drives.at_each(|step, path| {
        if step == Step::Make && path.ends_with("big.zip") {
            outside.drives.free.set(0);
        }
        Ok(())
    });
    let is_full = |out: &Out| matches!(out.rest, OutRest::Waits(OutWait::TargetFull { .. }));
    assert!(is_full(&outside.takes_with(&fills, &asked)));
    let workspace = outside.desk.workspace(&outside.drives);
    let to = outside.to.path();
    let away = to.with_extension("away");
    fs::rename(to, &away).unwrap();
    workspace.finish_out(&asked.id).unwrap();
    let out = outside.goes_on(&outside.drives, &asked);
    assert_eq!(out.rest, OutRest::Waits(OutWait::TargetGone));
    // It's on none of the drives, so it's the computer's own disk.
    assert!(out.asked.to.mount.as_os_str().is_empty() && out.is_target_there);
    fs::rename(&away, to).unwrap();
    assert!(workspace.out(&asked.id).unwrap().is_target_there);
    workspace.try_out_again(&asked.id).unwrap();
    let out = outside.goes_on(&outside.drives, &asked);
    assert!(is_full(&out) && !out.is_target_there);
    outside.drives.free.set(1 << 40);
    workspace.try_out_again(&asked.id).unwrap();
    let out = outside.goes_on(&outside.drives, &asked);
    let file = outside.is_done(&out, &["last.txt"]);
    assert_eq!(out.missing, Missing::default());
    assert_eq!(fs::read(file).unwrap(), b"right at the end");
}

/// Of three bundles, one is there. The others have no folder, and the text
/// counts them right.
#[test]
fn one_bundle_of_three() {
    let (outside, first) = Outside::with(small_bundle);
    fs::remove_dir_all(outside.desk.source.path()).unwrap();
    for piece in outside.desk.pieces() {
        fs::write(piece, "nothing of ours").unwrap();
    }
    outside.desk.put("b.txt", "b");
    let second = outside.saves();
    let bundles = [(first.as_str(), "one"), (second.as_str(), "two")];
    let mut asked = outside.asked(TakeOut::Everything, "all", &bundles);
    asked.not_in.push(NotIn {
        name: "phone".to_owned(),
        why: Behind::OnItsWay,
        place: None,
    });
    let out = outside.takes(&asked);
    let all = outside.is_done(&out, &["all"]);
    let names: Vec<_> = tree(&all).into_keys().collect();
    let wanted = ["missing.txt", "two", "two/b.txt"];
    assert_eq!(names, wanted.map(PathBuf::from));
    assert_eq!(out.came, [second]);
    let said = fs::read_to_string(all.join("missing.txt")).unwrap();
    assert!(said.starts_with("all 1 of "), "{said}");
    assert!(said.contains("\nbundles 1 of 3\n"), "{said}");
    assert!(said.contains("\nphone: OnItsWay\n"), "{said}");
    // The folder of the other one went with its files, so that's said too.
    assert_eq!((out.missing.files, out.missing.folders), (33, 1));
    let many = ("one/many".to_owned(), NotOut::Damaged);
    assert!(outside.missing(&out).contains(&many));
}

/// The drive dies between two of them, and the owner takes what there is.
#[test]
fn ended_after_the_first_of_two() {
    let (outside, first) = Outside::with(small_bundle);
    fs::remove_dir_all(outside.desk.source.path()).unwrap();
    let before = outside.desk.pieces();
    outside.desk.put("b.txt", "b");
    let second = outside.saves();
    let pieces = outside.desk.drive.path().join("solstone-archive/pieces");
    let dies = outside.drives.at_each(|step, path| {
        let is_second = path.starts_with(&pieces) && !before.contains(&path.to_path_buf());
        if step == Step::Read && is_second && !outside.away().exists() {
            fs::rename(outside.desk.drive.path(), outside.away()).unwrap();
        }
        Ok(())
    });
    let bundles = [(first.as_str(), "one"), (second.as_str(), "two")];
    let asked = outside.asked(TakeOut::Everything, "all", &bundles);
    let out = outside.takes_with(&dies, &asked);
    let gone = matches!(out.rest, OutRest::Waits(OutWait::PlaceGone { .. }));
    assert!(gone && out.came.is_empty(), "{out:?}");
    let workspace = outside.desk.workspace(&outside.drives);
    workspace.finish_out(&asked.id).unwrap();
    let out = outside.goes_on(&outside.drives, &asked);
    let all = outside.is_done(&out, &["all"]);
    assert!(all.join("one").exists() && !all.join("two/b.txt").exists());
    assert_eq!((out.missing.files, out.came), (1, vec![first]));
}

/// The disk gets full under it, whatever was said of it before, and the owner
/// hears how much has to go.
#[test]
fn full_in_the_middle() {
    const MIB: u64 = 1 << 20;
    for (is_journals, name) in [(false, "film.mov"), (true, "film.mov"), (false, "010.jpg")] {
        let (outside, id) = Outside::with(|desk| {
            small_bundle(desk);
            desk.put("zz.bin", noise(9, 4 << 20));
        });
        let asked = outside.whole(&id);
        let drive = outside.desk.drive.path().to_path_buf();
        let fills = outside.drives.at_each(|step, path| {
            if step != Step::Make || !path.ends_with(name) {
                return Ok(());
            }
            outside.drives.free.set(1 << 10);
            outside.desk.journal.spare.set((1 << 30) + (1 << 10));
            Err(io::ErrorKind::StorageFull.into())
        });
        let on_it = Full(&fills, is_journals.then_some(drive));
        let wants = |out: Out| match out.rest {
            OutRest::Waits(OutWait::TargetFull { free_up }) if !is_journals => free_up,
            OutRest::Waits(OutWait::NoRoom { free_up }) if is_journals => free_up,
            rest => panic!("{rest:?}"),
        };
        let free_up = wants(outside.takes_with(&on_it, &asked));
        assert!((4 * MIB..6 * MIB).contains(&free_up), "{free_up}");
        // Little has changed, so they hear the same, less what came out.
        outside.drives.free.set(1 << 40);
        outside.desk.journal.spare.set(1 << 40);
        let less = free_up - wants(outside.goes_on(&on_it, &asked));
        assert!(less < MIB / 8, "{name}: {less}");
        outside.drives.free.set((1 << 10) + free_up);
        let spare = (1 << 30) + (1 << 10) + i64::try_from(free_up).unwrap();
        outside.desk.journal.spare.set(spare);
        let out = outside.goes_on(&outside.drives, &asked);
        let photos = outside.is_done(&out, &["photos"]);
        same(&tree(outside.desk.source.path()), &tree(&photos));
    }
}

/// Everything but that drive is on the journal's own disk, when there is one.
struct Full<'a>(&'a dyn Disks, Option<PathBuf>);

impl Disks for Full<'_> {
    fn share(&self, one: &Path, _: &Path) -> Option<bool> {
        let drive = self.1.as_ref();
        Some(drive.is_some_and(|drive| !one.starts_with(drive)))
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

    fn step(&self, step: Step, path: &Path) -> io::Result<()> {
        self.0.step(step, path)
    }
}

/// There's no file with a hole in it, whatever it's given up for, and whenever
/// it ends.
#[test]
fn a_file_too_large_for_that_disk() {
    everywhere(|at| {
        let (outside, id) = Outside::with(small_bundle);
        let asked = outside.whole(&id);
        let (steps, made) = (Cell::new(0), Cell::new(0));
        let acting = outside.drives.at_each(|step, path| {
            steps.set(steps.get() + 1);
            if steps.get() == at {
                resume_unwind(Box::new(Killed));
            }
            if step == Step::Make && path.ends_with("film.mov") {
                made.set(made.get() + 1);
                return Err(io::ErrorKind::FileTooLarge.into());
            }
            Ok(())
        });
        let first = killed(|| outside.takes_with(&acting, &asked));
        let out = outside.takes_with(&acting, &asked);
        let photos = outside.is_done(&out, &["photos"]);
        let missing = outside.missing(&out);
        assert_eq!(missing, [("film.mov".to_owned(), NotOut::TooLargeThere)]);
        assert!(!photos.join("film.mov").exists());
        let mut source = tree(outside.desk.source.path());
        source.remove(Path::new("film.mov"));
        let mut there = tree(&photos);
        assert!(there.remove(Path::new("missing.txt")).is_some());
        same(&source, &there);
        first.is_none()
    });
}

/// Some systems only say that such a disk is full. It isn't, and whatever is
/// short enough still goes there.
#[test]
fn a_disk_that_has_only_short_files() {
    let (outside, id) = Outside::with(|desk| {
        small_bundle(desk);
        desk.put("small.zip", zip_of(&[("long.txt", &[b'a'; 200 * KIB])]));
    });
    let size = 300 * KIB as u64;
    outside.drives.longest.set(Some(size));
    let out = outside.takes(&outside.whole(&id));
    assert_eq!(out.missing, Missing::default());
    fs::remove_dir_all(outside.is_done(&out, &["photos"])).unwrap();

    outside.drives.longest.set(Some(size - 1));
    let out = outside.takes(&outside.whole(&id));
    let photos = outside.is_done(&out, &["photos"]);
    let too_large = |name: &str| [(name.to_owned(), NotOut::TooLargeThere)];
    assert_eq!(outside.missing(&out), too_large("film.mov"));
    let mut source = tree(outside.desk.source.path());
    source.remove(Path::new("film.mov"));
    let mut there = tree(&photos);
    assert!(there.remove(Path::new("missing.txt")).is_some());
    same(&source, &there);
    fs::remove_dir_all(photos).unwrap();

    // One that's taken by itself, and one that's only long once it's unpacked.
    outside.drives.longest.set(Some(200 * KIB as u64 - 1));
    for name in ["film.mov", "long.txt"] {
        let out = outside.takes(&outside.one(&id, name));
        assert_eq!(out.rest, OutRest::Done, "{name}");
        assert_eq!(outside.missing(&out), too_large(name));
        assert!(outside.there().is_empty(), "{name}");
    }
}

/// The owner doesn't want it any more, whenever that is.
#[test]
fn stopped_at_any_step() {
    everywhere(|at| {
        let (outside, id) = Outside::with(small_bundle);
        let asked = outside.whole(&id);
        let steps = Cell::new(0);
        let acting = outside.drives.at_each(|_, _| {
            steps.set(steps.get() + 1);
            match steps.get() == at {
                true => Err(io::ErrorKind::Interrupted.into()),
                false => Ok(()),
            }
        });
        outside.takes_with(&acting, &asked);
        let workspace = outside.desk.workspace(&outside.drives);
        workspace.stop_out(&asked.id).unwrap();
        // Its disk isn't there just then.
        let away = outside.to.path().with_extension("away");
        if at % 2 == 0 {
            fs::rename(outside.to.path(), &away).unwrap();
        }
        let stopped = outside.goes_on(&outside.drives, &asked);
        if at % 2 == 0 {
            fs::rename(&away, outside.to.path()).unwrap();
        }
        match stopped.rest {
            OutRest::Stopped if stopped.part.is_some() => {
                assert!(at % 2 == 0, "{at}");
                let there = outside.there();
                // It had its name by then, and nobody could see that.
                if there.len() > 1 {
                    assert_eq!(there, ["photos", "photos.part"], "{at}");
                    let photos = outside.to.path().join("photos");
                    same(&tree(outside.desk.source.path()), &tree(&photos));
                }
            }
            OutRest::Stopped => assert!(
                outside.there().iter().all(|_| at % 2 == 0),
                "{at}: {:?}",
                outside.there()
            ),
            // It has its name, so it was too late for that.
            _ => {
                assert_eq!(stopped.rest, OutRest::Done, "{at}");
                let photos = outside.to.path().join("photos");
                same(&tree(outside.desk.source.path()), &tree(&photos));
            }
        }
        workspace.forget_out(&asked.id).unwrap();
        assert_eq!(outside.record(&asked).exists(), !stopped.is_over(), "{at}");
        steps.get() >= at
    });
}

/// It waits with everything there but its name, and the owner has had enough.
#[test]
fn stopped_before_it_has_its_name() {
    for is_pulled in [false, true] {
        let (outside, id) = Outside::with(small_bundle);
        let asked = outside.whole(&id);
        let away = outside.to.path().with_extension("away");
        let acting = outside.drives.at_each(|step, path| {
            if !outside.to.path().exists() || !outside.is_result(step, path) {
                return Ok(());
            }
            if is_pulled {
                pull_out(outside.to.path(), &away);
                return Ok(());
            }
            Err(io::ErrorKind::PermissionDenied.into())
        });
        let out = outside.takes_with(&acting, &asked);
        assert!(matches!(out.rest, OutRest::Waits(_)), "{out:?}");
        if is_pulled {
            fs::rename(&away, outside.to.path()).unwrap();
        }
        let workspace = outside.desk.workspace(&outside.drives);
        workspace.stop_out(&asked.id).unwrap();
        let out = outside.goes_on(&outside.drives, &asked);
        assert_eq!((out.rest, out.part), (OutRest::Stopped, None));
        assert_eq!(outside.there(), [""; 0]);
    }
}

/// Nothing is on record before it's safe, and nobody hears that it's done
/// before the last thing is.
#[test]
fn in_that_order() {
    let (outside, id) = Outside::with(all_sorts);
    let asked = outside.whole(&id);
    let (is_open, is_named) = (Cell::new(false), Cell::new(false));
    let acting = outside.drives.at_each(|step, path| {
        match step {
            Step::Make => {
                is_open.set(true);
                is_named.set(is_named.get() || path.ends_with("photos"));
            }
            Step::Synced => is_open.set(false),
            Step::Noted => {
                assert!(!is_open.get());
                let workspace = outside.desk.workspace(&outside.drives);
                let out = workspace.out(&asked.id).unwrap();
                let is_there = outside.there() == ["photos"];
                assert!(out.rest != OutRest::Done || is_there);
            }
            _ => {}
        }
        Ok(())
    });
    let workspace = outside.desk.workspace(&outside.drives);
    workspace.take_out(&asked).unwrap();
    let out = outside.goes_on(&acting, &asked);
    assert!(out.rest == OutRest::Done && is_named.get());
    unlock(&outside.desk);
}

/// What the owner went on without is named, and a folder or a link isn't called
/// a file.
#[test]
fn what_was_never_saved() {
    let (outside, _) = Outside::with(|desk| desk.put("a.txt", "a"));
    let (desk, drives) = (&outside.desk, &outside.drives);
    desk.put("b.txt", "b");
    desk.put("folder/c.txt", "c");
    let id = desk.list(drives);
    fs::remove_file(desk.source.path().join("b.txt")).unwrap();
    let rest = desk.save(drives, &id, &outside.place);
    assert!(rest.is_some());
    let yes = desk.yes(drives, &id);
    assert_eq!(desk.save_without(drives, &id, &outside.place, &yes), None);
    let out = outside.takes(&outside.whole(&id));
    let photos = outside.is_done(&out, &["photos"]);
    assert_eq!(
        outside.missing(&out),
        [("b.txt".to_owned(), NotOut::NotSaved)]
    );
    assert_eq!((out.missing.files, out.missing.all()), (1, 1));
    let said = fs::read_to_string(photos.join("missing.txt")).unwrap();
    assert_eq!(said, "photos 2 of 3\nb.txt: NotSaved\n");
    let missing = desk.workspace(drives).out_missing(&out.asked.id, 0, 10);
    assert_eq!(missing.unwrap()[0].what, What::File);
}

/// Where nothing of it may go.
#[test]
fn where_it_may_not_go() {
    use solstone_core_bundles::NoGoal;
    let (outside, _) = Outside::with(small_bundle);
    let workspace = outside.desk.workspace(&outside.drives);
    let journal = outside.desk.journal.folder.path().canonicalize().unwrap();
    let ours = outside.desk.drive.path().join("solstone-archive");
    for (folder, why) in [
        (journal.clone(), NoGoal::InJournal),
        (journal.join("bundles"), NoGoal::InJournal),
        (ours.clone(), NoGoal::InArchive),
        (ours.join("pieces"), NoGoal::InArchive),
        (outside.to.path().join("nothing"), NoGoal::NotThere),
        (PathBuf::from("somewhere"), NoGoal::NotThere),
    ] {
        assert_eq!(workspace.can_go_to(&folder), Err(why), "{folder:?}");
    }
    // The rest of that drive is fine.
    assert!(workspace.can_go_to(outside.desk.drive.path()).is_ok());
    // However somebody gets there.
    #[cfg(unix)]
    {
        let drive = outside.desk.drive.path().canonicalize().unwrap();
        outside.drives.volumes.replace(vec!["/".into(), drive]);
        let through = |name: &str, to: &Path| {
            let link = outside.to.path().join(name);
            std::os::unix::fs::symlink(to, &link).unwrap();
            link
        };
        let folder = through("one", &ours).join("pieces");
        assert_eq!(workspace.can_go_to(&folder), Err(NoGoal::InArchive));
        let folder = through("two", &journal).join("bundles");
        assert_eq!(workspace.can_go_to(&folder), Err(NoGoal::InJournal));
    }
}

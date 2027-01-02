// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What goes wrong in a rare order.

use std::collections::{BTreeSet, HashMap};
use std::io::Write;

use super::*;
use solstone_core_bundles::RecoverError;

const OTHER_KEY: &str = "0123456789ABCDEFGHJKMNPQRSTVWXYY0123456789ABCDEFGHJKMNPQRSTVWXYY";

impl Desk {
    pub(super) fn ours(&self) -> PathBuf {
        self.drive.path().join("solstone-archive")
    }

    pub(super) fn with_key(key: &str) -> Self {
        let desk = Self::new();
        *desk.journal.key.borrow_mut() = Some(key.to_owned());
        desk
    }

    /// Runs a save, and ends it as a crash would when this says so.
    pub(super) fn cut_off(
        &self,
        drives: &Drives,
        id: &str,
        place: &str,
        when: impl Fn(Step) -> bool,
    ) {
        let acting = drives.at_each(|step, _| match when(step) {
            true => resume_unwind(Box::new(Killed)),
            false => Ok(()),
        });
        assert!(killed(|| self.save(&acting, id, place)).is_none());
    }

    /// A listed bundle with a split file that has some of its parts on the
    /// drive, and nothing else.
    pub(super) fn half_a_film(&self, drives: &Drives, place: &str) -> String {
        self.put("film.mov", noise(3, 500 * KIB));
        let id = self.list(drives);
        let confirmed = Cell::new(0);
        self.cut_off(drives, &id, place, |step| {
            confirmed.set(confirmed.get() + usize::from(step == Step::Confirmed));
            confirmed.get() == 2
        });
        id
    }

    /// The names of the pieces with the list of a save that isn't finished.
    fn list_pieces(&self, id: &str) -> Vec<PathBuf> {
        let files: BTreeSet<_> = confirmed(self, id).into_iter().collect();
        let name = |path: &PathBuf| path.file_name().unwrap().to_str().unwrap().to_owned();
        let mut pieces = self.pieces();
        pieces.retain(|path| !files.contains(&name(path)));
        pieces
    }

    /// The piece that has something with this in its name, or the last part of
    /// it.
    pub(super) fn piece_with(&self, id: &str, name: &str) -> PathBuf {
        self.pieces_with(id, name).pop().unwrap()
    }

    /// All the parts of a split file, as it was saved last.
    fn pieces_with(&self, id: &str, name: &str) -> Vec<PathBuf> {
        let pieces = json_lines(&workspace_file(self, id, "pieces"));
        let of = |line: &serde_json::Value| {
            let holds = line["piece"]["holds"].as_array()?;
            let held = holds.iter().find(|held| held.to_string().contains(name))?;
            Some((
                held["part"]["number"].clone(),
                line["piece"]["name"].clone(),
            ))
        };
        let with: Vec<_> = pieces.iter().filter_map(of).collect();
        let (number, last) = with.last().unwrap();
        let there = self.pieces();
        let path = |piece: &serde_json::Value| {
            let is_it = |path: &&PathBuf| path.to_string_lossy().contains(piece.as_str().unwrap());
            there.iter().find(is_it).unwrap().clone()
        };
        let parts = with.iter().filter(|(of, _)| !of.is_null() && of == number);
        let parts: Vec<_> = parts.map(|(_, piece)| path(piece)).collect();
        if parts.is_empty() {
            return vec![path(last)];
        }
        parts
    }

    pub(super) fn lists_of_keys(&self) -> usize {
        fs::read_dir(self.ours().join("keys")).unwrap().count()
    }
}

pub(super) fn flip(path: &Path, at: usize) {
    let mut bytes = fs::read(path).unwrap();
    bytes[at] ^= 1;
    fs::write(path, bytes).unwrap();
}

fn names(desk: &Desk) -> Vec<PathBuf> {
    desk.pieces()
}

/// Without its source, the parts of a split file are all there is of it.
#[test]
fn a_source_that_goes_away_takes_nothing_with_it() {
    // Its folder is gone, or the computer remembers its names and can't read
    // any of it.
    for remembered in [false, true] {
        let (desk, drives) = (Desk::new(), Drives::new());
        for n in 0..3 {
            desk.put(&format!("{n}.txt"), "small");
        }
        let place = desk.place(&drives);
        let id = desk.half_a_film(&drives, &place);
        let before = names(&desk);
        let (root, away) = (desk.source.path(), tempfile::tempdir().unwrap());
        let away = away.path().join("away");
        let gone = Cell::new(false);
        let acting = drives.at_each(|step, path| {
            if step == Step::Source && path.ends_with("film.mov") && !gone.replace(true) {
                pull_out(root, &away);
                if remembered {
                    fs::rename(&away, root).unwrap();
                }
            }
            match step == Step::Source && gone.get() {
                true => Err(io::Error::other("no")),
                false => Ok(()),
            }
        });
        let rest = desk.save(&acting, &id, &place);
        let wait = match remembered {
            true => Wait::CouldNotRead,
            false => Wait::SourceGone,
        };
        assert_eq!(rest, Some(Rest::Waiting(wait)), "{remembered}");
        for piece in &before {
            assert!(piece.exists(), "{remembered}");
        }
        if !remembered {
            fs::rename(&away, root).unwrap();
        }
        assert_eq!(desk.save(&drives, &id, &place), None);
        assert_eq!(desk.saved(&drives, &id).not_saved, 0);
        desk.assert_saved(&drives, &id, &place);
        assert!(before.iter().all(|piece| piece.exists()));
    }
}

/// One of them went bad, and the source isn't there to make it again.
#[test]
fn the_good_parts_stay_while_a_bad_one_cant_be_made_again() {
    for again in [false, true] {
        let (desk, drives) = (Desk::new(), Drives::new());
        desk.put("film.mov", noise(3, 500 * KIB));
        desk.put("z.txt", "z");
        let place = desk.place(&drives);
        let id = desk.list(&drives);
        // Either all of it was there already, or only a part.
        let confirmed = Cell::new(0);
        desk.cut_off(&drives, &id, &place, |step| {
            confirmed.set(confirmed.get() + usize::from(step == Step::Confirmed));
            step == Step::Recorded || again && confirmed.get() == 3
        });
        let part = json_lines(&workspace_file(&desk, &id, "pieces"));
        let part = part.iter().find(|line| line["piece"]["holds"].is_array());
        let part = part.unwrap()["piece"]["name"].as_str().unwrap().to_owned();
        let before = names(&desk);
        let bad = before
            .iter()
            .find(|path| path.to_string_lossy().contains(&part));
        flip(bad.unwrap(), 50 * KIB);
        let acting = drives.at_each(|step, _| match step {
            Step::Source => Err(io::Error::other("no")),
            _ => Ok(()),
        });
        let rest = desk.save(&acting, &id, &place);
        assert!(matches!(
            rest,
            Some(Rest::Waiting(Wait::CouldNotRead | Wait::NothingSaved))
        ));
        assert!(before.iter().all(|piece| piece.exists()), "{again}");
        assert_eq!(desk.save(&drives, &id, &place), None);
        desk.assert_saved(&drives, &id, &place);
    }
}

/// Some of an old disk can't be read. Everything else is saved first, and
/// trying again doesn't read that a second time.
#[test]
fn whatever_cant_be_read_is_for_its_owner_to_say() {
    use io::ErrorKind::{NotFound, Other, PermissionDenied};
    for (worn, kind) in [(1, Other), (40, PermissionDenied), (99, NotFound)] {
        let (desk, drives) = (Desk::new(), Drives::new());
        for n in 0..100 {
            desk.put(&format!("{n:03}.bin"), noise(n, 100));
        }
        let place = desk.place(&drives);
        let id = desk.list(&drives);
        let lines = json_lines(&workspace_file(&desk, &id, "entries.jsonl"));
        let name = |line: &serde_json::Value| line["path"].as_str().unwrap().to_owned();
        // The first ones, in the order they're listed.
        let names: BTreeSet<_> = lines[..worn].iter().map(name).collect();
        let asked = RefCell::new(BTreeSet::new());
        let acting = drives.at_each(|step, path| {
            let name = path.file_name().unwrap().to_str().unwrap();
            if step != Step::Source {
                return Ok(());
            }
            asked.borrow_mut().insert(name.to_owned());
            match names.contains(name) {
                true => Err(kind.into()),
                false => Ok(()),
            }
        });
        let waits = Some(Rest::Waiting(Wait::CouldNotRead));
        assert_eq!(desk.save(&acting, &id, &place), waits, "{worn}");
        assert_eq!(asked.take().len(), 100);
        let (left, named) = desk.left(&drives, &id);
        assert_eq!(left, worn as u64);
        assert!(
            named
                .iter()
                .all(|(_, why)| *why == Some(Problem::CouldNotRead))
        );
        assert!(
            named.iter().map(|(name, _)| name).eq(lines[..worn]
                .iter()
                .map(name)
                .collect::<Vec<_>>()
                .iter())
        );

        // It's the same list as long as it's the same files.
        let yes = desk.yes(&drives, &id);
        assert_eq!(desk.save(&acting, &id, &place), waits);
        assert_eq!(asked.take(), names);
        assert_eq!(desk.yes(&drives, &id), yes);
        assert_eq!(desk.save_without(&acting, &id, &place, &yes), None);
        let saved = desk.saved(&drives, &id);
        let expected = (100 - worn as u64, worn as u64);
        assert_eq!((saved.files, saved.not_saved), expected);
        let contents = json_lines(&batch_file(&desk, &id, "contents"));
        let without = contents.iter().filter(|line| line["not_saved"] == true);
        assert!(without.map(name).eq(names.iter().cloned()));
        assert!(desk.check(&drives, &place).bad.is_empty());
    }
}

/// The owner goes on without the files they were shown, and no others. It's as
/// many every time here.
#[test]
fn a_yes_is_only_for_the_files_it_was_given_for() {
    let (desk, drives) = (Desk::new(), Drives::new());
    small_bundle(&desk);
    for name in ["a.bin", "b.bin"] {
        desk.put(name, noise(9, 20 * KIB));
    }
    let place = desk.place(&drives);
    let id = desk.list(&drives);
    let worn = |name: &'static str| {
        move |step, path: &Path| match step == Step::Source && path.ends_with(name) {
            true => Err(io::Error::other("no")),
            false => Ok(()),
        }
    };
    let waits = Some(Rest::Waiting(Wait::CouldNotRead));
    // Nothing was shown yet.
    let rest = desk.save_without(&drives.at_each(worn("a.bin")), &id, &place, "");
    assert_eq!(rest, waits);
    let problem = Some(Problem::CouldNotRead);
    let a = (1, vec![("a.bin".to_owned(), problem)]);
    assert_eq!(desk.left(&drives, &id), a);
    let yes = desk.yes(&drives, &id);

    // Its owner says yes to that. By then something else is gone from the
    // drive, and the source can't give it again.
    let pieces = json_lines(&workspace_file(&desk, &id, "pieces"));
    let holds_b = |line: &&serde_json::Value| line["piece"].to_string().contains("b.bin");
    let b = pieces.iter().find(holds_b).unwrap()["piece"]["name"].clone();
    let pieces = desk.pieces();
    let holds_b = |path: &&PathBuf| path.to_string_lossy().contains(b.as_str().unwrap());
    fs::remove_file(pieces.iter().find(holds_b).unwrap()).unwrap();
    let (first, second) = (worn("a.bin"), worn("b.bin"));
    let both = drives.at_each(|step, path| first(step, path).and_then(|()| second(step, path)));
    let b = (1, vec![("b.bin".to_owned(), problem)]);
    for _ in 0..2 {
        assert_eq!(desk.save_without(&both, &id, &place, &yes), waits);
        assert_eq!(desk.left(&drives, &id), b);
    }

    // The yes to the first one stands.
    assert_eq!(desk.save(&drives, &id, &place), None);
    let saved = desk.saved(&drives, &id);
    assert_eq!((saved.files, saved.not_saved), (34, 1));
    let contents = json_lines(&batch_file(&desk, &id, "contents"));
    assert_eq!(line_of(&contents, "a.bin")["not_saved"], true);
    assert!(line_of(&contents, "b.bin")["not_saved"].is_null());
}

/// Two cards from cameras have the same names on them. A yes for one of them
/// says nothing of the other.
#[test]
fn files_with_one_name_arent_one_file() {
    let (desk, drives) = (Desk::new(), Drives::new());
    let place = desk.place(&drives);
    let within = std::env::temp_dir().canonicalize().unwrap();
    let around = tempfile::tempdir_in(within).unwrap();
    let card = |name: &str| {
        let card = around.path().join(name).join("DCIM");
        fs::create_dir_all(&card).unwrap();
        for n in 0..3 {
            fs::write(card.join(format!("{n}.jpg")), format!("{name} {n}")).unwrap();
        }
        card
    };
    let (one, other) = (card("one"), card("other"));
    desk.put("z.txt", "z");
    let given = [one.clone(), other.clone(), desk.source.path().to_path_buf()];
    let bundle = desk.workspace(&drives).add(&given, None, false).unwrap();
    let id = bundle.id;
    let (away, kept) = (around.path().join("away"), around.path().join("kept"));
    fs::rename(&one, &away).unwrap();
    let waits = Some(Rest::Waiting(Wait::SourceGone));
    assert_eq!(desk.save(&drives, &id, &place), waits);
    let named = desk.workspace(&drives).left(&id, 0, 10).unwrap();
    assert_eq!(named.len(), 4);
    let of_one = |file: &Option<String>| Path::new(file.as_ref().unwrap()).starts_with(&one);
    assert!(named.iter().all(|named| of_one(&named.file)));
    let yes = desk.yes(&drives, &id);

    // The other one was put away too, and then what was saved of it is gone.
    fs::rename(&other, &kept).unwrap();
    for piece in desk.pieces() {
        fs::remove_file(piece).unwrap();
    }
    assert_eq!(desk.save_without(&drives, &id, &place, &yes), waits);
    let named = desk.workspace(&drives).left(&id, 0, 10).unwrap();
    assert!(!named.iter().any(|named| of_one(&named.file)));
    fs::rename(&kept, &other).unwrap();
    assert_eq!(desk.save(&drives, &id, &place), None);
    let saved = desk.saved(&drives, &id);
    assert_eq!((saved.files, saved.not_saved), (4, 4));
}

/// A loose cable: a piece doesn't read, twice in a row, and it's fine. The
/// source was put away by then, so this is the only one there is.
#[test]
fn what_reads_badly_once_stays_when_its_the_only_one() {
    for agreed in [false, true] {
        let (desk, drives) = (Desk::new(), Drives::new());
        small_bundle(&desk);
        desk.put("0 gone.txt", "gone");
        let place = desk.place(&drives);
        let id = desk.list(&drives);
        fs::remove_file(desk.source.path().join("0 gone.txt")).unwrap();
        let rest = desk.save(&drives, &id, &place);
        assert_eq!(rest, Some(Rest::Waiting(Wait::CouldNotRead)));
        let yes = desk.yes(&drives, &id);
        let before = desk.pieces();
        let away = desk.drive.path().join("away");
        fs::rename(desk.source.path(), &away).unwrap();
        // Everything is only read again after something went wrong.
        let log = workspace_file(&desk, &id, "pieces");
        let mut log = fs::OpenOptions::new().append(true).open(log).unwrap();
        log.write_all(b"\"again\"\n").unwrap();
        let bad = &before[before.len() / 2];
        let loose = drives.at_each(|step, path| match step == Step::Read && path == bad {
            true => Err(io::Error::other("no")),
            false => Ok(()),
        });
        let rest = match agreed {
            true => desk.save_without(&loose, &id, &place, &yes),
            false => desk.save(&loose, &id, &place),
        };
        assert_eq!(rest, Some(Rest::Waiting(Wait::SourceGone)));
        assert!(before.iter().all(|piece| piece.exists()));
        if agreed {
            // The one that was gone isn't asked about again.
            let (_, names) = desk.left(&drives, &id);
            assert!(names.iter().all(|(name, _)| name != "0 gone.txt"));
            assert_eq!(desk.save(&drives, &id, &place), None);
            let saved = desk.saved(&drives, &id);
            assert_eq!((saved.files, saved.not_saved), (33, 1));
            assert!(before.iter().all(|piece| piece.exists()));
        }
        fs::rename(&away, desk.source.path()).unwrap();
    }
}

/// A piece really is damaged, and one of its files is only there. With the
/// owner's yes to that one, the others are saved again.
#[test]
fn a_bad_piece_goes_once_its_owner_says_so() {
    let (desk, drives) = (Desk::new(), Drives::new());
    small_bundle(&desk);
    let place = desk.place(&drives);
    let id = desk.list(&drives);
    desk.cut_off(&drives, &id, &place, |step| step == Step::Recorded);
    let pieces = json_lines(&workspace_file(&desk, &id, "pieces"));
    let many = pieces
        .iter()
        .find(|line| line["piece"].to_string().contains("many/007.jpg"));
    let many = many.unwrap()["piece"]["name"].as_str().unwrap();
    let before = desk.pieces();
    let bad = before
        .iter()
        .find(|path| path.to_string_lossy().contains(many));
    let bad = bad.unwrap();
    flip(bad, 3 * KIB);
    let root = desk.source.path();
    fs::rename(root.join("many/007.jpg"), root.join("many/moved")).unwrap();
    for _ in 0..2 {
        let rest = desk.save(&drives, &id, &place);
        assert_eq!(rest, Some(Rest::Waiting(Wait::CouldNotRead)));
        assert!(before.iter().all(|piece| piece.exists()));
        let seven = ("many/007.jpg".to_owned(), Some(Problem::CouldNotRead));
        assert_eq!(desk.left(&drives, &id), (1, vec![seven]));
        let saving = desk.workspace(&drives).show(&id).unwrap().saving.unwrap();
        assert_eq!(saving.done.files, 32);
    }
    let yes = desk.yes(&drives, &id);
    assert_eq!(desk.save_without(&drives, &id, &place, &yes), None);
    assert!(!bad.exists());
    let saved = desk.saved(&drives, &id);
    assert_eq!((saved.files, saved.not_saved), (32, 1));
    desk.assert_tidy(&id);
    assert!(desk.check(&drives, &place).bad.is_empty());
}

impl Desk {
    /// Saved, and cut off right before it counts as that.
    fn all_but_done(&self, drives: &Drives, place: &str) -> String {
        let id = self.list(drives);
        self.cut_off(drives, &id, place, |step| step == Step::Recorded);
        id
    }

    /// A yes that's cut off before anything is done with it.
    fn says(&self, drives: &Drives, id: &str, place: &str, yes: &str) {
        let acting = drives.at_each(|step, _| match step {
            Step::Source => resume_unwind(Box::new(Killed)),
            _ => Ok(()),
        });
        assert!(killed(|| self.save_without(&acting, id, place, yes)).is_none());
    }

    /// All of this comes back from the drive as it is now.
    fn has_all_of(&self, id: &str, source: &BTreeMap<PathBuf, Is>) -> bool {
        let (out, back) = self.back();
        assert_eq!(back.not_written, 0);
        let there = tree(&out.path().join(id).join("files"));
        source.iter().all(|(path, is)| match there.get(path) {
            // Its date can be a later one.
            Some(Is::Folder(..)) => matches!(is, Is::Folder(..)),
            there => there == Some(is),
        })
    }
}

/// These pieces don't read, and they're fine.
fn loose(pieces: &[PathBuf]) -> impl Fn(Step, &Path) -> io::Result<()> + '_ {
    |step, path| match step == Step::Read && pieces.iter().any(|piece| piece == path) {
        true => Err(io::Error::other("no")),
        false => Ok(()),
    }
}

/// Whatever goes wrong next, a piece that's removed has nothing that isn't in
/// another one. That's so for a split file with one bad part, too.
#[test]
fn at_no_moment_is_a_file_missing() {
    for all in [true, false] {
        let (desk, drives) = (Desk::new(), Drives::new());
        small_bundle(&desk);
        desk.put("film.mov", noise(3, 500 * KIB));
        let place = desk.place(&drives);
        let id = desk.all_but_done(&drives, &place);
        let (source, before) = (tree(desk.source.path()), desk.pieces());
        let pieces = json_lines(&workspace_file(&desk, &id, "pieces"));
        let is_part = |line: &&serde_json::Value| line["piece"]["holds"][0]["part"].is_object();
        let part = pieces.iter().find(is_part).unwrap()["piece"]["name"].clone();
        let mut bad = before.clone();
        bad.retain(|path| all || path.to_string_lossy().contains(part.as_str().unwrap()));
        assert_eq!(bad.len() == 1, !all);
        let (removed, away) = (Cell::new(0), desk.drive.path().join("away"));
        let loose = loose(&bad);
        let acting = drives.at_each(|step, path| {
            if step == Step::Remove {
                assert!(desk.has_all_of(&id, &source), "{}", removed.get());
                removed.set(removed.get() + 1);
                if removed.get() == 1 {
                    pull_out(desk.source.path(), &away);
                }
            }
            loose(step, path)
        });
        assert_eq!(desk.save(&acting, &id, &place), None);
        fs::rename(&away, desk.source.path()).unwrap();
        // All parts of the film, whichever was bad.
        assert!(removed.get() >= if all { before.len() } else { 4 });
        assert!(!bad.iter().any(|piece| piece.exists()));
        desk.assert_saved(&drives, &id, &place);
    }
}

/// The source opens and reads, and has something else by now. What the drive
/// has could be the only one there is, and it reads well the next time.
#[test]
fn only_the_same_takes_its_place() {
    let longer = |path: &Path| {
        let mut file = File::options().append(true).open(path).unwrap();
        io::Write::write_all(&mut file, b"more").unwrap();
    };
    let zeros = |path: &Path| {
        let length = fs::metadata(path).unwrap().len();
        fs::write(path, vec![0; length as usize]).unwrap();
    };
    let names = ["film.mov", "mail.db", "many/007.jpg", "single.bin"];
    everywhere(|at| {
        let Some(name) = names.get((at - 1) / 5) else {
            return false;
        };
        let (desk, drives) = (Desk::new(), Drives::new());
        small_bundle(&desk);
        desk.put("film.mov", noise(3, 500 * KIB));
        desk.put("mail.db", noise(4, 10 * KIB));
        desk.put("single.bin", noise(5, 90 * KIB));
        let place = desk.place(&drives);
        let id = desk.all_but_done(&drives, &place);
        let (source, before) = (tree(desk.source.path()), desk.pieces());
        let path = desk.source.path().join(name);
        match at % 5 {
            0 => longer(&path),
            1 => zeros(&path),
            2 => fs::write(&path, "").unwrap(),
            3 => fs::write(&path, "f").unwrap(),
            _ => fs::remove_file(&path).unwrap(),
        }
        let why = match at % 5 {
            4 => Problem::CouldNotRead,
            _ => Problem::Changed,
        };
        for _ in 0..2 {
            let rest = desk.save(&drives.at_each(loose(&before)), &id, &place);
            assert_eq!(rest, Some(Rest::Waiting(Wait::CouldNotRead)));
            let named = (1, vec![((*name).to_owned(), Some(why))]);
            assert_eq!(desk.left(&drives, &id), named, "{at}");
        }
        assert!(desk.has_all_of(&id, &source), "{name} {at}");
        assert_eq!(desk.save(&drives, &id, &place), None);
        let saved = desk.saved(&drives, &id);
        assert_eq!((saved.changed, saved.not_saved), (0, 0));
        assert!(desk.has_all_of(&id, &source), "{name} {at}");
        desk.assert_tidy(&id);
        true
    });
}

/// The parts of a film that take the place of others are only as good as one
/// reading of the source. When that went wrong, the next one starts anew.
#[test]
fn one_wrong_reading_isnt_the_last() {
    let (desk, drives) = (Desk::new(), Drives::new());
    small_bundle(&desk);
    desk.put("film.mov", noise(3, 500 * KIB));
    let place = desk.place(&drives);
    let id = desk.all_but_done(&drives, &place);
    let (before, film) = (desk.pieces(), desk.source.path().join("film.mov"));
    let modified = fs::metadata(&film).unwrap().modified().unwrap();
    let set = |at: usize| {
        flip(&film, at);
        let file = File::options().write(true).open(&film).unwrap();
        file.set_modified(modified).unwrap();
    };
    set(40 * KIB);
    let rest = desk.save(&drives.at_each(loose(&before)), &id, &place);
    assert_eq!(rest, Some(Rest::Waiting(Wait::CouldNotRead)));
    let named = vec![("film.mov".to_owned(), Some(Problem::Changed))];
    assert_eq!(desk.left(&drives, &id), (1, named));
    set(40 * KIB);
    assert_eq!(
        desk.save(&drives.at_each(loose(&before)), &id, &place),
        None
    );
    assert!(!before.iter().any(|piece| piece.exists()));
    let saved = desk.saved(&drives, &id);
    assert_eq!((saved.changed, saved.not_saved), (0, 0));
    desk.assert_saved(&drives, &id, &place);
}

/// A piece really is damaged, and what was in it has changed in the source
/// since. Going on takes the ones that are there now, if they hold still.
#[test]
fn going_on_takes_what_there_is_now() {
    // How many times it's written to while it's read.
    for moves in [0, 1, usize::MAX] {
        let (desk, drives) = (Desk::new(), Drives::new());
        small_bundle(&desk);
        desk.put("film.mov", noise(3, 500 * KIB));
        desk.put("mail.db", noise(4, 10 * KIB));
        let place = desk.place(&drives);
        let id = desk.all_but_done(&drives, &place);
        for piece in desk.pieces() {
            flip(&piece, 3 * KIB);
        }
        desk.put("film.mov", noise(7, 480 * KIB));
        desk.put("mail.db", noise(8, 12 * KIB));
        for _ in 0..2 {
            let rest = desk.save(&drives, &id, &place);
            assert_eq!(rest, Some(Rest::Waiting(Wait::CouldNotRead)));
            let why = Some(Problem::Changed);
            let named = ["film.mov", "mail.db"].map(|name| (name.to_owned(), why));
            assert_eq!(desk.left(&drives, &id), (2, named.to_vec()));
        }
        let yes = desk.yes(&drives, &id);
        // It's cut off right after, and what was said still counts.
        desk.says(&drives, &id, &place, &yes);
        let film = desk.source.path().join("film.mov");
        let moved = Cell::new(0);
        let acting = drives.at_each(|step, _| {
            if moved.get() < moves && step == Step::Write {
                moved.set(moved.get() + 1);
                let mut file = File::options().append(true).open(&film).unwrap();
                io::Write::write_all(&mut file, b"more").unwrap();
            }
            Ok(())
        });
        assert_eq!(desk.save(&acting, &id, &place), None);
        let saved = desk.saved(&drives, &id);
        let is = if moves > 1 { (1, 1) } else { (2, 0) };
        assert_eq!((saved.changed, saved.not_saved), is);
        if moves > 1 {
            desk.assert_tidy(&id);
            let contents = json_lines(&batch_file(&desk, &id, "contents"));
            let line = line_of(&contents, "film.mov");
            assert_eq!(
                (&line["not_saved"], &line["problem"]),
                (&true.into(), &"changed".into())
            );
        } else {
            desk.assert_saved(&drives, &id, &place);
        }
    }
}

/// Ten things in one piece that couldn't be read, and then could again. Until
/// then nine were saved as they are now, and the source lost the tenth.
struct TenInOne {
    desk: Desk,
    drives: Drives,
    place: String,
    id: String,
    bad: [PathBuf; 1],
    tenth: (PathBuf, PathBuf),
}

impl TenInOne {
    fn new() -> Self {
        let (desk, drives) = (Desk::new(), Drives::new());
        desk.put("a.txt", "a");
        let root = desk.source.path().to_path_buf();
        for n in 0..10 {
            desk.put(&format!("ten/{n}.db"), noise(n, 3 * KIB));
        }
        let tenth = root.join("ten/9.db");
        fs::set_permissions(&tenth, fs::Permissions::from_mode(0o640)).unwrap();
        dated(&tenth, 1_000_000_000, 123_456_789);
        if cfg!(not(windows)) {
            symlink("9.db", root.join("ten/link")).unwrap();
        }
        fs::create_dir(root.join("ten/none")).unwrap();
        dated(&root.join("ten/none"), -86_400, 5);
        let place = desk.place(&drives);
        let id = desk.all_but_done(&drives, &place);
        let bad = [desk.piece_with(&id, "ten/9.db")];
        assert_eq!(bad[0], desk.piece_with(&id, "ten/0.db"));
        let kept = desk.drive.path().join("kept");
        fs::rename(&tenth, &kept).unwrap();
        for n in 0..10 {
            desk.put(&format!("ten/{n}.db"), noise(50 + n, 4 * KIB));
        }
        let ten = Self {
            tenth: (kept, tenth),
            desk,
            drives,
            place,
            id,
            bad,
        };
        let waits = Some(Rest::Waiting(Wait::CouldNotRead));
        assert_eq!(ten.save(true), waits);
        assert_eq!(ten.desk.left(&ten.drives, &ten.id).0, 10);
        let yes = ten.desk.yes(&ten.drives, &ten.id);
        fs::remove_file(&ten.tenth.1).unwrap();
        let rest = {
            let loose = ten.drives.at_each(loose(&ten.bad));
            ten.desk.save_without(&loose, &ten.id, &ten.place, &yes)
        };
        assert_eq!(rest, waits);
        let why = Some(Problem::CouldNotRead);
        let left = ten.desk.left(&ten.drives, &ten.id);
        assert_eq!(left, (1, vec![("ten/9.db".to_owned(), why)]));
        ten
    }

    fn save(&self, is_bad: bool) -> Option<Rest> {
        let loose = self.drives.at_each(loose(&self.bad));
        match is_bad {
            true => self.desk.save(&loose, &self.id, &self.place),
            false => self.desk.save(&self.drives, &self.id, &self.place),
        }
    }

    /// Everything is there once, and as the list says it is.
    fn is_right(&self) {
        let saved = self.desk.saved(&self.drives, &self.id);
        assert_eq!((saved.changed, saved.not_saved), (9, 0));
        assert!(!self.bad[0].exists());
        // The folder it's in was looked at with it, and without.
        fs::rename(&self.tenth.0, &self.tenth.1).unwrap();
        let (out, back) = self.desk.back();
        assert_eq!((back.missing, back.files), (0, saved.files));
        let mut back = tree(&out.path().join(&self.id).join("files"));
        let mut source = tree(self.desk.source.path());
        for all in [&mut back, &mut source] {
            all.remove(Path::new("ten"));
        }
        same(&source, &back);
        self.desk.assert_tidy(&self.id);
    }
}

#[test]
fn nothing_is_there_twice() {
    let ten = TenInOne::new();
    assert_eq!(ten.save(false), None);
    ten.is_right();
}

/// It's cut off at any step of that, and then the piece reads well again, or
/// doesn't and then does.
#[test]
fn nothing_is_there_twice_wherever_it_was_cut_off() {
    everywhere(|at| {
        let ten = TenInOne::new();
        let steps = Cell::new(0);
        let acting = ten.drives.at_each(|_, _| {
            steps.set(steps.get() + 1);
            match steps.get() == at {
                true => resume_unwind(Box::new(Killed)),
                false => Ok(()),
            }
        });
        if killed(|| ten.desk.save(&acting, &ten.id, &ten.place)).is_some() {
            ten.is_right();
            return false;
        }
        let loose = ten.drives.at_each(loose(&ten.bad));
        let again: [&dyn Disks; 2] = [&loose, &ten.drives];
        for drives in &again[at % 2..] {
            match ten.desk.workspace(*drives).save_to(&ten.id, &ten.place) {
                // By now it's in another piece, or it still waits for this one.
                Ok(()) => {}
                Err(WorkError::AlreadySaved | WorkError::NoSuchBundle) => {}
                Err(error) => panic!("{error} at {at}"),
            }
        }
        assert_eq!(ten.desk.rests(&ten.drives, &ten.id), None, "{at}");
        ten.is_right();
        true
    });
}

/// It read well a moment ago, and doesn't when something is needed of it.
#[test]
fn a_piece_that_goes_bad_right_then() {
    let ten = TenInOne::new();
    let read = Cell::new(0);
    let once = ten.drives.at_each(|step, path| {
        if step == Step::Read && path == ten.bad[0] {
            read.set(read.get() + 1);
        }
        match step == Step::Read && path == ten.bad[0] && read.get() > 1 {
            true => Err(io::Error::other("no")),
            false => Ok(()),
        }
    });
    let rest = ten.desk.save(&once, &ten.id, &ten.place);
    assert_eq!(rest, Some(Rest::Waiting(Wait::CouldNotRead)));
    assert_eq!((read.get(), ten.bad[0].exists()), (3, true));
    assert_eq!(ten.save(false), None);
    ten.is_right();
}

/// There's nothing else in the bundle. The owner can still take it as it is
/// now, and if it doesn't hold still then, that can be said again.
#[test]
fn all_there_is_has_changed() {
    let (desk, drives) = (Desk::new(), Drives::new());
    desk.put("film.mov", noise(3, 500 * KIB));
    let place = desk.place(&drives);
    let id = desk.all_but_done(&drives, &place);
    let before = desk.pieces();
    for piece in &before {
        flip(piece, 3 * KIB);
    }
    desk.put("film.mov", noise(7, 480 * KIB));
    let film = desk.source.path().join("film.mov");
    let moving = drives.at_each(|step, _| {
        if step == Step::Write {
            let mut file = File::options().append(true).open(&film)?;
            io::Write::write_all(&mut file, b"more")?;
        }
        Ok(())
    });
    let waits = Some(Rest::Waiting(Wait::CouldNotRead));
    assert_eq!(desk.save(&drives, &id, &place), waits);
    for _ in 0..2 {
        let yes = desk.yes(&drives, &id);
        assert_eq!(desk.save_without(&moving, &id, &place, &yes), waits);
        assert!(before.iter().all(|piece| piece.exists()));
    }
    let yes = desk.yes(&drives, &id);
    assert_eq!(desk.save_without(&drives, &id, &place, &yes), None);
    let saved = desk.saved(&drives, &id);
    assert_eq!((saved.files, saved.changed, saved.not_saved), (1, 1, 0));
    desk.assert_saved(&drives, &id, &place);
}

/// It's read again, so it needs room like any other.
#[test]
fn what_is_taken_as_it_is_now_takes_room() {
    let (desk, drives) = (Desk::new(), Drives::new());
    desk.put("a.txt", "a");
    desk.put("film.mov", noise(3, 900 * KIB));
    let place = desk.place(&drives);
    let id = desk.list(&drives);
    desk.put("film.mov", noise(7, 900 * KIB));
    let film = desk.source.path().join("film.mov");
    let moving = drives.at_each(|step, _| {
        if step == Step::Write {
            let mut file = File::options().append(true).open(&film)?;
            io::Write::write_all(&mut file, b"more")?;
        }
        Ok(())
    });
    let rest = desk.save(&moving, &id, &place);
    assert_eq!(rest, Some(Rest::Waiting(Wait::CouldNotRead)));
    let why = Some(Problem::Changed);
    assert_eq!(
        desk.left(&drives, &id),
        (1, vec![("film.mov".to_owned(), why)])
    );
    let yes = desk.yes(&drives, &id);
    let mut lists = fs::read_dir(desk.ours().join("keys")).unwrap();
    fs::remove_file(lists.next().unwrap().unwrap().path()).unwrap();
    drives.free.set(500 * KIB as u64);
    let full = drives.at_each(|step, _| match step {
        Step::Write => Err(io::ErrorKind::StorageFull.into()),
        _ => Ok(()),
    });
    let rest = desk.save_without(&full, &id, &place, &yes);
    let Some(Rest::Waiting(Wait::PlaceFull { free_up })) = rest else {
        panic!("{rest:?}")
    };
    assert!(free_up > 400 * KIB as u64, "{free_up}");
}

/// Two yeses, each for something else, and together they're for all there is.
/// Nothing is removed for that.
#[test]
fn two_yeses_arent_one_to_everything() {
    let (desk, drives) = (Desk::new(), Drives::new());
    desk.put("a.bin", noise(1, 60 * KIB));
    desk.put("b.bin", noise(2, 60 * KIB));
    let place = desk.place(&drives);
    let id = desk.all_but_done(&drives, &place);
    let (before, away) = (desk.pieces(), desk.drive.path().join("away"));
    fs::rename(desk.source.path(), &away).unwrap();
    let mut yes = String::new();
    for name in ["a.bin", "b.bin"] {
        let bad = [desk.piece_with(&id, name)];
        let rest = desk.save_without(&drives.at_each(loose(&bad)), &id, &place, &yes);
        assert_eq!(rest, Some(Rest::Waiting(Wait::SourceGone)), "{name}");
        let saving = desk.workspace(&drives).show(&id).unwrap().saving;
        yes = saving.unwrap().left.unwrap().id.unwrap();
        // Something went wrong on the drive, so all of it is read again.
        let log = desk.journal.folder.path().join("bundles/.workspace");
        let log = log.join(&id).join("pieces");
        let mut log = File::options().append(true).open(log).unwrap();
        io::Write::write_all(&mut log, b"\"again\"\n").unwrap();
    }
    let rest = desk.save_without(&drives.at_each(loose(&before)), &id, &place, &yes);
    assert_eq!(rest, Some(Rest::Waiting(Wait::NothingSaved)));
    assert!(before.iter().all(|piece| piece.exists()));
    // The cable sits right again.
    assert_eq!(desk.save(&drives, &id, &place), None);
    fs::rename(&away, desk.source.path()).unwrap();
    assert_eq!(desk.saved(&drives, &id).not_saved, 0);
    desk.assert_saved(&drives, &id, &place);
}

/// The drive itself says that it doesn't have a piece any more. There's
/// nothing to keep then, and a file that has changed is saved as it is now.
#[test]
fn what_the_drive_lost_is_saved_as_it_is_now() {
    let (desk, drives) = (Desk::new(), Drives::new());
    small_bundle(&desk);
    desk.put("film.mov", noise(3, 500 * KIB));
    let place = desk.place(&drives);
    let id = desk.all_but_done(&drives, &place);
    desk.put("film.mov", noise(6, 400 * KIB));
    desk.put("many/007.jpg", "another");
    let pieces = json_lines(&workspace_file(&desk, &id, "pieces"));
    for name in ["film.mov", "many/007.jpg"] {
        let holds = |line: &&serde_json::Value| line["piece"].to_string().contains(name);
        let piece = pieces.iter().find(holds).unwrap()["piece"]["name"].clone();
        let is_it = |path: &PathBuf| path.to_string_lossy().contains(piece.as_str().unwrap());
        fs::remove_file(desk.pieces().into_iter().find(is_it).unwrap()).unwrap();
    }
    assert_eq!(desk.save(&drives, &id, &place), None);
    assert_eq!(desk.saved(&drives, &id).changed, 2);
    desk.assert_saved(&drives, &id, &place);
}

/// All that was saved is in one piece that doesn't read, and the source is
/// away. Going on without it would leave nothing.
#[test]
fn the_only_piece_there_is_isnt_given_up() {
    let (desk, drives) = (Desk::new(), Drives::new());
    for n in 0..10 {
        desk.put(&format!("{n}.txt"), format!("{n}"));
    }
    let place = desk.place(&drives);
    let id = desk.all_but_done(&drives, &place);
    let (before, away) = (desk.pieces(), desk.drive.path().join("away"));
    fs::rename(desk.source.path(), &away).unwrap();
    let loose = drives.at_each(loose(&before));
    for yes in ["", "000000000000"] {
        let rest = desk.save_without(&loose, &id, &place, yes);
        assert_eq!(rest, Some(Rest::Waiting(Wait::SourceGone)));
        let left = desk.workspace(&drives).show(&id).unwrap().saving.unwrap();
        let left = left.left.unwrap();
        assert_eq!((left.id, left.count), (None, 10));
    }
    assert_eq!(desk.save(&drives, &id, &place), None);
    fs::rename(&away, desk.source.path()).unwrap();
    desk.assert_saved(&drives, &id, &place);
}

/// Replacing pieces is cut off, wherever that is, and the old ones read well
/// again after that. Nothing is there twice in the end, and nothing of the
/// source is needed for that.
#[test]
fn replacing_can_stop_anywhere() {
    everywhere(|at| {
        let (desk, drives) = (Desk::new(), Drives::new());
        desk.put("a.txt", "a");
        desk.put("b/film.mov", noise(3, 300 * KIB));
        desk.put("c.bin", noise(4, 10 * KIB));
        if cfg!(not(windows)) {
            symlink("a.txt", desk.source.path().join("link")).unwrap();
        }
        let place = desk.place(&drives);
        let id = desk.all_but_done(&drives, &place);
        let (source, before) = (tree(desk.source.path()), desk.pieces());
        let (steps, loose) = (Cell::new(0), loose(&before));
        let acting = drives.at_each(|step, path| {
            steps.set(steps.get() + 1);
            if steps.get() == at {
                resume_unwind(Box::new(Killed));
            }
            loose(step, path)
        });
        let done = killed(|| desk.save(&acting, &id, &place));
        if done.is_none() {
            assert!(desk.has_all_of(&id, &source), "{at}");
            let away = desk.drive.path().join("away");
            fs::rename(desk.source.path(), &away).unwrap();
            match desk.workspace(&drives).save_to(&id, &place) {
                Ok(()) | Err(WorkError::AlreadySaved | WorkError::NoSuchBundle) => {}
                Err(error) => panic!("{error} at {at}"),
            }
            fs::rename(&away, desk.source.path()).unwrap();
        }
        desk.assert_saved(&drives, &id, &place);
        done.is_none()
    });
}

/// The owner goes on without what a bad piece has, and by then it reads well.
/// So nothing is missing.
#[test]
fn a_yes_takes_nothing_that_is_there() {
    let (desk, drives) = (Desk::new(), Drives::new());
    small_bundle(&desk);
    let place = desk.place(&drives);
    let id = desk.all_but_done(&drives, &place);
    let away = desk.drive.path().join("away");
    let bad = [desk.piece_with(&id, "many/003.jpg")];
    fs::rename(desk.source.path(), &away).unwrap();
    let rest = desk.save(&drives.at_each(loose(&bad)), &id, &place);
    assert_eq!(rest, Some(Rest::Waiting(Wait::SourceGone)));
    let yes = desk.yes(&drives, &id);
    let broken = drives.at_each(|step, _| match step {
        Step::Recorded => Err(io::Error::other("no")),
        _ => Ok(()),
    });
    let saved = desk.workspace(&broken).save_without(&id, &place, &yes);
    assert!(saved.is_err());
    let saving = desk.workspace(&drives).show(&id).unwrap().saving.unwrap();
    assert_eq!((saving.done.files, saving.done.not_saved), (33, 0));
    assert_eq!(desk.save(&drives, &id, &place), None);
    fs::rename(&away, desk.source.path()).unwrap();
    let saved = desk.saved(&drives, &id);
    assert_eq!((saved.files, saved.not_saved), (33, 0));
    desk.assert_saved(&drives, &id, &place);
}

/// What the owner goes on without stays that way when it's stopped half way,
/// and only the rest is asked about again.
#[test]
fn a_yes_that_was_stopped_is_half_of_one() {
    let (desk, drives) = (Desk::new(), Drives::new());
    desk.put("a.txt", "a");
    desk.put("film.mov", noise(3, 500 * KIB));
    desk.put("z.txt", "z");
    let place = desk.place(&drives);
    let id = desk.list(&drives);
    let confirmed = Cell::new(0);
    desk.cut_off(&drives, &id, &place, |step| {
        confirmed.set(confirmed.get() + usize::from(step == Step::Confirmed));
        confirmed.get() == 3
    });
    for name in ["film.mov", "z.txt"] {
        fs::remove_file(desk.source.path().join(name)).unwrap();
    }
    let waits = Some(Rest::Waiting(Wait::CouldNotRead));
    assert_eq!(desk.save(&drives, &id, &place), waits);
    assert_eq!(desk.left(&drives, &id).0, 2);
    let yes = desk.yes(&drives, &id);
    let stop = Arc::new(AtomicBool::new(false));
    let acting = drives.at_each(|step, _| {
        stop.fetch_or(step == Step::Remove, Ordering::Relaxed);
        Ok(())
    });
    let workspace = desk.stopping(&acting, stop.clone());
    workspace.save_without(&id, &place, &yes).unwrap();
    let paused = Some(Rest::Paused(Pause::Stopped));
    assert_eq!(desk.rests(&drives, &id), paused);
    assert_eq!(desk.save_without(&drives, &id, &place, "no"), waits);
    let z = ("z.txt".to_owned(), Some(Problem::CouldNotRead));
    assert_eq!(desk.left(&drives, &id), (1, vec![z]));
    let yes = desk.yes(&drives, &id);
    assert_eq!(desk.save_without(&drives, &id, &place, &yes), None);
    let saved = desk.saved(&drives, &id);
    assert_eq!((saved.files, saved.not_saved), (1, 2));
    desk.assert_tidy(&id);
}

/// What the owner goes on without isn't tried any more, and doesn't need any
/// room, even when it could be read again by then.
#[test]
fn a_file_left_out_takes_no_room() {
    let (desk, drives) = (Desk::new(), Drives::new());
    desk.put("a.txt", "a");
    desk.put("film.mov", noise(3, 900 * KIB));
    let place = desk.place(&drives);
    let id = desk.list(&drives);
    fs::remove_file(desk.source.path().join("film.mov")).unwrap();
    let rest = desk.save(&drives, &id, &place);
    assert_eq!(rest, Some(Rest::Waiting(Wait::CouldNotRead)));
    let yes = desk.yes(&drives, &id);
    drives.free.set(500 * KIB as u64);
    desk.put("film.mov", noise(3, 900 * KIB));
    // Not even when there's no room for a list of keys.
    let mut lists = fs::read_dir(desk.ours().join("keys")).unwrap();
    fs::remove_file(lists.next().unwrap().unwrap().path()).unwrap();
    let full = drives.at_each(|step, _| match step {
        Step::Write => Err(io::ErrorKind::StorageFull.into()),
        _ => Ok(()),
    });
    let rest = desk.save_without(&full, &id, &place, &yes);
    let free_up = 1;
    assert_eq!(rest, Some(Rest::Waiting(Wait::PlaceFull { free_up })));
    assert_eq!(desk.save_without(&drives, &id, &place, &yes), None);
    let saved = desk.saved(&drives, &id);
    assert_eq!((saved.files, saved.not_saved), (1, 1));
}

/// Somebody else's folder on an old disk didn't open when it was listed, so
/// nothing says what's in it.
#[cfg(unix)]
#[test]
fn a_folder_that_didnt_open_is_asked_about_first() {
    use std::os::unix::fs::PermissionsExt;
    let (desk, drives) = (Desk::new(), Drives::new());
    desk.put("a.txt", "a");
    desk.put("photos/1.jpg", "one");
    let place = desk.place(&drives);
    let photos = desk.source.path().join("photos");
    let set = |mode| fs::set_permissions(&photos, PermissionsExt::from_mode(mode)).unwrap();
    set(0);
    if fs::read_dir(&photos).is_ok() {
        // Nothing is closed to whoever runs this.
        return;
    }
    let id = desk.list(&drives);
    set(0o755);
    let named = (1, vec![("photos".to_owned(), Some(Problem::CouldNotRead))]);
    for _ in 0..2 {
        let rest = desk.save(&drives, &id, &place);
        assert_eq!(rest, Some(Rest::Waiting(Wait::FoldersClosed)));
        assert_eq!(desk.left(&drives, &id), named);
        assert!(desk.pieces().is_empty());
    }
    let yes = desk.yes(&drives, &id);
    assert_eq!(desk.save_without(&drives, &id, &place, &yes), None);
    let saved = desk.saved(&drives, &id);
    assert_eq!((saved.files, saved.not_saved), (1, 1));
    let contents = json_lines(&batch_file(&desk, &id, "contents"));
    assert_eq!(line_of(&contents, "photos")["not_saved"], true);
}

/// Every drive has some of these, and nobody could say anything about them.
#[cfg(unix)]
#[test]
fn a_systems_own_folder_isnt_asked_about() {
    use std::os::unix::fs::PermissionsExt;
    let (desk, drives) = (Desk::new(), Drives::new());
    desk.put("a.txt", "a");
    let names = ["lost+found", "System Volume Information"];
    let folders = names.map(|name| desk.source.path().join(name));
    let set = |mode| {
        for folder in &folders {
            fs::set_permissions(folder, PermissionsExt::from_mode(mode)).unwrap();
        }
    };
    folders
        .iter()
        .for_each(|folder| fs::create_dir(folder).unwrap());
    let place = desk.place(&drives);
    set(0);
    if fs::read_dir(&folders[0]).is_ok() {
        set(0o755);
        return;
    }
    let id = desk.list(&drives);
    assert_eq!(desk.save(&drives, &id, &place), None);
    set(0o755);
    let saved = desk.saved(&drives, &id);
    assert_eq!((saved.files, saved.not_saved), (1, 0));
    // It's still said that they were there.
    let contents = json_lines(&batch_file(&desk, &id, "contents"));
    assert_eq!(line_of(&contents, "lost+found")["problem"], "systems_own");
}

/// Several things in one bundle, and one of them is away. The others are saved
/// first, whether the system says it's gone or only nothing in it opens.
#[test]
fn one_that_is_away_holds_up_nothing_else() {
    for (n, listed) in [false, true, false, true].into_iter().enumerate() {
        let (desk, drives) = (Desk::new(), Drives::new());
        let place = desk.place(&drives);
        let within = std::env::temp_dir().canonicalize().unwrap();
        let around = tempfile::tempdir_in(within).unwrap();
        let (one, away) = (around.path().join("one"), around.path().join("away"));
        fs::create_dir(&one).unwrap();
        fs::write(one.join("a.bin"), noise(1, 20 * KIB)).unwrap();
        fs::write(one.join("film.mov"), noise(3, 500 * KIB)).unwrap();
        if cfg!(not(windows)) {
            symlink("a.bin", one.join("z link")).unwrap();
        }
        for n in 0..40 {
            desk.put(&format!("{n:02}.txt"), "here");
        }
        // A single file too, that goes with it.
        let single = around.path().join("single.txt");
        fs::write(&single, "single").unwrap();
        let given = [
            one.clone(),
            single.clone(),
            desk.source.path().to_path_buf(),
        ];
        let bundle = desk.workspace(&drives).add(&given, None, false).unwrap();
        assert_eq!(bundle.rest, Rest::Listed);
        let id = bundle.id;

        // It was gone from the start, or half of the film was saved.
        let mut before = Vec::new();
        if n > 1 {
            let confirmed = Cell::new(0);
            desk.cut_off(&drives, &id, &place, |step| {
                confirmed.set(confirmed.get() + usize::from(step == Step::Confirmed));
                confirmed.get() == 4
            });
            before = names(&desk);
        }
        if !listed {
            fs::rename(&one, &away).unwrap();
        }
        fs::rename(&single, around.path().join("kept")).unwrap();
        let dead = drives.at_each(|step, path| match step {
            Step::Source if path.starts_with(&one) => {
                // There's nothing to ask what isn't there.
                assert!(listed, "{n}");
                Err(io::Error::other("no"))
            }
            _ => Ok(()),
        });
        for _ in 0..2 {
            let rest = desk.save(&dead, &id, &place);
            assert_eq!(rest, Some(Rest::Waiting(Wait::SourceGone)), "{n}");
            let done = desk.workspace(&drives).show(&id).unwrap();
            let done = done.saving.unwrap().done;
            assert!(done.files >= 40 && done.not_saved == 0, "{n}");
            // The film, the link and the single one, `a.bin` when none of it
            // was saved before, and the folder too when it's gone.
            let left = [5, 4, 3, 3][n] - u64::from(cfg!(windows));
            assert_eq!(desk.left(&drives, &id).0, left, "{n}");
            assert!(before.iter().all(|piece| piece.exists()), "{n}");
        }

        if !listed {
            fs::rename(&away, &one).unwrap();
        }
        // The single one never comes back, and its owner knows why.
        let rest = desk.save(&drives, &id, &place);
        assert_eq!(rest, Some(Rest::Waiting(Wait::SourceGone)), "{n}");
        assert_eq!(
            desk.left(&drives, &id),
            (1, vec![("single.txt".to_owned(), None)])
        );
        let yes = desk.yes(&drives, &id);
        assert_eq!(desk.save_without(&drives, &id, &place, &yes), None);
        let saved = desk.saved(&drives, &id);
        assert_eq!((saved.files, saved.not_saved), (42, 1));
    }
}

/// The folder a drive was mounted over is still there when the drive isn't, and
/// it's empty.
#[test]
fn an_empty_folder_isnt_the_drive_that_was_there() {
    let (desk, drives) = (Desk::new(), Drives::new());
    for name in ["b.txt", "drive/a.txt", "drive/empty/c.txt"] {
        desk.put(name, name);
    }
    let place = desk.place(&drives);
    let id = desk.list(&drives);
    let (file, drive) = (
        workspace_file(&desk, &id, "job.json"),
        desk.source.path().join("drive"),
    );
    let job = fs::read_to_string(&file).unwrap();
    let mut job: serde_json::Value = serde_json::from_str(&job).unwrap();
    job["drives"] = serde_json::json!([drive]);
    fs::write(&file, job.to_string()).unwrap();
    fs::remove_dir_all(&drive).unwrap();
    fs::create_dir(&drive).unwrap();

    let rest = desk.save(&drives, &id, &place);
    assert_eq!(rest, Some(Rest::Waiting(Wait::SourceGone)));
    let (left, names) = desk.left(&drives, &id);
    assert_eq!(left, 4);
    assert!(
        names
            .iter()
            .all(|(name, why)| name.starts_with("drive") && why.is_none())
    );
}

/// Only an empty folder is left to be saved. It has a date, and without its
/// drive it would come back with another one.
#[test]
fn a_folder_waits_for_its_drive_too() {
    let (desk, drives) = (Desk::new(), Drives::new());
    desk.put("a.bin", noise(1, 20 * KIB));
    let (root, away) = (desk.source.path(), desk.drive.path().join("away"));
    fs::create_dir(root.join("b")).unwrap();
    let place = desk.place(&drives);
    let id = desk.list(&drives);
    let first = Cell::new(true);
    let acting = drives.at_each(|step, _| {
        if step == Step::Confirmed && first.replace(false) {
            pull_out(root, &away);
        }
        Ok(())
    });
    let rest = desk.save(&acting, &id, &place);
    assert_eq!(rest, Some(Rest::Waiting(Wait::SourceGone)));
    assert_eq!(desk.left(&drives, &id), (1, vec![("b".to_owned(), None)]));
    fs::rename(&away, root).unwrap();
    assert_eq!(desk.save(&drives, &id, &place), None);
    desk.assert_saved(&drives, &id, &place);
}

/// An old disk that dies for good half way. What came off it isn't lost.
#[test]
fn a_source_that_never_comes_back() {
    let (desk, drives) = (Desk::new(), Drives::new());
    small_bundle(&desk);
    let place = desk.place(&drives);
    let id = desk.half_a_film(&drives, &place);
    fs::remove_dir_all(desk.source.path()).unwrap();
    let rest = desk.save(&drives, &id, &place);
    assert_eq!(rest, Some(Rest::Waiting(Wait::SourceGone)));
    let (left, _) = desk.left(&drives, &id);
    let done = desk.workspace(&drives).show(&id).unwrap().saving.unwrap();
    let yes = desk.yes(&drives, &id);
    assert_eq!(desk.save_without(&drives, &id, &place, &yes), None);
    let saved = desk.saved(&drives, &id);
    assert_eq!((saved.files, saved.not_saved), (done.done.files, left));
    // Half a film isn't one.
    desk.assert_tidy(&id);
    let (_, back) = desk.back();
    assert_eq!((back.files, back.missing), (saved.files, 0));
    assert!(desk.check(&drives, &place).bad.is_empty());
}

/// The source opens, and gives nothing any more when a part of its film turns
/// out to be bad on the drive.
#[test]
fn the_good_parts_stay_when_the_source_goes_right_then() {
    let (desk, drives) = (Desk::new(), Drives::new());
    let place = desk.place(&drives);
    let id = desk.half_a_film(&drives, &place);
    let pieces = json_lines(&workspace_file(&desk, &id, "pieces"));
    let mut parts = pieces.iter().filter(|line| {
        let held = &line["piece"]["holds"][0];
        held["part"].is_object()
    });
    let part = parts.next().unwrap()["piece"]["name"].as_str().unwrap();
    let before = names(&desk);
    let bad = before
        .iter()
        .find(|path| path.to_string_lossy().contains(part));
    let bad = bad.unwrap();
    flip(bad, 50 * KIB);
    let asked = Cell::new(0);
    let acting = drives.at_each(|step, path| {
        if step != Step::Source || !path.ends_with("film.mov") {
            return Ok(());
        }
        asked.set(asked.get() + 1);
        match asked.get() {
            // How big it is, and then the file itself.
            1 | 2 => Ok(()),
            _ => Err(io::Error::other("no")),
        }
    });
    assert!(desk.save(&acting, &id, &place).is_some());
    assert!(asked.get() > 2);
    assert!(before.iter().all(|piece| piece.exists()));
    assert_eq!(desk.save(&drives, &id, &place), None);
    desk.assert_saved(&drives, &id, &place);
}

/// A drive that drops out for a moment and comes back by itself, or one that
/// the system only notices a little later.
#[test]
fn what_fails_once_is_tried_again_at_the_end() {
    for back in [true, false] {
        let (desk, drives) = (Desk::new(), Drives::new());
        small_bundle(&desk);
        let place = desk.place(&drives);
        let id = desk.list(&drives);
        let (asked, waited) = (Cell::new(0), Cell::new(false));
        let away = desk.drive.path().join("away");
        let acting = drives.at_each(|step, _| {
            asked.set(asked.get() + usize::from(step == Step::Source));
            match step == Step::Source && asked.get() > 1 && !waited.get() {
                true => Err(io::Error::other("no")),
                false => Ok(()),
            }
        });
        let settle = || {
            waited.set(true);
            if !back {
                pull_out(desk.source.path(), &away);
            }
        };
        let rest = desk.save(&acting.settling(&settle), &id, &place);
        if !back {
            assert_eq!(rest, Some(Rest::Waiting(Wait::SourceGone)));
            fs::rename(&away, desk.source.path()).unwrap();
            assert_eq!(desk.save(&drives, &id, &place), None);
        } else {
            assert_eq!(rest, None);
        }
        assert!(waited.get());
        assert_eq!(desk.saved(&drives, &id).not_saved, 0);
        desk.assert_saved(&drives, &id, &place);
    }
}

/// Nothing could be read at first. What wasn't tried again yet when the next
/// run was cut off still is after that.
#[test]
fn what_couldnt_be_read_once_is_tried_again() {
    for (at, goes_bad) in [(1, false), (2, false), (4, false), (1, true)] {
        let (desk, drives) = (Desk::new(), Drives::new());
        small_bundle(&desk);
        let place = desk.place(&drives);
        let id = desk.list(&drives);
        let closed = drives.at_each(|step, _| match step == Step::Source {
            true => Err(io::ErrorKind::PermissionDenied.into()),
            false => Ok(()),
        });
        let rest = desk.save(&closed, &id, &place);
        assert_eq!(rest, Some(Rest::Waiting(Wait::NothingSaved)));
        let confirmed = Cell::new(0);
        desk.cut_off(&drives, &id, &place, |step| {
            confirmed.set(confirmed.get() + usize::from(step == Step::Confirmed));
            confirmed.get() == at
        });
        if goes_bad {
            flip(&desk.pieces()[0], 3 * KIB);
        }
        assert_eq!(desk.save(&drives, &id, &place), None);
        assert_eq!(desk.saved(&drives, &id).not_saved, 0);
        desk.assert_saved(&drives, &id, &place);
    }
}

/// A drive with just enough room for it stays one.
#[test]
fn what_is_there_isnt_counted_again() {
    struct Small<'a> {
        drives: &'a Drives,
        root: &'a Path,
        size: Cell<u64>,
        kill_at: Cell<usize>,
    }
    impl Disks for Small<'_> {
        fn share(&self, _: &Path, _: &Path) -> Option<bool> {
            Some(false)
        }
        fn volume(&self, path: &Path) -> Option<String> {
            self.drives.volume(path)
        }
        fn free(&self, _: &Path) -> io::Result<u64> {
            let files = tree(self.root).into_values().map(|is| match is {
                Is::File(contents, ..) => contents.len() as u64,
                _ => 0,
            });
            Ok(self.size.get().saturating_sub(files.sum()))
        }
        fn volumes(&self) -> Vec<PathBuf> {
            self.drives.volumes()
        }
        fn step(&self, step: Step, _: &Path) -> io::Result<()> {
            if step == Step::Confirmed || step == Step::Recorded {
                self.kill_at.set(self.kill_at.get().wrapping_sub(1));
                if self.kill_at.get() == 0 {
                    resume_unwind(Box::new(Killed));
                }
            }
            Ok(())
        }
    }
    let mut n = 1;
    loop {
        let (desk, drives) = (Desk::new(), Drives::new());
        desk.put("a film.mov", noise(3, 600 * KIB));
        desk.put("z.txt", "z");
        let place = desk.place(&drives);
        let id = desk.list(&drives);
        let small = Small {
            drives: &drives,
            root: desk.drive.path(),
            size: Cell::new(0),
            kill_at: Cell::new(0),
        };
        let rest = desk.save(&small, &id, &place);
        let Some(Rest::Waiting(Wait::PlaceFull { free_up })) = rest else {
            panic!("{rest:?}")
        };
        small.size.set(1 << 40);
        let there = (1 << 40) - small.free(desk.drive.path()).unwrap();
        small.size.set(there + free_up);
        small.kill_at.set(n);
        if killed(|| desk.save(&small, &id, &place)).is_some() {
            break;
        }
        small.kill_at.set(0);
        assert_eq!(desk.save(&small, &id, &place), None, "{n}");
        desk.assert_saved(&drives, &id, &place);
        n += 1;
    }
    assert!(n > 6, "{n}");
}

/// A drive that isn't there has nothing on it either.
#[test]
fn nothing_counts_as_removed_from_a_drive_that_is_gone() {
    // It goes when a piece is about to be removed, or just before that.
    for (stops, at) in [
        (false, Step::Remove),
        (false, Step::OwnKeys),
        (true, Step::Remove),
        (true, Step::Written),
    ] {
        let (desk, drives) = (Desk::new(), Drives::new());
        small_bundle(&desk);
        let place = desk.place(&drives);
        let id = desk.list(&drives);
        // One is on the drive, and nobody has read it back yet.
        desk.cut_off(&drives, &id, &place, |step| step == Step::Read);
        let left = desk.pieces();
        assert_eq!(left.len(), 1);
        // One that's whole would stay.
        flip(&left[0], 200);
        // Both of these are made again, and that's a step.
        fs::remove_file(desk.own_keys()).unwrap();
        fs::remove_file(desk.ours().join("README.txt")).unwrap();
        let away = desk.drive.path().join("away");
        let acting = drives.at_each(|step, _| {
            if step == at && !away.exists() {
                pull_out(desk.ours(), &away);
            }
            Ok(())
        });
        if stops {
            desk.workspace(&acting).stop(&id).unwrap();
        } else {
            let rest = desk.save(&acting, &id, &place);
            assert_eq!(rest, Some(Rest::Waiting(Wait::PlaceGone)), "{at:?}");
        }
        fs::rename(&away, desk.ours()).unwrap();
        assert!(left[0].exists());
        if stops {
            let checked = desk.check(&drives, &place);
            assert!(checked.done && checked.unknown == 0);
            assert!(desk.pieces().is_empty(), "{at:?}");
        } else {
            assert_eq!(desk.save(&drives, &id, &place), None);
            desk.assert_saved(&drives, &id, &place);
        }
    }
}

/// Its old parts would be put together over it.
#[test]
fn a_split_file_that_isnt_one_any_more_leaves_no_parts() {
    for now in [Some("small now"), None] {
        let (desk, drives) = (Desk::new(), Drives::new());
        desk.put("z.txt", "z");
        let place = desk.place(&drives);
        let id = desk.half_a_film(&drives, &place);
        let film = desk.source.path().join("film.mov");
        match now {
            Some(now) => fs::write(&film, now).unwrap(),
            None => fs::remove_file(&film).unwrap(),
        }
        let rest = desk.save(&drives, &id, &place);
        if now.is_none() {
            assert_eq!(rest, Some(Rest::Waiting(Wait::CouldNotRead)));
            let yes = desk.yes(&drives, &id);
            assert_eq!(desk.save_without(&drives, &id, &place, &yes), None);
        } else {
            assert_eq!(rest, None);
        }
        desk.assert_saved(&drives, &id, &place);
        let pieces = json_lines(&batch_file(&desk, &id, "pieces"));
        let holds = pieces
            .iter()
            .flat_map(|piece| piece["holds"].as_array().unwrap());
        assert!(holds.clone().all(|held| held["part"].is_null()));
        let films = holds
            .filter(|held| held["path"] == "files/film.mov")
            .count();
        assert_eq!(films, usize::from(now.is_some()));
    }
}

/// The list was there already, and went bad before it was needed.
#[test]
fn a_list_is_read_again_too() {
    let (desk, drives) = (Desk::new(), Drives::new());
    small_bundle(&desk);
    let place = desk.place(&drives);
    let id = desk.list(&drives);
    desk.cut_off(&drives, &id, &place, |step| step == Step::Recorded);
    let list = desk.list_pieces(&id);
    assert_eq!(list.len(), 1);
    flip(&list[0], 3 * KIB);
    let files = confirmed(&desk, &id);
    assert_eq!(desk.save(&drives, &id, &place), None);
    desk.assert_saved(&drives, &id, &place);
    let there: Vec<_> = names(&desk);
    assert!(
        files
            .iter()
            .all(|name| there.iter().any(|path| path.ends_with(name)))
    );
}

/// The drive stumbles over the very last piece, and hurts an earlier one.
#[test]
fn nothing_is_saved_after_a_stumble_without_another_look() {
    let (desk, drives) = (Desk::new(), Drives::new());
    small_bundle(&desk);
    let place = desk.place(&drives);
    let id = desk.list(&drives);
    let all = {
        let steps = Cell::new(0);
        let counted = Desk::new();
        small_bundle(&counted);
        let place = counted.place(&drives);
        let id = counted.list(&drives);
        let acting = drives.at_each(|step, path| {
            let piece = path.starts_with(counted.ours().join("pieces"));
            steps.set(steps.get() + usize::from(step == Step::Written && piece));
            Ok(())
        });
        assert_eq!(counted.save(&acting, &id, &place), None);
        steps.get()
    };
    let steps = Cell::new(0);
    let acting = drives.at_each(|step, path| {
        let piece = path.starts_with(desk.ours().join("pieces"));
        steps.set(steps.get() + usize::from(step == Step::Written && piece));
        if step == Step::Written && piece && steps.get() == all {
            let first = desk.pieces().into_iter().find(|there| there != path);
            flip(&first.unwrap(), 3 * KIB);
            return Err(io::Error::other("no"));
        }
        Ok(())
    });
    let rest = desk.save(&acting, &id, &place);
    assert_eq!(rest, Some(Rest::Waiting(Wait::PlaceFailing)));
    assert_eq!(desk.save(&drives, &id, &place), None);
    desk.assert_saved(&drives, &id, &place);
}

/// A drive that never got a piece can be left for another.
#[test]
fn a_bundle_is_only_tied_to_a_place_that_has_some_of_it() {
    let (desk, drives) = (Desk::new(), Drives::new());
    small_bundle(&desk);
    let first = desk.place(&drives);
    let second = tempfile::tempdir().unwrap();
    let place = desk
        .workspace(&drives)
        .add_place(second.path(), DriveKind::External)
        .unwrap()
        .id;
    let id = desk.list(&drives);
    let away = desk.drive.path().join("away");
    fs::rename(desk.ours(), &away).unwrap();
    fs::create_dir(desk.ours()).unwrap();
    let refused = desk.workspace(&drives).save_to(&id, &first);
    assert!(matches!(refused, Err(WorkError::PlaceIsAnother)));
    desk.cut_off(&drives, &id, &place, |step| step == Step::Confirmed);
    fs::remove_dir(desk.ours()).unwrap();
    fs::rename(&away, desk.ours()).unwrap();
    let elsewhere = desk.workspace(&drives).save_to(&id, &first);
    assert!(matches!(elsewhere, Err(WorkError::SavingElsewhere(at)) if at == place));
    assert_eq!(desk.save(&drives, &id, &place), None);
    assert_eq!(desk.saved(&drives, &id).places, [place]);
}

/// What's left when a drive goes is the empty folder it was mounted on. That's
/// on the computer's own disk.
#[test]
fn nothing_is_written_where_a_drive_was() {
    for at in [Step::Named, Step::Write] {
        let (desk, drives) = (Desk::new(), Drives::new());
        small_bundle(&desk);
        let place = desk.place(&drives);
        let id = desk.list(&drives);
        let away = tempfile::tempdir().unwrap();
        let away = away.path().join("away");
        let acting = drives.at_each(|step, _| {
            if step == at && !desk.pieces().is_empty() && !away.exists() {
                pull_out(desk.ours(), &away);
            }
            Ok(())
        });
        let rest = desk.save(&acting, &id, &place);
        assert_eq!(rest, Some(Rest::Waiting(Wait::PlaceGone)));
        assert!(tree(desk.drive.path()).is_empty());
        fs::rename(&away, desk.ours()).unwrap();
        assert_eq!(desk.save(&drives, &id, &place), None);
        desk.assert_saved(&drives, &id, &place);
    }
}

/// Every list of keys was gone for a while, so there's a second key.
#[test]
fn pieces_of_two_keys_are_both_fine() {
    let (desk, drives) = (Desk::new(), Drives::new());
    small_bundle(&desk);
    let place = desk.place(&drives);
    let id = desk.list(&drives);
    desk.cut_off(&drives, &id, &place, |step| step == Step::Confirmed);
    let keys = desk.keys();
    for (path, _) in &keys {
        fs::remove_file(path).unwrap();
    }
    desk.cut_off(&drives, &id, &place, |step| step == Step::Confirmed);
    for (path, bytes) in &keys[..2] {
        fs::write(path, bytes).unwrap();
    }
    let before = desk.pieces();
    assert_eq!(before.len(), 2);
    assert_eq!(desk.save(&drives, &id, &place), None);
    assert!(before.iter().all(|piece| piece.exists()));
    desk.assert_saved(&drives, &id, &place);
}

/// The second album is only listed as the same as the first, and the first
/// isn't what it was.
#[test]
fn a_copy_of_something_that_changed() {
    let (desk, drives) = (Desk::new(), Drives::new());
    let album = crate::kit::zip_of(&[("a.txt", b"a"), ("b.txt", b"b")]);
    desk.put("album.zip", &album);
    desk.put("copy.zip", &album);
    desk.put("z.txt", "z");
    let place = desk.place(&drives);
    let id = desk.list(&drives);
    let lines = json_lines(&workspace_file(&desk, &id, "entries.jsonl"));
    let (first, second) = match line_of(&lines, "album.zip")["same_as"].is_null() {
        true => ("album.zip", "copy.zip"),
        false => ("copy.zip", "album.zip"),
    };
    assert_eq!(
        line_of(&lines, second)["same_as"],
        line_of(&lines, first)["id"]
    );
    fs::write(desk.source.path().join(first), "not a zip any more").unwrap();
    assert_eq!(desk.save(&drives, &id, &place), None);
    desk.assert_saved(&drives, &id, &place);
    let contents = json_lines(&batch_file(&desk, &id, "contents"));
    let copy = line_of(&contents, second);
    assert!(copy["same_as"].is_null() && copy["problem"].is_null());
    assert_eq!(copy["cut"], true);
    // Neither is what was in it, by any name.
    let found = fs::read_to_string(batch_file(&desk, &id, "insides")).unwrap();
    let last = line_of(&contents, "z.txt")["id"].clone();
    assert_eq!(found, format!("{{\"id\":{last},\"text\":\"z\"}}\n"));
}

/// A drive that's already full says how much it takes.
#[test]
fn a_full_drive_says_so_from_the_start() {
    let (desk, drives) = (Desk::new(), Drives::new());
    small_bundle(&desk);
    let full = drives.at_each(|step, _| match step {
        Step::Write => Err(io::ErrorKind::StorageFull.into()),
        _ => Ok(()),
    });
    let add = |disks| {
        desk.workspace(disks)
            .add_place(desk.drive.path(), DriveKind::External)
    };
    assert!(matches!(add(&full), Err(WorkError::PlaceFull)));
    let kept = drives.at_each(|step, _| match step {
        Step::Write => Err(io::ErrorKind::ReadOnlyFilesystem.into()),
        _ => Ok(()),
    });
    assert!(matches!(add(&kept), Err(WorkError::PlaceFailing)));
    let place = add(&drives).unwrap().id;
    assert_eq!(desk.workspace(&drives).places().unwrap().len(), 1);
    let id = desk.list(&drives);
    drives.free.set(0);
    let rest = desk.save(&full, &id, &place);
    let Some(Rest::Waiting(Wait::PlaceFull { free_up })) = rest else {
        panic!("{rest:?}")
    };
    assert!(free_up > 400 * KIB as u64);
    drives.free.set(free_up);
    assert_eq!(desk.save(&drives, &id, &place), None);
}

#[test]
fn adding_a_place_can_be_cut_off_anywhere() {
    for at in 1.. {
        let steps = Cell::new(0);
        let (desk, drives) = (Desk::new(), Drives::new());
        let acting = drives.at_each(|_, _| {
            steps.set(steps.get() + 1);
            match steps.get() == at {
                true => resume_unwind(Box::new(Killed)),
                false => Ok(()),
            }
        });
        let add = |disks| {
            let place = desk
                .workspace(disks)
                .add_place(desk.drive.path(), DriveKind::External);
            place.unwrap().id
        };
        let done = killed(|| add(&acting));
        let place = add(&drives);
        assert!(done.as_ref().is_none_or(|done| *done == place));
        assert_eq!(desk.workspace(&drives).places().unwrap().len(), 1, "{at}");
        assert_eq!(desk.lists_of_keys(), 2, "{at}");
        desk.put("a.txt", "a");
        let id = desk.list(&drives);
        assert_eq!(desk.save(&drives, &id, &place), None);
        desk.assert_saved(&drives, &id, &place);
        if done.is_some() {
            assert!(at > 8, "{at}");
            break;
        }
    }
}

/// Setting up a place was cut off, and in its folder there's now another
/// journal's drive.
#[test]
fn a_place_that_was_never_ready_takes_no_other_drive() {
    let (desk, drives) = (Desk::new(), Drives::new());
    let acting = drives.at_each(|step, _| match step {
        Step::Write => resume_unwind(Box::new(Killed)),
        _ => Ok(()),
    });
    let add = |desk: &Desk, disks: &dyn Disks, to: &Desk| {
        desk.workspace(disks)
            .add_place(to.drive.path(), DriveKind::External)
    };
    assert!(killed(|| add(&desk, &acting, &desk)).is_none());
    fs::remove_dir_all(desk.ours()).unwrap();
    let other = Desk::with_key(OTHER_KEY);
    add(&other, &drives, &desk).unwrap();
    let before = tree(desk.drive.path());
    for hurt in [false, true] {
        if hurt {
            // Its label is gone, so it only shows by what's in it.
            fs::remove_file(desk.ours().join("label.json")).unwrap();
        }
        let before = tree(desk.drive.path());
        let added = add(&desk, &drives, &desk);
        assert!(matches!(added, Err(WorkError::NeedsKey)), "{hurt}");
        same(&before, &tree(desk.drive.path()));
    }
    assert!(before.len() > 4);
}

/// What the journal has is for another recovery key. Nothing is written with
/// this one, unless a drive has all of it under this one. Then the journal's own
/// is put aside.
#[test]
fn a_journal_with_keys_for_another_recovery_key() {
    let two = Two::new();
    let own = fs::read(two.desk.own_keys()).unwrap();
    let (desk, drives) = (Desk::with_key(OTHER_KEY), Drives::new());
    fs::create_dir_all(desk.own_keys().parent().unwrap()).unwrap();
    fs::write(desk.own_keys(), &own).unwrap();
    let added = desk
        .workspace(&drives)
        .add_place(desk.drive.path(), DriveKind::External);
    assert!(matches!(added, Err(WorkError::KeysNeedAnotherKey)));
    assert!(!desk.journal.bound.get() && tree(desk.drive.path()).is_empty());
    assert!(!desk.journal.folder.path().join("bundles/places").exists());

    fs::remove_file(desk.own_keys()).unwrap();
    let place = desk.place(&drives);
    desk.put("a.txt", "a");
    let id = desk.list(&drives);
    // That would be put back before anything else.
    fs::remove_file(desk.ours().join("README.txt")).unwrap();
    let lists = fs::read_dir(desk.ours().join("keys")).unwrap();
    let lists: Vec<_> = lists.map(|list| list.unwrap().path()).collect();
    let (before, kept) = (tree(desk.drive.path()), desk.ours().join("away"));
    fs::create_dir(&kept).unwrap();
    for list in &lists {
        fs::rename(list, kept.join(list.file_name().unwrap())).unwrap();
    }
    fs::write(desk.own_keys(), &own).unwrap();
    let saved = desk.workspace(&drives).save_to(&id, &place);
    assert!(matches!(saved, Err(WorkError::KeysNeedAnotherKey)));
    let checked = desk.workspace(&drives).check_place(&place);
    assert!(matches!(checked, Err(WorkError::KeysNeedAnotherKey)));
    assert_eq!(fs::read(desk.own_keys()).unwrap(), own);
    for list in &lists {
        fs::rename(kept.join(list.file_name().unwrap()), list).unwrap();
    }
    fs::remove_dir(&kept).unwrap();
    let files = |tree: BTreeMap<PathBuf, Is>| {
        let is_file = |is: &Is| matches!(is, Is::File(..));
        tree.into_iter().filter(|(_, is)| is_file(is)).collect()
    };
    same(&files(before), &files(tree(desk.drive.path())));

    assert_eq!(desk.save(&drives, &id, &place), None);
    let aside = desk.own_keys().with_file_name("keys.unopened.1.age");
    assert_eq!(fs::read(aside).unwrap(), own);
    let checked = desk.check(&drives, &place);
    assert!(checked.no_key.is_empty() && checked.bad.is_empty());
    assert_eq!(desk.back_with(OTHER_KEY).unwrap().1.missing, 0);
}

/// Damaged lists stay as long as they may be all that's left of a key.
#[test]
fn the_last_of_a_key_is_never_removed() {
    let two = Two::new();
    let (desk, drives) = (&two.desk, &two.drives);
    let keys = desk.keys();
    for (path, bytes) in &keys[..2] {
        flip(path, bytes.len() - 1);
    }
    fs::remove_file(&keys[2].0).unwrap();
    let hurt: Vec<_> = keys[..2]
        .iter()
        .map(|(p, _)| (p, fs::read(p).unwrap()))
        .collect();
    for _ in 0..3 {
        let mut lost = desk.check(drives, &two.place).no_key;
        lost.sort();
        let mut ids = two.ids.to_vec();
        ids.sort();
        assert_eq!(lost, ids);
        for (path, bytes) in &hurt {
            assert_eq!(fs::read(path).unwrap(), *bytes);
        }
    }
    assert_eq!(desk.lists_of_keys(), 4);
    // The journal's own comes back from a backup.
    fs::write(&keys[2].0, &keys[2].1).unwrap();
    let checked = desk.check(drives, &two.place);
    assert!(checked.no_key.is_empty() && checked.bad.is_empty());
    assert_eq!(desk.back().1.files, 4);
}

/// Trying again and again doesn't fill it with lists.
#[test]
fn a_drive_that_wont_take_a_list_of_keys() {
    for bad in ["the first", "the second", "torn"] {
        let (desk, drives) = (Desk::new(), Drives::new());
        let place = desk.place(&drives);
        small_bundle(&desk);
        let id = desk.list(&drives);
        let mut tries = 0;
        loop {
            let one = Cell::new(false);
            let acting = drives.at_each(|step, path| {
                let list = path.starts_with(desk.ours().join("keys"));
                if step != Step::Written || !list || bad == "the second" && !one.replace(true) {
                    return Ok(());
                }
                if bad == "torn" {
                    let bytes = fs::read(path)?;
                    fs::write(path, &bytes[..bytes.len() / 2])?;
                }
                Err(io::Error::other("no"))
            });
            let rest = desk.save(&acting, &id, &place);
            tries += 1;
            if rest.is_none() {
                // They were whole all along, whatever the drive said.
                assert!(bad != "torn" && tries > 1, "{bad}");
                break;
            }
            assert_eq!(rest, Some(Rest::Waiting(Wait::PlaceFailing)), "{bad}");
            assert!(desk.lists_of_keys() <= 4, "{bad}");
            // Whatever happens, there's one on it that opens.
            let out = tempfile::tempdir().unwrap();
            let stop = AtomicBool::new(false);
            recover(desk.drive.path(), out.path(), KEY, &stop).unwrap();
            if tries == 8 {
                assert_eq!(desk.save(&drives, &id, &place), None);
                break;
            }
        }
        assert_eq!(desk.lists_of_keys(), 2);
        desk.assert_saved(&drives, &id, &place);
    }
}

/// The same place, and what was copied isn't all of it.
#[test]
fn a_copy_that_was_cut_off_has_nothing_it_lacks() {
    for short in [false, true] {
        let (desk, drives) = (Desk::new(), Drives::new());
        small_bundle(&desk);
        let place = desk.place(&drives);
        let id = desk.list(&drives);
        assert_eq!(desk.save(&drives, &id, &place), None);
        let piece = desk.pieces().pop().unwrap();
        let whole = fs::read(&piece).unwrap();
        match short {
            true => fs::write(&piece, &whole[..whole.len() - 1]).unwrap(),
            false => fs::remove_file(&piece).unwrap(),
        }
        // Found again by adding it, or by saving something else to it.
        if short {
            assert_eq!(desk.place(&drives), place);
        } else {
            desk.put("next.txt", "next");
            let next = desk.list(&drives);
            assert_eq!(desk.save(&drives, &next, &place), None);
            assert_eq!(
                desk.saved(&drives, &next).places,
                std::slice::from_ref(&place)
            );
        }
        assert!(desk.saved(&drives, &id).places.is_empty(), "{short}");
        fs::write(&piece, &whole).unwrap();
        assert!(desk.check(&drives, &place).bad.is_empty());
        assert_eq!(desk.saved(&drives, &id).places, [place]);
    }
}

/// The right words for a drive that can't be read, whoever's it is.
#[test]
fn what_recovery_says_of_the_keys() {
    let two = Two::new();
    let desk = &two.desk;
    let answer = |key: &str| {
        let out = tempfile::tempdir().unwrap();
        let back = recover(desk.drive.path(), out.path(), key, &AtomicBool::new(false));
        back.err()
    };
    assert!(answer(KEY).is_none());
    assert!(matches!(answer(OTHER_KEY), Some(RecoverError::WrongKey)));
    for (path, bytes) in &desk.keys()[..2] {
        flip(path, bytes.len() - 1);
    }
    assert!(matches!(answer(KEY), Some(RecoverError::KeysDamaged)));
    assert!(matches!(answer(OTHER_KEY), Some(RecoverError::WrongKey)));
    fs::remove_dir_all(desk.ours().join("keys")).unwrap();
    assert!(matches!(answer(KEY), Some(RecoverError::KeysDamaged)));
    fs::remove_dir_all(desk.ours().join("pieces")).unwrap();
    assert!(matches!(answer(KEY), Some(RecoverError::Nothing)));
}

/// What was read before another drive was in its place says nothing of what
/// comes back.
#[test]
fn a_check_begins_again_after_another_drive() {
    let (desk, drives) = (Desk::new(), Drives::new());
    small_bundle(&desk);
    let place = desk.place(&drives);
    let id = desk.list(&drives);
    assert_eq!(desk.save(&drives, &id, &place), None);
    let stop = Arc::new(AtomicBool::new(false));
    let read = RefCell::new(Vec::new());
    let acting = drives.at_each(|step, path| {
        if step == Step::Read {
            read.borrow_mut().push(path.to_path_buf());
        }
        stop.store(read.borrow().len() == 3, Ordering::Relaxed);
        Ok(())
    });
    let checked = desk
        .stopping(&acting, Arc::clone(&stop))
        .check_place(&place);
    assert!(!checked.unwrap().done);
    let away = desk.drive.path().join("away");
    fs::rename(desk.ours(), &away).unwrap();
    fs::create_dir(desk.ours()).unwrap();
    let checked = desk.workspace(&drives).check_place(&place);
    assert!(matches!(checked, Err(WorkError::PlaceIsAnother)));
    fs::remove_dir(desk.ours()).unwrap();
    fs::rename(&away, desk.ours()).unwrap();
    // The first one it read went bad since.
    flip(&read.borrow()[0], 3 * KIB);
    let checked = desk.check(&drives, &place);
    assert_eq!(checked.bad[&id].len(), 1);
    assert!(desk.saved(&drives, &id).places.is_empty());
}

/// What a save had put there isn't taken for read either, when something else was
/// there in between.
#[test]
fn a_save_reads_again_after_another_drive() {
    let (desk, drives) = (Desk::new(), Drives::new());
    small_bundle(&desk);
    desk.put("gone.txt", "gone");
    let place = desk.place(&drives);
    let id = desk.list(&drives);
    fs::remove_file(desk.source.path().join("gone.txt")).unwrap();
    let waits = Some(Rest::Waiting(Wait::CouldNotRead));
    assert_eq!(desk.save(&drives, &id, &place), waits);
    let yes = desk.yes(&drives, &id);
    let away = desk.drive.path().join("away");
    fs::rename(desk.ours(), &away).unwrap();
    fs::create_dir(desk.ours()).unwrap();
    let saved = desk.workspace(&drives).save_without(&id, &place, &yes);
    assert!(matches!(saved, Err(WorkError::PlaceIsAnother)), "{saved:?}");
    let gone = Some(Rest::Waiting(Wait::PlaceGone));
    assert_eq!(desk.rests(&drives, &id), gone);
    fs::remove_dir(desk.ours()).unwrap();
    fs::rename(&away, desk.ours()).unwrap();
    // As long as it was, and something else.
    flip(&desk.pieces()[0], 3 * KIB);
    assert_eq!(desk.save(&drives, &id, &place), waits);
    let yes = desk.yes(&drives, &id);
    assert_eq!(desk.save_without(&drives, &id, &place, &yes), None);
    desk.assert_saved(&drives, &id, &place);
}

/// A bad piece counts at once, and not when the check gets to its end.
#[test]
fn a_check_that_stops_still_says_what_it_found() {
    let (desk, drives) = (Desk::new(), Drives::new());
    small_bundle(&desk);
    let place = desk.place(&drives);
    let id = desk.list(&drives);
    assert_eq!(desk.save(&drives, &id, &place), None);
    for piece in desk.pieces() {
        flip(&piece, 3 * KIB);
    }
    let stop = Arc::new(AtomicBool::new(false));
    let (reads, seen) = (Cell::new(0), RefCell::new(BTreeSet::new()));
    let acting = drives.at_each(|step, path| {
        if step == Step::Read {
            seen.borrow_mut().insert(path.to_path_buf());
            reads.set(seen.borrow().len());
        }
        stop.store(reads.get() == 3, Ordering::Relaxed);
        Ok(())
    });
    let checked = desk
        .stopping(&acting, Arc::clone(&stop))
        .check_place(&place);
    let checked = checked.unwrap();
    assert!(!checked.done && checked.bad[&id].len() == 2);
    assert!(desk.saved(&drives, &id).places.is_empty());
}

/// The journal's own record of one bundle is hurt. The others are none the
/// worse for it.
#[test]
fn a_damaged_record_holds_nothing_else_up() {
    for lost in ["a line", "pieces", "batch.json", "batches"] {
        let (desk, drives) = (Desk::new(), Drives::new());
        desk.put("a.txt", "a");
        desk.put("film.mov", noise(3, 300 * KIB));
        let place = desk.place(&drives);
        let ids = [(); 3].map(|()| desk.list(&drives));
        for id in &ids {
            assert_eq!(desk.save(&drives, id, &place), None);
        }
        // Whichever is read first, there's one before and one after it.
        let mut sorted = ids.to_vec();
        sorted.sort();
        let (hurt, others) = (&sorted[1], [&sorted[0], &sorted[2]]);
        if lost == "a line" {
            let record = batch_file(&desk, hurt, "pieces");
            let lines = fs::read_to_string(&record).unwrap();
            let (_, rest) = lines.split_once('\n').unwrap();
            fs::write(&record, rest).unwrap();
        } else if lost == "batches" {
            let bundle = desk.journal.folder.path().join("bundles").join(hurt);
            fs::remove_dir_all(bundle.join(lost)).unwrap();
        } else {
            fs::remove_file(batch_file(&desk, hurt, lost)).unwrap();
        }
        // Something new can still be saved.
        desk.put("next.txt", "next");
        let next = desk.list(&drives);
        assert_eq!(desk.save(&drives, &next, &place), None);
        let read = RefCell::new(BTreeSet::new());
        let acting = drives.at_each(|step, path| {
            if step == Step::Read {
                read.borrow_mut().insert(path.to_path_buf());
            }
            Ok(())
        });
        let checked = desk.check(&acting, &place);
        assert!(checked.done && checked.bad.is_empty(), "{lost}");
        assert_eq!(checked.no_record, std::slice::from_ref(hurt), "{lost}");
        assert_eq!(read.borrow().len(), desk.pieces().len() - checked.unknown);
        let shown = desk.workspace(&drives).places().unwrap();
        assert_eq!((shown[0].holds, shown[0].lacks), (3, 1), "{lost}");
        for id in others {
            assert_eq!(desk.saved(&drives, id).places, std::slice::from_ref(&place));
        }
        let saved = desk.workspace(&drives).saved_bundles().unwrap();
        let is_listed = saved.saved.iter().any(|saved| saved.id == *hurt);
        assert_eq!(is_listed, !lost.starts_with("batch"));
        assert_eq!(saved.no_record.len(), usize::from(!is_listed));
    }
}

/// What a stopped bundle left goes before anything new needs the room.
#[test]
fn what_is_left_on_a_full_drive_goes_first() {
    let (desk, drives) = (Desk::new(), Drives::new());
    let place = desk.place(&drives);
    let id = desk.half_a_film(&drives, &place);
    let away = desk.drive.path().join("away");
    fs::rename(desk.ours(), &away).unwrap();
    desk.workspace(&drives).stop(&id).unwrap();
    fs::rename(&away, desk.ours()).unwrap();
    assert!(!desk.pieces().is_empty());
    let full = drives.at_each(
        |step, _| match step == Step::Write && !desk.pieces().is_empty() {
            true => Err(io::ErrorKind::StorageFull.into()),
            false => Ok(()),
        },
    );
    // As full as it is until then, and not once there's something of its own.
    let next = desk.list(&drives);
    let rest = desk.save(&full, &next, &place);
    assert!(matches!(
        rest,
        Some(Rest::Waiting(Wait::PlaceFull { free_up: 1.. }))
    ));
    let names = confirmed(&desk, &next);
    assert_eq!((desk.pieces().len(), names.len()), (1, 1));
    assert_eq!(desk.save(&drives, &next, &place), None);
    desk.assert_saved(&drives, &next, &place);
}

/// One with no room even for what goes there before the keys.
#[test]
fn a_drive_that_is_full_from_the_start_says_how_much_it_needs() {
    let (desk, drives) = (Desk::new(), Drives::new());
    small_bundle(&desk);
    let place = desk.place(&drives);
    let id = desk.list(&drives);
    fs::remove_file(desk.ours().join("README.txt")).unwrap();
    let full = drives.at_each(|step, _| match step == Step::Write {
        true => Err(io::ErrorKind::StorageFull.into()),
        false => Ok(()),
    });
    let rest = desk.save(&full, &id, &place);
    assert!(matches!(
        rest,
        Some(Rest::Waiting(Wait::PlaceFull { free_up: 1.. }))
    ));
}

/// The steps by hand are for what's on the drive, and another version's could
/// be different.
#[test]
fn a_drive_keeps_its_own_steps() {
    let (desk, drives) = (Desk::new(), Drives::new());
    let place = desk.place(&drives);
    let readme = desk.ours().join("README.txt");
    let own = fs::read(&readme).unwrap();
    let older = [&own[..], b"older\n"].concat();
    for other in [&*older, b"my own notes", b"not \xff text"] {
        fs::write(&readme, other).unwrap();
        desk.check(&drives, &place);
        assert_eq!(fs::read(&readme).unwrap(), other);
    }
    // That's what a power cut can leave.
    for nothing in [vec![], vec![0; own.len()]] {
        fs::write(&readme, nothing).unwrap();
        desk.check(&drives, &place);
        assert_eq!(fs::read(&readme).unwrap(), own);
    }
    if cfg!(windows) {
        // Only an administrator can make a link to a file.
        return;
    }
    // One that can't be read doesn't make it seem that the drive is gone.
    let notes = desk.drive.path().join("notes.txt");
    fs::write(&notes, "my own notes").unwrap();
    fs::remove_file(&readme).unwrap();
    symlink(&notes, &readme).unwrap();
    small_bundle(&desk);
    let id = desk.list(&drives);
    assert_eq!(desk.save(&drives, &id, &place), None);
    assert!(!fs::symlink_metadata(&readme).unwrap().is_symlink());
    assert_eq!(fs::read(&readme).unwrap(), own);
    assert_eq!(fs::read(&notes).unwrap(), b"my own notes");
}

/// A drive that goes right after it was found.
#[test]
fn our_folder_is_never_made_where_a_drive_was() {
    struct Pulled<'a>(&'a Drives, &'a Desk, PathBuf);
    impl Disks for Pulled<'_> {
        fn share(&self, one: &Path, other: &Path) -> Option<bool> {
            if other == self.1.source.path() && self.1.ours().exists() {
                pull_out(self.1.ours(), &self.2);
            }
            self.0.share(one, other)
        }
        fn free(&self, folder: &Path) -> io::Result<u64> {
            self.0.free(folder)
        }
        fn volume(&self, path: &Path) -> Option<String> {
            self.0.volume(path)
        }
        fn volumes(&self) -> Vec<PathBuf> {
            self.0.volumes()
        }
    }
    let (desk, drives) = (Desk::new(), Drives::new());
    small_bundle(&desk);
    let place = desk.place(&drives);
    let id = desk.list(&drives);
    let away = tempfile::tempdir_in(desk.journal.folder.path().parent().unwrap()).unwrap();
    let away = away.path().join("away");
    let pulled = Pulled(&drives, &desk, away.clone());
    let rest = desk.save(&pulled, &id, &place);
    assert_eq!(rest, Some(Rest::Waiting(Wait::PlaceGone)));
    assert!(!desk.ours().exists());
    fs::rename(&away, desk.ours()).unwrap();
    assert_eq!(desk.save(&drives, &id, &place), None);
    desk.assert_saved(&drives, &id, &place);
}

/// The first pieces that are read don't read, this many times.
fn stumbling(times: usize) -> impl Fn(Step, &Path) -> io::Result<()> {
    let left = Cell::new(times);
    move |step, path| {
        if step != Step::Read || left.get() == 0 || !path.to_string_lossy().contains("pieces") {
            return Ok(());
        }
        left.set(left.get() - 1);
        Err(io::Error::other("no"))
    }
}

/// A piece goes bad, and then the source goes. What was on its way to take its
/// place, or did already, is all there is of it, wherever that was cut off. The
/// drive can need a moment before it reads anything.
#[test]
fn the_newer_one_can_be_all_there_is() {
    everywhere(|at| {
        let (desk, drives) = (Desk::new(), Drives::new());
        small_bundle(&desk);
        let place = desk.place(&drives);
        let id = desk.all_but_done(&drives, &place);
        let source = tree(desk.source.path());
        let name = ["many/007.jpg", "film.mov"][at % 2];
        flip(&desk.piece_with(&id, name), 200);
        let (steps, there) = (Cell::new(0), Cell::new(false));
        let acting = drives.at_each(|_, _| {
            steps.set(steps.get() + 1);
            if steps.get() == at {
                there.set(desk.has_all_of(&id, &source));
                resume_unwind(Box::new(Killed));
            }
            Ok(())
        });
        let was_cut_off = killed(|| desk.save(&acting, &id, &place)).is_none();
        if was_cut_off {
            let away = desk.drive.path().join("away");
            fs::rename(desk.source.path(), &away).unwrap();
            let stumbles = [0, 2][at / 2 % 2];
            let stumbling = stumbling(stumbles);
            let acting = drives.at_each(|step, path| {
                assert!(step != Step::Remove || !there.get() || desk.has_all_of(&id, &source));
                stumbling(step, path)
            });
            let save = |disks: &dyn Disks| match desk.workspace(disks).save_to(&id, &place) {
                Ok(()) => desk.rests(&drives, &id),
                Err(WorkError::AlreadySaved | WorkError::NoSuchBundle) => None,
                Err(error) => panic!("{error} at {at}"),
            };
            let mut rest = save(&acting);
            if stumbles > 0 && rest.is_some() {
                assert!(!there.get() || desk.has_all_of(&id, &source), "{at}");
                rest = save(&drives);
            }
            // Once all of it was on the drive, it needs nothing else.
            assert!(rest.is_none() || !there.get(), "{at}: {rest:?}");
            fs::rename(&away, desk.source.path()).unwrap();
            if rest.is_some() {
                assert_eq!(desk.save(&drives, &id, &place), None, "{at}");
            }
        }
        desk.assert_saved(&drives, &id, &place);
        was_cut_off
    });
}

/// The old one was fine at the last look, and isn't any more. Now the new one
/// doesn't read at first. It's all there is, and nobody would know.
#[test]
fn the_newer_one_isnt_given_up_for_an_old_look() {
    for (name, step, has_source) in [
        ("many/007.jpg", Step::Remove, false),
        ("many/007.jpg", Step::Remove, true),
        ("many/007.jpg", Step::Read, false),
        ("film.mov", Step::Remove, false),
        ("film.mov", Step::Remove, true),
        ("film.mov", Step::Read, false),
    ] {
        let (desk, drives) = (Desk::new(), Drives::new());
        small_bundle(&desk);
        let place = desk.place(&drives);
        let id = desk.all_but_done(&drives, &place);
        let source = tree(desk.source.path());
        // It doesn't read for a while, and it's fine.
        let old = [desk.piece_with(&id, name)];
        let loose = loose(&old);
        let acting = drives.at_each(|step, path| match step {
            Step::Remove => resume_unwind(Box::new(Killed)),
            _ => loose(step, path),
        });
        assert!(killed(|| desk.save(&acting, &id, &place)).is_none());
        // This one looks at the old one, and is cut off some time after that.
        let new = desk.piece_with(&id, name);
        let looked = Cell::new(false);
        let acting = drives.at_each(|at, path| {
            if at == step && looked.get() {
                resume_unwind(Box::new(Killed));
            }
            looked.set(looked.get() || path == old[0]);
            Ok(())
        });
        assert!(killed(|| desk.save(&acting, &id, &place)).is_none());
        assert!(old[0].exists() && new.exists());
        flip(&old[0], 200);
        let away = desk.drive.path().join("away");
        if !has_source {
            fs::rename(desk.source.path(), &away).unwrap();
        }
        let left = Cell::new(2);
        let acting = drives.at_each(|step, path| {
            assert!(step != Step::Remove || desk.has_all_of(&id, &source));
            if step == Step::Read && path == new && left.get() > 0 {
                left.set(left.get() - 1);
                return Err(io::Error::other("no"));
            }
            Ok(())
        });
        let rest = desk.save(&acting, &id, &place);
        assert_eq!(left.get(), 0);
        assert!(desk.has_all_of(&id, &source), "{name}: {rest:?}");
        if rest.is_some() {
            assert_eq!(rest, Some(Rest::Waiting(Wait::SourceGone)));
            assert_eq!(desk.save(&drives, &id, &place), None);
        }
        if !has_source {
            fs::rename(&away, desk.source.path()).unwrap();
        }
        desk.assert_saved(&drives, &id, &place);
    }
}

/// A film was saved three times, and one time is all there is of it. Whichever
/// that is, and wherever the other two were cut off or damaged, a last part that
/// was never read back and doesn't read right now isn't a reason to give it up.
#[test]
fn a_whole_film_isnt_given_up_for_its_last_part() {
    #[derive(Debug, Clone, Copy, PartialEq)]
    enum Third {
        Begun,
        Damaged,
        /// This one is it, and the second one is damaged.
        IsIt,
    }
    for (third, only_the_last) in [
        (Third::Begun, false),
        (Third::Damaged, false),
        (Third::IsIt, false),
        (Third::IsIt, true),
    ] {
        let (desk, drives) = (Desk::new(), Drives::new());
        small_bundle(&desk);
        let place = desk.place(&drives);
        let id = desk.all_but_done(&drives, &place);
        let source = tree(desk.source.path());
        flip(&desk.pieces_with(&id, "film.mov")[0], 200);
        // The last of its three parts gets there, and isn't read back.
        let before_the_last_is_read = || {
            let named = Cell::new(0);
            let when = move |step| {
                named.set(named.get() + usize::from(step == Step::Named));
                named.get() == 3 && step == Step::Read
            };
            desk.cut_off(&drives, &id, &place, when);
        };
        before_the_last_is_read();
        let second = desk.pieces_with(&id, "film.mov");
        assert_eq!(second.len(), 3);
        if third == Third::IsIt {
            flip(&second[2], 200);
            before_the_last_is_read();
        } else {
            let parts = if third == Third::Begun { 1 } else { 3 };
            let (stumbling, confirmed) = (stumbling(2), Cell::new(0));
            let acting = drives.at_each(|step, path| {
                confirmed.set(confirmed.get() + usize::from(step == Step::Confirmed));
                match confirmed.get() == parts {
                    true => resume_unwind(Box::new(Killed)),
                    false => stumbling(step, path),
                }
            });
            assert!(killed(|| desk.save(&acting, &id, &place)).is_none());
        }
        let newest = desk.pieces_with(&id, "film.mov");
        assert_eq!(newest.len(), if third == Third::Begun { 1 } else { 3 });
        assert!(!newest.contains(&second[2]));
        if third == Third::Damaged {
            flip(&newest[0], 200);
        }
        let away = desk.drive.path().join("away");
        fs::rename(desk.source.path(), &away).unwrap();
        assert!(desk.has_all_of(&id, &source), "{third:?}");
        let (first_four, last_two) = (stumbling(4), stumbling(2));
        let acting = drives.at_each(|step, path| {
            assert!(step != Step::Remove || desk.has_all_of(&id, &source));
            match only_the_last {
                true if path == newest[2] => last_two(step, path),
                true => Ok(()),
                false => first_four(step, path),
            }
        });
        let rest = desk.save(&acting, &id, &place);
        assert_eq!(rest, Some(Rest::Waiting(Wait::SourceGone)), "{third:?}");
        assert!(desk.has_all_of(&id, &source), "{third:?}");
        assert_eq!(desk.save(&drives, &id, &place), None, "{third:?}");
        fs::rename(&away, desk.source.path()).unwrap();
        desk.assert_saved(&drives, &id, &place);
    }
}

/// Every copy that there is of a file was looked at, and then all of them went
/// bad. The source still has it, so that's no reason to fail for good.
#[test]
fn as_many_bad_ones_as_there_are_tries() {
    let (desk, drives) = (Desk::new(), Drives::new());
    small_bundle(&desk);
    let place = desk.place(&drives);
    let id = desk.all_but_done(&drives, &place);
    let mut copies = vec![desk.piece_with(&id, "many/007.jpg")];
    for loose_ones in [1, 2, 0] {
        let loose_ones = copies[..loose_ones].to_vec();
        let loose = loose(&loose_ones);
        let acting = drives.at_each(|step, path| match step {
            Step::Remove => resume_unwind(Box::new(Killed)),
            _ => loose(step, path),
        });
        assert!(killed(|| desk.save(&acting, &id, &place)).is_none());
        let last = desk.piece_with(&id, "many/007.jpg");
        if !copies.contains(&last) {
            copies.push(last);
        }
    }
    assert_eq!(copies.len(), 3);
    for copy in &copies {
        flip(copy, 200);
    }
    let tries = (0..2).map(|_| desk.workspace(&drives).save_to(&id, &place));
    let tries: Vec<_> = tries.collect();
    assert!(tries.iter().any(Result::is_ok), "{tries:?}");
    assert_eq!(desk.rests(&drives, &id), None);
    desk.assert_saved(&drives, &id, &place);
}

/// It read badly once, and was cut off while it was written again.
#[test]
fn half_of_a_second_copy_doesnt_stay() {
    let (desk, drives) = (Desk::new(), Drives::new());
    small_bundle(&desk);
    let place = desk.place(&drives);
    let id = desk.list(&drives);
    let (stumbling, written) = (stumbling(1), Cell::new(0));
    let acting = drives.at_each(|step, path| {
        if step == Step::Write && path.to_string_lossy().contains("pieces") {
            written.set(written.get() + 1);
            if written.get() == 2 {
                assert!(path.exists());
                fs::write(path.with_extension("part"), "half").unwrap();
                resume_unwind(Box::new(Killed));
            }
        }
        stumbling(step, path)
    });
    assert!(killed(|| desk.save(&acting, &id, &place)).is_none());
    let there = desk.pieces();
    assert_eq!(there.len(), 2);
    assert_eq!(desk.save(&drives, &id, &place), None);
    assert!(there.iter().filter(|path| path.exists()).count() == 1);
    desk.assert_saved(&drives, &id, &place);
}

/// A part of a film was only half there when it was cut off. The one before it
/// is fine, and it goes on from there.
#[test]
fn a_bad_part_in_the_middle_doesnt_start_a_film_over() {
    let (desk, drives) = (Desk::new(), Drives::new());
    desk.put("film.mov", noise(3, 500 * KIB));
    let place = desk.place(&drives);
    let id = desk.list(&drives);
    let first = Cell::new(false);
    desk.cut_off(&drives, &id, &place, |step| {
        first.set(first.get() || step == Step::Confirmed);
        first.get() && step == Step::Read
    });
    let good = confirmed(&desk, &id);
    let there = desk.pieces();
    let is_good = |path: &&PathBuf| good.iter().any(|name| path.ends_with(name));
    let last: Vec<_> = there.iter().filter(|path| !is_good(path)).collect();
    assert_eq!((good.len(), last.len()), (1, 1));
    flip(last[0], 50 * KIB);
    assert_eq!(desk.save(&drives, &id, &place), None);
    assert!(there.iter().filter(is_good).all(|path| path.exists()));
    assert!(!last[0].exists());
    desk.assert_saved(&drives, &id, &place);
}

/// Numbers that look like chance, and are the same every time.
struct Chance(u64);

impl Chance {
    fn below(&mut self, most: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 20) as usize % most
    }

    fn one_in(&mut self, n: usize) -> bool {
        self.below(n) == 0
    }
}

const ORDERS: usize = 32;

/// Whatever goes wrong in whatever order, what came back from the drive before
/// a run still does after it. Only its owner's yes changes that. In the end
/// everything is there once.
#[test]
fn whatever_the_order_nothing_is_lost() {
    everywhere(|seed| {
        in_any_order(seed);
        seed < ORDERS
    });
}

type Versions = BTreeMap<String, BTreeSet<Vec<u8>>>;

/// What comes back of these files, in any version there was of them.
fn comes_back(desk: &Desk, id: &str, known: &Versions) -> Versions {
    let (out, _) = desk.back();
    let mut back = Versions::new();
    for (path, is) in tree(&out.path().join(id).join("files")) {
        // The second one of two has a number behind its name.
        let path = path.to_str().unwrap();
        let name = path.split_once(" (").map_or(path, |(name, _)| name);
        if let (Is::File(contents, ..), Some(known)) = (is, known.get(name))
            && known.contains(&contents)
        {
            back.entry(name.to_owned()).or_default().insert(contents);
        }
    }
    back
}

/// A piece on the drive, as the save's own record has it.
struct Known {
    path: PathBuf,
    is_sure: bool,
    is_film: bool,
}

/// All of them in the order they were made, since their names are never the
/// same twice.
fn known_pieces(desk: &Desk, id: &str) -> Vec<Known> {
    let log = workspace_file(desk, id, "pieces");
    let lines = if log.exists() {
        json_lines(&log)
    } else {
        Vec::new()
    };
    let there = desk.pieces();
    let known = lines.iter().filter_map(|line| {
        let name = line["piece"]["name"].as_str()?;
        let is_it = |path: &&PathBuf| path.to_string_lossy().contains(name);
        Some(Known {
            path: there.iter().find(is_it)?.clone(),
            is_sure: lines.iter().any(|line| line["sure"] == name),
            is_film: !line["piece"]["holds"][0]["part"].is_null(),
        })
    });
    known.collect()
}

/// The files that the bundle goes on without.
fn left_out(desk: &Desk, id: &str) -> HashSet<String> {
    let log = workspace_file(desk, id, "pieces");
    let lines = match log.exists() {
        true => json_lines(&log),
        false => json_lines(&batch_file(desk, id, "contents")),
    };
    let left_out = lines.iter().filter_map(|line| {
        let is_saved = line["not_saved"].is_null();
        let line = if is_saved { &line["not"] } else { line };
        let path = line["path"].as_str()?;
        // Until it's saved, that's the path it gets there.
        Some(path.strip_prefix("files/").unwrap_or(path).to_owned())
    });
    left_out.collect()
}

fn in_any_order(seed: usize) {
    let mut chance = Chance((seed as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let (desk, drives) = (Desk::new(), Drives::new());
    small_bundle(&desk);
    let place = desk.place(&drives);
    let id = desk.list(&drives);
    let mut known = Versions::new();
    for (path, is) in tree(desk.source.path()) {
        if let Is::File(contents, ..) = is {
            known.insert(path.to_str().unwrap().to_owned(), [contents].into());
        }
    }
    let names: Vec<_> = known.keys().cloned().collect();
    let names: Vec<_> = names.iter().filter(|name| name.contains('.')).collect();
    // Without this, a look from before the damage can still count.
    let looks_again = chance.one_in(2);
    let away = desk.drive.path().join("away");
    let (mut damaged, mut said_yes, mut story) = (false, false, Vec::new());
    let mut agreed = HashSet::new();
    for run in 0..8 {
        if chance.one_in(3) {
            match away.exists() {
                true => fs::rename(&away, desk.source.path()).unwrap(),
                false => fs::rename(desk.source.path(), &away).unwrap(),
            }
            story.push(format!("{run}: source away {}", away.exists()));
        }
        if chance.one_in(4) && !away.exists() {
            let name = match chance.one_in(3) {
                true => "film.mov",
                false => names[chance.below(names.len())].as_str(),
            };
            let length = known[name].first().unwrap().len();
            let contents = noise(1000 * seed as u64 + run + 500, length + chance.below(2));
            desk.put(name, &contents);
            known.get_mut(name).unwrap().insert(contents);
            story.push(format!("{run}: {name} is another"));
        }
        let there = known_pieces(&desk, &id);
        if chance.one_in(3) && !there.is_empty() {
            let films: Vec<_> = there.iter().filter(|piece| piece.is_film).collect();
            let piece = match chance.one_in(2) && !films.is_empty() {
                true => &films[chance.below(films.len())].path,
                false => &there[chance.below(there.len())].path,
            };
            flip(piece, 200 + chance.below(2000));
            damaged = true;
            let log = workspace_file(&desk, &id, "pieces");
            if looks_again && log.exists() {
                let mut log = fs::OpenOptions::new().append(true).open(log).unwrap();
                io::Write::write_all(&mut log, b"\"again\"\n").unwrap();
            }
            story.push(format!("{run}: {} damaged", piece.display()));
        }
        let before = comes_back(&desk, &id, &known);
        // Each piece can fail a few times. Twice in a row, it reads badly.
        let mut fails: HashMap<PathBuf, usize> = HashMap::new();
        for piece in &there {
            if chance.one_in(if piece.is_sure { 4 } else { 2 }) {
                fails.insert(piece.path.clone(), 1 + chance.below(4));
            }
        }
        let (fails, chances) = (RefCell::new(fails), RefCell::new(chance));
        // It's cut off anywhere, or right before a new piece is read back.
        let ends = chances.borrow_mut().one_in(3);
        let ends = ends.then(|| 1 + chances.borrow_mut().below(90));
        let unread = chances.borrow_mut().one_in(3);
        let unread = unread.then(|| 1 + chances.borrow_mut().below(6));
        let (steps, named) = (Cell::new(0), Cell::new(0));
        let fails_new = chances.borrow_mut().one_in(3);
        let acting = drives.at_each(|step, path| {
            steps.set(steps.get() + 1);
            named.set(named.get() + usize::from(step == Step::Named));
            let is_unread = step == Step::Read && Some(named.get()) == unread;
            if Some(steps.get()) == ends || is_unread {
                resume_unwind(Box::new(Killed));
            }
            if step != Step::Read || !path.to_string_lossy().contains("pieces") {
                return Ok(());
            }
            let mut fails = fails.borrow_mut();
            let left = fails.entry(path.to_owned()).or_insert_with(|| {
                let mut chance = chances.borrow_mut();
                let is_bad = fails_new && chance.one_in(3);
                if is_bad { 1 + chance.below(3) } else { 0 }
            });
            if *left == 0 {
                return Ok(());
            }
            *left -= 1;
            Err(io::Error::other("no"))
        });
        if chances.borrow_mut().one_in(8) {
            drives
                .free
                .set(chances.borrow_mut().below(400 * KIB) as u64);
        }
        let saving = desk.workspace(&drives).show(&id).unwrap().saving;
        let left = saving.and_then(|saving| saving.left);
        let yes = left.and_then(|left| left.id);
        let yes = yes.filter(|_| chances.borrow_mut().one_in(3));
        let asked = match &yes {
            Some(_) => desk.left(&drives, &id).1,
            None => Vec::new(),
        };
        said_yes |= yes.is_some();
        let done = killed(|| match &yes {
            Some(yes) => desk.workspace(&acting).save_without(&id, &place, yes),
            None => desk.workspace(&acting).save_to(&id, &place),
        });
        drives.free.set(1 << 40);
        chance = chances.into_inner();
        story.push(format!(
            "{run}: {done:?}, cut off at {ends:?} or {unread:?}, yes {asked:?}"
        ));
        let after = comes_back(&desk, &id, &known);
        // With a yes a file can be another one from then on, or none if the
        // bundle says so.
        agreed.extend(asked.iter().map(|(path, _)| path.clone()));
        let left_out = left_out(&desk, &id);
        for (name, versions) in &before {
            let now = after.get(name);
            let kept = match agreed.contains(name) {
                true => now.is_some() || left_out.contains(name),
                false => now.is_some_and(|now| versions.is_subset(now)),
            };
            let story = story.join("\n");
            assert!(kept, "{seed}: {name} is gone, seen in run {run}\n{story}");
        }
        match done {
            None | Some(Ok(()) | Err(WorkError::AlreadySaved)) => {}
            Some(Err(error)) => panic!("{seed}: {error}\n{}", story.join("\n")),
        }
        // It can be done and cut off right after that.
        let saved = desk.workspace(&drives).saved_bundles().unwrap().saved;
        if saved.iter().any(|bundle| bundle.id == id) {
            break;
        }
    }
    if away.exists() {
        fs::rename(&away, desk.source.path()).unwrap();
    }
    let story = story.join("\n");
    for _ in 0..4 {
        let Ok(bundle) = desk.workspace(&drives).show(&id) else {
            break;
        };
        let left = bundle.saving.and_then(|saving| saving.left);
        let yes = left.and_then(|left| left.id);
        said_yes |= yes.is_some();
        let done = match yes {
            Some(yes) => desk.workspace(&drives).save_without(&id, &place, &yes),
            None => desk.workspace(&drives).save_to(&id, &place),
        };
        assert!(
            matches!(done, Ok(()) | Err(WorkError::AlreadySaved)),
            "{seed}: {done:?}\n{story}"
        );
    }
    assert_eq!(desk.rests(&drives, &id), None, "{seed}\n{story}");
    desk.assert_tidy(&id);
    let (saved, checked) = (desk.saved(&drives, &id), desk.check(&drives, &place));
    assert!(checked.done && checked.unknown == 0, "{seed}\n{story}");
    assert!(said_yes || saved.not_saved == 0, "{seed}\n{story}");
    if !damaged || looks_again {
        assert!(checked.bad.is_empty(), "{seed}\n{story}");
        let back = comes_back(&desk, &id, &known);
        assert!(back.values().all(|versions| versions.len() == 1), "{seed}");
        assert_eq!(back.len() as u64, saved.files, "{seed}\n{story}");
    }
}

/// What was saved anew goes bad before the old one is gone, and after the last
/// look at it. Then the old one is all there is.
#[test]
fn the_older_one_can_be_all_there_is() {
    for (name, first) in [
        ("many/007.jpg", false),
        ("film.mov", false),
        ("film.mov", true),
    ] {
        let (desk, drives) = (Desk::new(), Drives::new());
        small_bundle(&desk);
        desk.put("film.mov", noise(3, 500 * KIB));
        let place = desk.place(&drives);
        let id = desk.all_but_done(&drives, &place);
        let source = tree(desk.source.path());
        let old = desk.piece_with(&id, name);
        // It doesn't read for a while, and it's fine.
        let olds = [old.clone()];
        let loose = loose(&olds);
        let acting = drives.at_each(|step, path| match step {
            Step::Remove => resume_unwind(Box::new(Killed)),
            _ => loose(step, path),
        });
        assert!(killed(|| desk.save(&acting, &id, &place)).is_none());
        // This one looks at all of it, and wants to remove what's spare.
        let acting = drives.at_each(|step, _| match step {
            Step::Remove => resume_unwind(Box::new(Killed)),
            _ => Ok(()),
        });
        assert!(killed(|| desk.save(&acting, &id, &place)).is_none());
        let mut new = desk.pieces_with(&id, name);
        assert!(!new.contains(&old));
        assert_eq!(new.len() > 1, name == "film.mov");
        let new = if first {
            new.remove(0)
        } else {
            new.pop().unwrap()
        };
        flip(&new, 200);
        let away = desk.drive.path().join("away");
        fs::rename(desk.source.path(), &away).unwrap();
        let acting = drives.at_each(|step, _| {
            assert!(step != Step::Remove || desk.has_all_of(&id, &source));
            Ok(())
        });
        assert_eq!(desk.save(&acting, &id, &place), None);
        assert!(!new.exists());
        fs::rename(&away, desk.source.path()).unwrap();
        desk.assert_saved(&drives, &id, &place);
    }
}

/// No list has one path twice. If one does all the same, the bundle would lose
/// a file without saying so.
#[test]
fn one_path_for_two_files_is_no_bundle() {
    let (desk, drives) = (Desk::new(), Drives::new());
    small_bundle(&desk);
    let place = desk.place(&drives);
    let id = desk.list(&drives);
    let list = workspace_file(&desk, &id, "entries.jsonl");
    let lines = fs::read_to_string(&list).unwrap();
    let twice = lines.replace("many/003.jpg", "many/004.jpg");
    assert_eq!(twice.len(), lines.len());
    fs::write(&list, twice).unwrap();
    let saved = desk.workspace(&drives).save_to(&id, &place);
    assert!(matches!(saved, Err(WorkError::Damaged)), "{saved:?}");
}

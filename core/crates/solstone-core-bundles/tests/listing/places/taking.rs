// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Taking files out of a saved bundle, whose source is gone.

use super::*;
use crate::kit::{gzip, sha256, stored_zip_of, zip_of};
use crate::take::{assert_all, contents, deep, take};

/// Small files, one in many pieces, and a zip in many pieces.
fn saved() -> (Desk, Drives, String, String) {
    let (desk, drives) = (Desk::new(), Drives::new());
    a_bit_of_everything(&desk);
    desk.put("deep.zip", deep());
    let big = stored_zip_of(&[
        ("filler.bin", &noise(7, 400 * KIB)),
        ("in it.zip", &zip_of(&[("last.txt", b"right at the end")])),
    ]);
    desk.put("big.zip", big);
    desk.put("notes.txt.gz", gzip(b"on its own"));
    let place = desk.place(&drives);
    let id = desk.list(&drives);
    assert_eq!(desk.save(&drives, &id, &place), None);
    fs::remove_dir_all(desk.source.path()).unwrap();
    (desk, drives, id, place)
}

pub(super) fn number(desk: &Desk, drives: &Drives, id: &str, path: &str) -> u64 {
    let all = contents(&desk.workspace(drives), id);
    all.iter().find(|entry| entry.path == path).unwrap().id
}

#[test]
fn everything_comes_out_from_the_drive() {
    let (desk, drives, id, _) = saved();
    let workspace = desk.workspace(&drives);
    let before = tree(desk.journal.folder.path());
    let taken = assert_all(&workspace, &id);
    assert!(taken > 80, "{taken}");
    // It changes nothing, and leaves nothing. On a Mac, a file that never shows
    // still changes the time of the folder it was in.
    let but_that = |mut tree: BTreeMap<PathBuf, Is>| {
        assert!(tree.remove(Path::new("bundles/.workspace")).is_some());
        tree
    };
    let after = tree(desk.journal.folder.path());
    same(&but_that(before), &but_that(after));
}

#[test]
fn a_drive_that_isnt_there_or_isnt_good() {
    let (desk, drives, id, _) = saved();
    let film = number(&desk, &drives, &id, "film.mov");
    let last = number(&desk, &drives, &id, "last.txt");
    let letter = number(&desk, &drives, &id, "letters/Dear Ada.txt");
    let ask = |file| take(&desk.workspace(&drives), &id, file);
    let away = desk.drive.path().with_extension("away");
    fs::rename(desk.drive.path(), &away).unwrap();
    assert_eq!(ask(last), Err("place_gone".into()));
    // Another folder on another drive.
    fs::rename(&away, desk.drive.path()).unwrap();
    assert_eq!(ask(last), Ok(b"right at the end".to_vec()));
    // One byte in each piece, one after the other.
    let (mut refused, film_is) = ([0; 3], sha256(&noise(3, 700 * KIB)));
    for piece in desk.pieces() {
        let whole = fs::read(&piece).unwrap();
        let mut broken = whole.clone();
        broken[whole.len() / 2] ^= 1;
        fs::write(&piece, broken).unwrap();
        for (at, (file, is)) in [
            (film, film_is.clone()),
            (last, sha256(b"right at the end")),
            (letter, sha256(b"Dear Ada")),
        ]
        .into_iter()
        .enumerate()
        {
            match ask(file) {
                Ok(got) => assert_eq!(sha256(&got), is),
                Err(why) => {
                    assert_eq!(why, "file_changed");
                    refused[at] += 1;
                }
            }
        }
        fs::write(&piece, whole).unwrap();
    }
    // The film has six pieces of its own, the zip has four, and the letter is
    // in one with others.
    assert!(
        refused[0] >= 6 && refused[1] >= 4 && refused[2] == 1,
        "{refused:?}"
    );
    // A piece that's gone.
    let pieces = desk.pieces();
    fs::remove_file(&pieces[0]).unwrap();
    let mut gone = 0;
    for file in [film, last, letter] {
        match ask(file) {
            Err(why) => {
                assert_eq!(why, "file_changed");
                gone += 1;
            }
            Ok(got) => assert!(!got.is_empty()),
        }
    }
    assert!(gone <= 1);
}

/// It works while something else has the workspace.
#[test]
fn while_another_is_being_saved() {
    let (desk, drives, id, place) = saved();
    let letter = number(&desk, &drives, &id, "letters/Dear Ada.txt");
    fs::create_dir_all(desk.source.path()).unwrap();
    desk.put("another.txt", "another");
    let other = desk.list(&drives);
    let taken = Cell::new(0);
    let acting = drives.at_each(|step, _| {
        if step == Step::Write {
            let got = take(&desk.workspace(&drives), &id, letter);
            assert_eq!(got, Ok(b"Dear Ada".to_vec()));
            taken.set(taken.get() + 1);
        }
        Ok(())
    });
    assert_eq!(desk.save(&acting, &other, &place), None);
    assert!(taken.get() > 0);
}

/// Without its keys in the journal, those on the drive do.
#[test]
fn the_keys_on_the_drive_are_enough() {
    let (desk, drives, id, _) = saved();
    let letter = number(&desk, &drives, &id, "letters/Dear Ada.txt");
    let keys = desk.journal.folder.path().join("bundles/keys.age");
    fs::remove_file(keys).unwrap();
    let got = take(&desk.workspace(&drives), &id, letter);
    assert_eq!(got, Ok(b"Dear Ada".to_vec()));
    *desk.journal.key.borrow_mut() = None;
    let got = take(&desk.workspace(&drives), &id, letter);
    assert_eq!(got, Err("recovery_key_not_confirmed".into()));
}

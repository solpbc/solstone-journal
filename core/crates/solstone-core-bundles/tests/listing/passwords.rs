// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Zips that a password opens. The ones in `fixtures/passwords` hold the same
//! five files. `open.zip` has no password, `zip-e*` are from Info-ZIP, `7z-*`
//! from 7-Zip, and `letters-*` have the same password written in three ways.

use std::io::Write as _;
use std::path::Path;
use std::sync::Arc;

use solstone_core_bundles::{Entry, Opened, Password, Problem, Source, is_password, locks};

use zip::unstable::write::FileOptionsExt as _;
use zip::write::{SimpleFileOptions, ZipWriter};

use crate::kit::{Listing, Run, fixture, read_fixture};

const PASSWORD: &str = "open sesame";
const ALL: [&str; 7] = [
    "zip-e.zip",
    "zip-e-stored.zip",
    "7z-ZipCrypto.zip",
    "7z-AES128.zip",
    "7z-AES192.zip",
    "7z-AES256.zip",
    "7z-AES256-stored.zip",
];

fn zip(name: &str) -> Vec<u8> {
    read_fixture(&format!("passwords/{name}"))
}

/// Lists a zip with this password.
fn with(password: &str, zip: &[u8]) -> Listing {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("a.zip");
    std::fs::write(&path, zip).unwrap();
    let password = Password::new(password.to_owned().into());
    let right = is_password(&path, &password, Arc::default()).unwrap();
    let run = Run {
        password: right.as_ref().or(Some(&password)),
        ..Run::default()
    };
    run.listing(&Source::Files(vec![path]))
}

/// What a file is, wherever it came from.
fn is(entry: &Entry) -> (Option<u64>, Option<&String>, Option<Problem>) {
    (entry.size, entry.sha256.as_ref(), entry.problem)
}

/// Where a file's own bytes start, in front of whatever locks them.
fn start_of(zip: &[u8], name: &str) -> usize {
    let at = |zip: &[u8]| zip.windows(name.len()).position(|n| n == name.as_bytes());
    let at = at(zip).unwrap();
    let extra = usize::from(zip[at - 2]) + 256 * usize::from(zip[at - 1]);
    at + name.len() + extra
}

/// Where the zip's list has a file.
fn listed_at(zip: &[u8], name: &str) -> usize {
    let head = |at: &usize| zip[*at..].starts_with(b"PK\x01\x02");
    let named = |at: &usize| zip[at + 46..].starts_with(name.as_bytes());
    (0..zip.len()).filter(head).find(named).unwrap()
}

#[test]
fn every_kind_of_lock_opens() {
    let open = with(PASSWORD, &zip("open.zip"));
    let names = ["a.txt", "notes/b.md", "tiny.txt", "empty.txt", "noise.bin"];
    for name in ALL {
        let listing = with(PASSWORD, &zip(name));
        assert_eq!(listing.entries.len(), open.entries.len(), "{name}");
        for file in names {
            let (one, other) = (listing.at(file), open.at(file));
            assert_eq!(is(one), is(other), "{name}: {file}");
            assert!(one.behind_password && !other.behind_password, "{name}");
            assert!(one.sha256.is_some() && one.problem.is_none(), "{name}");
            // It isn't lying there as it is.
            assert_eq!(one.offset, None, "{name}");
        }
        let itself = listing.at("a.zip");
        assert_eq!(
            (itself.opened, itself.problem),
            (Some(Opened::Opened), None)
        );
        assert!(!itself.behind_password);
    }
    for packed in ["BZip2", "Deflate64", "LZMA"] {
        let listing = with(PASSWORD, &zip(&format!("7z-AES256-{packed}.zip")));
        assert_eq!(is(listing.at("a.txt")), is(open.at("a.txt")), "{packed}");
    }
    let stream = with(PASSWORD, &zip("zip-e-stream.zip"));
    assert_eq!(is(stream.at("-")), is(open.at("a.txt")));
}

#[test]
fn another_password_opens_nothing() {
    let open = with(PASSWORD, &zip("open.zip"));
    for name in ALL {
        let listing = with("open sesamE", &zip(name));
        let files = listing.entries.iter().filter(|entry| entry.path != "a.zip");
        for file in files {
            // The old way lets one in 256 through, and then it's damaged.
            let is_shut = file.problem == Some(Problem::Locked)
                || !name.contains("AES") && file.problem == Some(Problem::Damaged);
            assert!(is_shut, "{name}: {file:?}");
            assert_ne!(file.sha256, open.at(&file.path).sha256, "{name}");
        }
    }
}

#[test]
fn one_wrong_byte_is_one_damaged_file() {
    for name in ALL {
        let mut zip = zip(name);
        let at = start_of(&zip, "noise.bin") + 700;
        zip[at] ^= 1;
        let listing = with(PASSWORD, &zip);
        for file in listing.entries.iter().filter(|e| e.parent.is_some()) {
            let damaged = (file.path == "noise.bin").then_some(Problem::Damaged);
            assert_eq!(file.problem, damaged, "{name}: {}", file.path);
        }
    }
    // What tells it with AES is at the very end, and behind what's read.
    let mut zip = zip("7z-AES256.zip");
    let at = start_of(&zip, "a.txt") + 88 - 1;
    zip[at] ^= 1;
    let listing = with(PASSWORD, &zip);
    assert_eq!(listing.at("a.txt").problem, Some(Problem::Damaged));
}

fn is_right(password: &str, zip: &Path) -> bool {
    let password = Password::new(password.to_owned().into());
    let right = is_password(zip, &password, Arc::default()).unwrap();
    right.is_some()
}

#[test]
fn the_right_one_and_thousands_of_others() {
    for name in ALL {
        let zip = fixture(&format!("passwords/{name}"));
        assert!(is_right(PASSWORD, &zip), "{name}");
        for other in ["", "open sesam", "open sesame ", "Open sesame"] {
            assert!(!is_right(other, &zip), "{name}: {other:?}");
        }
    }
    let two = fixture("passwords/two.zip");
    assert!(is_right(PASSWORD, &two) && is_right("another", &two));
    assert!(!is_right("a third", &two));
    for written in ["utf8", "cp437", "windows"] {
        let zip = fixture(&format!("passwords/letters-{written}.zip"));
        assert!(is_right("pässwörd", &zip) && !is_right("passwörd", &zip));
    }
    // A zip without one has none that's right.
    assert!(!is_right(PASSWORD, &fixture("passwords/open.zip")));
    assert!(
        is_password(
            &fixture("gnu.tar"),
            &Password::new("a".to_owned().into()),
            Arc::default()
        )
        .is_err()
    );
    // The old way has one byte to tell by, so these get past that many times.
    let old = fixture("passwords/zip-e.zip");
    let some = (0..4096).filter(|n| is_right(&format!("{n}"), &old));
    assert_eq!(some.count(), 0);
}

/// An empty file fits every password the old way, when one byte does.
#[test]
fn empty_files_prove_nothing() {
    let zip = fixture("passwords/empties.zip");
    assert!(is_right(PASSWORD, &zip));
    let right = (0..1000).filter(|n| is_right(&format!("no {n}"), &zip));
    assert_eq!(right.count(), 0);
}

/// They'd be the quickest to read, and there's nothing behind their lock.
#[test]
fn a_folder_and_what_is_too_short() {
    let plain = SimpleFileOptions::default();
    let locked = plain.with_deprecated_encryption(PASSWORD.as_bytes());
    let locked = locked.unwrap();
    let mut zip = ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for n in 0..10 {
        zip.add_directory(format!("folder {n}"), plain).unwrap();
        zip.start_file(format!("short {n}"), locked).unwrap();
        zip.write_all(b"some of it").unwrap();
    }
    zip.start_file("whole", locked).unwrap();
    zip.write_all(b"all of it").unwrap();
    let mut zip = zip.finish().unwrap().into_inner();
    for n in 0..10 {
        let at = listed_at(&zip, &format!("folder {n}"));
        zip[at + 8] |= 1;
        let at = listed_at(&zip, &format!("short {n}"));
        zip[at + 20..at + 24].copy_from_slice(&3_u32.to_le_bytes());
    }
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("a.zip");
    std::fs::write(&path, zip).unwrap();
    assert!(is_right(PASSWORD, &path) && !is_right("another", &path));
}

#[test]
fn two_passwords_in_one_zip() {
    for (password, opens, other) in [
        (PASSWORD, "notes/b.md", "a.txt"),
        ("another", "a.txt", "notes/b.md"),
    ] {
        let listing = with(password, &zip("two.zip"));
        assert_eq!(listing.at(opens).problem, None);
        assert!(listing.at(opens).sha256.is_some());
        assert_eq!(listing.at(other).problem, Some(Problem::Locked));
        let tiny = listing.at("tiny.txt");
        assert!(tiny.sha256.is_some() && !tiny.behind_password);
        assert_eq!(listing.at("a.zip").problem, Some(Problem::Locked));
    }
}

#[test]
fn letters_that_arent_in_english() {
    for written in ["utf8", "cp437", "windows"] {
        let zip = zip(&format!("letters-{written}.zip"));
        assert_eq!(
            with("pässwörd", &zip).at("tiny.txt").problem,
            None,
            "{written}"
        );
        let other = with("passwörd", &zip).at("tiny.txt").sha256.clone();
        assert_ne!(other, with("pässwörd", &zip).at("tiny.txt").sha256);
    }
}

/// With any other way of writing it down, one byte fits 4 of 1,000 files, and
/// those would seem to be damaged.
#[test]
fn a_zip_has_one_way_of_writing_it() {
    let mut zip = ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default()
        .with_deprecated_encryption(b"p\x84ssw\x94rd")
        .unwrap();
    for n in 0..1000 {
        zip.start_file(format!("{n}.txt"), options).unwrap();
        zip.write_all(format!("the {n}th of many").as_bytes())
            .unwrap();
    }
    let zip = zip.finish().unwrap().into_inner();
    let listing = with("pässwörd", &zip);
    let whole = |entry: &&Entry| entry.problem.is_none() && entry.sha256.is_some();
    assert_eq!(listing.entries.iter().filter(whole).count(), 1001);
}

/// With a certificate, or a cipher that only one program has.
#[test]
fn what_no_password_opens() {
    let mut zip = zip("zip-e.zip");
    for name in ["a.txt", "notes/b.md", "tiny.txt", "empty.txt", "noise.bin"] {
        let at = listed_at(&zip, name);
        zip[at + 8] |= 1 << 6;
    }
    let listing = with(PASSWORD, &zip);
    assert_eq!(listing.at("a.txt").problem, Some(Problem::UnknownFormat));
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("a.zip");
    std::fs::write(&path, &zip).unwrap();
    let count = || {
        let locks = locks(&path).unwrap();
        (locks.files, locks.locked, locks.closed)
    };
    assert_eq!(count(), (5, 0, 5));
    // Its list of names is locked too.
    let list = listed_at(&zip, "a.txt");
    zip[7] |= 1 << 5;
    let end = zip.len() - 22;
    zip[list..end].fill(7);
    std::fs::write(&path, &zip).unwrap();
    assert_eq!(count(), (1, 0, 1));
    // That's only said of one that's locked.
    zip[6] &= !1;
    std::fs::write(&path, &zip).unwrap();
    assert!(locks(&path).is_err());
}

/// The right password is right, also when nothing here unpacks the files.
#[test]
fn packed_in_a_way_nothing_here_knows() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("a.zip");
    for name in ["7z-AES256-PPMd.zip", "7z-ZipCrypto-PPMd.zip"] {
        let zip = zip(name);
        std::fs::write(&path, &zip).unwrap();
        assert!(is_right(PASSWORD, &path) && !is_right("another", &path));
        let listing = with(PASSWORD, &zip);
        assert_eq!(listing.at("a.txt").problem, Some(Problem::UnknownFormat));
        assert_eq!(listing.at("notes/b.md").problem, None, "{name}");
    }
    let pack = |name: &str, zip: &mut [u8], method: u8| {
        let at = listed_at(zip, name);
        zip[at + 10] = method;
    };
    // The old lock proves nothing by itself, but it's all there is now.
    let mut all = zip("zip-e-stored.zip");
    for name in ["a.txt", "notes/b.md", "tiny.txt", "empty.txt", "noise.bin"] {
        pack(name, &mut all, 98);
    }
    std::fs::write(&path, &all).unwrap();
    assert!(is_right(PASSWORD, &path));
    // What doesn't unpack doesn't keep the others from being tried.
    let mut one = zip("zip-e-stored.zip");
    pack("notes/b.md", &mut one, 93);
    std::fs::write(&path, &one).unwrap();
    assert!(is_right(PASSWORD, &path));
}

/// It's right too when what it opens takes more memory than there is for it.
#[test]
fn packed_with_too_much_memory() {
    let mut zip = ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let stored = SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Stored)
        .with_deprecated_encryption(PASSWORD.as_bytes())
        .unwrap();
    zip.start_file("a.txt", stored).unwrap();
    // LZMA with a dictionary of a gigabyte.
    zip.write_all(&[9, 20, 5, 0, 0x5d, 0, 0, 0, 0x40]).unwrap();
    zip.write_all(&[0; 100]).unwrap();
    let mut zip = zip.finish().unwrap().into_inner();
    let at = listed_at(&zip, "a.txt");
    zip[at + 10] = 14;
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("a.zip");
    std::fs::write(&path, zip).unwrap();
    assert!(is_right(PASSWORD, &path) && !is_right("another", &path));
}

/// Inside something else, one whose list of names is locked isn't damaged.
#[test]
fn a_closed_zip_inside() {
    let mut closed = zip("zip-e.zip");
    let (list, end) = (listed_at(&closed, "a.txt"), closed.len() - 22);
    closed[7] |= 1 << 5;
    closed[list..end].fill(7);
    let mut damaged = closed.clone();
    damaged[6] &= !1;
    let folder = tempfile::tempdir().unwrap();
    std::fs::write(folder.path().join("closed.zip"), closed).unwrap();
    std::fs::write(folder.path().join("damaged.zip"), damaged).unwrap();
    let listing = Run::default().listing(&Source::Folder(folder.path().to_owned()));
    let problem = |name| listing.at(name).problem;
    assert_eq!(problem("closed.zip"), Some(Problem::UnknownFormat));
    assert_eq!(problem("damaged.zip"), Some(Problem::Damaged));
}

/// One that's inside has a password of its own, also when it's the same one.
#[test]
fn a_locked_zip_in_a_locked_zip() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("a.tar");
    let mut tar = tar::Builder::new(std::fs::File::create(&path).unwrap());
    let inside = fixture("passwords/zip-e.zip");
    tar.append_path_with_name(inside, "inside.zip").unwrap();
    tar.finish().unwrap();
    let password = Password::new(PASSWORD.to_owned().into());
    let run = Run {
        password: Some(&password),
        ..Run::default()
    };
    let listing = run.listing(&Source::Files(vec![path]));
    assert_eq!(listing.at("a.txt").problem, Some(Problem::Locked));
}

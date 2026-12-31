// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::io::{Read, Seek, SeekFrom};

use solstone_core_bundles::{Entry, Format, Kind, Opened, Problem, Source, What, locks};

use crate::kit::{
    Bundle, fixture, gzip, limits, list_files, list_with, read_fixture, sha256, stored_zip_of,
    tar_of, zip_of,
};

const LONG: &str = "a-long-name-a-long-name-a-long-name-a-long-name-a-long-name-a-long-name-\
    a-long-name-a-long-name-a-long-name-a-long-name-a-long-name-a-long-name-.txt";

/// The tree that GNU tar and Info-ZIP packed, written down by hand.
fn assert_tree(entries: &[Entry], modified: &str, hard_link: What) {
    let file = |path: &str| {
        let path = format!("tree/{path}");
        let mut found = entries.iter().filter(|entry| entry.path == path);
        found.next().unwrap_or_else(|| panic!("no {path}"))
    };
    let long = format!("folder/{LONG}");
    for (path, contents, kind) in [
        ("beach.jpg", "not really a photo\n", Kind::Photo),
        ("café.txt", "cafe\n", Kind::Document),
        ("folder/notes.txt", "some notes\n", Kind::Document),
        ("folder/deep/song.mp3", "not really a song\n", Kind::Audio),
        (long.as_str(), "long name\n", Kind::Document),
    ] {
        let entry = file(path);
        assert_eq!(entry.what, What::File, "{path}");
        assert_eq!(entry.kind, kind, "{path}");
        assert_eq!(entry.size, Some(contents.len() as u64), "{path}");
        assert_eq!(entry.sha256, Some(sha256(contents.as_bytes())), "{path}");
        assert_eq!(entry.modified.as_deref(), Some(modified), "{path}");
        assert_eq!((entry.problem, &entry.raw_path), (None, &None), "{path}");
    }
    let shortcut = file("shortcut");
    assert_eq!(shortcut.what, What::Link);
    assert_eq!(shortcut.link.as_deref(), Some("folder/notes.txt"));
    assert_eq!(shortcut.sha256, None);
    let same = file("same-photo.jpg");
    assert_eq!(same.what, hard_link);
    if hard_link == What::HardLink {
        assert_eq!(same.link.as_deref(), Some("tree/beach.jpg"));
    } else {
        assert_eq!(same.sha256, file("beach.jpg").sha256);
    }
    let folders = entries.iter().filter(|entry| entry.what == What::Folder);
    let mut folders: Vec<_> = folders.map(|entry| entry.path.as_str()).collect();
    folders.sort_unstable();
    assert_eq!(folders, ["tree/", "tree/folder/", "tree/folder/deep/"]);
}

/// Reading `size` bytes at `offset` has to give the entry's contents.
fn assert_offsets(name: &str, entries: &[Entry]) -> usize {
    let mut file = std::fs::File::open(fixture(name)).unwrap();
    let mut checked = 0;
    for entry in entries {
        let (Some(offset), Some(size)) = (entry.offset, entry.size) else {
            continue;
        };
        let mut contents = vec![0; usize::try_from(size).unwrap()];
        file.seek(SeekFrom::Start(offset)).unwrap();
        file.read_exact(&mut contents).unwrap();
        assert_eq!(entry.sha256, Some(sha256(&contents)), "{}", entry.path);
        assert_eq!(entry.stored, Some(size));
        checked += 1;
    }
    checked
}

#[test]
fn a_tar_made_by_gnu_tar() {
    for name in ["gnu.tar", "pax.tar"] {
        let listing = list_files(&[fixture(name)]);
        let (tar, inside) = listing.entries.split_last().unwrap();
        assert_eq!((tar.id, tar.parent), (0, None));
        assert_eq!(tar.path, name);
        assert_eq!(tar.format, Some(Format::Tar));
        assert_eq!((tar.kind, tar.opened), (Kind::Bundle, Some(Opened::Opened)));
        assert_eq!(tar.sha256, Some(sha256(&read_fixture(name))));
        assert!(inside.iter().all(|entry| entry.parent == Some(0)));
        assert_eq!(inside.len(), 10);
        assert_tree(inside, "2019-07-04T12:34:56Z", What::HardLink);
        assert_eq!(assert_offsets(name, inside), 5);
        assert_eq!(listing.summary.problems, 0);
    }
}

/// Its label has no size at all.
#[test]
fn a_tar_with_a_label() {
    let listing = list_files(&[fixture("label-gnu.tar")]);
    assert_eq!(listing.paths(), ["labelled.txt", "label-gnu.tar"]);
    let file = listing.at("labelled.txt");
    assert_eq!(file.sha256, Some(sha256(b"under a label\n")));
    assert_eq!(listing.summary.problems, 0);
}

#[test]
fn a_compressed_tar() {
    for (name, format) in [
        ("gnu.tar.gz", Format::TarGzip),
        ("gnu.tar.bz2", Format::TarBzip2),
        ("gnu.tar.xz", Format::TarXz),
        ("gnu.tar.zst", Format::TarZstd),
    ] {
        let listing = list_files(&[fixture(name)]);
        let (tar, inside) = listing.entries.split_last().unwrap();
        assert_eq!(
            (tar.format, tar.opened),
            (Some(format), Some(Opened::Opened))
        );
        assert_eq!(tar.problem, None, "{name}");
        assert_tree(inside, "2019-07-04T12:34:56Z", What::HardLink);
        // Nothing in it can be read where it lies.
        assert!(inside.iter().all(|entry| entry.offset.is_none()));
    }
}

#[test]
fn a_zip_made_by_info_zip() {
    // `plain.zip` was made with -X, so it has only the DOS times.
    for (name, modified) in [
        ("plain.zip", "2019-07-04T12:34:56"),
        ("infozip.zip", "2019-07-04T12:34:56Z"),
    ] {
        let listing = list_files(&[fixture(name)]);
        let (zip, inside) = listing.entries.split_last().unwrap();
        assert_eq!(zip.format, Some(Format::Zip));
        assert_eq!((zip.opened, zip.problem), (Some(Opened::Opened), None));
        assert_eq!(inside.len(), 10);
        assert_tree(inside, modified, What::File);
        assert!(assert_offsets(name, inside) >= 1);
    }
}

#[test]
fn every_way_a_zip_can_pack_a_file() {
    let old = list_files(&[fixture("methods.zip")]);
    let new = list_files(&[fixture("newer-methods.zip")]);
    for (listing, word, end) in [
        (&old, "deflate64", " \n"),
        (&old, "bzip2", " \n"),
        (&old, "lzma", " \n"),
        (&new, "xz", " \n"),
        (&new, "zstd", " \n"),
    ] {
        let entry = listing.at(&format!("{word}.txt"));
        let contents = format!("{}{word}{end}", format!("{word} ").repeat(399));
        assert_eq!(entry.sha256, Some(sha256(contents.as_bytes())), "{word}");
        assert_eq!((entry.problem, entry.offset), (None, None), "{word}");
        assert!(entry.stored < entry.size, "{word}");
    }
    // There's no reader for this one, and the rest of the zip is unaffected.
    let ppmd = old.at("ppmd.txt");
    assert_eq!(ppmd.problem, Some(Problem::UnknownFormat));
    assert_eq!((ppmd.size, ppmd.sha256.as_ref()), (Some(2001), None));
    let zip = old.at("methods.zip");
    assert_eq!((zip.opened, zip.problem), (Some(Opened::Opened), None));
}

#[test]
fn a_zip_in_a_tar_in_a_zip() {
    let song = b"not really a song\n";
    let inner = zip_of(&[("song.mp3", song)]);
    let middle = tar_of(&[("inner.zip", &inner), ("beside.txt", b"beside\n")]);
    // No scratch at all: what's stored as it is gets read where it lies.
    let mut none = limits();
    none.scratch = 0;
    none.in_memory = 0;
    for (outer, limits) in [
        (stored_zip_of(&[("middle.tar", &middle)]), none),
        (zip_of(&[("middle.tar", &middle)]), limits()),
        (gzip(&middle), limits()),
    ] {
        let listing = Bundle::new(&[("outer", &outer)]).list(limits);
        let outer = listing.at("outer");
        let zip = listing.at("inner.zip");
        let mp3 = listing.at("song.mp3");
        assert_eq!(mp3.sha256, Some(sha256(song)));
        assert_eq!(mp3.parent, Some(zip.id));
        assert_eq!(zip.sha256, Some(sha256(&inner)));
        assert_eq!(listing.at("beside.txt").sha256, Some(sha256(b"beside\n")));
        assert_eq!((outer.opened, outer.problem), (Some(Opened::Opened), None));
        // A container's line comes after what's in it, and its id before.
        let place = |id| listing.entries.iter().position(|e| e.id == id);
        assert!(place(mp3.id) < place(zip.id) && place(zip.id) < place(outer.id));
        assert!(outer.id < zip.id && zip.id < mp3.id);
    }
}

#[test]
fn single_compressed_files() {
    let bundle = Bundle::new(&[
        ("notes.txt.gz", &gzip(b"some notes\n")),
        ("notes2.txt.gz", &gzip(b"some notes\n")),
        ("drawing.svgz", &gzip(b"<svg/>")),
    ]);
    let listing = bundle.list(limits());
    let gz = listing.at("notes.txt.gz");
    assert_eq!(
        (gz.format, gz.opened),
        (Some(Format::Gzip), Some(Opened::Opened))
    );
    let notes = listing.at("notes.txt");
    assert_eq!((notes.parent, notes.kind), (Some(gz.id), Kind::Document));
    assert_eq!(notes.sha256, Some(sha256(b"some notes\n")));
    // The same bytes under another name are the same container.
    let same = listing.entries.iter().filter(|e| e.same_as.is_some());
    assert_eq!(same.count(), 1);
    // An SVG that's packed is still one drawing.
    let drawing = listing.at("drawing.svgz");
    assert_eq!((drawing.kind, drawing.opened), (Kind::Photo, None));
}

#[test]
fn streams_joined_together_are_read_to_the_end() {
    for extension in ["gz", "bz2", "xz", "zst"] {
        let name = format!("joined.txt.{extension}");
        let listing = list_files(&[fixture(&name)]);
        let joined = listing.at("joined.txt");
        let contents = b"first half\nsecond half\n";
        assert_eq!(joined.sha256, Some(sha256(contents)), "{extension}");
        assert_eq!(listing.summary.problems, 0, "{extension}");
    }
}

#[test]
fn files_with_holes_are_marked_and_the_next_one_is_listed() {
    for name in [
        "holes-gnu.tar",
        "holes-pax-0.0.tar",
        "holes-pax-0.1.tar",
        "holes-pax-1.0.tar",
    ] {
        let listing = list_files(&[fixture(name)]);
        let holes = listing.at("holes.bin");
        assert_eq!(holes.size, Some(1_000_000), "{name}");
        assert_eq!(holes.problem, Some(Problem::CouldNotRead), "{name}");
        assert_eq!((&holes.sha256, holes.offset), (&None, None), "{name}");
        let after = listing.at("zafter.txt");
        assert_eq!(after.sha256, Some(sha256(b"after the holes\n")), "{name}");
        assert_eq!(listing.at(name).problem, None, "{name}");
    }
}

#[test]
fn locked_files_are_named_and_counted() {
    let zip = fixture("locked.zip");
    let listing = list_files(&[zip.clone(), fixture("locked-aes.zip")]);
    let open = listing.at("open.txt");
    assert_eq!(open.sha256, Some(sha256(b"open to all\n")));
    let secrets = listing.entries.iter().filter(|e| e.path == "secret.txt");
    for secret in secrets.clone() {
        assert_eq!(secret.problem, Some(Problem::Locked));
        assert_eq!((secret.size, &secret.sha256), (Some(7), &None));
    }
    assert_eq!(secrets.count(), 2);
    let some = listing.at("locked.zip");
    assert_eq!(
        (some.opened, some.problem),
        (Some(Opened::Opened), Some(Problem::Locked))
    );
    let all = listing.at("locked-aes.zip");
    assert_eq!(
        (all.opened, all.problem),
        (Some(Opened::ListedOnly), Some(Problem::Locked))
    );

    let count = |name| locks(&fixture(name)).map(|locks| (locks.locked, locks.files));
    assert_eq!(count("locked.zip").unwrap(), (1, 2));
    assert_eq!(count("locked-aes.zip").unwrap(), (1, 1));
    assert_eq!(count("plain.zip").unwrap(), (0, 7));
    assert!(count("gnu.tar").is_err());
    // Its list doesn't add up, and what it names still counts.
    let folder = tempfile::tempdir().unwrap();
    let odd = |name: &str, zip: &[u8]| {
        let path = folder.path().join(name);
        std::fs::write(&path, zip).unwrap();
        locks(&path).map(|locks| (locks.locked, locks.files))
    };
    let locked = read_fixture("locked-aes.zip");
    let more = odd("more.zip", &[&locked[..], b"and more"].concat());
    assert_eq!(more.unwrap(), count("locked-aes.zip").unwrap());
    let mut broken = locked;
    let first = broken
        .windows(4)
        .position(|four| four == b"PK\x01\x02")
        .unwrap();
    // A name longer than all that's left.
    broken[first + 28..first + 30].fill(0xff);
    assert!(odd("broken.zip", &broken).is_err());
    assert!(odd("text.zip", b"not a zip").is_err());
}

#[test]
fn a_format_without_a_reader_is_kept_and_named() {
    let bundle = Bundle::new(&[
        ("sealed.7z", &read_fixture("sealed.7z")),
        ("disk.dmg", b"a disk image\n"),
        (
            "inside.zip",
            &zip_of(&[("sealed.7z", &read_fixture("sealed.7z"))]),
        ),
    ]);
    let listing = bundle.list(limits());
    let others = listing.entries.iter();
    let others: Vec<_> = others.filter(|e| e.format == Some(Format::Other)).collect();
    assert_eq!(others.len(), 3);
    for other in others {
        assert_eq!(other.kind, Kind::Bundle);
        assert_eq!(other.opened, Some(Opened::KeptNotOpened));
        assert_eq!(other.problem, Some(Problem::UnknownFormat));
        assert!(other.sha256.is_some() && other.size.is_some());
    }
}

#[test]
fn files_that_are_a_zip_underneath_are_one_file() {
    let docx = zip_of(&[("word/document.xml", b"<w/>")]);
    let listing = Bundle::new(&[("letter.docx", &docx), ("game.apk", &docx)]).list(limits());
    let letter = listing.at("letter.docx");
    assert_eq!((letter.kind, letter.format), (Kind::Document, None));
    assert_eq!(listing.at("game.apk").kind, Kind::Other);
    assert!(!listing.paths().contains(&"word/document.xml"));
}

#[test]
fn a_macs_extra_files_arent_photos() {
    let zip = zip_of(&[("IMG_1.jpg", b"photo"), ("__MACOSX/._IMG_1.jpg", b"extra")]);
    let listing = Bundle::new(&[("mac.zip", &zip)]).list(limits());
    assert_eq!(listing.at("IMG_1.jpg").kind, Kind::Photo);
    assert_eq!(listing.at("__MACOSX/._IMG_1.jpg").kind, Kind::Other);
}

#[test]
fn a_container_met_twice_is_opened_once() {
    let inner = zip_of(&[("song.mp3", b"not really a song\n")]);
    let outer = zip_of(&[("a.zip", &inner), ("b.zip", &inner)]);
    let listing = Bundle::new(&[("outer.zip", &outer)]).list(limits());
    let first = listing.at("a.zip");
    assert_eq!((first.opened, first.problem), (Some(Opened::Opened), None));
    let second = listing.at("b.zip");
    assert_eq!(second.same_as, Some(first.id));
    assert_eq!(second.problem, Some(Problem::AlreadyOpened));
    assert_eq!(second.sha256, first.sha256);
    listing.at("song.mp3");
}

#[test]
fn an_entry_reads_the_same_after_its_saved() {
    let listing = list_with(&Source::Files(vec![fixture("gnu.tar.gz")]), limits());
    for entry in &listing.entries {
        let saved = serde_json::to_string(entry).unwrap();
        assert_eq!(&serde_json::from_str::<Entry>(&saved).unwrap(), entry);
    }
    let tar = serde_json::to_value(listing.at("gnu.tar.gz")).unwrap();
    assert_eq!(tar["format"], "tar.gz");
    assert_eq!(
        (&tar["opened"], &tar["kind"]),
        (&"opened".into(), &"bundle".into())
    );
}

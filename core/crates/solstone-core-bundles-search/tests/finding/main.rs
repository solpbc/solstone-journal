// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Finding files in bundles that were saved to a drive. The drive is a folder,
//! and it isn't needed for any of this.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};

use solstone_core_bundles::{
    Disks, DriveKind, Kind, NotBound, Recovery, Rest, Room, WorkError, Workspace,
};
use solstone_core_bundles_search::{By, Hit, Hits, Query, Search, SearchError, Why};
use tempfile::TempDir;

mod copies;
mod files;
mod folders;

const KEY: &str = "0123456789ABCDEFGHJKMNPQRSTVWXYZ0123456789ABCDEFGHJKMNPQRSTVWXYZ";

struct Plenty(AtomicI64);

impl Room for Plenty {
    fn spare(&self) -> io::Result<i64> {
        Ok(self.0.load(Ordering::Relaxed))
    }
}

struct Key;

impl Recovery for Key {
    fn key(&self) -> io::Result<Option<String>> {
        Ok(Some(KEY.to_owned()))
    }

    fn typed_at(&self) -> io::Result<Option<i64>> {
        Ok(Some(0))
    }

    fn bind(&self) -> Result<String, NotBound> {
        Ok(KEY.to_owned())
    }
}

struct Drive;

impl Disks for Drive {
    fn share(&self, _: &Path, _: &Path) -> Option<bool> {
        Some(false)
    }

    fn free(&self, _: &Path) -> io::Result<u64> {
        Ok(1 << 40)
    }

    fn volumes(&self) -> Vec<PathBuf> {
        Vec::new()
    }
}

/// A journal with a drive.
struct Desk {
    journal: TempDir,
    drive: TempDir,
    place: String,
    room: Plenty,
    /// What was asked for, so that a journal's bundles can be made the same.
    ids: RefCell<Vec<String>>,
}

impl Desk {
    fn new() -> Self {
        let within = std::env::temp_dir().canonicalize().unwrap();
        let folder = || tempfile::tempdir_in(&within).unwrap();
        let (journal, drive) = (folder(), folder());
        let room = Plenty(AtomicI64::new(1 << 40));
        let place = Workspace::new(journal.path(), &room, Arc::default())
            .with_places(&Drive, &Key)
            .add_place(drive.path(), DriveKind::External);
        let place = place.unwrap().id;
        Self {
            journal,
            drive,
            place,
            room,
            ids: RefCell::default(),
        }
    }

    fn workspace(&self) -> Workspace<'_> {
        Workspace::new(self.journal.path(), &self.room, Arc::default()).with_places(&Drive, &Key)
    }

    /// Lists a bundle with these files, and gives its id.
    fn list(&self, files: &[(&str, &[u8])]) -> String {
        let source = tempfile::tempdir().unwrap();
        for (path, contents) in files {
            let path = source.path().join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, contents).unwrap();
        }
        self.add(source.path())
    }

    /// The same with a folder that's there.
    fn add(&self, source: &Path) -> String {
        let given = [source.to_path_buf()];
        let bundle = self.workspace().add(&given, None, false).unwrap();
        assert_eq!(bundle.rest, Rest::Listed);
        self.save(&bundle.id);
        bundle.id
    }

    fn save(&self, id: &str) {
        self.workspace().save_to(id, &self.place).unwrap();
        let shown = self.workspace().show(id);
        assert!(matches!(shown, Err(WorkError::NoSuchBundle)), "{shown:?}");
        self.ids.borrow_mut().push(id.to_owned());
    }

    fn ask(&self, query: &Query) -> Result<Hits, SearchError> {
        let stop = AtomicBool::new(false);
        Search::new(self.journal.path(), &self.room, &stop).find(query)
    }

    fn find(&self, words: &str) -> Hits {
        self.ask(&words_only(words)).unwrap()
    }

    /// The paths of all hits, with what had the words.
    fn paths(&self, words: &str) -> Vec<(By, String)> {
        let hits = self.find(words);
        assert_eq!(hits.not_searched, []);
        hits.hits.iter().map(|hit| (hit.by, path(hit))).collect()
    }

    fn searching<T>(&self, act: impl FnOnce(&Search<'_>) -> T) -> T {
        let stop = AtomicBool::new(false);
        act(&Search::new(self.journal.path(), &self.room, &stop))
    }

    fn folder(&self) -> PathBuf {
        self.journal.path().join("indexer/bundles")
    }

    /// The files that are there for searching.
    fn files(&self) -> BTreeSet<String> {
        let Ok(files) = fs::read_dir(self.folder()) else {
            return BTreeSet::new();
        };
        let name = |file: io::Result<fs::DirEntry>| file.unwrap().file_name();
        let names = files.map(|file| name(file).into_string().unwrap());
        names.collect()
    }

    fn search_file(&self, id: &str) -> PathBuf {
        self.folder().join(format!("{id}-1.sqlite"))
    }

    fn batch(&self, id: &str, name: &str) -> PathBuf {
        let bundles = self.journal.path().join("bundles");
        bundles.join(id).join("batches/1").join(name)
    }
}

fn words_only(words: &str) -> Query {
    Query {
        words: words.to_owned(),
        limit: 100,
        ..Query::default()
    }
}

fn path(hit: &Hit) -> String {
    hit.path.join(" > ")
}

fn zip_of(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(io::Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default();
    for (name, contents) in files {
        zip.start_file(*name, options).unwrap();
        zip.write_all(contents).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

/// Bytes that don't pack.
fn noise(seed: u64, length: usize) -> Vec<u8> {
    let mut state = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1;
    let next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state.to_le_bytes()
    };
    let mut bytes: Vec<u8> = std::iter::repeat_with(next)
        .flatten()
        .take(length + 8)
        .collect();
    bytes.truncate(length);
    bytes
}

#[test]
fn by_name_and_by_words() {
    let desk = Desk::new();
    let inner = zip_of(&[
        ("Lisbon/notes.txt", b"We took tram 28 to the castle."),
        ("Lisbon/tram.txt", b"Nothing to see."),
    ]);
    let first = desk.list(&[
        ("a tram ticket.txt", b"It was three euros."),
        ("trips.zip", &inner),
        ("tram/rail.bin", b"\0\x01\x02"),
        (
            "tickets.txt",
            "Two for the TRAM,\n\n one for the café".as_bytes(),
        ),
    ]);
    let second = desk.list(&[("later/tram.md", b"# a tram"), ("else.txt", b"no")]);
    let (name, text, folders) = (By::Name, By::Text, By::Folders);
    let at = |by, path: &str| (by, path.to_owned());
    assert_eq!(
        desk.paths("tram"),
        [
            at(name, "a tram ticket.txt"),
            // Folders are found, too.
            at(name, "tram"),
            at(name, "trips.zip > Lisbon/tram.txt"),
            at(name, "later/tram.md"),
            at(text, "tickets.txt"),
            at(text, "trips.zip > Lisbon/notes.txt"),
            at(folders, "tram/rail.bin"),
        ]
    );
    let hits = desk.find("tram");
    let places: Vec<_> = hits
        .bundles
        .iter()
        .map(|at| (&at.bundle, at.files))
        .collect();
    assert_eq!(places, [(&first, 6), (&second, 1)]);
    assert_eq!(
        hits.hits[4].line.as_deref(),
        Some("Two for the TRAM, one for the café")
    );
    // All of the words have to be there, wherever each is.
    assert_eq!(
        desk.paths("lisbon castle"),
        [at(folders, "trips.zip > Lisbon/notes.txt")]
    );
    assert_eq!(
        desk.paths("tram castle"),
        [at(text, "trips.zip > Lisbon/notes.txt")]
    );
    assert_eq!(desk.paths("tickets tram"), [at(text, "tickets.txt")]);
    assert_eq!(desk.paths("CAFE"), [at(text, "tickets.txt")]);
    assert_eq!(desk.paths("tram 28").len(), 1);
    assert_eq!(desk.paths("tick").len(), 2);
    assert_eq!(desk.paths("tick "), []);
    assert_eq!(desk.paths("nowhere"), []);
    assert_eq!(desk.paths("\"* OR tram"), []);
    assert_eq!(desk.paths("++"), []);

    // Any page of it is a part of the whole.
    let all = desk.paths("tram");
    for limit in 1..=8 {
        let (mut after, mut found) = (0, Vec::new());
        loop {
            let page = desk
                .ask(&Query {
                    after,
                    limit,
                    ..words_only("tram")
                })
                .unwrap();
            assert_eq!(page.bundles, hits.bundles);
            found.extend(page.hits.iter().map(|hit| (hit.by, path(hit))));
            let Some(next) = page.next else { break };
            assert_eq!(next, after + limit);
            after = next;
        }
        assert_eq!(found, all, "{limit}");
    }
    let one = |change: fn(&mut Query)| {
        let mut query = words_only("tram");
        change(&mut query);
        let hits = desk.ask(&query).unwrap();
        let files: u64 = hits.bundles.iter().map(|at| at.files).sum();
        assert_eq!(files, hits.hits.len() as u64);
        files
    };
    assert_eq!(one(|query| query.kind = Some(Kind::Document)), 5);
    assert_eq!(one(|query| query.kind = Some(Kind::Photo)), 0);
    assert_eq!(one(|query| query.not_saved = true), 0);
    // Without a word, every file of a kind is found, and nothing at all when
    // there's a word that nothing can be searched by.
    let documents = |query: &mut Query| {
        query.words.clear();
        query.kind = Some(Kind::Document);
    };
    assert!(one(documents) > 5);
    let nothing = |query: &mut Query| {
        query.words = "++".into();
        query.kind = Some(Kind::Document);
    };
    assert_eq!(one(nothing), 0);
    assert_eq!(one(|query| query.words.clear()), 0);
    let query = Query {
        bundle: Some(second.clone()),
        ..words_only("tram")
    };
    assert_eq!(desk.ask(&query).unwrap().bundles.len(), 1);
    let query = Query {
        bundle: Some("0".repeat(32)),
        ..words_only("tram")
    };
    assert!(matches!(desk.ask(&query), Err(SearchError::NoSuchBundle)));

    // The drive isn't needed.
    fs::remove_dir_all(desk.drive.path()).unwrap();
    fs::remove_dir_all(desk.folder()).unwrap();
    assert_eq!(desk.paths("tram"), all);
}

#[test]
fn in_many_scripts() {
    let desk = Desk::new();
    desk.list(&[
        ("1.txt", "昨日、東京へ行きました。".as_bytes()),
        ("2.txt", "เราไปตลาดน้ำและกินข้าว".as_bytes()),
        ("3.txt", "เสื้อสีขาว".as_bytes()),
        ("4.txt", "यह हिन्दी में है".as_bytes()),
        // As an old Mac has it.
        ("\u{1109}\u{1165}\u{110b}\u{116e}\u{11af}.txt", b"-"),
        ("5.txt", "I don\u{2019}t know, and it's not C.".as_bytes()),
        ("6.txt", b"cats"),
    ]);
    for (words, found) in [
        ("東京", &["1.txt"][..]),
        ("京東", &[]),
        ("ตลาด", &["2.txt"]),
        ("ข้าว", &["2.txt"]),
        ("ขาว", &["3.txt"]),
        ("हिन्दी", &["4.txt"]),
        ("서울", &["\u{1109}\u{1165}\u{110b}\u{116e}\u{11af}.txt"]),
        ("don't", &["5.txt"]),
        ("NOT", &["5.txt"]),
        ("C++", &["5.txt"]),
        ("c", &["5.txt"]),
        ("ca", &[]),
        ("cat", &["6.txt"]),
        ("서", &["\u{1109}\u{1165}\u{110b}\u{116e}\u{11af}.txt"]),
    ] {
        let paths: Vec<_> = desk
            .paths(words)
            .into_iter()
            .map(|(_, path)| path)
            .collect();
        assert_eq!(paths, found, "{words}");
    }
}

#[test]
fn what_isnt_saved() {
    let desk = Desk::new();
    let source = tempfile::tempdir().unwrap();
    for name in ["one.txt", "two.txt"] {
        fs::write(source.path().join(name), format!("a ferry in {name}")).unwrap();
    }
    let given = [source.path().to_path_buf()];
    let id = desk.workspace().add(&given, None, false).unwrap().id;
    // It's only searched once it's saved.
    let hits = desk.find("ferry");
    assert_eq!((hits.hits.len(), hits.waiting), (0, 1));
    fs::remove_file(source.path().join("two.txt")).unwrap();
    let workspace = desk.workspace();
    workspace.save_to(&id, &desk.place).unwrap();
    let saving = workspace.show(&id).unwrap().saving.unwrap();
    let yes = saving.left.unwrap().id.unwrap();
    workspace.save_without(&id, &desk.place, &yes).unwrap();
    // Its name is still known, and nothing in it.
    let hits = desk.find("ferry");
    assert_eq!((hits.hits.len(), hits.waiting), (1, 0));
    let hits = desk.find("two");
    assert!(hits.hits[0].not_saved && hits.hits[0].by == By::Name);
    let query = Query {
        not_saved: true,
        ..words_only("txt")
    };
    let hits = desk.ask(&query).unwrap();
    assert_eq!(hits.hits.len(), 1);
    assert_eq!(path(&hits.hits[0]), "two.txt");
    // The same without a word.
    for words in ["", " "] {
        let query = Query {
            not_saved: true,
            ..words_only(words)
        };
        let hits = desk.ask(&query).unwrap();
        assert_eq!((hits.hits.len(), hits.hits[0].by), (1, By::Name));
    }
}

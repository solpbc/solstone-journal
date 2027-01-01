// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The search files: they can go or go bad at any time.

use std::time::{Duration, SystemTime};

use solstone_core_bundles::{Parts, is_gone};

use super::*;

fn three(desk: &Desk) -> [String; 3] {
    [1_u8, 2, 3].map(|n| {
        let text = format!("a tram in bundle {n}");
        desk.list(&[("tram.txt", text.as_bytes()), ("n.bin", &[n])])
    })
}

/// Whatever happened to a search file, it finds the same.
#[test]
fn they_are_made_again() {
    let desk = Desk::new();
    let ids = three(&desk);
    let all = desk.paths("tram");
    assert_eq!(all.len(), 3);
    let files = desk.files();
    assert_eq!(
        files,
        ids.iter().map(|id| format!("{id}-1.sqlite")).collect()
    );
    let file = desk.search_file(&ids[1]);
    #[cfg(unix)]
    for (path, only_us) in [(desk.folder(), 0o700), (file.clone(), 0o600)] {
        use std::os::unix::fs::PermissionsExt;
        let permissions = fs::metadata(path).unwrap().permissions();
        assert_eq!(permissions.mode() & 0o777, only_us);
    }
    let whole = fs::read(&file).unwrap();
    let with = |change: &dyn Fn(&mut Vec<u8>)| {
        let mut bytes = whole.clone();
        change(&mut bytes);
        fs::write(&file, bytes).unwrap();
    };
    type Change<'a> = (&'a str, &'a dyn Fn(&mut Vec<u8>));
    let changes: [Change<'_>; 6] = [
        ("empty", &|bytes| bytes.clear()),
        ("short", &|bytes| bytes.truncate(whole.len() / 2)),
        ("one byte short", &|bytes| bytes.truncate(whole.len() - 1)),
        ("no first page", &|bytes| bytes[..4096].fill(7)),
        ("nothing after it", &|bytes| bytes[4096..].fill(0)),
        ("another version", &|bytes| {
            // The text in its first table starts with it.
            let id = &fs::read_to_string(desk.batch(&ids[1], "batch.json")).unwrap();
            let id: serde_json::Value = serde_json::from_str(id).unwrap();
            let is = format!("3 {}", id["contents"]["sha256"].as_str().unwrap());
            let at = bytes
                .windows(is.len())
                .position(|part| part == is.as_bytes());
            bytes[at.unwrap()] = b'0';
        }),
    ];
    for (name, change) in changes {
        with(change);
        assert_eq!(desk.paths("tram"), all, "{name}");
        assert_eq!(desk.files(), files, "{name}");
        let now = fs::read(&file).unwrap();
        assert!(now.len() == whole.len(), "{name}");
    }
    // Another bundle's file isn't its own.
    fs::copy(desk.search_file(&ids[0]), &file).unwrap();
    assert_eq!(desk.paths("tram"), all);
    fs::remove_file(&file).unwrap();
    assert_eq!(desk.paths("tram"), all);
    fs::remove_dir_all(desk.journal.path().join("indexer")).unwrap();
    assert_eq!(desk.paths("tram"), all);
}

/// A damaged batch is named, and only read again once it's another.
#[test]
fn a_damaged_batch_holds_nothing_up() {
    let desk = Desk::new();
    let ids = three(&desk);
    assert_eq!(desk.paths("tram").len(), 3);
    let named = |hits: &Hits| -> Vec<_> {
        let named = hits.not_searched.iter();
        named.map(|not| (not.bundle.clone(), not.why)).collect()
    };
    for name in ["contents", "insides"] {
        let path = desk.batch(&ids[1], name);
        let whole = fs::read(&path).unwrap();
        let write = |bytes: &[u8], day: u64| {
            fs::write(&path, bytes).unwrap();
            let day = SystemTime::UNIX_EPOCH + Duration::from_secs(day * 86400);
            fs::File::open(&path).unwrap().set_modified(day).unwrap();
        };
        let mut other = whole.clone();
        let at = other.windows(4).position(|part| part == b"tram").unwrap();
        other[at] = b'T';
        for (day, bytes) in [(1, &whole[..whole.len() - 1]), (2, &other), (3, &[])] {
            fs::remove_file(desk.search_file(&ids[1])).unwrap();
            write(bytes, day);
            for _ in 0..2 {
                let hits = desk.find("tram");
                assert_eq!(hits.hits.len(), 2);
                assert_eq!(named(&hits), [(ids[1].clone(), Why::NoRecord)]);
            }
            let unread = desk.folder().join(format!("{}-1.unread", ids[1]));
            assert_eq!(unread.exists(), day == 2);
            if day == 2 {
                // It looks the same, so it isn't read again.
                write(&whole, day);
                assert_eq!(desk.find("tram").hits.len(), 2);
            }
            write(&whole, 10 + day);
            assert_eq!(desk.paths("tram").len(), 3);
            assert!(!unread.exists());
        }
        // While there's a search file, it still answers, and what can't be
        // read is left out.
        write(&whole[..1], 20);
        let hits = desk.find("tram");
        if name == "contents" {
            assert_eq!(named(&hits), [(ids[1].clone(), Why::NoRecord)]);
        }
        write(&whole, 21);
        assert_eq!(desk.paths("tram").len(), 3);
    }
    let record = desk.batch(&ids[2], "batch.json");
    fs::write(&record, "{").unwrap();
    let hits = desk.find("tram");
    assert_eq!(named(&hits), [(ids[2].clone(), Why::NoRecord)]);
}

#[test]
fn without_room_it_says_how_much() {
    let desk = Desk::new();
    let ids = three(&desk);
    assert_eq!(desk.find("tram").hits.len(), 3);
    fs::remove_file(desk.search_file(&ids[0])).unwrap();
    let length = |name| fs::metadata(desk.batch(&ids[0], name)).unwrap().len();
    let wanted = 2 * (length("contents") + length("insides"));
    desk.room.0.store(-5, Ordering::Relaxed);
    let hits = desk.find("tram");
    assert_eq!(hits.hits.len(), 2);
    let why = Why::NoRoom {
        free_up: wanted + 5,
    };
    assert_eq!(hits.not_searched[0].why, why);
    assert_eq!(desk.files().len(), 2);
    let wanted = i64::try_from(wanted).unwrap();
    desk.room.0.store(wanted - 1, Ordering::Relaxed);
    assert_eq!(desk.find("tram").hits.len(), 2);
    desk.room.0.store(wanted, Ordering::Relaxed);
    assert_eq!(desk.find("tram").hits.len(), 3);
}

/// Once a bundle is gone, no word of it is left.
#[test]
fn nothing_is_left_of_a_removed_bundle() {
    let desk = Desk::new();
    let ids = three(&desk);
    let all = desk.paths("tram");
    // Half-made ones, of a bundle that's gone and of one that isn't.
    let half = |id: &str, name: &str| {
        let path = desk.folder().join(format!("{id}-1.{name}.new"));
        fs::write(&path, "a tram").unwrap();
        path
    };
    let (gone, new, old) = (
        half(&ids[0], "aa"),
        half(&ids[1], "bb"),
        half(&ids[1], "cc"),
    );
    let two_days = SystemTime::now() - Duration::from_secs(2 * 86400);
    fs::File::open(&old)
        .unwrap()
        .set_modified(two_days)
        .unwrap();
    fs::remove_dir_all(desk.journal.path().join("bundles").join(&ids[0])).unwrap();
    assert_eq!(desk.paths("tram"), all[1..]);
    assert!(!gone.exists() && !old.exists() && new.exists());
    assert!(!desk.search_file(&ids[0]).exists());

    // Or right away, half-made ones included.
    let half = half(&ids[2], "dd");
    fs::write(desk.folder().join(format!("{}-1.unread", ids[2])), "x").unwrap();
    fs::remove_dir_all(desk.journal.path().join("bundles").join(&ids[2])).unwrap();
    forget(desk.journal.path(), &ids[2]);
    assert!(!half.exists());
    assert!(desk.files().iter().all(|name| name.starts_with(&ids[1])));
    assert_eq!(desk.paths("tram"), all[1..2]);
    forget(desk.journal.path(), &ids[2]);
}

/// Many searches at once, while a bundle is added and another one goes.
#[test]
fn many_at_once() {
    let desk = Desk::new();
    let ids = three(&desk);
    let source = tempfile::tempdir().unwrap();
    fs::write(source.path().join("tram.txt"), "the fourth tram").unwrap();
    let (journal, room) = (desk.journal.path(), &desk.room);
    let search = || {
        let stop = AtomicBool::new(false);
        Search::new(journal, room, &stop)
            .find(&words_only("tram"))
            .unwrap()
    };
    let over = AtomicBool::new(false);
    std::thread::scope(|scope| {
        let searches: Vec<_> = (0..6)
            .map(|n| {
                let (over, search, ids) = (&over, &search, &ids);
                scope.spawn(move || {
                    let mut most = 0;
                    while !over.load(Ordering::Relaxed) {
                        let hits = search();
                        // Only the one that's removed all the time.
                        let not = hits.not_searched.iter().map(|not| (&not.bundle, not.why));
                        assert!(not.clone().all(|not| not == (&ids[0], Why::NotNow)));
                        let is_not = not.count() > 0;
                        let found = hits.hits.len() + usize::from(is_not);
                        assert!((2..=4).contains(&found), "{found}");
                        for id in &ids[usize::from(is_not)..2] {
                            assert!(hits.hits.iter().any(|hit| hit.bundle == *id));
                        }
                        most = most.max(hits.hits.len());
                        if n == 0 {
                            let _ = fs::remove_file(desk_file(journal, &ids[0]));
                        }
                    }
                    most
                })
            })
            .collect();
        let ends = Ends(&over);
        let given = [source.path().to_path_buf()];
        let bundle = desk.workspace().add(&given, None, false).unwrap();
        desk.save(&bundle.id);
        while search().hits.len() < 4 {}
        // The Trash takes a bundle whole.
        let trash = journal.join("trash");
        fs::rename(journal.join("bundles").join(&ids[2]), trash).unwrap();
        forget(journal, &ids[2]);
        while search().hits.len() > 3 {}
        drop(ends);
        for one in searches {
            assert!(one.join().unwrap() >= 3);
        }
    });
    assert_eq!(search().hits.len(), 3);
    assert!(desk.files().iter().all(|name| !name.starts_with(&ids[2])));
    assert!(desk.files().iter().all(|name| name.ends_with("-1.sqlite")));
}

/// What the Trash does when it takes a bundle.
fn forget(journal: &Path, id: &str) {
    for file in fs::read_dir(journal.join("indexer/bundles")).unwrap() {
        let file = file.unwrap();
        if file.file_name().to_str().unwrap().starts_with(id) {
            // A search can have tidied it up already.
            match fs::remove_file(file.path()) {
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                removed => removed.unwrap(),
            }
        }
    }
}

/// Says that it's over, also when whoever has it fails.
struct Ends<'a>(&'a AtomicBool);

impl Drop for Ends<'_> {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

fn desk_file(journal: &Path, id: &str) -> PathBuf {
    journal
        .join("indexer/bundles")
        .join(format!("{id}-1.sqlite"))
}

#[test]
fn it_can_be_stopped() {
    let desk = Desk::new();
    three(&desk);
    let stop = AtomicBool::new(true);
    let search = Search::new(desk.journal.path(), &desk.room, &stop);
    let query = words_only("tram");
    assert!(matches!(search.find(&query), Err(SearchError::Stopped)));
    assert!(desk.files().is_empty());
    stop.store(false, Ordering::Relaxed);
    assert_eq!(search.find(&query).unwrap().hits.len(), 3);
}

/// One that's removed while somebody asks is gone, and never damaged.
#[test]
fn gone_while_somebody_looks() {
    let desk = Desk::new();
    let id = desk.list(&[("tram.txt", b"a tram")]);
    let bundles = desk.journal.path().join("bundles");
    let all: Vec<_> = (0..400)
        .map(|n| bundles.join(format!("{}{n:03x}", &id[..id.len() - 3])))
        .filter(|copy| !copy.exists())
        .collect();
    for copy in &all {
        let batch = copy.join("batches/1");
        fs::create_dir_all(&batch).unwrap();
        for name in ["bundle.json", "batches/1/batch.json"] {
            fs::copy(bundles.join(&id).join(name), copy.join(name)).unwrap();
        }
    }
    let look = || {
        let saved = desk.workspace().saved_bundles().unwrap();
        let parts = Parts::of(desk.journal.path()).unwrap();
        assert_eq!(saved.no_record.len() + parts.no_record.len(), 0);
        saved.saved.len()
    };
    assert_eq!(look(), all.len() + 1);
    let away = desk.journal.path().join("away");
    fs::create_dir(&away).unwrap();
    std::thread::scope(|scope| {
        let moving = scope.spawn(|| {
            for (n, copy) in all.iter().enumerate() {
                fs::rename(copy, away.join(n.to_string())).unwrap();
                std::thread::sleep(Duration::from_millis(1));
            }
        });
        while look() > 1 && !moving.is_finished() {}
    });
    assert_eq!(look(), 1);
}

/// Nor is it damaged for somebody who was going through it right then.
#[test]
fn gone_while_somebody_goes_through_it() {
    let desk = Desk::new();
    let id = desk.list(&[("tram.txt", b"a tram"), ("a/b.txt", b"b")]);
    let bundles = desk.journal.path().join("bundles");
    let all: Vec<_> = (0..40)
        .map(|n| format!("{}{n:03x}", &id[..id.len() - 3]))
        .filter(|copy| !bundles.join(copy).exists())
        .collect();
    for copy in &all {
        let to = bundles.join(copy);
        fs::create_dir_all(to.join("batches/1")).unwrap();
        fs::copy(
            bundles.join(&id).join("bundle.json"),
            to.join("bundle.json"),
        )
        .unwrap();
        for file in fs::read_dir(bundles.join(&id).join("batches/1")).unwrap() {
            let file = file.unwrap();
            fs::copy(file.path(), to.join("batches/1").join(file.file_name())).unwrap();
        }
    }
    let inside = |copy: &str| desk.searching(|search| search.inside(copy, None, 0, 9));
    assert_eq!(inside(&all[0]).unwrap().entries.len(), 2);
    let away = desk.journal.path().join("away");
    fs::create_dir(&away).unwrap();
    std::thread::scope(|scope| {
        let moving = scope.spawn(|| {
            for copy in &all {
                fs::rename(bundles.join(copy), away.join(copy)).unwrap();
                forget(desk.journal.path(), copy);
                std::thread::sleep(Duration::from_millis(5));
            }
        });
        for copy in &all {
            loop {
                match inside(copy) {
                    Ok(_) => assert!(!moving.is_finished() || is_gone(desk.journal.path(), copy)),
                    Err(SearchError::NoSuchBundle) => break,
                    other => panic!("{other:?}"),
                }
            }
        }
    });
}

/// Whoever only looks at what's ready makes nothing, and says what isn't.
#[test]
fn only_what_is_ready() {
    let desk = Desk::new();
    let id = desk.list(&[("tram.txt", b"b")]);
    let stop = AtomicBool::new(false);
    let only = || Search::new(desk.journal.path(), &desk.room, &stop).only_ready();
    let hits = only().find(&words_only("tram")).unwrap();
    assert!(hits.hits.is_empty() && desk.files().is_empty());
    let why: Vec<_> = hits
        .not_searched
        .iter()
        .map(|not| (&not.bundle, not.why))
        .collect();
    assert_eq!(why, [(&id, Why::GettingReady)]);
    let inside = only().inside(&id, None, 0, 9);
    assert!(matches!(
        inside,
        Err(SearchError::NotSearched(Why::GettingReady))
    ));
    desk.searching(|search| search.prepare(&id)).unwrap();
    assert_eq!(only().find(&words_only("tram")).unwrap().hits.len(), 1);
    // A damaged one goes, so that the next to make them makes it again.
    fs::write(desk.search_file(&id), "no database").unwrap();
    let hits = only().find(&words_only("tram")).unwrap();
    assert_eq!(hits.not_searched[0].why, Why::GettingReady);
    assert!(desk.files().is_empty());
    assert_eq!(desk.find("tram").hits.len(), 1);
}

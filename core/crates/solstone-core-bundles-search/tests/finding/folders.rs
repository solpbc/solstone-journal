// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Going through a bundle folder by folder.

use solstone_core_bundles_search::{Inside, Open, Row, SearchError};

use crate::{Desk, zip_of};

/// What's in one, as `name/ count` for folders and `name` for files, with a `+`
/// when it can be opened.
fn names(inside: &Inside) -> Vec<String> {
    let name = |row: &Row| match row {
        Row::Folder(folder) => format!("{}/ {}", folder.name, folder.files),
        Row::File(file) => format!(
            "{}{}",
            file.name,
            if file.open.is_some() { "+" } else { "" }
        ),
    };
    inside.entries.iter().map(name).collect()
}

fn way(inside: &Inside) -> Vec<&str> {
    inside.around.iter().map(|at| at.name.as_str()).collect()
}

fn open(inside: &Inside, name: &str) -> Option<Open> {
    inside.entries.iter().find_map(|row| match row {
        Row::Folder(folder) => (folder.name == name).then_some(folder.open),
        Row::File(file) => file.open.filter(|_| file.name == name),
    })
}

#[test]
fn down_and_up_again() {
    let desk = Desk::new();
    let inner = zip_of(&[("deep/er/x.txt", b"x"), ("y.txt", b"y")]);
    let outer = zip_of(&[
        ("Photos/2009/beach.txt", b"sea"),
        ("in.zip", &inner),
        ("Photos/all.txt", b"all"),
    ]);
    let id = desk.list(&[
        ("b.txt", b"b"),
        ("a.zip", &outer),
        ("docs/one.txt", b"1"),
        ("docs/old/two.txt", b"2"),
        ("docs/old/three.txt", b"3"),
        ("zoo/last.txt", b"4"),
    ]);
    let look = |open| {
        desk.searching(|search| search.inside(&id, open, 0, 100))
            .unwrap()
    };
    let top = look(None);
    assert_eq!(names(&top), ["docs/ 3", "zoo/ 1", "a.zip+", "b.txt"]);
    assert!(way(&top).is_empty() && top.next.is_none());
    let docs = look(open(&top, "docs"));
    assert_eq!(names(&docs), ["old/ 2", "one.txt"]);
    let old = look(open(&docs, "old"));
    assert_eq!(names(&old), ["three.txt", "two.txt"]);
    assert_eq!(way(&old), ["docs", "old"]);
    // Into a zip, a folder in it, and one more zip.
    let zip = look(open(&top, "a.zip"));
    assert_eq!(names(&zip), ["Photos/ 2", "in.zip+"]);
    assert_eq!(way(&zip), ["a.zip"]);
    let within = look(open(&zip, "in.zip"));
    assert_eq!(names(&within), ["deep/ 1", "y.txt"]);
    let er = look(open(&look(open(&within, "deep")), "er"));
    assert_eq!(names(&er), ["x.txt"]);
    assert_eq!(way(&er), ["a.zip", "in.zip", "deep", "er"]);
    // Every step of the way leads back.
    for (n, at) in er.around.iter().enumerate() {
        assert_eq!(look(Some(at.open)).around, er.around[..=n]);
    }
}

#[test]
fn a_page_at_a_time() {
    let desk = Desk::new();
    let all: Vec<_> = (0..7)
        .map(|n| format!("f{n}/a.txt"))
        .chain((0..9).map(|n| format!("{n}.txt")))
        .collect();
    let files: Vec<(&str, &[u8])> = all.iter().map(|path| (path.as_str(), &b"x"[..])).collect();
    let id = desk.list(&files);
    let whole = desk
        .searching(|search| search.inside(&id, None, 0, 100))
        .unwrap();
    assert_eq!(names(&whole).len(), 16);
    for limit in [1, 3, 7, 8, 15, 16, 17] {
        let (mut seen, mut after) = (Vec::new(), Some(0));
        while let Some(from) = after {
            let page = desk
                .searching(|search| search.inside(&id, None, from, limit))
                .unwrap();
            assert!(page.entries.len() as u64 <= limit);
            seen.extend(names(&page));
            after = page.next;
        }
        assert_eq!(seen, names(&whole), "{limit}");
    }
}

#[test]
fn what_isnt_there() {
    let desk = Desk::new();
    let id = desk.list(&[("a/b.txt", b"b")]);
    for open in ["1-99", "1-0", "1--5"] {
        let none = desk.searching(|search| search.inside(&id, open.parse().ok(), 0, 9));
        assert!(matches!(none, Err(SearchError::NoSuchFile)), "{open}");
    }
    let none = desk.searching(|search| search.inside(&id, "2-1".parse().ok(), 0, 9));
    assert!(matches!(none, Err(SearchError::NoSuchBundle)));
}

/// Names in a zip can be anything, and a folder can be there by name only.
#[test]
fn names_that_nobody_expects() {
    let desk = Desk::new();
    let long = "n/".repeat(500) + "end.txt";
    let zip = zip_of(&[
        ("../up.txt", b"1"),
        ("a//b.txt", b"2"),
        ("same", b"3"),
        ("same/in.txt", b"4"),
        (&long, b"5"),
        ("back/one.txt", b"6"),
        ("a/c.txt", b"7"),
    ]);
    let id = desk.list(&[("z.zip", &zip)]);
    let look = |open| {
        desk.searching(|search| search.inside(&id, open, 0, 100))
            .unwrap()
    };
    let inside = look(open(&look(None), "z.zip"));
    assert_eq!(
        names(&inside),
        ["../ 1", "a/ 2", "back/ 1", "n/ 1", "same/ 1", "same"]
    );
    assert_eq!(names(&look(open(&inside, "a"))), ["b.txt", "c.txt"]);
    // Very deep ones stop somewhere, with the file in the last of them.
    let (mut at, mut deep) = (look(open(&inside, "n")), 1);
    while let Some(next) = open(&at, "n") {
        (at, deep) = (look(Some(next)), deep + 1);
    }
    assert_eq!(deep, 63);
    assert!(names(&at)[0].ends_with("n/end.txt"));
}

#[test]
fn the_years_come_with_the_bundle() {
    let desk = Desk::new();
    desk.list(&[("a.txt", b"b"), ("b.bin", b"c")]);
    let saved = desk.workspace().saved_bundles().unwrap().saved;
    // Only one of them is somebody's, and both are from now.
    assert_eq!(saved[0].years.0.values().sum::<u64>(), 1);
}

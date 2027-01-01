// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What's there twice.

use solstone_core_bundles_search::{In, Total};

use super::*;

const KIB: usize = 1024;

fn total(files: u64, bytes: usize) -> Total {
    Total {
        files,
        bytes: bytes as u64,
        at_most: false,
    }
}

/// A container that's a copy counts once, and nothing in it does.
#[test]
fn three_bundles() {
    let desk = Desk::new();
    let photo = |seed: u8, length: usize| [noise(seed.into(), length), vec![0; 9 * KIB]].concat();
    let (a, b, c) = (photo(1, 100 * KIB), photo(2, 200 * KIB), photo(3, 50 * KIB));
    let trip = zip_of(&[("a.jpg", &a), ("b.jpg", &b)]);
    let one = desk.list(&[("a.jpg", &a), ("trip.zip", &trip), ("empty", b"")]);
    let two = desk.list(&[
        ("trip.zip", &trip),
        ("b.jpg", &b),
        ("c.jpg", &c),
        ("empty", b""),
    ]);
    let three = desk.list(&[("other name", &c), ("a.jpg", &a), ("again/a.jpg", &a)]);

    let of = |id: &str| desk.searching(|search| search.copies(id, 0, 100)).unwrap();
    // In the first one, only the photo in the zip is a copy, and it takes less
    // there.
    let copies = of(&one);
    assert_eq!(copies.copies.len(), 1);
    assert_eq!(copies.copies[0].path, ["trip.zip", "a.jpg"]);
    let packed = usize::try_from(copies.copies[0].bytes).unwrap();
    assert!((100 * KIB..102 * KIB).contains(&packed), "{packed}");
    assert_eq!(copies.total, total(1, packed));
    let first = &copies.copies[0].first;
    assert_eq!(
        (&first.bundle, &first.path[..]),
        (&one, &["a.jpg".to_owned()][..])
    );

    let copies = of(&two);
    assert_eq!(copies.total, total(2, trip.len() + b.len()));
    let paths: Vec<_> = copies.copies.iter().map(|copy| &copy.path[..]).collect();
    assert_eq!(paths, [["b.jpg"], ["trip.zip"]]);
    assert_eq!(copies.copies[0].first.path, ["trip.zip", "b.jpg"]);
    let copies = of(&three);
    assert_eq!(copies.total, total(3, c.len() + 2 * a.len()));
    assert!(copies.copies.iter().any(|copy| copy.first.bundle == two));

    let shared = desk
        .searching(|search| search.shared(None, 0, 100))
        .unwrap();
    let in_each: Vec<_> = shared
        .bundles
        .iter()
        .map(|at| (&at.bundle, at.total))
        .collect();
    let totals = [&one, &two, &three].map(|id| (id, of(id).total));
    assert_eq!(in_each, totals);
    let pairs: Vec<_> = shared
        .pairs
        .iter()
        .map(|pair| (&pair.first, &pair.later, pair.total))
        .collect();
    // What's in the second one's zip counts in none of them.
    assert_eq!(
        pairs,
        [
            (&one, &two, total(2, trip.len() + b.len())),
            (&one, &three, total(1, a.len())),
            (&two, &three, total(1, c.len())),
        ]
    );
    let page = desk.searching(|search| search.shared(None, 1, 1)).unwrap();
    assert_eq!((page.pairs.len(), page.next), (1, Some(2)));
    assert_eq!(page.pairs[0], shared.pairs[1]);
    // Only one of them, whether it came first or later.
    for (only, its) in [(&one, [0, 1]), (&two, [0, 2]), (&three, [1, 2])] {
        let of_one = desk
            .searching(|search| search.shared(Some(only), 0, 9))
            .unwrap();
        let pairs: Vec<_> = of_one.pairs.iter().collect();
        assert_eq!(pairs, its.map(|n| &shared.pairs[n]));
        assert_eq!(of_one.bundles.len(), 1);
        assert_eq!(&of_one.bundles[0].bundle, only);
    }
    let none = desk.searching(|search| search.shared(Some(&"0".repeat(32)), 0, 5));
    assert!(matches!(none, Err(SearchError::NoSuchBundle)));
    let page = desk
        .searching(|search| search.copies(&three, 2, 5))
        .unwrap();
    assert_eq!(
        (page.copies.len(), page.next, page.total.files),
        (1, None, 3)
    );
    let none = desk.searching(|search| search.copies(&"0".repeat(32), 0, 5));
    assert!(matches!(none, Err(SearchError::NoSuchBundle)));

    // Everywhere it's saved, inside of copies too.
    let hit = desk.find("other name").hits.remove(0);
    let about = desk
        .searching(|search| search.about(&three, hit.id))
        .unwrap();
    let c_in_two = desk.find("c.jpg").hits.remove(0);
    let place = In {
        bundle: two.clone(),
        id: c_in_two.id,
        path: vec!["c.jpg".into()],
    };
    assert_eq!(about.also_in, [place]);
    let hit = &desk.find("a.jpg").hits[0];
    let about = desk.searching(|search| search.about(&one, hit.id)).unwrap();
    let also: Vec<_> = about
        .also_in
        .iter()
        .map(|at| (&at.bundle, at.path.join(" > ")))
        .collect();
    let at = |id, path: &str| (id, path.to_owned());
    assert_eq!(
        also,
        [
            at(&one, "trip.zip > a.jpg"),
            at(&two, "trip.zip > a.jpg"),
            at(&three, "a.jpg"),
            at(&three, "again/a.jpg"),
        ]
    );
}

/// Nobody knows how much a file takes in something that's packed as a whole.
#[test]
fn at_most_that_much() {
    let text = "the same line\n".repeat(1000);
    let mut tar = tar::Builder::new(Vec::new());
    let mut header = tar::Header::new_ustar();
    header.set_size(text.len() as u64);
    header.set_mode(0o644);
    tar.append_data(&mut header, "in.txt", text.as_bytes())
        .unwrap();
    let tar = tar.into_inner().unwrap();
    let mut packed = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    packed.write_all(&tar).unwrap();
    let packed = packed.finish().unwrap();
    let around = zip_of(&[("in.tar.gz", &packed)]);
    for (name, contents, at_most) in [
        ("2.tar", &tar, false),
        ("2.tar.gz", &packed, true),
        // Also when that's in something else.
        ("2.zip", &around, true),
    ] {
        let desk = Desk::new();
        let id = desk.list(&[("1.txt", text.as_bytes()), (name, contents)]);
        let copies = desk.searching(|search| search.copies(&id, 0, 9)).unwrap();
        let total = Total {
            at_most,
            ..total(1, text.len())
        };
        assert_eq!(copies.total, total, "{name}");
        assert_eq!(copies.copies[0].at_most, at_most);
    }
}

#[test]
fn a_file_that_wasnt_saved_is_no_copy() {
    let desk = Desk::new();
    let source = tempfile::tempdir().unwrap();
    for name in ["one.txt", "two.txt"] {
        fs::write(source.path().join(name), "the same").unwrap();
    }
    let given = [source.path().to_path_buf()];
    let id = desk.workspace().add(&given, None, false).unwrap().id;
    fs::remove_file(source.path().join("one.txt")).unwrap();
    let workspace = desk.workspace();
    workspace.save_to(&id, &desk.place).unwrap();
    let saving = workspace.show(&id).unwrap().saving.unwrap();
    let yes = saving.left.unwrap().id.unwrap();
    workspace.save_without(&id, &desk.place, &yes).unwrap();
    let copies = desk.searching(|search| search.copies(&id, 0, 9)).unwrap();
    assert_eq!(copies.total, Total::default());
    let hit = desk.find("one").hits.remove(0);
    let about = desk.searching(|search| search.about(&id, hit.id)).unwrap();
    assert!(about.inner.content.not_saved && about.also_in.is_empty());
    let again = desk.list(&[("three.txt", b"the same")]);
    let copies = desk
        .searching(|search| search.copies(&again, 0, 9))
        .unwrap();
    assert_eq!(copies.copies[0].first.path, ["two.txt"]);
}

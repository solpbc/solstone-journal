// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Bundles whose list isn't whole, or was never made. Their pieces say what was
//! in them.

use solstone_core_bundles::{Content, NotOut, What};

use super::*;
use crate::places::out::missing_of;

const BLOCK: usize = 64 * KIB;

/// A file, link or folder of a bundle, as its list has it.
type Listed = (What, Option<u64>, Option<String>, Option<String>);

/// What's whole, and the paths of what's named as missing.
fn listed(desk: &Desk, drives: &Drives, id: &str) -> (BTreeMap<String, Listed>, BTreeSet<String>) {
    let (mut whole, mut lost) = (BTreeMap::new(), BTreeSet::new());
    let see = &mut |content: &Content| {
        let entry = content.entry.clone();
        let path = entry.raw_path.unwrap_or(entry.path);
        if entry.parent.is_some() {
            return;
        }
        if content.not_saved {
            assert_eq!(entry.problem, Some(Problem::Damaged), "{path}");
            assert!(lost.insert(path));
            return;
        }
        let of = (entry.what, entry.size, entry.sha256, entry.link);
        assert!(whole.insert(path, of).is_none());
    };
    desk.workspace(drives).each(id, see).unwrap();
    (whole, lost)
}

/// The pieces that have something with this path, and where in them it begins.
fn pieces_with(desk: &Desk, id: &str, path: &str) -> Vec<(PathBuf, usize)> {
    let path = format!("files/{path}");
    let mut all = Vec::new();
    for piece in json_lines(&batch_file(desk, id, "pieces")) {
        for held in piece["holds"].as_array().unwrap() {
            if held["path"] == path {
                let at = held["at"].as_u64().unwrap();
                let at = usize::try_from(at).unwrap();
                all.push((piece_at(desk, piece["name"].as_str().unwrap()), at));
            }
        }
    }
    assert!(!all.is_empty(), "{path}");
    all
}

fn piece_at(desk: &Desk, name: &str) -> PathBuf {
    let folder = desk.ours().join("pieces").join(&name[..2]);
    folder.join(name).with_extension("age")
}

/// Where the first block of it begins.
fn blocks_of(sealed: &[u8]) -> usize {
    let last = sealed.windows(5).position(|five| five == b"\n--- ");
    let last = last.unwrap() + 5;
    let end = sealed[last..].iter().position(|byte| *byte == b'\n');
    last + end.unwrap() + 1 + 16
}

/// Damages the block that this byte of what's in a piece is in.
fn hurts(piece: &Path, at: usize) {
    let start = blocks_of(&fs::read(piece).unwrap());
    super::super::rare::flip(piece, start + at + at / BLOCK * 16);
}

/// What one of its pieces has. Each with where its header begins, where its
/// contents do, and where they end.
fn things_in(desk: &Desk, id: &str, piece: &Path) -> Vec<(String, usize, usize, usize)> {
    let name = piece.file_stem().unwrap().to_str().unwrap();
    let mut lines = json_lines(&batch_file(desk, id, "pieces")).into_iter();
    let line = lines.find(|line| line["name"] == name).unwrap();
    let mut from = 0;
    let things = line["holds"].as_array().unwrap().iter().map(|held| {
        let path = match held.get("raw_path").and_then(|raw| raw.as_str()) {
            Some(raw) => raw[2 * "files/".len()..].to_owned(),
            None => held["path"].as_str().unwrap()["files/".len()..].to_owned(),
        };
        let number = |name: &str| usize::try_from(held[name].as_u64().unwrap()).unwrap();
        let (at, size) = (number("at"), number("size"));
        let header = std::mem::replace(&mut from, (at + size).next_multiple_of(512));
        (path, header, at, at + size)
    });
    things.collect()
}

/// Puts another piece of this bundle on the drive, the way somebody can who has
/// its key.
fn adds(desk: &Desk, id: &str, members: &[(&str, &[u8], u64)]) -> PathBuf {
    use std::io::Write as _;

    let keys = text_of(&desk.own_keys(), KEY).unwrap();
    let key = keys.split(id).nth(1).unwrap().lines().nth(1).unwrap();
    let key: age::pq::Identity = key.parse().unwrap();
    let piece = piece_at(desk, &solstone_core_bundles::new_id().unwrap());
    fs::create_dir_all(piece.parent().unwrap()).unwrap();
    let to = key.to_public();
    let sealed = age::Encryptor::with_recipients(std::iter::once(&to as _)).unwrap();
    let mut sealed = sealed.wrap_output(File::create(&piece).unwrap()).unwrap();
    let mut tar = tar::Builder::new(Vec::new());
    for (path, bytes, modified) in members {
        let mut header = tar::Header::new_ustar();
        header.set_entry_type(tar::EntryType::Regular);
        header.set_uid(0);
        header.set_gid(0);
        header.set_size(bytes.len() as u64);
        header.set_mode(0o600);
        header.set_mtime(*modified);
        tar.append_data(&mut header, format!("{id}/{path}"), *bytes)
            .unwrap();
    }
    sealed.write_all(&tar.into_inner().unwrap()).unwrap();
    sealed.finish().unwrap();
    piece
}

/// The drive has every file of it, and nothing that says so.
fn loses_its_list(desk: &Desk, id: &str) {
    let batch = fs::read(batch_file(desk, id, "batch.json")).unwrap();
    let batch: serde_json::Value = serde_json::from_slice(&batch).unwrap();
    for piece in batch["lists"].as_array().unwrap() {
        fs::remove_file(piece_at(desk, piece["name"].as_str().unwrap())).unwrap();
    }
}

/// A pair, and a bundle of the first one's that has lost its list.
fn without_a_list() -> (Pair, String) {
    in_pieces_without_a_list(128, 20)
}

/// The same, with pieces of this many KiB. What's damaged is at least a block,
/// and in a small piece, that always hurts the header before or after a file.
fn in_pieces_without_a_list(kib: usize, most: usize) -> (Pair, String) {
    let pair = Pair::new();
    a_bit_of_everything(&pair.one);
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::ffi::OsStrExt as _;
        let name = std::ffi::OsStr::from_bytes(b"caf\xe9.txt");
        fs::write(pair.one.source.path().join(name), "not UTF-8").unwrap();
    }
    pair.one.put("long.bin", noise(5, 200 * KIB));
    let id = pair.one.list(&pair.drives);
    let workspace = pair.one.workspace(&pair.drives);
    let workspace = workspace.in_pieces_of((kib * KIB) as u64, 16 * KIB as u64, most);
    workspace.save_to(&id, &pair.place).unwrap();
    assert_eq!(pair.one.rests(&pair.drives, &id), None);
    loses_its_list(&pair.one, &id);
    (pair, id)
}

/// The other journal gets the drive, and does all there is to do. How many
/// pieces there say nothing.
fn gets_all(pair: &mut Pair) -> u64 {
    pair.swap();
    pair.other.joins(&pair.drives, KEY);
    pair.other.works(&pair.drives);
    let known = pair.other.known(&pair.drives);
    assert!(known.coming.is_none() && known.reading.is_none());
    known.unknown_pieces
}

#[test]
fn without_its_list_all_of_it_comes_back() {
    let (mut pair, id) = without_a_list();
    let was = listed(&pair.one, &pair.drives, &id);
    pair.swap();
    let (other, drives) = (&pair.other, &pair.drives);
    let place = other.joins(drives, KEY);
    let known = other.known(drives);
    assert_eq!(known.unlisted.keys().collect::<Vec<_>>(), [&id]);
    assert!(known.reading.is_some() && !other.has(drives).contains(&id));
    let there = tree(&other.ours().join("pieces"));
    other.works(drives);
    same(&there, &tree(&other.ours().join("pieces")));

    let known = other.known(drives);
    assert!(known.unlisted.is_empty() && known.reading.is_none());
    assert_eq!(known.unknown_pieces, 0);
    assert!(known.holds[&id].full && !known.holds[&id].stale);
    assert_eq!(listed(other, drives, &id), was);
    let saved = other.saved(drives, &id);
    assert_eq!(saved.no_list.unwrap().broken_pieces, 0);
    assert_eq!(saved.not_saved, 0);
    let before = pair.one.saved(drives, &id);
    assert_eq!((saved.files, saved.bytes), (before.files, before.bytes));
    assert_all(&other.workspace(drives), &id);
    // Later on, the drive has to have what was found then.
    other.workspace(drives).want_check(&place).unwrap();
    let checked = other.check(drives, &place);
    assert!(checked.done && checked.bad.is_empty() && checked.unknown == 0);
    let piece = &pieces_with(&pair.one, &id, "film.mov");
    let name = piece[0].0.file_name().unwrap().to_owned();
    let mut pieces = other.pieces().into_iter();
    let piece = pieces.find(|piece| piece.ends_with(&name)).unwrap();
    hurts(&piece, 5000);
    let checked = other.check(drives, &place);
    assert_eq!(checked.bad[&id].len(), 1);
}

/// What isn't damaged comes back. What is gets named, and so does a split file
/// that misses a part. Behind a damaged header nobody knows what there was, and
/// then the piece is counted.
#[test]
fn what_is_damaged_is_named() {
    /// What happens to the piece that has it.
    enum Hurt {
        /// This far into it.
        At(usize),
        /// Its header, or one that's further on in the same piece.
        Header,
        Start,
        Gone,
        Half,
    }
    let cases = [
        ("long.bin", 0, Hurt::At(100 * KIB)),
        ("film.mov", 1, Hurt::At(100 * KIB)),
        ("film.mov", 2, Hurt::Gone),
        ("many/040.jpg", 0, Hurt::Start),
        ("many/040.jpg", 0, Hurt::Header),
        ("many/040.jpg", 0, Hurt::Half),
    ];
    for (number, (path, which, hurt)) in cases.into_iter().enumerate() {
        let (mut pair, id) = in_pieces_without_a_list(256, 200);
        let (was, _) = listed(&pair.one, &pair.drives, &id);
        let (piece, at) = pieces_with(&pair.one, &id, path)[which].clone();
        let things = things_in(&pair.one, &id, &piece);
        let end = things.last().unwrap().3.next_multiple_of(512) + 1024;
        let block = |at: usize| (at / BLOCK * BLOCK, (at / BLOCK + 1) * BLOCK);
        // From where to where nothing can be read.
        let (from, to) = match hurt {
            Hurt::At(into) => block(at + into),
            Hurt::Header if at < BLOCK => block(at + BLOCK),
            Hurt::Header => block(at - 1),
            Hurt::Start => block(0),
            Hurt::Gone => (0, 0),
            Hurt::Half => {
                let sealed = fs::read(&piece).unwrap();
                let cut = sealed.len() * 3 / 4;
                let blocks = (cut - blocks_of(&sealed)) / (BLOCK + 16);
                fs::write(&piece, &sealed[..cut]).unwrap();
                fs::rename(&piece, piece.with_extension("part")).unwrap();
                (blocks * BLOCK, usize::MAX)
            }
        };
        match hurt {
            Hurt::Gone => fs::remove_file(&piece).unwrap(),
            Hurt::Half => {}
            _ => hurts(&piece, from),
        }
        let is_hurt = |start: usize, end: usize| start < to && from < end;
        let (mut named, mut silent) = (BTreeSet::new(), BTreeSet::new());
        let mut is_broken = false;
        for (path, header, at, end) in things {
            is_broken |= is_hurt(header, at);
            if is_broken {
                silent.insert(path);
            } else if is_hurt(at, end) || matches!(hurt, Hurt::Gone) {
                named.insert(path);
            }
        }
        is_broken |= is_hurt(end - 1024, end);
        assert_eq!(is_broken, number > 2, "{number}");
        assert!(number > 2 || !named.is_empty(), "{number}");

        let unknown = gets_all(&mut pair);
        let (other, drives) = (&pair.other, &pair.drives);
        let (now, lost) = listed(other, drives, &id);
        assert_eq!(lost, named, "{number}");
        let mut left = was;
        left.retain(|path, _| !named.contains(path) && !silent.contains(path));
        assert_eq!(now, left, "{number}");
        let saved = other.saved(drives, &id);
        assert_eq!(saved.not_saved, named.len() as u64, "{number}");
        // One that says nothing any more is counted as somebody else's.
        let broken = saved.no_list.unwrap().broken_pieces + unknown;
        assert_eq!(broken, u64::from(is_broken), "{number}");
        // They were in Archive, and nobody says that they never were.
        let lost = named.into_iter().map(|path| (path, NotOut::Damaged));
        let missing = missing_of(other, drives, &id).unwrap();
        assert_eq!(missing, lost.collect::<Vec<_>>(), "{number}");
        assert_all(&other.workspace(drives), &id);
    }
}

/// Nothing is whole in it, and its name and what's missing are there anyway.
#[test]
fn one_that_has_nothing_whole() {
    let mut pair = Pair::new();
    pair.one.put("holiday/film.mov", noise(3, 700 * KIB));
    let id = pair.one.list(&pair.drives);
    let workspace = pair.one.workspace(&pair.drives);
    let workspace = workspace.in_pieces_of((128 * KIB) as u64, 16 * KIB as u64, 20);
    workspace.save_to(&id, &pair.place).unwrap();
    loses_its_list(&pair.one, &id);
    // Only parts of the film are left, and not all of them.
    let mut parts = pieces_with(&pair.one, &id, "holiday/film.mov");
    assert!(parts.len() > 4);
    parts.remove(3);
    let is_left = |piece: &PathBuf| parts.iter().any(|(part, _)| part == piece);
    for piece in json_lines(&batch_file(&pair.one, &id, "pieces")) {
        let piece = piece_at(&pair.one, piece["name"].as_str().unwrap());
        if !is_left(&piece) {
            fs::remove_file(piece).unwrap();
        }
    }
    assert_eq!(gets_all(&mut pair), 0);
    let (other, drives) = (&pair.other, &pair.drives);
    let (now, lost) = listed(other, drives, &id);
    assert!(now.is_empty(), "{now:?}");
    assert_eq!(lost, BTreeSet::from(["holiday/film.mov".to_owned()]));
    let saved = other.saved(drives, &id);
    assert_eq!((saved.files, saved.not_saved), (0, 1));
}

/// No file is left, not even the name of one. What the bundle is called can
/// still be there, in its own list or with the names that were given later.
#[test]
fn one_that_only_has_its_name() {
    for (from, called) in [("its list", true), ("names.age", true), ("nothing", false)] {
        let (mut pair, id) = without_a_list();
        let at = 1_700_000_000;
        for piece in json_lines(&batch_file(&pair.one, &id, "pieces")) {
            // The ones of its list are gone already.
            let piece = piece_at(&pair.one, piece["name"].as_str().unwrap());
            if piece.exists() {
                fs::remove_file(piece).unwrap();
            }
        }
        let bundle = pair.one.journal.folder.path().join("bundles").join(&id);
        let about = fs::read(bundle.join("bundle.json")).unwrap();
        let name = match from {
            "its list" => {
                adds(&pair.one, &id, &[("list/1/bundle.json", &about, at)]);
                let about: serde_json::Value = serde_json::from_slice(&about).unwrap();
                about["name"].as_str().unwrap().to_owned()
            }
            _ => {
                adds(&pair.one, &id, &[("list/1/extra", b"", at)]);
                "The ferry".to_owned()
            }
        };
        if from == "names.age" {
            pair.one.calls(&[(&id, &name)]);
            let workspace = pair.one.workspace(&pair.drives);
            workspace.tidy_place(&pair.place).unwrap();
        }
        gets_all(&mut pair);
        let (other, drives) = (&pair.other, &pair.drives);
        let known = other.known(drives);
        assert_eq!(known.unlisted.is_empty(), called, "{from}");
        assert_eq!(other.has(drives).contains(&id), called, "{from}");
        if called {
            let saved = other.saved(drives, &id);
            assert_eq!(saved.name, name);
            assert_eq!((saved.files, saved.not_saved), (0, 0), "{from}");
            assert!(saved.no_list.is_some());
            // An empty folder would say that this was all there ever was.
            let out = missing_of(other, drives, &id);
            assert!(matches!(out, Err(WorkError::Damaged)), "{from} {out:?}");
        }
    }
}

/// The files with this path, and what each of them has.
fn with_path(pair: &Pair, id: &str, path: &str) -> (Vec<Vec<u8>>, usize) {
    let workspace = pair.other.workspace(&pair.drives);
    let mut all = crate::take::contents(&workspace, id);
    all.retain(|entry| entry.path == path);
    let (whole, lost): (Vec<_>, Vec<_>) =
        all.into_iter().partition(|entry| entry.problem.is_none());
    let whole = whole
        .into_iter()
        .map(|entry| crate::take::take(&workspace, id, entry.id).unwrap());
    let mut whole: Vec<_> = whole.collect();
    whole.sort_unstable();
    (whole, lost.len())
}

/// Two that differ both come back, whatever they're called. When only one of
/// them is whole, the other one is named.
#[test]
fn different_ones_with_one_path() {
    let (mut pair, id) = without_a_list();
    let (long, other) = (noise(71, 200 * KIB), noise(72, 200 * KIB));
    let (at, later) = (1_700_000_000, 1_700_000_500);
    let most = format!("again/{}/files/most.txt", u64::MAX);
    let add = |members: &[(&str, &[u8], u64)]| adds(&pair.one, &id, members);
    add(&[("files/two.txt", b"one", at), (&most, b"most", at)]);
    add(&[("files/two.txt", b"two", at)]);
    add(&[("files/two.txt", b"two", later)]);
    add(&[("files/long", &long, at)]);
    hurts(&add(&[("files/long", &other, later)]), 100 * KIB);
    // That one looked the same, and it can be the same.
    add(&[("files/same", &long, at)]);
    hurts(&add(&[("files/same", &long, at)]), 100 * KIB);
    gets_all(&mut pair);
    let all = |path| with_path(&pair, &id, path);
    assert_eq!(all("two.txt"), (vec![b"one".to_vec(), b"two".to_vec()], 0));
    assert!(all("long") == (vec![long.clone()], 1));
    assert!(all("same") == (vec![long.clone()], 0));
    assert_all(&pair.other.workspace(&pair.drives), &id);
}

/// Somebody had its key, and wrote pieces that no save writes. Nothing comes
/// out of those as if it were whole.
#[test]
fn pieces_that_make_no_sense() {
    let (mut pair, id) = without_a_list();
    let was = listed(&pair.one, &pair.drives, &id);
    let (at, one, two) = (1_700_000_000, noise(81, 3000), noise(82, 3000));
    let part = |number: u64, start: u64| format!("parts/{number}/{start:015}-of-{:015}", 6000);
    let path = |number: u64| format!("parts/{number}/path");
    let add = |members: &[(&str, &[u8], u64)]| adds(&pair.one, &id, members);
    // A part with something behind it, and one with something before it.
    add(&[
        (&path(901), b"files/behind", at),
        (&part(901, 0), &one, at),
        ("files/behind.txt", b"behind", at),
    ]);
    add(&[
        ("files/before.txt", b"before", at),
        (&path(902), b"files/before", at),
        (&part(902, 0), &one, at),
    ]);
    // Both parts in one piece.
    add(&[
        (&path(903), b"files/both", at),
        (&part(903, 0), &one, at),
        (&path(903), b"files/both", at),
        (&part(903, 3000), &two, at),
    ]);
    // The path of a part, and then something else.
    add(&[
        (&path(904), b"files/loose", at),
        ("files/loose.txt", b"loose", at),
    ]);
    // The bundle's own list, and a file.
    add(&[
        ("list/1/extra", b"", at),
        ("files/listed.txt", b"listed", at),
    ]);
    // Two that begin the same file, and nothing says which one goes on.
    for begins in [&one, &two] {
        add(&[
            (&path(905), b"files/either", at),
            (&part(905, 0), begins, at),
        ]);
    }
    add(&[
        (&path(905), b"files/either", at),
        (&part(905, 3000), &two, at),
    ]);
    // And this one is fine, in whatever order it's read.
    for (start, half) in [(3000, &two), (0, &one)] {
        add(&[
            (&path(906), b"files/fine", at),
            (&part(906, start), half, at),
        ]);
    }
    gets_all(&mut pair);
    let (now, lost) = listed(&pair.other, &pair.drives, &id);
    assert_eq!(lost, BTreeSet::from(["either".to_owned()]));
    let mut names: BTreeSet<_> = now.keys().collect();
    names.retain(|path| !was.0.contains_key(*path));
    assert_eq!(names, BTreeSet::from([&"fine".to_owned()]));
    let fine = with_path(&pair, &id, "fine");
    assert!(fine == (vec![[one, two].concat()], 0));
    let saved = pair.other.saved(&pair.drives, &id);
    assert_eq!(saved.no_list.unwrap().broken_pieces, 5);
}

/// A drive that gives something only when it's asked again loses nothing.
#[test]
fn what_works_the_second_time() {
    let (mut pair, id) = without_a_list();
    let was = listed(&pair.one, &pair.drives, &id);
    let parts = pieces_with(&pair.one, &id, "film.mov");
    let inside = |piece: &Path| piece.file_name().unwrap().to_owned();
    let second = inside(&parts[1].0);
    pair.swap();
    let (other, drives) = (&pair.other, &pair.drives);
    let place = other.joins(drives, KEY);
    let asked = RefCell::new(BTreeMap::<PathBuf, usize>::new());
    let loose = drives.at_each(|step, path| {
        if step != Step::Read || path.extension().is_none_or(|end| end != "age") {
            return Ok(());
        }
        let mut asked = asked.borrow_mut();
        let times = asked.entry(path.to_owned()).or_default();
        *times += 1;
        // This one can't say at first which part it is, and gets its turn
        // before the one that it goes on from.
        let is_second = path.file_name() == Some(&second);
        match *times == 1 || is_second && *times == 2 {
            true => Err(io::Error::from_raw_os_error(5)),
            false => Ok(()),
        }
    });
    let rest = other.workspace(&loose).read_rest(&place, &HashSet::new());
    rest.unwrap();
    assert!(asked.borrow().values().all(|times| *times > 2));
    let known = other.known(drives);
    assert!(known.unlisted.is_empty() && known.reading.is_none());
    assert_eq!(listed(other, drives, &id), was);
    assert!(known.holds[&id].full);
    let saved = other.saved(drives, &id);
    assert_eq!(saved.no_list.unwrap().broken_pieces, 0);
}

/// Without room in the journal it waits, and then it goes on.
#[test]
fn no_room_while_it_is_read() {
    let (mut pair, id) = without_a_list();
    let was = listed(&pair.one, &pair.drives, &id);
    pair.swap();
    let (other, drives) = (&pair.other, &pair.drives);
    let place = other.joins(drives, KEY);
    let spare = &other.journal.spare;
    let enough = spare.get();
    spare.set((64 << 20) - 1);
    other
        .workspace(drives)
        .read_rest(&place, &HashSet::new())
        .unwrap();
    let reading = other.known(drives).reading.unwrap();
    let Rest::Paused(Pause::NoRoom { free_up }) = reading.rest else {
        panic!("{reading:?}");
    };
    assert!(free_up > 0);
    let goes_on = || other.todo(drives).contains(&Todo::ReadRest(place.clone()));
    assert!(!goes_on());
    spare.set(enough);
    assert!(goes_on());
    other.works(drives);
    assert_eq!(listed(other, drives, &id), was);
}

/// Half a piece only gets its name when nothing else says what was in it.
#[test]
fn half_a_piece_that_stays() {
    let (mut pair, id) = without_a_list();
    let was = listed(&pair.one, &pair.drives, &id);
    let (piece, _) = pieces_with(&pair.one, &id, "film.mov")[0].clone();
    let sealed = fs::read(&piece).unwrap();
    // Enough of it to say whose it is.
    let half = &sealed[..sealed.len() / 4 * 3];
    fs::write(piece.with_extension("part"), half).unwrap();
    // This one has its list.
    let listed_one = pair.named.clone();
    let name = solstone_core_bundles::new_id().unwrap();
    let whole = json_lines(&batch_file(&pair.one, &listed_one, "pieces"));
    let whole = piece_at(&pair.one, whole[0]["name"].as_str().unwrap());
    let half = piece_at(&pair.one, &name).with_extension("part");
    fs::create_dir_all(half.parent().unwrap()).unwrap();
    fs::copy(whole, half).unwrap();
    let there = tree(&pair.one.ours().join("pieces"));
    gets_all(&mut pair);
    same(&there, &tree(&pair.other.ours().join("pieces")));
    assert_eq!(listed(&pair.other, &pair.drives, &id), was);
}

/// It came from somewhere else while this waited. Then the drive has it like any
/// other, and nothing is made of its pieces.
#[test]
fn one_that_came_in_since() {
    let (mut pair, id) = without_a_list();
    let was = listed(&pair.one, &pair.drives, &id);
    pair.swap();
    let (other, drives) = (&pair.other, &pair.drives);
    let place = other.joins(drives, KEY);
    let workspace = other.workspace(drives);
    let trashed = HashSet::from([id.clone()]);
    workspace.read_rest(&place, &trashed).unwrap();
    assert!(!other.has(drives).contains(&id));
    assert!(other.known(drives).coming.is_some());
    other.works(drives);
    assert_eq!(listed(other, drives, &id), was);
}

/// A save can have written the same files twice, and then one copy will do.
#[test]
fn a_damaged_copy_beside_a_good_one() {
    for (path, into) in [("long.bin", 100), ("film.mov", 100), ("film.mov", 5)] {
        for name in ["0".repeat(31) + "1", "f".repeat(32)] {
            for is_new_hurt in [false, true] {
                let (mut pair, id) = in_pieces_without_a_list(256, 200);
                let was = listed(&pair.one, &pair.drives, &id);
                let (piece, at) = pieces_with(&pair.one, &id, path)[0].clone();
                let copy = piece_at(&pair.one, &name);
                fs::create_dir_all(copy.parent().unwrap()).unwrap();
                fs::copy(&piece, &copy).unwrap();
                let hurt = if is_new_hurt { &copy } else { &piece };
                hurts(hurt, at + into * KIB);
                // Near its start, it doesn't say any more whose it is.
                let unknown = gets_all(&mut pair);
                assert_eq!(unknown, u64::from(into < 64), "{path} {name}");
                let now = listed(&pair.other, &pair.drives, &id);
                assert_eq!(now, was, "{path} {name} {is_new_hurt}");
                assert_all(&pair.other.workspace(&pair.drives), &id);
            }
        }
    }
}

/// Has each two of these come the wrong way around, whichever end a folder is
/// listed from.
fn two_by_two(pieces: &Path, parts: &[(PathBuf, usize)]) {
    let away = pieces.with_file_name("away");
    fs::rename(pieces, &away).unwrap();
    let puts = |inside: &Path| {
        let to = pieces.join(inside);
        fs::create_dir_all(to.parent().unwrap()).unwrap();
        fs::rename(away.join(inside), to).unwrap();
    };
    for two in parts.chunks(2) {
        for (part, _) in two.iter().rev() {
            puts(part.strip_prefix(pieces).unwrap());
        }
    }
    for folder in fs::read_dir(&away).unwrap() {
        for piece in fs::read_dir(folder.unwrap().path()).unwrap() {
            puts(piece.unwrap().path().strip_prefix(&away).unwrap());
        }
    }
    fs::remove_dir_all(&away).unwrap();
}

/// It never says which part comes next, so each run only gets a little further.
/// That doesn't go on for good, and the next one goes on from there.
#[test]
fn a_drive_that_fails_again_and_again() {
    let mut pair = Pair::new();
    pair.one.put("holiday/film.mov", noise(4, 4000 * KIB));
    let id = pair.one.list(&pair.drives);
    let workspace = pair.one.workspace(&pair.drives);
    let workspace = workspace.in_pieces_of((128 * KIB) as u64, 16 * KIB as u64, 20);
    workspace.save_to(&id, &pair.place).unwrap();
    let was = listed(&pair.one, &pair.drives, &id);
    loses_its_list(&pair.one, &id);
    let parts = pieces_with(&pair.one, &id, "holiday/film.mov");
    two_by_two(&pair.one.ours().join("pieces"), &parts);
    pair.swap();
    let (other, drives) = (&pair.other, &pair.drives);
    let place = other.joins(drives, KEY);
    let asked = RefCell::new(BTreeMap::<PathBuf, usize>::new());
    // Twice when it's asked what a piece begins with, and not when it's read.
    let loose = drives.at_each(|step, path| {
        if step != Step::Read || !path.components().any(|part| part.as_os_str() == "pieces") {
            return Ok(());
        }
        let mut asked = asked.borrow_mut();
        let times = asked.entry(path.to_owned()).or_default();
        *times += 1;
        match *times % 4 {
            1 | 2 => Err(io::Error::from_raw_os_error(5)),
            _ => Ok(()),
        }
    });
    let read = |disks: &dyn Disks| {
        let workspace = other.workspace(disks);
        workspace.read_rest(&place, &HashSet::new()).unwrap();
        other.known(drives).reading.map(|reading| reading.rest)
    };
    let rest = read(&loose);
    let times: Vec<_> = asked.borrow().values().copied().collect();
    assert_eq!(rest, Some(Rest::Waiting(Wait::PlaceFailing)), "{times:?}");
    assert!(asked.borrow().values().all(|times| *times <= 16));
    assert!(!other.has(drives).contains(&id));
    assert_eq!(read(drives), None);
    assert_eq!(listed(other, drives, &id), was);
}

/// Its computer died while it was saved. Whatever got to the drive comes back.
#[test]
fn a_save_that_never_ended() {
    let came = AtomicUsize::new(0);
    let steps = steps_of(|at| {
        let mut pair = Pair::new();
        small_bundle(&pair.one);
        let source = tree(pair.one.source.path());
        let id = pair.one.list(&pair.drives);
        let (one, place) = (&pair.one, &pair.place);
        let done = ends_at(&pair.drives, at, |disks| one.save(disks, &id, place));
        assert_eq!(gets_all(&mut pair), 0, "{at}");
        let (other, drives) = (&pair.other, &pair.drives);
        let known = other.known(drives);
        assert!(known.unlisted.is_empty(), "{at} {known:?}");
        if other.has(drives).contains(&id) {
            came.fetch_add(1, Ordering::Relaxed);
            for entry in crate::take::contents(&other.workspace(drives), &id) {
                // What's in the zips there has a path of its own.
                if entry.what != What::File || entry.parent.is_some() {
                    continue;
                }
                let Is::File(bytes, ..) = &source[Path::new(&entry.path)] else {
                    panic!("{at} {}", entry.path);
                };
                let size = entry.size.unwrap();
                assert_eq!(size, bytes.len() as u64, "{at} {}", entry.path);
                if entry.sha256.is_some() {
                    let got = crate::take::take(&other.workspace(drives), &id, entry.id);
                    assert!(got.unwrap() == *bytes, "{at} {}", entry.path);
                }
            }
        }
        done.is_none()
    });
    let came = came.into_inner();
    assert!(came > 5 && came < steps, "{came} of {steps}");
}

/// How far it is never falls back, also when one bundle of two is in by the time
/// that it's cut off.
#[test]
fn how_far_it_is_goes_on() {
    let (mut pair, small) = without_a_list();
    pair.one.put("more/film.mov", noise(6, 900 * KIB));
    let large = pair.one.list(&pair.drives);
    assert_eq!(pair.one.save(&pair.drives, &large, &pair.place), None);
    loses_its_list(&pair.one, &large);
    pair.swap();
    let (other, drives) = (&pair.other, &pair.drives);
    let place = other.joins(drives, KEY);
    let read = |act: &dyn Fn()| {
        let acting = drives.at_each(|step, path| {
            if step == Step::Read && path.components().any(|part| part.as_os_str() == "pieces") {
                act();
            }
            Ok(())
        });
        killed(|| {
            let workspace = other.workspace(&acting);
            workspace.read_rest(&place, &HashSet::new()).unwrap();
        })
    };
    let far = || other.known(drives).reading.unwrap();
    let begins = Cell::new(0);
    let cut = || {
        begins.set(begins.get().max(far().of));
        if other.has(drives).contains(&small) {
            resume_unwind(Box::new(Killed));
        }
    };
    assert!(read(&cut).is_none());
    let (of, was) = (far().of, far().done);
    assert!(of == begins.get() && 0 < was && was < of, "{was} of {of}");
    let seen = Cell::new(0);
    let goes_on = || {
        assert!(far().of == of && far().done >= was);
        seen.set(seen.get() + 1);
    };
    assert!(read(&goes_on).is_some() && seen.get() > 0);
    let known = other.known(drives);
    assert!(known.unlisted.is_empty() && known.reading.is_none());
    assert!(other.has(drives).contains(&large));
}

/// It goes on where it was, and the result is the same.
#[test]
fn cut_off_while_it_is_read() {
    let steps = steps_of(|at| {
        let (mut pair, id) = without_a_list();
        let was = listed(&pair.one, &pair.drives, &id);
        pair.swap();
        let (other, drives) = (&pair.other, &pair.drives);
        let place = other.joins(drives, KEY);
        let done = ends_at(drives, at, |disks| {
            let workspace = other.workspace(disks);
            workspace.read_rest(&place, &HashSet::new()).unwrap();
        });
        other.works(drives);
        let known = other.known(drives);
        assert!(known.unlisted.is_empty() && known.reading.is_none());
        assert_eq!(listed(other, drives, &id), was, "{at}");
        assert!(known.holds[&id].full, "{at}");
        done.is_none()
    });
    assert!(steps > 20, "{steps}");
}

/// Nothing is taken for damaged or missing then. It goes on when the drive is
/// there again, and the result is the same.
#[test]
fn pulled_out_while_it_is_read() {
    everywhere(|at| {
        let (mut pair, id) = without_a_list();
        let was = listed(&pair.one, &pair.drives, &id);
        pair.swap();
        let (other, drives) = (&pair.other, &pair.drives);
        let place = other.joins(drives, KEY);
        let (steps, away) = (Cell::new(0), other.drive.path().with_extension("away"));
        let pulls = drives.at_each(|_, _| {
            steps.set(steps.get() + 1);
            if steps.get() == at {
                fs::rename(other.drive.path(), &away)?;
                // Sometimes the folder it was on stays.
                if at.is_multiple_of(2) {
                    fs::create_dir(other.drive.path())?;
                }
            }
            Ok(())
        });
        let read = other.workspace(&pulls).read_rest(&place, &HashSet::new());
        let is_over = steps.get() < at;
        if away.exists() {
            let _ = fs::remove_dir(other.drive.path());
            assert!(!other.drive.path().exists(), "{at}");
            fs::rename(&away, other.drive.path()).unwrap();
        }
        let known = other.known(drives);
        assert!(read.is_ok() || known.reading.is_some(), "{at} {read:?}");
        assert_eq!(known.unknown_pieces, 0, "{at}");
        // It's plugged in again, and that's all.
        drives.volumes.replace(vec![other.drive.path().into()]);
        other.works(drives);
        let known = other.known(drives);
        assert!(
            known.unlisted.is_empty() && known.reading.is_none(),
            "{at} {read:?} {known:?}"
        );
        assert_eq!(known.unknown_pieces, 0, "{at}");
        assert_eq!(listed(other, drives, &id), was, "{at}");
        let saved = other.saved(drives, &id);
        assert_eq!(saved.no_list.unwrap().broken_pieces, 0, "{at}");
        assert!(known.holds[&id].full, "{at}");
        !is_over
    });
}

/// Does that whenever somebody asks how much room there is, and there's plenty.
struct Asked<F>(F);

impl<F: Fn()> solstone_core_bundles::Room for Asked<F> {
    fn spare(&self) -> io::Result<i64> {
        (self.0)();
        Ok(1 << 40)
    }
}

/// Nothing of the next piece was asked for yet.
#[test]
fn pulled_out_between_two_pieces() {
    for leaves_a_folder in [false, true] {
        let (mut pair, id) = without_a_list();
        let was = listed(&pair.one, &pair.drives, &id);
        pair.swap();
        let (other, drives) = (&pair.other, &pair.drives);
        let place = other.joins(drives, KEY);
        let (asked, drive) = (Cell::new(0), other.drive.path());
        let away = drive.with_extension("away");
        let room = Asked(|| {
            asked.set(asked.get() + 1);
            if asked.get() == 3 {
                fs::rename(drive, &away).unwrap();
                if leaves_a_folder {
                    fs::create_dir(drive).unwrap();
                }
            }
        });
        let workspace = Workspace::new(other.journal.folder.path(), &room, Arc::default());
        let workspace = workspace.with_places(drives, &other.journal);
        let read = workspace.read_rest(&place, &HashSet::new());
        if leaves_a_folder {
            fs::remove_dir(drive).unwrap();
        }
        fs::rename(&away, drive).unwrap();
        let rest = other.known(drives).reading.unwrap().rest;
        assert_eq!(rest, Rest::Waiting(Wait::PlaceGone), "{read:?}");
        drives.volumes.replace(vec![drive.into()]);
        other.works(drives);
        assert_eq!(listed(other, drives, &id), was);
    }
}

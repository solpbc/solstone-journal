// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Ways a file can drop out of a list. Each one has to be found, or the list
//! has to say that something's wrong.

use solstone_core_bundles::{Format, Limits, Opened, Problem, What};

use crate::hostile::{end, raw, raw_parts, raw_zip, zip64, zip64_with};
use crate::kit::{
    Bundle, Dice, MIB, fixture, gzip, limits, list_files, padded, read_fixture, sha256, tar_header,
    tar_of, zip_of,
};

/// A zstd frame that packs nothing, so its header can say anything.
fn zstd(contents: &[u8], said: u32) -> Vec<u8> {
    let mut frame = vec![0x28, 0xb5, 0x2f, 0xfd, 0xa0];
    frame.extend(said.to_le_bytes());
    let block = u32::try_from(contents.len()).unwrap() << 3 | 1;
    frame.extend(&block.to_le_bytes()[..3]);
    frame.extend(contents);
    frame
}

fn count(listing: &crate::kit::Listing, contents: &[u8]) -> usize {
    let sha256 = Some(sha256(contents));
    let files = listing.entries.iter();
    files.filter(|entry| entry.sha256 == sha256).count()
}

#[test]
fn a_tar_header_that_was_wiped() {
    let whole = tar_of(&[
        ("a.txt", b""),
        ("b.txt", b"b"),
        ("c.txt", b""),
        ("d.txt", b"d"),
    ]);
    for (name, blank) in [(b'a', 0), (b'b', 512), (b'c', 1536), (b'd', 2048)] {
        let mut tar = whole.clone();
        assert_eq!(tar[blank], name);
        tar[blank..blank + 512].fill(0);
        let listing = Bundle::new(&[("a.tar", &tar), ("b.tar.gz", &gzip(&tar))]).list(limits());
        for name in ["a.tar", "b.tar.gz"] {
            let problem = listing.at(name).problem;
            assert_eq!(problem, Some(Problem::Damaged), "{name} at {blank}");
        }
        // Past a file with nothing in it, the next header is right there.
        if blank == 0 {
            assert_eq!(count(&listing, b"d"), 2);
        }
    }
}

/// The long name was for the file whose header is gone, not for the next one.
#[test]
fn a_long_name_whose_file_was_wiped() {
    for blanks in [1, 2] {
        let mut tar = tar_header(b'L', "././@LongLink", 4);
        tar.extend(padded(b"lost"));
        tar.resize(tar.len() + blanks * 512, 0);
        tar.extend(tar_header(b'0', "next.txt", 4));
        tar.extend(padded(b"next"));
        tar.extend([0; 1024]);
        let listing = Bundle::new(&[("a.tar", &tar)]).list(limits());
        assert_eq!(listing.at("next.txt").sha256, Some(sha256(b"next")));
        let problem = listing.at("a.tar").problem;
        assert_eq!(problem, Some(Problem::Damaged), "{blanks}");
    }
}

/// Both are listed. It can't be told from a tar with a hole in it, so it isn't
/// said to be fine.
#[test]
fn tars_joined_together() {
    let mut joined = tar_of(&[("a.txt", b"a")]);
    joined.extend(tar_of(&[("b.txt", b"b")]));
    let listing = Bundle::new(&[("a.tar", &joined), ("b.tar.gz", &gzip(&joined))]).list(limits());
    assert_eq!((count(&listing, b"a"), count(&listing, b"b")), (2, 2));
    for name in ["a.tar", "b.tar.gz"] {
        assert_eq!(listing.at(name).problem, Some(Problem::Damaged), "{name}");
    }
}

/// A stretch that was never written, or was lost since, reads as zeros.
#[test]
fn a_tar_with_a_hole() {
    let names: Vec<_> = (0..40).map(|n| format!("{n:02}.txt")).collect();
    let files: Vec<_> = names.iter().map(|n| (n.as_str(), n.as_bytes())).collect();
    let mut whole = tar_of(&files);
    whole.resize(whole.len().next_multiple_of(10 * 1024), 0);
    let list = |tar: &[u8]| Bundle::new(&[("a.tar", tar), ("b.tar.gz", &gzip(tar))]).list(limits());
    assert_eq!(list(&whole).summary.problems, 0);
    let hole = |from: usize, to: usize| {
        let mut tar = whole.clone();
        tar[from..to].fill(0);
        let listing = list(&tar);
        for name in ["a.tar", "b.tar.gz"] {
            let problem = listing.at(name).problem;
            assert_eq!(problem, Some(Problem::Damaged), "{name}, {from} to {to}");
        }
        listing
    };
    for length in [1024, 2048, 4096, 8192] {
        let listing = hole(4096, 4096 + length);
        let after = names
            .iter()
            .filter(|name| count(&listing, name.as_bytes()) == 2);
        assert_eq!(after.count(), 40 - length / 1024);
    }
    // Everything after a point, as a copy that broke off leaves it.
    hole(8192, whole.len());
}

#[test]
fn how_long_a_tars_blank_end_may_be() {
    let tar = tar_of(&[("a.txt", b"a")]);
    let problem = |length: usize| {
        let mut tar = tar.clone();
        tar.resize(length, 0);
        Bundle::new(&[("a.tar", &tar)])
            .list(limits())
            .at("a.tar")
            .problem
    };
    // 10 KiB is what's usual, and some ask for more.
    for length in [10 << 10, 64 << 10, 128 << 10, 1 << 20] {
        assert_eq!(problem(length), None, "{length}");
    }
    for length in [20 << 10, (64 << 10) + 512, 2 << 20] {
        assert_eq!(problem(length), Some(Problem::Damaged), "{length}");
    }
}

#[test]
fn parts_of_a_tar_that_say_too_little() {
    let with = |kind: u8, name: &str, contents: &[u8]| {
        let mut tar = tar_header(kind, name, contents.len() as u64);
        tar.extend(padded(contents));
        tar
    };
    let next = with(b'0', "next.txt", b"next");
    let tar = |first: &[u8]| [first, &next, &[0; 1024]].concat();
    // The rest of a file that began on another volume.
    let rest = tar(&with(b'M', "big.mov", b"the rest"));
    // A folder's size can be left blank, and there's still a way on.
    let mut folder = tar_header(b'5', "folder/", 0);
    folder[124..136].fill(b' ');
    folder[148..156].fill(b' ');
    let sum: u32 = folder.iter().map(|byte| u32::from(*byte)).sum();
    folder[148..156].copy_from_slice(format!("{sum:06o}\0 ").as_bytes());
    let folder = tar(&folder);
    // Settings for the rest of the tar are never this long.
    let settings = tar(&with(b'g', "settings", &vec![b' '; 1 << 21]));
    // A volume's name has nothing in it.
    let volume = tar(&with(b'V', "volume", b"but this one does"));
    let record = |key: &str, length: usize| {
        let line = format!(" {key}={}\n", "n".repeat(length));
        let digits = (line.len() + 6).to_string().len();
        format!("{:0digits$}{line}", line.len() + digits)
    };
    let named = |key: &str| tar(&with(b'x', "pax", record(key, 70_000).as_bytes()));
    // Its records are filled up with zeros, or with something else.
    let filled = |with_what: &[u8]| {
        let records = [b"19 path=filled.txt\n", with_what].concat();
        tar(&with(b'x', "pax", &records))
    };
    let solaris = tar(&with(b'X', "pax", b"20 path=solaris.txt\n"));
    let bundle = Bundle::new(&[
        ("rest.tar", &rest),
        ("volume.tar", &volume),
        ("folder.tar", &folder),
        ("settings.tar", &settings),
        ("zeros.tar", &filled(&[0; 9])),
        ("words.tar", &filled(b"and words")),
        ("solaris.tar", &solaris),
        ("path.tar", &named("path")),
        ("link.tar", &named("linkpath")),
        (
            "fits.tar",
            &tar(&with(b'x', "pax", record("path", 60_000).as_bytes())),
        ),
    ]);
    let listing = bundle.list(limits());
    assert_eq!(listing.at("big.mov").problem, Some(Problem::Damaged));
    assert_eq!(listing.at("volume.tar").problem, Some(Problem::Damaged));
    assert_eq!(listing.at("settings.tar").problem, Some(Problem::Damaged));
    assert_eq!(listing.at("folder.tar").problem, None);
    assert_eq!(listing.at("folder/").what, What::Folder);
    let filled = listing.entries.iter().filter(|e| e.path == "filled.txt");
    let filled: Vec<_> = filled.map(|e| e.problem).collect();
    assert_eq!(filled, [Some(Problem::Damaged), None]);
    assert_eq!(listing.at("solaris.txt").problem, None);
    assert_eq!(listing.at("words.tar").problem, None);
    let next: Vec<_> = listing
        .entries
        .iter()
        .filter(|e| e.path == "next.txt")
        .collect();
    assert_eq!(next.len(), 6);
    assert_eq!(next.iter().filter(|e| e.problem.is_some()).count(), 2);
    assert_eq!(listing.at(&"n".repeat(60_000)).problem, None);
}

/// What's said about a file ahead of it, with one block after another lost.
#[test]
fn a_tars_records_that_were_wiped() {
    let long = "n".repeat(1200);
    let line = format!("1211 path={long}\n");
    let times = "22 atime=1562243696.5\n".repeat(60);
    assert_eq!(line.len(), 1211);
    let with = |kind: u8, records: &[u8]| {
        let mut tar = tar_header(kind, "records", records.len() as u64);
        tar.extend(padded(records));
        tar.extend(tar_header(b'0', "short.txt", 4));
        tar.extend(padded(b"text"));
        tar.extend([0; 1024]);
        tar
    };
    // One ends exactly where a block does.
    let exact = [
        &b"9 a=1234\n".repeat(56)[..],
        b"8 b=123\n",
        b"15 path=longer\n",
    ]
    .concat();
    assert_eq!(exact.len(), 512 + 15);
    let mut tars = vec![
        with(b'L', &[long.as_bytes(), &[0]].concat()),
        with(b'K', &[long.as_bytes(), &[0]].concat()),
        // No name at all.
        with(b'L', &[0]),
        with(b'x', line.as_bytes()),
        with(b'x', times.as_bytes()),
        with(b'x', &exact),
    ];
    let fixtures = std::fs::read_dir(fixture("")).unwrap();
    let names = fixtures.map(|entry| entry.unwrap().file_name().into_string().unwrap());
    let real: Vec<_> = names.filter(|name| name.ends_with(".tar")).collect();
    tars.extend(real.iter().map(|name| read_fixture(name)));
    let mut wiped = 0;
    for tar in tars {
        let blocks = tar.len() / 512;
        let mut at = 0;
        while at < blocks {
            let header = &tar[at * 512..][..512];
            let size = std::str::from_utf8(&header[124..135]).unwrap_or_default();
            let size = usize::from_str_radix(size.trim(), 8).unwrap_or(0);
            let records = at + 1..at + 1 + size.div_ceil(512);
            at = records.end;
            if !matches!(header[156], b'x' | b'g' | b'L' | b'K') {
                continue;
            }
            for block in records {
                let mut tar = tar.clone();
                tar[block * 512..][..512].fill(0);
                let listing = Bundle::new(&[("a.tar", &tar)]).list(limits());
                assert!(listing.summary.problems > 0, "{block} of {blocks}");
                wiped += 1;
            }
        }
    }
    assert!(wiped > 20, "{wiped}");
}

#[test]
fn what_follows_a_tar() {
    let tar = tar_of(&[("a.txt", b"a")]);
    let after = |more: &[u8]| [tar.as_slice(), more].concat();
    // A long name with nothing it could be the name of.
    let mut named = tar_header(b'L', "././@LongLink", 4);
    named.extend(padded(b"name"));
    named.extend([0; 1024]);
    // A name for a whole tar, which has nothing in it.
    let mut label = tar_header(b'V', "backup", 0);
    label.extend([0; 1024]);
    let bundle = Bundle::new(&[
        ("blank.tar", &after(&[0; 9000])),
        ("blank.tar.gz", &gzip(&after(&[0; 9001]))),
        ("one-blank.tar", &tar[..tar.len() - 512]),
        ("words.tar", &after(b"something else")),
        ("words.tar.gz", &gzip(&after(b"something else"))),
        ("named.tar", &named),
        ("label.tar", &label),
        ("label.tar.gz", &gzip(&label)),
    ]);
    let listing = bundle.list(limits());
    for name in [
        "blank.tar",
        "blank.tar.gz",
        "one-blank.tar",
        "label.tar",
        "label.tar.gz",
    ] {
        assert_eq!(listing.at(name).problem, None, "{name}");
    }
    for name in ["words.tar", "words.tar.gz", "named.tar"] {
        assert_eq!(listing.at(name).problem, Some(Problem::Damaged), "{name}");
    }
    assert_eq!(count(&listing, b"a"), 5);
}

#[test]
fn entries_the_end_record_leaves_out() {
    let entries = [raw(b"a.txt", b"a"), raw(b"b.txt", b"b")];
    let (out, directory) = raw_parts(&entries);
    let one = directory.len() / 2;
    let zip = |count: u16, size: usize, position: usize| {
        [&out[..], &directory, &end(count, size, position)].concat()
    };
    let bundle = Bundle::new(&[
        ("covers-one.zip", &zip(1, one, out.len())),
        ("counts-two.zip", &zip(2, one, out.len())),
        ("covers-none.zip", &zip(0, 0, out.len())),
        ("covers-none-from-0.zip", &zip(0, 0, 0)),
        (
            "only-a-list.zip",
            &[&directory[..], &end(0, 0, directory.len())].concat(),
        ),
        ("right.zip", &zip(2, 2 * one, out.len())),
    ]);
    let listing = bundle.list(limits());
    for name in [
        "covers-one.zip",
        "counts-two.zip",
        "covers-none.zip",
        "covers-none-from-0.zip",
        "only-a-list.zip",
    ] {
        assert_eq!(listing.at(name).problem, Some(Problem::Damaged), "{name}");
    }
    assert_eq!(listing.at("right.zip").problem, None);
    // The ones that can still be found are.
    assert_eq!((count(&listing, b"a"), count(&listing, b"b")), (4, 4));
    let empty = Bundle::new(&[("empty.zip", &end(0, 0, 0))]).list(limits());
    assert_eq!(empty.at("empty.zip").problem, None);
    assert_eq!(empty.at("empty.zip").opened, Some(Opened::Opened));
}

#[test]
fn zips_joined_together() {
    // The same layout, so the second one's position leads to the first one's list.
    let zip = |letter: &[u8]| raw_zip(&[raw(letter, letter)], 1);
    let joined = [zip(b"a"), zip(b"b")].concat();
    let listing = Bundle::new(&[("joined.zip", &joined)]).list(limits());
    assert_eq!(count(&listing, b"b"), 1);
    assert_eq!(listing.at("joined.zip").problem, Some(Problem::Damaged));
}

/// Each way one zip can hide behind the list of another.
#[test]
fn zips_next_to_other_things() {
    let (a, b) = (zip_of(&[("a.txt", b"a")]), zip_of(&[("b.txt", b"b")]));
    let tar = gzip(&tar_of(&[("c.txt", b"c")]));
    let spanned = [b"PK\x07\x08", &a[..]].concat();
    // Its own list is gone, and another file was added with a new one.
    let (mut added, _) = raw_parts(&[raw(b"lost.txt", b"lost")]);
    let (contents, mut directory) = raw_parts(&[raw(b"new.txt", b"new")]);
    let position = u32::try_from(added.len()).unwrap();
    directory[42..46].copy_from_slice(&position.to_le_bytes());
    added.extend(contents);
    let end = end(1, directory.len(), added.len());
    let added = [added, directory, end].concat();
    let bundle = Bundle::new(&[
        ("1.zip", &[&a[..], &tar].concat()),
        ("2.zip", &[&a[..], &b[..b.len() - 22]].concat()),
        ("3.zip", &[b"MZ a program", &a[..], &b].concat()),
        ("4.zip", &[&spanned[..], &b].concat()),
        ("5.zip", &added),
        // On its own, that mark in front is fine.
        ("6.zip", &spanned),
        // The first one begins at the end of one read and goes on in the next.
        ("7.zip", &[&vec![b'P'; 65_526][..], &a, &b].concat()),
    ]);
    let listing = bundle.list(limits());
    for name in ["1.zip", "2.zip", "3.zip", "4.zip", "5.zip", "7.zip"] {
        assert_eq!(listing.at(name).problem, Some(Problem::Damaged), "{name}");
    }
    assert_eq!(listing.at("6.zip").problem, None);
}

/// A zip's list can be right about everything it names, and still not name
/// everything there is.
#[test]
fn a_zip_with_a_file_its_list_doesnt_explain() {
    let lost = raw_parts(&[raw(b"lost.txt", b"lost")]).0;
    let kept = || raw(b"kept.txt", b"kept");
    // Some files, and a list of only some of them.
    let naming = |all: &[_], from: usize, to: usize| {
        let (out, directory) = raw_parts(all);
        // Each entry in it has a name of eight letters.
        let directory = &directory[from * 54..to * 54];
        let count = u16::try_from(to - from).unwrap();
        [&out[..], directory, &end(count, directory.len(), out.len())].concat()
    };
    let file = |name: &str| raw(name.as_bytes(), &name.as_bytes()[..4]);
    let three = [kept(), file("lost.txt"), file("more.txt")];
    let last = [kept(), file("more.txt"), file("lost.txt")];
    let first = [file("lost.txt"), kept(), file("more.txt")];
    let mut between = raw_parts(&three);
    between.1.drain(54..108);
    let between_end = end(2, between.1.len(), between.0.len());
    let between = [between.0, between.1, between_end].concat();
    // Its size covers the next file as well.
    let packed = zip_of(&[("kept.txt", &[b'k'; 500])]);
    let mut covers = kept();
    let packed_len = u32::from_le_bytes(packed[18..22].try_into().unwrap()) as usize;
    covers.contents = packed[38..38 + packed_len].to_vec();
    covers.unpacked = Some(vec![b'k'; 500]);
    let honest = covers.clone();
    covers.contents.extend(&lost);
    let as_link = |mut entry: crate::hostile::Raw| {
        entry.link = true;
        raw_zip(&[entry], 1)
    };
    let (link, honest_link) = (as_link(covers.clone()), as_link(honest.clone()));
    // Another zip in front, and an entry that says it's where that one begins.
    let joined = |mut other: crate::hostile::Raw| {
        let first = raw_zip(&[raw(b"lost.txt", b"lost")], 1);
        other.position = Some(0);
        let (out, mut directory) = raw_parts(&[kept(), other]);
        let kept_at = u32::try_from(first.len()).unwrap();
        directory[42..46].copy_from_slice(&kept_at.to_le_bytes());
        let out = [first, out].concat();
        let end = end(2, directory.len(), out.len());
        [out, directory, end].concat()
    };
    // It says its contents go on forever, so there's no telling where they end.
    let mut endless = honest.clone();
    (endless.flags, endless.sizes) = (8, Some(u32::MAX));
    endless.extra = [&[1, 0, 8, 0][..], &[0xff; 8]].concat();
    let out = raw_parts(&[endless.clone(), file("lost.txt")]).0;
    let directory = raw_parts(&[endless]).1;
    let endless = [&out[..], &directory, &end(1, directory.len(), out.len())].concat();
    let mut locked = raw(b"mine.txt", b"");
    locked.flags = 1;
    let mut folder = raw(b"folder/", b"");
    folder.contents.clone_from(&lost);
    folder.unpacked = Some(Vec::new());
    let mut beside = kept();
    beside.inner_extra.clone_from(&lost);
    let mut field = kept();
    field.extra = [&[9, 9, lost.len() as u8, 0], &lost[..]].concat();
    // It's there, and the list says it's a folder.
    let (out, mut directory) = raw_parts(&[kept(), file("lost.txt")]);
    directory[54 + 16..54 + 28].fill(0);
    directory[54 + 46..].copy_from_slice(b"mineral/");
    let renamed = [&out[..], &directory, &end(2, directory.len(), out.len())].concat();
    let (out, mut directory) = raw_parts(&[kept()]);
    directory[32] = u8::try_from(lost.len()).unwrap();
    directory.extend(&lost);
    let note = [&out[..], &directory, &end(1, directory.len(), out.len())].concat();
    let plain = raw_zip(&[kept()], 1);
    let mut comment = plain[..plain.len() - 2].to_vec();
    comment.extend(u16::try_from(lost.len()).unwrap().to_le_bytes());
    comment.extend(&lost);
    for (what, zip) in [
        ("after the last one", naming(&last, 0, 2)),
        ("in front of the first one", naming(&first, 1, 3)),
        ("between two", between),
        ("in the space of another", raw_zip(&[covers], 1)),
        ("in the space of a link", link),
        ("in a space without end", endless),
        ("in front, called a folder", joined(raw(b"folder/", b""))),
        ("in front, called a locked file", joined(locked)),
        ("in a folder's own space", raw_zip(&[kept(), folder], 2)),
        ("next to the name", raw_zip(&[beside], 1)),
        ("in a field of the list", raw_zip(&[field], 1)),
        ("in a note of the list", note),
        ("under another name", renamed),
        ("between the end records", zip64_with(&[kept()], &lost)),
        ("in the comment", comment),
    ] {
        let listing = Bundle::new(&[("a.zip", &zip)]).list(limits());
        assert!(listing.summary.problems > 0, "{what}");
        assert_eq!(count(&listing, b"lost"), 0, "{what}");
    }
    // And the same zips without that.
    for zip in [
        plain,
        zip64(&[kept()]),
        raw_zip(&[honest], 1),
        honest_link,
        raw_zip(&three, 3),
    ] {
        assert_eq!(
            Bundle::new(&[("a.zip", &zip)])
                .list(limits())
                .summary
                .problems,
            0
        );
    }
}

/// The list can have another order than the files, and there can be a little
/// between them.
#[test]
fn a_zip_in_any_order() {
    let names: Vec<_> = (0..300).map(|n| format!("{n:03}.txt")).collect();
    let entries: Vec<_> = names
        .iter()
        .map(|n| raw(n.as_bytes(), n.as_bytes()))
        .collect();
    let (out, directory) = raw_parts(&entries);
    let entry = directory.len() / names.len();
    let shuffled = |skip: usize| {
        let order = (0..names.len()).map(|n| n * 131 % names.len()).skip(skip);
        let mixed: Vec<_> = order
            .flat_map(|n| &directory[n * entry..][..entry])
            .collect();
        let mixed: Vec<u8> = mixed.into_iter().copied().collect();
        let end = end((names.len() - skip) as u16, mixed.len(), out.len());
        [&out[..], &mixed, &end].concat()
    };
    let problem = |zip: &[u8]| {
        let listing = Bundle::new(&[("a.zip", zip)]).list(limits());
        listing.at("a.zip").problem
    };
    assert_eq!(problem(&shuffled(0)), None);
    assert_eq!(problem(&shuffled(1)), Some(Problem::Damaged));
}

/// One of two copies of a damaged backup has a name that says what it is.
#[test]
fn a_copy_with_a_better_name() {
    let mut tar = tar_header(b'5', "photos/", 0);
    tar.extend(tar_of(&[
        ("photos/1.jpg", b"one"),
        ("photos/2.jpg", b"two"),
    ]));
    tar[..512].fill(b'?');
    let backup = gzip(&tar);
    let zip = gzip(&zip_of(&[("in it.txt", b"in it")]));
    // Packed twice, and what's inside is longer than what's looked at.
    let dice = Dice::new(8);
    let noise: Vec<u8> = (0..2000).map(|_| dice.below(256) as u8).collect();
    let twice = gzip(&tar_of(&[("twice.bin", &noise)]));
    let bundle = Bundle::new(&[
        ("1-backup", &backup),
        ("2-backup.tar.gz", &backup),
        ("3.jar.gz", &zip),
        ("4.zip.gz", &zip),
        ("5.zip.gz", &zip),
        ("._6.zip.gz", &gzip(b"not a zip")),
        ("7.zip.gz", &gzip(b"not a zip")),
        ("8.tar.gz", &gzip(&twice)),
    ]);
    let listing = bundle.list(limits());
    assert_eq!(count(&listing, &noise), 1);
    assert_eq!(listing.at("8.tar.gz").problem, None);
    assert_eq!(listing.at("._6.zip").format, None);
    assert_eq!(listing.at("7.zip").problem, Some(Problem::Damaged));
    let tar = listing.at("2-backup.tar.gz");
    assert_eq!((tar.problem, tar.same_as), (Some(Problem::Damaged), None));
    assert_eq!(count(&listing, b"in it"), 1);
    assert_eq!(
        listing.at("5.zip.gz").same_as,
        Some(listing.at("4.zip.gz").id)
    );
}

/// Tapes and old programs fill up the last block with zeros. That's no damage,
/// unless it's more than a block takes.
#[test]
fn compressed_files_filled_up_with_zeros() {
    let tar = tar_of(&[("in it.txt", b"in it")]);
    for (name, packed) in [
        ("notes.txt.gz", gzip(b"some notes")),
        ("notes.txt.bz2", bzip2(b"some notes")),
        ("notes.txt.zst", zstd(b"some notes", 10)),
        ("backup.tar.gz", gzip(&tar)),
    ] {
        let problem = |length: usize| {
            let mut filled = packed.clone();
            filled.resize(length, 0);
            Bundle::new(&[(name, &filled)])
                .list(limits())
                .at(name)
                .problem
        };
        assert_eq!(problem(512), None, "{name}");
        assert_eq!(problem(10 * 1024), None, "{name}");
        assert_eq!(problem(511), Some(Problem::Damaged), "{name}");
        assert_eq!(problem(40 * 1024 + 512), Some(Problem::Damaged), "{name}");
        let mut other = packed.clone();
        other.resize(512, 0);
        other[511] = 1;
        let listing = Bundle::new(&[(name, &other)]).list(limits());
        assert_eq!(listing.at(name).problem, Some(Problem::Damaged), "{name}");
        // The next one starts exactly where another read does.
        let mut apart = packed.clone();
        apart.resize(64 * 1024, 0);
        apart.extend(&packed);
        let listing = Bundle::new(&[(name, &apart)]).list(limits());
        assert_eq!(listing.at(name).problem, Some(Problem::Damaged), "{name}");
    }
    // Inside a zip there are no blocks to fill up.
    let filled = |zeros: usize| {
        let mut entry = raw(b"notes.txt", &zstd(b"some notes", 10));
        entry.contents.resize(entry.contents.len() + zeros, 0);
        entry.unpacked = Some(b"some notes".to_vec());
        let mut zip = raw_zip(&[entry], 1);
        let directory = zip.windows(4).position(|four| four == b"PK\x01\x02");
        for method in [8, directory.unwrap() + 10] {
            zip[method] = 93;
        }
        let listing = Bundle::new(&[("a.zip", &zip)]).list(limits());
        listing.at("notes.txt").problem
    };
    assert_eq!(filled(0), None);
    assert_eq!(filled(100), Some(Problem::Damaged));
}

fn bzip2(contents: &[u8]) -> Vec<u8> {
    let mut packed = Vec::new();
    let mut from = bzip2::read::BzEncoder::new(contents, bzip2::Compression::best());
    std::io::Read::read_to_end(&mut from, &mut packed).unwrap();
    packed
}

/// The bytes decide, also when the name looks like what Macs add.
#[test]
fn a_real_zip_with_the_name_of_an_extra_file() {
    let zip = zip_of(&[("in it.txt", b"in it")]);
    let extra = [0, 5, 22, 7, 0, 2, 0, 0];
    let bundle = Bundle::new(&[("._photos.zip", &zip), ("._other.zip", &extra)]);
    let listing = bundle.list(limits());
    assert_eq!(count(&listing, b"in it"), 1);
    assert_eq!(listing.at("._other.zip").format, None);
}

#[test]
fn a_directory_with_more_than_its_entries() {
    let entries = [raw(b"a.txt", b"a"), raw(b"b.txt", b"b")];
    let (out, directory) = raw_parts(&entries);
    let zip = |more: &[u8]| {
        let size = directory.len() + more.len();
        [&out[..], &directory, more, &end(2, size, out.len())].concat()
    };
    let bundle = Bundle::new(&[
        ("more.zip", &zip(b"PK\x01\x03 and more")),
        ("four.zip", &zip(b"PK\x01\x03")),
        ("little.zip", &zip(b"PK")),
        ("signed.zip", &zip(b"PK\x05\x05\x04\0sign")),
        ("signed-oddly.zip", &zip(b"PK\x05\x05\x04\0signed")),
    ]);
    let listing = bundle.list(limits());
    for name in ["more.zip", "four.zip", "little.zip", "signed-oddly.zip"] {
        assert_eq!(listing.at(name).problem, Some(Problem::Damaged), "{name}");
    }
    assert_eq!(listing.at("signed.zip").problem, None);
    assert_eq!((count(&listing, b"a"), count(&listing, b"b")), (5, 5));
}

/// One entry can't be made out, and the next one is right there.
#[test]
fn an_entry_that_doesnt_say_where_it_is() {
    let mut sizes = raw(b"sizes.txt", b"sizes");
    sizes.sizes = Some(u32::MAX);
    let mut place = raw(b"place.txt", b"place");
    place.position = Some(u32::MAX - 1);
    // The header in front of it leaves its sizes for later, so only the
    // checksum says that this one isn't empty.
    let mut folder = raw(b"folder/", b"in it");
    (folder.sizes, folder.flags) = (Some(0), 8);
    let entries = [
        raw(b"1.txt", b"1"),
        sizes,
        place,
        folder,
        raw(b"2.txt", b"2"),
    ];
    let listing = Bundle::new(&[("a.zip", &raw_zip(&entries, 5))]).list(limits());
    for name in ["sizes.txt", "place.txt", "folder/"] {
        assert_eq!(listing.at(name).problem, Some(Problem::Damaged), "{name}");
    }
    assert_eq!(listing.at("2.txt").sha256, Some(sha256(b"2")));
    assert_eq!(listing.at("a.zip").problem, None);
}

#[test]
fn a_name_has_a_part_in_how_its_read() {
    let text = gzip(&[b't'; 2000]);
    let broken = b"PK\x03\x04 and nothing more";
    let bundle = Bundle::new(&[
        ("1.tgz", &text),
        ("2.txt.gz", &text),
        ("3.txt.gz", &text),
        ("4.zip", broken),
        ("5.zip", broken),
    ]);
    let listing = bundle.list(limits());
    // Neither was opened, so neither stands in for the other.
    for name in ["4.zip", "5.zip"] {
        assert_eq!(listing.at(name).problem, Some(Problem::Damaged), "{name}");
    }
    let first = listing.at("1.tgz");
    assert_eq!(
        (first.opened, first.problem),
        (Some(Opened::KeptNotOpened), Some(Problem::Damaged))
    );
    assert_eq!(listing.at("2.txt").sha256, Some(sha256(&[b't'; 2000])));
    assert_eq!(
        listing.at("3.txt.gz").same_as,
        Some(listing.at("2.txt.gz").id)
    );
}

#[test]
fn a_file_with_the_name_of_a_folder() {
    let mut dos = raw(b"dos\\", b"in dos");
    dos.made_on = 0;
    // Four bytes whose checksum is the same as that of nothing.
    let odd = raw(b"odd/", b"\x9d\x0a\xd9\x6d");
    // Some programs compress the nothing in a folder.
    let mut packed = raw(b"packed/", b"\x03\0");
    packed.unpacked = Some(Vec::new());
    // It says there was something, and there's nothing.
    let mut gone = raw(b"gone/", b"");
    gone.unpacked = Some(odd.contents.clone());
    let files = [
        raw(b"zip/", b"in zip"),
        raw(b"real/", b""),
        dos,
        odd,
        packed,
        gone,
    ];
    let zip = raw_zip(&files, 6);
    let mut tar = tar_header(b'0', "tar/", 6);
    tar.extend(padded(b"in tar"));
    tar.extend(tar_header(b'0', "old/", 0));
    tar.extend([0; 1024]);
    let listing = Bundle::new(&[("a.zip", &zip), ("b.tar", &tar)]).list(limits());
    for (name, contents) in [("zip/", "in zip"), ("dos/", "in dos"), ("tar/", "in tar")] {
        let file = listing.at(name);
        assert_eq!((file.what, file.problem), (What::File, None), "{name}");
        assert_eq!(file.sha256, Some(sha256(contents.as_bytes())), "{name}");
    }
    assert_eq!(listing.at("odd/").what, What::File);
    assert_eq!(listing.at("gone/").problem, Some(Problem::Damaged));
    assert_eq!(listing.at("packed/").what, What::Folder);
    assert_eq!(listing.at("real/").what, What::Folder);
    assert_eq!(listing.at("old/").what, What::Folder);
}

#[test]
fn an_entry_that_isnt_what_the_zip_says() {
    let mut short = raw(b"short.txt", b"four");
    short.sizes = Some(3);
    let mut lost = raw(b"lost.txt", b"");
    lost.position = Some(7);
    let mut link = raw(b"link", b"target");
    link.link = true;
    let mut bad_link = link.clone();
    bad_link.name = b"bad-link".to_vec();
    let mut zip = raw_zip(&[short, lost, link, bad_link, raw(b"fine", b"fine")], 5);
    let last = zip.windows(6).rposition(|six| six == b"target").unwrap();
    zip[last] = b'T';
    // The header in front of a file can say something else than the list.
    let sized = |sizes: Option<[u8; 4]>| {
        let mut zip = raw_zip(&[raw(b"sized.txt", b"sized")], 1);
        if let Some(sizes) = sizes {
            zip[18..22].copy_from_slice(&sizes);
            zip[22..26].copy_from_slice(&sizes);
        }
        zip
    };
    let mut emptied = sized(None);
    let list = emptied.windows(4).position(|four| four == b"PK\x01\x02");
    emptied[list.unwrap() + 16..][..12].fill(0);
    let mut follow = sized(Some([9, 0, 0, 0]));
    follow[6] = 8;
    let mut unmarked = sized(None);
    unmarked[0] = b'Q';
    for (zip, problem) in [
        (sized(None), None),
        (sized(Some([0; 4])), None),
        (sized(Some([0xff; 4])), None),
        (follow, None),
        (sized(Some([9, 0, 0, 0])), Some(Problem::Damaged)),
        (emptied, Some(Problem::Damaged)),
        (unmarked, Some(Problem::Damaged)),
    ] {
        let listing = Bundle::new(&[("sized.zip", &zip)]).list(limits());
        assert_eq!(listing.at("sized.txt").problem, problem);
    }
    // Everything fits but the name, so another file may have been here once.
    let mut other = sized(None);
    other[30] = b'S';
    let listing = Bundle::new(&[("sized.zip", &other)]).list(limits());
    assert_eq!(listing.at("sized.txt").problem, None);
    assert_eq!(listing.at("sized.zip").problem, Some(Problem::Damaged));
    // It unpacks to far more than it says, and that isn't gone along with.
    let mut liar = zip_of(&[("zeros", &vec![0; 32 << 20])]);
    let directory = liar
        .windows(4)
        .rposition(|four| four == b"PK\x01\x02")
        .unwrap();
    liar[directory + 24..directory + 28].copy_from_slice(&10u32.to_le_bytes());
    // And one that unpacks to less, with the right checksum.
    let mut less = zip_of(&[("less.txt", &[b'l'; 5000])]);
    let directory = less
        .windows(4)
        .rposition(|four| four == b"PK\x01\x02")
        .unwrap();
    less[directory + 24..directory + 28].copy_from_slice(&5001u32.to_le_bytes());
    let mut limits = limits();
    (limits.ratio, limits.top_bytes) = (1, 4 * MIB);
    let bundle = Bundle::new(&[("a.zip", &zip), ("less.zip", &less), ("liar.zip", &liar)]);
    let listing = bundle.list(limits);
    for name in ["short.txt", "lost.txt", "bad-link", "less.txt", "zeros"] {
        assert_eq!(listing.at(name).problem, Some(Problem::Damaged), "{name}");
    }
    assert_eq!(listing.at("link").link.as_deref(), Some("target"));
    listing.at("fine");
    assert!(!listing.at("liar.zip").cut);
}

#[test]
fn a_zstd_frame_that_says_how_long_it_is() {
    let mut skipped = vec![0x50, 0x2a, 0x4d, 0x18, 9, 0, 0, 0];
    skipped.extend([1; 9]);
    let mut cut = zstd(b"hello", 5);
    cut.extend(&skipped[..12]);
    let bundle = Bundle::new(&[
        (
            "right.txt.zst",
            &[&skipped[..], &zstd(b"hello", 5)].concat(),
        ),
        ("wrong.txt.zst", &zstd(b"hello", 6)),
        ("cut.txt.zst", &cut),
        (
            "second.txt.zst",
            &[zstd(b"hello", 5), zstd(b"you", 2)].concat(),
        ),
    ]);
    let listing = bundle.list(limits());
    let right = listing.at("right.txt");
    assert_eq!(
        (right.sha256.clone(), right.problem),
        (Some(sha256(b"hello")), None)
    );
    for name in ["wrong.txt", "cut.txt", "second.txt"] {
        assert_eq!(listing.at(name).problem, Some(Problem::Damaged), "{name}");
    }
}

#[test]
fn a_wrong_byte_in_a_second_stream() {
    for extension in ["gz", "bz2", "xz", "zst"] {
        let name = format!("joined.txt.{extension}");
        let whole = read_fixture(&name);
        // Every byte of the second one, its own checksums included.
        for at in whole.len() / 2 + 8..whole.len() {
            let mut damaged = whole.clone();
            damaged[at] ^= 0x10;
            let listing = Bundle::new(&[(&name, &damaged)]).list(limits());
            let fine = count(&listing, b"first half\nsecond half\n") == 1;
            assert!(fine || listing.summary.problems > 0, "{name} at {at}");
        }
    }
}

/// Room for a decoder on its own, and next to none inside another.
fn little_memory() -> Limits {
    let mut limits = limits();
    limits.inner_decoder_memory = 2048;
    limits
}

#[test]
fn a_copy_that_didnt_get_enough_memory_doesnt_stand_in_for_a_whole_one() {
    let contents = [b'm'; 4096];
    let inner = zstd(&contents, 4096);
    let around = tar_of(&[("copy.txt.zst", &inner)]);
    let around = zstd(&around, u32::try_from(around.len()).unwrap());
    let bundle = Bundle::new(&[("1.tar.zst", &around), ("2.txt.zst", &inner)]);
    let listing = bundle.list(little_memory());
    assert_eq!(listing.at("copy.txt").problem, Some(Problem::CouldNotRead));
    assert!(listing.at("copy.txt.zst").cut && listing.at("1.tar.zst").cut);
    assert_eq!(listing.at("2.txt").sha256, Some(sha256(&contents)));
    // With the usual share, the first copy is the one that's opened.
    let listing = bundle.list(limits());
    assert_eq!(listing.at("copy.txt").sha256, Some(sha256(&contents)));
    let second = listing.at("2.txt.zst");
    assert_eq!(second.problem, Some(Problem::AlreadyOpened));
}

#[test]
fn a_decoder_that_wants_too_much_memory() {
    let mut limits = limits();
    limits.decoder_memory = 2048;
    let old = read_fixture("methods.zip");
    let new = read_fixture("newer-methods.zip");
    let listing = Bundle::new(&[("a.zip", &old), ("b.zip", &new)]).list(limits);
    for name in ["lzma.txt", "xz.txt"] {
        let problem = listing.at(name).problem;
        assert_eq!(problem, Some(Problem::CouldNotRead), "{name}");
    }
    assert_eq!(listing.at("deflate64.txt").problem, None);
}

#[test]
fn a_file_that_takes_long_and_unpacks_to_nothing() {
    let mut skipped = vec![0x50, 0x2a, 0x4d, 0x18];
    skipped.extend((8u32 << 20).to_le_bytes());
    skipped.resize(skipped.len() + (8 << 20), 0);
    let mut limits = limits();
    (limits.ratio, limits.top_bytes) = (0, MIB);
    let listing = Bundle::new(&[("nothing.zst", &skipped)]).list(limits);
    let nothing = listing.at("nothing.zst");
    assert_eq!(nothing.problem, Some(Problem::ExpandsTooFar));
}

#[test]
fn a_big_container_may_have_as_much_as_its_size_allows() {
    let contents = vec![b'b'; 64 * 1024];
    let mut limits = limits();
    limits.top_bytes = 1024;
    let listing = Bundle::new(&[("big.tar", &tar_of(&[("b.txt", &contents)]))]).list(limits);
    assert_eq!(listing.at("b.txt").sha256, Some(sha256(&contents)));
    assert_eq!(listing.summary.problems, 0);
}

#[test]
fn too_deep_is_said_even_with_no_room() {
    let inner = zip_of(&[("deep.txt", b"deep")]);
    let outer = zip_of(&[("inner.zip", &inner)]);
    let mut limits = limits();
    (limits.depth, limits.in_memory, limits.scratch) = (0, 0, 0);
    let listing = Bundle::new(&[("outer.zip", &outer)]).list(limits);
    assert_eq!(listing.at("inner.zip").problem, Some(Problem::TooDeep));
}

#[test]
fn only_so_many_containers_are_remembered() {
    let (a, b) = (zip_of(&[("a", b"a")]), zip_of(&[("b", b"b")]));
    let mut limits = limits();
    limits.remembered = 1;
    let bundle = Bundle::new(&[("1.zip", &a), ("2.zip", &b), ("3.zip", &a), ("4.zip", &b)]);
    let listing = bundle.list(limits);
    assert_eq!(listing.at("3.zip").problem, Some(Problem::AlreadyOpened));
    assert_eq!(listing.at("4.zip").opened, Some(Opened::Opened));
    assert_eq!(count(&listing, b"b"), 2);
}

#[test]
fn a_file_with_more_holes_than_fit_in_its_header() {
    let listing = list_files(&[fixture("many-holes-gnu.tar.gz")]);
    let holes = listing.at("holes.bin");
    assert_eq!(holes.problem, Some(Problem::CouldNotRead));
    assert_eq!(holes.size, Some(40 * 65536));
    let after = listing.at("zafter.txt");
    assert_eq!(after.sha256, Some(sha256(b"after the holes\n")));
    let tar = listing.at("many-holes-gnu.tar.gz");
    assert_eq!((tar.format, tar.problem), (Some(Format::TarGzip), None));
}

#[test]
fn headers_that_old_programs_wrote() {
    // A second name for a file, with the size of the file it names.
    let mut tar = tar_header(b'1', "other-name", 5000);
    // A checksum added up from signed bytes.
    let mut signed = tar_header(b'0', "accent", 2);
    signed[..3].copy_from_slice(&[0xe9, b't', 0xe9]);
    signed[148..156].fill(b' ');
    let sum: i32 = signed.iter().map(|b| i32::from(b.cast_signed())).sum();
    signed[148..156].copy_from_slice(format!("{sum:06o}\0 ").as_bytes());
    tar.extend(signed);
    tar.extend(padded(b"hi"));
    tar.extend([0; 1024]);
    let listing = Bundle::new(&[("old.tar", &tar)]).list(limits());
    assert_eq!(listing.at("other-name").what, What::HardLink);
    assert_eq!(count(&listing, b"hi"), 1);
    assert_eq!(listing.at("old.tar").problem, None);
}

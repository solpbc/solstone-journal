// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::BTreeSet;
use std::panic;
use std::sync::Once;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use solstone_core_bundles::{Limits, Opened, Problem, What};

use crate::kit::{
    Bundle, Dice, MIB, gzip, limits, padded, read_fixture, sha256, stored_zip_of, tar_header,
    tar_of, zip_of,
};

/// A zip written field by field, so that any of them can be wrong.
#[derive(Clone)]
pub(crate) struct Raw {
    pub(crate) name: Vec<u8>,
    pub(crate) contents: Vec<u8>,
    /// What the contents unpack to, when they're compressed.
    pub(crate) unpacked: Option<Vec<u8>>,
    /// Where the directory says the entry is. Its real place when None.
    pub(crate) position: Option<u32>,
    pub(crate) sizes: Option<u32>,
    pub(crate) extra: Vec<u8>,
    /// The same, in front of the contents.
    pub(crate) inner_extra: Vec<u8>,
    pub(crate) flags: u16,
    pub(crate) made_on: u8,
    pub(crate) link: bool,
}

pub(crate) fn raw(name: &[u8], contents: &[u8]) -> Raw {
    Raw {
        name: name.to_vec(),
        contents: contents.to_vec(),
        unpacked: None,
        position: None,
        sizes: None,
        extra: Vec::new(),
        inner_extra: Vec::new(),
        flags: 0,
        made_on: 3,
        link: false,
    }
}

fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = flate2::Crc::new();
    crc.update(bytes);
    crc.sum()
}

/// The entries' own part, then the directory.
pub(crate) fn raw_parts(entries: &[Raw]) -> (Vec<u8>, Vec<u8>) {
    let (mut out, mut directory) = (Vec::new(), Vec::new());
    for entry in entries {
        let at = u32::try_from(out.len()).unwrap();
        let name = u16::try_from(entry.name.len()).unwrap();
        let size = u32::try_from(entry.contents.len()).unwrap();
        let sizes = entry.sizes.unwrap_or(size);
        let shared = |out: &mut Vec<u8>, sizes: u32| {
            out.extend(20u16.to_le_bytes());
            out.extend(entry.flags.to_le_bytes());
            let unpacked = entry.unpacked.as_ref();
            out.extend(if unpacked.is_some() { [8, 0] } else { [0, 0] });
            out.extend([0; 4]);
            out.extend(crc32(unpacked.unwrap_or(&entry.contents)).to_le_bytes());
            out.extend(sizes.to_le_bytes());
            out.extend(unpacked.map_or(sizes, |all| all.len() as u32).to_le_bytes());
            out.extend(name.to_le_bytes());
        };
        out.extend(b"PK\x03\x04");
        shared(&mut out, size);
        out.extend((entry.inner_extra.len() as u16).to_le_bytes());
        out.extend(&entry.name);
        out.extend(&entry.inner_extra);
        out.extend(&entry.contents);

        directory.extend(b"PK\x01\x02");
        directory.extend([20, entry.made_on]);
        shared(&mut directory, sizes);
        directory.extend(u16::try_from(entry.extra.len()).unwrap().to_le_bytes());
        directory.extend([0; 6]);
        let mode = if entry.link { 0o120_777u32 << 16 } else { 0 };
        directory.extend(mode.to_le_bytes());
        directory.extend(entry.position.unwrap_or(at).to_le_bytes());
        directory.extend(&entry.name);
        directory.extend(&entry.extra);
    }
    (out, directory)
}

pub(crate) fn end(count: u16, size: usize, position: usize) -> Vec<u8> {
    let mut end = b"PK\x05\x06\0\0\0\0".to_vec();
    end.extend(count.to_le_bytes());
    end.extend(count.to_le_bytes());
    end.extend(u32::try_from(size).unwrap().to_le_bytes());
    end.extend(u32::try_from(position).unwrap().to_le_bytes());
    end.extend([0; 2]);
    end
}

pub(crate) fn raw_zip(entries: &[Raw], count: u16) -> Vec<u8> {
    let (mut out, directory) = raw_parts(entries);
    let end = end(count, directory.len(), out.len());
    out.extend(directory);
    out.extend(end);
    out
}

fn small() -> Limits {
    let mut small = limits();
    small.ratio = 1;
    small.top_bytes = 4 * MIB;
    small.nested_bytes = MIB;
    small.top_entries = 4000;
    small.nested_entries = 1000;
    small
}

#[test]
fn a_file_that_unpacks_to_far_too_much() {
    let bomb = zip_of(&[("zeros", &vec![0; 32 << 20]), ("after.txt", b"after\n")]);
    let listing =
        Bundle::new(&[("bomb.zip", &bomb), ("bomb.gz", &gzip(&vec![0; 32 << 20]))]).list(small());
    for name in ["bomb.zip", "bomb.gz"] {
        let bomb = listing.at(name);
        assert_eq!(bomb.problem, Some(Problem::ExpandsTooFar), "{name}");
        assert!(bomb.cut && bomb.sha256.is_some(), "{name}");
    }
    assert_eq!(listing.at("zeros").problem, Some(Problem::ExpandsTooFar));
    assert!(!listing.paths().contains(&"after.txt"));
}

#[test]
fn a_bad_container_doesnt_use_up_the_one_around_it() {
    let bomb = zip_of(&[("zeros", &vec![0; 2 << 20])]);
    let many = stored_zip_of(
        &(0..1500)
            .map(|n| (format!("{n}"), Vec::new()))
            .collect::<Vec<_>>()
            .iter()
            .map(|(name, contents)| (name.as_str(), contents.as_slice()))
            .collect::<Vec<_>>(),
    );
    let outer = zip_of(&[
        ("bomb.zip", &bomb),
        ("many.zip", &many),
        ("after.txt", b"after\n"),
    ]);
    let listing = Bundle::new(&[("outer.zip", &outer)]).list(small());
    for name in ["bomb.zip", "many.zip"] {
        assert_eq!(
            listing.at(name).problem,
            Some(Problem::ExpandsTooFar),
            "{name}"
        );
    }
    assert_eq!(listing.at("after.txt").sha256, Some(sha256(b"after\n")));
    let outer = listing.at("outer.zip");
    assert_eq!((outer.problem, outer.cut), (None, true));
}

#[test]
fn a_bundle_has_a_budget_of_its_own() {
    // Each of these is within its own limits, and together they aren't.
    let mut limits = small();
    limits.top_bytes = 4 * MIB;
    limits.bundle_bytes = 6 * MIB;
    let bombs: Vec<_> = (0u8..4)
        .map(|n| (format!("{n}.zip"), zip_of(&[("same", &vec![n; 3 << 20])])))
        .collect();
    let files: Vec<_> = bombs
        .iter()
        .map(|(n, z)| (n.as_str(), z.as_slice()))
        .collect();
    // Once it's spent, a small honest file still brings enough of its own.
    limits.ratio = 100;
    let listing = Bundle::new(&files).list(limits);
    let cut = (0..4)
        .filter(|n| listing.at(&format!("{n}.zip")).cut)
        .count();
    assert_eq!(cut, 2);
}

#[test]
fn entries_that_share_their_contents() {
    // A thousand entries, and every one is the same mebibyte.
    let mut entries = vec![raw(b"first", &vec![7; 1 << 20])];
    let mut again = raw(b"again", &[]);
    again.position = Some(0);
    again.sizes = Some(1 << 20);
    entries.extend(vec![again; 999]);
    let zip = raw_zip(&entries, 1000);
    let listing = Bundle::new(&[("overlap.zip", &zip)]).list(small());
    assert_eq!(
        listing.at("overlap.zip").problem,
        Some(Problem::ExpandsTooFar)
    );
    assert!(listing.entries.len() < 10);
}

/// Nothing comes out of these, and looking through them still takes time.
#[test]
fn entries_that_share_what_has_to_be_searched() {
    let nothing = |name: &[u8], contents: &[u8]| {
        let mut entry = raw(name, contents);
        entry.unpacked = Some(Vec::new());
        entry
    };
    // A thousand entries that need two bytes of the same mebibyte.
    let covers = nothing(b"same", &[&[3, 0], &[7; 1 << 20][..]].concat());
    // And with the same long field in front of their contents.
    let mut field = nothing(b"same", &[3, 0]);
    field.inner_extra = vec![7; 60_000];
    for first in [covers, field] {
        let mut again = nothing(b"same", &[]);
        again.position = Some(0);
        again.sizes = Some(first.contents.len() as u32);
        let mut entries = vec![first];
        entries.extend(vec![again; 999]);
        let zip = raw_zip(&entries, 1000);
        let listing = Bundle::new(&[("overlap.zip", &zip)]).list(small());
        let overlap = listing.at("overlap.zip");
        assert_eq!(overlap.problem, Some(Problem::ExpandsTooFar));
        assert!(overlap.cut && listing.entries.len() < 100);
    }
}

#[test]
fn containers_inside_containers_without_end() {
    let mut nested = zip_of(&[("bottom.txt", b"bottom\n")]);
    for level in (1..20).rev() {
        nested = stored_zip_of(&[(&format!("level-{level}.zip"), &nested)]);
    }
    let mut limits = limits();
    limits.depth = 5;
    let listing = Bundle::new(&[("level-0.zip", &nested)]).list(limits);
    assert_eq!(listing.at("level-5.zip").opened, Some(Opened::Opened));
    let last = listing.at("level-6.zip");
    assert_eq!(last.problem, Some(Problem::TooDeep));
    assert_eq!(last.opened, Some(Opened::KeptNotOpened));
    assert!(last.sha256.is_some() && last.cut);
    assert!(!listing.paths().contains(&"level-7.zip"));
    // Nothing went wrong with the others, and they aren't whole either.
    assert_eq!(listing.at("level-0.zip").problem, None);
    assert!(listing.at("level-0.zip").cut);
}

#[test]
fn a_copy_that_was_cut_doesnt_stand_in_for_a_whole_one() {
    let inner = zip_of(&[("deep.txt", b"deep\n")]);
    let far = stored_zip_of(&[("b.zip", &stored_zip_of(&[("copy.zip", &inner)]))]);
    let mut limits = limits();
    limits.depth = 1;
    let listing = Bundle::new(&[("1-far.zip", &far), ("2-near.zip", &inner)]).list(limits);
    assert_eq!(listing.at("copy.zip").problem, Some(Problem::TooDeep));
    assert_eq!(listing.at("2-near.zip").opened, Some(Opened::Opened));
    listing.at("deep.txt");
}

#[test]
fn a_nested_container_too_big_for_scratch() {
    let dice = Dice::new(5);
    let noise: Vec<u8> = (0..3 << 20).map(|_| dice.below(256) as u8).collect();
    let inner = stored_zip_of(&[("noise.bin", &noise)]);
    let outer = zip_of(&[("inner.zip", &inner), ("after.txt", b"after\n")]);
    let mut limits = limits();
    limits.in_memory = 64 * 1024;
    limits.scratch = 2 * MIB;
    let listing = Bundle::new(&[("outer.zip", &outer)]).list(limits.clone());
    let kept = listing.at("inner.zip");
    assert_eq!(kept.problem, Some(Problem::NoRoom));
    assert_eq!(kept.sha256, Some(sha256(&inner)));
    assert_eq!(kept.size, Some(inner.len() as u64));
    assert!(kept.cut);
    listing.at("after.txt");
    // With room, it's opened.
    limits.scratch = 4 * MIB;
    let listing = Bundle::new(&[("outer.zip", &outer)]).list(limits);
    assert_eq!(listing.at("noise.bin").sha256, Some(sha256(&noise)));
}

#[test]
fn names_are_reported_and_never_used() {
    let names: [&[u8]; 6] = [
        b"../../up.txt",
        b"/etc/absolute.txt",
        b"C:\\windows.txt",
        b"with\0nul.txt",
        b"caf\xe9-latin.txt",
        b"caf\x82-dos.txt",
    ];
    let entries: Vec<_> = names.iter().map(|name| raw(name, b"x")).collect();
    let zip = raw_zip(&entries, 6);
    let mut tar = Vec::new();
    for name in names {
        let mut header = tar::Header::new_ustar();
        header.as_old_mut().name[..name.len()].copy_from_slice(name);
        header.set_size(1);
        header.set_cksum();
        tar.extend(header.as_bytes());
        tar.extend(padded(b"x"));
    }
    tar.extend([0; 1024]);
    let bundle = Bundle::new(&[("names.zip", &zip), ("names.tar", &tar)]);
    let before = std::fs::read_dir(bundle.folder.path()).unwrap().count();
    let listing = bundle.list(limits());
    assert_eq!(
        std::fs::read_dir(bundle.folder.path()).unwrap().count(),
        before
    );
    let named = |path: &str| {
        let found = listing.entries.iter().filter(|entry| entry.path == path);
        assert!(
            found
                .clone()
                .all(|e| e.sha256 == Some(sha256(b"x")) && e.problem.is_none())
        );
        found.count()
    };
    assert_eq!(named("../../up.txt"), 2);
    assert_eq!(named("/etc/absolute.txt"), 2);
    assert_eq!(named("C:\\windows.txt"), 2);
    // A tar's own name field ends at the first NUL.
    assert_eq!((named("with\0nul.txt"), named("with")), (1, 1));
    // Zip names without a word on their letters are in the first PCs' ones.
    assert_eq!(named("caf\u{398}-latin.txt"), 1);
    assert_eq!(named("café-dos.txt"), 1);
    assert_eq!(named("caf\u{fffd}-latin.txt"), 1);
    let odd = listing
        .entries
        .iter()
        .filter(|entry| entry.raw_path.is_some());
    assert_eq!(odd.count(), 4);
}

#[test]
fn names_a_zip_can_spell_in_more_than_one_way() {
    let mut unicode = raw(b"caf?.txt", b"1");
    let name = "café-extra.txt".as_bytes();
    unicode.extra = 0x7075u16.to_le_bytes().to_vec();
    unicode
        .extra
        .extend(u16::try_from(name.len() + 5).unwrap().to_le_bytes());
    unicode.extra.push(1);
    unicode.extra.extend(crc32(b"caf?.txt").to_le_bytes());
    unicode.extra.extend(name);
    // The same field left behind by a program that changed the name.
    let mut stale = unicode.clone();
    stale.name = b"renamed.txt".to_vec();
    // Macs write UTF-8 and don't say so.
    let mac = raw("café-mac.txt".as_bytes(), b"3");
    let mut windows = raw(b"folder\\file.txt", b"4");
    windows.made_on = 0;
    // The name's own bytes aren't UTF-8, and the field says what they mean.
    let mut both = unicode.clone();
    both.name = b"caf\x82.txt".to_vec();
    both.extra[5..9].copy_from_slice(&crc32(&both.name).to_le_bytes());
    both.extra.truncate(both.extra.len() - 4);
    both.extra[2] -= 4;
    let zip = raw_zip(&[unicode, stale, mac, windows, both], 5);
    let listing = Bundle::new(&[("names.zip", &zip)]).list(limits());
    for path in [
        "café-extra.txt",
        "renamed.txt",
        "café-mac.txt",
        "folder/file.txt",
    ] {
        assert_eq!(listing.at(path).raw_path, None, "{path}");
    }
    let raw_path = listing.at("café-extra").raw_path.as_deref();
    assert_eq!(raw_path, Some("636166822e747874"));
}

#[test]
fn two_entries_with_the_same_name() {
    let zip = raw_zip(&[raw(b"twin.txt", b"one"), raw(b"twin.txt", b"two")], 2);
    let listing = Bundle::new(&[("twins.zip", &zip)]).list(limits());
    let twins = listing.entries.iter().filter(|e| e.path == "twin.txt");
    let hashes: BTreeSet<_> = twins.filter_map(|e| e.sha256.clone()).collect();
    assert_eq!(hashes, BTreeSet::from([sha256(b"one"), sha256(b"two")]));
}

#[test]
fn a_zip_with_more_entries_than_its_count_can_hold() {
    let entries: Vec<_> = (0..70_000)
        .map(|n| raw(format!("{n}.txt").as_bytes(), b""))
        .collect();
    let list = |zip: &[u8]| Bundle::new(&[("many.zip", zip)]).list(limits());
    // Some programs let a count of 16 bits start again from zero.
    let wrapped = list(&raw_zip(&entries, (70_000 % 65_536) as u16));
    assert_eq!(wrapped.at("many.zip").problem, None);
    // Then the count alone can't tell when the list breaks off.
    let mut broken = raw_zip(&entries, (70_000 % 65_536) as u16);
    let mut signatures = broken.windows(4).enumerate();
    let at = signatures
        .by_ref()
        .filter(|(_, four)| four == b"PK\x01\x02");
    let at = at.map(|(at, _)| at).nth(4_464).unwrap();
    broken[at] = b'?';
    assert_eq!(list(&broken).at("many.zip").problem, Some(Problem::Damaged));
    // Any other count is wrong, and every entry is still listed.
    let wrong = list(&raw_zip(&entries, 5));
    assert_eq!(wrong.at("many.zip").problem, Some(Problem::Damaged));
    // Zip64 has room for the real one.
    let whole = list(&zip64(&entries));
    assert_eq!(whole.at("many.zip").problem, None);
    for listing in [wrapped, wrong, whole] {
        let files = listing.entries.iter().filter(|e| e.path.ends_with("9.txt"));
        assert_eq!(files.count(), 7_000);
        assert_eq!(listing.at("69999.txt").sha256, Some(sha256(b"")));
    }
}

pub(crate) fn zip64(entries: &[Raw]) -> Vec<u8> {
    zip64_with(entries, b"")
}

/// `between` goes between the last two end records.
pub(crate) fn zip64_with(entries: &[Raw], between: &[u8]) -> Vec<u8> {
    let (mut out, directory) = raw_parts(entries);
    let position = out.len() as u64;
    out.extend(&directory);
    let record = out.len() as u64;
    out.extend(b"PK\x06\x06");
    out.extend(44u64.to_le_bytes());
    out.extend([45, 0, 45, 0]);
    out.extend([0; 8]);
    out.extend((entries.len() as u64).to_le_bytes());
    out.extend((entries.len() as u64).to_le_bytes());
    out.extend((directory.len() as u64).to_le_bytes());
    out.extend(position.to_le_bytes());
    out.extend(between);
    out.extend(b"PK\x06\x07\0\0\0\0");
    out.extend(record.to_le_bytes());
    out.extend(1u32.to_le_bytes());
    out.extend(b"PK\x05\x06\0\0\0\0");
    out.extend([0xff; 12]);
    out.extend([0; 2]);
    out
}

#[test]
fn sizes_and_a_position_from_the_zip64_field() {
    let mut big = raw(b"big.txt", b"not really big\n");
    big.sizes = Some(u32::MAX);
    big.position = Some(u32::MAX);
    big.extra = vec![1, 0, 24, 0];
    for value in [15u64, 15, 0] {
        big.extra.extend(value.to_le_bytes());
    }
    let listing = Bundle::new(&[("big.zip", &zip64(&[big.clone()]))]).list(limits());
    let entry = listing.at("big.txt");
    assert_eq!((entry.size, entry.stored), (Some(15), Some(15)));
    assert_eq!(entry.sha256, Some(sha256(b"not really big\n")));
    // Without the field, the sizes aren't known.
    big.extra.truncate(12);
    big.extra[2] = 8;
    let listing = Bundle::new(&[("big.zip", &zip64(&[big]))]).list(limits());
    assert_eq!(listing.at("big.zip").problem, Some(Problem::Damaged));
}

#[test]
fn a_zip_with_something_in_front_of_it_or_behind_it() {
    let zip = zip_of(&[("inside.txt", b"inside\n")]);
    let mut front = b"a program that unpacks itself".to_vec();
    front.extend(&zip);
    let behind = |more: &[u8]| [&zip, more].concat();
    // Never less than two bytes.
    let to_block = |block: usize| block + 2 - (zip.len() + 2) % block;
    let mut both = zip64(&[raw(b"inside.txt", b"inside\n")]);
    both.splice(0..0, *b"stub");
    let mut commented = zip.clone();
    let comment = b"PK\x05\x06 is how the end of a zip begins";
    let at = commented.len() - 2;
    commented[at] = u8::try_from(comment.len()).unwrap();
    commented.extend(comment);
    let damaged = Some(Problem::Damaged);
    for (zip, problem) in [
        (front, None),
        (both, None),
        (behind(&vec![0; to_block(128)]), None),
        (behind(&vec![0x1a; to_block(128)]), None),
        (behind(&vec![0; to_block(4096)]), None),
        // These don't fill any block.
        (behind(&vec![0; to_block(4096) - 1]), damaged),
        (behind(&vec![0; to_block(128) + 64]), damaged),
        (behind(&vec![b'x'; to_block(4096)]), damaged),
        (
            behind(&[&vec![0; to_block(4096) - 1][..], &[0x1a]].concat()),
            damaged,
        ),
        (commented, None),
        // A file doesn't fit in less than 30 bytes.
        (behind(b"\r\n"), None),
        (behind(&[b'x'; 29]), None),
        (behind(&[b'x'; 30]), damaged),
    ] {
        let listing = Bundle::new(&[("odd.zip", &zip)]).list(limits());
        assert_eq!(listing.at("inside.txt").sha256, Some(sha256(b"inside\n")));
        let length = zip.len();
        assert_eq!(listing.at("odd.zip").problem, problem, "{length}");
    }
}

#[test]
fn a_directory_that_claims_more_than_there_is() {
    let (out, directory) = raw_parts(&[raw(b"a.txt", b"a")]);
    let zip = |size: usize, position: usize| {
        let mut zip = [out.clone(), directory.clone()].concat();
        zip.extend(end(1, size, position));
        zip
    };
    let bundle = Bundle::new(&[
        ("size.zip", &zip(1 << 30, out.len())),
        ("position.zip", &zip(directory.len(), 1 << 30)),
        ("empty.zip", b""),
        ("page.zip", b"<html>not found</html>"),
    ]);
    let listing = bundle.list(limits());
    for name in ["size.zip", "position.zip", "empty.zip", "page.zip"] {
        let zip = listing.at(name);
        // The directory is still where it should be in the second one.
        if name != "position.zip" {
            assert_eq!(zip.problem, Some(Problem::Damaged), "{name}");
            assert_eq!(zip.opened, Some(Opened::KeptNotOpened), "{name}");
        }
        assert!(zip.sha256.is_some(), "{name}");
    }
    // The last part of a split zip says so.
    let mut split = zip(directory.len(), out.len());
    let disk = split.len() - 18;
    split[disk] = 3;
    let listing = Bundle::new(&[("split.zip", &split)]).list(limits());
    assert_eq!(
        listing.at("split.zip").problem,
        Some(Problem::UnknownFormat)
    );
}

#[test]
fn a_tar_name_that_never_ends() {
    let named = |size: u64, name: &[u8]| {
        let mut tar = tar_header(b'L', "././@LongLink", size);
        tar.extend(padded(name));
        tar.extend(tar_header(b'0', "short.txt", 2));
        tar.extend(padded(b"hi"));
        tar.extend([0; 1024]);
        tar
    };
    let long = vec![b'n'; 100_000];
    let bundle = Bundle::new(&[
        ("claims.tar", &named(2 << 30, b"")),
        ("claims.tar.gz", &gzip(&named(2 << 30, b""))),
        ("long.tar", &named(100_000, &long)),
        ("long.tar.gz", &gzip(&named(100_000, &long))),
    ]);
    let listing = bundle.list(limits());
    for name in ["claims.tar", "claims.tar.gz"] {
        assert_eq!(listing.at(name).problem, Some(Problem::Damaged), "{name}");
    }
    let short = listing.entries.iter().filter(|e| e.path == "short.txt");
    let short: Vec<_> = short.collect();
    assert_eq!(short.len(), 2);
    for entry in short {
        // The file is fine. Its name isn't the one it was given.
        assert_eq!(entry.sha256, Some(sha256(b"hi")));
        assert_eq!(entry.problem, Some(Problem::Damaged));
    }
}

#[test]
fn a_size_that_only_the_pax_record_has() {
    let mut tar = tar_header(b'x', "pax", 11 + 24);
    tar.extend(padded(b"11 size=20\n24 mtime=1562243696.123\n"));
    tar.extend(tar_header(b'0', "big.txt", 0));
    tar.extend(padded(b"twenty bytes of text"));
    tar.extend(tar_header(b'0', "next.txt", 4));
    tar.extend(padded(b"next"));
    tar.extend([0; 1024]);
    let listing = Bundle::new(&[("a.tar", &tar), ("b.tar.gz", &gzip(&tar))]).list(limits());
    let big: Vec<_> = listing
        .entries
        .iter()
        .filter(|e| e.path == "big.txt")
        .collect();
    assert_eq!(big.len(), 2);
    for entry in big {
        assert_eq!(entry.sha256, Some(sha256(b"twenty bytes of text")));
        assert_eq!(entry.modified.as_deref(), Some("2019-07-04T12:34:56Z"));
    }
    let next = listing.entries.iter().filter(|e| e.path == "next.txt");
    assert!(
        next.clone()
            .all(|entry| entry.sha256 == Some(sha256(b"next")))
    );
    assert_eq!(next.count(), 2);
}

#[test]
fn a_tar_without_its_end() {
    let whole = tar_of(&[("a.txt", b"a"), ("b.txt", b"b")]);
    let cut = whole[..whole.len() - 1024].to_vec();
    let listing = Bundle::new(&[("cut.tar", &cut), ("whole.tar", &whole)]).list(limits());
    // Both files are there, and nothing says there weren't more.
    assert_eq!(listing.at("cut.tar").problem, Some(Problem::Damaged));
    assert_eq!(listing.at("cut.tar").opened, Some(Opened::Opened));
    assert_eq!(listing.at("whole.tar").problem, None);
    let files = listing.entries.iter().filter(|e| e.path == "b.txt");
    assert_eq!(files.count(), 2);
}

/// Other people's code may panic, and that's caught. Ours may not.
fn watch_for_our_own_panics() -> &'static AtomicBool {
    static WATCH: Once = Once::new();
    static OURS: AtomicBool = AtomicBool::new(false);
    WATCH.call_once(|| {
        let before = panic::take_hook();
        panic::set_hook(Box::new(move |info| {
            let file = info.location().map_or("", |at| at.file());
            let ours = file.contains("solstone-core-bundles");
            if ours && !file.contains("tests") {
                OURS.store(true, Ordering::Relaxed);
            }
            if ours {
                before(info);
            }
        }));
    });
    &OURS
}

/// Lists a damaged file beside a whole one. Every file that was in it has to
/// be there with its contents, or the list has to say that something's wrong.
fn check_damaged(name: &str, damaged: &[u8], files: Option<&BTreeSet<String>>) {
    let ours = watch_for_our_own_panics();
    let mut limits = small();
    limits.top_bytes = 16 * MIB;
    limits.nested_bytes = 8 * MIB;
    let listing = Bundle::new(&[(name, damaged)]).list(limits);
    assert!(!ours.load(Ordering::Relaxed), "a panic of our own");
    let Some(files) = files else { return };
    let found: BTreeSet<_> = hashes(&listing);
    assert!(
        files.is_subset(&found) || listing.summary.problems > 0,
        "a file of {name} went missing without a word"
    );
}

fn hashes(listing: &crate::kit::Listing) -> BTreeSet<String> {
    let files = listing.entries.iter();
    let files = files.filter(|entry| entry.what == What::File && entry.format.is_none());
    files.filter_map(|entry| entry.sha256.clone()).collect()
}

fn files_in(name: &str, contents: &[u8]) -> BTreeSet<String> {
    let listing = Bundle::new(&[(name, contents)]).list(limits());
    assert_eq!(listing.summary.problems, 0, "{name}");
    hashes(&listing)
}

fn every_byte_and_length(name: &str) {
    let whole = read_fixture(name);
    let files = files_in(name, &whole);
    for at in 0..whole.len() {
        for mask in [0x01, 0xff] {
            let mut damaged = whole.clone();
            damaged[at] ^= mask;
            check_damaged(name, &damaged, Some(&files));
        }
        check_damaged(name, &whole[..at], Some(&files));
    }
}

#[test]
fn every_byte_and_length_of_a_zip() {
    every_byte_and_length("plain.zip");
}

#[test]
fn every_byte_and_length_of_a_tar_gz() {
    every_byte_and_length("gnu.tar.gz");
}

#[test]
fn every_byte_and_length_of_a_tar_bz2() {
    every_byte_and_length("gnu.tar.bz2");
}

#[test]
fn every_byte_and_length_of_a_tar_xz() {
    every_byte_and_length("gnu.tar.xz");
}

#[test]
fn every_byte_and_length_of_a_tar_zst() {
    every_byte_and_length("gnu.tar.zst");
}

#[test]
fn every_byte_of_a_tar() {
    let whole = read_fixture("gnu.tar");
    let files = files_in("gnu.tar", &whole);
    for (index, block) in whole.chunks(512).enumerate() {
        // Contents have no checksum in a tar, so a changed byte there is only
        // a different file.
        let header = block[257..262] == *b"ustar";
        for at in 0..512 {
            let mut damaged = whole.clone();
            damaged[index * 512 + at] ^= 0x01;
            check_damaged("gnu.tar", &damaged, header.then_some(&files));
        }
        let cut = &whole[..index * 512 + 100];
        check_damaged("gnu.tar", cut, Some(&files));
    }
}

/// Runs for `BUNDLES_DAMAGE_SECONDS`, or for a few hundred rounds.
#[test]
fn random_damage() {
    let seconds = std::env::var("BUNDLES_DAMAGE_SECONDS").ok();
    let until = seconds.map(|s| Instant::now() + Duration::from_secs(s.parse().unwrap()));
    let inner = zip_of(&[
        ("song.mp3", b"song"),
        ("more.tar", &read_fixture("pax.tar")),
    ]);
    let nested = gzip(&tar_of(&[
        ("inner.zip", &inner),
        ("beside.txt", b"beside\n"),
    ]));
    let mut whole: Vec<_> = [
        "gnu.tar",
        "gnu.tar.bz2",
        "gnu.tar.gz",
        "gnu.tar.xz",
        "gnu.tar.zst",
        "holes-gnu.tar",
        "holes-pax-1.0.tar",
        "infozip.zip",
        "joined.txt.xz",
        "locked-aes.zip",
        "methods.zip",
        "newer-methods.zip",
        "pax.tar",
    ]
    .map(|name| (name, read_fixture(name)))
    .to_vec();
    whole.push(("nested.tar.gz", nested));
    whole.push(("nested.zip", stored_zip_of(&[("inner.zip", &inner)])));
    let seed = std::env::var("BUNDLES_DAMAGE_SEED").ok();
    let dice = Dice::new(seed.map_or(0x5eed, |seed| seed.parse().unwrap()));
    let mut rounds = 0;
    while until.map_or(rounds < 600, |until| Instant::now() < until) {
        let (name, contents) = &whole[rounds % whole.len()];
        let mut damaged = contents.clone();
        for _ in 0..=dice.below(6) {
            let at = dice.below(damaged.len());
            let far = (at + 1 + dice.below(64)).min(damaged.len());
            match dice.below(6) {
                0 => damaged[at] = dice.below(256) as u8,
                1 => damaged[at..far].fill(0xff),
                2 => damaged[at..far].fill(0),
                3 => {
                    let to = dice.below(damaged.len() - (far - at) + 1);
                    damaged.copy_within(at..far, to);
                }
                4 => damaged.truncate(at.max(1)),
                _ => {
                    let repeated = damaged[at..far].to_vec();
                    damaged.splice(at..at, repeated);
                }
            }
        }
        check_damaged(name, &damaged, None);
        rounds += 1;
    }
    println!("{rounds} rounds");
}

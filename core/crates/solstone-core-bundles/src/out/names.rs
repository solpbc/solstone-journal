// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What everything is called where it comes out. All of it is settled before
//! the first byte, from the journal's own lists, and the same each time. So
//! doing a part of it again writes the same files again, and never others.

use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use unicode_normalization::UnicodeNormalization;

use crate::recover::safe;
use crate::saved::Key;

/// The longest name that most disks take, in bytes.
const LONGEST: usize = 255;
/// Some take less, because they keep names encrypted or in another alphabet.
const SHORT: usize = 100;
/// An ending that's longer than this isn't one.
const ENDING: usize = 16;

/// What a disk did when it was tried.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Takes {
    /// It has names that Windows doesn't know.
    pub(crate) any_name: bool,
    /// Both ways to write an é are one name there.
    pub(crate) one_accent: bool,
}

impl Takes {
    /// A name, so that two are the same when they're the same there.
    pub(crate) fn form(self, name: &OsStr) -> Vec<u8> {
        match self.one_accent {
            true => name.to_string_lossy().nfc().collect::<String>().into(),
            false => name.as_encoded_bytes().to_vec(),
        }
    }

    fn safe(self, part: &[u8]) -> OsString {
        safe(part, self.any_name)
    }
}

/// Where a path of a bundle goes, without the folder that it's in because of
/// how it was handed over: `files/`, or `again/<number>/`.
pub(crate) fn within(path: &[u8]) -> Option<&[u8]> {
    let inside = match path.strip_prefix(b"files/") {
        Some(inside) => inside,
        None => {
            let again = path.strip_prefix(b"again/")?;
            let slash = again.iter().position(|byte| *byte == b'/')?;
            &again[slash + 1..]
        }
    };
    (!inside.is_empty()).then_some(inside)
}

/// Something on the way to a path, or what's there.
#[derive(Clone, Copy)]
pub(crate) struct Node<'p> {
    /// The folder it's in. Empty at the top.
    around: &'p [u8],
    pub(crate) path: &'p [u8],
    name: &'p [u8],
}

/// From the top down. Two that were handed over with one name have another top.
pub(crate) fn nodes(path: &[u8]) -> impl Iterator<Item = Node<'_>> {
    let start = within(path).map_or(path.len(), |inside| path.len() - inside.len());
    let (mut from, mut around) = (start, 0);
    std::iter::from_fn(move || {
        if from >= path.len() {
            return None;
        }
        let end = path[from..].iter().position(|byte| *byte == b'/');
        let end = end.map_or(path.len(), |at| from + at);
        let node = Node {
            around: &path[..around],
            path: &path[..end],
            name: &path[from..end],
        };
        (from, around) = (end + 1, end);
        Some(node)
    })
}

pub(crate) struct Names {
    takes: Takes,
    /// Who has each name, by its folder.
    taken: HashMap<Key, Key>,
    /// The ones that aren't just called what they were.
    other: HashMap<Key, OsString>,
    /// The folder that the last one was in.
    last: Vec<u8>,
}

impl Names {
    pub(crate) fn new(takes: Takes) -> Self {
        Self {
            takes,
            taken: HashMap::new(),
            other: HashMap::new(),
            last: Vec::new(),
        }
    }

    pub(crate) fn takes(&self) -> Takes {
        self.takes
    }

    fn slot(&self, around: &[u8], name: &OsStr) -> Key {
        // No name has a zero in it.
        Key::of(&[around, b"\0", &self.takes.form(name)].concat())
    }

    fn is_free(&self, around: &[u8], name: &OsStr) -> bool {
        !self.taken.contains_key(&self.slot(around, name))
    }

    /// Settles this one's name, and those of the folders that it's in.
    pub(crate) fn add(&mut self, path: &[u8], is_folder: bool) {
        let end = path.iter().rposition(|byte| *byte == b'/').unwrap_or(0);
        let is_near = !self.last.is_empty() && self.last == path[..end];
        for node in nodes(path) {
            let is_itself = node.path.len() == path.len();
            if is_itself || !is_near {
                self.settle(node, is_folder || !is_itself);
            }
        }
        if !is_near {
            self.last = path[..end].to_vec();
        }
    }

    fn settle(&mut self, node: Node<'_>, is_folder: bool) {
        let (key, own) = (Key::of(node.path), self.takes.safe(node.name));
        let slot = self.slot(node.around, &own);
        if self.other.contains_key(&key) || self.taken.get(&slot) == Some(&key) {
            return;
        }
        if let std::collections::hash_map::Entry::Vacant(free) = self.taken.entry(slot) {
            free.insert(key);
            return;
        }
        let name = self.numbered(node.around, &own, is_folder);
        self.call(node, name);
    }

    /// The first number that gives a name nobody has.
    fn numbered(&self, around: &[u8], name: &OsStr, is_folder: bool) -> OsString {
        let mut names = (2..).map(|number| numbered(name, number, is_folder));
        let free = names.find(|name| self.is_free(around, name));
        free.unwrap_or_default()
    }

    /// From now on it's called this. Its old name stays taken, because
    /// something else may have it there.
    pub(crate) fn call(&mut self, node: Node<'_>, name: OsString) {
        let (key, slot) = (Key::of(node.path), self.slot(node.around, &name));
        self.taken.insert(slot, key);
        self.other.insert(key, name);
    }

    /// Another one for it, since something else there has its name.
    pub(crate) fn next(&self, node: Node<'_>, is_folder: bool) -> OsString {
        self.numbered(node.around, &self.takes.safe(node.name), is_folder)
    }

    /// One that most disks take, and then one that any disk takes. None when it
    /// has that already.
    pub(crate) fn plainer(&self, node: Node<'_>, is_folder: bool) -> Option<OsString> {
        let plain = safe(node.name, false);
        let mut own = cut(&plain, 0, is_folder, LONGEST);
        if self.name(node) == own || self.is_plain(node) {
            own = short(&plain, is_folder);
            // It may have a number too.
            if self.name(node).len() < own.len() + 16 {
                return None;
            }
        }
        match self.is_free(node.around, &own) {
            true => Some(own),
            false => Some(self.numbered(node.around, &own, is_folder)),
        }
    }

    /// It was given one like that, and then a number.
    fn is_plain(&self, node: Node<'_>) -> bool {
        let name = self.name(node);
        safe(name.as_encoded_bytes(), false) == name && name.len() <= LONGEST
    }

    pub(crate) fn name(&self, node: Node<'_>) -> OsString {
        let other = self.other.get(&Key::of(node.path)).cloned();
        other.unwrap_or_else(|| self.takes.safe(node.name))
    }

    /// Where it goes.
    pub(crate) fn place(&self, path: &[u8]) -> PathBuf {
        nodes(path).map(|node| self.name(node)).collect()
    }

    /// What it's called now, when that isn't what it was called.
    pub(crate) fn now(&self, path: &[u8]) -> Option<OsString> {
        let node = nodes(path).last()?;
        let name = self.name(node);
        (name.as_encoded_bytes() != node.name).then_some(name)
    }
}

/// `name (2).txt`. A folder has no ending.
pub(crate) fn numbered(name: &OsStr, number: u32, is_folder: bool) -> OsString {
    cut(name, number, is_folder, LONGEST)
}

/// The same, for a disk that doesn't take long ones.
pub(crate) fn short(name: &OsStr, is_folder: bool) -> OsString {
    cut(name, 0, is_folder, SHORT)
}

/// Not longer than that, with a number unless that's 0.
fn cut(name: &OsStr, number: u32, is_folder: bool, longest: usize) -> OsString {
    let name = name.as_encoded_bytes();
    let dot = name.iter().rposition(|byte| *byte == b'.');
    let dot = dot.filter(|dot| !is_folder && *dot > 0 && name.len() - dot <= ENDING);
    let (own, ending) = name.split_at(dot.unwrap_or(name.len()));
    let number = match number {
        0 => String::new(),
        number => format!(" ({number})"),
    };
    let most = longest - ending.len() - number.len();
    from_bytes([shorter(own, most), number.as_bytes(), ending].concat())
}

/// At most this many bytes, and no half letter at the end.
pub(crate) fn shorter(name: &[u8], most: usize) -> &[u8] {
    let mut end = name.len().min(most);
    while end < name.len() && end > 0 && name[end] & 0xc0 == 0x80 {
        end -= 1;
    }
    &name[..end]
}

pub(crate) fn from_bytes(name: Vec<u8>) -> OsString {
    #[cfg(unix)]
    return std::os::unix::ffi::OsStringExt::from_vec(name);
    #[cfg(not(unix))]
    String::from_utf8_lossy(&name).into_owned().into()
}

#[cfg(test)]
mod tests {
    use super::*;

    const ANY: Takes = Takes {
        any_name: true,
        one_accent: false,
    };

    fn places(names: &Names, paths: &[&str]) -> Vec<String> {
        let place = |path: &&str| names.place(path.as_bytes());
        let places = paths.iter().map(place);
        places
            .map(|place| place.to_str().unwrap().replace('\\', "/"))
            .collect()
    }

    fn named(takes: Takes, paths: &[&str]) -> Vec<String> {
        let mut names = Names::new(takes);
        // Whatever comes twice has the same place.
        for path in paths.iter().chain(paths) {
            names.add(path.as_bytes(), !path.contains('.'));
        }
        places(&names, paths)
    }

    #[test]
    fn what_was_handed_over_with_one_name() {
        let paths = [
            "files/photos/a.jpg",
            "files/a.b.jpg",
            "files/parts/again",
            "again/1/photos/a.jpg",
            "again/2/a.b.jpg",
            "again/3/photos",
            "files/photos (2)/x.y",
            "again/1/photos/b.jpg",
        ];
        let wanted = [
            "photos/a.jpg",
            "a.b.jpg",
            "parts/again",
            "photos (2)/a.jpg",
            "a.b (2).jpg",
            "photos (3)",
            "photos (2) (2)/x.y",
            "photos (2)/b.jpg",
        ];
        assert_eq!(named(ANY, &paths), wanted);
    }

    #[test]
    fn what_isnt_one_of_a_bundles() {
        for path in [
            "files", "files/", "again/1", "again/1/", "again/x", "list/1/a", "",
        ] {
            assert_eq!(within(path.as_bytes()), None, "{path}");
            assert_eq!(nodes(path.as_bytes()).count(), 0, "{path}");
        }
    }

    #[test]
    fn names_that_are_one_on_that_disk() {
        let windows = Takes {
            any_name: false,
            one_accent: true,
        };
        let paths = [
            "files/what?.txt",
            "files/what*.txt",
            "files/what_ (2).txt",
            "files/é/a.",
            "files/e\u{301}/a.",
            "files/é/con",
        ];
        let wanted = [
            "what_.txt",
            "what_ (2).txt",
            "what_ (2) (2).txt",
            "é/a._",
            "e\u{301} (2)/a._",
            "é/_con",
        ];
        assert_eq!(named(windows, &paths), wanted);
        // No disk has these on Windows.
        #[cfg(not(windows))]
        assert_eq!(named(ANY, &paths[..2]), ["what?.txt", "what*.txt"]);
    }

    /// The disk has the last word, and that's the same the next time.
    #[test]
    fn a_name_that_turns_out_to_be_taken() {
        let paths = ["files/A/x.jpg", "files/a/x.jpg", "files/a (2)/x.jpg"];
        let fill = |names: &mut Names| {
            for path in paths {
                names.add(path.as_bytes(), false);
            }
        };
        let mut names = Names::new(ANY);
        fill(&mut names);
        let node = nodes(paths[1].as_bytes()).next().unwrap();
        let next = names.next(node, true);
        assert_eq!(next, "a (3)");
        names.call(node, next.clone());
        let wanted = ["A/x.jpg", "a (3)/x.jpg", "a (2)/x.jpg"];
        assert_eq!(places(&names, &paths), wanted);
        assert_eq!(names.now(b"files/a"), Some(next.clone()));
        assert_eq!(names.now(paths[1].as_bytes()), None);

        let mut again = Names::new(ANY);
        fill(&mut again);
        again.call(node, next);
        fill(&mut again);
        assert_eq!(places(&again, &paths), wanted);
    }

    #[test]
    fn long_ones_and_short_ones() {
        let long = "é".repeat(200);
        let name = numbered(OsStr::new(&format!("{long}.jpeg")), 12, false);
        let name = name.to_str().unwrap();
        assert!(name.len() <= LONGEST && name.ends_with("é (12).jpeg"));
        for (name, wanted) in [
            (".bashrc", ".bashrc (2)"),
            ("a.", "a (2)."),
            ("a. very long story, and no ending", ""),
        ] {
            let wanted = match wanted {
                "" => format!("{name} (2)"),
                wanted => wanted.to_owned(),
            };
            assert_eq!(numbered(name.as_ref(), 2, false), OsStr::new(&wanted));
        }
        assert_eq!(numbered("v1.2".as_ref(), 2, true), "v1.2 (2)");

        let mut names = Names::new(ANY);
        let path = format!("files/{long}?.txt");
        names.add(path.as_bytes(), false);
        let node = nodes(path.as_bytes()).next().unwrap();
        let plain = names.plainer(node, false).unwrap();
        assert!(plain.len() <= LONGEST && plain.to_str().unwrap().ends_with("é.txt"));
        names.call(node, plain);
        let shorter = names.plainer(node, false).unwrap();
        assert!(shorter.len() <= SHORT && shorter.to_str().unwrap().ends_with("é.txt"));
        names.call(node, shorter.clone());
        assert_eq!(names.plainer(node, false), None);
        // Another one in that folder that's called the same when it's short.
        let path = format!("files/{long}!.txt");
        names.add(path.as_bytes(), false);
        let node = nodes(path.as_bytes()).next().unwrap();
        for wanted in [LONGEST, SHORT + 4] {
            let name = names.plainer(node, false).unwrap();
            assert!(name.len() <= wanted && name != shorter, "{name:?}");
            names.call(node, name);
        }
        assert_eq!(names.plainer(node, false), None);
    }
}

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Taking single files out of a bundle again.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::{self, Read, Seek, Write};
use std::path::PathBuf;
use std::sync::Arc;

use solstone_core_bundles::{Content, Entry, Rest, Room, What, WorkError, Workspace};
use tempfile::TempDir;

use crate::kit::{
    Bundle, fixture, gzip, read_fixture, sha256, stored_zip_of, tar_header, tar_of, zip_of,
};

struct Plenty;

impl Room for Plenty {
    fn spare(&self) -> io::Result<i64> {
        Ok(1 << 40)
    }
}

struct Little(i64);

impl Room for Little {
    fn spare(&self) -> io::Result<i64> {
        Ok(self.0)
    }
}

/// What's taken out, or why it isn't.
pub(crate) fn take(workspace: &Workspace<'_>, id: &str, file: u64) -> Result<Vec<u8>, String> {
    let mut to = tempfile::tempfile().unwrap();
    // Whatever was in there before is gone.
    to.write_all(&[b'x'; 100_000]).unwrap();
    let entry = workspace.take(id, file, &to);
    let entry = entry.map_err(|error| error.to_string())?;
    assert_eq!(entry.id, file);
    let mut contents = Vec::new();
    to.rewind().unwrap();
    to.read_to_end(&mut contents).unwrap();
    Ok(contents)
}

pub(crate) fn contents(workspace: &Workspace<'_>, id: &str) -> Vec<Entry> {
    let mut all = Vec::new();
    let see = &mut |content: &Content| all.push(content.entry.clone());
    workspace.each(id, see).unwrap();
    all
}

/// Every file that was read comes out as it was, and nothing else does.
pub(crate) fn assert_all(workspace: &Workspace<'_>, id: &str) -> usize {
    let all = contents(workspace, id);
    let mut taken = 0;
    for entry in &all {
        let got = take(workspace, id, entry.id);
        match (entry.what, &entry.sha256) {
            (What::File, Some(is)) => {
                let got = got.unwrap_or_else(|why| panic!("{}: {why}", entry.path));
                assert_eq!(sha256(&got), *is, "{}", entry.path);
                taken += 1;
            }
            (What::File, None) => assert_eq!(got, Err("not_readable".into()), "{}", entry.path),
            _ => assert_eq!(got, Err("no_such_file".into()), "{}", entry.path),
        }
    }
    let last = all.iter().map(|entry| entry.id).max().unwrap();
    assert_eq!(take(workspace, id, last + 1), Err("no_such_file".into()));
    taken
}

/// Two members have one name here, and a third looks like them.
pub(crate) fn deep() -> Vec<u8> {
    let kinds = read_fixture("kinds.zip");
    let same = tar_of(&[
        ("same.txt", b"the first"),
        ("same.txt", b"the other"),
        ("same.zip", &zip_of(&[("not it.txt", b"no")])),
        ("same.zip", &stored_zip_of(&[("kinds.zip", &kinds)])),
        ("same.txt/", b""),
    ]);
    let packed = gzip(&same);
    zip_of(&[
        ("in/deeper.tar.gz", &packed),
        ("in/plain.tar", &same),
        ("in/notes.txt.gz", &gzip(b"on its own")),
        ("empty.txt", b""),
    ])
}

#[test]
fn every_file_comes_out_as_it_was() {
    let mut folders = vec![Bundle::new(&[
        ("deep.zip", &deep()),
        ("folder/été/plain.txt", b"just lying there"),
    ])];
    let odd = [&tar_header(b'0', "odd\u{1}.txt", 3)[..], &[b'x'; 512]].concat();
    folders.push(Bundle::new(&[
        ("odd.tar", &odd),
        ("not a zip.zip", b"nothing like one"),
    ]));
    let fixtures = Bundle::new(&[]);
    for file in fs::read_dir(fixture("")).unwrap() {
        let file = file.unwrap();
        if file.file_type().unwrap().is_dir() {
            continue;
        }
        fs::copy(file.path(), fixtures.folder.path().join(file.file_name())).unwrap();
    }
    folders.push(fixtures);
    let mut taken = Vec::new();
    for bundle in &folders {
        let journal = tempfile::tempdir().unwrap();
        let workspace = Workspace::new(journal.path(), &Plenty, Arc::default());
        let source = [bundle.folder.path().to_path_buf()];
        let added = workspace.add(&source, None, false).unwrap();
        assert_eq!(added.rest, Rest::Listed);
        taken.push(assert_all(&workspace, &added.id));
    }
    // So that this can't pass by finding nothing.
    assert!(
        taken[0] > 40 && taken[1] >= 4 && taken[2] > 100,
        "{taken:?}"
    );
}

struct Desk {
    journal: TempDir,
    bundle: Bundle,
}

impl Desk {
    fn new(bundle: Bundle) -> (Self, String) {
        let journal = tempfile::tempdir().unwrap();
        let workspace = Workspace::new(journal.path(), &Plenty, Arc::default());
        let source = [bundle.folder.path().to_path_buf()];
        let id = workspace.add(&source, None, false).unwrap().id;
        (Self { journal, bundle }, id)
    }

    fn workspace(&self) -> Workspace<'_> {
        Workspace::new(self.journal.path(), &Plenty, Arc::default())
    }

    fn at(&self, path: &str) -> PathBuf {
        self.bundle.folder.path().join(path)
    }
}

#[test]
fn a_source_that_isnt_the_same_any_more() {
    let (desk, id) = Desk::new(Bundle::new(&[
        ("deep.zip", &deep()),
        ("one.txt", b"one"),
        ("two.txt", b"two"),
    ]));
    let workspace = desk.workspace();
    let all = contents(&workspace, &id);
    let of = |path: &str| all.iter().find(|entry| entry.path == path).unwrap().id;
    // As long as before, and not the same.
    fs::write(desk.at("one.txt"), "eno").unwrap();
    assert_eq!(
        take(&workspace, &id, of("one.txt")),
        Err("file_changed".into())
    );
    fs::write(desk.at("one.txt"), "one and more").unwrap();
    assert_eq!(
        take(&workspace, &id, of("one.txt")),
        Err("file_changed".into())
    );
    fs::remove_file(desk.at("one.txt")).unwrap();
    assert_eq!(
        take(&workspace, &id, of("one.txt")),
        Err("file_changed".into())
    );
    assert_eq!(take(&workspace, &id, of("two.txt")), Ok(b"two".to_vec()));
    // Wherever a byte changes, what comes out is right or nothing does.
    let whole = fs::read(desk.at("deep.zip")).unwrap();
    let photo = &all[all.iter().position(|e| e.path == "photo.jpg").unwrap()];
    let beside = all
        .iter()
        .filter(|e| e.parent == photo.parent && e.sha256.is_some());
    let (first, last) = (of("notes.txt"), beside.map(|e| e.id).max().unwrap());
    let mut refused = 0;
    for at in (0..whole.len()).step_by(whole.len() / 60) {
        let mut broken = whole.clone();
        broken[at] ^= 0x55;
        fs::write(desk.at("deep.zip"), &broken).unwrap();
        for (file, is) in [(first, sha256(b"on its own")), (last, sha_of(&all, last))] {
            match take(&workspace, &id, file) {
                Ok(got) => assert_eq!(sha256(&got), is),
                Err(why) => {
                    assert_eq!(why, "file_changed");
                    refused += 1;
                }
            }
        }
    }
    assert!(refused > 0);
    // The whole source, or only what it was on.
    let folder = desk.bundle.folder.path();
    fs::rename(folder, folder.with_extension("away")).unwrap();
    assert_eq!(
        take(&workspace, &id, of("two.txt")),
        Err("source_gone".into())
    );
    fs::rename(folder.with_extension("away"), folder).unwrap();
    assert_eq!(take(&workspace, &id, of("two.txt")), Ok(b"two".to_vec()));
}

fn sha_of(all: &[Entry], id: u64) -> String {
    let entry = all.iter().find(|entry| entry.id == id).unwrap();
    entry.sha256.clone().unwrap()
}

/// Many at once are found in one go through the list.
#[test]
fn looking_for_many() {
    let (desk, id) = Desk::new(Bundle::new(&[("deep.zip", &deep()), ("a.txt", b"a")]));
    let workspace = desk.workspace();
    let all = contents(&workspace, &id);
    let ids: HashSet<u64> = all.iter().map(|entry| entry.id).chain([9_999]).collect();
    let found = workspace.seek(&id, &ids).unwrap();
    let files = |entry: &&Entry| entry.what == What::File && entry.sha256.is_some();
    assert_eq!(found.len(), all.iter().filter(files).count());
    let alone = all.iter().find(|entry| entry.path == "a.txt").unwrap();
    let place = fs::canonicalize(desk.at("a.txt")).unwrap();
    assert_eq!(found[&alone.id].in_place(), Some(&*place));
    assert!(found[&alone.id].around().is_empty());
    let deepest = all.iter().find(|entry| entry.path == "photo.jpg").unwrap();
    let deepest = &found[&deepest.id];
    assert_eq!(deepest.in_place(), None);
    let around = ["deep.zip", "in/deeper.tar.gz", "same.zip", "kinds.zip"];
    assert_eq!(deepest.around(), around);
    // Two with one name in one container, and one that's in another. A file
    // can be asked for more than once before it's right.
    let mut got = HashMap::new();
    let mut opened = 0;
    let backwards = {
        let mut all: Vec<_> = found.iter().collect();
        all.sort_by_key(|(id, _)| std::cmp::Reverse(**id));
        all.into_iter()
            .map(|(_, sought)| sought.clone())
            .collect::<Vec<_>>()
    };
    let open = &mut |_: &Entry| {
        opened += 1;
        tempfile::tempfile()
    };
    let taken = &mut |entry: &Entry, file: Result<fs::File, WorkError>| {
        let mut contents = Vec::new();
        let mut file = file.unwrap();
        file.rewind().unwrap();
        file.read_to_end(&mut contents).unwrap();
        assert_eq!(Some(sha256(&contents)), entry.sha256, "{}", entry.path);
        assert!(got.insert(entry.id, contents.len()).is_none());
    };
    let files = found.len();
    workspace.take_all(&id, backwards, open, taken).unwrap();
    assert_eq!(got.len(), files);
    assert!(
        (files..files + 10).contains(&opened),
        "{opened} for {files}"
    );
}

/// What can't be had doesn't hold up the others.
#[test]
fn some_of_many_are_gone() {
    let (desk, id) = Desk::new(Bundle::new(&[
        ("a.txt", b"a"),
        ("b.txt", b"b"),
        ("deep.zip", &deep()),
    ]));
    let workspace = desk.workspace();
    let all = contents(&workspace, &id);
    let ids = all.iter().map(|entry| entry.id).collect();
    let found = workspace.seek(&id, &ids).unwrap();
    fs::write(desk.at("a.txt"), "c").unwrap();
    let whole = fs::read(desk.at("deep.zip")).unwrap();
    let mut broken = whole.clone();
    broken[whole.len() / 4] ^= 1;
    fs::write(desk.at("deep.zip"), broken).unwrap();
    let (mut right, mut wrong) = (Vec::new(), Vec::new());
    let files = found.len();
    let taken = &mut |entry: &Entry, file: Result<fs::File, WorkError>| match file {
        Ok(_) => right.push(entry.path.clone()),
        Err(why) => {
            assert_eq!(why.to_string(), "file_changed");
            wrong.push(entry.path.clone());
        }
    };
    let open = &mut |_: &Entry| tempfile::tempfile();
    workspace
        .take_all(&id, found.into_values(), open, taken)
        .unwrap();
    assert_eq!(right.len() + wrong.len(), files);
    assert!(
        right.contains(&"b.txt".to_owned()) && right.len() > 20,
        "{right:?}"
    );
    assert!(wrong.contains(&"a.txt".to_owned()) && wrong.contains(&"deep.zip".to_owned()));
}

#[test]
fn what_cant_be_asked() {
    let (desk, id) = Desk::new(Bundle::new(&[("a.txt", b"a")]));
    let workspace = desk.workspace();
    let ask = |id: &str| take(&workspace, id, 0).unwrap_err();
    assert_eq!(ask("0000000000000000"), "no_such_bundle");
    assert_eq!(ask("../../etc"), "no_such_bundle");
    let job = desk
        .journal
        .path()
        .join("bundles/.workspace")
        .join(&id)
        .join("job.json");
    let listed = fs::read_to_string(&job).unwrap();
    let paused = listed.replace(
        r#""rest":{"state":"listed"}"#,
        r#""rest":{"state":"paused","reason":"stopped"}"#,
    );
    assert_ne!(listed, paused);
    fs::write(&job, paused).unwrap();
    assert_eq!(ask(&id), "not_listed");
    fs::write(&job, listed).unwrap();
    // The journal's own space comes first.
    let little = |spare: i64| {
        let room = Little(spare);
        let workspace = Workspace::new(desk.journal.path(), &room, Arc::default());
        let to = tempfile::tempfile().unwrap();
        workspace.take(&id, 0, &to).map(|entry| entry.path)
    };
    let error = little(1 << 30).unwrap_err();
    assert!(matches!(error, WorkError::NoRoom(needs) if needs == (1 << 30) + 1));
    assert_eq!(little((1 << 30) + 1).unwrap(), "a.txt");
}

/// In place of a file that was listed, there's a link to somewhere else now.
#[cfg(unix)]
#[test]
fn a_link_isnt_followed() {
    let (desk, id) = Desk::new(Bundle::new(&[("a.txt", b"a")]));
    let elsewhere = desk.journal.path().join("a.txt");
    fs::write(&elsewhere, "a").unwrap();
    fs::remove_file(desk.at("a.txt")).unwrap();
    std::os::unix::fs::symlink(&elsewhere, desk.at("a.txt")).unwrap();
    assert_eq!(take(&desk.workspace(), &id, 0), Err("file_changed".into()));
}

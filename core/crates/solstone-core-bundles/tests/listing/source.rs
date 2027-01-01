// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::cell::Cell;
use std::sync::Arc;

#[cfg(unix)]
use solstone_core_bundles::What;
use solstone_core_bundles::{ListError, Opened, Options, Problem, Source, list};

use crate::kit::{Bundle, Kept, Run, limits, list_files, list_with, sha256, tar_of, zip_of};

#[test]
fn a_folder_with_folders() {
    let folder = tempfile::tempdir().unwrap();
    let root = folder.path();
    std::fs::create_dir_all(root.join("b/deep")).unwrap();
    std::fs::create_dir(root.join("empty")).unwrap();
    for (path, contents) in [
        ("a.txt", "a"),
        ("b/deep/photo.JPG", "photo"),
        ("b.txt", "b"),
        ("b/z.txt", "z"),
    ] {
        std::fs::write(root.join(path), contents).unwrap();
    }
    let listing = list_with(&Source::Folder(root.to_path_buf()), limits());
    // A folder's own line, then what's in it, sorted by name.
    let paths = [
        "a.txt",
        "b",
        "b/deep",
        "b/deep/photo.JPG",
        "b/z.txt",
        "b.txt",
        "empty",
    ];
    assert_eq!(listing.paths(), paths);
    let photo = listing.at("b/deep/photo.JPG");
    assert_eq!(photo.kind, solstone_core_bundles::Kind::Photo);
    assert_eq!(
        (photo.size, photo.sha256.clone()),
        (Some(5), Some(sha256(b"photo")))
    );
    let modified = std::fs::metadata(root.join("a.txt")).unwrap().modified();
    let modified = jiff::Timestamp::try_from(modified.unwrap()).unwrap();
    assert_eq!(listing.at("a.txt").modified, Some(modified.to_string()));
    assert_eq!(listing.summary.files, 4);
}

#[test]
fn files_that_arrived_together_keep_their_order() {
    let bundle = Bundle::new(&[("2.txt", b"two"), ("1.txt", b"one")]);
    let file = |name: &str| bundle.folder.path().join(name);
    let listing = list_files(&[file("2.txt"), file("1.txt"), file("not-there.txt")]);
    assert_eq!(listing.paths(), ["2.txt", "1.txt", "not-there.txt"]);
    assert_eq!(
        listing.at("not-there.txt").problem,
        Some(Problem::CouldNotRead)
    );
}

#[test]
fn a_source_that_isnt_there() {
    let folder = tempfile::tempdir().unwrap();
    let source = Source::Folder(folder.path().join("never"));
    let gone = Run::default().go(&source, &mut Kept::default());
    assert!(matches!(gone, Err(ListError::SourceGone)));
}

#[test]
fn a_drive_thats_pulled_out_and_put_back() {
    let bundle = Bundle::new(&[("1.txt", b"1"), ("2.txt", b"2"), ("3.txt", b"3")]);
    let source = bundle.source();
    let whole = list_with(&source, limits());
    let (second, away) = (
        bundle.folder.path().join("2.txt"),
        tempfile::tempdir().unwrap(),
    );
    let elsewhere = away.path().join("2.txt");
    let mut kept = Kept::default();
    let (from, to) = (second.clone(), elsewhere.clone());
    let pull = move || std::fs::rename(&from, &to).unwrap();
    kept.meanwhile = Some(("1.txt", Box::new(pull)));
    let there = Cell::new(false);
    let still_there = || there.get();
    let gone = Run {
        still_there: &still_there,
        ..Run::default()
    };
    let gone = gone.go(&source, &mut kept);
    assert!(matches!(gone, Err(ListError::SourceGone)));
    // It isn't put down as a file that couldn't be read.
    assert_eq!(kept.entries.len(), 1);

    std::fs::rename(&elsewhere, &second).unwrap();
    there.set(true);
    kept.meanwhile = None;
    let back = Run {
        still_there: &still_there,
        resume: kept.resume(&limits()),
        ..Run::default()
    };
    let summary = back.go(&source, &mut kept).unwrap();
    assert_eq!((kept.entries, summary), (whole.entries, whole.summary));

    // When only the file is gone, only the file has a problem.
    let mut kept = Kept::default();
    let (from, to) = (second.clone(), elsewhere.clone());
    let remove = move || std::fs::rename(&from, &to).unwrap();
    kept.meanwhile = Some(("1.txt", Box::new(remove)));
    let summary = Run::default().go(&source, &mut kept).unwrap();
    assert_eq!(summary.problems, 1);
    assert_eq!(kept.entries[1].problem, Some(Problem::CouldNotRead));
}

#[test]
fn a_drive_that_goes_right_at_the_end() {
    let bundle = Bundle::new(&[("1.txt", b"1")]);
    let whole = list_with(&bundle.source(), limits());
    let mut kept = Kept::default();
    let away = Run {
        still_there: &|| false,
        ..Run::default()
    };
    let gone = away.go(&bundle.source(), &mut kept);
    assert!(matches!(gone, Err(ListError::SourceGone)));
    assert_eq!(kept.entries, whole.entries);
    let back = Run {
        resume: kept.resume(&limits()),
        ..Run::default()
    };
    let summary = back.go(&bundle.source(), &mut kept).unwrap();
    assert_eq!((kept.entries, summary), (whole.entries, whole.summary));
}

/// What a drive was mounted over can stay behind, empty. By the end, the drive
/// can be back.
#[test]
fn a_drive_thats_only_away_when_its_turn_comes() {
    let bundle = Bundle::new(&[("1.txt", b"1"), ("2/a.txt", b"a"), ("3.txt", b"3")]);
    let drive = bundle.folder.path().join("2");
    let whole = list_with(&bundle.source(), limits());
    let away = drive.join("a.txt");
    let mut kept = Kept::default();
    let pull = move || std::fs::remove_file(&away).unwrap();
    kept.meanwhile = Some(("1.txt", Box::new(pull)));
    // Only the first time it's asked.
    let there = Cell::new(false);
    let still_there = || there.replace(true);
    let gone = Run {
        still_there: &still_there,
        ..Run::default()
    };
    let gone = gone.go(&bundle.source(), &mut kept);
    assert!(matches!(gone, Err(ListError::SourceGone)));
    assert_eq!(kept.entries.len(), 1);

    std::fs::write(drive.join("a.txt"), "a").unwrap();
    kept.meanwhile = None;
    let back = Run {
        still_there: &still_there,
        resume: kept.resume(&limits()),
        ..Run::default()
    };
    let summary = back.go(&bundle.source(), &mut kept).unwrap();
    let paths: Vec<_> = kept.entries.iter().map(|entry| &entry.path).collect();
    let all: Vec<_> = whole.entries.iter().map(|entry| &entry.path).collect();
    assert_eq!((paths, summary), (all, whole.summary));
}

/// Files given one by one leave no empty folder behind to tell by.
#[test]
fn given_files_whose_drive_isnt_back_yet() {
    let bundle = Bundle::new(&[("1.txt", b"1"), ("2.txt", b"2")]);
    let file = |name: &str| bundle.folder.path().join(name);
    let source = Source::Files(vec![file("1.txt"), file("2.txt")]);
    let mut kept = Kept {
        stop_after: Some(2),
        ..Kept::default()
    };
    let stopped = Run::default().go(&source, &mut kept);
    assert!(matches!(stopped, Err(ListError::Stopped)));
    kept.stop = Arc::default();
    std::fs::remove_file(file("1.txt")).unwrap();
    for (there, gone) in [(false, true), (true, false)] {
        let again = Run {
            still_there: &|| there,
            resume: kept.resume(&limits()),
            ..Run::default()
        };
        let done = again.go(&source, &mut kept).unwrap_err();
        assert_eq!(matches!(done, ListError::SourceGone), gone);
        assert_eq!(matches!(done, ListError::SourceChanged), there);
    }
}

/// The copies still hold what was there before, so they have to be opened.
#[test]
fn a_container_that_changes_doesnt_stand_in_for_its_copies() {
    let inner = zip_of(&[("inner.txt", b"inner")]);
    let tar = tar_of(&[("1.txt", b"1"), ("inner.zip", &inner), ("2.txt", b"2")]);
    let files: [(&str, &[u8]); 3] = [("m.tar", &tar), ("n.tar", &tar), ("o.zip", &inner)];
    let bundle = Bundle::new(&files);
    let file = bundle.folder.path().join("m.tar");
    // What takes its place is as long, so only the date tells. A clock can
    // stand still for longer than this takes.
    let earlier = std::time::SystemTime::now() - std::time::Duration::from_secs(60);
    let was = std::fs::File::options().write(true).open(&file).unwrap();
    was.set_modified(earlier).unwrap();
    drop(was);
    let mut kept = Kept::default();
    let other = tar_of(&[("1.txt", b"1"), ("inner.zip", &inner), ("3.txt", b"3")]);
    kept.meanwhile = Some((
        "inner.txt",
        Box::new(move || std::fs::write(&file, &other).unwrap()),
    ));
    Run::default().go(&bundle.source(), &mut kept).unwrap();
    let at = |path: &str| {
        kept.entries
            .iter()
            .find(|entry| entry.path == path)
            .unwrap()
    };
    assert_eq!(at("m.tar").problem, Some(Problem::Changed));
    assert_eq!(
        (at("n.tar").opened, at("n.tar").same_as),
        (Some(Opened::Opened), None)
    );
    let two = Some(sha256(b"2"));
    assert!(kept.entries.iter().any(|entry| entry.sha256 == two));
    let inside = at("n.tar").id;
    let copy = kept
        .entries
        .iter()
        .find(|e| e.parent == Some(inside) && e.path == "inner.zip");
    assert_eq!(copy.unwrap().same_as, None);
    assert_eq!(at("o.zip").same_as, Some(copy.unwrap().id));
    // A caller that comes back later has to see it the same way.
    let whole = kept.entries.clone();
    kept.meanwhile = None;
    for (checkpoint, safe) in std::mem::take(&mut kept.checkpoints) {
        let changed = whole.iter().position(|entry| entry.path == "m.tar");
        if safe <= changed.unwrap() + 1 {
            // It would come back to that file, which isn't the same any more.
            continue;
        }
        let mut kept = Kept {
            entries: whole[..safe].to_vec(),
            checkpoint: Some(checkpoint),
            safe,
            ..Kept::default()
        };
        let again = Run {
            resume: kept.resume(&limits()),
            ..Run::default()
        };
        again.go(&bundle.source(), &mut kept).unwrap();
        assert_eq!(kept.entries, whole);
    }
}

#[test]
fn a_container_that_changes_while_its_open() {
    let tar = tar_of(&[("1.txt", b"1"), ("2.txt", b"2")]);
    let bundle = Bundle::new(&[("m.tar", &tar)]);
    let file = bundle.folder.path().join("m.tar");
    let mut kept = Kept::default();
    let grow = move || {
        use std::io::Write as _;
        let mut file = std::fs::OpenOptions::new()
            .append(true)
            .open(&file)
            .unwrap();
        file.write_all(b"more").unwrap();
    };
    kept.meanwhile = Some(("1.txt", Box::new(grow)));
    Run::default().go(&bundle.source(), &mut kept).unwrap();
    let paths: Vec<_> = kept.entries.iter().map(|e| e.path.as_str()).collect();
    assert_eq!(paths[..3], ["1.txt", "2.txt", "m.tar"]);
    assert_eq!(kept.entries[2].problem, Some(Problem::Changed));
    assert_eq!(kept.entries[2].opened, Some(Opened::Opened));
}

#[test]
fn scratch_and_skipped_folders_are_left_out() {
    let bundle = Bundle::new(&[("a.txt", b"a")]);
    let root = bundle.folder.path();
    for name in ["scratch", "own", "other"] {
        std::fs::create_dir(root.join(name)).unwrap();
        std::fs::write(root.join(name).join("inside.txt"), name).unwrap();
    }
    let mut kept = Kept::default();
    let options = Options {
        limits: limits(),
        scratch: root.join("scratch"),
        skip: vec![root.join("own")],
        stop: Arc::default(),
        still_there: &|| true,
        resume: None,
        password: None,
    };
    list(&bundle.source(), options, &mut kept).unwrap();
    let inside = kept
        .entries
        .iter()
        .filter(|e| e.path.ends_with("inside.txt"));
    let inside: Vec<_> = inside.map(|entry| entry.path.as_str()).collect();
    assert_eq!(inside, ["other/inside.txt"]);
}

#[cfg(unix)]
#[test]
fn links_arent_followed() {
    use std::os::unix::fs::symlink;
    let elsewhere = Bundle::new(&[("private.txt", b"private")]);
    let bundle = Bundle::new(&[("real.txt", b"real")]);
    let root = bundle.folder.path();
    symlink(elsewhere.folder.path(), root.join("out")).unwrap();
    symlink(root, root.join("loop")).unwrap();
    symlink("real.txt", root.join("short")).unwrap();
    symlink("nowhere", root.join("broken")).unwrap();
    let listing = bundle.list(limits());
    for name in ["out", "loop", "short", "broken"] {
        let link = listing.at(name);
        assert_eq!((link.what, link.problem), (What::Link, None), "{name}");
        assert_eq!((&link.sha256, link.size), (&None, None), "{name}");
    }
    assert_eq!(listing.at("short").link.as_deref(), Some("real.txt"));
    assert!(!listing.paths().iter().any(|path| path.contains("private")));
}

#[cfg(target_os = "linux")]
#[test]
fn a_pipe_isnt_opened() {
    use rustix::fs::{CWD, FileType, Mode, mknodat};
    let bundle = Bundle::new(&[]);
    let pipe = bundle.folder.path().join("a-pipe.zip");
    mknodat(CWD, &pipe, FileType::Fifo, Mode::RUSR | Mode::WUSR, 0).unwrap();
    // Opening it would wait for ever.
    let listing = bundle.list(limits());
    let pipe = listing.at("a-pipe.zip");
    assert_eq!((pipe.what, pipe.opened), (What::Special, None));
}

#[cfg(unix)]
#[test]
fn what_cant_be_read_is_counted() {
    use std::fs::{Permissions, set_permissions};
    use std::os::unix::fs::PermissionsExt;
    let bundle = Bundle::new(&[("secret.txt", b"secret")]);
    let root = bundle.folder.path();
    std::fs::create_dir(root.join("closed")).unwrap();
    std::fs::write(root.join("closed/inside.txt"), "inside").unwrap();
    let shut = |mode| {
        for name in ["secret.txt", "closed"] {
            set_permissions(root.join(name), Permissions::from_mode(mode)).unwrap();
        }
    };
    shut(0o000);
    let readable = std::fs::read(root.join("secret.txt")).is_ok();
    let listing = bundle.list(limits());
    shut(0o700);
    if readable {
        // Nothing is closed to an administrator.
        return;
    }
    for name in ["secret.txt", "closed"] {
        assert_eq!(
            listing.at(name).problem,
            Some(Problem::CouldNotRead),
            "{name}"
        );
    }
    assert_eq!(listing.summary.problems, 2);
}

#[cfg(target_os = "linux")]
#[test]
fn a_name_that_isnt_text() {
    use std::os::unix::ffi::OsStrExt;
    let bundle = Bundle::new(&[]);
    let name = std::ffi::OsStr::from_bytes(b"caf\xe9.jpg");
    std::fs::write(bundle.folder.path().join(name), "x").unwrap();
    let listing = bundle.list(limits());
    let photo = listing.at("caf\u{fffd}.jpg");
    assert_eq!(photo.raw_path.as_deref(), Some("636166e92e6a7067"));
    assert_eq!(photo.sha256, Some(sha256(b"x")));
}

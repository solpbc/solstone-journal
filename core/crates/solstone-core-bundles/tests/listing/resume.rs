// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::path::Path;

use solstone_core_bundles::{Limits, ListError, Source, Summary};

use crate::kit::{
    Bundle, Dice, Kept, Listing, MIB, Run, assert_sibling, gzip, limits, list_with, read_fixture,
    stored_zip_of, tar_header, tar_of, zip_of,
};

/// Folders, every kind of container, and some that are bad or cut.
fn mixed() -> (Bundle, Limits) {
    let inner = zip_of(&[("song.mp3", b"song"), ("notes.txt", b"notes")]);
    let nested = tar_of(&[
        ("inner.zip", &inner),
        ("beside.txt", b"beside"),
        ("again.zip", &inner),
    ]);
    let bomb = zip_of(&[("zeros", &vec![0; 2 << 20]), ("lost.txt", b"lost")]);
    let dice = Dice::new(9);
    let noise: Vec<u8> = (0..50_000).map(|_| dice.below(256) as u8).collect();
    let zeros = vec![0; 3 << 20];
    let (small, big) = (("small.txt", b"small".as_slice()), ("big", &zeros[..]));
    let spent = zip_of(&[small, big, ("lost.txt", b"lost")]);
    let parts = (*b"123").map(|digit| zip_of(&[("part", &vec![digit; 400 << 10])]));
    let parts = [
        ("1.zip", &parts[0][..]),
        ("2.zip", &parts[1]),
        ("3.zip", &parts[2]),
    ];
    // Its last member's contents stop half way.
    let mut broken = gzip(&tar_of(&[small, ("noise", &noise)]));
    broken.truncate(broken.len() / 2);
    let mut wiped = tar_of(&[("empty", b""), small, ("more.txt", b"more")]);
    wiped[..512].fill(0);
    let mut cut_short = read_fixture("gnu.tar.gz");
    cut_short.truncate(300);
    let bundle = Bundle::new(&[
        ("a-nested.tar", &nested),
        ("b-nested.tar.gz", &gzip(&nested)),
        ("c-nested.zip", &stored_zip_of(&[("nested.tar", &nested)])),
        ("d-one.txt.gz", &gzip(b"one")),
        ("e-bomb.zip", &bomb),
        (
            "f-around.zip",
            &zip_of(&[("bomb.zip", &bomb), ("after.txt", b"after")]),
        ),
        ("g-cut.tar.gz", &cut_short),
        ("h-locked.zip", &read_fixture("locked.zip")),
        ("i-copy.zip", &inner),
        ("j-plain.tar.xz", &read_fixture("gnu.tar.xz")),
        // These end early, right after a member that's listed.
        ("k-spent.zip", &spent),
        ("l-spent.tar", &tar_of(&[big, ("lost.txt", b"lost")])),
        ("m-spent.tar.gz", &gzip(&tar_of(&[small, big, small]))),
        // Each of these fits, and the three together don't.
        (
            "m-spent-inside.tar",
            &tar_of(&[parts[0], parts[1], parts[2], small]),
        ),
        ("n-short.tar.gz", &gzip(&nested[..nested.len() - 1536])),
        ("o-broken.tar.gz", &broken),
        ("p-wiped.tar.gz", &gzip(&wiped)),
        ("q-after.zip", &zip_of(&[small, ("again.zip", &inner)])),
    ]);
    let folder = bundle.folder.path().join("folder/deeper");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("plain.txt"), "plain").unwrap();
    std::fs::write(folder.join("copy.tar"), &nested).unwrap();
    let mut limits = limits();
    limits.ratio = 1;
    limits.top_bytes = MIB;
    limits.nested_bytes = MIB / 2;
    (bundle, limits)
}

fn go(source: &Source, limits: &Limits, kept: &mut Kept) -> Result<Summary, ListError> {
    let resume = kept.resume(limits);
    let run = Run {
        limits: limits.clone(),
        resume,
        ..Run::default()
    };
    run.go(source, kept)
}

/// Stops at every entry and every checkpoint there is, and carries on. Then
/// carries on from every checkpoint again, as after a crash: whatever came
/// next was lost, wherever the listing had got to.
fn stop_anywhere(source: &Source, limits: &Limits) -> Listing {
    let whole = list_with(source, limits.clone());
    let mut kept = Kept::default();
    go(source, limits, &mut kept).unwrap();
    for (checkpoint, safe) in kept.checkpoints {
        let mut kept = Kept {
            entries: whole.entries[..safe].to_vec(),
            checkpoint: Some(checkpoint),
            safe,
            ..Kept::default()
        };
        let summary = go(source, limits, &mut kept).unwrap();
        assert_eq!(kept.entries, whole.entries, "after {safe} entries");
        assert_eq!(summary, whole.summary, "after {safe} entries");
    }
    let mut calls = 0;
    for stop_after in 1.. {
        let mut kept = Kept {
            stop_after: Some(stop_after),
            ..Kept::default()
        };
        match go(source, limits, &mut kept) {
            Err(ListError::Stopped) => {}
            Ok(_) => break,
            Err(error) => panic!("{error}"),
        }
        kept.stop = std::sync::Arc::default();
        kept.stop_after = None;
        let summary = go(source, limits, &mut kept).unwrap();
        assert_eq!(kept.entries, whole.entries, "stopped after {stop_after}");
        assert_eq!(summary, whole.summary, "stopped after {stop_after}");
        calls = stop_after;
    }
    assert!(calls as u64 > whole.summary.entries);
    whole
}

#[test]
fn stopping_anywhere_changes_nothing() {
    let (bundle, limits) = mixed();
    let whole = stop_anywhere(&bundle.source(), &limits);
    assert!(whole.summary.problems >= 6);
}

/// Going back over what's done mustn't use up what the bundle has left.
#[test]
fn stopping_with_little_left() {
    let part = |digit| vec![digit; 1 << 20];
    let parts = [part(b'1'), part(b'2'), part(b'3')];
    let tar = tar_of(&[("1", &parts[0]), ("2", &parts[1]), ("3", &parts[2])]);
    let bundle = Bundle::new(&[("a.tar.gz", &gzip(&tar))]);
    let mut limits = limits();
    (limits.ratio, limits.bundle_bytes) = (0, 4 * MIB);
    let whole = stop_anywhere(&bundle.source(), &limits);
    assert_eq!(whole.summary.problems, 0);
}

/// Things given together keep the order they were given in, folders too.
#[test]
fn stopping_among_files_and_folders_given_together() {
    let bundle = Bundle::new(&[
        ("a.tar", &tar_of(&[("1.txt", b"1"), ("2.txt", b"2")])),
        ("b.txt", b"b"),
    ]);
    let folder = bundle.folder.path().join("folder");
    std::fs::create_dir_all(folder.join("deeper")).unwrap();
    std::fs::write(folder.join("deeper/c.txt"), "c").unwrap();
    std::fs::write(folder.join("d.txt"), "d").unwrap();
    let given = ["b.txt", "folder", "a.tar"].map(|name| bundle.folder.path().join(name));
    let whole = stop_anywhere(&Source::Files(given.to_vec()), &limits());
    assert_eq!(
        whole.paths(),
        [
            "b.txt",
            "folder",
            "folder/d.txt",
            "folder/deeper",
            "folder/deeper/c.txt",
            "1.txt",
            "2.txt",
            "a.tar"
        ]
    );
}

#[test]
fn stopping_again_and_again() {
    let (bundle, limits) = mixed();
    let source = bundle.source();
    let whole = list_with(&source, limits.clone());
    let mut kept = Kept::default();
    let mut stops = 0;
    let summary = loop {
        kept.stop = std::sync::Arc::default();
        // Far enough each time for at least one more checkpoint.
        kept.stop_after = Some(kept.calls + 12);
        match go(&source, &limits, &mut kept) {
            Err(ListError::Stopped) => stops += 1,
            done => break done.unwrap(),
        }
        assert!(stops < 1000);
    };
    assert!(stops > 5);
    assert_eq!(kept.entries, whole.entries);
    assert_eq!(summary, whole.summary);
}

/// Stops inside the first container and lets `act` loose on the bundle.
fn stopped_inside(act: impl Fn(&Path)) -> Result<(Kept, Bundle), ListError> {
    let bundle = Bundle::new(&[("m.tar", &tar_of(&[("1.txt", b"1"), ("2.txt", b"2")]))]);
    let mut kept = Kept {
        // An entry and its checkpoint.
        stop_after: Some(2),
        ..Kept::default()
    };
    let stopped = go(&bundle.source(), &limits(), &mut kept);
    assert!(matches!(stopped, Err(ListError::Stopped)));
    act(bundle.folder.path());
    kept.stop = std::sync::Arc::default();
    let before = kept.safe;
    if let Err(error) = go(&bundle.source(), &limits(), &mut kept) {
        // Nothing of what's there now was listed as if it belonged.
        assert_eq!((kept.entries.len(), kept.safe), (before, before));
        return Err(error);
    }
    Ok((kept, bundle))
}

#[test]
fn a_container_that_changed_or_went_isnt_carried_on_with() {
    stopped_inside(|_| {}).unwrap();
    let longer = tar_of(&[("1.txt", b"1"), ("2.txt", b"2"), ("3.txt", b"3")]);
    let changed = stopped_inside(|folder| std::fs::write(folder.join("m.tar"), &longer).unwrap());
    assert!(matches!(changed, Err(ListError::SourceChanged)));
    let gone = stopped_inside(|folder| std::fs::remove_file(folder.join("m.tar")).unwrap());
    assert!(matches!(gone, Err(ListError::SourceChanged)));
    let replaced = stopped_inside(|folder| {
        std::fs::remove_file(folder.join("m.tar")).unwrap();
        std::fs::create_dir(folder.join("m.tar")).unwrap();
    });
    assert!(matches!(replaced, Err(ListError::SourceChanged)));
    // The same size and date, and what was listed isn't in it.
    let rewritten = stopped_inside(|folder| {
        let path = folder.join("m.tar");
        let was = std::fs::metadata(&path).unwrap();
        let mut other = tar_header(b'g', "pax", 0);
        other.resize(usize::try_from(was.len()).unwrap(), 0);
        std::fs::write(&path, other).unwrap();
        let file = std::fs::File::options().write(true).open(&path).unwrap();
        file.set_modified(was.modified().unwrap()).unwrap();
    });
    assert!(matches!(rewritten, Err(ListError::SourceChanged)));
    // Even when it has as many files in it.
    let swapped = stopped_inside(|folder| {
        let path = folder.join("m.tar");
        let was = std::fs::metadata(&path).unwrap();
        std::fs::write(&path, tar_of(&[("3.txt", b"3"), ("4.txt", b"4")])).unwrap();
        let file = std::fs::File::options().write(true).open(&path).unwrap();
        file.set_modified(was.modified().unwrap()).unwrap();
        assert_eq!(file.metadata().unwrap().len(), was.len());
    });
    assert!(matches!(swapped, Err(ListError::SourceChanged)));
    // Only its middle isn't what it was.
    let long = vec![b'x'; 100_000];
    let tar = tar_of(&[("1.txt", &long), ("2.txt", b"2"), ("3.txt", &long)]);
    let bundle = Bundle::new(&[("m.tar", &tar)]);
    let mut kept = Kept {
        // Two entries, each with its checkpoint.
        stop_after: Some(4),
        ..Kept::default()
    };
    let stopped = go(&bundle.source(), &limits(), &mut kept);
    assert!(matches!(stopped, Err(ListError::Stopped)));
    let path = bundle.folder.path().join("m.tar");
    let was = std::fs::metadata(&path).unwrap().modified().unwrap();
    let mut other = tar.clone();
    let second = tar.windows(5).position(|five| five == b"2.txt").unwrap();
    other[second] = b'?';
    std::fs::write(&path, other).unwrap();
    let file = std::fs::File::options().write(true).open(&path).unwrap();
    file.set_modified(was).unwrap();
    kept.stop = std::sync::Arc::default();
    let done = go(&bundle.source(), &limits(), &mut kept);
    assert!(matches!(done, Err(ListError::SourceChanged)));
    let emptied = stopped_inside(|folder| {
        for file in std::fs::read_dir(folder).unwrap() {
            std::fs::remove_file(file.unwrap().path()).unwrap();
        }
    });
    assert!(matches!(emptied, Err(ListError::SourceChanged)));
}

/// Another drive can turn up where the last one was, or nothing but the empty
/// folder it was mounted over.
#[test]
fn a_source_that_isnt_the_one_it_was() {
    let files: [(&str, &[u8]); 3] = [("1.txt", b"1"), ("2.txt", b"2"), ("folder", b"f")];
    let after_one = |act: &dyn Fn(&Path)| {
        let bundle = Bundle::new(&files);
        let mut kept = Kept {
            // An entry and its checkpoint.
            stop_after: Some(2),
            ..Kept::default()
        };
        let stopped = go(&bundle.source(), &limits(), &mut kept);
        assert!(matches!(stopped, Err(ListError::Stopped)));
        assert_eq!(kept.safe, 1);
        kept.stop = std::sync::Arc::default();
        act(bundle.folder.path());
        let done = go(&bundle.source(), &limits(), &mut kept);
        if done.is_err() {
            assert_eq!((kept.entries.len(), kept.safe), (1, 1));
        }
        done
    };
    let empty = |folder: &Path| {
        for file in std::fs::read_dir(folder).unwrap() {
            std::fs::remove_file(file.unwrap().path()).unwrap();
        }
    };
    assert!(after_one(&|_| {}).is_ok());
    for (what, act) in [
        ("nothing", &empty as &dyn Fn(&Path)),
        ("other names", &|folder| {
            empty(folder);
            std::fs::write(folder.join("0.txt"), "0").unwrap();
            std::fs::write(folder.join("3.txt"), "3").unwrap();
        }),
        ("the same name", &|folder| {
            std::fs::write(folder.join("1.txt"), "longer").unwrap();
        }),
        ("another name for the same thing", &|folder| {
            std::fs::rename(folder.join("1.txt"), folder.join("1b.txt")).unwrap();
        }),
        ("a folder with that name", &|folder| {
            std::fs::remove_file(folder.join("1.txt")).unwrap();
            std::fs::create_dir(folder.join("1.txt")).unwrap();
        }),
    ] {
        let done = after_one(act);
        assert!(matches!(done, Err(ListError::SourceChanged)), "{what}");
    }
}

#[test]
fn files_that_come_and_go_dont_shift_its_place() {
    let (kept, _bundle) = stopped_inside(|folder| {
        std::fs::write(folder.join("a-new.txt"), "too late").unwrap();
        std::fs::write(folder.join("n-new.txt"), "in time").unwrap();
    })
    .unwrap();
    let paths: Vec<_> = kept.entries.iter().map(|e| e.path.as_str()).collect();
    assert_eq!(paths[..4], ["1.txt", "2.txt", "m.tar", "n-new.txt"]);
    let summary = Summary {
        entries: kept.entries.len() as u64,
        files: kept.entries.len() as u64,
        problems: 0,
    };
    assert_eq!(kept.checkpoint.as_ref().unwrap().summary(), summary);
    assert_sibling(&crate::kit::Listing {
        entries: kept.entries,
        summary,
    });
}

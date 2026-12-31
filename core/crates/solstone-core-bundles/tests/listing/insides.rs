// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What's found in the files of a bundle while it's listed. The ones in
//! `kinds.zip` were made by other programs: LibreOffice 26.8, ImageMagick,
//! librsvg, libheif, cwebp and ExifTool.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

use solstone_core_bundles::{Entry, Found, Rest, Room, Why, Workspace};

use crate::kit::{Bundle, read_fixture, stored_zip_of, zip_of};

struct Plenty;

impl Room for Plenty {
    fn spare(&self) -> std::io::Result<i64> {
        Ok(1 << 40)
    }
}

/// What was found, by path, and the previews.
fn found(bundle: &Bundle) -> (BTreeMap<String, Found>, Vec<u8>) {
    found_in(&[bundle.folder.path()])
}

fn found_in(given: &[&Path]) -> (BTreeMap<String, Found>, Vec<u8>) {
    let journal = tempfile::tempdir().unwrap();
    let workspace = Workspace::new(journal.path(), &Plenty, Arc::default());
    let given: Vec<_> = given.iter().map(|given| given.to_path_buf()).collect();
    let shown = workspace.add(&given, None, false).unwrap();
    assert_eq!(shown.rest, Rest::Listed);
    let folder = journal.path().join("bundles/.workspace").join(&shown.id);
    let entries: Vec<Entry> = lines(&folder.join("entries.jsonl"));
    let path = |id| {
        let entry = entries.iter().find(|entry| entry.id == id).unwrap();
        entry.path.clone()
    };
    let found: Vec<Found> = lines(&folder.join("insides"));
    // In the order of the list, and each at most once.
    assert!(found.is_sorted_by(|one, next| one.id < next.id));
    let found = found.into_iter().map(|found| (path(found.id), found));
    let previews = std::fs::read(folder.join("previews")).unwrap();
    (found.collect(), previews)
}

fn lines<T: serde::de::DeserializeOwned>(path: &Path) -> Vec<T> {
    let lines = std::fs::read_to_string(path).unwrap();
    let lines = lines.lines().map(serde_json::from_str);
    lines.collect::<Result<_, _>>().unwrap()
}

#[test]
fn text_that_other_programs_wrote() {
    let bundle = Bundle::new(&[("kinds.zip", &read_fixture("kinds.zip"))]);
    let (found, _) = found(&bundle);
    let text = |path: &str| {
        let text = found[path].text.as_deref();
        text.unwrap_or_else(|| panic!("{path}: {:?}", found[path].no_text))
    };
    for kind in ["docx", "odt", "rtf", "doc"] {
        let text = text(&format!("{kind}.{kind}"));
        assert!(
            text.contains(&format!("We took the {kind} ferry")),
            "{text}"
        );
        assert!(text.contains("Мы поехали на пароме."), "{kind}: {text}");
        assert!(text.contains("我们坐渡轮去了岛上。"), "{kind}: {text}");
    }
    for kind in ["xlsx", "xls", "ods", "csv", "tsv"] {
        let text = text(&format!("{kind}.{kind}"));
        assert!(text.contains(&format!("the {kind} ferry")), "{text}");
        assert!(text.contains("harbour"), "{text}");
    }
    for kind in ["pptx", "ppt", "odp", "epub", "eml", "html"] {
        let text = text(&format!("{kind}.{kind}"));
        assert!(
            text.contains(&format!("We took the {kind} ferry")),
            "{text}"
        );
    }
    assert!(text("eml.eml").contains("Müller"));
    assert!(text("eml.eml").contains("The trip"));
    assert!(!text("html.html").contains("hidden"));
    assert!(text("utf16.txt").contains("Мы поехали."));
    assert!(text("shift-jis.txt").contains("フェリーに乗って島へ行きました。"));
    assert!(text("windows-1251.txt").contains("Мы поехали на пароме"));
    if cfg!(windows) {
        // There's no reader for these there yet, and that's said.
        assert_eq!(found["pdf.pdf"].no_text, Some(Why::NoReader));
    } else {
        let pdf = text("pdf.pdf");
        assert!(pdf.contains("We took the pdf ferry"), "{pdf}");
        assert!(pdf.contains("Мы поехали на пароме."), "{pdf}");
    }
}

#[test]
fn photos_that_other_programs_wrote() {
    let bundle = Bundle::new(&[("kinds.zip", &read_fixture("kinds.zip"))]);
    let (found, previews) = found(&bundle);
    let (red, green) = ([250, 0, 0], [0, 250, 0]);
    let (blue, yellow) = ([0, 0, 250], [250, 250, 0]);
    let corners = |path: &str| {
        let (at, length) = found[path].preview.unwrap();
        let (at, end) = (at as usize, (at + length) as usize);
        let picture = image::load_from_memory(&previews[at..end]).unwrap();
        let picture = picture.to_rgb8();
        let (right, bottom) = (picture.width() - 10, picture.height() - 10);
        let corners = [(10, 10), (right, 10), (10, bottom), (right, bottom)];
        corners.map(|(x, y)| picture.get_pixel(x, y).0)
    };
    let is = |path: &str, wanted: [[i32; 3]; 4]| {
        for (is, wanted) in corners(path).iter().zip(wanted) {
            let near = is.iter().zip(wanted);
            let near = near.map(|(is, wanted)| (i32::from(*is) - wanted).abs());
            assert!(near.max().unwrap() < 30, "{path}: {is:?} for {wanted:?}");
        }
    };
    for path in ["photo.jpg", "picture.gif"] {
        is(path, [red, green, blue, yellow]);
        assert_eq!(
            (found[path].width, found[path].height),
            (Some(320), Some(200))
        );
    }
    // These say that they were turned.
    for path in ["progressive.jpg", "picture.webp", "picture.png"] {
        is(path, [blue, red, yellow, green]);
        assert_eq!(
            (found[path].width, found[path].height),
            (Some(200), Some(320))
        );
        assert_eq!(found[path].taken.as_deref(), Some("2004-12-24T09:00:00"));
        let (north, east) = found[path].at.unwrap();
        assert!((north + 33.8568).abs() < 1e-4 && (east + 70.5).abs() < 1e-4);
    }
    for path in ["photo.jpg", "photo.heic"] {
        let taken = found[path].taken.as_deref();
        assert_eq!(taken, Some("2019-07-04T18:30:05+09:00"), "{path}");
        let (north, east) = found[path].at.unwrap();
        assert!((north - 35.6895).abs() < 1e-4 && (east - 139.691_71).abs() < 1e-4);
    }
    let taken = found["scan.tif"].taken.as_deref();
    assert_eq!(taken, Some("2004-12-24T09:00:00"));
    // When and where these were, without a preview.
    for path in ["photo.heic", "scan.tif"] {
        assert!(found[path].at.is_some());
        assert_eq!(found[path].preview, None);
        assert_eq!(found[path].no_preview, Some(Why::NoReader));
    }
}

/// However deep it is, and however it got there.
#[test]
fn wherever_a_file_is() {
    let kinds = read_fixture("kinds.zip");
    let deep = zip_of(&[("deeper.zip", &stored_zip_of(&[("kinds.zip", &kinds)]))]);
    let bundle = Bundle::new(&[
        ("a/note.txt", b"on its own"),
        ("a/song.mp3", b"not a word"),
        ("deep.zip", &deep),
        ("Passwords/bank.txt", b"hunter2"),
        ("my passwords.zip", &zip_of(&[("bank.csv", b"a,b")])),
    ]);
    let (found, _) = found(&bundle);
    assert_eq!(found["a/note.txt"].text.as_deref(), Some("on its own"));
    let docx = found["docx.docx"].text.as_deref().unwrap();
    assert!(docx.contains("We took the docx ferry"));
    assert!(found["photo.jpg"].preview.is_some());
    // Not its kind of file at all.
    assert!(!found.contains_key("a/song.mp3"));
    assert_eq!(found["Passwords/bank.txt"].no_text, Some(Why::HeldBack));
    assert_eq!(found["bank.csv"].no_text, Some(Why::HeldBack));
    let all = serde_json::to_string(&found).unwrap();
    assert!(!all.contains("hunter2"));
}

/// The names in a list begin below the folder that it's of.
#[test]
fn the_folder_itself_can_say_it() {
    let bundle = Bundle::new(&[("Meine Passwörter/2024/bank.txt", b"hunter2")]);
    let inside = bundle.folder.path().join("Meine Passwörter/2024");
    for source in [inside.clone(), inside.join("bank.txt")] {
        let (found, _) = found_in(&[&source]);
        assert_eq!(found["bank.txt"].no_text, Some(Why::HeldBack));
        assert_eq!(found["bank.txt"].text, None);
    }
}

/// It only counts for what came from there.
#[test]
fn others_that_came_along() {
    let zip = zip_of(&[("deep/tickets.txt", b"pier 4")]);
    let bundle = Bundle::new(&[
        ("Passwords/bank.txt", b"hunter2"),
        ("Letters/ferry.txt", b"at noon"),
        ("Letters/more.zip", &zip),
    ]);
    let given = [
        "Passwords/bank.txt",
        "Letters/ferry.txt",
        "Letters/more.zip",
    ];
    let given = given.map(|name| bundle.folder.path().join(name));
    let (found, _) = found_in(&given.each_ref().map(|given| given.as_path()));
    assert_eq!(found["bank.txt"].no_text, Some(Why::HeldBack));
    assert_eq!(found["ferry.txt"].text.as_deref(), Some("at noon"));
    assert_eq!(found["deep/tickets.txt"].text.as_deref(), Some("pier 4"));
}

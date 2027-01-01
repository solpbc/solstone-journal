// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Drives, folders and files, and which of them can be picked for what.

use std::fs;
use std::sync::atomic::Ordering;

use serde_json::json;

use crate::kit::{Desk, each, put};

#[tokio::test]
async fn what_a_drive_can_be() {
    let desk = Desk::new();
    desk.plug_in("BLUE", &[]);
    desk.plug_in("OLD", &[("a.txt", "a")]);
    let taken = desk.plug_in("TAKEN", &[]);
    put(&taken, &[("solstone-archive/something.txt", "not ours")]);
    let drives = desk.read("drives").await;
    let drives = drives["drives"].as_array().unwrap();
    let called = |name| drives.iter().find(|drive| drive["name"] == name).unwrap();
    let blue = called("BLUE");
    assert_eq!(
        (&blue["stars"], &blue["kind"]),
        (&json!(2), &json!("external"))
    );
    assert_eq!(blue["used"], json!((1_u64 << 40) - (700 << 30)));
    assert!(blue.get("refused").is_none() && blue.get("source_refused").is_none());
    let taken = called("TAKEN");
    assert_eq!(taken["refused"], "not_ours");
    assert!(taken.get("stars").is_none() && taken.get("source_refused").is_none());
    let pick = json!({"drive": taken["drive"], "kind": "external"});
    desk.refuses("places", pick, 409, "not_ours").await;
    let pick = json!({"drive": blue["drive"], "kind": "internal"});
    // The owner only says what it is when the computer can't tell.
    desk.drives.unknown.store(true, Ordering::Relaxed);
    desk.refuses("places", pick, 409, "internal_needs_yes")
        .await;
    desk.drives.unknown.store(false, Ordering::Relaxed);
    desk.refuses(
        "places",
        json!({"drive": "d99", "kind": "external"}),
        409,
        "drive_gone",
    )
    .await;
    desk.refuses("places", json!({"drive": "d1"}), 400, "invalid_request")
        .await;

    let place = desk.turn_on("BLUE").await;
    let drives = desk.read("drives").await;
    let blue = &drives["drives"][0];
    assert_eq!(
        (&blue["already"], &blue["source_refused"]),
        (&json!(place), &json!("a_place"))
    );
    desk.refuses("bundles", json!({"drive": blue["drive"]}), 409, "a_place")
        .await;
}

/// It has the same number for as long as the journal runs, wherever it is.
#[tokio::test]
async fn a_drive_keeps_its_number() {
    let mut desk = Desk::new();
    let blue = desk.plug_in("BLUE", &[]);
    desk.plug_in("OLD", &[("a.txt", "a")]);
    let (first, other) = (desk.number_of("BLUE").await, desk.number_of("OLD").await);
    assert_ne!(first, other);
    desk.pull_out(&blue);
    assert_eq!(desk.number_of("OLD").await, other);
    let pick = json!({"drive": first, "kind": "external"});
    desk.refuses("places", pick, 409, "drive_gone").await;
    desk.plug_in_again(&blue);
    assert_eq!(desk.number_of("BLUE").await, first);

    // A page that was open before that means a drive nobody knows any more.
    desk.start();
    let now = desk.number_of("BLUE").await;
    for old in [&first, &other] {
        assert_ne!(now, *old);
        let pick = json!({"drive": old, "kind": "external"});
        desk.refuses("places", pick, 409, "drive_gone").await;
    }
}

#[tokio::test]
async fn going_through_folders() {
    let desk = Desk::new();
    desk.plug_in("BLUE", &[]);
    desk.turn_on("BLUE").await;
    let home = desk.home();
    put(
        &home,
        &[
            ("Downloads/a.zip", "a"),
            ("Downloads/b.txt", "bb"),
            (".cache/c", "c"),
        ],
    );
    let start = desk.read("browse").await;
    assert_eq!(
        each(&start["entries"], "is"),
        ["drive", "home", "downloads"]
    );
    let at = start["entries"][1]["path"].as_str().unwrap();
    let folder = desk.read(&format!("browse?at={at}")).await;
    assert_eq!(each(&folder["entries"], "name"), ["Downloads"]);
    assert_eq!(folder["hidden"], 1);
    let at = folder["entries"][0]["path"].as_str().unwrap();
    let folder = desk.read(&format!("browse?at={at}&limit=1")).await;
    let only = &folder["entries"][0];
    assert_eq!(
        (&only["name"], &only["opens"], &only["size"]),
        (&json!("a.zip"), &json!(true), &json!(1))
    );
    assert_eq!(
        (&folder["next"], &folder["up"]),
        (&json!(1), &json!(home.to_str().unwrap()))
    );
    let (status, answer) = desk.get(&format!("browse?at={at}/none")).await;
    assert_eq!(
        (status, &answer["reason_code"]),
        (409, &json!("cannot_open"))
    );
    assert_eq!(desk.get("browse?at=Downloads").await.0, 400);
}

/// A folder can be behind a link, on another drive even. It has the path that
/// the owner knows it by, and it's that drive that's asked.
#[cfg(unix)]
#[tokio::test]
async fn a_folder_that_is_somewhere_else() {
    use std::os::unix::fs::symlink;
    let desk = Desk::new();
    desk.plug_in("BLUE", &[]);
    let old = desk.plug_in("OLD", &[("more/a.zip", "a"), ("more/b.txt", "bb")]);
    desk.turn_on("BLUE").await;
    let downloads = desk.home().join("Downloads");
    fs::remove_dir(&downloads).unwrap();
    symlink(old.join("more"), &downloads).unwrap();
    symlink("b.txt", old.join("more/c.txt")).unwrap();
    symlink(desk.home(), old.join("more/home")).unwrap();
    let start = desk.read("browse").await;
    assert_eq!(
        each(&start["entries"], "is"),
        ["drive", "drive", "home", "downloads"]
    );
    let at = downloads.to_str().unwrap();
    let folder = desk.read(&format!("browse?at={at}")).await;
    assert_eq!(
        each(&folder["entries"], "name"),
        ["a.zip", "b.txt", "c.txt"]
    );
    // The last one is on another drive again.
    assert_eq!(folder["hidden"], 1);
    assert_eq!(
        (&folder["at"], &folder["up"]),
        (&json!(at), &json!(desk.home().to_str().unwrap()))
    );
    let entries = folder["entries"].as_array().unwrap();
    for (entry, name) in entries.iter().zip(["a.zip", "b.txt", "c.txt"]) {
        let path = downloads.join(name);
        assert_eq!(entry["path"], json!(path.to_str().unwrap()));
    }
    assert_eq!(entries[2]["size"], 2);

    // One bundle comes from one drive.
    put(&desk.home(), &[("d.txt", "d")]);
    let at = |name: &str| desk.home().join(name).to_str().unwrap().to_owned();
    let both = json!({"paths": [at("d.txt"), at("Downloads/a.zip")]});
    for what in ["look", "bundles"] {
        desk.refuses(what, both.clone(), 409, "on_two_drives").await;
    }
    let one = json!({"paths": [at("Downloads/a.zip"), at("Downloads/c.txt")]});
    assert_eq!(desk.read_with("look", one).await["files"], 2);
    // And never from a place, whichever way it leads there.
    symlink(old.with_file_name("BLUE"), desk.home().join("blue")).unwrap();
    desk.refuses("look", json!({"paths": [at("blue")]}), 409, "a_place")
        .await;
    symlink("itself", desk.home().join("itself")).unwrap();
    desk.refuses(
        "look",
        json!({"paths": [at("itself")]}),
        409,
        "source_not_there",
    )
    .await;

    // It says nothing, and home isn't held up by it.
    desk.drives.are_quiet(true);
    desk.read("drives").await;
    let quiet = format!("browse?at={}", at("Downloads"));
    let home = format!("browse?at={}", desk.home().to_str().unwrap());
    let (quiet, home) = tokio::join!(desk.get(&quiet), async {
        let began = std::time::Instant::now();
        (desk.read(&home).await, began.elapsed())
    });
    assert_eq!((quiet.0, &quiet.1["quiet"]), (200, &json!(true)));
    let (home, took) = home;
    assert!(took < std::time::Duration::from_secs(2), "{took:?}");
    assert_eq!(each(&home["entries"], "name"), ["d.txt"]);
    desk.drives.are_quiet(false);
}

/// An answer that got lost is no reason for a second bundle.
#[tokio::test]
async fn asked_twice_it_is_one_bundle() {
    let desk = Desk::new();
    desk.plug_in("BLUE", &[]);
    let old = desk.plug_in("OLD", &[("a.txt", "a")]);
    desk.turn_on("BLUE").await;
    let first = desk.bring("OLD").await;
    assert_eq!(desk.bring("OLD").await, first);
    let drive = desk.number_of("OLD").await;
    let again = json!({"drive": drive, "again": true});
    assert_eq!(desk.does("bundles", again.clone()).await["id"], *first);
    assert_eq!(desk.workspace().asks().unwrap().len(), 1);
    let drives = desk.read("drives").await;
    assert_eq!(drives["drives"][1]["brought_in"], *first);
    desk.work();
    assert_eq!(desk.bring("OLD").await, first);
    // There's something new on it.
    fs::write(old.join("b.txt"), "b").unwrap();
    let second = desk.does("bundles", again).await["id"].clone();
    assert_ne!(second, *first);
    desk.work();
    let all = desk.read("bundles").await;
    assert_eq!(
        each(&all["bundles"], "id"),
        [second.as_str().unwrap(), &first]
    );
    let shared = desk.read("shared").await;
    assert_eq!(shared["pairs"][0]["files"], 1);
    for id in [&first, second.as_str().unwrap()] {
        let of_one = desk.read(&format!("shared?bundle={id}")).await;
        assert_eq!(of_one["pairs"], shared["pairs"], "{id}");
    }
    let (status, no) = desk.get("shared?bundle=nobody").await;
    assert_eq!(
        (status, &no["reason_code"]),
        (404, &json!("no_such_bundle"))
    );
}

#[tokio::test]
async fn finding_bundles_in_the_list() {
    let desk = Desk::new();
    desk.plug_in("BLUE", &[]);
    desk.plug_in("OLD", &[("a.txt", "a"), ("b.txt", "b")]);
    desk.turn_on("BLUE").await;
    put(&desk.home(), &[("Photos of Ann/one.jpg", "x")]);
    let photos = desk.home().join("Photos of Ann");
    let old = desk.bring("OLD").await;
    desk.work();
    desk.typed_all(0);
    let handed = json!({"paths": [photos.to_str().unwrap()], "name": "ann"});
    let ann = desk.does("bundles", handed).await["id"].clone();
    let ann = ann.as_str().unwrap();
    for (ask, found) in [
        ("", vec![ann, old.as_str()]),
        ("?state=in_archive", vec![&old]),
        ("?state=queued,reading,saving", vec![ann]),
        ("?from=folder", vec![ann, &old]),
        ("?from=drive", vec![]),
        ("?q=ANN", vec![ann]),
        ("?q=a\u{300}nn", vec![ann]),
        ("?sort=name", vec![ann, &old]),
        ("?sort=size", vec![&old, ann]),
        ("?sort=years", vec![&old, ann]),
        ("?under_five=1", vec![&old]),
        ("?needs_you=1", vec![]),
        ("?limit=1&after=1", vec![&old]),
    ] {
        let all = desk.read(&format!("bundles{ask}")).await;
        assert_eq!(each(&all["bundles"], "id"), found, "{ask}");
        // All that there are, and not only the ones in this part.
        let in_all = found.len() + usize::from(ask.contains("limit"));
        assert_eq!(all["found"], in_all, "{ask}");
        let counts = &all["counts"];
        assert_eq!(
            (&counts["all"], &counts["from"]),
            (&json!(2), &json!({"folder": 2}))
        );
    }
    assert_eq!(desk.get("bundles?state=somewhere").await.0, 400);
    assert_eq!(desk.get("bundles?sort=colour").await.0, 400);
}

/// A bundle that was brought in without some of its parts says so for good.
#[tokio::test]
async fn parts_that_never_came() {
    let desk = Desk::new();
    desk.plug_in("BLUE", &[]);
    desk.turn_on("BLUE").await;
    let part = |number| format!("takeout-20261230T010203Z-00{number}.zip");
    let (one, three) = (part(1), part(3));
    put(&desk.home(), &[(&one, "1"), (&three, "3")]);
    let paths = [&one, &three].map(|name| desk.home().join(name).to_str().unwrap().to_owned());
    let handed = json!({"paths": paths, "as_is": true});
    let id = desk.does("bundles", handed).await["id"].clone();
    desk.work_up_to_saving();
    for state in ["saving", "in_archive"] {
        let all = desk.read("bundles").await;
        let row = &all["bundles"][0];
        assert_eq!((&row["id"], &row["state"]), (&id, &json!(state)));
        assert_eq!(row["without_parts"], json!([part(2)]), "{state}");
        desk.work();
    }
}

/// Another card is in the slot that the owner picked.
#[tokio::test]
async fn another_drive_in_the_same_place() {
    let desk = Desk::new();
    desk.plug_in("BLUE", &[]);
    let red = desk.plug_in("RED", &[]);
    let old = desk.plug_in("OLD", &[("a.txt", "a")]);
    desk.turn_on("BLUE").await;
    let drive = json!({"drive": desk.number_of("OLD").await});
    desk.read_with("look", drive.clone()).await;
    desk.calls(&old, "another");
    desk.refuses("look", drive.clone(), 409, "drive_gone").await;
    desk.refuses("bundles", drive, 409, "drive_gone").await;
    assert!(desk.workspace().asks().unwrap().is_empty());
    let pick = json!({"drive": desk.number_of("RED").await, "kind": "external"});
    desk.calls(&red, "yet another");
    desk.refuses("places", pick, 409, "drive_gone").await;
    // Listed again, it's one of its own.
    desk.bring("OLD").await;
}

/// Two cards from one camera, or copies of one disk. They have their own
/// numbers, and each is brought in.
#[tokio::test]
async fn two_that_say_the_same_of_themselves() {
    let desk = Desk::new();
    desk.plug_in("BLUE", &[]);
    let one = desk.plug_in("ONE", &[("a.txt", "a")]);
    let two = desk.plug_in("TWO", &[("b.txt", "b")]);
    desk.calls(&one, "a card");
    desk.calls(&two, "a card");
    desk.turn_on("BLUE").await;
    let (first, second) = (desk.number_of("ONE").await, desk.number_of("TWO").await);
    assert_ne!(first, second);
    assert_eq!(desk.number_of("ONE").await, first);
    let a = desk.bring("ONE").await;
    let look = desk.read_with("look", json!({"drive": second})).await;
    assert!(look.get("already").is_none(), "{look}");
    let b = desk.bring("TWO").await;
    assert_ne!(a, b);
    // Asked twice, each is still the same bundle.
    assert_eq!(desk.bring("ONE").await, a);
    assert_eq!(desk.bring("TWO").await, b);
    desk.work();
    let all = desk.read("bundles").await;
    assert_eq!(all["found"], 2, "{all}");
    // With the other one out, there's nothing to mix it up with.
    desk.pull_out(&one);
    assert_eq!(desk.number_of("TWO").await, second);
    let gone = json!({"drive": first});
    desk.refuses("look", gone, 409, "drive_gone").await;
}

/// However many windows ask at once, it's brought in once.
#[tokio::test]
async fn ten_at_once_are_one() {
    let desk = Desk::new();
    desk.plug_in("BLUE", &[]);
    desk.plug_in("OLD", &[("a.txt", "a")]);
    desk.turn_on("BLUE").await;
    let drive = json!({"drive": desk.number_of("OLD").await});
    let one = || desk.does("bundles", drive.clone());
    let (a, b, c, d, e, f, g, h, i, j) = tokio::join!(
        one(),
        one(),
        one(),
        one(),
        one(),
        one(),
        one(),
        one(),
        one(),
        one()
    );
    for other in [b, c, d, e, f, g, h, i, j] {
        assert_eq!(a, other);
    }
    assert_eq!(desk.workspace().asks().unwrap().len(), 1);
}

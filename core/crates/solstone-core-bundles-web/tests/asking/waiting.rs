// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What can't go on by itself, and a drive that says nothing.

use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use serde_json::json;
use solstone_core_bundles::Ask;

use crate::kit::{Desk, each};

const CALENDAR: &str = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:x\r\nBEGIN:VEVENT\r\nUID:1\r\nDTSTART:20240102T100000Z\r\nDTEND:20240102T110000Z\r\nSUMMARY:Lunch\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";

#[tokio::test]
async fn files_that_cannot_be_read() {
    let desk = Desk::new();
    desk.plug_in("BLUE", &[]);
    let old = desk.plug_in("OLD", &[("a.txt", "a"), ("b.txt", "b"), ("c.txt", "c")]);
    let place = desk.turn_on("BLUE").await;
    let id = desk.bring("OLD").await;
    desk.work_up_to_saving();
    *desk.drives.bad.lock().unwrap() = vec![old.join("b.txt")];
    desk.work();
    let bundle = desk.bundle(&id).await;
    assert_eq!(
        (&bundle["state"], &bundle["needs_you"]),
        (&json!("saving"), &json!("unread_files"))
    );
    let waits = &bundle["saving"]["waits"];
    assert_eq!(waits["can"], json!(["try_again", "finish_without"]));
    assert_eq!(bundle["places"][0]["why"], "unread_files");
    let left = waits["left"]["id"].as_str().unwrap();
    let now = desk.read("now").await;
    assert_eq!(now["waiting"]["needs_you"], 1);
    assert_eq!(now["waiting"]["first"]["why"], "unread_files");
    let named = desk.read(&format!("bundles/{id}/left")).await;
    assert_eq!(named["left"][0]["name"], "b.txt");
    assert_eq!(named["left"][0]["why"], "could_not_read");
    assert_eq!(
        named["left"][0]["file"],
        old.join("b.txt").to_str().unwrap()
    );

    let path = format!("bundles/{id}/finish_without");
    desk.refuses(&path, json!({"left": "0000"}), 409, "left_changed")
        .await;
    desk.refuses(&path, json!({}), 400, "invalid_request").await;
    desk.does(&path, json!({"left": left})).await;
    // It's the journal's turn again.
    assert!(desk.bundle(&id).await.get("needs_you").is_none());
    desk.work();
    let bundle = desk.bundle(&id).await;
    assert_eq!(
        (&bundle["state"], &bundle["not_saved"]),
        (&json!("in_archive"), &json!(1))
    );
    assert_eq!(
        bundle["original"],
        json!({"is": "keep", "why": "files_missing"})
    );
    let named = desk.read(&format!("bundles/{id}/left")).await;
    assert_eq!(named, json!({"left": [{"name": "b.txt", "what": "file"}]}));
    desk.refuses(
        &format!("bundles/{id}/stop"),
        json!({}),
        409,
        "already_saved",
    )
    .await;
    let place = desk.read(&format!("places/{place}")).await;
    assert_eq!((&place["holds"], &place["lacks"]), (&json!(1), &json!(0)));
}

#[tokio::test]
async fn a_drive_that_is_away() {
    let desk = Desk::new();
    let blue = desk.plug_in("BLUE", &[]);
    desk.plug_in("OLD", &[("a.txt", "a")]);
    let place = desk.turn_on("BLUE").await;
    desk.pull_out(&blue);
    let drive = json!({"drive": desk.number_of("OLD").await});
    let look = desk.read_with("look", drive).await;
    assert_eq!(look["room"], json!({"place": place, "there": false}));
    let id = desk.bring("OLD").await;
    desk.work();
    let bundle = desk.bundle(&id).await;
    assert_eq!(bundle["needs_you"], "plug_in_place");
    let now = desk.read("now").await;
    assert_eq!(now["bar"]["parts"][0]["there"], false);
    assert_eq!(now["waiting"]["first"]["why"], "plug_in_place");
    let shown = desk.read(&format!("places/{place}")).await;
    assert_eq!(shown["there"], false);
    assert!(shown.get("size").is_none() && shown.get("quiet").is_none());
    desk.plug_in_again(&blue);
    desk.work();
    assert_eq!(desk.bundle(&id).await["state"], "in_archive");
    // What's known of a bundle needs no drive.
    desk.pull_out(&blue);
    desk.read(&format!("bundles/{id}/files")).await;
    assert_eq!(
        desk.read(&format!("places/{place}")).await["checked"]
            .as_str()
            .unwrap()
            .len(),
        10
    );
}

/// The page gets an answer in a few seconds, whatever the drive does.
#[tokio::test]
async fn a_drive_that_says_nothing() {
    let desk = Desk::new();
    desk.plug_in("BLUE", &[]);
    desk.plug_in("OLD", &[("a.txt", "a")]);
    let place = desk.turn_on("BLUE").await;
    let old = json!({"drive": desk.number_of("OLD").await});
    let id = desk.bring("OLD").await;
    desk.work_up_to_saving();
    desk.drives.are_quiet(true);
    let began = Instant::now();
    let drives = desk.read("drives").await;
    for drive in drives["drives"].as_array().unwrap() {
        assert_eq!(drive["quiet"], true);
        assert!(drive["drive"].is_string() && drive["name"].is_string());
    }
    // Everything that isn't about the drive goes on.
    desk.read("now").await;
    desk.read("bundles").await;
    assert_eq!(desk.read(&format!("places/{place}")).await["quiet"], true);
    assert!(began.elapsed() < Duration::from_secs(20));
    let began = Instant::now();
    let (look, taken) = tokio::join!(
        desk.post("look", old.clone()),
        desk.refuses("bundles", old.clone(), 409, "quiet")
    );
    assert_eq!(look, (200, json!({"quiet": true})));
    assert!(taken.get("id").is_none());
    assert!(began.elapsed() < Duration::from_secs(30));
    // While one waits for the drive, nobody else waits for that.
    let of = |what: &str| format!("bundles/{id}/{what}");
    let (add, name) = (of("add_part"), of("name"));
    let named = async {
        tokio::time::sleep(Duration::from_millis(500)).await;
        let began = Instant::now();
        desk.does(&name, json!({"name": "mine"})).await;
        began.elapsed()
    };
    let (_, took) = tokio::join!(desk.refuses(&add, old.clone(), 409, "quiet"), named);
    assert!(took < Duration::from_secs(5), "{took:?}");
    desk.drives.are_quiet(false);
    assert_eq!(desk.read_with("look", old).await["files"], 1);
    let drives = desk.read("drives").await;
    assert!(drives["drives"][0].get("quiet").is_none());
}

#[tokio::test]
async fn starting_over_gives_another_bundle() {
    let desk = Desk::new();
    desk.plug_in("BLUE", &[]);
    let old = desk.plug_in("OLD", &[("a.txt", "a")]);
    desk.turn_on("BLUE").await;
    let first = desk.bring("OLD").await;
    let path = format!("bundles/{first}/start_over");
    // It isn't even begun.
    desk.refuses(&path, json!({}), 409, "not_now").await;
    desk.work_up_to_saving();
    desk.pull_out(&old);
    desk.work();
    let bundle = desk.bundle(&first).await;
    assert_eq!(bundle["needs_you"], "plug_in_source");
    let second = desk.does(&path, json!({})).await["id"].clone();
    let second = second.as_str().unwrap();
    assert_eq!(desk.does(&path, json!({})).await["id"], second);
    let all = desk.read("bundles").await;
    assert_eq!(each(&all["bundles"], "id"), [second]);
    // The drive is still away, so the first one stays.
    desk.work();
    let (status, answer) = desk.get(&format!("bundles/{second}")).await;
    assert_eq!((status, &answer["instead"]), (404, &json!(first)));
    let last = &desk.bundle(&first).await["last"];
    assert_eq!(
        (&last["ask"], &last["code"]),
        (&json!("take_on"), &json!("source_not_there"))
    );
    desk.does(&format!("bundles/{first}/seen"), json!({})).await;
    assert!(desk.bundle(&first).await.get("last").is_none());

    desk.plug_in_again(&old);
    let third = desk.does(&path, json!({})).await["id"].clone();
    desk.work();
    let third = third.as_str().unwrap();
    assert_eq!(desk.bundle(third).await["state"], "in_archive");
    assert_eq!(desk.get(&format!("bundles/{first}")).await.0, 404);
}

/// The source was there when the owner picked it, and not when its turn came.
#[tokio::test]
async fn what_was_refused_is_shown_until_it_was_seen() {
    let desk = Desk::new();
    desk.plug_in("BLUE", &[]);
    let old = desk.plug_in("OLD", &[("a.txt", "a")]);
    desk.turn_on("BLUE").await;
    let id = desk.bring("OLD").await;
    desk.pull_out(&old);
    desk.work();
    let bundle = desk.bundle(&id).await;
    assert_eq!(
        (&bundle["state"], &bundle["name"]),
        (&json!("refused"), &json!("OLD"))
    );
    assert_eq!(bundle["last"]["code"], "source_not_there");
    assert_eq!(desk.read("now").await["bundles"], 0);
    desk.does(&format!("bundles/{id}/seen"), json!({})).await;
    assert_eq!(desk.get(&format!("bundles/{id}")).await.0, 404);
    let kept = std::fs::read_to_string(desk.journal().join("bundles/owner.json")).unwrap();
    assert!(!kept.contains(&id));
}

#[tokio::test]
async fn parts_that_are_missing_and_what_can_be_imported() {
    let desk = Desk::new();
    desk.plug_in("BLUE", &[]);
    desk.turn_on("BLUE").await;
    let home = desk.home();
    crate::kit::put(&home, &[("dates.ics", CALENDAR)]);
    let file = home.join("dates.ics");
    let handed = json!({"paths": [file.to_str().unwrap()]});
    let id = desk.does("bundles", handed).await["id"].clone();
    let path = format!("bundles/{}/parts", id.as_str().unwrap());
    let (status, answer) = desk.get(&path).await;
    assert_eq!(
        (status, &answer["reason_code"]),
        (409, &json!("getting_ready"))
    );
    desk.work();
    let parts = desk.read(&path).await;
    let part = &parts["parts"][0];
    assert_eq!(
        (&part["name"], &part["importer"]),
        (&json!("dates.ics"), &json!("ics"))
    );
    assert!(
        parts["names"]["ics"]
            .as_str()
            .is_some_and(|name| name != "ics")
    );
    assert_eq!(
        (&parts["from"]["is"], &parts["from"]["there"]),
        (&json!("place"), &json!(true))
    );
    let row = desk.bundle(id.as_str().unwrap()).await;
    assert_eq!(
        (&row["service"], &row["parts"]),
        (&json!("ics"), &json!({"count": 1, "imported": 0}))
    );
    // What couldn't be brought in says which one it was.
    let (workspace, file) = (desk.workspace(), part["file"].as_u64().unwrap());
    let ask = Ask::Import {
        bundle: id.as_str().unwrap().to_owned(),
        file,
    };
    workspace.couldnt(&ask, "file_changed".to_owned()).unwrap();
    let last = &desk.bundle(id.as_str().unwrap()).await["last"];
    assert_eq!(
        (&last["ask"], &last["file"], &last["name"]),
        (&json!("import"), &json!(file), &json!("dates.ics"))
    );
    let counts = &desk.read("bundles").await["counts"];
    assert_eq!(counts["service"], json!({"ics": 1}));
    let name = counts["services"]["ics"].as_str().unwrap();
    assert!(name != "ics" && !name.is_empty());
    let bring = format!("bundles/{}/import", id.as_str().unwrap());
    desk.refuses(&bring, json!({"files": [99]}), 404, "no_such_file")
        .await;
    desk.does(&bring, json!({"files": [part["file"]]})).await;
    assert_eq!(desk.read(&path).await["parts"][0]["bringing"], true);
    desk.work();
    let parts = desk.read(&path).await;
    assert!(parts["parts"][0]["import"].is_string() && parts["parts"][0].get("bringing").is_none());
    let refused = desk
        .refuses(
            &bring,
            json!({"files": [part["file"]]}),
            409,
            "already_imported",
        )
        .await;
    assert_eq!(refused["import"], parts["parts"][0]["import"]);
}

#[tokio::test]
async fn checking_a_drive() {
    let desk = Desk::new();
    let blue = desk.plug_in("BLUE", &[]);
    desk.plug_in("OLD", &[("a.txt", "a")]);
    let place = desk.turn_on("BLUE").await;
    let id = desk.bring("OLD").await;
    desk.work();
    let path = format!("places/{place}");
    assert!(desk.read(&path).await.get("check").is_none());
    desk.does(&format!("{path}/check"), json!({})).await;
    assert_eq!(desk.read(&path).await["check"]["state"], "running");
    desk.work();
    let shown = desk.read(&path).await;
    assert!(
        shown.get("check").is_none() && shown["found"]["at"].is_string(),
        "{shown}"
    );
    assert_eq!(shown["found"]["unreadable"], json!([]));

    // Everything that was sealed is gone.
    let pieces = blue.join("solstone-archive/pieces");
    for folder in std::fs::read_dir(&pieces).unwrap() {
        std::fs::remove_dir_all(folder.unwrap().path()).unwrap();
    }
    desk.does(&format!("{path}/check"), json!({})).await;
    desk.work();
    let shown = desk.read(&path).await;
    assert_eq!(
        shown["found"]["unreadable"],
        json!([{"bundle": id, "files": 1}]),
        "{shown}"
    );
    assert_eq!(shown["found"]["names"], json!({&id: "OLD"}));
    // What's still good on it can be brought in, and the drive is there.
    let from = &desk.read(&format!("bundles/{id}/parts")).await["from"];
    assert_eq!(from["there"], true);
    let files = desk
        .read(&format!("bundles/{id}/unreadable?place={place}"))
        .await;
    assert_eq!(files["files"], json!(["a.txt"]));
    desk.does(&format!("{path}/name"), json!({"name": "shelf"}))
        .await;
    // The owner only says what it is when the computer can't tell.
    for (is_unknown, kind) in [(false, "external"), (true, "internal")] {
        desk.drives.unknown.store(is_unknown, Ordering::Relaxed);
        desk.does(&format!("{path}/kind"), json!({"kind": "internal"}))
            .await;
        let shown = desk.read(&path).await;
        assert_eq!(
            (&shown["name"], &shown["kind"]),
            (&json!("shelf"), &json!(kind))
        );
    }
    // While it's away, the computer would tell of something else.
    desk.drives.unknown.store(false, Ordering::Relaxed);
    desk.pull_out(&blue);
    desk.does(&format!("{path}/kind"), json!({"kind": "internal"}))
        .await;
    assert_eq!(desk.read(&path).await["kind"], "internal");
    desk.refuses("places/none/check", json!({}), 404, "no_such_place")
        .await;
}

/// It's plugged in, and nothing of ours is on it any more. Whatever was known
/// of it before says nothing then, whether its copy was fine or not.
#[tokio::test]
async fn an_emptied_drive() {
    for (is_folder_there, was_whole, by_a_save) in [
        (true, true, false),
        (true, false, false),
        (false, true, false),
        (false, false, false),
        (true, true, true),
        (false, true, true),
    ] {
        let desk = Desk::new();
        let blue = desk.plug_in("BLUE", &[]);
        desk.plug_in("OLD", &[("a.txt", "a")]);
        let place = desk.turn_on("BLUE").await;
        let id = desk.bring("OLD").await;
        desk.work();
        desk.is_old(&id);
        desk.typed_all(0);
        let path = format!("places/{place}");
        let check = async || {
            desk.does(&format!("{path}/check"), json!({})).await;
            desk.work();
        };
        let ours = blue.join("solstone-archive");
        if !was_whole {
            std::fs::remove_dir_all(ours.join("pieces")).unwrap();
            check().await;
            let shown = desk.bundle(&id).await["places"][0].clone();
            assert_eq!(shown["unreadable"], 1, "{shown}");
        }
        assert!(desk.read(&path).await.get("why").is_none());
        let stars = desk.read("now").await["stars"].clone();
        assert_eq!(stars, if was_whole { 2 } else { 0 });

        std::fs::remove_dir_all(&ours).unwrap();
        if is_folder_there {
            std::fs::create_dir(&ours).unwrap();
        }
        if by_a_save {
            desk.plug_in("PHONE", &[("b.txt", "b")]);
            let other = desk.bring("PHONE").await;
            desk.work();
            assert_eq!(desk.bundle(&other).await["needs_you"], "plug_in_place");
        } else {
            check().await;
        }
        let shown = desk.read(&path).await;
        assert_eq!(
            (&shown["there"], &shown["why"]),
            (&json!(false), &json!("another")),
            "{shown}"
        );
        assert!(shown.get("checked").is_none(), "{shown}");
        let found = &shown["found"];
        assert!(
            found["unreadable"] == json!([]) && found.get("at").is_none(),
            "{shown}"
        );
        let now = desk.read("now").await;
        let part = &now["bar"]["parts"][0];
        assert_eq!(
            (&now["stars"], &now["reason"]["code"], &now["next"]["do"]),
            (&json!(0), &json!("not_checked"), &json!("plug_in")),
            "{now}"
        );
        assert!(part["fresh"] == 0 && part["red"] == 1, "{part}");
        assert!(part.get("checked").is_none(), "{part}");
        let bundle = desk.bundle(&id).await;
        let copy = &bundle["places"][0];
        assert_eq!(
            (&copy["tone"], &bundle["stars"]),
            (&json!("red"), &json!(0))
        );
        assert!(copy.get("unreadable").is_none() && copy.get("checked").is_none());
        // Somebody pulls it out, and then it just isn't there.
        desk.pull_out(&blue);
        assert!(desk.read(&path).await.get("why").is_none());
    }
}

/// Somebody who only wants to import a file finds out too.
#[tokio::test]
async fn an_import_from_an_emptied_drive() {
    let desk = Desk::new();
    let blue = desk.plug_in("BLUE", &[]);
    desk.plug_in("OLD", &[("dates.ics", CALENDAR)]);
    let place = desk.turn_on("BLUE").await;
    let id = desk.bring("OLD").await;
    desk.work();
    desk.is_old(&id);
    desk.typed_all(0);
    assert_eq!(desk.read("now").await["stars"], 2);
    std::fs::remove_dir_all(blue.join("solstone-archive")).unwrap();
    let parts = desk.read(&format!("bundles/{id}/parts")).await;
    let files = json!({"files": [parts["parts"][0]["file"]]});
    desk.does(&format!("bundles/{id}/import"), files).await;
    desk.work();
    let last = &desk.bundle(&id).await["last"];
    assert_eq!(last["code"], "place_is_another", "{last}");
    let shown = desk.read(&format!("places/{place}")).await;
    assert_eq!(
        (&shown["there"], &shown["why"]),
        (&json!(false), &json!("another")),
        "{shown}"
    );
    let now = desk.read("now").await;
    assert_eq!(
        (&now["stars"], &now["reason"]["code"]),
        (&json!(0), &json!("not_checked")),
        "{now}"
    );
}

/// It's dying, and that isn't the same as that it's empty.
#[cfg(unix)]
#[tokio::test]
async fn a_drive_that_cant_be_read() {
    use std::os::unix::fs::PermissionsExt;
    let desk = Desk::new();
    let blue = desk.plug_in("BLUE", &[]);
    desk.plug_in("OLD", &[("a.txt", "a")]);
    let place = desk.turn_on("BLUE").await;
    let id = desk.bring("OLD").await;
    desk.work();
    let ours = blue.join("solstone-archive");
    let may = |mode| std::fs::set_permissions(&ours, PermissionsExt::from_mode(mode)).unwrap();
    may(0o000);
    let path = format!("places/{place}");
    desk.does(&format!("{path}/check"), json!({})).await;
    desk.work();
    let shown = desk.read(&path).await;
    may(0o755);
    assert_eq!(shown["there"], false, "{shown}");
    assert!(shown.get("why").is_none(), "{shown}");
    assert_eq!(desk.bundle(&id).await["places"][0]["tone"], "fresh");
}

/// The part comes from another drive than the rest, and it's asked for twice.
#[tokio::test]
async fn the_missing_part_turns_up() {
    let part = |number| format!("takeout-20261230T010203Z-00{number}.zip");
    for is_found in [true, false] {
        let desk = Desk::new();
        desk.plug_in("BLUE", &[]);
        desk.turn_on("BLUE").await;
        let old = desk.plug_in("OLD", &[(&part(1), "1"), (&part(3), "3")]);
        let stick = desk.plug_in("STICK", &[(&part(2), "2"), ("else.zip", "e")]);
        let at = |path: std::path::PathBuf| path.to_str().unwrap().to_owned();
        let paths = json!({"paths": [at(old.join(part(1))), at(old.join(part(3)))]});
        let id = desk.does("bundles", paths).await["id"].clone();
        let of = |what: &str| format!("bundles/{}/{what}", id.as_str().unwrap());
        desk.work();
        let bundle = desk.bundle(id.as_str().unwrap()).await;
        assert_eq!(bundle["needs_you"], "missing_part", "{bundle}");
        let more = json!({"paths": [at(stick.join(part(2)))]});
        let new = match is_found {
            true => desk.does(&of("add_part"), more.clone()).await,
            false => desk.does(&of("go_on_without"), json!({})).await,
        };
        // Once more is the same wish, and another one has to wait.
        let (same, other) = match is_found {
            true => ((of("add_part"), more), (of("go_on_without"), json!({}))),
            false => ((of("go_on_without"), json!({})), (of("add_part"), more)),
        };
        assert_eq!(desk.does(&same.0, same.1).await, new);
        desk.refuses(&other.0, other.1, 409, "not_now").await;
        desk.work();
        let bundle = desk.bundle(new["id"].as_str().unwrap()).await;
        assert_eq!(
            (&bundle["state"], &bundle["files"]),
            (&json!("in_archive"), &json!(if is_found { 3 } else { 2 })),
            "{bundle}"
        );
        let without = (!is_found).then(|| part(2));
        assert_eq!(bundle["without_parts"], json!(Vec::from_iter(without)));
        assert_eq!(desk.get(&of("parts")).await.0, 404);
    }
}

/// A wrong pick can wait behind a save that takes days. It has a name until
/// then, and it can be taken back at once.
#[tokio::test]
async fn while_it_waits_for_its_turn() {
    let desk = Desk::new();
    desk.plug_in("BLUE", &[]);
    desk.plug_in("OLD", &[("a.txt", "a")]);
    desk.turn_on("BLUE").await;
    let id = desk.bring("OLD").await;
    let of = |what: &str| format!("bundles/{id}/{what}");
    assert_eq!(desk.bundle(&id).await["state"], "queued");
    for what in ["try_again", "start_over", "go_on_without"] {
        desk.refuses(&of(what), json!({}), 409, "not_now").await;
    }
    let left = json!({"left": "0000"});
    desk.refuses(&of("finish_without"), left, 409, "not_now")
        .await;
    let more = desk.home().join("more.txt");
    crate::kit::put(&desk.home(), &[("more.txt", "m")]);
    let more = json!({"paths": [more.to_str().unwrap()]});
    desk.refuses(&of("add_part"), more, 409, "not_now").await;
    desk.does(&of("name"), json!({"name": "the wrong one"}))
        .await;
    desk.does(&of("seen"), json!({})).await;
    let bundle = desk.bundle(&id).await;
    assert_eq!(
        (&bundle["state"], &bundle["name"]),
        (&json!("queued"), &json!("the wrong one"))
    );
    desk.does(&of("stop"), json!({})).await;
    assert_eq!(desk.bundle(&id).await["stopping"], true);
    desk.work();
    assert_eq!(desk.get(&format!("bundles/{id}")).await.0, 404);
    assert_eq!(each(&desk.read("bundles").await["bundles"], "id"), [""; 0]);
}

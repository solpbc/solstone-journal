// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What a page asks for, from the first drive to taking a bundle out again. The
//! work in the background is done in between, where a test says so.

use std::fs;
use std::sync::atomic::Ordering;

use axum::http::Method;
use serde_json::{Value, json};

mod another;
mod key;
mod kit;
mod lost;
mod new_key;
mod out;
mod password;
mod picking;
mod waiting;

use kit::{Desk, each};

/// Everything a page goes through once, with the answers it draws.
#[tokio::test]
async fn from_no_drive_to_finding_a_word() {
    let desk = Desk::new();
    let now = desk.read("now").await;
    let first = json!({"archive": "can_turn_on", "key": {"state": "untested"}});
    assert_eq!(now, first);
    assert_eq!(desk.read("places/new").await, json!({"state": "none"}));
    assert_eq!(desk.get("bundles").await.0, 404);

    desk.plug_in("BLUE", &[]);
    desk.plug_in(
        "OLD",
        &[("letters/ferry.txt", "about the ferry"), ("b.txt", "b")],
    );
    let blue = desk.number_of("BLUE").await;
    let pick = json!({"drive": blue, "kind": "external", "name": "blue  drive"});
    let tried = desk.does("places", pick).await["try"].clone();
    assert_eq!(desk.begun.load(Ordering::Relaxed), 1);
    let working = desk.read("places/new").await;
    let expected = json!({
        "state": "working", "try": tried, "name": "blue drive", "kind": "external",
        "drive": blue, "steps": [],
    });
    assert_eq!(working, expected);
    desk.work();
    let done = desk.read("places/new").await;
    assert_eq!(done["state"], "done");
    assert_eq!(
        each(&done["steps"], "step"),
        ["wrote", "read_back", "matched"]
    );
    let place = done["place"].as_str().unwrap();
    let now = desk.read("now").await;
    assert_eq!(
        (&now["archive"], &now["bundles"]),
        (&json!("on"), &json!(0))
    );
    assert_eq!(now["next"], json!({"do": "test_key"}));
    assert_eq!(now["bar"]["parts"][0]["name"], "blue drive");
    assert!(now.get("stars").is_none() && now.get("waiting").is_none());

    let old = json!({"drive": desk.number_of("OLD").await});
    let look = desk.read_with("look", old.clone()).await;
    assert_eq!(
        (&look["files"], &look["what"]),
        // These drives are only folders, and that's what the computer sees.
        (&json!(2), &json!("folder"))
    );
    assert_eq!(look["room"]["fits"], true);
    assert!(look.get("already").is_none());
    let id = desk.does("bundles", old.clone()).await["id"].clone();
    let id = id.as_str().unwrap();
    let row = desk.bundle(id).await;
    assert_eq!(
        (&row["state"], &row["name"]),
        (&json!("queued"), &json!("OLD"))
    );
    desk.work();

    let row = desk.bundle(id).await;
    assert_eq!(
        (&row["state"], &row["files"]),
        (&json!("in_archive"), &json!(2))
    );
    assert_eq!(
        row["original"],
        json!({"is": "keep", "why": "key_untested"})
    );
    let on = &row["places"][0];
    assert_eq!(
        (&on["place"], &on["state"], &on["tone"]),
        (&json!(place), &json!("saved"), &json!("fresh"))
    );
    assert_eq!(desk.read_with("look", old).await["already"], id);
    let now = desk.read("now").await;
    assert!(now.get("stars").is_none(), "{now}");
    let waiting = &now["waiting"];
    assert_eq!(
        (&waiting["count"], &waiting["saved"]["count"]),
        (&json!(1), &json!(1))
    );
    assert_eq!(waiting["first"]["place_has_it"], true);

    let top = desk.read(&format!("bundles/{id}/files")).await;
    assert_eq!(each(&top["entries"], "name"), ["letters", "b.txt"]);
    let open = top["entries"][0]["open"].as_str().unwrap();
    let inside = desk.read(&format!("bundles/{id}/files?in={open}")).await;
    assert_eq!(each(&inside["entries"], "name"), ["ferry.txt"]);
    assert_eq!(inside["in"][0]["open"], open);
    let coming = desk.does(
        "bundles",
        json!({"drive": desk.number_of("OLD").await, "again": true}),
    );
    let coming = coming.await["id"].as_str().unwrap().to_owned();
    for (of, status, code) in [
        (coming.as_str(), 409, "not_saved_yet"),
        ("nobody", 404, "no_such_bundle"),
    ] {
        let (said, no) = desk.get(&format!("search?q=ferry&bundle={of}")).await;
        assert_eq!((said, &no["reason_code"]), (status, &json!(code)));
    }
    desk.does(&format!("bundles/{coming}/stop"), json!({}))
        .await;
    desk.work();
    let hits = desk.read("search?q=ferry").await;
    assert_eq!(hits["hits"].as_array().unwrap().len(), 1);
    let file = &hits["hits"][0]["id"];
    assert_eq!(hits["names"], json!({id: "OLD"}));
    let about = desk.read(&format!("bundles/{id}/files/{file}")).await;
    assert_eq!(about["text"], "about the ferry");
    assert_eq!(about["path"], json!(["letters/ferry.txt"]));
    assert_eq!(
        (&about["name"], &about["preview"], &about["in"]),
        (&json!("ferry.txt"), &json!(false), &inside["in"])
    );
    assert_eq!(about["in"][0]["what"], "folder");
    assert!(about.get("found").is_none() && about.get("text_more").is_none());
    // Everything of one kind, without a word.
    let hits = desk
        .read(&format!("search?bundle={id}&kind=document"))
        .await;
    let paths: Vec<_> = hits["hits"].as_array().unwrap().iter().collect();
    assert_eq!(paths.len(), 2);
    assert!(paths.iter().all(|hit| hit["what"] == "file"), "{hits}");
    let none = desk.read("search?q=nowhere").await;
    assert!(none.get("names").is_none(), "{none}");
    assert_eq!(
        desk.bytes(&format!("bundles/{id}/files/{file}/preview"))
            .await
            .0,
        404
    );
    assert_eq!(desk.read("shared").await["pairs"], json!([]));
    assert_eq!(desk.read(&format!("bundles/{id}/copies")).await["files"], 0);
    assert_eq!(
        desk.read(&format!("bundles/{id}/left")).await,
        json!({"left": []})
    );
}

#[tokio::test]
async fn a_bundle_goes_to_the_trash_and_takes_its_name_along() {
    let desk = Desk::new();
    desk.plug_in("BLUE", &[]);
    desk.plug_in("OLD", &[("a.txt", "a")]);
    let place = desk.turn_on("BLUE").await;
    let id = desk.bring("OLD").await;
    let path = format!("bundles/{id}/remove");
    desk.refuses(&path, json!({}), 409, "not_saved").await;
    desk.work();
    desk.does(
        &format!("bundles/{id}/name"),
        json!({"name": "the old one"}),
    )
    .await;
    assert_eq!(desk.bundle(&id).await["name"], "the old one");
    // The drive gets that name too, with nothing else to do there.
    let blue = desk.home().parent().unwrap().join("drives/BLUE");
    desk.work();
    assert!(blue.join("solstone-archive/names.age").is_file());
    let before = desk.read(&path).await;
    assert_eq!(before["places"], json!([place]));
    assert_eq!(
        (&before["frees"], &before["imports_stay"]),
        (&json!(1), &json!(0))
    );
    assert!(before["erased_at"].is_string());
    desk.does(&path, json!({})).await;
    desk.does(&path, json!({})).await;
    assert_eq!(desk.workspace().asks().unwrap().len(), 1);
    assert_eq!(desk.bundle(&id).await["removing"], true);
    desk.work();
    let (status, answer) = desk.get(&format!("bundles/{id}")).await;
    assert_eq!(
        (status, &answer["reason_code"]),
        (404, &json!("no_such_bundle"))
    );
    assert_eq!(desk.read("bundles").await["counts"]["all"], 0);
}

/// Every device that's linked is the owner's, and none of them is asked for
/// more or told less than the journal's own computer.
#[tokio::test]
async fn it_works_the_same_from_every_device() {
    let desk = Desk::new();
    desk.plug_in("BLUE", &[]);
    desk.plug_in("OLD", &[("a.txt", "a")]);
    let drive = desk.number_of("BLUE").await;
    let pick = json!({"drive": drive, "kind": "external"});
    assert_eq!(desk.on_a_phone(Method::POST, "places", pick).await.0, 202);
    desk.work();
    let place = desk.read("places/new").await["place"].clone();
    let place = place.as_str().unwrap();
    let id = desk.bring("OLD").await;
    desk.work();
    kit::put(&desk.home(), &[("b/b.txt", "b")]);
    let path = desk.home().join("b").to_str().unwrap().to_owned();
    let file = desk.read(&format!("bundles/{id}/files")).await["entries"][0]["id"].clone();
    for route in [
        "now".to_owned(),
        "drives".to_owned(),
        "places".to_owned(),
        "places/new".to_owned(),
        format!("places/{place}"),
        "key/test".to_owned(),
        "browse".to_owned(),
        format!("browse?at={path}"),
        "bundles".to_owned(),
        format!("bundles/{id}"),
        format!("bundles/{id}/left"),
        format!("bundles/{id}/unreadable?place={place}"),
        format!("bundles/{id}/files"),
        format!("bundles/{id}/files/{file}"),
        format!("bundles/{id}/copies"),
        format!("bundles/{id}/parts"),
        format!("bundles/{id}/remove"),
        "search?q=a".to_owned(),
        "shared".to_owned(),
    ] {
        let here = desk.get(&route).await;
        let afar = desk.on_a_phone(Method::GET, &route, Value::Null).await;
        assert_eq!(here.0, 200, "{route}: {}", here.1);
        assert_eq!(here, afar, "{route}");
    }
    let paths = json!({"paths": [path]});
    let look = desk.on_a_phone(Method::POST, "look", paths.clone()).await;
    assert_eq!((look.0, &look.1["files"]), (200, &json!(1)));
    let taken = desk.on_a_phone(Method::POST, "bundles", paths).await;
    let taken = (taken.0, taken.1["id"].as_str().unwrap().to_owned());
    assert_eq!(taken.0, 202);
    for (route, body) in [
        (format!("bundles/{}/name", taken.1), json!({"name": "b"})),
        (format!("bundles/{}/seen", taken.1), json!({})),
        (format!("bundles/{}/stop", taken.1), json!({})),
        (format!("bundles/{id}/remove"), json!({})),
        (format!("places/{place}/name"), json!({"name": "shelf"})),
        (format!("places/{place}/check"), json!({})),
        (format!("places/{place}/stop"), json!({})),
        (format!("places/{place}/lost"), json!({})),
        ("off".to_owned(), json!({})),
    ] {
        let (status, answer) = desk.on_a_phone(Method::POST, &route, body).await;
        assert_eq!(status, 202, "{route}: {answer}");
    }
}

/// Something that can't be read as a question gets an answer like all others.
#[tokio::test]
async fn a_question_that_makes_no_sense() {
    let desk = Desk::new();
    desk.plug_in("BLUE", &[]);
    desk.turn_on("BLUE").await;
    for route in [
        "bundles?limit=many",
        "bundles?after=-1",
        "browse?after=x",
        "search?limit=x",
        "bundles/0123/files/first",
        "bundles/%FF",
    ] {
        let (status, answer) = desk.get(route).await;
        let refused = json!({"success": false, "reason_code": "invalid_request"});
        assert_eq!((status, answer), (400, refused), "{route}");
    }
}

#[tokio::test]
async fn without_a_recovery_key_nothing_goes_on_a_drive() {
    let desk = Desk::without_a_key();
    desk.plug_in("BLUE", &[]);
    assert_eq!(desk.read("now").await["key"], json!({"state": "none"}));
    let pick = json!({"drive": desk.number_of("BLUE").await, "kind": "external"});
    desk.refuses("places", pick, 409, "no_recovery_key").await;
    assert_eq!(desk.begun.load(Ordering::Relaxed), 0);
}

/// Before there's a place, most of it isn't there.
#[tokio::test]
async fn what_answers_before_archive_is_on() {
    let desk = Desk::new();
    for route in ["now", "drives", "places", "places/new"] {
        desk.read(route).await;
    }
    for route in [
        "bundles",
        "browse",
        "search?q=a",
        "shared",
        "bundles/0123/parts",
    ] {
        let (status, answer) = desk.get(route).await;
        assert_eq!(
            (status, &answer["reason_code"]),
            (404, &json!("not_on")),
            "{route}"
        );
    }
    for route in ["off", "look", "bundles", "bundles/0123/stop"] {
        desk.refuses(route, json!({"drive": "d1"}), 404, "not_on")
            .await;
    }
    let (status, text) = desk.bytes("key/instructions").await;
    assert_eq!(status, 200);
    assert!(std::str::from_utf8(&text).unwrap().contains("age"));
}

#[tokio::test]
async fn off_and_on_again_with_the_same_drive() {
    let desk = Desk::new();
    let blue = desk.plug_in("BLUE", &[]);
    desk.plug_in("OLD", &[("a.txt", "a")]);
    desk.plug_in("RED", &[]);
    let place = desk.turn_on("BLUE").await;
    let id = desk.bring("OLD").await;
    desk.work();
    desk.does("off", json!({})).await;
    desk.work();
    assert_eq!(desk.read("now").await["archive"], "can_turn_on");
    assert!(blue.join("solstone-archive").exists());
    let drives = desk.read("drives").await;
    let ours = drives["drives"].as_array().unwrap().iter();
    let mut ours = ours.filter(|drive| drive["name"] == "BLUE");
    let ours = ours.next().unwrap();
    assert_eq!(ours["already"], *place, "{ours}");
    assert!(ours.get("source_refused").is_none(), "{ours}");
    assert_eq!(desk.turn_on("BLUE").await, place);
    assert_eq!(desk.bundle(&id).await["state"], "in_archive");

    // Something is saved on that one now.
    let red = desk.number_of("RED").await;
    desk.does("places", json!({"drive": red, "kind": "external"}))
        .await;
    desk.work();
    let newest = desk.read("places/new").await;
    assert_eq!(
        (&newest["state"], &newest["code"]),
        (&json!("failed"), &json!("place_in_use"))
    );
    assert_eq!(newest["steps"], json!([]));
    assert_eq!(desk.read("now").await["archive"], "on");
    let _ = fs::metadata(&blue).unwrap();
}

#[tokio::test]
async fn a_wrong_pick_gives_way_while_nothing_is_saved_there() {
    let desk = Desk::new();
    let blue = desk.plug_in("BLUE", &[]);
    desk.plug_in("RED", &[]);
    let first = desk.turn_on("BLUE").await;
    let second = desk.turn_on("RED").await;
    assert_ne!(first, second);
    let places = desk.read("places").await;
    assert_eq!(each(&places["places"], "name"), ["RED"]);
    assert!(!blue.join("solstone-archive").exists());
}

/// What the journal has on record about it can't be read any more.
#[tokio::test]
async fn a_bundle_whose_record_is_damaged() {
    let desk = Desk::new();
    desk.plug_in("BLUE", &[]);
    desk.plug_in("OLD", &[("a.txt", "a")]);
    desk.turn_on("BLUE").await;
    let id = desk.bring("OLD").await;
    desk.work();
    let record = desk.journal().join("bundles").join(&id).join("bundle.json");
    fs::write(record, "{").unwrap();
    // What the owner was shown when they picked it isn't in there.
    let shown = json!({"id": id, "name": "OLD", "state": "damaged"});
    assert_eq!(desk.bundle(&id).await, shown);
    let all = desk.read("bundles").await;
    assert_eq!(
        (&all["no_record"], &all["bundles"]),
        (&json!([shown]), &json!([]))
    );
    let (status, answer) = desk.get(&format!("bundles/{id}/files")).await;
    assert_eq!((status, &answer["reason_code"]), (409, &json!("damaged")));
}

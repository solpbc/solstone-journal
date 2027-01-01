// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Taking things out into a folder of the owner's.

use std::fs;

use axum::http::Method;
use serde_json::{Value, json};

use crate::kit::Desk;

const PLAIN: &[u8] =
    include_bytes!("../../../solstone-core-bundles/tests/listing/fixtures/plain.zip");

impl Desk {
    /// Archive with one bundle in it, and a drive with nothing on it to take
    /// things out to.
    async fn with_something_in_it(&self) -> String {
        self.plug_in("BLUE", &[]);
        self.plug_in(
            "PHONE",
            &[("a.txt", "a"), ("more/b.txt", "bb"), ("z.txt", "zzz")],
        );
        self.plug_in("EMPTY", &[]);
        self.turn_on("BLUE").await;
        let id = self.bring("PHONE").await;
        self.work();
        id
    }

    /// The only one there is.
    async fn only_out(&self) -> Value {
        let all = self.read("out").await;
        let all = all["out"].as_array().unwrap();
        assert_eq!(all.len(), 1, "{all:?}");
        all[0].clone()
    }

    async fn takes_out(&self, what: Value, drive: &str) -> String {
        let mut wanted = what;
        wanted["drive"] = self.number_of(drive).await.into();
        let out = self.does("out", wanted).await;
        out["id"].as_str().unwrap().to_owned()
    }
}

#[tokio::test]
async fn a_bundle_from_the_page_to_the_folder() {
    let desk = Desk::new();
    let id = desk.with_something_in_it().await;
    let empty = desk.home().parent().unwrap().join("drives/EMPTY");
    assert_eq!(desk.read("out").await, json!({"out": []}));
    let what = json!({"bundle": id, "drive": desk.number_of("EMPTY").await});
    let look = desk.read_with("out/look", what.clone()).await;
    assert_eq!(
        (
            &look["name"],
            &look["files"],
            &look["bytes"],
            &look["bundles"]
        ),
        (&json!("PHONE"), &json!(3), &json!(6), &json!(1)),
        "{look}"
    );
    assert_eq!(look["room"]["fits"], true, "{look}");
    assert!(look.get("away").is_none() && look.get("quiet").is_none());
    // Without a folder, it's only what it comes to.
    let look = desk.read_with("out/look", json!({"bundle": id})).await;
    assert!(look.get("room").is_none(), "{look}");

    let out = desk.does("out", what.clone()).await;
    // Once more is the same wish.
    assert_eq!(desk.does("out", what).await, out);
    let queued = desk.only_out().await;
    assert_eq!(
        (&queued["id"], &queued["state"], &queued["what"]),
        (&out["id"], &json!("queued"), &json!("bundle")),
        "{queued}"
    );
    assert_eq!(queued["to"]["path"], *empty.to_str().unwrap());
    desk.work();
    let done = desk.only_out().await;
    assert_eq!(
        (&done["state"], &done["name"], &done["renamed"]),
        (&json!("done"), &json!("PHONE"), &json!(0)),
        "{done}"
    );
    assert_eq!(done["done"], json!({"files": 3, "bytes": 6}));
    assert_eq!(
        done["missing"],
        json!({"files": 0, "folders": 0, "links": 0})
    );
    assert!(done.get("part").is_none() && done.get("left").is_none());
    let read = |path: &str| fs::read_to_string(empty.join("PHONE").join(path)).unwrap();
    assert_eq!(
        (read("a.txt"), read("more/b.txt")),
        ("a".into(), "bb".into())
    );
    assert!(desk.read("now").await.get("out").is_none());
    let of = |what: &str| format!("out/{}/{what}", out["id"].as_str().unwrap());
    assert_eq!(desk.read(&of("missing")).await["missing"], json!([]));
    assert_eq!(desk.read(&of("renamed")).await["renamed"], json!([]));
    desk.refuses(&of("finish"), json!({}), 409, "not_now").await;
    desk.does(&of("seen"), json!({})).await;
    assert_eq!(desk.read("out").await, json!({"out": []}));
    desk.work();
    desk.refuses(&of("seen"), json!({}), 404, "no_such_out")
        .await;
}

#[tokio::test]
async fn one_file_and_everything() {
    let desk = Desk::new();
    let id = desk.with_something_in_it().await;
    let drives = desk.home().parent().unwrap().join("drives");
    let files = desk.read(&format!("bundles/{id}/files")).await;
    let a = files["entries"].as_array().unwrap().iter();
    let a = a.clone().find(|file| file["name"] == "a.txt").unwrap();
    let one = json!({"bundle": id, "file": a["id"]});
    let look = desk.read_with("out/look", one.clone()).await;
    assert_eq!(
        (&look["name"], &look["files"]),
        (&json!("a.txt"), &json!(1))
    );
    desk.takes_out(one, "EMPTY").await;
    desk.work();
    assert_eq!(fs::read(drives.join("EMPTY/a.txt")).unwrap(), b"a");

    desk.plug_in("LATER", &[("c.txt", "c")]);
    desk.bring("LATER").await;
    let everything = json!({"everything": true});
    let look = desk.read_with("out/look", everything.clone()).await;
    assert_eq!((&look["bundles"], &look["files"]), (&json!(1), &json!(3)));
    assert_eq!(look["not_in"][0]["why"], "on_its_way", "{look}");
    let out = desk.takes_out(everything, "EMPTY").await;
    desk.work();
    let all = desk.read("out").await;
    let all = all["out"].as_array().unwrap();
    // Newest first.
    assert_eq!((all.len(), &all[0]["id"]), (2, &json!(out)));
    assert_eq!(all[0]["not_in"], look["not_in"]);
    let folder = drives.join("EMPTY").join(all[0]["name"].as_str().unwrap());
    assert!(folder.join("PHONE/z.txt").exists());
    let text = fs::read_to_string(folder.join("missing.txt")).unwrap();
    assert!(text.contains("LATER"), "{text}");
}

/// Nobody can tell what's in one whose record is damaged, so it stays behind.
#[tokio::test]
async fn everything_but_a_damaged_one() {
    let desk = Desk::new();
    let damaged = desk.with_something_in_it().await;
    desk.plug_in("LATER", &[("c.txt", "c")]);
    desk.bring("LATER").await;
    desk.work();
    let record = desk.journal().join("bundles").join(&damaged);
    fs::write(record.join("batches/1/batch.json"), "junk").unwrap();
    let everything = json!({"everything": true});
    let look = desk.read_with("out/look", everything.clone()).await;
    assert_eq!((&look["bundles"], &look["files"]), (&json!(1), &json!(1)));
    let not_in = &look["not_in"][0];
    assert_eq!(not_in["why"], "damaged", "{look}");
    desk.takes_out(everything, "EMPTY").await;
    desk.work();
    let out = desk.only_out().await;
    assert_eq!(
        (&out["state"], &out["not_in"][0]),
        (&json!("done"), not_in),
        "{out}"
    );
}

/// Everything that was only on a lost drive, once it's plugged in again.
#[tokio::test]
async fn from_a_lost_drive() {
    let desk = Desk::new();
    let id = desk.with_something_in_it().await;
    let drives = desk.home().parent().unwrap().join("drives");
    let blue = drives.join("BLUE");
    let is_a_place = async |on: &str| {
        let to = json!({"everything": true, "drive": desk.number_of(on).await});
        desk.read_with("out/look", to).await.get("a_place").cloned()
    };
    assert_eq!(is_a_place("BLUE").await, Some(json!(true)));
    let place = desk.read("places").await["places"][0]["id"].clone();
    let place = place.as_str().unwrap();
    let what = json!({"lost": place});
    desk.refuses("out/look", what.clone(), 409, "not_lost")
        .await;
    desk.pull_out(&blue);
    desk.does(&format!("places/{place}/lost"), json!({})).await;
    desk.work();
    let look = desk.read_with("out/look", what.clone()).await;
    assert_eq!((&look["files"], &look["away"]), (&json!(3), &json!(place)));
    let mut to = what.clone();
    to["drive"] = desk.number_of("EMPTY").await.into();
    desk.refuses("out", to, 409, "place_gone").await;
    // Nothing else is in the archive, so there's nothing to take out with the
    // rest, and the owner hears why.
    let everything = json!({"everything": true});
    let look = desk.read_with("out/look", everything.clone()).await;
    assert_eq!(
        (&look["bundles"], &look["not_in"]),
        (
            &json!(0),
            &json!([{"name": "PHONE", "why": "only_on_lost", "place": "BLUE"}])
        ),
        "{look}"
    );
    let mut to = everything.clone();
    to["drive"] = desk.number_of("EMPTY").await.into();
    desk.refuses("out", to, 409, "nothing_to_take_out").await;
    desk.plug_in_again(&blue);
    // It's still the lost one, and nothing is brought in from there.
    assert_eq!(is_a_place("BLUE").await, Some(json!(true)));
    assert_eq!(is_a_place("EMPTY").await, None);
    desk.takes_out(what, "EMPTY").await;
    assert!(desk.only_out().await.get("instead_of").is_none());
    desk.work();
    let out = desk.only_out().await;
    assert_eq!(
        (&out["state"], &out["what"], &out["instead_of"]),
        (&json!("done"), &json!("lost"), &json!([id])),
        "{out}"
    );
    let folder = drives.join("EMPTY").join(out["name"].as_str().unwrap());
    assert!(folder.join("PHONE/more/b.txt").exists());
    // That's all it takes to bring it in again, and only once.
    desk.plug_in("RED", &[]);
    desk.turn_on("RED").await;
    let all = json!({"paths": [folder], "instead_of": out["instead_of"]});
    desk.does("bundles", all).await;
    assert_eq!(desk.only_out().await["instead_of"], json!([]));
}

/// The drive goes before anything of it came out, and the owner doesn't wait.
/// Then there's nothing to bring in for it.
#[tokio::test]
async fn nothing_from_a_lost_drive() {
    let desk = Desk::new();
    desk.with_something_in_it().await;
    let blue = desk.home().parent().unwrap().join("drives/BLUE");
    let place = desk.read("places").await["places"][0]["id"].clone();
    let lost = format!("places/{}/lost", place.as_str().unwrap());
    desk.does(&lost, json!({})).await;
    desk.work();
    let out = desk.takes_out(json!({"lost": place}), "EMPTY").await;
    desk.pull_out(&blue);
    desk.work();
    desk.does(&format!("out/{out}/finish"), json!({})).await;
    desk.work();
    let done = desk.only_out().await;
    assert_eq!(
        (&done["state"], &done["missing"]["files"]),
        (&json!("done"), &json!(3)),
        "{done}"
    );
    assert_eq!(done["instead_of"], json!([]), "{done}");
}

/// Somebody moved what was there so far. Its drive is still plugged in, so
/// that's not what the owner has to do.
#[tokio::test]
async fn only_our_folder_is_gone() {
    let desk = Desk::new();
    let id = desk.with_something_in_it().await;
    let drives = desk.home().parent().unwrap().join("drives");
    let out = desk.takes_out(json!({"bundle": id}), "EMPTY").await;
    desk.pull_out(&drives.join("BLUE"));
    desk.work();
    let waits = desk.only_out().await;
    assert_eq!(waits["waits"]["why"], "plug_in_place");
    let part = waits["part"].as_str().expect("what came out so far");
    let (part, away) = (drives.join("EMPTY").join(part), drives.join("away"));
    fs::rename(&part, &away).unwrap();
    desk.plug_in_again(&drives.join("BLUE"));
    desk.work();
    // Putting it back changes nothing until the owner tries again.
    for is_back in [false, true] {
        if is_back {
            fs::rename(&away, &part).unwrap();
            desk.work();
        }
        for waits in [
            desk.only_out().await["waits"].take(),
            desk.read("now").await["out"].take(),
        ] {
            assert_eq!(
                (&waits["why"], &waits["there"]),
                (&json!("plug_in_target"), &json!(true)),
                "{is_back} {waits}"
            );
        }
    }
    // And no drive is asked for that.
    desk.drives.are_quiet(true);
    assert_eq!(desk.read("now").await["out"]["there"], true);
    desk.drives.are_quiet(false);
    desk.does(&format!("out/{out}/try_again"), json!({})).await;
    desk.work();
    assert_eq!(desk.only_out().await["state"], "done");
}

/// The right one goes on by itself, and another one in its place isn't it.
#[tokio::test]
async fn the_drive_it_goes_to_isnt_there() {
    let desk = Desk::new();
    let id = desk.with_something_in_it().await;
    let drives = desk.home().parent().unwrap().join("drives");
    let (blue, empty) = (drives.join("BLUE"), drives.join("EMPTY"));
    desk.calls(&empty, "the right one");
    desk.takes_out(json!({"bundle": id}), "EMPTY").await;
    desk.pull_out(&blue);
    desk.work();
    desk.pull_out(&empty);
    desk.plug_in_again(&blue);
    desk.work();
    let waits = async || {
        let waits = desk.only_out().await["waits"].take();
        assert_eq!(waits["why"], "plug_in_target", "{waits}");
        assert!(waits.get("there").is_none(), "{waits}");
    };
    waits().await;
    desk.plug_in_again(&empty);
    waits().await;
    // That was short, and now there's another one in its place.
    desk.pull_out(&empty);
    waits().await;
    desk.plug_in("EMPTY", &[]);
    waits().await;
    desk.work();
    waits().await;
}

/// What was stopped goes from where it was going, also when everything is
/// turned off right after that.
#[tokio::test]
async fn stopped_and_then_off() {
    let desk = Desk::new();
    let id = desk.with_something_in_it().await;
    let drives = desk.home().parent().unwrap().join("drives");
    let out = desk.takes_out(json!({"bundle": id}), "EMPTY").await;
    desk.pull_out(&drives.join("BLUE"));
    desk.work();
    let waits = desk.only_out().await;
    let part = waits["part"].as_str().expect("what came out so far");
    let part = drives.join("EMPTY").join(part);
    assert!(part.exists(), "{waits}");
    desk.does(&format!("out/{out}/stop"), json!({})).await;
    desk.does("off", json!({})).await;
    desk.work();
    assert_eq!(desk.read("now").await["archive"], "can_turn_on");
    assert!(!part.exists());
}

/// It isn't looked for, and nothing says that it waits. It's all still there
/// when Archive is on again.
#[tokio::test]
async fn while_it_is_off() {
    let desk = Desk::new();
    let id = desk.with_something_in_it().await;
    let empty = desk.home().parent().unwrap().join("drives/EMPTY");
    desk.takes_out(json!({"bundle": id}), "EMPTY").await;
    desk.does("off", json!({})).await;
    desk.work();
    desk.work();
    assert_eq!(desk.read("now").await["archive"], "can_turn_on");
    assert!(!empty.join("PHONE").exists());
    desk.turn_on("BLUE").await;
    desk.work();
    let out = desk.only_out().await;
    assert_eq!(out["state"], "done", "{out}");
    let folder = empty.join(out["name"].as_str().unwrap());
    assert!(folder.join("more/b.txt").exists(), "{out}");
}

#[tokio::test]
async fn what_waits_for_the_owner() {
    let desk = Desk::new();
    let id = desk.with_something_in_it().await;
    let drives = desk.home().parent().unwrap().join("drives");
    let (blue, empty) = (drives.join("BLUE"), drives.join("EMPTY"));
    let out = desk.takes_out(json!({"bundle": id}), "EMPTY").await;
    desk.pull_out(&blue);
    desk.work();
    let waits = desk.only_out().await;
    assert_eq!(
        (&waits["state"], &waits["waits"]["why"]),
        (&json!("waits"), &json!("plug_in_place")),
        "{waits}"
    );
    assert_eq!(waits["waits"]["can"], json!(["try_again", "finish"]));
    let now = desk.read("now").await;
    let place = desk.read("places").await["places"][0]["id"].take();
    let name = waits["name"].clone();
    assert_eq!(
        now["out"],
        json!({
            "id": out, "name": name, "why": "plug_in_place", "place": place, "place_name": "BLUE",
        })
    );
    let of = |what: &str| format!("out/{out}/{what}");
    desk.refuses(&of("seen"), json!({}), 409, "not_now").await;
    // It goes on by itself, and now the other one is gone.
    desk.pull_out(&empty);
    desk.plug_in_again(&blue);
    desk.work();
    let waits = desk.only_out().await;
    assert_eq!(
        (&waits["waits"]["why"], &waits["waits"]["target"]),
        (&json!("plug_in_target"), &json!("EMPTY")),
        "{waits}"
    );
    assert!(waits["waits"].get("there").is_none(), "{waits}");
    assert_eq!(desk.read("now").await["out"]["target"], "EMPTY");
    desk.does(&of("stop"), json!({})).await;
    assert_eq!(desk.only_out().await["state"], "stopping");
    desk.plug_in_again(&empty);
    desk.work();
    let stopped = desk.only_out().await;
    assert_eq!(stopped["state"], "stopped", "{stopped}");
    assert!(stopped.get("left").is_none(), "{stopped}");
    assert_eq!(fs::read_dir(&empty).unwrap().count(), 0);
}

/// Only the drive with the archive is there for good, and the owner takes what
/// there is.
#[tokio::test]
async fn finishing_with_nothing() {
    let desk = Desk::new();
    let id = desk.with_something_in_it().await;
    let drives = desk.home().parent().unwrap().join("drives");
    let out = desk.takes_out(json!({"bundle": id}), "EMPTY").await;
    desk.pull_out(&drives.join("BLUE"));
    desk.work();
    desk.does(&format!("out/{out}/finish"), json!({})).await;
    desk.work();
    let done = desk.only_out().await;
    assert_eq!(
        (&done["state"], &done["missing"]["files"]),
        (&json!("done"), &json!(3))
    );
    let missing = desk.read(&format!("out/{out}/missing?limit=2")).await;
    assert_eq!(missing["next"], 2, "{missing}");
    let names: Vec<_> = missing["missing"].as_array().unwrap().iter().collect();
    assert_eq!(names.len(), 2);
    assert!(
        names.iter().all(|one| one["why"] == "place_gone"),
        "{missing}"
    );
}

#[tokio::test]
async fn where_it_may_not_go() {
    let desk = Desk::new();
    let id = desk.with_something_in_it().await;
    let blue = desk.home().parent().unwrap().join("drives/BLUE");
    let journal = desk.journal();
    for (folder, why) in [
        (journal.join("bundles"), "target_in_journal"),
        (blue.join("solstone-archive"), "target_in_archive"),
        (desk.home().join("nothing"), "target_not_there"),
    ] {
        let wanted = json!({"bundle": id, "path": folder.to_str().unwrap()});
        desk.refuses("out/look", wanted.clone(), 409, why).await;
        desk.refuses("out", wanted, 409, why).await;
    }
    for wrong in [
        json!({"bundle": id}),
        json!({"path": "/"}),
        json!({"bundle": id, "everything": true, "path": "/"}),
        json!({"file": 1, "path": "/"}),
    ] {
        desk.refuses("out", wrong, 400, "invalid_request").await;
    }
    let none = json!({"bundle": "0123", "path": desk.home().to_str().unwrap()});
    let (status, _) = desk.post("out/look", none).await;
    assert_eq!(status, 404);
    for what in ["stop", "finish", "try_again", "seen"] {
        let route = format!("out/0123/{what}");
        desk.refuses(&route, json!({}), 404, "no_such_out").await;
    }
    let (status, answer) = desk.get("out/0123/missing").await;
    assert_eq!(
        (status, &answer["reason_code"]),
        (404, &json!("no_such_out"))
    );
}

/// None of it depends on which of the owner's devices asks.
#[tokio::test]
async fn from_another_device() {
    let desk = Desk::new();
    let id = desk.with_something_in_it().await;
    let wanted = json!({"bundle": id, "drive": desk.number_of("EMPTY").await});
    let look = desk
        .on_a_phone(Method::POST, "out/look", wanted.clone())
        .await;
    assert_eq!((look.0, &look.1["files"]), (200, &json!(3)));
    let (status, out) = desk.on_a_phone(Method::POST, "out", wanted).await;
    assert_eq!(status, 202, "{out}");
    desk.work();
    let out = out["id"].as_str().unwrap();
    for route in [
        "out".to_owned(),
        format!("out/{out}/missing"),
        format!("out/{out}/renamed"),
    ] {
        let here = desk.get(&route).await;
        let afar = desk.on_a_phone(Method::GET, &route, Value::Null).await;
        assert_eq!(here.0, 200, "{route}: {}", here.1);
        assert_eq!(here, afar, "{route}");
    }
    let seen = format!("out/{out}/seen");
    assert_eq!(desk.on_a_phone(Method::POST, &seen, json!({})).await.0, 202);
}

/// It's only begun where it fits. A file that's in another one needs room for
/// that one too.
#[tokio::test]
async fn what_has_to_fit() {
    let desk = Desk::new();
    let id = desk.with_something_in_it().await;
    let free = |bytes| *desk.drives.free.lock().unwrap() = Some(bytes);
    let what = json!({"bundle": id, "drive": desk.number_of("EMPTY").await});
    free(5);
    let look = desk.read_with("out/look", what.clone()).await;
    assert_eq!(look["room"]["fits"], false, "{look}");
    let no = desk.refuses("out", what.clone(), 409, "no_room").await;
    assert_eq!(no["free_up"], 1, "{no}");
    free(6);
    let look = desk.read_with("out/look", what).await;
    assert_eq!(look["room"]["fits"], true, "{look}");

    *desk.drives.free.lock().unwrap() = None;
    let blue = desk.plug_in("ZIPS", &[]);
    fs::write(blue.join("plain.zip"), PLAIN).unwrap();
    let id = desk.bring("ZIPS").await;
    desk.work();
    // Into the zip, and into the folder that's in it.
    let mut files = desk.read(&format!("bundles/{id}/files")).await;
    for _ in 0..2 {
        let into = files["entries"][0]["open"].as_str().unwrap();
        let route = format!("bundles/{id}/files?in={into}");
        files = desk.read(&route).await;
    }
    let mut all = files["entries"].as_array().unwrap().iter();
    let file = all.find(|file| file["size"].as_u64() > Some(0)).unwrap();
    let (zip, one) = (PLAIN.len() as u64, file["size"].as_u64().unwrap());
    let what = json!({"bundle": id, "file": file["id"], "drive": desk.number_of("EMPTY").await});
    free(zip + one - 1);
    let look = desk.read_with("out/look", what.clone()).await;
    assert_eq!(
        (&look["bytes"], &look["room"]["fits"]),
        (&json!(one), &json!(false)),
        "{look}"
    );
    let no = desk.refuses("out", what.clone(), 409, "no_room").await;
    assert_eq!(no["free_up"], 1, "{no}");
    free(zip + one);
    let look = desk.read_with("out/look", what).await;
    assert_eq!(look["room"]["fits"], true, "{look}");
}

/// The bundle's record breaks before it's begun with, so nothing of it is on
/// record. Its owner hears of it all the same, until they've seen it.
#[tokio::test]
async fn what_couldnt_be_begun() {
    let desk = Desk::new();
    let id = desk.with_something_in_it().await;
    let out = desk.takes_out(json!({"bundle": id}), "EMPTY").await;
    let record = desk.journal().join("bundles").join(&id);
    fs::write(record.join("batches/1/batch.json"), "junk").unwrap();
    desk.work();
    let refused = desk.only_out().await;
    assert_eq!(
        (&refused["id"], &refused["state"], &refused["code"]),
        (&json!(out), &json!("refused"), &json!("damaged")),
        "{refused}"
    );
    assert_eq!(refused["bundle"], json!(id), "{refused}");
    let of = |what: &str| format!("out/{out}/{what}");
    desk.refuses(&of("finish"), json!({}), 409, "not_now").await;
    // There's nothing to stop, and the owner still hears of it.
    for what in ["stop", "try_again"] {
        desk.does(&of(what), json!({})).await;
    }
    desk.work();
    assert_eq!(desk.only_out().await, refused);
    desk.does(&of("seen"), json!({})).await;
    assert_eq!(desk.read("out").await, json!({"out": []}));
    desk.work();
    assert_eq!(desk.read("out").await, json!({"out": []}));
    desk.refuses(&of("seen"), json!({}), 404, "no_such_out")
        .await;
}

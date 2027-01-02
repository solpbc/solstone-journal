// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A drive that's lost or dead: what was only there, and how it's brought in
//! again.

use std::fs;

use serde_json::{Value, json};
use solstone_core_bundles::WorkError;

use crate::kit::{Desk, each};

/// What the strip says it's about, and what it says to do.
async fn asks(desk: &Desk) -> (Value, Value) {
    let now = desk.read("now").await;
    (now["reason"]["bundle"].clone(), now["next"].clone())
}

/// Several pages, or one that's pressed twice. Each ask is written, and none
/// gets in the way of another.
#[tokio::test]
async fn asks_at_the_same_moment() {
    let desk = Desk::new();
    desk.plug_in("BLUE", &[]);
    let place = desk.turn_on("BLUE").await;
    let before = desk.workspace().asks().unwrap().len();
    let (check, stop) = (
        format!("places/{place}/check"),
        format!("places/{place}/stop"),
    );
    for _ in 0..8 {
        let (check, stop) = (
            || desk.does(&check, json!({})),
            || desk.does(&stop, json!({})),
        );
        tokio::join!(check(), stop(), check(), stop(), check(), stop());
    }
    let asks = desk.workspace().asks().unwrap();
    assert_eq!(asks.len() - before, 48);
}

#[tokio::test]
async fn lost_and_brought_in_again() {
    let desk = Desk::new();
    desk.typed_all(1);
    let blue = desk.plug_in("BLUE", &[]);
    desk.plug_in("OLD", &[("a.txt", "a"), ("b.txt", "bbbbbbbb")]);
    desk.plug_in("PHONE", &[("c.txt", "c")]);
    desk.plug_in("CAMERA", &[("d.txt", "d")]);
    desk.plug_in("RED", &[]);
    let place = desk.turn_on("BLUE").await;
    let (old, phone) = (desk.bring("OLD").await, desk.bring("PHONE").await);
    desk.work();
    desk.is_old(&old);
    assert_eq!(desk.read("now").await["stars"], 2);
    // This one was listed, and never got there.
    let camera = desk.bring("CAMERA").await;
    desk.work_up_to_saving();

    // It counts right away, whatever the work in the background waits for.
    let lost = format!("places/{place}/lost");
    desk.does(&lost, json!({})).await;
    desk.does(&lost, json!({})).await;
    assert_eq!(desk.workspace().asks().unwrap().len(), 1);
    for done in [false, true] {
        if done {
            desk.work();
        }
        let now = desk.read("now").await;
        assert_eq!((&now["archive"], &now["stars"]), (&json!("on"), &json!(0)));
        let reason = json!({
            "code": "lost_drive", "place": place, "bundle": old, "name": "OLD",
            "count": 2, "bytes": 10, "place_name": "BLUE",
        });
        assert_eq!(now["reason"], reason, "{done}");
        assert_eq!(now["next"], json!({"do": "add_drive"}));
        assert_eq!(now["waiting"]["count"], 1);
        let all = desk.read("bundles?state=lost").await;
        assert_eq!(each(&all["bundles"], "id"), [&*phone, &*old]);
        assert_eq!(each(&all["bundles"], "source"), ["PHONE", "OLD"]);
        assert_eq!(each(&all["bundles"], "place"), [&*place, &*place]);
        assert_eq!(all["counts"]["state"]["lost"], 2);
        let bundle = desk.bundle(&old).await;
        assert_eq!(
            bundle["original"],
            json!({"is": "keep", "why": "only_on_lost"})
        );
        assert_eq!((&bundle["stars"], &bundle["bytes"]), (&json!(0), &json!(9)));
        let on = bundle["places"].as_array().unwrap();
        assert_eq!((on.len(), &on[0]["state"]), (1, &json!("lost")));
        let shown = desk.read(&format!("places/{place}")).await;
        assert_eq!(
            (&shown["state"], &shown["holds"]),
            (&json!("lost"), &json!(2))
        );
        assert!(shown["since"].is_string() && shown.get("size").is_none());
        // Nothing is in the way of the one that's on its way.
        let coming = desk.bundle(&camera).await;
        assert!(coming["state"] == "saving" && coming.get("needs_you").is_none());
    }
    desk.does(&lost, json!({})).await;
    assert!(desk.workspace().asks().unwrap().is_empty());
    for what in ["check", "stop", "kind"] {
        let path = format!("places/{place}/{what}");
        desk.refuses(&path, json!({"kind": "external"}), 409, "place_lost")
            .await;
    }
    // What the journal itself knows is all still there.
    let files = desk.read(&format!("bundles/{old}/files")).await;
    assert_eq!(files["entries"].as_array().unwrap().len(), 2);
    let look = json!({"drive": desk.number_of("OLD").await});
    assert!(desk.read_with("look", look).await.get("already").is_none());
    assert_eq!(
        desk.read(&format!("bundles/{old}/parts")).await["from"]["there"],
        true
    );

    let red = desk.turn_on("RED").await;
    assert_eq!(desk.bundle(&camera).await["state"], "in_archive");
    let again = json!({"do": "bring_in_again", "bundle": old, "source": "OLD"});
    assert_eq!(asks(&desk).await, (json!(old), again));
    let shown = desk.read(&format!("places/{red}")).await;
    assert_eq!((&shown["holds"], &shown["lacks"]), (&json!(1), &json!(0)));
    assert_eq!(
        desk.read("places").await["places"]
            .as_array()
            .unwrap()
            .len(),
        2
    );

    // The same source is enough to tell what it's for.
    let new = desk.bring("OLD").await;
    assert!(new != old);
    assert_eq!(desk.bring("OLD").await, new);
    assert_eq!(desk.bundle(&old).await["again"], new);
    assert_eq!(asks(&desk).await.1["bundle"], phone);
    desk.work();
    let remove = json!({"do": "remove_lost", "bundle": old});
    assert_eq!(asks(&desk).await, (json!(old), remove));
    desk.does(&format!("bundles/{old}/remove"), json!({})).await;
    // It isn't asked about twice.
    assert_eq!(asks(&desk).await.1["bundle"], phone);

    // From somewhere else, it has to be said.
    desk.plug_in("COPY", &[("c.txt", "c")]);
    let copy = desk.number_of("COPY").await;
    let other = json!({"drive": copy, "instead_of": camera});
    desk.refuses("bundles", other, 409, "not_lost").await;
    let nobody = json!({"drive": copy, "instead_of": "0123"});
    desk.refuses("bundles", nobody, 404, "no_such_bundle").await;
    let taken = json!({"drive": copy, "instead_of": phone});
    let taken = desk.does("bundles", taken).await["id"].clone();
    desk.work();
    desk.is_old(taken.as_str().unwrap());
    assert_eq!(asks(&desk).await.1["do"], "remove_lost");
    desk.does(&format!("bundles/{phone}/remove"), json!({}))
        .await;
    desk.work();
    let now = desk.read("now").await;
    assert_eq!((&now["stars"], &now["bundles"]), (&json!(2), &json!(3)));
    assert_eq!(
        desk.read("places").await["places"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert!(blue.join("solstone-archive").exists());
}

/// The work in the background waits for a dead drive, and everything that the
/// owner needs is there all the same.
#[tokio::test]
async fn while_the_drive_says_nothing() {
    let desk = Desk::new();
    desk.plug_in("BLUE", &[]);
    desk.plug_in("OLD", &[("a.txt", "a")]);
    desk.plug_in("RED", &[]);
    let place = desk.turn_on("BLUE").await;
    let old = desk.bring("OLD").await;
    desk.work();
    let red = desk.number_of("RED").await;
    desk.workspace().is_waiting_for_a_drive().unwrap();
    desk.does(&format!("places/{place}/lost"), json!({})).await;
    desk.does("places", json!({"drive": red, "kind": "external"}))
        .await;
    let newest = desk.read("places/new").await;
    assert_eq!(
        (&newest["state"], &newest["quiet"]),
        (&json!("working"), &json!(true))
    );
    assert_eq!(asks(&desk).await, (json!(old), json!({"do": "add_drive"})));
    desk.work();
    let newest = desk.read("places/new").await;
    assert!(newest["state"] == "done" && newest["place"] != place);
    assert!(newest.get("quiet").is_none());
}

#[tokio::test]
async fn found_again() {
    let desk = Desk::new();
    desk.typed_all(1);
    let blue = desk.plug_in("BLUE", &[]);
    desk.plug_in("OLD", &[("a.txt", "a")]);
    let place = desk.turn_on("BLUE").await;
    let old = desk.bring("OLD").await;
    desk.work();
    desk.is_old(&old);
    let lost = format!("places/{place}/lost");
    desk.pull_out(&blue);
    desk.does(&lost, json!({})).await;
    desk.work();
    desk.plug_in_again(&blue);
    desk.work();
    assert_eq!(desk.bundle(&old).await["state"], "lost");

    // It's the same one, and nothing counts before it was all read.
    let pick = json!({"drive": desk.number_of("BLUE").await, "kind": "external"});
    desk.does("places", pick.clone()).await;
    let workspace = desk.workspace();
    let asked = workspace.asks().unwrap().remove(0);
    let solstone_core_bundles::Ask::Place { folder, kind, .. } = &asked.ask else {
        panic!("{asked:?}");
    };
    let chosen = workspace
        .choose_place(folder, *kind, None, 1, None, false)
        .unwrap();
    assert_eq!(chosen.id, place);
    let now = desk.read("now").await;
    assert_eq!(
        (&now["stars"], &now["reason"]["code"], &now["next"]["do"]),
        (&json!(0), &json!("not_checked"), &json!("wait"))
    );
    assert_eq!(desk.bundle(&old).await["places"][0]["tone"], "red");
    desk.work();
    let now = desk.read("now").await;
    assert_eq!(
        (&now["stars"], now["next"]["do"].as_str()),
        (&json!(2), Some("keep_originals"))
    );

    // With another one in use, things can only be taken out of it.
    desk.does(&lost, json!({})).await;
    desk.plug_in("RED", &[]);
    desk.turn_on("RED").await;
    desk.bring("OLD").await;
    desk.work();
    desk.does("places", pick).await;
    desk.work();
    let newest = desk.read("places/new").await;
    let code = WorkError::PlaceInUse.to_string();
    assert_eq!(
        (&newest["state"], &newest["code"]),
        (&json!("failed"), &json!(code))
    );
    assert_eq!(desk.bundle(&old).await["state"], "lost");
}

/// It turned up, and was pulled out again before the work began. The folder that
/// it was mounted on doesn't get an archive of its own.
#[tokio::test]
async fn found_and_gone_again() {
    let desk = Desk::new();
    let blue = desk.plug_in("BLUE", &[]);
    desk.plug_in("OLD", &[("a.txt", "a")]);
    let place = desk.turn_on("BLUE").await;
    let old = desk.bring("OLD").await;
    desk.work();
    desk.does(&format!("places/{place}/lost"), json!({})).await;
    desk.work();
    let ours = blue.join("solstone-archive");
    let away = desk.home().parent().unwrap().join("away");
    for is_gone in [true, false] {
        let pick = json!({"drive": desk.number_of("BLUE").await, "kind": "external"});
        desk.does("places", pick).await;
        if is_gone {
            fs::rename(&ours, &away).unwrap();
        }
        desk.work();
        let over = desk.read("places/new").await;
        if is_gone {
            assert_eq!(
                (&over["state"], &over["code"]),
                (&json!("failed"), &json!("place_gone"))
            );
            assert!(!ours.exists());
            fs::rename(&away, &ours).unwrap();
        } else {
            assert_eq!(
                (&over["state"], &over["place"]),
                (&json!("done"), &json!(place))
            );
        }
    }
    assert_eq!(desk.bundle(&old).await["state"], "in_archive");
}

/// Any other drive can be mounted just where the lost one was.
#[tokio::test]
async fn another_drive_where_the_lost_one_was() {
    let desk = Desk::new();
    let blue = desk.plug_in("BLUE", &[]);
    desk.plug_in("OLD", &[("a.txt", "a")]);
    let place = desk.turn_on("BLUE").await;
    desk.bring("OLD").await;
    desk.work();
    desk.does(&format!("places/{place}/lost"), json!({})).await;
    desk.work();
    // For as long as it's there itself, it's no source.
    let itself = json!({"drive": desk.number_of("BLUE").await});
    for path in ["look", "bundles"] {
        desk.refuses(path, itself.clone(), 409, "a_place").await;
    }
    desk.pull_out(&blue);
    desk.plug_in("BLUE", &[("x.txt", "x")]);
    desk.calls(&blue, "another volume");
    let other = json!({"drive": desk.number_of("BLUE").await});
    assert!(desk.read_with("look", other).await.get("refused").is_none());
    let id = desk.bring("BLUE").await;
    desk.plug_in("RED", &[]);
    desk.turn_on("RED").await;
    assert_eq!(desk.bundle(&id).await["state"], "in_archive");
}

/// What came from one source twice, brought in once more, is for both.
#[tokio::test]
async fn one_instead_of_two() {
    let desk = Desk::new();
    desk.plug_in("BLUE", &[]);
    desk.plug_in("OLD", &[("a.txt", "a")]);
    desk.plug_in("PHONE", &[("b.txt", "b")]);
    desk.plug_in("RED", &[]);
    let place = desk.turn_on("BLUE").await;
    let first = desk.bring("OLD").await;
    desk.work();
    let old = desk.number_of("OLD").await;
    let again = desk
        .does("bundles", json!({"drive": old, "again": true}))
        .await;
    let second = again["id"].as_str().unwrap().to_owned();
    let phone = desk.bring("PHONE").await;
    desk.work();
    desk.does(&format!("places/{place}/lost"), json!({})).await;
    desk.turn_on("RED").await;
    let new = desk.bring("OLD").await;
    assert!(new != first && new != second);
    for lost in [&first, &second] {
        assert_eq!(desk.bundle(lost).await["again"], new);
    }
    assert!(desk.bundle(&phone).await.get("again").is_none());
    // The owner says so, and it's there already.
    let other = json!({"drive": old, "instead_of": phone});
    assert_eq!(desk.does("bundles", other).await["id"], new);
    let wrong = json!({"drive": old, "instead_of": new});
    desk.refuses("bundles", wrong, 409, "not_lost").await;
    desk.work();
    for _ in 0..3 {
        let (lost, next) = asks(&desk).await;
        assert_eq!(next, json!({"do": "remove_lost", "bundle": lost}));
        let lost = lost.as_str().unwrap();
        let asked = desk.read(&format!("bundles/{lost}/remove")).await;
        assert_eq!((&asked["frees"], &asked["places"]), (&json!(0), &json!([])));
        desk.does(&format!("bundles/{lost}/remove"), json!({}))
            .await;
    }
    assert!(desk.read("now").await["reason"]["code"] != "lost_drive");
}

/// Archive was turned off, and then the drive died.
#[tokio::test]
async fn lost_while_it_was_off() {
    let desk = Desk::new();
    desk.plug_in("BLUE", &[]);
    desk.plug_in("OLD", &[("a.txt", "a")]);
    desk.plug_in("RED", &[]);
    let place = desk.turn_on("BLUE").await;
    let old = desk.bring("OLD").await;
    desk.work();
    desk.does("off", json!({})).await;
    desk.work();
    let mut was = desk.read("now").await["was"].take();
    assert!(was["since"].take().is_string());
    let blue = json!({"place": place, "name": "BLUE", "bundles": 1, "bytes": 1});
    was.as_object_mut().unwrap().remove("since");
    assert_eq!(was, blue);
    let pick = json!({"drive": desk.number_of("RED").await, "kind": "external"});
    desk.does("places", pick.clone()).await;
    desk.work();
    let newest = desk.read("places/new").await;
    assert_eq!(newest["state"], "failed");
    assert_eq!(newest["in_use"], blue);
    let lost = format!("places/{place}/lost");
    desk.does(&lost, json!({})).await;
    desk.does(&lost, json!({})).await;
    assert_eq!(desk.workspace().asks().unwrap().len(), 1);
    desk.refuses("places/0123/lost", json!({}), 404, "no_such_place")
        .await;
    desk.does("places", pick).await;
    desk.work();
    let newest = desk.read("places/new").await;
    assert!(newest["state"] == "done" && newest.get("in_use").is_none());
    assert_eq!(desk.bundle(&old).await["state"], "lost");
    let again = json!({"do": "bring_in_again", "bundle": old, "source": "OLD"});
    assert_eq!(asks(&desk).await, (json!(old), again));
}

/// The only bundle on it was removed, and the drive is still what it was.
#[tokio::test]
async fn lost_with_nothing_but_what_was_removed() {
    let desk = Desk::new();
    desk.plug_in("BLUE", &[]);
    desk.plug_in("OLD", &[("a.txt", "a")]);
    desk.plug_in("RED", &[]);
    let place = desk.turn_on("BLUE").await;
    let old = desk.bring("OLD").await;
    desk.work();
    desk.does(&format!("bundles/{old}/remove"), json!({})).await;
    desk.work();
    desk.does("off", json!({})).await;
    desk.work();
    let pick = json!({"drive": desk.number_of("RED").await, "kind": "external"});
    desk.does("places", pick).await;
    desk.work();
    let newest = desk.read("places/new").await;
    let blue = json!({"place": place, "name": "BLUE", "bundles": 0, "bytes": 0});
    assert_eq!(newest["in_use"], blue);
    desk.does(&format!("places/{place}/lost"), json!({})).await;
    desk.turn_on("RED").await;

    // Nothing shows it any more, and it still isn't a source.
    assert_eq!(desk.get(&format!("places/{place}")).await.0, 404);
    let drives = desk.read("drives").await;
    let drives = drives["drives"].as_array().unwrap();
    let blue = drives.iter().find(|drive| drive["name"] == "BLUE").unwrap();
    assert_eq!(blue["source_refused"], "a_place");
    assert!(blue.get("already").is_none());
    let itself = json!({"drive": blue["drive"]});
    desk.refuses("look", itself, 409, "a_place").await;
}

/// A camera's card: what comes from it the next time is something else.
#[tokio::test]
async fn the_same_source_with_other_files() {
    let desk = Desk::new();
    desk.plug_in("BLUE", &[]);
    let card = desk.plug_in("CARD", &[("1.jpg", "one"), ("2.jpg", "two")]);
    desk.plug_in("RED", &[]);
    let place = desk.turn_on("BLUE").await;
    let old = desk.bring("CARD").await;
    desk.work();
    desk.does(&format!("places/{place}/lost"), json!({})).await;
    desk.turn_on("RED").await;
    fs::remove_file(card.join("1.jpg")).unwrap();
    fs::create_dir(card.join("new")).unwrap();
    fs::rename(card.join("2.jpg"), card.join("new/2.jpg")).unwrap();
    fs::write(card.join("3.jpg"), "three").unwrap();
    let new = desk.bring("CARD").await;
    let remove = format!("bundles/{old}/remove");
    assert!(desk.read(&remove).await.get("again").is_none());
    desk.work();
    let asked = desk.read(&remove).await;
    assert_eq!(
        (&asked["again"], &asked["not_in_it"]),
        (&json!(new), &json!(1))
    );
    let lacks = desk.read(&format!("bundles/{old}/not_in_it")).await;
    assert_eq!(lacks, json!({"folders": [], "files": ["1.jpg"]}));
    let other = format!("bundles/{new}/not_in_it");
    assert_eq!(desk.get(&other).await.0, 409);
}

/// The drive is fine, and what it has of one bundle isn't.
#[tokio::test]
async fn damaged_and_brought_in_again() {
    let desk = Desk::new();
    let blue = desk.plug_in("BLUE", &[]);
    let card = desk.plug_in("CARD", &[("1.jpg", "one"), ("2.jpg", "two")]);
    let place = desk.turn_on("BLUE").await;
    let pieces = blue.join("solstone-archive/pieces");
    let all = || -> std::collections::BTreeSet<_> {
        let folders = fs::read_dir(&pieces).unwrap();
        let files = folders.flat_map(|folder| fs::read_dir(folder.unwrap().path()).unwrap());
        files.map(|file| file.unwrap().path()).collect()
    };
    let old = desk.bring("CARD").await;
    desk.work();
    let its_own = all();
    desk.is_old(&old);
    desk.typed_all(0);
    let source = json!({"drive": desk.number_of("CARD").await});
    let brings = json!({"drive": source["drive"], "instead_of": old});
    assert_eq!(desk.read_with("look", source.clone()).await["already"], old);
    desk.refuses("bundles", brings.clone(), 409, "not_lost")
        .await;
    for piece in &its_own {
        fs::write(piece, "nothing").unwrap();
    }
    let check = format!("places/{place}/check");
    desk.does(&check, json!({})).await;
    desk.work();
    let next = async || desk.read("now").await["next"].clone();
    let see = json!({"do": "see_files", "bundle": old, "place": place});
    assert_eq!(next().await, see);

    // Somebody used the card in the meantime.
    fs::remove_file(card.join("1.jpg")).unwrap();
    assert!(
        desk.read_with("look", source.clone())
            .await
            .get("already")
            .is_none()
    );
    let new = desk.does("bundles", source).await["id"].clone();
    assert!(new != old && desk.does("bundles", brings).await["id"] == new);
    let remove = format!("bundles/{old}/remove");
    assert_eq!(desk.bundle(&old).await["again"], new);
    assert!(desk.read(&remove).await.get("again").is_none());
    assert_eq!(next().await, json!({"do": "wait"}));
    desk.work();
    let removes = json!({"do": "remove_damaged", "bundle": old, "place": place});
    assert_eq!(next().await, removes);
    let asked = desk.read(&remove).await;
    assert_eq!(
        (&asked["again"], &asked["not_in_it"], &asked["places"]),
        (&new, &json!(1), &json!([place]))
    );
    let lacks = desk.read(&format!("bundles/{old}/not_in_it")).await;
    assert_eq!(lacks["files"], json!(["1.jpg"]));
    assert!(its_own.is_subset(&all()));
    desk.does(&remove, json!({})).await;
    assert!(next().await["do"] != "remove_damaged");
    desk.work();
    assert!(
        desk.bundle(new.as_str().unwrap())
            .await
            .get("again")
            .is_none()
    );
}

/// Somebody got everything off it in one go.
#[tokio::test]
async fn one_folder_instead_of_many() {
    let desk = Desk::new();
    desk.plug_in("BLUE", &[]);
    desk.plug_in("OLD", &[("a.txt", "a")]);
    desk.plug_in("PHONE", &[("b.txt", "b"), ("c.txt", "c")]);
    desk.plug_in("RED", &[]);
    desk.plug_in("ALL", &[("OLD/a.txt", "a"), ("PHONE/b.txt", "b")]);
    let place = desk.turn_on("BLUE").await;
    let old = desk.bring("OLD").await;
    let phone = desk.bring("PHONE").await;
    desk.work();
    let all = json!({"drive": desk.number_of("ALL").await, "instead_of": [old, phone]});
    desk.refuses("bundles", all.clone(), 409, "not_lost").await;
    desk.does(&format!("places/{place}/lost"), json!({})).await;
    desk.turn_on("RED").await;
    let new = desk.does("bundles", all).await["id"].clone();
    desk.work();
    for (lost, lacks) in [(&old, 0), (&phone, 1)] {
        assert_eq!(desk.bundle(lost).await["again"], new);
        let asked = desk.read(&format!("bundles/{lost}/remove")).await;
        assert_eq!(asked["not_in_it"], lacks);
        desk.does(&format!("bundles/{lost}/remove"), json!({}))
            .await;
    }
    assert!(desk.read("now").await["reason"]["code"] != "lost_drive");
}

/// `b.txt` in a zip, stored as it is.
const B_IN_A_ZIP: &[u8] =
    b"PK\x03\x04\x14\x00\x00\x00\x00\x00\x00\x00!\x00\xf9\xef\xbeq\x01\x00\x00\
    \x00\x01\x00\x00\x00\x05\x00\x00\x00b.txtbPK\x01\x02\x14\x03\x14\x00\x00\
    \x00\x00\x00\x00\x00!\x00\xf9\xef\xbeq\x01\x00\x00\x00\x01\x00\x00\x00\
    \x05\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x80\x01\x00\x00\x00\x00\
    b.txtPK\x05\x06\x00\x00\x00\x00\x01\x00\x01\x003\x00\x00\x00$\x00\x00\
    \x00\x00\x00";

/// The journal's own lists are all there is to compare two bundles by. With a
/// part of one gone, nobody is told that nothing is missing.
#[tokio::test]
async fn nothing_to_compare_by() {
    for of_new in [false, true] {
        let desk = Desk::new();
        desk.plug_in("BLUE", &[]);
        desk.plug_in("OLD", &[("a.txt", "a")]);
        desk.plug_in("PHONE", &[("b.txt", "b"), ("c.txt", "c")]);
        desk.plug_in("RED", &[]);
        let place = desk.turn_on("BLUE").await;
        let old = desk.bring("OLD").await;
        let phone = desk.bring("PHONE").await;
        desk.work();
        desk.does(&format!("places/{place}/lost"), json!({})).await;
        desk.turn_on("RED").await;
        let all = desk.plug_in("ALL", &[("a.txt", "a")]);
        // However deep.
        fs::write(all.join("phone.zip"), B_IN_A_ZIP).unwrap();
        let all = json!({"drive": desk.number_of("ALL").await, "instead_of": [old, phone]});
        let new = desk.does("bundles", all).await["id"].clone();
        desk.work();
        let new = new.as_str().unwrap();
        let list = |id: &str| {
            desk.journal()
                .join(format!("bundles/{id}/batches/1/contents"))
        };
        let whole = fs::read(list(if of_new { new } else { &phone })).unwrap();
        let first = whole.iter().position(|byte| *byte == b'\n').unwrap() + 1;
        for cut in [0, first] {
            fs::write(list(if of_new { new } else { &phone }), &whole[..cut]).unwrap();
            for (id, is_hurt) in [(&old, of_new), (&phone, true)] {
                let asked = desk.read(&format!("bundles/{id}/remove")).await;
                assert_eq!(asked["again"], *new);
                let (lacks, cannot) = (asked.get("not_in_it"), asked.get("cannot_compare"));
                let (status, _) = desk.get(&format!("bundles/{id}/not_in_it")).await;
                match is_hurt {
                    true => assert!(lacks.is_none() && cannot.is_some() && status == 409),
                    false => assert!(lacks == Some(&json!(0)) && cannot.is_none()),
                }
            }
        }
        fs::write(list(if of_new { new } else { &phone }), &whole).unwrap();
        let asked = desk.read(&format!("bundles/{phone}/remove")).await;
        assert_eq!(asked["not_in_it"], 1, "{asked}");
        let names = desk.read(&format!("bundles/{phone}/not_in_it")).await;
        assert!(names.to_string().contains("c.txt"), "{names}");
    }
}

/// Nobody can say where it came from, and it was only on the lost drive.
#[tokio::test]
async fn lost_with_a_damaged_record() {
    let desk = Desk::new();
    desk.plug_in("BLUE", &[]);
    desk.plug_in("OLD", &[("a.txt", "a")]);
    desk.plug_in("RED", &[]);
    let place = desk.turn_on("BLUE").await;
    let old = desk.bring("OLD").await;
    desk.work();
    let record = desk.journal().join("bundles").join(&old);
    fs::write(record.join("bundle.json"), "{").unwrap();
    let remove = format!("bundles/{old}/remove");
    desk.refuses(&remove, json!({}), 409, "damaged").await;
    desk.does(&format!("places/{place}/lost"), json!({})).await;
    let shown = &desk.read("bundles").await["no_record"][0];
    assert_eq!(
        (&shown["lost"], &shown["place"]),
        (&json!(true), &json!(place))
    );
    let red = desk.turn_on("RED").await;
    let again = json!({"do": "bring_in_again", "bundle": old});
    assert_eq!(asks(&desk).await, (json!(old), again));
    assert_eq!(desk.read(&format!("places/{red}")).await["lacks"], 0);
    let asked = desk.read(&remove).await;
    assert_eq!((&asked["frees"], &asked["places"]), (&json!(0), &json!([])));
    desk.does(&remove, json!({})).await;
    assert!(desk.read("now").await["reason"]["code"] != "lost_drive");
    desk.work();
    assert_eq!(desk.read("bundles").await["no_record"], json!([]));
    assert!(!record.exists());

    // Only half of a record came back from a backup.
    let old = desk.bring("OLD").await;
    desk.work();
    let record = desk.journal().join("bundles").join(&old);
    fs::remove_dir_all(record.join("batches")).unwrap();
    desk.does(&format!("places/{red}/lost"), json!({})).await;
    desk.does(&format!("bundles/{old}/remove"), json!({})).await;
    desk.work();
    assert!(!record.exists());
}

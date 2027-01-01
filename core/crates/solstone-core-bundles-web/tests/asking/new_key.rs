// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The owner changes the recovery key, and a drive needs the new one.

use std::fs;

use serde_json::{Value, json};
use solstone_core_backup::{
    KeyAnswer, note_recovery_key_shown, replace_recovery_key, set_recovery_key_confirmed,
    try_recovery_key,
};

use crate::key::{days_ago, groups_of};
use crate::kit::Desk;

const NEW: &str = "ABCDEFGHJKMNPQRSTVWXYZ0123456789ABCDEFGHJKMNPQRSTVWXYZ0123456789";

impl Desk {
    /// As Backup does it.
    fn changes_key(&self, days: i64) {
        let file = self.journal().join("config/journal.json");
        let mut settings: Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
        let backup = settings["backup"].as_object_mut().unwrap();
        replace_recovery_key(backup, NEW, days_ago(days), true).unwrap();
        fs::write(file, settings.to_string()).unwrap();
        note_recovery_key_shown(&self.journal(), days_ago(days)).unwrap();
    }

    fn types_new_key(&self, days: i64) {
        set_recovery_key_confirmed(&self.journal(), true).unwrap();
        let all = KeyAnswer::All(NEW.to_owned());
        let right = try_recovery_key(&self.journal(), &all, days_ago(days)).unwrap();
        assert_eq!(right, Ok(true));
    }

    async fn place_called(&self, name: &str) -> Value {
        let places = self.read("places").await;
        let mut places = places["places"].as_array().unwrap().iter();
        places.find(|place| place["name"] == name).unwrap().clone()
    }

    async fn reason(&self) -> Value {
        self.read("now").await["reason"]["code"].clone()
    }
}

#[tokio::test]
async fn first_the_test_then_the_drive() {
    let (desk, id) = Desk::new().with_a_bundle().await;
    desk.typed_all(1);
    assert_eq!(desk.stands().await.1, 2);
    let blue = desk.place_called("BLUE").await;
    assert!(blue.get("key").is_none(), "{blue}");
    assert!(desk.read("now").await.get("keep_key").is_none());
    let place = blue["id"].as_str().unwrap().to_owned();
    let sooner = format!("places/{place}/no_earlier_key");
    // There's nothing to end, and that's fine.
    desk.does(&sooner, Value::Null).await;
    assert!(desk.workspace().asks().unwrap().is_empty());

    desk.changes_key(0);
    desk.work();
    let (key, stars, next) = desk.stands().await;
    assert_eq!(
        (key, stars, next),
        (json!("none"), json!(0), json!("test_key"))
    );
    assert_eq!(desk.reason().await, "key_untested");
    let of = desk.place_called("BLUE").await["key"].clone();
    let before = of["before"].clone();
    assert!(before.is_string(), "{of}");
    let wants = json!({"is": "earlier", "before": before, "waits_for": "test"});
    assert_eq!(of, wants);
    let kept = json!([{"before": before, "places": [
        {"place": place, "name": "BLUE", "there": true},
    ]}]);
    assert_eq!(desk.read("now").await["keep_key"], kept);
    desk.refuses(&sooner, Value::Null, 409, "key_untested")
        .await;

    // What's brought in now is listed, and isn't sealed for the old one.
    desk.plug_in("MORE", &[("more.txt", "more")]);
    let more = desk.bring("MORE").await;
    desk.work();
    let waits = desk.bundle(&more).await["saving"]["waits"].clone();
    assert_eq!(waits["why"], "new_key", "{waits}");

    // Tested, and the drive isn't there.
    let drive = desk.home().parent().unwrap().join("drives/BLUE");
    desk.pull_out(&drive);
    desk.types_new_key(0);
    desk.work();
    let (key, stars, next) = desk.stands().await;
    assert_eq!(
        (key, stars, next),
        (json!("tested"), json!(0), json!("plug_in"))
    );
    assert_eq!(desk.reason().await, "earlier_key");
    let of = desk.place_called("BLUE").await["key"].clone();
    assert_eq!(of["waits_for"], "drive");
    let original = desk.bundle(&id).await["original"].clone();
    assert_eq!(original["is"], "keep");

    // It's all there is to do, and nothing was read again for it.
    let checked = desk.place_called("BLUE").await["checked"].clone();
    desk.plug_in_again(&drive);
    desk.work();
    assert_eq!(desk.stands().await.1, 2);
    let now = desk.read("now").await;
    assert_eq!(now["keep_key"], kept);
    let blue = desk.place_called("BLUE").await;
    let wants = json!({"is": "both", "before": before, "waits_for": "test"});
    assert_eq!((&blue["key"], &blue["checked"]), (&wants, &checked));
    assert_eq!(desk.bundle(&more).await["state"], "in_archive");

    // Somebody else may have the old one.
    desk.does(&sooner, Value::Null).await;
    assert_eq!(desk.place_called("BLUE").await["key"]["ending"], true);
    assert!(desk.read("now").await.get("keep_key").is_none());
    desk.work();
    assert!(desk.place_called("BLUE").await.get("key").is_none());
    assert_eq!(desk.stands().await.1, 2);
}

/// There's no room for its lists. A disk that's built in is never plugged in
/// again, so its owner says when there is some.
#[tokio::test]
async fn a_full_drive_tries_again_when_asked() {
    let (desk, _) = Desk::new().with_a_bundle().await;
    desk.typed_all(1);
    let blue = desk.place_called("BLUE").await;
    let again = format!("places/{}/try_again", blue["id"].as_str().unwrap());
    // Nothing went wrong, and that's fine.
    desk.does(&again, Value::Null).await;
    assert!(desk.workspace().asks().unwrap().is_empty());

    let drive = desk.home().parent().unwrap().join("drives/BLUE");
    *desk.drives.full.lock().unwrap() = Some(drive);
    desk.changes_key(0);
    desk.types_new_key(0);
    desk.work();
    let of = desk.place_called("BLUE").await["key"].clone();
    assert_eq!(
        (&of["is"], &of["code"]),
        (&json!("earlier"), &json!("place_full"))
    );

    // With room, it still waits for somebody to say so.
    *desk.drives.full.lock().unwrap() = None;
    desk.work();
    assert_eq!(desk.place_called("BLUE").await["key"], of);
    desk.does(&again, Value::Null).await;
    let begun = desk.place_called("BLUE").await["key"].clone();
    assert_eq!((&begun["is"], begun.get("code")), (&json!("earlier"), None));
    desk.work();
    let of = desk.place_called("BLUE").await["key"].clone();
    assert_eq!((&of["is"], of.get("code")), (&json!("both"), None));
}

/// The journal is from before the change, and the drive isn't. Nobody is told to
/// plug in what's plugged in.
#[tokio::test]
async fn nothing_waits_for_a_drive_with_a_newer_key() {
    let (desk, id) = Desk::new().with_a_bundle().await;
    desk.typed_all(1);
    let bundles = desk.journal().join("bundles");
    let places = fs::read_dir(bundles.join("places")).unwrap();
    let places = places.map(|place| place.unwrap().path());
    let settings = desk.journal().join("config/journal.json");
    let all = places.chain([settings, bundles.join("keys.age")]);
    let before: Vec<_> = all.map(|file| (fs::read(&file).unwrap(), file)).collect();
    desk.changes_key(0);
    desk.types_new_key(0);
    desk.work();
    for (bytes, file) in before {
        fs::write(file, bytes).unwrap();
    }

    desk.plug_in("MORE", &[("more.txt", "more")]);
    let more = desk.bring("MORE").await;
    desk.work();
    let blue = desk.place_called("BLUE").await;
    assert_eq!(blue["key"]["is"], "newer");
    let named = json!([{"place": blue["id"], "name": "BLUE", "there": false}]);
    assert_eq!(desk.read("now").await["newer_key"], named);
    let waits = desk.bundle(&more).await["saving"]["waits"].clone();
    assert_eq!(waits, json!({"why": "newer_key", "can": []}));

    // It's still no use to this journal when something else is plugged in.
    desk.plug_in("EMPTY", &[]);
    assert_eq!(desk.place_called("BLUE").await["there"], false);
    assert_eq!(desk.read("now").await["newer_key"], named);
    let empty = desk.number_of("EMPTY").await;
    desk.does("out", json!({"bundle": id, "drive": empty}))
        .await;
    desk.work();
    let waits = desk.read("out").await["out"][0]["waits"].clone();
    let place = &blue["id"];
    let wants = json!({
        "why": "newer_key", "place": place, "place_name": "BLUE", "can": ["finish"],
    });
    assert_eq!(waits, wants);

    // That drive is plugged in, so nobody is told that it wasn't.
    let out = desk.read("out").await["out"][0].clone();
    let finish = format!("out/{}/finish", out["id"].as_str().unwrap());
    desk.does(&finish, Value::Null).await;
    desk.work();
    let missing = format!("out/{}/missing", out["id"].as_str().unwrap());
    let missing = desk.read(&missing).await;
    assert_eq!(missing["missing"][0]["why"], "ended_early", "{missing}");
}

/// Two weeks later, its owner still has the new one.
#[tokio::test]
async fn the_old_key_goes_after_the_second_test() {
    let (desk, _) = Desk::new().with_a_bundle().await;
    desk.typed_all(30);
    desk.changes_key(15);
    desk.types_new_key(15);
    desk.work();
    let (key, stars, next) = desk.stands().await;
    assert_eq!(
        (key, stars, next),
        (json!("due"), json!(2), json!("test_key"))
    );
    let of = desk.place_called("BLUE").await["key"].clone();
    assert_eq!(
        (&of["is"], &of["waits_for"]),
        (&json!("both"), &json!("test"))
    );
    let asked = desk.read("key/test").await;
    let right = json!({"groups": groups_of(NEW, &asked)});
    let tried = desk.read_with("key/test", right).await;
    assert_eq!(tried, json!({"right": true}));
    desk.work();
    assert!(desk.place_called("BLUE").await.get("key").is_none());
    assert!(desk.read("now").await.get("keep_key").is_none());
}

/// It's in a drawer, and nothing is done with it any more.
#[tokio::test]
async fn a_drive_that_isnt_used_keeps_its_key() {
    let (desk, _) = Desk::new().with_a_bundle().await;
    desk.typed_all(1);
    desk.does("off", Value::Null).await;
    desk.work();
    desk.changes_key(0);
    desk.types_new_key(0);
    desk.work();
    let now = desk.read("now").await;
    assert_eq!(now["archive"], "can_turn_on");
    let place = &now["keep_key"][0]["places"][0];
    assert_eq!(
        (&place["name"], &place["state"]),
        (&json!("BLUE"), &json!("off"))
    );
    // Turned on again, it's moved on right away.
    desk.turn_on("BLUE").await;
    let of = desk.place_called("BLUE").await["key"].clone();
    assert_eq!(of["is"], "both");
}

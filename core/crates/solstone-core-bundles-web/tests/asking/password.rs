// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A locked zip, from a phone: giving its password, and what can be done with a
//! saved one.

use std::fs;
use std::path::PathBuf;

use axum::http::Method;
use serde_json::{Value, json};
use solstone_core_bundles::{Ask, Handed};

use crate::kit::Desk;

const ZIP: &[u8] =
    include_bytes!("../../../solstone-core-bundles/tests/listing/fixtures/passwords/zip-e.zip");

impl Desk {
    /// Archive, and a locked zip that waits for its password.
    async fn with_a_locked_zip(&self) -> (String, String) {
        self.plug_in("BLUE", &[]);
        let place = self.turn_on("BLUE").await;
        let zip = self.home().join("a.zip");
        fs::create_dir_all(self.home()).unwrap();
        fs::write(&zip, ZIP).unwrap();
        let taken = self.does("bundles", json!({"paths": [zip]})).await;
        self.work();
        (taken["id"].as_str().unwrap().to_owned(), place)
    }

    async fn by_phone(&self, path: &str, body: Value) -> (u16, Value) {
        self.on_a_phone(Method::POST, path, body).await
    }

    /// What's in the journal's folders in the clear, and what was answered.
    fn is_written_down(&self) -> bool {
        let mut open = vec![self.journal()];
        while let Some(folder) = open.pop() {
            for entry in fs::read_dir(folder).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    open.push(path);
                } else {
                    let bytes = fs::read(&path).unwrap_or_default();
                    if bytes.windows(11).any(|part| part == b"open sesame") {
                        return true;
                    }
                }
            }
        }
        false
    }
}

#[tokio::test]
async fn from_a_phone_to_the_archive() {
    let desk = Desk::new();
    let (id, place) = desk.with_a_locked_zip().await;
    let reading = desk.bundle(&id).await["reading"].clone();
    assert_eq!(reading["waits"]["why"], "password", "{reading}");
    let route = format!("bundles/{id}/password");
    let wrong = json!({"password": "open sesamE", "save": true});
    assert_eq!(
        desk.by_phone(&route, wrong).await,
        (202, json!({"right": false}))
    );
    assert!(desk.workspace().asks().unwrap().is_empty());
    for odd in [
        json!({}),
        json!({"password": 1}),
        json!({"password": "a", "sav": true}),
    ] {
        desk.refuses(&route, odd, 400, "invalid_request").await;
    }

    let right = json!({"password": "open sesame", "save": true});
    assert_eq!(
        desk.by_phone(&route, right.clone()).await,
        (202, json!({"right": true}))
    );
    assert!(!desk.is_written_down());
    // That's seen at once, and the second time there's nothing to open.
    assert!(desk.bundle(&id).await.get("needs_you").is_none());
    desk.refuses(&route, right.clone(), 409, "not_waiting")
        .await;
    desk.work();
    assert!(!desk.is_written_down());
    let bundle = desk.bundle(&id).await;
    assert_eq!(bundle["state"], "in_archive", "{bundle}");
    assert_eq!(bundle["password"], json!({"saved": true, "backup": false}));
    desk.refuses(&route, right, 409, "already_saved").await;

    let (status, files) = desk.get(&format!("bundles/{id}/files")).await;
    assert_eq!(status, 200);
    let inside = files["entries"][0]["open"].as_str().unwrap();
    let inside = desk.read(&format!("bundles/{id}/files?in={inside}")).await;
    let text = inside.to_string();
    assert!(
        text.contains("a.txt") && !text.contains("password"),
        "{text}"
    );
    let show = format!("{route}/show");
    assert_eq!(
        desk.by_phone(&show, Value::Null).await,
        (200, json!({"password": "open sesame"}))
    );
    desk.read("shared").await;

    let blue = desk.home().parent().unwrap().join("drives/BLUE");
    desk.pull_out(&blue);
    let removed = desk.by_phone(&format!("{route}/remove"), Value::Null).await;
    assert_eq!(removed.0, 202);
    assert_eq!(desk.bundle(&id).await["password"]["removing"], true);
    desk.work();
    let left = desk.bundle(&id).await["password"].clone();
    let blues = json!([{"place": place, "name": "BLUE", "there": false, "lost": false}]);
    assert_eq!((&left["saved"], &left["still_on"]), (&json!(false), &blues));
    desk.refuses(&show, json!({}), 404, "no_password").await;
    desk.plug_in_again(&blue);
    desk.work();
    assert!(desk.bundle(&id).await.get("password").is_none());
    let folder = blue.join("solstone-archive/passwords");
    assert_eq!(fs::read_dir(folder).map_or(0, |all| all.count()), 0);
}

/// The owner is told where it still is, and that a lost drive keeps it.
#[tokio::test]
async fn a_lost_drive_keeps_it() {
    let desk = Desk::new();
    let (id, place) = desk.with_a_locked_zip().await;
    let right = json!({"password": "open sesame", "save": true});
    desk.does(&format!("bundles/{id}/password"), right).await;
    desk.work();
    desk.pull_out(&desk.home().parent().unwrap().join("drives/BLUE"));
    desk.does(&format!("places/{place}/lost"), json!({})).await;
    desk.does(&format!("bundles/{id}/password/remove"), json!({}))
        .await;
    desk.work();
    let config = desk.journal().join("config/journal.json");
    let text = fs::read_to_string(&config).unwrap();
    let mut all: Value = serde_json::from_str(&text).unwrap();
    all["backup"]["enabled"] = true.into();
    fs::write(&config, all.to_string()).unwrap();
    let left = json!({
        "saved": false, "backup": true,
        "still_on": [{"place": place, "name": "BLUE", "there": false, "lost": true}],
    });
    assert_eq!(desk.bundle(&id).await["password"], left);
}

/// Without it, a file inside says what it needs, and nothing that needs it is
/// begun.
#[tokio::test]
async fn without_a_saved_one() {
    let desk = Desk::new();
    let (id, _) = desk.with_a_locked_zip().await;
    let right = json!({"password": "open sesame"});
    let route = format!("bundles/{id}/password");
    assert_eq!(desk.does(&route, right).await, json!({"right": true}));
    desk.work();
    let bundle = desk.bundle(&id).await;
    assert_eq!(bundle["state"], "in_archive", "{bundle}");
    assert!(bundle.get("password").is_none());
    let files = desk.read(&format!("bundles/{id}/files")).await;
    let zip = &files["entries"][0];
    assert!(zip.get("needs_password").is_none(), "{zip}");
    let inside = zip["open"].as_str().unwrap();
    let inside = desk.read(&format!("bundles/{id}/files?in={inside}")).await;
    let all = inside["entries"].as_array().unwrap();
    let file = all.iter().find(|entry| entry["name"] == "a.txt").unwrap();
    assert_eq!(file["needs_password"], true);
    assert!(!inside.to_string().contains("behind_password"));
    let number = &file["id"];
    let about = desk.read(&format!("bundles/{id}/files/{number}")).await;
    assert_eq!(about["needs_password"], true, "{about}");
    assert!(about.get("behind_password").is_none());

    desk.plug_in("EMPTY", &[]);
    let drive = desk.number_of("EMPTY").await;
    let one = json!({"bundle": id, "file": number, "drive": drive});
    for route in ["out", "out/look"] {
        desk.refuses(route, one.clone(), 409, "needs_password")
            .await;
    }
    // The whole bundle comes out as it was, and that's the zip.
    desk.does("out", json!({"bundle": id, "drive": drive}))
        .await;
    desk.work();
    let empty = desk.home().parent().unwrap().join("drives/EMPTY");
    let out = fs::read_dir(empty)
        .unwrap()
        .map(|entry| entry.unwrap().path());
    let zips = out.map(|path| {
        if path.is_dir() {
            path.join("a.zip")
        } else {
            path
        }
    });
    let zips: Vec<_> = zips.filter(|path| path.exists()).collect();
    assert!(zips.iter().any(|zip| fs::read(zip).unwrap() == ZIP));
}

/// With a saved one, a single file comes out as it was before it was locked.
#[tokio::test]
async fn one_file_out_of_it() {
    let desk = Desk::new();
    let (id, _) = desk.with_a_locked_zip().await;
    let right = json!({"password": "open sesame", "save": true});
    desk.does(&format!("bundles/{id}/password"), right).await;
    desk.work();
    let files = desk.read(&format!("bundles/{id}/files")).await;
    let inside = files["entries"][0]["open"].as_str().unwrap();
    let inside = desk.read(&format!("bundles/{id}/files?in={inside}")).await;
    let all = inside["entries"].as_array().unwrap();
    let file = all.iter().find(|entry| entry["name"] == "a.txt").unwrap();
    desk.plug_in("EMPTY", &[]);
    let drive = desk.number_of("EMPTY").await;
    let one = json!({"bundle": id, "file": file["id"], "drive": drive});
    desk.does("out", one).await;
    desk.work();
    let out = desk.home().parent().unwrap().join("drives/EMPTY/a.txt");
    let text = "the quick brown fox jumps over the lazy dog. ".repeat(40);
    assert_eq!(fs::read_to_string(out).unwrap(), text);
}

#[tokio::test]
async fn where_there_is_nothing_to_open() {
    let desk = Desk::new();
    let typed = json!({"password": "open sesame"});
    desk.refuses("bundles/0123/password", typed.clone(), 404, "not_on")
        .await;
    let (id, _) = desk.with_a_locked_zip().await;
    let nobody = format!("bundles/{}/password", "a".repeat(32));
    for route in ["", "/remove", "/show"] {
        let route = format!("{nobody}{route}");
        desk.refuses(&route, typed.clone(), 404, "no_such_bundle")
            .await;
    }
    fs::remove_file(desk.home().join("a.zip")).unwrap();
    let route = format!("bundles/{id}/password");
    desk.refuses(&route, typed, 409, "source_gone").await;
}

impl Desk {
    /// Puts these side by side, where they can be picked together.
    fn together(&self, files: &[(&str, &[u8])]) -> Vec<PathBuf> {
        fs::create_dir_all(self.home()).unwrap();
        let put = |(name, bytes): &(&str, &[u8])| {
            fs::write(self.home().join(name), bytes).unwrap();
            self.home().join(name)
        };
        files.iter().map(put).collect()
    }

    async fn waits(&self, id: &str) -> Value {
        self.bundle(id).await["reading"]["waits"].clone()
    }

    /// Every bundle's name, and what it needs.
    async fn all(&self) -> Vec<(String, String)> {
        let all = self.read("bundles").await;
        let of = |row: &Value, field: &str| row[field].as_str().unwrap_or_default().to_owned();
        let rows = all["bundles"].as_array().unwrap().iter();
        let mut all: Vec<_> = rows
            .map(|row| (of(row, "name"), of(row, "needs_you")))
            .collect();
        all.sort();
        all
    }
}

fn which(all: &[(&str, &str)]) -> Vec<(String, String)> {
    let owned = |(name, needs): &(&str, &str)| ((*name).to_owned(), (*needs).to_owned());
    all.iter().map(owned).collect()
}

/// A zip with a lock that nothing here opens.
fn closed() -> Vec<u8> {
    let mut zip = ZIP.to_vec();
    for at in 0..zip.len() - 4 {
        if zip[at..].starts_with(b"PK\x01\x02") {
            zip[at + 8] |= 1 << 6;
        }
    }
    zip
}

/// Several things wait until their owner lets the locked ones come in by
/// themselves, and then nobody is asked for a password that wouldn't help.
#[tokio::test]
async fn what_waits_and_for_what() {
    let desk = Desk::new();
    desk.plug_in("BLUE", &[]);
    desk.turn_on("BLUE").await;
    let closed = closed();
    let pick = desk.together(&[
        ("closed.zip", &closed),
        ("a.txt", b"a"),
        ("locked.zip", ZIP),
    ]);
    desk.calls(&desk.home(), "HOME");
    let taken = desk.does("bundles", json!({"paths": pick})).await;
    desk.work();
    let id = taken["id"].as_str().unwrap();
    let names = json!(["closed.zip", "locked.zip"]);
    assert_eq!(
        desk.waits(id).await,
        json!({"why": "locked_with_others", "names": names, "can": ["apart"]})
    );
    let typed = json!({"password": "open sesame", "save": false});
    let of = |what: &str| format!("bundles/{id}/{what}");
    desk.refuses(&of("password"), typed.clone(), 409, "not_waiting")
        .await;
    let looked = desk.read_with("look", json!({"paths": pick})).await;
    assert_eq!(looked["already"], taken["id"], "{looked}");

    // Once more is the same wish, and another one has to wait.
    let rest = desk.does(&of("apart"), json!({})).await;
    assert_eq!(desk.does(&of("apart"), json!({})).await, rest);
    desk.refuses(&of("go_on_without"), json!({}), 409, "not_now")
        .await;
    for ask in desk.workspace().asks().unwrap() {
        let Ask::TakeOn(handed) = ask.ask else {
            panic!("only these were asked for");
        };
        assert_eq!(handed.volumes, [Some("HOME".to_owned())], "{handed:?}");
    }
    desk.work();
    // Without a name from its owner, each is called what's in it.
    let apart = [
        ("a.txt", ""),
        ("closed.zip", "unknown_lock"),
        ("locked.zip", "password"),
    ];
    assert_eq!(desk.all().await, which(&apart));
    let rest = desk.bundle(rest["id"].as_str().unwrap()).await;
    assert_eq!(
        (&rest["state"], &rest["files"]),
        (&json!("in_archive"), &json!(1))
    );
    desk.refuses(&of("apart"), json!({}), 404, "no_such_bundle")
        .await;

    let all = desk.read("bundles").await;
    let mut rows = all["bundles"].as_array().unwrap().iter();
    let closed = rows.find(|row| row["name"] == "closed.zip").unwrap();
    let id = closed["id"].as_str().unwrap();
    assert_eq!(desk.waits(id).await["can"], json!(["stop"]));
    desk.refuses(&format!("bundles/{id}/password"), typed, 409, "not_waiting")
        .await;
    desk.does(&format!("bundles/{id}/stop"), json!({})).await;
    desk.work();
    assert_eq!(desk.all().await, which(&[apart[0], apart[2]]));
}

/// The name that its owner gave stays with what isn't locked, or else with the
/// first. One can be stopped before its turn comes, and the others stay.
#[tokio::test]
async fn only_locked_ones() {
    let desk = Desk::new();
    desk.plug_in("BLUE", &[]);
    desk.turn_on("BLUE").await;
    let pick = desk.together(&[("one.zip", ZIP), ("two.zip", ZIP), ("three.zip", ZIP)]);
    let taken = desk.does("bundles", json!({"paths": pick})).await;
    desk.work();
    let of = |what: &str| format!("bundles/{}/{what}", taken["id"].as_str().unwrap());
    desk.does(&of("name"), json!({"name": "mine"})).await;
    desk.does(&of("apart"), json!({})).await;
    let all = desk.read("bundles").await;
    let mut rows = all["bundles"].as_array().unwrap().iter();
    let two = rows.find(|row| row["name"] == "two.zip").unwrap();
    desk.does(
        &format!("bundles/{}/stop", two["id"].as_str().unwrap()),
        json!({}),
    )
    .await;
    // It doesn't come back with another press.
    desk.does(&of("apart"), json!({})).await;
    desk.work();
    let left = [("mine", "password"), ("three.zip", "password")];
    assert_eq!(desk.all().await, which(&left));
}

/// Some of it can be gone by then. The locked ones are brought in once, however
/// often it's asked for.
#[tokio::test]
async fn apart_again_and_again() {
    let desk = Desk::new();
    desk.plug_in("BLUE", &[]);
    desk.turn_on("BLUE").await;
    let pick = desk.together(&[("a.txt", b"a"), ("locked.zip", ZIP)]);
    let taken = desk.does("bundles", json!({"paths": pick})).await;
    desk.work();
    let id = taken["id"].as_str().unwrap();
    let apart = format!("bundles/{id}/apart");
    fs::remove_file(&pick[0]).unwrap();
    let waiting = [("a.txt", "locked_with_others"), ("locked.zip", "password")];
    for _ in 0..2 {
        desk.does(&apart, json!({})).await;
        desk.work();
        assert_eq!(desk.all().await, which(&waiting));
    }
    let all = desk.read("bundles").await;
    let mut rows = all["bundles"].as_array().unwrap().iter();
    let locked = rows.find(|row| row["name"] == "locked.zip").unwrap();
    let route = format!("bundles/{}/password", locked["id"].as_str().unwrap());
    desk.does(&route, json!({"password": "open sesame"})).await;
    desk.work();
    // It's in the archive now, and came after the pick did.
    desk.does(&apart, json!({})).await;
    desk.work();
    assert_eq!(desk.all().await, which(&[waiting[0], ("locked.zip", "")]));
    fs::write(&pick[0], b"a").unwrap();
    desk.does(&apart, json!({})).await;
    desk.work();
    assert_eq!(
        desk.all().await,
        which(&[("a.txt", ""), ("locked.zip", "")])
    );
}

/// The name on record goes along too, also when it wasn't given on a page. What
/// came in by itself since then isn't brought in again.
#[tokio::test]
async fn one_that_is_there_by_itself() {
    let desk = Desk::new();
    desk.plug_in("BLUE", &[]);
    desk.turn_on("BLUE").await;
    let pick = desk.together(&[("a.txt", b"a"), ("locked.zip", ZIP)]);
    let alone = desk.does("bundles", json!({"paths": pick[1..]})).await;
    desk.work();
    let handed = Handed {
        id: "b".repeat(32),
        paths: pick,
        name: Some("mine".to_owned()),
        ..Handed::default()
    };
    desk.workspace().take_on(handed).unwrap();
    let password = format!("bundles/{}/password", alone["id"].as_str().unwrap());
    desk.does(&password, json!({"password": "open sesame"}))
        .await;
    desk.work();
    desk.does(&format!("bundles/{}/apart", "b".repeat(32)), json!({}))
        .await;
    desk.work();
    let all = [("locked.zip", ""), ("mine", "")];
    assert_eq!(desk.all().await, which(&all));
}

/// With nothing else in the pick, it ends once each of them is there.
#[tokio::test]
async fn locked_ones_that_are_there_by_themselves() {
    let desk = Desk::new();
    desk.plug_in("BLUE", &[]);
    desk.turn_on("BLUE").await;
    let pick = desk.together(&[("one.zip", ZIP), ("two.zip", ZIP)]);
    let one = desk.does("bundles", json!({"paths": pick[..1]})).await;
    for are_there in [false, true] {
        let taken = desk.does("bundles", json!({"paths": pick})).await;
        desk.work();
        let apart = format!("bundles/{}/apart", taken["id"].as_str().unwrap());
        let new = desk.does(&apart, json!({})).await;
        assert_eq!(new == one, are_there);
        desk.work();
        let all = [("one.zip", "password"), ("two.zip", "password")];
        assert_eq!(desk.all().await, which(&all));
    }
}

/// What was asked for first goes first, and then nothing else is brought in.
#[tokio::test]
async fn not_after_another_way_out() {
    let desk = Desk::new();
    desk.plug_in("BLUE", &[]);
    desk.turn_on("BLUE").await;
    let pick = desk.together(&[("a.txt", b"a"), ("locked.zip", ZIP)]);
    for other in ["start_over", "stop"] {
        let taken = desk.does("bundles", json!({"paths": pick})).await;
        desk.work();
        let of = |what: &str| format!("bundles/{}/{what}", taken["id"].as_str().unwrap());
        desk.does(&of(other), json!({})).await;
        desk.refuses(&of("apart"), json!({}), 409, "not_now").await;
        desk.work();
        let all = desk.all().await;
        assert_eq!(all.len(), usize::from(other == "start_over"), "{all:?}");
    }
}

/// Once they're back, nobody is asked to bring in what was lost with a drive.
#[tokio::test]
async fn locked_ones_that_were_lost() {
    let desk = Desk::new();
    desk.plug_in("BLUE", &[]);
    let blue = desk.turn_on("BLUE").await;
    let pick = desk.together(&[("one.zip", ZIP), ("two.zip", ZIP)]);
    let mut lost = Vec::new();
    for zip in &pick {
        let taken = desk.does("bundles", json!({"paths": [zip]})).await;
        desk.work();
        let id = taken["id"].as_str().unwrap().to_owned();
        let password = json!({"password": "open sesame"});
        desk.does(&format!("bundles/{id}/password"), password).await;
        desk.work();
        lost.push(id);
    }
    desk.pull_out(&desk.home().parent().unwrap().join("drives/BLUE"));
    desk.does(&format!("places/{blue}/lost"), json!({})).await;
    desk.plug_in("RED", &[]);
    desk.turn_on("RED").await;
    for id in &lost {
        assert_eq!(desk.bundle(id).await["state"], "lost");
    }
    let taken = desk.does("bundles", json!({"paths": pick})).await;
    desk.work();
    let apart = format!("bundles/{}/apart", taken["id"].as_str().unwrap());
    desk.does(&apart, json!({})).await;
    desk.work();
    let all = desk.read("bundles").await;
    for id in &lost {
        let mut rows = all["bundles"].as_array().unwrap().iter();
        let row = rows.find(|row| row["id"] == **id).unwrap();
        assert!(row["again"].is_string(), "{row}");
    }
}

/// What its owner said about a missing part still goes for both halves.
#[tokio::test]
async fn a_locked_part_of_an_export() {
    let desk = Desk::new();
    desk.plug_in("BLUE", &[]);
    desk.turn_on("BLUE").await;
    let part = |number| format!("takeout-20261230T010203Z-00{number}.zip");
    let pick = desk.together(&[(&part(4), b"4"), (&part(2), ZIP)]);
    let taken = desk.does("bundles", json!({"paths": pick})).await;
    desk.work();
    let id = taken["id"].as_str().unwrap();
    assert_eq!(desk.waits(id).await["why"], "missing_part");
    let new = desk
        .does(&format!("bundles/{id}/go_on_without"), json!({}))
        .await;
    desk.work();
    let id = new["id"].as_str().unwrap();
    assert_eq!(desk.waits(id).await["names"], json!([part(2)]));
    let rest = desk.does(&format!("bundles/{id}/apart"), json!({})).await;
    desk.work();
    let all = [(&*part(2), "password"), (&*part(4), "")];
    assert_eq!(desk.all().await, which(&all));
    let rest = desk.bundle(rest["id"].as_str().unwrap()).await;
    assert_eq!(rest["state"], "in_archive", "{rest}");
    assert_eq!(rest["without_parts"], json!([part(1), part(2), part(3)]));
}

/// What can be imported from a locked zip was found out while its password was
/// there. Once it's gone, that says so, and nothing is begun.
#[tokio::test]
async fn importing_from_a_locked_zip() {
    for save in [true, false] {
        let desk = Desk::new();
        desk.plug_in("BLUE", &[]);
        desk.turn_on("BLUE").await;
        let zip = desk.home().join("dates.zip");
        fs::create_dir_all(desk.home()).unwrap();
        fs::write(&zip, include_bytes!("dates.zip")).unwrap();
        let taken = desk.does("bundles", json!({"paths": [zip]})).await;
        let id = taken["id"].as_str().unwrap();
        desk.work();
        let right = json!({"password": "open sesame", "save": save});
        desk.does(&format!("bundles/{id}/password"), right).await;
        desk.work();
        let parts = desk.read(&format!("bundles/{id}/parts")).await;
        let part = &parts["parts"][0];
        assert_eq!(part["name"], "dates.ics", "{parts}");
        assert_eq!(part["needs_password"] == true, !save, "{parts}");
        let import = format!("bundles/{id}/import");
        let files = json!({"files": [part["file"]]});
        match save {
            true => drop(desk.does(&import, files).await),
            false => drop(desk.refuses(&import, files, 409, "needs_password").await),
        }
    }
}

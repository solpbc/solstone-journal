// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A drive that another journal used. Its owner types that one's recovery key
//! once, and everything on it is in this journal.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use solstone_core_backup::{bundle_secret, format_recovery_key_display};

use crate::key::days_ago;
use crate::kit::{Desk, KEY, each};
use crate::new_key::{NEW, THIRD};

/// As somebody types it from paper.
fn typed(key: &str) -> String {
    let shown = format_recovery_key_display(key).unwrap();
    format!(" {} ", shown.to_lowercase())
}

fn all_under(folder: &Path, all: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        match path.is_dir() {
            true => all_under(&path, all),
            false => all.push(path),
        }
    }
}

/// Each file in there, as it is.
fn tree(folder: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut all = Vec::new();
    all_under(folder, &mut all);
    all.sort();
    let read = |path: PathBuf| (path.clone(), fs::read(path).unwrap());
    all.into_iter().map(read).collect()
}

/// The files in there that have a key, however it's written, or what's worked
/// out from it.
fn with_key(folder: &Path, key: &str) -> Vec<PathBuf> {
    let shown = format_recovery_key_display(key).unwrap();
    let secret = bundle_secret(key);
    let words = [key, &shown, &secret].map(str::to_lowercase);
    let mut all = Vec::new();
    all_under(folder, &mut all);
    // The example in there is made with the same one.
    all.retain(|path| !path.ends_with("README.txt"));
    all.retain(|path| {
        let bytes = fs::read(path).unwrap();
        let text = String::from_utf8_lossy(&bytes).to_lowercase();
        words.iter().any(|word| text.contains(word))
    });
    all
}

impl Desk {
    fn blue(&self) -> PathBuf {
        self.home().parent().unwrap().join("drives/BLUE")
    }

    /// On a busy computer, a drive can take longer than it's given to say all of
    /// it. The page asks again then too.
    async fn drive_called(&self, name: &str) -> Value {
        for _ in 0..20 {
            let drives = self.read("drives").await;
            let mut drives = drives["drives"].as_array().unwrap().iter();
            let drive = drives.find(|one| one["name"] == name).unwrap();
            if drive.get("quiet").is_none() {
                return drive.clone();
            }
        }
        panic!("{name} says nothing");
    }

    /// What the drive says of its archive: whose it is, what has to be done
    /// about this journal's own key, and why it can't be used.
    async fn says(&self) -> [Value; 3] {
        let blue = self.drive_called("BLUE").await;
        ["archive", "own", "refused"].map(|name| blue[name].clone())
    }

    async fn pick(&self, more: Value) -> Value {
        let mut pick = json!({"drive": self.number_of("BLUE").await, "kind": "external"});
        for (name, value) in more.as_object().unwrap() {
            pick[name] = value.clone();
        }
        pick
    }

    async fn no(&self, more: Value, code: &str) {
        let pick = self.pick(more).await;
        self.refuses("places", pick, 409, code).await;
        assert!(self.workspace().asks().unwrap().is_empty(), "{code}");
    }

    /// Picks it, and the work in the background does the rest. Gives its place.
    async fn joins(&self, more: Value) -> String {
        let number = self.does("places", self.pick(more).await).await["try"].clone();
        let working = self.read("places/new").await;
        assert_eq!(
            (&working["state"], &working["joins"], &working["step"]),
            (&json!("working"), &json!(true), &json!("reading")),
            "{working}"
        );
        self.work();
        let done = self.read("places/new").await;
        assert_eq!(
            (&done["state"], &done["try"]),
            (&json!("done"), &number),
            "{done}"
        );
        assert!(done.get("step").is_none(), "{done}");
        done["place"].as_str().unwrap().to_owned()
    }

    async fn names(&self) -> Vec<String> {
        let all = self.read("bundles").await;
        assert!(all.get("unlisted").is_none(), "{all}");
        let mut names: Vec<_> = each(&all["bundles"], "name")
            .into_iter()
            .map(str::to_owned)
            .collect();
        names.sort();
        names
    }
}

const NOTHING: [Value; 3] = [Value::Null, Value::Null, Value::Null];

#[tokio::test]
async fn its_key_is_typed_once_and_everything_is_in() {
    let (old, id) = Desk::new().with_a_bundle().await;
    old.typed_all(1);
    let name = format!("bundles/{id}/name");
    old.does(&name, json!({"name": "letters"})).await;
    old.work();
    let blue = old.blue();

    let new = Desk::with_key(NEW);
    new.takes(&blue, &old);
    // Nobody knows when its own was last typed in.
    assert_eq!(
        new.says().await,
        [json!("other"), json!("type"), Value::Null]
    );
    let shown = new.drive_called("BLUE").await;
    assert!(shown["stars"] == 2 && shown.get("already").is_none());
    new.no(json!({}), "needs_key").await;
    for wrong in [&typed(&KEY.replace('7', "8")), &typed(NEW), "0123", ""] {
        new.no(json!({"key": wrong}), "wrong_recovery_key").await;
    }
    let key = typed(KEY);
    new.no(json!({"key": key}), "own_key_needed").await;
    for wrong in [&typed(KEY), "0123"] {
        new.no(json!({"key": key, "own_key": wrong}), "wrong_own_key")
            .await;
    }
    assert!(new.read("now").await["key"]["state"] == "untested");
    assert_eq!(new.read("places/new").await, json!({"state": "none"}));
    assert!(with_key(&new.journal(), KEY).is_empty());

    let both = new.pick(json!({"key": key, "own_key": typed(NEW)})).await;
    let answer = new.does("places", both).await;
    assert_eq!(answer, json!({"try": 1}));
    // It waits to be done, and has no key.
    assert_eq!(new.workspace().asks().unwrap().len(), 1);
    let settings = [new.journal().join("config/journal.json")];
    assert!(with_key(&new.journal(), KEY).is_empty());
    assert_eq!(with_key(&new.journal(), NEW), settings);
    let working = new.read("places/new").await;
    let wants = json!({
        "state": "working", "try": 1, "name": "BLUE", "kind": "external", "joins": true,
        "step": "reading", "steps": [], "drive": new.number_of("BLUE").await,
    });
    assert_eq!(working, wants);
    new.work();

    let done = new.read("places/new").await;
    assert_eq!(done["state"], "done", "{done}");
    let place = done["place"].as_str().unwrap();
    for (key, at) in [(KEY, &[][..]), (NEW, &settings[..])] {
        assert_eq!(with_key(&new.journal(), key), at);
        assert!(with_key(&blue, key).is_empty());
    }
    assert_eq!(new.says().await, NOTHING);
    assert_eq!(new.names().await, ["letters"]);
    let row = new.bundle(&id).await;
    assert_eq!(
        (&row["state"], &row["files"]),
        (&json!("in_archive"), &json!(1))
    );
    // All of it was read back by then, and typing the own key was its test.
    let key = new.stands().await.0;
    let stars = new.bundle(&id).await["stars"].clone();
    assert_eq!((key, stars), (json!("tested"), json!(2)));
    let now = new.read("now").await;
    for none in ["unread", "unlisted", "taken_over", "keep_key"] {
        assert!(now.get(none).is_none(), "{now}");
    }
    let found = new.read(&format!("places/{place}")).await;
    assert_eq!(found["holds"], 1);
    for none in ["coming", "unlisted", "unknown_pieces", "key", "taken_over"] {
        assert!(found.get(none).is_none(), "{found}");
    }
    let hits = new.read("search?q=a.txt").await;
    assert_eq!(hits["names"], json!({id: "letters"}));
}

/// Its drive has nothing any more that says what's in it. That's read from the
/// files then, and nobody knows what else there was.
#[tokio::test]
async fn one_without_its_list() {
    let (old, id) = Desk::new().with_a_bundle().await;
    old.typed_all(1);
    let blue = old.blue();
    let batch = old.journal().join("bundles").join(&id);
    let batch = fs::read(batch.join("batches/1/batch.json")).unwrap();
    let batch: Value = serde_json::from_slice(&batch).unwrap();
    for piece in batch["lists"].as_array().unwrap() {
        let name = piece["name"].as_str().unwrap();
        let folder = blue.join("solstone-archive/pieces").join(&name[..2]);
        fs::remove_file(folder.join(format!("{name}.age"))).unwrap();
    }
    assert!(old.bundle(&id).await.get("no_list").is_none());

    let new = Desk::with_key(NEW);
    new.types_key(NEW, 0);
    new.takes(&blue, &old);
    let place = new.joins(json!({"key": typed(KEY)})).await;
    let row = new.bundle(&id).await;
    assert_eq!(
        (&row["state"], &row["files"], &row["no_list"]),
        (&json!("in_archive"), &json!(1), &json!(true)),
        "{row}"
    );
    // Nobody knows what else there was, so its original always stays.
    let original = new.bundle(&id).await["original"].clone();
    assert_eq!(original, json!({"is": "keep", "why": "files_missing"}));
    let shown = new.read(&format!("places/{place}")).await;
    for none in ["coming", "reading", "unlisted", "unknown_pieces"] {
        assert!(shown.get(none).is_none(), "{shown}");
    }
    let hits = new.read("search?q=a.txt").await;
    assert!(hits["names"].get(&id).is_some(), "{hits}");
    // All there is on the drive is from this one.
    let folders = fs::read_dir(blue.join("solstone-archive/pieces")).unwrap();
    let pieces = folders.flat_map(|folder| fs::read_dir(folder.unwrap().path()).unwrap());
    let there: u64 = pieces
        .map(|piece| piece.unwrap().metadata().unwrap().len())
        .sum();
    let asked = new.read(&format!("bundles/{id}/remove")).await;
    assert_eq!(asked["frees"], there);
}

/// As if it had come in from a drive that only said what it's called.
fn only_has_its_name(desk: &Desk, id: &str) {
    const EMPTY: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
    let batch = desk.journal().join("bundles").join(id).join("batches/1");
    let record = batch.join("batch.json");
    let mut about: Value = serde_json::from_slice(&fs::read(&record).unwrap()).unwrap();
    about["files"] = 0.into();
    about["bytes"] = 0.into();
    about["counts"] = json!({"bytes": 0, "entries": 0, "files": {}, "problems": {}});
    about["no_list"] = json!({"broken_pieces": 1});
    for list in ["contents", "insides"] {
        fs::write(batch.join(list), "").unwrap();
        about[list] = json!({"length": 0, "sha256": EMPTY});
    }
    fs::write(record, about.to_string()).unwrap();
}

/// Nothing says that this was all there ever was. When somebody still has the
/// original, it can come in like any other.
#[tokio::test]
async fn one_that_only_has_its_name() {
    let (desk, id) = Desk::new().with_a_bundle().await;
    only_has_its_name(&desk, &id);
    desk.plug_in("EMPTY", &[]);
    let row = desk.bundle(&id).await;
    assert_eq!(
        (&row["state"], &row["files"], &row["no_list"]),
        (&json!("in_archive"), &json!(0), &json!(true)),
        "{row}"
    );
    let one = json!({"bundle": id});
    desk.refuses("out/look", one, 409, "damaged").await;

    let source = json!({"drive": desk.number_of("OLD").await});
    let look = desk.read_with("look", source).await;
    assert!(look.get("already").is_none(), "{look}");
    let new = desk.bring("OLD").await;
    assert_ne!(new, id);
    desk.work();
    assert_eq!(desk.bundle(&id).await["again"], new);
    let asked = desk.read(&format!("bundles/{id}/remove")).await;
    assert_eq!(
        (&asked["again"], &asked["cannot_compare"]),
        (&json!(new), &json!(true))
    );
    assert!(asked.get("not_in_it").is_none(), "{asked}");
    assert!(asked["frees"].as_u64() > Some(0), "{asked}");
    // How much it frees isn't known then, and it can be removed all the same.
    let pieces = desk.journal().join("bundles").join(&id);
    fs::write(pieces.join("batches/1/pieces"), "junk").unwrap();
    let asked = desk.read(&format!("bundles/{id}/remove")).await;
    assert_eq!(asked["frees"], 0);

    let everything = json!({"everything": true, "drive": desk.number_of("EMPTY").await});
    let look = desk.read_with("out/look", everything.clone()).await;
    assert_eq!((&look["bundles"], &look["files"]), (&json!(1), &json!(1)));
    let stays = &look["not_in"][0];
    assert_eq!(
        (&stays["name"], &stays["why"]),
        (&json!("OLD"), &json!("damaged"))
    );
    desk.does("out", everything).await;
    desk.work();
    let out = desk.read("out").await["out"][0].clone();
    assert_eq!((&out["state"], &out["not_in"][0]), (&json!("done"), stays));
}

/// What's known of it came out, and nobody says that this was all.
#[tokio::test]
async fn one_without_its_list_comes_out() {
    let (desk, id) = Desk::new().with_a_bundle().await;
    let record = desk.journal().join("bundles").join(&id);
    let record = record.join("batches/1/batch.json");
    let mut about: Value = serde_json::from_slice(&fs::read(&record).unwrap()).unwrap();
    about["no_list"] = json!({"broken_pieces": 1});
    about["not_saved"] = 2.into();
    fs::write(record, about.to_string()).unwrap();
    desk.plug_in("EMPTY", &[]);
    let whole = json!({"bundle": id, "drive": desk.number_of("EMPTY").await});
    let look = desk.read_with("out/look", whole.clone()).await;
    assert_eq!(
        (&look["files"], &look["missing"], &look["damaged"]),
        (&json!(1), &json!(0), &json!(2))
    );
    assert_eq!(look["no_list"], true);
    desk.does("out", whole).await;
    desk.work();
    let out = desk.read("out").await["out"][0].clone();
    assert_eq!(
        (&out["state"], &out["no_list"]),
        (&json!("done"), &json!(true))
    );
    // One file of it is that file.
    let files = desk.read(&format!("bundles/{id}/files")).await;
    let one = json!({"bundle": id, "file": files["entries"][0]["id"]});
    let look = desk.read_with("out/look", one).await;
    assert!(look.get("no_list").is_none(), "{look}");

    // It can have had more than what the new one is compared with.
    let place = desk.read("places/new").await["place"].clone();
    let place = place.as_str().unwrap();
    desk.does(&format!("places/{place}/lost"), json!({})).await;
    desk.plug_in("RED", &[]);
    desk.turn_on("RED").await;
    let new = desk.bring("OLD").await;
    desk.work();
    let asked = desk.read(&format!("bundles/{id}/remove")).await;
    assert_eq!(
        (&asked["again"], &asked["cannot_compare"]),
        (&json!(new), &json!(true))
    );
    assert!(asked.get("not_in_it").is_none(), "{asked}");
}

/// The journal that had it stops, says why, and can have it back.
#[tokio::test]
async fn the_other_journal_stops_and_can_have_it_back() {
    let (old, id) = Desk::new().with_a_bundle().await;
    old.typed_all(1);
    let blue = old.blue();
    let was = old.read("places/new").await["place"].clone();
    let new = Desk::with_key(NEW);
    new.types_key(NEW, 0);
    new.takes(&blue, &old);
    assert_eq!(new.says().await, [json!("other"), Value::Null, Value::Null]);
    let theirs = new.joins(json!({"key": typed(KEY)})).await;
    // It saves one more there, and has another that's waiting.
    new.plug_in("MORE", &[("more.txt", "more")]);
    let more = new.bring("MORE").await;
    new.work();
    assert_eq!(new.bundle(&more).await["state"], "in_archive");

    old.takes(&blue, &new);
    old.plug_in("LATE", &[("late.txt", "late")]);
    let late = old.bring("LATE").await;
    let drive = || fs::read(blue.join("solstone-archive/label.json")).unwrap();
    let before = drive();
    old.work();
    assert_eq!(drive(), before);
    let now = old.read("now").await;
    let wants = json!({"code": "taken_over", "place": was});
    assert_eq!((&now["reason"], &now["stars"]), (&wants, &json!(0)));
    assert_eq!(now["next"], json!({"do": "taken_over", "place": was}));
    assert_eq!(now["taken_over"], json!([{"place": was, "name": "BLUE"}]));
    assert!(now.get("unread").is_none() && now.get("newer_key").is_none());
    let shown = old.read(&format!("places/{}", was.as_str().unwrap())).await;
    assert!(shown["taken_over"] == true && shown["there"] == false);
    assert!(shown.get("key").is_none(), "{shown}");
    let waits = old.bundle(&late).await["saving"]["waits"].clone();
    assert_eq!(waits["why"], "taken_over", "{waits}");
    let original = old.bundle(&id).await["original"].clone();
    assert_eq!(original, json!({"is": "keep", "why": "taken_over"}));
    let removing = old.read(&format!("bundles/{id}/remove")).await;
    assert_eq!(removing["places"], json!([]));
    let out = json!({"everything": true});
    assert!(old.read_with("out/look", out).await.get("away").is_none());

    // No drive goes back to a key that it had, so this one changes its own.
    assert_eq!(
        old.says().await,
        [json!("other"), json!("change"), Value::Null]
    );
    let back = json!({"key": typed(NEW), "own_key": typed(KEY)});
    old.no(back, "own_key_first").await;
    old.changes_key_to(THIRD, 0);
    old.types_key(THIRD, 0);
    assert_eq!(old.says().await, [json!("other"), Value::Null, Value::Null]);
    let place = old.joins(json!({"key": typed(NEW)})).await;
    assert_eq!(was, place.as_str());
    assert_eq!(old.names().await, ["LATE", "MORE", "OLD"]);
    let now = old.read("now").await;
    assert!(now.get("taken_over").is_none(), "{now}");
    assert_eq!(old.stands().await.1, 2);

    new.takes(&blue, &old);
    new.does(&format!("places/{theirs}/check"), json!({})).await;
    new.work();
    assert_eq!(new.read("now").await["next"]["do"], "taken_over");
}

/// It takes the key that was typed, and nothing else would do.
#[tokio::test]
async fn a_journal_without_a_key_gets_the_drives() {
    let (old, id) = Desk::new().with_a_bundle().await;
    old.typed_all(1);
    let new = Desk::without_a_key();
    new.takes(&old.blue(), &old);
    let settings = new.journal().join("config/journal.json");
    assert_eq!(new.says().await, [json!("other"), Value::Null, Value::Null]);
    assert_eq!(new.read("now").await["key"], json!({"state": "none"}));
    new.no(json!({}), "no_recovery_key").await;
    let as_own = |key: &str| json!({"key": typed(key), "becomes_own": true});
    new.no(as_own(NEW), "wrong_recovery_key").await;
    // Whoever typed it wasn't told that it would be this journal's own.
    let untold = json!({"key": typed(KEY), "becomes_own": false});
    for untold in [untold, json!({"key": typed(KEY)})] {
        new.no(untold, "not_told").await;
    }
    assert!(!settings.exists());

    // One that was made and never confirmed is a key all the same.
    let made = |key: &str| {
        let key = json!({"backup": {"recovery_key": key, "confirmed_recovery_key": false}});
        fs::create_dir_all(settings.parent().unwrap()).unwrap();
        fs::write(&settings, key.to_string()).unwrap();
        fs::read(&settings).unwrap()
    };
    for own in [NEW, KEY] {
        let before = made(own);
        let key = new.read("now").await["key"].clone();
        assert_eq!(key, json!({"state": "none", "unconfirmed": true}));
        new.no(as_own(KEY), "no_recovery_key").await;
        assert_eq!(fs::read(&settings).unwrap(), before);
    }

    fs::remove_file(&settings).unwrap();
    new.joins(as_own(KEY)).await;
    assert_eq!(new.names().await, ["OLD"]);
    assert_eq!(with_key(&new.journal(), KEY), [settings]);
    let key = new.stands().await.0;
    let stars = new.bundle(&id).await["stars"].clone();
    assert_eq!((key, stars), (json!("tested"), json!(2)));
}

/// With a list for another key beside the ones for the typed key, that one can
/// have been replaced.
#[tokio::test]
async fn a_key_that_doesnt_open_all_of_it_is_nobodys_own() {
    let (old, _) = Desk::new().with_a_bundle().await;
    let (stranger, _) = Desk::with_key(THIRD).with_a_bundle().await;
    let keys = "solstone-archive/keys";
    let list = fs::read_dir(stranger.blue().join(keys)).unwrap().next();
    let list = list.unwrap().unwrap().path();
    let there = old.blue().join(keys).join(list.file_name().unwrap());
    fs::copy(&list, &there).unwrap();
    let new = Desk::without_a_key();
    new.takes(&old.blue(), &old);
    let as_own = json!({"key": typed(KEY), "becomes_own": true});
    new.no(as_own, "no_recovery_key").await;
    assert!(!new.journal().join("config/journal.json").exists());

    // With one of its own, it's used, and says so. That one stays what it is.
    let other = Desk::with_key(NEW);
    other.types_key(NEW, 0);
    other.takes(&old.blue(), &new);
    let as_own = json!({"key": typed(KEY), "becomes_own": true});
    other.no(as_own, "not_told").await;
    let place = other.joins(json!({"key": typed(KEY)})).await;
    assert_eq!(fs::read(&there).unwrap(), fs::read(&list).unwrap());
    let shown = other.read(&format!("places/{place}")).await;
    let key = json!({"is": "current", "waits_for": null, "others": true});
    assert_eq!(shown["key"], key);
}

/// A journal that knows nothing of it, with the key it needs.
#[tokio::test]
async fn the_same_key_is_enough() {
    let (old, id) = Desk::new().with_a_bundle().await;
    old.typed_all(1);
    let new = Desk::new();
    new.typed_all(0);
    new.takes(&old.blue(), &old);
    assert_eq!(
        new.says().await,
        [json!("same_key"), Value::Null, Value::Null]
    );
    new.joins(json!({})).await;
    assert_eq!(new.names().await, ["OLD"]);
    assert_eq!(new.bundle(&id).await["stars"], 2);

    // There, it needs nothing but to be picked again.
    old.takes(&old.blue(), &new);
    let place = old.read("places").await["places"][0]["id"].clone();
    let check = format!("places/{}/check", place.as_str().unwrap());
    old.does(&check, json!({})).await;
    old.work();
    assert_eq!(old.stands().await.2, "taken_over");
    assert_eq!(
        old.says().await,
        [json!("same_key"), Value::Null, Value::Null]
    );
    old.joins(json!({})).await;
    assert_eq!(old.stands().await.1, 2);
}

/// It was pulled out before the work began, and the folder that it was mounted on
/// is still there. Nothing is written to what's under that.
#[tokio::test]
async fn pulled_out_before_it_began() {
    let (old, _) = Desk::new().with_a_bundle().await;
    old.typed_all(1);
    let new = Desk::new();
    new.typed_all(0);
    new.takes(&old.blue(), &old);
    new.does("places", new.pick(json!({})).await).await;
    let ours = old.blue().join("solstone-archive");
    let away = new.home().parent().unwrap().join("away");
    fs::rename(&ours, &away).unwrap();
    new.work();
    let over = new.read("places/new").await;
    assert_eq!(
        (&over["state"], &over["code"]),
        (&json!("failed"), &json!("place_gone"))
    );
    assert!(!ours.exists());
    assert_eq!(new.read("places").await["places"], json!([]));
    // A key that's typed in now isn't for what's there.
    new.no(json!({"key": typed(KEY)}), "drive_gone").await;
    fs::rename(&away, &ours).unwrap();
    new.joins(json!({})).await;
}

/// It was at another computer and comes back. Nobody has to save anything there
/// or check it for the journal to say whose it is now.
#[tokio::test]
async fn back_at_the_computer_it_was_taken_from() {
    for is_off in [false, true] {
        let (old, _) = Desk::new().with_a_bundle().await;
        old.typed_all(1);
        assert_eq!(old.stands().await.1, 2);
        let new = Desk::with_key(NEW);
        new.types_key(NEW, 0);
        new.takes(&old.blue(), &old);
        new.joins(json!({"key": typed(KEY)})).await;
        if !is_off {
            // It sees that it's gone, and nothing says more than that.
            old.work();
            assert_eq!(old.stands().await.1, 2);
        }

        old.takes(&old.blue(), &new);
        if is_off {
            // What's plugged in is what was plugged in when it went off.
            old.work();
            assert_eq!(old.stands().await.1, 2);
            assert!(!old.workspace().has_to_look_for_drives().unwrap());
            old.workspace().forget_looks().unwrap();
        }
        assert!(old.workspace().has_to_look_for_drives().unwrap());
        let there = tree(&old.blue());
        old.work();
        assert_eq!(old.stands().await.1, 0, "{is_off}");
        assert_eq!(old.stands().await.2, "taken_over");
        assert!(tree(&old.blue()) == there);
        assert!(!old.workspace().has_to_look_for_drives().unwrap());
    }
}

fn copy(from: &Path, to: &Path) {
    let mut all = Vec::new();
    all_under(from, &mut all);
    for path in all {
        let to = to.join(path.strip_prefix(from).unwrap());
        fs::create_dir_all(to.parent().unwrap()).unwrap();
        fs::copy(path, to).unwrap();
    }
}

/// The journal as it was before the recovery key was changed: once it has the
/// newer one nothing has to be typed, and without it its own has to change.
#[tokio::test]
async fn a_drive_with_a_newer_key_than_the_journals() {
    let (old, id) = Desk::new().with_a_bundle().await;
    old.typed_all(2);
    let copies = [Desk::without_a_key(), Desk::without_a_key()];
    for one in &copies {
        copy(&old.journal(), &one.journal());
    }
    old.changes_key_to(NEW, 0);
    old.types_key(NEW, 0);
    old.work();
    assert_eq!(old.stands().await.1, 2);
    let blue = old.blue();

    // Its backup was restored with the newer key.
    let [restored, copied] = copies;
    restored.takes(&blue, &old);
    restored.changes_key_to(NEW, 0);
    restored.types_key(NEW, 0);
    assert_eq!(restored.says().await, NOTHING);
    restored.work();
    assert_eq!(restored.stands().await.1, 2);
    assert!(restored.read("now").await.get("taken_over").is_none());

    copied.takes(&blue, &restored);
    copied.work();
    let wants = [json!("newer_key"), json!("change"), Value::Null];
    assert_eq!(copied.says().await, wants);
    let key = json!({"key": typed(NEW), "own_key": typed(KEY)});
    copied.no(key, "own_key_first").await;
    copied.changes_key_to(THIRD, 0);
    copied.types_key(THIRD, 0);
    assert_eq!(
        copied.says().await,
        [json!("other"), Value::Null, Value::Null]
    );
    copied.joins(json!({"key": typed(NEW)})).await;
    assert_eq!(copied.names().await, ["OLD"]);
    assert_eq!(copied.stands().await.1, 2);
    assert_eq!(copied.bundle(&id).await["state"], "in_archive");
}

/// One drive at a time, and its own isn't touched.
#[tokio::test]
async fn not_beside_another_one() {
    let (old, _) = Desk::new().with_a_bundle().await;
    let new = Desk::with_key(NEW);
    new.plug_in("RED", &[]);
    new.plug_in("OURS", &[("b.txt", "b")]);
    new.turn_on("RED").await;
    new.takes(&old.blue(), &old);
    // Nothing is on it yet, so another can take its place.
    assert_eq!(new.says().await[2], Value::Null);
    new.bring("OURS").await;
    new.work();
    let wants = [json!("other"), json!("type"), json!("one_drive")];
    assert_eq!(new.says().await, wants);
    let key = json!({"key": typed(KEY), "own_key": typed(NEW)});
    new.no(key, "one_drive").await;
    assert_eq!(new.names().await, ["OURS"]);
}

/// A drive that stops giving anything back. It says so, and somebody can have it
/// tried again.
#[tokio::test]
async fn what_stopped_is_tried_again() {
    let (old, _) = Desk::new().with_a_bundle().await;
    let new = Desk::with_key(NEW);
    new.types_key(NEW, 0);
    new.takes(&old.blue(), &old);
    let place = new.joins(json!({"key": typed(KEY)})).await;
    let record = new.journal().join(format!("bundles/places/{place}.json"));
    let rests = |rest: Value, done: u64| {
        let mut of: Value = serde_json::from_slice(&fs::read(&record).unwrap()).unwrap();
        of["coming"] = json!({"rest": rest, "done": done, "of": 4});
        fs::write(&record, of.to_string()).unwrap();
    };
    let wait = |why: &str| json!({"state": "waiting", "reason": why});
    let about = format!("places/{place}");
    let again = format!("{about}/try_again");
    let named = json!([{"place": place, "name": "BLUE"}]);

    rests(wait("place_failing"), 3);
    let coming = new.read(&about).await["coming"].clone();
    let wants = json!({"step": "reading", "done": 3, "of": 4, "code": "place_failing"});
    assert_eq!(coming, wants);
    let now = new.read("now").await;
    assert_eq!(now["unread"], named);
    assert_eq!(now["next"], json!({"do": "take_in", "place": place}));
    let stopped = new.read("places/new").await;
    assert_eq!(
        (&stopped["state"], &stopped["code"], &stopped["place"]),
        (&json!("failed"), &json!("place_failing"), &json!(place))
    );
    let number = stopped["try"].as_u64().unwrap() + 1;
    let answer = new.does(&again, json!({})).await;
    assert_eq!(answer["try"], number);
    let working = new.read("places/new").await;
    assert_eq!(
        (&working["state"], &working["try"], &working["place"]),
        (&json!("working"), &json!(number), &json!(place))
    );
    assert!(working.get("code").is_none() && working["name"] == "BLUE");
    // It's under way, and asking twice doesn't make it another.
    assert!(new.does(&again, json!({})).await.get("try").is_none());
    new.work();
    let done = new.read("places/new").await;
    assert_eq!(
        (&done["state"], &done["try"]),
        (&json!("done"), &json!(number))
    );
    assert!(new.read("now").await.get("unread").is_none());

    // The same for bundles without a whole list. Nobody has a page open for it.
    let mut of: Value = serde_json::from_slice(&fs::read(&record).unwrap()).unwrap();
    of["reading"] = json!({"rest": wait("place_failing"), "done": 3, "of": 4});
    of["unlisted"] = json!({"0".repeat(32): 2});
    fs::write(&record, of.to_string()).unwrap();
    new.work();
    assert_eq!(new.read(&about).await["reading"], wants);
    assert_eq!(new.read("now").await["unlisted"], named);
    let count = json!([{"place": place, "name": "BLUE", "count": 1}]);
    assert_eq!(new.read("bundles").await["unlisted"], count);
    assert!(new.does(&again, json!({})).await.get("try").is_none());
    new.work();
    // One that says no name stays like that, and only its drive tells.
    let shown = new.read(&about).await;
    assert!(shown.get("reading").is_none() && shown["unlisted"] == 1);
    for list in ["now", "bundles"] {
        let list = new.read(list).await;
        assert!(list.get("unlisted").is_none(), "{list}");
    }

    // All was looked at, and there's no room for it.
    rests(
        json!({"state": "paused", "reason": {"no_room": {"free_up": 5}}}),
        4,
    );
    let coming = new.read(&about).await["coming"].clone();
    assert_eq!(
        coming,
        json!({"step": "adding", "waits": "room", "free_up": 5})
    );
    assert_eq!(new.read("now").await["next"]["do"], "take_in");
    rests(wait("place_gone"), 0);
    assert_eq!(new.read(&about).await["coming"]["waits"], "drive");
    assert_eq!(new.read("now").await["next"]["do"], "plug_in");

    // Said to be lost, nobody can say what was on it.
    new.does(&format!("{about}/lost"), json!({})).await;
    let places = new.read("places").await["places"].clone();
    assert_eq!(
        (&places[0]["state"], &places[0]["unread"]),
        (&json!("lost"), &json!(true))
    );
}

/// It said nothing when it was picked, so nobody knew that there's something on
/// it that isn't in the journal.
#[tokio::test]
async fn what_comes_in_is_told_all_the_same() {
    let (old, _) = Desk::new().with_a_bundle().await;
    let new = Desk::new();
    new.typed_all(0);
    new.takes(&old.blue(), &old);
    let pick = new.pick(json!({})).await;
    new.drives.are_quiet(true);
    new.does("places", pick).await;
    new.drives.are_quiet(false);
    let working = new.read("places/new").await;
    assert!(working["state"] == "working" && working.get("joins").is_none());
    new.work();
    let done = new.read("places/new").await;
    assert!(done["state"] == "done" && done.get("joins").is_none());
    assert_eq!(new.names().await, ["OLD"]);

    let place = done["place"].as_str().unwrap();
    let record = new.journal().join(format!("bundles/places/{place}.json"));
    let mut of: Value = serde_json::from_slice(&fs::read(&record).unwrap()).unwrap();
    let rest = json!({"state": "paused", "reason": "stopped"});
    of["coming"] = json!({"rest": rest, "done": 1, "of": 4});
    fs::write(&record, of.to_string()).unwrap();
    let coming = new.read("places/new").await;
    let wants = json!({"state": "working", "joins": true, "step": "reading", "done": 1, "of": 4});
    for (name, value) in wants.as_object().unwrap() {
        assert_eq!(&coming[name], value, "{coming}");
    }
}

/// What's worked out from the key is in the one file that says what was asked
/// for, sealed, and goes with that however it ends.
#[tokio::test]
async fn what_was_typed_goes_with_what_was_asked() {
    for (how, code) in [
        ("fine", None),
        ("a day later", Some("needs_key")),
        ("another drive", Some("needs_key")),
        ("an empty drive", Some("place_gone")),
        ("no drive", Some("drive_gone")),
        ("it ends everything", Some("kept_failing")),
    ] {
        let (old, _) = Desk::new().with_a_bundle().await;
        let new = Desk::with_key(NEW);
        new.types_key(NEW, 0);
        let (blue, away) = (old.blue(), old.home().join("away"));
        new.takes(&blue, &old);
        let pick = new.pick(json!({"key": typed(KEY)})).await;
        new.does("places", pick).await;
        let asks = new.journal().join("bundles/.workspace/asks");
        let ask = fs::read_dir(&asks).unwrap().map(|ask| ask.unwrap().path());
        let ask = ask.into_iter().find(|ask| ask.is_file()).unwrap();
        let text = fs::read_to_string(&ask).unwrap();
        let part = |name: &str| {
            let name = format!("\"{name}\":");
            let mut parts = text.split(&name);
            let part = parts.nth(1).unwrap().trim_start().trim_start_matches('"');
            part.split('"').next().unwrap().to_owned()
        };
        let sealed = part("sealed");
        assert!(sealed.len() > 100, "{text}");
        let has_it = || {
            let mut all = Vec::new();
            all_under(old.home().parent().unwrap(), &mut all);
            all_under(new.home().parent().unwrap(), &mut all);
            let has = |path: &PathBuf| {
                String::from_utf8_lossy(&fs::read(path).unwrap()).contains(&sealed)
            };
            all.retain(has);
            all
        };
        assert_eq!(has_it(), std::slice::from_ref(&ask));
        match how {
            // The journal was off for that long.
            "a day later" => {
                let before = jiff::Timestamp::from_second(days_ago(1) - 5).unwrap();
                let text = text.replace(&part("at"), &before.to_string());
                fs::write(&ask, text).unwrap();
            }
            "another drive" => {
                let (third, _) = Desk::with_key(THIRD).with_a_bundle().await;
                fs::rename(&blue, &away).unwrap();
                fs::rename(third.blue(), &blue).unwrap();
            }
            "an empty drive" => {
                fs::rename(&blue, &away).unwrap();
                fs::create_dir(&blue).unwrap();
            }
            "no drive" => fs::rename(&blue, &away).unwrap(),
            "it ends everything" => {
                let asked = new.workspace().asks().unwrap().remove(0);
                for _ in 0..5 {
                    assert!(new.workspace().begins(asked.name(), 0).unwrap());
                }
            }
            _ => {}
        }
        new.work();
        assert!(has_it().is_empty(), "{how}");
        let ended = new.read("places/new").await;
        assert_eq!(ended["code"].as_str(), code, "{how}: {ended}");
        assert!(with_key(&new.journal(), KEY).is_empty(), "{how}");
        if code.is_some() {
            assert_eq!(new.read("now").await["archive"], "can_turn_on", "{how}");
        }
    }
}

/// Whatever comes of it after that changes nothing, and nobody is told that it
/// worked.
#[tokio::test]
async fn a_drive_that_takes_too_long() {
    let (old, _) = Desk::new().with_a_bundle().await;
    let new = Desk::without_a_key();
    new.takes(&old.blue(), &old);
    let key = json!({"key": typed(KEY), "becomes_own": true});
    let pick = new.pick(key).await;
    new.drives.are_quiet(true);
    new.refuses("places", pick, 409, "drive_quiet").await;
    new.drives.are_quiet(false);
    assert_eq!(new.says().await, [json!("other"), Value::Null, Value::Null]);
    assert!(!new.journal().join("config/journal.json").exists());
    assert!(new.workspace().asks().unwrap().is_empty());
    assert_eq!(new.read("places/new").await, json!({"state": "none"}));
}

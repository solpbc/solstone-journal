// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The test of the recovery key, and what a bundle says for as long as it
//! hasn't been passed.

use std::collections::BTreeMap;
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

use axum::http::Method;
use jiff::Timestamp;
use serde_json::{Value, json};
use solstone_core_backup::{KeyAnswer, note_recovery_key_shown, try_recovery_key};

use crate::kit::{Desk, KEY};

const DAY: i64 = 24 * 60 * 60;

pub fn days_ago(days: i64) -> i64 {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    i64::try_from(now.as_secs()).unwrap() - days * DAY
}

impl Desk {
    /// The owner passed the test this many days ago.
    pub fn typed_all(&self, days: i64) {
        let all = KeyAnswer::All(KEY.to_owned());
        let right = try_recovery_key(&self.journal(), &all, days_ago(days)).unwrap();
        assert_eq!(right, Ok(true));
    }

    /// Archive with one bundle in it, on one external drive, for so long that
    /// it counts.
    pub async fn with_a_bundle(self) -> (Self, String) {
        self.plug_in("BLUE", &[]);
        self.plug_in("OLD", &[("a.txt", "a")]);
        self.turn_on("BLUE").await;
        let id = self.bring("OLD").await;
        self.work();
        assert!(self.stands().await.1.is_null());
        self.is_old(&id);
        (self, id)
    }

    /// It has been there for so long that it counts.
    pub fn is_old(&self, id: &str) {
        let record = self.journal().join("bundles").join(id).join("bundle.json");
        let mut about: Value = serde_json::from_slice(&fs::read(&record).unwrap()).unwrap();
        let added = Timestamp::from_second(days_ago(20)).unwrap();
        about["added"] = added.to_string().into();
        fs::write(record, about.to_string()).unwrap();
    }

    /// How the key stands, the stars of everything, and what to do next.
    pub async fn stands(&self) -> (Value, Value, Value) {
        let now = self.read("now").await;
        (
            now["key"]["state"].clone(),
            now["stars"].clone(),
            now["next"]["do"].clone(),
        )
    }

    async fn why_keep(&self, id: &str) -> Value {
        self.bundle(id).await["original"]["why"].clone()
    }
}

/// The groups with these numbers, as somebody would copy them from paper.
fn groups(asked: &Value) -> BTreeMap<String, String> {
    groups_of(KEY, asked)
}

pub fn groups_of(key: &str, asked: &Value) -> BTreeMap<String, String> {
    let of = |group: &Value| {
        let at = usize::try_from(group.as_u64().unwrap()).unwrap();
        let group = key[4 * (at - 1)..4 * at].to_lowercase();
        (at.to_string(), format!(" {group} "))
    };
    asked["groups"].as_array().unwrap().iter().map(of).collect()
}

#[tokio::test]
async fn the_first_time_all_of_it() {
    let (desk, id) = Desk::new().with_a_bundle().await;
    assert_eq!(
        desk.stands().await,
        (json!("untested"), json!(0), json!("test_key"))
    );
    assert_eq!(desk.why_keep(&id).await, "key_untested");
    assert_eq!(desk.read("key/test").await, json!({"ask": "all"}));

    // Nothing is kept of a wrong one, and there's no limit to trying.
    for wrong in ["", "0123", &KEY.replace('7', "8")] {
        let tried = desk.read_with("key/test", json!({"key": wrong})).await;
        assert_eq!(tried, json!({"right": false}));
    }
    let two = json!({"groups": {"1": "0123", "2": "4567"}});
    desk.refuses("key/test", two, 409, "not_asked").await;
    for neither in [json!({}), json!({"key": KEY, "groups": {}})] {
        desk.refuses("key/test", neither, 400, "invalid_request")
            .await;
    }
    assert_eq!(desk.stands().await.0, "untested");

    let typed: Vec<_> = KEY.as_bytes().chunks(4).collect();
    let typed = String::from_utf8(typed.join(&b' ')).unwrap().to_lowercase();
    let tried = desk.read_with("key/test", json!({"key": typed})).await;
    assert_eq!(tried, json!({"right": true}));
    let (state, stars, next) = desk.stands().await;
    assert_eq!((state, stars), (json!("tested"), json!(2)));
    assert_ne!(next, "test_key");
    let key = desk.read("now").await["key"].clone();
    assert!(key["tested"].is_string() && key["due"].is_string(), "{key}");
    assert_eq!(desk.why_keep(&id).await, "only_place");
    assert_eq!(desk.bundle(&id).await["stars"], 2);

    let (status, answer) = desk.get("key/test").await;
    assert_eq!((status, &answer["reason_code"]), (409, &json!("not_asked")));
    desk.refuses("key/test", json!({"key": KEY}), 409, "not_asked")
        .await;
}

/// It can have been copied from the screen, so this says little about paper.
#[tokio::test]
async fn a_key_that_was_just_on_the_screen() {
    let (desk, id) = Desk::new().with_a_bundle().await;
    note_recovery_key_shown(&desk.journal(), days_ago(0)).unwrap();
    desk.read_with("key/test", json!({"key": KEY})).await;
    assert_eq!(desk.stands().await.0, "tested");
    assert_eq!(desk.stands().await.1, 2);
    assert_eq!(desk.why_keep(&id).await, "key_again");

    // The same two weeks ago.
    let (desk, id) = Desk::new().with_a_bundle().await;
    note_recovery_key_shown(&desk.journal(), days_ago(15)).unwrap();
    desk.typed_all(15);
    assert_eq!(
        desk.stands().await,
        (json!("due"), json!(2), json!("test_key"))
    );
    assert_eq!(desk.why_keep(&id).await, "key_again");
    let asked = desk.read("key/test").await;
    let right = json!({"groups": groups(&asked)});
    assert_eq!(
        desk.read_with("key/test", right).await,
        json!({"right": true})
    );
    assert_eq!(desk.stands().await.0, "tested");
    assert_eq!(desk.why_keep(&id).await, "only_place");
}

#[tokio::test]
async fn later_on_two_groups_of_it() {
    let (desk, id) = Desk::new().with_a_bundle().await;
    desk.typed_all(366);
    assert_eq!(
        desk.stands().await,
        (json!("due"), json!(2), json!("test_key"))
    );
    let asked = desk.read("key/test").await;
    assert_eq!(
        (&asked["ask"], &asked["of"]),
        (&json!("groups"), &json!(16))
    );
    // It's the same question until it was answered.
    assert_eq!(desk.read("key/test").await, asked);
    let right = groups(&asked);
    assert_eq!(right.len(), 2);
    let mut wrong = right.clone();
    wrong.values_mut().for_each(|typed| *typed = "ZZZZ".into());
    let tried = desk.read_with("key/test", json!({"groups": wrong})).await;
    assert_eq!(tried, json!({"right": false}));
    let one: BTreeMap<_, _> = right.iter().take(1).collect();
    for other in [json!({"groups": one}), json!({"key": KEY})] {
        desk.refuses("key/test", other, 409, "not_asked").await;
    }
    assert_eq!(desk.stands().await.0, "due");
    let tried = desk.read_with("key/test", json!({"groups": right})).await;
    assert_eq!(tried, json!({"right": true}));
    assert_eq!(desk.stands().await.0, "tested");

    // After ninety days without it, nothing counts any more.
    let (desk, other) = Desk::new().with_a_bundle().await;
    assert_ne!(other, id);
    desk.typed_all(365 + 91);
    assert_eq!(
        desk.stands().await,
        (json!("overdue"), json!(0), json!("test_key"))
    );
    assert_eq!(desk.why_keep(&other).await, "key_untested");
}

/// Any of the owner's devices will do, and without a key there's nothing to
/// type.
#[tokio::test]
async fn typed_on_a_phone() {
    let desk = Desk::new();
    let ask = desk.on_a_phone(Method::GET, "key/test", Value::Null).await;
    assert_eq!(ask, (200, json!({"ask": "all"})));
    let typed = |key: &str| json!({"key": key});
    let wrong = typed(&KEY.replace('0', "1"));
    let tried = desk.on_a_phone(Method::POST, "key/test", wrong).await;
    assert_eq!(tried, (200, json!({"right": false})));
    assert_eq!(desk.stands().await.0, "untested");
    let tried = desk.on_a_phone(Method::POST, "key/test", typed(KEY)).await;
    assert_eq!(tried, (200, json!({"right": true})));
    assert_eq!(desk.stands().await.0, "tested");
    let desk = Desk::without_a_key();
    let (status, answer) = desk.get("key/test").await;
    assert_eq!(
        (status, &answer["reason_code"]),
        (409, &json!("no_recovery_key"))
    );
}

/// Two windows are open, and both show the same question. Whoever is second
/// with the answer hears that it isn't asked any more.
#[tokio::test]
async fn two_windows_at_once() {
    let desk = Desk::new();
    let typed = json!({"key": KEY});
    let (one, other) = tokio::join!(
        desk.post("key/test", typed.clone()),
        desk.on_a_phone(Method::POST, "key/test", typed)
    );
    let mut all = [one, other];
    all.sort_by_key(|(status, _)| *status);
    assert_eq!(all[0], (200, json!({"right": true})));
    assert_eq!(
        (all[1].0, &all[1].1["reason_code"]),
        (409, &json!("not_asked"))
    );
    assert_eq!(desk.stands().await.0, "tested");
}

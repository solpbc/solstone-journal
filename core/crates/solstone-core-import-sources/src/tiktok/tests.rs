// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use crate::zip_names::fixtures::{ascii, build_zip};
use jiff::civil::date;
use serde_json::Value;
use std::fs;

fn review(data: &[u8], answers: &[(&str, &str)]) -> io::Result<Vec<ProductPlan>> {
    let root = tempfile::tempdir()?;
    let file = root.path().join("input");
    fs::write(&file, data)?;
    let choices = answers
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    plan(
        &file,
        root.path(),
        &choices,
        &TimeZone::get("America/Denver").unwrap(),
        date(2026, 1, 2),
        "20260102_010000",
    )
}

#[test]
fn old_and_new_activity_are_opt_in_and_use_the_journal_day() {
    let data = json!({
        "Activity":{"Video Browsing History":{"VideoList":[{"Date":"2026-01-02 01:02:03","VideoLink":"https://example.org/a"}]}},
        "Likes and Favorites":{
            "Like List":{"ItemFavoriteList":[{"date":"2026-01-02 01:02:03","link":"https://example.org/a"}]},
            "Favorite Videos":{"FavoriteVideoList":[{"Date":"2026-01-02 01:02:03","Link":"https://example.org/a"}]},
            "Favorite Sounds":{"FavoriteSoundList":[{"Date":"2026-01-02 01:02:03","Link":"https://example.org/sound"}]}},
        "Comment":{"Comments":{"CommentsList":[{"Date":"2026-01-02T01:02:03-07:00","Comment":"a good day"},{"Date":"2026-01-04 12:00:00","Comment":"future"},{"Comment":"no date"}]}},
        "Video":{"Videos":{"VideoList":[{"Date":"2026-01-02 01:02:03 UTC","Link":"https://example.org/a","Title":"Winter","extra":"secret"}]}},
        "Your Activity":{"Login History":{"LoginHistoryList":[{"IP":"secret"}]}},
        "Unrecognized Activity":{"List":["secret"]}
    });
    let bytes = serde_json::to_vec(&data).unwrap();
    let zip = build_zip(&[
        ascii("data/user_data.json", &bytes),
        ascii("picture.jpg", b"secret"),
    ]);
    let plans = review(&zip, &[]).unwrap();
    let p = &plans[0];
    assert_eq!(p.entries, 2);
    assert_eq!(p.items[0]["date"], "20260101");
    assert_eq!(p.items[0]["title"], "Winter");
    assert_eq!(p.items[1]["date"], "20260102");
    assert_eq!(p.items[1]["title"], "a good day");
    assert_eq!(p.choices.len(), 3);
    assert!(p.choices.iter().all(|c| c["selected"] == "no"));
    assert!(!p.files.iter().any(|f| f.contents.contains("secret")));
    assert!(!p.lines.join(" ").contains("secret"));
    for (name, count) in [
        ("unreadable", "1"),
        ("sections", "2"),
        ("fields", "1"),
        ("files", "1"),
        ("outside", "1"),
    ] {
        assert!(
            p.lines.contains(&CHATS.detail(name, count)),
            "{name} {:?}",
            p.lines
        );
    }
    let plans = review(
        &bytes,
        &[("watch", "yes"), ("likes", "yes"), ("favorites", "yes")],
    )
    .unwrap();
    let p = &plans[0];
    assert_eq!(p.entries, 6);
    let passages: BTreeSet<_> = p
        .items
        .iter()
        .filter_map(|r| r["social_text"].as_str())
        .collect();
    assert_eq!(
        passages
            .iter()
            .filter(|s| s.contains("https://example.org/a"))
            .count(),
        4
    );
}

#[test]
fn refuses_wrong_format_and_multiple_exports() {
    for input in [b"Date: 2026-01-01".to_vec(), b"{}".to_vec()] {
        assert_eq!(
            review(&input, &[]).err().unwrap().kind(),
            io::ErrorKind::InvalidData
        );
    }
    let valid = br#"{"Comment":{"Comments":{"CommentsList":[{"Date":"2026-01-01 18:00:00","Comment":"hello"}]}}}"#;
    let names = ["user_data.json", "user_data_tiktok.json"];
    for name in names {
        assert_eq!(
            review(&build_zip(&[ascii(name, valid)]), &[]).unwrap()[0].entries,
            1
        );
    }
    let both = build_zip(&names.map(|name| ascii(name, valid)));
    assert_eq!(
        review(&both, &[]).err().unwrap().to_string(),
        copy("several")
    );
}

#[test]
fn participation_precedes_the_date_limit_and_identity_is_never_guessed() {
    let mut data = json!({
    "Profile":{"Profile Information":{"ProfileMap":{"userName":"@ROBIN"}}},
    "Direct Messages":{"Chat History":{"ChatHistory":{
        "Chat History with kai:":[
            {"Date":"2025-06-01 10:30:00","From":"kai","Content":"still here"},
            {"Date":"2022-06-01 10:30:00","From":"robin","Content":"old words"}],
        "Chat History with left:":[{"Date":"2025-06-01 10:30:00","From":"left","Content":"unsolicited"}]
    }}}});
    let run = |data: &Value, answers: &[(&str, &str)]| {
        review(&serde_json::to_vec(data).unwrap(), answers).unwrap()
    };
    let p = run(&data, &[("chats", "1")]);
    assert_eq!(p.iter().map(|p| p.entries).sum::<usize>(), 1);
    let words = &p.last().unwrap().files[0].contents;
    assert!(
        words.contains("still here")
            && !words.contains("old words")
            && !words.contains("unsolicited")
    );
    for profile in [json!("changed"), Value::Null] {
        data["Profile"]["Profile Information"]["ProfileMap"]["userName"] = profile;
        let ask = run(&data, &[("chats", "all")]);
        assert!(!ask[0].ready);
        let choice = ask[0].choices.iter().find(|c| c["key"] == "you").unwrap();
        let who = choice["options"]
            .as_array()
            .unwrap()
            .iter()
            .find(|o| o["label"] == "robin")
            .unwrap();
        let answer = run(
            &data,
            &[("chats", "all"), ("you", who["value"].as_str().unwrap())],
        );
        assert!(answer[0].ready);
        assert_eq!(answer.iter().map(|p| p.entries).sum::<usize>(), 2);
    }
}

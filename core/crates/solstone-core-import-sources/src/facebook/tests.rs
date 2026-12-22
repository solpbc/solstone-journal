// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::io::Write;

use serde_json::{Value, json};
use tempfile::NamedTempFile;

use super::*;
use crate::zip_names::fixtures::{ascii, build_zip};

const T: i64 = 1_500_000_000;

fn zip(files: &[(&str, &[u8])]) -> NamedTempFile {
    let mut file = NamedTempFile::new().unwrap();
    file.write_all(&build_zip(
        &files
            .iter()
            .map(|(name, data)| ascii(name, data))
            .collect::<Vec<_>>(),
    ))
    .unwrap();
    file
}

fn contents(files: &[(&str, Value)]) -> Contents {
    let bytes: Vec<_> = files
        .iter()
        .map(|(name, value)| (*name, value.to_string().into_bytes()))
        .collect();
    let file = zip(&bytes
        .iter()
        .map(|(n, b)| (*n, b.as_slice()))
        .collect::<Vec<_>>());
    let mut export = Export::open(file.path()).unwrap().unwrap();
    assert_eq!(export.refusal(), None);
    read(&mut export).unwrap()
}

fn post(at: i64, words: &str) -> Value {
    json!({"timestamp": at, "data": [{"post": words}]})
}

const POSTS: &str = "your_facebook_activity/posts/your_posts__check_ins__photos_and_videos_1.json";

#[test]
fn only_facebook_exports_are_claimed() {
    let claimed: &[&str] = &[
        POSTS,
        "facebook-ada/your_activity_across_facebook/posts/your_posts_1.json",
        "posts/your_posts_1.json",
        "your_facebook_activity/posts/your_posts_1.html",
        "your_facebook_activity/posts/media/photo.jpg",
    ];
    for name in claimed {
        assert!(claims_path(zip(&[(name, b"[]")]).path()), "{name}");
    }
    let others: &[&[&str]] = &[
        &["posts/posts.xml"],
        &["posts/123456.html"],
        &["messages/inbox/ada_1/message_1.json"],
        &[
            "your_instagram_activity/comments/comments.json",
            "comments/comments.json",
        ],
        &["Takeout/Keep/note.json"],
        &["calendar.ics"],
    ];
    for names in others {
        let files: Vec<(&str, &[u8])> = names.iter().map(|n| (*n, &b"[]"[..])).collect();
        assert!(!claims_path(zip(&files).path()), "{names:?}");
    }
    let mut plain = NamedTempFile::new().unwrap();
    plain.write_all(b"your_facebook_activity/").unwrap();
    assert!(!claims_path(plain.path()));
}

#[test]
fn each_unusable_export_says_why() {
    let why = |names: &[&str]| {
        let files: Vec<(&str, &[u8])> = names.iter().map(|n| (*n, &b"[]"[..])).collect();
        Export::open(zip(&files).path()).unwrap().unwrap().refusal()
    };
    assert_eq!(
        why(&["your_facebook_activity/posts/your_posts_1.html"]),
        Some(Refusal::Html)
    );
    assert_eq!(
        why(&["your_facebook_activity/posts/media/a.jpg"]),
        Some(Refusal::MediaOnly)
    );
    assert_eq!(
        why(&["your_facebook_activity/polls/polls_you_voted_on.json"]),
        Some(Refusal::Nothing)
    );
    assert_eq!(
        why(&[
            "a/your_facebook_activity/posts/your_posts_1.json",
            "b/your_facebook_activity/posts/your_posts_1.json"
        ]),
        Some(Refusal::SeveralExports)
    );
    assert_eq!(
        why(&[
            "a/your_facebook_activity/posts/your_posts_1.json",
            "a/your_activity_across_facebook/comments_and_reactions/comments.json"
        ]),
        None
    );
}

#[test]
fn hostile_members_are_refused() {
    for name in [
        "../your_facebook_activity/posts/x.json",
        "/your_facebook_activity/a.json",
        "C:/your_facebook_activity/a.json",
        "your_facebook_activity//a.json",
    ] {
        assert!(
            Export::open(zip(&[(POSTS, b"[]"), (name, b"[]")]).path()).is_err(),
            "{name}"
        );
    }
    assert!(Export::open(zip(&[(POSTS, b"[]"), (POSTS, b"[]")]).path()).is_err());
}

#[test]
fn a_sign_in_cookie_is_never_among_the_files_read() {
    let file = zip(&[
        (POSTS, b"[]"),
        (
            "security_and_login_information/device_login_cookies.json",
            b"secret",
        ),
        (
            "security_and_login_information/browser_cookies.json",
            b"secret",
        ),
    ]);
    let export = Export::open(file.path()).unwrap().unwrap();
    assert_eq!(export.files.len(), 1);
    assert!(
        archive::FILES
            .iter()
            .all(|(path, _)| !path.contains("cookie"))
    );
}

#[test]
fn words_are_repaired_once_and_mentions_become_names() {
    let found = contents(&[(
        POSTS,
        json!([
            post(T, "caf\u{c3}\u{a9} \u{f0}\u{9f}\u{8c}\u{9e}"),
            post(T + 1, "already café"),
            post(T + 2, "日本 stays"),
            post(T + 3, "with @[123:2048:Ada Lovelace] and @[not one]"),
        ]),
    )]);
    let words: Vec<_> = found.records.iter().map(|r| r.words.as_str()).collect();
    assert_eq!(
        words,
        [
            "café 🌞",
            "already café",
            "日本 stays",
            "with Ada Lovelace and @[not one]"
        ]
    );
}

#[test]
fn a_post_keeps_its_place_link_tags_and_given_date() {
    let found = contents(&[(
        POSTS,
        json!({"timestamp": T, "title": "Ada was at the lab.",
            "data": [{"post": "hello"}, {"backdated_timestamp": 1_400_000_000}],
            "attachments": [{"data": [
                {"place": {"name": "The Lab"}}, {"place": {"name": "The Lab", "url": "x"}},
                {"external_context": {"url": "https://example.org"}},
                {"media": {"uri": "a.jpg"}}]}],
            "tags": [{"name": "Grace"}]}),
    )]);
    let [record] = &found.records[..] else {
        panic!("one bare record")
    };
    assert_eq!((record.surface, record.at), (Surface::Post, T));
    assert_eq!(record.place, "The Lab");
    assert_eq!(record.links, ["https://example.org"]);
    assert_eq!(record.tagged, ["Grace"]);
    assert_eq!(record.dated, "2014-05-13");
    assert_eq!(record.pictures, 1);
}

#[test]
fn copies_in_several_files_are_one_record() {
    let found = contents(&[
        (
            POSTS,
            json!([{"timestamp": T, "data": [{"post": "lunch"}],
            "attachments": [{"data": [{"place": {"name": "Cafe"}}]}]}]),
        ),
        (
            "your_facebook_activity/posts/check-ins.json",
            json!({"timestamp": T, "label_values": [{"label": "Message", "value": "lunch"},
            {"label": "Location", "value": "Cafe"}]}),
        ),
        (
            "your_facebook_activity/comments_and_reactions/likes_and_reactions.json",
            json!([{"timestamp": T, "label_values": [{"label": "Reaction", "value": "Like"}]}]),
        ),
        (
            "your_facebook_activity/comments_and_reactions/likes_and_reactions_1.json",
            json!([{"timestamp": T, "title": "Ada likes a post.",
            "data": [{"reaction": {"reaction": "LIKE", "actor": "Ada"}}]}]),
        ),
        (
            "your_facebook_activity/events/your_event_responses.json",
            json!({"event_responses_v2": {
            "events_joined": [{"name": "Party", "start_timestamp": T, "end_timestamp": T + 60},
                              {"name": "Other party", "start_timestamp": T}],
            "events_declined": [{"name": "Dull", "start_timestamp": T}]}}),
        ),
        (
            "your_facebook_activity/events/events_you_hosted.json",
            json!([{"label_values": [{"label": "Name", "value": "Party"},
            {"label": "Start time", "timestamp_value": T}]}]),
        ),
    ]);
    let shape: Vec<_> = found
        .records
        .iter()
        .map(|r| (r.surface, r.name.as_str(), r.hosted))
        .collect();
    assert_eq!(
        shape,
        [
            (Surface::Post, "", false),
            (Surface::Event, "Other party", false),
            (Surface::Event, "Party", true),
            (Surface::Reaction, "LIKE", false),
        ]
    );
    assert_eq!(found.records[2].until, Some(T + 60));
}

#[test]
fn equal_seconds_junk_times_and_bad_files_are_all_accounted_for() {
    let good = json!([post(T, "one"), post(T, "two"), post(0, "x"), post(-62_169_958_800, "x"),
        {"unknown": true}])
    .to_string();
    let file = zip(&[
        (POSTS, good.as_bytes()),
        (
            "your_facebook_activity/comments_and_reactions/comments.json",
            b"{broken",
        ),
        (
            "your_facebook_activity/posts/trash.json",
            br#"[{"timestamp":1500000000}]"#,
        ),
        (
            "your_facebook_activity/messages/inbox/ada_1/message_1.json",
            b"{}",
        ),
    ]);
    let mut export = Export::open(file.path()).unwrap().unwrap();
    assert_eq!(export.chats, 1);
    let found = read(&mut export).unwrap();
    assert_eq!(found.records.len(), 2);
    assert_eq!((found.undated, found.unrecognized, found.trash), (2, 1, 1));
    assert_eq!(found.unreadable, ["comments_and_reactions/comments.json"]);
}

#[test]
fn an_export_in_another_language_gives_the_same_records() {
    let export =
        |message: &str, reaction: &str| {
            contents(&[
            ("your_facebook_activity/posts/check-ins.json",
             json!([{"timestamp": T, "label_values": [{"label": message, "value": "lunch"}]}])),
            ("your_facebook_activity/comments_and_reactions/likes_and_reactions.json",
             json!([{"timestamp": T, "label_values": [{"label": reaction, "value": "Like"},
                {"label": "URL", "value": "https://e.org", "href": "https://e.org"}]}])),
        ])
        .records
        };
    let english = export("Message", "Reaction");
    assert_eq!(english.len(), 2);
    let german = export("Nachricht", "Reaktion");
    assert_eq!(english[0], german[0]);
    assert_eq!(english[1].at, german[1].at);
}

mod planning {
    use super::*;
    use crate::facebook::plan::sort_new;
    use crate::takeout::plan::ProductPlan;
    use jiff::civil::date;
    use std::collections::BTreeMap;
    use std::path::Path;

    fn planned(
        journal: &Path,
        file: &Path,
        choices: &[(&str, &str)],
    ) -> std::io::Result<Vec<ProductPlan>> {
        let choices = choices
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect();
        plan(
            file,
            journal,
            &choices,
            &jiff::tz::TimeZone::UTC,
            date(2020, 1, 1),
        )
    }

    fn file(files: &[(&str, Value)]) -> NamedTempFile {
        let bytes: Vec<_> = files
            .iter()
            .map(|(name, value)| (*name, value.to_string().into_bytes()))
            .collect();
        zip(&bytes
            .iter()
            .map(|(n, b)| (*n, b.as_slice()))
            .collect::<Vec<_>>())
    }

    fn records(rows: &[Value]) -> Vec<Record> {
        contents(&[(POSTS, json!(rows))]).records
    }

    /// Hold every record of `first` as a finished import would.
    fn held(first: &ProductPlan) -> BTreeMap<(Surface, i64), Vec<String>> {
        let mut held: BTreeMap<_, Vec<String>> = BTreeMap::new();
        for row in first.records.as_array().unwrap() {
            let surface = serde_json::from_value(row["surface"].clone()).unwrap();
            held.entry((surface, row["at"].as_i64().unwrap()))
                .or_default()
                .push(row["content"].as_str().unwrap().to_owned());
        }
        held
    }

    #[test]
    fn a_later_export_adds_only_what_is_new_and_counts_edits() {
        let journal = tempfile::tempdir().unwrap();
        let first = file(&[(POSTS, json!([post(T, "one"), post(T + 9, "two")]))]);
        let first = &planned(journal.path(), first.path(), &[]).unwrap()[0];
        assert_eq!(first.entries, 2);
        let held = held(first);

        let same = sort_new(records(&[post(T, "one"), post(T + 9, "two")]), &held).unwrap();
        assert_eq!((same.new.len(), same.already, same.edited), (0, 2, 0));
        let edited = sort_new(records(&[post(T, "one!"), post(T + 9, "two")]), &held).unwrap();
        assert_eq!((edited.new.len(), edited.already, edited.edited), (0, 1, 1));
        let neighbor = sort_new(records(&[post(T, "beside"), post(T, "one")]), &held).unwrap();
        assert_eq!(neighbor.new.len(), 1);
        assert_eq!(neighbor.new[0].words, "beside");
    }

    #[test]
    fn events_at_one_start_time_stay_apart_and_wait_until_they_happen() {
        let journal = tempfile::tempdir().unwrap();
        let events = |names: &[(&str, i64)]| {
            let rows: Vec<_> = names
                .iter()
                .map(|(name, at)| json!({"name": name, "start_timestamp": at}))
                .collect();
            file(&[(
                "your_facebook_activity/events/your_event_responses.json",
                json!({"event_responses_v2": {"events_joined": rows}}),
            )])
        };
        let far = 2_000_000_000;
        let plans = planned(
            journal.path(),
            events(&[("A", T), ("C", T), ("D", far)]).path(),
            &[],
        )
        .unwrap();
        assert_eq!((plans[0].entries, plans[1].entries), (0, 2));
        assert_eq!(plans[1].source, "ics");
        let keys: Vec<_> = plans[1].files.iter().map(|f| f.segment.as_str()).collect();
        assert_eq!(keys, ["024000_299", "024000_298"]);
        assert_eq!(
            plans[0]
                .lines
                .iter()
                .filter(|line| line.contains("happened yet"))
                .count(),
            1
        );

        let mut export = Export::open(events(&[("B", T)]).path()).unwrap().unwrap();
        let left = sort_new(read(&mut export).unwrap().records, &held(&plans[1])).unwrap();
        assert_eq!((left.new.len(), left.edited), (1, 0));
    }

    #[test]
    fn small_activity_and_dates_follow_the_owners_choices() {
        let journal = tempfile::tempdir().unwrap();
        let export = file(&[
            (
                POSTS,
                json!([post(T, "old"), post(T + 86_400 * 30, "newer")]),
            ),
            (
                "connections/friends/your_friends.json",
                json!({"friends_v2": [{"name": "Grace", "timestamp": T}]}),
            ),
        ]);
        let entries = |choices: &[(&str, &str)]| {
            planned(journal.path(), export.path(), choices).unwrap()[0].entries
        };
        assert_eq!(entries(&[]), 2);
        assert_eq!(entries(&[("small", "yes")]), 3);
        assert_eq!(entries(&[("from", "2017-08-01")]), 1);
        assert_eq!(entries(&[("through", "2017-07-14")]), 1);
        assert!(planned(journal.path(), export.path(), &[("small", "maybe")]).is_err());
    }

    #[test]
    fn a_window_holds_readable_words_and_every_record() {
        let journal = tempfile::tempdir().unwrap();
        let export = file(&[(
            POSTS,
            json!([post(T, "one"), post(T + 60, "two"), post(T + 900, "three")]),
        )]);
        let posts = &planned(journal.path(), export.path(), &[]).unwrap()[0];
        let named = |name: &str| {
            posts
                .files
                .iter()
                .filter(|f| f.name == name)
                .collect::<Vec<_>>()
        };
        let (words, saved) = (named(PASSAGE), named(SNAPSHOT));
        assert_eq!((words.len(), saved.len()), (2, 2));
        assert_eq!(words[0].segment, "024000_300");
        assert!(words[0].contents.contains("one") && words[0].contents.contains("02:41"));
        let saved: Value = serde_json::from_str(&saved[0].contents).unwrap();
        assert_eq!(saved["records"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn an_unreadable_file_needs_the_owners_yes() {
        let journal = tempfile::tempdir().unwrap();
        let good = json!([post(T, "one")]).to_string();
        let export = zip(&[
            (POSTS, good.as_bytes()),
            (
                "your_facebook_activity/comments_and_reactions/comments.json",
                b"{broken",
            ),
        ]);
        assert!(!planned(journal.path(), export.path(), &[]).unwrap()[0].ready);
        assert!(planned(journal.path(), export.path(), &[("partial", "yes")]).unwrap()[0].ready);
        let page = zip(&[("your_facebook_activity/posts/your_posts_1.html", b"x")]);
        let Err(refused) = planned(journal.path(), page.path(), &[]) else {
            panic!("refused")
        };
        assert!(refused.to_string().contains("JSON"));
    }
}

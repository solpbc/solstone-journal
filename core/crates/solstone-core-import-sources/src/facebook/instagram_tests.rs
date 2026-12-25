// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::super::tests::zip;
use super::*;
use jiff::civil::date;
use solstone_core_import::RegistrySource;

const POSTS: &str = "wrapped/your_instagram_activity/media/posts.json";
const T: i64 = 1_500_011_970;

fn review(files: &[(&str, &[u8])], choices: &[(&str, &str)]) -> Vec<ProductPlan> {
    let archive = zip(files);
    let journal = tempfile::tempdir().unwrap();
    let selected = choices
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    let plans = plan(
        archive.path(),
        journal.path(),
        &selected,
        &TimeZone::get("America/Denver").unwrap(),
        date(2020, 1, 1),
        "20200101_000000",
    )
    .unwrap();
    assert_eq!(std::fs::read_dir(journal.path()).unwrap().count(), 0);
    plans
}

#[test]
fn instagram_is_hidden_and_only_reads_its_own_zip() {
    let archive = zip(&[(POSTS, b"[]")]);
    assert!(RegistrySource::from_name("instagram").is_none());
    assert!(!crate::registry::claims(RegistrySource::Instagram, archive.path()).unwrap());
    assert!(!super::super::claims_path(archive.path()));
    let facebook = zip(&[("your_facebook_activity/posts/your_posts.json", b"[]")]);
    assert!(
        crate::registry::claims(
            RegistrySource::from_name("facebook").unwrap(),
            facebook.path()
        )
        .unwrap()
    );
    assert!(Export::open_as(facebook.path(), true).unwrap().is_none());
    let anonymous = zip(&[("messages/inbox/a/message_1.json", b"{}")]);
    assert!(Export::open_as(anonymous.path(), true).unwrap().is_none());
    for other in [
        "../outside",
        POSTS,
        "different/your_instagram_activity/content/posts_1.json",
    ] {
        let unsafe_zip = zip(&[(POSTS, b"[]"), (other, b"[]")]);
        assert!(Export::open_as(unsafe_zip.path(), true).is_err());
    }
    let html = zip(&[("your_instagram_activity/content/posts_1.html", b"")]);
    assert_eq!(
        Export::open_as(html.path(), true)
            .unwrap()
            .unwrap()
            .refusal(),
        Some(super::super::Refusal::Html)
    );
}

#[test]
fn overlapping_layouts_keep_the_carousel_and_review_omissions() {
    let files:&[(&str,&[u8])]=&[
        (POSTS,br#"[{"timestamp":1500011970,"media":[],"label_values":[{"label":"Caption","value":"caf\u00c3\u00a9"},{"label":"Media","media":[{"uri":"media/b.jpg"},{"uri":"media/a.jpg"}]}]},{"mystery":1},{"title":"no time"},{"timestamp":2100000000,"title":"future"}]"#),
        ("wrapped/your_instagram_activity/content/posts_1.json",br#"[{"media":[{"creation_timestamp":1500011970,"uri":"media/b.jpg"}]}]"#),
        ("wrapped/your_instagram_activity/media/reels.json",br#"{"ig_reels_media":[{"media":[{"creation_timestamp":1500011971,"title":"seaside","uri":"media/one.mp4"}]}]}"#),
        ("wrapped/your_instagram_activity/content/stories.json",br#"{"ig_stories":[{"creation_timestamp":1500011972,"title":"story","uri":"media/two.mp4"}]}"#),
        ("wrapped/your_instagram_activity/comments/post_comments_1.json",br#"[{"string_map_data":{"Comment":{"value":"hello"},"Media Owner":{"value":"sky"},"Time":{"timestamp":1500011973}}}]"#),
        ("wrapped/your_instagram_activity/likes/liked_posts.json",br#"{"likes_media_likes":[{"title":"leaf","string_list_data":[{"href":"https://example.org/p","timestamp":1500011974}]}]}"#),
        ("wrapped/your_instagram_activity/comments/reels_comments.json",b"broken"),
        ("wrapped/connections/followers.json",b"not read"),
        ("wrapped/media/a.jpg",b"\xff\xd8\xff1"),
        ("wrapped/media/b.jpg",b"\xff\xd8\xff22"),
        ("wrapped/media/one.mp4",b"video"),
    ];
    let plans = review(files, &[]);
    let lead = &plans[0];
    assert!(!lead.ready);
    assert_eq!(lead.entries, 4);
    assert_eq!(
        lead.pictures.iter().map(|p| p.size).collect::<Vec<_>>(),
        [5, 4]
    );
    assert!(lead.items.iter().all(|i| i["date"] == "20170713"));
    assert_eq!(lead.items[0]["preview"], "café");
    assert_eq!(lead.items[1]["preview"], "seaside");
    assert_eq!(lead.items[2]["preview"], "story");
    assert_eq!(lead.items[3]["preview"], "hello");
    for (key, n) in [
        ("unrecognized", 1),
        ("undated", 2),
        ("left", 1),
        ("videos", 2),
        ("smallfound", 1),
    ] {
        assert!(
            lead.lines.contains(&CHATS.detail(key, &n.to_string())),
            "{:?}",
            lead.lines
        );
    }
    let selected = review(
        files,
        &[
            ("small", "yes"),
            ("partial", "yes"),
            ("from", "2017-07-13"),
            ("through", "2017-07-13"),
        ],
    );
    assert!(selected[0].ready);
    assert_eq!(selected[0].entries, 5);
    assert_eq!(review(files, &[("from", "2017-07-14")])[0].entries, 0);
}

#[test]
fn older_layout_and_unknown_sender_require_a_choice() {
    let files:&[(&str,&[u8])]=&[
        ("content/archived_posts.json",br#"{"ig_archived_post_media":[{"media":[{"title":"original","creation_timestamp":1500011970}]}]}"#),
        ("messages/inbox/river_12/message_1.json",br#"{"participants":[{"name":"River"},{"name":"Lake"}],"messages":[{"sender_name":"Lake","content":"there","timestamp_ms":1500011970250,"stickers":[{}],"is_geoblocked_for_viewer":false},{"unknown":"part"}]}"#),
    ];
    assert!(!review(files, &[])[0].ready);
    let plans = review(files, &[("chats", "all")]);
    assert!(!plans[0].ready);
    assert!(plans[0].lines.contains(&CHATS.detail("omitted", "2")));
    assert!(plans[0].choices.iter().any(|c| c["key"] == "you"));
    assert_eq!(plans[0].items[0]["source_us"], T * 1_000_000);
    let mine = crate::chats::short(&["Lake"]);
    let picked = review(files, &[("chats", "all"), ("you", &mine)]);
    assert!(picked[0].ready);
    assert_eq!(picked.iter().map(|p| p.entries).sum::<usize>(), 2);
    assert!(
        picked
            .iter()
            .flat_map(|p| &p.files)
            .all(|f| f.day == "20170713")
    );
}

#[test]
fn instagram_picture_limit_is_visible() {
    let media: Vec<_> = (0..21)
        .map(|i| serde_json::json!({"uri":format!("media/{i}.jpg")}))
        .collect();
    let body = serde_json::json!([{"creation_timestamp":T,"media":media}]).to_string();
    let names: Vec<_> = (0..21).map(|i| format!("media/{i}.jpg")).collect();
    let mut files = vec![("content/posts_1.json", body.as_bytes())];
    files.extend(
        names
            .iter()
            .map(|s| (s.as_str(), b"\xff\xd8\xff".as_slice())),
    );
    let plans = review(&files, &[]);
    assert_eq!(plans[0].pictures.len(), 20);
    assert!(plans[0].lines.contains(&CHATS.detail("picturesover", "1")));
}

#[test]
fn across_layouts_keep_the_fullest_listing_and_distinct_item_ids() {
    let story = br#"{"ig_stories":[{"creation_timestamp":1500011970,"uri":"media/a.jpg"}]}"#;
    let plans = review(&[
        ("content/stories.json", story),
        ("media/stories.json", story),
        ("content/posts_1.json", br#"[{"creation_timestamp":1500011970,"title":"again"},{"creation_timestamp":1500011970,"title":"again"}]"#),
        ("media/posts.json", br#"[{"timestamp":1500011970,"title":"again","uri":"media/c.jpg"},{"timestamp":1500011970,"uri":"media/a.jpg"},{"timestamp":1500011970,"uri":"media/b.jpg"}]"#),
        ("media/a.jpg", b"\xff\xd8\xffa"),
        ("media/c.jpg", b"\xff\xd8\xffc"),
    ], &[]);
    let items = &plans[0].items;
    assert_eq!(items.len(), 5);
    assert_eq!(items.iter().filter(|i| i["preview"] == "again").count(), 2);
    assert_eq!(plans[0].pictures.len(), 3);
    let ids: BTreeSet<_> = items.iter().map(|i| i["id"].as_str().unwrap()).collect();
    assert_eq!(ids.len(), items.len());
    let captions: Vec<_> = items
        .iter()
        .filter(|i| i["preview"] == "" && i["type"] == "post")
        .collect();
    assert_eq!(captions.len(), 2);
    assert_ne!(captions[0]["social_text"], captions[1]["social_text"]);
}

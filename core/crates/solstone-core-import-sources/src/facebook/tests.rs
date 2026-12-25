// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::io::Write;

use serde_json::{Value, json};
use tempfile::NamedTempFile;

use super::*;
use crate::zip_names::fixtures::{ascii, build_zip};

const T: i64 = 1_500_000_000;

pub(super) fn zip(files: &[(&str, &[u8])]) -> NamedTempFile {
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
    assert_eq!(export.chats.len(), 1);
    let found = read(&mut export).unwrap();
    assert_eq!(found.records.len(), 2);
    assert_eq!((found.undated, found.unrecognized, found.trash), (2, 1, 1));
    assert_eq!(found.unreadable, ["comments_and_reactions/comments.json"]);
}

/// Labels per language: message, location, place tags, address, coordinates,
/// reaction, last modified, name, start time, end time, description.
const LANGUAGES: [[&str; 11]; 3] = [
    [
        "Message",
        "Location",
        "Place tags",
        "Address",
        "Coordinates",
        "Reaction",
        "Last modified",
        "Name",
        "Start time",
        "End time",
        "Description",
    ],
    [
        "Nachricht",
        "Ort",
        "Ortsmarkierungen",
        "Adresse",
        "Koordinaten",
        "Reaktion",
        "Zuletzt geändert",
        "Name",
        "Startzeit",
        "Endzeit",
        "Beschreibung",
    ],
    [
        "Message",
        "Lieu",
        "Lieux identifiés",
        "Adresse",
        "Coordonnées",
        "Réaction",
        "Dernière modification",
        "Nom",
        "Heure de début",
        "Heure de fin",
        "Description",
    ],
];

#[test]
fn an_export_in_another_language_gives_the_same_records() {
    let export = |labels: [&str; 11]| {
        let [
            message,
            location,
            tags,
            address,
            coordinates,
            reaction,
            modified,
            name,
            start,
            end,
            description,
        ] = labels;
        let link = json!({"label": "URL", "value": "https://e.org/1", "href": "https://e.org/1"});
        let place = json!({"title": tags, "dict": [
            {"label": coordinates, "value": "(47.6, -122.3)"},
            {"label": address, "value": "1 Pier Road"},
            {"label": name, "value": "Ferry dock"}]});
        let at = |label: &str, at: i64| json!({"label": label, "timestamp_value": at});
        let hosted = |title: &str| {
            json!({"label_values": [{"label": name, "value": title}, at(start, T + 900),
                at(end, T + 1800), {"label": description, "value": "Bring a coat."}, link]})
        };
        contents(&[
            (
                POSTS,
                json!([{"timestamp": T, "data": [{"post": "lunch"}],
                    "attachments": [{"data": [{"place": {"name": "Ferry dock"}}]}]}]),
            ),
            (
                "your_facebook_activity/posts/check-ins.json",
                json!([
                    // The same check-in as the post above, then one with no words.
                    {"timestamp": T, "label_values": [{"label": message, "value": "lunch"},
                        {"label": location, "value": "Ferry dock"}, place, link]},
                    {"timestamp": T + 60, "label_values": [
                        {"label": location, "value": "Ferry dock"}, place, link]},
                ]),
            ),
            (
                "your_facebook_activity/posts/archive.json",
                json!([{"timestamp": T + 120, "label_values": [
                    {"label": message, "value": "put away"}, link]}]),
            ),
            (
                "your_facebook_activity/comments_and_reactions/likes_and_reactions.json",
                json!([{"timestamp": T + 180, "label_values": [
                    {"label": reaction, "value": "Like"}, link, at(modified, T + 180)]}]),
            ),
            (
                "your_facebook_activity/events/events_you_hosted.json",
                json!([hosted("Harbour walk"), hosted("Book club")]),
            ),
        ])
        .records
    };
    let english = export(LANGUAGES[0]);
    let of = |surface| english.iter().filter(move |r| r.surface == surface);
    let posts: Vec<_> = of(Surface::Post)
        .map(|r| (r.words.as_str(), r.place.as_str()))
        .collect();
    assert_eq!(posts, [("lunch", "Ferry dock"), ("", "Ferry dock")]);
    assert_eq!(of(Surface::Archived).next().unwrap().words, "put away");
    assert_eq!(of(Surface::Reaction).next().unwrap().name, "Like");
    let mut events: Vec<_> = of(Surface::Event)
        .map(|r| (r.name.as_str(), r.description.as_str()))
        .collect();
    events.sort_unstable();
    assert_eq!(
        events,
        [
            ("Book club", "Bring a coat."),
            ("Harbour walk", "Bring a coat.")
        ]
    );
    for labels in &LANGUAGES[1..] {
        assert_eq!(export(*labels), english, "{}", labels[1]);
    }
}

#[test]
fn a_place_never_reads_as_words_and_a_leading_link_is_kept() {
    let link = json!({"label": "URL", "value": "https://e.org/1", "href": "https://e.org/1"});
    let export = |[message, location, _, address, coordinates, _, _, name, ..]: [&str; 11]| {
        let place = json!({"dict": [{"label": coordinates, "value": "(47.6, -122.3)"},
            {"label": address, "value": "1 Pier Road"}, {"label": name, "value": "Pier"}]});
        let mut supper = post(T + 360, "supper");
        supper["attachments"] = json!([{"data": [{"place": {"name": "Pier"}}]}]);
        let row = |at: i64, words: Option<&str>, put: Option<&str>, tags: Option<&Value>| {
            let mut values = Vec::new();
            values.extend(words.map(|words| json!({"label": message, "value": words})));
            values.extend(put.map(|put| json!({"label": location, "value": put})));
            values.extend(tags.cloned());
            values.push(link.clone());
            json!({"timestamp": at, "label_values": values})
        };
        let linked = |at| row(at, Some("https://e.org worth reading"), None, None);
        contents(&[
            (
                POSTS,
                json!([{"timestamp": T, "attachments": [{"data": [{"place": {"name": "Ferry dock"}}]}]},
                    post(T + 300, "lunch"), supper]),
            ),
            (
                "your_facebook_activity/posts/check-ins.json",
                json!([
                    row(T + 300, Some("lunch"), None, None),
                    row(T + 360, Some("supper"), None, Some(&place)),
                    row(T, None, Some("Ferry dock"), None),
                    row(T + 60, None, Some("The dock"), Some(&place)),
                    row(T + 120, Some("Ferry dock"), Some("Ferry dock"), Some(&place)),
                ]),
            ),
            ("your_facebook_activity/posts/archive.json", json!([linked(T + 180)])),
            (
                "your_facebook_activity/posts/posts_on_other_pages_and_profiles.json",
                json!([linked(T + 240)]),
            ),
        ])
        .records
    };
    let english = export(LANGUAGES[0]);
    let mut read: Vec<_> = english
        .iter()
        .map(|r| (r.at - T, r.words.as_str(), r.place.as_str()))
        .collect();
    read.sort_unstable();
    assert_eq!(
        read,
        [
            (0, "", "Ferry dock"),
            (60, "", "The dock"),
            (120, "Ferry dock", "Ferry dock"),
            (180, "https://e.org worth reading", ""),
            (240, "https://e.org worth reading", ""),
            (300, "lunch", ""),
            (360, "supper", "Pier"),
        ]
    );
    for labels in &LANGUAGES[1..] {
        assert_eq!(export(*labels), english, "{}", labels[1]);
    }
}

#[test]
fn a_calendar_file_inside_the_export_does_not_make_it_a_calendar() {
    use solstone_core_import::detect::ORDERED_FILE_IMPORTER_NAMES;
    let export = zip(&[
        (POSTS, b"[]"),
        (
            "your_facebook_activity/events/party.ics",
            b"BEGIN:VCALENDAR",
        ),
    ]);
    let first = ORDERED_FILE_IMPORTER_NAMES.iter().find(|name| {
        let source = solstone_core_import::RegistrySource::from_name(name).unwrap();
        crate::registry::claims(source, export.path()).unwrap_or(false)
    });
    assert_eq!(first, Some(&"facebook"));
}

#[test]
fn links_and_false_sizes_are_refused_and_an_oversized_file_is_named() {
    let mut link = NamedTempFile::new().unwrap();
    let mut writer = ::zip::ZipWriter::new(link.as_file_mut());
    let options = ::zip::write::SimpleFileOptions::default();
    writer.start_file(POSTS, options).unwrap();
    writer.write_all(b"[]").unwrap();
    writer
        .add_symlink(
            "your_facebook_activity/posts/x.json",
            "/etc/passwd",
            options,
        )
        .unwrap();
    writer.finish().unwrap();
    assert!(Export::open(link.path()).is_err());

    let rows = json!([post(T, "one")]).to_string();
    let mut bytes = build_zip(&[ascii(POSTS, rows.as_bytes())]);
    // The uncompressed size: offset 22 of a local header, 24 of a central one.
    for (mark, offset) in [(b"PK\x03\x04", 22), (b"PK\x01\x02", 24)] {
        let at = bytes.windows(4).position(|w| w == mark).unwrap() + offset;
        bytes[at..at + 4].copy_from_slice(&2_u32.to_le_bytes());
    }
    let mut short = NamedTempFile::new().unwrap();
    short.write_all(&bytes).unwrap();
    let mut export = Export::open(short.path()).unwrap().unwrap();
    let found = read(&mut export).unwrap();
    assert!(found.records.is_empty());
    assert_eq!(found.unreadable.len(), 1);

    let whole = zip(&[(POSTS, rows.as_bytes())]);
    let mut export = Export::open(whole.path()).unwrap().unwrap();
    export.limit = rows.len() as u64 - 1;
    let found = read(&mut export).unwrap();
    assert!(found.records.is_empty());
    assert_eq!(found.unreadable.len(), 1);
    assert!(
        found.unreadable[0].contains("your_posts"),
        "{:?}",
        found.unreadable
    );
}

const ALBUM: &str = "your_facebook_activity/posts/album/0.json";
const LOOSE: &str = "your_facebook_activity/posts/your_uncategorized_photos.json";

fn listed(uri: &str, at: i64, caption: &str) -> Value {
    let mut row = json!({"uri": uri, "creation_timestamp": at, "title": "ignored"});
    if !caption.is_empty() {
        row["description"] = json!(caption);
    }
    row
}

fn album(name: &str, photos: &[Value]) -> Value {
    json!({"name": name, "photos": photos, "description": "", "last_modified_timestamp": T})
}

#[test]
fn a_picture_is_an_albums_only_when_nothing_else_names_it() {
    let on_post = |at: i64, uri: &str| {
        json!({"timestamp": at, "data": [{"post": "words"}],
            "attachments": [{"data": [{"media": {"uri": uri}}]}]})
    };
    let found = contents(&[
        (
            POSTS,
            json!([
                on_post(T, "m/post.jpg"),
                on_post(0, "m/undated.jpg"),
                {"strange": [{"uri": "m/strange.jpg"}]},
            ]),
        ),
        (
            "your_facebook_activity/posts/trash.json",
            json!([
                on_post(T, "m/trash.jpg"),
                {"label_values": [{"label": "Message", "value": "gone"},
                    {"label": "Photos", "media": [{"uri": "m/bin.jpg"}]}]},
            ]),
        ),
        (
            ALBUM,
            album(
                "Caf\u{c3}\u{a9}",
                &[
                    listed("m/post.jpg", T, ""),
                    listed("m/undated.jpg", T, ""),
                    listed("m/strange.jpg", T, ""),
                    listed("m/trash.jpg", T, ""),
                    listed("m/bin.jpg", T, ""),
                    listed("m/film.mp4", T, ""),
                    listed("m/one.jpg", T + 5, "Low tide"),
                    listed("m/zero.jpg", 0, ""),
                    listed("m/year-zero.jpg", -62_169_958_800, ""),
                    json!({"uri": "m/no-time.jpg"}),
                    json!({"creation_timestamp": T}),
                ],
            ),
        ),
        (
            "your_facebook_activity/posts/album/12.json",
            album("Second", &[listed("m/one.jpg", T + 5, "")]),
        ),
        (
            "your_facebook_activity/posts/album/13.json",
            json!({"something": "else"}),
        ),
        (
            LOOSE,
            json!({"other_photos_v2": [
                listed("m/one.jpg", T + 5, ""),
                listed("m/loose.jpg", T + 9, ""),
            ]}),
        ),
    ]);
    let albums: Vec<_> = found
        .records
        .iter()
        .filter(|record| record.surface == Surface::Album)
        .map(|record| {
            let media = record.media.join(",");
            (
                record.name.as_str(),
                record.words.as_str(),
                media,
                record.at,
            )
        })
        .collect();
    assert_eq!(
        albums,
        [
            ("Caf\u{e9}", "Low tide", "m/one.jpg".to_owned(), T + 5),
            ("", "", "m/loose.jpg".to_owned(), T + 9),
        ]
    );
    assert_eq!(found.records.len(), 3);
    assert_eq!((found.undated, found.unrecognized), (4, 3));

    // The older layout keeps its lists in another folder.
    let older = contents(&[
        ("posts/your_posts_1.json", json!([post(T, "words")])),
        (
            "photos_and_videos/album/0.json",
            album("Old", &[listed("m/one.jpg", T, "")]),
        ),
    ]);
    assert_eq!(older.records.len(), 2);
}

#[test]
fn an_album_file_alone_is_not_an_import_and_a_damaged_one_is_named() {
    let alone = zip(&[
        (ALBUM, b"{}"),
        ("your_facebook_activity/posts/media/a.jpg", b"picture"),
    ]);
    let export = Export::open(alone.path()).unwrap().unwrap();
    assert_eq!(export.refusal(), Some(Refusal::MediaOnly));

    let damaged = zip(&[(POSTS, b"[]"), (ALBUM, b"{not json")]);
    let mut export = Export::open(damaged.path()).unwrap().unwrap();
    assert_eq!(
        read(&mut export).unwrap().unreadable,
        ["posts/album/0.json"]
    );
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
            "20200101_000000",
            true,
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

        let same = sort_new(
            records(&[post(T, "one"), post(T + 9, "two")]),
            &held,
            |_| true,
        )
        .unwrap();
        assert_eq!((same.new.len(), same.already, same.edited), (0, 2, 0));
        let edited = sort_new(
            records(&[post(T, "one!"), post(T + 9, "two")]),
            &held,
            |_| true,
        )
        .unwrap();
        assert_eq!((edited.new.len(), edited.already, edited.edited), (0, 1, 1));
        let neighbor = sort_new(records(&[post(T, "beside"), post(T, "one")]), &held, |_| {
            true
        })
        .unwrap();
        assert_eq!(neighbor.new.len(), 1);
        assert_eq!(neighbor.new[0].words, "beside");
    }

    #[test]
    fn an_album_picture_is_on_the_owners_day_it_was_added() {
        let journal = tempfile::tempdir().unwrap();
        // 2017-07-14T05:59:30Z is before midnight in Denver and after it in Tokyo.
        let at = 1_500_011_970;
        let list = album("Late", &[listed("m/1.jpg", at, "")]).to_string();
        let export = zip(&[
            (POSTS, b"[]"),
            (ALBUM, list.as_bytes()),
            ("m/1.jpg", b"\xff\xd8\xff"),
        ]);
        for (zone, day) in [("America/Denver", "20170713"), ("Asia/Tokyo", "20170714")] {
            let plan = &plan(
                export.path(),
                journal.path(),
                &BTreeMap::new(),
                &jiff::tz::TimeZone::get(zone).unwrap(),
                date(2020, 1, 1),
                "20200101_000000",
                true,
            )
            .unwrap()[0];
            assert_eq!(plan.pictures.len(), 1);
            assert!(plan.files.iter().all(|file| file.day == day), "{zone}");
        }
    }

    #[test]
    fn a_later_export_adds_the_album_picture_that_was_missing_and_no_other() {
        let photos = |name: &str, caption: &str, uris: &[&str]| {
            let rows: Vec<_> = uris.iter().map(|uri| listed(uri, T, caption)).collect();
            contents(&[(POSTS, json!([])), (ALBUM, album(name, &rows))]).records
        };
        let journal = tempfile::tempdir().unwrap();
        // Two of three pictures added in one second came in.
        let rows = json!([]).to_string();
        let list = album(
            "Holiday",
            &[
                listed("m/a.jpg", T, ""),
                listed("m/b.jpg", T, ""),
                listed("m/c.jpg", T, ""),
            ],
        )
        .to_string();
        let first = zip(&[
            (POSTS, rows.as_bytes()),
            (ALBUM, list.as_bytes()),
            ("m/a.jpg", b"\xff\xd8\xffa"),
            ("m/c.jpg", b"\xff\xd8\xffc"),
        ]);
        let held = held(&planned(journal.path(), first.path(), &[]).unwrap()[0]);
        let left = |records: Vec<Record>, lands: &[&str]| {
            let sorted = sort_new(records, &held, |record| {
                lands.contains(&record.media[0].as_str())
            })
            .unwrap();
            let new: Vec<_> = sorted.new.into_iter().flat_map(|r| r.media).collect();
            (new, sorted.already, sorted.edited)
        };
        // The owner renamed the album and wrote on its pictures since.
        let all = ["m/a.jpg", "m/b.jpg", "m/c.jpg"];
        for (name, caption) in [("Holiday", ""), ("By the sea", ""), ("Holiday", "Low tide")] {
            for lands in [&all[..], &["m/a.jpg", "m/c.jpg"]] {
                assert_eq!(
                    left(photos(name, caption, &all), lands),
                    (vec!["m/b.jpg".to_owned()], 2, 0),
                    "{name} {caption}"
                );
            }
        }
        // Files named differently are the same pictures, and the one that still
        // can't come in is not taken for one that did.
        assert_eq!(
            left(
                photos("Holiday", "", &["n/1.jpg", "n/2.jpg", "n/3.jpg"]),
                &["n/1.jpg", "n/3.jpg"]
            ),
            (vec!["n/2.jpg".to_owned()], 2, 0)
        );
    }

    #[test]
    fn album_pictures_are_left_out_when_the_posts_cannot_be_read() {
        let journal = tempfile::tempdir().unwrap();
        let list = album(
            "Holiday",
            &[listed("m/a.jpg", T, ""), listed("m/film.mp4", T, "")],
        )
        .to_string();
        let comments = "your_facebook_activity/comments_and_reactions/comments.json";
        for (path, posts) in [(POSTS, &b"{damaged"[..]), (comments, b"[]")] {
            let export = zip(&[
                (path, posts),
                (ALBUM, list.as_bytes()),
                ("m/a.jpg", b"\xff\xd8\xffa"),
            ]);
            let plan = &planned(journal.path(), export.path(), &[("partial", "yes")]).unwrap()[0];
            assert_eq!((plan.entries, plan.pictures.len()), (0, 0), "{path}");
            let line = crate::facebook::plan::detail("albumpicturesleft", "1");
            assert!(plan.lines.contains(&line), "{:?}", plan.lines);
        }
    }

    /// The same synthetic account exported twice, with edits between and the
    /// second in a newer layout without ids. Dates are moved into the past.
    /// Source and license: `fixtures/LICENSE-datalib`.
    #[test]
    fn a_second_layout_of_the_same_account_adds_only_the_new_friend() {
        let exports: BTreeMap<String, BTreeMap<String, Value>> =
            serde_json::from_str(include_str!("fixtures/datalib.json")).unwrap();
        let files = |name: &str| -> Vec<(&str, Value)> {
            exports[name]
                .iter()
                .map(|(path, value)| (path.as_str(), value.clone()))
                .collect()
        };
        let journal = tempfile::tempdir().unwrap();
        let first = file(&files("first"));
        let first = &planned(journal.path(), first.path(), &[("small", "yes")]).unwrap()[0];
        assert_eq!(first.entries, 19, "{:?}", first.lines);
        let later = sort_new(contents(&files("later")).records, &held(first), |_| true).unwrap();
        let new: Vec<_> = later.new.iter().map(|r| r.name.as_str()).collect();
        assert_eq!(new, ["Reginald Barclay"], "{:?}", later.new);
        assert_eq!((later.already, later.edited), (15, 2));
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
        let left = sort_new(read(&mut export).unwrap().records, &held(&plans[1]), |_| {
            true
        })
        .unwrap();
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
    fn a_check_in_is_kept_with_places_and_only_when_it_says_where_the_owner_was() {
        let day = T;
        let placed = |at: i64, latitude: f64, longitude: f64| {
            json!({"timestamp": at, "data": [{"post": format!("post {at}")}],
                "attachments": [{"data": [{"place": {"name": "Pier 9",
                    "address": if at == day { "9 Pier Road" } else { "" }, "coordinate": {"latitude": latitude, "longitude": longitude}}}]}]})
        };
        let mut backdated = placed(day + 400_000, 40.0, -105.0);
        backdated["data"][0]["backdated_timestamp"] = json!(1_400_000_000);
        let life = json!({"timestamp": day + 500_000, "data": [],
            "attachments": [{"data": [{"life_event": {"title": "Moved"}},
                {"place": {"name": "Oslo", "coordinate": {"latitude": 59.9, "longitude": 10.7}}}]}]});
        let journal = tempfile::tempdir().unwrap();
        let export = file(&[
            (
                "your_facebook_activity/posts/your_posts_1.json",
                json!([
                    placed(day, 37.8, -122.4),
                    placed(day + 60, 37.9, -122.5),
                    placed(day + 100_000, 0.0, 0.0),
                    placed(day + 200_000, 91.0, 10.0),
                    post(day + 300_000, "nowhere"),
                    backdated,
                    life
                ]),
            ),
            (
                "your_facebook_activity/posts/check-ins.json",
                json!([{"timestamp": day + 600_000, "media": [], "fbid": "1", "label_values": [
                    {"label": "Message", "value": "Lunch"},
                    {"label": "Location", "value": "Cafe"},
                    {"title": "Place tags", "dict": [{"dict": [
                        {"label": "Coordinates", "value": "(48.85, 2.35)"},
                        {"label": "Address", "value": "12 Rue Neuve"},
                        {"label": "Name", "value": "Cafe"}]}]}]},
                    {"timestamp": day + 700_000, "media": [], "fbid": "2", "label_values": [
                        {"label": "Message", "value": "(3, 4)"}]}]),
            ),
        ]);
        let plan = &planned(journal.path(), export.path(), &[]).unwrap()[0];
        let kept: Vec<_> = plan
            .files
            .iter()
            .filter(|file| file.name == "location.jsonl")
            .collect();
        assert_eq!(
            kept.len(),
            2,
            "one for each segment that has a check-in, and none made from the owner's words"
        );
        let rows = |file: &crate::save::SegmentFile| -> Vec<Value> {
            file.contents
                .lines()
                .map(|line| serde_json::from_str(line).unwrap())
                .collect()
        };
        let first = rows(kept[0]);
        assert_eq!(first[0]["platform"], "check_in");
        assert_eq!(first.len(), 3, "both posts of the window");
        assert_eq!(first[1]["t"], "2017-07-14T02:40:00+00:00");
        assert_eq!(
            (&first[1]["lat"], &first[1]["lon"], &first[1]["h_acc"]),
            (&json!(37.8), &json!(-122.4), &json!(100.0))
        );
        assert_eq!(
            first[2]["h_acc"], 5000.0,
            "no street number, so maybe a town"
        );
        let second = rows(kept[1]);
        assert_eq!(second[1]["h_acc"], 100.0);
        assert_eq!(
            (&second[1]["lat"], &second[1]["lon"]),
            (&json!(48.85), &json!(2.35))
        );
        for file in plan.files.iter().filter(|f| f.name != "location.jsonl") {
            for figure in ["37.8", "122.4", "48.85", "2.35"] {
                assert!(!file.contents.contains(figure), "{figure} in {}", file.name);
            }
        }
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

mod with_pictures {
    use super::*;
    use crate::facebook::{PlannedPicture, stage_pictures};
    use crate::takeout::plan::ProductPlan;
    use solstone_core_format::content::segment_items::{
        PicturesFile, parse_raw_attachment_name, read_input, read_state,
    };
    use std::collections::BTreeMap;

    const POSTS: &str =
        "your_facebook_activity/posts/your_posts__check_ins__photos_and_videos_1.json";

    fn image(format: image::ImageFormat, shade: u8) -> Vec<u8> {
        let mut out = std::io::Cursor::new(Vec::new());
        image::DynamicImage::ImageRgb8(image::RgbImage::from_pixel(8, 8, image::Rgb([shade; 3])))
            .write_to(&mut out, format)
            .unwrap();
        out.into_inner()
    }

    fn moving_gif() -> Vec<u8> {
        let mut out = Vec::new();
        {
            let mut gif = image::codecs::gif::GifEncoder::new(&mut out);
            for shade in [0, 255] {
                gif.encode_frame(image::Frame::new(image::RgbaImage::from_pixel(
                    4,
                    4,
                    image::Rgba([shade; 4]),
                )))
                .unwrap();
            }
        }
        out
    }

    fn pictured(at: i64, words: &str, uris: &[&str]) -> Value {
        let media: Vec<_> = uris
            .iter()
            .map(|uri| json!({"media": {"uri": uri}}))
            .collect();
        json!({"timestamp": at, "data": [{"post": words}], "attachments": [{"data": media}]})
    }

    fn export(posts: &[Value], members: &[(&str, Vec<u8>)]) -> NamedTempFile {
        let posts = json!(posts).to_string();
        let mut files = vec![(POSTS, posts.as_bytes())];
        files.extend(
            members
                .iter()
                .map(|(name, bytes)| (*name, bytes.as_slice())),
        );
        zip(&files)
    }

    fn planned(file: &NamedTempFile, id: &str, choice: Option<&str>) -> ProductPlan {
        let journal = tempfile::tempdir().unwrap();
        let selection: BTreeMap<_, _> = choice
            .map(|value| ("pictures".to_owned(), value.to_owned()))
            .into_iter()
            .collect();
        super::super::plan(
            file.path(),
            journal.path(),
            &selection,
            &jiff::tz::TimeZone::UTC,
            jiff::civil::date(2026, 12, 20),
            id,
            true,
        )
        .unwrap()
        .remove(0)
    }

    fn staged(file: &NamedTempFile, plan: &ProductPlan) -> (tempfile::TempDir, std::path::PathBuf) {
        let root = tempfile::tempdir().unwrap();
        let first = &plan.pictures[0];
        let segment = root
            .path()
            .join(&first.day)
            .join(&plan.stream)
            .join(&first.segment);
        std::fs::create_dir_all(&segment).unwrap();
        stage_pictures(file.path(), &plan.pictures, root.path(), &plan.stream).unwrap();
        (root, segment)
    }

    fn mimes(pictures: &[PlannedPicture]) -> Vec<&str> {
        pictures.iter().map(|picture| picture.mime).collect()
    }

    fn passage(plan: &ProductPlan) -> &str {
        &plan.files[0].contents
    }

    #[test]
    fn a_post_brings_in_its_still_pictures_and_says_what_it_left() {
        let jpeg = image(image::ImageFormat::Jpeg, 10);
        let file = export(
            &[pictured(
                T,
                "Three ferries.",
                &[
                    "your_facebook_activity/posts/media/a.jpg",
                    "./your_facebook_activity/posts/media/b.png",
                    "your_facebook_activity/posts/media/c.mp4",
                    "https://example.com/d.jpg",
                    "../outside.jpg",
                    "your_facebook_activity/posts/media/gone.jpg",
                    "your_facebook_activity/posts/media/page.jpg",
                    "your_facebook_activity/posts/media/moving.gif",
                    "your_facebook_activity/posts/media/still.gif",
                ],
            )],
            &[
                ("your_facebook_activity/posts/media/a.jpg", jpeg.clone()),
                (
                    "your_facebook_activity/posts/media/b.png",
                    image(image::ImageFormat::Png, 20),
                ),
                ("your_facebook_activity/posts/media/c.mp4", vec![0; 64]),
                (
                    "your_facebook_activity/posts/media/page.jpg",
                    b"<html>not a picture</html>".to_vec(),
                ),
                (
                    "your_facebook_activity/posts/media/moving.gif",
                    moving_gif(),
                ),
                (
                    "your_facebook_activity/posts/media/still.gif",
                    image(image::ImageFormat::Gif, 30),
                ),
            ],
        );
        let plan = planned(&file, "20261222_010000", None);
        assert_eq!(
            mimes(&plan.pictures),
            ["image/jpeg", "image/png", "image/gif"]
        );
        assert_eq!(plan.thoughts, 3);
        // Nine named, three brought in.
        assert!(passage(&plan).ends_with(": 6"), "{}", passage(&plan));
        for stored in plan.files.iter().map(|f| &f.contents) {
            assert!(!stored.contains("media/") && !stored.contains("example.com"));
        }

        let (_root, segment) = staged(&file, &plan);
        let mut raws: Vec<_> = std::fs::read_dir(&segment)
            .unwrap()
            .filter_map(|entry| entry.unwrap().file_name().into_string().ok())
            .filter(|name| parse_raw_attachment_name(name).is_some())
            .collect();
        raws.sort();
        assert_eq!(raws.len(), 3);
        let listed: PicturesFile =
            serde_json::from_slice(&std::fs::read(segment.join("pictures.json")).unwrap()).unwrap();
        assert_eq!(listed.pictures.len(), 3);
        assert!(listed.pictures.iter().all(|picture| picture.post == 0));
        let first = &plan.pictures[0].id;
        assert_eq!(
            std::fs::read(segment.join(format!("att_{first}.jpg"))).unwrap(),
            jpeg
        );
    }

    #[test]
    fn a_picture_named_twice_is_one_picture() {
        let uri = "photos_and_videos/a.jpg";
        let twice = export(
            &[pictured(T, "One.", &[uri, uri])],
            &[(uri, image(image::ImageFormat::Jpeg, 2))],
        );
        let plan = planned(&twice, "20261222_010000", None);
        assert_eq!(plan.pictures.len(), 1);
        assert!(passage(&plan).ends_with("One."), "{}", passage(&plan));
    }

    /// Builds and reads back a 32 MB ZIP, which takes seconds.
    #[cfg(feature = "full-tests")]
    #[test]
    fn an_oversized_picture_is_counted() {
        let uri = "photos_and_videos/a.jpg";
        let mut huge = image(image::ImageFormat::Jpeg, 3);
        huge.resize(crate::attachment::MAX_FILE_BYTES + 1, 0);
        let members = [
            (uri, image(image::ImageFormat::Jpeg, 2)),
            ("photos_and_videos/huge.jpg", huge),
        ];
        let large = export(
            &[pictured(T, "Two.", &[uri, "photos_and_videos/huge.jpg"])],
            &members,
        );
        let plan = planned(&large, "20261222_010000", None);
        assert_eq!(plan.pictures.len(), 1);
        assert!(passage(&plan).ends_with(": 1"), "{}", passage(&plan));
        assert!(
            plan.lines.iter().any(|line| line.contains("unreadable: 1")),
            "{:?}",
            plan.lines
        );
    }

    #[test]
    fn a_jpeg_that_facebook_names_avif_comes_in_as_a_jpeg() {
        let (named, left) = (
            "your_facebook_activity/posts/media/1.avif",
            "your_facebook_activity/posts/media/2.avif",
        );
        let jpeg = image(image::ImageFormat::Jpeg, 4);
        let file = export(
            &[pictured(T, "One picture.", &[named])],
            &[(named, jpeg.clone()), (left, jpeg)],
        );
        let plan = planned(&file, "20261222_010000", None);
        assert_eq!(mimes(&plan.pictures), ["image/jpeg"]);
        let counted = super::super::plan::detail("media", "1");
        assert!(plan.lines.contains(&counted), "{:?}", plan.lines);
    }

    #[test]
    fn only_a_picture_another_zip_could_hold_counts_as_elsewhere() {
        let (here, there) = (
            "your_facebook_activity/posts/media/here.jpg",
            "your_facebook_activity/posts/media/there.jpg",
        );
        let named = [
            here,
            there,
            "your_facebook_activity/posts/media/film.mp4",
            "https://example.com/web.jpg",
            "Failed to download media",
            "../outside.jpg",
        ];
        let file = export(
            &[pictured(T, "Six files.", &named)],
            &[(here, image(image::ImageFormat::Jpeg, 4))],
        );
        let plan = planned(&file, "20261222_010000", None);
        assert_eq!((plan.pictures.len(), plan.elsewhere), (1, 1));
        let line = |key, count| super::super::plan::detail(key, count);
        assert!(plan.lines.contains(&line("picturesmissing", "4")));
        assert_eq!(plan.asides, [line("pictureselsewhere", "1")]);
        let off = planned(&file, "20261222_010000", Some("none"));
        assert_eq!(off.elsewhere, 0);
    }

    #[test]
    fn a_picture_with_no_extension_is_known_by_its_bytes() {
        let (named, plain) = (
            "your_facebook_activity/posts/media/1234567890",
            "your_facebook_activity/posts/media/notes",
        );
        let left = "your_facebook_activity/posts/media/unnamed.jpg";
        let jpeg = image(image::ImageFormat::Jpeg, 4);
        let file = export(
            &[pictured(T, "Two files.", &[named, plain])],
            &[
                (named, jpeg.clone()),
                (plain, b"not a picture".to_vec()),
                (left, jpeg),
            ],
        );
        let plan = planned(&file, "20261222_010000", None);
        assert_eq!(mimes(&plan.pictures), ["image/jpeg"]);
        let line = |key, count: &str| super::super::plan::detail(key, count);
        assert!(plan.lines.contains(&line("picturesunusable", "1")));
        // The one no post names is still counted, and nothing counts as missing.
        assert!(plan.lines.contains(&line("media", "1")), "{:?}", plan.lines);
        assert!(!plan.lines.contains(&line("picturesmissing", "1")));
    }

    #[test]
    fn turning_pictures_off_leaves_them_all_out() {
        let file = export(
            &[pictured(T, "One.", &["photos_and_videos/a.jpg"])],
            &[(
                "photos_and_videos/a.jpg",
                image(image::ImageFormat::Jpeg, 1),
            )],
        );
        let plan = planned(&file, "20261222_010000", Some("none"));
        assert!(plan.pictures.is_empty());
        assert_eq!(plan.thoughts, 0);
        assert!(passage(&plan).ends_with(": 1"));
        let choice = |plan: &ProductPlan| {
            plan.choices
                .iter()
                .find(|c| c["key"] == "pictures")
                .cloned()
        };
        assert_eq!(choice(&plan).unwrap()["selected"], "none");
        // A post without a picture asks nothing about them.
        let plain = export(&[post(T, "Words only.")], &[]);
        assert!(choice(&planned(&plain, "20261222_010000", None)).is_none());
    }

    fn lot(names: &[String], jpeg: &[u8], posts: &Value, album: &Value) -> NamedTempFile {
        let (posts, album) = (posts.to_string(), album.to_string());
        let mut files = vec![
            (POSTS, posts.as_bytes()),
            (super::ALBUM, album.as_bytes()),
            ("m/post.jpg", jpeg),
        ];
        files.extend(names.iter().map(|name| (name.as_str(), jpeg)));
        zip(&files)
    }

    #[test]
    fn every_album_picture_comes_in_and_none_takes_a_posts_place() {
        let names: Vec<_> = (0..45).map(|n| format!("m/{n:02}.jpg")).collect();
        let photos: Vec<_> = names
            .iter()
            .enumerate()
            .map(|(n, name)| super::listed(name, T + n as i64, ""))
            .collect();
        let jpeg = image(image::ImageFormat::Jpeg, 10);
        let file = lot(
            &names,
            &jpeg,
            &json!([pictured(T + 60, "one", &["m/post.jpg"])]),
            &super::album("Holiday", &photos),
        );
        let plan = planned(&file, "20261222_010000", None);
        assert_eq!((plan.pictures.len(), plan.thoughts), (46, 46));
        let mut segments: BTreeMap<&str, usize> = BTreeMap::new();
        for picture in &plan.pictures {
            *segments.entry(&picture.segment).or_default() += 1;
        }
        let sizes: Vec<_> = segments.into_iter().collect();
        assert_eq!(
            sizes,
            [
                ("024000_300", 20),
                ("024020_300", 20),
                ("024040_300", 5),
                ("024100_300", 1)
            ]
        );
        let ids: std::collections::BTreeSet<_> = plan.pictures.iter().map(|p| &p.id).collect();
        assert_eq!(ids.len(), 46);
        let lines = plan.lines.join("\n");
        for line in [
            super::super::plan::detail("picturesadded", "1"),
            super::super::plan::detail("albumpicturesadded", "45"),
        ] {
            assert!(lines.contains(&line), "{line}\n{lines}");
        }

        // An album is only its pictures, so without them it leaves nothing.
        let without = planned(&file, "20261222_010000", Some("none"));
        assert_eq!((without.pictures.len(), without.entries), (0, 1));
        assert_eq!(without.records.as_array().unwrap().len(), 1);
    }

    #[test]
    fn an_album_is_one_entry_and_each_caption_stays_with_its_picture() {
        let names: Vec<_> = (0..4).map(|n| format!("m/{n}.jpg")).collect();
        let mut album = super::album(
            "Holiday",
            &[
                super::listed(&names[0], T, ""),
                super::listed(&names[1], T + 1, "Low tide"),
                super::listed(&names[2], T + 1, ""),
                super::listed(&names[3], T + 2, ""),
                super::listed("m/film.mp4", T + 3, ""),
                super::listed("https://example.com/d.jpg", T + 3, ""),
                super::listed("m/gone.jpg", T + 3, ""),
            ],
        );
        album["description"] = json!("A week by the sea");
        let jpeg = image(image::ImageFormat::Jpeg, 10);
        let file = lot(&names, &jpeg, &json!([]), &album);
        let plan = planned(&file, "20261222_010000", None);
        assert_eq!(plan.entries, 2);
        // A receipt for each picture that came in, and none for the rest.
        assert_eq!(plan.records.as_array().unwrap().len(), 4);
        assert_eq!(plan.elsewhere, 1);

        let snapshot = plan.files.iter().find(|f| f.name == "social.json").unwrap();
        let entries = solstone_core_format::content::segment_items::split_posts(
            passage(&plan),
            snapshot.contents.as_bytes(),
        )
        .unwrap();
        assert!(!entries[0].0.contains("Low tide"));
        assert!(entries[1].0.contains("Low tide"));
        for (entry, _) in &entries {
            assert!(entry.contains("Holiday") && entry.contains("A week by the sea"));
        }
        let (_root, segment) = staged(&file, &plan);
        assert!(
            solstone_core_format::content::segment_items::holds_album_pictures(&{
                std::fs::write(segment.join("social.json"), &snapshot.contents).unwrap();
                segment.clone()
            })
        );
        let listed: PicturesFile =
            serde_json::from_slice(&std::fs::read(segment.join("pictures.json")).unwrap()).unwrap();
        let of: Vec<_> = listed.pictures.iter().map(|picture| picture.post).collect();
        assert_eq!(of, [0, 0, 0, 1]);
        // Its name says which album and caption are its own.
        let named = super::super::plan::detail("inalbum", "Holiday");
        for picture in &listed.pictures {
            assert!(picture.name.contains(&named), "{}", picture.name);
            assert_eq!(picture.name.contains("Low tide"), picture.post == 1);
        }
        for picture in &listed.pictures {
            let raw = segment.join(format!("att_{}.jpg", picture.attachment_id));
            assert_eq!(std::fs::read(raw).unwrap(), jpeg);
        }
    }

    #[test]
    fn five_minutes_of_posts_take_twenty_pictures() {
        let names: Vec<String> = (0..25)
            .map(|n| format!("photos_and_videos/{n}.jpg"))
            .collect();
        let members: Vec<_> = names
            .iter()
            .map(|name| (name.as_str(), image(image::ImageFormat::Jpeg, 9)))
            .collect();
        let uris: Vec<&str> = names.iter().map(String::as_str).collect();
        let file = export(
            &[
                pictured(T, "Many.", &uris[..15]),
                pictured(T + 30, "More.", &uris[15..]),
            ],
            &members,
        );
        let plan = planned(&file, "20261222_010000", None);
        assert_eq!(plan.pictures.len(), 20);
        let ids: std::collections::BTreeSet<_> = plan.pictures.iter().map(|p| &p.id).collect();
        assert_eq!(ids.len(), 20);
        assert_eq!(plan.pictures.iter().filter(|p| p.post == 1).count(), 5);
        assert_eq!(
            plan.pictures,
            planned(&file, "20261222_010000", None).pictures
        );
        // Another import of the same post names its pictures anew.
        let other = planned(&file, "20261222_020000", None);
        assert!(other.pictures.iter().all(|p| !ids.contains(&p.id)));
    }

    #[test]
    fn a_picture_damaged_past_its_start_is_settled_and_the_post_stays() {
        let mut long = image(image::ImageFormat::Jpeg, 40);
        long.extend((0..200_000u32).flat_map(|n| n.wrapping_mul(2_654_435_761).to_le_bytes()));
        let file = export(
            &[pictured(T, "Cracked.", &["photos_and_videos/a.jpg"])],
            &[("photos_and_videos/a.jpg", long)],
        );
        // Change one stored byte well past what the review reads.
        let mut bytes = std::fs::read(file.path()).unwrap();
        let middle = bytes.len() / 2;
        bytes[middle] ^= 0xff;
        std::fs::write(file.path(), bytes).unwrap();
        let plan = planned(&file, "20261222_010000", None);
        assert_eq!(plan.pictures.len(), 1);
        let (_root, segment) = staged(&file, &plan);
        let id = &plan.pictures[0].id;
        assert!(read_input(&segment, id).is_none());
        let state = read_state(&segment, id).unwrap();
        assert_eq!((state.state.as_str(), state.settled), ("failed", true));
        assert!(!segment.join(format!("att_{id}.jpg")).exists());
    }
}

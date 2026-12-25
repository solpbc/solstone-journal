// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use crate::registry::claims;
use solstone_core_import::RegistrySource;
use std::io::Write;

const WATCH: &str = "Takeout/YouTube and YouTube Music/history/watch-history.json";
const ACTIVITY: &str = "Takeout/My Activity/YouTube/MyActivity.html";

fn zip(path: &Path, entries: &[(&str, &str)]) {
    let mut writer = zip::ZipWriter::new(std::fs::File::create(path).unwrap());
    for (name, body) in entries {
        writer
            .start_file(*name, zip::write::SimpleFileOptions::default())
            .unwrap();
        writer.write_all(body.as_bytes()).unwrap();
    }
    writer.finish().unwrap();
}

fn review(entries: &[(&str, &str)], choices: &[(&str, &str)]) -> ProductPlan {
    let temp = tempfile::tempdir().unwrap();
    let file = temp.path().join("mixed.zip");
    zip(&file, entries);
    let options = choices
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    plan(
        &mut Archive::open(&file).unwrap(),
        temp.path(),
        &options,
        &TimeZone::get("America/Denver").unwrap(),
        "2026-12-01".parse().unwrap(),
        |key, n| format!("{key:?} {n}"),
    )
    .unwrap()
}

fn card(title: &str, when: &str) -> String {
    format!(
        r#"<div class="outer-cell mdl-cell"><div class="header-cell"><p>YouTube<br></p></div><div class="content-cell mdl-cell">Watched&nbsp;<a href="https://www.youtube.com/watch?v=demo">{} </a><br><a href="https://www.youtube.com/channel/123">Lab</a><br>{}<br></div></div>"#,
        title, when
    )
}

#[test]
fn youtube_zone_reexport_and_separate_precise_opens() {
    let first = card("A &amp; B", "Jun 5, 2026, 9:00:00 PM PDT");
    let second = card("A &amp; B", "Jun 5, 2026, 8:00:00 PM PST");
    let html = first.clone() + &second + &card("bad zone", "Jun 5, 2026, 8:00:00 PM CST");
    let p = review(&[(ACTIVITY, &html)], &[]);
    assert_eq!(p.entries, 1);
    assert!(p.files[0].contents.contains("A & B"));
    assert_eq!(p.metadata["unknown_rows"], 1);
    let opens=[123,321,123].map(|ms|json!({"header":"YouTube","title":"Watched A & B ", "titleUrl":"https://www.youtube.com/watch?v=demo","time":format!("2026-06-06T04:00:00.{ms}Z"),"subtitles":[{"name":"Lab"}]}));
    let p = review(
        &[
            (WATCH, &serde_json::to_string(&opens).unwrap()),
            (ACTIVITY, &first),
        ],
        &[],
    );
    assert_eq!(p.entries, 2);
    assert_eq!(p.files[0].day, "20260605");
    assert_eq!(p.metadata["already"], 2);
}

#[test]
fn youtube_exclusions_and_unfamiliar_files_are_counted() {
    let url = "https://www.youtube.com/watch?v=abc";
    let rows = json!([
        {"header":"YouTube Music","title":"Watched sound","titleUrl":url,"time":"2026-03-01T00:00:00Z"},
        {"header":"YouTube","title":"Watched paid","titleUrl":url,"details":[{"name":"From Google Ads"}],"time":"2026-03-01T00:00:00Z"},
        {"header":"YouTube","title":"Viewed story","titleUrl":"https://www.youtube.com/post/other"},
        {"header":"YouTube","title":"Searched for tea"},
        {"header":"YouTube","title":"Watched deleted"},
        {"header":"YouTube","title":"Watched no zone","titleUrl":url,"time":"2026-03-01T04:00:00"},
        {"header":"YouTube","title":"Watched forged","titleUrl":"https://example.org/watch?v=abc","time":"2026-03-01T00:00:00Z"},
        {"header":"YouTube","title":"Watched future","titleUrl":url,"time":"2027-01-01T00:00:00Z"}
    ]);
    let p = review(
        &[
            (WATCH, &rows.to_string()),
            (ACTIVITY, "unrecognized"),
            (
                "YouTube/subscriptions/subscriptions.csv",
                "Channel Id,Channel Url,Channel Title\nabc,url,label\n",
            ),
            ("YouTube/history/search-history.json", "[]"),
            ("YouTube/new.bin", "data"),
            ("My Activity/Maps/MyActivity.json", "[]"),
        ],
        &[],
    );
    assert_eq!(
        p.metadata,
        json!({"music":1,"ads":1,"posts":1,"searches":1,"unknown_rows":3,"outside_dates":1,"unknown_files":2,"undated_subscriptions":1,"search_files":1})
    );
    assert_eq!(p.lines.len(), 9);
    assert!(p.files.is_empty() && !p.settles);
}

#[test]
fn youtube_swedish_cards_range_and_ad_caption() {
    let cards = card("Bröd", "1 mars 2026 13:34:56 CET").replace("Watched", "Tittade på")
        + &card("reklam", "15 juli 2026 08:00:00 CEST").replace("Watched", "Tittade på")
        + "<b>Information:</b><br>&emsp;Från Google Ads<br>";
    let path = "Takeout/YouTube och YouTube Music/historik/visningshistorik.html";
    let p = review(
        &[(path, &cards)],
        &[("from", "2026-03-01"), ("through", "2026-03-01")],
    );
    assert_eq!(p.metadata, json!({"opened":1,"ads":1}));
    assert!(p.files[0].contents.contains("Bröd"));
    assert!(!p.files[0].contents.contains("reklam"));
    assert_eq!(
        review(&[(path, &cards)], &[("from", "2026-03-02")]).entries,
        0
    );
}

#[test]
fn youtube_comment_columns_and_multiline_fragments() {
    let old = r#"Comment ID,Channel ID,Comment Create Timestamp,Parent Comment ID,Video ID,Comment Text
r.1,c,2026-01-02T04:00:00.123456+00:00,r,v,"{""takeoutSegments"":[{""text"":""First""},{""text"":""!""}]}"
"#;
    let new = r#"Channel ID,Comment Create Timestamp,Price,Comment ID,Parent Comment ID,Video ID,Comment Text
c,2026-01-02T04:10:00Z,123456,r.2,r,v,"{""text"":""Hello, ""},{""text"":""one
two""}"
c,no date,0,r.3,r,v,ignored
"#;
    let p = review(
        &[
            ("YouTube/comments/comments.csv", old),
            ("YouTube/comments/comments(1).csv", new),
        ],
        &[],
    );
    assert_eq!(p.metadata, json!({"comments":2,"unknown_rows":1}));
    let text = &p.files[0].contents;
    assert!(text.contains("First!") && text.contains("Hello, one\ntwo"));
    assert!(!text.contains("123456") && !text.contains("ignored"));
    assert!(!p.records.to_string().contains("Hello"));
}

#[test]
fn youtube_does_not_change_registry_claims() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("mixed.zip");
    let note = r#"{"title":"Tea","textContent":"green","createdTimestampUsec":1500000000000000}"#;
    let blog = r#"<feed xmlns="http://www.w3.org/2005/Atom" xmlns:b="http://schemas.google.com/blogger/2018"><id>tag:blogger.com,1999:blog-123</id><entry><id>post-5</id><b:type>POST</b:type><published>2010-01-01T12:00:00Z</published><content type="text">Tea.</content></entry></feed>"#;
    for (other, expected) in [
        (vec![], (false, false)),
        (vec![("Takeout/Keep/k.json", note)], (true, false)),
        (
            vec![("Takeout/Blogger/Blogs/tea/feed.atom", blog)],
            (true, false),
        ),
        (
            vec![("Takeout/My Activity/Gemini Apps/MyActivity.json", "[]")],
            (false, true),
        ),
    ] {
        for with_history in [false, true] {
            let mut entries = other.clone();
            entries.push(("Takeout/Calendar/day.ics", "unused"));
            if with_history {
                entries.push((
                    WATCH,
                    r#"[{"header":"YouTube","time":"2026-01-01T00:00:00Z"}]"#,
                ))
            }
            zip(&path, &entries);
            assert_eq!(
                (
                    claims(RegistrySource::GoogleTakeout, &path).unwrap(),
                    claims(RegistrySource::Gemini, &path).unwrap()
                ),
                expected
            );
        }
    }
}

#[test]
fn youtube_many_openings_share_day_segments() {
    let mut rows = String::from("[");
    for i in 0..20_000 {
        if i != 0 {
            rows.push(',')
        }
        let time = Timestamp::from_second(1_600_000_000 + (i / 100) * 86400 + i % 100).unwrap();
        rows.push_str(&format!(r#"{{"header":"YouTube","title":"Watched demo{i}","titleUrl":"https://www.youtube.com/shorts/demo","time":"{time}"}}"#));
    }
    rows.push(']');
    let p = review(&[(WATCH, &rows)], &[]);
    assert_eq!(p.entries, 20_000);
    assert_eq!(p.files.len(), 200);
    assert_eq!(p.items.len(), 200);
    assert!(p.files[0].contents.contains("demo0"));
    assert!(p.files.last().unwrap().contents.contains("demo19999"));
}

#[test]
fn youtube_entry_budget_applies_during_decode_and_across_files() {
    let csv = "Comment ID,Comment Create Timestamp,Comment Text\na,2026-01-02T04:10:00Z,one\nb,2026-01-02T04:10:00Z,two\n";
    let mut part = Export {
        limit: 1,
        ..Export::default()
    };
    assert!(comments::read(csv.as_bytes(), &mut part).is_err());
    assert_eq!(part.rows.len(), 1);
    let temp = tempfile::tempdir().unwrap();
    let file = temp.path().join("mixed.zip");
    zip(
        &file,
        &[
            ("YouTube/comments/comments.csv", csv),
            (ACTIVITY, &card("extra", "Jun 5, 2026, 8:00:00 PM PST")),
        ],
    );
    assert!(Export::read(&mut Archive::open(&file).unwrap(), 2).is_err());
    let mut archive = Archive::open(&file).unwrap();
    archive
        .members
        .get_mut("My Activity")
        .unwrap()
        .get_mut("YouTube/MyActivity.html")
        .unwrap()
        .size = 128 * 1024 * 1024 + 1;
    assert!(Export::read(&mut archive, 3).is_err());
}

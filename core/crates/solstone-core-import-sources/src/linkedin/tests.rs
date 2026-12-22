// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::BTreeMap;
use std::io::Write;
use std::path::Path;

use jiff::civil::date;
use jiff::tz::TimeZone;
use solstone_core_entity::linkedin::{CONNECTIONS_FILE, CONNECTIONS_PASSAGE};
use tempfile::{NamedTempFile, TempDir};

use super::records::{Section, When, post_id, unquoted, when};
use super::*;
use crate::takeout::plan::ProductPlan;
use crate::zip_names::fixtures::{ascii, build_zip};

/// Files that must never be opened hold this, and so do columns never read.
const SECRET: &str = "CANARY-7f3a";
const NOTE: &str = "Notes:\n\"When exporting, some emails, and more, are missing.\"\n\n";
const CONNECTIONS: &str = "First Name,Last Name,URL,Connected On\n\
    Theo,Park,https://www.linkedin.com/in/theo-park,05 Jan 2023\n\
    Ines,Vale,https://www.linkedin.com/in/ines-vale,05 Jan 2023\n\
    ,,,11 Feb 2023\n";

fn zip(files: &[(&str, &str)]) -> NamedTempFile {
    let mut file = NamedTempFile::new().unwrap();
    file.write_all(&build_zip(
        &files
            .iter()
            .map(|(name, data)| ascii(name, data.as_bytes()))
            .collect::<Vec<_>>(),
    ))
    .unwrap();
    file
}

fn contents(files: &[(&str, &str)]) -> Contents {
    let mut all = vec![("Connections.csv", CONNECTIONS)];
    all.extend_from_slice(files);
    read(&mut Export::open(zip(&all).path()).unwrap().unwrap()).unwrap()
}

fn planned(journal: &Path, files: &[(&str, &str)], choices: &[(&str, &str)]) -> Vec<ProductPlan> {
    let selection: BTreeMap<String, String> = choices
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect();
    plan(
        zip(files).path(),
        journal,
        &selection,
        &TimeZone::UTC,
        date(2026, 12, 22),
        "20261222_120000",
    )
    .unwrap()
}

fn seconds(text: &str) -> i64 {
    match when(text) {
        Some(When::At(at)) => at,
        other => panic!("{text}: {other:?}"),
    }
}

fn link(at: i64) -> String {
    format!(
        "https://www.linkedin.com/feed/update/urn%3Ali%3Ashare%3A{}",
        ((at * 1000 + 400) << 22) | 77
    )
}

fn shares(rows: &[(&str, &str, &str)]) -> String {
    let mut out = "Date,ShareLink,ShareCommentary,SharedUrl,MediaUrl,Visibility\n".to_owned();
    for (date, link, words) in rows {
        let words = words.replace('"', "\"\"");
        out.push_str(&format!("{date},{link},\"{words}\",,,MEMBER_NETWORK\n"));
    }
    out
}

#[test]
fn only_linkedin_exports_are_claimed() {
    let claimed: &[&[(&str, &str)]] = &[
        &[("Connections.csv", CONNECTIONS)],
        &[("Basic_LinkedInDataExport.zip/connections.CSV", CONNECTIONS)],
        &[("Connections.csv", &format!("\u{feff}{NOTE}{CONNECTIONS}"))],
        &[("Shares_90000001.csv", &shares(&[]))],
        &[(
            "messages.csv",
            "\"CONVERSATION ID\",\"FROM\",\"SENDER PROFILE URL\"\n",
        )],
    ];
    for files in claimed {
        assert!(claims_path(zip(files).path()), "{files:?}");
    }
    let others: &[&[(&str, &str)]] = &[
        &[("Connections.csv", "Name,Date\nA,B\n")],
        &[("activities.csv", "Activity ID,Activity Date\n1,2\n")],
        &[("Takeout/Contacts/connections.txt", CONNECTIONS)],
        &[("your_facebook_activity/posts/your_posts_1.json", "[]")],
        &[("calendar.ics", "BEGIN:VCALENDAR")],
    ];
    for files in others {
        assert!(!claims_path(zip(files).path()), "{files:?}");
    }
}

#[test]
fn every_known_date_is_read_as_utc() {
    let at = seconds("2026-01-05 13:22:11");
    for text in [
        "2026-01-05 13:22:11 UTC",
        "2026/01/05 13:22:11 UTC",
        "Mon Jan 05 13:22:11 UTC 2026",
        "Mon Jan 05 13:22:11 GMT 2026",
    ] {
        assert_eq!(seconds(text), at, "{text}");
    }
    for text in [
        "1/5/26, 1:22 PM",
        "1/5/26, 1:22\u{202f}PM",
        "2026-01-05 13:22 UTC",
        "Jan 5, 2026 1:22 PM",
    ] {
        assert_eq!(seconds(text), at - 11, "{text}");
    }
    assert_eq!(when("05 Jan 2026"), Some(When::Day(date(2026, 1, 5))));
    for text in ["", "N/A", "Jan 2020", "2020", "31 Feb 2020"] {
        assert_eq!(when(text), None, "{text}");
    }
}

#[test]
fn a_post_loses_only_the_quotes_linkedin_put_on_every_line() {
    assert_eq!(
        unquoted("First line.\"\n\"\"\n\"Say \"no\"."),
        "First line.\n\nSay \"no\"."
    );
    for text in ["\"Just a quote\"", "One\ntwo \"three\"", "C:\\notes"] {
        assert_eq!(unquoted(text), text);
    }
}

#[test]
fn quotes_backslashes_commas_and_lines_survive_each_file() {
    let day = "2024-03-05 16:20:00";
    let post = link(seconds(day));
    let shares = shares(&[(day, &post, "One, two\"\n\"C:\\notes\"\n\"three")]);
    let comments = format!(
        "Date,Link,Message\n{day},{post},\"Thanks, \\\"team\\\"!\nBye\"\n,{post},No date\n"
    );
    let found = contents(&[
        ("Shares_90000001.csv", &shares),
        ("Comments_90000001.csv", &comments),
    ]);
    let words: Vec<&str> = found.records.iter().map(|r| r.words.as_str()).collect();
    assert_eq!(
        words,
        ["One, two\nC:\\notes\nthree", "Thanks, \"team\"!\nBye"]
    );
    assert_eq!((found.undated, found.unnamed), (1, 1));
    assert_eq!(found.connections.len(), 2);
}

#[test]
fn old_and_new_connection_columns_read_the_same() {
    let old = format!(
        "{NOTE}First Name,Last Name,URL,Email Address,Company,Position,Connected On\n\
         Theo,Park,https://www.linkedin.com/in/theo-park,{SECRET},Alder,\"Lead, Ops\",05 Jan 2023\n\
         LinkedIn,Member,,,,,05 Jan 2023\n"
    );
    let file = zip(&[("Connections.csv", &old)]);
    let found = read(&mut Export::open(file.path()).unwrap().unwrap()).unwrap();
    let theo = &found.connections[0];
    assert_eq!(
        (theo.company.as_str(), theo.title.as_str()),
        ("Alder", "Lead, Ops")
    );
    assert_eq!((found.connections.len(), found.unnamed), (1, 1));
    assert_eq!(contents(&[]).connections[0].link, theo.link);
    assert_eq!(theo.day, "20230105");
}

#[test]
fn one_row_of_bad_bytes_costs_only_itself() {
    let mut bytes = b"First Name,Last Name,URL,Connected On\nA,One,,05 Jan 2023\nB,".to_vec();
    bytes.extend_from_slice(b"\xff\xfe,,05 Jan 2023\nC,Three,,05 Jan 2023\nD,Too,few\n");
    let mut file = NamedTempFile::new().unwrap();
    file.write_all(&build_zip(&[ascii("Connections.csv", &bytes)]))
        .unwrap();
    let found = read(&mut Export::open(file.path()).unwrap().unwrap()).unwrap();
    let names: Vec<&str> = found.connections.iter().map(|c| c.first.as_str()).collect();
    assert_eq!((names, found.bad_rows), (vec!["A", "C"], 2));
}

#[test]
fn posts_whose_ids_disagree_with_their_dates_are_left_out() {
    let days = [
        "2024-01-05 10:00:00",
        "2024-01-20 10:00:00",
        "2024-07-05 10:00:00",
        "2024-07-20 10:00:00",
    ];
    let with = |offsets: [i64; 4]| {
        let links: Vec<String> = days
            .iter()
            .zip(offsets)
            .map(|(day, hours)| link(seconds(day) + hours * 3600))
            .collect();
        let rows: Vec<(&str, &str, &str)> = days
            .iter()
            .zip(&links)
            .map(|(day, link)| (*day, link.as_str(), "x"))
            .collect();
        contents(&[
            ("Shares.csv", &shares(&rows)),
            (
                "Comments.csv",
                "Date,Link,Message\n2024-01-05 10:00:00,l,hi\n",
            ),
        ])
    };
    assert_eq!(with([0; 4]).records.len(), 5);
    assert_eq!(with([0, 0, 0, 7]).records.len(), 5);
    for offsets in [[7; 4], [7, 7, 6, 6]] {
        let found = with(offsets);
        assert_eq!((found.records.len(), found.unplaced), (0, 5), "{offsets:?}");
        assert_eq!(found.connections.len(), 2);
    }
    assert_eq!(
        post_id("https://x/urn%3Ali%3AgroupPost%3A12-34?a=b").as_deref(),
        Some("groupPost:12-34")
    );
}

#[test]
fn an_article_is_dated_by_its_page_or_its_name_and_a_draft_is_not_one() {
    let page = |stamps: &str| {
        format!(
            "<html><head><title>Tides</title></head><body><h1><a href=\"https://www.linkedin.com/pulse/tides\">Tides</a></h1>{stamps}<p>The sea came in.</p></body></html>"
        )
    };
    let dated = page(
        "<p class=\"created\">Created on 2026-01-05 13:22</p><p class=\"published\">Published on 2026-01-05 13:40</p>",
    );
    let draft = page(
        "<p class=\"created\">Created on 2026-01-05 13:22</p><p class=\"published\">Published on ---</p>",
    );
    let bare = page("");
    let found = contents(&[
        ("Articles/Articles/dated.html", &dated),
        ("Articles/Articles/draft.html", &draft),
        ("Articles/Articles/2025-02-03 04:05:06.0-named.html", &bare),
        ("Articles/Articles/bare.html", &bare),
    ]);
    let at: Vec<i64> = found.records.iter().map(|r| r.at).collect();
    assert_eq!(
        at,
        [seconds("2025-02-03 04:05:06"), seconds("2026-01-05 13:40")]
    );
    assert_eq!((found.articles.len(), found.drafts), (1, 1));
    let article = &found.records[1];
    assert_eq!(
        (article.name.as_str(), article.words.as_str()),
        ("Tides", "The sea came in.")
    );
}

fn everything() -> Vec<(&'static str, String)> {
    let post = link(seconds("2024-03-05 16:20:00"));
    vec![
        ("Connections.csv", CONNECTIONS.to_owned()),
        (
            "Shares_90000001.csv",
            shares(&[("2024-03-05 16:20:00", &post, "Shipping day")]),
        ),
        (
            "Reactions_90000001.csv",
            format!("Date,Type,Link\n2024-03-05 16:21:00,LIKE,{post}\n"),
        ),
        (
            "Recommendations_Received.csv",
            "First Name,Last Name,Company,Job Title,Text,Creation Date,Status\n\
             Ines,Vale,Fen,Editor,Mara is a fine gardener,\"1/5/23, 12:00 PM\",VISIBLE\n"
                .to_owned(),
        ),
        (
            "Jobs/Job Applications_1.csv",
            format!(
                "Application Date,Contact Email,Contact Phone Number,Company Name,Job Title,Job Url,Resume Name,Question And Answers\n\
                 \"1/6/23, 9:15 PM\",{SECRET},{SECRET},Fen,Editor,u,{SECRET},{SECRET}\n"
            ),
        ),
        (
            "Events.csv",
            "Event Name,Event Time,Status,External Url\n\
             Tide talk,\"Jan 9, 2023 1:00 PM - Jan 9, 2023 2:00 PM\",APPROVED,\n\
             Later,\"Jan 9, 2027 1:00 PM - Jan 9, 2027 2:00 PM\",APPROVED,\n"
                .to_owned(),
        ),
        (
            "Profile.csv",
            format!("First Name,Last Name,Address,Birth Date,Headline,Summary\nMara,Quill,{SECRET},{SECRET},Gardener,\n"),
        ),
        (
            "Positions.csv",
            "Company Name,Title,Description,Location,Started On,Finished On\nAlder,Lead,,,Jan 2020,\n"
                .to_owned(),
        ),
        ("guide_messages.csv", SECRET.to_owned()),
        ("Logins.csv", SECRET.to_owned()),
        ("Receipts_v2.csv", SECRET.to_owned()),
        ("ImportedContacts.csv", SECRET.to_owned()),
    ]
}

fn borrowed<'a>(files: &'a [(&'static str, String)]) -> Vec<(&'static str, &'a str)> {
    files
        .iter()
        .map(|(name, text)| (*name, text.as_str()))
        .collect()
}

fn dump(plans: &[ProductPlan]) -> String {
    plans
        .iter()
        .map(|plan| {
            format!(
                "{:?}{:?}{}{:?}{:?}{}",
                plan.files, plan.items, plan.records, plan.lines, plan.choices, plan.metadata
            )
        })
        .collect()
}

#[test]
fn a_full_export_lands_where_the_scope_says() {
    let journal = TempDir::new().unwrap();
    let files = everything();
    let plans = planned(journal.path(), &borrowed(&files), &[]);
    let placed: Vec<(&str, &str, &str)> = plans
        .iter()
        .flat_map(|plan| &plan.files)
        .map(|file| (file.day.as_str(), file.segment.as_str(), file.name.as_str()))
        .collect();
    // A recommendation at noon and that day's connections keep apart.
    assert_eq!(
        placed,
        [
            ("20230105", "120000_300", PASSAGE),
            ("20230105", "120000_300", SNAPSHOT),
            ("20240305", "162000_300", PASSAGE),
            ("20240305", "162000_300", SNAPSHOT),
            ("20240305", "120000_300", PASSAGE),
            ("20240305", "120000_300", SNAPSHOT),
            ("20230105", "120000_299", CONNECTIONS_PASSAGE),
            ("20230105", "120000_299", CONNECTIONS_FILE),
            ("20230109", "130000_299", "event_transcript.md"),
        ]
    );
    assert_eq!((plans[0].entries, plans[1].entries), (5, 1));
    let all = dump(&plans);
    for never in [SECRET, "90000001", "reaction: like", "Later"] {
        assert!(!all.contains(never), "{never}");
    }
    let received = &plans[0].files[0].contents;
    assert!(received.contains("Ines Vale, Editor, Fen"));
    assert!(received.contains("> Mara is a fine gardener"));

    let more = planned(
        journal.path(),
        &borrowed(&files),
        &[("small", "yes"), ("jobs", "yes"), ("facts", "no")],
    );
    let all = dump(&more);
    assert!(all.contains("reaction: like") && all.contains("Editor, Fen"));
    // LinkedIn's own code for a reaction is kept beside the entry, never in it.
    let read = more[0].files.iter().filter(|file| file.name == PASSAGE);
    assert!(read.clone().count() > 0);
    assert!(read.clone().all(|file| !file.contents.contains("LIKE")));
    assert!(!all.contains(CONNECTIONS_FILE) && !all.contains(SECRET));
}

#[test]
fn what_an_import_keeps_for_itself_names_no_connection() {
    let journal = TempDir::new().unwrap();
    let plans = planned(journal.path(), &[("Connections.csv", CONNECTIONS)], &[]);
    let kept = format!(
        "{}{:?}{:?}",
        plans[0].records, plans[0].items, plans[0].lines
    );
    for name in ["Theo", "theo", "Park", "Vale", "linkedin.com"] {
        assert!(!kept.contains(name), "{name}");
    }
    assert_eq!(plans[0].records.as_array().unwrap().len(), 2);
}

#[test]
fn a_profile_keeps_each_line_as_linkedin_dated_it() {
    let found = contents(&[
        (
            "Positions.csv",
            "Company Name,Title,Started On,Finished On\nAlder,Lead,Jan 2020,\n",
        ),
        (
            "Education.csv",
            "School Name,Start Date\nFen College,2008\n",
        ),
        ("Skills.csv", "Name\nPruning\n"),
    ]);
    let sections: Vec<Section> = found.career.iter().map(|(section, _)| *section).collect();
    assert_eq!(
        sections,
        [Section::Position, Section::Education, Section::Skill]
    );
    assert_eq!(found.career[0].1[0].from, "Jan 2020");
}

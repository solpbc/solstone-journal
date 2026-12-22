// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Turns the export's tables and article pages into records.

use std::io;

use jiff::civil::{Date, DateTime};
use jiff::tz::TimeZone;
use percent_encoding::percent_decode_str;
use serde::{Deserialize, Serialize};
use solstone_core_entity::linkedin::{Connection, plain_link};

use super::archive::{Export, Shape};
use super::chats::Mail;
use super::table::{Row, Table};
use crate::old_blogs::markup;

/// Part of a record's identity, so a variant must never be renamed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Surface {
    Post,
    Repost,
    Article,
    Comment,
    RecommendationGiven,
    RecommendationReceived,
    Career,
    Event,
    Reaction,
    Vote,
    MemberFollow,
    CompanyFollow,
    EndorsementGiven,
    EndorsementReceived,
    Course,
    JobApplication,
    SavedJob,
    Connection,
}

impl Surface {
    /// Offered in the review and off unless the owner turns it on.
    pub fn is_small(self) -> bool {
        matches!(
            self,
            Self::Reaction
                | Self::Vote
                | Self::MemberFollow
                | Self::CompanyFollow
                | Self::EndorsementGiven
                | Self::EndorsementReceived
                | Self::Course
        )
    }

    /// The same, as a choice of its own.
    pub fn is_job(self) -> bool {
        matches!(self, Self::JobApplication | Self::SavedJob)
    }

    /// Dated by the clock that a post's own id can check.
    fn is_checked(self) -> bool {
        matches!(
            self,
            Self::Post | Self::Repost | Self::Comment | Self::Reaction | Self::Vote
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Record {
    pub surface: Surface,
    /// Seconds. An event's start; otherwise when it happened.
    pub at: i64,
    /// The owner's own words.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub words: String,
    /// Someone else's words about the owner.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub received: String,
    /// A person, company, event, course, job or article's name.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// What goes with the name: a role and company, a skill or a reaction.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub about: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub until: Option<i64>,
    /// A picture or video went with it. The export has only a link that expires.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub media: bool,
    /// The export gives no date, so `at` is the export's own day.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub undated: bool,
    /// What the owner's profile listed, for a career record.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub career: Vec<(Section, Vec<Listed>)>,
}

impl Record {
    pub(super) fn new(surface: Surface, at: i64) -> Self {
        Self {
            surface,
            at,
            words: String::new(),
            received: String::new(),
            name: String::new(),
            about: String::new(),
            links: Vec::new(),
            until: None,
            media: false,
            undated: false,
            career: Vec::new(),
        }
    }
}

/// Which part of a profile a line comes from. Part of its identity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Section {
    Headline,
    Summary,
    Position,
    Education,
    Certification,
    Project,
    Publication,
    Skill,
}

/// One line of the owner's profile, with dates as LinkedIn wrote them.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Listed {
    pub name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub place: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub from: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub until: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub text: String,
}

#[derive(Debug, Default)]
pub struct Contents {
    /// Ordered by time, then surface, then as written.
    pub records: Vec<Record>,
    pub connections: Vec<Connection>,
    pub career: Vec<(Section, Vec<Listed>)>,
    /// Articles with no date in the page or the file name.
    pub articles: Vec<Record>,
    /// Files that could not be read, by plain name.
    pub unreadable: Vec<String>,
    /// Rows left out of files that could be read.
    pub bad_rows: usize,
    pub undated: usize,
    pub unnamed: usize,
    pub drafts: usize,
    /// Records left out because the export's clock could not be trusted.
    pub unplaced: usize,
    pub(super) mail: Mail,
}

/// When something happened, no finer than the export says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum When {
    At(i64),
    Day(Date),
}

/// Any date LinkedIn is known to write, in any column. No zone means UTC.
pub(super) fn when(text: &str) -> Option<When> {
    const TIMES: &[&str] = &[
        "%Y-%m-%d %H:%M:%S",
        "%Y-%m-%d %H:%M",
        "%Y/%m/%d %H:%M:%S",
        "%Y/%m/%d %H:%M",
        "%m/%d/%y, %I:%M %p",
        "%m/%d/%Y, %I:%M %p",
        "%b %d, %Y %I:%M %p",
        "%b %d, %Y, %I:%M %p",
        "%a %b %d %H:%M:%S %Y",
    ];
    const DAYS: &[&str] = &["%d %b %Y", "%Y-%m-%d", "%b %d, %Y", "%m/%d/%y"];
    // `split_whitespace` also takes the narrow space some exports put before PM.
    let words: Vec<&str> = text
        .split_whitespace()
        .filter(|word| !matches!(*word, "UTC" | "GMT"))
        .collect();
    let text = words.join(" ");
    if let Some(at) = TIMES
        .iter()
        .find_map(|shape| DateTime::strptime(shape, &text).ok())
    {
        let at = at
            .to_zoned_datetime(TimeZone::UTC)
            .ok()?
            .timestamp()
            .as_second();
        return (at >= 86_400).then_some(When::At(at));
    }
    DAYS.iter()
        .find_map(|shape| Date::strptime(shape, &text).ok())
        .map(When::Day)
}

pub(super) fn time(text: &str) -> Option<i64> {
    match when(text)? {
        When::At(at) => Some(at),
        When::Day(_) => None,
    }
}

/// `share:7170000000000000000` from any link that names a post.
pub(super) fn post_id(link: &str) -> Option<String> {
    let link = percent_decode_str(link).decode_utf8_lossy();
    let (_, id) = link.split_once("urn:li:")?;
    let id: String = id
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, ':' | '-'))
        .collect();
    id.bytes().any(|b| b.is_ascii_digit()).then_some(id)
}

/// LinkedIn ids hold the time they were made, in Unix milliseconds above bit 22.
fn made_at(link: &str) -> Option<i64> {
    let id = post_id(link)?;
    let number: u64 = id.rsplit([':', '-']).next()?.parse().ok()?;
    let at = i64::try_from((number >> 22) / 1000).ok()?;
    // Older ids were plain counters: before 2010 is not a time.
    (at > 1_262_304_000).then_some(at)
}

/// Whether the posts' own ids say their dates are not UTC.
fn clock_unknown(records: &[Record]) -> bool {
    let apart: Vec<bool> = records
        .iter()
        .filter(|record| record.surface == Surface::Post)
        .filter_map(|record| Some(made_at(record.links.first()?)?.abs_diff(record.at) > 60))
        .collect();
    apart.len() >= 3 && apart.iter().filter(|apart| **apart).count() * 2 >= apart.len()
}

/// A post's lines each come in quotes of their own. Take them off only when
/// every line has them: anything else is what the owner wrote.
pub(super) fn unquoted(text: &str) -> String {
    if !text.contains('\n') {
        return text.to_owned();
    }
    let whole = format!("\"{text}\"");
    whole
        .split('\n')
        .map(|line| line.strip_prefix('"')?.strip_suffix('"'))
        .collect::<Option<Vec<_>>>()
        .map_or_else(|| text.to_owned(), |lines| lines.join("\n"))
        .trim()
        .to_owned()
}

fn joined<'a>(parts: impl IntoIterator<Item = &'a str>, with: &str) -> String {
    parts
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(with)
}

fn full_name(row: &Row, first: &str, last: &str) -> String {
    joined([row.get(first), row.get(last)], " ")
}

fn links<const N: usize>(row: &Row, columns: [&str; N]) -> Vec<String> {
    columns
        .iter()
        .map(|column| row.get(column))
        .filter(|link| !link.is_empty())
        .map(str::to_owned)
        .collect()
}

/// One row of a file of dated things. `None` when it has no usable time.
fn dated(shape: Shape, row: &Row) -> Option<Record> {
    use Surface as S;
    let (surface, date) = match shape {
        Shape::Shares => (S::Post, "date"),
        Shape::Reposts => (S::Repost, "date"),
        Shape::Comments => (S::Comment, "date"),
        Shape::RecommendationsGiven => (S::RecommendationGiven, "creation date"),
        Shape::RecommendationsReceived => (S::RecommendationReceived, "creation date"),
        Shape::Reactions => (S::Reaction, "date"),
        Shape::Votes => (S::Vote, "date"),
        Shape::MemberFollows => (S::MemberFollow, "date"),
        Shape::CompanyFollows => (S::CompanyFollow, "followed on"),
        Shape::EndorsementsGiven => (S::EndorsementGiven, "endorsement date"),
        Shape::EndorsementsReceived => (S::EndorsementReceived, "endorsement date"),
        Shape::Learning => (S::Course, "content completed at (if completed)"),
        Shape::JobApplications => (S::JobApplication, "application date"),
        Shape::SavedJobs => (S::SavedJob, "saved date"),
        Shape::Events => (S::Event, "event time"),
        _ => return None,
    };
    let (start, end) = match row.get(date).split_once(" - ") {
        Some((start, end)) if shape == Shape::Events => (start, time(end)),
        _ => (row.get(date), None),
    };
    let mut record = Record::new(surface, time(start)?);
    match shape {
        Shape::Shares => {
            record.words = unquoted(row.get("sharecommentary"));
            record.links = links(row, ["sharelink", "sharedurl"]);
            record.media = !row.get("mediaurl").is_empty();
        }
        Shape::Reposts => record.links = links(row, ["link"]),
        Shape::Comments => {
            record.words = row.get("message").to_owned();
            record.links = links(row, ["link"]);
        }
        Shape::RecommendationsGiven | Shape::RecommendationsReceived => {
            record.name = full_name(row, "first name", "last name");
            record.about = joined([row.get("job title"), row.get("company")], ", ");
            let text = unquoted(row.get("text"));
            if shape == Shape::RecommendationsGiven {
                record.words = text;
            } else {
                record.received = text;
            }
        }
        Shape::Reactions => {
            record.about = row.get("type").to_uppercase();
            record.links = links(row, ["link"]);
        }
        Shape::Votes => {
            record.about = row.get("optiontext").to_owned();
            record.links = links(row, ["link"]);
        }
        Shape::MemberFollows => {
            record.name = row.get("fullname").to_owned();
            // Someone since unfollowed keeps LinkedIn's word for it.
            record.about = Some(row.get("status"))
                .filter(|status| !status.eq_ignore_ascii_case("active"))
                .unwrap_or_default()
                .to_owned();
        }
        Shape::CompanyFollows => record.name = row.get("organization").to_owned(),
        Shape::EndorsementsGiven => {
            record.name = full_name(row, "endorsee first name", "endorsee last name");
            record.about = row.get("skill name").to_owned();
        }
        Shape::EndorsementsReceived => {
            record.name = full_name(row, "endorser first name", "endorser last name");
            record.about = row.get("skill name").to_owned();
        }
        Shape::Learning => record.name = row.get("content title").to_owned(),
        Shape::JobApplications | Shape::SavedJobs => {
            record.name = row.get("job title").to_owned();
            record.about = row.get("company name").to_owned();
        }
        Shape::Events => {
            record.name = row.get("event name").to_owned();
            record.until = end.filter(|end| *end > record.at);
            record.links = links(row, ["external url"]);
        }
        _ => {}
    }
    Some(record)
}

/// A row that says nothing, whenever it was.
fn is_blank(record: &Record) -> bool {
    [&record.words, &record.received, &record.name]
        .iter()
        .all(|text| text.is_empty())
        && record.links.is_empty()
}

/// Some rows are not dated on purpose: a course that was never finished.
fn never_happened(shape: Shape, row: &Row) -> bool {
    shape == Shape::Learning
        && matches!(
            row.get("content completed at (if completed)"),
            "" | "N/A" | "n/a"
        )
}

fn connection(row: &Row) -> Result<Connection, bool> {
    let Some(day) = when(row.get("connected on")) else {
        return Err(false);
    };
    let day = match day {
        When::Day(day) => day,
        When::At(at) => jiff::Timestamp::from_second(at)
            .map_err(|_| false)?
            .to_zoned_datetime(TimeZone::UTC)
            .date(),
    };
    let (first, last) = (row.get("first name"), row.get("last name"));
    // What LinkedIn writes for a closed or hidden account. It names no one.
    if (first.is_empty() && last.is_empty()) || (first == "LinkedIn" && last == "Member") {
        return Err(true);
    }
    Ok(Connection {
        first: first.to_owned(),
        last: last.to_owned(),
        link: row.get("url").to_owned(),
        day: solstone_core_time::day_key(day),
        company: row.get("company").to_owned(),
        title: row.get("position").to_owned(),
        exported: String::new(),
    })
}

fn listed(shape: Shape, table: &Table) -> Vec<(Section, Vec<Listed>)> {
    let lines = |make: &dyn Fn(&Row) -> Listed| {
        table
            .rows()
            .map(|row| make(&row))
            .filter(|line| !line.name.is_empty())
            .collect::<Vec<_>>()
    };
    let line = |row: &Row, name: &str, place: &str, from: &str, until: &str, text: &str| Listed {
        name: row.get(name).to_owned(),
        place: row.get(place).to_owned(),
        from: row.get(from).to_owned(),
        until: row.get(until).to_owned(),
        text: row.get(text).to_owned(),
    };
    match shape {
        // The same row holds an address and a birth date. They stay there.
        Shape::Profile => vec![
            (
                Section::Headline,
                lines(&|row| line(row, "headline", "", "", "", "")),
            ),
            (
                Section::Summary,
                lines(&|row| line(row, "summary", "", "", "", "")),
            ),
        ],
        Shape::Positions => vec![(
            Section::Position,
            lines(&|row| {
                let mut line = line(
                    row,
                    "title",
                    "company name",
                    "started on",
                    "finished on",
                    "description",
                );
                if line.name.is_empty() {
                    line.name = std::mem::take(&mut line.place);
                }
                line
            }),
        )],
        Shape::Education => vec![(
            Section::Education,
            lines(&|row| {
                line(
                    row,
                    "school name",
                    "degree name",
                    "start date",
                    "end date",
                    "notes",
                )
            }),
        )],
        Shape::Certifications => vec![(
            Section::Certification,
            lines(&|row| line(row, "name", "authority", "started on", "finished on", "")),
        )],
        Shape::Projects => vec![(
            Section::Project,
            lines(&|row| line(row, "title", "", "started on", "finished on", "description")),
        )],
        Shape::Publications => vec![(
            Section::Publication,
            lines(&|row| line(row, "name", "publisher", "published on", "", "description")),
        )],
        Shape::Skills => vec![(
            Section::Skill,
            lines(&|row| line(row, "name", "", "", "", "")),
        )],
        _ => Vec::new(),
    }
}

enum Article {
    Dated(Record),
    Undated(Record),
    Draft,
}

/// A page holds the title, sometimes when it was written and published, and
/// the text. A page that says it was never published is a draft.
fn article(file: &str, raw: &str) -> io::Result<Article> {
    let dom = html2text::config::plain()
        .parse_html(raw.as_bytes())
        .map_err(super::invalid)?;
    let (mut name, mut link) = (String::new(), String::new());
    let (mut created, mut published): (Option<String>, Option<String>) = (None, None);
    for node in markup::elements(&dom.document)? {
        let tag = node.element_name().unwrap_or_default();
        let class = markup::attr(&node, "class");
        let words = |node: &html2text::Handle| {
            markup::serialize(node)
                .and_then(|inner| crate::old_blogs::html(&inner))
                .map(|text| text.trim().to_owned())
        };
        if tag == "h1" && name.is_empty() {
            for inner in markup::elements(&node)? {
                let href = markup::attr(&inner, "href");
                if link.is_empty() && href.starts_with("https://") {
                    link = href;
                }
                // Rendered with its address, the title would carry it along.
                if let html2text::Element { attrs, .. } = &inner.data {
                    attrs.borrow_mut().retain(|a| &*a.name.local != "href");
                }
            }
            name = words(&node)?.trim_start_matches(['#', ' ']).to_owned();
            markup::remove(&node);
        } else if tag == "title" {
            markup::remove(&node);
        } else if class.split_whitespace().any(|c| c == "created") && created.is_none() {
            created = Some(words(&node)?);
            markup::remove(&node);
        } else if class.split_whitespace().any(|c| c == "published") && published.is_none() {
            published = Some(words(&node)?);
            markup::remove(&node);
        }
    }
    // A document can't be written back out itself, only its root element.
    let words = match markup::elements(&dom.document)?.first() {
        Some(root) => crate::old_blogs::html(&markup::serialize(root)?)?
            .trim()
            .to_owned(),
        None => String::new(),
    };
    let stamp = |text: &str| {
        text.find(|c: char| c.is_ascii_digit())
            .and_then(|at| time(&text[at..]))
    };
    let on = published.as_deref().and_then(stamp);
    // "Published on ---", or a page that has only when it was begun.
    if on.is_none() && (published.is_some() || created.is_some()) {
        return Ok(Article::Draft);
    }
    if name.is_empty() {
        name = file
            .rsplit_once('.')
            .map_or(file, |(stem, _)| stem)
            .to_owned();
    }
    let links = if link.is_empty() { vec![] } else { vec![link] };
    // Some file names begin `2026-01-05 13:22:11.0-`.
    let on = on.or_else(|| time(file.get(..19)?));
    let mut record = Record::new(Surface::Article, on.unwrap_or_default());
    record.name = name;
    record.words = words;
    record.links = links;
    record.undated = on.is_none();
    Ok(if record.undated {
        Article::Undated(record)
    } else {
        Article::Dated(record)
    })
}

/// Read every known file. One bad file or row leaves the others usable.
pub fn read(export: &mut Export) -> io::Result<Contents> {
    let mut out = Contents::default();
    for file in std::mem::take(&mut export.files) {
        let Ok(bytes) = export.bytes(&file) else {
            out.unreadable.push(file.name);
            continue;
        };
        if file.shape == Shape::Article {
            match std::str::from_utf8(&bytes)
                .map_err(super::invalid)
                .and_then(|raw| article(&file.name, raw))
            {
                Ok(Article::Dated(record)) => out.records.push(record),
                Ok(Article::Undated(article)) => out.articles.push(article),
                Ok(Article::Draft) => out.drafts += 1,
                Err(_) => out.unreadable.push(file.name),
            }
            continue;
        }
        if bytes.iter().all(u8::is_ascii_whitespace) {
            continue;
        }
        let Some(table) = Table::read(&bytes, &[file.column], file.shape == Shape::Comments) else {
            out.unreadable.push(file.name);
            continue;
        };
        out.bad_rows += table.unreadable;
        if file.shape == Shape::Connections {
            for row in table.rows() {
                match connection(&row) {
                    Ok(connection) => {
                        out.mail.name(
                            &plain_link(&connection.link),
                            &format!("{} {}", connection.first, connection.last),
                        );
                        out.connections.push(connection);
                    }
                    Err(true) => out.unnamed += 1,
                    Err(false) => out.undated += 1,
                }
            }
            continue;
        }
        match file.shape {
            Shape::Messages => {
                out.mail.read_messages(&table);
                continue;
            }
            Shape::Invitations => {
                out.bad_rows += out.mail.read_invitations(&table);
                continue;
            }
            Shape::Profile => {
                if let Some(row) = table.rows().next() {
                    let name = format!("{} {}", row.get("first name"), row.get("last name"));
                    name.trim().clone_into(&mut out.mail.profile);
                }
            }
            _ => {}
        }
        out.career.extend(
            listed(file.shape, &table)
                .into_iter()
                .filter(|(_, lines)| !lines.is_empty()),
        );
        if matches!(
            file.shape,
            Shape::Profile
                | Shape::Positions
                | Shape::Education
                | Shape::Certifications
                | Shape::Projects
                | Shape::Publications
                | Shape::Skills
        ) {
            continue;
        }
        for row in table.rows() {
            match dated(file.shape, &row) {
                Some(record) if !is_blank(&record) => out.records.push(record),
                Some(_) => out.bad_rows += 1,
                None if never_happened(file.shape, &row) => {}
                None => out.undated += 1,
            }
        }
    }
    if clock_unknown(&out.records) {
        let before = out.records.len();
        out.records.retain(|record| !record.surface.is_checked());
        out.unplaced = before - out.records.len();
    }
    out.career.sort_by_key(|(section, _)| *section);
    out.records
        .sort_by_key(|record| (record.at, record.surface));
    Ok(out)
}

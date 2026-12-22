// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Places an export's records in the journal, leaving out what is already there.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::Path;

use jiff::{Timestamp, civil::Date, tz::TimeZone};
use serde::{Deserialize, Serialize};
use serde_json::json;
use solstone_core_entity::linkedin::{
    self, CONNECTIONS_FILE, CONNECTIONS_PASSAGE, Connection, Key, Marks,
};

use super::records::{Listed, Record, Section, Surface, post_id};
use super::{Export, invalid, read};
use crate::save::SegmentFile;
use crate::shared::{WINDOW_SECONDS, window_by_offset};
use crate::takeout::keep_plan;
use crate::takeout::plan::{ProductPlan, live_records};

pub const SOURCE: &str = "linkedin";
/// Events join the owner's other calendar entries, under that permission.
const EVENTS: &str = "ics";
pub const SNAPSHOT: &str = "social.json";
pub const PASSAGE: &str = "social_transcript.md";
const EVENT_PASSAGE: &str = "event_transcript.md";
const NOON: &str = "120000";
type Selection = BTreeMap<String, String>;

fn copy(key: &str) -> String {
    solstone_core_cli_copy::text(&format!("journal.cli.importer.linkedin.{key}"))
}

fn detail(key: &str, value: &str) -> String {
    solstone_core_cli_copy::strings(
        &format!("journal.cli.importer.linkedin.{key}"),
        [("value", value)],
    )
}

/// One imported record, as its receipt remembers it. The receipt outlives the
/// segment, so a segment the owner deleted is not brought back, and it names
/// no one: what it holds are hashes only this journal can make.
///
/// Rows for events sit beside Facebook's in one receipt, which reads the first
/// six fields of every row there.
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Held {
    /// Lets the shared commit notice two imports of the same record, so one that
    /// was interrupted finishes before the other is planned.
    identity: String,
    surface: Surface,
    at: i64,
    content: String,
    day: String,
    segment: String,
    from: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    marks: Option<Marks>,
}

fn word<T: Serialize>(value: T) -> io::Result<String> {
    Ok(serde_json::to_value(value)?
        .as_str()
        .unwrap_or_default()
        .to_owned())
}

/// What makes a record the same one in a later export, its wording apart.
fn identity(key: &Key, record: &Record) -> io::Result<String> {
    let link = record.links.first().map(String::as_str).unwrap_or_default();
    let post = post_id(link).unwrap_or_else(|| link.to_owned());
    let at = record.at.to_string();
    let parts: Vec<&str> = match record.surface {
        Surface::Post | Surface::Repost | Surface::Vote if !post.is_empty() => vec![&post],
        Surface::Reaction => vec![&post, &record.about],
        Surface::Comment => vec![&post, &at],
        Surface::Article if !link.is_empty() => vec![link],
        Surface::Article => vec![&record.name],
        _ => vec![&at],
    };
    Ok(format!("{}:{}", word(record.surface)?, key.hash(&parts)))
}

/// What a record says. Links are left out: one post can have several.
fn content(key: &Key, record: &Record) -> String {
    key.hash(&[
        &record.words,
        &record.received,
        &record.name.to_lowercase(),
        &record.about.to_lowercase(),
    ])
}

#[derive(Debug, Default)]
struct Sorted {
    new: Vec<Record>,
    already: usize,
    edited: usize,
}

/// Compare one export with what earlier imports hold. Under each identity: the
/// same words are the same record, a leftover pairs with a held record as an
/// edit of it, and only what remains is new.
fn sort_new(
    key: &Key,
    records: Vec<Record>,
    held: &BTreeMap<String, Vec<String>>,
) -> io::Result<Sorted> {
    let mut groups: BTreeMap<String, Vec<Record>> = BTreeMap::new();
    for record in records {
        groups
            .entry(identity(key, &record)?)
            .or_default()
            .push(record);
    }
    let mut out = Sorted::default();
    for (identity, records) in groups {
        let mut before = held.get(&identity).cloned().unwrap_or_default();
        let mut left = Vec::new();
        for record in records {
            let says = content(key, &record);
            if let Some(at) = before.iter().position(|held| *held == says) {
                before.swap_remove(at);
                out.already += 1;
            } else {
                left.push(record);
            }
        }
        // Many events can share a start time, so an unmatched one is another.
        // So can follows and endorsements made in the same second.
        let by_words = left
            .first()
            .is_some_and(|r| r.surface == Surface::Event || r.surface.is_small());
        let edits = if by_words {
            0
        } else {
            before.len().min(left.len())
        };
        out.edited += edits;
        out.new.extend(left.into_iter().skip(edits));
    }
    out.new.sort_by_key(|record| (record.at, record.surface));
    Ok(out)
}

fn history(journal: &Path) -> io::Result<Vec<Held>> {
    let mut held = Vec::new();
    for source in [SOURCE, EVENTS] {
        for row in live_records(journal, source)? {
            if row["from"] == SOURCE {
                held.push(serde_json::from_value(row)?);
            }
        }
    }
    Ok(held)
}

/// The connections no earlier import holds. A changed profile address on a day
/// with one address gone and one new is the same connection, renamed.
fn new_connections(
    key: &Key,
    connections: Vec<Connection>,
    held: &[Held],
) -> (Vec<(Connection, Marks)>, usize) {
    let before: Vec<(&str, &Marks)> = held
        .iter()
        .filter_map(|row| Some((row.day.as_str(), row.marks.as_ref()?)))
        .collect();
    let connections: Vec<(Connection, Marks)> = connections
        .into_iter()
        .map(|connection| {
            let marks = key.marks(&connection);
            (connection, marks)
        })
        .collect();
    let here: BTreeSet<String> = connections
        .iter()
        .flat_map(|(_, marks)| [marks.link.clone(), marks.name.clone()])
        .filter(|mark| !mark.is_empty())
        .collect();
    let mut links: BTreeSet<&str> = before
        .iter()
        .map(|(_, marks)| marks.link.as_str())
        .collect();
    links.remove("");
    // Two people can share a name and a day. A name settles who a held row is
    // only when its address is missing or no longer in the export.
    let mut names: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for (_, marks) in &before {
        if !marks.name.is_empty() {
            names.entry(&marks.name).or_default().insert(&marks.link);
        }
    }
    let mut links_here = BTreeSet::new();
    let mut rows_here: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut fresh: BTreeMap<String, Vec<(Connection, Marks)>> = BTreeMap::new();
    let mut already = 0;
    for (connection, marks) in connections {
        // The same row twice in one export is one connection.
        let same_name = rows_here.entry(marks.name.clone()).or_default();
        let twice = if marks.link.is_empty() {
            !marks.name.is_empty() && !same_name.is_empty()
        } else {
            !links_here.insert(marks.link.clone())
                || (!marks.name.is_empty() && same_name.iter().any(String::is_empty))
        };
        same_name.push(marks.link.clone());
        if twice {
            continue;
        }
        let seen = links.contains(marks.link.as_str())
            || names.get_mut(marks.name.as_str()).is_some_and(|held| {
                let found = held
                    .iter()
                    .copied()
                    .find(|link| marks.link.is_empty() || !here.contains(*link));
                found.is_some_and(|link| held.remove(link))
            });
        if seen {
            already += 1;
        } else {
            fresh
                .entry(connection.day.clone())
                .or_default()
                .push((connection, marks));
        }
    }
    for (day, rows) in &mut fresh {
        let gone: BTreeSet<&str> = before
            .iter()
            .filter(|(held_day, marks)| {
                held_day == day && !here.contains(&marks.link) && !here.contains(&marks.name)
            })
            .map(|(_, marks)| marks.link.as_str())
            .collect();
        if gone.len() == 1 && rows.len() == 1 {
            rows.clear();
            already += 1;
        }
    }
    (fresh.into_values().flatten().collect(), already)
}

/// The first free segment name at `clock`, trying each length in turn.
fn coordinate(
    journal: &Path,
    source: &str,
    day: &str,
    clock: &str,
    mut lengths: impl Iterator<Item = i64>,
    reserved: &mut BTreeSet<(String, String)>,
) -> io::Result<String> {
    let dir = journal
        .join("chronicle")
        .join(day)
        .join(format!("import.{source}"));
    loop {
        let length = lengths
            .next()
            .ok_or_else(|| invalid("no available segment"))?;
        let key = format!("{clock}_{length}");
        if !dir.join(&key).try_exists()?
            && !dir.join(format!(".removing_{key}")).try_exists()?
            && reserved.insert((day.to_owned(), key.clone()))
        {
            return Ok(key);
        }
    }
}

fn label(surface: Surface) -> io::Result<String> {
    Ok(copy(&word(surface)?.replace('_', "")))
}

/// The button the owner pressed, by the name LinkedIn gives it. The export has
/// its own words for them, and one nobody has seen before says nothing.
fn reaction(code: &str) -> String {
    copy(match code {
        "LIKE" => "reactionlike",
        "PRAISE" => "reactioncelebrate",
        "APPRECIATION" => "reactionsupport",
        "EMPATHY" => "reactionlove",
        "INTEREST" => "reactioninsightful",
        "ENTERTAINMENT" => "reactionfunny",
        "MAYBE" => "reactioncurious",
        _ => return String::new(),
    })
}

fn local(at: i64, zone: &TimeZone) -> io::Result<jiff::ZonedDateTime> {
    Ok(Timestamp::from_second(at)
        .map_err(invalid)?
        .to_zoned_datetime(zone.clone()))
}

/// Someone else's words, set apart from the owner's.
fn quoted(text: &str) -> String {
    text.lines()
        .map(|line| format!("> {line}").trim_end().to_owned())
        .collect::<Vec<_>>()
        .join("\n")
}

fn listed(line: &Listed) -> String {
    let mut out = format!("- {}", line.name);
    if !line.place.is_empty() {
        out.push_str(&format!(", {}", line.place));
    }
    let dates: Vec<&str> = [line.from.as_str(), line.until.as_str()]
        .into_iter()
        .filter(|date| !date.is_empty())
        .collect();
    if !dates.is_empty() {
        out.push_str(&format!(" ({})", dates.join(" – ")));
    }
    for text in line.text.lines().filter(|text| !text.trim().is_empty()) {
        out.push_str(&format!("\n  {text}"));
    }
    out
}

/// What a reader sees for one record. Nothing here names a speaker: these are
/// written words, and each one says whose they are.
fn passage(record: &Record, zone: &TimeZone) -> io::Result<String> {
    let at = local(record.at, zone)?;
    let mut lines = Vec::new();
    if record.surface == Surface::Career {
        lines.push(format!("**{}**", label(Surface::Career)?));
        lines.push(detail("careernote", &at.strftime("%Y-%m-%d").to_string()));
        for (section, rows) in &record.career {
            let heading = copy(&format!("section{}", word(section)?));
            let rows: Vec<String> = match section {
                Section::Headline | Section::Summary => {
                    rows.iter().map(|row| row.name.clone()).collect()
                }
                _ => rows.iter().map(listed).collect(),
            };
            lines.push(format!("### {heading}\n\n{}", rows.join("\n")));
        }
        return Ok(lines.join("\n\n"));
    }
    if record.surface == Surface::Event {
        lines.push(format!("## {}", record.name));
        let mut when = at.strftime("%Y-%m-%d %H:%M").to_string();
        if let Some(until) = record.until {
            let until = local(until, zone)?;
            let shape = if until.date() == at.date() {
                "%H:%M"
            } else {
                "%Y-%m-%d %H:%M"
            };
            when.push_str(&format!(" – {}", until.strftime(shape)));
        }
        lines.push(format!("**{when}**"));
        lines.push(copy("eventnote"));
        lines.extend(record.links.iter().cloned());
        return Ok(lines.join("\n\n"));
    }
    let label = label(record.surface)?;
    lines.push(if record.undated {
        format!("**{label}**")
    } else {
        format!("**{} · {label}**", at.strftime("%H:%M"))
    });
    if record.undated {
        lines.push(copy("articleundated"));
    }
    let about = match record.surface {
        Surface::Reaction => reaction(&record.about),
        Surface::MemberFollow if !record.about.is_empty() => copy("unfollowed"),
        _ => record.about.clone(),
    };
    let named: Vec<&str> = [record.name.as_str(), about.as_str()]
        .into_iter()
        .filter(|text| !text.is_empty())
        .collect();
    if record.surface == Surface::RecommendationReceived {
        lines.push(detail("receivedfrom", &named.join(", ")));
        lines.push(quoted(&record.received));
    } else if !named.is_empty() {
        lines.push(named.join(", "));
    }
    if !record.words.is_empty() {
        lines.push(record.words.clone());
    }
    if record.media {
        lines.push(copy("media"));
    }
    if matches!(
        record.surface,
        Surface::Comment | Surface::Reaction | Surface::Vote | Surface::Repost
    ) {
        lines.push(copy("postmissing"));
    }
    lines.extend(record.links.iter().cloned());
    Ok(lines.join("\n\n"))
}

fn item(
    key: &Key,
    record: &Record,
    text: &str,
    day: &str,
    segment: &str,
    stream: &str,
) -> io::Result<serde_json::Value> {
    let label = label(record.surface)?;
    let title: String = [&record.name, &record.words, &label]
        .into_iter()
        .find_map(|text| text.lines().find(|line| !line.trim().is_empty()))
        .unwrap_or_default()
        .chars()
        .take(80)
        .collect();
    let said = if record.words.is_empty() {
        &record.received
    } else {
        &record.words
    };
    Ok(json!({
        "id": key.hash(&[&identity(key, record)?, &content(key, record), segment]),
        "title": title,
        "type": record.surface,
        "date": day,
        "preview": said.chars().take(200).collect::<String>(),
        "segments": [{"day": day, "key": segment, "stream": stream}],
        "source_us": record.at.saturating_mul(1_000_000),
        "social_text": text,
    }))
}

/// One connection as a line, dated by the day it is filed under.
fn connected(connection: &Connection) -> io::Result<String> {
    let name = [connection.first.as_str(), connection.last.as_str()]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    let mut lines = vec![detail("connectedwith", &name)];
    let role: Vec<&str> = [connection.title.as_str(), connection.company.as_str()]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect();
    if !role.is_empty() {
        let day: Date = connection.exported.parse().map_err(invalid)?;
        lines.push(solstone_core_cli_copy::strings(
            "journal.cli.importer.linkedin.listedthen",
            [
                ("value", role.join(", ").as_str()),
                ("day", &day.strftime("%Y-%m-%d").to_string()),
            ],
        ));
    }
    if !connection.link.is_empty() {
        lines.push(connection.link.clone());
    }
    Ok(lines.join("\n"))
}

fn chosen_day(selection: &Selection, key: &str) -> io::Result<Option<Date>> {
    match selection.get(key).map(String::as_str) {
        None | Some("") => Ok(None),
        Some(day) => day.parse().map(Some).map_err(invalid),
    }
}

fn yes_no(
    plan: &mut ProductPlan,
    selection: &Selection,
    key: &str,
    default: bool,
) -> io::Result<bool> {
    let chosen = match selection.get(key).map(String::as_str) {
        Some("yes") => true,
        Some("no") => false,
        None => default,
        Some(_) => return Err(invalid("unknown import choice")),
    };
    plan.choices.push(json!({"key": key, "label": copy(key),
        "options": [{"value": "no", "label": keep_plan::copy("no")},
                    {"value": "yes", "label": keep_plan::copy("yes")}],
        "selected": if chosen { "yes" } else { "no" }}));
    Ok(chosen)
}

/// The day in `Complete_LinkedInDataExport_12-20-2026.zip`.
fn day_in_name(media: &Path) -> Option<Date> {
    let name = media.file_name()?.to_str()?;
    let (_, day) = name.split_once("LinkedInDataExport_")?;
    Date::strptime("%m-%d-%Y", day.get(..10)?).ok()
}

/// Two plans: what the owner did on LinkedIn, and the events it lists.
pub fn plan(
    media: &Path,
    journal: &Path,
    selection: &Selection,
    zone: &TimeZone,
    today: Date,
) -> io::Result<Vec<ProductPlan>> {
    let mut export = Export::open(media)?.ok_or_else(|| invalid(copy("nothing")))?;
    if export.several {
        return Err(invalid(copy("several")));
    }
    let found = read(&mut export)?;
    let key = linkedin::ensure_key(journal)?;
    let held = history(journal)?;
    let mut posts = ProductPlan::new(SOURCE);
    let mut events = ProductPlan::new(EVENTS);
    let stream = format!("import.{SOURCE}");

    let from = chosen_day(selection, "from")?;
    let through = chosen_day(selection, "through")?;
    for (key, message) in [
        ("from", "journal.window.search.date.from"),
        ("through", "journal.window.search.date.through"),
    ] {
        posts.choices.push(json!({"key": key, "type": "date",
            "label": solstone_core_window_catalog::text(solstone_core_cli_copy::cli_locale(), message),
            "selected": selection.get(key).cloned().unwrap_or_default()}));
    }
    let in_span = |day: Date| {
        !(from.is_some_and(|from| day < from) || through.is_some_and(|through| day > through))
    };

    let mut newest: Option<Date> = None;
    for record in &found.records {
        if record.surface != Surface::Event {
            newest = newest.max(Some(local(record.at, zone)?.date()));
        }
    }
    for connection in &found.connections {
        newest = newest.max(connection.day.parse().ok());
    }
    let exported = day_in_name(media).or(newest).unwrap_or(today).min(today);
    let exported_key = solstone_core_time::day_key(exported);

    let offered = |wanted: fn(Surface) -> bool| found.records.iter().any(|r| wanted(r.surface));
    let small = offered(Surface::is_small) && yes_no(&mut posts, selection, "small", false)?;
    let jobs = offered(Surface::is_job) && yes_no(&mut posts, selection, "jobs", false)?;
    let facts = !found.connections.is_empty() && yes_no(&mut posts, selection, "facts", true)?;

    let (mut undated, mut upcoming) = (found.undated, 0);
    let (mut small_found, mut jobs_found) = (0, 0);
    let mut span: Option<(Date, Date)> = None;
    let mut wanted = Vec::new();
    for record in found.records {
        let day = local(record.at, zone)?.date();
        if day > today {
            if record.surface == Surface::Event {
                upcoming += 1;
            } else {
                undated += 1;
            }
            continue;
        }
        if record.surface.is_small() && !small {
            small_found += 1;
            continue;
        }
        if record.surface.is_job() && !jobs {
            jobs_found += 1;
            continue;
        }
        span = Some(span.map_or((day, day), |(a, b)| (a.min(day), b.max(day))));
        if in_span(day) {
            wanted.push(record);
        }
    }
    let mut connections = Vec::new();
    for mut connection in found.connections {
        let day: Date = connection.day.parse().map_err(invalid)?;
        if day > today {
            undated += 1;
            continue;
        }
        span = Some(span.map_or((day, day), |(a, b)| (a.min(day), b.max(day))));
        if in_span(day) {
            if !connection.company.is_empty() || !connection.title.is_empty() {
                connection.exported.clone_from(&exported_key);
            }
            connections.push(connection);
        }
    }
    let noon = exported
        .at(12, 0, 0, 0)
        .to_zoned_datetime(zone.clone())
        .map_err(invalid)?
        .timestamp()
        .as_second();
    if in_span(exported) {
        for mut article in found.articles {
            article.at = noon;
            wanted.push(article);
        }
    }

    let mut before: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for row in &held {
        before
            .entry(row.identity.clone())
            .or_default()
            .push(row.content.clone());
    }
    let mut sorted = sort_new(&key, wanted, &before)?;
    let (connections, already_connected) = new_connections(&key, connections, &held);

    // A section the export has not got says nothing, so only sections that are
    // there and new make a snapshot.
    let mut receipts: Vec<Held> = Vec::new();
    let sections: Vec<(String, String)> = found
        .career
        .iter()
        .map(|(section, lines)| {
            let content = key.hash(&[&serde_json::to_string(lines)?]);
            Ok((format!("career:{}", word(section)?), content))
        })
        .collect::<io::Result<_>>()?;
    let changed = sections.iter().any(|(identity, content)| {
        before
            .get(identity)
            .is_none_or(|before| !before.contains(content))
    });
    let newer = held
        .iter()
        .filter(|row| row.surface == Surface::Career)
        .all(|row| row.at <= noon);
    if changed && newer && in_span(exported) {
        let mut career = Record::new(Surface::Career, noon);
        career.career.clone_from(&found.career);
        sorted.new.push(career);
    }

    let mut reserved = BTreeSet::new();
    let (joined, written): (Vec<_>, Vec<_>) = sorted
        .new
        .into_iter()
        .partition(|record| record.surface == Surface::Event);
    let mut entries = written.len();
    // What is filed on the export's day only for want of a date keeps apart
    // from what did happen then.
    let (filed, timed): (Vec<_>, Vec<_>) = written
        .into_iter()
        .partition(|record| record.undated || record.surface == Surface::Career);
    let timed = timed
        .into_iter()
        .map(|record| Ok((Timestamp::from_second(record.at).map_err(invalid)?, record)))
        .collect::<io::Result<Vec<_>>>()?;
    let mut segments: Vec<(String, String, Vec<Record>)> = window_by_offset(timed, zone)
        .into_iter()
        .map(|window| {
            let clock = window.segment_key.split('_').next().unwrap_or_default();
            (
                window.day.clone(),
                clock.to_owned(),
                window.items.into_iter().map(|(_, record)| record).collect(),
            )
        })
        .collect();
    if !filed.is_empty() {
        segments.push((exported_key, NOON.to_owned(), filed));
    }
    for (day, clock, records) in segments {
        let segment = coordinate(
            journal,
            SOURCE,
            &day,
            &clock,
            WINDOW_SECONDS..i64::from(i32::MAX),
            &mut reserved,
        )?;
        let mut texts = Vec::new();
        for record in &records {
            let text = passage(record, zone)?;
            posts
                .items
                .push(item(&key, record, &text, &day, &segment, &stream)?);
            texts.push(text);
            let row = |identity, content| Held {
                identity,
                surface: record.surface,
                at: record.at,
                content,
                day: day.clone(),
                segment: segment.clone(),
                from: SOURCE.to_owned(),
                marks: None,
            };
            if record.surface == Surface::Career {
                receipts.extend(
                    sections
                        .iter()
                        .cloned()
                        .map(|(identity, content)| row(identity, content)),
                );
            } else {
                receipts.push(row(identity(&key, record)?, content(&key, record)));
            }
        }
        let units = records.len() as u64;
        let snapshot = json!({"schema": "solstone.social.records.v1", "source": SOURCE,
            "records": records});
        for (name, contents, units) in [
            (PASSAGE, texts.join("\n\n---\n\n"), units),
            (SNAPSHOT, serde_json::to_string(&snapshot)?, 0),
        ] {
            posts.files.push(SegmentFile {
                day: day.clone(),
                segment: segment.clone(),
                name: name.to_owned(),
                contents,
                units,
                calendar: false,
                display_receipt: None,
            });
        }
    }

    let matched = if facts && !connections.is_empty() {
        let new: Vec<Connection> = connections.iter().map(|(c, _)| c.clone()).collect();
        linkedin::people_matched(journal, &new)?
    } else {
        0
    };
    let connections_new = connections.len();
    entries += connections_new;
    let mut days: BTreeMap<String, Vec<(Connection, Marks)>> = BTreeMap::new();
    for row in connections {
        days.entry(row.0.day.clone()).or_default().push(row);
    }
    for (day, rows) in days {
        let segment = coordinate(
            journal,
            SOURCE,
            &day,
            NOON,
            (1..WINDOW_SECONDS).rev(),
            &mut reserved,
        )?;
        let title = detail("connections", &rows.len().to_string());
        // The item is kept with the import after a day is erased, so it says how
        // many and never who.
        posts.items.push(json!({
            "id": key.hash(&["day", &day, &segment]),
            "title": title,
            "type": Surface::Connection,
            "date": day,
            "preview": "",
            "segments": [{"day": day, "key": segment, "stream": stream}],
        }));
        let at = day
            .parse::<Date>()
            .and_then(|day| day.to_zoned_datetime(zone.clone()))
            .map_err(invalid)?
            .timestamp()
            .as_second();
        let mut texts = Vec::new();
        let mut lines = Vec::new();
        for (connection, marks) in &rows {
            texts.push(connected(connection)?);
            lines.push(serde_json::to_string(connection)?);
            let mark = if marks.link.is_empty() {
                &marks.name
            } else {
                &marks.link
            };
            receipts.push(Held {
                identity: format!("connection:{mark}"),
                surface: Surface::Connection,
                at,
                content: String::new(),
                day: day.clone(),
                segment: segment.clone(),
                from: SOURCE.to_owned(),
                marks: Some(marks.clone()),
            });
        }
        let mut files = vec![(CONNECTIONS_PASSAGE, texts.join("\n\n"), rows.len() as u64)];
        if facts {
            files.push((CONNECTIONS_FILE, lines.join("\n") + "\n", 0));
        }
        for (name, contents, units) in files {
            posts.files.push(SegmentFile {
                day: day.clone(),
                segment: segment.clone(),
                name: name.to_owned(),
                contents,
                units,
                calendar: false,
                display_receipt: None,
            });
        }
    }
    posts.records = serde_json::to_value(&receipts)?;

    let mut receipts = Vec::new();
    let mut reserved = BTreeSet::new();
    for record in joined {
        let at = local(record.at, zone)?;
        let day = solstone_core_time::day_key(at.date());
        // A calendar import starts at a length of 300 and counts up.
        let segment = coordinate(
            journal,
            EVENTS,
            &day,
            &at.strftime("%H%M%S").to_string(),
            (1..WINDOW_SECONDS).rev(),
            &mut reserved,
        )?;
        let text = passage(&record, zone)?;
        events
            .items
            .push(item(&key, &record, &text, &day, &segment, "import.ics")?);
        receipts.push(Held {
            identity: identity(&key, &record)?,
            surface: Surface::Event,
            at: record.at,
            content: content(&key, &record),
            day: day.clone(),
            segment: segment.clone(),
            from: SOURCE.to_owned(),
            marks: None,
        });
        events.files.push(SegmentFile {
            day,
            segment,
            name: EVENT_PASSAGE.to_owned(),
            contents: text,
            units: 1,
            calendar: false,
            display_receipt: None,
        });
    }
    events.records = serde_json::to_value(&receipts)?;
    posts.entries = entries;
    events.entries = events.items.len();
    posts.skipped = sorted.already + sorted.edited + already_connected;

    if !export.activity {
        posts.lines.push(copy("basic"));
    }
    if let Some((first, last)) = span {
        posts
            .lines
            .push(detail("span", &format!("{first} – {last}")));
    }
    for (key, count) in [
        ("connections", connections_new),
        ("matched", matched),
        ("already", sorted.already + already_connected),
        ("edited", sorted.edited),
        ("smallfound", small_found),
        ("jobsfound", jobs_found),
        ("upcoming", upcoming),
        ("undated", undated),
        ("unnamed", found.unnamed),
        ("drafts", found.drafts),
        ("unplaced", found.unplaced),
        ("badrows", found.bad_rows),
        ("left", export.left),
    ] {
        if count > 0 {
            posts.lines.push(detail(key, &count.to_string()));
        }
    }
    if export.messages {
        posts.lines.push(copy("messages"));
    }
    if !found.unreadable.is_empty() {
        posts
            .lines
            .push(detail("unreadable", &keep_plan::sample(&found.unreadable)));
        posts.ready &= yes_no(&mut posts, selection, "partial", false)?;
    }
    Ok(vec![posts, events])
}

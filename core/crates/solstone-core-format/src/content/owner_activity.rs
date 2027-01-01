// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! An activity's indexed entry as its owner reads it in search.
//!
//! The entry is a heading, a line for each stored field, then the story, and it
//! stays that way in the index and for agents. Here what the activity says is
//! told from what is stored beside it, by the labels the entry was written with.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::path::Path;

use serde::de::IgnoredAny;
use solstone_core_journal_io::{JournalRoot, read_relative_file_bounded};
use solstone_core_window_catalog::{ENGLISH, strings, text};

use super::{Family, activities, parse_jsonl_objects, resolve_spec};
use crate::reaction_display;
use crate::stored_markdown::Message;

const KIND: usize = 0;
const TIME: usize = 4;
const LEVEL: usize = 5;
const DESCRIPTION: usize = 6;
const DETAILS: usize = 7;
const TOPICS: usize = 15;

/// The labelled lines of an entry, in the order they are written.
const FIELDS: [(&str, &str); 16] = [
    ("journal.window.content.activity.field.activity", "value"),
    ("journal.window.content.activity.field.kind", "value"),
    ("journal.window.content.activity.field.facet", "value"),
    ("journal.window.content.activity.field.day", "value"),
    ("journal.window.content.activity.field.time", "value"),
    ("journal.window.content.activity.field.level", "value"),
    ("journal.window.content.activity.field.description", "value"),
    ("journal.window.content.activity.field.details", "value"),
    ("journal.window.content.activity.role.attendee", "names"),
    ("journal.window.content.activity.role.heard", "names"),
    ("journal.window.content.activity.role.mentioned", "names"),
    ("journal.window.content.activity.role.visible", "names"),
    ("journal.window.content.activity.role.photo", "names"),
    ("journal.window.content.activity.role.camera", "names"),
    ("journal.window.content.activity.role.other", "names"),
    ("journal.window.content.activity.topics", "topics"),
];

/// Labels an entry indexed by an earlier journal can still have. A past day's
/// file is not indexed again until it changes.
const EARLIER_LEVEL: &str = "- Level: ";
const EARLIER_SAVED: [&str; 3] = ["Saved commitment: ", "Saved closure: ", "Saved decision: "];

/// What an entry says, and what it only holds.
#[derive(Debug, PartialEq, Eq)]
pub struct OwnerActivity {
    /// Its title, description, details and story, each thing once, in Markdown.
    pub text: String,
    /// The entry's other lines: its kind, its time, who was there, its topics.
    pub beside: Vec<String>,
    /// When the activity started, `HH:MM`.
    pub start: Option<String>,
}

/// An entry's parts as they were written.
#[derive(Default)]
struct Entry {
    title: String,
    fields: BTreeMap<usize, String>,
    story: String,
    beside: Vec<String>,
}

impl Entry {
    fn field(&self, at: usize) -> &str {
        self.fields.get(&at).map_or("", String::as_str)
    }

    /// The part of an entry that every journal has written the same way.
    fn opening(&self) -> [&str; 5] {
        [
            &self.title,
            self.field(KIND),
            self.field(TIME),
            self.field(DESCRIPTION),
            self.field(DETAILS),
        ]
    }
}

/// Whether `rel` is a facet's activities for a day.
#[must_use]
pub fn is_activity_path(rel: &str) -> bool {
    resolve_spec(rel).is_some_and(|spec| spec.family == Family::Activity)
}

/// The words before a message's value and after it. A message that starts with
/// its value has no words to tell it by.
fn label(locale: &str, id: &str, name: &str) -> Option<(String, String)> {
    const VALUE: &str = "\u{f0000}";
    let line = strings(locale, id, [(name, VALUE)]);
    let (before, after) = line.split_once(VALUE)?;
    before
        .contains(char::is_alphabetic)
        .then(|| (before.to_owned(), after.to_owned()))
}

fn labels(locale: &str, id: &str, name: &str) -> Vec<(String, String)> {
    // A row whose translation can't be used is shown in English.
    [locale, ENGLISH]
        .into_iter()
        .filter_map(|locale| label(locale, id, name))
        .collect()
}

/// A labelled line's value and the words after it. A value of several lines
/// has those at the end of its last.
fn value<'a, 'b>(line: &'a str, labels: &'b [(String, String)]) -> Option<(&'a str, &'b str)> {
    labels
        .iter()
        .find_map(|(before, after)| Some((line.strip_prefix(before.as_str())?, after.as_str())))
}

fn read(content: &str, locale: &str) -> Entry {
    let mut known = FIELDS.map(|(id, name)| labels(locale, id, name));
    known[LEVEL].push((EARLIER_LEVEL.to_owned(), String::new()));
    let mut saved = labels(
        locale,
        "journal.window.content.activity.saved.relation",
        "value",
    );
    saved.extend(EARLIER_SAVED.map(|before| (before.to_owned(), String::new())));
    let omitted =
        [locale, ENGLISH].map(|locale| text(locale, "journal.window.content.activity.omitted"));

    // A description and its details can have blank lines of their own. One goes
    // on past a blank line only when a stored line comes later: the details, or
    // who was there, each written right under the last line of what is before it.
    // A story can have topics too, so those never say that a value goes on.
    let goes_on_to = |rest: &[&str], next: usize| {
        let field = |line: &str| (next..FIELDS.len()).find(|&at| value(line, &known[at]).is_some());
        (1..rest.len()).find(|&at| {
            !rest[at - 1].is_empty()
                && match field(rest[at]) {
                    None | Some(TOPICS) => false,
                    Some(DETAILS) => true,
                    // Nothing but stored lines comes under who was there.
                    Some(_) => rest[at..]
                        .iter()
                        .take_while(|line| !line.is_empty())
                        .all(|line| field(line).is_some()),
                }
        })
    };

    let mut entry = Entry::default();
    let lines = content.lines().collect::<Vec<_>>();
    let heading = lines.first().copied().unwrap_or_default();
    heading
        .strip_prefix("### ")
        .unwrap_or(heading)
        .clone_into(&mut entry.title);
    // Each label is written once and in order, so a description that has a line
    // like an earlier label keeps it.
    let mut last = None;
    let mut ends = BTreeMap::new();
    let mut at_line = 1;
    while let Some(&line) = lines.get(at_line) {
        let next = last.map_or(0, |at| at + 1);
        if line.is_empty()
            && let Some(at) = last
        {
            let rest = &lines[at_line..];
            let Some(end) = matches!(at, DESCRIPTION | DETAILS)
                .then(|| goes_on_to(rest, next))
                .flatten()
            else {
                break;
            };
            let value: &mut String = entry.fields.entry(at).or_default();
            for line in &rest[..end] {
                value.push('\n');
                value.push_str(line);
            }
            at_line += end;
            continue;
        }
        at_line += 1;
        let field = (next..FIELDS.len()).find_map(|at| Some((at, value(line, &known[at])?)));
        if let Some((at, (value, after))) = field {
            entry.fields.insert(at, value.to_owned());
            ends.insert(at, after);
            last = Some(at);
        }
        match last {
            Some(at @ (DESCRIPTION | DETAILS)) => {
                if field.is_none() {
                    let value = entry.fields.entry(at).or_default();
                    value.push('\n');
                    value.push_str(line);
                }
            }
            Some(_) => entry
                .beside
                .push(line.strip_prefix("- ").unwrap_or(line).to_owned()),
            None => {
                entry.title.push('\n');
                entry.title.push_str(line);
            }
        }
    }
    let mut story = lines.get(at_line + 1..).unwrap_or_default().to_vec();
    // A saved relation is one line of JSON.
    let record = |line: &str| {
        value(line, &saved).is_some_and(|(value, after)| {
            let value = value.strip_suffix(after).unwrap_or(value);
            serde_json::from_str::<IgnoredAny>(value).is_ok()
        })
    };
    let notice = |line: &str| omitted.iter().any(|omitted| line == omitted);
    // Said last, when the entry was written from only a part of the activity.
    let partial = [locale, ENGLISH].map(|locale| {
        [Message::PartialStory, Message::PartialInput].map(|note| note.render(locale))
    });
    // The topics end the story, and only what is saved with it can follow them.
    // A line like them with more story after it is the story's own.
    if let Some(at) = story
        .iter()
        .rposition(|line| value(line, &known[TOPICS]).is_some())
        && story[at + 1..]
            .iter()
            .take_while(|line| partial.iter().flatten().all(|note| *line != note))
            .all(|line| line.is_empty() || value(line, &saved).is_some() || notice(line))
    {
        entry.beside.push(story.remove(at).to_owned());
    }
    let mut kept: Vec<&str> = Vec::new();
    for line in story {
        let record = record(line);
        if record {
            entry.beside.push(line.to_owned());
        }
        if !record && !notice(line) {
            kept.push(line);
        } else if kept.last().is_some_and(|line| line.is_empty()) {
            // The blank line that set it apart goes too.
            kept.pop();
        }
    }
    kept.join("\n").trim().clone_into(&mut entry.story);
    for (at, value) in &mut entry.fields {
        *value = value
            .strip_suffix(ends[at])
            .unwrap_or(value)
            .trim()
            .to_owned();
    }
    entry
}

/// Whether `text` says all that `part` does. A story opens with the sentence its
/// activity's title and description were made from, less its "You".
fn says(text: &str, part: &str) -> bool {
    const WORDS: usize = 4;
    let plain = |text: &str| {
        text.split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase()
            .trim_end_matches(['.', '\u{2026}'])
            .to_owned()
    };
    let (text, part) = (plain(text), plain(part));
    if part.is_empty() {
        return true;
    }
    let edge = |beside: Option<char>| beside.is_none_or(|c| !c.is_ascii_alphanumeric());
    text.match_indices(&part).any(|(start, _)| {
        let end = start + part.len();
        // A name of a word or two can come up in a story that doesn't give it.
        (matches!(&text[..start], "" | "you ") || part.split(' ').count() >= WORDS)
            && edge(text[..start].chars().next_back())
            && edge(text[end..].chars().next())
    })
}

/// An activity's indexed entry, in English or in `locale`, as its owner reads it.
#[must_use]
pub fn owner_activity(content: &str, locale: &str) -> OwnerActivity {
    let entry = read(content, locale);
    // An older like or repost is stored with account codes. It reads here as the
    // activity itself does.
    let parts = [
        entry.title.trim(),
        entry.field(DESCRIPTION),
        entry.field(DETAILS),
        &entry.story,
    ]
    .map(|part| match reaction_display::shown(part.trim(), locale) {
        Some(shown) => Cow::Owned(shown),
        None => Cow::Borrowed(part),
    });
    let parts = parts.each_ref().map(|part| &**part);
    let mut said: Vec<(usize, &str)> = Vec::new();
    for (at, part) in parts.into_iter().enumerate() {
        if !parts[at + 1..]
            .iter()
            .any(|later| says(later, part) && !says(part, later))
            && !said.iter().any(|(_, before)| says(before, part))
            && !part.is_empty()
        {
            said.push((at, part));
        }
    }
    let text = said
        .into_iter()
        .map(|(at, part)| match at {
            0 => format!("### {part}"),
            _ => part.to_owned(),
        })
        .collect::<Vec<_>>()
        .join("\n\n");
    let start = entry
        .field(TIME)
        .get(..5)
        .filter(|start| format!("{start}:00").parse::<jiff::civil::Time>().is_ok())
        .map(str::to_owned);
    OwnerActivity {
        text,
        beside: entry.beside,
        start,
    }
}

/// The activity an indexed entry was written from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntryActivity {
    pub id: String,
    /// The owner wrote or changed some of what it says.
    pub edited: bool,
}

/// The activities that a day file's indexed entries were written from, by entry
/// position. An entry's words can be older than the file, so one
/// is named only when the record in its place still says exactly that, or when
/// one record alone has its title, kind, time, description and details. A body
/// record isn't named: its day can show it under another record's id.
#[must_use]
pub fn entry_activities<'a>(
    root: &Path,
    rel: &str,
    entries: impl IntoIterator<Item = (i64, &'a str)>,
) -> BTreeMap<i64, EntryActivity> {
    const MAX_BYTES: usize = 32 * 1024 * 1024;
    let records = || {
        let journal = JournalRoot::open(root).ok()?;
        let file = read_relative_file_bounded(&journal, Path::new(rel), MAX_BYTES).ok()??;
        Some(parse_jsonl_objects(std::str::from_utf8(&file.bytes).ok()?))
    };
    let Some(records) = records().filter(|_| is_activity_path(rel)) else {
        return BTreeMap::new();
    };
    let written = activities::render(Some(rel), &records)
        .chunks
        .into_iter()
        .take(activities::non_body_entries(&records))
        .map(|chunk| {
            let source = chunk.source.unwrap_or_default();
            let activity = source
                .get("id")
                .and_then(serde_json::Value::as_str)
                .filter(|id| !id.is_empty() && !activities::is_hidden_activity(&source))
                .map(|id| EntryActivity {
                    id: id.to_owned(),
                    edited: ["title", "description", "details", "story"]
                        .iter()
                        .any(|field| activities::activity_field_held(&source, field)),
                });
            (chunk.content, activity)
        })
        .collect::<Vec<_>>();
    entries
        .into_iter()
        .filter_map(|(position, content)| {
            let content = content.trim();
            let in_place = usize::try_from(position)
                .ok()
                .and_then(|at| written.get(at))
                .filter(|(now, _)| now.trim() == content);
            let found = in_place.or_else(|| {
                let entry = read(content, ENGLISH);
                if entry.field(TIME).is_empty() {
                    return None;
                }
                let mut same = written
                    .iter()
                    .filter(|(now, _)| read(now.trim(), ENGLISH).opening() == entry.opening());
                same.next().filter(|_| same.next().is_none())
            })?;
            Some((position, found.1.clone()?))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;
    use crate::content::JsonObject;

    const REL: &str = "facets/work/activities/20260202.jsonl";

    fn row(value: Value) -> JsonObject {
        value.as_object().unwrap().clone()
    }

    fn written(record: &JsonObject, locale: &str) -> String {
        let records = std::slice::from_ref(record);
        activities::render_for_locale(Some(REL), records, locale).chunks[0]
            .content
            .trim()
            .to_owned()
    }

    #[test]
    fn an_older_like_is_told_without_its_account_codes() {
        for locale in [ENGLISH, "fr", "ja"] {
            for kind in ["like", "repost"] {
                let coded = strings(
                    locale,
                    &format!("journal.window.sources.bluesky.activity.{kind}"),
                    [("account", "ada.example"), ("subject", "did:plc:abc234")],
                );
                let stored = row(json!({
                    "id": "a1", "activity": "social", "facet": "work", "day": "20260202",
                    "title": coded, "description": coded, "segments": ["091500_300"],
                }));
                assert_eq!(
                    owner_activity(&written(&stored, locale), locale).text,
                    format!(
                        "### {}",
                        text(
                            locale,
                            &format!("journal.window.transcripts.social.row.{kind}")
                        )
                    ),
                    "{locale} {kind}"
                );
            }
        }
    }

    #[test]
    fn an_activity_says_each_thing_once_without_what_is_stored_beside_it() {
        let stored = row(json!({
            "id": "a1", "activity": "meeting", "facet": "work", "day": "20260202",
            "title": "Ada Example planned the porch", "level_avg": 0.75,
            "description": "Ada Example planned the porch with Tom.\n- Time: after lunch",
            "details": "The rail comes first.\nThen the steps.",
            "segments": ["091500_300", "100000_300"],
            "participation": [
                {"name": "Ada Example", "role": "attendee"},
                {"name": "Tom Sample", "role": "mentioned"},
            ],
            "story": {"body": "You drew the rail.\n\nTopics: none settled.\n\nThen you left.",
                      "topics": ["porch", "wood"], "partial_input": {}},
            "relations": [{"from_entity_id": "ada", "to_entity_id": "tom"}],
        }));
        for locale in [ENGLISH, "fr", "ja", "my", "te"] {
            let content = written(&stored, locale);
            let shown = owner_activity(&content, locale);
            let notice = content.rsplit_once("\n\n").unwrap().1;
            assert_eq!(
                shown.text,
                format!(
                    "Ada Example planned the porch with Tom.\n- Time: after lunch\n\n\
                     The rail comes first.\nThen the steps.\n\n\
                     You drew the rail.\n\nTopics: none settled.\n\nThen you left.\n\n{notice}"
                ),
                "{locale}"
            );
            assert_eq!(shown.start.as_deref(), Some("09:15"), "{locale}");
            // Kind, facet, day, time, level, two of people, topics, a relation.
            assert_eq!(shown.beside.len(), 9, "{locale}: {:?}", shown.beside);
        }
    }

    #[test]
    fn a_description_and_details_of_several_paragraphs_are_read_whole() {
        let stored = row(json!({
            "id": "a1", "activity": "meeting", "facet": "work", "day": "20260202",
            "title": "Porch plans",
            "description": "Planned the porch.\n\nTo bring:\n\n- Attendees: two chairs\n- Wood: six boards",
            "details": "The rail comes first.\n\nThen the steps.",
            "segments": ["091500_300"],
            "participation": [
                {"name": "Ada Example", "role": "attendee"},
                {"name": "Tom Sample", "role": "heard"},
            ],
            "story": {"body": "You drew the rail.\n\nThen you left.", "topics": ["porch", "wood"]},
        }));
        for locale in [ENGLISH, "fr", "ja", "my", "te"] {
            let shown = owner_activity(&written(&stored, locale), locale);
            assert_eq!(
                shown.text,
                "### Porch plans\n\n\
                 Planned the porch.\n\nTo bring:\n\n- Attendees: two chairs\n- Wood: six boards\n\n\
                 The rail comes first.\n\nThen the steps.\n\n\
                 You drew the rail.\n\nThen you left.",
                "{locale}"
            );
            // Kind, facet, day, time, one there, one heard, topics.
            assert_eq!(shown.beside.len(), 7, "{locale}: {:?}", shown.beside);
        }
        // With no one in it, the details still end the description.
        let mut alone = stored;
        alone.remove("participation");
        let shown = owner_activity(&written(&alone, ENGLISH), ENGLISH);
        assert!(!shown.text.contains("- Details:"), "{}", shown.text);
        assert!(
            shown.text.contains("Then the steps.\n\nYou drew the rail."),
            "{}",
            shown.text
        );
    }

    #[test]
    fn a_topics_line_with_more_story_after_it_stays_in_the_story() {
        let body = "You drew the rail.\nTopics: none settled.\n\nThen you left.";
        let mut stored = row(json!({
            "id": "a1", "activity": "meeting", "title": "Porch plans", "story": {"body": body},
        }));
        let shown = |stored: &JsonObject| owner_activity(&written(stored, ENGLISH), ENGLISH);
        assert_eq!(shown(&stored).text, format!("### Porch plans\n\n{body}"));
        // What is saved with the activity comes after the story and isn't more of it.
        stored.insert(
            "story".into(),
            json!({"body": body, "topics": ["porch"], "partial_input": {}}),
        );
        stored.insert("relations".into(), json!([{"from_entity_id": "ada"}]));
        let shown = shown(&stored);
        assert!(shown.text.contains(body), "{}", shown.text);
        assert!(!shown.text.contains("Topics: porch"), "{}", shown.text);
        assert!(
            shown.beside.contains(&"Topics: porch".to_owned()),
            "{shown:?}"
        );
    }

    #[test]
    fn a_story_is_kept_apart_from_a_description_with_no_one_after_it() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join(REL);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let make = |body: &str| {
            row(json!({
                "id": "a1", "activity": "chores", "title": "Porch", "segments": ["091500_300"],
                "description": "Swept it.",
                "story": {"body": body, "topics": ["porch"]},
            }))
        };
        // A story can list people the way a stored line does.
        let body =
            "You swept.\n\nWho helped:\n- Attendees: Ada Example\n- Next: paint\n\nThen you left.";
        let entry = written(&make(body), ENGLISH);
        let shown = owner_activity(&entry, ENGLISH);
        assert_eq!(shown.text, format!("### Porch\n\nSwept it.\n\n{body}"));
        assert_eq!(read(&entry, ENGLISH).field(DESCRIPTION), "Swept it.");
        // Its story was written again since the entry was indexed.
        std::fs::write(
            &path,
            Value::Object(make("You swept twice.\n\nThen you left.")).to_string(),
        )
        .unwrap();
        let named = entry_activities(root.path(), REL, [(0, entry.as_str())]);
        assert_eq!(
            named.get(&0),
            Some(&EntryActivity {
                id: "a1".to_owned(),
                edited: false,
            })
        );
    }

    #[test]
    fn a_title_goes_only_where_the_rest_says_it() {
        let shown = |title: &str, body: &str| {
            let record = row(json!({
                "id": "a1", "activity": "reading", "title": title, "description": title,
                "story": {"body": body},
            }));
            owner_activity(&written(&record, ENGLISH), ENGLISH).text
        };
        assert_eq!(
            shown(
                "Listened to a talk about aquifers.",
                "You listened to a talk about aquifers. It ran long."
            ),
            "You listened to a talk about aquifers. It ran long."
        );
        // Once, though the title and the description are the same.
        assert_eq!(
            shown("Dentist", "You saw the dentist."),
            "### Dentist\n\nYou saw the dentist."
        );
        assert_eq!(shown("Art", "Artists met."), "### Art\n\nArtists met.");
        assert_eq!(shown("Swept the porch.", ""), "### Swept the porch.");
        assert_eq!(
            shown("看了一場演講。", "看了一場演講。後來下雨了。"),
            "看了一場演講。後來下雨了。"
        );
    }

    #[test]
    fn an_entry_from_an_earlier_journal_reads_the_same_way() {
        let content = "### Swept the porch\n- Activity: chores\n- Facet: home\n\
            - Time: 09:15-09:30\n- Level: 0.5\n- Description: Swept the porch\n\
            - Participation: Ada Example\n\nYou swept the porch twice.\nTopics: porch\n\n\
            Saved commitment: {\"owner\":\"Ada Example\"}\n\nSaved decision: \"paint it\"";
        let shown = owner_activity(content, "fr");
        assert_eq!(shown.text, "You swept the porch twice.");
        assert_eq!(shown.start.as_deref(), Some("09:15"));
        assert!(shown.beside.contains(&"Level: 0.5".to_owned()), "{shown:?}");
        assert_eq!(shown.beside.len(), 8, "{shown:?}");
    }

    #[test]
    fn an_entry_names_its_activity_only_when_it_can_be_no_other() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join(REL);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let make = |id: &str, segment: &str, body: &str| {
            json!({"id": id, "activity": "chores", "title": "Swept the porch",
                   "segments": [segment], "story": {"body": body}})
        };
        let save = |rows: &[Value]| {
            let rows = rows.iter().map(Value::to_string).collect::<Vec<_>>();
            std::fs::write(&path, rows.join("\n")).unwrap();
        };
        let first = make("a1", "091500_300", "Twice.");
        let again = make("a2", "101500_300", "Once more.");
        let body = json!({"id": "b1", "source": "body", "activity": "run", "title": "Creek",
            "edits": [{"actor": "owner:fixture", "fields": ["title"]}]});
        let entry = |value: &Value| written(&row(value.clone()), ENGLISH);
        let named = |position: i64, content: &str| {
            entry_activities(root.path(), REL, [(position, content)])
                .remove(&position)
                .map(|activity| activity.id)
        };
        save(&[first.clone(), again.clone(), body.clone()]);
        assert_eq!(named(0, &entry(&first)).as_deref(), Some("a1"));
        assert_eq!(named(1, &entry(&again)).as_deref(), Some("a2"));
        // Moved in the file, and its story written again.
        let since = make("a2", "101500_300", "Once more, with care.");
        save(&[since.clone(), first.clone()]);
        assert_eq!(named(1, &entry(&again)).as_deref(), Some("a2"));
        // Two now say it, or none does.
        save(&[since, make("a3", "101500_300", "Again.")]);
        assert_eq!(named(5, &entry(&again)), None);
        assert_eq!(named(0, &entry(&first)), None);
        save(std::slice::from_ref(&body));
        assert_eq!(named(0, &entry(&body)), None);
        assert_eq!(named(-1, "### Creek"), None);
        std::fs::remove_file(&path).unwrap();
        assert_eq!(named(0, &entry(&first)), None);
    }
}

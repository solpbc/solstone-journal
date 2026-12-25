// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Turns the export's several record shapes into one, and merges the copies it
//! keeps of a single event in more than one file.

use std::collections::{BTreeMap, BTreeSet};
use std::io;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::archive::Export;

/// How a file's records are written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Shape {
    Post,
    CheckIn,
    OtherPage,
    Archived,
    Trash,
    OtherPeople,
    Comment,
    Reaction,
    GroupPost,
    GroupComment,
    GroupJoin,
    Story,
    Reel,
    EventResponses,
    HostedEvent,
    Friend,
    Album,
}

/// Part of a record's identity, so a variant must never be renamed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Surface {
    Post,
    OtherPage,
    Archived,
    Comment,
    GroupPost,
    GroupComment,
    Story,
    Reel,
    Event,
    Reaction,
    Friend,
    GroupJoin,
    /// Pictures that nothing else in the export names.
    Album,
}

impl Surface {
    /// Offered in the review and off unless the owner turns it on.
    pub fn is_small(self) -> bool {
        matches!(self, Self::Reaction | Self::Friend | Self::GroupJoin)
    }
}

/// Where a place is, and how far its position can be trusted.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub latitude: f64,
    pub longitude: f64,
    /// Metres.
    pub accuracy: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Record {
    pub surface: Surface,
    /// Seconds. An event's start; otherwise when the owner did it.
    pub at: i64,
    /// The owner's own words.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub words: String,
    /// The sentence Facebook wrote about it, in the export's language.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub sentence: String,
    /// An event, friend, group, life event or album's name.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub author: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub place: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tagged: Vec<String>,
    /// A date the owner gave a post or life event, apart from when they posted.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub dated: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub until: Option<i64>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hosted: bool,
    /// Pictures and videos this record had. Not part of what it says.
    #[serde(default)]
    pub pictures: usize,
    /// The coordinates of the place a post names. Kept with the journal's
    /// places, not with the post.
    #[serde(skip)]
    pub at_place: Option<Spot>,
    /// Where the export keeps them. Never written to the journal.
    #[serde(skip)]
    pub media: Vec<String>,
    /// Pictures and videos the export gives no file for.
    #[serde(skip)]
    pub unnamed: usize,
}

impl Record {
    /// Where the owner said they were when they posted. A post given another
    /// date, or a life event, says nothing about that moment.
    pub fn check_in(&self) -> Option<Spot> {
        (self.surface == Surface::Post && self.dated.is_empty() && self.name.is_empty())
            .then_some(self.at_place)
            .flatten()
    }

    pub(super) fn new(surface: Surface, at: i64) -> Self {
        Self {
            surface,
            at,
            words: String::new(),
            sentence: String::new(),
            name: String::new(),
            author: String::new(),
            place: String::new(),
            description: String::new(),
            links: Vec::new(),
            tagged: Vec::new(),
            dated: String::new(),
            until: None,
            hosted: false,
            pictures: 0,
            at_place: None,
            media: Vec::new(),
            unnamed: 0,
        }
    }
}

#[derive(Debug, Default)]
pub struct Contents {
    /// Ordered by time, then surface, then as written.
    pub records: Vec<Record>,
    /// Files that could not be read, by their path in the export.
    pub unreadable: Vec<String>,
    /// Records with no usable time.
    pub undated: usize,
    /// Records in a shape this reader does not know.
    pub unrecognized: usize,
    pub other_people: usize,
    pub trash: usize,
    /// Pictures an album lists when not every file that could name them was
    /// read. They may be on a post, so they are left out.
    pub unsure: Vec<String>,
}

/// Facebook writes each byte of UTF-8 text as its own character. Undo that only
/// where the whole string is such bytes; anything else is already right.
fn repair(text: &str) -> String {
    if text.is_ascii() {
        return text.to_owned();
    }
    text.chars()
        .map(|c| u8::try_from(u32::from(c)).ok())
        .collect::<Option<Vec<u8>>>()
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .unwrap_or_else(|| text.to_owned())
}

/// `@[1234:2048:Name]` is how an export writes a mention.
fn mentions(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find("@[") {
        out.push_str(&rest[..at]);
        let tail = &rest[at + 2..];
        let name = tail.find(']').and_then(|end| {
            let mut parts = tail[..end].splitn(3, ':');
            let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
            (parts.next().is_some_and(digits) && parts.next().is_some_and(digits))
                .then(|| parts.next().map(|name| (name, end)))
                .flatten()
        });
        if let Some((name, end)) = name {
            out.push_str(name);
            rest = &tail[end + 1..];
        } else {
            out.push_str("@[");
            rest = tail;
        }
    }
    out.push_str(rest);
    out
}

pub(super) fn text(value: &Value) -> String {
    value
        .as_str()
        .map(|s| mentions(&repair(s)).trim().to_owned())
        .unwrap_or_default()
}

fn list(value: &Value) -> &[Value] {
    value.as_array().map_or(&[], Vec::as_slice)
}

/// Zero, tiny placeholders and the year-zero sentinel are not times.
pub(super) fn usable(at: Option<i64>) -> Option<i64> {
    at.filter(|at| *at >= 86_400 && jiff::Timestamp::from_second(*at).is_ok())
}

/// A file is a list, an object holding one list, or one bare record.
fn rows(value: &Value) -> Vec<&Value> {
    match value {
        Value::Array(rows) => rows.iter().collect(),
        Value::Object(map) => match map.values().next() {
            Some(Value::Array(rows)) if map.len() == 1 => rows.iter().collect(),
            _ if map.is_empty() => Vec::new(),
            _ => vec![value],
        },
        _ => Vec::new(),
    }
}

fn push_new(items: &mut Vec<String>, item: String) {
    if !item.is_empty() && !items.contains(&item) {
        items.push(item);
    }
}

/// A building or a park, not a point.
const VENUE_ACCURACY_M: f64 = 100.0;
/// A town, which is written as one point. Wide enough that nothing standing at
/// that point is named as where the owner was.
const TOWN_ACCURACY_M: f64 = 5_000.0;

/// A place's position, when it is one: an unset place is written as `0,0`.
/// The export doesn't say which places are towns; a street number says one isn't.
fn place_spot(latitude: Option<f64>, longitude: Option<f64>, address: &str) -> Option<Spot> {
    let (latitude, longitude) = (latitude?, longitude?);
    let accuracy = if address.contains(char::is_numeric) {
        VENUE_ACCURACY_M
    } else {
        TOWN_ACCURACY_M
    };
    (latitude.abs() <= 90.0 && longitude.abs() <= 180.0 && (latitude != 0.0 || longitude != 0.0))
        .then_some(Spot {
            latitude,
            longitude,
            accuracy,
        })
}

fn uri(media: &Value) -> String {
    repair(media["uri"].as_str().unwrap_or_default())
        .trim()
        .to_owned()
}

/// Every file named anywhere in a value.
fn uris(value: &Value, out: &mut BTreeSet<String>) {
    match value {
        Value::Array(rows) => rows.iter().for_each(|row| uris(row, out)),
        Value::Object(map) => {
            out.insert(uri(value));
            map.values().for_each(|value| uris(value, out));
        }
        _ => {}
    }
}

fn push_media(record: &mut Record, media: &Value) {
    let uri = uri(media);
    if uri.is_empty() {
        record.unnamed += 1;
    } else {
        push_new(&mut record.media, uri);
    }
}

/// The shape shared by posts, stories and comments.
fn posted(surface: Surface, row: &Value) -> Option<Record> {
    let mut record = Record::new(surface, usable(row["timestamp"].as_i64())?);
    record.sentence = text(&row["title"]);
    for data in list(&row["data"]) {
        if record.words.is_empty() {
            record.words = text(&data["post"]);
        }
        if let Some(at) = usable(data["backdated_timestamp"].as_i64()) {
            record.dated = jiff::Timestamp::from_second(at)
                .map(|t| t.strftime("%Y-%m-%d").to_string())
                .unwrap_or_default();
        }
        let comment = &data["comment"];
        if comment.is_object() {
            record.words = text(&comment["comment"]);
            record.author = text(&comment["author"]);
            record.name = text(&comment["group"]);
        }
    }
    for data in list(&row["attachments"])
        .iter()
        .flat_map(|attachment| list(&attachment["data"]))
    {
        if data["media"].is_object() {
            record.pictures += 1;
            push_media(&mut record, &data["media"]);
        }
        if record.place.is_empty() {
            record.place = text(&data["place"]["name"]);
        }
        let spot = &data["place"]["coordinate"];
        if record.at_place.is_none() {
            record.at_place = place_spot(
                spot["latitude"].as_f64(),
                spot["longitude"].as_f64(),
                &text(&data["place"]["address"]),
            );
        }
        let link = &data["external_context"];
        push_new(&mut record.links, text(&link["url"]));
        let life = &data["life_event"];
        if life.is_object() {
            record.name = text(&life["title"]);
            record.description = text(&life["description"]);
            if record.place.is_empty() {
                record.place = text(&life["place"]["name"]);
            }
            let start = &life["start_date"];
            if let Some(year) = start["year"].as_i64() {
                record.dated = match (start["month"].as_i64(), start["day"].as_i64()) {
                    (Some(month), Some(day)) => format!("{year:04}-{month:02}-{day:02}"),
                    (Some(month), None) => format!("{year:04}-{month:02}"),
                    _ => format!("{year:04}"),
                };
            }
        }
    }
    for tag in list(&row["tags"]) {
        let name = tag
            .as_str()
            .map_or_else(|| text(&tag["name"]), |_| text(tag));
        push_new(&mut record.tagged, name);
    }
    Some(record)
}

/// Every `{label, value}` pair, however deeply it is nested.
fn pairs<'a>(value: &'a Value, out: &mut Vec<(String, &'a Value)>) {
    for row in list(value) {
        if row["label"].is_string() {
            out.push((text(&row["label"]), row));
        }
        pairs(&row["dict"], out);
        pairs(&row["vec"], out);
    }
}

/// A `(latitude, longitude)` value.
fn coordinate_pair(value: &str) -> Option<(f64, f64)> {
    let (latitude, longitude) = value
        .strip_prefix('(')?
        .strip_suffix(')')?
        .split_once(',')?;
    Some((
        latitude.trim().parse().ok()?,
        longitude.trim().parse().ok()?,
    ))
}

/// A place written inside a record: its `(latitude, longitude)` pair, and the
/// strings beside it, which are its name and address whatever language their
/// labels are in. A row's own value is never looked at: it may be the owner's
/// words.
fn nested_place(value: &Value) -> Option<((f64, f64), Vec<String>)> {
    list(value).iter().find_map(|row| {
        let values: Vec<String> = list(&row["dict"])
            .iter()
            .map(|item| text(&item["value"]))
            .filter(|value| !value.is_empty())
            .collect();
        match values.iter().find_map(|value| coordinate_pair(value)) {
            Some(pair) => Some((
                pair,
                values
                    .into_iter()
                    .filter(|value| coordinate_pair(value).is_none())
                    .collect(),
            )),
            None => nested_place(&row["dict"]),
        }
    })
}

/// Labels only an English export uses. `URL`, `Name`, `Message`, `Description`
/// and `Photos` are left out: other languages write them the same way.
const ENGLISH_ONLY: &[&str] = &[
    "Last modified",
    "Location",
    "Coordinates",
    "Address",
    "Reaction",
    "Start time",
    "End time",
    "Publish time",
];

/// Labels follow the export's language. Each field is read by its English label
/// when that is there. When it is not, and nothing shows the export is English,
/// the field is read by where its value sits.
fn labelled(surface: Surface, row: &Value) -> Option<Record> {
    let top = list(&row["label_values"]);
    let mut all = Vec::new();
    pairs(&row["label_values"], &mut all);
    let named = |label: &str| {
        all.iter()
            .find(|(name, item)| name == label && item["value"].is_string())
            .map(|(_, item)| text(&item["value"]))
            .unwrap_or_default()
    };
    let has = |label: &str| all.iter().any(|(name, _)| name == label);
    let english = ENGLISH_ONLY.iter().any(|label| has(label));
    let times: Vec<i64> = all
        .iter()
        .filter_map(|(_, item)| usable(item["timestamp_value"].as_i64()))
        .collect();
    let event = surface == Surface::Event;
    let at = if event {
        times.first().copied()
    } else {
        usable(row["timestamp"].as_i64()).or_else(|| times.first().copied())
    }?;
    let mut record = Record::new(surface, at);
    // A link row carries `href`; the owner's own text may begin with a link too.
    let plain = |item: &Value| {
        let value = text(&item["value"]);
        (!item["href"].is_string() && !value.is_empty()).then_some(value)
    };
    let field = |label: &str, by_position: Option<String>| {
        if has(label) || english {
            named(label)
        } else {
            by_position.unwrap_or_default()
        }
    };
    let mut values = top.iter().filter_map(plain);
    match surface {
        Surface::Reaction => record.name = field("Reaction", values.next()),
        Surface::Event => {
            record.name = field("Name", values.next());
            record.description = field("Description", values.next());
            record.until = times.get(1).copied().filter(|end| *end >= at);
        }
        Surface::Post => {
            // The message comes before the location. One value alone is kept as
            // the place: a place must never read as something the owner wrote.
            let mut values: Vec<String> = top
                .iter()
                .filter(|item| text(&item["label"]) != "Message")
                .filter_map(plain)
                .collect();
            let message = (!has("Message") && values.len() > 1).then(|| values.remove(0));
            record.words = field("Message", message);
            let place = values.into_iter().next();
            let tagged = nested_place(&row["label_values"]);
            record.place = field(
                "Location",
                place.or_else(|| {
                    tagged
                        .as_ref()
                        .and_then(|(_, beside)| beside.last().cloned())
                }),
            );
            if record.place.is_empty() {
                record.place = named("Name");
            }
            record.at_place = tagged.and_then(|((latitude, longitude), mut beside)| {
                beside.retain(|value| *value != record.place);
                place_spot(Some(latitude), Some(longitude), &beside.join(" "))
            });
        }
        // What the owner wrote comes first; the rest is Facebook's detail.
        _ => record.words = field("Message", top.first().and_then(plain)),
    }
    record.pictures = list(&row["media"]).len();
    for media in list(&row["media"]) {
        push_media(&mut record, media);
    }
    for (_, item) in &all {
        record.pictures += list(&item["media"]).len();
        for media in list(&item["media"]) {
            push_media(&mut record, media);
        }
        // A link back to Facebook's own copy says nothing about the record.
        if !event && surface != Surface::Post {
            push_new(&mut record.links, text(&item["href"]));
        }
    }
    Some(record)
}

fn either(surface: Surface, row: &Value) -> Option<Record> {
    if row["label_values"].is_array() {
        labelled(surface, row)
    } else {
        posted(surface, row)
    }
}

fn named(surface: Surface, row: &Value) -> Option<Record> {
    let mut record = Record::new(surface, usable(row["timestamp"].as_i64())?);
    record.sentence = text(&row["title"]);
    record.name = text(&row["name"]);
    if record.name.is_empty() {
        record.name = list(&row["data"])
            .iter()
            .map(|data| text(&data["name"]))
            .find(|name| !name.is_empty())
            .unwrap_or_default();
    }
    Some(record)
}

fn reaction(row: &Value) -> Option<Record> {
    if row["label_values"].is_array() {
        return labelled(Surface::Reaction, row);
    }
    let mut record = Record::new(Surface::Reaction, usable(row["timestamp"].as_i64())?);
    record.sentence = text(&row["title"]);
    for data in list(&row["data"]) {
        record.name = text(&data["reaction"]["reaction"]);
        record.author = text(&data["reaction"]["actor"]);
    }
    Some(record)
}

fn event(row: &Value, hosted: bool) -> Option<Record> {
    let mut record = if row["label_values"].is_array() {
        labelled(Surface::Event, row)?
    } else {
        let mut record = Record::new(Surface::Event, usable(row["start_timestamp"].as_i64())?);
        record.name = text(&row["name"]);
        record.description = text(&row["description"]);
        record.place = text(&row["place"]["name"]);
        record.until = usable(row["end_timestamp"].as_i64()).filter(|end| *end >= record.at);
        record
    };
    record.hosted = hosted;
    Some(record)
}

/// One picture in a list of them. When it was added is the only date most have.
fn listed(album: &Value, row: &Value) -> Option<Record> {
    let mut record = Record::new(Surface::Album, usable(row["creation_timestamp"].as_i64())?);
    record.name = text(&album["name"]);
    record.description = text(&album["description"]);
    record.words = text(&row["description"]);
    record.pictures = 1;
    push_media(&mut record, row);
    Some(record)
}

fn is_record(row: &Value) -> bool {
    row.as_object().is_some_and(|map| {
        ["timestamp", "label_values", "start_timestamp"]
            .iter()
            .any(|key| map.contains_key(*key))
    })
}

fn fill(into: &mut Record, from: Record) {
    for (kept, other) in [
        (&mut into.words, from.words),
        (&mut into.place, from.place),
        (&mut into.description, from.description),
        (&mut into.author, from.author),
    ] {
        if kept.is_empty() {
            *kept = other;
        }
    }
    into.until = into.until.or(from.until);
    into.hosted |= from.hosted;
    into.pictures = into.pictures.max(from.pictures);
    into.at_place = into.at_place.or(from.at_place);
    into.unnamed = into.unnamed.max(from.unnamed);
    for uri in from.media {
        push_new(&mut into.media, uri);
    }
}

/// Read every known file. A file that cannot be read is named, never dropped
/// quietly, and the rest are still read.
pub fn read(export: &mut Export) -> io::Result<Contents> {
    let mut out = Contents::default();
    let mut check_ins = Vec::new();
    let mut reels = Vec::new();
    let mut events: BTreeMap<(i64, String), Record> = BTreeMap::new();
    // Whether or not the row that names a file could be used.
    let mut claimed = BTreeSet::new();
    let has_posts = export.files.iter().any(|file| file.shape == Shape::Post);
    // The same reactions are written to a plain file and to numbered ones.
    let mut reactions: [BTreeMap<i64, Vec<Record>>; 2] = Default::default();

    for file in std::mem::take(&mut export.files) {
        let Ok(value) = export.json(&file) else {
            out.unreadable.push(file.path);
            continue;
        };
        uris(&value, &mut claimed);
        if file.shape == Shape::EventResponses {
            let responses = value
                .get("event_responses_v2")
                .or_else(|| value.get("event_responses"))
                .unwrap_or(&value);
            for row in list(&responses["events_joined"]) {
                match event(row, false) {
                    Some(found) => merge_event(&mut events, found),
                    None => out.undated += 1,
                }
            }
            continue;
        }
        for row in rows(&value) {
            if !is_record(row) {
                out.unrecognized += 1;
                continue;
            }
            let record = match file.shape {
                Shape::Trash => {
                    out.trash += 1;
                    continue;
                }
                Shape::OtherPeople => {
                    out.other_people += 1;
                    continue;
                }
                Shape::Post => either(Surface::Post, row),
                Shape::CheckIn => either(Surface::Post, row),
                Shape::OtherPage => either(Surface::OtherPage, row),
                Shape::Archived => either(Surface::Archived, row),
                Shape::Comment => either(Surface::Comment, row),
                Shape::GroupPost => either(Surface::GroupPost, row),
                Shape::GroupComment => either(Surface::GroupComment, row),
                Shape::Story => either(Surface::Story, row),
                Shape::Reel => either(Surface::Reel, row),
                Shape::Reaction => reaction(row),
                Shape::GroupJoin => named(Surface::GroupJoin, row),
                Shape::Friend => named(Surface::Friend, row),
                Shape::HostedEvent => event(row, true),
                Shape::EventResponses | Shape::Album => None,
            };
            let Some(record) = record else {
                out.undated += 1;
                continue;
            };
            match file.shape {
                Shape::CheckIn | Shape::Archived => check_ins.push(record),
                Shape::Reel => reels.push(record),
                Shape::HostedEvent => merge_event(&mut events, record),
                Shape::Reaction => reactions[usize::from(file.numbered)]
                    .entry(record.at)
                    .or_default()
                    .push(record),
                _ => out.records.push(record),
            }
        }
    }

    // A check-in, an archived post and a reel are usually a post as well.
    for mut copy in check_ins.into_iter().chain(reels) {
        // One value alone was kept as the place. A post at the same second that
        // says it in words settles which it was.
        if copy.words.is_empty()
            && !copy.place.is_empty()
            && out.records.iter().any(|post| {
                post.surface == Surface::Post && post.at == copy.at && post.words == copy.place
            })
        {
            copy.words = std::mem::take(&mut copy.place);
        }
        let twin = out.records.iter_mut().find(|post| {
            post.surface == Surface::Post
                && post.at == copy.at
                && (post.words == copy.words
                    || (!copy.place.is_empty() && post.place == copy.place))
        });
        match twin {
            Some(post) => fill(post, copy),
            None => out.records.push(copy),
        }
    }
    out.records.extend(events.into_values());
    let [plain, mut numbered] = reactions;
    for (at, rows) in plain {
        let twins = numbered.entry(at).or_default();
        if rows.len() > twins.len() {
            *twins = rows;
        }
    }
    out.records.extend(numbered.into_values().flatten());

    // An album lists the pictures on posts too, and those come in with the post.
    let sure = has_posts && out.unreadable.is_empty();
    for file in std::mem::take(&mut export.albums) {
        let Ok(album) = export.json(&file) else {
            out.unreadable.push(file.path);
            continue;
        };
        let Some(rows) = ["photos", "other_photos_v2"]
            .iter()
            .find_map(|key| album[*key].as_array())
        else {
            out.unrecognized += 1;
            continue;
        };
        for row in rows {
            let uri = uri(row);
            if uri.is_empty() {
                out.unrecognized += 1;
                continue;
            }
            if super::pictures::is_video(&uri) || !claimed.insert(uri.clone()) {
                continue;
            }
            match listed(&album, row) {
                _ if !sure => out.unsure.push(uri),
                Some(record) => out.records.push(record),
                None => out.undated += 1,
            }
        }
    }
    out.records
        .sort_by_key(|record| (record.at, record.surface));
    Ok(out)
}

/// Many events share a start time, so the name is part of which event it is.
fn merge_event(events: &mut BTreeMap<(i64, String), Record>, record: Record) {
    match events.entry((record.at, record.name.clone())) {
        std::collections::btree_map::Entry::Occupied(mut held) => fill(held.get_mut(), record),
        std::collections::btree_map::Entry::Vacant(slot) => {
            slot.insert(record);
        }
    }
}

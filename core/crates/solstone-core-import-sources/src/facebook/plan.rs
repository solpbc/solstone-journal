// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Places an export's records in the journal, leaving out what is already there.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::Path;

use jiff::{Timestamp, civil::Date, tz::TimeZone};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};

use super::pictures;
use super::records::{Record, Surface};
use super::{Export, Refusal, invalid, read};
use crate::chats::{Place, Rules, Selection, day, history as chats_held};
use crate::save::SegmentFile;
use crate::shared::{WINDOW_SECONDS, Window, window_by_offset};
use crate::takeout::keep_plan;
use crate::takeout::plan::{ProductPlan, free_segment, live_records};

pub const SOURCE: &str = "facebook";
/// Events join the owner's other calendar entries, under that permission.
const EVENTS: &str = "ics";
pub const SNAPSHOT: &str = "social.json";
pub const PASSAGE: &str = "social_transcript.md";
const EVENT_PASSAGE: &str = "event_transcript.md";
const LOCATION: &str = "location.jsonl";

pub(super) fn copy(key: &str) -> String {
    solstone_core_cli_copy::text(&format!("journal.cli.importer.facebook.{key}"))
}

pub(super) fn detail(key: &str, value: &str) -> String {
    solstone_core_cli_copy::strings(
        &format!("journal.cli.importer.facebook.{key}"),
        [("value", value)],
    )
}

fn hash<T: Serialize>(value: &T) -> io::Result<String> {
    Ok(format!("{:x}", Sha256::digest(serde_json::to_vec(value)?)))
}

/// One imported record, as its receipt remembers it. The receipt outlives the
/// segment, so a segment the owner deleted is not brought back.
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Held {
    /// Lets the shared commit notice two imports of the same moment, so one that
    /// was interrupted finishes before the other is planned.
    identity: String,
    surface: Surface,
    at: i64,
    content: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    media_key: Option<String>,
    day: String,
    segment: String,
}

fn moment(surface: Surface, at: i64) -> io::Result<String> {
    Ok(format!(
        "{}:{at}",
        serde_json::to_value(surface)?.as_str().unwrap_or_default()
    ))
}

/// An archived post or a reel is the same post in another file, and which file
/// holds it can change from one export to the next.
pub(super) fn identity(record: &Record) -> Surface {
    match record.surface {
        Surface::Archived | Surface::Reel => Surface::Post,
        other => other,
    }
}

/// What a record says. A post's media and ids are left out: both can change
/// between exports of the same post.
fn content(record: &Record) -> io::Result<String> {
    if record.surface == Surface::Event {
        return hash(&record.name);
    }
    if record.surface == Surface::Album {
        // The owner can rename an album or change a caption. It is the same picture.
        return hash(&record.media.first().and_then(|uri| uri.rsplit('/').next()));
    }
    hash(&(&record.words, record.name.to_lowercase()))
}

#[derive(Debug, Default)]
pub(super) struct Sorted {
    pub new: Vec<Record>,
    pub already: usize,
    pub edited: usize,
}

/// Compare one export with what earlier imports hold. In each second of each
/// surface: the same words are the same record, a leftover pairs with a held
/// record as an edit of it, and only what remains is new.
///
/// `lands` says whether an album's picture could come in. Only one that did was
/// ever held, so those pair up first.
pub(super) fn sort_new(
    records: Vec<Record>,
    held: &BTreeMap<(Surface, i64), Vec<String>>,
    mut lands: impl FnMut(&Record) -> bool,
) -> io::Result<Sorted> {
    let mut groups: BTreeMap<(Surface, i64), Vec<Record>> = BTreeMap::new();
    for record in records {
        groups
            .entry((identity(&record), record.at))
            .or_default()
            .push(record);
    }
    let mut out = Sorted::default();
    for (key, records) in groups {
        let mut before = held.get(&key).cloned().unwrap_or_default();
        let mut left = Vec::new();
        for record in records {
            let says = content(&record)?;
            if let Some(at) = before.iter().position(|held| *held == says) {
                before.swap_remove(at);
                out.already += 1;
            } else {
                left.push(record);
            }
        }
        // Many events share a start time, so an unmatched one is another event.
        let edits = if key.0 == Surface::Event {
            0
        } else {
            before.len().min(left.len())
        };
        if key.0 == Surface::Album && edits > 0 {
            left.sort_by_cached_key(|record| !lands(record));
        }
        // A reaction's wording follows the export's language, and a picture's file
        // name can change, so they have no edits.
        if key.0.is_small() || key.0 == Surface::Album {
            out.already += edits;
        } else {
            out.edited += edits;
        }
        out.new.extend(left.into_iter().skip(edits));
    }
    out.new.sort_by_key(|record| (record.at, record.surface));
    Ok(out)
}

/// A basename survives changes to the layout and wrapping folder. Remember
/// its digest only, so two posts in one second can be told apart after edits.
fn media_key(record: &Record) -> io::Result<Option<String>> {
    super::instagram::anchor(record)
        .map(|name| hash(&name))
        .transpose()
}

fn instagram_new(records: Vec<Record>, journal: &Path) -> io::Result<Sorted> {
    let mut held: BTreeMap<_, Vec<Held>> = BTreeMap::new();
    for row in live_records(journal, super::instagram::SOURCE)? {
        let row: Held = serde_json::from_value(row)?;
        held.entry((row.surface, row.at)).or_default().push(row);
    }
    let mut sorted = Sorted::default();
    let mut pending = Vec::new();
    for record in records {
        let key = (identity(&record), record.at);
        let before = held.entry(key).or_default();
        let anchor = media_key(&record)?;
        let says = content(&record)?;
        if let Some(i) = before
            .iter()
            .position(|row| row.media_key == anchor && row.content == says)
        {
            before.swap_remove(i);
            sorted.already += 1;
        } else {
            pending.push((key, record, anchor, says));
        }
    }
    let mut rest = Vec::new();
    for (key, record, anchor, says) in pending {
        let before = held.entry(key).or_default();
        if let Some(i) = before
            .iter()
            .position(|row| anchor.is_some() && row.media_key == anchor)
        {
            before.swap_remove(i);
            sorted.edited += 1;
        } else {
            rest.push((key, record, anchor, says));
        }
    }
    // An unanchored edit must not consume a receipt that a later row
    // matches by caption. Finish all such matches before pairing edits.
    let mut unmatched = Vec::new();
    for (key, record, anchor, says) in rest {
        let before = held.entry(key).or_default();
        if let Some(i) = before.iter().position(|row| {
            (anchor.is_none() || row.media_key.is_none())
                && row.content == says
                && !record.words.is_empty()
        }) {
            before.swap_remove(i);
            sorted.already += 1;
        } else {
            unmatched.push((key, record, anchor));
        }
    }
    // A layout change can add or remove the file name. Prefer matching
    // two unnamed entries, then use Facebook's same-second edit rule
    // where only one side has a name. Never pair different known names.
    unmatched.sort_by_key(|(_, _, anchor)| anchor.is_some());
    for (key, record, anchor) in unmatched {
        let before = held.entry(key).or_default();
        if let Some(i) = before
            .iter()
            .position(|row| row.media_key.is_none())
            .or_else(|| (anchor.is_none() && !before.is_empty()).then_some(0))
        {
            before.swap_remove(i);
            sorted.edited += 1;
        } else {
            sorted.new.push(record);
        }
    }
    sorted.new.sort_by_key(|r| (r.at, r.surface));
    Ok(sorted)
}

fn history(journal: &Path) -> io::Result<BTreeMap<(Surface, i64), Vec<String>>> {
    let mut held: BTreeMap<_, Vec<String>> = BTreeMap::new();
    for source in [SOURCE, EVENTS] {
        for row in live_records(journal, source)? {
            let row: Held = serde_json::from_value(row)?;
            held.entry((row.surface, row.at))
                .or_default()
                .push(row.content);
        }
    }
    Ok(held)
}

fn label(rules: &Rules, surface: Surface) -> String {
    rules.copy(match surface {
        Surface::Post => "post",
        Surface::OtherPage => "otherpage",
        Surface::Archived => "archived",
        Surface::Comment => "comment",
        Surface::GroupPost => "grouppost",
        Surface::GroupComment => "groupcomment",
        Surface::Story => "story",
        Surface::Reel => "reel",
        Surface::Event => "event",
        Surface::Reaction => "reaction",
        Surface::Friend => "friend",
        Surface::GroupJoin => "groupjoin",
        Surface::Album => "album",
    })
}

fn local(at: i64, zone: &TimeZone) -> io::Result<jiff::ZonedDateTime> {
    Ok(Timestamp::from_second(at)
        .map_err(invalid)?
        .to_zoned_datetime(zone.clone()))
}

/// The places these posts name, as the journal keeps any other sighting.
fn check_ins(records: &[Record]) -> io::Result<Option<String>> {
    let mut lines = Vec::new();
    for record in records {
        let Some(spot) = record.check_in() else {
            continue;
        };
        let at = Timestamp::from_second(record.at).map_err(invalid)?;
        lines.push(json!({
            "schema": "solstone.location.sighting/1",
            "t": solstone_core_time::utc_rfc3339(at),
            "lat": spot.latitude,
            "lon": spot.longitude,
            "h_acc": spot.accuracy,
        }));
    }
    if lines.is_empty() {
        return Ok(None);
    }
    lines.insert(
        0,
        json!({
            "schema": "solstone.location.segment/1",
            "kind": "location",
            "source": SOURCE,
            "platform": "check_in",
            "accuracy": "full",
            "fix_count": 0,
            "gap": false,
        }),
    );
    Ok(Some(lines.iter().map(|line| format!("{line}\n")).collect()))
}

/// What a reader sees for one record. Nothing here names a speaker: these are
/// written words, and only the export says who wrote them.
fn passage(rules: &Rules, record: &Record, zone: &TimeZone, brought: usize) -> io::Result<String> {
    let at = local(record.at, zone)?;
    let mut lines = Vec::new();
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
        lines.push(copy(if record.hosted { "hosted" } else { "going" }));
    } else {
        lines.push(format!(
            "**{} · {}**",
            at.strftime("%H:%M"),
            label(rules, record.surface)
        ));
        if !record.sentence.is_empty() {
            lines.push(record.sentence.clone());
        }
        if !record.name.is_empty() {
            lines.push(match record.surface {
                Surface::GroupComment => detail("group", &record.name),
                Surface::Album => detail("inalbum", &record.name),
                _ => record.name.clone(),
            });
        }
    }
    let mut texts = [&record.words, &record.description];
    if record.surface == Surface::Album {
        // What the owner said of the album comes before what they said of each picture.
        texts.reverse();
    }
    for text in texts {
        if !text.is_empty() {
            lines.push(text.clone());
        }
    }
    if !record.place.is_empty() {
        lines.push(detail("place", &record.place));
    }
    if !record.tagged.is_empty() {
        lines.push(detail("with", &record.tagged.join(", ")));
    }
    if !record.dated.is_empty() {
        lines.push(detail("dated", &record.dated));
    }
    lines.extend(record.links.iter().cloned());
    // A file named twice is one picture.
    let left = (record.media.len() + record.unnamed).saturating_sub(brought);
    if left > 0 {
        lines.push(detail("pictures", &left.to_string()));
    }
    Ok(lines.join("\n\n"))
}

/// One segment's entries. The pictures of one album are one entry, except that a
/// picture with a caption is its own, so the words stay with it.
fn together(records: Vec<Record>) -> Vec<Record> {
    let plain = |record: &Record| record.surface == Surface::Album && record.words.is_empty();
    let mut out: Vec<Record> = Vec::new();
    for record in records {
        let album = out.iter_mut().find(|held| {
            plain(held)
                && plain(&record)
                && (&held.name, &held.description) == (&record.name, &record.description)
        });
        match album {
            Some(album) => {
                album.pictures += record.pictures;
                album.media.extend(record.media);
            }
            None => out.push(record),
        }
    }
    out
}

fn timed(records: Vec<Record>) -> io::Result<Vec<(Timestamp, Record)>> {
    records
        .into_iter()
        .map(|record| Ok((Timestamp::from_second(record.at).map_err(invalid)?, record)))
        .collect()
}

/// A text's first line, cut to fit a title.
fn short(text: &str) -> String {
    text.lines()
        .next()
        .unwrap_or_default()
        .chars()
        .take(80)
        .collect()
}

fn item(
    rules: &Rules,
    record: &Record,
    text: &str,
    day: &str,
    segment: &str,
    stream: &str,
    position: Option<usize>,
) -> io::Result<serde_json::Value> {
    let title = [&record.name, &record.words, &record.sentence]
        .into_iter()
        .find(|text| !text.is_empty())
        .map_or_else(|| label(rules, record.surface), |text| short(text));
    let id = match position {
        Some(index) => hash(&(record, segment, index))?,
        None => hash(&(record, segment))?,
    };
    Ok(json!({
        "id": id,
        "title": title,
        "type": record.surface,
        "date": day,
        "preview": record.words.chars().take(200).collect::<String>(),
        "segments": [{"day": day, "key": segment, "stream": stream}],
        "source_us": record.at.saturating_mul(1_000_000),
        "social_text": text,
    }))
}

pub(super) fn chosen_day(selection: &Selection, key: &str) -> io::Result<Option<Date>> {
    match selection.get(key).map(String::as_str) {
        None | Some("") => Ok(None),
        Some(day) => day.parse().map(Some).map_err(invalid),
    }
}

fn yes_no(
    plan: &mut ProductPlan,
    selection: &Selection,
    key: &str,
    label: String,
) -> io::Result<bool> {
    let chosen = match selection.get(key).map(String::as_str) {
        Some("yes") => true,
        None | Some("no") => false,
        Some(_) => return Err(invalid("unknown import choice")),
    };
    plan.choices.push(json!({"key": key, "label": label,
        "options": [{"value": "no", "label": keep_plan::copy("no")},
                    {"value": "yes", "label": keep_plan::copy("yes")}],
        "selected": if chosen { "yes" } else { "no" }}));
    Ok(chosen)
}

/// Whether to bring in the pictures on posts, and those in chats. The first is on
/// and the second off until the owner says otherwise.
fn picture_choice(
    rules: &Rules,
    plan: &mut ProductPlan,
    selection: &Selection,
    on_posts: bool,
    in_chats: bool,
) -> io::Result<(bool, bool)> {
    let (posts, chats) = match selection.get("pictures").map(String::as_str) {
        None | Some("posts") => (on_posts, false),
        Some("none") => (false, false),
        Some("chats") => (on_posts, in_chats),
        Some(_) => return Err(invalid("unknown import choice")),
    };
    if !on_posts && !in_chats {
        return Ok((false, false));
    }
    let mut options = vec![("none", "picturesnone")];
    if on_posts {
        options.push((
            "posts",
            if in_chats {
                "picturesonposts"
            } else {
                "picturesposts"
            },
        ));
    }
    if in_chats {
        options.push(("chats", "picturesinchats"));
    }
    let label = if in_chats {
        "picturechoicechats"
    } else {
        "picturechoice"
    };
    let options: Vec<_> = options
        .into_iter()
        .map(|(value, label)| json!({"value": value, "label": rules.copy(label)}))
        .collect();
    let selected = match (posts, chats) {
        (_, true) => "chats",
        (true, _) => "posts",
        _ => "none",
    };
    plan.choices
        .push(json!({"key": "pictures", "label": rules.copy(label),
            "options": options, "selected": selected}));
    Ok((posts, chats))
}

/// What the owner posted, the events they joined, and the chats they wrote in.
/// Without `offer_encrypted`, the chats in a separate encrypted download are only
/// counted.
pub fn plan(
    media: &Path,
    journal: &Path,
    selection: &Selection,
    zone: &TimeZone,
    today: Date,
    import_id: &str,
    offer_encrypted: bool,
) -> io::Result<Vec<ProductPlan>> {
    plan_export(
        media,
        journal,
        selection,
        zone,
        today,
        import_id,
        Download::Facebook { offer_encrypted },
    )
}

pub(super) enum Download {
    Facebook { offer_encrypted: bool },
    Instagram,
}

/// Facebook optionally includes a separate encrypted download. Instagram
/// has only chats in the main export.
pub(super) fn plan_export(
    media: &Path,
    journal: &Path,
    selection: &Selection,
    zone: &TimeZone,
    today: Date,
    import_id: &str,
    download: Download,
) -> io::Result<Vec<ProductPlan>> {
    let instagram = matches!(download, Download::Instagram);
    let encrypted = matches!(
        download,
        Download::Facebook {
            offer_encrypted: true
        }
    );
    let (source, rules) = if instagram {
        (super::instagram::SOURCE, &super::instagram::CHATS)
    } else {
        (SOURCE, &super::chat_plan::MESSENGER_CHATS)
    };
    let mut export =
        Export::open_as(media, instagram)?.ok_or_else(|| invalid(rules.copy("nothing")))?;
    if let Some(refusal) = export.refusal() {
        return Err(invalid(rules.copy(match refusal {
            Refusal::Html => "html",
            Refusal::MediaOnly => "mediaonly",
            Refusal::Nothing => "nothing",
            Refusal::SeveralExports => "several",
        })));
    }
    let mut posts = ProductPlan::new(source);
    let (found, profile) = if instagram {
        super::instagram::read(&mut export, &mut posts)?
    } else {
        (read(&mut export)?, None)
    };
    let mut events = ProductPlan::new(EVENTS);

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

    let (mut undated, mut upcoming, mut small_found) = (found.undated, 0, 0);
    let mut span: Option<(Date, Date)> = None;
    let mut spans = |day: Date| {
        span = Some(span.map_or((day, day), |(a, b)| (a.min(day), b.max(day))));
    };
    let latest = today
        .tomorrow()
        .and_then(|day| zone.to_timestamp(day.at(0, 0, 0, 0)))
        .map_err(invalid)?
        .as_millisecond()
        - 1;
    let chats = super::messages::read(&mut export, latest, encrypted);
    if chats.omitted > 0 {
        posts
            .lines
            .push(rules.detail("omitted", &chats.omitted.to_string()));
    }
    for chat in &chats.chats {
        for message in chat
            .messages
            .first()
            .into_iter()
            .chain(chat.messages.last())
        {
            spans(day(message.at, zone)?);
        }
    }
    let mut wanted = Vec::new();
    let pictured = found
        .records
        .iter()
        .any(|record| pictures::named(&record.media) > 0);
    let small = if found.records.iter().any(|r| r.surface.is_small()) {
        yes_no(&mut posts, selection, "small", rules.copy("small"))?
    } else {
        false
    };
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
        spans(day);
        if from.is_some_and(|from| day < from) || through.is_some_and(|through| day > through) {
            continue;
        }
        wanted.push(record);
    }
    // Offered whenever a record names a picture, so the choice does not come and
    // go with the dates.
    let in_chats = chats
        .chats
        .iter()
        .flat_map(|chat| chat.messages.iter().chain(&chat.pictured))
        .any(|message| !message.media.is_empty());
    let (chosen, chat_pictures) = picture_choice(rules, &mut posts, selection, pictured, in_chats)?;
    let on_posts = |records: &[Record]| -> usize {
        records
            .iter()
            .filter(|record| record.surface != Surface::Album)
            .map(|record| pictures::named(&record.media))
            .sum()
    };
    let in_range = on_posts(&wanted);
    // Every one of these files is on a line of its own below, not among the
    // media that was not brought in.
    let mut told: BTreeSet<_> = found
        .unsure
        .iter()
        .filter_map(|uri| export.member(uri).map(|member| member.index))
        .collect();
    if chosen {
        for uri in wanted.iter().flat_map(|record| &record.media) {
            if pictures::named(std::slice::from_ref(uri)) == 1 {
                told.extend(export.member(uri).map(|member| member.index));
            }
        }
    }
    let sorted = if instagram {
        instagram_new(wanted, journal)?
    } else {
        sort_new(wanted, &history(journal)?, |record| {
            !pictures::usable(&mut export, &record.media).0.is_empty()
        })?
    };
    let in_new = on_posts(&sorted.new);
    let owner = if instagram {
        profile
    } else {
        export.owner_name()
    };
    let mut counts = pictures::Counts::default();
    let mut from_albums = 0;

    let mut reserved = BTreeSet::new();
    let (joined, written): (Vec<_>, Vec<_>) = sorted
        .new
        .into_iter()
        .partition(|record| record.surface == Surface::Event);
    let (listed, written): (Vec<_>, Vec<_>) = written
        .into_iter()
        .partition(|record| record.surface == Surface::Album);
    // A picture is all an album adds. One that can't come in leaves nothing, so
    // a later import can still bring it.
    let mut albums = Vec::new();
    for record in listed.into_iter().filter(|_| chosen) {
        let (usable, left) = pictures::usable(&mut export, &record.media);
        counts.add(left);
        if !usable.is_empty() {
            albums.push(record);
        }
    }
    let mut windows = window_by_offset(timed(written)?, zone);
    // Albums have segments of their own, as many as they need, so they never take
    // a post's places.
    for window in window_by_offset(timed(albums)?, zone) {
        let mut items = window.items.into_iter().peekable();
        while let Some(start) = items.peek().map(|(at, _)| *at) {
            windows.push(Window {
                day: window.day.clone(),
                segment_key: start
                    .to_zoned_datetime(zone.clone())
                    .strftime("%H%M%S")
                    .to_string(),
                start,
                items: items.by_ref().take(pictures::MAX_PER_SEGMENT).collect(),
            });
        }
    }
    let mut receipts = Vec::new();
    let stream = format!("import.{source}");
    for window in windows {
        let clock = window.segment_key.split('_').next().unwrap_or_default();
        let segment = free_segment(
            journal,
            &stream,
            &window.day,
            clock,
            WINDOW_SECONDS..i64::from(i32::MAX),
            &mut reserved,
        )?;
        let items: Vec<_> = window.items.into_iter().map(|(_, record)| record).collect();
        for record in &items {
            receipts.push(Held {
                identity: moment(identity(record), record.at)?,
                surface: identity(record),
                at: record.at,
                content: content(record)?,
                media_key: if instagram { media_key(record)? } else { None },
                day: window.day.clone(),
                segment: segment.clone(),
            });
        }
        let mut texts = Vec::new();
        let mut records = Vec::new();
        let mut taken = 0;
        for (post, record) in together(items).into_iter().enumerate() {
            let mut brought = 0;
            if chosen && !record.media.is_empty() {
                let at = local(record.at, zone)?
                    .strftime("%Y-%m-%d %H:%M")
                    .to_string();
                let mut name: Vec<_> = owner.iter().cloned().collect();
                name.push(label(rules, record.surface));
                if record.surface == Surface::Album {
                    // Thinking reads each picture apart from its entry.
                    if !record.name.is_empty() {
                        name.push(detail("inalbum", &short(&record.name)));
                    }
                    if !record.words.is_empty() {
                        name.push(short(&record.words));
                    }
                }
                name.push(at);
                let name = name.join(" · ");
                let slot = pictures::Slot {
                    import_id,
                    stream: &stream,
                    day: &window.day,
                    segment: &segment,
                    post,
                    name: &name,
                    sender: owner.as_deref().unwrap_or_default(),
                    taken,
                };
                let (added, found) = pictures::choose(&mut export, &record.media, &slot);
                brought = added.len();
                taken += brought;
                if record.surface == Surface::Album {
                    from_albums += brought;
                }
                counts.add(found);
                posts.pictures.extend(added);
            }
            let text = passage(rules, &record, zone, brought)?;
            posts.items.push(item(
                rules,
                &record,
                &text,
                &window.day,
                &segment,
                &stream,
                instagram.then_some(post),
            )?);
            texts.push(text);
            records.push(record);
        }
        let units = records.len() as u64;
        if let Some(contents) = check_ins(&records)? {
            posts.files.push(SegmentFile {
                day: window.day.clone(),
                segment: segment.clone(),
                name: LOCATION.to_owned(),
                contents,
                units: 0,
                calendar: false,
                display_receipt: None,
            });
        }
        let snapshot = json!({"schema": "solstone.social.records.v1", "source": source,
            "records": records});
        for (name, contents, units) in [
            (PASSAGE, texts.join("\n\n---\n\n"), units),
            (SNAPSHOT, serde_json::to_string(&snapshot)?, 0),
        ] {
            posts.files.push(SegmentFile {
                day: window.day.clone(),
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
        let segment = free_segment(
            journal,
            &events.stream,
            &day,
            &at.strftime("%H%M%S").to_string(),
            (1..WINDOW_SECONDS).rev(),
            &mut reserved,
        )?;
        let text = passage(rules, &record, zone, 0)?;
        events.items.push(item(
            rules,
            &record,
            &text,
            &day,
            &segment,
            "import.ics",
            None,
        )?);
        receipts.push(Held {
            identity: moment(Surface::Event, record.at)?,
            surface: Surface::Event,
            at: record.at,
            content: content(&record)?,
            media_key: None,
            day: day.clone(),
            segment: segment.clone(),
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
    posts.entries = posts.items.len();
    events.entries = events.items.len();
    posts.skipped = sorted.already + sorted.edited;
    // Each picture is described once.
    posts.thoughts += counts.added;

    // The chats have their own lines, which go after these.
    let place = Place {
        journal,
        selection,
        zone,
        today,
        from,
        through,
        import_id,
    };
    if chats.held > 0 {
        posts.lines.push(detail("chats", &chats.held.to_string()));
    }
    let chats = super::chat_plan::plan(
        rules,
        chats,
        owner,
        chats_held(rules, journal)?,
        &place,
        &mut posts,
        chat_pictures.then_some(&mut export),
    )?;
    let chat_lines = std::mem::take(&mut posts.lines);
    told.extend(&chats.told);
    let in_chats = chats.pictures;

    let held_pictures = if chosen { in_range - in_new } else { 0 };
    let mut missing = counts;
    missing.add(in_chats.found);
    if !instagram {
        posts.elsewhere = missing.elsewhere;
    }
    if let Some((first, last)) = span {
        posts
            .lines
            .push(detail("span", &format!("{first} – {last}")));
    }
    for (key, count) in [
        ("already", sorted.already),
        ("edited", sorted.edited),
        ("smallfound", small_found),
        ("upcoming", upcoming),
        ("undated", undated),
        ("unrecognized", found.unrecognized),
        ("trash", found.trash),
        ("otherpeople", found.other_people),
        ("picturesadded", counts.added - from_albums),
        ("albumpicturesadded", from_albums),
        ("albumpicturesleft", found.unsure.len()),
        ("picturesheld", held_pictures),
        ("picturesover", counts.over),
        ("chatpicturesadded", in_chats.found.added),
        ("chatpicturesheld", in_chats.already),
        ("chatpicturesover", in_chats.found.over),
        ("chatpicturesleft", in_chats.left),
        ("picturesmissing", missing.missing + missing.elsewhere),
        (
            "picturesunusable",
            counts.unusable + in_chats.found.unusable,
        ),
        ("media", export.media.difference(&told).count()),
    ] {
        if count > 0 {
            posts.lines.push(rules.detail(key, &count.to_string()));
        }
    }
    if !instagram && missing.elsewhere > 0 {
        // Another ZIP can only be added while the import waits.
        let line = detail("pictureselsewhere", &missing.elsewhere.to_string());
        posts.asides.push(line);
    }
    posts.lines.extend(chat_lines);
    if !found.unreadable.is_empty() {
        posts
            .lines
            .push(detail("unreadable", &keep_plan::sample(&found.unreadable)));
    }
    if !found.unreadable.is_empty() || !chats.whole {
        posts.ready &= yes_no(&mut posts, selection, "partial", copy("partial"))?;
    }
    let mut plans = vec![posts];
    if !instagram {
        plans.push(events);
    }
    plans.extend(chats.plans);
    Ok(plans)
}

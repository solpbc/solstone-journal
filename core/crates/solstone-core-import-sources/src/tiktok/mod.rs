// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Offline plans for a TikTok JSON download. Not registered for detection or dispatch.

mod read;
#[cfg(test)]
mod tests;

use jiff::{Timestamp, civil::Date, tz::TimeZone};
use serde::{Deserialize, Serialize};
use serde_json::json;
use solstone_core_format::content::segment_items::TIKTOK_CHAT_PREFIX;
use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::Path;

use crate::chats::{self, Days, Place, Reach, Rules, Selection, says};
use crate::save::SegmentFile;
use crate::shared::{WINDOW_SECONDS, window_by_offset};
use crate::takeout::{
    keep_plan,
    plan::{ProductPlan, free_segment, live_records},
};

const SOURCE: &str = "tiktok";
const CHATS: Rules = Rules {
    product: "tiktok_messages",
    prefix: TIKTOK_CHAT_PREFIX,
    judge: chats::by_ids,
    ids: true,
    own: Some((
        SOURCE,
        &[
            "reach",
            "newchats",
            "chats",
            "watch",
            "likes",
            "favorites",
            "activity",
            "sections",
            "fields",
            "unreadable",
            "outside",
            "files",
        ],
    )),
};

fn invalid(message: impl std::fmt::Display) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.to_string())
}
fn copy(key: &str) -> String {
    solstone_core_cli_copy::text(&format!("journal.cli.importer.tiktok.{key}"))
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
enum Kind {
    Post,
    Comment,
    Watch,
    Like,
    Favorite,
}

#[derive(Serialize)]
struct Activity {
    at: Timestamp,
    kind: Kind,
    words: String,
    link: String,
}

#[derive(Serialize, Deserialize)]
struct Held {
    identity: String,
    content: String,
}

impl Activity {
    fn label(&self) -> &'static str {
        match self.kind {
            Kind::Post => "post",
            Kind::Comment => "comment",
            Kind::Watch => "watched",
            Kind::Like => "liked",
            Kind::Favorite => "saved",
        }
    }
    fn mark(&self) -> Held {
        // A comment may gain a link on a later download. Two videos at the
        // same instant, on the other hand, need their links to tell them apart.
        let target = if self.kind == Kind::Comment {
            ""
        } else {
            &self.link
        };
        Held {
            identity: says(&[self.label(), &self.at.as_millisecond().to_string(), target]).into(),
            content: says(&[&self.words]).into(),
        }
    }
}

fn selected(
    plan: &mut ProductPlan,
    choices: &Selection,
    key: &str,
    count: usize,
) -> io::Result<bool> {
    if count == 0 {
        return Ok(false);
    }
    let value = choices.get(key).map_or("no", String::as_str);
    if !matches!(value, "yes" | "no") {
        return Err(invalid("unknown import choice"));
    }
    plan.choices.push(json!({"key":key,"label":CHATS.detail(key,&count.to_string()),
        "options":[{"value":"no","label":keep_plan::copy("no")},{"value":"yes","label":keep_plan::copy("yes")}],
        "selected":value}));
    Ok(value == "yes")
}

fn activities(rows: Vec<Activity>, at: &Place<'_>, lead: &mut ProductPlan) -> io::Result<()> {
    let mut omit = Vec::new();
    for (kind, key) in [
        (Kind::Watch, "watch"),
        (Kind::Like, "likes"),
        (Kind::Favorite, "favorites"),
    ] {
        let count = rows.iter().filter(|row| row.kind == kind).count();
        if !selected(lead, at.selection, key, count)? {
            omit.push(kind);
        }
    }
    let mut before: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for row in live_records(at.journal, SOURCE)? {
        let Held { identity, content } = serde_json::from_value(row)?;
        before.entry(identity).or_default().push(content);
    }
    // Match exact copies first, then pair unmatched versions within the same
    // instant. An earlier wording never gets replaced.
    let mut left = Vec::new();
    let (mut already, mut edited) = (0, 0);
    for row in rows {
        if omit.contains(&row.kind) {
            continue;
        }
        let mark = row.mark();
        if let Some(old) = before.get_mut(&mark.identity)
            && let Some(i) = old.iter().position(|s| s == &mark.content)
        {
            old.swap_remove(i);
            already += 1;
        } else {
            left.push((row, mark));
        }
    }
    let mut timed = Vec::new();
    for (row, mark) in left {
        if before.get_mut(&mark.identity).and_then(Vec::pop).is_some() {
            edited += 1;
        } else {
            timed.push((row.at, (row, mark)));
        }
    }
    lead.skipped = already + edited;
    lead.entries = timed.len();
    let mut reserved = BTreeSet::new();
    let mut receipts = Vec::new();
    for window in window_by_offset(timed, at.zone) {
        let clock = &window.segment_key[..6];
        let day = window.day;
        let segment = free_segment(
            at.journal,
            &lead.stream,
            &day,
            clock,
            WINDOW_SECONDS..i64::from(i32::MAX),
            &mut reserved,
        )?;
        let mut passages = Vec::new();
        let mut records = Vec::new();
        for (time, (row, mark)) in window.items {
            let local = time.to_zoned_datetime(at.zone.clone());
            let label = copy(row.label());
            let header = format!("**{} · {label}**", local.strftime("%H:%M:%S"));
            let text = [header.as_str(), &row.words, &row.link]
                .into_iter()
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join("\n\n");
            let title = if row.words.is_empty() {
                label
            } else {
                row.words.chars().take(80).collect()
            };
            lead.items.push(json!({"id":format!("{}-{segment}-{}",mark.identity,records.len()),
                "title":title,"type":row.kind,"date":day,"preview":row.words.chars().take(200).collect::<String>(),
                "segments":[{"day":day,"key":segment,"stream":lead.stream}],"source_us":time.as_microsecond(),"social_text":text}));
            passages.push(text);
            records.push(row);
            receipts.push(mark);
        }
        let snapshot =
            json!({"schema":"solstone.social.records.v1","source":SOURCE,"records":records});
        for (name, contents, units) in [
            (
                "social_transcript.md",
                passages.join("\n\n---\n\n"),
                records.len() as u64,
            ),
            ("social.json", serde_json::to_string(&snapshot)?, 0),
        ] {
            lead.files.push(SegmentFile {
                day: day.clone(),
                segment: segment.clone(),
                name: name.to_string(),
                contents,
                units,
                calendar: false,
                display_receipt: None,
            });
        }
    }
    lead.records = serde_json::to_value(receipts)?;
    for (key, count) in [
        ("activity", lead.entries),
        ("already", already),
        ("edited", edited),
    ] {
        if count > 0 {
            lead.lines.push(CHATS.detail(key, &count.to_string()));
        }
    }
    Ok(())
}

fn conversations(
    mut chats: Vec<chats::Chat>,
    profile: Option<String>,
    at: &Place<'_>,
    lead: &mut ProductPlan,
) -> io::Result<Vec<ProductPlan>> {
    if chats.is_empty() {
        return Ok(vec![]);
    }
    let reach = chats::reach(&CHATS, lead, at.selection, at.today)?;
    if matches!(reach, Reach::Nothing) {
        lead.lines
            .push(CHATS.detail("chats", &chats.len().to_string()));
        return Ok(vec![]);
    }
    let owner = chats::owner(&CHATS, lead, at.selection, &chats, profile)?;
    let (Some(owner), Reach::From(from)) = (owner, reach) else {
        lead.ready = false;
        return Ok(vec![]);
    };
    let mut mine = Vec::new();
    let mut unwritten = 0;
    let mut unsupported = 0;
    for chat in &mut chats {
        if !chat.senders.contains(&owner) {
            unwritten += 1;
            continue;
        }
        if chat.senders.len() > 2 {
            unsupported += chat.messages.len();
            continue;
        }
        // The export has a thread heading but no permanent account or chat id.
        // As with other reusable identifiers, an overlap without agreement
        // leaves the decision to the owner.
        let id = String::from(says(&[&owner, &chat.entry.to_lowercase()]));
        chat.ids.insert(id);
        mine.push(&*chat);
    }
    for (key, count) in [("notyours", unwritten), ("unreadable", unsupported)] {
        if count > 0 {
            lead.lines.push(CHATS.detail(key, &count.to_string()));
        }
    }
    let rows = chats::history(&CHATS, at.journal)?;
    let days = Days {
        from,
        through: None,
    };
    let (plans, _) = chats::write_chats(&CHATS, &owner, vec![mine], rows, days, at, lead)?;
    Ok(plans)
}

pub fn plan(
    media: &Path,
    journal: &Path,
    selection: &Selection,
    zone: &TimeZone,
    today: Date,
    import_id: &str,
) -> io::Result<Vec<ProductPlan>> {
    let latest = today
        .tomorrow()
        .and_then(|d| zone.to_timestamp(d.at(0, 0, 0, 0)))
        .and_then(|t| t.checked_sub(std::time::Duration::from_nanos(1)))
        .map_err(invalid)?;
    let found = read::read(media, latest)?;
    let at = Place {
        journal,
        selection,
        zone,
        today,
        from: None,
        through: None,
        import_id,
    };
    let mut lead = ProductPlan::new(SOURCE);
    if found.assumed_utc {
        lead.lines.push(copy("zone"));
    }
    for (key, count) in [
        ("sections", found.sections),
        ("fields", found.fields),
        ("unreadable", found.unreadable),
        ("outside", found.future),
        ("files", found.files),
    ] {
        if count > 0 {
            lead.lines.push(CHATS.detail(key, &count.to_string()));
        }
    }
    activities(found.activity, &at, &mut lead)?;
    let messages = conversations(found.chats, found.profile, &at, &mut lead)?;
    let mut plans = vec![lead];
    plans.extend(messages);
    Ok(plans)
}

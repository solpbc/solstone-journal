// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Telegram Desktop JSON, either one chat or the account export.
//! Direct internal dispatch only, separate from single transcript detection.

mod archive;
mod read;

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::Path;

use jiff::{civil::Date, tz::TimeZone};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use solstone_core_format::content::segment_items::TELEGRAM_PREFIX;

use crate::chats::{
    Message, Place, Reach, Rules, Selection, by_words, place_messages, reach, says,
};
use crate::facebook::pictures;
use crate::shared::window_by_offset;
use crate::takeout::{
    keep_plan,
    plan::{ProductPlan, live_records},
};
use read::{Export, user};

const SOURCE: &str = "telegram";
const RULES: Rules = Rules {
    product: SOURCE,
    prefix: TELEGRAM_PREFIX,
    judge: by_words,
    ids: true,
    own: Some((
        SOURCE,
        &[
            "reach",
            "limits",
            "oneside",
            "missingowner",
            "unwritten",
            "unread",
            "extra",
            "other",
            "actions",
            "media",
            "reactions",
            "local",
            "outside",
            "pictures",
            "omitted",
            "loose",
            "edits",
            "format",
        ],
    )),
};

fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}
fn format_error() -> io::Error {
    invalid(RULES.copy("format"))
}

#[derive(Default)]
struct Counts {
    oneside: usize,
    unwritten: usize,
    unread: usize,
    extra: usize,
    other: usize,
    actions: usize,
    media: usize,
    reactions: usize,
    local: usize,
    outside: usize,
    undated: usize,
    wordless: usize,
    already: usize,
    omitted: usize,
    pictures: pictures::Counts,
}
impl Counts {
    fn review(&self, lead: &mut ProductPlan) {
        for (key, count) in [
            ("oneside", self.oneside),
            ("unwritten", self.unwritten),
            ("unread", self.unread),
            ("extra", self.extra),
            ("other", self.other),
            ("actions", self.actions),
            ("media", self.media),
            ("reactions", self.reactions),
            ("local", self.local),
            ("outside", self.outside),
            ("messagesundated", self.undated),
            ("wordless", self.wordless),
            ("messagesalready", self.already),
            ("omitted", self.omitted),
            ("chatpicturesadded", self.pictures.added),
            ("chatpicturesover", self.pictures.over),
            ("picturesmissing", self.pictures.missing),
            ("picturesunusable", self.pictures.unusable),
        ] {
            if count > 0 {
                lead.lines.push(RULES.detail(key, &count.to_string()));
            }
        }
        lead.skipped = self.already;
    }
}

fn hash(parts: &[&str]) -> String {
    String::from(says(parts))
}

fn owner(
    input: &Export<'_>,
    lead: &mut ProductPlan,
    choices: &Selection,
) -> io::Result<Option<u64>> {
    if let Some(id) = input.owner {
        return Ok(Some(id));
    }
    if input.names.is_empty() {
        lead.lines.push(RULES.copy("missingowner"));
        return Ok(None);
    }
    let selected = choices.get("you").map_or("", String::as_str);
    let mut options = vec![json!({"value":"","label":RULES.copy("whochoose")})];
    let mut me = None;
    for (&id, name) in &input.names {
        let code = hash(&["telegram", &id.to_string()]);
        if code == selected {
            me = Some(id);
        }
        options.push(json!({"value":code,"label":format!("{name} (user{id})")}));
    }
    if !selected.is_empty() && me.is_none() {
        return Err(invalid("invalid sender selection"));
    }
    lead.choices
        .push(json!({"key":"you","label":RULES.copy("who"),"options":options,"selected":selected}));
    Ok(me)
}

// Receipt identities do not depend on a display name, ZIP path or time zone.
// A photo and its caption may first be present in different exports.
#[derive(Serialize, Deserialize)]
struct Record {
    identity: String,
    chat: String,
    day: String,
    segment: String,
    participated: bool,
}

impl Record {
    fn present(&self, journal: &Path) -> io::Result<bool> {
        if self.chat.len() != 32
            || !self.chat.bytes().all(|b| b.is_ascii_hexdigit())
            || !solstone_core_format::segment::is_date_key(&self.day)
            || solstone_core_format::segment::segment_key(&self.segment).as_ref()
                != Some(&self.segment)
        {
            return Err(invalid("invalid Telegram receipt coordinate"));
        }
        let folder = journal
            .join("chronicle")
            .join(&self.day)
            .join(format!("{TELEGRAM_PREFIX}{}", &self.chat[..12]))
            .join(&self.segment);
        Ok(folder
            .join(crate::conversations::TRANSCRIPT_FILE)
            .try_exists()?
            && !solstone_core_segment::owner_deleted(&folder).map_err(io::Error::other)?)
    }
}

#[derive(Default)]
struct History {
    chats: BTreeSet<String>,
    held: BTreeSet<String>,
    added: Vec<Record>,
}

impl History {
    fn load(journal: &Path) -> io::Result<Self> {
        let mut h = Self::default();
        // The import can outlive one of its segments. Consecutive records
        // normally share a placement, so check the disk once per segment.
        let mut previous: Option<Record> = None;
        let mut present = false;
        for row in live_records(journal, SOURCE)? {
            let mut record: Record = serde_json::from_value(row)?;
            if previous.as_ref().is_none_or(|last| {
                last.chat != record.chat || last.day != record.day || last.segment != record.segment
            }) {
                present = record.present(journal)?;
                if present && record.participated {
                    h.chats.insert(record.chat.clone());
                }
            }
            if present {
                h.held.insert(std::mem::take(&mut record.identity));
            }
            previous = Some(record);
        }
        Ok(h)
    }
}

struct Pending {
    message: Message,
    text: Option<String>,
    photo: Option<String>,
}

struct Reader<'a> {
    owner: u64,
    media: Option<archive::Media>,
    pictures: bool,
    history: History,
    counts: Counts,
    at: Place<'a>,
}

impl Reader<'_> {
    fn message(&mut self, chat: &str, row: &Value) -> io::Result<Option<Pending>> {
        let counts = &mut self.counts;
        let Some((instant, local)) = read::instant(row, self.at.zone) else {
            counts.undated += 1;
            return Ok(None);
        };
        let day = instant.to_zoned_datetime(self.at.zone.clone()).date();
        if day > self.at.today || self.at.from.is_some_and(|start| day < start) {
            counts.outside += 1;
            return Ok(None);
        }
        counts.local += usize::from(local);
        let name = row["from"].as_str().unwrap_or_default();
        let sender = if user(row) == Some(self.owner) {
            "You".to_owned()
        } else if name.trim() == "You" || name.trim().is_empty() {
            row["from_id"]
                .as_str()
                .filter(|s| !s.is_empty() && *s != "You")
                .map_or_else(
                    || {
                        if name.trim() == "You" {
                            "You (Unknown)".to_owned()
                        } else {
                            String::new()
                        }
                    },
                    |id| {
                        if name.trim().is_empty() {
                            id.to_owned()
                        } else {
                            format!("{name} ({id})")
                        }
                    },
                )
        } else {
            name.to_owned()
        };
        let id = row["id"].to_string();
        let mut words = read::words(row, counts);
        let photo = row["photo"].as_str();
        if words.is_empty() && photo.is_none() {
            counts.wordless += 1;
            return Ok(None);
        }
        let text = (!words.is_empty()).then(|| hash(&[chat, &id, "text", &words]));
        let mut repeated = false;
        let text = text.filter(|key| {
            if self.history.held.insert(key.clone()) {
                true
            } else {
                words.clear();
                repeated = true;
                false
            }
        });
        let mut message = Message {
            at: instant.as_millisecond(),
            sender,
            words,
            ..Default::default()
        };
        let mut image = None;
        if let Some(path) = photo {
            if self.media.is_none() {
                counts.pictures.missing += 1;
            } else if !self.pictures {
                counts.omitted += 1;
            } else if let Some(media) = &mut self.media
                && let Some((picture, digest)) = media.picture(path, &mut counts.pictures)?
            {
                let key = hash(&[chat, &id, "photo", &digest]);
                if self.history.held.insert(key.clone()) {
                    message.pictures.push(picture);
                    image = Some(key);
                } else {
                    repeated = true;
                }
            }
        }
        if text.is_none() && image.is_none() {
            counts.already += usize::from(repeated);
            return Ok(None);
        }
        Ok(Some(Pending {
            message,
            text,
            photo: image,
        }))
    }

    fn chat(
        &mut self,
        peer: &str,
        id: u64,
        chat: read::Chat<'_>,
    ) -> io::Result<Option<ProductPlan>> {
        let key = hash(&[SOURCE, &self.owner.to_string(), peer, &id.to_string()]);
        let mine = |m: &&Value| user(m) == Some(self.owner);
        let participated = chat.messages.iter().any(mine);
        if !participated && !self.history.chats.contains(&key) {
            self.counts.unwritten += 1;
            return Ok(None);
        }
        if peer != "user" && !chat.messages.is_empty() && chat.messages.iter().all(mine) {
            self.counts.oneside += 1;
        }
        // The header is used to infer a sole recipient. A group export can
        // omit whole sides, so only a matching direct peer establishes one.
        // Group messages still keep their individual senders.
        let mut people = BTreeSet::new();
        if peer == "user"
            && id != self.owner
            && let Some(name) = chat
                .messages
                .iter()
                .rev()
                .filter(|m| user(m) == Some(id))
                .filter_map(|m| m["from"].as_str().map(str::trim))
                .find(|name| !crate::chats::nobody(name) && *name != "You")
        {
            people.insert(name.to_owned());
        }
        let mut rows = Vec::new();
        for m in chat.messages {
            if let Some(pending) = self.message(&key, m)? {
                let instant = jiff::Timestamp::from_millisecond(pending.message.at)
                    .map_err(io::Error::other)?;
                rows.push((instant, pending));
            }
        }
        let mut messages = Vec::new();
        let mut placements = Vec::new();
        for window in window_by_offset(rows, self.at.zone) {
            let mut identities = Vec::new();
            let mut room = pictures::MAX_PER_SEGMENT;
            for (_, mut pending) in window.items {
                if let Some(photo) = pending.photo {
                    if room == 0 {
                        pending.message.pictures.clear();
                        self.counts.pictures.over += 1;
                        if pending.text.is_none() {
                            continue;
                        }
                    } else {
                        room -= 1;
                        identities.push(photo);
                    }
                }
                if let Some(text) = pending.text {
                    identities.push(text);
                }
                messages.push(pending.message);
            }
            placements.push(identities);
        }
        if messages.is_empty() {
            return Ok(None);
        }
        let title = if chat.title.is_empty() {
            RULES.copy("unnamed")
        } else {
            chat.title.to_owned()
        };
        let stream = format!("{TELEGRAM_PREFIX}{}", &key[..12]);
        let (plan, pics) =
            place_messages(SOURCE, &stream, title, "You", people, messages, &self.at)?;
        if pics.over != 0 || placements.len() != plan.files.len() {
            return Err(invalid("Telegram placement changed"));
        }
        for (identities, file) in placements.into_iter().zip(&plan.files) {
            self.history
                .added
                .extend(identities.into_iter().map(|identity| Record {
                    identity,
                    chat: key.clone(),
                    day: file.day.clone(),
                    segment: file.segment.clone(),
                    participated,
                }));
        }
        self.counts.pictures.add(pics);
        Ok(Some(plan))
    }
}

pub fn plan(
    path: &Path,
    journal: &Path,
    selection: &BTreeMap<String, String>,
    zone: &TimeZone,
    today: Date,
    import_id: &str,
) -> io::Result<Vec<ProductPlan>> {
    let (root, media) = archive::open(path)?;
    let mut counts = Counts::default();
    let input = read::read(&root, &mut counts)?;
    let mut lead = ProductPlan::new(SOURCE);
    lead.asides
        .extend([RULES.copy("limits"), RULES.copy("edits")]);
    let reach = reach(&RULES, &mut lead, selection, today)?;
    let me = owner(&input, &mut lead, selection)?;
    let pictures = selection.get("pictures").map_or("no", String::as_str);
    if !matches!(pictures, "yes" | "no") {
        return Err(invalid("invalid picture selection"));
    }
    if let Some(archive) = &media {
        counts.other += archive.extra(&input.photos);
        if !input.photos.is_empty() {
            lead.choices.push(json!({"key":"pictures","label":RULES.copy("pictures"),"selected":pictures,
                "options":[{"value":"no","label":keep_plan::copy("no")},{"value":"yes","label":keep_plan::copy("yes")}]}));
        }
    } else if !input.photos.is_empty() {
        lead.asides.push(RULES.copy("loose"));
    }
    let (Some(owner), Reach::From(from)) = (me, reach) else {
        counts.review(&mut lead);
        lead.ready = false;
        return Ok(vec![lead]);
    };
    let mut reader = Reader {
        owner,
        media,
        pictures: pictures == "yes",
        history: History::load(journal)?,
        counts,
        at: Place {
            journal,
            selection,
            zone,
            today,
            from,
            through: Some(today),
            import_id,
        },
    };
    let mut plans = Vec::new();
    for ((peer, id), chat) in input.chats {
        if let Some(plan) = reader.chat(peer, id, chat)? {
            plans.push(plan);
        }
    }
    reader.counts.review(&mut lead);
    lead.records = serde_json::to_value(reader.history.added)?;
    plans.insert(0, lead);
    Ok(plans)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    #[test]
    fn telegram_range_keeps_the_other_side_when_owner_wrote_earlier() {
        let j = tempfile::tempdir().unwrap();
        let path = j.path().join("result.json");
        let data = json!({"personal_information":{"user_id":6},"chats":{"list":[
            {"id":8,"type":"personal_chat","messages":[
                {"id":1,"type":"message","from_id":"user6","date":"2020-01-01T12:00:00","text":"old"},
                {"id":2,"type":"message","from_id":"user8","from":"Noor","date":"2024-06-02T14:03:00","text":"new"},
                {"id":3,"type":"message","from_id":"user8","date":"2027-06-02T14:03:00","text":"future"},
                {"id":4,"type":"message","from_id":"user6","date":"invalid","text":"undated"}
            ]}
        ]}});
        fs::write(&path, data.to_string()).unwrap();
        let selected = BTreeMap::from([("chats".into(), "1".into())]);
        let plans = plan(
            &path,
            j.path(),
            &selected,
            &TimeZone::UTC,
            "2025-01-01".parse().unwrap(),
            "20250101_120000",
        )
        .unwrap();
        assert_eq!(plans.len(), 2);
        assert_eq!(plans[1].entries, 1);
        assert_eq!(plans[1].files[0].day, "20240602");
        let header: Value =
            serde_json::from_str(plans[1].files[0].contents.lines().next().unwrap()).unwrap();
        assert_eq!(header["people"], json!(["Noor"]));
        assert_eq!(plans[0].lines.len(), 3);
    }
}

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Shapes in https://core.telegram.org/import-export. Names are display
//! data. Only a user peer on an ordinary message can establish authorship.

use super::{Counts, format_error};
use jiff::{Timestamp, civil::DateTime, tz::TimeZone};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::io;

#[derive(Default)]
pub(super) struct Export<'a> {
    pub owner: Option<u64>,
    pub names: BTreeMap<u64, &'a str>,
    pub chats: BTreeMap<(&'static str, u64), Chat<'a>>,
    pub photos: BTreeSet<&'a str>,
}

#[derive(Default)]
pub(super) struct Chat<'a> {
    pub title: &'a str,
    pub messages: Vec<&'a Value>,
}

pub(super) fn user(message: &Value) -> Option<u64> {
    message["from_id"]
        .as_str()?
        .strip_prefix("user")?
        .parse::<u64>()
        .ok()
        .filter(|id| *id != 0)
}

fn extra(value: &Value, known: &[&str]) -> usize {
    value.as_object().map_or(0, |obj| {
        obj.keys()
            .filter(|key| !known.contains(&key.as_str()))
            .count()
    })
}

pub(super) fn read<'a>(root: &'a Value, counts: &mut Counts) -> io::Result<Export<'a>> {
    let mut out = Export::default();
    let mut chats = Vec::new();
    if root.get("messages").is_some()
        && root.get("chats").is_none()
        && root.get("left_chats").is_none()
    {
        chats.push(root);
    } else {
        out.owner = root["personal_information"]["user_id"]
            .as_u64()
            .filter(|id| *id > 0);
        counts.other += extra(
            root,
            &["about", "personal_information", "chats", "left_chats"],
        );
        for name in ["chats", "left_chats"] {
            if let Some(section) = root.get(name) {
                counts.extra += extra(section, &["about", "list"]);
                if let Some(rows) = section["list"].as_array() {
                    chats.extend(rows);
                } else {
                    counts.unread += 1;
                }
            }
        }
        if root.get("chats").is_none() && root.get("left_chats").is_none() {
            return Err(format_error());
        }
    }
    for chat in chats {
        let peer = match chat["type"].as_str() {
            Some("personal_chat" | "saved_messages" | "bot_chat" | "replies") => "user",
            Some("private_group") => "chat",
            Some(
                "private_channel" | "public_channel" | "private_supergroup" | "public_supergroup",
            ) => "channel",
            _ => {
                counts.unread += 1;
                continue;
            }
        };
        let (Some(id), Some(messages)) = (
            chat["id"].as_u64().filter(|id| *id > 0),
            chat["messages"].as_array(),
        ) else {
            counts.unread += 1;
            continue;
        };
        counts.extra += extra(chat, &["id", "name", "type", "messages"]);
        let dest = out.chats.entry((peer, id)).or_default();
        if dest.title.is_empty() {
            dest.title = chat["name"].as_str().unwrap_or_default();
        }
        for m in messages {
            match m["type"].as_str() {
                Some("message") => {}
                Some("service") => {
                    counts.actions += 1;
                    continue;
                }
                _ => {
                    counts.unread += 1;
                    continue;
                }
            }
            if m["id"].as_i64().is_none_or(|id| id == 0) {
                counts.unread += 1;
                continue;
            }
            counts.extra += extra(
                m,
                &[
                    "id",
                    "type",
                    "from",
                    "from_id",
                    "date",
                    "date_unixtime",
                    "edited",
                    "edited_unixtime",
                    "text",
                    "text_entities",
                    "photo",
                    "photo_file_size",
                    "width",
                    "height",
                    "file",
                    "file_size",
                    "file_name",
                    "mime_type",
                    "media_type",
                    "thumbnail",
                    "thumbnail_file_size",
                    "duration_seconds",
                    "sticker_emoji",
                    "reactions",
                    "reply_to_message_id",
                    "reply_to_peer_id",
                    "forwarded_from",
                    "forwarded_from_id",
                    "via_bot",
                    "author",
                ],
            );
            if let Some(id) = user(m) {
                let name = m["from"].as_str().unwrap_or_default();
                if !name.is_empty() || !out.names.contains_key(&id) {
                    out.names.insert(id, name);
                }
            }
            for key in ["from", "from_id", "photo"] {
                if m.get(key)
                    .is_some_and(|field| !field.is_string() && !field.is_null())
                {
                    counts.extra += 1;
                }
            }
            if let Some(photo) = m["photo"].as_str() {
                out.photos.insert(photo);
            }
            if m.get("file").is_some() || m.get("media_type").is_some() {
                counts.media += 1;
            }
            if m.get("reactions").is_some() {
                counts.reactions += 1;
            }
            dest.messages.push(m);
        }
    }
    Ok(out)
}

pub(super) fn instant(m: &Value, zone: &TimeZone) -> Option<(Timestamp, bool)> {
    if let Some(unix) = m.get("date_unixtime")
        && let Some(n) = unix.as_i64().or_else(|| unix.as_str()?.parse().ok())
        && let Ok(t) = Timestamp::from_second(n)
    {
        return Some((t, false));
    }
    let date = m["date"].as_str()?;
    if let Ok(t) = date.parse::<Timestamp>() {
        return Some((t, false));
    }
    let local = date.parse::<DateTime>().ok()?;
    Some((zone.to_ambiguous_timestamp(local).unambiguous().ok()?, true))
}

pub(super) fn words(m: &Value, counts: &mut Counts) -> String {
    let mut words = String::new();
    match m.get("text").or_else(|| m.get("text_entities")) {
        Some(Value::String(s)) => words.push_str(s),
        Some(Value::Array(parts)) => {
            for part in parts {
                if let Some(s) = part.as_str().or_else(|| part["text"].as_str()) {
                    words.push_str(s);
                } else {
                    counts.extra += 1;
                }
            }
        }
        Some(_) => counts.extra += 1,
        None => {}
    }
    if words.trim().is_empty() {
        words.clear();
    }
    words
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn telegram_time_prefers_an_instant_and_refuses_an_ambiguous_clock() {
        let zone = TimeZone::get("America/Denver").unwrap();
        let at = instant(
            &json!({"date_unixtime":"1704067201","date":"2024-01-01T03:00:00"}),
            &zone,
        )
        .unwrap();
        assert_eq!(
            at.0.to_zoned_datetime(zone.clone()).date().to_string(),
            "2023-12-31"
        );
        assert!(!at.1);
        assert_eq!(
            instant(
                &json!({"date_unixtime":"invalid", "date":"2024-01-01T01:00:01+01:00"}),
                &zone
            ),
            Some(at)
        );
        assert_eq!(
            instant(&json!({"date":"2023-12-31T17:00:01"}), &zone),
            Some((at.0, true))
        );
        assert!(instant(&json!({"date":"2024-11-03T01:30:00"}), &zone).is_none());
        assert!(instant(&json!({"date":"2024-03-10T02:30:00"}), &zone).is_none());
    }

    #[test]
    fn telegram_counts_gaps_without_turning_a_service_action_into_participation() {
        let mut counts = Counts::default();
        let data = json!({"contacts":{"list":[]},"left_chats":{"list":[
            {"id":3,"type":"public_channel","messages":[
                {"type":"service","from_id":"user9"},
                {"type":"message","id":-18,"from_id":"channel9","text":["a",{"type":"bold","text":"b"}],"file":"ignored","reactions":[],"new_field":true},
                {"type":"unsupported"}]},
            {"type":"unknown"}]}});
        let export = read(&data, &mut counts).unwrap();
        assert!(export.names.is_empty());
        let msg = export.chats[&("channel", 3)].messages[0];
        assert_eq!(words(msg, &mut counts), "ab");
        assert_eq!(
            (
                counts.actions,
                counts.unread,
                counts.extra,
                counts.other,
                counts.media,
                counts.reactions
            ),
            (1, 2, 1, 1, 1, 1)
        );
        let mut lead = super::super::ProductPlan::new("telegram");
        counts.review(&mut lead);
        assert_eq!(lead.lines.len(), 6);
    }
}

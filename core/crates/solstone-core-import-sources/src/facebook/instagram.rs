// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Instagram's two layouts share the Meta archive, conversation and picture readers.

use super::records::{Shape, text, usable};
use super::{Contents, Export, Record, Surface, invalid};
use crate::chats::{Rules, Selection, by_words};
use crate::takeout::plan::ProductPlan;
use jiff::{civil::Date, tz::TimeZone};
use serde_json::Value;
use solstone_core_format::content::segment_items::INSTAGRAM_CHAT_PREFIX;
use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::Path;

pub const SOURCE: &str = "instagram";
pub const MESSAGES: &str = "instagram_messages";
pub(super) const CHATS: Rules = Rules {
    product: MESSAGES,
    prefix: INSTAGRAM_CHAT_PREFIX,
    judge: by_words,
    ids: false,
    own: Some((
        SOURCE,
        &[
            "post",
            "archived",
            "reel",
            "story",
            "comment",
            "reaction",
            "reach",
            "chats",
            "newchats",
            "small",
            "smallfound",
            "picturechoice",
            "picturesonposts",
            "picturesinchats",
            "several",
            "nothing",
            "mediaonly",
            "left",
            "videos",
            "omitted",
        ],
    )),
};

pub(super) const PROFILES: &[&str] = &[
    "personal_information/personal_information/personal_information",
    "personal_information/personal_information",
    "account_information/personal_information",
];

pub(super) fn shape(stem: &str) -> Option<Shape> {
    Some(match stem {
        "content/posts" | "media/posts" | "media/igtv_videos" => Shape::Post,
        "content/archived_posts" | "media/archived_posts" => Shape::Archived,
        "content/stories" | "media/stories" => Shape::Story,
        "content/reels" | "media/reels" => Shape::Reel,
        "comments/post_comments" | "comments/reels_comments" => Shape::Comment,
        "likes/liked_posts" | "likes/liked_comments" | "story_interactions/story_likes" => {
            Shape::Reaction
        }
        _ => return None,
    })
}

/// A bare messages folder is shared with Facebook. Require an activity root
/// or distinctive content file, and never join two accounts in one import.
pub(super) fn folder(names: &[String]) -> io::Result<Option<String>> {
    let mut roots = BTreeSet::new();
    for name in names {
        let mut start = 0;
        for part in name.split('/') {
            if matches!(
                part,
                "your_facebook_activity" | "your_activity_across_facebook"
            ) {
                return Ok(None);
            }
            if part == "your_instagram_activity" {
                roots.insert(&name[..start]);
                break;
            }
            if matches!(part, "content" | "media") {
                let path = &name[start..];
                if let Some(stem) = path
                    .strip_suffix(".json")
                    .or_else(|| path.strip_suffix(".html"))
                {
                    let stem = stem
                        .rsplit_once('_')
                        .filter(|(_, n)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
                        .map_or(stem, |(base, _)| base);
                    if shape(stem).is_some() {
                        roots.insert(&name[..start]);
                        break;
                    }
                }
            }
            start += part.len() + 1;
        }
    }
    if roots.len() > 1 {
        return Err(invalid(CHATS.copy("several")));
    }
    Ok(roots.first().map(|root| (*root).to_owned()))
}

pub fn plan(
    media: &Path,
    journal: &Path,
    selection: &Selection,
    zone: &TimeZone,
    today: Date,
    import_id: &str,
) -> io::Result<Vec<ProductPlan>> {
    super::plan::plan_export(
        media,
        journal,
        selection,
        zone,
        today,
        import_id,
        super::plan::Download::Instagram,
    )
}

fn list(v: &Value) -> &[Value] {
    v.as_array().map_or(&[], Vec::as_slice)
}

fn entries(value: &Value) -> &[Value] {
    if let Some(rows) = value.as_array() {
        return rows;
    }
    for key in [
        "ig_stories",
        "ig_reels_media",
        "ig_igtv_media",
        "ig_archived_post_media",
        "comments_reels_comments",
        "comments_media_comments",
        "likes_media_likes",
        "likes_comment_likes",
        "story_activities_story_likes",
    ] {
        if let Some(rows) = value[key].as_array() {
            return rows;
        }
    }
    std::slice::from_ref(value)
}

fn label<'a>(row: &'a Value, key: &str) -> Option<&'a Value> {
    list(&row["label_values"])
        .iter()
        .find(|v| v["label"] == key)
}

fn activity(shape: Shape, row: &Value, counts: &mut Contents) -> Option<Record> {
    let surface = match shape {
        Shape::Post => Surface::Post,
        Shape::Archived => Surface::Archived,
        Shape::Story => Surface::Story,
        Shape::Reel => Surface::Reel,
        Shape::Comment => Surface::Comment,
        Shape::Reaction => Surface::Reaction,
        _ => return None,
    };
    let map = &row["string_map_data"];
    let like = &row["string_list_data"][0];
    let labels = list(&row["label_values"]);
    let media = std::iter::once(row)
        .chain(list(&row["media"]))
        .chain(labels.iter().flat_map(|v| list(&v["media"])));
    let mut record = Record::new(surface, 0);
    let mut time = usable(row["timestamp"].as_i64());
    match surface {
        Surface::Comment => {
            record.words = text(&map["Comment"]["value"]);
            record.name = text(&map["Media Owner"]["value"]);
            time = time.or_else(|| usable(map["Time"]["timestamp"].as_i64()));
        }
        Surface::Reaction => {
            record.name = text(&row["title"]);
            if record.name.is_empty() {
                record.name = labels
                    .iter()
                    .filter(|v| v["title"] == "Owner")
                    .flat_map(|v| list(&v["dict"]))
                    .flat_map(|v| list(&v["dict"]))
                    .find(|v| v["label"] == "Username")
                    .map(|v| text(&v["value"]))
                    .unwrap_or_default();
            }
            time = time.or_else(|| usable(like["timestamp"].as_i64()));
            if let Some(link) = labels
                .iter()
                .chain([like])
                .map(|v| text(&v["href"]))
                .find(|u| u.starts_with("https://") || u.starts_with("http://"))
            {
                record.links.push(link);
            }
        }
        _ => {
            record.words = label(row, "Caption")
                .map(|v| text(&v["value"]))
                .unwrap_or_default();
            let mut earliest = None;
            for item in media {
                if let Some(at) = usable(item["creation_timestamp"].as_i64()) {
                    earliest = Some(earliest.map_or(at, |old: i64| old.min(at)));
                }
                if record.words.is_empty() {
                    record.words = text(&item["title"]);
                }
                let uri = text(&item["uri"]);
                if !uri.is_empty() && !record.media.contains(&uri) {
                    record.media.push(uri);
                }
            }
            time = time
                .or_else(|| usable(row["creation_timestamp"].as_i64()))
                .or(earliest);
            record.pictures = record.media.len();
        }
    }
    if record.words.is_empty()
        && record.media.is_empty()
        && (surface != Surface::Reaction || (record.links.is_empty() && record.name.is_empty()))
    {
        counts.unrecognized += 1;
        return None;
    }
    let Some(at) = time else {
        counts.undated += 1;
        return None;
    };
    record.at = at;
    Some(record)
}

pub(super) fn anchor(record: &Record) -> Option<&str> {
    record
        .media
        .first()
        .and_then(|uri| uri.rsplit('/').next())
        .or_else(|| record.links.first().map(String::as_str))
}

/// At one instant on one surface, keep as many occurrences as the fullest
/// listing. Pair file names first. A caption alone can stand for a pictured
/// post only when those words match and one listing lacks a file name.
fn reconcile(
    export: &mut Export,
    records: &mut Vec<Record>,
    seen: &mut Vec<usize>,
    rows: Vec<Record>,
) {
    let mut available = seen.clone();
    let mut matches = vec![None; rows.len()];
    for exact in [true, false] {
        for (row, matched) in rows.iter().zip(&mut matches) {
            if matched.is_some() {
                continue;
            }
            let Some(index) = available.iter().position(|&index| {
                let old = &records[index];
                match (anchor(old), anchor(row)) {
                    (Some(a), Some(b)) => exact && a == b,
                    _ => {
                        !exact
                            && !row.words.is_empty()
                            && old.words == row.words
                            && old.name == row.name
                    }
                }
            }) else {
                continue;
            };
            *matched = Some(available.swap_remove(index));
        }
    }
    for (mut row, index) in rows.into_iter().zip(matches) {
        let Some(index) = index else {
            seen.push(records.len());
            records.push(row);
            continue;
        };
        let kept = &mut records[index];
        if kept.words.is_empty() {
            kept.words = row.words;
        }
        if row.surface == Surface::Reel {
            kept.surface = Surface::Reel;
        }
        if row.media.len() > kept.media.len() {
            std::mem::swap(&mut kept.media, &mut row.media);
            kept.pictures = kept.media.len();
        }
        // The two listings can name the same file in different folders.
        // Keep the order of the longer carousel, fixing only missing paths.
        for uri in &mut kept.media {
            if export.member(uri).is_none()
                && let Some(found) = row.media.iter().find(|other| {
                    uri.rsplit('/').next() == other.rsplit('/').next()
                        && export.member(other).is_some()
                })
            {
                uri.clone_from(found);
            }
        }
        if kept.links.is_empty() {
            kept.links = row.links;
        }
    }
}

pub(super) fn read(
    export: &mut Export,
    lead: &mut ProductPlan,
) -> io::Result<(Contents, Option<String>)> {
    let mut out = Contents::default();
    let owner = match export.profile() {
        Ok(Some(profile)) => {
            let users = list(&profile["profile_user"]);
            if let [user] = users {
                let name = text(&user["string_map_data"]["Name"]["value"]);
                if name.is_empty() {
                    out.unrecognized += 1;
                    None
                } else {
                    Some(name)
                }
            } else {
                out.unrecognized += 1;
                None
            }
        }
        Ok(None) => None,
        Err(_) => {
            out.unreadable.push("personal_information.json".to_owned());
            None
        }
    };
    let mut seen = BTreeMap::new();
    for file in std::mem::take(&mut export.files) {
        let Ok(value) = export.json(&file) else {
            out.unreadable.push(file.path);
            continue;
        };
        let mut groups: BTreeMap<_, Vec<Record>> = BTreeMap::new();
        for row in entries(&value) {
            if let Some(record) = activity(file.shape, row, &mut out) {
                groups
                    .entry((super::plan::identity(&record), record.at))
                    .or_default()
                    .push(record);
            }
        }
        for (key, rows) in groups {
            reconcile(export, &mut out.records, seen.entry(key).or_default(), rows);
        }
    }
    let videos = out
        .records
        .iter()
        .flat_map(|record| &record.media)
        .filter(|uri| super::pictures::is_video(uri))
        .collect::<BTreeSet<_>>();
    if !videos.is_empty() {
        lead.lines
            .push(CHATS.detail("videos", &videos.len().to_string()));
        for uri in videos {
            if let Some(member) = export.member(uri) {
                export.media.remove(&member.index);
            }
        }
    }
    if export.unopened > 0 {
        lead.lines
            .push(CHATS.detail("left", &export.unopened.to_string()));
    }
    Ok((out, owner))
}

#[cfg(test)]
#[path = "instagram_tests.rs"]
mod tests;

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Opens one export ZIP. Only files named in [`FILES`] are ever decoded: an
//! export can also hold a browser cookie that signs in to the account.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

use serde_json::Value;
use zip::ZipArchive;

use super::invalid;
use super::records::Shape;
use crate::nofollow_open::open_regular_file;

const MAX_ARCHIVE: u64 = 4 * 1024 * 1024 * 1024;
const MAX_EXPANDED: u64 = 8 * 1024 * 1024 * 1024;
const MAX_MEMBERS: usize = 100_000;
const MAX_JSON: u64 = 256 * 1024 * 1024;

const ACTIVITY_ROOTS: [&str; 2] = ["your_facebook_activity", "your_activity_across_facebook"];

/// Every file this importer reads: its path below the activity root or export
/// folder, without its part number, and how its records are shaped.
pub(super) const FILES: &[(&str, Shape)] = &[
    (
        "posts/your_posts__check_ins__photos_and_videos",
        Shape::Post,
    ),
    ("posts/your_posts", Shape::Post),
    ("posts/check-ins", Shape::CheckIn),
    ("posts/posts_on_other_pages_and_profiles", Shape::OtherPage),
    ("posts/archive", Shape::Archived),
    ("posts/trash", Shape::Trash),
    (
        "posts/other_people_s_posts_to_your_timeline",
        Shape::OtherPeople,
    ),
    ("comments_and_reactions/comments", Shape::Comment),
    ("comments/comments", Shape::Comment),
    (
        "comments_and_reactions/likes_and_reactions",
        Shape::Reaction,
    ),
    ("likes_and_reactions/posts_and_comments", Shape::Reaction),
    ("groups/group_posts_and_comments", Shape::GroupPost),
    ("groups/your_posts_and_comments_in_groups", Shape::GroupPost),
    ("groups/your_posts_in_groups", Shape::GroupPost),
    ("groups/your_comments_in_groups", Shape::GroupComment),
    ("groups/your_group_membership_activity", Shape::GroupJoin),
    ("stories/archived_stories", Shape::Story),
    ("reels/your_reels", Shape::Reel),
    ("events/your_event_responses", Shape::EventResponses),
    ("events/your_events", Shape::HostedEvent),
    ("events/events_you_hosted", Shape::HostedEvent),
    ("connections/friends/your_friends", Shape::Friend),
    ("friends_and_followers/friends", Shape::Friend),
    ("friends/friends", Shape::Friend),
];

/// Filenames distinctive enough to recognize the older layout, which has no
/// activity root. Other services also use folders named `posts` and `messages`.
const OLDER_MARKERS: &[&str] = &[
    "posts/your_posts",
    "posts/other_people_s_posts_to_your_timeline",
    "comments/comments",
    "comments_and_reactions/comments",
    "likes_and_reactions/posts_and_comments",
    "groups/your_posts_in_groups",
    "groups/your_posts_and_comments_in_groups",
    "friends_and_followers/friends",
];

/// Why a recognized Facebook export cannot be imported.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    Html,
    MediaOnly,
    Nothing,
    SeveralExports,
}

#[derive(Debug)]
pub(super) struct Found {
    pub path: String,
    pub shape: Shape,
    /// The file carries a part number, such as `_1`.
    pub numbered: bool,
    index: usize,
    size: u64,
}

pub struct Export {
    zip: ZipArchive<File>,
    pub(super) files: Vec<Found>,
    remaining: u64,
    pub(super) limit: u64,
    /// Chat files, counted for the review and not opened.
    pub chats: usize,
    /// Pictures, videos and sound, counted for the review and not opened.
    pub media: usize,
    refusal: Option<Refusal>,
}

fn safe_path(name: &str) -> bool {
    let bytes = name.as_bytes();
    let drive = bytes.first().is_some_and(u8::is_ascii_alphabetic) && bytes.get(1) == Some(&b':');
    !drive
        && !name.contains(['\\', '\0'])
        && !name.chars().any(char::is_control)
        && name
            .strip_suffix('/')
            .unwrap_or(name)
            .split('/')
            .all(|part| !matches!(part, "" | "." | ".."))
}

/// `posts/your_posts_12.json` gives (`posts/your_posts`, `json`, true).
/// Exports differ in whether an apostrophe is written as one or as `_`.
fn stem(relative: &str) -> Option<(String, &str, bool)> {
    let (stem, extension) = relative.rsplit_once('.')?;
    let stem = stem.replace(['\'', '\u{2019}'], "_");
    if let Some((base, part)) = stem.rsplit_once('_')
        && !part.is_empty()
        && part.bytes().all(|b| b.is_ascii_digit())
    {
        return Some((base.to_owned(), extension, true));
    }
    Some((stem, extension, false))
}

/// Split a member into its export folder and the path within it. An activity
/// root is removed; `connections/` and the rest sit beside it.
fn below_activity(name: &str) -> Option<(&str, &str)> {
    let mut start = 0;
    for part in name.split('/') {
        let end = start + part.len();
        if part == "your_instagram_activity" {
            return None;
        }
        if ACTIVITY_ROOTS.contains(&part) {
            return Some((&name[..start], name.get(end + 1..)?));
        }
        start = end + 1;
    }
    None
}

fn older_folder(name: &str) -> Option<&str> {
    let mut cuts = name.rmatch_indices('/').map(|(at, _)| at + 1);
    cuts.next()?;
    let folder = &name[..cuts.next().unwrap_or(0)];
    let (stem, extension, _) = stem(&name[folder.len()..])?;
    (matches!(extension, "json" | "html") && OLDER_MARKERS.contains(&stem.as_str()))
        .then_some(folder)
}

fn is_media(extension: &str) -> bool {
    matches!(
        extension.to_ascii_lowercase().as_str(),
        "jpg"
            | "jpeg"
            | "png"
            | "gif"
            | "webp"
            | "heic"
            | "mp4"
            | "mov"
            | "m4a"
            | "aac"
            | "mp3"
            | "wav"
            | "ogg"
    )
}

impl Export {
    /// `Ok(None)` when the ZIP is sound but is not a Facebook export.
    pub fn open(path: &Path) -> io::Result<Option<Self>> {
        let file = open_regular_file(path)?;
        if file.metadata()?.len() > MAX_ARCHIVE {
            return Err(invalid("export ZIP exceeds the file limit"));
        }
        let zip = ZipArchive::new(file)?;
        if zip.len() > MAX_MEMBERS {
            return Err(invalid("export ZIP contains too many entries"));
        }
        let (mut zip, names) = crate::zip_names::prove_open_zip(zip).map_err(invalid)?;

        let mut folders: BTreeSet<&str> = names
            .iter()
            .filter_map(|name| below_activity(name).map(|(folder, _)| folder))
            .collect();
        if folders.is_empty() {
            if names.iter().any(|name| {
                name.split('/')
                    .any(|part| part == "your_instagram_activity")
            }) {
                return Ok(None);
            }
            folders = names.iter().filter_map(|name| older_folder(name)).collect();
        }
        let Some(folder) = folders.first().map(|folder| (*folder).to_owned()) else {
            return Ok(None);
        };

        let several = folders.len() > 1;
        let mut found: BTreeMap<String, Found> = BTreeMap::new();
        let (mut chats, mut media, mut html) = (0, 0, false);
        for (index, name) in names.iter().enumerate() {
            let entry = zip.by_index(index)?;
            if !safe_path(name)
                || entry
                    .unix_mode()
                    .is_some_and(|mode| !matches!(mode & 0o170_000, 0 | 0o100_000 | 0o040_000))
            {
                return Err(invalid("invalid export ZIP member"));
            }
            if entry.is_dir() {
                continue;
            }
            let relative = match below_activity(name) {
                Some((_, relative)) => relative,
                None => match name.strip_prefix(&folder) {
                    Some(relative) => relative,
                    None => continue,
                },
            };
            let Some((stem, extension, numbered)) = stem(relative) else {
                continue;
            };
            media += usize::from(is_media(extension));
            chats +=
                usize::from(extension == "json" && relative.starts_with("messages/") && numbered);
            let Some((_, shape)) = FILES.iter().find(|(known, _)| *known == stem) else {
                html |= extension == "html" && relative.contains('/');
                continue;
            };
            if extension == "html" {
                html = true;
            } else if extension == "json"
                && found
                    .insert(
                        name.clone(),
                        Found {
                            path: relative.to_owned(),
                            shape: *shape,
                            numbered,
                            index,
                            size: entry.size(),
                        },
                    )
                    .is_some()
            {
                return Err(invalid("ambiguous export ZIP member"));
            }
        }
        let refusal = if several {
            Some(Refusal::SeveralExports)
        } else if !found.is_empty() {
            None
        } else if html {
            Some(Refusal::Html)
        } else if media > 0 && chats == 0 {
            Some(Refusal::MediaOnly)
        } else {
            Some(Refusal::Nothing)
        };
        Ok(Some(Self {
            zip,
            files: found.into_values().collect(),
            remaining: MAX_EXPANDED,
            limit: MAX_JSON,
            chats,
            media,
            refusal,
        }))
    }

    pub fn refusal(&self) -> Option<Refusal> {
        self.refusal
    }

    /// Decode one known file whole, including its CRC, within its declared size.
    pub(super) fn json(&mut self, file: &Found) -> io::Result<Value> {
        if file.size > self.limit.min(self.remaining) {
            return Err(invalid("export file exceeds the read limit"));
        }
        self.remaining -= file.size;
        let mut bytes = Vec::new();
        self.zip
            .by_index(file.index)?
            .take(file.size + 1)
            .read_to_end(&mut bytes)?;
        if bytes.len() as u64 != file.size {
            return Err(invalid("export file length changed"));
        }
        let bytes = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&bytes);
        serde_json::from_slice(bytes).map_err(invalid)
    }
}

/// Recognize an export, including one that will be refused with a next step.
pub fn claims_path(path: &Path) -> bool {
    let mut magic = [0u8; 4];
    open_regular_file(path)
        .and_then(|mut file| file.read_exact(&mut magic))
        .is_ok()
        && &magic == b"PK\x03\x04"
        && matches!(Export::open(path), Ok(Some(_)))
}

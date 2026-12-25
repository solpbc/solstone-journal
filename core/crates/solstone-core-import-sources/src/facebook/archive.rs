// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Opens one export ZIP. Only files named in [`FILES`], the profile and chat
//! files are ever decoded: an export can also hold a browser cookie that signs
//! in to the account.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

use serde::de::DeserializeOwned;
use serde_json::Value;
use zip::ZipArchive;

use super::invalid;
use super::records::Shape;
use crate::nofollow_open::open_regular_file;

pub(super) const MAX_ARCHIVE: u64 = 4 * 1024 * 1024 * 1024;
pub(super) const MAX_EXPANDED: u64 = 8 * 1024 * 1024 * 1024;
pub(super) const MAX_MEMBERS: usize = 100_000;
const MAX_JSON: u64 = 256 * 1024 * 1024;
/// The most read from an unknown ZIP to tell what it is.
const MAX_PEEK: u64 = 16 * 1024 * 1024;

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

/// Files that list pictures rather than posts: one for each album, and one for
/// pictures in no album.
fn lists_pictures(stem: &str) -> bool {
    stem.strip_prefix("posts/")
        .or_else(|| stem.strip_prefix("photos_and_videos/"))
        .is_some_and(|below| {
            below == "your_uncategorized_photos"
                || below.strip_prefix("album/").is_some_and(|number| {
                    !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit())
                })
        })
}

/// The owner's own name, which tells their messages from everyone else's.
const PROFILES: [&str; 2] = [
    "personal_information/profile_information/profile_information",
    "profile_information/profile_information",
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

/// One file of messages. A main export keeps a folder for each chat, with files
/// named `message_1.json` in it. The separate download of encrypted chats keeps
/// one flat file for each chat, such as `Ada Example_1.json`.
#[derive(Clone, Debug)]
pub(super) struct ChatFile {
    /// The file's full name in the ZIP.
    pub entry: String,
    pub path: String,
    /// The chat's folder, or nothing for a flat file.
    pub folder: Option<String>,
    pub part: u64,
    index: usize,
    size: u64,
}

/// A file a post or message names, by its place in the ZIP.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Member {
    pub index: usize,
    pub size: u64,
    pub crc: u32,
}

pub struct Export {
    zip: ZipArchive<File>,
    /// The folder that paths written in the export start from.
    folder: String,
    members: BTreeMap<String, usize>,
    pub(super) files: Vec<Found>,
    /// Lists of pictures. Alone they cannot say which pictures are also on a
    /// post, so they do not make a ZIP an import of its own.
    pub(super) albums: Vec<Found>,
    remaining: u64,
    pub(super) limit: u64,
    pub(super) chats: Vec<ChatFile>,
    profile: Option<(usize, u64)>,
    /// Pictures, videos and sound, by their place in the ZIP.
    pub(super) media: BTreeSet<usize>,
    refusal: Option<Refusal>,
    pub(super) unopened: usize,
    pub(super) instagram: bool,
}

pub(super) fn safe_path(name: &str) -> bool {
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
pub(super) fn below_activity(name: &str) -> Option<(&str, &str)> {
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

/// The chat folder and part number of `messages/inbox/ada_12/message_3.json`,
/// or the part number alone of `messages/Ada Example_3.json`.
fn chat_part(relative: &str, flat: bool) -> Option<(Option<String>, u64)> {
    let below = if flat {
        relative
    } else {
        relative.strip_prefix("messages/")?
    };
    let (folder, name) = below
        .rsplit_once('/')
        .map_or((None, below), |(folder, name)| (Some(folder), name));
    let (base, part) = name.strip_suffix(".json")?.rsplit_once('_')?;
    if part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    if folder.is_some() && (flat || base != "message") {
        return None;
    }
    Some((folder.map(str::to_owned), part.parse().ok()?))
}

/// Whether this is a file the importer reads records from, in any folder. A
/// profile file only says who the owner is.
pub(super) fn holds_records(name: &str) -> bool {
    std::iter::once(0)
        .chain(name.match_indices('/').map(|(at, _)| at + 1))
        .any(|at| {
            let relative = &name[at..];
            chat_part(relative, false).is_some()
                || stem(relative).is_some_and(|(stem, extension, _)| {
                    extension == "json" && FILES.iter().any(|(known, _)| *known == stem)
                })
        })
}

/// The folder of a separate encrypted-chat download, which has no activity root
/// and no distinctive filename, so one of its files is read to be sure.
pub(super) fn encrypted_folder(
    zip: &mut ZipArchive<File>,
    names: &[String],
) -> io::Result<Option<String>> {
    let mut folder = None;
    let mut files = Vec::new();
    for (index, name) in names.iter().enumerate() {
        let (parent, file) = name.split_at(name.rfind('/').map_or(0, |at| at + 1));
        if chat_part(file, true).is_none() {
            continue;
        }
        if *folder.get_or_insert(parent) != parent {
            return Ok(None);
        }
        files.push((zip.by_index(index)?.size(), index));
    }
    files.sort_unstable();
    for (size, index) in files.into_iter().take(3) {
        if size <= MAX_PEEK
            && decode::<super::messages::ChatJson>(zip, index, size)
                .is_ok_and(|chat| chat.is_encrypted())
        {
            return Ok(folder.map(str::to_owned));
        }
    }
    Ok(None)
}

/// Read one member whole, including its CRC, within its declared size.
fn decode<T: DeserializeOwned>(
    zip: &mut ZipArchive<File>,
    index: usize,
    size: u64,
) -> io::Result<T> {
    let mut bytes = Vec::new();
    zip.by_index(index)?
        .take(size + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 != size {
        return Err(invalid("export file length changed"));
    }
    let bytes = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&bytes);
    serde_json::from_slice(bytes).map_err(|_| invalid("export file is not readable JSON"))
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
            | "avif"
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
        Self::open_as(path, false)
    }

    pub(super) fn open_as(path: &Path, instagram: bool) -> io::Result<Option<Self>> {
        let file = open_regular_file(path)?;
        if file.metadata()?.len() > MAX_ARCHIVE {
            return Err(invalid("export ZIP exceeds the file limit"));
        }
        let zip = ZipArchive::new(file)?;
        if zip.len() > MAX_MEMBERS {
            return Err(invalid("export ZIP contains too many entries"));
        }
        let (mut zip, names) = crate::zip_names::prove_open_zip(zip)
            // Its own error can give a chat's path, which holds a person's name.
            .map_err(|_| invalid("export ZIP has unsafe or repeated names"))?;

        let (folder, flat, several) = if instagram {
            let Some(folder) = super::instagram::folder(&names)? else {
                return Ok(None);
            };
            (folder, false, false)
        } else {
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
            let (folder, flat) = match folders.first() {
                Some(folder) => ((*folder).to_owned(), false),
                None => match encrypted_folder(&mut zip, &names)? {
                    Some(folder) => (folder, true),
                    None => return Ok(None),
                },
            };

            (folder, flat, folders.len() > 1)
        };
        let mut unopened = 0;
        let mut found: BTreeMap<String, Found> = BTreeMap::new();
        let (mut albums, mut chats, mut profile) = (Vec::new(), Vec::new(), None);
        let (mut media, mut html) = (BTreeSet::new(), false);
        let mut members = BTreeMap::new();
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
            let relative = if instagram {
                let Some(relative) = name.strip_prefix(&folder) else {
                    unopened += 1;
                    continue;
                };
                relative
                    .strip_prefix("your_instagram_activity/")
                    .unwrap_or(relative)
            } else {
                match below_activity(name) {
                    Some((_, relative)) => relative,
                    None => match name.strip_prefix(&folder) {
                        Some(relative) => relative,
                        None => continue,
                    },
                }
            };
            let Some((stem, extension, numbered)) = stem(relative) else {
                if instagram {
                    media.insert(index);
                }
                // Some pictures have no extension, and their bytes say what they are.
                members.insert(name.clone(), index);
                continue;
            };
            if is_media(extension) {
                media.insert(index);
            }
            if !matches!(extension, "json" | "html") {
                members.insert(name.clone(), index);
            }
            if let Some((folder, part)) = chat_part(relative, flat)
                && (!instagram || folder.is_some())
            {
                chats.push(ChatFile {
                    entry: name.clone(),
                    path: relative.to_owned(),
                    folder,
                    part,
                    index,
                    size: entry.size(),
                });
                continue;
            }
            if extension == "json"
                && if instagram {
                    super::instagram::PROFILES.contains(&stem.as_str())
                } else {
                    PROFILES.contains(&stem.as_str())
                }
            {
                if instagram && profile.is_some() {
                    return Err(invalid("ambiguous export profile"));
                }
                profile = Some((index, entry.size()));
                continue;
            }
            if !instagram && extension == "json" && lists_pictures(&stem) {
                albums.push(Found {
                    path: relative.to_owned(),
                    shape: Shape::Album,
                    numbered,
                    index,
                    size: entry.size(),
                });
                continue;
            }
            let shape = if instagram {
                super::instagram::shape(&stem)
            } else {
                FILES
                    .iter()
                    .find(|(known, _)| *known == stem)
                    .map(|(_, shape)| *shape)
            };
            let Some(shape) = shape else {
                if instagram && !media.contains(&index) {
                    unopened += 1;
                }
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
                            shape,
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
        } else if !found.is_empty() || !chats.is_empty() {
            None
        } else if html {
            Some(Refusal::Html)
        } else if !media.is_empty() {
            Some(Refusal::MediaOnly)
        } else {
            Some(Refusal::Nothing)
        };
        Ok(Some(Self {
            zip,
            folder,
            members,
            files: found.into_values().collect(),
            albums,
            remaining: MAX_EXPANDED,
            limit: MAX_JSON,
            chats,
            profile,
            media,
            refusal,
            unopened,
            instagram,
        }))
    }

    /// The folder that paths written in the export start from.
    pub(super) fn folder(&self) -> &str {
        &self.folder
    }

    /// How many files and folders the ZIP holds.
    pub(super) fn len(&self) -> usize {
        self.zip.len()
    }

    pub fn refusal(&self) -> Option<Refusal> {
        self.refusal
    }

    /// Decode one known file whole, within what this export may still expand to.
    pub(super) fn json(&mut self, file: &Found) -> io::Result<Value> {
        self.decode(file.index, file.size)
    }

    pub(super) fn chat(&mut self, file: &ChatFile) -> io::Result<super::messages::ChatJson> {
        if self.instagram {
            self.decode::<super::messages::ChatJson<super::messages::InstagramMessage>>(
                file.index, file.size,
            )
            .map(|chat| chat.counted())
        } else {
            self.decode(file.index, file.size)
        }
    }

    pub(super) fn profile(&mut self) -> io::Result<Option<Value>> {
        self.profile
            .map(|(index, size)| self.decode(index, size))
            .transpose()
    }

    /// The name on the owner's profile, where the export has one.
    pub(super) fn owner_name(&mut self) -> Option<String> {
        let profile = self.profile().ok()??;
        let name = super::records::text(&profile["profile_v2"]["name"]["full_name"]);
        (!name.is_empty()).then_some(name)
    }

    /// The file a post names, when this ZIP holds it. A web address or a path
    /// that leaves the export names nothing here.
    pub(super) fn member(&mut self, uri: &str) -> Option<Member> {
        let path = uri.strip_prefix("./").unwrap_or(uri);
        if path.is_empty() || !safe_path(path) {
            return None;
        }
        let index = *self.members.get(&format!("{}{path}", self.folder))?;
        let entry = self.zip.by_index_raw(index).ok()?;
        Some(Member {
            index,
            size: entry.size(),
            crc: entry.crc32(),
        })
    }

    /// The path of a file that an encrypted chat names from its own folder.
    pub(super) fn beside(&self, chat: &ChatFile, uri: &str) -> String {
        let folder = &chat.entry[..chat.entry.rfind('/').map_or(0, |at| at + 1)];
        let folder = folder.strip_prefix(self.folder.as_str()).unwrap_or(folder);
        format!("{folder}{}", uri.strip_prefix("./").unwrap_or(uri))
    }

    /// The first bytes of a file, no more than `limit` of them.
    pub(super) fn start(&mut self, member: &Member, limit: u64) -> io::Result<Vec<u8>> {
        let mut bytes = Vec::new();
        self.zip
            .by_index(member.index)?
            .take(limit)
            .read_to_end(&mut bytes)?;
        Ok(bytes)
    }

    fn decode<T: DeserializeOwned>(&mut self, index: usize, size: u64) -> io::Result<T> {
        if size > self.limit.min(self.remaining) {
            return Err(invalid("export file exceeds the read limit"));
        }
        self.remaining -= size;
        decode(&mut self.zip, index, size)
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

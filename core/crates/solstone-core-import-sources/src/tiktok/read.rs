// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::io::{self, Read, Seek};
use std::path::Path;

use jiff::{Timestamp, civil::DateTime, tz::TimeZone};
use serde_json::{Map, Value};
use zip::ZipArchive;

use super::{Activity, Kind, copy, invalid};
use crate::chats::{Chat, Message};
use crate::nofollow_open::open_regular_file;
use crate::zip_names::prove_open_zip;

const LIMIT: u64 = 256 * 1024 * 1024;

#[derive(Default)]
pub(super) struct Export {
    pub profile: Option<String>,
    pub chats: Vec<Chat>,
    pub activity: Vec<Activity>,
    pub assumed_utc: bool,
    pub sections: usize,
    pub fields: usize,
    pub files: usize,
    pub unreadable: usize,
    pub future: usize,
    recognized: bool,
}

fn json(mut input: impl Read) -> io::Result<Value> {
    let mut bytes = Vec::new();
    input.by_ref().take(LIMIT + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > LIMIT {
        return Err(invalid("TikTok JSON exceeds 256 MiB"));
    }
    serde_json::from_slice(bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&bytes))
        .map_err(|_| invalid(copy("json")))
}

fn document(path: &Path) -> io::Result<(Value, usize)> {
    let mut file = open_regular_file(path)?;
    let mut start = [0; 2];
    file.read_exact(&mut start)?;
    file.rewind()?;
    if &start != b"PK" {
        return Ok((json(file)?, 0));
    }
    let zip = ZipArchive::new(file).map_err(invalid)?;
    if zip.len() > 100_000 {
        return Err(invalid("too many files in TikTok ZIP"));
    }
    let (mut zip, names) = prove_open_zip(zip).map_err(invalid)?;
    let mut chosen = None;
    let mut others = 0;
    for (index, name) in names.iter().enumerate() {
        if name.ends_with('/') {
            continue;
        }
        let leaf = name.rsplit('/').next().unwrap_or_default();
        if matches!(
            leaf.to_ascii_lowercase().as_str(),
            "user_data.json" | "user_data_tiktok.json"
        ) {
            if chosen.replace(index).is_some() {
                return Err(invalid(copy("several")));
            }
        } else {
            others += 1;
        }
    }
    let index = chosen.ok_or_else(|| invalid(copy("json")))?;
    let member = zip.by_index(index).map_err(invalid)?;
    Ok((json(member)?, others))
}

type Object = Map<String, Value>;

fn text<'a>(row: &'a Object, names: &[&str]) -> Option<&'a str> {
    names
        .iter()
        .find_map(|key| row.get(*key)?.as_str().filter(|s| !s.trim().is_empty()))
}

fn handle(value: &str) -> String {
    value.trim().trim_start_matches('@').to_lowercase()
}

impl Export {
    fn time(&mut self, row: &Object, latest: Timestamp) -> Option<Timestamp> {
        let raw = text(row, &["Date", "date"])?.trim();
        let at = if let Ok(at) = raw.parse::<Timestamp>() {
            at
        } else {
            let wall = raw.strip_suffix(" UTC").unwrap_or(raw);
            let local = DateTime::strptime("%Y-%m-%d %H:%M:%S", wall).ok()?;
            self.assumed_utc |= wall == raw;
            TimeZone::UTC.to_timestamp(local).ok()?
        };
        if at > latest {
            self.future += 1;
            None
        } else if at.as_second() <= 0 {
            None
        } else {
            Some(at)
        }
    }

    fn row(&mut self, row: &Object, kind: Kind, latest: Timestamp) -> Option<Activity> {
        let at = self.time(row, latest)?;
        let link = text(
            row,
            &[
                "Link",
                "link",
                "VideoLink",
                "Video landing page link",
                "Posted Video Download Link",
                "Original post landing page link",
            ],
        )
        .unwrap_or_default()
        .trim();
        let valid = link.starts_with("https://") || link.starts_with("http://");
        if !valid && kind != Kind::Comment {
            return None;
        }
        let words = if kind == Kind::Comment {
            text(row, &["Comment", "Comment content"])?.to_owned()
        } else {
            let title = text(row, &["Title", "Post title", "PostTitle", "title"]);
            let caption = text(row, &["Caption", "caption"]).filter(|c| Some(*c) != title);
            title
                .into_iter()
                .chain(caption)
                .collect::<Vec<_>>()
                .join("\n")
        };
        self.fields += row
            .keys()
            .filter(|k| {
                !matches!(
                    k.as_str(),
                    "Date"
                        | "date"
                        | "Link"
                        | "link"
                        | "VideoLink"
                        | "Video landing page link"
                        | "Posted Video Download Link"
                        | "Original post landing page link"
                        | "Comment"
                        | "Comment content"
                        | "Title"
                        | "Post title"
                        | "PostTitle"
                        | "title"
                        | "Caption"
                        | "caption"
                )
            })
            .count();
        self.fields += usize::from(!valid && !link.is_empty());
        Some(Activity {
            at,
            kind,
            words,
            link: if valid {
                link.to_owned()
            } else {
                String::new()
            },
        })
    }

    fn thread(&mut self, name: &str, rows: &[Value], latest: Timestamp) -> Chat {
        let mut chat = Chat {
            entry: name.to_owned(),
            ..Chat::default()
        };
        if let Some(peer) = name.strip_prefix("Chat History with ") {
            chat.title = peer.trim_end_matches(':').trim().to_owned();
        }
        for row in rows {
            let future = self.future;
            let message = row.as_object().and_then(|row| {
                let at = self.time(row, latest)?;
                let sender = handle(text(row, &["From"])?);
                if sender.is_empty() {
                    return None;
                }
                let words = text(row, &["Content"])?.to_owned();
                self.fields += row
                    .keys()
                    .filter(|k| !matches!(k.as_str(), "Date" | "date" | "From" | "Content"))
                    .count();
                Some(Message {
                    at: at.as_millisecond(),
                    sender,
                    words,
                    ..Message::default()
                })
            });
            if let Some(msg) = message {
                chat.senders.insert(msg.sender.clone());
                chat.messages.push(msg);
            } else if future == self.future {
                self.unreadable += 1;
            }
        }
        chat.messages.sort_by_key(|m| m.at);
        chat
    }

    fn section(
        &mut self,
        group: &str,
        name: &str,
        data: &Value,
        latest: Timestamp,
    ) -> io::Result<()> {
        let activity = matches!(
            group,
            "Your Activity" | "Activity" | "Likes and Favorites" | "Likes and Favourites"
        );
        let (field, kind) = match (group, name) {
            (
                "Profile And Settings" | "Profile" | "Profile and Settings",
                "Profile Info" | "Profile Information",
            ) => {
                if let Some(map) = data["ProfileMap"].as_object() {
                    if let Some(username) = text(map, &["userName", "UserName", "Username"]) {
                        let owner = handle(username);
                        if self.profile.as_ref().is_some_and(|old| *old != owner) {
                            return Err(invalid(copy("several")));
                        }
                        self.profile = Some(owner);
                    }
                    self.fields += map
                        .len()
                        .saturating_sub(usize::from(self.profile.is_some()));
                    self.fields += data.as_object().map_or(0, |m| m.len() - 1);
                } else {
                    self.sections += 1;
                }
                return Ok(());
            }
            ("Direct Message" | "Direct Messages", "Direct Messages" | "Chat History") => {
                if let Some(chats) = data["ChatHistory"].as_object() {
                    self.recognized = true;
                    self.fields += data.as_object().map_or(0, |m| m.len() - 1);
                    for (name, rows) in chats {
                        if let Some(rows) = rows.as_array() {
                            let chat = self.thread(name, rows, latest);
                            if !chat.messages.is_empty() {
                                self.chats.push(chat);
                            }
                        } else {
                            self.unreadable += 1;
                        }
                    }
                } else {
                    self.sections += 1;
                }
                return Ok(());
            }
            ("Comment" | "Comments", "Comments") => ("CommentsList", Kind::Comment),
            ("Video" | "Posts", "Videos" | "Posts") => ("VideoList", Kind::Post),
            (_, "Watch History" | "Video Browsing History") if activity => {
                ("VideoList", Kind::Watch)
            }
            (_, "Like List") if activity => ("ItemFavoriteList", Kind::Like),
            (_, "Favorite Videos" | "Favourite Videos") if activity => {
                ("FavoriteVideoList", Kind::Favorite)
            }
            (_, "Favorite Sounds") if activity => ("FavoriteSoundList", Kind::Favorite),
            (_, "Favorite Hashtags") if activity => ("FavoriteHashtagList", Kind::Favorite),
            (_, "Favorite Effects") if activity => ("FavoriteEffectsList", Kind::Favorite),
            _ => {
                self.sections += 1;
                return Ok(());
            }
        };
        let Some(rows) = data[field].as_array() else {
            self.sections += 1;
            return Ok(());
        };
        self.recognized = true;
        self.fields += data.as_object().map_or(0, |m| m.len() - 1);
        for row in rows {
            let future = self.future;
            if let Some(record) = row.as_object().and_then(|r| self.row(r, kind, latest)) {
                self.activity.push(record);
            } else if future == self.future {
                self.unreadable += 1;
            }
        }
        Ok(())
    }
}

pub(super) fn read(path: &Path, latest: Timestamp) -> io::Result<Export> {
    let (root, files) = document(path)?;
    let mut export = Export {
        files,
        ..Export::default()
    };
    for (group, sections) in root.as_object().ok_or_else(|| invalid(copy("json")))? {
        if let Some(sections) = sections.as_object().filter(|s| !s.is_empty()) {
            for (name, data) in sections {
                export.section(group, name, data, latest)?;
            }
        } else {
            export.sections += 1;
        }
    }
    if !export.recognized {
        return Err(invalid(copy("json")));
    }
    Ok(export)
}

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Reads Messenger chats from either of Facebook's downloads.

use std::collections::{BTreeMap, HashMap};

use serde::Deserialize;
use serde_json::Value;

use super::Export;
use super::pictures::named;
use super::records::text;
use crate::chats::{Chat, Key, Message, key};

/// Both layouts of a chat file. The main export and the encrypted download name
/// the same things differently.
#[derive(Default, Deserialize)]
#[serde(default)]
pub(super) struct ChatJson<M = MessageJson> {
    participants: Vec<Value>,
    title: Value,
    #[serde(rename = "threadName")]
    thread_name: Value,
    messages: Option<Vec<M>>,
    #[serde(skip)]
    omitted: usize,
}

#[derive(Default, Deserialize)]
#[serde(default)]
pub(super) struct MessageJson {
    sender_name: Value,
    #[serde(rename = "senderName")]
    encrypted_sender: Value,
    timestamp_ms: Value,
    timestamp: Value,
    content: Value,
    text: Value,
    photos: Vec<Value>,
    media: Vec<Value>,
    share: Value,
    is_unsent: Value,
    #[serde(rename = "isUnsent")]
    encrypted_unsent: Value,
}

// Keep the extra fields only for Instagram, where they contribute to
// the review even on messages that also have words.
#[derive(Default, Deserialize)]
pub(super) struct InstagramMessage {
    #[serde(flatten)]
    row: MessageJson,
    #[serde(flatten)]
    extra: BTreeMap<String, Value>,
}

impl ChatJson<InstagramMessage> {
    pub(super) fn counted(self) -> ChatJson {
        let mut omitted = 0;
        let messages = self.messages.map(|rows| {
            rows.into_iter()
                .filter_map(|InstagramMessage { row, extra }| {
                    if first_text([&row.sender_name, &row.encrypted_sender]).is_empty() {
                        omitted += 1;
                        return None;
                    }
                    for (key, value) in extra {
                        match key.as_str() {
                            "is_geoblocked_for_viewer"
                            | "is_unsent_image_by_messenger_kid_parent"
                            | "type" => (),
                            _ if value.is_null() => (),
                            _ => omitted += value.as_array().map_or(1, Vec::len),
                        }
                    }
                    omitted += row
                        .photos
                        .iter()
                        .chain(&row.media)
                        .filter(|v| {
                            let uri = text(&v["uri"]);
                            uri.is_empty() || super::pictures::is_video(&uri)
                        })
                        .count();
                    if !row.share.is_null()
                        && !text(&row.share["link"])
                            .split_once("://")
                            .is_some_and(|(scheme, _)| is_web(scheme))
                    {
                        omitted += 1;
                    }
                    Some(row)
                })
                .collect()
        });
        ChatJson {
            participants: self.participants,
            title: self.title,
            thread_name: self.thread_name,
            messages,
            omitted,
        }
    }
}

impl ChatJson {
    pub fn is_encrypted(&self) -> bool {
        self.messages.is_some()
            && self.thread_name.is_string()
            && !self.participants.is_empty()
            && self.participants.iter().all(Value::is_string)
    }
}

/// A main export's folder ends in the chat's number, or is only that number.
fn thread(folder: &str) -> Option<String> {
    let name = folder.rsplit('/').next()?;
    let id = name.rsplit_once('_').map_or(name, |(_, id)| id);
    (!id.is_empty() && id.bytes().all(|b| b.is_ascii_digit())).then(|| id.to_owned())
}

fn first_text(values: [&Value; 2]) -> String {
    values
        .into_iter()
        .map(text)
        .find(|text| !text.is_empty())
        .unwrap_or_default()
}

/// An address as compared: Facebook may write it with another scheme, or without
/// `www.`, and only the host ignores case.
fn bare(address: &str) -> String {
    let rest = address
        .split_once("://")
        .filter(|(scheme, _)| is_web(scheme))
        .map_or(address, |(_, rest)| rest);
    let (host, path) = rest.split_at(rest.find(['/', '?', '#']).unwrap_or(rest.len()));
    let host = host.to_ascii_lowercase();
    let host = host.strip_prefix("www.").unwrap_or(&host);
    format!("{host}{path}").trim_end_matches('/').to_owned()
}

fn is_web(scheme: &str) -> bool {
    ["http", "https"].contains(&scheme.to_ascii_lowercase().as_str())
}

/// The link a message carries beside its words, unless they already hold that
/// whole address. When that is unclear the link is shown again rather than lost.
fn attached_link(row: &MessageJson, words: &str) -> String {
    let link = text(&row.share["link"]);
    if !link
        .split_once("://")
        .is_some_and(|(scheme, _)| is_web(scheme))
    {
        return String::new();
    }
    let wanted = bare(&link);
    let held = words.split_whitespace().any(|word| {
        let word = word.trim_start_matches('(');
        let ended = word.trim_end_matches(['.', ',', ')', '!', '?']);
        bare(word) == wanted || bare(ended) == wanted
    });
    if held { String::new() } else { link }
}

/// The pictures a message names, each once.
fn pictures(row: &MessageJson, path: &dyn Fn(&str) -> String) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for file in row.photos.iter().chain(&row.media) {
        let uri = text(&file["uri"]);
        if uri.is_empty() {
            continue;
        }
        let uri = path(&uri);
        if named(std::slice::from_ref(&uri)) == 1 && !out.contains(&uri) {
            out.push(uri);
        }
    }
    out
}

/// Messages with words, and those with only pictures.
fn messages(
    rows: Vec<MessageJson>,
    chat: &mut Chat,
    latest: i64,
    path: &dyn Fn(&str) -> String,
) -> (Vec<Message>, Vec<Message>) {
    let mut out = Vec::with_capacity(rows.len());
    let mut pictured = Vec::new();
    for row in rows {
        let sender = first_text([&row.sender_name, &row.encrypted_sender]);
        if !sender.is_empty() {
            chat.senders.insert(sender.clone());
        }
        let mut words = first_text([&row.content, &row.text]);
        let mut link = attached_link(&row, &words);
        if words.is_empty() {
            words = std::mem::take(&mut link);
        }
        let media = pictures(&row, path);
        let at = row
            .timestamp_ms
            .as_i64()
            .or_else(|| row.timestamp.as_i64())
            .filter(|at| (86_400_000..=latest).contains(at));
        if row.is_unsent == true || row.encrypted_unsent == true {
            chat.unsent += 1;
        } else if words.is_empty() && (media.is_empty() || at.is_none()) {
            chat.wordless += 1;
        } else if let Some(at) = at {
            let to = if words.is_empty() {
                &mut pictured
            } else {
                &mut out
            };
            to.push(Message {
                at,
                sender,
                words,
                link,
                media,
                ..Message::default()
            });
        } else {
            chat.undated += 1;
        }
    }
    (out, pictured)
}

/// How many of these messages' pictures are in the ZIP.
fn present<'a>(export: &mut Export, messages: impl IntoIterator<Item = &'a Message>) -> usize {
    messages
        .into_iter()
        .flat_map(|message| &message.media)
        .filter(|uri| export.member(uri).is_some())
        .count()
}

/// One folder can be written twice in an export, once before the chat was
/// encrypted and once after. Keep each message as often as the fuller copy does,
/// with its pictures from the copy that has more of them.
fn join(export: &mut Export, chat: &mut Chat, more: Vec<Message>, pictured: Vec<Message>) {
    let mut held: HashMap<Key, Vec<usize>> = HashMap::new();
    for (at, message) in chat.messages.iter().enumerate().rev() {
        held.entry(key(message)).or_default().push(at);
    }
    for message in more {
        match held.get_mut(&key(&message)).and_then(Vec::pop) {
            Some(at) => {
                let kept = &mut chat.messages[at];
                if present(export, [&message]) > present(export, [&*kept]) {
                    kept.media = message.media;
                }
                if kept.link.is_empty() {
                    kept.link = message.link;
                }
            }
            None => chat.messages.push(message),
        }
    }
    // One copy can hold an album as one message and the other as several, so
    // what was sent at one moment is taken whole from one of them.
    let mut moments: BTreeMap<i64, Vec<Message>> = BTreeMap::new();
    for message in std::mem::take(&mut chat.pictured) {
        moments.entry(message.at).or_default().push(message);
    }
    let mut others: BTreeMap<i64, Vec<Message>> = BTreeMap::new();
    for message in pictured {
        others.entry(message.at).or_default().push(message);
    }
    for (at, other) in others {
        let kept = moments.entry(at).or_default();
        if kept.is_empty() || present(export, &other) > present(export, kept.iter()) {
            *kept = other;
        }
    }
    chat.pictured = moments.into_values().flatten().collect();
}

#[derive(Debug, Default)]
pub(super) struct Chats {
    pub chats: Vec<Chat>,
    /// Files that could not be read, by their path in the export.
    pub unreadable: Vec<String>,
    /// Encrypted chats left alone, because they are not offered.
    pub held: usize,
    pub omitted: usize,
    /// Every picture a main export's message names, with when it was sent, from
    /// both copies of a chat that is there twice.
    pub named: Vec<(i64, String)>,
}

/// Read every chat. `latest` is the last millisecond that can have happened.
/// Without `encrypted`, the chats of the separate download are only counted.
pub(super) fn read(export: &mut Export, latest: i64, encrypted: bool) -> Chats {
    let mut out = Chats::default();
    let mut files: BTreeMap<String, Vec<super::archive::ChatFile>> = BTreeMap::new();
    for file in std::mem::take(&mut export.chats) {
        let place = file.folder.as_ref().unwrap_or(&file.path).clone();
        files.entry(place).or_default().push(file);
    }
    let mut threads: HashMap<String, usize> = HashMap::new();
    for mut parts in files.into_values() {
        parts.sort_by_key(|file| file.part);
        let folder = parts[0].folder.clone();
        if folder.is_none() && !encrypted {
            // Settings files can sit beside the encrypted chats.
            let chat = |file| export.chat(file).map_or(true, |json| json.is_encrypted());
            out.held += usize::from(parts.iter().any(chat));
            continue;
        }
        let mut chat = Chat {
            entry: parts[0].entry.clone(),
            thread: folder.as_deref().and_then(thread),
            encrypted: folder.is_none(),
            ..Chat::default()
        };
        let (mut found, mut pictured) = (Vec::new(), Vec::new());
        for file in parts {
            let Ok(json) = export.chat(&file) else {
                out.unreadable.push(file.path);
                continue;
            };
            // Settings files can sit beside the encrypted chats.
            if chat.encrypted && !json.is_encrypted() {
                continue;
            }
            let Some(rows) = json.messages else {
                out.unreadable.push(file.path);
                continue;
            };
            out.omitted += json.omitted;
            if chat.people.is_empty() {
                chat.title = first_text([&json.title, &json.thread_name]);
                chat.people = json
                    .participants
                    .iter()
                    .map(|person| first_text([person, &person["name"]]))
                    .collect();
            }
            // The encrypted download names a picture from the chat file's folder.
            let encrypted = chat.encrypted;
            let path = |uri: &str| {
                if encrypted {
                    export.beside(&file, uri)
                } else {
                    uri.to_owned()
                }
            };
            let (words, pictures) = messages(rows, &mut chat, latest, &path);
            if !encrypted {
                let sent = words.iter().chain(&pictures);
                out.named
                    .extend(sent.flat_map(|m| m.media.iter().map(|uri| (m.at, uri.clone()))));
            }
            found.extend(words);
            pictured.extend(pictures);
        }
        // Newest first in the export, so same-moment messages turn around too.
        for list in [&mut found, &mut pictured] {
            list.reverse();
            list.sort_by_key(|message| message.at);
        }
        if found.is_empty() && chat.senders.is_empty() {
            continue;
        }
        let place = chat.thread.clone().and_then(|id| threads.get(&id).copied());
        if let Some(place) = place {
            let whole: &mut Chat = &mut out.chats[place];
            join(export, whole, found, pictured);
            whole.messages.sort_by_key(|message| message.at);
            whole.senders.append(&mut chat.senders);
            if whole.people.is_empty() {
                (whole.title, whole.people) = (chat.title, chat.people);
            }
            // The copies hold the same marks, so the fuller count is the count.
            whole.unsent = whole.unsent.max(chat.unsent);
            whole.wordless = whole.wordless.max(chat.wordless);
            whole.undated = whole.undated.max(chat.undated);
        } else {
            chat.messages = found;
            chat.pictured = pictured;
            if let Some(id) = &chat.thread {
                threads.insert(id.clone(), out.chats.len());
            }
            out.chats.push(chat);
        }
    }
    out
}

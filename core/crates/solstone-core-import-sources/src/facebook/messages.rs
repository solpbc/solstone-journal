// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Reads Messenger chats from either of Facebook's downloads.

use std::collections::{BTreeMap, HashMap};

use serde::Deserialize;
use serde_json::Value;

use super::Export;
use super::records::text;
use crate::chats::{Chat, Key, Message, key};

/// Both layouts of a chat file. The main export and the encrypted download name
/// the same things differently.
#[derive(Default, Deserialize)]
#[serde(default)]
pub(super) struct ChatJson {
    participants: Vec<Value>,
    title: Value,
    #[serde(rename = "threadName")]
    thread_name: Value,
    messages: Option<Vec<MessageJson>>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct MessageJson {
    sender_name: Value,
    #[serde(rename = "senderName")]
    encrypted_sender: Value,
    timestamp_ms: Value,
    timestamp: Value,
    content: Value,
    text: Value,
    is_unsent: Value,
    #[serde(rename = "isUnsent")]
    encrypted_unsent: Value,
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

fn messages(rows: Vec<MessageJson>, chat: &mut Chat, latest: i64) -> Vec<Message> {
    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        let sender = first_text([&row.sender_name, &row.encrypted_sender]);
        if !sender.is_empty() {
            chat.senders.insert(sender.clone());
        }
        let words = first_text([&row.content, &row.text]);
        if row.is_unsent == true || row.encrypted_unsent == true {
            chat.unsent += 1;
        } else if words.is_empty() {
            chat.wordless += 1;
        } else {
            match row.timestamp_ms.as_i64().or_else(|| row.timestamp.as_i64()) {
                Some(at) if (86_400_000..=latest).contains(&at) => {
                    out.push(Message {
                        at,
                        sender,
                        words,
                        ..Message::default()
                    });
                }
                _ => chat.undated += 1,
            }
        }
    }
    out
}

/// One folder can be written twice in an export, once before the chat was
/// encrypted and once after. Keep each message as often as the fuller copy does.
fn join(chat: &mut Chat, more: Vec<Message>) {
    let mut held: HashMap<Key, usize> = HashMap::new();
    for message in &chat.messages {
        *held.entry(key(message)).or_default() += 1;
    }
    for message in more {
        match held.get_mut(&key(&message)) {
            Some(count) if *count > 0 => *count -= 1,
            _ => chat.messages.push(message),
        }
    }
}

#[derive(Debug, Default)]
pub(super) struct Chats {
    pub chats: Vec<Chat>,
    /// Files that could not be read, by their path in the export.
    pub unreadable: Vec<String>,
}

/// Read every chat. `latest` is the last millisecond that can have happened.
pub(super) fn read(export: &mut Export, latest: i64) -> Chats {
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
        let mut chat = Chat {
            entry: parts[0].entry.clone(),
            thread: folder.as_deref().and_then(thread),
            encrypted: folder.is_none(),
            ..Chat::default()
        };
        let mut found = Vec::new();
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
            if chat.people.is_empty() {
                chat.title = first_text([&json.title, &json.thread_name]);
                chat.people = json
                    .participants
                    .iter()
                    .map(|person| first_text([person, &person["name"]]))
                    .collect();
            }
            found.extend(messages(rows, &mut chat, latest));
        }
        // Newest first in the export, so same-moment messages turn around too.
        found.reverse();
        found.sort_by_key(|message| message.at);
        if found.is_empty() && chat.senders.is_empty() {
            continue;
        }
        let place = chat.thread.clone().and_then(|id| threads.get(&id).copied());
        if let Some(place) = place {
            let whole: &mut Chat = &mut out.chats[place];
            join(whole, found);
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
            if let Some(id) = &chat.thread {
                threads.insert(id.clone(), out.chats.len());
            }
            out.chats.push(chat);
        }
    }
    out
}

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Reads Messenger chats, and works out which stored chat each one is.
//!
//! An export names people but gives them no ids, and the separate download of
//! encrypted chats gives a chat no id either. So a chat is recognized by what is
//! in it, and where that cannot settle it the owner is asked. Nothing is merged
//! on a guess.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};

use super::Export;
use super::records::text;

/// What an export calls anyone whose account is gone.
const GONE: &str = "Facebook user";
/// How much of a chat is remembered with the owner's answer about it.
const REMEMBERED: usize = 64;
/// Three messages in a row count as the same words only if they say this much.
const RUN_CHARS: usize = 20;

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

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Message {
    /// Milliseconds.
    pub at: i64,
    pub sender: String,
    pub words: String,
}

#[derive(Debug, Default)]
pub(super) struct Chat {
    /// The ZIP name of its first message file.
    pub entry: String,
    /// Facebook's own number for the chat, where the export has one.
    pub thread: Option<String>,
    pub title: String,
    /// As the export lists them, so a name two people share is here twice.
    pub people: Vec<String>,
    pub senders: BTreeSet<String>,
    /// Oldest first, and only those with words and a usable time.
    pub messages: Vec<Message>,
    pub encrypted: bool,
    pub unsent: usize,
    pub wordless: usize,
    pub undated: usize,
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
                    out.push(Message { at, sender, words });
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

/// A digest of words or names. A receipt keeps these, never the text.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(into = "String", try_from = "String")]
pub(super) struct Says(u128);

impl From<Says> for String {
    fn from(says: Says) -> Self {
        format!("{:032x}", says.0)
    }
}

impl TryFrom<String> for Says {
    type Error = std::num::ParseIntError;
    fn try_from(text: String) -> Result<Self, Self::Error> {
        u128::from_str_radix(&text, 16).map(Self)
    }
}

pub(super) fn says(parts: &[&str]) -> Says {
    let mut hash = Sha256::new();
    for part in parts {
        hash.update((part.len() as u64).to_le_bytes());
        hash.update(part);
    }
    let digest = hash.finalize();
    Says(u128::from_be_bytes(
        digest[..16].try_into().expect("sixteen bytes"),
    ))
}

/// Twelve characters that name something in a choice or a stream.
pub(super) fn short(parts: &[&str]) -> String {
    String::from(says(parts))[..12].to_owned()
}

/// A message, whoever sent it: a deleted or renamed account changes the name.
pub(super) type Key = (i64, Says);

pub(super) fn key(message: &Message) -> Key {
    (message.at, says(&[&message.words]))
}

pub(super) fn nobody(name: &str) -> bool {
    name.is_empty() || name == GONE
}

/// The other people in a chat, or nothing when one of them cannot be told
/// from anyone else.
pub(super) fn others(chat: &Chat, owner: &str) -> Option<Says> {
    let names: BTreeSet<&str> = chat
        .people
        .iter()
        .chain(&chat.senders)
        .map(String::as_str)
        .filter(|name| *name != owner)
        .collect();
    (!names.is_empty() && !names.iter().any(|name| nobody(name)))
        .then(|| says(&names.into_iter().collect::<Vec<_>>()))
}

/// A row of the receipt. A chat keeps its links even when it added nothing.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "row", rename_all = "snake_case")]
pub(super) enum Kept {
    Chat {
        /// The stream its messages go to.
        chat: String,
        /// Other streams that hold the same chat.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        with: Vec<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        thread: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        people: Option<Says>,
        /// Set when the owner said which one it is.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        answered: Option<Answered>,
    },
    Message {
        /// Lets the shared commit notice two imports of the same moment, so one
        /// that was interrupted finishes before the other is planned.
        identity: String,
        chat: String,
        at: i64,
        says: Says,
    },
}

/// What a chat held when the owner said which one it is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Answered {
    names: Says,
    first: Vec<Key>,
    /// The names say who it is with, or someone else wrote one of those.
    telling: bool,
    /// The streams of the chats it could have been and is not.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub not: Vec<String>,
}

fn all_names(chat: &Chat) -> Says {
    let mut names: Vec<_> = chat.people.iter().map(String::as_str).collect();
    names.sort_unstable();
    says(&names)
}

impl Answered {
    pub fn new(chat: &Chat, owner: &str, not: Vec<String>) -> Self {
        let first = &chat.messages[..chat.messages.len().min(REMEMBERED)];
        Self {
            names: all_names(chat),
            first: first.iter().map(key).collect(),
            telling: others(chat, owner).is_some()
                || first.iter().any(|message| message.sender != owner),
            not,
        }
    }

    /// Whether an arriving chat is the one answered about. Facebook's number says
    /// so when there is one. The owner's own words can have gone to several
    /// people, so they are enough only when there is nothing else to add.
    fn means(&self, chat: &Chat, counted: &HashMap<Key, (usize, bool)>) -> bool {
        chat.thread.is_none()
            && self.names == all_names(chat)
            && (self.telling || self.first.len() == chat.messages.len())
            && self.first.iter().all(|key| counted.contains_key(key))
    }
}

/// One chat the journal holds, across every stream it was written to.
#[derive(Debug, Default)]
pub(super) struct Stored {
    /// New messages go to the first.
    pub streams: Vec<String>,
    threads: BTreeSet<String>,
    people: BTreeSet<Says>,
    answers: Vec<Answered>,
    /// The numbers it had when the owner said this is the one.
    settled: BTreeSet<String>,
    /// Streams of chats the owner did not pick when they picked this one.
    passed: BTreeSet<String>,
    pub counts: HashMap<Key, usize>,
    /// Sorted.
    pub times: Vec<i64>,
}

#[derive(Debug, Default)]
pub(super) struct Journal {
    pub chats: Vec<Stored>,
    moments: HashMap<i64, Vec<(usize, Says)>>,
    runs: HashMap<[Says; 3], BTreeSet<usize>>,
}

fn root(parents: &mut HashMap<String, String>, stream: &str) -> String {
    let mut at = stream.to_owned();
    while let Some(up) = parents.get(&at).filter(|up| **up != at) {
        at = up.clone();
    }
    parents.insert(stream.to_owned(), at.clone());
    at
}

impl Journal {
    pub fn new(rows: &[Kept]) -> Self {
        let mut parents = HashMap::new();
        let mut order: Vec<&str> = Vec::new();
        let mut seen = HashSet::new();
        for row in rows {
            let (chat, with) = match row {
                Kept::Chat { chat, with, .. } => (chat, with.as_slice()),
                Kept::Message { chat, .. } => (chat, &[][..]),
            };
            for stream in std::iter::once(chat).chain(with) {
                if seen.insert(stream.as_str()) {
                    order.push(stream);
                }
                let (up, down) = (root(&mut parents, chat), root(&mut parents, stream));
                parents.insert(down, up);
            }
        }
        let mut chats: Vec<Stored> = Vec::new();
        let mut place = HashMap::new();
        for stream in order {
            let at = *place.entry(root(&mut parents, stream)).or_insert_with(|| {
                chats.push(Stored::default());
                chats.len() - 1
            });
            chats[at].streams.push(stream.to_owned());
        }
        let mut messages: Vec<Vec<Key>> = vec![Vec::new(); chats.len()];
        for row in rows {
            match row {
                Kept::Chat {
                    chat,
                    thread,
                    people,
                    answered,
                    ..
                } => {
                    let stored = &mut chats[place[&root(&mut parents, chat)]];
                    stored.threads.extend(thread.clone());
                    stored.people.extend(*people);
                    if let Some(answer) = answered {
                        stored.settled.extend(thread.clone());
                        stored.passed.extend(answer.not.iter().cloned());
                        stored.answers.push(answer.clone());
                    }
                }
                Kept::Message { chat, at, says, .. } => {
                    messages[place[&root(&mut parents, chat)]].push((*at, *says));
                }
            }
        }
        let mut moments: HashMap<i64, Vec<(usize, Says)>> = HashMap::new();
        let mut runs: HashMap<[Says; 3], BTreeSet<usize>> = HashMap::new();
        for (at, mut held) in messages.into_iter().enumerate() {
            held.sort_by_key(|(time, _)| *time);
            for run in held.windows(3) {
                runs.entry([run[0].1, run[1].1, run[2].1])
                    .or_default()
                    .insert(at);
            }
            for message in held {
                let count = chats[at].counts.entry(message).or_default();
                *count += 1;
                if *count == 1 {
                    moments.entry(message.0).or_default().push((at, message.1));
                }
                chats[at].times.push(message.0);
            }
        }
        Self {
            chats,
            moments,
            runs,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Match {
    /// Usually one. More when the journal holds the chat in pieces.
    Same(Vec<usize>),
    /// It could be any one of these, likeliest first, or another chat.
    Held(Vec<usize>),
    New,
}

/// What the journal holds of an arriving chat. Which chat it is and which of its
/// messages are already in the journal are separate questions: only certainty or
/// the owner links two chats, but a message held anywhere is not written again.
#[derive(Debug)]
pub(super) struct Found {
    pub is: Match,
    /// The other people in it, when they can be told apart.
    names: Option<Says>,
    /// Stored chats holding words that someone else wrote here and nowhere else,
    /// and whether they hold enough to be this chat under another name.
    pieces: Vec<(usize, bool)>,
}

impl Found {
    /// How many of each of the chat's messages the journal holds, once the chat
    /// is known to be the ones in `link`.
    pub fn held(&self, journal: &Journal, chat: &Chat, link: &[usize]) -> HashMap<Key, usize> {
        let mut held: HashMap<Key, usize> = HashMap::new();
        for at in link {
            for (key, count) in &journal.chats[*at].counts {
                *held.entry(*key).or_default() += count;
            }
        }
        let people: BTreeSet<&Says> = link
            .iter()
            .flat_map(|at| &journal.chats[*at].people)
            .chain(&self.names)
            .collect();
        for (at, enough) in &self.pieces {
            let piece = &journal.chats[*at];
            // One message to two groups belongs in both.
            let others = !people.is_empty()
                && !piece.people.is_empty()
                && !piece.people.iter().any(|names| people.contains(names));
            if link.contains(at) || (others && !enough) {
                continue;
            }
            for key in chat.messages.iter().map(key) {
                if let Some(count) = piece.counts.get(&key) {
                    let held = held.entry(key).or_default();
                    *held = (*held).max(*count);
                }
            }
        }
        held
    }
}

#[derive(Default)]
struct Tally {
    found: usize,
    evidence: usize,
    /// The same moment with other words, or the same words at other moments.
    near: bool,
}

/// Which stored chat each arriving chat is. They are judged together, because
/// words sent to several chats say nothing about which one this is.
pub(super) fn recognize(journal: &Journal, chats: &[&Chat], owner: &str) -> Vec<Found> {
    let counted: Vec<HashMap<Key, (usize, bool)>> = chats
        .iter()
        .map(|chat| {
            let mut counts: HashMap<Key, (usize, bool)> = HashMap::new();
            for message in &chat.messages {
                let entry = counts.entry(key(message)).or_default();
                entry.0 += 1;
                entry.1 |= message.sender != owner;
            }
            counts
        })
        .collect();
    let mut places: HashMap<Key, usize> = HashMap::new();
    for key in counted.iter().flat_map(HashMap::keys) {
        *places.entry(*key).or_default() += 1;
    }
    let mut remembered: Vec<BTreeSet<usize>> = vec![BTreeSet::new(); chats.len()];
    for (at, stored) in journal.chats.iter().enumerate() {
        for answer in &stored.answers {
            let meant: Vec<usize> = (0..chats.len())
                .filter(|chat| answer.means(chats[*chat], &counted[*chat]))
                .collect();
            if let [chat] = meant.as_slice() {
                remembered[*chat].insert(at);
            }
        }
    }
    chats
        .iter()
        .zip(&counted)
        .zip(remembered)
        .map(|((chat, counts), remembered)| {
            let tallies = tally(journal, chat, counts, &places);
            judge(journal, chat, &tallies, remembered, others(chat, owner))
        })
        .collect()
}

fn judge(
    journal: &Journal,
    chat: &Chat,
    tallies: &HashMap<usize, Tally>,
    remembered: BTreeSet<usize>,
    names: Option<Says>,
) -> Found {
    // What the owner has said this chat is.
    let mut told = remembered.clone();
    let mut same = remembered;
    let mut held = BTreeSet::new();
    let mut pieces = Vec::new();
    // Chats with this one's number and none of its messages.
    let (mut said, mut earlier) = (Vec::new(), Vec::new());
    let mut numbered = false;
    for (at, stored) in journal.chats.iter().enumerate() {
        let equal = chat
            .thread
            .as_ref()
            .is_some_and(|id| stored.threads.contains(id));
        let none = Tally::default();
        let seen = match tallies.get(&at) {
            Some(seen) => seen,
            None if equal => &none,
            None => continue,
        };
        let (shared, inside) = span(chat, stored);
        let whole = seen.found == stored.times.len();
        let enough =
            (seen.evidence >= 3 && 2 * seen.found >= inside) || (whole && seen.evidence > 0);
        let known = names.is_some_and(|names| stored.people.contains(&names));
        if seen.evidence > 0 || (whole && known) {
            pieces.push((at, enough));
        }
        if equal {
            let settled = chat
                .thread
                .as_ref()
                .is_some_and(|id| stored.settled.contains(id));
            if seen.found > 0 {
                numbered = true;
                same.insert(at);
                if settled {
                    told.insert(at);
                }
            } else if settled {
                said.push(at);
            } else if !shared {
                earlier.push(at);
            } else {
                held.insert(at);
            }
        } else if chat.thread.is_some() && !stored.threads.is_empty() {
            if seen.evidence > 0 || (whole && seen.found > 0) {
                held.insert(at);
            }
        } else if enough && known {
            same.insert(at);
        } else if seen.found > 0 || seen.near {
            held.insert(at);
        }
    }
    if !numbered {
        told.extend(&said);
        same.extend(if said.is_empty() { earlier } else { said });
    }

    // The owner's answer also says which chats this is not.
    let passed = |a: &usize, b: &usize| {
        let b = &journal.chats[*b].streams;
        b.iter().any(|b| journal.chats[*a].passed.contains(b))
    };
    let all = same.clone();
    same.retain(|at| !told.iter().any(|told| told != at && passed(told, at)));
    let differ = |a: &usize, b: &usize| {
        let (one, other) = (&journal.chats[*a].threads, &journal.chats[*b].threads);
        passed(a, b) || (!one.is_empty() && !other.is_empty() && one.is_disjoint(other))
    };
    let certain = !same.is_empty() && !same.iter().any(|a| same.iter().any(|b| differ(a, b)));
    let is = if certain {
        Match::Same(same.into_iter().collect())
    } else {
        held.extend(all);
        let mut held: Vec<usize> = held.into_iter().collect();
        held.sort_by_key(|at| {
            let seen = tallies.get(at);
            std::cmp::Reverse(seen.map_or((0, 0), |seen| (seen.evidence, seen.found)))
        });
        if held.is_empty() {
            Match::New
        } else {
            Match::Held(held)
        }
    };
    Found { is, names, pieces }
}

fn tally(
    journal: &Journal,
    chat: &Chat,
    counts: &HashMap<Key, (usize, bool)>,
    places: &HashMap<Key, usize>,
) -> HashMap<usize, Tally> {
    let mut out: HashMap<usize, Tally> = HashMap::new();
    for (key, (count, by_another)) in counts {
        let Some(there) = journal.moments.get(&key.0) else {
            continue;
        };
        let agreeing = there.iter().filter(|(_, says)| *says == key.1).count();
        for (at, says) in there {
            let seen = out.entry(*at).or_default();
            if *says == key.1 {
                seen.found += (*count).min(journal.chats[*at].counts[key]);
                seen.evidence += usize::from(*by_another && agreeing == 1 && places[key] == 1);
            } else {
                seen.near = true;
            }
        }
    }
    for run in chat.messages.windows(3) {
        if run.iter().map(|m| m.words.chars().count()).sum::<usize>() < RUN_CHARS {
            continue;
        }
        let said = [0, 1, 2].map(|at| key(&run[at]).1);
        for at in journal.runs.get(&said).into_iter().flatten() {
            out.entry(*at).or_default().near = true;
        }
    }
    out
}

/// Whether two chats share any stretch of time, and how many stored messages
/// are inside it.
fn span(chat: &Chat, stored: &Stored) -> (bool, usize) {
    let (Some(first), Some(last)) = (chat.messages.first(), chat.messages.last()) else {
        return (false, 0);
    };
    let (Some(stored_first), Some(stored_last)) = (stored.times.first(), stored.times.last())
    else {
        return (false, 0);
    };
    let from = first.at.max(*stored_first);
    let through = last.at.min(*stored_last);
    if from > through {
        return (false, 0);
    }
    let inside = stored.times.partition_point(|at| *at <= through)
        - stored.times.partition_point(|at| *at < from);
    (true, inside)
}

/// What a recognized chat adds.
#[derive(Debug, Default)]
pub(super) struct Added {
    pub new: Vec<Message>,
    pub already: usize,
    pub edited: usize,
}

/// Leave out what is held, comparing counts, so two people sending one word in
/// the same moment both stay. At one moment a leftover pairs with a held message
/// as an edit of it.
pub(super) fn add_new(chat: &Chat, held: &HashMap<Key, usize>) -> Added {
    let mut moments: BTreeMap<i64, Vec<&Message>> = BTreeMap::new();
    for message in &chat.messages {
        moments.entry(message.at).or_default().push(message);
    }
    let mut left_at: HashMap<i64, usize> = HashMap::new();
    for ((at, _), count) in held {
        *left_at.entry(*at).or_default() += count;
    }
    let mut out = Added::default();
    for (at, messages) in moments {
        let mut used: HashMap<Key, usize> = HashMap::new();
        let mut left = Vec::new();
        for message in messages {
            let key = key(message);
            let used = used.entry(key).or_default();
            if *used < held.get(&key).copied().unwrap_or(0) {
                *used += 1;
                out.already += 1;
            } else {
                left.push(message.clone());
            }
        }
        let matched: usize = used.values().sum();
        let edits = (left_at.get(&at).copied().unwrap_or(0) - matched).min(left.len());
        out.edited += edits;
        out.new.extend(left.into_iter().skip(edits));
    }
    out
}

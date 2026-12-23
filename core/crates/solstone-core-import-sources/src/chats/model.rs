// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What a chat is, and which stored chat an arriving one is.
//!
//! Messenger names people but gives them no ids, and its separate download of
//! encrypted chats gives a chat no id either. So a chat is recognized by what is
//! in it, and where that cannot settle it the owner is asked. LinkedIn gives ids
//! that nobody has promised will stay the same; [`super::ids`] reads those.
//! Nothing is merged on a guess.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::Judge;
use crate::facebook::pictures::{Counts, Usable};

/// What exports call anyone whose account is gone.
const GONE: [&str; 2] = ["Facebook user", "LinkedIn Member"];
/// How much of a chat is remembered with the owner's answer about it.
const REMEMBERED: usize = 64;
/// Three messages in a row count as the same words only if they say this much.
const RUN_CHARS: usize = 20;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Message {
    /// Milliseconds.
    pub at: i64,
    pub sender: String,
    pub words: String,
    /// Shown above the words, and no part of what makes a message the same.
    pub subject: String,
    /// Shown below the words, when they do not hold it. No part of what makes a
    /// message the same: a separate copy of the chat may leave it out.
    pub link: String,
    /// It went with an invitation, and LinkedIn may show it again in the chat.
    pub note: bool,
    /// The pictures sent with it, by their paths in the export.
    pub media: Vec<String>,
    /// Those that can be brought in, and how many cannot. Empty until the owner
    /// has chosen pictures in chats.
    pub pictures: Vec<Usable>,
    pub lost: Counts,
}

impl Message {
    pub fn named(&self) -> usize {
        self.pictures.len() + self.lost.missing + self.lost.unusable
    }
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Chat {
    /// What tells it from every other chat in one export, and is the same when
    /// the export is read again: for Messenger, its first file's ZIP name.
    pub entry: String,
    /// Facebook's own number for the chat, where the export has one.
    pub thread: Option<String>,
    pub title: String,
    /// As the export lists them, so a name two people share is here twice.
    pub people: Vec<String>,
    pub senders: BTreeSet<String>,
    /// Oldest first, and only those with words and a usable time.
    pub messages: Vec<Message>,
    /// Those with only pictures, oldest first. They say nothing about which chat
    /// this is.
    pub pictured: Vec<Message>,
    pub encrypted: bool,
    pub unsent: usize,
    pub wordless: usize,
    pub undated: usize,
    /// LinkedIn's own ids for the chat, as marks only this journal can make.
    pub ids: BTreeSet<String>,
    /// The one other person in it, as such a mark.
    pub person: Option<String>,
    /// It has had two or more other people in it.
    pub group: bool,
    /// Lists of names, as marks, that could be one person or several.
    pub unsure: BTreeSet<String>,
    /// The other people by their marks, when `salt` is set.
    pub who: Option<Says>,
    /// Mixed into a digest of a name. Empty for Messenger.
    pub salt: String,
}

/// A digest of words or names. A receipt keeps these, never the text.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(into = "String", try_from = "String")]
pub(crate) struct Says(u128);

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

pub(crate) fn says(parts: &[&str]) -> Says {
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
pub(crate) fn short(parts: &[&str]) -> String {
    String::from(says(parts))[..12].to_owned()
}

/// A message, whoever sent it: a deleted or renamed account changes the name.
pub(crate) type Key = (i64, Says);

pub(crate) fn key(message: &Message) -> Key {
    (message.at, says(&[&message.words]))
}

pub(crate) fn nobody(name: &str) -> bool {
    name.is_empty() || GONE.contains(&name)
}

/// The other people in a chat, or nothing when one of them cannot be told
/// from anyone else.
pub(crate) fn others(chat: &Chat, owner: &str) -> Option<Says> {
    if !chat.salt.is_empty() {
        return chat.who;
    }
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
pub(crate) enum Kept {
    Chat {
        /// The stream its messages go to.
        chat: String,
        /// Other streams that hold the same chat.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        with: Vec<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        thread: Option<String>,
        #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
        ids: BTreeSet<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        person: Option<String>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        group: bool,
        #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
        unsure: BTreeSet<String>,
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
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        note: bool,
        /// The owner wrote it. Kept only for chats that can hold notes.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        mine: bool,
    },
    /// Pictures were brought in from this moment of the chat.
    Pictures {
        identity: String,
        chat: String,
        at: i64,
    },
}

/// What a chat held when the owner said which one it is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Answered {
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
    if !chat.salt.is_empty() {
        names.insert(0, &chat.salt);
    }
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
            && chat.ids.is_empty()
            && chat.person.is_none()
            && self.names == all_names(chat)
            && (self.telling || self.first.len() == chat.messages.len())
            && self.first.iter().all(|key| counted.contains_key(key))
    }
}

/// One chat the journal holds, across every stream it was written to.
#[derive(Debug, Default)]
pub(crate) struct Stored {
    /// New messages go to the first.
    pub streams: Vec<String>,
    threads: BTreeSet<String>,
    pub ids: BTreeSet<String>,
    pub persons: BTreeSet<String>,
    pub group: bool,
    pub unsure: BTreeSet<String>,
    pub people: BTreeSet<Says>,
    answers: Vec<Answered>,
    /// The numbers it had when the owner said this is the one.
    pub settled: BTreeSet<String>,
    /// Streams of chats the owner did not pick when they picked this one.
    pub passed: BTreeSet<String>,
    pub counts: HashMap<Key, usize>,
    /// Sorted.
    pub times: Vec<i64>,
    /// When each thing the owner wrote was sent, apart from notes.
    pub mine: HashMap<Says, Vec<i64>>,
    pub notes: HashMap<Says, Vec<i64>>,
}

#[derive(Debug, Default)]
pub(crate) struct Journal {
    pub chats: Vec<Stored>,
    moments: HashMap<i64, Vec<(usize, Says)>>,
    runs: HashMap<[Says; 3], BTreeSet<usize>>,
    /// The moments pictures were brought in from, whichever chat they were in.
    pub pictured: HashSet<i64>,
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
    /// Whether the owner said two stored chats are not the same one.
    pub fn apart(&self, a: usize, b: usize) -> bool {
        let passed = |a: usize, b: usize| {
            let there = &self.chats[b].streams;
            there.iter().any(|b| self.chats[a].passed.contains(b))
        };
        a != b && (passed(a, b) || passed(b, a))
    }

    pub fn new(rows: &[Kept]) -> Self {
        let mut parents = HashMap::new();
        let mut order: Vec<&str> = Vec::new();
        let mut seen = HashSet::new();
        for row in rows {
            let (chat, with) = match row {
                Kept::Chat { chat, with, .. } => (chat, with.as_slice()),
                Kept::Message { chat, .. } | Kept::Pictures { chat, .. } => (chat, &[][..]),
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
        let mut pictured = HashSet::new();
        for row in rows {
            match row {
                Kept::Chat {
                    chat,
                    thread,
                    ids,
                    person,
                    group,
                    unsure,
                    people,
                    answered,
                    ..
                } => {
                    let stored = &mut chats[place[&root(&mut parents, chat)]];
                    stored.threads.extend(thread.clone());
                    stored.ids.extend(ids.iter().cloned());
                    stored.persons.extend(person.clone());
                    stored.group |= group;
                    stored.unsure.extend(unsure.iter().cloned());
                    stored.people.extend(*people);
                    if let Some(answer) = answered {
                        stored.settled.extend(thread.clone());
                        // The person alone says little once the chat has an id.
                        if ids.is_empty() {
                            stored.settled.extend(person.clone());
                        } else {
                            stored.settled.extend(ids.iter().cloned());
                        }
                        stored.passed.extend(answer.not.iter().cloned());
                        stored.answers.push(answer.clone());
                    }
                }
                Kept::Message {
                    chat,
                    at,
                    says,
                    note,
                    mine,
                    ..
                } => {
                    let place = place[&root(&mut parents, chat)];
                    messages[place].push((*at, *says));
                    let stored = &mut chats[place];
                    if *note {
                        stored.notes.entry(*says).or_default().push(*at);
                    } else if *mine {
                        stored.mine.entry(*says).or_default().push(*at);
                    }
                }
                Kept::Pictures { at, .. } => {
                    pictured.insert(*at);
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
            pictured,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Match {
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
pub(crate) struct Found {
    pub is: Match,
    /// The other people in it, when they can be told apart.
    pub names: Option<Says>,
    /// Stored chats holding words that someone else wrote here and nowhere else,
    /// and whether they hold enough to be this chat under another name.
    pub pieces: Vec<(usize, bool)>,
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
pub(crate) struct Tally {
    pub found: usize,
    pub evidence: usize,
    /// The same moment with other words, or the same words at other moments.
    near: bool,
}

/// Which stored chat each arriving chat is. They are judged together, because
/// words sent to several chats say nothing about which one this is.
pub(crate) fn recognize(
    journal: &Journal,
    chats: &[&Chat],
    owner: &str,
    judge: Judge,
) -> Vec<Found> {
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
            judge(
                journal,
                chat,
                &tallies,
                remembered,
                others(chat, owner),
                owner,
            )
        })
        .collect()
}

/// For chats whose export gives a number at best, and people only by name.
pub(crate) fn by_words(
    journal: &Journal,
    chat: &Chat,
    tallies: &HashMap<usize, Tally>,
    remembered: BTreeSet<usize>,
    names: Option<Says>,
    _owner: &str,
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
pub(crate) fn span(chat: &Chat, stored: &Stored) -> (bool, usize) {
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
pub(crate) struct Added {
    pub new: Vec<Message>,
    pub already: usize,
    pub edited: usize,
}

/// How much the owner (true) and everyone else hold in some stored chats.
#[derive(Default)]
pub(crate) struct Sides {
    pub held: HashMap<(Key, bool), usize>,
    /// By moment alone, without notes: their times are whole minutes.
    pub at: HashMap<(i64, bool), usize>,
}

impl Sides {
    fn add_new(
        &self,
        at: i64,
        messages: Vec<&Message>,
        held: &HashMap<Key, usize>,
        owner: &str,
        out: &mut Added,
    ) {
        let mut used: HashMap<(Key, bool), usize> = HashMap::new();
        let mut matched = [0, 0];
        let mut left = Vec::new();
        for message in messages {
            let (key, mine) = (key(message), message.sender == owner);
            let count = |map: &HashMap<(Key, bool), usize>, mine| {
                map.get(&(key, mine)).copied().unwrap_or(0)
            };
            // What the other side is known to have written is not this one's.
            let theirs = count(&used, !mine).max(count(&self.held, !mine));
            if count(&used, mine) + theirs < held.get(&key).copied().unwrap_or(0) {
                *used.entry((key, mine)).or_default() += 1;
                matched[usize::from(mine)] += 1;
                out.already += 1;
            } else {
                left.push(message);
            }
        }
        // A later export can show the same person's rows as someone else's, after a
        // new name or a different answer. A copy nobody claimed is still a copy.
        left.retain(|message| {
            let (key, mine) = (key(message), message.sender == owner);
            let claimed: usize = [true, false]
                .iter()
                .filter_map(|side| used.get(&(key, *side)))
                .sum();
            let copy = claimed < held.get(&key).copied().unwrap_or(0);
            if copy {
                *used.entry((key, mine)).or_default() += 1;
                matched[usize::from(!mine)] += 1;
                out.already += 1;
            }
            !copy
        });
        for message in left {
            let mine = message.sender == owner;
            let matched = &mut matched[usize::from(mine)];
            if !message.note && *matched < self.at.get(&(at, mine)).copied().unwrap_or(0) {
                *matched += 1;
                out.edited += 1;
            } else {
                out.new.push(message.clone());
            }
        }
    }
}

/// Leave out what is held, comparing counts, so two people sending one word in
/// the same moment both stay. At one moment a leftover pairs with a held message
/// as an edit of it.
///
/// `sides` says who wrote what is held, for a source whose moments are whole
/// seconds: there a repeat, or an edit, is by whoever wrote the first one.
pub(crate) fn add_new(
    chat: &Chat,
    held: &HashMap<Key, usize>,
    owner: &str,
    sides: Option<&Sides>,
) -> Added {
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
        if let Some(sides) = sides {
            sides.add_new(at, messages, held, owner, &mut out);
            continue;
        }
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

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Gathers one export's message rows and invitation notes into chats, and works
//! out which side of each is the owner's.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::io;

use solstone_core_entity::linkedin::{Key, plain_link};
use solstone_core_format::content::segment_items::LINKEDIN_CHAT_PREFIX;

use super::MESSAGES;
use super::body::plain;
use super::records::time;
use super::table::{Row, Table};
use crate::chats::{
    Chat, Journal, Kept, Message, Place, Reach, Rules, by_ids, called, holds_note, is_copy, nobody,
    owner, reach, says, write_chats,
};
use crate::takeout::plan::ProductPlan;

pub(super) const CHATS: Rules = Rules {
    product: MESSAGES,
    prefix: LINKEDIN_CHAT_PREFIX,
    judge: by_ids,
    ids: true,
    own: Some((
        "linkedin",
        &[
            "chats",
            "messagedrafts",
            "namelessnotes",
            "newchats",
            "reach",
            "twoyou",
            "unplacedmessages",
        ],
    )),
};

/// Stands for the owner once a row is known to be theirs, so no name that anyone
/// else uses can be taken for it.
const OWNER: &str = "\u{1}";

/// Milliseconds. An export writes a missing time as the first day of 1970.
const EARLIEST: i64 = 86_400_000;

/// One row of the message file.
#[derive(Clone, Debug, Default)]
pub(super) struct Line {
    conversation: String,
    title: String,
    sender: String,
    link: String,
    to: String,
    to_links: Vec<String>,
    /// Milliseconds, when the export gives a time that can be read.
    at: Option<i64>,
    subject: String,
    words: String,
}

/// One row of the invitation file, with the owner on one side of it.
#[derive(Clone, Debug)]
pub(super) struct Invitation {
    mine: Side,
    other: Side,
    at: Option<i64>,
    /// What the owner wrote with it.
    note: String,
}

#[derive(Clone, Debug, Default)]
struct Side {
    name: String,
    link: String,
}

#[derive(Debug, Default)]
pub(super) struct Mail {
    lines: Vec<Line>,
    drafts: usize,
    pub invitations: Vec<Invitation>,
    /// The owner's name in their profile.
    pub profile: String,
    /// What else the export calls people, by their links.
    pub names: BTreeMap<String, BTreeSet<String>>,
}

fn yes(text: &str) -> bool {
    matches!(text.to_ascii_lowercase().as_str(), "yes" | "true" | "1")
}

impl Mail {
    pub fn read_messages(&mut self, table: &Table) {
        for row in table.rows() {
            if yes(row.get("is message draft")) || yes(row.get("is conversation draft")) {
                self.drafts += 1;
                continue;
            }
            let line = message(&row);
            self.name(&line.link, &line.sender);
            self.lines.push(line);
        }
    }

    /// Returns how many notes were left out because the row does not say who
    /// sent them.
    pub fn read_invitations(&mut self, table: &Table) -> usize {
        let mut lost = 0;
        for row in table.rows() {
            let from = Side {
                name: row.get("from").to_owned(),
                link: plain_link(row.get("inviterprofileurl")),
            };
            let to = Side {
                name: row.get("to").to_owned(),
                link: plain_link(row.get("inviteeprofileurl")),
            };
            let outgoing = match row.get("direction").to_ascii_uppercase().as_str() {
                "OUTGOING" => true,
                "INCOMING" => false,
                _ => {
                    lost += usize::from(!row.get("message").is_empty());
                    continue;
                }
            };
            let (mine, other) = if outgoing { (from, to) } else { (to, from) };
            self.name(&other.link, &other.name);
            self.invitations.push(Invitation {
                mine,
                other,
                at: time(row.get("sent at")).map(|at| at * 1000),
                note: if outgoing {
                    plain(row.get("message"))
                } else {
                    String::new()
                },
            });
        }
        lost
    }

    pub fn name(&mut self, link: &str, name: &str) {
        if !link.is_empty() && !nobody(name) {
            self.names
                .entry(link.to_owned())
                .or_default()
                .insert(name.to_owned());
        }
    }

    fn is_empty(&self) -> bool {
        self.lines.is_empty() && self.invitations.iter().all(|one| one.note.is_empty())
    }

    /// When each message was sent, and each note.
    pub fn times(&self, latest: i64) -> impl Iterator<Item = i64> + '_ {
        let notes = self.invitations.iter().filter(|one| !one.note.is_empty());
        self.lines
            .iter()
            .filter_map(|line| line.at)
            .chain(notes.filter_map(|one| one.at))
            .filter(move |at| (EARLIEST..=latest).contains(at))
    }
}

fn message(row: &Row) -> Line {
    Line {
        conversation: row.get("conversation id").to_owned(),
        title: row.get("conversation title").to_owned(),
        sender: row.get("from").to_owned(),
        link: plain_link(row.get("sender profile url")),
        to: row.get("to").to_owned(),
        to_links: row
            .get("recipient profile urls")
            .split(|c: char| matches!(c, ',' | ';') || c.is_whitespace())
            .map(plain_link)
            .filter(|link| !link.is_empty())
            .collect(),
        at: time(row.get("date")).map(|at| at * 1000),
        subject: row.get("subject").to_owned(),
        words: plain(row.get("content")),
    }
}

/// Who the owner is: the addresses that are surely theirs, and their name.
#[derive(Debug, Default)]
struct Me {
    links: BTreeSet<String>,
    name: String,
    /// Addresses used under that name, when no address is surely theirs. More
    /// than one can be someone else of the same name.
    likely: BTreeSet<String>,
}

impl Me {
    fn named(&self, name: &str) -> bool {
        !self.name.is_empty() && name == self.name
    }

    /// The addresses in a chat that could be the owner's.
    fn within<'a>(&self, lines: &[&'a Line]) -> BTreeSet<&'a str> {
        lines
            .iter()
            .flat_map(|line| {
                let named = self.named(&line.sender) && !line.link.is_empty();
                line.to_links
                    .iter()
                    .chain(std::iter::once(&line.link))
                    .map(String::as_str)
                    .filter(move |link| {
                        self.links.contains(*link)
                            || self.likely.contains(*link)
                            || (named && *link == line.link)
                    })
            })
            .collect()
    }
}

/// Ask who the owner is only when neither their invitations nor their profile
/// says. `None` until they answer.
fn who(mail: &Mail, key: &Key, at: &Place<'_>, lead: &mut ProductPlan) -> io::Result<Option<Me>> {
    let sides = || mail.invitations.iter().map(|one| &one.mine);
    let mut me = Me {
        links: sides()
            .map(|side| side.link.clone())
            .filter(|link| !link.is_empty())
            .collect(),
        name: mail.profile.clone(),
        ..Me::default()
    };
    if me.name.is_empty() {
        me.name = sides()
            .map(|side| side.name.clone())
            .find(|name| !nobody(name))
            .unwrap_or_default();
    }
    let likely = |me: Me| {
        let mut likely = BTreeSet::new();
        if me.links.is_empty() && !me.name.is_empty() {
            let named = mail.lines.iter().filter(|line| line.sender == me.name);
            likely.extend(named.map(|line| line.link.clone()));
            likely.remove("");
        }
        Me { likely, ..me }
    };
    let lines: Vec<&Line> = mail.lines.iter().collect();
    let found = !me.within(&lines).is_empty() || lines.iter().any(|line| me.named(&line.sender));
    if found || lines.is_empty() {
        if found && !me.name.is_empty() {
            lead.asides.push(CHATS.detail("yourname", &me.name));
        }
        return Ok(Some(likely(me)));
    }
    let mut chats: BTreeMap<&str, Chat> = BTreeMap::new();
    for line in lines {
        let chat = chats.entry(&line.conversation).or_insert_with(|| Chat {
            salt: key.hash(&["chats"]),
            ..Chat::default()
        });
        if !line.sender.is_empty() {
            chat.senders.insert(line.sender.clone());
        }
    }
    let chats: Vec<Chat> = chats.into_values().collect();
    let name = owner(&CHATS, lead, at.selection, &chats, None)?;
    Ok(name.map(|name| likely(Me { name, ..me })))
}

/// Rows of one conversation, read.
struct Talk<'a> {
    chat: Chat,
    /// The one other person's address, when there is surely only one.
    person: Option<&'a str>,
    /// The one address it shows, though there may be someone else.
    only: Option<&'a str>,
    /// What the export calls them.
    names: BTreeSet<String>,
    /// The stored chat that holds its conversation id.
    place: Option<usize>,
    rows: usize,
    wrote: bool,
}

/// Who else is in a conversation, as far as the export says.
#[derive(Default)]
struct Others<'a> {
    /// The one other person's address, when there is surely only one.
    person: Option<&'a str>,
    /// The one address it shows, though there may be someone else.
    only: Option<&'a str>,
    names: BTreeSet<String>,
    group: bool,
    /// Lists of names that could be one person or several.
    unsure: BTreeSet<String>,
}

fn alone<'a>(
    lines: &[&'a Line],
    mine: &BTreeSet<&str>,
    me: &Me,
    names: &BTreeMap<String, BTreeSet<String>>,
) -> Others<'a> {
    let links: BTreeSet<&str> = lines
        .iter()
        .flat_map(|line| line.to_links.iter().chain(std::iter::once(&line.link)))
        .map(String::as_str)
        .filter(|link| !link.is_empty() && !mine.contains(link))
        .collect();
    let titled = lines.iter().any(|line| !line.title.is_empty());
    // Someone here has no address: they are another person.
    let mine: BTreeSet<&str> = mine
        .iter()
        .filter_map(|link| names.get(*link))
        .flatten()
        .map(String::as_str)
        .collect();
    let to = |known: &BTreeSet<&str>| -> BTreeSet<String> {
        lines
            .iter()
            .map(|line| line.to.as_str())
            .filter(|to| !me.named(to) && !mine.contains(to) && !known.contains(to))
            .map(str::to_owned)
            .collect()
    };
    let several = |to: &str| to.contains([',', ';']);
    let mut one = links.iter();
    let (Some(link), None) = (one.next(), one.next()) else {
        let mut unsure = BTreeSet::new();
        if links.is_empty() {
            unsure = to(&BTreeSet::new());
            unsure.retain(|to| several(to));
            let senders = lines.iter().map(|line| line.sender.as_str());
            let senders: BTreeSet<&str> = senders
                .filter(|name| !nobody(name) && !me.named(name) && !mine.contains(name))
                .collect();
            if senders.len() > 1 {
                unsure.insert(senders.into_iter().collect::<Vec<_>>().join("; "));
            }
        }
        return Others {
            group: links.len() > 1 || titled,
            unsure,
            ..Others::default()
        };
    };
    let known: BTreeSet<&str> = lines
        .iter()
        .filter(|line| line.link == *link)
        .map(|line| line.sender.as_str())
        .chain(names.get(*link).into_iter().flatten().map(String::as_str))
        .filter(|name| !nobody(name))
        .collect();
    let hidden = lines.iter().any(|line| {
        line.link.is_empty() && !me.named(&line.sender) && !known.contains(line.sender.as_str())
    });
    let mut unsure = to(&known);
    unsure.retain(|to| nobody(to) || several(to));
    let group = hidden || titled;
    Others {
        person: (!group && unsure.is_empty()).then_some(*link),
        only: (!group).then_some(*link),
        names: known.into_iter().map(str::to_owned).collect(),
        group,
        unsure,
    }
}

fn talk<'a>(
    mut lines: Vec<&'a Line>,
    me: &Me,
    mail: &Mail,
    key: &Key,
    latest: i64,
) -> Result<Talk<'a>, String> {
    // Newest first in the export, so messages of one second turn around too.
    let mut times = lines.iter().filter_map(|line| line.at);
    let first = times.next();
    if times.next_back() < first && lines.len() > 1 {
        lines.reverse();
    }
    let mine = me.within(&lines);
    let own = |line: &Line| {
        if line.link.is_empty() {
            me.named(&line.sender)
        } else {
            mine.contains(line.link.as_str())
        }
    };
    let Others {
        person,
        only,
        names,
        group,
        unsure,
    } = alone(&lines, &mine, me, &mail.names);
    let mut chat = Chat {
        group,
        unsure: unsure.iter().map(|to| key.hash(&["to", to])).collect(),
        salt: key.hash(&["chats"]),
        title: lines
            .iter()
            .map(|line| line.title.clone())
            .find(|title| !title.is_empty())
            .unwrap_or_default(),
        ..Chat::default()
    };
    let mut people: BTreeMap<&str, &str> = BTreeMap::new();
    let mut unknown = false;
    for line in lines.iter().filter(|line| !own(line)) {
        if line.link.is_empty() {
            // With only one other person, the row is theirs.
            unknown |= person.is_none();
            chat.senders.insert(line.sender.clone());
        } else {
            people.insert(&line.link, &line.sender);
            chat.senders.insert(line.sender.clone());
        }
    }
    for link in lines.iter().flat_map(|line| &line.to_links) {
        if !mine.contains(link.as_str()) && !people.contains_key(link.as_str()) {
            let known = mail.names.get(link).and_then(BTreeSet::first);
            let to = lines
                .iter()
                .filter(|_| person.is_some())
                .map(|line| &line.to)
                .find(|to| !nobody(to) && !me.named(to));
            people.insert(link, known.or(to).map_or("", String::as_str));
        }
    }
    chat.people = people.values().map(|name| (*name).to_owned()).collect();
    if person.is_none() {
        // Someone with no address can still have a name.
        let hidden = lines
            .iter()
            .filter(|line| line.link.is_empty() && !own(line));
        let hidden: BTreeSet<&String> = hidden
            .map(|line| &line.sender)
            .filter(|name| !nobody(name) && !chat.people.contains(name))
            .collect();
        let hidden: Vec<String> = hidden.into_iter().cloned().collect();
        chat.people.extend(hidden);
        // Someone who never wrote is only in the list of who it went to.
        let to = lines.iter().filter(|line| own(line)).map(|line| &line.to);
        let to = to.filter(|to| !nobody(to) && !me.named(to));
        if !unsure.is_empty() && chat.title.is_empty() {
            chat.title = to.max_by_key(|to| to.len()).cloned().unwrap_or_default();
        } else if unsure.is_empty() && chat.people.is_empty() {
            chat.people.extend(to.take(1).cloned());
        }
    }
    if mine.len() > 1 && !mine.iter().all(|link| me.links.contains(*link)) {
        // Everyone in it may have the owner's name, and then that is its name.
        if chat.people.is_empty() {
            chat.people.push(me.name.clone());
        }
        return Err(called(&CHATS, &chat, OWNER));
    }
    if !unknown && !people.is_empty() {
        let marks: Vec<String> = people.keys().map(|link| mark(key, link)).collect();
        chat.who = Some(says(&marks.iter().map(String::as_str).collect::<Vec<_>>()));
    }

    let mut addresses: HashMap<&str, BTreeSet<&str>> = HashMap::new();
    for line in lines.iter().filter(|line| !line.link.is_empty()) {
        addresses
            .entry(&line.sender)
            .or_default()
            .insert(&line.link);
    }
    let mut seen = BTreeSet::new();
    let mut subject = String::new();
    for line in &lines {
        let sender = if own(line) {
            OWNER.to_owned()
        } else {
            line.sender.clone()
        };
        let (words, new) = if line.words.trim().is_empty() {
            (line.subject.clone(), String::new())
        } else {
            let plain = |text: &str| {
                let text = text.trim();
                let again = text
                    .get(..3)
                    .is_some_and(|re| re.eq_ignore_ascii_case("re:"));
                (if again { text[3..].trim() } else { text }).to_owned()
            };
            let here = plain(&line.subject);
            let new = !here.is_empty() && here != subject;
            if new {
                subject = here;
            }
            (
                line.words.clone(),
                if new {
                    line.subject.clone()
                } else {
                    String::new()
                },
            )
        };
        if words.is_empty() {
            chat.wordless += 1;
            continue;
        }
        let Some(at) = line.at.filter(|at| (EARLIEST..=latest).contains(at)) else {
            chat.undated += 1;
            continue;
        };
        // The export writes some rows twice.
        let who = match line.link.as_str() {
            _ if own(line) => OWNER,
            _ if person.is_some() => "",
            "" => match addresses.get(line.sender.as_str()) {
                Some(links) if links.len() == 1 => *links.first().expect("one link"),
                _ => line.sender.as_str(),
            },
            link => link,
        };
        if seen.insert((at, who, words.clone())) {
            chat.messages.push(Message {
                at,
                sender,
                words,
                subject: new,
                note: false,
                ..Message::default()
            });
        }
    }
    chat.messages.sort_by_key(|message| message.at);
    Ok(Talk {
        wrote: lines.iter().any(|line| own(line)),
        rows: lines.len(),
        person,
        only,
        names,
        place: None,
        chat,
    })
}

fn mark(key: &Key, link: &str) -> String {
    key.hash(&["link", link])
}

/// Put one conversation with another between the same two people. What one
/// repeats of the other is one message.
fn join(whole: &mut Chat, more: Chat) {
    whole.ids.extend(more.ids);
    whole.people.extend(more.people);
    whole.people.sort_unstable();
    whole.people.dedup();
    whole.senders.extend(more.senders);
    whole.messages.extend(more.messages);
    whole.messages.sort_by_key(|message| message.at);
    let mut seen = BTreeSet::new();
    whole.messages.retain(|message| {
        seen.insert((message.at, message.sender == OWNER, message.words.clone()))
    });
    whole.wordless += more.wordless;
    whole.undated += more.undated;
}

#[derive(Default)]
struct Gathered {
    chats: Vec<Chat>,
    /// Named in the review: they show two addresses that could be the owner's.
    two: Vec<String>,
    unwritten: usize,
    unplaced: usize,
    /// Notes nothing says the chat of: no address, or two chats at one.
    nameless: usize,
}

fn gather(mail: &Mail, me: &Me, key: &Key, journal: &Journal, latest: i64) -> Gathered {
    let mut out = Gathered::default();
    let mut by_id: BTreeMap<(&str, Vec<&str>), Vec<&Line>> = BTreeMap::new();
    for line in &mail.lines {
        // With no id, only rows between the same people can be one chat.
        let mut among = Vec::new();
        if line.conversation.is_empty() {
            among.extend(line.to_links.iter().map(String::as_str));
            among.push(line.link.as_str());
            among.sort_unstable();
            among.dedup();
        }
        by_id
            .entry((&line.conversation, among))
            .or_default()
            .push(line);
    }
    // The stored chats that hold an id, to keep apart what the owner told apart.
    let mut stored: HashMap<&str, usize> = HashMap::new();
    for (at, chat) in journal.chats.iter().enumerate() {
        for id in &chat.ids {
            stored.insert(id, at);
        }
    }
    let split = |stored: &BTreeSet<usize>| {
        let apart = |a: &usize| stored.iter().any(|b| journal.apart(*a, *b));
        stored.iter().any(apart)
    };

    // Each person's chats: usually one, more when the owner said so.
    let mut persons: BTreeMap<String, Vec<Talk>> = BTreeMap::new();
    let mut done: Vec<Talk> = Vec::new();
    for ((id, _), lines) in by_id {
        let mut talk = match talk(lines, me, mail, key, latest) {
            Ok(talk) => talk,
            Err(name) => {
                out.two.push(name);
                continue;
            }
        };

        if !id.is_empty() {
            let id = key.hash(&["chat", id]);
            talk.place = stored.get(id.as_str()).copied();
            talk.chat.ids.insert(id);
        }
        // Once a group, always a group, even when one person is all it shows. What
        // could have been one stands alone too, until an export has the person
        // going by that very list of names.
        if let Some(stored) = talk.place.map(|at| &journal.chats[at]) {
            let names: BTreeSet<String> = talk
                .names
                .iter()
                .map(|name| key.hash(&["to", name]))
                .collect();
            let settled = !stored.persons.is_empty() || stored.unsure.is_subset(&names);
            talk.chat.group |= stored.group;
            if !settled {
                talk.person = None;
                // And it still says someone else may be in it.
                talk.chat.unsure.extend(stored.unsure.iter().cloned());
            }
        }
        match talk.person.filter(|_| !talk.chat.group) {
            Some(link) => {
                let person = mark(key, link);
                talk.chat.person = Some(person.clone());
                persons.entry(person).or_default().push(talk);
            }
            None if id.is_empty() => out.unplaced += talk.rows,
            None => done.push(talk),
        }
    }
    for talks in persons.into_values() {
        let split = split(&talks.iter().filter_map(|talk| talk.place).collect());
        let mut whole: BTreeMap<Option<usize>, Talk> = BTreeMap::new();
        for talk in talks {
            match whole.entry(talk.place.filter(|_| split)) {
                std::collections::btree_map::Entry::Vacant(empty) => {
                    empty.insert(talk);
                }
                std::collections::btree_map::Entry::Occupied(mut held) => {
                    let held = held.get_mut();
                    held.wrote |= talk.wrote;
                    held.rows += talk.rows;
                    join(&mut held.chat, talk.chat);
                }
            }
        }
        done.extend(whole.into_values());
    }

    let mut noted = BTreeSet::new();
    for one in mail
        .invitations
        .iter()
        .filter(|one| !one.note.trim().is_empty())
    {
        if one.other.link.is_empty() {
            out.nameless += 1;
            continue;
        }
        let person = mark(key, &one.other.link);
        if !noted.insert((person.clone(), one.at, one.note.as_str())) {
            continue;
        }
        let at = one.at.filter(|at| (EARLIEST..=latest).contains(at));
        let note = Message {
            at: at.unwrap_or_default(),
            sender: OWNER.to_owned(),
            words: one.note.clone(),
            subject: String::new(),
            note: true,
            ..Message::default()
        };
        let theirs = |talk: &Talk| talk.chat.person.as_ref() == Some(&person);
        // A note belongs with its copy, wherever that is.
        let mut place = done.iter().position(|talk| {
            (theirs(talk) || talk.only == Some(one.other.link.as_str()))
                && talk.chat.messages.iter().any(|copy| is_copy(&note, copy))
        });
        // Where the owner told this person's chats apart, nothing says which one
        // another note is for.
        let mut stored: BTreeSet<usize> = journal
            .chats
            .iter()
            .enumerate()
            .filter(|(_, stored)| stored.persons.contains(&person))
            .map(|(at, _)| at)
            .collect();
        let several = done.iter().filter(|talk| theirs(talk)).count() > 1 || split(&stored);
        if place.is_none() && several {
            stored.extend(
                done.iter()
                    .filter(|talk| theirs(talk))
                    .filter_map(|talk| talk.place),
            );
            if !stored
                .iter()
                .any(|at| holds_note(&journal.chats[*at], &note))
            {
                out.nameless += 1;
            }
            continue;
        }
        place = place.or_else(|| done.iter().position(theirs));
        let place = place.unwrap_or_else(|| {
            done.push(Talk {
                chat: Chat {
                    people: vec![one.other.name.clone()],
                    who: Some(says(&[&person])),
                    person: Some(person),
                    salt: key.hash(&["chats"]),

                    ..Chat::default()
                },
                person: None,
                only: None,
                names: BTreeSet::new(),
                place: None,
                rows: 0,
                wrote: true,
            });
            done.len() - 1
        });
        let talk = &mut done[place];
        talk.wrote = true;
        match at {
            Some(_) => {
                talk.chat.messages.push(note);
                talk.chat.messages.sort_by_key(|message| message.at);
            }
            None => talk.chat.undated += 1,
        }
    }

    for mut talk in done {
        let chat = &mut talk.chat;
        let held = journal.chats.iter().any(|stored| {
            !stored.ids.is_disjoint(&chat.ids)
                || (!stored.group
                    && chat
                        .person
                        .as_ref()
                        .is_some_and(|person| stored.persons.contains(person)))
        });
        if !talk.wrote && !held {
            out.unwritten += 1;
            continue;
        }
        let id = chat.ids.first().cloned().unwrap_or_default();
        let person = chat.person.clone().unwrap_or_default();
        chat.entry = key.hash(&[&id, &person]);
        out.chats.push(talk.chat);
    }
    out
}

fn line(lead: &mut ProductPlan, key: &str, count: usize) {
    if count > 0 {
        lead.lines.push(CHATS.detail(key, &count.to_string()));
    }
}

/// One plan for each stream written to.
pub(super) fn plan(
    mail: &Mail,
    key: &Key,
    rows: Vec<Kept>,
    at: &Place<'_>,
    latest: i64,
    lead: &mut ProductPlan,
) -> io::Result<Vec<ProductPlan>> {
    if mail.is_empty() {
        line(lead, "messagedrafts", mail.drafts);
        return Ok(Vec::new());
    }
    let from = match reach(&CHATS, lead, at.selection, at.today)? {
        Reach::From(from) => from,
        Reach::Nothing => {
            let chats: BTreeSet<&str> =
                mail.lines.iter().map(|l| l.conversation.as_str()).collect();
            line(lead, "chats", chats.len());
            return Ok(Vec::new());
        }
        Reach::Unanswered => {
            who(mail, key, at, lead)?;
            lead.ready = false;
            return Ok(Vec::new());
        }
    };
    let Some(me) = who(mail, key, at, lead)? else {
        lead.ready = false;
        return Ok(Vec::new());
    };
    let found = gather(mail, &me, key, &Journal::new(&rows), latest);
    for name in &found.two {
        lead.asides.push(CHATS.detail("twoyou", name));
    }
    let days = crate::chats::Days {
        // `None` is earlier than any day.
        from: from.max(at.from),
        through: at.through,
    };
    let chats = found.chats.iter().collect();
    let (plans, _) = write_chats(&CHATS, OWNER, vec![chats], rows, days, at, lead)?;
    let total = |count: fn(&Chat) -> usize| found.chats.iter().map(count).sum::<usize>();
    line(lead, "notyours", found.unwritten);
    line(lead, "wordless", total(|chat| chat.wordless));
    line(lead, "messagesundated", total(|chat| chat.undated));
    line(lead, "messagedrafts", mail.drafts);
    line(lead, "unplacedmessages", found.unplaced);
    line(lead, "namelessnotes", found.nameless);
    Ok(plans)
}

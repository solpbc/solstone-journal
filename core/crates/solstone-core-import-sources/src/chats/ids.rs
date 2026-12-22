// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Which stored chat an arriving one is, when the export gives chats and people
//! ids. Nobody has promised that either stays the same, so any one id is enough
//! and none is trusted against what the messages say.

use std::collections::{BTreeSet, HashMap};

use super::model::{Chat, Found, Journal, Match, Message, Says, Sides, Stored, Tally, key, span};

/// A note and its copy in the chat can be this far apart, in milliseconds: the
/// export gives a note's time with no zone.
const NOTE_APART: i64 = 86_400_000;

fn close(times: Option<&Vec<i64>>, at: i64) -> bool {
    times.is_some_and(|times| {
        times
            .iter()
            .any(|time| time.abs_diff(at) <= NOTE_APART as u64)
    })
}

/// Whether one side's note is the other's message, or its note.
fn note_agrees(chat: &Chat, stored: &Stored, owner: &str) -> bool {
    chat.messages
        .iter()
        .filter(|message| message.sender == owner)
        .any(|message| {
            let (at, says) = key(message);
            close(stored.notes.get(&says), at)
                || (message.note && close(stored.mine.get(&says), at))
        })
}

fn only_notes(stored: &Stored) -> bool {
    let notes: usize = stored.notes.values().map(Vec::len).sum();
    notes > 0 && notes == stored.times.len()
}

/// Each stored chat is judged alone, then together.
pub(crate) fn by_ids(
    journal: &Journal,
    chat: &Chat,
    tallies: &HashMap<usize, Tally>,
    remembered: BTreeSet<usize>,
    names: Option<Says>,
    owner: &str,
) -> Found {
    let apart = |a: usize, b: usize| journal.apart(a, b);
    // What the owner has said this chat is.
    let told: BTreeSet<usize> = journal
        .chats
        .iter()
        .enumerate()
        .filter(|(_, stored)| {
            if chat.ids.is_empty() {
                chat.person
                    .as_ref()
                    .is_some_and(|person| stored.settled.contains(person))
            } else {
                !stored.settled.is_disjoint(&chat.ids)
            }
        })
        .map(|(at, _)| at)
        .chain(remembered)
        .collect();

    let (mut by_chat, mut by_person) = (told.clone(), BTreeSet::new());
    let mut held = BTreeSet::new();
    let mut pieces = Vec::new();
    // Chats that agree only in what the owner wrote, with people nobody can name.
    let mut unsure = BTreeSet::new();
    for (at, stored) in journal.chats.iter().enumerate() {
        if told.iter().any(|told| apart(*told, at)) {
            continue;
        }
        let none = Tally::default();
        let seen = tallies.get(&at).unwrap_or(&none);
        let known = names.is_some_and(|names| stored.people.contains(&names));
        if seen.evidence > 0 || (seen.found > 0 && known) {
            let (_, inside) = span(chat, stored);
            let enough = known
                || (seen.evidence >= 3 && 2 * seen.found >= inside)
                || seen.found == stored.times.len();
            pieces.push((at, enough));
        } else if seen.found > 0 && (names.is_none() || stored.people.is_empty()) {
            unsure.insert(at);
        }
        let agrees = seen.found > 0 || note_agrees(chat, stored, owner);
        let person = !chat.group
            && !stored.group
            && chat
                .person
                .as_ref()
                .is_some_and(|person| stored.persons.contains(person));
        if !chat.ids.is_disjoint(&stored.ids) {
            if agrees || !span(chat, stored).0 || only_notes(stored) {
                by_chat.insert(at);
            } else {
                held.insert(at);
            }
        } else if person {
            // An address someone gave up can be someone else's now.
            if agrees || only_notes(stored) {
                by_person.insert(at);
            } else {
                held.insert(at);
            }
        } else if seen.found > 0 {
            held.insert(at);
        }
    }

    // The chat's own id says more than who it is with.
    by_person.retain(|at| !by_chat.iter().any(|chat| apart(*chat, *at)));
    let mut same = by_chat;
    same.append(&mut by_person);
    let conflict = same.iter().any(|a| same.iter().any(|b| apart(*a, *b)));
    let unsure = unsure
        .iter()
        .any(|at| !same.contains(at) && !same.iter().any(|same| apart(*same, *at)));
    let is = if !same.is_empty() && !conflict && !unsure {
        pieces.retain(|(at, _)| !same.iter().any(|same| apart(*same, *at)));
        Match::Same(same.into_iter().collect())
    } else {
        held.append(&mut same);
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

/// Who wrote what some stored chats hold.
pub(crate) fn sides_of(journal: &Journal, link: &[usize]) -> Sides {
    let mut sides = Sides::default();
    for stored in link.iter().map(|at| &journal.chats[*at]) {
        for ((at, says), count) in &stored.counts {
            let there = |times: &HashMap<Says, Vec<i64>>| {
                let times = times.get(says).into_iter().flatten();
                times.filter(|time| *time == at).count()
            };
            let (mine, notes) = (there(&stored.mine), there(&stored.notes));
            let theirs = count.saturating_sub(mine + notes);
            for (owner, held, sent) in [(true, mine + notes, mine), (false, theirs, theirs)] {
                *sides.held.entry(((*at, *says), owner)).or_default() += held;
                *sides.at.entry((*at, owner)).or_default() += sent;
            }
        }
    }
    sides
}

/// Whether a stored chat holds something as a note, or as what the owner wrote.
pub(crate) fn holds_note(stored: &Stored, note: &Message) -> bool {
    let (at, says) = key(note);
    close(stored.notes.get(&says), at) || close(stored.mine.get(&says), at)
}

/// Whether two things the owner wrote are a note and its copy.
pub(crate) fn is_copy(note: &Message, message: &Message) -> bool {
    !message.note
        && message.sender == note.sender
        && message.words == note.words
        && message.at.abs_diff(note.at) <= NOTE_APART as u64
}

/// Leave out a note its chat repeats, and either one the journal already holds
/// as the other. A message held at its own moment stays, for the count that
/// follows to find. Returns the chat and how many were left out as held.
pub(crate) fn settle_notes(
    chat: &Chat,
    journal: &Journal,
    link: &[usize],
    owner: &str,
) -> (Chat, usize) {
    let mut chat = chat.clone();
    let mut notes: HashMap<Says, Vec<i64>> = HashMap::new();
    let mut said: HashMap<Says, Vec<i64>> = HashMap::new();
    let mut held = sides_of(journal, link).held;
    for stored in link.iter().map(|at| &journal.chats[*at]) {
        for (from, to) in [(&stored.notes, &mut notes), (&stored.mine, &mut said)] {
            for (says, times) in from {
                to.entry(*says).or_default().extend(times);
            }
        }
    }
    // Each held moment answers for one arriving message.
    let exact: Vec<bool> = chat
        .messages
        .iter()
        .map(|message| {
            let key = key(message);
            let side = (key, message.sender == owner);
            let found = held.get_mut(&side).filter(|count| **count > 0);
            let found = found.map(|count| *count -= 1).is_some();
            if found && message.sender == owner {
                for times in [&mut notes, &mut said] {
                    if let Some(times) = times.get_mut(&key.1)
                        && let Some(at) = times.iter().position(|time| *time == key.0)
                    {
                        times.swap_remove(at);
                        break;
                    }
                }
            }
            found
        })
        .collect();
    let take = |times: Option<&mut Vec<i64>>, at: i64| {
        times.is_some_and(|times| {
            times
                .iter()
                .position(|time| time.abs_diff(at) <= NOTE_APART as u64)
                .map(|near| times.swap_remove(near))
                .is_some()
        })
    };
    let own = |message: &Message| message.sender == owner;
    let mut drop = vec![false; chat.messages.len()];
    let mut paired = vec![false; chat.messages.len()];
    let mut already = 0;
    for (at, note) in chat.messages.iter().enumerate().filter(|(_, m)| m.note) {
        let (time, says) = key(note);
        let copy = chat
            .messages
            .iter()
            .enumerate()
            .filter(|(copy, message)| !paired[*copy] && is_copy(note, message))
            .min_by_key(|(_, message)| message.at.abs_diff(time))
            .map(|(copy, _)| copy);
        let known = exact[at]
            || copy.is_some_and(|copy| exact[copy])
            || take(notes.get_mut(&says), time)
            || take(said.get_mut(&says), time);
        if let Some(copy) = copy {
            paired[copy] = true;
            drop[at] = !exact[at];
            drop[copy] = known && !exact[copy];
            // Two that are one count once.
            already += usize::from(known && !exact[at] && !exact[copy]);
        } else {
            drop[at] = known && !exact[at];
            already += usize::from(drop[at]);
        }
    }
    for (at, message) in chat.messages.iter().enumerate() {
        if !message.note && own(message) && !paired[at] && !exact[at] {
            let (time, says) = key(message);
            if take(notes.get_mut(&says), time) {
                drop[at] = true;
                already += 1;
            }
        }
    }
    let mut drop = drop.into_iter();
    chat.messages.retain(|_| !drop.next().unwrap_or(false));
    (chat, already)
}

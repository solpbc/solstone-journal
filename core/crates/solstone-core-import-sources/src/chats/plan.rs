// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Places chats in the journal, one stream for each chat.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::io::{self, BufRead};
use std::path::Path;

use jiff::{Timestamp, ToSpan, civil::Date, tz::TimeZone};
use serde_json::json;
use solstone_core_format::content::segment_items::chat_stream;

use super::ids::{settle_notes, sides_of};
use super::model::{
    Answered, Chat, Found, Journal, Kept, Key, Match, Message, Stored, add_new, key, nobody,
    others, recognize, short,
};
use super::{Rules, invalid};
use crate::conversations::{TRANSCRIPT_FILE, exchange_row};
use crate::save::SegmentFile;
use crate::shared::{WINDOW_SECONDS, clock_offset, window_by_offset};
use crate::takeout::plan::{ProductPlan, free_segment, live_records};

/// The review can carry this many questions. The rest wait for the next import.
const MOST_QUESTIONS: usize = 40;
/// How many chats one question offers.
const MOST_OFFERED: usize = 8;
/// Someone who wrote in most of the chats is among the first of these.
const MOST_NAMES: usize = 50;

/// How long a quiet stretch ends an activity, what makes an activity worth more
/// than its segments' own thoughts, and how many thoughts it then gets. These
/// follow the thinking runtime, so the review promises what will happen.
const QUIET_SECONDS: i64 = 600;
const WORTH_TURNS: usize = 3;
const WORTH_CHARS: usize = 1_500;
const ACTIVITY_THOUGHTS: usize = 2;

fn pick(
    lead: &mut ProductPlan,
    selection: &Selection,
    key: &str,
    label: String,
    options: Vec<(String, String)>,
) -> io::Result<String> {
    let chosen = selection.get(key).cloned().unwrap_or_default();
    if !options.iter().any(|(value, _)| *value == chosen) {
        return Err(invalid("unknown import choice"));
    }
    offer(lead, key, label, &options, &chosen);
    Ok(chosen)
}

fn offer(
    lead: &mut ProductPlan,
    key: &str,
    label: String,
    options: &[(String, String)],
    chosen: &str,
) {
    lead.choices.push(json!({"key": key, "label": label,
        "options": options.iter()
            .map(|(value, label)| json!({"value": value, "label": label}))
            .collect::<Vec<_>>(),
        "selected": chosen}));
}

pub(crate) type Selection = BTreeMap<String, String>;

/// The earliest day to bring in, once the owner has said how far back to go.
pub(crate) enum Reach {
    Unanswered,
    Nothing,
    From(Option<Date>),
}

pub(crate) fn reach(
    rules: &Rules,
    lead: &mut ProductPlan,
    selection: &Selection,
    today: Date,
) -> io::Result<Reach> {
    let options = [
        ("", "reachchoose"),
        ("none", "reachnone"),
        ("1", "reachone"),
        ("3", "reachthree"),
        ("5", "reachfive"),
        ("all", "reachall"),
    ]
    .map(|(value, label)| (value.to_owned(), rules.copy(label)))
    .to_vec();
    let chosen = pick(lead, selection, "chats", rules.copy("reach"), options)?;
    Ok(match chosen.as_str() {
        "" => Reach::Unanswered,
        "none" => Reach::Nothing,
        "all" => Reach::From(None),
        years => {
            let years: i64 = years.parse().map_err(invalid)?;
            Reach::From(Some(today.checked_sub(years.years()).map_err(invalid)?))
        }
    })
}

/// Which name is the owner's. A profile that matches a sender settles it. Without
/// one the owner says, because the one name in every chat can be a friend's when
/// the owner has changed theirs.
pub(crate) fn owner(
    rules: &Rules,
    lead: &mut ProductPlan,
    selection: &Selection,
    chats: &[Chat],
    profile: Option<String>,
) -> io::Result<Option<String>> {
    let mut names: BTreeMap<&str, usize> = BTreeMap::new();
    for chat in chats {
        let here: BTreeSet<&str> = chat
            .people
            .iter()
            .chain(&chat.senders)
            .map(String::as_str)
            .filter(|name| !nobody(name))
            .collect();
        for name in here {
            *names.entry(name).or_default() += 1;
        }
    }
    if let Some(name) = profile.filter(|name| chats.iter().any(|chat| chat.senders.contains(name)))
    {
        lead.asides.push(rules.detail("yourname", &name));
        return Ok(Some(name));
    }
    let mut names: Vec<_> = names.into_iter().collect();
    names.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    let everywhere = names.iter().filter(|(_, n)| *n == chats.len()).count();
    let sure = chats.len() > 1 && everywhere == 1;
    names.truncate(MOST_NAMES);
    // The answer travels as a code, because a choice is passed on a command line.
    let salt = chats.first().map_or("", |chat| chat.salt.as_str());
    let code = |name: &str| {
        if salt.is_empty() {
            short(&[name])
        } else {
            short(&[salt, name])
        }
    };
    let mut options = vec![(String::new(), rules.copy("whochoose"))];
    options.extend(names.iter().enumerate().map(|(at, (name, _))| {
        let label = if at == 0 && sure {
            rules.detail("whosure", name)
        } else {
            (*name).to_owned()
        };
        (code(name), label)
    }));
    let chosen = pick(lead, selection, "you", rules.copy("who"), options)?;
    Ok(names
        .iter()
        .find(|(name, _)| code(name) == chosen)
        .map(|(name, _)| (*name).to_owned()))
}

pub(crate) fn called(rules: &Rules, chat: &Chat, owner: &str) -> String {
    if !chat.title.is_empty() {
        return chat.title.clone();
    }
    let names: Vec<_> = chat
        .people
        .iter()
        .filter(|name| *name != owner && !name.is_empty())
        .map(String::as_str)
        .collect();
    if names.is_empty() {
        rules.copy("unnamed")
    } else {
        names.join(", ")
    }
}

/// Messages bound for one stream.
#[derive(Default)]
struct Bound {
    title: String,
    people: BTreeSet<String>,
    /// How many people besides the owner are in the chat, closed accounts too.
    others: usize,
    new: Vec<Message>,
    /// What this import already writes there.
    counts: HashMap<Key, usize>,
}

#[derive(Default)]
struct Counts {
    already: usize,
    edited: usize,
    waiting: usize,
    later: usize,
}

struct Writer<'a> {
    rules: &'a Rules,
    owner: &'a str,
    zone: &'a TimeZone,
    days: Days,
    import_id: &'a str,
    rows: Vec<Kept>,
    bound: BTreeMap<String, Bound>,
    made: BTreeSet<String>,
    counts: Counts,
}

impl Writer<'_> {
    /// What to call a chat the journal holds: what the first or last thing written
    /// to it says, or this import when that brought it in.
    fn known(&self, journal: &Path, stored: &Stored) -> io::Result<String> {
        let ends = [stored.times.first(), stored.times.last()].map(Option::<&i64>::copied);
        let title = stored.streams.iter().find_map(|stream| {
            ends.iter()
                .flatten()
                .find_map(|at| written_title(journal, stream, day(*at, self.zone).ok()?))
                .or_else(|| self.bound.get(stream).map(|bound| bound.title.clone()))
        });
        let title = title.unwrap_or_else(|| self.rules.copy("unnamed"));
        dated(&title, ends[0], ends[1], self.zone)
    }

    /// The preview's streams are part of what the owner confirms, so a new
    /// chat's stream comes out the same when the plan is made again.
    fn fresh(&mut self, chat: &Chat, journal: &Journal) -> io::Result<String> {
        let first: Vec<_> = chat
            .messages
            .iter()
            .take(3)
            .map(|message| format!("{}:{}", message.at, message.words))
            .collect();
        let mut parts = vec![self.import_id, chat.entry.as_str()];
        parts.extend(first.iter().map(String::as_str));
        let stream = format!("{}{}", self.rules.prefix, short(&parts));
        let taken = journal
            .chats
            .iter()
            .any(|stored| stored.streams.contains(&stream));
        if taken || !self.made.insert(stream.clone()) {
            return Err(invalid("two chats have one stream"));
        }
        Ok(stream)
    }

    fn write(
        &mut self,
        chat: &Chat,
        journal: &Journal,
        found: &Found,
        same: &[usize],
        answer: Option<Answered>,
    ) -> io::Result<()> {
        let mut streams: Vec<String> = same
            .iter()
            .flat_map(|at| journal.chats[*at].streams.iter().cloned())
            .collect();
        if streams.is_empty() {
            streams.push(self.fresh(chat, journal)?);
        }
        let stream = streams.remove(0);
        let bound = self.bound.entry(stream.clone()).or_default();
        let mut held = if same.is_empty() {
            HashMap::new()
        } else {
            found.held(journal, chat, same)
        };
        for (key, count) in &bound.counts {
            *held.entry(*key).or_default() += count;
        }
        let settled;
        let mut chat = chat;
        let mut sides = None;
        if self.rules.ids {
            sides = Some(sides_of(journal, same));
            let (kept, already) = settle_notes(chat, journal, same, self.owner);
            settled = kept;
            chat = &settled;
            self.counts.already += already;
        }
        let added = add_new(chat, &held, self.owner, sides.as_ref());
        self.counts.already += added.already;
        self.counts.edited += added.edited;
        if bound.title.is_empty() {
            bound.title = called(self.rules, chat, self.owner);
        }
        bound.people.extend(
            chat.people
                .iter()
                .chain(&chat.senders)
                .filter(|name| !nobody(name) && *name != self.owner)
                .cloned(),
        );
        // Whoever left may be missing from the list, and still wrote.
        let listed = chat.people.iter().filter(|name| **name != self.owner);
        let gone = chat
            .senders
            .iter()
            .filter(|name| **name != self.owner && !chat.people.contains(name));
        let several = chat.group || !chat.unsure.is_empty();
        // One person can go by two names in one chat.
        bound.others = bound.others.max(if chat.person.is_some() {
            1
        } else {
            listed.chain(gone).count().max(if several { 2 } else { 0 })
        });
        for message in added.new {
            if !self.days.hold(message.at, self.zone) {
                continue;
            }
            let key = key(&message);
            *bound.counts.entry(key).or_default() += 1;
            self.rows.push(Kept::Message {
                identity: message.at.to_string(),
                chat: stream.clone(),
                at: key.0,
                says: key.1,
                note: message.note,
                mine: self.rules.ids && message.sender == self.owner,
            });
            bound.new.push(message);
        }
        self.rows.push(Kept::Chat {
            chat: stream,
            with: streams,
            thread: chat.thread.clone(),
            ids: chat.ids.clone(),
            person: chat.person.clone(),
            group: chat.group,
            unsure: chat.unsure.clone(),
            people: others(chat, self.owner),
            answered: answer,
        });
        Ok(())
    }
}

/// How many thoughts a chat's activities get beyond one for each segment.
fn thoughts(windows: &[(Timestamp, usize, usize)], zone: &TimeZone) -> usize {
    let mut worth = 0;
    let mut open: Option<(Timestamp, usize, usize)> = None;
    let earns = |(_, turns, chars): (Timestamp, usize, usize)| {
        usize::from(turns >= WORTH_TURNS || chars >= WORTH_CHARS)
    };
    let day = |at: Timestamp| at.to_zoned_datetime(zone.clone()).date();
    for (at, turns, chars) in windows {
        match &mut open {
            Some(run)
                if day(run.0) == day(*at)
                    && (*at - run.0).as_secs() - WINDOW_SECONDS <= QUIET_SECONDS =>
            {
                *run = (*at, run.1 + turns, run.2 + chars);
            }
            _ => {
                worth += open.map_or(0, earns);
                open = Some((*at, *turns, *chars));
            }
        }
    }
    (worth + open.map_or(0, earns)) * ACTIVITY_THOUGHTS
}

/// One chat's segments, in the shape other imported conversations have.
fn place(
    rules: &Rules,
    journal: &Path,
    stream: &str,
    bound: Bound,
    owner: &str,
    zone: &TimeZone,
    import_id: &str,
) -> io::Result<ProductPlan> {
    let mut plan = ProductPlan::new(rules.product);
    stream.clone_into(&mut plan.stream);
    plan.entries = bound.new.len();
    let timed = bound
        .new
        .into_iter()
        .map(|message| {
            Ok((
                Timestamp::from_millisecond(message.at).map_err(invalid)?,
                message,
            ))
        })
        .collect::<io::Result<Vec<_>>>()?;
    let mut reserved = BTreeSet::new();
    let mut segments = Vec::new();
    let mut runs = Vec::new();
    let mut preview = None;
    for window in window_by_offset(timed, zone) {
        let clock = window.segment_key.split('_').next().unwrap_or_default();
        let segment = free_segment(
            journal,
            stream,
            &window.day,
            clock,
            WINDOW_SECONDS..i64::from(i32::MAX),
            &mut reserved,
        )?;
        let last = window.items.last().map_or(window.start, |(at, _)| *at);
        let header = json!({"imported": {"id": import_id},
            "first_sent_at": window.start.to_string(), "last_sent_at": last.to_string(),
            "title": bound.title, "people": bound.people, "others": bound.others});
        let mut contents = format!("{header}\n");
        let mut chars = 0;
        for (at, message) in &window.items {
            let words = if message.subject.is_empty() {
                message.words.clone()
            } else {
                format!("{}\n\n{}", message.subject, message.words)
            };
            chars += words.chars().count();
            let mine = message.sender == owner;
            let speaker = match message.sender.as_str() {
                _ if mine => "You",
                "" => "Unknown",
                name => name,
            };
            let mut row = exchange_row(
                &clock_offset(*at - window.start),
                speaker,
                &words,
                message.at,
                Some(*at),
                Some(mine),
            );
            // The name an export gives a closed account is not a person's.
            if nobody(&message.sender) {
                row["speaker_role"] = json!("unknown");
            }
            contents.push_str(&format!("{row}\n"));
            if preview.is_none() && mine {
                preview = Some(message.words.chars().take(200).collect::<String>());
            }
        }
        runs.push((window.start, window.items.len(), chars));
        segments.push(json!({"day": window.day, "key": segment, "stream": stream}));
        plan.files.push(SegmentFile {
            day: window.day,
            segment,
            name: TRANSCRIPT_FILE.to_owned(),
            contents,
            units: window.items.len() as u64,
            calendar: false,
            display_receipt: None,
        });
    }
    plan.thoughts = thoughts(&runs, zone);
    plan.items.push(json!({
        "id": stream,
        "title": bound.title,
        "date": segments[0]["day"],
        "type": "conversation",
        "preview": preview.unwrap_or_default(),
        "meta": {"message_count": plan.entries},
        "segments": segments,
    }));
    Ok(plan)
}

/// What earlier imports that are still in the journal say they hold.
pub(crate) fn history(rules: &Rules, journal: &Path) -> io::Result<Vec<Kept>> {
    let rows = live_records(journal, rules.product)?
        .into_iter()
        .map(|row| Ok(serde_json::from_value(row)?))
        .collect::<io::Result<Vec<Kept>>>()?;
    let streams = rows.iter().flat_map(|row| match row {
        Kept::Chat {
            chat,
            with,
            answered,
            ..
        } => std::iter::once(chat)
            .chain(with)
            .chain(answered.as_ref().map_or(&[][..], |answer| &answer.not)),
        Kept::Message { chat, .. } => std::iter::once(chat).chain(&[]).chain(&[]),
    });
    for stream in streams {
        if !stream.starts_with(rules.prefix) || !chat_stream(stream) {
            return Err(invalid("invalid chat receipt"));
        }
    }
    Ok(rows)
}

pub(crate) fn day(at: i64, zone: &TimeZone) -> io::Result<Date> {
    Ok(Timestamp::from_millisecond(at)
        .map_err(invalid)?
        .to_zoned_datetime(zone.clone())
        .date())
}

/// The days to bring in, both ends included.
#[derive(Clone, Copy)]
pub(crate) struct Days {
    pub from: Option<Date>,
    pub through: Option<Date>,
}

impl Days {
    fn hold(self, at: i64, zone: &TimeZone) -> bool {
        day(at, zone).is_ok_and(|day| {
            self.from.is_none_or(|from| day >= from)
                && self.through.is_none_or(|through| day <= through)
        })
    }
}

fn dated(
    title: &str,
    first: Option<i64>,
    last: Option<i64>,
    zone: &TimeZone,
) -> io::Result<String> {
    let (Some(first), Some(last)) = (first, last) else {
        return Ok(title.to_owned());
    };
    Ok(format!(
        "{title} ({} – {})",
        day(first, zone)?,
        day(last, zone)?
    ))
}

/// The title a chat was written with on a day. The day can be one off when the
/// journal's time zone has changed since.
fn written_title(journal: &Path, stream: &str, day: Date) -> Option<String> {
    [Some(day), day.yesterday().ok(), day.tomorrow().ok()]
        .into_iter()
        .flatten()
        .filter_map(|day| {
            let day = solstone_core_time::day_key(day);
            std::fs::read_dir(journal.join("chronicle").join(day).join(stream)).ok()
        })
        .flat_map(|segments| segments.flatten())
        .find_map(|segment| {
            let file = std::fs::File::open(segment.path().join(TRANSCRIPT_FILE)).ok()?;
            let mut header = String::new();
            io::BufReader::new(file).read_line(&mut header).ok()?;
            let header: serde_json::Value = serde_json::from_str(&header).ok()?;
            header["title"]
                .as_str()
                .filter(|title| !title.is_empty())
                .map(str::to_owned)
        })
}

/// What the owner said about a chat that could be one the journal holds: which
/// one it is, by its place in `known`, or none of them.
enum Answer {
    Waiting,
    Same(usize),
    Separate,
}

fn ask(
    rules: &Rules,
    lead: &mut ProductPlan,
    selection: &Selection,
    chat: &Chat,
    named: &str,
    known: &[(String, String)],
) -> Answer {
    // Each choice names its chat. Friends who were sent the same words are easy
    // to confuse, and a wrong match would put one's messages in the other's chat.
    let mut options = vec![(String::new(), rules.copy("heldchoose"))];
    options.extend(
        known
            .iter()
            .map(|(code, title)| (code.clone(), rules.detail("heldthat", title))),
    );
    options.push(("separate".to_owned(), rules.copy("heldseparate")));
    // A chat picked earlier can have been deleted since. Then this is unanswered.
    let key = format!("chat_{}", short(&[&chat.entry]));
    let chosen = selection
        .get(&key)
        .filter(|chosen| options.iter().any(|(value, _)| value == *chosen))
        .cloned()
        .unwrap_or_default();
    offer(lead, &key, rules.detail("held", named), &options, &chosen);
    match known.iter().position(|(code, _)| *code == chosen) {
        Some(at) => Answer::Same(at),
        None if chosen.is_empty() => Answer::Waiting,
        None => Answer::Separate,
    }
}

pub(crate) struct Place<'a> {
    pub journal: &'a Path,
    pub selection: &'a Selection,
    pub zone: &'a TimeZone,
    pub today: Date,
    /// The range the owner set for the whole export.
    pub from: Option<Date>,
    pub through: Option<Date>,
    pub import_id: &'a str,
}

/// One plan for each stream written to, after one that carries the receipt.
/// `lead` is the plan whose choices and lines the review shows, and `rows` is
/// what the journal holds. Each pass is matched as if the one before it had
/// already been brought in.
pub(crate) fn write_chats(
    rules: &Rules,
    owner: &str,
    passes: Vec<Vec<&Chat>>,
    mut rows: Vec<Kept>,
    days: Days,
    at: &Place<'_>,
    lead: &mut ProductPlan,
) -> io::Result<Vec<ProductPlan>> {
    let mut writer = Writer {
        rules,
        owner,
        zone: at.zone,
        days,
        import_id: at.import_id,
        rows: Vec::new(),
        bound: BTreeMap::new(),
        made: BTreeSet::new(),
        counts: Counts::default(),
    };
    let (mut asked, mut answers) = (0, false);
    for mut chats in passes {
        let journal = Journal::new(&rows);
        chats.retain(|chat| !chat.messages.is_empty());
        chats.sort_by(|a, b| {
            b.messages
                .len()
                .cmp(&a.messages.len())
                .then(a.entry.cmp(&b.entry))
        });
        let before = writer.rows.len();
        for (chat, mut found) in chats
            .iter()
            .zip(recognize(&journal, &chats, owner, rules.judge))
        {
            match &found.is {
                Match::Same(stored) => writer.write(chat, &journal, &found, stored, None)?,
                Match::New => writer.write(chat, &journal, &found, &[], None)?,
                // Nothing in it is in range, so its answer would change nothing.
                Match::Held(_) if !chat.messages.iter().any(|m| days.hold(m.at, at.zone)) => {}
                Match::Held(_) if asked == MOST_QUESTIONS => writer.counts.later += 1,
                Match::Held(stored) => {
                    asked += 1;
                    let known = stored
                        .iter()
                        .take(MOST_OFFERED)
                        .map(|held| {
                            let held = &journal.chats[*held];
                            let code = held.streams[0].trim_start_matches(rules.prefix);
                            Ok((code.to_owned(), writer.known(at.journal, held)?))
                        })
                        .collect::<io::Result<Vec<_>>>()?;
                    let named = dated(
                        &called(rules, chat, owner),
                        chat.messages.first().map(|message| message.at),
                        chat.messages.last().map(|message| message.at),
                        at.zone,
                    )?;
                    let same = match ask(rules, lead, at.selection, chat, &named, &known) {
                        Answer::Waiting => {
                            writer.counts.waiting += 1;
                            continue;
                        }
                        Answer::Same(at) => {
                            // With ids to go by, a chat they passed over is
                            // another chat, so what it holds is not this one's.
                            if rules.ids {
                                found.pieces.retain(|(piece, _)| !stored.contains(piece));
                            }
                            vec![stored[at]]
                        }
                        Answer::Separate => Vec::new(),
                    };
                    answers = true;
                    let not = stored
                        .iter()
                        .filter(|other| !same.contains(other))
                        .map(|other| journal.chats[*other].streams[0].clone())
                        .collect();
                    let answer = Answered::new(chat, owner, not);
                    writer.write(chat, &journal, &found, &same, Some(answer))?;
                }
            }
        }
        rows.extend_from_slice(&writer.rows[before..]);
        // The next pass finds these in the rows.
        for bound in writer.bound.values_mut() {
            bound.counts.clear();
        }
    }

    let Writer {
        rows,
        bound,
        counts,
        ..
    } = writer;
    let mut head = ProductPlan::new(rules.product);
    head.records = serde_json::to_value(&rows)?;
    head.skipped = counts.already + counts.edited;
    head.settles = answers;
    let mut plans = vec![head];
    for (stream, bound) in bound {
        if !bound.new.is_empty() {
            plans.push(place(
                rules,
                at.journal,
                &stream,
                bound,
                owner,
                at.zone,
                at.import_id,
            )?);
        }
    }
    let messages: usize = plans.iter().map(|plan| plan.entries).sum();
    for (key, count) in [("newchats", plans.len() - 1), ("messages", messages)] {
        if count > 0 {
            lead.asides.push(rules.detail(key, &count.to_string()));
        }
    }
    for (key, count) in [
        ("messagesalready", counts.already),
        ("messagesedited", counts.edited),
        ("heldwaiting", counts.waiting),
        ("heldlater", counts.later),
    ] {
        if count > 0 {
            lead.lines.push(rules.detail(key, &count.to_string()));
        }
    }
    Ok(plans)
}

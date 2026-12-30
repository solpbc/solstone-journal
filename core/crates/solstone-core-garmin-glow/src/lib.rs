// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Glow from a Garmin watch, on the phone, from the watch's messages until it is whole.
//!
//! The watch deletes its only copy of an item once the phone says it is done. So that is said only
//! after the item is checked and would outlast a power cut. A glow that is ready to send waits in
//! `sealed/<id>/parts`: its requests as `0`, `1`... and `finish`, its session, and the marks `watch`
//! and `opus`. What can't be used is kept in `aside`. The app takes both from there.

mod disk;
mod message;
#[cfg(test)]
mod tests;

pub use message::{HEADER, Kind, Message, tag};

use base64::{Engine, engine::general_purpose::STANDARD};
use disk::{Disk, Step, above, list, some};
use jiff::{Timestamp, tz::Offset};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use sha2::{Digest, Sha256};
use solstone_core_ogg_opus::{Prepared, Sound, prepare};
use std::{
    collections::{BTreeSet, HashSet},
    fmt::Display,
    fs, io,
    panic::{AssertUnwindSafe, catch_unwind},
    path::{Path, PathBuf},
    time::UNIX_EPOCH,
};

const PARTS: u16 = 64;
const PART: usize = 16_384;
const VOICE: usize = 400_000;
const NOTE: usize = 4_096;
const NOTES: usize = 256;
const NOTES_BYTES: usize = 262_144;
const SHORTEST_VOICE_MS: i64 = 3_000;
const DAY: i64 = 86_400_000;
const MONTH: i64 = 30 * DAY;

/// Three packets in a clip that the check takes as it is, when it works.
const PROBE: &[u8] = b"OggS\0\x02\0\0\0\0\0\0\0\0\x07\0\0\0\0\0\0\0\xca\x09v\xfd\x01\x13OpusHead\x01\x018\x01\x80>\0\0\0\0\0\
OggS\0\0\0\0\0\0\0\0\0\0\x07\0\0\0\x01\0\0\0\xf1-(\xb1\x01\x08OpusTags\
OggS\0\0\x80\x07\0\0\0\0\0\0\x07\0\0\0\x02\0\0\0{&G\x19\x02\x04\x04x\x01\x02\x03x\x01\x02\x03\
OggS\0\0@\x0b\0\0\0\0\0\0\x07\0\0\0\x03\0\0\0\xec\xc0,\xcd\x01\x04x\x01\x02\x03";

/// What a message brought.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Took {
    /// Nothing new and whole.
    Nothing,
    Item,
    /// An item, and with it at least one glow that is ready to send.
    Glow,
}

/// What to tell the watch about an item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Standing {
    pub item: String,
    pub next: u16,
    pub done: bool,
}

/// Something that failed and left a thing waiting, here or on the watch. For the app's log.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    pub at: &'static str,
    pub error: String,
}

/// Keeps one part, and its item once that is whole.
pub fn receive(root: &Path, message: &Message, now: i64) -> (Took, Vec<Problem>) {
    let mut inbox = Inbox::new(root, &prepare, &|_| Ok(()));
    let took = inbox.receive(message, now);
    (took, inbox.problems)
}

/// Where a message's item stands. Ask right before it is told.
pub fn standing(root: &Path, message: &Message) -> Standing {
    Inbox::new(root, &prepare, &|_| Ok(())).standing(message)
}

/// Finishes what was stopped halfway, and makes a glow of every window that is ready. Call it at
/// launch and before sending, because a window without its end record is ready a day after its last
/// item. Then send whatever is in `sealed`: the app can have been stopped before it was told.
pub fn leave(root: &Path, now: i64) -> Vec<Problem> {
    let mut inbox = Inbox::new(root, &prepare, &|_| Ok(()));
    inbox.leave(now);
    inbox.problems
}

struct Inbox<'a> {
    root: &'a Path,
    check: &'a dyn Fn(&[u8]) -> Prepared,
    disk: Disk<'a>,
    problems: Vec<Problem>,
    /// Whether this call has put a glow in `sealed`, or found the one it was to put there.
    made: bool,
}

/// An item that is safe: what the watch said of it, and what the check found.
#[derive(Clone, Deserialize, Serialize)]
struct Item {
    #[serde(skip)]
    id: String,
    kind: u8,
    session: String,
    opened: i64,
    zone: i16,
    at: i64,
    length: i64,
    continues: bool,
    got: i64,
    #[serde(default)]
    samples: i64,
    #[serde(default)]
    skipped: i64,
    #[serde(default)]
    from_start: bool,
    #[serde(default)]
    to_end: bool,
    /// False for an item that was empty or set aside.
    kept: bool,
}

impl Item {
    const VOICE: u8 = 1;
    const NOTE: u8 = 2;
    const END: u8 = 3;

    fn start(&self) -> i64 {
        self.at + (self.skipped / 48).min(self.length)
    }
}

#[derive(Deserialize, Serialize)]
struct End {
    items: Vec<String>,
    duration: i64,
}

/// The items a window brought, and when.
#[derive(Default, Deserialize, Serialize)]
struct Received {
    at: i64,
    items: Vec<String>,
}

/// A glow on its way out. It goes first until it is through.
#[derive(Deserialize, Serialize)]
struct Leaving {
    window: String,
    /// `None` when nothing of the window is worth a glow.
    id: Option<String>,
    items: Vec<String>,
    whole: bool,
}

#[derive(Deserialize, Serialize)]
struct Word {
    kind: String,
    value: String,
}

/// A note as the watch sends it.
#[derive(Deserialize)]
struct Tapped {
    text: String,
    category: String,
    parts: Vec<String>,
    word: Option<Word>,
    #[serde(default)]
    via_recent: bool,
}

/// A note as the journal takes it.
#[derive(Serialize)]
struct Note<'a> {
    id: &'a str,
    at_ms: u32,
    text: String,
    category: String,
    parts: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    word: Option<Word>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    via_recent: bool,
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum Sent {
    Voice {
        at_ms: i64,
        codec: &'static str,
        #[serde(skip_serializing_if = "std::ops::Not::not")]
        continues: bool,
        data: String,
    },
    Notes {
        data: String,
    },
}

#[derive(Serialize)]
struct Part<'a> {
    v: u8,
    source: &'static str,
    id: &'a str,
    index: usize,
    items: [Sent; 1],
}

#[derive(Serialize)]
struct Finish<'a> {
    v: u8,
    source: &'static str,
    id: &'a str,
    owner: bool,
    opened_at: String,
    duration_ms: i64,
    parts: usize,
    parts_sha256: String,
    device: &'static str,
}

/// One copy of a clip, and what the check says of it.
struct Copy {
    parts: Vec<Vec<u8>>,
    /// An unreadable slot on the watch comes as an empty part. A clip cut there can look whole.
    hole: bool,
    found: Prepared,
}

impl Copy {
    fn sound(&self) -> Option<&Sound> {
        match &self.found {
            Prepared::Sound(sound) => Some(sound),
            _ => None,
        }
    }
    fn samples(&self) -> u64 {
        self.sound().map_or(0, |sound| sound.samples)
    }
    fn damaged(&self) -> bool {
        self.sound().is_some_and(|sound| sound.damaged)
    }
    fn clean(&self) -> bool {
        self.sound().is_some() && !self.damaged() && !self.hole
    }
}

struct Placed {
    item: Item,
    at: i64,
    continues: bool,
}

impl Placed {
    fn until(&self) -> i64 {
        self.at + (self.item.samples + 47) / 48
    }
}

fn invalid(what: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, what)
}

fn json<T: DeserializeOwned>(path: &Path) -> io::Result<T> {
    Ok(serde_json::from_slice(&fs::read(path)?)?)
}

fn sha256(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

/// The name up to its first dot, which for everything about an item is the item's id.
fn stem(path: &Path) -> &str {
    let name = path.file_name().and_then(|name| name.to_str());
    name.map_or("", |name| name.split('.').next().unwrap_or(name))
}

fn is_text(text: &str, limit: usize) -> bool {
    !text.is_empty()
        && text.trim() == text
        && !text.chars().any(char::is_control)
        && text.encode_utf16().count() <= limit
}

/// The note as the journal takes it, or `None` when it wouldn't.
fn note(message: &Message, bytes: &[u8]) -> Option<Vec<u8>> {
    let tapped: Tapped = serde_json::from_slice(bytes).ok()?;
    let good = is_text(&tapped.text, 256)
        && ["feel", "body", "moment", "mind"].contains(&tapped.category.as_str())
        && (1..=8).contains(&tapped.parts.len())
        && tapped.parts[0] == tapped.category
        && tapped.parts.iter().all(|part| is_text(part, 96))
        && tapped.word.as_ref().is_none_or(|word| {
            ["person", "place", "project", "thing"].contains(&word.kind.as_str())
                && is_text(&word.value, 64)
        });
    if !good {
        return None;
    }
    serde_json::to_vec(&Note {
        id: &message.item,
        at_ms: message.at,
        text: tapped.text,
        category: tapped.category,
        parts: tapped.parts,
        word: tapped.word,
        via_recent: tapped.via_recent,
    })
    .ok()
}

fn end(bytes: &[u8]) -> Option<Vec<u8>> {
    let end: End = serde_json::from_slice(bytes).ok()?;
    (0..=DAY).contains(&end.duration).then_some(())?;
    serde_json::to_vec(&end).ok()
}

/// A glow that isn't its whole window: an id that is the same however often it is made.
fn later(window: &str, first: &str) -> String {
    let mut bytes = sha256(format!("{window}/{first}").as_bytes());
    bytes[6] = bytes[6] & 0x0f | 0x40;
    bytes[8] = bytes[8] & 0x3f | 0x80;
    message::uuid(&bytes[..16])
}

/// Each clip after the one before it. It continues that one only where no sound is missing.
fn place(clips: impl Iterator<Item = Item>) -> Vec<Placed> {
    let mut placed: Vec<Placed> = Vec::new();
    for item in clips {
        let before = placed.last();
        let at = item.start().max(before.map_or(0, Placed::until));
        let continues = item.continues
            && item.from_start
            && before.is_some_and(|before| {
                before.item.to_end && before.item.at + before.item.length == item.at
            });
        placed.push(Placed {
            item,
            at,
            continues,
        });
    }
    placed
}

fn newest(path: &Path) -> io::Result<i64> {
    let found = fs::metadata(path)?;
    let changed = found.modified()?.duration_since(UNIX_EPOCH);
    let mut newest = changed.map_or(0, |since| since.as_millis() as i64);
    if found.is_dir() {
        for inside in list(path)? {
            newest = newest.max(self::newest(&inside)?);
        }
    }
    Ok(newest)
}

impl<'a> Inbox<'a> {
    fn new(
        root: &'a Path,
        check: &'a dyn Fn(&[u8]) -> Prepared,
        step: &'a dyn Fn(Step) -> io::Result<()>,
    ) -> Self {
        Self {
            root,
            check,
            disk: Disk::new(root, step),
            problems: Vec::new(),
            made: false,
        }
    }

    fn problem(&mut self, at: &'static str, error: impl Display) {
        self.problems.push(Problem {
            at,
            error: error.to_string(),
        });
    }

    fn folder(&self, name: &str) -> PathBuf {
        self.root.join("garmin").join(name)
    }
    fn window(&self, id: &str) -> PathBuf {
        self.folder("windows").join(id)
    }
    fn list_of(&self, window: &str) -> PathBuf {
        self.folder("received").join(window)
    }
    fn aside(&self) -> PathBuf {
        self.root.join("aside")
    }

    fn put(&self, path: &Path, value: &impl Serialize) -> io::Result<()> {
        self.disk.put(path, &serde_json::to_vec(value)?)
    }

    /// `None` when there isn't one, and also when it is damaged: that says nothing, and must not
    /// hold up what comes after it.
    fn listed(&mut self, path: &Path) -> io::Result<Option<Received>> {
        let Some(bytes) = some(fs::read(path))? else {
            return Ok(None);
        };
        Ok(match serde_json::from_slice(&bytes) {
            Ok(list) => Some(list),
            Err(error) => {
                self.problem("received", error);
                None
            }
        })
    }

    fn taken(&mut self, window: &str) -> io::Result<Vec<String>> {
        let list = self.listed(&self.list_of(window))?;
        Ok(list.unwrap_or_default().items)
    }

    fn is_safe(&mut self, message: &Message) -> io::Result<bool> {
        let kept = self
            .window(&message.window)
            .join(format!("{}.item", message.item));
        Ok(kept.is_file() || self.taken(&message.window)?.contains(&message.item))
    }

    fn standing(&mut self, message: &Message) -> Standing {
        let dir = self.window(&message.window);
        let done = self.is_safe(message).unwrap_or(false) && self.disk.settle().is_ok();
        let parts = dir.join(&message.item);
        let next = if done {
            message.parts
        } else {
            // Every part is here and yet it isn't safe. Naming this one again has the watch wait.
            (0..message.parts)
                .find(|part| !parts.join(part.to_string()).is_file())
                .unwrap_or(message.part)
        };
        Standing {
            item: message.item.clone(),
            next,
            done,
        }
    }

    fn receive(&mut self, message: &Message, now: i64) -> Took {
        if matches!(message.kind, Kind::Hello | Kind::Words) || !message.whole {
            return Took::Nothing;
        }
        match self.take(message, now) {
            Ok(true) => {}
            Ok(false) => return Took::Nothing,
            Err(error) => {
                // No room, most likely. The watch still has it.
                self.problem("receive", error);
                return Took::Nothing;
            }
        }
        // The item is safe whatever happens from here, and leaving is tried again.
        self.leave(now);
        match self.made {
            true => Took::Glow,
            false => Took::Item,
        }
    }

    /// True once the item is whole and safe, and wasn't before.
    fn take(&mut self, message: &Message, now: i64) -> io::Result<bool> {
        if self.is_safe(message)? {
            return Ok(false);
        }
        let parts = self.window(&message.window).join(&message.item);
        let part = parts.join(message.part.to_string());
        if !part.is_file() {
            self.disk.put(&part, &message.payload)?;
        }
        let files: Vec<_> = (0..message.parts)
            .map(|part| parts.join(part.to_string()))
            .collect();
        if !files.iter().all(|file| file.is_file()) {
            return Ok(false);
        }
        self.keep(message, now, &files)
    }

    fn keep(&mut self, message: &Message, now: i64, files: &[PathBuf]) -> io::Result<bool> {
        let dir = self.window(&message.window);
        let path = |end: &str| dir.join(format!("{}.{end}", message.item));
        let (kind, limit) = match message.kind {
            Kind::Voice => (Item::VOICE, VOICE),
            Kind::Note => (Item::NOTE, NOTE),
            _ => (Item::END, PART),
        };
        let mut item = Item {
            id: message.item.clone(),
            kind,
            session: message.session.clone(),
            opened: message.opened,
            zone: message.zone,
            at: message.at.into(),
            length: message.length.into(),
            continues: message.continues,
            got: now,
            samples: 0,
            skipped: 0,
            from_start: false,
            to_end: false,
            kept: false,
        };
        let mut parts = files.iter().map(fs::read).collect::<io::Result<Vec<_>>>()?;
        if message.parts > PARTS
            || parts.iter().any(|part| part.len() > PART)
            || parts.iter().map(Vec::len).sum::<usize>() > limit
        {
            self.set_aside(&message.item, "", &parts)?;
        } else if message.kind != Kind::Voice {
            let bytes = parts.concat();
            let value = if message.kind == Kind::Note {
                match note(message, &bytes) {
                    Some(note) if self.has_room(&dir, note.len())? => Some(note),
                    _ => None,
                }
            } else {
                end(&bytes)
            };
            match value {
                Some(value) => {
                    self.disk.put(&path("json"), &value)?;
                    item.kept = true;
                }
                None => self.set_aside(&message.item, "", &parts)?,
            }
        } else {
            let again = path("again");
            let Some(copy) = self.copy(parts) else {
                return Ok(false);
            };
            let bad = copy.damaged() || matches!(copy.found, Prepared::Unusable);
            if bad && !copy.hole && !again.exists() {
                // The watch's own check can miss a bad copy, so ask once more from the start.
                self.disk.shift(above(&files[0]), &again)?;
                return Ok(false);
            }
            // Mostly the second copy is the same again.
            let mut first = None;
            if !copy.clean() && again.is_dir() {
                let before = (0..list(&again)?.len())
                    .map(|part| fs::read(again.join(part.to_string())))
                    .collect::<io::Result<Vec<_>>>()?;
                if before != copy.parts {
                    let Some(before) = self.copy(before) else {
                        return Ok(false);
                    };
                    first = Some(before);
                }
            }
            if !copy.clean()
                && (!matches!(copy.found, Prepared::NoSound) || copy.hole || first.is_some())
            {
                self.set_aside(&message.item, "", &copy.parts)?;
                if let Some(first) = &first {
                    self.set_aside(&message.item, "first-", &first.parts)?;
                }
            }
            // The second copy can be the worse one.
            let best = match &first {
                Some(first) if first.samples() > copy.samples() => first,
                _ => &copy,
            };
            if let Some(sound) = best.sound() {
                item.samples = sound.samples as i64;
                item.skipped = sound.skipped as i64;
                item.from_start = sound.from_start;
                item.to_end = sound.to_end && !best.hole;
                item.kept = true;
                self.disk.put(&path("ogg"), &sound.bytes)?;
            }
            parts = Vec::new();
        }
        drop(parts);
        self.put(&path("item"), &item)?;
        self.tidy(&dir, &message.item)?;
        Ok(true)
    }

    fn set_aside(&self, item: &str, name: &str, parts: &[Vec<u8>]) -> io::Result<()> {
        for (part, bytes) in parts.iter().enumerate() {
            let file = self.aside().join(item).join(format!("{name}{part}"));
            self.disk.put(&file, bytes)?;
        }
        Ok(())
    }

    fn has_room(&self, dir: &Path, size: usize) -> io::Result<bool> {
        let (mut count, mut total) = (0, size + 1);
        for note in self.items(dir)? {
            if note.kind == Item::NOTE && note.kept {
                count += 1;
                total += fs::metadata(dir.join(format!("{}.json", note.id)))?.len() as usize + 1;
            }
        }
        Ok(count < NOTES && total <= NOTES_BYTES)
    }

    /// `None` when the check couldn't run. That says nothing about the clip, which stays as it is.
    fn copy(&mut self, parts: Vec<Vec<u8>>) -> Option<Copy> {
        let run = |clip: &[u8]| catch_unwind(AssertUnwindSafe(|| (self.check)(clip))).ok();
        let found = match run(&parts.concat()) {
            Some(found) => found,
            // A check that still takes a good clip works, and it is this one it can't take.
            // It must not hold up everything the watch has after it.
            None => match run(PROBE) {
                Some(Prepared::Sound(sound)) if sound.bytes == PROBE => {
                    self.problem("clip", "the check failed on it");
                    Prepared::Unusable
                }
                _ => {
                    self.problem("check", "it doesn't run");
                    return None;
                }
            },
        };
        Some(Copy {
            hole: parts.iter().any(Vec::is_empty),
            parts,
            found,
        })
    }

    fn tidy(&self, dir: &Path, item: &str) -> io::Result<()> {
        self.disk.drop(&dir.join(item))?;
        self.disk.drop(&dir.join(format!("{item}.again")))
    }

    fn items(&self, dir: &Path) -> io::Result<Vec<Item>> {
        list(dir)?
            .iter()
            .filter(|path| path.extension().is_some_and(|end| end == "item"))
            .map(|path| {
                let mut item: Item = json(path)?;
                item.id = stem(path).to_owned();
                Ok(item)
            })
            .collect()
    }

    /// Finishes what was stopped halfway, and lets go of what is old.
    fn recover(&mut self, now: i64) -> io::Result<()> {
        if !self.root.join("garmin").is_dir() {
            return Ok(());
        }
        self.finish(now)?;
        self.each(|inbox, dir| {
            // The watch never finished these, and has long since let go of them.
            if inbox.items(dir)?.is_empty() && now - newest(dir)? > MONTH {
                inbox.disk.drop(dir)?;
            }
            Ok(())
        })?;
        for path in list(&self.folder("received"))? {
            let old = match self.listed(&path)? {
                Some(list) => now - list.at > MONTH,
                None => true,
            };
            if old || path.extension().is_some() {
                self.disk.drop(&path)?;
            }
        }
        Ok(())
    }

    /// One window that can't be read or packed must not hold up the others.
    fn each(&mut self, mut work: impl FnMut(&mut Self, &Path) -> io::Result<()>) -> io::Result<()> {
        for dir in list(&self.folder("windows"))? {
            if let Err(error) = work(self, &dir) {
                if self.folder("leaving").exists() {
                    return Err(error); // halfway out, and it goes first next time
                }
                self.problem("window", error);
            }
        }
        Ok(())
    }

    fn leave(&mut self, now: i64) {
        let left = self.recover(now).and_then(|()| {
            self.each(|inbox, dir| match inbox.pack(dir, now)? {
                true => inbox.finish(now),
                false => Ok(()),
            })
        });
        if let Err(error) = left {
            self.problem("leave", error);
        }
    }

    /// Puts a window that is ready together. False when it isn't.
    fn pack(&mut self, dir: &Path, now: i64) -> io::Result<bool> {
        let window = stem(dir).to_owned();
        let items = self.items(dir)?;
        let Some(last) = items.iter().map(|item| item.got).max() else {
            return Ok(false);
        };
        let end = items
            .iter()
            .find(|item| item.kind == Item::END && item.kept);
        let end: Option<End> = end
            .map(|end| json(&dir.join(format!("{}.json", end.id))))
            .transpose()?;
        let here: BTreeSet<_> = items.iter().map(|item| item.id.clone()).collect();
        let taken = self.taken(&window)?;
        let whole = end.as_ref().is_some_and(|end| {
            let known = |id| here.contains(id) || taken.contains(id);
            end.items.iter().all(known)
        });
        // Either way: a clock that was wrong and is put right must not hold it for years.
        let waited = (now - last).abs();
        if !whole && waited < DAY {
            return Ok(false);
        }

        let mut media: Vec<_> = items
            .into_iter()
            .filter(|item| item.kept && item.kind != Item::END)
            .collect();
        media.sort_by(|a, b| (a.start(), a.at, &a.id).cmp(&(b.start(), b.at, &b.id)));
        let first = media.first().cloned();
        let (notes, clips): (Vec<_>, Vec<_>) =
            media.into_iter().partition(|item| item.kind == Item::NOTE);
        let voice = place(clips.into_iter());
        let duration = [
            end.as_ref().map(|end| end.duration),
            notes.iter().map(|note| note.at).max(),
            voice.last().map(Placed::until),
        ]
        .into_iter()
        .flatten()
        .fold(0, i64::max);
        let short = notes.is_empty() && duration < SHORTEST_VOICE_MS;
        // Without its end record, more of a short one may still come.
        if short && first.is_some() && end.is_none() && waited < MONTH {
            return Ok(false);
        }
        let mut id = None;
        if let Some(first) = first.filter(|_| !short) {
            let all = end
                .as_ref()
                .is_some_and(|end| end.items.iter().all(|item| here.contains(item)));
            let name = if all {
                window.clone()
            } else {
                later(&window, &first.id)
            };
            let packing = self.folder("packing");
            self.disk.drop(&packing)?;
            self.write(
                &packing.join(&name).join("parts"),
                dir,
                &name,
                &first,
                voice,
                &notes,
                duration,
            )?;
            id = Some(name);
        }
        // From here on this glow is on its way, whatever happens.
        let leaving = Leaving {
            window,
            id,
            items: here.into_iter().collect(),
            whole,
        };
        self.put(&self.folder("leaving"), &leaving)?;
        Ok(true)
    }

    #[allow(clippy::too_many_arguments)]
    fn write(
        &self,
        out: &Path,
        dir: &Path,
        id: &str,
        first: &Item,
        voice: Vec<Placed>,
        notes: &[Item],
        duration: i64,
    ) -> io::Result<()> {
        let mut hash = Sha256::new();
        let mut index = 0;
        let mut part = |item: Sent| {
            let body = serde_json::to_vec(&Part {
                v: 1,
                source: "glow",
                id,
                index,
                items: [item],
            })?;
            self.disk.put(&out.join(index.to_string()), &body)?;
            hash.update(sha256(&body));
            index += 1;
            io::Result::Ok(())
        };
        let has_voice = !voice.is_empty();
        for clip in voice {
            part(Sent::Voice {
                at_ms: clip.at,
                codec: "opus",
                continues: clip.continues,
                data: STANDARD.encode(fs::read(dir.join(format!("{}.ogg", clip.item.id)))?),
            })?;
        }
        if !notes.is_empty() {
            let mut lines = Vec::new();
            for note in notes {
                lines.extend(fs::read(dir.join(format!("{}.json", note.id)))?);
                lines.push(b'\n');
            }
            part(Sent::Notes {
                data: STANDARD.encode(lines),
            })?;
        }
        self.disk
            .put(&out.join("session"), first.session.as_bytes())?;
        self.disk.put(&out.join("watch"), &[1])?;
        if has_voice {
            self.disk.put(&out.join("opus"), &[1])?;
        }
        let zone = Offset::from_seconds(i32::from(first.zone) * 60)
            .map_err(|_| invalid("the window's zone"))?;
        let opened =
            Timestamp::from_millisecond(first.opened).map_err(|_| invalid("the window's time"))?;
        let finish = Finish {
            v: 1,
            source: "glow",
            id,
            owner: true,
            opened_at: format!("{:.3}", opened.display_with_offset(zone)),
            duration_ms: duration,
            parts: index,
            parts_sha256: hash.finalize().iter().map(|b| format!("{b:02x}")).collect(),
            device: "watch",
        };
        self.put(&out.join("finish"), &finish)
    }

    /// Takes the glow that is on its way the rest of it. Every step can be done twice.
    fn finish(&mut self, now: i64) -> io::Result<()> {
        let path = self.folder("leaving");
        let Some(bytes) = some(fs::read(&path))? else {
            return Ok(());
        };
        let leaving: Leaving = match serde_json::from_slice(&bytes) {
            Ok(leaving) => leaving,
            Err(error) => {
                // What it named is still in its window, or in the list of what came.
                self.problem("leaving", error);
                self.disk.drop(&path)?;
                return Ok(());
            }
        };
        let mut items = self.taken(&leaving.window)?;
        let known: HashSet<_> = items.iter().cloned().collect();
        items.extend(
            leaving
                .items
                .iter()
                .filter(|id| !known.contains(*id))
                .cloned(),
        );
        self.put(&self.list_of(&leaving.window), &Received { at: now, items })?;
        if let Some(id) = &leaving.id {
            let packed = self.folder("packing").join(id);
            let sealed = self.root.join("sealed").join(id);
            // This one first: the app may be taking that glow away.
            let waiting = some(fs::read(sealed.join("parts/finish")))?;
            // Without this file it was being removed when the app was stopped.
            let finish = some(fs::read(packed.join("parts/finish")))?;
            if let Some(finish) = finish.filter(|finish| waiting.as_ref() != Some(finish)) {
                if sealed.exists() {
                    // Sent again after a month or more, while the first is still waiting here.
                    let short: String = sha256(&finish)[..4]
                        .iter()
                        .map(|byte| format!("{byte:02x}"))
                        .collect();
                    let other = self.aside().join(id).join(short);
                    if !other.exists() {
                        self.disk.shift(&packed, &other)?;
                    }
                } else {
                    self.disk.shift(&packed, &sealed)?;
                }
            }
            self.disk.drop(&packed.join("parts/finish"))?; // first, so that half of it is never a glow
            self.disk.drop(&packed)?;
            self.made |= sealed.exists();
        }
        let dir = self.window(&leaving.window);
        for item in &leaving.items {
            for end in ["ogg", "json", "item"] {
                self.disk.drop(&dir.join(format!("{item}.{end}")))?;
            }
            self.tidy(&dir, item)?;
        }
        if leaving.whole || list(&dir)?.is_empty() {
            self.disk.drop(&dir)?;
        }
        self.disk.drop(&path)
    }
}

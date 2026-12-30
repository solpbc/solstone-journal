// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use serde_json::{Value, json};
use std::{
    cell::{Cell, RefCell},
    collections::BTreeMap,
    sync::atomic::{AtomicBool, AtomicU32, Ordering},
    thread,
};

const HOUR: i64 = 3_600_000;
const START: i64 = 1_780_000_000_000;

type Id = [u8; 16];
type Check = Box<dyn Fn(&[u8]) -> Prepared>;

fn new_id() -> Id {
    static NEXT: AtomicU32 = AtomicU32::new(1);
    let mut id = [0; 16];
    (id[6], id[8]) = (0x40, 0x80);
    id[12..].copy_from_slice(&NEXT.fetch_add(1, Ordering::Relaxed).to_be_bytes());
    id
}

/// Stands in for the shared check: "known,ms,skipped|sound", or its other answers as N, L and U.
fn pretend(clip: &[u8]) -> Prepared {
    let text = String::from_utf8_lossy(clip);
    let head = match clip == PROBE {
        true => "3,60,0",
        false => text.split('|').next().unwrap(),
    };
    match head {
        "N" => Prepared::NoSound,
        "L" => Prepared::TooLong,
        "U" | "" => Prepared::Unusable,
        _ => {
            let got: Vec<u64> = head.split(',').map(|n| n.parse().unwrap()).collect();
            Prepared::Sound(Sound {
                bytes: clip.to_vec(),
                samples: got[1] * 48,
                skipped: got[2] * 48,
                from_start: got[0] & 1 != 0,
                to_end: got[0] & 2 != 0,
                damaged: got[0] & 4 != 0,
            })
        }
    }
}

struct Phone {
    _base: tempfile::TempDir,
    root: PathBuf,
    now: Cell<i64>,
    check: RefCell<Check>,
    checks: Cell<usize>,
    /// Folders with a name in them that a power cut could still take.
    unflushed: RefCell<BTreeSet<PathBuf>>,
    /// Folders something was moved out of, and where to. The flush of the first makes that final.
    moved: RefCell<Vec<(PathBuf, PathBuf)>>,
    /// Every change on disk so far.
    steps: RefCell<Vec<Step>>,
    /// The change that fails, counted from 1.
    stop_at: Cell<usize>,
    /// It fails because the app is killed there, and not for want of room.
    kill: bool,
    dead: Cell<bool>,
    problems: RefCell<Vec<&'static str>>,
}

impl Phone {
    fn new() -> Self {
        Self::stopped(0, false)
    }

    fn stopped(at: usize, kill: bool) -> Self {
        // Thousands of flushed writes: in memory where the machine has a folder for that.
        let memory = Path::new("/dev/shm");
        let base = match memory.is_dir() {
            true => tempfile::tempdir_in(memory),
            false => tempfile::tempdir(),
        }
        .unwrap();
        Self {
            root: base.path().join("glow"),
            _base: base,
            now: Cell::new(START),
            check: RefCell::new(Box::new(pretend)),
            checks: Cell::new(0),
            unflushed: RefCell::default(),
            moved: RefCell::default(),
            steps: RefCell::default(),
            stop_at: Cell::new(at),
            kill,
            dead: Cell::new(false),
            problems: RefCell::default(),
        }
    }

    fn with<T>(&self, work: impl FnOnce(&mut Inbox) -> T) -> T {
        let check = self.check.borrow();
        let check = |clip: &[u8]| {
            self.checks.set(self.checks.get() + 1);
            check(clip)
        };
        let step = |step: Step| {
            self.steps.borrow_mut().push(step.clone());
            if self.dead.get() {
                return Err(io::Error::other("killed before this"));
            }
            if self.steps.borrow().len() == self.stop_at.get() {
                self.dead.set(self.kill);
                // A folder goes a file at a time, and the app can be stopped after any of them.
                if let (true, Step::Remove(path)) = (self.kill, &step) {
                    let _ = fs::remove_file(path.join("parts/0"));
                }
                return Err(io::Error::from(io::ErrorKind::StorageFull));
            }
            match &step {
                Step::Folder(path) => {
                    self.unflushed.borrow_mut().insert(above(path).into());
                }
                Step::Move(from, to) => {
                    if from.extension().is_none_or(|end| end != "tmp") {
                        self.all_is_flushed();
                        let pair = (above(from).into(), above(to).into());
                        self.moved.borrow_mut().push(pair);
                    }
                    self.unflushed.borrow_mut().insert(above(to).into());
                }
                Step::Flush(path) => {
                    let mut unflushed = self.unflushed.borrow_mut();
                    unflushed.remove(path);
                    self.moved.borrow_mut().retain(|(from, to)| {
                        let kept = !unflushed.iter().any(|folder| to.starts_with(folder));
                        assert!(from != path || kept, "{to:?} after {from:?}");
                        from != path
                    });
                }
                Step::Remove(_) => self.all_is_flushed(),
                Step::Write(_) => {}
            }
            Ok(())
        };
        let mut inbox = Inbox::new(&self.root, &check, &step);
        let done = work(&mut inbox);
        let said = inbox.problems.iter().map(|problem| problem.at);
        self.problems.borrow_mut().extend(said);
        done
    }

    /// Before anything is called safe, and before anything is removed.
    fn all_is_flushed(&self) {
        let (unflushed, steps) = (self.unflushed.borrow(), self.steps.borrow().len());
        assert!(unflushed.is_empty(), "{unflushed:?} at {steps}");
    }

    /// True when it made a glow. An app looks in `sealed` for that.
    fn leave(&self) -> bool {
        self.with(|inbox| {
            inbox.leave(self.now.get());
            inbox.made
        })
    }

    fn start_again(&self) {
        self.dead.set(false);
        disk::forget(&self.root);
    }

    fn made(&self) -> Vec<Made> {
        let mut made: Vec<_> = list(&self.root.join("sealed"))
            .unwrap()
            .iter()
            .map(|dir| Made::read(dir))
            .collect();
        made.sort_by(|a, b| a.words[0].cmp(&b.words[0]));
        made
    }
    fn words(&self) -> Vec<Vec<String>> {
        self.made().into_iter().map(|made| made.words).collect()
    }
    fn names(&self, folder: &str) -> Vec<String> {
        let found = list(&self.root.join(folder)).unwrap();
        found
            .iter()
            .map(|path| path.file_name().unwrap().to_str().unwrap().to_owned())
            .collect()
    }
    fn windows(&self) -> Vec<String> {
        self.names("garmin/windows")
    }
    /// Nothing is left of what has gone: no window, no glow half made, no file half written.
    fn is_tidy(&self) -> bool {
        let packing = self.root.join("garmin/packing");
        self.windows().is_empty()
            && list(&packing).unwrap().is_empty()
            && self.files().keys().all(|path| {
                path.extension().is_none_or(|end| end != "tmp") && !path.ends_with("garmin/leaving")
            })
    }
    /// Every file there is, by its path.
    fn files(&self) -> BTreeMap<PathBuf, Vec<u8>> {
        fn add(path: &Path, to: &mut BTreeMap<PathBuf, Vec<u8>>) {
            for path in list(path).unwrap() {
                match path.is_dir() {
                    true => add(&path, to),
                    false => drop(to.insert(path.clone(), fs::read(&path).unwrap())),
                }
            }
        }
        let mut files = BTreeMap::new();
        add(&self.root, &mut files);
        files
    }
}

/// A glow that is ready to send.
struct Made {
    id: String,
    session: String,
    watch: bool,
    finish: Value,
    opus: bool,
    voices: Vec<String>,
    starts: Vec<u64>,
    continues: Vec<bool>,
    notes: Vec<Value>,
    words: Vec<String>,
}

impl Made {
    fn read(dir: &Path) -> Self {
        let id = stem(dir).to_owned();
        let parts = dir.join("parts");
        let finish: Value = json(&parts.join("finish")).unwrap();
        let mut hash = Sha256::new();
        let items: Vec<Value> = (0..finish["parts"].as_u64().unwrap())
            .map(|index| {
                let bytes = fs::read(parts.join(index.to_string())).unwrap();
                hash.update(sha256(&bytes));
                let part: Value = serde_json::from_slice(&bytes).unwrap();
                assert_eq!((&part["id"], &part["index"]), (&json!(id), &json!(index)));
                assert_eq!(part["items"].as_array().unwrap().len(), 1);
                part["items"][0].clone()
            })
            .collect();
        assert_eq!(finish["parts_sha256"], format!("{:x}", hash.finalize()));
        let text = |item: &Value| {
            String::from_utf8(STANDARD.decode(item["data"].as_str().unwrap()).unwrap()).unwrap()
        };
        let clips: Vec<_> = items.iter().filter(|i| i["kind"] == "voice").collect();
        let voices: Vec<_> = clips
            .iter()
            .map(|clip| text(clip).split_once('|').unwrap().1.to_owned())
            .collect();
        let notes: Vec<Value> = items
            .iter()
            .filter(|item| item["kind"] == "notes")
            .flat_map(|item| {
                let lines = text(item);
                let lines = lines
                    .lines()
                    .map(|line| serde_json::from_str(line).unwrap());
                lines.collect::<Vec<_>>()
            })
            .collect();
        let tapped = notes.iter().map(|n| n["text"].as_str().unwrap().to_owned());
        Self {
            session: fs::read_to_string(parts.join("session")).unwrap(),
            watch: parts.join("watch").exists(),
            opus: parts.join("opus").exists(),
            starts: clips.iter().map(|c| c["at_ms"].as_u64().unwrap()).collect(),
            continues: clips.iter().map(|c| c["continues"] == true).collect(),
            words: voices.iter().cloned().chain(tapped).collect(),
            id,
            finish,
            voices,
            notes,
        }
    }
}

#[derive(Clone)]
struct Sending {
    kind: u8,
    at: u32,
    length: u32,
    parts: Vec<Vec<u8>>,
    continues: bool,
    id: Id,
}

impl Sending {
    fn new(kind: u8, at: u32, length: u32, parts: &[&[u8]]) -> Self {
        Self {
            kind,
            at,
            length,
            parts: parts.iter().map(|part| part.to_vec()).collect(),
            continues: false,
            id: new_id(),
        }
    }
    fn id(&self) -> String {
        message::uuid(&self.id)
    }
}

/// The watch's side: it sends what the phone hasn't called safe, and keeps nothing else.
struct Window<'a> {
    phone: &'a Phone,
    id: Id,
    items: RefCell<Vec<Sending>>,
    safe: RefCell<HashSet<Id>>,
}

const SESSION: Id = *b"sessio\x40\x00\x80session";

impl<'a> Window<'a> {
    fn new(phone: &'a Phone) -> Self {
        Self::again(phone, new_id())
    }
    fn again(phone: &'a Phone, id: Id) -> Self {
        Self {
            phone,
            id,
            items: RefCell::default(),
            safe: RefCell::default(),
        }
    }
    fn id(&self) -> String {
        message::uuid(&self.id)
    }
    fn items(&self) -> Vec<Sending> {
        self.items.borrow().clone()
    }

    fn raw(&self, item: &Sending, part: usize, flags: u8) -> Vec<u8> {
        let payload = &item.parts[part];
        let mut out = b"SLG1\x01".to_vec();
        let flags = flags | if item.continues { 64 } else { 0 };
        out.extend([flags, item.kind, 0]);
        out.extend([SESSION, self.id, item.id].concat());
        out.extend(1_779_999_000_000i64.to_be_bytes());
        out.extend((-420i16).to_be_bytes());
        out.extend((part as u16).to_be_bytes());
        out.extend((item.parts.len() as u16).to_be_bytes());
        out.extend(item.at.to_be_bytes());
        out.extend(item.length.to_be_bytes());
        out.extend((payload.len() as u16).to_be_bytes());
        out.extend(tag(payload).to_be_bytes());
        out.extend(payload);
        out
    }

    /// The part that is wanted next, and whether the item is done. Nothing from a dead phone.
    fn hand(&self, item: &Sending, raw: &[u8]) -> Option<(u16, bool)> {
        let message = Message::parse(raw).unwrap();
        self.phone
            .with(|inbox| inbox.receive(&message, self.phone.now.get()));
        let standing = self.phone.with(|inbox| inbox.standing(&message));
        if self.phone.dead.get() {
            return None;
        }
        assert_eq!(standing.item, item.id());
        if standing.done {
            self.phone.all_is_flushed();
            self.safe.borrow_mut().insert(item.id);
        }
        Some((standing.next, standing.done))
    }
    fn send(&self, item: &Sending, part: usize) -> Option<(u16, bool)> {
        self.hand(item, &self.raw(item, part, 0))
    }

    /// Sends every item that isn't safe, part by part as the phone asks, for a while.
    fn push_only(&self, items: &[Sending]) {
        for item in items {
            let mut part = 0;
            for _ in 0..item.parts.len() * 2 + 2 {
                if self.is_safe(item) {
                    break;
                }
                let Some((next, _)) = self.send(item, part) else {
                    return;
                };
                part = usize::from(next).min(item.parts.len() - 1);
            }
        }
    }
    fn push(&self) {
        self.push_only(&self.items());
    }
    fn is_safe(&self, item: &Sending) -> bool {
        self.safe.borrow().contains(&item.id)
    }
    fn all_safe(&self) -> bool {
        self.items().iter().all(|item| self.is_safe(item))
    }

    fn add(&self, item: Sending) -> Sending {
        self.items.borrow_mut().push(item.clone());
        item
    }
    /// `says` is what the pretend check finds in it.
    fn clip(&self, at: u32, length: u32, says: &str, pieces: usize) -> Sending {
        let parts: Vec<_> = says
            .as_bytes()
            .chunks(says.len().div_ceil(pieces))
            .collect();
        self.add(Sending::new(1, at, length, &parts))
    }
    fn voice(&self, at: u32, length: u32, name: &str) -> Sending {
        self.clip(at, length, &format!("3,{length},0|{name}"), 2)
    }
    fn more(&self, at: u32, length: u32, says: &str) -> Sending {
        let mut item = self.clip(at, length, says, 2);
        item.continues = true;
        *self.items.borrow_mut().last_mut().unwrap() = item.clone();
        item
    }
    fn note(&self, at: u32, text: &str) -> Sending {
        let note = format!(
            r#"{{"text":"{text}","category":"mind","parts":["mind","thinking"],"word":{{"kind":"person","value":"Zoe"}}}}"#
        );
        self.add(Sending::new(2, at, 0, &[note.as_bytes()]))
    }
    fn end(&self, duration: u32) -> Sending {
        let items: Vec<_> = self.items().iter().map(Sending::id).collect();
        let end = json!({"items": items, "duration": duration}).to_string();
        self.add(Sending::new(3, duration, 0, &[end.as_bytes()]))
    }
}

#[test]
fn parts_in_any_order_are_safe_only_when_whole() {
    let phone = Phone::new();
    let watch = Window::new(&phone);
    let clip = watch.clip(0, 9000, "3,9000,0|one", 4);
    let end = watch.end(9000);
    assert_eq!(watch.send(&clip, 3), Some((0, false)));
    assert_eq!(watch.send(&clip, 2), Some((0, false)));
    assert_eq!(watch.send(&clip, 2), Some((0, false)));
    // A damaged part changes nothing, and the same one is wanted next.
    let mut raw = watch.raw(&clip, 0, 0);
    *raw.last_mut().unwrap() += 1;
    assert_eq!(watch.hand(&clip, &raw), Some((0, false)));
    assert_eq!(watch.send(&clip, 0), Some((1, false)));
    assert_eq!(phone.checks.get(), 0);
    assert_eq!(watch.send(&clip, 1), Some((4, true)));
    assert!(phone.made().is_empty());
    // Its parts are gone once it is whole.
    let window = format!("garmin/windows/{}", watch.id());
    let kept = ["item", "ogg"].map(|end| format!("{}.{end}", clip.id()));
    assert_eq!(phone.names(&window), kept);
    watch.push_only(&[end]);
    let glow = phone.made().pop().unwrap();
    assert_eq!(glow.id, watch.id());
    assert_eq!(glow.session, message::uuid(&SESSION));
    assert!(glow.watch);
    assert_eq!(glow.voices, ["one"]);
    let mut finish = glow.finish;
    finish.as_object_mut().unwrap().remove("parts_sha256");
    assert_eq!(
        finish,
        json!({"v":1,"source":"glow","id":watch.id(),"owner":true,"device":"watch","parts":1,
            "opened_at":"2026-05-28T13:10:00.000-07:00","duration_ms":9000})
    );
    assert!(glow.opus && phone.windows().is_empty());
    assert_eq!(phone.checks.get(), 1);
}

#[test]
fn only_its_own_messages_are_read() {
    let phone = Phone::new();
    let watch = Window::new(&phone);
    let good = watch.raw(&watch.voice(0, 5000, "one"), 0, 20);
    let message = Message::parse(&good).unwrap();
    assert!(message.reply_wanted && message.background && message.whole);
    for (at, to) in [
        (0, 0),
        (4, 2),
        (6, 0),
        (6, 6),
        (14, 0x10),
        (30, 0x10),
        (46, 0x10),
        (48, 0x40),
        (56, 0x7f),
        (64, 0x7f),
        (67, 9),
    ] {
        let mut raw = good.clone();
        raw[at] = to;
        assert!(Message::parse(&raw).is_none(), "{at}");
    }
    assert!(Message::parse(&good[..81]).is_none());
    assert!(!Message::parse(&good[..good.len() - 1]).unwrap().whole);
    let mut words = vec![0; HEADER];
    words[..7].copy_from_slice(b"SLG1\x01\x04\x05");
    words[67] = 3;
    let words = Message::parse(&words).unwrap();
    assert_eq!((words.kind, words.part), (Kind::Words, 3));
    let took = phone.with(|inbox| inbox.receive(&words, START));
    assert_eq!(took, Took::Nothing);
    assert!(!phone.root.exists());
}

/// Runs a story once for every change on disk, stopped at that one, then lets it go on.
fn stopped_everywhere(story: impl Fn(&Phone, &Window), check: impl Fn(&Phone, &Window, &str)) {
    for kill in [false, true] {
        let mut at = 1;
        loop {
            let phone = Phone::stopped(at, kill);
            let watch = Window::new(&phone);
            for attempt in 0..2 {
                phone.now.set(START.max(phone.now.get()));
                story(&phone, &watch);
                phone.start_again();
                // Whatever the watch was told is safe is on the phone, or in a glow.
                let old = phone.now.get() > START + MONTH; // the list of what came is gone
                let glow = phone.root.join("sealed").join(watch.id());
                let glow = old && glow.join("parts/finish").is_file();
                let kept = phone.files();
                for id in watch.safe.borrow().iter() {
                    let id = message::uuid(id);
                    let inbox = kept.iter().filter(|(path, _)| {
                        path.starts_with(phone.root.join("garmin"))
                            && path.extension().is_none_or(|end| end != "tmp")
                    });
                    let found = inbox.into_iter().any(|(path, bytes)| {
                        path.ends_with(format!("{id}.item"))
                            || above(path).ends_with("received")
                                && String::from_utf8_lossy(bytes).contains(&id)
                    });
                    assert!(glow || found, "kill {kill}, {at}, attempt {attempt}");
                }
            }
            let stopped = phone.steps.borrow().len() >= at;
            phone.stop_at.set(0);
            story(&phone, &watch);
            check(&phone, &watch, &format!("kill {kill}, {at}"));
            if !stopped {
                break;
            }
            at += 1;
        }
        assert!(at > 60, "{at}");
    }
}

fn once(phone: &Phone, words: &[&str], at: &str) {
    let mut found = phone.words().concat();
    found.sort();
    assert_eq!(found, words, "{at}");
    assert!(phone.is_tidy(), "{at} {:?}", phone.files().keys());
}

fn three(watch: &Window, clip: &str) {
    if watch.items().is_empty() {
        watch.clip(0, 9000, clip, 1);
        watch.note(9500, "b");
        watch.end(10_000);
    }
}

#[test]
fn nothing_is_lost_or_doubled_wherever_it_stops() {
    stopped_everywhere(
        |phone, watch| {
            three(watch, "7,9000,0|a");
            watch.push();
            phone.leave();
        },
        |phone, watch, at| {
            once(phone, &["a", "b"], at);
            assert_eq!(phone.made()[0].id, watch.id());
            assert!(watch.all_safe(), "{at}");
        },
    );
}

#[test]
fn a_window_that_leaves_in_two_is_whole_wherever_it_stops() {
    // Without the end record, a day later, and then the rest of it.
    stopped_everywhere(
        |phone, watch| {
            three(watch, "3,9000,0|a");
            watch.push_only(&watch.items()[..1]);
            phone.now.set(phone.now.get().max(START + 25 * HOUR));
            phone.leave();
            watch.push();
            phone.leave();
        },
        |phone, watch, at| {
            once(phone, &["a", "b"], at);
            assert!(watch.all_safe(), "{at}");
        },
    );
}

#[test]
fn the_better_copy_is_kept_wherever_it_stops() {
    stopped_everywhere(
        |phone, watch| {
            if watch.items().is_empty() {
                watch.clip(0, 9000, "4,9000,0|a", 1);
                watch.end(10_000);
            }
            let clip = &watch.items()[0];
            let mut worse = clip.clone();
            worse.parts = vec![b"4,2000,0|b".to_vec()];
            for copy in [clip, &worse] {
                if !watch.is_safe(clip) {
                    watch.send(copy, 0);
                }
            }
            watch.push();
            phone.leave();
        },
        |phone, watch, at| {
            let made = phone.made();
            assert_eq!(made.len(), 1, "{at}");
            assert!(phone.is_tidy(), "{at}");
            // Stopped before the first was moved, it is the second that is asked for twice.
            let kept = phone.names(&format!("aside/{}", watch.items()[0].id()));
            assert!(kept.contains(&"0".to_owned()), "{at}");
            if kept.contains(&"first-0".to_owned()) {
                assert_eq!(made[0].voices, ["a"], "{at}");
            }
        },
    );
}

#[test]
fn the_same_window_a_month_later_is_kept_apart_wherever_it_stops() {
    a_month_later(false);
}

#[test]
fn the_same_glow_a_month_later_goes_wherever_it_stops() {
    a_month_later(true);
}

/// The window comes again while its first glow still waits here: the same items, or another.
fn a_month_later(same: bool) {
    let seconds = RefCell::new(BTreeMap::new());
    stopped_everywhere(
        |phone, watch| {
            if watch.items().is_empty() {
                watch.note(9500, "a");
                watch.end(10_000);
            }
            watch.push();
            phone.leave();
            if !watch.all_safe() {
                return;
            }
            phone.now.set(START + 40 * DAY);
            phone.leave();
            let mut seconds = seconds.borrow_mut();
            let (items, safe) = seconds.entry(watch.id).or_insert_with(|| {
                let second = Window::again(phone, watch.id);
                if same {
                    return (watch.items(), HashSet::new());
                }
                second.note(9600, "b");
                second.end(10_000);
                (second.items(), HashSet::new())
            });
            let second = Window::again(phone, watch.id);
            second.items.replace(items.clone());
            second.safe.replace(safe.clone());
            second.push();
            *safe = second.safe.take();
            phone.leave();
        },
        |phone, watch, at| {
            let made = phone.made();
            assert_eq!(phone.words(), [["a"]], "{at}");
            assert_eq!(made[0].id, watch.id());
            assert_eq!(seconds.borrow()[&watch.id].1.len(), 2, "{at}");
            let kept = phone.names(&format!("aside/{}", watch.id()));
            assert!(phone.is_tidy(), "{at}");
            assert_eq!(kept.len(), usize::from(!same), "{at}");
            if same {
                return;
            }
            let part = phone.root.join("aside").join(watch.id()).join(&kept[0]);
            let part: Value = json(&part.join("parts/0")).unwrap();
            let notes = STANDARD.decode(part["items"][0]["data"].as_str().unwrap());
            let notes: Value = serde_json::from_slice(&notes.unwrap()).unwrap();
            assert_eq!(notes["text"], "b", "{at}");
        },
    );
}

#[test]
fn two_that_leave_at_once_are_whole_wherever_it_stops() {
    // Each a day later without its end record, and then the rest of it.
    let others = RefCell::new(BTreeMap::new());
    stopped_everywhere(
        |phone, watch| {
            let mut others = others.borrow_mut();
            let (id, items, safe) = others.entry(watch.id).or_insert_with(|| {
                let other = Window::new(phone);
                for (watch, name) in [(watch, "a"), (&other, "b")] {
                    watch.note(0, &format!("{name}1"));
                    watch.note(100, &format!("{name}2"));
                    watch.end(200);
                }
                (other.id, other.items(), HashSet::new())
            });
            let other = Window::again(phone, *id);
            other.items.replace(items.clone());
            other.safe.replace(safe.clone());
            for watch in [watch, &other] {
                watch.push_only(&watch.items()[..1]);
            }
            phone.now.set(phone.now.get().max(START + 25 * HOUR));
            phone.leave();
            for watch in [watch, &other] {
                watch.push();
            }
            phone.leave();
            *safe = other.safe.take();
        },
        |phone, watch, at| {
            once(phone, &["a1", "a2", "b1", "b2"], at);
            assert!(watch.all_safe(), "{at}");
        },
    );
}

#[test]
fn a_glow_that_was_stopped_on_its_way_is_told_of_later() {
    let story = |stop_at| {
        let phone = Phone::stopped(stop_at, true);
        let watch = Window::new(&phone);
        watch.note(0, "one");
        watch.end(100);
        watch.push();
        phone
    };
    let whole = story(0);
    let steps = whole.steps.borrow();
    let into_sealed =
        |step: &Step| matches!(step, Step::Move(_, path) if above(path).ends_with("sealed"));
    let at = steps.iter().position(into_sealed).unwrap() + 1;
    // Right before it is moved, and right after.
    for (stop_at, made) in [(at, 0), (at + 1, 1)] {
        let phone = story(stop_at);
        assert_eq!(phone.made().len(), made);
        phone.start_again();
        phone.steps.borrow_mut().clear();
        assert!(phone.leave());
        // On disk before its items go, wherever it stopped.
        let steps = phone.steps.take();
        let sealed = Step::Flush(phone.root.join("sealed"));
        let sealed = steps.iter().position(|step| *step == sealed).unwrap();
        let is_item = |step: &Step| matches!(step, Step::Remove(path) if above(above(path)).ends_with("windows"));
        assert!(sealed < steps.iter().position(is_item).unwrap());
        assert_eq!(phone.words(), [["one"]]);
        assert!(phone.is_tidy());
        assert!(!phone.leave());
    }
}

#[test]
fn a_glow_half_removed_is_never_sent() {
    // The same glow a month later. It is stopped while that one goes, and the app takes the first.
    let story = |stop_at| {
        let phone = Phone::stopped(0, true);
        let watch = Window::new(&phone);
        watch.note(0, "one");
        watch.end(100);
        watch.push();
        phone.now.set(START + 40 * DAY);
        phone.leave();
        watch.safe.borrow_mut().clear();
        phone.steps.borrow_mut().clear();
        phone.stop_at.set(stop_at);
        watch.push();
        phone
    };
    let whole = story(0);
    let steps = whole.steps.borrow();
    let packed = |step: &Step| matches!(step, Step::Remove(path) if path.starts_with(whole.root.join("garmin/packing")));
    let stops: Vec<_> = (1..=steps.len())
        .filter(|at| packed(&steps[at - 1]))
        .collect();
    assert!(stops.len() > 1);
    for stop_at in stops {
        let phone = story(stop_at);
        fs::remove_dir_all(&list(&phone.root.join("sealed")).unwrap()[0]).unwrap();
        phone.start_again();
        phone.leave();
        for made in list(&phone.root.join("sealed")).unwrap() {
            assert!(made.join("parts/0").is_file(), "{stop_at}");
        }
        assert!(phone.is_tidy(), "{stop_at}");
    }
}

#[test]
fn a_glow_is_told_of_when_the_next_one_fails() {
    for at in 1.. {
        let phone = Phone::new();
        for name in ["a", "b"] {
            let watch = Window::new(&phone);
            watch.note(0, name);
            watch.push();
        }
        phone.now.set(START + 25 * HOUR);
        phone.steps.borrow_mut().clear();
        phone.stop_at.set(at);
        let told = phone.leave();
        // The one it stopped at is told of the next time.
        let halfway: Option<Leaving> = json(&phone.root.join("garmin/leaving")).ok();
        let halfway = halfway.and_then(|leaving| leaving.id);
        let mut others = phone
            .made()
            .into_iter()
            .filter(|made| Some(&made.id) != halfway.as_ref());
        assert!(told || others.next().is_none(), "{at}");
        if phone.steps.borrow().len() < at {
            assert!(told && at > 30, "{at}");
            break;
        }
    }
}

/// It sees that each flush is asked for. That a flush reaches the disk, no test here can see.
#[test]
fn everything_is_flushed_before_what_comes_next() {
    let phone = Phone::new();
    let watch = Window::new(&phone);
    watch.voice(0, 9000, "a");
    watch.clip(9000, 9000, "4,9000,0|b", 2);
    watch.note(18_000, "c");
    watch.end(18_100);
    watch.push();
    assert_eq!(phone.made().len(), 1);
    let steps = phone.steps.borrow();
    let flush = |path: &Path| Step::Flush(path.to_owned());
    let mut moves = 0;
    for (n, step) in steps.iter().enumerate() {
        match step {
            Step::Folder(path) => assert_eq!(steps[n + 1], flush(above(path))),
            Step::Write(path) => {
                assert_eq!(steps[n + 1], flush(path));
                assert_eq!(
                    steps[n + 2],
                    Step::Move(path.clone(), path.with_extension(end_of(path)))
                );
            }
            Step::Move(_, path) => {
                assert_eq!(steps[n + 1], flush(above(path)));
                moves += 1;
            }
            Step::Flush(_) | Step::Remove(_) => {}
        }
    }
    assert!(moves > 15);
    // What is on its way is listed as here before any of it goes.
    let at = |found: &dyn Fn(&Step) -> bool| steps.iter().position(found).unwrap();
    let named = |step: &Step, name: &str| matches!(step, Step::Move(_, path) if above(path).ends_with(name));
    let listed = at(&|step| named(step, "received"));
    let sealed = at(&|step| named(step, "sealed"));
    let gone = at(
        &|step| matches!(step, Step::Remove(path) if path.extension().is_some_and(|end| end == "item")),
    );
    assert!(listed < sealed && sealed < gone);
    // Gone from where it was, too.
    let packing = phone.root.join("garmin/packing");
    assert_eq!(steps[sealed + 2], flush(&packing));
}

/// `x.item.tmp` is written for `x.item`, and `x.tmp` for `x`.
fn end_of(temp: &Path) -> String {
    assert_eq!(temp.extension().unwrap(), "tmp");
    String::new()
}

#[test]
fn folders_are_flushed_again_only_when_one_may_be_missing() {
    let phone = Phone::new();
    let glow = |word| {
        let watch = Window::new(&phone);
        watch.note(0, word);
        watch.end(100);
        watch.push();
        let all = Step::Flush(above(&phone.root).to_owned());
        phone
            .steps
            .take()
            .iter()
            .filter(|step| **step == all)
            .count()
    };
    // The folder that holds the inbox is new, and then it is flushed once more with everything.
    assert_eq!((glow("a"), glow("b")), (2, 0));
    phone.start_again();
    assert_eq!((glow("c"), glow("d")), (1, 0));
}

#[test]
fn an_item_that_is_not_flushed_is_not_safe() {
    let phone = Phone::new();
    let watch = Window::new(&phone);
    let note = watch.note(0, "a");
    let message = Message::parse(&watch.raw(&note, 0, 0)).unwrap();
    phone.with(|inbox| inbox.receive(&message, START));
    let kept = phone.steps.borrow().iter().position(
        |step| matches!(step, Step::Move(_, path) if path.to_string_lossy().ends_with(".item")),
    );
    // The flush after the item's own move fails, and then the one before the answer.
    let phone = Phone::stopped(kept.unwrap() + 2, true);
    let watch = Window::again(&phone, watch.id);
    phone.with(|inbox| inbox.receive(&message, START));
    assert_eq!(phone.windows().len(), 1);
    assert!(!phone.with(|inbox| inbox.standing(&message)).done);
    phone.start_again();
    phone.stop_at.set(0);
    assert_eq!(watch.send(&note, 0), Some((1, true)));
}

#[test]
fn one_damaged_file_holds_nothing_up() {
    let phone = Phone::new();
    let watch = Window::new(&phone);
    watch.note(9500, "a");
    watch.end(10_000);
    let received = phone.root.join("garmin/received");
    fs::create_dir_all(&received).unwrap();
    fs::write(received.join(message::uuid(&new_id())), "{").unwrap();
    fs::write(received.join(watch.id()), "[]").unwrap();
    fs::write(phone.root.join("garmin/leaving"), "{").unwrap();
    // A glow with this id that lost its end.
    let broken = phone.root.join("sealed").join(watch.id()).join("parts");
    fs::create_dir_all(broken).unwrap();
    phone.leave();
    assert!(!phone.root.join("garmin/leaving").exists());
    let other = Window::new(&phone);
    other.note(9500, "b");
    other.end(10_000);
    watch.push();
    other.push();
    assert!(watch.all_safe() && other.all_safe());
    assert_eq!(phone.names("aside"), [watch.id()]);
    let sealed = phone.root.join("sealed").join(other.id());
    assert!(sealed.join("parts/finish").is_file());
    let mut lists = [watch.id(), other.id()];
    lists.sort();
    assert_eq!(phone.names("garmin/received"), lists);
    let said = phone.problems.borrow();
    assert!(said.contains(&"received") && said.contains(&"leaving"));
}

#[test]
fn a_late_reply_is_given_again_without_a_second_glow() {
    let phone = Phone::new();
    let watch = Window::new(&phone);
    watch.voice(0, 9000, "a");
    watch.note(9500, "b");
    watch.end(10_000);
    watch.push();
    watch.push();
    assert_eq!(phone.made().len(), 1);
    fs::remove_dir_all(phone.root.join("sealed")).unwrap();
    phone.now.set(START + 20 * DAY);
    phone.leave();
    for item in watch.items() {
        let all = item.parts.len() as u16;
        assert_eq!(watch.send(&item, 0), Some((all, true)));
    }
    assert!(phone.made().is_empty() && phone.windows().is_empty());
    phone.now.set(START + 51 * DAY);
    phone.leave();
    assert!(phone.names("garmin/received").is_empty());
}

#[test]
fn a_window_that_never_gets_its_end_leaves_after_a_day() {
    // A new install: the old one already took the first clip.
    let phone = Phone::new();
    let watch = Window::new(&phone);
    watch.voice(0, 9000, "a");
    watch.more(9000, 9000, "3,9000,0|b");
    watch.note(18_500, "c");
    watch.end(19_000);
    watch.push_only(&watch.items()[1..]);
    phone.now.set(START + 23 * HOUR);
    assert!(!phone.leave());
    phone.now.set(START + 25 * HOUR);
    assert!(phone.leave());
    assert!(!phone.leave());
    let glow = phone.made().pop().unwrap();
    assert_eq!(glow.words, ["b", "c"]);
    assert_ne!(glow.id, watch.id());
    assert_eq!(glow.continues, [false]);
    // A clock that was years ahead and is put right doesn't hold it.
    let other = Window::new(&phone);
    phone.now.set(START + 400 * DAY);
    other.note(0, "d");
    other.push();
    phone.now.set(START);
    assert!(phone.leave());
}

#[test]
fn late_groups_are_glows_of_their_own() {
    let phone = Phone::new();
    let watch = Window::new(&phone);
    watch.voice(0, 9000, "a");
    watch.push();
    // Six minutes of nothing in between is still one glow.
    phone.now.set(START + HOUR / 10);
    phone.leave();
    watch.note(200_000, "b");
    watch.push();
    phone.now.set(START + 26 * HOUR);
    phone.leave();
    watch.note(210_000, "c");
    watch.push();
    phone.now.set(START + 52 * HOUR);
    phone.leave();
    assert_eq!(phone.words(), [vec!["a", "b"], vec!["c"]]);
    let made = phone.made();
    assert_ne!(made[0].id, made[1].id);
    assert_eq!(made[0].session, made[1].session);
    // The end record comes after everything it lists has left.
    watch.end(220_000);
    watch.push();
    assert!(watch.all_safe());
    assert_eq!(phone.made().len(), 2);
    assert!(phone.windows().is_empty());
}

#[test]
fn short_voice_waits_for_the_rest() {
    let phone = Phone::new();
    let watch = Window::new(&phone);
    watch.voice(0, 2000, "a");
    watch.push();
    phone.now.set(START + 48 * HOUR);
    assert!(!phone.leave());
    watch.more(2000, 9000, "3,9000,0|b");
    watch.end(11_000);
    watch.push();
    assert_eq!(phone.words(), [["a", "b"]]);
    // Alone with its end record, it is an accident.
    let slip = Window::new(&phone);
    slip.voice(0, 2000, "c");
    slip.end(2900);
    slip.push();
    let nothing = Window::new(&phone);
    nothing.end(9000);
    nothing.push();
    assert!(slip.all_safe() && nothing.all_safe());
    assert_eq!(phone.made().len(), 1);
    assert!(phone.is_tidy() && phone.names("aside").is_empty());
}

#[test]
fn what_the_journal_would_refuse_is_set_aside() {
    let phone = Phone::new();
    let watch = Window::new(&phone);
    for n in 0..257 {
        watch.note(1000 + n, &format!("note {n}"));
    }
    watch.push();
    let extra = watch.items().pop().unwrap();
    let big = [b'N'; PART + 1];
    let long = format!(
        r#"{{"text":"{}","category":"mind","parts":["mind"]}}"#,
        "x".repeat(4096)
    );
    let wide = format!(
        r#"{{"text":"{}","category":"mind","parts":["mind"]}}"#,
        "\u{1f600}".repeat(129)
    );
    let note = |at, text: &str| watch.add(Sending::new(2, at, 0, &[text.as_bytes()]));
    let clip = |at, parts: &[&[u8]]| watch.add(Sending::new(1, at, 100, parts));
    let bad = [
        extra,
        note(1, ""),
        note(2, "{"),
        note(3, r#"{"text":" x","category":"mind","parts":["mind"]}"#),
        note(4, r#"{"text":"x","category":"body","parts":["mind"]}"#),
        note(5, &long),
        note(6, &wide),
        note(7, r#"{"text":"x","category":"mind","parts":[]}"#),
        note(8, r#"{"text":"x","category":"else","parts":["else"]}"#),
        note(
            9,
            r#"{"text":"x","category":"mind","parts":["mind","a\u0007"]}"#,
        ),
        note(
            10,
            r#"{"text":"half \ud83d a pair","category":"mind","parts":["mind"]}"#,
        ),
        note(
            11,
            r#"{"text":"x","category":"mind","parts":["mind"],"word":{"kind":"pet","value":"Z"}}"#,
        ),
        clip(12, &[b"L|"]),
        clip(13, &[b"U|"]),
        clip(14, &[&b"3,1,0|"[..]; 65]),
        clip(15, &[&big]),
        clip(16, &[&big[1..]; 25]),
        clip(17, &[b"N|", b""]),
    ];
    let quiet = clip(18, &[b"N|"]);
    watch.end(60_000);
    watch.push();
    let mut ids: Vec<_> = bad.iter().map(Sending::id).collect();
    ids.sort();
    assert_eq!(phone.names("aside"), ids);
    assert!(watch.is_safe(&quiet));
    let kept = phone.root.join("aside").join(bad[15].id()).join("0");
    assert_eq!(fs::read(kept).unwrap(), big);
    let glow = phone.made().pop().unwrap();
    assert_eq!(
        glow.words,
        (0..256).map(|n| format!("note {n}")).collect::<Vec<_>>()
    );
    assert_eq!(
        glow.notes[0]["word"],
        json!({"kind":"person","value":"Zoe"})
    );
    assert!(!glow.opus);
    assert_eq!(glow.finish["duration_ms"], 60_000);
}

#[test]
fn a_damaged_clip_is_asked_for_once_more() {
    let phone = Phone::new();
    let watch = Window::new(&phone);
    let clip = watch.clip(0, 9000, "5,9000,0|bad", 2);
    watch.send(&clip, 0);
    assert_eq!(watch.send(&clip, 1), Some((0, false)));
    assert!(phone.names("aside").is_empty());
    // This time it comes through whole.
    let mut better = clip.clone();
    better.parts = vec![b"3,9000".to_vec(), b",0|good".to_vec()];
    watch.send(&better, 0);
    assert_eq!(watch.send(&better, 1), Some((2, true)));
    assert!(phone.names("aside").is_empty());
    // The same damage twice is how it is: keep what can be kept, and the original beside it.
    let worse = watch.clip(9000, 9000, "5,9000,0|part", 2);
    watch.push();
    watch.end(18_000);
    watch.push();
    assert_eq!(phone.names("aside"), [worse.id()]);
    assert_eq!(phone.made()[0].voices, ["good", "part"]);
    assert_eq!(phone.checks.get(), 1 + 1 + 2);
}

#[test]
fn the_better_of_two_damaged_copies_is_kept() {
    let twice = |first: &str, second: &str, hole: bool| {
        let phone = Phone::new();
        let watch = Window::new(&phone);
        // Twelve parts, so that part 10 is not taken for the one after part 1.
        let clip = watch.clip(0, 9000, first, 12);
        let filled = |text: &str| {
            let mut parts: Vec<_> = text.as_bytes().chunks(2).map(<[u8]>::to_vec).collect();
            parts.resize(12, vec![b'.']);
            parts
        };
        let mut copies = [clip.clone(), clip.clone()];
        copies[0].parts = filled(first);
        copies[1].parts = filled(second);
        if hole {
            copies[1].parts[11] = Vec::new();
        }
        for copy in &copies {
            assert!(!watch.is_safe(&clip));
            for part in 0..12 {
                watch.send(copy, part);
            }
        }
        assert!(watch.is_safe(&clip));
        watch.note(100, "and");
        watch.end(9000);
        watch.push();
        let kept = phone.names(&format!("aside/{}", clip.id()));
        (phone.made().pop().unwrap().voices.concat(), kept)
    };
    for second in ["6,2000,0|bad", "U|bad", "N|bad", "L|bad"] {
        let (kept, aside) = twice("6,7000,0|good", second, false);
        assert!(kept.starts_with("good"), "{second}");
        // Both are there for the owner, whole.
        assert_eq!(aside.len(), 24);
        assert_eq!(
            aside
                .iter()
                .filter(|name| name.starts_with("first-"))
                .count(),
            12
        );
    }
    assert!(
        twice("6,2000,0|bad", "6,7000,0|good", false)
            .0
            .starts_with("good")
    );
    // One with an unreadable slot isn't the whole of it, however good it looks.
    let (kept, aside) = twice("6,7000,0|good", "3,1000,0|bad", true);
    assert!(kept.starts_with("good") && aside.len() == 24);
    let (kept, aside) = twice("6,7000,0|bad", "3,9000,0|good", false);
    assert!(kept.starts_with("good") && aside.is_empty());
}

#[test]
fn a_glow_sent_again_while_the_first_still_waits_holds_nothing_up() {
    let phone = Phone::new();
    let watch = Window::new(&phone);
    watch.voice(0, 9000, "one");
    watch.end(9000);
    watch.push();
    assert_eq!(phone.made().len(), 1);
    // The watch never heard. By now the phone has forgotten the items.
    phone.now.set(START + 40 * DAY);
    phone.leave();
    assert!(phone.names("garmin/received").is_empty());
    watch.safe.borrow_mut().clear();
    watch.push();
    assert_eq!(phone.words(), [["one"]]);
    assert!(phone.is_tidy());
    let next = Window::new(&phone);
    next.note(0, "two");
    next.end(100);
    next.push();
    assert_eq!(phone.words(), [["one"], ["two"]]);
    assert!(phone.is_tidy() && phone.names("aside").is_empty());
}

#[test]
fn one_broken_window_holds_nothing_up() {
    let phone = Phone::new();
    let broken = Window::new(&phone);
    let note = broken.note(0, "lost for now");
    broken.push();
    let dir = phone.root.join("garmin/windows").join(broken.id());
    let file = dir.join(format!("{}.item", note.id()));
    let fine = fs::read(&file).unwrap();
    fs::write(&file, "{").unwrap();
    for n in 0..3 {
        let next = Window::new(&phone);
        next.note(0, &format!("n{n}"));
        next.end(100);
        next.push();
    }
    assert_eq!(phone.words(), [["n0"], ["n1"], ["n2"]]);
    assert!(phone.problems.borrow().contains(&"window"));
    fs::write(&file, fine).unwrap();
    broken.end(100);
    broken.push();
    assert_eq!(phone.made().len(), 4);
}

#[test]
fn a_check_that_cannot_run_leaves_the_clip_alone() {
    let phone = Phone::new();
    let watch = Window::new(&phone);
    let clip = watch.voice(0, 9000, "a");
    watch.end(9000);
    let broken: [Check; 3] = [
        Box::new(|_| panic!("on purpose")),
        // It answers for what isn't a clip, or says sound and gives back something else.
        Box::new(|clip| match clip.contains(&b'|') || clip == PROBE {
            true => panic!("on purpose"),
            false => Prepared::Unusable,
        }),
        Box::new(|clip| match pretend(clip) {
            Prepared::Sound(mut sound) if clip == PROBE => {
                sound.bytes.truncate(12);
                Prepared::Sound(sound)
            }
            _ => panic!("on purpose"),
        }),
    ];
    for check in broken {
        drop(phone.check.replace(check));
        watch.push();
        // The last part is wanted again, which is no progress to the watch.
        assert_eq!(watch.send(&clip, 1), Some((1, false)));
        assert!(phone.names("aside").is_empty());
    }
    assert!(phone.problems.borrow().contains(&"check"));
    drop(phone.check.replace(Box::new(pretend)));
    assert_eq!(watch.send(&clip, 1), Some((2, true)));
    assert_eq!(phone.made()[0].voices, ["a"]);
}

#[test]
fn one_clip_the_check_fails_on_holds_nothing_up() {
    let phone = Phone::new();
    let watch = Window::new(&phone);
    let failing: Check = Box::new(|clip| match clip.ends_with(b"|bad") {
        true => panic!("on purpose"),
        false => pretend(clip),
    });
    drop(phone.check.replace(failing));
    let bad = watch.voice(0, 9000, "bad");
    watch.voice(9000, 9000, "good");
    watch.end(18_000);
    watch.push();
    assert!(phone.problems.borrow().iter().all(|at| *at == "clip"));
    assert!(watch.all_safe());
    assert_eq!(phone.made()[0].voices, ["good"]);
    let kept = phone.root.join("aside").join(bad.id());
    assert_eq!(fs::read(kept.join("0")).unwrap(), bad.parts[0]);
    assert_eq!(fs::read(kept.join("1")).unwrap(), bad.parts[1]);
}

#[test]
fn it_continues_only_where_nothing_is_missing() {
    let glow = |build: &dyn Fn(&Window)| {
        let phone = Phone::new();
        let watch = Window::new(&phone);
        build(&watch);
        watch.end(1000);
        watch.push();
        phone.made().pop().unwrap()
    };
    // A slow mic: less sound than time. A fast one: the next starts where the sound ends.
    let made = glow(&|watch| {
        watch.clip(0, 9000, "3,8000,0|a", 2);
        watch.more(9000, 9000, "3,9100,0|b");
        watch.more(18_000, 9000, "3,9000,0|c");
        watch.voice(28_000, 9000, "d");
    });
    assert_eq!(made.continues, [false, true, true, false]);
    assert_eq!(made.starts, [0, 9000, 18_100, 28_000]);
    assert_eq!(made.finish["duration_ms"], 37_000);
    // Cut short at the end.
    let made = glow(&|watch| {
        watch.clip(0, 9000, "1,5000,0|a", 2);
        watch.more(9000, 9000, "3,9000,0|b");
    });
    assert_eq!(made.continues, [false, false]);
    // A missing start.
    let made = glow(&|watch| {
        watch.voice(0, 9000, "a");
        watch.more(9000, 9000, "6,4000,5000|b");
    });
    assert_eq!(
        (made.continues, made.starts),
        (vec![false; 2], vec![0, 14_000])
    );
    // A clip that isn't there.
    let made = glow(&|watch| {
        watch.voice(0, 9000, "a");
        watch.more(9000, 9000, "U|");
        watch.more(18_000, 9000, "3,9000,0|c");
    });
    assert_eq!(
        (made.continues, made.starts),
        (vec![false; 2], vec![0, 18_000])
    );
    // An unreadable slot.
    let made = glow(&|watch| {
        watch.add(Sending::new(1, 0, 9000, &[b"3,9000,0|a", b""]));
        watch.more(9000, 9000, "3,9000,0|b");
    });
    assert_eq!(made.continues, [false, false]);
    // What was skipped can't put a clip past the next one.
    let made = glow(&|watch| {
        watch.clip(0, 9000, "6,1000,50000|a", 2);
        watch.voice(9000, 9000, "b");
    });
    assert_eq!(
        (made.voices, made.starts),
        (vec!["a".into(), "b".into()], vec![9000, 10_000])
    );
    let made = glow(&|watch| {
        watch.voice(290_000, 10_020, "a");
        watch.note(300_500, "b");
    });
    assert_eq!(made.words, ["a", "b"]);
    assert_eq!(made.finish["duration_ms"], 300_500);
}

#[test]
fn a_part_arriving_while_the_inbox_empties_is_kept() {
    let phone = Phone::new();
    let root = &phone.root;
    let running = AtomicBool::new(true);
    thread::scope(|scope| {
        let emptying = scope.spawn(|| {
            while running.load(Ordering::Relaxed) {
                let mut inbox = Inbox::new(root, &pretend, &|_| Ok(()));
                inbox.leave(START + 48 * HOUR);
                drop(inbox);
                thread::yield_now(); // or it would hold the lock nearly all the time
            }
        });
        let sending: Vec<_> = (0..8)
            .map(|n| {
                scope.spawn(move || {
                    let phone = Phone {
                        root: root.clone(),
                        ..Phone::new()
                    };
                    let watch = Window::new(&phone);
                    watch.clip(0, 9000, &format!("3,9000,0|a{n}"), 4);
                    watch.note(9500, &format!("b{n}"));
                    watch.end(10_000);
                    watch.push();
                    assert!(watch.all_safe());
                })
            })
            .collect();
        let sent: Vec<_> = sending.into_iter().map(|one| one.join()).collect();
        running.store(false, Ordering::Relaxed);
        emptying.join().unwrap();
        assert!(sent.iter().all(Result::is_ok));
    });
    phone.now.set(START + 48 * HOUR);
    phone.leave();
    let mut words = phone.words().concat();
    words.sort();
    let all = (0..8)
        .map(|n| format!("a{n}"))
        .chain((0..8).map(|n| format!("b{n}")));
    assert_eq!(words, all.collect::<Vec<_>>());
}

#[test]
fn what_never_became_whole_goes_after_a_month() {
    let phone = Phone::new();
    let watch = Window::new(&phone);
    watch.send(&watch.voice(0, 9000, "a"), 0);
    let now = UNIX_EPOCH.elapsed().unwrap().as_millis() as i64;
    phone.now.set(now + 29 * DAY);
    phone.leave();
    assert_eq!(phone.windows().len(), 1);
    phone.now.set(now + 31 * DAY);
    phone.leave();
    assert!(phone.windows().is_empty());
}

#[test]
fn the_probe_is_a_clip_the_check_takes_as_it_is() {
    let Prepared::Sound(sound) = prepare(PROBE) else {
        panic!("no sound")
    };
    assert!(sound.from_start && sound.to_end && !sound.damaged);
    assert_eq!(sound.bytes, PROBE);
}

#[test]
fn the_apps_calls_do_the_same() {
    let phone = Phone::new();
    let watch = Window::new(&phone);
    let clip = watch.add(Sending::new(1, 0, 60, &[&PROBE[..70], &PROBE[70..]]));
    let note = watch.note(100, "a");
    let end = watch.end(200);
    let mut took = Vec::new();
    for (item, part) in [(&clip, 0), (&clip, 1), (&note, 0), (&end, 0)] {
        let message = Message::parse(&watch.raw(item, part, 0)).unwrap();
        took.push(receive(&phone.root, &message, START));
        assert_eq!(
            standing(&phone.root, &message).done,
            (item.kind, part) != (1, 0)
        );
    }
    let took: Vec<_> = took
        .into_iter()
        .map(|(took, said)| (took, said.len()))
        .collect();
    use Took::*;
    assert_eq!(took, [(Nothing, 0), (Item, 0), (Item, 0), (Glow, 0)]);
    assert_eq!(leave(&phone.root, START), []);
    let parts = phone.root.join("sealed").join(watch.id()).join("parts");
    let part: Value = json(&parts.join("0")).unwrap();
    assert_eq!(part["items"][0]["data"], STANDARD.encode(PROBE));
}

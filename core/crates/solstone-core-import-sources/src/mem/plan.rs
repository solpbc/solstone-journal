// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Places an export's notes in the journal, leaving out what is already there.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::Path;

use jiff::{Timestamp, civil::Date, tz::TimeZone};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use solstone_core_format::obsidian::{NOTE_TRANSCRIPT_FILE, NoteEntry, render_transcript_document};
use solstone_core_format::stored_markdown::Document;

use super::archive::{Export, Listed, has_extension};
use super::{invalid, markdown};
use crate::save::SegmentFile;
use crate::shared;
use crate::takeout::keep::{MAX_ATTACHMENT, Media};
use crate::takeout::keep_plan;
use crate::takeout::plan::{PlannedAsset, ProductPlan, live_media, live_records};

pub const SOURCE: &str = "mem";
pub const STREAM: &str = "import.mem";
const MAX_NOTE: u64 = 8 * 1024 * 1024;
const MAX_NOTES: u64 = 256 * 1024 * 1024;
/// Notes brought into Mem together share a moment. Past this they go in
/// another segment, so a model can read each one whole.
const MAX_SEGMENT: usize = 48 * 1024;
const PICTURES: &[&str] = &["png", "jpg", "jpeg", "gif", "webp"];
const WORDS: &[&str] = &["md", "txt", "vtt", "srt"];
const RECORDINGS: &[&str] = &[
    "wav", "mp3", "m4a", "aac", "ogg", "opus", "flac", "webm", "mp4",
];

fn copy(key: &str) -> String {
    solstone_core_cli_copy::text(&format!("journal.cli.importer.mem.{key}"))
}

fn detail(key: &str, value: &str) -> String {
    solstone_core_cli_copy::strings(
        &format!("journal.cli.importer.mem.{key}"),
        [("value", value)],
    )
}

/// One imported note, as its receipt remembers it.
#[derive(Debug, Deserialize, Serialize)]
struct Record {
    /// Its date, title and text, hashed. Also lets the shared commit notice two
    /// imports of the same note.
    identity: String,
    day: String,
    segment: String,
}

struct Note {
    record: Record,
    title: String,
    body: String,
    collections: Vec<String>,
}

fn present(journal: &Path, record: &Record) -> io::Result<bool> {
    if !solstone_core_format::segment::is_date_key(&record.day)
        || solstone_core_format::segment::segment_key(&record.segment).as_ref()
            != Some(&record.segment)
    {
        return Err(invalid("invalid Mem receipt coordinate"));
    }
    let path = journal
        .join("chronicle")
        .join(&record.day)
        .join(STREAM)
        .join(&record.segment);
    Ok(path.join(NOTE_TRANSCRIPT_FILE).try_exists()?
        && !solstone_core_segment::owner_deleted(&path).map_err(io::Error::other)?)
}

fn live(journal: &Path) -> io::Result<BTreeSet<String>> {
    let mut out = BTreeSet::new();
    for raw in live_records(journal, SOURCE)? {
        let record: Record = serde_json::from_value(raw)?;
        if present(journal, &record)? {
            out.insert(record.identity);
        }
    }
    Ok(out)
}

/// The export's text files, each read once, within one allowance.
struct Texts {
    remaining: u64,
}

impl Texts {
    fn read(&mut self, export: &mut Export, path: &str) -> Option<String> {
        let member = export.files.get(path)?.clone();
        let bytes = export.bytes(&member, MAX_NOTE.min(self.remaining)).ok()?;
        self.remaining -= member.size;
        Some(String::from_utf8_lossy(&bytes).into_owned())
    }
}

/// Which collections each note is in, from the index file each collection has.
fn indexed(export: &mut Export, texts: &mut Texts) -> BTreeMap<String, Vec<String>> {
    let paths: Vec<String> = export
        .files
        .keys()
        .filter(|path| path.starts_with("collections/") && has_extension(path, &["md"]))
        .cloned()
        .collect();
    let mut found: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for path in paths {
        let Some(text) = texts.read(export, &path) else {
            continue;
        };
        let name = text
            .lines()
            .map(str::trim)
            .find(|line| !line.is_empty())
            .and_then(|line| line.strip_prefix("# "))
            .map_or_else(
                || {
                    let file = path.rsplit('/').next().unwrap_or(&path);
                    file.rsplit_once('.').map_or(file, |(stem, _)| stem)
                },
                str::trim,
            )
            .to_owned();
        for link in markdown::detach(&path, &text).1 {
            if let Some(note) = link.path {
                found.entry(note).or_default().push(name.clone());
            }
        }
    }
    found
}

/// Files the review counts, each once, by why they stay behind.
#[derive(Default)]
struct Left {
    unread: usize,
    undated: usize,
    recordings: BTreeSet<String>,
    files: BTreeSet<String>,
    absent: BTreeSet<String>,
    /// Text no note links to: it could be a transcript, so it has its own line.
    texts: usize,
}

impl Left {
    fn file(&mut self, path: &str) {
        if has_extension(path, RECORDINGS) {
            self.recordings.insert(path.to_owned());
        } else {
            self.files.insert(path.to_owned());
        }
    }
}

/// A picture's digest, when this file is one the journal can keep.
fn picture(export: &mut Export, path: &str) -> Option<String> {
    let member = export.files.get(path)?.clone();
    let bytes = export.bytes(&member, MAX_ATTACHMENT).ok()?;
    crate::image::is_readable_image(&bytes).then(|| format!("{:x}", Sha256::digest(&bytes)))
}

/// The pictures already placed, and where. A picture is kept once a day,
/// however many of that day's notes show it.
#[derive(Default)]
struct Pictures {
    held: BTreeSet<(Date, String)>,
    taken: BTreeSet<(Date, String)>,
}

impl Pictures {
    /// The nearest second of the note's day with no picture in it. A segment
    /// holds one picture, and many can share their note's moment.
    fn place(
        &mut self,
        journal: &Path,
        zone: &TimeZone,
        at: Timestamp,
    ) -> io::Result<Option<Timestamp>> {
        let start = Timestamp::from_second(at.as_second()).map_err(io::Error::other)?;
        let day = start.to_zoned_datetime(zone.clone()).date();
        let stream = journal
            .join("chronicle")
            .join(solstone_core_time::day_key(day))
            .join("import.image");
        for step in [1, -1] {
            let mut next = start;
            loop {
                let clock = next.to_zoned_datetime(zone.clone());
                if clock.date() != day {
                    break;
                }
                let key = clock.strftime("%H%M%S_0").to_string();
                if !self.taken.contains(&(day, key.clone())) {
                    let free = !stream.join(&key).try_exists()?
                        && !stream.join(format!(".removing_{key}")).try_exists()?;
                    self.taken.insert((day, key));
                    if free {
                        return Ok(Some(next));
                    }
                }
                next = next
                    .checked_add(jiff::SignedDuration::from_secs(step))
                    .map_err(io::Error::other)?;
            }
        }
        Ok(None)
    }
}

pub type AssetReader = Box<dyn FnMut(&PlannedAsset) -> io::Result<Vec<u8>>>;

pub fn plan(
    media: &Path,
    journal: &Path,
    zone: &TimeZone,
    today: Date,
) -> io::Result<(Vec<ProductPlan>, AssetReader)> {
    let mut export = Export::open(media)?.ok_or_else(|| invalid(copy("nothing")))?;
    let mut plan = ProductPlan::new(SOURCE);
    plan.photos = true;
    let mut texts = Texts {
        remaining: MAX_NOTES,
    };
    let held = live(journal)?;
    let mut placed = Pictures::default();
    for (at, digest) in live_media(journal, SOURCE)?.processed {
        let at = Timestamp::from_microsecond(at).map_err(io::Error::other)?;
        let day = at.to_zoned_datetime(zone.clone()).date();
        placed.held.insert((day, digest));
    }
    let mut indexed = indexed(&mut export, &mut texts);
    let notes: Vec<Listed> = std::mem::take(&mut export.notes);
    let listed: BTreeSet<String> = notes.iter().map(|note| note.path.clone()).collect();
    let mut left = Left {
        unread: export.unnamed,
        ..Left::default()
    };
    let refused: BTreeSet<String> = std::mem::take(&mut export.refused).into_iter().collect();
    let mut used = BTreeSet::new();
    let mut pictures: BTreeMap<String, Option<String>> = BTreeMap::new();
    let mut seen = BTreeSet::new();
    let mut done = BTreeSet::new();
    let mut writes = Vec::new();
    for note in notes {
        if !done.insert(note.path.clone()) {
            continue;
        }
        let usable = |at: &Timestamp| at.to_zoned_datetime(zone.clone()).date() <= today;
        let Some(raw) = texts.read(&mut export, &note.path) else {
            left.unread += 1;
            continue;
        };
        let (mut body, links) =
            markdown::detach(&note.path, markdown::without_title(&raw, &note.title));
        body.truncate(body.trim_end().len());
        let at = note.created.filter(usable).or(note.modified.filter(usable));
        let mut hash = Sha256::new()
            .chain_update(b"mem-note-v1\0")
            .chain_update(at.map_or(0, Timestamp::as_microsecond).to_le_bytes())
            .chain_update(serde_json::to_vec(&(&note.title, &raw))?);
        let mut images = BTreeMap::new();
        let mut words = BTreeSet::new();
        for link in links {
            let Some(path) = link.path else {
                continue;
            };
            if listed.contains(&path) {
                continue;
            }
            if !export.files.contains_key(&path) {
                if !refused.contains(&path) {
                    left.absent.insert(path);
                }
                continue;
            }
            // Another note, or a list of notes: its words are enough here.
            if ["collections/", "notes/"]
                .iter()
                .any(|folder| path.starts_with(folder))
                && has_extension(&path, &["md"])
            {
                continue;
            }
            used.insert(path.clone());
            // Its files go wherever the note goes.
            if at.is_none() {
                left.file(&path);
                continue;
            }
            if has_extension(&path, WORDS) {
                if !words.insert(path.clone()) {
                    continue;
                }
                let Some(text) = texts.read(&mut export, &path) else {
                    left.files.insert(path);
                    continue;
                };
                hash.update(serde_json::to_vec(&text)?);
                let name = path.rsplit('/').next().unwrap_or(&path);
                body = format!("{body}\n\n{}\n\n{}", detail("linked", name), text.trim());
            } else if has_extension(&path, PICTURES) {
                let digest = pictures
                    .entry(path.clone())
                    .or_insert_with(|| picture(&mut export, &path));
                match digest {
                    Some(digest) => {
                        images.insert(digest.clone(), path);
                    }
                    None => left.file(&path),
                }
            } else {
                left.file(&path);
            }
        }
        let Some(at) = at else {
            left.undated += 1;
            continue;
        };
        // A picture an earlier export of this note lacked still comes in.
        for (digest, path) in images {
            let day = at.to_zoned_datetime(zone.clone()).date();
            if placed.held.insert((day, digest.clone())) {
                let Some(at) = placed.place(journal, zone, at)? else {
                    left.file(&path);
                    continue;
                };
                plan.assets.push(PlannedAsset {
                    member: export.files[&path].clone(),
                    file_name: path.rsplit('/').next().unwrap_or(&path).to_owned(),
                    digest,
                    at,
                    media: Media::Image,
                    keep_original: false,
                    process: true,
                });
            }
        }
        let identity = format!("{:x}", hash.finalize());
        if held.contains(&identity) {
            plan.skipped += 1;
            continue;
        }
        // The same words at the same microsecond are the same note.
        if !seen.insert(identity.clone()) {
            continue;
        }
        let mut collections = note.collections;
        collections.extend(indexed.remove(&note.path).unwrap_or_default());
        let mut named = BTreeSet::new();
        collections.retain(|name| named.insert(name.clone()));
        if !collections.is_empty() {
            body.push_str("\n\n");
            body.push_str(&detail("collections", &collections.join(", ")));
        }
        writes.push((
            at,
            Note {
                record: Record {
                    identity,
                    day: String::new(),
                    segment: String::new(),
                },
                title: if note.title.is_empty() {
                    copy("untitled")
                } else {
                    note.title
                },
                body: body.trim_start_matches(['\r', '\n']).to_owned(),
                collections,
            },
        ));
    }
    for path in export.files.keys().chain(&refused) {
        if used.contains(path)
            || listed.contains(path)
            || matches!(path.as_str(), "manifest.json" | "export-report.md")
            || path.starts_with("collections/") && has_extension(path, &["md"])
            || path.starts_with("__MACOSX/")
            || path.ends_with(".DS_Store")
        {
            continue;
        }
        if path.starts_with("notes/") && has_extension(path, &["md"]) {
            left.unread += 1;
        } else if has_extension(path, WORDS) {
            left.texts += 1;
        } else {
            left.file(path);
        }
    }

    let span = writes
        .iter()
        .map(|(at, _)| at.to_zoned_datetime(zone.clone()).date())
        .fold(None, |span: Option<(Date, Date)>, day| {
            Some(span.map_or((day, day), |(from, to)| (from.min(day), to.max(day))))
        });
    let mut records = Vec::new();
    let mut reserved = BTreeSet::new();
    for window in shared::window(writes, zone) {
        let mut groups: Vec<Vec<Note>> = Vec::new();
        let mut size = 0;
        for (_, note) in window.items {
            if groups.is_empty() || size + note.body.len() > MAX_SEGMENT {
                groups.push(Vec::new());
                size = 0;
            }
            size += note.body.len();
            groups.last_mut().expect("a group was opened").push(note);
        }
        for group in groups {
            let segment = keep_plan::placement(
                journal,
                STREAM,
                &window.day,
                &window.segment_key,
                &mut reserved,
            )?;
            let mut entries = Vec::new();
            for mut note in group {
                plan.items.push(json!({
                    "id": note.record.identity, "identity": note.record.identity,
                    "title": note.title, "body": note.body, "date": window.day, "type": "note",
                    "preview": note.body.chars().take(200).collect::<String>(),
                    "collections": note.collections,
                    "segments": [{"day": window.day, "key": segment, "stream": STREAM}],
                }));
                entries.push(NoteEntry {
                    path: format!("Mem/{}.md", note.title.replace('/', "∕")),
                    status: None,
                    body: Document::plain(note.body),
                });
                note.record.day.clone_from(&window.day);
                note.record.segment.clone_from(&segment);
                records.push(serde_json::to_value(note.record)?);
            }
            let units = entries.len() as u64;
            let doc = render_transcript_document(&entries);
            let receipt = doc.display_receipt_bytes().map_err(io::Error::other)?;
            plan.files.push(SegmentFile {
                day: window.day.clone(),
                segment,
                name: NOTE_TRANSCRIPT_FILE.to_owned(),
                contents: doc.into_text(),
                units,
                calendar: false,
                display_receipt: receipt,
            });
        }
    }
    plan.records = Value::Array(records);
    plan.entries = plan.items.len();

    if let Some((from, to)) = span {
        plan.lines.push(detail(
            "span",
            &if from == to {
                from.to_string()
            } else {
                format!("{from} – {to}")
            },
        ));
    }
    if export.incomplete {
        plan.lines.push(copy("incomplete"));
    }
    for (key, count) in [
        ("already", plan.skipped),
        ("undated", left.undated),
        ("unread", left.unread),
        ("recordings", left.recordings.len()),
        ("texts", left.texts),
        ("files", left.files.len()),
        ("absent", left.absent.len()),
    ] {
        if count > 0 {
            plan.lines.push(detail(key, &count.to_string()));
        }
    }
    plan.metadata = json!({
        "incomplete": export.incomplete, "undated": left.undated, "unread": left.unread,
        "texts": left.texts, "recordings": left.recordings, "files": left.files, "absent": left.absent,
    });
    let reader = move |asset: &PlannedAsset| export.bytes(&asset.member, MAX_ATTACHMENT);
    Ok((vec![plan], Box::new(reader)))
}

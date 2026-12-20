// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::{Failure::Invalid, Result};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde::{Deserialize, Serialize};
use solstone_core_segment::glow::{GlowDevice, TappedNote};
use std::collections::HashSet;
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

const MAX_NOTES_BYTES: usize = 262_144;
const MAX_NOTES_COUNT: usize = 256;
const MAX_NOTE_TEXT_UTF16: usize = 256;
const MAX_NOTE_PARTS: usize = 8;
const MAX_NOTE_PART_UTF16: usize = 96;
const MAX_NOTE_WORD_UTF16: usize = 64;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Part {
    v: u8,
    source: String,
    pub id: String,
    pub index: usize,
    items: Vec<Item>,
}
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
enum Item {
    Front { at_ms: u64, data: String },
    Rear { at_ms: u64, data: String },
    Voice { at_ms: u64, data: String },
    Writing { data: String },
    Notes { data: String },
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Finish {
    #[serde(skip)]
    pub session_id: Option<String>,
    v: u8,
    source: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub device: Option<GlowDevice>,
    pub id: String,
    owner: bool,
    pub opened_at: String,
    pub duration_ms: u64,
    pub parts: usize,
    pub parts_sha256: String,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Writing {
    typing_ms: Vec<[u64; 2]>,
    text: String,
}

pub(super) fn valid_id(id: &str) -> bool {
    id.len() == 36
        && id.bytes().enumerate().all(|(i, c)| match i {
            8 | 13 | 18 | 23 => c == b'-',
            14 => c == b'4',
            19 => matches!(c, b'8' | b'9' | b'a' | b'b'),
            _ => c.is_ascii_hexdigit() && !c.is_ascii_uppercase(),
        })
}

impl Finish {
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        let value: Self = serde_json::from_slice(bytes).map_err(|_| Invalid)?;
        let date = value.opened_at.as_bytes();
        if value.v != 1
            || value.source != "glow"
            || !value.owner
            || !valid_id(&value.id)
            || value.parts == 0
            || value.parts_sha256.len() != 64
            || !value
                .parts_sha256
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
            || date.len() != 29
            || date[10] != b'T'
            || date[19] != b'.'
            || !matches!(date[23], b'+' | b'-')
            || OffsetDateTime::parse(&value.opened_at, &Rfc3339).is_err()
        {
            return Err(Invalid);
        }
        Ok(value)
    }
    pub const fn stream_source(&self) -> &'static str {
        match self.device {
            Some(GlowDevice::Watch) => "watch-glow",
            None => "glow",
        }
    }
    pub fn day(&self) -> String {
        self.opened_at[..10].replace('-', "")
    }
    pub fn key(&self, collision: u64) -> String {
        format!(
            "{}_{}",
            self.opened_at[11..19].replace(':', ""),
            self.duration_ms.div_ceil(1000).max(1) + collision
        )
    }
    /// Signed UTC offset in seconds reported by `opened_at`, or `None` for
    /// RFC 3339 `-00:00` (unknown local offset) or offsets outside +/-18 hours.
    pub fn utc_offset_seconds(&self) -> Option<i32> {
        const MAX_OFFSET_SECONDS: i32 = 18 * 3600;
        if self.opened_at.ends_with("-00:00") {
            return None;
        }
        let secs = OffsetDateTime::parse(&self.opened_at, &Rfc3339)
            .ok()?
            .offset()
            .whole_seconds();
        (-MAX_OFFSET_SECONDS..=MAX_OFFSET_SECONDS)
            .contains(&secs)
            .then_some(secs)
    }
    pub fn zone_meta(&self) -> serde_json::Map<String, serde_json::Value> {
        let mut meta = serde_json::Map::new();
        if let Some(offset) = self.utc_offset_seconds() {
            meta.insert("utc_offset_seconds".to_owned(), serde_json::json!(offset));
        }
        meta
    }
}
impl Part {
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        let value: Self = serde_json::from_slice(bytes).map_err(|_| Invalid)?;
        if value.v != 1
            || value.source != "glow"
            || !valid_id(&value.id)
            || !(1..=64).contains(&value.items.len())
        {
            return Err(Invalid);
        }
        Ok(value)
    }
}

pub(super) enum Payload<'a> {
    Original(&'a [u8]),
    Recording { offset: u64, pcm: &'a [u8] },
}

#[derive(Serialize)]
struct Media {
    kind: &'static str,
    at_ms: u64,
    file: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    samples: Option<u64>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    recording: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    continuation: bool,
}
#[derive(Default)]
pub(super) struct Contents {
    media: Vec<Media>,
    last_voice: Option<usize>,
    next_sample: u64,
    writing: Vec<u8>,
    notes: Vec<u8>,
    bins: HashSet<(&'static str, u64)>,
}

fn valid_trimmed_text(s: &str, max_utf16: usize) -> bool {
    !s.is_empty()
        && s.trim() == s
        && !s.chars().any(char::is_control)
        && s.encode_utf16().count() <= max_utf16
}

fn parse_notes(bytes: &[u8], duration_ms: u64) -> Result<Vec<TappedNote>> {
    if bytes.is_empty() {
        return Ok(Vec::new());
    }
    if bytes.len() > MAX_NOTES_BYTES || bytes.contains(&b'\r') {
        return Err(Invalid);
    }
    let raw = std::str::from_utf8(bytes).map_err(|_| Invalid)?;
    let body = raw.strip_suffix('\n').unwrap_or(raw);
    if body.is_empty() {
        return Err(Invalid);
    }
    let mut notes = Vec::new();
    let mut seen_ids = HashSet::new();
    let mut prev_at_ms = 0u64;
    for line in body.split('\n') {
        if line.is_empty() || notes.len() >= MAX_NOTES_COUNT {
            return Err(Invalid);
        }
        let note: TappedNote = serde_json::from_str(line).map_err(|_| Invalid)?;
        if !valid_id(&note.id)
            || !seen_ids.insert(note.id.clone())
            || note.at_ms < prev_at_ms
            || note.at_ms > duration_ms
            || !valid_trimmed_text(&note.text, MAX_NOTE_TEXT_UTF16)
            || !(1..=MAX_NOTE_PARTS).contains(&note.parts.len())
            || note.parts[0] != note.category.as_str()
            || note
                .parts
                .iter()
                .any(|part| !valid_trimmed_text(part, MAX_NOTE_PART_UTF16))
        {
            return Err(Invalid);
        }
        if let Some(word) = &note.word
            && !valid_trimmed_text(&word.value, MAX_NOTE_WORD_UTF16)
        {
            return Err(Invalid);
        }
        prev_at_ms = note.at_ms;
        notes.push(note);
    }
    Ok(notes)
}

impl Contents {
    pub fn validate_part(part: Part) -> Result<()> {
        let partial = part.index != 0;
        Self::default().append(part, partial, |_, _| Ok(()))
    }

    pub fn append(
        &mut self,
        part: Part,
        partial: bool,
        mut save: impl FnMut(&str, Payload<'_>) -> Result<()>,
    ) -> Result<()> {
        // Part admission has no prior context. Only finish can check
        // continuity across requests, including camera-only parts.
        for item in part.items {
            let (kind, at_ms, data) = match item {
                Item::Front { at_ms, data } => ("front", at_ms, data),
                Item::Rear { at_ms, data } => ("rear", at_ms, data),
                Item::Voice { at_ms, data } => ("voice", at_ms, data),
                Item::Writing { data } => ("writing", 0, data),
                Item::Notes { data } => ("notes", 0, data),
            };
            let bytes = STANDARD.decode(data).map_err(|_| Invalid)?;
            if bytes.is_empty() || bytes.len() > 2097152 {
                return Err(Invalid);
            }
            if kind == "writing" {
                if !self.notes.is_empty() {
                    return Err(Invalid);
                }
                self.writing.extend(bytes);
                continue;
            }
            if kind == "notes" {
                if !self.writing.is_empty()
                    || self
                        .notes
                        .len()
                        .checked_add(bytes.len())
                        .is_none_or(|n| n > MAX_NOTES_BYTES)
                {
                    return Err(Invalid);
                }
                self.notes.extend(bytes);
                continue;
            }
            if !self.writing.is_empty() || !self.notes.is_empty() {
                return Err(Invalid);
            }
            let mut payload = Payload::Original(&bytes);
            let mut recording = false;
            let mut continuation = false;
            let (ext, samples) = if kind == "voice" {
                let (pcm, offset) =
                    solstone_core_segment::glow::runs::wav_item(&bytes).ok_or(Invalid)?;
                let count = pcm.len() as u64 / 2;
                recording = offset.is_some();
                let previous = self.last_voice.map(|i| &mut self.media[i]);
                if previous.as_ref().is_some_and(|m| m.recording != recording) {
                    return Err(Invalid);
                }
                if let Some(offset) = offset {
                    if offset % 960_000 != 0 || offset.checked_add(count).is_none() {
                        return Err(Invalid);
                    }
                    if partial {
                        continue;
                    }
                    if offset != 0 && offset != self.next_sample {
                        return Err(Invalid);
                    }
                    self.next_sample = offset + count;
                    let local = offset % solstone_core_segment::glow::RECORDING_SAMPLES;
                    payload = Payload::Recording { offset: local, pcm };
                    if let Some(prev) = previous {
                        let samples = prev.samples.ok_or(Invalid)?;
                        let end = prev.at_ms.checked_add(samples / 16).ok_or(Invalid)?;
                        if at_ms < end || (offset != 0 && at_ms != end) {
                            return Err(Invalid);
                        }
                        if local != 0 {
                            save(&prev.file, payload)?;
                            prev.samples = Some(samples + count);
                            continue;
                        }
                    }
                    continuation = offset != 0;
                }
                self.last_voice = Some(self.media.len());
                ("gwav", Some(count))
            } else {
                if !self.bins.insert((kind, at_ms / 1000)) {
                    return Err(Invalid);
                }
                let reader = image::ImageReader::with_format(
                    std::io::Cursor::new(&bytes),
                    image::ImageFormat::Jpeg,
                );
                let (width, height) = reader.into_dimensions().map_err(|_| Invalid)?;
                if width == 0
                    || height == 0
                    || u64::from(width) * u64::from(height) > 100_000_000
                    || !bytes.ends_with(&[255, 217])
                {
                    return Err(Invalid);
                }
                ("gframe", None)
            };
            let file = format!("glow-{}.{ext}", self.media.len());
            save(&file, payload)?;
            self.media.push(Media {
                kind,
                at_ms,
                file,
                samples,
                recording,
                continuation,
            });
        }
        Ok(())
    }
    pub fn manifest(mut self, end: &Finish) -> Result<Vec<u8>> {
        match end.device {
            Some(GlowDevice::Watch) => {
                if !self.writing.is_empty() || self.media.iter().any(|m| m.kind != "voice") {
                    return Err(Invalid);
                }
            }
            None => {
                if !self.notes.is_empty() {
                    return Err(Invalid);
                }
            }
        }
        let writing: Writing = if self.writing.is_empty() {
            Writing {
                typing_ms: vec![],
                text: String::new(),
            }
        } else {
            let w: Writing = serde_json::from_slice(&self.writing).map_err(|_| Invalid)?;
            if w.typing_ms.is_empty() {
                return Err(Invalid);
            }
            w
        };
        let notes = parse_notes(&self.notes, end.duration_ms)?;
        if writing.text.is_empty()
            && notes.is_empty()
            && (end.duration_ms < 3000 || self.media.is_empty())
        {
            return Err(Invalid);
        }
        let mut intervals = Vec::new();
        let mut prev = 0;
        for &[a, b] in &writing.typing_ms {
            if a < prev || b < a || b > end.duration_ms {
                return Err(Invalid);
            }
            prev = b;
            if a < b {
                intervals.push((a, b))
            }
        }
        for item in &self.media {
            if item.at_ms > end.duration_ms {
                return Err(Invalid);
            }
            if let Some(samples) = item.samples {
                let b = item.at_ms.checked_add(samples / 16).ok_or(Invalid)?;
                if b > end.duration_ms {
                    return Err(Invalid);
                }
                intervals.push((item.at_ms, b));
            }
        }
        intervals.sort_unstable();
        if intervals.windows(2).any(|w| w[0].1 > w[1].0) {
            return Err(Invalid);
        }
        self.media.sort_by_key(|m| m.at_ms);
        let mut manifest = serde_json::json!({"v":1,"id":end.id,"owner":true,"source":"glow",
     "opened_at":end.opened_at,"duration_ms":end.duration_ms,"media":self.media,
     "typing_ms":writing.typing_ms,"text":writing.text,"text_at_ms":writing.typing_ms.last().map(|i|i[1])});
        if let Some(device) = end.device {
            manifest["device"] = serde_json::json!(device);
        }
        if !notes.is_empty() {
            manifest["notes"] = serde_json::json!(notes);
        }
        if let Some(id) = &end.session_id {
            manifest["session_id"] = serde_json::json!(id);
        }
        serde_json::to_vec(&manifest).map_err(|_| Invalid)
    }
}

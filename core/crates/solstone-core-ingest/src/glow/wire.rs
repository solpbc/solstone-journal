// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::{Failure::Invalid, Result};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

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
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Finish {
    v: u8,
    source: String,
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

fn valid_id(id: &str) -> bool {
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

fn wav(bytes: &[u8]) -> Result<u64> {
    if bytes.len() < 12
        || &bytes[..4] != b"RIFF"
        || &bytes[8..12] != b"WAVE"
        || bytes[4..8] != ((bytes.len() - 8) as u32).to_le_bytes()
    {
        return Err(Invalid);
    }
    let mut rest = &bytes[12..];
    let mut format = false;
    let mut samples = None;
    while !rest.is_empty() {
        if rest.len() < 8 {
            return Err(Invalid);
        }
        let size = u32::from_le_bytes(rest[4..8].try_into().map_err(|_| Invalid)?) as usize;
        let data = rest.get(8..8 + size).ok_or(Invalid)?;
        match &rest[..4] {
            b"fmt "
                if !format
                    && data
                        .starts_with(&[1, 0, 1, 0, 128, 62, 0, 0, 0, 125, 0, 0, 2, 0, 16, 0])
                    && (size == 16 || size == 18 && data[16..] == [0, 0]) =>
            {
                format = true
            }
            b"data"
                if format
                    && samples.is_none()
                    && size.is_multiple_of(2)
                    && (2..=1920000).contains(&size) =>
            {
                samples = Some(size as u64 / 2)
            }
            b"JUNK" | b"LIST" | b"fact" => {}
            _ => return Err(Invalid),
        }
        rest = rest.get(8 + size + size % 2..).ok_or(Invalid)?;
    }
    samples.ok_or(Invalid)
}

#[derive(Serialize)]
struct Media {
    kind: &'static str,
    at_ms: u64,
    file: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    samples: Option<u64>,
}
#[derive(Default)]
pub(super) struct Contents {
    media: Vec<Media>,
    writing: Vec<u8>,
    bins: HashSet<(&'static str, u64)>,
}

impl Contents {
    pub fn append(
        &mut self,
        part: Part,
        mut save: impl FnMut(&str, &[u8]) -> Result<()>,
    ) -> Result<()> {
        for item in part.items {
            let (kind, at_ms, data) = match item {
                Item::Front { at_ms, data } => ("front", at_ms, data),
                Item::Rear { at_ms, data } => ("rear", at_ms, data),
                Item::Voice { at_ms, data } => ("voice", at_ms, data),
                Item::Writing { data } => ("writing", 0, data),
            };
            let bytes = STANDARD.decode(data).map_err(|_| Invalid)?;
            if bytes.is_empty() || bytes.len() > 2097152 {
                return Err(Invalid);
            }
            if kind == "writing" {
                self.writing.extend(bytes);
                continue;
            }
            if !self.writing.is_empty() {
                return Err(Invalid);
            }
            let (ext, samples) = if kind == "voice" {
                ("gwav", Some(wav(&bytes)?))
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
            save(&file, &bytes)?;
            self.media.push(Media {
                kind,
                at_ms,
                file,
                samples,
            });
        }
        Ok(())
    }
    pub fn manifest(mut self, end: &Finish) -> Result<Vec<u8>> {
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
        if writing.text.is_empty() && (end.duration_ms < 3000 || self.media.is_empty()) {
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
        serde_json::to_vec(&serde_json::json!({"v":1,"id":end.id,"owner":true,"source":"glow",
     "opened_at":end.opened_at,"duration_ms":end.duration_ms,"media":self.media,
     "typing_ms":writing.typing_ms,"text":writing.text,"text_at_ms":writing.typing_ms.last().map(|i|i[1])})).map_err(|_|Invalid)
    }
}

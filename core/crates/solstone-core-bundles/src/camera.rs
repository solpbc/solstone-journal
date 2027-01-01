// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! When and where a photo was taken, from the details a camera writes in it.
//!
//! A file can point anywhere in itself, and as often as it likes. So only the
//! few entries that are wanted here are looked for, nothing is followed twice,
//! and nothing is copied before it's known to be short.

/// Where the details have another list of entries.
const DETAILS: usize = 0x8769;
const PLACE: usize = 0x8825;
/// When it was taken, or scanned, and the hours that clock was ahead.
const TAKEN: [(usize, usize); 2] = [(0x9003, 0x9011), (0x9004, 0x9012)];
/// Which side of the equator or of Greenwich it was on. How far is right after.
const NORTH: usize = 1;
const EAST: usize = 3;
/// The kinds of values that are read.
const TEXT: usize = 2;
const NUMBER: usize = 4;
const FRACTION: usize = 5;
/// No value that's read here is longer.
const LONGEST: usize = 64;

#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Facts {
    /// RFC 3339. Without an offset when the camera didn't write one.
    pub(crate) taken: Option<String>,
    /// Latitude and longitude.
    pub(crate) at: Option<(f64, f64)>,
}

pub(crate) fn facts(bytes: &[u8]) -> Facts {
    let read = || {
        let details = Details::open(details(bytes)?)?;
        Some(Facts {
            taken: details.taken(),
            at: details.place(),
        })
    };
    read().unwrap_or_default()
}

/// `2019:07:04 18:30:05`, as it's written there.
fn moment(text: &str) -> Option<String> {
    let at = jiff::civil::DateTime::strptime("%Y:%m:%d %H:%M:%S", text).ok()?;
    // Cameras whose clock was never set start somewhere before digital photos.
    (at.year() >= 1970).then(|| at.strftime("%Y-%m-%dT%H:%M:%S").to_string())
}

/// `+09:00`.
fn hours(text: &str) -> Option<&str> {
    let bytes = text.as_bytes();
    let digit = |at: usize| bytes.get(at).is_some_and(u8::is_ascii_digit);
    let is_offset = bytes.len() == 6
        && matches!(bytes[0], b'+' | b'-')
        && bytes[3] == b':'
        && [1, 2, 4, 5].into_iter().all(digit);
    let minutes = |from: usize| text.get(from..from + 2)?.parse::<u32>().ok();
    let fits = is_offset && minutes(1)? <= 14 && minutes(4)? < 60;
    fits.then_some(text)
}

/// The part of a file that has them, which looks like a small TIFF.
fn details(bytes: &[u8]) -> Option<&[u8]> {
    if bytes.starts_with(b"II*\0") || bytes.starts_with(b"MM\0*") {
        return Some(bytes);
    }
    if bytes.starts_with(&[0xff, 0xd8]) {
        let mut found = None;
        segments(bytes, |marker, body| {
            if marker == 0xe1 {
                found = body.strip_prefix(b"Exif\0\0");
            }
            found.is_none() && marker != SCAN
        });
        return found;
    }
    if let Some(chunks) = bytes.strip_prefix(b"\x89PNG\r\n\x1a\n") {
        let mut chunks = png_chunks(chunks);
        return chunks.find_map(|(name, body)| (name == b"eXIf").then_some(body));
    }
    if bytes.starts_with(b"RIFF") && bytes.get(8..12)? == b"WEBP" {
        let mut chunks = webp_chunks(&bytes[12..]);
        let found = chunks.find_map(|(name, body)| (name == b"EXIF").then_some(body?))?;
        return Some(found.strip_prefix(b"Exif\0\0").unwrap_or(found));
    }
    heif(bytes)
}

/// The marker before the picture itself, or a part of it, in a JPEG.
pub(crate) const SCAN: u8 = 0xda;

/// Hands over the marker and the body of each segment of a JPEG, until it's
/// told to stop. Between them can be a piece of the picture.
pub(crate) fn segments<'a>(bytes: &'a [u8], mut each: impl FnMut(u8, &'a [u8]) -> bool) {
    let mut at = 2;
    let next = |at: usize| Some(at + bytes.get(at..)?.iter().position(|byte| *byte == 0xff)?);
    while let Some(found) = next(at) {
        let Some(&marker) = bytes.get(found + 1) else {
            return;
        };
        at = found + 1;
        match marker {
            0xff => continue,
            // A byte of the picture, or a mark without a body.
            0 | 1 | 0xd0..=0xd8 => {
                at += 1;
                continue;
            }
            0xd9 => return,
            _ => {}
        }
        let mut front = Front(bytes.get(at + 1..).unwrap_or_default());
        let length = front.number(2).unwrap_or(0) as usize;
        let body = front.0.get(..length.saturating_sub(2)).unwrap_or_default();
        if !each(marker, body) {
            return;
        }
        at += 1 + length;
    }
}

pub(crate) fn png_chunks(mut rest: &[u8]) -> impl Iterator<Item = (&[u8], &[u8])> {
    std::iter::from_fn(move || {
        let length = Front(rest).number(4)? as usize;
        let (name, body) = (rest.get(4..8)?, rest.get(8..8 + length)?);
        rest = rest.get(12 + length..).unwrap_or_default();
        Some((name, body))
    })
}

/// The body is none when it doesn't end in the file. That's the last one then.
pub(crate) fn webp_chunks(mut rest: &[u8]) -> impl Iterator<Item = (&[u8], Option<&[u8]>)> {
    std::iter::from_fn(move || {
        let length = u32::from_le_bytes(*rest.get(4..8)?.first_chunk()?) as usize;
        let (name, body) = (&rest[..4], rest.get(8..8 + length));
        rest = rest.get(8 + length + (length & 1)..).unwrap_or_default();
        Some((name, body))
    })
}

/// Takes numbers off the front.
struct Front<'a>(&'a [u8]);

impl Front<'_> {
    fn number(&mut self, size: usize) -> Option<u64> {
        let (number, rest) = self.0.split_at_checked(size)?;
        self.0 = rest;
        Some(
            number
                .iter()
                .fold(0, |all, byte| all << 8 | u64::from(*byte)),
        )
    }
}

/// What HEIC and AVIF files are made of.
fn boxes(mut rest: &[u8]) -> impl Iterator<Item = (&[u8], &[u8])> {
    std::iter::from_fn(move || {
        let name = rest.get(4..8)?;
        let (from, to) = match Front(rest).number(4)? {
            0 => (8, rest.len()),
            1 => (16, usize::try_from(Front(&rest[8..]).number(8)?).ok()?),
            size => (8, size as usize),
        };
        let body = rest.get(from..to)?;
        rest = &rest[to..];
        Some((name, body))
    })
}

/// The details of a HEIC or AVIF file. They're an item of their own, and one
/// list says which, and another one where it is.
fn heif(bytes: &[u8]) -> Option<&[u8]> {
    let named = |all, wanted: &[u8]| {
        let mut boxes = boxes(all);
        boxes.find_map(|(name, body)| (name == wanted).then_some(body))
    };
    let meta = named(bytes, b"meta")?.get(4..)?;
    let items = named(meta, b"iinf")?;
    let items = items.get(if *items.first()? == 0 { 6 } else { 8 }..)?;
    let wanted = boxes(items).find_map(|(_, body)| {
        let id = if *body.first()? == 2 { 2 } else { 4 };
        let is_wanted = body.get(6 + id..10 + id)? == b"Exif";
        is_wanted.then(|| Front(&body[4..]).number(id))?
    })?;
    let places = named(meta, b"iloc")?;
    let version = *places.first()?;
    let mut places = Front(places.get(4..)?);
    let sizes = places.number(2)?;
    let size = |shift: u32| (sizes >> shift & 15) as usize;
    let (offset, length, base) = (size(12), size(8), size(4));
    let index = if version == 0 { 0 } else { size(0) };
    let id = if version == 2 { 4 } else { 2 };
    for _ in 0..places.number(id)? {
        let item = places.number(id)?;
        let within = match version {
            0 => 0,
            _ => places.number(2)? & 15,
        };
        places.number(2)?;
        let base = places.number(base)?;
        let parts = places.number(2)? as usize;
        if item != wanted {
            places.0 = places.0.get(parts * (index + offset + length)..)?;
            continue;
        }
        places.number(index)?;
        let from = usize::try_from(base.checked_add(places.number(offset)?)?).ok()?;
        let to = from.checked_add(usize::try_from(places.number(length)?).ok()?)?;
        let all = match within {
            0 => bytes,
            _ => named(meta, b"idat")?,
        };
        let details = all.get(from..to)?;
        let skip = Front(details).number(4)? as usize;
        // Nobody writes these few bytes in more than one part.
        return (parts == 1).then(|| details.get(4 + skip..))?;
    }
    None
}

/// Lists of entries, each with a tag, what kind of value it has, how many, and
/// the value or where it is.
struct Details<'a> {
    bytes: &'a [u8],
    /// The last byte of a number comes first.
    little: bool,
}

impl<'a> Details<'a> {
    fn open(bytes: &'a [u8]) -> Option<Self> {
        let little = match bytes.get(..2)? {
            b"II" => true,
            b"MM" => false,
            _ => return None,
        };
        Some(Self { bytes, little })
    }

    fn number(&self, at: usize, size: usize) -> Option<usize> {
        let bytes = self.bytes.get(at..at.checked_add(size)?)?;
        let add = |all: usize, byte: &u8| all << 8 | usize::from(*byte);
        Some(match self.little {
            true => bytes.iter().rev().fold(0, add),
            false => bytes.iter().fold(0, add),
        })
    }

    /// Where the value of the first entry with this tag is, if it's of this
    /// kind, and the value.
    fn value(&self, list: usize, tag: usize, kind: usize) -> Option<(usize, &'a [u8])> {
        let count = self.number(list, 2)?;
        let mut entries = (0..count).map(|n| list + 2 + n * 12);
        let at = entries.find(|at| self.number(*at, 2) == Some(tag))?;
        if self.number(at + 2, 2)? != kind {
            return None;
        }
        let one = match kind {
            FRACTION => 8,
            NUMBER => 4,
            _ => 1,
        };
        let size = self.number(at + 4, 4)?.checked_mul(one)?;
        let from = match size {
            0..=4 => at + 8,
            5..=LONGEST => self.number(at + 8, 4)?,
            _ => return None,
        };
        let value = self.bytes.get(from..from.checked_add(size)?)?;
        Some((from, value))
    }

    fn text(&self, list: usize, tag: usize) -> Option<&'a str> {
        let (_, text) = self.value(list, tag, TEXT)?;
        let text = text.split(|byte| *byte == 0).next()?;
        let text = std::str::from_utf8(text).ok()?.trim_matches(' ');
        (!text.is_empty()).then_some(text)
    }

    /// Another list.
    fn list(&self, tag: usize) -> Option<usize> {
        let first = self.number(4, 4)?;
        let (at, _) = self.value(first, tag, NUMBER)?;
        self.number(at, 4)
    }

    fn taken(&self) -> Option<String> {
        let list = self.list(DETAILS)?;
        TAKEN.into_iter().find_map(|(at, offset)| {
            let at = moment(self.text(list, at)?)?;
            let offset = self.text(list, offset).and_then(hours);
            Some(at + offset.unwrap_or_default())
        })
    }

    fn place(&self) -> Option<(f64, f64)> {
        let list = self.list(PLACE)?;
        let north = self.degrees(list, NORTH, ["N", "S"], 90.0)?;
        let east = self.degrees(list, EAST, ["E", "W"], 180.0)?;
        // Cameras that don't know write zeros.
        (north.abs() > 1e-6 || east.abs() > 1e-6).then_some((north, east))
    }

    fn degrees(&self, list: usize, side: usize, sides: [&str; 2], most: f64) -> Option<f64> {
        let (from, value) = self.value(list, side + 1, FRACTION)?;
        if value.len() < 24 {
            return None;
        }
        let part = |n: usize| {
            let at = from + n * 8;
            Some(self.number(at, 4)? as f64 / self.number(at + 4, 4)? as f64)
        };
        let at = part(0)? + part(1)? / 60.0 + part(2)? / 3600.0;
        let side = self.text(list, side)?;
        let sign = match sides
            .iter()
            .position(|one| side.eq_ignore_ascii_case(one))?
        {
            0 => 1.0,
            _ => -1.0,
        };
        (at.is_finite() && at <= most).then_some(at * sign)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::photo::tests::{at, jpeg, said};
    use exif::{Field, Tag};
    use std::time::Instant;

    #[test]
    fn when_and_where() {
        let north = [(35, 1), (41, 1), (2220, 100)];
        let east = [(139, 1), (41, 1), (30, 1)];
        let photo = jpeg(
            40,
            30,
            &[
                said(Tag::DateTimeOriginal, "2019:07:04 18:30:05"),
                said(Tag::OffsetTimeOriginal, "+09:00"),
                said(Tag::DateTimeDigitized, "2020:01:01 00:00:00"),
                at(Tag::GPSLatitude, north),
                said(Tag::GPSLatitudeRef, "S"),
                at(Tag::GPSLongitude, east),
                said(Tag::GPSLongitudeRef, "E"),
            ],
        );
        let facts = facts(&photo);
        assert_eq!(facts.taken.as_deref(), Some("2019-07-04T18:30:05+09:00"));
        let (latitude, longitude) = facts.at.unwrap();
        assert!((latitude + 35.689_5).abs() < 1e-4, "{latitude}");
        assert!((longitude - 139.691_666).abs() < 1e-4, "{longitude}");
    }

    #[test]
    fn what_a_camera_doesnt_know() {
        let taken = |fields: &[Field]| facts(&jpeg(40, 30, fields)).taken;
        let original = |text| said(Tag::DateTimeOriginal, text);
        let local = Some("2019-07-04T18:30:05".to_owned());
        assert_eq!(taken(&[original("2019:07:04 18:30:05")]), local);
        let odd = said(Tag::OffsetTimeOriginal, "   :  ");
        assert_eq!(taken(&[original("2019:07:04 18:30:05"), odd]), local);
        let digitized = said(Tag::DateTimeDigitized, "2019:07:04 18:30:05");
        assert_eq!(taken(&[original("0000:00:00 00:00:00"), digitized]), local);
        assert_eq!(taken(&[original("    :  :     :  :  ")]), None);
        assert_eq!(taken(&[]), None);
        let zero = [(0, 1), (0, 1), (0, 1)];
        let nowhere = [(1, 0), (0, 0), (0, 1)];
        for parts in [zero, nowhere, [(200, 1), (0, 1), (0, 1)]] {
            let photo = jpeg(
                40,
                30,
                &[
                    at(Tag::GPSLatitude, parts),
                    said(Tag::GPSLatitudeRef, "N"),
                    at(Tag::GPSLongitude, parts),
                    said(Tag::GPSLongitudeRef, "E"),
                ],
            );
            assert_eq!(facts(&photo).at, None);
        }
        assert_eq!(facts(b"nothing of the kind"), Facts::default());
    }

    /// A list of entries, the way they're stored.
    fn list(entries: &[[u32; 4]]) -> Vec<u8> {
        let mut all = (entries.len() as u16).to_le_bytes().to_vec();
        for [tag, kind, count, value] in entries {
            all.extend((*tag as u16).to_le_bytes());
            all.extend((*kind as u16).to_le_bytes());
            all.extend([count.to_le_bytes(), value.to_le_bytes()].concat());
        }
        all.extend([0; 4]);
        all
    }

    /// Each would take a careless reader hours or gigabytes.
    #[test]
    fn whatever_it_points_at() {
        let start = b"II*\0\x08\0\0\0";
        let there = |more: Vec<u8>| [&start[..], &more].concat();
        let many: Vec<_> = (0..60_000).map(|n| [0x8769, 4, 1, 720_014 + n]).collect();
        let overlapping = there([list(&many), vec![0xff; 1 << 20]].concat());
        // It's its own list.
        let itself = there(list(&[[0x8769, 4, 1, 8], [0x8825, 4, 1, 8]]));
        let zeros = there(
            [
                list(&[[0x8769, 4, 1, 26]]),
                list(&[[0x9003, 2, 1 << 24, 44]]),
                vec![0; 1 << 24],
            ]
            .concat(),
        );
        let beyond = there(list(&[[0x8769, 4, 1, u32::MAX], [0x8825, 4, u32::MAX, 8]]));
        // Pieces without a size, and lists that say they're endless.
        let boxed = |name: &[u8; 4], body: &[u8]| {
            let length = (body.len() as u32 + 8).to_be_bytes();
            [&length[..], name, body].concat()
        };
        let items = [&[0, 0, 0, 0, 0xff, 0xff][..], &[0, 0, 0, 0].repeat(1 << 16)].concat();
        let places = [&[2, 0, 0, 0, 0, 0][..], &[0xff; 4], &[0; 1 << 16]].concat();
        let meta = [vec![0; 4], boxed(b"iinf", &items), boxed(b"iloc", &places)].concat();
        let heic = [boxed(b"ftyp", b"heic"), boxed(b"meta", &meta)].concat();
        for photo in [overlapping, itself, zeros, beyond, heic] {
            let since = Instant::now();
            assert_eq!(facts(&photo), Facts::default());
            assert!(since.elapsed().as_secs() < 2);
        }
    }
}

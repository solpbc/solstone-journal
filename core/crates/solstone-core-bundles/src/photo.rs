// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A small preview of a photo.
//!
//! A file can say that it's any size, and can be made to take hours or all the
//! memory there is. So what it will take is worked out from how it starts, and
//! a picture that takes too much isn't unpacked at all.

use std::io::Cursor;

use image::codecs::jpeg::JpegEncoder;
use image::metadata::Orientation;
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, Limits, Rgb, RgbImage};

use crate::camera::{SCAN, png_chunks, segments, webp_chunks};
use crate::insides::Why;
use crate::kind;

const MIB: u64 = 1 << 20;
/// A preview's longest edge.
const EDGE: u32 = 256;
const QUALITY: u8 = 70;
/// The biggest picture that a preview is made of. Phones take 108 megapixels.
const MOST_PIXELS: u64 = 120_000_000;
const LONGEST_SIDE: u32 = 65_535;
/// The memory for everything that isn't the picture itself.
const BESIDE: u64 = 16 * MIB;
/// A JPEG can go over its picture again and again, or say very much about it
/// first. The same goes for a PNG.
const MOST_SCANS: u64 = 100;
const MOST_SCANNED: u64 = 2_000_000_000;
const MOST_SEGMENTS: usize = 2_000;
const MOST_CHUNKS: usize = 10_000;
/// The most memory that each byte of a losslessly packed WebP can ask for.
/// It's for tables, and nothing at its start says how many there will be.
const TABLES: u64 = 6_000;

/// Whether a file with this name is a photo that's read.
pub(crate) fn is_read(path: &str) -> bool {
    let extension = kind::extension(kind::name(path)).unwrap_or_default();
    !kind::name(path).starts_with("._")
        && matches!(
            extension.as_str(),
            "jpg"
                | "jpeg"
                | "jpe"
                | "jfif"
                | "png"
                | "gif"
                | "webp"
                | "heic"
                | "heif"
                | "hif"
                | "avif"
                | "tif"
                | "tiff"
        )
}

/// A picture that a preview can be made of.
pub(crate) struct Picture<'a> {
    bytes: &'a [u8],
    /// Of the picture the right way up.
    pub(crate) width: u32,
    pub(crate) height: u32,
    /// The memory it takes to unpack it.
    pub(crate) takes: u64,
}

impl<'a> Picture<'a> {
    /// Only looks at how it starts, and at what it's made of.
    pub(crate) fn open(bytes: &'a [u8]) -> Result<Self, Why> {
        let format = format(bytes)?;
        let extra = Extra::of(bytes, format)?;
        let mut decoder = decoder(bytes, format, BESIDE).ok_or(Why::Damaged)?;
        let stored = decoder.dimensions();
        let pixels = u64::from(stored.0) * u64::from(stored.1);
        if pixels == 0 {
            return Err(Why::Damaged);
        }
        let is_too_big = pixels > MOST_PIXELS
            || stored.0.max(stored.1) > LONGEST_SIDE
            || extra.scans * pixels > MOST_SCANNED;
        if is_too_big {
            return Err(Why::TooBig);
        }
        if extra.inner.0 > stored.0 || extra.inner.1 > stored.1 {
            return Err(Why::Damaged);
        }
        let takes = decoder.total_bytes() + pixels * extra.each + extra.all + BESIDE;
        let is_on_its_side = matches!(
            decoder.orientation(),
            Ok(Orientation::Rotate90
                | Orientation::Rotate270
                | Orientation::Rotate90FlipH
                | Orientation::Rotate270FlipH)
        );
        let (width, height) = match is_on_its_side {
            true => (stored.1, stored.0),
            false => stored,
        };
        // Only its first picture is looked at, and no honest one is longer.
        let bytes = match format {
            ImageFormat::Gif => {
                let most = usize::try_from(pixels * 2 + MIB).unwrap_or(usize::MAX);
                &bytes[..bytes.len().min(most)]
            }
            _ => bytes,
        };
        Ok(Self {
            bytes,
            width,
            height,
            takes,
        })
    }

    /// A JPEG, the right way up, with nothing of the photo's own details in it.
    pub(crate) fn preview(&self) -> Option<Vec<u8>> {
        let mut decoder = decoder(self.bytes, format(self.bytes).ok()?, self.takes)?;
        let turned = decoder.orientation().unwrap_or(Orientation::NoTransforms);
        let mut picture = DynamicImage::from_decoder(decoder).ok()?;
        if picture.width().max(picture.height()) > EDGE {
            picture = picture.thumbnail(EDGE, EDGE);
        }
        picture.apply_orientation(turned);
        let mut jpeg = Vec::new();
        let mut encoder = JpegEncoder::new_with_quality(&mut jpeg, QUALITY);
        let encoded = encoder.encode_image(&on_white(&picture));
        encoded.ok().map(|()| jpeg)
    }
}

fn format(bytes: &[u8]) -> Result<ImageFormat, Why> {
    let ours = [
        ImageFormat::Jpeg,
        ImageFormat::Png,
        ImageFormat::Gif,
        ImageFormat::WebP,
    ];
    match image::guess_format(bytes) {
        Ok(format) if ours.contains(&format) => Ok(format),
        Ok(_) => Err(Why::NoReader),
        // HEIC and AVIF.
        Err(_) if bytes.get(4..8) == Some(b"ftyp") => Err(Why::NoReader),
        Err(_) => Err(Why::Damaged),
    }
}

/// This only opens it. It never gets to use more memory than that.
fn decoder(bytes: &[u8], format: ImageFormat, memory: u64) -> Option<impl ImageDecoder + '_> {
    let mut limits = Limits::no_limits();
    limits.max_alloc = Some(memory);
    let mut reader = ImageReader::with_format(Cursor::new(bytes), format);
    reader.limits(limits);
    reader.into_decoder().ok()
}

/// What unpacking a picture takes besides the picture.
#[derive(Default)]
struct Extra {
    /// How many times all of a JPEG can be gone over.
    scans: u64,
    /// Bytes for each pixel.
    each: u64,
    /// Bytes for all of it.
    all: u64,
    /// How big the picture inside a WebP says it is.
    inner: (u32, u32),
}

impl Extra {
    fn of(bytes: &[u8], format: ImageFormat) -> Result<Self, Why> {
        match format {
            ImageFormat::Jpeg => Self::of_jpeg(bytes),
            ImageFormat::Png => {
                let chunks = png_chunks(bytes.get(8..).unwrap_or_default());
                match chunks.take_while(|(name, _)| name != b"IDAT").count() {
                    0..=MOST_CHUNKS => Ok(Self::default()),
                    _ => Err(Why::TooBig),
                }
            }
            ImageFormat::WebP => Self::of_webp(bytes),
            // What was shown before is under the picture.
            _ => Ok(Self {
                each: 4,
                ..Self::default()
            }),
        }
    }

    fn of_jpeg(bytes: &[u8]) -> Result<Self, Why> {
        let (mut before, mut extra) = (0, Self::default());
        segments(bytes, |marker, body| {
            extra.scans += u64::from(marker == SCAN);
            before += usize::from(extra.scans == 0);
            if marker == 0xc2 {
                // All of it is kept until the last scan, in two bytes for each
                // color.
                let colors = body.get(5).copied().map_or(4, u64::from);
                extra.each = 2 * colors.min(4) + 1;
            }
            extra.scans <= MOST_SCANS && before <= MOST_SEGMENTS
        });
        match extra.scans <= MOST_SCANS && before <= MOST_SEGMENTS {
            true => Ok(extra),
            false => Err(Why::TooBig),
        }
    }

    fn of_webp(bytes: &[u8]) -> Result<Self, Why> {
        let (mut extra, mut moves) = (Self::default(), false);
        extra.each = 4;
        for (name, body) in webp_chunks(bytes.get(12..).unwrap_or_default()) {
            // The reader believes the length, whatever it is.
            let body = body.ok_or(Why::Damaged)?;
            if name != b"ANMF" {
                extra.add_webp(name, body);
            } else if !std::mem::replace(&mut moves, true) {
                // Only the first of the pictures that move is unpacked.
                extra.each += 4;
                for (name, body) in webp_chunks(body.get(16..).unwrap_or_default()) {
                    extra.add_webp(name, body.ok_or(Why::Damaged)?);
                }
            }
        }
        Ok(extra)
    }

    fn add_webp(&mut self, name: &[u8], body: &[u8]) {
        match name {
            b"VP8L" => self.all += TABLES * body.len() as u64,
            // What can be seen through is packed the same way.
            b"ALPH" if body.first().is_some_and(|how| how & 3 == 1) => {
                self.all += TABLES * body.len() as u64;
            }
            b"VP8 " => {
                let side = |at: usize| match body.get(at..at + 2) {
                    Some(&[low, high]) => u32::from(u16::from_le_bytes([low, high]) & 0x3fff),
                    _ => 0,
                };
                let (width, height) = self.inner;
                self.inner = (width.max(side(6)), height.max(side(8)));
            }
            _ => {}
        }
    }
}

/// JPEG has nothing to see through.
fn on_white(picture: &DynamicImage) -> RgbImage {
    if !picture.color().has_alpha() {
        return picture.to_rgb8();
    }
    let picture = picture.to_rgba8();
    RgbImage::from_fn(picture.width(), picture.height(), |x, y| {
        let [red, green, blue, seen] = picture.get_pixel(x, y).0;
        let over = |color: u8| {
            let seen = u32::from(seen);
            let mixed = (u32::from(color) * seen + 255 * (255 - seen)) / 255;
            u8::try_from(mixed).unwrap_or(u8::MAX)
        };
        Rgb([over(red), over(green), over(blue)])
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::camera::{Facts, facts};
    use exif::experimental::Writer;
    use exif::{Field, In, Rational, Tag, Value};
    use image::{ImageEncoder, Rgba, RgbaImage};

    pub(crate) fn field(tag: Tag, value: Value) -> Field {
        let ifd_num = In::PRIMARY;
        Field {
            tag,
            ifd_num,
            value,
        }
    }

    pub(crate) fn said(tag: Tag, text: &str) -> Field {
        field(tag, Value::Ascii(vec![text.as_bytes().to_vec()]))
    }

    pub(crate) fn at(tag: Tag, parts: [(u32, u32); 3]) -> Field {
        let parts = parts.map(|(num, denom)| Rational { num, denom });
        field(tag, Value::Rational(parts.to_vec()))
    }

    fn tiff(fields: &[Field]) -> Vec<u8> {
        let mut writer = Writer::new();
        fields.iter().for_each(|field| writer.push_field(field));
        let mut out = Cursor::new(Vec::new());
        writer.write(&mut out, false).unwrap();
        out.into_inner()
    }

    /// Left half red, right half blue.
    pub(crate) fn jpeg(width: u32, height: u32, fields: &[Field]) -> Vec<u8> {
        let picture = RgbImage::from_fn(width, height, |x, _| match x < width / 2 {
            true => Rgb([250, 0, 0]),
            false => Rgb([0, 0, 250]),
        });
        let mut out = Vec::new();
        let mut encoder = JpegEncoder::new_with_quality(&mut out, 90);
        if !fields.is_empty() {
            encoder.set_exif_metadata(tiff(fields)).unwrap();
        }
        encoder.encode_image(&picture).unwrap();
        out
    }

    fn preview(bytes: &[u8]) -> Option<Vec<u8>> {
        Picture::open(bytes).ok()?.preview()
    }

    fn size(bytes: &[u8]) -> Result<(u32, u32), Why> {
        Picture::open(bytes).map(|picture| (picture.width, picture.height))
    }

    #[test]
    fn previews_are_small_and_upright() {
        let red = |pixel: &Rgb<u8>| pixel.0[0] > 200 && pixel.0[2] < 60;
        let upright = preview(&jpeg(1000, 500, &[])).unwrap();
        let seen = image::load_from_memory(&upright).unwrap().to_rgb8();
        assert_eq!(seen.dimensions(), (256, 128));
        assert!(red(seen.get_pixel(20, 64)) && !red(seen.get_pixel(236, 64)));
        // One that's small already isn't made bigger.
        let small = preview(&jpeg(40, 30, &[])).unwrap();
        assert_eq!(size(&small), Ok((40, 30)));
    }

    /// Every corner has a color of its own, and there are eight ways to hold it.
    #[test]
    fn however_it_was_held() {
        let colors = [[250, 0, 0], [0, 250, 0], [0, 0, 250], [250, 250, 0]];
        // Where the first row and the first column of what's stored belong,
        // as the standard says it, and from that the color of each corner:
        // top left, top right, bottom left, bottom right.
        let held = [
            (1, [0, 1, 2, 3]),
            (2, [1, 0, 3, 2]),
            (3, [3, 2, 1, 0]),
            (4, [2, 3, 0, 1]),
            (5, [0, 2, 1, 3]),
            (6, [2, 0, 3, 1]),
            (7, [3, 1, 2, 0]),
            (8, [1, 3, 0, 2]),
        ];
        let picture = RgbImage::from_fn(1000, 500, |x, y| {
            Rgb(colors[usize::from(x >= 500) + 2 * usize::from(y >= 250)])
        });
        for (way, corners) in held {
            let details = [
                field(Tag::Orientation, Value::Short(vec![way])),
                said(Tag::DateTimeOriginal, "2019:07:04 18:30:05"),
                at(Tag::GPSLatitude, [(35, 1), (41, 1), (30, 1)]),
                said(Tag::GPSLatitudeRef, "N"),
            ];
            let mut photo = Vec::new();
            let mut encoder = JpegEncoder::new_with_quality(&mut photo, 90);
            encoder.set_exif_metadata(tiff(&details)).unwrap();
            encoder.encode_image(&picture).unwrap();
            let upright = if way < 5 { (1000, 500) } else { (500, 1000) };
            assert_eq!(size(&photo), Ok(upright), "{way}");
            let small = preview(&photo).unwrap();
            let seen = image::load_from_memory(&small).unwrap().to_rgb8();
            let (width, height) = seen.dimensions();
            let is = if way < 5 { (256, 128) } else { (128, 256) };
            assert_eq!((width, height), is, "{way}");
            let (right, low) = (width - 10, height - 10);
            for (at, color) in [(10, 10), (right, 10), (10, low), (right, low)]
                .into_iter()
                .zip(corners)
            {
                let pixel = seen.get_pixel(at.0, at.1).0;
                let mut off = pixel.iter().zip(colors[color]);
                assert!(
                    off.all(|(a, b)| a.abs_diff(b) < 40),
                    "{way} {at:?} {pixel:?}"
                );
            }
            assert_eq!(facts(&small), Facts::default());
            for told in [b"Exif".as_slice(), b"xap/", b"2019"] {
                assert!(!small.windows(told.len()).any(|bytes| bytes == told));
            }
        }
    }

    #[test]
    fn why_there_is_none() {
        assert_eq!(size(b"\0\0\0\x18ftypheic\0\0\0\0"), Err(Why::NoReader));
        assert_eq!(size(b"II*\0\x08\0\0\0"), Err(Why::NoReader));
        assert_eq!(size(b""), Err(Why::Damaged));
    }

    #[test]
    fn a_progressive_one_takes_more() {
        let whole = jpeg(400, 300, &[]);
        let takes = |bytes: &[u8]| Picture::open(bytes).unwrap().takes;
        assert_eq!(takes(&whole), 400 * 300 * 3 + BESIDE);
        let mut progressive = whole.clone();
        let frame = whole
            .windows(2)
            .position(|two| two == [0xff, 0xc0])
            .unwrap();
        progressive[frame + 1] = 0xc2;
        assert_eq!(takes(&progressive), 400 * 300 * 10 + BESIDE);
    }

    /// Everything here is small, and would take hours or gigabytes.
    #[test]
    fn what_would_take_too_much_isnt_begun() {
        let whole = jpeg(400, 300, &[]);
        let find = |marker: u8| {
            let mut two = whole.windows(2);
            two.position(|two| two == [0xff, marker]).unwrap()
        };
        let (scan, end) = (find(SCAN), whole.len() - 2);
        let scans = |n: usize| [&whole[..end], &whole[scan..end].repeat(n), &whole[end..]].concat();
        assert_eq!(size(&scans(90)), Ok((400, 300)));
        assert_eq!(size(&scans(100)), Err(Why::TooBig));
        // 60,000 pixels on each side, over and over.
        let mut huge = scans(2);
        let frame = find(0xc0);
        huge[frame + 5..frame + 9].copy_from_slice(&[0x75, 0x30, 0x0e, 0xa6]);
        assert_eq!(size(&huge), Ok((3750, 30_000)));
        let mut huge = scans(20);
        huge[frame + 5..frame + 9].copy_from_slice(&[0x75, 0x30, 0x0e, 0xa6]);
        assert_eq!(size(&huge), Err(Why::TooBig));
        let note = [0xff, 0xe1, 0, 4, b'x', b'x'];
        let notes = |n: usize| [&whole[..2], &note.repeat(n), &whole[2..]].concat();
        assert_eq!(size(&notes(1_900)), Ok((400, 300)));
        assert_eq!(size(&notes(2_000)), Err(Why::TooBig));

        let mut png = Cursor::new(Vec::new());
        let gray = RgbImage::from_pixel(20, 20, Rgb([90; 3]));
        gray.write_to(&mut png, ImageFormat::Png).unwrap();
        let png = png.into_inner();
        let words = b"\0\0\0\x03tEXta\0b\x1d\x9c\x0b\xc4".repeat(10_000);
        let png = [&png[..33], &words, &png[33..]].concat();
        assert_eq!(size(&png), Err(Why::TooBig));
    }

    #[test]
    fn a_webp_has_to_be_what_it_says() {
        let chunk = |name: &[u8; 4], body: &[u8]| {
            let length = (body.len() as u32).to_le_bytes();
            let odd = &[0][..body.len() & 1];
            [name, &length[..], body, odd].concat()
        };
        let webp = |chunks: &[Vec<u8>]| {
            let chunks = chunks.concat();
            let length = (chunks.len() as u32 + 4).to_le_bytes();
            [b"RIFF", &length[..], b"WEBP", &chunks].concat()
        };
        let extra = |chunks: &[Vec<u8>]| Extra::of(&webp(chunks), ImageFormat::WebP);
        let all = |chunks: &[Vec<u8>]| extra(chunks).unwrap().all;
        // Its tables are bigger the longer it is, whatever it's a part of.
        let lossless = chunk(b"VP8L", &[0x2f; 1000]);
        assert_eq!(all(std::slice::from_ref(&lossless)), 6_000_000);
        let clear = |how: u8| chunk(b"ALPH", &[&[how][..], &[0; 499]].concat());
        assert_eq!(all(&[clear(1), chunk(b"VP8 ", b"")]), 3_000_000);
        assert_eq!(all(&[clear(0), chunk(b"VP8 ", b"")]), 0);
        let moving = chunk(b"ANMF", &[&[0; 16][..], &lossless].concat());
        assert_eq!(all(&[moving.clone(), moving.clone()]), 6_000_000);
        // One that says it's four gigabytes, wherever it is.
        let long = [&b"EXIF"[..], &[0xff; 4]].concat();
        for chunks in [&[long.clone()][..], &[moving, long]] {
            assert_eq!(extra(chunks).err(), Some(Why::Damaged));
        }
        let picture = [&[0; 6][..], &[0xff; 4]].concat();
        let inner = extra(&[chunk(b"VP8 ", &picture)]).unwrap().inner;
        assert_eq!(inner, (0x3fff, 0x3fff));
    }

    #[test]
    fn what_can_be_seen_through_is_white() {
        let clear = RgbaImage::from_pixel(20, 20, Rgba([0, 0, 0, 0]));
        let mut out = Cursor::new(Vec::new());
        clear.write_to(&mut out, ImageFormat::Png).unwrap();
        let seen = image::load_from_memory(&preview(&out.into_inner()).unwrap()).unwrap();
        assert!(seen.to_rgb8().get_pixel(10, 10).0.iter().all(|c| *c > 240));
    }

    #[test]
    fn what_isnt_a_picture_gives_none() {
        let whole = jpeg(400, 300, &[]);
        assert!(preview(&whole[..60]).is_none());
        assert!(preview(b"").is_none());
        assert!(preview(b"BM not one of these").is_none());
        // It says that it's far bigger than it is.
        let mut lies = whole.clone();
        let frame = lies.windows(2).position(|two| two == [0xff, 0xc0]).unwrap();
        lies[frame + 5..frame + 9].fill(0xff);
        assert_eq!(size(&lies), Err(Why::TooBig));
        assert!(preview(&lies).is_none());
        // Whatever comes of these, it ends.
        let small = jpeg(64, 48, &[]);
        for at in (0..small.len()).step_by(3) {
            let mut broken = small.clone();
            broken[at] ^= 0x55;
            let _ = (preview(&broken), facts(&broken));
        }
    }
}

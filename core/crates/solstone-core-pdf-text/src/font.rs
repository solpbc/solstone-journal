// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What the codes in a page's texts stand for, and how far each one goes.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use hayro_cmap::{BfString, CMap, CMapName, CidFamily, WritingMode, load_embedded};
use hayro_syntax::budget::Room;
use hayro_syntax::object::{Array, Dict, Name, Number, Object, Stream};
use ttf_parser::{RawFace, Tag, cff, cmap};

use crate::Steps;
use crate::glyphs::{self, Codes};

/// How many character maps that the journal brings are opened for one file.
/// Some are big, and lead to others.
const MAPS: u32 = 40;
const WIDTHS: usize = 70_000;
/// How many ranges say how long a code is.
const LENGTHS: usize = 64;
/// About what these take, however small the file makes them look.
const PER_FONT: u64 = 3_000;
const PER_PROGRAM: u64 = 300_000;
/// How much is read of one that names its glyphs at the start.
const START_OF_TYPE_1: usize = 60_000;
/// In bytes: a font with its 256 letters and widths, one range of widths, one
/// letter of a big font, and one of the maps that the journal brings.
const FONT: usize = 24_000;
const RANGE: usize = 48;
const LETTER: usize = 100;
const MAP: usize = 1 << 19;

/// One code of a text, and what it draws.
pub(crate) struct Glyph {
    pub(crate) text: Option<String>,
    /// For a letter as high as one.
    pub(crate) width: f64,
    pub(crate) bytes: usize,
    pub(crate) is_space: bool,
    /// How long the text was that the file has for it, if it's used or not.
    pub(crate) length: usize,
}

pub(crate) struct Font {
    pub(crate) is_vertical: bool,
    /// How high its letters are, when it's not one.
    pub(crate) height: f64,
    /// What the file says that the codes are.
    says: Option<CMap>,
    kind: Kind,
    _room: Room,
}

enum Kind {
    /// Each code is one byte.
    Bytes {
        texts: Vec<Option<String>>,
        widths: Vec<f64>,
    },
    Codes(Box<Wide>),
}

/// A font with more than 256 glyphs. A code leads to a number, and that to a
/// glyph.
struct Wide {
    numbers: Rc<CMap>,
    /// How many bytes a code has, and the lowest and highest one.
    lengths: Vec<(u8, u32, u32)>,
    /// The codes are letters themselves.
    are_letters: bool,
    letters: Option<Rc<CMap>>,
    /// What the font's own program says, by number.
    own: HashMap<u32, String>,
    /// From, to, and how wide.
    widths: Vec<(u32, u32, f64)>,
    others: f64,
}

/// The character maps that come with the journal, and how many were opened.
#[derive(Default)]
pub(crate) struct Maps {
    known: HashMap<Vec<u8>, Option<Rc<CMap>>>,
    opened: Cell<u32>,
    room: RefCell<Room>,
}

impl Maps {
    /// Whether it asked for more of them than it gets.
    pub(crate) fn are_too_many(&self) -> bool {
        self.opened.get() > MAPS
    }

    fn open(&self, name: CMapName<'_>) -> Option<&'static [u8]> {
        self.opened.set(self.opened.get() + 1);
        let is_fine = !self.are_too_many() && self.room.borrow_mut().more(MAP);
        is_fine.then(|| load_embedded(name))?
    }

    fn named(&mut self, name: &[u8]) -> Option<Rc<CMap>> {
        if let Some(known) = self.known.get(name) {
            return known.clone();
        }
        let map = match name {
            b"Identity-H" => Some(CMap::identity_h()),
            b"Identity-V" => Some(CMap::identity_v()),
            _ => {
                let map = self.open(CMapName::from_bytes(name));
                map.and_then(|map| CMap::parse(map, |name| self.open(name)))
            }
        };
        let map = map.map(Rc::new);
        if self.known.len() < 2 * MAPS as usize {
            self.known.insert(name.to_owned(), map.clone());
        }
        map
    }

    fn within(&self, stream: &Stream<'_>, steps: &mut Steps, room: &mut Room) -> Option<CMap> {
        let map = stream.decoded_data().ok()?;
        // A line with six letters becomes about sixty bytes.
        if !steps.take(map.len() as u64 / 2 + 100) || !room.more(map.len().saturating_mul(10)) {
            return None;
        }
        CMap::parse(&map, |name| self.open(name))
    }
}

fn text_in(found: BfString) -> String {
    match found {
        BfString::Char(letter) => letter.to_string(),
        BfString::String(text) => text,
    }
}

fn known(text: String) -> Option<String> {
    // What some programs write when they don't know.
    let is_known = |letter: char| !matches!(letter, '\0' | '\u{fffd}');
    text.chars().all(is_known).then_some(text)
}

/// The program that draws its glyphs, if the file has it.
fn program(descriptor: Option<&Dict<'_>>, steps: &mut Steps) -> Option<(bool, Vec<u8>)> {
    let streams = ["FontFile", "FontFile2", "FontFile3"].map(|key| (key == "FontFile", key));
    let (is_type_1, stream) = streams.into_iter().find_map(|(is_type_1, key)| {
        let stream = descriptor?.get::<Stream<'_>>(key)?;
        Some((is_type_1, stream))
    })?;
    let all = match is_type_1 {
        true => START_OF_TYPE_1 as u64,
        false => PER_PROGRAM,
    };
    if !steps.take(all) {
        return None;
    }
    let program = stream.decoded_data().ok()?;
    Some((is_type_1, program.into_owned()))
}

/// `dup 65 /A put`, in the part of a Type 1 font that can be read.
fn names_in_type_1(font: &[u8]) -> Vec<(u8, &str)> {
    let start = &font[..font.len().min(START_OF_TYPE_1)];
    let is_word = |byte: &u8| !byte.is_ascii_whitespace();
    let mut words = start
        .split(|byte| !is_word(byte))
        .filter(|word| !word.is_empty())
        .map(|word| std::str::from_utf8(word).unwrap_or_default())
        .skip_while(|word| *word != "/Encoding")
        .take_while(|word| *word != "eexec");
    let mut names = Vec::new();
    while words.by_ref().any(|word| word == "dup") {
        let code = words.next().and_then(|code| code.parse().ok());
        let name = words.next().and_then(|name| name.strip_prefix('/'));
        names.extend(code.zip(name));
    }
    names
}

/// The compact kind, on its own or in an OpenType font.
fn compact(font: &[u8]) -> Option<cff::Table<'_>> {
    let table = match RawFace::parse(font, 0) {
        Ok(face) => face.table(Tag::from_bytes(b"CFF "))?,
        Err(_) => font,
    };
    cff::Table::parse(table)
}

fn names_in_compact(font: &[u8]) -> Vec<(u8, &str)> {
    let Some(font) = compact(font) else {
        return Vec::new();
    };
    let name = |code| Some((code, font.glyph_name(font.glyph_index(code)?)?));
    (0..=255).filter_map(name).collect()
}

/// What each glyph is. A font only has a table that goes the other way, or
/// names.
fn texts_by_glyph(font: &[u8], steps: &mut Steps) -> HashMap<u32, String> {
    let mut texts = HashMap::new();
    let table = RawFace::parse(font, 0)
        .ok()
        .and_then(|face| face.table(Tag::from_bytes(b"cmap")))
        .and_then(cmap::Table::parse);
    let tables = table.into_iter().flat_map(|table| table.subtables);
    for table in tables.filter(cmap::Subtable::is_unicode).take(2) {
        // Not the parts that letters are made of. They look like letters, and
        // can share their glyphs.
        let letters = (' '..='\u{2e7f}').chain('\u{2fe0}'..='\u{d7ff}');
        let letters = letters.chain('\u{f900}'..='\u{2ffff}');
        for letter in letters {
            if let Some(glyph) = table
                .glyph_index(letter.into())
                .filter(|glyph| glyph.0 != 0)
            {
                let text = texts.entry(glyph.0.into());
                text.or_insert_with(|| letter.to_string());
            }
        }
    }
    // To find one name, it can go through all the ones before.
    let name_all = |font: &cff::Table<'_>| {
        let glyphs = u64::from(font.number_of_glyphs());
        glyphs * glyphs / 64
    };
    // Big ones have numbers for their glyphs, and no names.
    let has_names = |font: &cff::Table<'_>| font.glyph_name(ttf_parser::GlyphId(1)).is_some();
    if texts.is_empty()
        && let Some(font) = compact(font).filter(has_names)
        && steps.take(name_all(&font))
    {
        for glyph in 1..font.number_of_glyphs() {
            let name = font.glyph_name(ttf_parser::GlyphId(glyph));
            texts.extend(
                name.and_then(glyphs::text_of)
                    .map(|text| (glyph.into(), text)),
            );
        }
    }
    texts
}

/// Fonts that are drawn as pictures often name them after their codes, like
/// `a65` or `G41`.
fn is_code(name: &str, code: u8) -> bool {
    let mut digits = name.chars();
    let is_it = digits
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic());
    let is = |radix| u8::from_str_radix(digits.as_str(), radix) == Ok(code);
    is_it && (is(10) || is(16))
}

impl Font {
    pub(crate) fn open(dict: &Dict<'_>, maps: &mut Maps, steps: &mut Steps) -> Option<Self> {
        if !steps.take(PER_FONT) {
            return None;
        }
        let mut room = Room::take(FONT)?;
        let kind = dict.get::<Name<'_>>("Subtype")?;
        let says = dict.get::<Stream<'_>>("ToUnicode");
        let says = says.and_then(|says| maps.within(&says, steps, &mut room));
        if kind.as_ref() == b"Type0" {
            return Self::wide(dict, says, maps, steps, room);
        }
        let descriptor = dict.get::<Dict<'_>>("FontDescriptor");
        let (is_truetype, is_drawn) = (kind.as_ref() == b"TrueType", kind.as_ref() == b"Type3");
        let name = dict
            .get::<Name<'_>>("BaseFont")
            .map(|name| name.as_ref().iter().copied().take(200).collect::<Vec<_>>());
        let is_called = |part: &[u8]| {
            let mut parts = name.iter().flat_map(|name| name.windows(part.len()));
            parts.any(|at| at == part)
        };

        let (base, differences) = match dict.get::<Object<'_>>("Encoding") {
            Some(Object::Name(name)) => (Some(name), None),
            Some(Object::Dict(encoding)) => (
                encoding.get("BaseEncoding"),
                encoding.get::<Array<'_>>("Differences"),
            ),
            _ => (None, None),
        };
        let codes = match base.as_ref().map(|name| name.as_ref()) {
            Some(b"WinAnsiEncoding") => Codes::Windows,
            Some(b"MacRomanEncoding") => Codes::Mac,
            Some(_) => Codes::Standard,
            None if is_called(b"Dingbats") || is_called(b"dings") => Codes::Signs,
            None if is_called(b"Symbol") => Codes::Symbol,
            None if is_truetype => Codes::Windows,
            None => Codes::Standard,
        };
        let letter = |code| codes.letter(code).map(String::from);
        let mut texts: Vec<_> = (0..=255).map(letter).collect();
        if base.is_none()
            && !is_truetype
            && let Some((is_type_1, font)) = program(descriptor.as_ref(), steps)
        {
            let names = match is_type_1 {
                true => names_in_type_1(&font),
                false => names_in_compact(&font),
            };
            for (code, name) in names {
                if let Some(text) = glyphs::text_of(name) {
                    texts[usize::from(code)] = Some(text);
                }
            }
        }
        let mut code = 0_u32;
        for item in differences
            .iter()
            .flat_map(|all| all.iter::<Object<'_>>())
            .take(2_000)
        {
            match item {
                Object::Number(number) => code = number.as_f64() as u32,
                Object::Name(name) => {
                    if let Ok(code) = u8::try_from(code) {
                        let name = std::str::from_utf8(name.as_ref()).unwrap_or_default();
                        let is_code = is_drawn && is_code(name, code);
                        let text = glyphs::text_of(name);
                        let text = text.or_else(|| is_code.then(|| letter(code))?);
                        texts[usize::from(code)] = text;
                    }
                    code = code.saturating_add(1);
                }
                _ => {}
            }
        }

        let missing = descriptor.and_then(|all| all.get::<f32>("MissingWidth"));
        let mut widths = vec![f64::from(missing.unwrap_or(0.0)); 256];
        if let Some(given) = dict.get::<Array<'_>>("Widths") {
            let first = dict.get::<f32>("FirstChar").unwrap_or(0.0) as usize;
            let given = given.iter::<Object<'_>>().take(256);
            for (width, given) in widths.iter_mut().skip(first).zip(given) {
                if let Object::Number(given) = given {
                    *width = given.as_f64();
                }
            }
        } else {
            let is_courier = is_called(b"Courier");
            for (width, text) in widths.iter_mut().zip(&texts) {
                let letter = text.as_ref().and_then(|text| text.chars().next());
                *width = match is_courier {
                    true => 600.0,
                    false => glyphs::width_of(letter).into(),
                };
            }
        }
        let (unit, height) = match is_drawn {
            true => drawn_in(dict),
            false => (0.001, 1.0),
        };
        for width in &mut widths {
            *width *= unit;
        }
        Some(Self {
            is_vertical: false,
            height,
            says,
            kind: Kind::Bytes { texts, widths },
            _room: room,
        })
    }

    fn wide(
        dict: &Dict<'_>,
        says: Option<CMap>,
        maps: &mut Maps,
        steps: &mut Steps,
        mut room: Room,
    ) -> Option<Self> {
        let (numbers, name) = match dict.get::<Object<'_>>("Encoding") {
            Some(Object::Name(name)) => (maps.named(name.as_ref()), name.as_ref().to_owned()),
            Some(Object::Stream(map)) => {
                let map = maps.within(&map, steps, &mut room);
                (map.map(Rc::new), Vec::new())
            }
            _ => (None, Vec::new()),
        };
        let numbers = numbers.or_else(|| maps.named(b"Identity-H"))?;
        let mut lengths = Vec::new();
        let mut map = Some(&*numbers);
        while let Some(here) = map.filter(|_| lengths.len() < 8 * LENGTHS) {
            let ranges = here.codespace_ranges().iter().take(LENGTHS);
            lengths.extend(ranges.map(|range| (range.byte_len(), range.low(), range.high())));
            map = here.base();
        }
        let fonts = dict.get::<Array<'_>>("DescendantFonts");
        let font = fonts.and_then(|fonts| fonts.iter::<Dict<'_>>().next());
        let font = font.unwrap_or_default();

        let from = font.get::<Dict<'_>>("CIDSystemInfo").unwrap_or_default();
        let from = ["Registry", "Ordering"].map(|key| {
            let name = from.get::<hayro_syntax::object::String<'_>>(key);
            name.map(|name| name.as_bytes().to_vec())
                .unwrap_or_default()
        });
        let family = CidFamily::from_registry_ordering(&from[0], &from[1]);
        let letters = family.ucs2_cmap();
        let letters = letters.and_then(|name| maps.named(name.to_bytes()));

        let mut own = HashMap::new();
        if says.is_none() && letters.is_none() {
            let descriptor = font.get::<Dict<'_>>("FontDescriptor");
            let program = program(descriptor.as_ref(), steps);
            own = program
                .map(|(_, font)| texts_by_glyph(&font, steps))
                .unwrap_or_default();
            if !room.more(own.len() * LETTER) {
                return None;
            }
            if let Some(glyphs) = font.get::<Stream<'_>>("CIDToGIDMap") {
                let glyphs = glyphs.decoded_data().unwrap_or_default();
                let glyphs = glyphs.chunks_exact(2).take(1 << 16).enumerate();
                let texts = glyphs.filter_map(|(number, glyph)| {
                    let glyph = u32::from(glyph[0]) << 8 | u32::from(glyph[1]);
                    Some((u32::try_from(number).ok()?, own.get(&glyph)?.clone()))
                });
                own = texts.collect();
                if !room.more(own.len() * LETTER) {
                    return None;
                }
            }
        }
        let widths = widths_in(&font, steps);
        if !room.more(widths.len() * RANGE) {
            return None;
        }
        let others = font.get::<f32>("DW").unwrap_or(1000.0);
        let written = numbers.metadata().writing_mode;
        Some(Self {
            is_vertical: matches!(written, Some(WritingMode::Vertical)) || name.ends_with(b"-V"),
            height: 1.0,
            says,
            kind: Kind::Codes(Box::new(Wide {
                are_letters: name.starts_with(b"Uni")
                    && [&b"UCS2"[..], b"UTF16"]
                        .iter()
                        .any(|kind| name.windows(kind.len()).any(|at| at == *kind)),
                widths,
                numbers,
                lengths,
                letters,
                own,
                others: f64::from(others) / 1000.0,
            })),
            _room: room,
        })
    }

    /// The first code in a text that isn't empty.
    pub(crate) fn glyph(&self, text: &[u8]) -> Glyph {
        let says = |code: u32| {
            let says = self.says.as_ref();
            let text = says.and_then(|says| says.lookup_bf_string(code));
            let text = text.map(text_in);
            let length = text.as_ref().map_or(0, String::len);
            (text.and_then(known), length)
        };
        let first = text.first().copied().unwrap_or_default();
        match &self.kind {
            Kind::Bytes { texts, widths } => {
                let at = usize::from(first);
                let (text, length) = says(first.into());
                Glyph {
                    text: text.or_else(|| texts[at].clone()),
                    width: widths[at],
                    bytes: 1,
                    is_space: first == b' ',
                    length,
                }
            }
            Kind::Codes(font) => {
                let (code, bytes) = font.code(text);
                let number = font.numbers.lookup_cid_code(code, bytes);
                let number = number.unwrap_or(0);
                let (text, length) = says(code);
                Glyph {
                    text: text.or_else(|| font.text(code, bytes, number)),
                    width: font.width(number),
                    bytes: bytes.into(),
                    is_space: bytes == 1 && first == b' ',
                    length: length.max(font.lengths.len()),
                }
            }
        }
    }
}

impl Wide {
    /// The first code, and how many bytes it has.
    fn code(&self, text: &[u8]) -> (u32, u8) {
        let mut code = 0;
        for (byte, bytes) in text.iter().zip(1..=4) {
            code = code << 8 | u32::from(*byte);
            let is_in = |(long, low, high): &(u8, u32, u32)| {
                let each = |code: u32| code.to_be_bytes();
                let mut each = each(code).into_iter().zip(each(*low)).zip(each(*high));
                *long == bytes && each.all(|((byte, low), high)| low <= byte && byte <= high)
            };
            if self.lengths.iter().any(is_in) {
                return (code, bytes);
            }
        }
        let shortest = self.lengths.iter().map(|(long, ..)| *long).min();
        let bytes = shortest.unwrap_or(2).clamp(1, 4);
        let (mut code, mut length) = (0, 0);
        for byte in text.iter().take(bytes.into()) {
            (code, length) = (code << 8 | u32::from(*byte), length + 1);
        }
        (code, length)
    }

    fn text(&self, code: u32, bytes: u8, number: u32) -> Option<String> {
        if self.are_letters && bytes == 4 {
            // One letter in two halves.
            let halves = [code >> 16, code & 0xffff].map(|half| half as u16);
            return String::from_utf16(&halves).ok();
        }
        if self.are_letters {
            return char::from_u32(code).map(String::from);
        }
        let letters = self.letters.as_ref();
        let text = letters.and_then(|letters| letters.lookup_bf_string(number));
        text.map(text_in)
            .and_then(known)
            .or_else(|| self.own.get(&number).cloned())
    }

    fn width(&self, number: u32) -> f64 {
        let after = self.widths.partition_point(|(from, ..)| *from <= number);
        let at = after.checked_sub(1).map(|at| self.widths[at]);
        at.filter(|(_, to, _)| number <= *to)
            .map_or(self.others, |(.., width)| width)
    }
}

/// `[1 [500 600] 7 9 250]`: one and two have their own, seven to nine share one.
fn widths_in(font: &Dict<'_>, steps: &mut Steps) -> Vec<(u32, u32, f64)> {
    let mut widths = Vec::new();
    let (mut from, mut to) = (None, None);
    let given = font.get::<Array<'_>>("W");
    for item in given
        .iter()
        .flat_map(|given| given.iter::<Object<'_>>())
        .take(WIDTHS)
    {
        steps.take(1);
        match (item, from, to) {
            (Object::Array(each), Some(first), None) => {
                let left = WIDTHS.saturating_sub(widths.len());
                for (number, width) in (first..).zip(each.iter::<Number>().take(left)) {
                    steps.take(1);
                    widths.push((number, number, width.as_f64() / 1000.0));
                }
                from = None;
            }
            (Object::Number(width), Some(first), Some(last)) => {
                widths.push((first, last, width.as_f64() / 1000.0));
                (from, to) = (None, None);
            }
            (Object::Number(number), Some(_), None) => to = Some(number.as_f64() as u32),
            (Object::Number(number), None, _) => {
                from = Some(number.as_f64().min(65_535.0) as u32);
            }
            _ => {}
        }
    }
    widths.sort_by_key(|(from, ..)| *from);
    widths
}

/// How big one is in a font that's drawn as pictures, across and up.
fn drawn_in(dict: &Dict<'_>) -> (f64, f64) {
    let numbers = |key: &str| -> Vec<f64> {
        let numbers = dict.get::<Array<'_>>(key);
        let numbers = numbers.iter().flat_map(|all| all.iter::<Number>());
        numbers.take(6).map(|number| number.as_f64()).collect()
    };
    let (matrix, around) = (numbers("FontMatrix"), numbers("FontBBox"));
    let [a, b, _, d, ..] = matrix[..] else {
        return (0.001, 1.0);
    };
    let height = match around[..] {
        [_, bottom, _, top] => ((top - bottom) * d).abs(),
        _ => 1.0,
    };
    let is_likely = (0.01..100.0).contains(&height);
    (a.hypot(b), if is_likely { height } else { 1.0 })
}

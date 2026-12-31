// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Goes through the pages, the forms they draw and the notes on them, and
//! follows each letter to where it ends up.

use std::collections::HashMap;
use std::rc::Rc;

use hayro_syntax::object::{Array, Dict, Name, Number, Object, ObjectIdentifier, Stream};
use hayro_syntax::page::Page;
use hayro_syntax::{Pdf, budget};

use crate::font::{Font, Maps};
use crate::layout::{Drawn, Layout};
use crate::lexer::{Lexer, Token};
use crate::{Steps, Text};

/// Forms in forms.
const DEPTH: u8 = 12;
/// States put aside with `q`, and operands of one operator.
const STATES: usize = 512;
const OPERANDS: usize = 100_000;
const NOTES: usize = 5_000;
/// Bytes of what a note, a field or marked contents say. No text that's kept is
/// as long as this.
const SAID: usize = 1 << 20;
/// How many fields around one can say what it is.
const FIELDS: usize = 8;

/// Where something is drawn: how it's turned and stretched, and moved.
#[derive(Debug, Clone, Copy)]
struct Matrix([f64; 6]);

impl Matrix {
    const NONE: Self = Self([1.0, 0.0, 0.0, 1.0, 0.0, 0.0]);

    fn moved(x: f64, y: f64) -> Self {
        Self([1.0, 0.0, 0.0, 1.0, x, y])
    }

    /// This one first, and then the other.
    fn then(self, other: Self) -> Self {
        let ([a, b, c, d, e, f], o) = (self.0, other.0);
        Self([
            a * o[0] + b * o[2],
            a * o[1] + b * o[3],
            c * o[0] + d * o[2],
            c * o[1] + d * o[3],
            e * o[0] + f * o[2] + o[4],
            e * o[1] + f * o[3] + o[5],
        ])
    }
}

#[derive(Clone)]
struct State {
    /// From the space things are drawn in to the page's.
    page: Matrix,
    font: Option<Rc<Font>>,
    size: f64,
    /// Added after each letter, and after each space.
    apart: f64,
    words_apart: f64,
    stretched: f64,
    line: f64,
    raised: f64,
}

/// Where the names in some contents lead.
#[derive(Clone, Copy)]
struct Names<'n, 'p> {
    /// Of marked contents.
    marks: Option<&'n Dict<'p>>,
    fonts: Option<&'n Dict<'p>>,
    objects: Option<&'n Dict<'p>>,
}

struct Collector {
    steps: Steps,
    layout: Layout,
    maps: Maps,
    fonts: HashMap<ObjectIdentifier, Option<Rc<Font>>>,
    /// The contents of forms, because a page's head is on every page. None for
    /// one that draws no text, like most logos, and for a picture.
    forms: HashMap<ObjectIdentifier, Option<Rc<[u8]>>>,
    /// Whether the form that's drawn uses what's around it. On another page,
    /// that's something else.
    is_borrowing: bool,
    /// Something was left out.
    is_cut: bool,
    /// There was text without a font.
    has_gaps: bool,
}

pub(crate) fn text_of(pdf: &Pdf, longest: usize) -> Text {
    let mut collector = Collector {
        steps: Steps(Steps::ALL),
        layout: Layout::new(longest),
        maps: Maps::default(),
        fonts: HashMap::new(),
        forms: HashMap::new(),
        is_borrowing: false,
        is_cut: false,
        has_gaps: false,
    };
    // Fields can be drawn with the fonts of the form they're in.
    let root = pdf.xref().get::<Dict<'_>>(pdf.xref().root_id());
    let form = root.and_then(|root| root.get::<Dict<'_>>("AcroForm"));
    let shared_by_fields = form.and_then(|form| form.get::<Dict<'_>>("DR"));
    let fonts = shared_by_fields.and_then(|shared| shared.get::<Dict<'_>>("Font"));
    // Many pages can have the same lists, and those can be long.
    let mut shared: Option<(_, &[u8], _)> = None;
    for page in pdf.pages().iter() {
        if !collector.goes_on(20) {
            break;
        }
        let of = page.raw().get_ref("Resources");
        let known = shared.as_ref();
        if of.is_none() || known.is_none_or(|(known, ..)| *known != of) {
            // None of its own, and it's what the pages around it have.
            let has = page.resources();
            if known.is_none_or(|(_, known, _)| !std::ptr::eq(*known, has.data())) {
                shared = Some((of, has.data(), lists_in(&has)));
            }
        }
        if let Some((.., lists)) = &shared {
            collector.page(page, lists, fonts.as_ref());
            collector.layout.new_part();
        }
    }
    let has_all = collector.goes_on(0) && !collector.is_cut && !collector.maps.are_too_many();
    Text {
        is_cut: !has_all || budget::is_spent(),
        has_gaps: collector.has_gaps || budget::has_missed(),
        text: collector.layout.into_text(),
    }
}

impl Collector {
    fn goes_on(&mut self, steps: u64) -> bool {
        self.steps.take(steps) && !self.layout.is_full && !budget::is_spent()
    }

    fn page(
        &mut self,
        page: &Page<'_>,
        [marks, fonts, objects]: &Lists<'_>,
        of_fields: Option<&Dict<'_>>,
    ) {
        if let Some(contents) = page.page_stream() {
            self.steps.take(contents.len() as u64 / 16);
            let names = Names {
                marks: marks.as_ref(),
                fonts: fonts.as_ref(),
                objects: objects.as_ref(),
            };
            self.draw(contents, names, Matrix::NONE, 0);
        }
        self.layout.new_line();
        let notes = page.raw().get::<Array<'_>>("Annots");
        let notes = notes.iter().flat_map(|all| all.filter_iter::<Dict<'_>>());
        for (count, note) in notes.enumerate() {
            if count == NOTES {
                self.is_cut = true;
                return;
            }
            if !self.goes_on(50) {
                return;
            }
            const HIDDEN: i32 = 2;
            let flags = note.get::<i32>("F").unwrap_or(0);
            let kind = note.get::<Name<'_>>("Subtype");
            let is = |name: &[u8]| kind.as_ref().is_some_and(|kind| kind.as_ref() == name);
            if flags & HIDDEN != 0 || is(b"Popup") {
                continue;
            }
            let (before, had_gaps) = (self.layout.drawn, self.has_gaps);
            let looks = note.get::<Dict<'_>>("AP").and_then(|looks| looks.get("N"));
            // These are only a small picture, and some have a letter in it.
            let looks = looks.filter(|_| !(is(b"Text") || is(b"FileAttachment")));
            let look = match looks {
                Some(Object::Stream(look)) => Some(look),
                // One for each state it can be in, like a box that's ticked.
                Some(Object::Dict(looks)) => note
                    .get::<Name<'_>>("AS")
                    .and_then(|state| looks.get::<Stream<'_>>(state.as_ref())),
                _ => None,
            };
            if let Some(look) = look {
                let names = Names {
                    marks: None,
                    fonts: of_fields,
                    objects: None,
                };
                self.form(&look, names, Matrix::NONE, 1);
                self.layout.new_line();
            }
            // Many are only a mark that opens what it says, and a form can
            // leave it to the reader to draw what was filled in.
            if self.layout.drawn == before {
                let says = match is(b"Widget") {
                    true => filled_in(&note),
                    false => note.get("Contents"),
                };
                if let Some(says) = says {
                    let says = self.said(says.as_bytes());
                    self.layout.write(&says);
                    self.has_gaps = had_gaps;
                }
            }
        }
    }

    /// A string that isn't for a font.
    fn said(&mut self, text: &[u8]) -> String {
        self.is_cut |= text.len() > SAID;
        let text = &text[..text.len().min(SAID)];
        self.steps.take(text.len() as u64);
        text_from(text)
    }

    /// A form or a picture.
    fn object(
        &mut self,
        objects: &Dict<'_>,
        name: &[u8],
        names: Names<'_, '_>,
        page: Matrix,
        depth: u8,
    ) {
        let id = objects.get_ref(name).map(ObjectIdentifier::from);
        if id.is_some_and(|id| matches!(self.forms.get(&id), Some(None))) {
            return;
        }
        let Some(object) = objects.get::<Stream<'_>>(name) else {
            // Nobody knows whether it had text.
            if objects.contains_key(name) {
                budget::miss();
            }
            return;
        };
        let kind = object.dict().get::<Name<'_>>("Subtype");
        if kind.is_some_and(|kind| kind.as_ref() == b"Form") {
            self.form(&object, names, page, depth);
        } else if let Some(id) = id {
            self.forms.insert(id, None);
        }
    }

    /// Contents that can be drawn at more than one place.
    fn form(&mut self, form: &Stream<'_>, around: Names<'_, '_>, page: Matrix, depth: u8) {
        self.is_cut |= depth > DEPTH;
        if depth > DEPTH || !self.goes_on(100) {
            return;
        }
        let id = form.dict().obj_id();
        let contents = match id.and_then(|id| self.forms.get(&id)) {
            Some(None) => return,
            Some(Some(known)) => known.clone(),
            None => match form.decoded_data() {
                Ok(contents) => Rc::from(contents),
                Err(_) => {
                    budget::miss();
                    return;
                }
            },
        };
        let before = self.layout.drawn;
        self.steps.take(contents.len() as u64 / 16);
        let mut matrix = Matrix::NONE;
        let given = form.dict().get::<Array<'_>>("Matrix");
        let given = given.iter().flat_map(|given| given.iter::<Number>());
        for (number, given) in matrix.0.iter_mut().zip(given) {
            *number = given.as_f64();
        }
        let own = form.dict().get::<Dict<'_>>("Resources");
        let [marks, fonts, objects] = own.as_ref().map(lists_in).unwrap_or_default();
        let names = Names {
            marks: marks.as_ref(),
            fonts: fonts.as_ref().or(around.fonts),
            objects: objects.as_ref().or(around.objects),
        };
        let was_borrowing = std::mem::take(&mut self.is_borrowing);
        self.draw(&contents, names, matrix.then(page), depth);
        let asks_for = |operator: &[u8]| contents.windows(2).any(|at| at == operator);
        let (has_fonts, has_objects) = (fonts.is_some(), objects.is_some());
        let is_borrowing = !has_fonts && asks_for(b"Tf")
            || !has_objects && asks_for(b"Do")
            || self.is_borrowing && !(has_fonts && has_objects);
        if let Some(id) = id {
            let is_sure = !is_borrowing && !self.is_cut && self.goes_on(0);
            let has_none = is_sure && self.layout.drawn == before;
            self.forms.insert(id, (!has_none).then_some(contents));
        }
        self.is_borrowing = is_borrowing || was_borrowing;
    }

    fn font(
        &mut self,
        name: &[u8],
        names: Names<'_, '_>,
        unnumbered: &mut HashMap<Vec<u8>, Option<Rc<Font>>>,
    ) -> Option<Rc<Font>> {
        let id = names.fonts?.get_ref(name).map(ObjectIdentifier::from);
        let known = match id {
            Some(id) => self.fonts.get(&id),
            None => unnumbered.get(name),
        };
        if let Some(known) = known {
            return known.clone();
        }
        let font = names.fonts?.get::<Dict<'_>>(name);
        if font.is_none() && id.is_none() {
            // A name that isn't in the list. There's no end to those.
            return None;
        }
        self.steps.take(100);
        let font = font.and_then(|font| Font::open(&font, &mut self.maps, &mut self.steps));
        let font = font.map(Rc::new);
        match id {
            Some(id) => self.fonts.insert(id, font.clone()),
            None => unnumbered.insert(name.to_owned(), font.clone()),
        };
        font
    }

    fn draw(&mut self, contents: &[u8], names: Names<'_, '_>, page: Matrix, depth: u8) {
        let mut lexer = Lexer::new(contents);
        let mut state = State {
            page,
            font: None,
            size: 1.0,
            apart: 0.0,
            words_apart: 0.0,
            stretched: 1.0,
            line: 0.0,
            raised: 0.0,
        };
        let (mut states, mut too_many) = (Vec::new(), 0_u64);
        // Where the next letter goes, and where the line began.
        let (mut at, mut line) = (Matrix::NONE, Matrix::NONE);
        let mut unnumbered = HashMap::new();
        let mut operands = Vec::new();
        // How deep in marked contents this is, and where some began that say
        // themselves what their text is. The first letter in there takes it.
        let (mut marks, mut told) = (0_u64, None::<(u64, String)>);
        while let Some(token) = lexer.next() {
            if !self.goes_on(1) {
                return;
            }
            let Token::Operator(operator) = token else {
                match operands.len() < OPERANDS {
                    true => operands.push(token),
                    false => {
                        lexer.drop(token);
                        self.is_cut = true;
                    }
                }
                continue;
            };
            let numbers = last_numbers(&operands);
            let [.., x, y] = numbers;
            let name = operands.iter().rev().find_map(|operand| match operand {
                Token::Name(name) => Some(lexer.text(*name)),
                _ => None,
            });
            match lexer.text(operator) {
                b"q" if states.len() < STATES => states.push(state.clone()),
                b"q" => too_many += 1,
                b"Q" if too_many > 0 => too_many -= 1,
                b"Q" => state = states.pop().unwrap_or(state),
                b"cm" => state.page = Matrix(numbers).then(state.page),
                b"BT" => (at, line) = (Matrix::NONE, Matrix::NONE),
                b"Tf" => {
                    state.size = y;
                    state.font = name.and_then(|name| self.font(name, names, &mut unnumbered));
                }
                b"Tc" => state.apart = y,
                b"Tw" => state.words_apart = y,
                b"Tz" => state.stretched = y / 100.0,
                b"TL" => state.line = y,
                b"Ts" => state.raised = y,
                b"Tm" => (at, line) = (Matrix(numbers), Matrix(numbers)),
                operator @ (b"Td" | b"TD") => {
                    if operator == b"TD" {
                        state.line = -y;
                    }
                    line = Matrix::moved(x, y).then(line);
                    at = line;
                }
                b"T*" => {
                    line = Matrix::moved(0.0, -state.line).then(line);
                    at = line;
                }
                operator @ (b"Tj" | b"TJ" | b"'" | b"\"") => {
                    if matches!(operator, b"'" | b"\"") {
                        line = Matrix::moved(0.0, -state.line).then(line);
                        at = line;
                    }
                    let Some(font) = state.font.clone() else {
                        // Many a field that's empty draws nothing like this.
                        let is_text = |operand: &Token| match operand {
                            Token::Text(text) => lexer.text(*text).iter().any(|code| *code != b' '),
                            _ => false,
                        };
                        self.has_gaps |= operands.iter().any(is_text);
                        operands.clear();
                        lexer.forget();
                        continue;
                    };
                    for operand in &operands {
                        match operand {
                            Token::Number(back) if operator == b"TJ" => {
                                let on = -back / 1000.0 * state.size;
                                let on = match font.is_vertical {
                                    true => Matrix::moved(0.0, on),
                                    false => Matrix::moved(on * state.stretched, 0.0),
                                };
                                at = on.then(at);
                            }
                            Token::Text(text) => {
                                let text = lexer.text(*text);
                                let told = told.as_mut().map(|(_, told)| told);
                                if !self.letters(&font, text, &state, &mut at, told) {
                                    return;
                                }
                            }
                            _ => {}
                        }
                    }
                }
                b"Do" => {
                    self.steps.take(10);
                    if let (Some(name), Some(objects)) = (name, names.objects) {
                        self.object(objects, name, names, state.page, depth + 1);
                    }
                }
                operator @ (b"BMC" | b"BDC") => {
                    marks += 1;
                    if operator == b"BDC" && told.is_none() {
                        let text = text_told(&lexer, &operands, names);
                        if let Some(text) = text {
                            told = Some((marks, self.said(&text)));
                        }
                    }
                }
                b"EMC" => {
                    if let Some((_, text)) = told.take_if(|(from, _)| *from == marks) {
                        self.tell(&text, &state, at);
                    }
                    marks = marks.saturating_sub(1);
                }
                b"ID" => lexer.skip_picture(),
                _ => {}
            }
            operands.clear();
            lexer.forget();
        }
        if let Some((_, text)) = told {
            self.tell(&text, &state, at);
        }
    }

    /// Text that contents say they are, when no letter took it.
    fn tell(&mut self, text: &str, state: &State, at: Matrix) {
        if text.is_empty() {
            return;
        }
        let [.., d, x, y] = at.then(state.page).0;
        self.layout.draw(&Drawn {
            text,
            at: (x, y),
            along: (1.0, 0.0),
            height: (state.size * d).abs(),
            width: 0.0,
        });
    }

    /// False when that's all for this file. The letters are only shapes when
    /// something else was told instead.
    fn letters(
        &mut self,
        font: &Font,
        mut text: &[u8],
        state: &State,
        at: &mut Matrix,
        mut told: Option<&mut String>,
    ) -> bool {
        while !text.is_empty() {
            let glyph = font.glyph(text);
            text = &text[glyph.bytes.clamp(1, text.len())..];
            let is = glyph.text.unwrap_or_default();
            if !self.goes_on(3 + glyph.length.max(is.len()) as u64 / 4) {
                return false;
            }
            let [a, b, c, d, x, y] = at.then(state.page).0;
            let along = match font.is_vertical {
                true => (-c * state.size, -d * state.size),
                false => (
                    a * state.size * state.stretched,
                    b * state.size * state.stretched,
                ),
            };
            let one = along.0.hypot(along.1);
            let along = match one > 0.0 {
                true => (along.0 / one, along.1 / one),
                false => (1.0, 0.0),
            };
            let is = told.as_deref_mut().map_or(is, std::mem::take);
            // Letters that are set apart are still one word.
            let set_apart = match font.is_vertical {
                true => c.hypot(d),
                false => a.hypot(b) * state.stretched.abs(),
            };
            let set_apart = state.apart.max(0.0) * set_apart;
            let drawn = Drawn {
                text: &is,
                at: (x + state.raised * c, y + state.raised * d),
                along,
                height: (c.hypot(d) * state.size * font.height).abs(),
                width: if font.is_vertical {
                    one
                } else {
                    glyph.width * one
                } + set_apart,
            };
            match told.is_some() && is.is_empty() {
                true => self.layout.pass(&drawn),
                false => self.layout.draw(&drawn),
            }
            let words_apart = if glyph.is_space {
                state.words_apart
            } else {
                0.0
            };
            let apart = state.apart + words_apart;
            let on = match font.is_vertical {
                true => Matrix::moved(0.0, -state.size - apart),
                false => {
                    let on = glyph.width * state.size + apart;
                    Matrix::moved(on * state.stretched, 0.0)
                }
            };
            *at = on.then(*at);
        }
        true
    }
}

/// Marked contents, fonts and objects, by name.
type Lists<'p> = [Option<Dict<'p>>; 3];

fn lists_in<'p>(has: &Dict<'p>) -> Lists<'p> {
    ["Properties", "Font", "XObject"].map(|key| has.get(key))
}

/// The value of a field in a form. It can be with one of the fields that this
/// one is a part of, and so can the mark that it's a password.
fn filled_in<'p>(field: &Dict<'p>) -> Option<hayro_syntax::object::String<'p>> {
    const PASSWORD: i32 = 1 << 13;
    let (mut flags, mut value) = (None, None);
    let mut here = Some(field.clone());
    for _ in 0..FIELDS {
        let Some(field) = here else {
            break;
        };
        flags = flags.or_else(|| field.get::<i32>("Ff"));
        value = value.or_else(|| field.get("V"));
        if value.is_none() && field.contains_key("T") {
            // It has a name of its own, so it's empty. The one around it can
            // have thousands, and would be read for each of them.
            return None;
        }
        here = field.get::<Dict<'_>>("Parent");
    }
    // With still more of them around it, nobody knows.
    let is_secret = flags.map_or(here.is_some(), |flags| flags & PASSWORD != 0);
    value.filter(|_| !is_secret)
}

/// The letters of a string that says what they are, or has the usual ones for
/// everything that isn't on a page.
fn text_from(text: &[u8]) -> String {
    const FROM_24: [char; 8] = ['˘', 'ˇ', 'ˆ', '˙', '˝', '˛', '˚', '˜'];
    const FROM_128: [char; 33] = [
        '•', '†', '‡', '…', '—', '–', 'ƒ', '⁄', '‹', '›', '−', '‰', '„', '“', '”', '‘', '’', '‚',
        '™', 'ﬁ', 'ﬂ', 'Ł', 'Œ', 'Š', 'Ÿ', 'Ž', 'ı', 'ł', 'œ', 'š', 'ž', ' ', '€',
    ];
    let letter = |code: u8| match code {
        24..=31 => FROM_24[usize::from(code) - 24],
        128..=160 => FROM_128[usize::from(code) - 128],
        code => char::from(code),
    };
    match text {
        [0xfe, 0xff, rest @ ..] => {
            let units = rest.chunks_exact(2);
            let units = units.map(|unit| u16::from(unit[0]) << 8 | u16::from(unit[1]));
            let letters = char::decode_utf16(units);
            letters.map(|letter| letter.unwrap_or(' ')).collect()
        }
        [0xef, 0xbb, 0xbf, rest @ ..] => String::from_utf8_lossy(rest).into_owned(),
        rest => rest.iter().copied().map(letter).collect(),
    }
}

/// The numbers right before an operator, up to six. The last is the last.
fn last_numbers(operands: &[Token]) -> [f64; 6] {
    let mut numbers = [0.0; 6];
    for (number, operand) in numbers.iter_mut().rev().zip(operands.iter().rev()) {
        let Token::Number(operand) = operand else {
            break;
        };
        *number = *operand;
    }
    numbers
}

/// The `ActualText` of marked contents: right there, or under a name.
fn text_told(lexer: &Lexer<'_>, operands: &[Token], names: Names<'_, '_>) -> Option<Vec<u8>> {
    let is_key = |operand: &Token| matches!(operand, Token::Name(name) if lexer.text(*name) == b"ActualText");
    if let Some(key) = operands.iter().position(is_key) {
        return match operands.get(key + 1) {
            Some(Token::Text(text)) => Some(start_of(lexer.text(*text))),
            _ => None,
        };
    }
    let [_, Token::Name(name)] = operands else {
        return None;
    };
    let properties = names.marks?.get::<Dict<'_>>(lexer.text(*name))?;
    let text = properties.get::<hayro_syntax::object::String<'_>>("ActualText")?;
    Some(start_of(text.as_bytes()))
}

/// As much as is read of it, and one more if there is.
fn start_of(text: &[u8]) -> Vec<u8> {
    text[..text.len().min(SAID + 1)].to_owned()
}

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What the names and codes of glyphs stand for. The names are Adobe's own
//! list, as it was published.

use std::collections::HashMap;
use std::sync::OnceLock;

use encoding_rs::{Encoding, MACINTOSH, WINDOWS_1252};

const NAMES: &str = include_str!("glyphlist.txt");

/// What a glyph with this name is. Nothing when the name says nothing.
pub(crate) fn text_of(name: &str) -> Option<String> {
    static KNOWN: OnceLock<HashMap<&str, &str>> = OnceLock::new();
    let known = KNOWN.get_or_init(|| {
        let lines = NAMES.lines().filter(|line| !line.starts_with('#'));
        lines.filter_map(|line| line.split_once(';')).collect()
    });
    // `a.alt` is another shape of `a`, and `f_i` is both of them in one.
    let name = name.split('.').next().filter(|name| name.len() < 64)?;
    let mut text = String::new();
    for part in name.split('_') {
        let codes = if let Some(codes) = known.get(part) {
            codes.split(' ').map(str::to_owned).collect()
        } else if let Some(codes) = part.strip_prefix("uni").filter(|codes| codes.len() >= 4) {
            let codes = codes.as_bytes().chunks_exact(4).map(<[u8]>::escape_ascii);
            codes.map(|code| code.to_string()).collect::<Vec<_>>()
        } else {
            let code = part.strip_prefix('u')?;
            vec![(4..=6).contains(&code.len()).then(|| code.to_owned())?]
        };
        for code in codes {
            text.push(char::from_u32(u32::from_str_radix(&code, 16).ok()?)?);
        }
    }
    Some(text)
}

/// Which letter each code is, in the encodings that have a name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Codes {
    Windows,
    Mac,
    Standard,
    /// The two fonts of signs that every reader has. One has Greek letters.
    Symbol,
    Signs,
}

impl Codes {
    pub(crate) fn letter(self, code: u8) -> Option<char> {
        let one = |encoding: &'static Encoding| {
            let code = [code];
            let (text, _) = encoding.decode_without_bom_handling(&code);
            text.chars().next()
        };
        let letter = match (self, code) {
            (Self::Signs, _) => None,
            (Self::Symbol, b'A'..=b'Z') => nth(GREEK.0, code - b'A'),
            (Self::Symbol, b'a'..=b'z') => nth(GREEK.1, code - b'a'),
            (Self::Symbol, 0xb7) => Some('•'),
            (Self::Symbol, 0x80..) => None,
            (Self::Windows, _) => one(WINDOWS_1252),
            (Self::Mac, _) => one(MACINTOSH),
            (Self::Standard, b'\'') => Some('’'),
            (Self::Standard, b'`') => Some('‘'),
            (Self::Standard, 0xa1..) => nth(STANDARD, code - 0xa1).filter(|letter| *letter != ' '),
            (_, 0x80..) => None,
            _ => Some(char::from(code)),
        };
        letter.filter(|letter| !letter.is_control())
    }
}

fn nth(letters: &str, n: u8) -> Option<char> {
    letters.chars().nth(n.into())
}

/// From 0xa1 on.
const STANDARD: &str = "¡¢£⁄¥ƒ§¤'“«‹›ﬁﬂ –†‡· ¶•‚„”»…‰ ¿ `´ˆ˜¯˘˙¨ ˚¸ ˝˛ˇ—                Æ ª    ŁØŒº     æ   ı  łøœß    ";

const GREEK: (&str, &str) = ("ΑΒΧΔΕΦΓΗΙϑΚΛΜΝΟΠΘΡΣΤΥςΩΞΨΖ", "αβχδεφγηιϕκλμνοπθρστυϖωξψζ");

/// How wide the letters from the space to the tilde are in Helvetica, in
/// thousandths. Files leave that out for the fonts every reader has.
const WIDTHS: [u16; 95] = [
    278, 278, 355, 556, 556, 889, 667, 222, 333, 333, 389, 584, 278, 333, 278, 278, 556, 556, 556,
    556, 556, 556, 556, 556, 556, 556, 278, 278, 584, 584, 584, 556, 1015, 667, 667, 722, 722, 667,
    611, 778, 722, 278, 500, 667, 556, 833, 722, 778, 667, 778, 722, 667, 611, 722, 667, 944, 667,
    667, 611, 278, 278, 278, 469, 556, 222, 556, 556, 500, 556, 556, 278, 556, 556, 222, 222, 500,
    222, 833, 556, 556, 556, 556, 333, 500, 278, 556, 500, 722, 500, 500, 500, 334, 260, 334, 584,
];

pub(crate) fn width_of(letter: Option<char>) -> u16 {
    let at = letter.and_then(|letter| u32::from(letter).checked_sub(32));
    let width = at.and_then(|at| WIDTHS.get(usize::try_from(at).ok()?));
    width.copied().unwrap_or(556)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_names_stand_for() {
        for (name, text) in [
            ("a", "a"),
            ("Aacute", "Á"),
            ("a.alt", "a"),
            ("f_f_i", "ffi"),
            ("uni0416", "Ж"),
            ("uni04160417", "ЖЗ"),
            ("u1F600", "😀"),
            ("dalethatafpatah", "ד\u{5b2}"),
            ("Zcaron.sc_x", "Ž"),
        ] {
            assert_eq!(text_of(name).as_deref(), Some(text), "{name}");
        }
        for name in [
            "", ".notdef", "g12", "uniD800", "u12", "uni12é4", "a_", "union1",
        ] {
            assert_eq!(text_of(name), None, "{name}");
        }
    }

    #[test]
    fn what_codes_stand_for() {
        use Codes::{Mac, Signs, Standard, Symbol, Windows};
        for (codes, code, letter) in [
            (Windows, b'A', Some('A')),
            (Windows, 0x80, Some('€')),
            (Windows, 0x81, None),
            (Windows, 0xfc, Some('ü')),
            (Windows, 7, None),
            (Mac, 0x9f, Some('ü')),
            (Standard, b'\'', Some('’')),
            (Standard, 0xa1, Some('¡')),
            (Standard, 0xae, Some('ﬁ')),
            (Standard, 0xd0, Some('—')),
            (Standard, 0xd1, None),
            (Standard, 0xfb, Some('ß')),
            (Standard, 0xff, None),
            (Symbol, b'W', Some('Ω')),
            (Symbol, b'z', Some('ζ')),
            (Symbol, b'7', Some('7')),
            (Symbol, 0xe5, None),
            (Signs, b'l', None),
        ] {
            assert_eq!(codes.letter(code), letter, "{codes:?} {code}");
        }
        assert_eq!((width_of(Some('i')), width_of(Some('~'))), (222, 584));
        assert_eq!((width_of(Some('é')), width_of(None)), (556, 556));
    }
}

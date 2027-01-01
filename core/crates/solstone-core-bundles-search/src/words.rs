// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What counts as a word. It's the same for what's in a search file and for
//! what's typed, so SQLite only ever compares.

use std::ops::Range;

use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

/// Characters of a word that count. Nobody types more of a longer one.
const LONGEST: usize = 64;
/// How much of what's typed counts.
const TYPED: usize = 1000;
/// Characters of a line around what was found.
const BEFORE: usize = 60;
const AFTER: usize = 140;

/// A word, and where it is in its text.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Word {
    pub(crate) key: String,
    pub(crate) at: Range<usize>,
    /// It's one character of a script that has no spaces between its words.
    alone: bool,
}

impl Word {
    /// Whether it can be the beginning of a longer one. One or two letters
    /// begin far too many, and one Korean syllable doesn't.
    fn can_start(&self) -> bool {
        let is_syllable = |c| matches!(c, '가'..='힣');
        !self.alone && (self.key.chars().nth(2).is_some() || self.key.starts_with(is_syllable))
    }
}

pub(crate) struct Words<'a> {
    text: &'a str,
    at: usize,
}

impl<'a> Words<'a> {
    pub(crate) fn of(text: &'a str) -> Self {
        Self { text, at: 0 }
    }
}

impl Iterator for Words<'_> {
    type Item = Word;

    fn next(&mut self) -> Option<Word> {
        loop {
            let rest = &self.text[self.at..];
            let start = self.at + rest.find(char::is_alphanumeric)?;
            let mut rest = self.text[start..].chars();
            let alone = has_no_spaces(rest.next()?);
            let rest = rest.as_str();
            let goes_on =
                |c: char| belongs(c) || !alone && c.is_alphanumeric() && !has_no_spaces(c);
            let length = rest.find(|c| !goes_on(c)).unwrap_or(rest.len());
            self.at = self.text.len() - rest.len() + length;
            let at = start..self.at;
            let key = key(&self.text[at.clone()]);
            if !key.is_empty() {
                return Some(Word { key, at, alone });
            }
        }
    }
}

/// The words of a text with a space between them, as a search file has them.
pub(crate) fn keys(text: &str) -> String {
    let mut keys = String::with_capacity(text.len() + text.len() / 8);
    for word in Words::of(text) {
        if !keys.is_empty() {
            keys.push(' ');
        }
        keys.push_str(&word.key);
    }
    keys
}

/// Whether a name has all that's typed, in any order. What a search finds by a
/// name this does too, and also what's only a part of a word.
pub fn is_in_name(typed: &str, name: &str) -> bool {
    let name = keys(name);
    let mut parts = typed.split_whitespace().peekable();
    let has_any = parts.peek().is_none() || typed.contains(char::is_alphanumeric);
    has_any && parts.all(|part| name.contains(&keys(part)))
}

/// It never ends a word, and is no word by itself.
fn belongs(c: char) -> bool {
    // Joiners, a soft hyphen, and the marks of narrow Japanese letters.
    is_combining_mark(c)
        || matches!(
            c,
            '\u{ad}' | '\u{200c}' | '\u{200d}' | '\u{2060}' | '\u{ff9e}' | '\u{ff9f}'
        )
}

fn has_no_spaces(c: char) -> bool {
    matches!(c,
        // Thai and Lao, Burmese, Khmer.
        '\u{e00}'..='\u{eff}' | '\u{1000}'..='\u{109f}' | '\u{a9e0}'..='\u{a9ff}'
        | '\u{aa60}'..='\u{aa7f}' | '\u{1780}'..='\u{17ff}'
        // Japanese and Chinese.
        | '\u{3005}'..='\u{3007}' | '\u{3040}'..='\u{30ff}' | '\u{31f0}'..='\u{31ff}'
        | '\u{3400}'..='\u{4dbf}' | '\u{4e00}'..='\u{9fff}' | '\u{f900}'..='\u{faff}'
        | '\u{ff66}'..='\u{ff9f}' | '\u{1b000}'..='\u{1b16f}' | '\u{20000}'..='\u{3ffff}')
}

/// What's compared: in one form, in lowercase, and without accents.
fn key(word: &str) -> String {
    if word.is_ascii() {
        return word[..word.len().min(LONGEST)].to_ascii_lowercase();
    }
    let (mut key, mut base) = (String::new(), ' ');
    for c in word.chars().take(4 * LONGEST).nfkd() {
        if is_combining_mark(c) {
            if is_accent(base, c) {
                continue;
            }
        } else if c.is_alphanumeric() {
            base = c;
        } else {
            continue;
        }
        for c in c.to_lowercase() {
            match c {
                'ß' => key.push_str("ss"),
                'æ' => key.push_str("ae"),
                'œ' => key.push_str("oe"),
                'ø' => key.push('o'),
                'đ' | 'ð' => key.push('d'),
                'ł' => key.push('l'),
                'ı' => key.push('i'),
                'ς' => key.push('σ'),
                // It only makes a word wider.
                '\u{640}' => {}
                c => key.push(c),
            }
        }
    }
    key.nfc().take(LONGEST).collect()
}

/// Whether people leave this mark out when they type. In many scripts a mark
/// is a vowel, and those stay.
fn is_accent(base: char, mark: char) -> bool {
    match mark {
        // Says how a character is drawn.
        '\u{fe00}'..='\u{fe0f}' | '\u{e0100}'..='\u{e01ef}' => true,
        // Hebrew and Arabic are mostly written without theirs.
        '\u{591}'..='\u{5c7}'
        | '\u{610}'..='\u{61a}'
        | '\u{64b}'..='\u{65f}'
        | '\u{670}'
        | '\u{6d6}'..='\u{6ed}' => true,
        '\u{308}' if matches!(base, 'е' | 'Е') => true,
        '\u{300}'..='\u{36f}'
        | '\u{1ab0}'..='\u{1aff}'
        | '\u{1dc0}'..='\u{1dff}'
        | '\u{20d0}'..='\u{20ff}' => {
            // Latin and Greek.
            base.is_ascii()
                || matches!(base, '\u{aa}'..='\u{2af}' | '\u{370}'..='\u{3ff}' | '\u{1e00}'..='\u{1fff}')
        }
        _ => false,
    }
}

/// What's looked for. Every part between two spaces has to be there, with its
/// own words in a row.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Wanted {
    parts: Vec<Vec<String>>,
    /// The last word may only be the start of one.
    starts: bool,
}

impl Wanted {
    /// None when there's no word in it.
    pub(crate) fn new(typed: &str) -> Option<Self> {
        let typed = match typed.char_indices().nth(TYPED) {
            Some((end, _)) => &typed[..end],
            None => typed,
        };
        let ends_in_a_word = |c: char| c.is_alphanumeric() || is_combining_mark(c);
        let unfinished = typed.chars().next_back().is_some_and(ends_in_a_word);
        let (mut parts, mut starts) = (Vec::new(), false);
        for part in typed.split_whitespace() {
            let words: Vec<_> = Words::of(part).collect();
            if let Some(last) = words.last() {
                starts = unfinished && last.can_start();
                parts.push(words.into_iter().map(|word| word.key).collect());
            }
        }
        (!parts.is_empty()).then_some(Self { parts, starts })
    }

    /// For SQLite. A key has no signs, so it can't be anything but a word.
    pub(crate) fn expression(&self) -> String {
        let part = |words: &Vec<String>| format!("\"{}\"", words.join(" "));
        let all: Vec<_> = self.parts.iter().map(part).collect();
        let end = if self.starts { " *" } else { "" };
        format!("{}{end}", all.join(" AND "))
    }

    /// The first place in this text that has one of the parts.
    fn first(&self, text: &str) -> Option<Range<usize>> {
        let longest = self.parts.iter().map(Vec::len).max()?;
        let mut last: Vec<Word> = Vec::new();
        for word in Words::of(text) {
            if last.len() == longest {
                last.remove(0);
            }
            last.push(word);
            for (n, part) in self.parts.iter().enumerate() {
                let Some(from) = last.len().checked_sub(part.len()) else {
                    continue;
                };
                let starts = self.starts && n + 1 == self.parts.len();
                let is_it = |(m, (word, key)): (usize, (&Word, &String))| {
                    word.key == *key
                        || starts && m + 1 == part.len() && word.key.starts_with(key.as_str())
                };
                if last[from..].iter().zip(part).enumerate().all(is_it) {
                    return Some(last[from].at.start..last.last()?.at.end);
                }
            }
        }
        None
    }

    /// Some of the text around the first place, on one line.
    pub(crate) fn line(&self, text: &str) -> Option<String> {
        let at = self.first(text)?;
        let (before, rest) = text.split_at(at.start);
        let start = before.char_indices().rev().take(BEFORE).last();
        let start = start.map_or(at.start, |(start, _)| start);
        let end = rest
            .char_indices()
            .nth(AFTER)
            .map_or(text.len(), |(end, _)| at.start + end);
        let (mut from, mut to) = (start, end);
        // Not in the middle of a word, when there's a space near.
        if from > 0 {
            from += text[from..at.start].find(char::is_whitespace).unwrap_or(0);
        }
        if to < text.len() && at.end < to {
            to = at.end
                + text[at.end..to]
                    .rfind(char::is_whitespace)
                    .unwrap_or(to - at.end);
        }
        let shown: String = text[from..to]
            .chars()
            .map(|c| if c.is_control() { ' ' } else { c })
            .collect();
        let words: Vec<_> = shown.split_whitespace().collect();
        Some(words.join(" "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whether a search for this finds a text.
    fn finds(typed: &str, text: &str) -> bool {
        Wanted::new(typed).is_some_and(|wanted| {
            let has = |part| {
                let one = Wanted {
                    parts: vec![part],
                    starts: false,
                };
                one.first(text).is_some()
            };
            let (last, others) = wanted.parts.split_last().unwrap();
            let last = Wanted {
                parts: vec![last.clone()],
                starts: wanted.starts,
            };
            others.iter().cloned().all(has) && last.first(text).is_some()
        })
    }

    #[test]
    fn what_a_name_has() {
        for (typed, name, has) in [
            ("cafe", "Photos of the Caf\u{e9}", true),
            ("CAF\u{c9} of", "photos of the cafe", true),
            ("n", "Ann", true),
            ("", "Ann", true),
            (" ", "Ann", true),
            ("!", "Ann", false),
            ("ann !", "Ann", true),
            ("ann bob", "Ann", false),
            ("2019-07", "Lake 2019-07-04", true),
            ("\u{6771}\u{4eac}", "\u{6771}\u{4eac}2019", true),
        ] {
            assert_eq!(is_in_name(typed, name), has, "{typed} in {name}");
            if finds(typed, name) {
                assert!(is_in_name(typed, name), "{typed} in {name}");
            }
        }
    }

    #[test]
    fn what_is_found_by_what() {
        for (typed, text, found) in [
            ("lisbon", "The trip to LISBON, 2019", true),
            ("lis", "The trip to Lisbon", true),
            ("lis ", "The trip to Lisbon", false),
            ("sbon", "The trip to Lisbon", false),
            ("trip lisbon", "To Lisbon: a trip", true),
            ("trip-lisbon", "To Lisbon: a trip", false),
            ("trip-lisbon", "trip/Lisbon", true),
            ("IMG_1234.jpg", "img 1234.JPG", true),
            ("IMG_12", "IMG_1234.jpg", false),
            ("IMG_123", "IMG_1234.jpg", true),
            // One side in one form, the other in the other one.
            ("cafe", "Cafe\u{301}", true),
            ("café", "CAFE", true),
            ("ångström", "A\u{30a}ngstro\u{308}m", true),
            ("strasse", "Straße", true),
            ("lodz", "Łódź", true),
            ("istanbul", "İstanbul", true),
            ("ΟΔΟΣ", "οδός", true),
            ("елка", "Ёлка", true),
            ("мои", "мой", false),
            ("ｓａｋｕｒａ", "sakura", true),
            ("ofﬁce", "office", true),
            // Vowels aren't accents.
            ("हिन्दी", "यह हिन्दी है", true),
            ("हन्द", "यह हिन्दी है", false),
            ("서울", "\u{1109}\u{1165}\u{110b}\u{116e}\u{11af}에서", true),
            ("東京", "昨日東京へ行った", true),
            ("京東", "昨日東京へ行った", false),
            ("ガス", "ｶﾞｽ", true),
            ("ตลาด", "ไปตลาดน้ำ", true),
            // Rice and white.
            ("ข้าว", "กินข้าวกัน", true),
            ("ขาว", "กินข้าวกัน", false),
            ("ข้าว", "เสื้อสีขาว", false),
            // Signs are only signs.
            ("don't", "I DON’T know", true),
            ("don't", "dont", false),
            ("NOT", "it's not", true),
            ("NOT", "it's", false),
            ("C++", "a C program", true),
            ("C++", "a cat", false),
            // Up to two letters are a word, not the beginning of one.
            ("ca", "a cart", false),
            ("ca", "a CA.", true),
            ("car", "a cart", true),
            ("éta", "un étage", true),
            ("서", "서울에서", true),
            ("\"a* OR b", "a or b", true),
            ("++", "++", false),
            ("", "a", false),
        ] {
            assert_eq!(finds(typed, text), found, "{typed} in {text}");
        }
    }

    #[test]
    fn as_sqlite_gets_it() {
        let said = |typed| Wanted::new(typed).unwrap().expression();
        assert_eq!(said("don't NEAR(abc"), r#""don t" AND "near abc" *"#);
        assert_eq!(said("near ab"), r#""near" AND "ab""#);
        assert_eq!(said("a\" OR name:b "), r#""a" AND "or" AND "name b""#);
        assert_eq!(said("東京"), r#""東 京""#);
        assert_eq!(said("ข้าว trip"), "\"ข\u{e49} า ว\" AND \"trip\" *");
        assert_eq!(keys("Ａ trip—to 東京!\u{0}x"), "a trip to 東 京 x");
        assert_eq!(keys(&"x".repeat(1 << 20)), "x".repeat(LONGEST));
        assert_eq!(keys(&"é".repeat(1 << 20)), "e".repeat(LONGEST));
        assert!(said(&"a b ".repeat(10_000)).len() < 10_000);
    }

    #[test]
    fn a_line_around_it() {
        let line = |typed, text: &str| Wanted::new(typed).unwrap().line(text);
        assert_eq!(
            line("b", "a\n\tb\u{0}\u{1b}[1m c"),
            Some("a b [1m c".to_owned())
        );
        assert_eq!(line("d", "a"), None);
        let long = format!(
            "{} needle {}",
            "one two ".repeat(1000),
            "drei vier ".repeat(1000)
        );
        let found = line("needle", &long).unwrap();
        assert!(found.contains(" needle "), "{found}");
        assert!(
            found.starts_with("one ") || found.starts_with("two "),
            "{found}"
        );
        assert!(
            found.ends_with(" drei") || found.ends_with(" vier"),
            "{found}"
        );
        assert!(found.chars().count() <= BEFORE + AFTER);
        // No space anywhere, and characters of any width.
        let long = "東".repeat(1000) + "京" + &"😀".repeat(1000);
        let found = line("京", &long).unwrap();
        assert_eq!(found.chars().count(), BEFORE + AFTER);
        let long = "x".repeat(100_000);
        assert_eq!(line("xxx", &long).unwrap().chars().count(), AFTER);
    }
}

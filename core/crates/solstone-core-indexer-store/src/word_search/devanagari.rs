// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Whole words in Marathi, Hindi and the other languages written in Devanagari.
//!
//! The base index drops vowel signs, so it reads पुणे (Pune) and पाणी (water)
//! as the same letters. Here a word stays whole, and spellings that readers
//! treat as one word are folded together.

use unicode_normalization::UnicodeNormalization;

const ZERO_WIDTH: [char; 2] = ['\u{200c}', '\u{200d}'];

/// The letters, signs and digits of a word. The danda (`।`) and the
/// abbreviation sign (`॰`) are punctuation.
pub(super) const RANGES: [(char, char); 3] = [
    ('\u{0900}', '\u{0963}'),
    ('\u{0966}', '\u{096f}'),
    ('\u{0971}', '\u{097f}'),
];

pub fn is_devanagari(character: char) -> bool {
    RANGES
        .iter()
        .any(|&(start, end)| (start..=end).contains(&character))
}

/// Whether a run of Devanagari continues. Joiners only shape the letters.
pub(super) fn continues_word(character: char) -> bool {
    is_devanagari(character) || ZERO_WIDTH.contains(&character)
}

fn ascii_digit(character: char) -> Option<char> {
    ('\u{0966}'..='\u{096f}')
        .contains(&character)
        .then(|| char::from(b'0' + (character as u32 - 0x966) as u8))
}

/// The same text with ASCII digits.
pub fn ascii_digits(text: &str) -> String {
    text.chars()
        .map(|character| ascii_digit(character).unwrap_or(character))
        .collect()
}

/// One spelling for a word: no nukta or joiners (फ़ाइल/फाइल, कऱ्हाड/कर्‍हाड),
/// chandrabindu as anusvara (हँग/हंग), short i and u (जमीन/जमिनी), one
/// candra a (ॲप/अॅप), and ASCII digits (१२/12).
pub(super) fn fold(word: &str) -> String {
    let mut folded = String::with_capacity(word.len());
    for character in word.nfd() {
        match character {
            '\u{093c}' | '\u{200c}' | '\u{200d}' => {}
            '\u{0901}' => folded.push('\u{0902}'),
            '\u{0908}' => folded.push('\u{0907}'),
            '\u{090a}' => folded.push('\u{0909}'),
            '\u{0940}' => folded.push('\u{093f}'),
            '\u{0942}' => folded.push('\u{0941}'),
            '\u{0972}' | '\u{090d}' => folded.push_str("\u{0905}\u{0945}"),
            other => folded.push(ascii_digit(other).unwrap_or(other)),
        }
    }
    folded
}

/// A run split where digits meet letters, so १२वी reads as 12 and वी.
pub(super) fn words(run: &str) -> impl Iterator<Item = &str> {
    let mut rest = run;
    std::iter::from_fn(move || {
        let digits = ascii_digit(rest.chars().next()?).is_some();
        let end = rest
            .char_indices()
            .find(|&(_, character)| ascii_digit(character).is_some() != digits)
            .map_or(rest.len(), |(offset, _)| offset);
        let (word, after) = rest.split_at(end);
        rest = after;
        Some(word)
    })
}

/// One way a searched word may appear.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Form {
    pub spelling: String,
    /// Whether an entry's word may go on after the spelling.
    pub beginning: bool,
}

/// The forms of one searched word, or `None` when it isn't one Devanagari word.
/// The first is the word as typed.
///
/// Endings attach to the word (पुणे, पुण्यात; गाडी, गाड्या; लड़का, लड़कों), so a
/// word of two or more syllables also matches at the start of a longer one.
/// A single syllable such as तो starts too many words to do that. A word typed
/// with an ending finds its plain form too (लड़कों, लड़का).
pub fn search_forms(term: &str) -> Option<Vec<Form>> {
    let word = term.trim_matches(|character| !is_devanagari(character));
    if word.is_empty() || !word.chars().all(continues_word) {
        return None;
    }
    let mut pieces = words(word);
    let digits = pieces.next()?.chars().all(|c| ascii_digit(c).is_some());
    if pieces.next().is_some() {
        return None;
    }
    let form = |spelling: String, beginning| Form {
        spelling,
        beginning,
    };
    if digits {
        return Some(vec![form(word.to_owned(), false), form(fold(word), false)]);
    }
    if syllables(word) < 2 {
        let mut forms = vec![form(word.to_owned(), false)];
        if let Some(stem) = word.strip_suffix('ी') {
            forms.extend(["ियाँ", "ियों"].map(|end| form(format!("{stem}{end}"), false)));
        }
        return Some(forms);
    }
    let mut forms = vec![form(word.to_owned(), true)];
    // What replaces each ending: spellings that may go on, then whole words.
    // Marathi's -ा turns to -े before a case ending (शाळा, शाळेत). Those are
    // listed, because an open -े would also find other names (उमा, उमेश).
    let endings: [(&str, &[&str], &[&str]); 11] = [
        ("ियाँ", &[], &["ी", "िया", "ियों"]),
        ("ियां", &[], &["ी", "िया", "ियों"]),
        ("ियों", &[], &["ी", "ियाँ"]),
        ("ों", &[], &["", "ा", "े", "ें"]),
        ("ें", &[], &["", "ों"]),
        ("ओं", &[], &["", "एँ"]),
        ("एँ", &[], &["", "ओं"]),
        ("एं", &[], &["", "ओं"]),
        (
            "ा",
            &[
                "्या",
                "ेत",
                "ेच",
                "ेमध",
                "ेकड",
                "ेजवळ",
                "ेनंतर",
                "ेनुसार",
                "ेबद्दल",
                "ेबाहेर",
                "ेमुळे",
                "ेपर्यंत",
                "ेसमोर",
            ],
            &["े", "ों", "ेला", "ेने", "ेशी", "ेवर", "ेसाठी", "ेपासून", "ेहून"],
        ),
        ("े", &["्या"], &["ा", "ों"]),
        ("ी", &["्या"], &[]),
    ];
    for (ending, longer, whole) in endings {
        if let Some(stem) = word.strip_suffix(ending) {
            forms.extend(longer.iter().map(|end| form(format!("{stem}{end}"), true)));
            forms.extend(whole.iter().map(|end| form(format!("{stem}{end}"), false)));
        }
    }
    Some(forms)
}

fn syllables(word: &str) -> usize {
    let mut joined = false;
    let mut count = 0;
    for character in fold(word).chars() {
        let letter = matches!(character, '\u{0904}'..='\u{0939}' | '\u{0958}'..='\u{0961}' | '\u{0972}'..='\u{097f}');
        count += usize::from(letter && !joined);
        joined = character == '\u{094d}';
    }
    count
}

/// Where a searched word shows in `text`, as whole words.
pub fn word_spans(text: &str, forms: &[Form]) -> Vec<(usize, usize)> {
    let forms: Vec<(String, bool)> = forms
        .iter()
        .map(|form| (fold(&form.spelling), form.beginning))
        .collect();
    let mut spans = Vec::new();
    let mut cursor = 0;
    while let Some(offset) = text[cursor..].find(is_devanagari) {
        let start = cursor + offset;
        let end = text[start..]
            .find(|character| !continues_word(character))
            .map_or(text.len(), |offset| start + offset);
        let mut at = start;
        for word in words(&text[start..end]) {
            let folded = fold(word);
            if forms.iter().any(|(spelling, beginning)| {
                folded == *spelling || *beginning && folded.starts_with(spelling)
            }) {
                spans.push((at, at + word.len()));
            }
            at += word.len();
        }
        cursor = end;
    }
    spans
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_word_has_one_spelling_and_different_words_stay_apart() {
        for (left, right) in [
            ("फ़ाइल", "फाइल"),
            ("कऱ्हाड", "कर्\u{200d}हाड"),
            ("हँग", "हंग"),
            ("ॲप", "अॅप"),
            ("क़लम", "\u{0958}लम"),
            ("१२", "12"),
        ] {
            assert_eq!(fold(left), fold(right), "{left} {right}");
        }
        for (left, right) in [("पुणे", "पाणी"), ("बाळ", "बाल"), ("काम", "कमी"), ("तो", "ती")]
        {
            assert_ne!(fold(left), fold(right), "{left} {right}");
        }
        assert_eq!(words("१२वी").collect::<Vec<_>>(), ["१२", "वी"]);
    }

    #[test]
    fn a_word_is_found_with_its_endings_and_a_single_syllable_only_as_itself() {
        let shown = |text: &str, term: &str| -> Vec<String> {
            word_spans(text, &search_forms(term).unwrap())
                .into_iter()
                .map(|(start, end)| text[start..end].to_owned())
                .collect()
        };
        assert_eq!(shown("पुणे, पुण्यात। पाणी", "पुणे"), ["पुणे", "पुण्यात"]);
        assert_eq!(shown("गाडी गाड्या गादी", "(गाडी)"), ["गाडी", "गाड्या"]);
        assert_eq!(shown("लड़का लड़के लड़कों लड़की", "लड़का"), ["लड़का", "लड़के", "लड़कों"]);
        let boys = "लड़का लड़के लड़कों लड़की";
        assert_eq!(shown(boys, "लड़कों"), ["लड़का", "लड़के", "लड़कों"]);
        assert_eq!(shown(boys, "लड़के"), ["लड़का", "लड़के", "लड़कों"]);
        assert_eq!(shown("किताब कितना", "किताबें"), ["किताब"]);
        assert_eq!(shown("नदी नद", "नदियाँ"), ["नदी"]);
        let every = |words: &str| {
            for term in words.split(' ') {
                assert_eq!(
                    shown(words, term),
                    words.split(' ').collect::<Vec<_>>(),
                    "{term}"
                );
            }
        };
        every("लड़की लड़कियाँ लड़कियों");
        every("गाड़ी गाड़ियां गाड़ियों");
        every("किताब किताबें किताबों");
        every("चिड़िया चिड़ियाँ चिड़ियों");
        every("भाषा भाषाएँ भाषाओं");
        every("स्त्री स्त्रियाँ स्त्रियों");
        assert_eq!(
            shown("शाळेत शाळेतील शाळेचा शाळेला शाळांमध्ये शाल", "शाळा").len(),
            5
        );
        let school = "शाळेजवळ शाळेनंतर शाळेबाहेर शाळेमुळे शाळेपर्यंत शाळेमधील शाळेकडून शाळेसमोर शाळेनुसार शाळेबद्दल";
        assert_eq!(shown(school, "शाळा").len(), 10);
        assert!(shown("उमेश रमेश राजेश", "उमा").is_empty());
        assert!(shown("उमेश रमेश राजेश", "राजा").is_empty());
        assert_eq!(shown("तो तोंड ती", "तो"), ["तो"]);
        assert_eq!(shown("१२वी, 12", "१२"), ["१२"]);
        assert_eq!(search_forms("12"), None);
        assert_eq!(search_forms("meeting"), None);
        assert_eq!(search_forms("राम-सीता"), None);
    }
}

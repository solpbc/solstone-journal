// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Scripts whose words are kept whole because the base index drops their vowel
//! signs. Each script says how its words are spelled and which endings they take.

use super::{devanagari, telugu};

/// Joiners only shape the letters around them.
pub(super) const ZERO_WIDTH: [char; 2] = ['\u{200c}', '\u{200d}'];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum WholeWords {
    Devanagari,
    Telugu,
}

impl WholeWords {
    fn of(character: char) -> Option<Self> {
        if devanagari::is_devanagari(character) {
            Some(Self::Devanagari)
        } else if telugu::is_telugu(character) {
            Some(Self::Telugu)
        } else {
            None
        }
    }

    pub(super) fn continues(self, character: char) -> bool {
        Self::of(character) == Some(self) || ZERO_WIDTH.contains(&character)
    }

    /// The words in a run of this script, each with its one spelling.
    pub(super) fn words(self, run: &str) -> Vec<(&str, String)> {
        match self {
            Self::Devanagari => devanagari::words(run)
                .map(|word| (word, devanagari::fold(word)))
                .collect(),
            Self::Telugu => vec![(run, telugu::fold(run))],
        }
    }
}

/// Whether search keeps this letter's words whole, vowel signs included.
pub fn is_whole_word_letter(character: char) -> bool {
    WholeWords::of(character).is_some()
}

/// One way a searched word may appear.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Form {
    pub spelling: String,
    /// Whether an entry's word may go on after the spelling.
    pub beginning: bool,
}

/// The forms of one searched word, or `None` when it isn't one word of these
/// scripts. The first is the word as typed. Only punctuation around it is
/// dropped: Zoomలో is one word, not a search for its ending.
pub fn search_forms(term: &str) -> Option<Vec<Form>> {
    let word = term.trim_matches(|character: char| {
        !character.is_alphanumeric() && !is_whole_word_letter(character)
    });
    let script = WholeWords::of(word.chars().next()?)?;
    if !word.chars().all(|character| script.continues(character)) {
        return None;
    }
    match script {
        WholeWords::Devanagari => devanagari::search_forms(word),
        WholeWords::Telugu => Some(telugu::search_forms(word)),
    }
}

/// Where a searched word shows in `text`, as whole words.
pub fn word_spans(text: &str, forms: &[Form]) -> Vec<(usize, usize)> {
    let Some(script) = forms
        .first()
        .and_then(|form| WholeWords::of(form.spelling.chars().next()?))
    else {
        return Vec::new();
    };
    let forms: Vec<(String, bool)> = forms
        .iter()
        .flat_map(|form| {
            let words = script.words(&form.spelling);
            words.into_iter().map(|(_, word)| (word, form.beginning))
        })
        .collect();
    let mut spans = Vec::new();
    let mut cursor = 0;
    while let Some(offset) =
        text[cursor..].find(|character| WholeWords::of(character) == Some(script))
    {
        let start = cursor + offset;
        let end = text[start..]
            .find(|character| !script.continues(character))
            .map_or(text.len(), |offset| start + offset);
        let mut at = start;
        for (word, folded) in script.words(&text[start..end]) {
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

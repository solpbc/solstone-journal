// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Where searched words show in a text.
//!
//! The index and this read the same [`Term`], and this reads a text into words
//! the way the index does, so what is marked is what was matched.

use std::ops::Range;

use solstone_core_indexer_store::word_search::{
    folded_words, is_whole_word_letter, uses_word_search,
};
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

use crate::atomize::{Term, name_terms, wanted_terms};

/// The words a search or a name is made of.
#[derive(Clone, Debug, Default)]
pub struct SearchedWords(Vec<Searched>);

#[derive(Clone, Debug)]
struct Searched {
    ways: Vec<Way>,
    /// The word with the marks it was typed with. The index drops most of them,
    /// so Hạ also finds Hà, but where the text has both, this one is meant.
    exact: Option<String>,
    /// How much of a match the word itself is, when the rest is grammar.
    stem: Option<usize>,
}

/// One way a word can be written, folded as a text is.
#[derive(Clone, Debug)]
enum Way {
    /// These words in a row. The last may go on if `beginning`.
    Words { words: Vec<String>, beginning: bool },
    /// Text in a script written without spaces, wherever it is.
    Anywhere(String),
    /// What was typed, with punctuation the index doesn't read (C++, <img).
    Literal(String),
}

impl SearchedWords {
    /// The words of a search, once its dates are read out of it. A word after
    /// `NOT` isn't one of them.
    #[must_use]
    pub fn of(query: &str) -> Self {
        Self::from_terms(&wanted_terms(query))
    }

    /// The words of a name, taken as it is typed.
    #[must_use]
    pub fn of_name(name: &str) -> Self {
        Self::from_terms(&name_terms(name))
    }

    fn from_terms(terms: &[Term]) -> Self {
        Self(terms.iter().map(Searched::of).collect())
    }

    /// Where the words show in `text`, in order. Two can overlap.
    #[must_use]
    pub fn spans(&self, text: &str) -> Vec<(usize, usize)> {
        let folded = Folded::of(text);
        let mut spans: Vec<_> = self
            .0
            .iter()
            .flat_map(|word| word.spans(text, &folded))
            // One Latin letter alone would mark more than it explains.
            .filter(|(start, end)| end - start > 1)
            .collect();
        spans.sort_unstable();
        spans
    }

    /// Whether every word shows in `text`. Without a word, none does.
    #[must_use]
    pub fn all_show_in(&self, text: &str) -> bool {
        let folded = Folded::of(text);
        !self.0.is_empty()
            && self
                .0
                .iter()
                .all(|word| !word.spans(text, &folded).is_empty())
    }
}

impl Searched {
    fn of(term: &Term) -> Self {
        let mut ways: Vec<Way> = term
            .spellings
            .iter()
            .filter_map(|spelling| Way::of(&spelling.text, spelling.beginning))
            .collect();
        let typed = Folded::of(&term.typed).text;
        let as_typed = matches!(&term.spellings[..], [spelling] if !spelling.beginning);
        let edge = |character: Option<char>| character.is_some_and(|c| !in_word(c));
        if as_typed && (edge(typed.chars().next()) || edge(typed.chars().next_back())) {
            ways.push(Way::Literal(typed.clone()));
        }
        Self {
            ways,
            exact: Some(lowercase(&term.typed)).filter(|exact| as_typed && *exact != typed),
            stem: term.stem.as_ref().map(String::len),
        }
    }

    fn spans(&self, text: &str, folded: &Folded) -> Vec<(usize, usize)> {
        let mut spans = Vec::new();
        for way in &self.ways {
            match way {
                Way::Words { words, beginning } => {
                    for run in folded.words.windows(words.len()) {
                        let (last, others) = run.split_last().expect("a way has words");
                        let (ending, before) = words.split_last().expect("a way has words");
                        let found = &folded.text[last.at.clone()];
                        if !(found == ending || *beginning && found.starts_with(ending.as_str()))
                            || !others
                                .iter()
                                .zip(before)
                                .all(|(word, wanted)| folded.text[word.at.clone()] == *wanted)
                        {
                            continue;
                        }
                        // A whole word is marked whole, and any other only as
                        // far as it was typed.
                        let end = if last.whole {
                            last.at.end
                        } else {
                            last.at.start + self.stem.unwrap_or(ending.len())
                        };
                        spans.push(folded.original(run[0].at.start..end));
                    }
                }
                Way::Anywhere(wanted) => spans.extend(
                    folded
                        .text
                        .match_indices(wanted.as_str())
                        .map(|(at, found)| folded.original(at..at + found.len())),
                ),
                Way::Literal(wanted) => spans.extend(
                    folded
                        .text
                        .match_indices(wanted.as_str())
                        .map(|(at, found)| at..at + found.len())
                        .filter(|at| folded.stands_alone(at))
                        .map(|at| folded.original(at)),
                ),
            }
        }
        if let Some(exact) = &self.exact {
            let same: Vec<_> = spans
                .iter()
                .copied()
                .filter(|&(start, end)| lowercase(&text[start..end]) == *exact)
                .collect();
            if !same.is_empty() {
                return same;
            }
        }
        spans
    }
}

impl Way {
    fn of(spelling: &str, beginning: bool) -> Option<Self> {
        let folded = Folded::of(spelling);
        if spelling.chars().any(is_unspaced) {
            return Some(Self::Anywhere(folded.text.trim().to_owned()));
        }
        let words: Vec<String> = folded
            .words
            .iter()
            .map(|word| folded.text[word.at.clone()].to_owned())
            .collect();
        (!words.is_empty()).then_some(Self::Words { words, beginning })
    }
}

/// A text as the index reads it, and where each part of it came from.
struct Folded {
    text: String,
    /// For each byte of `text`, where its letter starts in the original. One
    /// more marks the end.
    from: Vec<usize>,
    words: Vec<Word>,
}

struct Word {
    at: Range<usize>,
    /// Whether the index keeps this script's words whole.
    whole: bool,
}

impl Folded {
    fn of(original: &str) -> Self {
        let mut folded = Self {
            text: String::with_capacity(original.len()),
            from: Vec::with_capacity(original.len() + 1),
            words: Vec::new(),
        };
        let mut whole_words = folded_words(original).into_iter().peekable();
        let mut word_start = None;
        let mut cursor = 0;
        while let Some(letter) = original[cursor..].chars().next() {
            if let Some((start, end, word)) = whole_words.next_if(|word| word.0 == cursor) {
                folded.end_word(&mut word_start);
                let at = folded.text.len();
                if word.is_empty() {
                    cursor = end;
                    continue;
                }
                folded.push(&word, start);
                folded.words.push(Word {
                    at: at..folded.text.len(),
                    whole: true,
                });
                cursor = end;
                continue;
            }
            let after = cursor + letter.len_utf8();
            let end = original[after..]
                .find(|c| !is_combining_mark(c) || is_whole_word_letter(c))
                .map_or(original.len(), |offset| after + offset);
            if in_word(letter) && !is_unspaced(letter) {
                word_start.get_or_insert(folded.text.len());
            } else {
                folded.end_word(&mut word_start);
            }
            if letter.is_ascii() && end == after {
                folded.text.push(letter.to_ascii_lowercase());
                folded.from.push(cursor);
            } else {
                folded.push(&fold_letter(&original[cursor..end]), cursor);
            }
            cursor = end;
        }
        folded.end_word(&mut word_start);
        folded.from.push(original.len());
        folded
    }

    fn push(&mut self, text: &str, from: usize) {
        self.text.push_str(text);
        self.from.resize(self.text.len(), from);
    }

    fn end_word(&mut self, start: &mut Option<usize>) {
        if let Some(start) = start.take() {
            self.words.push(Word {
                at: start..self.text.len(),
                whole: false,
            });
        }
    }

    /// The part of the original that this part of the folded text came from,
    /// never splitting a letter.
    fn original(&self, at: Range<usize>) -> (usize, usize) {
        let start = self.from[at.start];
        let mut end = at.end;
        while end > 0 && end < self.text.len() && self.from[end] == self.from[end - 1] {
            end += 1;
        }
        (start, self.from[end])
    }

    /// Whether neither end of this is inside a longer word.
    fn stands_alone(&self, at: &Range<usize>) -> bool {
        let joined = |inner: Option<char>, outer: Option<char>| {
            inner.is_some_and(in_word) && outer.is_some_and(in_word)
        };
        let found = &self.text[at.clone()];
        !joined(
            found.chars().next(),
            self.text[..at.start].chars().next_back(),
        ) && !joined(
            found.chars().next_back(),
            self.text[at.end..].chars().next(),
        )
    }
}

/// Whether part of a word here is often another word, so a name is found only by
/// its whole words. A Telugu ending or second name joins on with no break (రవి,
/// రవికిరణ్).
#[must_use]
pub fn whole_words_only(name: &str) -> bool {
    name.chars().any(|letter| {
        ('\u{0c00}'..='\u{0c7f}').contains(&letter)
            || solstone_core_indexer_store::word_search::is_arabic(letter)
    })
}

fn in_word(character: char) -> bool {
    character.is_alphanumeric() || is_whole_word_letter(character)
}

/// Whether search splits this letter's script into words itself.
fn is_unspaced(letter: char) -> bool {
    !letter.is_ascii()
        && !is_whole_word_letter(letter)
        && uses_word_search(letter.encode_utf8(&mut [0; 4]))
}

fn lowercase(text: &str) -> String {
    text.nfc().flat_map(char::to_lowercase).collect()
}

/// A letter and its marks as the base index keeps them: in lower case, and
/// without the mark when it is the only one on a Latin letter (ü, ạ). It keeps a
/// letter with two (ễ), and one no mark comes off of (đ, ø).
fn fold_letter(letter: &str) -> String {
    let Some(base) = letter.nfd().next().filter(char::is_ascii) else {
        return lowercase(letter);
    };
    let whole = letter.nfc().next().unwrap_or(base);
    let marks = std::iter::once(whole).nfd().count() - 1;
    let kept = if marks > 1 { whole } else { base };
    kept.to_lowercase().collect()
}

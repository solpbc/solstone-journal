// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Writing that puts no spaces between words: Chinese, Japanese, Thai, Lao,
//! Burmese and Khmer. Counting or comparing by spaces reads a whole sentence
//! there as one word, so each letter, with its marks, stands as a word.

use unicode_normalization::char::is_combining_mark;

/// Which way of writing words a character belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScriptClass {
    /// Words have spaces between them, or this isn't a letter.
    Spaced,
    Cjk,
    ThaiLao,
    MyanmarKhmer,
}

/// Classify alphabetic characters belonging to scripts that do not separate words
/// with spaces. Digits in those Unicode blocks stay `Spaced` so localized numbers
/// and clocks are never inflated as unspaced text.
pub fn script_class(c: char) -> ScriptClass {
    if !c.is_alphabetic() {
        return ScriptClass::Spaced;
    }
    match c as u32 {
        0x3005..=0x3007 // 々〆〇
        | 0x3040..=0x30FF
        | 0x31F0..=0x31FF
        | 0x3400..=0x4DBF
        | 0x4E00..=0x9FFF
        | 0xF900..=0xFAFF
        | 0x20000..=0x2EBEF => ScriptClass::Cjk,
        0x0E00..=0x0EFF => ScriptClass::ThaiLao, // Thai + Lao
        0x1000..=0x109F | 0x1780..=0x17FF | 0xA9E0..=0xA9FF | 0xAA60..=0xAA7F => {
            ScriptClass::MyanmarKhmer
        }
        _ => ScriptClass::Spaced,
    }
}

/// Whether `c` is a mark written on the letter before it.
pub fn is_mark(c: char) -> bool {
    is_combining_mark(c)
}

/// Whether `c` is a letter that stands as a word of its own.
pub fn is_unspaced_letter(c: char) -> bool {
    !is_combining_mark(c) && script_class(c) != ScriptClass::Spaced
}

/// One word of a passage, as written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Word<'a> {
    /// The word with its marks and the punctuation around it.
    pub text: &'a str,
    /// Whether a space, or the start of the passage, comes before it.
    pub spaced: bool,
    /// Whether it was written in one run with unspaced letters.
    pub in_unspaced_run: bool,
}

/// The words of `text`. A run between spaces with no unspaced letter is one
/// word, as it is written. In any other run, each unspaced letter is a word and
/// so is each stretch of other letters and digits ("用Slack发" is three).
pub fn words(text: &str) -> Vec<Word<'_>> {
    let mut words = Vec::new();
    for run in text.split_whitespace() {
        if !run.contains(is_unspaced_letter) {
            words.push(Word {
                text: run,
                spaced: true,
                in_unspaced_run: false,
            });
            continue;
        }
        let mut start = 0;
        // What the word being read is made of so far: nothing but punctuation,
        // one unspaced letter, or other letters and digits.
        let mut unspaced = None;
        for (at, c) in run.char_indices() {
            let letter = is_unspaced_letter(c);
            if !letter && (is_combining_mark(c) || !c.is_alphanumeric()) {
                continue;
            }
            if unspaced.is_some_and(|before| before || letter) {
                words.push(Word {
                    text: &run[start..at],
                    spaced: start == 0,
                    in_unspaced_run: true,
                });
                start = at;
            }
            unspaced = Some(letter);
        }
        words.push(Word {
            text: &run[start..],
            spaced: start == 0,
            in_unspaced_run: true,
        });
    }
    words
}

/// Whether splitting a text between these two neighbours cuts a word in two.
pub fn cuts_a_word(before: Option<char>, after: Option<char>) -> bool {
    let (Some(before), Some(after)) = (before, after) else {
        return false;
    };
    let unspaced = |c| script_class(c) != ScriptClass::Spaced;
    is_combining_mark(after)
        || (!unspaced(before)
            && !unspaced(after)
            && before.is_alphanumeric()
            && after.is_alphanumeric())
}

/// Whether `text` has at least three words. In unspaced writing a word is taken
/// as two Chinese or Japanese letters, four Thai or Lao ones, or two and a half
/// Burmese or Khmer ones, not counting marks. A number inside it is taken as
/// one letter, so a bare date (3月15日) isn't three words. A mixed passage adds
/// up its shares.
pub fn has_three_words(text: &str) -> bool {
    word_twentieths(text) >= 3 * 20
}

/// Whether `text` has at most thirty words, counted as in [`has_three_words`].
pub fn has_at_most_thirty_words(text: &str) -> bool {
    word_twentieths(text) <= 30 * 20
}

fn word_twentieths(text: &str) -> usize {
    words(text)
        .iter()
        .map(|word| {
            let letter = word.text.chars().find(|c| is_unspaced_letter(*c));
            if word.in_unspaced_run && !word.text.contains(char::is_alphabetic) {
                return 10;
            }
            match letter.map_or(ScriptClass::Spaced, script_class) {
                ScriptClass::Spaced => 20,
                ScriptClass::Cjk => 10,
                ScriptClass::ThaiLao => 5,
                ScriptClass::MyanmarKhmer => 8,
            }
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::{cuts_a_word, has_at_most_thirty_words, has_three_words, words};

    fn split(text: &str) -> Vec<&str> {
        words(text).iter().map(|word| word.text).collect()
    }

    #[test]
    fn spaced_writing_splits_only_at_spaces() {
        let text = " “We don't,  ship—now” 2026. 오늘 회의 ";
        assert_eq!(split(text), text.split_whitespace().collect::<Vec<_>>());
    }

    #[test]
    fn unspaced_writing_splits_at_each_letter_and_keeps_its_marks() {
        assert_eq!(split("好的,发布。"), ["好", "的,", "发", "布。"]);
        assert_eq!(split("「佐々木」"), ["「佐", "々", "木」"]);
        assert_eq!(split("用Slack v2发"), ["用", "Slack", "v2", "发"]);
        assert_eq!(split("ที่นี่"), ["ที่", "นี่"]);
        assert_eq!(split("ကိုအောင်"), ["ကို", "အော", "င်"]);
        let spaced: Vec<bool> = words("用Slack v2发").iter().map(|w| w.spaced).collect();
        assert_eq!(spaced, [true, false, true, false]);
        for text in ["好的,发布。再见 ok", "ไปที่ร้าน 7-11 กัน"] {
            assert_eq!(split(text).concat(), text.replace(' ', ""));
        }
    }

    #[test]
    fn a_word_is_cut_between_spaced_letters_or_before_a_mark() {
        for (before, after, cut) in [
            ('n', 's', true),
            ('n', '.', false),
            ('本', '吧', false),
            ('用', 'S', false),
            ('ท', '\u{E35}', true),
            ('\u{E48}', 'น', false),
        ] {
            assert_eq!(
                cuts_a_word(Some(before), Some(after)),
                cut,
                "{before}{after}"
            );
        }
        assert!(!cuts_a_word(None, Some('n')) && !cuts_a_word(Some('n'), None));
    }

    #[test]
    fn a_passage_is_as_long_as_its_shares() {
        for (short, enough) in [
            ("one two", "one two three"),
            ("没有问题", "我星期五发布"),
            ("ผมไม่รู้ครับ", "ผมจะส่งงานใหม่"),
            ("ကခဂဃငစဆ", "ကခဂဃငစဆဇ"),
            ("កខគឃងចឆ", "កខគឃងចឆជ"),
            ("用Slack发", "我们用Slack发"),
            ("3月15日", "3月15日发布"),
            ("8点30分", "我8点30分到"),
        ] {
            assert!(!has_three_words(short), "{short}");
            assert!(has_three_words(enough), "{enough}");
        }
        for (letter, most) in [("w ", 30), ("好", 60), ("ก", 120), ("က", 75)] {
            assert!(has_at_most_thirty_words(&letter.repeat(most)));
            assert!(!has_at_most_thirty_words(&letter.repeat(most + 1)));
        }
    }
}

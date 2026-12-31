// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Writing that puts no spaces between words: Chinese, Japanese, Thai, Lao,
//! Burmese and Khmer. Counting or comparing by spaces reads a whole sentence
//! there as one word, so each letter, with its marks, stands as a word.

use unicode_normalization::char::is_combining_mark;

/// A script written without spaces between words, or Hangul, which is counted and
/// split its own way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Script {
    Thai,
    Lao,
    Khmer,
    Myanmar,
    /// The comma and full stop of Burmese, ၊ and ။.
    MyanmarPunctuation,
    Han,
    /// 々, 〆 and 〇, written among Chinese characters.
    HanMark,
    Kana,
    /// Whole syllables, not the letters they are made of.
    Hangul,
}

/// The blocks of each script. Letters, digits and marks are all in them; the
/// katakana ゠ and ・ aren't, because they are punctuation.
pub const SCRIPT_RANGES: [(Script, char, char); 22] = [
    (Script::Thai, '\u{0e00}', '\u{0e7f}'),
    (Script::Lao, '\u{0e80}', '\u{0eff}'),
    (Script::Myanmar, '\u{1000}', '\u{1049}'),
    (Script::MyanmarPunctuation, '\u{104a}', '\u{104b}'),
    (Script::Myanmar, '\u{104c}', '\u{109f}'),
    (Script::Khmer, '\u{1780}', '\u{17ff}'),
    (Script::HanMark, '\u{3005}', '\u{3007}'),
    (Script::Kana, '\u{3041}', '\u{309f}'),
    (Script::Kana, '\u{30a1}', '\u{30fa}'),
    (Script::Kana, '\u{30fc}', '\u{30ff}'),
    (Script::Kana, '\u{31f0}', '\u{31ff}'),
    (Script::Han, '\u{3400}', '\u{4dbf}'),
    (Script::Han, '\u{4e00}', '\u{9fff}'),
    (Script::Myanmar, '\u{a9e0}', '\u{a9ff}'),
    (Script::Myanmar, '\u{aa60}', '\u{aa7f}'),
    (Script::Hangul, '\u{ac00}', '\u{d7a3}'),
    (Script::Han, '\u{f900}', '\u{faff}'),
    // Half-width katakana.
    (Script::Kana, '\u{ff66}', '\u{ff9f}'),
    (Script::Myanmar, '\u{116d0}', '\u{116ff}'),
    (Script::Han, '\u{20000}', '\u{2ee5f}'),
    (Script::Han, '\u{2f800}', '\u{2fa1f}'),
    (Script::Han, '\u{30000}', '\u{3347f}'),
];

/// The script of a character in one of [`SCRIPT_RANGES`].
pub fn script(c: char) -> Option<Script> {
    if c < SCRIPT_RANGES[0].1 {
        return None;
    }
    SCRIPT_RANGES
        .iter()
        .find(|(_, first, last)| (*first..=*last).contains(&c))
        .map(|(script, ..)| *script)
}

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
    match script(c) {
        // Saved facets are known by keys these letters are in, so a character
        // added to Unicode later can't join.
        Some(Script::Han) if c > '\u{2ebef}' => ScriptClass::Spaced,
        Some(Script::Han | Script::HanMark | Script::Kana) => ScriptClass::Cjk,
        Some(Script::Thai | Script::Lao) => ScriptClass::ThaiLao,
        Some(Script::Myanmar | Script::MyanmarPunctuation | Script::Khmer) => {
            ScriptClass::MyanmarKhmer
        }
        Some(Script::Hangul) | None => ScriptClass::Spaced,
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
    use super::{
        SCRIPT_RANGES, Script, ScriptClass, cuts_a_word, has_at_most_thirty_words, has_three_words,
        script, script_class, words,
    };

    fn split(text: &str) -> Vec<&str> {
        words(text).iter().map(|word| word.text).collect()
    }

    #[test]
    fn each_script_starts_and_ends_where_its_letters_do() {
        for (letters, expected) in [
            ("กฮ๏๙", Script::Thai),
            ("ກໝໟ", Script::Lao),
            ("កឳ៛៩", Script::Khmer),
            ("ကဿ၀၉၌႟ꧠꩰ\u{116d0}", Script::Myanmar),
            ("၊။", Script::MyanmarPunctuation),
            (
                "㐀䶿一鿿豈\u{20000}\u{2ebe0}\u{2f800}\u{30000}\u{323b0}\u{33479}",
                Script::Han,
            ),
            ("々〆〇", Script::HanMark),
            ("ぁゟァヺーヿㇰㇿｦﾟ", Script::Kana),
            ("가힣", Script::Hangul),
        ] {
            for letter in letters.chars() {
                assert_eq!(script(letter), Some(expected), "{letter}");
            }
        }
        for other in "aéя9ब్తᄀㄱ゠・。「 \u{2fa20}\u{33480}".chars() {
            assert_eq!(script(other), None, "{other}");
        }
        for pair in SCRIPT_RANGES.windows(2) {
            assert!(pair[0].1 <= pair[0].2 && pair[0].2 < pair[1].1, "{pair:?}");
        }
    }

    #[test]
    fn a_letter_is_counted_by_its_script_and_a_digit_or_mark_is_not() {
        for (letters, class) in [
            ("本々〇かーカｶ", ScriptClass::Cjk),
            ("กລ", ScriptClass::ThaiLao),
            ("ကក", ScriptClass::MyanmarKhmer),
            // Digits, punctuation and Hangul, and a character newer than the
            // facets already saved.
            ("๑၁១၊။・가a\u{30000}", ScriptClass::Spaced),
        ] {
            for letter in letters.chars() {
                assert_eq!(script_class(letter), class, "{letter}");
            }
        }
    }

    #[test]
    fn the_letters_saved_facet_keys_are_split_at_never_change() {
        for letter in (char::MIN..=char::MAX).filter(|c| c.is_alphabetic()) {
            let class = match u32::from(letter) {
                0x3005..=0x3007
                | 0x3040..=0x30FF
                | 0x31F0..=0x31FF
                | 0x3400..=0x4DBF
                | 0x4E00..=0x9FFF
                | 0xF900..=0xFAFF
                | 0x20000..=0x2EBEF => ScriptClass::Cjk,
                // Half-width katakana, made full-width before a key is.
                0xFF66..=0xFF9F => ScriptClass::Cjk,
                0x0E00..=0x0EFF => ScriptClass::ThaiLao,
                0x1000..=0x109F | 0x1780..=0x17FF | 0xA9E0..=0xA9FF | 0xAA60..=0xAA7F => {
                    ScriptClass::MyanmarKhmer
                }
                _ => ScriptClass::Spaced,
            };
            assert_eq!(script_class(letter), class, "{letter:?}");
        }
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

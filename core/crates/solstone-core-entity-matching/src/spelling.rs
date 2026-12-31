// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! How two spellings of a person's name relate.
//!
//! An id is a name read out in plain letters, and different names share a
//! reading: 山本 and 杉本 are both `shan_ben`, Hùng and Hưng both `hung`. A
//! reading can suggest a person. It never says that two names are one.

use std::collections::BTreeSet;

use caseless::default_case_fold_str;
use unicode_normalization::{
    UnicodeNormalization,
    char::{canonical_combining_class, is_combining_mark},
};

use crate::normalize::{
    is_han, is_han_or_kana, is_hangul_syllable, normalize_resolution_query, push_plain_letter,
};
use crate::slug::entity_slug;

/// How two spellings of a person's name relate, nearest first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum SpellingRelation {
    /// The same letters and marks. Case, width, spacing and punctuation don't
    /// count, nor which vowel of a Vietnamese word carries its tone. A space
    /// counts only in an alphabet, where Jo Ann isn't Joann.
    Same,
    /// One may be the other with accents left off or changed, in the other
    /// kana, or written in plain letters. Worth asking about, never acting on.
    Unclear,
    /// Two names.
    Apart,
}

/// One spelling of a person's name, read once to be compared with others.
#[derive(Clone, Debug)]
pub struct NameSpelling {
    letters: String,
    bare: String,
    reading: String,
}

impl NameSpelling {
    pub fn new(name: &str) -> Self {
        let written: String = name.chars().filter(|c| !only_changes_drawing(*c)).collect();
        Self {
            letters: letters(&written),
            bare: bare_words(&written),
            reading: entity_slug(&written),
        }
    }

    pub fn relation(&self, other: &Self) -> SpellingRelation {
        if self.letters.is_empty() || other.letters.is_empty() {
            return SpellingRelation::Apart;
        }
        let read_alike = self.reading == other.reading;
        let same_words = self.bare == other.bare;
        if self.letters == other.letters && (read_alike || same_words) {
            SpellingRelation::Same
        } else if same_words || (read_alike && (self.is_plain() || other.is_plain())) {
            SpellingRelation::Unclear
        } else {
            SpellingRelation::Apart
        }
    }

    /// How this name relates to someone who goes by `names`: as it does to the
    /// nearest of them.
    pub fn nearest<'a>(&self, names: impl IntoIterator<Item = &'a str>) -> SpellingRelation {
        names
            .into_iter()
            .map(|name| self.relation(&Self::new(name)))
            .min()
            .unwrap_or(SpellingRelation::Apart)
    }

    /// Like [`Self::nearest`], for someone whose id is the one this name would
    /// have. A name in plain letters that is none of theirs is still theirs:
    /// the id can be how an older name of theirs was read.
    pub fn to_id_holder<'a>(&self, names: impl IntoIterator<Item = &'a str>) -> SpellingRelation {
        match self.nearest(names) {
            SpellingRelation::Apart if self.is_plain() => SpellingRelation::Same,
            nearest => nearest,
        }
    }

    /// Whether the name is written in plain letters, as an id is. Only such a
    /// name may find a person by their id.
    pub fn is_plain(&self) -> bool {
        !self.letters.is_empty() && self.letters.is_ascii()
    }

    /// The letters and marks alone. Two spellings that are the same have the
    /// same ones.
    pub fn letters(&self) -> &str {
        &self.letters
    }

    pub(crate) fn bare(&self) -> &str {
        &self.bare
    }

    pub(crate) fn reading(&self) -> &str {
        &self.reading
    }
}

/// Characters that pick how a letter is drawn or joined, or only stretch it.
fn only_changes_drawing(c: char) -> bool {
    matches!(
        c,
        '\u{034F}'
            | '\u{0640}'
            | '\u{180B}'..='\u{180D}'
            | '\u{180F}'
            | '\u{200C}'
            | '\u{200D}'
            | '\u{FE00}'..='\u{FE0F}'
            | '\u{E0100}'..='\u{E01EF}'
    )
}

/// The letters of a name with their marks, and nothing between them.
fn letters(written: &str) -> String {
    let compatible: String = written.nfkd().collect();
    let folded = default_case_fold_str(&compatible);
    let mut key = String::with_capacity(folded.len());
    let mut word = Vec::new();
    for c in folded.nfd().map(one_code) {
        if c == '\u{0307}' && word.last() == Some(&'i') {
            // The dot İ keeps when it is folded.
        } else if c.is_alphanumeric() || is_combining_mark(c) {
            word.push(c);
        } else {
            put_tone_on_last_vowel(&mut word);
            key.extend(word.drain(..));
        }
    }
    put_tone_on_last_vowel(&mut word);
    key.extend(word);
    key.nfc().collect()
}

/// One code for a letter that keyboards type with either of two.
fn one_code(c: char) -> char {
    match c {
        // Icelandic eth for the Vietnamese letter that looks like it.
        '\u{00F0}' => '\u{0111}',
        // Turkish ı for i: the capital of either folds to the other.
        '\u{0131}' => 'i',
        // Persian yeh for the Arabic one.
        '\u{06CC}' => '\u{064A}',
        // The cedilla for the Romanian comma below.
        '\u{0327}' => '\u{0326}',
        _ => c,
    }
}

/// Hòa is also written Hoà. Only a word ending in oa, oe or uy has the choice.
fn put_tone_on_last_vowel(word: &mut [char]) {
    if let [.., 'o', tone, 'a' | 'e'] | [.., 'u', tone, 'y'] = &*word
        && matches!(
            *tone,
            '\u{0300}' | '\u{0301}' | '\u{0303}' | '\u{0309}' | '\u{0323}'
        )
    {
        let end = word.len();
        word.swap(end - 2, end - 1);
    }
}

/// The words of a name without the marks people leave off. Korean, Japanese and
/// Chinese names are written with or without a space, so theirs are run together.
fn bare_words(written: &str) -> String {
    let mut bare = String::new();
    for word in plain_name(&normalize_resolution_query(written))
        .split(|c: char| !c.is_alphanumeric() && !is_combining_mark(c))
        .filter(|word| !word.is_empty())
    {
        let run_together = bare.ends_with(needs_no_space) && word.starts_with(needs_no_space);
        if !bare.is_empty() && !run_together {
            bare.push(' ');
        }
        bare.push_str(word);
    }
    bare
}

/// A Han character, kana, or part of a Hangul syllable.
fn needs_no_space(c: char) -> bool {
    is_han_or_kana(c) || matches!(c, '\u{1100}'..='\u{11FF}')
}

/// Plain letters are useful for suggesting a person, never for choosing one.
pub(crate) fn plain_name(normalized: &str) -> String {
    let mut plain = String::with_capacity(normalized.len());
    for c in normalized.nfd().filter(|c| !often_left_off(*c)) {
        let letter = match one_nasal_sign(c) {
            // The two kana write the same syllables.
            'ァ'..='ヶ' => char::from_u32(u32::from(c) - 0x60).unwrap_or(c),
            c => c,
        };
        push_plain_letter(&mut plain, letter);
    }
    plain
}

/// Candrabindu is often typed as anusvara, and tippi as bindi.
fn one_nasal_sign(c: char) -> char {
    match c {
        '\u{0901}' | '\u{0981}' | '\u{0A01}' | '\u{0A81}' | '\u{0B01}' | '\u{0C01}'
        | '\u{0C81}' | '\u{0D01}' | '\u{0D81}' => char::from_u32(u32::from(c) + 1).unwrap_or(c),
        '\u{0A70}' => '\u{0A02}',
        _ => c,
    }
}

/// Accents, vowel points and the like, which people leave off. Vowel signs,
/// viramas, and Thai and Lao tone marks are letters: कमल isn't कमला.
fn often_left_off(c: char) -> bool {
    let vowel_sign_classed_as_an_accent = matches!(
        c,
        '\u{0F82}' | '\u{0F83}'
            | '\u{1037}'
            | '\u{108D}'
            | '\u{1A17}' | '\u{1A18}'
            | '\u{AAB0}'
            | '\u{AAB2}'..='\u{AAB4}'
            | '\u{AAB7}' | '\u{AAB8}'
            | '\u{AABE}'
            | '\u{11100}'..='\u{11102}'
    );
    only_changes_drawing(c)
        || (matches!(canonical_combining_class(c), 1 | 7 | 8 | 10..=36 | 200..)
            && !vowel_sign_classed_as_an_accent)
}

/// Whether two names that read alike are clearly two people's: at some letter
/// they have two Han characters or Hangul syllables, two marks, or two
/// qualities of a Vietnamese vowel. A mark that only one of them has may be left
/// off the other, and an alphabet's letters may be two ways to write one sound.
/// Names whose words or letters don't line up may be one.
pub(crate) fn clearly_another(name: &str, other: &str) -> bool {
    let (words, others) = (marked_letters(name), marked_letters(other));
    words.iter().map(Vec::len).eq(others.iter().map(Vec::len))
        && words.iter().flatten().zip(others.iter().flatten()).any(
            |((letter, marks), (other, others))| {
                if letter != other {
                    return (is_han(*letter) && is_han(*other))
                        || (is_hangul_syllable(*letter) && is_hangul_syllable(*other));
                }
                let quality = |marks: &BTreeSet<char>| {
                    ['\u{0302}', '\u{0306}', '\u{031B}']
                        .iter()
                        .any(|mark| marks.contains(mark))
                };
                (!marks.is_subset(others) && !others.is_subset(marks))
                    || (marks != others
                        && matches!(letter, 'a' | 'e' | 'o' | 'u' | 'y')
                        && quality(marks)
                        && quality(others))
            },
        )
}

/// Whether `name`, which reads like `other`, is only `other` in plain letters or
/// with marks left off, and so says nothing more about who is meant.
pub(crate) fn is_plain_form_of(name: &str, other: &str) -> bool {
    if clearly_another(name, other) {
        return false;
    }
    let (spelling, full) = (NameSpelling::new(name), NameSpelling::new(other));
    if spelling.is_plain() != full.is_plain() {
        return spelling.is_plain();
    }
    let marks = |name: &str| -> Vec<BTreeSet<char>> {
        let letters = marked_letters(name).into_iter().flatten();
        letters.map(|(_, marks)| marks).collect()
    };
    let (left, all) = (marks(name), marks(other));
    spelling.bare == full.bare
        && left != all
        && left.len() == all.len()
        && left.iter().zip(&all).all(|(left, all)| left.is_subset(all))
}

/// Each word's letters with the marks on them. A Hangul syllable is one letter. A
/// virama isn't a mark: it joins its letter to the next, and इक्बाल is इक़बाल.
fn marked_letters(name: &str) -> Vec<Vec<(char, BTreeSet<char>)>> {
    let read = |word: &str| {
        let mut letters: Vec<(char, BTreeSet<char>)> = Vec::new();
        for c in word.nfc().filter(|c| !only_changes_drawing(*c)) {
            if is_hangul_syllable(c) {
                letters.push((c, BTreeSet::new()));
                continue;
            }
            for part in std::iter::once(c).nfd().map(one_variant) {
                if !is_combining_mark(part) {
                    letters.extend(part.is_alphanumeric().then(|| (part, BTreeSet::new())));
                } else if canonical_combining_class(part) != 9
                    && let Some((_, marks)) = letters.last_mut()
                {
                    marks.insert(part);
                }
            }
        }
        letters
    };
    let name = normalize_resolution_query(name);
    name.split_whitespace().map(read).collect()
}

/// One character for two that people write for each other.
fn one_variant(c: char) -> char {
    match one_nasal_sign(one_code(c)) {
        // The caron for the breve.
        '\u{030C}' => '\u{0306}',
        // A madda or a hamza below for the hamza above.
        '\u{0653}' | '\u{0655}' => '\u{0654}',
        '髙' => '高',
        '邊' | '邉' => '辺',
        '齋' => '斎',
        '齊' => '斉',
        '澤' => '沢',
        '櫻' => '桜',
        '廣' => '広',
        '嶋' => '島',
        '眞' => '真',
        '關' => '関',
        '冨' => '富',
        c => c,
    }
}

/// Whether a word of one name is a word of the other with other vowel signs.
/// Then they are two people's names, however close the rest is.
pub fn vowel_signs_differ(name: &str, other: &str) -> bool {
    let (name, other) = (NameSpelling::new(name), NameSpelling::new(other));
    let words = |spelling: &NameSpelling| -> Vec<(String, String)> {
        let unsigned =
            |word: &str| -> String { word.chars().filter(|c| !is_combining_mark(*c)).collect() };
        spelling
            .bare
            .split(' ')
            .map(|word| (word.to_owned(), unsigned(word)))
            .collect()
    };
    let (words, others) = (words(&name), words(&other));
    words
        .iter()
        .filter(|word| !others.contains(word))
        .any(|(_, letters)| {
            others
                .iter()
                .any(|other| other.1 == *letters && !words.contains(other))
        })
}

#[cfg(test)]
mod tests {
    use super::NameSpelling;
    use super::SpellingRelation::{Apart, Same, Unclear};

    #[test]
    fn two_spellings_are_one_name_unclear_or_two_names() {
        for (one, other, expected) in [
            ("山本", "山 本", Same),
            ("Jane Doe", "ＪＡＮＥ　doe.", Same),
            ("ﾀﾅｶ", "タナカ", Same),
            ("Straße", "STRASSE", Same),
            ("Hòa", "Hoà", Same),
            ("Đức", "\u{d0}ức", Same),
            ("عل\u{6cc}", "عل\u{64a}", Same),
            ("\u{218}tefan", "\u{15e}tefan", Same),
            // Turkish capitals fold to the other i.
            ("AYŞE IŞIK", "Ayşe Işık", Same),
            ("Gökhan Yildirim", "Gökhan Yıldırım", Same),
            ("Gökhan YILDIRIM", "Gökhan Yıldırım", Same),
            ("YILDIZ", "Yıldız", Same),
            ("YEŞİM", "Yeşim", Same),
            ("Conan O’Brien", "Conan O'Brien", Same),
            ("김 유나", "김유나", Same),
            ("たなか たろう", "たなかたろう", Same),
            ("José", "Jose", Unclear),
            ("Søren Kjaer", "Søren Kjær", Unclear),
            ("Zoé Leboeuf", "Zoé Lebœuf", Unclear),
            ("Guðrun", "Gudrún", Unclear),
            ("Þórunn", "Thórunn", Unclear),
            ("Hùng", "Hưng", Unclear),
            ("Hùng", "Hưng.", Unclear),
            ("Tomás", "Tómas", Unclear),
            ("ゆき", "ユキ", Unclear),
            ("王伟", "Wang Wei", Unclear),
            ("Иван Петров", "Ivan Petrov", Unclear),
            ("चाँदनी", "चांदनी", Unclear),
            ("कमल", "कमला", Apart),
            ("山本", "杉本", Apart),
            ("王伟", "王薇", Apart),
            ("渡辺", "渡邊", Apart),
            ("Jane Doe", "Jane Roe", Apart),
            ("Jo Ann", "Joann", Apart),
            ("김 유나", "김윤아", Apart),
            ("Kjær", "Kjar", Apart),
            ("Jane", "", Apart),
            ("...", "!!!", Apart),
        ] {
            let (a, b) = (NameSpelling::new(one), NameSpelling::new(other));
            assert_eq!(a.relation(&b), expected, "{one} {other}");
            assert_eq!(b.relation(&a), expected, "{other} {one}");
        }
    }

    #[test]
    fn an_id_is_someones_older_name_only_in_plain_letters() {
        for (name, saved, expected) in [
            ("Jane Smith", &["Jane Doe"][..], Same),
            ("Shan Ben", &["田中"], Same),
            ("Shan Ben", &["山本"], Unclear),
            ("Shan Ben", &["山本", "Shan Ben"], Same),
            ("杉本", &["田中"], Apart),
            ("杉本", &["山本"], Apart),
            ("杉本", &["山本", "杉本"], Same),
            ("Jose", &["José"], Unclear),
            ("José", &["Jose"], Unclear),
        ] {
            let relation = NameSpelling::new(name).to_id_holder(saved.iter().copied());
            assert_eq!(relation, expected, "{name} {saved:?}");
        }
    }
}

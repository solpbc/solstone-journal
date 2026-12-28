// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Whole words in Telugu.
//!
//! The base index drops vowel signs, so it reads పాట (song) and పేట (quarter)
//! as the same letters. A Telugu word also changes its last letters when an
//! ending attaches (పుస్తకం, పుస్తకాన్ని), and names often begin with other names
//! (రవి, రవికిరణ్). So a searched word is followed through the endings listed
//! here, and never as the open start of a longer word.

use unicode_normalization::UnicodeNormalization;

use super::whole_words::{Form, ZERO_WIDTH};

/// The letters and signs of a word. Digits stay in the base index.
pub(super) const RANGE: (char, char) = ('\u{0c00}', '\u{0c63}');

/// Endings that follow a word, and those that follow a plural stem. `*` marks
/// one that may go on: లో, లోని, లోకి.
const CASE: &str = "కి కీ కే కు కూ ని నీ ను నూ నే పై గా గానే చే లా లో* తో తోన* తోపా* నుం* వరక* కోసం* మీద* గార*";
const PLURAL: &str = "ల లు లూ లే లో* లుగా లున్* లను* లనూ లని* లకు* లకూ లకి* లకోసం* లతో* లలో* లపై* ల్లో* ల్ని";

/// Nouns whose stem changes: the plain spellings, then the stems. One ending in
/// a virama or a u takes the plural endings and `*` may go on.
const IRREGULAR: [(&[&str], &[&str]); 10] = [
    (&["ఇల్లు"], &["ఇంటి", "ఇంట్లో*", "ఇళ్", "ఇండ్"]),
    (&["నీరు"], &["నీటి", "నీళ్"]),
    (&["కన్ను"], &["కంటి", "కంట్లో*", "కళ్"]),
    (&["నోరు"], &["నోటి", "నోట్లో*"]),
    (&["చెయ్యి", "చేయి"], &["చెయ్యి", "చేయి", "చేతి", "చేతు", "చేత్తో*"]),
    (&["రాయి"], &["రాతి", "రాళ్"]),
    (&["పన్ను"], &["పళ్"]),
    (&["మనిషి"], &["మనుషు"]),
    (&["పువ్వు"], &["పూ"]),
    (&["పెళ్లి"], &["పెళ్లిళ్"]),
];

pub fn is_telugu(character: char) -> bool {
    (RANGE.0..=RANGE.1).contains(&character)
}

fn is_consonant(character: char) -> bool {
    matches!(character, '\u{0c15}'..='\u{0c39}' | '\u{0c58}'..='\u{0c5a}')
}

fn is_vowel_sign(character: char) -> bool {
    matches!(character, '\u{0c3e}'..='\u{0c4c}')
}

/// One spelling for a word: no joiners (ఫోన్‌లో), and ళ్ల for ళ్ళ.
pub(super) fn fold(word: &str) -> String {
    word.nfc()
        .filter(|character| !ZERO_WIDTH.contains(character))
        .collect::<String>()
        .replace("ళ్ళ", "ళ్ల")
}

fn syllables(word: &str) -> usize {
    let mut joined = false;
    let mut count = 0;
    for character in word.chars() {
        let letter = matches!(character, '\u{0c05}'..='\u{0c39}' | '\u{0c58}'..='\u{0c61}');
        count += usize::from(letter && !joined);
        joined = character == '\u{0c4d}';
    }
    count
}

fn drop_last(word: &str, count: usize) -> &str {
    let mut chars = word.chars();
    for _ in 0..count {
        chars.next_back();
    }
    chars.as_str()
}

fn nth_last(word: &str, index: usize) -> Option<char> {
    word.chars().rev().nth(index)
}

/// టీం, టీమ్ and టీము are one word, and its long vowel keeps the m.
fn before_final_m(word: &str) -> Option<&str> {
    word.strip_suffix('ం')
        .or_else(|| word.strip_suffix("మ్"))
        .filter(|base| base.ends_with(is_vowel_sign))
}

#[derive(Default)]
struct Forms(Vec<Form>);

impl Forms {
    fn add(&mut self, stem: &str, endings: &[&str]) {
        for ending in endings.iter().flat_map(|list| list.split(' ')) {
            let (ending, beginning) = match ending.strip_suffix('*') {
                Some(ending) => (ending, true),
                None => (ending, false),
            };
            let form = Form {
                spelling: format!("{stem}{ending}"),
                beginning,
            };
            if !self.0.contains(&form) {
                self.0.push(form);
            }
        }
    }

    fn holds(&self, word: &str) -> bool {
        self.0
            .iter()
            .any(|form| word == form.spelling || form.beginning && word.starts_with(&form.spelling))
    }
}

/// The forms of a searched word. The first is the word as typed.
///
/// A word typed with an ending also finds its plain form (పుస్తకాల్లో, పుస్తకం).
/// A single syllable such as టీ starts too many words to take the full list.
pub(super) fn search_forms(typed: &str) -> Vec<Form> {
    let word = fold(typed);
    let mut forms = Forms::default();
    forms.add(&word, &[""]);
    if syllables(&word) < 2 && before_final_m(&word).is_none() {
        forms.add(&word, &["కి తో లో"]);
    } else {
        add_noun(&mut forms, &word);
        let mut irregular = false;
        for (plain, stems) in IRREGULAR {
            let mut noun = Forms::default();
            add_irregular(&mut noun, plain, stems);
            if noun.holds(&word) {
                irregular = true;
                add_irregular(&mut forms, plain, stems);
            }
        }
        if !irregular {
            for plain in plain_forms(&word) {
                add_noun(&mut forms, &plain);
            }
        }
    }
    forms.0[0].spelling = typed.to_owned();
    forms.0
}

fn add_irregular(forms: &mut Forms, plain: &[&str], stems: &[&str]) {
    for word in plain {
        forms.add(word, &["", CASE]);
    }
    for stem in stems {
        if stem.ends_with(['్', 'ు', 'ూ']) {
            forms.add(stem, &[PLURAL]);
        } else if stem.ends_with('*') {
            forms.add("", &[stem]);
        } else {
            forms.add(stem, &["", CASE]);
        }
    }
}

/// What a noun turns into depends on how it ends.
fn add_noun(forms: &mut Forms, word: &str) {
    let stem = drop_last(word, 1);
    let stem_last = nth_last(stem, 0);
    let stem_before = nth_last(stem, 1);
    if let Some(base) = before_final_m(word) {
        for end in ["ం", "మ్", "ము"] {
            forms.add(&format!("{base}{end}"), &["", CASE, PLURAL]);
        }
    } else if word.ends_with('ం') {
        // పుస్తకం: పుస్తకాన్ని, పుస్తకానికి, పుస్తకాలు, పుస్తకము.
        forms.add(word, &["", CASE]);
        forms.add(&format!("{stem}ా"), &["న్న* నిక*", PLURAL]);
        forms.add(stem, &["ము* మే మూ మంతా మైన* పు"]);
        if syllables(stem) > 2 {
            forms.add(stem, &[""]);
        }
    } else if word.ends_with(['ు', '్']) {
        // ఫోన్ and ఫోను are one word: ఫోన్లు, ఫోనులో.
        forms.add(&format!("{stem}ు"), &["", "న", CASE, PLURAL]);
        forms.add(&format!("{stem}్"), &["", CASE]);
        forms.add(stem, &["ే ూ ైన*"]);
        if stem_last != Some('ల') {
            forms.add(&format!("{stem}్"), &[PLURAL]);
        }
        if word.ends_with("లు") {
            forms.add(stem, &["", CASE, "్లో*"]);
        }
        // బస్ and బస్సు, రోడ్ and రోడ్డు.
        if let Some(last) = stem_last.filter(|&last| is_consonant(last) && last != 'ల')
            && word.ends_with('్')
            && stem_before != Some('్')
        {
            forms.add(&format!("{word}{last}ు"), &["", CASE, PLURAL]);
        }
        // బస్సు and బస్, చెట్టు and చెట్లు.
        let doubled = stem_last.is_some_and(is_consonant)
            && stem_before == Some('్')
            && nth_last(stem, 2) == stem_last;
        if doubled && stem_last == Some('ల') {
            forms.add(drop_last(stem, 1), &["", "లో*"]);
        } else if doubled {
            forms.add(drop_last(stem, 1), &["", CASE, PLURAL]);
        }
        // రాముడు: రాముని, రాముడికి. తమ్ముడు: తమ్ముళ్లు.
        if word.ends_with("ుడు") {
            forms.add(drop_last(word, 2), &["ని నిక* నితో నిగా నిపై ణ్ణి ణ్ని", PLURAL]);
        }
        if (word.ends_with("ుడు") || word.ends_with("ాడు")) && syllables(word) > 2 {
            forms.add(&format!("{stem}ి"), &["", CASE]);
        }
        if word.ends_with("రు") || word.ends_with("లు") {
            forms.add(&format!("{stem}ి"), &[CASE]);
        }
        if ["రు", "లు", "డు"].iter().any(|end| word.ends_with(end)) && stem_before != Some('్')
        {
            let dropped = if word.ends_with("ండు") { 3 } else { 2 };
            forms.add(&format!("{}ళ్", drop_last(word, dropped)), &[PLURAL]);
        }
    } else if word.ends_with(['ి', 'ీ']) {
        // లక్ష్మి and లక్ష్మీ are one name. పని: పనులు. గుడి: గుళ్లు.
        for vowel in ['ి', 'ీ'] {
            forms.add(&format!("{stem}{vowel}"), &["", CASE, PLURAL]);
        }
        forms.add(stem, &["ియే ీన"]);
        forms.add(&format!("{stem}ు"), &[PLURAL]);
        if matches!(stem_last, Some('ట' | 'డ')) {
            let single = if stem_before == Some('్') {
                drop_last(stem, 2)
            } else {
                stem
            };
            forms.add(&format!("{single}్"), &[PLURAL]);
            if stem_last == Some('డ') && !matches!(stem_before, Some('్' | 'ం')) {
                forms.add(&format!("{}ళ్", drop_last(stem, 1)), &[PLURAL]);
            }
        }
    } else {
        forms.add(word, &["", CASE, PLURAL]);
        if word.ends_with(is_consonant) {
            forms.add(word, &["ే"]);
        }
    }
}

/// The plain words that a word typed with an ending may come from.
fn plain_forms(word: &str) -> Vec<String> {
    let mut plain = Vec::new();
    let plural = ["లను", "లకు", "లతో", "లలో", "ల్లో", "లు", "ల"]
        .into_iter()
        .find_map(|ending| Some((ending, word.strip_suffix(ending)?)));
    if let Some((ending, stem)) = plural {
        let shorter = drop_last(stem, 1);
        if stem.ends_with('ా') {
            plain.extend([format!("{shorter}ం"), stem.to_owned()]);
        } else if stem.ends_with('ు') {
            plain.extend([stem.to_owned(), format!("{shorter}ి")]);
            if syllables(stem) > 2 {
                plain.push(format!("{stem}డు"));
            }
        } else if stem.ends_with('్') {
            plain.push(format!("{shorter}ు"));
            if shorter.ends_with('ట') {
                plain.push(format!("{stem}టు"));
            }
        } else if ending != "ల" {
            plain.push(stem.to_owned());
        }
    }
    let single = [
        ("ానికి", "ం"),
        ("ాన్ని", "ం"),
        ("ంలో", "ం"),
        ("డికి", "డు"),
        ("డిని", "డు"),
        ("లో", ""),
        ("కి", ""),
        ("కు", ""),
    ]
    .into_iter()
    .find_map(|(ending, end)| Some((ending, word.strip_suffix(ending)?, end)));
    if let Some((ending, stem, end)) = single {
        // Many short words end in these letters themselves (పలుకు, దేవకి).
        let sure = match ending {
            "కి" => syllables(word) > 3 || stem.ends_with(['ి', 'ీ', 'ు']),
            "కు" => syllables(word) > 3,
            _ => true,
        };
        if sure {
            plain.push(format!("{stem}{end}"));
        }
    }
    plain.retain(|candidate| {
        let mut forms = Forms::default();
        candidate != word && syllables(candidate) > 1 && {
            add_noun(&mut forms, candidate);
            forms.holds(word)
        }
    });
    plain
}

#[cfg(test)]
mod tests {
    use super::super::whole_words::{search_forms, word_spans};
    use super::fold;

    fn shown<'a>(text: &'a str, term: &str) -> Vec<&'a str> {
        word_spans(text, &search_forms(term).unwrap())
            .into_iter()
            .map(|(start, end)| &text[start..end])
            .collect()
    }

    #[test]
    fn a_word_is_found_with_its_endings_and_other_words_stay_apart() {
        for (term, found, other) in [
            ("పాట", "పాట పాటలు పాటలో పాటల్లోని", "పేట పాటించాలి పాటు"),
            ("నీరు", "నీరు నీటి నీటిలో నీళ్ళు నీళ్లకి", "నారు నూరు"),
            (
                "పుస్తకం",
                "పుస్తకం పుస్తకాన్ని పుస్తకానికి పుస్తకాలు పుస్తకాల్లో పుస్తకము",
                "మస్తకం",
            ),
            ("వారం", "వారం వారంలో వారాలు వారానికి", "వారంతా వారు"),
            ("ఇల్లు", "ఇల్లు ఇంటికి ఇంట్లో ఇళ్లు ఇళ్లలో", "ఇలా ఇంత"),
            ("రోడ్డు", "రోడ్డు రోడ్ రోడ్లు రోడ్డుమీద", "రేడియో"),
            ("బస్", "బస్ బస్సు బస్సులో బస్సులు బస్లో", "బస బాస్"),
            ("ఫోన్", "ఫోన్ ఫోను ఫోన్‌లో ఫోన్లు ఫోనులో", "ఫైన్"),
            ("టీం", "టీం టీమ్ టీంలో టీములు", "టీవీ"),
            ("పని", "పని పనిలో పనులు పనులకు", "పనస పన్ను"),
            ("గుడి", "గుడి గుడిలో గుళ్లు గుళ్ళలో", "గుడ్డి గుడిసె"),
            ("తమ్ముడు", "తమ్ముడు తమ్ముడికి తమ్ముడిని తమ్ముళ్లు", "తుమ్ములు"),
            ("రాముడు", "రాముడు రాముడికి రాముని", "రాము రమ"),
            ("రాము", "రాము రాముకి", "రాముడు రాముడికి రాములమ్మ"),
            ("రవి", "రవి రవికి రవిని", "రావి రవికిరణ్ రవిక"),
            ("సీత", "సీత సీతకి సీతతో", "సీతారామ్ సీతాఫలం"),
            ("కారు", "కారు కారులో కార్లు కారుతో", "కారం కారణం కారుతోంది"),
            ("టీ", "టీ టీలో", "టీవీ టీచర్"),
        ] {
            let words: Vec<&str> = found.split(' ').collect();
            assert_eq!(shown(&format!("{found} {other}"), term), words, "{term}");
        }
    }

    #[test]
    fn a_word_typed_with_an_ending_finds_its_plain_form() {
        for (term, plain) in [
            ("పుస్తకాల్లో", "పుస్తకం"),
            ("సమావేశానికి", "సమావేశం"),
            ("పనులు", "పని"),
            ("చెట్లు", "చెట్టు"),
            ("ఇంట్లో", "ఇల్లు"),
            ("నీళ్ళు", "నీరు"),
            ("చేతులు", "చెయ్యి"),
            ("తమ్ముడికి", "తమ్ముడు"),
            ("ఆఫీసుకి", "ఆఫీస్"),
            ("హైదరాబాద్‌లో", "హైదరాబాదు"),
            ("బస్సు", "బస్"),
        ] {
            assert_eq!(shown(plain, term), [plain], "{term}");
        }
        for (term, other) in [("పలుకు", "పలు"), ("దేవకి", "దేవ"), ("ఎందుకు", "ఎందు")]
        {
            assert!(shown(other, term).is_empty(), "{term}");
        }
    }

    #[test]
    fn the_first_form_is_the_word_as_typed_and_mixed_text_is_not_one_word() {
        let forms = search_forms("(ఫోన్‌లో)").unwrap();
        assert_eq!(forms[0].spelling, "ఫోన్‌లో");
        assert!(!forms[0].beginning);
        assert_eq!(fold("ఇళ్ళు"), fold("ఇళ్లు"));
        assert_ne!(fold("పాట"), fold("పేట"));
        for mixed in ["౧౨", "Zoomలో", "10కి", "2వ", "కి10"] {
            assert_eq!(search_forms(mixed), None, "{mixed}");
        }
        assert_eq!(search_forms("రవిराम"), None);
        assert_eq!(search_forms("రవి-సీత"), None);
    }
}

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Arabic spellings and the short words attached to them in writing.

use super::whole_words::Form;
use unicode_normalization::UnicodeNormalization;

// Keep punctuation and extended Arabic-Indic digits out of these runs.
pub(super) const RANGES: [(char, char); 3] = [
    ('\u{0620}', '\u{0669}'),
    ('\u{066e}', '\u{06d3}'),
    ('\u{06fa}', '\u{06fc}'),
];

pub fn is_arabic(c: char) -> bool {
    RANGES.iter().any(|&(lo, hi)| (lo..=hi).contains(&c))
}

fn digit(c: char) -> bool {
    ('٠'..='٩').contains(&c)
}

pub(super) fn words(mut run: &str) -> impl Iterator<Item = (&str, String)> {
    std::iter::from_fn(move || {
        let digits = digit(run.chars().next()?);
        let end = run.find(|c| digit(c) != digits).unwrap_or(run.len());
        let (word, rest) = run.split_at(end);
        run = rest;
        Some((word, fold(word)))
    })
}

fn unmarked(word: &str) -> String {
    word.nfc()
        .filter(|c| {
            !matches!(
                c,
                '\u{0640}' | '\u{064b}'..='\u{065f}' | '\u{0670}' | '\u{200d}'
            )
        })
        .collect()
}

fn fold(word: &str) -> String {
    unmarked(word).replace(['أ', 'إ', 'آ', 'ٱ'], "ا")
}

const DEFINITE: &[&str] = &[
    "ال", "وال", "فال", "بال", "كال", "لل", "وبال", "وكال", "ولل", "فبال", "فكال", "فلل",
];
const BARE: &[&str] = &[
    "", "و", "ف", "ب", "ل", "ك", "وب", "ول", "وك", "فب", "فل", "فك",
];
const PRONOUNS: &[&str] = &[
    "هما", "كما", "ها", "هم", "هن", "كم", "كن", "ني", "نا", "ه", "ك", "ي",
];

// A possible split is also a common word or name in its own right.
// Guard both directions: generating باسم from اسم is just as misleading
// as removing the first letter of باسم.
fn protected(word: &str) -> bool {
    matches!(
        word,
        "الله"
            | "الذي"
            | "التي"
            | "الان"
            | "المانيا"
            | "باسم"
            | "كريم"
            | "كندا"
            | "والدين"
            | "فلسطين"
            | "وسام"
            | "مبارك"
            | "فواكه"
            | "مياه"
            | "علي"
            | "على"
    )
}

// Strip at most one stack. Look for the article before folding أ into ا.
fn stems(word: &str) -> Vec<String> {
    let mut stems = vec![fold(word)];
    if protected(&stems[0]) {
        return stems;
    }
    let mut add = |value: &str| {
        if value.chars().count() >= 3 {
            stems.push(fold(value));
        }
    };
    if let Some(rest) = DEFINITE.iter().find_map(|p| word.strip_prefix(p)) {
        add(rest);
        return stems;
    }
    // A single consonant is often part of the word. Keep the original
    // analysis too (كتاب, for example, starts with ك).
    let prefix = BARE
        .iter()
        .rev()
        .find_map(|p| word.strip_prefix(p))
        .unwrap_or(word);
    if prefix != word {
        add(prefix);
    }
    if let Some(rest) = PRONOUNS.iter().find_map(|p| word.strip_suffix(p)) {
        for base in [
            Some(rest),
            rest.strip_prefix(&word[..word.len() - prefix.len()]),
        ]
        .into_iter()
        .flatten()
        {
            add(base);
            if let Some(noun) = base.strip_suffix('ت') {
                add(&format!("{noun}ة"));
            }
            if base == "علي" || base == "علا" {
                add("على");
            }
        }
    }
    stems.sort();
    stems.dedup();
    stems
}

pub(super) fn search_forms(typed: &str) -> Vec<Form> {
    let mut forms = vec![Form {
        spelling: typed.into(),
        beginning: false,
    }];
    let word = unmarked(typed);
    // Persian and Urdu use additional letters. Their words still match
    // their own spelling. Keep expansion bounded for long pasted strings.
    if !word.chars().all(|c| matches!(c,'ء'..='غ'|'ف'..='ي'|'ٱ')) || word.chars().count() > 32
    {
        return forms;
    }
    let original = fold(typed);
    let mut seen = std::collections::HashSet::from([original.clone()]);
    let mut push = |spelling: String| {
        if seen.insert(spelling.clone()) {
            forms.push(Form {
                spelling,
                beginning: false,
            });
        }
    };
    for pair in [["من", "فمن"], ["كل", "لكل"]] {
        if pair.contains(&original.as_str()) {
            for form in pair {
                push(form.to_owned());
            }
            return forms;
        }
    }
    // علي is a name. The pronoun in عليها attaches to على.
    if original == "علي" {
        for prefix in ["و", "ف", "ب", "ل"] {
            push(format!("{prefix}علي"));
        }
        return forms;
    }
    for stem in stems(&word) {
        if stem == "علي" && !original.ends_with("علي") {
            continue;
        }
        if stem.chars().count() < 3 {
            continue;
        }
        let variant = stem
            .strip_suffix('ة')
            .map(|s| format!("{s}ه"))
            .or_else(|| stem.strip_suffix('ه').map(|s| format!("{s}ة")));
        for noun in std::iter::once(&stem).chain(variant.as_ref()) {
            for prefix in DEFINITE.iter().chain(BARE) {
                let form = format!("{prefix}{noun}");
                if prefix.is_empty() || !protected(&form) {
                    push(form);
                }
            }
        }
        if stem == "علي" {
            continue;
        }
        let attached = if let Some(base) = stem.strip_suffix('ة') {
            format!("{base}ت")
        } else if let Some(base) = stem.strip_suffix('ى') {
            format!("{base}ي")
        } else {
            stem.clone()
        };
        for prefix in BARE {
            for pronoun in PRONOUNS {
                let form = format!("{prefix}{attached}{pronoun}");
                if !protected(&form) {
                    push(form);
                }
            }
        }
    }
    forms
}

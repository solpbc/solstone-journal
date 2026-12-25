// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use caseless::default_case_fold_str;
use unicode_normalization::UnicodeNormalization;

/// Normalize a query for deterministic ambiguity identity.
///
/// A facet's folder name comes from its title through this, and folder names
/// never change. A test in `solstone-core-facets` holds one in each script.
pub fn normalize_resolution_query(query: &str) -> String {
    let normalized: String = query.nfkc().collect();
    let collapsed = collapse_python_whitespace(&normalized);
    // Python uses full case folding for ambiguity identity; unlike simple lowercase,
    // it handles equivalences such as ß → ss.
    default_case_fold_str(&collapsed)
}

/// The form two spellings of one name share when they differ only by case,
/// accents or spacing. Only the accents written over Latin, Greek and Cyrillic
/// letters go: the vowel signs of other scripts are part of the word.
pub fn name_spelling_key(name: &str) -> String {
    let plain: String = name
        .nfkd()
        .filter(|ch| !matches!(ch, '\u{0300}'..='\u{036F}'))
        .collect();
    let folded: String = default_case_fold_str(&plain).nfc().collect();
    collapse_python_whitespace(&folded)
}

/// A name as a filter box compares it: [`name_spelling_key`], with a curly
/// apostrophe as a straight one and joined or barred letters as plain ones. The
/// page does the same (`filterText` in `convey_copy.js`). It finds a name, and
/// never says that two names are one.
pub fn name_filter_key(name: &str) -> String {
    let mut key = String::with_capacity(name.len());
    for ch in name_spelling_key(name).chars() {
        match ch {
            '‘' | '’' => key.push('\''),
            'œ' => key.push_str("oe"),
            'æ' => key.push_str("ae"),
            'ø' => key.push('o'),
            'ł' => key.push('l'),
            'đ' => key.push('d'),
            'ı' => key.push('i'),
            _ => key.push(ch),
        }
    }
    key
}

pub fn matchable_resolution_query(query: &str) -> String {
    let normalized: String = query.nfkc().collect();
    collapse_python_whitespace(&normalized)
}

/// Split a normalized personal name for conservative comparisons. Matching
/// outer words are a reason to check a pair, never proof of identity.
pub fn person_name_parts(normalized: &str) -> Option<(&str, Option<&str>, &str)> {
    let mut words = normalized.split_whitespace();
    let first = words.next()?;
    let second = words.next()?;
    let (middle, last) = match words.next() {
        Some(last) => (Some(second), last),
        None => (None, second),
    };
    let letters = |word: &str| {
        word.chars()
            .all(|c| c.is_alphabetic() || matches!(c, '-' | '’' | '\''))
    };
    if words.next().is_some()
        || [first, last]
            .iter()
            .any(|s| !letters(s) || s.chars().filter(|c| c.is_alphabetic()).count() < 2)
        || middle.is_some_and(|s| {
            let word = s.strip_suffix('.').unwrap_or(s);
            !letters(word) || !word.chars().any(char::is_alphabetic)
        })
    {
        return None;
    }
    Some((first, middle, last))
}

fn collapse_python_whitespace(value: &str) -> String {
    let mut output = String::with_capacity(value.len());
    let mut pending_space = false;

    for ch in value.chars() {
        if is_python_regex_whitespace(ch) {
            pending_space = !output.is_empty();
        } else {
            if pending_space {
                output.push(' ');
                pending_space = false;
            }
            output.push(ch);
        }
    }

    output
}

// Python re.sub(r"\s+", ...) includes U+001C–U+001F, which char::is_whitespace()
// excludes. This exact table also covers Python's Unicode separators so identities do not drift.
fn is_python_regex_whitespace(ch: char) -> bool {
    matches!(
        ch,
        '\u{09}'..='\u{0D}'
            | '\u{1C}'..='\u{20}'
            | '\u{85}'
            | '\u{A0}'
            | '\u{1680}'
            | '\u{2000}'..='\u{200A}'
            | '\u{2028}'..='\u{2029}'
            | '\u{202F}'
            | '\u{205F}'
            | '\u{3000}'
    )
}

#[cfg(test)]
mod tests {
    use super::{
        is_python_regex_whitespace, matchable_resolution_query, name_filter_key, name_spelling_key,
        normalize_resolution_query,
    };

    #[test]
    fn python_regex_whitespace_table_is_exact() {
        for cp in 0u32..=0x10FFFF {
            let Some(ch) = char::from_u32(cp) else {
                continue;
            };
            let expected = matches!(
                ch,
                '\u{09}'..='\u{0D}'
                    | '\u{1C}'..='\u{20}'
                    | '\u{85}'
                    | '\u{A0}'
                    | '\u{1680}'
                    | '\u{2000}'..='\u{200A}'
                    | '\u{2028}'..='\u{2029}'
                    | '\u{202F}'
                    | '\u{205F}'
                    | '\u{3000}'
            );
            assert_eq!(is_python_regex_whitespace(ch), expected, "U+{cp:04X}");
        }
    }

    #[test]
    fn python_regex_whitespace_collapses_c0_separators() {
        for ch in ['\u{1C}', '\u{1D}', '\u{1E}', '\u{1F}'] {
            assert!(is_python_regex_whitespace(ch));
        }
        assert_eq!(normalize_resolution_query("A\u{1C}B"), "a b");
    }

    #[test]
    fn a_name_is_the_same_name_without_its_case_accents_or_spacing() {
        let same = |a: &str, b: &str| name_spelling_key(a) == name_spelling_key(b);
        assert!(same("  josé   NÚÑEZ ", "Jose Nunez"));
        assert!(same("Straße", "STRASSE"));
        assert!(!same("Ada", "Ada Reyes"));
        // These marks change the word.
        assert!(!same("कमल", "कमला"));
        assert!(!same("がく", "かく"));
    }

    #[test]
    fn a_name_is_found_by_its_plain_letters() {
        let finds =
            |typed: &str, name: &str| name_filter_key(name).contains(&name_filter_key(typed));
        assert!(finds("jose", "José Núñez"));
        assert!(finds("JOSÉ", "Jose"));
        assert!(finds("o'brien", "Siobhán O’Brien"));
        assert!(finds("coeur", "Sacré-Cœur"));
        assert!(finds("soren", "Søren"));
        assert!(!finds("か", "がく"));
        assert!(!finds("कमला", "कमल"));
    }

    #[test]
    fn matchable_resolution_query_normalizes_without_case_folding() {
        assert_eq!(matchable_resolution_query("  ﬁ  Straße  "), "fi Straße");
    }
}

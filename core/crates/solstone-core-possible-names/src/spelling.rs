// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Near spellings of a name.

use solstone_core_entity::hidden_names::hidden_name_key;
use solstone_core_format::unspaced::is_mark;

/// The fewest letters and digits either name needs.
const MIN_CHARS: usize = 6;
/// The most the two may differ in length.
const MAX_LENGTH_DIFFERENCE: usize = 2;
/// How much of both the letters they share in order must make up, in percent.
const MIN_SHARED_PERCENT: usize = 85;

/// Whether two written names are near spellings of each other, by the rule the
/// possible-names talent matches a misheard name with: the same first letter
/// and word count, and letters that differ by a little. One name written two
/// ways, by case, spacing or punctuation, isn't a near spelling of itself.
///
/// The talent has its own form of this rule. A test there keeps the two alike.
#[must_use]
pub fn near_spelling(left: &str, right: &str) -> bool {
    let (left_key, right_key) = (letters(left), letters(right));
    let total = left_key.len() + right_key.len();
    left_key != right_key
        && left_key.len().min(right_key.len()) >= MIN_CHARS
        && left_key.len().abs_diff(right_key.len()) <= MAX_LENGTH_DIFFERENCE
        && left_key.first() == right_key.first()
        && words(left) == words(right)
        && 200 * shared_in_order(&left_key, &right_key) >= MIN_SHARED_PERCENT * total
}

/// A name's letters and digits, folded.
fn letters(name: &str) -> Vec<char> {
    let folded = hidden_name_key(name);
    let written = |c: &char| c.is_alphanumeric() && !is_mark(*c);
    folded.chars().filter(written).collect()
}

fn words(name: &str) -> usize {
    let between = |c: char| c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c);
    name.split(between).filter(|word| !word.is_empty()).count()
}

/// The length of the longest run of characters both have in the same order.
fn shared_in_order(left: &[char], right: &[char]) -> usize {
    let mut row = vec![0; right.len() + 1];
    for one in left {
        let mut diagonal = 0;
        for (at, other) in right.iter().enumerate() {
            let above = row[at + 1];
            row[at + 1] = if one == other {
                diagonal + 1
            } else {
                above.max(row[at])
            };
            diagonal = above;
        }
    }
    row[right.len()]
}

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use jiff::civil::Date;
use solstone_core_indexer_store::word_search;
use unicode_normalization::char::is_combining_mark;

use crate::atomize::relaxation_terms;
use crate::compile::journal_query;
use crate::execute::{PlanOptions, QueryConnection, SqlPlan, plan_with_options};
use crate::vietnamese::marked_syllable;
use crate::{IndexAccessError, QueryCompilation, SearchRequest};

const MIN_PREFIX_CHARS: usize = 4;
/// Where one word is enough to match, a Vietnamese word loses its marks only if
/// this many letters are left. Shorter ones are everyday words of another
/// language (nợ, no; thần, than).
const MIN_UNMARKED_ALONE: usize = 5;

const RELAX_STOPWORDS: &[&str] = &[
    "what", "who", "whom", "whose", "when", "where", "why", "how", "which", "did", "do", "does",
    "doing", "done", "is", "are", "was", "were", "am", "be", "been", "being", "the", "a", "an",
    "this", "that", "these", "those", "there", "here", "i", "we", "you", "it", "me", "us", "them",
    "they", "he", "she", "his", "her", "its", "my", "our", "your", "their", "about", "with", "for",
    "of", "to", "in", "on", "at", "by", "from", "as", "into", "over", "under", "up", "down", "out",
    "off", "and", "or", "not", "any", "some", "have", "has", "had", "will", "would", "can",
    "could", "should", "shall", "may", "might", "must", "get", "got", "gets",
];

fn is_common(word: &str) -> bool {
    RELAX_STOPWORDS.contains(&word.to_lowercase().as_str())
}

/// Whether a word is long enough for the last resort to match words it begins.
/// Punctuation around it adds nothing to its length.
fn retries_prefix(word: &str) -> bool {
    let word = word.trim_matches(|c: char| !c.is_alphanumeric() && !is_combining_mark(c));
    word.chars().count() >= MIN_PREFIX_CHARS
}

/// Whether the last resort also matches the start of this whole word. Telugu is
/// the one such script it does: verbs there take endings that search doesn't
/// list (మాట్లాడ, మాట్లాడాను).
fn retries_whole_word_prefix(word: &str) -> bool {
    word.contains(word_search::is_telugu) && retries_prefix(word)
}

/// A Vietnamese word without the marks it was typed with, which stands for all
/// the words it spells, or the word itself.
fn unmarked(word: &str, min_letters: usize) -> String {
    (!word.ends_with('*'))
        .then(|| marked_syllable(word))
        .flatten()
        .filter(|plain| plain.len() >= min_letters)
        .unwrap_or_else(|| word.to_owned())
}

/// Build the ordered recall-relaxation candidate plans for `compilation`
/// without executing any of them. Each comes with the words it looks for.
pub(super) fn relaxed_candidate_plans(
    compilation: &QueryCompilation,
    request: &SearchRequest,
    reference_date: Date,
    journal: Option<&std::path::Path>,
    options: PlanOptions<'_>,
) -> Vec<(String, SqlPlan)> {
    let Some(words) = relaxation_terms(&compilation.temporal.remaining_text) else {
        return Vec::new();
    };
    let content: Vec<&String> = words.iter().filter(|word| !is_common(word)).collect();
    let mut plans = Vec::new();
    let mut candidate = |text: &str| {
        let candidate = journal_query(text, reference_date, journal);
        let plan = plan_with_options(candidate.outcome, &compilation.temporal, request, options);
        plans.push((candidate.temporal.remaining_text, plan));
    };

    // A Vietnamese word searched with its marks may be written without some of
    // them, as text read from a screen often is. The words stay, so this comes first.
    let plain: Vec<String> = words.iter().map(|word| unmarked(word, 0)).collect();
    if plain != words {
        candidate(&plain.join(" "));
    }

    // Every word but the common ones.
    if !content.is_empty() && content.len() != words.len() {
        let content: Vec<String> = content.iter().map(|word| unmarked(word, 0)).collect();
        candidate(&content.join(" "));
    }

    // Any one of those.
    let alone: Vec<String> = content
        .iter()
        .map(|word| unmarked(word, MIN_UNMARKED_ALONE))
        .collect();
    if alone.len() > 1 {
        candidate(&alone.join(" OR "));
    }

    // Last word-level rung: let each content word match as a prefix, so
    // `commit` finds `commitment`. Short words are left out because a two- or
    // three-letter prefix matches too much of the index to mean anything.
    let prefixes: Vec<String> = alone
        .iter()
        .filter(|word| {
            retries_prefix(word)
                && !word.ends_with('*')
                && (!word_search::uses_word_search(word) || retries_whole_word_prefix(word))
                && crate::atomize::korean_atom_core(word).is_none()
        })
        .map(|word| format!("{word}*"))
        .collect();
    if !prefixes.is_empty() {
        candidate(&prefixes.join(" OR "));
    }

    // No words, only the dates asked for.
    if content.is_empty() && plan_has_date_constraint(compilation, request) {
        candidate("");
    }

    plans
}

/// Try Python-compatible recall relaxation without bypassing query compilation.
/// The first retry that finds something comes with the words it looked for.
pub(super) fn relaxed_plan(
    connection: &mut QueryConnection,
    compilation: &QueryCompilation,
    request: &SearchRequest,
    reference_date: Date,
    options: PlanOptions<'_>,
) -> Result<Option<(String, SqlPlan)>, IndexAccessError> {
    for (words, plan) in relaxed_candidate_plans(
        compilation,
        request,
        reference_date,
        connection.journal_root(),
        options,
    ) {
        if connection.any_row(&plan)? {
            return Ok(Some((words, plan)));
        }
    }
    Ok(None)
}

fn plan_has_date_constraint(compilation: &QueryCompilation, request: &SearchRequest) -> bool {
    request.day.is_some()
        || request.day_from.is_some()
        || request.day_to.is_some()
        || compilation.temporal.day_from.is_some()
        || compilation.temporal.day_to.is_some()
}

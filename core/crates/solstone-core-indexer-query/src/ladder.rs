// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use jiff::civil::Date;
use solstone_core_indexer_store::word_search;

use crate::atomize::relaxation_terms;
use crate::compile::compile_query;
use crate::execute::{PlanOptions, QueryConnection, SqlPlan, plan_with_options};
use crate::vietnamese::marked_syllable;
use crate::{IndexAccessError, QueryCompilation, SearchRequest};

const MIN_PREFIX_CHARS: usize = 4;

const RELAX_STOPWORDS: &[&str] = &[
    "what", "who", "whom", "whose", "when", "where", "why", "how", "which", "did", "do", "does",
    "doing", "done", "is", "are", "was", "were", "am", "be", "been", "being", "the", "a", "an",
    "this", "that", "these", "those", "there", "here", "i", "we", "you", "it", "me", "us", "them",
    "they", "he", "she", "his", "her", "its", "my", "our", "your", "their", "about", "with", "for",
    "of", "to", "in", "on", "at", "by", "from", "as", "into", "over", "under", "up", "down", "out",
    "off", "and", "or", "not", "any", "some", "have", "has", "had", "will", "would", "can",
    "could", "should", "shall", "may", "might", "must", "get", "got", "gets",
];

/// Which retry found the results, in the order they are tried.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Retry {
    /// Every word, and Vietnamese ones whatever their marks.
    WithoutMarks,
    /// Every word but the common ones.
    FewerWords,
    /// Any one of those.
    AnyWord,
    /// Any word that begins with one of those.
    Beginnings,
    /// No words, only the dates asked for.
    DatesOnly,
}

/// Whether this try leaves out a word for being common.
pub(crate) fn leaves_out(retry: Option<Retry>, word: &str) -> bool {
    !matches!(retry, None | Some(Retry::WithoutMarks))
        && RELAX_STOPWORDS.contains(&word.to_lowercase().as_str())
}

/// Whether a word is long enough for the last resort to match words it begins.
pub(crate) fn retries_prefix(word: &str) -> bool {
    word.chars().count() >= MIN_PREFIX_CHARS
}

/// Whether the last resort also matches the start of this whole word. Telugu is
/// the one such script it does: verbs there take endings that search doesn't
/// list (మాట్లాడ, మాట్లాడాను).
pub fn retries_whole_word_prefix(word: &str) -> bool {
    word.contains(word_search::is_telugu) && retries_prefix(word)
}

/// Build the ordered recall-relaxation candidate plans for `compilation`
/// without executing any of them.
pub(super) fn relaxed_candidate_plans(
    compilation: &QueryCompilation,
    request: &SearchRequest,
    reference_date: Date,
    options: PlanOptions<'_>,
) -> Vec<(Retry, SqlPlan)> {
    let Some(words) = relaxation_terms(&compilation.temporal.remaining_text) else {
        return Vec::new();
    };
    let content: Vec<String> = words
        .iter()
        .filter(|word| !leaves_out(Some(Retry::FewerWords), word))
        .cloned()
        .collect();
    let mut plans = Vec::new();

    // A Vietnamese word searched with its marks may be written without some of
    // them, as text read from a screen often is. The words stay, so this comes first.
    let unmarked: Vec<String> = words
        .iter()
        .map(|word| {
            (!word.ends_with('*'))
                .then(|| marked_syllable(word))
                .flatten()
                .unwrap_or_else(|| word.clone())
        })
        .collect();
    if unmarked != words {
        let plan = candidate_plan(
            &unmarked.join(" "),
            compilation,
            request,
            reference_date,
            options,
        );
        plans.push((Retry::WithoutMarks, plan));
    }

    if !content.is_empty() && content != words {
        let plan = candidate_plan(
            &content.join(" "),
            compilation,
            request,
            reference_date,
            options,
        );
        plans.push((Retry::FewerWords, plan));
    }

    if content.len() > 1 {
        let plan = candidate_plan(
            &content.join(" OR "),
            compilation,
            request,
            reference_date,
            options,
        );
        plans.push((Retry::AnyWord, plan));
    }

    // Last word-level rung: let each content word match as a prefix, so
    // `commit` finds `commitment`. Short words are left out because a two- or
    // three-letter prefix matches too much of the index to mean anything.
    let prefixes: Vec<String> = content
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
        let plan = candidate_plan(
            &prefixes.join(" OR "),
            compilation,
            request,
            reference_date,
            options,
        );
        plans.push((Retry::Beginnings, plan));
    }

    if content.is_empty() && plan_has_date_constraint(compilation, request) {
        let candidate = compile_query("", reference_date);
        let plan = plan_with_options(candidate.outcome, &compilation.temporal, request, options);
        plans.push((Retry::DatesOnly, plan));
    }

    plans
}

/// Try Python-compatible recall relaxation without bypassing query compilation.
pub(super) fn relaxed_plan(
    connection: &mut QueryConnection,
    compilation: &QueryCompilation,
    request: &SearchRequest,
    reference_date: Date,
    options: PlanOptions<'_>,
) -> Result<Option<(Retry, SqlPlan)>, IndexAccessError> {
    for (retry, plan) in relaxed_candidate_plans(compilation, request, reference_date, options) {
        if connection.any_row(&plan)? {
            return Ok(Some((retry, plan)));
        }
    }
    Ok(None)
}

fn candidate_plan(
    candidate_text: &str,
    original: &QueryCompilation,
    request: &SearchRequest,
    reference_date: Date,
    options: PlanOptions<'_>,
) -> SqlPlan {
    let candidate = compile_query(candidate_text, reference_date);
    plan_with_options(candidate.outcome, &original.temporal, request, options)
}

fn plan_has_date_constraint(compilation: &QueryCompilation, request: &SearchRequest) -> bool {
    request.day.is_some()
        || request.day_from.is_some()
        || request.day_to.is_some()
        || compilation.temporal.day_from.is_some()
        || compilation.temporal.day_to.is_some()
}

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use solstone_core_indexer_store::word_search;
use unicode_normalization::UnicodeNormalization;

use crate::ladder::{Retry, leaves_out};
use crate::vietnamese;

#[derive(Debug)]
struct Atom {
    text: String,
    quoted: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Operator {
    And,
    Or,
    Not,
}

impl Operator {
    fn as_str(self) -> &'static str {
        match self {
            Self::And => "AND",
            Self::Or => "OR",
            Self::Not => "NOT",
        }
    }
}

pub(super) fn compile_expression(text: &str) -> Option<String> {
    let normalized = normalize_compile_text(text);
    let atoms = atoms(&normalized);
    let valid_operators: Vec<Option<Operator>> = (0..atoms.len())
        .map(|index| operator_at(&atoms, index))
        .collect();
    let mut output = String::new();
    let mut previous_was_term = false;
    let mut has_term = false;

    for (atom, operator) in atoms.iter().zip(valid_operators) {
        if let Some(operator) = operator {
            if !output.is_empty() {
                output.push(' ');
            }
            output.push_str(operator.as_str());
            previous_was_term = false;
            continue;
        }
        if !is_indexable(&atom.text) {
            continue;
        }
        if previous_was_term {
            output.push_str(" AND ");
        } else if !output.is_empty() {
            output.push(' ');
        }
        let expression = number_expression(atom)
            .or_else(|| korean_atom_expression(atom))
            .or_else(|| whole_word_expression(atom))
            .or_else(|| unmarked_expression(atom))
            .unwrap_or_else(|| quote_atom(atom));
        output.push_str(&expression);
        previous_was_term = true;
        has_term = true;
    }

    has_term.then_some(output)
}

/// The original amount remains a constraint on typed rows on every rung.
/// Use the compiler's existing spelling for the rest of the journal.
pub(super) fn transaction_amount(text: &str, expression: &str) -> Option<(String, String)> {
    use solstone_core_format::content::transactions::canonical_amount;
    let atoms = atoms(&normalize_compile_text(text));
    if atoms
        .iter()
        .any(|a| !a.quoted && matches!(a.text.as_str(), "OR" | "NOT"))
    {
        return None;
    }
    let (atom, amount) = atoms.iter().find_map(|atom| {
        // Leave ambiguous thousands separators to ordinary search.
        let plain = atom.text.trim_matches(|c: char| {
            (c.is_ascii_punctuation() && !matches!(c, '-' | '+')) || matches!(c, '€' | '£' | '¥')
        });
        let value = if plain.contains('.') {
            canonical_amount(plain)?
        } else {
            let (whole, fraction) = plain.split_once(',')?;
            if fraction.len() == 3 {
                return None;
            }
            canonical_amount(&format!("{whole}.{fraction}"))?
        };
        Some((atom, value))
    })?;
    let spelling = if atom.quoted {
        quote_atom(atom)
    } else {
        compile_expression(&atom.text)?
    };
    // 4.750 can be indexed as 4.7500 or its short currency spelling 4.75.
    // Only a candidate has to match the prefix. Its live amount must equal
    // the requested decimal, regardless of which tokens supplied the match.
    let canonical = amount.trim_start_matches('-');
    if atom.text.trim_start_matches(['$', '€', '£', '¥', '-', '+']) == canonical
        && canonical
            .split_once('.')
            .is_some_and(|(_, digits)| digits.len() >= 2)
    {
        return Some((amount, expression.to_owned()));
    }
    let candidate = match expression.split_once(&spelling) {
        // A prefix rung is already relaxed. The field check below still
        // applies, even when the rung no longer includes the number.
        Some((before, after)) if !after.starts_with('*') => {
            let suffix = if canonical.contains('.') { "*" } else { "" };
            format!("{before}\"{canonical}\"{suffix}{after}")
        }
        _ => expression.to_owned(),
    };
    Some((amount, candidate))
}

/// Return plain, indexable terms for the relaxation ladder.
///
/// This deliberately shares the compiler's normalization and atomization. A
/// bare FTS operator is power-user syntax, so the recall ladder leaves it
/// untouched. Unbalanced quotes are stripped before atomizing; balanced
/// quotes bail out, matching the Python reference.
pub(super) fn relaxation_terms(text: &str) -> Option<Vec<String>> {
    let mut normalized = normalize_compile_text(text);
    if !normalized.matches('"').count().is_multiple_of(2) {
        normalized = normalized.replace('"', "");
    }
    if normalized.contains('"') {
        return None;
    }
    let atoms = atoms(&normalized);
    if atoms
        .iter()
        .any(|atom| !atom.quoted && matches!(atom.text.as_str(), "AND" | "OR" | "NOT"))
    {
        return None;
    }
    Some(
        atoms
            .into_iter()
            .filter(|atom| is_indexable(&atom.text))
            .map(|atom| atom.text)
            .collect(),
    )
}

/// Normalize only the FTS input: temporal echo text retains its raw bytes.
fn normalize_compile_text(text: &str) -> String {
    text.nfc()
        .map(|character| {
            if character.is_control() {
                ' '
            } else {
                character
            }
        })
        .collect()
}

fn atoms(text: &str) -> Vec<Atom> {
    let mut atoms = Vec::new();
    let mut cursor = 0;
    while cursor < text.len() {
        while let Some(character) = text[cursor..].chars().next() {
            if !character.is_whitespace() {
                break;
            }
            cursor += character.len_utf8();
        }
        if cursor == text.len() {
            break;
        }
        if text[cursor..].starts_with('"') {
            let start = cursor + 1;
            let end = text[start..]
                .find('"')
                .map_or(text.len(), |offset| start + offset);
            atoms.push(Atom {
                text: text[start..end].to_string(),
                quoted: true,
            });
            cursor = if end == text.len() { end } else { end + 1 };
            continue;
        }
        let end = text[cursor..]
            .find(char::is_whitespace)
            .map_or(text.len(), |offset| cursor + offset);
        atoms.push(Atom {
            text: text[cursor..end].to_string(),
            quoted: false,
        });
        cursor = end;
    }
    atoms
}

fn operator_at(atoms: &[Atom], index: usize) -> Option<Operator> {
    let atom = &atoms[index];
    if atom.quoted {
        return None;
    }
    let operator = match atom.text.as_str() {
        "AND" => Operator::And,
        "OR" => Operator::Or,
        "NOT" => Operator::Not,
        _ => return None,
    };
    let before = index
        .checked_sub(1)
        .is_some_and(|before| operand(&atoms[before]));
    let after = atoms.get(index + 1).is_some_and(operand);
    (before && after).then_some(operator)
}

fn operand(atom: &Atom) -> bool {
    !(!atom.quoted && matches!(atom.text.as_str(), "AND" | "OR" | "NOT"))
        && is_indexable(&atom.text)
}

fn is_indexable(text: &str) -> bool {
    text.chars().any(char::is_alphanumeric)
}

/// Every spelling of a whole number of four or more digits.
///
/// The index tokenizer splits `1,200` and `1.200` into `1` and `200`, while
/// `1200` stays one token, so a search typed one way never finds the other.
/// Searching each spelling finds every form without reindexing: plain
/// (`1234567`), in thousands (`1 234 567`), in lakhs (`12 34 567`), and as typed
/// in Devanagari digits.
fn number_expression(atom: &Atom) -> Option<String> {
    if atom.quoted || atom.text.ends_with('*') {
        return None;
    }
    let typed = atom.text.trim_matches(|c: char| !c.is_alphanumeric());
    let core = word_search::ascii_digits(typed);
    let groups: Vec<&str> = core.split([',', '.']).collect();
    let plain = if groups.len() == 1 {
        core.clone()
    } else {
        let sizes: Vec<usize> = groups.iter().map(|group| group.len()).collect();
        let thousands = (1..=3).contains(&sizes[0]) && sizes[1..].iter().all(|&size| size == 3);
        let lakhs = !core.contains('.')
            && sizes.len() >= 3
            && (1..=2).contains(&sizes[0])
            && sizes[1..sizes.len() - 1].iter().all(|&size| size == 2)
            && sizes[sizes.len() - 1] == 3;
        if !(thousands || lakhs) {
            return None;
        }
        groups.concat()
    };
    if plain.len() < 4 || !plain.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let mut spellings = vec![plain.clone(), grouped(&plain, 3)];
    if plain.len() > 5 {
        spellings.push(grouped(&plain, 2));
    }
    if core != typed {
        spellings.push(typed.to_owned());
    }
    Some(format!("(\"{}\")", spellings.join("\" OR \"")))
}

/// Digits in space-separated groups: the last three, then groups of `size`.
fn grouped(digits: &str, size: usize) -> String {
    let (mut rest, last) = digits.split_at(digits.len() - 3);
    let mut groups = vec![last];
    while !rest.is_empty() {
        let (before, group) = rest.split_at(rest.len().saturating_sub(size));
        groups.push(group);
        rest = before;
    }
    groups.reverse();
    groups.join(" ")
}

/// A Devanagari or Telugu word with the forms its endings take, or a number in
/// both kinds of digits.
fn whole_word_expression(atom: &Atom) -> Option<String> {
    let (before, forms) = followed_word(atom)?;
    let spelled: Vec<String> = forms
        .iter()
        .map(|form| {
            let end = if form.beginning { "*" } else { "" };
            format!("\"{before}{}\"{end}", form.spelling)
        })
        .collect();
    Some(format!("({})", spelled.join(" OR ")))
}

/// A word typed without marks, with the Vietnamese words it could stand for.
fn unmarked_expression(atom: &Atom) -> Option<String> {
    let spelled = vietnamese::spellings(&unmarked_word(atom)?);
    (spelled.len() > 1).then(|| format!("(\"{}\")", spelled.join("\" OR \"")))
}

/// A quoted term or one ending in `*` is searched as typed.
fn searched_as_word(atom: &Atom) -> bool {
    !atom.quoted && !atom.text.ends_with('*')
}

fn unmarked_word(atom: &Atom) -> Option<String> {
    searched_as_word(atom)
        .then(|| vietnamese::unmarked_syllable(&atom.text))
        .flatten()
}

/// The word of a term that search follows through its endings, after whatever
/// is joined to its front. A quoted term or one ending in `*` is searched as
/// typed, so it has none.
fn followed_word(atom: &Atom) -> Option<(&str, Vec<word_search::Form>)> {
    if atom.quoted || atom.text.ends_with('*') {
        return None;
    }
    // Only the last part of a joined word (माता-पिता) takes endings.
    let text = atom.text.trim_end_matches('-');
    let last = text.rfind('-').map_or(0, |hyphen| hyphen + 1);
    let (before, word) = text.split_at(last);
    if before.contains('"') {
        return None;
    }
    Some((before, word_search::search_forms(word)?))
}

/// One piece of a query, for a caller that has to match an entry again after
/// taking out what the reader may not see.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum QueryTerm {
    /// A word search keeps whole, with exactly the forms it accepts.
    Word(Vec<word_search::Form>),
    /// A word that could be Vietnamese, as typed. See [`vietnamese::finds_vietnamese`].
    Vietnamese(String),
    Text(String),
}

/// The pieces a query is searched by on this try.
pub fn query_terms(query: &str, retry: Option<Retry>) -> Vec<QueryTerm> {
    let mut terms = Vec::new();
    for atom in atoms(&normalize_compile_text(query)) {
        if leaves_out(retry, &atom.text) {
            continue;
        }
        if searched_as_word(&atom) && vietnamese::without_marks(&atom.text).is_some() {
            terms.push(QueryTerm::Vietnamese(atom.text));
            continue;
        }
        let (typed, followed) = match followed_word(&atom) {
            Some((before, forms)) => (before, Some(forms)),
            None => (atom.text.as_str(), None),
        };
        let prefix = !atom.quoted && typed.ends_with('*');
        let mut pieces = typed
            .split(|c: char| c.is_whitespace() || c == '-')
            .filter(|piece| is_indexable(piece))
            .peekable();
        while let Some(piece) = pieces.next() {
            terms.push(match word_search::search_forms(piece) {
                Some(mut forms) => {
                    forms.truncate(1);
                    forms[0].beginning = prefix && pieces.peek().is_none();
                    QueryTerm::Word(forms)
                }
                None => QueryTerm::Text(piece.to_owned()),
            });
        }
        terms.extend(followed.map(QueryTerm::Word));
    }
    terms
}

#[cfg(test)]
#[test]
fn query_terms_accept_only_the_forms_search_does() {
    let shown = |query: &str| -> Vec<(String, usize, bool)> {
        query_terms(query, None)
            .into_iter()
            .map(|term| match term {
                QueryTerm::Word(forms) => {
                    let longer = forms[0].beginning;
                    (forms[0].spelling.clone(), forms.len().min(2), longer)
                }
                QueryTerm::Vietnamese(text) => (text, 0, true),
                QueryTerm::Text(text) => (text, 0, false),
            })
            .collect()
    };
    let word = |word: &str, forms, longer| (word.to_owned(), forms, longer);
    assert_eq!(shown("ఇల్లు"), [word("ఇల్లు", 2, false)]);
    assert_eq!(
        shown("లడ్డు-ఇల్లు-"),
        [word("లడ్డు", 1, false), word("ఇల్లు", 2, false)]
    );
    assert_eq!(shown("\"ఇల్లు\""), [word("ఇల్లు", 1, false)]);
    assert_eq!(shown("ఇల్లు*"), [word("ఇల్లు", 1, true)]);
    assert_eq!(
        shown("\"लड़का घर\""),
        [word("लड़का", 1, false), word("घर", 1, false)]
    );
    assert_eq!(shown("लड़का"), [word("लड़का", 2, true)]);
    assert_eq!(
        shown("Zoomలో re-do ?"),
        [
            word("Zoomలో", 0, false),
            word("re", 0, false),
            word("do", 0, false)
        ]
    );
    assert_eq!(
        shown("Do Mai \"do\" do*"),
        [
            word("Do", 0, true),
            word("Mai", 0, true),
            word("do", 0, false),
            word("do*", 0, false)
        ]
    );
    assert_eq!(
        shown("Đỗ? đỗ-mai đỗ*"),
        [
            word("Đỗ?", 0, true),
            word("đỗ", 0, false),
            word("mai", 0, false),
            word("đỗ*", 0, false)
        ]
    );
}

fn quote_atom(atom: &Atom) -> String {
    let (body, suffix) = if !atom.quoted && atom.text.ends_with('*') {
        (&atom.text[..atom.text.len() - 1], "*")
    } else {
        (atom.text.as_str(), "")
    };
    format!("\"{}\"{suffix}", body.replace('"', "\"\""))
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum BatchimRule {
    Any,
    AnyBatchim,
    ClosedNotRieul,
    OpenOrRieul,
    OpenOnly,
}

impl BatchimRule {
    fn matches(self, last_syllable: char) -> bool {
        let Some(jong) = hangul_jongseong(last_syllable) else {
            return false;
        };
        match self {
            Self::Any => true,
            Self::AnyBatchim => jong != 0,
            Self::ClosedNotRieul => jong != 0 && jong != 8,
            Self::OpenOrRieul => jong == 0 || jong == 8,
            Self::OpenOnly => jong == 0,
        }
    }
}

fn is_hangul_syllable(ch: char) -> bool {
    matches!(ch, '\u{AC00}'..='\u{D7A3}')
}

fn hangul_jongseong(ch: char) -> Option<u32> {
    is_hangul_syllable(ch).then(|| (u32::from(ch) - 0xAC00) % 28)
}

// Ordered longest-first by character count; zero duplicates.
const KOREAN_PARTICLES: &[(&str, BatchimRule)] = &[
    // 4 syllables
    ("으로부터", BatchimRule::ClosedNotRieul),
    // 3 syllables
    ("에서는", BatchimRule::Any),
    ("에서도", BatchimRule::Any),
    ("에게서", BatchimRule::Any),
    ("한테서", BatchimRule::Any),
    ("까지는", BatchimRule::Any),
    ("님께서", BatchimRule::Any),
    ("입니다", BatchimRule::Any),
    ("들에게", BatchimRule::Any),
    ("으로는", BatchimRule::ClosedNotRieul),
    ("으로도", BatchimRule::ClosedNotRieul),
    ("이에요", BatchimRule::AnyBatchim),
    ("이었다", BatchimRule::AnyBatchim),
    ("이라도", BatchimRule::AnyBatchim),
    ("이라고", BatchimRule::AnyBatchim),
    ("로부터", BatchimRule::OpenOrRieul),
    // 2 syllables
    ("들이", BatchimRule::Any),
    ("들을", BatchimRule::Any),
    ("들은", BatchimRule::Any),
    ("들의", BatchimRule::Any),
    ("님이", BatchimRule::Any),
    ("님은", BatchimRule::Any),
    ("님께", BatchimRule::Any),
    ("님의", BatchimRule::Any),
    ("님을", BatchimRule::Any),
    ("님과", BatchimRule::Any),
    ("씨가", BatchimRule::Any),
    ("씨는", BatchimRule::Any),
    ("씨의", BatchimRule::Any),
    ("씨를", BatchimRule::Any),
    ("씨와", BatchimRule::Any),
    ("에서", BatchimRule::Any),
    ("에게", BatchimRule::Any),
    ("한테", BatchimRule::Any),
    ("께서", BatchimRule::Any),
    ("부터", BatchimRule::Any),
    ("까지", BatchimRule::Any),
    ("에는", BatchimRule::Any),
    ("에도", BatchimRule::Any),
    ("하고", BatchimRule::Any),
    ("처럼", BatchimRule::Any),
    ("보다", BatchimRule::Any),
    ("마다", BatchimRule::Any),
    ("조차", BatchimRule::Any),
    ("마저", BatchimRule::Any),
    ("밖에", BatchimRule::Any),
    ("이다", BatchimRule::Any),
    ("으로", BatchimRule::ClosedNotRieul),
    ("과의", BatchimRule::AnyBatchim),
    ("과는", BatchimRule::AnyBatchim),
    ("이나", BatchimRule::AnyBatchim),
    ("이랑", BatchimRule::AnyBatchim),
    ("이란", BatchimRule::AnyBatchim),
    ("이든", BatchimRule::AnyBatchim),
    ("이며", BatchimRule::AnyBatchim),
    ("이고", BatchimRule::AnyBatchim),
    ("로는", BatchimRule::OpenOrRieul),
    ("로도", BatchimRule::OpenOrRieul),
    ("와의", BatchimRule::OpenOnly),
    ("와는", BatchimRule::OpenOnly),
    ("라도", BatchimRule::OpenOnly),
    ("라고", BatchimRule::OpenOnly),
    ("예요", BatchimRule::OpenOnly),
    ("였다", BatchimRule::OpenOnly),
    // 1 syllable
    ("의", BatchimRule::Any),
    ("에", BatchimRule::Any),
    ("도", BatchimRule::Any),
    ("만", BatchimRule::Any),
    ("께", BatchimRule::Any),
    ("님", BatchimRule::Any),
    ("씨", BatchimRule::Any),
    ("은", BatchimRule::AnyBatchim),
    ("이", BatchimRule::AnyBatchim),
    ("을", BatchimRule::AnyBatchim),
    ("과", BatchimRule::AnyBatchim),
    ("로", BatchimRule::OpenOrRieul),
    ("는", BatchimRule::OpenOnly),
    ("가", BatchimRule::OpenOnly),
    ("를", BatchimRule::OpenOnly),
    ("와", BatchimRule::OpenOnly),
    ("나", BatchimRule::OpenOnly),
    ("랑", BatchimRule::OpenOnly),
    ("란", BatchimRule::OpenOnly),
];

/// Return the trimmed pure-Hangul syllable core of an atom, if the entire
/// alphanumeric content consists of precomposed Hangul syllables.
pub(crate) fn korean_atom_core(text: &str) -> Option<&str> {
    let core = text.trim_matches(|c: char| !c.is_alphanumeric());
    (!core.is_empty() && core.chars().all(is_hangul_syllable)).then_some(core)
}

fn strip_korean_particle(core: &str) -> &str {
    for &(particle, rule) in KOREAN_PARTICLES {
        let Some(stem) = core.strip_suffix(particle) else {
            continue;
        };
        if stem.chars().count() < 2 {
            continue;
        }
        let Some(last) = stem.chars().last() else {
            continue;
        };
        if rule.matches(last) {
            return stem;
        }
        // Never split `으-` off a rejected `ClosedNotRieul` particle into a
        // dangling `'으'` via `OpenOrRieul` (`로`). Other failed rules still
        // fall through so genuine outer particles strip (e.g. `피부과의` -> `피부과`).
        if rule == BatchimRule::ClosedNotRieul {
            return core;
        }
    }
    core
}

fn korean_atom_expression(atom: &Atom) -> Option<String> {
    if atom.quoted || atom.text.ends_with('*') {
        return None;
    }
    let core = korean_atom_core(&atom.text)?;
    let stem = strip_korean_particle(core);
    let stem_chars = stem.chars().count();
    if stem_chars >= 2 {
        return Some(format!("\"{stem}\"*"));
    }
    let syllable = stem.chars().next()?;
    let mut forms = Vec::new();
    forms.push(format!("\"{stem}\""));
    for &(particle, rule) in KOREAN_PARTICLES {
        if rule.matches(syllable) {
            forms.push(format!("\"{stem}{particle}\""));
        }
    }
    Some(format!("({})", forms.join(" OR ")))
}

/// Highlight stem for an unquoted, non-prefix pure-Hangul search term.
pub fn korean_highlight_stem(term: &str) -> Option<&str> {
    let core = korean_atom_core(term)?;
    Some(strip_korean_particle(core))
}

/// Whether `suffix` is a valid Korean particle for `stem` (used to highlight
/// 1-syllable Korean terms without matching unrelated longer words).
pub fn korean_particle_matches(stem: &str, suffix: &str) -> bool {
    let Some(last) = stem.chars().last() else {
        return false;
    };
    KOREAN_PARTICLES
        .iter()
        .any(|&(particle, rule)| particle == suffix && rule.matches(last))
}

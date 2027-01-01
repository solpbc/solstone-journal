// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use solstone_core_entity_matching::{
    normalize_resolution_query, strip_polite_honorific_normalized,
};
use solstone_core_indexer_store::word_search;
use unicode_normalization::UnicodeNormalization;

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

/// One way an entry can write a searched term.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Spelling {
    pub(crate) text: String,
    /// Whether the entry's word may go on after it.
    pub(crate) beginning: bool,
}

impl Spelling {
    fn whole(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            beginning: false,
        }
    }
}

/// One searched term and every way an entry can write it. The index is asked
/// for these, and what it finds is marked and compared by them, so a script's
/// rules are written once, in [`Term::of`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Term {
    /// The term without the punctuation around it, unless it was quoted.
    pub(crate) typed: String,
    pub(crate) spellings: Vec<Spelling>,
    /// The part of a match that is the term, when what follows is grammar.
    pub(crate) stem: Option<String>,
    /// Whether the query lists the spellings in parentheses.
    listed: bool,
}

impl Term {
    fn of(atom: &Atom) -> Self {
        number_term(atom)
            .or_else(|| korean_term(atom))
            .or_else(|| whole_word_term(atom))
            .or_else(|| unmarked_term(atom))
            .or_else(|| honorific_term(atom))
            .unwrap_or_else(|| Self::as_typed(atom))
    }

    /// A term in a name. The name may be stored without the marks it was typed
    /// with, so it stands for that spelling too.
    fn of_name(atom: &Atom) -> Self {
        if atom.text.contains(word_search::is_arabic) {
            return Self::as_typed(atom);
        }
        let mut term = Self::of(atom);
        if searched_as_word(atom)
            && let Some(plain) = vietnamese::marked_syllable(&atom.text)
        {
            term.listed = true;
            term.spellings.extend(
                vietnamese::spellings(&plain)
                    .into_iter()
                    .map(Spelling::whole),
            );
        }
        term
    }

    fn as_typed(atom: &Atom) -> Self {
        let beginning = !atom.quoted && atom.text.ends_with('*');
        let text = atom.text.strip_suffix('*').filter(|_| beginning);
        Self {
            typed: typed(atom),
            spellings: vec![Spelling {
                text: text.unwrap_or(&atom.text).to_owned(),
                beginning,
            }],
            stem: None,
            listed: false,
        }
    }

    fn any_of(atom: &Atom, spellings: Vec<Spelling>) -> Self {
        Self {
            typed: typed(atom),
            spellings,
            stem: None,
            listed: true,
        }
    }

    pub(crate) fn expression(&self) -> String {
        let spelled = self
            .spellings
            .iter()
            .map(|Spelling { text, beginning }| {
                let end = if *beginning { "*" } else { "" };
                format!("\"{}\"{end}", text.replace('"', "\"\""))
            })
            .collect::<Vec<_>>()
            .join(" OR ");
        if self.listed {
            format!("({spelled})")
        } else {
            spelled
        }
    }
}

fn typed(atom: &Atom) -> String {
    const SENTENCE: &[char] = &[
        '"', '*', '.', ',', ';', ':', '!', '?', '(', ')', '[', ']', '\'', '\u{2018}', '\u{2019}',
        '\u{201c}', '\u{201d}', '\u{2026}', '\u{3001}', '\u{3002}', '\u{ff01}', '\u{ff0c}',
        '\u{ff1f}', '\u{0964}',
    ];
    if atom.quoted {
        atom.text.trim().to_owned()
    } else {
        atom.text.trim_matches(SENTENCE).to_owned()
    }
}

enum Part {
    Operator(Operator),
    Term(Term),
}

// Keep digit identity in other languages, even when a row also has Arabic.
// In Arabic searches include both keyboards, including grouped numbers.
fn search_term(atom: &Atom, arabic: bool) -> Term {
    let mut term = Term::of(atom);
    if arabic
        && !atom.text.ends_with('*')
        && atom
            .text
            .contains(|c: char| c.is_ascii_digit() || ('٠'..='٩').contains(&c))
    {
        let count = term.spellings.len();
        for i in 0..count {
            let text = &term.spellings[i].text;
            let other = if text.contains(['٠', '١', '٢', '٣', '٤', '٥', '٦', '٧', '٨', '٩'])
            {
                western_digits(text)
            } else {
                text.chars()
                    .map(|c| {
                        if c.is_ascii_digit() {
                            char::from_u32('٠' as u32 + c as u32 - '0' as u32).unwrap()
                        } else {
                            c
                        }
                    })
                    .collect()
            };
            let spelling = Spelling::whole(other);
            if !term.spellings.contains(&spelling) {
                term.spellings.push(spelling);
                term.listed = true;
            }
        }
    }
    term
}

fn western_digits(text: &str) -> String {
    text.chars()
        .map(|c| {
            if ('٠'..='٩').contains(&c) {
                char::from(b'0' + (c as u32 - '٠' as u32) as u8)
            } else {
                c
            }
        })
        .collect()
}

fn parts(text: &str) -> Vec<Part> {
    let atoms = searched_atoms(&normalize_compile_text(text));
    let arabic = text.contains(word_search::is_arabic);
    (0..atoms.len())
        .filter_map(|index| match operator_at(&atoms, index) {
            Some(operator) => Some(Part::Operator(operator)),
            None => is_indexable(&atoms[index].text)
                .then(|| Part::Term(search_term(&atoms[index], arabic))),
        })
        .collect()
}

pub(super) fn compile_expression(text: &str) -> Option<String> {
    expression(parts(text))
}

/// Keep positive operators intact when looking up activities that might
/// lose an excluded term. Quoted "NOT" is an ordinary term.
pub(super) fn without_exclusions(text: &str) -> Option<String> {
    let mut skip = false;
    let kept = parts(text).into_iter().filter(|part| {
        if matches!(part, Part::Operator(Operator::Not)) {
            skip = true;
            return false;
        }
        !std::mem::take(&mut skip)
    });
    expression(kept)
}

fn expression(parts: impl IntoIterator<Item = Part>) -> Option<String> {
    let mut output = String::new();
    let mut previous_was_term = false;
    let mut has_term = false;
    for part in parts {
        match part {
            Part::Operator(operator) => {
                if !output.is_empty() {
                    output.push(' ');
                }
                output.push_str(operator.as_str());
                previous_was_term = false;
            }
            Part::Term(term) => {
                if previous_was_term {
                    output.push_str(" AND ");
                } else if !output.is_empty() {
                    output.push(' ');
                }
                output.push_str(&term.expression());
                previous_was_term = true;
                has_term = true;
            }
        }
    }
    has_term.then_some(output)
}

/// The terms a query looks for: all but the ones after `NOT`.
pub(crate) fn wanted_terms(text: &str) -> Vec<Term> {
    let mut unwanted = false;
    let mut wanted = Vec::new();
    for part in parts(text) {
        match part {
            Part::Operator(operator) => unwanted = operator == Operator::Not,
            Part::Term(term) => {
                if !std::mem::take(&mut unwanted) {
                    wanted.push(term);
                }
            }
        }
    }
    wanted
}

/// The terms of a name, which has no operators or dates in it.
pub(crate) fn name_terms(name: &str) -> Vec<Term> {
    searched_atoms(&normalize_compile_text(name))
        .iter()
        .filter(|atom| is_indexable(&atom.text))
        .map(Term::of_name)
        .collect()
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
        Term::as_typed(atom).expression()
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
    let atoms = searched_atoms(&normalized);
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

/// The atoms of a search, without an honorific typed apart from its name
/// (田中 さん, 김민수 씨).
fn searched_atoms(text: &str) -> Vec<Atom> {
    let mut kept: Vec<Atom> = Vec::new();
    for atom in atoms(text) {
        if !kept.last().is_some_and(|name| is_honorific_of(&atom, name)) {
            kept.push(atom);
        }
    }
    kept
}

fn is_honorific_of(atom: &Atom, name: &Atom) -> bool {
    if atom.text.is_ascii()
        || !searched_as_word(atom)
        || !searched_as_word(name)
        || matches!(name.text.as_str(), "AND" | "OR" | "NOT")
    {
        return false;
    }
    let name = normalize_resolution_query(&typed(name));
    let honorific = normalize_resolution_query(&typed(atom));
    !honorific.is_empty()
        && strip_polite_honorific_normalized(&format!("{name}{honorific}")) == Some(name.as_str())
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
fn number_term(atom: &Atom) -> Option<Term> {
    if !searched_as_word(atom) {
        return None;
    }
    let typed = atom.text.trim_matches(|c: char| !c.is_alphanumeric());
    let core = western_digits(&word_search::ascii_digits(typed));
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
    let spellings = spellings.into_iter().map(Spelling::whole).collect();
    Some(Term::any_of(atom, spellings))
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
/// both kinds of digits. Only the last part of a joined word (माता-पिता) takes
/// endings.
fn whole_word_term(atom: &Atom) -> Option<Term> {
    if !searched_as_word(atom) {
        return None;
    }
    let text = atom.text.trim_end_matches('-');
    let last = text.rfind('-').map_or(0, |hyphen| hyphen + 1);
    let (before, word) = text.split_at(last);
    if before.contains('"') {
        return None;
    }
    let spellings = word_search::search_forms(word)?
        .into_iter()
        .map(|form| Spelling {
            text: format!("{before}{}", form.spelling),
            beginning: form.beginning,
        })
        .collect();
    Some(Term::any_of(atom, spellings))
}

/// A word typed without marks, with the Vietnamese words it could stand for.
fn unmarked_term(atom: &Atom) -> Option<Term> {
    if !searched_as_word(atom) {
        return None;
    }
    let spelled = vietnamese::spellings(&vietnamese::unmarked_syllable(&atom.text)?);
    (spelled.len() > 1)
        .then(|| Term::any_of(atom, spelled.into_iter().map(Spelling::whole).collect()))
}

/// A name with an honorific, as typed and without it (田中さん, 田中).
fn honorific_term(atom: &Atom) -> Option<Term> {
    if atom.text.is_ascii() || !searched_as_word(atom) {
        return None;
    }
    let typed = typed(atom);
    let normal = normalize_resolution_query(&typed);
    let name = strip_polite_honorific_normalized(&normal)?;
    let spellings = [typed.as_str(), name].map(Spelling::whole).to_vec();
    Some(Term::any_of(atom, spellings))
}

/// A quoted term or one ending in `*` is searched as typed.
fn searched_as_word(atom: &Atom) -> bool {
    !atom.quoted && !atom.text.ends_with('*')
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

fn korean_term(atom: &Atom) -> Option<Term> {
    if !searched_as_word(atom) {
        return None;
    }
    let stem = strip_korean_particle(korean_atom_core(&atom.text)?);
    let mut spellings = vec![Spelling {
        text: stem.to_owned(),
        beginning: stem.chars().count() >= 2,
    }];
    let listed = !spellings[0].beginning;
    if listed {
        let syllable = stem.chars().next()?;
        spellings.extend(
            KOREAN_PARTICLES
                .iter()
                .filter(|(_, rule)| rule.matches(syllable))
                .map(|(particle, _)| Spelling::whole(format!("{stem}{particle}"))),
        );
    }
    Some(Term {
        typed: typed(atom),
        spellings,
        stem: Some(stem.to_owned()),
        listed,
    })
}

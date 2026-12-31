// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::BTreeSet;

use jiff::civil::Date;
use rusqlite::{Connection, params};

use crate::{
    CompileOutcome, EffectiveDateConstraint, PredicateInput, QueryPredicate, compile_query,
};

const REFERENCE_DATE: &str = "2026-08-06";
const CREATE_CHUNKS: &str = "\
CREATE VIRTUAL TABLE IF NOT EXISTS chunks USING fts5(
content,
path UNINDEXED,
day UNINDEXED,
facet UNINDEXED,
agent UNINDEXED,
stream UNINDEXED,
idx UNINDEXED,
time_bucket UNINDEXED
)";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Disposition {
    MatchesReference,
    Accepted,
    Defect,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct NativeOutput {
    expression: &'static str,
    compiled_day_from: Option<&'static str>,
    compiled_day_to: Option<&'static str>,
    remaining_text: &'static str,
    temporal_day_from: Option<&'static str>,
    temporal_day_to: Option<&'static str>,
}

#[derive(Debug, Eq, PartialEq)]
struct ActualOutput {
    expression: String,
    compiled_day_from: Option<String>,
    compiled_day_to: Option<String>,
    remaining_text: String,
    temporal_day_from: Option<String>,
    temporal_day_to: Option<String>,
}

impl NativeOutput {
    fn to_actual(self) -> ActualOutput {
        ActualOutput {
            expression: self.expression.to_string(),
            compiled_day_from: self.compiled_day_from.map(str::to_string),
            compiled_day_to: self.compiled_day_to.map(str::to_string),
            remaining_text: self.remaining_text.to_string(),
            temporal_day_from: self.temporal_day_from.map(str::to_string),
            temporal_day_to: self.temporal_day_to.map(str::to_string),
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct LedgerEntry {
    case: &'static str,
    disposition: Disposition,
    native: NativeOutput,
    reason: &'static str,
}

macro_rules! entry {
    ($case:literal, $disposition:ident, $expression:literal, $remaining:literal, $from:expr, $to:expr, $reason:literal) => {
        LedgerEntry {
            case: $case,
            disposition: Disposition::$disposition,
            native: NativeOutput {
                expression: $expression,
                compiled_day_from: $from,
                compiled_day_to: $to,
                remaining_text: $remaining,
                temporal_day_from: $from,
                temporal_day_to: $to,
            },
            reason: $reason,
        }
    };
}

/// Unlike the sparse content-family divergence table, this ledger deliberately
/// records every frozen corpus case. It is the one-to-one decision record for
/// a compiler whose intended output changes in many, but not all, cases.
const LEDGER: &[LedgerEntry] = &[
    entry!(
        "empty",
        MatchesReference,
        "",
        "",
        None,
        None,
        "empty input remains expression-free"
    ),
    entry!(
        "whitespace_only",
        MatchesReference,
        "",
        "   ",
        None,
        None,
        "whitespace input remains expression-free"
    ),
    entry!(
        "interior_whitespace_run",
        Accepted,
        "\"alpha\" AND \"beta\"",
        "alpha     beta",
        None,
        None,
        "explicit AND replaces the reference NEAR branch"
    ),
    entry!(
        "leading_trailing_whitespace",
        Accepted,
        "\"alpha\" AND \"beta\"",
        "  alpha beta  ",
        None,
        None,
        "explicit AND replaces the reference NEAR branch"
    ),
    entry!(
        "single_term",
        Accepted,
        "\"standup\"",
        "standup",
        None,
        None,
        "uniform one-token phrase quoting is intentional"
    ),
    entry!(
        "two_terms",
        Accepted,
        "\"weekly\" AND \"meeting\"",
        "weekly meeting",
        None,
        None,
        "D12 removes NEAR; measured on 20 invented multi-word queries, match set identical 20/20, top-10 ordering identical 18/20"
    ),
    entry!(
        "four_terms",
        Accepted,
        "\"quarterly\" AND \"planning\" AND \"review\" AND \"notes\"",
        "quarterly planning review notes",
        None,
        None,
        "D12 removes NEAR in favor of explicit conjunction"
    ),
    entry!(
        "mixed_case_terms",
        Accepted,
        "\"Weekly\" AND \"Meeting\"",
        "Weekly Meeting",
        None,
        None,
        "uniform phrase quoting and explicit conjunction"
    ),
    entry!(
        "operator_or",
        Accepted,
        "\"standup\" OR \"retro\"",
        "standup OR retro",
        None,
        None,
        "valid OR is retained while operands are uniformly quoted"
    ),
    entry!(
        "operator_and",
        Accepted,
        "\"standup\" AND \"retro\"",
        "standup AND retro",
        None,
        None,
        "valid AND is retained while operands are uniformly quoted"
    ),
    entry!(
        "operator_not",
        Accepted,
        "\"standup\" NOT \"retro\"",
        "standup NOT retro",
        None,
        None,
        "valid binary NOT is retained while operands are uniformly quoted"
    ),
    entry!(
        "operator_or_three",
        Accepted,
        "\"alpha\" OR \"beta\" OR \"gamma\"",
        "alpha OR beta OR gamma",
        None,
        None,
        "valid OR operators are retained while operands are uniformly quoted"
    ),
    entry!(
        "lowercase_and_is_a_word",
        Accepted,
        "\"salt\" AND \"and\" AND \"pepper\"",
        "salt and pepper",
        None,
        None,
        "lowercase operator-shaped text remains a literal term"
    ),
    entry!(
        "lowercase_or_is_a_word",
        Accepted,
        "\"this\" AND \"or\" AND (\"that\" OR \"thắt\" OR \"thặt\" OR \"thất\" OR \"thật\")",
        "this or that",
        None,
        None,
        "lowercase operator-shaped text remains a literal term"
    ),
    entry!(
        "balanced_quoted_phrase",
        MatchesReference,
        "\"release train\"",
        "\"release train\"",
        None,
        None,
        "single user phrase is already canonical"
    ),
    entry!(
        "quoted_phrase_plus_term",
        Accepted,
        "\"release train\" AND \"schedule\"",
        "\"release train\" schedule",
        None,
        None,
        "quoted spans no longer bypass uniform atom processing"
    ),
    entry!(
        "unterminated_quote",
        Accepted,
        "\"release train\"",
        "\"release train",
        None,
        None,
        "atomization closes the unterminated phrase at end-of-input; temporal extraction remains unquoted and unchanged"
    ),
    entry!(
        "quote_inside_terms",
        Accepted,
        "(\"say\" OR \"sắy\" OR \"sặy\" OR \"sấy\" OR \"sậy\" OR \"sằy\" OR \"sẳy\" OR \"sẵy\" OR \"sầy\" OR \"sẩy\" OR \"sẫy\") AND \"hi\" AND \"now\"",
        "say \"hi\" now",
        None,
        None,
        "quoted spans no longer bypass uniform atom processing"
    ),
    entry!(
        "two_quoted_phrases",
        Accepted,
        "\"alpha beta\" AND \"gamma delta\"",
        "\"alpha beta\" \"gamma delta\"",
        None,
        None,
        "explicit AND replaces implicit FTS adjacency"
    ),
    entry!(
        "apostrophe_proper_noun",
        MatchesReference,
        "\"O'Brien\"",
        "O'Brien",
        None,
        None,
        "reference already phrase quotes apostrophes"
    ),
    entry!(
        "apostrophe_contraction",
        MatchesReference,
        "\"it's\"",
        "it's",
        None,
        None,
        "reference already phrase quotes apostrophes"
    ),
    entry!(
        "apostrophe_with_wildcard",
        MatchesReference,
        "\"O'Bri\"*",
        "O'Bri*",
        None,
        None,
        "reference already preserves the terminal wildcard"
    ),
    entry!(
        "trailing_wildcard",
        Accepted,
        "\"plan\"*",
        "plan*",
        None,
        None,
        "uniform phrase quoting retains prefix syntax"
    ),
    entry!(
        "short_trailing_wildcard",
        Accepted,
        "\"a\"*",
        "a*",
        None,
        None,
        "uniform phrase quoting retains prefix syntax"
    ),
    entry!(
        "wildcard_inside_quotes",
        MatchesReference,
        "\"plan*\"",
        "\"plan*\"",
        None,
        None,
        "user-quoted wildcard remains literal"
    ),
    entry!(
        "wildcard_midword",
        Accepted,
        "\"pl*an\"",
        "pl*an",
        None,
        None,
        "uniform phrase quoting preserves a buried wildcard literally"
    ),
    entry!(
        "accented_latin_jose",
        Accepted,
        "\"José\"",
        "José",
        None,
        None,
        "D1 preserves accented Latin instead of deleting the accent"
    ),
    entry!(
        "accented_latin_cafe",
        Accepted,
        "\"café\"",
        "café",
        None,
        None,
        "D1 preserves accented Latin instead of deleting the accent"
    ),
    entry!(
        "accented_latin_phrase",
        Accepted,
        "\"José\" AND \"café\" AND \"meeting\"",
        "José café meeting",
        None,
        None,
        "D1 preserves accented terms and D12 uses explicit conjunction"
    ),
    entry!(
        "umlaut",
        Accepted,
        "\"Müller\"",
        "Müller",
        None,
        None,
        "D1 preserves non-ASCII letters"
    ),
    entry!(
        "cedilla",
        Accepted,
        "\"façade\"",
        "façade",
        None,
        None,
        "D1 preserves non-ASCII letters"
    ),
    entry!(
        "greek",
        Accepted,
        "\"Αθήνα\"",
        "Αθήνα",
        None,
        None,
        "D1 preserves non-ASCII letters"
    ),
    entry!(
        "cyrillic",
        Accepted,
        "\"Москва\"",
        "Москва",
        None,
        None,
        "D1 preserves non-ASCII letters"
    ),
    entry!(
        "cjk_han",
        Accepted,
        "\"会議\"",
        "会議",
        None,
        None,
        "D1 preserves a CJK token instead of deleting it"
    ),
    entry!(
        "cjk_subrun",
        Accepted,
        "\"日本語\"",
        "日本語",
        None,
        None,
        "D1 preserves the Han query text; whole-word recall inside Chinese runs is exercised through the journal index"
    ),
    entry!(
        "cjk_kana",
        Accepted,
        "\"ミーティング\"",
        "ミーティング",
        None,
        None,
        "D1 preserves a Kana token instead of deleting it"
    ),
    entry!(
        "hangul",
        Accepted,
        "\"회의\"*",
        "회의",
        None,
        None,
        "D1 preserves a Hangul token and adds prefix matching so Korean words match particle-bearing forms"
    ),
    entry!(
        "arabic",
        Accepted,
        "\"اجتماع\"",
        "اجتماع",
        None,
        None,
        "D1 preserves an Arabic token instead of deleting it"
    ),
    entry!(
        "hebrew",
        Accepted,
        "\"פגישה\"",
        "פגישה",
        None,
        None,
        "D1 preserves a Hebrew token instead of deleting it"
    ),
    entry!(
        "devanagari",
        Accepted,
        "(\"बैठक\"*)",
        "बैठक",
        None,
        None,
        "D1 preserves a Devanagari token and matches the endings attached to it"
    ),
    entry!(
        "emoji",
        Accepted,
        "\"meeting\"",
        "meeting 📅",
        None,
        None,
        "the mixed query retains its indexable word and drops only the emoji symbol"
    ),
    entry!(
        "mixed_script",
        Accepted,
        "\"meeting\" AND \"会議\" AND \"réunion\"",
        "meeting 会議 réunion",
        None,
        None,
        "D1 preserves every indexable script and D12 uses explicit conjunction"
    ),
    entry!(
        "nfc_composed",
        Accepted,
        "\"café\"",
        "café",
        None,
        None,
        "D1 retains composed Unicode input"
    ),
    entry!(
        "nfd_decomposed",
        Accepted,
        "\"café\"",
        "cafe\u{301}",
        None,
        None,
        "NFC normalization gives decomposed Unicode the same searchable atom"
    ),
    entry!(
        "email_address",
        Accepted,
        "\"someone@example.com\"",
        "someone@example.com",
        None,
        None,
        "one punctuation-preserving phrase intentionally narrows recall from reference fragments"
    ),
    entry!(
        "domain",
        Accepted,
        "\"example.com\"",
        "example.com",
        None,
        None,
        "one punctuation-preserving phrase intentionally narrows recall from reference fragments"
    ),
    entry!(
        "posix_path",
        Accepted,
        "\"notes/2026/plan.md\"",
        "notes/2026/plan.md",
        None,
        None,
        "one punctuation-preserving phrase intentionally narrows recall from reference fragments"
    ),
    entry!(
        "windows_path",
        Accepted,
        "\"notes\\2026\\plan.md\"",
        "notes\\2026\\plan.md",
        None,
        None,
        "one punctuation-preserving phrase intentionally narrows recall from reference fragments"
    ),
    entry!(
        "hyphenated_compound",
        Accepted,
        "\"follow-up\"",
        "follow-up",
        None,
        None,
        "one punctuation-preserving phrase intentionally narrows recall from reference fragments"
    ),
    entry!(
        "underscored_identifier",
        Accepted,
        "\"weekly_reflection\"",
        "weekly_reflection",
        None,
        None,
        "one punctuation-preserving phrase intentionally narrows recall from reference fragments"
    ),
    entry!(
        "dotted_version",
        Accepted,
        "\"version\" AND \"1.0.22\"",
        "version 1.0.22",
        None,
        None,
        "the dotted version remains one atom, intentionally narrowing recall from fragments"
    ),
    entry!(
        "url",
        Accepted,
        "\"https://example.com/notes\"",
        "https://example.com/notes",
        None,
        None,
        "one punctuation-preserving phrase intentionally narrows recall from reference fragments"
    ),
    entry!(
        "parenthesised",
        Accepted,
        "\"planning\" AND \"(draft)\"",
        "planning (draft)",
        None,
        None,
        "the parenthesised atom is preserved rather than split into fragments"
    ),
    entry!(
        "colon_separated",
        Accepted,
        "\"note:draft\"",
        "note:draft",
        None,
        None,
        "one punctuation-preserving phrase intentionally narrows recall from reference fragments"
    ),
    entry!(
        "tab_separated",
        Accepted,
        "\"alpha\" AND \"beta\"",
        "alpha\tbeta",
        None,
        None,
        "whitespace atomization uses explicit conjunction"
    ),
    entry!(
        "newline_separated",
        Accepted,
        "\"alpha\" AND \"beta\"",
        "alpha\nbeta",
        None,
        None,
        "whitespace atomization uses explicit conjunction"
    ),
    entry!(
        "null_byte",
        Accepted,
        "\"alpha\" AND \"beta\"",
        "alpha\0beta",
        None,
        None,
        "control normalization reaches whitespace atomization, which uses explicit conjunction"
    ),
    entry!(
        "bell_character",
        Accepted,
        "\"alpha\" AND \"beta\"",
        "alpha\u{7}beta",
        None,
        None,
        "control normalization reaches whitespace atomization, which uses explicit conjunction"
    ),
    entry!(
        "temporal_yesterday",
        MatchesReference,
        "",
        "",
        Some("20260805"),
        Some("20260805"),
        "pure temporal query remains filters-only"
    ),
    entry!(
        "temporal_today",
        MatchesReference,
        "",
        "",
        Some("20260806"),
        Some("20260806"),
        "pure temporal query remains filters-only"
    ),
    entry!(
        "temporal_last_week",
        Accepted,
        "",
        "",
        Some("20260726"),
        Some("20260801"),
        "pure temporal query remains filters-only; a week runs from Sunday to Saturday"
    ),
    entry!(
        "temporal_this_week",
        Accepted,
        "",
        "",
        Some("20260802"),
        Some("20260808"),
        "pure temporal query remains filters-only; a week runs from Sunday to Saturday"
    ),
    entry!(
        "temporal_last_month",
        MatchesReference,
        "",
        "",
        Some("20260701"),
        Some("20260731"),
        "pure temporal query remains filters-only"
    ),
    entry!(
        "temporal_this_month",
        MatchesReference,
        "",
        "",
        Some("20260801"),
        Some("20260831"),
        "pure temporal query remains filters-only"
    ),
    entry!(
        "temporal_weekend_over",
        MatchesReference,
        "",
        "",
        Some("20260801"),
        Some("20260802"),
        "pure temporal query remains filters-only"
    ),
    entry!(
        "temporal_weekend_on",
        MatchesReference,
        "",
        "",
        Some("20260801"),
        Some("20260802"),
        "pure temporal query remains filters-only"
    ),
    entry!(
        "temporal_last_monday",
        MatchesReference,
        "",
        "",
        Some("20260803"),
        Some("20260803"),
        "pure temporal query remains filters-only"
    ),
    entry!(
        "temporal_last_sunday",
        MatchesReference,
        "",
        "",
        Some("20260802"),
        Some("20260802"),
        "pure temporal query remains filters-only"
    ),
    entry!(
        "temporal_last_friday_mixed_case",
        MatchesReference,
        "",
        "",
        Some("20260731"),
        Some("20260731"),
        "pure temporal query remains filters-only"
    ),
    entry!(
        "temporal_with_terms",
        Accepted,
        "\"standup\" AND \"notes\" AND \"from\"",
        "standup notes from",
        Some("20260805"),
        Some("20260805"),
        "temporal extraction matches reference; remaining atoms use explicit conjunction"
    ),
    entry!(
        "temporal_leading",
        Accepted,
        "\"standup\" AND \"notes\"",
        "standup notes",
        Some("20260805"),
        Some("20260805"),
        "temporal extraction matches reference; remaining atoms use explicit conjunction"
    ),
    entry!(
        "temporal_quoted_is_literal",
        Accepted,
        "\"yesterday\" AND \"standup\"",
        "\"yesterday\" standup",
        None,
        None,
        "quoted temporal text remains literal and atoms are explicit"
    ),
    entry!(
        "temporal_two_phrases",
        Accepted,
        "\"and\" AND \"last\" AND \"week\"",
        "and last week",
        Some("20260805"),
        Some("20260805"),
        "only the earliest temporal phrase is removed; remaining atoms use explicit conjunction"
    ),
    entry!(
        "temporal_inside_longer_phrase",
        Accepted,
        "\"notes\" AND \"from\" AND \"about\" AND \"planning\"",
        "notes from about planning",
        Some("20260803"),
        Some("20260803"),
        "last weekday resolution matches reference; remaining atoms use explicit conjunction"
    ),
    entry!(
        "temporal_with_quoted_phrase",
        Accepted,
        "\"release train\"",
        "\"release train\"",
        Some("20260726"),
        Some("20260801"),
        "single quoted residual phrase is already canonical; a week runs from Sunday to Saturday"
    ),
    entry!(
        "operator_after_quote",
        Accepted,
        "\"release train\" OR \"standup\"",
        "\"release train\" OR standup",
        None,
        None,
        "valid OR is retained while the unquoted operand is uniformly quoted"
    ),
    entry!(
        "or_binds_looser_than_implicit_and",
        Accepted,
        "\"alpha\" OR \"beta\" AND \"gamma\"",
        "alpha OR beta gamma",
        None,
        None,
        "explicit conjunction replaces implicit adjacency"
    ),
    entry!(
        "stopword_heavy",
        Accepted,
        "\"what\" AND \"did\" AND \"i\" AND (\"do\" OR \"đo\" OR \"dố\" OR \"dộ\" OR \"dớ\" OR \"dợ\" OR \"dồ\" OR \"dổ\" OR \"dỗ\" OR \"dờ\" OR \"dở\" OR \"dỡ\" OR \"đố\" OR \"độ\" OR \"đớ\" OR \"đợ\" OR \"đồ\" OR \"đổ\" OR \"đỗ\" OR \"đờ\" OR \"đở\" OR \"đỡ\") AND \"about\" AND (\"the\" OR \"thế\" OR \"thệ\" OR \"thề\" OR \"thể\" OR \"thễ\") AND \"meeting\"",
        "what did i do about the meeting",
        None,
        None,
        "relaxation stopwords are out of scope; compilation uses explicit conjunction"
    ),
    entry!(
        "single_stopword",
        Accepted,
        "(\"the\" OR \"thế\" OR \"thệ\" OR \"thề\" OR \"thể\" OR \"thễ\")",
        "the",
        None,
        None,
        "uniform one-token phrase quoting is intentional"
    ),
];

fn sunday() -> jiff::civil::Weekday {
    jiff::civil::Weekday::Sunday
}

#[test]
fn relative_weeks_cross_years_without_changing_weekdays_weekends_or_quotes() {
    use jiff::civil::Weekday::*;
    let reference = jiff::civil::date(2027, 1, 3);
    for (first, start, end, prior) in [
        (Sunday, "20270103", "20270109", "20261227"),
        (Monday, "20261228", "20270103", "20261221"),
        (Friday, "20270101", "20270107", "20261225"),
        (Saturday, "20270102", "20270108", "20261226"),
    ] {
        let range = |query| compile_query(query, reference, || first).temporal;
        let this = range("meeting this week");
        assert_eq!(this.day_from.as_deref(), Some(start));
        assert_eq!(this.day_to.as_deref(), Some(end));
        assert_eq!(range("last week").day_from.as_deref(), Some(prior));
        assert_eq!(range("last sunday").day_from.as_deref(), Some("20261227"));
        let weekend = range("on the weekend");
        assert_eq!(weekend.day_from.as_deref(), Some("20270102"));
        assert_eq!(weekend.day_to.as_deref(), Some("20270103"));
        assert_eq!(range(r#""this week""#).day_from, None);
    }
}

fn reference_date() -> Date {
    Date::strptime("%Y-%m-%d", REFERENCE_DATE).expect("reference date parses")
}

fn expression(compiled: &CompileOutcome) -> &str {
    match compiled {
        CompileOutcome::Compiled { expression } => expression,
        CompileOutcome::NoInput
        | CompileOutcome::FiltersOnly
        | CompileOutcome::NoTokenizableTerm => "",
    }
}

fn actual_output(input: &str) -> (crate::QueryCompilation, ActualOutput) {
    let compiled = compile_query(input, reference_date(), sunday);
    let output = ActualOutput {
        expression: expression(&compiled.outcome).to_string(),
        compiled_day_from: compiled.temporal.day_from.clone(),
        compiled_day_to: compiled.temporal.day_to.clone(),
        remaining_text: compiled.temporal.remaining_text.clone(),
        temporal_day_from: compiled.temporal.day_from.clone(),
        temporal_day_to: compiled.temporal.day_to.clone(),
    };
    (compiled, output)
}

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../../../fixtures/query_compiler_cases.json"))
        .expect("query compiler fixture parses")
}

fn reference_output(case: &serde_json::Value) -> ActualOutput {
    ActualOutput {
        expression: case["compiled"]["expression"]
            .as_str()
            .expect("expression")
            .to_string(),
        compiled_day_from: case["compiled"]["day_from"].as_str().map(str::to_string),
        compiled_day_to: case["compiled"]["day_to"].as_str().map(str::to_string),
        remaining_text: case["temporal"]["remaining_text"]
            .as_str()
            .expect("remaining")
            .to_string(),
        temporal_day_from: case["temporal"]["day_from"].as_str().map(str::to_string),
        temporal_day_to: case["temporal"]["day_to"].as_str().map(str::to_string),
    }
}

#[test]
fn every_corpus_case_matches_its_recorded_decision() {
    for case in fixture()["cases"].as_array().expect("fixture cases") {
        let id = case["case"].as_str().expect("case id");
        let input = case["input"].as_str().expect("input");
        let entry = LEDGER
            .iter()
            .find(|entry| entry.case == id)
            .expect("ledger entry");
        let (_, actual) = actual_output(input);
        let reference = reference_output(case);
        match entry.disposition {
            Disposition::MatchesReference => {
                assert_eq!(actual, reference, "{id}: marked reference but moved")
            }
            Disposition::Accepted | Disposition::Defect => {
                assert_ne!(
                    actual, reference,
                    "{id}: recorded divergence now matches reference"
                );
                assert_eq!(
                    actual,
                    entry.native.to_actual(),
                    "{id}: recorded as a {:?} divergence, but the native output has since moved\nrecorded {:?}\nactual   {:?}",
                    entry.disposition,
                    entry.native,
                    actual
                );
            }
        }
        assert_eq!(
            actual,
            entry.native.to_actual(),
            "{id}: ledger tuple differs from native output"
        );
    }
}

#[test]
fn ledger_covers_fixture_one_to_one() {
    let corpus = fixture();
    let fixture_cases: BTreeSet<&str> = corpus["cases"]
        .as_array()
        .expect("fixture cases")
        .iter()
        .map(|case| case["case"].as_str().expect("case id"))
        .collect();
    let ledger_cases: BTreeSet<&str> = LEDGER.iter().map(|entry| entry.case).collect();
    assert_eq!(fixture_cases.len(), 79);
    assert_eq!(fixture_cases, ledger_cases);
}

#[test]
fn outstanding_defects_are_declared() {
    let defects: Vec<&LedgerEntry> = LEDGER
        .iter()
        .filter(|entry| entry.disposition == Disposition::Defect)
        .collect();
    for entry in &defects {
        assert!(
            entry.reason.len() > 40,
            "{}: defect reason must describe an owner-visible consequence",
            entry.case
        );
    }
    assert!(defects.is_empty(), "outstanding defects: {defects:?}");
}

#[test]
fn compile_outcomes_are_distinct() {
    assert!(matches!(
        compile_query("", reference_date(), sunday).outcome,
        CompileOutcome::NoInput
    ));
    assert!(matches!(
        compile_query("   ", reference_date(), sunday).outcome,
        CompileOutcome::NoInput
    ));
    assert!(matches!(
        compile_query("yesterday", reference_date(), sunday).outcome,
        CompileOutcome::FiltersOnly
    ));
    assert!(matches!(
        compile_query("standup", reference_date(), sunday).outcome,
        CompileOutcome::Compiled { .. }
    ));
    assert!(matches!(
        compile_query("📅📆", reference_date(), sunday).outcome,
        CompileOutcome::NoTokenizableTerm
    ));
}

#[test]
fn normalization_forms_compile_to_equivalent_fts_queries() {
    assert_eq!(
        expression(&compile_query("café", reference_date(), sunday).outcome),
        expression(&compile_query("cafe\u{301}", reference_date(), sunday).outcome)
    );
}

#[test]
fn a_number_finds_every_way_it_was_written() {
    let connection = test_db();
    let stored = [
        "budget 1200 yen",
        "budget 1,200 dollars",
        "budget 1.200 euro",
        "paid $1,200 rent",
        "budget 1.5 percent",
    ];
    for content in stored {
        connection
            .execute("INSERT INTO chunks(content) VALUES (?)", params![content])
            .expect("insert chunk");
    }
    let found = |query: &str| -> BTreeSet<String> {
        let compiled = compile_query(query, reference_date(), sunday);
        let mut statement = connection
            .prepare("SELECT content FROM chunks WHERE chunks MATCH ?")
            .expect("prepare");
        statement
            .query_map(params![expression(&compiled.outcome)], |row| row.get(0))
            .expect("MATCH query succeeds")
            .map(|row| row.expect("row"))
            .collect()
    };
    let every_form: BTreeSet<String> = stored[..4].iter().map(|s| s.to_string()).collect();
    for query in ["1200", "1,200", "1.200", "$1200", "$1,200"] {
        assert_eq!(found(query), every_form, "{query}");
    }
    let budget: BTreeSet<String> = stored[..3].iter().map(|s| s.to_string()).collect();
    assert_eq!(found("budget 1200"), budget);
    assert_eq!(
        found("1.5"),
        BTreeSet::from(["budget 1.5 percent".to_string()])
    );
    assert_eq!(found("\"1200\""), BTreeSet::from([stored[0].to_string()]));
    let large = ["sold 1234567", "sold 1,234,567", "sold 12,34,567"];
    for content in large {
        connection
            .execute("INSERT INTO chunks(content) VALUES (?)", params![content])
            .expect("insert chunk");
    }
    let every_form: BTreeSet<String> = large.iter().map(|s| s.to_string()).collect();
    for query in large {
        assert_eq!(found(query), every_form, "{query}");
    }
}

#[test]
fn malformed_operators_become_fts_literals() {
    let connection = test_db();
    for query in ["AND", "NOT alpha"] {
        let compiled = compile_query(query, reference_date(), sunday);
        let expression = expression(&compiled.outcome);
        let _ = match_count(&connection, expression);
    }
}

#[test]
fn predicate_date_precedence_and_normalization_match_python() {
    let compiled = compile_query("yesterday", reference_date(), sunday);
    let exact = QueryPredicate::new(
        compiled.outcome.clone(),
        &compiled.temporal,
        PredicateInput {
            day: Some("20260101".into()),
            day_from: Some("20260102".into()),
            day_to: Some("20260103".into()),
            facet: Some("WORK".into()),
            agent: Some("Event".into()),
            stream: Some("raw".into()),
            time_bucket: Some("morning".into()),
        },
    );
    assert_eq!(
        exact.effective_date,
        EffectiveDateConstraint::Exact("20260101".into())
    );
    assert_eq!(exact.facet.as_deref(), Some("work"));
    assert_eq!(exact.agent.as_deref(), Some("event"));
    let caller_range = QueryPredicate::new(
        compiled.outcome.clone(),
        &compiled.temporal,
        PredicateInput {
            day_from: Some("20260102".into()),
            ..PredicateInput::default()
        },
    );
    assert_eq!(
        caller_range.effective_date,
        EffectiveDateConstraint::Range {
            day_from: Some("20260102".into()),
            day_to: None
        }
    );
    let temporal_range = QueryPredicate::new(
        compiled.outcome,
        &compiled.temporal,
        PredicateInput::default(),
    );
    assert_eq!(
        temporal_range.effective_date,
        EffectiveDateConstraint::Range {
            day_from: Some("20260805".into()),
            day_to: Some("20260805".into())
        }
    );
}

#[test]
fn all_compiled_corpus_expressions_are_valid_without_near() {
    let connection = test_db();
    for case in fixture()["cases"].as_array().expect("fixture cases") {
        let id = case["case"].as_str().expect("case id");
        let compiled = compile_query(
            case["input"].as_str().expect("input"),
            reference_date(),
            sunday,
        );
        if let CompileOutcome::Compiled { expression } = compiled.outcome {
            assert!(!expression.contains("NEAR"), "{id}: D12 forbids NEAR");
            match_count(&connection, &expression);
        }
    }
}

#[test]
fn non_ascii_differential_retrieval_preserves_indexable_terms() {
    let excluded = ["emoji"];
    let fixture = fixture();
    for case in fixture["cases"].as_array().expect("fixture cases") {
        let id = case["case"].as_str().expect("case id");
        let input = case["input"].as_str().expect("input");
        if !input.is_ascii() && !excluded.contains(&id) {
            let compiled = compile_query(input, reference_date(), sunday);
            let expression = expression(&compiled.outcome);
            let connection = test_db();
            connection
                .execute("INSERT INTO chunks(content) VALUES (?)", [input])
                .expect("insert input");
            assert_eq!(
                match_count(&connection, expression),
                1,
                "{id}: native expression retrieves exact input"
            );
            let reference = case["compiled"]["expression"]
                .as_str()
                .expect("reference expression");
            let old_count = if reference.is_empty() {
                0
            } else {
                match_count(&connection, reference)
            };
            if id != "nfd_decomposed" {
                assert_eq!(
                    old_count, 0,
                    "{id}: destroyed reference expression must not retrieve input"
                );
            }
        }
    }
}

#[test]
fn mixed_emoji_query_retains_its_indexable_word() {
    let connection = test_db();
    connection
        .execute("INSERT INTO chunks(content) VALUES (?)", ["meeting 📅"])
        .expect("insert mixed emoji input");
    let compiled = compile_query("meeting 📅", reference_date(), sunday);
    assert_eq!(expression(&compiled.outcome), "\"meeting\"");
    assert_eq!(match_count(&connection, expression(&compiled.outcome)), 1);
}

#[test]
fn or_and_interior_quotes_remain_valid_fts() {
    let connection = test_db();
    connection
        .execute("INSERT INTO chunks(content) VALUES ('foo')", [])
        .expect("insert foo");
    connection
        .execute("INSERT INTO chunks(content) VALUES ('bar')", [])
        .expect("insert bar");
    let or_compiled = compile_query("foo OR bar", reference_date(), sunday);
    let or_expression = expression(&or_compiled.outcome);
    assert_eq!(match_count(&connection, or_expression), 2);
    let quote_compiled = compile_query("foo\"bar", reference_date(), sunday);
    let quote_expression = expression(&quote_compiled.outcome);
    assert!(quote_expression.contains("\"\""));
    let _ = match_count(&connection, quote_expression);
}

#[test]
fn only_a_word_that_could_be_vietnamese_is_searched_in_more_than_one_spelling() {
    for (query, expected) in [
        ("di", r#"("di" OR "đi")"#),
        ("Tet?", r#"("tet" OR "tết" OR "tệt")"#),
        ("mi", r#""mi""#),
        // Also an English word. The other spellings match nothing in English text.
        (
            "that",
            r#"("that" OR "thắt" OR "thặt" OR "thất" OR "thật")"#,
        ),
        ("\"di\"", r#""di""#),
        ("di*", r#""di"*"#),
        ("đi", r#""đi""#),
        ("meeting di", r#""meeting" AND ("di" OR "đi")"#),
        ("re-di", r#""re-di""#),
    ] {
        let compiled = compile_query(query, reference_date(), sunday);
        assert_eq!(expression(&compiled.outcome), expected, "query={query}");
    }
}

#[test]
fn korean_queries_strip_particles_respect_batchim_and_preserve_quoted_and_explicit_prefix() {
    for (query, expected) in [
        ("회의", "\"회의\"*"),
        ("회의에서", "\"회의\"*"),
        ("회의에서?", "\"회의\"*"),
        ("민수가", "\"민수\"*"),
        ("서울로", "\"서울\"*"),
        ("병원으로", "\"병원\"*"),
        ("\"회의에서\"", "\"회의에서\""),
        ("회의*", "\"회의\"*"),
        // Non-vacuous batchim guards (noun ends in a particle syllable, batchim blocks strip).
        ("박지은", "\"박지은\"*"),
        ("하와이", "\"하와이\"*"),
        ("피부과", "\"피부과\"*"),
        ("전문가", "\"전문가\"*"),
        ("테헤란로", "\"테헤란로\"*"),
        // ClosedNotRieul must not fall through to OpenOrRieul (`로`) and produce `"서울으"*`.
        ("서울으로", "\"서울으로\"*"),
        ("서울으로는", "\"서울으로는\"*"),
        ("서울으로도", "\"서울으로도\"*"),
        ("서울으로부터", "\"서울으로부터\"*"),
        // 2-syllable nouns stay unstripped (never strip to 1 syllable).
        ("사과", "\"사과\"*"),
        ("도로", "\"도로\"*"),
        ("차이", "\"차이\"*"),
        ("나이", "\"나이\"*"),
        // Genuine outer particles over nouns ending in an inner particle syllable still strip.
        ("피부과의", "\"피부과\"*"),
        ("피부과는", "\"피부과\"*"),
        ("하와이나", "\"하와이\"*"),
        ("테헤란로는", "\"테헤란로\"*"),
        ("테헤란로도", "\"테헤란로\"*"),
    ] {
        let compiled = compile_query(query, reference_date(), sunday);
        assert_eq!(expression(&compiled.outcome), expected, "query={query}");
    }

    // 1-syllable batchim-aware OR expansion.
    let cha = expression(&compile_query("차", reference_date(), sunday).outcome).to_owned();
    assert!(cha.contains("\"차\""), "{cha}");
    assert!(cha.contains("\"차를\""), "{cha}");
    assert!(!cha.contains("\"차이\""), "{cha}");
    assert!(!cha.contains("\"차은\""), "{cha}");

    let mul = expression(&compile_query("물", reference_date(), sunday).outcome).to_owned();
    assert!(mul.contains("\"물을\""), "{mul}");
    assert!(mul.contains("\"물로\""), "{mul}");
    assert!(!mul.contains("\"물으로\""), "{mul}");

    let chaek = expression(&compile_query("책", reference_date(), sunday).outcome).to_owned();
    assert!(chaek.contains("\"책을\""), "{chaek}");
    assert!(!chaek.contains("\"책를\""), "{chaek}");

    // End-to-end FTS5 precision for 1-syllable Korean queries.
    let connection = test_db();
    for doc in [
        "도서관에서 책을 빌렸다.",
        "책상을 새로 샀다.",
        "비가 와서 산책을 못 했다.",
        "비행기를 예약했다.",
        "차를 정비소에 맡겼다.",
        "차이가 크지 않다.",
        "차이 크지 않다.",
        "물을 마시고 물로 씻었다.",
    ] {
        connection
            .execute("INSERT INTO chunks(content) VALUES (?)", [doc])
            .unwrap();
    }
    assert_eq!(match_count(&connection, &chaek), 1);
    assert_eq!(
        match_count(
            &connection,
            expression(&compile_query("비", reference_date(), sunday).outcome)
        ),
        1
    );
    assert_eq!(match_count(&connection, &cha), 1);
    assert_eq!(match_count(&connection, &mul), 1);
}

fn test_db() -> Connection {
    let connection = Connection::open_in_memory().expect("in-memory SQLite");
    connection
        .execute_batch(CREATE_CHUNKS)
        .expect("exact production chunks DDL");
    connection
}

fn match_count(connection: &Connection, expression: &str) -> usize {
    let count: i64 = connection
        .query_row(
            "SELECT count(*) FROM chunks WHERE chunks MATCH ?",
            params![expression],
            |row| row.get(0),
        )
        .expect("MATCH query succeeds");
    usize::try_from(count).expect("count is non-negative")
}

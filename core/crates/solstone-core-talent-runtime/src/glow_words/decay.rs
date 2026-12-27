// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Adaptive half-life decay, normalization, grounding, and post-hook tending
//! for the owner's private Glow words ledger.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

use regex::Regex;
use serde::{Deserialize, Serialize};
use solstone_core_time::parse_day;

use super::context::{EntityCatalog, OwnerContext};

pub const PRUNE_FLOOR: f64 = 0.12;
pub const MAX_WORDS: usize = 256;
pub const HISTORY_CAP: usize = 30;
pub const MAX_WORD_UTF16_UNITS: usize = 48;

pub const SIGNAL_HIGH: f64 = 0.88;
pub const SIGNAL_MEDIUM: f64 = 0.62;
pub const SIGNAL_LOW: f64 = 0.38;

pub(crate) const HARD_SYSTEM_TOKENS: &[&str] = &[
    "tmux",
    "json",
    "jsonl",
    "http",
    "https",
    "www",
    "oauth",
    "mtls",
    "sqlite",
    "webview",
    "sha256",
    "uuid",
    "pds",
    "mcp",
    "cli",
    "api",
    "ci",
    "pr",
    "git",
    "github",
    "localhost",
    "hcaptcha",
    "speaker",
    "unknown",
    "owner",
    "transcript",
    "status",
    "verification",
    "null",
    "true",
    "false",
    "none",
    "undefined",
    "error",
    "failed",
    "bug",
    "invoice",
    "deadline",
    "payroll",
    "audit",
    "dashboard",
    "sandbox",
    "build",
    "release",
    "terminal",
    "workspace",
    "token",
    "quota",
    "nfl",
    "nba",
    "mlb",
    "nhl",
    "espn",
    "youtube",
    "tiktok",
    "instagram",
    "reddit",
    "chatgpt",
    "openai",
    "anthropic",
    "claude",
    "gemini",
    "amazon",
    "walmart",
    "target",
    "costco",
    "windows",
    "linux",
    "macos",
    "mastodon",
    "dvd",
    "hoa",
    "ups",
    "hdmi",
];

pub(crate) const UNPEACEFUL_SUBTOKENS: &[&str] = &[
    "plans",
    "plan",
    "schedule",
    "schedules",
    "scheduling",
    "logistics",
    "errand",
    "errands",
    "purchase",
    "purchases",
    "shopping",
    "grocery",
    "groceries",
    "packages",
    "package",
    "delivery",
    "receipt",
    "receipts",
    "inventory",
    "tenants",
    "tenant",
    "renovation",
    "contractor",
    "retirement",
    "lawsuit",
    "incarceration",
    "jail",
    "prison",
    "arrest",
    "surgery",
    "sunburn",
    "dizzy",
    "nausea",
    "headache",
    "fever",
    "injury",
    "illness",
    "hospital",
    "emergency",
    "prank",
    "hardware",
    "printer",
    "laptop",
    "audio",
    "support",
    "safety",
    "operations",
    "construction",
    "condiment",
    "travel",
    "flight",
    "flights",
    "airport",
    "layover",
    "baggage",
    "luggage",
    "commute",
    "traffic",
    "order",
    "orders",
    "cart",
    "checkout",
    "sponsorship",
    "approval",
    "conference",
    "agents",
    "agent",
    "broadcast",
    "violation",
    "violations",
    "shortage",
    "cartel",
    "robbery",
    "standoff",
];

pub(crate) const GENERIC_STOPWORDS: &[&str] = &[
    "the",
    "and",
    "for",
    "with",
    "that",
    "this",
    "from",
    "have",
    "what",
    "when",
    "where",
    "there",
    "their",
    "they",
    "them",
    "your",
    "you",
    "our",
    "are",
    "was",
    "were",
    "been",
    "being",
    "about",
    "into",
    "over",
    "after",
    "before",
    "just",
    "like",
    "yeah",
    "okay",
    "really",
    "actually",
    "stuff",
    "thing",
    "things",
    "something",
    "anything",
    "everything",
    "someone",
    "everyone",
    "people",
    "person",
    "friends",
    "group",
    "colleague",
    "colleagues",
    "today",
    "yesterday",
    "tomorrow",
    "day",
    "time",
    "week",
    "year",
    "work",
    "meeting",
    "discussion",
    "conversation",
    "gathering",
    "event",
    "activity",
    "recording",
    "update",
    "updates",
    "details",
    "topics",
    "notes",
    "review",
    "check",
    "call",
    "session",
    "device",
    "cable",
    "cables",
    "app",
    "apps",
    "software",
    "data",
    "metrics",
    "workflow",
    "workflows",
    "project",
    "projects",
    "system",
    "company",
    "office",
    "team",
    "calendar",
    "gate",
    "news",
    "heartwarming",
    "nice",
    "good",
    "great",
    "interesting",
    "important",
    "pleasant",
    "wonderful",
    "beautiful",
    "energy drink",
];

pub(crate) const RETAIL_CHAIN_PHRASES: &[&str] = &[
    "micro center",
    "best buy",
    "apple store",
    "home depot",
    "office depot",
    "staples",
    "ups store",
    "fedex office",
    "walmart",
    "target",
    "costco",
];

static SPEAKER_NUM_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^speaker\s*\d+$").expect("valid speaker regex"));
static ALNUM_TECH_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[a-z]\d|\d[a-z]").expect("valid alnum tech regex"));
static TELEMETRY_UNIT_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"\b\d+(?:[.,:]\d+)?\s*(?:bpm|kcal|cal|steps|min|mins|hr|hrs|hours|km|mi|lbs|gb|mb|%)\b",
    )
    .expect("valid telemetry unit regex")
});
static SEMVER_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^v?\d+(?:\.\d+)+$").expect("valid semver regex"));
static TICKET_CODE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b[a-z]{2,8}-\d+\b").expect("valid ticket code regex"));
static DROP_NOISE_CHAR_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[#@/_]|\d").expect("valid drop noise regex"));

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WordKind {
    Theme,
    Moment,
    Person,
    Place,
    Project,
    Health,
}

/// Wire category exposed on `GET /app/devices/ingest/glow/words`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WireWordKind {
    Person,
    Place,
    Project,
    Thing,
}

impl WordKind {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Theme => "theme",
            Self::Moment => "moment",
            Self::Person => "person",
            Self::Place => "place",
            Self::Project => "project",
            Self::Health => "health",
        }
    }

    #[must_use]
    pub const fn wire_kind(self) -> WireWordKind {
        match self {
            Self::Person => WireWordKind::Person,
            Self::Place => WireWordKind::Place,
            Self::Project => WireWordKind::Project,
            Self::Theme | Self::Moment | Self::Health => WireWordKind::Thing,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ImportanceTier {
    High,
    Medium,
    Low,
}

impl ImportanceTier {
    #[must_use]
    pub const fn signal(self) -> f64 {
        match self {
            Self::High => SIGNAL_HIGH,
            Self::Medium => SIGNAL_MEDIUM,
            Self::Low => SIGNAL_LOW,
        }
    }

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::High => "high",
            Self::Medium => "medium",
            Self::Low => "low",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HistoryEvent {
    pub day: String,
    pub score: f64,
    pub event: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LedgerEntry {
    pub word: String,
    pub kind: WordKind,
    pub importance: f64,
    pub first_seen: String,
    pub last_seen: String,
    pub days_seen: u32,
    #[serde(default)]
    pub history: Vec<HistoryEvent>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entity_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TypedWordEntry {
    pub word: String,
    pub display: String,
    pub kind: WordKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entity_id: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TypedWordsProjection {
    pub v: u32,
    pub entries: Vec<TypedWordEntry>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ProjectionSuppressions {
    pub persons: bool,
    pub projects: bool,
    pub places: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WordsLedger {
    pub version: u32,
    #[serde(default)]
    pub last_tended_day: Option<String>,
    #[serde(default)]
    pub entries: Vec<LedgerEntry>,
}

impl Default for WordsLedger {
    fn default() -> Self {
        Self {
            version: 1,
            last_tended_day: None,
            entries: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct ModelWordItem {
    pub word: String,
    pub importance: ImportanceTier,
    pub kind: WordKind,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct ModelRefineItem {
    pub from: String,
    pub to: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct ModelDelta {
    pub words: Vec<ModelWordItem>,
    pub refine: Vec<ModelRefineItem>,
    pub drop: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PostHookReport {
    pub swept_hygiene: usize,
    pub dropped: usize,
    pub drop_protected: usize,
    pub refined: usize,
    pub added: usize,
    pub reinforced: usize,
    pub echo_blocked: usize,
    pub ungrounded_blocked: usize,
    pub rejected_raw: usize,
    pub pruned: usize,
    pub quiet_decay_only: bool,
}

#[must_use]
pub fn is_hard_system_token(token: &str) -> bool {
    HARD_SYSTEM_TOKENS.contains(&token)
}

#[must_use]
pub fn is_retail_chain_phrase(phrase: &str) -> bool {
    RETAIL_CHAIN_PHRASES.contains(&phrase)
}

#[must_use]
pub fn days_between(d1: &str, d2: &str) -> i64 {
    let (Some(a), Some(b)) = (parse_day(d1), parse_day(d2)) else {
        return 0;
    };
    let span = a.until(b).ok().map_or(0, |s| i64::from(s.get_days()));
    span.max(0)
}

#[must_use]
pub fn half_life_days(days_seen: u32) -> f64 {
    let d = f64::from(days_seen.max(1));
    4.0 + 24.0 * (1.0 - (-(d - 1.0) / 4.0).exp())
}

#[must_use]
pub fn decay_score(score: f64, days_seen: u32, delta_days: i64) -> f64 {
    if delta_days <= 0 {
        return score;
    }
    score * 0.5_f64.powf(delta_days as f64 / half_life_days(days_seen))
}

#[must_use]
pub(crate) fn round4(value: f64) -> f64 {
    (value * 10_000.0).round() / 10_000.0
}

#[must_use]
pub(crate) fn round3(value: f64) -> f64 {
    (value * 1_000.0).round() / 1_000.0
}

#[must_use]
pub(crate) fn levenshtein(a: &str, b: &str) -> usize {
    let a_chars: Vec<char> = a.chars().collect();
    let b_chars: Vec<char> = b.chars().collect();
    let (long, short) = if a_chars.len() >= b_chars.len() {
        (&a_chars, &b_chars)
    } else {
        (&b_chars, &a_chars)
    };
    let mut prev: Vec<usize> = (0..=short.len()).collect();
    let mut curr = vec![0usize; short.len() + 1];
    for (i, &ca) in long.iter().enumerate() {
        curr[0] = i + 1;
        for (j, &cb) in short.iter().enumerate() {
            let cost = usize::from(ca != cb);
            curr[j + 1] = (curr[j] + 1).min(prev[j + 1] + 1).min(prev[j] + cost);
        }
        std::mem::swap(&mut prev, &mut curr);
    }
    prev[short.len()]
}

#[must_use]
pub(crate) fn is_owner_self_name(
    word: &str,
    owner: &OwnerContext,
    distinct_other_persons: &BTreeSet<String>,
) -> bool {
    let wl = word.trim().to_lowercase();
    if wl.is_empty() {
        return false;
    }
    if owner.owner_names.contains(&wl) {
        return true;
    }
    if !wl.contains(' ') && wl.chars().count() >= 5 {
        if distinct_other_persons.contains(&wl) {
            return false;
        }
        for first in &owner.owner_first_names {
            if first.chars().count() >= 5
                && wl.chars().take(3).eq(first.chars().take(3))
                && levenshtein(&wl, first) <= 2
            {
                return true;
            }
        }
    }
    false
}

#[must_use]
pub(crate) fn strip_markdown_headers(today_text: &str) -> String {
    today_text
        .lines()
        .filter(|line| !line.trim_start().starts_with('#'))
        .collect::<Vec<_>>()
        .join("\n")
}

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

pub(crate) fn contains_word_bounded(haystack: &str, needle: &str) -> bool {
    if needle.is_empty() {
        return false;
    }
    for (idx, _) in haystack.match_indices(needle) {
        let before_ok = haystack[..idx]
            .chars()
            .next_back()
            .is_none_or(|c| !is_word_char(c));
        let after_ok = haystack[idx + needle.len()..]
            .chars()
            .next()
            .is_none_or(|c| !is_word_char(c));
        if before_ok && after_ok {
            return true;
        }
    }
    false
}

fn contains_word_prefix(haystack: &str, prefix: &str) -> bool {
    if prefix.is_empty() {
        return false;
    }
    for (idx, _) in haystack.match_indices(prefix) {
        let before_ok = haystack[..idx]
            .chars()
            .next_back()
            .is_none_or(|c| !is_word_char(c));
        if before_ok {
            return true;
        }
    }
    false
}

fn char_prefix(s: &str, count: usize) -> &str {
    match s.char_indices().nth(count) {
        Some((byte_idx, _)) => &s[..byte_idx],
        None => s,
    }
}

#[must_use]
pub fn is_grounded_in_today(
    word: &str,
    today_body_lower: &str,
    rev_aliases: &BTreeMap<String, BTreeSet<String>>,
) -> bool {
    if contains_word_bounded(today_body_lower, word) {
        return true;
    }
    if let Some(aliases) = rev_aliases.get(word) {
        for cand in aliases {
            if contains_word_bounded(today_body_lower, cand) {
                return true;
            }
        }
    }
    let parts: Vec<&str> = word
        .split(|c: char| c.is_whitespace() || c == '-')
        .filter(|t| t.chars().count() >= 3)
        .collect();
    if parts.is_empty() {
        return false;
    }
    if parts.len() == 1 {
        let part = parts[0];
        let len = part.chars().count();
        let stem = char_prefix(part, len.saturating_sub(2).max(4));
        return contains_word_prefix(today_body_lower, stem);
    }
    for line in today_body_lower.lines() {
        if parts.iter().all(|part| {
            let len = part.chars().count();
            let stem = char_prefix(part, len.saturating_sub(1).max(4));
            contains_word_prefix(line, stem)
        }) {
            return true;
        }
    }
    false
}

pub(crate) fn is_valid_wire_word(word: &str) -> bool {
    !word.is_empty()
        && word.trim() == word
        && !word.chars().any(char::is_control)
        && word.encode_utf16().count() <= MAX_WORD_UTF16_UNITS
        && word.to_lowercase() == word
}

fn is_all_caps_shouting(text: &str) -> bool {
    let mut alpha = 0usize;
    let mut has_lower = false;
    for ch in text.chars() {
        if ch.is_alphabetic() {
            alpha += 1;
            if ch.is_lowercase() {
                has_lower = true;
            }
        }
    }
    alpha > 1 && !has_lower
}

pub(crate) fn is_valid_display_for_word(display: &str, word: &str) -> bool {
    !display.is_empty()
        && display.trim() == display
        && !display.chars().any(char::is_control)
        && display.encode_utf16().count() <= MAX_WORD_UTF16_UNITS
        && display.to_lowercase() == word
        && !is_all_caps_shouting(display)
}

fn trim_edge_punct(raw: &str) -> &str {
    raw.trim_matches(|c: char| {
        matches!(
            c,
            '.' | ','
                | ';'
                | ':'
                | '!'
                | '?'
                | '"'
                | '\''
                | '`'
                | '('
                | ')'
                | '['
                | ']'
                | '{'
                | '}'
        )
    })
}

/// Unicode-safe surface-casing lookup directly against `today_body` without
/// ever indexing `today_body` with byte offsets from a lowercased copy.
#[must_use]
pub(crate) fn extract_surface_display(word: &str, today_body: &str) -> Option<String> {
    let target_tokens: Vec<&str> = word.split_whitespace().collect();
    let count = target_tokens.len();
    if count == 0 {
        return None;
    }
    for line in today_body.lines() {
        let tokens: Vec<&str> = line
            .split_whitespace()
            .map(trim_edge_punct)
            .filter(|t| !t.is_empty())
            .collect();
        if tokens.len() < count {
            continue;
        }
        for window in tokens.windows(count) {
            let mut matched = true;
            for (tok, target) in window.iter().zip(target_tokens.iter()) {
                if tok.to_lowercase() != *target {
                    matched = false;
                    break;
                }
            }
            if matched {
                let candidate = window.join(" ");
                if candidate != word && is_valid_display_for_word(&candidate, word) {
                    return Some(candidate);
                }
            }
        }
    }
    None
}

fn resolve_display_and_entity(
    word: &str,
    kind: WordKind,
    existing_display: Option<&str>,
    catalog: &EntityCatalog,
    today_body: &str,
) -> (Option<String>, Option<String>) {
    let valid_existing = existing_display
        .filter(|d| *d != word && is_valid_display_for_word(d, word))
        .map(str::to_owned);
    match kind {
        WordKind::Person => {
            if catalog.suppress_persons() {
                return (valid_existing, None);
            }
            if let Some((entity_id, disp)) = catalog.unique_person_entities.get(word) {
                let chosen_display = is_valid_display_for_word(disp, word)
                    .then(|| disp.clone())
                    .or(valid_existing)
                    .or_else(|| extract_surface_display(word, today_body));
                return (chosen_display, Some(entity_id.clone()));
            }
            let chosen_display =
                valid_existing.or_else(|| extract_surface_display(word, today_body));
            (chosen_display, None)
        }
        WordKind::Place | WordKind::Project => {
            let chosen_display = catalog
                .entity_display_names
                .get(word)
                .filter(|d| is_valid_display_for_word(d, word))
                .cloned()
                .or(valid_existing)
                .or_else(|| extract_surface_display(word, today_body));
            (chosen_display, None)
        }
        WordKind::Theme | WordKind::Moment | WordKind::Health => (None, None),
    }
}

#[allow(clippy::too_many_arguments)]
#[must_use]
pub fn normalize_word(
    raw: &str,
    kind: WordKind,
    catalog: &EntityCatalog,
    ambiguous_first_names: &BTreeSet<String>,
    existing_words: &BTreeSet<String>,
    owner: &OwnerContext,
    today_body_lower: &str,
) -> Option<String> {
    let mut w = raw
        .replace(['\r', '\n', '\t'], " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase();
    w = w
        .trim_matches(|c: char| {
            matches!(
                c,
                '.' | ','
                    | ';'
                    | ':'
                    | '!'
                    | '?'
                    | '"'
                    | '\''
                    | '`'
                    | '('
                    | ')'
                    | '['
                    | ']'
                    | '{'
                    | '}'
            )
        })
        .trim()
        .to_owned();
    if w.is_empty() {
        return None;
    }
    if w.encode_utf16().count() > MAX_WORD_UTF16_UNITS {
        return None;
    }
    if w.is_ascii() && w.len() < 2 {
        return None;
    }
    if w.chars().any(char::is_control) {
        return None;
    }
    if w.contains("://") || w.contains('@') || w.contains('/') || w.contains('_') || w.contains('#')
    {
        return None;
    }
    let max_words = if kind == WordKind::Place { 3 } else { 2 };
    let mut words: Vec<&str> = w.split_whitespace().collect();
    if words.len() > max_words {
        return None;
    }
    if !w.chars().any(char::is_alphabetic) {
        return None;
    }
    if SPEAKER_NUM_RE.is_match(&w) {
        return None;
    }
    if ALNUM_TECH_RE.is_match(&w) {
        return None;
    }
    if kind == WordKind::Health && w.chars().any(|c| c.is_ascii_digit()) {
        return None;
    }
    if TELEMETRY_UNIT_RE.is_match(&w) {
        return None;
    }
    let word_is_hidden = |s: &str| {
        if kind == WordKind::Person {
            catalog.is_hidden_name_typed(s, Some("Person"))
        } else {
            catalog.is_hidden_name_without_polite(s)
        }
    };
    if catalog.blocked_entities.contains(&w) || word_is_hidden(&w) {
        return None;
    }
    if kind == WordKind::Person && words.len() == 1 && w.ends_with('s') && w.chars().count() >= 4 {
        let base = &w[..w.len() - 1];
        if (catalog.personal_circle.contains(base) || existing_words.contains(base))
            && !contains_word_bounded(today_body_lower, &w)
        {
            w = base.to_owned();
            words = w.split_whitespace().collect();
        }
    }
    if kind == WordKind::Person && words.len() == 2 {
        let first = words[0];
        if !ambiguous_first_names.contains(first)
            && first.chars().count() >= 3
            && !is_owner_self_name(first, owner, &catalog.distinct_other_persons)
        {
            let paren_marker = format!("{w} (");
            if !today_body_lower.contains(&paren_marker)
                || !today_body_lower.contains("[ambiguous:")
            {
                w = first.to_owned();
            }
        }
    }
    if let Some(canon) = catalog.alias_map.get(&w) {
        w = canon.clone();
    }
    if catalog.blocked_entities.contains(&w)
        || word_is_hidden(&w)
        || HARD_SYSTEM_TOKENS.contains(&w.as_str())
        || GENERIC_STOPWORDS.contains(&w.as_str())
        || RETAIL_CHAIN_PHRASES.contains(&w.as_str())
    {
        return None;
    }
    if is_owner_self_name(&w, owner, &catalog.distinct_other_persons) {
        return None;
    }
    let subtokens: Vec<&str> = w
        .split(|c: char| c.is_whitespace() || c == '-')
        .filter(|t| !t.is_empty())
        .collect();
    if subtokens.iter().any(|tok| {
        HARD_SYSTEM_TOKENS.contains(tok)
            || UNPEACEFUL_SUBTOKENS.contains(tok)
            || catalog.blocked_entities.contains(*tok)
            || word_is_hidden(tok)
            || SEMVER_RE.is_match(tok)
    }) {
        return None;
    }
    if TICKET_CODE_RE.is_match(&w) {
        return None;
    }
    if !is_valid_wire_word(&w) {
        return None;
    }
    Some(w)
}

fn push_history(history: &mut Vec<HistoryEvent>, event: HistoryEvent) {
    history.push(event);
    if history.len() > HISTORY_CAP {
        let drain_count = history.len() - HISTORY_CAP;
        history.drain(..drain_count);
    }
}

pub fn apply_post_hook(
    ledger: &WordsLedger,
    day: &str,
    delta: Option<&ModelDelta>,
    catalog: &EntityCatalog,
    owner: &OwnerContext,
    today_text: &str,
    day_ambig: &BTreeSet<String>,
) -> (WordsLedger, PostHookReport) {
    let mut ambig = catalog.ambiguous_first_names.clone();
    ambig.extend(day_ambig.iter().cloned());
    // Preserve intra-day disambiguation across subsequent days: if the existing
    // ledger already holds two distinct full names sharing a first name, keep
    // that first name ambiguous during hygiene sweeps even on quiet days.
    let mut existing_person_firsts: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for entry in &ledger.entries {
        if entry.kind == WordKind::Person {
            let parts: Vec<&str> = entry.word.split_whitespace().collect();
            if parts.len() >= 2 {
                existing_person_firsts
                    .entry(parts[0].to_lowercase())
                    .or_default()
                    .insert(entry.word.to_lowercase());
            }
        }
    }
    for (first, fulls) in existing_person_firsts {
        if fulls.len() >= 2 {
            ambig.insert(first);
        }
    }
    let today_body = strip_markdown_headers(today_text);
    let today_body_lower = today_body.to_lowercase();

    let delta_days = ledger
        .last_tended_day
        .as_deref()
        .map_or(0, |last| days_between(last, day));
    let existing_words: BTreeSet<String> = ledger.entries.iter().map(|e| e.word.clone()).collect();

    let mut by_word: BTreeMap<String, (LedgerEntry, bool)> = BTreeMap::new();
    let mut report = PostHookReport {
        quiet_decay_only: delta.is_none(),
        ..PostHookReport::default()
    };

    for entry in &ledger.entries {
        let Some(norm_existing) = normalize_word(
            &entry.word,
            entry.kind,
            catalog,
            &ambig,
            &existing_words,
            owner,
            &entry.word,
        ) else {
            report.swept_hygiene += 1;
            continue;
        };
        if entry.kind == WordKind::Place
            && !catalog.hidden_places_damaged
            && catalog.hidden_or_work_places.contains(&norm_existing)
        {
            report.swept_hygiene += 1;
            continue;
        }
        let mut updated = entry.clone();
        let word_changed = norm_existing != entry.word;
        updated.word = norm_existing.clone();
        updated.importance = round4(decay_score(
            updated.importance,
            updated.days_seen,
            delta_days,
        ));
        let prior_display = (!word_changed)
            .then_some(entry.display.as_deref())
            .flatten();
        let (resolved_display, resolved_entity_id) = resolve_display_and_entity(
            &norm_existing,
            updated.kind,
            prior_display,
            catalog,
            &today_body,
        );
        updated.display = resolved_display;
        updated.entity_id = resolved_entity_id;
        if let Some((existing, _)) = by_word.get_mut(&norm_existing) {
            existing.importance = round4(existing.importance.max(updated.importance));
            if updated.first_seen < existing.first_seen {
                existing.first_seen = updated.first_seen;
            }
            if updated.last_seen > existing.last_seen {
                existing.last_seen = updated.last_seen;
            }
            existing.days_seen = existing.days_seen.max(updated.days_seen);
            if existing.display.is_none()
                && existing.kind == updated.kind
                && matches!(
                    existing.kind,
                    WordKind::Person | WordKind::Place | WordKind::Project
                )
            {
                existing.display = updated.display;
            }
            if existing.entity_id.is_none()
                && existing.kind == WordKind::Person
                && updated.kind == WordKind::Person
            {
                existing.entity_id = updated.entity_id;
            }
        } else {
            by_word.insert(norm_existing, (updated, false));
        }
    }

    if let Some(delta) = delta {
        for raw_w in &delta.drop {
            let w = raw_w.trim().to_lowercase();
            let Some((existing, _)) = by_word.get(&w) else {
                continue;
            };
            let is_clearly_noisy = normalize_word(
                &w,
                existing.kind,
                catalog,
                &ambig,
                &existing_words,
                owner,
                &w,
            )
            .is_none()
                || w.split(|c: char| c.is_whitespace() || c == '-')
                    .any(|tok| HARD_SYSTEM_TOKENS.contains(&tok))
                || DROP_NOISE_CHAR_RE.is_match(&w);
            if is_clearly_noisy || existing.days_seen <= 1 {
                by_word.remove(&w);
                report.dropped += 1;
            } else {
                report.drop_protected += 1;
            }
        }

        for item in &delta.refine {
            let src = item.from.trim().to_lowercase();
            let Some(old_kind) = by_word.get(&src).map(|(e, _)| e.kind) else {
                continue;
            };
            if (catalog.suppress_persons() && old_kind == WordKind::Person)
                || (catalog.suppress_projects() && old_kind == WordKind::Project)
                || (catalog.suppress_places() && old_kind == WordKind::Place)
            {
                continue;
            }
            let dst_lower = item.to.to_lowercase();
            let Some(dst) = normalize_word(
                &item.to,
                old_kind,
                catalog,
                &ambig,
                &existing_words,
                owner,
                &dst_lower,
            ) else {
                continue;
            };
            if old_kind == WordKind::Place && catalog.hidden_or_work_places.contains(&dst) {
                continue;
            }
            if src == dst {
                continue;
            }
            if let Some((existing, _)) = by_word.get(&dst)
                && ((catalog.suppress_persons() && existing.kind == WordKind::Person)
                    || (catalog.suppress_projects() && existing.kind == WordKind::Project)
                    || (catalog.suppress_places() && existing.kind == WordKind::Place))
            {
                continue;
            }
            let Some((mut old, _)) = by_word.remove(&src) else {
                continue;
            };
            let raw_to_trimmed = item.to.trim();
            let raw_to_display = (raw_to_trimmed != dst
                && is_valid_display_for_word(raw_to_trimmed, &dst))
            .then_some(raw_to_trimmed);
            if let Some((cur, touched)) = by_word.get_mut(&dst) {
                cur.importance = round4(cur.importance.max(old.importance));
                if old.first_seen < cur.first_seen {
                    cur.first_seen = old.first_seen;
                }
                if old.last_seen > cur.last_seen {
                    cur.last_seen = old.last_seen;
                }
                cur.days_seen = cur.days_seen.max(old.days_seen);
                let (disp, eid) = resolve_display_and_entity(
                    &dst,
                    cur.kind,
                    cur.display.as_deref(),
                    catalog,
                    &today_body,
                );
                cur.display = disp.or_else(|| {
                    matches!(
                        cur.kind,
                        WordKind::Person | WordKind::Place | WordKind::Project
                    )
                    .then(|| raw_to_display.map(str::to_owned))
                    .flatten()
                });
                cur.entity_id = eid;
                push_history(
                    &mut cur.history,
                    HistoryEvent {
                        day: day.to_owned(),
                        score: cur.importance,
                        event: format!("merged:{src}"),
                    },
                );
                *touched = true;
            } else {
                old.word = dst.clone();
                let (disp, eid) =
                    resolve_display_and_entity(&dst, old.kind, None, catalog, &today_body);
                old.display = disp.or_else(|| {
                    matches!(
                        old.kind,
                        WordKind::Person | WordKind::Place | WordKind::Project
                    )
                    .then(|| raw_to_display.map(str::to_owned))
                    .flatten()
                });
                old.entity_id = eid;
                push_history(
                    &mut old.history,
                    HistoryEvent {
                        day: day.to_owned(),
                        score: old.importance,
                        event: format!("refined:{src}"),
                    },
                );
                by_word.insert(dst, (old, true));
            }
            report.refined += 1;
        }

        let mut seen_today = BTreeSet::new();
        for item in &delta.words {
            if (catalog.suppress_persons() && item.kind == WordKind::Person)
                || (catalog.suppress_projects() && item.kind == WordKind::Project)
                || (catalog.suppress_places() && item.kind == WordKind::Place)
            {
                report.rejected_raw += 1;
                continue;
            }
            let Some(w) = normalize_word(
                &item.word,
                item.kind,
                catalog,
                &ambig,
                &existing_words,
                owner,
                &today_body_lower,
            ) else {
                report.rejected_raw += 1;
                continue;
            };
            if item.kind == WordKind::Place && catalog.hidden_or_work_places.contains(&w) {
                report.rejected_raw += 1;
                continue;
            }
            if !seen_today.insert(w.clone()) {
                continue;
            }
            if by_word.get(&w).is_some_and(|(cur, _)| {
                (catalog.suppress_persons() && cur.kind == WordKind::Person)
                    || (catalog.suppress_projects() && cur.kind == WordKind::Project)
                    || (catalog.suppress_places() && cur.kind == WordKind::Place)
            }) {
                report.rejected_raw += 1;
                continue;
            }
            let sig = item.importance.signal();
            if !is_grounded_in_today(&w, &today_body_lower, &catalog.rev_aliases) {
                if by_word.contains_key(&w) {
                    report.echo_blocked += 1;
                } else {
                    report.ungrounded_blocked += 1;
                }
                continue;
            }

            if let Some((cur, touched)) = by_word.get_mut(&w) {
                let decayed = cur.importance;
                let new_score = (decayed + 0.35 * sig * (1.0 - decayed)).max(sig).min(1.0);
                cur.importance = round4(new_score);
                cur.last_seen = day.to_owned();
                cur.days_seen = cur.days_seen.saturating_add(1);
                cur.kind = item.kind;
                let (disp, eid) = resolve_display_and_entity(
                    &w,
                    item.kind,
                    cur.display.as_deref(),
                    catalog,
                    &today_body,
                );
                cur.display = disp;
                cur.entity_id = eid;
                push_history(
                    &mut cur.history,
                    HistoryEvent {
                        day: day.to_owned(),
                        score: round3(new_score),
                        event: format!("reinforced:{}", item.importance.as_str()),
                    },
                );
                *touched = true;
                report.reinforced += 1;
            } else {
                let (disp, eid) =
                    resolve_display_and_entity(&w, item.kind, None, catalog, &today_body);
                by_word.insert(
                    w.clone(),
                    (
                        LedgerEntry {
                            word: w,
                            kind: item.kind,
                            importance: round4(sig),
                            first_seen: day.to_owned(),
                            last_seen: day.to_owned(),
                            days_seen: 1,
                            history: vec![HistoryEvent {
                                day: day.to_owned(),
                                score: round3(sig),
                                event: format!("added:{}", item.importance.as_str()),
                            }],
                            entity_id: eid,
                            display: disp,
                        },
                        true,
                    ),
                );
                report.added += 1;
            }
        }
    }

    let mut kept = Vec::with_capacity(by_word.len());
    for (_, (mut entry, touched)) in by_word {
        if !touched && delta_days > 0 {
            push_history(
                &mut entry.history,
                HistoryEvent {
                    day: day.to_owned(),
                    score: round3(entry.importance),
                    event: "decayed".to_owned(),
                },
            );
        }
        if entry.importance < PRUNE_FLOOR {
            report.pruned += 1;
        } else {
            kept.push(entry);
        }
    }

    sort_entries(&mut kept);
    kept.truncate(MAX_WORDS);
    (
        WordsLedger {
            version: 1,
            last_tended_day: Some(day.to_owned()),
            entries: kept,
        },
        report,
    )
}

pub(crate) fn sort_entries(entries: &mut [LedgerEntry]) {
    entries.sort_by(|a, b| {
        b.importance
            .total_cmp(&a.importance)
            .then_with(|| b.days_seen.cmp(&a.days_seen))
            .then_with(|| a.word.cmp(&b.word))
    });
}

#[must_use]
pub fn project_current_words(ledger: &WordsLedger) -> Vec<String> {
    project_current_words_with_suppressions(ledger, ProjectionSuppressions::default())
}

#[must_use]
pub fn project_current_words_filtered(ledger: &WordsLedger, suppress_persons: bool) -> Vec<String> {
    project_current_words_with_suppressions(
        ledger,
        ProjectionSuppressions {
            persons: suppress_persons,
            projects: suppress_persons,
            places: false,
        },
    )
}

#[must_use]
pub fn project_current_words_with_suppressions(
    ledger: &WordsLedger,
    suppressions: ProjectionSuppressions,
) -> Vec<String> {
    project_typed_words_with_suppressions(ledger, suppressions)
        .entries
        .into_iter()
        .map(|entry| entry.word)
        .collect()
}

#[must_use]
pub fn project_typed_words_with_suppressions(
    ledger: &WordsLedger,
    suppressions: ProjectionSuppressions,
) -> TypedWordsProjection {
    let mut sorted = ledger.entries.clone();
    sort_entries(&mut sorted);
    let mut seen = BTreeSet::new();
    let mut entries = Vec::new();
    for entry in sorted {
        if (suppressions.persons && entry.kind == WordKind::Person)
            || (suppressions.projects && entry.kind == WordKind::Project)
            || (suppressions.places && entry.kind == WordKind::Place)
        {
            continue;
        }
        let word = entry.word.trim().to_lowercase();
        if !is_valid_wire_word(&word) || !seen.insert(word.clone()) {
            continue;
        }
        let display = matches!(
            entry.kind,
            WordKind::Person | WordKind::Place | WordKind::Project
        )
        .then_some(entry.display.as_deref())
        .flatten()
        .filter(|d| is_valid_display_for_word(d, &word))
        .map_or_else(|| word.clone(), str::to_owned);
        let entity_id = (entry.kind == WordKind::Person)
            .then_some(entry.entity_id)
            .flatten()
            .map(|id| id.trim().to_owned())
            .filter(|id| !id.is_empty());
        entries.push(TypedWordEntry {
            word,
            display,
            kind: entry.kind,
            entity_id,
        });
        if entries.len() >= MAX_WORDS {
            break;
        }
    }
    TypedWordsProjection { v: 1, entries }
}

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Experience Composer (`experience_compose`) with:
//! - Generic 32k-floor bounded packet assembly and per-segment strided excerpts
//! - Omission of `facet.description` + deterministic `locations[]` grounding
//! - Deterministic `moment.started_at..ended_at` clamping
//! - Channel-token humanization + concurrent screen-bleed tagging
//! - Hard deterministic post-hooks + corrective-retry prompt synthesis + safe repair.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::OnceLock;

use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use solstone_core_facets::{
    ActivityRef, ComposedExperienceUpdate, ExperienceMoment, ExperienceRecord,
    experience_composition_inputs,
};
use solstone_core_format::unspaced::{self, ScriptClass};
use solstone_core_local::generate::compute_input_budget;
use solstone_core_local::plan::LOCAL_MIN_CONTEXT_TOKENS;

use crate::contract::{CommitPlan, ParsedOutput, PrePostState};
use crate::writers::WriteIntent;
use crate::{
    ExecutionContext, PreparedTalent, RuntimeOutcome, StageError, apply_template_vars, stage_error,
};

use super::detect::estimate_prompt_overhead;
use super::prefilter::{
    CorroboratedPerson, OwnerIdentity, PersonIndex, activity_segments_bounds, clamped_day_span,
    collapse_m5_subsets, collapse_whitespace, extract_corroborated_people, extract_location_hints,
    format_hm, format_iso_day, humanize_stream_label, is_live_audio_or_call,
    is_secondary_screen_stream, merge_beside_location_hint, parse_seg_bounds,
    read_segment_artifacts, row_segments, row_story_body, row_stream, strip_location_preposition,
    truncate_chars,
};

fn re_quoted_ascii() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#""[^"\n]{1,300}""#).unwrap())
}

fn re_quoted_german() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new("\u{201e}[^\u{201c}\n]{1,300}\u{201c}").unwrap())
}

fn re_quoted_smart() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new("\u{201c}[^\u{201d}\n]{1,300}\u{201d}").unwrap())
}

fn re_quoted_guillemet() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new("\u{00ab}[^\u{00bb}\n]{1,300}\u{00bb}").unwrap())
}

fn re_quoted_cjk() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new("\u{300c}[^\u{300d}\n]{1,300}\u{300d}").unwrap())
}

fn re_quoted_cjk_double() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new("\u{300e}[^\u{300f}\n]{1,300}\u{300f}").unwrap())
}

fn re_second_person() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)\b(you|your|yours|yourself|yourselves|you're|you've|you'll|you'd)\b")
            .unwrap()
    })
}

fn re_first_person() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"\b(I|I'm|I've|I'll|I'd|my|me|mine|myself|we|we're|we've|we'll|we'd|our|ours|ourselves)\b",
        )
        .unwrap()
    })
}

fn re_speaker_literal() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?i)\bSpeaker\s+\d+\b").unwrap())
}

/// The openings of speech the journal can't place, today's and older ones.
fn someone_said_pattern() -> String {
    solstone_core_format::talent_display::someone_said_openings()
        .each_ref()
        .map(|opening| regex::escape(opening))
        .join("|")
}

fn re_verbatim_dump() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(&format!(
            r#"(?m)(^>\s|\b[A-Z][a-z]+:\s+"|\bSpeaker\s+\d+:|{}|whom the journal has not identified,\s+said:)"#,
            someone_said_pattern(),
        ))
        .unwrap()
    })
}

fn re_verbatim_dump_structural() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(&format!(
            r"(?m)(^>\s|\bSpeaker\s+\d+:|{}|whom the journal has not identified,\s+said:)",
            someone_said_pattern(),
        ))
        .unwrap()
    })
}

fn re_credential_or_sensitive() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        // Keep in lockstep with `RE_SENSITIVE` in `tools/experiences_eval/holistic.py`.
        // Order/confirmation/ticket/invoice IDs require >= 5 chars with at least one digit
        // so `(?i)` never matches ordinary lowercase prose (`order (takeout)`, `order notice`)
        // or 4-digit years (`invoice (2026)`).
        Regex::new(concat!(
            r"(?i)(",
            r"\b(?:(?:gate|pin|pass|access|door|entry|keypad|restroom|bathroom|lock|wifi|wi-fi)\s*(?:code|pin)|passcode|password)\s*",
            r"(?:(?:is|:|#)?\s*[#*]?\d{3,8}(?:[#*]|\b)|(?:is|:)?\s*\(\s*[#*]?\d{3,8}[#*]?\s*\))",
            r"|\bpin\s*(?:(?:is|:|#)\s*[#*]?\d{3,8}(?:[#*]|\b)|\(\s*[#*]?\d{3,8}[#*]?\s*\)|[#*]?\d{4,8}(?:[#*]|\b))",
            r"|\b(?:order|confirmation|ticket|invoice)\s*",
            r"(?:(?:#|:|\b(?:number|id|code|no)\b|\bno\.)\s*[:#]?\s*",
            r"(?:\d[A-Z0-9-]{4,}|[A-Z-]\d[A-Z0-9-]{3,}|[A-Z-]{2}\d[A-Z0-9-]{2,}|[A-Z-]{3}\d[A-Z0-9-]+|[A-Z-]{4,}\d[A-Z0-9-]*)\b",
            r"|(?:(?:#|:|\b(?:number|id|code|no)\b|\bno\.)\s*)?\(\s*#?",
            r"(?:\d[A-Z0-9-]{4,}|[A-Z-]\d[A-Z0-9-]{3,}|[A-Z-]{2}\d[A-Z0-9-]{2,}|[A-Z-]{3}\d[A-Z0-9-]+|[A-Z-]{4,}\d[A-Z0-9-]*)\s*\))",
            r"|\btracking\s*(?:#|:|\b(?:number|id|no)\b|\bno\.)\s*[:#]?\s*[A-Z0-9-]{8,}\b",
            r"|\b1Z[A-Z0-9]{10,}\b",
            r"|\bsk-[A-Za-z0-9_-]{16,}\b",
            r"|\b\d{3,5}\s+(?:[NSEW]\.?\s+)?[A-Z][a-z]+(?:\s+[A-Z][a-z]+){0,2}\s+(?:St|Street|Ave|Avenue|Rd|Road|Dr|Drive|Ln|Lane|Blvd|Way|Ct|Court|Pl|Place)\b",
            r")",
        ))
        .unwrap()
    })
}

fn re_raw_stream_token() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)\b(import\.image|ios_screenshots|ios_mobile|obsidian|tmux)\b").unwrap()
    })
}

fn re_generic_owner_label() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?i)\b(the\s+user|the\s+owner|this\s+person)\b").unwrap())
}

/// Remove text inside quoted spans (`"..."`, `„...“`, `“...”`, `«...»`, `「...」`, `『...』`)
/// before checking pronouns. German `„...“` runs before English `“...”` so a German closing
/// `“` is not misread as an opening quote across adjacent quoted spans.
pub fn strip_quoted_spans(text: &str) -> String {
    let pass1 = re_quoted_ascii().replace_all(text, "\"\"");
    let pass2 = re_quoted_german().replace_all(&pass1, "\"\"");
    let pass3 = re_quoted_smart().replace_all(&pass2, "\"\"");
    let pass4 = re_quoted_guillemet().replace_all(&pass3, "\"\"");
    let pass5 = re_quoted_cjk().replace_all(&pass4, "\"\"");
    re_quoted_cjk_double()
        .replace_all(&pass5, "\"\"")
        .into_owned()
}

/// Hard prose violations detected on composed Experience text.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProseViolations {
    pub second_person: Vec<String>,
    pub first_person: Vec<String>,
    pub speaker_literal: Vec<String>,
    pub verbatim_dump: Vec<String>,
    pub sensitive_leak: Vec<String>,
    pub raw_stream_tokens: Vec<String>,
    #[serde(default)]
    pub generic_owner_labels: Vec<String>,
}

/// Run deterministic hard checks over third-person English Experience prose.
pub fn inspect_prose_violations(text: &str) -> ProseViolations {
    inspect_prose_violations_for_language(text, None)
}

/// Run deterministic hard checks over third-person Experience prose.
///
/// When `output_language` is `Some(_)` (non-English output), English-lexicon
/// checks (`first_person`, `second_person`, `generic_owner_labels`, and the
/// capitalized-word `Word: "` branch of `verbatim_dump` that false-positives on
/// German capitalized nouns) are skipped so valid non-English prose never incurs
/// false corrective retries. Structural guards (`speaker_literal`,
/// `sensitive_leak`, `raw_stream_tokens`, and blockquote/`Speaker N:` dumps)
/// remain active in every language.
pub fn inspect_prose_violations_for_language(
    text: &str,
    output_language: Option<&str>,
) -> ProseViolations {
    let unquoted = strip_quoted_spans(text);
    let english_lexicon = output_language.is_none();
    let dump_re = if english_lexicon {
        re_verbatim_dump()
    } else {
        re_verbatim_dump_structural()
    };
    ProseViolations {
        second_person: if english_lexicon {
            re_second_person()
                .find_iter(&unquoted)
                .map(|m| m.as_str().to_owned())
                .collect()
        } else {
            Vec::new()
        },
        first_person: if english_lexicon {
            re_first_person()
                .find_iter(&unquoted)
                .map(|m| m.as_str().to_owned())
                .collect()
        } else {
            Vec::new()
        },
        speaker_literal: re_speaker_literal()
            .find_iter(text)
            .map(|m| m.as_str().to_owned())
            .collect(),
        verbatim_dump: dump_re
            .find_iter(text)
            .map(|m| m.as_str().to_owned())
            .collect(),
        sensitive_leak: re_credential_or_sensitive()
            .find_iter(text)
            .map(|m| m.as_str().to_owned())
            .collect(),
        raw_stream_tokens: re_raw_stream_token()
            .find_iter(text)
            .map(|m| m.as_str().to_owned())
            .collect(),
        generic_owner_labels: if english_lexicon {
            re_generic_owner_label()
                .find_iter(&unquoted)
                .map(|m| m.as_str().to_owned())
                .collect()
        } else {
            Vec::new()
        },
    }
}

fn normalize_prose_for_dedup(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        if c.is_alphanumeric() {
            for lc in c.to_lowercase() {
                out.push(lc);
            }
        } else {
            out.push(' ');
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Check whether `title` repeats or duplicates `summary`'s opening sentence.
pub fn title_duplicates_summary_opening(title: &str, summary: &str) -> bool {
    let t = normalize_prose_for_dedup(title);
    let s = normalize_prose_for_dedup(summary);
    if t.is_empty() || s.is_empty() {
        return false;
    }
    let first_sent = summary
        .trim()
        .split([
            '.', '!', '?', '\u{3002}', '\u{ff01}', '\u{ff1f}', '\u{0964}', '\u{104b}',
        ])
        .next()
        .unwrap_or("");
    let fs = normalize_prose_for_dedup(first_sent);
    t == fs || (t.chars().count() >= 20 && s.starts_with(&t))
}

/// Check whether a 1-moment experience repeats the top-level `summary` verbatim
/// (or as an `>= 80%` word-boundary prefix of `>= 40` normalized characters).
pub fn single_moment_duplicates_summary(summary: &str, moments: &[ExperienceMoment]) -> bool {
    if moments.len() != 1 {
        return false;
    }
    let s = normalize_prose_for_dedup(summary);
    let m = normalize_prose_for_dedup(&moments[0].summary);
    if s.is_empty() || m.is_empty() {
        return false;
    }
    if m == s {
        return true;
    }
    let (shorter, longer) = if m.len() <= s.len() {
        (&m, &s)
    } else {
        (&s, &m)
    };
    let short_chars = shorter.chars().count();
    let long_chars = longer.chars().count();
    short_chars >= 40
        && short_chars.saturating_mul(5) >= long_chars.saturating_mul(4)
        && longer.starts_with(shorter)
        && longer[shorter.len()..].starts_with(' ')
}

/// Decide whether a corrective retry attempt (`second`) strictly improves on
/// `first` without dropping required structure or trading a stylistic warning
/// for a hard prose/grounding defect.
pub fn should_accept_retry(
    first: &ComposedExperienceUpdate,
    first_audit: &ComposeAudit,
    second: &ComposedExperienceUpdate,
    second_audit: &ComposeAudit,
) -> bool {
    if second.title.trim().is_empty() || second.summary.trim().is_empty() {
        return false;
    }
    if !first.moments.is_empty() && second.moments.is_empty() {
        return false;
    }
    let hard_issues = |audit: &ComposeAudit| -> usize {
        let stylistic = usize::from(audit.title_duplicates_summary)
            + usize::from(audit.single_moment_duplicates_summary);
        audit.retry_reasons.len().saturating_sub(stylistic)
    };
    let first_rank = (hard_issues(first_audit), first_audit.retry_reasons.len());
    let second_rank = (hard_issues(second_audit), second_audit.retry_reasons.len());
    second_rank < first_rank
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SegmentExcerpt {
    pub segment_ref: String,
    pub time: String,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MediaExcerpt {
    pub media_ref: String,
    pub time: String,
    pub caption: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ComposerActivityEntry {
    pub handle: String,
    pub activity_ref: ActivityRef,
    pub day: String,
    pub start_s: i64,
    pub end_s: i64,
    pub start_hm: String,
    pub end_hm: String,
    pub duration_min: i64,
    pub stream: String,
    pub channel_label: String,
    pub activity: String,
    pub segments: Vec<String>,
    pub description: String,
    pub has_story: bool,
    pub secondary_screen_context: bool,
    pub story_or_fallback: String,
    #[serde(default)]
    pub locations: Vec<String>,
    pub topics: Vec<String>,
    pub segment_notes: Vec<SegmentExcerpt>,
    pub media_items: Vec<MediaExcerpt>,
}

/// Assembled composer input packet and validation tables for one Experience.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ComposePacket {
    pub experience_id: String,
    pub primary_facet: String,
    pub anchor_day: String,
    pub owner: OwnerIdentity,
    pub act_entries: Vec<ComposerActivityEntry>,
    pub valid_act_handles: BTreeMap<String, ActivityRef>,
    pub valid_seg_refs: BTreeSet<String>,
    pub valid_media_refs: BTreeSet<String>,
    pub corroborated_people: Vec<CorroboratedPerson>,
    /// For each corroborated person, the `ACT#` handles of the activities
    /// they were in. A person is placed only in moments citing one of these.
    #[serde(default)]
    pub person_activity_handles: BTreeMap<String, Vec<String>>,
    pub grounding_corpus: String,
    pub prompt_text: String,
    /// Active non-English output language resolved from `config/journal.json`,
    /// or `None` for English journals and English-only builds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_language: Option<String>,
    /// Evidence from the activity read, for the store at commit time.
    #[serde(default)]
    pub rewrite: solstone_core_facets::ExperienceRewrite,
}

/// Pre-state for `experience_compose` hook stage.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ComposePreState {
    /// The row the packet was built from, as it was then.
    pub loaded: solstone_core_facets::ExperienceRecord,
    pub packet: ComposePacket,
}

/// Post-processing audit report for one composer attempt.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ComposeAudit {
    pub violations: ProseViolations,
    pub title_duplicates_summary: bool,
    #[serde(default)]
    pub single_moment_duplicates_summary: bool,
    pub needs_retry: bool,
    pub retry_reasons: Vec<String>,
    pub invalid_act_refs: usize,
    pub invalid_seg_refs: usize,
    pub invalid_media_refs: usize,
    pub dropped_people: usize,
    #[serde(default)]
    pub people_outside_moment: usize,
    pub ungrounded_locations_dropped: usize,
    pub clamped_moment_timestamps: usize,
}

/// Assemble the composer packet for one Experience record, generically
/// fitted against the 32,768-token floor.
pub fn build_composer_packet(
    journal: &Path,
    experience: &ExperienceRecord,
    max_output_tokens: u32,
    overhead_tokens: u32,
) -> Result<ComposePacket, String> {
    let owner = OwnerIdentity::load(journal);
    let persons = PersonIndex::load(journal);

    let inputs =
        experience_composition_inputs(journal, experience).map_err(|error| error.to_string())?;
    let rewrite = inputs.rewrite;
    let mut deduped: Vec<(String, String, Map<String, Value>)> = Vec::new();
    for ((d, f), rows) in inputs.rows {
        for row in collapse_m5_subsets(journal, &d, rows) {
            deduped.push((d.clone(), f.clone(), row));
        }
    }
    deduped.sort_by(|a, b| {
        let sa = activity_segments_bounds(&row_segments(&a.2)).map_or(i64::MAX, |(s, _)| s);
        let sb = activity_segments_bounds(&row_segments(&b.2)).map_or(i64::MAX, |(s, _)| s);
        let ida = a.2.get("id").and_then(Value::as_str).unwrap_or("");
        let idb = b.2.get("id").and_then(Value::as_str).unwrap_or("");
        a.0.cmp(&b.0)
            .then_with(|| sa.cmp(&sb))
            .then_with(|| ida.cmp(idb))
    });

    let mut rows_by_handle: BTreeMap<String, (String, Map<String, Value>)> = deduped
        .iter()
        .enumerate()
        .map(|(idx, (d, _, r))| (act_handle(idx), (d.clone(), r.clone())))
        .collect();

    // Identify live audio/call windows so concurrent screen/desk/terminal
    // activities can be explicitly tagged as secondary screen context.
    let mut live_call_windows: Vec<(String, i64, i64)> = Vec::new();
    for (day, _facet, row) in &deduped {
        let stream = row_stream(journal, day, row);
        let act = row.get("activity").and_then(Value::as_str).unwrap_or("");
        if is_live_audio_or_call(&stream, act)
            && let Some((s, e)) = activity_segments_bounds(&row_segments(row))
        {
            live_call_windows.push((day.clone(), s, e));
        }
    }

    let mut act_entries = Vec::with_capacity(deduped.len());
    let mut valid_act_handles = BTreeMap::new();
    let mut person_activity_handles: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut valid_seg_refs = BTreeSet::new();
    let mut valid_media_refs = BTreeSet::new();
    let mut corpus_parts: Vec<String> = Vec::new();
    let mut day_beside_cache: BTreeMap<String, solstone_core_location::DayBeside> = BTreeMap::new();

    for (idx, (day, eff_facet, row)) in deduped.into_iter().enumerate() {
        let handle = act_handle(idx);
        let stream = row_stream(journal, &day, &row);
        let id = row
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        let segs = row_segments(&row);
        let Some((start_s, end_s)) = activity_segments_bounds(&segs) else {
            continue;
        };
        let duration_min = ((end_s - start_s) as f64 / 60.0).round().max(0.0) as i64;
        let act_ref = ActivityRef {
            day: day.clone(),
            stream: stream.clone(),
            id: id.clone(),
            facet: (eff_facet != experience.primary_facet).then(|| eff_facet.clone()),
        };
        valid_act_handles.insert(handle.clone(), act_ref.clone());
        // The same admission rule as the experience-wide list, applied to this
        // one activity, so a person is tied to the activities they were in.
        for person in
            extract_corroborated_people(journal, &[(day.clone(), row.clone())], &owner, &persons)
        {
            person_activity_handles
                .entry(person.entity_id)
                .or_default()
                .push(handle.clone());
        }

        let story_body = row_story_body(&row);
        let desc = row
            .get("description")
            .and_then(Value::as_str)
            .map(str::trim)
            .unwrap_or("")
            .to_owned();
        let details = row
            .get("details")
            .and_then(Value::as_str)
            .map(str::trim)
            .unwrap_or("")
            .to_owned();
        let mut topics: Vec<String> = Vec::new();
        for arr in [
            row.get("story")
                .and_then(Value::as_object)
                .and_then(|s| s.get("topics"))
                .and_then(Value::as_array),
            row.get("topics").and_then(Value::as_array),
        ]
        .into_iter()
        .flatten()
        {
            for v in arr {
                if let Some(t) = v.as_str().map(str::trim).filter(|s| !s.is_empty())
                    && !topics.iter().any(|e| e == t)
                {
                    topics.push(t.to_owned());
                }
            }
        }
        topics.truncate(8);

        let seg_stream = if stream.is_empty() {
            solstone_core_facets::STREAMLESS_REF_STREAM
        } else {
            stream.as_str()
        };
        for s in &segs {
            valid_seg_refs.insert(format!("{day}/{seg_stream}/{s}"));
        }

        // Uniform stride up to 16 segments preserving first and last.
        let max_seg_notes = 16usize;
        let inspect_indices: Vec<usize> = if segs.len() <= max_seg_notes {
            (0..segs.len()).collect()
        } else {
            let step = (segs.len() - 1) as f64 / (max_seg_notes - 1) as f64;
            (0..max_seg_notes)
                .map(|i| (i as f64 * step).round() as usize)
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect()
        };

        let mut segment_notes = Vec::new();
        let mut media_items = Vec::new();
        for si in inspect_indices {
            let s = &segs[si];
            let sref = format!("{day}/{seg_stream}/{s}");
            let art = read_segment_artifacts(journal, &day, &stream, s, &eff_facet);
            let Some((ss, se)) = parse_seg_bounds(s) else {
                continue;
            };
            if art.has_media {
                let cap = if !art.image_caption.is_empty() {
                    art.image_caption.clone()
                } else if !art.facet_activity.is_empty() {
                    art.facet_activity.clone()
                } else if !desc.is_empty() {
                    desc.clone()
                } else {
                    art.summary.clone()
                };
                media_items.push(MediaExcerpt {
                    media_ref: sref.clone(),
                    time: format_hm(ss),
                    caption: truncate_chars(&collapse_whitespace(&cap), 260),
                });
            }
            if segs.len() >= 4 || story_body.is_empty() {
                let note_txt = if !art.summary.is_empty() {
                    art.summary
                } else if !art.facet_activity.is_empty() {
                    art.facet_activity
                } else {
                    art.image_caption
                };
                if !note_txt.trim().is_empty() {
                    segment_notes.push(SegmentExcerpt {
                        segment_ref: sref,
                        time: format!("{}-{}", format_hm(ss), format_hm(se)),
                        text: truncate_chars(&collapse_whitespace(&note_txt), 280),
                    });
                }
            }
        }

        let story_or_fallback = if !story_body.is_empty() {
            story_body.clone()
        } else {
            let mut fb_parts = Vec::new();
            if !desc.is_empty() {
                fb_parts.push(desc.clone());
            }
            if !details.is_empty() && details != desc {
                fb_parts.push(details.clone());
            }
            for mi in &media_items {
                if !mi.caption.is_empty() && !fb_parts.contains(&mi.caption) {
                    fb_parts.push(format!("Image caption: {}", mi.caption));
                }
            }
            if fb_parts.is_empty() {
                let act = row
                    .get("activity")
                    .and_then(Value::as_str)
                    .unwrap_or("activity");
                format!("({act} via {})", humanize_stream_label(&stream))
            } else {
                fb_parts.join(" | ")
            }
        };

        // Tag concurrent desktop/screen/terminal activities overlapping a live call/audio window.
        let secondary_screen_context = is_secondary_screen_stream(&stream)
            && live_call_windows
                .iter()
                .any(|(lday, ls, le)| lday == &day && start_s <= *le + 120 && end_s >= *ls - 120);

        // Collect grounded physical locations from explicit row fields AND DayBeside
        // (honoring hidden places via PlaceStore::read_strict and never emitting coordinates).
        let mut locations = extract_location_hints(&row);
        let beside = day_beside_cache
            .entry(day.clone())
            .or_insert_with(|| solstone_core_location::DayBeside::read(journal, &day))
            .beside(
                clamped_day_span(start_s, end_s),
                (!stream.is_empty()).then_some(stream.as_str()),
            );
        merge_beside_location_hint(&mut locations, beside.as_ref());

        let activity = row
            .get("activity")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        let channel_label = humanize_stream_label(&stream);

        act_entries.push(ComposerActivityEntry {
            handle,
            activity_ref: act_ref,
            day,
            start_s,
            end_s,
            start_hm: format_hm(start_s),
            end_hm: format_hm(end_s),
            duration_min,
            stream,
            channel_label,
            activity,
            segments: segs,
            description: desc,
            has_story: !story_body.is_empty(),
            secondary_screen_context,
            story_or_fallback,
            locations,
            topics,
            segment_notes,
            media_items,
        });
    }

    // Build valid_media_refs and grounding_corpus strictly from the entries visible to
    // the composer (excluding dropped unrelated secondary-screen bleed so dropped screen
    // artifacts never leak into auto-anchored media_refs or location grounding).
    let visible_entries = filter_unrelated_secondary_screen(&act_entries);
    // Someone only on a dropped screen is not one of the people here either.
    for ae in &act_entries {
        if !visible_entries.iter().any(|kept| kept.handle == ae.handle) {
            rows_by_handle.remove(&ae.handle);
            for handles in person_activity_handles.values_mut() {
                handles.retain(|handle| handle != &ae.handle);
            }
        }
    }
    person_activity_handles.retain(|_, handles| !handles.is_empty());
    let shown_rows = rows_by_handle.into_values().collect::<Vec<_>>();
    let corroborated_people = extract_corroborated_people(journal, &shown_rows, &owner, &persons);
    for ae in &visible_entries {
        if !ae.description.is_empty() {
            corpus_parts.push(ae.description.clone());
        }
        corpus_parts.push(ae.story_or_fallback.clone());
        for t in &ae.topics {
            corpus_parts.push(t.clone());
        }
        for loc in &ae.locations {
            corpus_parts.push(loc.clone());
            let base = strip_location_preposition(loc);
            if !base.is_empty() && !base.eq_ignore_ascii_case(loc) {
                corpus_parts.push(base.to_owned());
            }
        }
        for sn in &ae.segment_notes {
            corpus_parts.push(sn.text.clone());
        }
        for mi in &ae.media_items {
            valid_media_refs.insert(mi.media_ref.clone());
            corpus_parts.push(mi.caption.clone());
        }
    }

    // Keep composer packets focused and dense (capped below 7.5k packet tokens
    // and strictly within the 32k context floor) so multi-activity episodes
    // never drown the composer in redundant segment excerpts.
    const TARGET_COMPOSE_PACKET_TOKENS: u32 = 7_500;
    let grounding_corpus = corpus_parts.join("\n");
    let budget = compute_input_budget(max_output_tokens, LOCAL_MIN_CONTEXT_TOKENS)
        .saturating_sub(overhead_tokens)
        .clamp(2048, TARGET_COMPOSE_PACKET_TOKENS);
    let prompt_text = render_composer_packet_fitted(
        &owner,
        &experience.primary_facet,
        &corroborated_people,
        &person_activity_handles,
        &visible_entries,
        budget,
    );

    Ok(ComposePacket {
        experience_id: experience.id.clone(),
        primary_facet: experience.primary_facet.clone(),
        anchor_day: experience.anchor_day.clone(),
        owner,
        act_entries,
        valid_act_handles,
        valid_seg_refs,
        valid_media_refs,
        corroborated_people,
        person_activity_handles,
        grounding_corpus,
        prompt_text,
        output_language: solstone_core_journal_config::read_output_language(journal)
            .map(str::to_owned),
        rewrite,
    })
}

fn act_handle(index: usize) -> String {
    format!("ACT{}", index + 1)
}

/// What a text is about, as words or, where a language doesn't write words of four
/// letters with spaces around them, as short runs of letters.
///
/// Chinese and Japanese go by pairs of letters, leaving out hiragana, which is mostly
/// endings such as です and ました. Thai, Lao, Burmese and Khmer go by runs of four.
/// Korean goes by how a word starts, since what follows is mostly particles, and
/// leaves out the commonest verbs.
fn substantive_words(text: &str) -> BTreeSet<String> {
    let is_letter = |c: char| c.is_alphanumeric() || unspaced::is_mark(c);
    let mut found = BTreeSet::new();
    for word in text.split(|c: char| !is_letter(c)) {
        let letters = unspaced::words(word);
        let mut run: Vec<&str> = Vec::new();
        let mut size = 0;
        for letter in &letters {
            let pair = match letter.text.chars().next().map(unspaced::script_class) {
                Some(ScriptClass::Cjk)
                    if letter
                        .text
                        .starts_with(|c: char| matches!(c, '\u{3040}'..='\u{309F}')) =>
                {
                    0
                }
                Some(ScriptClass::Cjk) => 2,
                Some(ScriptClass::ThaiLao | ScriptClass::MyanmarKhmer) => 4,
                _ => 0,
            };
            if pair != size {
                run.clear();
                size = pair;
            }
            if pair == 0 {
                found.extend(spaced_word(letter.text));
                continue;
            }
            run.push(letter.text);
            if run.len() >= pair {
                found.insert(run[run.len() - pair..].concat());
            }
        }
    }
    found
}

/// A word written with spaces around it, unless it is too short or too common to say
/// what a text is about.
fn spaced_word(word: &str) -> Option<String> {
    let is_hangul = |c: char| matches!(c, '\u{AC00}'..='\u{D7A3}');
    if word.starts_with(is_hangul) {
        let start = word.chars().take(2).collect::<String>();
        return (start.chars().count() == 2
            && !matches!(
                start.as_str(),
                "했습"
                    | "있습"
                    | "합니"
                    | "됩니"
                    | "됐습"
                    | "되었"
                    | "입니"
                    | "없습"
                    | "그리"
                    | "하지"
            ))
        .then_some(start);
    }
    Some(word)
        .filter(|w| w.chars().filter(|c| c.is_alphanumeric()).count() >= 4)
        .map(str::to_lowercase)
        .filter(|w| {
            !matches!(
                w.as_str(),
                "that"
                    | "this"
                    | "with"
                    | "from"
                    | "into"
                    | "have"
                    | "were"
                    | "been"
                    | "they"
                    | "them"
                    | "their"
                    | "then"
                    | "than"
                    | "about"
                    | "after"
                    | "before"
                    | "while"
                    | "during"
                    | "when"
                    | "where"
                    | "which"
                    | "would"
                    | "could"
                    | "should"
                    | "there"
                    | "here"
                    | "some"
                    | "more"
                    | "also"
                    | "just"
                    | "only"
                    | "over"
                    | "under"
            )
        })
}

/// Filter out concurrent desktop/screen/terminal rows that share fewer than 2 substantive
/// words with the live audio/call ground truth in the same Experience so unrelated desktop
/// text never enters the composer prompt to bleed into the narrative.
fn filter_unrelated_secondary_screen(
    act_entries: &[ComposerActivityEntry],
) -> Vec<ComposerActivityEntry> {
    let live_audio_words: BTreeSet<String> = act_entries
        .iter()
        .filter(|ae| {
            !ae.secondary_screen_context && is_live_audio_or_call(&ae.stream, &ae.activity)
        })
        .flat_map(|ae| {
            let mut txt = format!("{} {}", ae.description, ae.story_or_fallback);
            for t in &ae.topics {
                txt.push(' ');
                txt.push_str(t);
            }
            substantive_words(&txt)
        })
        .collect();
    if live_audio_words.is_empty() {
        return act_entries.to_vec();
    }
    let kept: Vec<ComposerActivityEntry> = act_entries
        .iter()
        .filter(|ae| {
            if !ae.secondary_screen_context {
                return true;
            }
            let mut txt = format!("{} {}", ae.description, ae.story_or_fallback);
            for t in &ae.topics {
                txt.push(' ');
                txt.push_str(t);
            }
            let screen_words = substantive_words(&txt);
            screen_words.intersection(&live_audio_words).count() >= 2
        })
        .cloned()
        .collect();
    if kept.is_empty() {
        act_entries.to_vec()
    } else {
        kept
    }
}

fn render_composer_packet_fitted(
    owner: &OwnerIdentity,
    primary_facet: &str,
    corroborated_people: &[CorroboratedPerson],
    person_activity_handles: &BTreeMap<String, Vec<String>>,
    act_entries: &[ComposerActivityEntry],
    budget_tokens: u32,
) -> String {
    let visible_entries = filter_unrelated_secondary_screen(act_entries);
    let act_entries = &visible_entries;
    let anchor_start = act_entries
        .first()
        .map(|a| format!("{} {}", format_iso_day(&a.day), a.start_hm))
        .unwrap_or_default();
    let anchor_end = act_entries
        .iter()
        .max_by_key(|a| (a.day.as_str(), a.end_s))
        .map(|a| format!("{} {}", format_iso_day(&a.day), a.end_hm))
        .unwrap_or_default();

    // Progressive fitting schedule: keep crisp per-activity detail under the
    // packet density cap and 32k floor, tightening excerpt count and story text cleanly.
    let tiers: &[(usize, usize)] = &[
        (16, 2000),
        (10, 1400),
        (6, 1000),
        (4, 700),
        (2, 500),
        (0, 400),
        (0, 260),
    ];

    let owner_line = if owner.preferred.trim().is_empty() {
        "Owner name: (not configured — write neutrally without inventing a name or using \"Owner\" as a proper name)".to_owned()
    } else {
        format!(
            "Owner name (third person): {} (full name: {})",
            owner.preferred, owner.full_name
        )
    };
    let mut rendered = String::new();
    for &(max_notes, max_story_chars) in tiers {
        let mut lines = vec![
            owner_line.clone(),
            // Omit facet.description completely so facet-level venues never bleed.
            format!("Primary facet: {primary_facet}"),
            format!(
                "Episode span: {anchor_start} to {anchor_end} ({} activities)",
                act_entries.len()
            ),
            "Corroborated Person entities (ONLY use entity_id values from this list in people_refs; never include the owner):".to_owned(),
        ];
        if corroborated_people.is_empty() {
            lines.push("  - (none corroborated)".to_owned());
        } else {
            for cp in corroborated_people {
                lines.push(format!(
                    "  - entity_id={} | name={} | roles={}",
                    cp.entity_id,
                    cp.name,
                    cp.roles.join(",")
                ));
            }
        }
        lines.push("\nIncluded constituent activities:".to_owned());
        for ae in act_entries {
            let story_tag = if ae.has_story {
                ""
            } else {
                " [storyless-fallback]"
            };
            let screen_tag = if ae.secondary_screen_context {
                " [secondary screen context — ignore unrelated desktop text]"
            } else {
                ""
            };
            // Display humanized channel label instead of raw stream identifier.
            lines.push(format!(
                "\n[{}] {} {}-{} ({}m, {} segs) | channel={} | type={}{}{}",
                ae.handle,
                format_iso_day(&ae.day),
                ae.start_hm,
                ae.end_hm,
                ae.duration_min,
                ae.segments.len(),
                ae.channel_label,
                ae.activity,
                story_tag,
                screen_tag
            ));
            let present: Vec<&str> = corroborated_people
                .iter()
                .filter(|cp| {
                    person_activity_handles
                        .get(&cp.entity_id)
                        .is_some_and(|h| h.iter().any(|x| x == &ae.handle))
                })
                .map(|cp| cp.name.as_str())
                .collect();
            if !present.is_empty() {
                lines.push(format!("  people: {}", present.join(", ")));
            }
            if !ae.description.is_empty() {
                lines.push(format!("  description: {}", ae.description));
            }
            let content = if max_story_chars == usize::MAX {
                ae.story_or_fallback.clone()
            } else {
                truncate_chars(&ae.story_or_fallback, max_story_chars)
            };
            lines.push(format!("  content: {content}"));
            if !ae.locations.is_empty() {
                lines.push(format!(
                    "  location (device reported): {}",
                    ae.locations.join("; ")
                ));
            }
            if !ae.topics.is_empty() {
                lines.push(format!("  topics: {}", ae.topics.join(", ")));
            }
            for mi in &ae.media_items {
                lines.push(format!(
                    "  media_ref={} ({}): {}",
                    mi.media_ref, mi.time, mi.caption
                ));
            }
            if !ae.segment_notes.is_empty() && max_notes > 0 {
                let sampled: Vec<&SegmentExcerpt> = if ae.segment_notes.len() <= max_notes {
                    ae.segment_notes.iter().collect()
                } else {
                    let step = (ae.segment_notes.len() - 1) as f64 / (max_notes - 1) as f64;
                    (0..max_notes)
                        .map(|i| (i as f64 * step).round() as usize)
                        .collect::<BTreeSet<_>>()
                        .into_iter()
                        .map(|i| &ae.segment_notes[i])
                        .collect()
                };
                lines.push(
                    "  per-segment timeline excerpts (use exact segment_ref strings when anchoring moments):"
                        .to_owned(),
                );
                for sn in sampled {
                    lines.push(format!(
                        "    - segment_ref={} ({}): {}",
                        sn.segment_ref, sn.time, sn.text
                    ));
                }
            } else {
                let seg_stream = if ae.stream.is_empty() {
                    solstone_core_facets::STREAMLESS_REF_STREAM
                } else {
                    ae.stream.as_str()
                };
                let exact_srefs: Vec<String> = ae
                    .segments
                    .iter()
                    .take(16)
                    .map(|s| format!("{}/{}/{}", ae.day, seg_stream, s))
                    .collect();
                lines.push(format!("  valid segment_refs: {}", exact_srefs.join(", ")));
            }
        }
        rendered = lines.join("\n");
        if solstone_core_tokens::count(&rendered) <= budget_tokens {
            break;
        }
    }

    while solstone_core_tokens::count(&rendered) > budget_tokens && rendered.len() > 2048 {
        let target = rendered.len() * 3 / 4;
        let cut = rendered
            .char_indices()
            .take_while(|(i, _)| *i <= target)
            .last()
            .map_or(0, |(i, _)| i);
        rendered.truncate(cut);
        rendered.push_str("\n[truncated to context floor]");
    }
    rendered
}

const LOCATION_STOPWORDS: &[&str] = &[
    "the", "and", "for", "with", "from", "into", "near", "over", "under", "area", "place", "room",
    "office", "home", "house", "building", "city", "town", "street", "road", "center", "centre",
    "hall", "shop", "store", "park", "side", "north", "south", "east", "west", "local", "nearby",
];

/// Verify that a candidate physical location is grounded in the
/// included activities' text/excerpts/captions (not leaked from facet descriptions
/// or model priors).
pub fn is_location_grounded(location: &str, grounding_corpus: &str) -> bool {
    let trimmed = location.trim();
    if trimmed.is_empty() || re_credential_or_sensitive().is_match(trimmed) {
        return false;
    }
    let corpus_low = grounding_corpus.to_lowercase();
    let loc_low = trimmed.to_lowercase();
    if corpus_low.contains(&loc_low) {
        return true;
    }
    let sig_tokens: Vec<String> = loc_low
        .split(|c: char| !c.is_alphanumeric())
        .filter(|tok| tok.len() >= 3 && !LOCATION_STOPWORDS.contains(tok))
        .map(str::to_owned)
        .collect();
    if sig_tokens.is_empty() {
        return false;
    }
    let matched = sig_tokens
        .iter()
        .filter(|tok| corpus_low.contains(tok.as_str()))
        .count();
    let longest = sig_tokens.iter().max_by_key(|t| t.len()).unwrap();
    corpus_low.contains(longest.as_str()) && matched * 4 >= sig_tokens.len() * 3
}

/// Parse `YYYY-MM-DD HH:MM` or `YYYY-MM-DDTHH:MM(:SS)?` into epoch minutes for clamping.
fn parse_wall_minutes(raw: &str) -> Option<i64> {
    let trimmed = raw.trim();
    if trimmed.len() < 16 {
        return None;
    }
    let date_part = trimmed.get(0..10)?;
    let day_compact = date_part.replace('-', "");
    let date = solstone_core_time::parse_day(&day_compact)?;
    let time_part = trimmed.get(11..16)?;
    let mut parts = time_part.split(':');
    let hh: i64 = parts.next()?.parse().ok()?;
    let mm: i64 = parts.next()?.parse().ok()?;
    if !(0..=23).contains(&hh) || !(0..=59).contains(&mm) {
        return None;
    }
    let epoch = jiff::civil::date(1970, 1, 1);
    let days_since = date.duration_since(epoch).as_hours() / 24;
    Some(days_since * 1440 + hh * 60 + mm)
}

fn day_secs_to_wall_minutes(day: &str, secs: i64) -> Option<i64> {
    let date = solstone_core_time::parse_day(day)?;
    let epoch = jiff::civil::date(1970, 1, 1);
    let days_since = date.duration_since(epoch).as_hours() / 24;
    Some(days_since * 1440 + secs / 60)
}

fn format_wall_minutes(mins: i64) -> String {
    let day_offset = mins.div_euclid(1440);
    let min_of_day = mins.rem_euclid(1440);
    let epoch = jiff::civil::date(1970, 1, 1);
    let date = epoch
        .checked_add(jiff::Span::new().days(day_offset))
        .unwrap_or(epoch);
    let hh = min_of_day / 60;
    let mm = min_of_day % 60;
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}",
        date.year(),
        date.month(),
        date.day(),
        hh,
        mm
    )
}

/// Compute exact `[min_start_min, max_end_min]` for one moment from
/// its valid `segment_refs`, falling back to its valid `activity_refs`, then
/// the Experience's overall activity span.
fn moment_reference_bounds_minutes(
    srefs: &[String],
    arefs: &[ActivityRef],
    packet: &ComposePacket,
) -> Option<(i64, i64)> {
    let mut min_m = i64::MAX;
    let mut max_m = i64::MIN;
    let mut found = false;

    for sr in srefs {
        let mut parts = sr.split('/');
        if let (Some(day), Some(_stream), Some(seg)) = (parts.next(), parts.next(), parts.next())
            && let Some((ss, se)) = parse_seg_bounds(seg)
            && let (Some(ms), Some(me)) = (
                day_secs_to_wall_minutes(day, ss),
                day_secs_to_wall_minutes(day, se),
            )
        {
            min_m = min_m.min(ms);
            max_m = max_m.max(me);
            found = true;
        }
    }
    if found {
        return Some((min_m, max_m.max(min_m)));
    }

    for ar in arefs {
        if let Some(ae) = packet
            .act_entries
            .iter()
            .find(|e| e.day == ar.day && e.stream == ar.stream && e.activity_ref.id == ar.id)
            && let (Some(ms), Some(me)) = (
                day_secs_to_wall_minutes(&ae.day, ae.start_s),
                day_secs_to_wall_minutes(&ae.day, ae.end_s),
            )
        {
            min_m = min_m.min(ms);
            max_m = max_m.max(me);
            found = true;
        }
    }
    if found {
        return Some((min_m, max_m.max(min_m)));
    }

    for ae in &packet.act_entries {
        if let (Some(ms), Some(me)) = (
            day_secs_to_wall_minutes(&ae.day, ae.start_s),
            day_secs_to_wall_minutes(&ae.day, ae.end_s),
        ) {
            min_m = min_m.min(ms);
            max_m = max_m.max(me);
            found = true;
        }
    }
    found.then(|| (min_m, max_m.max(min_m)))
}

/// Post-process raw composer JSON output, enforcing location grounding,
/// moment timestamp clamping, channel/screen hygiene, and hard deterministic
/// prose/ref invariants.
pub fn postprocess_compose_output(
    raw_output: &Value,
    packet: &ComposePacket,
) -> (ComposedExperienceUpdate, ComposeAudit) {
    let mut audit = ComposeAudit::default();

    let title = raw_output
        .get("title")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_owned();
    let summary = raw_output
        .get("summary")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_owned();

    let valid_people: BTreeSet<&str> = packet
        .corroborated_people
        .iter()
        .map(|p| p.entity_id.as_str())
        .collect();
    let name_to_eid: BTreeMap<String, String> = packet
        .corroborated_people
        .iter()
        .map(|p| (p.name.trim().to_lowercase(), p.entity_id.clone()))
        .collect();

    let mut clean_people = Vec::new();
    if let Some(arr) = raw_output.get("people_refs").and_then(Value::as_array) {
        for item in arr {
            let raw = item.as_str().unwrap_or("").trim();
            let resolved = if valid_people.contains(raw) {
                Some(raw.to_owned())
            } else {
                name_to_eid.get(&raw.to_lowercase()).cloned()
            };
            if let Some(eid) = resolved
                && eid != packet.owner.entity_id
                && !clean_people.contains(&eid)
            {
                clean_people.push(eid);
            } else {
                audit.dropped_people += 1;
            }
        }
    }

    // Deterministically drop ungrounded or sensitive locations.
    let mut clean_locations = Vec::new();
    if let Some(arr) = raw_output.get("locations").and_then(Value::as_array) {
        for item in arr {
            let loc = item.as_str().unwrap_or("").trim();
            if loc.is_empty() {
                continue;
            }
            if is_location_grounded(loc, &packet.grounding_corpus) {
                if !clean_locations
                    .iter()
                    .any(|e: &String| e.eq_ignore_ascii_case(loc))
                {
                    clean_locations.push(loc.to_owned());
                }
            } else {
                audit.ungrounded_locations_dropped += 1;
            }
        }
    }
    clean_locations.truncate(4);

    let mut all_prose = vec![title.clone(), summary.clone()];
    let mut clean_moments = Vec::new();
    if let Some(arr) = raw_output.get("moments").and_then(Value::as_array) {
        for (idx, m) in arr.iter().enumerate() {
            let msum = m
                .get("summary")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim()
                .to_owned();
            if msum.is_empty() {
                continue;
            }
            all_prose.push(msum.clone());

            let mut arefs: Vec<ActivityRef> = Vec::new();
            let mut seen_a = BTreeSet::new();
            if let Some(handles) = m.get("activity_handles").and_then(Value::as_array) {
                for h in handles {
                    let hs = h.as_str().unwrap_or("").trim();
                    if let Some(aref) = packet.valid_act_handles.get(hs) {
                        let key = (aref.day.clone(), aref.stream.clone(), aref.id.clone());
                        if seen_a.insert(key) {
                            arefs.push(aref.clone());
                        }
                    } else {
                        audit.invalid_act_refs += 1;
                    }
                }
            }

            let mut srefs: Vec<String> = Vec::new();
            if let Some(arr_s) = m.get("segment_refs").and_then(Value::as_array) {
                for sv in arr_s {
                    let s = sv.as_str().unwrap_or("").trim();
                    if packet.valid_seg_refs.contains(s) {
                        if !srefs.iter().any(|e| e == s) {
                            srefs.push(s.to_owned());
                        }
                    } else {
                        audit.invalid_seg_refs += 1;
                    }
                }
            }

            let mut mrefs: Vec<String> = Vec::new();
            if let Some(arr_m) = m.get("media_refs").and_then(Value::as_array) {
                for mv in arr_m {
                    let mr = mv.as_str().unwrap_or("").trim();
                    if packet.valid_media_refs.contains(mr) {
                        if !mrefs.iter().any(|e| e == mr) {
                            mrefs.push(mr.to_owned());
                        }
                    } else {
                        audit.invalid_media_refs += 1;
                    }
                }
            }

            // If activity_refs is empty, recover from segment_refs.
            if arefs.is_empty() {
                for sr in &srefs {
                    let mut parts = sr.split('/');
                    if let (Some(day), Some(stream), Some(seg)) =
                        (parts.next(), parts.next(), parts.next())
                    {
                        for ae in &packet.act_entries {
                            let eff_stream = if ae.stream.is_empty() {
                                solstone_core_facets::STREAMLESS_REF_STREAM
                            } else {
                                ae.stream.as_str()
                            };
                            if ae.day == day
                                && (ae.stream == stream || eff_stream == stream)
                                && ae.segments.iter().any(|s| s == seg)
                            {
                                let key = (
                                    ae.activity_ref.day.clone(),
                                    ae.activity_ref.stream.clone(),
                                    ae.activity_ref.id.clone(),
                                );
                                if seen_a.insert(key) {
                                    arefs.push(ae.activity_ref.clone());
                                }
                                break;
                            }
                        }
                    }
                }
            }

            // Deterministically clamp moment started_at..ended_at to
            // referenced segment_refs / activity_refs bounds.
            let raw_start = m
                .get("started_at")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim();
            let raw_end = m
                .get("ended_at")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim();
            let (started_at, ended_at) = if let Some((min_b, max_b)) =
                moment_reference_bounds_minutes(&srefs, &arefs, packet)
            {
                let ps = parse_wall_minutes(raw_start);
                let pe = parse_wall_minutes(raw_end);
                let cs = ps.map_or(min_b, |v| v.clamp(min_b, max_b));
                let ce = pe.map_or(max_b, |v| v.clamp(cs, max_b));
                if ps != Some(cs) || pe != Some(ce) {
                    audit.clamped_moment_timestamps += 1;
                }
                (format_wall_minutes(cs), format_wall_minutes(ce))
            } else {
                (raw_start.to_owned(), raw_end.to_owned())
            };

            let mid = m
                .get("id")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .unwrap_or_else(|| format!("m{}", idx + 1));

            clean_moments.push(ExperienceMoment {
                id: mid,
                started_at,
                ended_at,
                summary: msum,
                activity_refs: arefs,
                segment_refs: srefs,
                media_refs: mrefs,
            });
        }
    }

    // Deterministically re-anchor mis-timed media_refs to the chronologically matching moment,
    // deduplicate media_refs across moments, and recover any valid included media_ref that the
    // composer omitted so co-present photos are never silently dropped.
    if !clean_moments.is_empty() {
        const MAX_MEDIA_REFS_PER_MOMENT: usize = 6;
        let media_sort_key = |mr: &str| -> (String, i64, String) {
            let mut parts = mr.split('/');
            let day = parts.next().unwrap_or("").to_owned();
            let _stream = parts.next();
            let start_s = parts
                .next()
                .and_then(parse_seg_bounds)
                .map_or(i64::MAX, |(ss, _)| ss);
            (day, start_s, mr.to_owned())
        };
        let moment_bounds: Vec<Option<(i64, i64)>> = clean_moments
            .iter()
            .map(|m| {
                let s = parse_wall_minutes(&m.started_at)?;
                let e = parse_wall_minutes(&m.ended_at).unwrap_or(s);
                Some((s, e.max(s)))
            })
            .collect();
        let best_moment_for_media =
            |mr: &str, fallback_idx: usize, move_threshold: bool, counts: &[usize]| -> usize {
                let mut parts = mr.split('/');
                let Some((day, _stream, seg)) = parts
                    .next()
                    .zip(parts.next())
                    .and_then(|(d, st)| Some((d, st, parts.next()?)))
                else {
                    return fallback_idx;
                };
                let Some((ss, _)) = parse_seg_bounds(seg) else {
                    return fallback_idx;
                };
                let Some(mr_min) = day_secs_to_wall_minutes(day, ss) else {
                    return fallback_idx;
                };
                let dist = |idx: usize| -> i64 {
                    match moment_bounds[idx] {
                        Some((s, _)) if mr_min < s => s - mr_min,
                        Some((_, e)) if mr_min > e => mr_min - e,
                        Some(_) => 0,
                        None => i64::MAX / 4,
                    }
                };
                let Some((best_i, best_d)) = (0..clean_moments.len())
                    .map(|i| (i, dist(i)))
                    .min_by_key(|&(i, d)| (d, counts[i] >= MAX_MEDIA_REFS_PER_MOMENT, i))
                else {
                    return fallback_idx;
                };
                if !move_threshold {
                    return best_i;
                }
                let cur_d = dist(fallback_idx);
                if cur_d > 10 && (best_d == 0 || best_d + 15 <= cur_d) {
                    best_i
                } else {
                    fallback_idx
                }
            };

        let mut assignments: Vec<Vec<String>> = vec![Vec::new(); clean_moments.len()];
        let mut seen_media: BTreeSet<String> = BTreeSet::new();
        for (m_idx, m) in clean_moments.iter().enumerate() {
            for mr in &m.media_refs {
                if !seen_media.insert(mr.clone()) {
                    continue;
                }
                let counts: Vec<usize> = assignments.iter().map(Vec::len).collect();
                let target_idx = if clean_moments.len() > 1 {
                    best_moment_for_media(mr, m_idx, true, &counts)
                } else {
                    0
                };
                assignments[target_idx].push(mr.clone());
            }
        }
        // Anchor any omitted valid media_ref from included photo/media activities onto
        // its chronologically closest moment in chronological order (capped at 6 per moment).
        let mut omitted: Vec<&String> = packet
            .valid_media_refs
            .iter()
            .filter(|mr| !seen_media.contains(*mr))
            .collect();
        omitted.sort_by_key(|mr| media_sort_key(mr));
        for mr in omitted {
            let counts: Vec<usize> = assignments.iter().map(Vec::len).collect();
            let target_idx = if clean_moments.len() > 1 {
                best_moment_for_media(mr, 0, false, &counts)
            } else {
                0
            };
            if assignments[target_idx].len() < MAX_MEDIA_REFS_PER_MOMENT {
                seen_media.insert(mr.clone());
                assignments[target_idx].push(mr.clone());
            }
        }
        for (m, mut assigned) in clean_moments.iter_mut().zip(assignments) {
            assigned.sort_by_key(|mr| media_sort_key(mr));
            m.media_refs = assigned;
        }
    }

    // A moment names a person only when one of its activities had them in it.
    let handle_of: BTreeMap<(&str, &str, &str), &str> = packet
        .valid_act_handles
        .iter()
        .map(|(h, a)| {
            (
                (a.day.as_str(), a.stream.as_str(), a.id.as_str()),
                h.as_str(),
            )
        })
        .collect();
    let mut outside_moment = Vec::new();
    for (idx, m) in clean_moments.iter().enumerate() {
        let moment_handles: BTreeSet<&str> = m
            .activity_refs
            .iter()
            .filter_map(|a| handle_of.get(&(a.day.as_str(), a.stream.as_str(), a.id.as_str())))
            .copied()
            .collect();
        for cp in &packet.corroborated_people {
            if !names_person(&m.summary, &cp.name) {
                continue;
            }
            let in_handles = packet
                .person_activity_handles
                .get(&cp.entity_id)
                .map(Vec::as_slice)
                .unwrap_or_default();
            if !in_handles
                .iter()
                .any(|h| moment_handles.contains(h.as_str()))
            {
                outside_moment.push(format!(
                    "moment m{} names {}, who was only in {}",
                    idx + 1,
                    cp.name,
                    if in_handles.is_empty() {
                        "none of the activities".to_owned()
                    } else {
                        in_handles.join(", ")
                    }
                ));
            }
        }
    }
    audit.people_outside_moment = outside_moment.len();

    // The experience's people are everyone admitted to an activity the composer
    // was shown, whether or not the prose happens to name them. Screen bleed
    // left out of the packet contributes no one.
    let shown: BTreeSet<String> = filter_unrelated_secondary_screen(&packet.act_entries)
        .into_iter()
        .map(|a| a.handle)
        .collect();
    for cp in &packet.corroborated_people {
        let present = packet
            .person_activity_handles
            .get(&cp.entity_id)
            .is_some_and(|h| h.iter().any(|x| shown.contains(x)));
        if present && !clean_people.iter().any(|e| e == &cp.entity_id) {
            clean_people.push(cp.entity_id.clone());
        }
    }

    let joined = all_prose.join("\n");

    // Deterministically recall corroborated Person entity_ids explicitly named in composed prose
    // (owner already excluded from packet.corroborated_people).
    let joined_low = joined.to_lowercase();
    for cp in &packet.corroborated_people {
        if clean_people.iter().any(|e| e == &cp.entity_id) {
            continue;
        }
        let full_low = cp.name.trim().to_lowercase();
        if full_low.len() >= 3 && joined_low.contains(&full_low) {
            clean_people.push(cp.entity_id.clone());
        }
    }
    let violations =
        inspect_prose_violations_for_language(&joined, packet.output_language.as_deref());
    let dup_title = title_duplicates_summary_opening(&title, &summary);
    let dup_single_moment = single_moment_duplicates_summary(&summary, &clean_moments);

    let has_owner_name = !packet.owner.preferred.trim().is_empty();
    let mut retry_reasons = Vec::new();
    if has_owner_name && !violations.second_person.is_empty() {
        let uniq: BTreeSet<&str> = violations
            .second_person
            .iter()
            .map(String::as_str)
            .collect();
        retry_reasons.push(format!(
            "unquoted 2nd-person pronouns: {}",
            uniq.into_iter().collect::<Vec<_>>().join(", ")
        ));
    }
    if !violations.first_person.is_empty() {
        let uniq: BTreeSet<&str> = violations.first_person.iter().map(String::as_str).collect();
        retry_reasons.push(format!(
            "unquoted 1st-person pronouns: {}",
            uniq.into_iter().collect::<Vec<_>>().join(", ")
        ));
    }
    if !violations.speaker_literal.is_empty() {
        retry_reasons.push(format!(
            "literal Speaker N tokens: {}",
            violations.speaker_literal.join(", ")
        ));
    }
    if !violations.verbatim_dump.is_empty() {
        retry_reasons.push("verbatim multi-speaker transcript block".to_owned());
    }
    if !violations.sensitive_leak.is_empty() {
        retry_reasons.push("sensitive credential, code, address, or order ID".to_owned());
    }
    if !violations.raw_stream_tokens.is_empty() {
        let uniq: BTreeSet<&str> = violations
            .raw_stream_tokens
            .iter()
            .map(String::as_str)
            .collect();
        retry_reasons.push(format!(
            "internal channel token leaked into prose: {}",
            uniq.into_iter().collect::<Vec<_>>().join(", ")
        ));
    }
    if has_owner_name && !violations.generic_owner_labels.is_empty() {
        let uniq: BTreeSet<&str> = violations
            .generic_owner_labels
            .iter()
            .map(String::as_str)
            .collect();
        retry_reasons.push(format!(
            "generic owner label instead of owner name: {}",
            uniq.into_iter().collect::<Vec<_>>().join(", ")
        ));
    }
    if clean_moments.len() > 5 {
        retry_reasons.push(format!(
            "too many moments ({}; maximum allowed is 5 chronological stages)",
            clean_moments.len()
        ));
    }
    if dup_title {
        retry_reasons.push("title repeats summary opening sentence".to_owned());
    }
    if dup_single_moment {
        retry_reasons.push(
            "single moment repeats the top-level summary verbatim; either split distinct chronological beats into 2+ moments or make the single moment a shorter concrete highlight distinct from the overview summary".to_owned(),
        );
    }
    for reason in outside_moment {
        retry_reasons.push(format!(
            "{reason}; name a person only in moments citing an activity whose `people:` line lists them"
        ));
    }

    audit.violations = violations;
    audit.title_duplicates_summary = dup_title;
    audit.single_moment_duplicates_summary = dup_single_moment;
    audit.needs_retry = !retry_reasons.is_empty();
    audit.retry_reasons = retry_reasons;

    let composed = ComposedExperienceUpdate {
        title,
        summary,
        locations: clean_locations,
        entity_refs: clean_people,
        moments: clean_moments,
        started_at: None,
        ended_at: None,
    };
    (composed, audit)
}

/// Build a concise 1-shot corrective retry instruction when post-hooks fire.
pub fn build_corrective_retry_suffix(audit: &ComposeAudit, owner_preferred: &str) -> String {
    let voice_rule = if owner_preferred.trim().is_empty() {
        "Write neutrally without inventing an owner name or using 'Owner' as a proper name (no unquoted I/my/me/we/our)".to_owned()
    } else {
        format!(
            "Write strictly in third person using '{}' or the appropriate pronoun (no unquoted you/your/I/my/we/our and never 'the user'/'the owner')",
            owner_preferred.trim()
        )
    };
    format!(
        "\n\nCORRECTION REQUIRED — your previous JSON draft violated mandatory rules:\n- {}\n\nRegenerate the complete JSON object fixing every issue above. {voice_rule}, no Speaker N labels, no verbatim '>' transcript dumps, no raw internal stream names (use natural words like notes/photo/terminal/screenshot), no sensitive codes/addresses/order IDs, keep `moments` to 1-5 chronological stages (max 6 key segment_refs per moment), ensure `title` is a short heading distinct from `summary`'s opening sentence, and never repeat the top-level summary verbatim as a single moment.",
        audit.retry_reasons.join("\n- "),
    )
}

/// Whether `text` names the person: their full name, or their first name
/// as a whole word (three letters or more).
fn names_person(text: &str, name: &str) -> bool {
    let low = text.to_lowercase();
    let full = name.trim().to_lowercase();
    if full.len() >= 3 && contains_word(&low, &full) {
        return true;
    }
    full.split_whitespace()
        .next()
        .is_some_and(|first| first.chars().count() >= 3 && contains_word(&low, first))
}

fn contains_word(haystack: &str, needle: &str) -> bool {
    let is_word = |c: char| c.is_alphanumeric();
    haystack.match_indices(needle).any(|(i, _)| {
        let before = haystack[..i]
            .chars()
            .next_back()
            .is_none_or(|c| !is_word(c));
        let after = haystack[i + needle.len()..]
            .chars()
            .next()
            .is_none_or(|c| !is_word(c));
        before && after
    })
}

fn coalesce_moments_to_max(moments: &mut Vec<ExperienceMoment>, max_moments: usize) {
    while moments.len() > max_moments && moments.len() >= 2 {
        // Merge the two shortest adjacent moments to preserve major chronological anchors.
        let mut merge_idx = 0usize;
        let mut best_len = usize::MAX;
        for i in 0..(moments.len() - 1) {
            let combined = moments[i].summary.len() + moments[i + 1].summary.len();
            if combined < best_len {
                best_len = combined;
                merge_idx = i;
            }
        }
        let next = moments.remove(merge_idx + 1);
        let cur = &mut moments[merge_idx];
        if next.ended_at > cur.ended_at {
            cur.ended_at = next.ended_at;
        }
        if !next.summary.is_empty() && !cur.summary.contains(&next.summary) {
            cur.summary = truncate_chars(&format!("{} {}", cur.summary, next.summary), 360);
        }
        for ar in next.activity_refs {
            if !cur.activity_refs.contains(&ar) {
                cur.activity_refs.push(ar);
            }
        }
        for sr in next.segment_refs {
            if !cur.segment_refs.contains(&sr) {
                cur.segment_refs.push(sr);
            }
        }
        for mr in next.media_refs {
            if !cur.media_refs.contains(&mr) {
                cur.media_refs.push(mr);
            }
        }
    }
    for (idx, m) in moments.iter_mut().enumerate() {
        m.id = format!("m{}", idx + 1);
    }
}

/// Replace generic owner labels and unquoted 2nd-person pronouns outside ASCII or curly double quotes.
fn repair_unquoted_owner_voice(input: &str, owner_preferred: &str) -> String {
    if owner_preferred.trim().is_empty() {
        return input.to_owned();
    }
    static RE_YOUR: OnceLock<Regex> = OnceLock::new();
    static RE_YOU: OnceLock<Regex> = OnceLock::new();
    let re_your = RE_YOUR.get_or_init(|| Regex::new(r"(?i)\byour\b").unwrap());
    let re_you = RE_YOU.get_or_init(|| Regex::new(r"(?i)\byou\b").unwrap());
    let owner_poss = format!("{owner_preferred}'s");

    let replace_chunk = |chunk: &str| -> String {
        let p1 = re_generic_owner_label().replace_all(chunk, owner_preferred);
        let p2 = re_your.replace_all(&p1, owner_poss.as_str());
        re_you.replace_all(&p2, owner_preferred).into_owned()
    };

    let mut out = String::with_capacity(input.len() + 16);
    let mut seg_start = 0usize;
    let mut in_ascii_quote = false;
    let mut curly_depth: usize = 0;

    for (idx, ch) in input.char_indices() {
        match ch {
            '"' => {
                if !in_ascii_quote && curly_depth == 0 {
                    out.push_str(&replace_chunk(&input[seg_start..idx]));
                } else {
                    out.push_str(&input[seg_start..idx]);
                }
                out.push('"');
                in_ascii_quote = !in_ascii_quote;
                seg_start = idx + ch.len_utf8();
            }
            '\u{201c}' => {
                if !in_ascii_quote && curly_depth == 0 {
                    out.push_str(&replace_chunk(&input[seg_start..idx]));
                    out.push(ch);
                    seg_start = idx + ch.len_utf8();
                }
                curly_depth += 1;
            }
            '\u{201d}' if curly_depth > 0 => {
                curly_depth -= 1;
                if !in_ascii_quote && curly_depth == 0 {
                    out.push_str(&input[seg_start..idx]);
                    out.push(ch);
                    seg_start = idx + ch.len_utf8();
                }
            }
            _ => {}
        }
    }
    if seg_start < input.len() {
        if !in_ascii_quote && curly_depth == 0 {
            out.push_str(&replace_chunk(&input[seg_start..]));
        } else {
            out.push_str(&input[seg_start..]);
        }
    }
    out
}

/// Final safe deterministic repair applied ONLY if a 1-shot retry (or single-shot commit)
/// still leaves mechanical leaks (raw internal channel tokens, sensitive patterns,
/// literal `Speaker N`, generic owner labels, unquoted 2nd-person pronouns, or >5 moments).
pub fn apply_deterministic_repair(composed: &mut ComposedExperienceUpdate) {
    apply_deterministic_repair_for_owner(composed, "");
}

/// Owner-aware variant of [`apply_deterministic_repair`] that also replaces generic
/// `"the user"` / `"the owner"` labels and unquoted 2nd-person pronouns with `owner_preferred`,
/// and enforces the `<= 5` moments ceiling.
pub fn apply_deterministic_repair_for_owner(
    composed: &mut ComposedExperienceUpdate,
    owner_preferred: &str,
) {
    apply_deterministic_repair_for_language(composed, owner_preferred, None);
}

/// Language-aware variant of [`apply_deterministic_repair_for_owner`].
///
/// For non-English output (`output_language.is_some()`), still redacts sensitive
/// patterns, enforces the `<= 5` moments ceiling, and shortens duplicate titles,
/// while skipping English-word substitutions (`"an attendee"`, English channel
/// labels, and English pronoun/`'s` replacement).
pub fn apply_deterministic_repair_for_language(
    composed: &mut ComposedExperienceUpdate,
    owner_preferred: &str,
    output_language: Option<&str>,
) {
    let english_lexicon = output_language.is_none();
    let clean_text = |input: &str| -> String {
        let s1 = re_credential_or_sensitive().replace_all(input, "[redacted]");
        if !english_lexicon {
            return collapse_whitespace(&s1);
        }
        let s2 = re_speaker_literal().replace_all(&s1, "an attendee");
        let s3 = re_raw_stream_token().replace_all(&s2, |caps: &regex::Captures<'_>| {
            humanize_stream_label(&caps[1])
        });
        let s4 = repair_unquoted_owner_voice(&s3, owner_preferred);
        collapse_whitespace(&s4)
    };
    composed.title = clean_text(&composed.title);
    composed.summary = clean_text(&composed.summary);
    for m in &mut composed.moments {
        m.summary = clean_text(&m.summary);
    }
    if composed.moments.len() > 5 {
        coalesce_moments_to_max(&mut composed.moments, 5);
    }
    if title_duplicates_summary_opening(&composed.title, &composed.summary) {
        let words: Vec<&str> = composed.title.split_whitespace().take(6).collect();
        if words.len() >= 3 {
            composed.title = words.join(" ");
        }
    }
}

// ---------------------------------------------------------------------------
// Event-driven hook stage wiring (`experience_compose`)
// ---------------------------------------------------------------------------

pub fn build_compose(
    prepared: &mut PreparedTalent,
    context: &ExecutionContext,
) -> Result<PrePostState, RuntimeOutcome> {
    let day = prepared
        .config
        .get("day")
        .and_then(Value::as_str)
        .ok_or_else(|| {
            RuntimeOutcome::StageFailed(stage_error(
                "build",
                "experience_compose",
                prepared,
                "missing anchor day",
            ))
        })?;
    let facet = prepared
        .config
        .get("facet")
        .and_then(Value::as_str)
        .ok_or_else(|| {
            RuntimeOutcome::StageFailed(stage_error(
                "build",
                "experience_compose",
                prepared,
                "missing facet",
            ))
        })?;
    let exp_id = prepared
        .config
        .get("experience_id")
        .and_then(Value::as_str)
        .ok_or_else(|| {
            RuntimeOutcome::StageFailed(stage_error(
                "build",
                "experience_compose",
                prepared,
                "missing experience_id",
            ))
        })?;
    let Some(experience) =
        solstone_core_facets::get_experience(&context.journal, facet, day, exp_id).map_err(
            |e| {
                RuntimeOutcome::StageFailed(stage_error(
                    "build",
                    "experience_compose",
                    prepared,
                    e.to_string(),
                ))
            },
        )?
    else {
        return Err(RuntimeOutcome::Skipped {
            stage: "build".to_owned(),
            talent: prepared.name.clone(),
            reason: "no_candidates".to_owned(),
        });
    };
    if experience.hidden || experience.activities.is_empty() {
        return Err(RuntimeOutcome::Skipped {
            stage: "build".to_owned(),
            talent: prepared.name.clone(),
            reason: "no_candidates".to_owned(),
        });
    }
    let max_output = prepared
        .config
        .get("max_output_tokens")
        .and_then(Value::as_u64)
        .and_then(|v| u32::try_from(v).ok())
        .unwrap_or(4096);
    let overhead = estimate_prompt_overhead(&prepared.config);
    let packet = build_composer_packet(&context.journal, &experience, max_output, overhead)
        .map_err(|e| {
            RuntimeOutcome::StageFailed(stage_error("build", "experience_compose", prepared, e))
        })?;
    if packet.act_entries.is_empty() {
        return Err(RuntimeOutcome::Skipped {
            stage: "build".to_owned(),
            talent: prepared.name.clone(),
            reason: "no_candidates".to_owned(),
        });
    }
    Ok(PrePostState::ExperienceCompose(Box::new(ComposePreState {
        loaded: experience,
        packet,
    })))
}

pub fn apply_prompt_override_compose(
    prepared: &mut PreparedTalent,
    state: &PrePostState,
) -> Result<(), StageError> {
    let PrePostState::ExperienceCompose(st) = state else {
        return Err(stage_error(
            "prompt_override",
            "experience_compose",
            prepared,
            "missing compose state",
        ));
    };
    apply_template_vars(
        &mut prepared.config,
        &Map::from_iter([(
            "experience_packet".to_owned(),
            Value::String(st.packet.prompt_text.clone()),
        )]),
    );
    Ok(())
}

/// Whether a raw composer answer has everything that saving it would replace: a
/// `title` and a `summary`, `moments` that each have a `summary`, and `locations`.
/// Empty strings and empty lists count. Anything else would be read as nothing there,
/// and clear what the Experience already holds.
pub fn has_required_compose_fields(val: &Value) -> bool {
    missing_compose_fields(val).is_empty()
}

/// What [`has_required_compose_fields`] asks for that isn't there, as the model
/// is told it.
fn missing_compose_fields(val: &Value) -> Vec<&'static str> {
    let list_of = |field: &str, valid: fn(&Value) -> bool| {
        val.get(field)
            .and_then(Value::as_array)
            .is_some_and(|items| items.iter().all(valid))
    };
    let has_summary = |item: &Value| item.get("summary").is_some_and(Value::is_string);
    [
        (
            val.get("title").is_some_and(Value::is_string),
            "`title` (text)",
        ),
        (has_summary(val), "`summary` (text)"),
        (
            list_of("moments", has_summary),
            "`moments` (a list, each with a text `summary`)",
        ),
        (
            list_of("locations", Value::is_string),
            "`locations` (a list of text, or an empty list)",
        ),
    ]
    .into_iter()
    .filter_map(|(there, field)| (!there).then_some(field))
    .collect()
}

/// One answer from the composer, and what is wrong with it.
pub struct ComposeDraft {
    pub composed: ComposedExperienceUpdate,
    pub audit: ComposeAudit,
    /// It has everything that saving it would replace.
    pub complete: bool,
}

impl ComposeDraft {
    /// Read one raw answer. An incomplete one always needs another try: it can't
    /// be saved.
    pub fn read(raw: &Value, packet: &ComposePacket) -> Self {
        let (composed, mut audit) = postprocess_compose_output(raw, packet);
        let missing = missing_compose_fields(raw);
        if !missing.is_empty() {
            audit.needs_retry = true;
            audit.retry_reasons.insert(
                0,
                format!("the JSON object was missing {}", missing.join(", ")),
            );
        }
        Self {
            composed,
            audit,
            complete: missing.is_empty(),
        }
    }

    /// Whether the corrected answer is the one to save. An incomplete answer never
    /// is, and a complete one always beats an incomplete one.
    pub fn gives_way_to(&self, corrected: &Self) -> bool {
        corrected.complete
            && (!self.complete
                || should_accept_retry(
                    &self.composed,
                    &self.audit,
                    &corrected.composed,
                    &corrected.audit,
                ))
    }
}

/// Add what must be corrected to the instruction the model reads.
pub(crate) fn ask_for_correction(prepared: &mut PreparedTalent, suffix: &str) {
    for field in ["user_instruction", "prompt"] {
        if let Some(Value::String(text)) = prepared.config.get_mut(field)
            && !text.trim().is_empty()
        {
            text.push_str(suffix);
            return;
        }
    }
}

pub fn parse_compose(
    output: &str,
    prepared: &PreparedTalent,
    _state: &PrePostState,
) -> Result<ParsedOutput, StageError> {
    let val: Value = serde_json::from_str(output).map_err(|e| {
        stage_error(
            "parse",
            "experience_compose",
            prepared,
            format!("invalid compose JSON: {e}"),
        )
    })?;
    if !has_required_compose_fields(&val) {
        return Err(stage_error(
            "parse",
            "experience_compose",
            prepared,
            "compose JSON missing required fields",
        ));
    }
    Ok(ParsedOutput::Json(val))
}

pub fn commit_compose(
    parsed: ParsedOutput,
    prepared: &PreparedTalent,
    state: &PrePostState,
) -> Result<CommitPlan, StageError> {
    let ParsedOutput::Json(val) = parsed else {
        return Err(stage_error(
            "commit",
            "experience_compose",
            prepared,
            "expected JSON output for compose",
        ));
    };
    let PrePostState::ExperienceCompose(st) = state else {
        return Err(stage_error(
            "commit",
            "experience_compose",
            prepared,
            "missing compose state",
        ));
    };
    let (mut composed, audit) = postprocess_compose_output(&val, &st.packet);
    if audit.needs_retry {
        apply_deterministic_repair_for_language(
            &mut composed,
            &st.packet.owner.preferred,
            st.packet.output_language.as_deref(),
        );
    }
    Ok(CommitPlan::Write(WriteIntent::ExperienceCompose {
        loaded: Box::new(st.loaded.clone()),
        rewrite: st.packet.rewrite.clone(),
        composed: Box::new(composed),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_composer_reads_activity_words_as_stored_through_speaker_changes() {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path();
        solstone_core_facets::create_facet(
            journal,
            "work",
            "Work",
            "Work facet",
            "#6366f1",
            "✨",
            None,
        )
        .unwrap();
        let segment = journal.join("chronicle/20260304/watch/090000_300");
        fs_write(
            &segment.join("audio.jsonl"),
            "{\"start\":\"09:00:01\",\"text\":\"Ship the garden plan.\"}\n",
        );
        // Written before attribution named anyone in the recording.
        fs_write(
            &journal.join("facets/work/activities/20260304.jsonl"),
            &format!(
                "{}\n",
                json!({"id":"call","activity":"meeting","stream":"watch","segments":["090000_300"],
                    "title":"Garden call with Ada","description":"Ada planned the garden",
                    "story":{"body":"Ada asked to ship the garden plan on Saturday."}})
            ),
        );
        let experience = solstone_core_facets::upsert_detected_experience(
            journal,
            "work",
            "20260304",
            None,
            "Garden call",
            None,
            vec![ActivityRef {
                day: "20260304".to_owned(),
                stream: "watch".to_owned(),
                id: "call".to_owned(),
                facet: None,
            }],
            "2026-03-04T09:00:00",
            "2026-03-04T09:05:00",
            "2026-03-04T10:00:00Z",
        )
        .unwrap()
        .unwrap();
        let reads = |change: &str| {
            let packet = build_composer_packet(journal, &experience, 4_096, 0).unwrap();
            assert_eq!(packet.act_entries.len(), 1, "{change}");
            assert_eq!(packet.act_entries[0].description, "Ada planned the garden");
            assert!(
                packet
                    .prompt_text
                    .contains("Ada asked to ship the garden plan on Saturday."),
                "{change}: {}",
                packet.prompt_text
            );
        };
        reads("before attribution");
        let labels = segment.join("talents/speaker_labels.json");
        let matched = json!({"sentence_id":1,"speaker":"ada","method":"acoustic","confidence":"high","attribution_policy":2});
        for (change, path, body) in [
            (
                "Ada matched on line 1",
                labels.clone(),
                json!({"attribution_policy":2,"labels":[matched.clone()]}),
            ),
            (
                "a suggestion",
                labels.clone(),
                json!({"attribution_policy":2,"labels":[matched.clone(),
                {"sentence_id":2,"speaker":null,"candidate":"bob","method":"acoustic","confidence":"medium","attribution_policy":2}]}),
            ),
            (
                "a metadata rewrite",
                labels.clone(),
                json!({"labels":[matched],"attribution_policy":2,"generated_at":"2026-03-04T10:00:00Z"}),
            ),
            (
                "an owner answer",
                segment.join("talents/owner_line_labels.json"),
                json!({"version":1,"entries":[{"source":"audio",
                "sentence_id":1,"start":"09:00:01","text_sha256":"0","speaker":"ada","set_at":"2026-03-04T10:00:00Z"}]}),
            ),
            (
                "line 1 demoted",
                labels.clone(),
                json!({"attribution_policy":2,"labels":[
                {"sentence_id":1,"speaker":null,"candidate":"ada","method":"acoustic","confidence":"medium","attribution_policy":2}]}),
            ),
        ] {
            fs_write(&path, &body.to_string());
            reads(change);
        }
    }

    fn fs_write(path: &Path, body: &str) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, body).unwrap();
    }

    #[test]
    fn locations_grounding_drops_ungrounded_venue_and_keeps_grounded_place() {
        let corpus = "Alex met Maya for lunch at Riverside Cafe and walked along River Park.";
        assert!(is_location_grounded("Riverside Cafe", corpus));
        assert!(is_location_grounded("River Park", corpus));
        assert!(!is_location_grounded("Downtown Theater", corpus));
        assert!(!is_location_grounded("1234 Oak Street", corpus));
    }

    #[test]
    fn moment_timestamps_clamp_to_referenced_segment_bounds() {
        let packet = ComposePacket {
            experience_id: "exp_20260304_demo".to_owned(),
            primary_facet: "personal".to_owned(),
            anchor_day: "20260304".to_owned(),
            owner: OwnerIdentity {
                full_name: "Alex Rivera".to_owned(),
                preferred: "Alex".to_owned(),
                entity_id: "alex".to_owned(),
                aliases: vec!["alex".to_owned(), "alex rivera".to_owned()],
            },
            act_entries: vec![ComposerActivityEntry {
                handle: "ACT1".to_owned(),
                activity_ref: ActivityRef {
                    day: "20260304".to_owned(),
                    stream: "watch".to_owned(),
                    id: "social_180000_600".to_owned(),
                    facet: None,
                },
                day: "20260304".to_owned(),
                start_s: 18 * 3600,
                end_s: 18 * 3600 + 600,
                start_hm: "18:00".to_owned(),
                end_hm: "18:10".to_owned(),
                duration_min: 10,
                stream: "watch".to_owned(),
                channel_label: "audio".to_owned(),
                activity: "social".to_owned(),
                segments: vec!["180000_600".to_owned()],
                description: "Dinner at Riverside Cafe.".to_owned(),
                has_story: true,
                secondary_screen_context: false,
                story_or_fallback: "Alex met Maya at Riverside Cafe.".to_owned(),
                locations: vec!["at Riverside Cafe".to_owned()],
                topics: vec!["dinner".to_owned()],
                segment_notes: vec![],
                media_items: vec![],
            }],
            valid_act_handles: BTreeMap::from([(
                "ACT1".to_owned(),
                ActivityRef {
                    day: "20260304".to_owned(),
                    stream: "watch".to_owned(),
                    id: "social_180000_600".to_owned(),
                    facet: None,
                },
            )]),
            valid_seg_refs: BTreeSet::from(["20260304/watch/180000_600".to_owned()]),
            valid_media_refs: BTreeSet::new(),
            corroborated_people: vec![CorroboratedPerson {
                entity_id: "maya".to_owned(),
                name: "Maya".to_owned(),
                roles: vec!["attendee".to_owned()],
                sources: vec!["voice".to_owned()],
                mentions: 1,
            }],
            person_activity_handles: BTreeMap::from([("maya".to_owned(), vec!["ACT1".to_owned()])]),
            grounding_corpus: "Alex met Maya at Riverside Cafe.".to_owned(),
            prompt_text: String::new(),
            output_language: None,
            rewrite: Default::default(),
        };

        let raw = json!({
            "title": "Dinner with Maya",
            "summary": "Alex caught up with Maya at Riverside Cafe.",
            "moments": [{
                "id": "m1",
                "started_at": "2026-03-04 17:15",
                "ended_at": "2026-03-04 20:30",
                "summary": "Alex arrived and spoke with Maya at Riverside Cafe.",
                "activity_handles": ["ACT1"],
                "segment_refs": ["20260304/watch/180000_600"],
                "media_refs": []
            }],
            "people_refs": ["maya", "alex", "ghost"],
            "locations": ["Riverside Cafe", "Unrelated Hall"]
        });

        let (composed, audit) = postprocess_compose_output(&raw, &packet);
        assert_eq!(composed.moments.len(), 1);
        assert_eq!(composed.moments[0].started_at, "2026-03-04 18:00");
        assert_eq!(composed.moments[0].ended_at, "2026-03-04 18:10");
        assert_eq!(audit.clamped_moment_timestamps, 1);
        assert_eq!(composed.entity_refs, vec!["maya"]);
        assert_eq!(composed.locations, vec!["Riverside Cafe"]);
        assert_eq!(audit.ungrounded_locations_dropped, 1);
        assert!(!audit.needs_retry);
    }

    #[test]
    fn a_moment_names_only_people_who_were_in_its_activities() {
        let act = |handle: &str, id: &str, seg: &str, start_h: i64| ComposerActivityEntry {
            handle: handle.to_owned(),
            activity_ref: ActivityRef {
                day: "20260304".to_owned(),
                stream: "watch".to_owned(),
                id: id.to_owned(),
                facet: None,
            },
            day: "20260304".to_owned(),
            start_s: start_h * 3600,
            end_s: start_h * 3600 + 600,
            start_hm: format!("{start_h:02}:00"),
            end_hm: format!("{start_h:02}:10"),
            duration_min: 10,
            stream: "watch".to_owned(),
            channel_label: "audio".to_owned(),
            activity: "social".to_owned(),
            segments: vec![seg.to_owned()],
            description: String::new(),
            has_story: true,
            secondary_screen_context: false,
            story_or_fallback: String::new(),
            locations: vec![],
            topics: vec![],
            segment_notes: vec![],
            media_items: vec![],
        };
        let act1 = act("ACT1", "social_080000_600", "080000_600", 8);
        let act2 = act("ACT2", "social_110000_600", "110000_600", 11);
        let packet = ComposePacket {
            experience_id: "exp_scope".to_owned(),
            primary_facet: "personal".to_owned(),
            anchor_day: "20260304".to_owned(),
            owner: OwnerIdentity {
                full_name: "Alex Rivera".to_owned(),
                preferred: "Alex".to_owned(),
                entity_id: "alex".to_owned(),
                aliases: vec!["alex".to_owned()],
            },
            act_entries: vec![act1.clone(), act2.clone()],
            valid_act_handles: BTreeMap::from([
                ("ACT1".to_owned(), act1.activity_ref.clone()),
                ("ACT2".to_owned(), act2.activity_ref.clone()),
            ]),
            valid_seg_refs: BTreeSet::from([
                "20260304/watch/080000_600".to_owned(),
                "20260304/watch/110000_600".to_owned(),
            ]),
            valid_media_refs: BTreeSet::new(),
            corroborated_people: vec![CorroboratedPerson {
                entity_id: "rowan_hale".to_owned(),
                name: "Rowan Hale".to_owned(),
                roles: vec!["attendee".to_owned()],
                sources: vec!["voice".to_owned()],
                mentions: 1,
            }],
            person_activity_handles: BTreeMap::from([(
                "rowan_hale".to_owned(),
                vec!["ACT2".to_owned()],
            )]),
            grounding_corpus: String::new(),
            prompt_text: String::new(),
            output_language: None,
            rewrite: Default::default(),
        };
        let raw = |first: &str| {
            json!({
                "title": "Bike repair and a late-morning talk",
                "summary": "Alex fixed a flat tire, then talked later in the morning.",
                "moments": [
                    {"id": "m1", "started_at": "2026-03-04 08:00", "ended_at": "2026-03-04 08:10",
                     "summary": first, "activity_handles": ["ACT1"],
                     "segment_refs": ["20260304/watch/080000_600"], "media_refs": []},
                    {"id": "m2", "started_at": "2026-03-04 11:00", "ended_at": "2026-03-04 11:10",
                     "summary": "Alex talked with Rowan about the week.", "activity_handles": ["ACT2"],
                     "segment_refs": ["20260304/watch/110000_600"], "media_refs": []}
                ],
                "people_refs": ["rowan_hale"],
                "locations": []
            })
        };

        let (_, audit) =
            postprocess_compose_output(&raw("Alex and Rowan fixed a flat tire."), &packet);
        assert_eq!(audit.people_outside_moment, 1);
        assert!(audit.needs_retry);
        assert!(
            audit
                .retry_reasons
                .iter()
                .any(|r| r.contains("moment m1 names Rowan Hale"))
        );

        let (composed, audit) =
            postprocess_compose_output(&raw("Alex fixed a flat tire with a friend."), &packet);
        assert_eq!(audit.people_outside_moment, 0);
        assert!(!audit.needs_retry);
        assert_eq!(composed.entity_refs, vec!["rowan_hale"]);

        // A person admitted to a cited activity stays on the experience even
        // when the model leaves them out of `people_refs` and the prose.
        let mut quiet = raw("Alex fixed a flat tire with a friend.");
        quiet["people_refs"] = json!([]);
        quiet["moments"][1]["summary"] = json!("Alex talked about the week.");
        let (composed, _) = postprocess_compose_output(&quiet, &packet);
        assert_eq!(composed.entity_refs, vec!["rowan_hale"]);

        // The packet shows who was in each activity on that activity's own block.
        let prompt = render_composer_packet_fitted(
            &packet.owner,
            "personal",
            &packet.corroborated_people,
            &packet.person_activity_handles,
            &packet.act_entries,
            4096,
        );
        let act1_block = prompt.split("[ACT2]").next().unwrap_or_default();
        let act2_block = prompt.split("[ACT2]").nth(1).unwrap_or_default();
        assert!(!act1_block.contains("people: Rowan Hale"));
        assert!(act2_block.contains("people: Rowan Hale"));

        // "Rowanberry" is not the name Rowan.
        assert!(!names_person("Alex picked rowanberry jam.", "Rowan Hale"));
        assert!(names_person("Alex met Rowan.", "Rowan Hale"));
    }

    #[test]
    fn hard_posthooks_flag_pronouns_stream_tokens_and_repair() {
        let violations = inspect_prose_violations(
            "You checked obsidian while Speaker 1 told you gate code 4829.",
        );
        assert!(!violations.second_person.is_empty());
        assert!(!violations.speaker_literal.is_empty());
        assert!(!violations.sensitive_leak.is_empty());
        assert_eq!(violations.raw_stream_tokens, vec!["obsidian"]);

        let mut comp = ComposedExperienceUpdate {
            title: "Notes check".to_owned(),
            summary: "Alex checked obsidian notes with Speaker 1 using gate code 4829.".to_owned(),
            locations: vec![],
            entity_refs: vec![],
            moments: vec![],
            started_at: None,
            ended_at: None,
        };
        apply_deterministic_repair(&mut comp);
        assert!(!comp.summary.contains("obsidian"));
        assert!(comp.summary.contains("notes"));
        assert!(!comp.summary.contains("Speaker 1"));
        assert!(!comp.summary.contains("4829"));
    }

    #[test]
    fn owner_aware_repair_fixes_generic_labels_pronouns_and_caps_moments() {
        let violations =
            inspect_prose_violations("The user met Maya and you said \"you are welcome\".");
        assert!(!violations.generic_owner_labels.is_empty());
        assert!(!violations.second_person.is_empty());

        let moments: Vec<ExperienceMoment> = (1..=8)
            .map(|i| ExperienceMoment {
                id: format!("m{i}"),
                started_at: format!("2026-03-04 1{i}:00"),
                ended_at: format!("2026-03-04 1{i}:15"),
                summary: format!("Stage {i} happened."),
                activity_refs: vec![],
                segment_refs: vec![],
                media_refs: vec![],
            })
            .collect();
        let mut comp = ComposedExperienceUpdate {
            title: "Meeting with Maya".to_owned(),
            summary: "The user reviewed plans with Maya and you said \"you are welcome\" and \u{201c}your turn\u{201d}."
                .to_owned(),
            locations: vec![],
            entity_refs: vec![],
            moments,
            started_at: None,
            ended_at: None,
        };
        apply_deterministic_repair_for_owner(&mut comp, "Alex");
        assert!(!comp.summary.to_lowercase().contains("the user"));
        assert!(comp.summary.contains("Alex reviewed plans"));
        assert!(comp.summary.contains("\"you are welcome\""));
        assert!(comp.summary.contains("\u{201c}your turn\u{201d}"));
        assert_eq!(comp.moments.len(), 5);
    }

    #[test]
    fn unrelated_secondary_screen_is_filtered_from_live_audio_packet() {
        let live = ComposerActivityEntry {
            handle: "ACT1".to_owned(),
            activity_ref: ActivityRef {
                day: "20260304".to_owned(),
                stream: "watch-audio".to_owned(),
                id: "a1".to_owned(),
                facet: None,
            },
            day: "20260304".to_owned(),
            start_s: 14 * 3600,
            end_s: 15 * 3600,
            start_hm: "14:00".to_owned(),
            end_hm: "15:00".to_owned(),
            duration_min: 60,
            stream: "watch-audio".to_owned(),
            channel_label: "audio".to_owned(),
            activity: "meeting".to_owned(),
            segments: vec!["140000_3600".to_owned()],
            description: "Bridge inspection review call with Hannah.".to_owned(),
            has_story: true,
            secondary_screen_context: false,
            story_or_fallback: "Alex and Hannah reviewed bridge inspection photos.".to_owned(),
            locations: vec![],
            topics: vec!["bridge".to_owned(), "inspection".to_owned()],
            segment_notes: vec![],
            media_items: vec![],
        };
        let bleed = ComposerActivityEntry {
            handle: "ACT2".to_owned(),
            activity_ref: ActivityRef {
                day: "20260304".to_owned(),
                stream: "screen".to_owned(),
                id: "a2".to_owned(),
                facet: None,
            },
            day: "20260304".to_owned(),
            start_s: 14 * 3600 + 900,
            end_s: 14 * 3600 + 1500,
            start_hm: "14:15".to_owned(),
            end_hm: "14:25".to_owned(),
            duration_min: 10,
            stream: "screen".to_owned(),
            channel_label: "screen".to_owned(),
            activity: "browsing".to_owned(),
            segments: vec!["141500_600".to_owned()],
            description: "Expired cloud invoice billing alert.".to_owned(),
            has_story: true,
            secondary_screen_context: true,
            story_or_fallback: "Docker container vacuum printed billing promo banner.".to_owned(),
            locations: vec![],
            topics: vec!["billing".to_owned(), "docker".to_owned()],
            segment_notes: vec![],
            media_items: vec![],
        };
        let kept = filter_unrelated_secondary_screen(&[live.clone(), bleed.clone()]);
        assert_eq!(kept.len(), 1);
        assert_eq!(kept[0].handle, "ACT1");

        // The same in writing without ASCII letters or without spaces.
        for (spoken, related, unrelated) in [
            (
                "ハンナと橋の点検写真を確認しました。",
                "橋の点検写真の一覧を開いて確認しました。",
                "請求書の期限切れ通知を表示しました。",
            ),
            (
                "我们检查了大桥的巡检照片。",
                "打开了大桥巡检照片的文件夹。",
                "显示了过期的账单提醒。",
            ),
            (
                "เราตรวจสอบภาพถ่ายสะพานด้วยกัน",
                "เปิดโฟลเดอร์ภาพถ่ายสะพาน",
                "ใบแจ้งหนี้หมดอายุแล้ว",
            ),
            (
                "Ханна проверила фотографии моста.",
                "Папка с названием «фотографии моста».",
                "Просроченный счёт за хостинг.",
            ),
            (
                "한나와 교량 점검 사진을 검토했습니다.",
                "교량 점검 사진을 열었습니다.",
                "만료된 청구서 알림이 표시되었습니다.",
            ),
        ] {
            let row = |entry: &ComposerActivityEntry, text: &str| ComposerActivityEntry {
                description: text.to_owned(),
                story_or_fallback: String::new(),
                topics: Vec::new(),
                ..entry.clone()
            };
            for (screen, kept) in [(related, 2), (unrelated, 1)] {
                assert_eq!(
                    filter_unrelated_secondary_screen(&[row(&live, spoken), row(&bleed, screen)])
                        .len(),
                    kept,
                    "{screen}"
                );
            }
        }
    }

    #[test]
    fn postprocess_anchors_omitted_valid_media_refs_and_renders_device_locations() {
        let act1 = ComposerActivityEntry {
            handle: "ACT1".to_owned(),
            activity_ref: ActivityRef {
                day: "20260304".to_owned(),
                stream: "watch".to_owned(),
                id: "social_120000_1800".to_owned(),
                facet: None,
            },
            day: "20260304".to_owned(),
            start_s: 12 * 3600,
            end_s: 12 * 3600 + 1800,
            start_hm: "12:00".to_owned(),
            end_hm: "12:30".to_owned(),
            duration_min: 30,
            stream: "watch".to_owned(),
            channel_label: "audio".to_owned(),
            activity: "social".to_owned(),
            segments: vec!["120000_1800".to_owned()],
            description: "Lunch walk in the park.".to_owned(),
            has_story: true,
            secondary_screen_context: false,
            story_or_fallback: "Alex walked through the park at noon.".to_owned(),
            locations: vec!["near Golden, Colorado".to_owned()],
            topics: vec!["walk".to_owned()],
            segment_notes: vec![],
            media_items: vec![],
        };
        let act2 = ComposerActivityEntry {
            handle: "ACT2".to_owned(),
            activity_ref: ActivityRef {
                day: "20260304".to_owned(),
                stream: "photos".to_owned(),
                id: "media_124000_0".to_owned(),
                facet: None,
            },
            day: "20260304".to_owned(),
            start_s: 12 * 3600 + 2400,
            end_s: 12 * 3600 + 2460,
            start_hm: "12:40".to_owned(),
            end_hm: "12:41".to_owned(),
            duration_min: 1,
            stream: "photos".to_owned(),
            channel_label: "photo".to_owned(),
            activity: "media".to_owned(),
            segments: vec!["124000_0".to_owned()],
            description: "Trailhead view photo.".to_owned(),
            has_story: false,
            secondary_screen_context: false,
            story_or_fallback: "Image caption: Sunny trailhead overlook.".to_owned(),
            locations: vec!["at Lookout Mountain".to_owned()],
            topics: vec![],
            segment_notes: vec![],
            media_items: vec![MediaExcerpt {
                media_ref: "20260304/photos/124000_0".to_owned(),
                time: "12:40".to_owned(),
                caption: "Sunny trailhead overlook.".to_owned(),
            }],
        };
        let owner = OwnerIdentity {
            full_name: "Alex Rivera".to_owned(),
            preferred: "Alex".to_owned(),
            entity_id: "alex".to_owned(),
            aliases: vec!["alex".to_owned()],
        };
        let prompt = render_composer_packet_fitted(
            &owner,
            "personal",
            &[],
            &BTreeMap::new(),
            &[act1.clone(), act2.clone()],
            4096,
        );
        assert!(prompt.contains("location (device reported): near Golden, Colorado"));
        assert!(prompt.contains("location (device reported): at Lookout Mountain"));

        // The walk goes on after the photo, so the episode ends when the walk does.
        let longer_walk = ComposerActivityEntry {
            end_s: 13 * 3600,
            end_hm: "13:00".to_owned(),
            ..act1.clone()
        };
        let prompt = render_composer_packet_fitted(
            &owner,
            "personal",
            &[],
            &BTreeMap::new(),
            &[longer_walk, act2.clone()],
            4096,
        );
        assert!(
            prompt.contains("Episode span: 2026-03-04 12:00 to 2026-03-04 13:00 (2 activities)"),
            "{prompt}"
        );

        let packet = ComposePacket {
            experience_id: "exp_photo".to_owned(),
            primary_facet: "personal".to_owned(),
            anchor_day: "20260304".to_owned(),
            owner,
            act_entries: vec![act1.clone(), act2.clone()],
            valid_act_handles: BTreeMap::from([
                ("ACT1".to_owned(), act1.activity_ref.clone()),
                ("ACT2".to_owned(), act2.activity_ref.clone()),
            ]),
            valid_seg_refs: BTreeSet::from([
                "20260304/watch/120000_1800".to_owned(),
                "20260304/photos/124000_0".to_owned(),
            ]),
            valid_media_refs: BTreeSet::from(["20260304/photos/124000_0".to_owned()]),
            corroborated_people: vec![],
            person_activity_handles: BTreeMap::new(),
            grounding_corpus:
                "Alex walked through the park.\nnear Golden, Colorado\nGolden, Colorado\nat Lookout Mountain\nLookout Mountain"
                    .to_owned(),
            prompt_text: prompt,
            output_language: None,
            rewrite: Default::default(),
        };
        // Composer omitted media_refs from both moments; postprocess must anchor the photo onto m2.
        let raw = json!({
            "title": "Midday Walk to Lookout Mountain",
            "summary": "Alex walked through the park and stopped at Lookout Mountain.",
            "moments": [
                {
                    "id": "m1",
                    "started_at": "2026-03-04 12:00",
                    "ended_at": "2026-03-04 12:30",
                    "summary": "Alex walked through the park.",
                    "activity_handles": ["ACT1"],
                    "segment_refs": ["20260304/watch/120000_1800"],
                    "media_refs": []
                },
                {
                    "id": "m2",
                    "started_at": "2026-03-04 12:40",
                    "ended_at": "2026-03-04 12:41",
                    "summary": "Alex photographed the trailhead overlook.",
                    "activity_handles": ["ACT2"],
                    "segment_refs": ["20260304/photos/124000_0"],
                    "media_refs": []
                }
            ],
            "people_refs": [],
            "locations": ["Golden, Colorado", "Lookout Mountain"]
        });
        let (composed, _audit) = postprocess_compose_output(&raw, &packet);
        assert_eq!(
            composed.locations,
            vec!["Golden, Colorado", "Lookout Mountain"]
        );
        assert!(composed.moments[0].media_refs.is_empty());
        assert_eq!(
            composed.moments[1].media_refs,
            vec!["20260304/photos/124000_0"]
        );
    }

    #[test]
    fn sensitive_code_guard_catches_codes_and_order_ids_with_balanced_redaction() {
        let positives = [
            (
                "Alex used bathroom code (4829) at the cafe.",
                "Alex used [redacted] at the cafe.",
            ),
            (
                "Alex entered door code: (4829) inside.",
                "Alex entered [redacted] inside.",
            ),
            (
                "The bathroom code is (3589) upstairs.",
                "The [redacted] upstairs.",
            ),
            (
                "Alex typed door code (4829#) quickly.",
                "Alex typed [redacted] quickly.",
            ),
            ("Keypad code #5678 worked.", "[redacted] worked."),
            ("Keypad code 1234# worked.", "[redacted] worked."),
            (
                "Alex shared wifi code 9012 with guests.",
                "Alex shared [redacted] with guests.",
            ),
            (
                "Gate code 4829 opened the entry.",
                "[redacted] opened the entry.",
            ),
            (
                "Alex entered PIN: 4829 on arrival.",
                "Alex entered [redacted] on arrival.",
            ),
            (
                "Alex used door PIN (4829) to enter.",
                "Alex used [redacted] to enter.",
            ),
            (
                "Alex checked repair order (15604) today.",
                "Alex checked repair [redacted] today.",
            ),
            (
                "Alex referenced order: 15604 in email.",
                "Alex referenced [redacted] in email.",
            ),
            (
                "Alex referenced order no. (15604) in email.",
                "Alex referenced [redacted] in email.",
            ),
            (
                "Alex referenced order no. 15604 in email.",
                "Alex referenced [redacted] in email.",
            ),
            (
                "Alex received confirmation code AB12-99 by text.",
                "Alex received [redacted] by text.",
            ),
            (
                "Alex received confirmation #AB12-99 by text.",
                "Alex received [redacted] by text.",
            ),
            (
                "Alex filed ticket (88412) with support.",
                "Alex filed [redacted] with support.",
            ),
            (
                "Alex filed ticket: 88412 with support.",
                "Alex filed [redacted] with support.",
            ),
            (
                "Alex paid invoice number 44910 yesterday.",
                "Alex paid [redacted] yesterday.",
            ),
        ];

        let owner = OwnerIdentity {
            full_name: "Alex Rivera".to_owned(),
            preferred: "Alex".to_owned(),
            entity_id: "ent_owner".to_owned(),
            aliases: vec!["alex".to_owned()],
        };
        let act1 = ComposerActivityEntry {
            handle: "ACT1".to_owned(),
            activity_ref: ActivityRef {
                day: "20260304".to_owned(),
                stream: "watch".to_owned(),
                id: "a1".to_owned(),
                facet: None,
            },
            day: "20260304".to_owned(),
            start_s: 12 * 3600,
            end_s: 12 * 3600 + 1800,
            start_hm: "12:00".to_owned(),
            end_hm: "12:30".to_owned(),
            duration_min: 30,
            stream: "watch".to_owned(),
            channel_label: "watch".to_owned(),
            activity: "errand".to_owned(),
            segments: vec!["20260304/watch/120000_1800".to_owned()],
            description: "Errand stop.".to_owned(),
            has_story: true,
            secondary_screen_context: false,
            story_or_fallback: "Alex stopped at the shop.".to_owned(),
            locations: vec![],
            topics: vec![],
            segment_notes: vec![],
            media_items: vec![],
        };
        let packet = ComposePacket {
            experience_id: "exp_sens".to_owned(),
            primary_facet: "personal".to_owned(),
            anchor_day: "20260304".to_owned(),
            owner,
            act_entries: vec![act1.clone()],
            valid_act_handles: BTreeMap::from([("ACT1".to_owned(), act1.activity_ref.clone())]),
            valid_seg_refs: BTreeSet::from(["20260304/watch/120000_1800".to_owned()]),
            valid_media_refs: BTreeSet::new(),
            corroborated_people: vec![],
            person_activity_handles: BTreeMap::new(),
            grounding_corpus: positives
                .iter()
                .map(|(s, _)| *s)
                .collect::<Vec<_>>()
                .join("\n"),
            prompt_text: String::new(),
            output_language: None,
            rewrite: Default::default(),
        };

        for (input, expected) in positives {
            // Verify postprocess_compose_output catches leaks in moments[].summary (and triggers retry)
            let raw = json!({
                "title": "Errand at the shop",
                "summary": "Alex completed an errand at the shop.",
                "moments": [{
                    "id": "m1",
                    "started_at": "2026-03-04 12:00",
                    "ended_at": "2026-03-04 12:30",
                    "summary": input,
                    "activity_handles": ["ACT1"],
                    "segment_refs": ["20260304/watch/120000_1800"],
                    "media_refs": []
                }],
                "people_refs": [],
                "locations": [input]
            });
            let (mut composed, audit) = postprocess_compose_output(&raw, &packet);
            assert!(
                !audit.violations.sensitive_leak.is_empty(),
                "expected sensitive_leak for {input:?}"
            );
            assert!(audit.needs_retry, "expected needs_retry for {input:?}");
            assert!(
                composed.locations.is_empty(),
                "sensitive location should be dropped for {input:?}"
            );
            assert!(
                !is_location_grounded(input, &packet.grounding_corpus),
                "is_location_grounded must reject {input:?}"
            );

            apply_deterministic_repair_for_owner(&mut composed, "Alex");
            assert_eq!(
                composed.moments[0].summary, expected,
                "redaction mismatch for {input:?}"
            );
        }

        // Also verify leaks in title and top-level summary trigger needs_retry.
        let raw_title_sum = json!({
            "title": "Repair order (15604) drop-off",
            "summary": "Alex entered door PIN (4829) at the shop.",
            "moments": [{
                "id": "m1",
                "started_at": "2026-03-04 12:00",
                "ended_at": "2026-03-04 12:30",
                "summary": "Alex dropped off the item.",
                "activity_handles": ["ACT1"],
                "segment_refs": ["20260304/watch/120000_1800"],
                "media_refs": []
            }],
            "people_refs": [],
            "locations": []
        });
        let (mut comp_ts, audit_ts) = postprocess_compose_output(&raw_title_sum, &packet);
        assert!(audit_ts.needs_retry);
        assert_eq!(audit_ts.violations.sensitive_leak.len(), 2);
        apply_deterministic_repair_for_owner(&mut comp_ts, "Alex");
        assert_eq!(comp_ts.title, "Repair [redacted] drop-off");
        assert_eq!(comp_ts.summary, "Alex entered [redacted] at the shop.");
    }

    #[test]
    fn sensitive_code_guard_leaves_ordinary_prose_untouched() {
        let negatives = [
            "Alex placed a lunch order (takeout) after the meeting.",
            "Alex paid the invoice (overdue) before noon.",
            "Alex submitted a support ticket (open) for review.",
            "Alex awaited confirmation (email) from the venue.",
            "Alex received an order notice in the afternoon.",
            "Alex read the invoice notice carefully.",
            "A confirmation notice arrived by evening.",
            "The order no longer applies to the current plan.",
            "Alex checked the order number later that afternoon.",
            "Alex asked for the order number from the shop.",
            "An order identified by staff was moved to pickup.",
            "Alex reviewed the invoice (2026) with accounting.",
            "Alex acted in order 2026 to plan the trip.",
            "The contractor ordered 4500 bricks for the wall.",
            "Alex discussed ticket prices for 2026 with friends.",
            "Organizers confirmed 1200 attendees for the festival.",
            "The server returned code 200 status after reload.",
            "The lock worked at 14:30 without trouble.",
            "Alex pinned 100 photos to the project board.",
            "Alex planned to pin 100 notes for review.",
            "Alex muted tracking notifications during lunch.",
        ];
        for text in negatives {
            let violations = inspect_prose_violations(text);
            assert!(
                violations.sensitive_leak.is_empty(),
                "false positive on {text:?}: {:?}",
                violations.sensitive_leak
            );
            let mut comp = ComposedExperienceUpdate {
                title: "Clean experience".to_owned(),
                summary: text.to_owned(),
                locations: vec![],
                entity_refs: vec![],
                moments: vec![ExperienceMoment {
                    id: "m1".to_owned(),
                    started_at: "2026-03-04 12:00".to_owned(),
                    ended_at: "2026-03-04 12:30".to_owned(),
                    summary: text.to_owned(),
                    activity_refs: vec![],
                    segment_refs: vec![],
                    media_refs: vec![],
                }],
                started_at: None,
                ended_at: None,
            };
            apply_deterministic_repair_for_owner(&mut comp, "Alex");
            assert_eq!(comp.summary, text);
            assert_eq!(comp.moments[0].summary, text);
        }
    }

    #[test]
    fn strip_quoted_spans_covers_non_english_delimiters_without_bridging_german_quotes() {
        assert_eq!(
            strip_quoted_spans("Elle a dit «je suis ici» puis est partie."),
            "Elle a dit \"\" puis est partie."
        );
        assert_eq!(
            strip_quoted_spans("Mina说「我明天去」和『我们一起』后离开了。"),
            "Mina说\"\"和\"\"后离开了。"
        );
        // Adjacent German „…“ spans must not bridge from the first closing “ to the second opening.
        assert_eq!(
            strip_quoted_spans("Sie sagte „Hallo“ und „Welt“ am Morgen."),
            "Sie sagte \"\" und \"\" am Morgen."
        );
    }

    #[test]
    fn non_english_output_skips_english_lexicon_guards_but_keeps_structural_checks() {
        // Spanish/French `me`, Italian sentence-initial `I` and `me`, German capitalized noun before `: "`.
        for (lang, text) in [
            ("es-419", "Mina me comentó el plan y revisó la puerta."),
            ("fr", "Elle me laisse un message avant la promenade."),
            ("it", "I vicini hanno aiutato Alex e me vicino al giardino."),
            ("de", "Mina las die Antwort: \"Donnerstag passt gut.\""),
        ] {
            let en = inspect_prose_violations_for_language(text, None);
            assert!(
                !en.first_person.is_empty() || !en.verbatim_dump.is_empty(),
                "control must fire under English rules for {lang}: {text}"
            );
            let localized = inspect_prose_violations_for_language(text, Some(lang));
            assert_eq!(localized, ProseViolations::default(), "{lang}: {text}");
        }

        // Speech the journal can't place is a dump in either wording it has had.
        for opening in solstone_core_format::talent_display::someone_said_openings() {
            let text = format!("Quel giorno. {opening} \"Va bene.\"");
            for language in [None, Some("it")] {
                let found = inspect_prose_violations_for_language(&text, language);
                assert_eq!(found.verbatim_dump, [opening.as_str()], "{language:?}");
            }
        }

        // Structural guards stay active for non-English output.
        let leak = inspect_prose_violations_for_language(
            "> Mina dijo algo\nSpeaker 1 compartió sk-abcdefghijklmnopqr en import.image.",
            Some("es-419"),
        );
        assert_eq!(leak.speaker_literal, vec!["Speaker 1"]);
        assert!(!leak.verbatim_dump.is_empty());
        assert!(!leak.sensitive_leak.is_empty());
        assert_eq!(leak.raw_stream_tokens, vec!["import.image"]);

        // Non-English deterministic repair redacts credentials without splicing English words.
        let mut comp = ComposedExperienceUpdate {
            title: "Resumen".to_owned(),
            summary: "Speaker 1 usó your sk-abcdefghijklmnopqr en import.image.".to_owned(),
            locations: vec![],
            entity_refs: vec![],
            moments: vec![],
            started_at: None,
            ended_at: None,
        };
        apply_deterministic_repair_for_language(&mut comp, "Alex", Some("es-419"));
        assert!(comp.summary.contains("[redacted]"));
        assert!(!comp.summary.contains("sk-abcdefghijklmnopqr"));
        assert!(!comp.summary.contains("an attendee"));
        assert!(!comp.summary.contains("Alex's"));
    }

    #[test]
    fn title_duplicates_summary_opening_handles_unicode_scripts() {
        assert!(!title_duplicates_summary_opening(
            "Mina 早上散步",
            "Mina 提议将花园门的维修推迟到周四。"
        ));
        assert!(title_duplicates_summary_opening(
            "Mina 早上散步",
            "Mina 早上散步。然后喝了姜茶。"
        ));
        assert!(!title_duplicates_summary_opening(
            "Mina เช้าวันใหม่",
            "Mina เลื่อนการซ่อมประตูสวนไปวันพฤหัสบดี."
        ));
    }

    #[test]
    fn empty_owner_identity_avoids_owner_rewrites_and_empty_name_retry_directives() {
        let empty_owner = OwnerIdentity {
            full_name: String::new(),
            preferred: String::new(),
            entity_id: String::new(),
            aliases: vec![],
        };
        let packet_text = render_composer_packet_fitted(
            &empty_owner,
            "personal",
            &[],
            &BTreeMap::new(),
            &[],
            4096,
        );
        assert!(packet_text.contains("Owner name: (not configured"));
        assert!(!packet_text.contains("(full name: )"));

        let packet = ComposePacket {
            experience_id: "exp-1".to_owned(),
            primary_facet: "personal".to_owned(),
            anchor_day: "20261214".to_owned(),
            owner: empty_owner,
            act_entries: vec![],
            valid_act_handles: BTreeMap::new(),
            valid_seg_refs: BTreeSet::new(),
            valid_media_refs: BTreeSet::new(),
            corroborated_people: vec![],
            person_activity_handles: BTreeMap::new(),
            grounding_corpus: String::new(),
            prompt_text: packet_text,
            output_language: None,
            rewrite: Default::default(),
        };
        let raw = json!({
            "title": "Evening walk",
            "summary": "You walked around the park while the owner noted trail repairs.",
            "locations": [],
            "people_refs": [],
            "moments": []
        });
        let (mut composed, audit) = postprocess_compose_output(&raw, &packet);
        assert!(
            !audit.needs_retry,
            "unexpected retry: {:?}",
            audit.retry_reasons
        );

        apply_deterministic_repair_for_owner(&mut composed, "");
        assert!(!composed.summary.contains("Owner"));

        let retry_audit = ComposeAudit {
            needs_retry: true,
            retry_reasons: vec!["literal Speaker N tokens: Speaker 1".to_owned()],
            ..ComposeAudit::default()
        };
        let suffix = build_corrective_retry_suffix(&retry_audit, "");
        assert!(!suffix.contains("using ''"));
        assert!(suffix.contains("without inventing an owner name"));
    }

    #[test]
    fn single_moment_duplication_detection_retry_ranking_and_repair_preservation() {
        let mk_moment = |text: &str| ExperienceMoment {
            id: "m1".to_owned(),
            started_at: "2026-12-14T16:33:00Z".to_owned(),
            ended_at: "2026-12-14T16:45:00Z".to_owned(),
            summary: text.to_owned(),
            activity_refs: vec![ActivityRef {
                day: "20261214".to_owned(),
                facet: Some("personal".to_owned()),
                stream: "audio".to_owned(),
                id: "social_163300_300".to_owned(),
            }],
            segment_refs: vec!["163300_300".to_owned()],
            media_refs: vec![],
        };

        let overview = "Alex ran errands across town and picked up groceries before returning home for dinner.";
        // Exact match (ignoring punctuation/case) flags duplication.
        assert!(single_moment_duplicates_summary(
            overview,
            &[mk_moment(overview)]
        ));
        // >=40 chars and >=80% word-boundary prefix also flags duplication.
        let near_copy =
            "Alex ran errands across town and picked up groceries before returning home";
        assert!(single_moment_duplicates_summary(
            overview,
            &[mk_moment(near_copy)]
        ));
        // Negative twins: short summary + longer expansion, long overview + short opening highlight, 2 moments.
        assert!(!single_moment_duplicates_summary(
            "Morning walk.",
            &[mk_moment(
                "Morning walk along the creek trail before buying coffee at the corner shop."
            )]
        ));
        assert!(!single_moment_duplicates_summary(
            "Alex spent the morning reviewing architecture notes, walking along the river trail, picking up coffee, and drafting the release checklist for Friday.",
            &[mk_moment(
                "Alex spent the morning reviewing architecture notes."
            )]
        ));
        assert!(!single_moment_duplicates_summary(
            overview,
            &[mk_moment(overview), mk_moment("Later unpacked groceries.")]
        ));

        // Backward-compatible Deserialize when field is absent.
        let legacy_audit: ComposeAudit = serde_json::from_value(json!({
            "violations": ProseViolations::default(),
            "title_duplicates_summary": false,
            "needs_retry": false,
            "retry_reasons": [],
            "invalid_act_refs": 0,
            "invalid_seg_refs": 0,
            "invalid_media_refs": 0,
            "dropped_people": 0,
            "ungrounded_locations_dropped": 0,
            "clamped_moment_timestamps": 0
        }))
        .unwrap();
        assert!(!legacy_audit.single_moment_duplicates_summary);

        // Postprocess + deterministic repair preserves moments[0] and its refs.
        let packet = ComposePacket {
            experience_id: "exp-dup".to_owned(),
            primary_facet: "personal".to_owned(),
            anchor_day: "20261214".to_owned(),
            owner: OwnerIdentity {
                full_name: "Alex Rivera".to_owned(),
                preferred: "Alex".to_owned(),
                entity_id: "owner".to_owned(),
                aliases: vec!["alex".to_owned()],
            },
            act_entries: vec![],
            valid_act_handles: BTreeMap::from([(
                "PE01".to_owned(),
                ActivityRef {
                    day: "20261214".to_owned(),
                    facet: Some("personal".to_owned()),
                    stream: "audio".to_owned(),
                    id: "social_163300_300".to_owned(),
                },
            )]),
            valid_seg_refs: BTreeSet::from(["163300_300".to_owned()]),
            valid_media_refs: BTreeSet::new(),
            corroborated_people: vec![],
            person_activity_handles: BTreeMap::new(),
            grounding_corpus: String::new(),
            prompt_text: String::new(),
            output_language: None,
            rewrite: Default::default(),
        };
        let raw_dup = json!({
            "title": "Afternoon errands",
            "summary": overview,
            "locations": [],
            "people_refs": [],
            "moments": [{
                "started_at": "2026-12-14T16:33:00Z",
                "ended_at": "2026-12-14T16:45:00Z",
                "summary": overview,
                "activity_handles": ["PE01"],
                "segment_refs": ["163300_300"],
                "media_refs": []
            }]
        });
        let (mut composed_dup, audit_dup) = postprocess_compose_output(&raw_dup, &packet);
        assert!(audit_dup.single_moment_duplicates_summary);
        assert!(audit_dup.needs_retry);
        let before_repair = composed_dup.clone();
        apply_deterministic_repair_for_language(&mut composed_dup, "Alex", None);
        assert_eq!(composed_dup.moments.len(), 1);
        assert_eq!(
            composed_dup.moments[0].activity_refs,
            before_repair.moments[0].activity_refs
        );
        assert_eq!(
            composed_dup.moments[0].segment_refs,
            before_repair.moments[0].segment_refs
        );

        // Retry ranking: clean fix wins; destructive empty/dropped-moment/malformed,
        // stylistic-for-hard trade, and unimproved tie are all rejected.
        let (clean_2, audit_clean_2) = postprocess_compose_output(
            &json!({
                "title": "Afternoon errands",
                "summary": overview,
                "locations": [],
                "people_refs": [],
                "moments": [{
                    "started_at": "2026-12-14T16:33:00Z",
                    "ended_at": "2026-12-14T16:45:00Z",
                    "summary": "Picked up groceries before heading home.",
                    "activity_handles": ["PE01"],
                    "segment_refs": ["163300_300"],
                    "media_refs": []
                }]
            }),
            &packet,
        );
        assert!(should_accept_retry(
            &before_repair,
            &audit_dup,
            &clean_2,
            &audit_clean_2
        ));

        for bad_retry in [
            // Drops moments to [] to silence duplication
            json!({"title": "Afternoon errands", "summary": overview, "moments": []}),
            // Empty object {}
            json!({}),
            // Empty summary
            json!({"title": "Afternoon errands", "summary": "", "moments": [{"summary": "Short."}]}),
            // Clears echo while introducing hard first_person defect
            json!({"title": "Afternoon errands", "summary": "I ran errands across town.", "moments": [{"summary": "Picked up groceries."}]}),
            // Unimproved tie (still duplicating)
            raw_dup.clone(),
        ] {
            let (cand, cand_audit) = postprocess_compose_output(&bad_retry, &packet);
            assert!(
                !should_accept_retry(&before_repair, &audit_dup, &cand, &cand_audit),
                "must reject retry: {bad_retry}"
            );
        }

        // Also reject trading repairable title_duplicates_summary for hard first_person.
        let (title_dup, audit_title_dup) = postprocess_compose_output(
            &json!({
                "title": "Alex walked to the coffee shop",
                "summary": "Alex walked to the coffee shop. Later Alex read at home.",
                "moments": [{"summary": "Stopped for an espresso."}]
            }),
            &packet,
        );
        assert!(audit_title_dup.title_duplicates_summary);
        let (hard_reg, audit_hard_reg) = postprocess_compose_output(
            &json!({
                "title": "Coffee walk",
                "summary": "I walked to the coffee shop and read at home.",
                "moments": [{"summary": "Stopped for an espresso."}]
            }),
            &packet,
        );
        assert!(!should_accept_retry(
            &title_dup,
            &audit_title_dup,
            &hard_reg,
            &audit_hard_reg
        ));
    }
}

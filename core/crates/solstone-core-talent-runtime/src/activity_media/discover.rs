// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Cross-stream candidate discovery and conservative zero-thought rules (`D1`, `D2`).
//!
//! Scans `[day - 1, day, day + 1]` visual stills normalized to UTC instants alongside
//! target `day` live non-media activities, plus bounded read-only FTS5 token nomination
//! for distant and `upload_fallback` (`material_reviewed`) stills.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use jiff::civil::Time;
use jiff::tz::TimeZone;
use serde_json::Value;
use solstone_core_entity::read_named_identity_groups;
use solstone_core_facets::activity_people::ActivityPeople;
use solstone_core_facets::{
    ActivityMediaCorrectionAction, ActivityMediaLink, ActivityMediaOrigin, ActivityMediaRelation,
    ActivityRecord, is_eligible_non_media_activity, list_admissible_activity_facets,
    read_activity_media_corrections, read_activity_records_readable,
};
use solstone_core_format::segment::{segment_start_and_end_seconds, segment_start_and_length};
use solstone_core_indexer_query::find_visual_still_token_hits;
use solstone_core_journal_io::{contained_path, read_bytes, resolve_journal_path};
use solstone_core_location::places::PlaceStore;
use solstone_core_segment::visual_still::{
    VisualStillKey, VisualStillKind, VisualStillObservation, adjacent_days,
    read_segment_visual_still, scan_day_visual_stills,
};
use solstone_core_time::parse_day;

/// Maximum distinctive literal tokens extracted per activity for FTS5 nomination.
pub const FTS_MAX_TOKENS_PER_ACTIVITY: usize = 5;
/// Maximum FTS5 candidate hits returned per activity.
pub const FTS_MAX_HITS_PER_ACTIVITY: usize = 3;
/// Minimum token length for FTS5 `material_reviewed` nomination.
const FTS_MIN_TOKEN_LEN: usize = 6;
/// Minimum normalized literal token length for D2 deterministic screenshot match.
const D2_MIN_TOKEN_LEN: usize = 8;

/// How a still relates temporally/lexically to a candidate activity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum OverlapTier {
    /// Still is inside one of the activity's own member segments.
    Member = 0,
    /// Still's trusted capture instant falls inside one of the activity's segments.
    UnionZero = 1,
    /// Still's trusted capture instant falls inside the activity's `[span_start, span_end]` gap.
    SpanZero = 2,
    /// Still's trusted capture instant is within `±15 min` of the activity span.
    Within15m = 3,
    /// Still's trusted capture instant is within `±window_min` of the activity span.
    WithinWindow = 4,
    /// Nominated via distinctive literal FTS5 token match (distant or undated).
    LexicalOnly = 5,
}

impl OverlapTier {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Member => "member",
            Self::UnionZero => "union_0m",
            Self::SpanZero => "span_0m",
            Self::Within15m => "tail_15m",
            Self::WithinWindow => "tail_window",
            Self::LexicalOnly => "lexical_fts",
        }
    }
}

/// Candidate non-media activity loaded from `facets/<facet>/activities/<day>.jsonl`.
#[derive(Debug, Clone)]
pub struct CandidateActivity {
    pub facet: String,
    pub day: String,
    pub id: String,
    pub stream: Option<String>,
    pub activity_kind: Option<String>,
    pub title: String,
    pub description: Option<String>,
    pub story: Option<String>,
    pub sense_summary: Option<String>,
    pub segment_text: Option<String>,
    pub location_hint: Option<String>,
    pub people_names: Vec<String>,
    /// Those of `people_names` that must stay out of a prompt.
    pub withheld_names: BTreeSet<String>,
    pub people_entity_ids: BTreeSet<String>,
    pub segments: Vec<String>,
    /// UTC half-open intervals `[start, end)` for resolved segments with unambiguous clock.
    pub segment_intervals_utc: Vec<(i64, i64)>,
    pub span_utc: Option<(i64, i64)>,
    pub clock_trusted: bool,
    pub local_clock_label: String,
    pub non_idle: bool,
    pub distinctive_tokens: Vec<String>,
    pub removed_keys: BTreeSet<VisualStillKey>,
    pub pinned_keys: BTreeSet<VisualStillKey>,
}

/// One candidate `(still, activity)` pair surfaced by discovery.
#[derive(Debug, Clone)]
pub struct CandidatePair {
    pub activity_idx: usize,
    pub tier: OverlapTier,
    /// Signed offset `still_utc - nearest_span_edge` (`0` inside span; negative before; positive after).
    pub signed_delta_secs: Option<i64>,
    pub abs_delta_secs: Option<i64>,
    pub clock_trusted: bool,
    pub same_device_prefix: bool,
    pub shared_facet: bool,
    pub shared_tokens: Vec<String>,
    pub shared_face_ids: Vec<String>,
}

/// Discovery and deterministic-rule outcome for one day.
#[derive(Debug)]
pub struct DayDiscovery {
    pub day: String,
    pub window_min: u32,
    pub activities: Vec<CandidateActivity>,
    pub active_stills: Vec<VisualStillObservation>,
    /// Indexes into `active_stills` whose location hint must stay out of a prompt.
    pub withheld_locations: BTreeSet<usize>,
    /// The people seen in a photo, by id, and the names noted for one that must
    /// stay out of a prompt.
    pub withheld_people: BTreeSet<String>,
    /// Map from `active_stills` index to sorted candidate pairs requiring talent judgment.
    pub talent_candidates: BTreeMap<usize, Vec<CandidatePair>>,
    /// Zero-thought deterministic links (`D1`, and `D2` when `d2_enabled`).
    pub deterministic_links: BTreeMap<(String, String), Vec<ActivityMediaLink>>,
    /// All still keys deterministically settled (`D1`/`D2` or exact 0-candidate rejects).
    pub deterministic_still_keys: BTreeSet<VisualStillKey>,
    /// All ready/eligible still keys examined on this day (deterministic + clustered).
    pub all_eligible_still_keys: BTreeSet<VisualStillKey>,
    /// Stills skipped now because they are `Pending`/`TransientFailure`/`ThinkingOff` w/o caption.
    pub deferred_still_keys: BTreeSet<VisualStillKey>,
    /// Entity display names used to annotate depicted profile-pic matches, those
    /// of hidden people too: `withheld_people` says which to leave out.
    pub entity_names: BTreeMap<String, String>,
    /// False when `indexer/journal.sqlite` existed but failed/was busy during FTS5 lookup.
    pub fts_complete: bool,
    /// Optional content-free diagnostic string if FTS5 failed.
    pub fts_error: Option<String>,
    /// Set when a facet's activities on this day couldn't be read, so its pictures
    /// have not been matched.
    pub activities_error: Option<String>,
    /// Aggregate counters for offline evaluation / inspection.
    pub duplicate_stills_collapsed: usize,
    pub unavailable_stills_skipped: usize,
    pub d1_links: usize,
    pub d2_links: usize,
}

impl DayDiscovery {
    /// Why this isn't everything on the day, if it isn't. What was found is still
    /// matched, but no saved link is taken off and the day is looked at again.
    #[must_use]
    pub fn incomplete(&self) -> Option<&str> {
        self.activities_error.as_deref().or_else(|| {
            (!self.fts_complete).then(|| {
                self.fts_error
                    .as_deref()
                    .unwrap_or("activity_media_incomplete")
            })
        })
    }
}

fn clean_opt(raw: Option<&str>) -> Option<String> {
    raw.map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

fn parse_seg_clock(seg: &str) -> Option<(Time, i64)> {
    let (times, _) = segment_start_and_end_seconds(seg)?;
    let (_, length) = segment_start_and_length(seg)?;
    Some((times.clock()?, i64::try_from(length).ok()?.max(1)))
}

/// The UTC offset a segment was captured at, when its device or photo says.
fn read_segment_offset(
    journal_root: &Path,
    owner_tz: &TimeZone,
    day: &str,
    stream: Option<&str>,
    seg: &str,
) -> Option<i32> {
    let rel = match stream {
        Some(s) if !s.is_empty() && s != "_default" => format!("chronicle/{day}/{s}/{seg}"),
        _ => format!("chronicle/{day}/{seg}"),
    };
    let dir = resolve_journal_path(journal_root, &rel).ok()?;
    let reported = solstone_core_callosum::read_reported_zone(journal_root, &dir)?;
    solstone_core_journal_config::capture_zone_view(
        day,
        seg,
        reported.tz.as_deref(),
        reported.utc_offset_seconds,
        owner_tz,
    )
    .map(|zone| zone.utc_offset_seconds)
}

fn resolve_segment_interval_utc(
    journal_root: &Path,
    owner_tz: &TimeZone,
    day: &str,
    stream: Option<&str>,
    seg: &str,
) -> Option<(i64, i64)> {
    let (time, dur) = parse_seg_clock(seg)?;
    let dt = parse_day(day)?.to_datetime(time);
    if let Some(off_secs) = read_segment_offset(journal_root, owner_tz, day, stream, seg)
        && let Ok(offset) = jiff::tz::Offset::from_seconds(off_secs)
    {
        let start = offset.to_timestamp(dt).ok()?.as_second();
        return Some((start, start.saturating_add(dur)));
    }
    // Without an explicit segment offset, reject DST fall-back / gap ambiguous wall times
    // so ambiguous clocks never produce false temporal overlap.
    let zdt = owner_tz
        .to_ambiguous_zoned_datetime(dt)
        .unambiguous()
        .ok()?;
    let start = zdt.timestamp().as_second();
    Some((start, start.saturating_add(dur)))
}

fn read_activity_segment_context(
    journal_root: &Path,
    day: &str,
    stream: Option<&str>,
    segments: &[String],
) -> (Option<String>, Option<String>, Option<String>) {
    let mut summaries = Vec::new();
    let mut text_parts = Vec::new();
    let mut location: Option<String> = None;

    for seg in segments.iter().take(6) {
        let rel = match stream {
            Some(s) if !s.is_empty() && s != "_default" => format!("chronicle/{day}/{s}/{seg}"),
            _ => format!("chronicle/{day}/{seg}"),
        };
        let Ok(dir) = contained_path(journal_root, &rel) else {
            continue;
        };
        if !dir.is_dir() {
            continue;
        }
        if let Ok(bytes) = read_bytes(dir.join("talents").join("sense.json"), vec![])
            && let Ok(val) = serde_json::from_slice::<Value>(&bytes)
            && let Some(sum) = clean_opt(
                val.get("activity_summary")
                    .or_else(|| val.get("summary"))
                    .and_then(Value::as_str),
            )
            && !summaries.contains(&sum)
        {
            summaries.push(sum);
        }
        for name in [
            "talents/screen_text.md",
            "talents/audio.md",
            "meeting_transcript.md",
            "transcript.md",
            "terminal.txt",
        ] {
            if text_parts.len() >= 3 {
                break;
            }
            if let Ok(bytes) = read_bytes(dir.join(name), vec![])
                && let Ok(s) = std::str::from_utf8(&bytes)
            {
                let trimmed = s.trim();
                if !trimmed.is_empty() {
                    let snippet: String = trimmed.chars().take(1200).collect();
                    text_parts.push(snippet);
                }
            }
        }
        if location.is_none()
            && let Ok(bytes) = read_bytes(dir.join("location.jsonl"), vec![])
            && let Ok(s) = std::str::from_utf8(&bytes)
        {
            for line in s.lines() {
                if let Ok(row) = serde_json::from_str::<Value>(line.trim())
                    && let Some(lbl) = clean_opt(
                        row.get("place")
                            .or_else(|| row.get("label"))
                            .or_else(|| row.get("name"))
                            .and_then(Value::as_str),
                    )
                {
                    location = Some(lbl);
                    break;
                }
            }
        }
    }

    let sense_summary = (!summaries.is_empty()).then(|| summaries.join(" | "));
    let segment_text = (!text_parts.is_empty()).then(|| text_parts.join("\n"));
    (sense_summary, segment_text, location)
}

fn is_stopword(lower: &str) -> bool {
    matches!(
        lower,
        "http://localhost"
            | "https://localhost"
            | "localhost"
            | "default"
            | "unknown"
            | "undefined"
            | "version"
            | "example"
            | "session"
            | "summary"
            | "morning"
            | "evening"
            | "afternoon"
            | "meeting"
            | "journal"
            | "activity"
            | "solstone"
            | "screenshot"
            | "original"
    )
}

/// Extract high-specificity literal tokens (containing a digit, path/extension separator,
/// hyphenated code, underscore identifier, or URL-like structure) for bounded FTS5 nomination
/// and D2 exact corroboration.
#[must_use]
pub fn extract_distinctive_tokens(text: &str, min_len: usize, max_tokens: usize) -> Vec<String> {
    let mut scored = BTreeMap::<String, (usize, String)>::new();
    for raw in text.split(|c: char| {
        c.is_whitespace()
            || matches!(
                c,
                '(' | ')' | '[' | ']' | '{' | '}' | '<' | '>' | '"' | '\'' | ',' | ';' | '!' | '?'
            )
    }) {
        let cleaned = raw.trim_matches(|c: char| matches!(c, '.' | ':' | '`' | '*' | '~' | '-'));
        let len = cleaned.chars().count();
        if len < min_len || len > 80 {
            continue;
        }
        let lower = cleaned.to_ascii_lowercase();
        if is_stopword(&lower) {
            continue;
        }
        let has_alpha = cleaned.chars().any(|c| c.is_ascii_alphabetic());
        if !has_alpha {
            // Avoid matching bare timestamps or pure numbers like 20261115.
            continue;
        }
        let has_digit = cleaned.chars().any(|c| c.is_ascii_digit());
        let has_struct = cleaned.contains('/')
            || cleaned.contains('\\')
            || cleaned.contains('_')
            || cleaned.contains("::")
            || (cleaned.contains('-') && (has_digit || len >= 9))
            || (cleaned.contains('.')
                && cleaned.rsplit_once('.').is_some_and(|(a, b)| {
                    a.len() >= 2
                        && (2..=5).contains(&b.len())
                        && b.chars().all(|c| c.is_ascii_alphanumeric())
                }));
        if !has_digit && !has_struct {
            continue;
        }
        // Skip ISO date/time strings like 2026-11-15T14:22:00Z.
        if cleaned.len() >= 10
            && cleaned.as_bytes()[0..4].iter().all(u8::is_ascii_digit)
            && cleaned.as_bytes().get(4) == Some(&b'-')
            && cleaned.as_bytes().get(7) == Some(&b'-')
        {
            continue;
        }
        // Specificity score: prefer longer mixed alpha+digit/code tokens.
        let score = len + usize::from(has_digit) * 6 + usize::from(has_struct) * 4;
        scored
            .entry(lower)
            .or_insert_with(|| (score, cleaned.to_owned()));
    }
    let mut items: Vec<(usize, String, String)> = scored
        .into_iter()
        .map(|(lower, (score, orig))| (score, lower, orig))
        .collect();
    items.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    items
        .into_iter()
        .take(max_tokens)
        .map(|(_, _, orig)| orig)
        .collect()
}

fn normalized_device_prefix(stream: &str) -> Option<String> {
    let trimmed = stream.trim();
    if trimmed.is_empty()
        || matches!(
            trimmed,
            "_default" | "photos" | "import.image" | "screenshots"
        )
    {
        return None;
    }
    let stripped = trimmed
        .strip_suffix("_screenshots")
        .or_else(|| trimmed.strip_suffix("_screen"))
        .or_else(|| trimmed.strip_suffix("_audio"))
        .or_else(|| trimmed.strip_suffix("_terminal"))
        .or_else(|| trimmed.strip_suffix("_browser"))
        .or_else(|| trimmed.strip_suffix("_watch"))
        .unwrap_or_else(|| trimmed.split(['_', '-', '.']).next().unwrap_or(trimmed));
    (!stripped.is_empty()).then(|| stripped.to_ascii_lowercase())
}

fn local_clock_label(segments: &[String]) -> String {
    let mut min_start: Option<u64> = None;
    let mut max_end: Option<u64> = None;
    for seg in segments {
        if let Some((start, length)) = segment_start_and_length(seg) {
            let end = start.saturating_add(length.max(1));
            min_start = Some(min_start.map_or(start, |v| v.min(start)));
            max_end = Some(max_end.map_or(end, |v| v.max(end)));
        }
    }
    match (min_start, max_end) {
        (Some(s), Some(e)) => {
            let fmt = |sec: u64| format!("{:02}:{:02}", (sec / 3600) % 24, (sec % 3600) / 60);
            format!("{}-{}", fmt(s), fmt(e))
        }
        _ => "unknown".to_owned(),
    }
}

fn build_candidate_activity(
    journal_root: &Path,
    owner_tz: &TimeZone,
    people: &ActivityPeople,
    facet: &str,
    day: &str,
    row: &ActivityRecord,
) -> Option<CandidateActivity> {
    if !is_eligible_non_media_activity(journal_root, row) {
        return None;
    }
    let id = clean_opt(row.get("id").and_then(Value::as_str))?;
    let stream = clean_opt(row.get("stream").and_then(Value::as_str));
    let activity_kind = clean_opt(row.get("activity").and_then(Value::as_str));
    let title = clean_opt(row.get("title").and_then(Value::as_str)).unwrap_or_else(|| id.clone());
    let description = clean_opt(row.get("description").and_then(Value::as_str));
    let story_body = row.get("story").and_then(|v| {
        v.as_object()
            .and_then(|obj| obj.get("body"))
            .and_then(Value::as_str)
            .or_else(|| v.as_str())
    });
    let details = clean_opt(row.get("details").and_then(Value::as_str));
    let story = match (clean_opt(story_body), details) {
        (Some(s), Some(d)) if s != d => Some(format!("{s}\n{d}")),
        (Some(s), _) => Some(s),
        (None, d) => d,
    };
    let segments: Vec<String> = row
        .get("segments")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect();

    let mut intervals = Vec::new();
    let mut all_trusted = !segments.is_empty();
    for seg in &segments {
        if let Some(iv) =
            resolve_segment_interval_utc(journal_root, owner_tz, day, stream.as_deref(), seg)
        {
            intervals.push(iv);
        } else if parse_seg_clock(seg).is_some() {
            all_trusted = false;
        }
    }
    intervals.sort_unstable();
    let span_utc = if !intervals.is_empty() && all_trusted {
        let start = intervals.iter().map(|(s, _)| *s).min()?;
        let end = intervals.iter().map(|(_, e)| *e).max()?;
        Some((start, end))
    } else {
        None
    };

    let mut people_names = Vec::new();
    let mut shown_names = BTreeSet::new();
    let mut people_entity_ids = BTreeSet::new();
    if let Some(arr) = row.get("participation").and_then(Value::as_array) {
        for p in arr.iter().filter_map(Value::as_object) {
            let eid = clean_opt(p.get("entity_id").and_then(Value::as_str));
            if let Some(name) = clean_opt(p.get("name").and_then(Value::as_str)) {
                if !people.hides_person(Some(facet), &name, eid.as_deref()) {
                    shown_names.insert(name.clone());
                }
                if !people_names.contains(&name) {
                    people_names.push(name);
                }
            }
            people_entity_ids.extend(eid);
        }
    }
    let withheld_names = (people_names.iter())
        .filter(|name| !shown_names.contains(*name))
        .cloned()
        .collect();

    let (sense_summary, segment_text, location_hint) =
        read_activity_segment_context(journal_root, day, stream.as_deref(), &segments);

    let mut token_corpus = String::new();
    token_corpus.push_str(&title);
    for s in [&description, &story, &sense_summary, &segment_text]
        .into_iter()
        .flatten()
    {
        token_corpus.push('\n');
        token_corpus.push_str(s);
    }
    let distinctive_tokens = extract_distinctive_tokens(
        &token_corpus,
        FTS_MIN_TOKEN_LEN,
        FTS_MAX_TOKENS_PER_ACTIVITY,
    );

    let corrections = read_activity_media_corrections(row);
    let mut removed_keys = BTreeSet::new();
    let mut pinned_keys = BTreeSet::new();
    for c in corrections {
        match c.action {
            ActivityMediaCorrectionAction::Removed => {
                removed_keys.insert(c.key);
            }
            ActivityMediaCorrectionAction::Pinned => {
                pinned_keys.insert(c.key);
            }
        }
    }

    let non_idle = activity_kind.as_deref() != Some("idle")
        && (story.is_some() || description.is_some() || sense_summary.is_some());
    let local_clock_label = local_clock_label(&segments);

    Some(CandidateActivity {
        facet: facet.to_owned(),
        day: day.to_owned(),
        id,
        stream,
        activity_kind,
        title,
        description,
        story,
        sense_summary,
        segment_text,
        location_hint,
        people_names,
        withheld_names,
        people_entity_ids,
        segments,
        segment_intervals_utc: intervals,
        span_utc,
        clock_trusted: span_utc.is_some(),
        local_clock_label,
        non_idle,
        distinctive_tokens,
        removed_keys,
        pinned_keys,
    })
}

fn load_entity_names(journal_root: &Path) -> BTreeMap<String, String> {
    read_named_identity_groups(journal_root)
        .map(|groups| groups.names)
        .unwrap_or_default()
}

/// The stills whose location hint must not be told to a model: those taken at a
/// place the owner hid, or all of them when their places can't be read.
fn withheld_locations(journal_root: &Path, stills: &[VisualStillObservation]) -> BTreeSet<usize> {
    let hinted = || (stills.iter().enumerate()).filter(|(_, still)| still.location_hint.is_some());
    if hinted().next().is_none() {
        return BTreeSet::new();
    }
    // Only the kind of error: its text can quote what the file says.
    let places = PlaceStore::read_strict(journal_root).inspect_err(|error| {
        log::warn!(
            "photos are matched without where they were taken; hidden places couldn't be read: {:?}",
            error.kind()
        );
    });
    hinted()
        .filter(|(_, still)| match (&places, still.location_position) {
            (Ok(places), Some((lat, lon))) => places.hides(lat, lon),
            (Ok(_), None) => false,
            (Err(_), _) => true,
        })
        .map(|(index, _)| index)
        .collect()
}

/// The people seen in these photos, by id, and the names noted for them that
/// must not be told to a model: whoever the owner hid, or everyone when that
/// can't be read. A photo is in no one facet, so what any facet hides counts.
/// Whoever is seen is a person; what was noted can be a thing.
fn withheld_people(people: &ActivityPeople, stills: &[VisualStillObservation]) -> BTreeSet<String> {
    let seen = stills
        .iter()
        .flat_map(|still| &still.depicted_face_entity_ids)
        .filter(|id| people.hides_person(None, "", Some(id)));
    let noted = stills
        .iter()
        .flat_map(|still| &still.sense_entities)
        .filter(|name| people.hides(None, name, None));
    seen.chain(noted).cloned().collect()
}

fn shared_literal_tokens(
    still: &VisualStillObservation,
    act: &CandidateActivity,
    min_len: usize,
) -> Vec<String> {
    let mut still_text = String::new();
    for s in [
        &still.owner_caption,
        &still.literal_ocr,
        &still.model_description,
    ]
    .into_iter()
    .flatten()
    {
        still_text.push('\n');
        still_text.push_str(s);
    }
    let still_tokens = extract_distinctive_tokens(&still_text, min_len, 24);
    if still_tokens.is_empty() {
        return Vec::new();
    }
    let mut act_corpus = String::new();
    act_corpus.push_str(&act.title);
    for s in [
        &act.description,
        &act.story,
        &act.sense_summary,
        &act.segment_text,
    ]
    .into_iter()
    .flatten()
    {
        act_corpus.push('\n');
        act_corpus.push_str(s);
    }
    let act_lower = act_corpus.to_ascii_lowercase();
    let mut shared = Vec::new();
    let mut seen = BTreeSet::new();
    for tok in still_tokens {
        let lower = tok.to_ascii_lowercase();
        if act_lower.contains(&lower) && seen.insert(lower) {
            shared.push(tok);
        }
    }
    shared
}

fn compute_pair(
    still: &VisualStillObservation,
    act: &CandidateActivity,
    act_idx: usize,
    window_secs: i64,
    fts_token: Option<&str>,
) -> Option<CandidatePair> {
    let is_member = still.r#ref.day == act.day
        && act.stream.as_deref() == Some(still.r#ref.stream.as_str())
        && act.segments.iter().any(|s| s == &still.r#ref.segment);

    let (tier, signed_delta, abs_delta, clock_trusted) = if is_member {
        (
            OverlapTier::Member,
            Some(0),
            Some(0),
            still.clock.trusted && act.clock_trusted,
        )
    } else if still.clock.trusted
        && act.clock_trusted
        && let (Some(still_utc), Some((span_start, span_end))) =
            (still.clock.captured_at_utc, act.span_utc)
    {
        let in_segment = act
            .segment_intervals_utc
            .iter()
            .any(|&(s, e)| still_utc >= s && still_utc <= e);
        if in_segment {
            (OverlapTier::UnionZero, Some(0), Some(0), true)
        } else if still_utc >= span_start && still_utc <= span_end {
            (OverlapTier::SpanZero, Some(0), Some(0), true)
        } else {
            let signed = if still_utc < span_start {
                still_utc - span_start
            } else {
                still_utc - span_end
            };
            let abs = signed.abs();
            if abs <= 15 * 60 && abs <= window_secs {
                (OverlapTier::Within15m, Some(signed), Some(abs), true)
            } else if abs <= window_secs {
                (OverlapTier::WithinWindow, Some(signed), Some(abs), true)
            } else if fts_token.is_some() {
                (OverlapTier::LexicalOnly, Some(signed), Some(abs), true)
            } else {
                return None;
            }
        }
    } else if fts_token.is_some() {
        (OverlapTier::LexicalOnly, None, None, false)
    } else {
        return None;
    };

    let same_device_prefix = act
        .stream
        .as_deref()
        .and_then(normalized_device_prefix)
        .zip(normalized_device_prefix(&still.r#ref.stream))
        .is_some_and(|(a, b)| a == b);
    let shared_facet = still
        .sense_facets
        .iter()
        .any(|f| f.eq_ignore_ascii_case(&act.facet));
    let mut shared_tokens = shared_literal_tokens(still, act, FTS_MIN_TOKEN_LEN);
    if let Some(ft) = fts_token
        && !shared_tokens.iter().any(|t| t.eq_ignore_ascii_case(ft))
    {
        shared_tokens.push(ft.to_owned());
    }
    let shared_face_ids: Vec<String> = still
        .depicted_face_entity_ids
        .iter()
        .filter(|id| act.people_entity_ids.contains(*id))
        .cloned()
        .collect();

    Some(CandidatePair {
        activity_idx: act_idx,
        tier,
        signed_delta_secs: signed_delta,
        abs_delta_secs: abs_delta,
        clock_trusted,
        same_device_prefix,
        shared_facet,
        shared_tokens,
        shared_face_ids,
    })
}

/// Discover all candidate `(still, activity)` pairs on `day` and evaluate conservative
/// deterministic rules `D1` (explicit member segment) and `D2` (when `d2_enabled`).
///
/// A picture folder that can't be read is an error. What this finds decides which
/// saved links are taken off, so it never answers from part of the pictures.
pub fn discover_day(
    journal_root: &Path,
    day: &str,
    window_min: u32,
    policy_version: &str,
    d2_enabled: bool,
    linked_at: &str,
) -> Result<DayDiscovery, String> {
    let owner_tz = solstone_core_journal_config::owner_zone(journal_root);
    let entity_names = load_entity_names(journal_root);
    let people = ActivityPeople::load(journal_root);
    let window_secs = i64::from(window_min).saturating_mul(60);

    // 1. Load live eligible non-media activities on `day` from declared admissible facets.
    let mut activities = Vec::new();
    let mut activities_error = None;
    let facets = list_admissible_activity_facets(journal_root).map_err(|err| err.to_string())?;
    for facet in facets {
        let rows = match read_activity_records_readable(journal_root, &facet, day) {
            Ok(rows) => rows,
            Err(error) => {
                activities_error.get_or_insert_with(|| {
                    format!("activities in {facet} on {day} couldn't be read: {error}")
                });
                continue;
            }
        };
        for row in &rows {
            if let Some(cand) =
                build_candidate_activity(journal_root, &owner_tz, &people, &facet, day, row)
            {
                activities.push(cand);
            }
        }
    }
    activities.sort_by(|a, b| a.facet.cmp(&b.facet).then_with(|| a.id.cmp(&b.id)));

    // 2. Scan visual stills across `[day - 1, day, day + 1]`.
    let mut raw_stills = BTreeMap::<VisualStillKey, VisualStillObservation>::new();
    for scan_day in adjacent_days(day) {
        let stills = scan_day_visual_stills(journal_root, &scan_day)
            .map_err(|err| format!("pictures on {scan_day} couldn't be read: {err}"))?;
        for still in stills {
            raw_stills.insert(still.r#ref.key(), still);
        }
    }

    // 3. Optional read-only FTS5 nomination for `material_reviewed` and `upload_fallback`.
    let mut fts_complete = true;
    let mut fts_error = None;
    let mut fts_pairs = BTreeMap::<(VisualStillKey, usize), String>::new();
    for (act_idx, act) in activities.iter().enumerate() {
        if act.distinctive_tokens.is_empty() {
            continue;
        }
        match find_visual_still_token_hits(
            journal_root,
            &act.distinctive_tokens,
            FTS_MAX_HITS_PER_ACTIVITY,
        ) {
            Ok(Some(hits)) => {
                for hit in hits {
                    let found = read_segment_visual_still(
                        journal_root,
                        &hit.day,
                        &hit.stream,
                        &hit.segment,
                    )
                    .map_err(|err| format!("pictures on {} couldn't be read: {err}", hit.day))?;
                    if let Some(obs) = found {
                        let key = obs.r#ref.key();
                        raw_stills.entry(key.clone()).or_insert(obs);
                        fts_pairs.entry((key, act_idx)).or_insert(hit.matched_token);
                    }
                }
            }
            Ok(None) => {
                // Index does not exist yet — no FTS5 hits available; treat as complete for no-index journals.
            }
            Err(err) => {
                fts_complete = false;
                if fts_error.is_none() {
                    fts_error = Some(err);
                }
            }
        }
    }

    // 4. Filter deferred / unavailable stills and collapse exact `source_sha256` duplicates
    //    (deterministic earliest coordinate wins unless owner captions differ).
    let mut deferred_still_keys = BTreeSet::new();
    let mut all_eligible_still_keys = BTreeSet::new();
    let mut duplicate_stills_collapsed = 0usize;
    let mut unavailable_stills_skipped = 0usize;
    let mut seen_sha_caption = BTreeSet::<(String, String)>::new();
    let mut active_stills = Vec::new();

    for (key, still) in raw_stills {
        if still.should_defer() {
            deferred_still_keys.insert(key);
            continue;
        }
        if !still.is_eligible_for_matching() {
            unavailable_stills_skipped += 1;
            continue;
        }
        if let Some(sha) = still.r#ref.source_sha256.as_ref() {
            let cap_norm = still
                .owner_caption
                .as_deref()
                .map(str::trim)
                .unwrap_or("")
                .to_owned();
            if !seen_sha_caption.insert((sha.clone(), cap_norm)) {
                duplicate_stills_collapsed += 1;
                continue;
            }
        }
        all_eligible_still_keys.insert(key);
        active_stills.push(still);
    }

    let withheld_locations = withheld_locations(journal_root, &active_stills);
    let withheld_people = withheld_people(&people, &active_stills);

    // 5. Pair discovery + conservative deterministic rules D1 and D2.
    let mut deterministic_links = BTreeMap::<(String, String), Vec<ActivityMediaLink>>::new();
    let mut deterministic_still_keys = BTreeSet::new();
    let mut talent_candidates = BTreeMap::<usize, Vec<CandidatePair>>::new();
    let mut d1_links = 0usize;
    let mut d2_links = 0usize;

    for (s_idx, still) in active_stills.iter().enumerate() {
        let key = still.r#ref.key();
        let mut pairs = Vec::new();
        for (act_idx, act) in activities.iter().enumerate() {
            // Skip pairs explicitly removed or already pinned by owner.
            if act.removed_keys.contains(&key) || act.pinned_keys.contains(&key) {
                continue;
            }
            let fts_tok = fts_pairs.get(&(key.clone(), act_idx)).map(String::as_str);
            if let Some(pair) = compute_pair(still, act, act_idx, window_secs, fts_tok) {
                pairs.push(pair);
            }
        }
        if pairs.is_empty() {
            deterministic_still_keys.insert(key);
            continue;
        }

        // D1: explicit member segment binding.
        let mut d1_matched = BTreeSet::new();
        for pair in &pairs {
            if pair.tier == OverlapTier::Member {
                let act = &activities[pair.activity_idx];
                deterministic_links
                    .entry((act.facet.clone(), act.id.clone()))
                    .or_default()
                    .push(ActivityMediaLink {
                        r#ref: still.r#ref.clone(),
                        relation: ActivityMediaRelation::ArtifactShown,
                        origin: ActivityMediaOrigin::AutoRule,
                        evidence: vec!["rule.d1_member_segment".to_owned()],
                        rank: 1,
                        policy_version: policy_version.to_owned(),
                        packet_fingerprint: "rule:d1".to_owned(),
                        partial_input: false,
                        linked_at: linked_at.to_owned(),
                    });
                d1_matched.insert(pair.activity_idx);
                d1_links += 1;
            }
        }
        if !d1_matched.is_empty() {
            pairs.retain(|p| !d1_matched.contains(&p.activity_idx));
            if pairs.is_empty() {
                deterministic_still_keys.insert(key);
                continue;
            }
        }

        // D2: unique corroborated same-device screenshot artifact (`union_0m` + same device
        // prefix + exact >= 8-char literal token between screenshot OCR and activity text +
        // zero rival overlapping activities sharing that token). Gated by `d2_enabled`.
        if d2_enabled && still.r#ref.kind == VisualStillKind::Screenshot {
            let ocr_text = still.literal_ocr.as_deref().unwrap_or("");
            let ocr_tokens = extract_distinctive_tokens(ocr_text, D2_MIN_TOKEN_LEN, 24);
            let overlapping: Vec<&CandidatePair> = pairs
                .iter()
                .filter(|p| matches!(p.tier, OverlapTier::UnionZero | OverlapTier::SpanZero))
                .collect();
            let mut d2_winner: Option<usize> = None;
            for tok in &ocr_tokens {
                let lower = tok.to_ascii_lowercase();
                let mut holders = Vec::new();
                for p in &overlapping {
                    let act = &activities[p.activity_idx];
                    let in_seg_text = act
                        .segment_text
                        .as_deref()
                        .is_some_and(|t| t.to_ascii_lowercase().contains(&lower))
                        || act.title.to_ascii_lowercase().contains(&lower)
                        || act
                            .description
                            .as_deref()
                            .is_some_and(|t| t.to_ascii_lowercase().contains(&lower))
                        || act
                            .story
                            .as_deref()
                            .is_some_and(|t| t.to_ascii_lowercase().contains(&lower));
                    if in_seg_text {
                        holders.push(*p);
                    }
                }
                if holders.len() == 1
                    && holders[0].tier == OverlapTier::UnionZero
                    && holders[0].same_device_prefix
                {
                    d2_winner = Some(holders[0].activity_idx);
                    break;
                }
            }
            if let Some(winner_idx) = d2_winner {
                let act = &activities[winner_idx];
                deterministic_links
                    .entry((act.facet.clone(), act.id.clone()))
                    .or_default()
                    .push(ActivityMediaLink {
                        r#ref: still.r#ref.clone(),
                        relation: ActivityMediaRelation::ArtifactShown,
                        origin: ActivityMediaOrigin::AutoRule,
                        evidence: vec![
                            "rule.d2_unique_device_ocr".to_owned(),
                            "still.ocr".to_owned(),
                            "activity.text".to_owned(),
                        ],
                        rank: 1,
                        policy_version: policy_version.to_owned(),
                        packet_fingerprint: "rule:d2".to_owned(),
                        partial_input: false,
                        linked_at: linked_at.to_owned(),
                    });
                d2_links += 1;
                deterministic_still_keys.insert(key);
                continue;
            }
        }

        // Deterministic rival ranking for this still.
        pairs.sort_by(|a, b| {
            let act_a = &activities[a.activity_idx];
            let act_b = &activities[b.activity_idx];
            a.tier
                .cmp(&b.tier)
                .then_with(|| {
                    a.abs_delta_secs
                        .unwrap_or(i64::MAX)
                        .cmp(&b.abs_delta_secs.unwrap_or(i64::MAX))
                })
                .then_with(|| b.shared_tokens.len().cmp(&a.shared_tokens.len()))
                .then_with(|| b.shared_face_ids.len().cmp(&a.shared_face_ids.len()))
                .then_with(|| b.shared_facet.cmp(&a.shared_facet))
                .then_with(|| act_b.non_idle.cmp(&act_a.non_idle))
                .then_with(|| act_a.facet.cmp(&act_b.facet))
                .then_with(|| act_a.id.cmp(&act_b.id))
        });

        talent_candidates.insert(s_idx, pairs);
    }

    Ok(DayDiscovery {
        day: day.to_owned(),
        window_min,
        activities,
        active_stills,
        withheld_locations,
        withheld_people,
        talent_candidates,
        deterministic_links,
        deterministic_still_keys,
        all_eligible_still_keys,
        deferred_still_keys,
        entity_names,
        fts_complete,
        fts_error,
        activities_error,
        duplicate_stills_collapsed,
        unavailable_stills_skipped,
        d1_links,
        d2_links,
    })
}

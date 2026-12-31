// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Deterministic pre-filter, `m5` subset collapse, storyless fallback,
//! corroborated `Person` extraction, and natural channel-token humanization.

use std::cell::LazyCell;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use jiff::Span;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use solstone_core_entity::{
    EntityIdentityMap, hidden_participation_ids_for_live, live_journal_entities,
    live_merge_successor_in, merged_successor, read_identity_map,
};
use solstone_core_facets::activity_people::ActivityPeople;
use solstone_core_facets::{
    ExperienceRecord, leave_out_removed, list_declared_facet_names, load_activity_records,
    load_experiences, read_facet_declaration,
};
use solstone_core_format::segment::{segment_key, segment_start_and_end_seconds};
use solstone_core_segment::photo_observation::library_photo_is_private;
use solstone_core_segment::{
    PHOTOS_SOURCE, effective_activity_stream, is_photos_stream, live_segment_dir,
};

use crate::{JournalOwner, fold_name};

/// Journal owner identity used for third-person framing and self-exclusion.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OwnerIdentity {
    pub full_name: String,
    pub preferred: String,
    pub entity_id: String,
    pub aliases: Vec<String>,
}

impl OwnerIdentity {
    /// Load owner identity from `journal.json` and the principal `Person` entity.
    pub fn load(journal: &Path) -> Self {
        let cfg = solstone_core_journal_config::read_journal_config(journal)
            .ok()
            .and_then(|read| read.config)
            .unwrap_or_default();
        let ident = cfg.get("identity").and_then(Value::as_object);
        let principal = JournalOwner::load(journal).ok();

        let cfg_name = ident
            .and_then(|o| o.get("name"))
            .and_then(Value::as_str)
            .and_then(|raw| solstone_core_journal_config::validate_owner_name(raw).ok());
        let cfg_preferred = ident
            .and_then(|o| o.get("preferred"))
            .and_then(Value::as_str)
            .and_then(|raw| solstone_core_journal_config::validate_owner_name(raw).ok());
        let cfg_entity = ident
            .and_then(|o| o.get("entity"))
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned);
        let principal_name = principal
            .as_ref()
            .and_then(|p| p.name.as_deref())
            .and_then(|raw| solstone_core_journal_config::validate_owner_name(raw).ok());

        let full_name = cfg_name
            .or(principal_name)
            .or_else(|| cfg_preferred.clone())
            .unwrap_or_default();
        let preferred = cfg_preferred
            .or_else(|| {
                full_name
                    .split_whitespace()
                    .next()
                    .and_then(|raw| solstone_core_journal_config::validate_owner_name(raw).ok())
            })
            .or_else(|| (!full_name.is_empty()).then(|| full_name.clone()))
            .unwrap_or_default();
        let entity_id = cfg_entity
            .or_else(|| principal.as_ref().and_then(|p| p.id.clone()))
            .unwrap_or_default();

        // The names that mean the owner and nobody else saved: a friend may share
        // their first name. Without the entities to check, the configured names.
        let aliases = match principal {
            Some(owner) => owner.names,
            None => solstone_core_entity::journal_identity_names(journal)
                .iter()
                .map(|name| fold_name(name))
                .collect(),
        };
        Self {
            full_name,
            preferred,
            entity_id,
            aliases,
        }
    }

    /// Whether someone listed on an activity is the journal owner. An id of
    /// another saved person is theirs, whatever short name the owner goes by
    /// too, so only a full name that both have makes them the owner.
    fn is_owner(&self, entity_id: &str, name: &str, identity: &ParticipantIdentity) -> bool {
        let has_id = |id: &str| !self.entity_id.is_empty() && id == self.entity_id;
        let means_owner = |name: &str| self.aliases.contains(&fold_name(name));
        match identity {
            ParticipantIdentity::Person(id, saved) => {
                has_id(entity_id)
                    || has_id(id)
                    || [name, saved.as_str()]
                        .into_iter()
                        .any(|name| self.is_full(name) && means_owner(name))
            }
            _ => has_id(entity_id) || means_owner(name),
        }
    }

    /// Whether a name has several words, and isn't short for one, as "Ada L." is.
    fn is_full(&self, name: &str) -> bool {
        let mut words = name.split_whitespace();
        let last = words.next_back().unwrap_or_default();
        words.next().is_some()
            && (last.chars().filter(|c| c.is_alphanumeric()).count() > 1
                || fold_name(name) == fold_name(&self.full_name))
    }
}

/// Active (unmuted) facet metadata.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActiveFacetInfo {
    pub slug: String,
    pub id: String,
    pub description: String,
}

/// Corroborated `Person` entity extracted from activity participation rows.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CorroboratedPerson {
    pub entity_id: String,
    pub name: String,
    pub roles: Vec<String>,
    pub sources: Vec<String>,
    pub mentions: usize,
}

/// Open late-evening Experience from `day - 1` eligible for cross-midnight continuation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpenPrevExperience {
    pub id: String,
    pub primary_facet: String,
    pub title: String,
    pub started_at: String,
    pub ended_at: String,
}

/// One post-filtered, `m5`-deduped activity candidate in the day pool.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PoolItem {
    pub handle: String,
    pub day: String,
    pub is_prev_evening: bool,
    pub facet: String,
    pub stream: String,
    pub id: String,
    pub activity: String,
    pub start_s: i64,
    pub end_s: i64,
    pub start_hm: String,
    pub end_hm: String,
    pub duration_min: i64,
    pub segments: Vec<String>,
    pub has_story: bool,
    pub has_media: bool,
    pub playback: Option<bool>,
    pub cross_facet_twins: Vec<String>,
    pub people: Vec<String>,
    pub corroborated_entity_ids: Vec<String>,
    #[serde(default)]
    pub has_unnamed_voice_attendees: bool,
    pub location_hints: Vec<String>,
    pub topics: Vec<String>,
    pub description: String,
    pub summary: String,
}

/// Multi-facet post-filtered activity pool for one target day.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DayPool {
    pub day: String,
    pub prev_day: String,
    pub owner: OwnerIdentity,
    pub facets: BTreeMap<String, ActiveFacetInfo>,
    pub facet_prefixes: BTreeMap<String, String>,
    pub items: Vec<PoolItem>,
    pub excluded_keys: BTreeSet<(String, String, String, String)>,
    pub open_prev_experiences: Vec<OpenPrevExperience>,
}

impl DayPool {
    pub fn find_by_handle(&self, handle: &str) -> Option<&PoolItem> {
        self.items.iter().find(|it| it.handle == handle)
    }
}

/// Humanize internal stream identifiers into natural channel words so internal
/// storage/pipeline tokens never leak into Experience prompts or prose.
pub fn humanize_stream_label(stream: &str) -> String {
    let low = stream.trim().to_lowercase();
    if low.is_empty() {
        return "activity".to_owned();
    }
    if low == "obsidian" || low.contains("obsidian") || low.contains("notes") {
        return "notes".to_owned();
    }
    if low == "import.image" || low.contains("image") || low.contains("photo") {
        return "photo".to_owned();
    }
    if low == "ios_screenshots" || low.contains("screenshot") {
        return "screenshot".to_owned();
    }
    if low.contains("tmux") || low.contains("terminal") {
        return "terminal".to_owned();
    }
    if low == "desk" || low == "screen" || low.contains("desktop") || low.contains("screen") {
        return "screen".to_owned();
    }
    if low == "ios_mobile" || low.contains("mobile") || low.contains("phone") {
        return "mobile".to_owned();
    }
    if low == "watch"
        || low.contains("watch-audio")
        || low.contains("audio")
        || low == "talk"
        || low == "mic"
        || low.contains("voice")
    {
        return "audio".to_owned();
    }
    if low.contains("browser") || low.contains("web") {
        return "browser".to_owned();
    }
    if low.contains("message")
        || low.contains("imessage")
        || low.contains("sms")
        || low.contains("chat")
        || low.contains("slack")
        || low.contains("discord")
        || low.contains("whatsapp")
        || low.contains("mail")
        || low.contains("email")
    {
        return "messages".to_owned();
    }
    if low.contains("document") || low.contains("import.doc") || low.contains("file") {
        return "document".to_owned();
    }
    "activity".to_owned()
}

/// Return whether a stream is a secondary desktop/screen/terminal channel that
/// can bleed unrelated desktop text into concurrent live audio/call episodes.
pub fn is_secondary_screen_stream(stream: &str) -> bool {
    let low = stream.trim().to_lowercase();
    low == "desk"
        || low == "screen"
        || low.contains("tmux")
        || low.contains("terminal")
        || low.contains("desktop")
        || low.contains("screen_text")
        || (low.contains("screen") && !low.contains("screenshot"))
}

/// Return whether a stream or activity represents a live audio/call/meeting channel.
pub fn is_live_audio_or_call(stream: &str, activity_type: &str) -> bool {
    let sl = stream.trim().to_lowercase();
    let al = activity_type.trim().to_lowercase();
    sl == "watch"
        || sl.contains("watch-audio")
        || sl == "talk"
        || sl == "mic"
        || sl.contains("audio")
        || matches!(al.as_str(), "meeting" | "call" | "conversation")
}

/// Return whether an activity is a computer/desk/AI-chat/coding/browser/email workflow,
/// checking BOTH stream label and activity type so legacy empty-stream (`""`) or unknown
/// desktop device slugs never bypass computer classification.
pub fn is_computer_activity(stream: &str, activity_type: &str) -> bool {
    let ch = humanize_stream_label(stream);
    if matches!(ch.as_str(), "terminal" | "screen" | "browser" | "mobile") {
        return true;
    }
    let al = activity_type.trim().to_lowercase();
    if matches!(
        al.as_str(),
        "terminal"
            | "coding"
            | "ai_conversation"
            | "productivity"
            | "browsing"
            | "email"
            | "messaging"
            | "reading"
            | "planning"
    ) {
        return true;
    }
    // Non-audio empty/unknown stream with writing/notes is still desk work when not social/outing.
    false
}

/// Return `day - 1` as `YYYYMMDD`.
pub fn prev_day_key(day: &str) -> Option<String> {
    let parsed = solstone_core_time::parse_day(day)?;
    let prev = parsed.checked_sub(Span::new().days(1)).ok()?;
    Some(solstone_core_time::day_key(prev))
}

/// Format `YYYYMMDD` as `YYYY-MM-DD`.
pub fn format_iso_day(day: &str) -> String {
    if day.len() == 8 && day.bytes().all(|b| b.is_ascii_digit()) {
        format!("{}-{}-{}", &day[0..4], &day[4..6], &day[6..8])
    } else {
        day.to_owned()
    }
}

/// Format seconds-since-midnight as `HH:MM`.
pub fn format_hm(secs: i64) -> String {
    let norm = secs.rem_euclid(86_400);
    let hh = norm / 3600;
    let mm = (norm % 3600) / 60;
    format!("{hh:02}:{mm:02}")
}

/// Parse one segment key `HHMMSS_LEN` into `(start_secs, end_secs)`.
pub fn parse_seg_bounds(seg: &str) -> Option<(i64, i64)> {
    let key = segment_key(seg)?;
    let (times, end_secs) = segment_start_and_end_seconds(&key)?;
    let start_secs =
        i64::from(times.hour) * 3600 + i64::from(times.minute) * 60 + i64::from(times.second);
    Some((start_secs, i64::try_from(end_secs).ok()?))
}

/// Compute `(min_start_secs, max_end_secs)` for an activity's segments, handling
/// within-activity midnight wraps (e.g., `23:55` -> `00:05`) AND guarding against
/// sparse mixed-timezone corrupted spans (e.g., two 5-minute segments 6 hours apart
/// in one legacy row that would otherwise create fake 6h spans and negative overlaps).
pub fn activity_segments_bounds(segments: &[String]) -> Option<(i64, i64)> {
    let mut pairs: Vec<(i64, i64)> = segments
        .iter()
        .filter_map(|s| parse_seg_bounds(s))
        .collect();
    if pairs.is_empty() {
        return None;
    }
    let has_late = pairs.iter().any(|(s, _)| *s >= 20 * 3600);
    let has_early = pairs.iter().any(|(s, _)| *s < 4 * 3600);
    if has_late && has_early {
        for (s, e) in &mut pairs {
            if *s < 4 * 3600 {
                *s += 86_400;
                *e += 86_400;
            }
        }
    }
    pairs.sort_by_key(|&(s, e)| (s, e));
    let raw_min = pairs.first()?.0;
    let raw_max = pairs.iter().map(|(_, e)| *e).max()?;
    let raw_span = raw_max - raw_min;
    let total_dur: i64 = pairs.iter().map(|(s, e)| (e - s).max(60)).sum();

    // Detect pathological sparse mixed-timezone spans: few segments spanning > 3h with
    // huge internal voids (> 4x actual segment duration and at least one >= 150m void).
    if pairs.len() <= 8 && raw_span > 3 * 3600 && raw_span > total_dur * 4 {
        let mut clusters: Vec<Vec<(i64, i64)>> = vec![vec![pairs[0]]];
        let mut cur_end = pairs[0].1;
        for &(s, e) in &pairs[1..] {
            if s - cur_end >= 150 * 60 {
                clusters.push(vec![(s, e)]);
                cur_end = e;
            } else {
                clusters.last_mut().unwrap().push((s, e));
                cur_end = cur_end.max(e);
            }
        }
        if clusters.len() > 1 {
            // Keep the largest coherent cluster (ties broken by latest cluster, which reflects local time in UTC-offset rows).
            let best = clusters
                .into_iter()
                .max_by_key(|c| (c.len(), c.first().map_or(0, |(s, _)| *s)))
                .unwrap();
            let min_s = best.iter().map(|(s, _)| *s).min()?;
            let max_e = best.iter().map(|(_, e)| *e).max()?;
            return Some((min_s, max_e));
        }
    }
    Some((raw_min, raw_max))
}

/// Bounded segment-level artifacts read from a live chronicle segment directory.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SegmentArtifacts {
    pub summary: String,
    pub facet_activity: String,
    pub topics: Vec<String>,
    pub image_caption: String,
    pub has_media: bool,
}

/// Return whether `stream` is a dedicated photo/image/screenshot stream whose
/// `activity == "media"` rows carry real owner images rather than passive audio/video playback.
pub fn is_photo_stream(stream: &str) -> bool {
    let low = stream.trim().to_ascii_lowercase();
    matches!(
        low.as_str(),
        "photos" | "import.image" | "ios_screenshots" | "screenshots"
    ) || low.ends_with("_photos")
        || low.ends_with("_screenshots")
}

/// Whether a stream holds photos from the owner's photo library: it is named
/// for them, or its record says so.
fn is_library_stream(journal: &Path, stream: &str) -> bool {
    stream == PHOTOS_SOURCE || is_photos_stream(journal, stream)
}

/// Whether a segment is a library photo that waits to be kept or was left out,
/// so nothing it shows is used.
fn is_withheld_photo(journal: &Path, segment_dir: &Path) -> bool {
    segment_dir
        .parent()
        .and_then(Path::file_name)
        .and_then(std::ffi::OsStr::to_str)
        .is_some_and(|stream| is_library_stream(journal, stream))
        && library_photo_is_private(segment_dir)
}

/// Strip leading prepositions (`"at "`, `"near "`, `"in "`) from a `DayBeside`
/// display phrase when checking grounding or comparing place tokens.
pub fn strip_location_preposition(raw: &str) -> &str {
    let trimmed = raw.trim();
    let low = trimmed.to_ascii_lowercase();
    for prefix in ["at ", "near ", "in "] {
        if low.starts_with(prefix) && trimmed.len() > prefix.len() {
            return trimmed[prefix.len()..].trim();
        }
    }
    trimmed
}

/// Append a `DayBeside` display phrase onto `hints` without duplicating
/// case-insensitively.
pub fn merge_beside_location_hint(
    hints: &mut Vec<String>,
    beside: Option<&solstone_core_location::Beside>,
) {
    let Some(beside) = beside else {
        return;
    };
    let words = beside.words.trim();
    if words.is_empty() {
        return;
    }
    if !hints.iter().any(|existing| {
        existing.eq_ignore_ascii_case(words)
            || strip_location_preposition(existing)
                .eq_ignore_ascii_case(strip_location_preposition(words))
    }) {
        hints.push(words.to_owned());
    }
}

/// Convert signed `(start_s, end_s)` segment bounds into clamped `(u32, u32)`
/// seconds-of-day for `DayBeside::beside`.
pub fn clamped_day_span(start_s: i64, end_s: i64) -> (u32, u32) {
    let s = start_s.clamp(0, 86_400) as u32;
    let e = end_s.clamp(i64::from(s), 86_400) as u32;
    (s, e)
}

/// Read bounded facet-scoped segment summary, topics, and image caption from chronicle.
pub fn read_segment_artifacts(
    journal: &Path,
    day: &str,
    stream: &str,
    seg: &str,
    facet: &str,
) -> SegmentArtifacts {
    let mut out = SegmentArtifacts::default();
    let Some(sdir) = live_segment_dir(journal, day, stream, seg) else {
        if is_photo_stream(stream) {
            out.has_media = true;
        }
        return out;
    };
    let tdir = sdir.join("talents");
    let sense_p = tdir.join("sense.json");
    if let Ok(text) = fs::read_to_string(&sense_p)
        && let Ok(sj) = serde_json::from_str::<Value>(&text)
    {
        if let Some(fmap) = sj.get("facets").and_then(Value::as_object) {
            if let Some(fa) = fmap
                .get(facet)
                .and_then(|v| v.get("activity"))
                .and_then(Value::as_str)
            {
                out.facet_activity = fa.trim().to_owned();
            }
        } else if let Some(farr) = sj.get("facets").and_then(Value::as_array) {
            for item in farr {
                if item.get("facet").and_then(Value::as_str) == Some(facet)
                    && let Some(act) = item.get("activity").and_then(Value::as_str)
                {
                    out.facet_activity = act.trim().to_owned();
                    break;
                }
            }
        }
        if let Some(summary) = sj.get("activity_summary").and_then(Value::as_str) {
            out.summary = summary.trim().to_owned();
        }
        if let Some(topics) = sj.get("topics").and_then(Value::as_array) {
            out.topics = topics
                .iter()
                .filter_map(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .take(8)
                .map(str::to_owned)
                .collect();
        }
    }
    if out.summary.is_empty()
        && let Ok(text) = fs::read_to_string(tdir.join("activity.md"))
    {
        out.summary = text.trim().to_owned();
    }
    if out.topics.is_empty()
        && let Ok(text) = fs::read_to_string(tdir.join("topics.md"))
    {
        let mut in_topics = true;
        for line in text.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with("## ") {
                in_topics = trimmed.to_lowercase().contains("topic");
                continue;
            }
            if in_topics && let Some(rest) = trimmed.strip_prefix("- ") {
                let t = rest.trim();
                if !t.is_empty() {
                    out.topics.push(t.to_owned());
                    if out.topics.len() >= 8 {
                        break;
                    }
                }
            }
        }
    }
    if !is_withheld_photo(journal, &sdir) {
        let img_p = sdir.join("image_transcript.md");
        if let Ok(text) = fs::read_to_string(&img_p) {
            let trimmed = text.trim();
            let cap_lines: Vec<String> = trimmed
                .lines()
                .filter(|ln| {
                    let s = ln.trim();
                    s.starts_with('>') && !s.contains("[image description")
                })
                .map(|ln| ln.trim().trim_start_matches('>').trim().to_owned())
                .filter(|s| !s.is_empty())
                .collect();
            let joined = cap_lines
                .join(" ")
                .replace("\\,", ",")
                .replace("\\-", "-")
                .replace("\\'", "'");
            let caption = if joined.trim().is_empty() {
                truncate_chars(trimmed, 320)
            } else {
                joined.trim().to_owned()
            };
            out.image_caption = caption;
            out.has_media = true;
        }
        if sdir.join("original.jpg").is_file()
            || sdir.join("original.jpeg").is_file()
            || sdir.join("original.png").is_file()
            || sdir.join("original.heic").is_file()
            || sdir.join("original.webp").is_file()
            || is_photo_stream(stream)
        {
            out.has_media = true;
        }
    }
    out
}

/// Deterministic live-activity filter (excludes hidden, idle, gaming, whole-activity
/// playback, storyless non-photo passive media/video/music, body, an earlier
/// version's reading of a Strava workout, anticipated, synthetic, and
/// empty-segment rows).
pub fn is_live_activity(row: &Map<String, Value>) -> bool {
    let stream = row.get("stream").and_then(Value::as_str).unwrap_or("");
    is_live_activity_for_stream(row, stream)
}

/// Stream-aware variant of [`is_live_activity`] used when effective stream resolution
/// is available for legacy rows with empty `row["stream"]`.
pub fn is_live_activity_for_stream(row: &Map<String, Value>, stream: &str) -> bool {
    if row
        .get("hidden")
        .is_some_and(solstone_core_facets::activity_value_truthy)
    {
        return false;
    }
    let whole_playback = row.get("playback") == Some(&Value::Bool(true))
        && solstone_core_facets::stretch::correction_segments(row, "playback").is_none();
    if whole_playback {
        return false;
    }
    let act = row.get("activity").and_then(Value::as_str).unwrap_or("");
    if matches!(act, "idle" | "gaming") {
        return false;
    }
    if matches!(act, "media" | "video" | "music")
        && !is_photo_stream(stream)
        && row_story_body(row).is_empty()
    {
        return false;
    }
    let source = row.get("source").and_then(Value::as_str).unwrap_or("");
    if matches!(source, "body" | "anticipated")
        || solstone_core_format::content::is_strava_reading(row)
    {
        return false;
    }
    if row
        .get("synthetic")
        .is_some_and(solstone_core_facets::activity_value_truthy)
    {
        return false;
    }
    let segs = row.get("segments").and_then(Value::as_array);
    segs.is_some_and(|arr| !arr.is_empty())
}

/// Extract clean segment strings from an activity row.
pub fn row_segments(row: &Map<String, Value>) -> Vec<String> {
    row.get("segments")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

/// Return trimmed `story.body` when present.
pub fn row_story_body(row: &Map<String, Value>) -> String {
    row.get("story")
        .and_then(Value::as_object)
        .and_then(|s| s.get("body"))
        .and_then(Value::as_str)
        .map(str::trim)
        .unwrap_or("")
        .to_owned()
}

/// Return the effective stream name for an activity row, resolving legacy
/// single-stream fallback when needed.
pub(crate) fn row_stream(journal: &Path, day: &str, row: &Map<String, Value>) -> String {
    effective_activity_stream(journal, day, row)
        .or_else(|| row.get("stream").and_then(Value::as_str))
        .unwrap_or("")
        .to_owned()
}

/// Deterministically collapse strict same-facet, same-stream segment-subset duplicates (`m5`).
pub fn collapse_m5_subsets(
    journal: &Path,
    day: &str,
    rows: Vec<Map<String, Value>>,
) -> Vec<Map<String, Value>> {
    let mut by_stream: BTreeMap<String, Vec<Map<String, Value>>> = BTreeMap::new();
    for row in rows {
        let stream = row_stream(journal, day, &row);
        by_stream.entry(stream).or_default().push(row);
    }
    let mut kept = Vec::new();
    for (_stream, mut group) in by_stream {
        group.sort_by(|a, b| {
            let seg_cmp = row_segments(b).len().cmp(&row_segments(a).len());
            let story_a = usize::from(row_story_body(a).is_empty());
            let story_b = usize::from(row_story_body(b).is_empty());
            let id_a = a.get("id").and_then(Value::as_str).unwrap_or("");
            let id_b = b.get("id").and_then(Value::as_str).unwrap_or("");
            seg_cmp
                .then_with(|| story_a.cmp(&story_b))
                .then_with(|| id_a.cmp(id_b))
        });
        let mut kept_sets: Vec<BTreeSet<String>> = Vec::new();
        for row in group {
            let rset: BTreeSet<String> = row_segments(&row).into_iter().collect();
            if rset.is_empty() {
                continue;
            }
            if kept_sets.iter().any(|kset| rset.is_subset(kset)) {
                continue;
            }
            kept_sets.push(rset);
            kept.push(row);
        }
    }
    kept.sort_by(|a, b| {
        let sa = activity_segments_bounds(&row_segments(a)).map_or(i64::MAX, |(s, _)| s);
        let sb = activity_segments_bounds(&row_segments(b)).map_or(i64::MAX, |(s, _)| s);
        let id_a = a.get("id").and_then(Value::as_str).unwrap_or("");
        let id_b = b.get("id").and_then(Value::as_str).unwrap_or("");
        sa.cmp(&sb).then_with(|| id_a.cmp(id_b))
    });
    kept
}

/// Load enabled (unmuted) facets.
pub fn load_active_facets(
    journal: &Path,
    facets_filter: Option<&[String]>,
) -> Result<BTreeMap<String, ActiveFacetInfo>, String> {
    let names = list_declared_facet_names(journal).map_err(|e| e.to_string())?;
    let filter_set: Option<BTreeSet<&str>> =
        facets_filter.map(|list| list.iter().map(String::as_str).collect());
    let mut out = BTreeMap::new();
    for slug in names {
        if let Some(ref set) = filter_set
            && !set.contains(slug.as_str())
        {
            continue;
        }
        let Ok(Some(decl)) = read_facet_declaration(journal, &slug) else {
            continue;
        };
        if decl.muted == Some(true) {
            continue;
        }
        let id = decl
            .value()
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        let desc = if !decl.description.trim().is_empty() {
            decl.description.trim().to_owned()
        } else if !decl.title.trim().is_empty() {
            decl.title.trim().to_owned()
        } else {
            slug.clone()
        };
        out.insert(
            slug.clone(),
            ActiveFacetInfo {
                slug,
                id,
                description: desc,
            },
        );
    }
    Ok(out)
}

/// Entity index for fast `Person` validation and canonical name lookup.
pub struct PersonIndex {
    identity_map: Option<EntityIdentityMap>,
    hidden: BTreeSet<String>,
    persons: BTreeMap<String, String>,
}

enum ParticipantIdentity {
    Excluded,
    Unresolved,
    Person(String, String),
}

impl PersonIndex {
    pub fn load(journal: &Path) -> Self {
        let live = live_journal_entities(journal).unwrap_or_default();
        let hidden = hidden_participation_ids_for_live(journal, &live);
        let mut persons = BTreeMap::new();
        for (_, ent) in live {
            if ent.is_blocked() || ent.is_principal() || hidden.contains(&ent.id) {
                continue;
            }
            if ent
                .entity_type()
                .is_some_and(|t| t.eq_ignore_ascii_case("Person"))
            {
                let name = ent
                    .value
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .trim()
                    .to_owned();
                persons.insert(ent.id, name);
            }
        }
        Self {
            hidden,
            persons,
            identity_map: read_identity_map(journal).ok(),
        }
    }

    fn participant_identity(&self, journal: &Path, raw_id: &str) -> ParticipantIdentity {
        let id = raw_id.trim();
        if id.is_empty() {
            return ParticipantIdentity::Unresolved;
        }
        if self.hidden.contains(id) {
            return ParticipantIdentity::Excluded;
        }
        let mut resolved = id.to_owned();
        if let Some(map) = &self.identity_map
            && !map.resolved.contains_key(id)
            && let Ok(Some(target)) = merged_successor(journal, id)
        {
            // A merge with no live survivor must never revive its old label.
            let Some(survivor) = live_merge_successor_in(journal, map, &target) else {
                return ParticipantIdentity::Excluded;
            };
            if self.hidden.contains(&survivor) {
                return ParticipantIdentity::Excluded;
            }
            resolved = survivor;
        }
        match self.persons.get(&resolved) {
            Some(name) => ParticipantIdentity::Person(resolved, name.clone()),
            None => ParticipantIdentity::Unresolved,
        }
    }
}

/// Extract corroborated `Person` entities from a set of activity rows (owner excluded).
pub fn extract_corroborated_people(
    journal: &Path,
    rows: &[(String, Map<String, Value>)],
    owner: &OwnerIdentity,
    persons: &PersonIndex,
) -> Vec<CorroboratedPerson> {
    struct Acc {
        name: String,
        roles: BTreeSet<String>,
        sources: BTreeSet<String>,
        mentions: usize,
    }
    let mut by_eid: BTreeMap<String, Acc> = BTreeMap::new();
    for (day, row) in rows {
        let act_type = row
            .get("activity")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_lowercase();
        let stream = row_stream(journal, day, row).to_lowercase();
        let story_text = format!(
            "{} {}",
            row_story_body(row),
            row.get("description").and_then(Value::as_str).unwrap_or("")
        )
        .to_lowercase();
        let Some(parts) = row.get("participation").and_then(Value::as_array) else {
            continue;
        };
        for pt in parts {
            let Some(obj) = pt.as_object() else {
                continue;
            };
            let raw_eid = obj
                .get("entity_id")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim();
            let raw_name = obj.get("name").and_then(Value::as_str).unwrap_or("").trim();
            let role = obj
                .get("role")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_lowercase();
            let src = obj
                .get("source")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_lowercase();
            if raw_eid.is_empty() || raw_name.is_empty() {
                continue;
            }
            let identity = persons.participant_identity(journal, raw_eid);
            if owner.is_owner(raw_eid, raw_name, &identity) {
                continue;
            }
            let ParticipantIdentity::Person(resolved_eid, canonical_name) = identity else {
                continue;
            };
            if !solstone_core_facets::corroborates_participation(
                raw_name,
                &role,
                &src,
                &act_type,
                &stream,
                &story_text,
            ) {
                continue;
            }
            let display_name = if canonical_name.is_empty() {
                raw_name.to_owned()
            } else {
                canonical_name
            };
            let entry = by_eid.entry(resolved_eid).or_insert_with(|| Acc {
                name: display_name,
                roles: BTreeSet::new(),
                sources: BTreeSet::new(),
                mentions: 0,
            });
            entry.roles.insert(role);
            entry.sources.insert(if src.is_empty() {
                "unknown".to_owned()
            } else {
                src
            });
            entry.mentions += 1;
        }
    }
    by_eid
        .into_iter()
        .map(|(entity_id, acc)| CorroboratedPerson {
            entity_id,
            name: acc.name,
            roles: acc.roles.into_iter().collect(),
            sources: acc.sources.into_iter().collect(),
            mentions: acc.mentions,
        })
        .collect()
}

/// Extract compact summary, topics, and `has_media` flag handling `story: null` cleanly.
pub fn extract_row_fallback_summary(
    journal: &Path,
    row: &Map<String, Value>,
    day: &str,
    facet: &str,
    max_chars: usize,
) -> (String, Vec<String>, bool) {
    let story_body = row_story_body(row);
    let mut topics = Vec::new();
    if let Some(arr) = row
        .get("story")
        .and_then(Value::as_object)
        .and_then(|s| s.get("topics"))
        .and_then(Value::as_array)
    {
        for v in arr {
            if let Some(t) = v.as_str().map(str::trim).filter(|s| !s.is_empty())
                && !topics.iter().any(|existing: &String| existing == t)
            {
                topics.push(t.to_owned());
            }
        }
    }
    if let Some(arr) = row.get("topics").and_then(Value::as_array) {
        for v in arr {
            if let Some(t) = v.as_str().map(str::trim).filter(|s| !s.is_empty())
                && !topics.iter().any(|existing: &String| existing == t)
            {
                topics.push(t.to_owned());
            }
        }
    }

    let stream = row_stream(journal, day, row);
    let segs = row_segments(row);
    let all_private_photos = if is_library_stream(journal, &stream) {
        let mut saw_private = false;
        let mut saw_public = false;
        for seg in &segs {
            if let Some(sdir) = live_segment_dir(journal, day, &stream, seg) {
                if is_withheld_photo(journal, &sdir) {
                    saw_private = true;
                } else {
                    saw_public = true;
                }
            }
        }
        saw_private && !saw_public
    } else {
        false
    };
    let mut has_media = is_photo_stream(&stream) && !all_private_photos;

    if !story_body.is_empty() {
        let collapsed = collapse_whitespace(&story_body);
        if !has_media
            && let Some(first_seg) = segs.first()
            && let Some(sdir) = live_segment_dir(journal, day, &stream, first_seg)
            && !is_withheld_photo(journal, &sdir)
            && (sdir.join("image_transcript.md").is_file()
                || sdir.join("original.jpg").is_file()
                || sdir.join("original.jpeg").is_file()
                || sdir.join("original.png").is_file()
                || sdir.join("original.heic").is_file()
                || sdir.join("original.webp").is_file())
        {
            has_media = true;
        }
        topics.truncate(6);
        return (truncate_chars(&collapsed, max_chars), topics, has_media);
    }

    // Storyless fallback: description, details, sense.facets[f].activity, topics, image_transcript.md
    let mut parts = Vec::new();
    let desc = row
        .get("description")
        .and_then(Value::as_str)
        .map(str::trim)
        .unwrap_or("");
    if !desc.is_empty() {
        parts.push(desc.to_owned());
    }
    let details = row
        .get("details")
        .and_then(Value::as_str)
        .map(str::trim)
        .unwrap_or("");
    if !details.is_empty() && details != desc {
        parts.push(details.to_owned());
    }

    if let Some(first_seg) = segs.first() {
        let seg_art = read_segment_artifacts(journal, day, &stream, first_seg, facet);
        if !all_private_photos && seg_art.has_media {
            has_media = true;
        }
        if !seg_art.image_caption.is_empty() {
            parts.push(format!("[image: {}]", seg_art.image_caption));
        } else if !seg_art.facet_activity.is_empty()
            && !parts.iter().any(|p| p == &seg_art.facet_activity)
        {
            parts.push(seg_art.facet_activity);
        } else if !seg_art.summary.is_empty() && !parts.iter().any(|p| p == &seg_art.summary) {
            parts.push(seg_art.summary);
        }
        for t in seg_art.topics {
            if !topics.iter().any(|existing| existing == &t) {
                topics.push(t);
            }
        }
    }

    let mut text = collapse_whitespace(&parts.join(" | "));
    if text.is_empty() {
        let act = row
            .get("activity")
            .and_then(Value::as_str)
            .unwrap_or("activity");
        text = format!("({act} via {}, no story)", humanize_stream_label(&stream));
    }
    topics.truncate(6);
    (
        format!("[storyless] {}", truncate_chars(&text, max_chars)),
        topics,
        has_media,
    )
}

type ExcludedActivityKey = (String, String, String, String);

fn collect_existing_exclusions(
    journal: &Path,
    facets: &BTreeMap<String, ActiveFacetInfo>,
    day: &str,
    prev_day: &str,
) -> (BTreeSet<ExcludedActivityKey>, Vec<OpenPrevExperience>) {
    let mut excluded = BTreeSet::new();
    let mut open_prev = Vec::new();
    for facet in facets.keys() {
        for check_day in [prev_day, day] {
            let existing = load_experiences(journal, facet, check_day, true).unwrap_or_default();
            for exp in existing {
                // Respect owner-excluded activities unconditionally.
                for exc in &exp.owner_holds.excluded_activities {
                    let ef = exc.effective_facet(&exp.primary_facet).to_owned();
                    excluded.insert((exc.day.clone(), ef, exc.stream.clone(), exc.id.clone()));
                }
                // Respect muted tombstones (`hidden: true`) AND owner-locked membership
                // so neither muted Experiences nor owner-edited memberships get re-detected.
                if exp.hidden || exp.owner_holds.activities {
                    for act in &exp.activities {
                        let af = act.effective_facet(&exp.primary_facet).to_owned();
                        excluded.insert((act.day.clone(), af, act.stream.clone(), act.id.clone()));
                    }
                }
                // Expose non-hidden late-evening previous-day Experiences for cross-midnight continuation.
                if check_day == prev_day && !exp.hidden && is_late_evening_experience(&exp) {
                    open_prev.push(OpenPrevExperience {
                        id: exp.id,
                        primary_facet: exp.primary_facet,
                        title: exp.title,
                        started_at: exp.started_at,
                        ended_at: exp.ended_at,
                    });
                }
            }
        }
    }
    open_prev.sort_by(|a, b| a.started_at.cmp(&b.started_at).then(a.id.cmp(&b.id)));
    (excluded, open_prev)
}

/// Whether the owner took this activity out, or decides themselves where it
/// goes. A key saved with no stream matches whichever stream the activity has
/// now: no two activities in a facet's day share an id.
fn is_excluded(
    excluded: &BTreeSet<ExcludedActivityKey>,
    day: &str,
    facet: &str,
    stream: &str,
    id: &str,
) -> bool {
    [stream, ""]
        .into_iter()
        .any(|stream| excluded.contains(&(day.into(), facet.into(), stream.into(), id.into())))
}

fn is_late_evening_experience(exp: &ExperienceRecord) -> bool {
    let time_part = exp.ended_at.split(['T', ' ']).nth(1).unwrap_or("");
    let hour: u32 = time_part
        .get(0..2)
        .and_then(|h| h.parse().ok())
        .unwrap_or(0);
    !(3..20).contains(&hour)
}

fn assign_facet_prefixes(facets: &BTreeMap<String, ActiveFacetInfo>) -> BTreeMap<String, String> {
    let mut used = BTreeSet::new();
    let mut prefixes = BTreeMap::new();
    for fname in facets.keys() {
        let clean: String = fname
            .chars()
            .filter(|c| c.is_ascii_alphanumeric())
            .map(|c| c.to_ascii_uppercase())
            .collect();
        let mut chosen = None;
        let mut cands = Vec::new();
        if clean.len() >= 2 {
            cands.push(clean[0..2].to_owned());
            let first = clean.chars().next().unwrap();
            let last = clean.chars().last().unwrap();
            cands.push(format!("{first}{last}"));
        } else if !clean.is_empty() {
            cands.push(clean.clone());
        }
        if clean.len() >= 3 {
            cands.push(clean[0..3].to_owned());
        }
        for cand in cands {
            if used.insert(cand.clone()) {
                chosen = Some(cand);
                break;
            }
        }
        if chosen.is_none() {
            for i in 1..100 {
                let cand = format!("F{i}");
                if used.insert(cand.clone()) {
                    chosen = Some(cand);
                    break;
                }
            }
        }
        prefixes.insert(fname.clone(), chosen.unwrap_or_else(|| "FX".to_owned()));
    }
    prefixes
}

pub(crate) fn extract_location_hints(row: &Map<String, Value>) -> Vec<String> {
    let mut out = Vec::new();
    for key in ["location", "place", "venue"] {
        if let Some(s) = row.get(key).and_then(Value::as_str) {
            let t = s.trim();
            if !t.is_empty() && !out.iter().any(|e: &String| e.eq_ignore_ascii_case(t)) {
                out.push(t.to_owned());
            }
        }
    }
    if let Some(arr) = row.get("locations").and_then(Value::as_array) {
        for v in arr {
            if let Some(s) = v.as_str() {
                let t = s.trim();
                if !t.is_empty() && !out.iter().any(|e| e.eq_ignore_ascii_case(t)) {
                    out.push(t.to_owned());
                }
            }
        }
    }
    out
}

/// Build the deterministic multi-facet daily activity pool for `day` (plus `day - 1 >= 20:00`).
pub fn load_day_multi_facet_pool(
    journal: &Path,
    day: &str,
    facets_filter: Option<&[String]>,
) -> Result<DayPool, String> {
    if day.len() != 8 || solstone_core_time::parse_day(day).is_none() {
        return Err(format!("invalid day key: {day}"));
    }
    let prev_day =
        prev_day_key(day).ok_or_else(|| format!("cannot compute previous day for {day}"))?;
    let facets = load_active_facets(journal, facets_filter)?;
    let owner = OwnerIdentity::load(journal);
    let persons = PersonIndex::load(journal);
    let named = LazyCell::new(|| ActivityPeople::load(journal));
    let day_beside = solstone_core_location::DayBeside::read(journal, day);
    let prev_beside = solstone_core_location::DayBeside::read(journal, &prev_day);
    let (excluded_keys, open_prev_experiences) =
        collect_existing_exclusions(journal, &facets, day, &prev_day);

    struct RawCandidate {
        day: String,
        is_prev_evening: bool,
        facet: String,
        row: Map<String, Value>,
    }

    let mut kept_all: Vec<RawCandidate> = Vec::new();
    for fname in facets.keys() {
        // Current day
        let mut raw_cur = load_activity_records(journal, fname, day, true).unwrap_or_default();
        leave_out_removed(journal, day, &mut raw_cur);
        let live_cur: Vec<Map<String, Value>> = raw_cur
            .into_iter()
            .filter(|r| {
                let stream = row_stream(journal, day, r);
                if !is_live_activity_for_stream(r, &stream) {
                    return false;
                }
                let id = r.get("id").and_then(Value::as_str).unwrap_or("");
                !is_excluded(&excluded_keys, day, fname, &stream, id)
            })
            .collect();
        for row in collapse_m5_subsets(journal, day, live_cur) {
            kept_all.push(RawCandidate {
                day: day.to_owned(),
                is_prev_evening: false,
                facet: fname.clone(),
                row,
            });
        }

        // Previous day >= 20:00 lookback
        let mut raw_prev =
            load_activity_records(journal, fname, &prev_day, true).unwrap_or_default();
        leave_out_removed(journal, &prev_day, &mut raw_prev);
        let live_prev: Vec<Map<String, Value>> = raw_prev
            .into_iter()
            .filter(|r| {
                let stream = row_stream(journal, &prev_day, r);
                if !is_live_activity_for_stream(r, &stream) {
                    return false;
                }
                let segs = row_segments(r);
                let Some((_, end_s)) = activity_segments_bounds(&segs) else {
                    return false;
                };
                if end_s < 20 * 3600 {
                    return false;
                }
                let id = r.get("id").and_then(Value::as_str).unwrap_or("");
                !is_excluded(&excluded_keys, &prev_day, fname, &stream, id)
            })
            .collect();
        for row in collapse_m5_subsets(journal, &prev_day, live_prev) {
            kept_all.push(RawCandidate {
                day: prev_day.clone(),
                is_prev_evening: true,
                facet: fname.clone(),
                row,
            });
        }
    }

    // Cross-facet segment map for A1 twin tagging
    let mut seg_to_facets: BTreeMap<(String, String, String), BTreeSet<String>> = BTreeMap::new();
    for cand in &kept_all {
        let stream = row_stream(journal, &cand.day, &cand.row);
        for seg in row_segments(&cand.row) {
            seg_to_facets
                .entry((cand.day.clone(), stream.clone(), seg))
                .or_default()
                .insert(cand.facet.clone());
        }
    }

    kept_all.sort_by(|a, b| {
        let prev_cmp = b.is_prev_evening.cmp(&a.is_prev_evening);
        let sa = activity_segments_bounds(&row_segments(&a.row)).map_or(i64::MAX, |(s, _)| s);
        let sb = activity_segments_bounds(&row_segments(&b.row)).map_or(i64::MAX, |(s, _)| s);
        let id_a = a.row.get("id").and_then(Value::as_str).unwrap_or("");
        let id_b = b.row.get("id").and_then(Value::as_str).unwrap_or("");
        prev_cmp
            .then_with(|| sa.cmp(&sb))
            .then_with(|| a.facet.cmp(&b.facet))
            .then_with(|| id_a.cmp(id_b))
    });

    let facet_prefixes = assign_facet_prefixes(&facets);
    let mut facet_counters: BTreeMap<String, usize> =
        facets.keys().map(|f| (f.clone(), 0)).collect();
    let mut items = Vec::with_capacity(kept_all.len());

    for cand in kept_all {
        let counter = facet_counters.entry(cand.facet.clone()).or_insert(0);
        *counter += 1;
        let pfx = facet_prefixes
            .get(&cand.facet)
            .map(String::as_str)
            .unwrap_or("FX");
        let handle = format!("{pfx}{counter:02}");
        let segs = row_segments(&cand.row);
        let Some((start_s, end_s)) = activity_segments_bounds(&segs) else {
            continue;
        };
        let duration_min = ((end_s - start_s) as f64 / 60.0).round().max(0.0) as i64;
        let stream = row_stream(journal, &cand.day, &cand.row);
        let id = cand
            .row
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        let activity = cand
            .row
            .get("activity")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        let description = cand
            .row
            .get("description")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_owned();
        let has_story = !row_story_body(&cand.row).is_empty();
        let playback = cand.row.get("playback").and_then(Value::as_bool);
        let (summary, topics, has_media) =
            extract_row_fallback_summary(journal, &cand.row, &cand.day, &cand.facet, 260);

        let corroborated_entity_ids: Vec<String> = extract_corroborated_people(
            journal,
            &[(cand.day.clone(), cand.row.clone())],
            &owner,
            &persons,
        )
        .into_iter()
        .map(|p| p.entity_id)
        .collect();

        // One label for each person. Whoever nothing shows to have been there,
        // like a name that was only on a screen, is a maybe.
        struct Label {
            id: Option<String>,
            name: String,
            was_there: bool,
        }
        let mut people: Vec<Label> = Vec::new();
        let mut has_unnamed_voice_attendees = false;
        if let Some(parts) = cand.row.get("participation").and_then(Value::as_array) {
            for pt in parts {
                let Some(obj) = pt.as_object() else {
                    continue;
                };
                let nm = obj.get("name").and_then(Value::as_str).unwrap_or("").trim();
                let eid = obj
                    .get("entity_id")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .trim();
                let role = obj
                    .get("role")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_lowercase();
                let identity = persons.participant_identity(journal, eid);
                if nm.is_empty() || owner.is_owner(eid, nm, &identity) {
                    continue;
                }
                if !matches!(role.as_str(), "attendee" | "corresponded" | "heard") {
                    continue;
                }
                let id = match identity {
                    ParticipantIdentity::Excluded => continue,
                    ParticipantIdentity::Unresolved => None,
                    ParticipantIdentity::Person(id, _) => Some(id),
                };
                if solstone_core_facets::is_speaker_or_unknown_name(nm) {
                    if role == "attendee" {
                        has_unnamed_voice_attendees = true;
                    }
                    continue;
                }
                // No id says whose it is, so it may be the name of someone hidden.
                if id.is_none() && named.hides_person(Some(&cand.facet), nm, Some(eid)) {
                    continue;
                }
                let label = Label {
                    was_there: id
                        .as_ref()
                        .is_some_and(|id| corroborated_entity_ids.contains(id)),
                    id,
                    name: nm.to_owned(),
                };
                let listed = people.iter().position(|known| {
                    (label.id.is_some() && known.id == label.id)
                        || fold_name(&known.name) == fold_name(nm)
                });
                match listed {
                    Some(at) if label.was_there && !people[at].was_there => people[at] = label,
                    Some(_) => {}
                    None if people.len() < 6 => people.push(label),
                    None => {}
                }
            }
        }
        let people_labels = people
            .into_iter()
            .map(|label| format!("{}{}", label.name, if label.was_there { "" } else { "?" }))
            .collect();

        let mut other_facets = BTreeSet::new();
        for seg in &segs {
            if let Some(fset) = seg_to_facets.get(&(cand.day.clone(), stream.clone(), seg.clone()))
            {
                for f in fset {
                    if f != &cand.facet {
                        other_facets.insert(f.clone());
                    }
                }
            }
        }

        let mut location_hints = extract_location_hints(&cand.row);
        let beside_lookup = if cand.is_prev_evening {
            &prev_beside
        } else {
            &day_beside
        };
        let beside = beside_lookup.beside(
            clamped_day_span(start_s, end_s),
            (!stream.is_empty()).then_some(stream.as_str()),
        );
        // In Stage 1A detection digests, emit device-reported DayBeside hints only for
        // explicitly named specific place visits ("at <Venue>" / owner-named saved place),
        // omitting coarse ambient city/area ("in …" / "near …") labels — including unnamed
        // auto-clustered PlaceStore spots — that repeat across unrelated home/desk rows
        // and bias small models toward over-merging. Stage 2 composition still merges
        // full DayBeside (specific + area) for grounded locations[].
        let specific_beside = beside
            .as_ref()
            .filter(|b| b.words.trim_start().to_ascii_lowercase().starts_with("at "));
        merge_beside_location_hint(&mut location_hints, specific_beside);

        items.push(PoolItem {
            handle,
            day: cand.day,
            is_prev_evening: cand.is_prev_evening,
            facet: cand.facet,
            stream,
            id,
            activity,
            start_s,
            end_s,
            start_hm: format_hm(start_s),
            end_hm: format_hm(end_s),
            duration_min,
            segments: segs,
            has_story,
            has_media,
            playback,
            cross_facet_twins: other_facets.into_iter().collect(),
            people: people_labels,
            corroborated_entity_ids,
            has_unnamed_voice_attendees,
            location_hints,
            topics: topics.into_iter().take(5).collect(),
            description,
            summary,
        });
    }

    Ok(DayPool {
        day: day.to_owned(),
        prev_day,
        owner,
        facets,
        facet_prefixes,
        items,
        excluded_keys,
        open_prev_experiences,
    })
}

pub(crate) fn collapse_whitespace(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub(crate) fn truncate_chars(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        return text.to_owned();
    }
    let keep = max_chars.saturating_sub(1);
    let prefix: String = text.chars().take(keep).collect();
    format!("{}…", prefix.trim_end())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// A delete passed these over, as their lines couldn't be read then.
    #[test]
    fn an_activity_of_a_deleted_recording_is_not_in_the_pool() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let activities = root.join("facets/work/activities");
        fs::create_dir_all(&activities).unwrap();
        fs::write(root.join("facets/work/facet.json"), "{}").unwrap();
        for (day, hour) in [("20260703", "21"), ("20260704", "12")] {
            let mut lines = String::new();
            for (id, minute) in [("deleted", "00"), ("kept", "30")] {
                let segment = format!("{hour}{minute}00_60");
                let row = json!({"id": format!("{id}-{day}"), "activity": "call",
                    "stream": "mobile", "segments": [segment]});
                lines.push_str(&format!("{row}\n"));
                let dir = root
                    .join("chronicle")
                    .join(day)
                    .join("mobile")
                    .join(segment);
                fs::create_dir_all(&dir).unwrap();
                if id == "deleted" {
                    fs::write(dir.join("tombstone.json"), "{}").unwrap();
                }
            }
            fs::write(activities.join(format!("{day}.jsonl")), lines).unwrap();
        }
        let pool = load_day_multi_facet_pool(root, "20260704", None).unwrap();
        let ids: BTreeSet<&str> = pool.items.iter().map(|item| item.id.as_str()).collect();
        assert_eq!(ids, ["kept-20260703", "kept-20260704"].into());
    }

    /// An earlier version wrote these about Strava workouts, and no workout's
    /// listing has taken them in: one on the day, and one the evening before.
    #[test]
    fn an_earlier_strava_activity_is_not_in_the_pool() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let activities = root.join("facets/work/activities");
        fs::create_dir_all(&activities).unwrap();
        fs::write(root.join("facets/work/facet.json"), "{}").unwrap();
        for (day, hour) in [("20260703", "21"), ("20260704", "12")] {
            let mut lines = String::new();
            for (id, stream, minute) in [("run", "import.strava", "00"), ("call", "mobile", "30")] {
                let row = json!({"id": format!("{id}-{day}"), "activity": "social",
                    "stream": stream, "segments": [format!("{hour}{minute}00_300")]});
                lines.push_str(&format!("{row}\n"));
            }
            fs::write(activities.join(format!("{day}.jsonl")), lines).unwrap();
        }
        let pool = load_day_multi_facet_pool(root, "20260704", None).unwrap();
        let ids: BTreeSet<&str> = pool.items.iter().map(|item| item.id.as_str()).collect();
        assert_eq!(ids, ["call-20260703", "call-20260704"].into());
    }

    /// The owner named them with a word for "no stream". One was recorded straight into the
    /// day's folder and one's recording is somewhere else.
    #[test]
    fn an_activity_the_owner_grouped_by_the_word_default_is_not_offered_again() {
        use solstone_core_facets::{
            ActivityRef, create_facet, create_owner_experience, resolve_default_stream,
        };

        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let activities = root.join("facets/work/activities");
        create_facet(root, "work", "Work", "", "#6366f1", "", None).unwrap();
        fs::create_dir_all(&activities).unwrap();
        let mut lines = String::new();
        for (id, segment) in [
            ("in-day", "120000_60"),
            ("in-day-ungrouped", "121000_60"),
            ("elsewhere", "122000_60"),
            ("elsewhere-ungrouped", "123000_60"),
        ] {
            let row = json!({"id": id, "activity": "call", "segments": [segment]});
            lines.push_str(&format!("{row}\n"));
            if id.starts_with("in-day") {
                fs::create_dir_all(root.join("chronicle/20260704").join(segment)).unwrap();
            }
        }
        fs::write(activities.join("20260704.jsonl"), lines).unwrap();
        let offered = || {
            let pool = load_day_multi_facet_pool(root, "20260704", None).unwrap();
            let ids = pool.items.into_iter().map(|item| item.id);
            ids.collect::<BTreeSet<String>>()
        };
        assert_eq!(offered().len(), 4);
        let mut acts = ["in-day", "elsewhere"].map(|id| ActivityRef {
            day: "20260704".to_owned(),
            stream: "default".to_owned(),
            id: id.to_owned(),
            facet: None,
        });
        for act in &mut acts {
            resolve_default_stream(root, "work", act);
        }
        let now = "2026-07-04T21:00:00Z";
        create_owner_experience(root, "work", acts.into(), None, None, "owner", now).unwrap();
        let left = ["elsewhere-ungrouped", "in-day-ungrouped"].map(str::to_owned);
        assert_eq!(offered(), left.into());
    }

    /// An earlier version saved an activity with no stream for one recorded
    /// straight into the day's folder, which now has a name.
    #[test]
    fn an_activity_the_owner_hid_with_no_stream_is_not_offered_again() {
        use solstone_core_facets::{ActivityRef, create_facet, create_owner_experience};

        for (stream, hides) in [("", true), ("mobile", false)] {
            let tmp = tempfile::tempdir().unwrap();
            let root = tmp.path();
            create_facet(root, "work", "Work", "", "#6366f1", "", None).unwrap();
            let activities = root.join("facets/work/activities");
            fs::create_dir_all(&activities).unwrap();
            // The evening before is looked at too.
            for (day, segment) in [("20260704", "120000_60"), ("20260703", "210000_60")] {
                let row =
                    json!({"id": format!("call-{day}"), "activity": "call", "segments": [segment]});
                fs::write(activities.join(format!("{day}.jsonl")), format!("{row}\n")).unwrap();
                fs::create_dir_all(root.join("chronicle").join(day).join(segment)).unwrap();
            }
            let offered = || {
                load_day_multi_facet_pool(root, "20260704", None)
                    .unwrap()
                    .items
                    .len()
            };
            assert_eq!(offered(), 2);
            for day in ["20260704", "20260703"] {
                let act = ActivityRef {
                    day: day.to_owned(),
                    stream: stream.to_owned(),
                    id: format!("call-{day}"),
                    facet: None,
                };
                let now = "2026-07-04T21:00:00Z";
                create_owner_experience(root, "work", vec![act], None, None, "owner", now).unwrap();
            }
            assert_eq!(offered(), if hides { 0 } else { 2 }, "{stream:?}");
        }
    }

    #[test]
    fn daily_pool_identity_reads_are_independent_of_participation_count() {
        use solstone_core_entity::{identity_read_count, reset_test_counters};

        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let activities = root.join("facets/work/activities");
        fs::create_dir_all(&activities).unwrap();
        fs::write(root.join("facets/work/facet.json"), "{}").unwrap();
        for (id, name) in [("alex", "Alex"), ("blair", "Blair")] {
            let dir = root.join("entities").join(id);
            fs::create_dir_all(&dir).unwrap();
            fs::write(
                dir.join("entity.json"),
                json!({"type": "Person", "name": name}).to_string(),
            )
            .unwrap();
        }
        fs::write(
            root.join("entities/retired.json"),
            r#"{"ids":{"old":{"state":"merged","dir":"old","successor":"blair"}}}"#,
        )
        .unwrap();

        let read_pool = |count: u32| {
            let mut lines = String::new();
            for i in 0..count {
                let row = json!({
                    "id": format!("call-{i}"), "activity": "call", "stream": "mobile",
                    "segments": [format!("12{i:02}00_60")],
                    "participation": [
                        {"entity_id":"alex", "name":"Alex", "role":"attendee", "source":"audio"},
                        {"entity_id":"old", "name":"Blair", "role":"heard", "source":"audio"}
                    ]
                });
                lines.push_str(&row.to_string());
                lines.push('\n');
            }
            fs::write(activities.join("20260704.jsonl"), lines).unwrap();
            reset_test_counters();
            let pool = load_day_multi_facet_pool(root, "20260704", None).unwrap();
            assert_eq!(pool.items.len(), count as usize);
            for item in pool.items {
                assert_eq!(item.corroborated_entity_ids, ["alex", "blair"]);
            }
            identity_read_count()
        };
        let one_activity = read_pool(1);
        assert!(one_activity > 0);
        assert_eq!(read_pool(32), one_activity);
    }

    #[test]
    fn stage1_participation_respects_entity_exclusions() {
        use super::super::detect::render_stage1a_facet_digest;

        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let activities = root.join("facets/work/activities");
        fs::create_dir_all(&activities).unwrap();
        fs::write(root.join("facets/work/facet.json"), "{}").unwrap();
        for (dir, entity) in [
            (
                "hidden_dir",
                json!({"id":"hidden", "name":"Hidden", "type":"Person", "blocked":true}),
            ),
            ("company", json!({"name":"Company", "type":"Organization"})),
            ("alex", json!({"name":"Canonical Alex", "type":"Person"})),
        ] {
            let folder = root.join("entities").join(dir);
            fs::create_dir_all(&folder).unwrap();
            fs::write(folder.join("entity.json"), entity.to_string()).unwrap();
        }
        let retired = json!({"ids":{
            "gone":{"state":"deleted","dir":"gone_dir"},
            "old_hidden":{"state":"merged","dir":"old_hidden","successor":"hidden"},
            "old_gone":{"state":"merged","dir":"old_gone","successor":"gone"},
            "old_alex":{"state":"merged","dir":"old_alex","successor":"alex"}
        }});
        fs::write(root.join("entities/retired.json"), retired.to_string()).unwrap();

        let cases = [
            ("hidden", "Blocked sentinel", None),
            ("hidden_dir", "Folder sentinel", None),
            ("gone", "Deleted sentinel", None),
            ("gone_dir", "Deleted folder sentinel", None),
            ("old_hidden", "Blocked merge sentinel", None),
            ("old_gone", "Deleted merge sentinel", None),
            ("company", "Company sentinel", None),
            ("old_alex", "Stored Alex", Some("Stored Alex")),
            ("historical", "Historical hint", Some("Historical hint?")),
            ("", "Unlinked hint", Some("Unlinked hint?")),
            ("hidden", "Speaker 1", None),
            ("", "Speaker 2", None),
        ];
        let mut lines = String::new();
        for (i, (id, name, _)) in cases.iter().enumerate() {
            let row = json!({
                "id":format!("call-{i}"), "activity":"call", "stream":"mobile",
                "segments":[format!("12{i:02}00_60")],
                "participation":[{"entity_id":id, "name":name, "role":"attendee", "source":"audio"}]
            });
            lines.push_str(&row.to_string());
            lines.push('\n');
        }
        fs::write(activities.join("20260704.jsonl"), lines).unwrap();
        let pool = load_day_multi_facet_pool(root, "20260704", None).unwrap();
        let (digest, _) = render_stage1a_facet_digest(&pool, "work", &[], 1024, 0).unwrap();
        assert_eq!(pool.items.len(), cases.len());
        for (i, (id, name, label)) in cases.iter().enumerate() {
            let item = pool
                .items
                .iter()
                .find(|item| item.id == format!("call-{i}"))
                .unwrap();
            assert_eq!(item.people, label.iter().copied().collect::<Vec<_>>());
            if let Some(label) = label {
                assert!(digest.contains(label));
            } else {
                assert!(!digest.contains(name));
            }
            if *id == "old_alex" {
                assert_eq!(item.corroborated_entity_ids, ["alex"]);
            } else {
                assert!(item.corroborated_entity_ids.is_empty());
            }
            assert_eq!(item.has_unnamed_voice_attendees, *name == "Speaker 2");
        }
        assert_eq!(digest.matches("multi-speaker").count(), 1);
    }

    /// One activity of 40 minutes, with the people listed on it.
    fn pool_item(root: &Path, activity: &str, stream: &str, participation: Value) -> PoolItem {
        let activities = root.join("facets/work/activities");
        fs::create_dir_all(&activities).unwrap();
        fs::write(root.join("facets/work/facet.json"), "{}").unwrap();
        let row = json!({
            "id": "one", "activity": activity, "stream": stream, "participation": participation,
            "segments": ["120000_1200", "122000_1200"], "description": "Fixed the garden planner.",
        });
        fs::write(activities.join("20260704.jsonl"), format!("{row}\n")).unwrap();
        let mut pool = load_day_multi_facet_pool(root, "20260704", None).unwrap();
        assert_eq!(pool.items.len(), 1);
        pool.items.remove(0)
    }

    fn save_person(root: &Path, id: &str, entity: Value) {
        let mut entity = entity;
        entity["id"] = json!(id);
        entity["type"] = json!("Person");
        solstone_core_entity::save_entity_identity(root, id, &entity, None).unwrap();
    }

    fn attendee(id: &str, name: &str, source: &str) -> Value {
        json!({"entity_id": id, "name": name, "role": "attendee", "source": source})
    }

    /// A name on a screen says nobody was there, and time alone stays that.
    #[test]
    fn a_person_only_on_a_screen_is_a_maybe() {
        use super::super::detect::passes_d1_solo_pregate;
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        save_person(root, "mina", json!({"name": "Mina Okafor"}));
        let mina = |source: &str| attendee("mina", "Mina Okafor", source);
        let passes = |item: &PoolItem| {
            passes_d1_solo_pregate(std::slice::from_ref(item), "work", "Garden planner", "")
        };

        let alone = pool_item(root, "coding", "desk", json!([mina("screen")]));
        assert_eq!(alone.people, ["Mina Okafor?"]);
        assert!(!passes(&alone));
        let call = pool_item(root, "call", "mobile", json!([mina("audio")]));
        assert_eq!(call.people, ["Mina Okafor"]);
        assert!(passes(&call));
    }

    /// And no doubt about them once one of their rows shows they were there,
    /// whichever comes first, also where another isn't linked to anyone.
    #[test]
    fn a_person_listed_more_than_once_has_one_name() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        save_person(root, "mina", json!({"name": "Mina Okafor"}));
        let heard = attendee("mina", "Mina Okafor", "audio");
        let unlinked = attendee("", "mina okafor", "screen");
        let short = attendee("mina", "Mina", "screen");
        for (listed, name) in [
            (json!([unlinked, heard]), "Mina Okafor"),
            (json!([heard, unlinked]), "Mina Okafor"),
            (json!([heard, short]), "Mina Okafor"),
            (json!([short, heard]), "Mina"),
        ] {
            let both = pool_item(root, "coding", "desk", listed.clone());
            assert_eq!(both.people, [name], "{listed}");
        }
    }

    /// The model never gets the name of someone the owner hid, also where no id
    /// says it's theirs. Someone visible of that name is still listed.
    #[test]
    fn a_hidden_name_nothing_links_is_not_offered() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let hidden = json!({"name": "Bob Finch", "aka": ["Finchy"], "blocked": true});
        save_person(root, "bob", hidden);
        for name in ["Sam Rivera", "Mina Okafor"] {
            let id = name.to_lowercase().replace(' ', "_");
            save_person(root, &id, json!({"name": name}));
        }
        save_person(
            root,
            "sam_2",
            json!({"name": "Sam Rivera", "blocked": true}),
        );
        let place = json!({"id": "finchy", "name": "Finchy", "type": "Place"});
        solstone_core_entity::save_entity_identity(root, "finchy", &place, None).unwrap();
        let names = root.join("facets").join("work").join("hidden-names.json");
        fs::create_dir_all(names.parent().unwrap()).unwrap();
        let in_facet =
            json!({"names": [{"name": "Cleo Hart", "hidden_at": "2026-01-02T03:04:05Z"}]});
        fs::write(&names, in_facet.to_string()).unwrap();
        let listed = |name: &str| {
            let call = json!([attendee("", name, "audio")]);
            pool_item(root, "call", "mobile", call).people
        };
        for name in ["Bob Finch", "bob finch", "Finchy", "Cleo Hart"] {
            assert_eq!(listed(name), Vec::<String>::new(), "{name}");
        }
        for name in ["Sam Rivera", "Mina Okafor", "Dana Wells"] {
            assert_eq!(listed(name), [format!("{name}?")]);
        }

        // When who is hidden can't be read, only someone linked is.
        fs::write(&names, "{").unwrap();
        assert_eq!(listed("Dana Wells"), Vec::<String>::new());
        let linked = json!([attendee("mina_okafor", "Mina Okafor", "audio")]);
        assert_eq!(
            pool_item(root, "call", "mobile", linked).people,
            ["Mina Okafor"]
        );
        let unnamed = json!([attendee("", "Speaker 2", "audio")]);
        assert!(pool_item(root, "call", "mobile", unnamed).has_unnamed_voice_attendees);
    }

    /// The owner is Ada Lovelace, who took in `old_ada`, and a friend is saved.
    fn owner_and_friend(identity: Value, friend: &str) -> tempfile::TempDir {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        fs::create_dir_all(root.join("config")).unwrap();
        let config = json!({"identity": identity}).to_string();
        fs::write(root.join("config/journal.json"), config).unwrap();
        let owner = json!({"name": "Ada Lovelace", "is_principal": true, "aka": ["Countess L"]});
        save_person(root, "ada", owner);
        save_person(root, "friend", json!({"name": friend}));
        let merged = json!({"state": "merged", "dir": "old_ada", "successor": "ada"});
        let retired = json!({"ids": {"old_ada": merged}}).to_string();
        fs::write(root.join("entities/retired.json"), retired).unwrap();
        tmp
    }

    /// Who a call with this one person listed was with: names, and saved ids.
    fn call_with(tmp: &tempfile::TempDir, id: &str, name: &str) -> (Vec<String>, Vec<String>) {
        let listed = json!([attendee(id, name, "audio")]);
        let item = pool_item(tmp.path(), "call", "mobile", listed);
        (item.people, item.corroborated_entity_ids)
    }

    #[test]
    fn a_friend_with_the_owners_first_name_is_company() {
        let tmp = owner_and_friend(json!({"name": "Ada Lovelace"}), "Ada Byron");
        let friend = (vec!["Ada".to_owned()], vec!["friend".to_owned()]);
        assert_eq!(call_with(&tmp, "friend", "Ada"), friend);
        // With no id, nobody can say which Ada this is.
        assert_eq!(call_with(&tmp, "", "Ada").0, ["Ada?"]);
    }

    /// The owner goes by a name that is a friend's whole name.
    #[test]
    fn a_friend_with_the_name_the_owner_goes_by_is_company() {
        let tmp = owner_and_friend(json!({"name": "Ada Lovelace", "preferred": "Ada"}), "Ada");
        let friend = (vec!["Ada".to_owned()], vec!["friend".to_owned()]);
        assert_eq!(call_with(&tmp, "friend", "Ada"), friend);
        assert_eq!(call_with(&tmp, "", "Ada"), (Vec::new(), Vec::new()));
    }

    /// By another saved name, by a full name, by an id from before a merge,
    /// and saved a second time.
    #[test]
    fn the_owner_is_never_company() {
        let tmp = owner_and_friend(json!({"name": "Ada Lovelace"}), "Ada Lovelace");
        for (id, name) in [
            ("", "Countess L"),
            ("", "Ada Lovelace"),
            ("ada", "Ada"),
            ("old_ada", "Ada"),
            ("friend", "Ada"),
        ] {
            let nobody = (Vec::new(), Vec::new());
            assert_eq!(call_with(&tmp, id, name), nobody, "{id} {name}");
        }
    }

    #[test]
    fn m5_collapse_keeps_superset_and_drops_strict_subset() {
        let big = json!({
            "id": "a_big",
            "stream": "watch",
            "activity": "social",
            "segments": ["180000_300", "180500_300", "181000_300"],
            "story": {"body": "Full dinner."}
        })
        .as_object()
        .unwrap()
        .clone();
        let sub = json!({
            "id": "a_sub",
            "stream": "watch",
            "activity": "social",
            "segments": ["180500_300"],
            "story": {"body": "Snippet."}
        })
        .as_object()
        .unwrap()
        .clone();
        let tmp = tempfile::tempdir().unwrap();
        let kept = collapse_m5_subsets(tmp.path(), "20260304", vec![sub, big]);
        assert_eq!(kept.len(), 1);
        assert_eq!(kept[0].get("id").and_then(Value::as_str), Some("a_big"));
    }

    #[test]
    fn humanize_stream_maps_internal_tokens_cleanly() {
        assert_eq!(humanize_stream_label("obsidian"), "notes");
        assert_eq!(humanize_stream_label("import.image"), "photo");
        assert_eq!(humanize_stream_label("ios_screenshots"), "screenshot");
        assert_eq!(humanize_stream_label("tmux"), "terminal");
        assert_eq!(humanize_stream_label("watch-audio"), "audio");
        assert_eq!(humanize_stream_label("ios_mobile"), "mobile");
    }

    #[test]
    fn segments_bounds_clusters_sparse_mixed_timezone_outlier() {
        // Two 5-minute segments separated by a 6-hour legacy UTC/local gap.
        let segs = vec!["015400_300".to_owned(), "075000_300".to_owned()];
        let (s, e) = activity_segments_bounds(&segs).expect("bounds");
        assert_eq!(e - s, 300);
        assert_eq!(s, 7 * 3600 + 50 * 60);
    }

    #[test]
    fn computer_activity_classifies_legacy_empty_stream_by_activity_type() {
        assert!(is_computer_activity("", "terminal"));
        assert!(is_computer_activity("", "ai_conversation"));
        assert!(is_computer_activity("device_2", "productivity"));
        assert!(!is_computer_activity("watch-audio", "social"));
    }

    #[test]
    fn live_activity_filters_whole_playback_and_storyless_passive_media_only() {
        let passive_audio_media = json!({
            "id": "m1",
            "stream": "device_watch-audio",
            "activity": "media",
            "segments": ["190000_300"]
        })
        .as_object()
        .unwrap()
        .clone();
        assert!(!is_live_activity(&passive_audio_media));

        let passive_video = json!({
            "id": "v1",
            "stream": "ios_browser",
            "activity": "video",
            "segments": ["200000_300"]
        })
        .as_object()
        .unwrap()
        .clone();
        assert!(!is_live_activity(&passive_video));

        let whole_playback = json!({
            "id": "p1",
            "stream": "device_watch-audio",
            "activity": "social",
            "playback": true,
            "segments": ["210000_300"],
            "story": {"body": "Owner marked this recording as playback."}
        })
        .as_object()
        .unwrap()
        .clone();
        assert!(!is_live_activity(&whole_playback));

        let synced_photo = json!({
            "id": "ph1",
            "stream": "photos",
            "activity": "media",
            "segments": ["120000_0"]
        })
        .as_object()
        .unwrap()
        .clone();
        assert!(is_live_activity(&synced_photo));

        let storied_media = json!({
            "id": "sm1",
            "stream": "desk",
            "activity": "media",
            "segments": ["140000_240"],
            "story": {"body": "Attended an afternoon performance."}
        })
        .as_object()
        .unwrap()
        .clone();
        assert!(is_live_activity(&storied_media));
    }

    #[test]
    fn beside_location_helpers_strip_prepositions_and_dedupe() {
        assert_eq!(
            strip_location_preposition("at Civic Library"),
            "Civic Library"
        );
        assert_eq!(
            strip_location_preposition("near Golden, Colorado"),
            "Golden, Colorado"
        );
        assert_eq!(strip_location_preposition("Cedar Park"), "Cedar Park");
        let mut hints = vec!["Cedar Park".to_owned()];
        let dup = solstone_core_location::Beside {
            device: "your iphone".to_owned(),
            words: "at Cedar Park".to_owned(),
            place_id: None,
            point: None,
        };
        merge_beside_location_hint(&mut hints, Some(&dup));
        assert_eq!(hints, vec!["Cedar Park"]);
        let fresh = solstone_core_location::Beside {
            device: "your iphone".to_owned(),
            words: "near Golden, Colorado".to_owned(),
            place_id: None,
            point: None,
        };
        merge_beside_location_hint(&mut hints, Some(&fresh));
        assert_eq!(hints, vec!["Cedar Park", "near Golden, Colorado"]);
    }

    #[test]
    fn private_library_photos_are_withheld_from_artifacts_and_activity_summaries() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let day = "20261201";

        let write_photo_seg = |seg: &str, marker: Option<(&str, &[u8])>, with_sense: bool| {
            let dir = root.join("chronicle").join(day).join("photos").join(seg);
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join("original.jpg"), b"jpg").unwrap();
            fs::write(
                dir.join("image_transcript.md"),
                "# Beach\n\n> [image description]\n> Private beach snapshot.\n",
            )
            .unwrap();
            if with_sense {
                let tdir = dir.join("talents");
                fs::create_dir_all(&tdir).unwrap();
                fs::write(
                    tdir.join("sense.json"),
                    json!({
                        "activity_summary": "Walked near the shoreline.",
                        "topics": ["walk", "coast"]
                    })
                    .to_string(),
                )
                .unwrap();
            }
            if let Some((name, bytes)) = marker {
                fs::write(dir.join(name), bytes).unwrap();
            }
        };

        // Mixed segment with private pending photo + audio sense.json keeps summary/topics, omits photo.
        write_photo_seg(
            "100000_0",
            Some((
                solstone_core_format::content::LIBRARY_PHOTO_RESULT,
                br#"{"status":"pending"}"#,
            )),
            true,
        );
        let mixed = read_segment_artifacts(root, day, "photos", "100000_0", "personal");
        assert_eq!(mixed.summary, "Walked near the shoreline.");
        assert_eq!(mixed.topics, vec!["walk", "coast"]);
        assert!(mixed.image_caption.is_empty());
        assert!(!mixed.has_media);

        // Kept photo and legacy no-result photo expose caption and has_media.
        write_photo_seg(
            "100100_0",
            Some((
                solstone_core_format::content::LIBRARY_PHOTO_RESULT,
                br#"{"status":"kept"}"#,
            )),
            false,
        );
        let kept = read_segment_artifacts(root, day, "photos", "100100_0", "personal");
        assert!(!kept.image_caption.is_empty());
        assert!(kept.has_media);

        write_photo_seg("100200_0", None, false);
        let legacy = read_segment_artifacts(root, day, "photos", "100200_0", "personal");
        assert!(!legacy.image_caption.is_empty());
        assert!(legacy.has_media);

        // Trashed sibling segment for multi-segment storyless test.
        let trashed = root.join("chronicle").join(day).join("photos/095900_0");
        fs::create_dir_all(&trashed).unwrap();
        fs::write(
            trashed.join("tombstone.json"),
            r#"{"trashed_at":"2026-12-01T12:00:00Z"}"#,
        )
        .unwrap();

        // Story row referencing only private photo => has_media == false.
        let story_private = json!({
            "stream": "photos",
            "segments": ["100000_0"],
            "story": {"body": "Morning walk."}
        })
        .as_object()
        .unwrap()
        .clone();
        assert!(!extract_row_fallback_summary(root, &story_private, day, "personal", 200).2);

        // Storyless row referencing only private photo => has_media == false.
        let storyless_private = json!({
            "stream": "photos",
            "segments": ["100000_0"],
            "description": "Morning walk"
        })
        .as_object()
        .unwrap()
        .clone();
        let (text, _, has_media) =
            extract_row_fallback_summary(root, &storyless_private, day, "personal", 200);
        assert!(!has_media);
        assert!(!text.contains("Private beach snapshot"));

        // Storyless multi-segment [trashed, private] => has_media == false (no first-seg bypass).
        let multi_trashed_private = json!({
            "stream": "photos",
            "segments": ["095900_0", "100000_0"],
            "description": "Morning walk"
        })
        .as_object()
        .unwrap()
        .clone();
        assert!(
            !extract_row_fallback_summary(root, &multi_trashed_private, day, "personal", 200).2
        );

        // Multi-segment [private, kept] => has_media == true.
        let multi_mixed = json!({
            "stream": "photos",
            "segments": ["100000_0", "100100_0"],
            "story": {"body": "Morning walk."}
        })
        .as_object()
        .unwrap()
        .clone();
        assert!(extract_row_fallback_summary(root, &multi_mixed, day, "personal", 200).2);
    }

    /// A photo library's stream can have another name, and its record says what
    /// it is. A photo there that isn't kept is withheld all the same.
    #[test]
    fn a_waiting_photo_in_a_library_stream_of_another_name_is_withheld() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let day = "20261201";
        fs::create_dir_all(root.join("streams")).unwrap();
        for (stream, source) in [("mina_library", "photos"), ("mina_camera", "folder")] {
            let record = json!({
                "name": stream, "kind": "observer", "host": null, "platform": null,
                "created_at": 1, "last_day": null, "last_segment": null, "seq": 1,
                "source": source,
            });
            fs::write(
                root.join(format!("streams/{stream}.json")),
                record.to_string(),
            )
            .unwrap();
            for (segment, status) in [("100000_0", "pending"), ("100100_0", "kept")] {
                let dir = root.join("chronicle").join(day).join(stream).join(segment);
                fs::create_dir_all(&dir).unwrap();
                fs::write(dir.join("original.jpg"), b"jpg").unwrap();
                fs::write(dir.join("image_transcript.md"), "> Beach snapshot.\n").unwrap();
                fs::write(
                    dir.join(solstone_core_format::content::LIBRARY_PHOTO_RESULT),
                    json!({"status": status}).to_string(),
                )
                .unwrap();
                let withheld = source == "photos" && status == "pending";
                let seen = read_segment_artifacts(root, day, stream, segment, "personal");
                assert_eq!(seen.image_caption.is_empty(), withheld, "{stream} {status}");
                assert_eq!(seen.has_media, !withheld, "{stream} {status}");
                for story in [json!(null), json!({"body": "Morning walk."})] {
                    let row = json!({"stream": stream, "segments": [segment], "story": story});
                    let row = row.as_object().unwrap();
                    let (text, _, has_media) =
                        extract_row_fallback_summary(root, row, day, "personal", 200);
                    assert_eq!(has_media, !withheld, "{stream} {status} {story}");
                    assert!(!withheld || !text.contains("Beach"), "{text}");
                }
            }
        }
    }

    #[test]
    fn owner_identity_load_leaves_empty_or_invalid_profiles_empty_and_falls_back_to_principal() {
        for cfg in [
            json!({"identity": {"name": "", "preferred": ""}}),
            json!({"identity": {"name": "Owner", "preferred": "User"}}),
            json!({"identity": {"name": "~/secret", "preferred": "Ada\nBad"}}),
        ] {
            let tmp = tempfile::tempdir().unwrap();
            fs::create_dir_all(tmp.path().join("config")).unwrap();
            fs::write(tmp.path().join("config/journal.json"), cfg.to_string()).unwrap();
            let owner = OwnerIdentity::load(tmp.path());
            assert_eq!(owner.full_name, "", "{cfg}");
            assert_eq!(owner.preferred, "", "{cfg}");
            assert!(!owner.aliases.iter().any(|a| a == "owner"), "{cfg}");
        }

        // Stored placeholder config falls through to a valid principal Person.
        let tmp = tempfile::tempdir().unwrap();
        fs::create_dir_all(tmp.path().join("config")).unwrap();
        fs::write(
            tmp.path().join("config/journal.json"),
            json!({"identity": {"name": "Owner", "preferred": "User"}}).to_string(),
        )
        .unwrap();
        solstone_core_entity::save_entity_identity(
            tmp.path(),
            "ada",
            &json!({"id": "ada", "name": "Ada Lovelace", "type": "Person", "is_principal": true}),
            None,
        )
        .unwrap();
        let owner = OwnerIdentity::load(tmp.path());
        assert_eq!(owner.full_name, "Ada Lovelace");
        assert_eq!(owner.preferred, "Ada");
    }
}

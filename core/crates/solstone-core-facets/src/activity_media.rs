// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Pure types, live read-time hydration, and merge helpers for automatic
//! cross-stream activity media attachments.
//!
//! No bytes, captions, or OCR are copied onto activity rows; every read
//! resolves against the live source still via `solstone_core_segment::visual_still`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use solstone_core_format::markdown::plain_text_from_literal;
use solstone_core_format::screenshots::{SCREENSHOTS_SOURCE, is_screenshots_stream_name};
use solstone_core_segment::visual_still::{
    VisualStillKey, VisualStillKind, VisualStillObservation, VisualStillRef, VisualStillResolution,
    read_segment_visual_still, resolve_visual_still,
};

use crate::store::{
    ActivityRecord, BODY_RECORD_SOURCE, is_body_record, list_admissible_activity_facets,
    read_activity_records_readable,
};

/// JSON key storing live source-bound media links on an `ActivityRecord`.
pub const ACTIVITY_MEDIA_FIELD: &str = "media";
/// JSON key storing durable per-image owner overrides on an `ActivityRecord`.
pub const ACTIVITY_MEDIA_CORRECTIONS_FIELD: &str = "media_corrections";
/// Maximum automatic links persisted on a single activity (owner pins are unbounded).
pub const MAX_AUTO_MEDIA_LINKS_PER_ACTIVITY: usize = 6;

/// Relationship between a linked visual still and an activity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActivityMediaRelation {
    ArtifactShown,
    SceneOfActivity,
    Continuation,
    MaterialReviewed,
}

impl ActivityMediaRelation {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ArtifactShown => "artifact_shown",
            Self::SceneOfActivity => "scene_of_activity",
            Self::Continuation => "continuation",
            Self::MaterialReviewed => "material_reviewed",
        }
    }

    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim() {
            "artifact_shown" => Some(Self::ArtifactShown),
            "scene_of_activity" => Some(Self::SceneOfActivity),
            "continuation" => Some(Self::Continuation),
            "material_reviewed" => Some(Self::MaterialReviewed),
            _ => None,
        }
    }
}

/// How an activity media link was created.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActivityMediaOrigin {
    AutoRule,
    AutoTalent,
    Owner,
}

impl ActivityMediaOrigin {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::AutoRule => "auto_rule",
            Self::AutoTalent => "auto_talent",
            Self::Owner => "owner",
        }
    }

    #[must_use]
    pub const fn is_owner(self) -> bool {
        matches!(self, Self::Owner)
    }
}

/// Persisted source-bound media link on an `ActivityRecord` (zero copied media/prose).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActivityMediaLink {
    pub r#ref: VisualStillRef,
    pub relation: ActivityMediaRelation,
    pub origin: ActivityMediaOrigin,
    /// Evidence anchor kinds cited when linking (e.g. `still.ocr`, `activity.story`).
    #[serde(default)]
    pub evidence: Vec<String>,
    pub rank: u32,
    pub policy_version: String,
    pub packet_fingerprint: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub partial_input: bool,
    pub linked_at: String,
}

/// Target coordinate recorded on owner move overrides.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct ActivityMediaTarget {
    pub facet: String,
    pub day: String,
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

/// Owner override action for one specific still on one activity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActivityMediaCorrectionAction {
    Removed,
    Pinned,
}

/// Durable per-image owner override kept separate from `edits[]` and whole-field holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActivityMediaCorrection {
    pub key: VisualStillKey,
    pub action: ActivityMediaCorrectionAction,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<VisualStillKind>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_sha256: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub moved_to: Option<ActivityMediaTarget>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub moved_from: Option<ActivityMediaTarget>,
    pub timestamp: String,
}

/// Live hydrated link item returned to the owner's activity detail drawer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HydratedActivityMedia {
    pub key: VisualStillKey,
    pub day: String,
    pub stream: String,
    pub segment: String,
    pub kind: VisualStillKind,
    pub artifact_selector: String,
    pub relation: ActivityMediaRelation,
    pub origin: ActivityMediaOrigin,
    pub rank: u32,
    pub serve_url: String,
    pub transcript_href: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub captured_at_utc: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub captured_at_iso: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offset_seconds: Option<i32>,
    pub clock_trusted: bool,
    /// Short plain text description/caption decoded via `plain_text_from_literal` (never raw OCR).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub partial_input: bool,
}

/// Live hydrated item shown inside the collapsed `removed` restore disclosure.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HydratedRemovedMedia {
    pub key: VisualStillKey,
    pub day: String,
    pub stream: String,
    pub segment: String,
    pub kind: VisualStillKind,
    pub artifact_selector: String,
    pub serve_url: String,
    pub transcript_href: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub captured_at_utc: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub captured_at_iso: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offset_seconds: Option<i32>,
    pub clock_trusted: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub moved_to: Option<ActivityMediaTarget>,
    pub timestamp: String,
}

/// Per-request cache avoiding repeated SHA-256 reads when the same still appears
/// across multiple activities in one response.
#[derive(Default)]
pub struct ActivityMediaCache {
    entries: BTreeMap<CacheKey, VisualStillResolution>,
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
struct CacheKey {
    key: VisualStillKey,
    kind: VisualStillKind,
    source_sha256: Option<String>,
}

impl ActivityMediaCache {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn resolve(
        &mut self,
        journal_root: &Path,
        reference: &VisualStillRef,
    ) -> &VisualStillResolution {
        let cache_key = CacheKey {
            key: reference.key(),
            kind: reference.kind,
            source_sha256: reference.source_sha256.clone(),
        };
        self.entries
            .entry(cache_key)
            .or_insert_with(|| resolve_visual_still(journal_root, reference))
    }
}

/// Remove raw `media` and `media_corrections` keys from a JSON object (used by wire
/// serializers so raw/trashed/private coordinates never escape unhydrated).
pub fn strip_raw_activity_media(record: &mut Map<String, Value>) {
    record.remove(ACTIVITY_MEDIA_FIELD);
    record.remove(ACTIVITY_MEDIA_CORRECTIONS_FIELD);
}

/// Parse persisted `media` links on an `ActivityRecord`, skipping malformed entries.
#[must_use]
pub fn read_activity_media_links(record: &ActivityRecord) -> Vec<ActivityMediaLink> {
    record
        .get(ACTIVITY_MEDIA_FIELD)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|value| serde_json::from_value::<ActivityMediaLink>(value.clone()).ok())
        .collect()
}

/// Parse persisted `media_corrections` on an `ActivityRecord`, skipping malformed entries.
#[must_use]
pub fn read_activity_media_corrections(record: &ActivityRecord) -> Vec<ActivityMediaCorrection> {
    record
        .get(ACTIVITY_MEDIA_CORRECTIONS_FIELD)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|value| serde_json::from_value::<ActivityMediaCorrection>(value.clone()).ok())
        .collect()
}

/// Encode `links` and `corrections` back onto an `ActivityRecord`, omitting empty arrays.
pub fn write_activity_media_fields(
    record: &mut ActivityRecord,
    links: &[ActivityMediaLink],
    corrections: &[ActivityMediaCorrection],
) {
    if links.is_empty() {
        record.remove(ACTIVITY_MEDIA_FIELD);
    } else if let Ok(val) = serde_json::to_value(links) {
        record.insert(ACTIVITY_MEDIA_FIELD.to_owned(), val);
    }
    if corrections.is_empty() {
        record.remove(ACTIVITY_MEDIA_CORRECTIONS_FIELD);
    } else if let Ok(val) = serde_json::to_value(corrections) {
        record.insert(ACTIVITY_MEDIA_CORRECTIONS_FIELD.to_owned(), val);
    }
}

/// Sort links with owner-pinned first, then ascending `rank`, then deterministic key.
pub fn sort_activity_media_links(links: &mut [ActivityMediaLink]) {
    links.sort_by(|a, b| {
        b.origin
            .is_owner()
            .cmp(&a.origin.is_owner())
            .then_with(|| a.rank.cmp(&b.rank))
            .then_with(|| a.r#ref.key().cmp(&b.r#ref.key()))
    });
}

/// Whether `record` is a live non-media activity eligible for automatic visual still links.
#[must_use]
pub fn is_eligible_non_media_activity(journal_root: &Path, record: &ActivityRecord) -> bool {
    if record
        .get("hidden")
        .and_then(Value::as_bool)
        .unwrap_or(false)
    {
        return false;
    }
    if is_body_record(record) {
        return false;
    }
    if matches!(
        record.get("source").and_then(Value::as_str),
        Some("anticipated" | BODY_RECORD_SOURCE)
    ) {
        return false;
    }
    if solstone_core_format::content::is_strava_reading(record) {
        return false;
    }
    let stream = record
        .get("stream")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let is_still_stream = matches!(stream, "photos" | "import.image" | SCREENSHOTS_SOURCE)
        || is_screenshots_stream_name(stream)
        || (!stream.is_empty()
            && solstone_core_segment::is_screenshots_stream(journal_root, stream));
    if is_still_stream {
        let seg_count = record
            .get("segments")
            .and_then(Value::as_array)
            .map_or(0, Vec::len);
        if seg_count <= 1 {
            return false;
        }
    }
    true
}

/// Fast existence check for whether `day` has at least one eligible live non-media activity.
#[must_use]
pub fn day_has_non_media_activity(journal_root: &Path, day: &str) -> bool {
    let Ok(facets) = list_admissible_activity_facets(journal_root) else {
        return false;
    };
    for facet in facets {
        let Ok(rows) = read_activity_records_readable(journal_root, &facet, day) else {
            continue;
        };
        if rows
            .iter()
            .any(|row| is_eligible_non_media_activity(journal_root, row))
        {
            return true;
        }
    }
    false
}

fn plain_summary(obs: &VisualStillObservation, max_chars: usize) -> Option<String> {
    let raw = obs
        .owner_caption
        .as_deref()
        .or(obs.model_description.as_deref())?;
    let decoded = plain_text_from_literal(raw);
    let collapsed = decoded.split_whitespace().collect::<Vec<_>>().join(" ");
    if collapsed.is_empty() {
        return None;
    }
    let count = collapsed.chars().count();
    if count <= max_chars {
        Some(collapsed)
    } else {
        let truncated: String = collapsed
            .chars()
            .take(max_chars.saturating_sub(1))
            .collect();
        Some(format!("{}…", truncated.trim_end()))
    }
}

fn encode_uri_component(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for byte in raw.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

fn build_serve_url(r: &VisualStillKey) -> String {
    format!(
        "/app/transcripts/api/serve_file/{}/{}/{}/{}",
        encode_uri_component(&r.day),
        encode_uri_component(&r.stream),
        encode_uri_component(&r.segment),
        encode_uri_component(&r.artifact_selector),
    )
}

fn build_transcript_href(r: &VisualStillKey) -> String {
    format!(
        "/app/memories/{}?stream={}#{}",
        encode_uri_component(&r.day),
        encode_uri_component(&r.stream),
        encode_uri_component(&r.segment),
    )
}

fn infer_kind(key: &VisualStillKey, stored: Option<VisualStillKind>) -> VisualStillKind {
    if let Some(kind) = stored {
        return kind;
    }
    if key.artifact_selector.starts_with("original.screenshot.")
        || key.artifact_selector.starts_with("screenshot_screen.")
        || key.stream == SCREENSHOTS_SOURCE
        || is_screenshots_stream_name(&key.stream)
    {
        VisualStillKind::Screenshot
    } else {
        VisualStillKind::Photo
    }
}

fn hydrated(
    obs: &VisualStillObservation,
    relation: ActivityMediaRelation,
    origin: ActivityMediaOrigin,
) -> HydratedActivityMedia {
    let key = obs.r#ref.key();
    let clock = &obs.clock;
    HydratedActivityMedia {
        serve_url: build_serve_url(&key),
        transcript_href: build_transcript_href(&key),
        day: key.day.clone(),
        stream: key.stream.clone(),
        segment: key.segment.clone(),
        kind: obs.r#ref.kind,
        artifact_selector: key.artifact_selector.clone(),
        relation,
        origin,
        rank: 0,
        captured_at_utc: clock.captured_at_utc.filter(|_| clock.trusted),
        captured_at_iso: clock.captured_at_iso.clone().filter(|_| clock.trusted),
        offset_seconds: clock.offset_seconds,
        clock_trusted: clock.trusted,
        alt: plain_summary(obs, 140),
        caption: plain_summary(obs, 360),
        partial_input: false,
        key,
    }
}

/// The picture an activity was made from, when it was made from one picture and
/// nothing else. It is read from the moment, not linked, so the owner can't move
/// it or take it off. `None` when there is no picture there to show.
#[must_use]
pub fn activity_own_picture(
    journal_root: &Path,
    day: &str,
    record: &ActivityRecord,
) -> Option<HydratedActivityMedia> {
    let stream = record.get("stream")?.as_str()?;
    let [segment] = record.get("segments")?.as_array()?.as_slice() else {
        return None;
    };
    let obs = read_segment_visual_still(journal_root, day, stream, segment.as_str()?).ok()??;
    Some(hydrated(
        &obs,
        ActivityMediaRelation::ArtifactShown,
        ActivityMediaOrigin::AutoRule,
    ))
}

/// Live-hydrate an activity's `media` and collapsed `removed_media` using a per-request cache.
#[must_use]
pub fn hydrate_activity_media_cached(
    journal_root: &Path,
    record: &ActivityRecord,
    cache: &mut ActivityMediaCache,
) -> (Vec<HydratedActivityMedia>, Vec<HydratedRemovedMedia>) {
    let mut links = read_activity_media_links(record);
    sort_activity_media_links(&mut links);
    let corrections = read_activity_media_corrections(record);

    let removed_keys: BTreeSet<VisualStillKey> = corrections
        .iter()
        .filter(|c| c.action == ActivityMediaCorrectionAction::Removed)
        .map(|c| c.key.clone())
        .collect();

    let mut live = Vec::new();
    let mut seen_keys = BTreeSet::new();
    let mut seen_shas = BTreeSet::new();
    for link in links {
        let key = link.r#ref.key();
        if removed_keys.contains(&key) || !seen_keys.insert(key.clone()) {
            continue;
        }
        let VisualStillResolution::Live(obs) = cache.resolve(journal_root, &link.r#ref).clone()
        else {
            continue;
        };
        if let Some(sha) = obs.r#ref.source_sha256.as_ref()
            && !seen_shas.insert(sha.clone())
        {
            continue;
        }
        live.push(HydratedActivityMedia {
            rank: link.rank,
            partial_input: link.partial_input,
            ..hydrated(&obs, link.relation, link.origin)
        });
    }

    let mut removed = Vec::new();
    let mut seen_removed = BTreeSet::new();
    for corr in corrections {
        if corr.action != ActivityMediaCorrectionAction::Removed
            || !seen_removed.insert(corr.key.clone())
        {
            continue;
        }
        let kind = infer_kind(&corr.key, corr.kind);
        let probe_ref = VisualStillRef {
            day: corr.key.day.clone(),
            stream: corr.key.stream.clone(),
            segment: corr.key.segment.clone(),
            kind,
            artifact_selector: corr.key.artifact_selector.clone(),
            source_sha256: corr.source_sha256.clone(),
            observation_revision: 0,
        };
        let VisualStillResolution::Live(obs) = cache.resolve(journal_root, &probe_ref).clone()
        else {
            continue;
        };
        removed.push(HydratedRemovedMedia {
            serve_url: build_serve_url(&corr.key),
            transcript_href: build_transcript_href(&corr.key),
            day: obs.r#ref.day.clone(),
            stream: obs.r#ref.stream.clone(),
            segment: obs.r#ref.segment.clone(),
            kind: obs.r#ref.kind,
            artifact_selector: obs.r#ref.artifact_selector.clone(),
            captured_at_utc: obs
                .clock
                .trusted
                .then_some(obs.clock.captured_at_utc)
                .flatten(),
            captured_at_iso: obs
                .clock
                .trusted
                .then_some(obs.clock.captured_at_iso.clone())
                .flatten(),
            offset_seconds: obs.clock.offset_seconds,
            clock_trusted: obs.clock.trusted,
            moved_to: corr.moved_to,
            timestamp: corr.timestamp,
            key: corr.key,
        });
    }
    removed.sort_by(|a, b| {
        b.timestamp
            .cmp(&a.timestamp)
            .then_with(|| a.key.cmp(&b.key))
    });

    (live, removed)
}

/// Carry forward `media_corrections` and owner-pinned `media` links across activity
/// growth and strict-subset fold merges, never mutating `edits[]`.
///
/// Tie-breaking when two rows hold conflicting corrections for the same `VisualStillKey`:
/// latest `timestamp` wins; on identical timestamps `Removed` takes precedence over `Pinned`.
pub fn carry_forward_activity_media(target: &mut ActivityRecord, absorbed: &[&ActivityRecord]) {
    let mut best_corrections = BTreeMap::<VisualStillKey, ActivityMediaCorrection>::new();
    let mut consider_corr = |corr: ActivityMediaCorrection| {
        let replace = match best_corrections.get(&corr.key) {
            None => true,
            Some(prev) => match corr.timestamp.cmp(&prev.timestamp) {
                std::cmp::Ordering::Greater => true,
                std::cmp::Ordering::Less => false,
                std::cmp::Ordering::Equal => {
                    corr.action == ActivityMediaCorrectionAction::Removed
                        && prev.action != ActivityMediaCorrectionAction::Removed
                }
            },
        };
        if replace {
            best_corrections.insert(corr.key.clone(), corr);
        }
    };

    for corr in read_activity_media_corrections(target) {
        consider_corr(corr);
    }
    for row in absorbed {
        for corr in read_activity_media_corrections(row) {
            consider_corr(corr);
        }
    }

    let mut links_by_key = BTreeMap::<VisualStillKey, ActivityMediaLink>::new();
    for link in read_activity_media_links(target) {
        links_by_key.insert(link.r#ref.key(), link);
    }
    for row in absorbed {
        for link in read_activity_media_links(row) {
            let key = link.r#ref.key();
            if link.origin.is_owner() {
                links_by_key
                    .entry(key)
                    .and_modify(|existing| {
                        if !existing.origin.is_owner() || link.linked_at > existing.linked_at {
                            *existing = link.clone();
                        }
                    })
                    .or_insert(link);
            } else {
                links_by_key.entry(key).or_insert(link);
            }
        }
    }

    links_by_key.retain(|key, _| {
        !matches!(
            best_corrections.get(key).map(|c| c.action),
            Some(ActivityMediaCorrectionAction::Removed)
        )
    });

    let mut links: Vec<ActivityMediaLink> = links_by_key.into_values().collect();
    sort_activity_media_links(&mut links);
    let mut auto_count = 0usize;
    links.retain(|link| {
        if link.origin.is_owner() {
            true
        } else {
            auto_count += 1;
            auto_count <= MAX_AUTO_MEDIA_LINKS_PER_ACTIVITY
        }
    });

    let corrections: Vec<ActivityMediaCorrection> = best_corrections.into_values().collect();
    write_activity_media_fields(target, &links, &corrections);
}

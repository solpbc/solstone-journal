// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Source-neutral deterministic photo selection engine (Rules v2).
//!
//! Input adapters (such as [`crate::apple_adapter`] and [`crate::folder_adapter`])
//! translate source-specific metadata into [`SelectionCandidate`] records before
//! calling [`select_candidates`]. This module carries zero platform album
//! constants or provider-specific strings.
//!
//! All state that must outlive the SQLite query cache (decisions, left-out
//! list, moments, learned routine places, owner corrections) is produced as
//! plain JSON structures with canonical SHA-256 digests so deleting and
//! rebuilding the query cache produces identical decisions.

use std::collections::{BTreeMap, BTreeSet};

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use solstone_core_format::photo_collection::{
    CandidateAuthorship, CaptureTimePrecision, CaptureTimeQualification, CloudAvailability,
};

use crate::geo::{
    GeoLookup, GeoResolver, LocalTimeParts, LocatedCapture, classify_location,
    learn_routine_places, resolve_local_wall_time, timestamp_to_f64, to_local_time_from_timestamp,
    to_local_time_with_offset,
};
use crate::types::{
    AssetLocation, CollapsePickStrategy, DecisionKind, LeftOutBreakdown, LeftOutRecord,
    MomentRecord, OwnerCorrections, RoutinePlacesModel, SelectionConfig, SelectionSummary,
};

/// How the shared selector handles candidates with no valid capture date.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UndatedPolicy {
    /// Legacy single-library compatibility mode: undated eligible assets group
    /// at epoch `0.0` (`m-undated-00001`).
    LegacyEpochGroup,
    /// Watched-folder truthful mode: undated photos are left out for review
    /// (`missing_capture_date`) preserving `owner_marked` / `owner_marks`, never
    /// collapsed at epoch `0.0`, unless admitted via explicit `keep_assets` /
    /// `always_albums` override (which keeps them individually ungrouped).
    LeaveOutForReview,
}

/// Normalized capture-time input supplied by an input adapter.
#[derive(Clone, Debug, PartialEq)]
pub enum CandidateCaptureTime {
    /// Verified instant with optional camera-recorded numeric UTC offset.
    ExactInstant {
        raw: String,
        timestamp: Timestamp,
        recorded_offset_seconds: Option<i32>,
        precision: CaptureTimePrecision,
    },
    /// Bare civil wall-clock timestamp without a recorded offset.
    LocalWallTime {
        datetime: jiff::civil::DateTime,
        precision: CaptureTimePrecision,
    },
    /// Missing or invalid capture timestamp.
    Missing {
        legacy_raw: Option<String>,
        legacy_ts: f64,
    },
}

/// Source-neutral photo candidate consumed by [`select_candidates`].
#[derive(Clone, Debug, PartialEq)]
pub struct SelectionCandidate {
    pub id: String,
    pub cloud_id: Option<String>,
    pub media_type: String,
    pub capture_time: CandidateCaptureTime,
    pub location: Option<AssetLocation>,
    pub authorship: CandidateAuthorship,
    /// Whether this candidate anchors own bursts, routine-place seeding, and
    /// ±2 h temporal corroboration windows independently of `authorship` (used
    /// when a photo carries both an owner-capture tag and a saved tag).
    pub anchors_own_context: bool,
    pub hidden: bool,
    pub screenshot: bool,
    /// Explicit negative rating rejection (e.g. XMP `-1`).
    pub rejected_rating: bool,
    /// Deterministic owner-mark names before applying `"owner_rule"`.
    pub base_owner_marks: Vec<String>,
    /// Album/group identifiers checked against `always_albums` / `never_albums`.
    pub correction_album_ids: Vec<String>,
    pub burst_identifier: Option<String>,
    pub represents_burst: bool,
    pub burst_selection: Option<u64>,
    /// Pixel availability passed through unchanged; metadata selection never
    /// requires downloading or opening cloud-only placeholders.
    pub availability: CloudAvailability,
    /// Optional adapter-supplied human detail for Rule 1 authorship exclusions.
    pub exclusion_detail: Option<String>,
}

/// Source-neutral deterministic decision assigned to one [`SelectionCandidate`].
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct PhotoDecision {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cloud_id: Option<String>,
    pub media_type: String,
    pub authorship: CandidateAuthorship,
    pub time_qualification: CaptureTimeQualification,
    pub availability: CloudAvailability,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub captured_at: Option<String>,
    pub captured_ts: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub local_date: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub local_iso: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub local_hm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tz_source: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub utc_offset_seconds: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coarse_place: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place_cluster_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub away_from_routine: Option<bool>,
    pub admitted_via_owner_mark: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub admitted_via_mark_source: Option<String>,
    pub screenshot: bool,
    pub owner_marked: bool,
    pub owner_marks: Vec<String>,
    pub decision: DecisionKind,
    pub reason: String,
    pub detail: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub moment_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub collapsed_into: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub near_moment_id: Option<String>,
}

/// Complete deterministic output emitted by [`select_candidates`].
#[derive(Clone, Debug)]
pub struct PhotoSelectionOutput {
    pub summary: SelectionSummary,
    pub decisions: Vec<PhotoDecision>,
    pub left_out: Vec<LeftOutRecord>,
    pub moments: Vec<MomentRecord>,
    pub routine_places: RoutinePlacesModel,
}

/// Compute canonical lowercase SHA-256 hex digest of a serialized value.
#[must_use]
pub(crate) fn canonical_sha256<T: serde::Serialize>(value: &T) -> String {
    let raw = serde_json::to_vec(value).unwrap_or_default();
    format!("{:x}", Sha256::digest(raw))
}

/// Whether `marks` contains at least one strong owner mark beyond `edited`
/// alone (`favorite`, `user_album`, `rating`, `caption`, `keywords`, `owner_rule`).
fn has_strong_owner_mark(marks: &[String]) -> bool {
    marks.iter().any(|m| m != "edited")
}

fn mark_priority_score(cand: &SelectionCandidate, marks: &[String]) -> i32 {
    let mut score = 0;
    if cand.represents_burst || cand.burst_selection.unwrap_or(0) != 0 {
        score += 90;
    }
    for m in marks {
        score += match m.as_str() {
            "favorite" => 100,
            "owner_rule" => 80,
            "edited" => 60,
            "rating" => 50,
            "caption" => 40,
            "keywords" => 30,
            "user_album" => 20,
            _ => 0,
        };
    }
    score
}

/// Deterministic evenly-spaced indices from `0..n` preserving endpoints when `k >= 2`.
fn select_indices_temporal_spread(n: usize, k: usize) -> Vec<usize> {
    if k == 0 || n == 0 {
        return Vec::new();
    }
    if n <= k {
        return (0..n).collect();
    }
    if k == 1 {
        return vec![0];
    }
    let mut chosen = BTreeSet::new();
    for i in 0..k {
        let idx = ((i * (n - 1)) as f64 / ((k - 1) as f64)).round() as usize;
        chosen.insert(idx.min(n - 1));
    }
    chosen.into_iter().collect()
}

/// Map an internal left-out reason code to its owner-facing bucket name.
///
/// Preserves all six existing library buckets and adds distinct buckets for
/// watched-folder truthfulness (`uncertain`, `undated`, `rejected`).
#[must_use]
pub fn left_out_bucket(reason: &str) -> Option<&'static str> {
    match reason {
        "burst_non_pick" | "close_shot_collapsed" => Some("near_duplicates"),
        "video" | "non_photo" => Some("videos"),
        "recently_saved" | "cloud_shared_album" | "not_captured_by_me" | "others_no_face_match" => {
            Some("saved_and_shared")
        }
        "uncertain_authorship" => Some("uncertain"),
        "missing_capture_date" => Some("undated"),
        "rejected_rating" => Some("rejected"),
        "moment_capped" => Some("busy_moments"),
        "screenshot" => Some("screenshots"),
        "read_as_noise" | "noise" => Some("noise"),
        // Hidden assets and explicit owner exclusions are omitted from counts.
        "hidden" | "owner_rule_drop" | "owner_rule_never_album" => None,
        _ => Some("saved_and_shared"),
    }
}

/// Aggregate left-out counts into owner-facing buckets (excluding zero buckets).
#[must_use]
pub fn aggregate_left_out_buckets<I, S>(reasons: I) -> LeftOutBreakdown
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut map: BTreeMap<String, usize> = BTreeMap::new();
    let mut total = 0usize;
    for r in reasons {
        if let Some(bucket) = left_out_bucket(r.as_ref()) {
            *map.entry(bucket.to_owned()).or_insert(0) += 1;
            total += 1;
        }
    }
    LeftOutBreakdown {
        total,
        reasons: map,
    }
}

fn civil_epoch_seconds(dt: jiff::civil::DateTime) -> f64 {
    jiff::tz::Offset::UTC
        .to_timestamp(dt)
        .map_or(0.0, |ts| ts.as_second() as f64)
}

fn format_local_by_precision(
    parts: &LocalTimeParts,
    precision: CaptureTimePrecision,
) -> (Option<String>, Option<String>, Option<String>) {
    let date = parts.local_date.clone();
    match precision {
        CaptureTimePrecision::Second => (
            Some(parts.local_iso.clone()),
            Some(date),
            Some(parts.local_hm.clone()),
        ),
        CaptureTimePrecision::Minute => {
            // `YYYY-MM-DDTHH:MM:SS±HH:MM` -> `YYYY-MM-DDTHH:MM±HH:MM`
            let iso = if parts.local_iso.len() >= 19 {
                format!("{}{}", &parts.local_iso[..16], &parts.local_iso[19..])
            } else {
                parts.local_iso.clone()
            };
            (Some(iso), Some(date), Some(parts.local_hm.clone()))
        }
        CaptureTimePrecision::Day => (Some(date.clone()), Some(date), None),
    }
}

fn format_bare_civil(
    dt: jiff::civil::DateTime,
    precision: CaptureTimePrecision,
) -> (String, String, Option<String>) {
    let d = dt.date();
    let t = dt.time();
    let date = format!("{:04}-{:02}-{:02}", d.year(), d.month(), d.day());
    let hm = format!("{:02}:{:02}", t.hour(), t.minute());
    match precision {
        CaptureTimePrecision::Second => (
            format!("{date}T{:02}:{:02}:{:02}", t.hour(), t.minute(), t.second()),
            date,
            Some(hm),
        ),
        CaptureTimePrecision::Minute => (format!("{date}T{hm}"), date, Some(hm)),
        CaptureTimePrecision::Day => (date.clone(), date, None),
    }
}

#[derive(Clone)]
enum PreResolvedTime {
    ExactInstant {
        raw: String,
        timestamp: Timestamp,
        ts_f64: f64,
        recorded_offset_seconds: Option<i32>,
        precision: CaptureTimePrecision,
    },
    ResolvedFromLocation {
        timestamp: Timestamp,
        ts_f64: f64,
        tz: String,
        local_parts: LocalTimeParts,
        precision: CaptureTimePrecision,
    },
    LocalWithoutOffset {
        datetime: jiff::civil::DateTime,
        civil_ts: f64,
        precision: CaptureTimePrecision,
    },
    Missing {
        legacy_raw: Option<String>,
        legacy_ts: f64,
    },
}

impl PreResolvedTime {
    fn sort_key_ts(&self, undated_policy: UndatedPolicy) -> f64 {
        match self {
            Self::ExactInstant { ts_f64, .. } | Self::ResolvedFromLocation { ts_f64, .. } => {
                *ts_f64
            }
            Self::LocalWithoutOffset { civil_ts, .. } => *civil_ts,
            Self::Missing { legacy_ts, .. } => match undated_policy {
                UndatedPolicy::LegacyEpochGroup => *legacy_ts,
                UndatedPolicy::LeaveOutForReview => 0.0,
            },
        }
    }

    fn exact_timestamp(&self) -> Option<Timestamp> {
        match self {
            Self::ExactInstant { timestamp, .. } | Self::ResolvedFromLocation { timestamp, .. } => {
                Some(*timestamp)
            }
            Self::LocalWithoutOffset { .. } | Self::Missing { .. } => None,
        }
    }

    fn precision(&self) -> Option<CaptureTimePrecision> {
        match self {
            Self::ExactInstant { precision, .. }
            | Self::ResolvedFromLocation { precision, .. }
            | Self::LocalWithoutOffset { precision, .. } => Some(*precision),
            Self::Missing { .. } => None,
        }
    }

    fn is_missing(&self) -> bool {
        matches!(self, Self::Missing { .. })
    }

    fn is_local_without_offset(&self) -> bool {
        matches!(self, Self::LocalWithoutOffset { .. })
    }
}

#[derive(Clone)]
struct RowContext {
    captured_at: Option<String>,
    captured_ts: f64,
    time_qualification: CaptureTimeQualification,
    precision: Option<CaptureTimePrecision>,
    timezone: Option<String>,
    tz_source: Option<String>,
    utc_offset_seconds: Option<i32>,
    local_iso: Option<String>,
    local_date: Option<String>,
    local_hm: Option<String>,
    coarse_place: Option<String>,
    place_cluster_id: Option<String>,
    away_from_routine: Option<bool>,
}

struct CloseGroup<'a> {
    start_ts: f64,
    end_ts: f64,
    members: Vec<&'a SelectionCandidate>,
    kept: Vec<&'a SelectionCandidate>,
    primary: &'a SelectionCandidate,
    owner_marked: bool,
}

fn default_exclusion_detail(reason: &str) -> String {
    match reason {
        "recently_saved" => "Marked as saved from elsewhere".to_owned(),
        "cloud_shared_album" => "Member of a shared album, not owner-captured".to_owned(),
        "uncertain_authorship" => {
            "Unmarked photo in a mixed folder; authorship is uncertain".to_owned()
        }
        _ => "Not confirmed as owner-captured".to_owned(),
    }
}

fn marks_with_override(cand: &SelectionCandidate, is_override: bool) -> Vec<String> {
    let mut marks = cand.base_owner_marks.clone();
    if is_override && !marks.iter().any(|m| m == "owner_rule") {
        marks.push("owner_rule".to_owned());
    }
    marks
}

fn solo_keep_reason(authorship: CandidateAuthorship) -> String {
    match authorship {
        CandidateAuthorship::PersonalCollection => "collection_photo_single".to_owned(),
        _ => "own_photo_single".to_owned(),
    }
}

#[allow(clippy::too_many_arguments)]
fn run_timeline_grouping<'a>(
    timeline: &[&'a SelectionCandidate],
    is_exact_timeline: bool,
    config: &SelectionConfig,
    row_context: &BTreeMap<&'a str, RowContext>,
    marks_by_id: &BTreeMap<&'a str, Vec<String>>,
    total_close_groups: &mut usize,
    collapse_dropped: &mut BTreeMap<&'a str, (&'static str, String, String)>,
    moments_out: &mut Vec<MomentRecord>,
    moment_of_asset: &mut BTreeMap<&'a str, String>,
    kept_assets_final: &mut BTreeMap<&'a str, String>,
    moment_dropped: &mut BTreeMap<&'a str, (&'static str, String, String)>,
    own_moment_windows: &mut Vec<(f64, f64, String)>,
) {
    if timeline.is_empty() {
        return;
    }

    // Rule 3: Close-shot collapse over eligible still photos in one clock domain.
    let mut close_groups_raw: Vec<Vec<&'a SelectionCandidate>> = Vec::new();
    for &c in timeline {
        let cur_ctx = &row_context[c.id.as_str()];
        let ts = cur_ctx.captured_ts;
        if let Some(prev_group) = close_groups_raw.last_mut()
            && let (Some(first), Some(prev)) = (prev_group.first(), prev_group.last())
        {
            let first_ts = row_context[first.id.as_str()].captured_ts;
            let prev_ctx = &row_context[prev.id.as_str()];
            let prev_ts = prev_ctx.captured_ts;
            let same_burst =
                c.burst_identifier.is_some() && c.burst_identifier == prev.burst_identifier;
            // Minute-precision timestamps truncate seconds to `:00`; never collapse
            // distinct shots solely on sub-minute clock gaps.
            let sub_minute_comparable = cur_ctx.precision != Some(CaptureTimePrecision::Minute)
                && prev_ctx.precision != Some(CaptureTimePrecision::Minute);
            let within_gap = sub_minute_comparable && (ts - prev_ts) <= config.collapse_gap_seconds;
            let within_span = config
                .collapse_max_span_seconds
                .is_none_or(|span| (ts - first_ts) <= span);
            if same_burst || (within_gap && within_span) {
                prev_group.push(c);
                continue;
            }
        }
        close_groups_raw.push(vec![c]);
    }

    let mut group_records: Vec<CloseGroup<'a>> = Vec::with_capacity(close_groups_raw.len());
    for grp in close_groups_raw {
        let uncollapsible_marked: Vec<&'a SelectionCandidate> = grp
            .iter()
            .copied()
            .filter(|c| {
                marks_by_id.get(c.id.as_str()).is_some_and(|m| {
                    if config.edited_only_collapses_in_close_group {
                        has_strong_owner_mark(m)
                    } else {
                        !m.is_empty()
                    }
                })
            })
            .collect();

        let (kept_in_grp, primary, owner_marked_group): (
            Vec<&'a SelectionCandidate>,
            &'a SelectionCandidate,
            bool,
        ) = if !uncollapsible_marked.is_empty() {
            let mut sorted = uncollapsible_marked;
            sorted.sort_by(|a, b| {
                let sa = mark_priority_score(a, &marks_by_id[a.id.as_str()]);
                let sb = mark_priority_score(b, &marks_by_id[b.id.as_str()]);
                sb.cmp(&sa)
                    .then_with(|| {
                        row_context[a.id.as_str()]
                            .captured_ts
                            .total_cmp(&row_context[b.id.as_str()].captured_ts)
                    })
                    .then_with(|| a.id.cmp(&b.id))
            });
            let primary = sorted[0];
            (sorted, primary, true)
        } else {
            let burst_pick = grp
                .iter()
                .copied()
                .find(|c| c.represents_burst || c.burst_selection.unwrap_or(0) != 0);
            let edited_members: Vec<&'a SelectionCandidate> = grp
                .iter()
                .copied()
                .filter(|c| {
                    marks_by_id
                        .get(c.id.as_str())
                        .is_some_and(|m| !m.is_empty())
                })
                .collect();
            let primary = if let Some(bp) = burst_pick {
                bp
            } else if !edited_members.is_empty() {
                edited_members[edited_members.len() / 2]
            } else {
                match config.collapse_pick_strategy {
                    CollapsePickStrategy::First => grp[0],
                    CollapsePickStrategy::Middle => grp[grp.len() / 2],
                    CollapsePickStrategy::Last => grp[grp.len() - 1],
                }
            };
            let any_marked = !edited_members.is_empty();
            (vec![primary], primary, any_marked)
        };

        let kept_set: BTreeSet<&str> = kept_in_grp.iter().map(|c| c.id.as_str()).collect();
        let is_burst_grp = grp.len() > 1
            && grp[0].burst_identifier.is_some()
            && grp
                .iter()
                .all(|c| c.burst_identifier == grp[0].burst_identifier);
        let primary_ts = row_context[primary.id.as_str()].captured_ts;

        for c in &grp {
            if !kept_set.contains(c.id.as_str()) {
                let reason = if is_burst_grp {
                    "burst_non_pick"
                } else {
                    "close_shot_collapsed"
                };
                let gap = ((row_context[c.id.as_str()].captured_ts - primary_ts).abs() * 10.0)
                    .round()
                    / 10.0;
                let detail = if is_burst_grp {
                    "Non-selected burst frame".to_owned()
                } else {
                    format!(
                        "Collapsed into close shot ({gap:.1}s from kept shot; group of {})",
                        grp.len()
                    )
                };
                collapse_dropped.insert(c.id.as_str(), (reason, detail, primary.id.clone()));
            }
        }

        let start_ts = row_context[grp[0].id.as_str()].captured_ts;
        let end_ts = row_context[grp[grp.len() - 1].id.as_str()].captured_ts;
        group_records.push(CloseGroup {
            start_ts,
            end_ts,
            members: grp,
            kept: kept_in_grp,
            primary,
            owner_marked: owner_marked_group,
        });
    }

    *total_close_groups += group_records.len();

    // Rule 4: Group close-groups into 5-minute moments within this clock domain.
    let mut raw_moments: Vec<Vec<usize>> = Vec::new();
    for (idx, gr) in group_records.iter().enumerate() {
        if let Some(last_m) = raw_moments.last_mut()
            && let Some(&last_idx) = last_m.last()
            && (gr.start_ts - group_records[last_idx].end_ts) <= config.moment_gap_seconds
        {
            last_m.push(idx);
            continue;
        }
        raw_moments.push(vec![idx]);
    }

    for m_group_indices in &raw_moments {
        let m_seq = moments_out.len() + 1;
        let first_primary = group_records[m_group_indices[0]].primary;
        let first_ctx = &row_context[first_primary.id.as_str()];
        let day_tag = first_ctx
            .local_date
            .as_deref()
            .unwrap_or("undated")
            .replace('-', "");
        let moment_id = format!("m-{day_tag}-{m_seq:05}");

        let mut all_members: Vec<&'a SelectionCandidate> = Vec::new();
        let mut has_own_photo = false;
        for &gi in m_group_indices {
            for c in &group_records[gi].members {
                moment_of_asset.insert(c.id.as_str(), moment_id.clone());
                if c.anchors_own_context {
                    has_own_photo = true;
                }
                all_members.push(c);
            }
        }

        let moment_away = all_members
            .iter()
            .filter_map(|c| row_context[c.id.as_str()].away_from_routine)
            .any(|v| v);
        let mut place_counts: BTreeMap<&str, usize> = BTreeMap::new();
        for c in &all_members {
            if let Some(p) = row_context[c.id.as_str()].coarse_place.as_deref() {
                *place_counts.entry(p).or_insert(0) += 1;
            }
        }
        let moment_place = place_counts
            .into_iter()
            .max_by(|(pa, ca), (pb, cb)| ca.cmp(cb).then_with(|| pb.cmp(pa)))
            .map(|(p, _)| p.to_owned());

        let cap = if moment_away {
            config.moment_cap_away
        } else {
            config.moment_cap_routine
        };
        let marked_local_indices: BTreeSet<usize> = m_group_indices
            .iter()
            .enumerate()
            .filter(|&(_, &gi)| group_records[gi].owner_marked)
            .map(|(local_i, _)| local_i)
            .collect();

        let surviving_local: Vec<usize> = match cap {
            None => (0..m_group_indices.len()).collect(),
            Some(c) if m_group_indices.len() <= c => (0..m_group_indices.len()).collect(),
            Some(c) => {
                let mut s = marked_local_indices.clone();
                for idx in select_indices_temporal_spread(m_group_indices.len(), c) {
                    if s.len() >= c {
                        break;
                    }
                    s.insert(idx);
                }
                s.into_iter().collect()
            }
        };
        let surviving_set: BTreeSet<usize> = surviving_local.iter().copied().collect();

        let mut kept_ids_in_moment: Vec<String> = Vec::new();
        for &local_i in &surviving_local {
            let gr = &group_records[m_group_indices[local_i]];
            for c in &gr.kept {
                kept_ids_in_moment.push(c.id.clone());
                let keep_reason = if let Some(marks) = marks_by_id.get(c.id.as_str())
                    && !marks.is_empty()
                {
                    format!("owner_marked:{}", marks.join(","))
                } else if m_group_indices.len() == 1 && gr.members.len() == 1 {
                    solo_keep_reason(c.authorship)
                } else if gr.members.len() > 1 {
                    "close_group_pick".to_owned()
                } else {
                    "moment_pick".to_owned()
                };
                kept_assets_final.insert(c.id.as_str(), keep_reason);
            }
        }

        let kept_ts_pairs: Vec<(f64, &str)> = kept_ids_in_moment
            .iter()
            .map(|kid| (row_context[kid.as_str()].captured_ts, kid.as_str()))
            .collect();
        let mut dropped_ids_in_moment: Vec<String> = Vec::new();
        for (local_i, &gi) in m_group_indices.iter().enumerate() {
            let gr = &group_records[gi];
            if !surviving_set.contains(&local_i) {
                for c in &gr.kept {
                    let rts = row_context[c.id.as_str()].captured_ts;
                    let nearest = kept_ts_pairs
                        .iter()
                        .min_by(|a, b| {
                            (a.0 - rts)
                                .abs()
                                .total_cmp(&(b.0 - rts).abs())
                                .then_with(|| a.1.cmp(b.1))
                        })
                        .map(|p| p.1.to_owned())
                        .unwrap_or_default();
                    let cap_val = cap.unwrap_or(0);
                    moment_dropped.insert(
                        c.id.as_str(),
                        (
                            "moment_capped",
                            format!(
                                "Exceeded moment cap ({cap_val}) in {}-group moment ({})",
                                m_group_indices.len(),
                                if moment_away { "away" } else { "routine" }
                            ),
                            nearest,
                        ),
                    );
                    dropped_ids_in_moment.push(c.id.clone());
                }
            }
            for c in &gr.members {
                if collapse_dropped.contains_key(c.id.as_str()) {
                    dropped_ids_in_moment.push(c.id.clone());
                }
            }
        }

        let start_ts = group_records[m_group_indices[0]].start_ts;
        let last_gr = &group_records[m_group_indices[m_group_indices.len() - 1]];
        let end_ts = last_gr.end_ts;
        if is_exact_timeline && has_own_photo {
            own_moment_windows.push((start_ts, end_ts, moment_id.clone()));
        }

        moments_out.push(MomentRecord {
            moment_id,
            local_date: first_ctx.local_date.clone(),
            timezone: first_ctx.timezone.clone(),
            start_local_iso: first_ctx.local_iso.clone(),
            end_local_iso: row_context[last_gr.primary.id.as_str()].local_iso.clone(),
            start_ts,
            end_ts,
            duration_seconds: ((end_ts - start_ts) * 10.0).round() / 10.0,
            coarse_place: moment_place,
            away_from_routine: moment_away,
            has_owner_mark: !marked_local_indices.is_empty(),
            raw_count: all_members.len(),
            close_group_count: m_group_indices.len(),
            cap_applied: cap,
            kept_ids: kept_ids_in_moment,
            dropped_ids: dropped_ids_in_moment,
        });
    }
}

/// Run deterministic Rules v2 photo selection over source-neutral candidates.
/// `owner_zone` names the zone of a photo that neither its place, the photos
/// near it nor the owner's learned home gives one.
#[must_use]
pub fn select_candidates(
    candidates: &[SelectionCandidate],
    config: &SelectionConfig,
    corrections: &OwnerCorrections,
    undated_policy: UndatedPolicy,
    owner_zone: &str,
    resolver: &GeoResolver,
) -> PhotoSelectionOutput {
    // Pre-pass: resolve GPS lookups and convert GPS-located local wall-clock
    // times into exact instants BEFORE sorting and routine-place learning.
    let mut loc_geo_cache: BTreeMap<(i64, i64), GeoLookup> = BTreeMap::new();
    let mut geo_by_id: BTreeMap<&str, GeoLookup> = BTreeMap::new();
    let mut time_by_id: BTreeMap<&str, PreResolvedTime> = BTreeMap::new();

    for c in candidates {
        let aid = c.id.as_str();
        let geo = c.location.as_ref().map(|loc| {
            let ckey = (
                (loc.latitude * 10_000.0).round() as i64,
                (loc.longitude * 10_000.0).round() as i64,
            );
            let looked = loc_geo_cache
                .entry(ckey)
                .or_insert_with(|| resolver.lookup(loc.latitude, loc.longitude))
                .clone();
            geo_by_id.insert(aid, looked.clone());
            looked
        });

        let resolved = match &c.capture_time {
            CandidateCaptureTime::ExactInstant {
                raw,
                timestamp,
                recorded_offset_seconds,
                precision,
            } => PreResolvedTime::ExactInstant {
                raw: raw.clone(),
                timestamp: *timestamp,
                ts_f64: timestamp_to_f64(*timestamp),
                recorded_offset_seconds: *recorded_offset_seconds,
                precision: *precision,
            },
            CandidateCaptureTime::LocalWallTime {
                datetime,
                precision,
            } => {
                if let Some(g) = geo.as_ref()
                    && !g.timezone.is_empty()
                    && let Some((timestamp, local_parts)) =
                        resolve_local_wall_time(*datetime, &g.timezone)
                {
                    PreResolvedTime::ResolvedFromLocation {
                        timestamp,
                        ts_f64: timestamp_to_f64(timestamp),
                        tz: g.timezone.clone(),
                        local_parts,
                        precision: *precision,
                    }
                } else {
                    PreResolvedTime::LocalWithoutOffset {
                        datetime: *datetime,
                        civil_ts: civil_epoch_seconds(*datetime),
                        precision: *precision,
                    }
                }
            }
            CandidateCaptureTime::Missing {
                legacy_raw,
                legacy_ts,
            } => PreResolvedTime::Missing {
                legacy_raw: legacy_raw.clone(),
                legacy_ts: *legacy_ts,
            },
        };
        time_by_id.insert(aid, resolved);
    }

    // Canonical deterministic ordering by (resolved_ts, id).
    let mut ordered: Vec<&SelectionCandidate> = candidates.iter().collect();
    ordered.sort_by(|a, b| {
        time_by_id[a.id.as_str()]
            .sort_key_ts(undated_policy)
            .total_cmp(&time_by_id[b.id.as_str()].sort_key_ts(undated_policy))
            .then_with(|| a.id.cmp(&b.id))
    });

    let always_albums: BTreeSet<&str> = corrections
        .always_albums
        .iter()
        .map(String::as_str)
        .collect();
    let never_albums: BTreeSet<&str> = corrections
        .never_albums
        .iter()
        .map(String::as_str)
        .collect();
    let keep_assets: BTreeSet<&str> = corrections.keep_assets.iter().map(String::as_str).collect();
    let drop_assets: BTreeSet<&str> = corrections.drop_assets.iter().map(String::as_str).collect();

    // Track bursts whose representative anchors own context so non-rep frames attribute cleanly.
    let mut own_burst_rep: BTreeMap<&str, &str> = BTreeMap::new();
    for c in &ordered {
        if let Some(bid) = c.burst_identifier.as_deref()
            && c.anchors_own_context
            && c.represents_burst
        {
            own_burst_rep.insert(bid, c.id.as_str());
        }
    }

    // Pass 1: Rule 1 gate + Rule 2 owner marks.
    let mut eligible: Vec<&SelectionCandidate> = Vec::new();
    let mut rule1_out: BTreeMap<&str, (&'static str, String, Option<String>)> = BTreeMap::new();
    let mut owner_override_ids: BTreeSet<&str> = BTreeSet::new();
    let mut admitted_via_mark_source: BTreeMap<&str, &'static str> = BTreeMap::new();
    let mut marks_by_id: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    let mut others_candidates: Vec<(&SelectionCandidate, &'static str)> = Vec::new();

    for &c in &ordered {
        let aid = c.id.as_str();
        let resolved_time = &time_by_id[aid];

        if c.hidden {
            rule1_out.insert(aid, ("hidden", "Asset is marked hidden".to_owned(), None));
            continue;
        }
        if c.media_type != "photo" {
            let reason = if c.media_type == "video" {
                "video"
            } else {
                "non_photo"
            };
            rule1_out.insert(
                aid,
                (reason, format!("Media type is {}", c.media_type), None),
            );
            continue;
        }
        if c.screenshot {
            rule1_out.insert(
                aid,
                (
                    "screenshot",
                    "Screenshots belong to the screenshots source".to_owned(),
                    None,
                ),
            );
            continue;
        }
        if drop_assets.contains(aid) {
            rule1_out.insert(
                aid,
                (
                    "owner_rule_drop",
                    "Excluded by owner asset rule".to_owned(),
                    None,
                ),
            );
            continue;
        }
        if c.correction_album_ids
            .iter()
            .any(|u| never_albums.contains(u.as_str()))
        {
            rule1_out.insert(
                aid,
                (
                    "owner_rule_never_album",
                    "Excluded by owner never-album rule".to_owned(),
                    None,
                ),
            );
            continue;
        }

        let is_override = keep_assets.contains(aid)
            || c.correction_album_ids
                .iter()
                .any(|u| always_albums.contains(u.as_str()));
        if is_override {
            owner_override_ids.insert(aid);
            marks_by_id.insert(aid, marks_with_override(c, true));
            eligible.push(c);
            continue;
        }

        if c.rejected_rating {
            rule1_out.insert(
                aid,
                (
                    "rejected_rating",
                    "Excluded by negative owner rating".to_owned(),
                    None,
                ),
            );
            continue;
        }

        if resolved_time.is_missing() && undated_policy == UndatedPolicy::LeaveOutForReview {
            marks_by_id.insert(aid, marks_with_override(c, false));
            rule1_out.insert(
                aid,
                (
                    "missing_capture_date",
                    "No recorded capture date; filesystem modification time is not used".to_owned(),
                    None,
                ),
            );
            continue;
        }

        let marks = marks_with_override(c, false);
        let non_auto_source: Option<&'static str> = match c.authorship {
            CandidateAuthorship::ConfirmedOwn | CandidateAuthorship::PersonalCollection => None,
            CandidateAuthorship::Saved => Some("recently_saved"),
            CandidateAuthorship::Shared => Some("cloud_shared_album"),
            CandidateAuthorship::NotOwnerCaptured => Some("not_captured_by_me"),
            CandidateAuthorship::Uncertain => Some("uncertain_authorship"),
        };

        if config.owner_marks_beat_rule1
            && !marks.is_empty()
            && let Some(source) = non_auto_source
        {
            admitted_via_mark_source.insert(aid, source);
            marks_by_id.insert(aid, marks);
            eligible.push(c);
            continue;
        }

        if let Some(reason_code) = non_auto_source {
            if c.authorship != CandidateAuthorship::Saved
                && let Some(bid) = c.burst_identifier.as_deref()
                && let Some(rep_id) = own_burst_rep.get(bid)
                && !c.represents_burst
            {
                rule1_out.insert(
                    aid,
                    (
                        "burst_non_pick",
                        "Non-representative frame of an own burst".to_owned(),
                        Some((*rep_id).to_owned()),
                    ),
                );
            } else {
                let detail = c
                    .exclusion_detail
                    .clone()
                    .unwrap_or_else(|| default_exclusion_detail(reason_code));
                rule1_out.insert(aid, (reason_code, detail, None));
                if !resolved_time.is_local_without_offset()
                    && !(resolved_time.is_missing()
                        && undated_policy == UndatedPolicy::LeaveOutForReview)
                {
                    others_candidates.push((c, reason_code));
                }
            }
            continue;
        }

        marks_by_id.insert(aid, marks);
        eligible.push(c);
    }

    // Rule 5 context: learn routine places from located anchored eligible stills
    // (falling back to all located eligible stills when no anchored row has GPS).
    let any_located_anchored = eligible
        .iter()
        .any(|c| c.location.is_some() && c.anchors_own_context);
    let located_captures: Vec<LocatedCapture> = eligible
        .iter()
        .filter(|c| !any_located_anchored || c.anchors_own_context)
        .filter_map(|c| {
            let loc = c.location.as_ref()?;
            let timestamp = time_by_id[c.id.as_str()].exact_timestamp()?;
            Some(LocatedCapture {
                timestamp,
                latitude: loc.latitude,
                longitude: loc.longitude,
            })
        })
        .collect();
    let routine_model = learn_routine_places(
        &located_captures,
        config.routine_cluster_radius_km,
        config.routine_window_days,
        config.routine_min_days,
        config.routine_min_months,
        config.routine_min_span_days,
        resolver,
    );
    let home_tz = routine_model
        .home_timezone
        .clone()
        .unwrap_or_else(|| owner_zone.to_owned());

    // Build per-row context & located timeline (exact instants only).
    let mut row_context: BTreeMap<&str, RowContext> = BTreeMap::new();
    let mut located_timeline: Vec<(f64, String)> = Vec::new();

    for &c in &ordered {
        let aid = c.id.as_str();
        let resolved = &time_by_id[aid];
        let loc_info = c.location.as_ref().map(|loc| {
            let geo = geo_by_id[aid].clone();
            let rcls = classify_location(
                loc.latitude,
                loc.longitude,
                &routine_model,
                &corrections.place_routine_overrides,
            );
            (geo, rcls)
        });

        let ctx = match resolved {
            PreResolvedTime::Missing { .. }
                if undated_policy == UndatedPolicy::LeaveOutForReview =>
            {
                let (coarse_place, place_cluster_id, away_from_routine) = match loc_info {
                    Some((geo, rcls)) => (
                        geo.coarse_place,
                        rcls.cluster_id,
                        Some(rcls.away_from_routine),
                    ),
                    None => (None, None, None),
                };
                RowContext {
                    captured_at: None,
                    captured_ts: 0.0,
                    time_qualification: CaptureTimeQualification::Missing,
                    precision: None,
                    timezone: None,
                    tz_source: None,
                    utc_offset_seconds: None,
                    local_iso: None,
                    local_date: None,
                    local_hm: None,
                    coarse_place,
                    place_cluster_id,
                    away_from_routine,
                }
            }
            PreResolvedTime::LocalWithoutOffset {
                datetime,
                civil_ts,
                precision,
            } => {
                let (local_iso, local_date, local_hm) = format_bare_civil(*datetime, *precision);
                let (coarse_place, place_cluster_id, away_from_routine) = match loc_info {
                    Some((geo, rcls)) => (
                        geo.coarse_place,
                        rcls.cluster_id,
                        Some(rcls.away_from_routine),
                    ),
                    None => (None, None, None),
                };
                RowContext {
                    captured_at: None,
                    captured_ts: *civil_ts,
                    time_qualification: CaptureTimeQualification::LocalWithoutOffset,
                    precision: Some(*precision),
                    timezone: None,
                    tz_source: Some("local_without_offset".to_owned()),
                    utc_offset_seconds: None,
                    local_iso: Some(local_iso),
                    local_date: Some(local_date),
                    local_hm,
                    coarse_place,
                    place_cluster_id,
                    away_from_routine,
                }
            }
            PreResolvedTime::ResolvedFromLocation {
                timestamp,
                ts_f64,
                tz,
                local_parts,
                precision,
            } => {
                located_timeline.push((*ts_f64, tz.clone()));
                let (local_iso, local_date, local_hm) =
                    format_local_by_precision(local_parts, *precision);
                let (coarse_place, place_cluster_id, away_from_routine) = match loc_info {
                    Some((geo, rcls)) => (
                        geo.coarse_place,
                        rcls.cluster_id,
                        Some(rcls.away_from_routine),
                    ),
                    None => (None, None, None),
                };
                RowContext {
                    captured_at: Some(solstone_core_time::utc_rfc3339(*timestamp)),
                    captured_ts: *ts_f64,
                    time_qualification: CaptureTimeQualification::ResolvedFromLocation,
                    precision: Some(*precision),
                    timezone: Some(tz.clone()),
                    tz_source: Some("location_resolved_local".to_owned()),
                    utc_offset_seconds: Some(local_parts.utc_offset_seconds),
                    local_iso,
                    local_date,
                    local_hm,
                    coarse_place,
                    place_cluster_id,
                    away_from_routine,
                }
            }
            PreResolvedTime::ExactInstant {
                raw,
                timestamp,
                ts_f64,
                recorded_offset_seconds,
                precision,
            } => {
                if let Some((geo, rcls)) = loc_info {
                    if !geo.timezone.is_empty() {
                        let tz = geo.timezone;
                        located_timeline.push((*ts_f64, tz.clone()));
                        let parts = to_local_time_from_timestamp(*timestamp, &tz);
                        let (local_iso, local_date, local_hm) =
                            format_local_by_precision(&parts, *precision);
                        RowContext {
                            captured_at: Some(raw.clone()),
                            captured_ts: *ts_f64,
                            time_qualification: CaptureTimeQualification::ExactInstant,
                            precision: Some(*precision),
                            timezone: Some(tz),
                            tz_source: Some("location".to_owned()),
                            utc_offset_seconds: Some(parts.utc_offset_seconds),
                            local_iso,
                            local_date,
                            local_hm,
                            coarse_place: geo.coarse_place,
                            place_cluster_id: rcls.cluster_id,
                            away_from_routine: Some(rcls.away_from_routine),
                        }
                    } else if let Some(off) = recorded_offset_seconds
                        && let Some(parts) = to_local_time_with_offset(*timestamp, *off)
                    {
                        let (local_iso, local_date, local_hm) =
                            format_local_by_precision(&parts, *precision);
                        RowContext {
                            captured_at: Some(raw.clone()),
                            captured_ts: *ts_f64,
                            time_qualification: CaptureTimeQualification::ExactInstant,
                            precision: Some(*precision),
                            timezone: None,
                            tz_source: Some("recorded_offset".to_owned()),
                            utc_offset_seconds: Some(*off),
                            local_iso,
                            local_date,
                            local_hm,
                            coarse_place: geo.coarse_place,
                            place_cluster_id: rcls.cluster_id,
                            away_from_routine: Some(rcls.away_from_routine),
                        }
                    } else {
                        let tz = home_tz.clone();
                        located_timeline.push((*ts_f64, tz.clone()));
                        let parts = to_local_time_from_timestamp(*timestamp, &tz);
                        let (local_iso, local_date, local_hm) =
                            format_local_by_precision(&parts, *precision);
                        RowContext {
                            captured_at: Some(raw.clone()),
                            captured_ts: *ts_f64,
                            time_qualification: CaptureTimeQualification::ExactInstant,
                            precision: Some(*precision),
                            timezone: Some(tz),
                            tz_source: Some("location".to_owned()),
                            utc_offset_seconds: Some(parts.utc_offset_seconds),
                            local_iso,
                            local_date,
                            local_hm,
                            coarse_place: geo.coarse_place,
                            place_cluster_id: rcls.cluster_id,
                            away_from_routine: Some(rcls.away_from_routine),
                        }
                    }
                } else if let Some(off) = recorded_offset_seconds
                    && let Some(parts) = to_local_time_with_offset(*timestamp, *off)
                {
                    let (local_iso, local_date, local_hm) =
                        format_local_by_precision(&parts, *precision);
                    RowContext {
                        captured_at: Some(raw.clone()),
                        captured_ts: *ts_f64,
                        time_qualification: CaptureTimeQualification::ExactInstant,
                        precision: Some(*precision),
                        timezone: None,
                        tz_source: Some("recorded_offset".to_owned()),
                        utc_offset_seconds: Some(*off),
                        local_iso,
                        local_date,
                        local_hm,
                        coarse_place: None,
                        place_cluster_id: None,
                        away_from_routine: None,
                    }
                } else {
                    RowContext {
                        captured_at: Some(raw.clone()),
                        captured_ts: *ts_f64,
                        time_qualification: CaptureTimeQualification::ExactInstant,
                        precision: Some(*precision),
                        timezone: None,
                        tz_source: None,
                        utc_offset_seconds: None,
                        local_iso: None,
                        local_date: None,
                        local_hm: None,
                        coarse_place: None,
                        place_cluster_id: None,
                        away_from_routine: None,
                    }
                }
            }
            PreResolvedTime::Missing {
                legacy_raw,
                legacy_ts,
            } => {
                // LegacyEpochGroup mode: preserves legacy timezone assignment while
                // leaving local wall-clock parts absent.
                if let Some((geo, rcls)) = loc_info {
                    let tz = if geo.timezone.is_empty() {
                        home_tz.clone()
                    } else {
                        geo.timezone
                    };
                    located_timeline.push((*legacy_ts, tz.clone()));
                    RowContext {
                        captured_at: legacy_raw.clone(),
                        captured_ts: *legacy_ts,
                        time_qualification: CaptureTimeQualification::Missing,
                        precision: None,
                        timezone: Some(tz),
                        tz_source: Some("location".to_owned()),
                        utc_offset_seconds: None,
                        local_iso: None,
                        local_date: None,
                        local_hm: None,
                        coarse_place: geo.coarse_place,
                        place_cluster_id: rcls.cluster_id,
                        away_from_routine: Some(rcls.away_from_routine),
                    }
                } else {
                    RowContext {
                        captured_at: legacy_raw.clone(),
                        captured_ts: *legacy_ts,
                        time_qualification: CaptureTimeQualification::Missing,
                        precision: None,
                        timezone: None,
                        tz_source: None,
                        utc_offset_seconds: None,
                        local_iso: None,
                        local_date: None,
                        local_hm: None,
                        coarse_place: None,
                        place_cluster_id: None,
                        away_from_routine: None,
                    }
                }
            }
        };
        row_context.insert(aid, ctx);
    }

    located_timeline.sort_by(|a, b| a.0.total_cmp(&b.0));

    // Backfill missing timezones via binary search on `located_timeline`.
    // Guard on `ctx.tz_source.is_none()` (not `ctx.timezone.is_none()`) so
    // `recorded_offset` and `local_without_offset` rows are never overwritten.
    let max_tz_gap = config.nearest_tz_max_hours * 3600.0;
    for &c in &ordered {
        let aid = c.id.as_str();
        let resolved = &time_by_id[aid];
        if resolved.is_missing() && undated_policy == UndatedPolicy::LeaveOutForReview {
            continue;
        }
        let Some(ctx) = row_context.get_mut(aid) else {
            continue;
        };
        if ctx.tz_source.is_none() {
            let ts = ctx.captured_ts;
            if !located_timeline.is_empty() {
                let pos = located_timeline.partition_point(|(t, _)| *t < ts);
                let mut best_gap = f64::INFINITY;
                let mut best_tz: Option<&str> = None;
                for cand in [pos.checked_sub(1), Some(pos)].into_iter().flatten() {
                    if let Some((t, tz)) = located_timeline.get(cand) {
                        let g = (t - ts).abs();
                        if g < best_gap {
                            best_gap = g;
                            best_tz = Some(tz.as_str());
                        }
                    }
                }
                if best_gap <= max_tz_gap
                    && let Some(tz) = best_tz
                {
                    ctx.timezone = Some(tz.to_owned());
                    ctx.tz_source = Some("nearest_photo".to_owned());
                }
            }
            if ctx.tz_source.is_none() {
                ctx.timezone = Some(home_tz.clone());
                ctx.tz_source = Some(if routine_model.home_timezone.is_some() {
                    "home_fallback".to_owned()
                } else {
                    "owner_zone".to_owned()
                });
            }
            if let PreResolvedTime::ExactInstant {
                timestamp,
                precision,
                ..
            } = resolved
                && let Some(tz) = ctx.timezone.as_deref()
            {
                let parts = to_local_time_from_timestamp(*timestamp, tz);
                let (local_iso, local_date, local_hm) =
                    format_local_by_precision(&parts, *precision);
                ctx.local_iso = local_iso;
                ctx.local_date = local_date;
                ctx.local_hm = local_hm;
                ctx.utc_offset_seconds = Some(parts.utc_offset_seconds);
            }
        }
    }

    // Partition eligible candidates into distinct clock domains before collapse
    // and 5-minute moment grouping so `LocalWithoutOffset` and `ExactInstant`
    // neither merge with nor split one another, and `Day`-precision / undated
    // overrides stay individually kept with `moment_id: None`.
    let mut exact_eligible: Vec<&SelectionCandidate> = Vec::new();
    let mut local_no_offset_eligible: Vec<&SelectionCandidate> = Vec::new();
    let mut ungrouped_eligible: Vec<&SelectionCandidate> = Vec::new();

    for &c in &eligible {
        let resolved = &time_by_id[c.id.as_str()];
        if resolved.precision() == Some(CaptureTimePrecision::Day)
            || (resolved.is_missing() && undated_policy == UndatedPolicy::LeaveOutForReview)
        {
            ungrouped_eligible.push(c);
        } else if resolved.is_local_without_offset() {
            local_no_offset_eligible.push(c);
        } else {
            exact_eligible.push(c);
        }
    }

    let mut total_close_groups = 0usize;
    let mut collapse_dropped: BTreeMap<&str, (&'static str, String, String)> = BTreeMap::new();
    let mut moments_out: Vec<MomentRecord> = Vec::new();
    let mut moment_of_asset: BTreeMap<&str, String> = BTreeMap::new();
    let mut kept_assets_final: BTreeMap<&str, String> = BTreeMap::new();
    let mut moment_dropped: BTreeMap<&str, (&'static str, String, String)> = BTreeMap::new();
    let mut own_moment_windows: Vec<(f64, f64, String)> = Vec::new();

    run_timeline_grouping(
        &exact_eligible,
        true,
        config,
        &row_context,
        &marks_by_id,
        &mut total_close_groups,
        &mut collapse_dropped,
        &mut moments_out,
        &mut moment_of_asset,
        &mut kept_assets_final,
        &mut moment_dropped,
        &mut own_moment_windows,
    );
    run_timeline_grouping(
        &local_no_offset_eligible,
        false,
        config,
        &row_context,
        &marks_by_id,
        &mut total_close_groups,
        &mut collapse_dropped,
        &mut moments_out,
        &mut moment_of_asset,
        &mut kept_assets_final,
        &mut moment_dropped,
        &mut own_moment_windows,
    );

    for &c in &ungrouped_eligible {
        let keep_reason = if let Some(marks) = marks_by_id.get(c.id.as_str())
            && !marks.is_empty()
        {
            format!("owner_marked:{}", marks.join(","))
        } else {
            solo_keep_reason(c.authorship)
        };
        kept_assets_final.insert(c.id.as_str(), keep_reason);
    }

    // Others'-photos rung: unmarked non-hidden/non-screenshot exact-instant stills
    // within ±2 h of any anchored own moment are staged for face matching.
    let mut staged_others: BTreeMap<&str, (&'static str, String)> = BTreeMap::new();
    if config.others_window_seconds > 0.0 && !own_moment_windows.is_empty() {
        for (c, source_reason) in &others_candidates {
            let ts = row_context[c.id.as_str()].captured_ts;
            if ts <= 0.0 {
                continue;
            }
            let pos = own_moment_windows
                .partition_point(|(s, _, _)| *s <= ts + config.others_window_seconds);
            let mut nearest_moment: Option<(f64, &str)> = None;
            for (s, e, mid) in own_moment_windows[..pos].iter().rev() {
                if *e + config.others_window_seconds < ts {
                    if ts - *s > config.others_window_seconds + 86_400.0 {
                        break;
                    }
                    continue;
                }
                let gap = if ts < *s {
                    *s - ts
                } else if ts > *e {
                    ts - *e
                } else {
                    0.0
                };
                if gap <= config.others_window_seconds
                    && nearest_moment.is_none_or(|(bg, _)| gap < bg)
                {
                    nearest_moment = Some((gap, mid.as_str()));
                }
            }
            if let Some((_, mid)) = nearest_moment {
                staged_others.insert(c.id.as_str(), (*source_reason, mid.to_owned()));
            }
        }
    }

    // Assemble final per-asset decisions & durable left-out list (ZERO image bytes).
    let mut decisions: Vec<PhotoDecision> = Vec::with_capacity(ordered.len());
    let mut left_out: Vec<LeftOutRecord> = Vec::new();
    let mut keep_by_reason: BTreeMap<String, usize> = BTreeMap::new();
    let mut left_out_by_reason: BTreeMap<String, usize> = BTreeMap::new();
    let mut kept_count = 0usize;
    let mut staged_count = 0usize;

    for &c in &ordered {
        let aid = c.id.as_str();
        let ctx = &row_context[aid];
        let marks = marks_by_id
            .get(aid)
            .cloned()
            .unwrap_or_else(|| marks_with_override(c, owner_override_ids.contains(aid)));

        let (decision, reason, detail, collapsed_into, near_moment_id) =
            if let Some(keep_reason) = kept_assets_final.get(aid) {
                kept_count += 1;
                let base = keep_reason
                    .split(':')
                    .next()
                    .unwrap_or(keep_reason)
                    .to_owned();
                *keep_by_reason.entry(base).or_insert(0) += 1;
                (
                    DecisionKind::Keep,
                    keep_reason.clone(),
                    keep_reason.clone(),
                    None,
                    None,
                )
            } else if let Some((source_reason, near_mid)) = staged_others.get(aid) {
                staged_count += 1;
                (
                    DecisionKind::StageOthersFaceCheck,
                    (*source_reason).to_owned(),
                    format!("Within ±2 h of own moment {near_mid}; awaits face match"),
                    None,
                    Some(near_mid.clone()),
                )
            } else if let Some((r_code, det, col)) = rule1_out.get(aid) {
                *left_out_by_reason.entry((*r_code).to_owned()).or_insert(0) += 1;
                (
                    DecisionKind::LeftOut,
                    (*r_code).to_owned(),
                    det.clone(),
                    col.clone(),
                    None,
                )
            } else if let Some((r_code, det, col)) = collapse_dropped.get(aid) {
                *left_out_by_reason.entry((*r_code).to_owned()).or_insert(0) += 1;
                (
                    DecisionKind::LeftOut,
                    (*r_code).to_owned(),
                    det.clone(),
                    Some(col.clone()),
                    None,
                )
            } else if let Some((r_code, det, col)) = moment_dropped.get(aid) {
                *left_out_by_reason.entry((*r_code).to_owned()).or_insert(0) += 1;
                (
                    DecisionKind::LeftOut,
                    (*r_code).to_owned(),
                    det.clone(),
                    Some(col.clone()),
                    None,
                )
            } else {
                *left_out_by_reason
                    .entry("not_captured_by_me".to_owned())
                    .or_insert(0) += 1;
                (
                    DecisionKind::LeftOut,
                    "not_captured_by_me".to_owned(),
                    "Asset excluded by selection rules".to_owned(),
                    None,
                    None,
                )
            };

        let mid = moment_of_asset.get(aid).cloned();
        if decision == DecisionKind::LeftOut && reason != "hidden" {
            left_out.push(LeftOutRecord {
                id: c.id.clone(),
                reason: reason.clone(),
                detail: detail.clone(),
                moment_id: mid.clone(),
                collapsed_into: collapsed_into.clone(),
                media_type: c.media_type.clone(),
                local_date: ctx.local_date.clone(),
                local_iso: ctx.local_iso.clone(),
                coarse_place: ctx.coarse_place.clone(),
            });
        }

        decisions.push(PhotoDecision {
            id: c.id.clone(),
            cloud_id: c.cloud_id.clone(),
            media_type: c.media_type.clone(),
            authorship: c.authorship,
            time_qualification: ctx.time_qualification,
            availability: c.availability,
            captured_at: ctx.captured_at.clone(),
            captured_ts: ctx.captured_ts,
            local_date: ctx.local_date.clone(),
            local_iso: ctx.local_iso.clone(),
            local_hm: ctx.local_hm.clone(),
            timezone: ctx.timezone.clone(),
            tz_source: ctx.tz_source.clone(),
            utc_offset_seconds: ctx.utc_offset_seconds,
            coarse_place: ctx.coarse_place.clone(),
            place_cluster_id: ctx.place_cluster_id.clone(),
            away_from_routine: ctx.away_from_routine,
            admitted_via_owner_mark: admitted_via_mark_source.contains_key(aid),
            admitted_via_mark_source: admitted_via_mark_source.get(aid).map(|s| (*s).to_owned()),
            screenshot: c.screenshot,
            owner_marked: !marks.is_empty(),
            owner_marks: marks,
            decision,
            reason,
            detail,
            moment_id: mid,
            collapsed_into,
            near_moment_id,
        });
    }

    let mut mark_promoted_by_source: BTreeMap<String, usize> = BTreeMap::new();
    for src in admitted_via_mark_source.values() {
        *mark_promoted_by_source
            .entry((*src).to_owned())
            .or_insert(0) += 1;
    }

    let summary = SelectionSummary {
        config: config.clone(),
        total_assets: decisions.len(),
        eligible_own_stills: eligible.len(),
        mark_promoted_total: admitted_via_mark_source.len(),
        mark_promoted_by_source,
        close_groups: total_close_groups,
        moments: moments_out.len(),
        kept: kept_count,
        staged_others_face_check: staged_count,
        left_out: left_out.len(),
        keep_by_reason,
        left_out_by_reason,
        routine_places_learned: routine_model.routine_count,
        home_timezone: routine_model.home_timezone.clone(),
        decisions_sha256: canonical_sha256(&decisions),
        left_out_sha256: canonical_sha256(&left_out),
        moments_sha256: canonical_sha256(&moments_out),
    };

    PhotoSelectionOutput {
        summary,
        decisions,
        left_out,
        moments: moments_out,
        routine_places: routine_model,
    }
}

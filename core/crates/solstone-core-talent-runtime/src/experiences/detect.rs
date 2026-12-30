// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Two-stage daily Experience detector (`experiences_detect_facet` Stage 1A +
//! `experiences_detect` Stage 1B) with deterministic `D1` solo pre-gate,
//! `D2` `>= 90m` + shift splitter, `B1` single-facet enforcement, and `A1`
//! cross-facet segment-overlap arbitration.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use solstone_core_facets::ActivityRef;
use solstone_core_journal_io::contained_path;
use solstone_core_journal_io::durability::ArtifactId;
use solstone_core_local::generate::compute_input_budget;
use solstone_core_local::plan::LOCAL_MIN_CONTEXT_TOKENS;

use crate::contract::{CommitPlan, ParsedOutput, PrePostState};
use crate::writers::WriteIntent;
use crate::{
    ExecutionContext, PreparedTalent, RuntimeOutcome, StageError, apply_template_vars, stage_error,
};

use super::prefilter::{
    DayPool, OpenPrevExperience, PoolItem, collapse_whitespace, format_hm, format_iso_day,
    humanize_stream_label, is_computer_activity, load_day_multi_facet_pool,
    strip_location_preposition, truncate_chars,
};

/// Path under `chronicle/<day>/health/experience-candidates/<facet>.json`.
pub fn stage1a_candidate_path(journal: &Path, day: &str, facet: &str) -> Result<PathBuf, String> {
    let _artifact = ArtifactId::ExperienceCandidates;
    contained_path(
        journal,
        &format!("chronicle/{day}/health/experience-candidates/{facet}.json"),
    )
    .map_err(|e| e.to_string())
}

/// One Stage 1A candidate Experience persisted for Stage 1B arbitration.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DetectedCandidate {
    #[serde(default)]
    pub cand_id: String,
    pub primary_facet: String,
    pub anchor_day: String,
    pub topic_anchor: String,
    pub title_hint: String,
    pub category: String,
    #[serde(default)]
    pub extends_experience_id: Option<String>,
    pub started_at: String,
    pub ended_at: String,
    pub activities: Vec<ActivityRef>,
    pub handles: Vec<String>,
    pub items: Vec<PoolItem>,
}

/// Persisted Stage 1A per-facet file envelope.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stage1ACandidateFile {
    pub version: u32,
    pub day: String,
    pub facet: String,
    pub candidates: Vec<DetectedCandidate>,
}

/// Frozen pre-state for `experiences_detect_facet` (Stage 1A).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stage1APreState {
    pub day: String,
    pub facet: String,
    pub facet_digest: String,
    pub pool: DayPool,
    pub candidate_path: String,
}

/// Frozen pre-state for `experiences_detect` (Stage 1B).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stage1BPreState {
    pub day: String,
    pub candidates_packet: String,
    pub candidates: Vec<DetectedCandidate>,
    /// Facets with a valid Stage 1A result for `day`; their automatic Experiences
    /// are replaced by this run's result.
    #[serde(default)]
    pub examined_facets: Vec<String>,
}

/// Deterministic audit counts for Stage 1A post-processing.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stage1AAudit {
    pub raw_count: usize,
    pub invalid_handles: usize,
    pub cross_facet_handles_b1: usize,
    pub duplicate_handles: usize,
    pub prev_day_false_merge: usize,
    pub d1_solo_dropped: usize,
    pub d2_splits: usize,
    pub standalone_media_dropped: usize,
    /// Model-supplied `extends_experience_id` values not kept: the candidate does not
    /// continue the previous evening, or the id is not an open experience of this facet.
    #[serde(default)]
    pub extends_dropped: usize,
}

/// Deterministic audit counts for Stage 1B arbitration.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stage1BAudit {
    pub total_candidates: usize,
    pub kept: usize,
    pub dropped_duplicate_cross_facet: usize,
    pub dropped_passive_spectacle: usize,
    pub dropped_routine_or_trivial: usize,
    pub rescued_non_overlapping_dup: usize,
    pub rescued_mutual_dup_pair: usize,
    pub suppressed_a1_backstop: usize,
}

/// Find a concise summary of any substantial (`>= 25m`) non-overlapping activity
/// in ANOTHER facet occurring strictly inside `(gap_start_abs, gap_end_abs)`.
fn intervening_other_facet_break(
    pool: &DayPool,
    facet: &str,
    gap_start_abs: i64,
    gap_end_abs: i64,
) -> Option<(i64, i64, String, String)> {
    if gap_end_abs - gap_start_abs < 45 * 60 {
        return None;
    }
    let mut best: Option<(i64, i64, i64, String, String)> = None;
    let mut by_other: BTreeMap<&str, (i64, i64, i64, String)> = BTreeMap::new();
    for it in &pool.items {
        if it.facet == facet || it.is_prev_evening {
            continue;
        }
        let (s, e) = abs_seconds(it);
        // Must sit substantially inside the gap (allow <= 5m boundary margin).
        if s < gap_start_abs - 300 || e > gap_end_abs + 300 {
            continue;
        }
        let clipped_s = s.max(gap_start_abs);
        let clipped_e = e.min(gap_end_abs);
        if clipped_e <= clipped_s {
            continue;
        }
        // Ignore trivial lone 1-segment computer/photo blips.
        let dur_s = clipped_e - clipped_s;
        if dur_s < 5 * 60 && it.segments.len() <= 1 && !it.has_story {
            continue;
        }
        let entry = by_other.entry(it.facet.as_str()).or_insert_with(|| {
            let brief = if !it.description.is_empty() {
                truncate_chars(&it.description, 52)
            } else {
                truncate_chars(&it.summary, 52)
            };
            (clipped_s, clipped_e, 0, brief)
        });
        entry.0 = entry.0.min(clipped_s);
        entry.1 = entry.1.max(clipped_e);
        entry.2 += dur_s;
    }
    for (ofacet, (min_s, max_e, total_s, brief)) in by_other {
        let span_s = max_e - min_s;
        // Require at least 25 minutes of active other-facet time inside the gap.
        if total_s >= 25 * 60 || span_s >= 35 * 60 {
            let score = total_s.max(span_s);
            if best.as_ref().is_none_or(|b| score > b.0) {
                best = Some((score, min_s, max_e, ofacet.to_owned(), brief));
            }
        }
    }
    best.map(|(_, s, e, f, b)| (s, e, f, b))
}

/// Render a single-facet Stage 1A digest generically fitted to the 32k floor budget,
/// with holistic cross-facet break markers and dense-day low-signal compaction
/// before any hard truncation.
pub fn render_stage1a_facet_digest(
    pool: &DayPool,
    facet: &str,
    open_prev: &[OpenPrevExperience],
    max_output_tokens: u32,
    overhead_tokens: u32,
) -> Option<(String, Vec<PoolItem>)> {
    let fmeta = pool.facets.get(facet)?;
    let cur_items: Vec<&PoolItem> = pool
        .items
        .iter()
        .filter(|it| it.facet == facet && !it.is_prev_evening)
        .collect();
    if cur_items.is_empty() {
        return None;
    }
    let has_early_cur = cur_items.iter().any(|it| it.start_s < 3 * 3600);
    let prev_items: Vec<&PoolItem> = if has_early_cur {
        pool.items
            .iter()
            .filter(|it| it.facet == facet && it.is_prev_evening)
            .collect()
    } else {
        Vec::new()
    };

    const TARGET_STAGE1A_DIGEST_TOKENS: u32 = 10_500;
    let budget = compute_input_budget(max_output_tokens, LOCAL_MIN_CONTEXT_TOKENS)
        .saturating_sub(overhead_tokens)
        .clamp(2048, TARGET_STAGE1A_DIGEST_TOKENS);

    let is_low_signal_computer_exhaust = |it: &PoolItem| -> bool {
        !it.has_story
            && !it.has_media
            && it.people.is_empty()
            && !it.has_unnamed_voice_attendees
            && it.segments.len() <= 1
            && is_computer_activity(&it.stream, &it.activity)
    };

    let render_pass = |shown_cur: &[&PoolItem],
                       omitted_exhaust: usize,
                       base_cap: usize|
     -> String {
        let owner_line = if pool.owner.preferred.trim().is_empty() {
            "Owner: (not configured)".to_owned()
        } else {
            format!("Owner: {} ({})", pool.owner.preferred, pool.owner.full_name)
        };
        let mut lines = vec![
            format!(
                "Target day: {} | Facet: {} — {}",
                format_iso_day(&pool.day),
                facet,
                truncate_chars(&fmeta.description, 140)
            ),
            owner_line,
        ];
        if !prev_items.is_empty() {
            let rel_open: Vec<&OpenPrevExperience> = open_prev
                .iter()
                .filter(|ex| ex.primary_facet == facet)
                .collect();
            if !rel_open.is_empty() {
                lines.push(
                    "Open late-evening Experiences from previous day (set extends_experience_id if 00:00-03:00 continues):"
                        .to_owned(),
                );
                for ex in rel_open {
                    lines.push(format!(
                        "  - id={} span={}..{} title={:?}",
                        ex.id, ex.started_at, ex.ended_at, ex.title
                    ));
                }
            }
        }
        let fmt_item = |it: &PoolItem| -> String {
            let mut flags = Vec::new();
            if it.is_prev_evening {
                flags.push(format!("PREV-EVE {}", format_iso_day(&it.day)));
            }
            if it.has_media {
                flags.push("photo/media".to_owned());
            }
            if !it.has_story {
                flags.push("no_story".to_owned());
            }
            if it.playback == Some(true) {
                flags.push("playback=true".to_owned());
            }
            if it.has_unnamed_voice_attendees && it.people.is_empty() {
                flags.push("multi-speaker".to_owned());
            }
            if !it.cross_facet_twins.is_empty() {
                flags.push(format!("x-facet:{}", it.cross_facet_twins.join(",")));
            }
            let fl_str = if flags.is_empty() {
                String::new()
            } else {
                format!(" [{}]", flags.join("; "))
            };
            let ppl = if it.people.is_empty() {
                String::new()
            } else {
                format!(
                    " | ppl:{}",
                    it.people
                        .iter()
                        .take(5)
                        .cloned()
                        .collect::<Vec<_>>()
                        .join(",")
                )
            };
            let loc = if it.location_hints.is_empty() {
                String::new()
            } else {
                format!(
                    " | loc:{}",
                    it.location_hints
                        .iter()
                        .take(2)
                        .cloned()
                        .collect::<Vec<_>>()
                        .join(",")
                )
            };
            let cap = if it.segments.len() == 1 && it.duration_min <= 5 && !it.has_media {
                base_cap.min(100)
            } else {
                base_cap
            };
            let summ = truncate_chars(&it.summary, cap);
            let channel = humanize_stream_label(&it.stream);
            format!(
                "{} {}-{}({}m,{}s) {}/{}{}{}{}: {}",
                it.handle,
                it.start_hm,
                it.end_hm,
                it.duration_min,
                it.segments.len(),
                channel,
                it.activity,
                fl_str,
                ppl,
                loc,
                summ
            )
        };
        if !prev_items.is_empty() {
            lines.push(format!(
                "\n--- Previous evening ({} >= 20:00; include ONLY if 00:00-03:00 continues it) ---",
                format_iso_day(&pool.prev_day)
            ));
            for it in &prev_items {
                lines.push(fmt_item(it));
            }
        }
        let omit_note = if omitted_exhaust > 0 {
            format!(
                "; omitted {omitted_exhaust} low-signal storyless 1-segment computer rows to preserve full-day coverage"
            )
        } else {
            String::new()
        };
        lines.push(format!(
            "\n--- Today's activities in facet '{}' ({} rows{}) ---",
            facet,
            shown_cur.len(),
            omit_note
        ));
        let mut prev_end_abs: Option<i64> = None;
        for it in shown_cur {
            let (cur_s, cur_e) = abs_seconds(it);
            if let Some(pe) = prev_end_abs
                && let Some((bs, be, ofacet, brief)) =
                    intervening_other_facet_break(pool, facet, pe, cur_s)
            {
                lines.push(format!(
                    "  --- [OTHER-FACET {}-{} ({}): {} — scene break] ---",
                    format_hm(bs - 86_400),
                    format_hm(be - 86_400),
                    ofacet,
                    brief
                ));
            }
            lines.push(fmt_item(it));
            prev_end_abs = Some(prev_end_abs.map_or(cur_e, |pe| pe.max(cur_e)));
        }
        lines.join("\n")
    };

    // Progressively shrink per-item summary caps until the digest fits the generic 32k floor.
    let total_rows = prev_items.len() + cur_items.len();
    let initial_cap = if total_rows <= 25 {
        260
    } else if total_rows <= 45 {
        190
    } else {
        140
    };
    let caps = [initial_cap, 120, 85, 55, 35];
    let mut rendered = String::new();
    let mut fitted = false;

    for &base_cap in &caps {
        rendered = render_pass(&cur_items, 0, base_cap);
        if solstone_core_tokens::count(&rendered) <= budget {
            fitted = true;
            break;
        }
    }

    // Before truncating the evening of a dense day, fold low-signal storyless 1-segment computer exhaust.
    if !fitted {
        let filtered_cur: Vec<&PoolItem> = cur_items
            .iter()
            .copied()
            .filter(|it| !is_low_signal_computer_exhaust(it))
            .collect();
        let omitted = cur_items.len().saturating_sub(filtered_cur.len());
        if omitted > 0 && !filtered_cur.is_empty() {
            for &base_cap in &[110usize, 75, 50, 35] {
                rendered = render_pass(&filtered_cur, omitted, base_cap);
                if solstone_core_tokens::count(&rendered) <= budget {
                    fitted = true;
                    break;
                }
            }
        }
    }

    // Final hard floor safety bound if a day still exceeds budget.
    if !fitted {
        while solstone_core_tokens::count(&rendered) > budget && rendered.len() > 2048 {
            let target = rendered.len() * 3 / 4;
            let cut = rendered
                .char_indices()
                .take_while(|(i, _)| *i <= target)
                .last()
                .map_or(0, |(i, _)| i);
            rendered.truncate(cut);
            rendered.push_str("\n[truncated to context floor]");
        }
    }

    let included: Vec<PoolItem> = prev_items.into_iter().chain(cur_items).cloned().collect();
    Some((rendered, included))
}

fn abs_seconds(it: &PoolItem) -> (i64, i64) {
    let base = if it.is_prev_evening { 0 } else { 86_400 };
    (base + it.start_s, base + it.end_s)
}

fn item_participant_set(it: &PoolItem) -> BTreeSet<String> {
    if !it.corroborated_entity_ids.is_empty() {
        return it.corroborated_entity_ids.iter().cloned().collect();
    }
    it.people
        .iter()
        .filter(|p| !p.ends_with('?'))
        .map(|p| p.trim().to_lowercase())
        .collect()
}

fn channel_mode(it: &PoolItem) -> &'static str {
    let ch = humanize_stream_label(&it.stream);
    let act = it.activity.to_lowercase();
    if matches!(
        act.as_str(),
        "meeting" | "call" | "conversation" | "social" | "rehearsal" | "performance"
    ) || ch == "audio"
    {
        "interpersonal"
    } else if matches!(ch.as_str(), "photo" | "screenshot") {
        "media"
    } else if is_computer_activity(&it.stream, &it.activity)
        || matches!(ch.as_str(), "notes" | "document")
    {
        "computer"
    } else {
        "other"
    }
}

fn is_coarse_area_hint(hint: &str) -> bool {
    let low = hint.trim().to_ascii_lowercase();
    low.starts_with("near ") || low.starts_with("in ")
}

fn extract_place_tokens(it: &PoolItem) -> (BTreeSet<String>, BTreeSet<String>) {
    let mut specific = BTreeSet::new();
    let mut coarse = BTreeSet::new();
    for h in &it.location_hints {
        let base = strip_location_preposition(h).to_lowercase();
        if base.is_empty() {
            continue;
        }
        if is_coarse_area_hint(h) {
            coarse.insert(base);
        } else {
            specific.insert(base);
        }
    }
    (specific, coarse)
}

/// Deterministic `D2` splitter (standalone entry point without cross-facet context).
pub fn split_experience_by_d2_gap_and_shift(items: &[PoolItem]) -> Vec<Vec<PoolItem>> {
    split_experience_by_d2_gap_and_shift_with_pool(items, None)
}

/// Deterministic `D2` holistic splitter: splits across
/// - any internal gap `> 120m` (hard cap),
/// - any cross-midnight boundary jumping from `< 04:00` / prev-evening into daytime `>= 05:00`,
/// - any `>= 75m` gap when either side is computer-mode or modes differ,
/// - any `>= 45m` gap containing a `>= 25m` non-overlapping intervening activity in another facet,
/// - any `>= 60m` gap paired with a participant, channel/mode, activity-type, or location shift.
pub fn split_experience_by_d2_gap_and_shift_with_pool(
    items: &[PoolItem],
    pool: Option<&DayPool>,
) -> Vec<Vec<PoolItem>> {
    if items.len() <= 1 {
        return vec![items.to_vec()];
    }
    let mut ordered = items.to_vec();
    ordered.sort_by(|a, b| {
        a.day
            .cmp(&b.day)
            .then_with(|| a.start_s.cmp(&b.start_s))
            .then_with(|| a.id.cmp(&b.id))
    });

    let mut groups: Vec<Vec<PoolItem>> = vec![vec![ordered[0].clone()]];
    let mut prev_end_abs = abs_seconds(&ordered[0]).1;

    for idx in 1..ordered.len() {
        let cur = &ordered[idx];
        let (cur_start_abs, cur_end_abs) = abs_seconds(cur);
        let gap_min = (cur_start_abs - prev_end_abs) as f64 / 60.0;

        let prev_group = groups.last().unwrap();
        let prev_is_late_or_early = prev_group
            .iter()
            .all(|it| it.is_prev_evening || it.end_s < 4 * 3600);
        let cur_is_daytime = !cur.is_prev_evening && cur.start_s >= 5 * 3600;

        let should_split = if gap_min > 120.0
            || (prev_is_late_or_early && cur_is_daytime && gap_min >= 30.0)
            || (gap_min >= 45.0
                && pool.is_some_and(|p| {
                    intervening_other_facet_break(p, &cur.facet, prev_end_abs, cur_start_abs)
                        .is_some()
                })) {
            true
        } else if gap_min >= 60.0 {
            // Look ahead slightly (within 30m of `cur`) so a lone photo does not mask the next scene.
            let next_window: Vec<&PoolItem> = ordered[idx..]
                .iter()
                .take_while(|other| {
                    let (os, _) = abs_seconds(other);
                    os - cur_start_abs <= 30 * 60
                })
                .collect();

            let prev_people: BTreeSet<String> =
                prev_group.iter().flat_map(item_participant_set).collect();
            let next_people: BTreeSet<String> = next_window
                .iter()
                .flat_map(|it| item_participant_set(it))
                .collect();
            let participant_shift = (prev_people.is_empty() != next_people.is_empty())
                || (!prev_people.is_empty()
                    && !next_people.is_empty()
                    && prev_people.is_disjoint(&next_people));

            let prev_modes: BTreeSet<&'static str> = prev_group
                .iter()
                .map(channel_mode)
                .filter(|m| *m != "media")
                .collect();
            let next_modes: BTreeSet<&'static str> = next_window
                .iter()
                .map(|it| channel_mode(it))
                .filter(|m| *m != "media")
                .collect();
            let mode_shift = !prev_modes.is_empty()
                && !next_modes.is_empty()
                && prev_modes.is_disjoint(&next_modes);
            let computer_gap = gap_min >= 75.0
                && (prev_modes.contains("computer") || next_modes.contains("computer"));

            let prev_acts: BTreeSet<String> = prev_group
                .iter()
                .map(|it| it.activity.to_lowercase())
                .filter(|a| !a.is_empty() && a != "media")
                .collect();
            let next_acts: BTreeSet<String> = next_window
                .iter()
                .map(|it| it.activity.to_lowercase())
                .filter(|a| !a.is_empty() && a != "media")
                .collect();
            let act_shift =
                !prev_acts.is_empty() && !next_acts.is_empty() && prev_acts.is_disjoint(&next_acts);

            let mut prev_specific = BTreeSet::new();
            let mut prev_coarse = BTreeSet::new();
            for it in prev_group {
                let (s, c) = extract_place_tokens(it);
                prev_specific.extend(s);
                prev_coarse.extend(c);
            }
            let mut next_specific = BTreeSet::new();
            let mut next_coarse = BTreeSet::new();
            for it in &next_window {
                let (s, c) = extract_place_tokens(it);
                next_specific.extend(s);
                next_coarse.extend(c);
            }
            // Compare locations at matching granularity so a drop in GPS accuracy
            // ("at home" -> coarse "near Denver, Colorado") never triggers a false split.
            let place_shift = if !prev_specific.is_empty() && !next_specific.is_empty() {
                prev_specific.is_disjoint(&next_specific)
            } else if prev_specific.is_empty()
                && next_specific.is_empty()
                && !prev_coarse.is_empty()
                && !next_coarse.is_empty()
            {
                prev_coarse.is_disjoint(&next_coarse)
            } else {
                false
            };

            participant_shift || mode_shift || computer_gap || act_shift || place_shift
        } else {
            false
        };

        if should_split {
            groups.push(vec![cur.clone()]);
            prev_end_abs = cur_end_abs;
        } else {
            groups.last_mut().unwrap().push(cur.clone());
            prev_end_abs = prev_end_abs.max(cur_end_abs);
        }
    }
    groups
}

/// Bound runaway mega-blobs that have no 60m+ gap (e.g., dense 15-100 activity workdays
/// or all-day sweeps). Pure solo computer sweeps (or computer-dominated sweeps carrying
/// at most one uncorroborated world/meeting row) are dropped; interpersonal/world blobs
/// over 14 non-media rows or 5.5h are recursively split using balanced gap/mode boundaries.
fn bound_runaway_subgroup(items: Vec<PoolItem>, depth: u8) -> Vec<Vec<PoolItem>> {
    if items.is_empty() {
        return Vec::new();
    }
    let non_media: Vec<&PoolItem> = items
        .iter()
        .filter(|it| {
            !matches!(
                humanize_stream_label(&it.stream).as_str(),
                "photo" | "screenshot"
            )
        })
        .collect();
    let non_media_n = non_media.len();
    let computer_n = non_media
        .iter()
        .filter(|it| is_computer_activity(&it.stream, &it.activity))
        .count();
    let world_items: Vec<PoolItem> = non_media
        .iter()
        .filter(|it| is_world_or_social_type(&it.activity))
        .map(|it| (*it).clone())
        .collect();
    let world_n = world_items.len();
    let min_s = items.iter().map(|it| abs_seconds(it).0).min().unwrap_or(0);
    let max_e = items.iter().map(|it| abs_seconds(it).1).max().unwrap_or(0);
    let span_h = (max_e - min_s) as f64 / 3600.0;

    let has_corroborated_humans = items.iter().any(|it| {
        !it.corroborated_entity_ids.is_empty()
            || it.has_unnamed_voice_attendees
            || it.people.iter().any(|p| !p.ends_with('?'))
    });
    let has_human_or_world = has_corroborated_humans || world_n > 0;

    // Drop runaway all-day pure computer/productivity sweeps outright.
    if !has_human_or_world && (non_media_n > 10 || span_h > 4.0) {
        return Vec::new();
    }

    // Trojan-horse guard: a computer-dominated sweep (>50% computer/messaging/email rows,
    // >6 non-media rows) carrying at most 1 uncorroborated meeting/social row is a computer
    // blob, not an interpersonal Experience. Keep only the isolated world row (if any) so
    // D1 can judge it on its own merits.
    if !has_corroborated_humans && non_media_n > 6 && computer_n * 2 > non_media_n && world_n <= 1 {
        return if world_n == 1 {
            vec![world_items]
        } else {
            Vec::new()
        };
    }

    if (non_media_n <= 14 && span_h <= 5.5) || items.len() <= 2 || depth >= 5 {
        return vec![items];
    }

    // Balanced split range prevents degenerate 1+(N-1) splits on dense days.
    let min_idx = if items.len() >= 8 { 2 } else { 1 };
    let max_idx = if items.len() >= 8 {
        items.len() - 2
    } else {
        items.len() - 1
    };

    // Find best split index within [min_idx..=max_idx]: prefer largest internal gap >= 15m,
    // else mode transition closest to midpoint, else midpoint.
    let mut best_gap_idx: Option<(i64, usize)> = None;
    let mut best_mode_idx: Option<usize> = None;
    let mut running_end = abs_seconds(&items[0]).1;
    let mid = items.len() / 2;
    for idx in 1..items.len() {
        let (cs, ce) = abs_seconds(&items[idx]);
        let gap_s = cs - running_end;
        if (min_idx..=max_idx).contains(&idx) {
            if gap_s >= 15 * 60 && best_gap_idx.is_none_or(|(bg, _)| gap_s > bg) {
                best_gap_idx = Some((gap_s, idx));
            }
            let pm = channel_mode(&items[idx - 1]);
            let cm = channel_mode(&items[idx]);
            if pm != "media"
                && cm != "media"
                && pm != cm
                && best_mode_idx.is_none_or(|bi| idx.abs_diff(mid) < bi.abs_diff(mid))
            {
                best_mode_idx = Some(idx);
            }
        }
        running_end = running_end.max(ce);
    }

    let split_at = best_gap_idx
        .map(|(_, i)| i)
        .or(best_mode_idx)
        .unwrap_or(mid)
        .clamp(min_idx, max_idx);

    let mut left = items;
    let right = left.split_off(split_at);
    let mut out = bound_runaway_subgroup(left, depth + 1);
    out.extend(bound_runaway_subgroup(right, depth + 1));
    out
}

/// High-precision concrete deliverable / external submission / creative milestone markers.
/// Deliberately excludes everyday routine tech/work vocabulary ("release", "launch",
/// "performance", "architecture", "completed", "drafted", "wrote", "finished", "migration",
/// "deploy", "merged", "proposal", "specification", "application") that fires on ordinary
/// terminal, coding, and AI-chat sessions.
const STRONG_MILESTONE_MARKERS: &[&str] = &[
    "submitted",
    "submission",
    "published",
    "pitch deck",
    "investor deck",
    "deck review",
    "manuscript",
    "conference talk",
    "blog post",
    "grant application",
    "permit package",
    "watershed permit",
    "audit dossier",
    "confirmation receipt",
    "board resolution",
    "scene draft",
    "finalized",
    "premiere",
];

const PASSIVE_BROADCAST_MARKERS: &[&str] = &[
    "commercial break",
    "commercial breaks",
    "sponsor ad",
    "sponsor read",
    "news anchor",
    "news anchors",
    "play-by-play",
    "intermission analyst",
    "intermission analysts",
    "television broadcast",
    "podcast host",
    "podcast hosts",
    "listener mailbag",
    "sports panel",
    "mid-roll sponsor",
];

const ROUTINE_SOLO_MARKERS: &[&str] = &[
    "status check",
    "agent status",
    "routine",
    "inbox triage",
    "folder review",
    "slate check",
    "cue slip",
    "cue-slip",
    "single ledger",
    "ledger entry",
    "housekeeping",
    "micro-check",
    "quick check",
    "password check",
    "login check",
    "banking check",
    "medical check",
    "optimization",
    "cleanup",
];

fn contains_phrase(haystack: &str, phrase: &str) -> bool {
    if phrase.contains(' ') || phrase.contains('-') {
        return haystack.contains(phrase);
    }
    haystack
        .split(|c: char| !c.is_ascii_alphanumeric())
        .any(|tok| tok == phrase)
}

fn is_world_or_social_type(activity: &str) -> bool {
    matches!(
        activity.trim().to_lowercase().as_str(),
        "social"
            | "meeting"
            | "call"
            | "conversation"
            | "outing"
            | "errand"
            | "meal"
            | "dining"
            | "travel"
            | "rehearsal"
            | "performance"
    )
}

/// Deterministic `D1` quality pre-gate: enforces concrete substance bars for
/// zero-attendee single-activity fragments, passive broadcasts, and solo computer/work
/// milestones before Stage 1B.
pub fn passes_d1_solo_pregate(
    items: &[PoolItem],
    category: &str,
    title_hint: &str,
    topic_anchor: &str,
) -> bool {
    if items.is_empty() {
        return false;
    }

    let total_acts = items.len();
    let total_segs: usize = items.iter().map(|it| it.segments.len()).sum();
    let total_dur: i64 = items.iter().map(|it| it.duration_min).sum();
    let has_media = items.iter().any(|it| it.has_media);
    let has_corroborated_humans = items.iter().any(|it| {
        !it.corroborated_entity_ids.is_empty() || it.people.iter().any(|p| !p.ends_with('?'))
    });
    let has_unnamed_voice = items.iter().any(|it| it.has_unnamed_voice_attendees);

    let mut corpus = format!("{title_hint} {topic_anchor}");
    for it in items {
        corpus.push(' ');
        corpus.push_str(&it.description);
        corpus.push(' ');
        corpus.push_str(&it.summary);
        for t in &it.topics {
            corpus.push(' ');
            corpus.push_str(t);
        }
    }
    let low = corpus.to_lowercase();

    // Reject obvious passive TV / radio / podcast broadcasts when no corroborated humans attended.
    if !has_corroborated_humans
        && (items.iter().all(|it| it.playback == Some(true))
            || PASSIVE_BROADCAST_MARKERS
                .iter()
                .any(|marker| contains_phrase(&low, marker)))
    {
        return false;
    }

    // Verified corroborated/named humans: pass unless trivial 1-seg <= 3m passing remark.
    if has_corroborated_humans {
        if total_acts == 1 && total_segs <= 1 && total_dur <= 3 && !has_media {
            return false;
        }
        return true;
    }

    // Verified multi-speaker acoustic attendance (Speaker N with role=attendee).
    if has_unnamed_voice {
        return total_dur >= 8 || total_acts >= 2 || total_segs >= 2;
    }

    // World/social/meeting activity types without resolved or multi-speaker attendees:
    // enforce a real substance bar so 2-10m passing fragments and mobile blips don't pass.
    // Never take this fast-path when Stage 1A itself classified a zero-attendee candidate as
    // `solo_milestone` (catches solo/passive media mistyped upstream as `meeting`/`social`).
    let world_items: Vec<&PoolItem> = items
        .iter()
        .filter(|it| is_world_or_social_type(&it.activity))
        .collect();
    if category != "solo_milestone" && !world_items.is_empty() {
        if total_acts == 1 {
            let only = world_items[0];
            let ch = humanize_stream_label(&only.stream);
            if matches!(ch.as_str(), "mobile" | "browser" | "screen" | "terminal")
                && total_segs <= 2
                && total_dur <= 12
            {
                return false;
            }
            if total_dur < 12 || (total_segs <= 2 && total_dur < 15 && !has_media) {
                return false;
            }
            return true;
        }
        let non_media_n = items
            .iter()
            .filter(|it| {
                !matches!(
                    humanize_stream_label(&it.stream).as_str(),
                    "photo" | "screenshot"
                )
            })
            .count();
        let computer_n = items
            .iter()
            .filter(|it| is_computer_activity(&it.stream, &it.activity))
            .count();
        let world_n = world_items.len();
        let trojan_computer_blob = (computer_n >= 2 && world_n * 3 < non_media_n)
            || (category == "solo_milestone" && computer_n > world_n);
        if !trojan_computer_blob {
            let world_dur: i64 = world_items.iter().map(|it| it.duration_min).sum();
            let world_segs: usize = world_items.iter().map(|it| it.segments.len()).sum();
            if world_dur >= 12 || world_segs >= 3 || has_media {
                return true;
            }
        }
        // Otherwise fall through to pure solo checks so a single uncorroborated social/meeting
        // row cannot smuggle a computer/AI-chat/terminal blob past D1.
    }

    // Pure solo candidate: check duration, channel diversity, and high-precision milestone evidence.
    let channels: BTreeSet<String> = items
        .iter()
        .map(|it| humanize_stream_label(&it.stream))
        .collect();
    let has_milestone = STRONG_MILESTONE_MARKERS
        .iter()
        .any(|marker| contains_phrase(&low, marker));
    let has_routine_only = ROUTINE_SOLO_MARKERS
        .iter()
        .any(|marker| contains_phrase(&low, marker));

    if has_routine_only && !has_milestone {
        return false;
    }

    // Pure or computer-dominated solo work:
    // require a genuine multi-step, multi-channel sustained deliverable arc (>= 3 acts, >= 45m, >= 2 channels).
    let computer_count = items
        .iter()
        .filter(|it| is_computer_activity(&it.stream, &it.activity))
        .count();
    let pure_or_dominated_computer =
        computer_count == total_acts || (computer_count >= 2 && computer_count * 2 >= total_acts);
    if pure_or_dominated_computer {
        return total_acts >= 3 && total_dur >= 45 && channels.len() >= 2 && has_milestone;
    }

    // Outing/errand category with non-computer channels (e.g., audio/photo walk or errand).
    if category == "outing_or_errand" {
        return total_dur >= 15 || (total_acts >= 2 && total_dur >= 10) || has_media;
    }

    // Non-computer solo creative/writing/notes work (e.g., sustained writing sessions or talk submissions):
    // block short 5-12m routine solo notes and solo-labeled passive media mistyped as meeting/social,
    // while keeping sustained multi-activity creative arcs or >= 30m concrete milestones.
    let has_creative_or_notes = items.iter().any(|it| {
        matches!(
            it.activity.to_lowercase().as_str(),
            "writing" | "creative" | "art" | "music" | "notes" | "drafting"
        ) || matches!(
            humanize_stream_label(&it.stream).as_str(),
            "notes" | "document"
        )
    });
    if has_creative_or_notes && total_acts >= 2 && total_dur >= 20 {
        return true;
    }
    if total_dur >= 30 && has_milestone {
        return true;
    }
    false
}

fn derive_split_title_hint(subgroup: &[PoolItem], fallback: &str) -> String {
    // Pick the most substantive non-media activity in the subgroup for a crisp hint.
    let best = subgroup
        .iter()
        .filter(|it| {
            !matches!(
                humanize_stream_label(&it.stream).as_str(),
                "photo" | "screenshot"
            )
        })
        .max_by_key(|it| (it.segments.len(), it.duration_min))
        .or_else(|| subgroup.first());
    let Some(item) = best else {
        return fallback.to_owned();
    };
    let raw = if !item.description.trim().is_empty() {
        item.description.trim().to_owned()
    } else {
        item.summary
            .trim()
            .trim_start_matches("[storyless]")
            .trim()
            .to_owned()
    };
    if raw.is_empty() {
        return fallback.to_owned();
    }
    let title = first_phrases(&raw, 72);
    if title.is_empty() {
        fallback.to_owned()
    } else {
        title
    }
}

/// A period after one of these belongs to the name that follows it.
const NAME_TITLES: &[&str] = &["dr", "mr", "mrs", "ms", "prof", "st"];

/// Words that lead on to something, so a title never stops on one.
const LEADING_ON: &str = "a about after an and as at before between but by during for from her his in \
    including into its my of on or our over that the their then through to via when where which \
    while who whose with your";

/// The first sentence, whole when it fits. A longer one ends at its last comma
/// that fits, or, with none far enough in, at a word, and then says it was cut.
fn first_phrases(text: &str, max_chars: usize) -> String {
    // A shorter opening ("On Friday,") says too little to be a title.
    const MIN_PHRASE_CHARS: usize = 24;

    let line = text.trim().lines().next().unwrap_or_default();
    let ends_sentence = |at: usize, mark: char| {
        let rest = &line[at + mark.len_utf8()..];
        match mark {
            '。' | '！' | '？' => true,
            '!' | '?' => rest.is_empty() || rest.starts_with(char::is_whitespace),
            // Not the period in a number, an address, "p.m." or a name.
            '.' => {
                let word = line[..at].split_whitespace().next_back().unwrap_or("");
                rest.is_empty()
                    || rest.starts_with(char::is_whitespace)
                        && !rest.trim_start().starts_with(char::is_lowercase)
                        && word.chars().count() > 1
                        && !NAME_TITLES.contains(&word.to_lowercase().as_str())
            }
            _ => false,
        }
    };
    let end = line
        .char_indices()
        .find(|(at, c)| ends_sentence(*at, *c))
        .map_or(line.len(), |(at, _)| at);
    let sentence = collapse_whitespace(&line[..end]);
    if sentence.chars().count() <= max_chars {
        return sentence;
    }

    // One character past the limit, so a comma or space right there still counts.
    let fits: Vec<char> = sentence.chars().take(max_chars + 1).collect();
    let phrase_end = (MIN_PHRASE_CHARS..fits.len())
        .rev()
        .find(|&at| match fits[at] {
            '，' | '；' => true,
            ',' | ';' => sentence.chars().nth(at + 1).is_none_or(char::is_whitespace),
            _ => false,
        });
    if let Some(at) = phrase_end {
        return fits[..at].iter().collect::<String>().trim_end().to_owned();
    }

    // Room for the mark that says it goes on.
    let Some(space) = fits[..max_chars].iter().rposition(|c| *c == ' ') else {
        return truncate_chars(&sentence, max_chars);
    };
    let mut words: Vec<String> = fits[..space]
        .iter()
        .collect::<String>()
        .split(' ')
        .map(str::to_owned)
        .collect();
    while words.len() > 1
        && words
            .last()
            .is_some_and(|word| LEADING_ON.split(' ').any(|on| on == word.to_lowercase()))
    {
        words.pop();
    }
    format!("{}…", words.join(" "))
}

/// Deterministic Stage 1A post-processor enforcing single-facet scope,
/// cross-midnight `< 03:00` continuity, no lone photo/short media,
/// gap-and-shift episode splitting (`>= 90m` + shift / `> 135m` cap), and
/// solo-work milestone pre-gating.
pub fn postprocess_stage1a_facet(
    raw_output: &Value,
    pool: &DayPool,
    facet: &str,
) -> (Vec<DetectedCandidate>, Stage1AAudit) {
    let mut audit = Stage1AAudit::default();
    let mut used: BTreeSet<(String, String, String)> = BTreeSet::new();
    let mut candidates = Vec::new();

    let experiences = raw_output
        .get("experiences")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    audit.raw_count = experiences.len();

    for exp in experiences {
        let topic_anchor = exp
            .get("topic_anchor")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_owned();
        let title_hint = exp
            .get("title_hint")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_owned();
        let category = exp
            .get("category")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_owned();
        let extends_experience_id = exp
            .get("extends_experience_id")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned);

        let mut kept: Vec<PoolItem> = Vec::new();
        let mut seen_local: BTreeSet<(String, String, String)> = BTreeSet::new();
        if let Some(handles) = exp.get("activity_handles").and_then(Value::as_array) {
            for h_val in handles {
                let Some(h) = h_val.as_str().map(str::trim) else {
                    audit.invalid_handles += 1;
                    continue;
                };
                let Some(it) = pool.find_by_handle(h) else {
                    audit.invalid_handles += 1;
                    continue;
                };
                if it.facet != facet {
                    audit.cross_facet_handles_b1 += 1;
                    continue;
                }
                let k_full = (
                    it.day.clone(),
                    facet.to_owned(),
                    it.stream.clone(),
                    it.id.clone(),
                );
                let k_short = (it.day.clone(), it.stream.clone(), it.id.clone());
                if pool.excluded_keys.contains(&k_full) || used.contains(&k_short) {
                    audit.duplicate_handles += 1;
                    continue;
                }
                if !seen_local.insert(k_short) {
                    continue;
                }
                kept.push(it.clone());
            }
        }
        if kept.is_empty() {
            continue;
        }

        // Cross-midnight guard: prev_evening rows only allowed if target day has row < 03:00
        // within <= 120 minutes of prev_evening end.
        let cur_part: Vec<PoolItem> = kept
            .iter()
            .filter(|it| !it.is_prev_evening)
            .cloned()
            .collect();
        let prev_part: Vec<PoolItem> = kept
            .iter()
            .filter(|it| it.is_prev_evening)
            .cloned()
            .collect();
        if cur_part.is_empty() {
            continue;
        }
        if !prev_part.is_empty() {
            let early_cur: Vec<&PoolItem> =
                cur_part.iter().filter(|it| it.start_s < 3 * 3600).collect();
            if early_cur.is_empty() {
                audit.prev_day_false_merge += prev_part.len();
                kept = cur_part;
            } else {
                let min_early = early_cur.iter().map(|it| it.start_s).min().unwrap() + 86_400;
                let max_prev_end = prev_part.iter().map(|it| it.end_s).max().unwrap();
                if min_early - max_prev_end > 120 * 60 {
                    audit.prev_day_false_merge += prev_part.len();
                    kept = cur_part;
                }
            }
        }

        // Deterministic holistic gap-and-shift splitter (with cross-facet break awareness)
        // followed by runaway mega-blob bounding.
        let d2_groups = split_experience_by_d2_gap_and_shift_with_pool(&kept, Some(pool));
        let mut subgroups: Vec<Vec<PoolItem>> = Vec::new();
        for g in d2_groups {
            subgroups.extend(bound_runaway_subgroup(g, 0));
        }
        let was_split = subgroups.len() > 1;
        if was_split {
            audit.d2_splits += subgroups.len() - 1;
        }

        for (sg_idx, mut sg) in subgroups.into_iter().enumerate() {
            if sg.iter().all(|it| it.is_prev_evening) {
                continue;
            }
            if sg.len() == 1 {
                let only = &sg[0];
                if super::prefilter::is_photo_stream(&only.stream)
                    || (only.activity == "media" && only.segments.len() <= 3)
                {
                    audit.standalone_media_dropped += 1;
                    continue;
                }
            }
            let effective_title = if was_split {
                derive_split_title_hint(&sg, &title_hint)
            } else if !title_hint.is_empty() {
                title_hint.clone()
            } else {
                derive_split_title_hint(&sg, &topic_anchor)
            };

            // Deterministic solo-work milestone & trivial-fragment pre-gate
            if !passes_d1_solo_pregate(&sg, &category, &effective_title, &topic_anchor) {
                audit.d1_solo_dropped += 1;
                continue;
            }

            sg.sort_by(|a, b| {
                a.day
                    .cmp(&b.day)
                    .then_with(|| a.start_s.cmp(&b.start_s))
                    .then_with(|| a.id.cmp(&b.id))
            });
            for it in &sg {
                used.insert((it.day.clone(), it.stream.clone(), it.id.clone()));
            }
            let first = &sg[0];
            // The last to start isn't always the last to end.
            let last = sg
                .iter()
                .max_by_key(|it| (it.day.as_str(), it.end_s))
                .unwrap_or(first);
            // An id names a previous-day row, so it holds only for a candidate anchored
            // there (its first item is from the previous evening) and only for an open
            // experience of this facet the prompt listed. Otherwise the candidate would take
            // that id on its own day without extending anything.
            let extends = extends_experience_id.as_ref().filter(|_| sg_idx == 0);
            let kept_extends = extends
                .filter(|id| {
                    first.is_prev_evening
                        && pool
                            .open_prev_experiences
                            .iter()
                            .any(|ex| ex.primary_facet == facet && ex.id == **id)
                })
                .cloned();
            if extends.is_some() && kept_extends.is_none() {
                audit.extends_dropped += 1;
            }
            candidates.push(DetectedCandidate {
                cand_id: String::new(),
                primary_facet: facet.to_owned(),
                anchor_day: first.day.clone(),
                topic_anchor: topic_anchor.clone(),
                title_hint: effective_title,
                category: category.clone(),
                extends_experience_id: kept_extends,
                started_at: format!("{}T{}:00", format_iso_day(&first.day), first.start_hm),
                ended_at: format!("{}T{}:00", format_iso_day(&last.day), last.end_hm),
                activities: sg
                    .iter()
                    .map(|it| ActivityRef {
                        day: it.day.clone(),
                        stream: it.stream.clone(),
                        id: it.id.clone(),
                        facet: None,
                    })
                    .collect(),
                handles: sg.iter().map(|it| it.handle.clone()).collect(),
                items: sg,
            });
        }
    }

    (candidates, audit)
}

fn candidate_wall_span_abs(c: &DetectedCandidate) -> Option<(i64, i64)> {
    if c.items.is_empty() {
        return None;
    }
    let min_s = c.items.iter().map(|it| abs_seconds(it).0).min()?;
    let max_e = c.items.iter().map(|it| abs_seconds(it).1).max()?;
    Some((min_s, max_e.max(min_s)))
}

/// Return overlap percentage (0..100) relative to the shorter candidate when two
/// cross-facet candidates overlap >= 10 minutes in wall-clock time.
fn wall_time_overlap_pct(a: &DetectedCandidate, b: &DetectedCandidate) -> Option<usize> {
    let (sa, ea) = candidate_wall_span_abs(a)?;
    let (sb, eb) = candidate_wall_span_abs(b)?;
    let ov_s = ea.min(eb) - sa.max(sb);
    if ov_s < 10 * 60 {
        return None;
    }
    let shorter = (ea - sa).min(eb - sb).max(60);
    let pct = ((100 * ov_s) as f64 / shorter as f64).round() as usize;
    (pct >= 50).then_some(pct.min(100))
}

/// Render Stage 1B cross-facet arbitration packet fitted generically to the 32k floor.
pub fn render_stage1b_arbitration_packet(
    pool: &DayPool,
    candidates: &mut [DetectedCandidate],
    max_output_tokens: u32,
    overhead_tokens: u32,
) -> String {
    let mut seg_sets: BTreeMap<String, BTreeSet<(String, String, String)>> = BTreeMap::new();
    for (idx, c) in candidates.iter_mut().enumerate() {
        let cid = format!("C{:02}", idx + 1);
        c.cand_id = cid.clone();
        let set: BTreeSet<(String, String, String)> = c
            .items
            .iter()
            .flat_map(|it| {
                it.segments
                    .iter()
                    .map(move |s| (it.day.clone(), it.stream.clone(), s.clone()))
            })
            .collect();
        seg_sets.insert(cid, set);
    }

    const TARGET_STAGE1B_PACKET_TOKENS: u32 = 7_500;
    let budget = compute_input_budget(max_output_tokens, LOCAL_MIN_CONTEXT_TOKENS)
        .saturating_sub(overhead_tokens)
        .clamp(2048, TARGET_STAGE1B_PACKET_TOKENS);

    let mut rendered = String::new();
    for excerpt_cap in [130usize, 85, 50] {
        let owner_part = if pool.owner.preferred.trim().is_empty() {
            "Owner: (not configured)".to_owned()
        } else {
            format!("Owner: {} ({})", pool.owner.preferred, pool.owner.full_name)
        };
        let mut lines = vec![
            format!("Target day: {} | {owner_part}", format_iso_day(&pool.day)),
            "Enabled facets:".to_owned(),
        ];
        for (fn_name, fm) in &pool.facets {
            lines.push(format!(
                "  - {}: {}",
                fn_name,
                truncate_chars(&fm.description, 110)
            ));
        }
        lines.push(format!(
            "\nProposed Experiences across all facets ({} candidates — issue ONE verdict per cand_id):",
            candidates.len()
        ));

        for c in candidates.iter() {
            let cid = &c.cand_id;
            let tot_segs: usize = c.items.iter().map(|it| it.segments.len()).sum();
            let tot_dur: i64 = c.items.iter().map(|it| it.duration_min).sum();
            let channels: Vec<String> = c
                .items
                .iter()
                .map(|it| humanize_stream_label(&it.stream))
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect();
            let act_types: Vec<String> = c
                .items
                .iter()
                .map(|it| it.activity.clone())
                .filter(|a| !a.is_empty())
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect();
            let mut ppl = Vec::new();
            for it in &c.items {
                for p in &it.people {
                    if !ppl.contains(p) {
                        ppl.push(p.clone());
                    }
                }
            }
            let my_segs = seg_sets.get(cid).unwrap();
            let mut ov_notes = Vec::new();
            let mut time_ov_notes = Vec::new();
            for other in candidates.iter() {
                if other.cand_id == *cid || other.primary_facet == c.primary_facet {
                    continue;
                }
                let o_segs = seg_sets.get(&other.cand_id).unwrap();
                let seg_ov = my_segs.intersection(o_segs).count();
                if seg_ov > 0 {
                    let pct =
                        ((100 * seg_ov) as f64 / my_segs.len().max(1) as f64).round() as usize;
                    ov_notes.push(format!(
                        "{}({}: {} shared segs, {}%)",
                        other.cand_id, other.primary_facet, seg_ov, pct
                    ));
                } else if let Some(tpct) = wall_time_overlap_pct(c, other) {
                    time_ov_notes.push(format!(
                        "{}({}: {}% time overlap)",
                        other.cand_id, other.primary_facet, tpct
                    ));
                }
            }
            let mut ov_str = String::new();
            if !ov_notes.is_empty() {
                ov_str.push_str(&format!(" | SHARED_SEGS_WITH: {}", ov_notes.join(", ")));
            }
            if !time_ov_notes.is_empty() {
                ov_str.push_str(&format!(
                    " | TIME_OVERLAP_WITH: {}",
                    time_ov_notes.join(", ")
                ));
            }
            let ppl_str = if ppl.is_empty() {
                String::new()
            } else {
                format!(
                    " | ppl:{}",
                    ppl.iter().take(5).cloned().collect::<Vec<_>>().join(",")
                )
            };
            let mut excerpts: Vec<String> = c
                .items
                .iter()
                .take(3)
                .map(|it| truncate_chars(&it.summary, excerpt_cap))
                .collect();
            if c.items.len() > 3 {
                excerpts.push(format!("(+{} more)", c.items.len() - 3));
            }
            let start_hm = c.started_at.get(11..16).unwrap_or("00:00");
            let end_hm = c.ended_at.get(11..16).unwrap_or("00:00");
            lines.push(format!(
                "\n{} | facet={} | {}-{} ({} acts, {}s, ~{}m) | cat={} | channels={} | types={}{}{}",
                cid,
                c.primary_facet,
                start_hm,
                end_hm,
                c.items.len(),
                tot_segs,
                tot_dur,
                c.category,
                channels.join(","),
                act_types.join(","),
                ppl_str,
                ov_str
            ));
            lines.push(format!("  title_hint: {}", c.title_hint));
            lines.push(format!("  substance: {}", excerpts.join(" // ")));
        }
        rendered = lines.join("\n");
        if solstone_core_tokens::count(&rendered) <= budget {
            break;
        }
    }
    rendered
}

/// Apply Stage 1B verdicts with deterministic A1 guards (non-overlapping rescue,
/// mutual-duplicate rescue, and `>= 60%` segment-overlap backstop).
pub fn postprocess_stage1b_verdicts(
    raw_output: &Value,
    candidates: &[DetectedCandidate],
) -> (Vec<DetectedCandidate>, Stage1BAudit) {
    let mut audit = Stage1BAudit {
        total_candidates: candidates.len(),
        ..Stage1BAudit::default()
    };

    let seg_sets: BTreeMap<&str, BTreeSet<(String, String, String)>> = candidates
        .iter()
        .map(|c| {
            let set = c
                .items
                .iter()
                .flat_map(|it| {
                    it.segments
                        .iter()
                        .map(move |s| (it.day.clone(), it.stream.clone(), s.clone()))
                })
                .collect();
            (c.cand_id.as_str(), set)
        })
        .collect();

    let has_overlapping_cross_facet = |cand: &DetectedCandidate| -> bool {
        let Some(my) = seg_sets.get(cand.cand_id.as_str()) else {
            return false;
        };
        candidates.iter().any(|other| {
            other.cand_id != cand.cand_id
                && other.primary_facet != cand.primary_facet
                && (seg_sets
                    .get(other.cand_id.as_str())
                    .is_some_and(|os| my.intersection(os).next().is_some())
                    || wall_time_overlap_pct(cand, other).is_some())
        })
    };

    let mut decisions: BTreeMap<String, (String, Option<String>)> = BTreeMap::new();
    if let Some(verdicts) = raw_output.get("verdicts").and_then(Value::as_array) {
        for v in verdicts {
            let Some(cid) = v.get("cand_id").and_then(Value::as_str).map(str::trim) else {
                continue;
            };
            let dec = v
                .get("decision")
                .and_then(Value::as_str)
                .unwrap_or("keep")
                .trim()
                .to_owned();
            let dup_of = v
                .get("duplicate_of")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_owned);
            decisions.insert(cid.to_owned(), (dec, dup_of));
        }
    }

    // Safety guard #1: never drop as cross-facet duplicate when neither shared segments
    // nor >= 50% (>= 10m) wall-clock overlap exists with another facet's candidate.
    for c in candidates {
        if let Some((dec, dup_of)) = decisions.get_mut(&c.cand_id)
            && dec == "drop_duplicate_cross_facet"
            && !has_overlapping_cross_facet(c)
        {
            *dec = "keep".to_owned();
            *dup_of = None;
            audit.rescued_non_overlapping_dup += 1;
        }
    }

    // Safety guard #2: if a candidate was marked duplicate_of another candidate that
    // was also dropped as duplicate_cross_facet, rescue the strongest member of the pair.
    let mut rescue_ids: BTreeSet<String> = BTreeSet::new();
    for c in candidates {
        if let Some((dec, Some(target_id))) = decisions.get(&c.cand_id)
            && dec == "drop_duplicate_cross_facet"
            && decisions
                .get(target_id)
                .is_some_and(|(tdec, _)| tdec == "drop_duplicate_cross_facet")
        {
            let c_segs = seg_sets.get(c.cand_id.as_str()).map_or(0, BTreeSet::len);
            let t_segs = seg_sets.get(target_id.as_str()).map_or(0, BTreeSet::len);
            let winner = if t_segs > c_segs
                || (t_segs == c_segs && target_id.as_str() < c.cand_id.as_str())
            {
                target_id.clone()
            } else {
                c.cand_id.clone()
            };
            rescue_ids.insert(winner);
        }
    }
    for wid in rescue_ids {
        if let Some((dec, dup_of)) = decisions.get_mut(&wid) {
            *dec = "keep".to_owned();
            *dup_of = None;
            audit.rescued_mutual_dup_pair += 1;
        }
    }

    let mut survivors: Vec<&DetectedCandidate> = Vec::new();
    for c in candidates {
        let dec = decisions
            .get(&c.cand_id)
            .map(|(d, _)| d.as_str())
            .unwrap_or("keep");
        match dec {
            "drop_duplicate_cross_facet" => audit.dropped_duplicate_cross_facet += 1,
            "drop_passive_spectacle" => audit.dropped_passive_spectacle += 1,
            "drop_routine_or_trivial" => audit.dropped_routine_or_trivial += 1,
            _ => survivors.push(c),
        }
    }

    // Prefer richer / domain-specific candidates first for the deterministic A1 backstop.
    survivors.sort_by(|a, b| {
        let segs_a = seg_sets.get(a.cand_id.as_str()).map_or(0, BTreeSet::len);
        let segs_b = seg_sets.get(b.cand_id.as_str()).map_or(0, BTreeSet::len);
        let personal_a = usize::from(a.primary_facet == "personal");
        let personal_b = usize::from(b.primary_facet == "personal");
        segs_b
            .cmp(&segs_a)
            .then_with(|| personal_a.cmp(&personal_b))
            .then_with(|| a.started_at.cmp(&b.started_at))
            .then_with(|| a.cand_id.cmp(&b.cand_id))
    });

    let mut accepted: Vec<DetectedCandidate> = Vec::new();
    type SegKeySet = BTreeSet<(String, String, String)>;
    let mut accepted_segs: Vec<(String, SegKeySet)> = Vec::new();
    for c in survivors {
        let cur = seg_sets
            .get(c.cand_id.as_str())
            .cloned()
            .unwrap_or_default();
        let suppressed = accepted_segs.iter().any(|(pf, prev)| {
            if pf == &c.primary_facet || cur.is_empty() {
                return false;
            }
            let ov = cur.intersection(prev).count();
            let unique = cur.difference(prev).count();
            let ratio = ov as f64 / cur.len() as f64;
            (ratio >= 0.60 && unique <= 2) || ratio >= 0.75
        });
        if suppressed {
            audit.suppressed_a1_backstop += 1;
            continue;
        }
        accepted_segs.push((c.primary_facet.clone(), cur));
        accepted.push(c.clone());
    }

    accepted.sort_by(|a, b| {
        a.started_at
            .cmp(&b.started_at)
            .then_with(|| a.primary_facet.cmp(&b.primary_facet))
            .then_with(|| a.cand_id.cmp(&b.cand_id))
    });
    audit.kept = accepted.len();
    (accepted, audit)
}

/// Typed commit payload for one detected Experience persisted to `solstone-core-facets`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DetectedExperienceCommit {
    pub primary_facet: String,
    pub anchor_day: String,
    pub title_hint: String,
    pub category: Option<String>,
    pub started_at: String,
    pub ended_at: String,
    pub activities: Vec<ActivityRef>,
    pub extends_experience_id: Option<String>,
}

/// Convert accepted Stage 1B candidates into durable commit inputs for `solstone-core-facets`.
pub fn candidates_to_upsert_inputs(
    candidates: &[DetectedCandidate],
) -> Vec<DetectedExperienceCommit> {
    candidates
        .iter()
        .map(|c| DetectedExperienceCommit {
            primary_facet: c.primary_facet.clone(),
            anchor_day: c.anchor_day.clone(),
            title_hint: c.title_hint.clone(),
            category: (!c.category.is_empty()).then(|| c.category.clone()),
            started_at: c.started_at.clone(),
            ended_at: c.ended_at.clone(),
            activities: c.activities.clone(),
            extends_experience_id: c.extends_experience_id.clone(),
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Daily hook stage wiring (`experiences_detect_facet` + `experiences_detect`)
// ---------------------------------------------------------------------------

pub fn build_stage1a(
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
                "experiences_detect_facet",
                prepared,
                "missing day",
            ))
        })?
        .to_owned();
    let facet = prepared
        .config
        .get("facet")
        .and_then(Value::as_str)
        .ok_or_else(|| {
            RuntimeOutcome::StageFailed(stage_error(
                "build",
                "experiences_detect_facet",
                prepared,
                "missing facet",
            ))
        })?
        .to_owned();
    let pool = load_day_multi_facet_pool(&context.journal, &day, None).map_err(|e| {
        RuntimeOutcome::StageFailed(stage_error(
            "build",
            "experiences_detect_facet",
            prepared,
            e,
        ))
    })?;
    let max_output = prepared
        .config
        .get("max_output_tokens")
        .and_then(Value::as_u64)
        .and_then(|v| u32::try_from(v).ok())
        .unwrap_or(2048);
    let overhead = estimate_prompt_overhead(&prepared.config);
    let Some((digest, _)) = render_stage1a_facet_digest(
        &pool,
        &facet,
        &pool.open_prev_experiences,
        max_output,
        overhead,
    ) else {
        return Err(RuntimeOutcome::Skipped {
            stage: "build".to_owned(),
            talent: prepared.name.clone(),
            reason: "no_candidates".to_owned(),
        });
    };
    let cand_path = stage1a_candidate_path(&context.journal, &day, &facet).map_err(|e| {
        RuntimeOutcome::StageFailed(stage_error(
            "build",
            "experiences_detect_facet",
            prepared,
            e,
        ))
    })?;
    Ok(PrePostState::ExperiencesDetectFacet(Box::new(
        Stage1APreState {
            day,
            facet,
            facet_digest: digest,
            pool,
            candidate_path: cand_path.to_string_lossy().into_owned(),
        },
    )))
}

pub fn apply_prompt_override_stage1a(
    prepared: &mut PreparedTalent,
    state: &PrePostState,
) -> Result<(), StageError> {
    let PrePostState::ExperiencesDetectFacet(st) = state else {
        return Err(stage_error(
            "prompt_override",
            "experiences_detect_facet",
            prepared,
            "missing Stage 1A state",
        ));
    };
    apply_template_vars(
        &mut prepared.config,
        &Map::from_iter([(
            "facet_digest".to_owned(),
            Value::String(st.facet_digest.clone()),
        )]),
    );
    Ok(())
}

pub fn parse_stage1a(
    output: &str,
    prepared: &PreparedTalent,
    _state: &PrePostState,
) -> Result<ParsedOutput, StageError> {
    let val: Value = serde_json::from_str(output).map_err(|e| {
        stage_error(
            "parse",
            "experiences_detect_facet",
            prepared,
            format!("invalid Stage 1A JSON: {e}"),
        )
    })?;
    if !val.get("experiences").is_some_and(Value::is_array) {
        return Err(stage_error(
            "parse",
            "experiences_detect_facet",
            prepared,
            "Stage 1A JSON missing experiences array",
        ));
    }
    Ok(ParsedOutput::Json(val))
}

pub fn commit_stage1a(
    parsed: ParsedOutput,
    prepared: &PreparedTalent,
    state: &PrePostState,
) -> Result<CommitPlan, StageError> {
    let ParsedOutput::Json(val) = parsed else {
        return Err(stage_error(
            "commit",
            "experiences_detect_facet",
            prepared,
            "expected parsed JSON for Stage 1A",
        ));
    };
    let PrePostState::ExperiencesDetectFacet(st) = state else {
        return Err(stage_error(
            "commit",
            "experiences_detect_facet",
            prepared,
            "missing Stage 1A state",
        ));
    };
    let (candidates, _audit) = postprocess_stage1a_facet(&val, &st.pool, &st.facet);
    let envelope = Stage1ACandidateFile {
        version: 1,
        day: st.day.clone(),
        facet: st.facet.clone(),
        candidates,
    };
    let serialized = serde_json::to_string_pretty(&envelope).map_err(|e| {
        stage_error(
            "commit",
            "experiences_detect_facet",
            prepared,
            format!("serialize Stage 1A candidates: {e}"),
        )
    })?;
    Ok(CommitPlan::Write(WriteIntent::ExperienceCandidates {
        day: st.day.clone(),
        facet: st.facet.clone(),
        output_path: st.candidate_path.clone(),
        output: format!("{serialized}\n"),
    }))
}

/// What a day's Stage 1A candidate files hold, from one read of each.
pub struct Stage1AResults {
    /// Every candidate in a valid file, in day order.
    pub candidates: Vec<DetectedCandidate>,
    /// Facets with a valid result for the day, one that found nothing included.
    /// Only their automatic Experiences may be replaced.
    pub examined: Vec<String>,
}

/// Read the Stage 1A candidate file of each of `facets` for `day`.
///
/// A facet with no file wasn't examined. Neither was one whose file can't be read or
/// decoded, or names another day or facet; that one is logged. This never fails: a
/// publication calls it after recording that it started.
pub fn read_stage1a_results<'a>(
    journal: &Path,
    day: &str,
    facets: impl IntoIterator<Item = &'a String>,
) -> Stage1AResults {
    let mut results = Stage1AResults {
        candidates: Vec::new(),
        examined: Vec::new(),
    };
    for facet in facets {
        match read_stage1a_file(journal, day, facet) {
            Ok(Some(candidates)) => {
                results.candidates.extend(candidates);
                results.examined.push(facet.clone());
            }
            Ok(None) => {}
            Err(error) => {
                log::warn!("experience candidates for {facet} on {day} can't be used: {error}");
            }
        }
    }
    results.candidates.sort_by(|a, b| {
        a.started_at
            .cmp(&b.started_at)
            .then_with(|| a.primary_facet.cmp(&b.primary_facet))
            .then_with(|| a.title_hint.cmp(&b.title_hint))
    });
    results
}

/// One facet's candidates for `day`, or `None` when it has no file.
fn read_stage1a_file(
    journal: &Path,
    day: &str,
    facet: &str,
) -> Result<Option<Vec<DetectedCandidate>>, String> {
    let path = stage1a_candidate_path(journal, day, facet)?;
    let raw = match fs::read_to_string(&path) {
        Ok(raw) => raw,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.to_string()),
    };
    let file: Stage1ACandidateFile = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
    if file.day != day || file.facet != facet {
        return Err("it names another day or facet".to_owned());
    }
    Ok(Some(file.candidates))
}

pub fn build_stage1b(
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
                "experiences_detect",
                prepared,
                "missing day",
            ))
        })?
        .to_owned();
    let pool = load_day_multi_facet_pool(&context.journal, &day, None).map_err(|e| {
        RuntimeOutcome::StageFailed(stage_error("build", "experiences_detect", prepared, e))
    })?;
    let Stage1AResults {
        mut candidates,
        examined: examined_facets,
    } = read_stage1a_results(&context.journal, &day, pool.facets.keys());
    if candidates.is_empty() {
        if examined_facets.is_empty() {
            return Err(RuntimeOutcome::Skipped {
                stage: "build".to_owned(),
                talent: prepared.name.clone(),
                reason: "no_candidates".to_owned(),
            });
        }
        // Stage 1A examined these facets and proposed nothing. That is a
        // result, and it replaces their untouched automatic Experiences just
        // as a Stage 1B that rejects every candidate does. It is published by
        // `unavailable_commit_stage1b`, without a Generate call.
        return Ok(PrePostState::ExperiencesDetect(Box::new(Stage1BPreState {
            day,
            candidates_packet: String::new(),
            candidates,
            examined_facets,
        })));
    }
    let max_output = prepared
        .config
        .get("max_output_tokens")
        .and_then(Value::as_u64)
        .and_then(|v| u32::try_from(v).ok())
        .unwrap_or(1536);
    let overhead = estimate_prompt_overhead(&prepared.config);
    let packet = render_stage1b_arbitration_packet(&pool, &mut candidates, max_output, overhead);
    Ok(PrePostState::ExperiencesDetect(Box::new(Stage1BPreState {
        day,
        candidates_packet: packet,
        candidates,
        examined_facets,
    })))
}

/// Stage 1B has nothing to arbitrate when Stage 1A proposed no candidates.
pub fn unavailable_before_generate_stage1b(state: &PrePostState) -> Option<&'static str> {
    match state {
        PrePostState::ExperiencesDetect(st) if st.candidates.is_empty() => Some("no_candidates"),
        _ => None,
    }
}

/// Publish an empty detection for the examined facets: the same commit a
/// Stage 1B that rejected every candidate makes.
pub fn unavailable_commit_stage1b(
    reason: &str,
    prepared: &PreparedTalent,
    state: &PrePostState,
) -> Result<CommitPlan, StageError> {
    if reason != "no_candidates" {
        return Err(stage_error(
            "commit",
            "experiences_detect",
            prepared,
            format!("unexpected unavailable reason: {reason}"),
        ));
    }
    commit_stage1b(ParsedOutput::Json(json!({"verdicts": []})), prepared, state)
}

pub fn apply_prompt_override_stage1b(
    prepared: &mut PreparedTalent,
    state: &PrePostState,
) -> Result<(), StageError> {
    let PrePostState::ExperiencesDetect(st) = state else {
        return Err(stage_error(
            "prompt_override",
            "experiences_detect",
            prepared,
            "missing Stage 1B state",
        ));
    };
    apply_template_vars(
        &mut prepared.config,
        &Map::from_iter([(
            "candidates_packet".to_owned(),
            Value::String(st.candidates_packet.clone()),
        )]),
    );
    Ok(())
}

pub fn parse_stage1b(
    output: &str,
    prepared: &PreparedTalent,
    _state: &PrePostState,
) -> Result<ParsedOutput, StageError> {
    let val: Value = serde_json::from_str(output).map_err(|e| {
        stage_error(
            "parse",
            "experiences_detect",
            prepared,
            format!("invalid Stage 1B JSON: {e}"),
        )
    })?;
    if !val.get("verdicts").is_some_and(Value::is_array) {
        return Err(stage_error(
            "parse",
            "experiences_detect",
            prepared,
            "Stage 1B JSON missing verdicts array",
        ));
    }
    Ok(ParsedOutput::Json(val))
}

pub fn commit_stage1b(
    parsed: ParsedOutput,
    prepared: &PreparedTalent,
    state: &PrePostState,
) -> Result<CommitPlan, StageError> {
    let ParsedOutput::Json(val) = parsed else {
        return Err(stage_error(
            "commit",
            "experiences_detect",
            prepared,
            "expected parsed JSON for Stage 1B",
        ));
    };
    let PrePostState::ExperiencesDetect(st) = state else {
        return Err(stage_error(
            "commit",
            "experiences_detect",
            prepared,
            "missing Stage 1B state",
        ));
    };
    let (accepted, _audit) = postprocess_stage1b_verdicts(&val, &st.candidates);
    let experiences = candidates_to_upsert_inputs(&accepted);
    if experiences.is_empty() && st.examined_facets.is_empty() {
        return Ok(CommitPlan::NoOutput);
    }
    Ok(CommitPlan::Write(WriteIntent::ExperiencesCommit {
        day: st.day.clone(),
        examined_facets: st.examined_facets.clone(),
        experiences,
    }))
}

/// What [`apply_detected_experiences`] did with a day's accepted candidates. Each row is
/// `(primary_facet, anchor_day, id, path)`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AppliedDetection {
    /// Rows created or changed by this run; each gets a compose ask.
    pub written: Vec<(String, String, String, String)>,
    /// Existing rows that already held a candidate whole; nothing was written for them.
    pub current: Vec<(String, String, String, String)>,
    /// Candidates of which nothing was written and no row detection may grow holds whole: a
    /// muted row, an owner hold or exclusion, a row the owner edited or shared, or the
    /// later-day guard kept them out. A candidate only partly kept out counts as written.
    pub withheld: usize,
}

/// Publish a Stage 1B result, one saved by an earlier run included.
///
/// `examined_facets` is what that result names. An older version also listed facets
/// whose candidate file was damaged, so each one's file is read again here, and only a
/// facet with a valid one has its untouched automatic Experiences replaced.
pub fn apply_detected_experiences(
    journal: &Path,
    day: &str,
    examined_facets: &[String],
    inputs: &[DetectedExperienceCommit],
    now_iso: &str,
) -> Result<AppliedDetection, String> {
    let examined = read_stage1a_results(journal, day, examined_facets).examined;
    replace_detected_experiences(journal, day, &examined, inputs, now_iso)
}

/// Commit accepted detected Experiences to `facets/<facet>/experiences/<anchor_day>.jsonl`
/// and enqueue `experience_compose` via `OwnerAsk`.
///
/// The caller vouches for `examined_facets`: each gave a valid answer for `day`.
pub(super) fn replace_detected_experiences(
    journal: &Path,
    day: &str,
    examined_facets: &[String],
    inputs: &[DetectedExperienceCommit],
    now_iso: &str,
) -> Result<AppliedDetection, String> {
    // Detection owns the day's untouched automatic Experiences in the facets
    // it examined: what it no longer makes is replaced, not folded into.
    let mut regrouped: BTreeMap<&str, Vec<Vec<ActivityRef>>> = examined_facets
        .iter()
        .map(|facet| (facet.as_str(), Vec::new()))
        .collect();
    for input in inputs
        .iter()
        .filter(|i| i.extends_experience_id.is_none() && i.anchor_day == day)
    {
        if let Some(candidates) = regrouped.get_mut(input.primary_facet.as_str()) {
            candidates.push(input.activities.clone());
        }
    }
    for (facet, candidates) in &regrouped {
        match solstone_core_facets::retire_regrouped_auto_experiences(
            journal, facet, day, candidates,
        ) {
            Ok(_) | Err(solstone_core_facets::ExperienceStoreError::DestinationMuted { .. }) => {}
            Err(e) => return Err(e.to_string()),
        }
    }
    let mut applied = AppliedDetection::default();
    for input in inputs {
        let outcome = solstone_core_facets::upsert_detected_experience_outcome(
            journal,
            &input.primary_facet,
            &input.anchor_day,
            input.extends_experience_id.as_deref(),
            &input.title_hint,
            input.category.as_deref(),
            input.activities.clone(),
            &input.started_at,
            &input.ended_at,
            now_iso,
        )
        .map_err(|e| e.to_string())?;
        let record = match outcome {
            solstone_core_facets::DetectedUpsert::Written(record) => record,
            solstone_core_facets::DetectedUpsert::Current(record) => {
                let location = experience_location(record);
                if !applied.current.contains(&location) {
                    applied.current.push(location);
                }
                continue;
            }
            solstone_core_facets::DetectedUpsert::Withheld => {
                applied.withheld += 1;
                continue;
            }
        };
        let _ = solstone_core_system::owner_ask::ask_experience_compose(
            journal,
            &record.primary_facet,
            &record.anchor_day,
            &record.id,
            Some(solstone_core_system::owner_ask::DETECT_CAUSE),
        );
        let location = experience_location(record);
        if !applied.written.contains(&location) {
            applied.written.push(location);
        }
    }
    // A row a candidate wrote is reported once, as written; a row a later candidate
    // absorbed is no longer there to report.
    applied.current.retain(|cur| {
        !applied.written.contains(cur)
            && solstone_core_facets::get_experience(journal, &cur.0, &cur.1, &cur.2)
                .map_or(true, |row| row.is_some())
    });
    Ok(applied)
}

fn experience_location(
    record: solstone_core_facets::ExperienceRecord,
) -> (String, String, String, String) {
    let path = format!(
        "facets/{}/experiences/{}.jsonl",
        record.primary_facet, record.anchor_day
    );
    (record.primary_facet, record.anchor_day, record.id, path)
}

pub(crate) fn estimate_prompt_overhead(config: &Map<String, Value>) -> u32 {
    // The instruction is in the first, and what the caller asked for in the second.
    let prompt_tokens = ["user_instruction", "prompt"]
        .into_iter()
        .filter_map(|field| config.get(field).and_then(Value::as_str))
        .map(solstone_core_tokens::count)
        .fold(0_u32, u32::saturating_add);
    let schema_tokens = config
        .get("json_schema")
        .map(|v| solstone_core_tokens::count(&v.to_string()))
        .unwrap_or(0);
    prompt_tokens
        .saturating_add(schema_tokens)
        .saturating_add(512)
}

/// Helper to build a JSON value from `Stage1ACandidateFile` cleanly for tests and runners.
pub fn serialize_stage1a_file(day: &str, facet: &str, candidates: Vec<DetectedCandidate>) -> Value {
    json!(Stage1ACandidateFile {
        version: 1,
        day: day.to_owned(),
        facet: facet.to_owned(),
        candidates,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[allow(clippy::too_many_arguments)]
    fn sample_item(
        handle: &str,
        facet: &str,
        stream: &str,
        activity: &str,
        start_s: i64,
        end_s: i64,
        people: Vec<&str>,
        desc: &str,
    ) -> PoolItem {
        PoolItem {
            handle: handle.to_owned(),
            day: "20260304".to_owned(),
            is_prev_evening: false,
            facet: facet.to_owned(),
            stream: stream.to_owned(),
            id: format!("id_{handle}"),
            activity: activity.to_owned(),
            start_s,
            end_s,
            start_hm: super::super::prefilter::format_hm(start_s),
            end_hm: super::super::prefilter::format_hm(end_s),
            duration_min: (end_s - start_s) / 60,
            segments: vec![format!(
                "{:02}{:02}00_300",
                start_s / 3600,
                (start_s % 3600) / 60
            )],
            has_story: true,
            has_media: false,
            playback: None,
            cross_facet_twins: Vec::new(),
            people: people.iter().map(|s| (*s).to_owned()).collect(),
            corroborated_entity_ids: people.iter().map(|s| (*s).to_lowercase()).collect(),
            has_unnamed_voice_attendees: false,
            location_hints: Vec::new(),
            topics: Vec::new(),
            description: desc.to_owned(),
            summary: desc.to_owned(),
        }
    }

    fn cross_midnight_pool() -> DayPool {
        let mut late = sample_item(
            "FA01",
            "family",
            "watch-audio",
            "social",
            23 * 3600 + 20 * 60,
            23 * 3600 + 55 * 60,
            vec!["Maya"],
            "Dinner with Maya runs late.",
        );
        late.day = "20260303".to_owned();
        late.is_prev_evening = true;
        let after = sample_item(
            "FA02",
            "family",
            "watch-audio",
            "social",
            5 * 60,
            50 * 60,
            vec!["Maya"],
            "Still talking with Maya after midnight.",
        );
        DayPool {
            day: "20260304".to_owned(),
            prev_day: "20260303".to_owned(),
            owner: super::super::prefilter::OwnerIdentity {
                full_name: "Alex Rivera".to_owned(),
                preferred: "Alex".to_owned(),
                entity_id: "alex".to_owned(),
                aliases: vec!["alex".to_owned()],
            },
            facets: BTreeMap::new(),
            facet_prefixes: BTreeMap::new(),
            items: vec![late, after],
            excluded_keys: BTreeSet::new(),
            open_prev_experiences: vec![super::super::prefilter::OpenPrevExperience {
                id: "exp_20260303_aaaaaaaa".to_owned(),
                primary_facet: "family".to_owned(),
                title: "Dinner with Maya".to_owned(),
                started_at: "2026-03-03T23:20:00".to_owned(),
                ended_at: "2026-03-03T23:55:00".to_owned(),
            }],
        }
    }

    fn extending(handles: &[&str], id: &str) -> Value {
        json!({"experiences": [{
            "topic_anchor": "dinner with Maya",
            "title_hint": "Dinner with Maya",
            "category": "social_gathering",
            "extends_experience_id": id,
            "activity_handles": handles,
        }]})
    }

    #[test]
    fn an_extension_keeps_the_previous_day_id_only_when_it_continues_that_evening() {
        let pool = cross_midnight_pool();
        let one = |raw: Value| {
            let (cands, _) = postprocess_stage1a_facet(&raw, &pool, "family");
            assert_eq!(cands.len(), 1, "{raw}");
            cands.into_iter().next().unwrap()
        };

        // Evening and after-midnight rows, naming a listed open experience: extends it.
        let c = one(extending(&["FA01", "FA02"], "exp_20260303_aaaaaaaa"));
        assert_eq!(c.anchor_day, "20260303");
        assert_eq!(
            c.extends_experience_id.as_deref(),
            Some("exp_20260303_aaaaaaaa")
        );

        // Only the after-midnight row: its own experience on its own day, not the old id.
        let c = one(extending(&["FA02"], "exp_20260303_aaaaaaaa"));
        assert_eq!(c.anchor_day, "20260304");
        assert_eq!(c.extends_experience_id, None);

        // An id the prompt never listed is not taken.
        let c = one(extending(&["FA01", "FA02"], "exp_20260303_bbbbbbbb"));
        assert_eq!(c.anchor_day, "20260303");
        assert_eq!(c.extends_experience_id, None);

        // Nor is one open in another facet.
        let mut other = cross_midnight_pool();
        other.open_prev_experiences[0].primary_facet = "work".to_owned();
        let (cands, audit) = postprocess_stage1a_facet(
            &extending(&["FA01", "FA02"], "exp_20260303_aaaaaaaa"),
            &other,
            "family",
        );
        assert_eq!(cands[0].extends_experience_id, None);
        assert_eq!(audit.extends_dropped, 1);

        let (_, audit) = postprocess_stage1a_facet(
            &extending(&["FA01", "FA02"], "exp_20260303_aaaaaaaa"),
            &pool,
            "family",
        );
        assert_eq!(audit.extends_dropped, 0, "a kept extension is not counted");
    }

    #[test]
    fn an_experience_ends_when_its_last_activity_does() {
        let ended_at = |pool: &DayPool, handles: &[&str]| {
            let (cands, _) = postprocess_stage1a_facet(&extending(handles, ""), pool, "family");
            assert_eq!(cands.len(), 1, "{handles:?}");
            candidates_to_upsert_inputs(&cands)[0].ended_at.clone()
        };
        let at = |h: i64, m: i64| h * 3600 + m * 60;
        let mut pool = cross_midnight_pool();
        for (handle, stream, activity, start, end) in [
            ("FA03", "watch-audio", "meeting", at(16, 2), at(16, 26)),
            ("FA04", "photos", "productivity", at(16, 13), at(16, 13)),
            ("FA05", "watch-audio", "social", at(16, 20), at(16, 40)),
        ] {
            pool.items.push(sample_item(
                handle,
                "family",
                stream,
                activity,
                start,
                end,
                vec!["Maya"],
                "Maya tries on the dress.",
            ));
        }

        // The photo starts last, inside the meeting.
        assert_eq!(ended_at(&pool, &["FA03", "FA04"]), "2026-03-04T16:26:00");
        // The last to start is also the last to end.
        assert_eq!(ended_at(&pool, &["FA03", "FA05"]), "2026-03-04T16:40:00");
        // 23:55 is a later clock time than 00:50, on an earlier day.
        assert_eq!(ended_at(&pool, &["FA01", "FA02"]), "2026-03-04T00:50:00");
    }

    #[test]
    fn solo_pregate_drops_routine_solo_terminal_and_keeps_milestone() {
        let routine = vec![sample_item(
            "WO01",
            "work",
            "tmux",
            "coding",
            9 * 3600,
            10 * 3600 + 1800,
            vec![],
            "Routine tmux folder review and agent status check.",
        )];
        assert!(!passes_d1_solo_pregate(
            &routine,
            "solo_milestone",
            "Morning terminal session",
            "folder review"
        ));

        let milestone = vec![sample_item(
            "WO02",
            "work",
            "obsidian",
            "writing",
            11 * 3600,
            12 * 3600 + 1800,
            vec![],
            "Drafted and submitted the conference talk proposal.",
        )];
        assert!(passes_d1_solo_pregate(
            &milestone,
            "solo_milestone",
            "Submitted conference talk proposal",
            "talk proposal submission"
        ));
    }

    #[test]
    fn gap_shift_splitter_splits_at_90m_with_participant_shift() {
        let morning = sample_item(
            "PE01",
            "personal",
            "watch",
            "social",
            9 * 3600,
            10 * 3600,
            vec!["Maya"],
            "Morning coffee with Maya.",
        );
        let afternoon = sample_item(
            "PE02",
            "personal",
            "watch",
            "social",
            11 * 3600 + 45 * 60, // 105m gap
            12 * 3600 + 45 * 60,
            vec!["Devon"],
            "Lunch with Devon.",
        );
        let groups = split_experience_by_d2_gap_and_shift(&[morning, afternoon]);
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0][0].handle, "PE01");
        assert_eq!(groups[1][0].handle, "PE02");
    }

    #[test]
    fn gap_shift_splitter_keeps_continuous_same_people_event_under_135m() {
        let part1 = sample_item(
            "PE01",
            "personal",
            "watch",
            "social",
            14 * 3600,
            15 * 3600,
            vec!["Maya"],
            "Afternoon walk with Maya.",
        );
        let part2 = sample_item(
            "PE02",
            "personal",
            "watch",
            "social",
            16 * 3600 + 35 * 60, // 95m gap, same person, same mode
            17 * 3600 + 30 * 60,
            vec!["Maya"],
            "Continued dinner with Maya.",
        );
        let groups = split_experience_by_d2_gap_and_shift(&[part1, part2]);
        assert_eq!(groups.len(), 1);
    }

    #[test]
    fn d1_drops_generic_dev_words_and_short_zero_attendee_social_fragments() {
        let ai_chat = vec![sample_item(
            "WO01",
            "work",
            "tmux",
            "ai_conversation",
            10 * 3600,
            10 * 3600 + 1800,
            vec![],
            "Completed architecture release performance migration checks.",
        )];
        assert!(!passes_d1_solo_pregate(
            &ai_chat,
            "solo_milestone",
            "Architecture release check",
            "release migration"
        ));

        let short_social = vec![sample_item(
            "PE01",
            "personal",
            "watch-audio",
            "social",
            12 * 3600,
            12 * 3600 + 300,
            vec![],
            "Quick five-minute passing remark about parking.",
        )];
        assert!(!passes_d1_solo_pregate(
            &short_social,
            "social_gathering",
            "Parking remark",
            "parking"
        ));

        let mut multi_spk = sample_item(
            "PE02",
            "personal",
            "watch-audio",
            "social",
            18 * 3600,
            18 * 3600 + 600,
            vec![],
            "Quartet rehearsal run-through.",
        );
        multi_spk.has_unnamed_voice_attendees = true;
        assert!(passes_d1_solo_pregate(
            &[multi_spk],
            "social_gathering",
            "Quartet rehearsal",
            "rehearsal"
        ));
    }

    #[test]
    fn d2_splits_across_intervening_other_facet_activity() {
        let breakfast = sample_item(
            "HO01",
            "household",
            "talk",
            "social",
            7 * 3600 + 30 * 60,
            8 * 3600 + 15 * 60,
            vec!["Alice"],
            "Morning breakfast at home.",
        );
        let return_home = sample_item(
            "HO02",
            "household",
            "talk",
            "social",
            10 * 3600 + 15 * 60, // 120m gap, same person & mode
            10 * 3600 + 45 * 60,
            vec!["Alice"],
            "Late morning return home.",
        );
        let rehearsal = sample_item(
            "CO01",
            "company",
            "talk",
            "rehearsal",
            8 * 3600 + 30 * 60,
            9 * 3600 + 50 * 60,
            vec!["Burbage"],
            "Playhouse rehearsal across town.",
        );
        let pool = DayPool {
            day: "20260304".to_owned(),
            prev_day: "20260303".to_owned(),
            owner: super::super::prefilter::OwnerIdentity {
                full_name: "Alex Rivera".to_owned(),
                preferred: "Alex".to_owned(),
                entity_id: "alex".to_owned(),
                aliases: vec!["alex".to_owned()],
            },
            facets: BTreeMap::new(),
            facet_prefixes: BTreeMap::new(),
            items: vec![breakfast.clone(), rehearsal, return_home.clone()],
            excluded_keys: BTreeSet::new(),
            open_prev_experiences: Vec::new(),
        };
        let groups =
            split_experience_by_d2_gap_and_shift_with_pool(&[breakfast, return_home], Some(&pool));
        assert_eq!(groups.len(), 2);
    }

    #[test]
    fn bound_runaway_drops_pure_computer_sweep_and_splits_dense_social() {
        let comp_blob: Vec<PoolItem> = (0..15)
            .map(|i| {
                sample_item(
                    &format!("W{i:02}"),
                    "work",
                    "",
                    "terminal",
                    8 * 3600 + i * 900,
                    8 * 3600 + i * 900 + 600,
                    vec![],
                    "Terminal work",
                )
            })
            .collect();
        assert!(bound_runaway_subgroup(comp_blob, 0).is_empty());

        let social_blob: Vec<PoolItem> = (0..18)
            .map(|i| {
                let extra_gap = if i >= 9 { 1800 } else { 0 };
                sample_item(
                    &format!("S{i:02}"),
                    "family",
                    "watch-audio",
                    "social",
                    10 * 3600 + i * 900 + extra_gap,
                    10 * 3600 + i * 900 + extra_gap + 600,
                    vec!["Maya"],
                    "Gathering",
                )
            })
            .collect();
        let bounded = bound_runaway_subgroup(social_blob, 0);
        assert_eq!(bounded.len(), 2);
        assert!(bounded.iter().all(|g| g.len() <= 14));
    }

    #[test]
    fn trojan_horse_computer_blob_with_one_uncorroborated_meeting_is_blocked() {
        let mut items: Vec<PoolItem> = (0..10)
            .map(|i| {
                sample_item(
                    &format!("W{i:02}"),
                    "work",
                    "",
                    "productivity",
                    9 * 3600 + i * 600,
                    9 * 3600 + i * 600 + 300,
                    vec![],
                    "Routine productivity log",
                )
            })
            .collect();
        items.push(sample_item(
            "W10",
            "work",
            "",
            "meeting",
            10 * 3600,
            10 * 3600 + 600,
            vec![],
            "Short uncorroborated meeting row",
        ));
        let bounded = bound_runaway_subgroup(items.clone(), 0);
        assert_eq!(bounded.len(), 1);
        assert_eq!(bounded[0].len(), 1);
        assert!(!passes_d1_solo_pregate(
            &items,
            "solo_milestone",
            "Productivity sweep",
            "work sweep"
        ));
    }

    #[test]
    fn d2_place_shift_splits_distinct_places_without_splitting_gps_accuracy_jitter() {
        let mut a = sample_item(
            "P01",
            "family",
            "watch-audio",
            "social",
            10 * 3600,
            10 * 3600 + 1800,
            vec!["Maya"],
            "Morning catch-up",
        );
        a.location_hints = vec!["at home".to_owned()];
        let mut b = sample_item(
            "P02",
            "family",
            "watch-audio",
            "social",
            11 * 3600 + 2100,
            12 * 3600,
            vec!["Maya"],
            "Continued catch-up",
        );
        b.location_hints = vec!["near Denver, Colorado".to_owned()];
        let jitter_groups = split_experience_by_d2_gap_and_shift(&[a.clone(), b]);
        assert_eq!(jitter_groups.len(), 1);

        let mut c = sample_item(
            "P03",
            "family",
            "watch-audio",
            "social",
            11 * 3600 + 2100,
            12 * 3600,
            vec!["Maya"],
            "Afternoon talk at library",
        );
        c.location_hints = vec!["at Civic Library".to_owned()];
        let venue_groups = split_experience_by_d2_gap_and_shift(&[a, c]);
        assert_eq!(venue_groups.len(), 2);

        let mut d1 = sample_item(
            "P04",
            "family",
            "watch-audio",
            "social",
            9 * 3600,
            9 * 3600 + 1800,
            vec!["Maya"],
            "Morning drive prep",
        );
        d1.location_hints = vec!["near Denver, Colorado".to_owned()];
        let mut d2 = sample_item(
            "P05",
            "family",
            "watch-audio",
            "social",
            10 * 3600 + 2100,
            11 * 3600,
            vec!["Maya"],
            "Mountain arrival",
        );
        d2.location_hints = vec!["near Breckenridge, Colorado".to_owned()];
        let town_groups = split_experience_by_d2_gap_and_shift(&[d1, d2]);
        assert_eq!(town_groups.len(), 2);
    }

    // ---- An all-empty Stage 1A replaces the day's untouched automatic rows.

    const EMPTY_DAY: &str = "20260304";

    #[test]
    fn a_title_taken_from_a_description_ends_where_a_phrase_does() {
        let title = |description: &str| {
            let item = sample_item(
                "PE01",
                "personal",
                "watch-audio",
                "social",
                12 * 3600,
                13 * 3600,
                vec![],
                description,
            );
            derive_split_title_hint(&[item], "fallback")
        };
        for (description, expected) in [
            // The first sentence, whole when it fits.
            (
                "Planned the spring garden with Maya over a long lunch. Then walked home.",
                "Planned the spring garden with Maya over a long lunch",
            ),
            // A period in a number, a time or a name doesn't end it.
            (
                "Met Dr. Rosa T. Alvarez at 4.30 p.m. to go over the plan. She agreed.",
                "Met Dr. Rosa T. Alvarez at 4.30 p.m. to go over the plan",
            ),
            // A longer one ends at its last comma that fits.
            (
                "Walked the harbor with Maya and her sister, stopping for coffee and photos along the old pier.",
                "Walked the harbor with Maya and her sister",
            ),
            // An opening of a word or two isn't a title, and neither is a stop on "with the".
            (
                "On Friday, compared two kitchen layouts and the drawers with the installer from the shop",
                "On Friday, compared two kitchen layouts and the drawers…",
            ),
            ("  ", "fallback"),
        ] {
            let got = title(description);
            assert_eq!(got, expected, "{description}");
            assert!(got.chars().count() <= 72, "{got}");
        }
    }

    fn empty_day_ref(id: &str) -> ActivityRef {
        ActivityRef {
            day: EMPTY_DAY.to_owned(),
            stream: "watch".to_owned(),
            id: id.to_owned(),
            facet: None,
        }
    }

    /// `personal`: an untouched automatic whole day and a hidden one.
    /// `work`: an untouched automatic one.
    fn empty_day_journal() -> (tempfile::TempDir, String, String, String) {
        let dir = tempfile::tempdir().unwrap();
        for (slug, title) in [("personal", "Personal"), ("work", "Work")] {
            solstone_core_facets::create_facet(dir.path(), slug, title, "", "", "", None).unwrap();
        }
        let upsert = |facet: &str, ids: &[&str], start: &str, end: &str| {
            solstone_core_facets::upsert_detected_experience(
                dir.path(),
                facet,
                EMPTY_DAY,
                None,
                "Detected",
                None,
                ids.iter().map(|id| empty_day_ref(id)).collect(),
                start,
                end,
                "2026-03-04T23:00:00Z",
            )
            .unwrap()
            .unwrap()
            .id
        };
        let blob = upsert(
            "personal",
            &["a1", "a2", "a3", "a4"],
            "2026-03-04T08:00:00",
            "2026-03-04T22:00:00",
        );
        let hidden = upsert(
            "personal",
            &["h1"],
            "2026-03-04T23:00:00",
            "2026-03-04T23:30:00",
        );
        solstone_core_facets::set_experience_hidden(
            dir.path(),
            "personal",
            EMPTY_DAY,
            &hidden,
            true,
            "owner",
            None,
            "2026-03-04T23:40:00Z",
        )
        .unwrap();
        let work = upsert(
            "work",
            &["w1"],
            "2026-03-04T09:00:00",
            "2026-03-04T10:00:00",
        );
        (dir, blob, hidden, work)
    }

    fn desk_work() -> DetectedCandidate {
        DetectedCandidate {
            cand_id: "C1".to_owned(),
            primary_facet: "personal".to_owned(),
            anchor_day: EMPTY_DAY.to_owned(),
            topic_anchor: "desk work".to_owned(),
            title_hint: "Desk work".to_owned(),
            category: "solo_milestone".to_owned(),
            extends_experience_id: None,
            started_at: "2026-03-04T08:00:00".to_owned(),
            ended_at: "2026-03-04T09:00:00".to_owned(),
            activities: vec![empty_day_ref("a1")],
            handles: vec!["PE01".to_owned()],
            items: Vec::new(),
        }
    }

    fn write_stage1a_file(journal: &Path, facet: &str, candidates: Vec<DetectedCandidate>) {
        let path = stage1a_candidate_path(journal, EMPTY_DAY, facet).unwrap();
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let file = Stage1ACandidateFile {
            version: 1,
            day: EMPTY_DAY.to_owned(),
            facet: facet.to_owned(),
            candidates,
        };
        fs::write(path, serde_json::to_vec(&file).unwrap()).unwrap();
    }

    fn row_ids(journal: &Path, facet: &str) -> BTreeSet<String> {
        solstone_core_facets::load_experiences(journal, facet, EMPTY_DAY, true)
            .unwrap()
            .into_iter()
            .map(|row| row.id)
            .collect()
    }

    fn experience_bytes(journal: &Path) -> Vec<Vec<u8>> {
        ["personal", "work"]
            .iter()
            .map(|facet| {
                fs::read(journal.join(format!("facets/{facet}/experiences/{EMPTY_DAY}.jsonl")))
                    .unwrap()
            })
            .collect()
    }

    fn stage1b_talent() -> PreparedTalent {
        PreparedTalent::new(
            "experiences_detect".into(),
            json!({"day": EMPTY_DAY}).as_object().unwrap().clone(),
        )
    }

    fn build_on(journal: &Path) -> Result<PrePostState, RuntimeOutcome> {
        let context = ExecutionContext {
            journal: journal.to_path_buf(),
        };
        build_stage1b(&mut stage1b_talent(), &context)
    }

    fn publish(journal: &Path, plan: CommitPlan) {
        let context = ExecutionContext {
            journal: journal.to_path_buf(),
        };
        crate::writers::apply(plan, &context).unwrap();
    }

    #[test]
    fn an_all_empty_stage1a_replaces_untouched_rows_only_when_published() {
        let (dir, blob, hidden, work) = empty_day_journal();
        write_stage1a_file(dir.path(), "personal", Vec::new());
        let before = experience_bytes(dir.path());

        // Building the packet decides nothing and writes nothing.
        let state = build_on(dir.path()).expect("an examined empty facet is a result");
        assert_eq!(experience_bytes(dir.path()), before);

        // No Generate call: the empty result is published as Stage 1B's commit.
        assert_eq!(
            unavailable_before_generate_stage1b(&state),
            Some("no_candidates")
        );
        let plan = unavailable_commit_stage1b("no_candidates", &stage1b_talent(), &state).unwrap();
        publish(dir.path(), plan);

        // Only the examined facet changes, and only its untouched row goes.
        assert!(!row_ids(dir.path(), "personal").contains(&blob));
        assert!(row_ids(dir.path(), "personal").contains(&hidden));
        assert_eq!(row_ids(dir.path(), "work"), BTreeSet::from([work]));
    }

    /// The day's unit publishes the empty result itself, with no Generate
    /// call, and the result it accepts is one coverage keeps.
    #[cfg(unix)]
    #[test]
    fn an_all_empty_day_published_by_its_unit_is_kept_without_a_model_call() {
        use solstone_core_journal_io::{
            DailyUnitIdentity, DailyUnitRecord, DailyUnitStatus, load_daily_unit_record,
            save_daily_unit_record,
        };
        let (dir, blob, ..) = empty_day_journal();
        write_stage1a_file(dir.path(), "personal", Vec::new());
        let context = ExecutionContext {
            journal: dir.path().to_path_buf(),
        };
        let prepared = PreparedTalent::new(
            "experiences_detect".into(),
            json!({
                "day": EMPTY_DAY, "type": "generate", "max_output_tokens": 1024,
                "prompt": "detect", "model": "test-model", "provider": "test",
                "hook": {"pre": "experiences_detect", "post": "experiences_detect"},
            })
            .as_object()
            .unwrap()
            .clone(),
        );
        let packet = crate::daily_prepare::freeze(prepared, &context).unwrap();
        let identity = DailyUnitIdentity::new(EMPTY_DAY, "experiences_detect", None);
        let mut record = DailyUnitRecord::new(identity.clone(), "E", "C");
        record.lock_token = Some("attempt".into());
        record.packet_digest = Some(crate::daily_prepare::packet_digest(&packet));
        record.frozen_packet = Some(packet);
        save_daily_unit_record(dir.path(), &record).unwrap();

        let outcome = crate::daily_execution::execute(
            json!({"name": "experiences_detect", "day": EMPTY_DAY, "lock_token": "attempt"})
                .as_object()
                .unwrap()
                .clone(),
            &context,
            &solstone_core_generate::OneShotClient::at_path(dir.path().join("no-model")),
            &mut Vec::new(),
        );
        assert!(
            matches!(
                outcome,
                RuntimeOutcome::Finished {
                    disposition: crate::contract::CommitDisposition::CommittedNoOutput,
                    ..
                }
            ),
            "{outcome:?}"
        );
        assert!(!row_ids(dir.path(), "personal").contains(&blob));

        let saved = load_daily_unit_record(dir.path(), &identity)
            .unwrap()
            .unwrap();
        assert_eq!(saved.status, DailyUnitStatus::CommittedNoOutput);
        assert!(
            saved
                .receipts
                .iter()
                .any(|receipt| receipt["kind"] == "owner_action")
        );
        // Coverage and the unit's own skip both keep a result through this.
        assert!(saved.is_reusable_for("E", "C"));
    }

    #[test]
    fn with_no_stage1a_result_the_day_stage_still_skips() {
        let (dir, ..) = empty_day_journal();
        let before = experience_bytes(dir.path());
        assert!(matches!(
            build_on(dir.path()),
            Err(RuntimeOutcome::Skipped { ref reason, .. }) if reason == "no_candidates"
        ));
        assert_eq!(experience_bytes(dir.path()), before);
    }

    #[test]
    fn empty_stage1a_and_an_all_rejecting_stage1b_leave_the_same_rows() {
        let (empty, ..) = empty_day_journal();
        write_stage1a_file(empty.path(), "personal", Vec::new());
        let state = build_on(empty.path()).unwrap();
        let plan = unavailable_commit_stage1b("no_candidates", &stage1b_talent(), &state).unwrap();
        publish(empty.path(), plan);

        let (rejected, ..) = empty_day_journal();
        write_stage1a_file(rejected.path(), "personal", vec![desk_work()]);
        let state = build_on(rejected.path()).unwrap();
        assert_eq!(unavailable_before_generate_stage1b(&state), None);
        let PrePostState::ExperiencesDetect(st) = &state else {
            panic!("Stage 1B state")
        };
        let cand_id = st.candidates[0].cand_id.clone();
        let verdicts =
            json!({"verdicts": [{"cand_id": cand_id, "decision": "drop_routine_or_trivial"}]});
        let plan = commit_stage1b(ParsedOutput::Json(verdicts), &stage1b_talent(), &state).unwrap();
        publish(rejected.path(), plan);

        for facet in ["personal", "work"] {
            assert_eq!(
                row_ids(empty.path(), facet),
                row_ids(rejected.path(), facet)
            );
        }
    }

    /// Each way `work`'s candidate file can be there and hold no result for the day.
    fn damaged_files() -> Vec<(&'static str, Vec<u8>)> {
        let file = |day: &str, facet: &str| {
            serde_json::to_vec(&serialize_stage1a_file(day, facet, Vec::new())).unwrap()
        };
        let mut cut_short = file(EMPTY_DAY, "work");
        cut_short.truncate(cut_short.len() / 2);
        vec![
            ("not JSON", b"candidates".to_vec()),
            ("cut short", cut_short),
            ("another day", file("20260305", "work")),
            ("another facet", file(EMPTY_DAY, "personal")),
        ]
    }

    fn damage_work_file(journal: &Path, bytes: &[u8]) {
        let path = stage1a_candidate_path(journal, EMPTY_DAY, "work").unwrap();
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }

    fn work_bytes(journal: &Path) -> Vec<u8> {
        fs::read(journal.join(format!("facets/work/experiences/{EMPTY_DAY}.jsonl"))).unwrap()
    }

    #[test]
    fn a_damaged_candidate_file_replaces_nothing_and_a_valid_empty_one_still_does() {
        let mut wrong = Vec::new();
        let mut check = |case: &str, damage: &dyn Fn(&Path)| {
            let (dir, blob, hidden, _) = empty_day_journal();
            write_stage1a_file(dir.path(), "personal", Vec::new());
            damage(dir.path());
            let before = work_bytes(dir.path());
            let state = build_on(dir.path()).unwrap();
            let PrePostState::ExperiencesDetect(st) = &state else {
                panic!("Stage 1B state")
            };
            if st.examined_facets != ["personal"] {
                wrong.push(format!("{case}: examined {:?}", st.examined_facets));
            }
            let plan =
                unavailable_commit_stage1b("no_candidates", &stage1b_talent(), &state).unwrap();
            publish(dir.path(), plan);
            if work_bytes(dir.path()) != before {
                wrong.push(format!("{case}: work's experiences changed"));
            }
            if row_ids(dir.path(), "personal") != BTreeSet::from([hidden]) {
                wrong.push(format!("{case}: personal still holds {blob}"));
            }
        };
        for (case, bytes) in damaged_files() {
            check(case, &|journal| damage_work_file(journal, &bytes));
        }
        check("a folder", &|journal| {
            fs::create_dir_all(stage1a_candidate_path(journal, EMPTY_DAY, "work").unwrap()).unwrap()
        });
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    #[test]
    fn a_damaged_candidate_file_alone_leaves_the_day_as_it_was() {
        let mut wrong = Vec::new();
        for (case, bytes) in damaged_files() {
            let (dir, ..) = empty_day_journal();
            damage_work_file(dir.path(), &bytes);
            let before = experience_bytes(dir.path());
            let skipped = matches!(
                build_on(dir.path()),
                Err(RuntimeOutcome::Skipped { ref reason, .. }) if reason == "no_candidates"
            );
            if !skipped || experience_bytes(dir.path()) != before {
                wrong.push(case);
            }
        }
        assert!(wrong.is_empty(), "{wrong:?}");
    }

    #[test]
    fn a_damaged_candidate_file_does_not_hold_back_what_another_facet_found() {
        let (dir, blob, hidden, _) = empty_day_journal();
        write_stage1a_file(dir.path(), "personal", vec![desk_work()]);
        damage_work_file(dir.path(), b"candidates");
        let before = work_bytes(dir.path());
        let state = build_on(dir.path()).unwrap();
        let keep_all = ParsedOutput::Json(json!({"verdicts": []}));
        publish(
            dir.path(),
            commit_stage1b(keep_all, &stage1b_talent(), &state).unwrap(),
        );

        let rows = solstone_core_facets::load_experiences(dir.path(), "personal", EMPTY_DAY, true)
            .unwrap();
        assert!(rows.iter().all(|row| row.id != blob), "{rows:?}");
        let found: Vec<_> = rows.iter().filter(|row| row.id != hidden).collect();
        assert_eq!(found.len(), 1, "{rows:?}");
        assert_eq!(found[0].activities, vec![empty_day_ref("a1")]);
        assert_eq!(work_bytes(dir.path()), before);
    }

    /// An earlier version saved `work` as examined over a damaged file. Its unit picks up
    /// that saved work without looking again, because the file's bytes haven't changed.
    fn resume_saved(
        bytes: &[u8],
        save: fn(&mut solstone_core_journal_io::DailyUnitRecord),
    ) -> Result<(), String> {
        use solstone_core_journal_io::{
            DailyUnitIdentity, DailyUnitRecord, DailyUnitStatus, load_daily_unit_record,
            save_daily_unit_record,
        };
        let (dir, _, hidden, _) = empty_day_journal();
        write_stage1a_file(dir.path(), "personal", Vec::new());
        damage_work_file(dir.path(), bytes);
        let before = work_bytes(dir.path());
        let context = ExecutionContext {
            journal: dir.path().to_path_buf(),
        };
        let prepared = PreparedTalent::new(
            "experiences_detect".into(),
            json!({
                "day": EMPTY_DAY, "type": "generate", "max_output_tokens": 1024,
                "prompt": "detect", "model": "test-model", "provider": "test",
                "hook": {"pre": "experiences_detect", "post": "experiences_detect"},
            })
            .as_object()
            .unwrap()
            .clone(),
        );
        let mut packet = crate::daily_prepare::freeze(prepared, &context).unwrap();
        packet["state"]["ExperiencesDetect"]["examined_facets"] = json!(["personal", "work"]);
        let identity = DailyUnitIdentity::new(EMPTY_DAY, "experiences_detect", None);
        let mut record = DailyUnitRecord::new(identity.clone(), "E", "C");
        record.lock_token = Some("attempt".into());
        record.packet_digest = Some(crate::daily_prepare::packet_digest(&packet));
        record.frozen_packet = Some(packet);
        save(&mut record);
        save_daily_unit_record(dir.path(), &record).unwrap();

        let outcome = crate::daily_execution::execute_with_paths(
            json!({"name": "experiences_detect", "day": EMPTY_DAY, "lock_token": "attempt"})
                .as_object()
                .unwrap()
                .clone(),
            &context,
            &|_: &solstone_core_generate::GenerateRequest| panic!("no model call is owed"),
            &mut Vec::new(),
            None,
            &solstone_core_generate::Cancellation::never(),
        );
        let saved = load_daily_unit_record(dir.path(), &identity)
            .unwrap()
            .unwrap();
        if saved.status != DailyUnitStatus::CommittedNoOutput {
            return Err(format!("ended {:?}: {outcome:?}", saved.status));
        }
        if work_bytes(dir.path()) != before {
            return Err("work's experiences changed".to_owned());
        }
        if row_ids(dir.path(), "personal") != BTreeSet::from([hidden]) {
            return Err("personal wasn't replaced".to_owned());
        }
        Ok(())
    }

    #[test]
    fn a_saved_input_that_lists_a_damaged_facet_replaces_only_the_valid_one() {
        for (case, bytes) in damaged_files() {
            assert_eq!(resume_saved(&bytes, |_| {}), Ok(()), "{case}");
        }
    }

    #[test]
    fn a_saved_plan_that_lists_a_damaged_facet_replaces_only_the_valid_one() {
        for (case, bytes) in damaged_files() {
            let resumed = resume_saved(&bytes, |record| {
                record.generated_result = Some(json!({"response": ""}));
                record.action_plan = Some(json!({
                    "no_output": true,
                    "actions": [{
                        "owner": "experiences_commit",
                        "day": EMPTY_DAY,
                        "examined_facets": ["personal", "work"],
                        "experiences": [],
                    }],
                }));
            });
            assert_eq!(resumed, Ok(()), "{case}");
        }
    }

    #[test]
    fn detect_packets_render_not_configured_when_owner_name_is_empty() {
        let mut facets = BTreeMap::new();
        facets.insert(
            "personal".to_owned(),
            crate::experiences::ActiveFacetInfo {
                slug: "personal".to_owned(),
                id: "personal".to_owned(),
                description: "Personal life".to_owned(),
            },
        );
        let item = PoolItem {
            handle: "PE01".to_owned(),
            day: "20261214".to_owned(),
            is_prev_evening: false,
            facet: "personal".to_owned(),
            stream: "notes".to_owned(),
            id: "a1".to_owned(),
            activity: "notes".to_owned(),
            start_s: 36000,
            end_s: 37800,
            start_hm: "10:00".to_owned(),
            end_hm: "10:30".to_owned(),
            duration_min: 30,
            segments: vec!["20261214/notes/100000_0".to_owned()],
            has_story: true,
            has_media: false,
            playback: None,
            cross_facet_twins: vec![],
            people: vec![],
            corroborated_entity_ids: vec![],
            has_unnamed_voice_attendees: false,
            location_hints: vec![],
            topics: vec![],
            description: "Morning notes".to_owned(),
            summary: "Wrote morning notes.".to_owned(),
        };
        let pool = DayPool {
            day: "20261214".to_owned(),
            prev_day: "20261213".to_owned(),
            owner: super::super::prefilter::OwnerIdentity {
                full_name: String::new(),
                preferred: String::new(),
                entity_id: String::new(),
                aliases: vec![],
            },
            facets,
            facet_prefixes: BTreeMap::new(),
            items: vec![item.clone()],
            excluded_keys: BTreeSet::new(),
            open_prev_experiences: vec![],
        };
        let (p1, _) =
            render_stage1a_facet_digest(&pool, "personal", &[], 4096, 512).expect("stage1a digest");
        assert!(p1.contains("Owner: (not configured)"), "{p1}");
        assert!(!p1.contains("Owner:  ()"), "{p1}");

        let mut cands = vec![DetectedCandidate {
            cand_id: "C1".to_owned(),
            primary_facet: "personal".to_owned(),
            anchor_day: "20261214".to_owned(),
            topic_anchor: "morning notes".to_owned(),
            title_hint: "Morning notes".to_owned(),
            category: "solo_milestone".to_owned(),
            extends_experience_id: None,
            started_at: "2026-12-14T10:00:00".to_owned(),
            ended_at: "2026-12-14T10:30:00".to_owned(),
            activities: vec![],
            handles: vec!["PE01".to_owned()],
            items: vec![item],
        }];
        let p2 = render_stage1b_arbitration_packet(&pool, &mut cands, 4096, 512);
        assert!(p2.contains("Owner: (not configured)"), "{p2}");
        assert!(!p2.contains("Owner:  ()"), "{p2}");
    }
}

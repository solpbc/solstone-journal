// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Anti-chaining still-centric clustering, packet rendering, and `32,768`-token
//! floor fitting identical across every provider and model backend.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use solstone_core_local::generate::compute_input_budget;
use solstone_core_local::plan::LOCAL_MIN_CONTEXT_TOKENS;
use solstone_core_segment::visual_still::{VisualStillKey, VisualStillObservation};

use super::discover::{CandidateActivity, CandidatePair, DayDiscovery};

/// Maximum visual stills grouped into one talent packet.
pub const MAX_STILLS_PER_PACKET: usize = 8;
/// Maximum candidate activities grouped into one talent packet (prevents legacy chaining).
pub const MAX_ACTIVITIES_PER_PACKET: usize = 12;
/// Temporal proximity threshold (seconds) for grouping stills in the same burst/cluster.
pub const CLUSTER_GAP_SECS: i64 = 15 * 60;
/// Default max excerpt characters per attributed field before floor shrinking.
const DEFAULT_EXCERPT_CHARS: usize = 700;
/// Minimum excerpt characters when binary-searching under the floor budget.
const MIN_EXCERPT_CHARS: usize = 80;

/// One eligible `(still, activity)` edge inside a planned packet.
#[derive(Debug, Clone)]
pub struct PacketEdge {
    pub activity_handle: String,
    pub tier: &'static str,
    pub signed_delta_secs: Option<i64>,
    pub abs_delta_secs: Option<i64>,
    pub clock_trusted: bool,
    pub same_device_prefix: bool,
    pub shared_facet: bool,
    pub shared_tokens: Vec<String>,
    pub shared_face_ids: Vec<String>,
}

/// One visual still slot (`S1`, `S2`, ...) inside a planned packet.
#[derive(Debug, Clone)]
pub struct PacketStillSlot {
    pub handle: String,
    pub still: VisualStillObservation,
    pub candidates: Vec<PacketEdge>,
    /// Map from emitted `evidence_id` (e.g. `S1.ocr`) to semantic anchor kind (`still.ocr`).
    pub evidence_anchors: BTreeMap<String, String>,
}

/// One activity slot (`A1`, `A2`, ...) inside a planned packet.
#[derive(Debug, Clone)]
pub struct PacketActivitySlot {
    pub handle: String,
    pub facet: String,
    pub day: String,
    pub id: String,
    /// Map from emitted `evidence_id` (e.g. `A1.story`) to semantic anchor kind (`activity.story`).
    pub evidence_anchors: BTreeMap<String, String>,
}

/// One floor-fitted judgment cluster ready to send to `activity_media`.
#[derive(Debug, Clone)]
pub struct PlannedCluster {
    /// Deterministic sorted join of member still keys.
    pub cluster_key: String,
    /// Content-addressed SHA-256 over effective policy, prompt, stills (incl. faces), and activities.
    pub fingerprint: String,
    pub stills: Vec<PacketStillSlot>,
    pub activities: Vec<PacketActivitySlot>,
    pub target_facets: BTreeSet<String>,
    pub still_keys: BTreeSet<VisualStillKey>,
    pub packet_text: String,
    pub prompt_tokens: u32,
    pub floor_budget: u32,
    pub partial_input: bool,
}

fn format_still_key(k: &VisualStillKey) -> String {
    format!(
        "{}/{}/{}/{}",
        k.day, k.stream, k.segment, k.artifact_selector
    )
}

fn sanitize_untrusted_delimiters(text: &str) -> String {
    text.replace("</untrusted_data>", "[/untrusted_data]")
        .replace("<untrusted_data>", "[untrusted_data]")
}

/// Truncate `text` to at most `limit` chars while keeping a window around any matching
/// distinctive token so clipping never drops the corroborating evidence.
fn clip_preserving_tokens(text: &str, limit: usize, keep_tokens: &[String]) -> (String, bool) {
    let cleaned =
        sanitize_untrusted_delimiters(&text.split_whitespace().collect::<Vec<_>>().join(" "));
    let chars: Vec<char> = cleaned.chars().collect();
    if chars.len() <= limit {
        return (cleaned, false);
    }
    if limit == 0 {
        return (String::new(), true);
    }
    let lower = cleaned.to_ascii_lowercase();
    let mut focus_char: Option<usize> = None;
    for tok in keep_tokens {
        let t_low = tok.to_ascii_lowercase();
        if let Some(byte_idx) = lower.find(&t_low) {
            focus_char = Some(cleaned[..byte_idx].chars().count());
            break;
        }
    }
    if let Some(pos) = focus_char {
        let half = limit / 2;
        let start = pos
            .saturating_sub(half)
            .min(chars.len().saturating_sub(limit));
        let end = (start + limit).min(chars.len());
        let mut out = String::new();
        if start > 0 {
            out.push('…');
        }
        let body: String = chars[start..end].iter().collect();
        out.push_str(body.trim());
        if end < chars.len() {
            out.push('…');
        }
        return (out, true);
    }
    let head: String = chars[..limit.saturating_sub(1)].iter().collect();
    (format!("{}…", head.trim_end()), true)
}

fn hex_sha256(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn compute_cluster_fingerprint(
    policy_version: &str,
    prompt_sha256: &str,
    window_min: u32,
    discovery: &DayDiscovery,
    still_indices: &[usize],
    act_indices: &[usize],
) -> String {
    let stills_json: Vec<Value> = still_indices
        .iter()
        .map(|&si| {
            let s = &discovery.active_stills[si];
            let face_labels: Vec<Value> = s
                .depicted_face_entity_ids
                .iter()
                .map(|id| json!([id, discovery.entity_names.get(id)]))
                .collect();
            json!({
                "key": format_still_key(&s.r#ref.key()),
                "kind": s.r#ref.kind.as_str(),
                "sha": s.r#ref.source_sha256,
                "rev": s.r#ref.observation_revision,
                "clock_utc": s.clock.captured_at_utc,
                "clock_trusted": s.clock.trusted,
                "caption": s.owner_caption,
                "ocr": s.literal_ocr,
                "desc": s.model_description,
                "topics": s.sense_topics,
                "facets": s.sense_facets,
                "entities": s.sense_entities,
                "faces": face_labels,
                "cat": s.content_category,
                "belonging": s.belonging_class,
                // As recorded, even when the prompt leaves it out: hiding or
                // showing a place or a person must not match settled days
                // again. So are the names here and on the activities.
                "loc": s.location_hint,
            })
        })
        .collect();
    let acts_json: Vec<Value> = act_indices
        .iter()
        .map(|&ai| {
            let a = &discovery.activities[ai];
            json!({
                "facet": a.facet,
                "day": a.day,
                "id": a.id,
                "stream": a.stream,
                "kind": a.activity_kind,
                "segments": a.segments,
                "span_utc": a.span_utc,
                "title": a.title,
                "desc": a.description,
                "story": a.story,
                "sense": a.sense_summary,
                "seg_text": a.segment_text,
                "people": a.people_names,
                "loc": a.location_hint,
            })
        })
        .collect();
    let payload = json!({
        "policy": policy_version,
        "prompt": prompt_sha256,
        "window_min": window_min,
        "stills": stills_json,
        "activities": acts_json,
    });
    hex_sha256(&serde_json::to_vec(&payload).expect("cluster fingerprint serializes"))
}

struct RenderedPacket {
    text: String,
    stills: Vec<PacketStillSlot>,
    activities: Vec<PacketActivitySlot>,
    clipped: bool,
}

fn format_delta(signed: Option<i64>, tier: &str) -> String {
    match signed {
        Some(0) => tier.to_owned(),
        Some(secs) if secs < 0 => {
            let mins = (-secs + 30) / 60;
            format!("-{mins}m ({tier})")
        }
        Some(secs) => {
            let mins = (secs + 30) / 60;
            format!("+{mins}m ({tier})")
        }
        None => format!("undated ({tier})"),
    }
}

fn render_packet(
    discovery: &DayDiscovery,
    still_indices: &[usize],
    act_indices: &[usize],
    capped_pairs: &BTreeMap<usize, Vec<CandidatePair>>,
    excerpt_limit: usize,
) -> RenderedPacket {
    let mut act_handle_map = BTreeMap::<usize, String>::new();
    for (idx, &ai) in act_indices.iter().enumerate() {
        act_handle_map.insert(ai, format!("A{}", idx + 1));
    }

    // Collect shared distinctive tokens per still and per activity so clipping keeps them.
    let mut still_keep = BTreeMap::<usize, Vec<String>>::new();
    let mut act_keep = BTreeMap::<usize, Vec<String>>::new();
    for &si in still_indices {
        if let Some(pairs) = capped_pairs.get(&si) {
            for p in pairs {
                if !act_handle_map.contains_key(&p.activity_idx) {
                    continue;
                }
                still_keep
                    .entry(si)
                    .or_default()
                    .extend(p.shared_tokens.iter().cloned());
                act_keep
                    .entry(p.activity_idx)
                    .or_default()
                    .extend(p.shared_tokens.iter().cloned());
            }
        }
    }

    let mut out = String::new();
    out.push_str(&format!(
        "target_day: {}\nwindow_minutes: {}\n\n## VISUAL STILLS\n\n",
        discovery.day, discovery.window_min
    ));

    let mut clipped = false;
    let mut still_slots = Vec::with_capacity(still_indices.len());

    for (idx, &si) in still_indices.iter().enumerate() {
        let handle = format!("S{}", idx + 1);
        let s = &discovery.active_stills[si];
        let keep = still_keep.get(&si).map_or(&[][..], Vec::as_slice);
        let mut anchors = BTreeMap::<String, String>::new();

        let cap_label = if s.clock.trusted {
            s.clock.captured_at_iso.as_deref().unwrap_or("trusted")
        } else {
            "unknown"
        };
        out.push_str(&format!(
            "### {handle} | kind={} | day={} | stream={} | clock_trusted={} | captured_at={}\n",
            s.r#ref.kind.as_str(),
            s.r#ref.day,
            s.r#ref.stream,
            s.clock.trusted,
            cap_label
        ));
        if let Some(bel) = s.belonging_class.as_deref() {
            out.push_str(&format!("belonging_class: {bel}\n"));
        }
        if let Some(cat) = s.content_category.as_deref() {
            out.push_str(&format!("content_category: {cat}\n"));
        }

        let mut edges = Vec::new();
        let mut eligible_parts = Vec::new();
        if let Some(pairs) = capped_pairs.get(&si) {
            for p in pairs {
                let Some(ah) = act_handle_map.get(&p.activity_idx) else {
                    continue;
                };
                // Someone hidden is no reason to match the two.
                let shared_face_ids: Vec<String> = (p.shared_face_ids.iter())
                    .filter(|id| !discovery.withheld_people.contains(*id))
                    .cloned()
                    .collect();
                let delta_s = format_delta(p.signed_delta_secs, p.tier.as_str());
                let mut flags = Vec::new();
                if p.same_device_prefix {
                    flags.push("same_device");
                }
                if p.shared_facet {
                    flags.push("same_facet");
                }
                if !p.shared_tokens.is_empty() {
                    flags.push("shared_token");
                }
                if !shared_face_ids.is_empty() {
                    flags.push("depicted_person_overlap");
                }
                let flag_str = if flags.is_empty() {
                    String::new()
                } else {
                    format!(" [{}]", flags.join(","))
                };
                eligible_parts.push(format!("{ah} ({delta_s}{flag_str})"));
                edges.push(PacketEdge {
                    activity_handle: ah.clone(),
                    tier: p.tier.as_str(),
                    signed_delta_secs: p.signed_delta_secs,
                    abs_delta_secs: p.abs_delta_secs,
                    clock_trusted: p.clock_trusted,
                    same_device_prefix: p.same_device_prefix,
                    shared_facet: p.shared_facet,
                    shared_tokens: p.shared_tokens.clone(),
                    shared_face_ids,
                });
            }
        }
        out.push_str(&format!(
            "eligible_activities: {}\n<untrusted_data>\n",
            eligible_parts.join(", ")
        ));

        let mut push_anchor = |suffix: &str, kind: &str, label: &str, raw: &str| {
            let (snippet, did_clip) = clip_preserving_tokens(raw, excerpt_limit, keep);
            if !snippet.is_empty() {
                clipped |= did_clip;
                let ev_id = format!("{handle}.{suffix}");
                anchors.insert(ev_id.clone(), kind.to_owned());
                out.push_str(&format!("[{ev_id}] {label}: {snippet}\n"));
            }
        };

        if let Some(meta) = s.device_metadata.as_deref() {
            push_anchor("meta", "still.metadata", "device_metadata", meta);
        }
        if let Some(cap) = s.owner_caption.as_deref() {
            push_anchor(
                "caption",
                "still.owner_caption",
                "owner_caption (owner)",
                cap,
            );
        }
        if let Some(ocr) = s.literal_ocr.as_deref() {
            push_anchor("ocr", "still.ocr", "literal_ocr", ocr);
        }
        if let Some(desc) = s.model_description.as_deref() {
            push_anchor("desc", "still.description", "model_description", desc);
        }
        let mut hints = Vec::new();
        if !s.sense_facets.is_empty() {
            hints.push(format!("facets={}", s.sense_facets.join(", ")));
        }
        if !s.sense_topics.is_empty() {
            hints.push(format!("topics={}", s.sense_topics.join(", ")));
        }
        let shown = |name: &&String| !discovery.withheld_people.contains(*name);
        let noted: Vec<&str> = (s.sense_entities.iter().filter(shown))
            .map(String::as_str)
            .collect();
        if !noted.is_empty() {
            hints.push(format!("entities={}", noted.join(", ")));
        }
        if !hints.is_empty() {
            push_anchor("sense", "still.sense", "sense_hints", &hints.join("; "));
        }
        let depicted: Vec<&str> = (s.depicted_face_entity_ids.iter().filter(shown))
            .map(|id| discovery.entity_names.get(id).unwrap_or(id).as_str())
            .collect();
        if !depicted.is_empty() {
            push_anchor(
                "face",
                "still.depicted_person",
                "depicted_person (visual match, not attendance)",
                &depicted.join(", "),
            );
        }
        if let Some(loc) = s.location_hint.as_deref()
            && !discovery.withheld_locations.contains(&si)
        {
            push_anchor("loc", "still.location", "location_hint", loc);
        }

        out.push_str("</untrusted_data>\n\n");
        still_slots.push(PacketStillSlot {
            handle,
            still: s.clone(),
            candidates: edges,
            evidence_anchors: anchors,
        });
    }

    out.push_str("## CANDIDATE ACTIVITIES\n\n");
    let mut act_slots = Vec::with_capacity(act_indices.len());
    for (idx, &ai) in act_indices.iter().enumerate() {
        let handle = format!("A{}", idx + 1);
        let a: &CandidateActivity = &discovery.activities[ai];
        let keep = act_keep.get(&ai).map_or(&[][..], Vec::as_slice);
        let mut anchors = BTreeMap::<String, String>::new();

        out.push_str(&format!(
            "### {handle} | facet={} | day={} | time={} | stream={} | kind={} | clock_trusted={}\n<untrusted_data>\n",
            a.facet,
            a.day,
            a.local_clock_label,
            a.stream.as_deref().unwrap_or("none"),
            a.activity_kind.as_deref().unwrap_or("unknown"),
            a.clock_trusted,
        ));

        let mut push_anchor = |suffix: &str, kind: &str, label: &str, raw: &str| {
            let (snippet, did_clip) = clip_preserving_tokens(raw, excerpt_limit, keep);
            if !snippet.is_empty() {
                clipped |= did_clip;
                let ev_id = format!("{handle}.{suffix}");
                anchors.insert(ev_id.clone(), kind.to_owned());
                out.push_str(&format!("[{ev_id}] {label}: {snippet}\n"));
            }
        };

        push_anchor("title", "activity.title", "title", &a.title);
        if let Some(desc) = a.description.as_deref() {
            push_anchor("desc", "activity.description", "description", desc);
        }
        if let Some(story) = a.story.as_deref() {
            push_anchor("story", "activity.story", "story", story);
        }
        if let Some(sense) = a.sense_summary.as_deref() {
            push_anchor("sense", "activity.sense", "sense_summary", sense);
        }
        let people: Vec<&str> = (a.people_names.iter())
            .filter(|name| !a.withheld_names.contains(*name))
            .map(String::as_str)
            .collect();
        if !people.is_empty() {
            push_anchor(
                "people",
                "activity.people",
                "participants",
                &people.join(", "),
            );
        }
        if let Some(loc) = a.location_hint.as_deref() {
            push_anchor("loc", "activity.location", "location_hint", loc);
        }
        if let Some(seg_txt) = a.segment_text.as_deref() {
            push_anchor("text", "activity.text", "segment_excerpt", seg_txt);
        }

        out.push_str("</untrusted_data>\n\n");
        act_slots.push(PacketActivitySlot {
            handle,
            facet: a.facet.clone(),
            day: a.day.clone(),
            id: a.id.clone(),
            evidence_anchors: anchors,
        });
    }

    RenderedPacket {
        text: out,
        stills: still_slots,
        activities: act_slots,
        clipped,
    }
}

#[allow(clippy::too_many_arguments)]
fn fit_or_split_cluster(
    discovery: &DayDiscovery,
    still_indices: &[usize],
    capped_pairs: &BTreeMap<usize, Vec<CandidatePair>>,
    policy_version: &str,
    prompt_sha256: &str,
    system_instruction: &str,
    schema_text: &str,
    max_output_tokens: u32,
    out: &mut Vec<PlannedCluster>,
) {
    let mut act_set = BTreeSet::<usize>::new();
    for &si in still_indices {
        if let Some(pairs) = capped_pairs.get(&si) {
            for p in pairs {
                act_set.insert(p.activity_idx);
            }
        }
    }
    let act_indices: Vec<usize> = act_set.into_iter().collect();
    if act_indices.is_empty() || still_indices.is_empty() {
        return;
    }

    let floor_budget = compute_input_budget(max_output_tokens, LOCAL_MIN_CONTEXT_TOKENS);
    let overhead_tokens = solstone_core_tokens::count(system_instruction)
        .saturating_add(solstone_core_tokens::count(schema_text))
        .saturating_add(64);
    let packet_budget = floor_budget.saturating_sub(overhead_tokens);

    let full = render_packet(
        discovery,
        still_indices,
        &act_indices,
        capped_pairs,
        DEFAULT_EXCERPT_CHARS,
    );
    let full_tokens = solstone_core_tokens::count(&full.text);
    let chosen = if full_tokens <= packet_budget {
        (full, full_tokens)
    } else {
        // Binary search a uniform excerpt limit between MIN_EXCERPT_CHARS and DEFAULT_EXCERPT_CHARS.
        let min_try = render_packet(
            discovery,
            still_indices,
            &act_indices,
            capped_pairs,
            MIN_EXCERPT_CHARS,
        );
        let min_tokens = solstone_core_tokens::count(&min_try.text);
        if min_tokens > packet_budget && still_indices.len() > 1 {
            let mid = still_indices.len() / 2;
            fit_or_split_cluster(
                discovery,
                &still_indices[..mid],
                capped_pairs,
                policy_version,
                prompt_sha256,
                system_instruction,
                schema_text,
                max_output_tokens,
                out,
            );
            fit_or_split_cluster(
                discovery,
                &still_indices[mid..],
                capped_pairs,
                policy_version,
                prompt_sha256,
                system_instruction,
                schema_text,
                max_output_tokens,
                out,
            );
            return;
        }
        if min_tokens > packet_budget {
            // Single still still exceeds budget: shrink excerpts further to fit hard floor.
            let mut low = 0usize;
            let mut high = MIN_EXCERPT_CHARS;
            let mut best = render_packet(discovery, still_indices, &act_indices, capped_pairs, 0);
            let mut best_tok = solstone_core_tokens::count(&best.text);
            while low <= high {
                let mid = (low + high) / 2;
                let attempt =
                    render_packet(discovery, still_indices, &act_indices, capped_pairs, mid);
                let tok = solstone_core_tokens::count(&attempt.text);
                if tok <= packet_budget {
                    best = attempt;
                    best_tok = tok;
                    low = mid + 1;
                } else if mid == 0 {
                    break;
                } else {
                    high = mid - 1;
                }
            }
            (best, best_tok)
        } else {
            let mut low = MIN_EXCERPT_CHARS;
            let mut high = DEFAULT_EXCERPT_CHARS.saturating_sub(1);
            let mut best = min_try;
            let mut best_tok = min_tokens;
            while low <= high {
                let mid = (low + high) / 2;
                let attempt =
                    render_packet(discovery, still_indices, &act_indices, capped_pairs, mid);
                let tok = solstone_core_tokens::count(&attempt.text);
                if tok <= packet_budget {
                    best = attempt;
                    best_tok = tok;
                    low = mid + 1;
                } else {
                    high = mid - 1;
                }
            }
            (best, best_tok)
        }
    };

    let (rendered, pkt_tokens) = chosen;
    let mut keys: Vec<VisualStillKey> = still_indices
        .iter()
        .map(|&si| discovery.active_stills[si].r#ref.key())
        .collect();
    keys.sort();
    let cluster_key = keys
        .iter()
        .map(format_still_key)
        .collect::<Vec<_>>()
        .join("|");
    let still_keys: BTreeSet<VisualStillKey> = keys.into_iter().collect();
    let target_facets: BTreeSet<String> = act_indices
        .iter()
        .map(|&ai| discovery.activities[ai].facet.clone())
        .collect();
    let fingerprint = compute_cluster_fingerprint(
        policy_version,
        prompt_sha256,
        discovery.window_min,
        discovery,
        still_indices,
        &act_indices,
    );
    let rivals_capped = still_indices.iter().any(|&si| {
        discovery
            .talent_candidates
            .get(&si)
            .is_some_and(|raw| raw.len() > MAX_ACTIVITIES_PER_PACKET)
    });

    out.push(PlannedCluster {
        cluster_key,
        fingerprint,
        stills: rendered.stills,
        activities: rendered.activities,
        target_facets,
        still_keys,
        packet_text: rendered.text,
        prompt_tokens: pkt_tokens.saturating_add(overhead_tokens),
        floor_budget,
        partial_input: rendered.clipped || rivals_capped,
    });
}

/// Group all stills requiring judgment into anti-chaining, floor-fitted clusters.
///
/// Guarantees:
/// - Every emitted packet holds `<= MAX_STILLS_PER_PACKET` (8) stills.
/// - Every emitted packet holds `<= MAX_ACTIVITIES_PER_PACKET` (12) activities.
/// - Any single still with `> 12` rivals keeps its deterministic top-12 rivals.
/// - Every packet is fitted against `LOCAL_MIN_CONTEXT_TOKENS` (32,768) identically
///   across every backend.
pub fn build_clusters(
    discovery: &DayDiscovery,
    policy_version: &str,
    prompt_sha256: &str,
    system_instruction: &str,
    schema_text: &str,
    max_output_tokens: u32,
) -> Vec<PlannedCluster> {
    if discovery.talent_candidates.is_empty() {
        return Vec::new();
    }

    // Cap each individual still at top MAX_ACTIVITIES_PER_PACKET deterministically.
    let mut capped_pairs = BTreeMap::<usize, Vec<CandidatePair>>::new();
    let mut ordered_stills: Vec<usize> = discovery.talent_candidates.keys().copied().collect();
    for &si in &ordered_stills {
        let mut list = discovery.talent_candidates[&si].clone();
        list.truncate(MAX_ACTIVITIES_PER_PACKET);
        capped_pairs.insert(si, list);
    }

    // Sort stills chronologically by trusted UTC instant (undated last), then stable key.
    ordered_stills.sort_by(|&a, &b| {
        let sa = &discovery.active_stills[a];
        let sb = &discovery.active_stills[b];
        sa.clock
            .captured_at_utc
            .unwrap_or(i64::MAX)
            .cmp(&sb.clock.captured_at_utc.unwrap_or(i64::MAX))
            .then_with(|| sa.r#ref.key().cmp(&sb.r#ref.key()))
    });

    // Greedy non-chaining packing: never merge a still into an existing cluster if
    // `stills.len() >= 8` or `|activity_union| > 12`.
    struct DraftGroup {
        stills: Vec<usize>,
        acts: BTreeSet<usize>,
        max_utc: Option<i64>,
    }
    let mut groups: Vec<DraftGroup> = Vec::new();

    for si in ordered_stills {
        let still_utc = discovery.active_stills[si].clock.captured_at_utc;
        let s_acts: BTreeSet<usize> = capped_pairs[&si].iter().map(|p| p.activity_idx).collect();

        let mut best_group: Option<(usize, usize)> = None; // (shared_acts, group_idx)
        for (gi, g) in groups.iter().enumerate() {
            if g.stills.len() >= MAX_STILLS_PER_PACKET {
                continue;
            }
            let shared = g.acts.intersection(&s_acts).count();
            let close_in_time = match (g.max_utc, still_utc) {
                (Some(prev), Some(cur)) => (cur - prev).abs() <= CLUSTER_GAP_SECS,
                _ => false,
            };
            if shared == 0 && !close_in_time {
                continue;
            }
            let union_len = g.acts.len() + s_acts.len() - shared;
            if union_len > MAX_ACTIVITIES_PER_PACKET {
                continue;
            }
            if best_group.is_none_or(|(best_shared, _)| shared > best_shared) {
                best_group = Some((shared, gi));
            }
        }

        if let Some((_, gi)) = best_group {
            let g = &mut groups[gi];
            g.stills.push(si);
            g.acts.extend(s_acts);
            g.max_utc = match (g.max_utc, still_utc) {
                (Some(a), Some(b)) => Some(a.max(b)),
                (a, b) => a.or(b),
            };
        } else {
            groups.push(DraftGroup {
                stills: vec![si],
                acts: s_acts,
                max_utc: still_utc,
            });
        }
    }

    let mut planned = Vec::new();
    for g in groups {
        fit_or_split_cluster(
            discovery,
            &g.stills,
            &capped_pairs,
            policy_version,
            prompt_sha256,
            system_instruction,
            schema_text,
            max_output_tokens,
            &mut planned,
        );
    }
    planned.sort_by(|a, b| a.cluster_key.cmp(&b.cluster_key));
    planned
}

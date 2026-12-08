// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Closed Rust validator for `activity_media` talent JSON output.
//!
//! Enforces:
//! - Strict JSON structure (only schema-defined keys, no extra properties).
//! - Allowlisted `still_id` and per-still eligible `activity_id` handles.
//! - Allowlisted `evidence_id` anchors with at least one still-side (`S*.*`)
//!   AND at least one activity-side (`A*.*`) anchor on every link.
//! - Temporal relation bounds (`artifact_shown`/`scene_of_activity` within `±15m`
//!   with trusted clock; `continuation` within `±30m` with trusted clock; distant
//!   or undated stills must use `material_reviewed`).
//! - Deduplication of `(still, activity)` and duplicate `source_sha256` per activity.
//! - Cap of `MAX_AUTO_MEDIA_LINKS_PER_ACTIVITY` (6) automatic links per activity.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;
use solstone_core_facets::{
    ActivityMediaLink, ActivityMediaOrigin, ActivityMediaRelation,
    MAX_AUTO_MEDIA_LINKS_PER_ACTIVITY,
};
use solstone_core_segment::visual_still::VisualStillKey;

use super::cluster::PlannedCluster;

const ARTIFACT_SCENE_MAX_DELTA_SECS: i64 = 15 * 60;
const CONTINUATION_MAX_DELTA_SECS: i64 = 30 * 60;

/// One rejected attachment dropped during closed Rust validation (content-free).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RejectedAttachment {
    pub still_id: String,
    pub activity_id: String,
    pub reason: &'static str,
}

/// Validated, ready-to-commit cluster output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedClusterOutput {
    pub proposed_by_activity: BTreeMap<(String, String), Vec<ActivityMediaLink>>,
    pub rejected: Vec<RejectedAttachment>,
}

fn require_exact_keys(
    obj: &serde_json::Map<String, Value>,
    expected: &[&str],
    context: &str,
) -> Result<(), String> {
    for key in obj.keys() {
        if !expected.contains(&key.as_str()) {
            return Err(format!("{context}: unexpected key `{key}`"));
        }
    }
    for key in expected {
        if !obj.contains_key(*key) {
            return Err(format!("{context}: missing required key `{key}`"));
        }
    }
    Ok(())
}

/// Parse the raw model JSON string strictly against the closed schema and validate
/// every proposed attachment against `cluster`'s packet handles, evidence anchors,
/// and temporal relation bounds.
///
/// Structural schema violations (non-JSON, missing top-level `decisions`, unexpected
/// keys, wrong field types) return `Err(...)` so the run fails cleanly without writing.
/// Semantic violations on individual attachments (out-of-packet IDs, missing dual-side
/// anchors, invalid temporal relation) are dropped and recorded in `rejected`.
pub fn parse_and_validate_cluster_output(
    raw_output: &str,
    cluster: &PlannedCluster,
    policy_version: &str,
    linked_at: &str,
) -> Result<ValidatedClusterOutput, String> {
    let root: Value = serde_json::from_str(raw_output.trim())
        .map_err(|err| format!("activity_media output is not valid JSON: {err}"))?;
    let root_obj = root
        .as_object()
        .ok_or_else(|| "activity_media output must be a JSON object".to_owned())?;
    require_exact_keys(root_obj, &["decisions"], "root")?;
    let decisions = root_obj
        .get("decisions")
        .and_then(Value::as_array)
        .ok_or_else(|| "decisions must be an array".to_owned())?;

    let mut seen_still_ids = BTreeSet::<String>::new();
    let mut seen_pairs = BTreeSet::<(VisualStillKey, String, String)>::new();
    let mut raw_links = Vec::<((String, String), ActivityMediaLink)>::new();
    let mut rejected = Vec::<RejectedAttachment>::new();

    for (d_idx, item) in decisions.iter().enumerate() {
        let dec_obj = item
            .as_object()
            .ok_or_else(|| format!("decisions[{d_idx}] must be an object"))?;
        require_exact_keys(
            dec_obj,
            &["still_id", "attachments"],
            &format!("decisions[{d_idx}]"),
        )?;
        let still_id = dec_obj
            .get("still_id")
            .and_then(Value::as_str)
            .ok_or_else(|| format!("decisions[{d_idx}].still_id must be a string"))?;
        let attachments = dec_obj
            .get("attachments")
            .and_then(Value::as_array)
            .ok_or_else(|| format!("decisions[{d_idx}].attachments must be an array"))?;

        let Some(still_slot) = cluster.stills.iter().find(|s| s.handle == still_id) else {
            for att in attachments {
                let act_id = att
                    .get("activity_id")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_owned();
                rejected.push(RejectedAttachment {
                    still_id: still_id.to_owned(),
                    activity_id: act_id,
                    reason: "unknown_still_id",
                });
            }
            continue;
        };
        if !seen_still_ids.insert(still_id.to_owned()) {
            rejected.push(RejectedAttachment {
                still_id: still_id.to_owned(),
                activity_id: String::new(),
                reason: "duplicate_still_decision",
            });
            continue;
        }

        for (a_idx, att) in attachments.iter().enumerate() {
            let att_obj = att
                .as_object()
                .ok_or_else(|| format!("decisions[{d_idx}].attachments[{a_idx}] must be object"))?;
            require_exact_keys(
                att_obj,
                &["activity_id", "relation", "evidence_ids", "rank_hint"],
                &format!("decisions[{d_idx}].attachments[{a_idx}]"),
            )?;
            let activity_id = att_obj
                .get("activity_id")
                .and_then(Value::as_str)
                .ok_or_else(|| format!("attachments[{a_idx}].activity_id must be a string"))?;
            let relation_raw = att_obj
                .get("relation")
                .and_then(Value::as_str)
                .ok_or_else(|| format!("attachments[{a_idx}].relation must be a string"))?;
            let Some(relation) = ActivityMediaRelation::parse(relation_raw) else {
                return Err(format!("attachments[{a_idx}].relation invalid enum value"));
            };
            let ev_arr = att_obj
                .get("evidence_ids")
                .and_then(Value::as_array)
                .ok_or_else(|| format!("attachments[{a_idx}].evidence_ids must be an array"))?;
            let mut evidence_ids = Vec::with_capacity(ev_arr.len());
            for ev in ev_arr {
                let s = ev.as_str().ok_or_else(|| {
                    format!("attachments[{a_idx}].evidence_ids items must be strings")
                })?;
                evidence_ids.push(s.to_owned());
            }
            let rank_raw = att_obj
                .get("rank_hint")
                .and_then(Value::as_i64)
                .ok_or_else(|| format!("attachments[{a_idx}].rank_hint must be an integer"))?;
            let rank = u32::try_from(rank_raw.max(1)).unwrap_or(u32::MAX);

            // Must be an eligible candidate activity for THIS specific still.
            let Some(edge) = still_slot
                .candidates
                .iter()
                .find(|c| c.activity_handle == activity_id)
            else {
                rejected.push(RejectedAttachment {
                    still_id: still_id.to_owned(),
                    activity_id: activity_id.to_owned(),
                    reason: "ineligible_activity_id",
                });
                continue;
            };
            let Some(act_slot) = cluster.activities.iter().find(|a| a.handle == activity_id) else {
                rejected.push(RejectedAttachment {
                    still_id: still_id.to_owned(),
                    activity_id: activity_id.to_owned(),
                    reason: "unknown_activity_id",
                });
                continue;
            };

            // Evidence allowlist check: every cited ID must belong to THIS still or THIS activity.
            let still_prefix = format!("{still_id}.");
            let act_prefix = format!("{activity_id}.");
            let mut valid_still_anchor = false;
            let mut valid_act_anchor = false;
            let mut bad_evidence = false;
            let mut anchor_kinds = BTreeSet::<String>::new();

            for ev_id in &evidence_ids {
                if ev_id.starts_with(&still_prefix) {
                    if let Some(kind) = still_slot.evidence_anchors.get(ev_id) {
                        valid_still_anchor = true;
                        anchor_kinds.insert(kind.clone());
                    } else {
                        bad_evidence = true;
                        break;
                    }
                } else if ev_id.starts_with(&act_prefix) {
                    if let Some(kind) = act_slot.evidence_anchors.get(ev_id) {
                        valid_act_anchor = true;
                        anchor_kinds.insert(kind.clone());
                    } else {
                        bad_evidence = true;
                        break;
                    }
                } else {
                    bad_evidence = true;
                    break;
                }
            }
            if bad_evidence {
                rejected.push(RejectedAttachment {
                    still_id: still_id.to_owned(),
                    activity_id: activity_id.to_owned(),
                    reason: "unknown_evidence_id",
                });
                continue;
            }
            if !valid_still_anchor || !valid_act_anchor {
                rejected.push(RejectedAttachment {
                    still_id: still_id.to_owned(),
                    activity_id: activity_id.to_owned(),
                    reason: "missing_dual_side_anchor",
                });
                continue;
            }

            // Temporal relation validation against trusted clock and exact span delta.
            let relation_ok = match relation {
                ActivityMediaRelation::ArtifactShown | ActivityMediaRelation::SceneOfActivity => {
                    edge.clock_trusted
                        && edge
                            .abs_delta_secs
                            .is_some_and(|d| d <= ARTIFACT_SCENE_MAX_DELTA_SECS)
                }
                ActivityMediaRelation::Continuation => {
                    edge.clock_trusted
                        && edge
                            .abs_delta_secs
                            .is_some_and(|d| d <= CONTINUATION_MAX_DELTA_SECS)
                }
                ActivityMediaRelation::MaterialReviewed => true,
            };
            if !relation_ok {
                rejected.push(RejectedAttachment {
                    still_id: still_id.to_owned(),
                    activity_id: activity_id.to_owned(),
                    reason: "invalid_temporal_relation",
                });
                continue;
            }

            let still_key = still_slot.still.r#ref.key();
            if !seen_pairs.insert((still_key, act_slot.facet.clone(), act_slot.id.clone())) {
                rejected.push(RejectedAttachment {
                    still_id: still_id.to_owned(),
                    activity_id: activity_id.to_owned(),
                    reason: "duplicate_pair",
                });
                continue;
            }

            raw_links.push((
                (act_slot.facet.clone(), act_slot.id.clone()),
                ActivityMediaLink {
                    r#ref: still_slot.still.r#ref.clone(),
                    relation,
                    origin: ActivityMediaOrigin::AutoTalent,
                    evidence: anchor_kinds.into_iter().collect(),
                    rank,
                    policy_version: policy_version.to_owned(),
                    packet_fingerprint: cluster.fingerprint.clone(),
                    partial_input: cluster.partial_input,
                    linked_at: linked_at.to_owned(),
                },
            ));
        }
    }

    // Group per activity, sort deterministically by rank then key, dedupe source_sha256, cap at 6.
    let mut grouped = BTreeMap::<(String, String), Vec<ActivityMediaLink>>::new();
    for (act_key, link) in raw_links {
        grouped.entry(act_key).or_default().push(link);
    }
    for links in grouped.values_mut() {
        links.sort_by(|a, b| {
            a.rank
                .cmp(&b.rank)
                .then_with(|| a.r#ref.key().cmp(&b.r#ref.key()))
        });
        let mut seen_shas = BTreeSet::<String>::new();
        links.retain(|l| {
            l.r#ref
                .source_sha256
                .as_ref()
                .is_none_or(|sha| seen_shas.insert(sha.clone()))
        });
        links.truncate(MAX_AUTO_MEDIA_LINKS_PER_ACTIVITY);
        // Normalize contiguous 1-based rank.
        for (idx, link) in links.iter_mut().enumerate() {
            link.rank = u32::try_from(idx + 1).unwrap_or(u32::MAX);
        }
    }

    Ok(ValidatedClusterOutput {
        proposed_by_activity: grouped,
        rejected,
    })
}

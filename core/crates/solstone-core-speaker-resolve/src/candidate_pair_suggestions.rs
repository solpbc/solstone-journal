// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Scheduled review suggestions from a locked candidate-pool snapshot.

use std::collections::hash_map::Entry;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Component, Path};

use serde_json::{Value, json};
use solstone_core_journal_io::SegmentLayout;

use crate::audio_sample::audio_info;
use crate::candidate_tracker::{
    CandidateProfile, CandidateTracker, candidate_eligible_for_pair_suggestion,
    eligible_for_pair_suggestion, pair_eligible_before_score, source_segment_anchor,
};
use crate::speaker_candidate_pair_review_candidates::{
    CandidatePairSuggestionRef, SpeakerCandidatePairReviewCandidateError,
    record_candidate_pairs_batch_checked,
};

#[cfg(test)]
std::thread_local! {
    static DOT_PRODUCT_CALLS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static EVIDENCE_CALLS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(test)]
struct ScanWorkCountGuard {
    prev_dots: usize,
    prev_evidence: usize,
}

#[cfg(test)]
impl ScanWorkCountGuard {
    fn new() -> Self {
        let prev_dots = DOT_PRODUCT_CALLS.with(|cell| cell.replace(0));
        let prev_evidence = EVIDENCE_CALLS.with(|cell| cell.replace(0));
        Self {
            prev_dots,
            prev_evidence,
        }
    }

    fn dot_products(&self) -> usize {
        DOT_PRODUCT_CALLS.with(std::cell::Cell::get)
    }

    fn evidence_calls(&self) -> usize {
        EVIDENCE_CALLS.with(std::cell::Cell::get)
    }
}

#[cfg(test)]
impl Drop for ScanWorkCountGuard {
    fn drop(&mut self) {
        DOT_PRODUCT_CALLS.with(|cell| cell.set(self.prev_dots));
        EVIDENCE_CALLS.with(|cell| cell.set(self.prev_evidence));
    }
}

/// Refresh review suggestions without merging candidates or changing identities.
pub fn refresh_candidate_pair_suggestions(
    journal: &Path,
) -> Result<Value, Box<dyn std::error::Error>> {
    refresh_candidate_pair_suggestions_checked(journal, &|| Ok(()))
}

fn find_eligible_pairs(candidates: &[CandidateProfile]) -> Vec<(usize, usize, f32)> {
    let eligible_indices: Vec<usize> = candidates
        .iter()
        .enumerate()
        .filter(|(_, candidate)| candidate_eligible_for_pair_suggestion(candidate))
        .map(|(index, _)| index)
        .collect();
    let mut matched_pairs = Vec::new();
    for (pos, &left_idx) in eligible_indices.iter().enumerate() {
        let left = &candidates[left_idx];
        for &right_idx in &eligible_indices[pos + 1..] {
            let right = &candidates[right_idx];
            if !pair_eligible_before_score(left, right) {
                continue;
            }
            #[cfg(test)]
            DOT_PRODUCT_CALLS.with(|cell| cell.set(cell.get() + 1));
            let score = left
                .centroid
                .iter()
                .zip(&right.centroid)
                .map(|(a, b)| a * b)
                .sum();
            if !eligible_for_pair_suggestion(left, right, score) {
                continue;
            }
            matched_pairs.push((left_idx, right_idx, score));
        }
    }
    matched_pairs
}

pub fn refresh_candidate_pair_suggestions_checked(
    journal: &Path,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<Value, Box<dyn std::error::Error>> {
    let candidates = CandidateTracker::load_snapshot_locked_checked(journal, checkpoint)?;
    let matched_pairs = find_eligible_pairs(&candidates);
    if matched_pairs.is_empty() {
        return Ok(json!({"found": 0, "created": 0, "updated": 0, "suppressed": 0}));
    }
    checkpoint().map_err(SpeakerCandidatePairReviewCandidateError::Cancelled)?;
    let mut evidence_by_index: HashMap<usize, (BTreeSet<String>, Vec<Value>)> = HashMap::new();
    for &(left_idx, right_idx, _) in &matched_pairs {
        for idx in [left_idx, right_idx] {
            if let Entry::Vacant(slot) = evidence_by_index.entry(idx) {
                let evidence = candidate_evidence(journal, &candidates[idx])?;
                slot.insert(evidence);
            }
        }
    }
    let suggestions: Vec<CandidatePairSuggestionRef<'_>> = matched_pairs
        .iter()
        .map(|&(left_idx, right_idx, similarity)| {
            let (source_anchors, source_samples) = &evidence_by_index[&left_idx];
            let (target_anchors, target_samples) = &evidence_by_index[&right_idx];
            CandidatePairSuggestionRef {
                source_anchors,
                target_anchors,
                similarity,
                source_intervals: candidates[left_idx].n_intervals,
                target_intervals: candidates[right_idx].n_intervals,
                source_samples,
                target_samples,
            }
        })
        .collect();
    let outcome = record_candidate_pairs_batch_checked(journal, &suggestions, checkpoint)?;
    Ok(json!({
        "found": suggestions.len(),
        "created": outcome.created,
        "updated": outcome.updated,
        "suppressed": outcome.suppressed,
    }))
}

fn candidate_evidence(
    journal: &Path,
    candidate: &CandidateProfile,
) -> Result<(BTreeSet<String>, Vec<Value>), Box<dyn std::error::Error>> {
    #[cfg(test)]
    EVIDENCE_CALLS.with(|cell| cell.set(cell.get() + 1));
    let invalid = || {
        std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "speaker candidate has invalid source anchors",
        )
    };
    let sources = candidate
        .source_segments
        .iter()
        .map(|source| {
            source_segment_anchor(source)
                .map(|anchor| (anchor, source))
                .ok_or_else(invalid)
        })
        .collect::<Result<BTreeMap<_, _>, _>>()?;
    if sources.is_empty() {
        return Err(invalid().into());
    }
    let mut samples = Vec::new();
    for source in sources.values() {
        let day = source["day"].as_str().expect("validated anchor");
        let stream = source["stream"].as_str().expect("validated anchor");
        let segment = source["segment_key"].as_str().expect("validated anchor");
        let audio_source = source["source"].as_str().expect("validated anchor");
        let mut components = Path::new(audio_source).components();
        if !matches!(components.next(), Some(Component::Normal(_))) || components.next().is_some() {
            return Err(invalid().into());
        }
        let (directory, layout) = if let Some(layout_val) = source.get("stream_layout") {
            let layout_str = layout_val.as_str().ok_or_else(|| {
                std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    format!("invalid stream_layout: {layout_val:?}"),
                )
            })?;
            let layout = match layout_str {
                "direct" => SegmentLayout::Direct,
                "named" => SegmentLayout::Named,
                _ => {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::InvalidData,
                        format!("invalid stream_layout: {layout_str}"),
                    )
                    .into());
                }
            };
            let dir = crate::segment_catalog::resolve_exact(journal, day, stream, segment, layout)?
                .unwrap_or_default();
            (dir, layout)
        } else {
            // Historical v1 source: no stream_layout field -> legacy segment_path
            let dir = crate::segment_path(journal, day, segment, stream, false)?;
            let layout = if stream == "_default" {
                SegmentLayout::Direct
            } else {
                SegmentLayout::Named
            };
            (dir, layout)
        };
        let (url, _) = audio_info(&directory, day, stream, segment, audio_source, layout);
        if let Some(url) = url {
            samples.push(
                json!({"day":day,"stream":stream,"segment_key":segment,"source":audio_source,
                "cluster_label":source["cluster_label"],"audio_url":url}),
            );
        }
        if samples.len() == 3 {
            break;
        }
    }
    Ok((sources.into_keys().collect(), samples))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::speaker_candidate_pair_review_candidates::{
        accept_candidate, dismiss_candidate, load_candidates,
    };
    use std::fs;

    fn pool(root: &Path) -> Value {
        fs::create_dir_all(root.join("awareness")).unwrap();
        let candidates = [(1, vec![1.0, 0.0], "_default"), (2, vec![0.5, 0.8660254], "device")]
            .into_iter().map(|(id, centroid, stream)| {
                let sources = ["130000_300", "100000_300", "120000_300", "110000_300"].map(|segment| {
                    let dir = if stream == "_default" { root.join(format!("chronicle/20260808/{segment}")) }
                        else { root.join(format!("chronicle/20260808/{stream}/{segment}")) };
                    fs::create_dir_all(&dir).unwrap();
                    fs::write(dir.join("audio.flac"), b"test audio").unwrap();
                    json!({"day":"20260808","stream":stream,"segment_key":segment,"source":"audio","cluster_label":id})
                });
                json!({"cand_id":id,"centroid":centroid,"n_intervals":30,"status":"pending","source_segments":sources})
            }).collect::<Vec<_>>();
        let data = json!({"next_id":3,"candidates":candidates});
        fs::write(
            root.join("awareness/speaker_candidates.json"),
            data.to_string(),
        )
        .unwrap();
        data
    }

    #[test]
    fn refresh_records_stable_pair_and_three_ordered_samples_without_mutating_pool() {
        let root = tempfile::tempdir().unwrap();
        pool(root.path());
        let path = root.path().join("awareness/speaker_candidates.json");
        let before = fs::read(&path).unwrap();
        let report = refresh_candidate_pair_suggestions(root.path()).unwrap();
        assert_eq!(
            report,
            json!({"found":1,"created":1,"updated":0,"suppressed":0})
        );
        let row = &load_candidates(root.path()).unwrap()[0];
        let source = row["evidence"]["source_samples"].as_array().unwrap();
        assert_eq!(source.len(), 3);
        assert_eq!(source[0]["segment_key"], "100000_300");
        assert_eq!(source[2]["segment_key"], "120000_300");
        assert_eq!(
            source[0]["audio_url"],
            "/app/speakers/api/serve_audio/20260808/100000_300/audio.flac"
        );
        assert_eq!(
            row["evidence"]["target_samples"][0]["audio_url"],
            "/app/speakers/api/serve_audio/20260808/device/100000_300/audio.flac"
        );
        assert!(!root.path().join("chronicle/20260808/_default").exists());
        assert_eq!(fs::read(&path).unwrap(), before);
        assert_eq!(
            refresh_candidate_pair_suggestions(root.path()).unwrap()["updated"],
            1
        );
        assert_eq!(load_candidates(root.path()).unwrap().len(), 1);
    }

    #[test]
    fn refresh_preserves_accepted_status_and_first_timestamp() {
        let root = tempfile::tempdir().unwrap();
        pool(root.path());
        refresh_candidate_pair_suggestions(root.path()).unwrap();
        let row = load_candidates(root.path()).unwrap().remove(0);
        accept_candidate(
            root.path(),
            row["anchor_a"].as_str().unwrap(),
            row["anchor_b"].as_str().unwrap(),
        )
        .unwrap();
        refresh_candidate_pair_suggestions(root.path()).unwrap();
        let after = load_candidates(root.path()).unwrap().remove(0);
        assert_eq!(after["status"], "accepted");
        assert_eq!(after["first_surfaced"], row["first_surfaced"]);
    }

    #[test]
    fn dismissed_anchors_suppress_even_when_a_new_source_changes_canonical_anchor() {
        let root = tempfile::tempdir().unwrap();
        let mut data = pool(root.path());
        refresh_candidate_pair_suggestions(root.path()).unwrap();
        let row = load_candidates(root.path()).unwrap().remove(0);
        dismiss_candidate(
            root.path(),
            row["anchor_b"].as_str().unwrap(),
            row["anchor_a"].as_str().unwrap(),
        )
        .unwrap();
        let path = root
            .path()
            .join("speakers/candidate-pair-review-candidates.jsonl");
        let before = fs::read(&path).unwrap();
        data["candidates"][0]["source_segments"].as_array_mut().unwrap().push(json!({"day":"20260807","stream":"_default","segment_key":"090000_300","source":"audio","cluster_label":4}));
        fs::write(
            root.path().join("awareness/speaker_candidates.json"),
            data.to_string(),
        )
        .unwrap();
        assert_eq!(
            refresh_candidate_pair_suggestions(root.path()).unwrap(),
            json!({"found":1,"created":0,"updated":0,"suppressed":1})
        );
        assert_eq!(fs::read(&path).unwrap(), before);
    }

    #[test]
    fn malformed_review_rows_set_aside_and_pool_refused() {
        let root = tempfile::tempdir().unwrap();
        pool(root.path());
        fs::create_dir_all(root.path().join("speakers")).unwrap();
        let store = root
            .path()
            .join("speakers/candidate-pair-review-candidates.jsonl");
        fs::write(&store, b"{bad\n").unwrap();
        assert!(refresh_candidate_pair_suggestions(root.path()).is_ok());
        fs::write(
            root.path().join("awareness/speaker_candidates.json"),
            "{bad",
        )
        .unwrap();
        assert!(refresh_candidate_pair_suggestions(root.path()).is_err());
    }

    #[test]
    fn locked_snapshot_does_not_reuse_a_removed_or_malformed_pool() {
        let root = tempfile::tempdir().unwrap();
        pool(root.path());
        let mut tracker = CandidateTracker::new(root.path());
        let path = root.path().join("awareness/speaker_candidates.json");
        fs::remove_file(&path).unwrap();
        assert!(tracker.snapshot_candidates_locked().unwrap().is_empty());
        fs::write(&path, "{bad").unwrap();
        assert!(tracker.snapshot_candidates_locked().is_err());
        assert_eq!(fs::read(&path).unwrap(), b"{bad");
    }

    #[test]
    fn accepted_or_dismissed_v1_pair_does_not_reopen_as_v2() {
        let root = tempfile::tempdir().unwrap();
        pool(root.path());
        refresh_candidate_pair_suggestions(root.path()).unwrap();
        let row = load_candidates(root.path()).unwrap().remove(0);
        // Accept the candidate pair
        accept_candidate(
            root.path(),
            row["anchor_a"].as_str().unwrap(),
            row["anchor_b"].as_str().unwrap(),
        )
        .unwrap();

        // Refresh again; it should be 0 created, 1 updated (preserving status accepted)
        let report = refresh_candidate_pair_suggestions(root.path()).unwrap();
        assert_eq!(report["created"], 0);
        let current = load_candidates(root.path()).unwrap();
        assert_eq!(current.len(), 1);
        assert_eq!(current[0]["status"], "accepted");
    }

    fn make_source(day: &str, seg: &str, cluster_label: i64) -> Value {
        json!({
            "day": day,
            "stream": "_default",
            "segment_key": seg,
            "source": "audio",
            "cluster_label": cluster_label,
        })
    }

    fn unit_vec(dim: usize, a: f32, b: f32, idx_a: usize, idx_b: usize) -> Vec<f32> {
        let mut v = vec![0.0_f32; dim];
        v[idx_a] = a;
        v[idx_b] = b;
        v
    }

    #[test]
    fn pair_scan_matches_bruteforce_bit_for_bit_and_skips_ineligible_dot_products() {
        use crate::candidate_tracker::PoolLoadCountGuard;
        use crate::speaker_candidate_pair_review_candidates::WriteJsonlCountGuard;

        let root = tempfile::Builder::new()
            .prefix("solstone-pair-scan-parity-")
            .tempdir()
            .unwrap();
        fs::create_dir_all(root.path().join("awareness")).unwrap();

        // 16-dim orthogonal basis slots:
        // - slots 0..1: pending+pending at ~0.55 (matched), pending+pending at ~0.85 (rejected: >=0.65)
        // - slots 2..3: pending + status="confirmed" (confirmed_entity=None) at ~0.85 (matched),
        //   pending + (status="pending", confirmed_entity=Some) at ~0.85 (matched), and
        //   those two confirmed candidates against each other at dot=1.0 (excluded BEFORE dot)
        // - boundary n_intervals=29 (excluded BEFORE dot)
        // - status="rejected" with n_intervals=60 (excluded BEFORE dot)
        // - 200 extra sparse (n_intervals=1..29) multi-year pool noise candidates (excluded BEFORE dot)
        let dim = 16;
        let mut next_id = 1_i64;
        let mut candidates_json = Vec::new();
        let mut push_cand = |centroid: Vec<f32>,
                             n_intervals: usize,
                             status: &str,
                             confirmed_entity: Option<&str>| {
            let id = next_id;
            next_id += 1;
            let seg = format!("{:06}_300", id);
            candidates_json.push(json!({
                "cand_id": id,
                "centroid": centroid,
                "n_intervals": n_intervals,
                "status": status,
                "confirmed_entity": confirmed_entity,
                "source_segments": [make_source("20260808", &seg, id)],
            }));
        };

        // Eligible pending group (4 pending):
        // cand 1: (1, 0) in slots 0..1
        push_cand(unit_vec(dim, 1.0, 0.0, 0, 1), 30, "pending", None);
        // cand 2: dot with cand 1 = 0.55 (in [0.45, 0.65) -> MATCH)
        push_cand(
            unit_vec(dim, 0.55, (1.0_f32 - 0.55_f32 * 0.55_f32).sqrt(), 0, 1),
            30,
            "pending",
            None,
        );
        // cand 3: dot with cand 1 = 0.85 (pending+pending >= 0.65 -> NO MATCH; dot with cand 2 = 0.55*0.85 + ... -> check)
        push_cand(
            unit_vec(dim, 0.85, -(1.0_f32 - 0.85_f32 * 0.85_f32).sqrt(), 0, 1),
            40,
            "pending",
            None,
        );
        // cand 4: in slots 2..3 (pending, matched with confirmed cand 5 at 0.85)
        push_cand(unit_vec(dim, 1.0, 0.0, 2, 3), 30, "pending", None);

        // Eligible confirmed group (2 confirmed — one via status alone, one via confirmed_entity alone):
        // cand 5: status="confirmed" with confirmed_entity=None, dot with cand 4 = 0.85 (MATCH),
        // dot with cand 6 = 1.0 (EXCLUDED before dot because lc && rc)
        push_cand(
            unit_vec(dim, 0.85, (1.0_f32 - 0.85_f32 * 0.85_f32).sqrt(), 2, 3),
            50,
            "confirmed",
            None,
        );
        // cand 6: status="pending" + confirmed_entity=Some("ent-b")
        // dot with cand 4 = 0.85 (MATCH), dot with cand 5 = 1.0 (EXCLUDED before dot because lc && rc)
        push_cand(
            unit_vec(dim, 0.85, (1.0_f32 - 0.85_f32 * 0.85_f32).sqrt(), 2, 3),
            30,
            "pending",
            Some("ent-b"),
        );

        // Ineligible boundary & rejected candidates:
        // cand 7: boundary n_intervals = 29 (excluded before dot)
        push_cand(unit_vec(dim, 0.55, 0.83, 0, 1), 29, "pending", None);
        // cand 8: status = "rejected", n_intervals = 60 (excluded before dot)
        push_cand(unit_vec(dim, 0.55, 0.83, 0, 1), 60, "rejected", None);
        // 200 sparse candidates simulating a multi-year pool
        for k in 0..200 {
            push_cand(
                unit_vec(dim, 0.55, 0.83, k % dim, (k + 1) % dim),
                (k % 29) + 1,
                "pending",
                None,
            );
        }

        let pool_json = json!({
            "next_id": next_id,
            "candidates": candidates_json,
            "consolidation_summary": {"merge_count_total": 0, "last_merge": null},
        });
        fs::write(
            root.path().join("awareness/speaker_candidates.json"),
            pool_json.to_string(),
        )
        .unwrap();

        let snapshot = CandidateTracker::load_snapshot_locked(root.path()).unwrap();
        assert_eq!(snapshot.len(), 208);

        // Brute-force reference over all 208 * 207 / 2 = 21,528 pairs.
        let mut expected_pairs = Vec::new();
        for (i, left) in snapshot.iter().enumerate() {
            for (offset, right) in snapshot[i + 1..].iter().enumerate() {
                let score: f32 = left
                    .centroid
                    .iter()
                    .zip(&right.centroid)
                    .map(|(a, b)| a * b)
                    .sum();
                if eligible_for_pair_suggestion(left, right, score) {
                    expected_pairs.push((i, i + 1 + offset, score));
                }
            }
        }
        assert!(
            expected_pairs.len() >= 3,
            "fixture must exercise pending+pending and pending+confirmed matches"
        );

        // Production scan parity (bit-exact f32::to_bits).
        let actual_pairs = find_eligible_pairs(&snapshot);
        assert_eq!(actual_pairs.len(), expected_pairs.len());
        for (actual, expected) in actual_pairs.iter().zip(&expected_pairs) {
            assert_eq!(actual.0, expected.0);
            assert_eq!(actual.1, expected.1);
            assert_eq!(actual.2.to_bits(), expected.2.to_bits());
        }

        // End-to-end refresh via production seam:
        // Eligible set = 6 candidates (4 pending + 2 confirmed).
        // Eligible pairs = 6*5/2 = 15, minus 1 confirmed+confirmed pair (cand 5 & cand 6) = 14 dot products
        // (vs 208*207/2 = 21,528 unfiltered).
        let scan_counts = ScanWorkCountGuard::new();
        let pool_counts = PoolLoadCountGuard::new();
        let write_counts = WriteJsonlCountGuard::new();
        let report = refresh_candidate_pair_suggestions_checked(root.path(), &|| Ok(())).unwrap();
        assert_eq!(scan_counts.dot_products(), 14);
        assert_eq!(pool_counts.strict_loads(), 1);
        assert_eq!(pool_counts.tolerant_loads(), 0);
        assert_eq!(write_counts.count(), 1);
        assert_eq!(report["found"], expected_pairs.len());
        assert_eq!(report["created"], expected_pairs.len());
        assert_eq!(report["updated"], 0);
        assert_eq!(report["suppressed"], 0);

        let persisted = load_candidates(root.path()).unwrap();
        assert_eq!(persisted.len(), expected_pairs.len());
        for (row, &(_, _, expected_score)) in persisted.iter().zip(&expected_pairs) {
            let persisted_score: f32 = serde_json::from_value(row["similarity"].clone()).unwrap();
            assert_eq!(persisted_score.to_bits(), expected_score.to_bits());
        }
    }

    #[test]
    fn evidence_is_cached_per_candidate_and_lazy_error_boundary_preserves_order() {
        use crate::speaker_candidate_pair_review_candidates::WriteJsonlCountGuard;

        // 1. 10-candidate clique -> 45 pairs, only 10 candidate_evidence calls + 1 write_jsonl,
        // plus an ELIGIBLE orthogonal candidate with empty source_segments that must NOT fail.
        let root = tempfile::Builder::new()
            .prefix("solstone-pair-evidence-cache-")
            .tempdir()
            .unwrap();
        fs::create_dir_all(root.path().join("awareness")).unwrap();

        // Build 10 unit vectors in R^12 whose pairwise dot product is exactly 0.55:
        // v_k = sqrt(0.55)*e_0 + sqrt(0.45)*e_{k+1}  for k in 0..10
        let dim = 12;
        let common = 0.55_f32.sqrt();
        let unique = 0.45_f32.sqrt();
        let mut candidates_json = Vec::new();
        for k in 0..10_usize {
            let id = (k + 1) as i64;
            let seg = format!("{:06}_300", id);
            candidates_json.push(json!({
                "cand_id": id,
                "centroid": unit_vec(dim, common, unique, 0, k + 1),
                "n_intervals": 35,
                "status": "pending",
                "source_segments": [make_source("20260808", &seg, id)],
            }));
        }
        // Eligible orthogonal candidate (dot = 0.0 with all 10 clique members) with invalid empty source_segments.
        let mut ortho = vec![0.0_f32; dim];
        ortho[11] = 1.0;
        candidates_json.push(json!({
            "cand_id": 11,
            "centroid": ortho,
            "n_intervals": 50,
            "status": "pending",
            "source_segments": [],
        }));
        fs::write(
            root.path().join("awareness/speaker_candidates.json"),
            json!({
                "next_id": 12,
                "candidates": candidates_json,
                "consolidation_summary": {"merge_count_total": 0, "last_merge": null},
            })
            .to_string(),
        )
        .unwrap();

        let scan_counts = ScanWorkCountGuard::new();
        let write_counts = WriteJsonlCountGuard::new();
        let report = refresh_candidate_pair_suggestions_checked(root.path(), &|| Ok(())).unwrap();
        assert_eq!(
            report,
            json!({"found": 45, "created": 45, "updated": 0, "suppressed": 0})
        );
        assert_eq!(scan_counts.evidence_calls(), 10);
        assert_eq!(write_counts.count(), 1);

        // 2. Pair-traversal error order & zero writes when an earlier pair already matched:
        // (cand 1, cand 2) valid + matched first;
        // (cand 1, cand 3) matched second where cand 3 has an invalid day path ("bad-day");
        // (cand 1, cand 4) matched third where cand 4 has empty source_segments (must never be evaluated).
        let err_root = tempfile::Builder::new()
            .prefix("solstone-pair-evidence-order-")
            .tempdir()
            .unwrap();
        fs::create_dir_all(err_root.path().join("awareness")).unwrap();
        let err_pool = json!({
            "next_id": 5,
            "candidates": [
                {
                    "cand_id": 1,
                    "centroid": unit_vec(dim, common, unique, 0, 1),
                    "n_intervals": 35,
                    "status": "pending",
                    "source_segments": [make_source("20260808", "100000_300", 1)],
                },
                {
                    "cand_id": 2,
                    "centroid": unit_vec(dim, common, unique, 0, 2),
                    "n_intervals": 35,
                    "status": "pending",
                    "source_segments": [make_source("20260808", "110000_300", 2)],
                },
                {
                    "cand_id": 3,
                    "centroid": unit_vec(dim, common, unique, 0, 3),
                    "n_intervals": 35,
                    "status": "pending",
                    "source_segments": [{
                        "day": "bad-day",
                        "stream": "_default",
                        "segment_key": "120000_300",
                        "source": "audio",
                        "cluster_label": 3,
                    }],
                },
                {
                    "cand_id": 4,
                    "centroid": unit_vec(dim, common, unique, 0, 4),
                    "n_intervals": 35,
                    "status": "pending",
                    "source_segments": [],
                },
            ],
            "consolidation_summary": {"merge_count_total": 0, "last_merge": null},
        });
        fs::write(
            err_root.path().join("awareness/speaker_candidates.json"),
            err_pool.to_string(),
        )
        .unwrap();

        let err_scan_counts = ScanWorkCountGuard::new();
        let err_write_counts = WriteJsonlCountGuard::new();
        let err =
            refresh_candidate_pair_suggestions_checked(err_root.path(), &|| Ok(())).unwrap_err();
        // cand 3 fails on invalid day path ("bad-day"), while cand 4 would fail with
        // "speaker candidate has invalid source anchors" if reached.
        let err_text = err.to_string();
        assert!(
            !err_text.contains("speaker candidate has invalid source anchors"),
            "expected cand 3's segment_path error before cand 4, got: {err_text}"
        );
        assert!(
            err_text.contains("bad-day") || err_text.contains("day"),
            "expected cand 3's day path error, got: {err_text}"
        );
        assert_eq!(
            err_scan_counts.evidence_calls(),
            3,
            "must evaluate cand 1, cand 2, cand 3 and stop before cand 4"
        );
        assert_eq!(err_write_counts.count(), 0);
        assert!(
            !err_root
                .path()
                .join("speakers/candidate-pair-review-candidates.jsonl")
                .exists()
        );
    }

    #[test]
    fn refresh_checked_pre_lock_cancellation_skips_pool_load_and_lock_creation() {
        use crate::candidate_tracker::PoolLoadCountGuard;
        use crate::speaker_candidate_pair_review_candidates::WriteJsonlCountGuard;

        // 1. Absent awareness/ dir: no awareness/, no .lock, no speakers/, 0 pool loads.
        let absent = tempfile::Builder::new()
            .prefix("solstone-refresh-cancel-absent-")
            .tempdir()
            .unwrap();
        {
            let pool_counts = PoolLoadCountGuard::new();
            let write_counts = WriteJsonlCountGuard::new();
            let err = refresh_candidate_pair_suggestions_checked(absent.path(), &|| {
                Err("stopped".to_owned())
            })
            .unwrap_err();
            assert!(err.to_string().contains("stopped"), "got: {err}");
            assert_eq!(pool_counts.strict_loads(), 0);
            assert_eq!(pool_counts.tolerant_loads(), 0);
            assert_eq!(write_counts.count(), 0);
            assert!(!absent.path().join("awareness").exists());
            assert!(!absent.path().join("speakers").exists());
        }

        // 2. Populated multi-pair pool: still aborts before lock/load/write.
        let populated = tempfile::Builder::new()
            .prefix("solstone-refresh-cancel-pop-")
            .tempdir()
            .unwrap();
        pool(populated.path());
        {
            let pool_counts = PoolLoadCountGuard::new();
            let write_counts = WriteJsonlCountGuard::new();
            let err = refresh_candidate_pair_suggestions_checked(populated.path(), &|| {
                Err("stopped".to_owned())
            })
            .unwrap_err();
            assert!(err.to_string().contains("stopped"), "got: {err}");
            assert_eq!(pool_counts.strict_loads(), 0);
            assert_eq!(pool_counts.tolerant_loads(), 0);
            assert_eq!(write_counts.count(), 0);
            assert!(
                !populated
                    .path()
                    .join("awareness/speaker_candidates.json.lock")
                    .exists()
            );
            assert!(!populated.path().join("speakers").exists());
        }
    }

    #[test]
    fn concurrent_batch_refresh_preserves_overlapping_accept_dismiss_and_peer_records() {
        use crate::speaker_candidate_pair_review_candidates::{
            CandidatePairSuggestion, record_candidate_pair,
        };
        use std::sync::Barrier;

        let root = tempfile::Builder::new()
            .prefix("solstone-pair-concurrent-refresh-")
            .tempdir()
            .unwrap();
        fs::create_dir_all(root.path().join("awareness")).unwrap();

        // Build a 6-candidate clique (15 active pairs) so every refresh touches overlapping rows.
        let dim = 8;
        let common = 0.55_f32.sqrt();
        let unique = 0.45_f32.sqrt();
        let candidates_json: Vec<Value> = (0..6_usize)
            .map(|k| {
                let id = (k + 1) as i64;
                let seg = format!("{:06}_300", id);
                json!({
                    "cand_id": id,
                    "centroid": unit_vec(dim, common, unique, 0, k + 1),
                    "n_intervals": 35,
                    "status": "pending",
                    "source_segments": [make_source("20260808", &seg, id)],
                })
            })
            .collect();
        fs::write(
            root.path().join("awareness/speaker_candidates.json"),
            json!({
                "next_id": 7,
                "candidates": candidates_json,
                "consolidation_summary": {"merge_count_total": 0, "last_merge": null},
            })
            .to_string(),
        )
        .unwrap();

        // Pre-seed all 15 pairs as "open" so accept_candidate and dismiss_candidate act on real rows.
        let initial = refresh_candidate_pair_suggestions(root.path()).unwrap();
        assert_eq!(initial["created"], 15);
        let seeded = load_candidates(root.path()).unwrap();
        assert_eq!(seeded.len(), 15);

        let rounds = 4usize;
        let accept_targets: Vec<(String, String, String)> = seeded[0..rounds]
            .iter()
            .map(|row| {
                (
                    row["key"].as_str().unwrap().to_owned(),
                    row["anchor_a"].as_str().unwrap().to_owned(),
                    row["anchor_b"].as_str().unwrap().to_owned(),
                )
            })
            .collect();
        let dismiss_targets: Vec<(String, String, String)> = seeded[rounds..(2 * rounds)]
            .iter()
            .map(|row| {
                (
                    row["key"].as_str().unwrap().to_owned(),
                    row["anchor_a"].as_str().unwrap().to_owned(),
                    row["anchor_b"].as_str().unwrap().to_owned(),
                )
            })
            .collect();

        let barrier = Barrier::new(4);
        let journal = root.path();
        std::thread::scope(|scope| {
            let b = &barrier;
            scope.spawn(move || {
                for _ in 0..rounds {
                    b.wait();
                    refresh_candidate_pair_suggestions(journal).unwrap();
                }
            });
            let accept_ref = &accept_targets;
            scope.spawn(move || {
                for (_, a, b_anchor) in accept_ref {
                    b.wait();
                    let updated = accept_candidate(journal, a, b_anchor).unwrap();
                    assert!(updated.is_some(), "pre-seeded accept target must exist");
                }
            });
            let dismiss_ref = &dismiss_targets;
            scope.spawn(move || {
                for (_, a, b_anchor) in dismiss_ref {
                    b.wait();
                    let updated = dismiss_candidate(journal, a, b_anchor).unwrap();
                    assert!(updated.is_some(), "pre-seeded dismiss target must exist");
                }
            });
            scope.spawn(move || {
                for round in 0..rounds {
                    b.wait();
                    let peer = CandidatePairSuggestion {
                        source_anchors: BTreeSet::from([format!("peer-src-{round}")]),
                        target_anchors: BTreeSet::from([format!("peer-tgt-{round}")]),
                        similarity: 0.54,
                        source_intervals: 30,
                        target_intervals: 30,
                        source_samples: Vec::new(),
                        target_samples: Vec::new(),
                    };
                    let (row, created, suppressed) = record_candidate_pair(journal, &peer).unwrap();
                    assert!(row.is_some() && created && !suppressed);
                }
            });
        });

        // Final refresh must preserve every accepted, dismissed, and peer-recorded row.
        let final_report = refresh_candidate_pair_suggestions(journal).unwrap();
        assert_eq!(final_report["found"], 15);
        assert_eq!(final_report["suppressed"], rounds);
        assert_eq!(final_report["updated"], 15 - rounds);
        assert_eq!(final_report["created"], 0);

        let rows = load_candidates(journal).unwrap();
        assert_eq!(rows.len(), 15 + rounds);
        let by_key: HashMap<&str, &Value> = rows
            .iter()
            .map(|row| (row["key"].as_str().unwrap(), row))
            .collect();
        assert_eq!(by_key.len(), 15 + rounds);
        for (key, _, _) in &accept_targets {
            assert_eq!(by_key[key.as_str()]["status"], "accepted");
        }
        for (key, _, _) in &dismiss_targets {
            assert_eq!(by_key[key.as_str()]["status"], "dismissed");
        }
        for round in 0..rounds {
            let peer_key =
                json!([format!("peer-src-{round}"), format!("peer-tgt-{round}")]).to_string();
            assert_eq!(by_key[peer_key.as_str()]["status"], "open");
        }
    }
}

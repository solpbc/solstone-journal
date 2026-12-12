// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Owner evidence is a live projection. Never fold it into the durable
//! manual enrollment or permit a partial recording to qualify.
use crate::owner_centroid::OwnerCentroid;
use solstone_core_entity::normalize_embedding;
use solstone_core_segment::glow::{Glow, live, output};
use solstone_core_speaker_id::{calibration::OWNER_THRESHOLD, embeddings::load_embeddings_file};
use std::{fs, path::Path};

fn cosine(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

fn pool(samples: impl Iterator<Item = Vec<f32>>) -> Option<Vec<f32>> {
    let mut sum = vec![0.0; 256];
    let mut first = None::<Vec<f32>>;
    for sample in samples {
        if sample.len() != sum.len() || sample.iter().any(|v| !v.is_finite()) {
            return None;
        }
        let unit = normalize_embedding(&sample)?;
        if let Some(anchor) = &first {
            if cosine(anchor, &unit) < OWNER_THRESHOLD
                || cosine(&normalize_embedding(&sum)?, &unit) < OWNER_THRESHOLD
            {
                return None;
            }
        } else {
            first = Some(unit.clone());
        }
        for (total, value) in sum.iter_mut().zip(unit) {
            *total += value
        }
    }
    normalize_embedding(&sum)
}

fn single(header: &serde_json::Value, file: &str) -> bool {
    header["raw"] == file
        && header["_solstone_processing"]["state"] == "analyzed"
        && header["speaker_evidence_version"] == "windowed-slots-v1"
        && header["speaker_evidence"] == "single"
        && header["speaker_evidence_multi_fraction"].as_f64() == Some(0.)
}

fn contribution(dir: &Path, g: &Glow) -> Option<Vec<f32>> {
    let mut clips = Vec::new();
    for media in g.media.iter().filter(|m| m.kind == "voice") {
        let raw = dir.join(&media.file);
        let sidecar = output(&raw);
        let archive = raw.with_extension("gnpz");
        if !fs::symlink_metadata(&sidecar).ok()?.is_file()
            || !fs::symlink_metadata(&archive).ok()?.is_file()
        {
            return None;
        }
        let text = fs::read_to_string(sidecar).ok()?;
        let mut lines = text.lines();
        if !single(&serde_json::from_str(lines.next()?).ok()?, &media.file) {
            return None;
        }
        let mut speakers = std::collections::BTreeSet::new();
        let mut ids = std::collections::BTreeSet::new();
        for line in lines {
            let row: serde_json::Value = serde_json::from_str(line).ok()?;
            if !row["speaker"].is_null() {
                speakers.insert(row["speaker"].to_string());
            }
            ids.insert(row["sentence_id"].as_i64()?);
        }
        if speakers.len() > 1 {
            return None;
        }
        let embedded = load_embeddings_file(&archive).ok()??;
        if embedded.statements.iter().any(|(id, _)| !ids.contains(id)) {
            return None;
        }
        clips.push(pool(embedded.statements.into_iter().map(|(_, v)| v))?);
    }
    pool(clips.into_iter())
}

pub fn taught_voice(dir: &Path, g: &Glow) -> bool {
    contribution(dir, g).is_some()
}

pub(crate) fn with_glows(root: &Path, manual: Option<OwnerCentroid>) -> Option<OwnerCentroid> {
    let mut sum = vec![0.; 256];
    let mut count = 0i32;
    for (dir, g) in live(root) {
        if let Some(v) = contribution(&dir, &g) {
            count = count.saturating_add(1);
            for (s, x) in sum.iter_mut().zip(v) {
                *s += x;
            }
        }
    }
    if count == 0 {
        return manual;
    }
    let mut centroid = normalize_embedding(&sum)?;
    if let Some(mut saved) = manual {
        if saved.centroid.len() == centroid.len()
            && cosine(&centroid, &saved.centroid) >= saved.threshold
        {
            for (s, x) in centroid.iter_mut().zip(&saved.centroid) {
                *s += x
            }
            saved.centroid = normalize_embedding(&centroid)?;
        }
        return Some(saved);
    }
    Some(OwnerCentroid {
        centroid,
        threshold: OWNER_THRESHOLD,
        margin: None,
        cluster_size: count,
        last_refreshed_at: None,
        created_at: None,
        evidence_tier: Some("glow".into()),
        evidence_hash: None,
        evidence_intra_cosine_p25: None,
    })
}

#[test]
fn glow_voice_rejects_a_change_across_parts() {
    let mut a = vec![0.; 256];
    a[0] = 1.;
    let mut b = vec![0.; 256];
    b[1] = 1.;
    assert_eq!(pool([a.clone(), a.clone()].into_iter()), Some(a.clone()));
    assert!(pool([a, b].into_iter()).is_none());
    assert!(pool(std::iter::empty()).is_none());
    let mut header = serde_json::json!({"raw":"a","speaker_evidence_version":"windowed-slots-v1","speaker_evidence":"single","speaker_evidence_multi_fraction":0.0,"_solstone_processing":{"state":"analyzed"}});
    assert!(single(&header, "a"));
    header["speaker_evidence"] = "multi".into();
    assert!(!single(&header, "a"));
}

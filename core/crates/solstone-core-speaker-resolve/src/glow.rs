// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Owner evidence is a live projection. Never fold it into the durable
//! manual enrollment or permit a partial recording to qualify.
use crate::owner_centroid::OwnerCentroid;
use solstone_core_entity::normalize_embedding;
use solstone_core_segment::glow::{Glow, live, private_file};
use solstone_core_speaker_id::{calibration::OWNER_THRESHOLD, embeddings::load_embeddings_file};
use std::path::Path;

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
    for run in g.voice_runs() {
        let media = run[0];
        let raw = dir.join(&media.file);
        let sidecar = private_file(&raw, "gtext")?;
        let archive = private_file(&raw, "gnpz")?;
        let text = solstone_core_journal_io::read_optional_text(sidecar).ok()??;
        let mut lines = text.lines();
        let header = serde_json::from_str(lines.next()?).ok()?;
        if !single(&header, &media.file)
            || (run.len() > 1
                && !solstone_core_segment::glow::runs::matches_run(
                    dir,
                    &run,
                    &header["_solstone_processing"],
                ))
        {
            return None;
        }
        let mut speakers = std::collections::BTreeSet::new();
        let mut ids = std::collections::BTreeSet::new();
        for line in lines {
            let row: serde_json::Value = serde_json::from_str(line).ok()?;
            if !row["speaker"].is_null() {
                speakers.insert(row["speaker"].to_string());
            }
            if !ids.insert(row["sentence_id"].as_i64()?) {
                return None;
            }
        }
        if speakers.len() > 1 {
            return None;
        }
        let embedded = load_embeddings_file(&archive).ok()??;
        if embedded.statements.iter().any(|(id, _)| !ids.remove(id)) || !ids.is_empty() {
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

#[cfg(all(test, feature = "full-tests"))]
#[test]
#[allow(clippy::disallowed_methods)]
fn glow_learning_requires_every_sentence_and_live_ownership() {
    use crate::owner_candidate_hydrate::tests::write_test_npz;
    use serde_json::json;
    use solstone_core_segment::glow::{self, runs};
    use std::fs;
    if !glow::ENABLED {
        return;
    }
    let root = tempfile::tempdir().unwrap();
    let pcm = vec![1; 3200];
    let dir = runs::fixture(root.path(), &[(0, &pcm), (100, &pcm)], &[]);
    let first = dir.join("glow-0.gwav");
    let proof = runs::voice_run(&first).unwrap().proof;
    let text = glow::output(&first);
    let archive = text.with_extension("gnpz");
    let teach = || with_glows(root.path(), None).is_some();
    let write = |state: &str, second: &str| {
        let h = json!({"raw":"glow-0.gwav","speaker_evidence_version":"windowed-slots-v1","speaker_evidence":"single","speaker_evidence_multi_fraction":0.0,"_solstone_processing":{"schema":"solstone.processing.v1","handler":"transcribe","state":state,"input_size":3244,"glow_run_v1":proof}});
        fs::write(
            &text,
            format!(
                "{h}\n{}\n{}\n",
                json!({"speaker":"a","text":"first","sentence_id":1}),
                json!({"speaker":second,"text":"second","sentence_id":2})
            ),
        )
        .unwrap();
    };
    let a = vec![1.; 256];
    write("analyzed", "a");
    assert!(!teach());
    write_test_npz(&archive, &[1], std::slice::from_ref(&a));
    assert!(!teach());
    write_test_npz(&archive, &[1, 1], &[a.clone(), a.clone()]);
    assert!(!teach());
    write_test_npz(&archive, &[1, 2], &[a.clone(), a]);
    assert!(teach());
    write("analyzed", "b");
    assert!(!teach());
    write("empty", "a");
    assert!(!teach());
    write("analyzed", "a");
    let trash = root.path().join("removed");
    fs::rename(&dir, &trash).unwrap();
    assert!(!teach());
    fs::rename(&trash, &dir).unwrap();
    assert!(teach());
}

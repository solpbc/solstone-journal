// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Owner evidence is a live projection. Never fold it into the durable
//! manual enrollment or permit a partial recording to qualify.
use crate::owner_centroid::OwnerCentroid;
use solstone_core_entity::normalize_embedding;
use solstone_core_segment::glow::{Glow, Media, live, private_file};
use solstone_core_speaker_id::{calibration::OWNER_THRESHOLD, embeddings::load_embeddings_file};
use std::path::Path;

fn cosine(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

/// Below this a statement's voice embedding carries almost no identity.
const VOICED_SECONDS: f64 = 1.0;
/// A recording read as several voices still counts as one when its voices
/// barely overlap and every other voice adds up to less than this.
const MAX_OVERLAP: f64 = 0.05;
const MAX_OTHER_SECONDS: f64 = 1.0;

/// Each sample must agree with the running average of those before it.
fn pool(samples: impl Iterator<Item = Vec<f32>>) -> Option<Vec<f32>> {
    let mut sum = vec![0.0; 256];
    let mut any = false;
    for sample in samples {
        if sample.len() != sum.len() || sample.iter().any(|v| !v.is_finite()) {
            return None;
        }
        let unit = normalize_embedding(&sample)?;
        if any && cosine(&normalize_embedding(&sum)?, &unit) < OWNER_THRESHOLD {
            return None;
        }
        any = true;
        for (total, value) in sum.iter_mut().zip(unit) {
            *total += value
        }
    }
    normalize_embedding(&sum)
}

fn qualifies(header: &serde_json::Value, file: &str) -> bool {
    header["raw"] == file
        && header["_solstone_processing"]["state"] == "analyzed"
        && header["speaker_evidence_version"] == "windowed-slots-v1"
        && match header["speaker_evidence"].as_str() {
            Some("single") => header["speaker_evidence_multi_fraction"].as_f64() == Some(0.),
            Some("multi") => header["overlap_fraction"]
                .as_f64()
                .is_some_and(|overlap| overlap < MAX_OVERLAP),
            _ => false,
        }
}

/// A statement's length in seconds; one without sound timing counts as voiced.
fn seconds(row: &serde_json::Value) -> f64 {
    match (
        row["timing"]["start"].as_f64(),
        row["timing"]["end"].as_f64(),
    ) {
        (Some(start), Some(end)) if end >= start => end - start,
        _ => f64::INFINITY,
    }
}

/// What one voice clip contributes: `Some(None)` when every statement is too
/// short to carry a voice, `None` when the clip must not teach.
type Clip = Option<Option<Vec<f32>>>;

fn contribution(dir: &Path, g: &Glow) -> Option<Vec<f32>> {
    let mut clips = Vec::new();
    for run in g.voice_runs() {
        if let Some(voice) = clip(dir, &run)? {
            clips.push(voice);
        }
    }
    pool(clips.into_iter())
}

fn clip(dir: &Path, run: &[&Media]) -> Clip {
    let media = run[0];
    let raw = dir.join(&media.file);
    let sidecar = private_file(&raw, "gtext")?;
    let archive = private_file(&raw, "gnpz")?;
    let text = solstone_core_journal_io::read_optional_text(sidecar).ok()??;
    let mut lines = text.lines();
    let header = serde_json::from_str(lines.next()?).ok()?;
    if !qualifies(&header, &media.file)
        || (run.len() > 1
            && !solstone_core_segment::glow::runs::matches_run(
                dir,
                run,
                &header["_solstone_processing"],
            ))
    {
        return None;
    }
    let mut ids = std::collections::BTreeSet::new();
    let mut voiced = std::collections::BTreeSet::new();
    let mut labelled = Vec::new();
    for line in lines {
        let row: serde_json::Value = serde_json::from_str(line).ok()?;
        let id = row["sentence_id"].as_i64()?;
        if !ids.insert(id) {
            return None;
        }
        let length = seconds(&row);
        if length >= VOICED_SECONDS {
            voiced.insert(id);
        }
        if !row["speaker"].is_null() {
            labelled.push((row["speaker"].to_string(), length));
        }
    }
    // The voiced statements name at most one voice; any other adds up to
    // less than a second.
    let mut long_labels = labelled
        .iter()
        .filter(|(_, length)| *length >= VOICED_SECONDS)
        .map(|(label, _)| label.as_str())
        .collect::<std::collections::BTreeSet<_>>();
    if long_labels.len() > 1 {
        return None;
    }
    let reference = long_labels.pop_first();
    let other: f64 = labelled
        .iter()
        .filter(|(label, _)| Some(label.as_str()) != reference)
        .map(|(_, length)| length)
        .sum();
    if other >= MAX_OTHER_SECONDS {
        return None;
    }
    let embedded = load_embeddings_file(&archive).ok()??;
    if embedded.statements.iter().any(|(id, _)| !ids.remove(id)) || !ids.is_empty() {
        return None;
    }
    if voiced.is_empty() {
        return Some(None);
    }
    pool(
        embedded
            .statements
            .into_iter()
            .filter(|(id, _)| voiced.contains(id))
            .map(|(_, v)| v),
    )
    .map(Some)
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
    assert!(pool([a.clone(), b.clone()].into_iter()).is_none());
    assert!(pool(std::iter::empty()).is_none());
    // A voice that drifts from the first sample but stays with the running
    // average still pools.
    let lean = |x: f32, y: f32| {
        let mut v = vec![0.; 256];
        v[0] = x;
        v[1] = y;
        v
    };
    let drifting = [
        a.clone(),
        lean(1., 1.),
        lean(1., 1.5),
        lean(1., 2.),
        lean(1., 3.),
    ];
    assert!(
        cosine(
            &normalize_embedding(&drifting[0]).unwrap(),
            &normalize_embedding(&drifting[4]).unwrap()
        ) < OWNER_THRESHOLD
    );
    assert!(pool(drifting.into_iter()).is_some());
    let mut header = serde_json::json!({"raw":"a","speaker_evidence_version":"windowed-slots-v1","speaker_evidence":"single","speaker_evidence_multi_fraction":0.0,"_solstone_processing":{"state":"analyzed"}});
    assert!(qualifies(&header, "a"));
    assert!(!qualifies(&header, "b"));
    header["speaker_evidence"] = "multi".into();
    assert!(!qualifies(&header, "a"));
    header["overlap_fraction"] = 0.0.into();
    assert!(qualifies(&header, "a"));
    header["overlap_fraction"] = 0.0688.into();
    assert!(!qualifies(&header, "a"));
    header["overlap_fraction"] = 0.0.into();
    header["speaker_evidence_version"] = "other".into();
    assert!(!qualifies(&header, "a"));
    header["speaker_evidence_version"] = "windowed-slots-v1".into();
    header["_solstone_processing"]["state"] = "empty".into();
    assert!(!qualifies(&header, "a"));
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

#[cfg(all(test, feature = "full-tests"))]
#[test]
#[allow(clippy::disallowed_methods)]
fn glow_learning_skips_short_statements_and_a_short_stray_voice() {
    use crate::owner_candidate_hydrate::tests::write_test_npz;
    use serde_json::{Value, json};
    use solstone_core_segment::glow::{self, runs};
    use std::fs;
    if !glow::ENABLED {
        return;
    }
    let pcm = vec![1; 3200];
    let a = vec![1.; 256];
    // Another voice: orthogonal to `a`, so pooling it would fail.
    let b = (0..256)
        .map(|i| if i % 2 == 0 { 1. } else { -1. })
        .collect::<Vec<f32>>();
    let row = |id: i32, speaker: i32, start: f64, end: f64| json!({"speaker":speaker,"text":"words","sentence_id":id,"timing":{"start":start,"end":end}});
    // Each clip is its own recording, so each is a run of one part.
    let teaches = |overlap: f64, clips: &[&[Value]]| {
        let root = tempfile::tempdir().unwrap();
        let parts = (0..clips.len())
            .map(|i| (i as u64 * 60_000, pcm.as_slice()))
            .collect::<Vec<_>>();
        let dir = runs::voice_fixture(root.path(), &parts, &[], true);
        for (i, rows) in clips.iter().enumerate() {
            let file = format!("glow-{i}.gwav");
            let text = glow::output(dir.join(&file));
            let header = json!({"raw":file,"speaker_evidence_version":"windowed-slots-v1","speaker_evidence":"multi","speaker_evidence_multi_fraction":0.0615,"overlap_fraction":overlap,"_solstone_processing":{"schema":"solstone.processing.v1","handler":"transcribe","state":"analyzed"}});
            let mut body = format!("{header}\n");
            for row in rows.iter() {
                body.push_str(&format!("{row}\n"));
            }
            fs::write(&text, body).unwrap();
            let ids = rows
                .iter()
                .map(|row| row["sentence_id"].as_i64().unwrap() as i32)
                .collect::<Vec<_>>();
            let voices = rows
                .iter()
                .map(|row| {
                    if row["speaker"] == 2 {
                        b.clone()
                    } else {
                        a.clone()
                    }
                })
                .collect::<Vec<_>>();
            write_test_npz(&text.with_extension("gnpz"), &ids, &voices);
        }
        with_glows(root.path(), None).is_some()
    };
    let solo = [row(1, 1, 0.0, 2.0), row(2, 1, 3.0, 6.0)];
    let bye = [
        row(1, 1, 0.0, 2.0),
        row(2, 1, 3.0, 6.0),
        row(3, 2, 7.0, 7.56),
    ];
    // A short stray second voice does not stop a solo recording teaching.
    assert!(teaches(0.0, &[&bye]));
    // Overlapping voices do.
    assert!(!teaches(0.0688, &[&bye]));
    // A second voice that holds a voiced statement does.
    assert!(!teaches(
        0.0,
        &[&[row(1, 1, 0.0, 2.0), row(2, 2, 3.0, 4.2)]]
    ));
    // A row timed backwards counts as voiced, so its second voice blocks.
    assert!(!teaches(
        0.0,
        &[&[row(1, 1, 0.0, 2.0), row(2, 2, 3.0, 2.5)]]
    ));
    // Short second-voice statements that add up to a second do.
    assert!(!teaches(
        0.0,
        &[&[
            row(1, 1, 0.0, 2.0),
            row(2, 2, 3.0, 3.6),
            row(3, 2, 4.0, 4.5)
        ]]
    ));
    // A clip of only short statements carries no voice: skipped beside a
    // voiced clip, and on its own nothing teaches.
    let short = [row(1, 1, 0.0, 0.56)];
    assert!(teaches(0.0, &[&solo, &short]));
    assert!(!teaches(0.0, &[&short]));
}

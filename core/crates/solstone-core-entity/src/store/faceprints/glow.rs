// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A front-camera sample belongs to its segment for its entire lifetime.
//! A meeting match is only a reference. It cannot add evidence to a person.
use super::{Encoder, WIDTH, photo_match::*, valid_embedding};
use serde::{Deserialize, Serialize};
use solstone_core_segment::glow::{Glow, live};
use std::{fs, path::Path};

#[derive(Serialize, Deserialize)]
struct Reading {
    encoder: Encoder,
    owner: Option<Vec<f32>>,
    known: Vec<String>,
}

pub fn record(
    journal: &Path,
    image: &Path,
    front: bool,
    encoder: Encoder,
    faces: &[PhotoFaceCandidate],
) -> Result<(), String> {
    let owner = selfie(front, faces);
    let mut known = vec![];
    if owner.is_none() && !faces.is_empty() && super::photo_faces_active(journal)? {
        let index = load_meeting_face_index(journal)?;
        if index.encoder.as_ref().is_some_and(|e| e != &encoder) {
            return Err("face encoder mismatch".into());
        }
        known = match_photo_faces(&index, faces)
            .into_iter()
            .filter(|m| !m.is_principal)
            .map(|m| m.entity_id)
            .collect();
    }
    let bytes = serde_json::to_vec(&Reading {
        encoder,
        owner,
        known,
    })
    .map_err(|e| e.to_string())?;
    solstone_core_journal_io::atomic_replace(
        &image.with_extension("gfaces"),
        &bytes,
        Default::default(),
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

fn selfie(front: bool, faces: &[PhotoFaceCandidate]) -> Option<Vec<f32>> {
    let [f] = faces else { return None };
    (front
        && valid_embedding(&f.embedding)
        && f.det_score >= PHOTO_MATCH_DET_SCORE_MIN
        && f.bbox[2] >= PHOTO_MATCH_FACE_W_MIN)
        .then(|| f.embedding.clone())
}

fn samples<'a>(dir: &'a Path, glow: &'a Glow) -> impl Iterator<Item = (Encoder, Vec<f32>)> + 'a {
    glow.media
        .iter()
        .filter(|m| m.kind == "front")
        .filter_map(move |m| {
            let p = dir.join(&m.file).with_extension("gfaces");
            if !fs::symlink_metadata(&p).ok()?.is_file() {
                return None;
            }
            let r: Reading = serde_json::from_slice(&fs::read(p).ok()?).ok()?;
            let v = r.owner?;
            (r.encoder.width == WIDTH && valid_embedding(&v)).then_some((r.encoder, v))
        })
}

pub fn taught_face(dir: &Path, g: &Glow) -> bool {
    samples(dir, g).next().is_some()
}

pub(super) fn with_glows(
    journal: &Path,
    encoder: &mut Option<Encoder>,
    base: Option<Vec<f32>>,
) -> Option<Vec<f32>> {
    if !solstone_core_segment::glow::ENABLED || !super::enabled(journal).unwrap_or(false) {
        return base;
    }
    let mut sum = vec![0.; WIDTH];
    for (dir, g) in live(journal) {
        let mut one = vec![0.; WIDTH];
        for (e, v) in samples(&dir, &g) {
            if encoder.get_or_insert_with(|| e.clone()) != &e {
                continue;
            }
            for (a, b) in one.iter_mut().zip(v) {
                *a += b
            }
        }
        if let Some(v) = crate::normalize_embedding(&one) {
            for (a, b) in sum.iter_mut().zip(v) {
                *a += b
            }
        }
    }
    let Some(mut learned) = crate::normalize_embedding(&sum) else {
        return base;
    };
    if let Some(base) = base {
        if learned.iter().zip(&base).map(|(a, b)| a * b).sum::<f32>() < PHOTO_MATCH_COSINE_MIN {
            return Some(base);
        }
        for (a, b) in learned.iter_mut().zip(base) {
            *a += b
        }
    }
    crate::normalize_embedding(&learned)
}

#[test]
fn glow_only_trains_one_selfie() {
    let mut embedding = vec![0.; WIDTH];
    embedding[0] = 1.;
    let face = PhotoFaceCandidate {
        face_idx: 0,
        bbox: [0., 0., 64., 64.],
        det_score: 1.,
        sharpness: 1.,
        quality: 1.,
        embedding: embedding.clone(),
        crop_jpeg: None,
    };
    assert_eq!(selfie(true, std::slice::from_ref(&face)), Some(embedding));
    assert!(selfie(false, std::slice::from_ref(&face)).is_none());
    assert!(selfie(true, &[]).is_none());
    assert!(selfie(true, &[face.clone(), face]).is_none());
}

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use serde::Deserialize;
use solstone_core_entity::faceprints::{self, Encoder, photo_match::PhotoFaceCandidate};
use solstone_core_segment::face_backfill::{PHOTO_JOURNAL_FLAG, PHOTO_QUERY_OPTION};
use std::{path::Path, process::Command};

#[derive(Deserialize)]
struct Query {
    encoder: Encoder,
    faces: Vec<Face>,
}
#[derive(Deserialize)]
struct Face {
    face_idx: usize,
    #[serde(rename = "box")]
    bbox: [f32; 4],
    det_score: f32,
    sharpness: f32,
    quality: f32,
    embedding: Vec<f32>,
}

pub(super) fn read(image: &Path, front: bool) -> Result<(), String> {
    let root = image.ancestors().nth(5).ok_or("missing journal")?;
    if !faceprints::enabled(root)? {
        return Ok(());
    }
    let describe = std::env::current_exe()
        .map_err(|e| e.to_string())?
        .with_file_name(if cfg!(windows) {
            "solstone-core-describe.exe"
        } else {
            "solstone-core-describe"
        });
    let output = Command::new(describe)
        .arg(PHOTO_QUERY_OPTION)
        .arg(PHOTO_JOURNAL_FLAG)
        .arg(root)
        .arg(image)
        .output()
        .map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err(format!("camera face query exited {}", output.status));
    }
    let q: Query = serde_json::from_slice(&output.stdout).map_err(|e| e.to_string())?;
    let faces = q
        .faces
        .into_iter()
        .map(|f| PhotoFaceCandidate {
            face_idx: f.face_idx,
            bbox: f.bbox,
            det_score: f.det_score,
            sharpness: f.sharpness,
            quality: f.quality,
            embedding: f.embedding,
            crop_jpeg: None,
        })
        .collect::<Vec<_>>();
    faceprints::glow::record(root, image, front, q.encoder, &faces)
}

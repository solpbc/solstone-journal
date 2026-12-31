// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use serde::Deserialize;
use solstone_core_entity::faceprints::{self, Encoder, photo_match::PhotoFaceCandidate};
use solstone_core_system::face_query::{self, QueryError};
use std::path::Path;
#[cfg(all(test, feature = "full-tests"))]
use std::process::Command;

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

pub(super) struct Reading(Encoder, Vec<PhotoFaceCandidate>);
impl Reading {
    pub(super) fn record(self, image: &Path, front: bool) -> Result<(), String> {
        let root = image.ancestors().nth(5).ok_or("missing journal")?;
        faceprints::glow::record(root, image, front, self.0, &self.1)
    }
}

pub(super) fn query(image: &Path, stop: &dyn Fn() -> bool) -> Result<Option<Reading>, QueryError> {
    let root = image
        .ancestors()
        .nth(5)
        .ok_or_else(|| "missing journal".to_string())?;
    if !faceprints::enabled(root)? {
        return Ok(None);
    }
    let describe = std::env::current_exe()
        .map_err(|e| e.to_string())?
        .with_file_name(if cfg!(windows) {
            "solstone-core-describe.exe"
        } else {
            "solstone-core-describe"
        });
    query_with(&describe, root, image, stop).map(Some)
}

fn query_with(
    describe: &Path,
    root: &Path,
    image: &Path,
    stop: &dyn Fn() -> bool,
) -> Result<Reading, QueryError> {
    let output = face_query::run(
        describe,
        Some(root),
        false,
        face_query::Input::Camera(image, stop),
    )?;
    let q: Query = serde_json::from_slice(&output).map_err(|e| e.to_string())?;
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
    Ok(Reading(q.encoder, faces))
}

/// Re-enter this test in a parent with a consumed launch descriptor, then run
/// the real camera query against a stand-in describe.
#[cfg(all(test, feature = "full-tests"))]
#[test]
fn a_camera_face_query_does_not_receive_its_parents_launch_admission() {
    const CHILD: &str = "SOLSTONE_CAMERA_FACES_INHERITANCE_TEST";
    const VALUE: &str = "SOLSTONE_CAMERA_FACES_PARENT_VALUE";
    #[cfg(windows)]
    const LAUNCH: &str = "SOL_WINDOWS_LAUNCH";
    #[cfg(unix)]
    const LAUNCH: &str = solstone_core_system::lifecycle::HOSTED_GENERATION_ENV;

    if std::env::var_os(CHILD).is_none() {
        let output = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "glow_faces::a_camera_face_query_does_not_receive_its_parents_launch_admission",
                "--nocapture",
            ])
            .env(CHILD, "1")
            .env(LAUNCH, "consumed-parent-admission")
            .env(VALUE, "kept")
            .output()
            .unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(
            output.status.success() && stdout.contains("1 passed"),
            "{stdout}\n{}",
            String::from_utf8_lossy(&output.stderr)
        );
        return;
    }
    assert_eq!(std::env::var(LAUNCH).unwrap(), "consumed-parent-admission");
    let root = tempfile::tempdir().unwrap();
    let found = r#"{"encoder":{"id":"stand-in","sha256":"00","width":128},"faces":[]}"#;
    #[cfg(windows)]
    let describe = {
        let describe = root.path().join("describe.cmd");
        std::fs::write(
            &describe,
            format!(
                "@echo off\r\nif defined {LAUNCH} exit /b 78\r\nif not \"%{VALUE}%\"==\"kept\" exit /b 71\r\necho {found}\r\n"
            ),
        )
        .unwrap();
        describe
    };
    #[cfg(unix)]
    let describe = {
        use std::os::unix::fs::PermissionsExt as _;
        let describe = root.path().join("describe");
        std::fs::write(
            &describe,
            format!(
                "#!/bin/sh\n[ -z \"${{{LAUNCH}:-}}\" ] || exit 78\n[ \"${{{VALUE}:-}}\" = kept ] || exit 71\nprintf '%s\\n' '{found}'\n"
            ),
        )
        .unwrap();
        std::fs::set_permissions(&describe, std::fs::Permissions::from_mode(0o755)).unwrap();
        describe
    };
    let Reading(encoder, faces) = query_with(
        &describe,
        root.path(),
        &root.path().join("glow-0.gframe"),
        &|| false,
    )
    .unwrap();
    assert_eq!(encoder.id, "stand-in");
    assert!(faces.is_empty());
}

#[cfg(all(test, feature = "full-tests", unix))]
#[test]
fn yielded_camera_helper() {
    use std::os::unix::fs::PermissionsExt;
    let root = tempfile::tempdir().unwrap();
    let helper = root.path().join("describe");
    std::fs::write(&helper, "#!/bin/sh\nexit 75\n").unwrap();
    std::fs::set_permissions(&helper, std::fs::Permissions::from_mode(0o700)).unwrap();
    let error = query_with(&helper, root.path(), Path::new("image"), &|| false)
        .err()
        .unwrap();
    assert_eq!(error, QueryError::Busy);
}

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use serde::Deserialize;
use solstone_core_entity::faceprints::{self, Encoder, photo_match::PhotoFaceCandidate};
use solstone_core_segment::face_backfill::{PHOTO_JOURNAL_FLAG, PHOTO_QUERY_OPTION};
use std::{
    io::Read,
    path::Path,
    process::{Command, Stdio},
    time::{Duration, Instant},
};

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

// Face-only jobs run inside a Sense worker. Drain the helper's pipe as it
// writes and reap it on every exit, including shutdown and deadline expiry.
fn bounded(
    command: &mut Command,
    stop: &dyn Fn() -> bool,
    timeout: Duration,
) -> Result<Vec<u8>, String> {
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    let start = Instant::now();
    let mut stdout = child
        .stdout
        .take()
        .expect("piped stdout")
        .take(8 * 1024 * 1024);
    let (send, recv) = std::sync::mpsc::channel();
    let reader = std::thread::Builder::new().spawn(move || {
        let mut bytes = Vec::new();
        let _ = send.send(stdout.read_to_end(&mut bytes).map(|_| bytes));
    });
    let result = (|| {
        let _reader = reader.map_err(|e| e.to_string())?;
        let mut bytes = None;
        while !stop() && start.elapsed() < timeout {
            if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
                if !status.success() {
                    return Err(format!("camera face query exited {status}"));
                }
                if let Some(output) = bytes {
                    return Ok(output);
                }
            }
            if bytes.is_some() {
                std::thread::sleep(Duration::from_millis(20));
            } else {
                match recv.recv_timeout(Duration::from_millis(25)) {
                    Ok(result) => bytes = Some(result.map_err(|e| e.to_string())?),
                    Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                        return Err("camera face query unavailable".into());
                    }
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
                }
            }
        }
        Err("camera face query interrupted".into())
    })();
    if result.is_err() {
        let _ = child.kill();
        let _ = child.wait();
    }
    result
}

#[cfg(all(test, feature = "full-tests"))]
#[cfg(unix)]
#[test]
fn glow_stalled_query_is_reaped_and_can_retry() {
    let start = Instant::now();
    let mut child = Command::new("sh");
    child.args(["-c", "exec sleep 60"]);
    assert!(
        bounded(
            &mut child,
            &|| start.elapsed() >= Duration::from_millis(100),
            Duration::from_secs(30)
        )
        .is_err()
    );
    assert!(start.elapsed() < Duration::from_secs(5));
    let run = |program: &str| {
        bounded(
            Command::new("sh").args(["-c", program]),
            &|| false,
            Duration::from_millis(500),
        )
    };
    let start = Instant::now();
    assert!(run("exec sleep 60").is_err());
    assert!(start.elapsed() < Duration::from_secs(5));
    assert_eq!(run("printf done").unwrap(), b"done");
}

pub(super) fn query(image: &Path, stop: &dyn Fn() -> bool) -> Result<Option<Reading>, String> {
    let root = image.ancestors().nth(5).ok_or("missing journal")?;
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
) -> Result<Reading, String> {
    let mut child = Command::new(describe);
    // Describe must not inherit this process's consumed admission.
    #[cfg(windows)]
    for name in solstone_core_system::process::launch_only_environment_names() {
        child.env_remove(name);
    }
    #[cfg(unix)]
    solstone_core_system::process::remove_launch_only_environment(&mut child);
    child
        .arg(PHOTO_QUERY_OPTION)
        .arg(PHOTO_JOURNAL_FLAG)
        .arg(root)
        .arg(image);
    let output = bounded(&mut child, stop, Duration::from_secs(60))?;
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

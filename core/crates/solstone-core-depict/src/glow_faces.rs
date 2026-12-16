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
    let output = bounded(
        Command::new(describe)
            .arg(PHOTO_QUERY_OPTION)
            .arg(PHOTO_JOURNAL_FLAG)
            .arg(root)
            .arg(image),
        stop,
        Duration::from_secs(60),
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
    Ok(Some(Reading(q.encoder, faces)))
}

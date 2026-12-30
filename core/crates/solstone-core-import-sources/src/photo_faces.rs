// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Still-photo face detection, side-effect-free query, and entity faceprint
//! linking.
//!
//! On desktop platforms, ONNX inference runs inside the dynamically linked
//! `solstone-core-describe` sibling helper so static-musl `solstone-core`
//! binaries never load ONNX Runtime directly. On mobile platforms (iOS and
//! Android), photo face passes are disabled cleanly at compile time.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

#[cfg(not(any(target_os = "ios", target_os = "android")))]
use base64::Engine as _;
#[cfg(not(any(target_os = "ios", target_os = "android")))]
use serde::Deserialize;
use sha2::{Digest, Sha256};
use solstone_core_entity::faceprints::{
    self, Encoder, Face, FaceKey, Metadata, Source,
    photo_match::{
        MeetingFaceIndex, PhotoFaceCandidate, PhotoFaceMatch, load_meeting_face_index,
        load_meeting_face_index_among, match_photo_faces,
    },
};
use solstone_core_journal_io::{AtomicWriteOptions, atomic_replace, create_directory_with_mode};
use solstone_core_segment::photo_observation::{PhotoFaceKeyRef, PhotoFaceLink};

const PRIVATE_DIR_MODE: u32 = 0o700;
const PRIVATE_FILE_MODE: u32 = 0o600;

/// Detected face output returned by a [`PhotoFaceDetector`].
#[derive(Clone, Debug)]
pub struct DetectedPhotoFaces {
    pub encoder: Encoder,
    pub width: u32,
    pub height: u32,
    pub faces: Vec<PhotoFaceCandidate>,
}

/// Why a photo face detection produced nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PhotoFaceError {
    /// Other face work kept the model past the live wait. Nothing was checked
    /// and nothing failed; the photo can be checked again later.
    Busy,
    Failed(String),
}

impl PhotoFaceError {
    pub fn is_busy(&self) -> bool {
        matches!(self, Self::Busy)
    }
}

impl std::fmt::Display for PhotoFaceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Busy => f.write_str("face model busy with other live face work"),
            Self::Failed(detail) => f.write_str(detail),
        }
    }
}

impl std::error::Error for PhotoFaceError {}

impl From<String> for PhotoFaceError {
    fn from(detail: String) -> Self {
        Self::Failed(detail)
    }
}

impl From<&str> for PhotoFaceError {
    fn from(detail: &str) -> Self {
        Self::Failed(detail.to_owned())
    }
}

impl From<PhotoFaceError> for String {
    fn from(error: PhotoFaceError) -> Self {
        error.to_string()
    }
}

/// Per-photo detection result in a batch face query.
pub type PhotoFaceBatchResult = (PathBuf, Result<DetectedPhotoFaces, PhotoFaceError>);

/// Boundary for still-photo face detection so tests can inject deterministic
/// synthetic embeddings without requiring ONNX Runtime assets.
pub trait PhotoFaceDetector: Send + Sync {
    fn detect_photo(
        &self,
        image_path: &Path,
        journal: Option<&Path>,
        with_crops: bool,
    ) -> Result<DetectedPhotoFaces, PhotoFaceError>;

    fn detect_photos_batch(
        &self,
        image_paths: &[PathBuf],
        journal: Option<&Path>,
        with_crops: bool,
    ) -> Result<Vec<PhotoFaceBatchResult>, PhotoFaceError> {
        Ok(image_paths
            .iter()
            .map(|p| (p.clone(), self.detect_photo(p, journal, with_crops)))
            .collect())
    }
}

/// Production desktop detector invoking sibling `solstone-core-describe`.
#[derive(Debug, Default, Clone, Copy)]
pub struct SystemPhotoFaceDetector;

#[cfg(not(any(target_os = "ios", target_os = "android")))]
#[derive(Deserialize)]
struct WireEncoder {
    id: String,
    sha256: String,
    width: usize,
}

#[cfg(not(any(target_os = "ios", target_os = "android")))]
#[derive(Deserialize)]
struct WireFace {
    face_idx: usize,
    #[serde(rename = "box")]
    bbox: [f32; 4],
    det_score: f32,
    sharpness: f32,
    quality: f32,
    embedding: Vec<f32>,
    #[serde(default)]
    crop_jpeg_b64: Option<String>,
}

#[cfg(not(any(target_os = "ios", target_os = "android")))]
#[derive(Deserialize)]
struct WireQueryOutput {
    encoder: WireEncoder,
    width: u32,
    height: u32,
    faces: Vec<WireFace>,
}

#[cfg(not(any(target_os = "ios", target_os = "android")))]
#[derive(Deserialize)]
struct WireBatchEntry {
    path: String,
    #[serde(default)]
    output: Option<WireQueryOutput>,
    #[serde(default)]
    error: Option<String>,
}

#[cfg(not(any(target_os = "ios", target_os = "android")))]
fn decode_wire_output(wire: WireQueryOutput) -> Result<DetectedPhotoFaces, String> {
    let mut faces = Vec::with_capacity(wire.faces.len());
    for f in wire.faces {
        let crop_jpeg = match f.crop_jpeg_b64 {
            Some(b64) => Some(
                base64::engine::general_purpose::STANDARD
                    .decode(b64)
                    .map_err(|e| format!("invalid crop base64: {e}"))?,
            ),
            None => None,
        };
        faces.push(PhotoFaceCandidate {
            face_idx: f.face_idx,
            bbox: f.bbox,
            det_score: f.det_score,
            sharpness: f.sharpness,
            quality: f.quality,
            embedding: f.embedding,
            crop_jpeg,
        });
    }
    Ok(DetectedPhotoFaces {
        encoder: Encoder {
            id: wire.encoder.id,
            sha256: wire.encoder.sha256,
            width: wire.encoder.width,
        },
        width: wire.width,
        height: wire.height,
        faces,
    })
}

/// Classifies a failed helper run. The yield exit means other face work kept
/// the model past the live wait: busy, not a failure.
#[cfg(not(any(target_os = "ios", target_os = "android")))]
fn helper_failure(query: &str, output: &std::process::Output) -> PhotoFaceError {
    if output.status.code() == Some(solstone_core_segment::face_backfill::YIELDED) {
        return PhotoFaceError::Busy;
    }
    let stderr = String::from_utf8_lossy(&output.stderr);
    PhotoFaceError::Failed(format!(
        "{query} exited {}: {}",
        output.status,
        stderr.trim()
    ))
}

#[cfg(not(any(target_os = "ios", target_os = "android")))]
fn describe_helper_binary() -> Result<PathBuf, String> {
    if let Some(explicit) = std::env::var_os("SOLSTONE_DESCRIBE_BIN")
        && !explicit.is_empty()
    {
        return Ok(PathBuf::from(explicit));
    }
    let current = std::env::current_exe().map_err(|e| e.to_string())?;
    let name = if cfg!(windows) {
        "solstone-core-describe.exe"
    } else {
        "solstone-core-describe"
    };
    let candidate = current.with_file_name(name);
    if candidate.is_file() {
        return Ok(candidate);
    }
    // Cargo test binaries live under `target/<profile>/deps/`; look one directory up.
    if let Some(parent) = current.parent().and_then(Path::parent) {
        let sibling = parent.join(name);
        if sibling.is_file() {
            return Ok(sibling);
        }
    }
    Err(format!(
        "describe helper not found at {}",
        candidate.display()
    ))
}

impl PhotoFaceDetector for SystemPhotoFaceDetector {
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    fn detect_photo(
        &self,
        image_path: &Path,
        journal: Option<&Path>,
        with_crops: bool,
    ) -> Result<DetectedPhotoFaces, PhotoFaceError> {
        detect_photo_with(&describe_helper_binary()?, image_path, journal, with_crops)
    }

    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    fn detect_photos_batch(
        &self,
        image_paths: &[PathBuf],
        journal: Option<&Path>,
        with_crops: bool,
    ) -> Result<Vec<PhotoFaceBatchResult>, PhotoFaceError> {
        if image_paths.is_empty() {
            return Ok(Vec::new());
        }
        detect_photos_batch_with(&describe_helper_binary()?, image_paths, journal, with_crops)
    }

    #[cfg(any(target_os = "ios", target_os = "android"))]
    fn detect_photo(
        &self,
        _image_path: &Path,
        _journal: Option<&Path>,
        _with_crops: bool,
    ) -> Result<DetectedPhotoFaces, PhotoFaceError> {
        Err("photo face detection is desktop-only".into())
    }
}

#[cfg(not(any(target_os = "ios", target_os = "android")))]
fn describe_command(
    binary: &Path,
    option: &str,
    journal: Option<&Path>,
    with_crops: bool,
) -> std::process::Command {
    use solstone_core_segment::face_backfill;

    let mut cmd = std::process::Command::new(binary);
    // Describe must not inherit this process's consumed admission.
    #[cfg(windows)]
    for name in solstone_core_system::process::launch_only_environment_names() {
        cmd.env_remove(name);
    }
    cmd.arg(option);
    if with_crops {
        cmd.arg(face_backfill::PHOTO_WITH_CROPS_FLAG);
    }
    if let Some(j) = journal {
        cmd.arg(face_backfill::PHOTO_JOURNAL_FLAG).arg(j);
    }
    cmd
}

#[cfg(not(any(target_os = "ios", target_os = "android")))]
fn detect_photo_with(
    binary: &Path,
    image_path: &Path,
    journal: Option<&Path>,
    with_crops: bool,
) -> Result<DetectedPhotoFaces, PhotoFaceError> {
    let mut cmd = describe_command(
        binary,
        solstone_core_segment::face_backfill::PHOTO_QUERY_OPTION,
        journal,
        with_crops,
    );
    cmd.arg(image_path);
    let output = cmd.output().map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err(helper_failure("photo face query", &output));
    }
    let parsed: WireQueryOutput =
        serde_json::from_slice(&output.stdout).map_err(|e| e.to_string())?;
    Ok(decode_wire_output(parsed)?)
}

#[cfg(not(any(target_os = "ios", target_os = "android")))]
fn detect_photos_batch_with(
    binary: &Path,
    image_paths: &[PathBuf],
    journal: Option<&Path>,
    with_crops: bool,
) -> Result<Vec<PhotoFaceBatchResult>, PhotoFaceError> {
    use std::io::Write;
    use std::process::Stdio;

    let mut cmd = describe_command(
        binary,
        solstone_core_segment::face_backfill::PHOTO_QUERY_BATCH_OPTION,
        journal,
        with_crops,
    );
    cmd.stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = cmd.spawn().map_err(|e| e.to_string())?;
    if let Some(mut stdin) = child.stdin.take() {
        for path in image_paths {
            writeln!(stdin, "{}", path.display()).map_err(|e| e.to_string())?;
        }
    }
    let output = child.wait_with_output().map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err(helper_failure("photo face batch query", &output));
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut out = Vec::with_capacity(image_paths.len());
    for line in stdout.lines().filter(|l| !l.trim().is_empty()) {
        let entry: WireBatchEntry = serde_json::from_str(line).map_err(|e| e.to_string())?;
        let path = PathBuf::from(&entry.path);
        let res = match (entry.output, entry.error) {
            (Some(wire), _) => decode_wire_output(wire).map_err(PhotoFaceError::from),
            (None, Some(err)) => Err(PhotoFaceError::Failed(err)),
            (None, None) => Err("empty batch face query entry".into()),
        };
        out.push((path, res));
    }
    Ok(out)
}

/// Side-effect-free face query for a staged photo copy (used by photo library
/// selection to check whether someone from the owner's meeting faceprints
/// appears in a photo without writing crops, sidecars, or entity rows).
///
/// Honors both `faces.enabled` and `faces.photo_match_enabled` (desktop only).
pub fn query_photo_faces_against_journal(
    journal: &Path,
    image_path: &Path,
    detector: &dyn PhotoFaceDetector,
) -> Result<Vec<PhotoFaceMatch>, String> {
    if !faceprints::photo_faces_active(journal)? {
        return Ok(Vec::new());
    }
    let index = load_meeting_face_index(journal)?;
    if index.is_empty() {
        return Ok(Vec::new());
    }
    let detected = detector.detect_photo(image_path, Some(journal), false)?;
    match_detected_photo_faces(&index, &detected)
}

/// Side-effect-free batch face query over multiple staged photo copies.
pub fn query_photo_faces_batch_against_journal(
    journal: &Path,
    image_paths: &[PathBuf],
    detector: &dyn PhotoFaceDetector,
) -> Result<Vec<(PathBuf, Vec<PhotoFaceMatch>)>, String> {
    if image_paths.is_empty() {
        return Ok(Vec::new());
    }
    if !faceprints::photo_faces_active(journal)? {
        return Ok(image_paths
            .iter()
            .map(|p| (p.clone(), Vec::new()))
            .collect());
    }
    let index = load_meeting_face_index(journal)?;
    if index.is_empty() {
        return Ok(image_paths
            .iter()
            .map(|p| (p.clone(), Vec::new()))
            .collect());
    }
    let batch = detector.detect_photos_batch(image_paths, Some(journal), false)?;
    let mut results = Vec::with_capacity(batch.len());
    for (path, detected) in batch {
        match detected {
            Ok(det) => {
                let matches = match_detected_photo_faces(&index, &det)?;
                results.push((path, matches));
            }
            Err(_) => results.push((path, Vec::new())),
        }
    }
    Ok(results)
}

/// Match one already detected image against a validated meeting index.
pub fn match_detected_photo_faces(
    index: &MeetingFaceIndex,
    detected: &DetectedPhotoFaces,
) -> Result<Vec<PhotoFaceMatch>, String> {
    if let Some(expected) = index.encoder.as_ref()
        && expected != &detected.encoder
    {
        return Err("face encoder mismatch between meeting archive and photo detector".to_owned());
    }
    Ok(match_photo_faces(index, &detected.faces))
}

/// Outcome of running the desktop photo face pass on one kept photo segment.
#[derive(Debug, Clone, Default)]
pub struct PhotoFacePassOutcome {
    pub checked: bool,
    pub links: Vec<PhotoFaceLink>,
}

/// Run the desktop photo face pass for one kept photo segment, gated behind
/// BOTH `faces.enabled` and `faces.photo_match_enabled` (both ON by default on
/// desktop, desktop-only).
///
/// Only matched faces write a private crop under `.faces-v1-<prefix>-crops/`
/// and a `Source::Photo` row into the matched entity's `faceprints.npz`.
///
/// A busy detector is returned as [`PhotoFaceError::Busy`], unchanged.
pub fn apply_photo_face_pass(
    journal: &Path,
    segment_dir: &Path,
    day: &str,
    stream: &str,
    segment: &str,
    source_name: &str,
    detector: &dyn PhotoFaceDetector,
) -> Result<PhotoFacePassOutcome, PhotoFaceError> {
    if cfg!(any(target_os = "ios", target_os = "android")) {
        return Ok(PhotoFacePassOutcome::default());
    }
    if !faceprints::photo_faces_active(journal)? {
        return Ok(PhotoFacePassOutcome::default());
    }
    let index = load_meeting_face_index(journal)?;
    if index.is_empty() {
        return Ok(PhotoFacePassOutcome {
            checked: true,
            links: Vec::new(),
        });
    }
    let photo_path = segment_dir.join(source_name);
    if !photo_path.is_file() {
        return Ok(PhotoFacePassOutcome::default());
    }
    let detected = detector.detect_photo(&photo_path, Some(journal), true)?;
    // Detection can outlive a roster change or a cleared face archive. Bind
    // the actual crop and entity-row writes to the current matching evidence.
    let _trust =
        solstone_core_entity::hold_entity_trust_lock(journal).map_err(|e| e.to_string())?;
    if !faceprints::photo_faces_active(journal)? {
        return Ok(PhotoFacePassOutcome::default());
    }
    // One read of the journal's entities, under the lock kept to the end,
    // gives both who a face may be and the folder each match is recorded in.
    let roster = if journal.join("entities").is_dir() {
        solstone_core_entity::live_journal_entities(journal).map_err(|e| e.to_string())?
    } else {
        Vec::new()
    };
    let current = load_meeting_face_index_among(journal, &roster)?;
    let matches = match_detected_photo_faces(&current, &detected)?;
    let prefix = faceprints::accumulation::source_prefix(source_name);
    let crops_dir = segment_dir.join(format!("{prefix}-crops"));
    let segment_rel = format!("chronicle/{day}/{stream}/{segment}");
    let now = solstone_core_time::utc_rfc3339(jiff::Timestamp::now());

    let mut desired: BTreeMap<String, Vec<Face>> = BTreeMap::new();
    let mut links = Vec::with_capacity(matches.len());

    for m in matches {
        let crop_rel = if let Some(jpeg) = m.crop_jpeg.as_deref()
            && !jpeg.is_empty()
        {
            create_directory_with_mode(&crops_dir, PRIVATE_DIR_MODE).map_err(|e| e.to_string())?;
            let filename = format!("0-{}-{:x}.jpg", m.face_idx, Sha256::digest(jpeg));
            let rel = format!("{prefix}-crops/{filename}");
            atomic_replace(
                crops_dir.join(&filename),
                jpeg,
                AtomicWriteOptions {
                    mode: Some(PRIVATE_FILE_MODE),
                },
            )
            .map_err(|e| e.to_string())?;
            Some(rel)
        } else {
            None
        };

        let key = FaceKey {
            day: day.to_owned(),
            stream: stream.to_owned(),
            stream_layout: "named".to_owned(),
            segment_key: segment.to_owned(),
            source_name: source_name.to_owned(),
            frame_id: 0,
            face_idx: m.face_idx,
        };
        if let Some(c) = crop_rel.as_deref() {
            faceprints::crop_path(journal, &key, c)?;
        }
        let face_key_ref = PhotoFaceKeyRef {
            day: key.day.clone(),
            stream: key.stream.clone(),
            stream_layout: key.stream_layout.clone(),
            segment_key: key.segment_key.clone(),
            source_name: key.source_name.clone(),
            frame_id: key.frame_id,
            face_idx: key.face_idx,
        };
        let face = Face {
            embedding: m.embedding,
            metadata: Metadata {
                schema_version: 1,
                key,
                activities: BTreeSet::new(),
                source: Source::Photo,
                label_text: None,
                quality: m.quality,
                det_score: m.det_score,
                face_w: m.bbox[2],
                category: "photo".to_owned(),
                crop: crop_rel.clone(),
                added_at: now.clone(),
                rejected: false,
            },
        };
        desired.entry(m.entity_id.clone()).or_default().push(face);
        links.push(PhotoFaceLink {
            entity_id: m.entity_id,
            face_idx: m.face_idx,
            bbox: m.bbox,
            det_score: m.det_score,
            similarity: m.similarity,
            margin: m.margin,
            crop: crop_rel,
            face_key: Some(face_key_ref),
        });
    }

    faceprints::record_photo_faces_among(
        journal,
        &segment_rel,
        &detected.encoder,
        &desired,
        &roster,
    )?;
    Ok(PhotoFacePassOutcome {
        checked: true,
        links,
    })
}

#[cfg(all(test, unix, feature = "full-tests"))]
mod helper_exit_tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    fn helper(root: &Path, name: &str, code: i32) -> PathBuf {
        let path = root.join(name);
        std::fs::write(&path, format!("#!/bin/sh\ncat >/dev/null\nexit {code}\n")).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        path
    }

    #[test]
    fn a_yielding_helper_reports_busy_for_every_candidate() {
        let root = tempfile::tempdir().unwrap();
        let yielding = helper(
            root.path(),
            "yielding",
            solstone_core_segment::face_backfill::YIELDED,
        );
        let photos = [root.path().join("one.jpg"), root.path().join("two.jpg")];
        assert_eq!(
            detect_photo_with(&yielding, &photos[0], Some(root.path()), true).unwrap_err(),
            PhotoFaceError::Busy
        );
        assert_eq!(
            detect_photos_batch_with(&yielding, &photos, Some(root.path()), true).unwrap_err(),
            PhotoFaceError::Busy
        );

        // Any other exit stays an ordinary failure.
        let failing = helper(root.path(), "failing", 1);
        assert!(matches!(
            detect_photo_with(&failing, &photos[0], Some(root.path()), true),
            Err(PhotoFaceError::Failed(_))
        ));
        assert!(matches!(
            detect_photos_batch_with(&failing, &photos, Some(root.path()), true),
            Err(PhotoFaceError::Failed(_))
        ));
    }
}

#[cfg(windows)]
#[cfg(all(test, feature = "full-tests"))]
mod launch_inheritance_tests {
    use super::*;
    use std::process::Command;

    /// Re-enter this test in a parent with a consumed launch descriptor, then
    /// run the real photo queries against a stand-in describe.
    #[test]
    fn a_photo_face_query_does_not_receive_its_parents_launch_admission() {
        const CHILD: &str = "SOLSTONE_PHOTO_FACES_INHERITANCE_TEST";
        const VALUE: &str = "SOLSTONE_PHOTO_FACES_PARENT_VALUE";
        const LAUNCH: &str = "SOL_WINDOWS_LAUNCH";

        if std::env::var_os(CHILD).is_none() {
            let output = Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "photo_faces::launch_inheritance_tests::a_photo_face_query_does_not_receive_its_parents_launch_admission",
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
        let found = r#"{"encoder":{"id":"stand-in","sha256":"00","width":128},"width":8,"height":8,"faces":[]}"#;
        let describe = |name: &str, read: &str, answer: &str| {
            let path = root.path().join(name);
            std::fs::write(
                &path,
                format!(
                    "@echo off\r\nif defined {LAUNCH} exit /b 78\r\nif not \"%{VALUE}%\"==\"kept\" exit /b 71\r\n{read}echo {answer}\r\n"
                ),
            )
            .unwrap();
            path
        };
        let one = describe("one.cmd", "", found);
        let many = describe(
            "many.cmd",
            "findstr \"^\" >nul\r\n",
            &format!(r#"{{"path":"one.jpg","output":{found}}}"#),
        );
        let photo = root.path().join("one.jpg");
        let read = detect_photo_with(&one, &photo, Some(root.path()), true).unwrap();
        assert_eq!(read.encoder.id, "stand-in");
        let read = detect_photos_batch_with(&many, &[photo], Some(root.path()), true).unwrap();
        assert_eq!(read[0].1.as_ref().unwrap().encoder.id, "stand-in");
    }
}

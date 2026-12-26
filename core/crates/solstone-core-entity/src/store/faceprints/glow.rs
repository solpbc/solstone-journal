// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A front-camera sample belongs to its segment for its entire lifetime.
//! A meeting match is only a reference. It cannot add evidence to a person.
use super::{Encoder, WIDTH, photo_match::*, valid_embedding};
use serde::{Deserialize, Serialize};
use solstone_core_segment::glow::{Glow, live};
use std::path::Path;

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
        image.with_extension("gfaces"),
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
            let p = solstone_core_segment::glow::private_file(&dir.join(&m.file), "gfaces")?;
            let r: Reading =
                serde_json::from_str(&solstone_core_journal_io::read_optional_text(p).ok()??)
                    .ok()?;
            let v = r.owner?;
            (r.encoder.width == WIDTH && valid_embedding(&v)).then_some((r.encoder, v))
        })
}

pub fn taught_face(dir: &Path, g: &Glow) -> bool {
    samples(dir, g).next().is_some()
}

/// Whether at least one live (non-trashed) Glow currently supplies a valid
/// single-face front-camera owner faceprint matching `encoder`.
pub fn owner_faceprint_active(journal: &Path, encoder: &Encoder) -> bool {
    let mut expected = Some(encoder.clone());
    with_glows(journal, &mut expected, None).is_some()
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

#[cfg(all(test, feature = "full-tests"))]
#[allow(clippy::disallowed_methods, clippy::unwrap_used)]
mod disk_tests {
    use super::*;
    use sha2::{Digest, Sha256};
    use std::fs;

    fn test_encoder(id: &str) -> Encoder {
        Encoder {
            id: id.into(),
            sha256: "a".repeat(64),
            width: WIDTH,
        }
    }

    fn test_candidate(dim: usize) -> PhotoFaceCandidate {
        let mut embedding = vec![0.0_f32; WIDTH];
        embedding[dim] = 1.0;
        PhotoFaceCandidate {
            face_idx: 0,
            bbox: [0.0, 0.0, 64.0, 64.0],
            det_score: 0.95,
            sharpness: 200.0,
            quality: 0.9,
            embedding,
            crop_jpeg: None,
        }
    }

    fn write_published_glow(
        root: &Path,
        id: &str,
        key: &str,
        frames: &[(&str, u64, &[u8])],
    ) -> std::path::PathBuf {
        use serde_json::json;
        let hash = |bytes: &[u8]| format!("{:x}", Sha256::digest(bytes));
        let day = "20260102";
        let stream = "phone_glow_2";
        let dir = root.join("chronicle").join(day).join(stream).join(key);
        let receipts = root.join("config/glow/received");
        fs::create_dir_all(&dir).unwrap();
        fs::create_dir_all(&receipts).unwrap();
        let mut files = Vec::new();
        let mut media = Vec::new();
        for (i, (kind, at_ms, bytes)) in frames.iter().enumerate() {
            let name = format!("glow-{i}.gframe");
            fs::write(dir.join(&name), bytes).unwrap();
            media.push(json!({"file": name, "kind": kind, "at_ms": at_ms}));
            files.push(json!({"written": name, "size": bytes.len(), "sha256": hash(bytes)}));
        }
        let manifest = json!({
            "id": id,
            "source": "glow",
            "owner": true,
            "opened_at": "2026-01-02T12:00:00Z",
            "duration_ms": 60_000,
            "text": "",
            "typing_ms": [],
            "media": media
        })
        .to_string();
        files.push(json!({
            "written": "glow.json",
            "size": manifest.len(),
            "sha256": hash(manifest.as_bytes())
        }));
        fs::write(dir.join("glow.json"), &manifest).unwrap();
        let event = json!({
            "record_type": "device_ingest",
            "source": "glow",
            "stream": stream,
            "segment": key,
            "day": day,
            "cid": "phone",
            "files": files
        });
        fs::write(dir.join("events.jsonl"), format!("{event}\n")).unwrap();
        fs::write(
            receipts.join(id),
            json!({"done": true, "day": day, "stream": stream, "key": key, "cid": "phone"})
                .to_string(),
        )
        .unwrap();
        dir
    }

    #[test]
    fn owner_faceprint_active_tracks_live_glow_encoder_and_feature_gate() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let enc = test_encoder("sface-v1");
        let other_enc = test_encoder("sface-other");

        // No Glow yet -> always false.
        assert!(!owner_faceprint_active(root, &enc));

        // Glow with corrupt, mismatched-encoder, rear-only, and 2-face front frames -> false.
        let bad_dir = write_published_glow(
            root,
            "00000000-0000-4000-8000-000000000010",
            "100000_60",
            &[
                ("front", 100, b"frame-corrupt"),
                ("front", 200, b"frame-mismatch"),
                ("front", 300, b"frame-two-faces"),
                ("rear", 400, b"frame-rear"),
            ],
        );
        fs::write(bad_dir.join("glow-0.gfaces"), b"{not json").unwrap();
        record(
            root,
            &bad_dir.join("glow-1.gframe"),
            true,
            other_enc.clone(),
            &[test_candidate(0)],
        )
        .unwrap();
        record(
            root,
            &bad_dir.join("glow-2.gframe"),
            true,
            enc.clone(),
            &[test_candidate(0), test_candidate(1)],
        )
        .unwrap();
        record(
            root,
            &bad_dir.join("glow-3.gframe"),
            false,
            enc.clone(),
            &[test_candidate(0)],
        )
        .unwrap();
        assert!(!owner_faceprint_active(root, &enc));

        // Add a second live Glow with a valid single-face front-camera .gfaces matching `enc`.
        let good_dir = write_published_glow(
            root,
            "00000000-0000-4000-8000-000000000011",
            "110000_60",
            &[("front", 100, b"frame-valid")],
        );
        record(
            root,
            &good_dir.join("glow-0.gframe"),
            true,
            enc.clone(),
            &[test_candidate(0)],
        )
        .unwrap();

        if !solstone_core_segment::glow::ENABLED {
            // Without `glow-dev`, owner_faceprint_active always fails closed.
            assert!(!owner_faceprint_active(root, &enc));
            return;
        }

        // Valid live Glow alongside the corrupt/mismatched Glow -> true for `enc`, false for `other_enc`.
        assert!(owner_faceprint_active(root, &enc));
        assert!(!owner_faceprint_active(root, &test_encoder("sface-unused")));

        // Turning faces off disables Glow faceprint activation.
        fs::create_dir_all(root.join("config")).unwrap();
        fs::write(
            root.join("config/journal.json"),
            br#"{"faces":{"enabled":false}}"#,
        )
        .unwrap();
        assert!(!owner_faceprint_active(root, &enc));
        fs::write(
            root.join("config/journal.json"),
            br#"{"faces":{"enabled":true}}"#,
        )
        .unwrap();
        assert!(owner_faceprint_active(root, &enc));

        // Trashing/removing the valid Glow immediately deactivates it; restoring re-activates it.
        let moved = root.join("trashed-glow");
        fs::rename(&good_dir, &moved).unwrap();
        assert!(!owner_faceprint_active(root, &enc));
        fs::rename(&moved, &good_dir).unwrap();
        assert!(owner_faceprint_active(root, &enc));
    }

    /// The trash holds and gives back a segment, with no references to heal.
    struct Segments;
    impl solstone_core_trash::Hold for Segments {
        fn check(&self) -> Result<(), String> {
            Ok(())
        }
    }
    impl solstone_core_trash::Kind for Segments {
        fn handles(&self, _: &solstone_core_removals::Unit) -> bool {
            true
        }
        fn hold<'a>(
            &'a self,
            _: &Path,
            _: &solstone_core_trash::Item,
        ) -> Result<Box<dyn solstone_core_trash::Hold + 'a>, String> {
            Ok(Box::new(Segments))
        }
        fn present(&self, journal: &Path, path: &str) -> bool {
            journal.join(path).exists()
        }
        fn references(
            &self,
            _: &Path,
            _: &solstone_core_trash::Item,
            _: solstone_core_trash::Change,
            _: &[String],
        ) -> Result<(), String> {
            Ok(())
        }
    }

    fn faces(root: &Path, on: bool) {
        fs::create_dir_all(root.join("config")).unwrap();
        fs::write(
            root.join("config/journal.json"),
            serde_json::json!({"faces": {"enabled": on}}).to_string(),
        )
        .unwrap();
    }

    /// A Glow whose first frame taught the owner's face and whose second only
    /// recognized somebody.
    fn taught(root: &Path, enc: &Encoder) -> std::path::PathBuf {
        fs::create_dir_all(root.join("entities")).unwrap();
        faces(root, true);
        let dir = write_published_glow(
            root,
            "00000000-0000-4000-8000-000000000012",
            "120000_60",
            &[("front", 100, b"selfie"), ("rear", 200, b"somebody")],
        );
        record(
            root,
            &dir.join("glow-0.gframe"),
            true,
            enc.clone(),
            &[test_candidate(0)],
        )
        .unwrap();
        fs::write(
            dir.join("glow-1.gfaces"),
            serde_json::json!({"encoder": enc, "owner": null, "known": ["ada"]}).to_string(),
        )
        .unwrap();
        dir
    }

    /// Every file but the lock files a claim leaves behind.
    fn files(dir: &Path) -> std::collections::BTreeMap<String, Vec<u8>> {
        fs::read_dir(dir)
            .unwrap()
            .map(|entry| entry.unwrap())
            .map(|entry| (entry.file_name().into_string().unwrap(), entry.path()))
            .filter(|(name, _)| !name.ends_with(".lock"))
            .map(|(name, path)| (name, fs::read(path).unwrap()))
            .collect()
    }

    fn erase(root: &Path) -> super::super::ActionResult<usize> {
        super::super::accumulation::clear(root, solstone_core_removals::Surface::Cli)
    }

    #[test]
    fn erasing_face_data_takes_a_glows_and_nothing_else_of_it() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let enc = test_encoder("sface-v1");
        let dir = taught(root, &enc);
        for name in [
            "glow-x.gfaces",
            "glow-.gfaces",
            "notes.gfaces",
            "glow-0.gfaces.txt",
        ] {
            fs::write(dir.join(name), b"not a face file").unwrap();
        }
        if solstone_core_segment::glow::ENABLED {
            assert!(owner_faceprint_active(root, &enc));
        }
        let mut expected = files(&dir);
        expected.remove("glow-0.gfaces").unwrap();
        expected.remove("glow-1.gfaces").unwrap();

        faces(root, false);
        assert_eq!(erase(root).unwrap(), 2);
        assert_eq!(files(&dir), expected);
        assert_eq!(erase(root).unwrap(), 0);
        faces(root, true);
        assert!(!owner_faceprint_active(root, &enc));
    }

    #[test]
    fn a_glow_recovered_after_face_data_was_erased_brings_no_face_back() {
        for erased in [true, false] {
            let temp = tempfile::tempdir().unwrap();
            let root = temp.path();
            let enc = test_encoder("sface-v1");
            let dir = taught(root, &enc);
            let mut expected = files(&dir);
            let item = solstone_core_trash::detach(
                root,
                &Segments,
                solstone_core_removals::Unit::Segment {
                    day: "20260102".into(),
                    stream: "phone_glow_2".into(),
                    segment: "120000_60".into(),
                },
                solstone_core_removals::Action::SegmentDelete,
                solstone_core_removals::Surface::Cli,
                vec!["chronicle/20260102/phone_glow_2/120000_60".into()],
            )
            .unwrap();
            assert!(!dir.exists());
            if erased {
                faces(root, false);
                assert_eq!(erase(root).unwrap(), 2);
                faces(root, true);
                expected.remove("glow-0.gfaces").unwrap();
                expected.remove("glow-1.gfaces").unwrap();
            }
            solstone_core_trash::attach(
                root,
                &[&Segments],
                &item.id,
                solstone_core_removals::Action::SegmentDelete,
                solstone_core_removals::Surface::Cli,
            )
            .unwrap();
            assert_eq!(files(&dir), expected);
            if solstone_core_segment::glow::ENABLED {
                assert!(solstone_core_segment::glow::load(&dir).is_some());
                assert_eq!(owner_faceprint_active(root, &enc), !erased);
            }
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_linked_glow_face_file_stops_the_erase_and_keeps_its_target() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let dir = taught(root, &test_encoder("sface-v1"));
        let target = root.join("protected");
        fs::write(&target, b"keep this owner data").unwrap();
        fs::remove_file(dir.join("glow-0.gfaces")).unwrap();
        std::os::unix::fs::symlink(&target, dir.join("glow-0.gfaces")).unwrap();
        faces(root, false);
        assert!(erase(root).is_err());
        assert_eq!(fs::read(&target).unwrap(), b"keep this owner data");
    }

    #[test]
    fn erasing_face_data_waits_for_a_glow_frame_that_is_being_read() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let dir = taught(root, &test_encoder("sface-v1"));
        faces(root, false);
        let reading =
            solstone_core_segment::output_attempt::OutputClaims::discover(&dir, Default::default())
                .unwrap();
        assert!(matches!(
            erase(root),
            Err(super::super::ActionError::BusySource(_))
        ));
        assert!(dir.join("glow-0.gfaces").exists());
        drop(reading);
        assert_eq!(erase(root).unwrap(), 2);
        assert!(!dir.join("glow-0.gfaces").exists());
    }
}

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A single lazy camera plan per Sense admission. A plan may save work only
//! for an unchanged, verified original that has never had an output.
mod selection;

use super::{
    AtomicWriteOptions, InputObservation, LockOptions, OutputClaims, attempted_at, glow_faces,
    json, vocab, write_jsonl,
};
use selection::{Frame, select};
use sha2::{Digest, Sha256};
use solstone_core_segment::glow;
use solstone_core_system::work_retry;
use std::{collections::HashMap, fs, path::Path, sync::OnceLock};

#[derive(Default)]
pub struct Plan(OnceLock<HashMap<String, Skip>>);

struct Skip {
    digest: [u8; 32],
    selfie: bool,
}

#[derive(Default)]
struct Run {
    front: bool,
    second: u64,
    items: Vec<(String, [u8; 32])>,
    frames: Vec<Frame>,
}

impl Run {
    fn finish(&mut self, skips: &mut HashMap<String, Skip>) {
        if self.frames.is_empty() {
            return;
        }
        let keep = select(&self.frames, self.front);
        // Preserve an early and late chance to learn a single clear face,
        // even if the sharpest scene representative had none.
        let mut extra = Vec::new();
        if self.front {
            let candidates = (0..self.frames.len())
                .filter(|i| !keep.contains(i) && self.frames[*i].quality.is_some());
            for part in [false, true] {
                let best = candidates
                    .clone()
                    .filter(|&i| (2 * i >= self.frames.len()) == part)
                    .max_by(|&i, &j| {
                        self.frames[i]
                            .quality
                            .partial_cmp(&self.frames[j].quality)
                            .unwrap()
                    });
                if let Some(i) = best {
                    extra.push(i);
                }
            }
        }
        for (i, (name, digest)) in self.items.drain(..).enumerate() {
            if !keep.contains(&i) {
                skips.insert(
                    name,
                    Skip {
                        digest,
                        selfie: extra.contains(&i),
                    },
                );
            }
        }
        self.frames.clear();
    }
}

fn plan(dir: &Path, stop: &dyn Fn() -> bool) -> HashMap<String, Skip> {
    let mut skips = HashMap::new();
    let mut run = Run::default();
    glow::visit_camera_frames(dir, |item, bytes| {
        if stop() {
            return false;
        }
        let front = item.kind == "front";
        let second = item.at_ms / 1000;
        // At most five minutes of thumbnails in memory at a time.
        if front != run.front || second != run.second + 1 || run.frames.len() == 300 {
            run.finish(&mut skips);
        }
        if let Some(bytes) = bytes
            && let Some(frame) = Frame::decode(bytes)
        {
            run.frames.push(frame);
            run.items
                .push((item.file.clone(), Sha256::digest(bytes).into()));
        } else {
            run.finish(&mut skips);
        }
        run.front = front;
        run.second = second;
        true
    });
    if stop() {
        return HashMap::new();
    }
    run.finish(&mut skips);
    skips
}

use solstone_core_system::face_query::QueryError;

#[derive(Debug, PartialEq, Eq)]
pub enum SkipOutcome {
    Finished,
    Busy,
}

impl Plan {
    /// None sends the original to ordinary depict, including failure publication.
    pub fn finish_if_skipped(&self, path: &Path, stop: &dyn Fn() -> bool) -> Option<SkipOutcome> {
        self.finish(path, stop, |p| glow_faces::query(p, stop))
    }

    fn finish(
        &self,
        path: &Path,
        stop: &dyn Fn() -> bool,
        query: impl FnOnce(&Path) -> Result<Option<glow_faces::Reading>, QueryError>,
    ) -> Option<SkipOutcome> {
        let dir = path.parent()?;
        let name = path.file_name()?.to_str()?;
        let skip = self.0.get_or_init(|| plan(dir, stop)).get(name)?;
        let output = glow::output(path);
        let claims = OutputClaims::acquire([output.clone()], LockOptions::default()).ok()?;
        if fs::symlink_metadata(&output).err()?.kind() != std::io::ErrorKind::NotFound || stop() {
            return None;
        }
        let root = path.ancestors().nth(5)?;
        let unit = work_retry::raw::unit_for_output(root, &output, vocab::HANDLER_DEPICT).ok()?;
        if work_retry::read(root, &unit.id().ok()?).ok()?.is_some() {
            return None;
        }
        let input = InputObservation::capture_checked(&claims, path, stop).ok()?;
        if input.input_sha256() != skip.digest {
            return None;
        }
        let face = if skip.selfie {
            match query(path) {
                Ok(reading) => reading,
                Err(QueryError::Busy) => return Some(SkipOutcome::Busy),
                Err(QueryError::Failed(_)) => return None,
            }
        } else {
            None
        };
        let _guard = input.commit_checked(&claims, stop).ok()?;
        if let Some(face) = face {
            face.record(path, true).ok()?;
        }
        if stop() {
            return None;
        }
        let header = json!({"raw":name,"kind":"image","_solstone_processing":{
            "schema":vocab::SCHEMA,"handler":vocab::HANDLER_DEPICT,"state":vocab::STATE_EMPTY,
            "input_size":input.input_size(),"attempted_at":attempted_at(),"reason_code":vocab::REASON_OK,
            "glow_selection_v1": if skip.selfie {"face_only"} else {"skip"},
            "input_sha256":skip.digest.iter().map(|byte|format!("{byte:02x}")).collect::<String>()
        }});
        write_jsonl(&output, [header], AtomicWriteOptions::default())
            .ok()
            .map(|_| SkipOutcome::Finished)
    }
}

#[cfg(all(test, feature = "glow-dev"))]
mod tests {
    use super::*;
    use solstone_core_processing_record::{
        TerminalProofOutcome, evaluate_terminal_proof, read_processing_record_header,
    };
    const A: &[u8] = include_bytes!("../../../fixtures/glow/parking_spot.jpg");
    const B: &[u8] = include_bytes!("../../../fixtures/glow/product_shelf.jpg");

    #[test]
    fn distinct_lenses_gaps_and_a_one_second_return_survive_partial_repair() {
        let root = tempfile::tempdir().unwrap();
        let dir = glow::fixture_frames(
            root.path(),
            &[
                ("rear", 100, A),
                ("front", 200, A),
                ("rear", 1100, A),
                ("front", 1200, A),
                ("rear", 2100, B),
                ("rear", 3100, A),
                ("front", 3200, A),
                ("rear", 4100, A),
                ("rear", 5100, b"bad"),
                ("rear", 6100, A),
            ],
        );
        let file = |i| dir.join(format!("glow-{i}.gframe"));
        let before = plan(&dir, &|| false);
        for i in [0, 1, 4, 5, 6, 8, 9] {
            assert!(!before.contains_key(&format!("glow-{i}.gframe")), "{i}");
        }
        assert_eq!(before.len(), 3);
        assert!(!before["glow-2.gframe"].selfie);
        let first = Plan::default();
        assert_eq!(
            first.finish_if_skipped(&file(2), &|| false),
            Some(SkipOutcome::Finished)
        );
        let out = glow::output(file(2));
        let proof = read_processing_record_header(&out).unwrap();
        assert_eq!(proof["state"], vocab::STATE_EMPTY);
        assert_eq!(
            evaluate_terminal_proof(Some(&proof), vocab::HANDLER_DEPICT, A.len() as u64),
            TerminalProofOutcome::Held
        );
        let second = Plan::default();
        assert_eq!(second.finish_if_skipped(&file(2), &|| false), None);
        assert_eq!(
            second.finish_if_skipped(&file(7), &|| false),
            Some(SkipOutcome::Finished)
        );
        assert_eq!(read_processing_record_header(&out).unwrap(), proof);
        assert!(
            second
                .finish(&file(3), &|| false, |_| Err(QueryError::Failed(
                    "interrupted".into()
                )))
                .is_none()
        );
        assert!(!glow::output(file(3)).exists());
        assert_eq!(
            second.finish(&file(3), &|| false, |_| Err(QueryError::Busy)),
            Some(SkipOutcome::Busy)
        );
        assert!(!glow::output(file(3)).exists());
        let recovered = Plan::default();
        assert!(
            recovered
                .finish(&file(3), &|| false, |_| Ok(None))
                .is_some()
        );
        assert!(glow::lines(&dir).unwrap().is_empty());
    }

    #[test]
    #[allow(clippy::disallowed_methods)] // Simulate replacement in a disposable journal.
    fn never_certify_a_changed_or_previously_attempted_frame() {
        let root = tempfile::tempdir().unwrap();
        let dir = glow::fixture_frames(
            root.path(),
            &[("front", 0, A), ("front", 1000, A), ("front", 2000, A)],
        );
        let first = dir.join("glow-0.gframe");
        let last = dir.join("glow-2.gframe");
        let plan = Plan::default();
        let saved = glow::output(&first);
        fs::write(&saved, "prior attempt").unwrap();
        assert_eq!(plan.finish_if_skipped(&first, &|| false), None);
        assert_eq!(fs::read_to_string(saved).unwrap(), "prior attempt");
        assert!(
            plan.finish(&last, &|| false, |path| {
                let mut bytes = A.to_vec();
                bytes[50] ^= 1;
                fs::write(path, bytes).unwrap();
                Ok(None)
            })
            .is_none()
        );
        assert!(!glow::output(&last).exists());
        assert_eq!(plan.finish_if_skipped(&last, &|| false), None);
    }
}

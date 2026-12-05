// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Bind saved generated words to the speaker evidence their inputs could see.
//! The stamps are local. No voice vectors, source words or candidate names are stored.

use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::path::Path;

/// Private metadata on a generated artifact, minted only by the consuming writer.
pub const RECEIPT: &str = "_speech_inputs";

/// Fingerprints of the voice-bearing sources a generation read. Non-speech
/// segments need no entry. An unreadable source cannot authorize a generation.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SpeechInputs {
    versions: BTreeMap<String, String>,
    unreadable: bool,
    legacy_risk: bool,
}

impl SpeechInputs {
    /// Compare a saved source digest without decoding label decisions. A
    /// digest match proves the complete source content is unchanged.
    pub fn segment_version(root: &Path, dir: &Path) -> Option<String> {
        Self::read_segment(root, dir, false).version()
    }

    pub fn segment(root: &Path, dir: &Path) -> Self {
        Self::read_segment(root, dir, true)
    }

    fn read_segment(root: &Path, dir: &Path, assess_risk: bool) -> Self {
        let mut result = Self::default();
        let Some(key) = super::who_spoke::relative_segment_path(root, dir).and_then(Path::to_str)
        else {
            result.unreadable = true;
            return result;
        };
        match super::who_spoke::derivation_version(dir, assess_risk) {
            Ok(Some((hash, legacy_risk))) => {
                result.legacy_risk = legacy_risk;
                result.versions.insert(key.replace('\\', "/"), hash);
            }
            Ok(None) => {}
            Err(()) => result.unreadable = true,
        }
        result
    }

    pub fn extend(&mut self, other: Self) {
        self.unreadable |= other.unreadable;
        self.legacy_risk |= other.legacy_risk;
        self.versions.extend(other.versions);
    }

    pub fn missing(&mut self) {
        self.unreadable = true;
    }

    pub fn version(&self) -> Option<String> {
        if self.unreadable {
            return None;
        }
        let mut digest = Sha256::new();
        digest.update(b"matched-speech-v1\0");
        for (key, value) in &self.versions {
            digest.update(key.as_bytes());
            digest.update([0]);
            digest.update(value.as_bytes());
        }
        Some(format!("{:x}", digest.finalize()))
    }

    pub fn legacy_risk(&self) -> bool {
        self.unreadable || self.legacy_risk
    }

    pub fn voice_bearing(&self) -> bool {
        self.unreadable || !self.versions.is_empty()
    }

    /// The receipt binds both the evidence version and the exact output.
    pub fn admits(&self, value: &Value, proof: Option<&Value>) -> bool {
        match proof {
            None => !self.legacy_risk(),
            Some(proof) => self.version().is_some_and(|version| {
                proof
                    .as_str()
                    .is_some_and(|saved| saved == Self::receipt(&version, value))
            }),
        }
    }

    pub fn receipt(version: &str, value: &Value) -> String {
        let mut digest = Sha256::new();
        digest.update(version.as_bytes());
        digest.update(serde_json::to_vec(value).expect("a JSON value serializes"));
        format!("{:x}", digest.finalize())
    }

    pub fn admits_field(&self, fields: &Map<String, Value>, field: &str) -> bool {
        fields
            .get(field)
            .is_some_and(|value| self.admits(value, fields.get(RECEIPT).and_then(|r| r.get(field))))
    }

    /// Redact only generated fields whose old speaker inputs cannot be proved.
    /// Use the same projection for composition, public sharing and edge indexing.
    pub fn project_activity(&self, row: &mut Map<String, Value>) {
        use solstone_core_format::content::activity_field_held;
        let own = row.get("source").and_then(Value::as_str) == Some("user");
        for field in [
            "story",
            "relations",
            "title",
            "description",
            "details",
            "topics",
        ] {
            if !(own && matches!(field, "title" | "description" | "details"))
                && !activity_field_held(row, field)
                && !self.admits_field(row, field)
            {
                row.remove(field);
            }
        }
        if activity_field_held(row, "participation") {
            return;
        }
        if let Some(parts) = row.get_mut("participation").and_then(Value::as_array_mut) {
            parts.retain(|part| {
                let Some(obj) = part.as_object() else {
                    return false;
                };
                if solstone_core_format::content::read_from_exchange(obj) {
                    return true;
                }
                if matches!(
                    obj.get("source").and_then(Value::as_str),
                    Some("screen" | "calendar" | "face" | "user")
                ) {
                    return true;
                }
                let mut unsealed = obj.clone();
                let proof = unsealed.remove(RECEIPT);
                self.admits(&Value::Object(unsealed), proof.as_ref())
            });
        }
    }

    pub fn for_activity(root: &Path, day: &str, row: &Map<String, Value>) -> Self {
        if solstone_core_format::content::is_body_record(row)
            || solstone_core_format::content::is_strava_reading(row)
        {
            return Self::default();
        }
        let stream = solstone_core_segment::effective_activity_stream(root, day, row);
        if stream.is_none() {
            // Older unanchored work, calendar and body rows often carry a time
            // key with no recording. Keep their independent activity metadata.
            // A saved receipt, a conversation or voice participant is evidence
            // that an absent recording previously informed these words.
            let voice_history = row.contains_key(RECEIPT)
                || matches!(
                    row.get("activity").and_then(Value::as_str),
                    Some("meeting" | "conversation" | "call")
                )
                || row
                    .get("story")
                    .and_then(|s| s.get("talent"))
                    .and_then(Value::as_str)
                    == Some("conversation")
                || row
                    .get("participation")
                    .and_then(Value::as_array)
                    .is_some_and(|parts| {
                        parts.iter().any(|p| {
                            p.get(RECEIPT).is_some()
                                || matches!(
                                    p.get("source").and_then(Value::as_str),
                                    Some("voice" | "audio" | "speaker_label")
                                )
                        })
                    });
            if !voice_history {
                return Self::default();
            }
        }
        let stream = stream.unwrap_or(solstone_core_journal_io::paths::DEFAULT_STREAM);
        let mut result = Self::default();
        for key in row
            .get("segments")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let Some(key) = key.as_str() else {
                result.missing();
                continue;
            };
            if ![day, stream, key].iter().all(|part| {
                !part.is_empty() && !part.contains(['/', '\\']) && *part != "." && *part != ".."
            }) {
                result.missing();
                continue;
            }
            match solstone_core_segment::SegmentDir::resolve_live(root, day, key, stream) {
                Ok(dir) => result.extend(Self::segment(root, dir.path())),
                Err(_) => result.missing(),
            }
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn replacing_the_encoder_at_the_same_path_invalidates_a_matched_generation() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("chronicle/20261204/watch/090000_300");
        std::fs::create_dir_all(dir.join("talents")).unwrap();
        std::fs::write(
            dir.join("audio.jsonl"),
            r#"{"start":"00:00:00","text":"Hello"}"#,
        )
        .unwrap();
        std::fs::write(dir.join("talents/speaker_labels.json"),r#"{"labels":[{"sentence_id":1,"speaker":"guest","confidence":"high","method":"acoustic","attribution_policy":2}]}"#).unwrap();
        let archive = |name| {
            let mut zip =
                zip::ZipWriter::new(std::fs::File::create(dir.join("audio.npz")).unwrap());
            zip.start_file(name, zip::write::SimpleFileOptions::default())
                .unwrap();
            zip.finish().unwrap();
        };
        archive("encoder.npy");
        let archive_len = std::fs::metadata(dir.join("audio.npz")).unwrap().len();
        let before = SpeechInputs::segment(root.path(), &dir);
        assert!(!before.legacy_risk());
        archive("retired.npy");
        assert_eq!(
            std::fs::metadata(dir.join("audio.npz")).unwrap().len(),
            archive_len
        );
        let after = SpeechInputs::segment(root.path(), &dir);
        assert!(after.legacy_risk());
        assert_ne!(before.version(), after.version());
    }

    #[test]
    fn old_matched_only_words_survive_but_tentative_changes_invalidate_saved_voices() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("chronicle/20261204/watch/090000_300");
        std::fs::create_dir_all(dir.join("talents")).unwrap();
        let path = dir.join("talents/speaker_labels.json");
        let labels = |confidence| {
            json!({"labels":[{"sentence_id":1,"speaker":"guest","method":"acoustic","confidence":confidence,"attribution_policy":2}]}).to_string()
        };
        std::fs::write(&path, labels("high")).unwrap();
        let before = SpeechInputs::segment(root.path(), &dir);
        let old = json!("A guest promised to call");
        assert!(before.admits(&old, None));
        let proof = json!(SpeechInputs::receipt(&before.version().unwrap(), &old));
        std::fs::write(&path, labels("medium")).unwrap();
        let after = SpeechInputs::segment(root.path(), &dir);
        assert!(!after.admits(&old, None));
        assert!(!after.admits(&old, Some(&proof)));
        let anonymous = json!("Someone promised to call");
        let revised = json!(SpeechInputs::receipt(&after.version().unwrap(), &anonymous));
        assert!(after.admits(&anonymous, Some(&revised)));
        assert!(!after.admits(&old, Some(&revised)));
        let mut row = json!({"source":"user","title":"I wrote this","story":{"body":"old generated text"},"participation":[{"source":"voice","name":"guest"},{"source":"screen","name":"Independent"}]}).as_object().unwrap().clone();
        after.project_activity(&mut row);
        assert_eq!(row["title"], "I wrote this");
        assert!(!row.contains_key("story"));
        assert_eq!(
            row["participation"],
            json!([{"source":"screen","name":"Independent"}])
        );
    }

    #[test]
    fn prose_from_a_recording_saved_before_the_policy_keeps_its_standing_until_rejudged() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("chronicle/20261204/watch/090000_300");
        std::fs::create_dir_all(dir.join("talents")).unwrap();
        let path = dir.join("talents/speaker_labels.json");
        let old = json!("A guest promised to call");
        let mut activity = json!({"title":"Call with the guest","story":{"body":"A guest promised to call"},"participation":[{"source":"voice","name":"guest"}]}).as_object().unwrap().clone();
        let earlier = json!({"labels":[
            {"sentence_id":1,"speaker":"guest","method":"acoustic","confidence":"high"},
            {"sentence_id":2,"speaker":"owner","method":"owner_centroid","confidence":"low"},
            {"sentence_id":3,"speaker":"guest","method":"acoustic","confidence":"medium"},
            {"sentence_id":4,"speaker":"guest","method":"structural_single_speaker","confidence":"high"},
            {"sentence_id":5,"speaker":"guest","method":"acoustic","confidence":"high","acoustic_margin_declined":true}
        ]});
        std::fs::write(&path, earlier.to_string()).unwrap();
        let kept = SpeechInputs::segment(root.path(), &dir);
        assert!(!kept.legacy_risk());
        assert!(kept.admits(&old, None));
        let unchanged = activity.clone();
        kept.project_activity(&mut activity);
        assert_eq!(activity, unchanged);

        // Once judged under the policy, a suggestion holds the old words.
        std::fs::write(
            &path,
            json!({"attribution_policy":2,"labels":[
                {"sentence_id":1,"speaker":null,"candidate":"guest","method":"acoustic","confidence":"medium","attribution_policy":2}
            ]})
            .to_string(),
        )
        .unwrap();
        let held = SpeechInputs::segment(root.path(), &dir);
        assert!(held.legacy_risk());
        assert!(!held.admits(&old, None));
        held.project_activity(&mut activity);
        assert!(!activity.contains_key("story"));
        assert!(!activity.contains_key("title"));
        assert_eq!(activity["participation"], json!([]));

        let keyless =
            json!({"sentence_id":1,"speaker":"guest","method":"acoustic","confidence":"medium"});
        for (name, labels) in [
            // A row restored without the field into a judged file.
            (
                "judged file",
                json!({"attribution_policy":2,"labels":[keyless.clone()]}),
            ),
            // Other reasons to doubt an earlier file still hold its words.
            (
                "duplicate line",
                json!({"labels":[keyless.clone(), keyless.clone()]}),
            ),
            (
                "other source",
                json!({"source":"audio","labels":[keyless.clone()]}),
            ),
        ] {
            std::fs::write(&path, labels.to_string()).unwrap();
            let held = SpeechInputs::segment(root.path(), &dir);
            assert!(held.legacy_risk(), "{name}");
            assert!(!held.admits(&old, None), "{name}");
        }
    }
}

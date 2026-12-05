// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Check the effective machine attribution before admitting a voice example.
//! Old journals also have independently enrolled voices without a labels row.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use solstone_core_journal_io::durability::{ArtifactId, DurableObservation, observe_json_durable};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct TrainingLabels {
    strict: bool,
    source: Option<String>,
    blocked: BTreeSet<i64>,
    named: BTreeMap<i64, String>,
}

impl TrainingLabels {
    pub(crate) fn read(dir: &Path) -> Self {
        let path = solstone_core_speaker_id::labels::labels_path(dir);
        match observe_json_durable::<Value>(ArtifactId::SegmentSpeakerLabels, &path) {
            DurableObservation::Present(value) => Self::from_segment(dir, &value),
            DurableObservation::Absent => Self::default(),
            _ => Self::unreadable(),
        }
    }

    fn unreadable() -> Self {
        Self {
            strict: true,
            ..Self::default()
        }
    }

    pub(crate) fn source(&self) -> Option<&str> {
        self.source.as_deref().filter(|source| {
            !source.is_empty()
                && Path::new(source).file_name().and_then(|s| s.to_str()) == Some(*source)
        })
    }

    pub(crate) fn from_segment(dir: &Path, payload: &Value) -> Self {
        let mut state = Self::from_payload(payload);
        if payload.get("source_sha256").is_some()
            && !solstone_core_transcripts::label_source_matches(payload, state.source(), dir)
        {
            // Keep the source so a repaired transcript invalidates this evidence.
            state.strict = true;
            state.named.clear();
        }
        state
    }

    pub(crate) fn from_payload(payload: &Value) -> Self {
        let version = payload.get("attribution_policy");
        let Some(rows) = payload.get("labels").and_then(Value::as_array) else {
            return Self::unreadable();
        };
        if version.is_some_and(|v| v.as_u64() != Some(2)) {
            return Self::unreadable();
        }
        let mut evidence = Self {
            strict: version.is_some(),
            source: payload
                .get("source")
                .and_then(Value::as_str)
                .map(str::to_owned),
            ..Self::default()
        };
        let mut seen = BTreeSet::new();
        for row in rows {
            let Some(id) = row.get("sentence_id").and_then(Value::as_i64) else {
                continue;
            };
            // A line saved before the versioned policy still reads as named,
            // but only a line judged under the policy can teach a voice.
            let speaker = row
                .as_object()
                .filter(|row| !solstone_core_speaker_id::attribution::saved_before_policy(row))
                .and_then(solstone_core_speaker_id::attribution::matched_fields);
            if !seen.insert(id) || speaker.is_none() {
                evidence.blocked.insert(id);
            } else if let Some(speaker) = speaker {
                evidence.named.insert(id, speaker.into());
            }
        }
        evidence
    }

    pub(crate) fn matches_saved_line(&self, source: &str, id: i64, speaker: &str) -> bool {
        self.source.as_deref() == Some(source)
            && self.named.contains_key(&id)
            && self.allows(Some(source), id, speaker)
    }

    pub(crate) fn allows(&self, source: Option<&str>, id: i64, speaker: &str) -> bool {
        if self.strict && (self.source.is_none() || self.source.as_deref() != source) {
            return false;
        }
        !self.blocked.contains(&id)
            && self
                .named
                .get(&id)
                .map_or(!self.strict, |name| name == speaker)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn changed_transcript_is_not_a_training_example() {
        use sha2::{Digest, Sha256};
        let root = tempfile::tempdir().unwrap();
        let payload = json!({"source":"mic_audio","source_sha256":format!("{:x}",Sha256::digest(b"original")),
            "attribution_policy":2,"labels":[{"attribution_policy":2,"method":"acoustic","speaker":"p","confidence":"high","sentence_id":1}]});
        std::fs::write(root.path().join("mic_audio.jsonl"), b"original").unwrap();
        assert!(TrainingLabels::from_segment(root.path(), &payload).allows(
            Some("mic_audio"),
            1,
            "p"
        ));
        std::fs::write(root.path().join("mic_audio.jsonl"), b"new text").unwrap();
        assert!(!TrainingLabels::from_segment(root.path(), &payload).allows(
            Some("mic_audio"),
            1,
            "p"
        ));
    }

    #[test]
    fn versioned_training_requires_the_same_source_line_and_matched_person() {
        let state = TrainingLabels::from_payload(&json!({
            "source":"audio","attribution_policy":2,"candidate_evidence":[{"entity_id":"p"}],
            "labels":[
                {"sentence_id":1,"candidate":"p","speaker":null,"confidence":"medium","method":"acoustic"},
                {"sentence_id":2,"attribution_policy":2,"speaker":"p","confidence":"high","method":"acoustic"},
                {"sentence_id":3,"speaker":null},
                {"sentence_id":4,"speaker":"p","confidence":"high","method":"acoustic"},
                {"sentence_id":4,"speaker":"p","confidence":"high","method":"acoustic"},
            ]
        }));
        assert!(state.allows(Some("audio"), 2, "p"));
        for id in [1, 3, 4, 5] {
            assert!(!state.allows(Some("audio"), id, "p"));
        }
        assert!(!state.allows(Some("other_audio"), 2, "p"));
        assert!(!state.allows(Some("audio"), 2, "different"));
    }

    #[test]
    fn a_name_saved_before_the_policy_does_not_teach_a_voice() {
        for confidence in [json!("high"), json!("low"), Value::Null] {
            let mut rows = vec![
                json!({"sentence_id":1,"speaker":"p","method":"acoustic","confidence":confidence}),
                json!({"sentence_id":2,"speaker":"p","method":"acoustic_cluster","confidence":confidence}),
            ];
            if confidence.is_null() {
                for row in &mut rows {
                    row.as_object_mut().unwrap().remove("confidence");
                }
            }
            let old = TrainingLabels::from_payload(&json!({"source":"audio","labels":rows}));
            assert!(!old.allows(Some("audio"), 1, "p"));
            assert!(!old.allows(Some("audio"), 2, "p"));
            assert!(!old.matches_saved_line("audio", 1, "p"));
        }
        let current = TrainingLabels::from_payload(
            &json!({"source":"audio","attribution_policy":2,"labels":[
                {"sentence_id":1,"speaker":"p","method":"acoustic","confidence":"high","attribution_policy":2}
            ]}),
        );
        assert!(current.allows(Some("audio"), 1, "p"));
        assert!(current.matches_saved_line("audio", 1, "p"));
    }
}

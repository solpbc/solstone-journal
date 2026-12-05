// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The speech fingerprint a speaker label file's graph edges are stamped with.

use std::path::Path;

/// Fingerprint the recording behind a speaker label file, so its speaker
/// edges are rebuilt when any of its speaker evidence changes. Every other
/// source yields `None`: its edges depend on its own bytes alone.
pub fn edge_inputs(root: &Path, rel: &str) -> Option<String> {
    if !rel.ends_with("/talents/speaker_labels.json") {
        return None;
    }
    let parent = Path::new(rel).parent()?.parent()?;
    if !parent
        .components()
        .all(|c| matches!(c, std::path::Component::Normal(_)))
    {
        return None;
    }
    let chronicle = root.join("chronicle");
    let dir = if chronicle.is_dir() {
        chronicle.join(parent)
    } else {
        root.join(parent)
    };
    solstone_core_transcripts::derived_speech::segment_version(root, &dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_speaker_label_file_is_stamped_with_its_recordings_evidence() {
        let root = crate::test_support::reserve_temp_path("speech-edge-inputs");
        let dir = root.join("chronicle/20261120/watch/090000_300");
        std::fs::create_dir_all(dir.join("talents")).unwrap();
        std::fs::write(
            dir.join("audio.jsonl"),
            r#"{"start":"00:00:01","text":"Hi"}"#,
        )
        .unwrap();
        let labels = dir.join("talents/speaker_labels.json");
        std::fs::write(&labels, r#"{"labels":[]}"#).unwrap();
        let rel = "20261120/watch/090000_300/talents/speaker_labels.json";
        let before = edge_inputs(&root, rel);
        assert!(before.is_some());
        std::fs::write(
            &labels,
            r#"{"labels":[{"sentence_id":1,"speaker":"quinn","method":"acoustic","confidence":"high","attribution_policy":2}]}"#,
        )
        .unwrap();
        assert_ne!(edge_inputs(&root, rel), before);

        // An activity file's edges depend on its bytes alone, whatever its
        // recordings' speaker labels say.
        let activities = root.join("facets/work/activities");
        std::fs::create_dir_all(&activities).unwrap();
        std::fs::write(
            activities.join("20261120.jsonl"),
            r#"{"id":"meeting","stream":"watch","segments":["090000_300"],"title":"Quinn made the promise"}"#,
        )
        .unwrap();
        assert_eq!(
            edge_inputs(&root, "facets/work/activities/20261120.jsonl"),
            None
        );
        assert_eq!(edge_inputs(&root, "../talents/speaker_labels.json"), None);
        std::fs::remove_dir_all(root).unwrap();
    }
}

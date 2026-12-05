// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Use the same speech evidence when writing and reading indexed activity prose.

use serde_json::{Map, Value};
use solstone_core_format::content::{Family, produce_chunks};
use solstone_core_transcripts::derived_speech::SpeechInputs;
use std::path::Path;

/// Preserve original bytes for histories for which projection changes no fields.
pub fn projected_activity(root: &Path, rel: &str, text: &str) -> Option<String> {
    let day = crate::metadata::extract_path_metadata(rel).day;
    let mut changed = false;
    let mut lines = Vec::new();
    for line in text.lines() {
        let Ok(mut row) = serde_json::from_str::<Map<String, Value>>(line) else {
            lines.push(std::borrow::Cow::Borrowed(line));
            continue;
        };
        if row
            .get("segments")
            .and_then(Value::as_array)
            .is_none_or(Vec::is_empty)
        {
            lines.push(std::borrow::Cow::Borrowed(line));
            continue;
        }
        let inputs = SpeechInputs::for_activity(root, &day, &row);
        if !inputs.legacy_risk()
            && !row.contains_key(solstone_core_transcripts::derived_speech::RECEIPT)
            && !row
                .get("participation")
                .and_then(Value::as_array)
                .is_some_and(|p| {
                    p.iter().any(|p| {
                        p.get(solstone_core_transcripts::derived_speech::RECEIPT)
                            .is_some()
                    })
                })
        {
            lines.push(std::borrow::Cow::Borrowed(line));
            continue;
        }
        let raw = row.clone();
        inputs.project_activity(&mut row);
        if row == raw {
            lines.push(std::borrow::Cow::Borrowed(line));
        } else {
            changed = true;
            lines.push(std::borrow::Cow::Owned(Value::Object(row).to_string()));
        }
    }
    changed.then(|| lines.join("\n"))
}

/// A query need only verify rows in a file whose source has discredited
/// fields. If its source vanished, previously attributed statements have no proof.
pub fn current_chunks(
    root: &Path,
    rel: &str,
    indexed_digest: Option<&[u8]>,
) -> Option<Vec<String>> {
    use sha2::{Digest, Sha256};
    use solstone_core_journal_io::{JournalRoot, read_relative_file_bounded};
    let read = || {
        let root_handle = JournalRoot::open(root).ok()?;
        let file =
            read_relative_file_bounded(&root_handle, Path::new(rel), 16 * 1024 * 1024).ok()??;
        String::from_utf8(file.bytes).ok()
    };
    let Some(raw) = read() else {
        return Some(Vec::new());
    };
    let projected = projected_activity(root, rel, &raw);
    if projected.is_none() && indexed_digest == Some(Sha256::digest(raw.as_bytes()).as_slice()) {
        return None;
    }
    Some(render_current(rel, projected.as_deref().unwrap_or(&raw)))
}

/// Use already-read bytes when the caller also checks the original's proof.
pub fn chunks_from_activity(root: &Path, rel: &str, raw: &str) -> Option<Vec<String>> {
    let projected = projected_activity(root, rel, raw)?;
    Some(render_current(rel, &projected))
}

fn render_current(rel: &str, text: &str) -> Vec<String> {
    produce_chunks(Family::Activity, rel, text)
        .chunks
        .into_iter()
        .map(|chunk| chunk.content.trim().to_owned())
        .collect()
}

/// Fingerprint only sources that can create voice-derived graph edges.
pub fn edge_inputs(root: &Path, rel: &str) -> Option<String> {
    if rel.ends_with("/talents/speaker_labels.json") {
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
        return SpeechInputs::segment_version(root, &dir);
    }
    if !rel.starts_with("facets/") || !rel.contains("/activities/") || !rel.ends_with(".jsonl") {
        return None;
    }
    let day = crate::metadata::extract_path_metadata(rel).day;
    let journal = solstone_core_journal_io::JournalRoot::open(root).ok()?;
    let file = solstone_core_journal_io::read_relative_file_bounded(
        &journal,
        Path::new(rel),
        16 * 1024 * 1024,
    )
    .ok()??;
    let text = std::str::from_utf8(&file.bytes).ok()?;
    let mut all = SpeechInputs::default();
    for row in text
        .lines()
        .filter_map(|line| serde_json::from_str::<Map<String, Value>>(line).ok())
    {
        all.extend(SpeechInputs::for_activity(root, &day, &row));
    }
    all.voice_bearing().then(|| all.version()).flatten()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn an_anonymous_rewrite_cannot_validate_an_old_named_fts_hit() {
        use sha2::{Digest, Sha256};
        let root = crate::test_support::reserve_temp_path("anonymous-activity-rewrite");
        let rel = "facets/work/activities/20261120.jsonl";
        let path = root.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let old = r#"{"id":"review","title":"Quinn promised the report"}"#;
        let anonymous = r#"{"id":"review","title":"Someone promised the report"}"#;
        std::fs::write(path, anonymous).unwrap();
        let expected =
            current_chunks(&root, rel, Some(Sha256::digest(old.as_bytes()).as_slice())).unwrap();
        assert!(expected.iter().any(|c| c.contains("Someone promised")));
        assert!(!expected.iter().any(|c| c.contains("Quinn")));
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn indexed_activity_loses_its_old_conversation_claim_and_keeps_the_owners_words() {
        let root = crate::test_support::reserve_temp_path("speech-activity");
        let dir = root.join("chronicle/20261120/watch/090000_300/talents");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("speaker_labels.json"),r#"{"attribution_policy":2,"labels":[{"speaker":null,"candidate":"quinn","sentence_id":1,"method":"acoustic","confidence":"medium","attribution_policy":2}]}"#).unwrap();
        let rel = "facets/work/activities/20261120.jsonl";
        let raw = r#"{"id":"meeting","source":"user","stream":"watch","segments":["090000_300"],"title":"My title","story":{"body":"Quinn made the promise"},"participation":[{"entity_id":"quinn","name":"Quinn","source":"speaker_label","role":"attendee"}]}"#;
        let projected = projected_activity(&root, rel, raw).unwrap();
        assert!(projected.contains("My title"));
        assert!(!projected.contains("Quinn"));
        assert!(!projected.contains("quinn"));
        std::fs::remove_dir_all(root).unwrap();
    }
}

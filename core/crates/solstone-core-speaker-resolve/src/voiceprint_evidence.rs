// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Which voiceprint rows the journal has evidence for.
//!
//! A row counts toward a person's centroid only when the segment it came from
//! named that person (the segment's speaker attribution listed them in its
//! candidate evidence) or the owner labelled that line as them. Rows written
//! from a guess against every voiceprint, before journal #403's rule stopped
//! that, stay on disk but no longer shape whom a voice is matched to.
//!
//! A row also stops counting while its line is named for someone else, the
//! owner included: one line shapes at most the voice of the person it is
//! named for now. A voice built from lines that were later named for other
//! people would otherwise keep sounding like them.
//!
//! What each segment named is read from its `talents/speaker_labels.json` and
//! kept in `awareness/voiceprint_evidence.json`, refreshed whenever that file
//! changes. The index is derived: deleting it only costs a rebuild.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use solstone_core_journal_io::{DEFAULT_STREAM, JsonWriteOptions, write_json};

const INDEX_VERSION: u32 = 4;

#[cfg(windows)]
use solstone_core_journal_io::media::{
    FileReadVersion as EvidenceVersion, cacheable_file_version as evidence_version,
};

#[cfg(unix)]
type EvidenceVersion = (u64, u64, i64, i64, u64);

#[cfg(unix)]
fn evidence_version(path: &Path) -> Option<EvidenceVersion> {
    use std::os::unix::fs::MetadataExt;
    let meta = std::fs::symlink_metadata(path)
        .ok()
        .filter(|m| m.is_file())?;
    Some((
        meta.dev(),
        meta.ino(),
        meta.ctime(),
        meta.ctime_nsec(),
        meta.len(),
    ))
}

/// Journal-relative location of the evidence index.
pub fn voiceprint_evidence_path(journal_root: &Path) -> PathBuf {
    journal_root.join("awareness/voiceprint_evidence.json")
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
struct SegmentEvidence {
    // None means the file could not be given a reusable revision. It never
    // matches another None when evidence depends on that file.
    labels_version: Option<EvidenceVersion>,
    transcript_version: Option<EvidenceVersion>,
    /// Entity ids the segment's candidate evidence named.
    named: BTreeSet<String>,
    training: crate::training_labels::TrainingLabels,
    /// Sentence id to the entity the owner labelled it as.
    owner: BTreeMap<i64, String>,
    /// Sentence id to the entity the line is named for now, by any method.
    named_lines: BTreeMap<i64, String>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct IndexFile {
    version: u32,
    segments: BTreeMap<String, SegmentEvidence>,
}

/// Per-call view of the evidence index.
#[derive(Debug)]
pub struct VoiceprintEvidence {
    journal_root: PathBuf,
    segments: BTreeMap<String, SegmentEvidence>,
    checked: HashSet<String>,
    dirty: bool,
    /// Live entity id to every id merged into it, itself included.
    aliases: Option<HashMap<String, BTreeSet<String>>>,
}

impl VoiceprintEvidence {
    /// Load the index for `journal_root`; an absent or unreadable one starts empty.
    pub fn load(journal_root: &Path) -> Self {
        let segments = std::fs::read(voiceprint_evidence_path(journal_root))
            .ok()
            .and_then(|bytes| serde_json::from_slice::<IndexFile>(&bytes).ok())
            .filter(|index| index.version == INDEX_VERSION)
            .map(|index| index.segments)
            .unwrap_or_default();
        Self {
            journal_root: journal_root.to_owned(),
            segments,
            checked: HashSet::new(),
            dirty: false,
            aliases: None,
        }
    }

    /// Whether the row described by `metadata` has evidence for `entity_id`.
    pub fn supports(&mut self, entity_id: &str, metadata: &Value) -> bool {
        self.evidence_for(entity_id, metadata)
            .is_some_and(|(named, labelled)| named || labelled)
    }

    /// Whether the owner labelled the row's line as `entity_id` by hand.
    pub fn labelled_by_owner(&mut self, entity_id: &str, metadata: &Value) -> bool {
        self.evidence_for(entity_id, metadata)
            .is_some_and(|(_, labelled)| labelled)
    }

    /// Whether the row's line is named for someone other than `entity_id` now.
    pub fn named_for_someone_else(&mut self, entity_id: &str, metadata: &Value) -> bool {
        let Some((segment, sentence_id)) = row_segment(metadata) else {
            return false;
        };
        self.refresh(&segment);
        let ids = self.ids_for(entity_id);
        self.segments
            .get(&segment)
            .and_then(|evidence| evidence.named_lines.get(&sentence_id))
            .is_some_and(|speaker| !ids.contains(speaker))
    }

    /// Whether the row's segment named the person, and whether the owner
    /// labelled its line as them.
    fn evidence_for(&mut self, entity_id: &str, metadata: &Value) -> Option<(bool, bool)> {
        let (segment, sentence_id) = row_segment(metadata)?;
        self.refresh(&segment);
        let ids = self.ids_for(entity_id);
        let evidence = self.segments.get(&segment)?;
        let approved = ids.iter().any(|id| {
            evidence.training.allows(
                metadata.get("source").and_then(Value::as_str),
                sentence_id,
                id,
            )
        });
        Some((
            approved && evidence.named.iter().any(|named| ids.contains(named)),
            approved
                && evidence
                    .owner
                    .get(&sentence_id)
                    .is_some_and(|owner| ids.contains(owner)),
        ))
    }

    /// Write the index back when this call learned anything new.
    pub fn save(&mut self) {
        if !self.dirty {
            return;
        }
        let index = IndexFile {
            version: INDEX_VERSION,
            segments: std::mem::take(&mut self.segments),
        };
        let options = JsonWriteOptions {
            indent: None,
            ..JsonWriteOptions::default()
        };
        if let Err(error) = write_json(
            voiceprint_evidence_path(&self.journal_root),
            &index,
            options,
        ) {
            log::warn!("voiceprint evidence index not saved: {error}");
        }
        self.segments = index.segments;
        self.dirty = false;
    }

    fn refresh(&mut self, segment: &str) {
        if !self.checked.insert(segment.to_owned()) {
            return;
        }
        let path = self
            .journal_root
            .join("chronicle")
            .join(segment)
            .join("talents/speaker_labels.json");
        let dir = path
            .parent()
            .and_then(Path::parent)
            .expect("segment-local labels");
        let labels_before = evidence_version(&path);
        let transcript_revision =
            |source: &str| evidence_version(&dir.join(format!("{source}.jsonl")));
        if labels_before.is_some()
            && self.segments.get(segment).is_some_and(|evidence| {
                evidence.labels_version == labels_before
                    && evidence.training.source().is_none_or(|source| {
                        evidence.transcript_version.is_some()
                            && evidence.transcript_version == transcript_revision(source)
                    })
            })
        {
            return;
        }
        let labels = std::fs::read(&path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok());
        let label_rows = || {
            labels
                .as_ref()
                .and_then(|labels| labels.get("labels"))
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
        };
        // Capture the source revision around the actual digest check. A
        // write inside this window may make our observation unusable on the
        // next pass, even if both files have settled before that pass starts.
        let source = labels
            .as_ref()
            .and_then(|v| v.get("source"))
            .and_then(Value::as_str)
            .filter(|s| {
                !s.is_empty() && Path::new(s).file_name().and_then(|v| v.to_str()) == Some(*s)
            });
        let transcript_before = source.and_then(transcript_revision);
        let training = labels
            .as_ref()
            .map(|payload| crate::training_labels::TrainingLabels::from_segment(dir, payload))
            .unwrap_or_default();
        let transcript_version = transcript_before.filter(|before| {
            training.source().and_then(transcript_revision).as_ref() == Some(before)
        });
        let evidence = SegmentEvidence {
            labels_version: labels_before
                .filter(|before| evidence_version(&path).as_ref() == Some(before)),
            transcript_version,
            training,
            named: labels
                .as_ref()
                .and_then(|labels| labels.get("candidate_evidence"))
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(|entry| entry.get("entity_id").and_then(Value::as_str))
                .map(str::to_owned)
                .collect(),
            owner: label_rows()
                .filter(|label| {
                    label
                        .get("method")
                        .and_then(Value::as_str)
                        .is_some_and(|method| method.starts_with("user_"))
                })
                .filter_map(|label| {
                    Some((
                        label.get("sentence_id")?.as_i64()?,
                        label.get("speaker")?.as_str()?.to_owned(),
                    ))
                })
                .collect(),
            named_lines: label_rows()
                .filter_map(|label| {
                    Some((
                        label.get("sentence_id")?.as_i64()?,
                        label
                            .get("speaker")?
                            .as_str()
                            .filter(|speaker| !speaker.is_empty())?
                            .to_owned(),
                    ))
                })
                .collect(),
        };
        if self.segments.get(segment) != Some(&evidence) {
            self.segments.insert(segment.to_owned(), evidence);
            self.dirty = true;
        }
    }

    fn ids_for(&mut self, entity_id: &str) -> BTreeSet<String> {
        let journal_root = &self.journal_root;
        let aliases = self
            .aliases
            .get_or_insert_with(|| merged_aliases(journal_root));
        let mut ids = aliases.get(entity_id).cloned().unwrap_or_default();
        ids.insert(entity_id.to_owned());
        ids
    }
}

/// The chronicle-relative segment directory and sentence id of one row.
pub(crate) fn row_segment(metadata: &Value) -> Option<(String, i64)> {
    let day = metadata.get("day")?.as_str()?;
    let segment_key = metadata.get("segment_key")?.as_str()?;
    let sentence_id = metadata.get("sentence_id")?.as_i64()?;
    let stream = metadata.get("stream").and_then(Value::as_str);
    let direct = match metadata.get("stream_layout").and_then(Value::as_str) {
        Some("direct") => true,
        Some("named") => false,
        Some(_) => return None,
        None => stream.is_none_or(|stream| stream == DEFAULT_STREAM),
    };
    let segment = if direct {
        format!("{day}/{segment_key}")
    } else {
        format!("{day}/{}/{segment_key}", stream?)
    };
    Some((segment, sentence_id))
}

/// Every merged-away id, keyed by the live entity it ended in.
fn merged_aliases(journal_root: &Path) -> HashMap<String, BTreeSet<String>> {
    let merged = solstone_core_entity::read_retired_entities(journal_root).merged();
    let mut out = HashMap::<String, BTreeSet<String>>::new();
    for id in merged.keys() {
        let mut current = id.clone();
        for _ in 0..16 {
            match merged.get(&current) {
                Some(entry) => current = entry.successor.clone(),
                None => break,
            }
        }
        if &current != id {
            out.entry(current).or_default().insert(id.clone());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn write_labels(root: &Path, segment: &str, labels: Value) {
        let path = root
            .join("chronicle")
            .join(segment)
            .join("talents/speaker_labels.json");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, labels.to_string()).unwrap();
    }

    fn row(sentence_id: i64) -> Value {
        json!({"day": "20261029", "stream": "mic", "stream_layout": "named",
               "segment_key": "100000_300", "source": "audio", "sentence_id": sentence_id})
    }

    #[test]
    fn a_row_counts_when_its_segment_named_the_person_or_the_owner_labelled_it() {
        let root = tempfile::TempDir::new().unwrap();
        write_labels(
            root.path(),
            "20261029/mic/100000_300",
            json!({"candidate_evidence": [{"entity_id": "ada", "sources": ["speakers"]}],
                   "labels": [{"sentence_id": 2, "speaker": "bob", "method": "user_assigned"},
                              {"sentence_id": 3, "speaker": "bob", "method": "acoustic"}]}),
        );
        let mut evidence = VoiceprintEvidence::load(root.path());
        assert!(evidence.supports("ada", &row(1)));
        assert!(evidence.supports("bob", &row(2)));
        assert!(!evidence.supports("bob", &row(3)));
        assert!(!evidence.supports("cy", &row(1)));
        assert!(!evidence.supports("ada", &json!({"stream": "mic", "added_at": 0})));
    }

    #[test]
    fn a_row_whose_line_is_named_for_someone_else_is_reported() {
        let root = tempfile::TempDir::new().unwrap();
        write_labels(
            root.path(),
            "20261029/mic/100000_300",
            json!({"candidate_evidence": [{"entity_id": "ada", "sources": ["speakers"]}],
                   "labels": [{"sentence_id": 1, "speaker": "ada", "method": "acoustic"},
                              {"sentence_id": 2, "speaker": "bob", "method": "acoustic"},
                              {"sentence_id": 3, "speaker": null, "method": null},
                              {"sentence_id": 4, "speaker": "owner", "method": "owner_centroid"}]}),
        );
        let mut evidence = VoiceprintEvidence::load(root.path());
        assert!(!evidence.named_for_someone_else("ada", &row(1)));
        assert!(evidence.named_for_someone_else("ada", &row(2)));
        // An unnamed line, or one the labels don't list, contradicts no one.
        assert!(!evidence.named_for_someone_else("ada", &row(3)));
        assert!(!evidence.named_for_someone_else("ada", &row(5)));
        assert!(evidence.named_for_someone_else("ada", &row(4)));
    }

    #[test]
    fn a_segment_that_named_no_one_supports_no_row() {
        let root = tempfile::TempDir::new().unwrap();
        write_labels(
            root.path(),
            "20261029/mic/100000_300",
            json!({"candidate_evidence": [], "labels": [{"sentence_id": 1, "speaker": "ada", "method": "acoustic_cluster"}]}),
        );
        let mut evidence = VoiceprintEvidence::load(root.path());
        assert!(!evidence.supports("ada", &row(1)));
        let missing = json!({"day": "20261030", "stream": "_default", "segment_key": "1", "source": "audio", "sentence_id": 1});
        assert!(!evidence.supports("ada", &missing));
    }

    #[test]
    fn the_index_is_saved_and_refreshed_when_a_segment_changes() {
        let root = tempfile::TempDir::new().unwrap();
        let segment = "20261029/mic/100000_300";
        write_labels(
            root.path(),
            segment,
            json!({"candidate_evidence": [], "labels": []}),
        );
        let mut evidence = VoiceprintEvidence::load(root.path());
        assert!(!evidence.supports("ada", &row(1)));
        evidence.save();
        assert!(voiceprint_evidence_path(root.path()).is_file());

        write_labels(
            root.path(),
            segment,
            json!({"labels": [{"sentence_id": 1, "speaker": "ada", "method": "user_confirmed"}]}),
        );
        let path = root
            .path()
            .join("chronicle")
            .join(segment)
            .join("talents/speaker_labels.json");
        filetime::set_file_mtime(&path, filetime::FileTime::from_unix_time(2_000_000_000, 0))
            .unwrap();
        let mut reloaded = VoiceprintEvidence::load(root.path());
        assert!(reloaded.supports("ada", &row(1)));
    }

    #[test]
    fn same_tick_label_and_transcript_edits_revoke_persisted_training_support() {
        for change_labels in [true, false] {
            let root = tempfile::TempDir::new().unwrap();
            let segment = "20261029/mic/100000_300";
            let dir = root.path().join("chronicle").join(segment);
            let labels_path = dir.join("talents/speaker_labels.json");
            let source = dir.join("audio.jsonl");
            std::fs::create_dir_all(labels_path.parent().unwrap()).unwrap();
            let original = b"first line";
            std::fs::write(&source, original).unwrap();
            let payload = |suggestion: bool| {
                let label = if suggestion {
                    json!({"sentence_id":1,"attribution_policy":2,"speaker":null,"candidate":"ada","confidence":"medium","method":"acoustic"})
                } else {
                    json!({"sentence_id":1,"attribution_policy":2,"speaker":"ada","confidence":"high","method":"acoustic"})
                };
                format!("{:512}",json!({"labels":[label],"source":"audio","attribution_policy":2,
                    "source_sha256":solstone_core_speaker_id::labels::compute_bytes_sha256(original),
                    "candidate_evidence":[{"entity_id":"ada","sources":["speakers"]}]}).to_string())
            };
            std::fs::write(&labels_path, payload(false)).unwrap();
            let path = if change_labels { &labels_path } else { &source };
            let before = std::fs::metadata(path).unwrap();
            let tick = filetime::FileTime::from_last_modification_time(&before);
            let mut saved = VoiceprintEvidence::load(root.path());
            assert!(saved.supports("ada", &row(1)));
            saved.save();
            if change_labels {
                std::fs::write(path, payload(true)).unwrap();
            } else {
                std::fs::write(path, b"other line").unwrap();
            }
            filetime::set_file_mtime(path, tick).unwrap();
            let after = std::fs::metadata(path).unwrap();
            assert_eq!(before.len(), after.len());
            assert_eq!(before.modified().unwrap(), after.modified().unwrap());
            let mut reloaded = VoiceprintEvidence::load(root.path());
            assert!(!reloaded.supports("ada", &row(1)));
        }
    }

    #[test]
    fn rows_direct_and_named_layouts_resolve_their_segment() {
        assert_eq!(
            row_segment(&row(4)),
            Some(("20261029/mic/100000_300".to_owned(), 4))
        );
        let direct =
            json!({"day": "20261029", "stream": "_default", "segment_key": "1", "sentence_id": 1});
        assert_eq!(row_segment(&direct), Some(("20261029/1".to_owned(), 1)));
        let bad = json!({"day": "20261029", "stream_layout": "other", "segment_key": "1", "sentence_id": 1});
        assert_eq!(row_segment(&bad), None);
    }
}

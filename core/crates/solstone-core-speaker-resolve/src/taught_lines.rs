// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Take back what teaching a line did, once the owner says someone else said it.
//!
//! Teaching a line saves a voice sample on the person, names them on the
//! line's speaker label and logs a correction, so a relabel keeps the name.
//! When the owner then gives the line to anyone else, all three go: the
//! sample leaves the person's voice, the correction log says the line names
//! no one, and the label is cleared, which is what stops the line counting
//! toward that voice. The new person is taught nothing.
//!
//! The owner's answers are read and written in `owner_line_labels`; this
//! module is only told which lines they give away. Its caller holds the
//! entity trust lock throughout, which also keeps the recording in place: the
//! trash holds that lock while one moves.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};
use solstone_core_entity::{
    EntityLifecycleError, IdentityObservation, TakenVoiceprint, VoiceprintOperationError,
    VoiceprintRemoval, observe_entity_identity, put_back_recording_voiceprints,
    remove_voiceprints_by_key, try_load_entity_voiceprints_file, unresolved_encoder,
};
use solstone_core_speaker_id::corrections::{
    CorrectionsError, TEACHING_WITHDRAWN, append_correction, read_corrections, take_back_correction,
};
use solstone_core_speaker_id::labels::{labels_path, patch_labels};

use crate::direct_voiceprints::samples_unusable;
use crate::owner_provisional::MANUAL_OWNER_METHODS;
use crate::voiceprint_evidence::row_segment;

/// The label fields that say who a line is.
const NAMING: [&str; 3] = ["speaker", "confidence", "method"];

/// A line the owner had taught and now gives to someone else.
#[derive(Debug)]
pub(crate) struct TaughtLine {
    pub(crate) segment_dir: PathBuf,
    pub(crate) source: String,
    pub(crate) sentence_id: i64,
    /// Who it was taught to, by the id they go by now.
    pub(crate) speaker: String,
    pub(crate) label: Map<String, Value>,
}

/// The label of every line of `source` the owner taught, by sentence id.
/// Labels that are damaged, or were made from another transcript, count
/// toward no voice, so there is nothing in them to take back.
pub(crate) fn taught_in(
    segment_dir: &Path,
    source: &str,
) -> Result<BTreeMap<i64, Map<String, Value>>, String> {
    let path = labels_path(segment_dir);
    let bytes = match std::fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(BTreeMap::new()),
        // They may well name someone the next time they're read.
        Err(error) => return Err(format!("{}: {error}", path.display())),
    };
    let Some(payload) = serde_json::from_slice::<Value>(&bytes)
        .ok()
        .filter(|payload| {
            solstone_core_transcripts::label_source_matches(payload, Some(source), segment_dir)
        })
    else {
        return Ok(BTreeMap::new());
    };
    Ok(payload
        .get("labels")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_object)
        .filter(|row| {
            row.get("method")
                .and_then(Value::as_str)
                .is_some_and(|method| MANUAL_OWNER_METHODS.contains(&method))
                && row.get("speaker").is_some_and(Value::is_string)
        })
        .filter_map(|row| Some((row.get("sentence_id")?.as_i64()?, row.clone())))
        .collect())
}

/// Take back every line, or none: a line that can't be taken back puts the
/// earlier ones back and fails the whole change.
pub(crate) fn take_back(journal: &Path, lines: Vec<TaughtLine>) -> Result<TakenBack, String> {
    let mut taken = TakenBack {
        journal: journal.to_path_buf(),
        lines: Vec::new(),
    };
    for line in lines {
        if let Err(error) = taken.take(line) {
            return Err(match taken.put_back() {
                Ok(()) => error,
                Err(failures) => {
                    format!("{error}; what was taught couldn't be put back: {failures}")
                }
            });
        }
    }
    Ok(taken)
}

/// What taking lines back removed, kept until the change it belongs to holds.
#[derive(Debug, Default)]
pub(crate) struct TakenBack {
    journal: PathBuf,
    lines: Vec<Taken>,
}

#[derive(Debug)]
struct Taken {
    line: TaughtLine,
    samples: Vec<TakenVoiceprint>,
    correction: Option<Map<String, Value>>,
}

impl Taken {
    /// Whether the correction is in the log, or can't be ruled out. A step
    /// that failed may or may not have written, so putting back looks.
    fn logged(&self) -> Option<&Map<String, Value>> {
        let correction = self.correction.as_ref()?;
        match read_corrections(&self.line.segment_dir) {
            Ok(log) if log.last().and_then(Value::as_object) != Some(correction) => None,
            _ => Some(correction),
        }
    }

    /// Whether the label no longer says what it did.
    fn label_changed(&self) -> bool {
        let line = &self.line;
        !taught_in(&line.segment_dir, &line.source)
            .is_ok_and(|taught| taught.get(&line.sentence_id) == Some(&line.label))
    }
}

impl TakenBack {
    fn take(&mut self, line: TaughtLine) -> Result<(), String> {
        let address = chronicle_address(&self.journal, &line.segment_dir)?;
        self.lines.push(Taken {
            line,
            samples: Vec::new(),
            correction: None,
        });
        let taken = self.lines.last_mut().expect("the line just added");
        let place = format!("{address} line {}", taken.line.sentence_id);

        if let Err(error) = take_samples(&self.journal, &address, taken) {
            if !samples_unusable(&error) {
                return Err(error.to_string());
            }
            // The cleared label stops the line counting. What was found stays
            // noted: putting back skips a sample that never left.
            log::warn!("{place} is no longer taught, but its sample stays: {error}");
        }

        let line = &taken.line;
        let correction = json!({
            "sentence_id": line.sentence_id,
            "original_speaker": line.speaker,
            "corrected_speaker": null,
            "original_method": line.label.get("method"),
            "timestamp": jiff::Timestamp::now().as_millisecond(),
            "correction_kind": TEACHING_WITHDRAWN,
        });
        let correction = correction.as_object().expect("an object").clone();
        taken.correction = Some(correction.clone());
        match append_correction(&line.segment_dir, correction) {
            Ok(()) => {}
            // No relabel can read this log either, so it can't bring the name back.
            Err(error @ CorrectionsError::Malformed { .. }) => {
                taken.correction = None;
                log::warn!("{place} is no longer taught, but isn't in the log: {error}");
            }
            Err(error) => return Err(error.to_string()),
        }

        // Last, because this is what names the line as taught.
        name_line(&taken.line, |_| Value::Null)
    }

    /// Put everything taken back where it was, newest first.
    pub(crate) fn put_back(self) -> Result<(), String> {
        let mut failures = Vec::new();
        for taken in self.lines.into_iter().rev() {
            let line = &taken.line;
            let mut failed = |detail: String| {
                let (place, id) = (line.segment_dir.display(), line.sentence_id);
                log::error!("what line {id} of {place} taught couldn't be put back: {detail}");
                failures.push(format!("{place} line {id}: {detail}"));
            };
            if let Some(correction) = taken.logged()
                && let Err(error) = take_back_correction(&line.segment_dir, correction)
            {
                failed(error.to_string());
            }
            if taken.label_changed()
                && let Err(error) = name_line(line, |field| {
                    line.label.get(field).cloned().unwrap_or(Value::Null)
                })
            {
                failed(error);
            }
            match put_back_recording_voiceprints(&self.journal, &taken.samples) {
                Ok((_, 0)) => {}
                Ok((_, homeless)) => failed(format!("{homeless} samples have no one to go to")),
                Err(error) => failed(error.to_string()),
            }
        }
        if failures.is_empty() {
            Ok(())
        } else {
            Err(failures.join("; "))
        }
    }
}

/// Remove the person's samples of this line, noting each one first.
fn take_samples(
    journal: &Path,
    address: &str,
    taken: &mut Taken,
) -> Result<(), VoiceprintOperationError> {
    let line = &taken.line;
    let archive = match try_load_entity_voiceprints_file(journal, &line.speaker) {
        Ok(Some(archive)) if archive.rows > 0 => archive,
        Ok(_) => return Ok(()),
        // Someone since deleted has no samples. Someone whose record is
        // damaged reads as gone too, and theirs are still there.
        Err(
            error @ VoiceprintOperationError::Lifecycle(EntityLifecycleError::EntityNotFound {
                ..
            }),
        ) => {
            return match observe_entity_identity(journal, &line.speaker) {
                Ok(IdentityObservation::Absent | IdentityObservation::Present(_)) => Ok(()),
                Ok(IdentityObservation::Malformed(_) | IdentityObservation::Unreadable(_))
                | Err(_) => Err(error),
            };
        }
        Err(error) => return Err(error),
    };
    let width = archive.embeddings.len() / archive.rows;
    for (embedding, raw) in archive.embeddings.chunks(width).zip(&archive.metadata) {
        let Ok(row) = serde_json::from_str::<Value>(raw) else {
            continue;
        };
        if row.get("source").and_then(Value::as_str) == Some(line.source.as_str())
            && row_segment(&row).is_some_and(|(segment, sentence_id)| {
                segment == address && sentence_id == line.sentence_id
            })
        {
            taken.samples.push(TakenVoiceprint {
                entity_id: line.speaker.clone(),
                embedding: embedding.to_vec(),
                metadata: row,
            });
        }
    }
    let removals = taken
        .samples
        .iter()
        .map(|sample| VoiceprintRemoval {
            key: sample.metadata.clone(),
            expected_metadata: None,
        })
        .collect::<Vec<_>>();
    let encoder = archive.envelope.encoder.unwrap_or_else(unresolved_encoder);
    remove_voiceprints_by_key(journal, &line.speaker, &removals, &encoder).map(|_| ())
}

/// Set the fields that name `line` on its label.
fn name_line(line: &TaughtLine, value: impl Fn(&str) -> Value) -> Result<(), String> {
    let fields = NAMING
        .iter()
        .map(|field| ((*field).to_owned(), value(field)))
        .collect();
    patch_labels(&line.segment_dir, &[(line.sentence_id, fields)], false)
        .map_err(|error| error.to_string())
}

/// A segment's place under `chronicle/`, as a sample row names it. Callers
/// hand over the segment as they found it, links resolved or not.
fn chronicle_address(journal: &Path, segment_dir: &Path) -> Result<String, String> {
    let resolved = |path: &Path| {
        path.canonicalize()
            .map_err(|error| format!("{}: {error}", path.display()))
    };
    let chronicle = resolved(&journal.join("chronicle"))?;
    let segment = resolved(segment_dir)?;
    let relative = segment
        .strip_prefix(&chronicle)
        .map_err(|_| format!("{} isn't in this journal", segment.display()))?;
    Ok(relative
        .components()
        .map(|part| part.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/"))
}

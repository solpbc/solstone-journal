// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Stateless provisional owner-centroid resolution from manual speaker labels.

use std::cell::OnceCell;
use std::collections::{BTreeSet, HashMap};
use std::error::Error;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;
use solstone_core_entity::{
    CanonicalKeyField, EntityLifecycleError, VoiceprintArchive, VoiceprintOperationError,
    entity_memory_path, normalize_embedding, try_load_entity_voiceprints_file,
    voiceprint_key_from_metadata,
};
use solstone_core_journal_io::SegmentLayout;
use solstone_core_speaker_id::calibration::{
    NOISY_FLYWHEEL_OVERLAP_MAX, OWNER_BOOTSTRAP_PROVISIONAL_GUARD_MIN_TAGS,
};
use solstone_core_speaker_id::embeddings::{EmbeddingsFile, load_embeddings_file};

use crate::owner_admission::{OwnerAdmission, admitted_owner_among};
use crate::owner_centroid::{
    OwnerCentroid, OwnerCentroidError, load_centroid_of_admitted_owner_in,
};
use crate::owner_detection::segment_overlap_fraction;
use crate::retired_model::source_from_retired_model;
use crate::segment_catalog::resolve_exact_dir;

pub(crate) const MANUAL_OWNER_METHODS: [&str; 3] =
    ["user_assigned", "user_corrected", "user_confirmed"];

/// Terminal and continuation reasons for owner-tier resolution.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OwnerTierReason {
    ConfirmedAbsent,
    ConfirmedUnreadable,
    ConfirmedIncomplete,
    ConfirmedZeroNorm,
    VoiceprintsAbsent,
    VoiceprintsUnreadable,
    BelowRowFloor,
    BelowEmbeddingFloor,
    ProvisionalZeroNorm,
}

impl OwnerTierReason {
    pub const ALL: [Self; 9] = [
        Self::ConfirmedAbsent,
        Self::ConfirmedUnreadable,
        Self::ConfirmedIncomplete,
        Self::ConfirmedZeroNorm,
        Self::VoiceprintsAbsent,
        Self::VoiceprintsUnreadable,
        Self::BelowRowFloor,
        Self::BelowEmbeddingFloor,
        Self::ProvisionalZeroNorm,
    ];
}

/// The resolved confirmed or provisional owner tier, or why neither applies.
#[derive(Debug, Clone, PartialEq)]
pub enum OwnerTierOutcome {
    Confirmed(OwnerCentroid),
    Provisional(Vec<f32>),
    IdentityInvalid,
    None(OwnerTierReason),
}

/// Unrecoverable setup failure while resolving an owner tier.
#[derive(Debug)]
pub enum OwnerProvisionalError {
    EntityPath(EntityLifecycleError),
}

impl fmt::Display for OwnerProvisionalError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EntityPath(error) => error.fmt(formatter),
        }
    }
}

impl Error for OwnerProvisionalError {}

/// Where a mark says its line is, as the voice store keys it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct MarkAddress {
    day: String,
    segment_key: String,
    source: String,
    sentence_id: i64,
    stream: String,
    layout: SegmentLayout,
}

/// One validated manual owner tag together with its source embedding.
///
/// The HTTP owner-write surface uses this same resolution policy for centroid
/// build and rebuild; keeping it here prevents its admission rules drifting
/// from provisional-owner resolution.
#[derive(Debug, Clone)]
pub struct ManualOwnerEmbedding {
    pub embedding: Vec<f32>,
    pub day: String,
    pub stream: String,
    pub segment_key: String,
    pub source: String,
    pub sentence_id: i64,
    pub jsonl_path: PathBuf,
}

/// The owner's marks: the lines a voice is built from, and why others aren't.
#[derive(Debug, Clone, Default)]
pub struct ManualOwnerMarks {
    /// Current labels count for corrections even on recordings that can't train a voice.
    pub(crate) recordings: BTreeSet<(String, String, String)>,
    /// One entry for each line the voice is built from.
    pub lines: Vec<ManualOwnerEmbedding>,
    /// Marks whose recording can't be found.
    pub lookup_errors: usize,
    /// Marks that hold in every other way, on a line with no voice data.
    pub without_voice_data: usize,
}

impl ManualOwnerMarks {
    /// How many streams the lines come from.
    #[must_use]
    pub fn streams_represented(&self) -> usize {
        self.lines
            .iter()
            .map(|line| line.stream.as_str())
            .collect::<BTreeSet<_>>()
            .len()
    }
}

enum ConfirmedGate {
    Absent,
    Resolved(OwnerCentroid),
    Suppressed(OwnerTierReason),
}

/// Resolve the journal owner's confirmed or provisional centroid tier.
pub fn resolve_owner_tier(journal_root: &Path) -> Result<OwnerTierOutcome, OwnerProvisionalError> {
    // One read of the journal's entities admits the owner and gives the
    // folder that holds them; nothing below reads them all again.
    let Ok(live) = solstone_core_entity::live_journal_entities(journal_root) else {
        return Ok(OwnerTierOutcome::IdentityInvalid);
    };
    let principal_id = match admitted_owner_among(live.iter().map(|(_, entity)| entity)) {
        OwnerAdmission::Admitted(id) => id,
        OwnerAdmission::Invalid => return Ok(OwnerTierOutcome::IdentityInvalid),
    };
    let Some((owner_dir, _)) = live.iter().find(|(_, entity)| entity.id == principal_id) else {
        return Ok(OwnerTierOutcome::IdentityInvalid);
    };

    match evaluate_confirmed_tier(journal_root, owner_dir)? {
        ConfirmedGate::Resolved(centroid) => return Ok(OwnerTierOutcome::Confirmed(centroid)),
        ConfirmedGate::Suppressed(reason) => return Ok(OwnerTierOutcome::None(reason)),
        ConfirmedGate::Absent => {}
    }

    // The principal must resolve to a folder; a missing archive there is no
    // evidence, which the loader reports as `None`.
    entity_memory_path(journal_root, &principal_id, false)
        .map_err(OwnerProvisionalError::EntityPath)?;
    let archive = match try_load_entity_voiceprints_file(journal_root, &principal_id) {
        Ok(Some(archive)) => archive,
        Ok(None) => return Ok(OwnerTierOutcome::None(OwnerTierReason::VoiceprintsAbsent)),
        Err(_) => {
            return Ok(OwnerTierOutcome::None(
                OwnerTierReason::VoiceprintsUnreadable,
            ));
        }
    };
    let marks = manual_owner_marks(journal_root, &principal_id, &archive);
    if marks.lines.len() + marks.without_voice_data < OWNER_BOOTSTRAP_PROVISIONAL_GUARD_MIN_TAGS {
        return Ok(OwnerTierOutcome::None(OwnerTierReason::BelowRowFloor));
    }
    if marks.lines.len() < OWNER_BOOTSTRAP_PROVISIONAL_GUARD_MIN_TAGS {
        return Ok(OwnerTierOutcome::None(OwnerTierReason::BelowEmbeddingFloor));
    }
    let centroid = mean_embedding(&marks.lines);
    let Some(centroid) = normalize_embedding(&centroid) else {
        return Ok(OwnerTierOutcome::None(OwnerTierReason::ProvisionalZeroNorm));
    };
    Ok(OwnerTierOutcome::Provisional(centroid))
}

/// Resolve the validated manual owner-tag embeddings used by owner build and
/// rebuild. Missing or unreadable voiceprints produce no usable evidence, just
/// as the provisional tier does.
pub fn collect_manual_owner_embeddings(
    journal_root: &Path,
    principal_id: &str,
) -> Result<Vec<ManualOwnerEmbedding>, OwnerProvisionalError> {
    Ok(collect_manual_owner_marks(journal_root, principal_id)?.lines)
}

pub(crate) fn collect_manual_owner_marks(
    journal_root: &Path,
    principal_id: &str,
) -> Result<ManualOwnerMarks, OwnerProvisionalError> {
    entity_memory_path(journal_root, principal_id, false)
        .map_err(OwnerProvisionalError::EntityPath)?;
    let Ok(Some(archive)) = try_load_entity_voiceprints_file(journal_root, principal_id) else {
        return Ok(ManualOwnerMarks::default());
    };
    Ok(manual_owner_marks(journal_root, principal_id, &archive))
}

/// Count the owner's marks among the samples saved in their voice file.
///
/// This is the one answer to how many lines the owner has marked: the build,
/// the rebuild and the provisional voice use these lines, and the page shows
/// how many there are. A mark holds while its recording's saved labels were
/// made from the transcript that is there now and name the owner once for that
/// line, by a method only the owner's own marking writes. An answer the owner
/// gave without teaching a voice is kept apart from those labels and isn't
/// read here.
pub fn manual_owner_marks(
    journal_root: &Path,
    principal_id: &str,
    archive: &VoiceprintArchive,
) -> ManualOwnerMarks {
    let mut marks = ManualOwnerMarks::default();
    let mut addresses = BTreeSet::new();
    for metadata in &archive.metadata {
        match mark_address(metadata) {
            Some(Ok(address)) => {
                addresses.insert(address);
            }
            Some(Err(_)) => marks.lookup_errors += 1,
            None => {}
        }
    }
    let mut recordings = HashMap::<(PathBuf, String), MarkedRecording>::new();
    for address in addresses {
        let Ok(segment_dir) = resolve_exact_dir(
            journal_root,
            &address.day,
            &address.stream,
            &address.segment_key,
            address.layout,
        ) else {
            marks.lookup_errors += 1;
            continue;
        };
        let recording = recordings
            .entry((segment_dir, address.source.clone()))
            .or_insert_with_key(|(dir, source)| MarkedRecording::read(dir, source));
        if !recording.marked_as_owner(principal_id, address.sentence_id) {
            continue;
        }
        marks.recordings.insert((
            address.day.clone(),
            address.stream.clone(),
            address.segment_key.clone(),
        ));
        if !recording.counts_toward_a_voice() {
            continue;
        }
        let Some(embedding) = recording.embedding(address.sentence_id) else {
            marks.without_voice_data += 1;
            continue;
        };
        marks.lines.push(ManualOwnerEmbedding {
            embedding,
            jsonl_path: recording.jsonl_path(),
            day: address.day,
            stream: address.stream,
            segment_key: address.segment_key,
            source: address.source,
            sentence_id: address.sentence_id,
        });
    }
    marks
}

fn evaluate_confirmed_tier(
    journal_root: &Path,
    owner_dir: &str,
) -> Result<ConfirmedGate, OwnerProvisionalError> {
    let centroid = crate::owner_centroid::owner_centroid_file_in(journal_root, owner_dir)
        .map_err(OwnerProvisionalError::EntityPath)?;
    if !centroid.exists() {
        return Ok(ConfirmedGate::Absent);
    }
    let gate = match load_centroid_of_admitted_owner_in(journal_root, owner_dir) {
        Ok(Some(centroid)) => ConfirmedGate::Resolved(centroid),
        Ok(None) => ConfirmedGate::Suppressed(OwnerTierReason::ConfirmedZeroNorm),
        Err(OwnerCentroidError::MissingRequiredMember(_)) => {
            ConfirmedGate::Suppressed(OwnerTierReason::ConfirmedIncomplete)
        }
        Err(_) => ConfirmedGate::Suppressed(OwnerTierReason::ConfirmedUnreadable),
    };
    Ok(gate)
}

fn parse_python_int(value: &Value) -> Option<i64> {
    match value {
        Value::Bool(value) => Some(i64::from(*value)),
        Value::Number(value) => value
            .as_i64()
            .or_else(|| value.as_u64().and_then(|value| i64::try_from(value).ok()))
            .or_else(|| {
                let value = value.as_f64()?;
                (value.is_finite() && value >= i64::MIN as f64 && value < i64::MAX as f64)
                    .then_some(value.trunc() as i64)
            }),
        Value::String(value) => {
            let value = value.trim();
            let bytes = value.as_bytes();
            if bytes.contains(&b'_') {
                for (index, byte) in bytes.iter().enumerate() {
                    if *byte == b'_'
                        && (index == 0
                            || index + 1 == bytes.len()
                            || !bytes[index - 1].is_ascii_digit()
                            || !bytes[index + 1].is_ascii_digit())
                    {
                        return None;
                    }
                }
                value.replace('_', "").parse().ok()
            } else {
                value.parse().ok()
            }
        }
        Value::Null | Value::Array(_) | Value::Object(_) => None,
    }
}

/// The address one saved sample gives. `None` when it names no line, and an
/// error when it names a kind of recording this version doesn't know.
fn mark_address(metadata: &str) -> Option<Result<MarkAddress, VoiceprintOperationError>> {
    let row = serde_json::from_str::<Value>(metadata).ok()?;
    let text = |field| row.get(field)?.as_str().map(ToOwned::to_owned);
    let day = text("day")?;
    let segment_key = text("segment_key")?;
    let source = text("source")?;
    let sentence_id = parse_python_int(row.get("sentence_id")?)?;
    let key = match voiceprint_key_from_metadata(&row) {
        Ok(key) => key,
        Err(error) => return Some(Err(error)),
    };
    let [
        ..,
        CanonicalKeyField::Str(stream),
        CanonicalKeyField::Str(layout),
    ] = key.0
    else {
        return None;
    };
    Some(Ok(MarkAddress {
        day,
        segment_key,
        source,
        sentence_id,
        stream,
        layout: if layout == "direct" {
            SegmentLayout::Direct
        } else {
            SegmentLayout::Named
        },
    }))
}

/// What the marks on one recording are checked against. Each file is read
/// once, and only when a mark needs it.
struct MarkedRecording {
    dir: PathBuf,
    source: String,
    /// Speaker and method of each labelled line. A line with two rows is
    /// `None`: it doesn't say who spoke. Empty unless the labels were made
    /// from the transcript that is there now.
    labels: HashMap<i64, Option<(String, String)>>,
    counts: OnceCell<bool>,
    embeddings: OnceCell<Option<EmbeddingsFile>>,
}

impl MarkedRecording {
    fn read(dir: &Path, source: &str) -> Self {
        let mut labels = HashMap::new();
        for row in current_label_rows(dir, source) {
            let Some(id) = row.get("sentence_id").and_then(parse_python_int) else {
                continue;
            };
            let text = |field| {
                row.get(field)
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned()
            };
            labels
                .entry(id)
                .and_modify(|label| *label = None)
                .or_insert_with(|| Some((text("speaker"), text("method"))));
        }
        Self {
            dir: dir.to_path_buf(),
            source: source.to_owned(),
            labels,
            counts: OnceCell::new(),
            embeddings: OnceCell::new(),
        }
    }

    fn jsonl_path(&self) -> PathBuf {
        self.dir.join(format!("{}.jsonl", self.source))
    }

    fn marked_as_owner(&self, principal_id: &str, sentence_id: i64) -> bool {
        matches!(
            self.labels.get(&sentence_id),
            Some(Some((speaker, method)))
                if speaker == principal_id && MANUAL_OWNER_METHODS.contains(&method.as_str())
        )
    }

    /// A recording where people talk over each other teaches no voice, and one
    /// from the retired voice model can't be compared with current lines.
    fn counts_toward_a_voice(&self) -> bool {
        *self.counts.get_or_init(|| {
            segment_overlap_fraction(&self.jsonl_path()) <= f64::from(NOISY_FLYWHEEL_OVERLAP_MAX)
                && !source_from_retired_model(&self.dir, &self.source)
        })
    }

    fn embedding(&self, sentence_id: i64) -> Option<Vec<f32>> {
        self.embeddings
            .get_or_init(|| {
                load_embeddings_file(&self.dir.join(format!("{}.npz", self.source)))
                    .ok()
                    .flatten()
            })
            .as_ref()?
            .statements
            .iter()
            .find(|(id, _)| *id == sentence_id)
            .map(|(_, embedding)| embedding.clone())
    }
}

/// A recording's label rows, when they were made from the transcript of
/// `source` that is there now.
fn current_label_rows(dir: &Path, source: &str) -> Vec<Value> {
    let Some(mut payload) = fs::read(dir.join("talents/speaker_labels.json"))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
        .filter(|payload| {
            solstone_core_transcripts::speaker_label_source(dir)
                .0
                .as_deref()
                == Some(source)
                && solstone_core_transcripts::label_source_matches(payload, Some(source), dir)
        })
    else {
        return Vec::new();
    };
    match payload.get_mut("labels").map(Value::take) {
        Some(Value::Array(rows)) => rows,
        _ => Vec::new(),
    }
}

fn mean_embedding(lines: &[ManualOwnerEmbedding]) -> Vec<f32> {
    let mut mean = vec![0.0; lines[0].embedding.len()];
    for line in lines {
        for (mean_value, value) in mean.iter_mut().zip(&line.embedding) {
            *mean_value += value;
        }
    }
    let count = lines.len() as f32;
    mean.iter_mut().for_each(|value| *value /= count);
    mean
}

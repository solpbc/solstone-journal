// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use crate::window_catalog;
use solstone_core_convey_http::coalesce::ResponseLocale;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::{Extension, Json};
use serde::Serialize;
use serde_json::Value;
use solstone_core_convey_http::envelope::error_envelope;
use solstone_core_journal_io::{DEFAULT_STREAM, SegmentLayout};

use crate::JournalRoot;
use crate::speakers_calendar::{
    admitted_speaker_ids, day_dirs, has_audio_embedding_source, iter_segments,
    label_has_admitted_speaker, live_entities,
};
use crate::speakers_npz::{load_voiceprints, owner_centroid_summary};
use solstone_core_speaker_resolve::segment_catalog::{
    CatalogBuildError, SegmentLookup, decode_stream_layout_value, lookup_segment,
};

pub(crate) const QUALITY_WINDOW_DAYS: usize = 30;

pub async fn quality(
    locale: Option<axum::Extension<ResponseLocale>>,
    Extension(root): Extension<Arc<JournalRoot>>,
) -> Response {
    let locale = window_catalog::response_locale(locale);
    solstone_core_convey_http::owner_read::spawn_blocking_response(
        solstone_core_convey_http::owner_read::OwnerReadRole::SpeakersQuality,
        move || match quality_status(&root.0) {
            Ok(status) => Json(status).into_response(),
            Err(QualityError::IdentityInvalid) => error_envelope(
                "speaker_owner_identity_invalid",
                window_catalog::text(locale, "journal.window.speakers.error.speaker.quality.couldn.t.be.loaded.because.your.configured.owner.identity"),
                window_catalog::text(locale, "journal.window.speakers.error.configured.owner.identity.is.not.admitted"),
                StatusCode::CONFLICT,
            )
            .into_response(),
            Err(QualityError::Archive(error)) => error_envelope(
                "speaker_command_failed", window_catalog::text(locale, "journal.window.speakers.error.that.speaker.command.didn.t.finish"), error,
                StatusCode::INTERNAL_SERVER_ERROR,
            ).into_response(),
            Err(QualityError::Catalog(error)) => error_envelope(
                "speaker_command_failed",
                window_catalog::text(locale, "journal.window.speakers.error.that.speaker.command.didn.t.finish"),
                error.to_string(),
                StatusCode::INTERNAL_SERVER_ERROR,
            )
            .into_response(),
        },
    )
    .await
}

#[derive(Debug)]
pub(crate) enum QualityError {
    IdentityInvalid,
    Catalog(CatalogBuildError),
    Archive(String),
}

pub(crate) fn quality_status(root: &Path) -> Result<QualityStatus, QualityError> {
    // The label counts don't depend on who the owner is. While the owner
    // hasn't added their name they are still true, and only the owner's own
    // voice has nothing to report yet.
    let live = live_entities(root);
    let principal = match solstone_core_speaker_resolve::owner_admission::admitted_owner_among(
        live.iter().map(|(_, entity)| entity),
    ) {
        solstone_core_speaker_resolve::owner_admission::OwnerAdmission::Admitted(id) => {
            let folder = live
                .iter()
                .find(|(_, entity)| entity.id == id)
                .map(|(folder, _)| folder.clone())
                .unwrap_or_else(|| id.clone());
            Some((id, folder))
        }
        solstone_core_speaker_resolve::owner_admission::OwnerAdmission::Invalid
            if crate::speakers_owner::owner_identity_needed(root) =>
        {
            None
        }
        solstone_core_speaker_resolve::owner_admission::OwnerAdmission::Invalid => {
            return Err(QualityError::IdentityInvalid);
        }
    };
    let entities: Vec<(String, Value)> = live
        .into_iter()
        .map(|(_, entity)| (entity.id, entity.value))
        .collect();
    let admitted_speaker_ids = admitted_speaker_ids(&entities);
    let mut window_days = day_dirs(root).map_err(QualityError::Catalog)?;
    window_days.sort_by(|left, right| right.cmp(left));
    window_days.truncate(QUALITY_WINDOW_DAYS);
    let mut counters = Counters::default();
    for day in &window_days {
        for segment in iter_segments(root, day).map_err(QualityError::Catalog)? {
            if !has_audio_embedding_source(&segment.path) {
                continue;
            }
            count_segment_quality(&segment.path, &mut counters, &admitted_speaker_ids);
        }
    }
    let voiceprint = principal
        .as_ref()
        .map(|_| solstone_core_speaker_resolve::owner_voice::voiceprint_state(root));
    quality_status_with_preloaded(
        root,
        principal
            .as_ref()
            .map(|(id, folder)| (id.as_str(), folder.as_str())),
        voiceprint.as_ref(),
        window_days.len(),
        counters,
    )
}

pub(crate) fn quality_status_with_preloaded(
    root: &Path,
    principal: Option<(&str, &str)>,
    voiceprint: Option<&BTreeMap<String, Value>>,
    quality_window_count: usize,
    counters: Counters,
) -> Result<QualityStatus, QualityError> {
    Ok(QualityStatus {
        quality_window_days: QUALITY_WINDOW_DAYS,
        quality_window_count,
        quality_window_error_count: counters.unreadable_files.total_window_count,
        attribution_states: serde_json::json!({
            "matched":counters.tier_histogram.high_statements,
            "maybe":counters.tier_histogram.medium_statements,
            "unknown":counters.tier_histogram.unlabeled_sentence_statements+counters.tier_histogram.margin_declined_statements
        }),
        tier_histogram: counters.tier_histogram,
        demotions_by_class: counters.demotions_by_class,
        corrections_window_count: counters.corrections_window_count,
        unreadable_files: counters.unreadable_files,
        empty_labels_without_skipped_segments: counters.empty_labels_without_skipped_segments,
        owner_voice: match principal {
            Some((principal_id, owner_folder)) => {
                owner_voice_state_in(root, principal_id, owner_folder, voiceprint)
                    .map_err(|error| QualityError::Archive(error.to_string()))?
            }
            None => OwnerVoice::identity_needed(),
        },
    })
}

#[derive(Default)]
pub(crate) struct Counters {
    tier_histogram: TierHistogram,
    demotions_by_class: DemotionsByClass,
    corrections_window_count: usize,
    unreadable_files: UnreadableFiles,
    empty_labels_without_skipped_segments: usize,
}

impl Counters {
    pub(crate) fn merge(&mut self, other: Self) {
        let Self {
            tier_histogram:
                TierHistogram {
                    high_statements,
                    medium_statements,
                    margin_declined_statements,
                    unlabeled_sentence_statements,
                    skipped_stub_segments,
                    no_labels_file_segments,
                },
            demotions_by_class:
                DemotionsByClass {
                    owner_margin_declined,
                    acoustic_margin_declined,
                },
            corrections_window_count,
            unreadable_files:
                UnreadableFiles {
                    speaker_labels_window_count,
                    speaker_corrections_window_count,
                    total_window_count,
                },
            empty_labels_without_skipped_segments,
        } = other;
        self.tier_histogram.high_statements += high_statements;
        self.tier_histogram.medium_statements += medium_statements;
        self.tier_histogram.margin_declined_statements += margin_declined_statements;
        self.tier_histogram.unlabeled_sentence_statements += unlabeled_sentence_statements;
        self.tier_histogram.skipped_stub_segments += skipped_stub_segments;
        self.tier_histogram.no_labels_file_segments += no_labels_file_segments;
        merge_demotions(
            &mut self.demotions_by_class.owner_margin_declined,
            owner_margin_declined,
        );
        merge_demotions(
            &mut self.demotions_by_class.acoustic_margin_declined,
            acoustic_margin_declined,
        );
        self.corrections_window_count += corrections_window_count;
        self.unreadable_files.speaker_labels_window_count += speaker_labels_window_count;
        self.unreadable_files.speaker_corrections_window_count += speaker_corrections_window_count;
        self.unreadable_files.total_window_count += total_window_count;
        self.empty_labels_without_skipped_segments += empty_labels_without_skipped_segments;
    }
}

fn merge_demotions(dst: &mut DemotionCounts, src: DemotionCounts) {
    let DemotionCounts {
        high_statements,
        medium_statements,
        none_statements,
        total_statements,
    } = src;
    dst.high_statements += high_statements;
    dst.medium_statements += medium_statements;
    dst.none_statements += none_statements;
    dst.total_statements += total_statements;
}

#[derive(Default, Serialize)]
struct TierHistogram {
    high_statements: usize,
    medium_statements: usize,
    margin_declined_statements: usize,
    unlabeled_sentence_statements: usize,
    skipped_stub_segments: usize,
    no_labels_file_segments: usize,
}

#[derive(Default, Serialize)]
struct DemotionsByClass {
    owner_margin_declined: DemotionCounts,
    acoustic_margin_declined: DemotionCounts,
}

#[derive(Default, Serialize)]
struct DemotionCounts {
    high_statements: usize,
    medium_statements: usize,
    none_statements: usize,
    total_statements: usize,
}

#[derive(Default, Serialize)]
struct UnreadableFiles {
    speaker_labels_window_count: usize,
    speaker_corrections_window_count: usize,
    total_window_count: usize,
}

#[derive(Serialize)]
pub(crate) struct QualityStatus {
    attribution_states: Value,
    quality_window_days: usize,
    quality_window_count: usize,
    quality_window_error_count: usize,
    tier_histogram: TierHistogram,
    demotions_by_class: DemotionsByClass,
    corrections_window_count: usize,
    unreadable_files: UnreadableFiles,
    empty_labels_without_skipped_segments: usize,
    owner_voice: OwnerVoice,
}

#[derive(Serialize)]
struct OwnerVoice {
    bootstrap_state: &'static str,
    status: String,
    centroid_saved: bool,
    evidence_tier: Option<String>,
    evidence_count: i32,
    manual_tag_lookup_error_count: usize,
    built_at: Option<String>,
    refreshed_at: Option<String>,
}

impl OwnerVoice {
    fn identity_needed() -> Self {
        Self {
            bootstrap_state: crate::speakers_owner::OWNER_IDENTITY_NEEDED_STATUS,
            status: crate::speakers_owner::OWNER_IDENTITY_NEEDED_STATUS.to_owned(),
            centroid_saved: false,
            evidence_tier: None,
            evidence_count: 0,
            manual_tag_lookup_error_count: 0,
            built_at: None,
            refreshed_at: None,
        }
    }
}

fn count_segment_quality(
    segment: &Path,
    counters: &mut Counters,
    admitted_speaker_ids: &BTreeSet<String>,
) {
    let effective = crate::speakers_calendar::effective_speaker_labels(segment, None);
    count_segment_quality_with_effective(
        segment,
        effective.as_ref(),
        counters,
        admitted_speaker_ids,
    );
}

pub(crate) fn count_segment_quality_with_effective(
    segment: &Path,
    effective: Option<&Value>,
    counters: &mut Counters,
    admitted_speaker_ids: &BTreeSet<String>,
) {
    count_label_file(segment, counters);
    if let Some(effective) = effective
        && let Some(rows) = effective.get("labels").and_then(Value::as_array)
    {
        for row in rows {
            count_label(row, counters, admitted_speaker_ids);
        }
    }
    count_corrections_file(&segment.join("talents/speaker_corrections.json"), counters);
}

fn count_label_file(segment: &Path, counters: &mut Counters) {
    let path = segment.join("talents/speaker_labels.json");
    if !path.exists() {
        counters.tier_histogram.no_labels_file_segments += 1;
        return;
    }
    let Some(payload) = read_json_object(&path) else {
        count_unreadable(counters, UnreadableKind::Labels);
        return;
    };
    let Some(labels) = payload.get("labels").and_then(Value::as_array) else {
        count_unreadable(counters, UnreadableKind::Labels);
        return;
    };
    if !labels.iter().all(label_is_classifiable) {
        count_unreadable(counters, UnreadableKind::Labels);
        return;
    }
    if payload.get("skipped") == Some(&Value::Bool(true)) {
        counters.tier_histogram.skipped_stub_segments += 1;
    } else if labels.is_empty() {
        counters.empty_labels_without_skipped_segments += 1;
    }
    let (source, _) = solstone_core_transcripts::speaker_label_source(segment);
    if !solstone_core_transcripts::retired_machine_source(segment, source.as_deref())
        && solstone_core_transcripts::label_source_matches(&payload, source.as_deref(), segment)
    {
        for label in labels {
            count_label_demotions(label, counters);
        }
    }
}

fn label_is_classifiable(label: &Value) -> bool {
    label
        .as_object()
        .is_some_and(|label| match label.get("confidence") {
            None | Some(Value::Null) => true,
            Some(Value::String(value)) => value == "high" || value == "medium",
            _ => false,
        })
}

fn count_label_demotions(label: &Value, counters: &mut Counters) {
    let confidence = label.get("confidence").and_then(Value::as_str);
    let owner_declined = label.get("owner_margin_declined") == Some(&Value::Bool(true));
    let acoustic_declined = label.get("acoustic_margin_declined") == Some(&Value::Bool(true));
    if owner_declined {
        count_demotion(
            &mut counters.demotions_by_class.owner_margin_declined,
            confidence,
        );
    }
    if acoustic_declined {
        count_demotion(
            &mut counters.demotions_by_class.acoustic_margin_declined,
            confidence,
        );
    }
}

fn count_label(label: &Value, counters: &mut Counters, admitted_speaker_ids: &BTreeSet<String>) {
    match quality_tier_for_label(label, admitted_speaker_ids) {
        "high_statements" => counters.tier_histogram.high_statements += 1,
        "medium_statements" => counters.tier_histogram.medium_statements += 1,
        "margin_declined_statements" => {
            counters.tier_histogram.margin_declined_statements += 1;
        }
        "unlabeled_sentence_statements" => {
            counters.tier_histogram.unlabeled_sentence_statements += 1;
        }
        _ => unreachable!("quality tier is fixed"),
    }
}

pub(crate) fn label_has_ineligible_speaker(
    label: &Value,
    admitted_speaker_ids: &BTreeSet<String>,
) -> bool {
    !label_has_admitted_speaker(label, admitted_speaker_ids)
}

pub(crate) fn quality_tier_for_label(
    label: &Value,
    admitted_speaker_ids: &BTreeSet<String>,
) -> &'static str {
    if label_has_ineligible_speaker(label, admitted_speaker_ids) {
        return "unlabeled_sentence_statements";
    }
    if solstone_core_speaker_id::attribution::matched_speaker(label).is_some() {
        "high_statements"
    } else {
        "medium_statements"
    }
}

fn count_demotion(counts: &mut DemotionCounts, confidence: Option<&str>) {
    match confidence {
        Some("high") => counts.high_statements += 1,
        Some("medium") => counts.medium_statements += 1,
        _ => counts.none_statements += 1,
    }
    counts.total_statements += 1;
}

fn count_corrections_file(path: &Path, counters: &mut Counters) {
    if !path.exists() {
        return;
    }
    let Some(payload) = read_json_object(path) else {
        count_unreadable(counters, UnreadableKind::Corrections);
        return;
    };
    let corrections = payload
        .get("corrections")
        .cloned()
        .unwrap_or_else(|| Value::Array(Vec::new()));
    let Some(corrections) = corrections.as_array() else {
        count_unreadable(counters, UnreadableKind::Corrections);
        return;
    };
    if !corrections.iter().all(Value::is_object) {
        count_unreadable(counters, UnreadableKind::Corrections);
        return;
    }
    counters.corrections_window_count += corrections.len();
}

enum UnreadableKind {
    Labels,
    Corrections,
}

fn count_unreadable(counters: &mut Counters, kind: UnreadableKind) {
    match kind {
        UnreadableKind::Labels => counters.unreadable_files.speaker_labels_window_count += 1,
        UnreadableKind::Corrections => {
            counters.unreadable_files.speaker_corrections_window_count += 1;
        }
    }
    counters.unreadable_files.total_window_count += 1;
}

fn read_json_object(path: &Path) -> Option<Value> {
    let value: Value = serde_json::from_slice(&fs::read(path).ok()?).ok()?;
    value.is_object().then_some(value)
}

/// The folder that holds the principal's files, as the entity store resolves
/// its id; the id itself when the store has no entity for it.
pub(crate) fn principal_folder(root: &Path, principal_id: &str) -> String {
    solstone_core_entity::read_identity_map(root)
        .ok()
        .and_then(|map| map.resolved.get(principal_id).cloned())
        .unwrap_or_else(|| principal_id.to_owned())
}

#[cfg(test)]
fn owner_voice_state(
    root: &Path,
    principal_id: &str,
) -> Result<OwnerVoice, solstone_core_journal_io::zip2_name::Zip2NameFailure> {
    let folder = principal_folder(root, principal_id);
    owner_voice_state_in(root, principal_id, &folder, None)
}

fn owner_voice_state_in(
    root: &Path,
    principal_id: &str,
    owner_folder: &str,
    preloaded_voiceprint: Option<&BTreeMap<String, Value>>,
) -> Result<OwnerVoice, solstone_core_journal_io::zip2_name::Zip2NameFailure> {
    let owned_voiceprint;
    let voiceprint = match preloaded_voiceprint {
        Some(vp) => vp,
        None => {
            owned_voiceprint = solstone_core_speaker_resolve::owner_voice::voiceprint_state(root);
            &owned_voiceprint
        }
    };
    let status = voiceprint
        .get("status")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .unwrap_or_else(|| "none".to_owned());
    let manual_stats = manual_owner_tag_stats_in(root, principal_id, owner_folder)?;
    if let Ok(path) =
        solstone_core_speaker_resolve::owner_centroid::owner_centroid_file_in(root, owner_folder)
        && let Some(centroid) = owner_centroid_summary(&path)?
    {
        return Ok(OwnerVoice {
            bootstrap_state: "bootstrapped",
            status,
            centroid_saved: true,
            evidence_tier: Some(centroid.evidence_tier),
            evidence_count: centroid.cluster_size,
            manual_tag_lookup_error_count: manual_stats.lookup_error_count,
            built_at: centroid.created_at,
            refreshed_at: Some(centroid.last_refreshed_at),
        });
    }
    Ok(OwnerVoice {
        bootstrap_state: "pre_bootstrap",
        status,
        centroid_saved: false,
        evidence_tier: voiceprint
            .get("evidence_tier")
            .and_then(Value::as_str)
            .map(str::to_owned),
        evidence_count: i32::try_from(manual_stats.manual_tags_count).unwrap_or(i32::MAX),
        manual_tag_lookup_error_count: manual_stats.lookup_error_count,
        built_at: None,
        refreshed_at: None,
    })
}

#[derive(Default)]
pub(crate) struct ManualOwnerTagStats {
    pub(crate) manual_tags_count: usize,
    pub(crate) streams_represented: usize,
    pub(crate) lookup_error_count: usize,
}

pub(crate) fn count_manual_owner_tags(
    root: &Path,
    principal_id: &str,
) -> Result<usize, solstone_core_journal_io::zip2_name::Zip2NameFailure> {
    Ok(manual_owner_tag_stats(root, principal_id)?.manual_tags_count)
}

pub(crate) fn manual_owner_tag_stats(
    root: &Path,
    principal_id: &str,
) -> Result<ManualOwnerTagStats, solstone_core_journal_io::zip2_name::Zip2NameFailure> {
    let folder = principal_folder(root, principal_id);
    manual_owner_tag_stats_in(root, principal_id, &folder)
}

pub(crate) fn manual_owner_tag_stats_in(
    root: &Path,
    principal_id: &str,
    owner_folder: &str,
) -> Result<ManualOwnerTagStats, solstone_core_journal_io::zip2_name::Zip2NameFailure> {
    let Some(path) = solstone_core_entity::entity_voiceprints_path(root, owner_folder).ok() else {
        return Ok(ManualOwnerTagStats {
            manual_tags_count: 0,
            streams_represented: 0,
            lookup_error_count: 0,
        });
    };
    let Some(voiceprints) = load_voiceprints(&path)? else {
        return Ok(ManualOwnerTagStats {
            manual_tags_count: 0,
            streams_represented: 0,
            lookup_error_count: 0,
        });
    };
    let mut latest =
        BTreeMap::<(String, String, String, String, String, i64), (i64, usize, Value)>::new();
    let mut invalid_layout_count = 0;
    for (index, row) in voiceprints.metadata.into_iter().enumerate() {
        let Some(day) = row.get("day").and_then(Value::as_str) else {
            continue;
        };
        let Some(segment_key) = row.get("segment_key").and_then(Value::as_str) else {
            continue;
        };
        let Some(source) = row.get("source").and_then(Value::as_str) else {
            continue;
        };
        let Some(sentence_id) = value_as_i64(row.get("sentence_id")) else {
            continue;
        };
        let layout = match decode_stream_layout_value(row.get("stream_layout")) {
            Ok(SegmentLayout::Direct) => "direct",
            Ok(SegmentLayout::Named) => "named",
            Err(_) => {
                invalid_layout_count += 1;
                continue;
            }
        };
        let added_at = value_as_i64(row.get("added_at")).unwrap_or(-1);
        let key = (
            day.to_owned(),
            layout.to_owned(),
            row.get("stream")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned(),
            segment_key.to_owned(),
            source.to_owned(),
            sentence_id,
        );
        if latest
            .get(&key)
            .is_none_or(|current| (added_at, index) > (current.0, current.1))
        {
            latest.insert(key, (added_at, index, row));
        }
    }
    let mut manual_tags_count = 0;
    let mut lookup_error_count = invalid_layout_count;
    let mut streams = std::collections::BTreeSet::new();
    let mut reads = ManualOwnerTagReads::default();
    for (_, _, row) in latest.into_values() {
        match manual_owner_tag_stream(root, principal_id, &row, &mut reads) {
            ManualOwnerTagResolution::Tagged(stream) => {
                manual_tags_count += 1;
                if !stream.is_empty() {
                    streams.insert(stream);
                }
            }
            ManualOwnerTagResolution::LookupError => lookup_error_count += 1,
            ManualOwnerTagResolution::NotTagged => {}
        }
    }
    Ok(ManualOwnerTagStats {
        manual_tags_count,
        streams_represented: streams.len(),
        lookup_error_count,
    })
}

fn value_as_i64(value: Option<&Value>) -> Option<i64> {
    value
        .and_then(Value::as_i64)
        .or_else(|| value.and_then(Value::as_str)?.parse().ok())
}

enum ManualOwnerTagResolution {
    Tagged(String),
    NotTagged,
    LookupError,
}

// A request validates many statements from the same recordings. Read each
// label file and source overlap once, without retaining data across requests.
#[derive(Default)]
struct ManualOwnerTagReads {
    labels: BTreeMap<PathBuf, Option<Value>>,
    overlap: BTreeMap<PathBuf, f64>,
}

fn manual_owner_tag_stream(
    root: &Path,
    principal_id: &str,
    row: &Value,
    reads: &mut ManualOwnerTagReads,
) -> ManualOwnerTagResolution {
    let Some(day) = row.get("day").and_then(Value::as_str) else {
        return ManualOwnerTagResolution::NotTagged;
    };
    let Some(segment_key) = row.get("segment_key").and_then(Value::as_str) else {
        return ManualOwnerTagResolution::NotTagged;
    };
    let Some(source) = row.get("source").and_then(Value::as_str) else {
        return ManualOwnerTagResolution::NotTagged;
    };
    let Some(sentence_id) = value_as_i64(row.get("sentence_id")) else {
        return ManualOwnerTagResolution::NotTagged;
    };
    let Ok(layout) = decode_stream_layout_value(row.get("stream_layout")) else {
        return ManualOwnerTagResolution::LookupError;
    };
    let stream = match (
        layout,
        row.get("stream")
            .and_then(Value::as_str)
            .filter(|stream| !stream.is_empty()),
    ) {
        (SegmentLayout::Direct, _) => DEFAULT_STREAM,
        (SegmentLayout::Named, Some(stream)) => stream,
        (SegmentLayout::Named, None) => return ManualOwnerTagResolution::LookupError,
    };
    let segment = match lookup_segment(root, day, stream, segment_key, Ok(layout)) {
        SegmentLookup::Present(path) => path,
        SegmentLookup::Absent | SegmentLookup::MalformedLayout | SegmentLookup::Failed(_) => {
            return ManualOwnerTagResolution::LookupError;
        }
    };
    // Marks on recordings from the retired speaker model don't build the
    // voice, so they don't count toward it either.
    if solstone_core_speaker_resolve::retired_model::source_from_retired_model(&segment, source) {
        return ManualOwnerTagResolution::NotTagged;
    }
    let labels = reads
        .labels
        .entry(segment.join("talents/speaker_labels.json"))
        .or_insert_with_key(|path| read_json_object(path));
    let Some(labels) = labels
        .as_ref()
        .filter(|payload| {
            solstone_core_transcripts::speaker_label_source(&segment)
                .0
                .as_deref()
                == Some(source)
                && solstone_core_transcripts::label_source_matches(payload, Some(source), &segment)
        })
        .and_then(|payload| payload.get("labels").and_then(Value::as_array))
    else {
        return ManualOwnerTagResolution::NotTagged;
    };
    let mut matching = labels
        .iter()
        .filter(|row| value_as_i64(row.get("sentence_id")) == Some(sentence_id));
    let Some(label) = matching.next() else {
        return ManualOwnerTagResolution::NotTagged;
    };
    if matching.next().is_some() {
        return ManualOwnerTagResolution::NotTagged;
    }
    if label.get("speaker").and_then(Value::as_str) != Some(principal_id) {
        return ManualOwnerTagResolution::NotTagged;
    }
    if !matches!(
        label.get("method").and_then(Value::as_str),
        Some("user_assigned" | "user_corrected" | "user_confirmed")
    ) {
        return ManualOwnerTagResolution::NotTagged;
    }
    let overlap = reads
        .overlap
        .entry(segment.join(format!("{source}.jsonl")))
        .or_insert_with_key(|path| {
            solstone_core_speaker_resolve::owner_detection::segment_overlap_fraction(path)
        });
    if *overlap <= 0.10 {
        ManualOwnerTagResolution::Tagged(stream.to_owned())
    } else {
        ManualOwnerTagResolution::NotTagged
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use serde_json::json;

    use super::{quality_status, quality_tier_for_label};
    use crate::speakers_npz::owner_centroid_summary;
    use std::path::Path;

    #[test]
    fn manual_owner_reads_report_unproved_names_instead_of_empty_counts() {
        let root = tempfile::tempdir().unwrap();
        let entity = root.path().join("entities/person");
        std::fs::create_dir_all(&entity).unwrap();
        std::fs::write(
            entity.join("entity.json"),
            br#"{"id":"person","type":"Person","is_principal":true}"#,
        )
        .unwrap();
        assert_eq!(
            super::count_manual_owner_tags(root.path(), "person").unwrap(),
            0
        );
        std::fs::write(
            entity.join("voiceprints.npz"),
            crate::speakers_npz::tests::colliding("embeddings.npy", b"x"),
        )
        .unwrap();
        assert!(super::manual_owner_tag_stats(root.path(), "person").is_err());
        assert!(super::count_manual_owner_tags(root.path(), "person").is_err());
        assert!(super::owner_voice_state(root.path(), "person").is_err());
    }

    #[test]
    fn empty_journal_has_pre_bootstrap_quality() {
        let root = std::env::temp_dir().join("solstone-quality-empty-test");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("chronicle")).expect("chronicle creates");
        std::fs::create_dir_all(root.join("entities/owner")).expect("owner creates");
        std::fs::write(
            root.join("entities/owner/entity.json"),
            r#"{"id":"owner","type":"Person","is_principal":true}"#,
        )
        .expect("owner writes");
        let status = serde_json::to_value(quality_status(&root).expect("quality builds"))
            .expect("quality serializes");
        assert_eq!(status["quality_window_count"], 0);
        assert_eq!(status["owner_voice"]["bootstrap_state"], "pre_bootstrap");
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn quality_counts_without_an_admitted_owner_and_says_the_owner_is_needed() {
        // A journal whose owner hasn't added their name has no principal.
        let root = tempfile::tempdir().expect("temporary journal");
        std::fs::create_dir_all(root.path().join("chronicle")).expect("chronicle creates");
        std::fs::create_dir_all(root.path().join("entities/someone")).expect("person creates");
        std::fs::write(
            root.path().join("entities/someone/entity.json"),
            r#"{"id":"someone","type":"Person"}"#,
        )
        .expect("person writes");
        let status = serde_json::to_value(quality_status(root.path()).expect("quality builds"))
            .expect("quality serializes");
        assert_eq!(status["quality_window_count"], 0);
        assert_eq!(status["owner_voice"]["bootstrap_state"], "identity_needed");
        assert_eq!(status["owner_voice"]["centroid_saved"], false);
    }

    #[test]
    fn the_principal_files_are_read_from_the_folder_holding_its_id() {
        let root = tempfile::tempdir().expect("temporary journal");
        std::fs::create_dir_all(root.path().join("entities/a")).expect("owner creates");
        std::fs::write(
            root.path().join("entities/a/entity.json"),
            r#"{"id":"b","type":"Person","is_principal":true}"#,
        )
        .expect("owner writes");
        assert_eq!(super::principal_folder(root.path(), "b"), "a");
        assert_eq!(super::principal_folder(root.path(), "unknown"), "unknown");
    }

    #[test]
    fn missing_centroid_is_not_loaded() {
        assert!(
            owner_centroid_summary(Path::new("missing-owner-centroid.npz"))
                .expect("missing file is a proved absence")
                .is_none()
        );
    }

    #[test]
    fn manual_owner_tag_stream_reads_direct_layout() {
        let root = tempfile::TempDir::new_in("/var/tmp").expect("journal");
        let segment = root.path().join("chronicle/20260731/080000_300");
        std::fs::create_dir_all(segment.join("talents")).expect("direct");
        std::fs::write(
            segment.join("talents/speaker_labels.json"),
            r#"{"labels":[{"sentence_id":1,"speaker":"ada_lovelace","method":"user_assigned"}]}"#,
        )
        .expect("labels");
        std::fs::write(
            segment.join("mic_audio.jsonl"),
            "{\"overlap_fraction\":0}\n",
        )
        .expect("jsonl");
        let row = serde_json::json!({
            "day": "20260731", "segment_key": "080000_300", "source": "mic_audio",
            "sentence_id": 1, "stream_layout": "direct"
        });
        let stream = super::manual_owner_tag_stream(
            root.path(),
            "ada_lovelace",
            &row,
            &mut super::ManualOwnerTagReads::default(),
        );
        assert!(matches!(
            stream,
            super::ManualOwnerTagResolution::Tagged(ref value) if value == "_default"
        ));
        // A later request must see an owner's correction, not an earlier read.
        std::fs::write(
            segment.join("talents/speaker_labels.json"),
            r#"{"labels":[{"sentence_id":1,"speaker":"someone_else","method":"user_corrected"}]}"#,
        )
        .unwrap();
        let corrected = super::manual_owner_tag_stream(
            root.path(),
            "ada_lovelace",
            &row,
            &mut super::ManualOwnerTagReads::default(),
        );
        assert!(matches!(
            corrected,
            super::ManualOwnerTagResolution::NotTagged
        ));
    }

    #[test]
    fn invalid_speaker_is_reclassified_as_unlabeled() {
        let admitted = BTreeSet::from(["person".to_owned()]);
        assert_eq!(
            quality_tier_for_label(
                &json!({"speaker":"tool","confidence":"high","method":"acoustic","attribution_policy":2}),
                &admitted
            ),
            "unlabeled_sentence_statements"
        );
        assert_eq!(
            quality_tier_for_label(
                &json!({"speaker":"person","confidence":"high","method":"acoustic","attribution_policy":2}),
                &admitted
            ),
            "high_statements"
        );
        assert_eq!(
            quality_tier_for_label(&json!({"confidence":"high"}), &admitted),
            "unlabeled_sentence_statements"
        );
    }
}

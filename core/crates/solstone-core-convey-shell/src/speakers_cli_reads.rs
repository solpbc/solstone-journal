// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! CLI-shaped, read-only speaker routes.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::sync::Arc;

use axum::extract::{Path as RoutePath, Query};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::{Extension, Json};
use serde::Deserialize;
use serde_json::{Map, Value, json};
use solstone_core_convey_http::coalesce::ResponseLocale;
use solstone_core_convey_http::envelope::error_envelope;
use solstone_core_convey_http::owner_read::{OwnerReadRole, spawn_blocking_response};
use solstone_core_journal_io::SegmentLayout;

use crate::JournalRoot;
use crate::speakers_calendar::{
    has_audio_embedding_source, is_day, label_has_admitted_speaker, live_entities,
    scan_segment_embeddings,
};
use crate::speakers_quality::{
    Counters as QualityCounters, QUALITY_WINDOW_DAYS, count_segment_quality_with_effective,
    label_has_ineligible_speaker, quality_status_with_preloaded,
};
use crate::speakers_review::is_admissible_speaker_entity;
use crate::speakers_source::is_safe_source_component;
use crate::window_catalog;
use solstone_core_speaker_resolve::candidate_tracker::CONSOLIDATE_MIN_INTERVALS;
use solstone_core_speaker_resolve::page_names::page_voice_names;
use solstone_core_speaker_resolve::segment_catalog::{
    CatalogedSegment, SegmentLookup, catalog_days, catalog_journal, catalog_journal_for_days,
    decode_stream_layout, lookup_segment,
};

const STATUS_SCAN_WORKERS: usize = 4;
const STATUS_SCAN_CHUNK_SIZE: usize = 32;

#[derive(Debug, Deserialize)]
pub struct LimitQuery {
    limit: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
pub struct StreamLayoutQuery {
    stream_layout: Option<String>,
}

pub async fn segments(
    Extension(root): Extension<Arc<JournalRoot>>,
    locale: Option<Extension<ResponseLocale>>,
    RoutePath(day): RoutePath<String>,
    Query(query): Query<LimitQuery>,
) -> Response {
    let locale = window_catalog::response_locale(locale);
    if !is_day(&day) {
        return err(
            locale,
            "invalid_day",
            "journal.window.speakers.error.that.day.couldn.t.be.used",
            "Invalid day format",
            StatusCode::BAD_REQUEST,
        );
    }
    let limit = match query
        .limit
        .as_deref()
        .unwrap_or("20")
        .trim()
        .parse::<usize>()
    {
        Ok(value) if value > 0 => value,
        _ => {
            return err(
                locale,
                "invalid_request_value",
                "journal.window.speakers.error.one.of.those.values.couldn.t.be.used",
                "limit must be a positive integer",
                StatusCode::BAD_REQUEST,
            );
        }
    };
    spawn_blocking_response(OwnerReadRole::SpeakersSegmentsCli, move || {
        let mut segments = match scan_segment_embeddings(&root.0, &day) {
            Ok(segments) => segments,
            Err(error) => {
                return err(
                    locale,
                    "speaker_command_failed",
                    "journal.window.speakers.error.that.speaker.command.didn.t.finish",
                    &error.to_string(),
                    StatusCode::INTERNAL_SERVER_ERROR,
                );
            }
        };
        segments.sort_by(|left, right| left.key.cmp(&right.key));
        let total = segments.len();
        let values = segments
            .into_iter()
            .take(limit)
            .map(|segment| segment.payload)
            .collect::<Vec<_>>();
        Json(json!({"success":true,"day":day,"segments":values,"returned":values.len(),"limit":limit,"total":total})).into_response()
    })
    .await
}

pub async fn review(
    Extension(root): Extension<Arc<JournalRoot>>,
    locale: Option<Extension<ResponseLocale>>,
    RoutePath((day, stream, segment_key, source)): RoutePath<(String, String, String, String)>,
    Query(query): Query<StreamLayoutQuery>,
) -> Response {
    let locale = window_catalog::response_locale(locale);
    if !is_day(&day) {
        return err(
            locale,
            "invalid_day",
            "journal.window.speakers.error.that.day.couldn.t.be.used",
            "Invalid day format",
            StatusCode::BAD_REQUEST,
        );
    }
    if !is_safe_source_component(&source) {
        return err(
            locale,
            "invalid_request_value",
            "journal.window.speakers.attribution.attribution.response.source.name.is.invalid",
            "use one file name, without a path",
            StatusCode::BAD_REQUEST,
        );
    }
    spawn_blocking_response(OwnerReadRole::SpeakersReviewCli, move || {
        let layout = decode_stream_layout(query.stream_layout.as_deref());
        let segment = match lookup_segment(
            &root.0,
            &day,
            &stream,
            &segment_key,
            layout,
        ) {
            SegmentLookup::Present(path) => path,
            SegmentLookup::Absent => {
                return err(
                    locale,
                    "speaker_review_unavailable",
                    "journal.window.speakers.error.that.speaker.review.couldn.t.be.loaded",
                    "No transcript found",
                    StatusCode::NOT_FOUND,
                );
            }
            SegmentLookup::MalformedLayout => {
                return err(
                    locale,
                    "invalid_segment_or_stream",
                    "journal.window.speakers.attribution.attribution.response.that.segment.or.stream.couldn.t",
                    "Invalid segment key or stream",
                    StatusCode::BAD_REQUEST,
                );
            }
            SegmentLookup::Failed(error) => {
                return err(
                    locale,
                    "speaker_command_failed",
                    "journal.window.speakers.error.that.speaker.command.didn.t.finish",
                    &error.to_string(),
                    StatusCode::INTERNAL_SERVER_ERROR,
                );
            }
        };
        let transcript = segment.join(format!("{source}.jsonl"));
        let Ok(raw) = fs::read_to_string(transcript) else {
            return err(
                locale,
                "speaker_review_unavailable",
                "journal.window.speakers.error.that.speaker.review.couldn.t.be.loaded",
                "No transcript found",
                StatusCode::NOT_FOUND,
            );
        };
        let embedded = match embedded_sentence_ids(&segment.join(format!("{source}.npz"))) {
            Ok(embedded) => embedded,
            Err(error) => return err(
                locale,
                "speaker_command_failed",
                "journal.window.speakers.error.that.speaker.command.didn.t.finish",
                &error.to_string(),
                StatusCode::INTERNAL_SERVER_ERROR,
            ),
        };
        let labels = labels_by_sentence(&segment, &source);
        let live = live_entities(&root.0);
        let names = page_voice_names(&root.0, &live);
        let admitted_speaker_ids = live
            .iter()
            .filter(|(_, entity)| is_admissible_speaker_entity(&entity.value))
            .map(|(_, entity)| entity.id.clone())
            .collect::<BTreeSet<_>>();
        let mut ordinal = 0;
        let sentences = raw.lines().enumerate().filter_map(|(index, line)| {
            let entry: Value = serde_json::from_str(line).ok()?;
            let record = entry.as_object()?;
            if !record.contains_key("start") && !record.contains_key("text") {
                return None;
            }
            let coordinate = solstone_core_transcripts::next_line_coordinate(record, &mut ordinal);
            let ordinal_id = record.get("start").and_then(|_| i64::try_from(ordinal).ok());
            let id = ordinal_id.or_else(|| i64::try_from(index.max(1)).ok())?;
            let verified = ordinal_id == Some(id) && coordinate == Some(id);
            let label = labels.get(&id).filter(|_| verified);
            let active = active_speaker_label(label, &admitted_speaker_ids);
            let matched = active.and_then(solstone_core_speaker_id::attribution::matched_speaker);
            let speaker = label.and_then(Value::as_object).and_then(|row| names.named_id(row));
            let candidate = active.and_then(solstone_core_speaker_id::attribution::candidate_speaker);
            let revision = candidate.and_then(|_| {
                Some(solstone_core_speaker_id::attribution::review_revision(
                    active?.as_object()?,
                    &source,
                    &solstone_core_speaker_id::owner_line_labels::LineFingerprint::of_record(record),
                ))
            });
            let method = label.and_then(|value| value.get("method")).and_then(Value::as_str);
            Some(json!({
                "sentence_id": id,
                "text": entry.get("text").and_then(Value::as_str).unwrap_or_default(),
                "has_embedding": verified && embedded.contains(&id),
                "speaker": speaker,
                "candidate": candidate,
                "review_revision": revision,
                "confidence": active.and_then(|value| value.get("confidence")),
                "method": active.and_then(|value| value.get("method")),
                "needs_review": matched.is_none() && method != Some("user_labeled"),
            }))
        }).collect::<Vec<_>>();
        Json(json!({"success":true,"day":day,"stream_layout":layout_name(layout.expect("successful lookup decoded layout")),"stream":stream,"segment_key":segment_key,"source":source,"sentences":sentences})).into_response()
    })
    .await
}

pub async fn status(
    Extension(root): Extension<Arc<JournalRoot>>,
    locale: Option<Extension<ResponseLocale>>,
) -> Response {
    let locale = window_catalog::response_locale(locale);
    spawn_blocking_response(
        OwnerReadRole::SpeakersStatus,
        move || match build_status_response(locale, &root.0) {
            Ok(body) => Json(body).into_response(),
            Err(response) => *response,
        },
    )
    .await
}

fn build_status_response(locale: &str, root: &Path) -> Result<Value, Box<Response>> {
    let live = live_entities(root);
    let owner_id = match solstone_core_speaker_resolve::owner_admission::admitted_owner_among(
        live.iter().map(|(_, entity)| entity),
    ) {
        solstone_core_speaker_resolve::owner_admission::OwnerAdmission::Admitted(id) => id,
        solstone_core_speaker_resolve::owner_admission::OwnerAdmission::Invalid => {
            return Err(Box::new(err(
                locale,
                "speaker_owner_identity_invalid",
                "journal.window.speakers.error.status.owner.identity.invalid",
                "configured owner identity is not admitted",
                StatusCode::CONFLICT,
            )));
        }
    };
    let usable = crate::speakers_known::guest_usability(root, &live, Some(&owner_id));
    let entities: BTreeMap<String, FiledEntity> = live
        .into_iter()
        .map(|(folder, entity)| {
            (
                entity.id,
                FiledEntity {
                    folder,
                    value: entity.value,
                },
            )
        })
        .collect();
    let owner_folder = entities
        .get(&owner_id)
        .map(|entry| entry.folder.as_str())
        .unwrap_or(owner_id.as_str());
    let admitted_speaker_ids = entities
        .iter()
        .filter(|(_, entity)| is_admissible_speaker_entity(&entity.value))
        .map(|(entity_id, _)| entity_id.clone())
        .collect::<BTreeSet<_>>();
    let voiceprint = solstone_core_speaker_resolve::owner_voice::voiceprint_state(root);
    let all_days = catalog_days(root).map_err(|error| {
        Box::new(err(
            locale,
            "speaker_command_failed",
            "journal.window.speakers.error.that.speaker.command.didn.t.finish",
            &error.to_string(),
            StatusCode::INTERNAL_SERVER_ERROR,
        ))
    })?;
    let window_start = all_days.len().saturating_sub(QUALITY_WINDOW_DAYS);
    let window_days: BTreeSet<&str> = all_days[window_start..]
        .iter()
        .map(String::as_str)
        .collect();
    let quality_window_count = window_days.len();
    let segments = catalog_journal_for_days(root, &all_days).map_err(|error| {
        Box::new(err(
            locale,
            "speaker_command_failed",
            "journal.window.speakers.error.that.speaker.command.didn.t.finish",
            &error.to_string(),
            StatusCode::INTERNAL_SERVER_ERROR,
        ))
    })?;
    let owner = owner_section(locale, root, &voiceprint, owner_folder).map_err(|detail| {
        Box::new(err(
            locale,
            "speaker_command_failed",
            "journal.window.speakers.error.that.speaker.command.didn.t.finish",
            &detail,
            StatusCode::INTERNAL_SERVER_ERROR,
        ))
    })?;
    let speakers =
        speakers_section(root, &entities, &admitted_speaker_ids, usable).map_err(|detail| {
            Box::new(err(
                locale,
                "speaker_command_failed",
                "journal.window.speakers.error.that.speaker.command.didn.t.finish",
                &detail.to_string(),
                StatusCode::INTERNAL_SERVER_ERROR,
            ))
        })?;
    let scan = scan_status_segments(&segments, &admitted_speaker_ids, &window_days);
    let quality = quality_status_with_preloaded(
        root,
        Some((&owner_id, owner_folder)),
        Some(&voiceprint),
        quality_window_count,
        scan.quality_counters,
    )
    .map_err(|error| {
        Box::new(err(
            locale,
            "speaker_command_failed",
            "journal.window.speakers.error.that.speaker.command.didn.t.finish",
            &format!("{error:?}"),
            StatusCode::INTERNAL_SERVER_ERROR,
        ))
    })?;
    let range = scan
        .embedding_days
        .first()
        .zip(scan.embedding_days.last())
        .map(|(first, last)| json!([first, last]));
    Ok(json!({
        "embeddings": {
            "segments": scan.embedding_segments,
            "streams": scan.embedding_streams,
            "days": scan.embedding_days.len(),
            "date_range": range,
        },
        "owner": owner,
        "speakers": speakers,
        "pool": pool_section(root),
        "clusters": clusters_section(root),
        "imports": {
            "meetings_files": scan.meetings_files,
            "screen_files": scan.screen_files,
        },
        "attribution": {
            "files": scan.attribution_files,
            "labels": scan.attribution_labels,
            "by_confidence": scan.attribution_confidence,
            "by_method": scan.attribution_method,
        },
        "quality": quality,
    }))
}

#[derive(Default)]
struct StatusSegmentScan {
    embedding_segments: usize,
    embedding_streams: BTreeMap<String, usize>,
    embedding_days: BTreeSet<String>,
    meetings_files: usize,
    screen_files: usize,
    attribution_files: usize,
    attribution_labels: usize,
    attribution_confidence: BTreeMap<String, usize>,
    attribution_method: BTreeMap<String, usize>,
    quality_counters: QualityCounters,
}

impl StatusSegmentScan {
    fn visit(
        &mut self,
        segment: &CatalogedSegment,
        admitted_speaker_ids: &BTreeSet<String>,
        window_days: &BTreeSet<&str>,
    ) {
        let has_audio = has_audio_embedding_source(&segment.path);
        if has_audio {
            self.embedding_segments += 1;
            self.embedding_days.insert(segment.day.clone());
            *self
                .embedding_streams
                .entry(segment.stream.clone())
                .or_default() += 1;
        }
        if segment.path.join("meetings.md").exists() {
            self.meetings_files += 1;
        }
        if segment.path.join("talents/screen.json").exists() {
            self.screen_files += 1;
        }
        let effective = crate::speakers_calendar::effective_speaker_labels(&segment.path, None);
        if let Some(rows) = effective
            .as_ref()
            .and_then(|value| value.get("labels").and_then(Value::as_array))
        {
            self.attribution_files += 1;
            for row in rows {
                self.attribution_labels += 1;
                let ineligible = label_has_ineligible_speaker(row, admitted_speaker_ids);
                *self
                    .attribution_confidence
                    .entry(
                        (!ineligible)
                            .then(|| row.get("confidence"))
                            .flatten()
                            .and_then(Value::as_str)
                            .unwrap_or("unknown")
                            .to_owned(),
                    )
                    .or_default() += 1;
                *self
                    .attribution_method
                    .entry(
                        (!ineligible)
                            .then(|| row.get("method"))
                            .flatten()
                            .and_then(Value::as_str)
                            .unwrap_or("unknown")
                            .to_owned(),
                    )
                    .or_default() += 1;
            }
        }
        if has_audio && window_days.contains(segment.day.as_str()) {
            count_segment_quality_with_effective(
                &segment.path,
                effective.as_ref(),
                &mut self.quality_counters,
                admitted_speaker_ids,
            );
        }
    }

    fn merge(&mut self, other: Self) {
        let Self {
            embedding_segments,
            embedding_streams,
            embedding_days,
            meetings_files,
            screen_files,
            attribution_files,
            attribution_labels,
            attribution_confidence,
            attribution_method,
            quality_counters,
        } = other;
        self.embedding_segments += embedding_segments;
        for (stream, count) in embedding_streams {
            *self.embedding_streams.entry(stream).or_default() += count;
        }
        self.embedding_days.extend(embedding_days);
        self.meetings_files += meetings_files;
        self.screen_files += screen_files;
        self.attribution_files += attribution_files;
        self.attribution_labels += attribution_labels;
        for (key, count) in attribution_confidence {
            *self.attribution_confidence.entry(key).or_default() += count;
        }
        for (key, count) in attribution_method {
            *self.attribution_method.entry(key).or_default() += count;
        }
        self.quality_counters.merge(quality_counters);
    }
}

fn scan_status_segments(
    segments: &[CatalogedSegment],
    admitted_speaker_ids: &BTreeSet<String>,
    window_days: &BTreeSet<&str>,
) -> StatusSegmentScan {
    if segments.len() <= STATUS_SCAN_CHUNK_SIZE {
        let mut acc = StatusSegmentScan::default();
        for segment in segments {
            acc.visit(segment, admitted_speaker_ids, window_days);
        }
        return acc;
    }
    let chunk_count = segments.len().div_ceil(STATUS_SCAN_CHUNK_SIZE);
    let worker_count = STATUS_SCAN_WORKERS.min(chunk_count);
    let next_chunk = std::sync::atomic::AtomicUsize::new(0);
    let partials: Vec<StatusSegmentScan> = std::thread::scope(|scope| {
        let mut handles = Vec::with_capacity(worker_count);
        for _ in 0..worker_count {
            handles.push(scope.spawn(|| {
                let mut local = StatusSegmentScan::default();
                loop {
                    let chunk = next_chunk.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let start = chunk.saturating_mul(STATUS_SCAN_CHUNK_SIZE);
                    if start >= segments.len() {
                        break;
                    }
                    let end = (start + STATUS_SCAN_CHUNK_SIZE).min(segments.len());
                    for segment in &segments[start..end] {
                        local.visit(segment, admitted_speaker_ids, window_days);
                    }
                }
                local
            }));
        }
        let mut out = Vec::with_capacity(worker_count);
        for handle in handles {
            match handle.join() {
                Ok(local) => out.push(local),
                Err(payload) => std::panic::resume_unwind(payload),
            }
        }
        out
    });
    let mut merged = StatusSegmentScan::default();
    for partial in partials {
        merged.merge(partial);
    }
    merged
}

#[cfg(test)]
fn attribution_section(
    segments: &[CatalogedSegment],
    admitted_speaker_ids: &BTreeSet<String>,
) -> Value {
    let empty_window = BTreeSet::new();
    let scan = scan_status_segments(segments, admitted_speaker_ids, &empty_window);
    json!({
        "files": scan.attribution_files,
        "labels": scan.attribution_labels,
        "by_confidence": scan.attribution_confidence,
        "by_method": scan.attribution_method,
    })
}

pub async fn suggest(
    Extension(root): Extension<Arc<JournalRoot>>,
    locale: Option<Extension<ResponseLocale>>,
    Query(query): Query<LimitQuery>,
) -> Response {
    let locale = window_catalog::response_locale(locale);
    let limit = match query
        .limit
        .as_deref()
        .unwrap_or("5")
        .trim()
        .parse::<usize>()
    {
        Ok(value) => value,
        _ => {
            return err(
                locale,
                "invalid_request_value",
                "journal.window.speakers.error.one.of.those.values.couldn.t.be.used",
                "limit must be an integer",
                StatusCode::BAD_REQUEST,
            );
        }
    };
    spawn_blocking_response(OwnerReadRole::SpeakersSuggest, move || {
        let segments = match catalog_journal(&root.0) {
            Ok(segments) => segments,
            Err(error) => {
                return err(
                    locale,
                    "speaker_command_failed",
                    "journal.window.speakers.error.that.speaker.command.didn.t.finish",
                    &error.to_string(),
                    StatusCode::INTERNAL_SERVER_ERROR,
                );
            }
        };
        let mut suggestions = Vec::new();
        suggestions.extend(import_linkable(&root.0, &segments));
        suggestions.extend(candidate_pair_suggestions(&root.0));
        let admitted = crate::speakers_calendar::admitted_speaker_ids(
            &crate::speakers_calendar::load_all_journal_entities(&root.0),
        );
        suggestions.extend(low_confidence_suggestions(&segments, &admitted));
        suggestions.sort_by_key(suggestion_sort_key);
        let items = suggestions.into_iter().take(limit).collect::<Vec<_>>();
        Json(json!({"status":"ok","items":items,"issues":[],"markdown":format_suggestions(locale, &items)}))
            .into_response()
    })
    .await
}

pub async fn keep_separate(Extension(root): Extension<Arc<JournalRoot>>) -> Response {
    spawn_blocking_response(OwnerReadRole::SpeakersKeepSeparate, move || {
        let assertions =
            fold_keep_separate(&jsonl_values(&root.0.join("speakers/keep-separate.jsonl")));
        Json(json!({"assertions":assertions,"total":assertions.len()})).into_response()
    })
    .await
}

pub async fn dismissals(Extension(root): Extension<Arc<JournalRoot>>) -> Response {
    spawn_blocking_response(OwnerReadRole::SpeakersDismissals, move || {
        let dismissals = fold_dismissals(&jsonl_values(
            &root.0.join("speakers/cluster-dismissals.jsonl"),
        ));
        Json(json!({"dismissals":dismissals,"total":dismissals.len()})).into_response()
    })
    .await
}

fn err(locale: &str, code: &str, message_id: &str, detail: &str, status: StatusCode) -> Response {
    error_envelope(
        code,
        window_catalog::text(locale, message_id),
        detail,
        status,
    )
    .into_response()
}

fn labels_by_sentence(segment: &Path, source: &str) -> BTreeMap<i64, Value> {
    crate::speakers_calendar::effective_speaker_labels(segment, Some(source))
        .and_then(|value| value.get("labels").and_then(Value::as_array).cloned())
        .unwrap_or_default()
        .into_iter()
        .filter_map(|label| {
            label
                .get("sentence_id")
                .and_then(Value::as_i64)
                .map(|id| (id, label))
        })
        .collect()
}

fn active_speaker_label<'a>(
    label: Option<&'a Value>,
    admitted_speaker_ids: &BTreeSet<String>,
) -> Option<&'a Value> {
    label.filter(|label| label_has_admitted_speaker(label, admitted_speaker_ids))
}

fn embedded_sentence_ids(
    path: &Path,
) -> Result<BTreeSet<i64>, solstone_core_journal_io::zip2_name::Zip2NameFailure> {
    Ok(match crate::speakers_npz::load_segment_embeddings(path)? {
        Some(data) => data.statement_ids.into_iter().map(i64::from).collect(),
        None => BTreeSet::new(),
    })
}

fn read_json(path: &Path) -> Option<Value> {
    serde_json::from_slice(&fs::read(path).ok()?).ok()
}

fn jsonl_values(path: &Path) -> Vec<Value> {
    fs::read_to_string(path)
        .ok()
        .into_iter()
        .flat_map(|raw| {
            raw.lines()
                .filter_map(|line| serde_json::from_str(line).ok())
                .collect::<Vec<Value>>()
        })
        .collect()
}

/// A live entity with the folder it was read from.
struct FiledEntity {
    folder: String,
    value: Value,
}

fn owner_section(
    locale: &str,
    root: &Path,
    voiceprint: &BTreeMap<String, Value>,
    owner_folder: &str,
) -> Result<Value, String> {
    let status = voiceprint
        .get("status")
        .cloned()
        .unwrap_or_else(|| json!("none"));
    let mut result = Map::new();
    result.insert("status".to_owned(), status.clone());
    let status_text = status.as_str().unwrap_or("none");
    if status_text == "candidate" {
        for key in [
            "cluster_size",
            "detected_at",
            "streams_represented",
            "recommendation",
            "evidence_tier",
        ] {
            result.insert(
                key.to_owned(),
                voiceprint.get(key).cloned().unwrap_or(Value::Null),
            );
        }
        result.insert("candidate_available".to_owned(), Value::Bool(true));
        result.insert("next_step".to_owned(), json!("confirm_candidate"));
        result.insert(
            "guidance".to_owned(),
            json!(window_catalog::text(
                locale,
                "journal.window.speakers.cli.owner.candidate.guidance",
            )),
        );
    } else if status_text == "low_quality" {
        for (key, default) in [
            ("source", json!("candidate_pool")),
            ("low_quality_reason", json!("")),
            ("observed_value", json!(0.0)),
            ("threshold_value", json!(0.0)),
            ("evidence_tier", Value::Null),
            ("intra_cosine_p25_bound", Value::Null),
            ("segments_checked", json!(0)),
            ("attempted_at", json!("")),
        ] {
            result.insert(
                key.to_owned(),
                voiceprint.get(key).cloned().unwrap_or(default),
            );
        }
    } else if status_text == "no_cluster" {
        for key in ["segments_checked", "attempted_at"] {
            result.insert(
                key.to_owned(),
                voiceprint.get(key).cloned().unwrap_or(Value::Null),
            );
        }
    }
    let centroid = match solstone_core_speaker_resolve::owner_centroid::owner_centroid_file_in(
        root,
        owner_folder,
    ) {
        Ok(path) => {
            crate::speakers_npz::owner_centroid_summary(&path).map_err(|error| error.to_string())?
        }
        Err(_) => None,
    };
    result.insert("centroid_saved".to_owned(), Value::Bool(centroid.is_some()));
    if status_text == "confirmed"
        && let Some(centroid) = centroid
    {
        result.insert("centroid_metadata".to_owned(), json!({"cluster_size":centroid.cluster_size,"streams":Value::Null,"created_at":centroid.created_at,"last_refreshed_at":centroid.last_refreshed_at,"threshold":centroid.threshold,"margin":centroid.margin,"intra_cosine_p25":Value::Null,"evidence_hash":centroid.evidence_hash,"evidence_intra_cosine_p25":centroid.evidence_intra_cosine_p25,"evidence_tier":centroid.evidence_tier}));
    }
    Ok(Value::Object(result))
}

fn speakers_section(
    root: &Path,
    entities: &BTreeMap<String, FiledEntity>,
    admitted_speaker_ids: &BTreeSet<String>,
    mut usable: impl FnMut(&str) -> bool,
) -> Result<Value, solstone_core_journal_io::zip2_name::Zip2NameFailure> {
    let mut speakers = Vec::new();
    for (id, filed) in entities {
        if !admitted_speaker_ids.contains(id) {
            continue;
        }
        // Read from the folder already in hand: resolving each id again
        // would read every person once per person.
        let Some(archive) =
            crate::speakers_npz::entity_folder_voiceprints_for_read(root, &filed.folder)?
        else {
            continue;
        };
        let entity = &filed.value;
        let metadata = archive
            .metadata
            .iter()
            .filter_map(|row| serde_json::from_str::<Value>(row).ok())
            .collect::<Vec<_>>();
        let streams = metadata
            .iter()
            .filter_map(|row| row.get("stream").and_then(Value::as_str))
            .filter(|value| !value.is_empty())
            .collect::<BTreeSet<_>>();
        let segments = metadata
            .iter()
            .map(|row| {
                (
                    row.get("day").and_then(Value::as_str).unwrap_or(""),
                    row.get("segment_key").and_then(Value::as_str).unwrap_or(""),
                )
            })
            .collect::<BTreeSet<_>>();
        let last_seen = metadata
            .iter()
            .filter_map(|row| row.get("last_seen_ts").and_then(Value::as_i64))
            .max();
        speakers.push(json!({"entity_id":id,"usable":usable(id),"name":entity.get("name").cloned().unwrap_or_else(|| json!(id)),"embedding_count":archive.rows,"segment_count":segments.len(),"streams":streams,"last_seen_ts":last_seen,"intra_cosine_p25":Value::Null}));
    }
    Ok(Value::Array(speakers))
}

fn pool_section(root: &Path) -> Value {
    let data = read_json(&root.join("awareness/speaker_candidates.json"));
    let candidates = data
        .as_ref()
        .and_then(|value| value.get("candidates").and_then(Value::as_array))
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    let mut statuses = BTreeMap::<String, usize>::new();
    let dense = candidates
        .iter()
        .filter(|candidate| {
            candidate
                .get("n_intervals")
                .and_then(Value::as_u64)
                .unwrap_or(0)
                >= CONSOLIDATE_MIN_INTERVALS as u64
        })
        .count();
    for candidate in candidates {
        *statuses
            .entry(
                candidate
                    .get("status")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned(),
            )
            .or_default() += 1;
    }
    let consolidation_summary = data
        .as_ref()
        .and_then(|value| value.get("consolidation_summary").cloned())
        .unwrap_or(Value::Null);
    json!({"candidate_count":candidates.len(),"dense_count":dense,"status_breakdown":statuses,"consolidation_summary":consolidation_summary})
}

fn clusters_section(root: &Path) -> Value {
    let Some(data) = read_json(&root.join("awareness/discovery_clusters.json")) else {
        return Value::Null;
    };
    let clusters = data
        .get("clusters")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    json!({"cached_at":data.get("version").cloned().unwrap_or(Value::Null),"count":clusters.len(),"clusters":clusters})
}

fn import_linkable(root: &Path, segments: &[CatalogedSegment]) -> Vec<Value> {
    let mut participants = BTreeMap::<String, (usize, BTreeSet<String>)>::new();
    for segment in segments {
        let Ok(text) = fs::read_to_string(segment.path.join("meetings.md")) else {
            continue;
        };
        for line in text.lines() {
            for name in line
                .split(',')
                .map(str::trim)
                .filter(|name| name.contains(' '))
            {
                let entry = participants.entry(name.to_ascii_lowercase()).or_default();
                entry.0 += 1;
                entry.1.insert(segment.day.clone());
            }
        }
    }
    let mut values = Vec::new();
    for (directory, entity) in live_entities(root) {
        let (id, entity) = (entity.id, entity.value);
        if solstone_core_entity::identity_is_principal(&entity)
            || entity.get("blocked").and_then(Value::as_bool) == Some(true)
            || solstone_core_entity::entity_voiceprints_path(root, &directory)
                .is_ok_and(|path| path.exists())
        {
            continue;
        }
        let mut names = entity
            .get("aka")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        names.push(entity.get("name").cloned().unwrap_or_else(|| json!("")));
        let matches = participants
            .iter()
            .filter(|(participant, _)| {
                names
                    .iter()
                    .filter_map(Value::as_str)
                    .any(|name| name.trim().eq_ignore_ascii_case(participant))
            })
            .collect::<Vec<_>>();
        let count = matches.iter().map(|(_, info)| info.0).sum::<usize>();
        if count == 0 {
            continue;
        }
        let days = matches
            .into_iter()
            .flat_map(|(_, info)| info.1.iter().cloned())
            .collect::<BTreeSet<_>>();
        values.push(json!({"type":"import_linkable","entity_id":id,"name":entity.get("name").cloned().unwrap_or_else(|| json!(id)),"meetings_mentioned":count,"meeting_days":days}));
    }
    values.sort_by_key(|value| {
        std::cmp::Reverse(
            value
                .get("meetings_mentioned")
                .and_then(Value::as_u64)
                .unwrap_or(0),
        )
    });
    values
}

fn candidate_pair_suggestions(root: &Path) -> Vec<Value> {
    let mut values = jsonl_values(&root.join("speakers/candidate-pair-review-candidates.jsonl")).into_iter().filter(|row| row.get("status").and_then(Value::as_str) == Some("open")).map(|row| { let evidence = row.get("evidence").cloned().unwrap_or_else(|| json!({})); json!({"type":"speaker_candidate_pair","key":row.get("key").cloned().unwrap_or(Value::Null),"anchor_a":row.get("anchor_a").cloned().unwrap_or(Value::Null),"anchor_b":row.get("anchor_b").cloned().unwrap_or(Value::Null),"similarity":row.get("similarity").or_else(|| evidence.get("similarity")).cloned().unwrap_or_else(|| json!(0.0)),"source_intervals":evidence.get("source_intervals").cloned().unwrap_or_else(|| json!(0)),"target_intervals":evidence.get("target_intervals").cloned().unwrap_or_else(|| json!(0))}) }).collect::<Vec<_>>();
    values.sort_by(|left, right| {
        right
            .get("similarity")
            .and_then(Value::as_f64)
            .partial_cmp(&left.get("similarity").and_then(Value::as_f64))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    values
}

fn low_confidence_suggestions(
    segments: &[CatalogedSegment],
    admitted: &BTreeSet<String>,
) -> Vec<Value> {
    let mut values = Vec::new();
    for segment in segments {
        let Some(payload) = crate::speakers_calendar::effective_speaker_labels(&segment.path, None)
        else {
            continue;
        };
        let Some(rows) = payload.get("labels").and_then(Value::as_array) else {
            continue;
        };
        let total = rows.len();
        let medium = rows
            .iter()
            .filter(|row| {
                crate::speakers_calendar::speaker_sentence_needs_review(
                    Some(row),
                    Some(&payload),
                    admitted,
                )
            })
            .count();
        if medium <= 10 {
            continue;
        }
        let missing = rows
            .iter()
            .filter(|row| !crate::speakers_calendar::label_has_admitted_speaker(row, admitted))
            .count();
        values.push(json!({"type":"low_confidence_review","day":segment.day,"segment_key":segment.name,"stream":segment.stream,"stream_layout":layout_name(segment.layout),"medium_or_null_count":medium,"total_labels":total,"has_speakers":segment.path.join("talents/speakers.json").is_file(),"null_proportion": if total == 0 { 0.0 } else { missing as f64 / total as f64 }}));
    }
    values.sort_by(|left, right| {
        left.get("has_speakers")
            .and_then(Value::as_bool)
            .cmp(&right.get("has_speakers").and_then(Value::as_bool))
            .then_with(|| {
                right
                    .get("null_proportion")
                    .and_then(Value::as_f64)
                    .partial_cmp(&left.get("null_proportion").and_then(Value::as_f64))
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
    });
    values
}

fn layout_name(layout: SegmentLayout) -> &'static str {
    match layout {
        SegmentLayout::Direct => "direct",
        SegmentLayout::Named => "named",
    }
}

fn suggestion_sort_key(value: &Value) -> String {
    value
        .get("type")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

fn format_suggestions(locale: &str, items: &[Value]) -> String {
    if items.is_empty() {
        return window_catalog::text(locale, "journal.window.speakers.cli.suggest.empty");
    }
    items
        .iter()
        .filter_map(|item| match item.get("type").and_then(Value::as_str) {
            Some("import_linkable") => {
                let name = item.get("name").and_then(Value::as_str).unwrap_or_default();
                let entity_id = item
                    .get("entity_id")
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                let meetings = item
                    .get("meetings_mentioned")
                    .and_then(Value::as_u64)
                    .unwrap_or(0);
                let meetings_display = meetings.to_string();
                let days = item
                    .get("meeting_days")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .collect::<Vec<_>>()
                    .join(", ");
                Some(window_catalog::render(
                    locale,
                    "journal.window.speakers.cli.suggest.import.linkable",
                    &[
                        ("name", window_catalog::CopyValue::String(name)),
                        ("entity_id", window_catalog::CopyValue::String(entity_id)),
                        (
                            "meetings",
                            window_catalog::CopyValue::String(meetings_display.as_str()),
                        ),
                        (
                            "meetings_quantity",
                            window_catalog::CopyValue::Cardinal(
                                i64::try_from(meetings).unwrap_or(i64::MAX),
                            ),
                        ),
                        ("days", window_catalog::CopyValue::String(days.as_str())),
                    ],
                ))
            }
            Some("speaker_candidate_pair") => {
                let similarity = format!(
                    "{:.2}",
                    item.get("similarity")
                        .and_then(Value::as_f64)
                        .unwrap_or(0.0)
                );
                let source_intervals = item
                    .get("source_intervals")
                    .and_then(Value::as_u64)
                    .unwrap_or(0)
                    .to_string();
                let target_intervals = item
                    .get("target_intervals")
                    .and_then(Value::as_u64)
                    .unwrap_or(0)
                    .to_string();
                Some(window_catalog::render(
                    locale,
                    "journal.window.speakers.cli.suggest.candidate.pair",
                    &[
                        (
                            "similarity",
                            window_catalog::CopyValue::String(similarity.as_str()),
                        ),
                        (
                            "source_intervals",
                            window_catalog::CopyValue::String(source_intervals.as_str()),
                        ),
                        (
                            "target_intervals",
                            window_catalog::CopyValue::String(target_intervals.as_str()),
                        ),
                    ],
                ))
            }
            Some("low_confidence_review") => {
                let day = item.get("day").and_then(Value::as_str).unwrap_or_default();
                let segment_key = item
                    .get("segment_key")
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                let medium = item
                    .get("medium_or_null_count")
                    .and_then(Value::as_u64)
                    .unwrap_or(0)
                    .to_string();
                let total = item
                    .get("total_labels")
                    .and_then(Value::as_u64)
                    .unwrap_or(0)
                    .to_string();
                Some(window_catalog::render(
                    locale,
                    "journal.window.speakers.cli.suggest.low.confidence",
                    &[
                        ("day", window_catalog::CopyValue::String(day)),
                        (
                            "segment_key",
                            window_catalog::CopyValue::String(segment_key),
                        ),
                        ("medium", window_catalog::CopyValue::String(medium.as_str())),
                        ("total", window_catalog::CopyValue::String(total.as_str())),
                    ],
                ))
            }
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn fold_keep_separate(events: &[Value]) -> Vec<Value> {
    let mut sources = BTreeMap::<String, BTreeMap<(String, Option<String>), Value>>::new();
    for event in events {
        let Some(pair) = event.get("pair_key").and_then(Value::as_str) else {
            continue;
        };
        let Some(kind) = event.get("source_kind").and_then(Value::as_str) else {
            continue;
        };
        let operation = event
            .get("operation_id")
            .and_then(Value::as_str)
            .map(str::to_owned);
        let key = (kind.to_owned(), operation.clone());
        let group = sources.entry(pair.to_owned()).or_default();
        if event.get("event_kind").and_then(Value::as_str) == Some("source_removed") {
            group.remove(&key);
            continue;
        }
        let replace = group
            .get(&key)
            .and_then(|previous| previous.get("detection_count").and_then(Value::as_i64))
            .unwrap_or(-1)
            < event
                .get("detection_count")
                .and_then(Value::as_i64)
                .unwrap_or(-1);
        if replace {
            group.insert(key, event.clone());
        }
    }
    let mut assertions = Vec::new();
    for (pair, rows) in sources {
        if rows.is_empty() {
            continue;
        }
        let values = rows.into_values().collect::<Vec<_>>();
        let ids = pair.split('|').collect::<Vec<_>>();
        if ids.len() != 2 {
            continue;
        }
        let timestamps = values
            .iter()
            .filter_map(|row| row.get("ts").and_then(Value::as_str))
            .collect::<Vec<_>>();
        assertions.push(json!({"assertion_id":format!("ks_{}", stable_id(&pair)),"pair_key":pair,"entity_id_a":ids[0],"entity_id_b":ids[1],"dismissed_detection_count":values.iter().filter_map(|row| row.get("detection_count").and_then(Value::as_i64)).max().unwrap_or(0),"source_count":values.len(),"created_at":timestamps.iter().min(),"updated_at":timestamps.iter().max(),"last_recorded_at":timestamps.iter().max()}));
    }
    assertions
}

fn fold_dismissals(events: &[Value]) -> Vec<Value> {
    let mut seen = BTreeSet::new();
    let mut values = Vec::new();
    for event in events {
        let Some(id) = event.get("dismiss_event_id").and_then(Value::as_str) else {
            continue;
        };
        if !seen.insert(id.to_owned()) {
            continue;
        }
        let members = event
            .get("members")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        values.push(json!({"dismissal_id":format!("cdsm_{}",stable_id(id)),"disposition":event.get("disposition").cloned().unwrap_or_else(|| json!("quiet")),"member_count":members.len(),"event_count":1,"created_at":event.get("ts").cloned().unwrap_or(Value::Null),"updated_at":event.get("ts").cloned().unwrap_or(Value::Null)}));
    }
    values.sort_by(|left, right| {
        left.get("dismissal_id")
            .and_then(Value::as_str)
            .cmp(&right.get("dismissal_id").and_then(Value::as_str))
    });
    values
}

fn stable_id(input: &str) -> String {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    input.hash(&mut hasher);
    format!("{:024x}", hasher.finish())
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    use serde_json::json;

    use solstone_core_journal_io::SegmentLayout;

    use super::{
        CatalogedSegment, FiledEntity, active_speaker_label, attribution_section,
        is_admissible_speaker_entity, live_entities, speakers_section,
    };

    #[test]
    fn sentence_embedding_read_reports_unproved_names_instead_of_no_embeddings() {
        let root = tempfile::tempdir().unwrap();
        let archive = root.path().join("audio.npz");
        assert!(super::embedded_sentence_ids(&archive).unwrap().is_empty());
        fs::write(
            &archive,
            crate::speakers_npz::tests::colliding("embeddings.npy", b"x"),
        )
        .unwrap();
        assert!(super::embedded_sentence_ids(&archive).is_err());
    }

    /// The status read resolved each admitted person's folder again, and each
    /// resolve read every person: a journal of thousands of people paid
    /// millions of reads per page load.
    #[test]
    fn speakers_status_reads_every_person_once() {
        let root = tempfile::tempdir().unwrap();
        for n in 0..12 {
            let id = format!("person-{n}");
            let folder = root.path().join("entities").join(&id);
            fs::create_dir_all(&folder).unwrap();
            fs::write(
                folder.join("entity.json"),
                json!({"id": id, "type": "Person", "name": format!("Person {n}")}).to_string(),
            )
            .unwrap();
            if n % 3 == 0 {
                solstone_core_entity::save_voiceprints_batch(
                    root.path(),
                    &id,
                    &[solstone_core_entity::VoiceprintItem {
                        embedding: vec![1.0; 256],
                        metadata: json!({"day":"20260808","stream":"main","segment_key":"120000_1","source":"audio","sentence_id":n}),
                    }],
                    &solstone_core_entity::EncoderIdentity {
                        id: "test".to_owned(),
                        sha256: "0".repeat(64),
                        width: 256,
                    },
                )
                .unwrap();
            }
        }
        use solstone_core_entity::test_instrumentation::{
            entities_dir_listing_count, reset_test_counters,
        };
        reset_test_counters();
        let entities = live_entities(root.path())
            .into_iter()
            .map(|(folder, entity)| {
                (
                    entity.id,
                    FiledEntity {
                        folder,
                        value: entity.value,
                    },
                )
            })
            .collect::<BTreeMap<_, _>>();
        let admitted = entities
            .iter()
            .filter(|(_, entity)| is_admissible_speaker_entity(&entity.value))
            .map(|(id, _)| id.clone())
            .collect::<BTreeSet<_>>();
        assert_eq!(admitted.len(), 12);
        let speakers = speakers_section(root.path(), &entities, &admitted, |_| false).unwrap();
        assert_eq!(speakers.as_array().map(Vec::len), Some(4));
        assert_eq!(entities_dir_listing_count(), 1);
    }

    #[test]
    fn speakers_status_reports_unproved_names_instead_of_omitting_the_person() {
        let root = tempfile::tempdir().unwrap();
        let entity = root.path().join("entities/person");
        fs::create_dir_all(&entity).unwrap();
        let value = json!({"id":"person","type":"Person"});
        fs::write(entity.join("entity.json"), value.to_string()).unwrap();
        let entities = BTreeMap::from([(
            "person".to_owned(),
            FiledEntity {
                folder: "person".to_owned(),
                value,
            },
        )]);
        let admitted = BTreeSet::from(["person".to_owned()]);
        assert_eq!(
            speakers_section(root.path(), &entities, &admitted, |_| false).unwrap(),
            json!([])
        );
        fs::write(entity.join("voiceprints.npz"), b"not a zip").unwrap();
        assert_eq!(
            speakers_section(root.path(), &entities, &admitted, |_| false).unwrap(),
            json!([])
        );
        fs::write(
            entity.join("voiceprints.npz"),
            crate::speakers_npz::tests::colliding("embeddings.npy", b"x"),
        )
        .unwrap();
        assert!(speakers_section(root.path(), &entities, &admitted, |_| false).is_err());
    }

    #[test]
    fn invalid_speakers_are_unassigned_in_cli_read_projections() {
        let root = std::env::temp_dir().join(format!(
            "solstone-cli-read-admission-{}",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("clock")
                .as_nanos()
        ));
        let segment = root.join("segment");
        fs::create_dir_all(segment.join("talents")).expect("talents directory");
        fs::write(segment.join("audio.npz"), []).expect("audio marker");
        fs::write(segment.join("audio.jsonl"), "{\"raw\":\"audio.flac\"}\n{\"start\":\"10:00:00\",\"text\":\"one\"}\n{\"start\":\"10:00:01\",\"text\":\"two\"}\n").unwrap();
        fs::write(
            segment.join("talents/speaker_labels.json"),
            json!({"labels":[
                {"sentence_id":1,"speaker":"person","confidence":"high","method":"acoustic","attribution_policy":2},
                {"sentence_id":2,"speaker":"tool","confidence":"high","method":"acoustic","attribution_policy":2}
            ]})
            .to_string(),
        )
        .expect("labels");
        let entities = BTreeMap::from([
            (
                "person".to_owned(),
                json!({"type":"Person","name":"Person"}),
            ),
            ("tool".to_owned(), json!({"type":"Tool","name":"Tool"})),
        ]);
        for entity_id in ["person", "tool"] {
            let entity_dir = root.join("entities").join(entity_id);
            fs::create_dir_all(&entity_dir).expect("entity directory");
            fs::write(
                entity_dir.join("entity.json"),
                serde_json::to_vec(&entities[entity_id]).expect("entity json"),
            )
            .expect("entity writes");
            solstone_core_entity::save_voiceprints_batch(
                &root,
                entity_id,
                &[solstone_core_entity::VoiceprintItem {
                    embedding: vec![1.0; 256],
                    metadata: json!({"day":"20260808","stream":"main","segment_key":"120000_1","source":"audio","sentence_id":1}),
                }],
                &solstone_core_entity::EncoderIdentity {
                    id: "test".to_owned(),
                    sha256: "0".repeat(64),
                    width: 256,
                },
            )
            .expect("voiceprint writes");
        }
        let segments = vec![CatalogedSegment {
            day: "20260808".to_owned(),
            layout: SegmentLayout::Named,
            stream: "main".to_owned(),
            name: "120000_1".to_owned(),
            key: "120000_1".to_owned(),
            path: segment,
        }];
        let admitted = BTreeSet::from(["person".to_owned()]);

        let filed = entities
            .iter()
            .map(|(id, value)| {
                (
                    id.clone(),
                    FiledEntity {
                        folder: id.clone(),
                        value: value.clone(),
                    },
                )
            })
            .collect::<BTreeMap<_, _>>();
        let speakers = speakers_section(&root, &filed, &admitted, |_| false).unwrap();
        assert_eq!(speakers.as_array().map(Vec::len), Some(1));
        assert_eq!(speakers[0]["entity_id"], "person");

        let attribution = attribution_section(&segments, &admitted);
        assert_eq!(attribution["by_confidence"]["high"], 1);
        assert_eq!(attribution["by_confidence"]["unknown"], 1);
        assert_eq!(attribution["by_method"]["acoustic"], 1);
        assert_eq!(attribution["by_method"]["unknown"], 1);

        assert!(active_speaker_label(Some(&json!({"speaker":"tool"})), &admitted,).is_none());
        assert!(
            active_speaker_label(
                Some(&json!({"speaker":"person","method":"user_labeled"})),
                &admitted,
            )
            .is_some()
        );
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn format_suggestions_renders_english_and_singular_meeting_count() {
        let english = crate::window_catalog::ENGLISH;
        assert_eq!(
            super::format_suggestions(english, &[]),
            "No speaker curation suggestions found."
        );
        let rendered = super::format_suggestions(
            english,
            &[
                json!({
                    "type": "import_linkable",
                    "name": "Ada",
                    "entity_id": "ada",
                    "meetings_mentioned": 1,
                    "meeting_days": ["20260808"],
                }),
                json!({
                    "type": "import_linkable",
                    "name": "Bo",
                    "entity_id": "bo",
                    "meetings_mentioned": 2,
                    "meeting_days": ["20260808", "20260809"],
                }),
                json!({
                    "type": "speaker_candidate_pair",
                    "similarity": 0.91,
                    "source_intervals": 3,
                    "target_intervals": 4,
                }),
                json!({
                    "type": "low_confidence_review",
                    "day": "20260808",
                    "segment_key": "120000_1",
                    "medium_or_null_count": 12,
                    "total_labels": 20,
                }),
            ],
        );
        assert_eq!(
            rendered,
            concat!(
                "ready to link: Ada (ada), mentioned in 1 meeting\n",
                "  days: 20260808\n",
                "ready to link: Bo (bo), mentioned in 2 meetings\n",
                "  days: 20260808, 20260809\n",
                "Speaker candidate pair: similarity 0.91 (3 vs 4 intervals)\n",
                "Low confidence review: 20260808/120000_1 — 12 of 20 labels are medium/unresolved",
            )
        );
    }

    #[test]
    fn status_fused_scan_preserves_empty_day_quality_window_and_matches_standalone_quality() {
        use sha2::{Digest, Sha256};

        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        fs::create_dir_all(root.join("entities/owner_dir")).unwrap();
        fs::write(
            root.join("entities/owner_dir/entity.json"),
            r#"{"id":"owner_id","name":"Owner","type":"Person","is_principal":true}"#,
        )
        .unwrap();
        fs::create_dir_all(root.join("awareness")).unwrap();
        fs::write(
            root.join("awareness/speaker_candidates.json"),
            r#"{"candidates":[{"status":"open","n_intervals":29},{"status":"open","n_intervals":30}],"consolidation_summary":{"merged":1}}"#,
        )
        .unwrap();

        // 35 days: days 1..=30 each have 3 segments across two streams (90 total,
        // exceeding STATUS_SCAN_CHUNK_SIZE=32 so multiple scoped workers merge partials),
        // with demotions, corrections, unreadable labels, meetings.md, and screen.json.
        // Days 31..=35 are 0-segment days inside the newest 30-day window so
        // quality_window_count MUST stay 30 and days 1..=5 MUST fall outside it.
        let transcript = "{\"start\":0,\"text\":\"hello\"}\n";
        let transcript_sha = format!("{:x}", Sha256::digest(transcript.as_bytes()));
        for d in 1..=35u32 {
            let day = if d <= 30 {
                format!("202611{d:02}")
            } else {
                format!("202612{:02}", d - 30)
            };
            let day_dir = root.join("chronicle").join(&day);
            fs::create_dir_all(&day_dir).unwrap();
            if d <= 30 {
                let seg_a = day_dir.join("090000_300");
                fs::create_dir_all(seg_a.join("talents")).unwrap();
                fs::write(seg_a.join("audio.npz"), b"not-zip").unwrap();
                fs::write(seg_a.join("audio.jsonl"), transcript).unwrap();
                fs::write(
                    seg_a.join("talents/speaker_labels.json"),
                    json!({
                        "source": "audio",
                        "source_sha256": transcript_sha,
                        "attribution_policy": 2,
                        "labels": [
                            {
                                "sentence_id": 1,
                                "speaker": "owner_id",
                                "confidence": "high",
                                "method": "acoustic"
                            },
                            {
                                "sentence_id": 2,
                                "speaker": "owner_id",
                                "confidence": "high",
                                "method": "acoustic",
                                "owner_margin_declined": true
                            }
                        ]
                    })
                    .to_string(),
                )
                .unwrap();
                fs::write(
                    seg_a.join("talents/speaker_corrections.json"),
                    r#"{"corrections":[{"sentence_id":1}]}"#,
                )
                .unwrap();

                let seg_b = day_dir.join("phone/100000_300");
                fs::create_dir_all(seg_b.join("talents")).unwrap();
                fs::write(seg_b.join("audio.npz"), b"not-zip").unwrap();
                fs::write(seg_b.join("audio.jsonl"), transcript).unwrap();
                fs::write(
                    seg_b.join("talents/speaker_labels.json"),
                    json!({
                        "source": "audio",
                        "source_sha256": transcript_sha,
                        "attribution_policy": 2,
                        "labels": [{
                            "sentence_id": 1,
                            "speaker": "owner_id",
                            "confidence": "medium",
                            "method": "acoustic",
                            "acoustic_margin_declined": true
                        }]
                    })
                    .to_string(),
                )
                .unwrap();
                fs::write(seg_b.join("meetings.md"), "Meeting notes\n").unwrap();

                let seg_c = day_dir.join("phone/110000_300");
                fs::create_dir_all(seg_c.join("talents")).unwrap();
                fs::write(seg_c.join("audio.npz"), b"not-zip").unwrap();
                fs::write(seg_c.join("talents/speaker_labels.json"), "{corrupt").unwrap();
                fs::write(seg_c.join("talents/screen.json"), "{}").unwrap();
            }
        }

        let status = super::build_status_response(crate::window_catalog::ENGLISH, root)
            .expect("status builds");
        let standalone_quality = serde_json::to_value(
            crate::speakers_quality::quality_status(root).expect("quality builds"),
        )
        .unwrap();
        assert_eq!(status["quality"], standalone_quality);
        assert_eq!(status["quality"]["quality_window_count"], 30);
        // Days 6..=30 (25 days) fall in the 30-day window; days 31..=35 are empty.
        assert_eq!(status["quality"]["tier_histogram"]["high_statements"], 25);
        assert_eq!(status["quality"]["tier_histogram"]["medium_statements"], 25);
        assert_eq!(
            status["quality"]["demotions_by_class"]["owner_margin_declined"]["total_statements"],
            25
        );
        assert_eq!(
            status["quality"]["demotions_by_class"]["acoustic_margin_declined"]["total_statements"],
            25
        );
        assert_eq!(status["quality"]["corrections_window_count"], 25);
        assert_eq!(
            status["quality"]["unreadable_files"]["speaker_labels_window_count"],
            25
        );
        assert_eq!(status["embeddings"]["segments"], 90);
        assert_eq!(status["embeddings"]["streams"]["_default"], 30);
        assert_eq!(status["embeddings"]["streams"]["phone"], 60);
        assert_eq!(status["imports"]["meetings_files"], 30);
        assert_eq!(status["imports"]["screen_files"], 30);
        assert_eq!(status["attribution"]["files"], 60);
        assert_eq!(status["attribution"]["labels"], 90);
        assert_eq!(status["pool"]["candidate_count"], 2);
        assert_eq!(status["pool"]["dense_count"], 1);
        assert_eq!(status["pool"]["consolidation_summary"]["merged"], 1);
    }
}

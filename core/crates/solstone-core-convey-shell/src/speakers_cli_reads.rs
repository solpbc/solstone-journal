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
    audio_embedding_sources, is_day, label_has_admitted_speaker, live_entities,
    scan_segment_embeddings,
};
use crate::speakers_quality::label_has_ineligible_speaker;
use crate::speakers_review::is_admissible_speaker_entity;
use crate::speakers_source::is_safe_source_component;
use crate::window_catalog;
use solstone_core_speaker_resolve::segment_catalog::{
    CatalogedSegment, SegmentLookup, catalog_journal, decode_stream_layout, lookup_segment,
};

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
        let admitted_speaker_ids = journal_entities(&root.0)
            .iter()
            .filter(|(_, entity)| is_admissible_speaker_entity(&entity.value))
            .map(|(entity_id, _)| entity_id.clone())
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
            let speaker = active.and_then(solstone_core_speaker_id::attribution::matched_speaker);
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
                "needs_review": speaker.is_none() && method != Some("user_labeled"),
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
    spawn_blocking_response(OwnerReadRole::SpeakersStatus, move || {
        let owner_id =
            match solstone_core_speaker_resolve::owner_admission::admitted_owner_id(&root.0) {
                solstone_core_speaker_resolve::owner_admission::OwnerAdmission::Admitted(id) => id,
                solstone_core_speaker_resolve::owner_admission::OwnerAdmission::Invalid => {
                    return err(
                        locale,
                        "speaker_owner_identity_invalid",
                        "journal.window.speakers.error.status.owner.identity.invalid",
                        "configured owner identity is not admitted",
                        StatusCode::CONFLICT,
                    );
                }
            };
        let entities = journal_entities(&root.0);
        let admitted_speaker_ids = entities
            .iter()
            .filter(|(_, entity)| is_admissible_speaker_entity(&entity.value))
            .map(|(entity_id, _)| entity_id.clone())
            .collect::<BTreeSet<_>>();
        let voiceprint = solstone_core_speaker_resolve::owner_voice::voiceprint_state(&root.0);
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
        let owner = match owner_section(locale, &root.0, &voiceprint, &owner_id) {
            Ok(owner) => owner,
            Err(detail) => {
                return err(
                    locale,
                    "speaker_command_failed",
                    "journal.window.speakers.error.that.speaker.command.didn.t.finish",
                    &detail,
                    StatusCode::INTERNAL_SERVER_ERROR,
                );
            }
        };
        let speakers = match speakers_section(&root.0, &entities, &admitted_speaker_ids) {
            Ok(speakers) => speakers,
            Err(detail) => {
                return err(
                    locale,
                    "speaker_command_failed",
                    "journal.window.speakers.error.that.speaker.command.didn.t.finish",
                    &detail.to_string(),
                    StatusCode::INTERNAL_SERVER_ERROR,
                );
            }
        };
        let quality = match crate::speakers_quality::quality_status(&root.0) {
            Ok(value) => value,
            Err(error) => {
                return err(
                    locale,
                    "speaker_command_failed",
                    "journal.window.speakers.error.that.speaker.command.didn.t.finish",
                    &format!("{error:?}"),
                    StatusCode::INTERNAL_SERVER_ERROR,
                );
            }
        };
        Json(json!({
            "embeddings": embeddings_section(&segments),
            "owner": owner,
            "speakers": speakers,
            "pool": pool_section(&root.0),
            "clusters": clusters_section(&root.0),
            "imports": imports_section(&segments),
            "attribution": attribution_section(&segments, &admitted_speaker_ids),
            "quality": quality,
        }))
        .into_response()
    })
    .await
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

/// Live entities by id, each with its folder, from one read of them all.
fn journal_entities(root: &Path) -> BTreeMap<String, FiledEntity> {
    live_entities(root)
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
        .collect()
}

fn embeddings_section(segments: &[CatalogedSegment]) -> Value {
    let mut streams = BTreeMap::<String, usize>::new();
    let mut days = BTreeSet::new();
    let mut total = 0usize;
    for segment in segments {
        if audio_embedding_sources(&segment.path).is_empty() {
            continue;
        }
        total += 1;
        days.insert(segment.day.clone());
        *streams.entry(segment.stream.clone()).or_default() += 1;
    }
    let range = days
        .first()
        .zip(days.last())
        .map(|(first, last)| json!([first, last]));
    json!({"segments":total,"streams":streams,"days":days.len(),"date_range":range})
}

fn owner_section(
    locale: &str,
    root: &Path,
    voiceprint: &BTreeMap<String, Value>,
    owner_id: &str,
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
    let centroid =
        match solstone_core_speaker_resolve::owner_centroid::owner_centroid_file(root, owner_id) {
            Ok(path) => crate::speakers_npz::owner_centroid_summary(&path)
                .map_err(|error| error.to_string())?,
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
        speakers.push(json!({"entity_id":id,"name":entity.get("name").cloned().unwrap_or_else(|| json!(id)),"embedding_count":archive.rows,"segment_count":segments.len(),"streams":streams,"last_seen_ts":last_seen,"intra_cosine_p25":Value::Null}));
    }
    Ok(Value::Array(speakers))
}

fn pool_section(root: &Path) -> Value {
    let candidates = read_json(&root.join("awareness/speaker_candidates.json"))
        .and_then(|value| value.get("candidates").and_then(Value::as_array).cloned())
        .unwrap_or_default();
    let mut statuses = BTreeMap::<String, usize>::new();
    let dense = candidates
        .iter()
        .filter(|candidate| {
            candidate
                .get("n_intervals")
                .and_then(Value::as_u64)
                .unwrap_or(0)
                >= 3
        })
        .count();
    for candidate in &candidates {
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
    json!({"candidate_count":candidates.len(),"dense_count":dense,"status_breakdown":statuses,"consolidation_summary":read_json(&root.join("awareness/speaker_candidates.json")).and_then(|value| value.get("consolidation_summary").cloned()).unwrap_or(Value::Null)})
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

fn imports_section(segments: &[CatalogedSegment]) -> Value {
    json!({"meetings_files":segments.iter().filter(|segment| segment.path.join("meetings.md").exists()).count(),"screen_files":segments.iter().filter(|segment| segment.path.join("talents/screen.json").exists()).count()})
}

fn attribution_section(
    segments: &[CatalogedSegment],
    admitted_speaker_ids: &BTreeSet<String>,
) -> Value {
    let mut files = 0usize;
    let mut labels = 0usize;
    let mut confidence = BTreeMap::<String, usize>::new();
    let mut method = BTreeMap::<String, usize>::new();
    for segment in segments {
        let Some(rows) = crate::speakers_calendar::effective_speaker_labels(&segment.path, None)
            .and_then(|value| value.get("labels").and_then(Value::as_array).cloned())
        else {
            continue;
        };
        files += 1;
        for row in rows {
            labels += 1;
            let ineligible = label_has_ineligible_speaker(&row, admitted_speaker_ids);
            *confidence
                .entry(
                    (!ineligible)
                        .then(|| row.get("confidence"))
                        .flatten()
                        .and_then(Value::as_str)
                        .unwrap_or("unknown")
                        .to_owned(),
                )
                .or_default() += 1;
            *method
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
    json!({"files":files,"labels":labels,"by_confidence":confidence,"by_method":method})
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
        is_admissible_speaker_entity, journal_entities, speakers_section,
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
        let entities = journal_entities(root.path());
        let admitted = entities
            .iter()
            .filter(|(_, entity)| is_admissible_speaker_entity(&entity.value))
            .map(|(id, _)| id.clone())
            .collect::<BTreeSet<_>>();
        assert_eq!(admitted.len(), 12);
        let speakers = speakers_section(root.path(), &entities, &admitted).unwrap();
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
            speakers_section(root.path(), &entities, &admitted).unwrap(),
            json!([])
        );
        fs::write(entity.join("voiceprints.npz"), b"not a zip").unwrap();
        assert_eq!(
            speakers_section(root.path(), &entities, &admitted).unwrap(),
            json!([])
        );
        fs::write(
            entity.join("voiceprints.npz"),
            crate::speakers_npz::tests::colliding("embeddings.npy", b"x"),
        )
        .unwrap();
        assert!(speakers_section(root.path(), &entities, &admitted).is_err());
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
        let speakers = speakers_section(&root, &filed, &admitted).unwrap();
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
}

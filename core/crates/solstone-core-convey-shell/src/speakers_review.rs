// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Segment speaker matching and the sentence-review read surface.

use crate::window_catalog;
use solstone_core_convey_http::coalesce::ResponseLocale;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use axum::Json;
use axum::extract::{Extension, Path as RoutePath, Query};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Deserialize;
use serde_json::{Map, Value, json};
use solstone_core_convey_http::envelope::error_envelope;
use solstone_core_entity_matching::{
    EntityNameCandidate, entity_slug, find_matching_entity as match_entity_name,
};
use solstone_core_journal_io::SegmentLayout;
use solstone_core_speaker_id::embeddings::{EmbeddingsFile, load_embeddings_file};
use solstone_core_speaker_resolve::audio_sample::audio_info;
use solstone_core_speaker_resolve::page_names::page_voice_names;
use solstone_core_transcripts::VoiceNames;

use crate::JournalRoot;
use crate::speakers_calendar::{
    effective_speaker_labels, is_day, journal_principal_id, live_entities,
    load_all_journal_entities, load_segment_speakers, parse_segment, speaker_sentence_needs_review,
    value_truthy,
};
use crate::speakers_npz::recording_for_read;
use crate::speakers_source::is_safe_source_component;
use solstone_core_speaker_resolve::segment_catalog::{
    SegmentLookup, decode_stream_layout, lookup_segment,
};

#[derive(Debug, Default, Deserialize)]
pub struct StreamLayoutQuery {
    stream_layout: Option<String>,
}

use solstone_core_convey_http::owner_read::{OwnerReadRole, spawn_blocking_response};

pub async fn segment_speakers(
    locale: Option<axum::Extension<ResponseLocale>>,
    Extension(root): Extension<Arc<JournalRoot>>,
    RoutePath((day, stream, segment_key)): RoutePath<(String, String, String)>,
    Query(query): Query<StreamLayoutQuery>,
) -> Response {
    let locale = window_catalog::response_locale(locale);
    if !is_day(&day) {
        return bad_request(
            "invalid_day",
            "that day couldn't be used.",
            "Invalid day format",
        );
    }
    spawn_blocking_response(OwnerReadRole::SpeakersSegmentSpeakers, move || {
        let segment_dir = match lookup_read_segment(
            locale,
            &root.0,
            &day,
            &stream,
            &segment_key,
            query.stream_layout.as_deref(),
        ) {
            Ok(Some(path)) => path,
            Ok(None) => {
                return Json(json!({"matched": [], "unmatched": []})).into_response();
            }
            Err(response) => return response,
        };

        let speakers = load_segment_speakers(&segment_dir);
        if speakers.is_empty() {
            return Json(json!({"matched": [], "unmatched": []})).into_response();
        }

        let entities = load_all_journal_entities(&root.0)
            .into_iter()
            .filter(|(_, entity)| !entity.get("blocked").is_some_and(value_truthy))
            .collect::<Vec<_>>();
        let mut matched = Vec::new();
        let mut unmatched = Vec::new();
        for speaker in speakers {
            if let Some(entity) = find_matching_entity(&speaker, &entities) {
                matched.push(json!({
                    "detected_name": speaker,
                    "entity_name": entity.get("name").cloned().unwrap_or(Value::Null),
                    "entity_type": entity.get("type").cloned().unwrap_or(Value::Null),
                }));
            } else {
                unmatched.push(Value::String(speaker));
            }
        }
        Json(json!({"matched": matched, "unmatched": unmatched})).into_response()
    })
    .await
}

pub async fn review(
    locale: Option<axum::Extension<ResponseLocale>>,
    Extension(root): Extension<Arc<JournalRoot>>,
    RoutePath((day, stream, segment_key, source)): RoutePath<(String, String, String, String)>,
    Query(query): Query<StreamLayoutQuery>,
) -> Response {
    let locale = window_catalog::response_locale(locale);
    if !is_day(&day) {
        return bad_request(
            "invalid_day",
            "that day couldn't be used.",
            "Invalid day format",
        );
    }
    if !is_safe_source_component(&source) {
        return bad_request(
            "invalid_request_value",
            "source name is invalid.",
            "use one file name, without a path",
        );
    }
    spawn_blocking_response(OwnerReadRole::SpeakersReview, move || {
        let layout = decode_stream_layout(query.stream_layout.as_deref());
        let segment_dir = match lookup_read_segment(locale,
            &root.0,
            &day,
            &stream,
            &segment_key,
            query.stream_layout.as_deref(),
        ) {
            Ok(Some(path)) => path,
            Ok(None) => {
                return error_envelope(
                    "speaker_review_unavailable",
                    window_catalog::text(locale, "journal.window.speakers.error.that.speaker.review.couldn.t.be.loaded"),
                    window_catalog::text(locale, "journal.window.speakers.error.no.transcript.found"),
                    StatusCode::NOT_FOUND,
                )
                .into_response();
            }
            Err(response) => return response,
        };
        let time_key = parsed_time_key(&segment_key).unwrap_or_else(|| segment_key.clone());
        let (sentences, embeddings) = match load_sentences(&segment_dir, &time_key, &source) {
            Ok(loaded) => loaded,
            Err(error) => {
                return error_envelope(
                    "speaker_review_unavailable",
                    window_catalog::text(locale, "journal.window.speakers.error.that.speaker.review.couldn.t.be.loaded"),
                    error.to_string(),
                    StatusCode::INTERNAL_SERVER_ERROR,
                )
                .into_response();
            }
        };
        if sentences.is_empty() {
            return error_envelope(
                "speaker_review_unavailable",
                window_catalog::text(locale, "journal.window.speakers.error.that.speaker.review.couldn.t.be.loaded"),
                window_catalog::text(locale, "journal.window.speakers.error.no.transcript.found"),
                StatusCode::NOT_FOUND,
            )
            .into_response();
        }

        let labels_data = effective_speaker_labels(&segment_dir, Some(&source));
        let label_map = sentence_map(labels_data.as_ref(), "labels");
        let corrections_data = load_speaker_corrections(&segment_dir);
        let correction_map = sentence_map(corrections_data.as_ref(), "corrections");
        let duration_map = embeddings.as_ref().map(duration_map).unwrap_or_default();
        let principal_id = journal_principal_id(&root.0);
        let live = live_entities(&root.0);
        let names = page_voice_names(&root.0, &live);
        let entities = live
            .into_iter()
            .map(|(_, entity)| (entity.id, entity.value))
            .collect::<Vec<_>>();
        let entity_map = entities
            .iter()
            .map(|(entity_id, entity)| (entity_id.clone(), entity))
            .collect::<BTreeMap<_, _>>();
        let admitted_speaker_ids = entities
            .iter()
            .filter(|(_, entity)| is_admissible_speaker_entity(entity))
            .map(|(entity_id, _)| entity_id.clone())
            .collect::<BTreeSet<_>>();

        let mut review_sentences = sentences
            .into_iter()
            .filter(|sentence| sentence.get("has_embedding") == Some(&Value::Bool(true))
                || label_map.get(&sentence_id(sentence)).is_some_and(|row| solstone_core_speaker_id::attribution::candidate_speaker(row).is_some()))
            .collect::<Vec<_>>();
        let mut needs_review_count = 0;
        let mut corrections_count = 0;
        for sentence in &mut review_sentences {
            let sentence_id = sentence_id(sentence);
            let sentence_object = sentence
                .as_object_mut()
                .expect("review sentence is an object");
            sentence_object.insert(
                "duration_s".to_owned(),
                json!(duration_map.get(&i64::from(sentence_id)).copied().unwrap_or(0.0)),
            );

            let record = sentence_object.remove("record").unwrap_or(Value::Null);
            let label = label_map.get(&sentence_id).filter(|_| record.as_object().is_some_and(|row|
                solstone_core_transcripts::line_coordinate(row, Some(i64::from(sentence_id))) == Some(i64::from(sentence_id))));
            if let Some(candidate) = label.filter(|row| solstone_core_speaker_id::attribution::candidate_speaker(row).is_some_and(|id| admitted_speaker_ids.contains(id)))
                && let (Some(row), Some(input)) = (candidate.as_object(), record.as_object()) {
                sentence_object.insert("review_revision".into(), json!(solstone_core_speaker_id::attribution::review_revision(row, &source, &solstone_core_speaker_id::owner_line_labels::LineFingerprint::of_record(input))));
            }
            if let Some(label) = label {
                add_label_fields(sentence_object, label, &entity_map, &names, principal_id.as_deref());
            } else {
                add_empty_label_fields(sentence_object);
            }
            let needs_review = speaker_sentence_needs_review(
                label.copied(),
                labels_data.as_ref(),
                &admitted_speaker_ids,
            );
            sentence_object.insert("needs_review".to_owned(), json!(needs_review));

            let is_correction = sentence_object
                .get("method")
                .and_then(Value::as_str)
                .is_some_and(|method| matches!(method, "user_corrected" | "user_assigned"));
            sentence_object.insert("is_correction".to_owned(), json!(is_correction));
            if let Some(correction) = correction_map.get(&sentence_id).filter(|_| is_correction) {
                add_original_speaker_fields(
                    sentence_object,
                    correction,
                    &entity_map,
                    principal_id.as_deref(),
                );
                corrections_count += 1;
            } else {
                sentence_object.insert("original_speaker_entity_id".to_owned(), Value::Null);
                sentence_object.insert("original_speaker_name".to_owned(), Value::Null);
            }
            if needs_review {
                needs_review_count += 1;
            }
        }

        let mut all_entities = entities
            .iter()
            .filter(|(_, entity)| is_admissible_speaker_entity(entity))
            .map(|(entity_id, entity)| {
                json!({
                    "entity_id": entity_id,
                    "name": entity.get("name").cloned().unwrap_or_else(|| json!(entity_id)),
                    "is_principal": principal_id.as_deref() == Some(entity_id.as_str()),
                })
            })
            .collect::<Vec<_>>();
        if principal_id.is_none()
            && let Some((entity_id, name)) = configured_principal_identity(&root.0)
            && !entities.iter().any(|(id, _)| id == &entity_id)
        {
            all_entities.push(json!({
                "entity_id": entity_id,
                "name": name,
                "is_principal": true,
            }));
        }
        all_entities.sort_by(|left, right| {
            let left_principal = left["is_principal"].as_bool().unwrap_or(false);
            let right_principal = right["is_principal"].as_bool().unwrap_or(false);
            (
                !left_principal,
                left["name"].as_str().unwrap_or_default().to_lowercase(),
            )
                .cmp(&(
                    !right_principal,
                    right["name"].as_str().unwrap_or_default().to_lowercase(),
                ))
        });

        let (audio_file, audio_mimetype) = audio_info(
            &segment_dir,
            &day,
            &stream,
            &segment_key,
            &source,
            layout.unwrap_or(SegmentLayout::Named),
        );
        let (start, end) = parse_segment(&time_key)
            .map(|(start, end, _)| (start, end))
            .unwrap_or_default();
        Json(json!({
            "segment": {"key": segment_key, "time_key": time_key, "stream": stream, "stream_layout": layout_name(layout.unwrap_or(SegmentLayout::Named)), "start": start, "end": end},
            "source": source,
            "sentences": review_sentences,
            "all_entities": all_entities,
            "audio_file": audio_file,
            "audio_mimetype": audio_mimetype,
            "has_labels": labels_data.is_some(),
            "summary": {
                "total": review_sentences.len(),
                "needs_review": needs_review_count,
                "corrections": corrections_count,
            },
        }))
        .into_response()
    })
    .await
}

fn bad_request(reason_code: &str, message: &str, detail: &str) -> Response {
    error_envelope(reason_code, message, detail, StatusCode::BAD_REQUEST).into_response()
}

#[allow(clippy::result_large_err)]
fn lookup_read_segment(
    locale: &str,
    root: &Path,
    day: &str,
    stream: &str,
    segment_key: &str,
    stream_layout: Option<&str>,
) -> Result<Option<PathBuf>, Response> {
    match lookup_segment(
        root,
        day,
        stream,
        segment_key,
        decode_stream_layout(stream_layout),
    ) {
        SegmentLookup::Present(path) => Ok(Some(path)),
        SegmentLookup::Absent => Ok(None),
        SegmentLookup::MalformedLayout => Err(bad_request(
            "invalid_segment_or_stream",
            "that segment or stream couldn't be used.",
            "Invalid segment key",
        )),
        SegmentLookup::Failed(error) => Err(error_envelope(
            "speaker_review_unavailable",
            window_catalog::text(
                locale,
                "journal.window.speakers.error.that.speaker.review.couldn.t.be.loaded",
            ),
            error.to_string(),
            StatusCode::INTERNAL_SERVER_ERROR,
        )
        .into_response()),
    }
}

const DAY_SECONDS: i64 = 86_400;

fn load_sentences(
    segment_dir: &Path,
    segment_key: &str,
    source: &str,
) -> Result<
    (Vec<Value>, Option<EmbeddingsFile>),
    solstone_core_journal_io::zip2_name::Zip2NameFailure,
> {
    let Ok(contents) = fs::read_to_string(segment_dir.join(format!("{source}.jsonl"))) else {
        return Ok((Vec::new(), None));
    };
    let lines = contents.lines().collect::<Vec<_>>();
    if lines.is_empty() {
        return Ok((Vec::new(), None));
    }
    let segment_start = segment_start_seconds(segment_key).unwrap_or(0);
    let reaches_midnight = reaches_midnight(segment_key, segment_start);
    let mut sentences = Vec::new();
    let mut ordinal = 0;
    for (index, line) in lines.into_iter().skip(1).enumerate() {
        let Some(coordinate) =
            solstone_core_transcripts::next_statement_ordinal(line, &mut ordinal)
        else {
            continue;
        };
        let id = (index + 1) as i64;
        let Ok(entry) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        let absolute_start = match entry.get("start") {
            Some(start) => match start.as_str().and_then(time_to_seconds) {
                Some(seconds) => seconds,
                None => continue,
            },
            None => 0,
        };
        let text = entry.get("text").cloned().unwrap_or_else(|| json!(""));
        sentences.push(json!({
            "id": id,
            "record": (coordinate == id).then_some(entry),
            "offset": line_offset(absolute_start, segment_start, reaches_midnight),
            "text": text,
        }));
    }
    let embeddings = recording_for_read(load_embeddings_file(
        &segment_dir.join(format!("{source}.npz")),
    ))?;
    if let Some(embeddings) = &embeddings {
        let statement_ids = embeddings
            .statements
            .iter()
            .map(|(id, _)| *id)
            .collect::<BTreeSet<_>>();
        for sentence in &mut sentences {
            let id = i64::from(sentence_id(sentence));
            sentence
                .as_object_mut()
                .expect("review sentence is an object")
                .insert(
                    "has_embedding".to_owned(),
                    json!(statement_ids.contains(&id)),
                );
        }
    }
    Ok((sentences, embeddings))
}

fn sentence_map<'a>(payload: Option<&'a Value>, key: &str) -> BTreeMap<i32, &'a Value> {
    payload
        .and_then(|payload| payload.get(key))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|entry| {
            entry
                .get("sentence_id")
                .and_then(Value::as_i64)
                .and_then(|id| i32::try_from(id).ok())
                .map(|id| (id, entry))
        })
        .collect()
}

fn load_speaker_corrections(segment_dir: &Path) -> Option<Value> {
    serde_json::from_slice(&fs::read(segment_dir.join("talents/speaker_corrections.json")).ok()?)
        .ok()
}

fn duration_map(embeddings: &EmbeddingsFile) -> BTreeMap<i64, f64> {
    embeddings
        .statements
        .iter()
        .map(|(id, _)| *id)
        .zip(embeddings.durations_s.iter().copied())
        .collect()
}

fn add_label_fields(
    sentence: &mut Map<String, Value>,
    label: &Value,
    entities: &BTreeMap<String, &Value>,
    names: &VoiceNames,
    principal_id: Option<&str>,
) {
    if let Some(candidate) =
        solstone_core_speaker_id::attribution::candidate_speaker(label).filter(|id| {
            entities
                .get(*id)
                .is_some_and(|entity| is_admissible_speaker_entity(entity))
        })
    {
        let (name, owner) = entity_display(candidate, entities, principal_id);
        sentence.insert(
            "candidate".into(),
            json!({"entity_id":candidate,"name":name,"is_owner":owner}),
        );
    }
    if let Some(entity_id) = label.as_object().and_then(|row| names.named_id(row)) {
        let (name, _) = entity_display(entity_id, entities, principal_id);
        sentence.insert("speaker_entity_id".to_owned(), json!(entity_id));
        sentence.insert("speaker_name".to_owned(), json!(name));
        sentence.insert("is_owner".to_owned(), json!(entity_id == names.principal));
    } else {
        sentence.insert("speaker_entity_id".to_owned(), Value::Null);
        sentence.insert("speaker_name".to_owned(), Value::Null);
        sentence.insert("is_owner".to_owned(), json!(false));
    }
    sentence.insert(
        "confidence".to_owned(),
        label.get("confidence").cloned().unwrap_or(Value::Null),
    );
    sentence.insert(
        "method".to_owned(),
        label.get("method").cloned().unwrap_or(Value::Null),
    );
}

fn add_empty_label_fields(sentence: &mut Map<String, Value>) {
    for key in ["speaker_entity_id", "speaker_name", "confidence", "method"] {
        sentence.insert(key.to_owned(), Value::Null);
    }
    sentence.insert("is_owner".to_owned(), json!(false));
}

fn add_original_speaker_fields(
    sentence: &mut Map<String, Value>,
    correction: &Value,
    entities: &BTreeMap<String, &Value>,
    principal_id: Option<&str>,
) {
    if let Some(entity_id) = correction
        .get("original_speaker")
        .and_then(Value::as_str)
        .filter(|entity_id| !entity_id.is_empty())
    {
        let (name, _) = entity_display(entity_id, entities, principal_id);
        sentence.insert("original_speaker_entity_id".to_owned(), json!(entity_id));
        sentence.insert("original_speaker_name".to_owned(), json!(name));
    } else {
        sentence.insert("original_speaker_entity_id".to_owned(), Value::Null);
        sentence.insert("original_speaker_name".to_owned(), Value::Null);
    }
}

fn entity_display(
    entity_id: &str,
    entities: &BTreeMap<String, &Value>,
    principal_id: Option<&str>,
) -> (String, bool) {
    let name = entities
        .get(entity_id)
        .and_then(|entity| entity.get("name"))
        .and_then(Value::as_str)
        .unwrap_or(entity_id)
        .to_owned();
    (name, principal_id == Some(entity_id))
}

fn configured_principal_identity(root: &Path) -> Option<(String, String)> {
    let config: Value =
        serde_json::from_slice(&fs::read(root.join("config/journal.json")).ok()?).ok()?;
    let identity = config.get("identity")?.as_object()?;
    let names = identity
        .get("preferred")
        .and_then(Value::as_str)
        .into_iter()
        .chain(identity.get("name").and_then(Value::as_str))
        .chain(
            identity
                .get("aliases")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_str),
        );
    for name in names {
        let name = name.trim();
        if !name.is_empty() {
            let entity_id = entity_slug(name);
            if !entity_id.is_empty() {
                return Some((entity_id, name.to_owned()));
            }
        }
    }
    None
}

fn sentence_id(sentence: &Value) -> i32 {
    sentence["id"]
        .as_i64()
        .and_then(|id| i32::try_from(id).ok())
        .expect("review sentence has an i32 ID")
}

fn segment_start_seconds(key: &str) -> Option<i64> {
    let time = key.split_once('_')?.0;
    Some(
        time[0..2].parse::<i64>().ok()? * 3_600
            + time[2..4].parse::<i64>().ok()? * 60
            + time[4..6].parse::<i64>().ok()?,
    )
}

fn reaches_midnight(key: &str, segment_start: i64) -> bool {
    key.split('_')
        .nth(1)
        .and_then(|length| length.parse::<i64>().ok())
        .and_then(|length| segment_start.checked_add(length))
        .is_some_and(|end| end >= DAY_SECONDS)
}

/// Seconds from the segment's start to a line. A line's clock starts again at
/// midnight, so in a segment that reaches it, a clock far behind the start is
/// the next day's. One just behind the start stays before it.
fn line_offset(line_clock: i64, segment_start: i64, reaches_midnight: bool) -> i64 {
    let offset = line_clock - segment_start;
    if reaches_midnight && offset < -DAY_SECONDS / 2 {
        offset + DAY_SECONDS
    } else {
        offset
    }
}

fn parsed_time_key(name: &str) -> Option<String> {
    let (time, rest) = name.split_once('_')?;
    let duration = rest.split('_').next()?;
    (time.len() == 6
        && time.bytes().all(|byte| byte.is_ascii_digit())
        && !duration.is_empty()
        && duration.bytes().all(|byte| byte.is_ascii_digit()))
    .then(|| format!("{time}_{duration}"))
}

fn layout_name(layout: SegmentLayout) -> &'static str {
    match layout {
        SegmentLayout::Direct => "direct",
        SegmentLayout::Named => "named",
    }
}

fn time_to_seconds(time: &str) -> Option<i64> {
    let mut parts = time.split(':');
    let hours = parts.next()?.parse::<i64>().ok()?;
    let minutes = parts.next()?.parse::<i64>().ok()?;
    let seconds = parts.next()?.parse::<i64>().ok()?;
    parts
        .next()
        .is_none()
        .then_some(hours * 3_600 + minutes * 60 + seconds)
}

/// Resolve names through the shared Python-compatible eight-tier matcher,
/// including its rapidfuzz-based fuzzy tier.
pub(crate) fn find_matching_entity<'a>(
    detected_name: &str,
    entities: &'a [(String, Value)],
) -> Option<&'a Value> {
    let admitted_entities = entities
        .iter()
        .filter(|(_, entity)| is_admissible_speaker_entity(entity))
        .collect::<Vec<_>>();
    let candidates = admitted_entities
        .iter()
        .map(|(_, entity)| EntityNameCandidate {
            id: entity
                .get("id")
                .and_then(Value::as_str)
                .filter(|id| !id.is_empty())
                .map(str::to_owned),
            name: entity
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned(),
            aka: string_values(entity, "aka"),
            emails: string_values(entity, "emails"),
        })
        .collect::<Vec<_>>();
    let matched = match_entity_name(detected_name, &candidates, 90.0)?;
    let (matched_directory_id, matched_entity) = *admitted_entities.get(matched.candidate_index)?;
    let emitted_id = effective_entity_id(matched_directory_id, matched_entity);
    let requires_independent_resolution = matched_directory_id.as_str() != emitted_id;
    let mut resolved_entities = entities.iter().filter(|(directory_id, entity)| {
        effective_entity_id(directory_id, entity) == emitted_id
            && (!requires_independent_resolution || directory_id != matched_directory_id)
    });
    let (_, resolved_entity) = resolved_entities.next()?;
    if !is_admissible_speaker_entity(resolved_entity)
        || resolved_entities.any(|(_, entity)| !is_admissible_speaker_entity(entity))
    {
        return None;
    }
    Some(matched_entity)
}

fn effective_entity_id<'a>(directory_id: &'a str, entity: &'a Value) -> &'a str {
    entity
        .get("id")
        .and_then(Value::as_str)
        .filter(|id| !id.is_empty())
        .unwrap_or(directory_id)
}

/// Raw entity JSON admission for speaker read surfaces.
pub(crate) fn is_admissible_speaker_entity(entity: &Value) -> bool {
    entity.get("type").and_then(Value::as_str) == Some("Person")
        && !entity.get("blocked").is_some_and(value_truthy)
        && !entity
            .get("name")
            .and_then(Value::as_str)
            .is_some_and(solstone_core_entity::is_placeholder_name)
}

fn string_values(entity: &Value, field: &str) -> Vec<String> {
    entity
        .get(field)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use serde_json::json;

    use super::{VoiceNames, add_label_fields, find_matching_entity, load_sentences};

    fn line_offsets(segment_key: &str, clocks: &[&str]) -> Vec<i64> {
        let segment = tempfile::tempdir().expect("segment directory");
        let mut lines = vec![json!({"raw": "audio.flac"}).to_string()];
        lines.extend(
            clocks
                .iter()
                .map(|clock| json!({"start": clock, "text": "a line"}).to_string()),
        );
        std::fs::write(segment.path().join("audio.jsonl"), lines.join("\n"))
            .expect("transcript is written");
        let (sentences, _) =
            load_sentences(segment.path(), segment_key, "audio").expect("lines load");
        sentences
            .iter()
            .map(|sentence| sentence["offset"].as_i64().expect("offset"))
            .collect()
    }

    #[test]
    fn a_line_after_midnight_is_offset_from_a_segment_that_began_before_it() {
        // The segment starts at 86,292 s; its lines are at 86,290, 86,300, 0 and 100 s.
        assert_eq!(
            line_offsets(
                "235812_302",
                &["23:58:10", "23:58:20", "00:00:00", "00:01:40"]
            ),
            [-2, 8, 108, 208]
        );
        // One that ends exactly at midnight can still hold a line at its end.
        assert_eq!(
            line_offsets("235500_300", &["23:59:59", "00:00:00"]),
            [299, 300]
        );
    }

    #[test]
    fn a_line_in_a_segment_within_one_day_never_moves_a_day() {
        assert_eq!(
            line_offsets("092000_303", &["09:20:05", "09:25:00"]),
            [5, 300]
        );
        assert_eq!(line_offsets("130000_300", &["00:00:10"]), [-46_790]);
    }

    #[test]
    fn matching_excludes_non_person_and_blocked_entities() {
        let entities = vec![
            (
                "tool".to_owned(),
                json!({"id":"tool","name":"Deploy Bot","type":"Tool"}),
            ),
            (
                "blocked".to_owned(),
                json!({"id":"blocked","name":"Blocked Ada","type":"Person","blocked":true}),
            ),
            (
                "person".to_owned(),
                json!({"id":"person","name":"Ada Lovelace","type":"Person"}),
            ),
        ];

        assert!(find_matching_entity("Deploy Bot", &entities).is_none());
        assert!(find_matching_entity("Blocked Ada", &entities).is_none());
        assert_eq!(
            find_matching_entity("Ada Lovelace", &entities)
                .and_then(|entity| entity.get("id"))
                .and_then(serde_json::Value::as_str),
            Some("person")
        );
    }

    #[test]
    fn matching_revalidates_mismatched_entity_ids() {
        let mismatched = vec![(
            "mismatched".to_owned(),
            json!({"id":"other","name":"Ada Lovelace","type":"Person"}),
        )];
        assert!(find_matching_entity("Ada Lovelace", &mismatched).is_none());

        let mismatched_with_tool_target = vec![
            (
                "mismatched".to_owned(),
                json!({"id":"other","name":"Ada Lovelace","type":"Person"}),
            ),
            (
                "other".to_owned(),
                json!({"id":"other","name":"Deploy Bot","type":"Tool"}),
            ),
        ];
        assert!(find_matching_entity("Ada Lovelace", &mismatched_with_tool_target).is_none());

        let matching_id = vec![(
            "person".to_owned(),
            json!({"id":"person","name":"Ada Lovelace","type":"Person"}),
        )];
        assert!(find_matching_entity("Ada Lovelace", &matching_id).is_some());

        let directory_id_fallback = vec![(
            "person".to_owned(),
            json!({"name":"Ada Lovelace","type":"Person"}),
        )];
        assert!(find_matching_entity("Ada Lovelace", &directory_id_fallback).is_some());
    }

    #[test]
    fn active_label_fields_exclude_ineligible_speakers() {
        let tool = json!({"id":"tool","name":"Deploy Bot","type":"Tool"});
        let person = json!({"id":"person","name":"Ada Lovelace","type":"Person"});
        let entities = BTreeMap::from([("tool".to_owned(), &tool), ("person".to_owned(), &person)]);
        let names = VoiceNames {
            people: BTreeMap::from([("person".to_owned(), "Ada Lovelace".to_owned())]),
            ..VoiceNames::default()
        };

        let mut ineligible = serde_json::Map::new();
        add_label_fields(
            &mut ineligible,
            &json!({"speaker":"tool","confidence":"high","method":"user_assigned"}),
            &entities,
            &names,
            None,
        );
        assert_eq!(ineligible["speaker_entity_id"], serde_json::Value::Null);
        assert_eq!(ineligible["speaker_name"], serde_json::Value::Null);

        let mut admitted = serde_json::Map::new();
        add_label_fields(
            &mut admitted,
            &json!({"speaker":"person","confidence":"high","method":"acoustic","attribution_policy":2}),
            &entities,
            &names,
            None,
        );
        assert_eq!(admitted["speaker_entity_id"], "person");
        assert_eq!(admitted["speaker_name"], "Ada Lovelace");
    }
}

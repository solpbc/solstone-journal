// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use crate::window_catalog;
use solstone_core_convey_http::coalesce::ResponseLocale;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use axum::extract::{Path as RoutePath, Query};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::{Extension, Json};
use serde::Deserialize;
use serde_json::{Map, Value, json};
use solstone_core_convey_http::envelope::error_envelope;
use solstone_core_convey_http::owner_read::{OwnerReadRole, spawn_blocking_response};
use solstone_core_journal_io::SegmentLayout;
use solstone_core_transcripts::VoiceNames;

use crate::JournalRoot;
use crate::speakers_review::is_admissible_speaker_entity;
use solstone_core_speaker_resolve::page_names::page_voice_names;
use solstone_core_speaker_resolve::segment_catalog::{
    CatalogBuildError, CatalogedSegment, catalog_day, catalog_days,
};

#[derive(Debug, Deserialize)]
pub struct SegmentsQuery {
    limit: Option<String>,
    offset: Option<String>,
    speaker: Option<String>,
}

pub(crate) struct Segment {
    pub(crate) key: String,
    pub(crate) path: PathBuf,
    pub(crate) payload: Value,
}

type DayCounts = BTreeMap<String, usize>;

const SPEAKERS_SCAN_WORKERS: usize = 4;

pub async fn index(
    locale: Option<axum::Extension<ResponseLocale>>,
    Extension(root): Extension<Arc<JournalRoot>>,
) -> Response {
    let locale = window_catalog::response_locale(locale);
    spawn_blocking_response(
        OwnerReadRole::SpeakersIndex,
        move || match speaker_segment_counts(&root.0, None) {
            Ok(counts) => Json(date_nav_index(&counts)).into_response(),
            Err(error) => catalog_failure(locale, error),
        },
    )
    .await
}

pub async fn grid(
    locale: Option<axum::Extension<ResponseLocale>>,
    Extension(root): Extension<Arc<JournalRoot>>,
) -> Response {
    let locale = window_catalog::response_locale(locale);
    spawn_blocking_response(
        OwnerReadRole::SpeakersGrid,
        move || match speaker_grid_counts(&root.0) {
            Ok((days, activity)) => {
                let watermark = days.keys().next_back().cloned();
                Json(day_grid_payload(
                    &days,
                    watermark.as_deref(),
                    coverage_from_counts(&activity),
                    &activity,
                ))
                .into_response()
            }
            Err(error) => catalog_failure(locale, error),
        },
    )
    .await
}

pub async fn stats(
    locale: Option<axum::Extension<ResponseLocale>>,
    Extension(root): Extension<Arc<JournalRoot>>,
    RoutePath(month): RoutePath<String>,
) -> Response {
    let locale = window_catalog::response_locale(locale);
    if !is_month(&month) {
        return refusal(
            "invalid_month",
            &window_catalog::text(
                locale,
                "journal.window.speakers.error.that.month.couldn.t.be.used",
            ),
            &window_catalog::text(
                locale,
                "journal.window.speakers.error.invalid.month.format.expected.yyyymm",
            ),
        );
    }
    spawn_blocking_response(
        OwnerReadRole::SpeakersMonthStats,
        move || match speaker_segment_counts(&root.0, Some(&month)) {
            Ok(counts) => Json(counts).into_response(),
            Err(error) => catalog_failure(locale, error),
        },
    )
    .await
}

pub async fn segments(
    locale: Option<axum::Extension<ResponseLocale>>,
    Extension(root): Extension<Arc<JournalRoot>>,
    RoutePath(day): RoutePath<String>,
    Query(query): Query<SegmentsQuery>,
) -> Response {
    let locale = window_catalog::response_locale(locale);
    if !is_day(&day) {
        return refusal(
            "invalid_day",
            &window_catalog::text(
                locale,
                "journal.window.speakers.error.that.day.couldn.t.be.used",
            ),
            &window_catalog::text(locale, "journal.window.speakers.error.invalid.day.format"),
        );
    }
    let limit = match parse_nonnegative(query.limit.as_deref(), 20) {
        Some(value) => value,
        None => {
            return refusal(
                "invalid_request_value",
                &window_catalog::text(
                    locale,
                    "journal.window.speakers.error.one.of.those.values.couldn.t.be.used",
                ),
                &window_catalog::text(
                    locale,
                    "journal.window.speakers.error.invalid.limit.offset.parameter",
                ),
            );
        }
    };
    let offset = match parse_nonnegative(query.offset.as_deref(), 0) {
        Some(value) => value,
        None => {
            return refusal(
                "invalid_request_value",
                &window_catalog::text(
                    locale,
                    "journal.window.speakers.error.one.of.those.values.couldn.t.be.used",
                ),
                &window_catalog::text(
                    locale,
                    "journal.window.speakers.error.invalid.limit.offset.parameter",
                ),
            );
        }
    };
    let speaker = match query.speaker {
        Some(value) => {
            let value = value.trim().to_owned();
            if value.is_empty() {
                return refusal(
                    "invalid_request_value",
                    &window_catalog::text(
                        locale,
                        "journal.window.speakers.error.one.of.those.values.couldn.t.be.used",
                    ),
                    &window_catalog::text(
                        locale,
                        "journal.window.speakers.error.invalid.speaker.parameter",
                    ),
                );
            }
            Some(value)
        }
        None => None,
    };

    spawn_blocking_response(OwnerReadRole::SpeakersSegments, move || {
        let live = live_entities(&root.0);
        let names = page_voice_names(&root.0, &live);
        let entities = live
            .into_iter()
            .map(|(_, entity)| (entity.id, entity.value))
            .collect::<Vec<_>>();
        let admitted_speaker_ids = admitted_speaker_ids(&entities);
        // The filter label names the speaker, never the raw entity id.
        let speaker_filter_name = speaker.as_deref().and_then(|speaker| {
            entities
                .iter()
                .find(|(entity_id, entity)| {
                    entity_id == speaker && is_admissible_speaker_entity(entity)
                })
                .and_then(|(_, entity)| entity.get("name").and_then(Value::as_str))
                .filter(|name| !name.trim().is_empty())
                .map(str::to_owned)
        });
        let mut rows = match scan_segment_embeddings(&root.0, &day) {
            Ok(rows) => rows,
            Err(error) => return catalog_failure(locale, error),
        };
        rows.sort_by(|left, right| left.key.cmp(&right.key));
        if let Some(speaker) = speaker.as_deref() {
            rows.retain(|segment| segment_has_speaker(&segment.path, speaker, &names));
        }
        let total = rows.len();
        let principal_id = journal_principal_id(&root.0);
        let page = rows
            .into_iter()
            .skip(offset)
            .take(limit)
            .map(|mut segment| {
                add_attribution_counts(
                    &mut segment.payload,
                    effective_speaker_labels(&segment.path, None).as_ref(),
                    principal_id.as_deref(),
                    &admitted_speaker_ids,
                    &names,
                );
                segment.payload
            })
            .collect::<Vec<_>>();
        let mut body = json!({"segments": page, "total": total});
        if speaker.is_some() {
            body["speaker_filter_name"] = json!(speaker_filter_name);
        }
        Json(body).into_response()
    })
    .await
}

fn refusal(reason_code: &str, message: &str, detail: &str) -> Response {
    error_envelope(reason_code, message, detail, StatusCode::BAD_REQUEST).into_response()
}

fn catalog_failure(locale: &str, error: CatalogBuildError) -> Response {
    error_envelope(
        "speaker_command_failed",
        window_catalog::text(
            locale,
            "journal.window.speakers.error.that.speaker.command.didn.t.finish",
        ),
        error.to_string(),
        StatusCode::INTERNAL_SERVER_ERROR,
    )
    .into_response()
}

pub(crate) fn is_day(value: &str) -> bool {
    value.len() == 8 && value.bytes().all(|byte| byte.is_ascii_digit())
}

fn is_month(value: &str) -> bool {
    value.len() == 6 && value.bytes().all(|byte| byte.is_ascii_digit())
}

fn parse_nonnegative(value: Option<&str>, default: usize) -> Option<usize> {
    let Some(value) = value else {
        return Some(default);
    };
    let parsed = value.trim().parse::<i128>().ok()?;
    if parsed <= 0 {
        return Some(0);
    }
    Some(usize::try_from(parsed).unwrap_or(usize::MAX))
}

pub(crate) fn speaker_segment_counts(
    root: &Path,
    month: Option<&str>,
) -> Result<BTreeMap<String, usize>, CatalogBuildError> {
    let days: Vec<String> = day_dirs(root)?
        .into_iter()
        .filter(|day| month.is_none_or(|month| day.starts_with(month)))
        .collect();
    let count_day = |day: &str| -> Result<usize, CatalogBuildError> {
        Ok(iter_segments(root, day)?
            .into_iter()
            .filter(|segment| {
                parse_segment(&segment.time_key).is_some()
                    && has_audio_embedding_source(&segment.path)
            })
            .count())
    };
    let day_counts = map_days_bounded(&days, count_day)?;
    let mut counts = BTreeMap::new();
    for (day, count) in days.into_iter().zip(day_counts) {
        if count > 0 {
            counts.insert(day, count);
        }
    }
    Ok(counts)
}

pub(crate) fn speaker_grid_counts(
    root: &Path,
) -> Result<(DayCounts, DayCounts), CatalogBuildError> {
    let admitted_speaker_ids = admitted_speaker_ids(&load_all_journal_entities(root));
    let days = day_dirs(root)?;
    let scan_day = |day: &str| -> Result<(usize, usize), CatalogBuildError> {
        let mut activity_count = 0;
        let mut needs_review_count = 0;
        for segment in iter_segments(root, day)? {
            if !has_audio_embedding_source(&segment.path) {
                continue;
            }
            activity_count += 1;
            if segment_has_speaker_review(
                effective_speaker_labels(&segment.path, None).as_ref(),
                &admitted_speaker_ids,
            ) {
                needs_review_count += 1;
            }
        }
        Ok((activity_count, needs_review_count))
    };
    let results = map_days_bounded(&days, scan_day)?;
    let mut review_days = BTreeMap::new();
    let mut activity = BTreeMap::new();
    for (day, (activity_count, needs_review_count)) in days.into_iter().zip(results) {
        if activity_count > 0 {
            activity.insert(day.clone(), activity_count);
        }
        if needs_review_count > 0 {
            review_days.insert(day, needs_review_count);
        }
    }
    Ok((review_days, activity))
}

fn map_days_bounded<T, F>(days: &[String], work: F) -> Result<Vec<T>, CatalogBuildError>
where
    T: Send,
    F: Fn(&str) -> Result<T, CatalogBuildError> + Sync,
{
    if days.len() <= SPEAKERS_SCAN_WORKERS {
        let mut out = Vec::with_capacity(days.len());
        for day in days {
            out.push(work(day)?);
        }
        return Ok(out);
    }
    type DayResult<T> = Result<T, CatalogBuildError>;
    let worker_count = SPEAKERS_SCAN_WORKERS.min(days.len());
    let next_idx = std::sync::atomic::AtomicUsize::new(0);
    let worker_outputs: Vec<Vec<(usize, DayResult<T>)>> = std::thread::scope(|scope| {
        let mut handles = Vec::with_capacity(worker_count);
        for _ in 0..worker_count {
            handles.push(scope.spawn(|| {
                let mut local = Vec::new();
                loop {
                    let idx = next_idx.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if idx >= days.len() {
                        break;
                    }
                    local.push((idx, work(&days[idx])));
                }
                local
            }));
        }
        let mut results = Vec::with_capacity(worker_count);
        for handle in handles {
            match handle.join() {
                Ok(local) => results.push(local),
                Err(payload) => std::panic::resume_unwind(payload),
            }
        }
        results
    });
    let mut ordered: Vec<Option<DayResult<T>>> = (0..days.len()).map(|_| None).collect();
    for local in worker_outputs {
        for (idx, result) in local {
            ordered[idx] = Some(result);
        }
    }
    let mut out = Vec::with_capacity(days.len());
    for slot in ordered {
        out.push(slot.expect("every day index scanned")?);
    }
    Ok(out)
}

pub(crate) fn scan_segment_embeddings(
    root: &Path,
    day: &str,
) -> Result<Vec<Segment>, CatalogBuildError> {
    let mut rows = Vec::new();
    for segment in iter_segments(root, day)? {
        let Some((start, end, duration)) = parse_segment(&segment.time_key) else {
            continue;
        };
        let sources = audio_embedding_sources(&segment.path);
        if sources.is_empty() {
            continue;
        }
        let speakers = load_segment_speakers(&segment.path);
        rows.push(Segment {
            key: segment.key.clone(),
            path: segment.path,
            payload: json!({
                "key": segment.key,
                "stream": segment.stream,
                "stream_layout": stream_layout_json(segment.layout),
                "start": start,
                "end": end,
                "duration": duration,
                "sources": sources,
                "speakers": speakers,
                "speaker_count": speakers.len(),
            }),
        });
    }
    Ok(rows)
}

fn stream_layout_json(layout: SegmentLayout) -> &'static str {
    match layout {
        SegmentLayout::Direct => "direct",
        SegmentLayout::Named => "named",
    }
}

pub(crate) struct SegmentDirectory {
    pub(crate) stream: String,
    pub(crate) key: String,
    pub(crate) path: PathBuf,
    pub(crate) layout: SegmentLayout,
    pub(crate) time_key: String,
}

impl From<CatalogedSegment> for SegmentDirectory {
    fn from(segment: CatalogedSegment) -> Self {
        Self {
            stream: segment.stream,
            key: segment.name,
            path: segment.path,
            layout: segment.layout,
            time_key: segment.key,
        }
    }
}

pub(crate) fn day_dirs(root: &Path) -> Result<Vec<String>, CatalogBuildError> {
    catalog_days(root)
}

pub(crate) fn iter_segments(
    root: &Path,
    day: &str,
) -> Result<Vec<SegmentDirectory>, CatalogBuildError> {
    let mut segments: Vec<_> = catalog_day(root, day)?
        .into_iter()
        .map(SegmentDirectory::from)
        .collect();
    segments.sort_by(|left, right| left.key.cmp(&right.key));
    Ok(segments)
}

pub(crate) fn parse_segment(key: &str) -> Option<(String, String, u64)> {
    let (time, length) = key.split_once('_')?;
    if time.len() != 6
        || !time.bytes().all(|byte| byte.is_ascii_digit())
        || length.is_empty()
        || !length.bytes().all(|byte| byte.is_ascii_digit())
    {
        return None;
    }
    let hour = time[0..2].parse::<u64>().ok()?;
    let minute = time[2..4].parse::<u64>().ok()?;
    let second = time[4..6].parse::<u64>().ok()?;
    if hour > 23 || minute > 59 || second > 59 {
        return None;
    }
    let length = length.parse::<u64>().ok()?;
    let start = hour * 3_600 + minute * 60 + second;
    // One that runs past midnight ends on the next day's clock, at full length.
    let end = start.checked_add(length)? % 86_400;
    Some((
        format!("{hour:02}:{minute:02}"),
        format!("{:02}:{:02}", end / 3_600, (end % 3_600) / 60),
        length,
    ))
}

pub(crate) fn has_audio_embedding_source(path: &Path) -> bool {
    let Ok(entries) = fs::read_dir(path) else {
        return false;
    };
    for entry in entries.flatten() {
        let file_name = entry.file_name();
        let Some(name) = file_name.to_str() else {
            continue;
        };
        let Some(stem) = name.strip_suffix(".npz") else {
            continue;
        };
        if (stem == "audio"
            || stem.ends_with("_audio")
            || solstone_core_format::audio_archive::is_audio_archive_part_stem(stem))
            && entry.path().is_file()
        {
            return true;
        }
    }
    false
}

pub(crate) fn audio_embedding_sources(path: &Path) -> Vec<String> {
    let mut sources = fs::read_dir(path)
        .ok()
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let path = entry.path();
            if !path.extension().is_some_and(|extension| extension == "npz") {
                return None;
            }
            let stem = path.file_stem()?.to_str()?;
            if stem != "audio"
                && !stem.ends_with("_audio")
                && !solstone_core_format::audio_archive::is_audio_archive_part_stem(stem)
            {
                return None;
            }
            path.is_file().then(|| stem.to_owned())
        })
        .collect::<Vec<_>>();
    sources.sort();
    sources
}

pub(crate) fn load_segment_speakers(path: &Path) -> Vec<String> {
    read_json(&path.join("talents/speakers.json"))
        .and_then(|value| value.as_array().cloned())
        .unwrap_or_default()
        .into_iter()
        .filter_map(|value| value.as_str().map(str::to_owned))
        .filter(|name| !name.trim().is_empty())
        .collect()
}

pub(crate) fn load_speaker_labels(path: &Path) -> Option<Value> {
    read_json(&path.join("talents/speaker_labels.json"))
}

/// The owner's answer the pages show for one line, if there is one. An error
/// when the segment's answers can't be read.
pub(crate) fn shown_answer(
    path: &Path,
    source: &str,
    sentence_id: i64,
) -> Result<Option<solstone_core_transcripts::OwnerAnswer>, String> {
    let mut who = solstone_core_transcripts::load_who_spoke(path, Some(source), None);
    match who.owner_unreadable {
        Some(unreadable) => Err(unreadable.detail),
        None => Ok(who.owner_set.remove(&sentence_id)),
    }
}

/// Resolve the same source and owner answers the transcript page shows. Keep
/// unresolvable machine rows anonymous, so counts include the source's lines.
pub(crate) fn effective_speaker_labels(path: &Path, requested: Option<&str>) -> Option<Value> {
    if !solstone_core_transcripts::segment_may_have_who_spoke(path) {
        return None;
    }
    let (source, _) = solstone_core_transcripts::speaker_label_source(path);
    let who = solstone_core_transcripts::load_who_spoke(path, source.as_deref(), None);
    if !who.present() {
        return None;
    }
    if who.labels == solstone_core_transcripts::JournalLabels::Damaged && who.rows.is_empty() {
        // A present empty document and a wholly unreadable file have distinct
        // review states. Neither carries an admissible identity.
        return load_speaker_labels(path).map(|_| json!({}));
    }
    if source.is_some()
        && requested.is_none_or(|requested| Some(requested) == source.as_deref())
        && who.owner_unreadable.is_none()
    {
        let rows: Vec<Value> = who.rows.into_iter().map(Value::Object).collect();
        return Some(json!({ "labels": rows }));
    }
    let mut payload = load_speaker_labels(path).unwrap_or_else(|| json!({}));
    let rows = payload
        .get("labels")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|row| json!({"sentence_id":row.get("sentence_id")}))
        .collect();
    payload["labels"] = Value::Array(rows);
    Some(payload)
}

fn read_json(path: &Path) -> Option<Value> {
    serde_json::from_slice(&fs::read(path).ok()?).ok()
}

fn segment_has_speaker_review(
    labels_data: Option<&Value>,
    admitted_speaker_ids: &BTreeSet<String>,
) -> bool {
    let Some(labels_data) = labels_data.filter(|value| value_truthy(value)) else {
        return false;
    };
    labels_data
        .get("labels")
        .and_then(Value::as_array)
        .is_some_and(|labels| {
            labels.iter().any(|label| {
                speaker_sentence_needs_review(Some(label), Some(labels_data), admitted_speaker_ids)
            })
        })
}

/// Return the shared speaker-review flag for an optional sentence label.
pub(crate) fn speaker_sentence_needs_review(
    label: Option<&Value>,
    labels_data: Option<&Value>,
    admitted_speaker_ids: &BTreeSet<String>,
) -> bool {
    match label.filter(|label| value_truthy(label)) {
        Some(label)
            if label.get("method").and_then(Value::as_str) == Some("user_labeled")
                && label.get("speaker") == Some(&Value::Null) =>
        {
            false
        }
        Some(label) => {
            label.get("confidence").and_then(Value::as_str) == Some("medium")
                || !label_has_admitted_speaker(label, admitted_speaker_ids)
        }
        None => labels_data.is_some_and(value_truthy),
    }
}

pub(crate) fn value_truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(value) => *value,
        Value::Number(value) => value.as_f64().is_none_or(|value| value != 0.0),
        Value::String(value) => !value.is_empty(),
        Value::Array(value) => !value.is_empty(),
        Value::Object(value) => !value.is_empty(),
    }
}

fn segment_has_speaker(path: &Path, speaker: &str, names: &VoiceNames) -> bool {
    effective_speaker_labels(path, None).is_some_and(|labels| {
        labels
            .get("labels")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_object)
            .any(|row| names.named_id(row) == Some(speaker))
    })
}

pub(crate) fn admitted_speaker_ids(entities: &[(String, Value)]) -> BTreeSet<String> {
    entities
        .iter()
        .filter(|(_, entity)| is_admissible_speaker_entity(entity))
        .map(|(entity_id, _)| entity_id.clone())
        .collect()
}

pub(crate) fn label_has_admitted_speaker(
    label: &Value,
    admitted_speaker_ids: &BTreeSet<String>,
) -> bool {
    solstone_core_speaker_id::attribution::matched_speaker(label)
        .or_else(|| solstone_core_speaker_id::attribution::candidate_speaker(label))
        .is_some_and(|entity_id| !entity_id.is_empty() && admitted_speaker_ids.contains(entity_id))
}

/// The journal principal's id, as the entity store resolves it: the one
/// unblocked `Person` marked as the principal. Unreadable reads as none.
pub(crate) fn journal_principal_id(root: &Path) -> Option<String> {
    solstone_core_entity::read_journal_principal(root)
        .ok()
        .flatten()
        .and_then(|principal| {
            principal
                .get("id")
                .and_then(Value::as_str)
                .map(str::to_owned)
        })
}

/// The journal's entities as the entity store has them: one per effective id,
/// with the folder that holds it, sorted by id. One that can't be listed
/// reads as none.
pub(crate) fn live_entities(root: &Path) -> Vec<(String, solstone_core_entity::JournalEntity)> {
    solstone_core_entity::live_journal_entities(root).unwrap_or_else(|error| {
        log::warn!("journal entities could not be read: {error}");
        Vec::new()
    })
}

/// The journal's entities keyed by effective id, sorted by id.
pub(crate) fn load_all_journal_entities(root: &Path) -> Vec<(String, Value)> {
    live_entities(root)
        .into_iter()
        .map(|(_, entity)| (entity.id, entity.value))
        .collect()
}

fn add_attribution_counts(
    payload: &mut Value,
    labels_data: Option<&Value>,
    principal_id: Option<&str>,
    admitted_speaker_ids: &BTreeSet<String>,
    names: &VoiceNames,
) {
    let Some(labels_data) = labels_data.filter(|value| value_truthy(value)) else {
        add_zero_attribution_counts(payload);
        return;
    };
    let labels = labels_data
        .get("labels")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let attribution_total = labels.len();
    let attribution_needs_review = labels
        .iter()
        .filter(|label| {
            speaker_sentence_needs_review(Some(label), Some(labels_data), admitted_speaker_ids)
        })
        .count();
    let attribution_null = labels
        .iter()
        .filter(|label| !label_has_admitted_speaker(label, admitted_speaker_ids))
        .count();
    let owner_count = labels
        .iter()
        .filter(|label| {
            principal_id.is_some()
                && solstone_core_speaker_id::attribution::matched_speaker(label) == principal_id
        })
        .count();
    let object = payload
        .as_object_mut()
        .expect("segment payload is an object");
    object.insert("attribution_total".to_owned(), json!(attribution_total));
    object.insert(
        "attribution_needs_review".to_owned(),
        json!(attribution_needs_review),
    );
    let maybe = labels
        .iter()
        .filter(|label| {
            solstone_core_speaker_id::attribution::candidate_speaker(label)
                .is_some_and(|id| admitted_speaker_ids.contains(id))
        })
        .count();
    object.insert("attribution_maybe".to_owned(), json!(maybe));
    // The page shows this as how many lines are named, so it counts the lines
    // the page names, not what the other counts leave.
    let named = labels
        .iter()
        .filter_map(Value::as_object)
        .filter(|row| names.named_id(row).is_some())
        .count();
    object.insert("attribution_matched".to_owned(), json!(named));
    object.insert("attribution_null".to_owned(), json!(attribution_null));
    object.insert(
        "attribution_non_owner_total".to_owned(),
        json!(attribution_total - owner_count),
    );
}

fn add_zero_attribution_counts(payload: &mut Value) {
    let object = payload
        .as_object_mut()
        .expect("segment payload is an object");
    for key in [
        "attribution_total",
        "attribution_needs_review",
        "attribution_null",
        "attribution_matched",
        "attribution_maybe",
        "attribution_non_owner_total",
    ] {
        object.insert(key.to_owned(), json!(0));
    }
}

fn date_nav_index(counts: &BTreeMap<String, usize>) -> Value {
    let mut months = BTreeMap::<String, usize>::new();
    let mut days = Vec::new();
    for (day, total) in counts {
        if *total == 0 {
            continue;
        }
        days.push(day.clone());
        *months.entry(day[..6].to_owned()).or_default() += total;
    }
    let coverage = days
        .first()
        .zip(days.last())
        .map(|(start, end)| json!({"start": start, "end": end}));
    json!({"coverage": coverage, "months": months})
}

fn coverage_from_counts(counts: &BTreeMap<String, usize>) -> Option<Value> {
    let mut days = counts
        .iter()
        .filter(|(_, count)| **count > 0)
        .map(|(day, _)| day);
    let start = days.next()?;
    let end = days.next_back().unwrap_or(start);
    Some(json!({"start": start, "end": end}))
}

fn day_grid_payload(
    counts: &BTreeMap<String, usize>,
    watermark: Option<&str>,
    coverage: Option<Value>,
    activity: &BTreeMap<String, usize>,
) -> Value {
    let mut days = Map::new();
    let mut pending = Map::new();
    for (day, count) in counts {
        let target = if watermark.is_some_and(|watermark| day.as_str() <= watermark) {
            &mut days
        } else {
            &mut pending
        };
        target.insert(day.clone(), json!(count));
    }
    let activity = activity
        .iter()
        .map(|(day, count)| (day.clone(), json!(count)))
        .collect::<Map<_, _>>();
    json!({"coverage": coverage, "days": days, "pending": pending, "activity": activity})
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use serde_json::json;

    use super::{VoiceNames, add_attribution_counts, parse_segment, speaker_sentence_needs_review};

    #[test]
    fn a_segment_past_midnight_keeps_its_length_and_ends_the_next_day() {
        let times = |key: &str| parse_segment(key).expect("segment key parses");
        assert_eq!(
            times("235812_302"),
            ("23:58".to_owned(), "00:03".to_owned(), 302)
        );
        assert_eq!(
            times("092000_303"),
            ("09:20".to_owned(), "09:25".to_owned(), 303)
        );
    }

    #[test]
    fn invalid_speakers_are_unassigned_for_review_and_attribution_counts() {
        let admitted = BTreeSet::from(["person".to_owned()]);
        let labels = json!({"labels":[
            {"speaker":"person","confidence":"high","method":"acoustic","attribution_policy":2},
            {"speaker":"tool","confidence":"high","method":"acoustic","attribution_policy":2}
        ]});
        assert!(!speaker_sentence_needs_review(
            Some(&labels["labels"][0]),
            Some(&labels),
            &admitted,
        ));
        assert!(speaker_sentence_needs_review(
            Some(&labels["labels"][1]),
            Some(&labels),
            &admitted,
        ));

        let mut payload = json!({});
        let names = VoiceNames {
            people: [("person".to_owned(), "Person".to_owned())].into(),
            ..VoiceNames::default()
        };
        add_attribution_counts(&mut payload, Some(&labels), None, &admitted, &names);
        assert_eq!(payload["attribution_matched"], 1);
        assert_eq!(payload["attribution_total"], 2);
        assert_eq!(payload["attribution_needs_review"], 1);
        assert_eq!(payload["attribution_null"], 1);
    }
}

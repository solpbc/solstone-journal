// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use crate::{
    model::{Shown, copy_text, entity_changed},
    photos,
    router::{RouterState, admitted},
};
use axum::{
    Json,
    extract::{Extension, Path as RoutePath, Query, Request, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use serde::Deserialize;
use serde_json::{Value, json};
use solstone_core_convey_http::coalesce::ResponseLocale;
use solstone_core_convey_http::window_catalog::{response_locale, text};
use solstone_core_convey_http::{envelope::error_envelope, identity::AccessBasis};
use solstone_core_entity::{
    ChosenEntity, VoiceprintRemoval, remove_voiceprints_by_key, try_load_entity_voiceprints_file,
};
use std::{collections::BTreeMap, path::Path, sync::Arc};

const PAGE_SIZE: usize = 50;

fn failure(locale: &str, detail: impl std::fmt::Display) -> Response {
    log::warn!("voice samples request failed: {detail}");
    error_envelope(
        "entity_operation_failed",
        copy_text(locale, "ENT_VOICE_ERROR"),
        detail.to_string(),
        StatusCode::INTERNAL_SERVER_ERROR,
    )
    .into_response()
}

fn refused(locale: &str, error: photos::Error) -> Response {
    match error {
        photos::Error::EntityChanged => entity_changed(),
        photos::Error::Read(detail) => failure(locale, detail),
        error => failure(locale, format!("{error:?}")),
    }
}

/// One line a person's voice was taken from: the row that says where it is, and
/// any other row the archive keeps of the same line.
struct Line {
    raw: String,
    value: Value,
    copy: Option<String>,
}

/// Where a row says its line is: day, time, source and sentence.
type Place = (String, String, String, i64);
/// A row as the archive keeps it, and as a reader needs it.
type Row = (String, Value);

fn place(value: &Value) -> Place {
    let text = |field: &str| value[field].as_str().unwrap_or_default().to_owned();
    (
        text("day"),
        text("segment_key"),
        text("source"),
        value["sentence_id"].as_i64().unwrap_or(-1),
    )
}

/// A row says where its recording is filed. One from before rows did is read as
/// the archive's own keys read it, or its recording isn't found.
fn with_its_folder(mut value: Value) -> Value {
    if !value.is_object() {
        return value;
    }
    if value["stream"].as_str().is_none_or(str::is_empty) {
        value["stream"] = json!(solstone_core_journal_io::DEFAULT_STREAM);
    }
    let stream = value["stream"].as_str().unwrap_or_default();
    if value["stream_layout"].as_str().is_none()
        && let Some(layout) = solstone_core_entity::saved_stream_layout(None, stream)
    {
        value["stream_layout"] = json!(layout.as_str());
    }
    value
}

/// Whether a row names no device. An older row can: the recording it came from
/// was filed under its device later, and taken in again from there.
fn names_no_device(value: &Value) -> bool {
    value["stream"].as_str() == Some(solstone_core_journal_io::DEFAULT_STREAM)
}

/// The archive's rows as the lines they are of, the newest first. A row that
/// names no device goes with the one row of a named device at the same place,
/// when the words read the same in both.
fn lines(root: &Path, metadata: &[String]) -> Result<Vec<Line>, String> {
    let mut places: BTreeMap<Place, Vec<Row>> = BTreeMap::new();
    for raw in metadata {
        let value: Value = serde_json::from_str(raw).map_err(|error| error.to_string())?;
        let value = with_its_folder(value);
        places
            .entry(place(&value))
            .or_default()
            .push((raw.clone(), value));
    }
    let doubled = |rows: &[Row]| matches!(rows, [(_, one), (_, other)] if names_no_device(one) != names_no_device(other));
    // Read together, so a recording that holds many of them is read once.
    let asked: Vec<Value> = places
        .values()
        .rev()
        .filter(|rows| doubled(rows))
        .flatten()
        .map(|(_, value)| value.clone())
        .collect();
    let mut words =
        solstone_core_speaker_resolve::owner_candidate_hydrate::hydrate_voice_samples_playback(
            root, &asked,
        )
        .into_iter()
        .map(|read| read.text);
    let mut lines = Vec::with_capacity(metadata.len());
    for mut rows in places.into_values().rev() {
        let mut copy = None;
        if doubled(&rows) {
            let (one, other) = (words.next().flatten(), words.next().flatten());
            if one.is_some() && one == other {
                let unnamed = usize::from(names_no_device(&rows[1].1));
                copy = Some(rows.remove(unnamed).0);
            }
        }
        lines.extend(rows.into_iter().map(|(raw, value)| Line {
            raw,
            value,
            copy: copy.take(),
        }));
    }
    Ok(lines)
}

/// Count the lines shown in the voice tab from an already selected archive.
/// If the metadata cannot be read, keep the archive count.
pub fn voice_sample_count(root: &Path, metadata: &[String]) -> usize {
    lines(root, metadata).map_or(metadata.len(), |lines| lines.len())
}

/// How many lines of a person's voice the journal has, as `list_with_options`
/// counts them. An archive that can't be read counts none.
pub(crate) fn count(root: &Path, entity_id: &str) -> usize {
    try_load_entity_voiceprints_file(root, entity_id)
        .ok()
        .flatten()
        .map_or(0, |archive| voice_sample_count(root, &archive.metadata))
}

#[cfg(all(test, feature = "full-tests"))]
pub(crate) fn list(root: &Path, id: &str, cursor: usize) -> Result<Value, photos::Error> {
    list_with_options(root, id.into(), cursor, PAGE_SIZE, false)
}

pub(crate) fn list_with_options(
    root: &Path,
    entity: ChosenEntity<'_>,
    cursor: usize,
    limit: usize,
    hydrate: bool,
) -> Result<Value, photos::Error> {
    let id = photos::entity_id(root, entity)?;
    let archive = try_load_entity_voiceprints_file(root, &id).map_err(|e| e.to_string())?;
    let metadata = archive.map(|a| a.metadata).unwrap_or_default();
    let lines = lines(root, &metadata)?;
    let total = lines.len();
    let take = limit.clamp(1, PAGE_SIZE);
    let shown: Vec<Line> = lines.into_iter().skip(cursor).take(take).collect();
    let hydrated = if hydrate {
        let values: Vec<Value> = shown.iter().map(|line| line.value.clone()).collect();
        Some(
            solstone_core_speaker_resolve::owner_candidate_hydrate::hydrate_voice_samples_playback(
                root, &values,
            ),
        )
    } else {
        None
    };
    let mut items = Vec::with_capacity(shown.len());
    for (idx, Line { raw, value, .. }) in shown.into_iter().enumerate() {
        let mut item = json!({
            "key": URL_SAFE_NO_PAD.encode(raw),
            "day": value["day"],
            "stream": value["stream"],
            "stream_layout": value["stream_layout"],
            "segment_key": value["segment_key"],
            "source": value["source"],
            "sentence_id": value["sentence_id"],
        });
        if let Some(ref playback_list) = hydrated
            && let Some(pb) = playback_list.get(idx)
            && let Some(obj) = item.as_object_mut()
        {
            obj.insert("removed".to_owned(), json!(pb.removed));
            obj.insert("audio_url".to_owned(), json!(pb.audio_url));
            obj.insert("audio_mime".to_owned(), json!(pb.audio_mime));
            obj.insert("text".to_owned(), json!(pb.text));
            obj.insert("offset_s".to_owned(), json!(pb.offset_s));
            obj.insert("end_s".to_owned(), json!(pb.end_s));
            obj.insert("duration_s".to_owned(), json!(pb.duration_s));
        }
        items.push(item);
    }
    let next = cursor.saturating_add(items.len());
    Ok(json!({"items": items, "total": total, "cursor": if next < total {Some(next)} else {None}}))
}

pub(crate) fn remove(
    root: &Path,
    entity: ChosenEntity<'_>,
    key: &str,
) -> Result<Value, photos::Error> {
    let _trust = solstone_core_entity::hold_entity_trust_lock(root).map_err(|e| e.to_string())?;
    let id = photos::entity_id(root, entity)?;
    let raw = URL_SAFE_NO_PAD.decode(key).map_err(|e| e.to_string())?;
    let metadata: Value = serde_json::from_slice(&raw).map_err(|e| e.to_string())?;
    let archive = try_load_entity_voiceprints_file(root, &id).map_err(|e| e.to_string())?;
    let Some(archive) = archive else {
        return Ok(json!({"removed": 0}));
    };
    let encoder = archive
        .envelope
        .encoder
        .unwrap_or(solstone_core_entity::EncoderIdentity {
            id: "unresolved".into(),
            sha256: "0".repeat(64),
            width: 256,
        });
    // Another row of the same line goes with it: the voice would still be
    // learned from the one that stayed.
    let here = place(&metadata);
    let beside: Vec<String> = archive
        .metadata
        .into_iter()
        .filter(|row| serde_json::from_str(row).is_ok_and(|value: Value| place(&value) == here))
        .collect();
    let copy = lines(root, &beside)?
        .into_iter()
        .find(|line| line.raw.as_bytes() == raw)
        .and_then(|line| line.copy)
        .map(|copy| serde_json::from_str(&copy).map_err(|error| error.to_string()))
        .transpose()?;
    let removals: Vec<_> = std::iter::once(metadata)
        .chain(copy)
        .map(|metadata: Value| VoiceprintRemoval {
            key: metadata.clone(),
            expected_metadata: Some(metadata),
        })
        .collect();
    let report =
        remove_voiceprints_by_key(root, &id, &removals, &encoder).map_err(|e| e.to_string())?;
    Ok(json!({"removed": report.removed_count}))
}

#[derive(Deserialize)]
pub(crate) struct Page {
    #[serde(default)]
    cursor: usize,
    #[serde(default)]
    limit: Option<usize>,
    #[serde(default, deserialize_with = "deserialize_bool_flag")]
    hydrate: bool,
}

fn deserialize_bool_flag<'de, D>(deserializer: D) -> Result<bool, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let raw: Option<String> = Option::deserialize(deserializer)?;
    Ok(matches!(
        raw.as_deref().map(str::trim),
        Some("1" | "true" | "yes")
    ))
}

pub(crate) async fn panel(
    Extension(b): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
    RoutePath(id): RoutePath<String>,
    Query(page): Query<Page>,
    Query(shown): Query<Shown>,
    locale: Option<Extension<ResponseLocale>>,
) -> Response {
    if let Some(r) = admitted(&b) {
        return r;
    }
    let locale = response_locale(locale);
    let limit = page.limit.unwrap_or(PAGE_SIZE);
    match solstone_core_serving::seam::run_blocking(move || {
        list_with_options(&root, shown.chosen(&id), page.cursor, limit, page.hydrate)
    })
    .await
    {
        Ok(Ok(v)) => Json(v).into_response(),
        Ok(Err(e)) => refused(locale, e),
        Err(e) => failure(locale, e),
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Remove {
    key: String,
}

pub(crate) async fn remove_route(
    Extension(b): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
    RoutePath(id): RoutePath<String>,
    Query(shown): Query<Shown>,
    locale: Option<Extension<ResponseLocale>>,
    request: Request,
) -> Response {
    if let Some(r) = admitted(&b) {
        return r;
    }
    let locale = response_locale(locale);
    let body = match axum::body::to_bytes(request.into_body(), 16 * 1024)
        .await
        .ok()
        .and_then(|b| serde_json::from_slice::<Remove>(&b).ok())
    {
        Some(body) => body,
        None => {
            return error_envelope(
                "invalid_request",
                copy_text(locale, "ENT_VOICE_ERROR"),
                text(locale, "journal.window.entities.voice.invalid.key"),
                StatusCode::BAD_REQUEST,
            )
            .into_response();
        }
    };
    match solstone_core_serving::seam::run_blocking(move || {
        remove(&root, shown.chosen(&id), &body.key)
    })
    .await
    {
        Ok(Ok(v)) => Json(v).into_response(),
        Ok(Err(e)) => refused(locale, e),
        Err(e) => failure(locale, e),
    }
}

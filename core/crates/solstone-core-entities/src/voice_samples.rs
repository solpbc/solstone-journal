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
use std::{path::Path, sync::Arc};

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
    let total = metadata.len();
    let take = limit.clamp(1, PAGE_SIZE);
    let mut raw_entries: Vec<(&String, Value)> = Vec::new();
    for raw in metadata.iter().skip(cursor).take(take) {
        let value: Value = serde_json::from_str(raw).map_err(|e| e.to_string())?;
        raw_entries.push((raw, value));
    }
    let hydrated = if hydrate {
        let values: Vec<Value> = raw_entries.iter().map(|(_, v)| v.clone()).collect();
        Some(
            solstone_core_speaker_resolve::owner_candidate_hydrate::hydrate_voice_samples_playback(
                root, &values,
            ),
        )
    } else {
        None
    };
    let mut items = Vec::with_capacity(raw_entries.len());
    for (idx, (raw, value)) in raw_entries.into_iter().enumerate() {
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
    let report = remove_voiceprints_by_key(
        root,
        &id,
        &[VoiceprintRemoval {
            key: metadata.clone(),
            expected_metadata: Some(metadata),
        }],
        &encoder,
    )
    .map_err(|e| e.to_string())?;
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

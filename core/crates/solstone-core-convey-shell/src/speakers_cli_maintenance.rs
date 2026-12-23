// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! CLI maintenance routes composed from native speaker primitives.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::sync::Arc;

use axum::Json;
use axum::body::to_bytes;
use axum::extract::{Extension, Path as RoutePath, Request};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use jiff::Timestamp;
use serde_json::{Map, Value, json};
use solstone_core_convey_http::coalesce::ResponseLocale;
use solstone_core_convey_http::envelope::error_envelope;
use solstone_core_entity::{is_admissible_person, load_all_journal_entities};
use solstone_core_journal_io::SegmentLayout;

use crate::JournalRoot;
use crate::window_catalog;
use solstone_core_speaker_resolve::segment_catalog::{
    SegmentLookup, catalog_journal, decode_required_stream_layout_value, lookup_segment,
};
use solstone_core_speaker_resolve::voiceprint_metadata::{owner_timezone, segment_start_ts_ms};

pub async fn bootstrap(
    Extension(root): Extension<Arc<JournalRoot>>,
    locale: Option<Extension<ResponseLocale>>,
    request: Request,
) -> Response {
    bootstrap_call(
        root,
        window_catalog::response_locale(locale),
        request,
        false,
    )
    .await
}
pub async fn seed_from_imports(
    Extension(root): Extension<Arc<JournalRoot>>,
    locale: Option<Extension<ResponseLocale>>,
    request: Request,
) -> Response {
    bootstrap_call(root, window_catalog::response_locale(locale), request, true).await
}

async fn bootstrap_call(
    root: Arc<JournalRoot>,
    locale: &'static str,
    request: Request,
    imports: bool,
) -> Response {
    let body = match json_body(locale, request).await {
        Ok(body) => body,
        Err(response) => return response,
    };
    let dry_run = !body.get("commit").and_then(Value::as_bool).unwrap_or(false);
    crate::speakers::run_blocking(move || {
        let request = solstone_core_speaker_resolve::bootstrap::BootstrapRequest {
            journal_root: root.0.clone(),
            encoder: encoder(),
            added_at: Timestamp::now().as_millisecond(),
            dry_run,
        };
        let result = if imports {
            solstone_core_speaker_resolve::bootstrap::seed_from_imports(&request).map(seed_value)
        } else {
            solstone_core_speaker_resolve::bootstrap::bootstrap_voiceprints(&request)
                .map(bootstrap_value)
        };
        match result {
            Ok(value) if value["error"] == "speaker_owner_identity_invalid" => err(
                locale,
                "speaker_owner_identity_invalid",
                "journal.window.speakers.attribution.attribution.response.that.speaker.command.couldn.t.run",
                "configured owner identity is not admitted",
                StatusCode::CONFLICT,
            ),
            Ok(value) if value["error"] == "speaker_owner_centroid_required" => {
                let message = "journal.window.speakers.attribution.attribution.response.that.speaker.command.can.t.run";
                // The terminal shows the detail, so it says what to do too.
                err(
                    locale,
                    "speaker_owner_centroid_required",
                    message,
                    &window_catalog::text(locale, message),
                    StatusCode::CONFLICT,
                )
            }
            Ok(value) => Json(value).into_response(),
            Err(error) => err(
                locale,
                "speaker_command_failed",
                "journal.window.speakers.error.that.speaker.command.didn.t.finish",
                &error.to_string(),
                StatusCode::INTERNAL_SERVER_ERROR,
            ),
        }
    })
    .await
}

// Keep this separate from wipe. An older server would ignore a selector
// added to a wipe request and take every voice.
pub async fn reset_voice(
    Extension(root): Extension<Arc<JournalRoot>>,
    locale: Option<Extension<ResponseLocale>>,
    request: Request,
) -> Response {
    use solstone_core_speaker_resolve::speakers_trash;
    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Reset {
        entity_id: String,
        #[serde(default)]
        commit: bool,
    }
    let locale = window_catalog::response_locale(locale);
    let surface = solstone_core_removals::Surface::of_request(
        solstone_core_removals::Page::Speakers,
        request
            .headers()
            .get(axum::http::header::USER_AGENT)
            .and_then(|value| value.to_str().ok()),
    );
    let Some(body) = to_bytes(request.into_body(), 16 * 1024)
        .await
        .ok()
        .filter(|bytes| bytes.trim_ascii_start().starts_with(b"{"))
        .and_then(|bytes| serde_json::from_slice::<Reset>(&bytes).ok())
    else {
        return err(
            locale,
            "invalid_json_request",
            "journal.window.speakers.attribution.attribution.response.that.json.request.couldn.t.be",
            "invalid_reset_request",
            StatusCode::BAD_REQUEST,
        );
    };
    crate::speakers::run_blocking(move || {
        match speakers_trash::reset_voice(&root.0, surface, &body.entity_id, body.commit) {
            Ok(wiped) => {
                let mut value = wiped.to_json();
                value["entity_id"] = Value::String(body.entity_id);
                Json(value).into_response()
            }
            Err(speakers_trash::TrashError::Held(reason)) => {
                let code =
                    speakers_trash::refusal_code(&reason).unwrap_or_else(|| "busy".to_owned());
                err(
                    locale,
                    &code,
                    "journal.window.speakers.error.wipe.held",
                    &reason,
                    StatusCode::CONFLICT,
                )
            }
            Err(error) => err(
                locale,
                "speaker_command_failed",
                "journal.window.speakers.error.that.speaker.command.didn.t.finish",
                &error.to_string(),
                StatusCode::INTERNAL_SERVER_ERROR,
            ),
        }
    })
    .await
}

pub async fn wipe(
    Extension(root): Extension<Arc<JournalRoot>>,
    locale: Option<Extension<ResponseLocale>>,
    request: Request,
) -> Response {
    let locale = window_catalog::response_locale(locale);
    // No page calls this route; the command line does. `commit` moves every
    // voice file to the trash; `erase` erases it at once as well.
    let surface = solstone_core_removals::Surface::of_request(
        solstone_core_removals::Page::Speakers,
        request
            .headers()
            .get(axum::http::header::USER_AGENT)
            .and_then(|value| value.to_str().ok()),
    );
    let body = json_body(locale, request)
        .await
        .unwrap_or_else(|_| json!({}));
    let commit = body.get("commit").and_then(Value::as_bool).unwrap_or(false);
    let erase = body.get("erase").and_then(Value::as_bool).unwrap_or(false);
    let backups = body
        .get("backups")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let journal = root.0.clone();
    let outcome = tokio::task::spawn_blocking(move || {
        if commit {
            solstone_core_speaker_resolve::speakers_trash::wipe_with(
                &journal, surface, erase, backups,
            )
            .map(|wiped| wiped.to_json())
            .map_err(|error| match error {
                solstone_core_speaker_resolve::speakers_trash::TrashError::Held(reason) => {
                    (true, reason)
                }
                error => (false, error.to_string()),
            })
        } else {
            solstone_core_speaker_resolve::artifact_wipe::dry_run(&journal)
                .map(|report| serde_json::to_value(report).unwrap_or_else(|_| json!({})))
                .map_err(|error| (false, error.render_window(locale)))
        }
    })
    .await;
    match outcome {
        Ok(Ok(value)) => Json(value).into_response(),
        Ok(Err((true, reason))) => {
            let code = solstone_core_speaker_resolve::speakers_trash::refusal_code(&reason)
                .unwrap_or_else(|| "busy".to_owned());
            let words = window_catalog::text(
                locale,
                if code == "busy" {
                    "journal.window.speakers.error.wipe.busy"
                } else {
                    "journal.window.speakers.error.wipe.held"
                },
            );
            (
                StatusCode::CONFLICT,
                Json(json!({
                    "error": words,
                    "reason_code": "speaker_wipe_held",
                    "reason": code,
                    "detail": reason,
                })),
            )
                .into_response()
        }
        Ok(Err((false, detail))) => err(
            locale,
            "speaker_command_failed",
            "journal.window.speakers.error.that.speaker.command.didn.t.finish",
            &detail,
            StatusCode::INTERNAL_SERVER_ERROR,
        ),
        Err(_) => err(
            locale,
            "speaker_command_failed",
            "journal.window.speakers.error.that.speaker.command.didn.t.finish",
            "the wipe task stopped",
            StatusCode::INTERNAL_SERVER_ERROR,
        ),
    }
}

pub async fn resolve_names(
    Extension(root): Extension<Arc<JournalRoot>>,
    locale: Option<Extension<ResponseLocale>>,
    request: Request,
) -> Response {
    let locale = window_catalog::response_locale(locale);
    let body = match json_body(locale, request).await {
        Ok(body) => body,
        Err(response) => return response,
    };
    let commit = body.get("commit").and_then(Value::as_bool).unwrap_or(false);
    crate::speakers::run_blocking(move || {
        let scan =
            match solstone_core_speaker_resolve::name_variant_scan::detect_name_variant_candidates(
                &root.0,
            ) {
                Ok(scan) => scan,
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
        let stats =
            solstone_core_speaker_resolve::name_variant_scan::resolve_name_variant_candidates(
                scan,
                &root.0,
                commit,
                &encoder(),
            );
        Json(stats).into_response()
    })
    .await
}

pub async fn attribute(
    Extension(root): Extension<Arc<JournalRoot>>,
    locale: Option<Extension<ResponseLocale>>,
    request: Request,
) -> Response {
    let locale = window_catalog::response_locale(locale);
    let body = match json_body(locale, request).await {
        Ok(body) => body,
        Err(response) => return response,
    };
    let (day, stream, segment) = match fields(locale, &body) {
        Ok((day, stream, segment)) => (day.to_owned(), stream.to_owned(), segment.to_owned()),
        Err(response) => return response,
    };
    let layout = match decode_required_stream_layout_value(body.get("stream_layout")) {
        Ok(layout) => layout,
        Err(_) => {
            return err(
                locale,
                "invalid_segment_or_stream",
                "journal.window.speakers.attribution.attribution.response.that.segment.or.stream.couldn.t",
                "Invalid segment key or stream",
                StatusCode::BAD_REQUEST,
            );
        }
    };
    let commit = body.get("commit").and_then(Value::as_bool).unwrap_or(false);
    let save = body.get("save").and_then(Value::as_bool).unwrap_or(true);
    let should_accumulate = body
        .get("accumulate")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    crate::speakers::run_blocking(move || {
        let directory = match lookup_segment(&root.0, &day, &stream, &segment, Ok(layout)) {
            SegmentLookup::Present(path) => path,
            SegmentLookup::MalformedLayout => {
                return err(
                    locale,
                    "invalid_segment_or_stream",
                    "journal.window.speakers.attribution.attribution.response.that.segment.or.stream.couldn.t",
                    "Invalid segment key or stream",
                    StatusCode::BAD_REQUEST,
                );
            }
            SegmentLookup::Absent => {
                return err(
                    locale,
                    "speaker_review_unavailable",
                    "journal.window.speakers.error.that.speaker.review.couldn.t.be.loaded",
                    "No transcript found",
                    StatusCode::NOT_FOUND,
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
        let stream_layout = layout;
        let now = Timestamp::now().as_millisecond();
        let outcome = match solstone_core_speaker_resolve::resolve::resolve(
            &root.0,
            &day,
            &stream,
            &segment,
            stream_layout,
            true,
            now,
        ) {
            Ok(outcome) => outcome,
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
        let result = resolve_value(&outcome);
        if matches!(
            outcome,
            solstone_core_speaker_resolve::resolve::ResolveOutcome::IdentityInvalid
        ) {
            return err(
                locale,
                "speaker_owner_identity_invalid",
                "journal.window.speakers.attribution.attribution.response.that.speaker.command.couldn.t.run",
                "configured owner identity is not admitted",
                StatusCode::CONFLICT,
            );
        }
        if matches!(
            outcome,
            solstone_core_speaker_resolve::resolve::ResolveOutcome::NoOwnerCentroid
        ) {
            return err(
                locale,
                "speaker_owner_centroid_required",
                "journal.window.speakers.attribution.attribution.response.that.speaker.command.can.t.run",
                "owner centroid unavailable",
                StatusCode::CONFLICT,
            );
        }
        let mut written_path = Value::Null;
        if commit
            && save
            && let solstone_core_speaker_resolve::resolve::ResolveOutcome::Resolved(output) =
                &outcome
        {
            let metadata = metadata(output);
            if let Err(error) = solstone_core_speaker_id::labels::write_full_labels(
                &directory,
                labels(output),
                &metadata,
            ) {
                return write_error(locale, error.to_string(), true);
            }
            written_path = json!(
                directory
                    .join("talents/speaker_labels.json")
                    .display()
                    .to_string()
            );
        }
        let accumulated = if commit
            && should_accumulate
            && let solstone_core_speaker_resolve::resolve::ResolveOutcome::Resolved(output) =
                &outcome
            && output.source.is_some()
        {
            match accumulate(
                &root.0,
                &directory,
                &day,
                stream_layout,
                &stream,
                &segment,
                output,
                now,
            ) {
                Ok(value) => value,
                Err(error) => return accumulation_error(locale, error),
            }
        } else {
            Value::Null
        };
        Json(json!({"result":result,"day":day,"stream_layout":layout_name(layout),"stream":stream,"segment_key":segment,"written_path":written_path,"accumulated":accumulated}))
            .into_response()
    })
    .await
}

pub async fn backfill(
    Extension(root): Extension<Arc<JournalRoot>>,
    locale: Option<Extension<ResponseLocale>>,
    request: Request,
) -> Response {
    let locale = window_catalog::response_locale(locale);
    let body = json_body(locale, request)
        .await
        .unwrap_or_else(|_| json!({}));
    let reattribute = body
        .get("reattribute")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let commit = body.get("commit").and_then(Value::as_bool).unwrap_or(false);
    let accumulation = body
        .get("accumulation")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let operation_id = body
        .get("operation_id")
        .and_then(Value::as_str)
        .map(str::to_owned);

    crate::speakers::run_blocking(move || {
        let req = solstone_core_speaker_resolve::backfill_coordinator::StartBackfillRequest {
            operation_id,
            commit,
            reattribute,
            accumulation,
            now_ms: Timestamp::now().as_millisecond(),
        };

        match solstone_core_speaker_resolve::backfill_coordinator::start_backfill(&root.0, &req) {
            Ok(status) => {
                Json(serde_json::to_value(&status).unwrap_or_else(|_| json!({}))).into_response()
            }
            Err(solstone_core_speaker_resolve::backfill_coordinator::BackfillCoordinatorError::ImmutableFlagsMismatch {
                operation_id,
                expected_commit,
                expected_reattribute,
                expected_accumulation,
                got_commit,
                got_reattribute,
                got_accumulation,
            }) => err(
                locale,
                "speaker_operation_conflict",
                "journal.window.speakers.error.task.conflict",
                &format!(
                    "backfill operation {operation_id} flags mismatch: expected commit={expected_commit}, reattribute={expected_reattribute}, accumulation={expected_accumulation}; got commit={got_commit}, reattribute={got_reattribute}, accumulation={got_accumulation}"
                ),
                StatusCode::CONFLICT,
            ),
            Err(error) => err(
                locale,
                "speaker_command_failed",
                "journal.window.speakers.error.that.speaker.command.didn.t.finish",
                &error.to_string(),
                StatusCode::INTERNAL_SERVER_ERROR,
            ),
        }
    })
    .await
}

pub async fn backfill_status(
    Extension(root): Extension<Arc<JournalRoot>>,
    locale: Option<Extension<ResponseLocale>>,
    RoutePath(operation_id): RoutePath<String>,
) -> Response {
    let locale = window_catalog::response_locale(locale);
    crate::speakers::run_blocking(move || {
        match solstone_core_speaker_resolve::backfill_coordinator::backfill_status(
            &root.0,
            &operation_id,
        ) {
            Ok(Some(status)) => {
                Json(serde_json::to_value(&status).unwrap_or_else(|_| json!({}))).into_response()
            }
            Ok(None) => err(
                locale,
                "speaker_operation_not_found",
                "journal.window.speakers.error.task.not.found",
                &format!("backfill operation {operation_id} not found"),
                StatusCode::NOT_FOUND,
            ),
            Err(error) => err(
                locale,
                "speaker_command_failed",
                "journal.window.speakers.error.that.speaker.command.didn.t.finish",
                &error.to_string(),
                StatusCode::INTERNAL_SERVER_ERROR,
            ),
        }
    })
    .await
}

pub async fn backfill_resume(
    Extension(root): Extension<Arc<JournalRoot>>,
    locale: Option<Extension<ResponseLocale>>,
    RoutePath(operation_id): RoutePath<String>,
) -> Response {
    let locale = window_catalog::response_locale(locale);
    crate::speakers::run_blocking(move || {
        match solstone_core_speaker_resolve::backfill_coordinator::resume_backfill(
            &root.0,
            &operation_id,
            Timestamp::now().as_millisecond(),
        ) {
            Ok(status) => {
                Json(serde_json::to_value(&status).unwrap_or_else(|_| json!({}))).into_response()
            }
            Err(
                solstone_core_speaker_resolve::backfill_coordinator::BackfillCoordinatorError::NotFound(
                    id,
                ),
            ) => err(
                locale,
                "speaker_operation_not_found",
                "journal.window.speakers.error.task.not.found",
                &format!("backfill operation {id} not found"),
                StatusCode::NOT_FOUND,
            ),
            Err(error) => err(
                locale,
                "speaker_command_failed",
                "journal.window.speakers.error.that.speaker.command.didn.t.finish",
                &error.to_string(),
                StatusCode::INTERNAL_SERVER_ERROR,
            ),
        }
    })
    .await
}

pub async fn repair(
    Extension(root): Extension<Arc<JournalRoot>>,
    locale: Option<Extension<ResponseLocale>>,
    request: Request,
) -> Response {
    let locale = window_catalog::response_locale(locale);
    let body = json_body(locale, request)
        .await
        .unwrap_or_else(|_| json!({}));
    let commit = body.get("commit").and_then(Value::as_bool).unwrap_or(false);
    let operation_id = body
        .get("operation_id")
        .and_then(Value::as_str)
        .map(str::to_owned);

    crate::speakers::run_blocking(move || {
        let req = solstone_core_speaker_resolve::repair_coordinator::StartRepairRequest {
            operation_id,
            commit,
            now_ms: Timestamp::now().as_millisecond(),
        };

        match solstone_core_speaker_resolve::repair_coordinator::launch_repair(&root.0, req) {
            Ok(
                solstone_core_speaker_resolve::repair_coordinator::RepairLaunch::Running(value)
                | solstone_core_speaker_resolve::repair_coordinator::RepairLaunch::Finished(value),
            ) => Json(value).into_response(),
            Err(err_msg) => {
                if let Some(refusal) = repair_owner_refusal(&root.0, locale, &err_msg) {
                    refusal
                } else if err_msg.contains("busy") || err_msg.contains("locked") {
                    err(
                        locale,
                        "speaker_operation_busy",
                        "journal.window.speakers.error.files.busy",
                        &err_msg,
                        StatusCode::CONFLICT,
                    )
                } else if err_msg.contains("not found") {
                    err(
                        locale,
                        "speaker_operation_not_found",
                        "journal.window.speakers.error.task.not.found",
                        &err_msg,
                        StatusCode::NOT_FOUND,
                    )
                } else {
                    err(
                        locale,
                        "speaker_command_failed",
                        "journal.window.speakers.error.that.speaker.command.didn.t.finish",
                        &err_msg,
                        StatusCode::INTERNAL_SERVER_ERROR,
                    )
                }
            }
        }
    })
    .await
}

/// What the owner can do about a repair that was refused because it can't tell who they
/// are or read their voice. `None` when that isn't why.
fn repair_owner_refusal(root: &Path, locale: &str, error: &str) -> Option<Response> {
    use solstone_core_speaker_resolve::OWNER_IDENTITY_INVALID_REASON;
    use solstone_core_speaker_resolve::repair_coordinator::OWNER_VOICE_UNREADABLE_REASON;
    let (code, message) = if error.contains(OWNER_VOICE_UNREADABLE_REASON) {
        (
            OWNER_VOICE_UNREADABLE_REASON,
            "journal.window.home.needs.voice.damaged",
        )
    } else if !error.contains(OWNER_IDENTITY_INVALID_REASON) {
        return None;
    } else if crate::speakers_owner::owner_identity_needed(root) {
        (
            OWNER_IDENTITY_INVALID_REASON,
            "journal.window.speakers.copy.owner.identity.needed",
        )
    } else {
        (
            OWNER_IDENTITY_INVALID_REASON,
            "journal.window.speakers.attribution.attribution.response.that.speaker.command.couldn.t.run",
        )
    };
    Some(err(locale, code, message, error, StatusCode::CONFLICT))
}

pub async fn repair_status(
    Extension(root): Extension<Arc<JournalRoot>>,
    locale: Option<Extension<ResponseLocale>>,
    RoutePath(operation_id): RoutePath<String>,
) -> Response {
    let locale = window_catalog::response_locale(locale);
    crate::speakers::run_blocking(move || {
        match solstone_core_speaker_resolve::repair_coordinator::query_repair_status(
            &root.0,
            &operation_id,
        ) {
            Ok(value) => Json(value).into_response(),
            Err(error) => {
                if error.contains("not found") {
                    err(
                        locale,
                        "speaker_operation_not_found",
                        "journal.window.speakers.error.task.not.found",
                        &format!("repair operation {operation_id} not found"),
                        StatusCode::NOT_FOUND,
                    )
                } else {
                    err(
                        locale,
                        "speaker_command_failed",
                        "journal.window.speakers.error.that.speaker.command.didn.t.finish",
                        &error,
                        StatusCode::INTERNAL_SERVER_ERROR,
                    )
                }
            }
        }
    })
    .await
}

pub async fn repair_resume(
    Extension(root): Extension<Arc<JournalRoot>>,
    locale: Option<Extension<ResponseLocale>>,
    RoutePath(operation_id): RoutePath<String>,
) -> Response {
    let locale = window_catalog::response_locale(locale);
    crate::speakers::run_blocking(move || {
        match solstone_core_speaker_resolve::repair_coordinator::launch_repair_resume(
            &root.0,
            &operation_id,
            Timestamp::now().as_millisecond(),
        ) {
            Ok(
                solstone_core_speaker_resolve::repair_coordinator::RepairLaunch::Running(value)
                | solstone_core_speaker_resolve::repair_coordinator::RepairLaunch::Finished(value),
            ) => Json(value).into_response(),
            Err(error) => {
                if let Some(refusal) = repair_owner_refusal(&root.0, locale, &error) {
                    refusal
                } else if error.contains("not found") {
                    err(
                        locale,
                        "speaker_operation_not_found",
                        "journal.window.speakers.error.task.not.found",
                        &format!("repair operation {operation_id} not found: {error}"),
                        StatusCode::NOT_FOUND,
                    )
                } else if error.contains("busy") || error.contains("locked") {
                    err(
                        locale,
                        "speaker_operation_busy",
                        "journal.window.speakers.error.files.busy",
                        &error,
                        StatusCode::CONFLICT,
                    )
                } else {
                    err(
                        locale,
                        "speaker_command_failed",
                        "journal.window.speakers.error.that.speaker.command.didn.t.finish",
                        &error,
                        StatusCode::INTERNAL_SERVER_ERROR,
                    )
                }
            }
        }
    })
    .await
}

pub async fn backfill_last_seen(
    Extension(root): Extension<Arc<JournalRoot>>,
    locale: Option<Extension<ResponseLocale>>,
    request: Request,
) -> Response {
    let locale = window_catalog::response_locale(locale);
    let body = json_body(locale, request)
        .await
        .unwrap_or_else(|_| json!({}));
    let dry_run = !body.get("commit").and_then(Value::as_bool).unwrap_or(false);
    crate::speakers::run_blocking(move || {
        let (entity_max_ts, labels_read) = match last_seen_sources(&root.0) {
            Ok(sources) => sources,
            Err(error) => {
                return err(
                    locale,
                    "speaker_command_failed",
                    "journal.window.speakers.error.that.speaker.command.didn.t.finish",
                    &error,
                    StatusCode::INTERNAL_SERVER_ERROR,
                );
            }
        };
        let encoder = encoder();
        let mut errors = Vec::new();
        let admitted_entity_ids = load_all_journal_entities(&root.0)
            .unwrap_or_default()
            .into_iter()
            .filter(is_admissible_person)
            .map(|entity| entity.id)
            .collect::<BTreeSet<_>>();
        let mut rows_written = 0usize;
        let mut rows_scanned = 0usize;
        let mut rows_pending = 0usize;
        let mut pending = BTreeMap::new();
        let mut skipped_ineligible = Vec::new();
        for (entity_id, max_ts) in &entity_max_ts {
            if !admitted_entity_ids.contains(entity_id) {
                skipped_ineligible.push(entity_id.clone());
                continue;
            }
            let rows = match crate::speakers_npz::entity_voiceprints_for_read(&root.0, entity_id) {
                Ok(Some(rows)) => rows,
                Ok(None) => continue,
                Err(error) => {
                    errors.push(format!("{entity_id}: {error}"));
                    continue;
                }
            };
            rows_scanned += rows.metadata.len();
            let count = rows
                .metadata
                .iter()
                .filter_map(|row| serde_json::from_str::<Value>(row).ok())
                .filter(|row| {
                    row.get("last_seen_ts")
                        .and_then(Value::as_i64)
                        .is_none_or(|value| value < *max_ts)
                })
                .count();
            if count == 0 {
                continue;
            }
            pending.insert(
                entity_id.clone(),
                json!({"rows":count,"last_seen_ts":max_ts}),
            );
            rows_pending += count;
            if dry_run {
                continue;
            }
            match solstone_core_entity::rewrite_voiceprint_metadata(
                &root.0,
                entity_id,
                &encoder,
                |metadata| {
                    metadata
                        .iter_mut()
                        .map(|row| {
                            if row
                                .get("last_seen_ts")
                                .and_then(Value::as_i64)
                                .is_none_or(|value| value < *max_ts)
                            {
                                row.as_object_mut().map(|object| {
                                    object.insert("last_seen_ts".to_owned(), json!(max_ts))
                                });
                                1
                            } else {
                                0
                            }
                        })
                        .sum()
                },
            ) {
                Ok(count) => rows_written += count,
                Err(error) => errors.push(format!("{entity_id}: {error}")),
            }
        }
        let skipped_ineligible_count = skipped_ineligible.len();
        Json(json!({"dry_run":dry_run,"labels_read":labels_read,"entities_seen":entity_max_ts.len(),"entities_pending":pending.len(),"rows_scanned":rows_scanned,"rows_pending":rows_pending,"rows_written":rows_written,"pending":pending,"skipped_ineligible":skipped_ineligible,"skipped_ineligible_count":skipped_ineligible_count,"errors":errors})).into_response()
    })
    .await
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn accumulate(
    root: &std::path::Path,
    segment_dir: &std::path::Path,
    day: &str,
    stream_layout: solstone_core_journal_io::SegmentLayout,
    stream: &str,
    segment_key: &str,
    output: &solstone_core_speaker_resolve::resolve::ResolveOutput,
    now_ms: i64,
) -> Result<Value, solstone_core_speaker_resolve::voiceprint_accumulation::AccumulationError> {
    let Some(source) = output.source.as_ref() else {
        return Ok(json!({}));
    };
    let path = segment_dir.join(format!("{source}.npz"));
    let Some(embeddings) = solstone_core_speaker_id::embeddings::load_embeddings_file(&path)
        .map_err(|error| {
            solstone_core_speaker_resolve::voiceprint_accumulation::AccumulationError::Invalid(
                error.to_string(),
            )
        })?
    else {
        return Ok(json!({}));
    };
    let entity_ids = output
        .labels
        .iter()
        .filter_map(|label| label.speaker.clone())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let request = solstone_core_speaker_resolve::voiceprint_accumulation::AccumulationRequest {
        journal_root: root.to_path_buf(),
        day: day.to_owned(),
        stream_layout,
        stream: stream.to_owned(),
        segment_key: segment_key.to_owned(),
        source: source.clone(),
        now_ms,
        encoder: encoder(),
        labels: output
            .labels
            .iter()
            .map(|label| {
                solstone_core_speaker_resolve::voiceprint_accumulation::AccumulationLabel {
                    sentence_id: label.sentence_id,
                    speaker: label.speaker.clone(),
                    confidence: label.confidence.clone(),
                    method: label.method.clone(),
                }
            })
            .collect(),
        embeddings: embeddings
            .statements
            .into_iter()
            .map(|(sentence_id, values)| {
                solstone_core_speaker_resolve::voiceprint_accumulation::AccumulationEmbedding {
                    sentence_id,
                    values,
                }
            })
            .collect(),
        entity_ids,
    };
    let reports = match solstone_core_speaker_resolve::voiceprint_accumulation::accumulate_voiceprints(&request)? {
        solstone_core_speaker_resolve::voiceprint_accumulation::AccumulationOutcome::IdentityInvalid { .. } => {
            return Ok(json!({"error":"speaker_owner_identity_invalid"}));
        }
        solstone_core_speaker_resolve::voiceprint_accumulation::AccumulationOutcome::NoOwnerCentroid { entity_reports }
        | solstone_core_speaker_resolve::voiceprint_accumulation::AccumulationOutcome::NothingEligible { entity_reports, .. }
        | solstone_core_speaker_resolve::voiceprint_accumulation::AccumulationOutcome::Completed { entity_reports, .. } => entity_reports,
    };
    Ok(Value::Object(
        reports
            .into_iter()
            .filter_map(|(id, report)| {
                (report.written_rows > 0).then(|| (id, json!(report.written_rows)))
            })
            .collect(),
    ))
}

fn accumulation_error(
    locale: &str,
    error: solstone_core_speaker_resolve::voiceprint_accumulation::AccumulationError,
) -> Response {
    err(
        locale,
        "speaker_command_failed",
        "journal.window.speakers.error.that.speaker.command.didn.t.finish",
        &error.to_string(),
        StatusCode::INTERNAL_SERVER_ERROR,
    )
}

fn last_seen_sources(root: &std::path::Path) -> Result<(BTreeMap<String, i64>, usize), String> {
    let mut entity_max_ts = BTreeMap::<String, i64>::new();
    let mut labels_read = 0;
    let timezone = owner_timezone(root).map_err(|error| error.to_string())?;
    for segment in catalog_journal(root).map_err(|error| error.to_string())? {
        let labels = segment.path.join("talents/speaker_labels.json");
        let bytes = match fs::read(&labels) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => return Err(format!("failed to read {}: {error}", labels.display())),
        };
        labels_read += 1;
        let value: Value = serde_json::from_slice(&bytes)
            .map_err(|error| format!("invalid labels {}: {error}", labels.display()))?;
        let ts = segment_start_ts_ms(&timezone, &segment.day, &segment.key).ok_or_else(|| {
            format!(
                "{}/{}/{}: invalid day or segment time",
                segment.day, segment.stream, segment.name
            )
        })?;
        for speaker in value
            .get("labels")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|row| row.get("speaker").and_then(Value::as_str))
            .filter(|value| !value.is_empty())
        {
            entity_max_ts
                .entry(speaker.to_owned())
                .and_modify(|current| *current = (*current).max(ts))
                .or_insert(ts);
        }
    }
    Ok((entity_max_ts, labels_read))
}

async fn json_body(locale: &str, request: Request) -> Result<Value, Response> {
    let bytes = to_bytes(request.into_body(), usize::MAX)
        .await
        .map_err(|_| {
            err(
                locale,
                "missing_request_body",
                "journal.window.speakers.attribution.attribution.response.that.request.had.no.data.in",
                "unable to read request body",
                StatusCode::BAD_REQUEST,
            )
        })?;
    if bytes.is_empty() {
        return Ok(json!({}));
    }
    serde_json::from_slice(&bytes).map_err(|_| {
        err(
            locale,
            "invalid_json_request",
            "journal.window.speakers.attribution.attribution.response.that.json.request.couldn.t.be",
            "request body must be a JSON object",
            StatusCode::BAD_REQUEST,
        )
    })
}
#[allow(clippy::result_large_err)]
fn fields<'a>(locale: &str, body: &'a Value) -> Result<(&'a str, &'a str, &'a str), Response> {
    let day = body.get("day").and_then(Value::as_str).ok_or_else(|| {
        err(
            locale,
            "missing_required_field",
            "journal.window.speakers.attribution.attribution.response.a.required.field.is.missing",
            "day is required",
            StatusCode::BAD_REQUEST,
        )
    })?;
    let stream = body.get("stream").and_then(Value::as_str).ok_or_else(|| {
        err(
            locale,
            "missing_required_field",
            "journal.window.speakers.attribution.attribution.response.a.required.field.is.missing",
            "stream is required",
            StatusCode::BAD_REQUEST,
        )
    })?;
    let segment = body.get("segment").and_then(Value::as_str).ok_or_else(|| {
        err(
            locale,
            "missing_required_field",
            "journal.window.speakers.attribution.attribution.response.a.required.field.is.missing",
            "segment is required",
            StatusCode::BAD_REQUEST,
        )
    })?;
    Ok((day, stream, segment))
}
fn encoder() -> solstone_core_entity::EncoderIdentity {
    solstone_core_entity::EncoderIdentity {
        id: "unresolved".to_owned(),
        sha256: "0000000000000000000000000000000000000000000000000000000000000000".to_owned(),
        width: 256,
    }
}
pub(crate) fn labels(output: &solstone_core_speaker_resolve::resolve::ResolveOutput) -> Vec<Value> {
    solstone_core_speaker_resolve::backfill::labels_json(output)
}
pub(crate) fn metadata(
    output: &solstone_core_speaker_resolve::resolve::ResolveOutput,
) -> Map<String, Value> {
    solstone_core_speaker_resolve::backfill::metadata_json(output)
}
fn layout_name(layout: SegmentLayout) -> &'static str {
    match layout {
        SegmentLayout::Direct => "direct",
        SegmentLayout::Named => "named",
    }
}
fn resolve_value(outcome: &solstone_core_speaker_resolve::resolve::ResolveOutcome) -> Value {
    match outcome {
        solstone_core_speaker_resolve::resolve::ResolveOutcome::SegmentMissing => {
            json!({"status":"skipped","skip_reason":"segment_missing"})
        }
        solstone_core_speaker_resolve::resolve::ResolveOutcome::IdentityInvalid => {
            json!({"error":"speaker_owner_identity_invalid"})
        }
        solstone_core_speaker_resolve::resolve::ResolveOutcome::NoOwnerCentroid => {
            json!({"error":"owner centroid unavailable"})
        }
        solstone_core_speaker_resolve::resolve::ResolveOutcome::Empty { source } => {
            json!({"status":"skipped","source":source,"skip_reason":"no_embeddings"})
        }
        solstone_core_speaker_resolve::resolve::ResolveOutcome::RetiredVoiceModel { source } => {
            json!({"status":"skipped","source":source,"skip_reason":solstone_core_speaker_resolve::resolve::RETIRED_VOICE_MODEL_REASON})
        }
        solstone_core_speaker_resolve::resolve::ResolveOutcome::Resolved(output) => {
            json!({"labels":labels(output),"unmatched":output.unmatched,"unmatched_texts":output.unmatched_texts,"source":output.source,"candidates":output.candidates,"metadata":metadata(output)})
        }
    }
}
fn bootstrap_value(outcome: solstone_core_speaker_resolve::bootstrap::BootstrapOutcome) -> Value {
    match outcome {
        solstone_core_speaker_resolve::bootstrap::BootstrapOutcome::IdentityInvalid => {
            json!({"error":"speaker_owner_identity_invalid"})
        }
        solstone_core_speaker_resolve::bootstrap::BootstrapOutcome::NoOwnerCentroid => {
            json!({"error":"speaker_owner_centroid_required"})
        }
        solstone_core_speaker_resolve::bootstrap::BootstrapOutcome::Completed(stats) => {
            json!({"segments_scanned":stats.segments_scanned,"single_speaker_segments":stats.single_speaker_segments,"speakers_found":stats.speakers_found,"entities_created":stats.entities_created,"embeddings_saved":stats.embeddings_saved,"embeddings_skipped_owner":stats.embeddings_skipped_owner,"embeddings_skipped_duplicate":stats.embeddings_skipped_duplicate,"speakers_unmatched":stats.speakers_unmatched,"errors":stats.errors})
        }
    }
}
fn seed_value(outcome: solstone_core_speaker_resolve::bootstrap::SeedFromImportsOutcome) -> Value {
    match outcome {
        solstone_core_speaker_resolve::bootstrap::SeedFromImportsOutcome::IdentityInvalid => {
            json!({"error":"speaker_owner_identity_invalid"})
        }
        solstone_core_speaker_resolve::bootstrap::SeedFromImportsOutcome::NoOwnerCentroid => {
            json!({"error":"speaker_owner_centroid_required"})
        }
        solstone_core_speaker_resolve::bootstrap::SeedFromImportsOutcome::Completed(stats) => {
            json!({"segments_scanned":stats.segments_scanned,"segments_with_speakers":stats.segments_with_speakers,"speakers_found":stats.speakers_found,"embeddings_saved":stats.embeddings_saved,"embeddings_skipped_owner":stats.embeddings_skipped_owner,"embeddings_skipped_duplicate":stats.embeddings_skipped_duplicate,"speakers_unmatched":stats.speakers_unmatched,"errors":stats.errors})
        }
    }
}
fn write_error(locale: &str, detail: String, _labels: bool) -> Response {
    err(
        locale,
        "speaker_labels_busy",
        "journal.window.speakers.attribution.attribution.response.those.speaker.attributions.couldn.t.be",
        &detail,
        StatusCode::SERVICE_UNAVAILABLE,
    )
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

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;

    #[tokio::test]
    async fn last_seen_backfill_reports_unproved_names_without_writing_in_both_modes() {
        for commit in [false, true] {
            let root = tempfile::tempdir().unwrap();
            let entity = root.path().join("entities/person");
            fs::create_dir_all(&entity).unwrap();
            fs::write(
                entity.join("entity.json"),
                br#"{"id":"person","type":"Person"}"#,
            )
            .unwrap();
            let segment = root.path().join("chronicle/20260808/main/120000_1/talents");
            fs::create_dir_all(&segment).unwrap();
            fs::write(
                segment.join("speaker_labels.json"),
                br#"{"labels":[{"speaker":"person"}]}"#,
            )
            .unwrap();
            let bytes = crate::speakers_npz::tests::colliding("embeddings.npy", b"x");
            let archive = entity.join("voiceprints.npz");
            fs::write(&archive, &bytes).unwrap();
            let request = Request::new(Body::from(json!({"commit":commit}).to_string()));
            let response = backfill_last_seen(
                Extension(Arc::new(JournalRoot(root.path().to_owned()))),
                None,
                request,
            )
            .await;
            assert_eq!(response.status(), StatusCode::OK);
            let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
            let value: Value = serde_json::from_slice(&body).unwrap();
            assert_eq!(
                value["entities_seen"], 1,
                "the fixture must reach the rejected entity"
            );
            assert_eq!(value["errors"].as_array().unwrap().len(), 1);
            assert_eq!(value["rows_written"], 0);
            assert_eq!(fs::read(&archive).unwrap(), bytes);
        }
    }
}

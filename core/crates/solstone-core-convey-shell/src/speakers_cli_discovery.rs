// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Legacy terminal refusal and operation-ledger projections.

use std::sync::Arc;

use axum::extract::Path as RoutePath;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::{Extension, Json};
use serde_json::{Value, json};
use solstone_core_convey_http::coalesce::ResponseLocale;
use solstone_core_convey_http::envelope::error_envelope;

use crate::JournalRoot;
use crate::window_catalog;

pub async fn update_required(locale: Option<Extension<ResponseLocale>>) -> Response {
    err(
        window_catalog::response_locale(locale),
        "missing_required_field",
        "journal.window.speakers.error.voice.update",
        "lines_digest is required",
        StatusCode::BAD_REQUEST,
    )
}

pub async fn operations(
    Extension(root): Extension<Arc<JournalRoot>>,
    locale: Option<Extension<ResponseLocale>>,
) -> Response {
    let locale = window_catalog::response_locale(locale);
    solstone_core_convey_http::owner_read::spawn_blocking_response(
        solstone_core_convey_http::owner_read::OwnerReadRole::SpeakersIdentifyOperations,
        move || {
            let path = root.0.join("speakers/identify-operations.jsonl");
            let rows =
                match solstone_core_speaker_resolve::identify_operations::load_operations(&path) {
                    Ok(rows) => rows,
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
            match solstone_core_speaker_resolve::identify_operations::fold_all_operations(&rows) {
                Ok(states) => {
                    let operations = states.iter().map(summary).collect::<Vec<_>>();
                    Json(json!({"operations":operations,"total":operations.len()})).into_response()
                }
                Err(error) => err(
                    locale,
                    "speaker_command_failed",
                    "journal.window.speakers.error.that.speaker.command.didn.t.finish",
                    &error.to_string(),
                    StatusCode::INTERNAL_SERVER_ERROR,
                ),
            }
        },
    )
    .await
}

pub async fn operation(
    Extension(root): Extension<Arc<JournalRoot>>,
    locale: Option<Extension<ResponseLocale>>,
    RoutePath(operation_id): RoutePath<String>,
) -> Response {
    let locale = window_catalog::response_locale(locale);
    solstone_core_convey_http::owner_read::spawn_blocking_response(
        solstone_core_convey_http::owner_read::OwnerReadRole::SpeakersIdentifyOperation,
        move || {
            let path = root.0.join("speakers/identify-operations.jsonl");
            let rows =
                match solstone_core_speaker_resolve::identify_operations::load_operations(&path) {
                    Ok(rows) => rows,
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
            match solstone_core_speaker_resolve::identify_operations::fold_operation(
                &rows,
                &operation_id,
            ) {
                Ok(Some(state)) => Json(json!({"operation":summary(&state)})).into_response(),
                Ok(None) => err(
                    locale,
                    "speaker_identify_operation_not_found",
                    "journal.window.speakers.error.change.not.found",
                    &format!("operation_id={operation_id}"),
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
        },
    )
    .await
}

fn summary(state: &solstone_core_speaker_resolve::identify_operations::OperationState) -> Value {
    json!({"operation_id":state.operation_id,"request_id":state.request_id,"status":format!("{:?}",state.terminal_status).to_lowercase(),"target_entity_id":state.target_entity_id,"will_create":state.will_create,"entity_type":state.entity_type,"reviewed_near_match_entity_ids":state.reviewed_near_match_entity_ids,"cluster_member_count":state.cluster_member_set.len(),"completed_phases":state.completed_phases.iter().map(|phase| phase.as_str()).collect::<Vec<_>>(),"pending_phases":state.pending_phases,"checkpoints":{"forward":format!("{:?}",state.phase_checkpoints),"undo":format!("{:?}",state.undo_phase_checkpoints)},"result":state.result,"undo_report":state.undo_report,"repair":state.repair_required.as_ref().map(|event| event.to_json())})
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

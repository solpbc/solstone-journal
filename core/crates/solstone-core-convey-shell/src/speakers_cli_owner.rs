// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! CLI owner-decision and manual-tag routes.

use std::sync::Arc;

use axum::body::to_bytes;
use axum::extract::Request;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::{Extension, Json};
use serde_json::Value;
use solstone_core_convey_http::coalesce::ResponseLocale;
use solstone_core_convey_http::envelope::error_envelope;

use crate::JournalRoot;
use crate::speakers_attribution::{line_fields, lookup_mutation_segment, teach_line};
use crate::window_catalog;

/// The terminal's "that's me": the same teaching as the page's, with the
/// journal's owner as the speaker.
pub async fn tag(
    Extension(root): Extension<Arc<JournalRoot>>,
    locale: Option<Extension<ResponseLocale>>,
    request: Request,
) -> Response {
    let locale = window_catalog::response_locale(locale);
    let body = match body(locale, request).await {
        Ok(body) => body,
        Err(response) => return response,
    };
    let mut fields = match line_fields(locale, &body, String::new()) {
        Ok(fields) => fields,
        Err(response) => return response,
    };
    crate::speakers::run_blocking(move || {
        fields.speaker =
            match solstone_core_speaker_resolve::owner_admission::admitted_owner_id(&root.0) {
                solstone_core_speaker_resolve::owner_admission::OwnerAdmission::Admitted(id) => id,
                solstone_core_speaker_resolve::owner_admission::OwnerAdmission::Invalid => {
                    return err(
                        locale,
                        "speaker_owner_identity_invalid",
                        "journal.window.speakers.error.attribution.owner.identity.invalid",
                        "configured owner identity is not admitted",
                        StatusCode::CONFLICT,
                    );
                }
            };
        match lookup_mutation_segment(locale, &root.0, &fields) {
            Ok(segment) => teach_line(locale, &root.0, &segment, &fields),
            Err(response) => response,
        }
    })
    .await
}

pub async fn confirm(
    Extension(root): Extension<Arc<JournalRoot>>,
    locale: Option<Extension<ResponseLocale>>,
) -> Response {
    let locale = window_catalog::response_locale(locale);
    crate::speakers::run_blocking(move || {
        if matches!(
            solstone_core_speaker_resolve::owner_admission::admitted_owner_id(&root.0),
            solstone_core_speaker_resolve::owner_admission::OwnerAdmission::Invalid
        ) {
            return err(
                locale,
                "speaker_owner_identity_invalid",
                "journal.window.speakers.error.owner.confirm.identity.invalid",
                "configured owner identity is not admitted",
                StatusCode::CONFLICT,
            );
        }
        err(
            locale,
            "review_required",
            "journal.window.speakers.error.owner.confirm.review.required",
            "Native confirm-owner does not save a centroid. Open the browser to review the candidate.",
            StatusCode::BAD_REQUEST,
        )
    })
    .await
}

/// The CLI reject records the same rejection, cooldown and remembered voice
/// as the browser's "no, try again".
pub async fn reject(
    Extension(root): Extension<Arc<JournalRoot>>,
    locale: Option<Extension<ResponseLocale>>,
    request: Request,
) -> Response {
    let locale = window_catalog::response_locale(locale);
    let body = match body(locale, request).await {
        Ok(val) => val,
        Err(resp) => return resp,
    };
    let version = body
        .get("version")
        .and_then(Value::as_str)
        .map(str::to_owned);
    crate::speakers::run_blocking(move || {
        let Some(version) = version else {
            if matches!(
                solstone_core_speaker_resolve::owner_admission::admitted_owner_id(&root.0),
                solstone_core_speaker_resolve::owner_admission::OwnerAdmission::Invalid
            ) {
                return crate::speakers_owner_write::owner_voice_error(
                    locale,
                    solstone_core_speaker_resolve::owner_voice::OwnerVoiceError::IdentityInvalid,
                );
            }
            return err(
                locale,
                "missing_required_field",
                "journal.window.speakers.attribution.attribution.response.a.required.field.is.missing",
                "version is required",
                StatusCode::BAD_REQUEST,
            );
        };
        match solstone_core_speaker_resolve::owner_voice::reject_owner_candidate(&root.0, &version)
        {
            Ok(value) => Json(value).into_response(),
            Err(error) => crate::speakers_owner_write::owner_voice_error(locale, error),
        }
    })
    .await
}

async fn body(locale: &str, request: Request) -> Result<Value, Response> {
    let bytes = to_bytes(request.into_body(), usize::MAX)
        .await
        .map_err(|_| {
            err(
                locale,
                "missing_request_body",
                "journal.window.speakers.attribution.attribution.response.that.request.had.no.data.in",
                "Unable to read request body",
                StatusCode::BAD_REQUEST,
            )
        })?;
    if bytes.is_empty() {
        return Err(err(
            locale,
            "missing_request_body",
            "journal.window.speakers.attribution.attribution.response.that.request.had.no.data.in",
            "no request body",
            StatusCode::BAD_REQUEST,
        ));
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

fn err(locale: &str, code: &str, message_id: &str, detail: &str, status: StatusCode) -> Response {
    error_envelope(
        code,
        window_catalog::text(locale, message_id),
        detail,
        status,
    )
    .into_response()
}

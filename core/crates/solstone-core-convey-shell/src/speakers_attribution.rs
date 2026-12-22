// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Native speaker-attribution writes and their owner-contamination admission gate.

use crate::window_catalog;
use solstone_core_convey_http::coalesce::ResponseLocale;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::sync::Arc;

use axum::body::to_bytes;
use axum::extract::Request;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::{Extension, Json};
use jiff::Timestamp;
use serde_json::{Map, Value, json};
use solstone_core_convey_http::envelope::error_envelope;
use solstone_core_convey_http::window_catalog::strings;
use solstone_core_entity::{EncoderIdentity, normalize_embedding};
use solstone_core_journal_io::{DEFAULT_STREAM, SegmentLayout};
use solstone_core_speaker_resolve::OWNER_IDENTITY_INVALID_REASON;
use solstone_core_speaker_resolve::owner_admission::{OwnerAdmission, admitted_owner_id};
use solstone_core_speaker_resolve::owner_contamination_screen::{
    ContaminationProbe, ContaminationScreen, screen_owner_contamination,
};
use solstone_core_speaker_resolve::owner_provisional::OwnerTierReason;

use crate::JournalRoot;
use crate::speakers_source::is_safe_source_component;
use solstone_core_speaker_resolve::segment_catalog::{
    SegmentLookup, catalog_journal, decode_required_stream_layout_value, lookup_segment,
};

const OWNER_NOT_ENOUGH: (&str, &str, StatusCode) = (
    "speaker_owner_centroid_required",
    "journal.window.speakers.attribution.attribution.response.that.speaker.command.can.t.run",
    StatusCode::CONFLICT,
);
const OWNER_DAMAGED: (&str, &str, StatusCode) = (
    "speaker_owner_voice_reference_invalid",
    "journal.window.speakers.attribution.attribution.response.that.voice.couldn.t.be.saved.variant2",
    StatusCode::CONFLICT,
);
const OWNER_IDENTITY_INVALID: (&str, &str, StatusCode) = (
    OWNER_IDENTITY_INVALID_REASON,
    "journal.window.speakers.attribution.attribution.response.that.speaker.command.couldn.t.run",
    StatusCode::CONFLICT,
);

/// An ordinary answer changes only this line. Enrollment and propagation
/// remain opt-in operations.
fn line_answer(
    locale: &str,
    root: &std::path::Path,
    segment: std::path::PathBuf,
    fields: &Fields,
    body: &Value,
    status: &str,
) -> Response {
    use solstone_core_speaker_resolve::owner_line_labels::{
        LineSpeaker, OwnerLine, set_owner_line_labels, set_reviewed_line,
    };
    let expected = body.get("expected_candidate").and_then(Value::as_str);
    let revision = body.get("expected_revision").and_then(Value::as_str);
    let line = OwnerLine {
        segment_dir: segment,
        source: fields.source.clone(),
        sentence_id: fields.sentence_id,
    };
    let review_required = status == "confirmed"
        || expected.is_some()
        || revision.is_some()
        || crate::speakers_calendar::effective_speaker_labels(
            &line.segment_dir,
            Some(&line.source),
        )
        .as_ref()
        .and_then(|value| value.get("labels")?.as_array())
        .and_then(|rows| label(rows, fields.sentence_id))
        .and_then(solstone_core_speaker_id::attribution::candidate_speaker)
        .is_some();
    let requested = if status == "confirmed" {
        expected.unwrap_or_default()
    } else {
        fields.speaker.as_str()
    };
    let speaker = LineSpeaker::Person(requested.to_owned());
    let result = if review_required {
        let (Some(expected), Some(revision)) = (expected, revision) else {
            return stale_line_response(locale);
        };
        set_reviewed_line(root, &line, &speaker, expected, revision)
    } else {
        set_owner_line_labels(root, std::slice::from_ref(&line), &speaker)
    };
    match result {
        Ok(_) => Json(json!({"success":true,"status":status,"speaker":requested,"stream_layout":layout_name(fields.layout)})).into_response(),
        Err(solstone_core_speaker_resolve::owner_line_labels::OwnerLineLabelError::ReviewChanged) => stale_line_response(locale),
        Err(error) => line_refused(locale, &error),
    }
}

fn line_refused(
    locale: &str,
    error: &solstone_core_speaker_resolve::owner_line_labels::OwnerLineLabelError,
) -> Response {
    err(
        locale,
        error.reason_code(),
        "journal.window.speakers.attribution.attribution.response.that.change.couldn.t.be.applied",
        &error.render_in(locale),
        StatusCode::CONFLICT,
    )
}

/// The labels number the lines of one audio source, so a line of another
/// source has no row there to name.
fn wrong_source(
    segment: &std::path::Path,
    requested: &str,
) -> Option<solstone_core_speaker_resolve::owner_line_labels::OwnerLineLabelError> {
    use solstone_core_speaker_resolve::owner_line_labels::{OwnerLineLabelError, agreed_source};
    match agreed_source(segment) {
        Ok(labelled) if labelled == requested => None,
        Ok(labelled) => Some(OwnerLineLabelError::WrongSource {
            requested: requested.to_owned(),
            labelled,
        }),
        Err(error) => Some(error),
    }
}

fn stale_line_response(locale: &str) -> Response {
    err(
        locale,
        "owner_line_review_changed",
        "journal.window.speakers.owner.write.owner.voice.response.that.speaker.candidate.is.no.longer",
        &window_catalog::text(locale, "journal.window.chrome.reload.hint"),
        StatusCode::CONFLICT,
    )
}

pub(crate) async fn assign(
    Extension(root): Extension<Arc<JournalRoot>>,
    locale: Option<axum::Extension<ResponseLocale>>,
    request: Request,
) -> Response {
    let locale = window_catalog::response_locale(locale);
    let body = match request_json(locale, request).await {
        Ok(value) => value,
        Err(response) => return response,
    };
    let fields = match assign_fields(locale, &body) {
        Ok(fields) => fields,
        Err(response) => return response,
    };
    crate::speakers::run_blocking(move || {
        let segment = match lookup_mutation_segment(locale, &root.0, &fields) {
            Ok(path) => path,
            Err(response) => return response,
        };
        if body.get("teach_voice") != Some(&Value::Bool(true)) {
            return line_answer(locale, &root.0, segment, &fields, &body, "assigned");
        }
        let _trust = match solstone_core_entity::hold_entity_trust_lock(&root.0) {
            Ok(lock) => lock,
            Err(error) => return write_error(locale, error.to_string(), true),
        };
        if let Some(error) = wrong_source(&segment, &fields.source) {
            return line_refused(locale, &error);
        }
        let labels = match solstone_core_speaker_id::labels::read_labels_for_patch(&segment) {
            Ok(value) => value,
            Err(_) => return review_unavailable(locale),
        };
        if !labels_are_current(&segment, &fields.source) {
            return review_unavailable(locale);
        }
        let current = label(&labels, fields.sentence_id);
        if let Err(response) = entity_allowed(locale, &root.0, &fields.speaker) {
            return response;
        }
        if current.is_some_and(|row| {
            row.get("speaker").and_then(Value::as_str) == Some(fields.speaker.as_str())
                && row.get("method").and_then(Value::as_str) == Some("user_assigned")
        }) {
            let principal = admitted_owner(&root.0);
            let mut response = json!({"success":true,"status":"already_assigned"});
            if principal.as_deref() == Some(fields.speaker.as_str()) {
                response["owner_bootstrap_outcome"] = json!("not_attempted");
            }
            return Json(response).into_response();
        }
        if current
            .and_then(|row| row.get("speaker").and_then(Value::as_str))
            .is_some()
        {
            return err(
                locale,
                "speaker_attribution_state_invalid",
                "journal.window.speakers.attribution.attribution.response.that.change.couldn.t.be.applied",
                &window_catalog::text(
                    locale,
                    "journal.window.speakers.attribution.attribution.response.detail.pick.a.sentence.without.a.speaker",
                ),
                StatusCode::BAD_REQUEST,
            );
        }
        if !sentence_exists(&segment, &fields.source, fields.sentence_id) {
            return sentence_missing(
                locale,
                &window_catalog::text(
                    locale,
                    "journal.window.speakers.attribution.attribution.response.detail.pick.a.different.sentence.with.an",
                ),
            );
        }
        let embedding = match sentence_embedding(&segment, &fields.source, fields.sentence_id) {
            Some(value) => value,
            None => {
                return sentence_missing(
                    locale,
                    &window_catalog::text(
                        locale,
                        "journal.window.speakers.attribution.attribution.response.detail.pick.a.different.sentence.with.an",
                    ),
                );
            }
        };
        let voice = match contamination_allowed(locale, &root.0, &fields, &embedding) {
            Ok(voice) => voice,
            Err(response) => return response,
        };
        let old_method = current
            .and_then(|row| row.get("method").and_then(Value::as_str))
            .map(str::to_owned);
        if let Err(error) = keep_voice(&root.0, &fields, voice, embedding) {
            return write_error(locale, error, false);
        }
        if let Err(error) = patch(
            &segment,
            fields.sentence_id,
            &fields.speaker,
            "user_assigned",
            true,
        ) {
            return write_error(locale, error, true);
        }
        if let Err(error) = correction(
            &segment,
            fields.sentence_id,
            None,
            &fields.speaker,
            old_method.as_deref(),
        ) {
            return write_error(locale, error, true);
        }
        if let Err(error) = action(
            &root.0,
            "attribution_assign",
            json!({"day":fields.day,"stream_layout":layout_name(fields.layout),"stream":fields.stream,"segment_key":fields.segment_key,"source":fields.source,"sentence_id":fields.sentence_id,"speaker":fields.speaker,"voiceprint":voice.wire()}),
        ) {
            return write_error(locale, error, true);
        }
        drop(_trust);
        reresolve_segment(&root.0, &fields);
        let principal = admitted_owner(&root.0);
        let mut response = json!({"success":true,"status":"assigned","speaker":fields.speaker,"stream_layout":layout_name(fields.layout),"voiceprint":voice.wire()});
        if principal.as_deref() == Some(fields.speaker.as_str()) {
            owner_bootstrap_response(
                &mut response,
                crate::speakers_owner_write::bootstrap_owner_from_manual_tags(locale, &root.0),
            );
        }
        Json(response).into_response()
    })
    .await
}

pub(crate) async fn confirm(
    Extension(root): Extension<Arc<JournalRoot>>,
    locale: Option<axum::Extension<ResponseLocale>>,
    request: Request,
) -> Response {
    let locale = window_catalog::response_locale(locale);
    let body = match request_json(locale, request).await {
        Ok(value) => value,
        Err(response) => return response,
    };
    let fields = match common_fields(locale, &body, false) {
        Ok(fields) => fields,
        Err(response) => return response,
    };
    crate::speakers::run_blocking(move || {
        let segment = match lookup_mutation_segment(locale, &root.0, &fields) {
            Ok(path) => path,
            Err(response) => return response,
        };
        if body.get("teach_voice") != Some(&Value::Bool(true)) {
            return line_answer(locale, &root.0, segment, &fields, &body, "confirmed");
        }
        let _trust = match solstone_core_entity::hold_entity_trust_lock(&root.0) {
            Ok(lock) => lock,
            Err(error) => return write_error(locale, error.to_string(), true),
        };
        let labels = match labels(&segment, &fields.source) {
            Some(value) => value,
            None => return review_unavailable(locale),
        };
        let Some(current) = label(&labels, fields.sentence_id) else {
            return sentence_missing(
                locale,
                &window_catalog::text(
                    locale,
                    "journal.window.speakers.attribution.attribution.response.detail.sentence.not.found.in.labels",
                ),
            );
        };
        let Some(speaker) = current.get("speaker").and_then(Value::as_str) else {
            return err(
                locale,
                "speaker_attribution_state_invalid",
                "journal.window.speakers.attribution.attribution.response.that.change.couldn.t.be.applied",
                &window_catalog::text(
                    locale,
                    "journal.window.speakers.attribution.attribution.response.detail.sentence.has.no.speaker.assignment.yet",
                ),
                StatusCode::BAD_REQUEST,
            );
        };
        let speaker = speaker.to_owned();
        if let Err(response) = entity_allowed(locale, &root.0, &speaker) {
            return response;
        }
        if current.get("confidence").and_then(Value::as_str) == Some("high")
            && current.get("method").and_then(Value::as_str) == Some("user_confirmed")
        {
            return Json(json!({"success":true,"status":"already_confirmed","stream_layout":layout_name(fields.layout)})).into_response();
        }
        if current.get("confidence").and_then(Value::as_str) != Some("medium") {
            return err(
                locale,
                "speaker_attribution_state_invalid",
                "journal.window.speakers.attribution.attribution.response.that.change.couldn.t.be.applied",
                &window_catalog::text(
                    locale,
                    "journal.window.speakers.attribution.attribution.response.detail.attribution.is.not.medium.confidence",
                ),
                StatusCode::BAD_REQUEST,
            );
        }
        let embedding = match sentence_embedding(&segment, &fields.source, fields.sentence_id) {
            Some(value) => value,
            None => {
                return sentence_missing(
                    locale,
                    &window_catalog::text(
                        locale,
                        "journal.window.speakers.attribution.attribution.response.detail.sentence.embedding.not.found",
                    ),
                );
            }
        };
        let target = Fields {
            speaker,
            ..fields.clone()
        };
        let voice = match contamination_allowed(locale, &root.0, &target, &embedding) {
            Ok(voice) => voice,
            Err(response) => return response,
        };
        if let Err(error) = keep_voice(&root.0, &target, voice, embedding) {
            return write_error(locale, error, false);
        }
        let old_method = current.get("method").and_then(Value::as_str);
        if let Err(error) = patch(
            &segment,
            target.sentence_id,
            &target.speaker,
            "user_confirmed",
            false,
        ) {
            return write_error(locale, error, true);
        }
        if let Err(error) = correction(
            &segment,
            target.sentence_id,
            Some(&target.speaker),
            &target.speaker,
            old_method,
        ) {
            return write_error(locale, error, true);
        }
        if let Err(error) = action(
            &root.0,
            "attribution_confirm",
            json!({"day":target.day,"stream_layout":layout_name(target.layout),"stream":target.stream,"segment_key":target.segment_key,"source":target.source,"sentence_id":target.sentence_id,"speaker":target.speaker,"voiceprint":voice.wire()}),
        ) {
            return write_error(locale, error, true);
        }
        maybe_bootstrap_owner(locale, &root.0, &target.speaker);
        Json(json!({"success":true,"status":"confirmed","speaker":target.speaker,"stream_layout":layout_name(target.layout),"voiceprint":voice.wire()})).into_response()
    })
    .await
}

pub(crate) async fn correct(
    Extension(root): Extension<Arc<JournalRoot>>,
    locale: Option<axum::Extension<ResponseLocale>>,
    request: Request,
) -> Response {
    let locale = window_catalog::response_locale(locale);
    let body = match request_json(locale, request).await {
        Ok(value) => value,
        Err(response) => return response,
    };
    let fields = match common_fields(locale, &body, true) {
        Ok(fields) => fields,
        Err(response) => return response,
    };
    crate::speakers::run_blocking(move || {
        let segment = match lookup_mutation_segment(locale, &root.0, &fields) {
            Ok(path) => path,
            Err(response) => return response,
        };
        if body.get("teach_voice") != Some(&Value::Bool(true)) {
            return line_answer(locale, &root.0, segment, &fields, &body, "corrected");
        }
        let _trust = match solstone_core_entity::hold_entity_trust_lock(&root.0) {
            Ok(lock) => lock,
            Err(error) => return write_error(locale, error.to_string(), true),
        };
        if let Err(response) = entity_allowed(locale, &root.0, &fields.speaker) {
            return response;
        };
        let labels = match labels(&segment, &fields.source) {
            Some(value) => value,
            None => return review_unavailable(locale),
        };
        let Some(current) = label(&labels, fields.sentence_id) else {
            return sentence_missing(
                locale,
                &window_catalog::text(
                    locale,
                    "journal.window.speakers.attribution.attribution.response.detail.sentence.not.found.in.labels",
                ),
            );
        };
        let old_speaker = current
            .get("speaker")
            .and_then(Value::as_str)
            .map(str::to_owned);
        let old_method = current
            .get("method")
            .and_then(Value::as_str)
            .map(str::to_owned);
        if old_speaker.as_deref() == Some(fields.speaker.as_str()) {
            return Json(json!({"success":true,"status":"already_correct","stream_layout":layout_name(fields.layout)})).into_response();
        }
        let embedding = match sentence_embedding(&segment, &fields.source, fields.sentence_id) {
            Some(value) => value,
            None => {
                return sentence_missing(
                    locale,
                    &window_catalog::text(
                        locale,
                        "journal.window.speakers.attribution.attribution.response.detail.sentence.embedding.not.found",
                    ),
                );
            }
        };
        let voice = match contamination_allowed(locale, &root.0, &fields, &embedding) {
            Ok(voice) => voice,
            Err(response) => return response,
        };
        let removal = if let Some(old) = old_speaker.as_deref() {
            let key = json!({
                "day": fields.day,
                "stream_layout": layout_name(fields.layout),
                "stream": fields.stream,
                "segment_key": fields.segment_key,
                "source": fields.source,
                "sentence_id": fields.sentence_id,
            });
            let rendered_key = format!(
                "{}/{}/{}#{}",
                fields.day, fields.segment_key, fields.source, fields.sentence_id
            );
            match solstone_core_speaker_resolve::direct_voiceprints::remove_voiceprint(
                &root.0,
                old,
                key,
                &encoder(),
            ) {
                Ok(report) => json!({
                    "outcome": if report.removed_count == 0 { "not_found" } else if report.file_removed { "unlinked" } else { "removed" },
                    "entity_id": old,
                    "keys_removed": if report.removed_count == 0 { Vec::new() } else { vec![rendered_key] },
                    "file_deleted": report.file_removed,
                    "path": format!("entities/{old}/voiceprints.npz"),
                }),
                Err(error) => return write_error(locale, error.to_string(), false),
            }
        } else {
            json!({"outcome":"not_found","entity_id":"","keys_removed":[],"file_deleted":false,"path":Value::Null})
        };
        if let Err(error) = keep_voice(&root.0, &fields, voice, embedding) {
            return write_error(locale, error, false);
        }
        if let Err(error) = patch(
            &segment,
            fields.sentence_id,
            &fields.speaker,
            "user_corrected",
            false,
        ) {
            return write_error(locale, error, true);
        }
        if let Err(error) = correction(
            &segment,
            fields.sentence_id,
            old_speaker.as_deref(),
            &fields.speaker,
            old_method.as_deref(),
        ) {
            return write_error(locale, error, true);
        }
        if let Err(error) = action(
            &root.0,
            "attribution_correct",
            json!({"day":fields.day,"stream_layout":layout_name(fields.layout),"stream":fields.stream,"segment_key":fields.segment_key,"source":fields.source,"sentence_id":fields.sentence_id,"old_speaker":old_speaker,"new_speaker":fields.speaker,"voiceprint_removal":removal,"voiceprint":voice.wire()}),
        ) {
            return write_error(locale, error, true);
        }
        drop(_trust);
        reresolve_segment(&root.0, &fields);
        maybe_bootstrap_owner(locale, &root.0, &fields.speaker);
        // A withheld line taught the new speaker's voice nothing, so there is
        // nothing to carry to other lines; asking would re-resolve every segment.
        let propagation_offer = match voice {
            VoiceRow::Teach => propagation_offer(&root.0, old_speaker.as_deref(), &fields.speaker),
            VoiceRow::WithheldOwnerVoice => json!({
                "available":false,
                "reason":"voice_not_taught",
                "statement_count":0,
                "segment_count":0,
            }),
        };
        Json(json!({"success":true,"status":"corrected","old_speaker":old_speaker,"new_speaker":fields.speaker,"stream_layout":layout_name(fields.layout),"voiceprint_removal":removal,"voiceprint":voice.wire(),"propagation_offer":propagation_offer})).into_response()
    })
    .await
}

fn propagation_offer(
    root: &std::path::Path,
    old_speaker: Option<&str>,
    new_speaker: &str,
) -> Value {
    let Some(old_speaker) = old_speaker else {
        return json!({
            "available":false,
            "reason":"no_old_speaker",
            "statement_count":0,
            "segment_count":0,
        });
    };
    let result = match propagate_speaker_correction(root, old_speaker, new_speaker, false) {
        Ok(result) => result,
        Err(PropagationError::OwnerIdentityInvalid) => {
            return json!({
                "available":false,
                "reason":OWNER_IDENTITY_INVALID_REASON,
                "statement_count":0,
                "segment_count":0,
            });
        }
        Err(PropagationError::Failed(_)) => {
            return json!({
                "available":false,
                "reason":"preview_failed",
                "statement_count":0,
                "segment_count":0,
            });
        }
    };
    let statement_count = result["statement_count"].as_u64().unwrap_or(0);
    let segment_count = result["segment_count"].as_u64().unwrap_or(0);
    if statement_count == 0 {
        return json!({
            "available":false,
            "reason":"no_changes",
            "statement_count":0,
            "segment_count":0,
        });
    }
    json!({
        "available":true,
        "statement_count":statement_count,
        "segment_count":segment_count,
        "route":"/app/speakers/api/propagate-correction",
        "request":{"old_speaker":old_speaker,"new_speaker":new_speaker,"commit":false},
    })
}

fn maybe_bootstrap_owner(locale: &str, root: &std::path::Path, speaker: &str) {
    if admitted_owner(root).as_deref() == Some(speaker) {
        let _ = crate::speakers_owner_write::bootstrap_owner_from_manual_tags(locale, root);
    }
}

fn admitted_owner(root: &std::path::Path) -> Option<String> {
    match admitted_owner_id(root) {
        OwnerAdmission::Admitted(id) => Some(id),
        OwnerAdmission::Invalid => None,
    }
}

fn owner_bootstrap_response(response: &mut Value, result: Result<Value, String>) {
    let fields = match result {
        Ok(value)
            if value["status"] == "confirmed"
                && value.get("principal_id").is_some()
                && value.get("next_step").is_none() =>
        {
            json!({"owner_bootstrap_outcome":"built","owner_voice_relabel":value["relabel"]})
        }
        Ok(value) if value["status"] == "confirmed" && value["next_step"] == "rebuild_owner" => {
            json!({"owner_bootstrap_outcome":"already_built"})
        }
        Ok(value) if value["reason"] == "too_few_stmts" => {
            json!({"owner_bootstrap_outcome":"too_few"})
        }
        Ok(value) if value["status"] == "low_quality" => {
            let mut fields = json!({"owner_bootstrap_outcome":"refused"});
            if let Some(guidance) = value.get("guidance").and_then(Value::as_str) {
                fields["owner_bootstrap_guidance"] = json!(guidance);
            }
            fields
        }
        Ok(value) if value["error_kind"] == "voiceprint_busy" => {
            json!({"owner_bootstrap_outcome":"busy"})
        }
        Ok(value) if value["reason_code"] == "speaker_owner_identity_invalid" => {
            json!({"owner_bootstrap_outcome":"identity_invalid","owner_bootstrap_reason_code":"speaker_owner_identity_invalid"})
        }
        _ => json!({"owner_bootstrap_outcome":"failed"}),
    };
    response
        .as_object_mut()
        .expect("attribution response is an object")
        .extend(
            fields
                .as_object()
                .expect("bootstrap fields are an object")
                .clone(),
        );
}

/// Native propagation keeps the existing resolver and accumulation primitive; the full
/// segment-reprocessing policy is deliberately kept here rather than reopening the Python path.
pub(crate) async fn propagate(
    Extension(root): Extension<Arc<JournalRoot>>,
    locale: Option<axum::Extension<ResponseLocale>>,
    request: Request,
) -> Response {
    let locale = window_catalog::response_locale(locale);
    let body = match request_json(locale, request).await {
        Ok(value) => value,
        Err(response) => return response,
    };
    let Some(old_speaker) = body
        .get("old_speaker")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
    else {
        return required(
            locale,
            &window_catalog::text(
                locale,
                "journal.window.speakers.attribution.attribution.response.detail.missing.required.fields",
            ),
        );
    };
    let Some(new_speaker) = body
        .get("new_speaker")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
    else {
        return required(
            locale,
            &window_catalog::text(
                locale,
                "journal.window.speakers.attribution.attribution.response.detail.missing.required.fields",
            ),
        );
    };
    if old_speaker == new_speaker {
        return err(
            locale,
            "invalid_request_value",
            "journal.window.speakers.attribution.attribution.response.one.of.those.values.couldn.t",
            &window_catalog::text(
                locale,
                "journal.window.speakers.attribution.attribution.response.detail.choose.two.different.speakers",
            ),
            StatusCode::BAD_REQUEST,
        );
    }
    let commit = body.get("commit").and_then(Value::as_bool).unwrap_or(false);
    crate::speakers::run_blocking(move || {
        if let Err(response) = entity_allowed(locale, &root.0, &new_speaker) {
            return response;
        }
        let trust = if commit {
            match solstone_core_entity::hold_entity_trust_lock(&root.0) {
                Ok(lock) => Some(lock),
                Err(error) => return write_error(locale, error.to_string(), true),
            }
        } else {
            None
        };
        if admitted_owner(&root.0).is_none() {
            return owner_refusal(
                locale,
                OWNER_IDENTITY_INVALID,
                &window_catalog::text(
                    locale,
                    "journal.window.speakers.error.configured.owner.identity.is.not.admitted",
                ),
            );
        }
        let result = match propagate_speaker_correction(&root.0, &old_speaker, &new_speaker, commit)
        {
            Ok(result) => result,
            Err(PropagationError::OwnerIdentityInvalid) => {
                return owner_refusal(
                    locale,
                    OWNER_IDENTITY_INVALID,
                    &window_catalog::text(
                        locale,
                        "journal.window.speakers.error.configured.owner.identity.is.not.admitted",
                    ),
                );
            }
            Err(PropagationError::Failed(error)) => return write_error(locale, error, true),
        };
        let statement_count = result["statement_count"].as_u64().unwrap_or(0);
        if commit
            && statement_count > 0
            && let Err(error) = action(
                &root.0,
                "attribution_propagate_correction",
                json!({"old_speaker":old_speaker,"new_speaker":new_speaker,"statement_count":statement_count,"segment_count":result["segment_count"]}),
            )
        {
            return write_error(locale, error, true);
        }
        drop(trust);
        if commit {
            ask_after_propagation(&root.0, &result);
        }
        Json(result).into_response()
    })
    .await
}

/// After a committed propagation, the recent activities over the segments
/// whose labels changed are asked to think again. A failure is logged and
/// leaves the propagation standing.
fn ask_after_propagation(root: &std::path::Path, result: &Value) {
    let changed = result["segments"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|segment| segment["status"] == "changed")
        .filter_map(|segment| {
            Some(
                solstone_core_speaker_resolve::activity_reresolution::ChangedSegment {
                    day: segment["day"].as_str()?.to_owned(),
                    stream: segment["stream"].as_str()?.to_owned(),
                    segment_key: segment["segment_key"].as_str()?.to_owned(),
                },
            )
        })
        .collect::<Vec<_>>();
    solstone_core_speaker_resolve::activity_reresolution::ask_after_relabel(root, &changed, None);
}

enum PropagationError {
    OwnerIdentityInvalid,
    Failed(String),
}

fn propagate_speaker_correction(
    root: &std::path::Path,
    old_speaker: &str,
    new_speaker: &str,
    commit: bool,
) -> Result<Value, PropagationError> {
    struct PreflightTarget {
        segment: solstone_core_speaker_resolve::segment_catalog::CatalogedSegment,
        current: Vec<Value>,
    }

    struct Target {
        segment: solstone_core_speaker_resolve::segment_catalog::CatalogedSegment,
        current: Vec<Value>,
        outcome: solstone_core_speaker_resolve::resolve::ResolveOutcome,
    }

    let catalog = {
        test_hooks::wait_if_hold_propagate();
        catalog_journal(root).map_err(|error| PropagationError::Failed(error.to_string()))?
    };
    let mut preflight_targets = Vec::new();
    for segment in catalog {
        let labels_path = segment.path.join("talents/speaker_labels.json");
        let bytes = match fs::read(&labels_path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => {
                return Err(PropagationError::Failed(format!(
                    "failed to read {}: {error}",
                    labels_path.display()
                )));
            }
        };
        let value: Value = serde_json::from_slice(&bytes).map_err(|error| {
            PropagationError::Failed(format!("invalid labels {}: {error}", labels_path.display()))
        })?;
        let current = value
            .get("labels")
            .and_then(Value::as_array)
            .cloned()
            .ok_or_else(|| {
                PropagationError::Failed(format!(
                    "invalid labels {}: labels must be an array",
                    labels_path.display()
                ))
            })?;
        let (source, _) = solstone_core_transcripts::speaker_label_source(&segment.path);
        if !solstone_core_transcripts::label_source_matches(
            &value,
            source.as_deref(),
            &segment.path,
        ) {
            continue;
        }
        // The selection can include a historical ID to repair. Displayed changes
        // below carry a factual speaker and a tentative candidate independently.
        if !current.iter().any(|label| {
            ["speaker", "candidate"]
                .iter()
                .filter_map(|key| label.get(*key)?.as_str())
                .any(|id| id == old_speaker || id == new_speaker)
        }) {
            continue;
        }
        preflight_targets.push(PreflightTarget { segment, current });
    }

    let mut targets = Vec::with_capacity(preflight_targets.len());
    for PreflightTarget { segment, current } in preflight_targets {
        let outcome = solstone_core_speaker_resolve::resolve::resolve(
            root,
            &segment.day,
            &segment.stream,
            &segment.name,
            segment.layout,
            true,
            Timestamp::now().as_millisecond(),
        )
        .map_err(|error| PropagationError::Failed(error.to_string()))?;
        match &outcome {
            solstone_core_speaker_resolve::resolve::ResolveOutcome::IdentityInvalid => {
                return Err(PropagationError::OwnerIdentityInvalid);
            }
            solstone_core_speaker_resolve::resolve::ResolveOutcome::NoOwnerCentroid if commit => {
                return Err(PropagationError::Failed(
                    "owner centroid unavailable".to_owned(),
                ));
            }
            solstone_core_speaker_resolve::resolve::ResolveOutcome::SegmentMissing if commit => {
                return Err(PropagationError::Failed(
                    "speaker propagation segment disappeared".to_owned(),
                ));
            }
            solstone_core_speaker_resolve::resolve::ResolveOutcome::Resolved(_)
            | solstone_core_speaker_resolve::resolve::ResolveOutcome::Empty { .. }
            | solstone_core_speaker_resolve::resolve::ResolveOutcome::RetiredVoiceModel {
                ..
            }
            | solstone_core_speaker_resolve::resolve::ResolveOutcome::NoOwnerCentroid
            | solstone_core_speaker_resolve::resolve::ResolveOutcome::SegmentMissing => {}
        }
        targets.push(Target {
            segment,
            current,
            outcome,
        });
    }

    let mut results = Vec::new();
    let mut changes = Vec::new();
    let mut errors = Vec::new();
    for Target {
        segment,
        current,
        outcome,
    } in targets
    {
        match outcome {
            solstone_core_speaker_resolve::resolve::ResolveOutcome::Resolved(output) => {
                let updated = crate::speakers_cli_maintenance::labels(&output);
                let segment_changes = propagation_changes(
                    &current,
                    &updated,
                    &segment.day,
                    segment.layout,
                    &segment.stream,
                    &segment.name,
                    output.source.as_deref(),
                );
                let accumulated = if commit && !segment_changes.is_empty() {
                    let metadata = crate::speakers_cli_maintenance::metadata(&output);
                    solstone_core_speaker_id::labels::write_full_labels(
                        &segment.path,
                        updated,
                        &metadata,
                    )
                    .map_err(|error| PropagationError::Failed(error.to_string()))?;
                    crate::speakers_cli_maintenance::accumulate(
                        root,
                        &segment.path,
                        &segment.day,
                        segment.layout,
                        &segment.stream,
                        &segment.name,
                        &output,
                        Timestamp::now().as_millisecond(),
                    )
                    .map_err(|error| PropagationError::Failed(error.to_string()))?
                } else {
                    json!({})
                };
                let changed_count = segment_changes.len();
                changes.extend(segment_changes.clone());
                results.push(json!({
                    "status": if changed_count > 0 { "changed" } else { "unchanged" },
                    "day":segment.day,
                    "stream_layout":layout_name(segment.layout),
                    "stream":segment.stream,
                    "segment_key":segment.name,
                    "source":output.source,
                    "changes":segment_changes,
                    "changed_count":changed_count,
                    "accumulated":accumulated,
                    "error":Value::Null,
                }));
            }
            solstone_core_speaker_resolve::resolve::ResolveOutcome::SegmentMissing => {
                results.push(json!({"status":"skipped","day":segment.day,"stream_layout":layout_name(segment.layout),"stream":segment.stream,"segment_key":segment.name,"source":Value::Null,"changes":[],"changed_count":0,"accumulated":{},"error":Value::Null,"skip_reason":"segment_missing"}));
            }
            solstone_core_speaker_resolve::resolve::ResolveOutcome::Empty { source } => {
                results.push(json!({"status":"skipped","day":segment.day,"stream_layout":layout_name(segment.layout),"stream":segment.stream,"segment_key":segment.name,"source":source,"changes":[],"changed_count":0,"accumulated":{},"error":Value::Null,"skip_reason":"no_embeddings"}));
            }
            solstone_core_speaker_resolve::resolve::ResolveOutcome::RetiredVoiceModel {
                source,
            } => {
                results.push(json!({"status":"skipped","day":segment.day,"stream_layout":layout_name(segment.layout),"stream":segment.stream,"segment_key":segment.name,"source":source,"changes":[],"changed_count":0,"accumulated":{},"error":Value::Null,"skip_reason":solstone_core_speaker_resolve::resolve::RETIRED_VOICE_MODEL_REASON}));
            }
            solstone_core_speaker_resolve::resolve::ResolveOutcome::IdentityInvalid => {
                return Err(PropagationError::OwnerIdentityInvalid);
            }
            solstone_core_speaker_resolve::resolve::ResolveOutcome::NoOwnerCentroid => {
                let error = "owner centroid unavailable".to_owned();
                errors.push(format!(
                    "{}/{}/{}: {error}",
                    segment.day, segment.stream, segment.name
                ));
                results.push(json!({"status":"error","day":segment.day,"stream_layout":layout_name(segment.layout),"stream":segment.stream,"segment_key":segment.name,"source":Value::Null,"changes":[],"changed_count":0,"accumulated":{},"error":error}));
            }
        }
    }
    let statement_count = changes.len();
    let segment_count = changes
        .iter()
        .filter_map(|change| {
            Some((
                change.get("day")?.as_str()?,
                change.get("stream_layout")?.as_str()?,
                change.get("stream")?.as_str()?,
                change.get("segment_key")?.as_str()?,
            ))
        })
        .collect::<std::collections::BTreeSet<_>>()
        .len();
    Ok(json!({
        "status":if commit { "applied" } else { "preview" },
        "commit":commit,
        "old_speaker":old_speaker,
        "new_speaker":new_speaker,
        "segments_scanned":results.len(),
        "segments_considered":results.len(),
        "segment_count":segment_count,
        "statement_count":statement_count,
        "changes":changes,
        "segments":results,
        "errors":errors,
    }))
}

fn propagation_changes(
    current: &[Value],
    updated: &[Value],
    day: &str,
    layout: SegmentLayout,
    stream: &str,
    segment_key: &str,
    source: Option<&str>,
) -> Vec<Value> {
    let current = labels_by_sentence(current);
    let updated = labels_by_sentence(updated);
    current
        .keys()
        .chain(updated.keys())
        .copied()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .filter_map(|sentence_id| {
            let before = current.get(&sentence_id);
            let after = updated.get(&sentence_id);
            let (from_speaker, from_candidate, from_method, from_confidence) = label_fields(before.copied());
            // A line the owner named by hand keeps that name when the change
            // is written, so it is not a change.
            if from_method.is_some_and(|method| method.starts_with("user_")) {
                return None;
            }
            let (to_speaker, to_candidate, to_method, to_confidence) = label_fields(after.copied());
            ((from_speaker, from_candidate, from_method, from_confidence) != (to_speaker, to_candidate, to_method, to_confidence))
                .then(|| {
                    json!({
                        "day":day,
                        "stream_layout":if layout == SegmentLayout::Direct { "direct" } else { "named" },
                        "stream":stream,
                        "segment_key":segment_key,
                        "source":source,
                        "sentence_id":sentence_id,
                        "from_speaker":from_speaker,
                        "from_candidate":from_candidate,
                        "to_candidate":to_candidate,
                        "to_speaker":to_speaker,
                        "from_method":from_method,
                        "to_method":to_method,
                        "from_confidence":from_confidence,
                        "to_confidence":to_confidence,
                    })
                })
        })
        .collect()
}

fn labels_by_sentence(labels: &[Value]) -> BTreeMap<i64, &Value> {
    labels
        .iter()
        .filter_map(|label| {
            label
                .get("sentence_id")
                .and_then(Value::as_i64)
                .map(|sentence_id| (sentence_id, label))
        })
        .collect()
}

fn label_fields(label: Option<&Value>) -> (Option<&str>, Option<&str>, Option<&str>, Option<&str>) {
    label.map_or((None, None, None, None), |label| {
        (
            solstone_core_speaker_id::attribution::matched_speaker(label),
            solstone_core_speaker_id::attribution::candidate_speaker(label),
            label.get("method").and_then(Value::as_str),
            label.get("confidence").and_then(Value::as_str),
        )
    })
}

/// After the owner changes a speaker, the people already derived from that
/// segment follow the change. Run with the entity lock released; a failure is
/// logged and leaves the change itself standing.
fn reresolve_segment(root: &std::path::Path, fields: &Fields) {
    let changed = [
        solstone_core_speaker_resolve::activity_reresolution::ChangedSegment {
            day: fields.day.clone(),
            stream: fields.stream.clone(),
            segment_key: fields.segment_key.clone(),
        },
    ];
    if let Err(error) =
        solstone_core_speaker_resolve::activity_reresolution::reresolve_changed_segments(
            root,
            &changed,
            std::slice::from_ref(&fields.speaker),
        )
    {
        log::warn!("speaker change: derived people not re-resolved: {error}");
    }
}

#[derive(Clone)]
struct Fields {
    day: String,
    layout: SegmentLayout,
    stream: String,
    segment_key: String,
    source: String,
    sentence_id: i64,
    speaker: String,
}

#[allow(clippy::result_large_err)]
fn assign_fields(locale: &str, value: &Value) -> Result<Fields, Response> {
    let object = value.as_object().ok_or_else(|| missing_body(locale))?;
    let day = object
        .get("day")
        .ok_or_else(|| required(locale, &window_catalog::text(locale, "journal.window.speakers.attribution.attribution.response.detail.missing.required.fields")))?;
    let stream = object
        .get("stream")
        .ok_or_else(|| required(locale, &window_catalog::text(locale, "journal.window.speakers.attribution.attribution.response.detail.missing.required.fields")))?;
    let segment_key = object
        .get("segment_key")
        .ok_or_else(|| required(locale, &window_catalog::text(locale, "journal.window.speakers.attribution.attribution.response.detail.missing.required.fields")))?;
    let source = object
        .get("source")
        .ok_or_else(|| required(locale, &window_catalog::text(locale, "journal.window.speakers.attribution.attribution.response.detail.missing.required.fields")))?;
    let sentence_id = object
        .get("sentence_id")
        .and_then(Value::as_i64)
        .ok_or_else(|| required(locale, &window_catalog::text(locale, "journal.window.speakers.attribution.attribution.response.detail.missing.required.fields")))?;
    let speaker = object
        .get("speaker")
        .map(ToString::to_string)
        .map(|value| value.trim_matches('"').to_owned())
        .filter(|value| !value.is_empty())
        .ok_or_else(|| required(locale, &window_catalog::text(locale, "journal.window.speakers.attribution.attribution.response.detail.missing.required.fields")))?;
    let Some(day) = day.as_str() else {
        return Err(invalid_day(
            locale,
            &window_catalog::text(
                locale,
                "journal.window.speakers.attribution.attribution.response.detail.use.a.valid.day.stream.and",
            ),
        ));
    };
    let Some(segment_key) = segment_key.as_str() else {
        return Err(invalid_segment_or_stream(
            locale,
            &window_catalog::text(
                locale,
                "journal.window.speakers.attribution.attribution.response.detail.use.a.valid.day.stream.and",
            ),
        ));
    };
    let Some(stream) = stream.as_str() else {
        return Err(invalid_segment_or_stream(
            locale,
            &window_catalog::text(
                locale,
                "journal.window.speakers.attribution.attribution.response.detail.use.a.valid.day.stream.and",
            ),
        ));
    };
    let Some(source) = source.as_str() else {
        return Err(err(
            locale,
            "internal_error",
            "journal.window.speakers.attribution.attribution.response.that.request.didn.t.finish",
            &window_catalog::text(
                locale,
                "journal.window.speakers.attribution.attribution.response.detail.source.was.not.a.string",
            ),
            StatusCode::INTERNAL_SERVER_ERROR,
        ));
    };
    if !is_safe_source_component(source) {
        return Err(invalid_source(locale));
    }
    if !valid_day(day) {
        return Err(invalid_day(
            locale,
            &window_catalog::text(
                locale,
                "journal.window.speakers.attribution.attribution.response.detail.use.a.valid.day.stream.and",
            ),
        ));
    }
    if stream != DEFAULT_STREAM && !valid_stream(stream) {
        return Err(invalid_segment_or_stream(
            locale,
            &window_catalog::text(
                locale,
                "journal.window.speakers.attribution.attribution.response.detail.use.a.valid.day.stream.and",
            ),
        ));
    }
    let layout =
        decode_required_stream_layout_value(object.get("stream_layout")).map_err(|_| {
            invalid_segment_or_stream(locale, &window_catalog::text(locale, "journal.window.speakers.attribution.attribution.response.detail.use.a.valid.day.stream.and"))
        })?;
    Ok(Fields {
        day: day.to_owned(),
        layout,
        stream: stream.to_owned(),
        segment_key: segment_key.to_owned(),
        source: source.to_owned(),
        sentence_id,
        speaker,
    })
}
#[allow(clippy::result_large_err)]
fn common_fields(locale: &str, value: &Value, correction: bool) -> Result<Fields, Response> {
    let object = value.as_object().ok_or_else(|| missing_body(locale))?;
    let day = object
        .get("day")
        .cloned()
        .ok_or_else(|| required(locale, &window_catalog::text(locale, "journal.window.speakers.attribution.attribution.response.detail.missing.required.fields")))?;
    let stream = object
        .get("stream")
        .cloned()
        .ok_or_else(|| required(locale, &window_catalog::text(locale, "journal.window.speakers.attribution.attribution.response.detail.missing.required.fields")))?;
    let segment_key = object
        .get("segment_key")
        .cloned()
        .ok_or_else(|| required(locale, &window_catalog::text(locale, "journal.window.speakers.attribution.attribution.response.detail.missing.required.fields")))?;
    let source = object
        .get("source")
        .cloned()
        .ok_or_else(|| required(locale, &window_catalog::text(locale, "journal.window.speakers.attribution.attribution.response.detail.missing.required.fields")))?;
    let sentence_id = object
        .get("sentence_id")
        .and_then(Value::as_i64)
        .ok_or_else(|| required(locale, &window_catalog::text(locale, "journal.window.speakers.attribution.attribution.response.detail.missing.required.fields")))?;
    // Python's confirm/correct regex calls on non-strings raise; retain the 500 class rather than
    // converting those malformed values into a normal validation refusal.
    let (Some(day), Some(stream), Some(segment_key), Some(source)) = (
        day.as_str(),
        stream.as_str(),
        segment_key.as_str(),
        source.as_str(),
    ) else {
        return Err(err(
            locale,
            "internal_error",
            "journal.window.speakers.attribution.attribution.response.that.request.didn.t.finish",
            &window_catalog::text(
                locale,
                "journal.window.speakers.attribution.attribution.response.detail.regex.input.was.not.a.string",
            ),
            StatusCode::INTERNAL_SERVER_ERROR,
        ));
    };
    if !is_safe_source_component(source) {
        return Err(invalid_source(locale));
    }
    if !valid_day(day) {
        return Err(invalid_day(
            locale,
            &window_catalog::text(
                locale,
                "journal.window.speakers.attribution.attribution.response.detail.invalid.day.format",
            ),
        ));
    }
    if stream != DEFAULT_STREAM && !valid_stream(stream) {
        return Err(invalid_segment_or_stream(
            locale,
            &window_catalog::text(
                locale,
                "journal.window.speakers.attribution.attribution.response.detail.invalid.stream",
            ),
        ));
    }
    let layout = decode_required_stream_layout_value(object.get("stream_layout"))
        .map_err(|_| invalid_segment_or_stream(locale, &window_catalog::text(locale, "journal.window.speakers.attribution.attribution.response.detail.invalid.stream.layout")))?;
    let speaker = if correction {
        object
            .get("new_speaker")
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
            .ok_or_else(|| required(locale, &window_catalog::text(locale, "journal.window.speakers.attribution.attribution.response.detail.missing.required.fields")))?
            .to_owned()
    } else {
        String::new()
    };
    Ok(Fields {
        day: day.to_owned(),
        layout,
        stream: stream.to_owned(),
        segment_key: segment_key.to_owned(),
        source: source.to_owned(),
        sentence_id,
        speaker,
    })
}

/// Whether a hand label's line also joins the person's voice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum VoiceRow {
    Teach,
    /// The line sounds like the owner's saved voice. The owner's label stands,
    /// but the line never shapes another person's voice.
    WithheldOwnerVoice,
}

impl VoiceRow {
    fn wire(self) -> &'static str {
        match self {
            Self::Teach => "added",
            Self::WithheldOwnerVoice => "withheld_owner_voice",
        }
    }
}

/// The owner-contamination gate for a hand label. A line that sounds like
/// the owner's saved voice keeps the owner's label but is withheld from the
/// person's voice; an indeterminate screen still refuses.
#[allow(clippy::result_large_err)]
fn contamination_allowed(
    locale: &str,
    root: &std::path::Path,
    fields: &Fields,
    embedding: &[f32],
) -> Result<VoiceRow, Response> {
    let owner = admitted_owner(root);
    if owner.as_deref() == Some(fields.speaker.as_str()) {
        return Ok(VoiceRow::Teach);
    }
    if normalize_embedding(embedding).is_none() {
        return Err(sentence_missing(
            locale,
            &window_catalog::text(
                locale,
                "journal.window.speakers.attribution.attribution.response.detail.sentence.embedding.not.found",
            ),
        ));
    }
    let probe = ContaminationProbe {
        day: fields.day.clone(),
        stream_layout: Some(fields.layout),
        stream: fields.stream.clone(),
        segment_key: fields.segment_key.clone(),
        source: fields.source.clone(),
        sentence_id: fields.sentence_id,
    };
    match screen_owner_contamination(root, &probe, &encoder()) {
        Ok(ContaminationScreen::Clear { .. }) => Ok(VoiceRow::Teach),
        Ok(ContaminationScreen::Contaminated { .. }) => Ok(VoiceRow::WithheldOwnerVoice),
        Ok(ContaminationScreen::Indeterminate { reason }) => {
            match classify_indeterminate(locale, &reason) {
                Ok(class) => Err(owner_refusal(locale, class, &reason)),
                Err(response) => Err(response),
            }
        }
        Err(error) => Err(owner_refusal(locale, OWNER_DAMAGED, &error.to_string())),
    }
}

#[allow(clippy::result_large_err)]
fn classify_indeterminate(
    locale: &str,
    reason: &str,
) -> Result<(&'static str, &'static str, StatusCode), Response> {
    if reason == "speaker_owner_identity_invalid" {
        return Ok(OWNER_IDENTITY_INVALID);
    }
    if let Some(tier_reason) = OwnerTierReason::ALL
        .iter()
        .copied()
        .find(|tier_reason| tier_reason.wire_str() == reason)
    {
        return Ok(classify_owner_tier(tier_reason));
    }
    match reason {
        // The sentence lookup and normalization checks run before the screen, so these
        // responses should be unreachable unless the sidecar changed underneath us.
        "probe_not_found" | "probe_zero_norm" => Ok(OWNER_DAMAGED),
        _ => Err(err(
            locale,
            "internal_error",
            "journal.window.speakers.attribution.attribution.response.that.request.didn.t.finish",
            &strings(
                locale,
                "journal.window.speakers.attribution.attribution.response.detail.unknown.owner.contamination.reason.reason",
                [("reason", reason)],
            ),
            StatusCode::INTERNAL_SERVER_ERROR,
        )),
    }
}

fn classify_owner_tier(reason: OwnerTierReason) -> (&'static str, &'static str, StatusCode) {
    match reason {
        OwnerTierReason::ConfirmedAbsent
        | OwnerTierReason::VoiceprintsAbsent
        | OwnerTierReason::BelowRowFloor
        | OwnerTierReason::BelowEmbeddingFloor => OWNER_NOT_ENOUGH,
        OwnerTierReason::ConfirmedUnreadable
        | OwnerTierReason::ConfirmedIncomplete
        | OwnerTierReason::ConfirmedZeroNorm
        | OwnerTierReason::VoiceprintsUnreadable
        | OwnerTierReason::ProvisionalZeroNorm => OWNER_DAMAGED,
    }
}

/// `Teach` writes the line into the person's voice. A withheld line is also
/// taken out of it: the hand label is what lets an owner-like row count in
/// that voice, so an earlier row of the same line must not stay behind.
fn keep_voice(
    root: &std::path::Path,
    fields: &Fields,
    voice: VoiceRow,
    embedding: Vec<f32>,
) -> Result<(), String> {
    match voice {
        VoiceRow::Teach => write_voiceprint(root, fields, embedding),
        VoiceRow::WithheldOwnerVoice => {
            solstone_core_speaker_resolve::direct_voiceprints::remove_voiceprint(
                root,
                &fields.speaker,
                json!({"day":fields.day,"stream_layout":layout_name(fields.layout),"stream":fields.stream,"segment_key":fields.segment_key,"source":fields.source,"sentence_id":fields.sentence_id}),
                &encoder(),
            )
            .map(|_| ())
            .map_err(|error| error.to_string())
        }
    }
}

fn write_voiceprint(
    root: &std::path::Path,
    fields: &Fields,
    embedding: Vec<f32>,
) -> Result<(), String> {
    solstone_core_speaker_resolve::direct_voiceprints::write_voiceprint(root, &fields.speaker, embedding, json!({"day":fields.day,"stream_layout":layout_name(fields.layout),"stream":fields.stream,"segment_key":fields.segment_key,"source":fields.source,"sentence_id":fields.sentence_id}), &encoder()).map_err(|error| error.to_string())
}
fn patch(
    segment: &std::path::Path,
    sentence_id: i64,
    speaker: &str,
    method: &str,
    allow_insert: bool,
) -> Result<(), String> {
    let mut patch = Map::new();
    patch.insert("speaker".to_owned(), json!(speaker));
    patch.insert("confidence".to_owned(), json!("high"));
    patch.insert("method".to_owned(), json!(method));
    solstone_core_speaker_id::labels::patch_labels(segment, &[(sentence_id, patch)], allow_insert)
        .map_err(|error| error.to_string())
}
fn correction(
    segment: &std::path::Path,
    sentence_id: i64,
    original_speaker: Option<&str>,
    corrected_speaker: &str,
    original_method: Option<&str>,
) -> Result<(), String> {
    solstone_core_speaker_id::corrections::append_correction(segment, json!({"sentence_id":sentence_id,"original_speaker":original_speaker,"corrected_speaker":corrected_speaker,"original_method":original_method,"timestamp":Timestamp::now().as_millisecond()}).as_object().expect("correction is object").clone()).map_err(|error| error.to_string())
}
#[allow(clippy::result_large_err)]
pub(crate) fn entity_allowed(
    locale: &str,
    root: &std::path::Path,
    speaker: &str,
) -> Result<(), Response> {
    let entity = solstone_core_entity::load_all_journal_entities(root)
        .ok()
        .into_iter()
        .flatten()
        .find(|entity| entity.id == speaker);
    match entity {
        Some(entity) if entity.is_blocked() => Err(err(
            locale,
            "entity_blocked",
            "journal.window.speakers.attribution.attribution.response.that.speaker.couldn.t.be.used",
            &strings(
                locale,
                "journal.window.speakers.attribution.attribution.response.detail.entity.speaker.is.hidden",
                [("speaker", speaker)],
            ),
            StatusCode::BAD_REQUEST,
        )),
        Some(entity) if !solstone_core_entity::is_admissible_person(&entity) => Err(err(
            locale,
            "speaker_not_person",
            "journal.window.speakers.attribution.attribution.response.that.speaker.couldn.t.be.used.variant2",
            &strings(
                locale,
                "journal.window.speakers.attribution.attribution.response.detail.entity.speaker.is.not.a.person",
                [("speaker", speaker)],
            ),
            StatusCode::BAD_REQUEST,
        )),
        Some(_) => Ok(()),
        None => Err(err(
            locale,
            "speaker_not_found",
            "journal.window.speakers.attribution.attribution.response.that.speaker.couldn.t.be.found",
            &strings(
                locale,
                "journal.window.speakers.attribution.attribution.response.detail.entity.speaker.not.found",
                [("speaker", speaker)],
            ),
            StatusCode::NOT_FOUND,
        )),
    }
}
fn labels(segment: &std::path::Path, source: &str) -> Option<Vec<Value>> {
    fs::read(segment.join("talents/speaker_labels.json"))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
        .filter(|value| {
            solstone_core_transcripts::speaker_label_source(segment)
                .0
                .as_deref()
                == Some(source)
                && !solstone_core_transcripts::retired_machine_source(segment, Some(source))
                && solstone_core_transcripts::label_source_matches(value, Some(source), segment)
        })
        .and_then(|value| value.get("labels").and_then(Value::as_array).cloned())
}
/// Whether the segment's labels, if it has any, were made from the transcript
/// on disk now. A name written beside outdated labels would never show.
fn labels_are_current(segment: &std::path::Path, source: &str) -> bool {
    match fs::read(segment.join("talents/speaker_labels.json")) {
        Ok(bytes) => serde_json::from_slice::<Value>(&bytes).is_ok_and(|payload| {
            solstone_core_transcripts::label_source_matches(&payload, Some(source), segment)
        }),
        Err(error) => error.kind() == std::io::ErrorKind::NotFound,
    }
}
fn label(rows: &[Value], sentence_id: i64) -> Option<&Value> {
    rows.iter()
        .find(|row| row.get("sentence_id").and_then(Value::as_i64) == Some(sentence_id))
}
/// Whether the transcript holds this sentence, numbered the way the
/// transcriber writes it: the row's `sentence_id`, or its position.
fn sentence_exists(segment: &std::path::Path, source: &str, sentence_id: i64) -> bool {
    fs::read(segment.join(format!("{source}.jsonl")))
        .ok()
        .and_then(|bytes| solstone_core_speaker_id::transcript::read_transcript_rows(&bytes).ok())
        .is_some_and(|read| read.rows.iter().any(|row| row.sentence_id == sentence_id))
}
fn sentence_embedding(
    segment: &std::path::Path,
    source: &str,
    sentence_id: i64,
) -> Option<Vec<f32>> {
    solstone_core_speaker_id::embeddings::load_embeddings_file(
        &segment.join(format!("{source}.npz")),
    )
    .ok()
    .flatten()
    .and_then(|file| {
        file.statements
            .into_iter()
            .find_map(|(id, embedding)| (id == sentence_id).then_some(embedding))
    })
    .filter(|embedding| normalize_embedding(embedding).is_some())
}
#[allow(clippy::result_large_err)]
fn lookup_mutation_segment(
    locale: &str,
    root: &std::path::Path,
    fields: &Fields,
) -> Result<std::path::PathBuf, Response> {
    match lookup_segment(
        root,
        &fields.day,
        &fields.stream,
        &fields.segment_key,
        Ok(fields.layout),
    ) {
        SegmentLookup::Present(path) => Ok(path),
        SegmentLookup::MalformedLayout => Err(invalid_segment_or_stream(
            locale,
            &window_catalog::text(
                locale,
                "journal.window.speakers.attribution.attribution.response.detail.invalid.segment.key.or.stream",
            ),
        )),
        SegmentLookup::Absent => Err(review_unavailable(locale)),
        SegmentLookup::Failed(error) => Err(write_error(locale, error.to_string(), true)),
    }
}
fn layout_name(layout: SegmentLayout) -> &'static str {
    match layout {
        SegmentLayout::Direct => "direct",
        SegmentLayout::Named => "named",
    }
}
fn valid_day(value: &str) -> bool {
    value.len() == 8 && value.bytes().all(|byte| byte.is_ascii_digit())
}
fn valid_stream(value: &str) -> bool {
    let mut bytes = value.bytes();
    let Some(first) = bytes.next() else {
        return false;
    };
    (first.is_ascii_lowercase() || first.is_ascii_digit())
        && bytes.all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'.' | b'_' | b'-')
        })
}
fn invalid_day(locale: &str, detail: &str) -> Response {
    err(
        locale,
        "invalid_day",
        "journal.window.speakers.attribution.attribution.response.that.day.couldn.t.be.used",
        detail,
        StatusCode::BAD_REQUEST,
    )
}
fn invalid_segment_or_stream(locale: &str, detail: &str) -> Response {
    err(
        locale,
        "invalid_segment_or_stream",
        "journal.window.speakers.attribution.attribution.response.that.segment.or.stream.couldn.t",
        detail,
        StatusCode::BAD_REQUEST,
    )
}
fn invalid_source(locale: &str) -> Response {
    err(
        locale,
        "invalid_request_value",
        "journal.window.speakers.attribution.attribution.response.source.name.is.invalid",
        &window_catalog::text(
            locale,
            "journal.window.speakers.attribution.attribution.response.detail.use.one.file.name.without.a",
        ),
        StatusCode::BAD_REQUEST,
    )
}
fn encoder() -> EncoderIdentity {
    EncoderIdentity {
        id: "unresolved".to_owned(),
        sha256: "0000000000000000000000000000000000000000000000000000000000000000".to_owned(),
        width: 256,
    }
}
pub(crate) fn action(root: &std::path::Path, action: &str, params: Value) -> Result<(), String> {
    solstone_core_facets::append_action_log(root, None, "app", "speakers", action, params)
        .map_err(|error| error.to_string())
}
async fn request_json(locale: &str, request: Request) -> Result<Value, Response> {
    let bytes = to_bytes(request.into_body(), usize::MAX)
        .await
        .map_err(|_| missing_body(locale))?;
    if bytes.is_empty() {
        return Err(missing_body(locale));
    }
    let value: Value = serde_json::from_slice(&bytes).map_err(|_| {
        err(locale,
            "invalid_json_request",
            "journal.window.speakers.attribution.attribution.response.that.json.request.couldn.t.be",
            &window_catalog::text(locale, "journal.window.speakers.attribution.attribution.response.detail.request.body.must.be.a.json"),
            StatusCode::BAD_REQUEST,
        )
    })?;
    if value.is_null() {
        Err(missing_body(locale))
    } else {
        Ok(value)
    }
}
fn owner_refusal(locale: &str, reason: (&str, &str, StatusCode), detail: &str) -> Response {
    err(locale, reason.0, reason.1, detail, reason.2)
}
fn sentence_missing(locale: &str, detail: &str) -> Response {
    err(
        locale,
        "speaker_sentence_missing",
        "journal.window.speakers.attribution.attribution.response.that.sentence.couldn.t.be.found",
        detail,
        StatusCode::NOT_FOUND,
    )
}
fn review_unavailable(locale: &str) -> Response {
    err(
        locale,
        "speaker_review_unavailable",
        "journal.window.speakers.attribution.attribution.response.that.speaker.review.couldn.t.be",
        &window_catalog::text(
            locale,
            "journal.window.speakers.attribution.attribution.response.detail.no.speaker.labels.found",
        ),
        StatusCode::NOT_FOUND,
    )
}
fn missing_body(locale: &str) -> Response {
    err(
        locale,
        "missing_request_body",
        "journal.window.speakers.attribution.attribution.response.that.request.had.no.data.in",
        &window_catalog::text(
            locale,
            "journal.window.speakers.attribution.attribution.response.detail.no.data.provided",
        ),
        StatusCode::BAD_REQUEST,
    )
}
fn required(locale: &str, detail: &str) -> Response {
    err(
        locale,
        "missing_required_field",
        "journal.window.speakers.attribution.attribution.response.a.required.field.is.missing",
        detail,
        StatusCode::BAD_REQUEST,
    )
}
fn write_error(locale: &str, detail: String, labels: bool) -> Response {
    if detail.contains("busy") || detail.contains("lock") {
        let (code, message) = if labels {
            (
                "speaker_labels_busy",
                "journal.window.speakers.attribution.attribution.response.those.speaker.attributions.couldn.t.be",
            )
        } else {
            (
                "speaker_voiceprint_busy",
                "journal.window.speakers.attribution.attribution.response.that.voice.couldn.t.be.updated",
            )
        };
        err(
            locale,
            code,
            message,
            &detail,
            StatusCode::SERVICE_UNAVAILABLE,
        )
    } else {
        err(
            locale,
            "speaker_command_failed",
            "journal.window.speakers.attribution.attribution.response.that.speaker.command.didn.t.finish",
            &detail,
            StatusCode::BAD_REQUEST,
        )
    }
}
fn err(locale: &str, code: &str, message: &str, detail: &str, status: StatusCode) -> Response {
    error_envelope(code, window_catalog::text(locale, message), detail, status).into_response()
}

#[cfg(test)]
mod tests {
    use super::{
        Fields, OWNER_DAMAGED, OWNER_IDENTITY_INVALID, OWNER_NOT_ENOUGH, classify_indeterminate,
        classify_owner_tier, contamination_allowed, propagation_offer,
    };
    use axum::body::to_bytes;
    use serde_json::{Value, json};
    use solstone_core_journal_io::SegmentLayout;
    use solstone_core_speaker_resolve::OWNER_IDENTITY_INVALID_REASON;
    use solstone_core_speaker_resolve::owner_provisional::OwnerTierReason;
    use std::collections::BTreeMap;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::time::{SystemTime, UNIX_EPOCH};

    use crate::window_catalog;

    struct TestJournal(PathBuf);

    impl TestJournal {
        fn owner_identity_invalid() -> Self {
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("clock")
                .as_nanos();
            let root = std::env::temp_dir().join(format!(
                "solstone-propagation-offer-{}-{nanos}",
                std::process::id()
            ));
            fs::create_dir_all(root.join("entities/owner")).expect("owner directory");
            fs::create_dir_all(root.join("entities/new")).expect("new directory");
            fs::create_dir_all(root.join("chronicle/20260808/main/120000_1/talents"))
                .expect("segment directory");
            fs::write(
                root.join("entities/owner/entity.json"),
                json!({"id":"owner","name":"Owner","is_principal":true}).to_string(),
            )
            .expect("invalid owner entity");
            fs::write(
                root.join("entities/new/entity.json"),
                json!({"id":"new","name":"New","type":"Person"}).to_string(),
            )
            .expect("new entity");
            fs::write(
                root.join("chronicle/20260808/main/120000_1/talents/speaker_labels.json"),
                json!({"labels":[{"sentence_id":1,"speaker":"old"}]}).to_string(),
            )
            .expect("labels");
            Self(root)
        }
    }

    impl Drop for TestJournal {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn snapshot_files(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
        fn collect(root: &Path, directory: &Path, files: &mut BTreeMap<PathBuf, Vec<u8>>) {
            for entry in fs::read_dir(directory).expect("journal directory") {
                let path = entry.expect("journal entry").path();
                if path.is_dir() {
                    collect(root, &path, files);
                } else if path.is_file() {
                    files.insert(
                        path.strip_prefix(root)
                            .expect("journal-relative file")
                            .to_path_buf(),
                        fs::read(path).expect("journal file"),
                    );
                }
            }
        }

        let mut files = BTreeMap::new();
        collect(root, root, &mut files);
        files
    }

    #[test]
    fn every_indeterminate_owner_tier_is_refused_by_an_exhaustive_mapping() {
        let expected = [
            OWNER_NOT_ENOUGH,
            OWNER_DAMAGED,
            OWNER_DAMAGED,
            OWNER_DAMAGED,
            OWNER_NOT_ENOUGH,
            OWNER_DAMAGED,
            OWNER_NOT_ENOUGH,
            OWNER_NOT_ENOUGH,
            OWNER_DAMAGED,
        ];
        assert_eq!(
            OwnerTierReason::ALL.map(classify_owner_tier),
            expected,
            "a new tier reason must be deliberately assigned to a refusal class"
        );
        for reason in [
            "confirmed_absent",
            "confirmed_unreadable",
            "confirmed_incomplete",
            "confirmed_zero_norm",
            "voiceprints_absent",
            "voiceprints_unreadable",
            "below_row_floor",
            "below_embedding_floor",
            "provisional_zero_norm",
        ] {
            let class =
                classify_indeterminate(window_catalog::ENGLISH, reason).expect("known reason maps");
            assert!(class == OWNER_NOT_ENOUGH || class == OWNER_DAMAGED);
            assert_ne!(class.0, "speaker_owner_voice_too_close");
        }
        assert!(matches!(
            classify_indeterminate(window_catalog::ENGLISH, "speaker_owner_identity_invalid"),
            Ok(class) if class == OWNER_IDENTITY_INVALID
        ));
        assert!(classify_indeterminate(window_catalog::ENGLISH, "unknown_reason").is_err());
    }

    #[tokio::test]
    async fn propagation_offer_preserves_an_owner_identity_refusal() {
        // `correct` refuses at contamination_allowed before it asks for this offer, so the
        // helper is the only reachable level that can prove this distinct offer reason.
        let journal = TestJournal::owner_identity_invalid();
        let before = snapshot_files(&journal.0);

        let offer = propagation_offer(&journal.0, Some("old"), "new");
        assert_eq!(offer["available"], false, "{offer}");
        assert_eq!(offer["reason"], OWNER_IDENTITY_INVALID_REASON, "{offer}");
        assert_eq!(snapshot_files(&journal.0), before);

        let fields = Fields {
            day: "20260808".to_owned(),
            layout: SegmentLayout::Named,
            stream: "main".to_owned(),
            segment_key: "120000_1".to_owned(),
            source: "audio".to_owned(),
            sentence_id: 1,
            speaker: "new".to_owned(),
        };
        let response =
            contamination_allowed(window_catalog::ENGLISH, &journal.0, &fields, &[1.0; 256])
                .expect_err("the direct correction gate remains independently refused");
        // A journal with no admitted owner is a state the command conflicts
        // with, not a malformed request, like its other owner-voice refusals.
        assert_eq!(response.status(), axum::http::StatusCode::CONFLICT);
        let body: Value = serde_json::from_slice(
            &to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("refusal body"),
        )
        .expect("refusal json");
        assert_eq!(body["reason_code"], OWNER_IDENTITY_INVALID_REASON);
        assert_eq!(snapshot_files(&journal.0), before);
    }

    #[test]
    fn a_committed_propagation_asks_again_for_activities_over_changed_segments_on_every_day() {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir_all(root.path().join("config")).unwrap();
        fs::write(
            root.path().join("config/journal.json"),
            json!({"identity":{"timezone":"UTC"}}).to_string(),
        )
        .unwrap();
        solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None).unwrap();
        // Today is 20261031. A changed segment is asked for however old its day.
        for (day, id, segment) in [
            ("20261024", "changed", "120000_300"),
            ("20261024", "unchanged", "121000_300"),
            ("20261001", "older", "120000_300"),
        ] {
            let row = json!({"id":id,"activity":"meeting","stream":"mic","segments":[segment]});
            let _ = solstone_core_facets::append_activity_record(
                root.path(),
                "work",
                day,
                row.as_object().unwrap().clone(),
            )
            .unwrap();
        }
        let segment = |status: &str, day: &str, key: &str| json!({"status":status,"day":day,"stream":"mic","segment_key":key});
        let result = json!({"segments":[
            segment("changed", "20261024", "120000_300"),
            segment("unchanged", "20261024", "121000_300"),
            segment("changed", "20261001", "120000_300"),
        ]});
        let now: jiff::Timestamp = "2026-10-31T12:00:00Z".parse().unwrap();
        solstone_core_system::owner_ask::with_fixed_clock(now, || {
            super::ask_after_propagation(root.path(), &result);
        });
        let mut asks = solstone_core_system::owner_ask::read(root.path())
            .unwrap()
            .into_values()
            .map(|ask| {
                (
                    ask.day,
                    ask.to_seed
                        .into_iter()
                        .map(|asked| asked.activity)
                        .collect::<Vec<_>>(),
                    ask.thaw,
                    ask.cause,
                )
            })
            .collect::<Vec<_>>();
        asks.sort();
        assert_eq!(
            asks,
            [
                ("20261001".to_owned(), vec!["older".to_owned()], false, None),
                (
                    "20261024".to_owned(),
                    vec!["changed".to_owned()],
                    false,
                    None
                ),
            ]
        );
    }
}

#[cfg(feature = "test-hooks")]
pub mod test_hooks {
    use std::sync::{Condvar, Mutex, OnceLock};

    struct Hooks {
        hold_propagate: Mutex<bool>,
        hold_propagate_cv: Condvar,
        hold_propagate_entered: Mutex<usize>,
    }

    impl Hooks {
        fn get() -> &'static Self {
            static HOOKS: OnceLock<Hooks> = OnceLock::new();
            HOOKS.get_or_init(|| Hooks {
                hold_propagate: Mutex::new(false),
                hold_propagate_cv: Condvar::new(),
                hold_propagate_entered: Mutex::new(0),
            })
        }
    }

    pub fn reset() {
        let hooks = Hooks::get();
        *hooks.hold_propagate.lock().unwrap() = false;
        *hooks.hold_propagate_entered.lock().unwrap() = 0;
        hooks.hold_propagate_cv.notify_all();
    }

    pub fn set_hold_propagate(enable: bool) {
        let hooks = Hooks::get();
        let mut guard = hooks.hold_propagate.lock().unwrap();
        *guard = enable;
        if !enable {
            hooks.hold_propagate_cv.notify_all();
        }
    }

    pub fn entered_hold_propagate() -> usize {
        let hooks = Hooks::get();
        *hooks.hold_propagate_entered.lock().unwrap()
    }

    pub fn wait_if_hold_propagate() {
        let hooks = Hooks::get();
        {
            let mut entered = hooks.hold_propagate_entered.lock().unwrap();
            *entered += 1;
        }
        let mut guard = hooks.hold_propagate.lock().unwrap();
        while *guard {
            guard = hooks.hold_propagate_cv.wait(guard).unwrap();
        }
    }
}

#[cfg(not(feature = "test-hooks"))]
pub mod test_hooks {
    #[inline(always)]
    pub fn wait_if_hold_propagate() {}
}

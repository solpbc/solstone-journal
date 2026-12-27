// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! CLI journal-entity operations used by speakers.

use std::sync::Arc;

use axum::body::to_bytes;
use axum::extract::Request;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::{Extension, Json};
use jiff::Timestamp;
use serde_json::{Value, json};
use solstone_core_convey_http::coalesce::ResponseLocale;
use solstone_core_convey_http::envelope::error_envelope;

use crate::JournalRoot;
use crate::window_catalog;

pub async fn merge_names(
    Extension(root): Extension<Arc<JournalRoot>>,
    locale: Option<Extension<ResponseLocale>>,
    request: Request,
) -> Response {
    let locale = window_catalog::response_locale(locale);
    let body = match json_body(locale, request).await {
        Ok(body) => body,
        Err(response) => return response,
    };
    let Some(alias) = body.get("alias").and_then(Value::as_str).map(str::to_owned) else {
        return err(
            locale,
            "missing_required_field",
            "alias is required",
            StatusCode::BAD_REQUEST,
        );
    };
    let Some(canonical) = body
        .get("canonical")
        .and_then(Value::as_str)
        .map(str::to_owned)
    else {
        return err(
            locale,
            "missing_required_field",
            "canonical is required",
            StatusCode::BAD_REQUEST,
        );
    };
    let commit = body.get("commit").and_then(Value::as_bool) == Some(true);
    crate::speakers::run_blocking(move || {
        match solstone_core_speaker_resolve::bootstrap::merge_names(&root.0, &alias, &canonical) {
            Ok(solstone_core_speaker_resolve::bootstrap::MergeNamesOutcome::Ambiguous {
                field,
                ambiguity_id,
                candidates,
            }) => err_value(
                locale,
                "speaker_command_failed",
                json!({"field":field,"ambiguity_id":ambiguity_id,"candidates":format!("{candidates:?}")}),
                StatusCode::BAD_REQUEST,
            ),
            Ok(solstone_core_speaker_resolve::bootstrap::MergeNamesOutcome::AliasNotFound) => {
                err(locale, "speaker_not_found", "alias", StatusCode::NOT_FOUND)
            }
            Ok(solstone_core_speaker_resolve::bootstrap::MergeNamesOutcome::CanonicalNotFound) => {
                err(
                    locale,
                    "speaker_not_found",
                    "canonical",
                    StatusCode::NOT_FOUND,
                )
            }
            Ok(solstone_core_speaker_resolve::bootstrap::MergeNamesOutcome::SameEntity {
                entity_id,
            }) => err(
                locale,
                "invalid_request_value",
                &entity_id,
                StatusCode::BAD_REQUEST,
            ),
            Ok(solstone_core_speaker_resolve::bootstrap::MergeNamesOutcome::PrincipalEntity {
                entity_id,
            }) => err(
                locale,
                "principal_entity_protected",
                &entity_id,
                StatusCode::BAD_REQUEST,
            ),
            Ok(solstone_core_speaker_resolve::bootstrap::MergeNamesOutcome::Ready {
                alias_entity_id,
                canonical_entity_id,
            }) => {
                if !commit {
                    return match solstone_core_entity::preview_entity_merge(
                        &root.0,
                        &alias_entity_id,
                        &canonical_entity_id,
                        solstone_core_entity::EntityMergeOptions {
                            keep_source_as_aka: true,
                        },
                    ) {
                        Ok(preview) => {
                            Json(json!({"status": "preview", "preview": preview})).into_response()
                        }
                        Err(error) => merge_error(locale, error),
                    };
                }
                let encoder = encoder();
                match solstone_core_entity::commit_entity_merge(
                    &root.0,
                    &alias_entity_id,
                    &canonical_entity_id,
                    solstone_core_entity::EntityMergeOptions {
                        keep_source_as_aka: true,
                    },
                    &encoder,
                ) {
                    Ok(report) => {
                        let counts = &report.counts;
                        Json(json!({
                            "merged": true,
                            "alias": alias,
                            "alias_id": alias_entity_id,
                            "canonical_name": canonical,
                            "canonical_id": canonical_entity_id,
                            "akas_added": report.aliases_added,
                            "voiceprints_merged": counts.pointer("/voiceprints/added").and_then(Value::as_u64),
                            "voiceprints_total": counts.pointer("/voiceprints/target_total").and_then(Value::as_u64),
                            "facets_merged": counts.pointer("/facets/merged").and_then(Value::as_u64),
                            "facets_moved": counts.pointer("/facets/moved").and_then(Value::as_u64),
                            "segments_scanned": counts.pointer("/segments/files_scanned").and_then(Value::as_u64),
                            "labels_rewritten": counts.pointer("/segments/labels_rewritten").and_then(Value::as_u64),
                            "corrections_rewritten": counts.pointer("/segments/corrections_rewritten").and_then(Value::as_u64),
                            "errors": counts.pointer("/segments/errors").cloned().unwrap_or_else(|| json!([])),
                        })).into_response()
                    }
                    Err(error) => merge_error(locale, error),
                }
            }
            Err(error) => err(
                locale,
                "speaker_command_failed",
                &error.to_string(),
                StatusCode::INTERNAL_SERVER_ERROR,
            ),
        }
    })
    .await
}

pub async fn link_import(
    Extension(root): Extension<Arc<JournalRoot>>,
    locale: Option<Extension<ResponseLocale>>,
    request: Request,
) -> Response {
    let locale = window_catalog::response_locale(locale);
    let body = match json_body(locale, request).await {
        Ok(body) => body,
        Err(response) => return response,
    };
    let Some(name) = body
        .get("name")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
    else {
        return err(
            locale,
            "missing_required_field",
            "name is required",
            StatusCode::BAD_REQUEST,
        );
    };
    let Some(entity_id) = body
        .get("entity_id")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
    else {
        return err(
            locale,
            "missing_required_field",
            "entity_id is required",
            StatusCode::BAD_REQUEST,
        );
    };
    crate::speakers::run_blocking(move || {
        // Held from the read to the save, so nothing written in between is lost.
        let _trust = match solstone_core_entity::hold_entity_trust_lock(&root.0) {
            Ok(trust) => trust,
            Err(error) => {
                return err(
                    locale,
                    "entity_operation_failed",
                    &error.to_string(),
                    StatusCode::INTERNAL_SERVER_ERROR,
                );
            }
        };
        let entities = match solstone_core_entity::load_all_journal_entities(&root.0) {
            Ok(entities) => entities,
            Err(error) => {
                return err(
                    locale,
                    "entity_operation_failed",
                    &error.to_string(),
                    StatusCode::INTERNAL_SERVER_ERROR,
                );
            }
        };
        let Some(target) = entities.iter().find(|entity| entity.id == entity_id) else {
            return err(locale, "entity_not_found", &entity_id, StatusCode::NOT_FOUND);
        };
        let target_is_person = target
            .entity_type()
            .is_none_or(|t| t.trim().is_empty() || t.trim().eq_ignore_ascii_case("Person"));
        let owner_names = solstone_core_entity::journal_identity_names(&root.0);
        let polite_guards = solstone_core_entity::polite_guards_from_entities(
            &entities,
            owner_names.iter().map(String::as_str),
        );
        let (candidates, polite_meta): (Vec<_>, Vec<_>) = entities
            .iter()
            .filter(|entity| entity.id != entity_id)
            .map(|entity| {
                let candidate = solstone_core_entity_matching::EntityNameCandidate {
                    id: Some(entity.id.clone()),
                    name: entity
                        .value
                        .get("name")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_owned(),
                    aka: entity
                        .value
                        .get("aka")
                        .and_then(Value::as_array)
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_str)
                        .map(str::to_owned)
                        .collect(),
                    emails: entity
                        .value
                        .get("emails")
                        .and_then(Value::as_array)
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_str)
                        .map(str::to_owned)
                        .collect(),
                };
                let meta = solstone_core_entity_matching::PoliteCandidateMeta {
                    is_person: entity.entity_type().is_none_or(|t| {
                        t.trim().is_empty() || t.trim().eq_ignore_ascii_case("Person")
                    }),
                    is_principal: entity.is_principal(),
                };
                (candidate, meta)
            })
            .unzip();
        let matcher = solstone_core_entity_matching::NameMatcher::with_explicit_polite_guards(
            &candidates,
            &polite_meta,
            polite_guards,
        );
        if matches!(
            matcher.find_detailed_with_polite(&name, 90.0, target_is_person),
            solstone_core_entity_matching::EntityNameMatchOutcome::Matched { .. }
                | solstone_core_entity_matching::EntityNameMatchOutcome::Ambiguous { .. }
        ) {
            return err(locale, "entity_alias_conflict", &name, StatusCode::CONFLICT);
        }
        let mut identity = target.value.clone();
        let object = identity
            .as_object_mut()
            .expect("journal identity is an object");
        let mut aka = object
            .get("aka")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let already_present = aka.iter().any(|value| value.as_str() == Some(name.as_str()));
        if !already_present {
            aka.push(json!(name));
            aka.sort_by(|left, right| left.as_str().cmp(&right.as_str()));
            object.insert("aka".to_owned(), Value::Array(aka));
            object.insert(
                "updated_at".to_owned(),
                json!(Timestamp::now().as_millisecond()),
            );
            match solstone_core_entity::save_entity_identity(&root.0, &entity_id, &identity, None) {
                Ok(_) => {}
                // A hidden entity keeps the names it was hidden with: the link is
                // skipped, and nothing was written.
                Err(solstone_core_entity::EntityWriteError::EntityHidden { .. }) => {
                    return Json(
                        json!({"linked":false,"entity_id":entity_id,"skipped":"entity_hidden"}),
                    )
                    .into_response();
                }
                Err(error) => {
                    return err(
                        locale,
                        "entity_operation_failed",
                        &error.to_string(),
                        StatusCode::INTERNAL_SERVER_ERROR,
                    );
                }
            }
        }
        Json(json!({"linked":true,"entity_id":entity_id,"name_added":name,"already_present":already_present})).into_response()
    })
    .await
}

async fn json_body(locale: &str, request: Request) -> Result<Value, Response> {
    let bytes = to_bytes(request.into_body(), usize::MAX)
        .await
        .map_err(|_| {
            err(
                locale,
                "missing_request_body",
                "unable to read request body",
                StatusCode::BAD_REQUEST,
            )
        })?;
    serde_json::from_slice(&bytes).map_err(|_| {
        err(
            locale,
            "invalid_json_request",
            "request body must be a JSON object",
            StatusCode::BAD_REQUEST,
        )
    })
}
fn encoder() -> solstone_core_entity::EncoderIdentity {
    solstone_core_entity::EncoderIdentity {
        id: "unresolved".to_owned(),
        sha256: "0000000000000000000000000000000000000000000000000000000000000000".to_owned(),
        width: 256,
    }
}
fn err(locale: &str, code: &str, detail: &str, status: StatusCode) -> Response {
    error_envelope(
        code,
        window_catalog::text(
            locale,
            "journal.window.speakers.error.that.speaker.command.didn.t.finish",
        ),
        detail,
        status,
    )
    .into_response()
}
fn err_value(locale: &str, code: &str, detail: Value, status: StatusCode) -> Response {
    err(locale, code, &detail.to_string(), status)
}
fn merge_error(locale: &str, error: solstone_core_entity::EntityMergeError) -> Response {
    let detail = error.to_string();
    if detail.contains("lock") || detail.contains("busy") {
        err(
            locale,
            "entity_busy",
            &detail,
            StatusCode::SERVICE_UNAVAILABLE,
        )
    } else if detail.contains("not found") {
        err(locale, "entity_not_found", &detail, StatusCode::NOT_FOUND)
    } else if matches!(
        error,
        solstone_core_entity::EntityMergeError::Refused(_)
            | solstone_core_entity::EntityMergeError::Rejected(_)
            | solstone_core_entity::EntityMergeError::VoiceprintEncoderMismatch { .. }
    ) {
        err(
            locale,
            "invalid_operation_for_state",
            &detail,
            StatusCode::BAD_REQUEST,
        )
    } else {
        err(
            locale,
            "entity_operation_failed",
            &detail,
            StatusCode::INTERNAL_SERVER_ERROR,
        )
    }
}

#[cfg(test)]
mod link_import_polite_tests {
    use super::*;
    use axum::body::Body;

    fn post_link(root: &std::path::Path, body: Value) -> StatusCode {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let req = Request::builder()
            .method("POST")
            .uri("/api/speakers/link-import")
            .header("content-type", "application/json")
            .body(Body::from(body.to_string()))
            .unwrap();
        rt.block_on(async {
            link_import(
                Extension(Arc::new(JournalRoot(root.to_path_buf()))),
                None,
                req,
            )
            .await
            .status()
        })
    }

    #[test]
    fn link_import_rejects_person_polite_alias_theft_and_allows_cross_type_non_conflict() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        for (id, value) in [
            (
                "tanaka",
                json!({"id":"tanaka","name":"田中","type":"Person"}),
            ),
            (
                "suzuki",
                json!({"id":"suzuki","name":"鈴木","type":"Person"}),
            ),
            (
                "alice_person",
                json!({"id":"alice_person","name":"Alice","type":"Person"}),
            ),
            (
                "alice_smith_co",
                json!({"id":"alice_smith_co","name":"Alice Smith","type":"Company"}),
            ),
        ] {
            solstone_core_entity::save_entity_identity(root, id, &value, None).unwrap();
        }

        // Alias theft: linking "田中さん" onto Person("鈴木") must 409 because Person("田中") exists.
        assert_eq!(
            post_link(root, json!({"name":"田中さん","entity_id":"suzuki"})),
            StatusCode::CONFLICT
        );

        // Cross-type non-conflict: linking "Alice Smith님" onto Person("Alice") alongside
        // Company("Alice Smith") must NOT falsely 409 via Tier 8 fuzzy similarity.
        assert_eq!(
            post_link(
                root,
                json!({"name":"Alice Smith님","entity_id":"alice_person"})
            ),
            StatusCode::OK
        );
    }
}

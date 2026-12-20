// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Authenticated Convey `Settings › Profile` regional OCR pack status and control handlers.
//!
//! All mutating routes run on `tokio::task::spawn_blocking`, validate a bound [`TargetUse`]
//! and [`JournalRoot`], acquire `health/ocr-pack-policy.lock`, persist portable `ocr.packs`
//! policy via `mutate_journal_config_at_root_checked`, and redact host OS errors into
//! `{ error, reason_code, detail }` envelopes.

use std::path::PathBuf;
use std::sync::Arc;

use axum::body::Bytes;
use axum::extract::Path as AxumPath;
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;
use serde_json::json;
use solstone_core_convey_http::envelope::error_envelope;
use solstone_core_convey_http::owner_read::{OwnerReadRole, spawn_blocking_response};
use solstone_core_journal_config::ocr_packs::{
    apply_journal_ocr_pack_policy, read_journal_ocr_pack_policy_strict,
};
use solstone_core_journal_config::{read_journal_config, read_journal_config_bound};
use solstone_core_journal_config_write::{
    BoundConfigRefusal, JournalConfigMutation, LockOptions, mutate_journal_config_at_root_checked,
};
use solstone_core_journal_io::whole_journal_restore::{
    TargetUse, TargetUseOwner, whole_journal_restore_blocks,
};
use solstone_core_journal_io::{ExistingParentLockError, FileLock, JournalRoot};
use solstone_core_system::ocr_packs::{
    DarkHostOcrPackBackend, HostOcrPackBackend, OcrPackServiceError, OcrPolicyLockError,
    hold_ocr_pack_policy_lock_bound,
};

use crate::http::json_response;

/// Injectable dependency for Settings regional OCR pack endpoints and config hooks.
#[derive(Clone)]
pub struct OcrPacksService {
    pub backend: Arc<dyn HostOcrPackBackend>,
}

impl Default for OcrPacksService {
    fn default() -> Self {
        Self::dark(false)
    }
}

impl OcrPacksService {
    pub fn dark(read_only: bool) -> Self {
        Self {
            backend: Arc::new(DarkHostOcrPackBackend { read_only }),
        }
    }

    pub fn with_backend(backend: Arc<dyn HostOcrPackBackend>) -> Self {
        Self { backend }
    }
}

#[derive(Deserialize)]
struct InstallOrRetryRequest {
    #[serde(alias = "pack_id")]
    tag: String,
    expected_journal_binding_id: String,
    #[serde(default)]
    allow_metered: bool,
}

#[derive(Deserialize)]
struct CancelRequest {
    #[serde(alias = "pack_id")]
    tag: String,
    expected_journal_binding_id: String,
    expected_operation_id: String,
}

#[derive(Deserialize)]
struct RemoveRequest {
    #[serde(alias = "pack_id")]
    tag: String,
    expected_journal_binding_id: String,
}

type OcrResult<T> = Result<T, Box<Response>>;

fn ocr_error(
    status: StatusCode,
    reason_code: &'static str,
    error: &'static str,
    detail: &'static str,
) -> Response {
    error_envelope(reason_code, error, detail, status).into_response()
}

fn ocr_error_box(
    status: StatusCode,
    reason_code: &'static str,
    error: &'static str,
    detail: &'static str,
) -> Box<Response> {
    Box::new(ocr_error(status, reason_code, error, detail))
}

fn read_only_response() -> Response {
    let mut resp = ocr_error(
        StatusCode::METHOD_NOT_ALLOWED,
        "read_only",
        "This journal is read-only.",
        "regional OCR pack mutations are not allowed in read-only mode",
    );
    resp.headers_mut()
        .insert(header::ALLOW, HeaderValue::from_static("GET, HEAD"));
    resp
}

fn map_service_error(error: OcrPackServiceError) -> Response {
    match error {
        OcrPackServiceError::ReadOnly => read_only_response(),
        OcrPackServiceError::UnsupportedPack => ocr_error(
            StatusCode::BAD_REQUEST,
            "unsupported_language",
            "That language doesn't have an on-demand screen and PDF text pack.",
            "requested tag or pack_id is not an active regional OCR pack",
        ),
        OcrPackServiceError::JournalBindingMismatch => ocr_error(
            StatusCode::CONFLICT,
            "journal_binding_mismatch",
            "This settings view was showing a different journal.",
            "expected_journal_binding_id did not match the serving journal",
        ),
        OcrPackServiceError::StaleOperation => ocr_error(
            StatusCode::CONFLICT,
            "stale_operation",
            "That download changed before your request arrived.",
            "expected_operation_id does not match the active transfer",
        ),
        OcrPackServiceError::OptedOut => ocr_error(
            StatusCode::CONFLICT,
            "journal_opted_out",
            "This journal turned off these text files. Choose download to install them.",
            "retry refuses packs that are in ocr.packs.disabled_packs",
        ),
        OcrPackServiceError::MeteredHold => ocr_error(
            StatusCode::CONFLICT,
            "metered_hold",
            "Your journal's computer is on a metered connection.",
            "download held on metered network without allow_metered override",
        ),
        OcrPackServiceError::LowDisk { .. } => ocr_error(
            StatusCode::CONFLICT,
            "low_disk",
            "Not enough free space on your journal's computer.",
            "insufficient free disk space for regional OCR pack",
        ),
        OcrPackServiceError::Busy => ocr_error(
            StatusCode::CONFLICT,
            "busy",
            "Your journal's computer is busy with these files right now.",
            "another OCR pack operation is in progress",
        ),
        OcrPackServiceError::Integrity => ocr_error(
            StatusCode::SERVICE_UNAVAILABLE,
            "hash_mismatch",
            "Couldn't verify the regional text pack files.",
            "regional OCR pack failed digest verification",
        ),
        OcrPackServiceError::Unavailable => ocr_error(
            StatusCode::SERVICE_UNAVAILABLE,
            "unavailable",
            "Couldn't reach screen and PDF text controls right now.",
            "regional OCR pack service is unavailable",
        ),
    }
}

fn parse_json<T: for<'de> Deserialize<'de>>(body: Bytes) -> OcrResult<T> {
    if body.is_empty() {
        return Err(ocr_error_box(
            StatusCode::BAD_REQUEST,
            "missing_request_body",
            "Missing request body.",
            "expected a JSON request body",
        ));
    }
    serde_json::from_slice(&body).map_err(|_| {
        ocr_error_box(
            StatusCode::BAD_REQUEST,
            "invalid_request_value",
            "Invalid request payload.",
            "request body must be valid JSON matching the expected schema",
        )
    })
}

fn begin_bound_ocr_use(
    target_use: &TargetUseOwner,
    journal_root: &std::path::Path,
) -> OcrResult<(TargetUse, Arc<JournalRoot>)> {
    let target_guard = match target_use.begin() {
        Ok(guard) => guard,
        Err(_) => {
            if target_use.revalidate().is_err() {
                return Err(Box::new(map_service_error(
                    OcrPackServiceError::JournalBindingMismatch,
                )));
            }
            if whole_journal_restore_blocks(journal_root) {
                return Err(ocr_error_box(
                    StatusCode::CONFLICT,
                    "restore_in_progress",
                    "A journal restore is running right now.",
                    "whole-journal restore blocks settings mutations",
                ));
            }
            return Err(Box::new(map_service_error(OcrPackServiceError::Busy)));
        }
    };
    if whole_journal_restore_blocks(journal_root) {
        return Err(ocr_error_box(
            StatusCode::CONFLICT,
            "restore_in_progress",
            "A journal restore is running right now.",
            "whole-journal restore blocks settings mutations",
        ));
    }
    let root = target_use.root().map_err(|_| {
        Box::new(map_service_error(
            OcrPackServiceError::JournalBindingMismatch,
        ))
    })?;
    Ok((target_guard, root))
}

fn hold_policy_lock(root: &Arc<JournalRoot>, lock_options: LockOptions) -> OcrResult<FileLock> {
    hold_ocr_pack_policy_lock_bound(root, lock_options).map_err(|err| match err {
        OcrPolicyLockError::JournalBindingMismatch => ocr_error_box(
            StatusCode::CONFLICT,
            "journal_binding_mismatch",
            "This settings view was showing a different journal.",
            "journal root changed while acquiring policy lock",
        ),
        OcrPolicyLockError::Busy => ocr_error_box(
            StatusCode::CONFLICT,
            "busy",
            "Your journal's computer is busy with these files right now.",
            "ocr pack policy lock timed out",
        ),
        OcrPolicyLockError::Unavailable => ocr_error_box(
            StatusCode::SERVICE_UNAVAILABLE,
            "unavailable",
            "Couldn't reach screen and PDF text controls right now.",
            "could not acquire ocr pack policy lock",
        ),
    })
}

fn verify_binding(
    root: &Arc<JournalRoot>,
    service: &OcrPacksService,
    expected_binding_id: &str,
) -> OcrResult<()> {
    if root.revalidate_canonical_binding().is_err() {
        return Err(Box::new(map_service_error(
            OcrPackServiceError::JournalBindingMismatch,
        )));
    }
    let actual = service
        .backend
        .journal_binding_id(root.canonical_path())
        .ok_or_else(|| Box::new(map_service_error(OcrPackServiceError::Unavailable)))?;
    if expected_binding_id.trim() != actual {
        return Err(Box::new(map_service_error(
            OcrPackServiceError::JournalBindingMismatch,
        )));
    }
    Ok(())
}

fn mutate_disabled_pack(
    root: &Arc<JournalRoot>,
    lock_options: LockOptions,
    pack_id: &str,
    disable: bool,
) -> OcrResult<()> {
    let root_for_checkpoint = Arc::clone(root);
    let checkpoint = move || {
        root_for_checkpoint
            .revalidate_canonical_binding()
            .map_err(|_| "journal_binding_mismatch".to_owned())
    };
    let pid = pack_id.to_owned();
    let tx = mutate_journal_config_at_root_checked(root, lock_options, &checkpoint, |config| {
        let mut policy = match read_journal_ocr_pack_policy_strict(config) {
            Ok(policy) => policy,
            Err(_) => {
                return JournalConfigMutation {
                    changed: false,
                    value: Err("corrupt_config"),
                };
            }
        };
        if disable {
            policy.disable_pack(&pid);
        } else {
            policy.enable_pack(&pid);
        }
        let changed = apply_journal_ocr_pack_policy(config, &policy);
        JournalConfigMutation {
            changed,
            value: Ok(()),
        }
    })
    .map_err(|err| {
        if root.revalidate_canonical_binding().is_err() {
            return Box::new(map_service_error(
                OcrPackServiceError::JournalBindingMismatch,
            ));
        }
        match err {
            BoundConfigRefusal::Lock(ExistingParentLockError::Timeout(_)) => {
                Box::new(map_service_error(OcrPackServiceError::Busy))
            }
            _ => Box::new(map_service_error(OcrPackServiceError::Unavailable)),
        }
    })?;
    tx.value
        .map_err(|_| Box::new(map_service_error(OcrPackServiceError::Unavailable)))
}

/// `GET /app/settings/api/ocr-packs` (strictly read-only).
///
/// Enters [`OwnerReadRole::SettingsOcrPacks`] on the blocking pool BEFORE locale/dark
/// short-circuiting so `owner_read_isolation` observes the role on the default English fixture.
pub async fn status(journal_root: PathBuf, service: OcrPacksService) -> Response {
    spawn_blocking_response(OwnerReadRole::SettingsOcrPacks, move || {
        let config = read_journal_config(&journal_root)
            .ok()
            .and_then(|read| read.config);
        let payload = service
            .backend
            .probe_settings(&journal_root, config.as_ref());
        json_response(payload)
    })
    .await
}

/// `GET /app/settings/api/ocr-packs/notices/{tag}` (strictly read-only, offline).
///
/// Enters [`OwnerReadRole::SettingsOcrPackNotices`] on the blocking pool BEFORE tag/catalog
/// lookup so `owner_read_isolation` observes the role on the default English fixture.
pub async fn notices(
    _journal_root: PathBuf,
    service: OcrPacksService,
    AxumPath(tag): AxumPath<String>,
) -> Response {
    spawn_blocking_response(OwnerReadRole::SettingsOcrPackNotices, move || match service
        .backend
        .read_notices(&tag)
    {
        Ok(doc) => json_response(json!({
            "pack_id": doc.pack_id,
            "language_tag": doc.language_tag,
            "source": doc.source,
            "notice_sha256": doc.notice_sha256,
            "license_sha256": doc.license_sha256,
            "text": doc.text,
        })),
        Err(OcrPackServiceError::UnsupportedPack) => ocr_error(
            StatusCode::NOT_FOUND,
            "unsupported_language",
            "Attribution isn't available for that language.",
            "requested tag or pack_id is unknown or dormant",
        ),
        Err(err) => map_service_error(err),
    })
    .await
}

/// `POST /app/settings/api/ocr-packs/install`
pub async fn install(
    journal_root: PathBuf,
    target_use: TargetUseOwner,
    lock_options: LockOptions,
    service: OcrPacksService,
    body: Bytes,
) -> Response {
    if service.backend.is_read_only() {
        return read_only_response();
    }
    let req: InstallOrRetryRequest = match parse_json(body) {
        Ok(req) => req,
        Err(resp) => return *resp,
    };
    let result = tokio::task::spawn_blocking(move || -> OcrResult<Response> {
        let (_target_guard, root) = begin_bound_ocr_use(&target_use, &journal_root)?;
        let _policy_lock = hold_policy_lock(&root, lock_options)?;
        verify_binding(&root, &service, &req.expected_journal_binding_id)?;
        let (pack_id, _) = service
            .backend
            .resolve_active_pack_id(&req.tag)
            .ok_or_else(|| Box::new(map_service_error(OcrPackServiceError::UnsupportedPack)))?;
        // Explicit Download clears any portable opt-out before starting host transfer.
        mutate_disabled_pack(&root, lock_options, &pack_id, false)?;
        verify_binding(&root, &service, &req.expected_journal_binding_id)?;
        let snap = service
            .backend
            .start_install(root.canonical_path(), &pack_id, req.allow_metered)
            .map_err(|err| Box::new(map_service_error(err)))?;
        Ok(json_response(snap))
    })
    .await;
    match result {
        Ok(Ok(resp)) => resp,
        Ok(Err(resp)) => *resp,
        Err(_) => map_service_error(OcrPackServiceError::Unavailable),
    }
}

/// `POST /app/settings/api/ocr-packs/retry`
pub async fn retry(
    journal_root: PathBuf,
    target_use: TargetUseOwner,
    lock_options: LockOptions,
    service: OcrPacksService,
    body: Bytes,
) -> Response {
    if service.backend.is_read_only() {
        return read_only_response();
    }
    let req: InstallOrRetryRequest = match parse_json(body) {
        Ok(req) => req,
        Err(resp) => return *resp,
    };
    let result = tokio::task::spawn_blocking(move || -> OcrResult<Response> {
        let (_target_guard, root) = begin_bound_ocr_use(&target_use, &journal_root)?;
        let _policy_lock = hold_policy_lock(&root, lock_options)?;
        verify_binding(&root, &service, &req.expected_journal_binding_id)?;
        let (pack_id, _) = service
            .backend
            .resolve_active_pack_id(&req.tag)
            .ok_or_else(|| Box::new(map_service_error(OcrPackServiceError::UnsupportedPack)))?;
        // Retry MUST NOT lift portable opt-out (only explicit Install lifts disabled_packs).
        let cfg = read_journal_config_bound(&root)
            .ok()
            .and_then(|read| read.config)
            .unwrap_or_default();
        let policy = read_journal_ocr_pack_policy_strict(&cfg)
            .map_err(|_| Box::new(map_service_error(OcrPackServiceError::Unavailable)))?;
        if policy.is_disabled(&pack_id) {
            return Err(Box::new(map_service_error(OcrPackServiceError::OptedOut)));
        }
        let snap = service
            .backend
            .start_retry(root.canonical_path(), &pack_id, req.allow_metered)
            .map_err(|err| Box::new(map_service_error(err)))?;
        Ok(json_response(snap))
    })
    .await;
    match result {
        Ok(Ok(resp)) => resp,
        Ok(Err(resp)) => *resp,
        Err(_) => map_service_error(OcrPackServiceError::Unavailable),
    }
}

/// `POST /app/settings/api/ocr-packs/cancel`
pub async fn cancel(
    journal_root: PathBuf,
    target_use: TargetUseOwner,
    lock_options: LockOptions,
    service: OcrPacksService,
    body: Bytes,
) -> Response {
    if service.backend.is_read_only() {
        return read_only_response();
    }
    let req: CancelRequest = match parse_json(body) {
        Ok(req) => req,
        Err(resp) => return *resp,
    };
    if req.expected_operation_id.trim().is_empty() {
        return ocr_error(
            StatusCode::BAD_REQUEST,
            "invalid_request_value",
            "An active operation id is required to cancel a download.",
            "expected_operation_id must be non-empty",
        );
    }
    let result = tokio::task::spawn_blocking(move || -> OcrResult<Response> {
        let (_target_guard, root) = begin_bound_ocr_use(&target_use, &journal_root)?;
        let _policy_lock = hold_policy_lock(&root, lock_options)?;
        verify_binding(&root, &service, &req.expected_journal_binding_id)?;
        let (pack_id, _) = service
            .backend
            .resolve_active_pack_id(&req.tag)
            .ok_or_else(|| Box::new(map_service_error(OcrPackServiceError::UnsupportedPack)))?;
        // Fence operation_id FIRST so stale cancels NEVER write disabled_packs!
        let cancelled = service
            .backend
            .cancel_download(
                root.canonical_path(),
                &pack_id,
                req.expected_operation_id.trim(),
            )
            .map_err(|err| Box::new(map_service_error(err)))?;
        if !cancelled.duplicate {
            mutate_disabled_pack(&root, lock_options, &pack_id, true)?;
        }
        Ok(json_response(json!({
            "cancelled": true,
            "pack_id": cancelled.pack_id,
            "operation_id": cancelled.operation_id,
            "cancelled_shared_transfer": cancelled.cancelled_shared_transfer,
            "duplicate": cancelled.duplicate,
        })))
    })
    .await;
    match result {
        Ok(Ok(resp)) => resp,
        Ok(Err(resp)) => *resp,
        Err(_) => map_service_error(OcrPackServiceError::Unavailable),
    }
}

/// `POST /app/settings/api/ocr-packs/remove`
pub async fn remove(
    journal_root: PathBuf,
    target_use: TargetUseOwner,
    lock_options: LockOptions,
    service: OcrPacksService,
    body: Bytes,
) -> Response {
    if service.backend.is_read_only() {
        return read_only_response();
    }
    let req: RemoveRequest = match parse_json(body) {
        Ok(req) => req,
        Err(resp) => return *resp,
    };
    let result = tokio::task::spawn_blocking(move || -> OcrResult<Response> {
        let (_target_guard, root) = begin_bound_ocr_use(&target_use, &journal_root)?;
        let _policy_lock = hold_policy_lock(&root, lock_options)?;
        verify_binding(&root, &service, &req.expected_journal_binding_id)?;
        let (pack_id, _) = service
            .backend
            .resolve_active_pack_id(&req.tag)
            .ok_or_else(|| Box::new(map_service_error(OcrPackServiceError::UnsupportedPack)))?;
        // Persist portable opt-out BEFORE host cache removal so a host error cannot trigger
        // an immediate background re-download on next reconcile.
        mutate_disabled_pack(&root, lock_options, &pack_id, true)?;
        verify_binding(&root, &service, &req.expected_journal_binding_id)?;
        let removed = service
            .backend
            .remove_pack(root.canonical_path(), &pack_id)
            .map_err(|err| Box::new(map_service_error(err)))?;
        Ok(json_response(json!({
            "removed": true,
            "pack_id": removed.pack_id,
            "removed_claim": removed.removed_claim,
            "reclaimed_bytes": removed.reclaimed_bytes,
            "deferred_reclaim": removed.deferred_reclaim,
            "shared_with_other_journals": removed.shared_with_other_journals,
        })))
    })
    .await;
    match result {
        Ok(Ok(resp)) => resp,
        Ok(Err(resp)) => *resp,
        Err(_) => map_service_error(OcrPackServiceError::Unavailable),
    }
}

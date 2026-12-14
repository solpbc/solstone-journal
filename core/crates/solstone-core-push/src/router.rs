// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use axum::body::to_bytes;
use axum::extract::{Extension, Request, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use base64::Engine as _;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::Digest;
use solstone_core_convey_http::envelope::error_envelope;
use solstone_core_convey_http::identity::{AccessBasis, LinkedDeviceCid};
use solstone_core_sol_link::ledger::{AuthorizedClientsRead, read_authorized_clients};
use time::OffsetDateTime;

use crate::capability::grant_matches;
use crate::envelope::{Notification, PushKey, SealedEnvelope, seal_for_recipient};
use crate::model::{
    PushEnvironment, PushPlatform, ReasonCode, StatusResponse, TestItem, TestResponse,
    device_token_is_valid, mask_target, sanitize_reason,
};
use crate::relay::{RelayFault, RelayTransport, UreqRelay};
use crate::store::{PushRegistry, PushStoreError, StoredDevice};

const REGISTER_BODY_LIMIT: usize = 1024 * 1024;
const DISPATCH_BATCH_SIZE: usize = 16;

#[derive(Clone)]
pub(crate) struct PushState {
    pub(crate) registry: PushRegistry,
    pub(crate) journal_root: PathBuf,
    pub(crate) portal_base: String,
    pub(crate) transport: Arc<dyn RelayTransport>,
}

/// Build the public push API routes for one journal root using the default Ureq transport.
pub fn api_router(journal_root: impl AsRef<Path>, portal_base: impl Into<String>) -> Router {
    api_router_with_transport(journal_root, portal_base, Arc::new(UreqRelay::default()))
}

/// Build the public push API routes with a custom relay transport.
pub(crate) fn api_router_with_transport(
    journal_root: impl AsRef<Path>,
    portal_base: impl Into<String>,
    transport: Arc<dyn RelayTransport>,
) -> Router {
    let journal_root = journal_root.as_ref().to_path_buf();
    let portal_base = portal_base.into().trim_end_matches('/').to_string();
    Router::new()
        .route(
            "/api/push/register",
            post(register_push_device).delete(deregister_push_device),
        )
        .route("/api/push/status", get(push_status))
        .route("/api/push/test", post(push_test))
        .route(
            "/api/push/paired-alerts",
            get(paired_alerts_get).post(paired_alerts_post),
        )
        .route("/api/push/vapid-key", get(push_vapid_key))
        .route(
            "/api/notifications",
            get(crate::history::list_notifications),
        )
        .route(
            "/api/notifications/changes",
            get(crate::history::changes_notifications),
        )
        .route(
            "/api/notifications/{id}/view",
            post(crate::history::view_notification),
        )
        .route(
            "/api/notifications/{id}/read",
            post(crate::history::read_notification),
        )
        .route(
            "/api/notifications/test",
            post(crate::history::test_notification),
        )
        .route(
            "/api/notifications/device",
            post(crate::history::device_notification),
        )
        .route(
            "/api/notifications/{id}",
            get(crate::history::detail_notification).delete(crate::history::delete_notification),
        )
        .with_state(PushState {
            registry: PushRegistry::new(&journal_root),
            journal_root,
            portal_base,
            transport,
        })
}

fn presentation_requested(headers: &axum::http::HeaderMap) -> bool {
    let mut values = headers.get_all("x-solstone-push-presentation").iter();
    match (values.next(), values.next()) {
        (Some(value), None) => value.as_bytes() == b"1",
        _ => false,
    }
}

async fn register_push_device(
    State(state): State<PushState>,
    basis: Option<Extension<AccessBasis>>,
    request: Request,
) -> Response {
    let Some(cid) = linked_device_cid(basis) else {
        return linked_device_required();
    };
    let present = presentation_requested(request.headers());
    let body = match to_bytes(request.into_body(), REGISTER_BODY_LIMIT).await {
        Ok(body) => body,
        Err(_) => return push_request_invalid("request body must be valid JSON"),
    };
    let registration = match parse_registration(&body) {
        Ok(registration) => registration,
        Err(detail) => return push_request_invalid(detail),
    };
    let result = match registration {
        Registration::Ios {
            device_token,
            bundle_id,
            environment,
            push_key,
        } => state.registry.register_ios(
            &cid,
            device_token,
            bundle_id,
            environment,
            push_key,
            present,
        ),
        Registration::Android {
            endpoint,
            p256dh,
            auth,
            push_key,
        } => state
            .registry
            .register_android(&cid, endpoint, p256dh, auth, push_key, present),
    };
    match result {
        Ok((is_created, item)) => {
            let status = if is_created {
                StatusCode::CREATED
            } else {
                StatusCode::OK
            };
            (status, Json(item)).into_response()
        }
        Err(error) => push_registry_unavailable(error),
    }
}

async fn deregister_push_device(
    State(state): State<PushState>,
    basis: Option<Extension<AccessBasis>>,
    request: Request,
) -> Response {
    let Some(cid) = linked_device_cid(basis) else {
        return linked_device_required();
    };
    let body = match to_bytes(request.into_body(), REGISTER_BODY_LIMIT).await {
        Ok(body) => body,
        Err(_) => return push_request_invalid("request body must be valid JSON"),
    };
    let deregistration = match parse_deregistration(&body) {
        Ok(deregistration) => deregistration,
        Err(detail) => return push_request_invalid(detail),
    };
    let result = match deregistration {
        Deregistration::Ios { device_token } => state.registry.deregister_ios(&cid, &device_token),
        Deregistration::Android { endpoint } => state.registry.deregister_android(&cid, &endpoint),
    };
    match result {
        Ok(_) => StatusCode::NO_CONTENT.into_response(),
        Err(error) => push_registry_unavailable(error),
    }
}

async fn push_status(State(state): State<PushState>) -> Response {
    match state.registry.status() {
        Ok((items, total)) => Json(StatusResponse {
            items,
            total,
            cursor: None,
        })
        .into_response(),
        Err(error) => push_registry_unavailable(error),
    }
}

#[derive(Serialize)]
struct VapidKeyResponse {
    public_key: String,
}

async fn paired_alerts_get(
    State(state): State<PushState>,
    basis: Option<Extension<AccessBasis>>,
) -> Response {
    crate::pause::list_paired(&state.journal_root, basis).await
}

async fn paired_alerts_post(State(state): State<PushState>, request: Request) -> Response {
    crate::pause::set_paired(&state.journal_root, request).await
}

async fn push_vapid_key(State(state): State<PushState>) -> Response {
    match crate::vapid::read_vapid_key(&state.journal_root) {
        Ok(key) => Json(VapidKeyResponse {
            public_key: key.public_key_base64url(),
        })
        .into_response(),
        Err(crate::vapid::VapidLoadError::NotFound) => {
            #[cfg(test)]
            crate::vapid::trigger_test_absent_hook(&state.journal_root);

            let created_at_res = match now_rfc3339_utc() {
                Ok(t) => t,
                Err(e) => return push_registry_unavailable(e),
            };

            match crate::vapid::create_vapid_key(&state.journal_root, created_at_res) {
                Ok(key) => Json(VapidKeyResponse {
                    public_key: key.public_key_base64url(),
                })
                .into_response(),
                Err(error) => push_vapid_key_unavailable(error),
            }
        }
        Err(error) => push_vapid_key_unavailable(crate::vapid::VapidError::Load(error)),
    }
}

fn push_vapid_key_unavailable(error: crate::vapid::VapidError) -> Response {
    log::warn!("push-vapid.json unavailable: {error}");
    error_envelope(
        ReasonCode::PushVapidKeyUnavailable.as_str(),
        "Push VAPID key temporarily unavailable",
        "config/push-vapid.json is unavailable",
        StatusCode::SERVICE_UNAVAILABLE,
    )
    .into_response()
}

async fn push_test(State(state): State<PushState>) -> Response {
    #[cfg(test)]
    let now =
        crate::store::TEST_CLOCK.with(|cell| cell.borrow().unwrap_or_else(OffsetDateTime::now_utc));
    #[cfg(not(test))]
    let now = OffsetDateTime::now_utc();

    #[cfg(test)]
    let test_read_fault = crate::capability::get_test_read_fault();

    let handle = tokio::task::spawn_blocking(move || {
        #[cfg(test)]
        if test_read_fault {
            crate::capability::set_test_read_fault(true);
        }
        let res = execute_push_test(state, now);
        #[cfg(test)]
        if test_read_fault {
            crate::capability::clear_test_capability_hooks();
        }
        res
    });

    match handle.await {
        Ok(response) => response,
        Err(_) => push_registry_unavailable(PushStoreError::Clock),
    }
}

#[derive(Debug)]
pub(crate) enum Refused {
    RegistryUnavailable(PushStoreError),
    NoRecipient,
    LedgerUnavailable,
}

#[derive(Debug)]
pub(crate) enum DeliveryOutcome {
    Refused(Refused),
    Delivered(Vec<DeliveredItem>),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct DeliveredItem {
    pub item: TestItem,
    pub device_hash: String,
}

#[cfg(test)]
#[derive(Default)]
pub(crate) struct DeliveryProbe {
    pub opens: std::sync::Mutex<Vec<Option<String>>>,
    pub calls: std::sync::atomic::AtomicUsize,
    pub no_recipient: std::sync::atomic::AtomicUsize,
    pub journal: std::sync::Mutex<Option<PathBuf>>,
    pub file_ready: std::sync::atomic::AtomicBool,
}

#[cfg(test)]
thread_local! {
    static DELIVERY_PROBE: std::cell::RefCell<Option<std::sync::Arc<DeliveryProbe>>> =
        const { std::cell::RefCell::new(None) };
}

#[cfg(test)]
pub(crate) fn install_delivery_probe(probe: Option<std::sync::Arc<DeliveryProbe>>) {
    DELIVERY_PROBE.with(|cell| *cell.borrow_mut() = probe);
}

#[cfg(test)]
fn note_delivery_open(open: &Option<String>) {
    DELIVERY_PROBE.with(|cell| {
        let Some(probe) = cell.borrow().as_ref().cloned() else {
            return;
        };
        probe
            .calls
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        if let Ok(mut opens) = probe.opens.lock() {
            opens.push(open.clone());
        }
        if let Ok(journal) = probe.journal.lock()
            && let Some(journal) = journal.as_ref()
        {
            let ready = std::fs::read(journal.join("health/notifications.json"))
                .map(|bytes| !bytes.is_empty())
                .unwrap_or(false);
            probe
                .file_ready
                .store(ready, std::sync::atomic::Ordering::SeqCst);
        }
    });
}

#[cfg(test)]
fn note_delivery_no_recipient() {
    DELIVERY_PROBE.with(|cell| {
        let Some(probe) = cell.borrow().as_ref().cloned() else {
            return;
        };
        probe
            .no_recipient
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    });
}

#[derive(Debug)]
pub(crate) enum RecipientSnapshot {
    Selected(Vec<String>),
    NoneRegistered,
    Unreadable,
}

pub(crate) fn registration_hash(kind: &[u8], cid: &str, material: &str) -> String {
    let mut hasher = sha2::Sha256::new();
    sha2::Digest::update(&mut hasher, kind);
    sha2::Digest::update(&mut hasher, cid.as_bytes());
    sha2::Digest::update(&mut hasher, b"\0");
    sha2::Digest::update(&mut hasher, material.as_bytes());
    format!("{:x}", sha2::Digest::finalize(hasher))
}

/// Whether the push registry and authorization ledger can both be read without
/// store errors. Separate from pause state so a paired test distinguishes
/// unreadable stores (503) from pause-file refusals (409).
pub(crate) fn push_stores_readable(journal_root: &Path) -> bool {
    if PushRegistry::new(journal_root)
        .read_devices_locked()
        .is_err()
    {
        return false;
    }
    !matches!(
        read_authorized_clients(&journal_root.join("link/authorized_clients.json")),
        AuthorizedClientsRead::Unreadable
            | AuthorizedClientsRead::Malformed
            | AuthorizedClientsRead::DuplicateCid
    )
}

/// Authorized registration hashes, or why none can be chosen. This is the
/// commit snapshot. A later send intersects with whoever is still registered
/// and never adds a hash.
pub(crate) fn recipient_snapshot(journal_root: &Path) -> RecipientSnapshot {
    let paused = match crate::pause::paused_fingerprints(journal_root) {
        Err(()) => return RecipientSnapshot::Unreadable,
        Ok(paused) => paused,
    };
    let registry = PushRegistry::new(journal_root);
    let (loaded_devices, _) = match registry.read_devices_locked() {
        Ok(devices) => devices,
        Err(_) => return RecipientSnapshot::Unreadable,
    };
    if loaded_devices.is_empty() {
        return RecipientSnapshot::NoneRegistered;
    }
    let read_state = read_authorized_clients(&journal_root.join("link/authorized_clients.json"));
    let authorized_cids: HashSet<String> = match read_state {
        AuthorizedClientsRead::Unreadable
        | AuthorizedClientsRead::Malformed
        | AuthorizedClientsRead::DuplicateCid => return RecipientSnapshot::Unreadable,
        AuthorizedClientsRead::Present(clients) => clients
            .into_iter()
            .map(|client| client.fingerprint)
            .collect(),
        _ => HashSet::new(),
    };
    let mut hashes = Vec::new();
    for device in loaded_devices {
        match device {
            StoredDevice::Ios {
                cid, device_token, ..
            } if authorized_cids.contains(&cid) && !paused.contains(&cid) => {
                hashes.push(registration_hash(b"ios\0", &cid, &device_token));
            }
            StoredDevice::Android { cid, endpoint, .. }
                if authorized_cids.contains(&cid) && !paused.contains(&cid) =>
            {
                hashes.push(registration_hash(b"android\0", &cid, &endpoint));
            }
            _ => {}
        }
    }
    if hashes.is_empty() {
        RecipientSnapshot::NoneRegistered
    } else {
        RecipientSnapshot::Selected(hashes)
    }
}

pub(crate) fn reason_is_transient(reason: &str) -> bool {
    matches!(
        reason,
        "relay_timeout"
            | "relay_unreachable"
            | "endpoint_timeout"
            | "endpoint_unreachable"
            | "relay_response_unverifiable"
    ) || rejected_status_is_transient(reason)
}

fn rejected_status_is_transient(reason: &str) -> bool {
    let rest = reason
        .strip_prefix("relay_rejected_")
        .or_else(|| reason.strip_prefix("endpoint_rejected_"));
    let Some(rest) = rest else {
        return false;
    };
    let Ok(status) = rest.parse::<u16>() else {
        return false;
    };
    status == 408 || status == 429 || (500..600).contains(&status)
}

pub(crate) fn deliver_notification(
    journal_root: &Path,
    portal_base: &str,
    now: OffsetDateTime,
    notification: &Notification,
    transport: &dyn RelayTransport,
    only_failed: Option<&HashSet<String>>,
) -> DeliveryOutcome {
    #[cfg(test)]
    note_delivery_open(&notification.open);
    let registry = PushRegistry::new(journal_root);
    let (loaded_devices, grants) = match registry.read_devices_locked() {
        Ok(res) => res,
        Err(error) => return DeliveryOutcome::Refused(Refused::RegistryUnavailable(error)),
    };

    if loaded_devices.is_empty() {
        #[cfg(test)]
        note_delivery_no_recipient();
        return DeliveryOutcome::Refused(Refused::NoRecipient);
    }

    let read_state = read_authorized_clients(&journal_root.join("link/authorized_clients.json"));
    match read_state {
        AuthorizedClientsRead::Unreadable
        | AuthorizedClientsRead::Malformed
        | AuthorizedClientsRead::DuplicateCid => {
            return DeliveryOutcome::Refused(Refused::LedgerUnavailable);
        }
        _ => {}
    }

    let authorized_cids: HashSet<String> = match read_state {
        AuthorizedClientsRead::Present(clients) => {
            clients.into_iter().map(|c| c.fingerprint).collect()
        }
        _ => HashSet::new(),
    };

    let mut to_dispatch_ios = Vec::new();
    let mut to_dispatch_android = Vec::new();

    for device in loaded_devices {
        match device {
            StoredDevice::Ios {
                cid,
                device_token,
                bundle_id,
                environment,
                push_key,
                registered_at,
            } => {
                if authorized_cids.contains(&cid) {
                    let capable = grants.iter().any(|g| {
                        grant_matches(
                            g,
                            PushPlatform::Ios,
                            &cid,
                            &device_token,
                            &push_key,
                            &registered_at,
                        )
                    });
                    let device_hash = registration_hash(b"ios\0", &cid, &device_token);

                    if let Some(failed_set) = only_failed
                        && !failed_set.contains(&device_hash)
                    {
                        continue;
                    }

                    let target = mask_target(&device_token);
                    to_dispatch_ios.push((
                        cid,
                        device_token,
                        bundle_id,
                        environment,
                        push_key,
                        target,
                        device_hash,
                        capable,
                    ));
                }
            }
            StoredDevice::Android {
                cid,
                endpoint,
                p256dh,
                auth,
                push_key,
                registered_at,
            } => {
                if authorized_cids.contains(&cid) {
                    let capable = grants.iter().any(|g| {
                        grant_matches(
                            g,
                            PushPlatform::Android,
                            &cid,
                            &endpoint,
                            &push_key,
                            &registered_at,
                        )
                    });
                    let device_hash = registration_hash(b"android\0", &cid, &endpoint);

                    if let Some(failed_set) = only_failed
                        && !failed_set.contains(&device_hash)
                    {
                        continue;
                    }

                    to_dispatch_android.push((
                        cid,
                        endpoint,
                        p256dh,
                        auth,
                        push_key,
                        device_hash,
                        capable,
                    ));
                }
            }
        }
    }

    if to_dispatch_ios.is_empty() && to_dispatch_android.is_empty() {
        if only_failed.is_some() {
            return DeliveryOutcome::Delivered(Vec::new());
        }
        return DeliveryOutcome::Refused(Refused::NoRecipient);
    }

    let mut delivered_items = Vec::new();

    // 1. Android VAPID key preparation if Android recipients present
    let vapid_key = if !to_dispatch_android.is_empty() {
        match crate::vapid::read_vapid_key(journal_root) {
            Ok(key) => Some(key),
            Err(e) => {
                log::warn!("could not read push VAPID key for test delivery: {e:?}");
                None
            }
        }
    } else {
        None
    };

    // 2. Dispatch iOS devices
    if !to_dispatch_ios.is_empty() {
        let ios_items = dispatch_ios_push_tests_inner(
            journal_root,
            portal_base,
            transport,
            &to_dispatch_ios,
            now,
            notification,
        );
        delivered_items.extend(ios_items);
    }

    // 3. Dispatch Android devices
    if !to_dispatch_android.is_empty() {
        for (_cid, endpoint, p256dh_b64, auth_b64, push_key, dev_hash, capable) in
            to_dispatch_android
        {
            let (target, origin) = match crate::endpoint::endpoint_target(&endpoint) {
                Some((host, Some(port))) => {
                    let origin = format!("https://{host}:{port}");
                    (host, origin)
                }
                Some((host, None)) => {
                    let origin = format!("https://{host}");
                    (host, origin)
                }
                None => {
                    delivered_items.push(DeliveredItem {
                        item: TestItem {
                            platform: PushPlatform::Android,
                            target: "invalid".to_owned(),
                            outcome: "failed".to_owned(),
                            reason: Some("endpoint_invalid".to_owned()),
                        },
                        device_hash: dev_hash,
                    });
                    continue;
                }
            };

            let Some(vapid) = vapid_key.as_ref() else {
                delivered_items.push(DeliveredItem {
                    item: TestItem {
                        platform: PushPlatform::Android,
                        target,
                        outcome: "failed".to_owned(),
                        reason: Some("vapid_key_unavailable".to_owned()),
                    },
                    device_hash: dev_hash,
                });
                continue;
            };

            let sealed = match seal_for_recipient(&push_key, notification, capable) {
                Ok(s) => s,
                Err(_) => {
                    delivered_items.push(DeliveredItem {
                        item: TestItem {
                            platform: PushPlatform::Android,
                            target,
                            outcome: "failed".to_owned(),
                            reason: Some("unspecified".to_owned()),
                        },
                        device_hash: dev_hash,
                    });
                    continue;
                }
            };

            let p256dh_bytes: [u8; 65] = match base64::engine::general_purpose::URL_SAFE_NO_PAD
                .decode(&p256dh_b64)
                .ok()
                .and_then(|v| v.try_into().ok())
            {
                Some(b) => b,
                None => {
                    delivered_items.push(DeliveredItem {
                        item: TestItem {
                            platform: PushPlatform::Android,
                            target,
                            outcome: "failed".to_owned(),
                            reason: Some("encrypt_failed".to_owned()),
                        },
                        device_hash: dev_hash,
                    });
                    continue;
                }
            };

            let auth_bytes: [u8; 16] = match base64::engine::general_purpose::URL_SAFE_NO_PAD
                .decode(&auth_b64)
                .ok()
                .and_then(|v| v.try_into().ok())
            {
                Some(b) => b,
                None => {
                    delivered_items.push(DeliveredItem {
                        item: TestItem {
                            platform: PushPlatform::Android,
                            target,
                            outcome: "failed".to_owned(),
                            reason: Some("encrypt_failed".to_owned()),
                        },
                        device_hash: dev_hash,
                    });
                    continue;
                }
            };

            let encrypted_body = match crate::web_push::encrypt_web_push(
                &p256dh_bytes,
                &auth_bytes,
                sealed.as_bytes(),
            ) {
                Ok(b) => b,
                Err(_) => {
                    delivered_items.push(DeliveredItem {
                        item: TestItem {
                            platform: PushPlatform::Android,
                            target,
                            outcome: "failed".to_owned(),
                            reason: Some("encrypt_failed".to_owned()),
                        },
                        device_hash: dev_hash,
                    });
                    continue;
                }
            };

            let jwt = match vapid.sign_jwt(&origin, now.unix_timestamp()) {
                Ok(j) => j,
                Err(_) => {
                    delivered_items.push(DeliveredItem {
                        item: TestItem {
                            platform: PushPlatform::Android,
                            target,
                            outcome: "failed".to_owned(),
                            reason: Some("vapid_key_unavailable".to_owned()),
                        },
                        device_hash: dev_hash,
                    });
                    continue;
                }
            };

            let auth_header_val = format!("vapid t={jwt}, k={}", vapid.public_key_base64url());
            let headers = [
                ("Content-Encoding", "aes128gcm"),
                ("Content-Type", "application/octet-stream"),
                ("TTL", "86400"),
                ("Urgency", "high"),
                ("Authorization", auth_header_val.as_str()),
            ];

            match transport.post_bytes(&endpoint, &headers, &encrypted_body) {
                Ok(status) if (200..=299).contains(&status) => {
                    delivered_items.push(DeliveredItem {
                        item: TestItem {
                            platform: PushPlatform::Android,
                            target,
                            outcome: "sent".to_owned(),
                            reason: None,
                        },
                        device_hash: dev_hash,
                    });
                }
                Ok(404) | Ok(410) => {
                    delivered_items.push(DeliveredItem {
                        item: TestItem {
                            platform: PushPlatform::Android,
                            target,
                            outcome: "revoked".to_owned(),
                            reason: None,
                        },
                        device_hash: dev_hash,
                    });
                }
                Ok(status) => {
                    delivered_items.push(DeliveredItem {
                        item: TestItem {
                            platform: PushPlatform::Android,
                            target,
                            outcome: "failed".to_owned(),
                            reason: Some(format!("endpoint_rejected_{status}")),
                        },
                        device_hash: dev_hash,
                    });
                }
                Err(RelayFault::Timeout) => {
                    delivered_items.push(DeliveredItem {
                        item: TestItem {
                            platform: PushPlatform::Android,
                            target,
                            outcome: "failed".to_owned(),
                            reason: Some("endpoint_timeout".to_owned()),
                        },
                        device_hash: dev_hash,
                    });
                }
                Err(_) => {
                    delivered_items.push(DeliveredItem {
                        item: TestItem {
                            platform: PushPlatform::Android,
                            target,
                            outcome: "failed".to_owned(),
                            reason: Some("endpoint_unreachable".to_owned()),
                        },
                        device_hash: dev_hash,
                    });
                }
            }
        }
    }

    let sent = delivered_items
        .iter()
        .filter(|i| i.item.outcome == "sent")
        .count();
    let revoked = delivered_items
        .iter()
        .filter(|i| i.item.outcome == "revoked")
        .count();
    let failed = delivered_items
        .iter()
        .filter(|i| i.item.outcome == "failed")
        .count();

    if revoked > 0 || failed > 0 {
        let mut reasons = Vec::new();
        for item in &delivered_items {
            if let Some(r) = item.item.reason.as_deref()
                && !reasons.contains(&r)
            {
                reasons.push(r);
            }
        }
        let reasons_str = if reasons.is_empty() {
            "-".to_owned()
        } else {
            reasons.join(",")
        };
        log::warn!(
            "push test delivery sent={sent} revoked={revoked} failed={failed} reasons={reasons_str}"
        );
    }

    DeliveryOutcome::Delivered(delivered_items)
}

/// Send a test to the one registration `paired_registration_allowed` just
/// accepted. The check runs again immediately before the transport, and a
/// false result posts to nobody.
pub(crate) fn deliver_one_registration(
    journal_root: &Path,
    portal_base: &str,
    now: OffsetDateTime,
    notification: &Notification,
    transport: &dyn RelayTransport,
    fingerprint: &str,
) -> DeliveryOutcome {
    if !crate::pause::paired_registration_allowed(journal_root, fingerprint) {
        return DeliveryOutcome::Refused(Refused::NoRecipient);
    }
    let Some(hash) = one_registration_hash(journal_root, fingerprint) else {
        return DeliveryOutcome::Refused(Refused::NoRecipient);
    };
    let only = HashSet::from([hash]);
    deliver_notification(
        journal_root,
        portal_base,
        now,
        notification,
        transport,
        Some(&only),
    )
}

fn one_registration_hash(journal_root: &Path, fingerprint: &str) -> Option<String> {
    let (devices, _) = PushRegistry::new(journal_root).read_devices_locked().ok()?;
    let mut hashes = devices.into_iter().filter_map(|device| match device {
        StoredDevice::Ios {
            cid, device_token, ..
        } if cid == fingerprint => Some(registration_hash(b"ios\0", &cid, &device_token)),
        StoredDevice::Android { cid, endpoint, .. } if cid == fingerprint => {
            Some(registration_hash(b"android\0", &cid, &endpoint))
        }
        _ => None,
    });
    let hash = hashes.next()?;
    if hashes.next().is_some() {
        None
    } else {
        Some(hash)
    }
}

pub(crate) const TEST_ALERT_TITLE: &str = "solstone";
pub(crate) const TEST_ALERT_BODY: &str = "test notification from your journal.";

fn execute_push_test(state: PushState, now: OffsetDateTime) -> Response {
    let notification = Notification {
        at: now,
        kind: "test".to_owned(),
        title: TEST_ALERT_TITLE.to_owned(),
        body: TEST_ALERT_BODY.to_owned(),
        open: None,
    };

    let allow = crate::pause::test_allowlist(&state.journal_root);
    let outcome = deliver_notification(
        &state.journal_root,
        &state.portal_base,
        now,
        &notification,
        &*state.transport,
        allow.as_ref(),
    );

    match outcome {
        DeliveryOutcome::Refused(Refused::RegistryUnavailable(error)) => {
            push_registry_unavailable(error)
        }
        DeliveryOutcome::Refused(Refused::NoRecipient) => feature_unavailable_no_devices(),
        DeliveryOutcome::Refused(Refused::LedgerUnavailable) => error_envelope(
            ReasonCode::PushLedgerUnavailable.as_str(),
            "Push ledger unavailable",
            "the authorization ledger is unreadable",
            StatusCode::SERVICE_UNAVAILABLE,
        )
        .into_response(),
        DeliveryOutcome::Delivered(delivered_items) => {
            let items: Vec<TestItem> = delivered_items.into_iter().map(|d| d.item).collect();
            let total = items.len();
            (
                StatusCode::OK,
                Json(TestResponse {
                    items,
                    total,
                    cursor: None,
                }),
            )
                .into_response()
        }
    }
}

#[derive(Serialize)]
struct RelayEnrollmentRequest<'a> {
    assertion: &'a str,
    ca_pubkey: &'a str,
    instance_id: &'a str,
}

#[derive(Deserialize)]
struct RelayEnrollmentResponse {
    token: String,
    token_type: String,
    instance_id: String,
}

fn is_valid_relay_token(token: &str) -> bool {
    !token.is_empty()
        && token.len() <= 4096
        && token
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.' || c == '-')
}

fn obtain_relay_token_inner(
    journal_root: &Path,
    portal_base: &str,
    transport: &dyn RelayTransport,
    wall_unix_seconds: i64,
) -> Result<String, String> {
    let committed = match solstone_core_sol_link::committed::load_committed_identity(journal_root) {
        Ok(c) => c,
        Err(_) => {
            return Err("identity_unavailable".to_owned());
        }
    };

    let assertion = match solstone_core_sol_link::home_reach::sign_home_reach_assertion(
        "push.relay.enroll",
        &committed,
        wall_unix_seconds,
    ) {
        Ok(a) => a,
        Err(_) => {
            return Err("identity_unavailable".to_owned());
        }
    };

    let enroll_url = format!("{}/reach/push/relay-token", portal_base);
    let enroll_body = match serde_json::to_vec(&RelayEnrollmentRequest {
        assertion: &assertion.compact,
        ca_pubkey: &assertion.ca_pubkey_pem,
        instance_id: committed.instance_id(),
    }) {
        Ok(b) => b,
        Err(_) => return Err("identity_unavailable".to_owned()),
    };

    let reply = match transport.post_json(&enroll_url, &enroll_body, None) {
        Ok(r) => r,
        Err(_) => return Err("relay_unreachable".to_owned()),
    };

    if reply.status == 401 || reply.status == 403 {
        return Err("relay_enrollment_rejected".to_owned());
    }
    if reply.status != 200 {
        return Err(format!("relay_rejected_{}", reply.status));
    }

    let parsed: RelayEnrollmentResponse = match serde_json::from_slice(&reply.body) {
        Ok(p) => p,
        Err(_) => return Err("relay_refused".to_owned()),
    };

    if parsed.token_type != "Bearer"
        || parsed.instance_id != committed.instance_id()
        || !is_valid_relay_token(&parsed.token)
    {
        return Err("relay_refused".to_owned());
    }

    Ok(parsed.token)
}

#[derive(Serialize)]
struct DispatchRequest<'a> {
    devices: Vec<DispatchDeviceItem<'a>>,
}

#[derive(Serialize)]
struct DispatchDeviceItem<'a> {
    envelope: &'a SealedEnvelope,
    environment: &'static str,
    token: &'a str,
}

#[derive(Deserialize)]
struct DispatchResponse {
    results: Vec<DispatchResultItem>,
}

#[derive(Deserialize)]
struct DispatchResultItem {
    token: String,
    outcome: String,
    #[serde(default)]
    reason: Option<String>,
}

#[allow(clippy::type_complexity)]
fn dispatch_ios_push_tests_inner(
    journal_root: &Path,
    portal_base: &str,
    transport: &dyn RelayTransport,
    devices: &[(
        String,
        String,
        String,
        PushEnvironment,
        PushKey,
        String,
        String,
        bool,
    )],
    now: OffsetDateTime,
    notification: &Notification,
) -> Vec<DeliveredItem> {
    let token = match obtain_relay_token_inner(
        journal_root,
        portal_base,
        transport,
        now.unix_timestamp(),
    ) {
        Ok(token) => token,
        Err(reason) => {
            return devices
                .iter()
                .map(|(_, _, _, _, _, target, dev_hash, _)| DeliveredItem {
                    item: TestItem {
                        platform: PushPlatform::Ios,
                        target: target.clone(),
                        outcome: "failed".to_owned(),
                        reason: Some(reason.clone()),
                    },
                    device_hash: dev_hash.clone(),
                })
                .collect();
        }
    };

    let mut results = Vec::new();

    for chunk in devices.chunks(DISPATCH_BATCH_SIZE) {
        let mut sealed_envelopes = Vec::new();
        let mut chunk_to_send = Vec::new();
        let mut batch_results = Vec::new();

        for (_cid, token_str, _bundle, env, key, target, dev_hash, capable) in chunk {
            match seal_for_recipient(key, notification, *capable) {
                Ok(sealed) => {
                    sealed_envelopes.push(sealed);
                    let env_str = match env {
                        PushEnvironment::Development => "sandbox",
                        PushEnvironment::Production => "production",
                    };
                    chunk_to_send.push((
                        target.clone(),
                        token_str.as_str(),
                        env_str,
                        dev_hash.clone(),
                    ));
                }
                Err(err) => {
                    log::warn!("failed to seal push test envelope: {err}");
                    batch_results.push(DeliveredItem {
                        item: TestItem {
                            platform: PushPlatform::Ios,
                            target: target.clone(),
                            outcome: "failed".to_owned(),
                            reason: Some("unspecified".to_owned()),
                        },
                        device_hash: dev_hash.clone(),
                    });
                }
            }
        }

        if !chunk_to_send.is_empty() {
            let dispatch_items: Vec<DispatchDeviceItem<'_>> = chunk_to_send
                .iter()
                .zip(sealed_envelopes.iter())
                .map(|((_, token_str, env_str, _), sealed)| DispatchDeviceItem {
                    envelope: sealed,
                    environment: env_str,
                    token: token_str,
                })
                .collect();

            let dispatch_url = format!("{}/push/dispatch", portal_base);
            let dispatch_body = serde_json::to_vec(&DispatchRequest {
                devices: dispatch_items,
            })
            .unwrap_or_default();

            let batch_tokens: Vec<&str> = chunk_to_send
                .iter()
                .map(|(_, token_str, _, _)| *token_str)
                .collect();

            match transport.post_json(&dispatch_url, &dispatch_body, Some(&token)) {
                Ok(reply) if reply.status == 200 => {
                    let parsed: Result<DispatchResponse, _> = serde_json::from_slice(&reply.body);
                    match parsed {
                        Ok(resp) if resp.results.len() == chunk_to_send.len() => {
                            let valid = resp.results.iter().zip(chunk_to_send.iter()).all(
                                |(res_item, (_, dev_token, _, _))| {
                                    res_item.token == *dev_token
                                        && matches!(
                                            res_item.outcome.as_str(),
                                            "sent" | "revoked" | "failed"
                                        )
                                },
                            );
                            if valid {
                                for (res_item, (target, _, _, dev_hash)) in
                                    resp.results.into_iter().zip(chunk_to_send)
                                {
                                    let reason = res_item
                                        .reason
                                        .as_deref()
                                        .map(|r| sanitize_reason(r, &batch_tokens));
                                    batch_results.push(DeliveredItem {
                                        item: TestItem {
                                            platform: PushPlatform::Ios,
                                            target,
                                            outcome: res_item.outcome,
                                            reason,
                                        },
                                        device_hash: dev_hash,
                                    });
                                }
                            } else {
                                for (target, _, _, dev_hash) in chunk_to_send {
                                    batch_results.push(DeliveredItem {
                                        item: TestItem {
                                            platform: PushPlatform::Ios,
                                            target,
                                            outcome: "failed".to_owned(),
                                            reason: Some("relay_response_unverifiable".to_owned()),
                                        },
                                        device_hash: dev_hash,
                                    });
                                }
                            }
                        }
                        _ => {
                            for (target, _, _, dev_hash) in chunk_to_send {
                                batch_results.push(DeliveredItem {
                                    item: TestItem {
                                        platform: PushPlatform::Ios,
                                        target,
                                        outcome: "failed".to_owned(),
                                        reason: Some("relay_response_unverifiable".to_owned()),
                                    },
                                    device_hash: dev_hash,
                                });
                            }
                        }
                    }
                }
                Ok(reply) => {
                    let reason = format!("relay_rejected_{}", reply.status);
                    for (target, _, _, dev_hash) in chunk_to_send {
                        batch_results.push(DeliveredItem {
                            item: TestItem {
                                platform: PushPlatform::Ios,
                                target,
                                outcome: "failed".to_owned(),
                                reason: Some(reason.clone()),
                            },
                            device_hash: dev_hash,
                        });
                    }
                }
                Err(RelayFault::Timeout) => {
                    for (target, _, _, dev_hash) in chunk_to_send {
                        batch_results.push(DeliveredItem {
                            item: TestItem {
                                platform: PushPlatform::Ios,
                                target,
                                outcome: "failed".to_owned(),
                                reason: Some("relay_timeout".to_owned()),
                            },
                            device_hash: dev_hash,
                        });
                    }
                }
                Err(_) => {
                    for (target, _, _, dev_hash) in chunk_to_send {
                        batch_results.push(DeliveredItem {
                            item: TestItem {
                                platform: PushPlatform::Ios,
                                target,
                                outcome: "failed".to_owned(),
                                reason: Some("relay_unreachable".to_owned()),
                            },
                            device_hash: dev_hash,
                        });
                    }
                }
            }
        }

        results.extend(batch_results);
    }

    results
}

fn feature_unavailable_no_devices() -> Response {
    error_envelope(
        ReasonCode::FeatureUnavailable.as_str(),
        "Push test unavailable",
        "no devices to reach",
        StatusCode::SERVICE_UNAVAILABLE,
    )
    .into_response()
}

fn linked_device_cid(basis: Option<Extension<AccessBasis>>) -> Option<LinkedDeviceCid> {
    let Some(Extension(AccessBasis::LinkedDevice { cid, .. })) = basis else {
        return None;
    };
    Some(cid)
}

#[derive(Debug)]
pub(crate) enum Registration {
    Ios {
        device_token: String,
        bundle_id: String,
        environment: PushEnvironment,
        push_key: PushKey,
    },
    Android {
        endpoint: String,
        p256dh: String,
        auth: String,
        push_key: PushKey,
    },
}

#[derive(Debug)]
pub(crate) enum Deregistration {
    Ios { device_token: String },
    Android { endpoint: String },
}

fn parse_registration(body: &[u8]) -> Result<Registration, String> {
    let value: Value =
        serde_json::from_slice(body).map_err(|_| "request body must be valid JSON".to_owned())?;
    let object = value
        .as_object()
        .ok_or_else(|| "request body must be a JSON object".to_owned())?;

    let platform_val = object
        .get("platform")
        .and_then(Value::as_str)
        .ok_or_else(|| {
            if !object.contains_key("platform") {
                "missing field `platform`".to_owned()
            } else {
                "invalid `platform`".to_owned()
            }
        })?;

    let platform =
        PushPlatform::parse(platform_val).ok_or_else(|| "invalid `platform`".to_owned())?;

    match platform {
        PushPlatform::Ios => {
            for key in object.keys() {
                if !matches!(
                    key.as_str(),
                    "platform" | "device_token" | "bundle_id" | "environment" | "push_key"
                ) {
                    return Err(format!("unknown field `{key}`"));
                }
            }

            for required in [
                "platform",
                "device_token",
                "bundle_id",
                "environment",
                "push_key",
            ] {
                if !object.contains_key(required) {
                    return Err(format!("missing field `{required}`"));
                }
            }

            let device_token = object
                .get("device_token")
                .and_then(Value::as_str)
                .ok_or_else(|| "invalid `device_token`".to_owned())?;
            if !device_token_is_valid(device_token) {
                return Err("invalid `device_token`".to_owned());
            }

            let bundle_id = object
                .get("bundle_id")
                .and_then(Value::as_str)
                .ok_or_else(|| "invalid `bundle_id`".to_owned())?;
            if bundle_id.trim().is_empty() {
                return Err("invalid `bundle_id`".to_owned());
            }

            let environment_str = object
                .get("environment")
                .and_then(Value::as_str)
                .ok_or_else(|| "invalid `environment`".to_owned())?;
            let environment = PushEnvironment::parse(environment_str)
                .ok_or_else(|| "invalid `environment`".to_owned())?;

            let push_key_str = object
                .get("push_key")
                .and_then(Value::as_str)
                .ok_or_else(|| "invalid `push_key`".to_owned())?;
            let push_key = PushKey::from_base64url(push_key_str)
                .map_err(|_| "invalid `push_key`".to_owned())?;

            Ok(Registration::Ios {
                device_token: device_token.to_owned(),
                bundle_id: bundle_id.to_owned(),
                environment,
                push_key,
            })
        }
        PushPlatform::Android => {
            for key in object.keys() {
                if !matches!(
                    key.as_str(),
                    "platform" | "endpoint" | "p256dh" | "auth" | "push_key"
                ) {
                    return Err(format!("unknown field `{key}`"));
                }
            }

            for required in ["platform", "endpoint", "p256dh", "auth", "push_key"] {
                if !object.contains_key(required) {
                    return Err(format!("missing field `{required}`"));
                }
            }

            let endpoint = object
                .get("endpoint")
                .and_then(Value::as_str)
                .ok_or_else(|| "invalid `endpoint`".to_owned())?;
            if crate::endpoint::endpoint_target(endpoint).is_none() {
                return Err("invalid `endpoint`".to_owned());
            }

            let p256dh = object
                .get("p256dh")
                .and_then(Value::as_str)
                .ok_or_else(|| "invalid `p256dh`".to_owned())?;
            if p256dh.len() != 87 {
                return Err("invalid `p256dh`".to_owned());
            }
            let p256dh_bytes = base64::engine::general_purpose::URL_SAFE_NO_PAD
                .decode(p256dh)
                .map_err(|_| "invalid `p256dh`".to_owned())?;
            if p256dh_bytes.len() != 65 || p256dh_bytes[0] != 0x04 {
                return Err("invalid `p256dh`".to_owned());
            }
            if p256::PublicKey::from_sec1_bytes(&p256dh_bytes).is_err() {
                return Err("invalid `p256dh`".to_owned());
            }

            let auth = object
                .get("auth")
                .and_then(Value::as_str)
                .ok_or_else(|| "invalid `auth`".to_owned())?;
            if auth.len() != 22 {
                return Err("invalid `auth`".to_owned());
            }
            let auth_bytes = base64::engine::general_purpose::URL_SAFE_NO_PAD
                .decode(auth)
                .map_err(|_| "invalid `auth`".to_owned())?;
            if auth_bytes.len() != 16 {
                return Err("invalid `auth`".to_owned());
            }

            let push_key_str = object
                .get("push_key")
                .and_then(Value::as_str)
                .ok_or_else(|| "invalid `push_key`".to_owned())?;
            let push_key = PushKey::from_base64url(push_key_str)
                .map_err(|_| "invalid `push_key`".to_owned())?;

            Ok(Registration::Android {
                endpoint: endpoint.to_owned(),
                p256dh: p256dh.to_owned(),
                auth: auth.to_owned(),
                push_key,
            })
        }
    }
}

fn parse_deregistration(body: &[u8]) -> Result<Deregistration, String> {
    let value: Value =
        serde_json::from_slice(body).map_err(|_| "request body must be valid JSON".to_owned())?;
    let object = value
        .as_object()
        .ok_or_else(|| "request body must be a JSON object".to_owned())?;

    let platform_val = object
        .get("platform")
        .and_then(Value::as_str)
        .ok_or_else(|| {
            if !object.contains_key("platform") {
                "missing field `platform`".to_owned()
            } else {
                "invalid `platform`".to_owned()
            }
        })?;

    let platform =
        PushPlatform::parse(platform_val).ok_or_else(|| "invalid `platform`".to_owned())?;

    match platform {
        PushPlatform::Ios => {
            for key in object.keys() {
                if !matches!(key.as_str(), "platform" | "device_token") {
                    return Err(format!("unknown field `{key}`"));
                }
            }

            for required in ["platform", "device_token"] {
                if !object.contains_key(required) {
                    return Err(format!("missing field `{required}`"));
                }
            }

            let device_token = object
                .get("device_token")
                .and_then(Value::as_str)
                .ok_or_else(|| "invalid `device_token`".to_owned())?;
            if !device_token_is_valid(device_token) {
                return Err("invalid `device_token`".to_owned());
            }

            Ok(Deregistration::Ios {
                device_token: device_token.to_owned(),
            })
        }
        PushPlatform::Android => {
            for key in object.keys() {
                if !matches!(key.as_str(), "platform" | "endpoint") {
                    return Err(format!("unknown field `{key}`"));
                }
            }

            for required in ["platform", "endpoint"] {
                if !object.contains_key(required) {
                    return Err(format!("missing field `{required}`"));
                }
            }

            let endpoint = object
                .get("endpoint")
                .and_then(Value::as_str)
                .ok_or_else(|| "invalid `endpoint`".to_owned())?;
            if crate::endpoint::endpoint_target(endpoint).is_none() {
                return Err("invalid `endpoint`".to_owned());
            }

            Ok(Deregistration::Android {
                endpoint: endpoint.to_owned(),
            })
        }
    }
}

fn now_rfc3339_utc() -> Result<String, PushStoreError> {
    #[cfg(test)]
    let now = crate::store::TEST_CLOCK.with(|c| c.borrow().unwrap_or_else(OffsetDateTime::now_utc));
    #[cfg(not(test))]
    let now = OffsetDateTime::now_utc();

    now.format(&time::format_description::well_known::Rfc3339)
        .map_err(|_| PushStoreError::Clock)
}

fn linked_device_required() -> Response {
    error_envelope(
        ReasonCode::LinkedDeviceRequired.as_str(),
        "Linked device required",
        "a linked device identity is required",
        StatusCode::FORBIDDEN,
    )
    .into_response()
}

fn push_request_invalid(detail: impl Into<String>) -> Response {
    error_envelope(
        ReasonCode::PushRequestInvalid.as_str(),
        "Push request refused",
        detail,
        StatusCode::BAD_REQUEST,
    )
    .into_response()
}

fn push_registry_unavailable(error: PushStoreError) -> Response {
    log::warn!("push registry unavailable: {error}");
    error_envelope(
        ReasonCode::PushRegistryUnavailable.as_str(),
        "Push registry temporarily unavailable",
        "the push device registry is unavailable; try again shortly",
        StatusCode::SERVICE_UNAVAILABLE,
    )
    .into_response()
}

#[cfg(test)]
pub(crate) fn load_registration_for_test(body: &[u8]) -> Result<Registration, String> {
    parse_registration(body)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::io;
    use std::path::Path;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use axum::body::{Body, to_bytes};
    use axum::http::{Request, StatusCode, header};
    use base64::Engine as _;
    use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
    use log::Level;
    use serde_json::{Value, json};
    use solstone_core_convey_http::identity::{AccessBasis, Carrier, LinkedDeviceCid};
    use tempfile::TempDir;
    use time::OffsetDateTime;
    use tower::ServiceExt;

    use super::{
        DeliveryOutcome, TEST_ALERT_BODY, TEST_ALERT_TITLE, api_router, api_router_with_transport,
        deliver_notification,
    };
    use crate::envelope::{Notification, PushKey, open_envelope};
    use crate::model::PushPlatform;
    use crate::relay::{RelayFault, RelayReply, RelayTransport};
    use crate::store::set_test_clock;
    use crate::test_log;

    const CID_A: &str = "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const CID_B: &str = "sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    const TOKEN_A1: &str = "0123456789abcdef";
    const TOKEN_A2: &str = "fedcba9876543210";
    const VALID_KEY_B64: &str = "KioqKioqKioqKioqKioqKioqKioqKioqKioqKioqKio"; // 42 repeat 32 url-safe unpadded
    const PORTAL_URL: &str = "https://portal.solstone.test";

    fn basis(cid: &str) -> AccessBasis {
        AccessBasis::LinkedDevice {
            carrier: Carrier::Direct,
            cid: LinkedDeviceCid::try_from(cid).expect("fixture CID"),
            leaf_spki: vec![0x30, 0x00],
        }
    }

    fn root() -> TempDir {
        TempDir::new_in("/var/tmp").expect("journal root")
    }

    fn fresh_root() -> TempDir {
        root()
    }

    fn setup_authorized_client(root: &Path, cid: &str) {
        setup_authorized_client_with_role(
            root,
            cid,
            solstone_core_sol_link::ledger::ClientRole::Roleless,
        );
    }

    fn setup_authorized_client_with_role(
        root: &Path,
        cid: &str,
        role: solstone_core_sol_link::ledger::ClientRole,
    ) {
        let ca_dir = root.join("link/ca");
        if !ca_dir.exists() {
            let ca = solstone_core_sol_link::ca::generate_ca().expect("ca");
            let spki_der = ca.spki_der().to_vec();
            let instance_id = solstone_core_sol_link::ca::jid_from_spki(&spki_der).expect("jid");
            fs::create_dir_all(&ca_dir).expect("ca dir");
            fs::write(ca_dir.join("cert.pem"), ca.certificate_pem()).expect("cert");
            fs::write(ca_dir.join("private.pem"), ca.private_key_pem()).expect("key");
            fs::write(
                root.join("link/state.json"),
                format!(r#"{{"instance_id":"{instance_id}","home_label":"Test Home"}}"#),
            )
            .expect("state");
        }

        let mut ledger = solstone_core_sol_link::ledger::AuthorizationLedger::new(root);
        let entry = solstone_core_sol_link::ledger::ClientEntry::new(
            cid,
            "Test Device",
            "2026-09-24T00:00:00Z",
            "inst-1",
            role,
        );
        let _ = ledger.add(entry);
    }

    type RecordedCall = (String, Vec<u8>, Option<String>);
    type RecordedBytesCall = (String, Vec<(String, String)>, Vec<u8>);

    #[derive(Default)]
    struct MockTransport {
        calls: Mutex<Vec<RecordedCall>>,
        bytes_calls: Mutex<Vec<RecordedBytesCall>>,
        enroll_response: Mutex<Option<Result<RelayReply, RelayFault>>>,
        dispatch_response: Mutex<Option<Result<RelayReply, RelayFault>>>,
        dispatch_call_count: AtomicUsize,
        dispatch_responses: Mutex<Vec<Result<RelayReply, RelayFault>>>,
        post_bytes_response: Mutex<Option<Result<u16, RelayFault>>>,
        post_bytes_responses: Mutex<Vec<Result<u16, RelayFault>>>,
        /// Holds the next relay call: signals the first sender, then waits on the receiver.
        gate: Mutex<Option<(std::sync::mpsc::Sender<()>, std::sync::mpsc::Receiver<()>)>>,
    }

    impl MockTransport {
        fn pass_gate(&self) {
            let gate = self.gate.lock().unwrap().take();
            if let Some((entered, release)) = gate {
                let _ = entered.send(());
                let _ = release.recv_timeout(Duration::from_secs(5));
            }
        }
    }

    impl RelayTransport for MockTransport {
        fn post_json(
            &self,
            url: &str,
            body: &[u8],
            bearer_token: Option<&str>,
        ) -> Result<RelayReply, RelayFault> {
            self.pass_gate();
            self.calls.lock().unwrap().push((
                url.to_owned(),
                body.to_vec(),
                bearer_token.map(String::from),
            ));
            if url.ends_with("/reach/push/relay-token") {
                if let Some(resp) = self.enroll_response.lock().unwrap().clone() {
                    return resp;
                }
                let body_val: Value = serde_json::from_slice(body).unwrap();
                let inst = body_val["instance_id"].as_str().unwrap_or("inst-default");
                return Ok(RelayReply {
                    status: 200,
                    body: serde_json::to_vec(&json!({
                        "token": "mock-relay-token-123",
                        "token_type": "Bearer",
                        "instance_id": inst,
                    }))
                    .unwrap(),
                });
            }
            if url.ends_with("/push/dispatch") {
                self.dispatch_call_count.fetch_add(1, Ordering::Relaxed);
                let mut queued = self.dispatch_responses.lock().unwrap();
                if !queued.is_empty() {
                    return queued.remove(0);
                }
                drop(queued);

                if let Some(resp) = self.dispatch_response.lock().unwrap().clone() {
                    return resp;
                }
                let req_val: Value = serde_json::from_slice(body).unwrap();
                let devices_arr = req_val["devices"].as_array().unwrap();
                let results: Vec<Value> = devices_arr
                    .iter()
                    .map(|d| {
                        json!({
                            "token": d["token"],
                            "outcome": "sent",
                        })
                    })
                    .collect();
                return Ok(RelayReply {
                    status: 200,
                    body: serde_json::to_vec(&json!({ "results": results })).unwrap(),
                });
            }
            Ok(RelayReply {
                status: 404,
                body: Vec::new(),
            })
        }

        fn post_bytes(
            &self,
            url: &str,
            headers: &[(&str, &str)],
            body: &[u8],
        ) -> Result<u16, RelayFault> {
            self.pass_gate();
            self.bytes_calls.lock().unwrap().push((
                url.to_owned(),
                headers
                    .iter()
                    .map(|(k, v)| (k.to_string(), v.to_string()))
                    .collect(),
                body.to_vec(),
            ));
            let mut queued = self.post_bytes_responses.lock().unwrap();
            if !queued.is_empty() {
                return queued.remove(0);
            }
            drop(queued);

            if let Some(resp) = *self.post_bytes_response.lock().unwrap() {
                return resp;
            }
            Ok(201)
        }
    }

    async fn call_raw_with_headers(
        app: &axum::Router,
        method: &str,
        uri: &str,
        body: impl Into<Body>,
        basis: Option<AccessBasis>,
        extra_headers: &[(&str, &str)],
    ) -> (StatusCode, Vec<u8>) {
        let mut builder = Request::builder()
            .method(method)
            .uri(uri)
            .header(header::CONTENT_TYPE, "application/json");
        for (k, v) in extra_headers {
            builder = builder.header(*k, *v);
        }
        let mut request = builder.body(body.into()).expect("request");
        if let Some(basis) = basis {
            request.extensions_mut().insert(basis);
        }
        let response = app.clone().oneshot(request).await.expect("response");
        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("response body");
        (status, bytes.to_vec())
    }

    async fn call_raw(
        app: &axum::Router,
        method: &str,
        uri: &str,
        body: impl Into<Body>,
        basis: Option<AccessBasis>,
    ) -> (StatusCode, Vec<u8>) {
        call_raw_with_headers(app, method, uri, body, basis, &[]).await
    }

    async fn call_with_headers(
        app: &axum::Router,
        method: &str,
        uri: &str,
        body: impl Into<Body>,
        basis: Option<AccessBasis>,
        extra_headers: &[(&str, &str)],
    ) -> (StatusCode, Value) {
        let (status, bytes) =
            call_raw_with_headers(app, method, uri, body, basis, extra_headers).await;
        let val: Value = serde_json::from_slice(&bytes).unwrap_or_else(|_| {
            panic!(
                "JSON response from bytes: {}",
                String::from_utf8_lossy(&bytes)
            )
        });
        (status, val)
    }

    async fn call(
        app: &axum::Router,
        method: &str,
        uri: &str,
        body: impl Into<Body>,
        basis: Option<AccessBasis>,
    ) -> (StatusCode, Value) {
        call_with_headers(app, method, uri, body, basis, &[]).await
    }

    fn valid_register_body(token: &str, bundle_id: &str, push_key: &str) -> Vec<u8> {
        serde_json::to_vec(&json!({
            "platform": "ios",
            "device_token": token,
            "bundle_id": bundle_id,
            "environment": "development",
            "push_key": push_key
        }))
        .unwrap()
    }

    fn valid_deregister_body(token: &str) -> Vec<u8> {
        serde_json::to_vec(&json!({
            "platform": "ios",
            "device_token": token
        }))
        .unwrap()
    }

    #[tokio::test]
    async fn register_at_t1_is_created_and_same_pair_at_t2_updates_key() {
        let root = root();
        setup_authorized_client(root.path(), CID_A);
        let app = api_router(root.path(), PORTAL_URL);

        let t1 = OffsetDateTime::from_unix_timestamp(1_758_672_000).unwrap();
        set_test_clock(Some(t1));

        let key1 = URL_SAFE_NO_PAD.encode([1u8; 32]);
        let (status1, body1) = call(
            &app,
            "POST",
            "/api/push/register",
            valid_register_body(TOKEN_A1, "org.example.app", &key1),
            Some(basis(CID_A)),
        )
        .await;

        assert_eq!(status1, StatusCode::CREATED);
        assert_eq!(body1["platform"], "ios");
        assert_eq!(body1["target"], "...cdef");
        assert_eq!(body1["environment"], "development");
        assert_eq!(body1["registered_at"], "2025-09-24T00:00:00Z");

        let t2 = OffsetDateTime::from_unix_timestamp(1_758_672_100).unwrap();
        set_test_clock(Some(t2));

        let key2 = URL_SAFE_NO_PAD.encode([2u8; 32]);
        let (status2, body2) = call(
            &app,
            "POST",
            "/api/push/register",
            valid_register_body(TOKEN_A1, "org.example.app", &key2),
            Some(basis(CID_A)),
        )
        .await;

        assert_eq!(status2, StatusCode::OK);
        assert_eq!(body2["registered_at"], "2025-09-24T00:01:40Z");

        let registry: Value = serde_json::from_slice(
            &fs::read(root.path().join("config/push-registry.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(registry["version"], 2);
        assert_eq!(registry["devices"].as_array().unwrap().len(), 1);
        assert_eq!(
            registry["devices"][0]["registered_at"],
            "2025-09-24T00:01:40Z"
        );
        assert_eq!(registry["devices"][0]["push_key"], key2);
        assert!(!root.path().join("config/push_devices.json").exists());
    }

    #[tokio::test]
    async fn identity_is_refused_before_bad_body_or_storage_access() {
        let root = root();
        let app = api_router(root.path(), PORTAL_URL);
        for basis in [None, Some(AccessBasis::Localhost)] {
            let (status, body) = call(
                &app,
                "POST",
                "/api/push/register",
                b"not JSON".to_vec(),
                basis,
            )
            .await;
            assert_eq!(status, StatusCode::FORBIDDEN);
            assert_eq!(body["reason_code"], "linked_device_required");
        }
        let (status, body) = call(&app, "DELETE", "/api/push/register", Body::empty(), None).await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        assert_eq!(body["reason_code"], "linked_device_required");
        assert!(!root.path().join("config/push-registry.json").exists());
    }

    #[tokio::test]
    async fn push_key_is_absent_from_responses_logs_and_debug() {
        test_log::clear_current_thread();
        let root = root();
        setup_authorized_client(root.path(), CID_A);
        let app = api_router(root.path(), PORTAL_URL);
        set_test_clock(None);

        let key_bytes_a = [0x55u8; 32];
        let key_bytes_b = [0x77u8; 32];
        let key_a_b64url = URL_SAFE_NO_PAD.encode(key_bytes_a);
        let key_a_std = STANDARD.encode(key_bytes_a);
        let key_a_hex = (0..32).map(|_| "55").collect::<String>();
        let key_a_rust_dbg = format!("{key_bytes_a:?}");

        let (status_reg, body_reg) = call(
            &app,
            "POST",
            "/api/push/register",
            valid_register_body(TOKEN_A1, "org.example", &key_a_b64url),
            Some(basis(CID_A)),
        )
        .await;
        assert_eq!(status_reg, StatusCode::CREATED);

        let padded_key = format!("{key_a_b64url}=");
        let (status_bad, body_bad) = call(
            &app,
            "POST",
            "/api/push/register",
            valid_register_body(TOKEN_A1, "org.example", &padded_key),
            Some(basis(CID_A)),
        )
        .await;
        assert_eq!(status_bad, StatusCode::BAD_REQUEST);

        let reg_path = root.path().join("config/push-registry.json");
        let twin_corrupt = json!({
            "version": 2,
            "devices": [{
                "platform": "ios",
                "cid": CID_A,
                "device_token": TOKEN_A1,
                "bundle_id": "org.example",
                "environment": "development",
                "push_key": padded_key,
                "registered_at": "2026-09-24T00:00:00Z"
            }]
        });
        fs::write(&reg_path, serde_json::to_vec(&twin_corrupt).unwrap()).unwrap();
        let (status_503, body_503) =
            call(&app, "GET", "/api/push/status", Body::empty(), None).await;
        assert_eq!(status_503, StatusCode::SERVICE_UNAVAILABLE);

        let logs = test_log::records_for_current_thread();
        assert!(
            logs.iter().any(|(lvl, _target, msg)| *lvl == Level::Warn
                && msg.contains("push registry unavailable")),
            "expected warn log for unavailable registry"
        );

        let twin_valid = json!({
            "version": 2,
            "devices": [{
                "platform": "ios",
                "cid": CID_A,
                "device_token": TOKEN_A1,
                "bundle_id": "org.example",
                "environment": "development",
                "push_key": key_a_b64url,
                "registered_at": "2026-09-24T00:00:00Z"
            }]
        });
        fs::write(&reg_path, serde_json::to_vec(&twin_valid).unwrap()).unwrap();
        let (status_ok, body_ok) = call(&app, "GET", "/api/push/status", Body::empty(), None).await;
        assert_eq!(status_ok, StatusCode::OK);
        assert_eq!(body_ok["total"], 1);

        for json_val in [&body_reg, &body_bad, &body_503, &body_ok] {
            let s = json_val.to_string();
            assert!(
                !s.contains(&key_a_b64url),
                "found b64url key in response: {s}"
            );
            assert!(
                !s.contains(&key_a_std),
                "found std b64 key in response: {s}"
            );
            assert!(!s.contains(&key_a_hex), "found hex key in response: {s}");
            assert!(
                !s.contains(&key_a_rust_dbg),
                "found rust dbg key in response: {s}"
            );
        }

        for (_, _, msg) in &logs {
            assert!(
                !msg.contains(&key_a_b64url),
                "found b64url key in log: {msg}"
            );
            assert!(!msg.contains(&key_a_std), "found std b64 key in log: {msg}");
            assert!(!msg.contains(&key_a_hex), "found hex key in log: {msg}");
            assert!(
                !msg.contains(&key_a_rust_dbg),
                "found rust dbg key in log: {msg}"
            );
        }

        let key_a = PushKey::from_bytes(key_bytes_a);
        let key_b = PushKey::from_bytes(key_bytes_b);
        assert_eq!(format!("{key_a:?}"), format!("{key_b:?}"));
        assert_eq!(format!("{key_a:?}"), "PushKey([redacted])");

        let parsed_reg = super::load_registration_for_test(&valid_register_body(
            TOKEN_A1,
            "org.example",
            &key_a_b64url,
        ))
        .unwrap();
        let reg_dbg = format!("{parsed_reg:?}");
        assert!(!reg_dbg.contains(&key_a_b64url));
        assert!(!reg_dbg.contains(&key_a_hex));
    }

    #[tokio::test]
    async fn registration_validation_names_the_failing_field() {
        let root = root();
        setup_authorized_client(root.path(), CID_A);
        let app = api_router(root.path(), PORTAL_URL);
        set_test_clock(None);

        let (status, _) = call(
            &app,
            "POST",
            "/api/push/register",
            valid_register_body(TOKEN_A1, "org.example", VALID_KEY_B64),
            Some(basis(CID_A)),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED);

        let cases = [
            (
                json!({
                    "platform": "ios",
                    "device_token": "0123456789ABCDEF",
                    "bundle_id": "org.example",
                    "environment": "development",
                    "push_key": VALID_KEY_B64
                }),
                "device_token",
            ),
            (
                json!({
                    "platform": "ios",
                    "device_token": "0123456789abcde",
                    "bundle_id": "org.example",
                    "environment": "development",
                    "push_key": VALID_KEY_B64
                }),
                "device_token",
            ),
            (
                json!({
                    "platform": "ios",
                    "device_token": "0123456789abcd",
                    "bundle_id": "org.example",
                    "environment": "development",
                    "push_key": VALID_KEY_B64
                }),
                "device_token",
            ),
            (
                json!({
                    "platform": "ios",
                    "device_token": "00".repeat(101),
                    "bundle_id": "org.example",
                    "environment": "development",
                    "push_key": VALID_KEY_B64
                }),
                "device_token",
            ),
            (
                json!({
                    "platform": "ios",
                    "device_token": "",
                    "bundle_id": "org.example",
                    "environment": "development",
                    "push_key": VALID_KEY_B64
                }),
                "device_token",
            ),
            (
                json!({
                    "platform": "ios",
                    "device_token": TOKEN_A1,
                    "bundle_id": "   ",
                    "environment": "development",
                    "push_key": VALID_KEY_B64
                }),
                "bundle_id",
            ),
            (
                json!({
                    "platform": "ios",
                    "device_token": TOKEN_A1,
                    "bundle_id": "org.example",
                    "environment": "sandbox",
                    "push_key": VALID_KEY_B64
                }),
                "environment",
            ),
            (
                json!({
                    "platform": "ios",
                    "device_token": TOKEN_A1,
                    "bundle_id": "org.example",
                    "environment": "development",
                    "push_key": URL_SAFE_NO_PAD.encode([0u8; 31])
                }),
                "push_key",
            ),
            (
                json!({
                    "platform": "ios",
                    "device_token": TOKEN_A1,
                    "bundle_id": "org.example",
                    "environment": "development",
                    "push_key": URL_SAFE_NO_PAD.encode([0u8; 33])
                }),
                "push_key",
            ),
            (
                json!({
                    "platform": "ios",
                    "device_token": TOKEN_A1,
                    "bundle_id": "org.example",
                    "environment": "development",
                    "push_key": format!("{VALID_KEY_B64}=")
                }),
                "push_key",
            ),
            (
                json!({
                    "platform": "ios",
                    "device_token": TOKEN_A1,
                    "bundle_id": "org.example",
                    "environment": "development",
                    "push_key": STANDARD.encode([255u8; 32])
                }),
                "push_key",
            ),
            (
                json!({
                    "platform": "ios",
                    "device_token": 5,
                    "bundle_id": "org.example",
                    "environment": "development",
                    "push_key": VALID_KEY_B64
                }),
                "device_token",
            ),
            (
                json!({
                    "platform": "ios",
                    "device_token": TOKEN_A1,
                    "bundle_id": "org.example",
                    "environment": "development",
                    "push_key": VALID_KEY_B64,
                    "extra_key": "val"
                }),
                "extra_key",
            ),
            (
                json!({
                    "platform": "ios",
                    "device_token": TOKEN_A1,
                    "bundle_id": "org.example",
                    "environment": "development"
                }),
                "push_key",
            ),
            (
                json!({
                    "platform": "unknown_platform",
                    "device_token": TOKEN_A1,
                    "bundle_id": "org.example",
                    "environment": "development",
                    "push_key": VALID_KEY_B64
                }),
                "platform",
            ),
            (
                json!({
                    "platform": "android",
                    "device_token": TOKEN_A1,
                    "endpoint": "https://push.example.com/sub/1",
                    "p256dh": TEST_UA_PUB_B64,
                    "auth": TEST_AUTH_B64,
                    "push_key": VALID_KEY_B64
                }),
                "device_token",
            ),
            (
                json!({
                    "platform": "android",
                    "p256dh": TEST_UA_PUB_B64,
                    "auth": TEST_AUTH_B64,
                    "push_key": VALID_KEY_B64
                }),
                "endpoint",
            ),
            (
                json!({
                    "platform": "android",
                    "endpoint": "http://push.example.com/sub/1",
                    "p256dh": TEST_UA_PUB_B64,
                    "auth": TEST_AUTH_B64,
                    "push_key": VALID_KEY_B64
                }),
                "endpoint",
            ),
            (
                json!({
                    "platform": "android",
                    "endpoint": "/relative/url",
                    "p256dh": TEST_UA_PUB_B64,
                    "auth": TEST_AUTH_B64,
                    "push_key": VALID_KEY_B64
                }),
                "endpoint",
            ),
            (
                json!({
                    "platform": "android",
                    "endpoint": "https:///no/host",
                    "p256dh": TEST_UA_PUB_B64,
                    "auth": TEST_AUTH_B64,
                    "push_key": VALID_KEY_B64
                }),
                "endpoint",
            ),
            (
                json!({
                    "platform": "android",
                    "endpoint": format!("https://example.com/{}", "a".repeat(2029)),
                    "p256dh": TEST_UA_PUB_B64,
                    "auth": TEST_AUTH_B64,
                    "push_key": VALID_KEY_B64
                }),
                "endpoint",
            ),
            (
                json!({
                    "platform": "android",
                    "endpoint": "https://example.com/white space",
                    "p256dh": TEST_UA_PUB_B64,
                    "auth": TEST_AUTH_B64,
                    "push_key": VALID_KEY_B64
                }),
                "endpoint",
            ),
            (
                json!({
                    "platform": "android",
                    "endpoint": "https://example.com/path#fragment",
                    "p256dh": TEST_UA_PUB_B64,
                    "auth": TEST_AUTH_B64,
                    "push_key": VALID_KEY_B64
                }),
                "endpoint",
            ),
            (
                json!({
                    "platform": "android",
                    "endpoint": "https://user:pass@example.com/path",
                    "p256dh": TEST_UA_PUB_B64,
                    "auth": TEST_AUTH_B64,
                    "push_key": VALID_KEY_B64
                }),
                "endpoint",
            ),
            (
                json!({
                    "platform": "android",
                    "endpoint": "https://push.example.com/sub/1",
                    "p256dh": URL_SAFE_NO_PAD.encode([0x04; 64]),
                    "auth": TEST_AUTH_B64,
                    "push_key": VALID_KEY_B64
                }),
                "p256dh",
            ),
            (
                json!({
                    "platform": "android",
                    "endpoint": "https://push.example.com/sub/1",
                    "p256dh": URL_SAFE_NO_PAD.encode([0x04; 65]),
                    "auth": TEST_AUTH_B64,
                    "push_key": VALID_KEY_B64
                }),
                "p256dh",
            ),
            (
                json!({
                    "platform": "android",
                    "endpoint": "https://push.example.com/sub/1",
                    "p256dh": format!("{TEST_UA_PUB_B64}="),
                    "auth": TEST_AUTH_B64,
                    "push_key": VALID_KEY_B64
                }),
                "p256dh",
            ),
            (
                json!({
                    "platform": "android",
                    "endpoint": "https://push.example.com/sub/1",
                    "p256dh": TEST_UA_PUB_B64.replace('-', "+").replace('_', "/"),
                    "auth": TEST_AUTH_B64,
                    "push_key": VALID_KEY_B64
                }),
                "p256dh",
            ),
            (
                json!({
                    "platform": "android",
                    "endpoint": "https://push.example.com/sub/1",
                    "p256dh": TEST_UA_PUB_B64,
                    "auth": URL_SAFE_NO_PAD.encode([0u8; 15]),
                    "push_key": VALID_KEY_B64
                }),
                "auth",
            ),
            (
                json!({
                    "platform": "android",
                    "endpoint": "https://push.example.com/sub/1",
                    "p256dh": TEST_UA_PUB_B64,
                    "auth": URL_SAFE_NO_PAD.encode([0u8; 17]),
                    "push_key": VALID_KEY_B64
                }),
                "auth",
            ),
            (
                json!({
                    "platform": "android",
                    "endpoint": "https://push.example.com/sub/1",
                    "p256dh": TEST_UA_PUB_B64,
                    "auth": format!("{TEST_AUTH_B64}="),
                    "push_key": VALID_KEY_B64
                }),
                "auth",
            ),
            (
                json!({
                    "platform": "android",
                    "endpoint": "https://push.example.com/sub/1",
                    "p256dh": TEST_UA_PUB_B64,
                    "auth": TEST_AUTH_B64
                }),
                "push_key",
            ),
            (
                json!({
                    "platform": "android",
                    "endpoint": "https://push.example.com/sub/1",
                    "p256dh": TEST_UA_PUB_B64,
                    "auth": TEST_AUTH_B64,
                    "push_key": VALID_KEY_B64,
                    "unknown_field": "val"
                }),
                "unknown_field",
            ),
            (
                json!({
                    "platform": "ios",
                    "device_token": TOKEN_A1,
                    "bundle_id": "org.example",
                    "environment": "development",
                    "push_key": VALID_KEY_B64,
                    "endpoint": "https://push.example.com/sub/1"
                }),
                "endpoint",
            ),
            (
                json!({
                    "platform": "android",
                    "endpoint": "https://push.example.com/sub/\u{1F600}",
                    "p256dh": TEST_UA_PUB_B64,
                    "auth": TEST_AUTH_B64,
                    "push_key": VALID_KEY_B64
                }),
                "endpoint",
            ),
            (
                json!({
                    "platform": "android",
                    "endpoint": "https://h/a<b",
                    "p256dh": TEST_UA_PUB_B64,
                    "auth": TEST_AUTH_B64,
                    "push_key": VALID_KEY_B64
                }),
                "endpoint",
            ),
            (
                json!({
                    "platform": "android",
                    "endpoint": "https://h/a>b",
                    "p256dh": TEST_UA_PUB_B64,
                    "auth": TEST_AUTH_B64,
                    "push_key": VALID_KEY_B64
                }),
                "endpoint",
            ),
            (
                json!({
                    "platform": "android",
                    "endpoint": "https://h/a`b",
                    "p256dh": TEST_UA_PUB_B64,
                    "auth": TEST_AUTH_B64,
                    "push_key": VALID_KEY_B64
                }),
                "endpoint",
            ),
            (
                json!({
                    "platform": "android",
                    "endpoint": "https://h/a{b",
                    "p256dh": TEST_UA_PUB_B64,
                    "auth": TEST_AUTH_B64,
                    "push_key": VALID_KEY_B64
                }),
                "endpoint",
            ),
            (
                json!({
                    "platform": "android",
                    "endpoint": "https://:443/x",
                    "p256dh": TEST_UA_PUB_B64,
                    "auth": TEST_AUTH_B64,
                    "push_key": VALID_KEY_B64
                }),
                "endpoint",
            ),
            (
                json!({
                    "platform": "android",
                    "endpoint": "https://h:99999/x",
                    "p256dh": TEST_UA_PUB_B64,
                    "auth": TEST_AUTH_B64,
                    "push_key": VALID_KEY_B64
                }),
                "endpoint",
            ),
            (
                json!({
                    "platform": "android",
                    "endpoint": "https://h:abc/x",
                    "p256dh": TEST_UA_PUB_B64,
                    "auth": TEST_AUTH_B64,
                    "push_key": VALID_KEY_B64
                }),
                "endpoint",
            ),
            (
                json!({
                    "platform": "android",
                    "endpoint": "https://[::1/x",
                    "p256dh": TEST_UA_PUB_B64,
                    "auth": TEST_AUTH_B64,
                    "push_key": VALID_KEY_B64
                }),
                "endpoint",
            ),
            (
                json!({
                    "platform": "android",
                    "endpoint": "https://ex!ample/x",
                    "p256dh": TEST_UA_PUB_B64,
                    "auth": TEST_AUTH_B64,
                    "push_key": VALID_KEY_B64
                }),
                "endpoint",
            ),
            (
                json!({
                    "platform": "android",
                    "endpoint": "https://a_b.example/x",
                    "p256dh": TEST_UA_PUB_B64,
                    "auth": TEST_AUTH_B64,
                    "push_key": VALID_KEY_B64
                }),
                "endpoint",
            ),
        ];

        for (body, field_name) in cases {
            let (status, resp) = call(
                &app,
                "POST",
                "/api/push/register",
                serde_json::to_vec(&body).unwrap(),
                Some(basis(CID_A)),
            )
            .await;
            assert_eq!(
                status,
                StatusCode::BAD_REQUEST,
                "failed for field {field_name}"
            );
            assert_eq!(resp["reason_code"], "push_request_invalid");
            let detail = resp["detail"].as_str().unwrap();
            assert!(
                detail.contains(field_name),
                "expected detail '{detail}' to contain '{field_name}'"
            );
        }

        // Verify values were not stored (status remains 1 device)
        let (s_stat, b_stat) = call(&app, "GET", "/api/push/status", Body::empty(), None).await;
        assert_eq!(s_stat, StatusCode::OK);
        assert_eq!(b_stat["total"], 1);

        let bad_del = json!({
            "platform": "ios",
            "device_token": TOKEN_A1,
            "push_key": VALID_KEY_B64
        });
        let (status, resp) = call(
            &app,
            "DELETE",
            "/api/push/register",
            serde_json::to_vec(&bad_del).unwrap(),
            Some(basis(CID_A)),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(resp["reason_code"], "push_request_invalid");
        assert!(resp["detail"].as_str().unwrap().contains("push_key"));
    }

    #[tokio::test]
    async fn cid_and_token_rows_stay_unless_that_pair_is_replaced() {
        let root = root();
        setup_authorized_client(root.path(), CID_A);
        setup_authorized_client(root.path(), CID_B);
        let app = api_router(root.path(), PORTAL_URL);
        set_test_clock(None);

        let (s1, _) = call(
            &app,
            "POST",
            "/api/push/register",
            valid_register_body(TOKEN_A1, "org.example.a", VALID_KEY_B64),
            Some(basis(CID_A)),
        )
        .await;
        assert_eq!(s1, StatusCode::CREATED);

        let (s2, _) = call(
            &app,
            "POST",
            "/api/push/register",
            valid_register_body(TOKEN_A2, "org.example.a", VALID_KEY_B64),
            Some(basis(CID_A)),
        )
        .await;
        assert_eq!(s2, StatusCode::CREATED);

        let (s_stat, body_stat) = call(&app, "GET", "/api/push/status", Body::empty(), None).await;
        assert_eq!(s_stat, StatusCode::OK);
        assert_eq!(body_stat["total"], 2);

        let (s3, _) = call(
            &app,
            "POST",
            "/api/push/register",
            valid_register_body(TOKEN_A1, "org.example.b", VALID_KEY_B64),
            Some(basis(CID_B)),
        )
        .await;
        assert_eq!(s3, StatusCode::CREATED);

        let registry: Value = serde_json::from_slice(
            &fs::read(root.path().join("config/push-registry.json")).unwrap(),
        )
        .unwrap();
        let devices = registry["devices"].as_array().unwrap();
        assert_eq!(devices.len(), 2);
        assert!(
            devices
                .iter()
                .any(|d| d["cid"] == CID_B && d["device_token"] == TOKEN_A1)
        );
        assert!(
            devices
                .iter()
                .any(|d| d["cid"] == CID_A && d["device_token"] == TOKEN_A2)
        );

        let (del_status, del_body) = call_raw(
            &app,
            "DELETE",
            "/api/push/register",
            valid_deregister_body(TOKEN_A2),
            Some(basis(CID_B)),
        )
        .await;
        assert_eq!(del_status, StatusCode::NO_CONTENT);
        assert!(del_body.is_empty());

        let (s_stat2, body_stat2) =
            call(&app, "GET", "/api/push/status", Body::empty(), None).await;
        assert_eq!(s_stat2, StatusCode::OK);
        assert_eq!(body_stat2["total"], 2);

        let (del_status2, _) = call_raw(
            &app,
            "DELETE",
            "/api/push/register",
            valid_deregister_body(TOKEN_A2),
            Some(basis(CID_A)),
        )
        .await;
        assert_eq!(del_status2, StatusCode::NO_CONTENT);

        let (s_stat3, body_stat3) =
            call(&app, "GET", "/api/push/status", Body::empty(), None).await;
        assert_eq!(s_stat3, StatusCode::OK);
        assert_eq!(body_stat3["total"], 1);
        assert_eq!(body_stat3["items"][0]["target"], "...cdef");
    }

    #[tokio::test]
    async fn legacy_v1_is_empty_until_a_write_discards_it() {
        test_log::clear_current_thread();
        let root_legacy = root();
        setup_authorized_client(root_legacy.path(), CID_A);
        let app = api_router(root_legacy.path(), PORTAL_URL);
        set_test_clock(None);

        let v1_bytes = br#"{"devices":{"sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa":{"device_token":"0a1b2c","bundle_id":"app.solstone.swift","environment":"development","platform":"ios","registered_at":"2026-08-27T12:00:00Z"},"sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb":{"device_token":" Token AbCd ","bundle_id":"app.solstone.swift","environment":"production","platform":"ios","registered_at":"2026-08-28T12:00:00Z"}}}"#;
        let reg_path = root_legacy.path().join("config/push-registry.json");
        fs::create_dir_all(root_legacy.path().join("config")).unwrap();
        fs::write(&reg_path, v1_bytes).unwrap();

        let (status, body) = call(&app, "GET", "/api/push/status", Body::empty(), None).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body, json!({"items":[],"total":0,"cursor":null}));

        let (status_test, body_test) =
            call(&app, "POST", "/api/push/test", Body::empty(), None).await;
        assert_eq!(status_test, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(body_test["reason_code"], "feature_unavailable");

        let (status_del, del_bytes) = call_raw(
            &app,
            "DELETE",
            "/api/push/register",
            valid_deregister_body(TOKEN_A1),
            Some(basis(CID_A)),
        )
        .await;
        assert_eq!(status_del, StatusCode::NO_CONTENT);
        assert!(del_bytes.is_empty());

        assert_eq!(fs::read(&reg_path).unwrap(), v1_bytes);
        assert!(
            !test_log::records_for_current_thread()
                .iter()
                .any(|(lvl, _, _)| *lvl == Level::Info)
        );

        let (status_reg, _) = call(
            &app,
            "POST",
            "/api/push/register",
            valid_register_body(TOKEN_A1, "org.example", VALID_KEY_B64),
            Some(basis(CID_A)),
        )
        .await;
        assert_eq!(status_reg, StatusCode::CREATED);

        let info_logs: Vec<_> = test_log::records_for_current_thread()
            .into_iter()
            .filter(|(lvl, _, _)| *lvl == Level::Info)
            .collect();
        assert_eq!(info_logs.len(), 1);
        assert!(info_logs[0].2.contains('2'));

        test_log::clear_current_thread();
        let root_empty_v1 = root();
        setup_authorized_client(root_empty_v1.path(), CID_A);
        let app_empty_v1 = api_router(root_empty_v1.path(), PORTAL_URL);
        let reg_empty_path = root_empty_v1.path().join("config/push-registry.json");
        fs::create_dir_all(root_empty_v1.path().join("config")).unwrap();
        fs::write(&reg_empty_path, b"{\"devices\":{}}").unwrap();

        let (status_empty_reg, _) = call(
            &app_empty_v1,
            "POST",
            "/api/push/register",
            valid_register_body(TOKEN_A1, "org.example", VALID_KEY_B64),
            Some(basis(CID_A)),
        )
        .await;
        assert_eq!(status_empty_reg, StatusCode::CREATED);
        assert!(
            !test_log::records_for_current_thread()
                .iter()
                .any(|(lvl, _, _)| *lvl == Level::Info)
        );

        let root_corrupt_v1 = root();
        let app_corrupt_v1 = api_router(root_corrupt_v1.path(), PORTAL_URL);
        let reg_corrupt_path = root_corrupt_v1.path().join("config/push-registry.json");
        fs::create_dir_all(root_corrupt_v1.path().join("config")).unwrap();
        let bad_v1 = br#"{"devices":{"sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa":{"device_token":"0a1b2c","bundle_id":"app.solstone.swift","environment":7,"platform":"ios","registered_at":"2026-08-27T12:00:00Z"}}}"#;
        fs::write(&reg_corrupt_path, bad_v1).unwrap();

        let (status_bad_v1, _) = call(
            &app_corrupt_v1,
            "GET",
            "/api/push/status",
            Body::empty(),
            None,
        )
        .await;
        assert_eq!(status_bad_v1, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(fs::read(&reg_corrupt_path).unwrap(), bad_v1);
    }

    #[tokio::test]
    async fn invalid_v2_registry_is_unavailable_and_unmodified() {
        let base_valid = json!({
            "version": 2,
            "devices": [{
                "platform": "ios",
                "cid": CID_A,
                "device_token": TOKEN_A1,
                "bundle_id": "org.example",
                "environment": "development",
                "push_key": VALID_KEY_B64,
                "registered_at": "2026-09-24T00:00:00Z"
            }]
        });

        let mutations = [
            json!({"version": 3, "devices": base_valid["devices"]}),
            json!({"version": "2", "devices": base_valid["devices"]}),
            json!({
                "version": 2,
                "devices": [{
                    "platform": "ios",
                    "cid": CID_A,
                    "device_token": TOKEN_A1,
                    "bundle_id": "org.example",
                    "environment": "development",
                    "push_key": VALID_KEY_B64,
                    "registered_at": "2026-09-24T00:00:00Z",
                    "extra": "value"
                }]
            }),
            json!({
                "version": 2,
                "devices": [{
                    "platform": "ios",
                    "cid": CID_A,
                    "device_token": TOKEN_A1,
                    "bundle_id": "org.example",
                    "environment": "development",
                    "push_key": VALID_KEY_B64,
                    "registered_at": "2026-09-24T00:00:00Z",
                    "endpoint": "https://example.com"
                }]
            }),
            json!({
                "version": 2,
                "devices": [{
                    "platform": "ios",
                    "cid": CID_A,
                    "device_token": TOKEN_A1,
                    "bundle_id": "org.example",
                    "environment": "development",
                    "push_key": URL_SAFE_NO_PAD.encode([0u8; 31]),
                    "registered_at": "2026-09-24T00:00:00Z"
                }]
            }),
            json!({
                "version": 2,
                "devices": [{
                    "platform": "ios",
                    "cid": CID_A,
                    "device_token": "odd_token_123",
                    "bundle_id": "org.example",
                    "environment": "development",
                    "push_key": VALID_KEY_B64,
                    "registered_at": "2026-09-24T00:00:00Z"
                }]
            }),
            json!({
                "version": 2,
                "devices": [{
                    "platform": "ios",
                    "cid": "invalid_cid",
                    "device_token": TOKEN_A1,
                    "bundle_id": "org.example",
                    "environment": "development",
                    "push_key": VALID_KEY_B64,
                    "registered_at": "2026-09-24T00:00:00Z"
                }]
            }),
            json!({
                "version": 2,
                "devices": [{
                    "platform": "ios",
                    "cid": CID_A,
                    "device_token": TOKEN_A1,
                    "bundle_id": "   ",
                    "environment": "development",
                    "push_key": VALID_KEY_B64,
                    "registered_at": "2026-09-24T00:00:00Z"
                }]
            }),
            json!({
                "version": 2,
                "devices": [{
                    "platform": "ios",
                    "cid": CID_A,
                    "device_token": TOKEN_A1,
                    "bundle_id": "org.example",
                    "environment": "development",
                    "push_key": VALID_KEY_B64,
                    "registered_at": "2026-09-24T00:00:00+00:00"
                }]
            }),
            json!({
                "version": 2,
                "devices": [
                    {
                        "platform": "ios",
                        "cid": CID_A,
                        "device_token": TOKEN_A1,
                        "bundle_id": "org.example",
                        "environment": "development",
                        "push_key": VALID_KEY_B64,
                        "registered_at": "2026-09-24T00:00:00Z"
                    },
                    {
                        "platform": "ios",
                        "cid": CID_A,
                        "device_token": TOKEN_A1,
                        "bundle_id": "org.example",
                        "environment": "development",
                        "push_key": VALID_KEY_B64,
                        "registered_at": "2026-09-24T00:00:00Z"
                    }
                ]
            }),
            json!({
                "version": 2,
                "devices": [
                    {
                        "platform": "ios",
                        "cid": CID_A,
                        "device_token": TOKEN_A1,
                        "bundle_id": "org.example",
                        "environment": "development",
                        "push_key": VALID_KEY_B64,
                        "registered_at": "2026-09-24T00:00:00Z"
                    },
                    {
                        "platform": "ios",
                        "cid": CID_B,
                        "device_token": TOKEN_A1,
                        "bundle_id": "org.example",
                        "environment": "development",
                        "push_key": VALID_KEY_B64,
                        "registered_at": "2026-09-24T00:00:00Z"
                    }
                ]
            }),
        ];

        for mutation in mutations {
            let root = root();
            let app = api_router(root.path(), PORTAL_URL);
            let reg_path = root.path().join("config/push-registry.json");
            fs::create_dir_all(root.path().join("config")).unwrap();
            let raw_bytes = serde_json::to_vec(&mutation).unwrap();
            fs::write(&reg_path, &raw_bytes).unwrap();

            let (s_stat, r_stat) = call(&app, "GET", "/api/push/status", Body::empty(), None).await;
            assert_eq!(s_stat, StatusCode::SERVICE_UNAVAILABLE);
            assert_eq!(r_stat["reason_code"], "push_registry_unavailable");

            let (s_test, r_test) = call(&app, "POST", "/api/push/test", Body::empty(), None).await;
            assert_eq!(s_test, StatusCode::SERVICE_UNAVAILABLE);
            assert_eq!(r_test["reason_code"], "push_registry_unavailable");

            let (s_reg, r_reg) = call(
                &app,
                "POST",
                "/api/push/register",
                valid_register_body(TOKEN_A2, "org.example", VALID_KEY_B64),
                Some(basis(CID_A)),
            )
            .await;
            assert_eq!(s_reg, StatusCode::SERVICE_UNAVAILABLE);
            assert_eq!(r_reg["reason_code"], "push_registry_unavailable");

            let (s_del, r_del) = call(
                &app,
                "DELETE",
                "/api/push/register",
                valid_deregister_body(TOKEN_A1),
                Some(basis(CID_A)),
            )
            .await;
            assert_eq!(s_del, StatusCode::SERVICE_UNAVAILABLE);
            assert_eq!(r_del["reason_code"], "push_registry_unavailable");

            assert_eq!(fs::read(&reg_path).unwrap(), raw_bytes);
        }
    }

    #[tokio::test]
    async fn directory_as_file_returns_503_on_all_routes() {
        let root = root();
        fs::create_dir_all(root.path().join("config/push-registry.json")).unwrap();
        let app = api_router(root.path(), PORTAL_URL);

        for (method, uri, body, basis) in [
            (
                "POST",
                "/api/push/register",
                valid_register_body(TOKEN_A1, "org.example", VALID_KEY_B64),
                Some(basis(CID_A)),
            ),
            (
                "DELETE",
                "/api/push/register",
                valid_deregister_body(TOKEN_A1),
                Some(basis(CID_A)),
            ),
            ("GET", "/api/push/status", Vec::new(), None),
            ("POST", "/api/push/test", Vec::new(), None),
        ] {
            let (status, response) = call(&app, method, uri, body, basis).await;
            assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{method} {uri}");
            assert_eq!(response["reason_code"], "push_registry_unavailable");
        }
    }

    #[tokio::test]
    async fn push_test_omits_unauthorized_rows_and_returns_503_if_none_remain() {
        let root = root();
        setup_authorized_client(root.path(), CID_A);
        setup_authorized_client(root.path(), CID_B);
        let transport = Arc::new(MockTransport::default());
        let app = api_router_with_transport(root.path(), PORTAL_URL, transport.clone());

        set_test_clock(None);

        // Register 1 device on CID_B only (unauthorized)
        let (s, _) = call(
            &app,
            "POST",
            "/api/push/register",
            valid_register_body(TOKEN_A1, "org.example", VALID_KEY_B64),
            Some(basis(CID_B)),
        )
        .await;
        assert_eq!(s, StatusCode::CREATED);
        solstone_core_sol_link::ledger::AuthorizationLedger::new(root.path())
            .remove(CID_B)
            .expect("test device is revoked before push test");

        // Test should omit CID_B and return 503 feature_unavailable with zero transport calls
        let (status, body) = call(&app, "POST", "/api/push/test", Body::empty(), None).await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(body["reason_code"], "feature_unavailable");
        assert_eq!(body["detail"], "no devices to reach");
        assert_eq!(transport.calls.lock().unwrap().len(), 0);
    }

    #[tokio::test]
    async fn push_test_delivers_to_authorized_devices() {
        let _capture = test_log::process_capture().await;
        test_log::clear();
        let root = root();
        setup_authorized_client(root.path(), CID_A);

        let transport = Arc::new(MockTransport::default());
        let app = api_router_with_transport(root.path(), PORTAL_URL, transport.clone());

        set_test_clock(None);

        let (s1, _) = call(
            &app,
            "POST",
            "/api/push/register",
            valid_register_body(TOKEN_A1, "org.example", VALID_KEY_B64),
            Some(basis(CID_A)),
        )
        .await;
        assert_eq!(s1, StatusCode::CREATED);

        let (status_test, body_test) =
            call(&app, "POST", "/api/push/test", Body::empty(), None).await;
        assert_eq!(status_test, StatusCode::OK);

        let items = body_test["items"].as_array().unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0]["outcome"], "sent");
        assert_eq!(items[0]["target"], "...cdef");
        assert_eq!(items[0]["platform"], "ios");
        assert!(items[0].get("reason").is_none());
        assert!(items[0].get("cid").is_none());
        assert!(items[0].get("environment").is_none());
        assert_eq!(body_test["total"], 1);
    }

    #[tokio::test]
    async fn push_test_still_returns_every_authorized_registration_and_writes_no_history() {
        let root = root();
        setup_authorized_client(root.path(), CID_A);
        setup_authorized_client(root.path(), CID_B);
        let transport = Arc::new(MockTransport::default());
        let app = api_router_with_transport(root.path(), PORTAL_URL, transport);
        for (cid, token) in [(CID_A, TOKEN_A1), (CID_B, TOKEN_A2)] {
            let (status, _) = call(
                &app,
                "POST",
                "/api/push/register",
                valid_register_body(token, "org.example", VALID_KEY_B64),
                Some(basis(cid)),
            )
            .await;
            assert_eq!(status, StatusCode::CREATED);
        }
        let (status, body) = call(&app, "POST", "/api/push/test", Body::empty(), None).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["total"], 2);
        let items = body["items"].as_array().unwrap();
        assert_eq!(items.len(), 2);
        assert!(items.iter().all(|item| item["outcome"] == "sent"));
        assert!(!root.path().join("health/notifications.json").exists());
    }

    #[tokio::test]
    async fn push_test_empty_registry_is_503_even_with_malformed_ledger() {
        let root = root();
        fs::create_dir_all(root.path().join("link")).unwrap();
        fs::write(
            root.path().join("link/authorized_clients.json"),
            b"not JSON",
        )
        .unwrap();

        let transport = Arc::new(MockTransport::default());
        let app = api_router_with_transport(root.path(), PORTAL_URL, transport.clone());

        let (status, body) = call(&app, "POST", "/api/push/test", Body::empty(), None).await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(body["reason_code"], "feature_unavailable");
        assert_eq!(body["detail"], "no devices to reach");
        assert_eq!(transport.calls.lock().unwrap().len(), 0);
    }

    #[tokio::test]
    async fn push_test_recipient_with_ledger_directory_empty_or_duplicate_returns_503_ledger() {
        for setup_bad_ledger in [
            |path: &Path| {
                fs::create_dir_all(path.join("link/authorized_clients.json")).unwrap();
            },
            |path: &Path| {
                fs::create_dir_all(path.join("link")).unwrap();
                fs::write(path.join("link/authorized_clients.json"), b"{}").unwrap();
            },
            |path: &Path| {
                fs::create_dir_all(path.join("link")).unwrap();
                fs::write(
                    path.join("link/authorized_clients.json"),
                    json!({
                        "version": 1,
                        "clients": [
                            {"fingerprint": CID_A, "device_label": "d1", "paired_at": "2026-09-24T00:00:00Z", "instance_id": "i1"},
                            {"fingerprint": CID_A, "device_label": "d2", "paired_at": "2026-09-24T00:00:00Z", "instance_id": "i2"}
                        ]
                    })
                    .to_string(),
                )
                .unwrap();
            },
        ] {
            let root = root();
            setup_authorized_client(root.path(), CID_A);
            let reg_body = valid_register_body(TOKEN_A1, "org.example", VALID_KEY_B64);
            let app_reg = api_router(root.path(), PORTAL_URL);
            let (s, _) = call(
                &app_reg,
                "POST",
                "/api/push/register",
                reg_body,
                Some(basis(CID_A)),
            )
            .await;
            assert_eq!(s, StatusCode::CREATED);

            fs::remove_file(root.path().join("link/authorized_clients.json")).unwrap();
            setup_bad_ledger(root.path());

            let transport = Arc::new(MockTransport::default());
            let app = api_router_with_transport(root.path(), PORTAL_URL, transport.clone());

            let (status, body) = call(&app, "POST", "/api/push/test", Body::empty(), None).await;
            assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
            assert_eq!(body["reason_code"], "push_ledger_unavailable");
            assert_eq!(transport.calls.lock().unwrap().len(), 0);
        }
    }

    #[tokio::test]
    async fn push_test_reaches_a_paired_phone_however_long_since_it_registered() {
        let root = root();
        setup_authorized_client(root.path(), CID_A);
        let transport = Arc::new(MockTransport::default());
        let app = api_router_with_transport(root.path(), PORTAL_URL, transport.clone());

        let t0 = OffsetDateTime::from_unix_timestamp(1_700_000_000).unwrap();
        set_test_clock(Some(t0));
        let (s1, _) = call(
            &app,
            "POST",
            "/api/push/register",
            valid_register_body(TOKEN_A1, "org.example", VALID_KEY_B64),
            Some(basis(CID_A)),
        )
        .await;
        assert_eq!(s1, StatusCode::CREATED);

        set_test_clock(Some(t0 + time::Duration::days(400)));

        let (status, body) = call(&app, "POST", "/api/push/test", Body::empty(), None).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["items"].as_array().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn push_test_roles_and_timestamps_filter_correctly() {
        let root = root();
        let t_now = OffsetDateTime::from_unix_timestamp(1_700_000_000).unwrap();
        set_test_clock(Some(t_now));

        let cid_a = "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        let cid_o = "sha256:0101010101010101010101010101010101010101010101010101010101010101";
        let cid_p = "sha256:0202020202020202020202020202020202020202020202020202020202020202";
        let cid_z = "sha256:0303030303030303030303030303030303030303030303030303030303030303";

        setup_authorized_client_with_role(
            root.path(),
            cid_a,
            solstone_core_sol_link::ledger::ClientRole::Roleless,
        );
        setup_authorized_client_with_role(
            root.path(),
            cid_o,
            solstone_core_sol_link::ledger::ClientRole::Unknown("observer".into()),
        );
        setup_authorized_client_with_role(
            root.path(),
            cid_p,
            solstone_core_sol_link::ledger::ClientRole::Unknown("peer".into()),
        );

        let app_reg = api_router(root.path(), PORTAL_URL);

        // A now
        call(
            &app_reg,
            "POST",
            "/api/push/register",
            valid_register_body("0000000000000001", "app", VALID_KEY_B64),
            Some(basis(cid_a)),
        )
        .await;
        // A 29d ago
        set_test_clock(Some(t_now - time::Duration::days(29)));
        call(
            &app_reg,
            "POST",
            "/api/push/register",
            valid_register_body("0000000000000002", "app", VALID_KEY_B64),
            Some(basis(cid_a)),
        )
        .await;
        // A 31d ago: a long-registered phone is still a recipient
        set_test_clock(Some(t_now - time::Duration::days(31)));
        call(
            &app_reg,
            "POST",
            "/api/push/register",
            valid_register_body("0000000000000003", "app", VALID_KEY_B64),
            Some(basis(cid_a)),
        )
        .await;
        // A +1h in future
        set_test_clock(Some(t_now + time::Duration::hours(1)));
        call(
            &app_reg,
            "POST",
            "/api/push/register",
            valid_register_body("0000000000000004", "app", VALID_KEY_B64),
            Some(basis(cid_a)),
        )
        .await;
        // O now
        set_test_clock(Some(t_now));
        call(
            &app_reg,
            "POST",
            "/api/push/register",
            valid_register_body("0000000000000005", "app", VALID_KEY_B64),
            Some(basis(cid_o)),
        )
        .await;
        // P now
        call(
            &app_reg,
            "POST",
            "/api/push/register",
            valid_register_body("0000000000000006", "app", VALID_KEY_B64),
            Some(basis(cid_p)),
        )
        .await;
        // Z (unauthorized)
        call(
            &app_reg,
            "POST",
            "/api/push/register",
            valid_register_body("0000000000000007", "app", VALID_KEY_B64),
            Some(basis(cid_z)),
        )
        .await;

        set_test_clock(Some(t_now));
        let transport = Arc::new(MockTransport::default());
        let app = api_router_with_transport(root.path(), PORTAL_URL, transport.clone());

        let (status, body) = call(&app, "POST", "/api/push/test", Body::empty(), None).await;
        assert_eq!(status, StatusCode::OK);
        let items = body["items"].as_array().unwrap();
        // Sent set: A-now, A-29d, A-31d, A-future, O, P -> 6 items
        assert_eq!(items.len(), 6);
        let targets: Vec<&str> = items
            .iter()
            .map(|i| i["target"].as_str().unwrap())
            .collect();
        assert!(targets.contains(&"...0001"));
        assert!(targets.contains(&"...0002"));
        assert!(targets.contains(&"...0003"));
        assert!(targets.contains(&"...0004"));
        assert!(targets.contains(&"...0005"));
        assert!(targets.contains(&"...0006"));
    }

    #[tokio::test]
    async fn push_test_seals_with_distinct_keys_and_opens_only_with_matching_key() {
        let root = root();
        setup_authorized_client(root.path(), CID_A);
        let transport = Arc::new(MockTransport::default());
        let app = api_router_with_transport(root.path(), PORTAL_URL, transport.clone());

        set_test_clock(None);

        let key1 = [1u8; 32];
        let key2 = [2u8; 32];
        let key1_b64 = URL_SAFE_NO_PAD.encode(key1);
        let key2_b64 = URL_SAFE_NO_PAD.encode(key2);

        call(
            &app,
            "POST",
            "/api/push/register",
            valid_register_body(TOKEN_A1, "app", &key1_b64),
            Some(basis(CID_A)),
        )
        .await;
        call(
            &app,
            "POST",
            "/api/push/register",
            valid_register_body(TOKEN_A2, "app", &key2_b64),
            Some(basis(CID_A)),
        )
        .await;

        let (status, _) = call(&app, "POST", "/api/push/test", Body::empty(), None).await;
        assert_eq!(status, StatusCode::OK);

        let calls = transport.calls.lock().unwrap();
        let dispatch_call = calls
            .iter()
            .find(|(url, _, _)| url.ends_with("/push/dispatch"))
            .unwrap();
        let body_val: Value = serde_json::from_slice(&dispatch_call.1).unwrap();
        let devices = body_val["devices"].as_array().unwrap();
        assert_eq!(devices.len(), 2);

        let env1_str = devices[0]["envelope"].as_str().unwrap();
        let env2_str = devices[1]["envelope"].as_str().unwrap();
        assert_eq!(env1_str.len(), 1404);
        assert_eq!(env2_str.len(), 1404);
        assert_ne!(env1_str, env2_str);

        let pk1 = PushKey::from_bytes(key1);
        let pk2 = PushKey::from_bytes(key2);

        let raw1 = URL_SAFE_NO_PAD.decode(env1_str).unwrap();
        let raw2 = URL_SAFE_NO_PAD.decode(env2_str).unwrap();

        assert_eq!(open_envelope(&pk1, &raw1).unwrap().open, None);
        assert!(open_envelope(&pk2, &raw1).is_err());
        assert_eq!(open_envelope(&pk2, &raw2).unwrap().open, None);
        assert!(open_envelope(&pk1, &raw2).is_err());
    }

    #[tokio::test]
    async fn push_test_wire_keys_and_environment_mapping() {
        let root = root();
        setup_authorized_client(root.path(), CID_A);
        let transport = Arc::new(MockTransport::default());
        let app = api_router_with_transport(root.path(), "https://relay.test", transport.clone());

        set_test_clock(None);

        call(
            &app,
            "POST",
            "/api/push/register",
            valid_register_body(TOKEN_A1, "app", VALID_KEY_B64),
            Some(basis(CID_A)),
        )
        .await;

        let (status, _) = call(&app, "POST", "/api/push/test", Body::empty(), None).await;
        assert_eq!(status, StatusCode::OK);

        let calls = transport.calls.lock().unwrap();
        assert_eq!(calls.len(), 2);

        // Call 1: Enrollment
        let (enroll_url, enroll_body, enroll_bearer) = &calls[0];
        assert_eq!(enroll_url, "https://relay.test/reach/push/relay-token");
        assert!(enroll_bearer.is_none());
        let enroll_str = std::str::from_utf8(enroll_body).unwrap();
        let assertion_pos = enroll_str.find("\"assertion\"").unwrap();
        let ca_pos = enroll_str.find("\"ca_pubkey\"").unwrap();
        let inst_pos = enroll_str.find("\"instance_id\"").unwrap();
        assert!(assertion_pos < ca_pos);
        assert!(ca_pos < inst_pos);

        // Call 2: Dispatch
        let (dispatch_url, dispatch_body, dispatch_bearer) = &calls[1];
        assert_eq!(dispatch_url, "https://relay.test/push/dispatch");
        assert_eq!(dispatch_bearer.as_deref(), Some("mock-relay-token-123"));
        let dispatch_val: Value = serde_json::from_slice(dispatch_body).unwrap();
        let dev = &dispatch_val["devices"][0];
        assert!(dev.get("envelope").is_some());
        assert_eq!(dev["environment"], "sandbox"); // development maps to sandbox
        assert_eq!(dev["token"], TOKEN_A1);
    }

    #[tokio::test]
    async fn push_test_batches_16_and_17_recipients_with_one_enrollment() {
        let root = root();
        setup_authorized_client(root.path(), CID_A);
        let transport = Arc::new(MockTransport::default());
        let app = api_router_with_transport(root.path(), PORTAL_URL, transport.clone());

        set_test_clock(None);

        for i in 0..17 {
            let token = format!("{:016x}", i + 1);
            call(
                &app,
                "POST",
                "/api/push/register",
                valid_register_body(&token, "app", VALID_KEY_B64),
                Some(basis(CID_A)),
            )
            .await;
        }

        let (status, body) = call(&app, "POST", "/api/push/test", Body::empty(), None).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["items"].as_array().unwrap().len(), 17);

        let calls = transport.calls.lock().unwrap();
        // 1 enrollment + 2 dispatches = 3 calls total
        assert_eq!(calls.len(), 3);
        assert!(calls[0].0.ends_with("/reach/push/relay-token"));
        assert!(calls[1].0.ends_with("/push/dispatch"));
        assert!(calls[2].0.ends_with("/push/dispatch"));

        let batch1: Value = serde_json::from_slice(&calls[1].1).unwrap();
        let batch2: Value = serde_json::from_slice(&calls[2].1).unwrap();
        assert_eq!(batch1["devices"].as_array().unwrap().len(), 16);
        assert_eq!(batch2["devices"].as_array().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn push_test_batch_failures_and_unverifiable_responses() {
        let root = root();
        setup_authorized_client(root.path(), CID_A);
        let transport = Arc::new(MockTransport::default());
        let app = api_router_with_transport(root.path(), PORTAL_URL, transport.clone());

        set_test_clock(None);
        call(
            &app,
            "POST",
            "/api/push/register",
            valid_register_body(TOKEN_A1, "app", VALID_KEY_B64),
            Some(basis(CID_A)),
        )
        .await;

        // 400
        *transport.dispatch_response.lock().unwrap() = Some(Ok(RelayReply {
            status: 400,
            body: b"bad".to_vec(),
        }));
        let (_, b) = call(&app, "POST", "/api/push/test", Body::empty(), None).await;
        assert_eq!(b["items"][0]["reason"], "relay_rejected_400");

        // 500
        *transport.dispatch_response.lock().unwrap() = Some(Ok(RelayReply {
            status: 500,
            body: b"internal error".to_vec(),
        }));
        let (_, b) = call(&app, "POST", "/api/push/test", Body::empty(), None).await;
        assert_eq!(b["items"][0]["reason"], "relay_rejected_500");

        // Non-JSON 200
        *transport.dispatch_response.lock().unwrap() = Some(Ok(RelayReply {
            status: 200,
            body: b"not json".to_vec(),
        }));
        let (_, b) = call(&app, "POST", "/api/push/test", Body::empty(), None).await;
        assert_eq!(b["items"][0]["reason"], "relay_response_unverifiable");

        // Too few results
        *transport.dispatch_response.lock().unwrap() = Some(Ok(RelayReply {
            status: 200,
            body: serde_json::to_vec(&json!({"results": []})).unwrap(),
        }));
        let (_, b) = call(&app, "POST", "/api/push/test", Body::empty(), None).await;
        assert_eq!(b["items"][0]["reason"], "relay_response_unverifiable");

        // Wrong token
        *transport.dispatch_response.lock().unwrap() = Some(Ok(RelayReply {
            status: 200,
            body: serde_json::to_vec(&json!({"results": [{"token": "wrong", "outcome": "sent"}]}))
                .unwrap(),
        }));
        let (_, b) = call(&app, "POST", "/api/push/test", Body::empty(), None).await;
        assert_eq!(b["items"][0]["reason"], "relay_response_unverifiable");

        // Invalid outcome
        *transport.dispatch_response.lock().unwrap() = Some(Ok(RelayReply {
            status: 200,
            body: serde_json::to_vec(
                &json!({"results": [{"token": TOKEN_A1, "outcome": "throttled"}]}),
            )
            .unwrap(),
        }));
        let (_, b) = call(&app, "POST", "/api/push/test", Body::empty(), None).await;
        assert_eq!(b["items"][0]["reason"], "relay_response_unverifiable");

        // Mix of sent/revoked/failed plus unknown field maps 1-to-1
        *transport.dispatch_response.lock().unwrap() = Some(Ok(RelayReply {
            status: 200,
            body: serde_json::to_vec(&json!({
                "results": [{
                    "token": TOKEN_A1,
                    "outcome": "revoked",
                    "reason": "unregistered",
                    "extra_unknown": 42
                }]
            }))
            .unwrap(),
        }));
        let (_, b) = call(&app, "POST", "/api/push/test", Body::empty(), None).await;
        assert_eq!(b["items"][0]["outcome"], "revoked");
        assert_eq!(b["items"][0]["reason"], "unregistered");
    }

    #[tokio::test]
    async fn push_test_17_recipients_partial_batch_timeout() {
        let root = root();
        setup_authorized_client(root.path(), CID_A);
        let transport = Arc::new(MockTransport::default());
        let app = api_router_with_transport(root.path(), PORTAL_URL, transport.clone());

        set_test_clock(None);
        for i in 0..17 {
            let token = format!("{:016x}", i + 1);
            call(
                &app,
                "POST",
                "/api/push/register",
                valid_register_body(&token, "app", VALID_KEY_B64),
                Some(basis(CID_A)),
            )
            .await;
        }

        // Batch 1 success, Batch 2 timeout
        let batch1_resp = {
            let results: Vec<Value> = (0..16)
                .map(|i| json!({"token": format!("{:016x}", i + 1), "outcome": "sent"}))
                .collect();
            Ok(RelayReply {
                status: 200,
                body: serde_json::to_vec(&json!({"results": results})).unwrap(),
            })
        };
        let batch2_resp = Err(RelayFault::Timeout);

        *transport.dispatch_responses.lock().unwrap() = vec![batch1_resp, batch2_resp];

        let (status, body) = call(&app, "POST", "/api/push/test", Body::empty(), None).await;
        assert_eq!(status, StatusCode::OK);
        let items = body["items"].as_array().unwrap();
        assert_eq!(items.len(), 17);
        for item in &items[..16] {
            assert_eq!(item["outcome"], "sent");
        }
        assert_eq!(items[16]["outcome"], "failed");
        assert_eq!(items[16]["reason"], "relay_timeout");
    }

    #[tokio::test]
    async fn push_test_enrollment_error_mappings() {
        let root = root();
        setup_authorized_client(root.path(), CID_A);
        let transport = Arc::new(MockTransport::default());
        let app = api_router_with_transport(root.path(), PORTAL_URL, transport.clone());

        set_test_clock(None);
        call(
            &app,
            "POST",
            "/api/push/register",
            valid_register_body(TOKEN_A1, "app", VALID_KEY_B64),
            Some(basis(CID_A)),
        )
        .await;

        for (enroll_reply, expected_reason) in [
            (Ok(RelayReply { status: 401, body: b"{}".to_vec() }), "relay_enrollment_rejected"),
            (Ok(RelayReply { status: 403, body: b"{}".to_vec() }), "relay_enrollment_rejected"),
            (Ok(RelayReply { status: 500, body: b"{}".to_vec() }), "relay_rejected_500"),
            (Ok(RelayReply { status: 200, body: serde_json::to_vec(&json!({"token": "", "token_type": "Bearer", "instance_id": "inst-1"})).unwrap() }), "relay_refused"),
            (Ok(RelayReply { status: 200, body: serde_json::to_vec(&json!({"token": "tok\r\n", "token_type": "Bearer", "instance_id": "inst-1"})).unwrap() }), "relay_refused"),
            (Ok(RelayReply { status: 200, body: serde_json::to_vec(&json!({"token": "valid-token", "token_type": "Basic", "instance_id": "inst-1"})).unwrap() }), "relay_refused"),
            (Ok(RelayReply { status: 200, body: serde_json::to_vec(&json!({"token": "valid-token", "token_type": "Bearer", "instance_id": "wrong-inst"})).unwrap() }), "relay_refused"),
            (Err(RelayFault::Connect), "relay_unreachable"),
            (Err(RelayFault::Timeout), "relay_unreachable"),
        ] {
            *transport.enroll_response.lock().unwrap() = Some(enroll_reply);
            let (_, b) = call(&app, "POST", "/api/push/test", Body::empty(), None).await;
            assert_eq!(b["items"][0]["outcome"], "failed");
            assert_eq!(b["items"][0]["reason"], expected_reason);
        }
    }

    #[tokio::test]
    async fn push_test_secret_leak_prevention() {
        let _capture = test_log::process_capture().await;
        test_log::clear();
        let root = root();
        setup_authorized_client(root.path(), CID_A);
        let transport = Arc::new(MockTransport::default());
        let app = api_router_with_transport(root.path(), PORTAL_URL, transport.clone());

        set_test_clock(None);
        call(
            &app,
            "POST",
            "/api/push/register",
            valid_register_body(TOKEN_A1, "app", VALID_KEY_B64),
            Some(basis(CID_A)),
        )
        .await;

        let hex_leak = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
        *transport.dispatch_response.lock().unwrap() = Some(Ok(RelayReply {
            status: 200,
            body: serde_json::to_vec(&json!({
                "results": [{
                    "token": TOKEN_A1,
                    "outcome": "failed",
                    "reason": hex_leak
                }]
            }))
            .unwrap(),
        }));

        let (_, b) = call(&app, "POST", "/api/push/test", Body::empty(), None).await;
        assert_eq!(b["items"][0]["reason"], "unspecified");

        let logs = test_log::records();
        for (_, _, msg) in &logs {
            assert!(!msg.contains(hex_leak));
            assert!(!msg.contains(TOKEN_A1));
            assert!(!msg.contains("mock-relay-token-123"));
        }
    }

    #[tokio::test]
    async fn push_test_runs_on_worker_thread_and_does_not_block_runtime() {
        let root = root();
        setup_authorized_client(root.path(), CID_A);
        let transport = Arc::new(MockTransport::default());

        let app = api_router_with_transport(root.path(), PORTAL_URL, transport.clone());
        set_test_clock(None);
        call(
            &app,
            "POST",
            "/api/push/register",
            valid_register_body(TOKEN_A1, "app", VALID_KEY_B64),
            Some(basis(CID_A)),
        )
        .await;

        let (entered_sender, entered) = std::sync::mpsc::channel();
        let (release, release_receiver) = std::sync::mpsc::channel();
        *transport.gate.lock().unwrap() = Some((entered_sender, release_receiver));
        let app_clone = app.clone();
        let handle = tokio::spawn(async move {
            call(&app_clone, "POST", "/api/push/test", Body::empty(), None).await
        });

        while entered.try_recv().is_err() && !handle.is_finished() {
            tokio::task::yield_now().await;
        }
        let (status_quick, _) = call(&app, "GET", "/api/push/status", Body::empty(), None).await;
        assert_eq!(status_quick, StatusCode::OK);
        assert!(
            !handle.is_finished(),
            "the push test must still be in its relay call while status answers"
        );

        release.send(()).unwrap();
        let (status_slow, _) = handle.await.unwrap();
        assert_eq!(status_slow, StatusCode::OK);
    }

    fn valid_android_register_body(
        endpoint: &str,
        p256dh: &str,
        auth: &str,
        push_key: &str,
    ) -> Vec<u8> {
        serde_json::to_vec(&json!({
            "platform": "android",
            "endpoint": endpoint,
            "p256dh": p256dh,
            "auth": auth,
            "push_key": push_key
        }))
        .unwrap()
    }

    fn valid_android_deregister_body(endpoint: &str) -> Vec<u8> {
        serde_json::to_vec(&json!({
            "platform": "android",
            "endpoint": endpoint
        }))
        .unwrap()
    }

    const TEST_UA_PUB_B64: &str =
        "BCVxsr7N_eNgVRqvHtD0zTZsEc6-VV-JvLexhqUzORcxaOzi6-AYWXvTBHm4bjyPjs7Vd8pZGH6SRpkNtoIAiw4";
    const TEST_UA_PRIV_B64: &str = "q1dXpw3UpT5VOmu_cf_v6ih07Aems3njxI-JWgLcM94";
    const TEST_AUTH_B64: &str = "BTBZMqHH6r4Tts7J_aSIgg";

    #[tokio::test]
    async fn android_web_push_round_trip_e2e() {
        let root = root();
        setup_authorized_client(root.path(), CID_A);
        let transport = Arc::new(MockTransport::default());
        let app = api_router_with_transport(root.path(), PORTAL_URL, transport.clone());
        set_test_clock(None);

        call(&app, "GET", "/api/push/vapid-key", Body::empty(), None).await;

        let push_key_bytes = [77u8; 32];
        let push_key_b64 = URL_SAFE_NO_PAD.encode(push_key_bytes);
        let push_key = PushKey::from_bytes(push_key_bytes);

        let (status_reg, body_reg) = call(
            &app,
            "POST",
            "/api/push/register",
            valid_android_register_body(
                "https://push.example.com/v1/sub123",
                TEST_UA_PUB_B64,
                TEST_AUTH_B64,
                &push_key_b64,
            ),
            Some(basis(CID_A)),
        )
        .await;
        assert_eq!(status_reg, StatusCode::CREATED);
        assert_eq!(body_reg["platform"], "android");
        assert_eq!(body_reg["target"], "push.example.com");
        assert!(body_reg.get("environment").is_none() || body_reg["environment"].is_null());

        let (status_test, body_test) =
            call(&app, "POST", "/api/push/test", Body::empty(), None).await;
        assert_eq!(status_test, StatusCode::OK);
        assert_eq!(body_test["total"], 1);
        assert_eq!(body_test["items"][0]["outcome"], "sent");
        assert_eq!(body_test["items"][0]["platform"], "android");
        assert_eq!(body_test["items"][0]["target"], "push.example.com");

        let calls = transport.bytes_calls.lock().unwrap().clone();
        assert_eq!(calls.len(), 1);
        let (url, headers, body) = &calls[0];
        assert_eq!(url, "https://push.example.com/v1/sub123");

        let header_map: std::collections::HashMap<String, String> =
            headers.clone().into_iter().collect();
        assert_eq!(
            header_map.get("Content-Encoding").map(String::as_str),
            Some("aes128gcm")
        );
        assert_eq!(header_map.get("TTL").map(String::as_str), Some("86400"));
        assert_eq!(header_map.get("Urgency").map(String::as_str), Some("high"));

        let auth_header = header_map
            .get("Authorization")
            .expect("Authorization header");
        assert!(
            auth_header.starts_with("vapid t="),
            "expected vapid auth header: {auth_header}"
        );
        assert!(
            auth_header.contains(", k="),
            "expected public key in auth header: {auth_header}"
        );

        // Decrypt with test decryptor
        let ua_priv: [u8; 32] = URL_SAFE_NO_PAD
            .decode(TEST_UA_PRIV_B64)
            .unwrap()
            .try_into()
            .unwrap();
        let ua_auth: [u8; 16] = URL_SAFE_NO_PAD
            .decode(TEST_AUTH_B64)
            .unwrap()
            .try_into()
            .unwrap();
        let decrypted_bytes = crate::web_push::decrypt_web_push_for_test(&ua_priv, &ua_auth, body)
            .expect("decrypt web push");

        // Sealed envelope opened with push_key
        let opened = crate::envelope::open_envelope(&push_key, &decrypted_bytes)
            .expect("open sealed envelope");
        assert_eq!(opened.title, "solstone");
        assert_eq!(opened.body, "test notification from your journal.");
        assert_eq!(opened.kind, "test");
    }

    #[tokio::test]
    async fn android_web_push_authorization_header_and_jwt_rules() {
        let root = root();
        setup_authorized_client(root.path(), CID_A);
        let transport = Arc::new(MockTransport::default());
        let app = api_router_with_transport(root.path(), PORTAL_URL, transport.clone());
        set_test_clock(None);

        call(&app, "GET", "/api/push/vapid-key", Body::empty(), None).await;

        let endpoints = [
            ("https://push.example.com/sub/1", "https://push.example.com"),
            (
                "https://push.example.com:443/sub/1",
                "https://push.example.com",
            ),
            (
                "https://push.example.com:8443/sub/1",
                "https://push.example.com:8443",
            ),
            ("https://[::1]:8443/sub/1", "https://[::1]:8443"),
        ];

        for (endpoint, expected_aud) in endpoints {
            transport.bytes_calls.lock().unwrap().clear();
            call(
                &app,
                "POST",
                "/api/push/register",
                valid_android_register_body(
                    endpoint,
                    TEST_UA_PUB_B64,
                    TEST_AUTH_B64,
                    VALID_KEY_B64,
                ),
                Some(basis(CID_A)),
            )
            .await;

            let (status, _) = call(&app, "POST", "/api/push/test", Body::empty(), None).await;
            assert_eq!(status, StatusCode::OK);

            let calls = transport.bytes_calls.lock().unwrap().clone();
            assert_eq!(calls.len(), 1);
            let (_, headers, _) = &calls[0];
            let header_map: std::collections::HashMap<String, String> =
                headers.clone().into_iter().collect();
            let auth_header = header_map
                .get("Authorization")
                .expect("Authorization header");

            let (t_part, k_part) = auth_header
                .strip_prefix("vapid ")
                .expect("vapid prefix")
                .split_once(", k=")
                .expect("split k");
            let jwt = t_part.strip_prefix("t=").expect("t= prefix");
            let pub_key_b64 = k_part;

            let jwt_parts: Vec<&str> = jwt.split('.').collect();
            assert_eq!(jwt_parts.len(), 3);

            let header_json: Value =
                serde_json::from_slice(&URL_SAFE_NO_PAD.decode(jwt_parts[0]).unwrap()).unwrap();
            assert_eq!(header_json["typ"], "JWT");
            assert_eq!(header_json["alg"], "ES256");

            let claims_json: Value =
                serde_json::from_slice(&URL_SAFE_NO_PAD.decode(jwt_parts[1]).unwrap()).unwrap();
            assert_eq!(claims_json["aud"], expected_aud);
            assert!(claims_json["exp"].as_i64().is_some());

            let sig_bytes = URL_SAFE_NO_PAD.decode(jwt_parts[2]).unwrap();
            let signing_input = format!("{}.{}", jwt_parts[0], jwt_parts[1]);
            let pub_key_bytes = URL_SAFE_NO_PAD.decode(pub_key_b64).unwrap();
            assert_eq!(pub_key_bytes.len(), 65);

            let peer_pub = ring::signature::UnparsedPublicKey::new(
                &ring::signature::ECDSA_P256_SHA256_FIXED,
                &pub_key_bytes,
            );
            peer_pub
                .verify(signing_input.as_bytes(), &sig_bytes)
                .expect("signature valid");

            let (del_status, _) = call_raw(
                &app,
                "DELETE",
                "/api/push/register",
                valid_android_deregister_body(endpoint),
                Some(basis(CID_A)),
            )
            .await;
            assert_eq!(del_status, StatusCode::NO_CONTENT);
        }
    }

    #[tokio::test]
    async fn android_web_push_error_outcome_mappings() {
        let root = root();
        setup_authorized_client(root.path(), CID_A);
        let transport = Arc::new(MockTransport::default());
        let app = api_router_with_transport(root.path(), PORTAL_URL, transport.clone());
        set_test_clock(None);

        call(&app, "GET", "/api/push/vapid-key", Body::empty(), None).await;

        call(
            &app,
            "POST",
            "/api/push/register",
            valid_android_register_body(
                "https://push.example.com/sub/err",
                TEST_UA_PUB_B64,
                TEST_AUTH_B64,
                VALID_KEY_B64,
            ),
            Some(basis(CID_A)),
        )
        .await;

        let cases: &[(Result<u16, RelayFault>, &str, Option<&str>)] = &[
            (Ok(404), "revoked", None),
            (Ok(410), "revoked", None),
            (Ok(500), "failed", Some("endpoint_rejected_500")),
            (Ok(301), "failed", Some("endpoint_rejected_301")),
            (Ok(302), "failed", Some("endpoint_rejected_302")),
            (Err(RelayFault::Timeout), "failed", Some("endpoint_timeout")),
            (
                Err(RelayFault::Connect),
                "failed",
                Some("endpoint_unreachable"),
            ),
            (
                Err(RelayFault::Transport),
                "failed",
                Some("endpoint_unreachable"),
            ),
        ];

        for (mock_result, expected_outcome, expected_reason) in cases {
            *transport.post_bytes_response.lock().unwrap() = Some(*mock_result);
            let (status, body) = call(&app, "POST", "/api/push/test", Body::empty(), None).await;
            assert_eq!(status, StatusCode::OK);
            assert_eq!(
                body["items"][0]["outcome"], *expected_outcome,
                "body is {body:#?}"
            );
            if let Some(reason) = expected_reason {
                assert_eq!(body["items"][0]["reason"], *reason);
            } else {
                assert!(body["items"][0].get("reason").is_none());
            }
        }
    }

    #[tokio::test]
    async fn android_web_push_registration_lifecycle_and_delete() {
        let root = root();
        setup_authorized_client(root.path(), CID_A);
        setup_authorized_client(root.path(), CID_B);
        let app = api_router(root.path(), PORTAL_URL);
        set_test_clock(None);

        // Register Android device
        let (status_reg, body_reg) = call(
            &app,
            "POST",
            "/api/push/register",
            valid_android_register_body(
                "https://push.example.com/v1/sub_life",
                TEST_UA_PUB_B64,
                TEST_AUTH_B64,
                VALID_KEY_B64,
            ),
            Some(basis(CID_A)),
        )
        .await;
        assert_eq!(status_reg, StatusCode::CREATED);
        assert_eq!(body_reg["platform"], "android");
        assert_eq!(body_reg["target"], "push.example.com");

        // Same registration returns 200 OK and replaces keys
        let (status_reg2, _) = call(
            &app,
            "POST",
            "/api/push/register",
            valid_android_register_body(
                "https://push.example.com/v1/sub_life",
                TEST_UA_PUB_B64,
                TEST_AUTH_B64,
                VALID_KEY_B64,
            ),
            Some(basis(CID_A)),
        )
        .await;
        assert_eq!(status_reg2, StatusCode::OK);

        // Status lists 1 device
        let (status_stat, body_stat) =
            call(&app, "GET", "/api/push/status", Body::empty(), None).await;
        assert_eq!(status_stat, StatusCode::OK);
        assert_eq!(body_stat["total"], 1);
        assert_eq!(body_stat["items"][0]["platform"], "android");
        assert_eq!(body_stat["items"][0]["target"], "push.example.com");

        // Accepted endpoint variations:
        // 2048-char endpoint
        let endpoint_2048 = format!("https://example.com/{}", "a".repeat(2028));
        assert_eq!(endpoint_2048.len(), 2048);
        let (s_2048, _) = call(
            &app,
            "POST",
            "/api/push/register",
            valid_android_register_body(
                &endpoint_2048,
                TEST_UA_PUB_B64,
                TEST_AUTH_B64,
                VALID_KEY_B64,
            ),
            Some(basis(CID_A)),
        )
        .await;
        assert_eq!(s_2048, StatusCode::CREATED);

        // https://fcm.example:443/x -> target is fcm.example
        let (s_fcm443, b_fcm443) = call(
            &app,
            "POST",
            "/api/push/register",
            valid_android_register_body(
                "https://fcm.example:443/x",
                TEST_UA_PUB_B64,
                TEST_AUTH_B64,
                VALID_KEY_B64,
            ),
            Some(basis(CID_A)),
        )
        .await;
        assert_eq!(s_fcm443, StatusCode::CREATED);
        assert_eq!(b_fcm443["target"], "fcm.example");

        // uppercase host -> target is fcm.example
        let (s_upper, b_upper) = call(
            &app,
            "POST",
            "/api/push/register",
            valid_android_register_body(
                "https://FCM.EXAMPLE/x",
                TEST_UA_PUB_B64,
                TEST_AUTH_B64,
                VALID_KEY_B64,
            ),
            Some(basis(CID_A)),
        )
        .await;
        assert_eq!(s_upper, StatusCode::CREATED);
        assert_eq!(b_upper["target"], "fcm.example");

        // https://[FE80::1]:8443/x -> target is [fe80::1]
        let (s_ipv6, b_ipv6) = call(
            &app,
            "POST",
            "/api/push/register",
            valid_android_register_body(
                "https://[FE80::1]:8443/x",
                TEST_UA_PUB_B64,
                TEST_AUTH_B64,
                VALID_KEY_B64,
            ),
            Some(basis(CID_A)),
        )
        .await;
        assert_eq!(s_ipv6, StatusCode::CREATED);
        assert_eq!(b_ipv6["target"], "[fe80::1]");

        // Steal: endpoint held by CID_A moves to CID_B
        let (s_move, _) = call(
            &app,
            "POST",
            "/api/push/register",
            valid_android_register_body(
                "https://push.example.com/v1/sub_life",
                TEST_UA_PUB_B64,
                TEST_AUTH_B64,
                VALID_KEY_B64,
            ),
            Some(basis(CID_B)),
        )
        .await;
        assert_eq!(s_move, StatusCode::CREATED);

        // DELETE of an http endpoint is 400
        let (status_del_http, resp_del_http) = call(
            &app,
            "DELETE",
            "/api/push/register",
            valid_android_deregister_body("http://push.example.com/v1/sub_life"),
            Some(basis(CID_A)),
        )
        .await;
        assert_eq!(status_del_http, StatusCode::BAD_REQUEST);
        assert_eq!(resp_del_http["reason_code"], "push_request_invalid");

        // DELETE is 204 even when nothing matched
        let (status_del_nomatch, del_nomatch_bytes) = call_raw(
            &app,
            "DELETE",
            "/api/push/register",
            valid_android_deregister_body("https://push.example.com/v1/nonexistent"),
            Some(basis(CID_A)),
        )
        .await;
        assert_eq!(status_del_nomatch, StatusCode::NO_CONTENT);
        assert!(del_nomatch_bytes.is_empty());

        // Delete the device on CID_B
        let (status_del, del_bytes) = call_raw(
            &app,
            "DELETE",
            "/api/push/register",
            valid_android_deregister_body("https://push.example.com/v1/sub_life"),
            Some(basis(CID_B)),
        )
        .await;
        assert_eq!(status_del, StatusCode::NO_CONTENT);
        assert!(del_bytes.is_empty());
    }

    #[tokio::test]
    async fn vapid_key_endpoint_lifecycle_and_permissions() {
        set_test_clock(Some(
            OffsetDateTime::parse(
                "2026-09-24T00:00:00Z",
                &time::format_description::well_known::Rfc3339,
            )
            .unwrap(),
        ));
        let root_life = root();
        let app = api_router(root_life.path(), PORTAL_URL);

        // GET /api/push/vapid-key generates key
        let (status1, body1) = call(&app, "GET", "/api/push/vapid-key", Body::empty(), None).await;
        assert_eq!(status1, StatusCode::OK);
        let pub_key1 = body1["public_key"].as_str().expect("public_key str");
        assert_eq!(pub_key1.len(), 87);
        let decoded1 = URL_SAFE_NO_PAD.decode(pub_key1).expect("decode base64url");
        assert_eq!(decoded1.len(), 65);
        assert_eq!(decoded1[0], 0x04);

        // On unix, verify 0600 permissions
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let vapid_path = root_life.path().join("config/push-vapid.json");
            let mode = fs::metadata(&vapid_path).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600);
        }

        // Subsequent GET returns identical key
        let (status2, body2) = call(&app, "GET", "/api/push/vapid-key", Body::empty(), None).await;
        assert_eq!(status2, StatusCode::OK);
        assert_eq!(body2["public_key"], pub_key1);

        // Corrupt push-vapid.json causes 503 on vapid-key endpoint
        let vapid_path = root_life.path().join("config/push-vapid.json");
        fs::write(&vapid_path, b"not json").unwrap();
        let (status_503, body_503) =
            call(&app, "GET", "/api/push/vapid-key", Body::empty(), None).await;
        assert_eq!(status_503, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(body_503["reason_code"], "push_vapid_key_unavailable");

        // Corrupt push-vapid.json marks Android items failed with vapid_key_unavailable
        setup_authorized_client(root_life.path(), CID_A);
        let reg_path = root_life.path().join("config/push-registry.json");
        let reg_data = json!({
            "version": 2,
            "devices": [{
                "platform": "android",
                "cid": CID_A,
                "endpoint": "https://push.example.com/sub/1",
                "p256dh": TEST_UA_PUB_B64,
                "auth": TEST_AUTH_B64,
                "push_key": VALID_KEY_B64,
                "registered_at": "2026-09-24T00:00:00Z"
            }]
        });
        fs::write(&reg_path, serde_json::to_vec(&reg_data).unwrap()).unwrap();
        let (status_test_err, body_test_err) =
            call(&app, "POST", "/api/push/test", Body::empty(), None).await;
        assert_eq!(status_test_err, StatusCode::OK);
        assert_eq!(body_test_err["items"][0]["outcome"], "failed");
        assert_eq!(body_test_err["items"][0]["reason"], "vapid_key_unavailable");

        // Test hook race: absent hook creates key before create under lock, proving double-check works
        let root_race = root();
        let app_race = api_router(root_race.path(), PORTAL_URL);
        let root_race_path = root_race.path().to_path_buf();
        crate::vapid::set_test_absent_hook(
            root_race.path(),
            Some(Box::new(move || {
                let _ = crate::vapid::create_vapid_key(
                    &root_race_path,
                    "2026-09-24T00:00:00Z".to_owned(),
                );
            })),
        );
        let (status_race, body_race) =
            call(&app_race, "GET", "/api/push/vapid-key", Body::empty(), None).await;
        crate::vapid::set_test_absent_hook(root_race.path(), None);
        assert_eq!(status_race, StatusCode::OK);
        assert_eq!(body_race["public_key"].as_str().unwrap().len(), 87);
        set_test_clock(None);
    }

    #[tokio::test]
    async fn status_endpoint_returns_stored_android_fixture_and_rejects_corrupt() {
        let root = root();
        let app = api_router(root.path(), PORTAL_URL);
        let reg_path = root.path().join("config/push-registry.json");
        fs::create_dir_all(root.path().join("config")).unwrap();

        // Valid Android fixture in status
        let valid_fixture = json!({
            "version": 2,
            "devices": [{
                "platform": "android",
                "cid": CID_A,
                "endpoint": "https://push.example.com/sub/1",
                "p256dh": TEST_UA_PUB_B64,
                "auth": TEST_AUTH_B64,
                "push_key": VALID_KEY_B64,
                "registered_at": "2026-09-24T00:00:00Z"
            }]
        });
        fs::write(&reg_path, serde_json::to_vec(&valid_fixture).unwrap()).unwrap();
        let (status_ok, body_ok) = call(&app, "GET", "/api/push/status", Body::empty(), None).await;
        assert_eq!(status_ok, StatusCode::OK);
        assert_eq!(body_ok["total"], 1);
        assert_eq!(body_ok["items"][0]["platform"], "android");
        assert_eq!(body_ok["items"][0]["target"], "push.example.com");

        // Stored corrupt variations:
        // stored http endpoint, bad p256dh, 15-byte auth, duplicate (cid, endpoint),
        // one endpoint under two CIDs, and android row carrying device_token
        let corrupt_fixtures = [
            json!({
                "version": 2,
                "devices": [{
                    "platform": "android",
                    "cid": CID_A,
                    "endpoint": "http://push.example.com/sub/1",
                    "p256dh": TEST_UA_PUB_B64,
                    "auth": TEST_AUTH_B64,
                    "push_key": VALID_KEY_B64,
                    "registered_at": "2026-09-24T00:00:00Z"
                }]
            }),
            json!({
                "version": 2,
                "devices": [{
                    "platform": "android",
                    "cid": CID_A,
                    "endpoint": "https://push.example.com/sub/1",
                    "p256dh": "invalid_p256dh_length",
                    "auth": TEST_AUTH_B64,
                    "push_key": VALID_KEY_B64,
                    "registered_at": "2026-09-24T00:00:00Z"
                }]
            }),
            json!({
                "version": 2,
                "devices": [{
                    "platform": "android",
                    "cid": CID_A,
                    "endpoint": "https://push.example.com/sub/1",
                    "p256dh": TEST_UA_PUB_B64,
                    "auth": URL_SAFE_NO_PAD.encode([0u8; 15]),
                    "push_key": VALID_KEY_B64,
                    "registered_at": "2026-09-24T00:00:00Z"
                }]
            }),
            json!({
                "version": 2,
                "devices": [
                    {
                        "platform": "android",
                        "cid": CID_A,
                        "endpoint": "https://push.example.com/sub/1",
                        "p256dh": TEST_UA_PUB_B64,
                        "auth": TEST_AUTH_B64,
                        "push_key": VALID_KEY_B64,
                        "registered_at": "2026-09-24T00:00:00Z"
                    },
                    {
                        "platform": "android",
                        "cid": CID_A,
                        "endpoint": "https://push.example.com/sub/1",
                        "p256dh": TEST_UA_PUB_B64,
                        "auth": TEST_AUTH_B64,
                        "push_key": VALID_KEY_B64,
                        "registered_at": "2026-09-24T00:00:00Z"
                    }
                ]
            }),
            json!({
                "version": 2,
                "devices": [
                    {
                        "platform": "android",
                        "cid": CID_A,
                        "endpoint": "https://push.example.com/sub/1",
                        "p256dh": TEST_UA_PUB_B64,
                        "auth": TEST_AUTH_B64,
                        "push_key": VALID_KEY_B64,
                        "registered_at": "2026-09-24T00:00:00Z"
                    },
                    {
                        "platform": "android",
                        "cid": CID_B,
                        "endpoint": "https://push.example.com/sub/1",
                        "p256dh": TEST_UA_PUB_B64,
                        "auth": TEST_AUTH_B64,
                        "push_key": VALID_KEY_B64,
                        "registered_at": "2026-09-24T00:00:00Z"
                    }
                ]
            }),
            json!({
                "version": 2,
                "devices": [{
                    "platform": "android",
                    "cid": CID_A,
                    "endpoint": "https://push.example.com/sub/1",
                    "p256dh": TEST_UA_PUB_B64,
                    "auth": TEST_AUTH_B64,
                    "push_key": VALID_KEY_B64,
                    "device_token": TOKEN_A1,
                    "registered_at": "2026-09-24T00:00:00Z"
                }]
            }),
        ];

        for corrupt_fixture in corrupt_fixtures {
            let corrupt_bytes = serde_json::to_vec(&corrupt_fixture).unwrap();
            fs::write(&reg_path, &corrupt_bytes).unwrap();

            let (s_stat, b_stat) = call(&app, "GET", "/api/push/status", Body::empty(), None).await;
            assert_eq!(s_stat, StatusCode::SERVICE_UNAVAILABLE);
            assert_eq!(b_stat["reason_code"], "push_registry_unavailable");

            let (s_test, b_test) = call(&app, "POST", "/api/push/test", Body::empty(), None).await;
            assert_eq!(s_test, StatusCode::SERVICE_UNAVAILABLE);
            assert_eq!(b_test["reason_code"], "push_registry_unavailable");

            let (s_reg, b_reg) = call(
                &app,
                "POST",
                "/api/push/register",
                valid_android_register_body(
                    "https://push.example.com/v1/sub_new",
                    TEST_UA_PUB_B64,
                    TEST_AUTH_B64,
                    VALID_KEY_B64,
                ),
                Some(basis(CID_A)),
            )
            .await;
            assert_eq!(s_reg, StatusCode::SERVICE_UNAVAILABLE);
            assert_eq!(b_reg["reason_code"], "push_registry_unavailable");

            let (s_del, b_del) = call(
                &app,
                "DELETE",
                "/api/push/register",
                valid_android_deregister_body("https://push.example.com/sub/1"),
                Some(basis(CID_A)),
            )
            .await;
            assert_eq!(s_del, StatusCode::SERVICE_UNAVAILABLE);
            assert_eq!(b_del["reason_code"], "push_registry_unavailable");

            assert_eq!(fs::read(&reg_path).unwrap(), corrupt_bytes);
        }
    }

    #[tokio::test]
    async fn stored_off_curve_p256dh_fails_encrypt_and_does_not_post() {
        let root = root();
        setup_authorized_client(root.path(), CID_A);
        let transport = Arc::new(MockTransport::default());
        let app = api_router_with_transport(root.path(), PORTAL_URL, transport.clone());
        set_test_clock(Some(
            OffsetDateTime::parse(
                "2026-09-24T00:00:00Z",
                &time::format_description::well_known::Rfc3339,
            )
            .unwrap(),
        ));

        call(&app, "GET", "/api/push/vapid-key", Body::empty(), None).await;

        let reg_path = root.path().join("config/push-registry.json");
        fs::create_dir_all(root.path().join("config")).unwrap();

        // 65-byte uncompressed key starting with 0x04, but off-curve
        let off_curve_bytes = [0x04u8; 65];
        let off_curve_b64 = URL_SAFE_NO_PAD.encode(off_curve_bytes);

        let fixture = json!({
            "version": 2,
            "devices": [{
                "platform": "android",
                "cid": CID_A,
                "endpoint": "https://push.example.com/sub/offcurve",
                "p256dh": off_curve_b64,
                "auth": TEST_AUTH_B64,
                "push_key": VALID_KEY_B64,
                "registered_at": "2026-09-24T00:00:00Z"
            }]
        });
        fs::write(&reg_path, serde_json::to_vec(&fixture).unwrap()).unwrap();

        let (status_stat, body_stat) =
            call(&app, "GET", "/api/push/status", Body::empty(), None).await;
        assert_eq!(status_stat, StatusCode::OK);
        assert_eq!(body_stat["items"][0]["target"], "push.example.com");

        let (status_test, body_test) =
            call(&app, "POST", "/api/push/test", Body::empty(), None).await;
        assert_eq!(status_test, StatusCode::OK);
        assert_eq!(body_test["items"][0]["outcome"], "failed");
        assert_eq!(body_test["items"][0]["reason"], "encrypt_failed");
        assert_eq!(transport.bytes_calls.lock().unwrap().len(), 0);
        set_test_clock(None);
    }

    #[tokio::test]
    async fn stored_invalid_endpoints_produce_endpoint_invalid_and_do_not_post() {
        let root = root();
        setup_authorized_client(root.path(), CID_A);
        let transport = Arc::new(MockTransport::default());
        let app = api_router_with_transport(root.path(), PORTAL_URL, transport.clone());
        set_test_clock(Some(
            OffsetDateTime::parse(
                "2026-09-24T00:00:00Z",
                &time::format_description::well_known::Rfc3339,
            )
            .unwrap(),
        ));

        call(&app, "GET", "/api/push/vapid-key", Body::empty(), None).await;

        let reg_path = root.path().join("config/push-registry.json");
        fs::create_dir_all(root.path().join("config")).unwrap();

        let endpoints = [
            "https://[::1/x",
            "https://:443/x",
            "https://h:99999/x",
            "https://ex!ample/x",
            "https://valid.example.com/x",
        ];

        let devices: Vec<Value> = endpoints
            .iter()
            .map(|ep| {
                json!({
                    "platform": "android",
                    "cid": CID_A,
                    "endpoint": ep,
                    "p256dh": TEST_UA_PUB_B64,
                    "auth": TEST_AUTH_B64,
                    "push_key": VALID_KEY_B64,
                    "registered_at": "2026-09-24T00:00:00Z"
                })
            })
            .collect();

        let fixture = json!({
            "version": 2,
            "devices": devices
        });
        fs::write(&reg_path, serde_json::to_vec(&fixture).unwrap()).unwrap();

        let (status_stat, body_stat) =
            call(&app, "GET", "/api/push/status", Body::empty(), None).await;
        assert_eq!(status_stat, StatusCode::OK);
        assert_eq!(body_stat["total"], 5);

        let (status_test, body_test) =
            call(&app, "POST", "/api/push/test", Body::empty(), None).await;
        assert_eq!(status_test, StatusCode::OK);
        let items = body_test["items"].as_array().unwrap();
        assert_eq!(items.len(), 5);

        for item in items {
            let is_target_invalid = item["target"] == "invalid";
            let is_reason_endpoint_invalid =
                item.get("reason").and_then(Value::as_str) == Some("endpoint_invalid");
            assert_eq!(
                is_target_invalid, is_reason_endpoint_invalid,
                "for item {item:?}, target == invalid must match reason == endpoint_invalid"
            );
        }

        let valid_item = items
            .iter()
            .find(|i| i["target"] == "valid.example.com")
            .unwrap();
        assert_eq!(valid_item["outcome"], "sent");
        assert_eq!(transport.bytes_calls.lock().unwrap().len(), 1);
        set_test_clock(None);
    }

    #[tokio::test]
    async fn mixed_ios_and_android_dispatch_and_isolation() {
        let root_mixed = root();
        setup_authorized_client(root_mixed.path(), CID_A);
        let transport = Arc::new(MockTransport::default());
        let app = api_router_with_transport(root_mixed.path(), PORTAL_URL, transport.clone());
        set_test_clock(None);

        call(&app, "GET", "/api/push/vapid-key", Body::empty(), None).await;

        // Register both iOS and Android
        call(
            &app,
            "POST",
            "/api/push/register",
            valid_register_body(TOKEN_A1, "app", VALID_KEY_B64),
            Some(basis(CID_A)),
        )
        .await;
        call(
            &app,
            "POST",
            "/api/push/register",
            valid_android_register_body(
                "https://push.example.com/sub/mix",
                TEST_UA_PUB_B64,
                TEST_AUTH_B64,
                VALID_KEY_B64,
            ),
            Some(basis(CID_A)),
        )
        .await;

        // Relay fails, Android still succeeds
        *transport.enroll_response.lock().unwrap() = Some(Err(RelayFault::Connect));
        *transport.post_bytes_response.lock().unwrap() = Some(Ok(201));

        let (status1, body1) = call(&app, "POST", "/api/push/test", Body::empty(), None).await;
        assert_eq!(status1, StatusCode::OK);
        assert_eq!(body1["total"], 2);
        let items1 = body1["items"].as_array().unwrap();
        let ios_item = items1.iter().find(|i| i["platform"] == "ios").unwrap();
        let android_item = items1.iter().find(|i| i["platform"] == "android").unwrap();
        assert_eq!(ios_item["outcome"], "failed");
        assert_eq!(ios_item["reason"], "relay_unreachable");
        assert_eq!(android_item["outcome"], "sent");

        // Android endpoint fails, iOS still succeeds
        *transport.enroll_response.lock().unwrap() = None;
        *transport.post_bytes_response.lock().unwrap() = Some(Ok(500));

        let (status2, body2) = call(&app, "POST", "/api/push/test", Body::empty(), None).await;
        assert_eq!(status2, StatusCode::OK);
        let items2 = body2["items"].as_array().unwrap();
        let ios_item2 = items2.iter().find(|i| i["platform"] == "ios").unwrap();
        let android_item2 = items2.iter().find(|i| i["platform"] == "android").unwrap();
        assert_eq!(ios_item2["outcome"], "sent");
        assert_eq!(android_item2["outcome"], "failed");
        assert_eq!(android_item2["reason"], "endpoint_rejected_500");

        // Android-only registry does NOT contact relay
        let root_android_only = root();
        setup_authorized_client(root_android_only.path(), CID_A);
        let transport_ao = Arc::new(MockTransport::default());
        let app_ao =
            api_router_with_transport(root_android_only.path(), PORTAL_URL, transport_ao.clone());
        call(&app_ao, "GET", "/api/push/vapid-key", Body::empty(), None).await;
        call(
            &app_ao,
            "POST",
            "/api/push/register",
            valid_android_register_body(
                "https://push.example.com/sub/only",
                TEST_UA_PUB_B64,
                TEST_AUTH_B64,
                VALID_KEY_B64,
            ),
            Some(basis(CID_A)),
        )
        .await;

        let (status_ao, body_ao) =
            call(&app_ao, "POST", "/api/push/test", Body::empty(), None).await;
        assert_eq!(status_ao, StatusCode::OK);
        assert_eq!(body_ao["items"][0]["outcome"], "sent");
        assert_eq!(
            transport_ao.calls.lock().unwrap().len(),
            0,
            "relay should never be called for android-only"
        );
    }

    #[tokio::test]
    async fn trace_level_logs_omit_all_secrets() {
        let _capture = test_log::process_capture().await;
        test_log::clear();
        test_log::set_capture_level(log::LevelFilter::Trace);
        log::trace!(target: "solstone_core_push", "test trace marker");

        let root = root();
        setup_authorized_client(root.path(), CID_A);
        let transport = Arc::new(MockTransport::default());
        // Return 500 so that execute_push_test logs warn summary line
        *transport.post_bytes_response.lock().unwrap() = Some(Ok(500));

        let app = api_router_with_transport(root.path(), PORTAL_URL, transport.clone());
        set_test_clock(None);

        let push_key_raw = [0x99u8; 32];
        let push_key_b64 = URL_SAFE_NO_PAD.encode(push_key_raw);
        let push_key_hex = (0..32).map(|_| "99").collect::<String>();

        call(
            &app,
            "POST",
            "/api/push/register",
            valid_android_register_body(
                "https://push.example.com/sub/trace",
                TEST_UA_PUB_B64,
                TEST_AUTH_B64,
                &push_key_b64,
            ),
            Some(basis(CID_A)),
        )
        .await;

        call(&app, "GET", "/api/push/vapid-key", Body::empty(), None).await;
        call(&app, "POST", "/api/push/test", Body::empty(), None).await;

        let logs = test_log::records();
        let push_logs: Vec<_> = logs
            .iter()
            .filter(|(_, target, _)| target.starts_with("solstone_core_push"))
            .collect();

        // Require both trace message and send warn summary
        assert!(
            push_logs
                .iter()
                .any(|(lvl, _, msg)| *lvl == log::Level::Trace && msg.contains("test trace marker")),
            "expected trace level log"
        );
        assert!(
            push_logs
                .iter()
                .any(|(lvl, _, msg)| *lvl == log::Level::Warn
                    && msg.starts_with("push test delivery sent=")),
            "expected warn summary log"
        );

        for (_, _, msg) in &push_logs {
            assert!(!msg.contains(&push_key_b64), "found push_key in log: {msg}");
            assert!(
                !msg.contains(&push_key_hex),
                "found push_key hex in log: {msg}"
            );
            assert!(
                !msg.contains(TEST_UA_PRIV_B64),
                "found receiver privkey in log: {msg}"
            );
            assert!(
                !msg.contains(TEST_AUTH_B64),
                "found auth secret in log: {msg}"
            );
        }

        test_log::set_capture_level(log::LevelFilter::Info);
    }

    #[tokio::test]
    async fn presentation_header_only_exact_one_opts_in() {
        let root = root();
        setup_authorized_client(root.path(), CID_A);
        let app = api_router(root.path(), PORTAL_URL);
        let t = OffsetDateTime::from_unix_timestamp(1_758_672_000).unwrap();
        set_test_clock(Some(t));

        // 1. iOS: header raw "1" creates matching grant
        let (s_ios, b_ios) = call_with_headers(
            &app,
            "POST",
            "/api/push/register",
            valid_register_body(TOKEN_A1, "org.example", VALID_KEY_B64),
            Some(basis(CID_A)),
            &[("x-solstone-push-presentation", "1")],
        )
        .await;
        assert_eq!(s_ios, StatusCode::CREATED);
        assert_eq!(b_ios["platform"], "ios");
        assert_eq!(b_ios["target"], "...cdef");
        assert_eq!(b_ios["environment"], "development");
        assert_eq!(b_ios["registered_at"], "2025-09-24T00:00:00Z");
        let ios_obj = b_ios.as_object().unwrap();
        let mut ios_keys: Vec<&str> = ios_obj.keys().map(String::as_str).collect();
        ios_keys.sort();
        assert_eq!(
            ios_keys,
            ["environment", "platform", "registered_at", "target"]
        );

        let cap_path = root.path().join("config/push-capabilities.json");
        let cap_doc: crate::capability::CapabilityDocument =
            serde_json::from_slice(&fs::read(&cap_path).unwrap()).unwrap();
        assert_eq!(cap_doc.grants.len(), 1);
        let key = PushKey::from_bytes(
            URL_SAFE_NO_PAD
                .decode(VALID_KEY_B64)
                .unwrap()
                .try_into()
                .unwrap(),
        );
        assert!(crate::capability::grant_matches(
            &cap_doc.grants[0],
            PushPlatform::Ios,
            CID_A,
            TOKEN_A1,
            &key,
            "2025-09-24T00:00:00Z",
        ));

        // 2. Android: header raw "1" creates matching grant
        call(&app, "GET", "/api/push/vapid-key", Body::empty(), None).await;
        let (s_and, b_and) = call_with_headers(
            &app,
            "POST",
            "/api/push/register",
            valid_android_register_body(
                "https://push.example.com/sub/1",
                TEST_UA_PUB_B64,
                TEST_AUTH_B64,
                VALID_KEY_B64,
            ),
            Some(basis(CID_A)),
            &[("x-solstone-push-presentation", "1")],
        )
        .await;
        assert_eq!(s_and, StatusCode::CREATED);
        assert_eq!(b_and["platform"], "android");
        assert_eq!(b_and["target"], "push.example.com");
        assert_eq!(b_and["registered_at"], "2025-09-24T00:00:00Z");
        let and_obj = b_and.as_object().unwrap();
        let mut and_keys: Vec<&str> = and_obj.keys().map(String::as_str).collect();
        and_keys.sort();
        assert_eq!(and_keys, ["platform", "registered_at", "target"]);

        let cap_doc: crate::capability::CapabilityDocument =
            serde_json::from_slice(&fs::read(&cap_path).unwrap()).unwrap();
        assert_eq!(cap_doc.grants.len(), 2);

        // 3. Bad headers do not create / leave grants when re-registering with frozen clock:
        // Headers to test: Absent, "2", "true", "1 ", "", two "1"s
        let bad_header_sets: Vec<&[(&str, &str)]> = vec![
            &[],
            &[("x-solstone-push-presentation", "2")],
            &[("x-solstone-push-presentation", "true")],
            &[("x-solstone-push-presentation", "1 ")],
            &[("x-solstone-push-presentation", "")],
            &[
                ("x-solstone-push-presentation", "1"),
                ("x-solstone-push-presentation", "1"),
            ],
        ];

        for bad_headers in bad_header_sets {
            // Re-opt in first so a grant is present
            let (s_in, _) = call_with_headers(
                &app,
                "POST",
                "/api/push/register",
                valid_register_body(TOKEN_A1, "org.example", VALID_KEY_B64),
                Some(basis(CID_A)),
                &[("x-solstone-push-presentation", "1")],
            )
            .await;
            assert_eq!(s_in, StatusCode::OK);
            let doc_before: crate::capability::CapabilityDocument =
                serde_json::from_slice(&fs::read(&cap_path).unwrap()).unwrap();
            assert!(doc_before.grants.iter().any(|g| g.identity == TOKEN_A1));

            // Re-register with bad headers at frozen clock
            let (s_bad, _) = call_with_headers(
                &app,
                "POST",
                "/api/push/register",
                valid_register_body(TOKEN_A1, "org.example", VALID_KEY_B64),
                Some(basis(CID_A)),
                bad_headers,
            )
            .await;
            assert_eq!(s_bad, StatusCode::OK);

            let doc_after: crate::capability::CapabilityDocument =
                serde_json::from_slice(&fs::read(&cap_path).unwrap()).unwrap();
            assert!(
                !doc_after.grants.iter().any(|g| g.identity == TOKEN_A1),
                "grant remained after re-register with bad header set {:?}",
                bad_headers
            );
        }

        // Unknown JSON key still 400 push_request_invalid and does not write a grant
        let bad_body = serde_json::to_vec(&json!({
            "platform": "ios",
            "device_token": TOKEN_A2,
            "bundle_id": "org.example",
            "environment": "development",
            "push_key": VALID_KEY_B64,
            "extra_key": "disallowed"
        }))
        .unwrap();
        let (s_invalid, b_invalid) = call_with_headers(
            &app,
            "POST",
            "/api/push/register",
            bad_body,
            Some(basis(CID_A)),
            &[("x-solstone-push-presentation", "1")],
        )
        .await;
        assert_eq!(s_invalid, StatusCode::BAD_REQUEST);
        assert_eq!(b_invalid["reason_code"], "push_request_invalid");

        let doc_final: crate::capability::CapabilityDocument =
            serde_json::from_slice(&fs::read(&cap_path).unwrap()).unwrap();
        assert!(!doc_final.grants.iter().any(|g| g.identity == TOKEN_A2));

        set_test_clock(None);
        crate::capability::clear_test_capability_hooks();
    }

    #[tokio::test]
    async fn opted_in_registry_row_keeps_current_device_keys() {
        let root = root();
        setup_authorized_client(root.path(), CID_A);
        let app = api_router(root.path(), PORTAL_URL);
        set_test_clock(None);

        call(&app, "GET", "/api/push/vapid-key", Body::empty(), None).await;

        let (s1, _) = call_with_headers(
            &app,
            "POST",
            "/api/push/register",
            valid_register_body(TOKEN_A1, "org.example", VALID_KEY_B64),
            Some(basis(CID_A)),
            &[("x-solstone-push-presentation", "1")],
        )
        .await;
        assert_eq!(s1, StatusCode::CREATED);

        let (s2, _) = call_with_headers(
            &app,
            "POST",
            "/api/push/register",
            valid_android_register_body(
                "https://push.example.com/sub/1",
                TEST_UA_PUB_B64,
                TEST_AUTH_B64,
                VALID_KEY_B64,
            ),
            Some(basis(CID_A)),
            &[("x-solstone-push-presentation", "1")],
        )
        .await;
        assert_eq!(s2, StatusCode::CREATED);

        let reg_path = root.path().join("config/push-registry.json");
        let reg_bytes = fs::read(&reg_path).expect("read push-registry.json");

        // Deserializes cleanly as RegistryV2
        let parsed_v2: crate::store::RegistryV2 =
            serde_json::from_slice(&reg_bytes).expect("deserialize RegistryV2");
        assert_eq!(parsed_v2.devices.len(), 2);

        // Raw json check on each device object
        let reg_val: Value = serde_json::from_slice(&reg_bytes).unwrap();
        let devices = reg_val["devices"].as_array().unwrap();
        assert_eq!(devices.len(), 2);

        for dev in devices {
            let obj = dev.as_object().unwrap();
            let mut keys: Vec<&str> = obj.keys().map(String::as_str).collect();
            keys.sort();
            let platform = dev["platform"].as_str().unwrap();
            if platform == "ios" {
                assert_eq!(
                    keys,
                    [
                        "bundle_id",
                        "cid",
                        "device_token",
                        "environment",
                        "platform",
                        "push_key",
                        "registered_at"
                    ]
                );
            } else if platform == "android" {
                assert_eq!(
                    keys,
                    [
                        "auth",
                        "cid",
                        "endpoint",
                        "p256dh",
                        "platform",
                        "push_key",
                        "registered_at"
                    ]
                );
            } else {
                panic!("unexpected platform: {platform}");
            }
            assert!(dev.get("presentation").is_none());
            assert!(dev.get("identity").is_none());
            assert!(dev.get("grants").is_none());
        }

        crate::capability::clear_test_capability_hooks();
    }

    #[tokio::test]
    async fn mixed_batch_presentation_follows_current_binding() {
        let root = root();
        setup_authorized_client(root.path(), CID_A);
        let transport = Arc::new(MockTransport::default());
        let app = api_router_with_transport(root.path(), PORTAL_URL, transport.clone());
        set_test_clock(None);

        call(&app, "GET", "/api/push/vapid-key", Body::empty(), None).await;

        // 4 recipients:
        // 1. Opted-in iOS
        call_with_headers(
            &app,
            "POST",
            "/api/push/register",
            valid_register_body(TOKEN_A1, "org.example", VALID_KEY_B64),
            Some(basis(CID_A)),
            &[("x-solstone-push-presentation", "1")],
        )
        .await;

        // 2. Headerless iOS
        call(
            &app,
            "POST",
            "/api/push/register",
            valid_register_body(TOKEN_A2, "org.example", VALID_KEY_B64),
            Some(basis(CID_A)),
        )
        .await;

        // 3. Opted-in Android
        call_with_headers(
            &app,
            "POST",
            "/api/push/register",
            valid_android_register_body(
                "https://push.example.com/sub/opted_in",
                TEST_UA_PUB_B64,
                TEST_AUTH_B64,
                VALID_KEY_B64,
            ),
            Some(basis(CID_A)),
            &[("x-solstone-push-presentation", "1")],
        )
        .await;

        // 4. Headerless Android
        call(
            &app,
            "POST",
            "/api/push/register",
            valid_android_register_body(
                "https://push.example.com/sub/headerless",
                TEST_UA_PUB_B64,
                TEST_AUTH_B64,
                VALID_KEY_B64,
            ),
            Some(basis(CID_A)),
        )
        .await;

        // POST /api/push/test
        let (s_test, b_test) = call(&app, "POST", "/api/push/test", Body::empty(), None).await;
        assert_eq!(s_test, StatusCode::OK);
        assert_eq!(b_test["items"].as_array().unwrap().len(), 4);

        let push_key = PushKey::from_bytes(
            URL_SAFE_NO_PAD
                .decode(VALID_KEY_B64)
                .unwrap()
                .try_into()
                .unwrap(),
        );
        let ua_priv: [u8; 32] = URL_SAFE_NO_PAD
            .decode(TEST_UA_PRIV_B64)
            .unwrap()
            .try_into()
            .unwrap();
        let ua_auth: [u8; 16] = URL_SAFE_NO_PAD
            .decode(TEST_AUTH_B64)
            .unwrap()
            .try_into()
            .unwrap();

        // Check iOS calls
        {
            let calls = transport.calls.lock().unwrap();
            let dispatch_call = calls
                .iter()
                .find(|(url, _, _)| url.ends_with("/push/dispatch"))
                .expect("iOS dispatch call");
            let dispatch_body: Value = serde_json::from_slice(&dispatch_call.1).unwrap();
            let ios_devs = dispatch_body["devices"].as_array().unwrap();
            assert_eq!(ios_devs.len(), 2);

            let dev_opted_ios = ios_devs
                .iter()
                .find(|d| d["token"] == TOKEN_A1)
                .expect("opted ios");
            let dev_hdr_ios = ios_devs
                .iter()
                .find(|d| d["token"] == TOKEN_A2)
                .expect("headerless ios");

            let env_opted_ios_bytes = URL_SAFE_NO_PAD
                .decode(dev_opted_ios["envelope"].as_str().unwrap())
                .unwrap();
            let opened_opted_ios = crate::envelope::open_push(&push_key, &env_opted_ios_bytes)
                .expect("open opted ios");
            let pres_ios = opened_opted_ios.presentation.expect("pres on opted ios");
            assert_eq!(pres_ios.title.code, "push.test.title");
            assert_eq!(pres_ios.body.code, "push.test.body");
            assert!(pres_ios.title.args.is_empty());
            assert!(pres_ios.body.args.is_empty());
            assert_eq!(
                pres_ios.title.fallback_en,
                opened_opted_ios.notification.title
            );
            assert_eq!(pres_ios.title.fallback_en, "solstone");
            assert_eq!(
                pres_ios.body.fallback_en,
                opened_opted_ios.notification.body
            );
            assert_eq!(
                pres_ios.body.fallback_en,
                "test notification from your journal."
            );

            let env_hdr_ios_bytes = URL_SAFE_NO_PAD
                .decode(dev_hdr_ios["envelope"].as_str().unwrap())
                .unwrap();
            let opened_hdr_ios =
                crate::envelope::open_push(&push_key, &env_hdr_ios_bytes).expect("open hdr ios");
            assert!(opened_hdr_ios.presentation.is_none());

            // Check Android calls
            let bytes_calls = transport.bytes_calls.lock().unwrap();
            assert_eq!(bytes_calls.len(), 2);
            let call_opted_and = bytes_calls
                .iter()
                .find(|(url, _, _)| url.contains("opted_in"))
                .expect("opted android");
            let call_hdr_and = bytes_calls
                .iter()
                .find(|(url, _, _)| url.contains("headerless"))
                .expect("hdr android");

            let pt_opted_and =
                crate::web_push::decrypt_web_push_for_test(&ua_priv, &ua_auth, &call_opted_and.2)
                    .expect("decrypt opted android");
            let opened_opted_and =
                crate::envelope::open_push(&push_key, &pt_opted_and).expect("open opted android");
            let pres_and = opened_opted_and
                .presentation
                .expect("pres on opted android");
            assert_eq!(pres_and.title.code, "push.test.title");
            assert_eq!(pres_and.body.code, "push.test.body");
            assert!(pres_and.title.args.is_empty());
            assert!(pres_and.body.args.is_empty());
            assert_eq!(
                pres_and.title.fallback_en,
                opened_opted_and.notification.title
            );
            assert_eq!(pres_and.title.fallback_en, "solstone");
            assert_eq!(
                pres_and.body.fallback_en,
                opened_opted_and.notification.body
            );
            assert_eq!(
                pres_and.body.fallback_en,
                "test notification from your journal."
            );

            let pt_hdr_and =
                crate::web_push::decrypt_web_push_for_test(&ua_priv, &ua_auth, &call_hdr_and.2)
                    .expect("decrypt hdr android");
            let opened_hdr_and =
                crate::envelope::open_push(&push_key, &pt_hdr_and).expect("open hdr android");
            assert!(opened_hdr_and.presentation.is_none());
        }

        // Headerless re-register of the opted-in devices
        call(
            &app,
            "POST",
            "/api/push/register",
            valid_register_body(TOKEN_A1, "org.example", VALID_KEY_B64),
            Some(basis(CID_A)),
        )
        .await;

        call(
            &app,
            "POST",
            "/api/push/register",
            valid_android_register_body(
                "https://push.example.com/sub/opted_in",
                TEST_UA_PUB_B64,
                TEST_AUTH_B64,
                VALID_KEY_B64,
            ),
            Some(basis(CID_A)),
        )
        .await;

        transport.calls.lock().unwrap().clear();
        transport.bytes_calls.lock().unwrap().clear();

        // Second POST /api/push/test: recipients now have no presentation key
        let (s_test2, _) = call(&app, "POST", "/api/push/test", Body::empty(), None).await;
        assert_eq!(s_test2, StatusCode::OK);

        let calls2 = transport.calls.lock().unwrap();
        let dispatch_call2 = calls2
            .iter()
            .find(|(url, _, _)| url.ends_with("/push/dispatch"))
            .expect("iOS dispatch 2");
        let dispatch_body2: Value = serde_json::from_slice(&dispatch_call2.1).unwrap();
        for dev in dispatch_body2["devices"].as_array().unwrap() {
            let env_bytes = URL_SAFE_NO_PAD
                .decode(dev["envelope"].as_str().unwrap())
                .unwrap();
            let opened = crate::envelope::open_push(&push_key, &env_bytes).unwrap();
            assert!(opened.presentation.is_none());
        }

        let bytes_calls2 = transport.bytes_calls.lock().unwrap();
        assert_eq!(bytes_calls2.len(), 2);
        for (_, _, body) in bytes_calls2.iter() {
            let pt = crate::web_push::decrypt_web_push_for_test(&ua_priv, &ua_auth, body).unwrap();
            let opened = crate::envelope::open_push(&push_key, &pt).unwrap();
            assert!(opened.presentation.is_none());
        }

        crate::capability::clear_test_capability_hooks();
    }

    #[tokio::test]
    async fn weekly_delivery_to_opted_in_device_has_no_presentation() {
        let root = root();
        setup_authorized_client(root.path(), CID_A);
        let transport = Arc::new(MockTransport::default());
        let app = api_router_with_transport(root.path(), PORTAL_URL, transport.clone());
        set_test_clock(None);

        call(&app, "GET", "/api/push/vapid-key", Body::empty(), None).await;

        // Register iOS with header 1
        call_with_headers(
            &app,
            "POST",
            "/api/push/register",
            valid_register_body(TOKEN_A1, "org.example", VALID_KEY_B64),
            Some(basis(CID_A)),
            &[("x-solstone-push-presentation", "1")],
        )
        .await;

        // Register Android with header 1
        call_with_headers(
            &app,
            "POST",
            "/api/push/register",
            valid_android_register_body(
                "https://push.example.com/sub/1",
                TEST_UA_PUB_B64,
                TEST_AUTH_B64,
                VALID_KEY_B64,
            ),
            Some(basis(CID_A)),
            &[("x-solstone-push-presentation", "1")],
        )
        .await;

        let now = OffsetDateTime::from_unix_timestamp(1_790_208_000).unwrap();
        let weekly_notif = Notification {
            at: now,
            kind: "weekly".to_owned(),
            title: "your week is ready".to_owned(),
            body: "".to_owned(),
            open: Some("/app/home/week/2026-09-24".to_owned()),
        };

        let outcome = deliver_notification(
            root.path(),
            PORTAL_URL,
            now,
            &weekly_notif,
            &*transport,
            None,
        );
        let batch_res = match outcome {
            DeliveryOutcome::Delivered(r) => r,
            other => panic!("expected Delivered, got {other:?}"),
        };
        assert_eq!(batch_res.len(), 2);
        assert_eq!(batch_res[0].item.outcome, "sent");
        assert_eq!(batch_res[1].item.outcome, "sent");

        let push_key = PushKey::from_bytes(
            URL_SAFE_NO_PAD
                .decode(VALID_KEY_B64)
                .unwrap()
                .try_into()
                .unwrap(),
        );
        let ua_priv: [u8; 32] = URL_SAFE_NO_PAD
            .decode(TEST_UA_PRIV_B64)
            .unwrap()
            .try_into()
            .unwrap();
        let ua_auth: [u8; 16] = URL_SAFE_NO_PAD
            .decode(TEST_AUTH_B64)
            .unwrap()
            .try_into()
            .unwrap();

        // iOS check
        let calls = transport.calls.lock().unwrap();
        let dispatch_call = calls
            .iter()
            .find(|(url, _, _)| url.ends_with("/push/dispatch"))
            .expect("dispatch");
        let dispatch_body: Value = serde_json::from_slice(&dispatch_call.1).unwrap();
        let dev = &dispatch_body["devices"][0];
        let env_bytes = URL_SAFE_NO_PAD
            .decode(dev["envelope"].as_str().unwrap())
            .unwrap();
        let opened_ios = crate::envelope::open_push(&push_key, &env_bytes).expect("open ios");
        assert_eq!(opened_ios.notification.kind, "weekly");
        assert_eq!(opened_ios.notification.title, "your week is ready");
        assert!(opened_ios.presentation.is_none());

        // Android check
        let bytes_calls = transport.bytes_calls.lock().unwrap();
        let pt = crate::web_push::decrypt_web_push_for_test(&ua_priv, &ua_auth, &bytes_calls[0].2)
            .expect("decrypt android");
        let opened_and = crate::envelope::open_push(&push_key, &pt).expect("open android");
        assert_eq!(opened_and.notification.kind, "weekly");
        assert_eq!(opened_and.notification.title, "your week is ready");
        assert!(opened_and.presentation.is_none());

        // Assert no sealed plaintext contains push.proof.
        assert!(!String::from_utf8_lossy(&pt).contains("push.proof."));

        crate::capability::clear_test_capability_hooks();
    }

    #[tokio::test]
    async fn capability_faults_still_deliver_english() {
        let _capture = test_log::process_capture().await;
        let root = root();
        setup_authorized_client(root.path(), CID_A);
        let transport = Arc::new(MockTransport::default());
        let app = api_router_with_transport(root.path(), PORTAL_URL, transport.clone());
        set_test_clock(None);

        let cap_path = root.path().join("config/push-capabilities.json");
        let push_key = PushKey::from_bytes(
            URL_SAFE_NO_PAD
                .decode(VALID_KEY_B64)
                .unwrap()
                .try_into()
                .unwrap(),
        );

        let assert_no_secrets = |logs: &[(log::Level, String, String)]| {
            for (lvl, _, msg) in logs {
                if *lvl == log::Level::Warn {
                    assert!(!msg.contains("solstone"), "secret in log: {msg}");
                    assert!(!msg.contains("test notification"), "secret in log: {msg}");
                    assert!(!msg.contains(VALID_KEY_B64), "secret in log: {msg}");
                    assert!(!msg.contains(TOKEN_A1), "secret in log: {msg}");
                    assert!(
                        !msg.contains("https://push.example.com"),
                        "secret in log: {msg}"
                    );
                }
            }
        };

        // 1. Missing file, headerless register, test delivery: legacy plaintext
        call(
            &app,
            "POST",
            "/api/push/register",
            valid_register_body(TOKEN_A1, "org.example", VALID_KEY_B64),
            Some(basis(CID_A)),
        )
        .await;
        assert!(!cap_path.exists());

        call(&app, "POST", "/api/push/test", Body::empty(), None).await;
        {
            let calls = transport.calls.lock().unwrap();
            let dispatch = calls
                .iter()
                .find(|(u, _, _)| u.ends_with("/push/dispatch"))
                .unwrap();
            let body_val: Value = serde_json::from_slice(&dispatch.1).unwrap();
            let env_str = body_val["devices"][0]["envelope"].as_str().unwrap();
            let env_bytes = URL_SAFE_NO_PAD.decode(env_str).unwrap();
            let opened = crate::envelope::open_push(&push_key, &env_bytes).unwrap();
            assert!(opened.presentation.is_none());
        }

        // 2. Plant a malformed capability file, headerless device, test delivery:
        // legacy plaintext, warn "push presentation capability malformed"
        fs::write(&cap_path, b"not JSON").unwrap();
        test_log::clear();
        transport.calls.lock().unwrap().clear();

        call(&app, "POST", "/api/push/test", Body::empty(), None).await;
        {
            let calls = transport.calls.lock().unwrap();
            let dispatch = calls
                .iter()
                .find(|(u, _, _)| u.ends_with("/push/dispatch"))
                .unwrap();
            let body_val: Value = serde_json::from_slice(&dispatch.1).unwrap();
            let env_str = body_val["devices"][0]["envelope"].as_str().unwrap();
            let env_bytes = URL_SAFE_NO_PAD.decode(env_str).unwrap();
            let opened = crate::envelope::open_push(&push_key, &env_bytes).unwrap();
            assert!(opened.presentation.is_none());
        }
        let logs = test_log::records();
        assert!(
            logs.iter().any(|(lvl, _, msg)| *lvl == Level::Warn
                && msg.contains("push presentation capability malformed")),
            "expected warn for malformed capability"
        );
        assert_no_secrets(&logs);

        // 3. Injected read fault during test delivery:
        // legacy plaintext, warn "push presentation capability unreadable"
        crate::capability::set_test_read_fault(true);
        test_log::clear();
        transport.calls.lock().unwrap().clear();

        call(&app, "POST", "/api/push/test", Body::empty(), None).await;
        {
            let calls = transport.calls.lock().unwrap();
            let dispatch = calls
                .iter()
                .find(|(u, _, _)| u.ends_with("/push/dispatch"))
                .unwrap();
            let body_val: Value = serde_json::from_slice(&dispatch.1).unwrap();
            let env_str = body_val["devices"][0]["envelope"].as_str().unwrap();
            let env_bytes = URL_SAFE_NO_PAD.decode(env_str).unwrap();
            let opened = crate::envelope::open_push(&push_key, &env_bytes).unwrap();
            assert!(opened.presentation.is_none());
        }
        let logs_rf = test_log::records();
        assert!(
            logs_rf.iter().any(|(lvl, _, msg)| *lvl == Level::Warn
                && msg.contains("push presentation capability unreadable")),
            "expected warn for unreadable capability"
        );
        assert_no_secrets(&logs_rf);
        crate::capability::clear_test_capability_hooks();

        // 4. Injected write hook that always errors, first opt-in register:
        // HTTP 201, body still existing item, warn "push presentation capability write failed",
        // no matching grant, following test delivery has no presentation
        crate::capability::set_test_write_hook(Some(Box::new(|_| {
            Err(io::Error::other("write error"))
        })));
        test_log::clear();

        let (s_opt, b_opt) = call_with_headers(
            &app,
            "POST",
            "/api/push/register",
            valid_register_body(TOKEN_A2, "org.example", VALID_KEY_B64),
            Some(basis(CID_A)),
            &[("x-solstone-push-presentation", "1")],
        )
        .await;
        assert_eq!(s_opt, StatusCode::CREATED);
        assert_eq!(b_opt["platform"], "ios");
        assert_eq!(b_opt["target"], "...3210");

        let logs_wf = test_log::records();
        assert!(
            logs_wf.iter().any(|(lvl, _, msg)| *lvl == Level::Warn
                && msg.contains("push presentation capability write failed")),
            "expected warn for capability write failure"
        );
        assert_no_secrets(&logs_wf);
        crate::capability::clear_test_capability_hooks();

        transport.calls.lock().unwrap().clear();
        call(&app, "POST", "/api/push/test", Body::empty(), None).await;
        {
            let calls = transport.calls.lock().unwrap();
            let dispatch = calls
                .iter()
                .find(|(u, _, _)| u.ends_with("/push/dispatch"))
                .unwrap();
            let body_val: Value = serde_json::from_slice(&dispatch.1).unwrap();
            let dev_a2 = body_val["devices"]
                .as_array()
                .unwrap()
                .iter()
                .find(|d| d["token"] == TOKEN_A2)
                .unwrap();
            let env_bytes = URL_SAFE_NO_PAD
                .decode(dev_a2["envelope"].as_str().unwrap())
                .unwrap();
            let opened = crate::envelope::open_push(&push_key, &env_bytes).unwrap();
            assert!(opened.presentation.is_none());
        }

        // 5. Frozen TEST_CLOCK, successful opt-in, then a write hook that returns Err
        // only when the document contains a grant for that identity and Ok for a withdrawal.
        // Re-register with header 1 and the same key. Response is 200. Following test delivery has no presentation.
        let t = OffsetDateTime::from_unix_timestamp(1_758_672_000).unwrap();
        set_test_clock(Some(t));

        let (s_opt1, _) = call_with_headers(
            &app,
            "POST",
            "/api/push/register",
            valid_register_body(TOKEN_A1, "org.example", VALID_KEY_B64),
            Some(basis(CID_A)),
            &[("x-solstone-push-presentation", "1")],
        )
        .await;
        assert_eq!(s_opt1, StatusCode::OK);

        let target_ident = TOKEN_A1.to_string();
        crate::capability::set_test_write_hook(Some(Box::new(move |doc| {
            if doc.grants.iter().any(|g| g.identity == target_ident) {
                Err(io::Error::other("fault"))
            } else {
                Ok(())
            }
        })));

        let (s_re, _) = call_with_headers(
            &app,
            "POST",
            "/api/push/register",
            valid_register_body(TOKEN_A1, "org.example", VALID_KEY_B64),
            Some(basis(CID_A)),
            &[("x-solstone-push-presentation", "1")],
        )
        .await;
        assert_eq!(s_re, StatusCode::OK);

        transport.calls.lock().unwrap().clear();
        call(&app, "POST", "/api/push/test", Body::empty(), None).await;
        {
            let calls = transport.calls.lock().unwrap();
            let dispatch = calls
                .iter()
                .find(|(u, _, _)| u.ends_with("/push/dispatch"))
                .unwrap();
            let body_val: Value = serde_json::from_slice(&dispatch.1).unwrap();
            let dev_a1 = body_val["devices"]
                .as_array()
                .unwrap()
                .iter()
                .find(|d| d["token"] == TOKEN_A1)
                .unwrap();
            let env_bytes = URL_SAFE_NO_PAD
                .decode(dev_a1["envelope"].as_str().unwrap())
                .unwrap();
            let opened = crate::envelope::open_push(&push_key, &env_bytes).unwrap();
            assert!(opened.presentation.is_none());
        }

        crate::capability::clear_test_capability_hooks();
        set_test_clock(None);
    }

    #[tokio::test]
    async fn presentation_too_large_falls_back_per_recipient() {
        let root = root();
        setup_authorized_client(root.path(), CID_A);
        let transport = Arc::new(MockTransport::default());
        let app = api_router_with_transport(root.path(), PORTAL_URL, transport.clone());
        set_test_clock(None);

        // Two recipients:
        // Recipient 1: iOS TOKEN_A1 with header 1 (capable)
        call_with_headers(
            &app,
            "POST",
            "/api/push/register",
            valid_register_body(TOKEN_A1, "org.example", VALID_KEY_B64),
            Some(basis(CID_A)),
            &[("x-solstone-push-presentation", "1")],
        )
        .await;

        // Recipient 2: iOS TOKEN_A2 headerless
        call(
            &app,
            "POST",
            "/api/push/register",
            valid_register_body(TOKEN_A2, "org.example", VALID_KEY_B64),
            Some(basis(CID_A)),
        )
        .await;

        let now = OffsetDateTime::from_unix_timestamp(1_790_208_000).unwrap();

        // Batch 1: legacy JSON under 1024 bytes, presentation JSON at least 1024
        let notif_large = Notification {
            at: now,
            kind: "test".to_owned(),
            title: "solstone".to_owned(),
            body: "a".repeat(850),
            open: None,
        };

        let outcome = deliver_notification(
            root.path(),
            PORTAL_URL,
            now,
            &notif_large,
            &*transport,
            None,
        );
        let batch_res = match outcome {
            DeliveryOutcome::Delivered(r) => r,
            other => panic!("expected Delivered, got {other:?}"),
        };
        assert_eq!(batch_res.len(), 2);
        assert_eq!(batch_res[0].item.outcome, "sent");
        assert_eq!(batch_res[1].item.outcome, "sent");

        let push_key = PushKey::from_bytes(
            URL_SAFE_NO_PAD
                .decode(VALID_KEY_B64)
                .unwrap()
                .try_into()
                .unwrap(),
        );
        let calls = transport.calls.lock().unwrap();
        let dispatch = calls
            .iter()
            .find(|(u, _, _)| u.ends_with("/push/dispatch"))
            .unwrap();
        let body_val: Value = serde_json::from_slice(&dispatch.1).unwrap();
        let devs = body_val["devices"].as_array().unwrap();
        assert_eq!(devs.len(), 2);

        // Both received legacy plaintext
        for dev in devs {
            let env_bytes = URL_SAFE_NO_PAD
                .decode(dev["envelope"].as_str().unwrap())
                .unwrap();
            let opened = crate::envelope::open_push(&push_key, &env_bytes).unwrap();
            assert!(opened.presentation.is_none());
            assert_eq!(opened.notification.body.len(), 850);
        }
        drop(calls);

        // Batch 2: legacy JSON at least 1024 bytes
        let notif_too_large = Notification {
            at: now,
            kind: "test".to_owned(),
            title: "solstone".to_owned(),
            body: "a".repeat(1024),
            open: None,
        };

        let outcome2 = deliver_notification(
            root.path(),
            PORTAL_URL,
            now,
            &notif_too_large,
            &*transport,
            None,
        );
        let batch_res2 = match outcome2 {
            DeliveryOutcome::Delivered(r) => r,
            other => panic!("expected Delivered, got {other:?}"),
        };
        assert_eq!(batch_res2.len(), 2);
        assert_eq!(batch_res2[0].item.outcome, "failed");
        assert_eq!(batch_res2[1].item.outcome, "failed");

        crate::capability::clear_test_capability_hooks();
    }

    fn paired_body() -> String {
        json!({"delivery": "paired"}).to_string()
    }

    fn transport_text(transport: &MockTransport) -> String {
        let mut text = String::new();
        for (_, body, _) in transport.calls.lock().unwrap().iter() {
            text.push_str(&String::from_utf8_lossy(body));
        }
        for (url, _, body) in transport.bytes_calls.lock().unwrap().iter() {
            text.push_str(url);
            text.push_str(&String::from_utf8_lossy(body));
        }
        text
    }

    fn history_file(root: &Path) -> Value {
        serde_json::from_slice(&fs::read(root.join("health/notifications.json")).unwrap()).unwrap()
    }

    async fn register_ios(app: &axum::Router, cid: &str, token: &str, present: bool) {
        let body = valid_register_body(token, "org.example", VALID_KEY_B64);
        let (status, _) = if present {
            call_with_headers(
                app,
                "POST",
                "/api/push/register",
                body,
                Some(basis(cid)),
                &[("x-solstone-push-presentation", "1")],
            )
            .await
        } else {
            call(app, "POST", "/api/push/register", body, Some(basis(cid))).await
        };
        assert_eq!(status, StatusCode::CREATED);
    }

    async fn register_android(app: &axum::Router, cid: &str, endpoint: &str, present: bool) {
        let _ = call(app, "GET", "/api/push/vapid-key", Body::empty(), None).await;
        let body =
            valid_android_register_body(endpoint, TEST_UA_PUB_B64, TEST_AUTH_B64, VALID_KEY_B64);
        let (status, _) = if present {
            call_with_headers(
                app,
                "POST",
                "/api/push/register",
                body,
                Some(basis(cid)),
                &[("x-solstone-push-presentation", "1")],
            )
            .await
        } else {
            call(app, "POST", "/api/push/register", body, Some(basis(cid))).await
        };
        assert_eq!(status, StatusCode::CREATED);
    }

    fn push_key() -> PushKey {
        PushKey::from_bytes(
            URL_SAFE_NO_PAD
                .decode(VALID_KEY_B64)
                .unwrap()
                .try_into()
                .unwrap(),
        )
    }

    fn open_ios(transport: &MockTransport, token: &str) -> crate::envelope::OpenedPush {
        let calls = transport.calls.lock().unwrap();
        let dispatch = calls
            .iter()
            .find(|(url, _, _)| url.ends_with("/push/dispatch"))
            .expect("dispatch");
        let body: Value = serde_json::from_slice(&dispatch.1).unwrap();
        let device = body["devices"]
            .as_array()
            .unwrap()
            .iter()
            .find(|device| device["token"] == token)
            .expect("caller token");
        let bytes = URL_SAFE_NO_PAD
            .decode(device["envelope"].as_str().unwrap())
            .unwrap();
        crate::envelope::open_push(&push_key(), &bytes).unwrap()
    }

    fn open_android(transport: &MockTransport, endpoint: &str) -> crate::envelope::OpenedPush {
        let calls = transport.bytes_calls.lock().unwrap();
        let call = calls
            .iter()
            .find(|(url, _, _)| url == endpoint)
            .expect("android post");
        let ua_priv: [u8; 32] = URL_SAFE_NO_PAD
            .decode(TEST_UA_PRIV_B64)
            .unwrap()
            .try_into()
            .unwrap();
        let ua_auth: [u8; 16] = URL_SAFE_NO_PAD
            .decode(TEST_AUTH_B64)
            .unwrap()
            .try_into()
            .unwrap();
        let plain =
            crate::web_push::decrypt_web_push_for_test(&ua_priv, &ua_auth, &call.2).unwrap();
        crate::envelope::open_push(&push_key(), &plain).unwrap()
    }

    fn stale_grant(root: &Path) {
        let path = root.join("config/push-capabilities.json");
        let mut value: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        for grant in value["grants"].as_array_mut().unwrap() {
            grant["registered_at"] = json!("2000-01-01T00:00:00Z");
        }
        fs::write(&path, serde_json::to_vec(&value).unwrap()).unwrap();
    }

    async fn post_paired(app: &axum::Router, cid: &str) -> (StatusCode, Value) {
        call(
            app,
            "POST",
            "/api/notifications/test",
            paired_body(),
            Some(basis(cid)),
        )
        .await
    }

    fn share_labels(root: &Path) {
        let path = root.join("link/authorized_clients.json");
        let mut value: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        for entry in value.as_array_mut().unwrap() {
            entry["device_label"] = json!("Shared Phone");
            entry.as_object_mut().unwrap().remove("label_ordinal");
        }
        fs::write(&path, serde_json::to_vec(&value).unwrap()).unwrap();
    }

    fn labels_match(root: &Path) {
        let read = solstone_core_sol_link::ledger::read_authorized_clients(
            &root.join("link/authorized_clients.json"),
        );
        let solstone_core_sol_link::ledger::AuthorizedClientsRead::Present(entries) = read else {
            panic!("ledger");
        };
        let labels: Vec<String> = entries
            .iter()
            .map(|entry| entry.display_label().trim().to_owned())
            .collect();
        assert!(labels.len() >= 2);
        assert!(!labels[0].is_empty());
        assert!(labels.iter().all(|label| label == &labels[0]));
    }

    async fn await_changes(
        app: &axum::Router,
        root: &Path,
        cid: &str,
    ) -> tokio::task::JoinHandle<(StatusCode, Value)> {
        let (status, listed) = call(
            app,
            "GET",
            "/api/notifications",
            Body::empty(),
            Some(basis(cid)),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let generation = listed["generation"].as_str().unwrap().to_owned();
        let since = listed["revision"].as_u64().unwrap();
        let parked = crate::history::changes_parked(root);
        let app_wait = app.clone();
        let cid = cid.to_owned();
        let handle = tokio::spawn(async move {
            call(
                &app_wait,
                "GET",
                &format!(
                    "/api/notifications/changes?generation={generation}&since={since}&wait=25"
                ),
                Body::empty(),
                Some(basis(&cid)),
            )
            .await
        });
        let started = std::time::Instant::now();
        while crate::history::changes_parked(root) == parked {
            assert!(
                started.elapsed() < Duration::from_secs(5),
                "changes wait parked"
            );
            tokio::task::yield_now().await;
        }
        handle
    }

    #[tokio::test]
    async fn paired_notification_plain_seal_reaches_only_the_caller() {
        let root = fresh_root();
        setup_authorized_client(root.path(), CID_A);
        setup_authorized_client(root.path(), CID_B);
        share_labels(root.path());
        labels_match(root.path());
        let transport = Arc::new(MockTransport::default());
        let app = api_router_with_transport(root.path(), PORTAL_URL, transport.clone());
        set_test_clock(None);
        register_ios(&app, CID_A, TOKEN_A1, false).await;
        register_ios(&app, CID_B, TOKEN_A2, false).await;
        let waiting = await_changes(&app, root.path(), CID_A).await;

        let (status, body) = post_paired(&app, CID_A).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["v"], 1);
        assert_eq!(body["requested"], true);
        let id = body["id"].as_str().unwrap();
        assert_eq!(id.len(), 32);

        let opened = open_ios(&transport, TOKEN_A1);
        assert!(opened.presentation.is_none());
        assert_eq!(opened.notification.title, TEST_ALERT_TITLE);
        assert_eq!(opened.notification.body, TEST_ALERT_BODY);
        let expected_open = if cfg!(feature = "sealed-notice-links") {
            Some(format!("/app/notifications/{id}"))
        } else {
            None
        };
        assert_eq!(opened.notification.open, expected_open);
        let seen = transport_text(&transport);
        assert!(seen.contains(TOKEN_A1));
        assert!(!seen.contains(TOKEN_A2));
        assert!(transport.bytes_calls.lock().unwrap().is_empty());

        let stored = history_file(root.path());
        let item = stored["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|item| item["id"] == id)
            .unwrap();
        assert_eq!(item["kind"], "test");
        assert_eq!(item["state"], "event");
        assert_eq!(item["read"], false);
        assert!(item["viewed_at"].is_null());
        assert!(item["target"].is_null());
        assert!(
            stored["pending"]
                .as_array()
                .map(|rows| rows.is_empty())
                .unwrap_or(true)
        );
        let change = stored["changes"]
            .as_array()
            .unwrap()
            .iter()
            .find(|change| change["id"] == id)
            .unwrap();
        assert_eq!(change["op"], "upsert");
        assert_eq!(change["alert"], false);

        let (change_status, changes) = waiting.await.unwrap();
        assert_eq!(change_status, StatusCode::OK);
        if cfg!(feature = "sealed-notice-links") {
            assert_eq!(changes["sealed_notice_links"].as_bool(), Some(true));
        } else {
            assert!(changes.get("sealed_notice_links").is_none());
        }
        let live = changes["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|change| change["id"] == id)
            .unwrap();
        assert_eq!(live["op"], "upsert");
        assert_eq!(live["alert"], false);

        let (_, unread) = call(
            &app,
            "GET",
            "/api/notifications?unread=1",
            Body::empty(),
            Some(basis(CID_A)),
        )
        .await;
        assert_eq!(unread["unread_total"], 0);
        assert!(
            unread["items"]
                .as_array()
                .unwrap()
                .iter()
                .all(|item| item["id"] != id)
        );

        let calls_before = transport.calls.lock().unwrap().len();
        let later = OffsetDateTime::now_utc()
            .checked_add(time::Duration::days(1))
            .unwrap();
        crate::delivery::dispatch_due_owners(
            root.path(),
            PORTAL_URL,
            later,
            transport.as_ref(),
            &|_| {
                Some(Notification {
                    at: later,
                    kind: "test".to_owned(),
                    title: TEST_ALERT_TITLE.to_owned(),
                    body: TEST_ALERT_BODY.to_owned(),
                    open: None,
                })
            },
        );
        assert_eq!(transport.calls.lock().unwrap().len(), calls_before);

        let (deleted, _) = call(
            &app,
            "DELETE",
            &format!("/api/notifications/{id}"),
            json!({
                "protocol_version": 1,
                "generation": stored["generation"],
                "operation_id": "c".repeat(32),
                "revision": item["revision"],
                "attention_revision": item["attention_revision"]
            })
            .to_string(),
            Some(basis(CID_A)),
        )
        .await;
        assert_eq!(deleted, StatusCode::OK);
        let after = history_file(root.path());
        assert!(
            after["items"]
                .as_array()
                .unwrap()
                .iter()
                .all(|item| item["id"] != id)
        );
    }

    #[tokio::test]
    async fn paired_notification_drops_locks_before_the_first_post() {
        for android in [false, true] {
            let root = fresh_root();
            setup_authorized_client(root.path(), CID_A);
            setup_authorized_client(root.path(), CID_B);
            let transport = Arc::new(MockTransport::default());
            let app = api_router_with_transport(root.path(), PORTAL_URL, transport.clone());
            set_test_clock(None);
            if android {
                register_android(&app, CID_A, "https://push.example.com/sub/caller", false).await;
                register_ios(&app, CID_B, TOKEN_A2, false).await;
            } else {
                register_ios(&app, CID_A, TOKEN_A1, false).await;
                register_ios(&app, CID_B, TOKEN_A2, false).await;
            }
            let (entered_sender, entered) = std::sync::mpsc::channel();
            let (release, release_receiver) = std::sync::mpsc::channel();
            *transport.gate.lock().unwrap() = Some((entered_sender, release_receiver));
            let app_post = app.clone();
            let handle = tokio::spawn(async move { post_paired(&app_post, CID_A).await });
            tokio::task::spawn_blocking(move || entered.recv_timeout(Duration::from_secs(5)))
                .await
                .unwrap()
                .expect("entered");
            assert!(
                !solstone_core_journal_io::lock_is_held(crate::history::notifications_lock_path(
                    root.path()
                ))
                .unwrap()
            );
            assert!(
                !solstone_core_journal_io::lock_is_held(
                    root.path().join("config/push-registry.json")
                )
                .unwrap()
            );
            let stored = history_file(root.path());
            assert!(
                stored["items"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|item| item["kind"] == "test")
            );
            release.send(()).unwrap();
            let (status, _) = handle.await.unwrap();
            assert_eq!(status, StatusCode::OK);
            let seen = transport_text(&transport);
            assert!(!seen.contains(TOKEN_A2));
            if android {
                assert_eq!(transport.bytes_calls.lock().unwrap().len(), 1);
                assert_eq!(
                    transport.bytes_calls.lock().unwrap()[0].0,
                    "https://push.example.com/sub/caller"
                );
            } else {
                let body: Value = serde_json::from_slice(
                    &transport
                        .calls
                        .lock()
                        .unwrap()
                        .iter()
                        .find(|(url, _, _)| url.ends_with("/push/dispatch"))
                        .unwrap()
                        .1,
                )
                .unwrap();
                let devices = body["devices"].as_array().unwrap();
                assert_eq!(devices.len(), 1);
                assert_eq!(devices[0]["token"], TOKEN_A1);
            }
        }
    }

    #[tokio::test]
    async fn paired_notification_grant_selects_presentation_on_ios_and_android() {
        let root = fresh_root();
        setup_authorized_client(root.path(), CID_A);
        setup_authorized_client(root.path(), CID_B);
        let transport = Arc::new(MockTransport::default());
        let app = api_router_with_transport(root.path(), PORTAL_URL, transport.clone());
        set_test_clock(None);
        register_ios(&app, CID_A, TOKEN_A1, true).await;
        register_ios(&app, CID_B, TOKEN_A2, false).await;
        let (status, ios_body) = post_paired(&app, CID_A).await;
        assert_eq!(status, StatusCode::OK);
        let ios_id = ios_body["id"].as_str().unwrap();
        let opened = open_ios(&transport, TOKEN_A1);
        assert!(opened.presentation.is_some());
        assert_eq!(
            opened.notification.open,
            if cfg!(feature = "sealed-notice-links") {
                Some(format!("/app/notifications/{ios_id}"))
            } else {
                None
            }
        );
        assert!(!transport_text(&transport).contains(TOKEN_A2));

        let root = fresh_root();
        setup_authorized_client(root.path(), CID_A);
        setup_authorized_client(root.path(), CID_B);
        let transport = Arc::new(MockTransport::default());
        let app = api_router_with_transport(root.path(), PORTAL_URL, transport.clone());
        register_android(&app, CID_A, "https://push.example.com/sub/caller", true).await;
        register_ios(&app, CID_B, TOKEN_A2, false).await;
        let (status, android_body) = post_paired(&app, CID_A).await;
        assert_eq!(status, StatusCode::OK);
        let android_id = android_body["id"].as_str().unwrap();
        let opened = open_android(&transport, "https://push.example.com/sub/caller");
        assert!(opened.presentation.is_some());
        assert_eq!(
            opened.notification.open,
            if cfg!(feature = "sealed-notice-links") {
                Some(format!("/app/notifications/{android_id}"))
            } else {
                None
            }
        );
        assert!(!transport_text(&transport).contains(TOKEN_A2));
    }

    #[tokio::test]
    async fn paired_notification_stale_grant_stays_plain() {
        for android in [false, true] {
            let root = fresh_root();
            setup_authorized_client(root.path(), CID_A);
            let transport = Arc::new(MockTransport::default());
            let app = api_router_with_transport(root.path(), PORTAL_URL, transport.clone());
            set_test_clock(None);
            if android {
                register_android(&app, CID_A, "https://push.example.com/sub/caller", true).await;
            } else {
                register_ios(&app, CID_A, TOKEN_A1, true).await;
            }
            stale_grant(root.path());
            let (status, _) = post_paired(&app, CID_A).await;
            assert_eq!(status, StatusCode::OK);
            let opened = if android {
                open_android(&transport, "https://push.example.com/sub/caller")
            } else {
                open_ios(&transport, TOKEN_A1)
            };
            assert!(opened.presentation.is_none());
        }
    }

    #[tokio::test]
    async fn paired_notification_refuses_without_one_registration() {
        let cases = async {
            let root = fresh_root();
            setup_authorized_client(root.path(), CID_A);
            let transport = Arc::new(MockTransport::default());
            let app = api_router_with_transport(root.path(), PORTAL_URL, transport.clone());
            let (status, body) = post_paired(&app, CID_A).await;
            assert_eq!(status, StatusCode::CONFLICT);
            assert_eq!(body["reason_code"], "conflict");
            assert!(!body.as_object().unwrap().contains_key("requested"));
            assert!(!root.path().join("health/notifications.json").exists());
            assert!(transport.calls.lock().unwrap().is_empty());

            let root = fresh_root();
            setup_authorized_client(root.path(), CID_A);
            let transport = Arc::new(MockTransport::default());
            let app = api_router_with_transport(root.path(), PORTAL_URL, transport.clone());
            register_ios(&app, CID_A, TOKEN_A1, true).await;
            register_ios(&app, CID_A, TOKEN_A2, false).await;
            transport.calls.lock().unwrap().clear();
            let (status, _) = post_paired(&app, CID_A).await;
            assert_eq!(status, StatusCode::CONFLICT);
            assert!(!root.path().join("health/notifications.json").exists());
            let seen = transport_text(&transport);
            assert!(!seen.contains(TOKEN_A1));
            assert!(!seen.contains(TOKEN_A2));

            let root = fresh_root();
            setup_authorized_client(root.path(), CID_A);
            let transport = Arc::new(MockTransport::default());
            let app = api_router_with_transport(root.path(), PORTAL_URL, transport.clone());
            register_ios(&app, CID_A, TOKEN_A1, true).await;
            register_android(&app, CID_A, "https://push.example.com/sub/caller", false).await;
            transport.calls.lock().unwrap().clear();
            transport.bytes_calls.lock().unwrap().clear();
            let (status, _) = post_paired(&app, CID_A).await;
            assert_eq!(status, StatusCode::CONFLICT);
            assert!(!root.path().join("health/notifications.json").exists());
            assert!(!transport_text(&transport).contains(TOKEN_A1));
            assert!(transport.bytes_calls.lock().unwrap().is_empty());

            let root = fresh_root();
            setup_authorized_client(root.path(), CID_A);
            setup_authorized_client(root.path(), CID_B);
            let transport = Arc::new(MockTransport::default());
            let app = api_router_with_transport(root.path(), PORTAL_URL, transport.clone());
            register_ios(&app, CID_A, TOKEN_A1, false).await;
            register_ios(&app, CID_B, TOKEN_A2, false).await;
            fs::write(
                root.path().join("config/push-alert-pause.json"),
                json!({"version":1,"entries":[{
                    "fingerprint": CID_A,
                    "handle": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
                    "paused": true
                }]})
                .to_string(),
            )
            .unwrap();
            transport.calls.lock().unwrap().clear();
            let (status, _) = post_paired(&app, CID_A).await;
            assert_eq!(status, StatusCode::CONFLICT);
            assert!(!root.path().join("health/notifications.json").exists());
            assert!(!transport_text(&transport).contains(TOKEN_A1));
            assert!(!transport_text(&transport).contains(TOKEN_A2));

            let root = fresh_root();
            setup_authorized_client(root.path(), CID_A);
            let transport = Arc::new(MockTransport::default());
            let app = api_router_with_transport(root.path(), PORTAL_URL, transport.clone());
            register_ios(&app, CID_A, TOKEN_A1, false).await;
            fs::create_dir(root.path().join("config/push-alert-pause.json")).unwrap();
            transport.calls.lock().unwrap().clear();
            let (status, _) = post_paired(&app, CID_A).await;
            assert_eq!(status, StatusCode::CONFLICT);
            assert!(!root.path().join("health/notifications.json").exists());
            assert!(!transport_text(&transport).contains(TOKEN_A1));

            let root = fresh_root();
            setup_authorized_client(root.path(), CID_A);
            setup_authorized_client(root.path(), CID_B);
            let transport = Arc::new(MockTransport::default());
            let app = api_router_with_transport(root.path(), PORTAL_URL, transport.clone());
            register_ios(&app, CID_A, TOKEN_A1, false).await;
            register_ios(&app, CID_B, TOKEN_A2, false).await;
            solstone_core_sol_link::ledger::AuthorizationLedger::new(root.path())
                .remove(CID_A)
                .unwrap();
            transport.calls.lock().unwrap().clear();
            let (status, body) = post_paired(&app, CID_A).await;
            assert_eq!(status, StatusCode::CONFLICT);
            assert_eq!(body["reason_code"], "conflict");
            assert!(!root.path().join("health/notifications.json").exists());
            assert!(!transport_text(&transport).contains(TOKEN_A1));
            assert!(!transport_text(&transport).contains(TOKEN_A2));
        };
        cases.await;
    }

    #[tokio::test]
    async fn paired_notification_keeps_a_row_when_the_send_fails() {
        for (label, response) in [
            (
                "revoked",
                Ok(RelayReply {
                    status: 200,
                    body: serde_json::to_vec(&json!({
                        "results": [{"token": TOKEN_A1, "outcome": "revoked"}]
                    }))
                    .unwrap(),
                }),
            ),
            (
                "failed",
                Ok(RelayReply {
                    status: 200,
                    body: serde_json::to_vec(&json!({
                        "results": [{"token": TOKEN_A1, "outcome": "failed", "reason": "no"}]
                    }))
                    .unwrap(),
                }),
            ),
            ("relay_timeout", Err(RelayFault::Timeout)),
        ] {
            let root = fresh_root();
            setup_authorized_client(root.path(), CID_A);
            let transport = Arc::new(MockTransport::default());
            let app = api_router_with_transport(root.path(), PORTAL_URL, transport.clone());
            set_test_clock(None);
            register_ios(&app, CID_A, TOKEN_A1, false).await;
            *transport.dispatch_response.lock().unwrap() = Some(response);
            let waiting = if label == "failed" {
                Some(await_changes(&app, root.path(), CID_A).await)
            } else {
                None
            };
            transport.calls.lock().unwrap().clear();
            let (status, body) = post_paired(&app, CID_A).await;
            assert_eq!(status, StatusCode::CONFLICT, "{label}");
            assert!(!body.as_object().unwrap().contains_key("requested"));
            let stored = history_file(root.path());
            let item = &stored["items"][0];
            assert_eq!(item["kind"], "test");
            assert_eq!(item["read"], false);
            assert!(item["viewed_at"].is_null());
            assert!(
                stored["pending"]
                    .as_array()
                    .map(|rows| rows.is_empty())
                    .unwrap_or(true)
            );
            let change = &stored["changes"][0];
            assert_eq!(change["op"], "upsert");
            assert_eq!(change["alert"], false);
            if let Some(waiting) = waiting {
                let (change_status, changes) = waiting.await.unwrap();
                assert_eq!(change_status, StatusCode::OK);
                assert_eq!(changes["items"][0]["alert"], false);
                assert_eq!(changes["items"][0]["op"], "upsert");
            }
            let calls_before = transport.calls.lock().unwrap().len();
            let later = OffsetDateTime::now_utc()
                .checked_add(time::Duration::days(1))
                .unwrap();
            crate::delivery::dispatch_due_owners(
                root.path(),
                PORTAL_URL,
                later,
                transport.as_ref(),
                &|_| {
                    Some(Notification {
                        at: later,
                        kind: "test".to_owned(),
                        title: TEST_ALERT_TITLE.to_owned(),
                        body: TEST_ALERT_BODY.to_owned(),
                        open: None,
                    })
                },
            );
            assert_eq!(transport.calls.lock().unwrap().len(), calls_before);
        }
    }

    #[tokio::test]
    async fn paired_notification_store_failures_send_nothing() {
        let root = fresh_root();
        setup_authorized_client(root.path(), CID_A);
        let app = api_router(root.path(), PORTAL_URL);
        register_ios(&app, CID_A, TOKEN_A1, false).await;
        fs::remove_file(root.path().join("config/push-registry.json")).unwrap();
        fs::create_dir(root.path().join("config/push-registry.json")).unwrap();
        let transport = Arc::new(MockTransport::default());
        let app = api_router_with_transport(root.path(), PORTAL_URL, transport.clone());
        let (status, body) = post_paired(&app, CID_A).await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(body["reason_code"], "notifications_unavailable");
        assert!(!root.path().join("health/notifications.json").exists());
        assert!(transport.calls.lock().unwrap().is_empty());

        for setup in [
            |path: &Path| {
                fs::remove_file(path.join("link/authorized_clients.json")).unwrap();
                fs::create_dir(path.join("link/authorized_clients.json")).unwrap();
            },
            |path: &Path| {
                fs::write(path.join("link/authorized_clients.json"), b"{}").unwrap();
            },
            |path: &Path| {
                let ledger = path.join("link/authorized_clients.json");
                let mut value: Value = serde_json::from_slice(&fs::read(&ledger).unwrap()).unwrap();
                let first = value.as_array().unwrap()[0].clone();
                value.as_array_mut().unwrap().push(first);
                fs::write(&ledger, serde_json::to_vec(&value).unwrap()).unwrap();
            },
        ] {
            let root = fresh_root();
            setup_authorized_client(root.path(), CID_A);
            let app = api_router(root.path(), PORTAL_URL);
            register_ios(&app, CID_A, TOKEN_A1, false).await;
            setup(root.path());
            let transport = Arc::new(MockTransport::default());
            let app = api_router_with_transport(root.path(), PORTAL_URL, transport.clone());
            let before = fs::read(root.path().join("health/notifications.json")).ok();
            let (status, body) = post_paired(&app, CID_A).await;
            assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
            assert_eq!(body["reason_code"], "notifications_unavailable");
            assert_eq!(
                fs::read(root.path().join("health/notifications.json")).ok(),
                before
            );
            assert!(transport.calls.lock().unwrap().is_empty());
        }

        let root = fresh_root();
        setup_authorized_client(root.path(), CID_A);
        let transport = Arc::new(MockTransport::default());
        let app = api_router_with_transport(root.path(), PORTAL_URL, transport.clone());
        register_ios(&app, CID_A, TOKEN_A1, false).await;
        fs::create_dir_all(root.path().join("health")).unwrap();
        fs::write(root.path().join("health/notifications.json"), b"{").unwrap();
        transport.calls.lock().unwrap().clear();
        let (status, body) = post_paired(&app, CID_A).await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(body["reason_code"], "notifications_unavailable");
        assert_eq!(
            fs::read(root.path().join("health/notifications.json")).unwrap(),
            b"{"
        );
        assert!(transport.calls.lock().unwrap().is_empty());
    }
}

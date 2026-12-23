// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! HTTP handlers, query/body validation, and device/test notification routes.

use std::path::Path;
use std::time::Duration;

use axum::Json;
use axum::body::to_bytes;
use axum::extract::rejection::QueryRejection;
use axum::extract::{Extension, Path as AxumPath, Query, Request, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde::{Deserialize, Deserializer};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use solstone_core_convey_http::envelope::error_envelope;
use solstone_core_convey_http::gate::require_access;
use solstone_core_convey_http::identity::AccessBasis;
use solstone_core_convey_http::window_catalog::{ENGLISH, strings, text};
use solstone_core_sol_link::ledger::{AuthorizedClientsRead, ClientEntry, read_authorized_clients};
use solstone_core_sol_link::read_descriptions;
use time::OffsetDateTime;

use crate::envelope::{format_notification_at, parse_notification_at};
use crate::router::{PreparedPairedTest, PushState};

use super::slot::{notifications_changed_after, slot_stamp};
use super::{
    DEVICE_EPISODE_PREFIX, DEVICE_FUTURE_MAX_SECS, FUTURE_SKEW_SECS, Item, LIVE_ALERT_WINDOW_SECS,
    PROTOCOL_VERSION, Store, drop_pending, expired, is_retired, lock_history, note, public_item,
    push_item, random_hex, read_history, remember_operation, retain, retire_episode,
    retire_episodes_for_item, save, unread, unread_total_at, valid_hex_id,
};

const BODY_LIMIT: usize = 64 * 1024;
const DEVICE_BODY_LIMIT: usize = 4096;
const PAGE_DEFAULT: usize = 25;
const PAGE_MAX: usize = 50;
const WAIT_MAX: u64 = 25;

pub(super) enum WriteOp {
    View,
    Read { read: bool },
    Delete,
}

pub(super) struct WriteRequest {
    pub(super) id: String,
    pub(super) operation_id: String,
    pub(super) revision: u64,
    pub(super) attention_revision: u64,
    pub(super) op: WriteOp,
}

pub(super) enum WriteResult {
    Current,
    Missing,
    Conflict,
}

pub(super) fn apply_write(
    store: &mut Store,
    write: &WriteRequest,
    now: OffsetDateTime,
) -> WriteResult {
    if !valid_hex_id(&write.operation_id) {
        return WriteResult::Conflict;
    }
    if store
        .operations
        .iter()
        .any(|seen| seen == &write.operation_id)
    {
        return WriteResult::Current;
    }
    let Some(index) = store.items.iter().position(|item| item.id == write.id) else {
        return WriteResult::Missing;
    };
    if store.items[index].revision != write.revision {
        return WriteResult::Conflict;
    }
    let stored_attention = store.items[index].attention_revision;
    match write.op {
        WriteOp::View => {
            if write.attention_revision == stored_attention {
                let item = &mut store.items[index];
                let mut changed = false;
                let became_read = !item.read;
                if item.viewed_at.is_none() {
                    item.viewed_at = Some(format_notification_at(now));
                    changed = true;
                }
                if !item.read {
                    item.read = true;
                    changed = true;
                }
                if changed {
                    item.attention_revision = item.attention_revision.saturating_add(1);
                    let id = item.id.clone();
                    // Becoming read withdraws presentation. A later view of an
                    // already-read row only records the first view time.
                    let op = if became_read { "cancel" } else { "upsert" };
                    note(store, &id, op, false, now);
                    if became_read {
                        drop_pending(store, &id);
                    }
                }
            } else if write.attention_revision < stored_attention {
                let item = &mut store.items[index];
                if item.viewed_at.is_none() {
                    item.viewed_at = Some(format_notification_at(now));
                    item.attention_revision = item.attention_revision.saturating_add(1);
                    let id = item.id.clone();
                    note(store, &id, "upsert", false, now);
                }
            } else {
                return WriteResult::Conflict;
            }
        }
        WriteOp::Read { read } => {
            if write.attention_revision != stored_attention {
                return WriteResult::Conflict;
            }
            let item = &mut store.items[index];
            if item.read != read {
                let became_read = read;
                item.read = read;
                item.attention_revision = item.attention_revision.saturating_add(1);
                let id = item.id.clone();
                let op = if became_read { "cancel" } else { "upsert" };
                note(store, &id, op, false, now);
                if became_read {
                    drop_pending(store, &id);
                }
            }
        }
        WriteOp::Delete => {
            if write.attention_revision != stored_attention {
                return WriteResult::Conflict;
            }
            let id = store.items[index].id.clone();
            store.items.remove(index);
            retire_episodes_for_item(store, &id);
            note(store, &id, "cancel", false, now);
            drop_pending(store, &id);
        }
    }
    remember_operation(store, &write.operation_id);
    WriteResult::Current
}

fn list_value(
    store: &Store,
    limit: usize,
    cursor: Option<(String, String)>,
    unread_only: bool,
    now: OffsetDateTime,
) -> Value {
    let mut rows: Vec<&Item> = store
        .items
        .iter()
        .filter(|item| !expired(item, now))
        .filter(|item| !unread_only || (item.kind != "test" && unread(item)))
        .collect();
    rows.sort_by(|left, right| {
        right
            .created_at
            .cmp(&left.created_at)
            .then(right.id.cmp(&left.id))
    });
    let total = rows.len();
    if let Some((created_at, id)) = &cursor {
        rows.retain(|item| (&item.created_at, &item.id) < (created_at, id));
    }
    let page: Vec<&Item> = rows.into_iter().take(limit).collect();
    let cursor_json = if page.len() == limit {
        page.last()
            .map(|item| encode_cursor(&item.created_at, &item.id))
    } else {
        None
    };
    json!({
        "protocol_version": PROTOCOL_VERSION,
        "items": page.into_iter().map(public_item).collect::<Vec<_>>(),
        "total": total,
        "cursor": cursor_json,
        "unread_total": unread_total_at(store, now),
        "generation": store.generation,
        "revision": store.revision,
    })
}

fn encode_cursor(created_at: &str, id: &str) -> String {
    URL_SAFE_NO_PAD.encode(format!("{created_at}\n{id}"))
}

fn decode_cursor(value: &str) -> Option<(String, String)> {
    let bytes = URL_SAFE_NO_PAD.decode(value).ok()?;
    let text = String::from_utf8(bytes).ok()?;
    let (created_at, id) = text.split_once('\n')?;
    if created_at.len() != 20 || !valid_hex_id(id) {
        return None;
    }
    Some((created_at.to_owned(), id.to_owned()))
}

struct ChangeView {
    reset: bool,
    items: Vec<Value>,
    generation: String,
    revision: u64,
    unread_total: u64,
}

fn within_live_window(committed_at: Option<&str>, now: OffsetDateTime) -> bool {
    let Some(committed) = committed_at.and_then(parse_notification_at) else {
        return false;
    };
    let delta = now
        .unix_timestamp()
        .saturating_sub(committed.unix_timestamp());
    (-FUTURE_SKEW_SECS..=LIVE_ALERT_WINDOW_SECS).contains(&delta)
}

#[allow(clippy::too_many_arguments)]
fn change_view(
    store: &Store,
    since: u64,
    has_since: bool,
    generation: &str,
    wait: u64,
    live_param: bool,
    live_after: Option<u64>,
    now: OffsetDateTime,
) -> ChangeView {
    // A cursor past this file is a different history, such as a restore that
    // replaced a longer log. An empty non-reset feed would look caught up.
    if generation != store.generation || since < store.changes_floor || since > store.revision {
        return ChangeView {
            reset: true,
            items: Vec::new(),
            generation: store.generation.clone(),
            revision: store.revision,
            unread_total: unread_total_at(store, now),
        };
    }
    let mut items: Vec<Value> = Vec::new();
    for change in &store.changes {
        if change.revision <= since {
            continue;
        }
        let alert = if !has_since {
            false
        } else if let Some(floor) = live_after {
            change.revision > floor && change.alert
        } else if wait > 0 || live_param {
            change.alert && within_live_window(change.committed_at.as_deref(), now)
        } else {
            false
        };
        if let Some(position) = items.iter().position(|item| item["id"] == change.id) {
            items.remove(position);
        }
        items.push(json!({
            "id": change.id,
            "revision": change.revision,
            "op": change.op,
            "alert": alert,
        }));
    }
    ChangeView {
        reset: false,
        items,
        generation: store.generation.clone(),
        revision: store.revision,
        unread_total: unread_total_at(store, now),
    }
}

fn change_body(view: &ChangeView) -> Value {
    let mut body = json!({
        "protocol_version": PROTOCOL_VERSION,
        "generation": view.generation,
        "revision": view.revision,
        "unread_total": view.unread_total,
        "reset": view.reset,
        "items": view.items,
    });
    if crate::SEALED_NOTICE_LINKS {
        body["sealed_notice_links"] = json!(true);
    }
    body
}

fn no_store(response: &mut Response) {
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
}

fn fail(reason: &str, message: &str, status: StatusCode) -> Response {
    let mut response = error_envelope(reason, message, "", status).into_response();
    no_store(&mut response);
    response
}

fn rejected(reason: &str, message: &str, status: StatusCode) -> Box<Response> {
    Box::new(fail(reason, message, status))
}

fn ok_json(value: Value) -> Response {
    let mut response = Json(value).into_response();
    no_store(&mut response);
    response
}

fn admit(basis: Option<Extension<AccessBasis>>) -> Result<(), Box<Response>> {
    match basis {
        Some(Extension(basis)) if require_access(&basis) => Ok(()),
        Some(_) => Err(rejected(
            "forbidden",
            "owner access is required",
            StatusCode::FORBIDDEN,
        )),
        None => Err(rejected(
            "forbidden",
            "access basis required",
            StatusCode::FORBIDDEN,
        )),
    }
}

fn query_param<'a>(params: &'a [(String, String)], key: &str) -> Option<&'a str> {
    params
        .iter()
        .find(|(name, _)| name == key)
        .map(|(_, value)| value.as_str())
}

fn parse_limit(params: &[(String, String)]) -> Result<usize, Box<Response>> {
    match query_param(params, "limit") {
        None => Ok(PAGE_DEFAULT),
        Some(value) => {
            let limit: usize = value.parse().map_err(|_| {
                rejected(
                    "request_invalid",
                    "limit is invalid",
                    StatusCode::BAD_REQUEST,
                )
            })?;
            if (1..=PAGE_MAX).contains(&limit) {
                Ok(limit)
            } else {
                Err(rejected(
                    "request_invalid",
                    "limit is invalid",
                    StatusCode::BAD_REQUEST,
                ))
            }
        }
    }
}

async fn read_body(request: Request) -> Result<Value, Response> {
    let bytes = to_bytes(request.into_body(), BODY_LIMIT)
        .await
        .map_err(|_| {
            fail(
                "request_invalid",
                "request body must be valid JSON",
                StatusCode::BAD_REQUEST,
            )
        })?;
    serde_json::from_slice(&bytes).map_err(|_| {
        fail(
            "request_invalid",
            "request body must be valid JSON",
            StatusCode::BAD_REQUEST,
        )
    })
}

fn require_protocol(value: &Value) -> Result<(), Box<Response>> {
    match value.get("protocol_version").and_then(Value::as_u64) {
        Some(1) => Ok(()),
        _ => Err(rejected(
            "request_invalid",
            "protocol_version is invalid",
            StatusCode::BAD_REQUEST,
        )),
    }
}

fn require_generation(value: &Value) -> Result<String, Box<Response>> {
    match value.get("generation").and_then(Value::as_str) {
        Some(generation) if !generation.is_empty() => Ok(generation.to_owned()),
        _ => Err(rejected(
            "request_invalid",
            "generation is invalid",
            StatusCode::BAD_REQUEST,
        )),
    }
}

fn parse_write(value: &Value, op: WriteOp) -> Result<WriteRequest, Box<Response>> {
    let operation_id = value
        .get("operation_id")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    if !valid_hex_id(&operation_id) {
        return Err(rejected(
            "request_invalid",
            "operation_id is invalid",
            StatusCode::BAD_REQUEST,
        ));
    }
    let revision = value
        .get("revision")
        .and_then(Value::as_u64)
        .ok_or_else(|| {
            rejected(
                "request_invalid",
                "revision is invalid",
                StatusCode::BAD_REQUEST,
            )
        })?;
    let attention_revision = value
        .get("attention_revision")
        .and_then(Value::as_u64)
        .ok_or_else(|| {
            rejected(
                "request_invalid",
                "attention_revision is invalid",
                StatusCode::BAD_REQUEST,
            )
        })?;
    Ok(WriteRequest {
        id: String::new(),
        operation_id,
        revision,
        attention_revision,
        op,
    })
}

fn detail_body(store: &Store, id: &str, now: OffsetDateTime) -> Result<Value, StatusCode> {
    let item = store
        .items
        .iter()
        .find(|item| item.id == id && !expired(item, now))
        .ok_or(StatusCode::NOT_FOUND)?;
    Ok(json!({
        "protocol_version": PROTOCOL_VERSION,
        "item": public_item(item),
        "unread_total": unread_total_at(store, now),
        "generation": store.generation,
        "revision": store.revision,
    }))
}

fn write_response_at(store: &Store, id: &str, deleted: bool, now: OffsetDateTime) -> Value {
    let item = if deleted {
        Value::Null
    } else {
        store
            .items
            .iter()
            .find(|item| item.id == id && !expired(item, now))
            .map(public_item)
            .unwrap_or(Value::Null)
    };
    json!({
        "protocol_version": PROTOCOL_VERSION,
        "item": item,
        "unread_total": unread_total_at(store, now),
        "generation": store.generation,
        "revision": store.revision,
    })
}

fn perform_one(
    journal: &Path,
    generation: &str,
    write: &WriteRequest,
    now: OffsetDateTime,
) -> Result<(StatusCode, Value), ()> {
    let mut locked = lock_history(journal)?;
    if locked.store.generation != generation {
        return Ok((
            StatusCode::CONFLICT,
            json!({
                "error": "conflict",
                "reason_code": "conflict",
                "detail": "",
            }),
        ));
    }
    let deleted = matches!(write.op, WriteOp::Delete);
    // Check already-recorded operation_id replays before `retain()` so an
    // idempotent replay neither rewrites disk nor returns an unsaved revision.
    if valid_hex_id(&write.operation_id)
        && locked
            .store
            .operations
            .iter()
            .any(|seen| seen == &write.operation_id)
    {
        let still_live = locked
            .store
            .items
            .iter()
            .any(|item| item.id == write.id && !expired(item, now));
        let body = write_response_at(&locked.store, &write.id, deleted && !still_live, now);
        return Ok((StatusCode::OK, body));
    }
    let _ = retain(&mut locked.store, now);
    let status = match apply_write(&mut locked.store, write, now) {
        WriteResult::Current => StatusCode::OK,
        WriteResult::Missing => StatusCode::NOT_FOUND,
        WriteResult::Conflict => StatusCode::CONFLICT,
    };
    if status == StatusCode::OK {
        let still_live = locked.store.items.iter().any(|item| item.id == write.id);
        let body = write_response_at(&locked.store, &write.id, deleted && !still_live, now);
        save(locked, now)?;
        return Ok((status, body));
    }
    let body = if status == StatusCode::NOT_FOUND {
        json!({"error": "notification not found", "reason_code": "not_found", "detail": ""})
    } else {
        json!({"error": "conflict", "reason_code": "conflict", "detail": ""})
    };
    Ok((status, body))
}

pub(crate) async fn test_notification(
    State(state): State<PushState>,
    basis: Option<Extension<AccessBasis>>,
    request: Request,
) -> Response {
    let caller_cid = match basis.as_ref().map(|Extension(value)| value) {
        Some(AccessBasis::LinkedDevice { cid, .. }) => Some(cid.as_str().to_owned()),
        _ => None,
    };
    if let Err(response) = admit(basis) {
        return *response;
    }
    let value = match read_body(request).await {
        Ok(value) => value,
        Err(response) => return response,
    };
    let local = match local_delivery(&value) {
        Ok(local) => local,
        Err(response) => return *response,
    };
    if !local {
        let Some(fingerprint) = caller_cid else {
            return fail(
                "forbidden",
                "owner access is required",
                StatusCode::FORBIDDEN,
            );
        };
        let journal = state.journal_root.clone();
        let portal = state.portal_base.clone();
        let transport = std::sync::Arc::clone(&state.transport);
        let now = OffsetDateTime::now_utc();
        let recorded = tokio::task::spawn_blocking(move || {
            paired_test(&journal, &portal, transport.as_ref(), &fingerprint, now)
        })
        .await;
        return match recorded {
            Ok(PairedTest::Sent(id)) => ok_json(json!({"v": 1, "id": id, "requested": true})),
            Ok(PairedTest::Conflict) => fail("conflict", "conflict", StatusCode::CONFLICT),
            _ => fail(
                "notifications_unavailable",
                "notifications are unavailable",
                StatusCode::SERVICE_UNAVAILABLE,
            ),
        };
    }
    let journal = state.journal_root.clone();
    let now = OffsetDateTime::now_utc();
    let recorded = tokio::task::spawn_blocking(move || {
        insert_test_row(
            &journal,
            crate::router::TEST_ALERT_TITLE,
            crate::router::TEST_ALERT_BODY,
            now,
        )
    })
    .await;
    match recorded {
        Ok(Ok((id, _))) => ok_json(json!({"v": 1, "id": id, "requested": true})),
        _ => fail(
            "notifications_unavailable",
            "notifications are unavailable",
            StatusCode::SERVICE_UNAVAILABLE,
        ),
    }
}

fn local_delivery(value: &Value) -> Result<bool, Box<Response>> {
    let Some(object) = value.as_object() else {
        return Err(Box::new(fail(
            "request_invalid",
            "delivery is invalid",
            StatusCode::BAD_REQUEST,
        )));
    };
    if object.len() != 1 {
        return Err(Box::new(fail(
            "request_invalid",
            "delivery is invalid",
            StatusCode::BAD_REQUEST,
        )));
    }
    match object.get("delivery").and_then(Value::as_str) {
        Some("local") => Ok(true),
        Some("paired") => Ok(false),
        _ => Err(Box::new(fail(
            "request_invalid",
            "delivery is invalid",
            StatusCode::BAD_REQUEST,
        ))),
    }
}

enum PairedTest {
    Unavailable,
    Conflict,
    Sent(String),
}

fn paired_test(
    journal: &Path,
    portal: &str,
    transport: &dyn crate::relay::RelayTransport,
    fingerprint: &str,
    now: OffsetDateTime,
) -> PairedTest {
    let target = match crate::router::prepare_paired_test(journal, fingerprint) {
        PreparedPairedTest::Ready(target) => target,
        PreparedPairedTest::Conflict => return PairedTest::Conflict,
        PreparedPairedTest::Unavailable => return PairedTest::Unavailable,
    };
    // Preserve store-before-send so sealed notification opens never race ahead
    // of persistence, while dropping all locks before network transport.
    let (id, inserted_generation) = match insert_test_row(
        journal,
        crate::router::TEST_ALERT_TITLE,
        crate::router::TEST_ALERT_BODY,
        now,
    ) {
        Ok(inserted) => inserted,
        Err(()) => return PairedTest::Unavailable,
    };
    let notification = crate::envelope::Notification {
        at: now,
        kind: "test".to_owned(),
        title: crate::router::TEST_ALERT_TITLE.to_owned(),
        body: crate::router::TEST_ALERT_BODY.to_owned(),
        open: crate::sealed_open_for_occurrence(&id, None),
    };
    let delivered = crate::router::deliver_single_device(
        journal,
        portal,
        now,
        &notification,
        transport,
        target,
    );
    match delivered.item.outcome.as_str() {
        "sent" => PairedTest::Sent(id),
        "revoked" => {
            if remove_test_row(journal, &id, &inserted_generation, now).is_err() {
                log::warn!("failed to roll back revoked paired test notification");
                return PairedTest::Unavailable;
            }
            PairedTest::Conflict
        }
        _ => {
            if remove_test_row(journal, &id, &inserted_generation, now).is_err() {
                log::warn!("failed to roll back failed paired test notification");
            }
            PairedTest::Unavailable
        }
    }
}

fn insert_test_row(
    journal: &Path,
    title: &str,
    body: &str,
    now: OffsetDateTime,
) -> Result<(String, String), ()> {
    let mut locked = lock_history(journal)?;
    let id = random_hex()?;
    let generation = locked.store.generation.clone();
    let _ = retain(&mut locked.store, now);
    push_item(
        &mut locked.store,
        Item {
            id: id.clone(),
            kind: "test".to_owned(),
            title: title.to_owned(),
            body: body.to_owned(),
            created_at: format_notification_at(now),
            target: None,
            state: "event".to_owned(),
            read: false,
            viewed_at: None,
            revision: 1,
            attention_revision: 1,
            resolved_at: None,
        },
        false,
        now,
    );
    save(locked, now)?;
    Ok((id, generation))
}

fn remove_test_row(
    journal: &Path,
    id: &str,
    inserted_generation: &str,
    now: OffsetDateTime,
) -> Result<(), ()> {
    let mut locked = lock_history(journal)?;
    if locked.store.generation != inserted_generation {
        return Ok(());
    }
    let Some(index) = locked.store.items.iter().position(|item| item.id == id) else {
        return Ok(());
    };
    locked.store.items.remove(index);
    note(&mut locked.store, id, "cancel", false, now);
    drop_pending(&mut locked.store, id);
    save(locked, now)
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
enum DeviceNoticeKind {
    #[serde(rename = "mac_update")]
    MacUpdate,
    #[serde(rename = "windows_permission")]
    WindowsPermission,
    #[serde(rename = "windows_stopped")]
    WindowsStopped,
    #[serde(rename = "windows_offline")]
    WindowsOffline,
}

/// Whether a paired device reports this kind for itself.
pub(super) fn is_device_kind(kind: &str) -> bool {
    [
        DeviceNoticeKind::MacUpdate,
        DeviceNoticeKind::WindowsPermission,
        DeviceNoticeKind::WindowsStopped,
        DeviceNoticeKind::WindowsOffline,
    ]
    .iter()
    .any(|known| known.as_str() == kind)
}

impl DeviceNoticeKind {
    const fn as_str(self) -> &'static str {
        match self {
            Self::MacUpdate => "mac_update",
            Self::WindowsPermission => "windows_permission",
            Self::WindowsStopped => "windows_stopped",
            Self::WindowsOffline => "windows_offline",
        }
    }

    const fn allows_recovery(self) -> bool {
        !matches!(self, Self::MacUpdate)
    }
}

fn deserialize_present_string<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: Deserializer<'de>,
{
    String::deserialize(deserializer).map(Some)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DeviceNoticeBody {
    event_id: String,
    kind: DeviceNoticeKind,
    at: String,
    read: bool,
    #[serde(default, deserialize_with = "deserialize_present_string")]
    recovered_at: Option<String>,
}

struct ValidDeviceNotice {
    event_id: String,
    kind: DeviceNoticeKind,
    at: String,
    read: bool,
    recovered_at: Option<String>,
}

fn parse_strict_utc_second(value: &str) -> Option<OffsetDateTime> {
    let bytes = value.as_bytes();
    if bytes.len() != 20
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || bytes[10] != b'T'
        || bytes[13] != b':'
        || bytes[16] != b':'
        || bytes[19] != b'Z'
    {
        return None;
    }
    for index in [0, 1, 2, 3, 5, 6, 8, 9, 11, 12, 14, 15, 17, 18] {
        if !bytes[index].is_ascii_digit() {
            return None;
        }
    }
    parse_notification_at(value).filter(|dt| format_notification_at(*dt) == value)
}

fn parse_device_notice(
    bytes: &[u8],
    now: OffsetDateTime,
) -> Result<ValidDeviceNotice, Box<Response>> {
    let invalid = |message: &str| rejected("request_invalid", message, StatusCode::BAD_REQUEST);
    let body: DeviceNoticeBody =
        serde_json::from_slice(bytes).map_err(|_| invalid("request body is invalid"))?;
    if !valid_hex_id(&body.event_id) {
        return Err(invalid("event_id is invalid"));
    }
    let max_future = now + time::Duration::seconds(DEVICE_FUTURE_MAX_SECS);
    let at_dt = parse_strict_utc_second(&body.at).ok_or_else(|| invalid("at is invalid"))?;
    if at_dt > max_future {
        return Err(invalid("at is invalid"));
    }
    let recovered_at = match body.recovered_at {
        None => None,
        Some(_) if !body.kind.allows_recovery() => {
            return Err(invalid("recovered_at is not allowed for this kind"));
        }
        Some(value) => {
            let rec_dt = parse_strict_utc_second(&value)
                .ok_or_else(|| invalid("recovered_at is invalid"))?;
            if rec_dt < at_dt {
                return Err(invalid("recovered_at must not precede at"));
            }
            if rec_dt > max_future {
                return Err(invalid("recovered_at is invalid"));
            }
            Some(value)
        }
    };
    Ok(ValidDeviceNotice {
        event_id: body.event_id,
        kind: body.kind,
        at: body.at,
        read: body.read,
        recovered_at,
    })
}

enum AuthorizedDevice {
    Allowed(Option<String>),
    Forbidden,
    Unavailable,
}

fn trusted_device_label(journal: &Path, entry: &ClientEntry) -> Option<String> {
    let descriptions = read_descriptions(journal).unwrap_or_default();
    let stored = descriptions.get(&entry.fingerprint);
    if let Some(owner) = stored
        .and_then(|s| s.owner_label.as_deref())
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        return Some(owner.to_owned());
    }
    if let Some(reported_name) = stored
        .and_then(|s| s.reported.as_ref())
        .and_then(|r| r.name.as_deref())
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        return Some(reported_name.to_owned());
    }
    let base = entry.device_label.trim();
    let base = if base.is_empty() {
        entry.client_label.trim()
    } else {
        base
    };
    if base.is_empty() {
        return None;
    }
    if entry.label_ordinal <= 1 {
        Some(base.to_owned())
    } else {
        Some(format!("{base} ({})", entry.label_ordinal))
    }
}

fn authorize_device_label(journal: &Path, cid: &str) -> AuthorizedDevice {
    let entries = match read_authorized_clients(&journal.join("link/authorized_clients.json")) {
        AuthorizedClientsRead::Present(entries) => entries,
        AuthorizedClientsRead::Missing => return AuthorizedDevice::Forbidden,
        AuthorizedClientsRead::Unreadable
        | AuthorizedClientsRead::Malformed
        | AuthorizedClientsRead::DuplicateCid => return AuthorizedDevice::Unavailable,
    };
    let mut matches = entries.iter().filter(|entry| entry.fingerprint == cid);
    let Some(entry) = matches.next() else {
        return AuthorizedDevice::Forbidden;
    };
    if matches.next().is_some() {
        return AuthorizedDevice::Unavailable;
    }
    AuthorizedDevice::Allowed(trusted_device_label(journal, entry))
}

fn device_notice_copy(
    kind: DeviceNoticeKind,
    resolved: bool,
    label: Option<&str>,
) -> (String, String) {
    let (named_title, unnamed_title, named_body, unnamed_body) = match (kind, resolved) {
        (DeviceNoticeKind::MacUpdate, _) => (
            "journal.window.notifications.device.mac.update.named.title",
            "journal.window.notifications.device.mac.update.unnamed.title",
            "journal.window.notifications.device.mac.update.named.body",
            "journal.window.notifications.device.mac.update.unnamed.body",
        ),
        (DeviceNoticeKind::WindowsPermission, false) => (
            "journal.window.notifications.device.windows.permission.named.title",
            "journal.window.notifications.device.windows.permission.unnamed.title",
            "journal.window.notifications.device.windows.permission.named.body",
            "journal.window.notifications.device.windows.permission.unnamed.body",
        ),
        (DeviceNoticeKind::WindowsPermission, true) => (
            "journal.window.notifications.device.windows.permission.named.title",
            "journal.window.notifications.device.windows.permission.unnamed.title",
            "journal.window.notifications.device.windows.permission.resolved.named.body",
            "journal.window.notifications.device.windows.permission.resolved.unnamed.body",
        ),
        (DeviceNoticeKind::WindowsStopped, false) => (
            "journal.window.notifications.device.windows.stopped.named.title",
            "journal.window.notifications.device.windows.stopped.unnamed.title",
            "journal.window.notifications.device.windows.stopped.named.body",
            "journal.window.notifications.device.windows.stopped.unnamed.body",
        ),
        (DeviceNoticeKind::WindowsStopped, true) => (
            "journal.window.notifications.device.windows.stopped.named.title",
            "journal.window.notifications.device.windows.stopped.unnamed.title",
            "journal.window.notifications.device.windows.stopped.resolved.named.body",
            "journal.window.notifications.device.windows.stopped.resolved.unnamed.body",
        ),
        (DeviceNoticeKind::WindowsOffline, false) => (
            "journal.window.notifications.device.windows.offline.named.title",
            "journal.window.notifications.device.windows.offline.unnamed.title",
            "journal.window.notifications.device.windows.offline.named.body",
            "journal.window.notifications.device.windows.offline.unnamed.body",
        ),
        (DeviceNoticeKind::WindowsOffline, true) => (
            "journal.window.notifications.device.windows.offline.named.title",
            "journal.window.notifications.device.windows.offline.unnamed.title",
            "journal.window.notifications.device.windows.offline.resolved.named.body",
            "journal.window.notifications.device.windows.offline.resolved.unnamed.body",
        ),
    };
    match label {
        Some(device_name) => (
            strings(ENGLISH, named_title, [("device_name", device_name)]),
            strings(ENGLISH, named_body, [("device_name", device_name)]),
        ),
        None => (text(ENGLISH, unnamed_title), text(ENGLISH, unnamed_body)),
    }
}

enum DeviceNoticeOutcome {
    Ok(String),
    Forbidden,
    Conflict,
    Gone,
    Unavailable,
}

pub(super) fn device_episode_key(cid: &str, event_id: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"device\0");
    hasher.update(cid.as_bytes());
    hasher.update(b"\0");
    hasher.update(event_id.as_bytes());
    format!("{DEVICE_EPISODE_PREFIX}{:x}", hasher.finalize())
}

fn record_device_notification(
    journal: &Path,
    cid: &str,
    req: &ValidDeviceNotice,
    now: OffsetDateTime,
) -> DeviceNoticeOutcome {
    let label = match authorize_device_label(journal, cid) {
        AuthorizedDevice::Allowed(label) => label,
        AuthorizedDevice::Forbidden => return DeviceNoticeOutcome::Forbidden,
        AuthorizedDevice::Unavailable => return DeviceNoticeOutcome::Unavailable,
    };
    let Ok(mut locked) = lock_history(journal) else {
        return DeviceNoticeOutcome::Unavailable;
    };
    let retained = retain(&mut locked.store, now);
    let key = device_episode_key(cid, &req.event_id);

    if let Some(existing_id) = locked.store.episodes.get(&key).cloned() {
        let Some(index) = locked
            .store
            .items
            .iter()
            .position(|item| item.id == existing_id)
        else {
            locked.store.episodes.remove(&key);
            retire_episode(&mut locked.store, &key);
            if save(locked, now).is_err() {
                return DeviceNoticeOutcome::Unavailable;
            }
            return DeviceNoticeOutcome::Gone;
        };
        if locked.store.items[index].kind != req.kind.as_str()
            || locked.store.items[index].created_at != req.at
        {
            if retained && save(locked, now).is_err() {
                return DeviceNoticeOutcome::Unavailable;
            }
            return DeviceNoticeOutcome::Conflict;
        }
        let mut mutated = false;
        {
            let item = &mut locked.store.items[index];
            if item.state == "event"
                && let Some(recovered_at) = req.recovered_at.as_deref()
            {
                let (title, body) = device_notice_copy(req.kind, true, label.as_deref());
                item.state = "resolved".to_owned();
                item.resolved_at = Some(recovered_at.to_owned());
                item.title = title;
                item.body = body;
                item.revision = item.revision.saturating_add(1);
                mutated = true;
            }
            if req.read && !item.read && item.attention_revision == 1 {
                item.read = true;
                item.attention_revision = item.attention_revision.saturating_add(1);
                mutated = true;
            }
        }
        if mutated {
            note(&mut locked.store, &existing_id, "cancel", false, now);
            if save(locked, now).is_err() {
                return DeviceNoticeOutcome::Unavailable;
            }
            return DeviceNoticeOutcome::Ok(existing_id);
        }
        if retained && save(locked, now).is_err() {
            return DeviceNoticeOutcome::Unavailable;
        }
        return DeviceNoticeOutcome::Ok(existing_id);
    }

    if is_retired(&locked.store, &key) {
        if retained && save(locked, now).is_err() {
            return DeviceNoticeOutcome::Unavailable;
        }
        return DeviceNoticeOutcome::Gone;
    }

    let resolved = req.recovered_at.is_some();
    let state = if resolved { "resolved" } else { "event" };
    let Ok(id) = random_hex() else {
        return DeviceNoticeOutcome::Unavailable;
    };
    let (title, body) = device_notice_copy(req.kind, resolved, label.as_deref());
    let item = Item {
        id: id.clone(),
        kind: req.kind.as_str().to_owned(),
        title,
        body,
        created_at: req.at.clone(),
        target: None,
        state: state.to_owned(),
        read: req.read,
        viewed_at: None,
        revision: 1,
        attention_revision: 1,
        resolved_at: req.recovered_at.clone(),
    };
    if expired(&item, now) {
        if retained && save(locked, now).is_err() {
            return DeviceNoticeOutcome::Unavailable;
        }
        return DeviceNoticeOutcome::Gone;
    }
    push_item(&mut locked.store, item, false, now);
    locked.store.episodes.insert(key, id.clone());
    if save(locked, now).is_err() {
        return DeviceNoticeOutcome::Unavailable;
    }
    DeviceNoticeOutcome::Ok(id)
}

pub(crate) async fn device_notification(
    State(state): State<PushState>,
    basis: Option<Extension<AccessBasis>>,
    request: Request,
) -> Response {
    let cid = match basis {
        Some(Extension(AccessBasis::LinkedDevice { cid, .. })) => cid.as_str().to_owned(),
        _ => {
            return fail(
                "linked_device_required",
                "a linked device identity is required",
                StatusCode::FORBIDDEN,
            );
        }
    };
    let bytes = match to_bytes(request.into_body(), DEVICE_BODY_LIMIT).await {
        Ok(bytes) => bytes,
        Err(_) => {
            return fail(
                "request_invalid",
                "request body must be valid JSON",
                StatusCode::BAD_REQUEST,
            );
        }
    };
    let now = OffsetDateTime::now_utc();
    let parsed = match parse_device_notice(&bytes, now) {
        Ok(parsed) => parsed,
        Err(response) => return *response,
    };
    let journal = state.journal_root.clone();
    let recorded = tokio::task::spawn_blocking(move || {
        record_device_notification(&journal, &cid, &parsed, now)
    })
    .await;
    match recorded {
        Ok(DeviceNoticeOutcome::Ok(id)) => ok_json(json!({"id": id})),
        Ok(DeviceNoticeOutcome::Forbidden) => fail(
            "forbidden",
            "device is not authorized",
            StatusCode::FORBIDDEN,
        ),
        Ok(DeviceNoticeOutcome::Conflict) => fail(
            "conflict",
            "event_id already belongs to another notification",
            StatusCode::CONFLICT,
        ),
        Ok(DeviceNoticeOutcome::Gone) => fail("gone", "notification was removed", StatusCode::GONE),
        _ => fail(
            "notifications_unavailable",
            "notifications are unavailable",
            StatusCode::SERVICE_UNAVAILABLE,
        ),
    }
}

pub(crate) async fn list_notifications(
    State(state): State<PushState>,
    basis: Option<Extension<AccessBasis>>,
    query: Result<Query<Vec<(String, String)>>, QueryRejection>,
) -> Response {
    if let Err(response) = admit(basis) {
        return *response;
    }
    let Ok(Query(params)) = query else {
        return fail(
            "request_invalid",
            "query is invalid",
            StatusCode::BAD_REQUEST,
        );
    };
    let limit = match parse_limit(&params) {
        Ok(limit) => limit,
        Err(response) => return *response,
    };
    let unread_only = match query_param(&params, "unread") {
        None => false,
        Some("1") => true,
        Some(_) => {
            return fail(
                "request_invalid",
                "unread is invalid",
                StatusCode::BAD_REQUEST,
            );
        }
    };
    let cursor = match query_param(&params, "cursor") {
        None => None,
        Some(value) => match decode_cursor(value) {
            Some(cursor) => Some(cursor),
            None => {
                return fail(
                    "request_invalid",
                    "cursor is invalid",
                    StatusCode::BAD_REQUEST,
                );
            }
        },
    };
    let journal = state.journal_root.clone();
    let now = OffsetDateTime::now_utc();
    let listed = tokio::task::spawn_blocking(move || {
        let loaded = read_history(&journal)?;
        Ok::<Value, ()>(list_value(&loaded.store, limit, cursor, unread_only, now))
    })
    .await;
    match listed {
        Ok(Ok(body)) => ok_json(body),
        _ => fail(
            "notifications_unavailable",
            "notifications are unavailable",
            StatusCode::SERVICE_UNAVAILABLE,
        ),
    }
}

pub(crate) async fn detail_notification(
    State(state): State<PushState>,
    basis: Option<Extension<AccessBasis>>,
    AxumPath(id): AxumPath<String>,
) -> Response {
    if let Err(response) = admit(basis) {
        return *response;
    }
    if !valid_hex_id(&id) {
        return fail("not_found", "notification not found", StatusCode::NOT_FOUND);
    }
    let journal = state.journal_root.clone();
    let now = OffsetDateTime::now_utc();
    let loaded = tokio::task::spawn_blocking(move || {
        let read = read_history(&journal)?;
        Ok::<Result<Value, StatusCode>, ()>(detail_body(&read.store, &id, now))
    })
    .await;
    match loaded {
        Ok(Ok(Ok(body))) => ok_json(body),
        Ok(Ok(Err(StatusCode::NOT_FOUND))) => {
            fail("not_found", "notification not found", StatusCode::NOT_FOUND)
        }
        _ => fail(
            "notifications_unavailable",
            "notifications are unavailable",
            StatusCode::SERVICE_UNAVAILABLE,
        ),
    }
}

pub(crate) async fn view_notification(
    State(state): State<PushState>,
    basis: Option<Extension<AccessBasis>>,
    AxumPath(id): AxumPath<String>,
    request: Request,
) -> Response {
    write_one(state, basis, id, request, |value| {
        parse_write(value, WriteOp::View)
    })
    .await
}

pub(crate) async fn read_notification(
    State(state): State<PushState>,
    basis: Option<Extension<AccessBasis>>,
    AxumPath(id): AxumPath<String>,
    request: Request,
) -> Response {
    write_one(state, basis, id, request, |value| {
        let read = value.get("read").and_then(Value::as_bool).ok_or_else(|| {
            rejected(
                "request_invalid",
                "read is invalid",
                StatusCode::BAD_REQUEST,
            )
        })?;
        parse_write(value, WriteOp::Read { read })
    })
    .await
}

async fn write_one(
    state: PushState,
    basis: Option<Extension<AccessBasis>>,
    id: String,
    request: Request,
    build: impl FnOnce(&Value) -> Result<WriteRequest, Box<Response>>,
) -> Response {
    if let Err(response) = admit(basis) {
        return *response;
    }
    if !valid_hex_id(&id) {
        return fail("not_found", "notification not found", StatusCode::NOT_FOUND);
    }
    let value = match read_body(request).await {
        Ok(value) => value,
        Err(response) => return response,
    };
    if let Err(response) = require_protocol(&value) {
        return *response;
    }
    let generation = match require_generation(&value) {
        Ok(generation) => generation,
        Err(response) => return *response,
    };
    let mut write = match build(&value) {
        Ok(write) => write,
        Err(response) => return *response,
    };
    write.id = id;
    let journal = state.journal_root.clone();
    let now = OffsetDateTime::now_utc();
    let performed =
        tokio::task::spawn_blocking(move || perform_one(&journal, &generation, &write, now)).await;
    match performed {
        Ok(Ok((StatusCode::OK, body))) => ok_json(body),
        Ok(Ok((status, body))) => {
            let mut response = (status, Json(body)).into_response();
            no_store(&mut response);
            response
        }
        _ => fail(
            "notifications_unavailable",
            "notifications are unavailable",
            StatusCode::SERVICE_UNAVAILABLE,
        ),
    }
}

pub(crate) async fn delete_notification(
    state: State<PushState>,
    basis: Option<Extension<AccessBasis>>,
    path: AxumPath<String>,
    request: Request,
) -> Response {
    write_one(state.0, basis, path.0, request, |value| {
        parse_write(value, WriteOp::Delete)
    })
    .await
}

pub(crate) async fn changes_notifications(
    State(state): State<PushState>,
    basis: Option<Extension<AccessBasis>>,
    query: Result<Query<Vec<(String, String)>>, QueryRejection>,
) -> Response {
    let caller_cid = match basis.as_ref().map(|Extension(value)| value) {
        Some(AccessBasis::LinkedDevice { cid, .. }) => Some(cid.as_str().to_owned()),
        _ => None,
    };
    if let Err(response) = admit(basis) {
        return *response;
    }
    let Ok(Query(params)) = query else {
        return fail(
            "request_invalid",
            "query is invalid",
            StatusCode::BAD_REQUEST,
        );
    };
    let generation = match query_param(&params, "generation") {
        Some(generation) if !generation.is_empty() => generation.to_owned(),
        _ => {
            return fail(
                "request_invalid",
                "generation is invalid",
                StatusCode::BAD_REQUEST,
            );
        }
    };
    let (since, has_since) = match query_param(&params, "since") {
        None => (0, false),
        Some(value) => match value.parse::<u64>() {
            Ok(since) => (since, true),
            Err(_) => {
                return fail(
                    "request_invalid",
                    "since is invalid",
                    StatusCode::BAD_REQUEST,
                );
            }
        },
    };
    let wait = match query_param(&params, "wait") {
        None => 0,
        Some(value) => match value.parse::<u64>() {
            Ok(wait) if wait <= WAIT_MAX => wait,
            _ => {
                return fail(
                    "request_invalid",
                    "wait is invalid",
                    StatusCode::BAD_REQUEST,
                );
            }
        },
    };
    let live_param = match query_param(&params, "live") {
        None | Some("0") => false,
        Some("1") => true,
        Some(_) => {
            return fail(
                "request_invalid",
                "live is invalid",
                StatusCode::BAD_REQUEST,
            );
        }
    };
    let journal = state.journal_root.clone();
    let mut remaining = Duration::from_secs(wait);
    let mut live_after: Option<u64> = None;
    loop {
        let stamp = slot_stamp(&journal);
        let journal_for_read = journal.clone();
        let generation_for_read = generation.clone();
        let live_after_for_read = live_after;
        let now = OffsetDateTime::now_utc();
        let read = tokio::task::spawn_blocking(move || {
            let loaded = read_history(&journal_for_read)?;
            Ok::<ChangeView, ()>(change_view(
                &loaded.store,
                since,
                has_since,
                &generation_for_read,
                wait,
                live_param,
                live_after_for_read,
                now,
            ))
        })
        .await;
        let mut view = match read {
            Ok(Ok(view)) => view,
            _ => {
                return fail(
                    "notifications_unavailable",
                    "notifications are unavailable",
                    StatusCode::SERVICE_UNAVAILABLE,
                );
            }
        };
        if slot_stamp(&journal) != stamp {
            if !view.reset && view.items.is_empty() && !remaining.is_zero() {
                live_after = live_after.or(Some(view.revision));
            }
            continue;
        }
        let decisive = view.reset || !view.items.is_empty() || remaining.is_zero();
        if decisive {
            if !view.items.is_empty() && caller_cid.is_some() {
                let journal_for_mask = journal.clone();
                let caller_for_mask = caller_cid.clone();
                let generation_for_mask = view.generation.clone();
                let items = std::mem::take(&mut view.items);
                let masked = tokio::task::spawn_blocking(move || {
                    let mut items = items;
                    crate::pause::mask_alerts(
                        &journal_for_mask,
                        caller_for_mask.as_deref(),
                        &generation_for_mask,
                        &mut items,
                    );
                    items
                })
                .await;
                match masked {
                    Ok(items) => view.items = items,
                    Err(_) => {
                        return fail(
                            "notifications_unavailable",
                            "notifications are unavailable",
                            StatusCode::SERVICE_UNAVAILABLE,
                        );
                    }
                }
            }
            return ok_json(change_body(&view));
        }
        let parked_revision = view.revision;
        let started = std::time::Instant::now();
        let waiter = notifications_changed_after(&journal, stamp);
        let sleep = tokio::time::sleep(remaining);
        tokio::pin!(waiter);
        tokio::pin!(sleep);
        tokio::select! {
            _ = &mut waiter => {
                live_after = Some(parked_revision);
            }
            _ = &mut sleep => {
                return ok_json(change_body(&view));
            }
        }
        remaining = remaining.saturating_sub(started.elapsed());
    }
}

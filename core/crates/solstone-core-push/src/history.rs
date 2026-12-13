// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Private owner notification history.
//!
//! The history file is written before a push is attempted. The history lock is
//! never held across a network call, and it is never acquired while the weekly
//! lock is held. A file that cannot be parsed is left in place.

use std::collections::BTreeMap;
use std::fs;
use std::future::Future;
use std::io;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::task::{Context, Poll};
use std::time::Duration;

use axum::Json;
use axum::body::to_bytes;
use axum::extract::{Extension, Path as AxumPath, Request, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use ring::rand::{SecureRandom, SystemRandom};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use solstone_core_convey_http::envelope::error_envelope;
use solstone_core_convey_http::gate::require_access;
use solstone_core_convey_http::identity::AccessBasis;
use solstone_core_journal_io::{FileLock, JsonWriteOptions, LockOptions, hold_lock, write_json};
use time::OffsetDateTime;

use crate::envelope::format_notification_at;
use crate::owner_notice::{self, NoticeText};
use crate::router::PushState;

const OWNER_ONLY_MODE: u32 = 0o600;
const STORE_VERSION: u32 = 1;
const PROTOCOL_VERSION: u32 = 1;
const CHANGE_CAP: usize = 32;
const OPERATION_CAP: usize = 256;
const BATCH_MAX: usize = 25;
const BODY_LIMIT: usize = 64 * 1024;
const PAGE_DEFAULT: usize = 25;
const PAGE_MAX: usize = 50;
const WAIT_MAX: u64 = 25;

fn history_path(journal: &Path) -> PathBuf {
    journal.join("health/notifications.json")
}

pub(crate) fn notifications_lock_path(journal: &Path) -> PathBuf {
    journal.join("health/notifications.lock")
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct Item {
    id: String,
    kind: String,
    title: String,
    body: String,
    created_at: String,
    target: Option<String>,
    state: String,
    read: bool,
    viewed_at: Option<String>,
    revision: u64,
    attention_revision: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    resolved_at: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct Change {
    revision: u64,
    id: String,
    op: String,
    alert: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct Store {
    version: u32,
    generation: String,
    revision: u64,
    changes_floor: u64,
    changes: Vec<Change>,
    items: Vec<Item>,
    episodes: BTreeMap<String, String>,
    #[serde(default)]
    operations: Vec<String>,
}

impl Store {
    fn fresh() -> Result<Self, ()> {
        Ok(Self {
            version: STORE_VERSION,
            generation: random_hex()?,
            revision: 0,
            changes_floor: 0,
            changes: Vec::new(),
            items: Vec::new(),
            episodes: BTreeMap::new(),
            operations: Vec::new(),
        })
    }
}

fn random_hex() -> Result<String, ()> {
    let mut bytes = [0u8; 16];
    SystemRandom::new().fill(&mut bytes).map_err(|_| ())?;
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(32);
    for byte in bytes {
        out.push(char::from(HEX[(byte >> 4) as usize]));
        out.push(char::from(HEX[(byte & 0x0f) as usize]));
    }
    Ok(out)
}

fn valid_hex_id(value: &str) -> bool {
    value.len() == 32
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

struct Locked {
    _lock: FileLock,
    store: Store,
    path: PathBuf,
    journal: PathBuf,
}

fn lock_history(journal: &Path) -> Result<Locked, ()> {
    let _ = fs::create_dir_all(journal.join("health"));
    let path = history_path(journal);
    let _lock = hold_lock(
        notifications_lock_path(journal),
        LockOptions {
            mode: Some(OWNER_ONLY_MODE),
            ..LockOptions::default()
        },
    )
    .map_err(|_| ())?;
    let store = match fs::read(&path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Store::fresh()?,
        Err(_) => return Err(()),
        Ok(bytes) if bytes.is_empty() => return Err(()),
        Ok(bytes) => {
            let store: Store = serde_json::from_slice(&bytes).map_err(|_| ())?;
            if store.version != STORE_VERSION {
                return Err(());
            }
            store
        }
    };
    Ok(Locked {
        _lock,
        store,
        path,
        journal: journal.to_path_buf(),
    })
}

fn write_store(locked: &Locked) -> Result<(), ()> {
    write_json(
        &locked.path,
        &locked.store,
        JsonWriteOptions {
            mode: Some(OWNER_ONLY_MODE),
            indent: Some(2),
            ..JsonWriteOptions::default()
        },
    )
    .map_err(|_| ())
}

fn publish(journal: &Path, generation: &str, revision: u64) {
    let slot = slot_for(journal);
    {
        let mut generation_slot = slot
            .generation
            .lock()
            .unwrap_or_else(|err| err.into_inner());
        *generation_slot = generation.to_owned();
    }
    slot.revision.store(revision, Ordering::SeqCst);
    slot.stamp.fetch_add(1, Ordering::SeqCst);
    slot.notify.notify_waiters();
}

fn persist(locked: &mut Locked, now: OffsetDateTime) -> Result<(), ()> {
    let _ = retain(&mut locked.store, now);
    write_store(locked)
}

fn finish(locked: Locked) {
    let journal = locked.journal.clone();
    let generation = locked.store.generation.clone();
    let revision = locked.store.revision;
    drop(locked);
    publish(&journal, &generation, revision);
}

fn save(mut locked: Locked, now: OffsetDateTime) -> Result<(), ()> {
    persist(&mut locked, now)?;
    finish(locked);
    Ok(())
}

fn note(store: &mut Store, id: &str, op: &str, alert: bool) {
    store.revision = store.revision.saturating_add(1);
    store.changes.push(Change {
        revision: store.revision,
        id: id.to_owned(),
        op: op.to_owned(),
        alert,
    });
    while store.changes.len() > CHANGE_CAP {
        let dropped = store.changes.remove(0);
        store.changes_floor = dropped.revision;
    }
}

fn remember_operation(store: &mut Store, operation_id: &str) {
    store.operations.push(operation_id.to_owned());
    if store.operations.len() > OPERATION_CAP {
        let overflow = store.operations.len() - OPERATION_CAP;
        store.operations.drain(0..overflow);
    }
}

fn expired(item: &Item, now: OffsetDateTime) -> bool {
    let Some(created) = crate::envelope::parse_notification_at(&item.created_at) else {
        return false;
    };
    let older = |anchor: OffsetDateTime| {
        now.unix_timestamp().saturating_sub(anchor.unix_timestamp()) > 90 * 86_400
    };
    match item.state.as_str() {
        "active" => false,
        "event" => older(created),
        "resolved" | "withdrawn" => {
            let anchor = item
                .resolved_at
                .as_deref()
                .and_then(crate::envelope::parse_notification_at)
                .unwrap_or(created);
            older(anchor)
        }
        _ => false,
    }
}

fn retain(store: &mut Store, now: OffsetDateTime) -> bool {
    let mut removed = Vec::new();
    store.items.retain(|item| {
        if expired(item, now) {
            removed.push(item.id.clone());
            false
        } else {
            true
        }
    });
    if removed.is_empty() {
        return false;
    }
    for id in &removed {
        note(store, id, "cancel", false);
    }
    true
}

fn unread_total(store: &Store) -> u64 {
    store
        .items
        .iter()
        .filter(|item| item.kind != "test" && !item.read)
        .count() as u64
}

fn public_item(item: &Item) -> Value {
    json!({
        "id": item.id,
        "kind": item.kind,
        "title": item.title,
        "body": item.body,
        "created_at": item.created_at,
        "target": item.target,
        "state": item.state,
        "read": item.read,
        "viewed_at": item.viewed_at,
        "revision": item.revision,
        "attention_revision": item.attention_revision,
    })
}

fn push_item(store: &mut Store, item: Item, alert: bool) {
    let id = item.id.clone();
    store.items.push(item);
    note(store, &id, "upsert", alert);
}

pub(crate) enum RaiseMemory {
    Fresh,
    Duplicate,
    Unavailable,
}

pub(crate) fn remember_raise(
    journal: &Path,
    key: &str,
    text: &NoticeText,
    now: OffsetDateTime,
) -> RaiseMemory {
    let Ok(mut locked) = lock_history(journal) else {
        return RaiseMemory::Unavailable;
    };
    if locked.store.episodes.contains_key(key) {
        let _ = owner_notice::activate_episode(journal, key, now);
        return RaiseMemory::Duplicate;
    }
    match owner_notice::episode_contains(journal, key) {
        Some(true) => return RaiseMemory::Duplicate,
        None => return RaiseMemory::Unavailable,
        Some(false) => {}
    }
    let Ok(id) = random_hex() else {
        return RaiseMemory::Unavailable;
    };
    let _ = retain(&mut locked.store, now);
    push_item(
        &mut locked.store,
        Item {
            id: id.clone(),
            kind: owner_notice::kind_for(key).to_owned(),
            title: text.title.clone(),
            body: text.body.clone(),
            created_at: format_notification_at(now),
            target: text.open.clone(),
            state: "active".to_owned(),
            read: false,
            viewed_at: None,
            revision: 1,
            attention_revision: 1,
            resolved_at: None,
        },
        true,
    );
    locked.store.episodes.insert(key.to_owned(), id);
    if persist(&mut locked, now).is_err() {
        return RaiseMemory::Unavailable;
    }
    // The history row is durable and this lock is still held. Updating the
    // episode file before the release means a clear cannot put the key back
    // after the row has been removed. A failed episode write still leaves the
    // row, so a later raise does not push again.
    let _ = owner_notice::activate_episode(journal, key, now);
    finish(locked);
    RaiseMemory::Fresh
}

pub(crate) struct ClearMemory {
    pub recovery: Option<NoticeText>,
    pub happened: bool,
    pub unavailable: bool,
}

pub(crate) fn remember_clear(
    journal: &Path,
    key: &str,
    text: Option<&NoticeText>,
    now: OffsetDateTime,
) -> ClearMemory {
    let unavailable = ClearMemory {
        recovery: None,
        happened: false,
        unavailable: true,
    };
    let Ok(mut locked) = lock_history(journal) else {
        return unavailable;
    };
    let episode_active = match owner_notice::episode_contains(journal, key) {
        Some(active) => active,
        None => return unavailable,
    };
    let had_row = locked.store.episodes.contains_key(key);
    if !episode_active && !had_row {
        return ClearMemory {
            recovery: None,
            happened: false,
            unavailable: false,
        };
    }
    // Allocate before either file changes. A failure here leaves both as they
    // were, so the next raise is not stuck on a key with no history row.
    let recovery_id = if text.is_some() {
        match random_hex() {
            Ok(id) => Some(id),
            Err(()) => return unavailable,
        }
    } else {
        None
    };
    let _ = retain(&mut locked.store, now);
    if let Some(id) = locked.store.episodes.remove(key) {
        if let Some(item) = locked
            .store
            .items
            .iter_mut()
            .find(|item| item.id == id && item.state == "active")
        {
            item.state = "resolved".to_owned();
            item.resolved_at = Some(format_notification_at(now));
            item.revision = item.revision.saturating_add(1);
        }
        note(&mut locked.store, &id, "cancel", false);
    }
    let recovery = if let (Some(text), Some(id)) = (text, recovery_id) {
        push_item(
            &mut locked.store,
            Item {
                id,
                kind: owner_notice::kind_for(key).to_owned(),
                title: text.title.clone(),
                body: text.body.clone(),
                created_at: format_notification_at(now),
                target: text.open.clone(),
                state: "event".to_owned(),
                read: false,
                viewed_at: None,
                revision: 1,
                attention_revision: 1,
                resolved_at: None,
            },
            true,
        );
        Some(text.clone())
    } else {
        None
    };
    let removed_since = if episode_active {
        match owner_notice::deactivate_episode(journal, key) {
            Some(since) => since,
            None => return unavailable,
        }
    } else {
        None
    };
    if persist(&mut locked, now).is_err() {
        if let Some(since) = removed_since.as_deref() {
            let _ = owner_notice::restore_episode(journal, key, since);
        }
        return unavailable;
    }
    finish(locked);
    ClearMemory {
        recovery,
        happened: true,
        unavailable: false,
    }
}

/// Remember one weekly announcement. `Err` leaves the caller free to retry
/// later and means nothing was handed to the transport.
pub(crate) fn ensure_weekly(journal: &Path, day: &str, now: OffsetDateTime) -> Result<(), ()> {
    let mut locked = lock_history(journal)?;
    let dirty = retain(&mut locked.store, now);
    let key = format!("weekly:{day}");
    if locked.store.episodes.contains_key(&key) {
        if dirty {
            save(locked, now)?;
        }
        return Ok(());
    }
    let id = random_hex()?;
    push_item(
        &mut locked.store,
        Item {
            id: id.clone(),
            kind: "weekly".to_owned(),
            title: "your week is ready".to_owned(),
            body: String::new(),
            created_at: format_notification_at(now),
            target: Some(format!("/app/home/week/{day}")),
            state: "event".to_owned(),
            read: false,
            viewed_at: None,
            revision: 1,
            attention_revision: 1,
            resolved_at: None,
        },
        true,
    );
    locked.store.episodes.insert(key, id);
    save(locked, now)?;
    Ok(())
}

pub(crate) struct WeeklyClaim {
    key: String,
}

pub(crate) fn try_claim_weekly(journal: &Path, day: &str) -> Option<WeeklyClaim> {
    let key = format!("{}|weekly:{day}", journal.display());
    let mut claims = claims().lock().unwrap_or_else(|err| err.into_inner());
    if claims.insert(key.clone()) {
        Some(WeeklyClaim { key })
    } else {
        None
    }
}

impl Drop for WeeklyClaim {
    fn drop(&mut self) {
        let mut claims = claims().lock().unwrap_or_else(|err| err.into_inner());
        claims.remove(&self.key);
    }
}

fn claims() -> &'static Mutex<std::collections::HashSet<String>> {
    static CLAIMS: OnceLock<Mutex<std::collections::HashSet<String>>> = OnceLock::new();
    CLAIMS.get_or_init(|| Mutex::new(std::collections::HashSet::new()))
}

#[cfg(test)]
pub(crate) struct TestingRow<'a> {
    pub kind: &'a str,
    pub title: &'a str,
    pub body: &'a str,
    pub target: Option<&'a str>,
    pub state: &'a str,
    pub created_at: &'a str,
    pub resolved_at: Option<&'a str>,
    pub read: bool,
}

#[cfg(test)]
pub(crate) fn testing_insert(journal: &Path, row: TestingRow<'_>) -> String {
    let mut locked = lock_history(journal).expect("history");
    let id = random_hex().expect("id");
    let alert = row.kind != "test" && !row.read;
    locked.store.items.push(Item {
        id: id.clone(),
        kind: row.kind.to_owned(),
        title: row.title.to_owned(),
        body: row.body.to_owned(),
        created_at: row.created_at.to_owned(),
        target: row.target.map(str::to_owned),
        state: row.state.to_owned(),
        read: row.read,
        viewed_at: None,
        revision: 1,
        attention_revision: 1,
        resolved_at: row.resolved_at.map(str::to_owned),
    });
    note(&mut locked.store, &id, "upsert", alert);
    let now = crate::envelope::parse_notification_at(row.created_at)
        .unwrap_or_else(OffsetDateTime::now_utc);
    save(locked, now).expect("save");
    id
}

enum WriteOp {
    View,
    Read { read: bool },
    Delete,
}

struct WriteRequest {
    id: String,
    operation_id: String,
    revision: u64,
    attention_revision: u64,
    op: WriteOp,
}

enum WriteResult {
    Current,
    Missing,
    Conflict,
}

fn apply_write(store: &mut Store, write: &WriteRequest, now: OffsetDateTime) -> WriteResult {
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
                    note(store, &id, "upsert", false);
                }
            } else if write.attention_revision < stored_attention {
                let item = &mut store.items[index];
                if item.viewed_at.is_none() {
                    item.viewed_at = Some(format_notification_at(now));
                    item.attention_revision = item.attention_revision.saturating_add(1);
                    let id = item.id.clone();
                    note(store, &id, "upsert", false);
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
                item.read = read;
                item.attention_revision = item.attention_revision.saturating_add(1);
                let id = item.id.clone();
                note(store, &id, "upsert", false);
            }
        }
        WriteOp::Delete => {
            if write.attention_revision != stored_attention {
                return WriteResult::Conflict;
            }
            let id = store.items[index].id.clone();
            store.items.remove(index);
            note(store, &id, "cancel", false);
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
) -> Value {
    let mut rows: Vec<&Item> = store
        .items
        .iter()
        .filter(|item| !unread_only || (item.kind != "test" && !item.read))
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
        "unread_total": unread_total(store),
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

fn change_view(store: &Store, since: u64, generation: &str, live_after: Option<u64>) -> ChangeView {
    if generation != store.generation || since < store.changes_floor {
        return ChangeView {
            reset: true,
            items: Vec::new(),
            generation: store.generation.clone(),
            revision: store.revision,
            unread_total: unread_total(store),
        };
    }
    let mut items: Vec<Value> = Vec::new();
    for change in &store.changes {
        if change.revision <= since {
            continue;
        }
        let alert = live_after.is_some_and(|floor| change.revision > floor) && change.alert;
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
        unread_total: unread_total(store),
    }
}

fn change_body(view: &ChangeView) -> Value {
    json!({
        "protocol_version": PROTOCOL_VERSION,
        "generation": view.generation,
        "revision": view.revision,
        "unread_total": view.unread_total,
        "reset": view.reset,
        "items": view.items,
    })
}

struct Slot {
    notify: Arc<tokio::sync::Notify>,
    stamp: AtomicU64,
    generation: Mutex<String>,
    revision: AtomicU64,
    listeners: AtomicU64,
    #[cfg(test)]
    parked: AtomicU64,
}

fn slots() -> &'static Mutex<BTreeMap<PathBuf, Arc<Slot>>> {
    static SLOTS: OnceLock<Mutex<BTreeMap<PathBuf, Arc<Slot>>>> = OnceLock::new();
    SLOTS.get_or_init(|| Mutex::new(BTreeMap::new()))
}

fn slot_for(journal: &Path) -> Arc<Slot> {
    let mut slots = slots().lock().unwrap_or_else(|err| err.into_inner());
    slots
        .entry(journal.to_path_buf())
        .or_insert_with(|| {
            Arc::new(Slot {
                notify: Arc::new(tokio::sync::Notify::new()),
                stamp: AtomicU64::new(0),
                generation: Mutex::new(String::new()),
                revision: AtomicU64::new(0),
                listeners: AtomicU64::new(0),
                #[cfg(test)]
                parked: AtomicU64::new(0),
            })
        })
        .clone()
}

fn snapshot(slot: &Slot) -> (String, u64) {
    let generation = slot
        .generation
        .lock()
        .unwrap_or_else(|err| err.into_inner())
        .clone();
    (generation, slot.revision.load(Ordering::SeqCst))
}

enum WaitPhase {
    Register,
    Armed {
        waiter: Pin<Box<tokio::sync::futures::OwnedNotified>>,
        listening: bool,
    },
}

/// Resolves when a history commit lands after this wait was created.
///
/// The stamp is the value at creation. A commit between creation and the
/// first poll, or between arming the waiter and reading the stamp, completes
/// the wait instead of being adopted as the new baseline.
pub struct NotificationChanged {
    slot: Arc<Slot>,
    phase: WaitPhase,
    stamp: u64,
}

impl std::future::Future for NotificationChanged {
    type Output = (String, u64);

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = self.get_mut();
        loop {
            match &mut this.phase {
                WaitPhase::Register => {
                    let waiter = Box::pin(this.slot.notify.clone().notified_owned());
                    if this.slot.stamp.load(Ordering::SeqCst) != this.stamp {
                        return Poll::Ready(snapshot(&this.slot));
                    }
                    this.phase = WaitPhase::Armed {
                        waiter,
                        listening: false,
                    };
                }
                WaitPhase::Armed { waiter, listening } => match waiter.as_mut().poll(cx) {
                    Poll::Pending => {
                        if this.slot.stamp.load(Ordering::SeqCst) != this.stamp {
                            return Poll::Ready(snapshot(&this.slot));
                        }
                        if !*listening {
                            this.slot.listeners.fetch_add(1, Ordering::SeqCst);
                            *listening = true;
                        }
                        return Poll::Pending;
                    }
                    Poll::Ready(()) => {
                        if this.slot.stamp.load(Ordering::SeqCst) != this.stamp {
                            return Poll::Ready(snapshot(&this.slot));
                        }
                        this.phase = WaitPhase::Register;
                    }
                },
            }
        }
    }
}

pub fn notifications_changed(journal: &Path) -> NotificationChanged {
    let slot = slot_for(journal);
    let stamp = slot.stamp.load(Ordering::SeqCst);
    NotificationChanged {
        slot,
        phase: WaitPhase::Register,
        stamp,
    }
}

pub fn notification_listener_count(journal: &Path) -> u64 {
    slot_for(journal).listeners.load(Ordering::SeqCst)
}

#[cfg(test)]
pub(crate) fn changes_parked(journal: &Path) -> u64 {
    slot_for(journal).parked.load(Ordering::SeqCst)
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

fn query_value(request: &Request, key: &str) -> Option<String> {
    let query = request.uri().query()?;
    for pair in query.split('&') {
        let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
        if name == key {
            return Some(percent_decode(value));
        }
    }
    None
}

fn percent_decode(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' && index + 2 < bytes.len() {
            let hex = &value[index + 1..index + 3];
            if let Ok(byte) = u8::from_str_radix(hex, 16) {
                out.push(byte);
                index += 3;
                continue;
            }
        }
        if bytes[index] == b'+' {
            out.push(b' ');
        } else {
            out.push(bytes[index]);
        }
        index += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn parse_limit(request: &Request) -> Result<usize, Box<Response>> {
    match query_value(request, "limit") {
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

fn parse_write(
    value: &Value,
    op: WriteOp,
    require_id: bool,
) -> Result<WriteRequest, Box<Response>> {
    let id = value
        .get("id")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    if require_id && !valid_hex_id(&id) {
        return Err(rejected(
            "not_found",
            "notification not found",
            StatusCode::NOT_FOUND,
        ));
    }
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
        id,
        operation_id,
        revision,
        attention_revision,
        op,
    })
}

fn detail_body(store: &Store, id: &str) -> Result<Value, StatusCode> {
    let item = store
        .items
        .iter()
        .find(|item| item.id == id)
        .ok_or(StatusCode::NOT_FOUND)?;
    Ok(json!({
        "protocol_version": PROTOCOL_VERSION,
        "item": public_item(item),
        "unread_total": unread_total(store),
        "generation": store.generation,
        "revision": store.revision,
    }))
}

fn write_response(store: &Store, id: &str, deleted: bool) -> Value {
    let item = if deleted {
        Value::Null
    } else {
        store
            .items
            .iter()
            .find(|item| item.id == id)
            .map(public_item)
            .unwrap_or(Value::Null)
    };
    json!({
        "protocol_version": PROTOCOL_VERSION,
        "item": item,
        "unread_total": unread_total(store),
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
    let _ = retain(&mut locked.store, now);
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
    let status = match apply_write(&mut locked.store, write, now) {
        WriteResult::Current => StatusCode::OK,
        WriteResult::Missing => StatusCode::NOT_FOUND,
        WriteResult::Conflict => StatusCode::CONFLICT,
    };
    if status == StatusCode::OK {
        let body = write_response(
            &locked.store,
            &write.id,
            deleted && !locked.store.items.iter().any(|item| item.id == write.id),
        );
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

pub(crate) async fn list_notifications(
    State(state): State<PushState>,
    basis: Option<Extension<AccessBasis>>,
    request: Request,
) -> Response {
    if let Err(response) = admit(basis) {
        return *response;
    }
    let limit = match parse_limit(&request) {
        Ok(limit) => limit,
        Err(response) => return *response,
    };
    let unread_only = match query_value(&request, "unread") {
        None => false,
        Some(value) if value == "1" => true,
        Some(_) => {
            return fail(
                "request_invalid",
                "unread is invalid",
                StatusCode::BAD_REQUEST,
            );
        }
    };
    let cursor = match query_value(&request, "cursor") {
        None => None,
        Some(value) => match decode_cursor(&value) {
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
        let mut locked = lock_history(&journal)?;
        let dirty = retain(&mut locked.store, now);
        let body = list_value(&locked.store, limit, cursor, unread_only);
        if dirty {
            save(locked, now)?;
        } else if !locked.path.exists() {
            write_store(&locked)?;
        }
        Ok::<Value, ()>(body)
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
        let mut locked = lock_history(&journal)?;
        let dirty = retain(&mut locked.store, now);
        let body = detail_body(&locked.store, &id);
        if dirty {
            save(locked, now)?;
        }
        Ok::<Result<Value, StatusCode>, ()>(body)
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
        parse_write(value, WriteOp::View, false)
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
        parse_write(value, WriteOp::Read { read }, false)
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
        parse_write(value, WriteOp::Delete, false)
    })
    .await
}

pub(crate) async fn batch_notifications(
    State(state): State<PushState>,
    basis: Option<Extension<AccessBasis>>,
    request: Request,
) -> Response {
    if let Err(response) = admit(basis) {
        return *response;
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
    let writes = value
        .get("writes")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    if writes.is_empty() || writes.len() > BATCH_MAX {
        return fail(
            "request_invalid",
            "writes are invalid",
            StatusCode::BAD_REQUEST,
        );
    }
    let mut parsed = Vec::with_capacity(writes.len());
    for write in &writes {
        let op = match write.get("op").and_then(Value::as_str) {
            Some("view") => WriteOp::View,
            Some("read") => {
                let read = match write.get("read").and_then(Value::as_bool) {
                    Some(read) => read,
                    None => {
                        return fail(
                            "request_invalid",
                            "read is invalid",
                            StatusCode::BAD_REQUEST,
                        );
                    }
                };
                WriteOp::Read { read }
            }
            Some("delete") => WriteOp::Delete,
            _ => {
                return fail("request_invalid", "op is invalid", StatusCode::BAD_REQUEST);
            }
        };
        match parse_write(write, op, true) {
            Ok(write) => parsed.push(write),
            Err(response) => return *response,
        }
    }
    let journal = state.journal_root.clone();
    let now = OffsetDateTime::now_utc();
    let performed =
        tokio::task::spawn_blocking(move || apply_batch(&journal, &generation, &parsed, now)).await;
    match performed {
        Ok(Ok(body)) => ok_json(body),
        Ok(Err(status)) if status == StatusCode::CONFLICT => fail("conflict", "conflict", status),
        _ => fail(
            "notifications_unavailable",
            "notifications are unavailable",
            StatusCode::SERVICE_UNAVAILABLE,
        ),
    }
}

fn apply_batch(
    journal: &Path,
    generation: &str,
    writes: &[WriteRequest],
    now: OffsetDateTime,
) -> Result<Value, StatusCode> {
    let mut locked = lock_history(journal).map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
    let _ = retain(&mut locked.store, now);
    if locked.store.generation != generation {
        return Err(StatusCode::CONFLICT);
    }
    let mut results = Vec::with_capacity(writes.len());
    for write in writes {
        let deleted = matches!(write.op, WriteOp::Delete);
        let status = match apply_write(&mut locked.store, write, now) {
            WriteResult::Current => 200,
            WriteResult::Missing => 404,
            WriteResult::Conflict => 409,
        };
        let item = if status == 200 {
            write_response(&locked.store, &write.id, deleted)
                .get("item")
                .cloned()
                .unwrap_or(Value::Null)
        } else {
            Value::Null
        };
        results.push(json!({"id": write.id, "status": status, "item": item}));
    }
    let body = json!({
        "protocol_version": PROTOCOL_VERSION,
        "generation": locked.store.generation,
        "revision": locked.store.revision,
        "unread_total": unread_total(&locked.store),
        "results": results,
    });
    save(locked, now).map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
    Ok(body)
}

pub(crate) async fn changes_notifications(
    State(state): State<PushState>,
    basis: Option<Extension<AccessBasis>>,
    request: Request,
) -> Response {
    if let Err(response) = admit(basis) {
        return *response;
    }
    let generation = match query_value(&request, "generation") {
        Some(generation) if !generation.is_empty() => generation,
        _ => {
            return fail(
                "request_invalid",
                "generation is invalid",
                StatusCode::BAD_REQUEST,
            );
        }
    };
    let since = match query_value(&request, "since") {
        None => 0,
        Some(value) => match value.parse::<u64>() {
            Ok(since) => since,
            Err(_) => {
                return fail(
                    "request_invalid",
                    "since is invalid",
                    StatusCode::BAD_REQUEST,
                );
            }
        },
    };
    let wait = match query_value(&request, "wait") {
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
    let journal = state.journal_root.clone();
    let slot = slot_for(&journal);
    let mut remaining = Duration::from_secs(wait);
    let mut live_after: Option<u64> = None;
    loop {
        let mut waiter = Box::pin(slot.notify.clone().notified_owned());
        let primed = std::future::poll_fn(|cx| match waiter.as_mut().poll(cx) {
            Poll::Ready(()) => Poll::Ready(true),
            Poll::Pending => Poll::Ready(false),
        })
        .await;
        if primed {
            continue;
        }
        let stamp = slot.stamp.load(Ordering::SeqCst);
        let journal_for_read = journal.clone();
        let generation_for_read = generation.clone();
        let live = live_after;
        let now = OffsetDateTime::now_utc();
        let read = tokio::task::spawn_blocking(move || {
            let mut locked = lock_history(&journal_for_read)?;
            let dirty = retain(&mut locked.store, now);
            let view = change_view(&locked.store, since, &generation_for_read, live);
            if dirty {
                save(locked, now)?;
            }
            Ok::<ChangeView, ()>(view)
        })
        .await;
        let view = match read {
            Ok(Ok(view)) => view,
            _ => {
                return fail(
                    "notifications_unavailable",
                    "notifications are unavailable",
                    StatusCode::SERVICE_UNAVAILABLE,
                );
            }
        };
        if slot.stamp.load(Ordering::SeqCst) != stamp {
            continue;
        }
        let decisive = view.reset || !view.items.is_empty() || remaining.is_zero();
        if decisive {
            return ok_json(change_body(&view));
        }
        #[cfg(test)]
        slot.parked.fetch_add(1, Ordering::SeqCst);
        let parked_revision = view.revision;
        let started = std::time::Instant::now();
        let sleep = tokio::time::sleep(remaining);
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

#[cfg(test)]
#[path = "history_tests.rs"]
mod tests;

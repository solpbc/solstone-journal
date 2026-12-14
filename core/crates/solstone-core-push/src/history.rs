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
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use solstone_core_convey_http::envelope::error_envelope;
use solstone_core_convey_http::gate::require_access;
use solstone_core_convey_http::identity::AccessBasis;
use solstone_core_convey_http::window_catalog::{ENGLISH, strings, text};
use solstone_core_journal_io::{FileLock, JsonWriteOptions, LockOptions, hold_lock, write_json};
use solstone_core_sol_link::ledger::{AuthorizedClientsRead, ClientEntry, read_authorized_clients};
use solstone_core_sol_link::read_descriptions;
use time::OffsetDateTime;

use crate::envelope::{format_notification_at, parse_notification_at};
use crate::owner_notice::{self, NoticeText};
use crate::router::PushState;

const OWNER_ONLY_MODE: u32 = 0o600;
const STORE_VERSION: u32 = 1;
const PROTOCOL_VERSION: u32 = 1;
const CHANGE_CAP: usize = 32;
const OPERATION_CAP: usize = 256;
const BODY_LIMIT: usize = 64 * 1024;
const DEVICE_BODY_LIMIT: usize = 4096;
const DEVICE_EPISODE_PREFIX: &str = "device:";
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
struct PendingDelivery {
    id: String,
    generation: String,
    hashes: Vec<String>,
    starts: u8,
    recorded: bool,
    due: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    occurrence_end: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    week: Option<String>,
    /// Phone open when it differs from the history target. Absent keeps the target.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    open: Option<String>,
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
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pending: Vec<PendingDelivery>,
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
            pending: Vec::new(),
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

pub(crate) fn valid_hex_id(value: &str) -> bool {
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
    write_store(locked)?;
    // History is already durable. A fact the row no longer names is not a
    // second copy of the label. A failed drop leaves the fact until the next save.
    gc_access_facts(locked);
    Ok(())
}

fn access_occurrence(target: Option<&str>) -> Option<String> {
    let target = target?;
    let occurrence = target
        .strip_prefix("/app/network?highlight=")
        .or_else(|| target.strip_prefix("/app/agents?highlight="))?;
    if occurrence.len() == 32
        && occurrence
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
    {
        Some(occurrence.to_owned())
    } else {
        None
    }
}

fn gc_access_facts(locked: &Locked) {
    let live: Vec<String> = locked
        .store
        .items
        .iter()
        .filter_map(|item| access_occurrence(item.target.as_deref()))
        .collect();
    let _ = solstone_core_journal_io::access_facts::drop_published_absent(&locked.journal, &live);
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
        retire_device_episodes(store, id);
        note(store, id, "cancel", false);
        drop_pending(store, id);
    }
    true
}

fn retire_device_episodes(store: &mut Store, id: &str) {
    let keys: Vec<String> = store
        .episodes
        .iter()
        .filter(|(key, value)| key.starts_with(DEVICE_EPISODE_PREFIX) && value.as_str() == id)
        .map(|(key, _)| key.clone())
        .collect();
    for key in keys {
        store.episodes.remove(&key);
        remember_operation(store, &key);
    }
}

fn drop_pending(store: &mut Store, id: &str) {
    store.pending.retain(|pending| pending.id != id);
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
    Fresh { id: String },
    Duplicate,
    Unavailable,
}

fn history_target(text: &NoticeText) -> Option<String> {
    match text.history_target.as_deref() {
        Some(path) if !path.is_empty() => Some(path.to_owned()),
        _ => text.open.clone(),
    }
}

/// The sealed phone path, stored only when the history target is a different
/// access page. Weeks and older rows leave this absent.
fn sealed_phone_open(text: &NoticeText) -> Option<String> {
    let open = text.open.as_deref()?;
    if open != "/app/network" && open != "/app/agents" {
        return None;
    }
    let history = text.history_target.as_deref().unwrap_or("");
    if history.is_empty() || history == open {
        return None;
    }
    Some(open.to_owned())
}

#[derive(Clone)]
pub(crate) struct DeliveryPlan {
    pub hashes: Vec<String>,
    pub due: String,
    pub occurrence_end: Option<String>,
    pub week: Option<String>,
}

pub(crate) fn remember_raise(
    journal: &Path,
    key: &str,
    text: &NoticeText,
    now: OffsetDateTime,
    plan: Option<DeliveryPlan>,
) -> RaiseMemory {
    let Ok(mut locked) = lock_history(journal) else {
        return RaiseMemory::Unavailable;
    };
    if locked.store.episodes.contains_key(key) {
        let _ = owner_notice::activate_episode(journal, key, now);
        return RaiseMemory::Duplicate;
    }
    match owner_notice::episode_contains(journal, key, false) {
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
            target: history_target(text),
            state: if text.record_as_event {
                "event".to_owned()
            } else {
                "active".to_owned()
            },
            read: false,
            viewed_at: None,
            revision: 1,
            attention_revision: 1,
            resolved_at: None,
        },
        true,
    );
    locked.store.episodes.insert(key.to_owned(), id.clone());
    if let Some(plan) = plan {
        let mut pending = pending_from(id.clone(), &locked.store.generation, plan);
        pending.open = sealed_phone_open(text);
        locked.store.pending.push(pending);
    }
    if persist(&mut locked, now).is_err() {
        return RaiseMemory::Unavailable;
    }
    // The history row is durable and this lock is still held. Updating the
    // episode file before the release means a clear cannot put the key back
    // after the row has been removed. A failed episode write still leaves the
    // row, so a later raise does not push again.
    let _ = owner_notice::activate_episode(journal, key, now);
    finish(locked);
    RaiseMemory::Fresh { id }
}

fn pending_from(id: String, generation: &str, plan: DeliveryPlan) -> PendingDelivery {
    PendingDelivery {
        id,
        generation: generation.to_owned(),
        hashes: plan.hashes,
        starts: 0,
        recorded: false,
        due: plan.due,
        occurrence_end: plan.occurrence_end,
        week: plan.week,
        open: None,
    }
}

pub(crate) struct ClearMemory {
    pub recovery: Option<NoticeText>,
    pub recovery_id: Option<String>,
    pub happened: bool,
    pub unavailable: bool,
}

pub(crate) fn remember_clear(
    journal: &Path,
    key: &str,
    text: Option<&NoticeText>,
    now: OffsetDateTime,
    plan: Option<DeliveryPlan>,
    strict: bool,
) -> ClearMemory {
    let unavailable = ClearMemory {
        recovery: None,
        recovery_id: None,
        happened: false,
        unavailable: true,
    };
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    if strict && crate::store::check_cleanup_entry(&history_path(journal), false).is_err() {
        return unavailable;
    }
    let Ok(mut locked) = lock_history(journal) else {
        return unavailable;
    };
    let episode_active = match owner_notice::episode_contains(journal, key, strict) {
        Some(active) => active,
        None => return unavailable,
    };
    let had_row = locked.store.episodes.contains_key(key);
    if !episode_active && !had_row {
        return ClearMemory {
            recovery: None,
            recovery_id: None,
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
        drop_pending(&mut locked.store, &id);
    }
    let recovery_id_kept = recovery_id.clone();
    let recovery = if let (Some(text), Some(id)) = (text, recovery_id) {
        if let Some(plan) = plan {
            locked
                .store
                .pending
                .push(pending_from(id.clone(), &locked.store.generation, plan));
        }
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
        match owner_notice::deactivate_episode(journal, key, strict) {
            Some(since) => since,
            None => return unavailable,
        }
    } else {
        None
    };
    if persist(&mut locked, now).is_err() {
        if let Some(since) = removed_since.as_deref() {
            let _ = owner_notice::restore_episode(journal, key, since, strict);
        }
        return unavailable;
    }
    let recovery_id = recovery.as_ref().and(recovery_id_kept);
    finish(locked);
    ClearMemory {
        recovery,
        recovery_id,
        happened: true,
        unavailable: false,
    }
}

const DESCRIBE_EPISODE_PREFIX: &str = "observe.describe:";

/// One screen-description waiting episode, captured before a describe run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DescribeEpisode {
    pub(crate) key: String,
    pub(crate) id: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuietMemory {
    Fresh,
    Duplicate,
    Unavailable,
}

/// Record one owner-fix screen-description cause without phone delivery.
///
/// Dedup is the history episode map only. A duplicate leaves the file alone.
/// The caller still shows the in-dashboard card.
pub fn remember_quiet(
    journal: &Path,
    key: &str,
    title: &str,
    body: &str,
    target: &str,
) -> QuietMemory {
    let now = OffsetDateTime::now_utc();
    let Ok(mut locked) = lock_history(journal) else {
        return QuietMemory::Unavailable;
    };
    if locked.store.episodes.contains_key(key) {
        return QuietMemory::Duplicate;
    }
    let Ok(id) = random_hex() else {
        return QuietMemory::Unavailable;
    };
    let _ = retain(&mut locked.store, now);
    push_item(
        &mut locked.store,
        Item {
            id: id.clone(),
            kind: owner_notice::kind_for(key).to_owned(),
            title: title.to_owned(),
            body: body.to_owned(),
            created_at: format_notification_at(now),
            target: Some(target.to_owned()),
            state: "active".to_owned(),
            read: false,
            viewed_at: None,
            revision: 1,
            attention_revision: 1,
            resolved_at: None,
        },
        false,
    );
    locked.store.episodes.insert(key.to_owned(), id);
    if persist(&mut locked, now).is_err() {
        return QuietMemory::Unavailable;
    }
    finish(locked);
    QuietMemory::Fresh
}

/// Copy the `observe.describe:` episodes currently in history.
///
/// A missing file yields an empty list and is not created. An unreadable file
/// is returned as an error and left byte for byte.
#[allow(clippy::result_unit_err)]
pub fn current_describe_episodes(journal: &Path) -> Result<Vec<DescribeEpisode>, ()> {
    if !history_path(journal).exists() {
        return Ok(Vec::new());
    }
    let locked = lock_history(journal)?;
    Ok(locked
        .store
        .episodes
        .iter()
        .filter(|(key, _)| key.starts_with(DESCRIBE_EPISODE_PREFIX))
        .map(|(key, id)| DescribeEpisode {
            key: key.clone(),
            id: id.clone(),
        })
        .collect())
}

/// Withdraw the snapshotted screen-description episodes that are still current.
///
/// An empty snapshot does not create or rewrite the history file. A key that
/// now points at a different id is left alone. The item's words, read flag,
/// and view time stay as they were. Returns `true` when at least one active
/// notice was withdrawn.
#[allow(clippy::result_unit_err)]
pub fn withdraw_describe_episodes(
    journal: &Path,
    episodes: &[DescribeEpisode],
) -> Result<bool, ()> {
    if episodes.is_empty() {
        return Ok(false);
    }
    let now = OffsetDateTime::now_utc();
    let mut locked = lock_history(journal)?;
    let mut dirty = false;
    let mut retained = false;
    let mut withdrew = false;
    for episode in episodes {
        if !episode.key.starts_with(DESCRIBE_EPISODE_PREFIX) {
            continue;
        }
        let Some(current) = locked.store.episodes.get(&episode.key).cloned() else {
            continue;
        };
        if current != episode.id {
            continue;
        }
        if !dirty {
            retained = retain(&mut locked.store, now);
        }
        let withdrawn = locked
            .store
            .items
            .iter_mut()
            .find(|item| item.id == episode.id && item.state == "active")
            .map(|item| {
                item.state = "withdrawn".to_owned();
                item.resolved_at = Some(format_notification_at(now));
                item.revision = item.revision.saturating_add(1);
                item.id.clone()
            });
        if let Some(id) = withdrawn {
            note(&mut locked.store, &id, "cancel", false);
            withdrew = true;
        }
        locked.store.episodes.remove(&episode.key);
        dirty = true;
    }
    if !dirty {
        return Ok(false);
    }
    persist(&mut locked, now)?;
    if withdrew || retained {
        finish(locked);
    }
    Ok(withdrew)
}

/// Remember one weekly announcement. `alert` is stored on the inserted change.
/// An episode that already exists is left as it is, including its read state.
/// `Err` leaves the caller free to retry later and means nothing was handed
/// to the transport.
pub(crate) fn ensure_weekly(
    journal: &Path,
    day: &str,
    now: OffsetDateTime,
    alert: bool,
) -> Result<String, ()> {
    let mut locked = lock_history(journal)?;
    let dirty = retain(&mut locked.store, now);
    let key = format!("weekly:{day}");
    if let Some(id) = locked.store.episodes.get(&key).cloned() {
        if dirty {
            save(locked, now)?;
        }
        return Ok(id);
    }
    let id = if let Some(id) = locked
        .store
        .pending
        .iter()
        .find(|pending| pending.week.as_deref() == Some(day))
        .map(|pending| pending.id.clone())
    {
        id
    } else {
        random_hex()?
    };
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
        alert,
    );
    locked.store.episodes.insert(key, id.clone());
    save(locked, now)?;
    Ok(id)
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

pub(crate) struct OccurrenceClaim {
    key: String,
}

pub(crate) fn try_claim_occurrence(journal: &Path, id: &str) -> Option<OccurrenceClaim> {
    let key = format!("{}|occurrence:{id}", journal.display());
    let mut claims = claims().lock().unwrap_or_else(|err| err.into_inner());
    if claims.insert(key.clone()) {
        Some(OccurrenceClaim { key })
    } else {
        None
    }
}

impl Drop for OccurrenceClaim {
    fn drop(&mut self) {
        let mut claims = claims().lock().unwrap_or_else(|err| err.into_inner());
        claims.remove(&self.key);
    }
}

pub(crate) enum Handoff {
    Send { hashes: Vec<String>, starts: u8 },
    Wait,
    Stop,
}

pub(crate) enum Settled {
    Done,
    Busy,
    Retry { due: String, hashes: Vec<String> },
}

pub(crate) fn stage_weekly(
    journal: &Path,
    week: &str,
    hashes: Vec<String>,
    due: &str,
    now: OffsetDateTime,
) -> Result<(), ()> {
    let mut locked = lock_history(journal)?;
    if locked
        .store
        .pending
        .iter()
        .any(|pending| pending.week.as_deref() == Some(week))
        || locked
            .store
            .episodes
            .contains_key(&format!("weekly:{week}"))
    {
        return Ok(());
    }
    let id = random_hex()?;
    locked.store.pending.push(PendingDelivery {
        id,
        generation: locked.store.generation.clone(),
        hashes,
        starts: 0,
        recorded: false,
        due: due.to_owned(),
        occurrence_end: None,
        week: Some(week.to_owned()),
        open: None,
    });
    save(locked, now)
}

pub(crate) fn begin_send(journal: &Path, id: &str, now: OffsetDateTime) -> Handoff {
    let Ok(mut locked) = lock_history(journal) else {
        return Handoff::Stop;
    };
    sweep(&mut locked.store, now);
    let Some(index) = locked
        .store
        .pending
        .iter()
        .position(|pending| pending.id == id)
    else {
        let _ = save(locked, now);
        return Handoff::Stop;
    };
    if !pending_ready(&locked.store, index, now) {
        let terminal = send_instant(&locked.store, index, now).is_none();
        if terminal {
            locked.store.pending.remove(index);
        }
        let _ = save(locked, now);
        return if terminal {
            Handoff::Stop
        } else {
            Handoff::Wait
        };
    }
    locked.store.pending[index].starts = locked.store.pending[index].starts.saturating_add(1);
    let hashes = locked.store.pending[index].hashes.clone();
    let starts = locked.store.pending[index].starts;
    if save(locked, now).is_err() {
        return Handoff::Stop;
    }
    Handoff::Send { hashes, starts }
}

pub(crate) fn still_pending(journal: &Path, id: &str, now: OffsetDateTime) -> bool {
    let Ok(locked) = lock_history(journal) else {
        return false;
    };
    let Some(index) = locked
        .store
        .pending
        .iter()
        .position(|pending| pending.id == id)
    else {
        return false;
    };
    // The attempt was committed by `begin_send`, which already moved `starts`.
    // A later poll uses `send_instant` to decide whether another attempt may
    // start. This recheck only asks whether the committed one is still eligible.
    let generation_ok = locked.store.pending[index].generation == locked.store.generation;
    generation_ok && item_allows_send(&locked.store, index, now)
}

pub(crate) fn cancel_send(journal: &Path, id: &str, now: OffsetDateTime) {
    let Ok(mut locked) = lock_history(journal) else {
        return;
    };
    drop_pending(&mut locked.store, id);
    let _ = save(locked, now);
}

pub(crate) fn finish_send(
    journal: &Path,
    id: &str,
    starts: u8,
    transient: Vec<String>,
    next_due: Option<String>,
    now: OffsetDateTime,
) -> Settled {
    let Ok(mut locked) = lock_history(journal) else {
        return Settled::Done;
    };
    let mut scheduled = None;
    if starts == 1
        && !transient.is_empty()
        && let Some(due) = next_due
        && let Some(index) = locked
            .store
            .pending
            .iter()
            .position(|pending| pending.id == id)
    {
        {
            let pending = &mut locked.store.pending[index];
            pending.hashes = transient.clone();
            pending.recorded = true;
            pending.due = due.clone();
        }
        // A due that is already outside its window is not a wake.
        if send_instant(&locked.store, index, now).is_some() {
            scheduled = Some(due);
        }
    }
    if let Some(due) = scheduled {
        let _ = save(locked, now);
        return Settled::Retry {
            due,
            hashes: transient,
        };
    }
    drop_pending(&mut locked.store, id);
    let _ = save(locked, now);
    Settled::Done
}

pub(crate) fn earliest_owner_due(journal: &Path, now: OffsetDateTime) -> Option<OffsetDateTime> {
    let Ok(mut locked) = lock_history(journal) else {
        return None;
    };
    let removed = sweep(&mut locked.store, now);
    let mut earliest = None;
    for index in 0..locked.store.pending.len() {
        if locked.store.pending[index].week.is_some() {
            continue;
        }
        let Some(instant) = send_instant(&locked.store, index, now) else {
            continue;
        };
        earliest = Some(match earliest {
            Some(current) if current < instant => current,
            _ => instant,
        });
    }
    if removed {
        let _ = save(locked, now);
    }
    earliest
}

pub(crate) fn due_owner_ids(journal: &Path, now: OffsetDateTime) -> Vec<String> {
    let Ok(locked) = lock_history(journal) else {
        return Vec::new();
    };
    let mut ids = Vec::new();
    for index in 0..locked.store.pending.len() {
        if locked.store.pending[index].week.is_some() {
            continue;
        }
        if pending_ready(&locked.store, index, now) {
            ids.push(locked.store.pending[index].id.clone());
        }
    }
    ids
}

pub(crate) struct NoticeCopy {
    pub kind: String,
    pub title: String,
    pub body: String,
    pub target: Option<String>,
}

pub(crate) fn notice_copy(journal: &Path, id: &str) -> Option<NoticeCopy> {
    let locked = lock_history(journal).ok()?;
    let item = locked.store.items.iter().find(|item| item.id == id)?;
    let phone = locked
        .store
        .pending
        .iter()
        .find(|pending| pending.id == id)
        .and_then(|pending| pending.open.as_deref())
        .filter(|open| *open == "/app/network" || *open == "/app/agents")
        .map(str::to_owned);
    Some(NoticeCopy {
        kind: item.kind.clone(),
        title: item.title.clone(),
        body: item.body.clone(),
        target: phone.or_else(|| item.target.clone()),
    })
}

/// Whether a history row still points at this exact target.
pub fn has_target(journal: &Path, target: &str) -> bool {
    let Ok(locked) = lock_history(journal) else {
        return false;
    };
    locked
        .store
        .items
        .iter()
        .any(|item| item.target.as_deref() == Some(target))
}

/// What one poll of a week may do, from a single read of the history file.
/// The same answer is what `next_due` waits for.
pub(crate) enum WeekChoice {
    /// The history file cannot be parsed. Leave it, and leave the week file.
    Unreadable,
    /// A scheduled attempt is not due yet. Do not send and do not erase it.
    Wait(OffsetDateTime),
    /// Send the stored attempt. The string is the pending id.
    Send(String),
    /// No send. Drop this pending id when it is `Some`, record the week once, and finish.
    Close(Option<String>),
}

pub(crate) fn week_choice(journal: &Path, week: &str, now: OffsetDateTime) -> WeekChoice {
    let Ok(locked) = lock_history(journal) else {
        return WeekChoice::Unreadable;
    };
    let Some(index) = locked
        .store
        .pending
        .iter()
        .position(|pending| pending.week.as_deref() == Some(week))
    else {
        return WeekChoice::Close(None);
    };
    let id = locked.store.pending[index].id.clone();
    match send_instant(&locked.store, index, now) {
        Some(instant) if now < instant => WeekChoice::Wait(instant),
        Some(_) => WeekChoice::Send(id),
        None => WeekChoice::Close(Some(id)),
    }
}

pub(crate) fn sweep_owner_pending(journal: &Path, now: OffsetDateTime) {
    let Ok(mut locked) = lock_history(journal) else {
        return;
    };
    if sweep(&mut locked.store, now) {
        let _ = save(locked, now);
    }
}

fn sweep(store: &mut Store, now: OffsetDateTime) -> bool {
    let mut keep = Vec::with_capacity(store.pending.len());
    for index in 0..store.pending.len() {
        // A weekly snapshot stays until that week's poll. Dropping it here would
        // make the week look like a first send and choose whoever is registered now.
        let weekly = store.pending[index].week.is_some();
        keep.push(weekly || send_instant(store, index, now).is_some());
    }
    let before = store.pending.len();
    let mut index = 0;
    store.pending.retain(|_| {
        let sendable = keep[index];
        index += 1;
        sendable
    });
    store.pending.len() != before
}

fn pending_ready(store: &Store, index: usize, now: OffsetDateTime) -> bool {
    send_instant(store, index, now).is_some_and(|instant| now >= instant)
        && item_allows_send(store, index, now)
}

fn item_allows_send(store: &Store, index: usize, now: OffsetDateTime) -> bool {
    let (id, pre_item) = match store.pending.get(index) {
        Some(pending) => (pending.id.clone(), pending.week.is_some()),
        None => return false,
    };
    match store.items.iter().find(|item| item.id == id) {
        Some(item) => {
            !item.read
                && !matches!(item.state.as_str(), "withdrawn" | "resolved")
                && !expired(item, now)
        }
        None => pre_item,
    }
}

fn send_instant(store: &Store, index: usize, now: OffsetDateTime) -> Option<OffsetDateTime> {
    let (generation_ok, starts, recorded, due_text, occurrence_end) = {
        let pending = store.pending.get(index)?;
        (
            pending.generation == store.generation,
            pending.starts,
            pending.recorded,
            pending.due.clone(),
            pending.occurrence_end.clone(),
        )
    };
    if !generation_ok || starts >= 2 || !item_allows_send(store, index, now) {
        return None;
    }
    let due = crate::envelope::parse_notification_at(&due_text)?;
    match (starts, recorded) {
        // An owner occurrence that was never handed off still ends at its hour.
        // A weekly snapshot has no hour, so a due from yesterday can still send.
        (0, _) => match occurrence_end
            .as_deref()
            .and_then(crate::envelope::parse_notification_at)
        {
            Some(end) if now < end => Some(due),
            Some(_) => None,
            None => Some(due),
        },
        (1, false) => match occurrence_end
            .as_deref()
            .and_then(crate::envelope::parse_notification_at)
        {
            Some(end) if now < end => Some(due.min(now)),
            Some(_) => None,
            None => Some(due.min(now)),
        },
        (1, true) => {
            let end = retry_window_end(occurrence_end.as_deref(), due)?;
            if due >= end || now >= end {
                None
            } else {
                Some(due)
            }
        }
        _ => None,
    }
}

fn retry_window_end(occurrence_end: Option<&str>, due: OffsetDateTime) -> Option<OffsetDateTime> {
    let slot = if occurrence_end.is_some() {
        time::Duration::minutes(5)
    } else {
        time::Duration::hours(1)
    };
    let slot_end = due.checked_add(slot)?;
    match occurrence_end.and_then(crate::envelope::parse_notification_at) {
        Some(occurrence_end) => Some(slot_end.min(occurrence_end)),
        None => Some(slot_end),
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

#[cfg(test)]
pub(crate) fn testing_insert_quiet(journal: &Path, row: TestingRow<'_>) -> String {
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
    persist(&mut locked, now).expect("save");
    drop(locked);
    id
}

#[cfg(test)]
pub(crate) fn testing_notify(journal: &Path) {
    let locked = lock_history(journal).expect("history");
    let generation = locked.store.generation.clone();
    let revision = locked.store.revision;
    drop(locked);
    publish(journal, &generation, revision);
}

#[cfg(test)]
pub(crate) fn testing_set_generation(journal: &Path, generation: &str) {
    let mut locked = lock_history(journal).expect("history");
    locked.store.generation = generation.to_owned();
    locked.store.revision = 0;
    locked.store.changes_floor = 0;
    locked.store.changes.clear();
    let now = OffsetDateTime::now_utc();
    save(locked, now).expect("save");
}

#[cfg(test)]
pub(crate) struct TestPending {
    pub hashes: Vec<String>,
    pub starts: u8,
    pub recorded: bool,
    pub due: String,
    pub occurrence_end: Option<String>,
    pub week: Option<String>,
}

#[cfg(test)]
pub(crate) fn testing_push_pending(
    journal: &Path,
    id: &str,
    pending: TestPending,
    now: OffsetDateTime,
) {
    let mut locked = lock_history(journal).expect("history");
    let generation = locked.store.generation.clone();
    locked.store.pending.push(PendingDelivery {
        id: id.to_owned(),
        generation,
        hashes: pending.hashes,
        starts: pending.starts,
        recorded: pending.recorded,
        due: pending.due,
        occurrence_end: pending.occurrence_end,
        week: pending.week,
        open: None,
    });
    save(locked, now).expect("save");
}

#[cfg(test)]
fn testing_write(journal: &Path, id: &str, op: WriteOp, now: OffsetDateTime) -> bool {
    let Ok(mut locked) = lock_history(journal) else {
        return false;
    };
    let Some(item) = locked.store.items.iter().find(|item| item.id == id) else {
        return false;
    };
    let Ok(operation_id) = random_hex() else {
        return false;
    };
    let write = WriteRequest {
        id: id.to_owned(),
        operation_id,
        revision: item.revision,
        attention_revision: item.attention_revision,
        op,
    };
    let result = apply_write(&mut locked.store, &write, now);
    let _ = save(locked, now);
    matches!(result, WriteResult::Current)
}

#[cfg(test)]
pub(crate) fn testing_mark_read(journal: &Path, id: &str, now: OffsetDateTime) -> bool {
    testing_write(journal, id, WriteOp::Read { read: true }, now)
}

#[cfg(test)]
pub(crate) fn testing_mark_unread(journal: &Path, id: &str, now: OffsetDateTime) -> bool {
    testing_write(journal, id, WriteOp::Read { read: false }, now)
}

#[cfg(test)]
pub(crate) fn testing_delete(journal: &Path, id: &str, now: OffsetDateTime) -> bool {
    testing_write(journal, id, WriteOp::Delete, now)
}

#[cfg(test)]
pub(crate) fn testing_set_state(journal: &Path, id: &str, state: &str, now: OffsetDateTime) {
    let Ok(mut locked) = lock_history(journal) else {
        return;
    };
    if let Some(item) = locked.store.items.iter_mut().find(|item| item.id == id) {
        item.state = state.to_owned();
        if matches!(state, "resolved" | "withdrawn") {
            item.resolved_at = Some(format_notification_at(now));
        }
    }
    let _ = save(locked, now);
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
                    note(store, &id, op, false);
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
                let became_read = read;
                item.read = read;
                item.attention_revision = item.attention_revision.saturating_add(1);
                let id = item.id.clone();
                let op = if became_read { "cancel" } else { "upsert" };
                note(store, &id, op, false);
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
            retire_device_episodes(store, &id);
            note(store, &id, "cancel", false);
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
    // A cursor past this file is a different history, such as a restore that
    // replaced a longer log. An empty non-reset feed would look caught up.
    if generation != store.generation || since < store.changes_floor || since > store.revision {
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

fn observe(slot: &Slot) -> (String, u64, u64) {
    // generation, revision, and stamp are written in that order. Re-read the
    // stamp so a commit between the loads cannot pair an older revision with
    // a newer stamp.
    loop {
        let stamp = slot.stamp.load(Ordering::SeqCst);
        let generation = slot
            .generation
            .lock()
            .unwrap_or_else(|err| err.into_inner())
            .clone();
        let revision = slot.revision.load(Ordering::SeqCst);
        if slot.stamp.load(Ordering::SeqCst) == stamp {
            return (generation, revision, stamp);
        }
    }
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
    type Output = (String, u64, u64);

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = self.get_mut();
        loop {
            match &mut this.phase {
                WaitPhase::Register => {
                    let waiter = Box::pin(this.slot.notify.clone().notified_owned());
                    if this.slot.stamp.load(Ordering::SeqCst) != this.stamp {
                        return Poll::Ready(observe(&this.slot));
                    }
                    this.phase = WaitPhase::Armed {
                        waiter,
                        listening: false,
                    };
                }
                WaitPhase::Armed { waiter, listening } => match waiter.as_mut().poll(cx) {
                    Poll::Pending => {
                        if this.slot.stamp.load(Ordering::SeqCst) != this.stamp {
                            return Poll::Ready(observe(&this.slot));
                        }
                        if !*listening {
                            this.slot.listeners.fetch_add(1, Ordering::SeqCst);
                            *listening = true;
                        }
                        return Poll::Pending;
                    }
                    Poll::Ready(()) => {
                        if this.slot.stamp.load(Ordering::SeqCst) != this.stamp {
                            return Poll::Ready(observe(&this.slot));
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

/// Wait for a commit strictly after `stamp`.
///
/// The next stream wait passes the stamp returned with the event it just
/// delivered. Loading the live stamp instead would adopt a commit that landed
/// in between and never surface it.
pub fn notifications_changed_after(journal: &Path, stamp: u64) -> NotificationChanged {
    NotificationChanged {
        slot: slot_for(journal),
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
        let transport = Arc::clone(&state.transport);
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
        Ok(Ok(id)) => ok_json(json!({"v": 1, "id": id, "requested": true})),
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
    if !crate::router::push_stores_readable(journal) {
        return PairedTest::Unavailable;
    }
    if !crate::pause::paired_registration_allowed(journal, fingerprint) {
        return PairedTest::Conflict;
    }
    let id = match insert_test_row(
        journal,
        crate::router::TEST_ALERT_TITLE,
        crate::router::TEST_ALERT_BODY,
        now,
    ) {
        Ok(id) => id,
        Err(()) => return PairedTest::Unavailable,
    };
    let notification = crate::envelope::Notification {
        at: now,
        kind: "test".to_owned(),
        title: crate::router::TEST_ALERT_TITLE.to_owned(),
        body: crate::router::TEST_ALERT_BODY.to_owned(),
        open: crate::sealed_open_for_occurrence(&id, None),
    };
    let outcome = crate::router::deliver_one_registration(
        journal,
        portal,
        now,
        &notification,
        transport,
        fingerprint,
    );
    let sent = matches!(
        outcome,
        crate::router::DeliveryOutcome::Delivered(items)
            if matches!(items.as_slice(), [item] if item.item.outcome == "sent")
    );
    if sent {
        PairedTest::Sent(id)
    } else {
        PairedTest::Conflict
    }
}

fn insert_test_row(
    journal: &Path,
    title: &str,
    body: &str,
    now: OffsetDateTime,
) -> Result<String, ()> {
    let mut locked = lock_history(journal)?;
    let id = random_hex()?;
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
    );
    save(locked, now)?;
    Ok(id)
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

fn parse_device_notice(bytes: &[u8]) -> Result<ValidDeviceNotice, Box<Response>> {
    let invalid = |message: &str| rejected("request_invalid", message, StatusCode::BAD_REQUEST);
    let body: DeviceNoticeBody =
        serde_json::from_slice(bytes).map_err(|_| invalid("request body is invalid"))?;
    if !valid_hex_id(&body.event_id) {
        return Err(invalid("event_id is invalid"));
    }
    let at_dt = parse_strict_utc_second(&body.at).ok_or_else(|| invalid("at is invalid"))?;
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

fn device_episode_key(cid: &str, event_id: &str) -> String {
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
            remember_operation(&mut locked.store, &key);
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
            note(&mut locked.store, &existing_id, "cancel", false);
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

    if locked.store.operations.iter().any(|seen| seen == &key) {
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
    push_item(&mut locked.store, item, false);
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
    let parsed = match parse_device_notice(&bytes) {
        Ok(parsed) => parsed,
        Err(response) => return *response,
    };
    let journal = state.journal_root.clone();
    let now = OffsetDateTime::now_utc();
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
    request: Request,
) -> Response {
    let caller_cid = match basis.as_ref().map(|Extension(value)| value) {
        Some(AccessBasis::LinkedDevice { cid, .. }) => Some(cid.as_str().to_owned()),
        _ => None,
    };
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
        if slot.stamp.load(Ordering::SeqCst) != stamp {
            continue;
        }
        let decisive = view.reset || !view.items.is_empty() || remaining.is_zero();
        if decisive {
            if !view.items.is_empty() {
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

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Private owner notification history.
//!
//! The history file is written before a push is attempted. The history lock is
//! never held across a network call, and it is never acquired while the weekly
//! lock is held. Read paths never create directories, lock files, or rewrite
//! history on disk. A file that cannot be parsed is left in place.

mod episodes;
mod routes;
mod slot;

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use ring::rand::{SecureRandom, SystemRandom};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use solstone_core_journal_io::{FileLock, JsonWriteOptions, LockOptions, hold_lock, write_json};
use time::OffsetDateTime;

use crate::envelope::format_notification_at;

pub use episodes::{
    DescribeEpisode, QuietMemory, current_describe_episodes, remember_quiet,
    withdraw_describe_episodes,
};
pub(crate) use episodes::{
    RaiseMemory, WeeklyEnsure, ensure_weekly, remember_clear, remember_raise,
    update_active_episode_target,
};
#[cfg(test)]
use routes::{WriteOp, WriteRequest, WriteResult, apply_write};
pub(crate) use routes::{
    changes_notifications, delete_notification, detail_notification, device_notification,
    list_notifications, read_notification, test_notification, view_notification,
};
pub use slot::{
    notification_listener_count, notifications_changed, notifications_changed_after,
    sync_external_change,
};
pub(crate) use slot::{try_claim_occurrence, try_claim_weekly};

const OWNER_ONLY_MODE: u32 = 0o600;
const STORE_VERSION: u32 = 1;
const PROTOCOL_VERSION: u32 = 1;
const CHANGE_CAP: usize = 32;
const OPERATION_CAP: usize = 256;
const RETIRED_EPISODE_CAP: usize = 512;
const DEVICE_EPISODE_PREFIX: &str = "device:";
const ACCESS_EPISODE_PREFIX: &str = "access:";
const WEEKLY_EPISODE_PREFIX: &str = "weekly:";
const LIVE_ALERT_WINDOW_SECS: i64 = 300;
const FUTURE_SKEW_SECS: i64 = 60;
const DEVICE_FUTURE_MAX_SECS: i64 = 300;

pub(crate) fn history_path(journal: &Path) -> PathBuf {
    journal.join("health/notifications.json")
}

pub(crate) fn notifications_lock_path(journal: &Path) -> PathBuf {
    journal.join("health/notifications.lock")
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub(super) struct Item {
    pub(super) id: String,
    pub(super) kind: String,
    pub(super) title: String,
    pub(super) body: String,
    pub(super) created_at: String,
    pub(super) target: Option<String>,
    pub(super) state: String,
    pub(super) read: bool,
    pub(super) viewed_at: Option<String>,
    pub(super) revision: u64,
    pub(super) attention_revision: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) resolved_at: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub(super) struct Change {
    pub(super) revision: u64,
    pub(super) id: String,
    pub(super) op: String,
    pub(super) alert: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) committed_at: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub(super) struct PendingDelivery {
    pub(super) id: String,
    pub(super) generation: String,
    pub(super) hashes: Vec<String>,
    pub(super) starts: u8,
    pub(super) recorded: bool,
    pub(super) due: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) occurrence_end: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) week: Option<String>,
    /// Phone open when it differs from the history target. Absent keeps the target.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) open: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub(super) struct Store {
    pub(super) version: u32,
    pub(super) generation: String,
    pub(super) revision: u64,
    pub(super) changes_floor: u64,
    pub(super) changes: Vec<Change>,
    pub(super) items: Vec<Item>,
    pub(super) episodes: BTreeMap<String, String>,
    #[serde(default)]
    pub(super) operations: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(super) retired_episodes: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(super) pending: Vec<PendingDelivery>,
}

impl Store {
    fn fresh_with_generation(generation: String) -> Self {
        Self {
            version: STORE_VERSION,
            generation,
            revision: 0,
            changes_floor: 0,
            changes: Vec::new(),
            items: Vec::new(),
            episodes: BTreeMap::new(),
            operations: Vec::new(),
            retired_episodes: Vec::new(),
            pending: Vec::new(),
        }
    }
}

pub(crate) fn random_hex() -> Result<String, ()> {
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

/// Validate a 32-character lowercase hexadecimal identifier.
pub fn valid_hex_id(value: &str) -> bool {
    value.len() == 32
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

pub(super) struct ReadStore {
    pub(super) store: Store,
    pub(super) existed: bool,
}

/// Read the history store without taking any lock or writing to disk.
/// Safe against partial reads because all writers commit via atomic `write_json`.
pub(super) fn read_history(journal: &Path) -> Result<ReadStore, ()> {
    let path = history_path(journal);
    match fs::read(&path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(ReadStore {
            store: Store::fresh_with_generation(slot::missing_generation_for(journal)?),
            existed: false,
        }),
        Err(_) => Err(()),
        Ok(bytes) if bytes.is_empty() => Err(()),
        Ok(bytes) => {
            let store: Store = serde_json::from_slice(&bytes).map_err(|_| ())?;
            if store.version != STORE_VERSION {
                return Err(());
            }
            slot::clear_missing_generation(journal);
            Ok(ReadStore {
                store,
                existed: true,
            })
        }
    }
}

pub(super) struct Locked {
    _lock: FileLock,
    pub(super) store: Store,
    pub(super) path: PathBuf,
    pub(super) journal: PathBuf,
    pub(super) existed: bool,
    pub(super) initial_generation: String,
    pub(super) initial_revision: u64,
}

pub(super) fn lock_history(journal: &Path) -> Result<Locked, ()> {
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
    let (store, existed) = match fs::read(&path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            let generation = match slot::peek_missing_generation(journal) {
                Some(existing) => existing,
                None => random_hex()?,
            };
            (Store::fresh_with_generation(generation), false)
        }
        Err(_) => return Err(()),
        Ok(bytes) if bytes.is_empty() => return Err(()),
        Ok(bytes) => {
            let store: Store = serde_json::from_slice(&bytes).map_err(|_| ())?;
            if store.version != STORE_VERSION {
                return Err(());
            }
            (store, true)
        }
    };
    let initial_generation = store.generation.clone();
    let initial_revision = store.revision;
    Ok(Locked {
        _lock,
        store,
        path,
        journal: journal.to_path_buf(),
        existed,
        initial_generation,
        initial_revision,
    })
}

pub(crate) struct PauseResumeSample {
    pub(crate) generation: String,
    pub(crate) revision: u64,
    pub(crate) pending_ids: Vec<String>,
}

/// Holds `notifications.lock` across pause-resume sampling and the pause file
/// commit so no alert can commit between sampling the floor and clearing `paused`.
pub(crate) struct PauseResumeGuard {
    _lock: FileLock,
    sample: Option<PauseResumeSample>,
}

impl PauseResumeGuard {
    pub(crate) fn sample(&self) -> Option<&PauseResumeSample> {
        self.sample.as_ref()
    }
}

pub(crate) fn lock_for_pause_resume(journal: &Path) -> Result<PauseResumeGuard, ()> {
    let _ = fs::create_dir_all(journal.join("health"));
    let lock = hold_lock(
        notifications_lock_path(journal),
        LockOptions {
            mode: Some(OWNER_ONLY_MODE),
            ..LockOptions::default()
        },
    )
    .map_err(|_| ())?;
    let path = history_path(journal);
    let sample = match fs::read(&path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(_) => return Err(()),
        Ok(bytes) if bytes.is_empty() => return Err(()),
        Ok(bytes) => {
            let store: Store = serde_json::from_slice(&bytes).map_err(|_| ())?;
            if store.version != STORE_VERSION {
                return Err(());
            }
            let mut pending_ids = Vec::new();
            for pending in &store.pending {
                if !pending_ids.iter().any(|seen| seen == &pending.id) {
                    pending_ids.push(pending.id.clone());
                }
            }
            Some(PauseResumeSample {
                generation: store.generation,
                revision: store.revision,
                pending_ids,
            })
        }
    };
    Ok(PauseResumeGuard {
        _lock: lock,
        sample,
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

pub(super) fn persist(locked: &mut Locked, now: OffsetDateTime) -> Result<(), ()> {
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
    valid_hex_id(occurrence).then(|| occurrence.to_owned())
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

pub(super) fn finish(locked: Locked) {
    // Update SlotState while `notifications.lock` is still held so concurrent
    // writers always publish in exact lock order, then wake waiters unlocked.
    let wake = slot::publish_commit(
        &locked.journal,
        locked.existed,
        &locked.initial_generation,
        locked.initial_revision,
        &locked.store.generation,
        locked.store.revision,
    );
    drop(locked);
    if let Some(notify) = wake {
        notify.notify_waiters();
    }
}

pub(super) fn save(mut locked: Locked, now: OffsetDateTime) -> Result<(), ()> {
    persist(&mut locked, now)?;
    finish(locked);
    Ok(())
}

pub(super) fn note(store: &mut Store, id: &str, op: &str, alert: bool, now: OffsetDateTime) {
    store.revision = store.revision.saturating_add(1);
    store.changes.push(Change {
        revision: store.revision,
        id: id.to_owned(),
        op: op.to_owned(),
        alert,
        committed_at: Some(format_notification_at(now)),
    });
    while store.changes.len() > CHANGE_CAP {
        let dropped = store.changes.remove(0);
        store.changes_floor = dropped.revision;
    }
}

pub(super) fn remember_operation(store: &mut Store, operation_id: &str) {
    store.operations.push(operation_id.to_owned());
    if store.operations.len() > OPERATION_CAP {
        let overflow = store.operations.len() - OPERATION_CAP;
        store.operations.drain(0..overflow);
    }
}

pub(super) fn retire_episode(store: &mut Store, key: &str) {
    if let Some(position) = store.retired_episodes.iter().position(|seen| seen == key) {
        store.retired_episodes.remove(position);
    }
    store.retired_episodes.push(key.to_owned());
    if store.retired_episodes.len() > RETIRED_EPISODE_CAP {
        let overflow = store.retired_episodes.len() - RETIRED_EPISODE_CAP;
        store.retired_episodes.drain(0..overflow);
    }
}

pub(super) fn is_retired(store: &Store, key: &str) -> bool {
    store.retired_episodes.iter().any(|seen| seen == key)
        || (key.starts_with(DEVICE_EPISODE_PREFIX)
            && store.operations.iter().any(|seen| seen == key))
}

fn is_retirable_episode(key: &str) -> bool {
    key.starts_with(DEVICE_EPISODE_PREFIX)
        || key.starts_with(ACCESS_EPISODE_PREFIX)
        || key.starts_with(WEEKLY_EPISODE_PREFIX)
}

pub(super) fn retire_episodes_for_item(store: &mut Store, id: &str) {
    let keys: Vec<String> = store
        .episodes
        .iter()
        .filter(|(key, value)| is_retirable_episode(key) && value.as_str() == id)
        .map(|(key, _)| key.clone())
        .collect();
    for key in keys {
        store.episodes.remove(&key);
        retire_episode(store, &key);
    }
}

pub(super) fn expired(item: &Item, now: OffsetDateTime) -> bool {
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

pub(super) fn retain(store: &mut Store, now: OffsetDateTime) -> bool {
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
        retire_episodes_for_item(store, id);
        note(store, id, "cancel", false, now);
        drop_pending(store, id);
    }
    true
}

pub(super) fn drop_pending(store: &mut Store, id: &str) -> bool {
    let before = store.pending.len();
    store.pending.retain(|pending| pending.id != id);
    store.pending.len() != before
}

pub(super) fn unread_total_at(store: &Store, now: OffsetDateTime) -> u64 {
    store
        .items
        .iter()
        .filter(|item| !expired(item, now) && item.kind != "test" && unread(item))
        .count() as u64
}

/// Whether a notice's cause is gone while its words still ask for the fix. A
/// device's own notice is rewritten when it recovers, so that one is news.
fn settled(item: &Item) -> bool {
    matches!(item.state.as_str(), "resolved" | "withdrawn") && !routes::is_device_kind(&item.kind)
}

/// Whether the owner still has this to read. A settled notice asks nothing of
/// them, so it reads as done whether or not they opened it.
fn unread(item: &Item) -> bool {
    !item.read && !settled(item)
}

pub(super) fn public_item(item: &Item) -> Value {
    json!({
        "id": item.id,
        "kind": item.kind,
        "title": item.title,
        "body": item.body,
        "created_at": item.created_at,
        "target": item.target,
        "state": item.state,
        "read": !unread(item),
        "settled": settled(item),
        "resolved_at": item.resolved_at,
        "viewed_at": item.viewed_at,
        "revision": item.revision,
        "attention_revision": item.attention_revision,
    })
}

pub(super) fn push_item(store: &mut Store, item: Item, alert: bool, now: OffsetDateTime) {
    let id = item.id.clone();
    store.items.push(item);
    note(store, &id, "upsert", alert, now);
}

#[derive(Clone)]
pub(crate) struct DeliveryPlan {
    pub hashes: Vec<String>,
    pub due: String,
    pub occurrence_end: Option<String>,
    pub week: Option<String>,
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
    let key = format!("{WEEKLY_EPISODE_PREFIX}{week}");
    if locked
        .store
        .pending
        .iter()
        .any(|pending| pending.week.as_deref() == Some(week))
        || locked.store.episodes.contains_key(&key)
        || is_retired(&locked.store, &key)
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
    let swept = sweep(&mut locked.store, now);
    let Some(index) = locked
        .store
        .pending
        .iter()
        .position(|pending| pending.id == id)
    else {
        if swept {
            let _ = save(locked, now);
        }
        return Handoff::Stop;
    };
    if !pending_ready(&locked.store, index, now) {
        let terminal = send_instant(&locked.store, index, now).is_none();
        if terminal {
            locked.store.pending.remove(index);
        }
        if swept || terminal {
            let _ = save(locked, now);
        }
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
    let Ok(loaded) = read_history(journal) else {
        return false;
    };
    let Some(index) = loaded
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
    let generation_ok = loaded.store.pending[index].generation == loaded.store.generation;
    generation_ok && item_allows_send(&loaded.store, index, now)
}

pub(crate) fn cancel_send(journal: &Path, id: &str, now: OffsetDateTime) {
    let Ok(mut locked) = lock_history(journal) else {
        return;
    };
    if drop_pending(&mut locked.store, id) {
        let _ = save(locked, now);
    }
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
    if drop_pending(&mut locked.store, id) {
        let _ = save(locked, now);
    }
    Settled::Done
}

pub(crate) fn earliest_owner_due(journal: &Path, now: OffsetDateTime) -> Option<OffsetDateTime> {
    let Ok(loaded) = read_history(journal) else {
        return None;
    };
    if !loaded.existed || loaded.store.pending.is_empty() {
        return None;
    }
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
    let Ok(loaded) = read_history(journal) else {
        return Vec::new();
    };
    let mut ids = Vec::new();
    for index in 0..loaded.store.pending.len() {
        if loaded.store.pending[index].week.is_some() {
            continue;
        }
        if pending_ready(&loaded.store, index, now) {
            ids.push(loaded.store.pending[index].id.clone());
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
    let loaded = read_history(journal).ok()?;
    let item = loaded.store.items.iter().find(|item| item.id == id)?;
    let phone = loaded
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

/// Whether a live (non-expired) history row still points at this exact target.
pub fn has_target(journal: &Path, target: &str) -> bool {
    let Ok(loaded) = read_history(journal) else {
        return false;
    };
    let now = OffsetDateTime::now_utc();
    loaded
        .store
        .items
        .iter()
        .any(|item| !expired(item, now) && item.target.as_deref() == Some(target))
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
    let Ok(loaded) = read_history(journal) else {
        return WeekChoice::Unreadable;
    };
    let Some(index) = loaded
        .store
        .pending
        .iter()
        .position(|pending| pending.week.as_deref() == Some(week))
    else {
        return WeekChoice::Close(None);
    };
    let id = loaded.store.pending[index].id.clone();
    match send_instant(&loaded.store, index, now) {
        Some(instant) if now < instant => WeekChoice::Wait(instant),
        Some(_) => WeekChoice::Send(id),
        None => WeekChoice::Close(Some(id)),
    }
}

pub(crate) fn sweep_owner_pending(journal: &Path, now: OffsetDateTime) {
    let Ok(loaded) = read_history(journal) else {
        return;
    };
    if !loaded.existed || loaded.store.pending.is_empty() {
        return;
    }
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
    let now = crate::envelope::parse_notification_at(row.created_at)
        .unwrap_or_else(OffsetDateTime::now_utc);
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
    note(&mut locked.store, &id, "upsert", alert, now);
    save(locked, now).expect("save");
    id
}

#[cfg(test)]
pub(crate) fn testing_insert_quiet(journal: &Path, row: TestingRow<'_>) -> String {
    let mut locked = lock_history(journal).expect("history");
    let id = random_hex().expect("id");
    let alert = row.kind != "test" && !row.read;
    let now = crate::envelope::parse_notification_at(row.created_at)
        .unwrap_or_else(OffsetDateTime::now_utc);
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
    note(&mut locked.store, &id, "upsert", alert, now);
    persist(&mut locked, now).expect("save");
    drop(locked);
    id
}

#[cfg(test)]
pub(crate) fn testing_notify(journal: &Path) {
    sync_external_change(journal);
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
fn testing_write(journal: &Path, id: &str, op: routes::WriteOp, now: OffsetDateTime) -> bool {
    let Ok(mut locked) = lock_history(journal) else {
        return false;
    };
    let Some(item) = locked.store.items.iter().find(|item| item.id == id) else {
        return false;
    };
    let Ok(operation_id) = random_hex() else {
        return false;
    };
    let write = routes::WriteRequest {
        id: id.to_owned(),
        operation_id,
        revision: item.revision,
        attention_revision: item.attention_revision,
        op,
    };
    let result = routes::apply_write(&mut locked.store, &write, now);
    let _ = save(locked, now);
    matches!(result, routes::WriteResult::Current)
}

#[cfg(test)]
pub(crate) fn testing_mark_read(journal: &Path, id: &str, now: OffsetDateTime) -> bool {
    testing_write(journal, id, routes::WriteOp::Read { read: true }, now)
}

#[cfg(test)]
pub(crate) fn testing_mark_unread(journal: &Path, id: &str, now: OffsetDateTime) -> bool {
    testing_write(journal, id, routes::WriteOp::Read { read: false }, now)
}

#[cfg(test)]
pub(crate) fn testing_delete(journal: &Path, id: &str, now: OffsetDateTime) -> bool {
    testing_write(journal, id, routes::WriteOp::Delete, now)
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

#[cfg(test)]
#[path = "../history_tests.rs"]
mod tests;

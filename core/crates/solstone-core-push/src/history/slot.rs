// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! In-process notification change slots, listener tracking, and claim guards.

use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::task::{Context, Poll};

use super::{ReadStore, random_hex, read_history};

pub(super) struct SlotState {
    pub(super) stamp: u64,
    pub(super) published_generation: Option<String>,
    pub(super) revision: u64,
    pub(super) missing_generation: Option<String>,
}

pub(super) struct Slot {
    pub(super) notify: Arc<tokio::sync::Notify>,
    pub(super) state: Mutex<SlotState>,
    pub(super) listeners: AtomicU64,
}

pub(super) fn canonical_journal_key(journal: &Path) -> PathBuf {
    fs::canonicalize(journal).unwrap_or_else(|_| journal.to_path_buf())
}

fn slots() -> &'static Mutex<BTreeMap<PathBuf, Arc<Slot>>> {
    static SLOTS: OnceLock<Mutex<BTreeMap<PathBuf, Arc<Slot>>>> = OnceLock::new();
    SLOTS.get_or_init(|| Mutex::new(BTreeMap::new()))
}

pub(super) fn slot_for(journal: &Path) -> Arc<Slot> {
    let key = canonical_journal_key(journal);
    let mut map = slots().lock().unwrap_or_else(|err| err.into_inner());
    map.entry(key)
        .or_insert_with(|| {
            Arc::new(Slot {
                notify: Arc::new(tokio::sync::Notify::new()),
                state: Mutex::new(SlotState {
                    stamp: 0,
                    published_generation: None,
                    revision: 0,
                    missing_generation: None,
                }),
                listeners: AtomicU64::new(0),
            })
        })
        .clone()
}

pub(super) fn slot_stamp(journal: &Path) -> u64 {
    let slot = slot_for(journal);
    let state = slot.state.lock().unwrap_or_else(|err| err.into_inner());
    state.stamp
}

/// Stable generation returned on repeated read-only GETs when no history file exists yet.
pub(super) fn missing_generation_for(journal: &Path) -> Result<String, ()> {
    let slot = slot_for(journal);
    let mut state = slot.state.lock().unwrap_or_else(|err| err.into_inner());
    if let Some(existing) = state.missing_generation.as_ref() {
        return Ok(existing.clone());
    }
    let generated = random_hex()?;
    state.missing_generation = Some(generated.clone());
    Ok(generated)
}

/// Clone the cached missing-file generation without discarding it so an aborted
/// write leaves repeated GETs returning the same generation.
pub(super) fn peek_missing_generation(journal: &Path) -> Option<String> {
    let slot = slot_for(journal);
    let state = slot.state.lock().unwrap_or_else(|err| err.into_inner());
    state.missing_generation.clone()
}

pub(super) fn clear_missing_generation(journal: &Path) {
    let slot = slot_for(journal);
    let mut state = slot.state.lock().unwrap_or_else(|err| err.into_inner());
    state.missing_generation = None;
}

/// Update `SlotState` while the caller still holds `notifications.lock` so commits
/// publish in exact lock order. Returns `Some(notify)` when client-visible
/// `(generation, revision)` changed and waiters should be woken after unlocking.
pub(super) fn publish_commit(
    journal: &Path,
    existed: bool,
    initial_generation: &str,
    initial_revision: u64,
    generation: &str,
    revision: u64,
) -> Option<Arc<tokio::sync::Notify>> {
    let slot = slot_for(journal);
    let mut state = slot.state.lock().unwrap_or_else(|err| err.into_inner());
    let changed = match state.published_generation.as_deref() {
        Some(prev_gen) => prev_gen != generation || state.revision != revision,
        None => {
            if existed {
                generation != initial_generation || revision != initial_revision
            } else {
                revision > 0
                    || state
                        .missing_generation
                        .as_deref()
                        .is_some_and(|prev| prev != generation)
            }
        }
    };
    state.published_generation = Some(generation.to_owned());
    state.revision = revision;
    state.missing_generation = None;
    if changed {
        state.stamp = state.stamp.wrapping_add(1);
        Some(Arc::clone(&slot.notify))
    } else {
        None
    }
}

/// Synchronize in-process `SlotState` from disk after an out-of-process writer
/// signals `notifications/changed` over Callosum.
///
/// Never writes to disk, never regresses `(generation, revision)`, and never
/// wakes waiters when history is missing, unreadable, or already up to date.
pub fn sync_external_change(journal: &Path) {
    sync_external_change_with(journal, || read_history(journal));
}

pub(super) fn sync_external_change_with<F>(journal: &Path, mut read: F)
where
    F: FnMut() -> Result<ReadStore, ()>,
{
    let slot = slot_for(journal);
    for _ in 0..3 {
        let stamp_before = {
            let state = slot.state.lock().unwrap_or_else(|err| err.into_inner());
            state.stamp
        };
        let Ok(loaded) = read() else {
            return;
        };
        if !loaded.existed {
            return;
        }
        let generation = loaded.store.generation;
        let rev = loaded.store.revision;
        let wake = {
            let mut state = slot.state.lock().unwrap_or_else(|err| err.into_inner());
            if state.stamp != stamp_before {
                // Another publisher advanced the slot during our read; retry so
                // a stale snapshot can never overwrite a newer generation or revision.
                continue;
            }
            let same_gen_not_newer = state.published_generation.as_deref()
                == Some(generation.as_str())
                && rev <= state.revision;
            if same_gen_not_newer {
                state.missing_generation = None;
                return;
            }
            state.published_generation = Some(generation);
            state.revision = rev;
            state.missing_generation = None;
            state.stamp = state.stamp.wrapping_add(1);
            Arc::clone(&slot.notify)
        };
        wake.notify_waiters();
        return;
    }
}

fn observe_if_changed(slot: &Slot, baseline_stamp: u64) -> Option<(String, u64, u64)> {
    let state = slot.state.lock().unwrap_or_else(|err| err.into_inner());
    if state.stamp == baseline_stamp {
        return None;
    }
    Some((
        state.published_generation.clone().unwrap_or_default(),
        state.revision,
        state.stamp,
    ))
}

enum WaitPhase {
    Register,
    Armed {
        waiter: Pin<Box<tokio::sync::futures::OwnedNotified>>,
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
    listening: bool,
}

impl NotificationChanged {
    fn release_listener(&mut self) {
        if self.listening {
            self.slot.listeners.fetch_sub(1, Ordering::SeqCst);
            self.listening = false;
        }
    }
}

impl Drop for NotificationChanged {
    fn drop(&mut self) {
        self.release_listener();
    }
}

impl Future for NotificationChanged {
    type Output = (String, u64, u64);

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = self.get_mut();
        loop {
            match &mut this.phase {
                WaitPhase::Register => {
                    if let Some(observed) = observe_if_changed(&this.slot, this.stamp) {
                        this.release_listener();
                        return Poll::Ready(observed);
                    }
                    let waiter = Box::pin(this.slot.notify.clone().notified_owned());
                    this.phase = WaitPhase::Armed { waiter };
                }
                WaitPhase::Armed { waiter } => match waiter.as_mut().poll(cx) {
                    Poll::Pending => {
                        if let Some(observed) = observe_if_changed(&this.slot, this.stamp) {
                            this.release_listener();
                            return Poll::Ready(observed);
                        }
                        if !this.listening {
                            this.slot.listeners.fetch_add(1, Ordering::SeqCst);
                            this.listening = true;
                        }
                        return Poll::Pending;
                    }
                    Poll::Ready(()) => {
                        if let Some(observed) = observe_if_changed(&this.slot, this.stamp) {
                            this.release_listener();
                            return Poll::Ready(observed);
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
    let stamp = {
        let state = slot.state.lock().unwrap_or_else(|err| err.into_inner());
        state.stamp
    };
    NotificationChanged {
        slot,
        phase: WaitPhase::Register,
        stamp,
        listening: false,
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
        listening: false,
    }
}

pub fn notification_listener_count(journal: &Path) -> u64 {
    slot_for(journal).listeners.load(Ordering::SeqCst)
}

fn claims() -> &'static Mutex<HashSet<String>> {
    static CLAIMS: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();
    CLAIMS.get_or_init(|| Mutex::new(HashSet::new()))
}

pub(crate) struct WeeklyClaim {
    key: String,
}

pub(crate) fn try_claim_weekly(journal: &Path, day: &str) -> Option<WeeklyClaim> {
    let canonical = canonical_journal_key(journal);
    let key = format!("{}|weekly:{day}", canonical.display());
    let mut map = claims().lock().unwrap_or_else(|err| err.into_inner());
    if map.insert(key.clone()) {
        Some(WeeklyClaim { key })
    } else {
        None
    }
}

impl Drop for WeeklyClaim {
    fn drop(&mut self) {
        let mut map = claims().lock().unwrap_or_else(|err| err.into_inner());
        map.remove(&self.key);
    }
}

pub(crate) struct OccurrenceClaim {
    key: String,
}

pub(crate) fn try_claim_occurrence(journal: &Path, id: &str) -> Option<OccurrenceClaim> {
    let canonical = canonical_journal_key(journal);
    let key = format!("{}|occurrence:{id}", canonical.display());
    let mut map = claims().lock().unwrap_or_else(|err| err.into_inner());
    if map.insert(key.clone()) {
        Some(OccurrenceClaim { key })
    } else {
        None
    }
}

impl Drop for OccurrenceClaim {
    fn drop(&mut self) {
        let mut map = claims().lock().unwrap_or_else(|err| err.into_inner());
        map.remove(&self.key);
    }
}

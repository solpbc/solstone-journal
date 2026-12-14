// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Owner notices: one notice when something the owner should know starts, and
//! at most one when it clears.
//!
//! Each notice has a stable key naming its episode. The journal records which
//! episodes are active, so a fact that is reported again while it lasts, or
//! across a restart, notifies once. A notice that starts an episode is pushed,
//! best effort, to the devices where the owner turned push on; the caller shows
//! the same words in the journal. A transient push failure retries once. The
//! journal's own pages keep showing the fact.

use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use solstone_core_journal_io::{JsonWriteOptions, LockOptions, hold_lock, write_json};
use time::OffsetDateTime;

use crate::delivery::OwnerGate;
use crate::envelope::{Notification, format_notification_at};
use crate::relay::{RelayTransport, UreqRelay};
use crate::router::deliver_notification;

const OWNER_ONLY_MODE: u32 = 0o600;
const STATE_VERSION: u32 = 1;

/// The words of one notice, as the owner reads them.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NoticeText {
    pub title: String,
    pub body: String,
    /// Same-origin journal path the notice opens. The sealed payload uses this.
    pub open: Option<String>,
    /// History target when it must differ from `open`. Empty keeps `open`.
    pub history_target: Option<String>,
    /// Store the history row as an event. False keeps an active row.
    pub record_as_event: bool,
}

/// What a raise or clear did to its episode.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Transition {
    /// The episode started now; the notice was pushed and should be shown.
    Raised,
    /// The episode was already active; nothing was sent.
    AlreadyActive,
    /// The episode ended now; a clearing notice, if any, was pushed.
    Cleared,
    /// No active episode had this key; nothing was sent.
    AlreadyClear,
    /// The history file could not be read, so nothing was sent and the episode
    /// file was left unchanged.
    Unavailable,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
struct State {
    version: u32,
    #[serde(default)]
    active: BTreeMap<String, ActiveEpisode>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct ActiveEpisode {
    since: String,
}

fn state_path(journal: &Path) -> PathBuf {
    journal.join("health/owner-notices.json")
}

fn lock_path(journal: &Path) -> PathBuf {
    journal.join("health/owner-notices.lock")
}

/// Start the episode `key` and push `text` if it was not already active.
pub fn raise(
    journal: &Path,
    portal: &str,
    key: &str,
    text: &NoticeText,
    now: OffsetDateTime,
) -> Transition {
    raise_with_transport(journal, portal, key, text, now, &UreqRelay::default())
}

/// End the episode `key`, pushing `text` when it was active and one is given.
pub fn clear(
    journal: &Path,
    portal: &str,
    key: &str,
    text: Option<&NoticeText>,
    now: OffsetDateTime,
) -> Transition {
    clear_with_transport(journal, portal, key, text, now, &UreqRelay::default())
}

/// The active episode keys in `family`, the part of a key before its first
/// `:`, so a producer can end episodes for facts that no longer hold.
#[must_use]
pub fn active_keys(journal: &Path, family: &str) -> Vec<String> {
    fs::read(state_path(journal))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<State>(&bytes).ok())
        .map(|state| {
            state
                .active
                .into_keys()
                .filter(|key| kind_for(key) == family)
                .collect()
        })
        .unwrap_or_default()
}

pub(crate) fn raise_with_transport(
    journal: &Path,
    portal: &str,
    key: &str,
    text: &NoticeText,
    now: OffsetDateTime,
    transport: &dyn RelayTransport,
) -> Transition {
    let gate = crate::delivery::owner_gate(journal, now);
    let plan = match &gate {
        OwnerGate::Ready(plan) => Some(plan.clone()),
        OwnerGate::Empty | OwnerGate::Refused => None,
    };
    match crate::history::remember_raise(journal, key, text, now, plan) {
        crate::history::RaiseMemory::Fresh { id } => {
            let notification = notification_for(key, text, now);
            match gate {
                OwnerGate::Ready(_) => {
                    let retry_due = now.checked_add(time::Duration::minutes(5));
                    let _ = crate::delivery::dispatch_id(
                        journal,
                        portal,
                        &id,
                        &notification,
                        now,
                        transport,
                        retry_due,
                    );
                }
                OwnerGate::Empty => {
                    deliver_without_recipients(journal, portal, &id, now, &notification, transport);
                }
                OwnerGate::Refused => {}
            }
            Transition::Raised
        }
        crate::history::RaiseMemory::Duplicate => Transition::AlreadyActive,
        crate::history::RaiseMemory::Unavailable => Transition::Unavailable,
    }
}

pub(crate) fn clear_with_transport(
    journal: &Path,
    portal: &str,
    key: &str,
    text: Option<&NoticeText>,
    now: OffsetDateTime,
    transport: &dyn RelayTransport,
) -> Transition {
    let gate = text.map(|_| crate::delivery::owner_gate(journal, now));
    let plan = gate.as_ref().and_then(|gate| match gate {
        OwnerGate::Ready(plan) => Some(plan.clone()),
        OwnerGate::Empty | OwnerGate::Refused => None,
    });
    let cleared = crate::history::remember_clear(journal, key, text, now, plan);
    if cleared.unavailable {
        return Transition::Unavailable;
    }
    if !cleared.happened {
        return Transition::AlreadyClear;
    }
    if let (Some(text), Some(id)) = (cleared.recovery, cleared.recovery_id) {
        let notification = notification_for(key, &text, now);
        match gate {
            Some(OwnerGate::Ready(_)) => {
                let retry_due = now.checked_add(time::Duration::minutes(5));
                let _ = crate::delivery::dispatch_id(
                    journal,
                    portal,
                    &id,
                    &notification,
                    now,
                    transport,
                    retry_due,
                );
            }
            Some(OwnerGate::Empty) => {
                deliver_without_recipients(journal, portal, &id, now, &notification, transport);
            }
            Some(OwnerGate::Refused) | None => {}
        }
    }
    Transition::Cleared
}

fn deliver_without_recipients(
    journal: &Path,
    portal: &str,
    id: &str,
    now: OffsetDateTime,
    notification: &Notification,
    transport: &dyn RelayTransport,
) {
    // An empty filter keeps the no-recipient result when nothing is registered,
    // and does not select a device that registers after the snapshot.
    let none = HashSet::<String>::new();
    let mut notification = notification.clone();
    notification.open = crate::sealed_open_for_occurrence(id, notification.open);
    let _ = deliver_notification(journal, portal, now, &notification, transport, Some(&none));
}

fn notification_for(key: &str, text: &NoticeText, now: OffsetDateTime) -> Notification {
    Notification {
        at: now,
        kind: kind_for(key).to_owned(),
        title: text.title.clone(),
        body: text.body.clone(),
        open: text.open.clone(),
    }
}

/// `Some(true)` when `key` is active. `None` when the episode file cannot be read.
pub(crate) fn episode_contains(journal: &Path, key: &str) -> Option<bool> {
    let _ = fs::create_dir_all(journal.join("health"));
    let _lock = hold_lock(
        lock_path(journal),
        LockOptions {
            mode: Some(OWNER_ONLY_MODE),
            ..LockOptions::default()
        },
    )
    .ok()?;
    match fs::read(state_path(journal)) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Some(false),
        Err(_) => None,
        Ok(bytes) => Some(
            serde_json::from_slice::<State>(&bytes)
                .unwrap_or_default()
                .active
                .contains_key(key),
        ),
    }
}

/// Record `key` as active. `Some(false)` when it already was.
pub(crate) fn activate_episode(journal: &Path, key: &str, now: OffsetDateTime) -> Option<bool> {
    update(journal, |state| {
        if state.active.contains_key(key) {
            return false;
        }
        state.active.insert(
            key.to_owned(),
            ActiveEpisode {
                since: format_notification_at(now),
            },
        );
        true
    })
}

/// Remove `key`. `Some(Some(since))` when it was active, `Some(None)` when it
/// was not, and `None` when the file could not be updated.
pub(crate) fn deactivate_episode(journal: &Path, key: &str) -> Option<Option<String>> {
    let mut removed_since = None;
    let wrote = update(journal, |state| {
        removed_since = state.active.remove(key).map(|episode| episode.since);
        removed_since.is_some()
    })?;
    if wrote {
        Some(removed_since)
    } else {
        Some(None)
    }
}

/// Put `key` back after a history write failed. `since` is the value the
/// episode had before it was removed.
pub(crate) fn restore_episode(journal: &Path, key: &str, since: &str) -> Option<bool> {
    update(journal, |state| {
        if state.active.contains_key(key) {
            return false;
        }
        state.active.insert(
            key.to_owned(),
            ActiveEpisode {
                since: since.to_owned(),
            },
        );
        true
    })
}

/// Read, change and write the episode record under its lock. `None` means the
/// record could not be locked or written, so nothing is announced: a notice
/// that cannot be remembered would repeat.
fn update(journal: &Path, change: impl FnOnce(&mut State) -> bool) -> Option<bool> {
    let _ = fs::create_dir_all(journal.join("health"));
    let _lock = hold_lock(
        lock_path(journal),
        LockOptions {
            mode: Some(OWNER_ONLY_MODE),
            ..LockOptions::default()
        },
    )
    .ok()?;
    let path = state_path(journal);
    // An unreadable record is replaced: the worst case is one repeated notice.
    let mut state = fs::read(&path)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<State>(&bytes).ok())
        .unwrap_or_default();
    state.version = STATE_VERSION;
    if !change(&mut state) {
        return Some(false);
    }
    write_json(
        &path,
        &state,
        JsonWriteOptions {
            mode: Some(OWNER_ONLY_MODE),
            indent: Some(2),
            ..JsonWriteOptions::default()
        },
    )
    .ok()?;
    Some(true)
}

/// The push kind is the key's family, the part before the first `:`.
pub(crate) fn kind_for(key: &str) -> &str {
    key.split(':').next().unwrap_or(key)
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use tempfile::TempDir;

    use super::*;
    use crate::relay::{RelayFault, RelayReply};

    struct CountingTransport {
        calls: AtomicUsize,
    }

    impl RelayTransport for CountingTransport {
        fn post_json(
            &self,
            _url: &str,
            _body: &[u8],
            _bearer_token: Option<&str>,
        ) -> Result<RelayReply, RelayFault> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            Ok(RelayReply {
                status: 200,
                body: Vec::new(),
            })
        }

        fn post_bytes(
            &self,
            _url: &str,
            _headers: &[(&str, &str)],
            _body: &[u8],
        ) -> Result<u16, RelayFault> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            Ok(201)
        }
    }

    fn text(title: &str) -> NoticeText {
        NoticeText {
            title: title.to_owned(),
            body: String::new(),
            open: None,
            history_target: None,
            record_as_event: false,
        }
    }

    #[test]
    fn an_episode_notifies_once_until_it_clears_and_once_more_when_it_returns() {
        let journal = TempDir::new().expect("journal");
        let relay = CountingTransport {
            calls: AtomicUsize::new(0),
        };
        let now = OffsetDateTime::UNIX_EPOCH;
        let key = "disk_low:journal";
        let started = text("started");
        let ended = text("ended");

        assert_eq!(
            raise_with_transport(journal.path(), "", key, &started, now, &relay),
            Transition::Raised
        );
        assert_eq!(
            raise_with_transport(journal.path(), "", key, &started, now, &relay),
            Transition::AlreadyActive
        );
        assert_eq!(
            clear_with_transport(journal.path(), "", key, Some(&ended), now, &relay),
            Transition::Cleared
        );
        assert_eq!(
            clear_with_transport(journal.path(), "", key, Some(&ended), now, &relay),
            Transition::AlreadyClear
        );
        assert_eq!(
            raise_with_transport(journal.path(), "", key, &started, now, &relay),
            Transition::Raised
        );
    }

    #[test]
    fn episodes_are_independent_by_key() {
        let journal = TempDir::new().expect("journal");
        let relay = CountingTransport {
            calls: AtomicUsize::new(0),
        };
        let now = OffsetDateTime::UNIX_EPOCH;
        let notice = text("n");
        assert_eq!(
            raise_with_transport(journal.path(), "", "a:1", &notice, now, &relay),
            Transition::Raised
        );
        assert_eq!(
            raise_with_transport(journal.path(), "", "a:2", &notice, now, &relay),
            Transition::Raised
        );
        assert_eq!(
            clear_with_transport(journal.path(), "", "a:1", None, now, &relay),
            Transition::Cleared
        );
        assert_eq!(
            raise_with_transport(journal.path(), "", "a:2", &notice, now, &relay),
            Transition::AlreadyActive
        );
    }

    #[test]
    fn active_keys_lists_one_family_and_follows_clears() {
        let journal = TempDir::new().expect("journal");
        let relay = CountingTransport {
            calls: AtomicUsize::new(0),
        };
        let now = OffsetDateTime::UNIX_EPOCH;
        let notice = text("n");
        assert!(active_keys(journal.path(), "a").is_empty());
        for key in ["a:1", "a:2", "b:1"] {
            raise_with_transport(journal.path(), "", key, &notice, now, &relay);
        }
        assert_eq!(active_keys(journal.path(), "a"), ["a:1", "a:2"]);
        clear_with_transport(journal.path(), "", "a:1", None, now, &relay);
        assert_eq!(active_keys(journal.path(), "a"), ["a:2"]);
    }

    #[test]
    fn the_push_kind_is_the_key_family() {
        assert_eq!(kind_for("access:device:abc"), "access");
        assert_eq!(kind_for("disk_low"), "disk_low");
    }
}

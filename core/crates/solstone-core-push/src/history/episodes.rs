// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Episode lifecycle operations on notification history: owner notices,
//! screen-description quiet notices, and weekly heads-up announcements.

use std::path::Path;

use time::OffsetDateTime;

use crate::envelope::format_notification_at;
use crate::owner_notice::{self, NoticeText};

use super::{
    DeliveryPlan, Item, PendingDelivery, WEEKLY_EPISODE_PREFIX, drop_pending, finish, is_retired,
    lock_history, note, persist, push_item, random_hex, read_history, retain, retire_episode, save,
};

const DESCRIBE_EPISODE_PREFIX: &str = "observe.describe:";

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

pub(crate) fn remember_raise(
    journal: &Path,
    key: &str,
    text: &NoticeText,
    now: OffsetDateTime,
    plan: Option<DeliveryPlan>,
) -> RaiseMemory {
    remember_raise_with(
        journal,
        key,
        text,
        now,
        plan,
        owner_notice::activate_episode,
        persist,
    )
}

pub(super) fn remember_raise_with<A, F>(
    journal: &Path,
    key: &str,
    text: &NoticeText,
    now: OffsetDateTime,
    plan: Option<DeliveryPlan>,
    mut activate: A,
    mut commit: F,
) -> RaiseMemory
where
    A: FnMut(&Path, &str, OffsetDateTime) -> Option<bool>,
    F: FnMut(&mut super::Locked, OffsetDateTime) -> Result<(), ()>,
{
    let Ok(mut locked) = lock_history(journal) else {
        return RaiseMemory::Unavailable;
    };
    if locked.store.episodes.contains_key(key) {
        if !text.record_as_event {
            let _ = activate(journal, key, now);
        }
        return RaiseMemory::Duplicate;
    }
    if text.record_as_event && is_retired(&locked.store, key) {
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
        now,
    );
    locked.store.episodes.insert(key.to_owned(), id.clone());
    if let Some(plan) = plan {
        let mut pending = pending_from(id.clone(), &locked.store.generation, plan);
        pending.open = sealed_phone_open(text);
        locked.store.pending.push(pending);
    }
    if !text.record_as_event {
        let Some(inserted) = activate(journal, key, now) else {
            return RaiseMemory::Unavailable;
        };
        if !inserted {
            return RaiseMemory::Duplicate;
        }
        if commit(&mut locked, now).is_err() {
            let _ = owner_notice::deactivate_episode(journal, key, false);
            return RaiseMemory::Unavailable;
        }
    } else if commit(&mut locked, now).is_err() {
        return RaiseMemory::Unavailable;
    }
    finish(locked);
    RaiseMemory::Fresh { id }
}

/// Retarget an already-active episode in notification history without sending
/// a new push or disturbing read state. Used when an active notice's canonical
/// destination improves across an upgrade (e.g. `/app/home/` -> `/app/network/devices/{cid}`).
pub(crate) fn update_active_episode_target(
    journal: &Path,
    key: &str,
    target: &str,
    now: OffsetDateTime,
) -> bool {
    let Ok(mut locked) = lock_history(journal) else {
        return false;
    };
    let Some(id) = locked.store.episodes.get(key).cloned() else {
        return false;
    };
    let Some(item) = locked
        .store
        .items
        .iter_mut()
        .find(|item| item.id == id && item.state == "active")
    else {
        return false;
    };
    if item.target.as_deref() == Some(target) {
        return false;
    }
    item.target = Some(target.to_owned());
    item.revision = item.revision.saturating_add(1);
    note(&mut locked.store, &id, "upsert", false, now);
    if persist(&mut locked, now).is_err() {
        return false;
    }
    finish(locked);
    true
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
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    if strict && crate::store::check_cleanup_entry(&super::history_path(journal), false).is_err() {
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
        note(&mut locked.store, &id, "cancel", false, now);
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
            now,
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
        now,
    );
    locked.store.episodes.insert(key.to_owned(), id);
    if persist(&mut locked, now).is_err() {
        return QuietMemory::Unavailable;
    }
    finish(locked);
    QuietMemory::Fresh
}

/// Copy the `observe.describe:` episodes currently in history without locking or writing disk.
///
/// A missing file yields an empty list and is not created. An unreadable file
/// is returned as an error and left byte for byte.
#[allow(clippy::result_unit_err)]
pub fn current_describe_episodes(journal: &Path) -> Result<Vec<DescribeEpisode>, ()> {
    let loaded = read_history(journal)?;
    Ok(loaded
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
            let _ = retain(&mut locked.store, now);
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
            note(&mut locked.store, &id, "cancel", false, now);
            withdrew = true;
        }
        locked.store.episodes.remove(&episode.key);
        dirty = true;
    }
    if !dirty {
        return Ok(false);
    }
    persist(&mut locked, now)?;
    finish(locked);
    Ok(withdrew)
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum WeeklyEnsure {
    Active(String),
    Retired,
}

/// Remember one weekly announcement. `alert` is stored on the inserted change.
/// An episode that already exists is left as it is, including its read state.
/// A week whose history item was deleted or expired settles as `WeeklyEnsure::Retired`.
/// `Err` leaves the caller free to retry later and means nothing was handed
/// to the transport.
pub(crate) fn ensure_weekly(
    journal: &Path,
    day: &str,
    now: OffsetDateTime,
    alert: bool,
) -> Result<WeeklyEnsure, ()> {
    let mut locked = lock_history(journal)?;
    let dirty = retain(&mut locked.store, now);
    let key = format!("{WEEKLY_EPISODE_PREFIX}{day}");
    if let Some(id) = locked.store.episodes.get(&key).cloned() {
        if locked.store.items.iter().any(|item| item.id == id) {
            if dirty {
                save(locked, now)?;
            }
            return Ok(WeeklyEnsure::Active(id));
        }
        locked.store.episodes.remove(&key);
        retire_episode(&mut locked.store, &key);
        save(locked, now)?;
        return Ok(WeeklyEnsure::Retired);
    }
    if is_retired(&locked.store, &key) {
        if dirty {
            save(locked, now)?;
        }
        return Ok(WeeklyEnsure::Retired);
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
        now,
    );
    locked.store.episodes.insert(key, id.clone());
    save(locked, now)?;
    Ok(WeeklyEnsure::Active(id))
}

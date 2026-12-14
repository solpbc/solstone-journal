// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! One delivery attempt for a committed notification.
//!
//! The history lock is not held across the transport call. The attempt is
//! recorded before the call, so a crash during the call is one recovery and
//! the recovery's own entry is recorded before its call.

use std::path::Path;

use time::OffsetDateTime;

use crate::envelope::{Notification, format_notification_at};
use crate::history::{self, DeliveryPlan, Handoff, Settled};
use crate::relay::RelayTransport;
use crate::router::{
    DeliveryOutcome, RecipientSnapshot, deliver_notification, reason_is_transient,
    recipient_snapshot,
};

const OWNER_HOUR: time::Duration = time::Duration::hours(1);
const OWNER_SLOT: time::Duration = time::Duration::minutes(5);

#[cfg(test)]
type BeforePostHook = Box<dyn Fn(&Path)>;

#[cfg(test)]
thread_local! {
    static BEFORE_POST: std::cell::RefCell<Option<BeforePostHook>> =
        const { std::cell::RefCell::new(None) };
}

#[cfg(test)]
pub(crate) fn install_before_post(hook: Option<BeforePostHook>) {
    BEFORE_POST.with(|cell| *cell.borrow_mut() = hook);
}

fn before_post(journal: &Path) {
    #[cfg(test)]
    BEFORE_POST.with(|cell| {
        if let Some(hook) = cell.borrow().as_ref() {
            hook(journal);
        }
    });
    #[cfg(not(test))]
    let _ = journal;
}

pub(crate) fn owner_plan(now: OffsetDateTime, hashes: Vec<String>) -> DeliveryPlan {
    DeliveryPlan {
        hashes,
        due: format_notification_at(now),
        occurrence_end: now.checked_add(OWNER_HOUR).map(format_notification_at),
        week: None,
    }
}

pub(crate) enum OwnerGate {
    /// Snapshot of authorized registrations. Delivery stays tied to these hashes.
    Ready(DeliveryPlan),
    /// No device is registered. Delivery runs with an empty recipient filter,
    /// so a device that appears later is not selected, and nothing is stored to retry.
    Empty,
    /// The registry or the ledger could not be read. Nothing is sent.
    Refused,
}

pub(crate) fn owner_gate(journal: &Path, now: OffsetDateTime) -> OwnerGate {
    match recipient_snapshot(journal) {
        RecipientSnapshot::Selected(hashes) => OwnerGate::Ready(owner_plan(now, hashes)),
        RecipientSnapshot::NoneRegistered => OwnerGate::Empty,
        RecipientSnapshot::Unreadable => OwnerGate::Refused,
    }
}

pub(crate) fn dispatch_id(
    journal: &Path,
    portal: &str,
    id: &str,
    notification: &Notification,
    now: OffsetDateTime,
    transport: &dyn RelayTransport,
    retry_due: Option<OffsetDateTime>,
) -> Settled {
    let Some(_claim) = history::try_claim_occurrence(journal, id) else {
        return Settled::Busy;
    };
    let (hashes, starts) = match history::begin_send(journal, id, now) {
        Handoff::Send { hashes, starts } => (hashes, starts),
        Handoff::Wait => return Settled::Busy,
        Handoff::Stop => return Settled::Done,
    };
    before_post(journal);
    if !history::still_pending(journal, id, now) {
        history::cancel_send(journal, id, now);
        return Settled::Done;
    }
    let allowed = crate::pause::filter_committed(journal, id, hashes);
    let mut notification = notification.clone();
    notification.open = crate::sealed_open_for_occurrence(id, notification.open);
    let outcome = deliver_notification(
        journal,
        portal,
        now,
        &notification,
        transport,
        Some(&allowed),
    );
    let transient = transient_hashes(&outcome);
    let next_due = (starts == 1 && !transient.is_empty())
        .then_some(retry_due)
        .flatten()
        .map(format_notification_at);
    history::finish_send(journal, id, starts, transient, next_due, now)
}

pub(crate) fn dispatch_due_owners(
    journal: &Path,
    portal: &str,
    now: OffsetDateTime,
    transport: &dyn RelayTransport,
    notice_for: &dyn Fn(&str) -> Option<Notification>,
) {
    for id in history::due_owner_ids(journal, now) {
        let Some(notification) = notice_for(&id) else {
            history::cancel_send(journal, &id, now);
            continue;
        };
        let retry_due = now.checked_add(OWNER_SLOT);
        let _ = dispatch_id(
            journal,
            portal,
            &id,
            &notification,
            now,
            transport,
            retry_due,
        );
    }
}

pub(crate) fn transient_hashes(outcome: &DeliveryOutcome) -> Vec<String> {
    let DeliveryOutcome::Delivered(items) = outcome else {
        return Vec::new();
    };
    items
        .iter()
        .filter(|item| {
            item.item.outcome == "failed"
                && item.item.reason.as_deref().is_some_and(reason_is_transient)
        })
        .map(|item| item.device_hash.clone())
        .collect()
}

pub(crate) fn weekly_snapshot(journal: &Path) -> RecipientSnapshot {
    recipient_snapshot(journal)
}

#[cfg(test)]
#[path = "delivery_tests.rs"]
mod delivery_tests;

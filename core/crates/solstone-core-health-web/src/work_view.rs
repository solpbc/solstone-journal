// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use serde_json::{Value, json};
use solstone_core_system::work_inventory::{WorkHold, WorkInventory};
use std::collections::BTreeMap;

/// Whether a work hold carries an individual retry action that needs its
/// detailed retry record on `/app/health/api/state`. Unretryable holds
/// (`corrupt_input`, `no_audio_stream`) and owner-paused backfill holds are
/// either grouped by day/reason or hidden by the Status surface.
pub(crate) fn needs_retry_record(hold: &WorkHold) -> bool {
    hold.retry_unit.is_some()
        && !matches!(
            hold.reason.as_str(),
            "corrupt_input" | "no_audio_stream" | "backfill_paused"
        )
}

/// Non-retryable holds share a day-level action. Send one counted row per
/// day/reason instead of repeating that action for every recording. Explicit
/// retryable units stay separate, with their exact identities and evidence.
pub(crate) fn summarize(mut inventory: WorkInventory) -> Value {
    // Each group also names its earliest recording, so its link can open on
    // something the owner can see.
    type First = Option<(String, String)>;
    let mut groups: BTreeMap<(String, String), (usize, First)> = BTreeMap::new();
    let mut holds = Vec::new();
    for hold in std::mem::take(&mut inventory.holds) {
        if hold.reason == "backfill_paused" {
            continue;
        }
        if needs_retry_record(&hold) {
            holds.push(serde_json::to_value(hold).expect("serializable work hold"));
        } else {
            let (count, first) = groups.entry((hold.day, hold.reason)).or_default();
            *count += 1;
            if let (Some(segment), Some(stream)) = (hold.segment, hold.stream)
                && first
                    .as_ref()
                    .is_none_or(|kept| (&segment, &stream) < (&kept.0, &kept.1))
            {
                *first = Some((segment, stream));
            }
        }
    }
    holds.extend(groups.into_iter().map(|((day, reason), (count, first))| {
        let mut row = json!({
            "day": day, "reason": reason, "count": count,
        });
        if let Some((segment, stream)) = first {
            row["first"] = json!({"segment": segment, "stream": stream});
        }
        row
    }));
    let mut view = serde_json::to_value(inventory).expect("serializable inventory");
    view["holds"] = Value::Array(holds);
    view
}

/// Additive Band-4 (`WorkBand::Import` = index 3) backfill progress summary for
/// `/app/health/api/state` (`work.backfill`), keeping calm backfill progress
/// distinct from live capture or repair failure counts.
pub(crate) fn backfill_summary(
    inventory: Option<&WorkInventory>,
    paused: bool,
    index_pending: u64,
) -> Value {
    let band = inventory
        .map(|inv| &inv.bands[3])
        .cloned()
        .unwrap_or_default();
    let landed_segments = band.segments_complete + band.segments_owed;
    let indexed_segments = landed_segments.saturating_sub(index_pending);
    let mut backfill_days = BTreeMap::<&str, ()>::new();
    if let Some(inv) = inventory {
        for hold in &inv.holds {
            if hold.band == solstone_core_journal_config::work_priority::WorkBand::Import {
                backfill_days.insert(hold.day.as_str(), ());
            }
        }
    }
    let oldest_held_day = backfill_days.keys().next().map(|s| (*s).to_owned());
    let newest_held_day = backfill_days.keys().next_back().map(|s| (*s).to_owned());
    json!({
        "paused": paused,
        "landed_segments": landed_segments,
        "indexed_segments": indexed_segments,
        "interpreted_segments": band.segments_complete,
        "owed_segments": band.segments_owed,
        "segment_waits": band.segment_waits,
        "daily_units_complete": band.daily_units_complete,
        "daily_units_owed": band.daily_units_owed,
        "activities_owed": band.activities_owed,
        "eligible": band.eligible,
        "permission_held": band.permission_held,
        "oldest_held_day": oldest_held_day,
        "newest_held_day": newest_held_day,
    })
}

/// Only consult the execution gate for work actually sent to thinking or Sense.
pub(crate) fn processing_wait(
    root: &std::path::Path,
    inventory: &WorkInventory,
    now: jiff::Timestamp,
) -> Option<&'static str> {
    use solstone_core_system::processing::{self, ProcessingHoldReason};
    let waits = &inventory.bands[3].segment_waits;
    if !inventory.current_at(now.as_millisecond())
        || !["queued", "photo", "daily"]
            .iter()
            .any(|key| waits.contains_key(*key))
    {
        return None;
    }
    match processing::processing_hold_reason(root)? {
        ProcessingHoldReason::DeferredWindowClosed => {
            let (settings, _) = processing::policy_at(root, now).ok()?;
            Some(
                if settings.has_usable_rule(processing::display_powersave_supported()) {
                    "off_hours"
                } else {
                    "needs_schedule"
                },
            )
        }
        ProcessingHoldReason::PausedOnBattery => Some("battery"),
        ProcessingHoldReason::Restore => Some("restore"),
        ProcessingHoldReason::DarkWake => Some("sleep"),
        ProcessingHoldReason::UnreadablePolicy => Some("unreadable"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use solstone_core_system::work_inventory::WorkHold;
    #[test]
    fn counts_repeated_holds_without_collapsing_retry_identities() {
        let hold: WorkHold = serde_json::from_value(json!({
            "day":"20261001", "band":"now", "reason":"spending_confirmation"
        }))
        .unwrap();
        let mut inventory = WorkInventory {
            holds: vec![hold.clone(); 1000],
            ..WorkInventory::default()
        };
        for id in ["one", "two"] {
            let mut retry = hold.clone();
            retry.retry_unit = Some(id.into());
            inventory.holds.push(retry);
        }
        let view = summarize(inventory);
        let holds = view["holds"].as_array().unwrap();
        assert_eq!(holds.len(), 3);
        assert_eq!(holds[0]["retry_unit"], "one");
        assert_eq!(holds[1]["retry_unit"], "two");
        assert_eq!(holds[2]["count"], 1000);
    }

    #[test]
    fn collapses_unretryable_holds_and_drops_backfill_paused() {
        let mut corrupt: WorkHold = serde_json::from_value(json!({
            "day":"20261001", "band":"now", "reason":"corrupt_input"
        }))
        .unwrap();
        corrupt.retry_unit = Some("u-1".into());
        let mut corrupt2 = corrupt.clone();
        corrupt2.retry_unit = Some("u-2".into());
        corrupt.stream = Some("desk".into());
        corrupt.segment = Some("110000_60".into());
        corrupt2.stream = Some("room".into());
        corrupt2.segment = Some("090000_60".into());
        let paused: WorkHold = serde_json::from_value(json!({
            "day":"20261001", "band":"import", "reason":"backfill_paused"
        }))
        .unwrap();
        let mut retryable: WorkHold = serde_json::from_value(json!({
            "day":"20261001", "band":"now", "reason":"analysis_failed"
        }))
        .unwrap();
        retryable.retry_unit = Some("u-retry".into());
        assert!(!needs_retry_record(&corrupt));
        assert!(!needs_retry_record(&paused));
        assert!(needs_retry_record(&retryable));
        let inventory = WorkInventory {
            holds: vec![corrupt, corrupt2, paused, retryable],
            ..WorkInventory::default()
        };
        let view = summarize(inventory);
        let holds = view["holds"].as_array().unwrap();
        assert_eq!(holds.len(), 2);
        assert_eq!(holds[0]["retry_unit"], "u-retry");
        assert_eq!(holds[1]["reason"], "corrupt_input");
        assert_eq!(holds[1]["count"], 2);
        assert_eq!(
            holds[1]["first"],
            json!({"segment": "090000_60", "stream": "room"})
        );
    }
}

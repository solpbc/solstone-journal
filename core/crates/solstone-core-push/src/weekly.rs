// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Weekly heads-up notification qualification, scheduling, once-record state machine, and delivery.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use jiff::civil::{DateTime, Time};
use jiff::tz::TimeZone;
use jiff::{SignedDuration, Timestamp, ZonedDateTime};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use solstone_core_journal_io::{
    AtomicWriteError, AtomicWriteOptions, JsonWriteOptions, LockOptions, hold_lock, is_day_key,
    write_bytes_exclusive, write_json,
};
use time::OffsetDateTime;

use crate::delivery;
use crate::envelope::{Notification, format_notification_at, parse_notification_at};
use crate::history::{self, Settled};
use crate::relay::{RelayTransport, UreqRelay};
use crate::router::RecipientSnapshot;

const OWNER_ONLY_MODE: u32 = 0o600;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OnceState {
    Pending,
    Retry,
    Done,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct WeeklyHeadsUpRecord {
    pub version: u32,
    pub week: String,
    pub state: OnceState,
    pub due: String,
    #[serde(default)]
    pub reselect: bool,
    #[serde(default)]
    pub failed: Vec<String>,
}

fn heads_up_dir(journal: &Path) -> PathBuf {
    journal.join("health/weekly-heads-up")
}

fn record_path(journal: &Path, week: &str) -> PathBuf {
    heads_up_dir(journal).join(format!("{week}.json"))
}

fn lock_path(journal: &Path) -> PathBuf {
    journal.join("health/weekly-heads-up.lock")
}

const EXPERIENCE_ONLY_RECENCY_DAYS: i64 = 14;

/// Whether the week starting at `day` ended within
/// `EXPERIENCE_ONLY_RECENCY_DAYS` of `now` in the owner's timezone. Keeps
/// startup/reconnect scans from sending retroactive notifications for old
/// pre-upgrade weeks whose JSON held `memories: []`.
fn is_recent_week(journal: &Path, day: &str, now: OffsetDateTime) -> bool {
    let Some(start) = solstone_core_time::parse_day(day) else {
        return false;
    };
    let Ok(week_end) = start.checked_add(jiff::Span::new().days(6)) else {
        return false;
    };
    let Some((_, local)) = owner_local(journal, now) else {
        return false;
    };
    let Ok(cutoff) = week_end.checked_add(jiff::Span::new().days(EXPERIENCE_ONLY_RECENCY_DAYS))
    else {
        return false;
    };
    local.date() <= cutoff
}

/// Check whether reflections/weekly/<day>.json qualifies for heads-up notification.
fn qualifies(journal: &Path, day: &str, now: OffsetDateTime) -> bool {
    let week_file = journal.join(format!("reflections/weekly/{day}.json"));
    let content = match fs::read_to_string(&week_file) {
        Ok(c) => c,
        Err(_) => return false,
    };
    let Ok(json_val) = serde_json::from_str::<Value>(&content) else {
        return false;
    };
    // Both live completions and scans can see an older finish during replacement.
    if json_val["silent"] == true
        || solstone_core_journal_io::week_publication_pending(journal, day)
    {
        return false;
    }
    let Some(memories) = json_val.get("memories").and_then(Value::as_array) else {
        return false;
    };
    if !memories.is_empty() {
        return true;
    }
    if !is_recent_week(journal, day, now) {
        return false;
    }
    match solstone_core_facets::load_live_experiences_in_week(journal, day) {
        Ok(experiences) => experiences
            .iter()
            .any(solstone_core_facets::is_displayable_experience),
        Err(error) => {
            log::warn!("weekly heads-up experience check failed for {day}: {error}");
            false
        }
    }
}

/// `now` read in the owner's zone, or `None` when the instant is out of range.
fn owner_local(journal: &Path, now: OffsetDateTime) -> Option<(TimeZone, ZonedDateTime)> {
    let zone = solstone_core_journal_config::owner_zone(journal);
    let nanosecond = i32::try_from(now.nanosecond()).ok()?;
    let instant = Timestamp::new(now.unix_timestamp(), nanosecond).ok()?;
    let local = instant.to_zoned_datetime(zone.clone());
    Some((zone, local))
}

/// The instant `target` names, or `now` when it is out of range.
fn as_offset_date_time(target: &ZonedDateTime, now: OffsetDateTime) -> OffsetDateTime {
    OffsetDateTime::from_unix_timestamp_nanos(target.timestamp().as_nanosecond()).unwrap_or(now)
}

/// The first instant with the wall-clock `target` in `zone`, or an hour after
/// `local` when the clocks skip it.
fn resolve_local(
    zone: &TimeZone,
    target: DateTime,
    local: &ZonedDateTime,
) -> Option<ZonedDateTime> {
    match solstone_core_time::from_local(zone, target).earliest() {
        Some(resolved) => Some(resolved),
        None => local.checked_add(SignedDuration::from_hours(1)).ok(),
    }
}

/// Compute the initial due timestamp according to the [09:00:00, 21:00:00) owner_zone window.
pub(crate) fn initial_due(journal: &Path, now: OffsetDateTime) -> OffsetDateTime {
    let Some((zone, local)) = owner_local(journal, now) else {
        return now;
    };

    let local_time = local.time();
    let start_window = Time::constant(9, 0, 0, 0);
    let end_window = Time::constant(21, 0, 0, 0);

    if local_time >= start_window && local_time < end_window {
        return now;
    }

    let target_date = if local_time < start_window {
        local.date()
    } else {
        let Ok(tomorrow) = local.date().tomorrow() else {
            return now;
        };
        tomorrow
    };

    let target_naive = target_date.to_datetime(start_window);
    let Some(target_local) = resolve_local(&zone, target_naive, &local) else {
        return now;
    };
    as_offset_date_time(&target_local, now)
}

/// Compute the retry due timestamp at the next clock-hour boundary strictly after the attempt.
pub(crate) fn retry_due(journal: &Path, now: OffsetDateTime) -> OffsetDateTime {
    let Some((zone, local)) = owner_local(journal, now) else {
        return now;
    };

    let Ok(next_hour_naive) = local
        .date()
        .at(local.hour(), 0, 0, 0)
        .checked_add(SignedDuration::from_hours(1))
    else {
        return now;
    };

    let start_window = Time::constant(9, 0, 0, 0);
    let end_window = Time::constant(21, 0, 0, 0);

    let candidate_time = next_hour_naive.time();

    let target_naive = if candidate_time >= start_window && candidate_time < end_window {
        next_hour_naive
    } else {
        let next_day = if candidate_time < start_window {
            next_hour_naive.date()
        } else {
            let Ok(tomorrow) = next_hour_naive.date().tomorrow() else {
                return now;
            };
            tomorrow
        };
        next_day.to_datetime(start_window)
    };

    let Some(target_local) = resolve_local(&zone, target_naive, &local) else {
        return now;
    };
    as_offset_date_time(&target_local, now)
}

pub fn observe(journal: &Path, portal: &str, name: &str, day: &str, now: OffsetDateTime) {
    observe_with_transport(journal, portal, name, day, now, &UreqRelay::default());
}

pub(crate) fn observe_with_transport(
    journal: &Path,
    portal: &str,
    name: &str,
    day: &str,
    now: OffsetDateTime,
    transport: &dyn RelayTransport,
) {
    if name != "weekly_reflection" || !is_day_key(day) {
        return;
    }

    if !qualifies(journal, day, now) {
        return;
    }

    let dir = heads_up_dir(journal);
    let _ = fs::create_dir_all(&dir);

    let path = record_path(journal, day);
    if path.exists() {
        return;
    }
    let Some(_claim) = crate::history::try_claim_weekly(journal, day) else {
        return;
    };

    let due_time = initial_due(journal, now);
    let due_str = format_notification_at(due_time);

    // Stage in history BEFORE writing the weekly once-record so a history failure
    // leaves no orphaned Pending file that a later poll would silently close.
    // The recipient set is chosen here, whether the week is already due or not.
    let (target_state, should_deliver) = match delivery::weekly_snapshot(journal) {
        RecipientSnapshot::Unreadable => {
            if history::ensure_weekly(journal, day, now, true).is_err() {
                log::warn!("weekly heads-up history ensure failed for {day}; will retry");
                return;
            }
            (OnceState::Done, false)
        }
        RecipientSnapshot::Selected(hashes) => {
            if history::stage_weekly(journal, day, hashes, &due_str, now).is_err() {
                log::warn!("weekly heads-up history stage failed for {day}; will retry");
                return;
            }
            (OnceState::Pending, true)
        }
        RecipientSnapshot::NoneRegistered => {
            if history::stage_weekly(journal, day, Vec::new(), &due_str, now).is_err() {
                log::warn!("weekly heads-up history stage failed for {day}; will retry");
                return;
            }
            (OnceState::Pending, true)
        }
    };

    let lock = match hold_lock(
        lock_path(journal),
        LockOptions {
            mode: Some(OWNER_ONLY_MODE),
            ..LockOptions::default()
        },
    ) {
        Ok(l) => l,
        Err(_) => return,
    };

    if path.exists() {
        return;
    }

    let initial_record = WeeklyHeadsUpRecord {
        version: 1,
        week: day.to_owned(),
        state: target_state,
        due: due_str,
        reselect: false,
        failed: Vec::new(),
    };

    let record_bytes = match serde_json::to_vec_pretty(&initial_record) {
        Ok(b) => b,
        Err(_) => return,
    };

    match write_bytes_exclusive(
        &path,
        &record_bytes,
        AtomicWriteOptions {
            mode: Some(OWNER_ONLY_MODE),
        },
    ) {
        Ok(()) => {}
        Err(AtomicWriteError::Io { source, .. })
            if source.kind() == io::ErrorKind::AlreadyExists =>
        {
            return;
        }
        Err(_) => return,
    }

    drop(lock);
    if !should_deliver || now < due_time {
        return;
    }
    // Poll claims this week for itself. The create-file claim has to be gone
    // before that, or the already-due send never starts.
    drop(_claim);
    deliver_due_record(journal, portal, &path, now, transport);
}

pub fn poll(journal: &Path, portal: &str, now: OffsetDateTime) {
    poll_with_transport(journal, portal, now, &UreqRelay::default());
}

fn owner_notification(journal: &Path, id: &str, now: OffsetDateTime) -> Option<Notification> {
    let item = history::notice_copy(journal, id)?;
    Some(Notification {
        at: now,
        kind: item.kind,
        title: item.title,
        body: item.body,
        open: item.target,
    })
}

pub(crate) fn poll_with_transport(
    journal: &Path,
    portal: &str,
    now: OffsetDateTime,
    transport: &dyn RelayTransport,
) {
    history::sweep_owner_pending(journal, now);
    delivery::dispatch_due_owners(journal, portal, now, transport, &|id| {
        owner_notification(journal, id, now)
    });
    let dir = heads_up_dir(journal);
    let Ok(entries) = fs::read_dir(&dir) else {
        return;
    };
    let paths: Vec<PathBuf> = entries.flatten().map(|entry| entry.path()).collect();
    for path in paths {
        deliver_due_record(journal, portal, &path, now, transport);
    }
}

fn deliver_due_record(
    journal: &Path,
    portal: &str,
    path: &Path,
    now: OffsetDateTime,
    transport: &dyn RelayTransport,
) {
    let Some(preview) = read_weekly_record(path) else {
        return;
    };
    if preview.state == OnceState::Done
        || solstone_core_journal_io::week_publication_pending(journal, &preview.week)
    {
        return;
    }
    let Some(due_dt) = parse_notification_at(&preview.due) else {
        return;
    };
    if now < due_dt {
        return;
    }
    let Some(_claim) = crate::history::try_claim_weekly(journal, &preview.week) else {
        return;
    };
    let _lock = match hold_lock(
        lock_path(journal),
        LockOptions {
            mode: Some(OWNER_ONLY_MODE),
            ..LockOptions::default()
        },
    ) {
        Ok(lock) => lock,
        Err(_) => return,
    };
    let Some(record) = read_weekly_record(path) else {
        return;
    };
    if record.state == OnceState::Done {
        return;
    }
    let Some(due_dt) = parse_notification_at(&record.due) else {
        return;
    };
    if now < due_dt {
        return;
    }
    drop(_lock);
    if record.reselect {
        mark_done(journal, path, &record);
        return;
    }
    match history::week_choice(journal, &record.week, now) {
        history::WeekChoice::Unreadable | history::WeekChoice::Wait(_) => {}
        history::WeekChoice::Close(pending_id) => {
            if let Some(id) = pending_id {
                history::cancel_send(journal, &id, now);
            }
            // One quiet history row, and no recipient lookup. A deleted episode stays deleted.
            if history::ensure_weekly(journal, &record.week, now, false).is_err() {
                return;
            }
            mark_done(journal, path, &record);
        }
        history::WeekChoice::Send(id) => {
            match history::ensure_weekly(journal, &record.week, now, true) {
                Err(()) => return,
                Ok(history::WeeklyEnsure::Retired) => {
                    history::cancel_send(journal, &id, now);
                    mark_done(journal, path, &record);
                    return;
                }
                Ok(history::WeeklyEnsure::Active(committed_id)) if committed_id != id => {
                    history::cancel_send(journal, &id, now);
                    mark_done(journal, path, &record);
                    return;
                }
                Ok(history::WeeklyEnsure::Active(_)) => {}
            }
            settle_week(journal, portal, path, &record, &id, now, transport);
        }
    }
}

fn settle_week(
    journal: &Path,
    portal: &str,
    path: &Path,
    record: &WeeklyHeadsUpRecord,
    id: &str,
    now: OffsetDateTime,
    transport: &dyn RelayTransport,
) {
    let notification = weekly_notification(&record.week, now);
    let settled = delivery::dispatch_id(
        journal,
        portal,
        id,
        &notification,
        now,
        transport,
        Some(retry_due(journal, now)),
    );
    match settled {
        Settled::Busy => {}
        Settled::Retry { due, hashes } => write_retry(journal, path, record, due, hashes),
        Settled::Done => mark_done(journal, path, record),
    }
}

fn weekly_notification(day: &str, now: OffsetDateTime) -> Notification {
    Notification {
        at: now,
        kind: "weekly".to_owned(),
        title: "your week is ready".to_owned(),
        body: String::new(),
        open: Some(format!("/app/home/week/{day}")),
    }
}

fn write_retry(
    journal: &Path,
    path: &Path,
    record: &WeeklyHeadsUpRecord,
    due: String,
    hashes: Vec<String>,
) {
    let Ok(_lock) = hold_lock(
        lock_path(journal),
        LockOptions {
            mode: Some(OWNER_ONLY_MODE),
            ..LockOptions::default()
        },
    ) else {
        return;
    };
    if read_weekly_record(path).is_some_and(|current| current.state == OnceState::Done) {
        return;
    }
    let mut updated = record.clone();
    updated.state = OnceState::Retry;
    updated.reselect = false;
    updated.failed = hashes;
    updated.due = due;
    let _ = write_json(
        path,
        &updated,
        JsonWriteOptions {
            mode: Some(OWNER_ONLY_MODE),
            ..JsonWriteOptions::default()
        },
    );
}

fn mark_done(journal: &Path, path: &Path, record: &WeeklyHeadsUpRecord) {
    let Ok(_lock) = hold_lock(
        lock_path(journal),
        LockOptions {
            mode: Some(OWNER_ONLY_MODE),
            ..LockOptions::default()
        },
    ) else {
        return;
    };
    if read_weekly_record(path).is_some_and(|current| current.state == OnceState::Done) {
        return;
    }
    let mut updated = record.clone();
    updated.state = OnceState::Done;
    updated.reselect = false;
    let _ = write_json(
        path,
        &updated,
        JsonWriteOptions {
            mode: Some(OWNER_ONLY_MODE),
            ..JsonWriteOptions::default()
        },
    );
}

fn read_weekly_record(path: &Path) -> Option<WeeklyHeadsUpRecord> {
    if path.extension().and_then(|extension| extension.to_str()) != Some("json") {
        return None;
    }
    let content = fs::read_to_string(path).ok()?;
    serde_json::from_str(&content).ok()
}

pub fn next_due(journal: &Path, now: OffsetDateTime) -> Option<OffsetDateTime> {
    let owner = history::earliest_owner_due(journal, now);
    let weekly = weekly_next_due(journal, now);
    match (owner, weekly) {
        (Some(owner), Some(weekly)) => Some(owner.min(weekly)),
        (Some(owner), None) => Some(owner),
        (None, Some(weekly)) => Some(weekly),
        (None, None) => None,
    }
}

fn weekly_next_due(journal: &Path, now: OffsetDateTime) -> Option<OffsetDateTime> {
    let dir = heads_up_dir(journal);
    let Ok(entries) = fs::read_dir(dir) else {
        return None;
    };

    let mut earliest: Option<OffsetDateTime> = None;

    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) != Some("json") {
            continue;
        }

        let Ok(content) = fs::read_to_string(&path) else {
            continue;
        };
        let Ok(record) = serde_json::from_str::<WeeklyHeadsUpRecord>(&content) else {
            continue;
        };

        if record.state == OnceState::Done {
            continue;
        }
        let Some(file_due) = parse_notification_at(&record.due) else {
            continue;
        };
        let wake = if solstone_core_journal_io::week_publication_pending(journal, &record.week) {
            Some(file_due.max(retry_due(journal, now)))
        } else if record.reselect {
            Some(file_due)
        } else {
            match history::week_choice(journal, &record.week, now) {
                // A past due plus a file that cannot be read would sleep zero and
                // poll again at once. Wait out the same hour a weekly retry uses.
                history::WeekChoice::Unreadable => {
                    if now < file_due {
                        Some(file_due)
                    } else {
                        now.checked_add(time::Duration::hours(1))
                    }
                }
                history::WeekChoice::Wait(instant) => Some(instant),
                history::WeekChoice::Send(_) | history::WeekChoice::Close(_) => Some(file_due),
            }
        };
        let Some(due_dt) = wake else {
            continue;
        };
        match earliest {
            Some(current) if due_dt < current => earliest = Some(due_dt),
            None => earliest = Some(due_dt),
            _ => {}
        }
    }

    earliest
}

pub fn scan(journal: &Path, portal: &str, now: OffsetDateTime) {
    scan_with_transport(journal, portal, now, &UreqRelay::default());
}

pub(crate) fn scan_with_transport(
    journal: &Path,
    portal: &str,
    now: OffsetDateTime,
    transport: &dyn RelayTransport,
) {
    let talents_dir = journal.join("talents/weekly_reflection");
    let Ok(entries) = fs::read_dir(&talents_dir) else {
        return;
    };

    for entry in entries.flatten() {
        let path = entry.path();
        let Some(file_name) = path.file_name().and_then(|s| s.to_str()) else {
            continue;
        };

        if !file_name.ends_with(".jsonl") || file_name.ends_with("_active.jsonl") {
            continue;
        }

        let Ok(content) = fs::read_to_string(&path) else {
            continue;
        };

        // Callable Cortex logs start with the admitted request. Earlier
        // completed logs have name/day there rather than on the finish row.
        let request = content
            .lines()
            .next()
            .and_then(|line| serde_json::from_str::<Value>(line).ok());
        for line in content.lines() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            let Ok(json_val) = serde_json::from_str::<Value>(line) else {
                continue;
            };
            if json_val.get("event").and_then(Value::as_str) == Some("finish")
                && json_val
                    .get("name")
                    .or_else(|| request.as_ref()?.get("name"))
                    .and_then(Value::as_str)
                    == Some("weekly_reflection")
                && let Some(day) = json_val
                    .get("day")
                    .or_else(|| request.as_ref()?.get("day"))
                    .and_then(Value::as_str)
                && is_day_key(day)
            {
                observe_with_transport(journal, portal, "weekly_reflection", day, now, transport);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::envelope::{PushKey, open_envelope};
    use crate::relay::{RelayFault, RelayReply};
    use base64::Engine;
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use tempfile::TempDir;
    use time::Month;

    struct MockTransport {
        calls: AtomicUsize,
        reply_status: u16,
        reply_body: Vec<u8>,
        fail_timeout: bool,
    }

    impl MockTransport {
        fn new(status: u16, body: Vec<u8>) -> Self {
            Self {
                calls: AtomicUsize::new(0),
                reply_status: status,
                reply_body: body,
                fail_timeout: false,
            }
        }
    }

    impl RelayTransport for MockTransport {
        fn post_json(
            &self,
            _url: &str,
            _body_json: &[u8],
            _bearer_token: Option<&str>,
        ) -> Result<RelayReply, RelayFault> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            if self.fail_timeout {
                return Err(RelayFault::Timeout);
            }
            Ok(RelayReply {
                status: self.reply_status,
                body: self.reply_body.clone(),
            })
        }

        fn post_bytes(
            &self,
            _url: &str,
            _headers: &[(&str, &str)],
            _body_bytes: &[u8],
        ) -> Result<u16, RelayFault> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            if self.fail_timeout {
                return Err(RelayFault::Timeout);
            }
            Ok(self.reply_status)
        }
    }

    fn setup_test_journal() -> TempDir {
        crate::test_support::phoenix_journal()
    }

    fn write_week_file(root: &Path, day: &str, memories_count: usize, sentinel: Option<&str>) {
        let dir = root.join("reflections/weekly");
        fs::create_dir_all(&dir).unwrap();
        let memories: Vec<Value> = (0..memories_count)
            .map(|i| {
                serde_json::json!({
                    "id": format!("mem-{i}"),
                    "key": format!("k-{i}"),
                    "day": day,
                    "text": sentinel.unwrap_or("test memory"),
                    "source": { "kind": "briefing", "uri": "briefing:test" }
                })
            })
            .collect();
        let json = serde_json::json!({
            "version": 1,
            "week": { "start": day, "end": day },
            "memories": memories,
        });
        fs::write(
            dir.join(format!("{day}.json")),
            serde_json::to_string(&json).unwrap(),
        )
        .unwrap();
    }

    fn write_device_and_ledger(root: &Path, cid: &str, token: &str, reg_time: &str) {
        let ca_dir = root.join("link/ca");
        fs::create_dir_all(&ca_dir).unwrap();
        let ca = solstone_core_sol_link::ca::generate_ca().expect("ca");
        let spki_der = ca.spki_der().to_vec();
        let instance_id = solstone_core_sol_link::ca::jid_from_spki(&spki_der).expect("jid");
        fs::write(ca_dir.join("cert.pem"), ca.certificate_pem()).unwrap();
        fs::write(ca_dir.join("private.pem"), ca.private_key_pem()).unwrap();
        fs::write(
            root.join("link/state.json"),
            format!(r#"{{"instance_id":"{instance_id}","home_label":"Test Home"}}"#),
        )
        .unwrap();

        let mut ledger = solstone_core_sol_link::ledger::AuthorizationLedger::new(root);
        let entry = solstone_core_sol_link::ledger::ClientEntry::new(
            cid,
            "Test Device",
            "2026-08-01T00:00:00Z",
            "inst-1",
            solstone_core_sol_link::ledger::ClientRole::Roleless,
        );
        let _ = ledger.add(entry);

        let reg = serde_json::json!({
            "version": 2,
            "devices": [
                {
                    "platform": "ios",
                    "cid": cid,
                    "device_token": token,
                    "bundle_id": "com.solstone.test",
                    "environment": "development",
                    "push_key": "KioqKioqKioqKioqKioqKioqKioqKioqKioqKioqKio",
                    "registered_at": reg_time
                }
            ]
        });
        fs::write(
            root.join("config/push-registry.json"),
            serde_json::to_string(&reg).unwrap(),
        )
        .unwrap();
    }

    fn utc_dt(year: i32, month: u8, day: u8, hour: u8, minute: u8, second: u8) -> OffsetDateTime {
        let month = Month::try_from(month).expect("valid month");
        let date = time::Date::from_calendar_date(year, month, day).expect("valid date");
        let time = time::Time::from_hms(hour, minute, second).expect("valid time");
        OffsetDateTime::new_utc(date, time)
    }

    #[test]
    fn test_zone_window_and_due_calculations() {
        let root = setup_test_journal();

        // 2026-08-16 03:15 MST = 2026-08-16T10:15:00Z -> due 2026-08-16T16:00:00Z (09:00 MST)
        let t1 = utc_dt(2026, 8, 16, 10, 15, 0);
        let due1 = initial_due(root.path(), t1);
        assert_eq!(format_notification_at(due1), "2026-08-16T16:00:00Z");

        // 2026-08-16 09:00:00 MST = 2026-08-16T16:00:00Z -> due now
        let t2 = utc_dt(2026, 8, 16, 16, 0, 0);
        let due2 = initial_due(root.path(), t2);
        assert_eq!(format_notification_at(due2), "2026-08-16T16:00:00Z");

        // 2026-08-16 14:00 MST = 2026-08-16T21:00:00Z -> due now
        let t3 = utc_dt(2026, 8, 16, 21, 0, 0);
        let due3 = initial_due(root.path(), t3);
        assert_eq!(format_notification_at(due3), "2026-08-16T21:00:00Z");

        // 2026-08-16 21:00:00 MST = 2026-08-17T04:00:00Z -> due next day 09:00 MST = 2026-08-17T16:00:00Z
        let t4 = utc_dt(2026, 8, 17, 4, 0, 0);
        let due4 = initial_due(root.path(), t4);
        assert_eq!(format_notification_at(due4), "2026-08-17T16:00:00Z");

        // 2026-08-16 22:30 MST = 2026-08-17T05:30:00Z -> due next day 09:00 MST = 2026-08-17T16:00:00Z
        let t5 = utc_dt(2026, 8, 17, 5, 30, 0);
        let due5 = initial_due(root.path(), t5);
        assert_eq!(format_notification_at(due5), "2026-08-17T16:00:00Z");

        // Failure at 2026-08-16 14:30 MST = 2026-08-16T21:30:00Z -> retry at 15:00 MST = 2026-08-16T22:00:00Z
        let r1 = utc_dt(2026, 8, 16, 21, 30, 0);
        let retry1 = retry_due(root.path(), r1);
        assert_eq!(format_notification_at(retry1), "2026-08-16T22:00:00Z");

        // Failure at 2026-08-16 20:30 MST = 2026-08-17T03:30:00Z -> retry at next day 09:00 MST = 2026-08-17T16:00:00Z
        let r2 = utc_dt(2026, 8, 17, 3, 30, 0);
        let retry2 = retry_due(root.path(), r2);
        assert_eq!(format_notification_at(retry2), "2026-08-17T16:00:00Z");
    }

    #[test]
    fn test_qualification_and_non_qualifying() {
        let root = setup_test_journal();
        let transport = MockTransport::new(200, vec![]);
        let now = utc_dt(2026, 8, 16, 21, 0, 0);

        // Missing week file
        observe_with_transport(
            root.path(),
            "https://portal.test",
            "weekly_reflection",
            "20260809",
            now,
            &transport,
        );
        assert!(!record_path(root.path(), "20260809").exists());

        // Empty memories
        write_week_file(root.path(), "20260809", 0, None);
        observe_with_transport(
            root.path(),
            "https://portal.test",
            "weekly_reflection",
            "20260809",
            now,
            &transport,
        );
        assert!(!record_path(root.path(), "20260809").exists());

        // Name mismatch
        write_week_file(root.path(), "20260809", 2, None);
        observe_with_transport(
            root.path(),
            "https://portal.test",
            "other_talent",
            "20260809",
            now,
            &transport,
        );
        assert!(!record_path(root.path(), "20260809").exists());

        // Invalid day format
        observe_with_transport(
            root.path(),
            "https://portal.test",
            "weekly_reflection",
            "2026080",
            now,
            &transport,
        );
        assert!(!record_path(root.path(), "2026080").exists());
    }

    #[test]
    fn test_heads_up_envelope_privacy_and_delivery() {
        let root = setup_test_journal();
        let cid = "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        let token = "0123456789abcdef";
        let reg_time = "2026-08-10T12:00:00Z";
        write_device_and_ledger(root.path(), cid, token, reg_time);

        let sentinel = "TOP_SECRET_MEMORIES_CONTENT_SENTINEL";
        write_week_file(root.path(), "20260809", 1, Some(sentinel));

        // Setup transport returning relay enrollment + dispatch responses
        let enroll_resp = serde_json::json!({
            "token": "valid_bearer_token",
            "token_type": "Bearer",
            "instance_id": solstone_core_sol_link::committed::load_committed_identity(root.path()).unwrap().instance_id()
        });
        let dispatch_resp = serde_json::json!({
            "results": [
                { "token": token, "outcome": "sent" }
            ]
        });

        struct MultiTransport {
            calls: AtomicUsize,
            enroll_body: Vec<u8>,
            dispatch_body: Vec<u8>,
            dispatched_envelope: Mutex<Option<String>>,
        }

        impl RelayTransport for MultiTransport {
            fn post_json(
                &self,
                url: &str,
                body: &[u8],
                _token: Option<&str>,
            ) -> Result<RelayReply, RelayFault> {
                self.calls.fetch_add(1, Ordering::SeqCst);
                if url.ends_with("/relay-token") {
                    Ok(RelayReply {
                        status: 200,
                        body: self.enroll_body.clone(),
                    })
                } else {
                    let parsed: Value = serde_json::from_slice(body).unwrap();
                    let b64 = parsed["devices"][0]["envelope"]
                        .as_str()
                        .unwrap()
                        .to_owned();
                    *self.dispatched_envelope.lock().unwrap() = Some(b64);
                    Ok(RelayReply {
                        status: 200,
                        body: self.dispatch_body.clone(),
                    })
                }
            }

            fn post_bytes(
                &self,
                _url: &str,
                _headers: &[(&str, &str)],
                _body: &[u8],
            ) -> Result<u16, RelayFault> {
                Ok(200)
            }
        }

        let transport = MultiTransport {
            calls: AtomicUsize::new(0),
            enroll_body: serde_json::to_vec(&enroll_resp).unwrap(),
            dispatch_body: serde_json::to_vec(&dispatch_resp).unwrap(),
            dispatched_envelope: Mutex::new(None),
        };

        let now = utc_dt(2026, 8, 16, 21, 0, 0);
        observe_with_transport(
            root.path(),
            "https://portal.test",
            "weekly_reflection",
            "20260809",
            now,
            &transport,
        );

        let calls = transport.calls.load(Ordering::SeqCst);
        let logs = root.path().join("talents/weekly_reflection");
        fs::create_dir_all(&logs).unwrap();
        fs::write(
            logs.join("1786800000000.jsonl"),
            r#"{"name":"weekly_reflection","day":"20260809"}
{"event":"finish"}
"#,
        )
        .unwrap();
        scan_with_transport(root.path(), "https://portal.test", now, &transport);
        assert_eq!(transport.calls.load(Ordering::SeqCst), calls);
        let rec_path = record_path(root.path(), "20260809");
        assert!(rec_path.exists());
        let rec_content = fs::read_to_string(&rec_path).unwrap();
        let record: WeeklyHeadsUpRecord = serde_json::from_str(&rec_content).unwrap();
        assert_eq!(record.state, OnceState::Done);

        // Assert record bytes contain NO tokens, endpoints, keys, or sentinel
        assert!(!rec_content.contains(sentinel));
        assert!(!rec_content.contains(token));
        assert!(!rec_content.contains("KioqKio"));

        // Assert envelope contents
        let envelope_b64 = transport
            .dispatched_envelope
            .lock()
            .unwrap()
            .clone()
            .unwrap();
        let envelope_bytes = base64::engine::general_purpose::URL_SAFE_NO_PAD
            .decode(envelope_b64)
            .unwrap();
        let key = PushKey::from_base64url("KioqKioqKioqKioqKioqKioqKioqKioqKioqKioqKio").unwrap();
        let notif = open_envelope(&key, &envelope_bytes).expect("open envelope");
        assert_eq!(notif.kind, "weekly");
        assert_eq!(notif.title, "your week is ready");
        assert_eq!(notif.body, "");
        let stored_history: Value = serde_json::from_slice(
            &fs::read(root.path().join("health/notifications.json")).unwrap(),
        )
        .unwrap();
        let committed_id = stored_history["items"][0]["id"].as_str().unwrap();
        assert_eq!(
            stored_history["items"][0]["target"],
            "/app/home/week/20260809"
        );
        let expected_open = if cfg!(feature = "sealed-notice-links") {
            format!("/app/notifications/{committed_id}")
        } else {
            "/app/home/week/20260809".to_owned()
        };
        assert_eq!(notif.open.as_deref(), Some(expected_open.as_str()));
        assert_eq!(notif.at, now);

        // Second observe is a no-op
        let calls_before = transport.calls.load(Ordering::SeqCst);
        observe_with_transport(
            root.path(),
            "https://portal.test",
            "weekly_reflection",
            "20260809",
            now,
            &transport,
        );
        assert_eq!(transport.calls.load(Ordering::SeqCst), calls_before);

        // Poll is a no-op
        poll_with_transport(root.path(), "https://portal.test", now, &transport);
        assert_eq!(transport.calls.load(Ordering::SeqCst), calls_before);
    }

    #[test]
    fn test_deferred_schedule_and_poll() {
        let root = setup_test_journal();
        let cid = "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        let token = "0123456789abcdef";
        let reg_time = "2026-08-10T12:00:00Z";
        write_device_and_ledger(root.path(), cid, token, reg_time);
        write_week_file(root.path(), "20260809", 1, None);

        let enroll_resp = serde_json::json!({
            "token": "valid_bearer_token",
            "token_type": "Bearer",
            "instance_id": solstone_core_sol_link::committed::load_committed_identity(root.path()).unwrap().instance_id()
        });
        let dispatch_resp = serde_json::json!({
            "results": [
                { "token": token, "outcome": "sent" }
            ]
        });

        struct TestTransport {
            calls: AtomicUsize,
            enroll_body: Vec<u8>,
            dispatch_body: Vec<u8>,
        }

        impl RelayTransport for TestTransport {
            fn post_json(
                &self,
                url: &str,
                _body: &[u8],
                _token: Option<&str>,
            ) -> Result<RelayReply, RelayFault> {
                self.calls.fetch_add(1, Ordering::SeqCst);
                if url.ends_with("/relay-token") {
                    Ok(RelayReply {
                        status: 200,
                        body: self.enroll_body.clone(),
                    })
                } else {
                    Ok(RelayReply {
                        status: 200,
                        body: self.dispatch_body.clone(),
                    })
                }
            }

            fn post_bytes(
                &self,
                _url: &str,
                _headers: &[(&str, &str)],
                _body: &[u8],
            ) -> Result<u16, RelayFault> {
                Ok(200)
            }
        }

        let transport = TestTransport {
            calls: AtomicUsize::new(0),
            enroll_body: serde_json::to_vec(&enroll_resp).unwrap(),
            dispatch_body: serde_json::to_vec(&dispatch_resp).unwrap(),
        };

        // Trigger at 03:15 MST = 2026-08-16T10:15:00Z -> pending, no send
        let t1 = utc_dt(2026, 8, 16, 10, 15, 0);
        observe_with_transport(
            root.path(),
            "https://portal.test",
            "weekly_reflection",
            "20260809",
            t1,
            &transport,
        );

        assert_eq!(transport.calls.load(Ordering::SeqCst), 0);
        let rec: WeeklyHeadsUpRecord = serde_json::from_str(
            &fs::read_to_string(record_path(root.path(), "20260809")).unwrap(),
        )
        .unwrap();
        assert_eq!(rec.state, OnceState::Pending);
        assert_eq!(rec.due, "2026-08-16T16:00:00Z");

        // Next due check
        assert_eq!(
            format_notification_at(next_due(root.path(), t1).unwrap()),
            "2026-08-16T16:00:00Z"
        );

        // Poll before due at 15:59:59Z -> no send
        let t_before = utc_dt(2026, 8, 16, 15, 59, 59);
        poll_with_transport(root.path(), "https://portal.test", t_before, &transport);
        assert_eq!(transport.calls.load(Ordering::SeqCst), 0);

        // Poll at 16:00:00Z -> sends once
        let t_due = utc_dt(2026, 8, 16, 16, 0, 0);
        poll_with_transport(root.path(), "https://portal.test", t_due, &transport);
        assert!(transport.calls.load(Ordering::SeqCst) > 0);

        let rec2: WeeklyHeadsUpRecord = serde_json::from_str(
            &fs::read_to_string(record_path(root.path(), "20260809")).unwrap(),
        )
        .unwrap();
        assert_eq!(rec2.state, OnceState::Done);
        assert_eq!(next_due(root.path(), t_due), None);
    }

    #[test]
    fn test_retry_and_partial_failure() {
        let root = setup_test_journal();
        let cid = "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        let token1 = "0123456789abcdef";
        let token2 = "fedcba9876543210";
        let reg_time = "2026-08-10T12:00:00Z";

        let ca_dir = root.path().join("link/ca");
        fs::create_dir_all(&ca_dir).unwrap();
        let ca = solstone_core_sol_link::ca::generate_ca().expect("ca");
        let spki_der = ca.spki_der().to_vec();
        let instance_id = solstone_core_sol_link::ca::jid_from_spki(&spki_der).expect("jid");
        fs::write(ca_dir.join("cert.pem"), ca.certificate_pem()).unwrap();
        fs::write(ca_dir.join("private.pem"), ca.private_key_pem()).unwrap();
        fs::write(
            root.path().join("link/state.json"),
            format!(r#"{{"instance_id":"{instance_id}","home_label":"Test Home"}}"#),
        )
        .unwrap();

        let mut ledger = solstone_core_sol_link::ledger::AuthorizationLedger::new(root.path());
        let entry = solstone_core_sol_link::ledger::ClientEntry::new(
            cid,
            "Test Device",
            "2026-08-01T00:00:00Z",
            "inst-1",
            solstone_core_sol_link::ledger::ClientRole::Roleless,
        );
        let _ = ledger.add(entry);

        let reg = serde_json::json!({
            "version": 2,
            "devices": [
                {
                    "platform": "ios",
                    "cid": cid,
                    "device_token": token1,
                    "bundle_id": "com.solstone.test",
                    "environment": "development",
                    "push_key": "KioqKioqKioqKioqKioqKioqKioqKioqKioqKioqKio",
                    "registered_at": reg_time
                },
                {
                    "platform": "ios",
                    "cid": cid,
                    "device_token": token2,
                    "bundle_id": "com.solstone.test",
                    "environment": "development",
                    "push_key": "KioqKioqKioqKioqKioqKioqKioqKioqKioqKioqKio",
                    "registered_at": reg_time
                }
            ]
        });
        fs::write(
            root.path().join("config/push-registry.json"),
            serde_json::to_string(&reg).unwrap(),
        )
        .unwrap();
        write_week_file(root.path(), "20260809", 1, None);

        let enroll_resp = serde_json::json!({
            "token": "valid_bearer_token",
            "token_type": "Bearer",
            "instance_id": instance_id
        });

        // First attempt: token1 fails, token2 sent
        let dispatch_resp1 = serde_json::json!({
            "results": [
                { "token": token1, "outcome": "failed", "reason": "relay_timeout" },
                { "token": token2, "outcome": "sent" }
            ]
        });

        // Second attempt: token1 sent
        let dispatch_resp2 = serde_json::json!({
            "results": [
                { "token": token1, "outcome": "sent" }
            ]
        });

        struct StepTransport {
            attempt: AtomicUsize,
            enroll_body: Vec<u8>,
            dispatch1_body: Vec<u8>,
            dispatch2_body: Vec<u8>,
            last_dispatch_tokens: Mutex<Vec<String>>,
        }

        impl RelayTransport for StepTransport {
            fn post_json(
                &self,
                url: &str,
                body: &[u8],
                _token: Option<&str>,
            ) -> Result<RelayReply, RelayFault> {
                if url.ends_with("/relay-token") {
                    Ok(RelayReply {
                        status: 200,
                        body: self.enroll_body.clone(),
                    })
                } else {
                    let att = self.attempt.fetch_add(1, Ordering::SeqCst);
                    let parsed: Value = serde_json::from_slice(body).unwrap();
                    let tokens: Vec<String> = parsed["devices"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|d| d["token"].as_str().unwrap().to_owned())
                        .collect();
                    *self.last_dispatch_tokens.lock().unwrap() = tokens;
                    if att == 0 {
                        Ok(RelayReply {
                            status: 200,
                            body: self.dispatch1_body.clone(),
                        })
                    } else {
                        Ok(RelayReply {
                            status: 200,
                            body: self.dispatch2_body.clone(),
                        })
                    }
                }
            }

            fn post_bytes(
                &self,
                _url: &str,
                _headers: &[(&str, &str)],
                _body: &[u8],
            ) -> Result<u16, RelayFault> {
                Ok(200)
            }
        }

        let transport = StepTransport {
            attempt: AtomicUsize::new(0),
            enroll_body: serde_json::to_vec(&enroll_resp).unwrap(),
            dispatch1_body: serde_json::to_vec(&dispatch_resp1).unwrap(),
            dispatch2_body: serde_json::to_vec(&dispatch_resp2).unwrap(),
            last_dispatch_tokens: Mutex::new(Vec::new()),
        };

        // 14:30 MST = 21:30 UTC -> initial attempt
        let t1 = utc_dt(2026, 8, 16, 21, 30, 0);
        observe_with_transport(
            root.path(),
            "https://portal.test",
            "weekly_reflection",
            "20260809",
            t1,
            &transport,
        );

        let rec: WeeklyHeadsUpRecord = serde_json::from_str(
            &fs::read_to_string(record_path(root.path(), "20260809")).unwrap(),
        )
        .unwrap();
        assert_eq!(rec.state, OnceState::Retry);
        assert!(!rec.reselect);
        assert_eq!(rec.failed.len(), 1);
        assert_eq!(rec.due, "2026-08-16T22:00:00Z");

        // Poll at 22:00:00Z -> retries ONLY the failed device
        let t2 = utc_dt(2026, 8, 16, 22, 0, 0);
        poll_with_transport(root.path(), "https://portal.test", t2, &transport);

        let tokens_in_second_attempt = transport.last_dispatch_tokens.lock().unwrap().clone();
        assert_eq!(tokens_in_second_attempt, vec![token1.to_owned()]);

        let rec2: WeeklyHeadsUpRecord = serde_json::from_str(
            &fs::read_to_string(record_path(root.path(), "20260809")).unwrap(),
        )
        .unwrap();
        assert_eq!(rec2.state, OnceState::Done);

        // One more poll does not dispatch
        let attempts_before = transport.attempt.load(Ordering::SeqCst);
        let t3 = utc_dt(2026, 8, 16, 23, 0, 0);
        poll_with_transport(root.path(), "https://portal.test", t3, &transport);
        let attempts_after = transport.attempt.load(Ordering::SeqCst);
        assert_eq!(attempts_before, attempts_after);
    }

    #[test]
    fn unparseable_week_file_writes_no_record_and_does_not_call_transport() {
        let root = setup_test_journal();
        let weekly_dir = root.path().join("reflections/weekly");
        fs::create_dir_all(&weekly_dir).unwrap();
        fs::write(weekly_dir.join("20260809.json"), "{").unwrap();

        let cid = "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        let token = "0123456789abcdef";
        let reg_time = "2026-08-10T12:00:00Z";
        write_device_and_ledger(root.path(), cid, token, reg_time);

        let transport = MockTransport::new(200, vec![]);
        // 12:00 Phoenix (in window) = 19:00 UTC
        let now = utc_dt(2026, 8, 16, 19, 0, 0);
        observe_with_transport(
            root.path(),
            "https://portal.test",
            "weekly_reflection",
            "20260809",
            now,
            &transport,
        );

        assert!(!record_path(root.path(), "20260809").exists());
        assert_eq!(transport.calls.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn missing_push_registry_qualifying_in_window_ends_done_no_transport_call() {
        let root = setup_test_journal();
        write_week_file(root.path(), "20260809", 1, None);

        let transport = MockTransport::new(200, vec![]);
        // 12:00 Phoenix (in window) = 19:00 UTC
        let now = utc_dt(2026, 8, 16, 19, 0, 0);
        observe_with_transport(
            root.path(),
            "https://portal.test",
            "weekly_reflection",
            "20260809",
            now,
            &transport,
        );

        let rec_path = record_path(root.path(), "20260809");
        assert!(rec_path.exists());
        let rec: WeeklyHeadsUpRecord =
            serde_json::from_str(&fs::read_to_string(rec_path).unwrap()).unwrap();
        assert_eq!(rec.state, OnceState::Done);
        assert_eq!(transport.calls.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn device_age_is_no_filter_and_the_ledger_is() {
        let root = setup_test_journal();
        let cid_authorized =
            "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        let cid_unauthorized =
            "sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
        let token_31_days = "11111111111111111111111111111111";
        let token_30_days = "22222222222222222222222222222222";
        let token_unauthorized = "33333333333333333333333333333333";

        write_device_and_ledger(
            root.path(),
            cid_authorized,
            token_30_days,
            "2026-07-17T19:00:00Z",
        );

        // now = 2026-08-16T19:00:00Z (12:00 Phoenix)
        let reg = serde_json::json!({
            "version": 2,
            "devices": [
                {
                    "platform": "ios",
                    "cid": cid_authorized,
                    "device_token": token_31_days,
                    "bundle_id": "com.solstone.test",
                    "environment": "development",
                    "push_key": "KioqKioqKioqKioqKioqKioqKioqKioqKioqKioqKio",
                    "registered_at": "2026-07-16T19:00:00Z"
                },
                {
                    "platform": "ios",
                    "cid": cid_authorized,
                    "device_token": token_30_days,
                    "bundle_id": "com.solstone.test",
                    "environment": "development",
                    "push_key": "KioqKioqKioqKioqKioqKioqKioqKioqKioqKioqKio",
                    "registered_at": "2026-07-17T19:00:00Z"
                },
                {
                    "platform": "ios",
                    "cid": cid_unauthorized,
                    "device_token": token_unauthorized,
                    "bundle_id": "com.solstone.test",
                    "environment": "development",
                    "push_key": "KioqKioqKioqKioqKioqKioqKioqKioqKioqKioqKio",
                    "registered_at": "2026-08-10T19:00:00Z"
                }
            ]
        });
        fs::write(
            root.path().join("config/push-registry.json"),
            serde_json::to_string(&reg).unwrap(),
        )
        .unwrap();
        write_week_file(root.path(), "20260809", 1, None);

        let instance_id = solstone_core_sol_link::committed::load_committed_identity(root.path())
            .unwrap()
            .instance_id()
            .to_owned();
        let enroll_resp = serde_json::json!({
            "token": "valid_bearer_token",
            "token_type": "Bearer",
            "instance_id": instance_id
        });
        let dispatch_resp = serde_json::json!({
            "results": [
                { "token": token_31_days, "outcome": "sent" },
                { "token": token_30_days, "outcome": "sent" }
            ]
        });

        struct CheckDeviceTransport {
            calls: AtomicUsize,
            enroll_body: Vec<u8>,
            dispatch_body: Vec<u8>,
            dispatched_tokens: Mutex<Vec<String>>,
        }

        impl RelayTransport for CheckDeviceTransport {
            fn post_json(
                &self,
                url: &str,
                body: &[u8],
                _token: Option<&str>,
            ) -> Result<RelayReply, RelayFault> {
                self.calls.fetch_add(1, Ordering::SeqCst);
                if url.ends_with("/relay-token") {
                    Ok(RelayReply {
                        status: 200,
                        body: self.enroll_body.clone(),
                    })
                } else {
                    let parsed: Value = serde_json::from_slice(body).unwrap();
                    let tokens: Vec<String> = parsed["devices"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|d| d["token"].as_str().unwrap().to_owned())
                        .collect();
                    *self.dispatched_tokens.lock().unwrap() = tokens;
                    Ok(RelayReply {
                        status: 200,
                        body: self.dispatch_body.clone(),
                    })
                }
            }

            fn post_bytes(
                &self,
                _url: &str,
                _headers: &[(&str, &str)],
                _body: &[u8],
            ) -> Result<u16, RelayFault> {
                Ok(200)
            }
        }

        let transport = CheckDeviceTransport {
            calls: AtomicUsize::new(0),
            enroll_body: serde_json::to_vec(&enroll_resp).unwrap(),
            dispatch_body: serde_json::to_vec(&dispatch_resp).unwrap(),
            dispatched_tokens: Mutex::new(Vec::new()),
        };

        let now = utc_dt(2026, 8, 16, 19, 0, 0);
        observe_with_transport(
            root.path(),
            "https://portal.test",
            "weekly_reflection",
            "20260809",
            now,
            &transport,
        );

        let rec_path = record_path(root.path(), "20260809");
        assert!(rec_path.exists());
        let rec: WeeklyHeadsUpRecord =
            serde_json::from_str(&fs::read_to_string(rec_path).unwrap()).unwrap();
        assert_eq!(rec.state, OnceState::Done);

        let sent = transport.dispatched_tokens.lock().unwrap().clone();
        assert_eq!(
            sent,
            vec![token_31_days.to_owned(), token_30_days.to_owned()]
        );
    }

    #[test]
    fn registry_directory_read_error_marks_done_and_does_not_send_after_repair() {
        let root = setup_test_journal();
        let cid = "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        let token = "0123456789abcdef";
        let reg_time = "2026-08-10T12:00:00Z";

        // Push registry is a directory -> read error
        fs::create_dir_all(root.path().join("config/push-registry.json")).unwrap();

        let ca_dir = root.path().join("link/ca");
        fs::create_dir_all(&ca_dir).unwrap();
        let ca = solstone_core_sol_link::ca::generate_ca().expect("ca");
        let spki_der = ca.spki_der().to_vec();
        let instance_id = solstone_core_sol_link::ca::jid_from_spki(&spki_der).expect("jid");
        fs::write(ca_dir.join("cert.pem"), ca.certificate_pem()).unwrap();
        fs::write(ca_dir.join("private.pem"), ca.private_key_pem()).unwrap();
        fs::write(
            root.path().join("link/state.json"),
            format!(r#"{{"instance_id":"{instance_id}","home_label":"Test Home"}}"#),
        )
        .unwrap();

        let mut ledger = solstone_core_sol_link::ledger::AuthorizationLedger::new(root.path());
        let entry = solstone_core_sol_link::ledger::ClientEntry::new(
            cid,
            "Test Device",
            "2026-08-01T00:00:00Z",
            "inst-1",
            solstone_core_sol_link::ledger::ClientRole::Roleless,
        );
        let _ = ledger.add(entry);

        write_week_file(root.path(), "20260809", 1, None);

        let enroll_resp = serde_json::json!({
            "token": "valid_bearer_token",
            "token_type": "Bearer",
            "instance_id": instance_id
        });
        let dispatch_resp = serde_json::json!({
            "results": [
                { "token": token, "outcome": "sent" }
            ]
        });

        struct RegistryErrorTransport {
            calls: AtomicUsize,
            enroll_body: Vec<u8>,
            dispatch_body: Vec<u8>,
        }

        impl RelayTransport for RegistryErrorTransport {
            fn post_json(
                &self,
                url: &str,
                _body: &[u8],
                _token: Option<&str>,
            ) -> Result<RelayReply, RelayFault> {
                self.calls.fetch_add(1, Ordering::SeqCst);
                if url.ends_with("/relay-token") {
                    Ok(RelayReply {
                        status: 200,
                        body: self.enroll_body.clone(),
                    })
                } else {
                    Ok(RelayReply {
                        status: 200,
                        body: self.dispatch_body.clone(),
                    })
                }
            }

            fn post_bytes(
                &self,
                _url: &str,
                _headers: &[(&str, &str)],
                _body: &[u8],
            ) -> Result<u16, RelayFault> {
                Ok(200)
            }
        }

        let transport = RegistryErrorTransport {
            calls: AtomicUsize::new(0),
            enroll_body: serde_json::to_vec(&enroll_resp).unwrap(),
            dispatch_body: serde_json::to_vec(&dispatch_resp).unwrap(),
        };

        // 12:30 Phoenix = 19:30 UTC -> observe during window
        let now = utc_dt(2026, 8, 16, 19, 30, 0);
        observe_with_transport(
            root.path(),
            "https://portal.test",
            "weekly_reflection",
            "20260809",
            now,
            &transport,
        );

        let rec_path = record_path(root.path(), "20260809");
        assert!(rec_path.exists());
        let rec: WeeklyHeadsUpRecord =
            serde_json::from_str(&fs::read_to_string(&rec_path).unwrap()).unwrap();
        assert_eq!(rec.state, OnceState::Done);
        assert!(!rec.reselect);
        assert_eq!(transport.calls.load(Ordering::SeqCst), 0);
        assert_eq!(next_due(root.path(), now), None);

        fs::remove_dir(root.path().join("config/push-registry.json")).unwrap();
        let reg = serde_json::json!({
            "version": 2,
            "devices": [
                {
                    "platform": "ios",
                    "cid": cid,
                    "device_token": token,
                    "bundle_id": "com.solstone.test",
                    "environment": "development",
                    "push_key": "KioqKioqKioqKioqKioqKioqKioqKioqKioqKioqKio",
                    "registered_at": reg_time
                }
            ]
        });
        fs::write(
            root.path().join("config/push-registry.json"),
            serde_json::to_string(&reg).unwrap(),
        )
        .unwrap();

        let t_later = utc_dt(2026, 8, 16, 21, 0, 0);
        poll_with_transport(root.path(), "https://portal.test", t_later, &transport);
        assert_eq!(transport.calls.load(Ordering::SeqCst), 0);
        assert_eq!(next_due(root.path(), t_later), None);
    }

    #[test]
    fn android_device_410_revoked_ends_done_later_poll_does_not_call_post_bytes() {
        let root = setup_test_journal();
        let cid = "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        let reg_time = "2026-08-10T12:00:00Z";

        let ca_dir = root.path().join("link/ca");
        fs::create_dir_all(&ca_dir).unwrap();
        let ca = solstone_core_sol_link::ca::generate_ca().expect("ca");
        let spki_der = ca.spki_der().to_vec();
        let instance_id = solstone_core_sol_link::ca::jid_from_spki(&spki_der).expect("jid");
        fs::write(ca_dir.join("cert.pem"), ca.certificate_pem()).unwrap();
        fs::write(ca_dir.join("private.pem"), ca.private_key_pem()).unwrap();
        fs::write(
            root.path().join("link/state.json"),
            format!(r#"{{"instance_id":"{instance_id}","home_label":"Test Home"}}"#),
        )
        .unwrap();

        let mut ledger = solstone_core_sol_link::ledger::AuthorizationLedger::new(root.path());
        let entry = solstone_core_sol_link::ledger::ClientEntry::new(
            cid,
            "Android Device",
            "2026-08-01T00:00:00Z",
            "inst-1",
            solstone_core_sol_link::ledger::ClientRole::Roleless,
        );
        let _ = ledger.add(entry);

        crate::vapid::create_vapid_key(root.path(), "2026-08-01T00:00:00Z".to_owned()).unwrap();

        let reg = serde_json::json!({
            "version": 2,
            "devices": [
                {
                    "platform": "android",
                    "cid": cid,
                    "endpoint": "https://push.example.com/sub/android1",
                    "p256dh": "BCVxsr7N_eNgVRqvHtD0zTZsEc6-VV-JvLexhqUzORcxaOzi6-AYWXvTBHm4bjyPjs7Vd8pZGH6SRpkNtoIAiw4",
                    "auth": "BTBZMqHH6r4Tts7J_aSIgg",
                    "push_key": "KioqKioqKioqKioqKioqKioqKioqKioqKioqKioqKio",
                    "registered_at": reg_time
                }
            ]
        });
        fs::write(
            root.path().join("config/push-registry.json"),
            serde_json::to_string(&reg).unwrap(),
        )
        .unwrap();
        write_week_file(root.path(), "20260809", 1, None);

        struct Android410Transport {
            post_bytes_calls: AtomicUsize,
        }

        impl RelayTransport for Android410Transport {
            fn post_json(
                &self,
                _url: &str,
                _body: &[u8],
                _token: Option<&str>,
            ) -> Result<RelayReply, RelayFault> {
                panic!("post_json should not be called for android web push");
            }

            fn post_bytes(
                &self,
                _url: &str,
                _headers: &[(&str, &str)],
                _body: &[u8],
            ) -> Result<u16, RelayFault> {
                self.post_bytes_calls.fetch_add(1, Ordering::SeqCst);
                Ok(410)
            }
        }

        let transport = Android410Transport {
            post_bytes_calls: AtomicUsize::new(0),
        };

        // 12:00 Phoenix = 19:00 UTC
        let now = utc_dt(2026, 8, 16, 19, 0, 0);
        observe_with_transport(
            root.path(),
            "https://portal.test",
            "weekly_reflection",
            "20260809",
            now,
            &transport,
        );

        let rec_path = record_path(root.path(), "20260809");
        assert!(rec_path.exists());
        let rec: WeeklyHeadsUpRecord =
            serde_json::from_str(&fs::read_to_string(&rec_path).unwrap()).unwrap();
        assert_eq!(rec.state, OnceState::Done);
        assert_eq!(transport.post_bytes_calls.load(Ordering::SeqCst), 1);

        // Later poll does not call post_bytes
        let later = utc_dt(2026, 8, 16, 20, 0, 0);
        poll_with_transport(root.path(), "https://portal.test", later, &transport);
        assert_eq!(transport.post_bytes_calls.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn test_scan_startup() {
        let root = setup_test_journal();
        let cid = "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        let token = "0123456789abcdef";
        let reg_time = "2026-08-10T12:00:00Z";
        write_device_and_ledger(root.path(), cid, token, reg_time);
        write_week_file(root.path(), "20260809", 1, None);

        let talents_dir = root.path().join("talents/weekly_reflection");
        fs::create_dir_all(&talents_dir).unwrap();

        // Write finished log and active log
        let log_content = "{\"event\":\"start\",\"day\":\"20260809\",\"name\":\"weekly_reflection\"}\n{\"event\":\"finish\",\"day\":\"20260809\",\"name\":\"weekly_reflection\",\"output\":\"done\"}\n";
        fs::write(talents_dir.join("1786800000000.jsonl"), log_content).unwrap();
        fs::write(talents_dir.join("1786800000000_active.jsonl"), log_content).unwrap();

        let transport = MockTransport::new(200, vec![]);
        // Now at 14:00 MST = 21:00 UTC
        let now = utc_dt(2026, 8, 16, 21, 0, 0);

        let marker = solstone_core_journal_io::week_publication_path(root.path(), "20260809");
        fs::create_dir_all(marker.parent().unwrap()).unwrap();
        fs::write(&marker, "in progress").unwrap();
        let check_silent = || {
            observe_with_transport(
                root.path(),
                "https://portal.test",
                "weekly_reflection",
                "20260809",
                now,
                &transport,
            );
            scan_with_transport(root.path(), "https://portal.test", now, &transport);
            assert!(!record_path(root.path(), "20260809").exists());
        };
        check_silent();
        fs::remove_file(marker).unwrap();
        let page = root.path().join("reflections/weekly/20260809.json");
        fs::write(&page, r#"{"silent":true,"memories":[{}]}"#).unwrap();
        check_silent();

        write_week_file(root.path(), "20260809", 1, None);
        scan_with_transport(root.path(), "https://portal.test", now, &transport);
        assert!(record_path(root.path(), "20260809").exists());
    }

    fn write_pending(root: &Path, day: &str, due: &str, state: OnceState) {
        fs::create_dir_all(heads_up_dir(root)).unwrap();
        let record = WeeklyHeadsUpRecord {
            version: 1,
            week: day.to_owned(),
            state,
            due: due.to_owned(),
            reselect: false,
            failed: Vec::new(),
        };
        fs::write(record_path(root, day), serde_json::to_vec(&record).unwrap()).unwrap();
    }

    fn history_value(root: &Path) -> Value {
        let path = root.join("health/notifications.json");
        if !path.exists() {
            return Value::Null;
        }
        serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
    }

    fn alert_rows(root: &Path) -> usize {
        history_value(root)["changes"]
            .as_array()
            .map(|changes| {
                changes
                    .iter()
                    .filter(|change| change["alert"] == true)
                    .count()
            })
            .unwrap_or(0)
    }

    #[test]
    fn pending_week_waits_during_replacement() {
        let root = setup_test_journal();
        let day = "20260809";
        let now = utc_dt(2026, 8, 16, 21, 0, 0);
        let marker = solstone_core_journal_io::week_publication_path(root.path(), day);
        fs::create_dir_all(marker.parent().unwrap()).unwrap();
        fs::write(marker, "publishing").unwrap();
        write_pending(root.path(), day, "2026-08-16T20:00:00Z", OnceState::Pending);
        let path = record_path(root.path(), day);
        deliver_due_record(
            root.path(),
            "https://portal.test",
            &path,
            now,
            &MockTransport::new(200, vec![]),
        );
        assert_eq!(read_weekly_record(&path).unwrap().state, OnceState::Pending);
        assert!(weekly_next_due(root.path(), now).unwrap() > now);
    }

    #[test]
    fn not_due_week_stays_pending_without_a_history_row() {
        let root = setup_test_journal();
        write_week_file(root.path(), "20260809", 1, None);
        let transport = MockTransport::new(200, vec![]);
        let now = utc_dt(2026, 8, 16, 10, 15, 0);
        observe_with_transport(
            root.path(),
            "https://portal.test",
            "weekly_reflection",
            "20260809",
            now,
            &transport,
        );
        let record: WeeklyHeadsUpRecord = serde_json::from_str(
            &fs::read_to_string(record_path(root.path(), "20260809")).unwrap(),
        )
        .unwrap();
        assert_eq!(record.state, OnceState::Pending);
        let history = history_value(root.path());
        assert!(
            history["items"]
                .as_array()
                .map(|items| items.is_empty())
                .unwrap_or(true)
        );
        assert!(
            history["pending"]
                .as_array()
                .map(|pending| !pending.is_empty())
                .unwrap_or(false)
        );
        assert_eq!(transport.calls.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn a_done_record_is_not_sent_again() {
        let root = setup_test_journal();
        write_pending(
            root.path(),
            "20260809",
            "2026-08-16T16:00:00Z",
            OnceState::Done,
        );
        let transport = MockTransport::new(200, vec![]);
        poll_with_transport(
            root.path(),
            "https://portal.test",
            utc_dt(2026, 8, 16, 21, 0, 0),
            &transport,
        );
        assert_eq!(transport.calls.load(Ordering::SeqCst), 0);
        assert!(history_value(root.path()).is_null());
    }

    #[test]
    fn corrupt_history_does_not_deliver_or_finish_the_week() {
        let root = setup_test_journal();
        write_pending(
            root.path(),
            "20260809",
            "2026-08-16T16:00:00Z",
            OnceState::Pending,
        );
        fs::create_dir_all(root.path().join("health")).unwrap();
        fs::write(root.path().join("health/notifications.json"), b"{").unwrap();
        let transport = MockTransport::new(200, vec![]);
        poll_with_transport(
            root.path(),
            "https://portal.test",
            utc_dt(2026, 8, 16, 21, 0, 0),
            &transport,
        );
        assert_eq!(transport.calls.load(Ordering::SeqCst), 0);
        let record: WeeklyHeadsUpRecord = serde_json::from_str(
            &fs::read_to_string(record_path(root.path(), "20260809")).unwrap(),
        )
        .unwrap();
        assert_eq!(record.state, OnceState::Pending);
        assert_eq!(
            fs::read(root.path().join("health/notifications.json")).unwrap(),
            b"{"
        );
    }

    #[test]
    fn a_pending_row_without_stored_credentials_does_not_send() {
        let root = setup_test_journal();
        let day = "20260809";
        write_pending(root.path(), day, "2026-08-16T16:00:00Z", OnceState::Pending);
        crate::history::ensure_weekly(root.path(), day, utc_dt(2026, 8, 16, 21, 0, 0), true)
            .unwrap();
        assert_eq!(
            history_value(root.path())["items"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        assert_eq!(alert_rows(root.path()), 1);
        let transport = MockTransport::new(200, vec![]);
        let now = utc_dt(2026, 8, 16, 21, 0, 0);
        poll_with_transport(root.path(), "https://portal.test", now, &transport);
        assert_eq!(transport.calls.load(Ordering::SeqCst), 0);
        let record: WeeklyHeadsUpRecord =
            serde_json::from_str(&fs::read_to_string(record_path(root.path(), day)).unwrap())
                .unwrap();
        assert_eq!(record.state, OnceState::Done);
        assert_eq!(record.due, "2026-08-16T16:00:00Z");
        assert_eq!(next_due(root.path(), now), None);
        assert_eq!(
            history_value(root.path())["items"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        assert_eq!(alert_rows(root.path()), 1);
        poll_with_transport(root.path(), "https://portal.test", now, &transport);
        assert_eq!(transport.calls.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn registry_refusal_marks_done_without_a_second_row_or_alert() {
        let root = setup_test_journal();
        let day = "20260809";
        write_pending(root.path(), day, "2026-08-16T16:00:00Z", OnceState::Pending);
        fs::write(root.path().join("config/push-registry.json"), b"{").unwrap();
        let transport = MockTransport::new(200, vec![]);
        poll_with_transport(
            root.path(),
            "https://portal.test",
            utc_dt(2026, 8, 16, 21, 30, 0),
            &transport,
        );
        assert_eq!(transport.calls.load(Ordering::SeqCst), 0);
        let record: WeeklyHeadsUpRecord =
            serde_json::from_str(&fs::read_to_string(record_path(root.path(), day)).unwrap())
                .unwrap();
        assert_eq!(record.state, OnceState::Done);
        assert!(!record.reselect);
        assert_eq!(
            history_value(root.path())["items"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        assert_eq!(alert_rows(root.path()), 0);
        assert!(
            history_value(root.path())["pending"]
                .as_array()
                .map(|pending| pending.is_empty())
                .unwrap_or(true)
        );
        poll_with_transport(
            root.path(),
            "https://portal.test",
            utc_dt(2026, 8, 16, 22, 0, 0),
            &transport,
        );
        assert_eq!(transport.calls.load(Ordering::SeqCst), 0);
        assert_eq!(
            history_value(root.path())["items"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        assert_eq!(alert_rows(root.path()), 0);
    }

    #[test]
    fn overlapping_polls_deliver_once_without_holding_locks_in_the_transport() {
        use std::sync::mpsc;
        use std::sync::{Condvar, Mutex};
        use std::time::Duration;

        let root = setup_test_journal();
        let day = "20260809";
        write_pending(root.path(), day, "2026-08-16T16:00:00Z", OnceState::Pending);
        let cid = "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        write_device_and_ledger(root.path(), cid, "0123456789abcdef", "2026-08-10T12:00:00Z");
        let now = utc_dt(2026, 8, 16, 21, 0, 0);
        let hashes = match crate::delivery::weekly_snapshot(root.path()) {
            crate::router::RecipientSnapshot::Selected(hashes) => hashes,
            other => panic!("expected a device snapshot, got {other:?}"),
        };
        crate::history::stage_weekly(root.path(), day, hashes, "2026-08-16T16:00:00Z", now)
            .unwrap();
        let release = std::sync::Arc::new((Mutex::new(false), Condvar::new()));
        let _release_on_failure = Release(release.clone());
        let (entered_tx, entered_rx) = mpsc::channel();
        let transport = std::sync::Arc::new(BlockingTransport {
            posts: AtomicUsize::new(0),
            entered: Mutex::new(Some(entered_tx)),
            release: release.clone(),
            file_ready: std::sync::atomic::AtomicBool::new(false),
            history_file: root.path().join("health/notifications.json"),
        });
        let finished = std::sync::Arc::new(AtomicUsize::new(0));
        let mut handles = Vec::new();
        for _ in 0..2 {
            let transport = transport.clone();
            let finished = finished.clone();
            let journal = root.path().to_path_buf();
            handles.push(std::thread::spawn(move || {
                poll_with_transport(&journal, "https://portal.test", now, transport.as_ref());
                finished.fetch_add(1, Ordering::SeqCst);
            }));
        }
        entered_rx
            .recv_timeout(Duration::from_secs(5))
            .expect("transport entered");
        let started = std::time::Instant::now();
        while finished.load(Ordering::SeqCst) < 1 {
            assert!(
                started.elapsed() < Duration::from_secs(5),
                "the loser did not return while the transport blocked"
            );
            std::thread::sleep(Duration::from_millis(10));
        }
        // Probe only after the losing poll has returned while the sender is still parked
        // in the transport; probing inside block_first_post() races with the loser briefly
        // locking health/notifications.lock or the weekly lock to observe the active claim.
        assert!(
            !solstone_core_journal_io::lock_is_held(root.path().join("health/notifications.lock"))
                .unwrap()
        );
        assert!(!solstone_core_journal_io::lock_is_held(lock_path(root.path())).unwrap());
        *release.0.lock().unwrap() = true;
        release.1.notify_all();
        for handle in handles {
            handle.join().unwrap();
        }
        assert!(transport.file_ready.load(Ordering::SeqCst));
        assert_eq!(
            history_value(root.path())["items"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        assert_eq!(
            history_value(root.path())["items"][0]["target"],
            "/app/home/week/20260809"
        );
        assert_eq!(alert_rows(root.path()), 1);
    }

    #[test]
    fn failed_stage_leaves_no_pending_record_and_recovers_on_next_observe() {
        let root = setup_test_journal();
        let day = "20260809";
        write_week_file(root.path(), day, 1, None);
        fs::create_dir_all(root.path().join("health")).unwrap();
        fs::write(root.path().join("health/notifications.json"), b"{").unwrap();
        let transport = MockTransport::new(200, vec![]);
        let now = utc_dt(2026, 8, 16, 10, 15, 0);
        observe_with_transport(
            root.path(),
            "https://portal.test",
            "weekly_reflection",
            day,
            now,
            &transport,
        );
        assert!(
            !record_path(root.path(), day).exists(),
            "failed stage_weekly must not leave a Pending once-record"
        );

        // Once history is healthy, a subsequent observe stages cleanly.
        fs::remove_file(root.path().join("health/notifications.json")).unwrap();
        observe_with_transport(
            root.path(),
            "https://portal.test",
            "weekly_reflection",
            day,
            now,
            &transport,
        );
        assert!(record_path(root.path(), day).exists());
        assert_eq!(
            history_value(root.path())["pending"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
    }

    #[test]
    fn retired_week_drops_pending_and_settles_done_without_sending() {
        let root = setup_test_journal();
        let day = "20260809";
        let now = utc_dt(2026, 8, 16, 21, 0, 0);
        let cid = "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        write_device_and_ledger(root.path(), cid, "0123456789abcdef", "2026-08-10T12:00:00Z");
        let hashes = match crate::delivery::weekly_snapshot(root.path()) {
            crate::router::RecipientSnapshot::Selected(hashes) => hashes,
            other => panic!("expected devices, got {other:?}"),
        };
        let id = match crate::history::ensure_weekly(root.path(), day, now, true).unwrap() {
            crate::history::WeeklyEnsure::Active(id) => id,
            crate::history::WeeklyEnsure::Retired => panic!("expected active"),
        };
        // Delete the weekly item -> moves `weekly:<day>` into `retired_episodes`.
        assert!(crate::history::testing_delete(root.path(), &id, now));
        assert!(
            history_value(root.path())["episodes"]
                .get(format!("weekly:{day}"))
                .is_none()
        );
        // Simulate a stale staged pending row and Pending once-record for the retired week.
        crate::history::testing_push_pending(
            root.path(),
            &id,
            crate::history::TestPending {
                hashes,
                starts: 0,
                recorded: false,
                due: "2026-08-16T16:00:00Z".to_owned(),
                occurrence_end: None,
                week: Some(day.to_owned()),
            },
            now,
        );
        write_pending(root.path(), day, "2026-08-16T16:00:00Z", OnceState::Pending);

        let transport = MockTransport::new(200, vec![]);
        poll_with_transport(root.path(), "https://portal.test", now, &transport);
        assert_eq!(transport.calls.load(Ordering::SeqCst), 0);
        let record: WeeklyHeadsUpRecord =
            serde_json::from_str(&fs::read_to_string(record_path(root.path(), day)).unwrap())
                .unwrap();
        assert_eq!(record.state, OnceState::Done);
        let after = history_value(root.path());
        assert!(after["items"].as_array().unwrap().is_empty());
        assert!(
            after["pending"]
                .as_array()
                .map(|rows| rows.is_empty())
                .unwrap_or(true)
        );
    }

    #[test]
    fn legacy_weekly_record_fixture_deserializes_and_unknown_fields_are_rejected() {
        let root = setup_test_journal();
        let day = "20260809";
        fs::create_dir_all(heads_up_dir(root.path())).unwrap();
        // Raw v2.0.109 fixture with `reselect: true` and `failed` hashes.
        let v2_109 = r#"{
            "version": 1,
            "week": "20260809",
            "state": "pending",
            "due": "2026-08-16T16:00:00Z",
            "reselect": true,
            "failed": ["deadbeef"]
        }"#;
        fs::write(record_path(root.path(), day), v2_109).unwrap();
        let parsed: WeeklyHeadsUpRecord = serde_json::from_str(v2_109).unwrap();
        assert!(parsed.reselect);
        assert_eq!(parsed.failed, vec!["deadbeef"]);

        // Minimal fixture omitting defaulted fields also parses cleanly.
        let minimal = r#"{
            "version": 1,
            "week": "20260809",
            "state": "pending",
            "due": "2026-08-16T16:00:00Z"
        }"#;
        let parsed_min: WeeklyHeadsUpRecord = serde_json::from_str(minimal).unwrap();
        assert!(!parsed_min.reselect);
        assert!(parsed_min.failed.is_empty());

        // Unknown fields stay rejected.
        let unknown = r#"{
            "version": 1,
            "week": "20260809",
            "state": "pending",
            "due": "2026-08-16T16:00:00Z",
            "unexpected": 1
        }"#;
        assert!(serde_json::from_str::<WeeklyHeadsUpRecord>(unknown).is_err());

        // Polling settles the legacy `reselect: true` record cleanly to Done.
        let transport = MockTransport::new(200, vec![]);
        poll_with_transport(
            root.path(),
            "https://portal.test",
            utc_dt(2026, 8, 16, 21, 0, 0),
            &transport,
        );
        let settled: WeeklyHeadsUpRecord =
            serde_json::from_str(&fs::read_to_string(record_path(root.path(), day)).unwrap())
                .unwrap();
        assert_eq!(settled.state, OnceState::Done);
        assert!(!settled.reselect);
        assert_eq!(transport.calls.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn failed_ensure_weekly_on_close_keeps_pending_record_until_history_is_writable() {
        let root = setup_test_journal();
        let day = "20260809";
        let now = utc_dt(2026, 8, 16, 21, 0, 0);
        write_pending(root.path(), day, "2026-08-16T16:00:00Z", OnceState::Pending);
        // With notifications.json absent, week_choice returns Close(None) without
        // touching the history lock sidecar; obstructing the lock sidecar as a directory
        // makes ensure_weekly fail cleanly and must leave <day>.json Pending.
        let lock_dir = root.path().join("health/notifications.lock.lock");
        fs::create_dir_all(&lock_dir).unwrap();
        let transport = MockTransport::new(200, vec![]);
        poll_with_transport(root.path(), "https://portal.test", now, &transport);
        let still_pending: WeeklyHeadsUpRecord =
            serde_json::from_str(&fs::read_to_string(record_path(root.path(), day)).unwrap())
                .unwrap();
        assert_eq!(still_pending.state, OnceState::Pending);

        // Removing the lock obstruction lets the next poll record the quiet weekly row and settle.
        fs::remove_dir(&lock_dir).unwrap();
        poll_with_transport(root.path(), "https://portal.test", now, &transport);
        let settled: WeeklyHeadsUpRecord =
            serde_json::from_str(&fs::read_to_string(record_path(root.path(), day)).unwrap())
                .unwrap();
        assert_eq!(settled.state, OnceState::Done);
        let stored = history_value(root.path());
        assert_eq!(stored["items"].as_array().unwrap().len(), 1);
        assert_eq!(
            stored["items"][0]["target"],
            format!("/app/home/week/{day}")
        );
    }

    #[test]
    fn experiences_only_week_qualifies_when_recent_and_ignores_stale_or_non_displayable() {
        let root = tempfile::tempdir().unwrap();
        let write = |rel: &str, text: &str| {
            let path = root.path().join(rel);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        };
        write("facets/personal/facet.json", r#"{"title":"Personal"}"#);
        write(
            "facets/muted/facet.json",
            r#"{"title":"Muted","muted":true}"#,
        );

        let empty_week = serde_json::json!({
            "version": 1,
            "week": {"start": "20260308", "end": "20260314"},
            "generated_at": "2026-03-15T09:00:00Z",
            "selection": {"status": "none", "model": null},
            "intro": [],
            "memories": [],
            "days": (0..7).map(|i| serde_json::json!({
                "day": format!("202603{:02}", 8 + i),
                "state": "not_on_page",
                "memory_id": null
            })).collect::<Vec<_>>(),
            "said": []
        })
        .to_string();

        let recent = OffsetDateTime::from_unix_timestamp(1773580800).unwrap(); // 2026-03-15T13:20:00Z
        let stale = OffsetDateTime::from_unix_timestamp(1775049600).unwrap(); // 2026-04-01T13:20:00Z (>14d after Mar 14)

        // Missing weekly json never qualifies, even with live experience.
        let exp = |id: &str, facet: &str, day: &str, title: &str, summary: &str, hidden: bool| {
            serde_json::json!({
                "id": id,
                "primary_facet": facet,
                "anchor_day": day,
                "started_at": format!("{}-{}-{}T10:00:00", &day[0..4], &day[4..6], &day[6..8]),
                "ended_at": format!("{}-{}-{}T11:00:00", &day[0..4], &day[4..6], &day[6..8]),
                "hidden": hidden,
                "title": title,
                "summary": summary,
            })
            .to_string()
        };
        write(
            "facets/personal/experiences/20260310.jsonl",
            &exp(
                "exp_1",
                "personal",
                "20260310",
                "Mountain hike",
                "Trail loop.",
                false,
            ),
        );
        assert!(!qualifies(root.path(), "20260308", recent));

        // Malformed weekly json never qualifies.
        write("reflections/weekly/20260308.json", "{bad");
        assert!(!qualifies(root.path(), "20260308", recent));

        write(
            "reflections/weekly/20260308.json",
            r#"{"memories":[],"silent":true}"#,
        );
        assert!(!qualifies(root.path(), "20260308", recent));

        // Valid experiences-only weekly json qualifies when recent, not when stale (>14d).
        write("reflections/weekly/20260308.json", &empty_week);
        assert!(qualifies(root.path(), "20260308", recent));
        assert!(!qualifies(root.path(), "20260308", stale));

        // Negative twins: hidden, muted, untitled+unsummarized, or outside the 7-day week.
        write(
            "facets/personal/experiences/20260310.jsonl",
            &[
                exp("exp_hidden", "personal", "20260310", "Hidden", "Out.", true),
                exp("exp_blank", "personal", "20260310", "  ", "", false),
            ]
            .join("\n"),
        );
        write(
            "facets/muted/experiences/20260310.jsonl",
            &exp("exp_muted", "muted", "20260310", "Muted", "Out.", false),
        );
        write(
            "facets/personal/experiences/20260315.jsonl",
            &exp(
                "exp_next",
                "personal",
                "20260315",
                "Next week",
                "Out of range.",
                false,
            ),
        );
        assert!(!qualifies(root.path(), "20260308", recent));
    }

    #[test]
    fn scan_fires_for_recent_experiences_only_week_and_skips_stale_one() {
        let root = setup_test_journal();
        let cid = "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        let token = "0123456789abcdef";
        let reg_time = "2026-03-01T12:00:00Z";
        write_device_and_ledger(root.path(), cid, token, reg_time);

        let write = |rel: &str, text: &str| {
            let path = root.path().join(rel);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        };
        write("facets/personal/facet.json", r#"{"title":"Personal"}"#);

        let write_exp_only_week = |sunday: &str, end: &str, exp_day: &str, exp_id: &str| {
            let iso_day = format!("{}-{}-{}", &exp_day[0..4], &exp_day[4..6], &exp_day[6..8]);
            write(
                &format!("facets/personal/experiences/{exp_day}.jsonl"),
                &serde_json::json!({
                    "id": exp_id,
                    "primary_facet": "personal",
                    "anchor_day": exp_day,
                    "started_at": format!("{iso_day}T10:00:00"),
                    "ended_at": format!("{iso_day}T11:00:00"),
                    "hidden": false,
                    "title": "Trail loop",
                    "summary": "Morning walk outside.",
                })
                .to_string(),
            );
            write(
                &format!("reflections/weekly/{sunday}.json"),
                &serde_json::json!({
                    "version": 1,
                    "week": {"start": sunday, "end": end},
                    "generated_at": "2026-03-29T09:00:00Z",
                    "selection": {"status": "none", "model": null},
                    "intro": [],
                    "memories": [],
                    "days": [
                        {"day": sunday, "state": "not_on_page", "memory_id": null}
                    ],
                    "said": []
                })
                .to_string(),
            );
            write(
                &format!("talents/weekly_reflection/{sunday}.jsonl"),
                &format!(
                    "{{\"event\":\"start\",\"day\":\"{sunday}\",\"name\":\"weekly_reflection\"}}\n\
                     {{\"event\":\"finish\",\"day\":\"{sunday}\",\"name\":\"weekly_reflection\",\"output\":\"done\"}}\n"
                ),
            );
        };

        // Stale experiences-only week (ended 2026-03-14, 18 days before 2026-04-01)
        // and recent experiences-only week (ended 2026-03-28, 4 days before 2026-04-01).
        write_exp_only_week("20260308", "20260314", "20260310", "exp_stale");
        write_exp_only_week("20260322", "20260328", "20260324", "exp_recent");

        let transport = MockTransport::new(200, Vec::new());
        // 2026-04-01 21:00 UTC = 14:00 MST (past Monday 10:00 local due time for 20260322).
        let now = utc_dt(2026, 4, 1, 21, 0, 0);
        scan_with_transport(root.path(), "https://portal.test", now, &transport);

        assert!(
            !record_path(root.path(), "20260308").exists(),
            "stale experiences-only week must not create a retroactive push record on scan"
        );
        assert!(
            record_path(root.path(), "20260322").exists(),
            "recent experiences-only week must create a push record on scan"
        );
        assert!(
            transport.calls.load(Ordering::SeqCst) > 0,
            "recent experiences-only week must attempt push dispatch"
        );
    }

    struct Release(std::sync::Arc<(std::sync::Mutex<bool>, std::sync::Condvar)>);

    impl Drop for Release {
        fn drop(&mut self) {
            *self.0.0.lock().unwrap() = true;
            self.0.1.notify_all();
        }
    }

    struct BlockingTransport {
        posts: AtomicUsize,
        entered: std::sync::Mutex<Option<std::sync::mpsc::Sender<()>>>,
        release: std::sync::Arc<(std::sync::Mutex<bool>, std::sync::Condvar)>,
        file_ready: std::sync::atomic::AtomicBool,
        history_file: PathBuf,
    }

    impl RelayTransport for BlockingTransport {
        fn post_json(
            &self,
            _url: &str,
            _body: &[u8],
            _bearer_token: Option<&str>,
        ) -> Result<RelayReply, RelayFault> {
            self.block_first_post();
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
            self.block_first_post();
            Ok(200)
        }
    }

    impl BlockingTransport {
        fn block_first_post(&self) {
            if self.posts.fetch_add(1, Ordering::SeqCst) != 0 {
                return;
            }
            self.file_ready.store(
                fs::read(&self.history_file)
                    .map(|bytes| !bytes.is_empty())
                    .unwrap_or(false),
                Ordering::SeqCst,
            );
            if let Some(sender) = self.entered.lock().unwrap().take() {
                sender.send(()).unwrap();
            }
            let (lock, cv) = &*self.release;
            let mut guard = lock.lock().unwrap();
            while !*guard {
                guard = cv.wait(guard).unwrap();
            }
        }
    }
}

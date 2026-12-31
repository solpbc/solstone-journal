// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Read-only client status projection over the authorization and activity ledgers.

use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::path::Path;

use crate::ledger::{
    AcceptedSegment, AuthorizedClientsRead, ClientActivity, ClientEntry, DeviceActivityRead,
    IngestRejection, SourceRecord, TransportRefusal, parse_rfc3339_utc, read_authorized_clients,
    read_device_activity,
};
use crate::source_declarations::{self, Declaration};

pub const CLIENT_ACTIVE_MS: i64 = 30_000;
pub const CLIENT_STALE_MS: i64 = 120_000;
pub const CLIENT_FUTURE_CLOCK_DRIFT_TOLERANCE_MS: i64 = 300_000;

/// Capture freshness measures accepted-ingest age against the five-minute segment
/// seal/upload cadence with a delivery margin for upload lag. Connection freshness
/// measures `last_seen_at` against per-request liveness, so these thresholds must
/// not be merged with the connection thresholds above.
const CAPTURE_SEGMENT_CADENCE_MS: i64 = 300_000;
const CAPTURE_DELIVERY_MARGIN_MS: i64 = 60_000;
pub const CLIENT_CAPTURE_ACTIVE_MS: i64 = CAPTURE_SEGMENT_CADENCE_MS + CAPTURE_DELIVERY_MARGIN_MS;
pub const CLIENT_CAPTURE_STALE_MS: i64 = CLIENT_CAPTURE_ACTIVE_MS + CAPTURE_SEGMENT_CADENCE_MS;

/// Whether `link/devices.json` supplied activity data for an inspection.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ClientActivityState {
    Present,
    Missing,
    Unreadable,
    Malformed,
}

/// Why the authoritative client ledger could not be inspected.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ClientLedgerUnavailable {
    Unreadable,
    Malformed,
    DuplicateCid,
}

/// Result of reading the client-ledger projection.
///
/// An unavailable authorization ledger is intentionally distinct from an empty
/// client list. Activity-file failure remains visible on every variant.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ClientInspection {
    Empty {
        clients: Vec<ClientAssessment>,
        activity: ClientActivityState,
    },
    Ready {
        clients: Vec<ClientAssessment>,
        activity: ClientActivityState,
    },
    LedgerUnavailable {
        reason: ClientLedgerUnavailable,
        activity: ClientActivityState,
    },
}

/// A paired client enriched with non-authoritative connection and capture state.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClientAssessment {
    pub cid: String,
    pub client_entry: ClientEntry,
    pub last_seen_at: Option<String>,
    pub last_accepted_ingest_at: Option<String>,
    pub last_accepted_segment: Option<AcceptedSegment>,
    pub ingest_rejection: Option<IngestRejection>,
    /// Streams the door refused on this device's carriers. Never cleared by a
    /// later success: unlike a rejection streak it is a history, because the
    /// question it answers is "did this happen at all", and by the time an
    /// owner asks the carrier has usually recovered.
    pub transport_refusal: Option<TransportRefusal>,
    pub connection: ConnectionFreshness,
    pub capture_state: ClientCaptureState,
    pub capture_elapsed_ms: Option<i64>,
    pub source_delivery: BTreeMap<String, SourceDeliveryRow>,
}

impl ClientAssessment {
    /// Prefer the current name, then the pairing label, then the identifier.
    pub fn display_name(
        &self,
        descriptions: Option<&BTreeMap<String, crate::StoredClientDescription>>,
    ) -> String {
        let label = crate::current_display_label(
            &self.client_entry,
            descriptions.and_then(|map| map.get(&self.cid)),
        );
        if label.is_empty() {
            self.cid.clone()
        } else {
            label
        }
    }
}

/// Per-source delivery classification, distinct from device-level [`ClientCaptureState`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SourceDelivery {
    Current,
    NeedsAttention,
    Unknown,
}

/// Classified delivery for one source on one device.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SourceDeliveryRow {
    pub state: SourceDelivery,
    pub elapsed_ms: Option<i64>,
    pub last_accepted_ingest_at: Option<String>,
    pub last_accepted_segment: Option<AcceptedSegment>,
    pub ingest_rejection: Option<IngestRejection>,
}

/// Connection freshness derived from `last_seen_at`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ConnectionFreshness {
    Unknown,
    Known {
        state: ConnectionState,
        group: ConnectionGroup,
        elapsed_ms: Option<i64>,
        clock_skew: bool,
        label: &'static str,
        reach: ClientReach,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ConnectionState {
    Connected,
    Stale,
    Disconnected,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ConnectionGroup {
    Active,
    Stale,
    Inactive,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ClientReach {
    Active,
    Stale,
    Offline,
}

/// Capture health derived from accepted ingest activity and any active rejection.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ClientCaptureState {
    Unknown,
    NoCapture,
    Degraded,
    Active,
    Stale,
    Offline,
}

/// Build the shared paired-client projection at a caller-supplied millisecond time.
pub fn inspect_clients_at(journal_root: &Path, now_ms: i64) -> ClientInspection {
    let activity_read = read_device_activity(&journal_root.join("link").join("devices.json"));
    let activity = activity_state(&activity_read);
    match read_authorized_clients(&journal_root.join("link").join("authorized_clients.json")) {
        AuthorizedClientsRead::Missing => ClientInspection::Empty {
            clients: Vec::new(),
            activity,
        },
        AuthorizedClientsRead::Unreadable => ClientInspection::LedgerUnavailable {
            reason: ClientLedgerUnavailable::Unreadable,
            activity,
        },
        AuthorizedClientsRead::Malformed => ClientInspection::LedgerUnavailable {
            reason: ClientLedgerUnavailable::Malformed,
            activity,
        },
        AuthorizedClientsRead::DuplicateCid => ClientInspection::LedgerUnavailable {
            reason: ClientLedgerUnavailable::DuplicateCid,
            activity,
        },
        AuthorizedClientsRead::Present(entries) => {
            let live_seen = crate::live_presence::live_seen_for(journal_root);
            let declarations = source_declarations::read(journal_root).ok();
            let mut clients = entries
                .into_iter()
                .map(|entry| {
                    let live = live_seen.get(&entry.fingerprint).map(String::as_str);
                    let declaration = declarations
                        .as_ref()
                        .and_then(|rows| rows.get(&entry.fingerprint));
                    assessment_for(
                        entry,
                        activity_for(&activity_read),
                        live,
                        declaration,
                        activity,
                        now_ms,
                    )
                })
                .collect::<Vec<_>>();
            clients.sort_by(|left, right| left.cid.cmp(&right.cid));
            if clients.is_empty() {
                ClientInspection::Empty { clients, activity }
            } else {
                ClientInspection::Ready { clients, activity }
            }
        }
    }
}

/// Classify delivery evidence without inferring whether a source should be recording.
/// A recent sibling upload or heartbeat does not establish that expectation:
/// watch audio can be batched while location continues independently.
/// Only an explicit rejected upload calls for attention; old timestamps remain
/// available for an informational freshness display.
pub fn classify_source_deliveries(
    sources: &BTreeMap<String, SourceRecord>,
    _connection: &ConnectionFreshness,
    now_ms: i64,
) -> BTreeMap<String, SourceDeliveryRow> {
    classify_source_deliveries_with_declaration(sources, None, now_ms)
}

fn classify_source_deliveries_with_declaration(
    sources: &BTreeMap<String, SourceRecord>,
    declaration: Option<&Declaration>,
    now_ms: i64,
) -> BTreeMap<String, SourceDeliveryRow> {
    sources
        .iter()
        .map(|(source, record)| {
            (
                source.clone(),
                classify_source_delivery(source, record, declaration, now_ms),
            )
        })
        .collect()
}

fn classify_source_delivery(
    source_key: &str,
    record: &SourceRecord,
    declaration: Option<&Declaration>,
    now_ms: i64,
) -> SourceDeliveryRow {
    let SourceRecord::Valid(activity) = record else {
        return malformed_source_row();
    };
    let active_rejection = activity
        .ingest_rejection
        .as_ref()
        .filter(|rejection| !is_source_rejection_suppressed(source_key, rejection, declaration))
        .cloned();
    let row = SourceDeliveryRow {
        state: SourceDelivery::Unknown,
        elapsed_ms: None,
        last_accepted_ingest_at: activity.last_accepted_ingest_at.clone(),
        last_accepted_segment: activity.last_accepted_segment.clone(),
        ingest_rejection: active_rejection.clone(),
    };
    if active_rejection.is_some() {
        let elapsed_ms = activity
            .last_accepted_ingest_at
            .as_deref()
            .and_then(|value| timestamp_age_ms(value, now_ms));
        return SourceDeliveryRow {
            state: SourceDelivery::NeedsAttention,
            elapsed_ms,
            ..row
        };
    }
    let (capture_state, elapsed_ms) =
        capture_freshness(activity.last_accepted_ingest_at.as_deref(), false, now_ms);
    let row = SourceDeliveryRow { elapsed_ms, ..row };
    match capture_state {
        ClientCaptureState::Active | ClientCaptureState::Stale => SourceDeliveryRow {
            state: SourceDelivery::Current,
            ..row
        },
        ClientCaptureState::Unknown => SourceDeliveryRow {
            state: SourceDelivery::Unknown,
            ..row
        },
        ClientCaptureState::Offline | ClientCaptureState::NoCapture => row,
        // Rejection is handled above; capture_freshness(..., false, ...) never
        // returns Degraded.
        ClientCaptureState::Degraded => {
            unreachable!("capture_freshness with rejecting=false cannot return Degraded")
        }
    }
}

fn effective_omitted_at(
    declaration: &Declaration,
    expected_keys: &[&str],
) -> Option<time::OffsetDateTime> {
    let mut latest_omitted: Option<time::OffsetDateTime> = None;
    let mut saw_omitted = false;
    for key in expected_keys {
        if let Some(stamp) = declaration.omitted_at.get(*key) {
            saw_omitted = true;
            let parsed = parse_rfc3339_utc(stamp)?;
            latest_omitted = Some(match latest_omitted {
                Some(current) => current.max(parsed),
                None => parsed,
            });
        }
    }
    if saw_omitted {
        return latest_omitted;
    }
    if declaration.omitted_at_overflow {
        return None;
    }
    let baseline = declaration
        .first_declared_at
        .as_deref()
        .unwrap_or(declaration.declared_at.as_str());
    parse_rfc3339_utc(baseline)
}

fn is_source_rejection_suppressed(
    source_key: &str,
    rejection: &IngestRejection,
    declaration: Option<&Declaration>,
) -> bool {
    let Some(declaration) = declaration else {
        return false;
    };
    if declaration.sources.len() >= source_declarations::MAX_ENTRIES {
        return false;
    }
    let Some(expected_keys) = source_declarations::declaration_keys_for_ingest_source(source_key)
    else {
        return false;
    };
    if declaration
        .sources
        .iter()
        .any(|entry| expected_keys.contains(&entry.source.as_str()))
    {
        return false;
    }
    let Some(omitted_at) = effective_omitted_at(declaration, expected_keys) else {
        return false;
    };
    let Some(rejected_latest) = parse_rfc3339_utc(&rejection.latest) else {
        return false;
    };
    omitted_at > rejected_latest
}

fn resolve_top_level_rejection(
    activity: &ClientActivity,
    declaration: Option<&Declaration>,
) -> Option<IngestRejection> {
    let top = activity.ingest_rejection.as_ref()?;
    let Some(declaration) = declaration else {
        return Some(top.clone());
    };
    if declaration.sources.len() >= source_declarations::MAX_ENTRIES {
        return Some(top.clone());
    }
    let mut active_sources: Vec<(&str, &IngestRejection)> = Vec::new();
    let mut suppressed_sources: Vec<(&str, &IngestRejection)> = Vec::new();
    for (source_key, record) in &activity.sources {
        let SourceRecord::Valid(source_activity) = record else {
            return Some(top.clone());
        };
        if let Some(rejection) = source_activity.ingest_rejection.as_ref() {
            if is_source_rejection_suppressed(source_key, rejection, Some(declaration)) {
                suppressed_sources.push((source_key.as_str(), rejection));
            } else {
                active_sources.push((source_key.as_str(), rejection));
            }
        }
    }
    if suppressed_sources.is_empty() {
        return Some(top.clone());
    }
    let matches_top = |rejection: &IngestRejection| {
        rejection.latest == top.latest && rejection.reason_code == top.reason_code
    };
    let suppressed_matches_top = suppressed_sources.iter().any(|(_, r)| matches_top(r));
    let active_matches_top = active_sources.iter().any(|(_, r)| matches_top(r));
    let unsourced_matches_top = activity
        .unsourced_ingest_rejection
        .as_ref()
        .is_some_and(matches_top);
    if !suppressed_matches_top || active_matches_top || unsourced_matches_top {
        return Some(top.clone());
    }

    let (Some(top_first), Some(top_latest)) = (
        parse_rfc3339_utc(&top.first),
        parse_rfc3339_utc(&top.latest),
    ) else {
        return Some(top.clone());
    };
    let cutoff = match activity.last_accepted_ingest_at.as_deref() {
        None => None,
        Some(accepted) => {
            let Some(acc_ts) = parse_rfc3339_utc(accepted) else {
                return Some(top.clone());
            };
            Some(acc_ts.min(top_first).min(top_latest))
        }
    };

    // Guard legacy devices.json entries that predate `unsourced_ingest_rejection`:
    // fail closed if `top` accounts for more rejections or started earlier than
    // all valid post-accept sources combined.
    if activity.unsourced_ingest_rejection.is_none() {
        let mut post_accept_count_sum: u64 = 0;
        let mut min_post_accept_first: Option<time::OffsetDateTime> = None;
        for (_, rejection) in active_sources.iter().chain(suppressed_sources.iter()) {
            let (Some(first_ts), Some(latest_ts)) = (
                parse_rfc3339_utc(&rejection.first),
                parse_rfc3339_utc(&rejection.latest),
            ) else {
                return Some(top.clone());
            };
            if cutoff.is_none_or(|c| latest_ts >= c) {
                post_accept_count_sum =
                    post_accept_count_sum.saturating_add(rejection.active_count);
                min_post_accept_first = Some(match min_post_accept_first {
                    Some(current) => current.min(first_ts),
                    None => first_ts,
                });
            }
        }
        if top.active_count > post_accept_count_sum
            || min_post_accept_first.is_none_or(|min_first| top_first < min_first)
        {
            return Some(top.clone());
        }
    }

    let mut best: Option<(time::OffsetDateTime, bool, Reverse<&str>, &IngestRejection)> = None;
    if let Some(unsourced) = activity.unsourced_ingest_rejection.as_ref() {
        let Some(latest_ts) = parse_rfc3339_utc(&unsourced.latest) else {
            return Some(top.clone());
        };
        best = Some((latest_ts, true, Reverse(""), unsourced));
    }
    for (source_key, rejection) in &active_sources {
        let Some(latest_ts) = parse_rfc3339_utc(&rejection.latest) else {
            return Some(top.clone());
        };
        if cutoff.is_none_or(|c| latest_ts >= c) {
            let candidate_ord = (latest_ts, false, Reverse(*source_key));
            if best
                .as_ref()
                .is_none_or(|(b_ts, b_u, b_k, _)| candidate_ord > (*b_ts, *b_u, *b_k))
            {
                best = Some((latest_ts, false, Reverse(*source_key), *rejection));
            }
        }
    }
    best.map(|(_, _, _, rejection)| rejection.clone())
}

fn malformed_source_row() -> SourceDeliveryRow {
    SourceDeliveryRow {
        state: SourceDelivery::Unknown,
        elapsed_ms: None,
        last_accepted_ingest_at: None,
        last_accepted_segment: None,
        ingest_rejection: None,
    }
}

/// Aggregate assessed capture rows, with a rejection always winning.
pub fn rollup_client_capture_states(rows: &[ClientAssessment]) -> Option<ClientCaptureState> {
    let states = rows.iter().map(|row| row.capture_state).collect::<Vec<_>>();
    if states.contains(&ClientCaptureState::Degraded) {
        Some(ClientCaptureState::Degraded)
    } else if states.contains(&ClientCaptureState::Stale) {
        Some(ClientCaptureState::Stale)
    } else if states.contains(&ClientCaptureState::Offline) {
        Some(ClientCaptureState::Offline)
    } else if states.contains(&ClientCaptureState::Active) {
        Some(ClientCaptureState::Active)
    } else {
        None
    }
}

fn activity_state(read: &DeviceActivityRead) -> ClientActivityState {
    match read {
        DeviceActivityRead::Present(_) => ClientActivityState::Present,
        DeviceActivityRead::Missing => ClientActivityState::Missing,
        DeviceActivityRead::Unreadable => ClientActivityState::Unreadable,
        DeviceActivityRead::Malformed => ClientActivityState::Malformed,
    }
}

fn activity_for(
    read: &DeviceActivityRead,
) -> Option<&std::collections::BTreeMap<String, ClientActivity>> {
    match read {
        DeviceActivityRead::Present(activity) => Some(activity),
        DeviceActivityRead::Missing
        | DeviceActivityRead::Unreadable
        | DeviceActivityRead::Malformed => None,
    }
}

fn assessment_for(
    client_entry: ClientEntry,
    activities: Option<&std::collections::BTreeMap<String, ClientActivity>>,
    live_seen_at: Option<&str>,
    declaration: Option<&Declaration>,
    activity_state: ClientActivityState,
    now_ms: i64,
) -> ClientAssessment {
    let cid = client_entry.fingerprint.clone();
    let activity = activities.and_then(|activities| activities.get(&cid));
    let disk_last_seen_at = activity.map(|activity| activity.last_seen_at.as_str());
    let last_seen_at = match activity_state {
        ClientActivityState::Unreadable | ClientActivityState::Malformed => {
            disk_last_seen_at.map(str::to_owned)
        }
        ClientActivityState::Present | ClientActivityState::Missing => {
            crate::live_presence::newer_last_seen_at(disk_last_seen_at, live_seen_at)
        }
    };
    let last_accepted_ingest_at =
        activity.and_then(|activity| activity.last_accepted_ingest_at.clone());
    let last_accepted_segment =
        activity.and_then(|activity| activity.last_accepted_segment.clone());
    let ingest_rejection =
        activity.and_then(|activity| resolve_top_level_rejection(activity, declaration));
    let transport_refusal = activity.and_then(|activity| activity.transport_refusal.clone());
    let connection = match activity_state {
        ClientActivityState::Unreadable | ClientActivityState::Malformed => {
            ConnectionFreshness::Unknown
        }
        ClientActivityState::Present | ClientActivityState::Missing => {
            connection_freshness(last_seen_at.as_deref(), now_ms)
        }
    };
    let (capture_state, capture_elapsed_ms) = match activity_state {
        ClientActivityState::Unreadable | ClientActivityState::Malformed => {
            (ClientCaptureState::Unknown, None)
        }
        ClientActivityState::Present | ClientActivityState::Missing => capture_freshness(
            last_accepted_ingest_at.as_deref(),
            ingest_rejection.is_some(),
            now_ms,
        ),
    };
    let source_delivery = match activity_state {
        ClientActivityState::Unreadable | ClientActivityState::Malformed => BTreeMap::new(),
        ClientActivityState::Present | ClientActivityState::Missing => match activity {
            Some(activity) => {
                classify_source_deliveries_with_declaration(&activity.sources, declaration, now_ms)
            }
            None => BTreeMap::new(),
        },
    };
    ClientAssessment {
        cid,
        client_entry,
        last_seen_at,
        last_accepted_ingest_at,
        last_accepted_segment,
        ingest_rejection,
        transport_refusal,
        connection,
        capture_state,
        capture_elapsed_ms,
        source_delivery,
    }
}

fn connection_freshness(last_seen_at: Option<&str>, now_ms: i64) -> ConnectionFreshness {
    let Some(last_seen_at) = last_seen_at else {
        return ConnectionFreshness::Known {
            state: ConnectionState::Disconnected,
            group: ConnectionGroup::Inactive,
            elapsed_ms: None,
            clock_skew: false,
            label: "offline",
            reach: ClientReach::Offline,
        };
    };
    let Some(age_ms) = timestamp_age_ms(last_seen_at, now_ms) else {
        return ConnectionFreshness::Unknown;
    };
    if age_ms < -CLIENT_FUTURE_CLOCK_DRIFT_TOLERANCE_MS {
        ConnectionFreshness::Known {
            state: ConnectionState::Disconnected,
            group: ConnectionGroup::Inactive,
            elapsed_ms: Some(age_ms),
            clock_skew: true,
            label: "offline",
            reach: ClientReach::Offline,
        }
    } else if age_ms < CLIENT_ACTIVE_MS {
        ConnectionFreshness::Known {
            state: ConnectionState::Connected,
            group: ConnectionGroup::Active,
            elapsed_ms: Some(age_ms.max(0)),
            clock_skew: false,
            label: "connected",
            reach: ClientReach::Active,
        }
    } else if age_ms < CLIENT_STALE_MS {
        ConnectionFreshness::Known {
            state: ConnectionState::Stale,
            group: ConnectionGroup::Stale,
            elapsed_ms: Some(age_ms),
            clock_skew: false,
            label: "not reporting",
            reach: ClientReach::Stale,
        }
    } else {
        ConnectionFreshness::Known {
            state: ConnectionState::Disconnected,
            group: ConnectionGroup::Inactive,
            elapsed_ms: Some(age_ms),
            clock_skew: false,
            label: "offline",
            reach: ClientReach::Offline,
        }
    }
}

fn capture_freshness(
    last_accepted_ingest_at: Option<&str>,
    rejecting: bool,
    now_ms: i64,
) -> (ClientCaptureState, Option<i64>) {
    if rejecting {
        return (
            ClientCaptureState::Degraded,
            last_accepted_ingest_at.and_then(|value| timestamp_age_ms(value, now_ms)),
        );
    }
    let Some(last_accepted_ingest_at) = last_accepted_ingest_at else {
        return (ClientCaptureState::NoCapture, None);
    };
    let Some(age_ms) = timestamp_age_ms(last_accepted_ingest_at, now_ms) else {
        return (ClientCaptureState::Unknown, None);
    };
    let state = if age_ms < -CLIENT_FUTURE_CLOCK_DRIFT_TOLERANCE_MS {
        ClientCaptureState::Offline
    } else if age_ms < CLIENT_CAPTURE_ACTIVE_MS {
        ClientCaptureState::Active
    } else if age_ms < CLIENT_CAPTURE_STALE_MS {
        ClientCaptureState::Stale
    } else {
        ClientCaptureState::Offline
    };
    (state, Some(age_ms.max(0)))
}

fn timestamp_age_ms(timestamp: &str, now_ms: i64) -> Option<i64> {
    let timestamp = parse_rfc3339_utc(timestamp)?;
    let timestamp_ms = i64::try_from(timestamp.unix_timestamp_nanos() / 1_000_000).ok()?;
    Some(now_ms.saturating_sub(timestamp_ms))
}

#[cfg(all(test, feature = "full-tests"))]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU64, Ordering};

    use serde_json::json;
    use time::{OffsetDateTime, format_description::well_known::Rfc3339};

    use super::*;

    const NOW_MS: i64 = 1_776_508_800_000;
    const NOW: &str = "2026-04-19T18:03:12Z";

    #[test]
    fn missing_ledger_is_an_explicit_empty_inspection() {
        let root = TempDir::new();
        assert_eq!(
            inspect_clients_at(root.path(), NOW_MS),
            ClientInspection::Empty {
                clients: Vec::new(),
                activity: ClientActivityState::Missing,
            }
        );
    }

    #[test]
    fn unreadable_and_malformed_ledgers_are_not_empty() {
        let root = TempDir::new();
        fs::create_dir_all(root.path().join("link/authorized_clients.json")).unwrap();
        assert!(matches!(
            inspect_clients_at(root.path(), NOW_MS),
            ClientInspection::LedgerUnavailable {
                reason: ClientLedgerUnavailable::Unreadable,
                ..
            }
        ));
        fs::remove_dir_all(root.path().join("link/authorized_clients.json")).unwrap();
        fs::create_dir_all(root.path().join("link")).unwrap();
        fs::write(root.path().join("link/authorized_clients.json"), b"{").unwrap();
        assert!(matches!(
            inspect_clients_at(root.path(), NOW_MS),
            ClientInspection::LedgerUnavailable {
                reason: ClientLedgerUnavailable::Malformed,
                ..
            }
        ));
        fs::write(
            root.path().join("link/authorized_clients.json"),
            br#"[{"fingerprint":"a"},{"fingerprint":"a"}]"#,
        )
        .unwrap();
        assert!(matches!(
            inspect_clients_at(root.path(), NOW_MS),
            ClientInspection::LedgerUnavailable {
                reason: ClientLedgerUnavailable::DuplicateCid,
                ..
            }
        ));
    }

    #[test]
    fn missing_activity_is_an_honest_no_capture_state() {
        let root = TempDir::new();
        write_clients(root.path(), &["a"]);
        let ClientInspection::Ready { clients, activity } = inspect_clients_at(root.path(), NOW_MS)
        else {
            panic!("ready inspection");
        };
        assert_eq!(activity, ClientActivityState::Missing);
        assert_eq!(clients[0].capture_state, ClientCaptureState::NoCapture);
        assert_eq!(clients[0].last_accepted_ingest_at, None);
    }

    #[test]
    fn unreadable_or_malformed_activity_is_unknown_for_every_client() {
        for contents in [None, Some(b"{".as_slice())] {
            let root = TempDir::new();
            write_clients(root.path(), &["a", "b"]);
            let activity_path = root.path().join("link/devices.json");
            match contents {
                None => fs::create_dir_all(&activity_path).unwrap(),
                Some(contents) => fs::write(&activity_path, contents).unwrap(),
            }
            let ClientInspection::Ready { clients, activity } =
                inspect_clients_at(root.path(), NOW_MS)
            else {
                panic!("ready inspection");
            };
            assert!(matches!(
                activity,
                ClientActivityState::Unreadable | ClientActivityState::Malformed
            ));
            assert!(clients.iter().all(|client| {
                client.capture_state == ClientCaptureState::Unknown
                    && client.connection == ConnectionFreshness::Unknown
            }));
        }
    }

    #[test]
    fn client_without_activity_is_present_but_has_no_capture_evidence() {
        let root = TempDir::new();
        write_clients(root.path(), &["a"]);
        fs::write(root.path().join("link/devices.json"), json!({}).to_string()).unwrap();
        let ClientInspection::Ready { clients, activity } = inspect_clients_at(root.path(), NOW_MS)
        else {
            panic!("ready inspection");
        };
        assert_eq!(activity, ClientActivityState::Present);
        assert_eq!(clients[0].capture_state, ClientCaptureState::NoCapture);
        assert_eq!(clients[0].last_seen_at, None);
    }

    #[test]
    fn orphan_activity_is_not_projected_as_a_client() {
        let root = TempDir::new();
        write_clients(root.path(), &["a"]);
        fs::write(
            root.path().join("link/devices.json"),
            json!({"orphan": {"last_seen_at": NOW}}).to_string(),
        )
        .unwrap();
        let ClientInspection::Ready { clients, .. } = inspect_clients_at(root.path(), NOW_MS)
        else {
            panic!("ready inspection");
        };
        assert_eq!(clients.len(), 1);
        assert_eq!(clients[0].cid, "a");
    }

    #[test]
    fn capture_freshness_is_active_at_thirty_seconds() {
        assert_eq!(
            capture_freshness_at_age(30_000, false),
            (ClientCaptureState::Active, Some(30_000))
        );
    }

    #[test]
    fn capture_freshness_is_active_at_two_minutes() {
        assert_eq!(
            capture_freshness_at_age(120_000, false),
            (ClientCaptureState::Active, Some(120_000))
        );
    }

    #[test]
    fn capture_freshness_is_active_at_299_999_milliseconds() {
        assert_eq!(
            capture_freshness_at_age(299_999, false),
            (ClientCaptureState::Active, Some(299_999))
        );
    }

    #[test]
    fn capture_freshness_is_active_at_359_999_milliseconds() {
        assert_eq!(
            capture_freshness_at_age(359_999, false),
            (ClientCaptureState::Active, Some(359_999))
        );
    }

    #[test]
    fn capture_freshness_is_stale_at_six_minutes() {
        assert_eq!(
            capture_freshness_at_age(360_000, false),
            (ClientCaptureState::Stale, Some(360_000))
        );
    }

    #[test]
    fn capture_freshness_is_stale_at_659_999_milliseconds() {
        assert_eq!(
            capture_freshness_at_age(659_999, false),
            (ClientCaptureState::Stale, Some(659_999))
        );
    }

    #[test]
    fn capture_freshness_is_offline_at_eleven_minutes() {
        assert_eq!(
            capture_freshness_at_age(660_000, false),
            (ClientCaptureState::Offline, Some(660_000))
        );
    }

    #[test]
    fn connection_freshness_is_stale_at_thirty_seconds() {
        assert!(matches!(
            connection_freshness_at_age(30_000),
            ConnectionFreshness::Known {
                state: ConnectionState::Stale,
                group: ConnectionGroup::Stale,
                elapsed_ms: Some(30_000),
                clock_skew: false,
                label: "not reporting",
                reach: ClientReach::Stale,
            }
        ));
    }

    #[test]
    fn connection_freshness_is_disconnected_at_two_minutes() {
        assert!(matches!(
            connection_freshness_at_age(120_000),
            ConnectionFreshness::Known {
                state: ConnectionState::Disconnected,
                group: ConnectionGroup::Inactive,
                elapsed_ms: Some(120_000),
                clock_skew: false,
                label: "offline",
                reach: ClientReach::Offline,
            }
        ));
    }

    #[test]
    fn capture_rejection_wins_past_offline_threshold() {
        assert_eq!(
            capture_freshness_at_age(660_001, true),
            (ClientCaptureState::Degraded, Some(660_001))
        );
    }

    #[test]
    fn quiet_sources_do_not_infer_recording_from_device_liveness() {
        let sources = BTreeMap::from([
            (
                "audio".to_owned(),
                valid_source_at_age(CLIENT_CAPTURE_STALE_MS),
            ),
            (
                "location".to_owned(),
                valid_source_at_age(CLIENT_CAPTURE_STALE_MS + 1),
            ),
        ]);
        let classified =
            classify_source_deliveries(&sources, &known_connection(ClientReach::Active), NOW_MS);
        assert_eq!(classified["audio"].state, SourceDelivery::Unknown);
        assert_eq!(classified["location"].state, SourceDelivery::Unknown);
    }

    #[test]
    fn quiet_source_does_not_infer_recording_from_a_current_sibling() {
        let sources = BTreeMap::from([
            ("audio".to_owned(), valid_source_at_age(30_000)),
            (
                "location".to_owned(),
                valid_source_at_age(CLIENT_CAPTURE_STALE_MS),
            ),
        ]);
        let classified =
            classify_source_deliveries(&sources, &known_connection(ClientReach::Offline), NOW_MS);
        assert_eq!(classified["audio"].state, SourceDelivery::Current);
        assert_eq!(classified["location"].state, SourceDelivery::Unknown);
    }

    #[test]
    fn quiet_source_is_unknown_when_offline_without_a_current_sibling() {
        let sources = BTreeMap::from([(
            "location".to_owned(),
            valid_source_at_age(CLIENT_CAPTURE_STALE_MS),
        )]);
        let classified =
            classify_source_deliveries(&sources, &known_connection(ClientReach::Offline), NOW_MS);
        assert_eq!(classified["location"].state, SourceDelivery::Unknown);
        assert_ne!(classified["location"].state, SourceDelivery::NeedsAttention);
    }

    #[test]
    fn stale_connection_does_not_establish_expected_capture() {
        let sources = BTreeMap::from([(
            "audio".to_owned(),
            valid_source_at_age(CLIENT_CAPTURE_STALE_MS),
        )]);
        let classified =
            classify_source_deliveries(&sources, &known_connection(ClientReach::Stale), NOW_MS);
        assert_eq!(classified["audio"].state, SourceDelivery::Unknown);
    }

    #[test]
    fn source_rejection_wins_outright_even_with_recent_accept() {
        let sources = BTreeMap::from([(
            "audio".to_owned(),
            SourceRecord::Valid(crate::ledger::SourceActivity {
                last_accepted_ingest_at: Some(timestamp_at_age(30_000)),
                last_accepted_segment: None,
                ingest_rejection: Some(IngestRejection {
                    reason_code: "event_append_failed".to_owned(),
                    first: timestamp_at_age(1_000),
                    latest: timestamp_at_age(1_000),
                    active_count: 1,
                }),
            }),
        )]);
        let classified =
            classify_source_deliveries(&sources, &known_connection(ClientReach::Offline), NOW_MS);
        assert_eq!(classified["audio"].state, SourceDelivery::NeedsAttention);
        assert_eq!(classified["audio"].elapsed_ms, Some(30_000));
    }

    #[test]
    fn source_classification_is_scoped_to_one_device() {
        let quiet = BTreeMap::from([(
            "audio".to_owned(),
            valid_source_at_age(CLIENT_CAPTURE_STALE_MS),
        )]);
        let current = BTreeMap::from([("audio".to_owned(), valid_source_at_age(30_000))]);
        let a = classify_source_deliveries(&quiet, &known_connection(ClientReach::Offline), NOW_MS);
        let b =
            classify_source_deliveries(&current, &known_connection(ClientReach::Active), NOW_MS);
        assert_eq!(a["audio"].state, SourceDelivery::Unknown);
        assert_eq!(b["audio"].state, SourceDelivery::Current);
        let a_again =
            classify_source_deliveries(&quiet, &known_connection(ClientReach::Offline), NOW_MS);
        assert_eq!(a_again, a);

        let root = TempDir::new();
        write_clients(root.path(), &["a", "b"]);
        fs::write(
            root.path().join("link/devices.json"),
            json!({
                "a": {
                    "last_seen_at": timestamp_at_age(CLIENT_STALE_MS),
                    "sources": {
                        "audio": {"last_accepted_ingest_at": timestamp_at_age(CLIENT_CAPTURE_STALE_MS)}
                    }
                },
                "b": {
                    "last_seen_at": timestamp_at_age(1_000),
                    "last_accepted_ingest_at": timestamp_at_age(1_000),
                    "sources": {
                        "audio": {"last_accepted_ingest_at": timestamp_at_age(1_000)}
                    }
                }
            })
            .to_string(),
        )
        .unwrap();
        let ClientInspection::Ready { clients, .. } = inspect_clients_at(root.path(), NOW_MS)
        else {
            panic!("ready inspection");
        };
        let device_a = clients.iter().find(|row| row.cid == "a").expect("device a");
        let device_b = clients.iter().find(|row| row.cid == "b").expect("device b");
        assert_eq!(
            device_a.source_delivery["audio"].state,
            SourceDelivery::Unknown
        );
        assert_eq!(
            device_b.source_delivery["audio"].state,
            SourceDelivery::Current
        );
        assert!(!device_a.source_delivery.contains_key("b"));
        assert_eq!(device_a.source_delivery.len(), 1);
    }

    fn capture_freshness_at_age(age_ms: i64, rejecting: bool) -> (ClientCaptureState, Option<i64>) {
        let timestamp = timestamp_at_age(age_ms);
        capture_freshness(Some(&timestamp), rejecting, NOW_MS)
    }

    fn connection_freshness_at_age(age_ms: i64) -> ConnectionFreshness {
        let timestamp = timestamp_at_age(age_ms);
        connection_freshness(Some(&timestamp), NOW_MS)
    }

    fn timestamp_at_age(age_ms: i64) -> String {
        OffsetDateTime::from_unix_timestamp_nanos(i128::from(NOW_MS - age_ms) * 1_000_000)
            .expect("test timestamp")
            .format(&Rfc3339)
            .expect("RFC3339 timestamp")
    }

    fn valid_source_at_age(age_ms: i64) -> SourceRecord {
        SourceRecord::Valid(crate::ledger::SourceActivity {
            last_accepted_ingest_at: Some(timestamp_at_age(age_ms)),
            last_accepted_segment: None,
            ingest_rejection: None,
        })
    }

    fn known_connection(reach: ClientReach) -> ConnectionFreshness {
        match reach {
            ClientReach::Active => ConnectionFreshness::Known {
                state: ConnectionState::Connected,
                group: ConnectionGroup::Active,
                elapsed_ms: Some(0),
                clock_skew: false,
                label: "connected",
                reach,
            },
            ClientReach::Stale => ConnectionFreshness::Known {
                state: ConnectionState::Stale,
                group: ConnectionGroup::Stale,
                elapsed_ms: Some(CLIENT_STALE_MS - 1),
                clock_skew: false,
                label: "not reporting",
                reach,
            },
            ClientReach::Offline => ConnectionFreshness::Known {
                state: ConnectionState::Disconnected,
                group: ConnectionGroup::Inactive,
                elapsed_ms: Some(CLIENT_STALE_MS),
                clock_skew: false,
                label: "offline",
                reach,
            },
        }
    }

    fn write_clients(root: &Path, cids: &[&str]) {
        let link = root.join("link");
        fs::create_dir_all(&link).unwrap();
        let clients = cids
            .iter()
            .map(|cid| {
                json!({
                    "fingerprint": cid,
                    "device_label": "phone",
                    "paired_at": NOW,
                    "instance_id": "instance",
                })
            })
            .collect::<Vec<_>>();
        fs::write(
            link.join("authorized_clients.json"),
            serde_json::to_vec(&clients).unwrap(),
        )
        .unwrap();
    }

    struct TempDir {
        path: PathBuf,
    }

    impl TempDir {
        fn new() -> Self {
            static NEXT: AtomicU64 = AtomicU64::new(0);
            let path = PathBuf::from("/var/tmp").join(format!(
                "sol-link-client-status-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&path).unwrap();
            Self { path }
        }

        fn path(&self) -> &Path {
            &self.path
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }
}

#[cfg(test)]
mod off_source_suppression_tests {
    use std::fs;
    use std::path::Path;

    use serde_json::json;

    use super::*;
    use crate::ledger::{AcceptedSegment, AuthorizationLedger, ClientRole};
    use crate::source_declarations::{self, MAX_ENTRIES, Source, State};

    const CID: &str = "sha256:cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";
    // 2026-06-01T12:00:00Z
    const NOW_MS: i64 = 1_780_315_200_000;

    fn setup_journal() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        let mut ledger = AuthorizationLedger::new(dir.path());
        ledger
            .add(ClientEntry::new(
                CID,
                "workstation",
                "2026-06-01T00:00:00Z",
                "instance",
                ClientRole::Roleless,
            ))
            .unwrap();
        dir
    }

    fn inspect_only(root: &Path, now_ms: i64) -> ClientAssessment {
        let ClientInspection::Ready { clients, activity } = inspect_clients_at(root, now_ms) else {
            panic!("expected ready inspection");
        };
        assert_eq!(activity, ClientActivityState::Present);
        clients.into_iter().find(|c| c.cid == CID).expect("client")
    }

    fn seg(day: &str, name: &str) -> AcceptedSegment {
        AcceptedSegment {
            day: day.to_owned(),
            name: name.to_owned(),
        }
    }

    fn src(name: &str, state: State) -> Source {
        Source {
            source: name.to_owned(),
            detail: None,
            state,
        }
    }

    #[test]
    fn pre_upgrade_empty_declaration_heals_exact_capture_and_delivery_states() {
        // 1. Offline last_accepted_ingest_at -> Offline / Unknown, preserving accepted metadata.
        {
            let dir = setup_journal();
            let mut ledger = AuthorizationLedger::new(dir.path());
            ledger
                .record_accepted_ingest(
                    CID,
                    "2026-05-01T10:00:00Z",
                    seg("20260501", "100000_300"),
                    Some(""),
                )
                .unwrap();
            ledger
                .record_ingest_rejection(
                    CID,
                    "2026-05-01T10:10:00Z",
                    "journal_write_failed",
                    Some(""),
                )
                .unwrap();
            fs::write(
                dir.path().join("link/source-declarations.json"),
                json!({
                    CID: {
                        "sources": [],
                        "declared_at": "2026-06-01T11:59:00Z"
                    }
                })
                .to_string(),
            )
            .unwrap();

            let row = inspect_only(dir.path(), NOW_MS);
            assert_eq!(row.ingest_rejection, None);
            assert_eq!(row.capture_state, ClientCaptureState::Offline);
            assert_eq!(
                row.last_accepted_ingest_at.as_deref(),
                Some("2026-05-01T10:00:00Z")
            );
            assert_eq!(
                row.last_accepted_segment,
                Some(seg("20260501", "100000_300"))
            );
            let delivery = &row.source_delivery[""];
            assert_eq!(delivery.ingest_rejection, None);
            assert_eq!(delivery.state, SourceDelivery::Unknown);
            assert_eq!(
                delivery.last_accepted_ingest_at.as_deref(),
                Some("2026-05-01T10:00:00Z")
            );
            assert_eq!(
                delivery.last_accepted_segment,
                Some(seg("20260501", "100000_300"))
            );
        }

        // 2. Active window -> Active / Current.
        {
            let dir = setup_journal();
            let mut ledger = AuthorizationLedger::new(dir.path());
            ledger
                .record_accepted_ingest(
                    CID,
                    "2026-06-01T11:58:00Z",
                    seg("20260601", "115800_300"),
                    Some(""),
                )
                .unwrap();
            ledger
                .record_ingest_rejection(
                    CID,
                    "2026-06-01T11:58:30Z",
                    "journal_write_failed",
                    Some(""),
                )
                .unwrap();
            fs::write(
                dir.path().join("link/source-declarations.json"),
                json!({CID: {"sources": [], "declared_at": "2026-06-01T11:59:00Z"}}).to_string(),
            )
            .unwrap();
            let row = inspect_only(dir.path(), NOW_MS);
            assert_eq!(row.ingest_rejection, None);
            assert_eq!(row.capture_state, ClientCaptureState::Active);
            assert_eq!(row.source_delivery[""].state, SourceDelivery::Current);
            assert_eq!(row.source_delivery[""].ingest_rejection, None);
        }

        // 3. Stale window (7 minutes old) -> Stale / Current.
        {
            let dir = setup_journal();
            let mut ledger = AuthorizationLedger::new(dir.path());
            ledger
                .record_accepted_ingest(
                    CID,
                    "2026-06-01T11:53:00Z",
                    seg("20260601", "115300_300"),
                    Some(""),
                )
                .unwrap();
            ledger
                .record_ingest_rejection(
                    CID,
                    "2026-06-01T11:54:00Z",
                    "journal_write_failed",
                    Some(""),
                )
                .unwrap();
            fs::write(
                dir.path().join("link/source-declarations.json"),
                json!({CID: {"sources": [], "declared_at": "2026-06-01T11:59:00Z"}}).to_string(),
            )
            .unwrap();
            let row = inspect_only(dir.path(), NOW_MS);
            assert_eq!(row.ingest_rejection, None);
            assert_eq!(row.capture_state, ClientCaptureState::Stale);
            assert_eq!(row.source_delivery[""].state, SourceDelivery::Current);
        }

        // 4. Never accepted -> NoCapture / Unknown.
        {
            let dir = setup_journal();
            let mut ledger = AuthorizationLedger::new(dir.path());
            ledger
                .record_ingest_rejection(
                    CID,
                    "2026-06-01T11:54:00Z",
                    "journal_write_failed",
                    Some(""),
                )
                .unwrap();
            fs::write(
                dir.path().join("link/source-declarations.json"),
                json!({CID: {"sources": [], "declared_at": "2026-06-01T11:59:00Z"}}).to_string(),
            )
            .unwrap();
            let row = inspect_only(dir.path(), NOW_MS);
            assert_eq!(row.ingest_rejection, None);
            assert_eq!(row.capture_state, ClientCaptureState::NoCapture);
            assert_eq!(row.source_delivery[""].state, SourceDelivery::Unknown);
        }
    }

    #[test]
    fn non_destructive_round_trip_leaves_devices_json_identical_and_resurfaces_on_redeclare() {
        let dir = setup_journal();
        let mut ledger = AuthorizationLedger::new(dir.path());
        source_declarations::replace(
            dir.path(),
            CID,
            vec![src("screen", State::On), src("audio", State::On)],
            "2026-06-01T11:00:00Z".to_owned(),
        )
        .unwrap();
        ledger
            .record_ingest_rejection(
                CID,
                "2026-06-01T11:10:00Z",
                "journal_write_failed",
                Some(""),
            )
            .unwrap();
        let devices_before = fs::read(dir.path().join("link/devices.json")).unwrap();

        source_declarations::replace(dir.path(), CID, vec![], "2026-06-01T11:20:00Z".to_owned())
            .unwrap();
        let devices_after = fs::read(dir.path().join("link/devices.json")).unwrap();
        assert_eq!(devices_before, devices_after);

        let cleared = inspect_only(dir.path(), NOW_MS);
        assert_eq!(cleared.ingest_rejection, None);
        assert_eq!(cleared.capture_state, ClientCaptureState::NoCapture);
        assert_eq!(cleared.source_delivery[""].ingest_rejection, None);

        // Re-declaring screen immediately re-surfaces the raw rejection from devices.json.
        source_declarations::replace(
            dir.path(),
            CID,
            vec![src("screen", State::On)],
            "2026-06-01T11:30:00Z".to_owned(),
        )
        .unwrap();
        let resurfaced = inspect_only(dir.path(), NOW_MS);
        assert!(resurfaced.ingest_rejection.is_some());
        assert_eq!(resurfaced.capture_state, ClientCaptureState::Degraded);
        assert_eq!(
            resurfaced.source_delivery[""].state,
            SourceDelivery::NeedsAttention
        );
        assert!(resurfaced.source_delivery[""].ingest_rejection.is_some());
    }

    #[test]
    fn multi_instance_partial_drop_keeps_folder_and_photos_rejections_visible_until_last_removed() {
        let dir = setup_journal();
        let mut ledger = AuthorizationLedger::new(dir.path());
        source_declarations::replace(
            dir.path(),
            CID,
            vec![
                Source {
                    source: "folder".to_owned(),
                    detail: Some("a".to_owned()),
                    state: State::On,
                },
                Source {
                    source: "folder".to_owned(),
                    detail: Some("b".to_owned()),
                    state: State::On,
                },
            ],
            "2026-06-01T11:00:00Z".to_owned(),
        )
        .unwrap();
        ledger
            .record_ingest_rejection(
                CID,
                "2026-06-01T11:05:00Z",
                "folder_invalid",
                Some("folder"),
            )
            .unwrap();
        ledger
            .record_ingest_rejection(
                CID,
                "2026-06-01T11:06:00Z",
                "photos_invalid",
                Some("photos"),
            )
            .unwrap();

        // Drop only folder "a" while "b" remains.
        source_declarations::replace(
            dir.path(),
            CID,
            vec![Source {
                source: "folder".to_owned(),
                detail: Some("b".to_owned()),
                state: State::On,
            }],
            "2026-06-01T11:10:00Z".to_owned(),
        )
        .unwrap();
        let still_on = inspect_only(dir.path(), NOW_MS);
        assert_eq!(still_on.capture_state, ClientCaptureState::Degraded);
        assert_eq!(
            still_on.source_delivery["folder"].state,
            SourceDelivery::NeedsAttention
        );
        assert_eq!(
            still_on.source_delivery["photos"].state,
            SourceDelivery::NeedsAttention
        );

        // Drop folder "b" as well -> both folder and photos clear.
        source_declarations::replace(dir.path(), CID, vec![], "2026-06-01T11:20:00Z".to_owned())
            .unwrap();
        let cleared = inspect_only(dir.path(), NOW_MS);
        assert_eq!(cleared.ingest_rejection, None);
        assert_eq!(cleared.capture_state, ClientCaptureState::NoCapture);
        assert_eq!(cleared.source_delivery["folder"].ingest_rejection, None);
        assert_eq!(cleared.source_delivery["photos"].ingest_rejection, None);
    }

    #[test]
    fn per_source_omission_isolates_sibling_changes_and_handles_multi_key_groups() {
        // 1. Pre-first-PUT vs post-first-PUT boundary on an omitted source with sibling edits.
        {
            let dir = setup_journal();
            let mut ledger = AuthorizationLedger::new(dir.path());
            // Rejection at T1 < first_declared_at (T2) -> suppressed on first PUT omitting "".
            ledger
                .record_ingest_rejection(
                    CID,
                    "2026-06-01T11:01:00Z",
                    "journal_write_failed",
                    Some(""),
                )
                .unwrap();
            source_declarations::replace(
                dir.path(),
                CID,
                vec![src("obsidian", State::On)],
                "2026-06-01T11:02:00Z".to_owned(),
            )
            .unwrap();
            let pre_put = inspect_only(dir.path(), NOW_MS);
            assert_eq!(pre_put.ingest_rejection, None);
            assert_eq!(pre_put.source_delivery[""].ingest_rejection, None);

            // Rejection at T3 > first_declared_at (T2) -> visible even after sibling changes at T4.
            ledger
                .record_ingest_rejection(
                    CID,
                    "2026-06-01T11:03:00Z",
                    "journal_write_failed",
                    Some(""),
                )
                .unwrap();
            source_declarations::replace(
                dir.path(),
                CID,
                vec![src("obsidian", State::Paused)],
                "2026-06-01T11:04:00Z".to_owned(),
            )
            .unwrap();
            let post_put = inspect_only(dir.path(), NOW_MS);
            assert_eq!(post_put.capture_state, ClientCaptureState::Degraded);
            assert!(post_put.ingest_rejection.is_some());
            assert_eq!(
                post_put.source_delivery[""].state,
                SourceDelivery::NeedsAttention
            );
        }

        // 2. Turned-off source held backlog at T2 > T1 stays visible after sibling changes at T3.
        {
            let dir = setup_journal();
            let mut ledger = AuthorizationLedger::new(dir.path());
            source_declarations::replace(
                dir.path(),
                CID,
                vec![src("screen", State::On), src("obsidian", State::On)],
                "2026-06-01T11:00:00Z".to_owned(),
            )
            .unwrap();
            source_declarations::replace(
                dir.path(),
                CID,
                vec![src("obsidian", State::On)],
                "2026-06-01T11:01:00Z".to_owned(),
            )
            .unwrap();
            ledger
                .record_ingest_rejection(
                    CID,
                    "2026-06-01T11:02:00Z",
                    "journal_write_failed",
                    Some(""),
                )
                .unwrap();
            source_declarations::replace(
                dir.path(),
                CID,
                vec![src("obsidian", State::Paused)],
                "2026-06-01T11:03:00Z".to_owned(),
            )
            .unwrap();
            let row = inspect_only(dir.path(), NOW_MS);
            assert_eq!(row.capture_state, ClientCaptureState::Degraded);
            assert_eq!(
                row.source_delivery[""].state,
                SourceDelivery::NeedsAttention
            );
        }

        // 3. Pre-upgrade declaration backfills first_declared_at to T0 across sibling update at T2.
        {
            let dir = setup_journal();
            let mut ledger = AuthorizationLedger::new(dir.path());
            fs::write(
                dir.path().join("link/source-declarations.json"),
                json!({
                    CID: {
                        "sources": [{"source": "obsidian", "state": "on", "detail": null}],
                        "declared_at": "2026-06-01T11:00:00Z"
                    }
                })
                .to_string(),
            )
            .unwrap();
            ledger
                .record_ingest_rejection(
                    CID,
                    "2026-06-01T11:01:00Z",
                    "journal_write_failed",
                    Some(""),
                )
                .unwrap();
            source_declarations::replace(
                dir.path(),
                CID,
                vec![src("obsidian", State::Paused)],
                "2026-06-01T11:02:00Z".to_owned(),
            )
            .unwrap();
            let row = inspect_only(dir.path(), NOW_MS);
            assert_eq!(row.capture_state, ClientCaptureState::Degraded);
            assert_eq!(
                row.source_delivery[""].state,
                SourceDelivery::NeedsAttention
            );
        }

        // 4. Multi-key group ("" -> screen + audio): max(omitted_at) governs.
        {
            let dir = setup_journal();
            let mut ledger = AuthorizationLedger::new(dir.path());
            source_declarations::replace(
                dir.path(),
                CID,
                vec![src("screen", State::On), src("audio", State::On)],
                "2026-06-01T11:00:00Z".to_owned(),
            )
            .unwrap();
            source_declarations::replace(
                dir.path(),
                CID,
                vec![src("audio", State::On)],
                "2026-06-01T11:01:00Z".to_owned(),
            )
            .unwrap();
            ledger
                .record_ingest_rejection(
                    CID,
                    "2026-06-01T11:02:00Z",
                    "journal_write_failed",
                    Some(""),
                )
                .unwrap();
            // Still visible while audio is on.
            assert_eq!(
                inspect_only(dir.path(), NOW_MS).capture_state,
                ClientCaptureState::Degraded
            );
            // Turning off audio at T3 > T2 sets max(T1, T3) = T3 > T2 -> suppressed.
            source_declarations::replace(
                dir.path(),
                CID,
                vec![],
                "2026-06-01T11:03:00Z".to_owned(),
            )
            .unwrap();
            assert_eq!(inspect_only(dir.path(), NOW_MS).ingest_rejection, None);

            // A later rejection at T4 > T3 stays visible even after sibling edits at T5.
            ledger
                .record_ingest_rejection(
                    CID,
                    "2026-06-01T11:04:00Z",
                    "journal_write_failed",
                    Some(""),
                )
                .unwrap();
            source_declarations::replace(
                dir.path(),
                CID,
                vec![src("obsidian", State::On)],
                "2026-06-01T11:05:00Z".to_owned(),
            )
            .unwrap();
            assert_eq!(
                inspect_only(dir.path(), NOW_MS).capture_state,
                ClientCaptureState::Degraded
            );
        }
    }

    #[test]
    fn overflow_eviction_and_backward_clock_clamp_fail_closed() {
        // 1. Evicted key fails closed even when rejection.latest (T1) < first_declared_at (T2).
        {
            let dir = setup_journal();
            let mut ledger = AuthorizationLedger::new(dir.path());
            ledger
                .record_ingest_rejection(
                    CID,
                    "2026-06-01T00:01:00Z",
                    "obsidian_invalid",
                    Some("obsidian"),
                )
                .unwrap();
            source_declarations::replace(
                dir.path(),
                CID,
                vec![src("obsidian", State::On)],
                "2026-06-01T00:02:00Z".to_owned(),
            )
            .unwrap();
            source_declarations::replace(
                dir.path(),
                CID,
                vec![],
                "2026-06-01T00:03:00Z".to_owned(),
            )
            .unwrap();
            // Before overflow, obsidian is suppressed (T3 > T1).
            assert_eq!(inspect_only(dir.path(), NOW_MS).ingest_rejection, None);

            // Cycle 65 newer distinct source names to evict "obsidian" (earliest timestamp T3).
            for idx in 0..65u32 {
                let name = format!("other-{idx:02}");
                let t_on = format!("2026-06-01T01:{:02}:00Z", idx % 60);
                let t_off = format!("2026-06-01T02:{:02}:{:02}Z", idx / 60, idx % 60);
                source_declarations::replace(dir.path(), CID, vec![src(&name, State::On)], t_on)
                    .unwrap();
                source_declarations::replace(dir.path(), CID, vec![], t_off).unwrap();
            }
            let decls = source_declarations::read(dir.path()).unwrap();
            assert!(decls[CID].omitted_at_overflow);
            assert!(!decls[CID].omitted_at.contains_key("obsidian"));
            // Must fail closed rather than falling back to first_declared_at (T2 > T1).
            let row = inspect_only(dir.path(), NOW_MS);
            assert_eq!(row.capture_state, ClientCaptureState::Degraded);
            assert_eq!(
                row.source_delivery["obsidian"].state,
                SourceDelivery::NeedsAttention
            );
        }

        // 2. Backward clock clamp prevents suppressing a never-declared source rejected at T5 < T7 < T10.
        {
            let dir = setup_journal();
            let mut ledger = AuthorizationLedger::new(dir.path());
            source_declarations::replace(
                dir.path(),
                CID,
                vec![src("obsidian", State::On)],
                "2026-06-01T00:10:00Z".to_owned(),
            )
            .unwrap();
            source_declarations::replace(
                dir.path(),
                CID,
                vec![src("obsidian", State::Paused)],
                "2026-06-01T00:05:00Z".to_owned(),
            )
            .unwrap();
            ledger
                .record_ingest_rejection(
                    CID,
                    "2026-06-01T00:07:00Z",
                    "journal_write_failed",
                    Some(""),
                )
                .unwrap();
            let row = inspect_only(dir.path(), NOW_MS);
            assert_eq!(row.capture_state, ClientCaptureState::Degraded);
            assert_eq!(
                row.source_delivery[""].state,
                SourceDelivery::NeedsAttention
            );
        }
    }

    #[test]
    fn fail_closed_negative_controls_never_suppress() {
        // Missing, unreadable, malformed source-declarations.json preserve Ready + Present + Degraded.
        for mode in ["missing", "unreadable", "malformed", "absent_cid"] {
            let dir = setup_journal();
            let mut ledger = AuthorizationLedger::new(dir.path());
            ledger
                .record_ingest_rejection(
                    CID,
                    "2026-06-01T11:00:00Z",
                    "journal_write_failed",
                    Some(""),
                )
                .unwrap();
            let decl_path = dir.path().join("link/source-declarations.json");
            match mode {
                "missing" => {}
                "unreadable" => fs::create_dir_all(&decl_path).unwrap(),
                "malformed" => fs::write(&decl_path, b"{").unwrap(),
                "absent_cid" => fs::write(
                    &decl_path,
                    json!({"sha256:other": {"sources": [], "declared_at": "2026-06-01T11:59:00Z"}})
                        .to_string(),
                )
                .unwrap(),
                _ => unreachable!(),
            }
            let row = inspect_only(dir.path(), NOW_MS);
            assert_eq!(row.capture_state, ClientCaptureState::Degraded, "{mode}");
            assert!(row.ingest_rejection.is_some(), "{mode}");
            assert_eq!(
                row.source_delivery[""].state,
                SourceDelivery::NeedsAttention,
                "{mode}"
            );
        }

        // 64-entry saturation guard.
        {
            let dir = setup_journal();
            let mut ledger = AuthorizationLedger::new(dir.path());
            ledger
                .record_ingest_rejection(
                    CID,
                    "2026-06-01T11:00:00Z",
                    "journal_write_failed",
                    Some(""),
                )
                .unwrap();
            let full: Vec<Source> = (0..MAX_ENTRIES)
                .map(|i| Source {
                    source: "folder".to_owned(),
                    detail: Some(format!("f-{i:02}")),
                    state: State::On,
                })
                .collect();
            source_declarations::replace(dir.path(), CID, full, "2026-06-01T11:59:00Z".to_owned())
                .unwrap();
            let row = inspect_only(dir.path(), NOW_MS);
            assert_eq!(row.capture_state, ClientCaptureState::Degraded);
            assert_eq!(
                row.source_delivery[""].state,
                SourceDelivery::NeedsAttention
            );
        }

        // Unparseable or non-UTC timestamps, including mixed valid + unparseable multi-key omitted_at.
        for decl_json in [
            json!({CID: {"sources": [], "declared_at": "not-a-timestamp"}}),
            json!({CID: {"sources": [], "declared_at": "2026-06-01T11:59:00-06:00"}}),
            json!({CID: {"sources": [], "declared_at": "2026-06-01T11:59:00Z", "first_declared_at": "bad"}}),
            json!({CID: {
                "sources": [],
                "declared_at": "2026-06-01T11:59:00Z",
                "omitted_at": {"screen": "2026-06-01T11:59:00Z", "audio": "not-a-timestamp"}
            }}),
            // Exact timestamp tie and older timestamp.
            json!({CID: {"sources": [], "declared_at": "2026-06-01T11:00:00Z"}}),
            json!({CID: {"sources": [], "declared_at": "2026-06-01T10:59:59Z"}}),
        ] {
            let dir = setup_journal();
            let mut ledger = AuthorizationLedger::new(dir.path());
            ledger
                .record_ingest_rejection(
                    CID,
                    "2026-06-01T11:00:00Z",
                    "journal_write_failed",
                    Some(""),
                )
                .unwrap();
            fs::write(
                dir.path().join("link/source-declarations.json"),
                decl_json.to_string(),
            )
            .unwrap();
            let row = inspect_only(dir.path(), NOW_MS);
            assert_eq!(
                row.capture_state,
                ClientCaptureState::Degraded,
                "{decl_json}"
            );
            assert_eq!(
                row.source_delivery[""].state,
                SourceDelivery::NeedsAttention
            );
        }

        // Direct predicate guard on unparseable rejection.latest.
        let valid_decl = Declaration {
            sources: vec![],
            declared_at: "2026-06-01T11:59:00Z".to_owned(),
            first_declared_at: Some("2026-06-01T11:59:00Z".to_owned()),
            omitted_at: BTreeMap::new(),
            omitted_at_overflow: false,
        };
        assert!(!is_source_rejection_suppressed(
            "",
            &IngestRejection {
                reason_code: "journal_write_failed".to_owned(),
                first: "2026-06-01T11:00:00Z".to_owned(),
                latest: "not-a-timestamp".to_owned(),
                active_count: 1,
            },
            Some(&valid_decl),
        ));

        // On, Paused, and NeedsAttention all stay visible.
        for state in [State::On, State::Paused, State::NeedsAttention] {
            let dir = setup_journal();
            let mut ledger = AuthorizationLedger::new(dir.path());
            ledger
                .record_ingest_rejection(
                    CID,
                    "2026-06-01T11:00:00Z",
                    "obsidian_invalid",
                    Some("obsidian"),
                )
                .unwrap();
            source_declarations::replace(
                dir.path(),
                CID,
                vec![src("obsidian", state)],
                "2026-06-01T11:59:00Z".to_owned(),
            )
            .unwrap();
            let row = inspect_only(dir.path(), NOW_MS);
            assert_eq!(row.capture_state, ClientCaptureState::Degraded);
            assert_eq!(
                row.source_delivery["obsidian"].state,
                SourceDelivery::NeedsAttention
            );
        }

        // "share", unknown source keys, and unsourced (source: None) never suppress even on empty decl.
        for source in [Some("share"), Some("custom-future"), None] {
            let dir = setup_journal();
            let mut ledger = AuthorizationLedger::new(dir.path());
            ledger
                .record_ingest_rejection(
                    CID,
                    "2026-06-01T11:00:00Z",
                    "protocol_version_legacy",
                    source,
                )
                .unwrap();
            source_declarations::replace(
                dir.path(),
                CID,
                vec![],
                "2026-06-01T11:59:00Z".to_owned(),
            )
            .unwrap();
            let row = inspect_only(dir.path(), NOW_MS);
            assert_eq!(
                row.capture_state,
                ClientCaptureState::Degraded,
                "{source:?}"
            );
            assert!(row.ingest_rejection.is_some(), "{source:?}");
            if let Some(key) = source {
                assert_eq!(
                    row.source_delivery[key].state,
                    SourceDelivery::NeedsAttention,
                    "{key}"
                );
            }
        }

        // Malformed sibling in activity.sources prevents clearing top-level ingest_rejection.
        {
            let dir = setup_journal();
            let rej = json!({
                "reason_code": "obsidian_invalid",
                "first": "2026-06-01T11:00:00Z",
                "latest": "2026-06-01T11:00:00Z",
                "active_count": 1
            });
            fs::write(
                dir.path().join("link/devices.json"),
                json!({
                    CID: {
                        "last_seen_at": "2026-06-01T11:59:00Z",
                        "ingest_rejection": rej,
                        "sources": {
                            "obsidian": {"ingest_rejection": rej},
                            "corrupt": "not-an-object"
                        }
                    }
                })
                .to_string(),
            )
            .unwrap();
            source_declarations::replace(
                dir.path(),
                CID,
                vec![],
                "2026-06-01T11:59:00Z".to_owned(),
            )
            .unwrap();
            let row = inspect_only(dir.path(), NOW_MS);
            assert_eq!(row.capture_state, ClientCaptureState::Degraded);
            assert!(row.ingest_rejection.is_some());
        }
    }

    #[test]
    fn every_mapped_source_key_passes_paired_declared_vs_omitted_twins() {
        let cases: &[(&str, &[&str])] = &[
            ("", &["screen", "audio"]),
            ("mobile", &["audio", "screen", "location", "camera"]),
            ("mobile-segment", &["audio", "screen", "location", "camera"]),
            ("browser", &["browsers", "browser", "safari"]),
            ("browsers", &["browsers", "browser", "safari"]),
            ("safari", &["browsers", "browser", "safari"]),
            ("tmux", &["terminal", "tmux"]),
            ("terminal", &["terminal", "tmux"]),
            ("watch-audio", &["watch", "watch-audio"]),
            ("watch", &["watch", "watch-audio"]),
            ("folder", &["folder", "folders"]),
            ("folders", &["folder", "folders"]),
            ("photos", &["photos", "folder", "folders"]),
            ("obsidian", &["obsidian"]),
            ("screenshots", &["screenshots"]),
            ("calendar", &["calendar"]),
            ("audio", &["audio"]),
            ("screen", &["screen"]),
            ("location", &["location"]),
            ("camera", &["camera"]),
        ];

        for (ingest_key, decl_keys) in cases {
            // Keeping any single mapped declaration key declared keeps rejection visible.
            for decl_key in *decl_keys {
                let dir = setup_journal();
                let mut ledger = AuthorizationLedger::new(dir.path());
                ledger
                    .record_ingest_rejection(
                        CID,
                        "2026-06-01T11:00:00Z",
                        "journal_write_failed",
                        Some(ingest_key),
                    )
                    .unwrap();
                source_declarations::replace(
                    dir.path(),
                    CID,
                    vec![src(decl_key, State::On)],
                    "2026-06-01T11:59:00Z".to_owned(),
                )
                .unwrap();
                let row = inspect_only(dir.path(), NOW_MS);
                assert_eq!(
                    row.capture_state,
                    ClientCaptureState::Degraded,
                    "ingest={ingest_key} declared={decl_key}"
                );
                assert_eq!(
                    row.source_delivery[*ingest_key].state,
                    SourceDelivery::NeedsAttention,
                    "ingest={ingest_key} declared={decl_key}"
                );
            }

            // Omitting all mapped keys after rejection.latest suppresses it.
            let dir = setup_journal();
            let mut ledger = AuthorizationLedger::new(dir.path());
            ledger
                .record_ingest_rejection(
                    CID,
                    "2026-06-01T11:00:00Z",
                    "journal_write_failed",
                    Some(ingest_key),
                )
                .unwrap();
            source_declarations::replace(
                dir.path(),
                CID,
                vec![],
                "2026-06-01T11:59:00Z".to_owned(),
            )
            .unwrap();
            let row = inspect_only(dir.path(), NOW_MS);
            assert_eq!(row.ingest_rejection, None, "ingest={ingest_key} omitted");
            assert_eq!(
                row.capture_state,
                ClientCaptureState::NoCapture,
                "ingest={ingest_key} omitted"
            );
            assert_eq!(
                row.source_delivery[*ingest_key].ingest_rejection, None,
                "ingest={ingest_key} omitted"
            );
        }
    }

    #[test]
    fn top_level_attribution_handles_retries_unsourced_twins_backward_clock_and_promotion() {
        // 1. Multi-source retry after sibling accept (no unsourced) clears cleanly to Active.
        {
            let dir = setup_journal();
            let mut ledger = AuthorizationLedger::new(dir.path());
            source_declarations::replace(
                dir.path(),
                CID,
                vec![src("calendar", State::On), src("obsidian", State::On)],
                "2026-06-01T11:50:00Z".to_owned(),
            )
            .unwrap();
            ledger
                .record_ingest_rejection(
                    CID,
                    "2026-06-01T11:55:00Z",
                    "obsidian_invalid",
                    Some("obsidian"),
                )
                .unwrap();
            ledger
                .record_accepted_ingest(
                    CID,
                    "2026-06-01T11:56:00Z",
                    seg("20260601", "115600_300"),
                    Some("calendar"),
                )
                .unwrap();
            ledger
                .record_ingest_rejection(
                    CID,
                    "2026-06-01T11:57:00Z",
                    "obsidian_invalid",
                    Some("obsidian"),
                )
                .unwrap();
            ledger
                .record_ingest_rejection(
                    CID,
                    "2026-06-01T11:58:00Z",
                    "obsidian_invalid",
                    Some("obsidian"),
                )
                .unwrap();
            source_declarations::replace(
                dir.path(),
                CID,
                vec![src("calendar", State::On)],
                "2026-06-01T11:59:00Z".to_owned(),
            )
            .unwrap();
            let row = inspect_only(dir.path(), NOW_MS);
            assert_eq!(row.ingest_rejection, None);
            assert_eq!(row.capture_state, ClientCaptureState::Active);
            assert_eq!(row.source_delivery["obsidian"].ingest_rejection, None);
        }

        // 2. Sibling-reset + unsourced rejection twin promotes protocol_version_legacy and stays Degraded.
        {
            let dir = setup_journal();
            let mut ledger = AuthorizationLedger::new(dir.path());
            source_declarations::replace(
                dir.path(),
                CID,
                vec![src("calendar", State::On), src("obsidian", State::On)],
                "2026-06-01T11:50:00Z".to_owned(),
            )
            .unwrap();
            for sec in ["01", "02", "03"] {
                ledger
                    .record_ingest_rejection(
                        CID,
                        &format!("2026-06-01T11:55:{sec}Z"),
                        "obsidian_invalid",
                        Some("obsidian"),
                    )
                    .unwrap();
            }
            ledger
                .record_accepted_ingest(
                    CID,
                    "2026-06-01T11:56:00Z",
                    seg("20260601", "115600_300"),
                    Some("calendar"),
                )
                .unwrap();
            ledger
                .record_ingest_rejection(
                    CID,
                    "2026-06-01T11:57:00Z",
                    "protocol_version_legacy",
                    None,
                )
                .unwrap();
            ledger
                .record_ingest_rejection(
                    CID,
                    "2026-06-01T11:58:00Z",
                    "obsidian_invalid",
                    Some("obsidian"),
                )
                .unwrap();
            source_declarations::replace(
                dir.path(),
                CID,
                vec![src("calendar", State::On)],
                "2026-06-01T11:59:00Z".to_owned(),
            )
            .unwrap();
            let row = inspect_only(dir.path(), NOW_MS);
            assert_eq!(row.capture_state, ClientCaptureState::Degraded);
            assert_eq!(row.source_delivery["obsidian"].ingest_rejection, None);
            let top = row.ingest_rejection.expect("unsourced promoted");
            assert_eq!(top.reason_code, "protocol_version_legacy");
            assert_eq!(top.latest, "2026-06-01T11:57:00Z");
        }

        // 3. Pre-upgrade devices.json without unsourced_ingest_rejection fails closed on unaccounted count/first.
        {
            let dir = setup_journal();
            fs::write(
                dir.path().join("link/devices.json"),
                json!({
                    CID: {
                        "last_seen_at": "2026-06-01T11:59:00Z",
                        "ingest_rejection": {
                            "reason_code": "obsidian_invalid",
                            "first": "2026-06-01T11:55:00Z",
                            "latest": "2026-06-01T11:56:00Z",
                            "active_count": 2
                        },
                        "sources": {
                            "obsidian": {
                                "ingest_rejection": {
                                    "reason_code": "obsidian_invalid",
                                    "first": "2026-06-01T11:56:00Z",
                                    "latest": "2026-06-01T11:56:00Z",
                                    "active_count": 1
                                }
                            }
                        }
                    }
                })
                .to_string(),
            )
            .unwrap();
            source_declarations::replace(
                dir.path(),
                CID,
                vec![],
                "2026-06-01T11:59:00Z".to_owned(),
            )
            .unwrap();
            let row = inspect_only(dir.path(), NOW_MS);
            assert_eq!(row.source_delivery["obsidian"].ingest_rejection, None);
            assert_eq!(row.capture_state, ClientCaptureState::Degraded);
            assert_eq!(row.ingest_rejection.unwrap().active_count, 2);
        }

        // 4. Backward clock step between accept and current streak still promotes active in-streak source.
        {
            let dir = setup_journal();
            let mut ledger = AuthorizationLedger::new(dir.path());
            source_declarations::replace(
                dir.path(),
                CID,
                vec![
                    src("calendar", State::On),
                    src("audio", State::On),
                    src("obsidian", State::On),
                ],
                "2026-06-01T11:50:00Z".to_owned(),
            )
            .unwrap();
            ledger
                .record_accepted_ingest(
                    CID,
                    "2026-06-01T11:59:10Z",
                    seg("20260601", "115910_300"),
                    Some("calendar"),
                )
                .unwrap();
            ledger
                .record_ingest_rejection(
                    CID,
                    "2026-06-01T11:55:00Z",
                    "audio_invalid",
                    Some("audio"),
                )
                .unwrap();
            ledger
                .record_ingest_rejection(
                    CID,
                    "2026-06-01T11:56:00Z",
                    "obsidian_invalid",
                    Some("obsidian"),
                )
                .unwrap();
            source_declarations::replace(
                dir.path(),
                CID,
                vec![src("calendar", State::On), src("audio", State::On)],
                "2026-06-01T11:57:00Z".to_owned(),
            )
            .unwrap();
            let row = inspect_only(dir.path(), NOW_MS);
            assert_eq!(row.source_delivery["obsidian"].ingest_rejection, None);
            assert_eq!(row.capture_state, ClientCaptureState::Degraded);
            assert_eq!(row.ingest_rejection.unwrap().reason_code, "audio_invalid");
        }

        // 5. Sibling-reset + pre-accept active source returns cleanly to Active (not Degraded).
        {
            let dir = setup_journal();
            let mut ledger = AuthorizationLedger::new(dir.path());
            source_declarations::replace(
                dir.path(),
                CID,
                vec![
                    src("audio", State::On),
                    src("calendar", State::On),
                    src("obsidian", State::On),
                ],
                "2026-06-01T11:50:00Z".to_owned(),
            )
            .unwrap();
            ledger
                .record_ingest_rejection(
                    CID,
                    "2026-06-01T11:55:00Z",
                    "audio_invalid",
                    Some("audio"),
                )
                .unwrap();
            ledger
                .record_accepted_ingest(
                    CID,
                    "2026-06-01T11:56:00Z",
                    seg("20260601", "115600_300"),
                    Some("calendar"),
                )
                .unwrap();
            ledger
                .record_ingest_rejection(
                    CID,
                    "2026-06-01T11:57:00Z",
                    "obsidian_invalid",
                    Some("obsidian"),
                )
                .unwrap();
            source_declarations::replace(
                dir.path(),
                CID,
                vec![src("audio", State::On), src("calendar", State::On)],
                "2026-06-01T11:58:00Z".to_owned(),
            )
            .unwrap();
            let row = inspect_only(dir.path(), NOW_MS);
            assert_eq!(row.ingest_rejection, None);
            assert_eq!(row.capture_state, ClientCaptureState::Active);
            assert_eq!(row.source_delivery["obsidian"].ingest_rejection, None);
            assert_eq!(
                row.source_delivery["audio"].state,
                SourceDelivery::NeedsAttention
            );
        }

        // 6. Same-streak promotion (A stays declared, B omitted) + all-suppressed clearing (both omitted).
        {
            let dir = setup_journal();
            let mut ledger = AuthorizationLedger::new(dir.path());
            source_declarations::replace(
                dir.path(),
                CID,
                vec![src("audio", State::On), src("obsidian", State::On)],
                "2026-06-01T11:50:00Z".to_owned(),
            )
            .unwrap();
            ledger
                .record_ingest_rejection(
                    CID,
                    "2026-06-01T11:55:00Z",
                    "audio_invalid",
                    Some("audio"),
                )
                .unwrap();
            ledger
                .record_ingest_rejection(
                    CID,
                    "2026-06-01T11:56:00Z",
                    "obsidian_invalid",
                    Some("obsidian"),
                )
                .unwrap();
            source_declarations::replace(
                dir.path(),
                CID,
                vec![src("audio", State::On)],
                "2026-06-01T11:57:00Z".to_owned(),
            )
            .unwrap();
            let promoted = inspect_only(dir.path(), NOW_MS);
            assert_eq!(promoted.capture_state, ClientCaptureState::Degraded);
            assert_eq!(
                promoted.ingest_rejection.unwrap().reason_code,
                "audio_invalid"
            );
            assert_eq!(promoted.source_delivery["obsidian"].ingest_rejection, None);

            source_declarations::replace(
                dir.path(),
                CID,
                vec![],
                "2026-06-01T11:58:00Z".to_owned(),
            )
            .unwrap();
            let all_cleared = inspect_only(dir.path(), NOW_MS);
            assert_eq!(all_cleared.ingest_rejection, None);
            assert_eq!(all_cleared.capture_state, ClientCaptureState::NoCapture);
            assert_eq!(all_cleared.source_delivery["audio"].ingest_rejection, None);
            assert_eq!(
                all_cleared.source_delivery["obsidian"].ingest_rejection,
                None
            );
        }

        // 7. Same-millisecond tie with different reason code promotes the active source's reason.
        {
            let dir = setup_journal();
            let mut ledger = AuthorizationLedger::new(dir.path());
            source_declarations::replace(
                dir.path(),
                CID,
                vec![src("audio", State::On), src("obsidian", State::On)],
                "2026-06-01T11:50:00Z".to_owned(),
            )
            .unwrap();
            ledger
                .record_ingest_rejection(
                    CID,
                    "2026-06-01T11:55:00Z",
                    "audio_invalid",
                    Some("audio"),
                )
                .unwrap();
            ledger
                .record_ingest_rejection(
                    CID,
                    "2026-06-01T11:55:00Z",
                    "obsidian_invalid",
                    Some("obsidian"),
                )
                .unwrap();
            source_declarations::replace(
                dir.path(),
                CID,
                vec![src("audio", State::On)],
                "2026-06-01T11:56:00Z".to_owned(),
            )
            .unwrap();
            let row = inspect_only(dir.path(), NOW_MS);
            assert_eq!(row.capture_state, ClientCaptureState::Degraded);
            assert_eq!(row.ingest_rejection.unwrap().reason_code, "audio_invalid");
        }

        // 8. Sibling-accepted top == None stays None when remaining failing source is omitted.
        {
            let dir = setup_journal();
            let mut ledger = AuthorizationLedger::new(dir.path());
            source_declarations::replace(
                dir.path(),
                CID,
                vec![src("audio", State::On), src("obsidian", State::On)],
                "2026-06-01T11:50:00Z".to_owned(),
            )
            .unwrap();
            ledger
                .record_ingest_rejection(
                    CID,
                    "2026-06-01T11:55:00Z",
                    "obsidian_invalid",
                    Some("obsidian"),
                )
                .unwrap();
            ledger
                .record_accepted_ingest(
                    CID,
                    "2026-06-01T11:56:00Z",
                    seg("20260601", "115600_300"),
                    Some("audio"),
                )
                .unwrap();
            let before = inspect_only(dir.path(), NOW_MS);
            assert_eq!(before.ingest_rejection, None);
            assert_eq!(before.capture_state, ClientCaptureState::Active);
            assert_eq!(
                before.source_delivery["obsidian"].state,
                SourceDelivery::NeedsAttention
            );

            source_declarations::replace(
                dir.path(),
                CID,
                vec![src("audio", State::On)],
                "2026-06-01T11:57:00Z".to_owned(),
            )
            .unwrap();
            let after = inspect_only(dir.path(), NOW_MS);
            assert_eq!(after.ingest_rejection, None);
            assert_eq!(after.capture_state, ClientCaptureState::Active);
            assert_eq!(after.source_delivery["obsidian"].ingest_rejection, None);
            assert_eq!(
                after.source_delivery["obsidian"].state,
                SourceDelivery::Unknown
            );
        }
    }
}

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Live cache of relay health reflected by Callosum.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Deserialize;
use serde_json::{Map, Value};
use solstone_core_callosum::{CallosumEnvelope, CallosumSocketConnection};

/// The producer-shaped relay health record plus the broker timestamp.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RelayHealthCache {
    pub(crate) state: String,
    pub(crate) listen_generation: Option<u64>,
    pub(crate) last_successful_relay_tunnel_at: Option<u64>,
    pub(crate) last_relay_tunnel_error: Option<String>,
    pub(crate) last_relay_tunnel_error_at: Option<u64>,
    pub(crate) relay_tunnel_error_status: Option<u16>,
    pub(crate) relay_admission_saturated_count: u64,
    pub(crate) last_relay_listener_ack_at: Option<u64>,
    pub(crate) last_relay_listener_ack_generation: Option<u64>,
    pub(crate) ts: i64,
}

pub(crate) type RelayHealthCacheStore = Arc<Mutex<Option<RelayHealthCache>>>;

#[derive(Deserialize)]
struct RelayHealthPayload {
    state: String,
    #[serde(default)]
    listen_generation: Option<u64>,
    last_successful_relay_tunnel_at: Option<u64>,
    last_relay_tunnel_error: Option<String>,
    last_relay_tunnel_error_at: Option<u64>,
    relay_tunnel_error_status: Option<u16>,
    relay_admission_saturated_count: u64,
    last_relay_listener_ack_at: Option<u64>,
    last_relay_listener_ack_generation: Option<u64>,
}

pub(crate) fn parse_relay_health_event(
    envelope: &CallosumEnvelope,
    now_ms: i64,
) -> Result<RelayHealthCache, serde_json::Error> {
    let payload: RelayHealthPayload =
        serde_json::from_value(Value::Object(envelope.extra.clone()))?;
    Ok(RelayHealthCache {
        state: payload.state,
        listen_generation: payload.listen_generation,
        last_successful_relay_tunnel_at: payload.last_successful_relay_tunnel_at,
        last_relay_tunnel_error: payload.last_relay_tunnel_error,
        last_relay_tunnel_error_at: payload.last_relay_tunnel_error_at,
        relay_tunnel_error_status: payload.relay_tunnel_error_status,
        relay_admission_saturated_count: payload.relay_admission_saturated_count,
        last_relay_listener_ack_at: payload.last_relay_listener_ack_at,
        last_relay_listener_ack_generation: payload.last_relay_listener_ack_generation,
        ts: envelope
            .ts
            .filter(|timestamp| *timestamp != 0)
            .unwrap_or(now_ms),
    })
}

pub(crate) use solstone_core_spl::LINK_HEALTH_FRESHNESS_MS;

pub(crate) fn replace_if_not_stale(
    store: &RelayHealthCacheStore,
    candidate: RelayHealthCache,
) -> bool {
    let Some(candidate_generation) = candidate.listen_generation else {
        return false;
    };
    let mut cache = store
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(current) = cache.as_ref()
        && let Some(current_generation) = current.listen_generation
        && candidate_generation < current_generation
    {
        let Some(delta) = candidate.ts.checked_sub(current.ts) else {
            return false;
        };
        if delta <= LINK_HEALTH_FRESHNESS_MS {
            return false;
        }
    }
    *cache = Some(candidate);
    true
}

pub(crate) async fn subscribe_relay_health(
    journal_root: PathBuf,
    store: RelayHealthCacheStore,
    wake: Option<Arc<tokio::sync::Notify>>,
) {
    let mut connection =
        CallosumSocketConnection::new(journal_root.join("health/callosum.sock"), Map::new());
    connection.start();
    while let Some(envelope) = connection.next_message().await {
        if envelope.tract != "link" || envelope.event != solstone_core_spl::LINK_HEALTH_EVENT {
            continue;
        }
        match parse_relay_health_event(&envelope, now_ms()) {
            Ok(candidate) => {
                let previous = store
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner())
                    .clone();
                if replace_if_not_stale(&store, candidate.clone())
                    && let Some(notify) = wake.as_ref()
                    && should_wake_renewal(previous.as_ref(), &candidate)
                {
                    notify.notify_one();
                }
            }
            Err(error) => log::debug!("ignored malformed relay health event: {error}"),
        }
    }
}

fn should_wake_renewal(previous: Option<&RelayHealthCache>, candidate: &RelayHealthCache) -> bool {
    let is_actionable_error = matches!(
        candidate.last_relay_tunnel_error.as_deref(),
        Some(
            solstone_core_spl::REASON_SERVICE_TOKEN_REJECTED
                | solstone_core_spl::REASON_RELAY_SUSPENDED
        )
    ) || (candidate.last_relay_tunnel_error.as_deref()
        == Some(solstone_core_spl::REASON_RELAY_TUNNEL_REJECTED)
        && candidate.relay_tunnel_error_status == Some(402));
    let error_changed = is_actionable_error
        && previous.is_none_or(|prev| {
            prev.last_relay_tunnel_error != candidate.last_relay_tunnel_error
                || prev.last_relay_tunnel_error_at != candidate.last_relay_tunnel_error_at
                || prev.relay_tunnel_error_status != candidate.relay_tunnel_error_status
        });
    let connected_transition =
        candidate.state == "connected" && previous.is_none_or(|prev| prev.state != "connected");
    let ack_advanced = candidate.last_relay_listener_ack_generation.is_some()
        && previous.is_none_or(|prev| {
            prev.last_relay_listener_ack_generation != candidate.last_relay_listener_ack_generation
        });
    error_changed || connected_transition || ack_advanced
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| i64::try_from(duration.as_millis()).unwrap_or(i64::MAX))
        .unwrap_or_default()
}

pub(crate) fn service_token_health_from_cache(
    cache: Option<&RelayHealthCache>,
    now_ms: i64,
) -> solstone_core_spl::ServiceTokenHealth {
    match cache {
        Some(entry) => solstone_core_spl::ServiceTokenHealth {
            event_at_ms: Some(entry.ts),
            reason: entry.last_relay_tunnel_error.clone(),
            tunnel_error_at_ms: entry
                .last_relay_tunnel_error_at
                .and_then(|t| i64::try_from(t).ok()),
            tunnel_success_at_ms: entry
                .last_successful_relay_tunnel_at
                .and_then(|t| i64::try_from(t).ok()),
            now_ms,
            error_status: entry.relay_tunnel_error_status,
            state: Some(entry.state.clone()),
            listen_generation: entry.listen_generation.and_then(|g| i64::try_from(g).ok()),
            last_ack_generation: entry
                .last_relay_listener_ack_generation
                .and_then(|g| i64::try_from(g).ok()),
        },
        None => solstone_core_spl::ServiceTokenHealth {
            event_at_ms: None,
            reason: None,
            tunnel_error_at_ms: None,
            tunnel_success_at_ms: None,
            now_ms,
            error_status: None,
            state: None,
            listen_generation: None,
            last_ack_generation: None,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn envelope(ts: Option<i64>, generation: Option<u64>) -> CallosumEnvelope {
        let mut extra = serde_json::from_value::<Map<String, Value>>(json!({
            "state": "reconnecting",
            "listen_generation": generation,
            "last_successful_relay_tunnel_at": 201,
            "last_relay_tunnel_error": "service_token_rejected",
            "last_relay_tunnel_error_at": 202,
            "relay_tunnel_error_status": 503,
            "relay_admission_saturated_count": 203,
            "last_relay_listener_ack_at": 204,
            "last_relay_listener_ack_generation": 205,
        }))
        .expect("health fields are an object");
        if generation.is_none() {
            extra.remove("listen_generation");
        }
        CallosumEnvelope {
            tract: "link".to_owned(),
            event: solstone_core_spl::LINK_HEALTH_EVENT.to_owned(),
            ts,
            extra,
        }
    }

    #[test]
    fn complete_payload_round_trips_with_producer_spelling() {
        let cache = parse_relay_health_event(&envelope(Some(206), Some(200)), 999)
            .expect("complete health parses");
        assert_eq!(cache.state, "reconnecting");
        assert_eq!(cache.listen_generation, Some(200));
        assert_eq!(cache.last_successful_relay_tunnel_at, Some(201));
        assert_eq!(
            cache.last_relay_tunnel_error.as_deref(),
            Some("service_token_rejected")
        );
        assert_eq!(cache.last_relay_tunnel_error_at, Some(202));
        assert_eq!(cache.relay_tunnel_error_status, Some(503));
        assert_eq!(cache.relay_admission_saturated_count, 203);
        assert_eq!(cache.last_relay_listener_ack_at, Some(204));
        assert_eq!(cache.last_relay_listener_ack_generation, Some(205));
        assert_eq!(cache.ts, 206);
    }

    #[test]
    fn zero_and_absent_timestamp_use_now() {
        assert_eq!(
            parse_relay_health_event(&envelope(Some(0), Some(1)), 700)
                .expect("zero timestamp parses")
                .ts,
            700
        );
        assert_eq!(
            parse_relay_health_event(&envelope(None, Some(1)), 701)
                .expect("absent timestamp naturally parses")
                .ts,
            701
        );
    }

    #[test]
    fn generation_guard_rejects_missing_and_older_but_refreshes_equal() {
        let store = Arc::new(Mutex::new(None));
        assert!(!replace_if_not_stale(
            &store,
            parse_relay_health_event(&envelope(Some(1), None), 1).expect("partial parses"),
        ));
        assert!(replace_if_not_stale(
            &store,
            parse_relay_health_event(&envelope(Some(10), Some(0)), 1).expect("initial parses"),
        ));
        assert!(!replace_if_not_stale(
            &store,
            parse_relay_health_event(&envelope(Some(11), None), 1).expect("partial parses"),
        ));
        assert!(replace_if_not_stale(
            &store,
            parse_relay_health_event(&envelope(Some(12), Some(0)), 1).expect("equal parses"),
        ));
        assert!(replace_if_not_stale(
            &store,
            parse_relay_health_event(&envelope(Some(13), Some(0)), 1).expect("equal parses"),
        ));
        assert!(replace_if_not_stale(
            &store,
            parse_relay_health_event(&envelope(Some(14), Some(1)), 1).expect("newer parses"),
        ));
        assert!(!replace_if_not_stale(
            &store,
            parse_relay_health_event(&envelope(Some(15), Some(0)), 1).expect("older parses"),
        ));
        assert_eq!(
            store
                .lock()
                .expect("cache lock")
                .as_ref()
                .expect("cached")
                .ts,
            14
        );
    }

    #[test]
    fn older_listener_generation_replaces_a_cached_payload_outside_the_freshness_window() {
        let store = Arc::new(Mutex::new(None));
        // Cache generation 40 at ts = 100_000.
        assert!(replace_if_not_stale(
            &store,
            parse_relay_health_event(&envelope(Some(100_000), Some(40)), 100_000)
                .expect("gen 40 parses"),
        ));

        // Candidate generation 1 at ts = 190_000 (delta = 90_000) is rejected.
        assert!(!replace_if_not_stale(
            &store,
            parse_relay_health_event(&envelope(Some(190_000), Some(1)), 190_000)
                .expect("gen 1 parses"),
        ));

        // Candidate generation 1 at ts = 190_001 (delta = 90_001) replaces it.
        assert!(replace_if_not_stale(
            &store,
            parse_relay_health_event(&envelope(Some(190_001), Some(1)), 190_001)
                .expect("gen 1 parses"),
        ));
        assert_eq!(
            store
                .lock()
                .expect("cache lock")
                .as_ref()
                .expect("cached")
                .listen_generation,
            Some(1)
        );

        // A higher generation than the cached one (e.g. 5) replaces it without that gap.
        assert!(replace_if_not_stale(
            &store,
            parse_relay_health_event(&envelope(Some(190_005), Some(5)), 190_005)
                .expect("gen 5 parses"),
        ));
        assert_eq!(
            store
                .lock()
                .expect("cache lock")
                .as_ref()
                .expect("cached")
                .listen_generation,
            Some(5)
        );
    }

    #[test]
    fn service_token_health_is_refused() {
        use solstone_core_spl::service_token_health_is_refused;

        let now_ms = 1_000_000;

        // 1. No entry (None) -> not refused
        let health = service_token_health_from_cache(None, now_ms);
        assert!(!service_token_health_is_refused(&health));

        let make_cache =
            |ts: i64, reason: Option<&str>, err_at: Option<u64>, succ_at: Option<u64>| {
                RelayHealthCache {
                    state: "listening".to_owned(),
                    listen_generation: Some(1),
                    last_successful_relay_tunnel_at: succ_at,
                    last_relay_tunnel_error: reason.map(str::to_owned),
                    last_relay_tunnel_error_at: err_at,
                    relay_tunnel_error_status: None,
                    relay_admission_saturated_count: 0,
                    last_relay_listener_ack_at: None,
                    last_relay_listener_ack_generation: None,
                    ts,
                }
            };

        // 2. Fresh, current service_token_rejected -> refused
        let fresh_current = make_cache(
            now_ms - 10_000,
            Some("service_token_rejected"),
            Some(100),
            Some(50),
        );
        let health = service_token_health_from_cache(Some(&fresh_current), now_ms);
        assert!(service_token_health_is_refused(&health));

        // Future event_at_ms counts as fresh
        let future_event = make_cache(
            now_ms + 10_000,
            Some("service_token_rejected"),
            Some(100),
            Some(50),
        );
        let health = service_token_health_from_cache(Some(&future_event), now_ms);
        assert!(service_token_health_is_refused(&health));

        // 3. Stale entry (> 90_000 ms old) -> not refused
        let stale = make_cache(
            now_ms - 90_001,
            Some("service_token_rejected"),
            Some(100),
            Some(50),
        );
        let health = service_token_health_from_cache(Some(&stale), now_ms);
        assert!(!service_token_health_is_refused(&health));

        // 4. Non-current error (success after error) -> not refused
        let non_current = make_cache(
            now_ms - 10_000,
            Some("service_token_rejected"),
            Some(50),
            Some(100),
        );
        let health = service_token_health_from_cache(Some(&non_current), now_ms);
        assert!(!service_token_health_is_refused(&health));

        // 5. Any other reason -> not refused
        let other_reason = make_cache(
            now_ms - 10_000,
            Some("relay_tunnel_rejected"),
            Some(100),
            Some(50),
        );
        let health = service_token_health_from_cache(Some(&other_reason), now_ms);
        assert!(!service_token_health_is_refused(&health));

        let no_reason = make_cache(now_ms - 10_000, None, Some(100), Some(50));
        let health = service_token_health_from_cache(Some(&no_reason), now_ms);
        assert!(!service_token_health_is_refused(&health));
    }
}

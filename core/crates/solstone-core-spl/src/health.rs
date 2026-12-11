// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

pub const REASON_HOME_MISSING_MOBILE: &str = "home_missing_mobile";
pub const REASON_SERVICE_TOKEN_REJECTED: &str = "service_token_rejected";
pub const REASON_RELAY_SUSPENDED: &str = "relay_suspended";
pub const REASON_RELAY_TUNNEL_REJECTED: &str = "relay_tunnel_rejected";
pub const REASON_RELAY_TUNNEL_UNREACHABLE: &str = "relay_tunnel_unreachable";
pub const REASON_LOCAL_PRIVATE_LISTENER_UNREACHABLE: &str = "local_private_listener_unreachable";
pub const REASON_RELAY_ADMISSION_SATURATED: &str = "relay_admission_saturated";

pub const OFFLINE_TUNNEL_REASONS: [&str; 3] = [
    REASON_SERVICE_TOKEN_REJECTED,
    REASON_RELAY_SUSPENDED,
    REASON_LOCAL_PRIVATE_LISTENER_UNREACHABLE,
];
pub const LINK_HEALTH_EVENT: &str = "health";
pub const LINK_HEALTH_FRESHNESS_MS: i64 = 90_000;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ServiceTokenHealth {
    pub event_at_ms: Option<i64>,
    pub reason: Option<String>,
    pub error_status: Option<u16>,
    pub state: Option<String>,
    pub listen_generation: Option<i64>,
    pub last_ack_generation: Option<i64>,
    pub tunnel_error_at_ms: Option<i64>,
    pub tunnel_success_at_ms: Option<i64>,
    pub now_ms: i64,
}

fn health_is_fresh(health: &ServiceTokenHealth) -> bool {
    health
        .event_at_ms
        .is_some_and(|ts| health.now_ms - ts <= LINK_HEALTH_FRESHNESS_MS)
}

fn health_error_is_current(health: &ServiceTokenHealth) -> bool {
    let error_at = health.tunnel_error_at_ms.unwrap_or(0);
    let success_at = health.tunnel_success_at_ms.unwrap_or(0);
    error_at >= success_at
}

pub fn service_token_health_is_refused(health: &ServiceTokenHealth) -> bool {
    if !health_is_fresh(health) {
        return false;
    }
    let is_token_rejected = health.reason.as_deref() == Some(REASON_SERVICE_TOKEN_REJECTED);
    is_token_rejected && health_error_is_current(health)
}

pub fn service_token_health_is_suspended(health: &ServiceTokenHealth) -> bool {
    if !health_is_fresh(health) || !health_error_is_current(health) {
        return false;
    }
    health.reason.as_deref() == Some(REASON_RELAY_SUSPENDED)
        || (health.reason.as_deref() == Some(REASON_RELAY_TUNNEL_REJECTED)
            && health.error_status == Some(403))
}

pub fn service_token_health_is_legacy_lapsed(health: &ServiceTokenHealth) -> bool {
    if !health_is_fresh(health) || !health_error_is_current(health) {
        return false;
    }
    health.reason.as_deref() == Some(REASON_RELAY_TUNNEL_REJECTED)
        && health.error_status == Some(402)
}

/// True only when the listener is freshly `connected` on its current listen
/// generation with a matching ack and no current refusal, suspension, or lapse.
pub fn service_token_health_is_admitted(health: &ServiceTokenHealth) -> bool {
    if !health_is_fresh(health) {
        return false;
    }
    if health.state.as_deref() != Some("connected") {
        return false;
    }
    let Some(listen_gen) = health.listen_generation else {
        return false;
    };
    if health.last_ack_generation != Some(listen_gen) {
        return false;
    }
    !service_token_health_is_refused(health)
        && !service_token_health_is_suspended(health)
        && !service_token_health_is_legacy_lapsed(health)
}

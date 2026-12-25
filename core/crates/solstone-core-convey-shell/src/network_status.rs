// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Native network status, identity, and local-endpoint read routes.

use std::fs;
use std::net::{IpAddr, Ipv4Addr};
use std::sync::Arc;

use axum::Json;
use axum::extract::Extension;
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use jiff::Timestamp;
use serde::Serialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use solstone_core_convey_http::coalesce::ResponseLocale;
use solstone_core_convey_http::gate::require_access;
use solstone_core_convey_http::identity::AccessBasis;
use solstone_core_sol_link::committed::{
    CommittedIdentity, CommittedIdentityError, load_committed_identity,
};
use solstone_core_sol_link::mark::mark_from_jid;
use solstone_core_sol_link::pairing::addresses::{
    AddressError, EndpointScope, PairingSnapshot, SystemInterfaceSource, SystemRouteIpv4Source,
    resolve_pair_link_candidates, snapshot_from_sources,
};
use solstone_core_sol_link::pairing::check_home_address;
use solstone_core_spl::{
    LinkServiceTokenRead, LinkStateRead, OFFLINE_TUNNEL_REASONS, RenewalHealthStatus,
    RenewalStatusSnapshot, RenewalStatusStore, SERVICES_CREDENTIAL_ISSUER, TokenKind,
    classify_service_token, load_link_service_token, load_link_state, read_link_intent,
    service_token_health_is_legacy_lapsed, service_token_health_is_suspended,
};
use solstone_core_thinking::confidential::OperationRegistry;
use solstone_core_time::{Precision, utc_z};

use solstone_core_journal_config::read_direct_door_port;

use crate::JournalRoot;
use crate::link_health_cache::{
    LINK_HEALTH_FRESHNESS_MS, RelayHealthCache, RelayHealthCacheStore,
    service_token_health_from_cache,
};
use crate::network::read_posture;
use crate::network_writes::{
    FreePrivateNetworkOverride, NetworkOperationsOverride, resolve_free_private_network,
};
use crate::window_catalog::{self, response_locale};

const DEFAULT_RELAY_URL: &str = "https://link.solstone.app";

/// The non-I/O health fields published by the status route.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct LinkHealthProjection {
    pub(crate) state: Option<String>,
    pub(crate) last_link_event_at: Option<i64>,
    pub(crate) relay_listen_generation: Option<i64>,
    pub(crate) last_successful_relay_tunnel_at: Option<i64>,
    pub(crate) last_relay_tunnel_error: Option<String>,
    pub(crate) last_relay_tunnel_error_at: Option<i64>,
    pub(crate) last_relay_listener_ack_at: Option<i64>,
    pub(crate) last_relay_listener_ack_generation: Option<i64>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum LinkPosture {
    Direct,
    Spl,
}

impl LinkPosture {
    fn from_read(posture: &str) -> Self {
        if posture == "spl" {
            Self::Spl
        } else {
            Self::Direct
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Direct => "direct",
            Self::Spl => "spl",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum SplServiceState {
    NotEnabled,
    Enabled,
    Inconsistent,
}

impl SplServiceState {
    fn as_str(self) -> &'static str {
        match self {
            Self::NotEnabled => "not_enabled",
            Self::Enabled => "enabled",
            Self::Inconsistent => "inconsistent",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum RelayState {
    NotEnrolled,
    Connecting,
    Parked,
    Reconnecting,
    Offline,
}

impl RelayState {
    fn as_str(self) -> &'static str {
        match self {
            Self::NotEnrolled => "not-enrolled",
            Self::Connecting => "connecting",
            Self::Parked => "parked",
            Self::Reconnecting => "reconnecting",
            Self::Offline => "offline",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Reachability {
    LanUnreachable,
    Online,
    NotEnrolled,
    FinishingSetup,
    Reconnecting,
    Offline,
}

impl Reachability {
    fn as_str(self) -> &'static str {
        match self {
            Self::LanUnreachable => "lan-unreachable",
            Self::Online => "online",
            Self::NotEnrolled => "not-enrolled",
            Self::FinishingSetup => "finishing-setup",
            Self::Reconnecting => "reconnecting",
            Self::Offline => "offline",
        }
    }
}

#[derive(Serialize)]
pub(crate) struct HomeCandidate {
    pub(crate) address: String,
    pub(crate) selected: bool,
    pub(crate) source: &'static str,
}

#[derive(Serialize)]
pub(crate) struct VpnCandidate {
    pub(crate) label: &'static str,
    pub(crate) address: String,
}

/// An address paired devices store and dial, with the scope that labels it.
#[derive(Serialize)]
pub(crate) struct DeviceAddress {
    pub(crate) address: String,
    pub(crate) scope: &'static str,
}

#[derive(Serialize)]
pub(crate) struct VpnStatus {
    pub(crate) active: Option<Value>,
    pub(crate) candidates: Vec<VpnCandidate>,
}

#[derive(Serialize)]
pub(crate) struct StatusBody {
    pub(crate) ca_fingerprint: Option<String>,
    pub(crate) device_addresses: Vec<DeviceAddress>,
    pub(crate) enrolled: bool,
    pub(crate) home_address: Option<String>,
    pub(crate) home_address_unusable: Option<&'static str>,
    pub(crate) home_candidates: Vec<HomeCandidate>,
    pub(crate) home_candidates_error: Option<String>,
    pub(crate) home_candidates_state: &'static str,
    pub(crate) home_label: Option<String>,
    pub(crate) instance_id: Option<String>,
    pub(crate) lan_accessible: bool,
    pub(crate) last_link_event_at: Option<i64>,
    pub(crate) last_relay_listener_ack_at: Option<i64>,
    pub(crate) last_relay_listener_ack_generation: Option<i64>,
    pub(crate) last_relay_tunnel_error: Option<String>,
    pub(crate) last_relay_tunnel_error_at: Option<i64>,
    pub(crate) last_successful_relay_tunnel_at: Option<i64>,
    pub(crate) posture: &'static str,
    pub(crate) reachability: &'static str,
    pub(crate) relay_listen_generation: Option<i64>,
    /// Why `relay_state` is `offline`; null in every other state.
    pub(crate) relay_offline_reason: Option<&'static str>,
    pub(crate) relay_state: &'static str,
    pub(crate) relay_url: String,
    pub(crate) vpn: VpnStatus,
}

pub(crate) struct StatusInputs<'a> {
    pub(crate) locale: &'a str,
    pub(crate) link_state: LinkStateRead,
    pub(crate) token_present: bool,
    pub(crate) posture: LinkPosture,
    pub(crate) relay_url: String,
    pub(crate) ca_fingerprint: Option<String>,
    pub(crate) health: Option<&'a LinkHealthProjection>,
    pub(crate) home_address: Option<String>,
    pub(crate) snapshot: Result<PairingSnapshot, AddressError>,
    pub(crate) now_ms: i64,
    pub(crate) direct_port: u16,
}

#[derive(Serialize)]
struct IdentityBody {
    committed: bool,
    instance_id: Option<String>,
    mark: Option<Value>,
    availability: &'static str,
}

#[derive(Serialize)]
struct PrivateLinkActions {
    enable: bool,
    disable: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    cancel: Option<bool>,
}

#[derive(Serialize)]
pub(crate) struct PrivateLinkBody {
    success: bool,
    service: &'static str,
    pub(crate) state: &'static str,
    pub(crate) posture: &'static str,
    enrolled: bool,
    relay_url: String,
    actions: PrivateLinkActions,
    operation: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    credential_mode: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) reach_condition: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pending: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    renewal: Option<Value>,
}

#[derive(Serialize)]
struct LocalEndpointBody {
    ip: String,
    port: u16,
    scope: &'static str,
}

#[derive(Serialize)]
struct LocalEndpointsBody {
    v: u8,
    endpoints: Vec<LocalEndpointBody>,
    ttl_s: u16,
    generated_at: String,
}

pub(crate) async fn status(
    Extension(root): Extension<Arc<JournalRoot>>,
    locale: Option<Extension<ResponseLocale>>,
    health_cache: Option<Extension<RelayHealthCacheStore>>,
    snapshot: Option<Extension<PairingSnapshot>>,
) -> Response {
    let posture = LinkPosture::from_read(read_posture(&root.0));
    let config = read_config(&root.0);
    let snapshot = snapshot
        .map(|Extension(snapshot)| Ok(snapshot))
        .unwrap_or_else(|| snapshot_from_sources(&SystemInterfaceSource, &SystemRouteIpv4Source));
    let token_present = matches!(
        load_link_service_token(&root.0),
        LinkServiceTokenRead::Present(_)
    );
    let health = health_cache.and_then(|Extension(health_cache)| {
        health_cache
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
            .as_ref()
            .map(project_relay_health)
    });
    let direct_port = match read_direct_door_port(&root.0) {
        Ok(port) => port,
        Err(_) => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    };
    let body = match build_status_body(StatusInputs {
        locale: response_locale(locale),
        link_state: load_link_state(&root.0),
        token_present,
        posture,
        relay_url: relay_url(
            std::env::var("SOL_LINK_RELAY_URL").ok().as_deref(),
            config.as_ref(),
        ),
        ca_fingerprint: ca_fingerprint(load_committed_identity(&root.0).ok().as_ref()),
        health: health.as_ref(),
        home_address: configured_home_address(config.as_ref()),
        snapshot,
        now_ms: Timestamp::now().as_millisecond(),
        direct_port,
    }) {
        Ok(body) => body,
        Err(_) => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    };
    ([(header::VARY, "X-Solstone-Locale")], Json(body)).into_response()
}

pub(crate) async fn identity(Extension(root): Extension<Arc<JournalRoot>>) -> Response {
    Json(build_identity_body(load_committed_identity(&root.0))).into_response()
}

pub(crate) async fn private_link(
    Extension(root): Extension<Arc<JournalRoot>>,
    Extension(operations): Extension<Arc<OperationRegistry>>,
    override_operations: Option<Extension<NetworkOperationsOverride>>,
    health_cache: Option<Extension<RelayHealthCacheStore>>,
    renewal_status: Option<Extension<RenewalStatusStore>>,
    free_override: Option<Extension<FreePrivateNetworkOverride>>,
    locale: Option<Extension<ResponseLocale>>,
) -> Response {
    let operations = override_operations
        .map(|Extension(value)| value.0)
        .unwrap_or(operations);
    let free_mode = resolve_free_private_network(free_override.map(|Extension(value)| value));
    let cache_snapshot = health_cache.and_then(|Extension(cache)| {
        cache
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
    });
    let renewal_snapshot = renewal_status.map(|Extension(store)| store.snapshot());
    let now = Timestamp::now();
    Json(private_link_body_with_context(
        &root.0,
        Some(window_catalog::localize_handoff(
            operations.operation_raw("spl"),
            response_locale(locale),
            solstone_core_journal_config::read_configured_language(&root.0),
        )),
        free_mode,
        cache_snapshot.as_ref(),
        renewal_snapshot.as_ref(),
        now.as_second(),
        now.as_millisecond(),
    ))
    .into_response()
}

pub(crate) fn private_link_body(
    journal_root: &std::path::Path,
    operation: Option<Value>,
) -> PrivateLinkBody {
    let posture = LinkPosture::from_read(read_posture(journal_root));
    let token_present = matches!(
        load_link_service_token(journal_root),
        LinkServiceTokenRead::Present(_)
    );
    build_private_link_body(
        posture,
        token_present,
        relay_url(
            std::env::var("SOL_LINK_RELAY_URL").ok().as_deref(),
            read_config(journal_root).as_ref(),
        ),
        operation,
    )
}

pub(crate) fn private_link_body_with_context(
    journal_root: &std::path::Path,
    operation: Option<Value>,
    free_mode: bool,
    health_cache: Option<&RelayHealthCache>,
    renewal_snapshot: Option<&RenewalStatusSnapshot>,
    now_unix: i64,
    now_ms: i64,
) -> PrivateLinkBody {
    if !free_mode {
        return private_link_body(journal_root, operation);
    }
    let posture = LinkPosture::from_read(read_posture(journal_root));
    let token_read = load_link_service_token(journal_root);
    let intent = read_link_intent(journal_root);
    let resolved_relay_url = relay_url(
        std::env::var("SOL_LINK_RELAY_URL").ok().as_deref(),
        read_config(journal_root).as_ref(),
    );
    let (token_present, credential_mode, free_claims) = match &token_read {
        LinkServiceTokenRead::Present(token) => {
            match classify_service_token(token.as_str(), SERVICES_CREDENTIAL_ISSUER) {
                Some(TokenKind::Free(claims)) => (true, "free", Some(claims)),
                _ => (true, "legacy", None),
            }
        }
        LinkServiceTokenRead::Missing
        | LinkServiceTokenRead::Unreadable
        | LinkServiceTokenRead::Malformed => (false, "none", None),
    };
    let token_corrupt = matches!(
        token_read,
        LinkServiceTokenRead::Unreadable | LinkServiceTokenRead::Malformed
    );
    let token_health = service_token_health_from_cache(health_cache, now_ms);
    let renewal = renewal_snapshot.cloned().unwrap_or_default();
    let health_projection = health_cache.map(project_relay_health);

    let is_suspended = (posture == LinkPosture::Spl
        && service_token_health_is_suspended(&token_health))
        || renewal.relay_suspended;
    let is_abuse_paused = renewal.status == RenewalHealthStatus::Paused && !is_suspended;
    let is_confirmed_lapsed = posture == LinkPosture::Spl
        && !is_suspended
        && !is_abuse_paused
        && (matches!(token_read, LinkServiceTokenRead::Missing)
            || (free_claims.is_none()
                && (service_token_health_is_legacy_lapsed(&token_health)
                    || renewal.legacy_lapsed)));

    let (state, reach_condition, enable, disable, cancel) =
        if let Some(pending) = intent.pending_enable.as_ref() {
            let condition = if matches!(
                pending.reason_code.as_deref(),
                Some("enrollments_paused" | "new_homes_paused")
            ) || renewal.status == RenewalHealthStatus::EnrollmentsPaused
            {
                "enrollments_paused"
            } else {
                "pending"
            };
            ("pending", condition, false, false, true)
        } else if posture == LinkPosture::Direct {
            let condition = if is_suspended {
                "suspended"
            } else if is_abuse_paused {
                "paused"
            } else {
                "off"
            };
            (
                "not_enabled",
                condition,
                !(is_suspended || is_abuse_paused),
                false,
                false,
            )
        } else if token_corrupt {
            ("inconsistent", "off", true, true, false)
        } else if is_suspended {
            if token_present {
                ("enabled", "suspended", false, true, false)
            } else {
                ("not_enabled", "suspended", false, false, false)
            }
        } else if is_abuse_paused {
            if token_present {
                ("enabled", "paused", false, true, false)
            } else {
                ("not_enabled", "paused", false, false, false)
            }
        } else if is_confirmed_lapsed {
            ("not_enabled", "lapsed", true, false, false)
        } else {
            let expired_free = free_claims
                .as_ref()
                .is_some_and(|claims| claims.exp <= now_unix);
            let (relay_state, _) =
                derive_relay_state(posture, token_present, health_projection.as_ref(), now_ms);
            let condition = if expired_free || renewal.status == RenewalHealthStatus::Outage {
                "renewal_outage"
            } else if renewal.status == RenewalHealthStatus::Retrying {
                "renewal_retrying"
            } else if relay_state == RelayState::Parked {
                "ready"
            } else {
                "connecting"
            };
            ("enabled", condition, false, true, false)
        };

    let pending_json = match intent.pending_enable.as_ref() {
        Some(pending) => serde_json::json!({
            "generation": pending.generation,
            "started_at": format_unix_rfc3339(pending.started_at),
            "reason_code": pending.reason_code,
            "retry_after_at": pending.retry_after_unix.and_then(format_unix_rfc3339),
        }),
        None => Value::Null,
    };

    let renewal_status_str = match reach_condition {
        "renewal_outage" => "outage",
        "paused" | "suspended" => "paused",
        "enrollments_paused" => "enrollments_paused",
        _ => match renewal.status {
            RenewalHealthStatus::Pending => "retrying",
            other => other.as_str(),
        },
    };
    let expires_at = free_claims
        .as_ref()
        .map(|claims| claims.exp)
        .or(renewal.expires_at_unix)
        .and_then(format_unix_rfc3339);
    let last_error_code = match reach_condition {
        "suspended" => Some("relay_suspended".to_owned()),
        "paused" => Some("reach_paused".to_owned()),
        "lapsed" => Some("legacy_lapsed".to_owned()),
        "renewal_outage" => renewal
            .last_error_code
            .clone()
            .or_else(|| Some("renewal_outage".to_owned())),
        _ => renewal.last_error_code.clone(),
    };
    let retry_after_at = renewal
        .retry_after_unix
        .or_else(|| {
            intent
                .pending_enable
                .as_ref()
                .and_then(|pending| pending.retry_after_unix)
        })
        .and_then(format_unix_rfc3339);

    let renewal_json = serde_json::json!({
        "status": renewal_status_str,
        "expires_at": expires_at,
        "last_error_code": last_error_code,
        "retry_after_at": retry_after_at,
    });

    PrivateLinkBody {
        success: true,
        service: "spl",
        state,
        posture: posture.as_str(),
        enrolled: token_present,
        relay_url: resolved_relay_url,
        actions: PrivateLinkActions {
            enable,
            disable,
            cancel: Some(cancel),
        },
        operation: operation.filter(|value| !value.is_null()),
        credential_mode: Some(credential_mode),
        reach_condition: Some(reach_condition),
        pending: Some(pending_json),
        renewal: Some(renewal_json),
    }
}

pub(crate) fn format_unix_rfc3339(seconds: i64) -> Option<String> {
    Timestamp::from_second(seconds)
        .ok()
        .map(|ts| utc_z(ts, Precision::Secs))
}

pub(crate) async fn local_endpoints(
    Extension(root): Extension<Arc<JournalRoot>>,
    Extension(basis): Extension<AccessBasis>,
    _headers: HeaderMap,
    snapshot: Option<Extension<PairingSnapshot>>,
) -> Response {
    if !require_access(&basis) {
        return StatusCode::NOT_FOUND.into_response();
    }
    let snapshot = snapshot
        .map(|Extension(snapshot)| Ok(snapshot))
        .unwrap_or_else(|| snapshot_from_sources(&SystemInterfaceSource, &SystemRouteIpv4Source));
    let Ok(snapshot) = snapshot else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let Ok(port) = read_direct_door_port(&root.0) else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };
    Json(build_local_endpoints_body(
        device_direct_endpoints(&root.0, &snapshot, port),
        port,
    ))
    .into_response()
}

/// The direct addresses a paired device may dial, as `/local-endpoints` and the
/// pairing reply both carry them: the configured home first, then every
/// classified IPv4 address the door listens on. A device replaces its saved
/// set with this list, so the home has to be in it. Empty while the door
/// listens on this computer only.
pub(crate) fn device_direct_endpoints(
    journal_root: &std::path::Path,
    snapshot: &PairingSnapshot,
    port: u16,
) -> Vec<(Ipv4Addr, &'static str)> {
    if !crate::local_network::resolve(journal_root).open {
        return Vec::new();
    }
    let mut endpoints = snapshot
        .endpoints
        .iter()
        .filter_map(|endpoint| match endpoint.ip {
            IpAddr::V4(ip) => Some((ip, endpoint_scope_name(endpoint.scope))),
            IpAddr::V6(_) => None,
        })
        .collect::<Vec<_>>();
    if let Some(home) = configured_home_address(read_config(journal_root).as_ref())
        .and_then(|address| check_home_address(&address, port).address)
    {
        let scope = endpoints
            .iter()
            .position(|(ip, _)| *ip == home)
            .map_or("lan", |index| endpoints.remove(index).1);
        endpoints.insert(0, (home, scope));
    }
    endpoints
}

fn derive_spl_service_state(posture: LinkPosture, token_present: bool) -> SplServiceState {
    match (posture, token_present) {
        (LinkPosture::Spl, true) => SplServiceState::Enabled,
        (LinkPosture::Spl, false) => SplServiceState::Inconsistent,
        (LinkPosture::Direct, _) => SplServiceState::NotEnabled,
    }
}

/// Why the relay reads `offline`, published only when it does.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum RelayOfflineReason {
    /// Link health exists but has gone stale, or carries no event time.
    LinkQuiet,
    /// The current tunnel error is one of `OFFLINE_TUNNEL_REASONS`.
    Tunnel(&'static str),
    /// Direct posture with a relay token: the relay is switched off here.
    RelayOff,
}

impl RelayOfflineReason {
    fn as_str(self) -> &'static str {
        match self {
            Self::LinkQuiet => "link_quiet",
            Self::Tunnel(reason) => reason,
            Self::RelayOff => "relay_off",
        }
    }
}

/// The relay state, and why it is `Offline` when it is. The reason is `Some`
/// exactly when the state is `Offline`; the first matching branch wins.
fn derive_relay_state(
    posture: LinkPosture,
    token_present: bool,
    health: Option<&LinkHealthProjection>,
    now_ms: i64,
) -> (RelayState, Option<RelayOfflineReason>) {
    if posture == LinkPosture::Direct {
        return if token_present {
            (RelayState::Offline, Some(RelayOfflineReason::RelayOff))
        } else {
            (RelayState::NotEnrolled, None)
        };
    }
    if !token_present {
        return (RelayState::NotEnrolled, None);
    }
    let Some(health) = health else {
        return (RelayState::Connecting, None);
    };
    if !link_health_is_fresh(health, now_ms) {
        return (RelayState::Offline, Some(RelayOfflineReason::LinkQuiet));
    }
    if let Some(reason) = current_tunnel_error(health).and_then(|error| {
        OFFLINE_TUNNEL_REASONS
            .iter()
            .copied()
            .find(|reason| *reason == error)
    }) {
        return (
            RelayState::Offline,
            Some(RelayOfflineReason::Tunnel(reason)),
        );
    }
    match health.state.as_deref() {
        Some("reconnecting") => (RelayState::Reconnecting, None),
        Some("connected") => (RelayState::Parked, None),
        _ => (RelayState::Connecting, None),
    }
}

fn derive_reachability(
    lan_accessible: bool,
    posture: LinkPosture,
    relay_state: RelayState,
) -> Reachability {
    match posture {
        LinkPosture::Direct => {
            if !lan_accessible {
                Reachability::LanUnreachable
            } else {
                Reachability::Online
            }
        }
        LinkPosture::Spl => match relay_state {
            RelayState::Connecting => Reachability::FinishingSetup,
            RelayState::Parked => Reachability::Online,
            RelayState::Reconnecting => Reachability::Reconnecting,
            RelayState::Offline => Reachability::Offline,
            RelayState::NotEnrolled => Reachability::NotEnrolled,
        },
    }
}

fn project_relay_health(cache: &RelayHealthCache) -> LinkHealthProjection {
    LinkHealthProjection {
        state: Some(cache.state.clone()),
        last_link_event_at: Some(cache.ts),
        relay_listen_generation: cache.listen_generation.and_then(to_i64),
        last_successful_relay_tunnel_at: cache.last_successful_relay_tunnel_at.and_then(to_i64),
        last_relay_tunnel_error: cache.last_relay_tunnel_error.clone(),
        last_relay_tunnel_error_at: cache.last_relay_tunnel_error_at.and_then(to_i64),
        last_relay_listener_ack_at: cache.last_relay_listener_ack_at.and_then(to_i64),
        last_relay_listener_ack_generation: cache
            .last_relay_listener_ack_generation
            .and_then(to_i64),
    }
}

fn to_i64(value: u64) -> Option<i64> {
    i64::try_from(value).ok()
}

fn current_tunnel_error(health: &LinkHealthProjection) -> Option<&str> {
    let error = health.last_relay_tunnel_error.as_deref()?;
    let error_at = health.last_relay_tunnel_error_at.unwrap_or(0);
    let success_at = health.last_successful_relay_tunnel_at.unwrap_or(0);
    (error_at >= success_at).then_some(error)
}

fn link_health_is_fresh(health: &LinkHealthProjection, now_ms: i64) -> bool {
    health
        .last_link_event_at
        .is_some_and(|timestamp| now_ms - timestamp <= LINK_HEALTH_FRESHNESS_MS)
}

#[derive(Debug)]
pub(crate) struct StatusError;

pub(crate) fn build_status_body(inputs: StatusInputs<'_>) -> Result<StatusBody, StatusError> {
    let StatusInputs {
        locale,
        link_state,
        token_present,
        posture,
        relay_url,
        ca_fingerprint,
        health,
        home_address,
        snapshot,
        now_ms,
        direct_port,
    } = inputs;
    let (instance_id, home_label) = match link_state {
        LinkStateRead::Present(state) => {
            let label = solstone_core_sol_link::mark::mark_words_from_jid(&state.instance_id)
                .map_err(|_| StatusError)?;
            (Some(state.instance_id.clone()), Some(label))
        }
        LinkStateRead::Missing | LinkStateRead::Unreadable | LinkStateRead::Malformed => {
            (None, None)
        }
    };
    let usable_home = home_address
        .as_deref()
        .and_then(|addr| check_home_address(addr, direct_port).address);
    let home_address_unusable = if home_address.is_some() && usable_home.is_none() {
        Some("REACH_HOME_ADDRESS_UNUSABLE")
    } else {
        None
    };
    // The classified endpoints a device learns from `/local-endpoints`. Devices
    // also learn the configured home, which this page shows as the home address.
    let device_addresses = snapshot
        .as_ref()
        .map(|snapshot| {
            snapshot
                .endpoints
                .iter()
                .filter(|endpoint| endpoint.ip.is_ipv4())
                .map(|endpoint| DeviceAddress {
                    address: std::net::SocketAddr::new(endpoint.ip, direct_port).to_string(),
                    scope: endpoint_scope_name(endpoint.scope),
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let (lan_accessible, home_candidates, home_candidates_state, home_candidates_error, vpn) =
        match snapshot {
            Ok(snapshot) => {
                let detected =
                    resolve_pair_link_candidates(&snapshot.endpoints, snapshot.route_ipv4)
                        .into_iter()
                        .map(|address| format!("{address}:{direct_port}"))
                        .collect::<Vec<_>>();
                let selected = if usable_home.is_some() {
                    home_address.as_deref()
                } else {
                    None
                }
                .or_else(|| detected.first().map(String::as_str));
                let mut entries = detected
                    .iter()
                    .map(|address| HomeCandidate {
                        address: address.clone(),
                        selected: Some(address.as_str()) == selected,
                        source: "detected",
                    })
                    .collect::<Vec<_>>();
                if let Some(address) = &home_address
                    && !detected.contains(address)
                {
                    entries.push(HomeCandidate {
                        address: address.clone(),
                        selected: usable_home.is_some(),
                        source: "override",
                    });
                }
                let candidates = snapshot
                    .endpoints
                    .iter()
                    .filter(|endpoint| endpoint.scope == EndpointScope::Vpn)
                    .map(|endpoint| VpnCandidate {
                        label: endpoint_scope_name(endpoint.scope),
                        address: format!("{}:{direct_port}", endpoint.ip),
                    })
                    .collect::<Vec<_>>();
                let vpn = VpnStatus {
                    active: candidates
                        .first()
                        .map(|candidate| Value::String(candidate.address.clone())),
                    candidates,
                };
                (
                    usable_home.is_some() || !detected.is_empty(),
                    entries,
                    "ready",
                    None,
                    vpn,
                )
            }
            Err(_) => match (&home_address, usable_home) {
                (Some(address), Some(_)) => (
                    true,
                    vec![HomeCandidate {
                        address: address.clone(),
                        selected: true,
                        source: "override",
                    }],
                    "ready",
                    None,
                    VpnStatus {
                        active: None,
                        candidates: Vec::new(),
                    },
                ),
                _ => (
                    false,
                    Vec::new(),
                    "unavailable",
                    Some(window_catalog::text(
                        locale,
                        "journal.window.network.home.candidates.error",
                    )),
                    VpnStatus {
                        active: None,
                        candidates: Vec::new(),
                    },
                ),
            },
        };
    let (relay_state, relay_offline_reason) =
        derive_relay_state(posture, token_present, health, now_ms);
    Ok(StatusBody {
        ca_fingerprint,
        device_addresses,
        enrolled: token_present,
        home_address,
        home_address_unusable,
        home_candidates,
        home_candidates_error,
        home_candidates_state,
        home_label,
        instance_id,
        lan_accessible,
        last_link_event_at: health.and_then(|value| value.last_link_event_at),
        last_relay_listener_ack_at: health.and_then(|value| value.last_relay_listener_ack_at),
        last_relay_listener_ack_generation: health
            .and_then(|value| value.last_relay_listener_ack_generation),
        last_relay_tunnel_error: health.and_then(|value| value.last_relay_tunnel_error.clone()),
        last_relay_tunnel_error_at: health.and_then(|value| value.last_relay_tunnel_error_at),
        last_successful_relay_tunnel_at: health
            .and_then(|value| value.last_successful_relay_tunnel_at),
        posture: posture.as_str(),
        reachability: derive_reachability(lan_accessible, posture, relay_state).as_str(),
        relay_listen_generation: health.and_then(|value| value.relay_listen_generation),
        relay_offline_reason: relay_offline_reason.map(RelayOfflineReason::as_str),
        relay_state: relay_state.as_str(),
        relay_url,
        vpn,
    })
}

fn build_identity_body(
    identity: Result<CommittedIdentity, CommittedIdentityError>,
) -> IdentityBody {
    let identity = match identity {
        Ok(identity) => identity,
        Err(error) => {
            let (availability, committed) = match error {
                CommittedIdentityError::CertificateRead { source, .. }
                    if source.kind() == std::io::ErrorKind::NotFound =>
                {
                    ("none", false)
                }
                _ => ("unavailable", true),
            };
            return IdentityBody {
                committed,
                instance_id: None,
                mark: None,
                availability,
            };
        }
    };
    let Ok(mark) = mark_from_jid(identity.instance_id()) else {
        return IdentityBody {
            committed: true,
            instance_id: Some(identity.instance_id().to_owned()),
            mark: None,
            availability: "unavailable",
        };
    };
    let Ok(mark) = serde_json::to_value(mark.to_render_spec()) else {
        return IdentityBody {
            committed: true,
            instance_id: Some(identity.instance_id().to_owned()),
            mark: None,
            availability: "unavailable",
        };
    };
    IdentityBody {
        committed: true,
        instance_id: Some(identity.instance_id().to_owned()),
        mark: Some(mark),
        availability: "ready",
    }
}

fn build_private_link_body(
    posture: LinkPosture,
    token_present: bool,
    relay_url: String,
    operation: Option<Value>,
) -> PrivateLinkBody {
    let state = derive_spl_service_state(posture, token_present);
    PrivateLinkBody {
        success: true,
        service: "spl",
        state: state.as_str(),
        posture: posture.as_str(),
        enrolled: token_present,
        relay_url,
        actions: PrivateLinkActions {
            enable: matches!(
                state,
                SplServiceState::NotEnabled | SplServiceState::Inconsistent
            ),
            disable: matches!(
                state,
                SplServiceState::Enabled | SplServiceState::Inconsistent
            ),
            cancel: None,
        },
        operation: operation.filter(|value| !value.is_null()),
        credential_mode: None,
        reach_condition: None,
        pending: None,
        renewal: None,
    }
}

fn build_local_endpoints_body(
    endpoints: Vec<(Ipv4Addr, &'static str)>,
    port: u16,
) -> LocalEndpointsBody {
    LocalEndpointsBody {
        // 2: the list carries the configured home and is empty while closed, so a
        // device may replace its saved set with it. A device leaves its set alone
        // on 1.
        v: 2,
        endpoints: endpoints
            .into_iter()
            .map(|(ip, scope)| LocalEndpointBody {
                ip: ip.to_string(),
                port,
                scope,
            })
            .collect(),
        ttl_s: 3600,
        generated_at: utc_z(Timestamp::now(), Precision::Secs),
    }
}

/// Deliberately diverges from the Python reference, which calls
/// `load_or_generate_ca` and can mint a CA keypair from a GET request. This is
/// a read-only route (CLAUDE.md L3/L4): an absent CA reads as `None` here
/// rather than being generated on read.
fn ca_fingerprint(identity: Option<&CommittedIdentity>) -> Option<String> {
    identity.map(|identity| format!("{:x}", Sha256::digest(identity.certificate_der())))
}

fn relay_url(environment: Option<&str>, config: Option<&Value>) -> String {
    environment
        .and_then(clean_relay_url)
        .or_else(|| {
            config
                .and_then(|value| value.get("link"))
                .and_then(|value| value.get("relay_url"))
                .and_then(Value::as_str)
                .and_then(clean_relay_url)
        })
        .unwrap_or(DEFAULT_RELAY_URL)
        .to_owned()
}

fn clean_relay_url(value: &str) -> Option<&str> {
    let cleaned = value.trim().trim_end_matches('/');
    (!cleaned.is_empty()).then_some(cleaned)
}

fn read_config(journal_root: &std::path::Path) -> Option<Value> {
    fs::read(journal_root.join("config/journal.json"))
        .ok()
        .and_then(|contents| serde_json::from_slice(&contents).ok())
}

fn configured_home_address(config: Option<&Value>) -> Option<String> {
    config
        .and_then(|value| value.get("pairing"))
        .and_then(Value::as_object)
        .and_then(|pairing| pairing.get("home_address"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|address| !address.is_empty())
        .map(str::to_owned)
}

fn endpoint_scope_name(scope: EndpointScope) -> &'static str {
    match scope {
        EndpointScope::Lan => "lan",
        EndpointScope::Ula => "ula",
        EndpointScope::Vpn => "vpn",
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::net::{IpAddr, Ipv4Addr};
    use std::path::Path;
    use std::sync::Arc;

    use axum::Router;
    use axum::body::{Body, to_bytes};
    use axum::http::Request;
    use axum::routing::get;
    use serde_json::json;
    #[cfg(all(test, feature = "full-tests"))]
    use solstone_core_sol_link::establish;
    use solstone_core_sol_link::pairing::addresses::LocalEndpoint;
    use solstone_core_spl::REASON_SERVICE_TOKEN_REJECTED;
    use tower::ServiceExt;

    use super::*;

    struct TempDir(tempfile::TempDir);

    impl TempDir {
        fn new() -> Self {
            #[cfg(unix)]
            let root = tempfile::TempDir::new_in("/var/tmp");
            #[cfg(not(unix))]
            let root = tempfile::TempDir::new();
            Self(root.expect("temporary root"))
        }

        fn path(&self) -> &Path {
            self.0.path()
        }
    }

    fn health(timestamp: Option<i64>) -> LinkHealthProjection {
        LinkHealthProjection {
            last_link_event_at: timestamp,
            ..Default::default()
        }
    }

    fn snapshot(endpoints: Vec<(Ipv4Addr, EndpointScope)>) -> PairingSnapshot {
        PairingSnapshot {
            endpoints: endpoints
                .into_iter()
                .map(|(ip, scope)| LocalEndpoint {
                    ip: IpAddr::V4(ip),
                    scope,
                })
                .collect(),
            route_ipv4: None,
        }
    }

    fn status_json(
        home_address: Option<&str>,
        snapshot: Result<PairingSnapshot, AddressError>,
        health: Option<&LinkHealthProjection>,
    ) -> Value {
        serde_json::to_value(
            build_status_body(StatusInputs {
                locale: window_catalog::ENGLISH,
                link_state: LinkStateRead::Missing,
                token_present: false,
                posture: LinkPosture::Direct,
                relay_url: DEFAULT_RELAY_URL.to_owned(),
                ca_fingerprint: None,
                health,
                home_address: home_address.map(str::to_owned),
                snapshot,
                now_ms: 1_000_000,
                direct_port: 7657,
            })
            .expect("status succeeds"),
        )
        .expect("status serializes")
    }

    #[test]
    fn direct_relay_state_covers_enrollment_pair() {
        assert_eq!(
            derive_relay_state(LinkPosture::Direct, false, None, 0).0,
            RelayState::NotEnrolled
        );
        assert_eq!(
            derive_relay_state(LinkPosture::Direct, true, None, 0).0,
            RelayState::Offline
        );
    }

    #[test]
    fn health_freshness_preserves_boundary_and_signed_comparison() {
        assert!(link_health_is_fresh(&health(Some(910_000)), 1_000_000));
        assert!(!link_health_is_fresh(&health(Some(909_999)), 1_000_000));
        assert!(link_health_is_fresh(&health(Some(1_000_001)), 1_000_000));
        assert_eq!(
            derive_relay_state(LinkPosture::Spl, true, Some(&health(None)), 1_000_000).0,
            RelayState::Offline
        );
    }

    #[test]
    fn spl_relay_state_covers_every_ordered_branch() {
        let fresh = 1_000_000;
        let cases = [
            (false, None, RelayState::NotEnrolled),
            (true, None, RelayState::Connecting),
            (
                true,
                Some(LinkHealthProjection {
                    state: Some("connected".into()),
                    last_link_event_at: Some(fresh - LINK_HEALTH_FRESHNESS_MS - 1),
                    ..Default::default()
                }),
                RelayState::Offline,
            ),
            (
                true,
                Some(LinkHealthProjection {
                    last_link_event_at: Some(fresh),
                    last_relay_tunnel_error: Some(OFFLINE_TUNNEL_REASONS[0].to_owned()),
                    ..Default::default()
                }),
                RelayState::Offline,
            ),
            (
                true,
                Some(LinkHealthProjection {
                    state: Some("reconnecting".into()),
                    last_link_event_at: Some(fresh),
                    ..Default::default()
                }),
                RelayState::Reconnecting,
            ),
            (
                true,
                Some(LinkHealthProjection {
                    state: Some("connected".into()),
                    last_link_event_at: Some(fresh),
                    ..Default::default()
                }),
                RelayState::Parked,
            ),
            (
                true,
                Some(LinkHealthProjection {
                    state: Some("idle".into()),
                    last_link_event_at: Some(fresh),
                    ..Default::default()
                }),
                RelayState::Connecting,
            ),
        ];
        for (token_present, health, expected) in cases {
            assert_eq!(
                derive_relay_state(LinkPosture::Spl, token_present, health.as_ref(), fresh).0,
                expected
            );
        }
        assert!(OFFLINE_TUNNEL_REASONS.contains(&REASON_SERVICE_TOKEN_REJECTED));
    }

    #[test]
    fn reachability_derivation_covers_posture_and_lan_matrix() {
        let cases = [
            (
                false,
                LinkPosture::Direct,
                RelayState::NotEnrolled,
                Reachability::LanUnreachable,
            ),
            (
                false,
                LinkPosture::Direct,
                RelayState::Offline,
                Reachability::LanUnreachable,
            ),
            (
                false,
                LinkPosture::Spl,
                RelayState::Connecting,
                Reachability::FinishingSetup,
            ),
            (
                false,
                LinkPosture::Spl,
                RelayState::Parked,
                Reachability::Online,
            ),
            (
                false,
                LinkPosture::Spl,
                RelayState::Reconnecting,
                Reachability::Reconnecting,
            ),
            (
                false,
                LinkPosture::Spl,
                RelayState::Offline,
                Reachability::Offline,
            ),
            (
                false,
                LinkPosture::Spl,
                RelayState::NotEnrolled,
                Reachability::NotEnrolled,
            ),
            (
                true,
                LinkPosture::Direct,
                RelayState::Offline,
                Reachability::Online,
            ),
            (
                true,
                LinkPosture::Spl,
                RelayState::Connecting,
                Reachability::FinishingSetup,
            ),
            (
                true,
                LinkPosture::Spl,
                RelayState::Parked,
                Reachability::Online,
            ),
            (
                true,
                LinkPosture::Spl,
                RelayState::Reconnecting,
                Reachability::Reconnecting,
            ),
            (
                true,
                LinkPosture::Spl,
                RelayState::Offline,
                Reachability::Offline,
            ),
            (
                true,
                LinkPosture::Spl,
                RelayState::NotEnrolled,
                Reachability::NotEnrolled,
            ),
        ];
        for (lan, posture, relay, expected) in cases {
            assert_eq!(derive_reachability(lan, posture, relay), expected);
        }
    }

    #[test]
    fn coupling_public_route_fallback_is_accessible_while_spl_parked_is_online() {
        // A public route is a valid direct-pairing candidate (no LAN-only
        // restriction — see the `is_allowed_direct_ipv4` removal note), so
        // it now counts toward `lan_accessible` like any other detected
        // candidate. Reachability itself is driven by the SPL relay state
        // in this posture regardless.
        let snapshot = PairingSnapshot {
            endpoints: vec![],
            route_ipv4: Some(Ipv4Addr::new(203, 0, 113, 1)),
        };
        let health = LinkHealthProjection {
            state: Some("connected".to_owned()),
            last_link_event_at: Some(1_000_000),
            ..Default::default()
        };
        let status = build_status_body(StatusInputs {
            locale: window_catalog::ENGLISH,
            link_state: LinkStateRead::Missing,
            token_present: true,
            posture: LinkPosture::Spl,
            relay_url: DEFAULT_RELAY_URL.to_owned(),
            ca_fingerprint: None,
            health: Some(&health),
            home_address: None,
            snapshot: Ok(snapshot),
            now_ms: 1_000_000,
            direct_port: 7657,
        })
        .expect("status succeeds");

        assert!(status.lan_accessible);
        assert_ne!(status.reachability, Reachability::LanUnreachable.as_str());
        assert_eq!(status.reachability, Reachability::Online.as_str());
    }

    #[test]
    fn current_tunnel_error_obeys_timestamp_order_and_ties() {
        let cases = [
            (Some(2), Some(1), true),
            (Some(1), Some(2), false),
            (Some(2), Some(2), true),
            (None, None, true),
        ];
        for (error_at, success_at, expected) in cases {
            let health = LinkHealthProjection {
                last_relay_tunnel_error: Some("error".into()),
                last_relay_tunnel_error_at: error_at,
                last_successful_relay_tunnel_at: success_at,
                ..Default::default()
            };
            assert_eq!(current_tunnel_error(&health).is_some(), expected);
        }
    }

    #[test]
    fn spl_health_state_uses_freshness_error_order_and_reconnect_state() {
        let fresh = 1_000_000;
        let base = LinkHealthProjection {
            state: Some("connected".to_owned()),
            last_link_event_at: Some(fresh),
            last_successful_relay_tunnel_at: Some(700),
            ..Default::default()
        };
        let mut equal_error = base.clone();
        equal_error.last_relay_tunnel_error = Some(REASON_SERVICE_TOKEN_REJECTED.to_owned());
        equal_error.last_relay_tunnel_error_at = Some(700);
        assert_eq!(
            derive_relay_state(LinkPosture::Spl, true, Some(&equal_error), fresh).0,
            RelayState::Offline
        );

        let mut earlier_error = equal_error.clone();
        earlier_error.last_relay_tunnel_error_at = Some(699);
        assert_eq!(
            derive_relay_state(LinkPosture::Spl, true, Some(&earlier_error), fresh).0,
            RelayState::Parked
        );

        let mut missing_error_time = base.clone();
        missing_error_time.last_successful_relay_tunnel_at = None;
        missing_error_time.last_relay_tunnel_error = Some(REASON_SERVICE_TOKEN_REJECTED.to_owned());
        assert_eq!(
            derive_relay_state(LinkPosture::Spl, true, Some(&missing_error_time), fresh).0,
            RelayState::Offline
        );

        let mut unrelated_error = equal_error;
        unrelated_error.last_relay_tunnel_error = Some("unrelated".to_owned());
        assert_eq!(
            derive_relay_state(LinkPosture::Spl, true, Some(&unrelated_error), fresh).0,
            RelayState::Parked
        );

        let reconnecting = LinkHealthProjection {
            state: Some("reconnecting".to_owned()),
            last_link_event_at: Some(fresh),
            ..Default::default()
        };
        assert_eq!(
            derive_relay_state(LinkPosture::Spl, true, Some(&reconnecting), fresh).0,
            RelayState::Reconnecting
        );
    }

    #[test]
    fn relay_offline_reason_names_the_branch_that_made_the_relay_offline() {
        let now = 1_000_000;
        let stale_at = Some(now - LINK_HEALTH_FRESHNESS_MS - 1);
        let projection = |state: &str, event_at, error: Option<&str>, error_at, success_at| {
            Some(LinkHealthProjection {
                state: Some(state.to_owned()),
                last_link_event_at: event_at,
                last_relay_tunnel_error: error.map(str::to_owned),
                last_relay_tunnel_error_at: error_at,
                last_successful_relay_tunnel_at: success_at,
                ..Default::default()
            })
        };
        let rejected = Some(REASON_SERVICE_TOKEN_REJECTED);
        let steady = |event_at| projection("connected", event_at, None, None, None);
        let quiet = (RelayState::Offline, Some("link_quiet"));
        let cases = [
            (
                "direct posture with a token",
                (LinkPosture::Direct, true, None),
                (RelayState::Offline, Some("relay_off")),
            ),
            (
                "direct posture with no token",
                (LinkPosture::Direct, false, None),
                (RelayState::NotEnrolled, None),
            ),
            (
                "not enrolled with stale health",
                (LinkPosture::Spl, false, steady(stale_at)),
                (RelayState::NotEnrolled, None),
            ),
            (
                "no health yet",
                (LinkPosture::Spl, true, None),
                (RelayState::Connecting, None),
            ),
            (
                "stale health with an error that does not itself mean offline",
                (
                    LinkPosture::Spl,
                    true,
                    projection(
                        "connected",
                        stale_at,
                        Some("relay_tunnel_unreachable"),
                        Some(2),
                        Some(1),
                    ),
                ),
                quiet,
            ),
            (
                "health with no event time",
                (LinkPosture::Spl, true, steady(None)),
                quiet,
            ),
            (
                "stale health wins over a current rejection",
                (
                    LinkPosture::Spl,
                    true,
                    projection("connected", stale_at, rejected, Some(2), Some(1)),
                ),
                quiet,
            ),
            (
                "current rejection",
                (
                    LinkPosture::Spl,
                    true,
                    projection("connected", Some(now), rejected, Some(2), Some(1)),
                ),
                (RelayState::Offline, rejected),
            ),
            (
                "rejection superseded by a later success",
                (
                    LinkPosture::Spl,
                    true,
                    projection("connected", Some(now), rejected, Some(1), Some(2)),
                ),
                (RelayState::Parked, None),
            ),
            (
                "reconnecting",
                (
                    LinkPosture::Spl,
                    true,
                    projection("reconnecting", Some(now), None, None, None),
                ),
                (RelayState::Reconnecting, None),
            ),
            (
                "fresh health in any other state",
                (
                    LinkPosture::Spl,
                    true,
                    projection("idle", Some(now), None, None, None),
                ),
                (RelayState::Connecting, None),
            ),
        ];
        for (name, (posture, token_present, health), expected) in cases {
            let (state, reason) = derive_relay_state(posture, token_present, health.as_ref(), now);
            let reason = reason.map(RelayOfflineReason::as_str);
            assert_eq!((state, reason), expected, "{name}");
            assert_eq!(reason.is_some(), state == RelayState::Offline, "{name}");
        }
        for tunnel_reason in OFFLINE_TUNNEL_REASONS {
            let health = projection(
                "connected",
                Some(now),
                Some(tunnel_reason),
                Some(2),
                Some(1),
            );
            let (state, reason) = derive_relay_state(LinkPosture::Spl, true, health.as_ref(), now);
            assert_eq!(state, RelayState::Offline);
            assert_eq!(reason.map(RelayOfflineReason::as_str), Some(tunnel_reason));
        }
    }

    #[test]
    fn direct_not_enrolled_remains_online_when_lan_is_reachable() {
        assert_eq!(
            derive_reachability(true, LinkPosture::Direct, RelayState::NotEnrolled),
            Reachability::Online
        );
    }

    #[test]
    fn health_fields_pass_through_to_status_body() {
        let health = LinkHealthProjection {
            state: Some("connected".into()),
            last_link_event_at: Some(11),
            relay_listen_generation: Some(12),
            last_successful_relay_tunnel_at: Some(13),
            last_relay_tunnel_error: Some("error-14".into()),
            last_relay_tunnel_error_at: Some(15),
            last_relay_listener_ack_at: Some(16),
            last_relay_listener_ack_generation: Some(17),
        };
        let body = status_json(None, Ok(snapshot(Vec::new())), Some(&health));
        assert_eq!(body["last_link_event_at"], 11);
        assert_eq!(body["relay_listen_generation"], 12);
        assert_eq!(body["last_successful_relay_tunnel_at"], 13);
        assert_eq!(body["last_relay_tunnel_error"], "error-14");
        assert_eq!(body["last_relay_tunnel_error_at"], 15);
        assert_eq!(body["last_relay_listener_ack_at"], 16);
        assert_eq!(body["last_relay_listener_ack_generation"], 17);
    }

    #[test]
    fn relay_health_projection_renames_generation_and_drops_raw_only_fields() {
        let cache = RelayHealthCache {
            state: "connected".to_owned(),
            listen_generation: Some(41),
            last_successful_relay_tunnel_at: Some(42),
            last_relay_tunnel_error: Some("error-43".to_owned()),
            last_relay_tunnel_error_at: Some(44),
            relay_tunnel_error_status: Some(503),
            relay_admission_saturated_count: 45,
            last_relay_listener_ack_at: Some(46),
            last_relay_listener_ack_generation: Some(47),
            ts: 48,
        };
        let health = project_relay_health(&cache);
        let body = status_json(None, Ok(snapshot(Vec::new())), Some(&health));
        assert_eq!(body["last_link_event_at"], 48);
        assert_eq!(body["relay_listen_generation"], 41);
        assert_eq!(body["last_successful_relay_tunnel_at"], 42);
        assert_eq!(body["last_relay_tunnel_error"], "error-43");
        assert_eq!(body["last_relay_tunnel_error_at"], 44);
        assert_eq!(body["last_relay_listener_ack_at"], 46);
        assert_eq!(body["last_relay_listener_ack_generation"], 47);
        assert!(body.get("relay_tunnel_error_status").is_none());
        assert!(body.get("relay_admission_saturated_count").is_none());
    }

    #[test]
    fn status_vpn_candidates_are_direct_scope_projections() {
        let positive = status_json(
            None,
            Ok(snapshot(vec![(
                Ipv4Addr::new(203, 0, 113, 9),
                EndpointScope::Vpn,
            )])),
            None,
        );
        assert_eq!(
            positive["vpn"]["candidates"],
            json!([{"label":"vpn","address":"203.0.113.9:7657"}])
        );
        assert_eq!(positive["vpn"]["active"], "203.0.113.9:7657");
        let negative = status_json(
            None,
            Ok(snapshot(vec![(
                Ipv4Addr::new(10, 0, 0, 2),
                EndpointScope::Lan,
            )])),
            None,
        );
        assert_eq!(negative["vpn"]["candidates"], json!([]));
        assert_eq!(negative["vpn"]["active"], Value::Null);
    }

    #[test]
    fn home_candidates_cover_override_and_detected_selection() {
        let override_body = status_json(
            Some("10.0.0.9:7657"),
            Ok(snapshot(vec![(
                Ipv4Addr::new(192, 168, 1, 2),
                EndpointScope::Lan,
            )])),
            None,
        );
        assert_eq!(
            override_body["home_candidates"],
            json!([
                {"address":"192.168.1.2:7657","selected":false,"source":"detected"},
                {"address":"10.0.0.9:7657","selected":true,"source":"override"}
            ])
        );
        let matching_body = status_json(
            Some("192.168.1.2:7657"),
            Ok(snapshot(vec![(
                Ipv4Addr::new(192, 168, 1, 2),
                EndpointScope::Lan,
            )])),
            None,
        );
        assert_eq!(
            matching_body["home_candidates"],
            json!([
                {"address":"192.168.1.2:7657","selected":true,"source":"detected"}
            ])
        );
        let configured_only = status_json(Some("10.0.0.9:7657"), Ok(snapshot(Vec::new())), None);
        assert_eq!(configured_only["lan_accessible"], true);
        let custom = serde_json::to_value(
            build_status_body(StatusInputs {
                locale: window_catalog::ENGLISH,
                link_state: LinkStateRead::Missing,
                token_present: false,
                posture: LinkPosture::Direct,
                relay_url: DEFAULT_RELAY_URL.to_owned(),
                ca_fingerprint: None,
                health: None,
                home_address: None,
                snapshot: Ok(snapshot(vec![(
                    Ipv4Addr::new(192, 168, 1, 2),
                    EndpointScope::Lan,
                )])),
                now_ms: 1_000_000,
                direct_port: 9000,
            })
            .expect("status succeeds"),
        )
        .expect("status serializes");
        assert_eq!(
            custom["home_candidates"],
            json!([
                {"address":"192.168.1.2:9000","selected":true,"source":"detected"}
            ])
        );
    }

    #[test]
    fn absent_health_keeps_configured_override_and_null_event_timestamp() {
        let body = status_json(
            Some("169.254.1.1:7657"),
            Ok(snapshot(vec![(
                Ipv4Addr::new(192, 168, 1, 2),
                EndpointScope::Lan,
            )])),
            None,
        );
        assert_eq!(body["last_link_event_at"], Value::Null);
        assert_eq!(body["home_address_unusable"], "REACH_HOME_ADDRESS_UNUSABLE");
        assert_eq!(
            body["home_candidates"],
            json!([
                {"address":"192.168.1.2:7657","selected":true,"source":"detected"},
                {"address":"169.254.1.1:7657","selected":false,"source":"override"}
            ])
        );
    }

    #[test]
    fn home_candidate_enumeration_failures_keep_override_or_report_copy() {
        let error = || AddressError::Enumeration(std::io::Error::other("test enumeration failure"));
        let override_body = status_json(Some("10.0.0.9:7657"), Err(error()), None);
        assert_eq!(override_body["lan_accessible"], true);
        assert_eq!(
            override_body["home_candidates"],
            json!([
                {"address":"10.0.0.9:7657","selected":true,"source":"override"}
            ])
        );
        assert_eq!(override_body["home_candidates_state"], "ready");
        assert_eq!(override_body["home_candidates_error"], Value::Null);
        assert_eq!(override_body["home_address_unusable"], Value::Null);

        let unusable_override_body = status_json(Some("169.254.1.1:7657"), Err(error()), None);
        assert_eq!(unusable_override_body["lan_accessible"], false);
        assert_eq!(unusable_override_body["home_address"], "169.254.1.1:7657");
        assert_eq!(
            unusable_override_body["home_address_unusable"],
            "REACH_HOME_ADDRESS_UNUSABLE"
        );
        assert_eq!(unusable_override_body["home_candidates"], json!([]));
        assert_eq!(
            unusable_override_body["home_candidates_state"],
            "unavailable"
        );
        assert_eq!(
            unusable_override_body["home_candidates_error"],
            "couldn't check your journal's addresses"
        );

        let unavailable_body = status_json(None, Err(error()), None);
        assert_eq!(unavailable_body["lan_accessible"], false);
        assert_eq!(unavailable_body["home_candidates"], json!([]));
        assert_eq!(unavailable_body["home_candidates_state"], "unavailable");
        assert_eq!(
            unavailable_body["home_candidates_error"],
            "couldn't check your journal's addresses"
        );
        assert_eq!(unavailable_body["home_address_unusable"], Value::Null);
    }

    #[test]
    fn wrong_port_saved_address_is_unusable_in_status_body() {
        let body = status_json(Some("10.0.0.2:9000"), Ok(snapshot(vec![])), None);
        assert_eq!(body["lan_accessible"], false);
        assert_eq!(body["home_address"], "10.0.0.2:9000");
        assert_eq!(body["home_address_unusable"], "REACH_HOME_ADDRESS_UNUSABLE");
        assert_eq!(
            body["home_candidates"],
            json!([
                {"address":"10.0.0.2:9000","selected":false,"source":"override"}
            ])
        );
    }

    #[tokio::test]
    async fn save_status_and_mint_judge_a_saved_home_address_by_one_rule() {
        use solstone_core_sol_link::pairing::{
            ConfiguredHomeState, MintRequest, mint_pairing_from_snapshot, read_configured_home,
        };

        async fn call(app: Router, request: Request<Body>) -> (StatusCode, Value) {
            let response = app.oneshot(request).await.expect("response");
            let status = response.status();
            let bytes = to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("body");
            (status, serde_json::from_slice(&bytes).expect("JSON"))
        }

        let temporary = TempDir::new();
        solstone_core_sol_link::establish::current_candidate(temporary.path()).expect("candidate");
        solstone_core_sol_link::establish::lock_in(temporary.path()).expect("lock in");
        let home = Ipv4Addr::new(10, 0, 0, 2);
        let found = Ipv4Addr::new(192, 168, 1, 20);
        // What the config holds, whether save and status take it, and how mint
        // reads it. Mint alone reads the text as it stands, so padding is a
        // malformed address there. A value that fails twice keeps the first
        // reason: syntax, then port, then address.
        let malformed = ConfiguredHomeState::NotIpv4HostPort;
        let cases = [
            (json!("10.0.0.2:7657"), true, ConfiguredHomeState::None),
            (json!(" 10.0.0.2:7657 "), true, malformed),
            (json!("home.example:7657"), false, malformed),
            (json!("home.example:9000"), false, malformed),
            (json!("10.0.0.2"), false, malformed),
            (
                json!("10.0.0.2:9000"),
                false,
                ConfiguredHomeState::WrongPort,
            ),
            (
                json!("169.254.1.1:9000"),
                false,
                ConfiguredHomeState::WrongPort,
            ),
            (
                json!("169.254.1.1:7657"),
                false,
                ConfiguredHomeState::NotAllowedDirect,
            ),
            // Nothing saved: a new journal's config holds null.
            (Value::Null, false, malformed),
            (json!("  "), false, malformed),
        ];
        for (saved, usable, state) in cases {
            let shown = saved
                .as_str()
                .map(str::trim)
                .filter(|text| !text.is_empty());
            for discovered in [true, false] {
                let label = format!("{saved}, discovered={discovered}");
                write_pairing_config(
                    temporary.path(),
                    json!({"local_network": true, "home_address": saved}),
                );
                let snapshot = snapshot(if discovered {
                    vec![(found, EndpointScope::Lan)]
                } else {
                    Vec::new()
                });
                let app =
                    crate::router(temporary.path().to_owned()).layer(Extension(snapshot.clone()));

                let (code, body) = call(
                    app.clone(),
                    Request::get("/app/network/api/status")
                        .body(Body::empty())
                        .expect("request"),
                )
                .await;
                assert_eq!(code, StatusCode::OK, "{label}");
                assert_eq!(body["home_address"], json!(shown), "{label}");
                assert_eq!(
                    body["home_address_unusable"],
                    if usable || shown.is_none() {
                        Value::Null
                    } else {
                        json!("REACH_HOME_ADDRESS_UNUSABLE")
                    },
                    "{label}"
                );
                assert_eq!(body["lan_accessible"], usable || discovered, "{label}");
                assert_eq!(
                    body["reachability"],
                    if usable || discovered {
                        "online"
                    } else {
                        "lan-unreachable"
                    },
                    "{label}"
                );
                let mut candidates = Vec::new();
                if discovered {
                    candidates.push(json!({
                        "address": "192.168.1.20:7657", "selected": !usable, "source": "detected"
                    }));
                }
                if let Some(shown) = shown {
                    candidates.push(json!({
                        "address": shown, "selected": usable, "source": "override"
                    }));
                }
                assert_eq!(body["home_candidates"], json!(candidates), "{label}");

                let learned = device_direct_endpoints(temporary.path(), &snapshot, 7657)
                    .into_iter()
                    .map(|(ip, _)| ip)
                    .collect::<Vec<_>>();
                let expected = usable
                    .then_some(home)
                    .into_iter()
                    .chain(discovered.then_some(found))
                    .collect::<Vec<_>>();
                assert_eq!(learned, expected, "{label}");

                let configured_home = read_configured_home(temporary.path());
                let read = (state == ConfiguredHomeState::None).then_some(home);
                assert_eq!(configured_home.state, state, "{label}");
                assert_eq!(configured_home.address, read, "{label}");
                let minted = mint_pairing_from_snapshot(
                    temporary.path(),
                    &MintRequest {
                        device_label: "phone".to_string(),
                        configured_home,
                        same_machine: Some(false),
                        role: "phone".to_string(),
                        hardened_loopback: false,
                    },
                    1,
                    &snapshot,
                );
                match read.or(discovered.then_some(found)) {
                    Some(address) => {
                        let link = minted.expect(&label).pair_link;
                        let spl_core::pairlink::ParsedPairLink::Direct(link) =
                            spl_core::pairlink::parse(&link).expect("pair link parses")
                        else {
                            panic!("{label}: direct link");
                        };
                        let encoded = link
                            .candidates
                            .iter()
                            .map(|candidate| format!("{}:{}", candidate.host, candidate.port))
                            .collect::<Vec<_>>();
                        assert_eq!(encoded, [format!("{address}:7657")], "{label}");
                    }
                    None => assert_eq!(
                        minted.expect_err(&label).reason(),
                        "pairing_request_invalid",
                        "{label}"
                    ),
                }

                let (code, body) = call(
                    app,
                    Request::post("/app/network/host-address")
                        .header(header::CONTENT_TYPE, "application/json")
                        .body(Body::from(json!({"home_address": saved}).to_string()))
                        .expect("request"),
                )
                .await;
                if usable || shown.is_none() {
                    assert_eq!(code, StatusCode::OK, "{label}");
                    let kept = usable.then_some("10.0.0.2:7657");
                    assert_eq!(body["home_address"], json!(kept), "{label}");
                } else {
                    assert_eq!(code, StatusCode::BAD_REQUEST, "{label}");
                    assert_eq!(body["reason_code"], "invalid_config_value", "{label}");
                }
            }
        }
    }

    #[test]
    fn device_addresses_match_the_ipv4_listener() {
        let body = status_json(
            None,
            Ok(PairingSnapshot {
                endpoints: vec![
                    LocalEndpoint {
                        ip: IpAddr::V4(Ipv4Addr::new(192, 168, 1, 20)),
                        scope: EndpointScope::Lan,
                    },
                    LocalEndpoint {
                        ip: "fd00::1".parse().expect("ULA"),
                        scope: EndpointScope::Ula,
                    },
                    LocalEndpoint {
                        ip: IpAddr::V4(Ipv4Addr::new(10, 8, 0, 2)),
                        scope: EndpointScope::Vpn,
                    },
                ],
                route_ipv4: None,
            }),
            None,
        );
        assert_eq!(
            body["device_addresses"],
            json!([
                {"address":"192.168.1.20:7657","scope":"lan"},
                {"address":"10.8.0.2:7657","scope":"vpn"}
            ])
        );
        let failed = status_json(
            Some("192.168.1.7:7657"),
            Err(AddressError::Enumeration(std::io::Error::other("denied"))),
            None,
        );
        assert_eq!(failed["device_addresses"], json!([]));
    }

    #[test]
    fn local_endpoint_announcements_match_the_ipv4_door() {
        let temporary = TempDir::new();
        write_pairing_config(temporary.path(), json!({"local_network": true}));
        let mut snapshot = PairingSnapshot {
            endpoints: vec![LocalEndpoint {
                ip: "fd00::1".parse().expect("ULA"),
                scope: EndpointScope::Ula,
            }],
            route_ipv4: None,
        };
        assert!(device_direct_endpoints(temporary.path(), &snapshot, 7657).is_empty());
        snapshot.endpoints.push(LocalEndpoint {
            ip: "192.168.1.20".parse().expect("IPv4"),
            scope: EndpointScope::Lan,
        });
        let body = build_local_endpoints_body(
            device_direct_endpoints(temporary.path(), &snapshot, 7657),
            7657,
        );
        assert_eq!(body.endpoints.len(), 1);
        assert_eq!(body.endpoints[0].ip, "192.168.1.20");
    }

    #[test]
    fn devices_learn_the_configured_home_first_and_nothing_while_the_door_is_closed() {
        let temporary = TempDir::new();
        let snapshot = snapshot(vec![
            (Ipv4Addr::new(192, 168, 1, 20), EndpointScope::Lan),
            (Ipv4Addr::new(10, 8, 0, 2), EndpointScope::Vpn),
        ]);
        let lan = (Ipv4Addr::new(192, 168, 1, 20), "lan");
        let vpn = (Ipv4Addr::new(10, 8, 0, 2), "vpn");

        write_pairing_config(
            temporary.path(),
            json!({"local_network": true, "home_address": "203.0.113.7:7657"}),
        );
        assert_eq!(
            device_direct_endpoints(temporary.path(), &snapshot, 7657),
            vec![(Ipv4Addr::new(203, 0, 113, 7), "lan"), lan, vpn]
        );

        write_pairing_config(
            temporary.path(),
            json!({"local_network": true, "home_address": "10.8.0.2:7657"}),
        );
        assert_eq!(
            device_direct_endpoints(temporary.path(), &snapshot, 7657),
            vec![vpn, lan],
            "a home the journal already lists moves first and keeps its scope"
        );

        write_pairing_config(
            temporary.path(),
            json!({"local_network": true, "home_address": "203.0.113.7:9000"}),
        );
        assert_eq!(
            device_direct_endpoints(temporary.path(), &snapshot, 7657),
            vec![lan, vpn],
            "a home on another port is not the door"
        );

        write_pairing_config(
            temporary.path(),
            json!({"local_network": false, "home_address": "203.0.113.7:7657"}),
        );
        assert!(device_direct_endpoints(temporary.path(), &snapshot, 7657).is_empty());
    }

    fn write_pairing_config(root: &std::path::Path, pairing: Value) {
        std::fs::create_dir_all(root.join("config")).expect("config directory");
        std::fs::write(
            root.join("config/journal.json"),
            serde_json::to_vec(&json!({"setup": {"completed_at": 1}, "pairing": pairing}))
                .expect("config JSON"),
        )
        .expect("config");
    }

    #[test]
    fn device_addresses_and_the_minted_link_agree() {
        let temporary = TempDir::new();
        solstone_core_sol_link::establish::current_candidate(temporary.path()).expect("candidate");
        solstone_core_sol_link::establish::lock_in(temporary.path()).expect("lock in");
        let lan = |last| (Ipv4Addr::new(192, 168, 1, last), EndpointScope::Lan);
        let vpn = (Ipv4Addr::new(10, 8, 0, 2), EndpointScope::Vpn);
        let cases = [
            ("no home", None, snapshot(vec![lan(20), vpn])),
            (
                "home plus VPN",
                Some(Ipv4Addr::new(192, 168, 1, 7)),
                snapshot(vec![lan(20), vpn]),
            ),
            (
                "four LAN plus VPN",
                None,
                snapshot(vec![lan(20), lan(21), lan(22), lan(23), vpn]),
            ),
        ];
        for (label, home, snapshot) in cases {
            let request = solstone_core_sol_link::pairing::MintRequest {
                device_label: "phone".to_string(),
                configured_home: solstone_core_sol_link::pairing::ConfiguredHomeDecision {
                    address: home,
                    state: solstone_core_sol_link::pairing::ConfiguredHomeState::None,
                },
                same_machine: Some(false),
                role: "phone".to_string(),
                hardened_loopback: false,
            };
            let minted = solstone_core_sol_link::pairing::mint_pairing_from_snapshot(
                temporary.path(),
                &request,
                1,
                &snapshot,
            )
            .expect(label);
            let spl_core::pairlink::ParsedPairLink::Direct(link) =
                spl_core::pairlink::parse(&minted.pair_link).expect("pair link parses")
            else {
                panic!("{label}: direct link");
            };
            let encoded = link
                .candidates
                .iter()
                .map(|candidate| format!("{}:{}", candidate.host, candidate.port))
                .collect::<Vec<_>>();
            let home_address = home.map(|home| format!("{home}:7657"));
            let body = status_json(home_address.as_deref(), Ok(snapshot), None);
            let listed = body["device_addresses"]
                .as_array()
                .expect("device addresses")
                .iter()
                .map(|entry| entry["address"].as_str().expect("address").to_owned())
                .collect::<Vec<_>>();
            for address in &encoded {
                assert!(
                    listed.contains(address) || home_address.as_ref() == Some(address),
                    "{label}: {address} is encoded but not shown: {listed:?}"
                );
            }
            assert!(
                encoded.contains(&"10.8.0.2:7657".to_owned()),
                "{label}: the VPN address the page lists is in the link: {encoded:?}"
            );
        }
    }

    #[test]
    fn private_link_state_machine_offers_repair_actions() {
        let enabled =
            build_private_link_body(LinkPosture::Spl, true, DEFAULT_RELAY_URL.to_owned(), None);
        let inconsistent =
            build_private_link_body(LinkPosture::Spl, false, DEFAULT_RELAY_URL.to_owned(), None);
        let not_enabled = build_private_link_body(
            LinkPosture::Direct,
            true,
            DEFAULT_RELAY_URL.to_owned(),
            None,
        );
        assert_eq!(enabled.state, "enabled");
        assert!(!enabled.actions.enable && enabled.actions.disable);
        assert_eq!(inconsistent.state, "inconsistent");
        assert!(inconsistent.actions.enable && inconsistent.actions.disable);
        assert_eq!(not_enabled.state, "not_enabled");
        assert!(not_enabled.actions.enable && !not_enabled.actions.disable);
    }

    #[tokio::test]
    async fn private_link_loads_legacy_account_token_as_enrollment() {
        let temporary = TempDir::new();
        fs::create_dir_all(temporary.path().join("config")).expect("config");
        fs::create_dir_all(temporary.path().join("link")).expect("link");
        fs::write(
            temporary.path().join("config/journal.json"),
            br#"{"link":{"posture":"spl"}}"#,
        )
        .expect("config writes");
        fs::create_dir_all(temporary.path().join("link/tokens")).expect("tokens");
        fs::write(
            temporary.path().join("link/tokens/account.json"),
            br#"{"account_token":"legacy"}"#,
        )
        .expect("token writes");
        let app = Router::new()
            .route("/private-link", get(private_link))
            .layer(Extension(Arc::new(JournalRoot(
                temporary.path().to_owned(),
            ))));
        let app = app.layer(Extension(Arc::new(OperationRegistry::default())));
        let response = app
            .oneshot(
                Request::get("/private-link")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        let body: Value = serde_json::from_slice(
            &to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("body"),
        )
        .expect("JSON");
        assert_eq!(body["state"], "enabled");
        assert_eq!(body["enrolled"], true);
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[tokio::test]
    async fn status_reads_native_committed_link_state() {
        let temporary = TempDir::new();
        establish::current_candidate(temporary.path()).expect("candidate");
        let expected = establish::lock_in(temporary.path()).expect("lock in");
        assert!(!temporary.path().join("link/state.json").exists());
        let app = Router::new()
            .route("/status", get(status))
            .layer(Extension(Arc::new(JournalRoot(
                temporary.path().to_owned(),
            ))));

        let response = app
            .oneshot(
                Request::get("/status")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");

        assert_eq!(response.status(), StatusCode::OK);
        let body: Value = serde_json::from_slice(
            &to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("body"),
        )
        .expect("JSON");
        assert_eq!(
            body["instance_id"].as_str(),
            Some(expected.instance_id.as_str())
        );
        let expected_label =
            solstone_core_sol_link::mark::mark_words_from_jid(&expected.instance_id).unwrap();
        assert_eq!(body["home_label"].as_str(), Some(expected_label.as_str()));
    }

    #[tokio::test]
    async fn identity_failure_is_neutral_success() {
        let temporary = TempDir::new();
        let app = Router::new()
            .route("/identity", get(identity))
            .layer(Extension(Arc::new(JournalRoot(
                temporary.path().to_owned(),
            ))));
        let response = app
            .oneshot(
                Request::get("/identity")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::OK);
        let body: Value = serde_json::from_slice(
            &to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("body"),
        )
        .expect("JSON");
        assert_eq!(
            body,
            json!({"committed":false,"instance_id":null,"mark":null,"availability":"none"})
        );
    }

    #[tokio::test]
    async fn empty_journal_vs_unavailable_journal_identity_distinguishable_via_availability() {
        let empty_root = TempDir::new();
        let app_empty = Router::new()
            .route("/identity", get(identity))
            .layer(Extension(Arc::new(JournalRoot(
                empty_root.path().to_owned(),
            ))));
        let response_empty = app_empty
            .oneshot(Request::get("/identity").body(Body::empty()).unwrap())
            .await
            .unwrap();
        let body_empty: Value = serde_json::from_slice(
            &to_bytes(response_empty.into_body(), usize::MAX)
                .await
                .unwrap(),
        )
        .unwrap();
        assert_eq!(body_empty["committed"], false);
        assert_eq!(body_empty["availability"], "none");

        let corrupt_root = TempDir::new();
        fs::create_dir_all(corrupt_root.path().join("link/ca")).unwrap();
        fs::write(corrupt_root.path().join("link/ca/cert.pem"), b"not a cert").unwrap();
        let app_corrupt = Router::new()
            .route("/identity", get(identity))
            .layer(Extension(Arc::new(JournalRoot(
                corrupt_root.path().to_owned(),
            ))));
        let response_corrupt = app_corrupt
            .oneshot(Request::get("/identity").body(Body::empty()).unwrap())
            .await
            .unwrap();
        let body_corrupt: Value = serde_json::from_slice(
            &to_bytes(response_corrupt.into_body(), usize::MAX)
                .await
                .unwrap(),
        )
        .unwrap();
        assert_eq!(body_corrupt["committed"], true);
        assert_eq!(body_corrupt["availability"], "unavailable");
    }

    #[tokio::test]
    async fn local_endpoints_publish_raw_snapshot_for_owners() {
        use crate::network::NETWORK_ROUTE_PREFIXES;
        use solstone_core_convey_http::identity::{Carrier, LinkedDeviceCid};

        let temporary = TempDir::new();
        std::fs::create_dir_all(temporary.path().join("config")).expect("config directory");
        std::fs::write(
            temporary.path().join("config/journal.json"),
            br#"{"setup":{"completed_at":1},"pairing":{"local_network":true}}"#,
        )
        .expect("established config");
        let root = Arc::new(JournalRoot(temporary.path().to_owned()));
        let snapshot = snapshot(vec![
            (Ipv4Addr::new(10, 0, 0, 2), EndpointScope::Lan),
            (Ipv4Addr::new(203, 0, 113, 9), EndpointScope::Vpn),
        ]);
        let app = Router::new()
            .route("/endpoints", get(local_endpoints))
            .layer(Extension(AccessBasis::Localhost))
            .layer(Extension(snapshot.clone()))
            .layer(Extension(root.clone()));
        for header in ["x-forwarded-for", "x-real-ip", "x-forwarded-host"] {
            let response = app
                .clone()
                .oneshot(
                    Request::get("/endpoints")
                        .header(header, "1.2.3.4")
                        .body(Body::empty())
                        .expect("request"),
                )
                .await
                .expect("response");
            assert_eq!(response.status(), StatusCode::OK, "{header}");
        }
        let response = app
            .oneshot(
                Request::get("/endpoints")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::OK);
        let body: Value = serde_json::from_slice(
            &to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("body"),
        )
        .expect("JSON");
        assert_eq!(body["v"], 2);
        assert_eq!(body["ttl_s"], 3600);
        assert_eq!(
            body["endpoints"],
            json!([
                {"ip":"10.0.0.2","port":7657,"scope":"lan"},
                {"ip":"203.0.113.9","port":7657,"scope":"vpn"}
            ])
        );
        let non_loopback = Router::new()
            .route("/endpoints", get(local_endpoints))
            .layer(Extension(AccessBasis::PairingPeer {
                carrier: Carrier::Direct,
            }))
            .layer(Extension(snapshot.clone()))
            .layer(Extension(root));
        let response = non_loopback
            .oneshot(
                Request::get("/endpoints")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::NOT_FOUND);

        let cid = LinkedDeviceCid::try_from(
            "sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
        )
        .unwrap();
        let linked_basis = AccessBasis::LinkedDevice {
            cid,
            carrier: Carrier::Direct,
            leaf_spki: vec![0x30, 0x00],
        };
        for prefix in NETWORK_ROUTE_PREFIXES {
            let full_app = crate::router(temporary.path().to_path_buf())
                .layer(Extension(snapshot.clone()))
                .layer(Extension(linked_basis.clone()));
            let response = full_app
                .oneshot(
                    Request::get(format!("{prefix}/local-endpoints"))
                        .body(Body::empty())
                        .expect("request"),
                )
                .await
                .expect("response");
            assert_eq!(response.status(), StatusCode::OK, "{prefix}");
            let body: Value = serde_json::from_slice(
                &to_bytes(response.into_body(), usize::MAX)
                    .await
                    .expect("body"),
            )
            .expect("JSON");
            assert_eq!(body["v"], 2, "{prefix}");
            assert_eq!(
                body["endpoints"],
                json!([
                    {"ip":"10.0.0.2","port":7657,"scope":"lan"},
                    {"ip":"203.0.113.9","port":7657,"scope":"vpn"}
                ]),
                "{prefix}"
            );
        }
    }

    #[tokio::test]
    async fn free_lapsed_reenable_and_suspended_disable_ignore_stale_health_cache() {
        use solstone_core_spl::{
            IssuedFreeCredential, RelayAdmissionProbeResult, RenewalStatusStore,
            SERVICES_CREDENTIAL_ISSUER, ca_spki_fingerprint, save_service_token,
            validate_free_credential,
        };

        fn b64url(bytes: &[u8]) -> String {
            const CHARS: &[u8] =
                b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
            let mut out = String::new();
            for chunk in bytes.chunks(3) {
                let b0 = u32::from(chunk[0]);
                let b1 = u32::from(*chunk.get(1).unwrap_or(&0));
                let b2 = u32::from(*chunk.get(2).unwrap_or(&0));
                let n = (b0 << 16) | (b1 << 8) | b2;
                out.push(CHARS[((n >> 18) & 63) as usize] as char);
                out.push(CHARS[((n >> 12) & 63) as usize] as char);
                if chunk.len() > 1 {
                    out.push(CHARS[((n >> 6) & 63) as usize] as char);
                }
                if chunk.len() > 2 {
                    out.push(CHARS[(n & 63) as usize] as char);
                }
            }
            out
        }

        let temporary = TempDir::new();
        std::fs::create_dir_all(temporary.path().join("config")).unwrap();
        std::fs::write(
            temporary.path().join("config/journal.json"),
            b"{\"setup\":{\"completed_at\":1},\"link\":{\"posture\":\"spl\"}}\n",
        )
        .unwrap();
        let now_s = 1_796_900_000_i64;
        let now_ms = jiff::Timestamp::now().as_millisecond();
        let legacy_token = format!(
            "{}.{}.sig",
            b64url(br#"{"alg":"EdDSA","kid":"k1"}"#),
            b64url(
                format!(
                    r#"{{"iss":"link.solstone.app","sub":"home:legacy-id","instance_id":"legacy-id","scope":"session.listen","iat":{},"exp":{}}}"#,
                    now_s - 3600,
                    now_s + 86_400 * 30
                )
                .as_bytes()
            ),
        );
        save_service_token(temporary.path(), &legacy_token).unwrap();

        let now_u64 = u64::try_from(now_ms).unwrap_or(0);
        let health_cache: RelayHealthCacheStore =
            Arc::new(std::sync::Mutex::new(Some(RelayHealthCache {
                state: "reconnecting".to_owned(),
                listen_generation: Some(2),
                last_successful_relay_tunnel_at: None,
                last_relay_tunnel_error: Some(
                    solstone_core_spl::REASON_RELAY_TUNNEL_REJECTED.to_owned(),
                ),
                last_relay_tunnel_error_at: Some(now_u64),
                relay_tunnel_error_status: Some(402),
                relay_admission_saturated_count: 0,
                last_relay_listener_ack_at: None,
                last_relay_listener_ack_generation: None,
                ts: now_ms,
            })));
        let status_store = RenewalStatusStore::new();
        status_store.update(|s| s.legacy_lapsed = true);

        let app = crate::router(temporary.path().to_path_buf())
            .layer(Extension(FreePrivateNetworkOverride(true)))
            .layer(Extension(Arc::clone(&health_cache)))
            .layer(Extension(status_store))
            .layer(Extension(crate::FreeSplRuntimeOverride {
                issuer: SERVICES_CREDENTIAL_ISSUER.to_owned(),
                request_credential: Arc::new(|committed, _, _, now| {
                    let ca_fp = ca_spki_fingerprint(committed.ca());
                    let header = serde_json::json!({
                        "alg": "EdDSA",
                        "typ": "spl-reach+jwt",
                        "kid": "k-1",
                    });
                    let payload = serde_json::json!({
                        "iss": SERVICES_CREDENTIAL_ISSUER,
                        "sub": format!("home:{}", committed.instance_id()),
                        "aud": "link.solstone.app",
                        "scope": "session.listen",
                        "instance_id": committed.instance_id(),
                        "ca_fp": ca_fp,
                        "iat": now,
                        "exp": now + 86_400,
                        "jti": "jti-reenable-after-lapse",
                        "allow": { "v": 1, "conns": 16, "bytes": 10_737_418_240_u64 },
                    });
                    let token = format!(
                        "{}.{}.sig",
                        b64url(&serde_json::to_vec(&header).unwrap()),
                        b64url(&serde_json::to_vec(&payload).unwrap()),
                    );
                    let expires_at = time::OffsetDateTime::from_unix_timestamp(now + 86_400)
                        .unwrap()
                        .format(&time::format_description::well_known::Rfc3339)
                        .unwrap();
                    let claims = validate_free_credential(
                        &token,
                        committed.instance_id(),
                        &ca_fp,
                        SERVICES_CREDENTIAL_ISSUER,
                        "link.solstone.app",
                        Some(&expires_at),
                        now,
                    )
                    .unwrap();
                    Ok(IssuedFreeCredential {
                        credential: token,
                        expires_at,
                        claims,
                    })
                }),
                probe_relay: Arc::new(|_, _| RelayAdmissionProbeResult::Admitted),
                now_unix: Arc::new(move || now_s),
            }));

        async fn send(app: Router, method: axum::http::Method, uri: &str) -> (StatusCode, Value) {
            let resp = app
                .oneshot(
                    Request::builder()
                        .method(method)
                        .uri(uri)
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            let code = resp.status();
            let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
            (code, serde_json::from_slice(&bytes).unwrap())
        }

        // Before enable: stale legacy home reports lapsed + actions.enable=true.
        let (code, before) = send(
            app.clone(),
            axum::http::Method::GET,
            "/app/network/api/private-link",
        )
        .await;
        assert_eq!(code, StatusCode::OK);
        assert_eq!(before["state"], "not_enabled");
        assert_eq!(before["reach_condition"], "lapsed");
        assert_eq!(before["actions"]["enable"], true);

        // Turn on free reach while <90s legacy 402 is STILL in RelayHealthCache -> enabled!
        let (code, enabled) = send(
            app.clone(),
            axum::http::Method::POST,
            "/app/network/private-link/enable",
        )
        .await;
        assert_eq!(code, StatusCode::OK, "lapsed re-enable failed: {enabled:?}");
        assert_eq!(enabled["state"], "enabled");
        assert_eq!(enabled["status"]["state"], "enabled");
        assert_eq!(enabled["status"]["credential_mode"], "free");
        assert_ne!(enabled["status"]["reach_condition"], "lapsed");

        // Now simulate fresh relay 403 suspension in RelayHealthCache -> enabled home shows suspended.
        *health_cache.lock().unwrap() = Some(RelayHealthCache {
            state: "reconnecting".to_owned(),
            listen_generation: Some(3),
            last_successful_relay_tunnel_at: None,
            last_relay_tunnel_error: Some(solstone_core_spl::REASON_RELAY_SUSPENDED.to_owned()),
            last_relay_tunnel_error_at: Some(now_u64),
            relay_tunnel_error_status: Some(403),
            relay_admission_saturated_count: 0,
            last_relay_listener_ack_at: None,
            last_relay_listener_ack_generation: None,
            ts: now_ms,
        });
        let (code, susp) = send(
            app.clone(),
            axum::http::Method::GET,
            "/app/network/api/private-link",
        )
        .await;
        assert_eq!(code, StatusCode::OK);
        assert_eq!(susp["reach_condition"], "suspended");
        assert_eq!(susp["actions"]["disable"], true);

        // Owner disables reach -> immediately reports off (not stuck on suspended for 90s)!
        let (code, disabled) = send(
            app.clone(),
            axum::http::Method::POST,
            "/app/network/private-link/disable",
        )
        .await;
        assert_eq!(code, StatusCode::OK);
        assert_eq!(disabled["status"]["state"], "not_enabled");
        assert_eq!(disabled["status"]["reach_condition"], "off");
        assert_eq!(disabled["status"]["actions"]["enable"], true);

        let (code, after_disable) = send(
            app,
            axum::http::Method::GET,
            "/app/network/api/private-link",
        )
        .await;
        assert_eq!(code, StatusCode::OK);
        assert_eq!(after_disable["state"], "not_enabled");
        assert_eq!(after_disable["reach_condition"], "off");
    }
}

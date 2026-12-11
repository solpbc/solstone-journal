// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The standalone SPL home-service runtime.
//!
//! The service-facing I/O adapters are intentionally kept out of this first
//! layer. Buffering, admission, and health vocabulary are pure so every
//! transport implementation shares the same owner-visible behaviour.

mod admission;
mod callosum;
mod health;
mod link_state_files;
mod loopback_pipe;
mod pair_window_client;
mod posture_gate;
mod private_link;
mod reconnect_backoff;
pub mod relay_access;
mod relay_client;
mod relay_control;
mod relay_health;
mod relay_status_failure;
mod relay_websocket;
mod service;
mod service_process;
mod service_shutdown;
pub mod service_token_renewal;
mod service_token_write;
mod service_transition;
pub mod services_credential;
mod tunnel_route;
mod ws_buffer;
mod ws_sink;

pub use admission::RelayAdmissionGate;
pub use callosum::{CallosumEmit, LoggingEmit, Verbosity};
pub use health::{
    LINK_HEALTH_EVENT, LINK_HEALTH_FRESHNESS_MS, OFFLINE_TUNNEL_REASONS,
    REASON_HOME_MISSING_MOBILE, REASON_LOCAL_PRIVATE_LISTENER_UNREACHABLE,
    REASON_RELAY_ADMISSION_SATURATED, REASON_RELAY_SUSPENDED, REASON_RELAY_TUNNEL_REJECTED,
    REASON_RELAY_TUNNEL_UNREACHABLE, REASON_SERVICE_TOKEN_REJECTED, ServiceTokenHealth,
    service_token_health_is_admitted, service_token_health_is_legacy_lapsed,
    service_token_health_is_refused, service_token_health_is_suspended,
};
pub use link_state_files::{
    LinkServiceToken, LinkServiceTokenRead, LinkState, LinkStateRead, load_link_service_token,
    load_link_state,
};
pub use loopback_pipe::{
    TCP_TO_WS_READ_MAX, TunnelPipeError, TunnelPipeProgress, pipe_loopback, pipe_tunnel,
};
pub use pair_window_client::{
    PAIR_WINDOW_DIAL_TIMEOUT, PairWindowClientError, PairWindowOffer, PairWindowRegistration,
    PairWindowSecret, PairWindowTunnel, RelayPairKey, attach_pair_window_tunnel,
    bridge_pair_window_tunnel, pair_window_registration_url, pair_window_tunnel_url,
    register_pair_window,
};
pub use posture_gate::{
    PostureGate, PostureInput, RelayBlocked, RelayDecision, RelayPermit, ServiceToken, TokenInput,
};
pub use private_link::{
    CancelPendingError, CancelPendingOutcome, CommitFreeEnableOutcome, DEFAULT_RELAY_URL,
    DisableSplError, EnableSplError, EnrollError, EnrollMode, LinkIntentState, PendingEnableError,
    PendingEnableIntent, SplDisableOutcome, SplEnablePublication, SplTokenFailure,
    begin_pending_enable_at_root, cancel_pending_enable, clear_pending_enable_if_matches,
    commit_free_enable_at_root, disable_spl, enable_spl, enable_spl_at_root_with, enable_spl_with,
    enroll_home, enrollment_ca, read_link_intent, relay_url, save_service_token,
    update_pending_enable_at_root,
};
pub use reconnect_backoff::{
    INITIAL_RECONNECT_BASE, MAX_RECONNECT_BASE, ReconnectBackoffError, ReconnectSchedule,
    schedule_reconnect,
};
pub use relay_client::{
    AttemptToken, AttemptTokenSource, JournalAttemptTokenSource, LoopbackConnect, LoopbackDialer,
    LoopbackStream, RelayClient, RelayClientConfig, RelayError, StaticAttemptTokenSource,
};
pub(crate) use relay_client::{
    LISTEN_ACK_STABILITY_WINDOW, LISTEN_PING_ACK_TIMEOUT, LISTEN_PING_INTERVAL,
};
pub use relay_control::{
    ListenControl, bearer_authorization_value, parse_listen_control, relay_tunnel_url,
    websocket_endpoint,
};
pub use relay_health::{RelayHealth, RelayHealthState, RelayTunnelFailure};
pub use relay_status_failure::{RelayTunnelFailureSignal, classify_relay_tunnel_failure};
pub use relay_websocket::{
    RelayWebSocket, RelayWebSocketError, RelayWebSocketReader, RelayWebSocketWriter,
};
pub use service_token_renewal::{
    FreeCredentialFn, FreeRenewalOptions, FreeShareSamplerFn, JwksSet, Outcome,
    RelayAdmissionProbeFn, RenewalClock, RenewalConfig, RenewalHealthStatus, RenewalState,
    RenewalStatusSnapshot, RenewalStatusStore, RenewalStep, SERVICE_TOKEN_RENEWAL_TICK, SkipClass,
    Trigger, age_reached, classify_jwks, evaluate_once, run_embedded_service_token_renewal,
    share_bp, spawn_service_token_renewal,
};
pub use service_token_write::{ServiceTokenPublication, ServiceTokenWriteRefusal};
pub use services_credential::{
    DEFAULT_SERVICES_PORTAL_URL, FREE_CREDENTIAL_BACKGROUND_TIMEOUT,
    FREE_CREDENTIAL_INTERACTIVE_TIMEOUT, FREE_PRIVATE_NETWORK_DEFAULT, FreeCredentialClaims,
    FreeCredentialError, IssuedFreeCredential, MAX_FREE_CREDENTIAL_TTL_SECONDS,
    MIN_FREE_CREDENTIAL_TTL_SECONDS, RELAY_ADMISSION_BACKGROUND_TIMEOUT,
    RELAY_ADMISSION_INTERACTIVE_TIMEOUT, RelayAdmissionProbeResult, SERVICES_CREDENTIAL_ISSUER,
    TokenKind, ca_spki_fingerprint, classify_service_token, expected_relay_audience,
    free_migration_relay_url, free_private_network_enabled, is_sol_pbc_default_relay,
    normalize_relay_url, probe_relay_admission, request_free_credential, services_portal_url,
    validate_free_credential,
};

#[cfg(feature = "test-hooks")]
#[doc(hidden)]
pub mod test_hooks {
    pub use crate::service_process::CallosumTestDriver;
}
pub use service::{
    POSTURE_POLL_INTERVAL, RelayRunTask, RelayServiceToken, ServiceDeps, ServiceError, ServicePoll,
    StartedRelay, run_service,
};
pub use service_process::{
    NativeServiceError, run_embedded_service, run_native_service,
    run_native_service_with_hosted_parent,
};
pub use service_shutdown::{RelayStop, ServiceShutdownError, stop_relay_run};
pub use service_transition::{
    PostureObservation, ServiceAction, ServiceLifecycle, TokenObservation, transition,
};
pub use tunnel_route::{TunnelRoute, route_tunnel_prefix};
pub use ws_buffer::{BufferedWsReader, WsBufferError, WsByteSource, WsClosed};
pub use ws_sink::WsByteSink;

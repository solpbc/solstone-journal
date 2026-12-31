// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Bootstrap the journal-local MCP endpoint owner identity.
//!
//! The sole public operation deliberately accepts only a journal path and
//! returns an opaque proof-of-bootstrap handle. Callers cannot inject parsed
//! configuration or link material, and the handle exposes neither signing nor
//! persistence operations.

use std::fmt;
use std::path::Path;

use std::sync::Arc;
use tokio::sync::watch;

use solstone_core_journal_config::McpEndpointCertificateEnvironment;
use solstone_core_journal_io::journal_root::JournalRoot;

pub const AGENT_SUGGESTIONS_READY: bool = true;
/// The owner card and agent admission become available together.
pub const SAME_PERSON_SUGGESTIONS_READY: bool = true;

pub mod suggestions;

#[allow(dead_code)]
mod account_wire;
pub(crate) mod acme_http;
pub(crate) mod acme_lifecycle;
mod activity;
mod activity_admit;
pub(crate) mod activity_media;
mod activity_search;
pub(crate) mod agent_state;
mod audio_media;
mod audit;
pub(crate) mod body_source;
#[cfg(all(test, feature = "full-tests"))]
mod body_source_tests;
#[cfg(all(test, feature = "full-tests"))]
mod boundary_tests;
mod bridge_carrier;
mod bridge_forwarder;
mod bridge_pop;
mod bridge_session;
pub mod byo_dns;
pub mod byo_door;
mod byo_relay;
#[cfg(unix)]
#[cfg(all(test, feature = "full-tests"))]
mod byo_relay_tests;
#[cfg(all(test, feature = "full-tests"))]
mod calendar_tests;
mod dispatch;
mod door_state_writer;
#[cfg(all(test, not(feature = "full-tests")))]
mod downgrade_tests;
mod experiences;
mod http1;
mod icons;
mod journal_links;
mod jsonrpc;
pub mod lan_door;
pub mod local_door;
mod may_see;
#[cfg(all(test, feature = "full-tests"))]
mod may_see_tests;
mod memory;
mod memory_recall;
mod memory_tools;
mod names;
mod oauth;
mod owner_diagnostics;
mod owner_memories;
mod owner_state;
mod owner_web;
pub mod pds;
mod people_view;
mod permissions;
mod permits;
mod photo_picture;
mod places_view;
mod possible_names;
#[cfg(all(test, feature = "full-tests"))]
mod possible_names_tests;
mod proxy_preface;
mod references;
mod registry;
mod resources;
#[cfg(unix)]
mod rlimit;
mod screen_picture;
#[cfg(all(test, feature = "full-tests"))]
mod screen_text_tests;
pub(crate) mod segment_links;
mod segment_span;
mod server;
mod service_process;
mod session;
#[cfg(feature = "social-memory-dev")]
mod shared;
mod signals;
mod sme_account;
mod sme_account_replace;
#[cfg(feature = "test-hooks")]
mod source_freeze_barrier;
mod source_release;
mod speaker_filter;
#[cfg(test)]
mod speech_search_burmese_tests;
#[cfg(test)]
mod speech_search_mandarin_tests;
#[cfg(test)]
mod speech_search_tests;
#[cfg(test)]
mod speech_search_thai_tests;
#[cfg(all(unix, any(test, feature = "test-hooks")))]
mod test_seam;
#[cfg(all(test, unix, not(feature = "full-tests")))]
mod tests;
#[cfg(feature = "tiles-dev")]
mod tile_tools;
#[cfg(all(test, not(feature = "tiles-dev")))]
mod tile_tools_absent_tests;
mod tls;
mod tokens;
mod tools;
#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows_state;
#[cfg(windows)]
use windows_state as unix;

pub use activity::{
    ActivityAnchor, ActivityEntry, ActivityPage, ActivityQuery, ActivityReadError,
    MAX_EXAMINED_RECORDS, RecordedOutcome, read_activity, read_activity_for_locale, tally,
};
pub use bridge_carrier::McpBridgeCarrierError;
pub use bridge_session::{McpBridgeSession, McpPublicStream};
pub use byo_door::{ByoDoorState, read_byo_door_state};
pub use dispatch::{McpProbeError, run_mcp_probe};
pub use lan_door::{
    LanAddressState, LanDoorRun, LanDoorState, read_lan_door_state, write_lan_door_state,
};
pub use local_door::{
    LocalDoorRun, LocalDoorState, read_local_door_state, run_embedded_direct_doors,
    run_local_door_async, run_local_door_with_hosted_parent, write_local_door_state,
};
#[cfg(feature = "test-hooks")]
#[doc(hidden)]
pub use memory::append_connection_memory_test_hook;
pub use oauth::access_facts::{
    AccessFact, FactsRead, RecordError, RecordedAccess, UnpublishedFact, mark_published,
    read_facts, record_agent, record_device, sha256_hex, unpublished,
};
pub use oauth::store::{
    CreatedPairingCode, OAuthClientSummary, OAuthGrantSummary, OAuthStore, OAuthStoreError,
    PairingCodeSummary,
};
pub use owner_state::{McpOwnerState, read_mcp_owner_state};
pub use owner_web::owner_routes;
pub use permissions::{
    ConnectionPermissionRecord, ConnectionReadSnapshot, PermissionDecision, PermissionStore,
    PermissionStoreError, PermissionsFile, ReadPermission, ReadScope, evaluate_connection_read,
    resolve_permission_facet_names, resolve_permission_facet_names_for,
};

/// Whether requests from this connection are refused as paused right now: the
/// owner paused it, or its sign-in went unused too long. This is the check the
/// server makes; the stored `evaluation` word is not. `Err` when it can't be
/// read, or when no credential for the connection is left: the server refuses
/// that one before it looks for a pause.
pub fn connection_paused(journal_root: &std::path::Path, connection: &str) -> Result<bool, String> {
    let has_credential = match connection.split_once(':') {
        Some(("bearer", id)) => TokenStore::open(journal_root)
            .list()
            .map_err(|e| e.to_string())?
            .iter()
            .any(|token| token.id == id),
        Some(("oauth", id)) => OAuthStore::open(journal_root)
            .grant_refresh_expires_at(id)
            .map_err(|e| e.to_string())?
            .is_some(),
        _ => false,
    };
    if !has_credential {
        return Err(format!("no credential for {connection}"));
    }
    server::check_connection_pause(journal_root, connection)
        .map(|pause| pause.is_some())
        .map_err(|e| e.to_string())
}

/// Ensure pre-upgrade MCP connections have their tile access recorded once in `agent-state.json`.
pub fn ensure_tile_permission_migrated(journal_root: &std::path::Path) -> Result<(), String> {
    agent_state::ensure_tile_permission_migrated(journal_root, false).map_err(|e| e.to_string())
}

/// Read one connection's tile permission (`true` = allowed, `false` = off).
/// Strictly read-only on disk; returns `Err` when the store is unreadable or unmigrated.
pub fn read_tile_permission(
    journal_root: &std::path::Path,
    connection: &str,
) -> Result<bool, String> {
    agent_state::tile_suggestions_enabled(journal_root, connection).map_err(|e| e.to_string())
}

/// Persist one connection's tile permission (migrating pre-upgrade connections first).
pub fn set_tile_permission(
    journal_root: &std::path::Path,
    connection: &str,
    enabled: bool,
) -> Result<(), String> {
    agent_state::set_tile_suggestions_enabled(journal_root, connection, enabled)
        .map_err(|e| e.to_string())
}

/// Shared rollback-safe helper for replacing one connection's read permission (`Some` to set,
/// `None` to clear) and tile permission under `agent-state.json.lock`.
///
/// Both `previous` and `after_rev` are captured strictly under `permissions.json.lock`.
pub(crate) fn replace_connection_permissions_with_tiles(
    journal_root: &std::path::Path,
    connection: &str,
    read: Option<ReadPermission>,
    tiles: bool,
) -> Result<
    Option<ConnectionPermissionRecord>,
    agent_state::TileLockedUpdateError<PermissionStoreError>,
> {
    let perm_store = PermissionStore::open(journal_root);
    perm_store
        .read()
        .map_err(agent_state::TileLockedUpdateError::Inner)?;
    let mut rollback: Option<(Option<ConnectionPermissionRecord>, String)> = None;
    let res = agent_state::with_tile_suggestions_update_locked(
        journal_root,
        connection,
        None,
        tiles,
        |paused| {
            let (previous, record, mutated) = match read.clone() {
                Some(r) => {
                    let (prev, rec) =
                        perm_store.set_permission_with_pause_status(connection, r, Ok(paused))?;
                    (prev, Some(rec), true)
                }
                None => perm_store.clear_permission_with_pause_status(connection, Ok(paused))?,
            };
            if mutated {
                rollback = Some((previous, permissions::read_revision(record.as_ref())));
            }
            Ok::<_, PermissionStoreError>(record)
        },
    );
    if matches!(
        res,
        Err(agent_state::TileLockedUpdateError::WriteAfterInner(_))
    ) && let Some((previous, rev)) = rollback
    {
        let _ = perm_store.restore_permission_if_revision(connection, previous, &rev);
    }
    res
}

/// Atomically replace one connection's read permission (`Some(read)` to set, `None` to clear)
/// and tile permission under `agent-state.json.lock`, rolling back `permissions.json` on
/// revision match if persisting `agent-state.json` fails.
pub fn set_connection_permissions_with_tiles(
    journal_root: &std::path::Path,
    connection: &str,
    read: Option<ReadPermission>,
    tiles: bool,
) -> Result<Option<ConnectionPermissionRecord>, String> {
    match replace_connection_permissions_with_tiles(journal_root, connection, read, tiles) {
        Ok(record) => Ok(record),
        Err(agent_state::TileLockedUpdateError::Inner(err)) => Err(err.to_string()),
        Err(agent_state::TileLockedUpdateError::Migration(err)) => {
            Err(agent_state::AgentStateError::from(err).to_string())
        }
        Err(agent_state::TileLockedUpdateError::State(err)) => Err(err.to_string()),
        Err(agent_state::TileLockedUpdateError::WriteAfterInner(err)) => Err(err.to_string()),
        Err(agent_state::TileLockedUpdateError::Conflict) => {
            Err("permission changed concurrently".to_owned())
        }
    }
}
pub use service_process::{
    McpServiceError, run_embedded_service, run_native_service_with_hosted_parent,
};
/// The closed audit vocabulary, re-exported for the owner's CLI.
///
/// ⛔ This is the record *type*, not a reader: `solstone-core-mcp-audit` stays a
/// write-only leaf, and the owner's read lives in this crate beside the closed
/// registry that keeps it away from the wire.
pub use solstone_core_mcp_audit::{
    Outcome as AuditOutcome, PermissionSnapshotRecord, RequestRecord, ResultShape,
    ToolName as AuditToolName,
};
pub use tls::{
    McpEndpointCertificateLifecycleError, McpEndpointTlsService, mcp_endpoint_server_config,
};
pub use tokens::{CreatedToken, TokenStore, TokenStoreError, TokenSummary, VerifiedToken};

/// Scratch root for test journals: `/var/tmp` on Unix, which stays on disk
/// outside the gate's capped tmpfs, and the user's temp directory on Windows.
#[cfg(test)]
pub(crate) fn test_scratch() -> std::path::PathBuf {
    #[cfg(unix)]
    {
        std::path::PathBuf::from("/var/tmp")
    }
    #[cfg(windows)]
    {
        std::env::temp_dir()
    }
}

/// One authenticated bridge session paired with its authorized TLS service.
///
/// The service can be handed to Lane B before the opaque bridge session is
/// consumed by the forwarder. Neither field exposes a hostname or key.
pub struct McpEndpointTunnel {
    tls: McpEndpointTlsService,
    session: McpBridgeSession,
}

impl McpEndpointTunnel {
    /// Borrow the sole opaque TLS service for the dedicated MCP listener.
    pub fn tls_service(&self) -> &McpEndpointTlsService {
        &self.tls
    }

    /// Transfer the authenticated bridge session to the Lane-A forwarder.
    pub fn into_bridge_session(self) -> McpBridgeSession {
        self.session
    }

    /// Transfer the paired TLS owner and authenticated session to the native
    /// service composition without widening either capability publicly.
    pub(crate) fn into_service_parts(self) -> (McpEndpointTlsService, McpBridgeSession) {
        (self.tls, self.session)
    }
}

/// Bootstrap the committed owner identity and durable Ed25519 proof-of-possession key.
///
/// ```compile_fail,E0308
/// use solstone_core_journal_config::JournalConfigRead;
/// use solstone_core_mcp_endpoint::bootstrap_mcp_endpoint_owner_identity;
///
/// let read = JournalConfigRead {
///     present: false,
///     sha256: None,
///     config: None,
/// };
/// let _ = bootstrap_mcp_endpoint_owner_identity(&read);
/// ```
///
/// ```compile_fail,E0308
/// use solstone_core_journal_config::McpEndpointCapability;
/// use solstone_core_mcp_endpoint::bootstrap_mcp_endpoint_owner_identity;
///
/// let _ = bootstrap_mcp_endpoint_owner_identity(&McpEndpointCapability::Enabled);
/// ```
pub fn bootstrap_mcp_endpoint_owner_identity(
    journal_root: &Path,
) -> Result<Option<McpEndpointOwnerContext>, McpEndpointBootstrapError> {
    unix::bootstrap(journal_root)
}

/// A successfully admitted committed owner identity and private Ed25519 PoP key.
///
/// ```compile_fail,E0603
/// use solstone_core_mcp_endpoint::account_wire;
/// ```
///
/// ```compile_fail,E0603
/// use solstone_core_mcp_endpoint::account_wire::build_account_registration_request;
/// ```
///
/// ```compile_fail,E0603
/// use solstone_core_mcp_endpoint::account_wire::{McpAccountRequest, McpAccountWireError};
/// ```
///
/// ```compile_fail,E0603
/// use solstone_core_mcp_endpoint::account_wire::parse_account_registration_response;
/// ```
///
/// ```compile_fail,E0603
/// use solstone_core_mcp_endpoint::account_wire::McpAccountResponseWire;
/// ```
///
/// ```compile_fail,E0603
/// use solstone_core_mcp_endpoint::account_wire::McpAccountResponseWireError;
/// ```
///
/// ```compile_fail,E0432
/// use solstone_core_mcp_endpoint::CommittedIdentity;
/// ```
///
/// ```compile_fail,E0432
/// use solstone_core_mcp_endpoint::LocalCa;
/// ```
///
/// ```compile_fail,E0451
/// use solstone_core_mcp_endpoint::McpEndpointOwnerContext;
///
/// let _ = McpEndpointOwnerContext { _private: () };
/// ```
///
/// ```compile_fail,E0599
/// use solstone_core_mcp_endpoint::McpEndpointOwnerContext;
///
/// fn cannot_sign(context: &McpEndpointOwnerContext) {
///     let _ = context.sign(b"caller supplied message");
/// }
/// ```
///
/// ```compile_fail,E0599
/// use solstone_core_mcp_endpoint::McpEndpointOwnerContext;
///
/// fn cannot_verify(context: &McpEndpointOwnerContext) {
///     let _ = context.verify(b"message", b"signature");
/// }
/// ```
///
/// ```compile_fail,E0599
/// use solstone_core_mcp_endpoint::McpEndpointOwnerContext;
///
/// fn cannot_reach_storage(context: &McpEndpointOwnerContext) {
///     let _ = context.persistence_path();
///     let _ = context.ca();
/// }
/// ```
///
/// ```compile_fail,E0308
/// use solstone_core_mcp_endpoint::McpEndpointOwnerContext;
///
/// fn cannot_clone(context: McpEndpointOwnerContext) {
///     let _: McpEndpointOwnerContext = context.clone();
/// }
/// ```
///
/// ```compile_fail,E0277
/// use solstone_core_mcp_endpoint::McpEndpointOwnerContext;
///
/// fn cannot_debug(context: &McpEndpointOwnerContext) {
///     let _ = format!("{context:?}");
/// }
/// ```
///
/// ```compile_fail,E0277
/// use solstone_core_mcp_endpoint::McpEndpointOwnerContext;
///
/// fn require_serialize<T: serde::Serialize>(_value: T) {}
///
/// fn cannot_serialize(context: McpEndpointOwnerContext) {
///     require_serialize(context);
/// }
/// ```
pub struct McpEndpointOwnerContext {
    pds_hostname: Option<String>,
    _private: (),
    committed: Arc<solstone_core_sol_link::committed::CommittedIdentity>,
    keypair: Arc<ring::signature::Ed25519KeyPair>,
    journal_root: Arc<JournalRoot>,
    certificate_environment: McpEndpointCertificateEnvironment,
    force_staging_renewal: bool,
    /// The solstone.me door's ACME account URL, learned once per process and
    /// shared with every copy of this context (the renewal owner included).
    acme_account_uri: Arc<std::sync::Mutex<Option<String>>>,
    /// Serializes first-time account setup so two requests never both create a key.
    acme_account_setup: Arc<tokio::sync::Mutex<()>>,
}

#[cfg(all(unix, any(test, feature = "test-hooks")))]
impl McpEndpointOwnerContext {
    #[allow(dead_code)]
    pub(crate) fn test_verifying_key_bytes(&self) -> Vec<u8> {
        use ring::signature::KeyPair as _;

        self.keypair.public_key().as_ref().to_vec()
    }
}

impl McpEndpointOwnerContext {
    /// Connect one fixed WebPKI-authenticated bridge carrier for this enabled journal.
    ///
    /// The returned carrier remains opaque: callers cannot inspect the account
    /// authority, hostname, proof key, or underlying TLS stream.
    pub async fn connect_mcp_bridge(
        &self,
        shutdown: &mut watch::Receiver<bool>,
    ) -> Result<McpBridgeSession, McpBridgeCarrierError> {
        account_wire::establish_mcp_bridge_carrier(self, None, shutdown)
            .await?
            .into_session()
    }

    /// Reconnect a bridge carrier only when it is authorized for the existing
    /// endpoint TLS service.
    ///
    /// The native service keeps its listener and certificate state across a
    /// recoverable carrier loss.  A later account registration is therefore
    /// admitted only if it names the exact hostname already bound to that TLS
    /// service; a changed hostname must fail closed instead of being forwarded
    /// through the old certificate.
    pub(crate) async fn connect_mcp_bridge_for_tls(
        &self,
        tls: &McpEndpointTlsService,
        shutdown: &mut watch::Receiver<bool>,
    ) -> Result<McpBridgeSession, McpBridgeCarrierError> {
        account_wire::establish_mcp_bridge_carrier(self, Some(tls), shutdown)
            .await?
            .into_session()
    }

    /// Authenticate one bridge generation and derive its matching opaque TLS
    /// service from the same account-authorized hostname binding.
    pub async fn connect_mcp_endpoint_tunnel(
        &self,
        shutdown: &mut watch::Receiver<bool>,
    ) -> Result<McpEndpointTunnel, McpBridgeCarrierError> {
        account_wire::establish_mcp_bridge_carrier(self, None, shutdown)
            .await?
            .into_tunnel()
    }

    pub(crate) fn renewal_owner(&self) -> Self {
        Self {
            _private: (),
            pds_hostname: self.pds_hostname.clone(),
            committed: Arc::clone(&self.committed),
            keypair: Arc::clone(&self.keypair),
            journal_root: Arc::clone(&self.journal_root),
            certificate_environment: self.certificate_environment,
            force_staging_renewal: self.force_staging_renewal,
            acme_account_uri: Arc::clone(&self.acme_account_uri),
            acme_account_setup: Arc::clone(&self.acme_account_setup),
        }
    }

    /// The door's ACME account URL, established (and its key created if
    /// needed) on first use. Every address request carries it as a signed claim.
    pub(crate) async fn establish_acme_account_uri(
        &self,
    ) -> Result<String, sme_account::SmeAccountError> {
        if let Some(uri) = self.cached_acme_account_uri() {
            return Ok(uri);
        }
        let _setup = self.acme_account_setup.lock().await;
        if let Some(uri) = self.cached_acme_account_uri() {
            return Ok(uri);
        }
        let production = sme_account::is_production(self.certificate_environment);
        let directory = unix::open_tls_state_directory(&self.journal_root)
            .map_err(|_| sme_account::SmeAccountError::State)?;
        let uri = sme_account::establish_account_uri(&directory, production, |key| {
            sme_account::register_with_directory(key, production)
        })
        .await?;
        if let Ok(mut cached) = self.acme_account_uri.lock() {
            *cached = Some(uri.clone());
        }
        Ok(uri)
    }

    pub(crate) fn cached_acme_account_uri(&self) -> Option<String> {
        self.acme_account_uri
            .lock()
            .ok()
            .and_then(|cached| cached.clone())
    }

    #[cfg(all(test, not(feature = "full-tests")))]
    #[cfg_attr(not(unix), allow(dead_code))]
    pub(crate) fn set_acme_account_uri_for_test(&self, uri: &str) {
        if let Ok(mut cached) = self.acme_account_uri.lock() {
            *cached = Some(uri.to_owned());
        }
    }

    pub(crate) fn proof_keypair(&self) -> Arc<ring::signature::Ed25519KeyPair> {
        Arc::clone(&self.keypair)
    }

    pub(crate) fn tls_service_for(
        &self,
        hostname: String,
    ) -> Result<McpEndpointTlsService, McpBridgeCarrierError> {
        tls::McpEndpointTlsService::for_authorized_hostname(
            Arc::clone(&self.journal_root),
            hostname,
            self.certificate_environment,
            self.force_staging_renewal,
        )
        .map_err(|_| McpBridgeCarrierError::State)
    }

    pub(crate) fn journal_path(&self) -> &Path {
        self.journal_root.canonical_path()
    }
}

/// Bootstrap failure category, intentionally without filesystem or key material.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum McpEndpointBootstrapError {
    /// The journal configuration could not be read or parsed.
    ConfigRead,
    /// `mcp_endpoint.enabled` was not a boolean.
    Capability,
    /// The enabled endpoint has no supported platform backend.
    UnsupportedPlatform,
    /// Committed identity, endpoint ownership, persistence, or key validation failed.
    Endpoint,
}

impl fmt::Display for McpEndpointBootstrapError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::ConfigRead => "MCP endpoint configuration could not be read",
            Self::Capability => "MCP endpoint capability is invalid",
            Self::UnsupportedPlatform => "MCP endpoint is unsupported on this platform",
            Self::Endpoint => "MCP endpoint owner bootstrap failed",
        })
    }
}

impl std::error::Error for McpEndpointBootstrapError {}

#[cfg(feature = "tile-reads")]
pub mod tile_reads;

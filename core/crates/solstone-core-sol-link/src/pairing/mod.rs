// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The native owner of the durable pairing domain.

pub mod addresses;
pub mod attestation;
pub mod nonces;

use std::fmt;
use std::net::Ipv4Addr;
use std::path::Path;

use ring::rand::{SecureRandom, SystemRandom};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

use crate::ca::sign_csr;
use crate::committed::{CommittedIdentityError, load_committed_identity};
use crate::ledger::{AuthorizationLedger, AuthorizedClientsMutationError, ClientEntry, ClientRole};
use crate::pairing_identity::validate_ceremony_pairing_identity;

use self::addresses::{
    AddressError, DiagnosticKind, DiscoveryContext, PairLinkEncodeError, PairingSnapshot,
    RawInterfaceSource, RouteIpv4Source, SystemInterfaceSource, SystemRouteIpv4Source,
    build_pair_start_diagnostic, configured_home_candidates, discover_sources,
    encode_configured_home_pair_link, encode_pair_link, encode_relay_pair_link,
    is_allowed_direct_ipv4, is_usable_ipv4, resolve_pair_link_candidates,
};
use self::attestation::{AttestationError, mint_home_attestation};
use self::nonces::{NONCE_TTL_SECONDS, Nonce, NonceStore, NonceStoreError};

fn configured_home_is_direct_mintable(ip: Ipv4Addr) -> bool {
    is_usable_ipv4(ip) && is_allowed_direct_ipv4(ip)
}

/// State of the configured home address in `config/journal.json` for diagnostics.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ConfiguredHomeState {
    None,
    WrongPort,
    NotIpv4HostPort,
    ConfigUnreadable,
    NotAllowedDirect,
}

impl ConfiguredHomeState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::WrongPort => "wrong_port",
            Self::NotIpv4HostPort => "not_ipv4_host_port",
            Self::ConfigUnreadable => "config_unreadable",
            Self::NotAllowedDirect => "not_allowed_direct",
        }
    }
}

/// The result of reading the configured home address and its diagnostic state.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConfiguredHomeDecision {
    pub address: Option<Ipv4Addr>,
    pub state: ConfiguredHomeState,
}

impl ConfiguredHomeDecision {
    pub const NONE: Self = Self {
        address: None,
        state: ConfiguredHomeState::None,
    };
}

/// The one rule for a home address: an IPv4 address and port, on the port the
/// direct door listens on, that a direct link may carry. Reads the text exactly
/// as given, so a caller that accepts surrounding space trims it first.
pub fn check_home_address(text: &str, direct_port: u16) -> ConfiguredHomeDecision {
    let refused = |state| ConfiguredHomeDecision {
        address: None,
        state,
    };
    let parsed = text
        .rsplit_once(':')
        .and_then(|(host, port)| Some((host.parse::<Ipv4Addr>().ok()?, port.parse::<u16>().ok()?)));
    match parsed {
        None => refused(ConfiguredHomeState::NotIpv4HostPort),
        Some((_, port)) if port != direct_port => refused(ConfiguredHomeState::WrongPort),
        Some((address, _)) if !configured_home_is_direct_mintable(address) => {
            refused(ConfiguredHomeState::NotAllowedDirect)
        }
        Some((address, _)) => ConfiguredHomeDecision {
            address: Some(address),
            state: ConfiguredHomeState::None,
        },
    }
}

/// Read the configured home address and classify its state for diagnostics.
pub fn read_configured_home(journal_root: &Path) -> ConfiguredHomeDecision {
    let read = match solstone_core_journal_config::read_journal_config(journal_root) {
        Ok(read) => read,
        Err(_) => {
            return ConfiguredHomeDecision {
                address: None,
                state: ConfiguredHomeState::ConfigUnreadable,
            };
        }
    };
    let Some(config) = read.config.as_ref() else {
        return ConfiguredHomeDecision::NONE;
    };
    let Some(pairing) = config.get("pairing").and_then(Value::as_object) else {
        return ConfiguredHomeDecision::NONE;
    };
    let Some(raw_address) = pairing.get("home_address") else {
        return ConfiguredHomeDecision::NONE;
    };
    // Text with no colon can't be a host and port, whatever port the journal uses.
    let Some(saved) = raw_address.as_str().filter(|text| text.contains(':')) else {
        return ConfiguredHomeDecision {
            address: None,
            state: ConfiguredHomeState::NotIpv4HostPort,
        };
    };
    let Ok(direct_port) = solstone_core_journal_config::direct_door_port_from_config(config) else {
        return ConfiguredHomeDecision::NONE;
    };
    check_home_address(saved, direct_port)
}

/// Result of detailed source minting, carrying the outcome and any emitted diagnostic.
pub struct MintOutcome {
    pub result: Result<MintResponse, PairingError>,
    pub diagnostic: Option<String>,
}

/// Input accepted by the owner-only pair-start handler.
#[derive(Clone, Debug)]
pub struct MintRequest {
    pub device_label: String,
    pub role: String,
    /// `None` represents a non-boolean wire value and is rejected before any
    /// persistent read that could write later in this operation.
    pub same_machine: Option<bool>,
    pub hardened_loopback: bool,
    pub configured_home: ConfiguredHomeDecision,
}

/// Pair-start's exact success body.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MintResponse {
    pub nonce: String,
    pub pair_link: String,
    pub expires_in: i64,
    pub device_label: String,
    pub ca_fingerprint: String,
}

/// An unpersisted relay-pairing authority prepared for remote registration.
///
/// The draft intentionally has no formatting implementation: it carries the
/// link's secret until a relay registration succeeds and the nonce can be
/// committed locally.
pub struct RelayPairingDraft {
    secret: [u8; 8],
    secret_hex: String,
    pair_link: String,
    device_label: String,
    role: String,
    ca_fingerprint: String,
}

impl RelayPairingDraft {
    /// Return the raw secret only to the redacted relay-key derivation boundary.
    pub fn secret_bytes(&self) -> [u8; 8] {
        self.secret
    }

    /// Return the hexadecimal nonce key used for local commit and retirement.
    pub fn secret_hex(&self) -> &str {
        &self.secret_hex
    }

    /// Device metadata written with the nonce after successful registration.
    pub fn device_label(&self) -> &str {
        &self.device_label
    }

    /// Requested client role written with the nonce after successful registration.
    pub fn role(&self) -> &str {
        &self.role
    }

    /// Return the caller-visible response after successful nonce commit.
    pub fn response(&self) -> MintResponse {
        MintResponse {
            nonce: self.secret_hex.clone(),
            pair_link: self.pair_link.clone(),
            expires_in: NONCE_TTL_SECONDS,
            device_label: self.device_label.clone(),
            ca_fingerprint: self.ca_fingerprint.clone(),
        }
    }
}

impl Drop for RelayPairingDraft {
    fn drop(&mut self) {
        self.secret.fill(0);
    }
}

#[derive(Debug, Clone, Copy)]
pub enum PairingRequestRefusal {
    SameMachineLoopback,
    NoLocalAddress,
    RelayOffMachine,
    InvalidRole,
    SameMachineBoolean,
    RandomnessUnavailable,
    InvalidNonceEncoding,
}

impl PairingRequestRefusal {
    fn render(self, locale: &str) -> String {
        let id = match self {
            Self::SameMachineLoopback => {
                "journal.window.network.pairing.refusal.same.machine.loopback"
            }
            Self::NoLocalAddress => "journal.window.network.pairing.refusal.address.unavailable",
            Self::RelayOffMachine => "journal.window.network.pairing.refusal.relay.off.machine",
            Self::InvalidRole => "journal.window.network.pairing.refusal.role.invalid",
            Self::SameMachineBoolean => {
                "journal.window.network.pairing.refusal.same.machine.boolean"
            }
            Self::RandomnessUnavailable => {
                "journal.window.network.pairing.refusal.randomness.unavailable"
            }
            Self::InvalidNonceEncoding => "journal.window.network.pairing.refusal.nonce.encoding",
        };
        solstone_core_convey_http::window_catalog::text(locale, id)
    }
}

/// Pairing-domain failures retain wire-facing reason and status for the route
/// adapter without coupling this domain to HTTP.
#[derive(Debug)]
pub enum PairingError {
    PairingRequestInvalid(PairingRequestRefusal),
    InvalidOperationForState(&'static str),
    OperationNoLongerAvailable,
    CommittedIdentityUnavailable(CommittedIdentityError),
    NonceStore(NonceStoreError),
    Address(AddressError),
    PairLink(PairLinkEncodeError),
    Certificate(crate::ca::CaError),
    Ledger(AuthorizedClientsMutationError),
    Attestation(AttestationError),
    Mark(crate::mark::MarkError),
    Serialization(serde_json::Error),
    Clock,
    JournalConfig,
    RelayPairingRegistrationRefused,
    RelayPairingUnavailable,
    RelayPairingRegistrationTimedOut,
    RelayPairingNonceCommit,
    RelayPairingTunnelInstanceMismatch,
}

impl PairingError {
    pub fn status(&self) -> u16 {
        match self {
            Self::OperationNoLongerAvailable => 410,
            Self::PairingRequestInvalid(_) | Self::InvalidOperationForState(_) => 400,
            Self::RelayPairingRegistrationRefused | Self::RelayPairingUnavailable => 503,
            Self::RelayPairingRegistrationTimedOut => 504,
            Self::RelayPairingTunnelInstanceMismatch => 502,
            Self::CommittedIdentityUnavailable(_)
            | Self::NonceStore(_)
            | Self::Address(_)
            | Self::PairLink(_)
            | Self::Certificate(_)
            | Self::Ledger(_)
            | Self::Attestation(_)
            | Self::Mark(_)
            | Self::Serialization(_)
            | Self::Clock
            | Self::JournalConfig
            | Self::RelayPairingNonceCommit => 500,
        }
    }

    pub fn reason(&self) -> &'static str {
        match self {
            Self::PairingRequestInvalid(_) => "pairing_request_invalid",
            Self::InvalidOperationForState(_) => "invalid_operation_for_state",
            Self::OperationNoLongerAvailable => "operation_no_longer_available",
            Self::CommittedIdentityUnavailable(_) => "committed_identity_unavailable",
            Self::RelayPairingRegistrationRefused => "relay_pairing_registration_refused",
            Self::RelayPairingUnavailable => "relay_pairing_unavailable",
            Self::RelayPairingRegistrationTimedOut => "relay_pairing_registration_timed_out",
            Self::RelayPairingTunnelInstanceMismatch => "relay_pairing_tunnel_instance_mismatch",
            Self::Mark(_) => "mark_error",
            Self::NonceStore(_)
            | Self::Address(_)
            | Self::PairLink(_)
            | Self::Certificate(_)
            | Self::Ledger(_)
            | Self::Attestation(_)
            | Self::Serialization(_)
            | Self::Clock
            | Self::JournalConfig
            | Self::RelayPairingNonceCommit => "internal_error",
        }
    }

    pub fn detail(&self) -> Option<String> {
        self.detail_for(solstone_core_convey_http::window_catalog::ENGLISH)
    }

    pub fn detail_for(&self, locale: &str) -> Option<String> {
        match self {
            Self::PairingRequestInvalid(refusal) => Some(refusal.render(locale)),
            Self::InvalidOperationForState(detail) => Some((*detail).to_owned()),
            Self::OperationNoLongerAvailable
            | Self::CommittedIdentityUnavailable(_)
            | Self::NonceStore(_)
            | Self::Address(_)
            | Self::PairLink(_)
            | Self::Certificate(_)
            | Self::Ledger(_)
            | Self::Attestation(_)
            | Self::Mark(_)
            | Self::Serialization(_)
            | Self::Clock
            | Self::JournalConfig
            | Self::RelayPairingRegistrationRefused
            | Self::RelayPairingUnavailable
            | Self::RelayPairingRegistrationTimedOut
            | Self::RelayPairingNonceCommit
            | Self::RelayPairingTunnelInstanceMismatch => None,
        }
    }
}

impl fmt::Display for PairingError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PairingRequestInvalid(refusal) => formatter
                .write_str(&refusal.render(solstone_core_convey_http::window_catalog::ENGLISH)),
            Self::InvalidOperationForState(detail) => formatter.write_str(detail),
            Self::OperationNoLongerAvailable => {
                formatter.write_str("pairing operation is no longer available")
            }
            Self::CommittedIdentityUnavailable(error) => {
                write!(formatter, "committed identity unavailable: {error}")
            }
            Self::NonceStore(error) => error.fmt(formatter),
            Self::Address(error) => error.fmt(formatter),
            Self::PairLink(error) => error.fmt(formatter),
            Self::Certificate(error) => error.fmt(formatter),
            Self::Ledger(error) => error.fmt(formatter),
            Self::Attestation(error) => error.fmt(formatter),
            Self::Mark(error) => error.fmt(formatter),
            Self::Serialization(error) => error.fmt(formatter),
            Self::Clock => formatter.write_str("pairing clock is outside the supported range"),
            Self::JournalConfig => formatter.write_str("journal config could not be read"),
            Self::RelayPairingRegistrationRefused => {
                formatter.write_str("relay pairing registration refused")
            }
            Self::RelayPairingUnavailable => formatter.write_str("relay pairing unavailable"),
            Self::RelayPairingRegistrationTimedOut => {
                formatter.write_str("relay pairing registration timed out")
            }
            Self::RelayPairingNonceCommit => {
                formatter.write_str("relay pairing nonce commit failed")
            }
            Self::RelayPairingTunnelInstanceMismatch => {
                formatter.write_str("relay pairing tunnel instance mismatch")
            }
        }
    }
}

impl std::error::Error for PairingError {}

/// Mint using the production raw-interface and route-probe construction path.
pub fn mint_pairing(
    journal_root: &Path,
    request: &MintRequest,
    now: i64,
) -> Result<MintResponse, PairingError> {
    mint_pairing_from_sources_detailed(
        journal_root,
        request,
        now,
        &SystemInterfaceSource,
        &SystemRouteIpv4Source,
    )
    .result
}

/// Mint through level-B producers. Tests inject raw interface data and route
/// results so the production classifier and resolver are both exercised.
pub fn mint_pairing_from_sources(
    journal_root: &Path,
    request: &MintRequest,
    now: i64,
    interfaces: &impl RawInterfaceSource,
    route: &impl RouteIpv4Source,
) -> Result<MintResponse, PairingError> {
    mint_pairing_from_sources_detailed(journal_root, request, now, interfaces, route).result
}

/// Mint through level-B producers returning both the result and any diagnostic
/// emitted during the attempt.
pub fn mint_pairing_from_sources_detailed(
    journal_root: &Path,
    request: &MintRequest,
    now: i64,
    interfaces: &impl RawInterfaceSource,
    route: &impl RouteIpv4Source,
) -> MintOutcome {
    if request.same_machine == Some(true) {
        return MintOutcome {
            result: mint_pairing_from_snapshot(
                journal_root,
                request,
                now,
                &PairingSnapshot::default(),
            ),
            diagnostic: None,
        };
    }
    let discovery = match discover_sources(interfaces, route) {
        Ok(discovery) => discovery,
        // A mintable configured home never depends on enumeration: without
        // it the link is the home alone, exactly as before VPN addresses
        // joined it.
        Err(_)
            if request
                .configured_home
                .address
                .is_some_and(configured_home_is_direct_mintable) =>
        {
            return MintOutcome {
                result: mint_pairing_from_snapshot(
                    journal_root,
                    request,
                    now,
                    &PairingSnapshot::default(),
                ),
                diagnostic: None,
            };
        }
        Err(err) => {
            // Service logger default filter is warn; this diagnostic is emitted at WARN.
            let diag = build_pair_start_diagnostic(
                DiagnosticKind::EnumerationError,
                request.configured_home.state.as_str(),
                &[],
                None,
                &[],
                Some(&err),
                true,
            );
            log::warn!("{diag}");
            return MintOutcome {
                result: Err(PairingError::Address(err)),
                diagnostic: Some(diag),
            };
        }
    };
    let context = DiscoveryContext {
        raw_interfaces: &discovery.raw_interfaces,
        route: discovery.route,
    };
    let (result, diagnostic) = mint_pairing_from_snapshot_with_context(
        journal_root,
        request,
        now,
        &discovery.snapshot,
        Some(&context),
    );
    MintOutcome { result, diagnostic }
}

/// Mint through level-A's explicit snapshot seam.
pub fn mint_pairing_from_snapshot(
    journal_root: &Path,
    request: &MintRequest,
    now: i64,
    snapshot: &PairingSnapshot,
) -> Result<MintResponse, PairingError> {
    mint_pairing_from_snapshot_with_context(journal_root, request, now, snapshot, None).0
}

fn mint_pairing_from_snapshot_with_context(
    journal_root: &Path,
    request: &MintRequest,
    now: i64,
    snapshot: &PairingSnapshot,
    context: Option<&DiscoveryContext<'_>>,
) -> (Result<MintResponse, PairingError>, Option<String>) {
    if let Err(err) = validate_mint_request(request) {
        return (Err(err), None);
    }
    let same_machine = request.same_machine.expect("validated above");
    if same_machine && !request.hardened_loopback {
        return (
            Err(PairingError::PairingRequestInvalid(
                PairingRequestRefusal::SameMachineLoopback,
            )),
            None,
        );
    }
    // Read only: loading this identity never creates or rewrites CA material.
    let identity = match load_committed_identity(journal_root) {
        Ok(identity) => identity,
        Err(err) => return (Err(PairingError::CommittedIdentityUnavailable(err)), None),
    };
    let ca_fingerprint = spl_core::ca::sha256_hex(identity.certificate_der());
    let digest = sha256_bytes(identity.certificate_der());
    let mut ca_fp_prefix = [0_u8; 16];
    ca_fp_prefix.copy_from_slice(&digest[..16]);
    let nonce = match random_nonce() {
        Ok(nonce) => nonce,
        Err(err) => return (Err(err), None),
    };
    let nonce_bytes = match nonce_bytes(&nonce) {
        Ok(bytes) => bytes,
        Err(err) => return (Err(err), None),
    };
    let port = match solstone_core_journal_config::read_direct_door_port(journal_root) {
        Ok(port) => port,
        Err(_) => return (Err(PairingError::JournalConfig), None),
    };
    let mut diagnostic = None;
    let pair_link = if same_machine {
        // Same-host pairing bypasses configured-home and all discovery, exactly
        // as the reference's loopback branch does.
        encode_configured_home_pair_link(Ipv4Addr::LOCALHOST, nonce_bytes, ca_fp_prefix, port)
    } else {
        match request
            .configured_home
            .address
            .filter(|ip| configured_home_is_direct_mintable(*ip))
        {
            // A configured home carries the host's VPN addresses too, so a
            // device away from home can still reach it. With none, the link
            // is the single-address home link.
            Some(home) => {
                let candidates =
                    configured_home_candidates(home, &snapshot.endpoints, snapshot.route_ipv4);
                if candidates.len() > 1 {
                    encode_pair_link(&candidates, nonce_bytes, ca_fp_prefix, port).unwrap_or_else(
                        |_| encode_configured_home_pair_link(home, nonce_bytes, ca_fp_prefix, port),
                    )
                } else {
                    encode_configured_home_pair_link(home, nonce_bytes, ca_fp_prefix, port)
                }
            }
            None => {
                let candidates =
                    resolve_pair_link_candidates(&snapshot.endpoints, snapshot.route_ipv4);
                match encode_pair_link(&candidates, nonce_bytes, ca_fp_prefix, port) {
                    Ok(link) => link,
                    Err(PairLinkEncodeError::CandidateCount(0)) => {
                        if let Some(ctx) = context {
                            // Service logger default filter is warn; this diagnostic is emitted at WARN.
                            let diag = build_pair_start_diagnostic(
                                DiagnosticKind::NoCandidates,
                                request.configured_home.state.as_str(),
                                ctx.raw_interfaces,
                                ctx.route,
                                &candidates,
                                None,
                                false,
                            );
                            log::warn!("{diag}");
                            diagnostic = Some(diag);
                        }
                        return (
                            Err(PairingError::PairingRequestInvalid(
                                PairingRequestRefusal::NoLocalAddress,
                            )),
                            diagnostic,
                        );
                    }
                    Err(PairLinkEncodeError::CandidateCount(_)) => {
                        return (
                            Err(PairingError::PairingRequestInvalid(
                                PairingRequestRefusal::NoLocalAddress,
                            )),
                            None,
                        );
                    }
                    Err(PairLinkEncodeError::DisallowedAddress) => {
                        if let Some(ctx) = context {
                            // Service logger default filter is warn; this diagnostic is emitted at WARN.
                            let diag = build_pair_start_diagnostic(
                                DiagnosticKind::DisallowedAddress,
                                request.configured_home.state.as_str(),
                                ctx.raw_interfaces,
                                ctx.route,
                                &candidates,
                                None,
                                false,
                            );
                            log::warn!("{diag}");
                            diagnostic = Some(diag);
                        }
                        return (
                            Err(PairingError::PairingRequestInvalid(
                                PairingRequestRefusal::NoLocalAddress,
                            )),
                            diagnostic,
                        );
                    }
                    Err(error @ PairLinkEncodeError::RelayOriginLength(_)) => {
                        return (Err(PairingError::PairLink(error)), None);
                    }
                }
            }
        }
    };
    // The nonce is persisted last: every refusal above writes nothing.
    if let Err(err) = NonceStore::new(journal_root).add(
        nonce.clone(),
        request.device_label.clone(),
        request.role.clone(),
        same_machine,
        now,
    ) {
        return (Err(PairingError::NonceStore(err)), None);
    }
    (
        Ok(MintResponse {
            nonce,
            pair_link,
            expires_in: NONCE_TTL_SECONDS,
            device_label: request.device_label.clone(),
            ca_fingerprint,
        }),
        None,
    )
}

/// Prepare an unpersisted v06 relay pair-link and its local nonce authority.
///
/// This reads the committed identity and draws a fresh secret, but does not
/// access [`NonceStore`]. The caller must complete relay registration before
/// calling [`commit_relay_pairing`].
pub fn mint_relay_pairing_draft(
    journal_root: &Path,
    request: &MintRequest,
    relay_origin: &str,
) -> Result<RelayPairingDraft, PairingError> {
    validate_mint_request(request)?;
    if request.same_machine != Some(false) {
        return Err(PairingError::PairingRequestInvalid(
            PairingRequestRefusal::RelayOffMachine,
        ));
    }

    // Read only: loading this identity never creates or rewrites CA material.
    let identity = load_committed_identity(journal_root)
        .map_err(PairingError::CommittedIdentityUnavailable)?;
    let ca_fingerprint = spl_core::ca::sha256_hex(identity.certificate_der());
    let digest = sha256_bytes(identity.ca().spki_der());
    let mut ca_fp_spki_prefix = [0_u8; 16];
    ca_fp_spki_prefix.copy_from_slice(&digest[..16]);
    let secret = random_relay_secret()?;
    let secret_hex = hex_lower(&secret);
    let pair_link = encode_relay_pair_link(secret, ca_fp_spki_prefix, relay_origin)
        .map_err(PairingError::PairLink)?;

    Ok(RelayPairingDraft {
        secret,
        secret_hex,
        pair_link,
        device_label: request.device_label.clone(),
        role: request.role.clone(),
        ca_fingerprint,
    })
}

/// Commit a relay nonce only after its remote registration succeeds.
pub fn commit_relay_pairing(
    journal_root: &Path,
    secret_hex: &str,
    device_label: &str,
    role: &str,
    now: i64,
) -> Result<Nonce, PairingError> {
    NonceStore::new(journal_root)
        .add_relay(
            secret_hex.to_owned(),
            device_label.to_owned(),
            role.to_owned(),
            now,
        )
        .map_err(PairingError::NonceStore)
}

#[derive(Clone, Eq, PartialEq, Serialize, Deserialize)]
pub struct RelayAccessSnapshot {
    pub protocol_version: u8,
    pub status: String,
    pub relay_origin: String,
    pub instance_id: String,
    pub device_token: String,
    pub expires_at: String,
}

impl std::fmt::Debug for RelayAccessSnapshot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RelayAccessSnapshot")
            .field("protocol_version", &self.protocol_version)
            .field("status", &self.status)
            .field("relay_origin", &self.relay_origin)
            .field("instance_id", &self.instance_id)
            .field("device_token", &"[REDACTED]")
            .field("expires_at", &self.expires_at)
            .finish()
    }
}

/// Ceremony input keeps the canonical SPL request type intact.
pub struct CeremonyRequest<'a> {
    pub request: &'a spl_core::PairRequest,
    pub nonce: &'a str,
    pub local_endpoints: Option<Value>,
    pub relay_access: Option<RelayAccessSnapshot>,
}

/// Complete a one-shot pairing ceremony and return SPL's canonical response.
pub fn complete_pairing(
    journal_root: &Path,
    ceremony: CeremonyRequest<'_>,
    now: i64,
) -> Result<spl_core::PairResponse, PairingError> {
    let pairing_identity = validate_ceremony_pairing_identity(&ceremony.request.additional_fields);
    // Read only, and deliberately before consume: unavailable identity cannot burn a nonce.
    let identity = load_committed_identity(journal_root)
        .map_err(PairingError::CommittedIdentityUnavailable)?;
    let entry = NonceStore::new(journal_root)
        .consume(ceremony.nonce, now)
        .map_err(PairingError::NonceStore)?
        .ok_or(PairingError::OperationNoLongerAvailable)?;
    // A nonce minted by an earlier build can carry a role this build no longer
    // pairs. The nonce is spent; no certificate or ledger entry is issued.
    if !is_pairing_role(&entry.role) {
        return Err(PairingError::PairingRequestInvalid(
            PairingRequestRefusal::InvalidRole,
        ));
    }
    let issued = sign_csr(
        identity.ca(),
        &ceremony.request.csr,
        &ceremony.request.device_label,
    )
    .map_err(PairingError::Certificate)?;
    let paired_at = OffsetDateTime::from_unix_timestamp(now)
        .map_err(|_| PairingError::Clock)?
        .format(&Rfc3339)
        .map_err(|_| PairingError::Clock)?;
    let mut ledger = AuthorizationLedger::new(journal_root);
    let mut ledger_entry = ClientEntry::new(
        issued.cid(),
        &ceremony.request.device_label,
        paired_at,
        identity.instance_id(),
        ClientRole::from_wire(Some(&entry.role)),
    );
    if let Some(client_label) = pairing_identity.client_label {
        ledger_entry.client_label = client_label;
    }
    ledger_entry.platform = pairing_identity.platform;
    if entry.same_machine {
        ledger_entry.network = Some("home".to_owned());
    }
    ledger.add(ledger_entry).map_err(PairingError::Ledger)?;
    // The pairing stands without this record; it only lets the owner's dialog
    // name and remove the device it just paired.
    if let Err(error) =
        NonceStore::new(journal_root).record_paired_client(ceremony.nonce, issued.cid())
    {
        log::warn!("pairing could not record the paired client on its nonce: {error}");
    }
    let attestation =
        mint_home_attestation(identity.ca(), identity.instance_id(), issued.cid(), now)
            .map_err(PairingError::Attestation)?;
    let home_label =
        crate::mark::mark_words_from_jid(identity.instance_id()).map_err(PairingError::Mark)?;
    Ok(spl_core::PairResponse {
        client_cert: issued.pem().to_owned(),
        ca_chain: vec![
            String::from_utf8(identity.certificate_pem().to_vec())
                .expect("committed identity PEM is UTF-8"),
        ],
        instance_id: identity.instance_id().to_owned(),
        home_label,
        fingerprint: issued.cid().to_owned(),
        home_attestation: Some(attestation),
        local_endpoints: ceremony.local_endpoints,
        relay_access: None,
    })
}

/// Serialize the canonical response while applying the protocol's absent,
/// rather than null, empty-endpoint and relay-access rules. `PairResponse`
/// cannot express them because its canonical optional field has no
/// `skip_serializing_if` and no `relay_access` field.
pub fn pair_response_json(
    response: &spl_core::PairResponse,
    relay_access: Option<&RelayAccessSnapshot>,
) -> Result<Value, PairingError> {
    let mut value = serde_json::to_value(response).map_err(PairingError::Serialization)?;
    let obj = value
        .as_object_mut()
        .expect("PairResponse serializes as an object");
    if response.local_endpoints.is_none() {
        obj.remove("local_endpoints");
    }
    if let Some(relay_access) = relay_access {
        let access_val = serde_json::to_value(relay_access).map_err(PairingError::Serialization)?;
        obj.insert("relay_access".to_string(), access_val);
    } else {
        obj.remove("relay_access");
    }
    Ok(value)
}

fn validate_mint_request(request: &MintRequest) -> Result<(), PairingError> {
    if !is_pairing_role(&request.role) {
        return Err(PairingError::PairingRequestInvalid(
            PairingRequestRefusal::InvalidRole,
        ));
    }
    if request.same_machine.is_none() {
        return Err(PairingError::PairingRequestInvalid(
            PairingRequestRefusal::SameMachineBoolean,
        ));
    }
    Ok(())
}

fn is_pairing_role(role: &str) -> bool {
    matches!(role, "" | "phone" | "observer")
}

fn random_nonce() -> Result<String, PairingError> {
    let mut bytes = [0_u8; 16];
    SystemRandom::new().fill(&mut bytes).map_err(|_| {
        PairingError::PairingRequestInvalid(PairingRequestRefusal::RandomnessUnavailable)
    })?;
    Ok(hex_lower(&bytes))
}

fn random_relay_secret() -> Result<[u8; 8], PairingError> {
    let mut secret = [0_u8; 8];
    SystemRandom::new().fill(&mut secret).map_err(|_| {
        PairingError::PairingRequestInvalid(PairingRequestRefusal::RandomnessUnavailable)
    })?;
    Ok(secret)
}

fn hex_lower(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";

    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        output.push(char::from(HEX[usize::from(byte >> 4)]));
        output.push(char::from(HEX[usize::from(byte & 0x0f)]));
    }
    output
}

fn nonce_bytes(nonce: &str) -> Result<[u8; 16], PairingError> {
    let mut bytes = [0_u8; 16];
    if nonce.len() != 32 {
        return Err(PairingError::PairingRequestInvalid(
            PairingRequestRefusal::InvalidNonceEncoding,
        ));
    }
    for (index, byte) in bytes.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&nonce[index * 2..index * 2 + 2], 16).map_err(|_| {
            PairingError::PairingRequestInvalid(PairingRequestRefusal::InvalidNonceEncoding)
        })?;
    }
    Ok(bytes)
}

fn sha256_bytes(bytes: &[u8]) -> [u8; 32] {
    use sha2::Digest as _;
    sha2::Sha256::digest(bytes).into()
}

#[cfg(all(test, feature = "full-tests"))]
mod tests {
    use std::fs;
    use std::io;
    use std::net::{IpAddr, Ipv4Addr};
    use std::path::Path;
    use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
    use std::sync::{Arc, Barrier, mpsc};
    use std::thread;
    use std::time::{Duration, SystemTime, UNIX_EPOCH};

    use serde_json::json;
    use solstone_core_journal_io::{LockOptions, hold_lock};
    use x509_parser::pem::parse_x509_pem;

    use super::*;
    use crate::ca::{generate_ca, jid_from_spki};
    use crate::pairing::addresses::{EndpointScope, LocalEndpoint, RawInterfaceAddress};

    static SEQUENCE: AtomicU64 = AtomicU64::new(0);

    struct TempDir(std::path::PathBuf);

    impl TempDir {
        fn new() -> Self {
            let sequence = SEQUENCE.fetch_add(1, Ordering::Relaxed);
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("clock")
                .as_nanos();
            let path = std::env::temp_dir().join(format!("solstone-pairing-{nanos}-{sequence}"));
            fs::create_dir(&path).expect("temporary journal creates");
            Self(path)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn link_tree(root: &Path) -> Vec<(std::path::PathBuf, Vec<u8>)> {
        fn walk(root: &Path, directory: &Path, output: &mut Vec<(std::path::PathBuf, Vec<u8>)>) {
            let Ok(entries) = fs::read_dir(directory) else {
                return;
            };
            for entry in entries {
                let path = entry.expect("link entry").path();
                if path.is_dir() {
                    walk(root, &path, output);
                } else {
                    output.push((
                        path.strip_prefix(root)
                            .expect("relative link path")
                            .to_path_buf(),
                        fs::read(&path).expect("link bytes"),
                    ));
                }
            }
        }
        let mut output = Vec::new();
        walk(root, &root.join("link"), &mut output);
        output.sort_by(|left, right| left.0.cmp(&right.0));
        output
    }

    fn request() -> MintRequest {
        MintRequest {
            device_label: "phone".into(),
            role: "phone".into(),
            same_machine: Some(false),
            hardened_loopback: false,
            configured_home: ConfiguredHomeDecision::NONE,
        }
    }

    fn identity(root: &Path) -> String {
        let ca = generate_ca().expect("CA");
        fs::create_dir_all(root.join("link/ca")).expect("ca directory");
        fs::write(root.join("link/ca/cert.pem"), ca.certificate_pem()).expect("certificate");
        fs::write(root.join("link/ca/private.pem"), ca.private_key_pem()).expect("key");
        let instance_id = jid_from_spki(ca.spki_der()).expect("jid");
        fs::write(
            root.join("link/state.json"),
            json!({"instance_id": instance_id, "home_label":"Home"}).to_string(),
        )
        .expect("state");
        instance_id
    }

    fn pair_request() -> spl_core::PairRequest {
        let key = rcgen::KeyPair::generate_for(&rcgen::PKCS_ECDSA_P256_SHA256).expect("key");
        let params = rcgen::CertificateParams::new(Vec::<String>::new()).expect("params");
        spl_core::PairRequest {
            csr: params
                .serialize_request(&key)
                .expect("csr")
                .pem()
                .expect("csr PEM"),
            device_label: "phone".into(),
            additional_fields: serde_json::Map::new(),
        }
    }

    #[test]
    fn relay_pairing_errors_are_stable_and_secret_free() {
        let cases = [
            (
                PairingError::RelayPairingRegistrationRefused,
                503,
                "relay_pairing_registration_refused",
            ),
            (
                PairingError::RelayPairingUnavailable,
                503,
                "relay_pairing_unavailable",
            ),
            (
                PairingError::RelayPairingRegistrationTimedOut,
                504,
                "relay_pairing_registration_timed_out",
            ),
            (PairingError::RelayPairingNonceCommit, 500, "internal_error"),
            (
                PairingError::RelayPairingTunnelInstanceMismatch,
                502,
                "relay_pairing_tunnel_instance_mismatch",
            ),
        ];
        let placeholder_secret = "S=0123456789abcdef RK=e34481a4cde647ba9c9fb29a59e18271 https://relay.example/?token=secret";

        for (error, status, reason) in cases {
            assert_eq!(error.status(), status);
            assert_eq!(error.reason(), reason);
            assert_eq!(error.detail().as_deref(), None);
            assert!(!format!("{error}").contains(placeholder_secret));
            assert!(!format!("{error:?}").contains(placeholder_secret));
        }
    }

    #[test]
    fn mint_validates_before_persistence_and_preserves_ca_bytes() {
        let temporary = TempDir::new();
        identity(temporary.path());
        let ca_before = fs::read(temporary.path().join("link/ca/cert.pem")).expect("ca");
        let mut invalid = request();
        invalid.role = "bad".into();
        assert!(matches!(
            mint_pairing_from_snapshot(temporary.path(), &invalid, 1, &PairingSnapshot::default()),
            Err(PairingError::PairingRequestInvalid(_))
        ));
        assert!(!temporary.path().join("link/nonces.json").exists());
        assert!(
            !fs::read_dir(temporary.path().join("link"))
                .expect("link directory")
                .filter_map(Result::ok)
                .any(|entry| entry.file_name().to_string_lossy().starts_with(".tmp_")),
            "failed mint leaves no temporary artifact"
        );
        let snapshot = PairingSnapshot {
            endpoints: vec![LocalEndpoint {
                ip: IpAddr::V4(Ipv4Addr::new(10, 0, 0, 2)),
                scope: EndpointScope::Lan,
            }],
            route_ipv4: None,
        };
        let minted =
            mint_pairing_from_snapshot(temporary.path(), &request(), 1, &snapshot).expect("mint");
        assert_eq!(minted.expires_in, 300);
        assert_eq!(
            ca_before,
            fs::read(temporary.path().join("link/ca/cert.pem")).expect("same ca")
        );
        let (_, pem) = parse_x509_pem(&ca_before).expect("ca PEM");
        assert_eq!(
            minted.ca_fingerprint,
            spl_core::ca::sha256_hex(&pem.contents)
        );
        assert_eq!(minted.device_label, "phone");
    }

    #[test]
    fn committed_identity_refusals_preserve_link_bytes_and_present_identity_does_too() {
        let absent = TempDir::new();
        let absent_before = link_tree(absent.path());
        assert!(matches!(
            mint_pairing_from_snapshot(
                absent.path(),
                &request(),
                1,
                &PairingSnapshot {
                    endpoints: vec![LocalEndpoint {
                        ip: IpAddr::V4(Ipv4Addr::new(10, 0, 0, 2)),
                        scope: EndpointScope::Lan
                    }],
                    route_ipv4: None
                },
            ),
            Err(PairingError::CommittedIdentityUnavailable(_))
        ));
        assert_eq!(
            link_tree(absent.path()),
            absent_before,
            "absent identity writes nothing"
        );

        let unreadable = TempDir::new();
        identity(unreadable.path());
        fs::remove_file(unreadable.path().join("link/ca/private.pem")).expect("remove key");
        let unreadable_before = link_tree(unreadable.path());
        assert!(matches!(
            mint_pairing_from_snapshot(
                unreadable.path(),
                &request(),
                1,
                &PairingSnapshot {
                    endpoints: vec![LocalEndpoint {
                        ip: IpAddr::V4(Ipv4Addr::new(10, 0, 0, 2)),
                        scope: EndpointScope::Lan
                    }],
                    route_ipv4: None
                },
            ),
            Err(PairingError::CommittedIdentityUnavailable(_))
        ));
        assert_eq!(
            link_tree(unreadable.path()),
            unreadable_before,
            "unreadable identity writes nothing"
        );

        let present = TempDir::new();
        identity(present.path());
        let present_before = link_tree(present.path())
            .into_iter()
            .filter(|(path, _)| path.starts_with("link/ca"))
            .collect::<Vec<_>>();
        assert!(
            mint_pairing_from_snapshot(
                present.path(),
                &request(),
                1,
                &PairingSnapshot {
                    endpoints: vec![LocalEndpoint {
                        ip: IpAddr::V4(Ipv4Addr::new(10, 0, 0, 2)),
                        scope: EndpointScope::Lan
                    }],
                    route_ipv4: None
                },
            )
            .is_ok()
        );
        let present_after = link_tree(present.path())
            .into_iter()
            .filter(|(path, _)| path.starts_with("link/ca"))
            .collect::<Vec<_>>();
        assert_eq!(
            present_after, present_before,
            "present identity's CA is byte-identical"
        );
    }

    #[test]
    fn same_machine_mint_bypasses_configured_home_with_a_loopback_v04_link() {
        let temporary = TempDir::new();
        identity(temporary.path());
        let request = MintRequest {
            same_machine: Some(true),
            hardened_loopback: true,
            configured_home: ConfiguredHomeDecision {
                address: Some(Ipv4Addr::new(192, 168, 1, 7)),
                state: ConfiguredHomeState::None,
            },
            ..request()
        };

        let minted =
            mint_pairing_from_snapshot(temporary.path(), &request, 1, &PairingSnapshot::default())
                .expect("same-machine mint");
        let blob = spl_core::crockford::decode(
            minted
                .pair_link
                .split('#')
                .nth(1)
                .expect("pair-link fragment"),
        )
        .expect("pair-link bytes");
        assert_eq!(blob[0], 0x04);
        let spl_core::pairlink::ParsedPairLink::Direct(link) =
            spl_core::pairlink::parse(&minted.pair_link).expect("pair-link parses")
        else {
            panic!("same-machine mint emits a direct link");
        };
        assert_eq!(link.candidates.len(), 1);
        assert_eq!(link.candidates[0].host, Ipv4Addr::LOCALHOST.to_string());
        assert_eq!(link.candidates[0].port, spl_core::DEFAULT_DIRECT_PORT);
    }

    #[test]
    fn unusable_configured_home_falls_through_to_discovered_lan_candidate() {
        let temporary = TempDir::new();
        identity(temporary.path());
        let request = MintRequest {
            configured_home: ConfiguredHomeDecision {
                address: Some(Ipv4Addr::new(169, 254, 1, 1)),
                state: ConfiguredHomeState::NotAllowedDirect,
            },
            ..request()
        };

        // Assert that mint_pairing discovery skip condition is false for unusable configured home
        assert!(
            !request
                .configured_home
                .address
                .is_some_and(configured_home_is_direct_mintable),
            "unusable configured home does not take empty-snapshot short-circuit"
        );

        let (raw, _) = Raw::success(vec![]);
        let (route, _) = Route::new(Some(Ipv4Addr::new(10, 0, 0, 2)));
        let minted = mint_pairing_from_sources(temporary.path(), &request, 1, &raw, &route)
            .expect("mint falls through and succeeds with discovered candidate");
        let spl_core::pairlink::ParsedPairLink::Direct(link) =
            spl_core::pairlink::parse(&minted.pair_link).expect("pair-link parses")
        else {
            panic!("mint emits a direct link");
        };
        assert_eq!(link.candidates.len(), 1);
        assert_eq!(link.candidates[0].host, "10.0.0.2");
        assert_eq!(link.candidates[0].port, spl_core::DEFAULT_DIRECT_PORT);
    }

    #[test]
    fn unusable_configured_home_with_no_discovered_candidates_refuses() {
        let temporary = TempDir::new();
        identity(temporary.path());
        let request = MintRequest {
            configured_home: ConfiguredHomeDecision {
                address: Some(Ipv4Addr::new(169, 254, 1, 1)),
                state: ConfiguredHomeState::NotAllowedDirect,
            },
            ..request()
        };

        let (raw, _) = Raw::success(vec![]);
        let (route, _) = Route::new(None);
        let outcome =
            mint_pairing_from_sources_detailed(temporary.path(), &request, 1, &raw, &route);
        let err = outcome.result.expect_err("no candidates refuse");
        assert_eq!(
            err.to_string(),
            "no usable local address is available for pairing"
        );
        let diag = outcome.diagnostic.expect("diagnostic emitted");
        assert!(
            diag.contains("saved_home=not_allowed_direct"),
            "expected saved_home=not_allowed_direct in diag: {diag}"
        );
    }

    #[test]
    fn same_machine_mint_bypasses_unusable_configured_home_with_loopback_link() {
        // Citing same_machine_mint_bypasses_configured_home_with_a_loopback_v04_link:
        // same-machine mint bypasses any unusable configured home address and uses loopback.
        let temporary = TempDir::new();
        identity(temporary.path());
        let request = MintRequest {
            same_machine: Some(true),
            hardened_loopback: true,
            configured_home: ConfiguredHomeDecision {
                address: Some(Ipv4Addr::new(169, 254, 1, 1)),
                state: ConfiguredHomeState::NotAllowedDirect,
            },
            ..request()
        };

        let minted =
            mint_pairing_from_snapshot(temporary.path(), &request, 1, &PairingSnapshot::default())
                .expect("same-machine mint");
        let spl_core::pairlink::ParsedPairLink::Direct(link) =
            spl_core::pairlink::parse(&minted.pair_link).expect("pair-link parses")
        else {
            panic!("same-machine mint emits a direct link");
        };
        assert_eq!(link.candidates.len(), 1);
        assert_eq!(link.candidates[0].host, Ipv4Addr::LOCALHOST.to_string());
        assert_eq!(link.candidates[0].port, spl_core::DEFAULT_DIRECT_PORT);
    }

    #[test]
    fn relay_draft_is_unpersisted_then_commits_one_relay_nonce() {
        let temporary = TempDir::new();
        identity(temporary.path());
        let first = mint_relay_pairing_draft(temporary.path(), &request(), "https://relay.example")
            .expect("first relay draft");
        let second =
            mint_relay_pairing_draft(temporary.path(), &request(), "https://relay.example")
                .expect("second relay draft");

        assert_ne!(first.secret_hex(), second.secret_hex());
        assert!(!temporary.path().join("link/nonces.json").exists());
        let spl_core::pairlink::ParsedPairLink::Relay(link) =
            spl_core::pairlink::parse(&first.response().pair_link).expect("relay link parses")
        else {
            panic!("draft emits a relay link");
        };
        assert_eq!(link.s, first.secret_bytes());
        assert_eq!(link.relay_origin, "https://relay.example");

        let nonce = commit_relay_pairing(
            temporary.path(),
            first.secret_hex(),
            first.device_label(),
            first.role(),
            10,
        )
        .expect("relay nonce commits");
        assert_eq!(nonce.kind, crate::pairing::nonces::NonceKind::RelayV06);
        assert!(!nonce.same_machine);
        assert_eq!(NonceStore::new(temporary.path()).snapshot().len(), 1);
    }

    #[test]
    fn direct_snapshot_mint_no_longer_owns_the_spl_posture_refusal() {
        let temporary = TempDir::new();
        identity(temporary.path());
        fs::create_dir_all(temporary.path().join("config")).expect("config");
        fs::write(
            temporary.path().join("config/journal.json"),
            r#"{"link":{"posture":"spl"}}"#,
        )
        .expect("posture");
        let snapshot = PairingSnapshot {
            endpoints: vec![],
            route_ipv4: Some(Ipv4Addr::new(10, 0, 0, 2)),
        };
        assert!(mint_pairing_from_snapshot(temporary.path(), &request(), 1, &snapshot).is_ok());
        fs::write(
            temporary.path().join("config/journal.json"),
            r#"{"link":{"posture":"direct"}}"#,
        )
        .expect("posture");
        assert!(mint_pairing_from_snapshot(temporary.path(), &request(), 1, &snapshot).is_ok());
    }

    struct Raw {
        interfaces: Result<Vec<RawInterfaceAddress>, AddressError>,
        calls: Arc<AtomicUsize>,
    }
    impl Raw {
        fn success(interfaces: Vec<RawInterfaceAddress>) -> (Self, Arc<AtomicUsize>) {
            let calls = Arc::new(AtomicUsize::new(0));
            (
                Self {
                    interfaces: Ok(interfaces),
                    calls: Arc::clone(&calls),
                },
                calls,
            )
        }
        fn failure(err: AddressError) -> (Self, Arc<AtomicUsize>) {
            let calls = Arc::new(AtomicUsize::new(0));
            (
                Self {
                    interfaces: Err(err),
                    calls: Arc::clone(&calls),
                },
                calls,
            )
        }
    }
    impl RawInterfaceSource for Raw {
        fn enumerate(&self) -> Result<Vec<RawInterfaceAddress>, AddressError> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            match &self.interfaces {
                Ok(interfaces) => Ok(interfaces.clone()),
                Err(AddressError::Enumeration(io_err)) => Err(AddressError::Enumeration(
                    io::Error::new(io_err.kind(), io_err.to_string()),
                )),
            }
        }
    }
    struct Route {
        route: Option<Ipv4Addr>,
        calls: Arc<AtomicUsize>,
    }
    impl Route {
        fn new(route: Option<Ipv4Addr>) -> (Self, Arc<AtomicUsize>) {
            let calls = Arc::new(AtomicUsize::new(0));
            (
                Self {
                    route,
                    calls: Arc::clone(&calls),
                },
                calls,
            )
        }
    }
    impl RouteIpv4Source for Route {
        fn route_ipv4(&self) -> Option<Ipv4Addr> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            self.route
        }
    }

    #[test]
    fn production_source_path_uses_the_real_classifier_and_route_probe_seam() {
        let temporary = TempDir::new();
        identity(temporary.path());
        let (raw, _) = Raw::success(vec![]);
        let (route, _) = Route::new(Some(Ipv4Addr::new(10, 0, 0, 2)));
        let response =
            mint_pairing_from_sources(temporary.path(), &request(), 1, &raw, &route).expect("mint");
        let link = spl_core::pairlink::parse(&response.pair_link).expect("link parses");
        let spl_core::pairlink::ParsedPairLink::Direct(link) = link else {
            panic!("production path emits direct link");
        };
        let blob =
            spl_core::crockford::decode(response.pair_link.split('#').nth(1).expect("fragment"))
                .expect("blob");
        assert_eq!(blob[0], 0x04);
        assert_eq!(link.candidates[0].host, "10.0.0.2");
    }

    fn home_request(home: Ipv4Addr) -> MintRequest {
        MintRequest {
            configured_home: ConfiguredHomeDecision {
                address: Some(home),
                state: ConfiguredHomeState::None,
            },
            ..request()
        }
    }

    fn overlay(interface: &str, address: Ipv4Addr) -> RawInterfaceAddress {
        RawInterfaceAddress {
            interface: interface.into(),
            address: IpAddr::V4(address),
        }
    }

    fn link_blob(pair_link: &str) -> Vec<u8> {
        spl_core::crockford::decode(pair_link.split('#').nth(1).expect("fragment"))
            .expect("pair-link bytes")
    }

    fn link_hosts(pair_link: &str) -> Vec<String> {
        let spl_core::pairlink::ParsedPairLink::Direct(link) =
            spl_core::pairlink::parse(pair_link).expect("pair-link parses")
        else {
            panic!("direct link");
        };
        assert!(
            link.candidates
                .iter()
                .all(|candidate| candidate.port == spl_core::DEFAULT_DIRECT_PORT)
        );
        link.candidates
            .into_iter()
            .map(|candidate| candidate.host)
            .collect()
    }

    #[test]
    fn configured_home_mint_carries_the_hosts_vpn_addresses() {
        let temporary = TempDir::new();
        identity(temporary.path());
        let home = Ipv4Addr::new(192, 168, 1, 7);

        let (raw, raw_calls) = Raw::success(vec![
            overlay("en0", Ipv4Addr::new(192, 168, 1, 7)),
            overlay("utun4", Ipv4Addr::new(10, 8, 0, 2)),
        ]);
        let (route, _) = Route::new(None);
        let minted =
            mint_pairing_from_sources(temporary.path(), &home_request(home), 1, &raw, &route)
                .expect("home plus VPN mints");
        assert_eq!(raw_calls.load(Ordering::SeqCst), 1);
        assert_eq!(link_blob(&minted.pair_link)[0], 0x05);
        assert_eq!(link_hosts(&minted.pair_link), ["192.168.1.7", "10.8.0.2"]);

        let (raw, _) = Raw::success(vec![
            overlay("utun4", Ipv4Addr::new(10, 8, 0, 2)),
            overlay("utun5", Ipv4Addr::new(10, 9, 0, 2)),
        ]);
        let (route, _) = Route::new(None);
        let minted = mint_pairing_from_sources(
            temporary.path(),
            &home_request(Ipv4Addr::new(10, 8, 0, 2)),
            1,
            &raw,
            &route,
        )
        .expect("VPN home mints");
        assert_eq!(link_hosts(&minted.pair_link), ["10.8.0.2", "10.9.0.2"]);

        let (raw, _) = Raw::success(
            (2..7)
                .map(|last| overlay(&format!("utun{last}"), Ipv4Addr::new(10, 8, 0, last)))
                .collect(),
        );
        let (route, _) = Route::new(None);
        let minted =
            mint_pairing_from_sources(temporary.path(), &home_request(home), 1, &raw, &route)
                .expect("home plus five VPN addresses mints");
        assert_eq!(
            link_hosts(&minted.pair_link),
            ["192.168.1.7", "10.8.0.2", "10.8.0.3", "10.8.0.4"]
        );
    }

    #[test]
    fn configured_home_without_vpn_or_enumeration_keeps_the_single_address_link() {
        let temporary = TempDir::new();
        identity(temporary.path());
        let home = Ipv4Addr::new(192, 168, 1, 7);
        let (lan_only, _) = Raw::success(vec![
            overlay("en0", Ipv4Addr::new(192, 168, 1, 7)),
            overlay("en1", Ipv4Addr::new(192, 168, 1, 8)),
        ]);
        let (failed, failed_calls) =
            Raw::failure(AddressError::Enumeration(io::Error::other("denied")));
        for (source, label) in [(&lan_only, "no VPN"), (&failed, "failed enumeration")] {
            let (route, _) = Route::new(None);
            let outcome = mint_pairing_from_sources_detailed(
                temporary.path(),
                &home_request(home),
                1,
                source,
                &route,
            );
            assert!(outcome.diagnostic.is_none(), "{label}");
            let minted = outcome.result.expect(label);
            let blob = link_blob(&minted.pair_link);
            assert_eq!(blob[0], 0x04, "{label}");
            let mut nonce = [0_u8; 16];
            nonce.copy_from_slice(&blob[8..24]);
            let mut prefix = [0_u8; 16];
            prefix.copy_from_slice(&blob[24..40]);
            assert_eq!(blob.len(), 40, "{label}");
            assert_eq!(
                minted.pair_link,
                encode_configured_home_pair_link(
                    home,
                    nonce,
                    prefix,
                    spl_core::DEFAULT_DIRECT_PORT
                ),
                "{label}: byte-identical single-address home link"
            );
        }
        assert_eq!(failed_calls.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn same_machine_mint_stays_a_single_loopback_link_with_home_and_vpn() {
        let temporary = TempDir::new();
        identity(temporary.path());
        let request = MintRequest {
            same_machine: Some(true),
            hardened_loopback: true,
            ..home_request(Ipv4Addr::new(192, 168, 1, 7))
        };
        let (raw, _) = Raw::success(vec![overlay("utun4", Ipv4Addr::new(10, 8, 0, 2))]);
        let (route, _) = Route::new(None);
        let minted = mint_pairing_from_sources(temporary.path(), &request, 1, &raw, &route)
            .expect("same-machine mint");
        assert_eq!(link_blob(&minted.pair_link)[0], 0x04);
        assert_eq!(link_hosts(&minted.pair_link), ["127.0.0.1"]);
    }

    #[test]
    fn snapshot_mint_keeps_every_ipv4_candidate_including_public_and_drops_only_ipv6() {
        // Public IPv4 addresses are as valid a direct-pairing candidate as a
        // private one — no LAN-only allow-list (removed 2026-09-18 by
        // operator approval). The only structural exclusion left
        // is type: a direct pair link is IPv4-only, so the ULA (IPv6)
        // endpoint is still dropped for that reason alone.
        let temporary = TempDir::new();
        identity(temporary.path());
        let response = mint_pairing_from_snapshot(
            temporary.path(),
            &request(),
            1,
            &PairingSnapshot {
                endpoints: vec![
                    LocalEndpoint {
                        ip: IpAddr::V4(Ipv4Addr::new(8, 8, 8, 8)),
                        scope: EndpointScope::Lan,
                    },
                    LocalEndpoint {
                        ip: IpAddr::V4(Ipv4Addr::new(172, 32, 0, 1)),
                        scope: EndpointScope::Lan,
                    },
                    LocalEndpoint {
                        ip: "fd00::2".parse().expect("ULA"),
                        scope: EndpointScope::Ula,
                    },
                    LocalEndpoint {
                        ip: IpAddr::V4(Ipv4Addr::new(10, 0, 0, 2)),
                        scope: EndpointScope::Lan,
                    },
                ],
                route_ipv4: Some(Ipv4Addr::new(192, 168, 1, 9)),
            },
        )
        .expect("allowed candidate mints");
        let spl_core::pairlink::ParsedPairLink::Direct(link) =
            spl_core::pairlink::parse(&response.pair_link).expect("public parser")
        else {
            panic!("direct link")
        };
        assert_eq!(
            link.candidates
                .iter()
                .map(|candidate| candidate.host.as_str())
                .collect::<Vec<_>>(),
            ["8.8.8.8", "172.32.0.1", "10.0.0.2"]
        );
    }

    #[test]
    fn response_json_omits_empty_endpoints_and_relay_access_but_preserves_present() {
        let response = spl_core::PairResponse {
            client_cert: "cert".into(),
            ca_chain: vec!["ca".into()],
            instance_id: "id".into(),
            home_label: "home".into(),
            fingerprint: "sha256:fp".into(),
            home_attestation: None,
            local_endpoints: None,
            relay_access: None,
        };
        let empty_json = pair_response_json(&response, None).expect("json");
        assert!(empty_json.get("local_endpoints").is_none());
        assert!(empty_json.get("relay_access").is_none());
        assert_eq!(empty_json["home_label"], "home");

        let with_endpoints = spl_core::PairResponse {
            local_endpoints: Some(json!([])),
            ..response.clone()
        };
        let endpoints_json = pair_response_json(&with_endpoints, None).expect("json");
        assert_eq!(endpoints_json["local_endpoints"], json!([]));
        assert!(endpoints_json.get("relay_access").is_none());

        let snapshot = RelayAccessSnapshot {
            protocol_version: 2,
            status: "ready".to_string(),
            relay_origin: "https://relay.example".to_string(),
            instance_id: "inst-123".to_string(),
            device_token: "tok-abc".to_string(),
            expires_at: "2026-09-07T12:00:00Z".to_string(),
        };
        let snapshot_json = pair_response_json(&response, Some(&snapshot)).expect("json");
        assert!(snapshot_json.get("local_endpoints").is_none());
        assert_eq!(snapshot_json["relay_access"]["protocol_version"], 2);
        assert_eq!(snapshot_json["relay_access"]["status"], "ready");
        assert_eq!(
            snapshot_json["relay_access"]["relay_origin"],
            "https://relay.example"
        );
        assert_eq!(snapshot_json["relay_access"]["device_token"], "tok-abc");

        let both_json = pair_response_json(&with_endpoints, Some(&snapshot)).expect("json");
        assert_eq!(both_json["local_endpoints"], json!([]));
        assert_eq!(both_json["relay_access"]["device_token"], "tok-abc");
    }

    #[test]
    fn ceremony_consumes_once_and_refuses_a_role_it_no_longer_pairs() {
        let temporary = TempDir::new();
        identity(temporary.path());
        let store = NonceStore::new(temporary.path());
        store
            .add("valid".into(), "phone".into(), "phone".into(), false, 1)
            .expect("valid nonce");
        let request = pair_request();
        let ca_bytes = fs::read(temporary.path().join("link/ca/cert.pem")).expect("CA bytes");
        let response = complete_pairing(
            temporary.path(),
            CeremonyRequest {
                request: &request,
                nonce: "valid",
                local_endpoints: None,
                relay_access: None,
            },
            2,
        )
        .expect("complete pairing");
        assert_eq!(
            response.ca_chain,
            vec![String::from_utf8(ca_bytes).expect("CA PEM")]
        );
        assert!(response.fingerprint.starts_with("sha256:"));
        assert!(store.peek("valid").expect("burned nonce").used);
        assert_eq!(
            complete_pairing(
                temporary.path(),
                CeremonyRequest {
                    request: &request,
                    nonce: "valid",
                    local_endpoints: None,
                    relay_access: None,
                },
                2,
            )
            .expect_err("reused nonce refused")
            .status(),
            410
        );

        // A nonce minted before the peer role was retired may still be live.
        for relay in [false, true] {
            let nonce = if relay {
                "retired-relay"
            } else {
                "retired-direct"
            };
            mint_nonce(&store, nonce, "peer", relay);
            let before = AuthorizationLedger::new(temporary.path()).snapshot().len();
            let error = complete_pairing(
                temporary.path(),
                CeremonyRequest {
                    request: &request,
                    nonce,
                    local_endpoints: None,
                    relay_access: None,
                },
                2,
            )
            .expect_err("retired role refuses");
            assert_eq!(error.status(), 400, "{nonce}");
            assert_eq!(
                error.detail().as_deref(),
                Some("role is invalid"),
                "{nonce}"
            );
            assert!(store.peek(nonce).expect("nonce").used, "{nonce}");
            assert_eq!(
                AuthorizationLedger::new(temporary.path()).snapshot().len(),
                before,
                "{nonce} wrote a ledger entry"
            );
        }
    }

    #[test]
    fn ceremony_ledger_entry_uses_the_home_instance() {
        let temporary = TempDir::new();
        let expected_instance_id = identity(temporary.path());
        let store = NonceStore::new(temporary.path());
        store
            .add("ledger".into(), "phone".into(), "phone".into(), false, 1)
            .expect("nonce");
        let request = pair_request();
        let response = complete_pairing(
            temporary.path(),
            CeremonyRequest {
                request: &request,
                nonce: "ledger",
                local_endpoints: None,
                relay_access: None,
            },
            2,
        )
        .expect("ceremony");
        let entry = AuthorizationLedger::new(temporary.path())
            .get(&response.fingerprint)
            .expect("ledger entry");
        assert_eq!(entry.instance_id, expected_instance_id);
    }

    fn pair_request_with(fields: serde_json::Map<String, Value>) -> spl_core::PairRequest {
        let mut request = pair_request();
        request.additional_fields = fields;
        request
    }

    fn mint_nonce(store: &NonceStore, nonce: &str, role: &str, relay: bool) {
        if relay {
            store
                .add_relay(nonce.to_owned(), "phone".into(), role.to_owned(), 1)
                .expect("relay nonce");
        } else {
            store
                .add(nonce.into(), "phone".into(), role.into(), false, 1)
                .expect("direct nonce");
        }
    }

    #[test]
    fn ceremony_pairing_identity_presence_is_accepted_for_every_role_and_carrier() {
        use crate::pairing_identity::Platform;

        let roles = ["", "phone", "observer"];
        let presence = [
            ("neither", json!({}), "", None),
            (
                "label",
                json!({"client_label": "studio-mac"}),
                "studio-mac",
                None,
            ),
            (
                "platform",
                json!({"platform": "linux"}),
                "",
                Some(Platform::Linux),
            ),
            (
                "both",
                json!({"client_label": "studio-mac", "platform": "macos"}),
                "studio-mac",
                Some(Platform::Macos),
            ),
        ];
        for relay in [false, true] {
            for role in roles {
                for (name, fields, expected_label, expected_platform) in &presence {
                    let temporary = TempDir::new();
                    identity(temporary.path());
                    let store = NonceStore::new(temporary.path());
                    let nonce = format!("{role}-{}-{name}", if relay { "relay" } else { "direct" });
                    mint_nonce(&store, &nonce, role, relay);
                    let request = pair_request_with(fields.as_object().expect("object").clone());
                    let result = complete_pairing(
                        temporary.path(),
                        CeremonyRequest {
                            request: &request,
                            nonce: &nonce,
                            local_endpoints: None,
                            relay_access: None,
                        },
                        2,
                    );
                    let response = result.expect("ceremony succeeds");
                    assert!(store.peek(&nonce).expect("nonce").used);
                    let entry = AuthorizationLedger::new(temporary.path())
                        .get(&response.fingerprint)
                        .expect("ledger entry");
                    assert_eq!(entry.client_label, *expected_label);
                    assert_eq!(entry.platform, *expected_platform);
                }
            }
        }
    }

    #[test]
    fn ceremony_pairing_identity_invalid_fields_are_ignored() {
        let oversize = "é".repeat(127);
        assert_eq!(oversize.len(), 254);
        let accepted = "é".repeat(126) + "a";
        assert_eq!(accepted.len(), 253);
        let invalid = [
            json!({"client_label": 1}),
            json!({"client_label": ""}),
            json!({"client_label": oversize}),
            json!({"platform": "plan9"}),
            json!({"platform": ""}),
            json!({"platform": true}),
        ];
        for relay in [false, true] {
            for role in ["", "phone", "observer"] {
                for fields in &invalid {
                    let temporary = TempDir::new();
                    identity(temporary.path());
                    let store = NonceStore::new(temporary.path());
                    let nonce = format!("invalid-{role}-{}", if relay { "r" } else { "d" });
                    mint_nonce(&store, &nonce, role, relay);
                    let request = pair_request_with(fields.as_object().expect("object").clone());
                    let response = complete_pairing(
                        temporary.path(),
                        CeremonyRequest {
                            request: &request,
                            nonce: &nonce,
                            local_endpoints: None,
                            relay_access: None,
                        },
                        2,
                    )
                    .expect("invalid pairing identity hints are ignored and ceremony succeeds");
                    assert!(store.peek(&nonce).expect("consumed nonce").used);
                    let entry = AuthorizationLedger::new(temporary.path())
                        .get(&response.fingerprint)
                        .expect("ledger entry");
                    assert_eq!(entry.client_label, "");
                    assert_eq!(entry.platform, None);
                }
            }
        }

        let temporary = TempDir::new();
        identity(temporary.path());
        let store = NonceStore::new(temporary.path());
        mint_nonce(&store, "len-253", "phone", false);
        let accepted_request = pair_request_with(object_fields(json!({"client_label": accepted})));
        let response = complete_pairing(
            temporary.path(),
            CeremonyRequest {
                request: &accepted_request,
                nonce: "len-253",
                local_endpoints: None,
                relay_access: None,
            },
            2,
        )
        .expect("253-byte client_label is accepted");
        let entry = AuthorizationLedger::new(temporary.path())
            .get(&response.fingerprint)
            .expect("ledger entry");
        assert_eq!(entry.client_label.len(), 253);
    }

    fn object_fields(value: Value) -> serde_json::Map<String, Value> {
        value.as_object().expect("object").clone()
    }

    #[test]
    fn ceremony_ledger_write_failure_after_consume_preserves_pre_ceremony_bytes() {
        let temporary = TempDir::new();
        identity(temporary.path());
        let store = NonceStore::new(temporary.path());
        store
            .add(
                "write-fail".into(),
                "phone".into(),
                "phone".into(),
                false,
                1,
            )
            .expect("nonce");
        let ledger_path = temporary.path().join("link/authorized_clients.json");
        fs::write(&ledger_path, "[]").expect("empty ledger");
        let before = fs::read(&ledger_path).expect("pre-ceremony bytes");
        fs::create_dir(format!("{}.lock", ledger_path.display()))
            .expect("lock sidecar as directory blocks ledger mutation");
        let request = pair_request_with(object_fields(json!({
            "client_label": "studio",
            "platform": "linux"
        })));
        let error = complete_pairing(
            temporary.path(),
            CeremonyRequest {
                request: &request,
                nonce: "write-fail",
                local_endpoints: None,
                relay_access: None,
            },
            2,
        )
        .expect_err("ledger write fails");
        assert_eq!(error.status(), 500);
        assert_eq!(error.reason(), "internal_error");
        assert!(store.peek("write-fail").expect("consumed nonce").used);
        assert_eq!(fs::read(&ledger_path).expect("post-ceremony bytes"), before);
    }

    struct VarTmpDir(std::path::PathBuf);

    impl VarTmpDir {
        fn new() -> Self {
            let sequence = SEQUENCE.fetch_add(1, Ordering::Relaxed);
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("clock")
                .as_nanos();
            let path =
                Path::new("/var/tmp").join(format!("solstone-pairing-lock-{nanos}-{sequence}"));
            fs::create_dir_all(&path).expect("/var/tmp journal creates");
            Self(path)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for VarTmpDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn ceremony(
        root: &Path,
        nonce: &str,
        request: &spl_core::PairRequest,
    ) -> Result<spl_core::PairResponse, PairingError> {
        complete_pairing(
            root,
            CeremonyRequest {
                request,
                nonce,
                local_endpoints: None,
                relay_access: None,
            },
            2,
        )
    }

    fn ledger_rows(root: &Path) -> Vec<Value> {
        let bytes = fs::read(root.join("link/authorized_clients.json")).expect("ledger");
        serde_json::from_slice::<Value>(&bytes)
            .expect("ledger JSON")
            .as_array()
            .expect("array")
            .clone()
    }

    #[test]
    fn same_nonce_second_ceremony_waits_on_authorization_lock_then_sees_spent_nonce() {
        let temporary = VarTmpDir::new();
        identity(temporary.path());
        let store = NonceStore::new(temporary.path());
        store
            .add("shared".into(), "phone".into(), "phone".into(), false, 1)
            .expect("nonce");
        let ledger_path = temporary.path().join("link/authorized_clients.json");
        fs::write(&ledger_path, "[]").expect("empty ledger");
        let winner = pair_request_with(object_fields(json!({
            "client_label": "winner",
            "platform": "linux"
        })));
        let loser = pair_request_with(object_fields(json!({
            "client_label": "loser",
            "platform": "ios"
        })));
        let held =
            hold_lock(&ledger_path, LockOptions::default()).expect("hold authorization lock");
        let root = temporary.path().to_path_buf();
        let (started_tx, started_rx) = mpsc::channel();
        let (finished_tx, finished_rx) = mpsc::channel();
        let worker = thread::spawn(move || {
            started_tx.send(()).unwrap();
            finished_tx
                .send(ceremony(&root, "shared", &winner))
                .unwrap();
        });
        started_rx.recv().unwrap();
        assert!(
            finished_rx
                .recv_timeout(Duration::from_millis(100))
                .is_err(),
            "first ceremony completed before the authorization lock dropped"
        );
        drop(held);
        let response = finished_rx
            .recv_timeout(Duration::from_secs(60))
            .unwrap()
            .expect("winner commits after lock drop");
        worker.join().unwrap();
        assert!(
            store
                .peek("shared")
                .expect("spent nonce still readable")
                .used
        );
        let second = ceremony(temporary.path(), "shared", &loser).expect_err("spent nonce");
        assert_eq!(second.status(), 410);
        let rows = ledger_rows(temporary.path());
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["fingerprint"], response.fingerprint);
        assert_eq!(rows[0]["client_label"], "winner");
        assert_eq!(rows[0]["platform"], "linux");
        assert_ne!(rows[0]["client_label"], "loser");
        assert!(
            store.peek("shared").is_none(),
            "the second consume collects the spent nonce"
        );
    }

    fn cross_nonce_both_commit(first_relay: bool, second_relay: bool) {
        let temporary = VarTmpDir::new();
        identity(temporary.path());
        let store = NonceStore::new(temporary.path());
        mint_nonce(&store, "first", "phone", first_relay);
        mint_nonce(&store, "second", "phone", second_relay);
        let first_request = pair_request_with(object_fields(json!({
            "client_label": "alpha",
            "platform": "linux"
        })));
        let second_request = pair_request_with(object_fields(json!({
            "client_label": "beta",
            "platform": "ios"
        })));
        let barrier = Arc::new(Barrier::new(2));
        let root = temporary.path().to_path_buf();
        let first_root = root.clone();
        let second_root = root;
        let first_barrier = Arc::clone(&barrier);
        let first = thread::spawn(move || {
            first_barrier.wait();
            ceremony(&first_root, "first", &first_request)
        });
        let second = thread::spawn(move || {
            barrier.wait();
            ceremony(&second_root, "second", &second_request)
        });
        let first = first.join().unwrap().expect("first ceremony");
        let second = second.join().unwrap().expect("second ceremony");
        assert_ne!(first.fingerprint, second.fingerprint);
        let rows = ledger_rows(temporary.path());
        assert_eq!(rows.len(), 2);
        let labels: Vec<&str> = rows
            .iter()
            .map(|row| row["client_label"].as_str().expect("label"))
            .collect();
        assert!(
            labels.contains(&"alpha"),
            "winner metadata intact: {labels:?}"
        );
        assert!(
            labels.contains(&"beta"),
            "loser does not upsert over winner: {labels:?}"
        );
        let platforms: Vec<&str> = rows
            .iter()
            .map(|row| row["platform"].as_str().expect("platform"))
            .collect();
        assert!(platforms.contains(&"linux"));
        assert!(platforms.contains(&"ios"));
    }

    #[test]
    fn cross_nonce_direct_direct_both_commit() {
        cross_nonce_both_commit(false, false);
    }

    #[test]
    fn cross_nonce_relay_relay_both_commit() {
        cross_nonce_both_commit(true, true);
    }

    #[test]
    fn cross_nonce_direct_relay_both_commit() {
        cross_nonce_both_commit(false, true);
    }

    #[test]
    fn pair_start_diagnostics_emitted_on_address_refusals_and_source_errors() {
        let temporary = TempDir::new();
        identity(temporary.path());

        // Case (a): docker0 dropped, eth0 dropped (link-local — the one
        // class of IPv4 that is still never a candidate), en0 admitted
        // ULA, no route.
        let raw_a = vec![
            RawInterfaceAddress {
                interface: "docker0".into(),
                address: IpAddr::V4(Ipv4Addr::new(172, 17, 0, 1)),
            },
            RawInterfaceAddress {
                interface: "eth0".into(),
                address: IpAddr::V4(Ipv4Addr::new(169, 254, 1, 1)),
            },
            RawInterfaceAddress {
                interface: "en0".into(),
                address: "fd00::1".parse().expect("ULA"),
            },
        ];
        let (raw_source_a, raw_calls_a) = Raw::success(raw_a.clone());
        let (route_source_a, route_calls_a) = Route::new(None);
        let outcome_a = mint_pairing_from_sources_detailed(
            temporary.path(),
            &request(),
            1,
            &raw_source_a,
            &route_source_a,
        );
        assert_eq!(raw_calls_a.load(Ordering::SeqCst), 1);
        assert_eq!(route_calls_a.load(Ordering::SeqCst), 1);
        let err_a = outcome_a.result.unwrap_err();
        assert_eq!(err_a.status(), 400);
        assert_eq!(err_a.reason(), "pairing_request_invalid");
        assert_eq!(
            err_a.detail().as_deref(),
            Some("no usable local address is available for pairing")
        );
        let diag_a = outcome_a
            .diagnostic
            .expect("diagnostic emitted for case (a)");
        assert_eq!(
            diag_a,
            "pair-start address failed: kind=no_candidates saved_home=none interfaces=[docker0:172.17.0.1:dropped,eth0:169.254.1.1:dropped,en0:fd00::1:ula] route=none candidates=[]"
        );

        // Case (b): eth0 dropped (link-local), route also link-local.
        let raw_b = vec![RawInterfaceAddress {
            interface: "eth0".into(),
            address: IpAddr::V4(Ipv4Addr::new(169, 254, 1, 1)),
        }];
        let (raw_source_b, raw_calls_b) = Raw::success(raw_b);
        let (route_source_b, route_calls_b) = Route::new(Some(Ipv4Addr::new(169, 254, 1, 1)));
        let outcome_b = mint_pairing_from_sources_detailed(
            temporary.path(),
            &request(),
            1,
            &raw_source_b,
            &route_source_b,
        );
        assert_eq!(raw_calls_b.load(Ordering::SeqCst), 1);
        assert_eq!(route_calls_b.load(Ordering::SeqCst), 1);
        let err_b = outcome_b.result.unwrap_err();
        assert_eq!(err_b.status(), 400);
        assert_eq!(err_b.reason(), "pairing_request_invalid");
        assert_eq!(
            err_b.detail().as_deref(),
            Some("no usable local address is available for pairing")
        );
        let diag_b = outcome_b
            .diagnostic
            .expect("diagnostic emitted for case (b)");
        // Link-local is still never a candidate — it is the one class of
        // IPv4 `is_usable_ipv4` itself excludes, unrelated to the removed
        // private/public allow-list. The disallowed-address kind stays for
        // a caller that encodes candidates the resolver did not filter
        // (e.g. the unspecified address); the builder test in
        // `addresses.rs` covers its wording.
        assert_eq!(
            diag_b,
            "pair-start address failed: kind=no_candidates saved_home=none interfaces=[eth0:169.254.1.1:dropped] route=169.254.1.1 candidates=[]"
        );

        // Case (c): interface enumeration error.
        let (raw_source_c, raw_calls_c) = Raw::failure(AddressError::Enumeration(
            io::Error::other("permission denied"),
        ));
        let (route_source_c, route_calls_c) = Route::new(None);
        let outcome_c = mint_pairing_from_sources_detailed(
            temporary.path(),
            &request(),
            1,
            &raw_source_c,
            &route_source_c,
        );
        assert_eq!(raw_calls_c.load(Ordering::SeqCst), 1);
        assert_eq!(route_calls_c.load(Ordering::SeqCst), 0);
        let err_c = outcome_c.result.unwrap_err();
        assert_eq!(err_c.status(), 500);
        assert_eq!(err_c.reason(), "internal_error");
        assert_eq!(err_c.detail().as_deref(), None);
        let diag_c = outcome_c
            .diagnostic
            .expect("diagnostic emitted for case (c)");
        assert_eq!(
            diag_c,
            "pair-start address failed: kind=enumeration_error saved_home=none interfaces=[] route=not_probed candidates=[] error=\"could not enumerate local interfaces: permission denied\""
        );

        // Negative twin 1: invalid role with case (a) raw inputs produces no diagnostic.
        let (raw_source_neg, raw_calls_neg) = Raw::success(raw_a);
        let (route_source_neg, route_calls_neg) = Route::new(None);
        let neg_request = MintRequest {
            role: "admin".into(),
            ..request()
        };
        let outcome_neg = mint_pairing_from_sources_detailed(
            temporary.path(),
            &neg_request,
            1,
            &raw_source_neg,
            &route_source_neg,
        );
        assert!(outcome_neg.diagnostic.is_none());
        assert_eq!(raw_calls_neg.load(Ordering::SeqCst), 1);
        assert_eq!(route_calls_neg.load(Ordering::SeqCst), 1);
        let err_neg = outcome_neg.result.unwrap_err();
        assert_eq!(err_neg.status(), 400);
        assert_eq!(err_neg.reason(), "pairing_request_invalid");
        assert_eq!(err_neg.detail().as_deref(), Some("role is invalid"));

        // Negative twin 2: successful mint produces no diagnostic.
        let (raw_ok, _) = Raw::success(vec![]);
        let (route_ok, _) = Route::new(Some(Ipv4Addr::new(10, 0, 0, 2)));
        let outcome_ok =
            mint_pairing_from_sources_detailed(temporary.path(), &request(), 1, &raw_ok, &route_ok);
        assert!(outcome_ok.diagnostic.is_none());
        assert!(outcome_ok.result.is_ok());
    }

    #[test]
    fn pair_start_diagnostics_reflect_configured_home_state_accurately() {
        let cases = [
            (None, ConfiguredHomeState::None, "none"),
            (
                Some(r#"{"pairing":{"home_address":"10.0.0.2:9000","direct_port":7657}}"#),
                ConfiguredHomeState::WrongPort,
                "wrong_port",
            ),
            (
                Some(r#"{"pairing":{"home_address":"home.example:7657"}}"#),
                ConfiguredHomeState::NotIpv4HostPort,
                "not_ipv4_host_port",
            ),
            (
                Some(r#"{"pairing":{"home_address":12345}}"#),
                ConfiguredHomeState::NotIpv4HostPort,
                "not_ipv4_host_port",
            ),
            (
                Some(r#"{"pairing":{"home_address":"169.254.1.1:7657"}}"#),
                ConfiguredHomeState::NotAllowedDirect,
                "not_allowed_direct",
            ),
        ];

        for (config_content, expected_state, expected_token) in cases {
            let temporary = TempDir::new();
            identity(temporary.path());
            if let Some(content) = config_content {
                fs::create_dir_all(temporary.path().join("config")).expect("config dir");
                fs::write(temporary.path().join("config/journal.json"), content)
                    .expect("config write");
            }
            let decision = read_configured_home(temporary.path());
            assert_eq!(decision.state, expected_state);

            let req = MintRequest {
                configured_home: decision,
                ..request()
            };
            let (raw, _) = Raw::success(vec![]);
            let (route, _) = Route::new(None);
            let outcome =
                mint_pairing_from_sources_detailed(temporary.path(), &req, 1, &raw, &route);
            let diag = outcome.diagnostic.expect("diagnostic for refusal");
            assert!(
                diag.contains(&format!("saved_home={expected_token}")),
                "expected saved_home={expected_token} in diag: {diag}"
            );
        }

        // Test config_unreadable state classification and diagnostic formatting
        let temporary = TempDir::new();
        identity(temporary.path());
        fs::create_dir_all(temporary.path().join("config")).expect("config dir");
        fs::write(temporary.path().join("config/journal.json"), b"corrupt").expect("config write");
        let decision = read_configured_home(temporary.path());
        assert_eq!(decision.state, ConfiguredHomeState::ConfigUnreadable);

        fs::remove_file(temporary.path().join("config/journal.json"))
            .expect("remove corrupt config");
        let req = MintRequest {
            configured_home: decision,
            ..request()
        };
        let (raw, _) = Raw::success(vec![]);
        let (route, _) = Route::new(None);
        let outcome = mint_pairing_from_sources_detailed(temporary.path(), &req, 1, &raw, &route);
        let diag = outcome.diagnostic.expect("diagnostic for refusal");
        assert!(
            diag.contains("saved_home=config_unreadable"),
            "expected saved_home=config_unreadable in diag: {diag}"
        );
    }

    #[test]
    fn an_invalid_direct_port_hides_the_configured_home_and_fails_the_mint() {
        let cases = [
            (r#""10.0.0.2""#, ConfiguredHomeState::NotIpv4HostPort),
            ("12345", ConfiguredHomeState::NotIpv4HostPort),
            (r#""10.0.0.2:7657""#, ConfiguredHomeState::None),
            (r#""home.example:7657""#, ConfiguredHomeState::None),
        ];
        let temporary = TempDir::new();
        identity(temporary.path());
        fs::create_dir_all(temporary.path().join("config")).expect("config dir");
        for (saved, expected_state) in cases {
            fs::write(
                temporary.path().join("config/journal.json"),
                format!(r#"{{"pairing":{{"home_address":{saved},"direct_port":0}}}}"#),
            )
            .expect("config write");
            let decision = read_configured_home(temporary.path());
            assert_eq!(decision.address, None, "{saved}");
            assert_eq!(decision.state, expected_state, "{saved}");

            let minted = mint_pairing_from_snapshot(
                temporary.path(),
                &MintRequest {
                    configured_home: decision,
                    ..request()
                },
                1,
                &PairingSnapshot::default(),
            );
            assert!(
                matches!(minted, Err(PairingError::JournalConfig)),
                "{saved}: {minted:?}"
            );
        }
    }

    #[test]
    fn pairing_response_home_label_matches_mark_words_from_jid_and_not_hardcoded() {
        let temporary = TempDir::new();
        let instance_id = identity(temporary.path());
        let expected_label = crate::mark::mark_words_from_jid(&instance_id).unwrap();
        let store = NonceStore::new(temporary.path());
        store
            .add(
                "test-nonce".into(),
                "phone".into(),
                "phone".into(),
                false,
                1,
            )
            .expect("nonce");
        let ledger_path = temporary.path().join("link/authorized_clients.json");
        fs::write(&ledger_path, "[]").expect("empty ledger");
        let req = pair_request_with(object_fields(json!({
            "client_label": "client",
            "platform": "linux"
        })));
        let response = ceremony(temporary.path(), "test-nonce", &req).expect("ceremony succeeds");
        assert_eq!(response.home_label, expected_label);
        assert_ne!(response.home_label, "solstone");
        assert_ne!(response.home_label, "Home");
    }
}

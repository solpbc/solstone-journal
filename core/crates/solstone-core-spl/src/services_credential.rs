// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Accountless services-issued SPL relay credential client, validator, and
//! pre-write relay admission probe.

use std::fmt;
use std::io::Read;
use std::time::{Duration, Instant};

use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use solstone_core_sol_link::ca::LocalCa;
use solstone_core_sol_link::committed::CommittedIdentity;
use solstone_core_sol_link::home_reach::sign_spl_credential_assertion;
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

use crate::private_link::{DEFAULT_RELAY_URL, relay_audience};
use crate::relay_access::{DEVICE_RENEWAL_HEADER, build_isolated_ureq_agent, decode_base64url};

/// Offer the free private network on installs and upgrades. Owner intent controls activation.
pub const FREE_PRIVATE_NETWORK_DEFAULT: bool = true;

/// Canonical `iss` claim on services-issued relay credentials.
pub const SERVICES_CREDENTIAL_ISSUER: &str = "services.solstone.app";

/// Default base URL for services credential issuance.
pub const DEFAULT_SERVICES_PORTAL_URL: &str = "https://services.solstone.app";

/// Minimum accepted lifetime (`exp - iat`) for a services-issued relay credential.
pub const MIN_FREE_CREDENTIAL_TTL_SECONDS: i64 = 3_600;

/// Maximum accepted lifetime (`exp - iat`) for a services-issued relay credential.
pub const MAX_FREE_CREDENTIAL_TTL_SECONDS: i64 = 86_400;

/// Maximum accepted response body size from `POST /reach/spl/credential`.
pub const MAX_ISSUER_RESPONSE_BYTES: u64 = 16 * 1024;

/// Maximum accepted response body size from `POST /token/access` probe.
const MAX_RELAY_PROBE_RESPONSE_BYTES: u64 = 64 * 1024;

/// Upper bound on server-supplied `Retry-After` delays (6 hours).
pub const MAX_RETRY_AFTER_SECS: u64 = 6 * 3600;

/// Maximum accepted `allow.conns` value.
pub const MAX_ALLOW_CONNS: u64 = 64;

/// Maximum accepted `allow.bytes` value (10 TB).
pub const MAX_ALLOW_BYTES: u64 = 10_000_000_000_000;

/// Interactive `POST /private-link/enable` timeout for services issuance.
pub const FREE_CREDENTIAL_INTERACTIVE_TIMEOUT: Duration = Duration::from_secs(8);

/// Background renewal timeout for services issuance.
pub const FREE_CREDENTIAL_BACKGROUND_TIMEOUT: Duration = Duration::from_secs(30);

/// Interactive `POST /private-link/enable` timeout for pre-write relay probe.
pub const RELAY_ADMISSION_INTERACTIVE_TIMEOUT: Duration = Duration::from_secs(5);

/// Background renewal timeout for pre-write relay probe.
pub const RELAY_ADMISSION_BACKGROUND_TIMEOUT: Duration = Duration::from_secs(15);

/// Whether the free private network feature switch is enabled in this process.
#[must_use]
pub fn free_private_network_enabled() -> bool {
    match std::env::var("SOL_FREE_PRIVATE_NETWORK") {
        Ok(value) => match value.trim().to_ascii_lowercase().as_str() {
            "1" | "true" => true,
            "0" | "false" => false,
            _ => FREE_PRIVATE_NETWORK_DEFAULT,
        },
        Err(_) => FREE_PRIVATE_NETWORK_DEFAULT,
    }
}

/// Configured services portal base URL (without trailing slash).
#[must_use]
pub fn services_portal_url() -> String {
    std::env::var("SERVICES_PORTAL_URL")
        .ok()
        .map(|value| value.trim().trim_end_matches('/').to_owned())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| DEFAULT_SERVICES_PORTAL_URL.to_owned())
}

/// Relay URL eligible for automatic legacy-to-free migration (defaulting to
/// sol pbc's hosted relay, overrideable explicitly for staging/tests).
#[must_use]
pub fn free_migration_relay_url() -> String {
    std::env::var("SOL_FREE_MIGRATION_RELAY_URL")
        .ok()
        .map(|value| value.trim().trim_end_matches('/').to_owned())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| DEFAULT_RELAY_URL.to_owned())
}

/// Canonicalize a relay URL for default-relay comparison: lowercased scheme and
/// authority, default port stripped (`:443` on `https`/`wss`, `:80` on `http`/`ws`),
/// and trailing slashes removed.
#[must_use]
pub fn normalize_relay_url(url: &str) -> String {
    let trimmed = url.trim().trim_end_matches('/');
    let Some((scheme_raw, rest)) = trimmed.split_once("://") else {
        return trimmed.to_ascii_lowercase();
    };
    let scheme = scheme_raw.to_ascii_lowercase();
    let (authority_raw, path_and_more) = match rest.find(['/', '?', '#']) {
        Some(index) => (&rest[..index], &rest[index..]),
        None => (rest, ""),
    };
    let authority_lower = authority_raw.to_ascii_lowercase();
    let default_port = match scheme.as_str() {
        "https" | "wss" => Some(":443"),
        "http" | "ws" => Some(":80"),
        _ => None,
    };
    let authority = default_port
        .and_then(|port| authority_lower.strip_suffix(port))
        .unwrap_or(authority_lower.as_str());
    let normalized_path = path_and_more.trim_end_matches('/');
    format!("{scheme}://{authority}{normalized_path}")
}

/// True only when the journal's configured relay matches the hosted migration
/// relay (excluding custom or self-hosted relays).
#[must_use]
pub fn is_sol_pbc_default_relay(configured_relay_url: &str, migration_relay_url: &str) -> bool {
    !configured_relay_url.trim().is_empty()
        && normalize_relay_url(configured_relay_url) == normalize_relay_url(migration_relay_url)
}

/// Expected `aud` claim for a relay credential targeting `relay_base_url`.
#[must_use]
pub fn expected_relay_audience(relay_base_url: &str) -> String {
    if let Ok(value) = std::env::var("SOL_LINK_RELAY_ISSUER") {
        let trimmed = value.trim();
        if !trimmed.is_empty() {
            return trimmed.to_owned();
        }
    }
    relay_audience(relay_base_url)
}

/// Compute the `sha256:<hex>` fingerprint of the journal CA's SubjectPublicKeyInfo DER.
#[must_use]
pub fn ca_spki_fingerprint(ca: &LocalCa) -> String {
    format!("sha256:{:x}", Sha256::digest(ca.spki_der()))
}

/// Validated claims of a services-issued SPL relay credential.
///
/// `Debug` redacts instance/key identifiers and `jti` so they do not enter logs.
#[derive(Clone, PartialEq, Eq)]
pub struct FreeCredentialClaims {
    pub iss: String,
    pub sub: String,
    pub aud: String,
    pub instance_id: String,
    pub ca_fp: String,
    pub iat: i64,
    pub exp: i64,
    pub jti: String,
    pub allow_conns: u64,
    pub allow_bytes: u64,
}

impl fmt::Debug for FreeCredentialClaims {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FreeCredentialClaims")
            .field("iss", &self.iss)
            .field("sub", &"<redacted>")
            .field("aud", &self.aud)
            .field("instance_id", &"<redacted>")
            .field("ca_fp", &"<redacted>")
            .field("iat", &self.iat)
            .field("exp", &self.exp)
            .field("jti", &"<redacted>")
            .field("allow_conns", &self.allow_conns)
            .field("allow_bytes", &self.allow_bytes)
            .finish()
    }
}

/// Classification of an on-disk SPL service credential.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TokenKind {
    Free(FreeCredentialClaims),
    Legacy,
}

/// A validated services-issued relay credential returned by `POST /reach/spl/credential`.
///
/// `Debug` redacts the raw credential so it never enters logs.
#[derive(Clone, PartialEq, Eq)]
pub struct IssuedFreeCredential {
    pub credential: String,
    pub expires_at: String,
    pub claims: FreeCredentialClaims,
}

impl fmt::Debug for IssuedFreeCredential {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("IssuedFreeCredential")
            .field("credential", &"<redacted>")
            .field("expires_at", &self.expires_at)
            .field("exp", &self.claims.exp)
            .field("iat", &self.claims.iat)
            .finish()
    }
}

/// Class-only failure from `POST /reach/spl/credential` or credential validation.
///
/// Neither `Debug` nor `Display` ever includes credentials, assertions, prior
/// tokens, instance IDs, or response bodies.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FreeCredentialError {
    Proof,
    MalformedRequest,
    AssertionRejected,
    AbusePaused,
    RateLimited { retry_after_secs: u64 },
    NewHomesPaused { retry_after_secs: u64 },
    ServiceUnavailable { retry_after_secs: u64 },
    Unreachable,
    InvalidResponse(&'static str),
}

impl fmt::Debug for FreeCredentialError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Proof => f.write_str("FreeCredentialError::Proof"),
            Self::MalformedRequest => f.write_str("FreeCredentialError::MalformedRequest"),
            Self::AssertionRejected => f.write_str("FreeCredentialError::AssertionRejected"),
            Self::AbusePaused => f.write_str("FreeCredentialError::AbusePaused"),
            Self::RateLimited { retry_after_secs } => f
                .debug_struct("RateLimited")
                .field("retry_after_secs", retry_after_secs)
                .finish(),
            Self::NewHomesPaused { retry_after_secs } => f
                .debug_struct("NewHomesPaused")
                .field("retry_after_secs", retry_after_secs)
                .finish(),
            Self::ServiceUnavailable { retry_after_secs } => f
                .debug_struct("ServiceUnavailable")
                .field("retry_after_secs", retry_after_secs)
                .finish(),
            Self::Unreachable => f.write_str("FreeCredentialError::Unreachable"),
            Self::InvalidResponse(reason) => {
                f.debug_tuple("InvalidResponse").field(reason).finish()
            }
        }
    }
}

impl fmt::Display for FreeCredentialError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Proof => f.write_str("could not sign home-reach credential assertion"),
            Self::MalformedRequest => f.write_str("services rejected malformed credential request"),
            Self::AssertionRejected => f.write_str("services rejected credential assertion"),
            Self::AbusePaused => f.write_str("services paused reach for this home"),
            Self::RateLimited { retry_after_secs } => {
                write!(
                    f,
                    "services rate limited credential request ({retry_after_secs}s)"
                )
            }
            Self::NewHomesPaused { retry_after_secs } => {
                write!(f, "services paused new enrollments ({retry_after_secs}s)")
            }
            Self::ServiceUnavailable { retry_after_secs } => {
                write!(
                    f,
                    "services credential issuer unavailable ({retry_after_secs}s)"
                )
            }
            Self::Unreachable => f.write_str("services credential issuer unreachable"),
            Self::InvalidResponse(reason) => {
                write!(f, "services returned invalid credential response: {reason}")
            }
        }
    }
}

impl std::error::Error for FreeCredentialError {}

/// Outcome of probing relay admission via `POST /token/access`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RelayAdmissionProbeResult {
    /// Relay admitted the credential (`HTTP 200`).
    Admitted,
    /// Relay explicitly refused the home as suspended or revoked (structured JSON `HTTP 403`).
    Suspended,
    /// Non-200 response other than structured suspension (e.g. rollout `401`, WAF `403`, `503`).
    Transient { status: u16 },
    /// Transport error, timeout, or invalid relay origin.
    Unreachable,
}

fn is_strict_base64url(segment: &str) -> bool {
    !segment.is_empty()
        && segment
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

fn parse_jwt_parts(token: &str) -> Option<(Map<String, Value>, Map<String, Value>)> {
    let mut parts = token.split('.');
    let header_b64 = parts.next()?;
    let payload_b64 = parts.next()?;
    let sig_b64 = parts.next()?;
    if parts.next().is_some() {
        return None;
    }
    if !is_strict_base64url(header_b64)
        || !is_strict_base64url(payload_b64)
        || !is_strict_base64url(sig_b64)
    {
        return None;
    }
    let header_bytes = decode_base64url(header_b64)?;
    let payload_bytes = decode_base64url(payload_b64)?;
    let Value::Object(header) = serde_json::from_slice::<Value>(&header_bytes).ok()? else {
        return None;
    };
    let Value::Object(payload) = serde_json::from_slice::<Value>(&payload_bytes).ok()? else {
        return None;
    };
    Some((header, payload))
}

fn parse_strict_free_claims(
    header: &Map<String, Value>,
    payload: &Map<String, Value>,
) -> Result<FreeCredentialClaims, &'static str> {
    let mut header_keys: Vec<&str> = header.keys().map(String::as_str).collect();
    header_keys.sort_unstable();
    if header_keys != ["alg", "kid", "typ"] {
        return Err("unexpected header keys");
    }
    if header.get("alg").and_then(Value::as_str) != Some("EdDSA") {
        return Err("invalid header alg");
    }
    if header.get("typ").and_then(Value::as_str) != Some("spl-reach+jwt") {
        return Err("invalid header typ");
    }
    if !header
        .get("kid")
        .and_then(Value::as_str)
        .is_some_and(|kid| !kid.is_empty())
    {
        return Err("missing header kid");
    }

    let mut payload_keys: Vec<&str> = payload.keys().map(String::as_str).collect();
    payload_keys.sort_unstable();
    let expected_keys = [
        "allow",
        "aud",
        "ca_fp",
        "exp",
        "iat",
        "instance_id",
        "iss",
        "jti",
        "scope",
        "sub",
    ];
    if payload_keys != expected_keys {
        return Err("unexpected payload keys");
    }

    let iss = payload
        .get("iss")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .ok_or("missing iss")?
        .to_owned();
    let sub = payload
        .get("sub")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .ok_or("missing sub")?
        .to_owned();
    let aud = payload
        .get("aud")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .ok_or("missing aud")?
        .to_owned();
    if payload.get("scope").and_then(Value::as_str) != Some("session.listen") {
        return Err("invalid scope");
    }
    let instance_id = payload
        .get("instance_id")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .ok_or("missing instance_id")?
        .to_owned();
    let ca_fp = payload
        .get("ca_fp")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .ok_or("missing ca_fp")?
        .to_owned();
    let jti = payload
        .get("jti")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .ok_or("missing jti")?
        .to_owned();
    let iat = payload
        .get("iat")
        .and_then(Value::as_i64)
        .filter(|v| *v > 0)
        .ok_or("invalid iat")?;
    let exp = payload
        .get("exp")
        .and_then(Value::as_i64)
        .ok_or("invalid exp")?;

    let allow = payload
        .get("allow")
        .and_then(Value::as_object)
        .ok_or("invalid allow")?;
    let mut allow_keys: Vec<&str> = allow.keys().map(String::as_str).collect();
    allow_keys.sort_unstable();
    if allow_keys != ["bytes", "conns", "v"] {
        return Err("unexpected allow keys");
    }
    if allow.get("v").and_then(Value::as_u64) != Some(1) {
        return Err("invalid allow.v");
    }
    let allow_conns = allow
        .get("conns")
        .and_then(Value::as_u64)
        .filter(|v| (1..=MAX_ALLOW_CONNS).contains(v))
        .ok_or("invalid allow.conns")?;
    let allow_bytes = allow
        .get("bytes")
        .and_then(Value::as_u64)
        .filter(|v| (1..=MAX_ALLOW_BYTES).contains(v))
        .ok_or("invalid allow.bytes")?;

    Ok(FreeCredentialClaims {
        iss,
        sub,
        aud,
        instance_id,
        ca_fp,
        iat,
        exp,
        jti,
        allow_conns,
        allow_bytes,
    })
}

/// Classify a stored service token without checking expiry.
///
/// Returns `Some(TokenKind::Free(claims))` when `iss == expected_issuer` and
/// the token conforms to the strict services credential schema, `Some(TokenKind::Legacy)`
/// for any other decodable JWT object, and `None` for undecodable or malformed
/// tokens (preserving legacy `Trigger::Undecodable` recovery).
#[must_use]
pub fn classify_service_token(token: &str, expected_issuer: &str) -> Option<TokenKind> {
    let (header, payload) = parse_jwt_parts(token)?;
    if payload.get("iss").and_then(Value::as_str) == Some(expected_issuer) {
        let claims = parse_strict_free_claims(&header, &payload).ok()?;
        let lifetime = claims.exp.checked_sub(claims.iat)?;
        if !(MIN_FREE_CREDENTIAL_TTL_SECONDS..=MAX_FREE_CREDENTIAL_TTL_SECONDS).contains(&lifetime)
        {
            return None;
        }
        return Some(TokenKind::Free(claims));
    }
    // Confirm the token carries minimal decodable JWT structure before calling it legacy.
    if header.get("kid").and_then(Value::as_str).is_some()
        && payload.get("iat").and_then(Value::as_i64).is_some()
        && payload.get("exp").and_then(Value::as_i64).is_some()
    {
        return Some(TokenKind::Legacy);
    }
    None
}

/// Strictly validate a newly issued services relay credential before storing it.
///
/// Intentionally does not verify the Ed25519 signature or fetch relay JWKS:
/// the journal trusts the HTTPS response from `services.solstone.app`, and the
/// relay verifies the signature against `REACH_ISSUER_JWKS`.
pub fn validate_free_credential(
    token: &str,
    expected_instance_id: &str,
    expected_ca_fp: &str,
    expected_issuer: &str,
    expected_audience: &str,
    body_expires_at: Option<&str>,
    now_unix: i64,
) -> Result<FreeCredentialClaims, FreeCredentialError> {
    let (header, payload) =
        parse_jwt_parts(token).ok_or(FreeCredentialError::InvalidResponse("malformed jwt"))?;
    let claims = parse_strict_free_claims(&header, &payload)
        .map_err(FreeCredentialError::InvalidResponse)?;

    if claims.iss != expected_issuer {
        return Err(FreeCredentialError::InvalidResponse("iss mismatch"));
    }
    if claims.instance_id != expected_instance_id {
        return Err(FreeCredentialError::InvalidResponse("instance_id mismatch"));
    }
    if claims.sub != format!("home:{expected_instance_id}") {
        return Err(FreeCredentialError::InvalidResponse("sub mismatch"));
    }
    if claims.aud != expected_audience {
        return Err(FreeCredentialError::InvalidResponse("aud mismatch"));
    }
    if claims.ca_fp != expected_ca_fp {
        return Err(FreeCredentialError::InvalidResponse("ca_fp mismatch"));
    }
    let lifetime = claims
        .exp
        .checked_sub(claims.iat)
        .ok_or(FreeCredentialError::InvalidResponse("exp overflow"))?;
    if !(MIN_FREE_CREDENTIAL_TTL_SECONDS..=MAX_FREE_CREDENTIAL_TTL_SECONDS).contains(&lifetime) {
        return Err(FreeCredentialError::InvalidResponse("ttl out of bounds"));
    }
    if claims.iat > now_unix.saturating_add(60) {
        return Err(FreeCredentialError::InvalidResponse("iat in future"));
    }
    if claims.exp <= now_unix {
        return Err(FreeCredentialError::InvalidResponse("already expired"));
    }
    if let Some(expires_at) = body_expires_at {
        let parsed = OffsetDateTime::parse(expires_at, &Rfc3339)
            .map_err(|_| FreeCredentialError::InvalidResponse("invalid expires_at"))?;
        if parsed.unix_timestamp() != claims.exp || parsed.nanosecond() != 0 {
            return Err(FreeCredentialError::InvalidResponse("expires_at mismatch"));
        }
    }
    Ok(claims)
}

fn parse_retry_after(header_value: Option<&str>, default_secs: u64) -> u64 {
    header_value
        .and_then(|raw| raw.trim().parse::<u64>().ok())
        .map(|secs| secs.clamp(1, MAX_RETRY_AFTER_SECS))
        .unwrap_or(default_secs)
}

fn json_error_field(body: &[u8]) -> Option<String> {
    serde_json::from_slice::<Value>(body)
        .ok()
        .and_then(|val| val.get("error").and_then(Value::as_str).map(str::to_owned))
}

/// Request a fresh 24h Ed25519 SPL relay credential from `POST /reach/spl/credential`.
///
/// Includes `prior` only when supplied AND classified as a services-issued
/// credential (never sends a legacy relay-issued token as `prior`).
#[allow(clippy::too_many_arguments)]
pub fn request_free_credential(
    portal_base_url: &str,
    committed: &CommittedIdentity,
    relay_base_url: &str,
    expected_issuer: &str,
    prior: Option<&str>,
    now_unix: i64,
    timeout: Duration,
) -> Result<IssuedFreeCredential, FreeCredentialError> {
    let started = Instant::now();
    let assertion = sign_spl_credential_assertion(committed, now_unix)
        .map_err(|_| FreeCredentialError::Proof)?;
    let ca_fp = ca_spki_fingerprint(committed.ca());
    let expected_aud = expected_relay_audience(relay_base_url);

    let mut payload = json!({
        "instance_id": committed.instance_id(),
        "ca_pubkey": assertion.ca_pubkey_pem,
        "assertion": assertion.compact,
    });
    if let Some(prior_token) = prior
        && matches!(
            classify_service_token(prior_token, expected_issuer),
            Some(TokenKind::Free(_))
        )
    {
        payload["prior"] = Value::String(prior_token.to_owned());
    }
    let body_str = serde_json::to_string(&payload).map_err(|_| FreeCredentialError::Proof)?;

    let url = format!(
        "{}/reach/spl/credential",
        portal_base_url.trim_end_matches('/')
    );
    let agent = build_isolated_ureq_agent(timeout);
    let response = agent
        .post(&url)
        .header("Content-Type", "application/json")
        .header("User-Agent", "")
        .send(body_str)
        .map_err(|_| FreeCredentialError::Unreachable)?;

    let status = response.status().as_u16();
    let retry_after_header = response
        .headers()
        .get("retry-after")
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);

    let mut body_bytes = Vec::new();
    let mut reader = response
        .into_body()
        .into_reader()
        .take(MAX_ISSUER_RESPONSE_BYTES + 1);
    reader
        .read_to_end(&mut body_bytes)
        .map_err(|_| FreeCredentialError::Unreachable)?;
    if body_bytes.len() as u64 > MAX_ISSUER_RESPONSE_BYTES {
        return Err(FreeCredentialError::InvalidResponse("response too large"));
    }

    match status {
        200 => {
            let parsed: Value = serde_json::from_slice(&body_bytes)
                .map_err(|_| FreeCredentialError::InvalidResponse("non-json 200 body"))?;
            let obj = parsed
                .as_object()
                .ok_or(FreeCredentialError::InvalidResponse("200 body not object"))?;
            let credential = obj
                .get("credential")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .ok_or(FreeCredentialError::InvalidResponse("missing credential"))?
                .to_owned();
            let expires_at = obj
                .get("expires_at")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .ok_or(FreeCredentialError::InvalidResponse("missing expires_at"))?
                .to_owned();
            let validation_now = now_unix.saturating_add(started.elapsed().as_secs() as i64);
            let claims = validate_free_credential(
                &credential,
                committed.instance_id(),
                &ca_fp,
                expected_issuer,
                &expected_aud,
                Some(&expires_at),
                validation_now,
            )?;
            Ok(IssuedFreeCredential {
                credential,
                expires_at,
                claims,
            })
        }
        400 => Err(FreeCredentialError::MalformedRequest),
        401 => Err(FreeCredentialError::AssertionRejected),
        403 => {
            if json_error_field(&body_bytes).as_deref() == Some("refused") {
                Err(FreeCredentialError::AbusePaused)
            } else {
                Err(FreeCredentialError::ServiceUnavailable {
                    retry_after_secs: parse_retry_after(retry_after_header.as_deref(), 60),
                })
            }
        }
        429 => Err(FreeCredentialError::RateLimited {
            retry_after_secs: parse_retry_after(retry_after_header.as_deref(), 60),
        }),
        503 => {
            if json_error_field(&body_bytes).as_deref() == Some("new_homes_paused") {
                Err(FreeCredentialError::NewHomesPaused {
                    retry_after_secs: parse_retry_after(retry_after_header.as_deref(), 300),
                })
            } else {
                Err(FreeCredentialError::ServiceUnavailable {
                    retry_after_secs: parse_retry_after(retry_after_header.as_deref(), 60),
                })
            }
        }
        _ => Err(FreeCredentialError::Unreachable),
    }
}

/// Probe relay admission via `POST /token/access` before committing a newly
/// issued free credential to disk, distinguishing structured operator suspension
/// (`403` JSON `instance revoked` / `instance suspended`) from transient errors.
pub fn probe_relay_admission(
    relay_origin: &str,
    service_token: &str,
    timeout: Duration,
) -> RelayAdmissionProbeResult {
    let Ok(window_url) = crate::pair_window_client::pair_window_registration_url(relay_origin)
    else {
        return RelayAdmissionProbeResult::Unreachable;
    };
    let Some(base) = window_url.strip_suffix("/session/pair-window") else {
        return RelayAdmissionProbeResult::Unreachable;
    };
    let url = format!(
        "{}/token/access",
        base.replacen("wss://", "https://", 1)
            .replacen("ws://", "http://", 1)
    );
    let Ok(request_body) = serde_json::to_string(&json!({ "service_token": service_token })) else {
        return RelayAdmissionProbeResult::Unreachable;
    };
    let agent = build_isolated_ureq_agent(timeout);
    let Ok(response) = agent
        .post(&url)
        .header("Content-Type", "application/json")
        .header("User-Agent", "")
        .header(DEVICE_RENEWAL_HEADER.0, DEVICE_RENEWAL_HEADER.1)
        .send(request_body)
    else {
        return RelayAdmissionProbeResult::Unreachable;
    };

    let status = response.status().as_u16();
    let mut body_bytes = Vec::new();
    let mut reader = response
        .into_body()
        .into_reader()
        .take(MAX_RELAY_PROBE_RESPONSE_BYTES + 1);
    if reader.read_to_end(&mut body_bytes).is_err() {
        return RelayAdmissionProbeResult::Unreachable;
    }
    if body_bytes.len() as u64 > MAX_RELAY_PROBE_RESPONSE_BYTES {
        return RelayAdmissionProbeResult::Transient { status };
    }

    match status {
        200 => RelayAdmissionProbeResult::Admitted,
        403 => match json_error_field(&body_bytes).as_deref() {
            Some("instance revoked") | Some("instance suspended") => {
                RelayAdmissionProbeResult::Suspended
            }
            _ => RelayAdmissionProbeResult::Transient { status: 403 },
        },
        other => RelayAdmissionProbeResult::Transient { status: other },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn b64u(bytes: &[u8]) -> String {
        const CHARS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
        let mut out = String::new();
        for chunk in bytes.chunks(3) {
            let mut b = (chunk[0] as u32) << 16;
            if chunk.len() > 1 {
                b |= (chunk[1] as u32) << 8;
            }
            if chunk.len() > 2 {
                b |= chunk[2] as u32;
            }
            out.push(CHARS[((b >> 18) & 0x3F) as usize] as char);
            out.push(CHARS[((b >> 12) & 0x3F) as usize] as char);
            if chunk.len() > 1 {
                out.push(CHARS[((b >> 6) & 0x3F) as usize] as char);
            }
            if chunk.len() > 2 {
                out.push(CHARS[(b & 0x3F) as usize] as char);
            }
        }
        out
    }

    fn make_jwt(header: &Value, payload: &Value) -> String {
        format!(
            "{}.{}.{}",
            b64u(&serde_json::to_vec(header).unwrap()),
            b64u(&serde_json::to_vec(payload).unwrap()),
            b64u(b"synthetic-ed25519-signature-bytes")
        )
    }

    fn valid_header() -> Value {
        json!({ "alg": "EdDSA", "typ": "spl-reach+jwt", "kid": "reach-2026-12" })
    }

    fn valid_payload(now: i64) -> Value {
        json!({
            "iss": SERVICES_CREDENTIAL_ISSUER,
            "sub": "home:inst-123",
            "aud": "link.solstone.app",
            "scope": "session.listen",
            "instance_id": "inst-123",
            "ca_fp": "sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
            "iat": now,
            "exp": now + 86_400,
            "jti": "cred-jti-1",
            "allow": { "v": 1, "conns": 16, "bytes": 10_737_418_240_u64 }
        })
    }

    fn rfc3339_utc(unix: i64) -> String {
        OffsetDateTime::from_unix_timestamp(unix)
            .unwrap()
            .format(&Rfc3339)
            .unwrap()
    }

    #[test]
    fn normalize_and_default_relay_matching_handles_case_port_and_slash() {
        assert!(is_sol_pbc_default_relay(
            "https://Link.Solstone.App:443/",
            DEFAULT_RELAY_URL
        ));
        assert!(is_sol_pbc_default_relay(
            "https://link.solstone.app",
            "https://link.solstone.app/"
        ));
        assert!(!is_sol_pbc_default_relay(
            "https://relay.selfhosted.example",
            DEFAULT_RELAY_URL
        ));
        assert!(!is_sol_pbc_default_relay(
            "https://link.solstone.app:8443",
            DEFAULT_RELAY_URL
        ));
    }

    #[test]
    fn validate_free_credential_accepts_canonical_vector_and_rejects_every_violation() {
        let now = 1_796_900_000_i64;
        let ca_fp = "sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
        let valid = make_jwt(&valid_header(), &valid_payload(now));
        let exp_str = rfc3339_utc(now + 86_400);

        let claims = validate_free_credential(
            &valid,
            "inst-123",
            ca_fp,
            SERVICES_CREDENTIAL_ISSUER,
            "link.solstone.app",
            Some(&exp_str),
            now,
        )
        .expect("canonical vector validates");
        assert_eq!(claims.allow_conns, 16);
        assert_eq!(claims.allow_bytes, 10_737_418_240);
        assert!(matches!(
            classify_service_token(&valid, SERVICES_CREDENTIAL_ISSUER),
            Some(TokenKind::Free(_))
        ));

        // Redacted Debug never leaks raw credential or sensitive claim identifiers.
        let claims_debug = format!("{claims:?}");
        assert!(!claims_debug.contains(&claims.instance_id));
        assert!(!claims_debug.contains(&claims.sub));
        assert!(!claims_debug.contains(&claims.ca_fp));
        assert!(!claims_debug.contains(&claims.jti));
        let issued = IssuedFreeCredential {
            credential: valid.clone(),
            expires_at: exp_str.clone(),
            claims,
        };
        let debug = format!("{issued:?}");
        assert!(!debug.contains(&valid));
        assert!(debug.contains("<redacted>"));

        // Mutated credential rejections:
        let mutations: Vec<(&str, Value, Value, Option<String>)> = vec![
            (
                "wrong alg",
                json!({ "alg": "RS256", "typ": "spl-reach+jwt", "kid": "k1" }),
                valid_payload(now),
                None,
            ),
            (
                "wrong typ",
                json!({ "alg": "EdDSA", "typ": "JWT", "kid": "k1" }),
                valid_payload(now),
                None,
            ),
            (
                "extra header key",
                json!({ "alg": "EdDSA", "typ": "spl-reach+jwt", "kid": "k1", "x": 1 }),
                valid_payload(now),
                None,
            ),
            (
                "wrong instance_id",
                valid_header(),
                {
                    let mut p = valid_payload(now);
                    p["instance_id"] = json!("inst-other");
                    p["sub"] = json!("home:inst-other");
                    p
                },
                None,
            ),
            (
                "wrong ca_fp",
                valid_header(),
                {
                    let mut p = valid_payload(now);
                    p["ca_fp"] = json!(
                        "sha256:ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff"
                    );
                    p
                },
                None,
            ),
            (
                "wrong iss",
                valid_header(),
                {
                    let mut p = valid_payload(now);
                    p["iss"] = json!("evil.example");
                    p
                },
                None,
            ),
            (
                "wrong aud",
                valid_header(),
                {
                    let mut p = valid_payload(now);
                    p["aud"] = json!("other-relay.example");
                    p
                },
                None,
            ),
            (
                "wrong scope",
                valid_header(),
                {
                    let mut p = valid_payload(now);
                    p["scope"] = json!("session.dial");
                    p
                },
                None,
            ),
            (
                "extra payload claim",
                valid_header(),
                {
                    let mut p = valid_payload(now);
                    p["extra"] = json!(true);
                    p
                },
                None,
            ),
            (
                "ttl < 3600",
                valid_header(),
                {
                    let mut p = valid_payload(now);
                    p["exp"] = json!(now + 3_599);
                    p
                },
                None,
            ),
            (
                "ttl > 86400",
                valid_header(),
                {
                    let mut p = valid_payload(now);
                    p["exp"] = json!(now + 86_401);
                    p
                },
                None,
            ),
            (
                "iat > now + 60",
                valid_header(),
                {
                    let mut p = valid_payload(now);
                    p["iat"] = json!(now + 61);
                    p["exp"] = json!(now + 61 + 86_400);
                    p
                },
                None,
            ),
            (
                "exp <= now",
                valid_header(),
                {
                    let mut p = valid_payload(now - 86_400);
                    p["exp"] = json!(now);
                    p
                },
                None,
            ),
            (
                "allow.bytes == 0",
                valid_header(),
                {
                    let mut p = valid_payload(now);
                    p["allow"]["bytes"] = json!(0);
                    p
                },
                None,
            ),
            (
                "allow.conns == 0",
                valid_header(),
                {
                    let mut p = valid_payload(now);
                    p["allow"]["conns"] = json!(0);
                    p
                },
                None,
            ),
            (
                "allow.conns == 65",
                valid_header(),
                {
                    let mut p = valid_payload(now);
                    p["allow"]["conns"] = json!(65);
                    p
                },
                None,
            ),
            (
                "fractional expires_at",
                valid_header(),
                valid_payload(now),
                Some("2026-12-11T12:00:00.500Z".to_owned()),
            ),
        ];

        for (label, hdr, pay, exp_override) in mutations {
            let jwt = make_jwt(&hdr, &pay);
            let res = validate_free_credential(
                &jwt,
                "inst-123",
                ca_fp,
                SERVICES_CREDENTIAL_ISSUER,
                "link.solstone.app",
                exp_override.as_deref(),
                now,
            );
            assert!(res.is_err(), "expected rejection for {label}");
        }
    }

    #[test]
    fn classify_distinguishes_legacy_and_undecodable_tokens() {
        let legacy = make_jwt(
            &json!({ "alg": "EdDSA", "kid": "relay-k1" }),
            &json!({
                "iss": "link.solstone.app",
                "sub": "home:inst-123",
                "aud": "spl-relay",
                "scope": "session.listen",
                "instance_id": "inst-123",
                "iat": 1_796_900_000_i64,
                "exp": 1_828_436_000_i64,
                "jti": "legacy-1",
                "pop": true
            }),
        );
        assert_eq!(
            classify_service_token(&legacy, SERVICES_CREDENTIAL_ISSUER),
            Some(TokenKind::Legacy)
        );
        assert_eq!(
            classify_service_token("not-a-jwt", SERVICES_CREDENTIAL_ISSUER),
            None
        );
    }

    #[test]
    fn vendored_issuer_wire_vectors_validate_and_redacted_debug_hides_secrets() {
        // Synthetic test-only issuer vectors (ephemeral test keys, never production).
        let instance_id = "d0e6c1a4-b8fd-8c63-aa1c-0fd5846bc454";
        let ca_fp = "sha256:5e9c35373690226d65c95a4aa7c6caebc27f84e5ffa62531f526ae253847181b";
        let assertion = "eyJhbGciOiJFUzI1NiIsInR5cCI6ImhvbWUtcmVhY2gifQ.eyJpc3MiOiJob21lOmQwZTZjMWE0LWI4ZmQtOGM2My1hYTFjLTBmZDU4NDZiYzQ1NCIsImF1ZCI6InNvbHN0b25lLXJlYWNoIiwic2NvcGUiOiJzcGwuY3JlZGVudGlhbCIsImluc3RhbmNlX2lkIjoiZDBlNmMxYTQtYjhmZC04YzYzLWFhMWMtMGZkNTg0NmJjNDU0IiwiaWF0IjoxNzk2OTQ3MDA0LCJleHAiOjE3OTY5NDcyNDQsImp0aSI6IjAxOWIwYTEwLTAwMDAtNzAwMC04MDAwLTAwMDAwMDAwMDAwMSJ9.E4kdDSIhKKm0YNjOxGJPckkyFNDvGoUaGiXP8yFRfk26ZQ1iCRcgNWaM9rwxLRiqoQYGWcwW288wNnMadxn0TA";
        let prod_key_a = "eyJhbGciOiJFZERTQSIsInR5cCI6InNwbC1yZWFjaCtqd3QiLCJraWQiOiJzcGwtcmVhY2gtZml4dHVyZS0yMDI2LTEyLWEifQ.eyJpc3MiOiJzZXJ2aWNlcy5zb2xzdG9uZS5hcHAiLCJzdWIiOiJob21lOmQwZTZjMWE0LWI4ZmQtOGM2My1hYTFjLTBmZDU4NDZiYzQ1NCIsImF1ZCI6Imxpbmsuc29sc3RvbmUuYXBwIiwic2NvcGUiOiJzZXNzaW9uLmxpc3RlbiIsImluc3RhbmNlX2lkIjoiZDBlNmMxYTQtYjhmZC04YzYzLWFhMWMtMGZkNTg0NmJjNDU0IiwiY2FfZnAiOiJzaGEyNTY6NWU5YzM1MzczNjkwMjI2ZDY1Yzk1YTRhYTdjNmNhZWJjMjdmODRlNWZmYTYyNTMxZjUyNmFlMjUzODQ3MTgxYiIsImlhdCI6MTc5Njk0NzAwNCwiZXhwIjoxNzk3MDMzNDA0LCJqdGkiOiIwMWEyNjI2My00Y2JlLTcyNTMtODJiNy00NzE0MDZlOTZkMmQiLCJhbGxvdyI6eyJ2IjoxLCJjb25ucyI6MTYsImJ5dGVzIjoxMDczNzQxODI0MH19.kISaObUGJf_wsF5kmT8dG83CiOBgaD8fwg3G0zWcXsirFLduYvUY3fMPXykikQdbCK53TraUfIw3todJR0HUAA";
        let prod_key_b = "eyJhbGciOiJFZERTQSIsInR5cCI6InNwbC1yZWFjaCtqd3QiLCJraWQiOiJzcGwtcmVhY2gtZml4dHVyZS0yMDI2LTEyLWIifQ.eyJpc3MiOiJzZXJ2aWNlcy5zb2xzdG9uZS5hcHAiLCJzdWIiOiJob21lOmQwZTZjMWE0LWI4ZmQtOGM2My1hYTFjLTBmZDU4NDZiYzQ1NCIsImF1ZCI6Imxpbmsuc29sc3RvbmUuYXBwIiwic2NvcGUiOiJzZXNzaW9uLmxpc3RlbiIsImluc3RhbmNlX2lkIjoiZDBlNmMxYTQtYjhmZC04YzYzLWFhMWMtMGZkNTg0NmJjNDU0IiwiY2FfZnAiOiJzaGEyNTY6NWU5YzM1MzczNjkwMjI2ZDY1Yzk1YTRhYTdjNmNhZWJjMjdmODRlNWZmYTYyNTMxZjUyNmFlMjUzODQ3MTgxYiIsImlhdCI6MTc5Njk0NzAwNCwiZXhwIjoxNzk3MDMzNDA0LCJqdGkiOiIwMWEyNjI2My00Y2MxLTc5NWItODljOS0wNjA3OWM4MjQ0MTYiLCJhbGxvdyI6eyJ2IjoxLCJjb25ucyI6MTYsImJ5dGVzIjoxMDczNzQxODI0MH19.YYFGSfF2NACF21xlxJM0kHPWoc8Mu9c4QV_P1XyVsJhmcxXwa5f-_JzDDBZygv7d0kFKyeENQjmvhgul4-0uBQ";
        let local_spl = "eyJhbGciOiJFZERTQSIsInR5cCI6InNwbC1yZWFjaCtqd3QiLCJraWQiOiJzcGwtcmVhY2gtZml4dHVyZS0yMDI2LTEyLWEifQ.eyJpc3MiOiJzZXJ2aWNlcy5zb2xzdG9uZS5hcHAiLCJzdWIiOiJob21lOmQwZTZjMWE0LWI4ZmQtOGM2My1hYTFjLTBmZDU4NDZiYzQ1NCIsImF1ZCI6InNwbC5sb2NhbCIsInNjb3BlIjoic2Vzc2lvbi5saXN0ZW4iLCJpbnN0YW5jZV9pZCI6ImQwZTZjMWE0LWI4ZmQtOGM2My1hYTFjLTBmZDU4NDZiYzQ1NCIsImNhX2ZwIjoic2hhMjU2OjVlOWMzNTM3MzY5MDIyNmQ2NWM5NWE0YWE3YzZjYWViYzI3Zjg0ZTVmZmE2MjUzMWY1MjZhZTI1Mzg0NzE4MWIiLCJpYXQiOjE3OTY5NDcwMDQsImV4cCI6MTc5NzAzMzQwNCwianRpIjoiMDFhMjYyNjMtNGNjMi03NDgzLWE2MGMtNTNiNzZmODYwZWFjIiwiYWxsb3ciOnsidiI6MSwiY29ubnMiOjE2LCJieXRlcyI6MTA3Mzc0MTgyNDB9fQ.vpen_Z0yEKTI0nMeh2AoiX_QXdqbmS4uLXJEDhKWgrrGo6C9qX8zFf6csCkYPbvRG5ZXWzoYNp41DKvjVyFWCw";
        let expires_at = "2026-12-11T23:56:44Z";
        let now = 1_796_947_010_i64;

        let assertion_claims =
            solstone_core_sol_link::home_reach::decode_service_enable_claims(assertion)
                .expect("vendored assertion claims decode");
        assert_eq!(assertion_claims["scope"], "spl.credential");
        assert_eq!(assertion_claims["instance_id"], instance_id);
        assert_eq!(assertion_claims["aud"], "solstone-reach");
        assert!(
            assertion_claims["jti"]
                .as_str()
                .is_some_and(|jti| !jti.is_empty())
        );
        for (cred, aud) in [
            (prod_key_a, "link.solstone.app"),
            (prod_key_b, "link.solstone.app"),
            (local_spl, "spl.local"),
        ] {
            let claims = validate_free_credential(
                cred,
                instance_id,
                ca_fp,
                SERVICES_CREDENTIAL_ISSUER,
                aud,
                Some(expires_at),
                now,
            )
            .expect("vendored wire vector validates");
            assert_eq!(claims.instance_id, instance_id);
            assert_eq!(claims.ca_fp, ca_fp);
            assert_eq!(claims.aud, aud);
            assert_eq!(claims.allow_conns, 16);
            assert_eq!(claims.allow_bytes, 10_737_418_240);
            assert_eq!(claims.exp - claims.iat, 86_400);
            assert_eq!(
                classify_service_token(cred, SERVICES_CREDENTIAL_ISSUER),
                Some(TokenKind::Free(claims.clone()))
            );
            let issued = IssuedFreeCredential {
                credential: cred.to_owned(),
                expires_at: expires_at.to_owned(),
                claims,
            };
            let dbg = format!("{issued:?}");
            assert!(!dbg.contains(cred), "Debug leaked credential");
            assert!(!dbg.contains("kISaObUG"), "Debug leaked signature bytes");
        }

        // Cross-audience must be rejected.
        assert!(
            validate_free_credential(
                local_spl,
                instance_id,
                ca_fp,
                SERVICES_CREDENTIAL_ISSUER,
                "link.solstone.app",
                Some(expires_at),
                now,
            )
            .is_err()
        );

        // FreeCredentialError Display and Debug must never carry token/assertion/instance strings.
        for err in [
            FreeCredentialError::Proof,
            FreeCredentialError::MalformedRequest,
            FreeCredentialError::AssertionRejected,
            FreeCredentialError::AbusePaused,
            FreeCredentialError::RateLimited {
                retry_after_secs: 60,
            },
            FreeCredentialError::NewHomesPaused {
                retry_after_secs: 300,
            },
            FreeCredentialError::ServiceUnavailable {
                retry_after_secs: 30,
            },
            FreeCredentialError::Unreachable,
            FreeCredentialError::InvalidResponse("aud mismatch"),
        ] {
            let formatted = format!("{err:?} {err}");
            assert!(!formatted.contains(instance_id));
            assert!(!formatted.contains("eyJ"));
        }
    }
}

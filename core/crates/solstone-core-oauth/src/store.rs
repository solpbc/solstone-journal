// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Reusable `0o600` atomic OAuth credential storage (`config/<service>-sign-in.json`),
//! 45-second `flock`-serialized rotating refresh with crash-durable renewal sidecar
//! (`config/<service>-sign-in.json.renewal`), and lock-free RFC 7009 revocation.

use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use solstone_core_journal_io::{AtomicWriteError, FileLock, LockError, LockOptions, hold_lock};
use solstone_core_sign_in_custody::Loaded;

use crate::atproto::{DpopKeyPair, DpopRequestError, send_with_dpop_nonce_retry};
use crate::registration::RegistrationMode;
use crate::ssrf::{
    HttpMethod, HttpRequest, HttpResponse, OAuthHttpClient, SsrfFetchError, validate_https_url,
};
use crate::{encode_form, extract_oauth_error_code};

pub const DEFAULT_LOCK_TIMEOUT: Duration = Duration::from_secs(45);
pub const REFRESH_TIMEOUT: Duration = Duration::from_secs(30);
pub const REVOKE_TIMEOUT: Duration = Duration::from_secs(10);
pub const DEFAULT_EXPIRATION_MARGIN_SECS: u64 = 300;

#[cfg(test)]
thread_local! {
    static TEST_NOW_SECS: std::cell::Cell<Option<u64>> = const { std::cell::Cell::new(None) };
    static TEST_LOCK_TIMEOUT: std::cell::Cell<Option<Duration>> = const { std::cell::Cell::new(None) };
    static TEST_FAIL_NEXT_PRIMARY_SAVE_AFTER_RENEWAL: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[cfg(test)]
pub fn with_test_now_secs<T>(now: u64, f: impl FnOnce() -> T) -> T {
    TEST_NOW_SECS.with(|cell| {
        let prev = cell.replace(Some(now));
        let out = f();
        cell.set(prev);
        out
    })
}

#[cfg(test)]
pub fn with_test_lock_timeout<T>(timeout: Duration, f: impl FnOnce() -> T) -> T {
    TEST_LOCK_TIMEOUT.with(|cell| {
        let prev = cell.replace(Some(timeout));
        let out = f();
        cell.set(prev);
        out
    })
}

#[cfg(test)]
pub fn arm_fail_next_primary_save_after_renewal() {
    TEST_FAIL_NEXT_PRIMARY_SAVE_AFTER_RENEWAL.with(|cell| cell.set(true));
}

pub fn now_unix_secs() -> u64 {
    #[cfg(test)]
    if let Some(now) = TEST_NOW_SECS.with(std::cell::Cell::get) {
        return now;
    }
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn effective_lock_options(timeout: Duration) -> LockOptions {
    #[cfg(test)]
    let timeout = TEST_LOCK_TIMEOUT
        .with(std::cell::Cell::get)
        .unwrap_or(timeout);
    LockOptions {
        mode: Some(0o600),
        timeout,
        ..Default::default()
    }
}

/// Validated lowercase service identifier used to construct safe `config/<service>-sign-in.json*` paths.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ServiceId(String);

impl ServiceId {
    /// Admit lowercase ASCII `[a-z0-9][a-z0-9_-]{0,63}` with no path separators or traversal.
    pub fn new(raw: impl Into<String>) -> Result<Self, CredentialError> {
        let value = raw.into();
        let bytes = value.as_bytes();
        if bytes.is_empty()
            || bytes.len() > 64
            || !(bytes[0].is_ascii_lowercase() || bytes[0].is_ascii_digit())
            || !bytes
                .iter()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'-' || *b == b'_')
        {
            return Err(CredentialError::InvalidServiceId);
        }
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// OAuth client registration metadata stored in `config/<service>-sign-in.json`.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClientRegistration {
    pub client_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_secret: Option<String>,
    pub mode: RegistrationMode,
    #[serde(default)]
    pub client_refused: bool,
}

impl fmt::Debug for ClientRegistration {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ClientRegistration")
            .field("client_id", &self.client_id)
            .field("has_client_secret", &self.client_secret.is_some())
            .field("mode", &self.mode)
            .field("client_refused", &self.client_refused)
            .finish()
    }
}

/// Persisted OAuth token payload. Never logs token strings in `Debug`.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OAuthTokens {
    pub access_token: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refresh_token: Option<String>,
    pub token_type: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<u64>,
    #[serde(default)]
    pub scopes: Vec<String>,
}

impl fmt::Debug for OAuthTokens {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("OAuthTokens")
            .field("token_type", &self.token_type)
            .field("has_refresh_token", &self.refresh_token.is_some())
            .field("expires_at", &self.expires_at)
            .field("scopes", &self.scopes)
            .finish_non_exhaustive()
    }
}

/// Root credential document stored atomically (`0o600`) at `config/<service>-sign-in.json`.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OAuthCredentialDoc {
    pub version: u32,
    pub service: String,
    pub epoch: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub issuer: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resource: Option<String>,
    pub token_endpoint: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revocation_endpoint: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub registration: Option<ClientRegistration>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dpop_key_pkcs8_b64: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dpop_nonce: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account_label: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tokens: Option<OAuthTokens>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub extra: BTreeMap<String, Value>,
}

impl fmt::Debug for OAuthCredentialDoc {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("OAuthCredentialDoc")
            .field("version", &self.version)
            .field("service", &self.service)
            .field("epoch", &self.epoch)
            .field("has_registration", &self.registration.is_some())
            .field("has_dpop_key", &self.dpop_key_pkcs8_b64.is_some())
            .field("has_tokens", &self.tokens.is_some())
            .finish_non_exhaustive()
    }
}

impl OAuthCredentialDoc {
    pub fn new(service: &ServiceId, token_endpoint: impl Into<String>) -> Self {
        Self {
            version: 1,
            service: service.as_str().to_owned(),
            epoch: 1,
            issuer: None,
            resource: None,
            token_endpoint: token_endpoint.into(),
            revocation_endpoint: None,
            registration: None,
            dpop_key_pkcs8_b64: None,
            dpop_nonce: None,
            subject: None,
            account_label: None,
            tokens: None,
            extra: BTreeMap::new(),
        }
    }

    pub fn validate_invariants(&self, expected_service: &ServiceId) -> bool {
        if self.version != 1
            || self.service != expected_service.as_str()
            || self.epoch == 0
            || self.token_endpoint.is_empty()
        {
            return false;
        }
        if let Some(tokens) = &self.tokens
            && (self.registration.is_none()
                || tokens.access_token.is_empty()
                || tokens.token_type.is_empty())
        {
            return false;
        }
        true
    }
}

/// Crash-durable renewal sidecar persisted at `config/<service>-sign-in.json.renewal` (`0o600`)
/// before overwriting `config/<service>-sign-in.json`, protecting single-use rotating refresh tokens.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct HeldRenewal {
    version: u32,
    service: String,
    epoch: u64,
    spent_refresh_token: String,
    tokens: OAuthTokens,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    dpop_nonce: Option<String>,
}

/// Result of reading a service's credential file.
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(clippy::large_enum_variant)]
pub enum LoadResult {
    Present(OAuthCredentialDoc),
    Absent,
    Unavailable,
    Unreadable,
}

/// Live token view returned to service callers.
#[derive(Clone, PartialEq, Eq)]
pub struct AccessTokenView {
    pub access_token: String,
    pub token_type: String,
    pub expires_at: Option<u64>,
    pub dpop_key_pkcs8_b64: Option<String>,
    pub dpop_nonce: Option<String>,
}

impl AccessTokenView {
    /// Format the outbound HTTP `Authorization` header with normalized scheme casing
    /// (e.g. `"bearer"` -> `"Bearer <access_token>"`).
    pub fn authorization_header(&self) -> String {
        format!(
            "{} {}",
            crate::client::normalize_token_type(&self.token_type),
            self.access_token
        )
    }
}

impl fmt::Debug for AccessTokenView {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("AccessTokenView")
            .field("token_type", &self.token_type)
            .field("expires_at", &self.expires_at)
            .field("has_dpop_key", &self.dpop_key_pkcs8_b64.is_some())
            .finish_non_exhaustive()
    }
}

/// Outcome of signing out of a stored service credential.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SignOutResult {
    /// `true` when remote revocation succeeded or no revocation endpoint / refresh token existed.
    pub revoked: bool,
}

/// Errors from credential storage, refresh, and sign-out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CredentialError {
    InvalidServiceId,
    SignInRequired,
    Storage(PathBuf),
    StoreUnavailable,
    Busy,
    Network,
    Unavailable,
    Refused(Option<String>),
    Malformed(&'static str),
    GrantNotSaved,
    Io(String),
}

impl fmt::Display for CredentialError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidServiceId => formatter.write_str("invalid OAuth service identifier"),
            Self::SignInRequired => formatter.write_str("service sign-in is required"),
            Self::StoreUnavailable => formatter.write_str("sign-in key store unavailable"),
            Self::Storage(path) => {
                write!(
                    formatter,
                    "unreadable credential storage at {}",
                    path.display()
                )
            }
            Self::Busy => formatter.write_str("timed out waiting for credential lock"),
            Self::Network => formatter.write_str("network error while refreshing OAuth credential"),
            Self::Unavailable => {
                formatter.write_str("OAuth token endpoint temporarily unavailable")
            }
            Self::Refused(Some(code)) => write!(formatter, "OAuth token refresh refused: {code}"),
            Self::Refused(None) => formatter.write_str("OAuth token refresh refused"),
            Self::Malformed(field) => {
                write!(formatter, "malformed refresh response field: {field}")
            }
            Self::GrantNotSaved => {
                formatter.write_str("rotated OAuth refresh grant could not be persisted")
            }
            Self::Io(message) => write!(formatter, "credential I/O error: {message}"),
        }
    }
}

impl std::error::Error for CredentialError {}

/// Compute `config/<service>-sign-in.json` under `journal`.
pub fn credential_path(journal: &Path, service: &ServiceId) -> PathBuf {
    journal
        .join("config")
        .join(format!("{}-sign-in.json", service.as_str()))
}

/// Compute `config/<service>-sign-in.json.renewal` under `journal`.
pub fn renewal_sidecar_path(journal: &Path, service: &ServiceId) -> PathBuf {
    journal
        .join("config")
        .join(format!("{}-sign-in.json.renewal", service.as_str()))
}

/// Acquire the `0o600` sidecar `flock` protecting `config/<service>-sign-in.json`.
pub fn acquire_credential_lock(
    journal: &Path,
    service: &ServiceId,
    timeout: Duration,
) -> Result<FileLock, LockError> {
    let path = credential_path(journal, service);
    hold_lock(&path, effective_lock_options(timeout))
}

fn credential_rel(service: &ServiceId) -> String {
    format!("config/{}-sign-in.json", service.as_str())
}

fn renewal_rel(service: &ServiceId) -> String {
    format!("config/{}-sign-in.json.renewal", service.as_str())
}

pub fn require_key_store(journal: &Path) -> Result<(), CredentialError> {
    solstone_core_sign_in_custody::require_key_store(journal)
        .map_err(|_| CredentialError::StoreUnavailable)
}

/// Load and validate `config/<service>-sign-in.json` through the sign-in store.
pub fn load_credential_file(journal: &Path, service: &ServiceId) -> LoadResult {
    let bytes = match solstone_core_sign_in_custody::load(journal, &credential_rel(service)) {
        Ok(Loaded::Present(bytes)) => bytes,
        Ok(Loaded::Absent) => return LoadResult::Absent,
        Ok(Loaded::Unavailable) => return LoadResult::Unavailable,
        Ok(Loaded::Unopenable) | Err(_) => return LoadResult::Unreadable,
    };
    let Ok(doc) = serde_json::from_slice::<OAuthCredentialDoc>(&bytes) else {
        return LoadResult::Unreadable;
    };
    if !doc.validate_invariants(service) {
        return LoadResult::Unreadable;
    }
    LoadResult::Present(doc)
}

/// Persist `config/<service>-sign-in.json` through the sign-in store: sealed
/// under the journal's key, or as the host's memory-only tier allows.
pub fn save_credential_file(
    journal: &Path,
    service: &ServiceId,
    doc: &OAuthCredentialDoc,
) -> Result<(), AtomicWriteError> {
    let path = credential_path(journal, service);
    let bytes = serde_json::to_vec_pretty(doc).map_err(|err| AtomicWriteError::Io {
        path: path.clone(),
        source: std::io::Error::other(err),
    })?;
    solstone_core_sign_in_custody::store(journal, &credential_rel(service), &bytes)
        .map_err(|source| AtomicWriteError::Io { path, source })
}

/// Move aside an unreadable credential file to `config/<service>-sign-in.json.unreadable-<ts>`.
pub fn rotate_unreadable_credential_file(
    journal: &Path,
    service: &ServiceId,
) -> Result<Option<PathBuf>, std::io::Error> {
    let path = credential_path(journal, service);
    if !path.exists() {
        return Ok(None);
    }
    let now = now_unix_secs();
    let config_dir = journal.join("config");
    let mut dest = config_dir.join(format!(
        "{}-sign-in.json.unreadable-{now}",
        service.as_str()
    ));
    let mut suffix = 1u32;
    while dest.exists() {
        dest = config_dir.join(format!(
            "{}-sign-in.json.unreadable-{now}-{suffix}",
            service.as_str()
        ));
        suffix = suffix.saturating_add(1);
    }
    fs::rename(&path, &dest)?;
    Ok(Some(dest))
}

fn write_renewal_sidecar(journal: &Path, service: &ServiceId, held: &HeldRenewal) {
    if let Ok(bytes) = serde_json::to_vec(held) {
        let _ = solstone_core_sign_in_custody::store(journal, &renewal_rel(service), &bytes);
    }
}

fn clear_renewal_sidecar(journal: &Path, service: &ServiceId) {
    let _ = solstone_core_sign_in_custody::remove(journal, &renewal_rel(service));
}

fn renewal_sidecar_held(journal: &Path, service: &ServiceId) -> bool {
    solstone_core_sign_in_custody::exists(journal, &renewal_rel(service))
}

/// Reconcile a crash-left renewal sidecar while holding the credential `flock`.
///
/// If the credential file still holds `spent_refresh_token` at the matching `epoch`,
/// promotes the held rotated tokens into the primary credential file and removes the sidecar.
/// Otherwise (the credential file moved on, signed out, or sidecar is corrupt), deletes the sidecar.
fn apply_held_renewal_locked(
    journal: &Path,
    service: &ServiceId,
    doc: &mut OAuthCredentialDoc,
) -> Result<bool, CredentialError> {
    let bytes = match solstone_core_sign_in_custody::load(journal, &renewal_rel(service)) {
        Ok(Loaded::Present(bytes)) => bytes,
        Ok(Loaded::Absent) => return Ok(false),
        // The key store is down: keep the held renewal for a later pass.
        Ok(Loaded::Unavailable) => return Err(CredentialError::StoreUnavailable),
        Ok(Loaded::Unopenable) | Err(_) => {
            clear_renewal_sidecar(journal, service);
            return Ok(false);
        }
    };
    let Ok(held) = serde_json::from_slice::<HeldRenewal>(&bytes) else {
        clear_renewal_sidecar(journal, service);
        return Ok(false);
    };
    if held.version != 1 || held.service != service.as_str() || held.epoch != doc.epoch {
        clear_renewal_sidecar(journal, service);
        return Ok(false);
    }
    let current_refresh = doc.tokens.as_ref().and_then(|t| t.refresh_token.as_deref());
    if current_refresh != Some(held.spent_refresh_token.as_str()) {
        clear_renewal_sidecar(journal, service);
        return Ok(false);
    }
    doc.tokens = Some(held.tokens);
    if held.dpop_nonce.is_some() {
        doc.dpop_nonce = held.dpop_nonce;
    }
    save_credential_file(journal, service, doc).map_err(|_| CredentialError::GrantNotSaved)?;
    clear_renewal_sidecar(journal, service);
    Ok(true)
}

/// Lock-free RFC 7009 token revocation (up to 2 attempts on 5xx / transport error).
pub fn revoke_refresh_token(
    http: &dyn OAuthHttpClient,
    revocation_endpoint: &str,
    refresh_token: &str,
    client_id: &str,
    client_secret: Option<&str>,
) -> bool {
    revoke_refresh_token_with_dpop(
        http,
        revocation_endpoint,
        refresh_token,
        client_id,
        client_secret,
        None,
    )
}

/// Lock-free RFC 7009 token revocation (up to 2 attempts on 5xx / transport error),
/// attaching a DPoP proof (with single `use_dpop_nonce` retry) when `dpop` is supplied.
pub fn revoke_refresh_token_with_dpop(
    http: &dyn OAuthHttpClient,
    revocation_endpoint: &str,
    refresh_token: &str,
    client_id: &str,
    client_secret: Option<&str>,
    dpop: Option<(&DpopKeyPair, Option<&str>)>,
) -> bool {
    if validate_https_url(revocation_endpoint).is_err() {
        return false;
    }
    let mut form = BTreeMap::new();
    form.insert("token".to_owned(), refresh_token.to_owned());
    form.insert("token_type_hint".to_owned(), "refresh_token".to_owned());
    form.insert("client_id".to_owned(), client_id.to_owned());
    if let Some(secret) = client_secret.filter(|s| !s.is_empty()) {
        form.insert("client_secret".to_owned(), secret.to_owned());
    }
    let body = encode_form(&form).into_bytes();
    let content_headers = [(
        "Content-Type".to_owned(),
        "application/x-www-form-urlencoded".to_owned(),
    )];
    let mut current_nonce = dpop.and_then(|(_, nonce)| nonce).map(ToOwned::to_owned);

    for attempt in 0..2 {
        let outcome = if let Some((dpop_key, _)) = dpop {
            match send_with_dpop_nonce_retry(
                http,
                dpop_key,
                current_nonce.as_deref(),
                HttpMethod::Post,
                revocation_endpoint,
                &content_headers,
                Some(body.clone()),
                None,
                now_unix_secs(),
                REVOKE_TIMEOUT,
            ) {
                Ok((resp, latest_nonce)) => {
                    if let Some(fresh) = latest_nonce {
                        current_nonce = Some(fresh);
                    }
                    Ok(resp)
                }
                Err(DpopRequestError::Fetch(err)) => Err(err),
                Err(DpopRequestError::Dpop(_) | DpopRequestError::Random) => return false,
            }
        } else {
            let req = HttpRequest::post(
                revocation_endpoint,
                "application/x-www-form-urlencoded",
                body.clone(),
            )
            .with_timeout(REVOKE_TIMEOUT);
            http.send(&req)
        };
        match outcome {
            Ok(HttpResponse { status, .. }) if (200..=299).contains(&status) => return true,
            Ok(HttpResponse { status, .. }) if (500..=599).contains(&status) && attempt == 0 => {
                continue;
            }
            Ok(_) => return false,
            Err(SsrfFetchError::Connect | SsrfFetchError::Deadline | SsrfFetchError::Tls)
                if attempt == 0 =>
            {
                continue;
            }
            Err(_) => return false,
        }
    }
    false
}

/// Reusable manager providing lock-free valid-token reads, 45s `flock`-serialized
/// crash-durable rotating refresh, and lock-free sign-out/revocation for one service.
pub struct OAuthCredentialManager {
    journal: PathBuf,
    service: ServiceId,
    http: Arc<dyn OAuthHttpClient>,
    expiration_margin_secs: u64,
    lock_timeout: Duration,
}

impl OAuthCredentialManager {
    pub fn new(journal: PathBuf, service: ServiceId, http: Arc<dyn OAuthHttpClient>) -> Self {
        Self {
            journal,
            service,
            http,
            expiration_margin_secs: DEFAULT_EXPIRATION_MARGIN_SECS,
            lock_timeout: DEFAULT_LOCK_TIMEOUT,
        }
    }

    pub fn with_expiration_margin_secs(mut self, margin_secs: u64) -> Self {
        self.expiration_margin_secs = margin_secs;
        self
    }

    pub fn with_lock_timeout(mut self, timeout: Duration) -> Self {
        self.lock_timeout = timeout;
        self
    }

    pub fn journal(&self) -> &Path {
        &self.journal
    }

    pub fn service(&self) -> &ServiceId {
        &self.service
    }

    fn is_token_fresh(&self, tokens: &OAuthTokens, now: u64) -> bool {
        match tokens.expires_at {
            Some(exp) => exp > now.saturating_add(self.expiration_margin_secs),
            None => true,
        }
    }

    fn token_view(doc: &OAuthCredentialDoc, tokens: &OAuthTokens) -> AccessTokenView {
        AccessTokenView {
            access_token: tokens.access_token.clone(),
            token_type: tokens.token_type.clone(),
            expires_at: tokens.expires_at,
            dpop_key_pkcs8_b64: doc.dpop_key_pkcs8_b64.clone(),
            dpop_nonce: doc.dpop_nonce.clone(),
        }
    }

    /// Retrieve a valid access token.
    ///
    /// Returns lock-free when no crash-recovery sidecar exists and the stored token has at
    /// least `expiration_margin_secs` remaining. Otherwise acquires the 45s `flock`, reconciles
    /// any pending renewal sidecar, re-checks freshness, and refreshes if still needed.
    pub fn access_token(&self) -> Result<AccessTokenView, CredentialError> {
        self.access_token_if(|_| true)
    }

    /// Check the same credential that will supply the token, including after locking.
    pub fn access_token_if(
        &self,
        accepts: impl Fn(&OAuthCredentialDoc) -> bool,
    ) -> Result<AccessTokenView, CredentialError> {
        let now = now_unix_secs();

        // Lock-free fast path (only when no renewal sidecar is waiting to be promoted).
        if !renewal_sidecar_held(&self.journal, &self.service) {
            match load_credential_file(&self.journal, &self.service) {
                LoadResult::Present(doc) => {
                    if !accepts(&doc) {
                        return Err(CredentialError::SignInRequired);
                    }
                    if let Some(tokens) = &doc.tokens {
                        if self.is_token_fresh(tokens, now) {
                            return Ok(Self::token_view(&doc, tokens));
                        }
                    } else {
                        return Err(CredentialError::SignInRequired);
                    }
                }
                LoadResult::Unavailable => return Err(CredentialError::StoreUnavailable),
                LoadResult::Absent => return Err(CredentialError::SignInRequired),
                LoadResult::Unreadable => {
                    return Err(CredentialError::Storage(credential_path(
                        &self.journal,
                        &self.service,
                    )));
                }
            }
        }

        self.locked_access_token(None, accepts)
    }

    /// Force a locked refresh after a resource server rejected `rejected_access_token` with 401.
    /// If another caller already rotated to a different fresh token, returns that token instead.
    pub fn access_token_after_rejection(
        &self,
        rejected_access_token: &str,
    ) -> Result<AccessTokenView, CredentialError> {
        self.access_token_after_rejection_if(rejected_access_token, |_| true)
    }

    pub fn access_token_after_rejection_if(
        &self,
        rejected_access_token: &str,
        accepts: impl Fn(&OAuthCredentialDoc) -> bool,
    ) -> Result<AccessTokenView, CredentialError> {
        self.locked_access_token(Some(rejected_access_token), accepts)
    }

    /// Hold the credential `flock` from the read to the end of any refresh, so `accepts` checks
    /// the same credential that supplies the token. `accepts` runs before a pending renewal
    /// sidecar is reconciled. A fresh token is returned unless it is the `rejected` one.
    fn locked_access_token(
        &self,
        rejected: Option<&str>,
        accepts: impl Fn(&OAuthCredentialDoc) -> bool,
    ) -> Result<AccessTokenView, CredentialError> {
        let _lock = acquire_credential_lock(&self.journal, &self.service, self.lock_timeout)
            .map_err(|err| match err {
                LockError::Timeout(_) => CredentialError::Busy,
                other => CredentialError::Io(other.to_string()),
            })?;

        // A legacy plain file can still be read when a changed sign-in cannot be saved.
        require_key_store(&self.journal)?;
        let mut doc = match load_credential_file(&self.journal, &self.service) {
            LoadResult::Present(doc) => doc,
            LoadResult::Unavailable => return Err(CredentialError::StoreUnavailable),
            LoadResult::Absent => {
                if rejected.is_none() {
                    clear_renewal_sidecar(&self.journal, &self.service);
                }
                return Err(CredentialError::SignInRequired);
            }
            LoadResult::Unreadable => {
                return Err(CredentialError::Storage(credential_path(
                    &self.journal,
                    &self.service,
                )));
            }
        };

        if !accepts(&doc) {
            return Err(CredentialError::SignInRequired);
        }
        apply_held_renewal_locked(&self.journal, &self.service, &mut doc)?;

        let now = now_unix_secs();
        let Some(tokens) = &doc.tokens else {
            return Err(CredentialError::SignInRequired);
        };
        if rejected != Some(tokens.access_token.as_str()) && self.is_token_fresh(tokens, now) {
            return Ok(Self::token_view(&doc, tokens));
        }

        self.perform_refresh_locked(&mut doc)
    }

    /// Clear tokens (and optionally registration/DPoP key when `forget` is `true`) under lock,
    /// release the lock, and revoke any held refresh token lock-free.
    pub fn sign_out(&self, forget: bool) -> Result<SignOutResult, CredentialError> {
        let _lock = acquire_credential_lock(&self.journal, &self.service, self.lock_timeout)
            .map_err(|err| match err {
                LockError::Timeout(_) => CredentialError::Busy,
                other => CredentialError::Io(other.to_string()),
            })?;

        clear_renewal_sidecar(&self.journal, &self.service);

        let (mut doc, revoke_target) = match load_credential_file(&self.journal, &self.service) {
            LoadResult::Absent => return Ok(SignOutResult { revoked: true }),
            LoadResult::Unreadable | LoadResult::Unavailable => {
                if forget {
                    let _ = rotate_unreadable_credential_file(&self.journal, &self.service);
                    return Ok(SignOutResult { revoked: false });
                }
                return Err(CredentialError::Storage(credential_path(
                    &self.journal,
                    &self.service,
                )));
            }
            LoadResult::Present(doc) => {
                let target = doc
                    .revocation_endpoint
                    .clone()
                    .zip(doc.tokens.as_ref().and_then(|t| t.refresh_token.clone()))
                    .zip(
                        doc.registration
                            .as_ref()
                            .map(|r| (r.client_id.clone(), r.client_secret.clone())),
                    )
                    .map(
                        |((revocation_endpoint, refresh_token), (client_id, client_secret))| {
                            (
                                revocation_endpoint,
                                refresh_token,
                                client_id,
                                client_secret,
                                doc.dpop_key_pkcs8_b64.clone(),
                                doc.dpop_nonce.clone(),
                            )
                        },
                    );
                (doc, target)
            }
        };

        if forget {
            doc.tokens = None;
            doc.registration = None;
            doc.dpop_key_pkcs8_b64 = None;
            doc.dpop_nonce = None;
            doc.subject = None;
            doc.account_label = None;
            doc.epoch = doc.epoch.saturating_add(1);
        } else {
            doc.tokens = None;
        }

        save_credential_file(&self.journal, &self.service, &doc)
            .map_err(|err| CredentialError::Io(err.to_string()))?;

        // Release the file lock before making any network call.
        drop(_lock);

        if let Some((
            revocation_endpoint,
            refresh_token,
            client_id,
            client_secret,
            dpop_key_pkcs8_b64,
            dpop_nonce,
        )) = revoke_target
        {
            let dpop_key = match dpop_key_pkcs8_b64.as_deref() {
                Some(b64) => match DpopKeyPair::from_pkcs8_b64(b64) {
                    Ok(key) => Some(key),
                    Err(_) => return Ok(SignOutResult { revoked: false }),
                },
                None => None,
            };
            let revoked = revoke_refresh_token_with_dpop(
                self.http.as_ref(),
                &revocation_endpoint,
                &refresh_token,
                &client_id,
                client_secret.as_deref(),
                dpop_key.as_ref().map(|key| (key, dpop_nonce.as_deref())),
            );
            Ok(SignOutResult { revoked })
        } else {
            Ok(SignOutResult { revoked: true })
        }
    }

    fn perform_refresh_locked(
        &self,
        doc: &mut OAuthCredentialDoc,
    ) -> Result<AccessTokenView, CredentialError> {
        let Some(existing_tokens) = doc.tokens.clone() else {
            return Err(CredentialError::SignInRequired);
        };
        let Some(spent_refresh_token) = existing_tokens.refresh_token.clone() else {
            return Err(CredentialError::SignInRequired);
        };
        let Some(registration) = doc.registration.clone() else {
            return Err(CredentialError::Storage(credential_path(
                &self.journal,
                &self.service,
            )));
        };

        let mut form = BTreeMap::new();
        form.insert("grant_type".to_owned(), "refresh_token".to_owned());
        form.insert("refresh_token".to_owned(), spent_refresh_token.clone());
        form.insert("client_id".to_owned(), registration.client_id.clone());
        if let Some(secret) = registration
            .client_secret
            .as_deref()
            .filter(|s| !s.is_empty())
        {
            form.insert("client_secret".to_owned(), secret.to_owned());
        }
        if let Some(resource) = doc.resource.as_deref().filter(|r| !r.is_empty()) {
            form.insert("resource".to_owned(), resource.to_owned());
        }
        let body = encode_form(&form).into_bytes();

        let (response, latest_nonce) = if let Some(dpop_b64) = &doc.dpop_key_pkcs8_b64 {
            let dpop_key = DpopKeyPair::from_pkcs8_b64(dpop_b64).map_err(|_| {
                CredentialError::Storage(credential_path(&self.journal, &self.service))
            })?;
            let content_headers = vec![(
                "Content-Type".to_owned(),
                "application/x-www-form-urlencoded".to_owned(),
            )];
            send_with_dpop_nonce_retry(
                self.http.as_ref(),
                &dpop_key,
                doc.dpop_nonce.as_deref(),
                HttpMethod::Post,
                &doc.token_endpoint,
                &content_headers,
                Some(body),
                None,
                now_unix_secs(),
                REFRESH_TIMEOUT,
            )
            .map_err(|err| match err {
                DpopRequestError::Fetch(_) => CredentialError::Network,
                DpopRequestError::Dpop(_) | DpopRequestError::Random => {
                    CredentialError::Io(err.to_string())
                }
            })?
        } else {
            let req = HttpRequest::post(
                &doc.token_endpoint,
                "application/x-www-form-urlencoded",
                body,
            )
            .with_timeout(REFRESH_TIMEOUT);
            let resp = self.http.send(&req).map_err(|_| CredentialError::Network)?;
            (resp, None)
        };

        if let Some(nonce) = latest_nonce.clone() {
            doc.dpop_nonce = Some(nonce);
        }

        match response.status {
            200 => {
                let Ok(json) = serde_json::from_slice::<Value>(&response.body) else {
                    return Err(CredentialError::Malformed("refresh_response"));
                };
                let new_refresh = json
                    .get("refresh_token")
                    .and_then(Value::as_str)
                    .filter(|s| !s.is_empty())
                    .map(ToOwned::to_owned)
                    .unwrap_or_else(|| spent_refresh_token.clone());

                let access_token_opt = json
                    .get("access_token")
                    .and_then(Value::as_str)
                    .filter(|s| !s.is_empty());
                let expires_in_opt = json
                    .get("expires_in")
                    .and_then(Value::as_u64)
                    .filter(|v| *v > 0);
                let token_type = crate::client::normalize_token_type(
                    json.get("token_type")
                        .and_then(Value::as_str)
                        .filter(|s| !s.is_empty())
                        .unwrap_or(existing_tokens.token_type.as_str()),
                );
                let scopes = json
                    .get("scope")
                    .and_then(Value::as_str)
                    .map(|s| s.split_whitespace().map(ToOwned::to_owned).collect())
                    .unwrap_or_else(|| existing_tokens.scopes.clone());

                let mut malformed_field = None;
                let (access_token, expires_at) = if let Some(at) = access_token_opt {
                    let exp = expires_in_opt.map(|ei| now_unix_secs().saturating_add(ei));
                    (at.to_owned(), exp)
                } else {
                    malformed_field = Some("access_token");
                    (existing_tokens.access_token.clone(), Some(0))
                };

                let updated_tokens = OAuthTokens {
                    access_token,
                    refresh_token: Some(new_refresh),
                    token_type,
                    expires_at,
                    scopes,
                };

                // Phase 1: write crash-durable renewal sidecar BEFORE touching the primary file.
                let held = HeldRenewal {
                    version: 1,
                    service: self.service.as_str().to_owned(),
                    epoch: doc.epoch,
                    spent_refresh_token,
                    tokens: updated_tokens.clone(),
                    dpop_nonce: latest_nonce,
                };
                write_renewal_sidecar(&self.journal, &self.service, &held);

                // Phase 2: update primary credential file atomically.
                #[cfg(test)]
                if TEST_FAIL_NEXT_PRIMARY_SAVE_AFTER_RENEWAL.with(|cell| cell.replace(false)) {
                    return Err(CredentialError::GrantNotSaved);
                }

                doc.tokens = Some(updated_tokens.clone());
                if save_credential_file(&self.journal, &self.service, doc).is_err() {
                    return Err(CredentialError::GrantNotSaved);
                }

                // Phase 3: clear sidecar only after primary write committed.
                clear_renewal_sidecar(&self.journal, &self.service);

                if let Some(field) = malformed_field {
                    return Err(CredentialError::Malformed(field));
                }

                Ok(Self::token_view(doc, &updated_tokens))
            }
            429 | 500..=599 => Err(CredentialError::Unavailable),
            400..=499 => {
                let err_code = extract_oauth_error_code(&response.body);
                let is_invalid_grant = matches!(
                    err_code.as_deref(),
                    Some(
                        "invalid_grant"
                            | "invalid_refresh_token"
                            | "token_expired"
                            | "refresh_token_expired"
                            | "refresh_token_invalidated"
                            | "refresh_token_reused"
                    )
                );
                if is_invalid_grant {
                    doc.tokens = None;
                    save_credential_file(&self.journal, &self.service, doc)
                        .map_err(|err| CredentialError::Io(err.to_string()))?;
                    return Err(CredentialError::SignInRequired);
                }
                if err_code.as_deref() == Some("invalid_client") {
                    doc.tokens = None;
                    if let Some(reg) = &mut doc.registration {
                        reg.client_refused = true;
                    }
                    save_credential_file(&self.journal, &self.service, doc)
                        .map_err(|err| CredentialError::Io(err.to_string()))?;
                    return Err(CredentialError::SignInRequired);
                }
                Err(CredentialError::Refused(err_code))
            }
            _ => Err(CredentialError::Refused(None)),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;
    use std::sync::Mutex;

    use super::*;

    struct ScriptedHttp {
        responses: Mutex<VecDeque<HttpResponse>>,
        requests: Mutex<Vec<HttpRequest>>,
    }

    impl ScriptedHttp {
        fn new(responses: Vec<HttpResponse>) -> Self {
            Self {
                responses: Mutex::new(VecDeque::from(responses)),
                requests: Mutex::new(Vec::new()),
            }
        }
    }

    impl OAuthHttpClient for ScriptedHttp {
        fn send(&self, request: &HttpRequest) -> Result<HttpResponse, SsrfFetchError> {
            self.requests.lock().unwrap().push(request.clone());
            self.responses
                .lock()
                .unwrap()
                .pop_front()
                .ok_or(SsrfFetchError::Connect)
        }
    }

    fn seed_doc(service: &ServiceId, expires_at: u64) -> OAuthCredentialDoc {
        let mut doc = OAuthCredentialDoc::new(service, "https://mcp.plaud.ai/token");
        doc.revocation_endpoint = Some("https://mcp.plaud.ai/revoke".to_owned());
        doc.resource = Some("https://mcp.plaud.ai/mcp".to_owned());
        doc.registration = Some(ClientRegistration {
            client_id: "plaud-client-1".to_owned(),
            client_secret: None,
            mode: RegistrationMode::Dcr,
            client_refused: false,
        });
        doc.tokens = Some(OAuthTokens {
            access_token: "old-access".to_owned(),
            refresh_token: Some("old-refresh".to_owned()),
            token_type: "Bearer".to_owned(),
            expires_at: Some(expires_at),
            scopes: vec!["read".to_owned()],
        });
        doc
    }

    #[test]
    fn service_id_rejects_traversal_and_admits_slugs() {
        assert!(ServiceId::new("plaud").is_ok());
        assert!(ServiceId::new("atproto_pds-1").is_ok());
        for bad in ["", "../etc", "a/b", "Plaud", "-leading", "with space"] {
            assert_eq!(ServiceId::new(bad), Err(CredentialError::InvalidServiceId));
        }
    }

    #[test]
    fn crash_after_renewal_sidecar_recovers_rotated_token_without_resending_spent_refresh() {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path().to_path_buf();
        let service = ServiceId::new("plaud").unwrap();
        let doc = seed_doc(&service, 100);
        save_credential_file(&journal, &service, &doc).unwrap();

        let http = Arc::new(ScriptedHttp::new(vec![HttpResponse {
            status: 200,
            headers: Vec::new(),
            body: br#"{"access_token":"new-access-2","refresh_token":"new-refresh-2","token_type":"Bearer","expires_in":3600}"#.to_vec(),
        }]));
        let manager = OAuthCredentialManager::new(journal.clone(), service.clone(), http.clone());

        // Simulate crash right after writing config/plaud-sign-in.json.renewal, before saving primary file.
        with_test_now_secs(1000, || {
            arm_fail_next_primary_save_after_renewal();
            assert_eq!(manager.access_token(), Err(CredentialError::GrantNotSaved));
            assert!(
                renewal_sidecar_path(&journal, &service).exists(),
                "renewal sidecar must survive primary write failure"
            );

            // Next call recovers rotated tokens directly from the sidecar with ZERO extra HTTP requests!
            let recovered = manager
                .access_token()
                .expect("recovers rotated token from renewal sidecar");
            assert_eq!(recovered.access_token, "new-access-2");
            assert!(
                !renewal_sidecar_path(&journal, &service).exists(),
                "renewal sidecar must be removed after promotion"
            );
        });

        assert_eq!(
            http.requests.lock().unwrap().len(),
            1,
            "spent refresh token must never be re-sent after sidecar recovery"
        );
        match load_credential_file(&journal, &service) {
            LoadResult::Present(loaded) => {
                assert_eq!(
                    loaded.tokens.unwrap().refresh_token.as_deref(),
                    Some("new-refresh-2")
                );
            }
            other => panic!("expected Present, got {other:?}"),
        }
    }

    const REFUSED: &str = "old-access";
    /// An ordinary request, then one made after a server refused `old-access`.
    const BOTH_REQUESTS: [Option<&str>; 2] = [None, Some(REFUSED)];

    fn request_token(
        manager: &OAuthCredentialManager,
        refused: Option<&str>,
        accepts: impl Fn(&OAuthCredentialDoc) -> bool,
    ) -> Result<AccessTokenView, CredentialError> {
        match refused {
            None => manager.access_token_if(accepts),
            Some(token) => manager.access_token_after_rejection_if(token, accepts),
        }
    }

    fn renewed(n: u32) -> HttpResponse {
        HttpResponse {
            status: 200,
            headers: Vec::new(),
            body: format!(
                r#"{{"access_token":"new-access-{n}","refresh_token":"new-refresh-{n}","token_type":"Bearer","expires_in":3600}}"#
            )
            .into_bytes(),
        }
    }

    fn scripted_manager(
        journal: &Path,
        responses: Vec<HttpResponse>,
    ) -> (Arc<ScriptedHttp>, OAuthCredentialManager) {
        let http = Arc::new(ScriptedHttp::new(responses));
        let service = ServiceId::new("plaud").unwrap();
        let manager = OAuthCredentialManager::new(journal.to_path_buf(), service, http.clone());
        (http, manager)
    }

    /// Leave the renewal a crash would: `old-refresh` spent, `held-access` not yet saved.
    fn hold_renewal(manager: &OAuthCredentialManager) {
        let mut tokens = seed_doc(manager.service(), 5000).tokens.unwrap();
        tokens.access_token = "held-access".to_owned();
        tokens.refresh_token = Some("held-refresh".to_owned());
        let held = HeldRenewal {
            version: 1,
            service: manager.service().as_str().to_owned(),
            epoch: seed_doc(manager.service(), 0).epoch,
            spent_refresh_token: "old-refresh".to_owned(),
            tokens,
            dpop_nonce: None,
        };
        write_renewal_sidecar(manager.journal(), manager.service(), &held);
        assert!(renewal_sidecar_held(manager.journal(), manager.service()));
    }

    #[test]
    fn a_refused_token_is_renewed_while_it_looks_fresh_and_another_fresh_one_is_reused() {
        let dir = tempfile::tempdir().unwrap();
        let (http, manager) = scripted_manager(dir.path(), vec![renewed(1), renewed(2)]);
        let doc = seed_doc(manager.service(), 5000);
        save_credential_file(dir.path(), manager.service(), &doc).unwrap();

        for (now, refused, expected, requests) in [
            (1000, None, "old-access", 0),
            (1000, Some(REFUSED), "new-access-1", 1),
            // Another caller still holding the refused token gets the renewed one.
            (1000, Some(REFUSED), "new-access-1", 1),
            // `new-access-1` differs from the refused token, but has expired since.
            (4600, Some(REFUSED), "new-access-2", 2),
        ] {
            let view = with_test_now_secs(now, || request_token(&manager, refused, |_| true));
            assert_eq!(view.unwrap().access_token, expected);
            assert_eq!(http.requests.lock().unwrap().len(), requests);
        }
    }

    #[test]
    fn a_sign_in_that_changes_before_the_lock_is_read_and_checked_again() {
        for (mailbox, expected) in [
            ("maya@example.com", Ok("other-access")),
            ("other@example.com", Err(CredentialError::SignInRequired)),
        ] {
            let dir = tempfile::tempdir().unwrap();
            let (http, manager) = scripted_manager(dir.path(), Vec::new());
            let mut doc = seed_doc(manager.service(), 100);
            doc.account_label = Some("maya@example.com".to_owned());
            save_credential_file(dir.path(), manager.service(), &doc).unwrap();

            let looks = std::cell::Cell::new(0);
            let view = with_test_now_secs(1000, || {
                manager.access_token_if(|seen| {
                    looks.set(looks.get() + 1);
                    if looks.get() == 1 {
                        // Another caller saves its own result after the look without the lock.
                        let mut other = seed_doc(manager.service(), 5000);
                        other.account_label = Some(mailbox.to_owned());
                        other.tokens.as_mut().unwrap().access_token = "other-access".to_owned();
                        save_credential_file(dir.path(), manager.service(), &other).unwrap();
                    }
                    seen.account_label.as_deref() == Some("maya@example.com")
                })
            });
            assert_eq!(
                view.map(|view| view.access_token),
                expected.map(str::to_owned)
            );
            assert_eq!(looks.get(), 2);
            assert!(http.requests.lock().unwrap().is_empty());
        }
    }

    #[test]
    fn a_sign_in_for_another_mailbox_is_refused_before_its_held_renewal_is_applied() {
        for refused in BOTH_REQUESTS {
            let dir = tempfile::tempdir().unwrap();
            let (http, manager) = scripted_manager(dir.path(), vec![renewed(1)]);
            let mut doc = seed_doc(manager.service(), 100);
            doc.account_label = Some("other@example.com".to_owned());
            save_credential_file(dir.path(), manager.service(), &doc).unwrap();
            hold_renewal(&manager);
            let before = fs::read(credential_path(dir.path(), manager.service())).unwrap();

            let view = with_test_now_secs(1000, || {
                request_token(&manager, refused, |doc| {
                    doc.account_label.as_deref() == Some("maya@example.com")
                })
            });
            assert_eq!(view, Err(CredentialError::SignInRequired), "{refused:?}");
            assert_eq!(
                fs::read(credential_path(dir.path(), manager.service())).unwrap(),
                before
            );
            assert!(renewal_sidecar_held(dir.path(), manager.service()));
            assert!(http.requests.lock().unwrap().is_empty());
        }
    }

    #[test]
    fn absent_unreadable_and_tokenless_sign_ins_each_keep_their_result() {
        for refused in BOTH_REQUESTS {
            for held in [false, true] {
                let case = format!("refused {refused:?}, held {held}");

                let dir = tempfile::tempdir().unwrap();
                let (http, manager) = scripted_manager(dir.path(), vec![renewed(1)]);
                let path = credential_path(dir.path(), manager.service());
                let renewal = renewal_sidecar_path(dir.path(), manager.service());
                let locked_keyring = dir.path().join(".test-locked-keyring");
                let request = || request_token(&manager, refused, |_| true);
                let hold = || {
                    if held {
                        hold_renewal(&manager);
                    }
                };

                hold();
                assert_eq!(request(), Err(CredentialError::SignInRequired), "{case}");
                // Only an ordinary request clears what an absent sign-in left behind.
                assert_eq!(renewal.exists(), held && refused.is_some(), "{case}");

                // The sign-in is there, but the key store is down.
                let doc = seed_doc(manager.service(), 5000);
                save_credential_file(dir.path(), manager.service(), &doc).unwrap();
                hold();
                let on_disk = || (fs::read(&path).unwrap(), fs::read(&renewal).ok());
                let before = on_disk();
                fs::write(&locked_keyring, b"").unwrap();
                assert_eq!(request(), Err(CredentialError::StoreUnavailable), "{case}");
                assert!(on_disk() == before, "{case}");
                fs::remove_file(&locked_keyring).unwrap();

                fs::write(&path, b"bad json").unwrap();
                assert_eq!(
                    request(),
                    Err(CredentialError::Storage(path.clone())),
                    "{case}"
                );
                let mut doc = seed_doc(manager.service(), 5000);
                doc.tokens = None;
                save_credential_file(dir.path(), manager.service(), &doc).unwrap();
                hold();
                assert_eq!(request(), Err(CredentialError::SignInRequired), "{case}");
                assert!(!renewal.exists(), "{case}");
                assert!(http.requests.lock().unwrap().is_empty(), "{case}");
            }
        }
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn held_renewal_waits_for_the_key_store_even_with_a_plain_primary() {
        for plain in [true, false] {
            let dir = tempfile::tempdir().unwrap();
            let root = dir.path();
            let (http, manager) = scripted_manager(root, vec![renewed(1)]);
            let doc = seed_doc(manager.service(), 0);
            let primary = credential_path(root, manager.service());
            let sidecar = renewal_sidecar_path(root, manager.service());
            save_credential_file(root, manager.service(), &doc).unwrap();
            hold_renewal(&manager);
            if plain {
                std::fs::write(&primary, serde_json::to_vec(&doc).unwrap()).unwrap();
            }
            let bytes = || {
                (
                    std::fs::read(&primary).unwrap(),
                    std::fs::read(&sidecar).unwrap(),
                )
            };
            let before = bytes();
            let marker = root.join(".test-locked-keyring");
            std::fs::write(&marker, b"").unwrap();
            let result = with_test_now_secs(1000, || manager.access_token());
            assert!(
                http.requests.lock().unwrap().is_empty(),
                "refresh sent during outage"
            );
            assert_eq!(result.unwrap_err(), CredentialError::StoreUnavailable);
            assert_eq!(bytes(), before);
            std::fs::remove_file(marker).unwrap();
            assert_eq!(
                with_test_now_secs(1000, || manager.access_token())
                    .unwrap()
                    .access_token,
                "held-access"
            );
            assert!(http.requests.lock().unwrap().is_empty());
        }
    }

    #[test]
    fn a_held_renewal_answers_either_request_while_the_saved_token_looks_fresh() {
        for refused in BOTH_REQUESTS {
            let dir = tempfile::tempdir().unwrap();
            let (http, manager) = scripted_manager(dir.path(), vec![renewed(1)]);
            let doc = seed_doc(manager.service(), 5000);
            save_credential_file(dir.path(), manager.service(), &doc).unwrap();
            hold_renewal(&manager);

            let view = with_test_now_secs(1000, || request_token(&manager, refused, |_| true));
            assert_eq!(view.unwrap().access_token, "held-access", "{refused:?}");
            assert!(http.requests.lock().unwrap().is_empty());
            assert!(!renewal_sidecar_held(dir.path(), manager.service()));
            match load_credential_file(dir.path(), manager.service()) {
                LoadResult::Present(saved) => {
                    assert_eq!(saved.tokens.unwrap().access_token, "held-access");
                }
                other => panic!("expected Present, got {other:?}"),
            }
        }
    }

    #[test]
    fn a_held_renewal_that_cannot_be_saved_is_reported_and_kept() {
        for refused in BOTH_REQUESTS {
            let dir = tempfile::tempdir().unwrap();
            let (http, manager) = scripted_manager(dir.path(), vec![renewed(1)]);
            let doc = seed_doc(manager.service(), 100);
            save_credential_file(dir.path(), manager.service(), &doc).unwrap();
            hold_renewal(&manager);

            let path = credential_path(dir.path(), manager.service());
            let view = with_test_now_secs(1000, || {
                request_token(&manager, refused, |_| {
                    // The sign-in is read by now. A folder in its place can't be replaced.
                    fs::remove_file(&path).unwrap();
                    fs::create_dir(&path).unwrap();
                    true
                })
            });
            assert_eq!(view, Err(CredentialError::GrantNotSaved), "{refused:?}");
            assert!(renewal_sidecar_held(dir.path(), manager.service()));
            assert!(http.requests.lock().unwrap().is_empty());
        }
    }

    #[test]
    fn the_lock_covers_the_renewal_and_a_fresh_token_does_not_wait_for_it() {
        struct LockHeldHttp {
            journal: PathBuf,
            service: ServiceId,
        }
        impl OAuthHttpClient for LockHeldHttp {
            fn send(&self, _request: &HttpRequest) -> Result<HttpResponse, SsrfFetchError> {
                let lock = acquire_credential_lock(&self.journal, &self.service, Duration::ZERO);
                assert!(matches!(lock, Err(LockError::Timeout(_))), "{lock:?}");
                Ok(renewed(1))
            }
        }

        for refused in BOTH_REQUESTS {
            let dir = tempfile::tempdir().unwrap();
            let service = ServiceId::new("plaud").unwrap();
            let manager = OAuthCredentialManager::new(
                dir.path().to_path_buf(),
                service.clone(),
                Arc::new(LockHeldHttp {
                    journal: dir.path().to_path_buf(),
                    service: service.clone(),
                }),
            )
            .with_lock_timeout(Duration::ZERO);
            let request =
                || with_test_now_secs(1000, || request_token(&manager, refused, |_| true));
            let access = |view: AccessTokenView| view.access_token;

            save_credential_file(dir.path(), &service, &seed_doc(&service, 100)).unwrap();
            let lock = acquire_credential_lock(dir.path(), &service, Duration::ZERO).unwrap();
            assert_eq!(request(), Err(CredentialError::Busy), "{refused:?}");
            save_credential_file(dir.path(), &service, &seed_doc(&service, 5000)).unwrap();
            let while_held = match refused {
                None => Ok("old-access".to_owned()),
                Some(_) => Err(CredentialError::Busy),
            };
            assert_eq!(request().map(access), while_held, "{refused:?}");
            drop(lock);

            save_credential_file(dir.path(), &service, &seed_doc(&service, 100)).unwrap();
            assert_eq!(request().map(access), Ok("new-access-1".to_owned()));
        }
    }

    #[test]
    fn sign_out_clears_tokens_and_revokes_lock_free() {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path().to_path_buf();
        let service = ServiceId::new("plaud").unwrap();
        let doc = seed_doc(&service, 5000);
        save_credential_file(&journal, &service, &doc).unwrap();

        // Transport asserts the credential lock is NOT held when revocation runs!
        struct LockFreeCheckHttp {
            journal: PathBuf,
            service: ServiceId,
        }
        impl OAuthHttpClient for LockFreeCheckHttp {
            fn send(&self, _request: &HttpRequest) -> Result<HttpResponse, SsrfFetchError> {
                let lock = acquire_credential_lock(
                    &self.journal,
                    &self.service,
                    Duration::from_millis(50),
                );
                assert!(
                    lock.is_ok(),
                    "credential flock must be released before calling revocation endpoint"
                );
                Ok(HttpResponse {
                    status: 200,
                    headers: Vec::new(),
                    body: Vec::new(),
                })
            }
        }

        let manager = OAuthCredentialManager::new(
            journal.clone(),
            service.clone(),
            Arc::new(LockFreeCheckHttp {
                journal: journal.clone(),
                service: service.clone(),
            }),
        );
        let out = manager.sign_out(true).expect("sign out succeeds");
        assert!(out.revoked);

        match load_credential_file(&journal, &service) {
            LoadResult::Present(loaded) => {
                assert!(loaded.tokens.is_none());
                assert!(loaded.registration.is_none());
                assert_eq!(loaded.epoch, 2);
            }
            other => panic!("expected Present, got {other:?}"),
        }
    }

    #[test]
    fn terminal_invalid_grant_clears_tokens_while_unlisted_400_preserves_file() {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path().to_path_buf();
        let service = ServiceId::new("plaud").unwrap();
        let doc = seed_doc(&service, 100);
        save_credential_file(&journal, &service, &doc).unwrap();
        let before = fs::read(credential_path(&journal, &service)).unwrap();

        let http = Arc::new(ScriptedHttp::new(vec![
            HttpResponse {
                status: 400,
                headers: Vec::new(),
                body: br#"{"error":"temporarily_refused_custom"}"#.to_vec(),
            },
            HttpResponse {
                status: 400,
                headers: Vec::new(),
                body: br#"{"error":"invalid_grant"}"#.to_vec(),
            },
        ]));
        let manager = OAuthCredentialManager::new(journal.clone(), service.clone(), http);

        with_test_now_secs(1000, || {
            assert_eq!(
                manager.access_token(),
                Err(CredentialError::Refused(Some(
                    "temporarily_refused_custom".to_owned()
                )))
            );
            assert_eq!(
                fs::read(credential_path(&journal, &service)).unwrap(),
                before
            );

            assert_eq!(manager.access_token(), Err(CredentialError::SignInRequired));
            match load_credential_file(&journal, &service) {
                LoadResult::Present(after) => assert!(after.tokens.is_none()),
                other => panic!("expected Present, got {other:?}"),
            }
        });
    }

    #[test]
    fn sign_out_with_dpop_key_sends_dpop_proof_and_retries_nonce_challenge() {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path().to_path_buf();
        let service = ServiceId::new("atproto-experiences").unwrap();
        let dpop_key = DpopKeyPair::generate().unwrap();
        let mut doc = seed_doc(&service, 5000);
        doc.revocation_endpoint = Some("https://pds.example.test/oauth/revoke".to_owned());
        doc.dpop_key_pkcs8_b64 = Some(dpop_key.to_pkcs8_b64());
        doc.dpop_nonce = Some("stale-nonce-1".to_owned());
        save_credential_file(&journal, &service, &doc).unwrap();

        struct CapturingDpopHttp {
            journal: PathBuf,
            service: ServiceId,
            responses: Mutex<VecDeque<HttpResponse>>,
            seen: Mutex<Vec<HttpRequest>>,
        }
        impl OAuthHttpClient for CapturingDpopHttp {
            fn send(&self, request: &HttpRequest) -> Result<HttpResponse, SsrfFetchError> {
                let lock = acquire_credential_lock(
                    &self.journal,
                    &self.service,
                    Duration::from_millis(50),
                );
                assert!(
                    lock.is_ok(),
                    "credential flock must be released before calling revocation endpoint"
                );
                self.seen.lock().unwrap().push(request.clone());
                Ok(self
                    .responses
                    .lock()
                    .unwrap()
                    .pop_front()
                    .expect("scripted response"))
            }
        }

        let http = Arc::new(CapturingDpopHttp {
            journal: journal.clone(),
            service: service.clone(),
            responses: Mutex::new(VecDeque::from(vec![
                HttpResponse {
                    status: 400,
                    headers: vec![("dpop-nonce".to_owned(), "fresh-nonce-2".to_owned())],
                    body: br#"{"error":"use_dpop_nonce"}"#.to_vec(),
                },
                HttpResponse {
                    status: 200,
                    headers: Vec::new(),
                    body: b"{}".to_vec(),
                },
            ])),
            seen: Mutex::new(Vec::new()),
        });
        let manager = OAuthCredentialManager::new(journal.clone(), service.clone(), http.clone());

        let out = with_test_now_secs(1_760_000_000, || {
            manager.sign_out(true).expect("sign out succeeds")
        });
        assert!(out.revoked);

        let seen = http.seen.lock().unwrap();
        assert_eq!(seen.len(), 2, "must retry once after use_dpop_nonce");
        for (idx, expected_nonce) in [(0, "stale-nonce-1"), (1, "fresh-nonce-2")] {
            let req = &seen[idx];
            assert_eq!(req.url, "https://pds.example.test/oauth/revoke");
            let body = std::str::from_utf8(req.body.as_deref().unwrap_or_default()).unwrap();
            assert!(body.contains("token=old-refresh"));
            assert!(body.contains("token_type_hint=refresh_token"));
            assert!(body.contains("client_id=plaud-client-1"));

            let proof = req
                .headers
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case("dpop"))
                .map(|(_, v)| v.as_str())
                .expect("DPoP header must be present on revocation request");
            let parts: Vec<&str> = proof.split('.').collect();
            assert_eq!(parts.len(), 3);
            let header: Value =
                serde_json::from_slice(&crate::atproto::base64_url_decode(parts[0]).unwrap())
                    .unwrap();
            assert_eq!(header["typ"], "dpop+jwt");
            assert_eq!(header["alg"], "ES256");
            assert_eq!(header["jwk"], dpop_key.public_jwk());

            let claims: Value =
                serde_json::from_slice(&crate::atproto::base64_url_decode(parts[1]).unwrap())
                    .unwrap();
            assert_eq!(claims["htm"], "POST");
            assert_eq!(claims["htu"], "https://pds.example.test/oauth/revoke");
            assert_eq!(claims["nonce"], expected_nonce);
            assert!(
                claims.get("ath").is_none(),
                "revocation DPoP proof must not carry an access-token ath claim"
            );
        }

        match load_credential_file(&journal, &service) {
            LoadResult::Present(loaded) => {
                assert!(loaded.tokens.is_none());
                assert!(loaded.registration.is_none());
                assert!(loaded.dpop_key_pkcs8_b64.is_none());
                assert!(loaded.dpop_nonce.is_none());
                assert_eq!(loaded.epoch, 2);
            }
            other => panic!("expected Present, got {other:?}"),
        }
    }

    #[test]
    fn sign_out_with_corrupt_dpop_key_clears_local_state_and_reports_unrevoked() {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path().to_path_buf();
        let service = ServiceId::new("atproto-experiences").unwrap();
        let mut doc = seed_doc(&service, 5000);
        doc.revocation_endpoint = Some("https://pds.example.test/oauth/revoke".to_owned());
        doc.dpop_key_pkcs8_b64 = Some("not-a-valid-pkcs8-key".to_owned());
        save_credential_file(&journal, &service, &doc).unwrap();

        struct MustNotCallHttp;
        impl OAuthHttpClient for MustNotCallHttp {
            fn send(&self, _request: &HttpRequest) -> Result<HttpResponse, SsrfFetchError> {
                panic!("must not fall back to unauthenticated revocation when DPoP key is corrupt");
            }
        }

        let manager = OAuthCredentialManager::new(
            journal.clone(),
            service.clone(),
            Arc::new(MustNotCallHttp),
        );
        let out = manager.sign_out(true).expect("sign out succeeds");
        assert!(!out.revoked);

        match load_credential_file(&journal, &service) {
            LoadResult::Present(loaded) => {
                assert!(loaded.tokens.is_none());
                assert!(loaded.dpop_key_pkcs8_b64.is_none());
                assert_eq!(loaded.epoch, 2);
            }
            other => panic!("expected Present, got {other:?}"),
        }
    }
}

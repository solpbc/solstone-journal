// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Open public-client OAuth 2.1 sign-in and token lifecycle for IMAP providers
//! supporting CIMD (`https://solstone.app/oauth/mail-client-metadata.json`) or
//! RFC 7591 Dynamic Client Registration (`token_endpoint_auth_method: "none"`),
//! such as Fastmail, Stalwart (including Thundermail), and Soverin.
//!
//! OAuth tokens live strictly inside the journal at `config/email-sign-in.json`
//! (`0o600`, automatically excluded from backups by `config/*-sign-in.json*`)
//! and are rotated under `solstone-core-oauth`'s 45s `flock` with `.renewal`
//! crash recovery.

use std::collections::BTreeMap;
use std::fmt;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde::{Deserialize, Serialize};
pub use solstone_core_oauth::callback::CallbackCopy;
use solstone_core_oauth::callback::{
    AttemptGate, CallbackError, CallbackOutcome, CallbackPolicy, ClaimResult, ClaimSource,
    LoopbackBindSpec, LoopbackHost, LoopbackListener, is_valid_callback_path, parse_callback_url,
    receive_loopback_callback_with_copy, respond_to_callback_stream_with_copy,
};
use solstone_core_oauth::client::{
    AuthorizeRequestConfig, CodeExchangeRequest, OAuthClientError, build_authorize_request,
    exchange_authorization_code,
};
use solstone_core_oauth::discovery::{
    AuthorizationServerMetadata, DiscoveryError, discover_authorization_server,
};
use solstone_core_oauth::random_token;
use solstone_core_oauth::registration::{
    DcrRequest, RegistrationError, RegistrationMode, resolve_public_client,
};
use solstone_core_oauth::ssrf::{OAuthHttpClient, SsrfHttpsClient, validate_https_url};
use solstone_core_oauth::store::{
    ClientRegistration, CredentialError, LoadResult, OAuthCredentialDoc, OAuthCredentialManager,
    OAuthTokens, ServiceId, acquire_credential_lock, load_credential_file, now_unix_secs,
    save_credential_file,
};

use crate::error::{EmailError, Result};
use crate::imap::{ImapClient, ImapSource};
use crate::store::{
    self, ImapConnectionConfig, TlsMode, normalize_email_address, normalize_imap_username,
    validate_imap_host, validate_port,
};

pub const EMAIL_OAUTH_SERVICE_NAME: &str = "email";
pub const EMAIL_CLIENT_NAME: &str = "solstone";
pub const EMAIL_CLIENT_URI: &str = "https://solstone.app";
pub const EMAIL_CIMD_URL: &str = "https://solstone.app/oauth/mail-client-metadata.json";
pub const EMAIL_LOOPBACK_PATH: &str = "/callback";
pub const EMAIL_CUSTOM_SCHEME_REDIRECT: &str = "app.solstone:/callback";
pub const SCOPE_MAIL_INTEROP: &str = "urn:ietf:params:oauth:scope:mail";
pub const SCOPE_IMAP: &str = "imap";
pub const SCOPE_OFFLINE_ACCESS: &str = "offline_access";
pub const ATTEMPT_EXPIRATION_SECS: u64 = 600;

/// Canonical `ServiceId` for email OAuth (`config/email-sign-in.json`).
#[must_use]
pub fn service_id() -> ServiceId {
    ServiceId::new(EMAIL_OAUTH_SERVICE_NAME).expect("email is a valid service id")
}

/// Whether `config/email-sign-in.json` holds active OAuth tokens.
#[must_use]
pub fn has_oauth_tokens(journal_root: &Path) -> bool {
    match load_credential_file(journal_root, &service_id()) {
        LoadResult::Present(doc) => doc.tokens.is_some(),
        LoadResult::Unavailable => true,
        LoadResult::Absent | LoadResult::Unreadable => false,
    }
}

/// Request parameters to initiate an interactive public-client email OAuth flow.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BeginEmailOAuthRequest {
    pub email: String,
    pub username: Option<String>,
    pub provider_id: Option<String>,
    pub issuer: String,
    pub host: String,
    pub port: u16,
    pub tls_mode: TlsMode,
    pub broker_redirect_uri: Option<String>,
    pub sent_folder_override: Option<String>,
    pub extra_owner_aliases: Vec<String>,
}

#[derive(Clone, PartialEq, Eq)]
struct MailboxVersion {
    connected: bool,
    dates: Option<(String, Option<String>)>,
}

fn mailbox_version(root: &Path) -> Result<MailboxVersion> {
    Ok(MailboxVersion {
        connected: store::read_credentials(root)?.is_some(),
        dates: store::read_account(root)?.map(|m| (m.connected_at, m.disconnected_at)),
    })
}

/// Active interactive email OAuth sign-in attempt.
#[derive(Clone)]
pub struct EmailOAuthAttempt {
    pub attempt_id: String,
    pub email: String,
    pub username: String,
    pub provider_id: Option<String>,
    pub host: String,
    pub port: u16,
    pub tls_mode: TlsMode,
    pub sent_folder_override: Option<String>,
    pub extra_owner_aliases: Vec<String>,
    pub authorize_url: String,
    pub expected_state: String,
    pub redirect_uri: String,
    pub issuer: String,
    pub require_issuer: bool,
    pub resource: Option<String>,
    pub token_endpoint: String,
    pub revocation_endpoint: Option<String>,
    pub client_id: String,
    pub registration_mode: RegistrationMode,
    pub code_verifier: String,
    pub created_at_unix: u64,
    pub gate: AttemptGate,
    pub listener: Option<Arc<LoopbackListener>>,
    starting_mailbox: MailboxVersion,
    installing: bool,
}

impl fmt::Debug for EmailOAuthAttempt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("EmailOAuthAttempt")
            .field("attempt_id", &self.attempt_id)
            .field("email", &self.email)
            .field("host", &self.host)
            .field("issuer", &self.issuer)
            .field("redirect_uri", &self.redirect_uri)
            .field("created_at_unix", &self.created_at_unix)
            .finish_non_exhaustive()
    }
}

impl EmailOAuthAttempt {
    #[must_use]
    pub fn is_expired(&self) -> bool {
        self.gate.is_expired(now_unix_secs())
    }
}

/// Errors while starting an email OAuth sign-in attempt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EmailOAuthBeginError {
    InvalidInput(String),
    InvalidRedirectUri,
    LoopbackBind,
    Discovery(DiscoveryError),
    UnsupportedProvider,
    ResourceNotPermitted,
    Registration(RegistrationError),
    Authorize(OAuthClientError),
    RandomFailed,
    Busy,
}

impl fmt::Display for EmailOAuthBeginError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput(msg) => f.write_str(msg),
            Self::InvalidRedirectUri => f.write_str("invalid OAuth callback redirect URI"),
            Self::LoopbackBind => f.write_str("could not bind local callback listener"),
            Self::Discovery(err) => err.fmt(f),
            Self::UnsupportedProvider => {
                f.write_str("mail provider does not advertise open public-client OAuth")
            }
            Self::ResourceNotPermitted => {
                f.write_str("mail server hostname is not permitted by this authorization server")
            }
            Self::Registration(err) => err.fmt(f),
            Self::Authorize(err) => err.fmt(f),
            Self::Busy => f.write_str("email setup is busy"),
            Self::RandomFailed => f.write_str("failed to generate sign-in identifier"),
        }
    }
}

impl std::error::Error for EmailOAuthBeginError {}

/// Closed outcome of an email OAuth sign-in attempt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EmailOAuthOutcome {
    SignedIn,
    Denied,
    CallbackInvalid,
    ExchangeFailed,
    ImapFailed,
    Cancelled,
    Expired,
    #[serde(rename = "sign_in_store_unavailable")]
    StoreUnavailable,
    Storage,
    Busy,
}

impl EmailOAuthOutcome {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SignedIn => "signed_in",
            Self::Denied => "denied",
            Self::CallbackInvalid => "callback_invalid",
            Self::ExchangeFailed => "exchange_failed",
            Self::ImapFailed => "imap_failed",
            Self::Cancelled => "cancelled",
            Self::Expired => "expired",
            Self::StoreUnavailable => "sign_in_store_unavailable",
            Self::Storage => "storage",
            Self::Busy => "busy",
        }
    }
}

/// Polling state for an in-flight email OAuth attempt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EmailOAuthAttemptState {
    Pending,
    SignedIn,
    Failed,
    Expired,
}

/// Status response for polling `GET /app/sources/api/email/oauth/status/{attempt_id}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EmailOAuthAttemptStatus {
    pub state: EmailOAuthAttemptState,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<EmailOAuthOutcome>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_code: Option<String>,
}

impl EmailOAuthAttemptStatus {
    fn ended(outcome: EmailOAuthOutcome, error_code: Option<String>) -> Self {
        let state = match outcome {
            EmailOAuthOutcome::SignedIn => EmailOAuthAttemptState::SignedIn,
            EmailOAuthOutcome::Expired => EmailOAuthAttemptState::Expired,
            _ => EmailOAuthAttemptState::Failed,
        };
        Self {
            state,
            reason: Some(outcome),
            error_code,
        }
    }
}

struct FinishedAttempt {
    created_at_unix: u64,
    outcome: EmailOAuthOutcome,
    error_code: Option<String>,
}

static ACTIVE_ATTEMPT: Mutex<Option<EmailOAuthAttempt>> = Mutex::new(None);
static FINISHED_ATTEMPTS: Mutex<BTreeMap<String, FinishedAttempt>> = Mutex::new(BTreeMap::new());

fn past_lifetime(created_at_unix: u64) -> bool {
    now_unix_secs().saturating_sub(created_at_unix) >= ATTEMPT_EXPIRATION_SECS
}

fn record_finished(
    attempt: &EmailOAuthAttempt,
    outcome: EmailOAuthOutcome,
    error_code: Option<String>,
) {
    if let Ok(mut finished) = FINISHED_ATTEMPTS.lock() {
        finished.retain(|_, rec| !past_lifetime(rec.created_at_unix));
        finished
            .entry(attempt.attempt_id.clone())
            .or_insert(FinishedAttempt {
                created_at_unix: now_unix_secs(),
                outcome,
                error_code,
            });
    }
}

pub fn finish_and_clear_attempt(
    attempt: &EmailOAuthAttempt,
    outcome: EmailOAuthOutcome,
    error_code: Option<String>,
) {
    let mut guard = ACTIVE_ATTEMPT.lock().unwrap_or_else(|e| e.into_inner());
    if guard
        .as_ref()
        .is_some_and(|a| a.attempt_id == attempt.attempt_id)
    {
        record_finished(attempt, outcome, error_code);
        guard.take();
    }
}

fn finished_outcome(attempt_id: &str) -> Option<(u64, EmailOAuthOutcome, Option<String>)> {
    FINISHED_ATTEMPTS.lock().ok().and_then(|finished| {
        finished
            .get(attempt_id)
            .map(|rec| (rec.created_at_unix, rec.outcome, rec.error_code.clone()))
    })
}

fn set_active_attempt(attempt: EmailOAuthAttempt) -> std::result::Result<(), EmailOAuthBeginError> {
    let mut guard = ACTIVE_ATTEMPT.lock().unwrap_or_else(|e| e.into_inner());
    if guard.as_ref().is_some_and(|a| a.installing) {
        return Err(EmailOAuthBeginError::Busy);
    }
    if let Some(previous) = guard.replace(attempt) {
        previous.gate.cancel();
        record_finished(&previous, EmailOAuthOutcome::Cancelled, None);
    }
    Ok(())
}

fn begin_install(attempt: &EmailOAuthAttempt) -> std::result::Result<(), EmailOAuthOutcome> {
    let mut guard = ACTIVE_ATTEMPT.lock().unwrap_or_else(|e| e.into_inner());
    let current = guard
        .as_mut()
        .filter(|a| a.attempt_id == attempt.attempt_id)
        .ok_or(EmailOAuthOutcome::Cancelled)?;
    if current.installing {
        return Err(EmailOAuthOutcome::Busy);
    }
    if current.is_expired() {
        return Err(EmailOAuthOutcome::Expired);
    }
    current.installing = true;
    Ok(())
}

pub fn cancel_active_attempt() {
    cancel_attempt(None);
}

pub fn cancel_attempt(target: Option<&str>) -> bool {
    let mut guard = ACTIVE_ATTEMPT.lock().unwrap_or_else(|e| e.into_inner());
    let Some(current) = guard.as_ref() else {
        return target.is_none_or(|id| {
            matches!(
                finished_outcome(id),
                Some((_, EmailOAuthOutcome::Cancelled, _))
            )
        });
    };
    if current.installing || target.is_some_and(|id| id != current.attempt_id) {
        return false;
    }
    current.gate.cancel();
    record_finished(current, EmailOAuthOutcome::Cancelled, None);
    guard.take();
    true
}

/// Look up the active attempt matching `attempt_id`.
pub fn active_attempt_named(
    attempt_id: &str,
) -> std::result::Result<EmailOAuthAttempt, EmailOAuthOutcome> {
    if let Ok(guard) = ACTIVE_ATTEMPT.lock()
        && let Some(attempt) = guard.as_ref()
        && attempt.attempt_id == attempt_id
    {
        if attempt.installing {
            return Err(EmailOAuthOutcome::Busy);
        }
        if attempt.is_expired() {
            return Err(EmailOAuthOutcome::Expired);
        }
        return Ok(attempt.clone());
    }
    match finished_outcome(attempt_id) {
        Some((created_at_unix, EmailOAuthOutcome::Cancelled, _))
            if !past_lifetime(created_at_unix) =>
        {
            Err(EmailOAuthOutcome::Cancelled)
        }
        Some((created_at_unix, outcome, _)) if !past_lifetime(created_at_unix) => Err(outcome),
        _ => Err(EmailOAuthOutcome::Expired),
    }
}

/// Poll the status of an email OAuth attempt by id.
#[must_use]
pub fn attempt_status(attempt_id: &str) -> EmailOAuthAttemptStatus {
    let active_created_at = ACTIVE_ATTEMPT.lock().ok().and_then(|guard| {
        guard
            .as_ref()
            .filter(|attempt| attempt.attempt_id == attempt_id)
            .map(|attempt| {
                if attempt.installing {
                    now_unix_secs()
                } else {
                    attempt.created_at_unix
                }
            })
    });
    match (finished_outcome(attempt_id), active_created_at) {
        (Some((created_at_unix, _, _)), _) | (None, Some(created_at_unix))
            if past_lifetime(created_at_unix) =>
        {
            EmailOAuthAttemptStatus::ended(EmailOAuthOutcome::Expired, None)
        }
        (Some((_, outcome, code)), _) => EmailOAuthAttemptStatus::ended(outcome, code),
        (None, Some(_)) => EmailOAuthAttemptStatus {
            state: EmailOAuthAttemptState::Pending,
            reason: None,
            error_code: None,
        },
        (None, None) => EmailOAuthAttemptStatus::ended(EmailOAuthOutcome::Expired, None),
    }
}

/// Validate a broker-supplied `redirect_uri` per `draft-ietf-mailmaint-oauth-public-06` §3.3:
/// - `app.solstone:/callback` (reverse-DNS dot-bearing private-use scheme)
/// - `http://127.0.0.1:<port>/callback` or `http://[::1]:<port>/callback` (`port >= 1024`)
#[must_use]
pub fn is_allowed_broker_redirect_uri(uri: &str) -> bool {
    if uri == EMAIL_CUSTOM_SCHEME_REDIRECT {
        return true;
    }
    if uri.contains('?')
        || uri.contains('#')
        || uri.contains("..")
        || uri.bytes().any(|b| !b.is_ascii_graphic())
    {
        return false;
    }
    let Some(rest) = uri.strip_prefix("http://") else {
        return false;
    };
    let Some((authority, path)) = rest.split_once('/') else {
        return false;
    };
    let full_path = format!("/{path}");
    if !is_valid_callback_path(&full_path) {
        return false;
    }
    let (host, port_str) = if let Some(after_bracket) = authority.strip_prefix("[::1]:") {
        ("[::1]", after_bracket)
    } else if let Some((h, p)) = authority.rsplit_once(':') {
        (h, p)
    } else {
        return false;
    };
    if !matches!(host, "127.0.0.1" | "[::1]") {
        return false;
    }
    port_str.parse::<u16>().is_ok_and(|port| port >= 1024)
}

fn is_cimd_compatible_redirect(uri: &str) -> bool {
    if uri == EMAIL_CUSTOM_SCHEME_REDIRECT {
        return true;
    }
    if let Some(rest) = uri.strip_prefix("http://")
        && let Some((authority, path)) = rest.split_once('/')
    {
        let path_matches = path == "callback";
        let host_ok = authority.starts_with("127.0.0.1:") || authority.starts_with("[::1]:");
        return path_matches && host_ok;
    }
    false
}

/// Enforce `draft-ietf-mailmaint-oauth-public-06` §3.6:
/// an access token from `as_meta` MUST only be sent to `imap_host` when either:
/// - `as_meta.protected_resources` is non-empty and contains `imap_host` (case-insensitive), OR
/// - `as_meta.protected_resources` is empty and `imap_host` shares the registrable domain
///   of `as_meta.issuer` (refusing IP literals and single-label hosts).
#[must_use]
pub fn is_permitted_imap_resource(as_meta: &AuthorizationServerMetadata, imap_host: &str) -> bool {
    // Google mail must use its own protected sign-in path, even if
    // discovery begins advertising open registration or explicit resources.
    let Ok(parsed_issuer) = validate_https_url(&as_meta.issuer) else {
        return false;
    };
    if is_google_issuer(&parsed_issuer.host) {
        return false;
    }
    let norm_imap = imap_host.trim().trim_end_matches('.').to_ascii_lowercase();
    if norm_imap.is_empty() || norm_imap.parse::<std::net::IpAddr>().is_ok() {
        return false;
    }
    if !as_meta.protected_resources.is_empty() {
        return as_meta.protected_resources.iter().any(|entry| {
            let trimmed = entry.trim().trim_end_matches('.');
            !trimmed.contains("://") && trimmed.eq_ignore_ascii_case(&norm_imap)
        });
    }
    same_registrable_domain(&parsed_issuer.host, &norm_imap)
}

fn is_google_issuer(host: &str) -> bool {
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    [
        "google.com",
        "googleapis.com",
        "googlemail.com",
        "gmail.com",
    ]
    .iter()
    .any(|domain| host == *domain || host.ends_with(&format!(".{domain}")))
}

/// Extract the RFC 8707 `resource` indicator for `imap_host` when advertised in
/// `as_meta.protected_resources` (per `draft-ietf-mailmaint-oauth-public-06` §3.4).
#[must_use]
pub fn matched_imap_resource(
    as_meta: &AuthorizationServerMetadata,
    imap_host: &str,
) -> Option<String> {
    let norm_imap = imap_host.trim().trim_end_matches('.').to_ascii_lowercase();
    as_meta
        .protected_resources
        .iter()
        .find(|entry| {
            let trimmed = entry.trim().trim_end_matches('.');
            !trimmed.contains("://") && trimmed.eq_ignore_ascii_case(&norm_imap)
        })
        .cloned()
}

/// Select interoperable IMAP OAuth scopes from `as_meta.scopes_supported`.
/// Returns `None` when the server advertises scopes but none cover mail/IMAP.
#[must_use]
pub fn select_mail_oauth_scopes(as_meta: &AuthorizationServerMetadata) -> Option<Vec<String>> {
    let supported = &as_meta.scopes_supported;
    let mail_scope = if supported.iter().any(|s| s == SCOPE_MAIL_INTEROP) {
        SCOPE_MAIL_INTEROP
    } else if supported.iter().any(|s| s == SCOPE_IMAP) {
        SCOPE_IMAP
    } else if supported.is_empty() {
        // Servers that omit `scopes_supported` from RFC 8414 metadata fall back to
        // the `mailmaint` interoperable mail scope.
        SCOPE_MAIL_INTEROP
    } else {
        return None;
    };
    let mut scopes = vec![mail_scope.to_owned()];
    if supported.is_empty() || supported.iter().any(|s| s == SCOPE_OFFLINE_ACCESS) {
        scopes.push(SCOPE_OFFLINE_ACCESS.to_owned());
    }
    Some(scopes)
}

/// Verify whether an RFC 8414 Authorization Server supports open public-client
/// IMAP OAuth (PKCE `S256`, `token_endpoint_auth_method: "none"`, CIMD or DCR,
/// a recognized mail scope, and §3.6 resource permission for `imap_host`).
#[must_use]
pub fn supports_open_public_imap_oauth(
    as_meta: &AuthorizationServerMetadata,
    imap_host: &str,
) -> bool {
    let supports_public_auth = as_meta
        .token_endpoint_auth_methods_supported
        .iter()
        .any(|m| m == "none");
    let supports_registration =
        as_meta.client_id_metadata_document_supported || as_meta.registration_endpoint.is_some();
    supports_public_auth
        && supports_registration
        && select_mail_oauth_scopes(as_meta).is_some()
        && is_permitted_imap_resource(as_meta, imap_host)
}

fn registrable_domain(host: &str) -> Option<String> {
    let lower = host.trim().trim_end_matches('.').to_ascii_lowercase();
    if lower.is_empty() || lower.parse::<std::net::IpAddr>().is_ok() {
        return None;
    }
    let labels: Vec<&str> = lower.split('.').collect();
    if labels.len() < 2 || labels.iter().any(|l| l.is_empty()) {
        return None;
    }
    const MULTI_PART_SUFFIXES: &[(&str, &str)] = &[
        ("co", "uk"),
        ("org", "uk"),
        ("ac", "uk"),
        ("gov", "uk"),
        ("com", "au"),
        ("net", "au"),
        ("org", "au"),
        ("co", "jp"),
        ("ne", "jp"),
        ("or", "jp"),
        ("com", "br"),
        ("co", "nz"),
        ("co", "za"),
        ("co", "in"),
        ("com", "mx"),
        ("com", "sg"),
        ("com", "hk"),
        ("com", "tw"),
        ("com", "tr"),
        ("com", "ar"),
    ];
    let n = labels.len();
    let tail = (labels[n - 2], labels[n - 1]);
    if MULTI_PART_SUFFIXES.contains(&tail) {
        if n < 3 {
            return None;
        }
        return Some(format!(
            "{}.{}.{}",
            labels[n - 3],
            labels[n - 2],
            labels[n - 1]
        ));
    }
    Some(format!("{}.{}", labels[n - 2], labels[n - 1]))
}

#[must_use]
pub(crate) fn same_registrable_domain(left: &str, right: &str) -> bool {
    match (registrable_domain(left), registrable_domain(right)) {
        (Some(a), Some(b)) => a == b,
        _ => false,
    }
}

/// Begin an interactive public-client email OAuth sign-in attempt against live HTTPS endpoints.
pub fn begin_sign_in(
    root: &Path,
    req: &BeginEmailOAuthRequest,
) -> std::result::Result<EmailOAuthAttempt, EmailOAuthBeginError> {
    let http = SsrfHttpsClient::new();
    begin_sign_in_with(root, &http, req)
}

/// Begin an email OAuth sign-in attempt using an explicit HTTP client (for tests).
pub fn begin_sign_in_with(
    root: &Path,
    http: &dyn OAuthHttpClient,
    req: &BeginEmailOAuthRequest,
) -> std::result::Result<EmailOAuthAttempt, EmailOAuthBeginError> {
    let starting_mailbox = {
        let _lock = store::try_hold_sync_lock(root).map_err(|_| EmailOAuthBeginError::Busy)?;
        mailbox_version(root).map_err(|_| EmailOAuthBeginError::Busy)?
    };
    let email = normalize_email_address(&req.email)
        .map_err(|e| EmailOAuthBeginError::InvalidInput(e.to_string()))?;
    let username = match req.username.as_deref() {
        Some(u) if !u.trim().is_empty() => normalize_imap_username(u, &email)
            .map_err(|e| EmailOAuthBeginError::InvalidInput(e.to_string()))?,
        _ => email.clone(),
    };
    let host = validate_imap_host(&req.host)
        .map_err(|e| EmailOAuthBeginError::InvalidInput(e.to_string()))?;
    validate_port(req.port).map_err(|e| EmailOAuthBeginError::InvalidInput(e.to_string()))?;
    let issuer = validate_https_url(&req.issuer)
        .map_err(|_| EmailOAuthBeginError::InvalidInput("invalid OAuth issuer URL".into()))?;
    if is_google_issuer(&issuer.host) {
        return Err(EmailOAuthBeginError::InvalidInput(
            "Google requires the Gmail sign-in path".into(),
        ));
    }

    let (listener, redirect_uri) = match req.broker_redirect_uri.as_deref() {
        Some(uri) => {
            if !is_allowed_broker_redirect_uri(uri) {
                return Err(EmailOAuthBeginError::InvalidRedirectUri);
            }
            (None, uri.to_owned())
        }
        None => {
            let bound = LoopbackListener::bind(&LoopbackBindSpec::ephemeral(
                LoopbackHost::Ipv4Loopback,
                EMAIL_LOOPBACK_PATH,
            ))
            .map_err(|_| EmailOAuthBeginError::LoopbackBind)?;
            let uri = bound.redirect_uri().to_owned();
            (Some(Arc::new(bound)), uri)
        }
    };

    let as_meta = discover_authorization_server(http, &req.issuer)
        .map_err(EmailOAuthBeginError::Discovery)?;
    if !is_permitted_imap_resource(&as_meta, &host) {
        return Err(EmailOAuthBeginError::ResourceNotPermitted);
    }
    let Some(scopes) = select_mail_oauth_scopes(&as_meta) else {
        return Err(EmailOAuthBeginError::UnsupportedProvider);
    };
    if !as_meta
        .token_endpoint_auth_methods_supported
        .iter()
        .any(|m| m == "none")
    {
        return Err(EmailOAuthBeginError::UnsupportedProvider);
    }
    let scope_str = scopes.join(" ");
    let resource = matched_imap_resource(&as_meta, &host);

    // Use static CIMD (`https://solstone.app/oauth/mail-client-metadata.json`) only when
    // the server advertises CIMD, every requested scope matches the metadata doc, and the
    // redirect URI matches the doc's registered URIs; otherwise use RFC 7591 public DCR.
    let cimd_scopes_ok = scopes
        .iter()
        .all(|s| s == SCOPE_MAIL_INTEROP || s == SCOPE_OFFLINE_ACCESS);
    let cimd_candidate = (as_meta.client_id_metadata_document_supported
        && cimd_scopes_ok
        && is_cimd_compatible_redirect(&redirect_uri))
    .then_some(EMAIL_CIMD_URL);

    let mut dcr = DcrRequest::public_auth_code(EMAIL_CLIENT_NAME, vec![redirect_uri.clone()]);
    dcr.client_uri = Some(EMAIL_CLIENT_URI.to_owned());
    dcr.scope = Some(scope_str.clone());

    let client = resolve_public_client(http, &as_meta, cimd_candidate, Some(&dcr))
        .map_err(EmailOAuthBeginError::Registration)?;

    let prepared = build_authorize_request(&AuthorizeRequestConfig {
        authorization_endpoint: as_meta.authorization_endpoint,
        client_id: client.client_id.clone(),
        redirect_uri: redirect_uri.clone(),
        scope: Some(scope_str),
        resource: resource.clone(),
        extra_params: BTreeMap::new(),
    })
    .map_err(EmailOAuthBeginError::Authorize)?;

    let attempt_id = random_token(16).map_err(|_| EmailOAuthBeginError::RandomFailed)?;
    let created_at_unix = now_unix_secs();
    let attempt = EmailOAuthAttempt {
        attempt_id,
        email,
        username,
        provider_id: req
            .provider_id
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned),
        host,
        port: req.port,
        tls_mode: req.tls_mode,
        sent_folder_override: req.sent_folder_override.clone(),
        extra_owner_aliases: req.extra_owner_aliases.clone(),
        authorize_url: prepared.authorize_url,
        expected_state: prepared.state,
        redirect_uri,
        issuer: as_meta.issuer,
        require_issuer: as_meta.authorization_response_iss_parameter_supported,
        resource,
        token_endpoint: as_meta.token_endpoint,
        revocation_endpoint: as_meta.revocation_endpoint,
        client_id: client.client_id,
        registration_mode: client.mode,
        code_verifier: prepared.code_verifier,
        created_at_unix,
        gate: AttemptGate::new(created_at_unix, ATTEMPT_EXPIRATION_SECS),
        listener,
        starting_mailbox,
        installing: false,
    };
    set_active_attempt(attempt.clone())?;
    Ok(attempt)
}

/// Only the winning callback reports the result, even if the HTTP waiter leaves.
/// After installation, queue work under the sync lock before reporting success.
/// The callback must not wait on that lock. Its result says whether work started.
#[allow(clippy::too_many_arguments)]
pub fn finish_sign_in(
    root: &Path,
    attempt: &EmailOAuthAttempt,
    callback_input: Option<&str>,
    timeout: Duration,
    copy: &CallbackCopy,
    google: &dyn OAuthHttpClient,
    verify: impl FnOnce(&ImapConnectionConfig) -> Result<Vec<crate::imap::MailboxInfo>>,
    start: impl FnOnce() -> bool,
) -> std::result::Result<bool, EmailOAuthOutcome> {
    finish_with(
        root,
        &SsrfHttpsClient::new(),
        attempt,
        callback_input,
        timeout,
        copy,
        google,
        verify,
        start,
    )
}

#[allow(clippy::too_many_arguments)]
fn finish_with(
    journal_root: &Path,
    http: &dyn OAuthHttpClient,
    attempt: &EmailOAuthAttempt,
    callback_input: Option<&str>,
    timeout: Duration,
    copy: &CallbackCopy,
    google: &dyn OAuthHttpClient,
    verify: impl FnOnce(&ImapConnectionConfig) -> Result<Vec<crate::imap::MailboxInfo>>,
    start: impl FnOnce() -> bool,
) -> std::result::Result<bool, EmailOAuthOutcome> {
    let policy = CallbackPolicy::new(&attempt.expected_state, &attempt.redirect_uri)
        .with_expected_issuer(&attempt.issuer, attempt.require_issuer);

    let (outcome, claim_source, mut response_stream) = match callback_input {
        Some(raw) => (
            parse_callback_url(raw, &policy),
            ClaimSource::BrokerOrPaste,
            None,
        ),
        None => {
            let Some(listener) = &attempt.listener else {
                return Err(EmailOAuthOutcome::CallbackInvalid);
            };
            let cancel = attempt.gate.cancel_flag();
            match receive_loopback_callback_with_copy(listener, &policy, timeout, &cancel, copy) {
                Ok(delivery) => (
                    delivery.outcome,
                    ClaimSource::Loopback,
                    Some(delivery.stream),
                ),
                Err(err) => {
                    let reason = match err {
                        CallbackError::Cancelled => EmailOAuthOutcome::Cancelled,
                        CallbackError::Timeout => EmailOAuthOutcome::Expired,
                        _ => EmailOAuthOutcome::CallbackInvalid,
                    };
                    if attempt
                        .gate
                        .try_claim(ClaimSource::Loopback, now_unix_secs())
                        == ClaimResult::Claimed
                    {
                        finish_and_clear_attempt(attempt, reason, None);
                    }
                    return Err(reason);
                }
            }
        }
    };
    if matches!(outcome, CallbackOutcome::Ignored(_)) {
        respond_to_callback_stream_with_copy(response_stream.as_mut(), false, copy);
        return Err(EmailOAuthOutcome::CallbackInvalid);
    }
    let claim = attempt.gate.try_claim(claim_source, now_unix_secs());
    if claim != ClaimResult::Claimed {
        respond_to_callback_stream_with_copy(response_stream.as_mut(), false, copy);
        return Err(match claim {
            ClaimResult::Cancelled => EmailOAuthOutcome::Cancelled,
            ClaimResult::Expired => EmailOAuthOutcome::Expired,
            _ => EmailOAuthOutcome::Busy,
        });
    }
    let mut code = None;
    let result = (|| {
        let validated = match outcome {
            CallbackOutcome::Accepted(cb) => cb,
            CallbackOutcome::ProviderError { error, .. } if error == "access_denied" => {
                return Err(EmailOAuthOutcome::Denied);
            }
            CallbackOutcome::ProviderError { .. } => return Err(EmailOAuthOutcome::ExchangeFailed),
            _ => return Err(EmailOAuthOutcome::CallbackInvalid),
        };
        solstone_core_oauth::store::require_key_store(journal_root)
            .map_err(|_| EmailOAuthOutcome::StoreUnavailable)?;
        let exchanged = exchange_authorization_code(
            http,
            &CodeExchangeRequest {
                token_endpoint: &attempt.token_endpoint,
                client_id: &attempt.client_id,
                client_secret: None,
                code: &validated.code,
                redirect_uri: &attempt.redirect_uri,
                code_verifier: &attempt.code_verifier,
                resource: attempt.resource.as_deref(),
                dpop: None,
                timeout: Duration::from_secs(30),
            },
        )
        .map_err(|_| EmailOAuthOutcome::ExchangeFailed)?;
        let now = now_unix_secs();
        let expires_at = exchanged.expires_in.map(|secs| now.saturating_add(secs));
        let mut cfg = ImapConnectionConfig::oauth(
            &attempt.email,
            Some(&attempt.username),
            &attempt.host,
            attempt.port,
            attempt.tls_mode,
            &exchanged.access_token,
            attempt.provider_id.as_deref(),
            Some(&attempt.issuer),
        )
        .map_err(|_| EmailOAuthOutcome::Storage)?;
        cfg.sent_folder_override = attempt.sent_folder_override.clone();
        cfg.extra_owner_aliases = attempt.extra_owner_aliases.clone();

        active_attempt_named(&attempt.attempt_id)?;
        let mailboxes = verify(&cfg).map_err(|err| {
            code = Some(err.code().to_owned());
            EmailOAuthOutcome::ImapFailed
        })?;
        if mailboxes.is_empty() {
            return Err(EmailOAuthOutcome::ImapFailed);
        }
        let _sync = store::try_hold_sync_lock(journal_root).map_err(|_| EmailOAuthOutcome::Busy)?;
        if mailbox_version(journal_root).map_err(|_| EmailOAuthOutcome::Storage)?
            != attempt.starting_mailbox
        {
            return Err(EmailOAuthOutcome::Busy);
        }
        if attempt.starting_mailbox.connected {
            let live = load_stored_connection_config(journal_root)
                .map_err(|_| EmailOAuthOutcome::Storage)?;
            if live.to_credentials() != cfg.to_credentials() {
                return Err(EmailOAuthOutcome::Busy);
            }
            cfg.sent_folder_override = live.sent_folder_override;
            cfg.extra_owner_aliases = live.extra_owner_aliases;
        }
        let service = service_id();
        let _lock = acquire_credential_lock(journal_root, &service, Duration::from_secs(45))
            .map_err(|_| EmailOAuthOutcome::Busy)?;
        // The store may have gone away during verification.
        solstone_core_oauth::store::require_key_store(journal_root)
            .map_err(|_| EmailOAuthOutcome::StoreUnavailable)?;
        use solstone_core_sign_in_custody::{self as custody, Loaded};
        let rel = crate::sign_in::MAIL_SIGN_IN_REL;
        let previous = custody::load(journal_root, rel).map_err(|_| EmailOAuthOutcome::Storage)?;
        let prev_epoch = match &previous {
            Loaded::Present(bytes) => serde_json::from_slice::<OAuthCredentialDoc>(bytes)
                .ok()
                .filter(|doc| doc.validate_invariants(&service))
                .map_or(0, |doc| doc.epoch),
            Loaded::Absent | Loaded::Unopenable => 0,
            Loaded::Unavailable => return Err(EmailOAuthOutcome::StoreUnavailable),
        };
        let mut doc = OAuthCredentialDoc::new(&service, &attempt.token_endpoint);
        doc.epoch = prev_epoch
            .checked_add(1)
            .ok_or(EmailOAuthOutcome::Storage)?;
        doc.extra
            .insert("imap_destination".into(), destination(&cfg));
        doc.issuer = Some(attempt.issuer.clone());
        doc.resource = attempt.resource.clone();
        doc.revocation_endpoint = attempt.revocation_endpoint.clone();
        doc.registration = Some(ClientRegistration {
            client_id: attempt.client_id.clone(),
            client_secret: None,
            mode: attempt.registration_mode,
            client_refused: false,
        });
        doc.subject = exchanged.subject.clone();
        doc.account_label = Some(attempt.email.clone());
        doc.tokens = Some(OAuthTokens {
            access_token: exchanged.access_token.clone(),
            refresh_token: exchanged.refresh_token.clone(),
            token_type: exchanged.token_type.clone(),
            expires_at,
            scopes: exchanged.scopes.clone(),
        });
        begin_install(attempt)?;
        // After a move or key loss there are no recoverable bytes to roll
        // back. Keep the sealed file intact until the verified configuration
        // commits. A failed or interrupted replacement still asks for sign-in.
        let recovering = matches!(previous, Loaded::Unopenable);
        let save = || {
            save_credential_file(journal_root, &service, &doc).map_err(|_| {
                if solstone_core_oauth::store::require_key_store(journal_root).is_err() {
                    EmailOAuthOutcome::StoreUnavailable
                } else {
                    EmailOAuthOutcome::Storage
                }
            })
        };
        if !recovering {
            save()?;
        }
        let mut saved = false;
        if let Err(err) = crate::sync::connect_and_verify_config_locked(
            journal_root,
            &cfg,
            &mailboxes,
            jiff::Timestamp::now(),
            google,
            || saved = true,
        ) {
            if !saved && !recovering {
                match previous {
                    Loaded::Present(bytes) => custody::store(journal_root, rel, &bytes),
                    _ => custody::remove(journal_root, rel),
                }
                .map_err(|_| EmailOAuthOutcome::Storage)?;
            }
            code = Some(err.code().to_owned());
            return Err(EmailOAuthOutcome::Storage);
        }
        if recovering {
            save()?;
        }
        // Keep the mailbox stable until the scheduler captures this connection.
        // It queues the work without waiting for the worker or the network.
        drop(_lock);
        Ok(start())
    })();
    finish_and_clear_attempt(
        attempt,
        result.err().unwrap_or(EmailOAuthOutcome::SignedIn),
        code,
    );
    respond_to_callback_stream_with_copy(response_stream.as_mut(), result.is_ok(), copy);
    result
}

/// Map `solstone-core-oauth` credential errors into typed [`EmailError`] values.
fn map_credential_error(err: CredentialError) -> EmailError {
    match err {
        CredentialError::SignInRequired | CredentialError::Refused(_) => EmailError::OAuthRequired,
        CredentialError::StoreUnavailable => EmailError::SignInStoreUnavailable,
        CredentialError::Busy => EmailError::Busy,
        CredentialError::Network | CredentialError::Unavailable => {
            EmailError::Unreachable(err.to_string())
        }
        CredentialError::Storage(_)
        | CredentialError::InvalidServiceId
        | CredentialError::Malformed(_)
        | CredentialError::GrantNotSaved
        | CredentialError::Io(_) => EmailError::Storage(err.to_string()),
    }
}

fn destination(cfg: &ImapConnectionConfig) -> serde_json::Value {
    serde_json::json!([
        cfg.host,
        cfg.port,
        cfg.tls_mode,
        cfg.username,
        cfg.oauth_provider_id
    ])
}

fn matches_connection(doc: &OAuthCredentialDoc, cfg: &ImapConnectionConfig) -> bool {
    let Some(issuer) = doc.issuer.as_deref() else {
        return false;
    };
    if doc.account_label.as_deref() != Some(&cfg.account)
        || cfg.oauth_issuer.as_deref() != Some(issuer)
    {
        return false;
    }
    let Ok(url) = validate_https_url(issuer) else {
        return false;
    };
    if is_google_issuer(&url.host) {
        return false;
    }
    if let Some(saved) = doc.extra.get("imap_destination") {
        return saved == &destination(cfg);
    }
    // Earlier grants recorded the advertised resource, or required a common domain.
    match &doc.resource {
        Some(host) => host
            .trim()
            .trim_end_matches('.')
            .eq_ignore_ascii_case(cfg.host.trim_end_matches('.')),
        None => same_registrable_domain(&url.host, &cfg.host),
    }
}

/// Inject a fresh OAuth access token into `cfg` when `cfg.auth_mode == AuthMode::OAuth`,
/// rotating via `OAuthCredentialManager` under `flock` when close to expiry.
pub fn populate_access_token(journal_root: &Path, cfg: &mut ImapConnectionConfig) -> Result<()> {
    let http: Arc<dyn OAuthHttpClient> = Arc::new(SsrfHttpsClient::new());
    populate_access_token_with(journal_root, http, cfg)
}

/// Testable variant of [`populate_access_token`].
pub fn populate_access_token_with(
    journal_root: &Path,
    http: Arc<dyn OAuthHttpClient>,
    cfg: &mut ImapConnectionConfig,
) -> Result<()> {
    if !cfg.auth_mode.is_oauth() {
        return Ok(());
    }
    crate::sign_in::require(journal_root, cfg.auth_mode)?;
    let mgr = OAuthCredentialManager::new(journal_root.to_path_buf(), service_id(), http);
    let view = mgr
        .access_token_if(|doc| matches_connection(doc, cfg))
        .map_err(map_credential_error)?;
    cfg.oauth_access_token = Some(view.access_token);
    Ok(())
}

/// Open a live read-only [`ImapClient`] for `cfg`, transparently resolving OAuth
/// tokens from `config/email-sign-in.json` and retrying once with a forced refresh
/// if the IMAP server rejects a freshly-expired bearer token.
pub fn open_live_imap(
    journal_root: &Path,
    base_cfg: &ImapConnectionConfig,
) -> Result<Box<dyn ImapSource + Send>> {
    let http: Arc<dyn OAuthHttpClient> = Arc::new(SsrfHttpsClient::new());
    open_imap_with(journal_root, http, base_cfg, |cfg| {
        let client = ImapClient::connect_config(cfg)?;
        Ok(Box::new(client))
    })
}

/// Testable helper that resolves OAuth tokens (with 1 forced-refresh retry on IMAP
/// auth rejection) before invoking `dial`.
pub fn open_imap_with<F>(
    journal_root: &Path,
    http: Arc<dyn OAuthHttpClient>,
    base_cfg: &ImapConnectionConfig,
    mut dial: F,
) -> Result<Box<dyn ImapSource + Send>>
where
    F: FnMut(&ImapConnectionConfig) -> Result<Box<dyn ImapSource + Send>>,
{
    if !base_cfg.auth_mode.is_oauth() {
        return dial(base_cfg);
    }
    // If the caller already supplied an explicit fresh bearer token (e.g. immediately
    // after interactive code exchange), try it directly first.
    if base_cfg
        .oauth_access_token
        .as_deref()
        .is_some_and(|t| !t.is_empty())
    {
        return dial(base_cfg);
    }
    // A sign-in that is absent or will not open here asks for a fresh one; a
    // key store that is down is retried later without attention.
    crate::sign_in::require(journal_root, base_cfg.auth_mode)?;

    let mgr = OAuthCredentialManager::new(journal_root.to_path_buf(), service_id(), http);
    let view = mgr
        .access_token_if(|doc| matches_connection(doc, base_cfg))
        .map_err(map_credential_error)?;
    let first_token = view.access_token.clone();

    let mut cfg = base_cfg.clone();
    cfg.oauth_access_token = Some(first_token.clone());
    match dial(&cfg) {
        Ok(src) => Ok(src),
        Err(EmailError::AuthFailed) => {
            let refreshed = mgr
                .access_token_after_rejection_if(&first_token, |doc| {
                    matches_connection(doc, base_cfg)
                })
                .map_err(map_credential_error)?;
            cfg.oauth_access_token = Some(refreshed.access_token);
            dial(&cfg).map_err(|err| match err {
                EmailError::AuthFailed => EmailError::OAuthRequired,
                other => other,
            })
        }
        Err(err) => Err(err),
    }
}

/// A locked credential is still present. Disconnect must also remove its
/// crash-recovery sidecar, even if no token can be read for revocation.
pub(crate) fn forget_if_present(root: &Path) -> Result<()> {
    use solstone_core_sign_in_custody as custody;
    let primary = crate::sign_in::MAIL_SIGN_IN_REL;
    let renewal = format!("{primary}.renewal");
    if !custody::exists(root, primary) && !custody::exists(root, &renewal) {
        return Ok(());
    }
    if matches!(load_credential_file(root, &service_id()), LoadResult::Present(doc) if doc.tokens.is_some())
    {
        let _ = sign_out(root);
    }
    let _lock = acquire_credential_lock(root, &service_id(), Duration::from_secs(45))
        .map_err(|_| EmailError::Busy)?;
    for path in [primary, &renewal] {
        custody::remove(root, path).map_err(|err| EmailError::Storage(err.to_string()))?;
    }
    Ok(())
}

/// Revoke any held refresh token (best-effort RFC 7009) and clear `config/email-sign-in.json`.
pub fn sign_out(journal_root: &Path) -> bool {
    let http: Arc<dyn OAuthHttpClient> = Arc::new(SsrfHttpsClient::new());
    sign_out_with(journal_root, http)
}

/// Testable variant of [`sign_out`].
pub fn sign_out_with(journal_root: &Path, http: Arc<dyn OAuthHttpClient>) -> bool {
    let mgr = OAuthCredentialManager::new(journal_root.to_path_buf(), service_id(), http);
    let revoked = mgr.sign_out(true).is_ok_and(|res| res.revoked);
    let path = solstone_core_oauth::store::credential_path(journal_root, &service_id());
    let _ = std::fs::remove_file(path);
    revoked
}

/// Load saved `ImapConnectionConfig` from `config/journal.json` + `config/email/account.json`.
pub fn load_stored_connection_config(journal_root: &Path) -> Result<ImapConnectionConfig> {
    let Some(creds) = store::read_credentials(journal_root)? else {
        return Err(EmailError::NotConnected);
    };
    let meta = store::read_account(journal_root)?;
    ImapConnectionConfig::from_credentials(&creds, meta.as_ref())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::AuthMode;
    use solstone_core_oauth::ssrf::{HttpRequest, HttpResponse, SsrfFetchError};
    use std::collections::VecDeque;
    use tempfile::TempDir;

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
        fn send(&self, request: &HttpRequest) -> std::result::Result<HttpResponse, SsrfFetchError> {
            self.requests.lock().unwrap().push(request.clone());
            self.responses
                .lock()
                .unwrap()
                .pop_front()
                .ok_or(SsrfFetchError::Connect)
        }
    }

    fn json_resp(status: u16, body: &str) -> HttpResponse {
        HttpResponse {
            status,
            headers: vec![("content-type".to_owned(), "application/json".to_owned())],
            body: body.as_bytes().to_vec(),
        }
    }

    #[test]
    fn broker_redirect_uri_allows_only_mailmaint_loopback_and_reverse_dns_scheme() {
        assert!(is_allowed_broker_redirect_uri("app.solstone:/callback"));
        assert!(is_allowed_broker_redirect_uri(
            "http://127.0.0.1:49152/callback"
        ));
        assert!(is_allowed_broker_redirect_uri(
            "http://[::1]:49152/callback"
        ));
        // Dotless scheme (rejected by Fastmail) and localhost/https/privileged ports must be refused.
        assert!(!is_allowed_broker_redirect_uri("solstone://oauth/callback"));
        assert!(!is_allowed_broker_redirect_uri(
            "http://localhost:49152/callback"
        ));
        assert!(!is_allowed_broker_redirect_uri(
            "http://127.0.0.1:80/callback"
        ));
        assert!(!is_allowed_broker_redirect_uri(
            "https://evil.example/callback"
        ));
    }

    #[test]
    fn resource_server_permission_checks_protected_resources_and_registrable_domain() {
        let fastmail = AuthorizationServerMetadata {
            issuer: "https://api.fastmail.com".to_owned(),
            authorization_endpoint: "https://api.fastmail.com/oauth/authorize".to_owned(),
            token_endpoint: "https://api.fastmail.com/oauth/refresh".to_owned(),
            registration_endpoint: Some("https://api.fastmail.com/oauth/register".to_owned()),
            revocation_endpoint: None,
            pushed_authorization_request_endpoint: None,
            device_authorization_endpoint: None,
            client_id_metadata_document_supported: true,
            authorization_response_iss_parameter_supported: true,
            require_pushed_authorization_requests: false,
            code_challenge_methods_supported: vec!["S256".to_owned()],
            grant_types_supported: vec![
                "authorization_code".to_owned(),
                "refresh_token".to_owned(),
            ],
            response_types_supported: vec!["code".to_owned()],
            token_endpoint_auth_methods_supported: vec!["none".to_owned()],
            dpop_signing_alg_values_supported: Vec::new(),
            scopes_supported: vec![
                SCOPE_MAIL_INTEROP.to_owned(),
                SCOPE_OFFLINE_ACCESS.to_owned(),
            ],
            protected_resources: vec![
                "https://api.fastmail.com/jmap/session".to_owned(),
                "imap.fastmail.com".to_owned(),
            ],
        };
        assert!(is_permitted_imap_resource(&fastmail, "imap.fastmail.com"));
        let mut google = fastmail.clone();
        google.issuer = "https://accounts.google.com".to_owned();
        assert!(!is_permitted_imap_resource(&google, "imap.fastmail.com"));
        assert!(!is_permitted_imap_resource(&fastmail, "evil.fastmail.com"));
        assert_eq!(
            matched_imap_resource(&fastmail, "IMAP.FASTMAIL.COM").as_deref(),
            Some("imap.fastmail.com")
        );

        let soverin = AuthorizationServerMetadata {
            issuer: "https://soverin.net".to_owned(),
            authorization_endpoint: "https://soverin.net/oauth/authorize".to_owned(),
            token_endpoint: "https://soverin.net/oauth/token".to_owned(),
            registration_endpoint: Some("https://soverin.net/oauth/register".to_owned()),
            revocation_endpoint: None,
            pushed_authorization_request_endpoint: None,
            device_authorization_endpoint: None,
            client_id_metadata_document_supported: false,
            authorization_response_iss_parameter_supported: false,
            require_pushed_authorization_requests: false,
            code_challenge_methods_supported: vec!["S256".to_owned()],
            grant_types_supported: vec![
                "authorization_code".to_owned(),
                "refresh_token".to_owned(),
            ],
            response_types_supported: vec!["code".to_owned()],
            token_endpoint_auth_methods_supported: vec!["none".to_owned()],
            dpop_signing_alg_values_supported: Vec::new(),
            scopes_supported: vec![SCOPE_IMAP.to_owned(), SCOPE_OFFLINE_ACCESS.to_owned()],
            protected_resources: Vec::new(),
        };
        assert!(is_permitted_imap_resource(&soverin, "imap.soverin.net"));
        assert!(!is_permitted_imap_resource(&soverin, "imap.evil.example"));
        assert!(!is_permitted_imap_resource(&soverin, "127.0.0.1"));
        assert!(supports_open_public_imap_oauth(
            &soverin,
            "imap.soverin.net"
        ));
    }

    static ACTIVE_ATTEMPT_TEST_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn fastmail_uses_cimd_and_resource_indicator_while_soverin_uses_dcr() {
        let _guard = ACTIVE_ATTEMPT_TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let dir = TempDir::new().unwrap();
        // 1. Fastmail -> CIMD + RFC 8707 resource=imap.fastmail.com
        let fm_http = ScriptedHttp::new(vec![json_resp(
            200,
            r#"{
                "issuer": "https://api.fastmail.com",
                "authorization_endpoint": "https://api.fastmail.com/oauth/authorize",
                "token_endpoint": "https://api.fastmail.com/oauth/refresh",
                "registration_endpoint": "https://api.fastmail.com/oauth/register",
                "client_id_metadata_document_supported": true,
                "authorization_response_iss_parameter_supported": true,
                "code_challenge_methods_supported": ["S256"],
                "token_endpoint_auth_methods_supported": ["none"],
                "scopes_supported": ["urn:ietf:params:oauth:scope:mail", "offline_access"],
                "protected_resources": ["https://api.fastmail.com/jmap/session", "imap.fastmail.com"]
            }"#,
        )]);
        let fm = begin_sign_in_with(
            dir.path(),
            &fm_http,
            &BeginEmailOAuthRequest {
                email: "maya@fastmail.com".into(),
                username: None,
                provider_id: Some("fastmail".into()),
                issuer: "https://api.fastmail.com".into(),
                host: "imap.fastmail.com".into(),
                port: 993,
                tls_mode: TlsMode::ImplicitTls,
                broker_redirect_uri: Some("app.solstone:/callback".into()),
                sent_folder_override: None,
                extra_owner_aliases: Vec::new(),
            },
        )
        .expect("Fastmail CIMD begin");
        assert_eq!(fm.registration_mode, RegistrationMode::Cimd);
        assert_eq!(fm.client_id, EMAIL_CIMD_URL);
        assert_eq!(fm.resource.as_deref(), Some("imap.fastmail.com"));
        assert!(fm.authorize_url.contains("resource=imap.fastmail.com"));
        assert!(
            fm.authorize_url
                .contains("redirect_uri=app.solstone%3A%2Fcallback")
        );
        // Zero DCR POST was sent when CIMD was supported!
        assert_eq!(fm_http.requests.lock().unwrap().len(), 1);

        // 2. Soverin -> RFC 7591 public DCR with scope "imap offline_access"
        let sov_http = ScriptedHttp::new(vec![
            json_resp(
                200,
                r#"{
                    "issuer": "https://soverin.net",
                    "authorization_endpoint": "https://soverin.net/oauth/authorize",
                    "token_endpoint": "https://soverin.net/oauth/token",
                    "registration_endpoint": "https://soverin.net/oauth/register",
                    "client_id_metadata_document_supported": false,
                    "code_challenge_methods_supported": ["S256"],
                    "token_endpoint_auth_methods_supported": ["none"],
                    "scopes_supported": ["imap", "offline_access"]
                }"#,
            ),
            json_resp(
                201,
                r#"{"client_id": "sov-dcr-77", "token_endpoint_auth_method": "none"}"#,
            ),
        ]);
        let sov = begin_sign_in_with(
            dir.path(),
            &sov_http,
            &BeginEmailOAuthRequest {
                email: "maya@soverin.net".into(),
                username: None,
                provider_id: Some("soverin".into()),
                issuer: "https://soverin.net".into(),
                host: "imap.soverin.net".into(),
                port: 993,
                tls_mode: TlsMode::ImplicitTls,
                broker_redirect_uri: Some("http://127.0.0.1:49200/callback".into()),
                sent_folder_override: None,
                extra_owner_aliases: Vec::new(),
            },
        )
        .expect("Soverin DCR begin");
        assert_eq!(sov.registration_mode, RegistrationMode::Dcr);
        assert_eq!(sov.client_id, "sov-dcr-77");
        assert!(sov.resource.is_none());
        assert!(sov.authorize_url.contains("scope=imap%20offline_access"));
        begin_install(&sov).unwrap();
        assert!(matches!(
            active_attempt_named(&sov.attempt_id),
            Err(EmailOAuthOutcome::Busy)
        ));
        assert!(!cancel_attempt(Some(&sov.attempt_id)));
        assert!(set_active_attempt(fm).is_err());
        assert_eq!(
            attempt_status(&sov.attempt_id).state,
            EmailOAuthAttemptState::Pending
        );
        finish_and_clear_attempt(&sov, EmailOAuthOutcome::Storage, None);
        assert_eq!(
            attempt_status(&sov.attempt_id).reason,
            Some(EmailOAuthOutcome::Storage)
        );
    }

    #[test]
    fn exchange_persists_oauth_tokens_and_retries_once_on_imap_auth_rejection() {
        exchange_fixture(Finish::Success);
    }

    #[test]
    fn a_lock_after_authorization_starts_preserves_the_previous_mailbox() {
        exchange_fixture(Finish::Locked);
        exchange_fixture(Finish::LockedDuringVerification);
    }

    #[derive(Clone, Copy)]
    enum Finish {
        Success,
        Locked,
        LockedDuringVerification,
        Unopenable,
        Recover,
        Rollback,
        Empty,
        Different,
        Refused,
        Cancelled,
        Disconnected,
        Superseded,
        Concurrent,
        Reconnect,
    }

    #[test]
    fn open_setup_respects_verification_cancellation_and_mailbox_changes() {
        for case in [
            Finish::Unopenable,
            Finish::Recover,
            Finish::Rollback,
            Finish::Empty,
            Finish::Different,
            Finish::Refused,
            Finish::Cancelled,
            Finish::Disconnected,
            Finish::Superseded,
            Finish::Concurrent,
            Finish::Reconnect,
        ] {
            exchange_fixture(case);
        }
    }

    fn exchange_fixture(case: Finish) {
        let _guard = ACTIVE_ATTEMPT_TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let dir = TempDir::new().unwrap();
        let http = Arc::new(ScriptedHttp::new(vec![
            json_resp(
                200,
                r#"{
                    "issuer": "https://api.fastmail.com",
                    "authorization_endpoint": "https://api.fastmail.com/oauth/authorize",
                    "token_endpoint": "https://api.fastmail.com/oauth/refresh",
                    "revocation_endpoint": "https://api.fastmail.com/oauth/revoke",
                    "client_id_metadata_document_supported": true,
                    "authorization_response_iss_parameter_supported": true,
                    "code_challenge_methods_supported": ["S256"],
                    "token_endpoint_auth_methods_supported": ["none"],
                    "scopes_supported": ["urn:ietf:params:oauth:scope:mail", "offline_access"],
                    "protected_resources": ["imap.fastmail.com"]
                }"#,
            ),
            json_resp(
                200,
                r#"{"access_token":"at-initial","refresh_token":"rt-1","token_type":"Bearer","expires_in":3600,"scope":"urn:ietf:params:oauth:scope:mail offline_access"}"#,
            ),
            json_resp(
                200,
                r#"{"access_token":"at-rotated","refresh_token":"rt-2","token_type":"Bearer","expires_in":3600,"scope":"urn:ietf:params:oauth:scope:mail offline_access"}"#,
            ),
            json_resp(200, "{}"),
        ]));

        let root = dir.path();
        if !matches!(
            case,
            Finish::Success
                | Finish::Locked
                | Finish::LockedDuringVerification
                | Finish::Concurrent
        ) {
            save_fastmail_sign_in(root, u64::MAX);
            store::write_credentials(root, Some(&fastmail_config().to_credentials())).unwrap();
        }
        let attempt = begin_sign_in_with(
            dir.path(),
            http.as_ref(),
            &BeginEmailOAuthRequest {
                email: "maya@fastmail.com".into(),
                username: matches!(case, Finish::Success | Finish::Different)
                    .then(|| "Maya@fastmail.com".into()),
                provider_id: Some("fastmail".into()),
                issuer: "https://api.fastmail.com".into(),
                host: "imap.fastmail.com".into(),
                port: 993,
                tls_mode: TlsMode::ImplicitTls,
                broker_redirect_uri: Some("app.solstone:/callback".into()),
                sent_folder_override: None,
                extra_owner_aliases: Vec::new(),
            },
        )
        .unwrap();

        let callback = format!(
            "app.solstone:/callback?code=code-123&state={}&iss=https%3A%2F%2Fapi.fastmail.com",
            attempt.expected_state
        );
        if matches!(case, Finish::Unopenable | Finish::Recover) {
            let path = root.join(crate::sign_in::MAIL_SIGN_IN_REL);
            let original = std::fs::read(&path).unwrap();
            std::fs::remove_file(root.join(solstone_core_sign_in_custody::KEY_FILE)).unwrap();
            if matches!(case, Finish::Unopenable) {
                std::fs::create_dir_all(root.join("config/email/choice.json")).unwrap();
            }
            let result = finish_with(
                root,
                http.as_ref(),
                &attempt,
                Some(&callback),
                Duration::from_secs(5),
                &CallbackCopy::english(),
                http.as_ref(),
                |_| Ok(vec![crate::imap::MailboxInfo::default()]),
                || matches!(case, Finish::Recover),
            );
            if matches!(case, Finish::Recover) {
                result.unwrap();
                let cfg = load_stored_connection_config(root).unwrap();
                let mut seen = false;
                let _ = open_imap_with(root, http.clone(), &cfg, |config| {
                    assert_eq!(config.oauth_access_token.as_deref(), Some("at-initial"));
                    seen = true;
                    Err(EmailError::ImapDisabled)
                });
                assert!(seen);
            } else {
                assert_eq!(result, Err(EmailOAuthOutcome::Storage));
                assert_eq!(std::fs::read(path).unwrap(), original);
            }
            return;
        }
        if !matches!(
            case,
            Finish::Success | Finish::Locked | Finish::LockedDuringVerification
        ) {
            let before = load_credential_file(root, &service_id());
            let renewal = format!("{}.renewal", crate::sign_in::MAIL_SIGN_IN_REL);
            if matches!(case, Finish::Rollback) {
                solstone_core_sign_in_custody::store(root, &renewal, b"pending").unwrap();
            }
            let result = finish_with(
                root,
                http.as_ref(),
                &attempt,
                Some(&callback),
                Duration::from_secs(5),
                &CallbackCopy::english(),
                http.as_ref(),
                |_| {
                    match case {
                        Finish::Empty => return Ok(Vec::new()),
                        Finish::Different => (),
                        Finish::Rollback => {
                            std::fs::create_dir_all(root.join("config/email/choice.json")).unwrap();
                        }
                        Finish::Refused => return Err(EmailError::AuthFailed),
                        Finish::Cancelled => assert!(cancel_attempt(Some(&attempt.attempt_id))),
                        Finish::Disconnected => {
                            store::write_credentials(root, None).unwrap();
                            solstone_core_sign_in_custody::remove(
                                root,
                                crate::sign_in::MAIL_SIGN_IN_REL,
                            )
                            .unwrap();
                        }
                        Finish::Superseded => {
                            let mut next = attempt.clone();
                            next.attempt_id.push('x');
                            set_active_attempt(next).unwrap();
                            assert!(!cancel_attempt(Some(&attempt.attempt_id)));
                        }
                        Finish::Concurrent => {
                            store::write_credentials(
                                root,
                                Some(&fastmail_config().to_credentials()),
                            )
                            .unwrap();
                        }
                        Finish::Reconnect => {
                            assert_eq!(
                                finish_with(
                                    root,
                                    http.as_ref(),
                                    &attempt,
                                    Some(&callback),
                                    Duration::from_secs(5),
                                    &CallbackCopy::english(),
                                    http.as_ref(),
                                    |_| unreachable!(),
                                    || unreachable!()
                                ),
                                Err(EmailOAuthOutcome::Busy)
                            );
                        }
                        _ => unreachable!(),
                    }
                    Ok(vec![crate::imap::MailboxInfo {
                        name: "INBOX".into(),
                        ..Default::default()
                    }])
                },
                || {
                    assert!(matches!(case, Finish::Reconnect));
                    assert_eq!(
                        attempt_status(&attempt.attempt_id).state,
                        EmailOAuthAttemptState::Pending
                    );
                    assert!(!cancel_attempt(Some(&attempt.attempt_id)));
                    assert!(store::is_sync_locked(root));
                    true
                },
            );
            if matches!(case, Finish::Reconnect) {
                assert!(result.unwrap());
                assert_eq!(
                    attempt_status(&attempt.attempt_id).state,
                    EmailOAuthAttemptState::SignedIn
                );
            } else {
                assert!(result.is_err());
                if matches!(case, Finish::Empty) {
                    assert_eq!(result, Err(EmailOAuthOutcome::ImapFailed));
                }
                if matches!(case, Finish::Rollback) {
                    assert_eq!(result, Err(EmailOAuthOutcome::Storage));
                    assert_eq!(
                        solstone_core_sign_in_custody::load(root, &renewal).unwrap(),
                        solstone_core_sign_in_custody::Loaded::Present(b"pending".to_vec())
                    );
                }
                if matches!(case, Finish::Disconnected) {
                    assert!(store::read_credentials(root).unwrap().is_none());
                    assert!(!has_oauth_tokens(root));
                } else {
                    assert_eq!(load_credential_file(root, &service_id()), before);
                    assert!(store::read_credentials(root).unwrap().is_some());
                }
            }
            cancel_active_attempt();
            return;
        }
        if matches!(case, Finish::Locked | Finish::LockedDuringVerification) {
            let root = dir.path();
            let rel = crate::sign_in::MAIL_SIGN_IN_REL;
            let marker = root.join(".test-locked-keyring");
            solstone_core_sign_in_custody::store(root, rel, b"previous").unwrap();
            let before = std::fs::read(root.join(rel)).unwrap();
            if matches!(case, Finish::Locked) {
                std::fs::write(&marker, b"").unwrap();
            } else {
                solstone_core_sign_in_custody::remove(root, rel).unwrap();
            }
            let outcome = finish_with(
                root,
                http.as_ref(),
                &attempt,
                Some(&callback),
                Duration::from_secs(5),
                &CallbackCopy::english(),
                http.as_ref(),
                |_| {
                    assert!(matches!(case, Finish::LockedDuringVerification));
                    std::fs::write(&marker, b"").unwrap();
                    Ok(vec![crate::imap::MailboxInfo::default()])
                },
                || unreachable!(),
            );
            assert!(matches!(outcome, Err(EmailOAuthOutcome::StoreUnavailable)));
            let status = serde_json::to_value(attempt_status(&attempt.attempt_id)).unwrap();
            assert_eq!(
                status["reason"],
                EmailOAuthOutcome::StoreUnavailable.as_str()
            );
            std::fs::remove_file(marker).unwrap();
            if matches!(case, Finish::LockedDuringVerification) {
                assert!(!root.join(rel).exists());
                return;
            }
            assert_eq!(before, std::fs::read(root.join(rel)).unwrap());
            assert_eq!(
                solstone_core_sign_in_custody::load(root, rel).unwrap(),
                solstone_core_sign_in_custody::Loaded::Present(b"previous".to_vec())
            );
            cancel_active_attempt();
            return;
        }
        finish_with(
            dir.path(),
            http.as_ref(),
            &attempt,
            Some(&callback),
            Duration::from_secs(5),
            &CallbackCopy::english(),
            http.as_ref(),
            |cfg| {
                assert_eq!(cfg.oauth_access_token.as_deref(), Some("at-initial"));
                assert!(!has_oauth_tokens(dir.path()));
                assert!(store::read_credentials(dir.path()).unwrap().is_none());
                Ok(vec![crate::imap::MailboxInfo {
                    name: "INBOX".into(),
                    ..Default::default()
                }])
            },
            || false,
        )
        .unwrap();
        assert_eq!(
            attempt_status(&attempt.attempt_id).state,
            EmailOAuthAttemptState::SignedIn
        );
        assert!(!cancel_attempt(Some(&attempt.attempt_id)));
        assert!(matches!(
            active_attempt_named(&attempt.attempt_id),
            Err(EmailOAuthOutcome::SignedIn)
        ));
        assert!(has_oauth_tokens(dir.path()));
        let stored = store::read_credentials(root).unwrap().unwrap();
        assert!(stored.app_password.is_empty());
        for path in ["config/journal.json", "config/email/account.json"] {
            let raw = std::fs::read_to_string(root.join(path)).unwrap();
            assert!(!raw.contains("at-initial") && !raw.contains("rt-1"));
        }
        let reloaded = load_stored_connection_config(dir.path()).unwrap();
        assert_eq!(reloaded.auth_mode, AuthMode::OAuth);
        assert!(reloaded.oauth_access_token.is_none());
        assert!(reloaded.password.is_empty());
        assert_eq!(reloaded.username, "Maya@fastmail.com");

        // Simulate IMAP rejecting `at-initial`, forcing a single locked refresh -> `at-rotated`.
        let mut seen_tokens = Vec::new();
        let err = open_imap_with(
            dir.path(),
            Arc::clone(&http) as Arc<dyn OAuthHttpClient>,
            &reloaded,
            |c| {
                let tok = c.oauth_access_token.clone().unwrap();
                seen_tokens.push(tok.clone());
                if tok == "at-initial" {
                    Err(EmailError::AuthFailed)
                } else {
                    Err(EmailError::ImapDisabled)
                }
            },
        );
        assert!(matches!(err, Err(EmailError::ImapDisabled)));
        assert_eq!(seen_tokens, vec!["at-initial", "at-rotated"]);

        let mut wrong = reloaded.clone();
        wrong.username.make_ascii_lowercase();
        assert!(
            open_imap_with(dir.path(), http.clone(), &wrong, |_| panic!("wrong login")).is_err()
        );
        wrong = reloaded.clone();
        wrong.port = 143;
        assert!(
            open_imap_with(dir.path(), http.clone(), &wrong, |_| panic!("wrong port")).is_err()
        );
        // Sign-out revokes refresh token and removes config/email-sign-in.json.
        assert!(sign_out_with(
            dir.path(),
            Arc::clone(&http) as Arc<dyn OAuthHttpClient>
        ));
        assert!(!has_oauth_tokens(dir.path()));
    }

    fn fastmail_config() -> ImapConnectionConfig {
        ImapConnectionConfig::oauth(
            "maya@fastmail.com",
            None,
            "imap.fastmail.com",
            993,
            TlsMode::ImplicitTls,
            "unused",
            Some("fastmail"),
            Some("https://api.fastmail.com"),
        )
        .map(|mut cfg| {
            cfg.oauth_access_token = None;
            cfg
        })
        .unwrap()
    }

    fn save_fastmail_sign_in(root: &Path, expires_at: u64) {
        let service = service_id();
        let mut doc = OAuthCredentialDoc::new(&service, "https://api.fastmail.com/oauth/refresh");
        doc.epoch = 1;
        doc.issuer = Some("https://api.fastmail.com".into());
        doc.account_label = Some("maya@fastmail.com".into());
        doc.registration = Some(ClientRegistration {
            client_id: "client-1".into(),
            client_secret: None,
            mode: RegistrationMode::Dcr,
            client_refused: false,
        });
        doc.tokens = Some(OAuthTokens {
            access_token: "at-1".into(),
            refresh_token: Some("rt-1".into()),
            token_type: "Bearer".into(),
            expires_at: Some(expires_at),
            scopes: Vec::new(),
        });
        save_credential_file(root, &service, &doc).unwrap();
    }

    #[test]
    fn open_mail_rejects_a_different_grant_before_dial_or_refresh() {
        let dir = TempDir::new().unwrap();
        let root = dir.path();
        let http = Arc::new(ScriptedHttp::new(vec![]));
        for expiry in [u64::MAX, 1] {
            save_fastmail_sign_in(root, expiry);
            if expiry == 1 {
                let renewal = format!("{}.renewal", crate::sign_in::MAIL_SIGN_IN_REL);
                solstone_core_sign_in_custody::store(root, &renewal, b"pending").unwrap();
            }
            let mut cfg = fastmail_config();
            cfg.account = "other@example.org".into();
            let mut dialed = false;
            let result = open_imap_with(root, http.clone(), &cfg, |_| {
                dialed = true;
                Err(EmailError::ImapDisabled)
            });
            assert!(!dialed);
            assert!(http.requests.lock().unwrap().is_empty());
            assert!(result.is_err());
        }
    }

    #[test]
    fn legacy_mail_checks_issuer_and_advertised_or_same_domain_host() {
        let dir = TempDir::new().unwrap();
        let root = dir.path();
        save_fastmail_sign_in(root, u64::MAX);
        let LoadResult::Present(mut doc) = load_credential_file(root, &service_id()) else {
            panic!()
        };
        let cfg = fastmail_config();
        assert!(matches_connection(&doc, &cfg));
        let mut other = cfg.clone();
        other.host = "mail.example.org".into();
        assert!(!matches_connection(&doc, &other));
        doc.resource = Some("imap.fastmail.com".into());
        other.host = "other.fastmail.com".into();
        assert!(!matches_connection(&doc, &other));
        assert!(matches_connection(&doc, &cfg));
        other = cfg.clone();
        other.oauth_issuer = Some("https://other.fastmail.com".into());
        assert!(!matches_connection(&doc, &other));
        doc.issuer = Some("https://accounts.google.com".into());
        other.oauth_issuer.clone_from(&doc.issuer);
        assert!(!matches_connection(&doc, &other));
    }

    #[test]
    fn rejected_token_never_retries_with_another_mailbox() {
        let dir = TempDir::new().unwrap();
        let root = dir.path();
        save_fastmail_sign_in(root, u64::MAX);
        let http = Arc::new(ScriptedHttp::new(vec![]));
        let mut calls = 0;
        let result = open_imap_with(root, http.clone(), &fastmail_config(), |_| {
            calls += 1;
            let LoadResult::Present(mut doc) = load_credential_file(root, &service_id()) else {
                panic!()
            };
            doc.account_label = Some("other@example.org".into());
            doc.tokens.as_mut().unwrap().access_token = "other".into();
            save_credential_file(root, &service_id(), &doc).unwrap();
            Err(EmailError::AuthFailed)
        });
        assert!(result.is_err());
        assert_eq!(calls, 1);
        assert!(http.requests.lock().unwrap().is_empty());
    }

    fn open_reason(root: &Path, http: Arc<dyn OAuthHttpClient>) -> Option<&'static str> {
        let err = open_imap_with(root, http, &fastmail_config(), |_| {
            Err(EmailError::ImapDisabled)
        });
        match err {
            Err(EmailError::ImapDisabled) => None,
            Err(err) => err.attention_reason(),
            Ok(_) => None,
        }
    }

    #[test]
    fn a_missing_or_unopenable_open_provider_sign_in_asks_for_a_fresh_one() {
        let http: Arc<dyn OAuthHttpClient> = Arc::new(ScriptedHttp::new(Vec::new()));
        let dir = TempDir::new().unwrap();
        assert_eq!(
            open_reason(dir.path(), Arc::clone(&http)),
            Some("mail_sign_in_needed")
        );

        save_fastmail_sign_in(dir.path(), now_unix_secs() + 3600);
        assert_eq!(open_reason(dir.path(), Arc::clone(&http)), None);
        // A restored or moved journal: the sealed sign-in is here, its key is not.
        std::fs::remove_file(dir.path().join(solstone_core_sign_in_custody::KEY_FILE)).unwrap();
        assert_eq!(
            open_reason(dir.path(), Arc::clone(&http)),
            Some("mail_sign_in_needed")
        );
    }

    #[test]
    fn a_refused_open_provider_refresh_keeps_its_reason() {
        let dir = TempDir::new().unwrap();
        save_fastmail_sign_in(dir.path(), 1);
        let http: Arc<dyn OAuthHttpClient> = Arc::new(ScriptedHttp::new(vec![json_resp(
            400,
            r#"{"error":"invalid_grant"}"#,
        )]));
        assert_eq!(open_reason(dir.path(), http), Some("auth_oauth_required"));
    }
}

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
    matches!(
        load_credential_file(journal_root, &service_id()),
        LoadResult::Present(doc) if doc.tokens.is_some()
    )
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

fn clear_active_if_same(attempt_id: &str) {
    if let Ok(mut guard) = ACTIVE_ATTEMPT.lock()
        && guard
            .as_ref()
            .is_some_and(|active| active.attempt_id == attempt_id)
    {
        *guard = None;
    }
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
                created_at_unix: attempt.created_at_unix,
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
    record_finished(attempt, outcome, error_code);
    clear_active_if_same(&attempt.attempt_id);
}

fn finished_outcome(attempt_id: &str) -> Option<(u64, EmailOAuthOutcome, Option<String>)> {
    FINISHED_ATTEMPTS.lock().ok().and_then(|finished| {
        finished
            .get(attempt_id)
            .map(|rec| (rec.created_at_unix, rec.outcome, rec.error_code.clone()))
    })
}

fn set_active_attempt(attempt: EmailOAuthAttempt) {
    if let Ok(mut guard) = ACTIVE_ATTEMPT.lock() {
        if let Some(previous) = guard.take() {
            previous.gate.cancel();
            record_finished(&previous, EmailOAuthOutcome::Cancelled, None);
        }
        *guard = Some(attempt);
    }
}

/// Cancel the active email OAuth sign-in attempt, if any.
pub fn cancel_active_attempt() {
    if let Ok(mut guard) = ACTIVE_ATTEMPT.lock()
        && let Some(previous) = guard.take()
    {
        previous.gate.cancel();
        record_finished(&previous, EmailOAuthOutcome::Cancelled, None);
    }
}

/// Look up the active attempt matching `attempt_id`.
pub fn active_attempt_named(
    attempt_id: &str,
) -> std::result::Result<EmailOAuthAttempt, EmailOAuthOutcome> {
    if let Ok(guard) = ACTIVE_ATTEMPT.lock()
        && let Some(attempt) = guard.as_ref()
        && attempt.attempt_id == attempt_id
    {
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
            .map(|attempt| attempt.created_at_unix)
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
    req: &BeginEmailOAuthRequest,
) -> std::result::Result<EmailOAuthAttempt, EmailOAuthBeginError> {
    let http = SsrfHttpsClient::new();
    begin_sign_in_with(&http, req)
}

/// Begin an email OAuth sign-in attempt using an explicit HTTP client (for tests).
pub fn begin_sign_in_with(
    http: &dyn OAuthHttpClient,
    req: &BeginEmailOAuthRequest,
) -> std::result::Result<EmailOAuthAttempt, EmailOAuthBeginError> {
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
    };
    set_active_attempt(attempt.clone());
    Ok(attempt)
}

/// Exchange the callback authorization code, save `config/email-sign-in.json` (`0o600`),
/// and return a ready-to-verify [`ImapConnectionConfig`] carrying the fresh bearer token.
///
/// The caller is responsible for immediately verifying read-only IMAP access and calling
/// [`sign_out`] if verification fails so orphaned tokens are never left behind.
pub fn exchange_and_store_tokens(
    journal_root: &Path,
    attempt: &EmailOAuthAttempt,
    callback_input: Option<&str>,
    timeout: Duration,
    copy: &CallbackCopy,
) -> std::result::Result<ImapConnectionConfig, EmailOAuthOutcome> {
    let http = SsrfHttpsClient::new();
    exchange_and_store_tokens_with(journal_root, &http, attempt, callback_input, timeout, copy)
}

/// Testable variant of [`exchange_and_store_tokens`] accepting a custom [`OAuthHttpClient`].
pub fn exchange_and_store_tokens_with(
    journal_root: &Path,
    http: &dyn OAuthHttpClient,
    attempt: &EmailOAuthAttempt,
    callback_input: Option<&str>,
    timeout: Duration,
    copy: &CallbackCopy,
) -> std::result::Result<ImapConnectionConfig, EmailOAuthOutcome> {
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
                Err(CallbackError::Cancelled) => return Err(EmailOAuthOutcome::Cancelled),
                Err(CallbackError::Timeout) => return Err(EmailOAuthOutcome::Expired),
                Err(_) => return Err(EmailOAuthOutcome::CallbackInvalid),
            }
        }
    };

    // Wrong state, wrong redirect URI, or malformed input never consumes the pending attempt.
    let validated = match outcome {
        CallbackOutcome::Accepted(cb) => cb,
        CallbackOutcome::Ignored(_) => {
            respond_to_callback_stream_with_copy(response_stream.as_mut(), false, copy);
            return Err(EmailOAuthOutcome::CallbackInvalid);
        }
        CallbackOutcome::ProviderError { error, .. } => {
            let failure = if error == "access_denied" {
                EmailOAuthOutcome::Denied
            } else {
                EmailOAuthOutcome::ExchangeFailed
            };
            let _ = attempt.gate.try_claim(claim_source, now_unix_secs());
            respond_to_callback_stream_with_copy(response_stream.as_mut(), false, copy);
            return Err(failure);
        }
        CallbackOutcome::InvalidForAttempt(_) => {
            let _ = attempt.gate.try_claim(claim_source, now_unix_secs());
            respond_to_callback_stream_with_copy(response_stream.as_mut(), false, copy);
            return Err(EmailOAuthOutcome::CallbackInvalid);
        }
    };

    match attempt.gate.try_claim(claim_source, now_unix_secs()) {
        ClaimResult::Claimed => {}
        ClaimResult::Cancelled => {
            respond_to_callback_stream_with_copy(response_stream.as_mut(), false, copy);
            return Err(EmailOAuthOutcome::Cancelled);
        }
        ClaimResult::Expired | ClaimResult::AlreadyClaimed { .. } => {
            respond_to_callback_stream_with_copy(response_stream.as_mut(), false, copy);
            return Err(EmailOAuthOutcome::Expired);
        }
    }

    let exchanged = match exchange_authorization_code(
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
    ) {
        Ok(tokens) => tokens,
        Err(_) => {
            respond_to_callback_stream_with_copy(response_stream.as_mut(), false, copy);
            return Err(EmailOAuthOutcome::ExchangeFailed);
        }
    };

    let now = now_unix_secs();
    let expires_at = exchanged.expires_in.map(|secs| now.saturating_add(secs));
    let service = service_id();
    let save_res = (|| -> std::result::Result<(), EmailOAuthOutcome> {
        let _lock = acquire_credential_lock(journal_root, &service, Duration::from_secs(45))
            .map_err(|_| EmailOAuthOutcome::Busy)?;
        // Never move the working credential aside before the replacement
        // commits. The shared reader collapses a locked key and bad JSON.
        use solstone_core_sign_in_custody::{self as custody, Loaded};
        let prev_epoch = match custody::load(journal_root, crate::sign_in::MAIL_SIGN_IN_REL) {
            Ok(Loaded::Present(bytes)) => serde_json::from_slice::<OAuthCredentialDoc>(&bytes)
                .ok()
                .filter(|doc| doc.validate_invariants(&service))
                .map_or(0, |doc| doc.epoch),
            Ok(Loaded::Absent | Loaded::Unopenable) => 0,
            Ok(Loaded::Unavailable) | Err(_) => return Err(EmailOAuthOutcome::Storage),
        };
        let mut doc = OAuthCredentialDoc::new(&service, &attempt.token_endpoint);
        doc.epoch = prev_epoch.saturating_add(1).max(1);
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
        save_credential_file(journal_root, &service, &doc)
            .map_err(|_| EmailOAuthOutcome::Storage)?;
        Ok(())
    })();

    if let Err(outcome) = save_res {
        respond_to_callback_stream_with_copy(response_stream.as_mut(), false, copy);
        return Err(outcome);
    }

    respond_to_callback_stream_with_copy(response_stream.as_mut(), true, copy);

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
    Ok(cfg)
}

/// Map `solstone-core-oauth` credential errors into typed [`EmailError`] values.
fn map_credential_error(err: CredentialError) -> EmailError {
    match err {
        CredentialError::SignInRequired | CredentialError::Refused(_) => EmailError::OAuthRequired,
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
    let view = mgr.access_token().map_err(map_credential_error)?;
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
    let view = mgr.access_token().map_err(map_credential_error)?;
    let first_token = view.access_token.clone();

    let mut cfg = base_cfg.clone();
    cfg.oauth_access_token = Some(first_token.clone());
    match dial(&cfg) {
        Ok(src) => Ok(src),
        Err(EmailError::AuthFailed) => {
            let refreshed = mgr
                .access_token_after_rejection(&first_token)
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
    if has_oauth_tokens(root) {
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
        cancel_active_attempt();
    }

    #[test]
    fn exchange_persists_oauth_tokens_and_retries_once_on_imap_auth_rejection() {
        exchange_fixture(false);
    }

    #[test]
    fn a_lock_after_authorization_starts_preserves_the_previous_mailbox() {
        exchange_fixture(true);
    }

    fn exchange_fixture(lock_before_finish: bool) {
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

        let attempt = begin_sign_in_with(
            http.as_ref(),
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
        .unwrap();

        let callback = format!(
            "app.solstone:/callback?code=code-123&state={}&iss=https%3A%2F%2Fapi.fastmail.com",
            attempt.expected_state
        );
        if lock_before_finish {
            let root = dir.path();
            let rel = crate::sign_in::MAIL_SIGN_IN_REL;
            let marker = root.join(".test-locked-keyring");
            solstone_core_sign_in_custody::store(root, rel, b"previous").unwrap();
            let before = std::fs::read(root.join(rel)).unwrap();
            std::fs::write(&marker, b"").unwrap();
            let outcome = exchange_and_store_tokens_with(
                root,
                http.as_ref(),
                &attempt,
                Some(&callback),
                Duration::from_secs(5),
                &CallbackCopy::english(),
            );
            assert!(matches!(outcome, Err(EmailOAuthOutcome::Storage)));
            std::fs::remove_file(marker).unwrap();
            assert_eq!(before, std::fs::read(root.join(rel)).unwrap());
            assert_eq!(
                solstone_core_sign_in_custody::load(root, rel).unwrap(),
                solstone_core_sign_in_custody::Loaded::Present(b"previous".to_vec())
            );
            cancel_active_attempt();
            return;
        }
        let cfg = exchange_and_store_tokens_with(
            dir.path(),
            http.as_ref(),
            &attempt,
            Some(&callback),
            Duration::from_secs(5),
            &CallbackCopy::english(),
        )
        .expect("token exchange succeeds");
        assert_eq!(cfg.auth_mode, AuthMode::OAuth);
        assert_eq!(cfg.oauth_access_token.as_deref(), Some("at-initial"));
        assert!(has_oauth_tokens(dir.path()));

        // Verify stored credentials in journal.json omit any secret password or bearer token.
        let stored_creds = cfg.to_credentials();
        assert!(stored_creds.app_password.is_empty());
        assert_eq!(stored_creds.auth_mode, AuthMode::OAuth);
        store::write_credentials(dir.path(), Some(&stored_creds)).unwrap();
        let reloaded = load_stored_connection_config(dir.path()).unwrap();
        assert_eq!(reloaded.auth_mode, AuthMode::OAuth);
        assert!(reloaded.oauth_access_token.is_none());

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

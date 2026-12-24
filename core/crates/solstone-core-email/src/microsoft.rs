// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Read-only Microsoft Graph v1.0 email source for personal Outlook.com, Hotmail,
//! Live, and MSN accounts.
//!
//! Implements [`ImapSource`] so header-only scan, selection, attachments, and
//! mailbox deletion reconciliation stay on the shared email pipeline.
//!
//! Security and read-only invariants:
//! - Delegated read-only `Mail.Read` (+ `openid`, `offline_access`) only; no IMAP
//!   route or password fallback.
//! - Pure stateless `HTTP GET` requests to `https://graph.microsoft.com/v1.0/`;
//!   zero `/delta` endpoints and zero `POST /$batch` calls.
//! - Every outbound request passes through [`classify_request`]; scan-phase calls
//!   never request or accept `body`, `bodyPreview`, `uniqueBody`, `contentBytes`,
//!   or `/$value`.
//! - Tokens stay strictly in sign-in custody (`config/microsoft-sign-in.json`),
//!   never in `journal.json`. Rotating refreshes use a file lock and crash-recovery
//!   sidecar with the same protection as the primary sign-in.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use solstone_core_journal_io::atomic::{AtomicWriteOptions, atomic_replace};
use solstone_core_journal_io::locking::{LockOptions, hold_lock};
use solstone_core_oauth::oidc::{
    JwksCache, MICROSOFT_CONSUMERS_ISSUER, MICROSOFT_CONSUMERS_JWKS_URL, OidcVerifyError,
    VerifiedIdToken,
};
use solstone_core_oauth::ssrf::{
    HttpRequest, HttpResponse, OAuthHttpClient, SsrfFetchError, SsrfHttpsClient, validate_https_url,
};
use solstone_core_oauth::{encode_form, extract_oauth_error_code, percent_decode, percent_encode};
use solstone_core_sign_in_custody::{self as custody, Loaded};

use crate::cache::HeaderCache;
use crate::error::{EmailError, Result};
use crate::folders::FolderRole;
use crate::headers;
use crate::imap::{
    DEFAULT_RECONNECT_BACKOFF, DEFAULT_RECONNECT_RETRIES, ImapSource, MailboxInfo,
    RemoteMessageStatus, TrackedMessage, WireAudit,
};
use crate::model::{Header, Location, Part};
use crate::sign_in::{MICROSOFT_SIGN_IN_REL, MICROSOFT_SIGN_IN_RENEWAL_REL};
use crate::store::{self, ImapConnectionConfig};

pub const MICROSOFT_MAIL_READ_SCOPE: &str = "https://graph.microsoft.com/Mail.Read";
pub const MICROSOFT_REQUEST_SCOPES: &str =
    "https://graph.microsoft.com/Mail.Read openid offline_access";
pub const AUTH_URL: &str = "https://login.microsoftonline.com/consumers/oauth2/v2.0/authorize";
pub const TOKEN_URL: &str = "https://login.microsoftonline.com/consumers/oauth2/v2.0/token";
pub const DEVICE_CODE_URL: &str =
    "https://login.microsoftonline.com/consumers/oauth2/v2.0/devicecode";
pub const GRAPH_ORIGIN: &str = "https://graph.microsoft.com";
pub const MICROSOFT_MAILBOX_NAME: &str = "Microsoft Mail";

/// Explicit response-body caps for `SsrfHttpsClient` (well above its 64 KiB default).
pub const MICROSOFT_TOKEN_MAX_BYTES: usize = 256 * 1024;
pub const MICROSOFT_LIST_MAX_BYTES: usize = 4 * 1024 * 1024;
pub const MICROSOFT_METADATA_MAX_BYTES: usize = 2 * 1024 * 1024;
pub const MICROSOFT_BODY_MAX_BYTES: usize = 16 * 1024 * 1024;

const EXPIRY_SKEW_MS: i64 = 60_000;
const REFRESH_LOCK_TIMEOUT: Duration = Duration::from_secs(45);
const MAX_THROTTLE_RETRIES: usize = 3;
/// Checks in a row that may go unanswered before a deletion pass stops asking.
const MAX_UNANSWERED_CHECKS: usize = 3;
const MAX_RETRY_AFTER_SECS: u64 = 30;
const LIST_PAGE_SIZE: u32 = 999;

/// Microsoft AADSTS error codes indicating revoked, expired, or interaction-required grants.
const STOPPED_AADSTS_CODES: &[u64] = &[50058, 50076, 50173, 65001, 70000, 70008, 700082];

const MESSAGE_SCAN_SELECT: &str = "id,parentFolderId,subject,from,sender,toRecipients,ccRecipients,bccRecipients,sentDateTime,receivedDateTime,isDraft,internetMessageId,internetMessageHeaders,hasAttachments";
const ATTACHMENT_SCAN_SELECT: &str =
    "id,name,contentType,size,isInline,microsoft.graph.fileAttachment/contentId";

/// Public Entra OAuth client for personal Microsoft accounts (no client secret).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MicrosoftClient {
    pub id: String,
}

/// `true` only when a client id is present and the offer switch is on.
#[must_use]
pub fn sign_in_offered(client_id: Option<&str>, offered_switch: bool) -> bool {
    offered_switch && client_id.is_some_and(|id| !id.is_empty())
}

#[must_use]
pub fn compiled_client_id() -> Option<&'static str> {
    option_env!("SOLSTONE_MICROSOFT_CLIENT_ID").filter(|id| !id.is_empty())
}

#[must_use]
pub fn compiled_sign_in_offered() -> bool {
    sign_in_offered(
        compiled_client_id(),
        option_env!("SOLSTONE_MICROSOFT_SIGN_IN_OFFERED") == Some("1"),
    )
}

#[must_use]
pub fn compiled_microsoft_client() -> Option<MicrosoftClient> {
    Some(MicrosoftClient {
        id: compiled_client_id()?.to_owned(),
    })
}

/// Validate a space-delimited Microsoft granted scope string.
///
/// Requires `Mail.Read` (with or without `https://graph.microsoft.com/` prefix) and
/// rejects any scope outside `{mail.read, openid, offline_access, profile, email}`.
#[must_use]
pub fn is_view_only_scope(scope: &str) -> bool {
    let mut has_mail_read = false;
    let mut any_token = false;
    for raw in scope.split_whitespace() {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        any_token = true;
        let lower = trimmed.to_ascii_lowercase();
        let normalized = lower
            .strip_prefix("https://graph.microsoft.com/")
            .unwrap_or(lower.as_str());
        match normalized {
            "mail.read" => has_mail_read = true,
            "openid" | "offline_access" | "profile" | "email" => {}
            _ => return false,
        }
    }
    any_token && has_mail_read
}

/// Tokens held by a [`MicrosoftTokenStore`]. Never written into `journal.json`.
#[derive(Clone)]
pub struct StoredMicrosoftTokens {
    pub access_token: String,
    pub refresh_token: Option<String>,
    pub expires_at_ms: Option<i64>,
    pub account: String,
    pub subject: String,
}

impl std::fmt::Debug for StoredMicrosoftTokens {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StoredMicrosoftTokens")
            .field("account", &self.account)
            .field("has_subject", &(!self.subject.is_empty()))
            .field("has_access", &(!self.access_token.is_empty()))
            .field("has_refresh", &self.refresh_token.is_some())
            .field("expires_at_ms", &self.expires_at_ms)
            .finish()
    }
}

#[derive(Clone, Serialize, Deserialize)]
struct MicrosoftSignInDoc {
    version: u32,
    account: String,
    subject: String,
    access_token: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    refresh_token: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    expires_at_ms: Option<i64>,
}

impl From<&StoredMicrosoftTokens> for MicrosoftSignInDoc {
    fn from(tokens: &StoredMicrosoftTokens) -> Self {
        Self {
            version: 1,
            account: tokens.account.clone(),
            subject: tokens.subject.clone(),
            access_token: tokens.access_token.clone(),
            refresh_token: tokens.refresh_token.clone(),
            expires_at_ms: tokens.expires_at_ms,
        }
    }
}

impl TryFrom<MicrosoftSignInDoc> for StoredMicrosoftTokens {
    type Error = EmailError;

    fn try_from(doc: MicrosoftSignInDoc) -> Result<Self> {
        if doc.version != 1
            || doc.access_token.trim().is_empty()
            || doc.subject.trim().is_empty()
            || doc.account.trim().is_empty()
        {
            return Err(EmailError::MicrosoftSignInNeeded);
        }
        Ok(Self {
            access_token: doc.access_token,
            refresh_token: doc.refresh_token,
            expires_at_ms: doc.expires_at_ms,
            account: doc.account,
            subject: doc.subject,
        })
    }
}

#[derive(Serialize, Deserialize)]
struct HeldMicrosoftRenewal {
    version: u32,
    spent_refresh_token: String,
    doc: MicrosoftSignInDoc,
}

/// Where a Microsoft sign-in is kept, plus serialized rotating-refresh commit.
pub trait MicrosoftTokenStore: Send {
    /// `Ok(None)` when no sign-in is held.
    fn load(&self) -> Result<Option<StoredMicrosoftTokens>>;
    fn store(&self, tokens: &StoredMicrosoftTokens) -> Result<()>;
    fn clear(&self) -> Result<()>;

    /// Acquire the store's refresh lock, recover any renewal, refresh if needed,
    /// and commit rotated tokens crash-durably.
    fn locked_refresh(
        &self,
        expected_subject: &str,
        force: bool,
        now_ms: i64,
        refresh: &mut dyn FnMut(&StoredMicrosoftTokens) -> Result<StoredMicrosoftTokens>,
    ) -> Result<StoredMicrosoftTokens>;
}

pub(crate) fn refresh_lock(root: &Path) -> Result<solstone_core_journal_io::FileLock> {
    let path = root.join(MICROSOFT_SIGN_IN_REL);
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| EmailError::Storage(e.to_string()))?;
    }
    hold_lock(
        &path,
        LockOptions {
            timeout: REFRESH_LOCK_TIMEOUT,
            ..LockOptions::default()
        },
    )
    .map_err(|e| EmailError::Storage(e.to_string()))
}

/// Journal's Microsoft sign-in kept by `solstone-core-sign-in-custody` at
/// `config/microsoft-sign-in.json` (plus `.renewal` sidecar on persistent tiers).
#[derive(Clone, Debug)]
pub struct CustodyMicrosoftTokenStore {
    root: PathBuf,
}

impl CustodyMicrosoftTokenStore {
    #[must_use]
    pub fn new(root: &Path) -> Self {
        Self {
            root: root.to_path_buf(),
        }
    }

    fn recover_or_clean_renewal(&self, primary: &mut StoredMicrosoftTokens) -> Result<()> {
        let loaded = custody::load(&self.root, MICROSOFT_SIGN_IN_RENEWAL_REL)
            .map_err(|err| EmailError::Storage(err.to_string()))?;
        match loaded {
            Loaded::Absent => Ok(()),
            Loaded::Unavailable => Err(EmailError::SignInStoreUnavailable),
            Loaded::Unopenable => {
                // Primary opened cleanly while `.renewal` is unopenable -> stale sidecar.
                custody::remove(&self.root, MICROSOFT_SIGN_IN_RENEWAL_REL)
                    .map_err(|err| EmailError::Storage(err.to_string()))
            }
            Loaded::Present(bytes) => {
                if let Ok(held) = serde_json::from_slice::<HeldMicrosoftRenewal>(&bytes)
                    && held.version == 1
                    && primary.refresh_token.as_deref() == Some(held.spent_refresh_token.as_str())
                    && let Ok(promoted) = StoredMicrosoftTokens::try_from(held.doc)
                    && promoted.subject == primary.subject
                {
                    self.store(&promoted)?;
                    *primary = promoted;
                }
                custody::remove(&self.root, MICROSOFT_SIGN_IN_RENEWAL_REL)
                    .map_err(|err| EmailError::Storage(err.to_string()))
            }
        }
    }

    fn commit_rotated_tokens(
        &self,
        spent_refresh: &str,
        updated: &StoredMicrosoftTokens,
    ) -> Result<()> {
        // Phase 1: write the `.renewal` sidecar before replacing primary.
        let held = HeldMicrosoftRenewal {
            version: 1,
            spent_refresh_token: spent_refresh.to_owned(),
            doc: MicrosoftSignInDoc::from(updated),
        };
        let held_bytes =
            serde_json::to_vec_pretty(&held).map_err(|err| EmailError::Storage(err.to_string()))?;
        custody::store(&self.root, MICROSOFT_SIGN_IN_RENEWAL_REL, &held_bytes)
            .map_err(|err| EmailError::Storage(err.to_string()))?;

        // Phase 2: write updated primary sign-in file.
        self.store(updated)?;

        // Phase 3: clear `.renewal` sidecar only after primary write committed.
        custody::remove(&self.root, MICROSOFT_SIGN_IN_RENEWAL_REL)
            .map_err(|err| EmailError::Storage(err.to_string()))
    }
}

impl MicrosoftTokenStore for CustodyMicrosoftTokenStore {
    fn load(&self) -> Result<Option<StoredMicrosoftTokens>> {
        let loaded = custody::load(&self.root, MICROSOFT_SIGN_IN_REL)
            .map_err(|err| EmailError::Storage(err.to_string()))?;
        match loaded {
            Loaded::Present(bytes) => {
                let doc: MicrosoftSignInDoc = serde_json::from_slice(&bytes)
                    .map_err(|_| EmailError::MicrosoftSignInNeeded)?;
                Ok(Some(StoredMicrosoftTokens::try_from(doc)?))
            }
            Loaded::Absent => Ok(None),
            Loaded::Unopenable => Err(EmailError::MicrosoftSignInNeeded),
            Loaded::Unavailable => Err(EmailError::SignInStoreUnavailable),
        }
    }

    fn store(&self, tokens: &StoredMicrosoftTokens) -> Result<()> {
        let doc = MicrosoftSignInDoc::from(tokens);
        let bytes =
            serde_json::to_vec_pretty(&doc).map_err(|err| EmailError::Storage(err.to_string()))?;
        custody::store(&self.root, MICROSOFT_SIGN_IN_REL, &bytes)
            .map_err(|err| EmailError::Storage(err.to_string()))
    }

    fn clear(&self) -> Result<()> {
        crate::sign_in::remove_microsoft(&self.root)
    }

    fn locked_refresh(
        &self,
        expected_subject: &str,
        force: bool,
        now_ms: i64,
        refresh: &mut dyn FnMut(&StoredMicrosoftTokens) -> Result<StoredMicrosoftTokens>,
    ) -> Result<StoredMicrosoftTokens> {
        let _file_lock = refresh_lock(&self.root)?;
        let mut current = self.load()?.ok_or(EmailError::MicrosoftSignInNeeded)?;
        if current.subject != expected_subject {
            return Err(EmailError::MicrosoftSignInNeeded);
        }
        self.recover_or_clean_renewal(&mut current)?;
        if !force
            && current
                .expires_at_ms
                .is_some_and(|exp| exp > now_ms.saturating_add(EXPIRY_SKEW_MS))
        {
            return Ok(current);
        }

        let spent = current
            .refresh_token
            .clone()
            .filter(|s| !s.is_empty())
            .ok_or(EmailError::MicrosoftSignInStopped)?;
        let updated = refresh(&current)?;
        if updated.subject != expected_subject {
            return Err(EmailError::MicrosoftSignInStopped);
        }
        self.commit_rotated_tokens(&spent, &updated)?;
        Ok(updated)
    }
}

/// In-memory store for tests and zero-disk pre-commit probes.
#[derive(Clone, Default)]
pub struct MemoryMicrosoftTokenStore {
    inner: Arc<Mutex<Option<StoredMicrosoftTokens>>>,
}

impl MemoryMicrosoftTokenStore {
    #[must_use]
    pub fn new(tokens: Option<StoredMicrosoftTokens>) -> Self {
        Self {
            inner: Arc::new(Mutex::new(tokens)),
        }
    }
}

impl MicrosoftTokenStore for MemoryMicrosoftTokenStore {
    fn load(&self) -> Result<Option<StoredMicrosoftTokens>> {
        Ok(self.inner.lock().unwrap_or_else(|e| e.into_inner()).clone())
    }

    fn store(&self, tokens: &StoredMicrosoftTokens) -> Result<()> {
        *self.inner.lock().unwrap_or_else(|e| e.into_inner()) = Some(tokens.clone());
        Ok(())
    }

    fn clear(&self) -> Result<()> {
        *self.inner.lock().unwrap_or_else(|e| e.into_inner()) = None;
        Ok(())
    }

    fn locked_refresh(
        &self,
        expected_subject: &str,
        force: bool,
        now_ms: i64,
        refresh: &mut dyn FnMut(&StoredMicrosoftTokens) -> Result<StoredMicrosoftTokens>,
    ) -> Result<StoredMicrosoftTokens> {
        let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        let current = guard.clone().ok_or(EmailError::MicrosoftSignInNeeded)?;
        if current.subject != expected_subject {
            return Err(EmailError::MicrosoftSignInNeeded);
        }
        if !force
            && current
                .expires_at_ms
                .is_some_and(|exp| exp > now_ms.saturating_add(EXPIRY_SKEW_MS))
        {
            return Ok(current);
        }
        if current
            .refresh_token
            .as_deref()
            .filter(|s| !s.is_empty())
            .is_none()
        {
            return Err(EmailError::MicrosoftSignInStopped);
        }
        let updated = refresh(&current)?;
        if updated.subject != expected_subject {
            return Err(EmailError::MicrosoftSignInStopped);
        }
        *guard = Some(updated.clone());
        Ok(updated)
    }
}

/// Injectable sleeper for bounded request retries (deterministic zero-sleep in tests).
pub trait RetrySleeper: Send + Sync {
    fn sleep(&self, dur: Duration);
}

#[derive(Clone, Copy, Default)]
pub struct ThreadRetrySleeper;

impl RetrySleeper for ThreadRetrySleeper {
    fn sleep(&self, dur: Duration) {
        std::thread::sleep(dur);
    }
}

/// Build the Microsoft consumer PKCE S256 authorization URL.
#[must_use]
#[allow(clippy::too_many_arguments)]
pub fn authorization_url(
    client_id: &str,
    redirect_uri: &str,
    state: &str,
    code_challenge: &str,
    nonce: &str,
    login_hint: Option<&str>,
    prompt_select_account: bool,
) -> String {
    let mut query = BTreeMap::new();
    query.insert("client_id".to_owned(), client_id.to_owned());
    query.insert("code_challenge".to_owned(), code_challenge.to_owned());
    query.insert("code_challenge_method".to_owned(), "S256".to_owned());
    if let Some(hint) = login_hint.map(str::trim).filter(|s| !s.is_empty()) {
        query.insert("login_hint".to_owned(), hint.to_owned());
    }
    query.insert("nonce".to_owned(), nonce.to_owned());
    if prompt_select_account {
        query.insert("prompt".to_owned(), "select_account".to_owned());
    }
    query.insert("redirect_uri".to_owned(), redirect_uri.to_owned());
    query.insert("response_mode".to_owned(), "query".to_owned());
    query.insert("response_type".to_owned(), "code".to_owned());
    query.insert("scope".to_owned(), MICROSOFT_REQUEST_SCOPES.to_owned());
    query.insert("state".to_owned(), state.to_owned());
    format!("{AUTH_URL}?{}", encode_form(&query))
}

/// Build the authorization-code token exchange request with explicit 256 KiB cap.
#[must_use]
pub fn token_exchange_request(
    client: &MicrosoftClient,
    redirect_uri: &str,
    code: &str,
    verifier: &str,
) -> HttpRequest {
    let mut fields = BTreeMap::new();
    fields.insert("client_id".to_owned(), client.id.clone());
    fields.insert("code".to_owned(), code.to_owned());
    fields.insert("code_verifier".to_owned(), verifier.to_owned());
    fields.insert("grant_type".to_owned(), "authorization_code".to_owned());
    fields.insert("redirect_uri".to_owned(), redirect_uri.to_owned());
    fields.insert("scope".to_owned(), MICROSOFT_REQUEST_SCOPES.to_owned());
    HttpRequest::post(
        TOKEN_URL,
        "application/x-www-form-urlencoded",
        encode_form(&fields).into_bytes(),
    )
    .with_max_body_bytes(MICROSOFT_TOKEN_MAX_BYTES)
}

/// Build the refresh-token request with explicit 256 KiB cap.
#[must_use]
pub fn token_refresh_request(client: &MicrosoftClient, refresh_token: &str) -> HttpRequest {
    let mut fields = BTreeMap::new();
    fields.insert("client_id".to_owned(), client.id.clone());
    fields.insert("grant_type".to_owned(), "refresh_token".to_owned());
    fields.insert("refresh_token".to_owned(), refresh_token.to_owned());
    fields.insert("scope".to_owned(), MICROSOFT_REQUEST_SCOPES.to_owned());
    HttpRequest::post(
        TOKEN_URL,
        "application/x-www-form-urlencoded",
        encode_form(&fields).into_bytes(),
    )
    .with_max_body_bytes(MICROSOFT_TOKEN_MAX_BYTES)
}

fn percent_decode_lossy(raw: &str) -> String {
    percent_decode(raw).unwrap_or_else(|_| raw.to_owned())
}

fn query_params_decoded(query: &str, name: &str) -> Vec<String> {
    let target = name.to_ascii_lowercase();
    let mut out = Vec::new();
    for pair in query.split('&') {
        if let Some((k, v)) = pair.split_once('=') {
            let dk = percent_decode_lossy(k).to_ascii_lowercase();
            if dk == target {
                out.push(percent_decode_lossy(v));
            }
        }
    }
    out
}

/// Classify and gate every outbound HTTP request from the Microsoft connector.
///
/// Refuses every non-`GET` to Graph, every `/delta` spelling (including uppercase
/// or percent-encoded), every off-origin or lookalike host, and during `during_scan`
/// every request omitting `$select` or asking for body/content fields or `/$value`.
pub fn classify_request(method: &str, url: &str, during_scan: bool) -> Result<&'static str> {
    if url.contains("access_token=") || url.contains("solstone.app") {
        return Err(EmailError::ReadOnlyGuard(
            "refused forbidden Microsoft URL".into(),
        ));
    }
    let parsed = validate_https_url(url)
        .map_err(|_| EmailError::ReadOnlyGuard("refused non-HTTPS or malformed URL".into()))?;
    let method_upper = method.to_ascii_uppercase();

    if method_upper == "POST"
        && parsed.host == "login.microsoftonline.com"
        && parsed.path == "/consumers/oauth2/v2.0/token"
        && parsed.query.is_none()
    {
        return Ok("POST token");
    }
    if method_upper == "GET"
        && parsed.host == "login.microsoftonline.com"
        && parsed.path == "/consumers/discovery/v2.0/keys"
        && parsed.query.is_none()
    {
        return Ok("GET jwks");
    }
    if method_upper != "GET" {
        return Err(EmailError::ReadOnlyGuard(format!(
            "refused non-GET Microsoft Graph method: {method_upper}"
        )));
    }
    if parsed.host != "graph.microsoft.com" {
        return Err(EmailError::ReadOnlyGuard(format!(
            "refused off-origin Microsoft Graph host: {}",
            parsed.host
        )));
    }
    let Some(v1_rest) = parsed.path.strip_prefix("/v1.0/") else {
        return Err(EmailError::ReadOnlyGuard(
            "refused Microsoft Graph path outside /v1.0/".into(),
        ));
    };

    let decoded_segments: Vec<String> = v1_rest
        .split('/')
        .filter(|s| !s.is_empty())
        .map(|s| percent_decode_lossy(s).to_ascii_lowercase())
        .collect();

    for seg in &decoded_segments {
        if matches!(
            seg.as_str(),
            "delta"
                | "$batch"
                | "send"
                | "sendmail"
                | "move"
                | "copy"
                | "reply"
                | "replyall"
                | "forward"
                | "createreply"
                | "createreplyall"
                | "createforward"
                | "permanentdelete"
        ) {
            return Err(EmailError::ReadOnlyGuard(format!(
                "refused mutating or delta Graph segment: {seg}"
            )));
        }
    }

    let query = parsed.query.as_deref().unwrap_or("");
    let seg_refs: Vec<&str> = decoded_segments.iter().map(String::as_str).collect();
    let verb = match seg_refs.as_slice() {
        ["me"] => "GET me",
        ["me", "mailfolders", _role] => "GET mailFolders.get",
        ["me", "mailfolders", "sentitems", "messages"] => {
            assert_scan_select_safe(query)?;
            "GET mailFolders.sentitems.messages"
        }
        ["me", "messages"] => {
            if during_scan {
                assert_scan_select_safe(query)?;
            }
            "GET messages.list"
        }
        ["me", "messages", _id] => {
            if during_scan {
                assert_scan_select_safe(query)?;
                "GET messages.headers"
            } else if query_params_decoded(query, "$select").iter().any(|sel| {
                sel.split(',')
                    .any(|f| f.trim().eq_ignore_ascii_case("body"))
            }) {
                "GET messages.body"
            } else {
                "GET messages.headers"
            }
        }
        ["me", "messages", _id, "attachments"] => {
            if during_scan {
                assert_scan_select_safe(query)?;
            }
            "GET attachments.list"
        }
        ["me", "messages", _id, "attachments", _att_id, "$value"] => {
            if during_scan {
                return Err(EmailError::ReadOnlyGuard(
                    "refused attachment bytes read during scan".into(),
                ));
            }
            "GET attachments.value"
        }
        _ => {
            return Err(EmailError::ReadOnlyGuard(
                "refused Microsoft Graph path".into(),
            ));
        }
    };
    Ok(verb)
}

fn assert_scan_select_safe(query: &str) -> Result<()> {
    let selects = query_params_decoded(query, "$select");
    if selects.is_empty() {
        return Err(EmailError::ReadOnlyGuard(
            "refused scan-phase Graph request without explicit $select".into(),
        ));
    }
    for select in selects {
        if select.trim().is_empty() {
            return Err(EmailError::ReadOnlyGuard(
                "refused scan-phase Graph request with empty $select".into(),
            ));
        }
        for field in select.split(',') {
            let f = field.trim().to_ascii_lowercase();
            let leaf = f.rsplit('/').next().unwrap_or(f.as_str());
            if matches!(leaf, "body" | "bodypreview" | "uniquebody" | "contentbytes") {
                return Err(EmailError::ReadOnlyGuard(format!(
                    "refused scan-phase Graph body field: {field}"
                )));
            }
        }
    }
    Ok(())
}

/// Recursively reject any body/content keys in a scan-phase Graph JSON response.
pub fn check_scan_response_has_no_body(value: &Value) -> Result<()> {
    match value {
        Value::Object(map) => {
            for (k, v) in map {
                let lower = k.to_ascii_lowercase();
                if matches!(
                    lower.as_str(),
                    "body" | "bodypreview" | "uniquebody" | "contentbytes"
                ) {
                    return Err(EmailError::ReadOnlyGuard(format!(
                        "scan-phase Graph response unexpectedly carried `{k}`"
                    )));
                }
                check_scan_response_has_no_body(v)?;
            }
        }
        Value::Array(items) => {
            for item in items {
                check_scan_response_has_no_body(item)?;
            }
        }
        _ => {}
    }
    Ok(())
}

/// Parsed Microsoft token endpoint payload.
#[derive(Clone, Debug)]
pub(crate) struct ExchangedMicrosoftTokens {
    pub(crate) access_token: String,
    pub(crate) refresh_token: Option<String>,
    pub(crate) expires_at_ms: Option<i64>,
    pub(crate) scope: String,
    pub(crate) id_token: Option<String>,
}

/// Whether a Microsoft token endpoint 400/401 error body signals a revoked/stopped grant.
#[must_use]
pub fn is_stopped_token_error(status: u16, body: &[u8]) -> bool {
    if status != 400 && status != 401 {
        return false;
    }
    if let Some(code) = extract_oauth_error_code(body)
        && matches!(
            code.as_str(),
            "invalid_grant" | "interaction_required" | "unauthorized_client" | "invalid_client"
        )
    {
        return true;
    }
    if let Ok(json) = serde_json::from_slice::<Value>(body)
        && let Some(codes) = json.get("error_codes").and_then(Value::as_array)
    {
        for c in codes {
            if c.as_u64()
                .is_some_and(|n| STOPPED_AADSTS_CODES.contains(&n))
            {
                return true;
            }
        }
    }
    false
}

pub(crate) fn parse_token_response(response: &HttpResponse) -> Result<ExchangedMicrosoftTokens> {
    if is_stopped_token_error(response.status, &response.body) {
        return Err(EmailError::MicrosoftSignInStopped);
    }
    if response.status == 429 {
        return Err(EmailError::RateLimited(
            "Microsoft token endpoint throttled request".into(),
        ));
    }
    if response.status >= 500 {
        return Err(EmailError::Unreachable(format!(
            "Microsoft token endpoint returned HTTP {}",
            response.status
        )));
    }
    if response.status != 200 {
        return Err(EmailError::Protocol(format!(
            "Microsoft token endpoint returned HTTP {}",
            response.status
        )));
    }
    let body: Value = serde_json::from_slice(&response.body)
        .map_err(|_| EmailError::Protocol("Microsoft token response was not valid JSON".into()))?;
    let access_token = body
        .get("access_token")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| {
            EmailError::Protocol("Microsoft token response omitted access_token".into())
        })?
        .to_owned();
    let refresh_token = body
        .get("refresh_token")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let expires_in = body
        .get("expires_in")
        .and_then(Value::as_i64)
        .filter(|v| *v > 0)
        .unwrap_or(3600);
    let now_ms = Timestamp::now().as_millisecond();
    let scope = body
        .get("scope")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let id_token = body
        .get("id_token")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);

    Ok(ExchangedMicrosoftTokens {
        access_token,
        refresh_token,
        expires_at_ms: Some(now_ms.saturating_add(expires_in.saturating_mul(1000))),
        scope,
        id_token,
    })
}

/// Exchange an authorization code for Microsoft tokens through [`classify_request`].
pub(crate) fn exchange_code(
    http: &dyn OAuthHttpClient,
    audit: &mut WireAudit,
    client: &MicrosoftClient,
    redirect_uri: &str,
    code: &str,
    verifier: &str,
) -> std::result::Result<ExchangedMicrosoftTokens, MicrosoftWireError> {
    let req = token_exchange_request(client, redirect_uri, code, verifier);
    let resp = send_allowed_raw(http, audit, req, false)?;
    parse_token_response(&resp).map_err(MicrosoftWireError::Email)
}

#[derive(Debug)]
pub(crate) enum MicrosoftWireError {
    BodyCap,
    Network(String),
    Email(EmailError),
}

impl From<MicrosoftWireError> for EmailError {
    fn from(err: MicrosoftWireError) -> Self {
        match err {
            MicrosoftWireError::BodyCap => {
                Self::Unreachable("Microsoft Graph response exceeded safety size cap".into())
            }
            MicrosoftWireError::Network(msg) => Self::Unreachable(msg),
            MicrosoftWireError::Email(e) => e,
        }
    }
}

fn send_allowed_raw(
    http: &dyn OAuthHttpClient,
    audit: &mut WireAudit,
    request: HttpRequest,
    during_scan: bool,
) -> std::result::Result<HttpResponse, MicrosoftWireError> {
    let verb = classify_request(request.method.as_str(), &request.url, during_scan)
        .map_err(MicrosoftWireError::Email)?;
    let resp = http.send(&request).map_err(|err| match err {
        SsrfFetchError::BodyCap => MicrosoftWireError::BodyCap,
        other => MicrosoftWireError::Network(other.to_string()),
    })?;
    audit.commands = audit.commands.saturating_add(1);
    *audit.verbs.entry(verb.to_owned()).or_default() += 1;
    audit.received_bytes = audit.received_bytes.saturating_add(resp.body.len() as u64);
    match verb {
        "GET messages.headers" | "GET messages.list" | "GET attachments.list" => {
            audit.header_requests = audit.header_requests.saturating_add(1);
        }
        "GET messages.body" | "GET attachments.value" => {
            audit.body_section_requests = audit.body_section_requests.saturating_add(1);
        }
        _ => {}
    }
    Ok(resp)
}

/// Shared process-wide JWKS cache for Microsoft consumer ID token verification.
pub fn shared_jwks_cache() -> Arc<JwksCache> {
    static CACHE: OnceLock<Arc<JwksCache>> = OnceLock::new();
    CACHE.get_or_init(|| Arc::new(JwksCache::new())).clone()
}

struct AuditedJwksHttp<'a> {
    http: &'a dyn OAuthHttpClient,
    audit: Mutex<&'a mut WireAudit>,
}

impl OAuthHttpClient for AuditedJwksHttp<'_> {
    fn send(&self, request: &HttpRequest) -> std::result::Result<HttpResponse, SsrfFetchError> {
        let mut audit = self.audit.lock().unwrap_or_else(|e| e.into_inner());
        send_allowed_raw(self.http, &mut audit, request.clone(), false).map_err(|err| match err {
            MicrosoftWireError::BodyCap => SsrfFetchError::BodyCap,
            MicrosoftWireError::Network(_) | MicrosoftWireError::Email(_) => {
                SsrfFetchError::Connect
            }
        })
    }
}

/// Verify a Microsoft consumer OIDC ID token against Microsoft's consumer JWKS,
/// routing any JWKS fetch through [`classify_request`] and [`WireAudit`].
pub fn verify_consumer_id_token_audited(
    http: &dyn OAuthHttpClient,
    audit: &mut WireAudit,
    jwks_cache: &JwksCache,
    client_id: &str,
    id_token: &str,
    expected_nonce: Option<&str>,
    now_unix: i64,
) -> std::result::Result<VerifiedIdToken, OidcVerifyError> {
    let audited = AuditedJwksHttp {
        http,
        audit: Mutex::new(audit),
    };
    jwks_cache.verify_rs256(
        &audited,
        MICROSOFT_CONSUMERS_JWKS_URL,
        id_token,
        MICROSOFT_CONSUMERS_ISSUER,
        client_id,
        expected_nonce,
        now_unix,
    )
}

/// Verify a Microsoft consumer OIDC ID token against Microsoft's consumer JWKS.
pub fn verify_consumer_id_token(
    http: &dyn OAuthHttpClient,
    jwks_cache: &JwksCache,
    client_id: &str,
    id_token: &str,
    expected_nonce: Option<&str>,
    now_unix: i64,
) -> std::result::Result<VerifiedIdToken, OidcVerifyError> {
    let mut audit = WireAudit::default();
    verify_consumer_id_token_audited(
        http,
        &mut audit,
        jwks_cache,
        client_id,
        id_token,
        expected_nonce,
        now_unix,
    )
}

fn is_no_mailbox_graph_error(status: u16, body: &[u8]) -> bool {
    if status != 404 && status != 400 {
        return false;
    }
    let code = extract_oauth_error_code(body).unwrap_or_default();
    if matches!(
        code.as_str(),
        "MailboxNotEnabledForRESTAPI"
            | "MailboxNotHostedOnline"
            | "ResourceNotFound"
            | "MailboxNotFound"
            | "ErrorMailboxNotFound"
            | "InactiveMailbox"
    ) {
        return true;
    }
    status == 404
        && serde_json::from_slice::<Value>(body)
            .ok()
            .and_then(|v| {
                v.pointer("/error/message")
                    .and_then(Value::as_str)
                    .map(|m| m.to_ascii_lowercase())
            })
            .is_some_and(|m| m.contains("mailbox") || m.contains("not enabled for rest api"))
}

/// Zero-disk pre-commit probe outcome for a freshly signed-in Microsoft account.
#[derive(Clone, Debug)]
pub struct ProbedMicrosoftMailbox {
    pub account: String,
    pub mailboxes: Vec<MailboxInfo>,
}

/// Typed failure for [`probe_mailbox_in_memory`].
#[derive(Debug)]
pub enum MicrosoftProbeError {
    NoMailbox { actual_account: Option<String> },
    Network(String),
    Failed(String),
}

fn extract_me_email(body: &[u8]) -> Option<String> {
    let v: Value = serde_json::from_slice(body).ok()?;
    for field in ["mail", "userPrincipalName"] {
        if let Some(raw) = v.get(field).and_then(Value::as_str)
            && let Ok(norm) = store::normalize_email_address(raw)
        {
            return Some(norm);
        }
    }
    None
}

fn is_microsoft_shadow_address(addr: &str) -> bool {
    let Some((local, domain)) = addr.split_once('@') else {
        return false;
    };
    domain.eq_ignore_ascii_case("outlook.com")
        && local
            .strip_prefix("outlook_")
            .or_else(|| local.strip_prefix("OUTLOOK_"))
            .is_some_and(|hex| !hex.is_empty() && hex.bytes().all(|b| b.is_ascii_hexdigit()))
}

fn extract_sent_sender_email(v: &Value) -> Option<String> {
    let items = v.get("value").and_then(Value::as_array)?;
    let mut fallback_shadow: Option<String> = None;
    for item in items {
        for field in ["from", "sender"] {
            if let Some(raw) = item
                .get(field)
                .and_then(|o| o.get("emailAddress"))
                .and_then(|o| o.get("address"))
                .and_then(Value::as_str)
                && let Ok(norm) = store::normalize_email_address(raw)
            {
                if !is_microsoft_shadow_address(&norm) {
                    return Some(norm);
                }
                if fallback_shadow.is_none() {
                    fallback_shadow = Some(norm);
                }
            }
        }
    }
    fallback_shadow
}

fn extract_odata_context_user_email(v: &Value) -> Option<String> {
    let ctx = v.get("@odata.context").and_then(Value::as_str)?;
    let start = ctx.find("users('")? + "users('".len();
    let rest = &ctx[start..];
    // OData string literals escape single quotes as `''`; stop at the closing `')`.
    let end = rest.find("')")?;
    let raw = &rest[..end];
    // URI fragment percent-decoding must preserve literal `+` (not form-decode `+` -> `' '`).
    let decoded = headers::percent_decoded(raw)
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .unwrap_or_else(|| raw.to_owned())
        .replace("''", "'");
    store::normalize_email_address(&decoded).ok()
}

/// Probe `GET /v1.0/me` (best-effort) and `GET /v1.0/me/mailFolders/sentitems` using ONLY an
/// in-memory access token (zero disk reads/writes, zero `MicrosoftUidMap` mutation).
///
/// Under read-only `Mail.Read openid offline_access` (without `User.Read` or OIDC `email`),
/// `/v1.0/me` returns HTTP 403 and the OIDC ID token contains only `sub`. In that case we
/// resolve the mailbox address from a headers-only `sentitems/messages?$top=5&$select=from,sender`
/// read (preferring a real alias over Microsoft's internal `outlook_<hex>@outlook.com` PUID
/// address), falling back to verified `reconnect_account` (when reconnecting an already-bound
/// subject) and finally `@odata.context`'s `users('...')` (for brand-new 0-message mailboxes).
pub fn probe_mailbox_in_memory(
    http: &dyn OAuthHttpClient,
    access_token: &str,
    fallback_email: Option<&str>,
) -> std::result::Result<ProbedMicrosoftMailbox, MicrosoftProbeError> {
    probe_mailbox_in_memory_with_reconnect_hint(http, access_token, fallback_email, None)
}

pub(crate) fn probe_mailbox_in_memory_with_reconnect_hint(
    http: &dyn OAuthHttpClient,
    access_token: &str,
    fallback_email: Option<&str>,
    reconnect_account: Option<&str>,
) -> std::result::Result<ProbedMicrosoftMailbox, MicrosoftProbeError> {
    let mut audit = WireAudit::default();

    // Best-effort `/me` lookup first so even a `no_mailbox` response can report `actual_account`
    // if `/me` happens to be readable. Under `Mail.Read openid offline_access`, HTTP 403 is normal.
    let me_req = HttpRequest::get(format!(
        "{GRAPH_ORIGIN}/v1.0/me?$select=id,mail,userPrincipalName"
    ))
    .with_header("Authorization", format!("Bearer {access_token}"))
    .with_max_body_bytes(MICROSOFT_TOKEN_MAX_BYTES);
    let me_email = match send_allowed_raw(http, &mut audit, me_req, false) {
        Ok(resp) if resp.status == 200 => extract_me_email(&resp.body),
        Ok(_) => None,
        Err(MicrosoftWireError::Network(msg)) => return Err(MicrosoftProbeError::Network(msg)),
        Err(err) => {
            return Err(MicrosoftProbeError::Failed(
                EmailError::from(err).to_string(),
            ));
        }
    };
    let mut resolved_account =
        me_email.or_else(|| fallback_email.and_then(|e| store::normalize_email_address(e).ok()));

    // Verify the account actually has an active Outlook.com mailbox via `sentitems`.
    let sent_req = HttpRequest::get(format!(
        "{GRAPH_ORIGIN}/v1.0/me/mailFolders/sentitems?$select=id,displayName,totalItemCount"
    ))
    .with_header("Authorization", format!("Bearer {access_token}"))
    .with_max_body_bytes(MICROSOFT_TOKEN_MAX_BYTES);
    let sent_resp = match send_allowed_raw(http, &mut audit, sent_req, false) {
        Ok(r) => r,
        Err(MicrosoftWireError::Network(msg)) => return Err(MicrosoftProbeError::Network(msg)),
        Err(err) => {
            return Err(MicrosoftProbeError::Failed(
                EmailError::from(err).to_string(),
            ));
        }
    };
    if is_no_mailbox_graph_error(sent_resp.status, &sent_resp.body) {
        return Err(MicrosoftProbeError::NoMailbox {
            actual_account: resolved_account,
        });
    }
    if sent_resp.status != 200 {
        return Err(MicrosoftProbeError::Failed(format!(
            "Microsoft Graph sentitems probe returned HTTP {}",
            sent_resp.status
        )));
    }
    let sent_json: Value = serde_json::from_slice(&sent_resp.body)
        .map_err(|_| MicrosoftProbeError::Failed("invalid sentitems folder JSON".into()))?;
    if sent_json
        .get("id")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .is_none()
    {
        return Err(MicrosoftProbeError::NoMailbox {
            actual_account: resolved_account,
        });
    }

    if resolved_account.is_none() {
        let sent_msgs_req = HttpRequest::get(format!(
            "{GRAPH_ORIGIN}/v1.0/me/mailFolders/sentitems/messages?$top=5&$select=from,sender"
        ))
        .with_header("Authorization", format!("Bearer {access_token}"))
        .with_max_body_bytes(MICROSOFT_TOKEN_MAX_BYTES);
        let sent_msgs_resp = match send_allowed_raw(http, &mut audit, sent_msgs_req, true) {
            Ok(resp) => resp,
            Err(MicrosoftWireError::Network(msg)) => return Err(MicrosoftProbeError::Network(msg)),
            Err(err) => {
                return Err(MicrosoftProbeError::Failed(
                    EmailError::from(err).to_string(),
                ));
            }
        };
        if sent_msgs_resp.status != 200 {
            return Err(MicrosoftProbeError::Failed(format!(
                "Microsoft Graph sentitems messages probe returned HTTP {}",
                sent_msgs_resp.status
            )));
        }
        let sent_msgs_json: Value = serde_json::from_slice(&sent_msgs_resp.body)
            .map_err(|_| MicrosoftProbeError::Failed("invalid sentitems messages JSON".into()))?;
        check_scan_response_has_no_body(&sent_msgs_json)
            .map_err(|err| MicrosoftProbeError::Failed(err.to_string()))?;
        let sent_sender = extract_sent_sender_email(&sent_msgs_json);
        let odata_email = extract_odata_context_user_email(&sent_json);
        let verified_reconnect =
            reconnect_account.and_then(|e| store::normalize_email_address(e).ok());
        // Always prefer any real non-shadow alias across [sent_sender, verified_reconnect, odata_email]
        // before falling back to Microsoft's internal `outlook_<hex>@outlook.com` PUID address.
        let candidates = [sent_sender, verified_reconnect, odata_email];
        resolved_account = candidates
            .iter()
            .flatten()
            .find(|addr| !is_microsoft_shadow_address(addr))
            .cloned()
            .or_else(|| candidates.into_iter().flatten().next());
    }

    let account = resolved_account.ok_or_else(|| {
        MicrosoftProbeError::Failed("could not resolve Microsoft mailbox email address".into())
    })?;
    let mailbox = MailboxInfo {
        name: MICROSOFT_MAILBOX_NAME.to_owned(),
        uid_validity: 1,
        uid_next: 1,
        exists: 0,
        role: FolderRole::All,
        is_gmail_all_mail: false,
    };
    Ok(ProbedMicrosoftMailbox {
        account,
        mailboxes: vec![mailbox],
    })
}

/// Persisted `ImmutableId -> u32` UID map under `cache/email/microsoft-uids.json`.
#[derive(Serialize, Deserialize)]
struct MicrosoftUidMapFile {
    uid_validity: u32,
    next_uid: u32,
    active_ids: BTreeMap<String, u32>,
}

struct MicrosoftUidMap {
    uid_validity: u32,
    next_uid: u32,
    uid_by_id: HashMap<String, u32>,
    id_by_uid: HashMap<u32, String>,
    dirty: bool,
}

impl MicrosoftUidMap {
    fn load(root: &Path) -> Self {
        let path = uid_map_path(root);
        if let Ok(bytes) = fs::read(&path)
            && let Ok(file) = serde_json::from_slice::<MicrosoftUidMapFile>(&bytes)
            && file.uid_validity >= 1
            && file.next_uid >= 1
        {
            let mut uid_by_id = HashMap::with_capacity(file.active_ids.len());
            let mut id_by_uid = HashMap::with_capacity(file.active_ids.len());
            for (id, uid) in file.active_ids {
                id_by_uid.insert(uid, id.clone());
                uid_by_id.insert(id, uid);
            }
            return Self {
                uid_validity: file.uid_validity,
                next_uid: file.next_uid,
                uid_by_id,
                id_by_uid,
                dirty: false,
            };
        }
        // Cold or corrupt init: always mark `dirty = true` so Sync 1 persists
        // `microsoft-uids.json` even when `active_ids` is empty (`exists == 0`).
        let uid_validity = cold_uid_validity(root);
        Self {
            uid_validity,
            next_uid: 1,
            uid_by_id: HashMap::new(),
            id_by_uid: HashMap::new(),
            dirty: true,
        }
    }

    fn assign(&mut self, id: &str) -> Result<u32> {
        if let Some(&uid) = self.uid_by_id.get(id) {
            return Ok(uid);
        }
        if self.next_uid == u32::MAX {
            return Err(EmailError::Protocol("microsoft uid map is full".into()));
        }
        let uid = self.next_uid;
        self.next_uid += 1;
        self.uid_by_id.insert(id.to_owned(), uid);
        self.id_by_uid.insert(uid, id.to_owned());
        self.dirty = true;
        Ok(uid)
    }

    /// Prune IDs absent from a complete active listing so a message deleted and
    /// later restored gets a fresh monotonic UID >= `start_uid` and re-syncs.
    fn prune_absent(&mut self, present_active: &HashSet<String>) {
        let stale: Vec<(String, u32)> = self
            .uid_by_id
            .iter()
            .filter(|(id, _)| !present_active.contains(id.as_str()))
            .map(|(id, &uid)| (id.clone(), uid))
            .collect();
        if !stale.is_empty() {
            for (id, uid) in stale {
                self.uid_by_id.remove(&id);
                self.id_by_uid.remove(&uid);
            }
            self.dirty = true;
        }
    }

    fn save(&mut self, root: &Path) -> Result<()> {
        let path = uid_map_path(root);
        if !self.dirty && path.is_file() {
            return Ok(());
        }
        let mut active_ids = BTreeMap::new();
        for (id, &uid) in &self.uid_by_id {
            active_ids.insert(id.clone(), uid);
        }
        let file = MicrosoftUidMapFile {
            uid_validity: self.uid_validity,
            next_uid: self.next_uid,
            active_ids,
        };
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|err| EmailError::Storage(err.to_string()))?;
        }
        let mut bytes =
            serde_json::to_vec_pretty(&file).map_err(|err| EmailError::Storage(err.to_string()))?;
        bytes.push(b'\n');
        atomic_replace(&path, &bytes, AtomicWriteOptions { mode: Some(0o600) })
            .map_err(|err| EmailError::Storage(err.to_string()))?;
        self.dirty = false;
        Ok(())
    }
}

pub(crate) fn uid_map_path(root: &Path) -> PathBuf {
    store::cache_dir(root).join("microsoft-uids.json")
}

fn cold_uid_validity(root: &Path) -> u32 {
    let cache_path = store::header_cache_path(root);
    if cache_path.is_file()
        && let Ok(cache) = HeaderCache::open(&cache_path)
        && let Ok(Some(cursor)) = cache.cursor(MICROSOFT_MAILBOX_NAME)
    {
        return cursor.uid_validity.saturating_add(1).max(1);
    }
    // Both `microsoft-uids.json` and `headers.sqlite` are absent (restored backup
    // or brand-new journal). Adopt any existing `uid_validity` from `decisions.jsonl`
    // or `parent_links.jsonl` so `reconcile.rs` sees unchanged `uid_validity` on
    // vanished-folder 404 holds after backup restore.
    if let Ok(decisions) = store::read_decisions(root)
        && let Some(uv) = decisions.iter().find_map(|d| {
            (d.reference.mailbox == MICROSOFT_MAILBOX_NAME && d.reference.uid_validity != 0)
                .then_some(d.reference.uid_validity)
        })
    {
        return uv;
    }
    if let Ok(links) = store::read_parent_links(root)
        && let Some(uv) = links.iter().find_map(|l| {
            (l.parent_mailbox.as_deref() == Some(MICROSOFT_MAILBOX_NAME)
                && l.parent_uid_validity != 0)
                .then_some(l.parent_uid_validity)
        })
    {
        return uv;
    }
    1
}

#[derive(Default)]
struct ResolvedFolders {
    resolved: bool,
    sentitems_id: Option<String>,
    drafts_id: Option<String>,
    junkemail_id: Option<String>,
    deleteditems_id: Option<String>,
    recoverable_deletions_id: Option<String>,
    deleted_role_ids: HashSet<String>,
}

impl ResolvedFolders {
    fn deletion_roles_complete(&self) -> bool {
        self.deleteditems_id.is_some() && self.recoverable_deletions_id.is_some()
    }
}

#[derive(Clone)]
struct CachedBody {
    content_type: String,
    content: String,
}

/// Read-only Microsoft Graph v1.0 mailbox reader implementing [`ImapSource`].
pub struct MicrosoftGraphSource<H: OAuthHttpClient, S: MicrosoftTokenStore> {
    http: H,
    store: S,
    client: MicrosoftClient,
    root: PathBuf,
    account: String,
    expected_subject: String,
    verified_subject: Option<String>,
    access_token: String,
    expires_at_ms: Option<i64>,
    audit: WireAudit,
    jwks_cache: Arc<JwksCache>,
    sleeper: Arc<dyn RetrySleeper>,
    folders: ResolvedFolders,
    map: MicrosoftUidMap,
    seen_parent_by_id: HashMap<String, String>,
    active_uids: Vec<u32>,
    listing_complete: bool,
    body_cache: HashMap<String, Option<CachedBody>>,
}

impl<H: OAuthHttpClient, S: MicrosoftTokenStore> std::fmt::Debug for MicrosoftGraphSource<H, S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MicrosoftGraphSource")
            .field("account", &self.account)
            .field("listing_complete", &self.listing_complete)
            .finish()
    }
}

impl<H: OAuthHttpClient, S: MicrosoftTokenStore> MicrosoftGraphSource<H, S> {
    pub fn new(
        http: H,
        store: S,
        root: &Path,
        account: &str,
        expected_subject: &str,
        client: MicrosoftClient,
    ) -> Result<Self> {
        Self::with_dependencies(
            http,
            store,
            root,
            account,
            expected_subject,
            client,
            Arc::new(JwksCache::new()),
            Arc::new(ThreadRetrySleeper),
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn with_dependencies(
        http: H,
        store: S,
        root: &Path,
        account: &str,
        expected_subject: &str,
        client: MicrosoftClient,
        jwks_cache: Arc<JwksCache>,
        sleeper: Arc<dyn RetrySleeper>,
    ) -> Result<Self> {
        let expected_subject = expected_subject.trim();
        if expected_subject.is_empty() {
            return Err(EmailError::MicrosoftSignInNeeded);
        }
        let loaded = store.load()?.ok_or(EmailError::MicrosoftSignInNeeded)?;
        if loaded.subject != expected_subject {
            return Err(EmailError::MicrosoftSignInNeeded);
        }
        Ok(Self {
            http,
            store,
            client,
            root: root.to_path_buf(),
            account: account.to_owned(),
            expected_subject: expected_subject.to_owned(),
            verified_subject: Some(loaded.subject),
            access_token: loaded.access_token,
            expires_at_ms: loaded.expires_at_ms,
            audit: WireAudit::default(),
            jwks_cache,
            sleeper,
            folders: ResolvedFolders::default(),
            map: MicrosoftUidMap::load(root),
            seen_parent_by_id: HashMap::new(),
            active_uids: Vec::new(),
            listing_complete: false,
            body_cache: HashMap::new(),
        })
    }

    fn ensure_token(&mut self, force: bool) -> Result<String> {
        if self.verified_subject.as_deref() != Some(self.expected_subject.as_str()) {
            return Err(EmailError::MicrosoftSignInNeeded);
        }
        let now_ms = Timestamp::now().as_millisecond();
        if !force
            && !self.access_token.is_empty()
            && self
                .expires_at_ms
                .is_some_and(|exp| exp > now_ms.saturating_add(EXPIRY_SKEW_MS))
        {
            return Ok(self.access_token.clone());
        }

        let http = &self.http;
        let client = &self.client;
        let jwks = &self.jwks_cache;
        let audit = &mut self.audit;
        let expected_subject = self.expected_subject.clone();

        let updated =
            self.store
                .locked_refresh(&expected_subject, force, now_ms, &mut |current| {
                    let refresh_tok = current
                        .refresh_token
                        .as_deref()
                        .filter(|s| !s.is_empty())
                        .ok_or(EmailError::MicrosoftSignInStopped)?;
                    let req = token_refresh_request(client, refresh_tok);
                    let resp =
                        send_allowed_raw(http, audit, req, false).map_err(EmailError::from)?;
                    let exchanged = parse_token_response(&resp)?;

                    // Validate scope unconditionally BEFORE persisting anything (missing or empty
                    // scope fails closed so we never persist an unverified grant).
                    if !is_view_only_scope(&exchanged.scope) {
                        return Err(EmailError::MicrosoftSignInStopped);
                    }

                    // If Microsoft returns a refreshed ID token, verify RS256 signature + subject.
                    if let Some(id_token) = exchanged.id_token.as_deref() {
                        let now_unix = Timestamp::now().as_second();
                        let verified = verify_consumer_id_token_audited(
                            http, audit, jwks, &client.id, id_token, None, now_unix,
                        )
                        .map_err(|err| match err {
                            OidcVerifyError::JwksFetch(_) | OidcVerifyError::JwksStatus(_) => {
                                EmailError::Unreachable(err.to_string())
                            }
                            _ => EmailError::MicrosoftSignInStopped,
                        })?;
                        if verified.subject != expected_subject {
                            return Err(EmailError::MicrosoftSignInStopped);
                        }
                    }

                    // Preserve existing refresh_token if Microsoft omitted a replacement.
                    let next_refresh = exchanged
                        .refresh_token
                        .or_else(|| current.refresh_token.clone());

                    Ok(StoredMicrosoftTokens {
                        access_token: exchanged.access_token,
                        refresh_token: next_refresh,
                        expires_at_ms: exchanged.expires_at_ms,
                        account: current.account.clone(),
                        subject: current.subject.clone(),
                    })
                })?;

        self.access_token = updated.access_token.clone();
        self.expires_at_ms = updated.expires_at_ms;
        self.verified_subject = Some(updated.subject);
        Ok(updated.access_token)
    }

    fn graph_get(
        &mut self,
        url: &str,
        during_scan: bool,
        immutable_id: bool,
        max_body_bytes: usize,
    ) -> std::result::Result<HttpResponse, MicrosoftWireError> {
        self.graph_request(url, during_scan, immutable_id, max_body_bytes, true)
    }

    /// Send one read. Slowdowns and link faults each have their own retries,
    /// and nothing above this repeats a Graph request.
    fn graph_request(
        &mut self,
        url: &str,
        during_scan: bool,
        immutable_id: bool,
        max_body_bytes: usize,
        retry: bool,
    ) -> std::result::Result<HttpResponse, MicrosoftWireError> {
        let (mut renew, mut renewed) = (false, false);
        let (mut slowdowns, mut link_faults) = (0usize, 0usize);
        loop {
            let token = self.ensure_token(renew).map_err(MicrosoftWireError::Email);
            let sent = token.and_then(|token| {
                // Only a renewal that worked makes the next 401 final.
                renewed |= std::mem::take(&mut renew);
                let mut req = HttpRequest::get(url)
                    .with_header("Authorization", format!("Bearer {token}"))
                    .with_max_body_bytes(max_body_bytes);
                if immutable_id {
                    req = req.with_header("Prefer", r#"IdType="ImmutableId""#);
                }
                send_allowed_raw(&self.http, &mut self.audit, req, during_scan)
            });
            let slowdown = match &sent {
                Ok(resp) => match resp.status {
                    401 if renewed => {
                        return Err(MicrosoftWireError::Email(
                            EmailError::MicrosoftSignInStopped,
                        ));
                    }
                    401 => {
                        renew = true;
                        continue;
                    }
                    429 | 503 => true,
                    408 | 500..=599 => false,
                    _ => return sent,
                },
                Err(MicrosoftWireError::Email(EmailError::RateLimited(_))) => true,
                Err(
                    MicrosoftWireError::Network(_)
                    | MicrosoftWireError::Email(
                        EmailError::Unreachable(_) | EmailError::SignInStoreUnavailable,
                    ),
                ) => false,
                Err(_) => return sent,
            };
            let wait = if slowdown && slowdowns < MAX_THROTTLE_RETRIES {
                slowdowns += 1;
                let secs = sent
                    .as_ref()
                    .ok()
                    .and_then(parse_retry_after)
                    .unwrap_or(1 << (slowdowns - 1));
                Some(Duration::from_secs(secs.clamp(1, MAX_RETRY_AFTER_SECS)))
            } else if !slowdown && link_faults < DEFAULT_RECONNECT_RETRIES {
                link_faults += 1;
                Some(DEFAULT_RECONNECT_BACKOFF * u32::try_from(link_faults).unwrap_or(1))
            } else {
                None
            };
            let Some(wait) = wait.filter(|_| retry) else {
                return match sent {
                    Ok(resp) if resp.status == 429 => Err(MicrosoftWireError::Email(
                        EmailError::RateLimited("Microsoft Graph throttled request".into()),
                    )),
                    Ok(resp) if resp.status == 503 => {
                        Err(MicrosoftWireError::Email(EmailError::Unreachable(
                            "Microsoft Graph temporarily unavailable (503)".into(),
                        )))
                    }
                    sent => sent,
                };
            };
            self.stop_if_cancelled()?;
            self.sleeper.sleep(wait);
            self.stop_if_cancelled()?;
        }
    }

    fn stop_if_cancelled(&self) -> std::result::Result<(), MicrosoftWireError> {
        if store::is_cancel_requested(&self.root) {
            return Err(MicrosoftWireError::Email(EmailError::Cancelled));
        }
        Ok(())
    }

    fn fetch_folder_id(&mut self, role: &str, required: bool) -> Result<Option<String>> {
        let url = format!(
            "{GRAPH_ORIGIN}/v1.0/me/mailFolders/{role}?$select=id,displayName,totalItemCount"
        );
        let resp = self
            .graph_get(&url, false, false, MICROSOFT_TOKEN_MAX_BYTES)
            .map_err(EmailError::from)?;
        if resp.status == 200 {
            let val: Value = serde_json::from_slice(&resp.body)
                .map_err(|_| EmailError::Protocol(format!("invalid JSON for folder {role}")))?;
            let id = val
                .get("id")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .map(str::to_owned);
            if id.is_none() && required {
                if role == "sentitems" {
                    return Err(EmailError::MicrosoftNoMailbox);
                }
                return Err(EmailError::Protocol(format!(
                    "Microsoft Graph folder lookup `{role}` omitted id"
                )));
            }
            return Ok(id);
        }
        if role == "sentitems" && is_no_mailbox_graph_error(resp.status, &resp.body) {
            return Err(EmailError::MicrosoftNoMailbox);
        }
        if !required && role == "recoverableitemspurges" && matches!(resp.status, 403 | 404) {
            return Ok(None);
        }
        if resp.status == 404 && !required {
            return Ok(None);
        }
        if resp.status == 403 {
            return Err(EmailError::MicrosoftSignInStopped);
        }
        if required {
            return Err(EmailError::Protocol(format!(
                "Microsoft Graph folder lookup `{role}` returned HTTP {}",
                resp.status
            )));
        }
        Ok(None)
    }

    fn resolve_folders(&mut self) -> Result<()> {
        if self.folders.resolved {
            return Ok(());
        }
        let sentitems = self.fetch_folder_id("sentitems", true)?;
        let drafts = self.fetch_folder_id("drafts", true)?;
        let deleteditems = self.fetch_folder_id("deleteditems", true)?;
        let junkemail = self.fetch_folder_id("junkemail", false)?;
        let _archive = self.fetch_folder_id("archive", false)?;
        let _inbox = self.fetch_folder_id("inbox", false)?;
        let recoverable_deletions = self.fetch_folder_id("recoverableitemsdeletions", false)?;
        let recoverable_purges = self.fetch_folder_id("recoverableitemspurges", false)?;

        let mut deleted_role_ids = HashSet::new();
        for id in [
            deleteditems.as_ref(),
            recoverable_deletions.as_ref(),
            recoverable_purges.as_ref(),
        ]
        .into_iter()
        .flatten()
        {
            deleted_role_ids.insert(id.clone());
        }

        self.folders = ResolvedFolders {
            resolved: true,
            sentitems_id: sentitems,
            drafts_id: drafts,
            junkemail_id: junkemail,
            deleteditems_id: deleteditems,
            recoverable_deletions_id: recoverable_deletions,
            deleted_role_ids,
        };
        Ok(())
    }

    fn refresh_active_listing(&mut self) -> Result<()> {
        self.resolve_folders()?;
        self.seen_parent_by_id.clear();
        self.body_cache.clear();
        self.active_uids.clear();
        self.listing_complete = false;

        let mut present_active: HashSet<String> = HashSet::new();
        let mut next_url = Some(format!(
            "{GRAPH_ORIGIN}/v1.0/me/messages?$select=id,parentFolderId&$top={LIST_PAGE_SIZE}"
        ));
        let mut seen_urls: HashSet<String> = HashSet::new();

        while let Some(url) = next_url.take() {
            if !seen_urls.insert(url.clone()) {
                return Err(EmailError::Protocol(
                    "Microsoft Graph pagination loop detected".into(),
                ));
            }
            let resp = self
                .graph_get(&url, true, true, MICROSOFT_LIST_MAX_BYTES)
                .map_err(EmailError::from)?;
            if resp.status == 403 {
                return Err(EmailError::MicrosoftSignInStopped);
            }
            if resp.status != 200 {
                return Err(EmailError::Protocol(format!(
                    "Microsoft Graph message list returned HTTP {}",
                    resp.status
                )));
            }
            let page: Value = serde_json::from_slice(&resp.body)
                .map_err(|_| EmailError::Protocol("invalid Graph message list JSON".into()))?;
            check_scan_response_has_no_body(&page)?;

            if let Some(items) = page.get("value").and_then(Value::as_array) {
                for item in items {
                    let Some(id) = item
                        .get("id")
                        .and_then(Value::as_str)
                        .filter(|s| !s.is_empty())
                    else {
                        continue;
                    };
                    let parent = item
                        .get("parentFolderId")
                        .and_then(Value::as_str)
                        .unwrap_or("");
                    self.seen_parent_by_id
                        .insert(id.to_owned(), parent.to_owned());

                    let is_deleted = self.folders.deleted_role_ids.contains(parent);
                    let is_draft_folder = self
                        .folders
                        .drafts_id
                        .as_deref()
                        .is_some_and(|d| d == parent);
                    if is_deleted || is_draft_folder {
                        continue;
                    }
                    let uid = self.map.assign(id)?;
                    present_active.insert(id.to_owned());
                    self.active_uids.push(uid);
                }
            }

            next_url = page
                .get("@odata.nextLink")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .map(str::to_owned);
        }

        self.active_uids.sort_unstable();
        self.active_uids.dedup();
        self.map.prune_absent(&present_active);
        self.map.save(&self.root)?;
        self.listing_complete = true;
        Ok(())
    }

    fn fetch_attachments_metadata(
        &mut self,
        immutable_id: &str,
        during_scan: bool,
    ) -> Result<Vec<Part>> {
        let mut next_url = Some(format!(
            "{GRAPH_ORIGIN}/v1.0/me/messages/{}/attachments?$select={}",
            percent_encode(immutable_id),
            percent_encode(ATTACHMENT_SCAN_SELECT),
        ));
        let mut raw_items: Vec<Value> = Vec::new();
        let mut seen_urls: HashSet<String> = HashSet::new();

        while let Some(url) = next_url.take() {
            if !seen_urls.insert(url.clone()) {
                break;
            }
            let resp = self
                .graph_get(&url, during_scan, true, MICROSOFT_METADATA_MAX_BYTES)
                .map_err(EmailError::from)?;
            if resp.status == 404 {
                return Ok(Vec::new());
            }
            if resp.status == 403 {
                return Err(EmailError::MicrosoftSignInStopped);
            }
            if resp.status != 200 {
                return Err(EmailError::Protocol(format!(
                    "Microsoft Graph attachments metadata returned HTTP {}",
                    resp.status
                )));
            }
            let page: Value = serde_json::from_slice(&resp.body)
                .map_err(|_| EmailError::Protocol("invalid Graph attachments JSON".into()))?;
            if during_scan {
                check_scan_response_has_no_body(&page)?;
            }
            if let Some(items) = page.get("value").and_then(Value::as_array) {
                raw_items.extend(items.iter().cloned());
            }
            next_url = page
                .get("@odata.nextLink")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .map(str::to_owned);
        }

        raw_items.sort_by(|a, b| {
            let ka = a.get("id").and_then(Value::as_str).unwrap_or("");
            let kb = b.get("id").and_then(Value::as_str).unwrap_or("");
            ka.cmp(kb)
        });

        let mut parts = Vec::with_capacity(raw_items.len());
        for (idx, item) in raw_items.into_iter().enumerate() {
            let odata_type = item
                .get("@odata.type")
                .and_then(Value::as_str)
                .unwrap_or("#microsoft.graph.fileAttachment")
                .to_ascii_lowercase();
            let att_id = item
                .get("id")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .map(str::to_owned);
            let name = item
                .get("name")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .map(str::to_owned);
            let size = item.get("size").and_then(Value::as_u64).unwrap_or(0);
            let is_inline = item
                .get("isInline")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let content_id = item
                .get("contentId")
                .and_then(Value::as_str)
                .map(|s| s.trim().trim_matches(['<', '>']).to_owned())
                .filter(|s| !s.is_empty());

            let (mime, provider_part_id) = if odata_type.ends_with("referenceattachment") {
                (
                    "application/vnd.solstone.microsoft-reference-link".to_owned(),
                    None,
                )
            } else if odata_type.ends_with("itemattachment") {
                (
                    "application/vnd.solstone.microsoft-item-attachment".to_owned(),
                    None,
                )
            } else {
                let raw_mime = item
                    .get("contentType")
                    .and_then(Value::as_str)
                    .map(|s| {
                        s.split(';')
                            .next()
                            .unwrap_or("application/octet-stream")
                            .trim()
                            .to_ascii_lowercase()
                    })
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| "application/octet-stream".to_owned());
                let is_rpmsg = raw_mime.contains("rpmsg")
                    || name
                        .as_deref()
                        .is_some_and(|n| n.to_ascii_lowercase().ends_with(".rpmsg"));
                if is_rpmsg {
                    ("application/x-microsoft-rpmsg-message".to_owned(), None)
                } else {
                    (raw_mime, att_id)
                }
            };

            parts.push(Part {
                path: vec![u32::try_from(idx + 2).unwrap_or(u32::MAX)],
                mime,
                content_id,
                disposition: Some(if is_inline {
                    "inline".to_owned()
                } else {
                    "attachment".to_owned()
                }),
                filename: name,
                provider_part_id,
                size,
                ..Part::default()
            });
        }
        Ok(parts)
    }

    fn scan_one(&mut self, uid: u32, immutable_id: &str) -> Result<Option<Header>> {
        let expand = "singleValueExtendedProperties($filter=id eq 'String 0x1042')";
        let url = format!(
            "{GRAPH_ORIGIN}/v1.0/me/messages/{}?$select={}&$expand={}",
            percent_encode(immutable_id),
            percent_encode(MESSAGE_SCAN_SELECT),
            percent_encode(expand),
        );
        let resp = self
            .graph_get(&url, true, true, MICROSOFT_METADATA_MAX_BYTES)
            .map_err(EmailError::from)?;
        if resp.status == 404 {
            return Ok(None);
        }
        if resp.status == 403 {
            return Err(EmailError::MicrosoftSignInStopped);
        }
        if resp.status != 200 {
            return Err(EmailError::Protocol(format!(
                "Microsoft Graph message metadata returned HTTP {}",
                resp.status
            )));
        }
        let msg: Value = serde_json::from_slice(&resp.body)
            .map_err(|_| EmailError::Protocol("invalid Graph message metadata JSON".into()))?;
        check_scan_response_has_no_body(&msg)?;

        let parent_id = msg
            .get("parentFolderId")
            .and_then(Value::as_str)
            .unwrap_or("");
        let is_draft_flag = msg.get("isDraft").and_then(Value::as_bool).unwrap_or(false);
        let is_draft_folder = self
            .folders
            .drafts_id
            .as_deref()
            .is_some_and(|d| d == parent_id);
        let is_deleted_folder = self.folders.deleted_role_ids.contains(parent_id);
        if is_deleted_folder || is_draft_folder || is_draft_flag {
            return Ok(None);
        }

        let has_attachments = msg
            .get("hasAttachments")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let attachments = if has_attachments {
            self.fetch_attachments_metadata(immutable_id, true)?
        } else {
            Vec::new()
        };

        let header = build_header_from_graph(
            &msg,
            immutable_id,
            uid,
            self.map.uid_validity,
            &self.folders,
            attachments,
        );
        Ok(Some(header))
    }

    fn can_import(&self, id: &str, row: &Value) -> bool {
        row.get("id").and_then(Value::as_str) == Some(id)
            && row
                .get("parentFolderId")
                .and_then(Value::as_str)
                .is_some_and(|parent| {
                    !parent.is_empty()
                        && !self.folders.deleted_role_ids.contains(parent)
                        && self.folders.drafts_id.as_deref() != Some(parent)
                })
    }

    fn listed_for_import(&self, id: &str) -> bool {
        !self.listing_complete
            || self.seen_parent_by_id.get(id).is_some_and(|parent| {
                !parent.is_empty()
                    && !self.folders.deleted_role_ids.contains(parent)
                    && self.folders.drafts_id.as_ref() != Some(parent)
            })
    }

    fn fetch_message_body(&mut self, immutable_id: &str) -> Result<Option<CachedBody>> {
        if !self.listed_for_import(immutable_id) {
            return Ok(None);
        }
        if let Some(cached) = self.body_cache.get(immutable_id) {
            return Ok(cached.clone());
        }
        let url = format!(
            "{GRAPH_ORIGIN}/v1.0/me/messages/{}?$select=id,body,parentFolderId",
            percent_encode(immutable_id),
        );
        let resp = self
            .graph_get(&url, false, true, MICROSOFT_BODY_MAX_BYTES)
            .map_err(EmailError::from)?;
        if resp.status == 404 {
            self.body_cache.insert(immutable_id.to_owned(), None);
            return Ok(None);
        }
        if resp.status == 403 {
            return Err(EmailError::MicrosoftSignInStopped);
        }
        if resp.status != 200 {
            return Err(EmailError::Protocol(format!(
                "Microsoft Graph message body returned HTTP {}",
                resp.status
            )));
        }
        let json: Value = serde_json::from_slice(&resp.body)
            .map_err(|_| EmailError::Protocol("invalid Graph body JSON".into()))?;
        if !self.can_import(immutable_id, &json) {
            return Ok(None);
        }
        let parsed = json.get("body").and_then(Value::as_object).map(|b| {
            let content_type = b
                .get("contentType")
                .and_then(Value::as_str)
                .unwrap_or("text")
                .to_ascii_lowercase();
            let content = b
                .get("content")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned();
            CachedBody {
                content_type,
                content,
            }
        });
        self.body_cache
            .insert(immutable_id.to_owned(), parsed.clone());
        Ok(parsed)
    }

    fn current_mailbox_info(&self) -> MailboxInfo {
        MailboxInfo {
            name: MICROSOFT_MAILBOX_NAME.to_owned(),
            uid_validity: self.map.uid_validity,
            uid_next: self.map.next_uid,
            exists: u32::try_from(self.active_uids.len()).unwrap_or(u32::MAX),
            role: FolderRole::All,
            is_gmail_all_mail: false,
        }
    }
}

impl<H: OAuthHttpClient, S: MicrosoftTokenStore> ImapSource for MicrosoftGraphSource<H, S> {
    fn retries_requests(&self) -> bool {
        true
    }

    fn list_mailboxes(&mut self) -> Result<Vec<MailboxInfo>> {
        self.refresh_active_listing()?;
        Ok(vec![self.current_mailbox_info()])
    }

    fn examine_mailbox(&mut self, _name: &str, _role: FolderRole) -> Result<MailboxInfo> {
        if !self.folders.resolved {
            self.resolve_folders()?;
        }
        Ok(self.current_mailbox_info())
    }

    fn discover_uids(&mut self, _mailbox: &MailboxInfo, min_uid: u32) -> Result<Vec<u32>> {
        if !self.listing_complete {
            self.refresh_active_listing()?;
        }
        Ok(self
            .active_uids
            .iter()
            .copied()
            .filter(|&uid| uid >= min_uid)
            .collect())
    }

    fn scan_page(&mut self, mailbox: &MailboxInfo, lo: u32, hi: u32) -> Result<Vec<Header>> {
        let uids: Vec<u32> = self
            .active_uids
            .iter()
            .copied()
            .filter(|&uid| uid >= lo && uid <= hi)
            .collect();
        self.scan_uids(mailbox, &uids)
    }

    fn scan_uids(&mut self, _mailbox: &MailboxInfo, uids: &[u32]) -> Result<Vec<Header>> {
        if !self.folders.resolved {
            self.resolve_folders()?;
        }
        let mut out = Vec::with_capacity(uids.len());
        for &uid in uids {
            let Some(id) = self.map.id_by_uid.get(&uid).cloned() else {
                continue;
            };
            if let Some(header) = self.scan_one(uid, &id)? {
                out.push(header);
            }
        }
        Ok(out)
    }

    fn fetch_texts(&mut self, reqs: &[(&Header, &Part)]) -> Result<Vec<Option<String>>> {
        let mut out = Vec::with_capacity(reqs.len());
        for (header, part) in reqs {
            let Some(immutable_id) = header
                .email_id
                .as_deref()
                .or_else(|| header.key.strip_prefix("oid:"))
            else {
                out.push(None);
                continue;
            };
            let body = self.fetch_message_body(immutable_id)?;
            let text = match body {
                Some(b) if b.content_type == "html" && part.mime == "text/html" => Some(b.content),
                Some(b) if b.content_type != "html" && part.mime == "text/plain" => Some(b.content),
                _ => None,
            };
            out.push(text);
        }
        Ok(out)
    }

    fn refresh_inline_attachments(&mut self, header: &mut Header, html: &str) -> Result<bool> {
        if !html
            .as_bytes()
            .windows(4)
            .any(|w| w.eq_ignore_ascii_case(b"cid:"))
        {
            return Ok(false);
        }
        let Some(immutable_id) = header
            .email_id
            .clone()
            .or_else(|| header.key.strip_prefix("oid:").map(str::to_owned))
        else {
            return Ok(false);
        };
        let fetched = self.fetch_attachments_metadata(&immutable_id, false)?;
        if fetched.is_empty() {
            return Ok(false);
        }
        let existing_ids: HashSet<String> = {
            let mut walked = Vec::new();
            header.tree.walk(&mut walked);
            walked
                .into_iter()
                .filter_map(|p| p.provider_part_id.clone())
                .collect()
        };
        let mut added = false;
        let mut next_index = header
            .tree
            .children
            .iter()
            .filter_map(|c| c.path.first().copied())
            .max()
            .unwrap_or(1)
            .saturating_add(1);
        for mut part in fetched {
            if let Some(ref pid) = part.provider_part_id
                && existing_ids.contains(pid)
            {
                continue;
            }
            part.path = vec![next_index];
            next_index = next_index.saturating_add(1);
            header.tree.children.push(part);
            added = true;
        }
        Ok(added)
    }

    fn fetch_attachment(
        &mut self,
        header: &Header,
        part: &Part,
        _max_encoded: usize,
        max_decoded: usize,
    ) -> Result<Option<Vec<u8>>> {
        let Some(att_id) = part.provider_part_id.as_deref() else {
            return Ok(None);
        };
        let Some(immutable_id) = header
            .email_id
            .as_deref()
            .or_else(|| header.key.strip_prefix("oid:"))
        else {
            return Ok(None);
        };
        // A deferred file can be requested long after we read the body.
        if !self.listed_for_import(immutable_id) {
            return Ok(None);
        }
        let check = format!(
            "{GRAPH_ORIGIN}/v1.0/me/messages/{}?$select=id,parentFolderId",
            percent_encode(immutable_id)
        );
        let current = self
            .graph_get(&check, false, true, MICROSOFT_TOKEN_MAX_BYTES)
            .map_err(EmailError::from)?;
        match current.status {
            404 => return Ok(None),
            403 => return Err(EmailError::MicrosoftSignInStopped),
            200 => {
                let row = serde_json::from_slice(&current.body)
                    .map_err(|_| EmailError::Protocol("invalid Graph message JSON".into()))?;
                if !self.can_import(immutable_id, &row) {
                    return Ok(None);
                }
            }
            _ => {
                return Err(EmailError::Protocol(format!(
                    "Microsoft Graph message returned HTTP {}",
                    current.status
                )));
            }
        }
        let url = format!(
            "{GRAPH_ORIGIN}/v1.0/me/messages/{}/attachments/{}/$value",
            percent_encode(immutable_id),
            percent_encode(att_id),
        );
        let resp = match self.graph_get(&url, false, true, max_decoded) {
            Ok(r) => r,
            Err(MicrosoftWireError::BodyCap) => {
                return Err(EmailError::InvalidInput(
                    "attachment is larger than the allowed size".into(),
                ));
            }
            Err(other) => return Err(EmailError::from(other)),
        };
        if resp.status == 404 {
            return Ok(None);
        }
        if resp.status == 403 {
            return Err(EmailError::MicrosoftSignInStopped);
        }
        if resp.status != 200 {
            return Err(EmailError::Protocol(format!(
                "Microsoft Graph attachment fetch returned HTTP {}",
                resp.status
            )));
        }
        if resp.body.len() > max_decoded {
            return Err(EmailError::InvalidInput(
                "attachment is larger than the allowed size".into(),
            ));
        }
        Ok(Some(resp.body))
    }

    fn verify_live_messages(
        &mut self,
        _mailboxes: &[MailboxInfo],
        tracked: &[TrackedMessage],
        folder_cap_active: bool,
    ) -> Result<HashMap<String, RemoteMessageStatus>> {
        if folder_cap_active
            || !self.listing_complete
            || !self.folders.deletion_roles_complete()
            || self.verified_subject.as_deref() != Some(self.expected_subject.as_str())
        {
            return Ok(HashMap::new());
        }

        let mut out = HashMap::with_capacity(tracked.len());
        // The first check to run out of retries is the last to have any, and
        // a few in a row without an answer end the asking.
        let mut retry = true;
        let mut unanswered = 0usize;
        for item in tracked {
            let Some(immutable_id) = item
                .email_id
                .as_deref()
                .or_else(|| item.key.strip_prefix("oid:"))
            else {
                out.insert(item.key.clone(), RemoteMessageStatus::Unknown);
                continue;
            };

            if let Some(parent_id) = self.seen_parent_by_id.get(immutable_id) {
                let status = if self.folders.deleted_role_ids.contains(parent_id) {
                    RemoteMessageStatus::InProviderTrash
                } else {
                    RemoteMessageStatus::Live
                };
                out.insert(item.key.clone(), status);
                continue;
            }

            // Missing from the active listing: verify exact state (recovery folder vs 404).
            if unanswered >= MAX_UNANSWERED_CHECKS {
                out.insert(item.key.clone(), RemoteMessageStatus::Unknown);
                continue;
            }
            let url = format!(
                "{GRAPH_ORIGIN}/v1.0/me/messages/{}?$select=id,parentFolderId",
                percent_encode(immutable_id),
            );
            let reply = self.graph_request(&url, false, true, MICROSOFT_TOKEN_MAX_BYTES, retry);
            if matches!(&reply, Ok(resp) if !matches!(resp.status, 408 | 500..=599)) {
                unanswered = 0;
            } else {
                unanswered += 1;
                retry = false;
            }
            let status = match reply {
                Ok(resp) if resp.status == 200 => {
                    match serde_json::from_slice::<Value>(&resp.body) {
                        Ok(val) => {
                            let parent_id = val
                                .get("parentFolderId")
                                .and_then(Value::as_str)
                                .unwrap_or("");
                            if self.folders.deleted_role_ids.contains(parent_id) {
                                RemoteMessageStatus::InProviderTrash
                            } else {
                                RemoteMessageStatus::Live
                            }
                        }
                        Err(_) => RemoteMessageStatus::Unknown,
                    }
                }
                Ok(resp) if resp.status == 404 => RemoteMessageStatus::PermanentlyDeleted,
                Ok(resp) if resp.status == 403 => return Err(EmailError::MicrosoftSignInStopped),
                Err(MicrosoftWireError::Email(
                    err @ (EmailError::MicrosoftSignInStopped
                    | EmailError::MicrosoftSignInNeeded
                    | EmailError::Cancelled),
                )) => return Err(err),
                Ok(_) | Err(_) => RemoteMessageStatus::Unknown,
            };
            out.insert(item.key.clone(), status);
        }
        // Mail that all vanishes at once is held for a day before any of it is
        // removed. One message we couldn't place must not make that look partial.
        let found = |s: &RemoteMessageStatus| {
            matches!(
                s,
                RemoteMessageStatus::Live | RemoteMessageStatus::InProviderTrash
            )
        };
        if out.values().any(|s| *s == RemoteMessageStatus::Unknown) && !out.values().any(found) {
            out.clear();
        }
        Ok(out)
    }

    fn wire_audit(&self) -> WireAudit {
        self.audit.clone()
    }

    fn logout(&mut self) -> Result<()> {
        self.map.save(&self.root)
    }
}

fn parse_retry_after(resp: &HttpResponse) -> Option<u64> {
    resp.header("retry-after")
        .and_then(|v| v.trim().parse::<u64>().ok())
}

fn format_graph_recipient(val: &Value) -> Option<String> {
    let ea = val.get("emailAddress")?;
    let addr = ea
        .get("address")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())?;
    let name = ea
        .get("name")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case(addr));
    match name {
        Some(n) => {
            let escaped = n.replace('\\', "\\\\").replace('"', "\\\"");
            Some(format!("\"{escaped}\" <{addr}>"))
        }
        None => Some(format!("<{addr}>")),
    }
}

fn format_graph_recipient_list(arr: Option<&Vec<Value>>) -> Option<String> {
    let items: Vec<String> = arr?.iter().filter_map(format_graph_recipient).collect();
    (!items.is_empty()).then(|| items.join(", "))
}

fn parse_rfc3339_ms(raw: Option<&str>) -> Option<i64> {
    raw?.trim()
        .parse::<Timestamp>()
        .ok()
        .map(Timestamp::as_millisecond)
}

fn build_header_from_graph(
    msg: &Value,
    immutable_id: &str,
    uid: u32,
    uid_validity: u32,
    folders: &ResolvedFolders,
    attachments: Vec<Part>,
) -> Header {
    let parent_id = msg
        .get("parentFolderId")
        .and_then(Value::as_str)
        .unwrap_or("");
    let mut raw_headers = String::new();
    let mut seen_names: HashSet<String> = HashSet::new();
    let mut top_content_type: Option<String> = None;

    if let Some(hdrs) = msg.get("internetMessageHeaders").and_then(Value::as_array) {
        for entry in hdrs {
            let Some(name) = entry.get("name").and_then(Value::as_str) else {
                continue;
            };
            let Some(value) = entry.get("value").and_then(Value::as_str) else {
                continue;
            };
            let clean_val = value.replace(['\r', '\n'], " ");
            let lower = name.to_ascii_lowercase();
            if lower == "content-type" && top_content_type.is_none() {
                top_content_type = Some(clean_val.clone());
            }
            seen_names.insert(lower);
            raw_headers.push_str(name);
            raw_headers.push_str(": ");
            raw_headers.push_str(&clean_val);
            raw_headers.push_str("\r\n");
        }
    }

    if !seen_names.contains("message-id")
        && let Some(mid) = msg.get("internetMessageId").and_then(Value::as_str)
        && !mid.trim().is_empty()
    {
        raw_headers.push_str("Message-ID: ");
        raw_headers.push_str(mid.trim());
        raw_headers.push_str("\r\n");
    }
    if !seen_names.contains("from")
        && let Some(from) = msg.get("from").and_then(format_graph_recipient)
    {
        raw_headers.push_str("From: ");
        raw_headers.push_str(&from);
        raw_headers.push_str("\r\n");
    }
    if !seen_names.contains("sender")
        && let Some(sender) = msg.get("sender").and_then(format_graph_recipient)
    {
        raw_headers.push_str("Sender: ");
        raw_headers.push_str(&sender);
        raw_headers.push_str("\r\n");
    }
    if !seen_names.contains("to")
        && let Some(to) =
            format_graph_recipient_list(msg.get("toRecipients").and_then(Value::as_array))
    {
        raw_headers.push_str("To: ");
        raw_headers.push_str(&to);
        raw_headers.push_str("\r\n");
    }
    if !seen_names.contains("cc")
        && let Some(cc) =
            format_graph_recipient_list(msg.get("ccRecipients").and_then(Value::as_array))
    {
        raw_headers.push_str("Cc: ");
        raw_headers.push_str(&cc);
        raw_headers.push_str("\r\n");
    }
    if !seen_names.contains("subject")
        && let Some(subject) = msg.get("subject").and_then(Value::as_str)
    {
        let clean = subject.replace(['\r', '\n'], " ");
        raw_headers.push_str("Subject: ");
        raw_headers.push_str(&clean);
        raw_headers.push_str("\r\n");
    }
    raw_headers.push_str("\r\n");

    let mut header = Header {
        location: Location {
            mailbox: MICROSOFT_MAILBOX_NAME.to_owned(),
            uid_validity,
            uid,
        },
        email_id: Some(immutable_id.to_owned()),
        gm_thrid: None,
        mailbox_role: FolderRole::All,
        attachment_names_checked: true,
        ..Header::default()
    };
    headers::fill_from_raw_headers(&mut header, raw_headers.as_bytes());

    // MAPI PidTagInReplyToId (`String 0x1042`) reply linkage fallback when
    // Outlook.com omitted RFC 5322 `In-Reply-To` from `internetMessageHeaders`.
    if header.in_reply_to.is_empty()
        && let Some(props) = msg
            .get("singleValueExtendedProperties")
            .and_then(Value::as_array)
    {
        for prop in props {
            if prop
                .get("id")
                .and_then(Value::as_str)
                .is_some_and(|id| id.eq_ignore_ascii_case("String 0x1042"))
                && let Some(val) = prop.get("value").and_then(Value::as_str)
            {
                let ids = headers::split_ids(val);
                if !ids.is_empty() {
                    header.in_reply_to.extend(ids);
                    break;
                }
            }
        }
    }

    let sent_ms = parse_rfc3339_ms(msg.get("sentDateTime").and_then(Value::as_str));
    let recv_ms = parse_rfc3339_ms(msg.get("receivedDateTime").and_then(Value::as_str));
    header.internal_date_ms = sent_ms.or(recv_ms);
    if header.date_ms.is_none() {
        header.date_ms = header.internal_date_ms;
    }

    if folders
        .sentitems_id
        .as_deref()
        .is_some_and(|s| s == parent_id)
    {
        header.labels.push("\\Sent".to_owned());
    }
    if msg.get("isDraft").and_then(Value::as_bool).unwrap_or(false)
        || folders.drafts_id.as_deref().is_some_and(|d| d == parent_id)
    {
        header.labels.push("\\Draft".to_owned());
    }
    if folders
        .junkemail_id
        .as_deref()
        .is_some_and(|j| j == parent_id)
    {
        header.labels.push("\\Junk".to_owned());
    }

    header.tree = build_synthetic_tree(msg, top_content_type.as_deref(), attachments);
    header.key = header.compute_stable_key();
    header
}

fn build_synthetic_tree(
    msg: &Value,
    top_content_type: Option<&str>,
    attachments: Vec<Part>,
) -> Part {
    let odata_type = msg
        .get("@odata.type")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_ascii_lowercase();
    let ct_lower = top_content_type.unwrap_or("").to_ascii_lowercase();

    let is_event_message = odata_type.ends_with("eventmessage")
        || odata_type.ends_with("eventmessagerequest")
        || odata_type.ends_with("eventmessageresponse")
        || odata_type.ends_with("eventmessagedetail")
        || ct_lower.starts_with("text/calendar");

    if is_event_message {
        return Part {
            path: vec![1],
            mime: "text/calendar".to_owned(),
            ..Part::default()
        };
    }

    let alt = Part {
        path: vec![1],
        mime: "multipart/alternative".to_owned(),
        children: vec![
            Part {
                path: vec![1, 1],
                mime: "text/plain".to_owned(),
                ..Part::default()
            },
            Part {
                path: vec![1, 2],
                mime: "text/html".to_owned(),
                ..Part::default()
            },
        ],
        ..Part::default()
    };

    let root_mime = if ct_lower.starts_with("multipart/report") {
        "multipart/report".to_owned()
    } else {
        "multipart/mixed".to_owned()
    };

    let mut children = Vec::with_capacity(1 + attachments.len());
    children.push(alt);
    children.extend(attachments);

    Part {
        path: Vec::new(),
        mime: root_mime,
        children,
        ..Part::default()
    }
}

/// Open a live Microsoft Graph reader backed by `SsrfHttpsClient` and sign-in custody.
pub fn open_live(root: &Path, cfg: &ImapConnectionConfig) -> Result<Box<dyn ImapSource + Send>> {
    crate::sign_in::require(root, cfg.auth_mode)?;
    let client = compiled_microsoft_client().ok_or_else(|| {
        EmailError::Storage("this build does not offer sign in with Microsoft".into())
    })?;
    let subject = cfg
        .account_subject
        .as_deref()
        .filter(|s| !s.is_empty())
        .ok_or(EmailError::MicrosoftSignInNeeded)?;
    let http = SsrfHttpsClient::new();
    let store = CustodyMicrosoftTokenStore::new(root);
    let source = MicrosoftGraphSource::with_dependencies(
        http,
        store,
        root,
        &cfg.account,
        subject,
        client,
        shared_jwks_cache(),
        Arc::new(ThreadRetrySleeper),
    )?;
    Ok(Box::new(source))
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::io::{self, Cursor, Read, Write};
    use std::net::SocketAddr;
    use std::sync::{Arc, Barrier, Mutex};

    use jiff::tz::TimeZone;
    use serde_json::json;
    use solstone_core_oauth::oidc::test_signer;
    use solstone_core_oauth::ssrf::{HttpsAttemptIo, send_with_io};
    use tempfile::TempDir;

    use crate::attachment_sync;
    use crate::choice::AttachmentScope;
    use crate::discovery::{
        DiscoveryKind, DiscoveryNet, discover_email_with_net_and_options,
        discover_email_with_options,
    };
    use crate::imap::ReconnectingImapSource;
    use crate::model::{MessageType, RangePreset};
    use crate::sync::{self, SyncOptions};
    use solstone_core_dns::{MxRecord, SrvLookupOutcome};
    use solstone_core_format::content::segment_items;

    fn sign_test_id_token(
        client_id: &str,
        sub: &str,
        nonce: Option<&str>,
        exp: i64,
        email: Option<&str>,
    ) -> String {
        let mut claims = json!({
            "iss": MICROSOFT_CONSUMERS_ISSUER,
            "aud": client_id,
            "sub": sub,
            "exp": exp,
            "iat": exp - 3600,
        });
        if let Some(n) = nonce {
            claims["nonce"] = json!(n);
        }
        if let Some(e) = email {
            claims["email"] = json!(e);
        }
        test_signer::sign_rs256_id_token("ms-test-kid", &claims)
    }

    #[derive(Clone, Debug)]
    struct RecordedHttpReq {
        url: String,
        max_body_bytes: usize,
    }

    #[derive(Clone)]
    struct MockAttachment {
        id: String,
        odata_type: String,
        name: String,
        content_type: String,
        size: u64,
        is_inline: bool,
        content_id: Option<String>,
        bytes: Vec<u8>,
        force_body_cap_when_limit_below: Option<usize>,
    }

    #[derive(Clone)]
    struct MockGraphMessage {
        id: String,
        parent_folder_id: String,
        odata_type: Option<String>,
        subject: String,
        from: String,
        to: Vec<String>,
        sent_iso: String,
        is_draft: bool,
        internet_message_id: String,
        internet_message_headers: Vec<(String, String)>,
        ext_in_reply_to_0x1042: Option<String>,
        has_attachments: bool,
        body_content_type: String,
        body_content: String,
        attachments: Vec<MockAttachment>,
    }

    impl MockGraphMessage {
        fn new(
            id: &str,
            folder: &str,
            from: &str,
            to: &str,
            subject: &str,
            body_html: &str,
        ) -> Self {
            Self {
                id: id.to_owned(),
                parent_folder_id: folder.to_owned(),
                odata_type: None,
                subject: subject.to_owned(),
                from: from.to_owned(),
                to: vec![to.to_owned()],
                sent_iso: "2026-12-10T15:00:00Z".to_owned(),
                is_draft: false,
                internet_message_id: format!("<{id}@outlook.test>"),
                internet_message_headers: vec![
                    ("Message-ID".into(), format!("<{id}@outlook.test>")),
                    ("Content-Type".into(), "multipart/alternative".into()),
                ],
                ext_in_reply_to_0x1042: None,
                has_attachments: false,
                body_content_type: "html".to_owned(),
                body_content: body_html.to_owned(),
                attachments: Vec::new(),
            }
        }
    }

    #[derive(Clone, Copy)]
    enum Fault {
        Status(u16),
        /// A 429 with this `Retry-After`.
        SlowDown(&'static str),
        Drop,
    }

    /// Answers the next `left` requests whose URL holds `path` and ends with `tail`.
    struct ScriptedFault {
        path: &'static str,
        tail: &'static str,
        left: usize,
        fault: Fault,
    }

    #[derive(Default)]
    struct MockGraphState {
        faults: Vec<ScriptedFault>,
        account: String,
        folders: HashMap<String, String>,
        messages: Vec<MockGraphMessage>,
        next_token_responses: Vec<HttpResponse>,
        jwks_json: Option<String>,
        throttle_list_remaining: usize,
        throttle_retry_after: Option<String>,
        throttle_forever: bool,
        fail_verify_with_revoked: bool,
        inject_scan_body_field: bool,
        inject_hijacked_next_link: Option<String>,
        requests: Vec<RecordedHttpReq>,
    }

    impl MockGraphState {
        fn standard(account: &str) -> Self {
            let mut folders = HashMap::new();
            folders.insert("sentitems".into(), "F-SENT".into());
            folders.insert("drafts".into(), "F-DRAFTS".into());
            folders.insert("deleteditems".into(), "F-DELETED".into());
            folders.insert("junkemail".into(), "F-JUNK".into());
            folders.insert("archive".into(), "F-ARCHIVE".into());
            folders.insert("inbox".into(), "F-INBOX".into());
            folders.insert("recoverableitemsdeletions".into(), "F-RECOV-DEL".into());
            folders.insert("recoverableitemspurges".into(), "F-RECOV-PURGE".into());
            Self {
                account: account.to_owned(),
                folders,
                jwks_json: Some(test_signer::jwks_json("ms-test-kid")),
                ..Self::default()
            }
        }
    }

    #[derive(Clone)]
    struct MockGraphHttp {
        state: Arc<Mutex<MockGraphState>>,
    }

    impl MockGraphHttp {
        fn new(state: MockGraphState) -> Self {
            Self {
                state: Arc::new(Mutex::new(state)),
            }
        }

        fn requests(&self) -> Vec<RecordedHttpReq> {
            self.state.lock().unwrap().requests.clone()
        }

        fn clear_requests(&self) {
            self.state.lock().unwrap().requests.clear();
        }
    }

    fn json_resp(status: u16, val: Value) -> HttpResponse {
        HttpResponse {
            status,
            headers: vec![("content-type".into(), "application/json".into())],
            body: serde_json::to_vec(&val).unwrap(),
        }
    }

    impl OAuthHttpClient for MockGraphHttp {
        fn send(&self, request: &HttpRequest) -> std::result::Result<HttpResponse, SsrfFetchError> {
            let mut st = self.state.lock().unwrap();
            st.requests.push(RecordedHttpReq {
                url: request.url.clone(),
                max_body_bytes: request.max_body_bytes,
            });

            if let Some(hit) = st.faults.iter_mut().find(|f| {
                f.left > 0 && request.url.contains(f.path) && request.url.ends_with(f.tail)
            }) {
                hit.left -= 1;
                let (status, headers) = match hit.fault {
                    Fault::Drop => return Err(SsrfFetchError::Connect),
                    Fault::Status(status) => (status, Vec::new()),
                    Fault::SlowDown(after) => (429, vec![("retry-after".into(), after.into())]),
                };
                return Ok(HttpResponse {
                    status,
                    headers,
                    body: b"{}".to_vec(),
                });
            }

            if request.url == TOKEN_URL {
                if !st.next_token_responses.is_empty() {
                    return Ok(st.next_token_responses.remove(0));
                }
                return Ok(json_resp(
                    200,
                    json!({
                        "token_type": "Bearer",
                        "access_token": "ms-access-fresh",
                        "expires_in": 3600,
                        "scope": "Mail.Read openid"
                    }),
                ));
            }

            if request.url == MICROSOFT_CONSUMERS_JWKS_URL {
                let body = st
                    .jwks_json
                    .clone()
                    .unwrap_or_else(|| test_signer::jwks_json("ms-test-kid"))
                    .into_bytes();
                return Ok(HttpResponse {
                    status: 200,
                    headers: vec![("content-type".into(), "application/json".into())],
                    body,
                });
            }

            let rest = request
                .url
                .strip_prefix("https://graph.microsoft.com/v1.0/")
                .unwrap_or("");
            let (path, query) = rest.split_once('?').unwrap_or((rest, ""));

            if path == "me" {
                return Ok(json_resp(
                    200,
                    json!({
                        "id": "me-1",
                        "mail": st.account,
                        "userPrincipalName": st.account
                    }),
                ));
            }

            if let Some(role) = path.strip_prefix("me/mailFolders/") {
                let role_lower = role.to_ascii_lowercase();
                if let Some(id) = st.folders.get(&role_lower) {
                    return Ok(json_resp(
                        200,
                        json!({ "id": id, "displayName": role, "totalItemCount": 0 }),
                    ));
                }
                return Ok(json_resp(
                    404,
                    json!({ "error": { "code": "ErrorItemNotFound", "message": "not found" } }),
                ));
            }

            if path == "me/messages" {
                if st.throttle_forever {
                    return Ok(HttpResponse {
                        status: 429,
                        headers: vec![("retry-after".into(), "2".into())],
                        body: b"{}".to_vec(),
                    });
                }
                if st.throttle_list_remaining > 0 {
                    st.throttle_list_remaining -= 1;
                    let mut headers = Vec::new();
                    if let Some(ra) = st.throttle_retry_after.clone() {
                        headers.push(("retry-after".into(), ra));
                    }
                    return Ok(HttpResponse {
                        status: 429,
                        headers,
                        body: b"{}".to_vec(),
                    });
                }
                let mut value = Vec::new();
                for m in &st.messages {
                    if m.parent_folder_id == "F-RECOV-DEL" || m.parent_folder_id == "F-RECOV-PURGE"
                    {
                        continue;
                    }
                    let mut row = json!({
                        "id": m.id,
                        "parentFolderId": m.parent_folder_id
                    });
                    if st.inject_scan_body_field {
                        row["bodyPreview"] = json!("leaked preview");
                    }
                    value.push(row);
                }
                let mut payload = json!({ "value": value });
                if let Some(hijack) = st.inject_hijacked_next_link.take() {
                    payload["@odata.nextLink"] = json!(hijack);
                }
                return Ok(json_resp(200, payload));
            }

            if let Some(tail) = path.strip_prefix("me/messages/") {
                let segs: Vec<&str> = tail.split('/').collect();
                let msg_id = percent_decode_lossy(segs[0]);
                if segs.len() == 1 {
                    if st.fail_verify_with_revoked && query == "$select=id,parentFolderId" {
                        return Ok(HttpResponse {
                            status: 401,
                            headers: Vec::new(),
                            body: b"{}".to_vec(),
                        });
                    }
                    let Some(m) = st.messages.iter().find(|x| x.id == msg_id) else {
                        return Ok(json_resp(
                            404,
                            json!({ "error": { "code": "ErrorItemNotFound" } }),
                        ));
                    };
                    if query.contains("$select=id,body") {
                        return Ok(json_resp(
                            200,
                            json!({
                                "id": m.id,
                                "parentFolderId": m.parent_folder_id,
                                "body": {
                                    "contentType": m.body_content_type,
                                    "content": m.body_content
                                }
                            }),
                        ));
                    }
                    if query == "$select=id,parentFolderId" {
                        return Ok(json_resp(
                            200,
                            json!({ "id": m.id, "parentFolderId": m.parent_folder_id }),
                        ));
                    }
                    let hdrs: Vec<Value> = m
                        .internet_message_headers
                        .iter()
                        .map(|(n, v)| json!({ "name": n, "value": v }))
                        .collect();
                    let to_recs: Vec<Value> =
                        m.to.iter()
                            .map(|a| json!({ "emailAddress": { "address": a } }))
                            .collect();
                    let mut obj = json!({
                        "id": m.id,
                        "parentFolderId": m.parent_folder_id,
                        "subject": m.subject,
                        "from": { "emailAddress": { "address": m.from } },
                        "toRecipients": to_recs,
                        "ccRecipients": [],
                        "bccRecipients": [],
                        "sentDateTime": m.sent_iso,
                        "receivedDateTime": m.sent_iso,
                        "isDraft": m.is_draft,
                        "internetMessageId": m.internet_message_id,
                        "internetMessageHeaders": hdrs,
                        "hasAttachments": m.has_attachments,
                    });
                    if let Some(dt) = &m.odata_type {
                        obj["@odata.type"] = json!(dt);
                    }
                    if let Some(ext) = &m.ext_in_reply_to_0x1042 {
                        obj["singleValueExtendedProperties"] = json!([{
                            "id": "String 0x1042",
                            "value": ext
                        }]);
                    }
                    return Ok(json_resp(200, obj));
                }

                if segs.len() == 2 && segs[1] == "attachments" {
                    let Some(m) = st.messages.iter().find(|x| x.id == msg_id) else {
                        return Ok(json_resp(404, json!({})));
                    };
                    let items: Vec<Value> = m
                        .attachments
                        .iter()
                        .map(|a| {
                            let mut v = json!({
                                "@odata.type": a.odata_type,
                                "id": a.id,
                                "name": a.name,
                                "contentType": a.content_type,
                                "size": a.size,
                                "isInline": a.is_inline,
                            });
                            if let Some(cid) = &a.content_id {
                                v["contentId"] = json!(cid);
                            }
                            v
                        })
                        .collect();
                    return Ok(json_resp(200, json!({ "value": items })));
                }

                if segs.len() == 4 && segs[1] == "attachments" && segs[3] == "$value" {
                    let att_id = percent_decode_lossy(segs[2]);
                    let Some(m) = st.messages.iter().find(|x| x.id == msg_id) else {
                        return Ok(json_resp(404, json!({})));
                    };
                    let Some(a) = m.attachments.iter().find(|x| x.id == att_id) else {
                        return Ok(json_resp(404, json!({})));
                    };
                    if a.force_body_cap_when_limit_below
                        .is_some_and(|threshold| request.max_body_bytes <= threshold)
                    {
                        return Err(SsrfFetchError::BodyCap);
                    }
                    return Ok(HttpResponse {
                        status: 200,
                        headers: vec![("content-type".into(), a.content_type.clone())],
                        body: a.bytes.clone(),
                    });
                }
            }

            Ok(json_resp(404, json!({})))
        }
    }

    #[derive(Clone, Default)]
    struct RecordingSleeper {
        sleeps: Arc<Mutex<Vec<Duration>>>,
        /// The owner cancels work on this journal during every wait.
        cancels: Option<PathBuf>,
    }

    impl RetrySleeper for RecordingSleeper {
        fn sleep(&self, dur: Duration) {
            self.sleeps.lock().unwrap().push(dur);
            if let Some(root) = &self.cancels {
                store::request_cancel(root).unwrap();
            }
        }
    }

    fn test_client() -> MicrosoftClient {
        MicrosoftClient {
            id: "00000000-0000-0000-0000-000000000001".into(),
        }
    }

    fn valid_tokens(account: &str, subject: &str) -> StoredMicrosoftTokens {
        StoredMicrosoftTokens {
            access_token: "ms-access-initial".into(),
            refresh_token: Some("ms-refresh-initial".into()),
            expires_at_ms: Some(Timestamp::now().as_millisecond() + 3_600_000),
            account: account.to_owned(),
            subject: subject.to_owned(),
        }
    }

    fn open_mock_source(
        root: &Path,
        http: MockGraphHttp,
        account: &str,
        subject: &str,
        sleeper: RecordingSleeper,
    ) -> MicrosoftGraphSource<MockGraphHttp, MemoryMicrosoftTokenStore> {
        MicrosoftGraphSource::with_dependencies(
            http,
            MemoryMicrosoftTokenStore::new(Some(valid_tokens(account, subject))),
            root,
            account,
            subject,
            test_client(),
            Arc::new(JwksCache::new()),
            Arc::new(sleeper),
        )
        .unwrap()
    }

    mod retries;

    #[test]
    fn offer_gate_requires_both_client_id_and_offered_switch() {
        assert!(!sign_in_offered(None, false));
        assert!(!sign_in_offered(None, true));
        assert!(!sign_in_offered(Some(""), true));
        assert!(!sign_in_offered(Some("client-id"), false));
        assert!(sign_in_offered(Some("client-id"), true));
        assert!(
            !compiled_sign_in_offered(),
            "release/default builds must compile Sign in with Microsoft OFF"
        );
    }

    #[test]
    fn refresh_accepts_consumer_shape_and_refuses_bad_scope_sub_mismatch_and_revocation() {
        let tmp = TempDir::new().unwrap();
        let client = test_client();
        let now_unix = Timestamp::now().as_second();

        // (a) Consumer token shape: `Mail.Read openid` without `offline_access` echoed,
        // and omitted `refresh_token` preserves prior refresh_token.
        let mut st = MockGraphState::standard("maya@outlook.com");
        st.next_token_responses.push(json_resp(
            200,
            json!({
                "token_type": "Bearer",
                "access_token": "ms-access-rotated",
                "expires_in": 3600,
                "scope": "Mail.Read openid"
            }),
        ));
        let http = MockGraphHttp::new(st);
        let store = MemoryMicrosoftTokenStore::new(Some(StoredMicrosoftTokens {
            access_token: "ms-access-stale".into(),
            refresh_token: Some("ms-refresh-keep".into()),
            expires_at_ms: Some(1),
            account: "maya@outlook.com".into(),
            subject: "sub-alice".into(),
        }));
        let mut src = MicrosoftGraphSource::with_dependencies(
            http.clone(),
            store.clone(),
            tmp.path(),
            "maya@outlook.com",
            "sub-alice",
            client.clone(),
            Arc::new(JwksCache::new()),
            Arc::new(RecordingSleeper::default()),
        )
        .unwrap();
        src.list_mailboxes().unwrap();
        let stored = store.load().unwrap().unwrap();
        assert_eq!(stored.access_token, "ms-access-rotated");
        assert_eq!(stored.refresh_token.as_deref(), Some("ms-refresh-keep"));

        // (b) Widened, empty, omitted, and Mail.Read-less scopes fail closed, persist nothing, 0 Graph calls.
        for bad_scope in [
            Some("Mail.Read Mail.ReadWrite"),
            Some("Mail.Read Mail.Send"),
            Some("Mail.Read IMAP.AccessAsUser.All"),
            Some("Mail.Read Files.Read"),
            Some("Mail.Read User.Read"),
            Some("openid offline_access"),
            Some(""),
            Some("   "),
            None,
        ] {
            let mut st = MockGraphState::standard("maya@outlook.com");
            let mut payload = json!({
                "token_type": "Bearer",
                "access_token": "ms-access-evil",
                "refresh_token": "ms-refresh-evil",
                "expires_in": 3600
            });
            if let Some(s) = bad_scope {
                payload["scope"] = json!(s);
            }
            st.next_token_responses.push(json_resp(200, payload));
            let http = MockGraphHttp::new(st);
            let store = MemoryMicrosoftTokenStore::new(Some(StoredMicrosoftTokens {
                access_token: "ms-access-old".into(),
                refresh_token: Some("ms-refresh-old".into()),
                expires_at_ms: Some(1),
                account: "maya@outlook.com".into(),
                subject: "sub-alice".into(),
            }));
            let mut src = MicrosoftGraphSource::with_dependencies(
                http.clone(),
                store.clone(),
                tmp.path(),
                "maya@outlook.com",
                "sub-alice",
                client.clone(),
                Arc::new(JwksCache::new()),
                Arc::new(RecordingSleeper::default()),
            )
            .unwrap();
            let err = src.list_mailboxes().unwrap_err();
            assert!(
                matches!(err, EmailError::MicrosoftSignInStopped),
                "bad scope {bad_scope:?} must fail closed: {err:?}"
            );
            let kept = store.load().unwrap().unwrap();
            assert_eq!(kept.access_token, "ms-access-old");
            assert_eq!(kept.refresh_token.as_deref(), Some("ms-refresh-old"));
            assert!(
                http.requests()
                    .iter()
                    .all(|r| !r.url.starts_with(GRAPH_ORIGIN)),
                "zero Graph calls may follow rejected scope {bad_scope:?}"
            );
        }

        // (c) Refreshed id_token with mismatched `sub` fails closed, persists nothing, 0 Graph calls.
        let wrong_sub_id_token = sign_test_id_token(
            &client.id,
            "sub-bob-intruder",
            None,
            now_unix + 3600,
            Some("bob@outlook.com"),
        );
        let mut st = MockGraphState::standard("maya@outlook.com");
        st.next_token_responses.push(json_resp(
            200,
            json!({
                "token_type": "Bearer",
                "access_token": "ms-access-bob",
                "refresh_token": "ms-refresh-bob",
                "expires_in": 3600,
                "scope": "Mail.Read openid",
                "id_token": wrong_sub_id_token
            }),
        ));
        let http = MockGraphHttp::new(st);
        let store = MemoryMicrosoftTokenStore::new(Some(StoredMicrosoftTokens {
            access_token: "ms-access-old".into(),
            refresh_token: Some("ms-refresh-old".into()),
            expires_at_ms: Some(1),
            account: "maya@outlook.com".into(),
            subject: "sub-alice".into(),
        }));
        let mut src = MicrosoftGraphSource::with_dependencies(
            http.clone(),
            store.clone(),
            tmp.path(),
            "maya@outlook.com",
            "sub-alice",
            client.clone(),
            Arc::new(JwksCache::new()),
            Arc::new(RecordingSleeper::default()),
        )
        .unwrap();
        let err = src.list_mailboxes().unwrap_err();
        assert!(matches!(err, EmailError::MicrosoftSignInStopped));
        assert_eq!(store.load().unwrap().unwrap().access_token, "ms-access-old");
        assert!(
            http.requests()
                .iter()
                .all(|r| !r.url.starts_with(GRAPH_ORIGIN))
        );

        // (d) Refreshed id_token with matching `sub` succeeds.
        let ok_id_token = sign_test_id_token(
            &client.id,
            "sub-alice",
            None,
            now_unix + 3600,
            Some("maya@outlook.com"),
        );
        let mut st = MockGraphState::standard("maya@outlook.com");
        st.next_token_responses.push(json_resp(
            200,
            json!({
                "token_type": "Bearer",
                "access_token": "ms-access-verified",
                "expires_in": 3600,
                "scope": "Mail.Read openid",
                "id_token": ok_id_token
            }),
        ));
        let http = MockGraphHttp::new(st);
        let mut src = MicrosoftGraphSource::with_dependencies(
            http,
            store.clone(),
            tmp.path(),
            "maya@outlook.com",
            "sub-alice",
            client.clone(),
            Arc::new(JwksCache::new()),
            Arc::new(RecordingSleeper::default()),
        )
        .unwrap();
        src.list_mailboxes().unwrap();
        assert_eq!(
            store.load().unwrap().unwrap().access_token,
            "ms-access-verified"
        );
        assert_eq!(
            src.wire_audit().verbs.get("GET jwks"),
            Some(&1),
            "JWKS fetch during refresh ID-token verification must route through wire guard & WireAudit"
        );

        // (e) HTTP 400 invalid_grant + AADSTS70000 -> MicrosoftSignInStopped (distinct from Needed/Unavailable).
        let mut st = MockGraphState::standard("maya@outlook.com");
        st.next_token_responses.push(json_resp(
            400,
            json!({
                "error": "invalid_grant",
                "error_codes": [70000],
                "error_description": "AADSTS70000: revoked"
            }),
        ));
        let http = MockGraphHttp::new(st);
        let store = MemoryMicrosoftTokenStore::new(Some(StoredMicrosoftTokens {
            access_token: "ms-access-old".into(),
            refresh_token: Some("ms-refresh-revoked".into()),
            expires_at_ms: Some(1),
            account: "maya@outlook.com".into(),
            subject: "sub-alice".into(),
        }));
        let mut src = MicrosoftGraphSource::with_dependencies(
            http,
            store,
            tmp.path(),
            "maya@outlook.com",
            "sub-alice",
            client.clone(),
            Arc::new(JwksCache::new()),
            Arc::new(RecordingSleeper::default()),
        )
        .unwrap();
        let err = src.list_mailboxes().unwrap_err();
        assert!(matches!(err, EmailError::MicrosoftSignInStopped));
        assert_eq!(err.attention_reason(), Some("microsoft_sign_in_stopped"));
        assert_eq!(
            EmailError::MicrosoftSignInNeeded.attention_reason(),
            Some("microsoft_sign_in_needed")
        );
        assert_eq!(EmailError::SignInStoreUnavailable.attention_reason(), None);

        // (f) Load-time subject mismatch fails closed with MicrosoftSignInNeeded and 0 Graph calls.
        let http = MockGraphHttp::new(MockGraphState::standard("maya@outlook.com"));
        let mismatched_store =
            MemoryMicrosoftTokenStore::new(Some(valid_tokens("bob@outlook.com", "sub-bob")));
        let err = MicrosoftGraphSource::with_dependencies(
            http.clone(),
            mismatched_store,
            tmp.path(),
            "maya@outlook.com",
            "sub-alice",
            client,
            Arc::new(JwksCache::new()),
            Arc::new(RecordingSleeper::default()),
        )
        .unwrap_err();
        assert!(matches!(err, EmailError::MicrosoftSignInNeeded));
        assert!(http.requests().is_empty());
    }

    #[test]
    fn wire_guard_refuses_mutations_delta_off_origin_scan_bodies_and_verifies_over_64kib_body_cap()
    {
        // 1. Non-GET methods to Graph refused.
        for method in ["POST", "PATCH", "PUT", "DELETE"] {
            assert!(
                classify_request(
                    method,
                    "https://graph.microsoft.com/v1.0/me/messages",
                    false
                )
                .is_err(),
                "{method} to Graph must be refused"
            );
        }
        // 2. Every /delta spelling and $batch refused.
        for bad_url in [
            "https://graph.microsoft.com/v1.0/me/mailFolders/delta",
            "https://graph.microsoft.com/v1.0/me/mailFolders/inbox/messages/delta",
            "https://graph.microsoft.com/v1.0/me/messages/DELTA",
            "https://graph.microsoft.com/v1.0/me/messages/%64elta",
            "https://graph.microsoft.com/v1.0/me/messages/%44ELTA",
            "https://graph.microsoft.com/v1.0/$batch",
            "https://graph.microsoft.com/v1.0/me/messages/1/move",
            "https://graph.microsoft.com/v1.0/me/sendMail",
            "https://graph.microsoft.com.evil.test/v1.0/me/messages?$select=id",
            "https://api.solstone.app/v1.0/me/messages?$select=id",
            "http://graph.microsoft.com/v1.0/me",
        ] {
            assert!(
                classify_request("GET", bad_url, false).is_err(),
                "must refuse {bad_url}"
            );
        }
        assert!(
            classify_request("POST", "https://graph.microsoft.com/v1.0/$batch", false).is_err()
        );

        // 3. Scan-phase body fields and missing $select refused.
        for bad_scan in [
            "https://graph.microsoft.com/v1.0/me/messages",
            "https://graph.microsoft.com/v1.0/me/messages?$select=",
            "https://graph.microsoft.com/v1.0/me/messages?$select=id,body",
            "https://graph.microsoft.com/v1.0/me/messages?$select=id&$select=body",
            "https://graph.microsoft.com/v1.0/me/messages?$select=id,bodyPreview",
            "https://graph.microsoft.com/v1.0/me/messages?$select=id,uniqueBody",
            "https://graph.microsoft.com/v1.0/me/messages/m1/attachments?$select=id,contentBytes",
            "https://graph.microsoft.com/v1.0/me/messages/m1/attachments/a1/$value",
        ] {
            assert!(
                classify_request("GET", bad_scan, true).is_err(),
                "must refuse scan URL {bad_scan}"
            );
        }

        // 4. Response scan body guard rejects leaked body keys.
        assert!(check_scan_response_has_no_body(&json!({"id": "m1", "subject": "ok"})).is_ok());
        for leak in ["body", "bodyPreview", "uniqueBody", "contentBytes"] {
            assert!(
                check_scan_response_has_no_body(&json!({"value": [{ leak: "secret" }]})).is_err()
            );
        }

        // 5. @odata.nextLink hijack fails closed inside refresh_active_listing.
        let tmp = TempDir::new().unwrap();
        for hijack in [
            "https://graph.microsoft.com.evil.test/v1.0/me/messages?$select=id&$skiptoken=x",
            "https://graph.microsoft.com/v1.0/me/messages/delta?$select=id",
        ] {
            let mut st = MockGraphState::standard("maya@outlook.com");
            st.inject_hijacked_next_link = Some(hijack.to_owned());
            let http = MockGraphHttp::new(st);
            let mut src = open_mock_source(
                tmp.path(),
                http,
                "maya@outlook.com",
                "sub-alice",
                RecordingSleeper::default(),
            );
            let err = src.list_mailboxes().unwrap_err();
            assert!(
                matches!(err, EmailError::ReadOnlyGuard(_)),
                "hijack {hijack} must hit ReadOnlyGuard, got {err:?}"
            );
        }

        // 6. Explicit max_body_bytes caps across all request classes.
        let mut st = MockGraphState::standard("maya@outlook.com");
        st.messages.push(MockGraphMessage::new(
            "m1",
            "F-SENT",
            "maya@outlook.com",
            "alex@example.com",
            "Hi",
            "<p>Hello</p>",
        ));
        let http = MockGraphHttp::new(st);
        let mut src = open_mock_source(
            tmp.path(),
            http.clone(),
            "maya@outlook.com",
            "sub-alice",
            RecordingSleeper::default(),
        );
        let mbs = src.list_mailboxes().unwrap();
        let hdrs = src.scan_uids(&mbs[0], &[1]).unwrap();
        let html_part = &hdrs[0].tree.children[0].children[1];
        let _ = src.fetch_texts(&[(&hdrs[0], html_part)]).unwrap();
        let reqs = http.requests();
        assert!(reqs.iter().any(|r| r.url.contains("/v1.0/me/messages?")
            && r.max_body_bytes >= MICROSOFT_LIST_MAX_BYTES));
        assert!(reqs.iter().any(|r| {
            r.url.contains("/v1.0/me/messages/m1?")
                && !r.url.contains("$select=id,body")
                && r.max_body_bytes >= MICROSOFT_METADATA_MAX_BYTES
        }));
        assert!(reqs.iter().any(|r| {
            r.url.contains("$select=id,body") && r.max_body_bytes >= MICROSOFT_BODY_MAX_BYTES
        }));
        assert_eq!(
            token_refresh_request(&test_client(), "r").max_body_bytes,
            MICROSOFT_TOKEN_MAX_BYTES
        );

        // 7. Real `solstone_core_oauth::ssrf::send_with_io` >64 KiB JSON payload test.
        struct FakeOver64KStream {
            resp: Cursor<Vec<u8>>,
        }
        impl Read for FakeOver64KStream {
            fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
                self.resp.read(buf)
            }
        }
        impl Write for FakeOver64KStream {
            fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
                Ok(buf.len())
            }
            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }
        struct FakeOver64KIo {
            raw_response: Vec<u8>,
        }
        impl HttpsAttemptIo for FakeOver64KIo {
            type Stream = FakeOver64KStream;
            fn resolve(&mut self, _host: &str, port: u16) -> io::Result<Vec<SocketAddr>> {
                Ok(vec![SocketAddr::from(([93, 184, 216, 34], port))])
            }
            fn connect_tls(
                &mut self,
                _address: SocketAddr,
                _server_name: &str,
                _connect_timeout: Duration,
                _io_timeout: Duration,
            ) -> std::result::Result<Self::Stream, SsrfFetchError> {
                Ok(FakeOver64KStream {
                    resp: Cursor::new(self.raw_response.clone()),
                })
            }
        }
        let big_body = format!(r#"{{"value":[{{"id":"{}"}}]}}"#, "a".repeat(80 * 1024));
        let raw_http = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            big_body.len(),
            big_body
        )
        .into_bytes();
        let default_req =
            HttpRequest::get("https://graph.microsoft.com/v1.0/me/messages?$select=id");
        let mut io1 = FakeOver64KIo {
            raw_response: raw_http.clone(),
        };
        assert!(matches!(
            send_with_io(&default_req, &mut io1),
            Err(SsrfFetchError::BodyCap)
        ));
        let sized_req = default_req.with_max_body_bytes(MICROSOFT_LIST_MAX_BYTES);
        let mut io2 = FakeOver64KIo {
            raw_response: raw_http,
        };
        let ok = send_with_io(&sized_req, &mut io2).expect("explicit cap must allow >64 KiB");
        assert_eq!(ok.body.len(), big_body.len());
    }

    #[test]
    fn headers_only_scan_reads_zero_bodies_and_zero_attachments() {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path();
        let now = Timestamp::now();
        let zone = TimeZone::UTC;

        let mut st = MockGraphState::standard("maya@outlook.com");
        let mut m = MockGraphMessage::new(
            "IMM-SCAN-1",
            "F-SENT",
            "maya@outlook.com",
            "alex@example.com",
            "Quarterly notes",
            "<p>Body that must not be fetched during scan</p>",
        );
        m.has_attachments = true;
        m.attachments.push(MockAttachment {
            id: "ATT-1".into(),
            odata_type: "#microsoft.graph.fileAttachment".into(),
            name: "notes.pdf".into(),
            content_type: "application/pdf".into(),
            size: 1200,
            is_inline: false,
            content_id: None,
            bytes: b"%PDF-1.4 secret".to_vec(),
            force_body_cap_when_limit_below: None,
        });
        st.messages.push(m);
        let http = MockGraphHttp::new(st);
        let mut src = open_mock_source(
            root,
            http.clone(),
            "maya@outlook.com",
            "sub-scan",
            RecordingSleeper::default(),
        );
        let cfg = ImapConnectionConfig::microsoft_graph("maya@outlook.com", "sub-scan").unwrap();
        sync::connect_and_verify_config(root, &cfg, &mut src, now).unwrap();
        let scan = sync::run_header_scan(root, &mut src, now, &zone, false).unwrap();
        assert_eq!(scan.wire.body_section_requests, 0);
        for req in http.requests() {
            assert!(
                !req.url.contains("$select=id,body"),
                "scan must never fetch body: {}",
                req.url
            );
            assert!(
                !req.url.contains("/$value"),
                "scan must never fetch attachment bytes: {}",
                req.url
            );
            assert!(
                !req.url.to_ascii_lowercase().contains("delta"),
                "scan must never touch delta: {}",
                req.url
            );
        }
    }

    #[test]
    fn answered_parent_and_deferred_file_follow_moves_after_listing() {
        let tmp = TempDir::new().unwrap();
        let mut st = MockGraphState::standard("maya@outlook.com");
        let mut parent = MockGraphMessage::new(
            "p",
            "F-INBOX",
            "alex@example.com",
            "maya@outlook.com",
            "subject",
            "<p>body</p>",
        );
        parent.has_attachments = true;
        parent.attachments.push(MockAttachment {
            id: "file".into(),
            odata_type: "#microsoft.graph.fileAttachment".into(),
            name: "note.txt".into(),
            content_type: "text/plain".into(),
            size: 4,
            is_inline: false,
            content_id: None,
            bytes: b"note".to_vec(),
            force_body_cap_when_limit_below: None,
        });
        st.messages.push(parent);
        let http = MockGraphHttp::new(st);
        let mut src = open_mock_source(
            tmp.path(),
            http.clone(),
            "maya@outlook.com",
            "sub-alice",
            RecordingSleeper::default(),
        );
        let mbs = src.list_mailboxes().unwrap();
        let hdrs = src.scan_uids(&mbs[0], &[1]).unwrap();
        let h = &hdrs[0];
        let html = &h.tree.children[0].children[1];
        let attachment = crate::model::Part {
            provider_part_id: Some("file".into()),
            ..Default::default()
        };
        http.state.lock().unwrap().messages[0].parent_folder_id = "F-DELETED".into();
        assert_eq!(src.fetch_texts(&[(h, html)]).unwrap(), vec![None]);
        assert_eq!(
            src.fetch_attachment(h, &attachment, 512, 512).unwrap(),
            None
        );
        assert!(!http.requests().iter().any(|r| r.url.contains("/$value")));
        http.state.lock().unwrap().messages[0].parent_folder_id = "F-INBOX".into();
        src.list_mailboxes().unwrap();
        assert!(src.fetch_texts(&[(h, html)]).unwrap()[0].is_some());
        assert_eq!(
            src.fetch_attachment(h, &attachment, 512, 512).unwrap(),
            Some(b"note".to_vec())
        );
    }

    #[test]
    fn synthetic_corpus_parity_0x1042_inline_only_reconnecting_restored_backup_and_oversized_settlement()
     {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path();
        let now = Timestamp::now();
        let zone = TimeZone::UTC;

        let mut st = MockGraphState::standard("maya@outlook.com");
        let tiny_png = b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR".to_vec();

        // 1. Answered parent in Inbox with inline-only cid image (hasAttachments == false!)
        let mut parent = MockGraphMessage::new(
            "IMM-PARENT",
            "F-INBOX",
            "alex@example.com",
            "maya@outlook.com",
            "Project kick-off",
            r#"<p>See screenshot: <img src="cid:parent-photo@ms"></p>"#,
        );
        parent.sent_iso = "2026-12-10T10:00:00Z".into();
        parent.has_attachments = false; // Graph reports false for inline-only attachments!
        parent.attachments.push(MockAttachment {
            id: "ATT-PINLINE".into(),
            odata_type: "#microsoft.graph.fileAttachment".into(),
            name: "parent-shot.png".into(),
            content_type: "image/png".into(),
            size: tiny_png.len() as u64,
            is_inline: true,
            content_id: Some("<parent-photo@ms>".into()),
            bytes: tiny_png.clone(),
            force_body_cap_when_limit_below: None,
        });
        st.messages.push(parent);

        // 2. Owner reply whose RFC In-Reply-To was dropped by Outlook.com, recovered via String 0x1042,
        //    carrying inline-only cid image + signature cid image (hasAttachments == false)
        //    plus referenceAttachment, itemAttachment, .rpmsg, and oversized-byte fileAttachment!
        let mut reply = MockGraphMessage::new(
            "IMM-REPLY",
            "F-SENT",
            "maya@outlook.com",
            "alex@example.com",
            "Re: Project kick-off",
            r#"<p>Looks great: <img src="cid:owner-photo@ms"></p><div class="gmail_signature"><img src="cid:sig-logo@ms"></div>"#,
        );
        reply.sent_iso = "2026-12-10T10:15:00Z".into();
        reply.ext_in_reply_to_0x1042 = Some("<IMM-PARENT@outlook.test>".into());
        reply.has_attachments = false; // tests refresh_inline_attachments on owner too!
        reply.attachments.push(MockAttachment {
            id: "ATT-OINLINE".into(),
            odata_type: "#microsoft.graph.fileAttachment".into(),
            name: "owner-shot.png".into(),
            content_type: "image/png".into(),
            size: tiny_png.len() as u64,
            is_inline: true,
            content_id: Some("owner-photo@ms".into()),
            bytes: tiny_png.clone(),
            force_body_cap_when_limit_below: None,
        });
        reply.attachments.push(MockAttachment {
            id: "ATT-SIG".into(),
            odata_type: "#microsoft.graph.fileAttachment".into(),
            name: "sig.png".into(),
            content_type: "image/png".into(),
            size: tiny_png.len() as u64,
            is_inline: true,
            content_id: Some("sig-logo@ms".into()),
            bytes: tiny_png.clone(),
            force_body_cap_when_limit_below: None,
        });
        st.messages.push(reply);

        // 3. Sent note with normal PDF, referenceAttachment, itemAttachment, .rpmsg, and undersized-metadata PDF.
        let mut files_msg = MockGraphMessage::new(
            "IMM-FILES",
            "F-SENT",
            "maya@outlook.com",
            "alex@example.com",
            "Documents",
            "<p>Attached are the files.</p>",
        );
        files_msg.sent_iso = "2026-12-10T11:00:00Z".into();
        files_msg.has_attachments = true;
        files_msg.attachments = vec![
            MockAttachment {
                id: "ATT-PDF".into(),
                odata_type: "#microsoft.graph.fileAttachment".into(),
                name: "agenda.pdf".into(),
                content_type: "application/pdf".into(),
                size: 16,
                is_inline: false,
                content_id: None,
                bytes: b"%PDF-1.4 agenda!".to_vec(),
                force_body_cap_when_limit_below: None,
            },
            MockAttachment {
                id: "ATT-ONEDRIVE".into(),
                odata_type: "#microsoft.graph.referenceAttachment".into(),
                name: "shared.pdf".into(),
                content_type: "application/pdf".into(),
                size: 100,
                is_inline: false,
                content_id: None,
                bytes: b"must never fetch".to_vec(),
                force_body_cap_when_limit_below: None,
            },
            MockAttachment {
                id: "ATT-ITEM".into(),
                odata_type: "#microsoft.graph.itemAttachment".into(),
                name: "attached-mail.eml".into(),
                content_type: "message/rfc822".into(),
                size: 100,
                is_inline: false,
                content_id: None,
                bytes: b"must never fetch".to_vec(),
                force_body_cap_when_limit_below: None,
            },
            MockAttachment {
                id: "ATT-RPMSG".into(),
                odata_type: "#microsoft.graph.fileAttachment".into(),
                name: "message.rpmsg".into(),
                content_type: "application/octet-stream".into(),
                size: 100,
                is_inline: false,
                content_id: None,
                bytes: b"must never fetch".to_vec(),
                force_body_cap_when_limit_below: None,
            },
            MockAttachment {
                id: "ATT-OVERAUTO".into(),
                odata_type: "#microsoft.graph.fileAttachment".into(),
                name: "sneaky-big.pdf".into(),
                content_type: "application/pdf".into(),
                size: 100, // Graph underestimates size below AUTO_ENCODED_LIMIT!
                is_inline: false,
                content_id: None,
                bytes: vec![b'X'; crate::attachment_parts::HARD_LIMIT + 1],
                // On auto-fetch (max_decoded == AUTO_ENCODED_LIMIT), trigger SsrfFetchError::BodyCap.
                force_body_cap_when_limit_below: Some(crate::attachment_parts::AUTO_ENCODED_LIMIT),
            },
        ];
        st.messages.push(files_msg);

        // 4. Forward + self-addressed Inbox duplicate of IMM-FILES (same Message-ID)
        let mut fwd = MockGraphMessage::new(
            "IMM-FWD",
            "F-SENT",
            "maya@outlook.com",
            "sam@example.com",
            "Fwd: Contract",
            "<p>Passing this along.</p>",
        );
        fwd.sent_iso = "2026-12-10T11:30:00Z".into();
        st.messages.push(fwd);

        let mut self_dup = MockGraphMessage::new(
            "IMM-SELF-DUP",
            "F-INBOX",
            "maya@outlook.com",
            "maya@outlook.com",
            "Documents",
            "<p>Attached are the files.</p>",
        );
        self_dup.sent_iso = "2026-12-10T11:00:00Z".into();
        self_dup.internet_message_id = "<IMM-FILES@outlook.test>".into();
        self_dup.internet_message_headers = vec![
            ("Message-ID".into(), "<IMM-FILES@outlook.test>".into()),
            ("Content-Type".into(), "multipart/alternative".into()),
        ];
        st.messages.push(self_dup);

        // 5. Left-out corpus: auto-reply, calendar eventMessage, delivery report (multipart/report)
        let mut auto = MockGraphMessage::new(
            "IMM-AUTO",
            "F-SENT",
            "maya@outlook.com",
            "alex@example.com",
            "Out of office",
            "<p>Away</p>",
        );
        auto.internet_message_headers
            .push(("Auto-Submitted".into(), "auto-replied".into()));
        st.messages.push(auto);

        let mut cal = MockGraphMessage::new(
            "IMM-CAL",
            "F-SENT",
            "maya@outlook.com",
            "alex@example.com",
            "Accepted: Sync",
            "<p>Accepted</p>",
        );
        cal.odata_type = Some("#microsoft.graph.eventMessageResponse".into());
        st.messages.push(cal);

        let mut report = MockGraphMessage::new(
            "IMM-REPORT",
            "F-SENT",
            "maya@outlook.com",
            "alex@example.com",
            "Undeliverable",
            "<p>Bounce</p>",
        );
        report.internet_message_headers = vec![
            ("Message-ID".into(), "<IMM-REPORT@outlook.test>".into()),
            (
                "Content-Type".into(),
                "multipart/report; report-type=delivery-status".into(),
            ),
        ];
        st.messages.push(report);

        // 6. Mixed human note with meeting.ics + brief.pdf -> SELECTED, brief.pdf fetched.
        let mut mixed = MockGraphMessage::new(
            "IMM-MIXED",
            "F-SENT",
            "maya@outlook.com",
            "alex@example.com",
            "Agenda and invite",
            "<p>Here is the calendar invite and the brief.</p>",
        );
        mixed.sent_iso = "2026-12-10T12:00:00Z".into();
        mixed.has_attachments = true;
        mixed.attachments = vec![
            MockAttachment {
                id: "ATT-ICS".into(),
                odata_type: "#microsoft.graph.fileAttachment".into(),
                name: "meeting.ics".into(),
                content_type: "text/calendar".into(),
                size: 120,
                is_inline: false,
                content_id: None,
                bytes: b"BEGIN:VCALENDAR".to_vec(),
                force_body_cap_when_limit_below: None,
            },
            MockAttachment {
                id: "ATT-BRIEF".into(),
                odata_type: "#microsoft.graph.fileAttachment".into(),
                name: "brief.pdf".into(),
                content_type: "application/pdf".into(),
                size: 16,
                is_inline: false,
                content_id: None,
                bytes: b"%PDF-1.4 brief!!".to_vec(),
                force_body_cap_when_limit_below: None,
            },
        ];
        st.messages.push(mixed);

        let http = MockGraphHttp::new(st);
        let http_reopen = http.clone();
        let root_reopen = root.to_path_buf();
        let open = move || -> Result<Box<dyn ImapSource + Send>> {
            Ok(Box::new(open_mock_source(
                &root_reopen,
                http_reopen.clone(),
                "maya@outlook.com",
                "sub-corpus",
                RecordingSleeper::default(),
            )))
        };
        let mut client =
            ReconnectingImapSource::with_initial(open().unwrap(), open, 1, Duration::ZERO);

        let cfg = ImapConnectionConfig::microsoft_graph("maya@outlook.com", "sub-corpus").unwrap();
        sync::connect_and_verify_config(root, &cfg, &mut client, now).unwrap();
        sync::run_header_scan(root, &mut client, now, &zone, false).unwrap();

        let decisions = store::read_decisions(root).unwrap();
        let dec = |k: &str| decisions.iter().find(|d| d.key == k).unwrap();
        // Reply resolved parent via String 0x1042 with angle brackets stripped!
        let reply_dec = dec("oid:IMM-REPLY");
        assert_eq!(reply_dec.outcome, "selected");
        assert_eq!(reply_dec.message_type, Some(MessageType::Replies));
        assert_eq!(reply_dec.parent.outcome, "certain");
        assert_eq!(
            reply_dec.parent.parent_key.as_deref(),
            Some("oid:IMM-PARENT")
        );
        assert_eq!(dec("oid:IMM-FWD").message_type, Some(MessageType::Forwards));
        assert_eq!(dec("oid:IMM-MIXED").outcome, "selected");
        // Self-addressed Inbox duplicate was deduplicated (not a separate selected decision).
        assert!(!decisions.iter().any(|d| d.key == "oid:IMM-SELF-DUP"));
        assert_eq!(
            dec("oid:IMM-AUTO").left_out_bucket,
            Some(crate::select::LeftOutBucket::AutomaticReplies)
        );
        assert_eq!(
            dec("oid:IMM-CAL").left_out_bucket,
            Some(crate::select::LeftOutBucket::CalendarResponses)
        );
        assert_eq!(
            dec("oid:IMM-REPORT").left_out_bucket,
            Some(crate::select::LeftOutBucket::DeliveryReports)
        );

        // Sync with AttachmentScope::Both through ReconnectingImapSource.
        sync::save_choice_with_files(
            root,
            RangePreset::All,
            MessageType::ALL.to_vec(),
            now,
            &zone,
            Some(AttachmentScope::Both),
            Some(false),
        )
        .unwrap();
        let report = sync::run_sync(root, &mut client, now, &zone, SyncOptions::default()).unwrap();
        assert_eq!(report.landed_messages, 4);

        // Verify referenceAttachment, itemAttachment, .rpmsg, and signature image were NEVER fetched!
        let reqs = http.requests();
        for forbidden in [
            "ATT-ONEDRIVE",
            "ATT-ITEM",
            "ATT-RPMSG",
            "ATT-SIG",
            "ATT-ICS",
        ] {
            assert!(
                !reqs
                    .iter()
                    .any(|r| r.url.contains(forbidden) && r.url.contains("/$value")),
                "must never fetch {forbidden}"
            );
        }
        // Verify inline-only cid images WERE fetched on BOTH owner AND answered parent
        // AND persisted into HeaderCache!
        assert!(
            reqs.iter().any(|r| r.url.contains("ATT-OINLINE/$value")),
            "owner inline-only cid image must be fetched via ReconnectingImapSource"
        );
        assert!(
            reqs.iter().any(|r| r.url.contains("ATT-PINLINE/$value")),
            "parent inline-only cid image must be fetched via ReconnectingImapSource"
        );
        let cache = HeaderCache::open(&store::header_cache_path(root)).unwrap();
        assert!(
            cache
                .get("oid:IMM-REPLY")
                .unwrap()
                .unwrap()
                .tree
                .children
                .iter()
                .any(|p| p.provider_part_id.as_deref() == Some("ATT-OINLINE"))
        );
        assert!(
            cache
                .get("oid:IMM-PARENT")
                .unwrap()
                .unwrap()
                .tree
                .children
                .iter()
                .any(|p| p.provider_part_id.as_deref() == Some("ATT-PINLINE"))
        );

        // Verify oversized auto-fetch (SsrfFetchError::BodyCap) settled as "too_large" (retryable, NEVER "unavailable"),
        // with HttpRequest.max_body_bytes == AUTO_ENCODED_LIMIT.
        let over_auto_req = reqs
            .iter()
            .find(|r| r.url.contains("ATT-OVERAUTO/$value"))
            .expect("ATT-OVERAUTO must be attempted");
        assert_eq!(
            over_auto_req.max_body_bytes,
            crate::attachment_parts::AUTO_ENCODED_LIMIT
        );
        let landed = store::read_landed(root).unwrap();
        let files_rec = landed.iter().find(|r| r.key == "oid:IMM-FILES").unwrap();
        let seg_dir = root.join("chronicle").join(&files_rec.segment_rel);
        let row: Value = serde_json::from_str(
            fs::read_to_string(seg_dir.join("conversation_transcript.jsonl"))
                .unwrap()
                .lines()
                .nth(1)
                .unwrap(),
        )
        .unwrap();
        let sneaky = row["attachments"]
            .as_array()
            .unwrap()
            .iter()
            .find(|a| a["name"] == "sneaky-big.pdf")
            .unwrap();
        let sneaky_id = sneaky["attachment_id"].as_str().unwrap();
        let derived_auto = segment_items::derive_attachment_state(
            root,
            &files_rec.day,
            &files_rec.segment,
            sneaky,
            None,
        );
        assert_eq!(derived_auto["state"], "too_large");

        // Manual retry (`queue_item`) raises cap to HARD_LIMIT; body.len() > HARD_LIMIT
        // settles as "over_limit" (NEVER "unavailable")!
        attachment_sync::queue_item(root, &files_rec.day, &files_rec.segment, sneaky_id).unwrap();
        http.clear_requests();
        sync::run_sync(root, &mut client, now, &zone, SyncOptions::default()).unwrap();
        let over_manual_req = http
            .requests()
            .into_iter()
            .find(|r| r.url.contains("ATT-OVERAUTO/$value"))
            .expect("manual retry must attempt ATT-OVERAUTO");
        assert_eq!(
            over_manual_req.max_body_bytes,
            crate::attachment_parts::HARD_LIMIT
        );
        let derived_manual = segment_items::derive_attachment_state(
            root,
            &files_rec.day,
            &files_rec.segment,
            sneaky,
            None,
        );
        assert_eq!(derived_manual["state"], "over_limit");

        // Restored-backup Worker::side inline-only Names -> Both upgrade!
        let tmp2 = TempDir::new().unwrap();
        let root2 = tmp2.path();
        let mut st2 = MockGraphState::standard("maya@outlook.com");
        let mut inline_only = MockGraphMessage::new(
            "IMM-RESTORE-INLINE",
            "F-SENT",
            "maya@outlook.com",
            "alex@example.com",
            "Photo note",
            r#"<p>Look: <img src="cid:restored@ms"></p>"#,
        );
        inline_only.has_attachments = false;
        inline_only.attachments.push(MockAttachment {
            id: "ATT-RESTORED".into(),
            odata_type: "#microsoft.graph.fileAttachment".into(),
            name: "photo.png".into(),
            content_type: "image/png".into(),
            size: tiny_png.len() as u64,
            is_inline: true,
            content_id: Some("restored@ms".into()),
            bytes: tiny_png,
            force_body_cap_when_limit_below: None,
        });
        st2.messages.push(inline_only);
        let http2 = MockGraphHttp::new(st2);
        let mut src2 = open_mock_source(
            root2,
            http2.clone(),
            "maya@outlook.com",
            "sub-restore-inline",
            RecordingSleeper::default(),
        );
        let cfg2 = ImapConnectionConfig::microsoft_graph("maya@outlook.com", "sub-restore-inline")
            .unwrap();
        sync::connect_and_verify_config(root2, &cfg2, &mut src2, now).unwrap();
        sync::run_header_scan(root2, &mut src2, now, &zone, false).unwrap();
        sync::save_choice_with_files(
            root2,
            RangePreset::All,
            MessageType::ALL.to_vec(),
            now,
            &zone,
            Some(AttachmentScope::Names),
            Some(false),
        )
        .unwrap();
        sync::run_sync(root2, &mut src2, now, &zone, SyncOptions::default()).unwrap();
        // Simulate backup restore: delete headers.sqlite and microsoft-uids.json!
        let _ = fs::remove_file(store::header_cache_path(root2));
        let _ = fs::remove_file(uid_map_path(root2));
        // Fresh source rebuilds cache (headers have hasAttachments==false -> no inline part in tree),
        // then Names -> Both triggers Worker::side -> refresh_inline_attachments -> lands photo.png!
        sync::save_choice_with_files(
            root2,
            RangePreset::All,
            MessageType::ALL.to_vec(),
            now,
            &zone,
            Some(AttachmentScope::Both),
            Some(false),
        )
        .unwrap();
        http2.clear_requests();
        let mut src2_fresh = open_mock_source(
            root2,
            http2.clone(),
            "maya@outlook.com",
            "sub-restore-inline",
            RecordingSleeper::default(),
        );
        sync::run_sync(root2, &mut src2_fresh, now, &zone, SyncOptions::default()).unwrap();
        assert!(
            http2
                .requests()
                .iter()
                .any(|r| r.url.contains("ATT-RESTORED/$value")),
            "Worker::side must refresh inline-only metadata after backup restore and fetch photo.png"
        );
        let rec2 = store::read_landed(root2).unwrap().pop().unwrap();
        let seg2 = root2.join("chronicle").join(&rec2.segment_rel);
        let row2: Value = serde_json::from_str(
            fs::read_to_string(seg2.join("conversation_transcript.jsonl"))
                .unwrap()
                .lines()
                .nth(1)
                .unwrap(),
        )
        .unwrap();
        let att_id2 = row2["attachments"][0]["attachment_id"].as_str().unwrap();
        assert!(
            segment_items::find_raw_attachment(&seg2, att_id2).is_some(),
            "restored-backup Names -> Both inline attachment must land raw bytes"
        );
    }

    fn test_apply_mailbox_deletions(
        root: &Path,
        plan: &crate::reconcile::MailboxDeletionPlan,
    ) -> Result<crate::reconcile::AppliedMailboxDeletions> {
        let mut applied = crate::reconcile::AppliedMailboxDeletions::default();
        for del in &plan.whole_segments {
            let seg_dir = root.join("chronicle").join(&del.segment_rel);
            let _ = fs::remove_dir_all(&seg_dir);
            applied.deleted_segments.push(del.segment_rel.clone());
            applied
                .deleted_sent_keys
                .extend(del.sent_keys.iter().cloned());
            applied
                .deleted_item_ids
                .extend(del.item_ids.iter().cloned());
        }
        for edit in &plan.edited_segments {
            let tx_path = root
                .join("chronicle")
                .join(&edit.segment_rel)
                .join("conversation_transcript.jsonl");
            let drop_keys: HashSet<&str> =
                edit.remove_sent_keys.iter().map(String::as_str).collect();
            let strip_keys: HashSet<&str> = edit
                .strip_reply_to
                .iter()
                .map(|s| s.sent_key.as_str())
                .collect();
            if let Ok(raw) = fs::read_to_string(&tx_path) {
                let mut out_lines = Vec::new();
                for (i, line) in raw.lines().enumerate() {
                    if i == 0 {
                        out_lines.push(line.to_owned());
                        continue;
                    }
                    if let Ok(mut row) = serde_json::from_str::<Value>(line) {
                        let key = row
                            .pointer("/email/key")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_owned();
                        if drop_keys.contains(key.as_str()) {
                            continue;
                        }
                        if strip_keys.contains(key.as_str())
                            && let Some(obj) = row.as_object_mut()
                        {
                            obj.remove("reply_to");
                        }
                        out_lines.push(serde_json::to_string(&row).unwrap());
                    } else {
                        out_lines.push(line.to_owned());
                    }
                }
                let _ = fs::write(&tx_path, out_lines.join("\n") + "\n");
            }
            applied
                .deleted_sent_keys
                .extend(edit.remove_sent_keys.iter().cloned());
            applied
                .deleted_item_ids
                .extend(edit.remove_item_ids.iter().cloned());
            for s in &edit.strip_reply_to {
                applied
                    .stripped_parent_links
                    .push((s.parent_key.clone(), s.sent_key.clone()));
            }
        }
        Ok(applied)
    }

    fn run_sync_with_test_deletions(
        root: &Path,
        source: &mut dyn ImapSource,
        now: Timestamp,
        zone: &TimeZone,
    ) -> Result<sync::SyncReport> {
        let hook = |r: &Path, plan: &crate::reconcile::MailboxDeletionPlan| {
            test_apply_mailbox_deletions(r, plan)
        };
        sync::run_sync_with_hooks(
            root,
            source,
            now,
            zone,
            SyncOptions::default(),
            None,
            Some(&hook),
        )
    }

    #[test]
    fn deletion_lifecycle_recovery_folders_restore_restored_backup_empty_mailbox_and_fail_closed() {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path();
        let t0 = Timestamp::from_second(1_796_900_000).unwrap();
        let zone = TimeZone::UTC;

        let mut st = MockGraphState::standard("maya@outlook.com");
        // Live messages to test move, delete, empty, purge, shift+delete, restore, 404.
        let mut p1 = MockGraphMessage::new(
            "IMM-P1",
            "F-INBOX",
            "alex@example.com",
            "maya@outlook.com",
            "Thread",
            "<p>Parent</p>",
        );
        p1.sent_iso = "2026-12-10T09:00:00Z".into();
        let mut s_reply = MockGraphMessage::new(
            "IMM-S-REPLY",
            "F-SENT",
            "maya@outlook.com",
            "alex@example.com",
            "Re: Thread",
            "<p>My reply</p>",
        );
        s_reply.sent_iso = "2026-12-10T09:30:00Z".into();
        s_reply.ext_in_reply_to_0x1042 = Some("<IMM-P1@outlook.test>".into());
        let s_archive = MockGraphMessage::new(
            "IMM-ARCHIVE",
            "F-SENT",
            "maya@outlook.com",
            "alex@example.com",
            "Archive me",
            "<p>Keep me</p>",
        );
        let s_del = MockGraphMessage::new(
            "IMM-DEL",
            "F-SENT",
            "maya@outlook.com",
            "alex@example.com",
            "Delete me",
            "<p>To deleteditems</p>",
        );
        let s_empty = MockGraphMessage::new(
            "IMM-EMPTY",
            "F-SENT",
            "maya@outlook.com",
            "alex@example.com",
            "Empty me",
            "<p>To recoverableitemsdeletions</p>",
        );
        let s_purge = MockGraphMessage::new(
            "IMM-PURGE",
            "F-SENT",
            "maya@outlook.com",
            "alex@example.com",
            "Purge me",
            "<p>To recoverableitemspurges</p>",
        );
        let s_404 = MockGraphMessage::new(
            "IMM-404",
            "F-SENT",
            "maya@outlook.com",
            "alex@example.com",
            "Hard gone",
            "<p>Will 404</p>",
        );
        // Pre-existing messages in deleted/recovery/drafts must NEVER be imported.
        let pre_deleted = MockGraphMessage::new(
            "IMM-PRE-DEL",
            "F-DELETED",
            "maya@outlook.com",
            "alex@example.com",
            "Old deleted",
            "<p>No</p>",
        );
        let pre_recov = MockGraphMessage::new(
            "IMM-PRE-RECOV",
            "F-RECOV-DEL",
            "maya@outlook.com",
            "alex@example.com",
            "Old recov",
            "<p>No</p>",
        );
        let pre_purge = MockGraphMessage::new(
            "IMM-PRE-PURGE",
            "F-RECOV-PURGE",
            "maya@outlook.com",
            "alex@example.com",
            "Old purge",
            "<p>No</p>",
        );
        let mut pre_draft = MockGraphMessage::new(
            "IMM-PRE-DRAFT",
            "F-DRAFTS",
            "maya@outlook.com",
            "alex@example.com",
            "Draft",
            "<p>No</p>",
        );
        pre_draft.is_draft = true;

        st.messages = vec![
            p1,
            s_reply,
            s_archive,
            s_del,
            s_empty,
            s_purge,
            s_404,
            pre_deleted,
            pre_recov,
            pre_purge,
            pre_draft,
        ];
        let http = MockGraphHttp::new(st);
        let sleeper = RecordingSleeper::default();
        let cfg = ImapConnectionConfig::microsoft_graph("maya@outlook.com", "sub-del").unwrap();
        {
            let mut src = open_mock_source(
                root,
                http.clone(),
                "maya@outlook.com",
                "sub-del",
                sleeper.clone(),
            );
            sync::connect_and_verify_config(root, &cfg, &mut src, t0).unwrap();
            sync::run_header_scan(root, &mut src, t0, &zone, false).unwrap();
            sync::save_choice_with_files(
                root,
                RangePreset::All,
                MessageType::ALL.to_vec(),
                t0,
                &zone,
                Some(AttachmentScope::Both),
                Some(false),
            )
            .unwrap();
            let rep = sync::run_sync(root, &mut src, t0, &zone, SyncOptions::default()).unwrap();
            assert_eq!(rep.landed_messages, 6);
        }

        // Pre-existing deleted/recovery/drafts never imported.
        let landed_keys = || -> HashSet<String> {
            store::read_landed(root)
                .unwrap()
                .into_iter()
                .map(|r| r.key)
                .collect()
        };
        let keys0 = landed_keys();
        for excluded in [
            "oid:IMM-PRE-DEL",
            "oid:IMM-PRE-RECOV",
            "oid:IMM-PRE-PURGE",
            "oid:IMM-PRE-DRAFT",
        ] {
            assert!(!keys0.contains(excluded));
        }

        // (a) Move Sent -> Archive; (b) delete, empty, purge, and parent delete in one sync!
        {
            let mut st = http.state.lock().unwrap();
            for m in &mut st.messages {
                match m.id.as_str() {
                    "IMM-ARCHIVE" => m.parent_folder_id = "F-ARCHIVE".into(),
                    "IMM-DEL" => m.parent_folder_id = "F-DELETED".into(),
                    "IMM-EMPTY" => m.parent_folder_id = "F-RECOV-DEL".into(),
                    "IMM-PURGE" => m.parent_folder_id = "F-RECOV-PURGE".into(),
                    "IMM-P1" => m.parent_folder_id = "F-DELETED".into(),
                    _ => {}
                }
            }
            // Genuine 404 for IMM-404
            st.messages.retain(|m| m.id != "IMM-404");
        }
        let t1 = Timestamp::from_second(t0.as_second() + 600).unwrap();
        {
            let mut src = open_mock_source(
                root,
                http.clone(),
                "maya@outlook.com",
                "sub-del",
                sleeper.clone(),
            );
            let rep = run_sync_with_test_deletions(root, &mut src, t1, &zone).unwrap();
            assert_eq!(
                rep.deleted_in_mailbox, 3,
                "deleted/empty/purge removed same sync"
            );
            assert_eq!(
                rep.stripped_parents_in_mailbox, 1,
                "deleted parent detached same sync"
            );
        }
        let keys1 = landed_keys();
        assert!(keys1.contains("oid:IMM-ARCHIVE"), "Archive move must stay");
        assert!(
            keys1.contains("oid:IMM-S-REPLY"),
            "Reply stays with parent detached"
        );
        assert!(keys1.contains("oid:IMM-404"), "404 held on first sync");
        assert!(!keys1.contains("oid:IMM-DEL"));
        assert!(!keys1.contains("oid:IMM-EMPTY"));
        assert!(!keys1.contains("oid:IMM-PURGE"));

        // (e) 404 after 30 min still held; after >= 55 min removes!
        let t2 = Timestamp::from_second(t1.as_second() + 1800).unwrap();
        {
            let mut src = open_mock_source(
                root,
                http.clone(),
                "maya@outlook.com",
                "sub-del",
                sleeper.clone(),
            );
            let rep = run_sync_with_test_deletions(root, &mut src, t2, &zone).unwrap();
            assert_eq!(rep.deleted_in_mailbox, 0);
        }
        assert!(landed_keys().contains("oid:IMM-404"));

        let t3 = Timestamp::from_second(t1.as_second() + 3600).unwrap();
        {
            let mut src = open_mock_source(
                root,
                http.clone(),
                "maya@outlook.com",
                "sub-del",
                sleeper.clone(),
            );
            let rep = run_sync_with_test_deletions(root, &mut src, t3, &zone).unwrap();
            assert_eq!(rep.deleted_in_mailbox, 1);
        }
        assert!(!landed_keys().contains("oid:IMM-404"));

        // (d) Restore deleted sent message IMM-DEL -> fresh UID -> re-syncs once;
        //     restore answered parent IMM-P1 -> stays detached!
        {
            let mut st = http.state.lock().unwrap();
            for m in &mut st.messages {
                if m.id == "IMM-DEL" {
                    m.parent_folder_id = "F-SENT".into();
                } else if m.id == "IMM-P1" {
                    m.parent_folder_id = "F-INBOX".into();
                }
            }
        }
        let t4 = Timestamp::from_second(t3.as_second() + 600).unwrap();
        {
            let mut src = open_mock_source(
                root,
                http.clone(),
                "maya@outlook.com",
                "sub-del",
                sleeper.clone(),
            );
            let rep = run_sync_with_test_deletions(root, &mut src, t4, &zone).unwrap();
            assert_eq!(
                rep.landed_messages, 1,
                "restored sent message must re-sync once"
            );
        }
        assert!(landed_keys().contains("oid:IMM-DEL"));
        let reply_rec = store::read_landed(root)
            .unwrap()
            .into_iter()
            .find(|r| r.key == "oid:IMM-S-REPLY")
            .unwrap();
        let reply_row: Value = serde_json::from_str(
            fs::read_to_string(
                root.join("chronicle")
                    .join(&reply_rec.segment_rel)
                    .join("conversation_transcript.jsonl"),
            )
            .unwrap()
            .lines()
            .nth(1)
            .unwrap(),
        )
        .unwrap();
        assert!(
            reply_row.get("reply_to").is_none() || reply_row["reply_to"].is_null(),
            "restored answered parent must stay detached"
        );

        // (g) Fail-closed checks: 429 retry-after backoff succeeds cleanly, persistent 429 removes nothing,
        //     unresolved deletion role IDs remove nothing, revocation removes nothing.
        {
            let mut st = http.state.lock().unwrap();
            st.throttle_list_remaining = 1;
            st.throttle_retry_after = Some("3".into());
        }
        {
            let mut src = open_mock_source(
                root,
                http.clone(),
                "maya@outlook.com",
                "sub-del",
                sleeper.clone(),
            );
            run_sync_with_test_deletions(root, &mut src, t4, &zone).unwrap();
        }
        assert_eq!(
            *sleeper.sleeps.lock().unwrap(),
            vec![Duration::from_secs(3)]
        );

        // Persistent HTTP 429 fails with RateLimited and removes nothing.
        {
            let mut st = http.state.lock().unwrap();
            st.throttle_forever = true;
        }
        {
            let mut src = open_mock_source(
                root,
                http.clone(),
                "maya@outlook.com",
                "sub-del",
                sleeper.clone(),
            );
            let err = run_sync_with_test_deletions(root, &mut src, t4, &zone).unwrap_err();
            assert!(matches!(err, EmailError::RateLimited(_)));
        }
        assert!(landed_keys().contains("oid:IMM-ARCHIVE"));
        http.state.lock().unwrap().throttle_forever = false;

        // Revocation during verify_live_messages fails with MicrosoftSignInStopped and removes nothing.
        {
            let mut st = http.state.lock().unwrap();
            st.fail_verify_with_revoked = true;
            st.next_token_responses.push(json_resp(
                400,
                json!({"error": "invalid_grant", "error_codes": [70000]}),
            ));
            for m in &mut st.messages {
                if m.id == "IMM-ARCHIVE" {
                    m.parent_folder_id = "F-RECOV-DEL".into();
                }
            }
        }
        {
            let mut src = open_mock_source(
                root,
                http.clone(),
                "maya@outlook.com",
                "sub-del",
                sleeper.clone(),
            );
            let err = run_sync_with_test_deletions(root, &mut src, t4, &zone).unwrap_err();
            assert!(matches!(err, EmailError::MicrosoftSignInStopped));
        }
        assert!(landed_keys().contains("oid:IMM-ARCHIVE"));
        {
            let mut st = http.state.lock().unwrap();
            st.fail_verify_with_revoked = false;
            st.next_token_responses.clear();
            for m in &mut st.messages {
                if m.id == "IMM-ARCHIVE" {
                    m.parent_folder_id = "F-ARCHIVE".into();
                }
            }
        }

        // Unresolved `deleteditems` role fails closed before listing (imports nothing, removes nothing).
        {
            let mut st = http.state.lock().unwrap();
            st.folders.remove("deleteditems");
            for m in &mut st.messages {
                if m.id == "IMM-ARCHIVE" {
                    m.parent_folder_id = "F-DELETED".into();
                }
            }
        }
        {
            let mut src = open_mock_source(
                root,
                http.clone(),
                "maya@outlook.com",
                "sub-del",
                sleeper.clone(),
            );
            assert!(run_sync_with_test_deletions(root, &mut src, t4, &zone).is_err());
        }
        assert!(landed_keys().contains("oid:IMM-ARCHIVE"));
        assert!(!landed_keys().contains("oid:IMM-PRE-DEL"));

        // Unresolved `recoverableitemsdeletions` role lets listing finish without importing deleted mail,
        // while `verify_live_messages` fails closed and removes nothing.
        {
            let mut st = http.state.lock().unwrap();
            st.folders.insert("deleteditems".into(), "F-DELETED".into());
            st.folders.remove("recoverableitemsdeletions");
        }
        {
            let mut src = open_mock_source(
                root,
                http.clone(),
                "maya@outlook.com",
                "sub-del",
                sleeper.clone(),
            );
            let rep = run_sync_with_test_deletions(root, &mut src, t4, &zone).unwrap();
            assert_eq!(rep.deleted_in_mailbox, 0);
        }
        assert!(landed_keys().contains("oid:IMM-ARCHIVE"));

        // Restore role id; now test (f) RESTORED BACKUP with BOTH microsoft-uids.json AND headers.sqlite ABSENT!
        {
            let mut st = http.state.lock().unwrap();
            st.folders
                .insert("recoverableitemsdeletions".into(), "F-RECOV-DEL".into());
        }
        // Part f.1: recovery-folder removal after backup restore removes IMM-ARCHIVE same sync!
        let _ = fs::remove_file(uid_map_path(root));
        let _ = fs::remove_file(store::header_cache_path(root));
        let t5 = Timestamp::from_second(t4.as_second() + 600).unwrap();
        {
            let mut src = open_mock_source(
                root,
                http.clone(),
                "maya@outlook.com",
                "sub-del",
                sleeper.clone(),
            );
            let rep = run_sync_with_test_deletions(root, &mut src, t5, &zone).unwrap();
            assert_eq!(rep.deleted_in_mailbox, 1);
        }
        assert!(!landed_keys().contains("oid:IMM-ARCHIVE"));

        // Part f.2: empty mailbox (exists == 0, all remaining tracked items return 404) after backup restore,
        // opening a FRESH MicrosoftGraphSource on every sync across 3 syncs / >24h!
        {
            let mut st = http.state.lock().unwrap();
            st.messages.clear();
        }
        let _ = fs::remove_file(uid_map_path(root));
        let _ = fs::remove_file(store::header_cache_path(root));
        assert!(!uid_map_path(root).exists());

        // Sync 1 (t6): empty mailbox -> MUST persist microsoft-uids.json even with exists == 0, holds vanished folder!
        let t6 = Timestamp::from_second(t5.as_second() + 600).unwrap();
        {
            let mut src = open_mock_source(
                root,
                http.clone(),
                "maya@outlook.com",
                "sub-del",
                sleeper.clone(),
            );
            let rep = run_sync_with_test_deletions(root, &mut src, t6, &zone).unwrap();
            assert_eq!(rep.deleted_in_mailbox, 0, "vanished folder held on sync 1");
        }
        assert!(
            uid_map_path(root).is_file(),
            "Sync 1 on empty restored mailbox must write microsoft-uids.json so uid_validity stays fixed"
        );
        let uv_after_sync1: Value =
            serde_json::from_slice(&fs::read(uid_map_path(root)).unwrap()).unwrap();
        assert!(!landed_keys().is_empty());

        // Sync 2 (t6 + 12h): fresh source, same uid_validity -> still held!
        let t7 = Timestamp::from_second(t6.as_second() + 12 * 3600).unwrap();
        {
            let mut src = open_mock_source(
                root,
                http.clone(),
                "maya@outlook.com",
                "sub-del",
                sleeper.clone(),
            );
            let rep = run_sync_with_test_deletions(root, &mut src, t7, &zone).unwrap();
            assert_eq!(rep.deleted_in_mailbox, 0, "vanished folder held on sync 2");
        }
        let uv_after_sync2: Value =
            serde_json::from_slice(&fs::read(uid_map_path(root)).unwrap()).unwrap();
        assert_eq!(
            uv_after_sync1["uid_validity"],
            uv_after_sync2["uid_validity"]
        );
        assert!(!landed_keys().is_empty());

        // Sync 3 (t6 + 25h): fresh source, same uid_validity -> vanished-folder hold releases!
        let t8 = Timestamp::from_second(t6.as_second() + 25 * 3600).unwrap();
        {
            let mut src =
                open_mock_source(root, http.clone(), "maya@outlook.com", "sub-del", sleeper);
            let rep = run_sync_with_test_deletions(root, &mut src, t8, &zone).unwrap();
            assert_eq!(
                rep.deleted_in_mailbox, 2,
                "vanished-folder hold must release on sync 3 after >=24h"
            );
        }
        assert!(landed_keys().is_empty());
    }

    #[test]
    fn alias_rename_preserves_display_email_and_all_five_post_rename_surfaces() {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path();
        let t0 = Timestamp::from_second(1_796_900_000).unwrap();
        let zone = TimeZone::UTC;

        let mut st = MockGraphState::standard("old@outlook.com");
        let mut msg = MockGraphMessage::new(
            "IMM-ALIAS-1",
            "F-SENT",
            "old@outlook.com",
            "alex@example.com",
            "Before alias rename",
            "<p>Check the attachment.</p>",
        );
        msg.has_attachments = true;
        msg.attachments.push(MockAttachment {
            id: "ATT-ALIAS".into(),
            odata_type: "#microsoft.graph.fileAttachment".into(),
            name: "contract.pdf".into(),
            content_type: "application/pdf".into(),
            size: 16,
            is_inline: false,
            content_id: None,
            bytes: b"%PDF-1.4 rename!".to_vec(),
            force_body_cap_when_limit_below: None,
        });
        msg.attachments.push(MockAttachment {
            id: "ATT-ALIAS-2".into(),
            odata_type: "#microsoft.graph.fileAttachment".into(),
            name: "appendix.pdf".into(),
            content_type: "application/pdf".into(),
            size: 16,
            is_inline: false,
            content_id: None,
            bytes: b"%PDF-1.4 append!".to_vec(),
            force_body_cap_when_limit_below: None,
        });
        st.messages.push(msg);
        let http = MockGraphHttp::new(st);
        let sleeper = RecordingSleeper::default();

        // Land under old@outlook.com with AttachmentScope::Names.
        let cfg_old =
            ImapConnectionConfig::microsoft_graph("old@outlook.com", "sub-stable-9").unwrap();
        {
            let mut src = open_mock_source(
                root,
                http.clone(),
                "old@outlook.com",
                "sub-stable-9",
                sleeper.clone(),
            );
            sync::connect_and_verify_config(root, &cfg_old, &mut src, t0).unwrap();
            sync::run_header_scan(root, &mut src, t0, &zone, false).unwrap();
            sync::save_choice_with_files(
                root,
                RangePreset::All,
                MessageType::ALL.to_vec(),
                t0,
                &zone,
                Some(AttachmentScope::Names),
                Some(false),
            )
            .unwrap();
            sync::run_sync(root, &mut src, t0, &zone, SyncOptions::default()).unwrap();
        }

        // Assert transcript carries display email in mailbox_reference.account AND /email/account_subject!
        let rec = store::read_landed(root).unwrap().pop().unwrap();
        let seg_dir = root.join("chronicle").join(&rec.segment_rel);
        let lines: Vec<String> = fs::read_to_string(seg_dir.join("conversation_transcript.jsonl"))
            .unwrap()
            .lines()
            .map(str::to_owned)
            .collect();
        let line0: Value = serde_json::from_str(&lines[0]).unwrap();
        assert_eq!(line0["email"]["account_subject"], "sub-stable-9");
        let line1: Value = serde_json::from_str(&lines[1]).unwrap();
        assert_eq!(
            line1["attachments"][0]["mailbox_reference"]["account"],
            "old@outlook.com"
        );
        let pre_rename_att_id = line1["attachments"][0]["attachment_id"]
            .as_str()
            .unwrap()
            .to_owned();
        let pre_rename_att_id_2 = line1["attachments"][1]["attachment_id"]
            .as_str()
            .unwrap()
            .to_owned();

        // Reconnect SAME subject under new@outlook.com!
        http.state.lock().unwrap().account = "new@outlook.com".into();
        let cfg_new =
            ImapConnectionConfig::microsoft_graph("new@outlook.com", "sub-stable-9").unwrap();
        {
            let mut src = open_mock_source(
                root,
                http.clone(),
                "new@outlook.com",
                "sub-stable-9",
                sleeper.clone(),
            );
            sync::connect_and_verify_config(root, &cfg_new, &mut src, t0).unwrap();
        }
        let meta = store::read_account(root).unwrap().unwrap();
        assert_eq!(meta.account, "new@outlook.com");
        assert_eq!(meta.account_subject.as_deref(), Some("sub-stable-9"));
        assert!(meta.owner_aliases.contains(&"old@outlook.com".to_owned()));
        assert!(meta.owner_aliases.contains(&"new@outlook.com".to_owned()));

        // Surface (a): status_snapshot.file_progress matches pre-rename exchange!
        let snap = sync::status_snapshot(root, &zone).unwrap();
        assert_eq!(snap.accounting.in_journal, 1);
        assert!(snap.file_progress.is_some());

        // Surface (b): attachment_sync::preview under new@outlook.com sees both pre-rename attachments!
        let mut choice = store::read_choice(root).unwrap().unwrap();
        choice.attachments = AttachmentScope::Both;
        let decisions = store::read_decisions(root).unwrap();
        let prev = attachment_sync::preview(root, &choice, &decisions).unwrap();
        assert_eq!(prev.sent.files, 2);
        assert_eq!(prev.sent.remaining_files, 2);

        // Surface (d): queue_item on a pre-rename names_only attachment reading ONLY on-disk journal.json + account.json!
        attachment_sync::queue_item(root, &rec.day, &rec.segment, &pre_rename_att_id)
            .expect("queue_item must match pre-rename occurrence_id across alias rename");
        {
            let mut src = open_mock_source(
                root,
                http.clone(),
                "new@outlook.com",
                "sub-stable-9",
                sleeper.clone(),
            );
            sync::run_sync(root, &mut src, t0, &zone, SyncOptions::default()).unwrap();
        }
        assert!(
            segment_items::find_raw_attachment(&seg_dir, &pre_rename_att_id).is_some(),
            "post-rename queue_item must land under unchanged occurrence_id"
        );
        assert!(segment_items::find_raw_attachment(&seg_dir, &pre_rename_att_id_2).is_none());

        // Surface (c): Names -> Both upgrade + enrich() lands remaining pre-rename attachment with UNCHANGED occurrence_id!
        sync::save_choice_with_files(
            root,
            RangePreset::All,
            MessageType::ALL.to_vec(),
            t0,
            &zone,
            Some(AttachmentScope::Both),
            Some(false),
        )
        .unwrap();
        {
            let mut src = open_mock_source(
                root,
                http.clone(),
                "new@outlook.com",
                "sub-stable-9",
                sleeper.clone(),
            );
            let rep = sync::run_sync(root, &mut src, t0, &zone, SyncOptions::default()).unwrap();
            assert_eq!(
                rep.landed_messages, 0,
                "must not duplicate pre-rename exchange"
            );
        }
        assert!(
            segment_items::find_raw_attachment(&seg_dir, &pre_rename_att_id_2).is_some(),
            "post-rename enrich must land under unchanged occurrence_id"
        );

        // Surface (e): delete + restore pre-rename sent message (`forget_deleted_state` using storage_key)!
        http.state.lock().unwrap().messages[0].parent_folder_id = "F-DELETED".into();
        let t1 = Timestamp::from_second(t0.as_second() + 600).unwrap();
        {
            let mut src = open_mock_source(
                root,
                http.clone(),
                "new@outlook.com",
                "sub-stable-9",
                sleeper.clone(),
            );
            let rep = run_sync_with_test_deletions(root, &mut src, t1, &zone).unwrap();
            assert_eq!(rep.deleted_in_mailbox, 1);
        }
        assert!(store::read_landed(root).unwrap().is_empty());

        http.state.lock().unwrap().messages[0].parent_folder_id = "F-SENT".into();
        let t2 = Timestamp::from_second(t1.as_second() + 600).unwrap();
        {
            let mut src = open_mock_source(
                root,
                http.clone(),
                "new@outlook.com",
                "sub-stable-9",
                sleeper,
            );
            let rep = run_sync_with_test_deletions(root, &mut src, t2, &zone).unwrap();
            assert_eq!(rep.landed_messages, 1);
        }
        let rec_restored = store::read_landed(root).unwrap().pop().unwrap();
        let seg_restored = root.join("chronicle").join(&rec_restored.segment_rel);
        assert!(
            segment_items::find_raw_attachment(&seg_restored, &pre_rename_att_id).is_some(),
            "forget_deleted_state must have cleared checked state so restored attachment lands cleanly"
        );
    }

    #[test]
    fn disconnect_keeps_lock_drops_uids_and_wins_against_concurrent_refresh() {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path();
        let now = Timestamp::now();
        let zone = TimeZone::UTC;

        let mut st = MockGraphState::standard("maya@outlook.com");
        st.messages.push(MockGraphMessage::new(
            "IMM-DISC-1",
            "F-SENT",
            "maya@outlook.com",
            "alex@example.com",
            "Stay after disconnect",
            "<p>Keep this mail</p>",
        ));
        let http = MockGraphHttp::new(st);
        let cfg = ImapConnectionConfig::microsoft_graph("maya@outlook.com", "sub-disc").unwrap();
        let custody_store = CustodyMicrosoftTokenStore::new(root);
        custody_store
            .store(&StoredMicrosoftTokens {
                access_token: "ms-access-stale".into(),
                refresh_token: Some("ms-refresh-1".into()),
                expires_at_ms: Some(1),
                account: "maya@outlook.com".into(),
                subject: "sub-disc".into(),
            })
            .unwrap();
        {
            let mut src = MicrosoftGraphSource::with_dependencies(
                http,
                custody_store.clone(),
                root,
                "maya@outlook.com",
                "sub-disc",
                test_client(),
                Arc::new(JwksCache::new()),
                Arc::new(RecordingSleeper::default()),
            )
            .unwrap();
            sync::connect_and_verify_config(root, &cfg, &mut src, now).unwrap();
            sync::run_header_scan(root, &mut src, now, &zone, false).unwrap();
            sync::save_choice_with_files(
                root,
                RangePreset::All,
                MessageType::ALL.to_vec(),
                now,
                &zone,
                Some(AttachmentScope::Names),
                Some(false),
            )
            .unwrap();
            sync::run_sync(root, &mut src, now, &zone, SyncOptions::default()).unwrap();
        }
        assert!(uid_map_path(root).is_file());

        // Simulate an in-flight sync holding sync.lock AND refreshing tokens concurrently with disconnect.
        let lock_path = root.join("config/microsoft-sign-in.json.lock");
        let sync_entered = Arc::new(Barrier::new(2));
        let allow_refresh_finish = Arc::new(Barrier::new(2));

        let root_bg = root.to_path_buf();
        let entered_bg = Arc::clone(&sync_entered);
        let allow_bg = Arc::clone(&allow_refresh_finish);
        let handle = std::thread::spawn(move || {
            let _sync_lock = store::hold_sync_lock(&root_bg).unwrap();
            let store_bg = CustodyMicrosoftTokenStore::new(&root_bg);
            // Force a refresh while holding sync.lock.
            let _ = store_bg.locked_refresh("sub-disc", true, 1000, &mut |cur| {
                entered_bg.wait();
                allow_bg.wait();
                Ok(StoredMicrosoftTokens {
                    access_token: "ms-access-raced".into(),
                    refresh_token: Some("ms-refresh-raced".into()),
                    expires_at_ms: Some(9_999_999_999_000),
                    account: cur.account.clone(),
                    subject: cur.subject.clone(),
                })
            });
        });

        // Wait until the background thread holds sync.lock and is mid-refresh.
        sync_entered.wait();
        let root_disc = root.to_path_buf();
        let disc_handle = std::thread::spawn(move || sync::disconnect(&root_disc, now));
        // Let the background refresh commit and release sync.lock.
        allow_refresh_finish.wait();
        handle.join().unwrap();
        disc_handle.join().unwrap().unwrap();

        // After disconnect returns: zero sign-in tokens or renewal sidecar remain,
        // .lock file was NOT unlinked, microsoft-uids.json went with the mailbox
        // index, and synced exchanges remain intact.
        assert!(
            matches!(
                custody::load(root, MICROSOFT_SIGN_IN_REL).unwrap(),
                Loaded::Absent
            ),
            "disconnect must leave zero microsoft-sign-in.json after concurrent refresh"
        );
        assert!(matches!(
            custody::load(root, MICROSOFT_SIGN_IN_RENEWAL_REL).unwrap(),
            Loaded::Absent
        ));
        {
            assert!(
                lock_path.exists(),
                "disconnect must never unlink microsoft-sign-in.json.lock"
            );
        }
        assert!(!uid_map_path(root).exists());
        assert!(!store::header_cache_path(root).exists());
        assert_eq!(store::read_landed(root).unwrap().len(), 1);
    }

    #[test]
    fn outlook_reconnect_after_disconnect_scans_again_and_keeps_every_landed_exchange_once() {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path();
        let now = Timestamp::now();
        let zone = TimeZone::UTC;

        let mut st = MockGraphState::standard("maya@outlook.com");
        let mut parent = MockGraphMessage::new(
            "IMM-PARENT",
            "F-INBOX",
            "alex@example.com",
            "maya@outlook.com",
            "Project kick-off",
            "<p>Shall we start Monday?</p>",
        );
        parent.sent_iso = "2026-12-10T10:00:00Z".into();
        st.messages.push(parent);
        let mut reply = MockGraphMessage::new(
            "IMM-REPLY",
            "F-SENT",
            "maya@outlook.com",
            "alex@example.com",
            "Re: Project kick-off",
            "<p>Monday works.</p>",
        );
        reply.sent_iso = "2026-12-10T10:15:00Z".into();
        reply.ext_in_reply_to_0x1042 = Some("<IMM-PARENT@outlook.test>".into());
        st.messages.push(reply);
        let mut note = MockGraphMessage::new(
            "IMM-NOTE",
            "F-SENT",
            "maya@outlook.com",
            "sam@example.com",
            "Lunch",
            "<p>Noon at the usual place.</p>",
        );
        note.sent_iso = "2026-12-11T09:00:00Z".into();
        st.messages.push(note);
        let http = MockGraphHttp::new(st);
        let cfg = ImapConnectionConfig::microsoft_graph("maya@outlook.com", "sub-rc").unwrap();
        let source = || {
            open_mock_source(
                root,
                http.clone(),
                "maya@outlook.com",
                "sub-rc",
                RecordingSleeper::default(),
            )
        };

        let mut src = source();
        sync::connect_and_verify_config(root, &cfg, &mut src, now).unwrap();
        sync::run_header_scan(root, &mut src, now, &zone, false).unwrap();
        sync::save_choice(
            root,
            RangePreset::All,
            MessageType::ALL.to_vec(),
            now,
            &zone,
        )
        .unwrap();
        let first = sync::run_sync(root, &mut src, now, &zone, SyncOptions::default()).unwrap();
        assert_eq!(first.landed_messages, 2);
        let landed = store::read_landed(root).unwrap();
        let transcripts: Vec<Vec<u8>> = landed
            .iter()
            .map(|r| {
                fs::read(
                    root.join("chronicle")
                        .join(&r.segment_rel)
                        .join("conversation_transcript.jsonl"),
                )
                .unwrap()
            })
            .collect();
        assert!(uid_map_path(root).is_file());
        drop(src);

        sync::disconnect(root, now).unwrap();
        assert!(!uid_map_path(root).exists());
        assert!(!store::header_cache_path(root).exists());
        let landed_keys = store::landed_key_set(&landed);
        let kept = store::read_decisions(root).unwrap();
        assert!(kept.iter().all(|d| landed_keys.contains(&d.key)));
        assert!(store::read_choice(root).unwrap().is_none());
        assert_eq!(store::read_landed(root).unwrap(), landed);
        let off = sync::status_snapshot(root, &zone).unwrap();
        assert_eq!(off.phase, "disconnected");
        assert_eq!(off.accounting.in_journal, 2);

        // Reconnect: a fresh scan, a fresh choice, and two syncs. Nothing comes
        // in twice and nothing already in the journal changes.
        let mut src = source();
        sync::connect_and_verify_config(root, &cfg, &mut src, now).unwrap();
        assert!(!store::read_state(root).unwrap().scan_complete);
        let scan = sync::run_header_scan(root, &mut src, now, &zone, false).unwrap();
        assert!(scan.complete);
        // The mock keeps its sign-in in memory, so read the stored phase
        // rather than a status that also checks the sign-in on disk.
        assert_eq!(store::read_state(root).unwrap().phase, "awaiting_choice");
        sync::save_choice(
            root,
            RangePreset::All,
            MessageType::ALL.to_vec(),
            now,
            &zone,
        )
        .unwrap();
        for hours in [0, 2] {
            let at = Timestamp::from_millisecond(now.as_millisecond() + hours * 3_600_000).unwrap();
            let again = run_sync_with_test_deletions(root, &mut src, at, &zone).unwrap();
            assert_eq!(again.landed_messages, 0);
            assert_eq!(again.deleted_in_mailbox, 0);
        }
        assert_eq!(store::read_landed(root).unwrap(), landed);
        let live = store::live_landed_map(root, &landed);
        assert!(live.values().all(|v| *v));
        for (rec, before) in landed.iter().zip(&transcripts) {
            let now_bytes = fs::read(
                root.join("chronicle")
                    .join(&rec.segment_rel)
                    .join("conversation_transcript.jsonl"),
            )
            .unwrap();
            assert_eq!(&now_bytes, before, "{} changed after reconnect", rec.key);
        }
    }

    #[test]
    fn discovery_personal_vs_work_split_and_offer_off_compatibility() {
        struct FakeDns {
            mx: Vec<MxRecord>,
            http: MockGraphHttp,
        }
        impl DiscoveryNet for FakeDns {
            fn lookup_mx(&self, _domain: &str) -> Vec<MxRecord> {
                self.mx.clone()
            }
            fn lookup_srv(&self, _qname: &str) -> SrvLookupOutcome {
                SrvLookupOutcome::Empty
            }
            fn lookup_txt(&self, _qname: &str) -> Vec<String> {
                Vec::new()
            }
            fn http(&self) -> &dyn OAuthHttpClient {
                &self.http
            }
        }
        let dummy_http = MockGraphHttp::new(MockGraphState::default());

        // Offer OFF: personal and M365 MX both return legacy `kind: Microsoft` + `microsoft_oauth_required`.
        let off_personal = discover_email_with_options("maya@outlook.com", false).unwrap();
        assert_eq!(off_personal.kind, DiscoveryKind::Microsoft);
        assert_eq!(off_personal.provider_name, "Microsoft Outlook");
        assert_eq!(
            off_personal.unsupported_reason.as_deref(),
            Some("microsoft_oauth_required")
        );

        let m365_net = FakeDns {
            mx: vec![MxRecord {
                preference: 10,
                exchange: "corp-example.mail.protection.outlook.com".into(),
            }],
            http: dummy_http.clone(),
        };
        let off_work =
            discover_email_with_net_and_options("maya@corp.example", &m365_net, false).unwrap();
        assert_eq!(off_work.kind, DiscoveryKind::Microsoft);
        assert_eq!(off_work.provider_name, "Microsoft 365");
        assert_eq!(
            off_work.unsupported_reason.as_deref(),
            Some("microsoft_oauth_required")
        );

        // Offer ON: consumer domains -> MicrosoftPersonal (unsupported_reason: None).
        for addr in [
            "a@outlook.com",
            "b@hotmail.com",
            "c@live.com",
            "d@msn.com",
            "e@windowslive.com",
            "f@outlook.co.uk",
        ] {
            let on = discover_email_with_options(addr, true).unwrap();
            assert_eq!(on.kind, DiscoveryKind::MicrosoftPersonal, "for {addr}");
            assert_eq!(on.unsupported_reason, None, "for {addr}");
        }

        // Offer ON: M365 MX -> MicrosoftWork (microsoft_work_unsupported).
        let on_work =
            discover_email_with_net_and_options("maya@corp.example", &m365_net, true).unwrap();
        assert_eq!(on_work.kind, DiscoveryKind::MicrosoftWork);
        assert_eq!(
            on_work.unsupported_reason.as_deref(),
            Some("microsoft_work_unsupported")
        );

        // Vanity domain `live.agency` must NOT false-match MicrosoftPersonal.
        let empty_net = FakeDns {
            mx: Vec::new(),
            http: dummy_http,
        };
        let vanity =
            discover_email_with_net_and_options("alice@live.agency", &empty_net, true).unwrap();
        assert_ne!(vanity.kind, DiscoveryKind::MicrosoftPersonal);
        assert_ne!(vanity.kind, DiscoveryKind::Microsoft);
    }

    #[test]
    fn probe_mailbox_resolves_address_under_mail_read_only_without_me_or_email_claim() {
        // Guard checks on the new headers-only sentitems probe route.
        assert_eq!(
            classify_request(
                "GET",
                "https://graph.microsoft.com/v1.0/me/mailFolders/sentitems/messages?$top=5&$select=from,sender",
                true
            )
            .unwrap(),
            "GET mailFolders.sentitems.messages"
        );
        assert!(
            classify_request(
                "GET",
                "https://graph.microsoft.com/v1.0/me/mailFolders/sentitems/messages?$select=body",
                false
            )
            .is_err()
        );
        assert!(
            classify_request(
                "GET",
                "https://graph.microsoft.com/v1.0/me/mailFolders/sentitems/messages",
                false
            )
            .is_err()
        );
        assert!(
            classify_request(
                "GET",
                "https://graph.microsoft.com/v1.0/me/mailFolders/inbox/messages?$select=from,sender",
                false
            )
            .is_err()
        );

        struct QueueHttp(Mutex<Vec<HttpResponse>>);
        impl OAuthHttpClient for QueueHttp {
            fn send(
                &self,
                _req: &HttpRequest,
            ) -> std::result::Result<HttpResponse, SsrfFetchError> {
                Ok(self.0.lock().unwrap().remove(0))
            }
        }
        let resp = |status: u16, body: Value| HttpResponse {
            status,
            headers: Vec::new(),
            body: body.to_string().into_bytes(),
        };

        // 1. Live Mail.Read + openid shape: /me returns 403, ID token has no email claim,
        //    sentitems has shadow @odata.context, sentitems/messages lists shadow then real alias.
        let http = QueueHttp(Mutex::new(vec![
            resp(403, json!({"error": {"code": "UnknownError"}})),
            resp(
                200,
                json!({
                    "@odata.context": "https://graph.microsoft.com/v1.0/$metadata#users('outlook_FF0582EF67273CD7%40outlook.com')/mailFolders(id,displayName,totalItemCount)/$entity",
                    "id": "sent-id",
                    "displayName": "Sent Items",
                    "totalItemCount": 2
                }),
            ),
            resp(
                200,
                json!({
                    "value": [
                        {"from": {"emailAddress": {"address": "outlook_FF0582EF67273CD7@outlook.com"}}},
                        {"from": {"emailAddress": {"address": "Real.Alias@Outlook.com"}}}
                    ]
                }),
            ),
        ]));
        let probed = probe_mailbox_in_memory(&http, "at-live", None).unwrap();
        assert_eq!(probed.account, "real.alias@outlook.com");
        assert!(http.0.lock().unwrap().is_empty());

        // 2. Brand-new empty mailbox (0 sent messages) with plus-addressed @odata.context
        //    preserves literal `+` (never form-decoded to space).
        let http_empty = QueueHttp(Mutex::new(vec![
            resp(403, json!({"error": {"code": "UnknownError"}})),
            resp(
                200,
                json!({
                    "@odata.context": "https://graph.microsoft.com/v1.0/$metadata#users('alice+tag%40outlook.com')/mailFolders/$entity",
                    "id": "sent-id",
                    "totalItemCount": 0
                }),
            ),
            resp(200, json!({"value": []})),
        ]));
        let probed_empty = probe_mailbox_in_memory(&http_empty, "at-empty", None).unwrap();
        assert_eq!(probed_empty.account, "alice+tag@outlook.com");

        // 2b. Shadow sent_sender never overrides a real non-shadow @odata.context address.
        let http_shadow_vs_real = QueueHttp(Mutex::new(vec![
            resp(403, json!({"error": {"code": "UnknownError"}})),
            resp(
                200,
                json!({
                    "@odata.context": "https://graph.microsoft.com/v1.0/$metadata#users('real.primary%40outlook.com')/mailFolders/$entity",
                    "id": "sent-id",
                    "totalItemCount": 1
                }),
            ),
            resp(
                200,
                json!({
                    "value": [
                        {"from": {"emailAddress": {"address": "outlook_FF0582EF67273CD7@outlook.com"}}}
                    ]
                }),
            ),
        ]));
        let probed_real = probe_mailbox_in_memory(&http_shadow_vs_real, "at-sr", None).unwrap();
        assert_eq!(probed_real.account, "real.primary@outlook.com");

        // 2c. Non-200 or bodyPreview leak on sentitems/messages fails closed instead of falling back.
        let http_503 = QueueHttp(Mutex::new(vec![
            resp(403, json!({"error": {"code": "UnknownError"}})),
            resp(
                200,
                json!({
                    "@odata.context": "https://graph.microsoft.com/v1.0/$metadata#users('outlook_FF0582EF67273CD7%40outlook.com')/mailFolders/$entity",
                    "id": "sent-id",
                    "totalItemCount": 1
                }),
            ),
            resp(503, json!({"error": {"code": "ServiceUnavailable"}})),
        ]));
        assert!(matches!(
            probe_mailbox_in_memory(&http_503, "at-503", None),
            Err(MicrosoftProbeError::Failed(msg)) if msg.contains("HTTP 503")
        ));

        let http_leaked_body = QueueHttp(Mutex::new(vec![
            resp(403, json!({"error": {"code": "UnknownError"}})),
            resp(
                200,
                json!({
                    "@odata.context": "https://graph.microsoft.com/v1.0/$metadata#users('maya%40outlook.com')/mailFolders/$entity",
                    "id": "sent-id",
                    "totalItemCount": 1
                }),
            ),
            resp(
                200,
                json!({
                    "value": [
                        {
                            "from": {"emailAddress": {"address": "maya@outlook.com"}},
                            "bodyPreview": "must be refused"
                        }
                    ]
                }),
            ),
        ]));
        assert!(matches!(
            probe_mailbox_in_memory(&http_leaked_body, "at-leak", None),
            Err(MicrosoftProbeError::Failed(_))
        ));

        // 3. Verified reconnect with empty Sent Items and shadow @odata.context preserves known alias.
        let http_recon = QueueHttp(Mutex::new(vec![
            resp(403, json!({"error": {"code": "UnknownError"}})),
            resp(
                200,
                json!({
                    "@odata.context": "https://graph.microsoft.com/v1.0/$metadata#users('outlook_FF0582EF67273CD7%40outlook.com')/mailFolders/$entity",
                    "id": "sent-id",
                    "totalItemCount": 0
                }),
            ),
            resp(200, json!({"value": []})),
        ]));
        let probed_recon = probe_mailbox_in_memory_with_reconnect_hint(
            &http_recon,
            "at-recon",
            None,
            Some("real.alias@outlook.com"),
        )
        .unwrap();
        assert_eq!(probed_recon.account, "real.alias@outlook.com");

        // 4. No mailbox on /me 403 + openid-only returns NoMailbox { actual_account: None } without extra calls.
        let http_nomail = QueueHttp(Mutex::new(vec![
            resp(403, json!({"error": {"code": "UnknownError"}})),
            resp(
                404,
                json!({"error": {"code": "MailboxNotEnabledForRESTAPI"}}),
            ),
        ]));
        assert!(matches!(
            probe_mailbox_in_memory(&http_nomail, "at-nomail", None),
            Err(MicrosoftProbeError::NoMailbox {
                actual_account: None
            })
        ));
        assert!(http_nomail.0.lock().unwrap().is_empty());
    }

    #[test]
    #[ignore = "live Microsoft Graph synthetic pilot; requires SOLSTONE_MICROSOFT_CLIENT_FILE"]
    fn microsoft_live_pilot_harness() {
        let client_file = std::env::var("SOLSTONE_MICROSOFT_CLIENT_FILE")
            .expect("set SOLSTONE_MICROSOFT_CLIENT_FILE to JSON {client_id, access_token, refresh_token, account, subject}");
        let raw = fs::read_to_string(&client_file).expect("read pilot fixture file");
        let v: Value = serde_json::from_str(&raw).expect("parse pilot fixture JSON");
        let client = MicrosoftClient {
            id: v["client_id"].as_str().unwrap().to_owned(),
        };
        let account = v["account"].as_str().unwrap();
        let subject = v["subject"].as_str().unwrap();
        let tokens = StoredMicrosoftTokens {
            access_token: v["access_token"].as_str().unwrap().to_owned(),
            refresh_token: v["refresh_token"].as_str().map(str::to_owned),
            expires_at_ms: v["expires_at_ms"].as_i64(),
            account: account.to_owned(),
            subject: subject.to_owned(),
        };
        let tmp = TempDir::new().unwrap();
        let http = SsrfHttpsClient::new();
        let probed = probe_mailbox_in_memory(&http, &tokens.access_token, Some(account))
            .expect("live probe_mailbox_in_memory");
        assert!(probed.account.eq_ignore_ascii_case(account));
        let mut src = MicrosoftGraphSource::with_dependencies(
            http,
            MemoryMicrosoftTokenStore::new(Some(tokens)),
            tmp.path(),
            account,
            subject,
            client,
            shared_jwks_cache(),
            Arc::new(ThreadRetrySleeper),
        )
        .expect("open live MicrosoftGraphSource");
        let cfg = ImapConnectionConfig::microsoft_graph(account, subject).unwrap();
        let now = Timestamp::now();
        let zone = TimeZone::UTC;
        sync::connect_and_verify_config(tmp.path(), &cfg, &mut src, now).unwrap();
        let scan = sync::run_header_scan(tmp.path(), &mut src, now, &zone, false).unwrap();
        assert_eq!(scan.wire.body_section_requests, 0);
        println!(
            "LIVE PILOT SCAN OK: checked={} audit={:?}",
            scan.checked, scan.wire
        );
    }
}

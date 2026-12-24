// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Read-only Gmail API source.
//!
//! Implements [`ImapSource`] so scan, selection, attachments, and mailbox
//! deletion stay on the shared path. The only Google scope is `gmail.readonly`.
//! The account address comes from the Gmail profile call. Tokens go through
//! [`GmailTokenStore`]; the journal keeps them in the sign-in custody store
//! ([`CustodyGmailTokenStore`]), never in `journal.json`.
//!
//! Before the owner chooses what comes in, the scan reads header fields and
//! the MIME structure only: each message is read with `format=full` limited by
//! a `fields` mask that leaves out every part's body data, the Gmail API's
//! counterpart of IMAP's `BODYSTRUCTURE`. Message bodies and attachments are
//! read (`format=raw`) only by sync, for chosen messages.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use jiff::Timestamp;
#[cfg(test)]
use mail_parser::MimeHeaders;
use mail_parser::{Message, MessageParser, PartType};
use serde::{Deserialize, Serialize};
use serde_json::Value;
#[cfg(test)]
use serde_json::json;
use solstone_core_journal_io::atomic::{AtomicWriteOptions, atomic_replace};
use solstone_core_oauth::callback::{
    CallbackOutcome, CallbackPolicy, LoopbackBindSpec, LoopbackHost, receive_loopback_callback,
};
use solstone_core_oauth::ssrf::{
    HttpRequest, HttpResponse, OAuthHttpClient, SsrfFetchError, SsrfHttpsClient,
};
use solstone_core_oauth::{
    code_challenge_s256, current_target_os, encode_form, execute_browser_invocation,
    extract_oauth_error_code, plan_browser, random_token,
};

use crate::cache::HeaderCache;
use crate::error::{EmailError, Result};
use crate::folders::FolderRole;
use crate::headers;
use crate::imap::{ImapSource, MailboxInfo, RemoteMessageStatus, TrackedMessage, WireAudit};
use crate::model::{Header, Location, Part};
use crate::sign_in::GMAIL_SIGN_IN_REL;
use crate::store::{self, ImapConnectionConfig};

pub const GMAIL_READONLY_SCOPE: &str = "https://www.googleapis.com/auth/gmail.readonly";
pub const AUTH_URL: &str = "https://accounts.google.com/o/oauth2/v2/auth";
pub const TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
pub const REVOKE_URL: &str = "https://oauth2.googleapis.com/revoke";
pub const GMAIL_API_ORIGIN: &str = "https://gmail.googleapis.com";
pub const ALL_MAIL_NAME: &str = "[Gmail]/All Mail";

const LIST_PAGE: u32 = 100;
const EXPIRY_SKEW_MS: i64 = 60_000;
/// Reply limit for one message. Raw mail arrives as base64, so this is 54 MiB of it.
const MESSAGE_MAX_BYTES: usize = 72 * 1024 * 1024;
const RAW_MESSAGE_TIMEOUT: Duration = Duration::from_secs(120);
/// Raw mail kept between reads of the same message's parts.
const RAW_CACHE_MAX_BYTES: usize = 64 * 1024 * 1024;

/// Desktop OAuth client. The id is a build input. The secret is sent only when present.
#[derive(Clone)]
pub struct GoogleClient {
    pub id: String,
    pub secret: Option<String>,
}

/// Tokens held by a [`GmailTokenStore`]. Never written into `journal.json`.
pub struct StoredGmailTokens {
    pub access_token: String,
    pub refresh_token: Option<String>,
    pub expires_at_ms: Option<i64>,
    pub account: String,
}

impl std::fmt::Debug for StoredGmailTokens {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StoredGmailTokens")
            .field("account", &self.account)
            .field("has_access", &(!self.access_token.is_empty()))
            .field("has_refresh", &self.refresh_token.is_some())
            .field("expires_at_ms", &self.expires_at_ms)
            .finish()
    }
}

impl StoredGmailTokens {
    /// Withdraw the account's grant for this project, including other journals.
    pub fn withdraw(&self, http: &(impl OAuthHttpClient + ?Sized)) {
        withdraw(http, self.refresh_token.as_deref(), &self.access_token);
    }
}

fn withdraw(http: &(impl OAuthHttpClient + ?Sized), refresh: Option<&str>, access: &str) {
    let token = refresh.filter(|s| !s.is_empty()).unwrap_or(access);
    if token.is_empty() {
        return;
    }
    let fields = BTreeMap::from([("token".to_owned(), token.to_owned())]);
    let request = HttpRequest::post(
        REVOKE_URL,
        "application/x-www-form-urlencoded",
        encode_form(&fields).into_bytes(),
    )
    .with_timeout(Duration::from_secs(5));
    match send_allowed(http, &mut WireAudit::default(), request) {
        Ok(response) if response.status == 200 => {}
        Ok(response) => log::warn!(
            "Google did not confirm withdrawal (HTTP {})",
            response.status
        ),
        Err(_) => log::warn!("could not confirm withdrawal of Google mail access"),
    }
}

/// Where a Gmail sign-in is kept.
pub trait GmailTokenStore: Send {
    /// `Ok(None)` when no sign-in is held.
    fn load(&self) -> Result<Option<StoredGmailTokens>>;
    fn store(&self, tokens: &StoredGmailTokens) -> Result<()>;
    fn clear(&self) -> Result<()>;
}

/// On-disk (sealed) or in-memory form of the Gmail sign-in.
#[derive(Serialize, Deserialize)]
struct GmailSignInDoc {
    version: u32,
    account: String,
    access_token: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    refresh_token: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    expires_at_ms: Option<i64>,
}

/// The journal's Gmail sign-in, kept by the sign-in custody store at
/// `config/gmail-sign-in.json`: sealed under the journal's key, or held in
/// the running journal's memory on a computer with no key store.
#[derive(Clone, Debug)]
pub struct CustodyGmailTokenStore {
    root: PathBuf,
}

impl CustodyGmailTokenStore {
    #[must_use]
    pub fn new(root: &Path) -> Self {
        Self {
            root: root.to_path_buf(),
        }
    }
}

/// Forget the local sign-in even if Google is offline or the key is gone.
pub(crate) fn sign_out(root: &Path, http: &dyn OAuthHttpClient) -> Result<()> {
    let store = CustodyGmailTokenStore::new(root);
    let previous = store.load();
    let cleared = store.clear();
    match previous {
        Ok(Some(tokens)) => tokens.withdraw(http),
        Ok(None) | Err(EmailError::GmailSignInNeeded) => {}
        Err(_) => log::warn!("could not open the Google mail sign-in for withdrawal"),
    }
    cleared
}

impl GmailTokenStore for CustodyGmailTokenStore {
    fn load(&self) -> Result<Option<StoredGmailTokens>> {
        use solstone_core_sign_in_custody::Loaded;
        let loaded = solstone_core_sign_in_custody::load(&self.root, GMAIL_SIGN_IN_REL)
            .map_err(|err| EmailError::Storage(err.to_string()))?;
        match loaded {
            Loaded::Present(bytes) => {
                let doc: GmailSignInDoc =
                    serde_json::from_slice(&bytes).map_err(|_| EmailError::GmailSignInNeeded)?;
                Ok(Some(StoredGmailTokens {
                    access_token: doc.access_token,
                    refresh_token: doc.refresh_token,
                    expires_at_ms: doc.expires_at_ms,
                    account: doc.account,
                }))
            }
            Loaded::Absent => Ok(None),
            Loaded::Unopenable => Err(EmailError::GmailSignInNeeded),
            Loaded::Unavailable => Err(EmailError::SignInStoreUnavailable),
        }
    }

    fn store(&self, tokens: &StoredGmailTokens) -> Result<()> {
        let doc = GmailSignInDoc {
            version: 1,
            account: tokens.account.clone(),
            access_token: tokens.access_token.clone(),
            refresh_token: tokens.refresh_token.clone(),
            expires_at_ms: tokens.expires_at_ms,
        };
        let bytes =
            serde_json::to_vec_pretty(&doc).map_err(|err| EmailError::Storage(err.to_string()))?;
        solstone_core_sign_in_custody::store(&self.root, GMAIL_SIGN_IN_REL, &bytes)
            .map_err(|err| EmailError::Storage(err.to_string()))
    }

    fn clear(&self) -> Result<()> {
        crate::sign_in::remove_gmail(&self.root)
    }
}

/// In-memory store for tests and the read harness. Nothing is written to disk.
#[derive(Clone, Default)]
pub struct MemoryGmailTokenStore {
    inner: Arc<Mutex<Option<StoredGmailTokens>>>,
}

impl MemoryGmailTokenStore {
    #[must_use]
    pub fn new(tokens: Option<StoredGmailTokens>) -> Self {
        Self {
            inner: Arc::new(Mutex::new(tokens)),
        }
    }
}

impl GmailTokenStore for MemoryGmailTokenStore {
    fn load(&self) -> Result<Option<StoredGmailTokens>> {
        Ok(self.inner.lock().unwrap_or_else(|e| e.into_inner()).clone())
    }

    fn store(&self, tokens: &StoredGmailTokens) -> Result<()> {
        *self.inner.lock().unwrap_or_else(|e| e.into_inner()) = Some(StoredGmailTokens {
            access_token: tokens.access_token.clone(),
            refresh_token: tokens.refresh_token.clone(),
            expires_at_ms: tokens.expires_at_ms,
            account: tokens.account.clone(),
        });
        Ok(())
    }

    fn clear(&self) -> Result<()> {
        *self.inner.lock().unwrap_or_else(|e| e.into_inner()) = None;
        Ok(())
    }
}

impl Clone for StoredGmailTokens {
    fn clone(&self) -> Self {
        Self {
            access_token: self.access_token.clone(),
            refresh_token: self.refresh_token.clone(),
            expires_at_ms: self.expires_at_ms,
            account: self.account.clone(),
        }
    }
}

/// `true` only when a client id is present and the offer switch is on.
#[must_use]
pub fn sign_in_offered(client_id: Option<&str>, offered_switch: bool) -> bool {
    offered_switch && client_id.is_some_and(|id| !id.is_empty())
}

#[must_use]
pub fn compiled_client_id() -> Option<&'static str> {
    option_env!("SOLSTONE_GMAIL_CLIENT_ID").filter(|id| !id.is_empty())
}

#[must_use]
pub fn compiled_client_secret() -> Option<&'static str> {
    option_env!("SOLSTONE_GMAIL_CLIENT_SECRET").filter(|secret| !secret.is_empty())
}

#[must_use]
pub fn compiled_sign_in_offered() -> bool {
    sign_in_offered(
        compiled_client_id(),
        option_env!("SOLSTONE_GMAIL_SIGN_IN_OFFERED") == Some("1"),
    )
}

#[must_use]
pub fn compiled_google_client() -> Option<GoogleClient> {
    Some(GoogleClient {
        id: compiled_client_id()?.to_owned(),
        secret: compiled_client_secret().map(str::to_owned),
    })
}

/// Build the Google authorization URL. The scope list is `gmail.readonly` alone.
/// `login_hint` names the Google account the owner is expected to choose.
#[must_use]
pub fn authorization_url(
    client_id: &str,
    redirect_uri: &str,
    state: &str,
    code_challenge: &str,
    login_hint: Option<&str>,
) -> String {
    let mut query = BTreeMap::new();
    if let Some(hint) = login_hint.map(str::trim).filter(|hint| !hint.is_empty()) {
        query.insert("login_hint".to_owned(), hint.to_owned());
    }
    query.insert("access_type".to_owned(), "offline".to_owned());
    query.insert("client_id".to_owned(), client_id.to_owned());
    query.insert("code_challenge".to_owned(), code_challenge.to_owned());
    query.insert("code_challenge_method".to_owned(), "S256".to_owned());
    query.insert("include_granted_scopes".to_owned(), "false".to_owned());
    query.insert("prompt".to_owned(), "consent".to_owned());
    query.insert("redirect_uri".to_owned(), redirect_uri.to_owned());
    query.insert("response_type".to_owned(), "code".to_owned());
    query.insert("scope".to_owned(), GMAIL_READONLY_SCOPE.to_owned());
    query.insert("state".to_owned(), state.to_owned());
    format!("{AUTH_URL}?{}", encode_form(&query))
}

/// Token request. `client_secret` is included only when `secret` is `Some`.
#[must_use]
pub fn token_exchange_request(
    client: &GoogleClient,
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
    if let Some(secret) = &client.secret {
        fields.insert("client_secret".to_owned(), secret.clone());
    }
    HttpRequest::post(
        TOKEN_URL,
        "application/x-www-form-urlencoded",
        encode_form(&fields).into_bytes(),
    )
}

#[must_use]
pub fn token_refresh_request(client: &GoogleClient, refresh_token: &str) -> HttpRequest {
    let mut fields = BTreeMap::new();
    fields.insert("client_id".to_owned(), client.id.clone());
    fields.insert("grant_type".to_owned(), "refresh_token".to_owned());
    fields.insert("refresh_token".to_owned(), refresh_token.to_owned());
    if let Some(secret) = &client.secret {
        fields.insert("client_secret".to_owned(), secret.clone());
    }
    HttpRequest::post(
        TOKEN_URL,
        "application/x-www-form-urlencoded",
        encode_form(&fields).into_bytes(),
    )
}

/// Partial-response depth of the MIME structure read during the scan.
const STRUCTURE_DEPTH: usize = 8;

fn structure_part_fields(depth: usize) -> String {
    let own = "partId,mimeType,filename,headers,body(size,attachmentId)";
    if depth == 0 {
        own.to_owned()
    } else {
        format!("{own},parts({})", structure_part_fields(depth - 1))
    }
}

/// The `fields` mask of a structure read: labels, dates, size, and every
/// part's headers and sizes, never a part's body data.
#[must_use]
pub fn structure_fields() -> &'static str {
    static FIELDS: OnceLock<String> = OnceLock::new();
    FIELDS.get_or_init(|| {
        format!(
            "id,threadId,labelIds,internalDate,sizeEstimate,payload({})",
            structure_part_fields(STRUCTURE_DEPTH)
        )
    })
}

fn structure_fields_query() -> &'static str {
    static ENCODED: OnceLock<String> = OnceLock::new();
    ENCODED.get_or_init(|| solstone_core_oauth::percent_encode(structure_fields()))
}

fn query_param<'a>(query: &'a str, name: &str) -> Option<&'a str> {
    query.split('&').find_map(|pair| {
        pair.split_once('=')
            .filter(|(key, _)| *key == name)
            .map(|(_, value)| value)
    })
}

/// Whether a classified request reads message bodies or attachments.
#[must_use]
pub fn reads_bodies(verb: &str) -> bool {
    matches!(verb, "GET messages.get" | "GET attachments.get")
}

/// Classify one outbound request. Anything outside the read-only allowlist is refused.
///
/// A message read is `GET messages.get` (the raw message, bodies included),
/// `GET messages.structure` (header fields and MIME structure under
/// [`structure_fields`]) or `GET messages.labels` (labels only). A full read
/// without the structure mask is refused, so no other request carries bodies.
pub fn classify_request(method: &str, url: &str) -> Result<&'static str> {
    let (url_main, query) = url.split_once('?').unwrap_or((url, ""));
    if url_main.contains("solstone.app") || url.contains("access_token=") {
        return Err(EmailError::ReadOnlyGuard("refused request host".into()));
    }
    let method = method.to_ascii_uppercase();
    if method == "POST" && url == REVOKE_URL {
        return Ok("POST revoke");
    }
    if method == "POST" && url_main == TOKEN_URL {
        return Ok("POST token");
    }
    if method != "GET" {
        return Err(EmailError::ReadOnlyGuard("refused method".into()));
    }
    let Some(path) = url_main.strip_prefix("https://gmail.googleapis.com/gmail/v1/users/me") else {
        return Err(EmailError::ReadOnlyGuard("refused request host".into()));
    };
    let path = path.trim_start_matches('/');
    let segments: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
    for segment in &segments {
        if matches!(
            segment.to_ascii_lowercase().as_str(),
            "send"
                | "modify"
                | "trash"
                | "delete"
                | "import"
                | "insert"
                | "batchdelete"
                | "batchmodify"
                | "untrash"
        ) {
            return Err(EmailError::ReadOnlyGuard(
                "refused mutating gmail method".into(),
            ));
        }
    }
    let verb = match segments.as_slice() {
        ["profile"] => "GET profile",
        ["messages"] => "GET messages.list",
        ["messages", _id] => match query_param(query, "format") {
            None | Some("raw") => "GET messages.get",
            Some("minimal") => "GET messages.labels",
            Some("full") if query_param(query, "fields") == Some(structure_fields_query()) => {
                "GET messages.structure"
            }
            Some(_) => {
                return Err(EmailError::ReadOnlyGuard(
                    "refused a message read outside its header fields".into(),
                ));
            }
        },
        ["messages", _id, "attachments", _att] => "GET attachments.get",
        ["labels"] => "GET labels.list",
        ["labels", _id] => "GET labels.get",
        ["history"] => "GET history.list",
        _ => {
            return Err(EmailError::ReadOnlyGuard("refused gmail path".into()));
        }
    };
    Ok(verb)
}

/// Whether a granted scope list is exactly `gmail.readonly`.
#[must_use]
pub fn is_view_only_scope(scope: &str) -> bool {
    let scopes: Vec<&str> = scope.split_whitespace().filter(|s| !s.is_empty()).collect();
    scopes.len() == 1 && scopes[0] == GMAIL_READONLY_SCOPE
}

/// Loopback sign-in. The journal exchanges the code itself. Nothing is kept if `store` refuses.
pub fn sign_in_loopback<H: OAuthHttpClient, S: GmailTokenStore>(
    http: &H,
    store: &S,
    client: &GoogleClient,
    open_browser: bool,
    timeout: Duration,
) -> Result<String> {
    let verifier =
        random_token(32).map_err(|_| EmailError::Unreachable("could not start sign-in".into()))?;
    let state =
        random_token(16).map_err(|_| EmailError::Unreachable("could not start sign-in".into()))?;
    let challenge = code_challenge_s256(&verifier);
    let listener = LoopbackBindSpec::ephemeral(LoopbackHost::Ipv4Loopback, "/callback");
    let bound = solstone_core_oauth::callback::LoopbackListener::bind(&listener)
        .map_err(|err| EmailError::Unreachable(err.to_string()))?;
    let redirect = bound.redirect_uri();
    let url = authorization_url(&client.id, redirect, &state, &challenge, None);
    if open_browser {
        let plan = plan_browser(current_target_os(), &url)
            .map_err(|_| EmailError::Unreachable("could not open the browser".into()))?;
        execute_browser_invocation(&plan)
            .map_err(|_| EmailError::Unreachable("could not open the browser".into()))?;
    }
    let policy = CallbackPolicy::new(state, redirect);
    let cancel = AtomicBool::new(false);
    let delivery = receive_loopback_callback(&bound, &policy, timeout, &cancel)
        .map_err(|err| EmailError::Unreachable(err.to_string()))?;
    let code = match delivery.outcome {
        CallbackOutcome::Accepted(callback) => callback.code,
        CallbackOutcome::ProviderError { .. } => {
            return Err(EmailError::InvalidInput(
                "google did not grant access".into(),
            ));
        }
        CallbackOutcome::InvalidForAttempt(_) | CallbackOutcome::Ignored(_) => {
            return Err(EmailError::InvalidInput(
                "google did not grant access".into(),
            ));
        }
    };
    complete_loopback(http, store, client, redirect, &code, &verifier)
}

fn complete_loopback(
    http: &impl OAuthHttpClient,
    store: &impl GmailTokenStore,
    client: &GoogleClient,
    redirect: &str,
    code: &str,
    verifier: &str,
) -> Result<String> {
    let mut checked = exchange_code(
        http,
        client,
        redirect,
        code,
        verifier,
        |account, refresh, access| {
            withdraw_unused(http, store, account, refresh, access);
        },
    )?;
    let previous = match store.load() {
        Ok(old) => old,
        Err(EmailError::GmailSignInNeeded) => None,
        Err(err) => return Err(err),
    };
    if checked.refresh_token.is_none()
        && let Some(old) = &previous
        && old.account.eq_ignore_ascii_case(&checked.account)
    {
        checked.refresh_token = old.refresh_token.clone();
    }
    if let Err(err) = store.store(&checked) {
        withdraw_unused(
            http,
            store,
            Some(&checked.account),
            checked.refresh_token.as_deref(),
            &checked.access_token,
        );
        return Err(err);
    }
    if let Some(old) = previous
        && !old.account.eq_ignore_ascii_case(&checked.account)
    {
        old.withdraw(http);
    }
    Ok(checked.account)
}

pub(crate) struct ExchangedTokens {
    pub(crate) access_token: String,
    pub(crate) refresh_token: Option<String>,
    pub(crate) expires_at_ms: Option<i64>,
    pub(crate) scope: String,
}

// A revoke affects the entire account. An unknown identity could be the
// current one, and an unavailable store is not evidence of an empty store.
pub fn withdraw_unused(
    http: &(impl OAuthHttpClient + ?Sized),
    store: &dyn GmailTokenStore,
    account: Option<&str>,
    refresh: Option<&str>,
    access: &str,
) {
    let unused = match store.load() {
        Ok(None) => true,
        Ok(Some(held)) => account.is_some_and(|name| !name.eq_ignore_ascii_case(&held.account)),
        Err(_) => false,
    };
    if unused {
        withdraw(http, refresh, access);
    }
}

pub(crate) fn exchange_code(
    http: &(impl OAuthHttpClient + ?Sized),
    client: &GoogleClient,
    redirect: &str,
    code: &str,
    verifier: &str,
    discard: impl Fn(Option<&str>, Option<&str>, &str),
) -> Result<StoredGmailTokens> {
    let mut audit = WireAudit::default();
    let request = token_exchange_request(client, redirect, code, verifier);
    let response = send_allowed(http, &mut audit, request)?;
    let tokens = parse_token_response(&response).inspect_err(|_| {
        if response.status == 200
            && let Ok(body) = serde_json::from_slice::<Value>(&response.body)
        {
            discard(None, body.get("refresh_token").and_then(Value::as_str), "");
        }
    })?;
    if !is_view_only_scope(&tokens.scope) {
        // Do not use broader permission, even to identify the account.
        discard(None, tokens.refresh_token.as_deref(), &tokens.access_token);
        return Err(EmailError::ReadOnlyGuard(
            "google granted a scope other than view-only mail".into(),
        ));
    }
    let account = fetch_profile_address(http, &mut audit, &tokens.access_token)
        .inspect_err(|_| discard(None, tokens.refresh_token.as_deref(), &tokens.access_token))?;
    Ok(StoredGmailTokens {
        access_token: tokens.access_token,
        refresh_token: tokens.refresh_token,
        expires_at_ms: tokens.expires_at_ms,
        account,
    })
}

fn parse_token_response(response: &HttpResponse) -> Result<ExchangedTokens> {
    if matches!(response.status, 408 | 429 | 500..=599)
        || (response.status == 403 && is_gmail_rate_limit_403(&response.body))
    {
        return Err(classify_gmail_http_error(
            response.status,
            &response.body,
            "google limited token requests",
            "token request failed",
        ));
    }
    if response.status == 400 || response.status == 401 {
        let code = extract_oauth_error_code(&response.body).unwrap_or_default();
        if matches!(
            code.as_str(),
            "invalid_grant" | "unauthorized_client" | "invalid_client"
        ) {
            return Err(EmailError::GmailSignInStopped);
        }
        return Err(EmailError::Protocol("token exchange was refused".into()));
    }
    if response.status != 200 {
        return Err(EmailError::Protocol("token exchange was refused".into()));
    }
    let body: Value = serde_json::from_slice(&response.body)
        .map_err(|_| EmailError::Protocol("token response was not json".into()))?;
    let access = body
        .get("access_token")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| EmailError::Protocol("token response had no access token".into()))?
        .to_owned();
    let refresh = body
        .get("refresh_token")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let expires_in = body
        .get("expires_in")
        .and_then(Value::as_i64)
        .unwrap_or(3600);
    let now_ms = Timestamp::now().as_millisecond();
    let scope = body
        .get("scope")
        .and_then(Value::as_str)
        .unwrap_or(GMAIL_READONLY_SCOPE)
        .to_owned();
    Ok(ExchangedTokens {
        access_token: access,
        refresh_token: refresh,
        expires_at_ms: Some(now_ms.saturating_add(expires_in.saturating_mul(1000))),
        scope,
    })
}

fn is_gmail_rate_limit_403(body: &[u8]) -> bool {
    let Ok(parsed) = serde_json::from_slice::<Value>(body) else {
        return false;
    };
    let Some(err) = parsed.get("error") else {
        return false;
    };
    if err
        .get("status")
        .and_then(Value::as_str)
        .is_some_and(|s| s == "RESOURCE_EXHAUSTED")
    {
        return true;
    }
    err.get("errors")
        .and_then(Value::as_array)
        .is_some_and(|items| {
            items.iter().any(|item| {
                item.get("reason")
                    .and_then(Value::as_str)
                    .is_some_and(|reason| {
                        matches!(
                            reason,
                            "rateLimitExceeded"
                                | "userRateLimitExceeded"
                                | "dailyLimitExceeded"
                                | "quotaExceeded"
                        )
                    })
            })
        })
}

fn classify_gmail_http_error(
    status: u16,
    body: &[u8],
    rate_msg: &str,
    protocol_msg: &str,
) -> EmailError {
    match status {
        408 | 500..=599 => EmailError::Unreachable("gmail temporarily unavailable".into()),
        429 => EmailError::RateLimited(rate_msg.into()),
        401 => EmailError::GmailSignInStopped,
        403 if is_gmail_rate_limit_403(body) => EmailError::RateLimited(rate_msg.into()),
        403 => EmailError::GmailSignInStopped,
        _ => EmailError::Protocol(protocol_msg.into()),
    }
}

pub(crate) fn fetch_profile_address<H: OAuthHttpClient + ?Sized>(
    http: &H,
    audit: &mut WireAudit,
    access_token: &str,
) -> Result<String> {
    let request = gmail_get("/gmail/v1/users/me/profile", access_token);
    let response = send_retryable(http, audit, request)?;
    if response.status != 200 {
        return Err(classify_gmail_http_error(
            response.status,
            &response.body,
            "gmail limited profile check",
            "gmail profile was refused",
        ));
    }
    let body: Value = serde_json::from_slice(&response.body)
        .map_err(|_| EmailError::Protocol("gmail profile was not json".into()))?;
    body.get("emailAddress")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|address| crate::store::normalize_email_address(address).is_ok())
        .map(str::to_owned)
        .ok_or_else(|| EmailError::Protocol("gmail profile had no valid address".into()))
}

fn gmail_get(path_and_query: &str, access_token: &str) -> HttpRequest {
    HttpRequest::get(format!("{GMAIL_API_ORIGIN}{path_and_query}"))
        .with_header("Authorization", format!("Bearer {access_token}"))
        .with_header("Accept", "application/json")
}

/// A read of one message, with the same limits before and after a token renewal.
fn message_get(path_and_query: &str, access_token: &str) -> HttpRequest {
    let request = gmail_get(path_and_query, access_token).with_max_body_bytes(MESSAGE_MAX_BYTES);
    if path_and_query.ends_with("?format=raw") {
        request.with_timeout(RAW_MESSAGE_TIMEOUT)
    } else {
        request
    }
}

/// Verify mailbox access before installing a candidate. Do not populate
/// the previous account's UID map or fetch any message content.
pub fn verify_mailbox(
    http: &dyn OAuthHttpClient,
    tokens: &StoredGmailTokens,
) -> Result<MailboxInfo> {
    let response = send_retryable(
        http,
        &mut WireAudit::default(),
        gmail_get(
            "/gmail/v1/users/me/messages?maxResults=1",
            &tokens.access_token,
        ),
    )?;
    if response.status != 200 {
        return Err(classify_gmail_http_error(
            response.status,
            &response.body,
            "gmail limited the list",
            "gmail list was refused",
        ));
    }
    #[derive(Deserialize)]
    struct List {
        #[serde(rename = "resultSizeEstimate")]
        count: u32,
    }
    let list: List = serde_json::from_slice(&response.body)
        .map_err(|_| EmailError::Protocol("invalid gmail list".into()))?;
    Ok(MailboxInfo {
        name: ALL_MAIL_NAME.into(),
        role: FolderRole::All,
        is_gmail_all_mail: true,
        exists: list.count,
        uid_validity: 0,
        uid_next: 0,
    })
}

// Only idempotent reads and refreshes use backoff. Never resubmit an
// authorization code or replay a revocation.
fn send_retryable(
    http: &(impl OAuthHttpClient + ?Sized),
    audit: &mut WireAudit,
    request: HttpRequest,
) -> Result<HttpResponse> {
    send_with_backoff(http, audit, request, std::thread::sleep)
}

fn send_with_backoff(
    http: &(impl OAuthHttpClient + ?Sized),
    audit: &mut WireAudit,
    request: HttpRequest,
    mut wait: impl FnMut(Duration),
) -> Result<HttpResponse> {
    let verb = classify_request(request.method.as_str(), &request.url)?;
    let one_message = reads_bodies(verb);
    let mut delays = [1_u64, 2].into_iter();
    loop {
        let result = http.send(&request);
        let retry = match &result {
            Ok(resp) => {
                note_audit(audit, verb, resp);
                matches!(resp.status, 408 | 429 | 500..=599)
                    || (resp.status == 403 && is_gmail_rate_limit_403(&resp.body))
            }
            Err(SsrfFetchError::Deadline) => !one_message,
            Err(err) => matches!(err, SsrfFetchError::Connect | SsrfFetchError::Resolve),
        };
        if retry && let Some(delay) = delays.next() {
            let requested = result
                .as_ref()
                .ok()
                .and_then(|r| r.header("retry-after"))
                .and_then(|s| s.trim().parse::<u64>().ok())
                .unwrap_or_default();
            if requested <= 5 {
                wait(Duration::from_secs(delay.max(requested)));
                continue;
            }
        }
        return result.map_err(|e| match e {
            SsrfFetchError::BodyCap if one_message => EmailError::MessageTooLarge,
            SsrfFetchError::Deadline | SsrfFetchError::MalformedResponse if one_message => {
                EmailError::MessageIncomplete
            }
            e => EmailError::Unreachable(e.to_string()),
        });
    }
}

fn send_allowed<H: OAuthHttpClient + ?Sized>(
    http: &H,
    audit: &mut WireAudit,
    request: HttpRequest,
) -> Result<HttpResponse> {
    let verb = classify_request(request.method.as_str(), &request.url)?;
    let response = http
        .send(&request)
        .map_err(|err| EmailError::Unreachable(err.to_string()))?;
    note_audit(audit, verb, &response);
    Ok(response)
}

fn note_audit(audit: &mut WireAudit, verb: &str, response: &HttpResponse) {
    audit.commands = audit.commands.saturating_add(1);
    *audit.verbs.entry(verb.to_owned()).or_default() += 1;
    audit.received_bytes = audit
        .received_bytes
        .saturating_add(u64::try_from(response.body.len()).unwrap_or(u64::MAX));
    if response.status < 400 {
        audit.read_only_acks = audit.read_only_acks.saturating_add(1);
    }
    if matches!(
        verb,
        "GET messages.list"
            | "GET profile"
            | "GET labels.list"
            | "GET messages.structure"
            | "GET messages.labels"
    ) {
        audit.header_requests = audit.header_requests.saturating_add(1);
    }
    if reads_bodies(verb) {
        audit.body_section_requests = audit.body_section_requests.saturating_add(1);
    }
}

/// Decimal `X-GM-MSGID` from a Gmail API hex id.
#[must_use]
pub fn msgid_decimal(hex_id: &str) -> Option<String> {
    let hex_id = hex_id.trim();
    if hex_id.is_empty() || hex_id.len() > 16 || !hex_id.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    u64::from_str_radix(hex_id, 16).ok().map(|n| n.to_string())
}

/// Gmail API hex id from a decimal `X-GM-MSGID`.
#[must_use]
pub fn msgid_hex(decimal: &str) -> Option<String> {
    let n: u64 = decimal.trim().parse().ok()?;
    Some(format!("{n:x}"))
}

fn map_label(label_id: &str) -> Option<String> {
    let mapped = match label_id {
        "INBOX" => "\\Inbox",
        "SENT" => "\\Sent",
        "TRASH" => "\\Trash",
        "SPAM" => "\\Spam",
        "DRAFT" => "\\Draft",
        "STARRED" => "\\Starred",
        "IMPORTANT" => "\\Important",
        "UNREAD"
        | "CATEGORY_PERSONAL"
        | "CATEGORY_SOCIAL"
        | "CATEGORY_PROMOTIONS"
        | "CATEGORY_UPDATES"
        | "CATEGORY_FORUMS" => return None,
        other => other,
    };
    Some(mapped.to_owned())
}

#[derive(Clone, Serialize, Deserialize)]
struct UidMapFile {
    uid_validity: u32,
    next_uid: u32,
    ids: BTreeMap<String, u32>,
}

struct UidMap {
    uid_validity: u32,
    next_uid: u32,
    uid_by_hex: HashMap<String, u32>,
    hex_by_uid: HashMap<u32, String>,
    dirty: bool,
}

impl UidMap {
    fn load(root: &Path) -> Self {
        let path = map_path(root);
        if let Ok(bytes) = fs::read(&path)
            && let Ok(file) = serde_json::from_slice::<UidMapFile>(&bytes)
            && file.uid_validity >= 1
            && file.next_uid >= 1
        {
            return Self::from_file(file);
        }
        let validity = bumped_validity(root);
        Self {
            uid_validity: validity,
            next_uid: 1,
            uid_by_hex: HashMap::new(),
            hex_by_uid: HashMap::new(),
            dirty: false,
        }
    }

    fn from_file(file: UidMapFile) -> Self {
        let mut uid_by_hex = HashMap::new();
        let mut hex_by_uid = HashMap::new();
        for (hex_id, uid) in file.ids {
            hex_by_uid.insert(uid, hex_id.clone());
            uid_by_hex.insert(hex_id, uid);
        }
        Self {
            uid_validity: file.uid_validity,
            next_uid: file.next_uid,
            uid_by_hex,
            hex_by_uid,
            dirty: false,
        }
    }

    fn assign(&mut self, hex_id: &str) -> Result<u32> {
        if let Some(uid) = self.uid_by_hex.get(hex_id) {
            return Ok(*uid);
        }
        if self.next_uid == u32::MAX {
            return Err(EmailError::Protocol("gmail uid map is full".into()));
        }
        let uid = self.next_uid;
        self.next_uid += 1;
        self.uid_by_hex.insert(hex_id.to_owned(), uid);
        self.hex_by_uid.insert(uid, hex_id.to_owned());
        self.dirty = true;
        Ok(uid)
    }

    fn save(&mut self, root: &Path) -> Result<()> {
        if !self.dirty {
            return Ok(());
        }
        let mut ids = BTreeMap::new();
        for (hex_id, uid) in &self.uid_by_hex {
            ids.insert(hex_id.clone(), *uid);
        }
        let file = UidMapFile {
            uid_validity: self.uid_validity,
            next_uid: self.next_uid,
            ids,
        };
        let path = map_path(root);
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

fn map_path(root: &Path) -> PathBuf {
    store::cache_dir(root).join("gmail-uids.json")
}

fn bumped_validity(root: &Path) -> u32 {
    let path = store::header_cache_path(root);
    if path.is_file()
        && let Ok(cache) = HeaderCache::open(&path)
        && let Ok(Some(cursor)) = cache.cursor(ALL_MAIL_NAME)
    {
        return cursor.uid_validity.saturating_add(1).max(1);
    }
    1
}

struct ListedId {
    hex_id: String,
    uid: u32,
}

/// Raw messages already read, emptied when the next one would not fit.
#[derive(Default)]
struct RawCache {
    messages: HashMap<String, Arc<Vec<u8>>>,
    bytes: usize,
}

impl RawCache {
    fn keep(&mut self, hex_id: &str, raw: Vec<u8>, max_bytes: usize) -> Arc<Vec<u8>> {
        if self.bytes.saturating_add(raw.len()) > max_bytes {
            *self = Self::default();
        }
        self.bytes += raw.len();
        let raw = Arc::new(raw);
        self.messages.insert(hex_id.to_owned(), raw.clone());
        raw
    }
}

/// Why this run can't read a message that is still in the mailbox.
#[derive(Clone, Copy)]
enum LeftOut {
    TooLarge,
    Incomplete,
}

impl From<LeftOut> for EmailError {
    fn from(why: LeftOut) -> Self {
        match why {
            LeftOut::TooLarge => Self::MessageTooLarge,
            LeftOut::Incomplete => Self::MessageIncomplete,
        }
    }
}

/// Labels, dates, size and MIME structure of one message: no body data.
struct MessageStructure {
    label_ids: Vec<String>,
    thread_hex: String,
    internal_ms: Option<i64>,
    size: u64,
    payload: Value,
}

fn label_ids_of(body: &Value) -> Vec<String> {
    body.get("labelIds")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

fn left_the_mailbox(labels: &[String]) -> bool {
    labels
        .iter()
        .any(|label| matches!(label.as_str(), "TRASH" | "SPAM" | "DRAFT"))
}

/// Gmail API mailbox reader. `H` is the HTTP client. `S` is the token store.
pub struct GmailApiSource<H: OAuthHttpClient, S: GmailTokenStore> {
    http: H,
    store: S,
    client: GoogleClient,
    root: PathBuf,
    account: String,
    access_token: String,
    refresh_token: Option<String>,
    expires_at_ms: Option<i64>,
    audit: WireAudit,
    map: UidMap,
    listed: Vec<ListedId>,
    listing_complete: bool,
    cache: RawCache,
    left_out: HashMap<String, LeftOut>,
}

impl<H: OAuthHttpClient, S: GmailTokenStore> std::fmt::Debug for GmailApiSource<H, S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GmailApiSource")
            .field("account", &self.account)
            .field("has_secret", &self.client.secret.is_some())
            .field("listing_complete", &self.listing_complete)
            .finish()
    }
}

impl<H: OAuthHttpClient, S: GmailTokenStore> GmailApiSource<H, S> {
    pub fn new(
        http: H,
        store: S,
        root: &Path,
        account: &str,
        client: GoogleClient,
    ) -> Result<Self> {
        let loaded = store.load()?.ok_or(EmailError::GmailSignInNeeded)?;
        if !loaded.account.eq_ignore_ascii_case(account) {
            return Err(EmailError::Busy);
        }
        Ok(Self {
            http,
            store,
            client,
            root: root.to_path_buf(),
            account: account.to_owned(),
            access_token: loaded.access_token,
            refresh_token: loaded.refresh_token,
            expires_at_ms: loaded.expires_at_ms,
            audit: WireAudit::default(),
            map: UidMap::load(root),
            listed: Vec::new(),
            listing_complete: false,
            cache: RawCache::default(),
            left_out: HashMap::new(),
        })
    }

    // A reader can open before acquiring the sync lock. Never reuse a
    // superseded sign-in or write a refresh over its replacement.
    fn check_current(&self) -> Result<()> {
        let held = self.store.load()?.ok_or(EmailError::Busy)?;
        if !held.account.eq_ignore_ascii_case(&self.account)
            || held.access_token != self.access_token
            || held.refresh_token != self.refresh_token
        {
            return Err(EmailError::Busy);
        }
        Ok(())
    }

    fn ensure_token(&mut self) -> Result<()> {
        let now = Timestamp::now().as_millisecond();
        let fresh = self
            .expires_at_ms
            .is_some_and(|exp| exp.saturating_sub(EXPIRY_SKEW_MS) > now);
        if fresh && !self.access_token.is_empty() {
            return Ok(());
        }
        let Some(refresh) = self.refresh_token.clone() else {
            return Err(EmailError::GmailSignInNeeded);
        };
        self.check_current()?;
        let request = token_refresh_request(&self.client, &refresh);
        let response = send_retryable(&self.http, &mut self.audit, request)?;
        let exchanged = parse_token_response(&response)?;
        if !is_view_only_scope(&exchanged.scope) {
            return Err(EmailError::GmailSignInStopped);
        }
        self.access_token = exchanged.access_token;
        if exchanged.refresh_token.is_some() {
            self.refresh_token = exchanged.refresh_token.clone();
        }
        self.expires_at_ms = exchanged.expires_at_ms;
        let stored = StoredGmailTokens {
            access_token: self.access_token.clone(),
            refresh_token: self.refresh_token.clone(),
            expires_at_ms: self.expires_at_ms,
            account: self.account.clone(),
        };
        // A store that cannot write keeps the refreshed token for this process only.
        if let Err(err) = self.store.store(&stored) {
            log::warn!("could not keep the refreshed Gmail sign-in: {err}");
        }
        Ok(())
    }

    fn api_get(
        &mut self,
        path_and_query: &str,
        build: fn(&str, &str) -> HttpRequest,
    ) -> Result<HttpResponse> {
        self.ensure_token()?;
        let request = build(path_and_query, &self.access_token);
        let response = send_retryable(&self.http, &mut self.audit, request)?;
        if response.status == 401 {
            self.expires_at_ms = Some(0);
            self.ensure_token()?;
            let request = build(path_and_query, &self.access_token);
            return send_retryable(&self.http, &mut self.audit, request);
        }
        Ok(response)
    }

    fn list_ids(&mut self, query: &str) -> Result<Vec<(String, String)>> {
        let mut page: Option<String> = None;
        let mut out = Vec::new();
        let mut seen_tokens = HashSet::new();
        self.listing_complete = false;
        loop {
            let mut path = format!(
                "/gmail/v1/users/me/messages?q={}&maxResults={LIST_PAGE}",
                solstone_core_oauth::percent_encode(query)
            );
            if let Some(token) = &page {
                path.push_str("&pageToken=");
                path.push_str(&solstone_core_oauth::percent_encode(token));
            }
            let response = self.api_get(&path, gmail_get)?;
            if response.status != 200 {
                return Err(classify_gmail_http_error(
                    response.status,
                    &response.body,
                    "gmail limited the list",
                    "gmail list was refused",
                ));
            }
            let body: Value = serde_json::from_slice(&response.body)
                .map_err(|_| EmailError::Protocol("gmail list was not json".into()))?;
            if let Some(rows) = body.get("messages").and_then(Value::as_array) {
                for row in rows {
                    let Some(id) = row.get("id").and_then(Value::as_str) else {
                        continue;
                    };
                    let thread = row
                        .get("threadId")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_owned();
                    out.push((id.to_owned(), thread));
                }
            }
            let next = body
                .get("nextPageToken")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .map(str::to_owned);
            match next {
                Some(token) if seen_tokens.insert(token.clone()) => page = Some(token),
                Some(_) => return Err(EmailError::Protocol("gmail list repeated a page".into())),
                None => break,
            }
        }
        self.listing_complete = true;
        Ok(out)
    }

    fn refresh_all_mail(&mut self) -> Result<MailboxInfo> {
        let ids = self.list_ids("-in:trash -in:spam")?;
        self.listed.clear();
        self.cache = RawCache::default();
        self.left_out.clear();
        for (hex_id, _thread_hex) in ids {
            let uid = self.map.assign(&hex_id)?;
            self.listed.push(ListedId { hex_id, uid });
        }
        self.map.save(&self.root)?;
        let exists = u32::try_from(self.listed.len()).unwrap_or(u32::MAX);
        Ok(MailboxInfo {
            name: ALL_MAIL_NAME.to_owned(),
            uid_validity: self.map.uid_validity,
            uid_next: self.map.next_uid,
            exists,
            role: FolderRole::All,
            is_gmail_all_mail: true,
        })
    }

    fn get_message(&mut self, hex_id: &str, query: &str) -> Result<Option<Value>> {
        let path = format!(
            "/gmail/v1/users/me/messages/{}?{query}",
            solstone_core_oauth::percent_encode(hex_id)
        );
        let response = self.api_get(&path, message_get)?;
        if response.status == 404 {
            return Ok(None);
        }
        if response.status != 200 {
            return Err(classify_gmail_http_error(
                response.status,
                &response.body,
                "gmail limited a read",
                "gmail message was refused",
            ));
        }
        serde_json::from_slice(&response.body)
            .map(Some)
            .map_err(|_| EmailError::Protocol("gmail message was not json".into()))
    }

    /// The whole message, bodies included. Sync reads this for chosen messages only.
    fn fetch_message(&mut self, hex_id: &str) -> Result<Option<Arc<Vec<u8>>>> {
        if let Some(raw) = self.cache.messages.get(hex_id) {
            return Ok(Some(raw.clone()));
        }
        if let Some(why) = self.left_out.get(hex_id) {
            return Err((*why).into());
        }
        let body = match self.get_message(hex_id, "format=raw") {
            Ok(Some(body)) => body,
            Ok(None) => return Ok(None),
            Err(EmailError::MessageTooLarge) => {
                return Err(self.leave_out(hex_id, LeftOut::TooLarge));
            }
            // A small read of the same message tells trouble with it from a lost link.
            Err(EmailError::MessageIncomplete) => {
                return match self.fetch_labels(hex_id)? {
                    Some(labels) if !left_the_mailbox(&labels) => {
                        Err(self.leave_out(hex_id, LeftOut::Incomplete))
                    }
                    _ => Ok(None),
                };
            }
            Err(err) => return Err(err),
        };
        if left_the_mailbox(&label_ids_of(&body)) {
            return Ok(None);
        }
        let raw_b64 = body.get("raw").and_then(Value::as_str).unwrap_or("");
        let raw = base64url_decode(raw_b64)
            .ok_or_else(|| EmailError::Protocol("gmail message raw was not base64".into()))?;
        Ok(Some(self.cache.keep(hex_id, raw, RAW_CACHE_MAX_BYTES)))
    }

    /// Remember a message this run can't read, so nothing else in it asks again.
    fn leave_out(&mut self, hex_id: &str, why: LeftOut) -> EmailError {
        let err = EmailError::from(why);
        log::warn!("email sync: {err}; leaving it for a later check");
        self.left_out.insert(hex_id.to_owned(), why);
        err
    }

    /// Header fields and MIME structure, without any part's body data.
    fn fetch_structure(&mut self, hex_id: &str) -> Result<Option<MessageStructure>> {
        let query = format!("format=full&fields={}", structure_fields_query());
        let Some(body) = self.get_message(hex_id, &query)? else {
            return Ok(None);
        };
        Ok(Some(MessageStructure {
            label_ids: label_ids_of(&body),
            thread_hex: body
                .get("threadId")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned(),
            internal_ms: body
                .get("internalDate")
                .and_then(Value::as_str)
                .and_then(|s| s.parse().ok()),
            size: body
                .get("sizeEstimate")
                .and_then(Value::as_u64)
                .unwrap_or(0),
            payload: body.get("payload").cloned().unwrap_or(Value::Null),
        }))
    }

    /// Labels only, for checking whether a landed message is still live.
    fn fetch_labels(&mut self, hex_id: &str) -> Result<Option<Vec<String>>> {
        Ok(self
            .get_message(hex_id, "format=minimal")?
            .map(|body| label_ids_of(&body)))
    }

    fn header_for(
        &mut self,
        mailbox: &MailboxInfo,
        uid: u32,
        hex_id: &str,
    ) -> Result<Option<Header>> {
        let Some(message) = self.fetch_structure(hex_id)? else {
            return Ok(None);
        };
        Ok(Some(header_from_structure(mailbox, uid, hex_id, &message)))
    }
}

fn header_from_structure(
    mailbox: &MailboxInfo,
    uid: u32,
    hex_id: &str,
    message: &MessageStructure,
) -> Header {
    let mut header = Header {
        location: Location {
            mailbox: mailbox.name.clone(),
            uid_validity: mailbox.uid_validity,
            uid,
        },
        mailbox_role: mailbox.role,
        gm_msgid: msgid_decimal(hex_id),
        gm_thrid: msgid_decimal(&message.thread_hex).or_else(|| {
            let trimmed = message.thread_hex.trim();
            (!trimmed.is_empty()).then(|| trimmed.to_owned())
        }),
        labels: message
            .label_ids
            .iter()
            .filter_map(|id| map_label(id))
            .collect(),
        flags: flags_for(&message.label_ids),
        internal_date_ms: message.internal_ms,
        size: message.size,
        attachment_names_checked: true,
        ..Header::default()
    };
    headers::fill_from_raw_headers(&mut header, &header_block(&message.payload));
    header.tree = structure_tree(&message.payload);
    header.key = header.compute_stable_key();
    header
}

/// A part's header fields as an RFC 5322 header block.
fn header_block(part: &Value) -> Vec<u8> {
    let mut block = Vec::new();
    for field in part
        .get("headers")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let (Some(name), Some(value)) = (
            field.get("name").and_then(Value::as_str),
            field.get("value").and_then(Value::as_str),
        ) else {
            continue;
        };
        if name.is_empty() || !name.bytes().all(|b| b.is_ascii_graphic() && b != b':') {
            continue;
        }
        let value: String = value
            .chars()
            .map(|c| if matches!(c, '\r' | '\n') { ' ' } else { c })
            .collect();
        block.extend_from_slice(name.as_bytes());
        block.extend_from_slice(b": ");
        block.extend_from_slice(value.as_bytes());
        block.extend_from_slice(b"\r\n");
    }
    block.extend_from_slice(b"\r\n");
    block
}

fn part_header(part: &Value, name: &str) -> Option<String> {
    part.get("headers")
        .and_then(Value::as_array)?
        .iter()
        .find(|field| {
            field
                .get("name")
                .and_then(Value::as_str)
                .is_some_and(|n| n.eq_ignore_ascii_case(name))
        })
        .and_then(|field| field.get("value").and_then(Value::as_str))
        .map(str::to_owned)
}

/// Bytes a decoded part of `decoded` bytes takes in base64 with 76-character lines.
fn base64_wire_len(decoded: u64) -> u64 {
    if decoded == 0 {
        return 0;
    }
    let chars = decoded.div_ceil(3) * 4;
    chars + (chars.div_ceil(76) - 1) * 2
}

/// Gmail reports a part's decoded size; the header model counts encoded bytes.
fn wire_size(part: &Value) -> u64 {
    let decoded = part
        .get("body")
        .and_then(|body| body.get("size"))
        .and_then(Value::as_u64)
        .unwrap_or(0);
    match part_header(part, "Content-Transfer-Encoding") {
        Some(encoding) if encoding.trim().eq_ignore_ascii_case("base64") => {
            base64_wire_len(decoded)
        }
        _ => decoded,
    }
}

/// The IMAP-numbered MIME tree of a structure read, as [`headers::tree`]
/// builds it from a whole message.
fn structure_tree(payload: &Value) -> Part {
    let root = structure_node(payload, Vec::new());
    if root.is_multipart() {
        root
    } else {
        structure_node(payload, vec![1])
    }
}

fn structure_node(part: &Value, path: Vec<u32>) -> Part {
    let size = wire_size(part);
    let block = header_block(part);
    let mut out = match MessageParser::default().parse_headers(&block) {
        Some(parsed) => headers::describe_part(parsed.root_part(), path.clone(), size),
        None => Part {
            path: path.clone(),
            mime: part
                .get("mimeType")
                .and_then(Value::as_str)
                .unwrap_or("text/plain")
                .to_ascii_lowercase(),
            size,
            ..Part::default()
        },
    };
    if out.filename.is_none() {
        out.filename = part
            .get("filename")
            .and_then(Value::as_str)
            .filter(|name| !name.is_empty())
            .map(str::to_owned);
    }
    if out.is_multipart() {
        for (index, child) in part
            .get("parts")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .enumerate()
        {
            let mut child_path = path.clone();
            child_path.push(u32::try_from(index + 1).unwrap_or(u32::MAX));
            out.children.push(structure_node(child, child_path));
        }
    }
    out
}

fn flags_for(label_ids: &[String]) -> Vec<String> {
    let mut flags = Vec::new();
    if !label_ids.iter().any(|id| id == "UNREAD") {
        flags.push("\\Seen".to_owned());
    }
    if label_ids.iter().any(|id| id == "STARRED") {
        flags.push("\\Flagged".to_owned());
    }
    if label_ids.iter().any(|id| id == "DRAFT") {
        flags.push("\\Draft".to_owned());
    }
    flags
}

fn status_for_labels(label_ids: &[String]) -> RemoteMessageStatus {
    if label_ids.iter().any(|id| id == "TRASH") {
        RemoteMessageStatus::InProviderTrash
    } else {
        RemoteMessageStatus::Live
    }
}

impl<H: OAuthHttpClient + 'static, S: GmailTokenStore + 'static> ImapSource
    for GmailApiSource<H, S>
{
    fn retries_requests(&self) -> bool {
        true
    }

    fn list_mailboxes(&mut self) -> Result<Vec<MailboxInfo>> {
        self.check_current()?;
        Ok(vec![self.refresh_all_mail()?])
    }

    fn examine_mailbox(&mut self, name: &str, role: FolderRole) -> Result<MailboxInfo> {
        if name == ALL_MAIL_NAME || role == FolderRole::All {
            return self.refresh_all_mail();
        }
        let query = if role == FolderRole::Trash || name.contains("Trash") {
            "in:trash"
        } else if role == FolderRole::Junk || name.contains("Spam") || name.contains("Junk") {
            "in:spam"
        } else {
            return Err(EmailError::Protocol("gmail api scans All Mail".into()));
        };
        let ids = self.list_ids(query)?;
        Ok(MailboxInfo {
            name: name.to_owned(),
            uid_validity: self.map.uid_validity,
            uid_next: self.map.next_uid,
            exists: u32::try_from(ids.len()).unwrap_or(u32::MAX),
            role,
            is_gmail_all_mail: false,
        })
    }

    fn discover_uids(&mut self, mailbox: &MailboxInfo, min_uid: u32) -> Result<Vec<u32>> {
        if mailbox.name == ALL_MAIL_NAME || mailbox.role == FolderRole::All {
            self.refresh_all_mail()?;
        }
        let mut uids: Vec<u32> = self
            .listed
            .iter()
            .map(|row| row.uid)
            .filter(|uid| *uid >= min_uid)
            .collect();
        uids.sort_unstable();
        uids.dedup();
        Ok(uids)
    }

    fn scan_page(&mut self, mailbox: &MailboxInfo, lo: u32, hi: u32) -> Result<Vec<Header>> {
        if self.listed.is_empty() {
            self.refresh_all_mail()?;
        }
        let rows: Vec<(u32, String)> = self
            .listed
            .iter()
            .filter(|row| row.uid >= lo && row.uid <= hi)
            .map(|row| (row.uid, row.hex_id.clone()))
            .collect();
        let mut headers = Vec::new();
        for (uid, hex_id) in rows {
            if let Some(header) = self.header_for(mailbox, uid, &hex_id)? {
                headers.push(header);
            }
        }
        headers.sort_by_key(|header| header.location.uid);
        Ok(headers)
    }

    fn fetch_texts(&mut self, reqs: &[(&Header, &Part)]) -> Result<Vec<Option<String>>> {
        let mut out = Vec::with_capacity(reqs.len());
        for (header, part) in reqs {
            let Some(hex_id) = header.gm_msgid.as_deref().and_then(msgid_hex) else {
                out.push(None);
                continue;
            };
            if store::is_cancel_requested(&self.root) {
                return Err(EmailError::Cancelled);
            }
            let raw = match self.fetch_message(&hex_id) {
                Ok(Some(raw)) => raw,
                Ok(None) | Err(EmailError::MessageTooLarge | EmailError::MessageIncomplete) => {
                    out.push(None);
                    continue;
                }
                Err(err) => return Err(err),
            };
            let text = MessageParser::default()
                .parse(raw.as_slice())
                .and_then(|parsed| headers::leaf_text(&parsed, &part.path));
            out.push(text);
        }
        Ok(out)
    }

    fn left_out(&self, header: &Header) -> bool {
        header
            .gm_msgid
            .as_deref()
            .and_then(msgid_hex)
            .is_some_and(|hex_id| self.left_out.contains_key(&hex_id))
    }

    fn fetch_attachment(
        &mut self,
        header: &Header,
        part: &Part,
        _max_encoded: usize,
        max_decoded: usize,
    ) -> Result<Option<Vec<u8>>> {
        let Some(hex_id) = header.gm_msgid.as_deref().and_then(msgid_hex) else {
            return Ok(None);
        };
        let Some(raw) = self.fetch_message(&hex_id)? else {
            return Ok(None);
        };
        let Some(parsed) = MessageParser::default().parse(raw.as_slice()) else {
            return Ok(None);
        };
        let Some(bytes) = part_bytes(&parsed, &part.path) else {
            return Ok(None);
        };
        if max_decoded > 0 && bytes.len() > max_decoded {
            return Err(EmailError::InvalidInput(
                "attachment is larger than the allowed size".into(),
            ));
        }
        Ok(Some(bytes))
    }

    fn verify_live_messages(
        &mut self,
        _mailboxes: &[MailboxInfo],
        tracked: &[TrackedMessage],
        folder_cap_active: bool,
    ) -> Result<HashMap<String, RemoteMessageStatus>> {
        let mut statuses = HashMap::new();
        if folder_cap_active {
            for item in tracked {
                statuses.insert(item.key.clone(), RemoteMessageStatus::Unknown);
            }
            return Ok(statuses);
        }
        if !self.listing_complete {
            let _ = self.list_ids("-in:trash -in:spam");
        }
        for item in tracked {
            let Some(hex_id) = item.gm_msgid.as_deref().and_then(msgid_hex) else {
                statuses.insert(item.key.clone(), RemoteMessageStatus::Unknown);
                continue;
            };
            match self.fetch_labels(&hex_id) {
                Ok(Some(label_ids)) => {
                    statuses.insert(item.key.clone(), status_for_labels(&label_ids));
                }
                Ok(None) if self.listing_complete => {
                    statuses.insert(item.key.clone(), RemoteMessageStatus::PermanentlyDeleted);
                }
                Ok(None) | Err(_) => {
                    statuses.insert(item.key.clone(), RemoteMessageStatus::Unknown);
                }
            }
        }
        Ok(statuses)
    }

    fn wire_audit(&self) -> WireAudit {
        self.audit.clone()
    }

    fn logout(&mut self) -> Result<()> {
        let _ = self.map.save(&self.root);
        Ok(())
    }
}

fn part_bytes(message: &Message<'_>, path: &[u32]) -> Option<Vec<u8>> {
    let id = part_id(message, path)?;
    let part = message.part(id)?;
    match &part.body {
        PartType::Binary(bytes) | PartType::InlineBinary(bytes) => Some(bytes.to_vec()),
        PartType::Text(text) | PartType::Html(text) => Some(text.as_bytes().to_vec()),
        PartType::Message(_) | PartType::Multipart(_) => None,
    }
}

fn part_id(message: &Message<'_>, path: &[u32]) -> Option<u32> {
    let mut id = 0u32;
    let root = message.root_part();
    let root_is_multi = matches!(root.body, PartType::Multipart(_));
    if !root_is_multi {
        return (path.is_empty() || path == [1]).then_some(0);
    }
    for step in path {
        let part = message.part(id)?;
        let PartType::Multipart(children) = &part.body else {
            return None;
        };
        id = *children.get((*step as usize).checked_sub(1)?)?;
    }
    Some(id)
}

fn base64url_decode(input: &str) -> Option<Vec<u8>> {
    let mut normalized = String::new();
    for byte in input.bytes() {
        match byte {
            b'-' => normalized.push('+'),
            b'_' => normalized.push('/'),
            b' ' | b'\n' | b'\r' | b'\t' => {}
            _ => normalized.push(char::from(byte)),
        }
    }
    match normalized.len() % 4 {
        0 => {}
        2 => normalized.push_str("=="),
        3 => normalized.push('='),
        _ => return None,
    }
    fn value(byte: u8) -> Option<u8> {
        match byte {
            b'A'..=b'Z' => Some(byte - b'A'),
            b'a'..=b'z' => Some(byte - b'a' + 26),
            b'0'..=b'9' => Some(byte - b'0' + 52),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    }
    let bytes = normalized.as_bytes();
    let mut out = Vec::with_capacity(bytes.len() / 4 * 3);
    let mut index = 0;
    while index + 4 <= bytes.len() {
        let a = value(bytes[index])?;
        let b = value(bytes[index + 1])?;
        let c_pad = bytes[index + 2] == b'=';
        let d_pad = bytes[index + 3] == b'=';
        let c = if c_pad { 0 } else { value(bytes[index + 2])? };
        let d = if d_pad { 0 } else { value(bytes[index + 3])? };
        out.push((a << 2) | (b >> 4));
        if !c_pad {
            out.push((b << 4) | (c >> 2));
        }
        if !d_pad {
            out.push((c << 6) | d);
        }
        index += 4;
    }
    Some(out)
}

/// Open the live Gmail API reader over the journal's kept sign-in.
pub fn open_live(root: &Path, cfg: &ImapConnectionConfig) -> Result<Box<dyn ImapSource + Send>> {
    let client = compiled_google_client().ok_or_else(|| {
        EmailError::Storage("this build does not offer sign in with Google".into())
    })?;
    crate::sign_in::require(root, cfg.auth_mode)?;
    let source = GmailApiSource::new(
        SsrfHttpsClient::new(),
        CustodyGmailTokenStore::new(root),
        root,
        &cfg.account,
        client,
    )?;
    Ok(Box::new(source))
}

#[cfg(test)]
pub(crate) struct GmailFixture {
    pub hex_id: String,
    pub thread_hex: String,
    pub label_ids: Vec<String>,
    pub internal_ms: i64,
    pub raw: String,
    pub place: &'static str,
}

/// Trouble the scripted server gives, by message id.
#[cfg(test)]
#[derive(Default)]
struct ScriptedTrouble {
    /// Raw replies of this many bytes.
    raw_bytes: HashMap<String, usize>,
    /// Raw replies that never arrive whole, and how they fail.
    broken: HashMap<String, SsrfFetchError>,
    /// Statuses to answer raw reads with first.
    raw_statuses: Vec<u16>,
    /// Only raw reads get through, and none of them finish.
    offline: bool,
}

#[cfg(test)]
pub(crate) struct ScriptedHttp {
    trouble: Arc<Mutex<ScriptedTrouble>>,
    /// Limits each raw read was sent with.
    raw_limits: Arc<Mutex<Vec<(usize, Duration)>>>,
    fixtures: Vec<GmailFixture>,
    urls: Arc<Mutex<Vec<String>>>,
    token_bodies: Arc<Mutex<Vec<String>>>,
    status_override: Arc<Mutex<Option<u16>>>,
    /// Journal whose saved choice permits body reads. A body read before the
    /// choice is saved is refused and recorded.
    choice_root: PathBuf,
    pub(crate) early_body_reads: Arc<Mutex<Vec<String>>>,
}

#[cfg(test)]
impl OAuthHttpClient for ScriptedHttp {
    /// Holds every reply to the size limit the request asked for.
    fn send(
        &self,
        request: &HttpRequest,
    ) -> std::result::Result<HttpResponse, solstone_core_oauth::ssrf::SsrfFetchError> {
        let reply = self.answer(request)?;
        if reply.body.len() > request.max_body_bytes {
            return Err(SsrfFetchError::BodyCap);
        }
        Ok(reply)
    }
}

#[cfg(test)]
impl ScriptedHttp {
    fn answer(
        &self,
        request: &HttpRequest,
    ) -> std::result::Result<HttpResponse, solstone_core_oauth::ssrf::SsrfFetchError> {
        self.urls
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(format!("{} {}", request.method.as_str(), request.url));
        if request.url.starts_with(TOKEN_URL) {
            if let Some(body) = &request.body {
                self.token_bodies
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .push(String::from_utf8_lossy(body).into_owned());
            }
            let payload = json!({
                "access_token": "fixture-access",
                "expires_in": 3600,
                "refresh_token": "fixture-refresh",
                "scope": GMAIL_READONLY_SCOPE,
                "token_type": "Bearer"
            });
            return Ok(HttpResponse {
                status: 200,
                headers: Vec::new(),
                body: payload.to_string().into_bytes(),
            });
        }
        if let Some(status) = *self
            .status_override
            .lock()
            .unwrap_or_else(|e| e.into_inner())
        {
            return Ok(HttpResponse {
                status,
                headers: Vec::new(),
                body: br#"{"error":"invalid_grant"}"#.to_vec(),
            });
        }
        let url = request.url.split('?').next().unwrap_or(&request.url);
        if url.ends_with("/profile") {
            let payload = json!({"emailAddress": "maya@example.com"});
            return Ok(json_response(payload));
        }
        if let Some(hex_id) = url
            .rsplit('/')
            .next()
            .filter(|_| url.contains("/messages/"))
        {
            let verb = classify_request(request.method.as_str(), &request.url)
                .expect("the reader sends only allowed requests");
            if reads_bodies(verb)
                && !store::config_dir(&self.choice_root)
                    .join("choice.json")
                    .is_file()
            {
                self.early_body_reads
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .push(request.url.clone());
                return Ok(HttpResponse {
                    status: 500,
                    headers: Vec::new(),
                    body: br#"{"error":"body read before the choice"}"#.to_vec(),
                });
            }
            let mut trouble = self.trouble.lock().unwrap_or_else(|e| e.into_inner());
            if trouble.offline {
                return Err(if reads_bodies(verb) {
                    SsrfFetchError::Deadline
                } else {
                    SsrfFetchError::Connect
                });
            }
            if reads_bodies(verb) {
                self.raw_limits
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .push((request.max_body_bytes, request.timeout));
                if !trouble.raw_statuses.is_empty() {
                    return Ok(HttpResponse {
                        status: trouble.raw_statuses.remove(0),
                        ..json_response(json!({}))
                    });
                }
                if let Some(err) = trouble.broken.get(hex_id) {
                    return Err(*err);
                }
                if trouble
                    .raw_bytes
                    .get(hex_id)
                    .is_some_and(|bytes| *bytes > request.max_body_bytes)
                {
                    return Err(SsrfFetchError::BodyCap);
                }
            }
            return Ok(match verb {
                "GET messages.structure" => structure_response(&self.fixtures, hex_id),
                "GET messages.labels" => labels_response(&self.fixtures, hex_id),
                _ => message_response(&self.fixtures, hex_id),
            });
        }
        if url.ends_with("/messages") {
            let query = request.url.split_once('?').map(|(_, q)| q).unwrap_or("");
            let folded = query.to_ascii_lowercase();
            let place = if folded.contains("-in%3atrash") || folded.contains("-in:trash") {
                "all"
            } else if folded.contains("in%3atrash") || folded.contains("in:trash") {
                "trash"
            } else if folded.contains("in%3aspam") || folded.contains("in:spam") {
                "spam"
            } else {
                "all"
            };
            let rows: Vec<Value> = self
                .fixtures
                .iter()
                .filter(|fixture| fixture.place == place)
                .map(|fixture| json!({"id": fixture.hex_id, "threadId": fixture.thread_hex}))
                .collect();
            return Ok(json_response(json!({
                "messages": rows,
                "resultSizeEstimate": rows.len()
            })));
        }
        Ok(HttpResponse {
            status: 404,
            headers: Vec::new(),
            body: br#"{"error":{"code":404}}"#.to_vec(),
        })
    }
}

#[cfg(test)]
impl<S: GmailTokenStore> GmailApiSource<ScriptedHttp, S> {
    /// Body reads the scripted server refused because no choice was saved yet.
    pub(crate) fn early_body_reads(&self) -> Vec<String> {
        self.http
            .early_body_reads
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }
}

#[cfg(test)]
fn json_response(payload: Value) -> HttpResponse {
    HttpResponse {
        status: 200,
        headers: Vec::new(),
        body: payload.to_string().into_bytes(),
    }
}

#[cfg(test)]
fn not_found() -> HttpResponse {
    HttpResponse {
        status: 404,
        headers: Vec::new(),
        body: br#"{"error":{"code":404,"status":"NOT_FOUND"}}"#.to_vec(),
    }
}

/// The Gmail `format=full` payload of a raw message, limited as
/// [`structure_fields`] limits it: headers, mime types, file names, sizes.
#[cfg(test)]
fn structure_payload(message: &Message<'_>, id: u32) -> Value {
    let part = message.part(id).expect("part");
    let raw: &[u8] = message.raw_message.as_ref();
    let headers: Vec<Value> = part
        .headers
        .iter()
        .map(|field| {
            let value = String::from_utf8_lossy(
                &raw[field.offset_start as usize..field.offset_end as usize],
            )
            .replace("\r\n", "")
            .trim()
            .to_owned();
            json!({"name": field.name.as_str(), "value": value})
        })
        .collect();
    let mime = part
        .content_type()
        .map(|c| format!("{}/{}", c.ctype(), c.subtype().unwrap_or("plain")).to_ascii_lowercase())
        .unwrap_or_else(|| "text/plain".to_owned());
    let mut payload = json!({
        "partId": id.to_string(),
        "mimeType": mime,
        "filename": part.attachment_name().unwrap_or(""),
        "headers": headers,
        "body": {"size": if matches!(part.body, PartType::Multipart(_)) { 0 } else { part.contents().len() }},
    });
    if let PartType::Multipart(children) = &part.body {
        payload["parts"] = Value::Array(
            children
                .iter()
                .map(|child| structure_payload(message, *child))
                .collect(),
        );
    }
    payload
}

#[cfg(test)]
fn structure_response(fixtures: &[GmailFixture], hex_id: &str) -> HttpResponse {
    let Some(fixture) = fixtures.iter().find(|fixture| fixture.hex_id == hex_id) else {
        return not_found();
    };
    let parsed = MessageParser::default()
        .parse(fixture.raw.as_bytes())
        .expect("fixture parses");
    json_response(json!({
        "id": fixture.hex_id,
        "threadId": fixture.thread_hex,
        "labelIds": fixture.label_ids,
        "internalDate": fixture.internal_ms.to_string(),
        "sizeEstimate": fixture.raw.len(),
        "payload": structure_payload(&parsed, 0),
    }))
}

#[cfg(test)]
fn labels_response(fixtures: &[GmailFixture], hex_id: &str) -> HttpResponse {
    let Some(fixture) = fixtures.iter().find(|fixture| fixture.hex_id == hex_id) else {
        return not_found();
    };
    json_response(json!({
        "id": fixture.hex_id,
        "threadId": fixture.thread_hex,
        "labelIds": fixture.label_ids,
    }))
}

#[cfg(test)]
fn message_response(fixtures: &[GmailFixture], hex_id: &str) -> HttpResponse {
    let Some(fixture) = fixtures.iter().find(|fixture| fixture.hex_id == hex_id) else {
        return not_found();
    };
    json_response(json!({
        "id": fixture.hex_id,
        "threadId": fixture.thread_hex,
        "labelIds": fixture.label_ids,
        "internalDate": fixture.internal_ms.to_string(),
        "sizeEstimate": fixture.raw.len(),
        "raw": solstone_core_oauth::base64_url_no_pad(fixture.raw.as_bytes())
    }))
}

#[cfg(test)]
pub(crate) fn open_fixture(
    root: &Path,
    account: &str,
    fixtures: Vec<GmailFixture>,
) -> Result<GmailApiSource<ScriptedHttp, MemoryGmailTokenStore>> {
    let http = ScriptedHttp {
        trouble: Arc::default(),
        raw_limits: Arc::default(),
        fixtures,
        urls: Arc::new(Mutex::new(Vec::new())),
        token_bodies: Arc::new(Mutex::new(Vec::new())),
        status_override: Arc::new(Mutex::new(None)),
        choice_root: root.to_path_buf(),
        early_body_reads: Arc::new(Mutex::new(Vec::new())),
    };
    let store = MemoryGmailTokenStore::new(Some(StoredGmailTokens {
        access_token: "fixture-access".into(),
        refresh_token: Some("fixture-refresh".into()),
        expires_at_ms: Some(i64::MAX / 4),
        account: account.to_owned(),
    }));
    GmailApiSource::new(
        http,
        store,
        root,
        account,
        GoogleClient {
            id: "fixture-client".into(),
            secret: None,
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offer_needs_both_an_id_and_the_switch() {
        assert!(!sign_in_offered(None, true));
        assert!(!sign_in_offered(Some(""), true));
        assert!(!sign_in_offered(Some("client"), false));
        assert!(sign_in_offered(Some("client"), true));
        match compiled_client_id() {
            Some(id) => {
                assert!(!id.is_empty());
                assert_eq!(
                    compiled_sign_in_offered(),
                    sign_in_offered(
                        Some(id),
                        option_env!("SOLSTONE_GMAIL_SIGN_IN_OFFERED") == Some("1")
                    )
                );
            }
            None => assert!(!compiled_sign_in_offered()),
        }
    }

    #[test]
    fn authorization_url_asks_only_for_view_only_mail() {
        let url = authorization_url(
            "client.apps.googleusercontent.com",
            "http://127.0.0.1:9/callback",
            "state-1",
            "challenge-1",
            None,
        );
        assert!(url.starts_with(AUTH_URL));
        assert!(url.contains("scope=https%3A%2F%2Fwww.googleapis.com%2Fauth%2Fgmail.readonly"));
        assert!(!url.to_ascii_lowercase().contains("openid"));
        assert!(!url.contains("userinfo"));
        assert!(!url.contains("email"));
        assert!(url.contains("access_type=offline"));
        assert!(url.contains("prompt=consent"));
        assert!(url.contains("include_granted_scopes=false"));
        assert!(url.contains("code_challenge_method=S256"));
        assert!(!url.contains("solstone.app"));
        assert!(!url.contains("login_hint"));
        let hinted = authorization_url(
            "client.apps.googleusercontent.com",
            "http://127.0.0.1:9/callback",
            "state-1",
            "challenge-1",
            Some("maya@example.com"),
        );
        assert!(hinted.contains("login_hint=maya%40example.com"));
    }

    #[test]
    fn token_post_includes_the_secret_only_when_one_was_given() {
        let with_secret = token_exchange_request(
            &GoogleClient {
                id: "client".into(),
                secret: Some("secret-marker".into()),
            },
            "http://127.0.0.1:9/callback",
            "code-1",
            "verifier-1",
        );
        let without = token_exchange_request(
            &GoogleClient {
                id: "client".into(),
                secret: None,
            },
            "http://127.0.0.1:9/callback",
            "code-1",
            "verifier-1",
        );
        assert_eq!(with_secret.url, TOKEN_URL);
        let body = String::from_utf8(with_secret.body.unwrap()).unwrap();
        assert!(body.contains("client_secret=secret-marker"));
        let plain = String::from_utf8(without.body.unwrap()).unwrap();
        assert!(!plain.contains("client_secret"));
        assert!(classify_request("POST", TOKEN_URL).is_ok());
    }

    #[test]
    fn allowlist_refuses_mutation_and_other_hosts() {
        assert!(
            classify_request(
                "GET",
                "https://gmail.googleapis.com/gmail/v1/users/me/profile"
            )
            .is_ok()
        );
        assert!(
            classify_request(
                "GET",
                "https://gmail.googleapis.com/gmail/v1/users/me/messages?q=a"
            )
            .is_ok()
        );
        assert!(
            classify_request(
                "POST",
                "https://gmail.googleapis.com/gmail/v1/users/me/messages/send"
            )
            .is_err()
        );
        assert!(
            classify_request(
                "POST",
                "https://gmail.googleapis.com/gmail/v1/users/me/messages/abc/modify"
            )
            .is_err()
        );
        assert!(
            classify_request(
                "POST",
                "https://gmail.googleapis.com/gmail/v1/users/me/messages/abc/trash"
            )
            .is_err()
        );
        assert!(
            classify_request(
                "DELETE",
                "https://gmail.googleapis.com/gmail/v1/users/me/messages/abc"
            )
            .is_err()
        );
        assert!(classify_request("GET", "https://go.solstone.app/callback").is_err());
        assert!(classify_request("GET", "https://oauth2.googleapis.com/token").is_err());
        assert!(classify_request("POST", "https://accounts.google.com/o/oauth2/v2/auth").is_err());
    }

    #[test]
    fn msgid_round_trip_matches_decimal_imap_keys() {
        assert_eq!(msgid_hex("1002").as_deref(), Some("3ea"));
        assert_eq!(msgid_decimal("3ea").as_deref(), Some("1002"));
        assert_eq!(
            msgid_decimal(&msgid_hex("1278455344230334865").unwrap()).as_deref(),
            Some("1278455344230334865")
        );
    }

    fn signed_in_tokens() -> StoredGmailTokens {
        StoredGmailTokens {
            access_token: "access-secret-marker".into(),
            refresh_token: Some("refresh-secret-marker".into()),
            expires_at_ms: Some(1_900_000_000_000),
            account: "maya@example.com".into(),
        }
    }

    fn tree_contains(dir: &Path, needle: &[u8]) -> bool {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return false;
        };
        entries.filter_map(std::result::Result::ok).any(|entry| {
            let path = entry.path();
            if path.is_dir() {
                tree_contains(&path, needle)
            } else {
                std::fs::read(&path)
                    .is_ok_and(|bytes| bytes.windows(needle.len()).any(|w| w == needle))
            }
        })
    }

    #[test]
    fn the_journal_keeps_a_gmail_sign_in_sealed_and_never_in_journal_json() {
        let dir = tempfile::tempdir().unwrap();
        let store = CustodyGmailTokenStore::new(dir.path());
        assert!(store.load().unwrap().is_none());
        store.store(&signed_in_tokens()).unwrap();
        let loaded = store.load().unwrap().unwrap();
        assert_eq!(loaded.account, "maya@example.com");
        assert_eq!(
            loaded.refresh_token.as_deref(),
            Some("refresh-secret-marker")
        );
        assert!(dir.path().join(GMAIL_SIGN_IN_REL).is_file());
        assert!(!dir.path().join("config/journal.json").exists());
        assert!(!tree_contains(dir.path(), b"refresh-secret-marker"));
        assert!(!tree_contains(dir.path(), b"access-secret-marker"));
        store.clear().unwrap();
        assert!(store.load().unwrap().is_none());
        assert!(!dir.path().join(GMAIL_SIGN_IN_REL).exists());
    }

    #[test]
    fn a_gmail_sign_in_this_computer_cannot_open_asks_for_a_fresh_one() {
        let dir = tempfile::tempdir().unwrap();
        let store = CustodyGmailTokenStore::new(dir.path());
        store.store(&signed_in_tokens()).unwrap();
        // A restored or moved journal: the sealed sign-in is here, its key is not.
        std::fs::remove_file(dir.path().join(solstone_core_sign_in_custody::KEY_FILE)).unwrap();
        assert!(matches!(store.load(), Err(EmailError::GmailSignInNeeded)));
        let err = GmailApiSource::new(
            ScriptedHttp {
                trouble: Arc::default(),
                raw_limits: Arc::default(),
                fixtures: Vec::new(),
                urls: Arc::default(),
                token_bodies: Arc::default(),
                status_override: Arc::default(),
                choice_root: dir.path().to_path_buf(),
                early_body_reads: Arc::default(),
            },
            store,
            dir.path(),
            "maya@example.com",
            GoogleClient {
                id: "fixture-client".into(),
                secret: None,
            },
        )
        .unwrap_err();
        assert_eq!(err.attention_reason(), Some("gmail_sign_in_needed"));

        let empty = tempfile::tempdir().unwrap();
        let err = GmailApiSource::new(
            ScriptedHttp {
                trouble: Arc::default(),
                raw_limits: Arc::default(),
                fixtures: Vec::new(),
                urls: Arc::default(),
                token_bodies: Arc::default(),
                status_override: Arc::default(),
                choice_root: empty.path().to_path_buf(),
                early_body_reads: Arc::default(),
            },
            CustodyGmailTokenStore::new(empty.path()),
            empty.path(),
            "maya@example.com",
            GoogleClient {
                id: "fixture-client".into(),
                secret: None,
            },
        )
        .unwrap_err();
        assert_eq!(err.attention_reason(), Some("gmail_sign_in_needed"));
    }

    #[test]
    fn only_a_structure_read_with_the_header_mask_may_read_a_message_without_bodies() {
        let base = "https://gmail.googleapis.com/gmail/v1/users/me/messages/abc";
        let structure = format!("{base}?format=full&fields={}", structure_fields_query());
        assert_eq!(
            classify_request("GET", &structure).unwrap(),
            "GET messages.structure"
        );
        assert!(!reads_bodies("GET messages.structure"));
        assert_eq!(
            classify_request("GET", &format!("{base}?format=minimal")).unwrap(),
            "GET messages.labels"
        );
        assert!(reads_bodies(
            classify_request("GET", &format!("{base}?format=raw")).unwrap()
        ));
        assert!(classify_request("GET", &format!("{base}?format=full")).is_err());
        assert!(classify_request("GET", &format!("{base}?format=full&fields=payload")).is_err());
        assert!(!structure_fields().contains("data"));
    }

    #[test]
    fn a_structure_read_rebuilds_the_mime_tree_a_whole_message_gives() {
        let raw = "Message-ID: <r@example.com>\r\nFrom: Maya <maya@example.com>\r\nTo: Casey <casey@example.com>\r\nSubject: Re: plan\r\nContent-Type: multipart/mixed; boundary=\"b\"\r\n\r\n--b\r\nContent-Type: multipart/alternative; boundary=\"c\"\r\n\r\n--c\r\nContent-Type: text/plain; charset=utf-8\r\n\r\nhello\r\n--c\r\nContent-Type: text/calendar; method=REQUEST\r\n\r\nBEGIN:VCALENDAR\r\n--c--\r\n--b\r\nContent-Type: application/pdf; name=\"a.pdf\"\r\nContent-Disposition: attachment; filename*=UTF-8''r%C3%A9sum%C3%A9.pdf\r\nContent-Transfer-Encoding: base64\r\n\r\nJVBERi0xLjQK\r\n--b\r\nContent-Type: message/rfc822\r\n\r\nSubject: inner\r\n\r\nbody\r\n--b--\r\n";
        let parsed = MessageParser::default().parse(raw.as_bytes()).unwrap();
        let whole = headers::tree(&parsed);
        let rebuilt = structure_tree(&structure_payload(&parsed, 0));
        type Shape = (Vec<u32>, String, Option<String>, Option<String>);
        fn shape(part: &Part, out: &mut Vec<Shape>) {
            out.push((
                part.path.clone(),
                part.mime.clone(),
                part.filename.clone(),
                part.method.clone(),
            ));
            for child in &part.children {
                shape(child, out);
            }
        }
        let (mut a, mut b) = (Vec::new(), Vec::new());
        shape(&whole, &mut a);
        shape(&rebuilt, &mut b);
        assert_eq!(a, b);
        let mut header = Header {
            tree: rebuilt,
            ..Header::default()
        };
        assert!(header.has_forwarded_rfc822());
        let names = header.attachment_names();
        assert!(names.contains(&"résumé.pdf".to_owned()), "{names:?}");
        assert_eq!(
            names,
            Header {
                tree: whole,
                ..Header::default()
            }
            .attachment_names()
        );
        header.tree =
            structure_tree(&json!({"mimeType": "text/plain", "headers": [], "body": {"size": 4}}));
        assert_eq!(header.tree.path, vec![1]);
    }

    #[test]
    fn withdrawal_is_an_exact_form_post_with_an_access_token_fallback() {
        struct Recorder(Mutex<Vec<Vec<u8>>>);
        impl OAuthHttpClient for Recorder {
            fn send(
                &self,
                request: &HttpRequest,
            ) -> std::result::Result<HttpResponse, SsrfFetchError> {
                assert_eq!(request.method.as_str(), "POST");
                assert_eq!(request.url, REVOKE_URL);
                assert_eq!(request.timeout, Duration::from_secs(5));
                self.0.lock().unwrap().push(request.body.clone().unwrap());
                Ok(HttpResponse {
                    status: 400,
                    headers: vec![],
                    body: vec![],
                })
            }
        }
        let http = Recorder(Mutex::default());
        withdraw(&http, Some("r+&="), "access");
        withdraw(&http, None, "access");
        withdraw(&http, None, "");
        assert_eq!(
            http.0.into_inner().unwrap(),
            [b"token=r%2B%26%3D".to_vec(), b"token=access".to_vec()]
        );
        assert!(classify_request("GET", REVOKE_URL).is_err());
        for suffix in ["/", "?token=x", "#x"] {
            assert!(classify_request("POST", &format!("{REVOKE_URL}{suffix}")).is_err());
        }
    }

    #[test]
    fn a_replaced_reader_cannot_refresh_or_list() {
        let mut reader = open_fixture(Path::new("."), "maya@example.com", vec![]).unwrap();
        let mut replacement = reader.store.load().unwrap().unwrap();
        replacement.refresh_token = Some("new".into());
        reader.store.store(&replacement).unwrap();
        reader.expires_at_ms = None;
        assert!(matches!(reader.ensure_token(), Err(EmailError::Busy)));
        assert!(matches!(reader.list_mailboxes(), Err(EmailError::Busy)));
        assert!(reader.http.urls.lock().unwrap().is_empty());
    }

    mod sizes;

    struct GoogleSteps(Mutex<std::collections::VecDeque<(&'static str, u16, Value)>>);

    impl OAuthHttpClient for GoogleSteps {
        fn send(&self, request: &HttpRequest) -> std::result::Result<HttpResponse, SsrfFetchError> {
            let verb = classify_request(request.method.as_str(), &request.url).unwrap();
            let (expected, status, body) = self
                .0
                .lock()
                .unwrap()
                .pop_front()
                .expect("unexpected request");
            assert_eq!(verb, expected);
            if status == 0 {
                return Err(SsrfFetchError::Deadline);
            }
            Ok(HttpResponse {
                status,
                ..json_response(body)
            })
        }
    }

    fn client() -> GoogleClient {
        GoogleClient {
            id: "fixture".into(),
            secret: None,
        }
    }

    #[test]
    fn gmail_retries_only_temporary_responses_with_increasing_delays() {
        for (status, body) in [
            (0, json!({})),
            (429, json!({})),
            (503, json!({})),
            (
                403,
                json!({"error":{"errors":[{"reason":"userRateLimitExceeded"}]}}),
            ),
        ] {
            let http = GoogleSteps(Mutex::new(
                [
                    ("GET profile", status, body.clone()),
                    ("GET profile", status, body),
                    (
                        "GET profile",
                        403,
                        json!({"error":{"errors":[{"reason":"insufficientPermissions"}]}}),
                    ),
                ]
                .into(),
            ));
            let mut waits = vec![];
            let response = send_with_backoff(
                &http,
                &mut WireAudit::default(),
                gmail_get("/gmail/v1/users/me/profile", "candidate"),
                |delay| waits.push(delay.as_secs()),
            )
            .unwrap();
            assert_eq!(response.status, 403);
            assert_eq!(waits, [1, 2]);
            assert!(http.0.lock().unwrap().is_empty());
        }
    }

    #[test]
    fn gmail_exhausted_refresh_quota_stays_transient() {
        let quota = (
            "POST token",
            403,
            json!({"error":{"status":"RESOURCE_EXHAUSTED"}}),
        );
        let http = GoogleSteps(Mutex::new([quota.clone(), quota.clone(), quota].into()));
        let response = send_with_backoff(
            &http,
            &mut WireAudit::default(),
            token_refresh_request(&client(), "refresh"),
            |_| {},
        )
        .unwrap();
        assert!(http.0.lock().unwrap().is_empty());
        assert!(matches!(
            parse_token_response(&response),
            Err(EmailError::RateLimited(_))
        ));
    }

    #[test]
    fn gmail_unidentified_candidate_cannot_revoke_a_held_account() {
        for token in [
            json!({"refresh_token":"orphan"}),
            json!({"access_token":"too-wide","scope":"https://mail.google.com/"}),
            json!({"access_token":"candidate"}),
        ] {
            for prior in [true, false] {
                let store = MemoryGmailTokenStore::new(prior.then(signed_in_tokens));
                let mut steps =
                    std::collections::VecDeque::from([("POST token", 200, token.clone())]);
                if token.get("access_token").is_some() && token.get("scope").is_none() {
                    steps.push_back(("GET profile", 200, json!({})));
                }
                if !prior {
                    steps.push_back(("POST revoke", 200, json!({})));
                }
                let http = GoogleSteps(Mutex::new(steps));
                assert!(
                    complete_loopback(
                        &http,
                        &store,
                        &client(),
                        "http://127.0.0.1:9001/callback",
                        "code",
                        "verifier"
                    )
                    .is_err()
                );
                assert_eq!(store.load().unwrap().is_some(), prior);
                assert!(http.0.lock().unwrap().is_empty());
            }
        }
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn gmail_loopback_retries_profile_without_replaying_consent() {
        let store = MemoryGmailTokenStore::new(Some(signed_in_tokens()));
        let http = GoogleSteps(Mutex::new(
            [
                ("POST token", 200, json!({"access_token":"candidate"})),
                ("GET profile", 503, json!({})),
                (
                    "GET profile",
                    200,
                    json!({"emailAddress":"maya@example.com"}),
                ),
            ]
            .into(),
        ));
        complete_loopback(
            &http,
            &store,
            &client(),
            "http://127.0.0.1:9001/callback",
            "code",
            "verifier",
        )
        .unwrap();
        let held = store.load().unwrap().unwrap();
        assert_eq!(held.access_token, "candidate");
        assert_eq!(held.refresh_token, signed_in_tokens().refresh_token);
        assert!(http.0.lock().unwrap().is_empty());
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn gmail_refresh_and_listing_retry_once_per_request_inside_reconnecting_reader() {
        let dir = tempfile::tempdir().unwrap();
        let mut old = signed_in_tokens();
        old.expires_at_ms = None;
        let store = MemoryGmailTokenStore::new(Some(old));
        let http = GoogleSteps(Mutex::new(
            [
                ("POST token", 503, json!({})),
                ("POST token", 200, json!({"access_token":"renewed"})),
                ("GET messages.list", 429, json!({})),
                ("GET messages.list", 200, json!({"messages":[{"id":"a1"}]})),
                ("GET messages.list", 503, json!({})),
                ("GET messages.list", 503, json!({})),
                ("GET messages.list", 503, json!({})),
            ]
            .into(),
        ));
        let source = GmailApiSource::new(
            http,
            store.clone(),
            dir.path(),
            "maya@example.com",
            client(),
        )
        .unwrap();
        let mut reader = crate::imap::ReconnectingImapSource::with_initial(
            Box::new(source),
            || panic!("restarted a complete Gmail list"),
            crate::imap::DEFAULT_RECONNECT_RETRIES,
            Duration::ZERO,
        );
        assert_eq!(reader.list_mailboxes().unwrap()[0].exists, 1);
        assert_eq!(store.load().unwrap().unwrap().access_token, "renewed");
        let err = reader.list_mailboxes().unwrap_err();
        assert!(err.is_transient());
        assert_eq!(err.attention_reason(), None);
        assert_eq!(reader.wire_audit().commands, 7);
    }

    #[test]
    fn gmail_rejects_wider_refresh_before_writing_or_reading() {
        let mut old = signed_in_tokens();
        old.expires_at_ms = None;
        let store = MemoryGmailTokenStore::new(Some(old));
        let http = GoogleSteps(Mutex::new(
            [(
                "POST token",
                200,
                json!({"access_token":"too-wide","scope":"https://mail.google.com/"}),
            )]
            .into(),
        ));
        let dir = tempfile::tempdir().unwrap();
        let mut reader = GmailApiSource::new(
            http,
            store.clone(),
            dir.path(),
            "maya@example.com",
            client(),
        )
        .unwrap();
        assert!(matches!(
            reader.list_mailboxes(),
            Err(EmailError::GmailSignInStopped)
        ));
        assert_eq!(
            store.load().unwrap().unwrap().access_token,
            signed_in_tokens().access_token
        );
    }

    #[test]
    fn stopped_sign_in_names_its_attention_reason() {
        let Err(err) = parse_token_response(&HttpResponse {
            status: 400,
            headers: vec![],
            body: br#"{"error":"invalid_grant"}"#.to_vec(),
        }) else {
            panic!("accepted a revoked grant")
        };
        assert_eq!(err.code(), "gmail_sign_in_stopped");
        assert_eq!(err.attention_reason(), Some("gmail_sign_in_stopped"));
        assert!(!err.is_transient());
    }

    /// Reads one existing message. `make ci` skips it.
    ///
    /// `SOLSTONE_GMAIL_CLIENT_FILE` is a JSON object with `client_id` and an
    /// optional `client_secret`. `SOLSTONE_GMAIL_AUTH_URL_FILE` is where the
    /// authorization URL is written. A browser on this same machine has to
    /// finish consent. The test prints whether the token call needed the
    /// secret, the list status, and whether the known body needle was present.
    #[test]
    #[ignore = "live Gmail read; needs SOLSTONE_GMAIL_CLIENT_FILE and a browser on this machine"]
    fn gmail_api_live_read_finds_the_existing_message() {
        let client_path =
            std::env::var("SOLSTONE_GMAIL_CLIENT_FILE").expect("SOLSTONE_GMAIL_CLIENT_FILE");
        let url_path =
            std::env::var("SOLSTONE_GMAIL_AUTH_URL_FILE").expect("SOLSTONE_GMAIL_AUTH_URL_FILE");
        let parsed: Value =
            serde_json::from_str(&std::fs::read_to_string(&client_path).expect("client file"))
                .expect("client json");
        let client_id = parsed
            .get("client_id")
            .and_then(Value::as_str)
            .filter(|id| !id.is_empty())
            .expect("client_id")
            .to_owned();
        let secret = parsed
            .get("client_secret")
            .and_then(Value::as_str)
            .filter(|secret| !secret.is_empty())
            .map(str::to_owned);

        let verifier = random_token(32).expect("verifier");
        let state = random_token(16).expect("state");
        let challenge = code_challenge_s256(&verifier);
        let spec = LoopbackBindSpec::ephemeral(LoopbackHost::Ipv4Loopback, "/callback");
        let bound =
            solstone_core_oauth::callback::LoopbackListener::bind(&spec).expect("loopback bind");
        let redirect = bound.redirect_uri().to_owned();
        let url = authorization_url(&client_id, &redirect, &state, &challenge, None);
        #[cfg(unix)]
        {
            use std::io::Write;
            use std::os::unix::fs::OpenOptionsExt;
            let mut file = std::fs::OpenOptions::new()
                .create(true)
                .write(true)
                .truncate(true)
                .mode(0o600)
                .open(&url_path)
                .expect("auth url file");
            file.write_all(url.as_bytes()).expect("write auth url");
        }
        #[cfg(not(unix))]
        std::fs::write(&url_path, url.as_bytes()).expect("write auth url");

        let policy = CallbackPolicy::new(&state, &redirect);
        let cancel = AtomicBool::new(false);
        let delivery =
            receive_loopback_callback(&bound, &policy, Duration::from_secs(180), &cancel)
                .expect("loopback callback");
        let code = match delivery.outcome {
            CallbackOutcome::Accepted(callback) => callback.code,
            _ => panic!("google did not grant access"),
        };

        let http = SsrfHttpsClient::new();
        let mut audit = WireAudit::default();
        let without = GoogleClient {
            id: client_id.clone(),
            secret: None,
        };
        let first = token_exchange_request(&without, &redirect, &code, &verifier);
        let first = send_allowed(&http, &mut audit, first).expect("token post");
        let (response, secret_required) = if first.status == 200 {
            (first, false)
        } else if extract_oauth_error_code(&first.body).as_deref() == Some("invalid_client") {
            let with = GoogleClient {
                id: client_id.clone(),
                secret: secret.clone(),
            };
            let second = token_exchange_request(&with, &redirect, &code, &verifier);
            (
                send_allowed(&http, &mut audit, second).expect("token post with secret"),
                true,
            )
        } else {
            (first, false)
        };
        let exchanged = parse_token_response(&response).expect("token response");
        let account =
            fetch_profile_address(&http, &mut audit, &exchanged.access_token).expect("profile");
        let store = MemoryGmailTokenStore::new(Some(StoredGmailTokens {
            access_token: exchanged.access_token,
            refresh_token: exchanged.refresh_token,
            expires_at_ms: exchanged.expires_at_ms,
            account: account.clone(),
        }));
        let root = tempfile::tempdir().expect("temp journal");
        let mut source = GmailApiSource::new(
            http,
            store,
            root.path(),
            &account,
            GoogleClient {
                id: client_id,
                secret,
            },
        )
        .expect("reader");
        let ids = source.list_ids("-in:trash -in:spam").expect("message list");
        println!("secret_required={secret_required}");
        println!("list_status=200");
        let mut found = false;
        for (hex, _) in ids.iter().take(20) {
            let got = source
                .api_get(
                    &format!("/gmail/v1/users/me/messages/{hex}?format=raw"),
                    message_get,
                )
                .expect("message get");
            if got.status != 200 {
                continue;
            }
            let body: Value = serde_json::from_slice(&got.body).expect("message json");
            let raw = body.get("raw").and_then(Value::as_str).unwrap_or("");
            let bytes = base64url_decode(raw).unwrap_or_default();
            if String::from_utf8_lossy(&bytes).contains("pmread-261128-k4m9") {
                found = true;
                break;
            }
        }
        println!("needle={found}");
        assert!(
            found,
            "existing test message was not in the first listed page"
        );
    }

    #[test]
    fn gmail_http_error_distinguishes_auth_revocation_from_rate_limits() {
        let revoked_403 = br#"{"error":{"code":403,"status":"PERMISSION_DENIED","errors":[{"reason":"insufficientPermissions"}]}}"#;
        assert!(matches!(
            classify_gmail_http_error(403, revoked_403, "rate", "proto"),
            EmailError::GmailSignInStopped
        ));
        let rate_403 = br#"{"error":{"code":403,"errors":[{"reason":"userRateLimitExceeded"}]}}"#;
        assert!(matches!(
            classify_gmail_http_error(403, rate_403, "rate", "proto"),
            EmailError::RateLimited(_)
        ));
        assert!(matches!(
            classify_gmail_http_error(401, b"{}", "rate", "proto"),
            EmailError::GmailSignInStopped
        ));
        assert!(matches!(
            classify_gmail_http_error(429, b"{}", "rate", "proto"),
            EmailError::RateLimited(_)
        ));
        assert!(matches!(
            classify_gmail_http_error(503, b"{}", "rate", "proto"),
            EmailError::Unreachable(_)
        ));
    }
}

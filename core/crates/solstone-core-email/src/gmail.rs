// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Read-only Gmail API source.
//!
//! Implements [`ImapSource`] so scan, selection, attachments, and mailbox
//! deletion stay on the shared path. The only Google scope is `gmail.readonly`.
//! The account address comes from the Gmail profile call. Tokens go through
//! [`GmailTokenStore`]; the shipping store refuses to write them.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use jiff::Timestamp;
use mail_parser::{Message, MessageParser, PartType};
use serde::{Deserialize, Serialize};
use serde_json::Value;
#[cfg(test)]
use serde_json::json;
use solstone_core_journal_io::atomic::{AtomicWriteOptions, atomic_replace};
use solstone_core_oauth::callback::{
    CallbackOutcome, CallbackPolicy, LoopbackBindSpec, LoopbackHost, receive_loopback_callback,
};
use solstone_core_oauth::ssrf::{HttpRequest, HttpResponse, OAuthHttpClient, SsrfHttpsClient};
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
use crate::store::{self, ImapConnectionConfig};

pub const GMAIL_READONLY_SCOPE: &str = "https://www.googleapis.com/auth/gmail.readonly";
pub const AUTH_URL: &str = "https://accounts.google.com/o/oauth2/v2/auth";
pub const TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
pub const GMAIL_API_ORIGIN: &str = "https://gmail.googleapis.com";
pub const ALL_MAIL_NAME: &str = "[Gmail]/All Mail";

const LIST_PAGE: u32 = 100;
const EXPIRY_SKEW_MS: i64 = 60_000;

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

/// Where a Gmail sign-in is kept. The shipping store refuses to persist.
pub trait GmailTokenStore: Send {
    fn load(&self) -> Result<Option<StoredGmailTokens>>;
    fn store(&self, tokens: &StoredGmailTokens) -> Result<()>;
    fn clear(&self) -> Result<()>;
}

/// Shipping store. A release cannot write a token file and cannot finish sign-in.
#[derive(Clone, Copy, Debug, Default)]
pub struct UnavailableGmailTokenStore;

impl GmailTokenStore for UnavailableGmailTokenStore {
    fn load(&self) -> Result<Option<StoredGmailTokens>> {
        Ok(None)
    }

    fn store(&self, _tokens: &StoredGmailTokens) -> Result<()> {
        Err(EmailError::Storage(
            "gmail sign-in is not kept on this journal yet".into(),
        ))
    }

    fn clear(&self) -> Result<()> {
        Ok(())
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
#[must_use]
pub fn authorization_url(
    client_id: &str,
    redirect_uri: &str,
    state: &str,
    code_challenge: &str,
) -> String {
    let mut query = BTreeMap::new();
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

/// Classify one outbound request. Anything outside the read-only allowlist is refused.
pub fn classify_request(method: &str, url: &str) -> Result<&'static str> {
    let (url_main, _query) = url.split_once('?').unwrap_or((url, ""));
    if url_main.contains("solstone.app") || url.contains("access_token=") {
        return Err(EmailError::ReadOnlyGuard("refused request host".into()));
    }
    let method = method.to_ascii_uppercase();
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
        ["messages", _id] => "GET messages.get",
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

/// Accept a grant only when its scope is exactly `gmail.readonly`, then store it.
pub fn accept_granted_tokens<S: GmailTokenStore>(
    store: &S,
    tokens: &StoredGmailTokens,
    scope: &str,
) -> Result<()> {
    let scopes: Vec<&str> = scope.split_whitespace().filter(|s| !s.is_empty()).collect();
    if scopes.len() != 1 || scopes[0] != GMAIL_READONLY_SCOPE {
        return Err(EmailError::ReadOnlyGuard(
            "google granted a scope other than view-only mail".into(),
        ));
    }
    store.store(tokens)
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
    let url = authorization_url(&client.id, redirect, &state, &challenge);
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
    let mut audit = WireAudit::default();
    let exchanged = exchange_code(http, &mut audit, client, redirect, &code, &verifier)?;
    let email = fetch_profile_address(http, &mut audit, &exchanged.access_token)?;
    let stored = StoredGmailTokens {
        access_token: exchanged.access_token,
        refresh_token: exchanged.refresh_token,
        expires_at_ms: exchanged.expires_at_ms,
        account: email.clone(),
    };
    accept_granted_tokens(store, &stored, &exchanged.scope)?;
    Ok(email)
}

struct ExchangedTokens {
    access_token: String,
    refresh_token: Option<String>,
    expires_at_ms: Option<i64>,
    scope: String,
}

fn exchange_code<H: OAuthHttpClient>(
    http: &H,
    audit: &mut WireAudit,
    client: &GoogleClient,
    redirect: &str,
    code: &str,
    verifier: &str,
) -> Result<ExchangedTokens> {
    let request = token_exchange_request(client, redirect, code, verifier);
    let response = send_allowed(http, audit, request)?;
    parse_token_response(&response)
}

fn parse_token_response(response: &HttpResponse) -> Result<ExchangedTokens> {
    if response.status == 400 || response.status == 401 {
        let code = extract_oauth_error_code(&response.body).unwrap_or_default();
        if code == "invalid_grant" {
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

fn fetch_profile_address<H: OAuthHttpClient>(
    http: &H,
    audit: &mut WireAudit,
    access_token: &str,
) -> Result<String> {
    let request = gmail_get("/gmail/v1/users/me/profile", access_token);
    let response = send_allowed(http, audit, request)?;
    if response.status != 200 {
        return Err(EmailError::Protocol("gmail profile was refused".into()));
    }
    let body: Value = serde_json::from_slice(&response.body)
        .map_err(|_| EmailError::Protocol("gmail profile was not json".into()))?;
    body.get("emailAddress")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .ok_or_else(|| EmailError::Protocol("gmail profile had no address".into()))
}

fn gmail_get(path_and_query: &str, access_token: &str) -> HttpRequest {
    HttpRequest::get(format!("{GMAIL_API_ORIGIN}{path_and_query}"))
        .with_header("Authorization", format!("Bearer {access_token}"))
        .with_header("Accept", "application/json")
}

fn send_allowed<H: OAuthHttpClient>(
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
        "GET messages.list" | "GET profile" | "GET labels.list"
    ) {
        audit.header_requests = audit.header_requests.saturating_add(1);
    }
    if matches!(verb, "GET messages.get" | "GET attachments.get") {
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

struct CachedMessage {
    raw: Vec<u8>,
    label_ids: Vec<String>,
    thread_hex: String,
    internal_ms: Option<i64>,
    size: u64,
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
    cache: HashMap<String, CachedMessage>,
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
        let loaded = store.load()?.ok_or_else(|| {
            EmailError::Storage("gmail sign-in is not kept on this journal".into())
        })?;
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
            cache: HashMap::new(),
        })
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
            return Err(EmailError::Storage(
                "gmail sign-in is not kept on this journal".into(),
            ));
        };
        let request = token_refresh_request(&self.client, &refresh);
        let response = send_allowed(&self.http, &mut self.audit, request)?;
        let exchanged = parse_token_response(&response)?;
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
        // A shipping store refuses. Keep the refreshed token in memory for this process.
        let _ = self.store.store(&stored);
        Ok(())
    }

    fn api_get(&mut self, path_and_query: &str) -> Result<HttpResponse> {
        self.ensure_token()?;
        let request = gmail_get(path_and_query, &self.access_token);
        let response = send_allowed(&self.http, &mut self.audit, request)?;
        if response.status == 401 {
            self.expires_at_ms = Some(0);
            self.ensure_token()?;
            let request = gmail_get(path_and_query, &self.access_token);
            return send_allowed(&self.http, &mut self.audit, request);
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
            let response = self.api_get(&path)?;
            if response.status == 429 {
                return Err(EmailError::RateLimited("gmail limited the list".into()));
            }
            if response.status != 200 {
                return Err(EmailError::Protocol("gmail list was refused".into()));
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

    fn fetch_message(&mut self, hex_id: &str) -> Result<Option<CachedMessage>> {
        if let Some(hit) = self.cache.get(hex_id) {
            return Ok(Some(hit.clone()));
        }
        let path = format!(
            "/gmail/v1/users/me/messages/{}?format=raw",
            solstone_core_oauth::percent_encode(hex_id)
        );
        let response = self.api_get(&path)?;
        if response.status == 404 {
            return Ok(None);
        }
        if response.status == 429 {
            return Err(EmailError::RateLimited("gmail limited a read".into()));
        }
        if response.status != 200 {
            return Err(EmailError::Protocol("gmail message was refused".into()));
        }
        let body: Value = serde_json::from_slice(&response.body)
            .map_err(|_| EmailError::Protocol("gmail message was not json".into()))?;
        let raw_b64 = body.get("raw").and_then(Value::as_str).unwrap_or("");
        let raw = base64url_decode(raw_b64)
            .ok_or_else(|| EmailError::Protocol("gmail message raw was not base64".into()))?;
        let label_ids = body
            .get("labelIds")
            .and_then(Value::as_array)
            .map(|rows| {
                rows.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default();
        let thread_hex = body
            .get("threadId")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        let internal_ms = body
            .get("internalDate")
            .and_then(Value::as_str)
            .and_then(|s| s.parse().ok());
        let size = body
            .get("sizeEstimate")
            .and_then(Value::as_u64)
            .unwrap_or_else(|| u64::try_from(raw.len()).unwrap_or(0));
        let cached = CachedMessage {
            raw,
            label_ids,
            thread_hex,
            internal_ms,
            size,
        };
        self.cache.insert(hex_id.to_owned(), cached.clone());
        Ok(Some(cached))
    }

    fn header_for(
        &mut self,
        mailbox: &MailboxInfo,
        uid: u32,
        hex_id: &str,
    ) -> Result<Option<Header>> {
        let Some(message) = self.fetch_message(hex_id)? else {
            return Ok(None);
        };
        Ok(Some(header_from_message(mailbox, uid, hex_id, &message)))
    }
}

impl Clone for CachedMessage {
    fn clone(&self) -> Self {
        Self {
            raw: self.raw.clone(),
            label_ids: self.label_ids.clone(),
            thread_hex: self.thread_hex.clone(),
            internal_ms: self.internal_ms,
            size: self.size,
        }
    }
}

fn header_from_message(
    mailbox: &MailboxInfo,
    uid: u32,
    hex_id: &str,
    message: &CachedMessage,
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
    if let Some(parsed) = MessageParser::default().parse(&message.raw) {
        headers::fill(&mut header, &parsed);
        header.tree = headers::tree(&parsed);
    }
    header.key = header.compute_stable_key();
    header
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
    fn list_mailboxes(&mut self) -> Result<Vec<MailboxInfo>> {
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
            let Some(message) = self.fetch_message(&hex_id)? else {
                out.push(None);
                continue;
            };
            let text = MessageParser::default()
                .parse(&message.raw)
                .and_then(|parsed| headers::leaf_text(&parsed, &part.path));
            out.push(text);
        }
        Ok(out)
    }

    fn fetch_attachment(
        &mut self,
        header: &Header,
        part: &Part,
        max_encoded: usize,
        max_decoded: usize,
    ) -> Result<Option<Vec<u8>>> {
        let Some(hex_id) = header.gm_msgid.as_deref().and_then(msgid_hex) else {
            return Ok(None);
        };
        let Some(message) = self.fetch_message(&hex_id)? else {
            return Ok(None);
        };
        if message.raw.len() > max_encoded && max_encoded > 0 && message.raw.len() > max_decoded {
            return Err(EmailError::InvalidInput(
                "attachment is larger than the allowed size".into(),
            ));
        }
        let Some(parsed) = MessageParser::default().parse(&message.raw) else {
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
            match self.fetch_message(&hex_id) {
                Ok(Some(message)) => {
                    statuses.insert(item.key.clone(), status_for_labels(&message.label_ids));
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

/// Open the shipping Gmail API reader. It cannot keep a token, so sign-in does not finish.
pub fn open_live(root: &Path, cfg: &ImapConnectionConfig) -> Result<Box<dyn ImapSource + Send>> {
    let client = compiled_google_client()
        .ok_or_else(|| EmailError::Storage("gmail sign-in is not kept on this journal".into()))?;
    let source = GmailApiSource::new(
        SsrfHttpsClient::new(),
        UnavailableGmailTokenStore,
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

#[cfg(test)]
pub(crate) struct ScriptedHttp {
    fixtures: Vec<GmailFixture>,
    urls: Arc<Mutex<Vec<String>>>,
    token_bodies: Arc<Mutex<Vec<String>>>,
    status_override: Arc<Mutex<Option<u16>>>,
}

#[cfg(test)]
impl OAuthHttpClient for ScriptedHttp {
    fn send(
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
            return Ok(message_response(&self.fixtures, hex_id));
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
fn json_response(payload: Value) -> HttpResponse {
    HttpResponse {
        status: 200,
        headers: Vec::new(),
        body: payload.to_string().into_bytes(),
    }
}

#[cfg(test)]
fn message_response(fixtures: &[GmailFixture], hex_id: &str) -> HttpResponse {
    let Some(fixture) = fixtures.iter().find(|fixture| fixture.hex_id == hex_id) else {
        return HttpResponse {
            status: 404,
            headers: Vec::new(),
            body: br#"{"error":{"code":404,"status":"NOT_FOUND"}}"#.to_vec(),
        };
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
        fixtures,
        urls: Arc::new(Mutex::new(Vec::new())),
        token_bodies: Arc::new(Mutex::new(Vec::new())),
        status_override: Arc::new(Mutex::new(None)),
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

    #[test]
    fn shipping_store_refuses_to_keep_a_token() {
        let store = UnavailableGmailTokenStore;
        assert!(store.load().unwrap().is_none());
        let err = store
            .store(&StoredGmailTokens {
                access_token: "access".into(),
                refresh_token: Some("refresh".into()),
                expires_at_ms: None,
                account: "maya@example.com".into(),
            })
            .unwrap_err();
        assert!(matches!(err, EmailError::Storage(_)));
        let dir = tempfile::tempdir().unwrap();
        assert!(dir.path().read_dir().unwrap().next().is_none());
    }

    #[test]
    fn extra_scope_is_refused_before_it_is_stored() {
        let store = MemoryGmailTokenStore::new(None);
        let tokens = StoredGmailTokens {
            access_token: "access".into(),
            refresh_token: None,
            expires_at_ms: None,
            account: "maya@example.com".into(),
        };
        assert!(accept_granted_tokens(&store, &tokens, GMAIL_READONLY_SCOPE).is_ok());
        assert!(accept_granted_tokens(&store, &tokens, "openid email").is_err());
        assert!(
            accept_granted_tokens(
                &store,
                &tokens,
                "https://www.googleapis.com/auth/gmail.readonly https://mail.google.com/"
            )
            .is_err()
        );
    }

    #[test]
    fn stopped_sign_in_names_its_attention_reason() {
        let err = EmailError::GmailSignInStopped;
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
        let url = authorization_url(&client_id, &redirect, &state, &challenge);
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
                .api_get(&format!("/gmail/v1/users/me/messages/{hex}?format=raw"))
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
}

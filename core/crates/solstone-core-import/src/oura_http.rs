// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Oura's HTTP transport, the journal's Oura settings, and token refresh.
//!
//! Oura's sign-in (its tokens, and the client secret of the owner's own Oura
//! app) is kept through the journal's sign-in store at `config/oura-sign-in.json`,
//! never in `config/journal.json`, which backups carry. The app's client id stays
//! in config. A refresh's answer is held in `config/oura-sign-in.json.renewal`
//! until the sign-in has it. A journal connected before the store existed has its
//! sign-in carried over on the first read.

use std::collections::BTreeMap;
use std::io::Read;
use std::path::Path;
use std::thread;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use solstone_core_journal_config::read_journal_config;
use solstone_core_journal_config_write::{JournalConfigMutation, mutate_journal_config};
use solstone_core_journal_io::{
    AtomicWriteOptions, FileLock, LockOptions, atomic_replace, create_directory_with_mode,
    hold_lock, hold_or_reuse_lock,
};
use solstone_core_sign_in_custody::Loaded;

use crate::{BodyIngestError, BodyIngestErrorKind};

pub const API_BASE: &str = "https://api.ouraring.com/v2/usercollection";
pub const TOKEN_URL: &str = "https://api.ouraring.com/oauth/token";

const MAX_RESPONSE_BYTES: u64 = 16 * 1024 * 1024;

pub struct HttpResponse {
    pub status: u16,
    pub body: String,
}

pub trait OuraHttp {
    fn get(
        &mut self,
        endpoint: &str,
        query: &BTreeMap<String, String>,
        authorization: &str,
    ) -> Result<HttpResponse, BodyIngestError>;

    fn post_form(
        &mut self,
        url: &str,
        form: &BTreeMap<String, String>,
    ) -> Result<HttpResponse, BodyIngestError>;

    fn backoff(&mut self, attempt: u32) {
        thread::sleep(Duration::from_secs(1_u64 << attempt.min(4)));
    }
}

pub struct LiveOuraHttp {
    agent: ureq::Agent,
}

impl LiveOuraHttp {
    fn new() -> Self {
        let timeout = Duration::from_secs(30);
        let config = solstone_core_https::agent_config()
            .http_status_as_error(false)
            .timeout_connect(Some(timeout))
            .timeout_recv_response(Some(timeout))
            .timeout_recv_body(Some(timeout))
            .timeout_global(Some(Duration::from_secs(90)))
            .build();
        Self {
            agent: ureq::Agent::new_with_config(config),
        }
    }

    pub fn token_response(
        response: ureq::http::Response<ureq::Body>,
    ) -> Result<HttpResponse, BodyIngestError> {
        let status = response.status().as_u16();
        if status != 200 {
            // The status alone decides whether to retry. An error body may be unreadable.
            return Ok(HttpResponse {
                status,
                body: String::new(),
            });
        }
        Self::response(response)
    }

    pub fn response(
        response: ureq::http::Response<ureq::Body>,
    ) -> Result<HttpResponse, BodyIngestError> {
        let status = response.status().as_u16();
        let mut reader = response
            .into_body()
            .into_reader()
            .take(MAX_RESPONSE_BYTES + 1);
        let mut bytes = Vec::new();
        reader
            .read_to_end(&mut bytes)
            .map_err(|_| failure(BodyIngestErrorKind::Source, "http_read"))?;
        if bytes.len() as u64 > MAX_RESPONSE_BYTES {
            return Err(failure(
                BodyIngestErrorKind::Source,
                "http_response_too_large",
            ));
        }
        let body = String::from_utf8(bytes)
            .map_err(|_| failure(BodyIngestErrorKind::Source, "http_utf8"))?;
        Ok(HttpResponse { status, body })
    }
}

impl OuraHttp for LiveOuraHttp {
    fn get(
        &mut self,
        endpoint: &str,
        query: &BTreeMap<String, String>,
        authorization: &str,
    ) -> Result<HttpResponse, BodyIngestError> {
        let url = format!("{API_BASE}/{endpoint}?{}", encode_form(query));
        let response = self
            .agent
            .get(&url)
            .header("Authorization", authorization)
            .header("Accept", "application/json")
            .call()
            .map_err(|_| failure(BodyIngestErrorKind::Source, "http_get"))?;
        Self::response(response)
    }

    fn post_form(
        &mut self,
        url: &str,
        form: &BTreeMap<String, String>,
    ) -> Result<HttpResponse, BodyIngestError> {
        let response = self
            .agent
            .post(url)
            .header("Accept", "application/json")
            .header("Content-Type", "application/x-www-form-urlencoded")
            .send(encode_form(form))
            .map_err(|_| failure(BodyIngestErrorKind::Source, "http_post"))?;
        Self::token_response(response)
    }
}

pub(crate) fn post_oura_token_form(
    form: &BTreeMap<String, String>,
) -> Result<Value, BodyIngestError> {
    let mut http = LiveOuraHttp::new();
    let response = http.post_form(TOKEN_URL, form)?;
    if response.status != 200 {
        return Err(failure(
            BodyIngestErrorKind::Source,
            "authorization_exchange",
        ));
    }
    serde_json::from_str(&response.body)
        .map_err(|_| failure(BodyIngestErrorKind::Source, "authorization_response"))
}

#[derive(Clone)]
pub struct OuraSettings {
    pub client_id: String,
    pub client_secret: Option<String>,
    pub access_token: String,
    pub refresh_token: String,
    pub token_type: String,
    pub timezone: String,
}

/// The token lock, held around a connect, a renewal and a carry-over.
const TOKEN_LOCK: &str = "imports/oura.json";

pub fn hold_oura_lock(journal: &Path) -> Result<FileLock, BodyIngestError> {
    create_directory_with_mode(&journal.join("imports"), 0o700)
        .map_err(|_| failure(BodyIngestErrorKind::Publication, "sync_lock"))?;
    hold_lock(
        journal.join(TOKEN_LOCK),
        LockOptions {
            mode: Some(0o600),
            ..LockOptions::default()
        },
    )
    .map_err(|_| failure(BodyIngestErrorKind::Publication, "sync_lock"))
}

/// Oura's sign-in, kept through the journal's sign-in store.
pub const SIGN_IN: &str = "config/oura-sign-in.json";
/// Durable attention state for permanent Oura sync stops (`auth`, `membership`).
/// Written atomically under `TOKEN_LOCK`; read lock-free.
pub const SYNC_STATE: &str = "imports/.oura-sync-state.json";

#[derive(Default, Serialize, Deserialize)]
struct SyncAttentionState {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    attention_code: Option<String>,
}

/// Read Oura's persisted sync attention code without taking any lock (safe on read-only trees).
///
/// Returns `Ok(None)` when absent or empty, `Ok(Some("auth" | "membership"))` for known
/// actionable stops, and `Err` when the state file exists but is unreadable or corrupt.
pub fn read_sync_attention(journal: &Path) -> Result<Option<String>, BodyIngestError> {
    let path = journal.join(SYNC_STATE);
    let bytes = match std::fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(_) => {
            return Err(failure(
                BodyIngestErrorKind::Source,
                "sync_state_unreadable",
            ));
        }
    };
    let parsed: SyncAttentionState = serde_json::from_slice(&bytes)
        .map_err(|_| failure(BodyIngestErrorKind::Source, "sync_state_unreadable"))?;
    Ok(parsed
        .attention_code
        .as_deref()
        .map(str::trim)
        .filter(|code| matches!(*code, "auth" | "membership"))
        .map(str::to_owned))
}

fn write_sync_attention_locked(journal: &Path, code: &str) -> Result<(), BodyIngestError> {
    if !matches!(code, "auth" | "membership") {
        return Ok(());
    }
    create_directory_with_mode(&journal.join("imports"), 0o700)
        .map_err(|_| failure(BodyIngestErrorKind::Publication, "sync_state_write"))?;
    let bytes = serde_json::to_vec_pretty(&SyncAttentionState {
        attention_code: Some(code.to_owned()),
    })
    .map_err(|_| failure(BodyIngestErrorKind::Publication, "sync_state_write"))?;
    atomic_replace(
        journal.join(SYNC_STATE),
        &bytes,
        AtomicWriteOptions { mode: Some(0o600) },
    )
    .map_err(|_| failure(BodyIngestErrorKind::Publication, "sync_state_write"))
}

pub(crate) fn clear_sync_attention_locked(journal: &Path) {
    let _ = std::fs::remove_file(journal.join(SYNC_STATE));
}

/// Record a permanent Oura sync attention code (`"auth"` or `"membership"`) under `TOKEN_LOCK`.
pub fn record_sync_attention(journal: &Path, code: &str) {
    if let Ok(_lock) = hold_oura_lock(journal) {
        let _ = write_sync_attention_locked(journal, code);
    }
}

/// Clear any persisted Oura sync attention state under `TOKEN_LOCK`.
pub fn clear_sync_attention(journal: &Path) {
    if !journal.join(SYNC_STATE).exists() {
        return;
    }
    if let Ok(_lock) = hold_oura_lock(journal) {
        clear_sync_attention_locked(journal);
    }
}

/// What the sign-in store keeps for Oura.
#[derive(Default, Serialize, Deserialize)]
struct SignIn {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    client_secret: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    tokens: Option<Value>,
}

enum Stored {
    Held(SignIn),
    /// Nothing kept, or nothing this computer can open: connect again.
    Absent,
    /// The OS key store is temporarily locked or unreachable.
    KeyStoreUnavailable,
    /// Reading the sign-in file itself failed with an I/O or custody storage error.
    StorageFailed,
}

fn load_sign_in(journal: &Path) -> Stored {
    match solstone_core_sign_in_custody::load(journal, SIGN_IN) {
        Ok(Loaded::Present(bytes)) => serde_json::from_slice(&bytes)
            .map(Stored::Held)
            .unwrap_or(Stored::Absent),
        Ok(Loaded::Absent | Loaded::Unopenable) => Stored::Absent,
        Ok(Loaded::Unavailable) => Stored::KeyStoreUnavailable,
        Err(_) => Stored::StorageFailed,
    }
}

/// Change the kept sign-in, starting from nothing when none can be opened here.
fn update_sign_in(journal: &Path, change: impl FnOnce(&mut SignIn)) -> Result<(), BodyIngestError> {
    let mut sign_in = match load_sign_in(journal) {
        Stored::Held(sign_in) => sign_in,
        Stored::Absent => SignIn::default(),
        Stored::KeyStoreUnavailable | Stored::StorageFailed => return Err(token_store()),
    };
    change(&mut sign_in);
    let bytes = serde_json::to_vec_pretty(&sign_in).map_err(|_| token_store())?;
    solstone_core_sign_in_custody::store(journal, SIGN_IN, &bytes).map_err(|_| token_store())
}

/// What config kept of the sign-in before the sign-in store.
#[derive(Default)]
struct InConfig {
    tokens: Option<Value>,
    client_secret: Option<String>,
}

impl InConfig {
    fn of(section: &Map<String, Value>) -> Self {
        Self {
            tokens: section
                .get("tokens")
                .filter(|tokens| tokens.is_object())
                .cloned(),
            client_secret: section
                .get("client_secret")
                .and_then(Value::as_str)
                .filter(|value| !value.is_empty())
                .map(str::to_owned),
        }
    }

    fn holds_any(&self) -> bool {
        self.tokens.is_some() || self.client_secret.is_some()
    }
}

fn oura_section(journal: &Path) -> Result<Map<String, Value>, BodyIngestError> {
    let read = read_journal_config(journal)
        .map_err(|_| failure(BodyIngestErrorKind::Source, "journal_config"))?;
    let config = read
        .config
        .ok_or_else(|| failure(BodyIngestErrorKind::Source, "journal_config_missing"))?;
    config
        .get("oura")
        .and_then(Value::as_object)
        .cloned()
        .ok_or_else(|| failure(BodyIngestErrorKind::Source, "oura_config_missing"))
}

/// Take out of config what it still holds of the sign-in, value for value.
fn forget_in_config(journal: &Path, kept: &InConfig) -> Result<(), BodyIngestError> {
    mutate_journal_config(
        journal,
        solstone_core_journal_config_write::LockOptions::default(),
        |config| {
            let mut changed = false;
            if let Some(section) = config.get_mut("oura").and_then(Value::as_object_mut) {
                if kept.tokens.is_some() && section.get("tokens") == kept.tokens.as_ref() {
                    section.remove("tokens");
                    changed = true;
                }
                if kept.client_secret.is_some()
                    && section.get("client_secret").and_then(Value::as_str)
                        == kept.client_secret.as_deref()
                {
                    section.remove("client_secret");
                    changed = true;
                }
            }
            JournalConfigMutation { changed, value: () }
        },
    )
    .map(|_| ())
    .map_err(|_| token_store())
}

/// Move a sign-in kept before the sign-in store into it: config's tokens and
/// app secret, and a held renewal at its old place. Config loses a value only
/// once the store has it. A sign-in the store already holds is newer than
/// config's copy and stays. The caller holds the token lock.
fn carry_over_locked(journal: &Path) -> Result<(), BodyIngestError> {
    let in_config = match oura_section(journal) {
        Ok(section) => InConfig::of(&section),
        Err(_) => InConfig::default(),
    };
    if in_config.holds_any() {
        update_sign_in(journal, |sign_in| {
            if sign_in.tokens.is_none() {
                sign_in.tokens.clone_from(&in_config.tokens);
            }
            if sign_in.client_secret.is_none() {
                sign_in.client_secret.clone_from(&in_config.client_secret);
            }
        })?;
        forget_in_config(journal, &in_config)?;
    }
    let old_hold = journal.join(OLD_RENEWAL_HOLD);
    match std::fs::read(&old_hold) {
        Ok(bytes) => {
            if !solstone_core_sign_in_custody::exists(journal, RENEWAL_HOLD) {
                solstone_core_sign_in_custody::store(journal, RENEWAL_HOLD, &bytes)
                    .map_err(|_| token_store())?;
            }
            let _ = std::fs::remove_file(&old_hold);
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        // Unreadable, it says nothing, as before.
        Err(_) => {
            let _ = std::fs::remove_file(&old_hold);
        }
    }
    Ok(())
}

/// Carry a sign-in kept before the sign-in store over, when the token lock is
/// free or already this thread's. Otherwise its holder, or a later read, does.
fn carry_over(journal: &Path) {
    if create_directory_with_mode(&journal.join("imports"), 0o700).is_err() {
        return;
    }
    let lock = hold_or_reuse_lock(
        journal.join(TOKEN_LOCK),
        LockOptions {
            timeout: Duration::ZERO,
            mode: Some(0o600),
            ..LockOptions::default()
        },
    );
    if let Ok(_lock) = lock
        && let Err(error) = carry_over_locked(journal)
    {
        log::warn!(
            "Oura's sign-in stays in the journal's settings for now: {}",
            error.stage()
        );
    }
}

/// Whether the owner has an app registration and a usable stored credential pair.
pub fn connection_status(journal: &Path) -> Result<(bool, bool), BodyIngestError> {
    let section = match oura_section(journal) {
        Ok(section) => section,
        Err(error)
            if matches!(
                error.stage(),
                "journal_config_missing" | "oura_config_missing"
            ) =>
        {
            return Ok((false, false));
        }
        Err(error) => return Err(error),
    };
    let registered = section
        .get("client_id")
        .and_then(Value::as_str)
        .is_some_and(|id| !id.is_empty());
    if !registered {
        return Ok((false, false));
    }
    let legacy = InConfig::of(&section);
    let stored = match load_sign_in(journal) {
        Stored::Held(value) => value,
        Stored::Absent => SignIn::default(),
        Stored::KeyStoreUnavailable if legacy.tokens.is_some() => SignIn::default(),
        Stored::KeyStoreUnavailable => {
            return Err(failure(BodyIngestErrorKind::Source, "sign_in_unavailable"));
        }
        Stored::StorageFailed if legacy.tokens.is_some() => SignIn::default(),
        Stored::StorageFailed => {
            return Err(failure(BodyIngestErrorKind::Source, "sign_in_storage"));
        }
    };
    let tokens = stored.tokens.or(legacy.tokens);
    let connected = tokens.as_ref().is_some_and(|tokens| {
        ["access_token", "refresh_token"].iter().all(|key| {
            tokens
                .get(*key)
                .and_then(Value::as_str)
                .is_some_and(|value| !value.is_empty())
        })
    });
    Ok((registered, registered && connected))
}

/// The journal's Oura settings: the app's client id from config, the sign-in
/// from the sign-in store. A sign-in config still holds is carried over first;
/// until it can be, config's copy is used.
pub fn settings(journal: &Path) -> Result<OuraSettings, BodyIngestError> {
    let section = oura_section(journal)?;
    let in_config = InConfig::of(&section);
    if in_config.holds_any() || journal.join(OLD_RENEWAL_HOLD).exists() {
        carry_over(journal);
    }
    let stored = match load_sign_in(journal) {
        Stored::Held(sign_in) => sign_in,
        Stored::Absent => SignIn::default(),
        Stored::KeyStoreUnavailable if in_config.tokens.is_some() => SignIn::default(),
        Stored::KeyStoreUnavailable => {
            return Err(failure(BodyIngestErrorKind::Source, "sign_in_unavailable"));
        }
        Stored::StorageFailed if in_config.tokens.is_some() => SignIn::default(),
        Stored::StorageFailed => {
            return Err(failure(BodyIngestErrorKind::Source, "sign_in_storage"));
        }
    };
    let tokens = stored
        .tokens
        .or(in_config.tokens)
        .and_then(|tokens| tokens.as_object().cloned())
        .ok_or_else(|| failure(BodyIngestErrorKind::Source, "authorization_needed"))?;
    let required = |object: &Map<String, Value>, key: &str, stage| {
        object
            .get(key)
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
            .ok_or_else(|| failure(BodyIngestErrorKind::Source, stage))
    };
    let timezone = solstone_core_journal_config::owner_zone(journal)
        .iana_name()
        .unwrap_or_default()
        .to_owned();
    Ok(OuraSettings {
        client_id: required(&section, "client_id", "client_id_missing")?,
        client_secret: stored.client_secret.or(in_config.client_secret),
        access_token: required(&tokens, "access_token", "tokens_invalid")?,
        refresh_token: required(&tokens, "refresh_token", "tokens_invalid")?,
        token_type: tokens
            .get("token_type")
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
            .unwrap_or("Bearer")
            .to_owned(),
        timezone,
    })
}

/// The owner's app secret: the sign-in's, or config's while it still has one.
pub(crate) fn app_secret(journal: &Path, section: &Map<String, Value>) -> Option<String> {
    match load_sign_in(journal) {
        Stored::Held(SignIn {
            client_secret: Some(secret),
            ..
        }) => Some(secret),
        _ => InConfig::of(section).client_secret,
    }
}

/// Keep a new connection's tokens, with the app the owner typed if they typed
/// one, and take what config held of an older sign-in out of it. The caller
/// holds the token lock.
pub(crate) fn keep_connection(
    journal: &Path,
    tokens: Value,
    app: Option<(String, String)>,
) -> Result<(), BodyIngestError> {
    let in_config = oura_section(journal)
        .map(|section| InConfig::of(&section))
        .unwrap_or_default();
    let (client_id, typed_secret) = app.unzip();
    update_sign_in(journal, |sign_in| {
        sign_in.tokens = Some(tokens);
        if let Some(secret) = typed_secret {
            sign_in.client_secret = Some(secret);
        } else if sign_in.client_secret.is_none() {
            sign_in.client_secret = in_config.client_secret;
        }
    })?;
    mutate_journal_config(
        journal,
        solstone_core_journal_config_write::LockOptions::default(),
        move |config| {
            let entry = config
                .entry("oura".to_owned())
                .or_insert_with(|| Value::Object(Map::new()));
            if !entry.is_object() {
                *entry = Value::Object(Map::new());
            }
            let section = entry.as_object_mut().expect("made an object above");
            let mut changed = false;
            if let Some(client_id) = client_id {
                let value = Value::String(client_id);
                changed |= section.get("client_id") != Some(&value);
                section.insert("client_id".to_owned(), value);
            }
            changed |= section.remove("tokens").is_some();
            changed |= section.remove("client_secret").is_some();
            JournalConfigMutation { changed, value: () }
        },
    )
    .map_err(|_| token_store())?;
    clear_held_renewal(journal);
    clear_sync_attention_locked(journal);
    Ok(())
}

/// Forget Oura's sign-in: the kept sign-in, any held renewal, and the app in
/// config, whose secret went with the sign-in. Config is cleared first, so a
/// sign-in it held is never carried back. The caller holds the token lock.
pub(crate) fn forget_connection(journal: &Path) -> Result<(), BodyIngestError> {
    mutate_journal_config(
        journal,
        solstone_core_journal_config_write::LockOptions::default(),
        |config| {
            let mut changed = false;
            if let Some(section) = config.get_mut("oura").and_then(Value::as_object_mut) {
                for key in ["tokens", "client_secret", "client_id"] {
                    changed |= section.remove(key).is_some();
                }
            }
            JournalConfigMutation { changed, value: () }
        },
    )
    .map_err(|_| token_store())?;
    solstone_core_sign_in_custody::remove(journal, SIGN_IN).map_err(|_| token_store())?;
    clear_held_renewal(journal);
    clear_sync_attention_locked(journal);
    Ok(())
}

/// OAuth token types are case-insensitive, but Oura's API accepts only the
/// canonical `Bearer` scheme spelling, and its token endpoint may return `bearer`.
fn authorization_header(settings: &OuraSettings) -> String {
    let scheme = if settings.token_type.eq_ignore_ascii_case("bearer") {
        "Bearer"
    } else {
        settings.token_type.as_str()
    };
    format!("{scheme} {}", settings.access_token)
}

pub fn request_with_retry(
    http: &mut dyn OuraHttp,
    endpoint: &str,
    query: &BTreeMap<String, String>,
    settings: &mut OuraSettings,
    refreshed: &mut bool,
    journal: &Path,
    persist_refresh: bool,
) -> Result<HttpResponse, BodyIngestError> {
    let mut retryable = 0_u32;
    loop {
        let authorization = authorization_header(settings);
        let response = http.get(endpoint, query, &authorization)?;
        if response.status == 401 && !*refreshed {
            if !persist_refresh {
                return Err(failure(
                    BodyIngestErrorKind::Source,
                    "authorization_refresh_requires_save",
                ));
            }
            refresh(http, settings, journal, persist_refresh)?;
            *refreshed = true;
            continue;
        }
        if response.status == 429 || (500..=599).contains(&response.status) {
            retryable += 1;
            if retryable >= 3 {
                return Err(failure(BodyIngestErrorKind::Source, "api_retry_exhausted"));
            }
            http.backoff(retryable - 1);
            continue;
        }
        return Ok(response);
    }
}

#[derive(Debug)]
pub enum ResponseClass {
    Page(Map<String, Value>),
    Permission,
}

pub fn classify_response(
    _endpoint: &str,
    response: &HttpResponse,
) -> Result<ResponseClass, BodyIngestError> {
    match response.status {
        200 => {
            let page: Value = serde_json::from_str(&response.body)
                .map_err(|_| failure(BodyIngestErrorKind::Source, "api_json"))?;
            page.as_object()
                .cloned()
                .map(ResponseClass::Page)
                .ok_or_else(|| failure(BodyIngestErrorKind::Source, "api_object"))
        }
        401 => Ok(ResponseClass::Permission),
        403 => {
            let lower = response.body.to_ascii_lowercase();
            if ["membership", "subscription", "not active", "expired member"]
                .iter()
                .any(|needle| lower.contains(needle))
            {
                Err(failure(BodyIngestErrorKind::Source, "membership_lost"))
            } else if ["scope", "permission", "not authorized", "access denied"]
                .iter()
                .any(|needle| lower.contains(needle))
            {
                Ok(ResponseClass::Permission)
            } else {
                Err(failure(BodyIngestErrorKind::Source, "unknown_forbidden"))
            }
        }
        _ => Err(failure(BodyIngestErrorKind::Source, "api_status")),
    }
}

pub fn refresh(
    http: &mut dyn OuraHttp,
    settings: &mut OuraSettings,
    journal: &Path,
    persist: bool,
) -> Result<(), BodyIngestError> {
    let mut form = BTreeMap::from([
        ("grant_type".to_owned(), "refresh_token".to_owned()),
        ("refresh_token".to_owned(), settings.refresh_token.clone()),
        ("client_id".to_owned(), settings.client_id.clone()),
    ]);
    if let Some(secret) = &settings.client_secret {
        form.insert("client_secret".to_owned(), secret.clone());
    }
    if persist {
        solstone_core_sign_in_custody::require_key_store(journal)
            .map_err(|_| failure(BodyIngestErrorKind::Source, "sign_in_unavailable"))?;
    }
    let response = http.post_form(TOKEN_URL, &form)?;
    if response.status != 200 {
        return Err(failure(
            BodyIngestErrorKind::Source,
            if (400..500).contains(&response.status) && response.status != 429 {
                "authorization_refresh"
            } else {
                "authorization_response"
            },
        ));
    }
    let payload: Value = serde_json::from_str(&response.body)
        .map_err(|_| failure(BodyIngestErrorKind::Source, "authorization_response"))?;
    let object = payload
        .as_object()
        .ok_or_else(|| failure(BodyIngestErrorKind::Source, "authorization_response"))?;
    let access_token = token_field(object, "access_token")?;
    let refresh_token = token_field(object, "refresh_token")?;
    let token_type = object
        .get("token_type")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .unwrap_or("Bearer")
        .to_owned();
    let expires_at = object
        .get("expires_at")
        .and_then(Value::as_f64)
        .or_else(|| {
            object
                .get("expires_in")
                .and_then(Value::as_f64)
                .map(|seconds| jiff::Timestamp::now().as_second() as f64 + seconds)
        })
        .ok_or_else(|| failure(BodyIngestErrorKind::Source, "authorization_response"))?;
    if persist {
        let next = json!({
            "access_token": access_token,
            "refresh_token": refresh_token,
            "expires_at": expires_at,
            "token_type": token_type,
        });
        hold_renewal(journal, &settings.refresh_token, &next);
        let secret = settings.client_secret.clone();
        update_sign_in(journal, move |sign_in| {
            sign_in.tokens = Some(next);
            if sign_in.client_secret.is_none() {
                sign_in.client_secret = secret;
            }
        })?;
        clear_held_renewal(journal);
    }
    settings.access_token = access_token;
    settings.refresh_token = refresh_token;
    settings.token_type = token_type;
    Ok(())
}

/// Oura's answer to a refresh, held until the sign-in has it. A refresh token
/// works once, so an answer lost between Oura and the sign-in would end the
/// connection.
const RENEWAL_HOLD: &str = "config/oura-sign-in.json.renewal";
/// Where a held answer was kept before the sign-in store.
const OLD_RENEWAL_HOLD: &str = "config/oura-renewal.json";

/// Keep Oura's answer before the sign-in is touched. A hold that can't be
/// written doesn't stop the sign-in's write: that would be no better off than
/// without it.
fn hold_renewal(journal: &Path, spent: &str, tokens: &Value) {
    let body = json!({"spent_refresh_token": spent, "tokens": tokens}).to_string();
    let _ = solstone_core_sign_in_custody::store(journal, RENEWAL_HOLD, body.as_bytes());
}

/// Forget any held answer: it reached the sign-in, or the sign-in has moved past it.
pub fn clear_held_renewal(journal: &Path) {
    let _ = solstone_core_sign_in_custody::remove(journal, RENEWAL_HOLD);
    let _ = std::fs::remove_file(journal.join(OLD_RENEWAL_HOLD));
}

/// Put a held answer into the sign-in, while the sign-in still holds the token
/// it spent. The sign-in having moved on, by a reconnect or a later renewal,
/// drops the hold. A sign-in kept before the sign-in store, and a hold at its
/// old place, are carried over first. The caller holds `imports/oura.json`. A
/// hold that can't be read says nothing; one the key store can't reach right
/// now is kept for a later run.
///
/// # Errors
///
/// The answer belongs in the sign-in and the sign-in can't be written.
pub fn apply_held_renewal(journal: &Path) -> Result<(), BodyIngestError> {
    if carry_over_locked(journal).is_err() {
        // Config's copy is still the one in use; so is the old hold.
        return Ok(());
    }
    let bytes = match solstone_core_sign_in_custody::load(journal, RENEWAL_HOLD) {
        Ok(Loaded::Present(bytes)) => bytes,
        Ok(Loaded::Absent | Loaded::Unavailable) => return Ok(()),
        Ok(Loaded::Unopenable) | Err(_) => {
            clear_held_renewal(journal);
            return Ok(());
        }
    };
    let Ok(hold) = serde_json::from_slice::<Value>(&bytes) else {
        clear_held_renewal(journal);
        return Ok(());
    };
    let (Some(spent), Some(tokens)) = (
        hold.get("spent_refresh_token").and_then(Value::as_str),
        hold.get("tokens").filter(|tokens| tokens.is_object()),
    ) else {
        clear_held_renewal(journal);
        return Ok(());
    };
    let mut sign_in = match load_sign_in(journal) {
        Stored::Held(sign_in) => sign_in,
        Stored::Absent => SignIn::default(),
        Stored::KeyStoreUnavailable | Stored::StorageFailed => return Ok(()),
    };
    let current = sign_in
        .tokens
        .as_ref()
        .and_then(|tokens| tokens.get("refresh_token"))
        .and_then(Value::as_str);
    if current != Some(spent) {
        clear_held_renewal(journal);
        return Ok(());
    }
    sign_in.tokens = Some(tokens.clone());
    let bytes = serde_json::to_vec_pretty(&sign_in).map_err(|_| token_store())?;
    solstone_core_sign_in_custody::store(journal, SIGN_IN, &bytes).map_err(|_| token_store())?;
    clear_held_renewal(journal);
    Ok(())
}

const fn token_store() -> BodyIngestError {
    failure(BodyIngestErrorKind::Publication, "token_store")
}

fn token_field(object: &Map<String, Value>, key: &str) -> Result<String, BodyIngestError> {
    object
        .get(key)
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        .ok_or_else(|| failure(BodyIngestErrorKind::Source, "authorization_response"))
}

pub fn encode_form(values: &BTreeMap<String, String>) -> String {
    values
        .iter()
        .map(|(key, value)| format!("{}={}", percent_encode(key), percent_encode(value)))
        .collect::<Vec<_>>()
        .join("&")
}

fn percent_encode(value: &str) -> String {
    let mut encoded = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            encoded.push(char::from(byte));
        } else if byte == b' ' {
            encoded.push('+');
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}

const fn failure(kind: BodyIngestErrorKind, stage: &'static str) -> BodyIngestError {
    BodyIngestError::new(kind, stage)
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;
    use std::fs;

    use tempfile::TempDir;

    use super::*;

    #[derive(Default)]
    struct FakeHttp {
        gets: VecDeque<HttpResponse>,
        posts: VecDeque<HttpResponse>,
        calls: Vec<String>,
        post_calls: usize,
    }

    impl OuraHttp for FakeHttp {
        fn get(
            &mut self,
            _endpoint: &str,
            _query: &BTreeMap<String, String>,
            authorization: &str,
        ) -> Result<HttpResponse, BodyIngestError> {
            self.calls.push(authorization.to_owned());
            self.gets
                .pop_front()
                .ok_or_else(|| failure(BodyIngestErrorKind::Source, "test_get"))
        }

        fn post_form(
            &mut self,
            _url: &str,
            _form: &BTreeMap<String, String>,
        ) -> Result<HttpResponse, BodyIngestError> {
            self.post_calls += 1;
            self.posts
                .pop_front()
                .ok_or_else(|| failure(BodyIngestErrorKind::Source, "test_post"))
        }

        fn backoff(&mut self, _attempt: u32) {}
    }

    fn response(status: u16, body: Value) -> HttpResponse {
        HttpResponse {
            status,
            body: serde_json::to_string(&body).expect("response JSON"),
        }
    }

    fn journal(token_type: &str) -> TempDir {
        let temporary = TempDir::new().expect("temporary directory");
        fs::create_dir_all(temporary.path().join("config")).expect("config directory");
        fs::write(
            temporary.path().join("config/journal.json"),
            serde_json::to_vec(&json!({
                "identity": {"timezone": "America/Denver"},
                "oura": {
                    "client_id": "synthetic-client",
                    "tokens": {
                        "access_token": "synthetic-access",
                        "refresh_token": "synthetic-refresh",
                        "token_type": token_type,
                        "expires_at": 4102444800.0
                    }
                }
            }))
            .expect("journal config"),
        )
        .expect("write journal config");
        temporary
    }

    fn refreshing(token_type: &str) -> FakeHttp {
        FakeHttp {
            gets: VecDeque::from([
                response(401, json!({"error": "expired"})),
                response(200, json!({"data": [], "next_token": null})),
            ]),
            posts: VecDeque::from([response(
                200,
                json!({
                    "access_token": "refreshed-access",
                    "refresh_token": "refreshed-refresh",
                    "token_type": token_type,
                    "expires_in": 3600
                }),
            )]),
            ..FakeHttp::default()
        }
    }

    fn get(
        http: &mut FakeHttp,
        journal: &TempDir,
        persist: bool,
    ) -> Result<HttpResponse, BodyIngestError> {
        let mut current = settings(journal.path()).expect("settings");
        let mut refreshed = false;
        request_with_retry(
            http,
            "daily_readiness",
            &BTreeMap::new(),
            &mut current,
            &mut refreshed,
            journal.path(),
            persist,
        )
    }

    fn config(journal: &Path) -> Value {
        let text = fs::read_to_string(journal.join("config/journal.json")).expect("config");
        serde_json::from_str(&text).expect("config JSON")
    }

    /// The tokens the sign-in store holds.
    fn stored_tokens(journal: &Path) -> Value {
        match load_sign_in(journal) {
            Stored::Held(sign_in) => sign_in.tokens.expect("stored tokens"),
            _ => panic!("no stored sign-in"),
        }
    }

    fn contains(haystack: &[u8], needle: &str) -> bool {
        haystack
            .windows(needle.len())
            .any(|window| window == needle.as_bytes())
    }

    #[test]
    fn a_403_is_read_for_what_it_says() {
        assert_eq!(
            classify_response(
                "daily_sleep",
                &response(403, json!({"error": "opaque forbidden"}))
            )
            .unwrap_err()
            .stage(),
            "unknown_forbidden"
        );
        assert_eq!(
            classify_response(
                "daily_sleep",
                &response(403, json!({"error": "membership expired"}))
            )
            .unwrap_err()
            .stage(),
            "membership_lost"
        );
        assert!(matches!(
            classify_response(
                "daily_sleep",
                &response(403, json!({"error": "missing permission scope"}))
            ),
            Ok(ResponseClass::Permission)
        ));
    }

    #[test]
    fn a_401_without_persistence_leaves_the_rotating_grant_unspent() {
        let journal = journal("Bearer");
        let mut http = refreshing("Synthetic");
        let error = get(&mut http, &journal, false)
            .err()
            .expect("an unpersisted refresh must not spend the grant");
        assert_eq!(error.kind(), BodyIngestErrorKind::Source);
        assert_eq!(error.stage(), "authorization_refresh_requires_save");
        assert_eq!(http.post_calls, 0);
        assert_eq!(http.calls[0], "Bearer synthetic-access");
        assert_eq!(
            stored_tokens(journal.path())["refresh_token"],
            "synthetic-refresh"
        );
        assert!(!journal.path().join(RENEWAL_HOLD).exists());
    }

    #[test]
    fn lowercase_bearer_token_type_sends_the_canonical_scheme() {
        let journal = journal("bearer");
        let mut http = refreshing("bearer");
        get(&mut http, &journal, true).expect("get after refresh");
        assert_eq!(http.calls[0], "Bearer synthetic-access");
        assert_eq!(http.calls[1], "Bearer refreshed-access");
    }

    #[test]
    fn a_rotated_refresh_token_is_persisted_before_the_request_retries() {
        let journal = journal("Bearer");
        let mut http = refreshing("Synthetic");
        get(&mut http, &journal, true).expect("get after refresh");
        assert_eq!(http.post_calls, 1);
        assert_eq!(http.calls[0], "Bearer synthetic-access");
        assert_eq!(http.calls[1], "Synthetic refreshed-access");
        assert_eq!(
            stored_tokens(journal.path())["refresh_token"],
            "refreshed-refresh"
        );
        assert!(!journal.path().join(RENEWAL_HOLD).exists());
    }

    #[test]
    fn an_owner_connected_before_the_sign_in_store_keeps_working_and_config_loses_the_sign_in() {
        let journal = journal("Bearer");
        let path = journal.path();
        let mut written = config(path);
        written["oura"]["client_secret"] = json!("synthetic-secret");
        written["oura"]["kept"] = json!({"key": true});
        fs::write(path.join("config/journal.json"), written.to_string()).expect("config");

        let read = settings(path).expect("settings after the upgrade");
        assert_eq!(read.access_token, "synthetic-access");
        assert_eq!(read.refresh_token, "synthetic-refresh");
        assert_eq!(read.client_id, "synthetic-client");
        assert_eq!(read.client_secret.as_deref(), Some("synthetic-secret"));

        let after = config(path);
        assert!(after["oura"].get("tokens").is_none(), "{after}");
        assert!(after["oura"].get("client_secret").is_none(), "{after}");
        assert_eq!(after["oura"]["client_id"], "synthetic-client");
        assert_eq!(after["oura"]["kept"]["key"], true);
        let kept = fs::read(path.join(SIGN_IN)).expect("the sign-in file");
        assert!(!contains(&kept, "synthetic-refresh"), "sealed, not plain");
        assert!(!contains(&kept, "synthetic-secret"), "sealed, not plain");
        assert_eq!(stored_tokens(path)["expires_at"], 4102444800.0);

        let again = settings(path).expect("settings read again");
        assert_eq!(again.refresh_token, "synthetic-refresh");
        assert_eq!(again.client_secret.as_deref(), Some("synthetic-secret"));
    }

    #[test]
    fn config_keeps_the_sign_in_until_the_store_has_it() {
        let journal = journal("Bearer");
        let path = journal.path();
        // Something the store can't write over stands where the sign-in goes.
        fs::create_dir_all(path.join(SIGN_IN).join("blocked")).expect("blocked");
        let read = settings(path).expect("config's copy still serves");
        assert_eq!(read.refresh_token, "synthetic-refresh");
        assert_eq!(
            config(path)["oura"]["tokens"]["refresh_token"],
            "synthetic-refresh"
        );

        fs::remove_dir_all(path.join(SIGN_IN)).expect("unblocked");
        settings(path).expect("settings once the store can take it");
        assert!(config(path)["oura"].get("tokens").is_none());
        assert_eq!(stored_tokens(path)["refresh_token"], "synthetic-refresh");
    }

    #[test]
    fn a_renewal_held_when_the_sign_in_write_never_happened_is_applied_on_the_next_run() {
        let journal = journal("Bearer");
        let path = journal.path();
        settings(path).expect("carried over");
        // Oura answered, the hold was written, and the process ended before the
        // sign-in took the answer.
        let answer = json!({"access_token": "held-access", "refresh_token": "held-refresh",
            "expires_at": 4102444900.0, "token_type": "Bearer"});
        hold_renewal(path, "synthetic-refresh", &answer);
        assert!(path.join(RENEWAL_HOLD).is_file());
        assert_eq!(
            settings(path).expect("before").refresh_token,
            "synthetic-refresh"
        );

        let lock = hold_oura_lock(path).expect("token lock");
        apply_held_renewal(path).expect("applied");
        drop(lock);
        let read = settings(path).expect("after");
        assert_eq!(read.access_token, "held-access");
        assert_eq!(read.refresh_token, "held-refresh");
        assert!(!path.join(RENEWAL_HOLD).exists());
    }

    #[test]
    fn a_renewal_held_at_its_old_place_is_carried_over_and_applied() {
        let journal = journal("Bearer");
        let path = journal.path();
        fs::write(
            path.join(OLD_RENEWAL_HOLD),
            json!({"spent_refresh_token": "synthetic-refresh", "tokens": {
                "access_token": "held-access", "refresh_token": "held-refresh",
                "expires_at": 4102444900.0, "token_type": "Bearer"}})
            .to_string(),
        )
        .expect("old hold");

        let lock = hold_oura_lock(path).expect("token lock");
        apply_held_renewal(path).expect("applied");
        drop(lock);
        assert!(!path.join(OLD_RENEWAL_HOLD).exists());
        assert!(!path.join(RENEWAL_HOLD).exists());
        assert!(config(path)["oura"].get("tokens").is_none());
        assert_eq!(settings(path).expect("after").refresh_token, "held-refresh");
    }

    #[test]
    fn sync_attention_records_reads_and_clears_on_reconnect_and_disconnect() {
        let dir = TempDir::new().expect("fresh journal");
        let path = dir.path();

        // Fresh journal with missing config/journal.json returns disconnected, not an error.
        assert_eq!(connection_status(path).expect("fresh"), (false, false));
        assert_eq!(read_sync_attention(path).expect("absent"), None);

        // Record auth attention and verify reconnect (`keep_connection`) clears it.
        record_sync_attention(path, "auth");
        assert_eq!(
            read_sync_attention(path).expect("auth").as_deref(),
            Some("auth")
        );
        fs::create_dir_all(path.join("config")).unwrap();
        fs::write(path.join("config/journal.json"), "{}").unwrap();
        let lock = hold_oura_lock(path).expect("lock");
        keep_connection(
            path,
            json!({"access_token": "a", "refresh_token": "r", "expires_at": 4102444800.0}),
            Some(("cid".into(), "sec".into())),
        )
        .expect("keep_connection");
        drop(lock);
        assert_eq!(read_sync_attention(path).expect("cleared"), None);

        // Record membership attention and verify disconnect (`forget_connection`) clears it.
        record_sync_attention(path, "membership");
        assert_eq!(
            read_sync_attention(path).expect("membership").as_deref(),
            Some("membership")
        );
        let lock = hold_oura_lock(path).expect("lock");
        forget_connection(path).expect("forget_connection");
        drop(lock);
        assert_eq!(read_sync_attention(path).expect("cleared"), None);

        // Corrupt sync state file returns Err instead of silently returning None.
        fs::create_dir_all(path.join("imports")).unwrap();
        fs::write(path.join(SYNC_STATE), b"{not-json").unwrap();
        assert!(read_sync_attention(path).is_err());
    }
}

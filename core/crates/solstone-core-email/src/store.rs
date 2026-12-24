// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Durable plain-file storage under `config/email/`, credentials under
//! `config/journal.json` (`"email"` section, redacted from public settings),
//! and regenerable cache / transient per-batch body staging under `cache/email/`.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt;
use std::fs;
use std::net::IpAddr;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use solstone_core_journal_io::atomic::{AtomicWriteOptions, atomic_replace};
use solstone_core_journal_io::locking::{FileLock, LockOptions, hold_lock, lock_is_held};

use crate::choice::Choice;
use crate::error::{EmailError, Result};
use crate::imap::{GMAIL_IMAP_HOST, GMAIL_IMAP_PORT};
use crate::model::RangePreset;
use crate::select::Decision;

pub const EMAIL_STREAM: &str = "import.email";
pub const PROVIDER_GMAIL: &str = "gmail";
pub const PROVIDER_IMAP: &str = "imap";
pub const PROVIDER_MICROSOFT: &str = "microsoft";

pub const DEFAULT_IMPLICIT_TLS_PORT: u16 = 993;
pub const DEFAULT_STARTTLS_PORT: u16 = 143;

const CONFIG_DIR_REL: &str = "config/email";
const ACCOUNT_REL: &str = "config/email/account.json";
const CHOICE_REL: &str = "config/email/choice.json";
const STATE_REL: &str = "config/email/state.json";
const DECISIONS_REL: &str = "config/email/decisions.jsonl";
const LANDED_REL: &str = "config/email/landed.jsonl";
const PARENT_LINKS_REL: &str = "config/email/parent_links.jsonl";
const DELETION_GUARD_REL: &str = "config/email/deletion_guard.json";
const RUNS_REL: &str = "config/email/runs.json";
const LOCK_REL: &str = "config/email/sync.lock";

const CACHE_DIR_REL: &str = "cache/email";
const HEADER_CACHE_REL: &str = "cache/email/headers.sqlite";
const BODIES_DIR_REL: &str = "cache/email/bodies";
const CANCEL_REL: &str = "cache/email/cancel";

/// TLS transport negotiation mode for an IMAP connection.
/// Plaintext authentication without TLS is never allowed.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub enum TlsMode {
    #[default]
    #[serde(rename = "implicit_tls")]
    ImplicitTls,
    #[serde(rename = "starttls", alias = "start_tls")]
    StartTls,
}

impl TlsMode {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ImplicitTls => "implicit_tls",
            Self::StartTls => "starttls",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "" | "implicit_tls" | "tls" | "ssl" | "imaps" => Some(Self::ImplicitTls),
            "starttls" | "start_tls" => Some(Self::StartTls),
            _ => None,
        }
    }

    #[must_use]
    pub fn default_port(self) -> u16 {
        match self {
            Self::ImplicitTls => DEFAULT_IMPLICIT_TLS_PORT,
            Self::StartTls => DEFAULT_STARTTLS_PORT,
        }
    }
}

/// Authentication mode for an IMAP connection.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AuthMode {
    /// Password or app-specific password (`AUTHENTICATE PLAIN`/`LOGIN` or `LOGIN`).
    #[default]
    Password,
    /// Open public-client OAuth 2.1 (`AUTHENTICATE OAUTHBEARER` or `XOAUTH2`),
    /// with rotating tokens stored in `config/email-sign-in.json`.
    #[serde(rename = "oauth")]
    OAuth,
    /// View-only Gmail API. The token is not stored in `journal.json`.
    #[serde(rename = "gmail_api")]
    GmailApi,
    /// View-only Microsoft Graph API for personal Outlook/Hotmail/Live/MSN accounts.
    /// The token stays in sign-in custody (`config/microsoft-sign-in.json`), never `journal.json`.
    #[serde(rename = "microsoft_graph")]
    MicrosoftGraph,
}

impl AuthMode {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Password => "password",
            Self::OAuth => "oauth",
            Self::GmailApi => "gmail_api",
            Self::MicrosoftGraph => "microsoft_graph",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "" | "password" | "app_password" => Some(Self::Password),
            "oauth" | "oauth2" | "oauthbearer" => Some(Self::OAuth),
            "gmail_api" | "gmail-api" => Some(Self::GmailApi),
            "microsoft_graph" | "microsoft-graph" => Some(Self::MicrosoftGraph),
            _ => None,
        }
    }

    #[must_use]
    pub const fn is_password(self) -> bool {
        matches!(self, Self::Password)
    }

    #[must_use]
    pub const fn is_oauth(self) -> bool {
        matches!(self, Self::OAuth)
    }

    #[must_use]
    pub const fn is_gmail_api(self) -> bool {
        matches!(self, Self::GmailApi)
    }

    #[must_use]
    pub const fn is_microsoft_graph(self) -> bool {
        matches!(self, Self::MicrosoftGraph)
    }
}

fn is_password_auth(mode: &AuthMode) -> bool {
    mode.is_password()
}

/// Complete validated IMAP connection specification used to open a read-only
/// session against Gmail or any standard IMAP server.
#[derive(Clone, PartialEq, Eq)]
pub struct ImapConnectionConfig {
    pub provider: String,
    pub account: String,
    /// Immutable provider subject identifier (OIDC `sub` for Microsoft consumer accounts),
    /// binding continuity across primary email alias renames.
    pub account_subject: Option<String>,
    pub username: String,
    pub password: String,
    /// Authentication mode (`Password` or `OAuth`).
    pub auth_mode: AuthMode,
    /// Ephemeral OAuth access token injected right before dialing IMAP (never persisted in `journal.json`).
    pub oauth_access_token: Option<String>,
    /// Optional OAuth provider identifier (e.g. `"fastmail"`, `"soverin"`, `"stalwart"`).
    pub oauth_provider_id: Option<String>,
    /// Optional OAuth issuer URL for reconnect/re-auth.
    pub oauth_issuer: Option<String>,
    pub host: String,
    pub port: u16,
    pub tls_mode: TlsMode,
    /// Optional custom CA PEM certificate (loopback hosts only).
    pub ca_cert_pem: Option<String>,
    /// Optional pinned leaf certificate SHA-256 hex digest (loopback hosts only).
    pub cert_sha256: Option<String>,
    /// Optional owner-selected Sent mailbox override (wire or display name).
    pub sent_folder_override: Option<String>,
    /// Optional owner-declared send-as email addresses.
    pub extra_owner_aliases: Vec<String>,
}

impl fmt::Debug for ImapConnectionConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ImapConnectionConfig")
            .field("provider", &self.provider)
            .field("account", &self.account)
            .field("has_account_subject", &self.account_subject.is_some())
            .field("username", &self.username)
            .field("auth_mode", &self.auth_mode)
            .field("has_password", &(!self.password.is_empty()))
            .field("has_oauth_token", &self.oauth_access_token.is_some())
            .field("oauth_provider_id", &self.oauth_provider_id)
            .field("oauth_issuer", &self.oauth_issuer)
            .field("host", &self.host)
            .field("port", &self.port)
            .field("tls_mode", &self.tls_mode)
            .field("has_ca_cert_pem", &self.ca_cert_pem.is_some())
            .field("has_cert_sha256", &self.cert_sha256.is_some())
            .field("sent_folder_override", &self.sent_folder_override)
            .field("extra_owner_aliases", &self.extra_owner_aliases)
            .finish()
    }
}

impl ImapConnectionConfig {
    /// Build a validated Gmail connection config on `imap.gmail.com:993`.
    pub fn gmail(email: &str, app_password: &str) -> Result<Self> {
        let account = normalize_email_address(email)?;
        let password = normalize_password_for_provider(PROVIDER_GMAIL, app_password)?;
        Ok(Self {
            provider: PROVIDER_GMAIL.to_owned(),
            username: account.clone(),
            account,
            account_subject: None,
            password,
            auth_mode: AuthMode::Password,
            oauth_access_token: None,
            oauth_provider_id: None,
            oauth_issuer: None,
            host: GMAIL_IMAP_HOST.to_owned(),
            port: GMAIL_IMAP_PORT,
            tls_mode: TlsMode::ImplicitTls,
            ca_cert_pem: None,
            cert_sha256: None,
            sent_folder_override: None,
            extra_owner_aliases: Vec::new(),
        })
    }

    /// Gmail API sign-in. No app password is stored. The token stays out of `journal.json`.
    pub fn gmail_api(email: &str) -> Result<Self> {
        let account = normalize_email_address(email)?;
        Ok(Self {
            provider: PROVIDER_GMAIL.to_owned(),
            username: account.clone(),
            account,
            account_subject: None,
            password: String::new(),
            auth_mode: AuthMode::GmailApi,
            oauth_access_token: None,
            oauth_provider_id: None,
            oauth_issuer: None,
            host: GMAIL_IMAP_HOST.to_owned(),
            port: GMAIL_IMAP_PORT,
            tls_mode: TlsMode::ImplicitTls,
            ca_cert_pem: None,
            cert_sha256: None,
            sent_folder_override: None,
            extra_owner_aliases: Vec::new(),
        })
    }

    /// Microsoft Graph API sign-in for a personal Outlook/Hotmail/Live/MSN account.
    /// No password is stored; tokens live strictly in sign-in custody.
    pub fn microsoft_graph(email: &str, subject: &str) -> Result<Self> {
        let account = normalize_email_address(email)?;
        let subject = subject.trim();
        if subject.is_empty() {
            return Err(EmailError::InvalidInput(
                "Microsoft account subject is missing".into(),
            ));
        }
        Ok(Self {
            provider: PROVIDER_MICROSOFT.to_owned(),
            username: account.clone(),
            account,
            account_subject: Some(subject.to_owned()),
            password: String::new(),
            auth_mode: AuthMode::MicrosoftGraph,
            oauth_access_token: None,
            oauth_provider_id: Some(PROVIDER_MICROSOFT.to_owned()),
            oauth_issuer: Some(solstone_core_oauth::oidc::MICROSOFT_CONSUMERS_ISSUER.to_owned()),
            host: String::new(),
            port: 0,
            tls_mode: TlsMode::ImplicitTls,
            ca_cert_pem: None,
            cert_sha256: None,
            sent_folder_override: None,
            extra_owner_aliases: Vec::new(),
        })
    }

    /// Build a validated OAuth IMAP connection config (`OAUTHBEARER` / `XOAUTH2`).
    #[allow(clippy::too_many_arguments)]
    pub fn oauth(
        email: &str,
        username: Option<&str>,
        host: &str,
        port: u16,
        tls_mode: TlsMode,
        access_token: &str,
        provider_id: Option<&str>,
        issuer: Option<&str>,
    ) -> Result<Self> {
        let account = normalize_email_address(email)?;
        let norm_user = match username {
            Some(u) if !u.trim().is_empty() => normalize_imap_username(u, &account)?,
            _ => account.clone(),
        };
        let norm_host = validate_imap_host(host)?;
        validate_port(port)?;
        if access_token.is_empty()
            || access_token
                .bytes()
                .any(|b| b == 0 || b == b'\r' || b == b'\n')
        {
            return Err(EmailError::InvalidInput(
                "OAuth access token is invalid".into(),
            ));
        }
        Ok(Self {
            provider: PROVIDER_IMAP.to_owned(),
            account,
            account_subject: None,
            username: norm_user,
            password: String::new(),
            auth_mode: AuthMode::OAuth,
            oauth_access_token: Some(access_token.to_owned()),
            oauth_provider_id: provider_id
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_owned),
            oauth_issuer: issuer
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_owned),
            host: norm_host,
            port,
            tls_mode,
            ca_cert_pem: None,
            cert_sha256: None,
            sent_folder_override: None,
            extra_owner_aliases: Vec::new(),
        })
    }

    /// Reconstruct a validated connection config from stored credentials and
    /// optional account metadata.
    pub fn from_credentials(creds: &Credentials, meta: Option<&AccountMeta>) -> Result<Self> {
        if let Some(meta) = meta
            && (!meta.account.eq_ignore_ascii_case(&creds.account)
                || !meta.provider.eq_ignore_ascii_case(&creds.provider)
                || (meta.provider.eq_ignore_ascii_case(PROVIDER_IMAP)
                    && !meta
                        .host
                        .as_deref()
                        .zip(creds.host.as_deref())
                        .is_some_and(|(a, b)| !a.is_empty() && a.eq_ignore_ascii_case(b)))
                || (creds.account_subject.is_some()
                    && meta.account_subject.is_some()
                    && creds.account_subject != meta.account_subject))
        {
            return Err(EmailError::Storage("mailbox change is incomplete".into()));
        }
        let provider = normalize_provider(&creds.provider)?;
        let account = normalize_email_address(&creds.account)?;
        let username = match creds.username.as_deref() {
            Some(u) if !u.trim().is_empty() => normalize_imap_username(u, &account)?,
            _ => account.clone(),
        };
        let auth_mode = creds.auth_mode;
        // Stored password credentials were already normalized when written; preserve
        // non-empty stored secrets verbatim (rejecting only empty/control bytes).
        // OAuth credentials keep tokens strictly in `config/email-sign-in.json`.
        let password = if auth_mode.is_password() {
            if creds.app_password.is_empty()
                || creds
                    .app_password
                    .bytes()
                    .any(|b| b == 0 || b == b'\r' || b == b'\n')
            {
                return Err(EmailError::InvalidInput(
                    "stored password is invalid".into(),
                ));
            }
            creds.app_password.clone()
        } else {
            String::new()
        };
        let is_microsoft = provider == PROVIDER_MICROSOFT || auth_mode.is_microsoft_graph();
        let (host, port, tls_mode) = if is_microsoft {
            (String::new(), 0, TlsMode::ImplicitTls)
        } else if provider == PROVIDER_GMAIL {
            (
                creds
                    .host
                    .as_deref()
                    .filter(|h| !h.trim().is_empty())
                    .map(validate_imap_host)
                    .transpose()?
                    .unwrap_or_else(|| GMAIL_IMAP_HOST.to_owned()),
                creds.port.unwrap_or(GMAIL_IMAP_PORT),
                creds.tls_mode.unwrap_or(TlsMode::ImplicitTls),
            )
        } else {
            let raw_host = creds
                .host
                .as_deref()
                .or_else(|| meta.and_then(|m| m.host.as_deref()))
                .ok_or_else(|| EmailError::InvalidInput("enter an IMAP server host".into()))?;
            let host = validate_imap_host(raw_host)?;
            let tls_mode = creds
                .tls_mode
                .or_else(|| meta.and_then(|m| m.tls_mode))
                .unwrap_or(TlsMode::ImplicitTls);
            let port = creds
                .port
                .or_else(|| meta.and_then(|m| m.port))
                .unwrap_or_else(|| tls_mode.default_port());
            (host, port, tls_mode)
        };
        let ca_cert_pem = creds
            .ca_cert_pem
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned);
        let cert_sha256 = creds
            .cert_sha256
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(normalize_cert_sha256)
            .transpose()?;
        if !is_microsoft {
            validate_port(port)?;
            validate_loopback_trust(&host, ca_cert_pem.as_deref(), cert_sha256.as_deref())?;
        }
        let account_subject = creds
            .account_subject
            .clone()
            .or_else(|| meta.and_then(|m| m.account_subject.clone()));
        Ok(Self {
            provider,
            account,
            account_subject,
            username,
            password,
            auth_mode,
            oauth_access_token: None,
            oauth_provider_id: creds
                .oauth_provider_id
                .clone()
                .or_else(|| meta.and_then(|m| m.oauth_provider_id.clone())),
            oauth_issuer: creds
                .oauth_issuer
                .clone()
                .or_else(|| meta.and_then(|m| m.oauth_issuer.clone())),
            host,
            port,
            tls_mode,
            ca_cert_pem,
            cert_sha256,
            sent_folder_override: meta.and_then(|m| m.sent_folder_override.clone()),
            extra_owner_aliases: meta
                .map(|m| m.extra_owner_aliases.clone())
                .unwrap_or_default(),
        })
    }

    #[must_use]
    pub fn is_gmail(&self) -> bool {
        self.provider.eq_ignore_ascii_case(PROVIDER_GMAIL)
    }

    #[must_use]
    pub fn is_microsoft(&self) -> bool {
        self.provider.eq_ignore_ascii_case(PROVIDER_MICROSOFT)
            || self.auth_mode.is_microsoft_graph()
    }

    /// Convert into durable [`Credentials`] for storage under `config/journal.json`.
    /// OAuth bearer tokens are never written into `journal.json`.
    #[must_use]
    pub fn to_credentials(&self) -> Credentials {
        let is_gmail = self.is_gmail();
        let is_microsoft = self.is_microsoft();
        let custom_username = !self.username.eq_ignore_ascii_case(&self.account);
        Credentials {
            provider: self.provider.clone(),
            account: self.account.clone(),
            account_subject: self.account_subject.clone(),
            username: custom_username.then(|| self.username.clone()),
            app_password: if self.auth_mode.is_password() {
                self.password.clone()
            } else {
                String::new()
            },
            auth_mode: self.auth_mode,
            oauth_provider_id: self.oauth_provider_id.clone(),
            oauth_issuer: self.oauth_issuer.clone(),
            host: (!is_microsoft && (!is_gmail || self.host != GMAIL_IMAP_HOST))
                .then(|| self.host.clone()),
            port: (!is_microsoft && (!is_gmail || self.port != GMAIL_IMAP_PORT))
                .then_some(self.port),
            tls_mode: (!is_microsoft && (!is_gmail || self.tls_mode != TlsMode::ImplicitTls))
                .then_some(self.tls_mode),
            ca_cert_pem: (!is_microsoft).then(|| self.ca_cert_pem.clone()).flatten(),
            cert_sha256: (!is_microsoft).then(|| self.cert_sha256.clone()).flatten(),
        }
    }
}

/// Credentials saved in `config/journal.json` under `"email"`.
#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Credentials {
    pub provider: String,
    pub account: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account_subject: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub app_password: String,
    #[serde(default, skip_serializing_if = "is_password_auth")]
    pub auth_mode: AuthMode,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub oauth_provider_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub oauth_issuer: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub host: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub port: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tls_mode: Option<TlsMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ca_cert_pem: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cert_sha256: Option<String>,
}

impl fmt::Debug for Credentials {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Credentials")
            .field("provider", &self.provider)
            .field("account", &self.account)
            .field("has_account_subject", &self.account_subject.is_some())
            .field("username", &self.username)
            .field("auth_mode", &self.auth_mode)
            .field("has_app_password", &(!self.app_password.is_empty()))
            .field("oauth_provider_id", &self.oauth_provider_id)
            .field("oauth_issuer", &self.oauth_issuer)
            .field("host", &self.host)
            .field("port", &self.port)
            .field("tls_mode", &self.tls_mode)
            .field("has_ca_cert_pem", &self.ca_cert_pem.is_some())
            .field("has_cert_sha256", &self.cert_sha256.is_some())
            .finish()
    }
}

/// Durable non-secret metadata for the connected (or previously connected) account.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct AccountMeta {
    pub provider: String,
    pub account: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account_subject: Option<String>,
    pub mailbox: String,
    pub owner_aliases: Vec<String>,
    pub connected_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disconnected_at: Option<String>,
    #[serde(default, skip_serializing_if = "is_password_auth")]
    pub auth_mode: AuthMode,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oauth_provider_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oauth_issuer: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub port: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tls_mode: Option<TlsMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sent_folder_override: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub extra_owner_aliases: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub scanned_mailboxes: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cert_sha256: Option<String>,
}

/// Stable account ownership identity across sync, reconciliation, and attachment
/// enrichment. For providers with an immutable subject (Microsoft OIDC `sub`),
/// `storage_key()` is alias-stable (`ms:<32-hex>`) while `account` remains the
/// current display address and `owner_aliases` retains prior aliases.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AccountIdentity {
    pub(crate) imap_id: Option<String>,
    pub account: String,
    pub account_subject: Option<String>,
    pub owner_aliases: Vec<String>,
}

impl AccountIdentity {
    #[must_use]
    pub fn from_meta(meta: &AccountMeta) -> Self {
        Self {
            imap_id: meta.provider.eq_ignore_ascii_case(PROVIDER_IMAP).then(|| {
                let input = format!(
                    "imap\0{}\0{}",
                    meta.account.to_ascii_lowercase(),
                    meta.host
                        .as_deref()
                        .unwrap_or_default()
                        .to_ascii_lowercase()
                );
                format!("imap:{:x}", Sha256::digest(input.as_bytes()))
            }),
            account: meta.account.clone(),
            account_subject: meta.account_subject.clone(),
            owner_aliases: meta.owner_aliases.clone(),
        }
    }

    #[must_use]
    pub fn from_account(account: &str) -> Self {
        Self {
            imap_id: None,
            account: account.to_owned(),
            account_subject: None,
            owner_aliases: Vec::new(),
        }
    }

    /// Stable key for SQLite attachment bookkeeping (`checked`, `reports`,
    /// `forecast_images`, `occurrence_id`). Host-specific for IMAP, unchanged for Gmail,
    /// alias-stable (`ms:<short_sha256(sub)>`) when `account_subject` is present.
    #[must_use]
    pub fn storage_key(&self) -> String {
        if let Some(id) = &self.imap_id {
            return id.clone();
        }
        if let Some(sub) = self
            .account_subject
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            let digest = Sha256::digest(sub.as_bytes());
            let mut hex = String::with_capacity(35);
            hex.push_str("ms:");
            for byte in &digest[..16] {
                use std::fmt::Write as _;
                let _ = write!(hex, "{byte:02x}");
            }
            hex
        } else {
            self.account.clone()
        }
    }

    /// An older unscoped import still suppresses duplicates, including after
    /// the owner removes its transcript. Suppression grants no remote authority.
    pub(crate) fn landed_keys(&self, landed: &[LandedRecord]) -> BTreeSet<String> {
        let id = self.storage_key();
        landed
            .iter()
            .filter(|r| r.mailbox_id.as_ref().is_none_or(|v| v == &id))
            .map(|r| r.key.clone())
            .collect()
    }

    /// A primary Message-ID can follow a sent message between providers. It
    /// says nothing about which mailbox can supply files or confirm removal.
    pub(crate) fn copy_digest(&self, message_id: Option<&str>) -> Option<String> {
        let id = message_id?.trim().trim_matches(['<', '>']).trim();
        let account = self.account.trim();
        if id.is_empty() || account.is_empty() {
            return None;
        }
        let input = format!(
            "{}\0{}",
            account.to_ascii_lowercase(),
            id.to_ascii_lowercase()
        );
        Some(format!("{:x}", Sha256::digest(input.as_bytes())))
    }

    /// Local import suppression only. Status passes the existing liveness
    /// flags to distinguish saved copies from ones the owner put in Trash.
    pub(crate) fn copied_messages(
        &self,
        landed: &[LandedRecord],
        decisions: &[Decision],
        live: Option<&[bool]>,
    ) -> BTreeMap<String, bool> {
        let current = self.storage_key();
        let mut other = HashMap::new();
        for (index, row) in landed.iter().enumerate() {
            if row.mailbox_id.as_ref().is_some_and(|id| id != &current)
                && let Some(digest) = row.copy_digest.as_deref()
            {
                *other.entry(digest).or_insert(false) |= live.is_none_or(|rows| rows[index]);
            }
        }
        if other.is_empty() {
            return BTreeMap::new();
        }
        decisions
            .iter()
            .filter(|d| {
                d.outcome == "selected" && self.matches_decision_account(&d.reference.account)
            })
            .filter_map(|d| {
                let digest = self.copy_digest(d.reference.message_id.as_deref())?;
                let is_live = *other.get(digest.as_str())?;
                Some((d.key.clone(), is_live))
            })
            .collect()
    }

    /// True iff `decision_account` (from `decisions.jsonl`) belongs to this mailbox.
    #[must_use]
    pub fn matches_decision_account(&self, decision_account: &str) -> bool {
        if self.account.eq_ignore_ascii_case(decision_account) {
            return true;
        }
        if self.account_subject.is_some() {
            return self
                .owner_aliases
                .iter()
                .any(|alias| alias.eq_ignore_ascii_case(decision_account));
        }
        false
    }

    /// True iff a transcript header line 0 (`conversation_transcript.jsonl`) belongs
    /// to this mailbox. Fails closed when subject ownership disagrees.
    #[must_use]
    pub fn owns_transcript_header(&self, header_line: &Value) -> bool {
        let provider = header_line.get("provider").and_then(Value::as_str);
        if let Some(id) = &self.imap_id {
            if provider != Some(PROVIDER_IMAP)
                || header_line
                    .pointer("/email/mailbox_id")
                    .and_then(Value::as_str)
                    != Some(id.as_str())
            {
                return false;
            }
        } else if self.account_subject.is_none() && provider != Some(PROVIDER_GMAIL) {
            return false;
        }
        let header_sub = header_line
            .pointer("/email/account_subject")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty());
        if let Some(sub) = self
            .account_subject
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            return header_sub == Some(sub);
        }
        if header_sub.is_some() {
            return false;
        }
        header_line
            .pointer("/email/account")
            .and_then(Value::as_str)
            .is_some_and(|seg_acct| seg_acct.eq_ignore_ascii_case(&self.account))
    }
}

/// Durable scan/sync progress and attention state (`config/email/state.json`).
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct SourceState {
    /// Non-secret evidence that this connection was temporary when accepted.
    pub temporary_google: bool,
    /// A scheduled sync found the saved sign-in locked. Never a sticky
    /// attention reason, since those stop subsequent scheduled checks.
    pub missed_for_lock: bool,
    pub lock_seen: bool,
    /// `not_connected`, `scanning`, `scan_paused`, `awaiting_choice`,
    /// `fetching`, `steady`, `needs_attention`, or `disconnected`.
    pub phase: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attention_reason: Option<String>,
    pub scan_complete: bool,
    pub scan_paused: bool,
    pub scan_checked: u64,
    pub scan_total: u64,
    pub scan_sent_found: usize,
    pub scan_eligible_sent: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scan_earliest_month: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub folder_cap_warning: Option<u64>,
    pub fetching_active: bool,
    pub fetch_done: usize,
    pub fetch_total: usize,
    pub file_history_done: usize,
    pub file_history_total: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_added_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_checked_at: Option<String>,
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub last_rules_version: u32,
    /// Syncs in a row that stopped on a fault the next sync retries; reset
    /// by the next sync that completes.
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub failed_syncs: u32,
    /// The latest of those faults, as an attention reason.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sync_fault: Option<String>,
}

fn is_zero_u32(v: &u32) -> bool {
    *v == 0
}

/// One landed exchange record in `config/email/landed.jsonl`.
///
/// Serves both as the duplicate guard and as the permanent skip-tombstone when
/// the owner deletes a message in `transcripts` or via per-run Trash (AC 17).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct LandedRecord {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copy_digest: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mailbox_id: Option<String>,
    pub key: String,
    pub run_id: String,
    pub day: String,
    pub segment: String,
    /// Relative to `chronicle/`, e.g. `20261118/import.email/101600_300`.
    pub segment_rel: String,
    pub landed_at: String,
    pub sha256: String,
}

/// Durable link from an answered parent message (`reply_to`) to the landed
/// owner-sent exchange that embedded it (`config/email/parent_links.jsonl`).
///
/// Survives `cache/email/headers.sqlite` rebuilds so mailbox-deletion
/// reconciliation can still verify and strip deleted answered parents.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ParentLinkRecord {
    pub parent_key: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_gm_msgid: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_email_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_message_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_mailbox: Option<String>,
    #[serde(default)]
    pub parent_uid_validity: u32,
    #[serde(default)]
    pub parent_uid: u32,
    pub sent_key: String,
    pub day: String,
    pub segment: String,
    pub segment_rel: String,
}

/// Durable per-folder hold record inside [`DeletionGuardState`].
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct VanishedFolderState {
    /// UTC epoch ms when this folder first entered the current vanish hold.
    pub first_seen_ms: i64,
    /// UTC epoch ms of the most recent confirming vanish observation.
    pub last_seen_ms: i64,
    /// Consecutive confirming syncs in which this folder stayed empty or
    /// unlisted with unchanged `UIDVALIDITY`.
    pub sync_count: u32,
    /// `UIDVALIDITY` pinned for this hold window (`None` only when neither the
    /// listing nor cached locators carried a non-zero value).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uid_validity: Option<u32>,
}

/// Durable confirmation state for mailbox-deletion reconciliation
/// (`config/email/deletion_guard.json`).
///
/// Tracks:
/// - `pending_deletions`: messages observed `PermanentlyDeleted` (not seen in
///   provider Trash) awaiting a second confirming sync at least one sync
///   interval later.
/// - `vanished_folders`: folders held by the mass-vanish guard awaiting three
///   confirming syncs spanning at least 24 hours with unchanged `UIDVALIDITY`.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct DeletionGuardState {
    pub account: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account_subject: Option<String>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub pending_deletions: BTreeMap<String, i64>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub vanished_folders: BTreeMap<String, VanishedFolderState>,
}

impl DeletionGuardState {
    #[must_use]
    pub fn for_account(account: &str) -> Self {
        Self {
            account: account.to_owned(),
            account_subject: None,
            pending_deletions: BTreeMap::new(),
            vanished_folders: BTreeMap::new(),
        }
    }

    #[must_use]
    pub fn for_identity(identity: &AccountIdentity) -> Self {
        Self {
            account: identity.account.clone(),
            account_subject: identity.account_subject.clone(),
            pending_deletions: BTreeMap::new(),
            vanished_folders: BTreeMap::new(),
        }
    }

    #[must_use]
    pub fn belongs_to(&self, identity: &AccountIdentity) -> bool {
        if let Some(sub) = identity
            .account_subject
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            return self.account_subject.as_deref() == Some(sub);
        }
        if self.account_subject.is_some() {
            return false;
        }
        self.account.is_empty() || self.account.eq_ignore_ascii_case(&identity.account)
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.pending_deletions.is_empty() && self.vanished_folders.is_empty()
    }
}

/// One sync run summary in `config/email/runs.json` for `past syncs` per-run Trash.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SyncRunRecord {
    pub id: String,
    pub synced_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub range_label: Option<RangePreset>,
    pub messages: usize,
    pub segments: Vec<String>,
}

fn storage<E: std::fmt::Display>(err: E) -> EmailError {
    EmailError::Storage(err.to_string())
}

pub(crate) fn ensure_private_dir(path: &Path) -> Result<()> {
    fs::create_dir_all(path).map_err(storage)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o700));
    }
    Ok(())
}

pub fn config_dir(root: &Path) -> PathBuf {
    root.join(CONFIG_DIR_REL)
}

pub fn cache_dir(root: &Path) -> PathBuf {
    root.join(CACHE_DIR_REL)
}

pub fn header_cache_path(root: &Path) -> PathBuf {
    root.join(HEADER_CACHE_REL)
}

pub fn bodies_dir(root: &Path) -> PathBuf {
    root.join(BODIES_DIR_REL)
}

pub fn cancel_flag_path(root: &Path) -> PathBuf {
    root.join(CANCEL_REL)
}

#[must_use]
pub fn decisions_path(root: &Path) -> PathBuf {
    root.join(DECISIONS_REL)
}

/// Request cancellation of an in-progress scan or sync.
pub fn request_cancel(root: &Path) -> Result<()> {
    ensure_private_dir(&cache_dir(root))?;
    atomic_replace(
        cancel_flag_path(root),
        b"1\n",
        AtomicWriteOptions { mode: Some(0o600) },
    )
    .map_err(storage)
}

pub fn clear_cancel(root: &Path) {
    let _ = fs::remove_file(cancel_flag_path(root));
}

#[must_use]
pub fn is_cancel_requested(root: &Path) -> bool {
    cancel_flag_path(root).is_file()
        || solstone_core_journal_io::whole_journal_restore::whole_journal_restore_blocks(root)
}

/// Acquire the exclusive email source sync/mutation lock (`config/email/sync.lock`).
pub fn hold_sync_lock(root: &Path) -> Result<FileLock> {
    ensure_private_dir(&config_dir(root))?;
    hold_lock(
        root.join(LOCK_REL),
        LockOptions {
            mode: Some(0o600),
            ..Default::default()
        },
    )
    .map_err(|_| EmailError::Busy)
}

/// Immediately try to acquire `config/email/sync.lock` without waiting.
pub fn try_hold_sync_lock(root: &Path) -> Result<FileLock> {
    ensure_private_dir(&config_dir(root))?;
    hold_lock(
        root.join(LOCK_REL),
        LockOptions {
            timeout: std::time::Duration::ZERO,
            poll_interval: std::time::Duration::ZERO,
            mode: Some(0o600),
        },
    )
    .map_err(|_| EmailError::Busy)
}

/// Acquire the short-lived lock guarding read-modify-write / removal of
/// `config/email/choice.json`. Never held across network I/O or sync batches.
pub fn hold_choice_lock(root: &Path) -> Result<FileLock> {
    ensure_private_dir(&config_dir(root))?;
    hold_lock(
        root.join(CHOICE_REL),
        LockOptions {
            mode: Some(0o600),
            ..Default::default()
        },
    )
    .map_err(|_| EmailError::Busy)
}

#[must_use]
pub fn is_sync_locked(root: &Path) -> bool {
    lock_is_held(root.join(LOCK_REL)).unwrap_or(false)
}

/// Normalize a provider token (`"gmail"`, `"imap"`, or `"microsoft"`).
pub fn normalize_provider(raw: &str) -> Result<String> {
    let trimmed = raw.trim().to_ascii_lowercase();
    if trimmed.is_empty() || trimmed == PROVIDER_GMAIL {
        Ok(PROVIDER_GMAIL.to_owned())
    } else if trimmed == PROVIDER_IMAP {
        Ok(PROVIDER_IMAP.to_owned())
    } else if trimmed == PROVIDER_MICROSOFT {
        Ok(PROVIDER_MICROSOFT.to_owned())
    } else {
        Err(EmailError::InvalidInput(format!(
            "unsupported email provider: {trimmed}"
        )))
    }
}

/// Normalize and validate a password using provider-appropriate rules:
/// - `gmail`: Google's 16-char app passwords are displayed in 4x4 groups with
///   spaces; strip whitespace/hyphens and require ASCII graphic characters.
/// - `microsoft`: rejected (personal Microsoft accounts sign in via OAuth, never password).
/// - `imap` (any non-Gmail server): preserve hyphens, internal spaces, and
///   UTF-8 characters verbatim (RFC 7613), rejecting only empty values,
///   oversized values (> 512 bytes), and NUL/CR/LF control characters.
pub fn normalize_password_for_provider(provider: &str, raw: &str) -> Result<String> {
    if provider.eq_ignore_ascii_case(PROVIDER_MICROSOFT) {
        return Err(EmailError::InvalidInput(
            "Microsoft accounts sign in with Microsoft rather than a password".into(),
        ));
    }
    if provider.eq_ignore_ascii_case(PROVIDER_GMAIL) {
        let cleaned: String = raw
            .chars()
            .filter(|c| !c.is_whitespace() && *c != '-')
            .collect();
        if cleaned.len() < 8
            || cleaned.len() > 128
            || !cleaned.bytes().all(|b| b.is_ascii_graphic())
        {
            return Err(EmailError::InvalidInput(
                "app password must be a valid ASCII password".into(),
            ));
        }
        return Ok(cleaned);
    }

    if raw.is_empty() || raw.len() > 512 || raw.bytes().any(|b| b == 0 || b == b'\r' || b == b'\n')
    {
        return Err(EmailError::InvalidInput(
            "password must be 1 to 512 bytes without line breaks or NUL bytes".into(),
        ));
    }
    Ok(raw.to_owned())
}

/// Normalize a Gmail app password (strip spaces/hyphens) and validate basic shape.
pub fn normalize_app_password(raw: &str) -> Result<String> {
    normalize_password_for_provider(PROVIDER_GMAIL, raw)
}

/// Validate a basic email address string.
pub fn normalize_email_address(raw: &str) -> Result<String> {
    let trimmed = raw.trim().to_ascii_lowercase();
    let Some((local, domain)) = trimmed.split_once('@') else {
        return Err(EmailError::InvalidInput(
            "enter a valid email address".into(),
        ));
    };
    if local.is_empty()
        || domain.is_empty()
        || !domain.contains('.')
        || trimmed.chars().any(char::is_whitespace)
    {
        return Err(EmailError::InvalidInput(
            "enter a valid email address".into(),
        ));
    }
    Ok(trimmed)
}

/// Validate an optional separate IMAP login username (falls back to `account`).
pub fn normalize_imap_username(raw: &str, account: &str) -> Result<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(account.to_owned());
    }
    if trimmed.len() > 256 || trimmed.bytes().any(|b| b == 0 || b == b'\r' || b == b'\n') {
        return Err(EmailError::InvalidInput(
            "enter a valid IMAP username".into(),
        ));
    }
    Ok(trimmed.to_owned())
}

/// Validate an IMAP server hostname or IP literal (no scheme, path, port, or spaces).
pub fn validate_imap_host(raw: &str) -> Result<String> {
    let trimmed = raw.trim();
    let stripped = trimmed
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .unwrap_or(trimmed);
    if stripped.is_empty()
        || stripped.len() > 253
        || stripped.contains("://")
        || stripped.contains('/')
        || stripped
            .chars()
            .any(|c| c.is_whitespace() || c.is_control())
    {
        return Err(EmailError::InvalidInput(
            "enter a valid IMAP server hostname or IP address".into(),
        ));
    }
    if stripped.parse::<IpAddr>().is_ok() {
        return Ok(stripped.to_owned());
    }
    if stripped.contains(':') {
        return Err(EmailError::InvalidInput(
            "enter the IMAP hostname without a port number".into(),
        ));
    }
    Ok(stripped.to_ascii_lowercase())
}

pub fn validate_port(port: u16) -> Result<u16> {
    if port == 0 {
        return Err(EmailError::InvalidInput(
            "IMAP port must be between 1 and 65535".into(),
        ));
    }
    Ok(port)
}

/// Returns true iff `host` is strictly loopback (`localhost`, `127.0.0.0/8`, `::1`).
#[must_use]
pub fn is_loopback_host(host: &str) -> bool {
    let h = host.trim().trim_start_matches('[').trim_end_matches(']');
    if h.eq_ignore_ascii_case("localhost") {
        return true;
    }
    h.parse::<IpAddr>().is_ok_and(|ip| ip.is_loopback())
}

/// Normalize a SHA-256 certificate fingerprint (accepts optional `:` or spaces).
pub fn normalize_cert_sha256(raw: &str) -> Result<String> {
    let cleaned: String = raw
        .chars()
        .filter(|c| !c.is_whitespace() && *c != ':')
        .map(|c| c.to_ascii_lowercase())
        .collect();
    if cleaned.len() != 64 || !cleaned.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(EmailError::InvalidInput(
            "certificate fingerprint must be a 64-character SHA-256 hex digest".into(),
        ));
    }
    Ok(cleaned)
}

/// Enforce that custom CA PEM or leaf SHA-256 pinning is permitted strictly on
/// loopback hosts (such as a local mail bridge) and never on remote servers.
pub fn validate_loopback_trust(
    host: &str,
    ca_cert_pem: Option<&str>,
    cert_sha256: Option<&str>,
) -> Result<()> {
    if (ca_cert_pem.is_some() || cert_sha256.is_some()) && !is_loopback_host(host) {
        return Err(EmailError::InvalidInput(
            "custom certificate trust is allowed for loopback servers only".into(),
        ));
    }
    Ok(())
}

/// Read saved email credentials from `config/journal.json`.
pub fn read_credentials(root: &Path) -> Result<Option<Credentials>> {
    let loaded = solstone_core_journal_config::read_journal_config(root).map_err(storage)?;
    let Some(cfg) = loaded.config else {
        return Ok(None);
    };
    let Some(sec) = cfg.get("email").and_then(Value::as_object) else {
        return Ok(None);
    };
    let Some(account) = sec.get("account").and_then(Value::as_str) else {
        return Ok(None);
    };
    let auth_mode = sec
        .get("auth_mode")
        .and_then(Value::as_str)
        .and_then(AuthMode::parse)
        .unwrap_or(AuthMode::Password);
    let app_password = sec
        .get("app_password")
        .and_then(Value::as_str)
        .unwrap_or("");
    if account.trim().is_empty() || (auth_mode.is_password() && app_password.is_empty()) {
        return Ok(None);
    }
    let provider = sec
        .get("provider")
        .and_then(Value::as_str)
        .unwrap_or(PROVIDER_GMAIL)
        .to_owned();
    let account_subject = sec
        .get("account_subject")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let username = sec
        .get("username")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let oauth_provider_id = sec
        .get("oauth_provider_id")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let oauth_issuer = sec
        .get("oauth_issuer")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let host = sec
        .get("host")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let port = sec
        .get("port")
        .and_then(Value::as_u64)
        .and_then(|v| u16::try_from(v).ok());
    let tls_mode = sec
        .get("tls_mode")
        .and_then(Value::as_str)
        .and_then(TlsMode::parse);
    let ca_cert_pem = sec
        .get("ca_cert_pem")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let cert_sha256 = sec
        .get("cert_sha256")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    Ok(Some(Credentials {
        provider,
        account: account.trim().to_owned(),
        account_subject,
        username,
        app_password: app_password.to_owned(),
        auth_mode,
        oauth_provider_id,
        oauth_issuer,
        host,
        port,
        tls_mode,
        ca_cert_pem,
        cert_sha256,
    }))
}

/// Save or clear email credentials in `config/journal.json` under `"email"`.
pub fn write_credentials(root: &Path, creds: Option<&Credentials>) -> Result<()> {
    solstone_core_journal_config_write::mutate_journal_config(
        root,
        LockOptions::default(),
        |config| {
            match creds {
                Some(c) => {
                    let mut obj = Map::new();
                    obj.insert("provider".to_owned(), Value::String(c.provider.clone()));
                    obj.insert("account".to_owned(), Value::String(c.account.clone()));
                    if let Some(sub) = &c.account_subject {
                        obj.insert("account_subject".to_owned(), Value::String(sub.clone()));
                    }
                    if let Some(u) = &c.username {
                        obj.insert("username".to_owned(), Value::String(u.clone()));
                    }
                    if c.auth_mode.is_password() {
                        obj.insert(
                            "app_password".to_owned(),
                            Value::String(c.app_password.clone()),
                        );
                    } else {
                        obj.insert(
                            "auth_mode".to_owned(),
                            Value::String(c.auth_mode.as_str().to_owned()),
                        );
                    }
                    if let Some(id) = &c.oauth_provider_id {
                        obj.insert("oauth_provider_id".to_owned(), Value::String(id.clone()));
                    }
                    if let Some(iss) = &c.oauth_issuer {
                        obj.insert("oauth_issuer".to_owned(), Value::String(iss.clone()));
                    }
                    if let Some(h) = &c.host {
                        obj.insert("host".to_owned(), Value::String(h.clone()));
                    }
                    if let Some(p) = c.port {
                        obj.insert("port".to_owned(), Value::from(p));
                    }
                    if let Some(t) = c.tls_mode {
                        obj.insert("tls_mode".to_owned(), Value::String(t.as_str().to_owned()));
                    }
                    if let Some(pem) = &c.ca_cert_pem {
                        obj.insert("ca_cert_pem".to_owned(), Value::String(pem.clone()));
                    }
                    if let Some(fp) = &c.cert_sha256 {
                        obj.insert("cert_sha256".to_owned(), Value::String(fp.clone()));
                    }
                    config.insert("email".to_owned(), Value::Object(obj));
                }
                None => {
                    config.remove("email");
                }
            }
            solstone_core_journal_config_write::JournalConfigMutation {
                changed: true,
                value: (),
            }
        },
    )
    .map_err(storage)?;
    Ok(())
}

pub(crate) fn write_private_json<T: Serialize>(root: &Path, rel: &str, value: &T) -> Result<()> {
    let path = root.join(rel);
    if let Some(parent) = path.parent() {
        ensure_private_dir(parent)?;
    }
    let mut bytes = serde_json::to_vec_pretty(value).map_err(storage)?;
    bytes.push(b'\n');
    atomic_replace(&path, &bytes, AtomicWriteOptions { mode: Some(0o600) }).map_err(storage)
}

pub(crate) fn read_json_optional<T: for<'de> Deserialize<'de>>(
    root: &Path,
    rel: &str,
) -> Result<Option<T>> {
    let path = root.join(rel);
    match fs::read(&path) {
        Ok(bytes) => {
            let value = serde_json::from_slice(&bytes).map_err(storage)?;
            Ok(Some(value))
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(storage(e)),
    }
}

pub fn read_account(root: &Path) -> Result<Option<AccountMeta>> {
    read_json_optional(root, ACCOUNT_REL)
}

pub fn write_account(root: &Path, meta: &AccountMeta) -> Result<()> {
    write_private_json(root, ACCOUNT_REL, meta)
}

pub fn read_choice(root: &Path) -> Result<Option<Choice>> {
    read_json_optional(root, CHOICE_REL)
}

pub fn write_choice(root: &Path, choice: &Choice) -> Result<()> {
    write_private_json(root, CHOICE_REL, choice)
}

pub fn read_state(root: &Path) -> Result<SourceState> {
    Ok(read_json_optional(root, STATE_REL)?.unwrap_or_default())
}

pub fn read_state_optional(root: &Path) -> Result<Option<SourceState>> {
    read_json_optional(root, STATE_REL)
}

pub fn write_state(root: &Path, state: &SourceState) -> Result<()> {
    write_private_json(root, STATE_REL, state)
}

pub fn read_decisions(root: &Path) -> Result<Vec<Decision>> {
    let path = root.join(DECISIONS_REL);
    let raw = match fs::read_to_string(&path) {
        Ok(s) => s,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(storage(e)),
    };
    let mut out = Vec::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let d: Decision = serde_json::from_str(trimmed).map_err(storage)?;
        out.push(d);
    }
    Ok(out)
}

pub fn write_decisions(root: &Path, decisions: &[Decision]) -> Result<()> {
    let path = root.join(DECISIONS_REL);
    if let Some(parent) = path.parent() {
        ensure_private_dir(parent)?;
    }
    let mut buf = Vec::new();
    for d in decisions {
        let line = serde_json::to_string(d).map_err(storage)?;
        buf.extend_from_slice(line.as_bytes());
        buf.push(b'\n');
    }
    atomic_replace(&path, &buf, AtomicWriteOptions { mode: Some(0o600) }).map_err(storage)
}

pub fn read_landed(root: &Path) -> Result<Vec<LandedRecord>> {
    let path = root.join(LANDED_REL);
    let raw = match fs::read_to_string(&path) {
        Ok(s) => s,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(storage(e)),
    };
    let mut out = Vec::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let r: LandedRecord = serde_json::from_str(trimmed).map_err(storage)?;
        out.push(r);
    }
    Ok(out)
}

pub fn write_landed(root: &Path, records: &[LandedRecord]) -> Result<()> {
    let path = root.join(LANDED_REL);
    if let Some(parent) = path.parent() {
        ensure_private_dir(parent)?;
    }
    let mut buf = Vec::new();
    for r in records {
        let line = serde_json::to_string(r).map_err(storage)?;
        buf.extend_from_slice(line.as_bytes());
        buf.push(b'\n');
    }
    atomic_replace(&path, &buf, AtomicWriteOptions { mode: Some(0o600) }).map_err(storage)
}

pub fn read_parent_links(root: &Path) -> Result<Vec<ParentLinkRecord>> {
    let path = root.join(PARENT_LINKS_REL);
    let raw = match fs::read_to_string(&path) {
        Ok(s) => s,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(storage(e)),
    };
    let mut out = Vec::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        out.push(serde_json::from_str(trimmed).map_err(storage)?);
    }
    Ok(out)
}

pub fn write_parent_links(root: &Path, records: &[ParentLinkRecord]) -> Result<()> {
    let path = root.join(PARENT_LINKS_REL);
    if let Some(parent) = path.parent() {
        ensure_private_dir(parent)?;
    }
    let mut buf = Vec::new();
    for r in records {
        let line = serde_json::to_string(r).map_err(storage)?;
        buf.extend_from_slice(line.as_bytes());
        buf.push(b'\n');
    }
    atomic_replace(&path, &buf, AtomicWriteOptions { mode: Some(0o600) }).map_err(storage)
}

pub fn read_runs(root: &Path) -> Result<Vec<SyncRunRecord>> {
    Ok(read_json_optional(root, RUNS_REL)?.unwrap_or_default())
}

pub fn write_runs(root: &Path, runs: &[SyncRunRecord]) -> Result<()> {
    write_private_json(root, RUNS_REL, &runs)
}

/// Read persisted mailbox-deletion confirmation state.
///
/// Missing or unreadable files fail closed to empty state so no pending
/// deletion or vanish window can confirm without fresh observations.
pub fn read_deletion_guard(root: &Path) -> Result<DeletionGuardState> {
    let path = root.join(DELETION_GUARD_REL);
    let bytes = match fs::read(&path) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Ok(DeletionGuardState::default());
        }
        Err(e) => return Err(storage(e)),
    };
    match serde_json::from_slice(&bytes) {
        Ok(state) => Ok(state),
        Err(_) => {
            log::warn!("email sync: resetting unreadable deletion guard state");
            Ok(DeletionGuardState::default())
        }
    }
}

pub fn write_deletion_guard(root: &Path, guard: &DeletionGuardState) -> Result<()> {
    write_private_json(root, DELETION_GUARD_REL, guard)
}

pub fn clear_deletion_guard(root: &Path) {
    let _ = fs::remove_file(root.join(DELETION_GUARD_REL));
}

/// The files the journal keeps only because it scanned the connected mailbox:
/// the header index with its SQLite side files, the provider UID maps, the
/// saved choice, and the deletion guard.
fn mailbox_scan_paths(root: &Path) -> Vec<PathBuf> {
    let index = header_cache_path(root);
    let mut paths = vec![index.clone()];
    for suffix in ["-wal", "-shm", "-journal"] {
        let mut side = index.clone().into_os_string();
        side.push(suffix);
        paths.push(PathBuf::from(side));
    }
    paths.extend([
        cache_dir(root).join("gmail-uids.json"),
        cache_dir(root).join("microsoft-uids.json"),
        root.join(DELETION_GUARD_REL),
        root.join(crate::reconcile::REWRITE_PATH),
    ]);
    paths
}

/// Whether anything kept from scanning a mailbox is still on disk.
#[must_use]
pub fn mailbox_scan_present(root: &Path) -> bool {
    mailbox_scan_paths(root).iter().any(|p| p.exists()) || root.join(CHOICE_REL).exists()
}

/// Remove what the journal learned from scanning the mailbox. With
/// `keep_landed_decisions` (an owner's disconnect), `decisions.jsonl` keeps only
/// the rows for messages already brought in, which carry identifiers and
/// locators, never correspondents or subjects: they keep a reconnect from
/// bringing a second copy in and let mailbox deletions still be honoured.
/// Without it (switching to another account), the decisions go too.
///
/// What the owner brought in (`landed.jsonl`, `parent_links.jsonl`, `runs.json`,
/// attachment bookkeeping and the landed segments) is never touched. The
/// caller holds the sync lock and the choice lock. A file already gone counts
/// as removed. The index files go first; on a switch, if any of them cannot be
/// removed the error is returned before the saved choice and the decisions are
/// touched, so the mailbox that stays connected keeps them. Any other failure
/// is returned after trying every file.
pub fn drop_mailbox_scan(root: &Path, keep_landed_decisions: bool) -> Result<()> {
    fn remove(path: &Path, failed: &mut Vec<String>) {
        match fs::remove_file(path) {
            Ok(()) => {}
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
            Err(err) => failed.push(format!(
                "{}: {err}",
                path.file_name()
                    .map_or_else(String::new, |n| n.to_string_lossy().into_owned())
            )),
        }
    }
    fn report(failed: &[String]) -> Result<()> {
        if failed.is_empty() {
            Ok(())
        } else {
            Err(EmailError::Storage(format!(
                "could not remove the mailbox index: {}",
                failed.join(", ")
            )))
        }
    }
    let mut failed = Vec::new();
    for path in mailbox_scan_paths(root) {
        remove(&path, &mut failed);
    }
    // On a switch, a mailbox that stays connected keeps its choice and
    // decisions. A disconnect removes them regardless, as the owner was told.
    if !keep_landed_decisions {
        report(&failed)?;
    }
    remove(&root.join(CHOICE_REL), &mut failed);
    let decisions = root.join(DECISIONS_REL);
    if keep_landed_decisions && decisions.is_file() {
        let landed = current_landed_keys(root, &read_landed(root)?)?;
        let kept: Vec<Decision> = read_decisions(root)?
            .into_iter()
            .filter(|d| landed.contains(&d.key))
            .collect();
        if kept.is_empty() {
            remove(&decisions, &mut failed);
        } else {
            write_decisions(root, &kept)?;
        }
    } else {
        remove(&decisions, &mut failed);
    }
    report(&failed)
}

/// Remove the transient fetched-bodies holding folder (`cache/email/bodies/`).
pub fn clear_transient_bodies(root: &Path) {
    let dir = bodies_dir(root);
    if dir.exists() {
        let _ = fs::remove_dir_all(&dir);
    }
}

pub(crate) struct PreviewKeys {
    pub landed: BTreeSet<String>,
    pub copies: BTreeMap<String, bool>,
}

pub(crate) fn preview_keys(root: &Path, decisions: &[Decision]) -> Result<PreviewKeys> {
    let landed = read_landed(root)?;
    let Some(account) = read_account(root)? else {
        return Ok(PreviewKeys {
            landed: landed_key_set(&landed),
            copies: BTreeMap::new(),
        });
    };
    let identity = AccountIdentity::from_meta(&account);
    Ok(PreviewKeys {
        landed: identity.landed_keys(&landed),
        copies: identity.copied_messages(&landed, decisions, None),
    })
}

pub(crate) fn current_landed_keys(
    root: &Path,
    landed: &[LandedRecord],
) -> Result<BTreeSet<String>> {
    Ok(read_account(root)?.map_or_else(
        || landed_key_set(landed),
        |meta| AccountIdentity::from_meta(&meta).landed_keys(landed),
    ))
}

/// Map every landed `email_key` to whether its exchange is currently live in
/// the journal (transcript file exists, segment is not tombstoned, and when a
/// segment carries multiple landed records, the exchange row itself is present).
#[must_use]
pub fn live_landed_map(root: &Path, landed: &[LandedRecord]) -> BTreeMap<String, bool> {
    landed
        .iter()
        .zip(landed_liveness(root, landed))
        .map(|(r, live)| (r.key.clone(), live))
        .collect()
}

pub(crate) fn landed_liveness(root: &Path, landed: &[LandedRecord]) -> Vec<bool> {
    let mut counts_by_seg: HashMap<&str, usize> = HashMap::new();
    for rec in landed {
        *counts_by_seg.entry(rec.segment_rel.as_str()).or_insert(0) += 1;
    }
    let mut segment_keys: HashMap<&str, Option<BTreeSet<String>>> = HashMap::new();
    let mut out = Vec::with_capacity(landed.len());
    for rec in landed {
        let seg_dir = root.join("chronicle").join(&rec.segment_rel);
        let transcript = seg_dir.join("conversation_transcript.jsonl");
        let seg_live = transcript.is_file() && !seg_dir.join("tombstone.json").is_file();
        let live = if !seg_live {
            false
        } else if counts_by_seg
            .get(rec.segment_rel.as_str())
            .copied()
            .unwrap_or(0)
            > 1
        {
            let present = segment_keys
                .entry(rec.segment_rel.as_str())
                .or_insert_with(|| {
                    let raw = fs::read_to_string(&transcript).ok()?;
                    let mut keys = BTreeSet::new();
                    for line in raw.lines().skip(1) {
                        if let Ok(val) = serde_json::from_str::<Value>(line)
                            && let Some(k) = val.pointer("/email/key").and_then(Value::as_str)
                        {
                            keys.insert(k.to_owned());
                        }
                    }
                    Some(keys)
                });
            present.as_ref().is_some_and(|keys| keys.contains(&rec.key))
        } else {
            true
        };
        out.push(live);
    }
    out
}

/// Set of all email keys ever landed (including those later deleted by the owner).
#[must_use]
pub fn landed_key_set(landed: &[LandedRecord]) -> BTreeSet<String> {
    landed.iter().map(|r| r.key.clone()).collect()
}

/// Map of `key -> Decision` from a slice.
#[must_use]
pub fn decision_map(decisions: &[Decision]) -> HashMap<String, Decision> {
    decisions
        .iter()
        .map(|d| (d.key.clone(), d.clone()))
        .collect()
}

/// Read the journal's configured timezone from `config/journal.json`, falling
/// back to the system timezone or UTC.
#[must_use]
pub fn journal_timezone(root: &Path) -> jiff::tz::TimeZone {
    if let Ok(loaded) = solstone_core_journal_config::read_journal_config(root)
        && let Some(cfg) = loaded.config
        && let Some(tz_name) = cfg
            .get("journal")
            .and_then(|j| j.get("timezone"))
            .and_then(Value::as_str)
            .or_else(|| cfg.get("timezone").and_then(Value::as_str))
        && let Ok(tz) = jiff::tz::TimeZone::get(tz_name)
    {
        return tz;
    }
    jiff::tz::TimeZone::try_system().unwrap_or(jiff::tz::TimeZone::UTC)
}

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! End-to-end email source orchestration: connect, resumable header scan,
//! choice-before-sync, newest-first batched fetch/extract/land, re-reach,
//! status projection, password rotation, and disconnect.

mod landing;

use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};

use jiff::Timestamp;
use jiff::tz::TimeZone;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use solstone_core_journal_io::atomic::{AtomicWriteOptions, atomic_replace};

use solstone_core_oauth::ssrf::{OAuthHttpClient, SsrfHttpsClient};

use crate::cache::HeaderCache;
use crate::choice::AttachmentScope;
use crate::choice::{
    Accounting, Choice, ChoicePreview, compute_accounting, detect_folder_cap, earliest_sent_month,
    preview_choice,
};
use crate::error::{EmailError, Result};
use crate::extract::{
    self, ANSWERED_NO_TEXT_FALLBACK, CAP_CHARS, Evidence, Extracted, ForwardedBlock, cap_text,
    owner_fallback_text,
};
use crate::imap::{
    DEFAULT_RECONNECT_BACKOFF, DEFAULT_RECONNECT_RETRIES, ImapSource, MailboxInfo,
    ReconnectingImapSource, WireAudit,
};
use crate::model::{BodyChoice, Header, MessageType, Part, RangePreset, choose_body};
use crate::reconcile::{self, DeletionReconcileHook};
use crate::select::{
    Decision, RULES_VERSION, STALE_SKIP_BEFORE_VERSION, evaluate_decisions, is_owner,
    learn_owner_aliases,
};
use crate::store::{
    self, AccountIdentity, AccountMeta, AuthMode, EMAIL_STREAM, ImapConnectionConfig, LandedRecord,
    PROVIDER_GMAIL, PROVIDER_MICROSOFT, ParentLinkRecord, SourceState, SyncRunRecord, TlsMode,
};

const SCAN_PAGE_SIZE: u32 = 250;
const FETCH_BATCH_SIZE: usize = 50;

/// Summary returned by [`run_header_scan`].
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ScanReport {
    pub mailbox: String,
    pub checked: u64,
    pub total: u64,
    pub sent_found: usize,
    pub eligible_sent: usize,
    pub left_out_total: usize,
    pub complete: bool,
    pub earliest_month: Option<String>,
    pub folder_cap_warning: Option<u64>,
    pub wire: WireAudit,
}

fn default_true() -> bool {
    true
}

/// One written email segment created during a sync batch, ready for publication
/// into the stream record, search indexer, and supervisor event bus.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct CreatedEmailSegment {
    pub day: String,
    pub segment: String,
    pub file: PathBuf,
    #[serde(default)]
    pub attachment_files: Vec<PathBuf>,
    /// True when `conversation_transcript.jsonl` was newly created in this batch;
    /// false for late-landing attachment-only notices on an already-published segment.
    #[serde(default = "default_true")]
    pub transcript_created: bool,
}

/// Summary returned by [`run_sync`].
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SyncReport {
    pub run_id: Option<String>,
    pub scanned: u64,
    pub landed_messages: usize,
    pub landed_segments: usize,
    pub skipped_already_landed: usize,
    pub missing_in_mailbox: usize,
    /// Exchanges left for a later sync because a message in them is too large or
    /// didn't arrive whole.
    #[serde(default)]
    pub left_out_in_mailbox: usize,
    #[serde(default)]
    pub deleted_in_mailbox: usize,
    #[serde(default)]
    pub stripped_parents_in_mailbox: usize,
    pub wire: WireAudit,
    #[serde(default)]
    pub created_segments: Vec<CreatedEmailSegment>,
}

/// Options for [`run_sync`].
#[derive(Clone, Debug, Default)]
pub struct SyncOptions {
    /// Stop after landing at most this many exchanges (used by tests to
    /// exercise interrupted-sync resume cleanly).
    pub max_messages: Option<usize>,
    /// Override selection rules version (defaults to [`RULES_VERSION`]).
    pub rules_version: Option<u32>,
    /// Override stale-skip re-reach threshold (defaults to [`STALE_SKIP_BEFORE_VERSION`]).
    pub stale_before_version: Option<u32>,
    /// Skip acquiring the file lock when the caller already holds it.
    pub lock_held: bool,
}

/// Canonical `/app/sources/api/email` JSON snapshot.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StatusSnapshot {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub connection: Option<String>,
    pub source: &'static str,
    pub state: &'static str,
    pub phase: String,
    pub provider: String,
    #[serde(default)]
    pub auth_mode: AuthMode,
    /// View-only Gmail sign-in is shown only when this build offers it.
    #[serde(default)]
    pub gmail_sign_in_offered: bool,
    /// View-only Microsoft Outlook sign-in is shown only when this build offers it.
    #[serde(default)]
    pub microsoft_sign_in_offered: bool,
    /// How this journal keeps provider sign-ins on this computer.
    pub sign_in_custody: crate::sign_in::SignInCustody,
    /// Set once, in the first snapshot after an app password was switched to
    /// a Google sign-in.
    #[serde(default)]
    pub gmail_switch_receipt: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub oauth_provider_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub oauth_issuer: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub host: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub port: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tls_mode: Option<TlsMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sent_folder_override: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scanned_folders: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cert_sha256: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attention_reason: Option<String>,
    pub connected: bool,
    pub syncing: bool,
    pub scan: ScanSnapshot,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_progress: Option<crate::attachment_sync::FileProgress>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub choice: Option<ChoiceSnapshot>,
    pub sync: SyncSnapshot,
    pub accounting: Accounting,
    pub runs: Vec<RunSnapshot>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ScanSnapshot {
    pub complete: bool,
    pub paused: bool,
    pub checked: u64,
    pub total: u64,
    pub sent_found: usize,
    pub eligible_sent: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub earliest_month: Option<String>,
    pub bodies_read: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub folder_cap_warning: Option<u64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ChoiceSnapshot {
    #[serde(default)]
    pub attachments: AttachmentScope,
    #[serde(default)]
    pub keep_originals: bool,
    pub range: RangePreset,
    pub types: Vec<MessageType>,
    pub covered_ranges: Vec<RangePreset>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub confirmed_at_ms: Option<i64>,
    pub updated_at: String,
}

/// Presets covered by an existing historical range choice (for widen-mode UI tags).
#[must_use]
pub fn covered_ranges_for(range: RangePreset) -> Vec<RangePreset> {
    match range {
        RangePreset::None => Vec::new(),
        RangePreset::Last30d => vec![RangePreset::Last30d],
        RangePreset::Last6m => vec![RangePreset::Last30d, RangePreset::Last6m],
        RangePreset::Last1y => vec![
            RangePreset::Last30d,
            RangePreset::Last6m,
            RangePreset::Last1y,
        ],
        RangePreset::All => vec![
            RangePreset::Last30d,
            RangePreset::Last6m,
            RangePreset::Last1y,
            RangePreset::All,
        ],
    }
}

/// Lightweight read-only catalog state for email sync (`GET /app/sources/api/catalog`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EmailCatalogState {
    Connected,
    SettingUp,
    Attention,
    Disconnected,
    Available,
}

/// Fast read-only email catalog summary matching [`needs_attention`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EmailCatalogSummary {
    pub state: EmailCatalogState,
    pub attention_reason: Option<String>,
}

/// Fast non-blocking check for Home/rail attention badges: true iff credentials
/// exist and the last check/sync recorded an unresolved attention reason.
#[must_use]
pub fn needs_attention(root: &Path) -> bool {
    catalog_summary(root).state == EmailCatalogState::Attention
}

/// Fast O(1) read-only summary for the discovery catalog. Reads only
/// credentials, `state.json`, and `choice.json` (never `decisions.json`,
/// `landed.json`, `runs`, or `chronicle/`), and matches [`needs_attention`]
/// identically on every attention state.
#[must_use]
pub fn catalog_summary(root: &Path) -> EmailCatalogSummary {
    let Ok(Some(creds)) = store::read_credentials(root) else {
        let phase = store::read_state(root)
            .ok()
            .map(|s| s.phase)
            .unwrap_or_default();
        return EmailCatalogSummary {
            state: if phase == "disconnected" {
                EmailCatalogState::Disconnected
            } else {
                EmailCatalogState::Available
            },
            attention_reason: None,
        };
    };
    if let Some(reason) = sign_in_attention(root, creds.auth_mode) {
        return EmailCatalogSummary {
            state: EmailCatalogState::Attention,
            attention_reason: Some(reason.to_owned()),
        };
    }
    let state = match store::read_state(root) {
        Ok(s) => s,
        Err(_) => {
            return EmailCatalogSummary {
                state: EmailCatalogState::Attention,
                attention_reason: Some("storage".to_owned()),
            };
        }
    };
    if let Some(reason) = state.attention_reason.clone() {
        return EmailCatalogSummary {
            state: EmailCatalogState::Attention,
            attention_reason: Some(reason),
        };
    }
    let choice_exists = store::read_choice(root).ok().flatten().is_some();
    if matches!(state.phase.as_str(), "scanning" | "scan_paused") || !choice_exists {
        return EmailCatalogSummary {
            state: EmailCatalogState::SettingUp,
            attention_reason: None,
        };
    }
    EmailCatalogSummary {
        state: EmailCatalogState::Connected,
        attention_reason: None,
    }
}

/// Whether checking older email files needs an action on the email source.
pub fn file_history_needs_owner(root: &Path, state: &SourceState) -> bool {
    state.file_history_done < state.file_history_total
        && store::read_credentials(root)
            .ok()
            .flatten()
            .is_some_and(|creds| {
                state.attention_reason.is_some()
                    || sign_in_attention(root, creds.auth_mode).is_some()
            })
}

/// Record a sync that stopped on `err`: persist attention for owner-actionable faults,
/// or record transient retry telemetry without raising red `needs_attention`.
pub fn record_sync_failure(root: &Path, err: &EmailError) -> Result<()> {
    // Missing Google access is derived by the holder at read time. A child
    // cannot know if an install or promotion has just superseded its read.
    if matches!(err, EmailError::GmailSignInNeeded) {
        return Ok(());
    }
    if let Some(reason) = err.attention_reason() {
        return record_attention(root, reason);
    }
    count_sync_fault(root, err)
}

fn count_sync_fault(root: &Path, err: &EmailError) -> Result<()> {
    let Some(fault) = err.sync_fault_reason() else {
        return Ok(());
    };
    let mut state = store::read_state(root)?;
    state.failed_syncs = state.failed_syncs.saturating_add(1);
    state.sync_fault = Some(fault.to_owned());
    store::write_state(root, &state)
}

fn clear_sync_faults(state: &mut SourceState) {
    state.failed_syncs = 0;
    state.sync_fault = None;
}

/// Record a sync that stopped on a fault, or reset the count once one completes.
fn record_sync_outcome<T>(root: &Path, outcome: &Result<T>) {
    let recorded = match outcome {
        Err(err) => record_sync_failure(root, err),
        Ok(_) => store::read_state(root).and_then(|mut state| {
            if state.failed_syncs == 0 && state.sync_fault.is_none() {
                return Ok(());
            }
            clear_sync_faults(&mut state);
            store::write_state(root, &state)
        }),
    };
    if let Err(err) = recorded {
        log::warn!("email sync could not record how it ended: {err}");
    }
}

/// Attention a connected mailbox needs because of where its sign-in stands:
/// a sign-in that is absent or will not open here asks for a fresh one; a key
/// store that is down, or a sign-in held by the running journal, needs none.
fn sign_in_attention(root: &Path, mode: AuthMode) -> Option<&'static str> {
    use crate::sign_in::Presence;
    if crate::sign_in::blocked_by_keyring(root, mode) {
        return Some("keyring_locked");
    }
    match crate::sign_in::presence(root, mode) {
        Some(Presence::Held) if mode.is_oauth() && !crate::oauth::has_oauth_tokens(root) => {
            Some("auth_oauth_required")
        }
        Some(presence) => {
            crate::sign_in::presence_error(mode, presence).and_then(|err| err.attention_reason())
        }
        None => None,
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SyncSnapshot {
    pub active: bool,
    pub done: usize,
    pub total: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_added_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_checked_at: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RunSnapshot {
    pub id: String,
    pub synced_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub range_label: Option<RangePreset>,
    pub messages: usize,
    pub live_messages: usize,
    pub live_segments: usize,
}

struct BodiesCleanup<'a>(&'a Path);

impl Drop for BodiesCleanup<'_> {
    fn drop(&mut self) {
        store::clear_transient_bodies(self.0);
    }
}

/// Record a credential or IMAP access failure as `needs_attention` on disk.
pub fn record_attention(root: &Path, reason: &str) -> Result<()> {
    let mut state = store::read_state(root)?;
    state.phase = "needs_attention".to_owned();
    state.attention_reason = Some(reason.to_owned());
    state.fetching_active = false;
    store::write_state(root, &state)
}

/// Verify Gmail credentials against a read-only IMAP source and prepare the
/// account for its header-only scan (0 bodies read).
pub fn connect_and_verify(
    root: &Path,
    email: &str,
    app_password: &str,
    source: &mut dyn ImapSource,
    now: Timestamp,
) -> Result<MailboxInfo> {
    let cfg = ImapConnectionConfig::gmail(email, app_password)?;
    let mailboxes = connect_and_verify_config(root, &cfg, source, now)?;
    mailboxes
        .into_iter()
        .next()
        .ok_or(EmailError::AllMailHidden)
}

/// Verify any Gmail, Microsoft Graph, or general IMAP [`ImapConnectionConfig`]
/// against a read-only source, persist credentials and non-secret metadata, and
/// prepare the account for its header-only scan (0 bodies read).
pub fn connect_and_verify_config(
    root: &Path,
    config: &ImapConnectionConfig,
    source: &mut dyn ImapSource,
    now: Timestamp,
) -> Result<Vec<MailboxInfo>> {
    connect_and_verify_config_with_google(root, config, source, now, &SsrfHttpsClient::new())
}

pub fn connect_and_verify_config_with_google(
    root: &Path,
    config: &ImapConnectionConfig,
    source: &mut dyn ImapSource,
    now: Timestamp,
    google: &dyn OAuthHttpClient,
) -> Result<Vec<MailboxInfo>> {
    let _lock = store::hold_sync_lock(root)?;
    let mailboxes = source.list_mailboxes()?;
    connect_and_verify_config_locked(root, config, &mailboxes, now, google, || {})?;
    Ok(mailboxes)
}

/// Commit verified `mailboxes` and connection metadata while the caller already
/// holds `config/email/sync.lock`. Once the credentials change, later metadata
/// errors must not put an old grant back under the new address.
pub fn connect_and_verify_config_locked(
    root: &Path,
    config: &ImapConnectionConfig,
    mailboxes: &[MailboxInfo],
    now: Timestamp,
    google: &dyn OAuthHttpClient,
    on_saved: impl FnOnce(),
) -> Result<()> {
    if mailboxes.is_empty() {
        return Err(if config.is_gmail() {
            EmailError::AllMailHidden
        } else {
            EmailError::Protocol("no selectable personal mail folders were found".into())
        });
    }
    store::clear_cancel(root);

    landing::recover(root)?;
    let prev_account = store::read_account(root)?;
    let same_account = prev_account.as_ref().is_some_and(|a| {
        if config.is_microsoft() {
            a.provider.eq_ignore_ascii_case(PROVIDER_MICROSOFT)
                && a.account_subject.is_some()
                && a.account_subject == config.account_subject
        } else {
            a.account.eq_ignore_ascii_case(&config.account)
                && a.provider.eq_ignore_ascii_case(&config.provider)
                && (config.is_gmail()
                    || a.host
                        .as_deref()
                        .is_some_and(|h| h.eq_ignore_ascii_case(&config.host)))
        }
    });

    let choice_lock = store::hold_choice_lock(root)?;
    let prior_choice = if same_account {
        None
    } else {
        store::read_choice(root)?
    };
    if !same_account {
        // Switching accounts resets the rebuildable header cache, decisions,
        // and choice, while leaving previously landed exchanges intact. It runs
        // before the new credentials are saved, so a file that cannot be
        // removed leaves the previous mailbox connected with its choice and
        // decisions; if its index went, it scans again on its next run.
        if let Err(err) = store::drop_mailbox_scan(root, false) {
            if let Some(choice) = &prior_choice {
                store::write_choice(root, choice)?;
            }
            if !store::header_cache_path(root).is_file()
                && let Ok(mut prior) = store::read_state(root)
                && prior.scan_complete
            {
                prior.scan_complete = false;
                if let Err(state_err) = store::write_state(root, &prior) {
                    log::warn!("email: could not mark the mailbox for a new scan: {state_err}");
                }
            }
            return Err(err);
        }
    }
    if let Err(err) = store::write_credentials(root, Some(&config.to_credentials())) {
        if let Some(choice) = prior_choice {
            store::write_choice(root, &choice)?;
        }
        return Err(err);
    }
    on_saved();
    drop(choice_lock);

    if !config.auth_mode.is_oauth() {
        crate::oauth::forget_if_present(root)?;
    }
    if !config.auth_mode.is_gmail_api() {
        crate::gmail::sign_out(root, google)?;
    }
    if !config.auth_mode.is_microsoft_graph() {
        crate::sign_in::remove_microsoft(root)?;
    }
    // Serialize the installed metadata with settings after network work.
    let _choice_lock = store::hold_choice_lock(root)?;
    if !same_account && store::read_choice(root)?.is_some() {
        return Err(EmailError::Storage(
            "could not clear the previous mailbox choice".into(),
        ));
    }

    let mut aliases = prev_account
        .as_ref()
        .filter(|_| same_account)
        .map(|a| {
            let mut list = a.owner_aliases.clone();
            if !a.account.is_empty() && !list.iter().any(|x| x.eq_ignore_ascii_case(&a.account)) {
                list.push(a.account.clone());
            }
            list
        })
        .unwrap_or_default();
    if !aliases
        .iter()
        .any(|a| a.eq_ignore_ascii_case(&config.account))
    {
        aliases.push(config.account.clone());
    }
    for extra in &config.extra_owner_aliases {
        if let Ok(norm) = store::normalize_email_address(extra)
            && !aliases.iter().any(|a| a.eq_ignore_ascii_case(&norm))
        {
            aliases.push(norm);
        }
    }
    let primary_mailbox = mailboxes
        .first()
        .map(|m| m.name.clone())
        .unwrap_or_default();
    let scanned_mailboxes: Vec<String> = mailboxes.iter().map(|m| m.name.clone()).collect();
    let custom_username = config.username != config.account;
    let has_imap_coords = !config.is_gmail() && !config.is_microsoft();

    let meta = AccountMeta {
        provider: config.provider.clone(),
        account: config.account.clone(),
        account_subject: config.account_subject.clone(),
        mailbox: primary_mailbox,
        owner_aliases: aliases,
        connected_at: now.to_string(),
        disconnected_at: None,
        auth_mode: config.auth_mode,
        oauth_provider_id: config.oauth_provider_id.clone(),
        oauth_issuer: config.oauth_issuer.clone(),
        host: has_imap_coords.then(|| config.host.clone()),
        port: has_imap_coords.then_some(config.port),
        tls_mode: has_imap_coords.then_some(config.tls_mode),
        username: custom_username.then(|| config.username.clone()),
        sent_folder_override: config.sent_folder_override.clone(),
        extra_owner_aliases: config.extra_owner_aliases.clone(),
        scanned_mailboxes,
        cert_sha256: config.cert_sha256.clone(),
    };
    store::write_account(root, &meta)?;

    let total_exists: u64 = mailboxes.iter().map(|m| u64::from(m.exists)).sum();
    let folder_cap_warning = if config.is_gmail() {
        mailboxes
            .first()
            .and_then(|mb| detect_folder_cap(u64::from(mb.exists)))
    } else {
        None
    };

    let mut state = if same_account {
        store::read_state(root)?
    } else {
        SourceState::default()
    };
    if !store::header_cache_path(root).is_file() {
        // Nothing scanned on this computer (dropped at disconnect, or never
        // built): scan before asking for or using a choice.
        state.scan_complete = false;
    }
    state.attention_reason = None;
    state.lock_seen = false;
    state.missed_for_lock = false;
    state.temporary_google =
        solstone_core_sign_in_custody::in_memory(root, crate::sign_in::GMAIL_SIGN_IN_REL);
    clear_sync_faults(&mut state);
    state.scan_paused = false;
    if !same_account || total_exists > 0 {
        state.scan_total = total_exists;
    }
    state.folder_cap_warning = folder_cap_warning;
    state.phase = if same_account && state.scan_complete {
        if store::read_choice(root)?.is_some() {
            "steady".to_owned()
        } else {
            "awaiting_choice".to_owned()
        }
    } else {
        "scanning".to_owned()
    };
    store::write_state(root, &state)?;
    Ok(())
}

/// Replace the stored password after verifying it against a read-only IMAP
/// session, clearing `needs_attention` without losing scan state or choices.
pub fn update_password(
    root: &Path,
    new_password: &str,
    source: &mut dyn ImapSource,
) -> Result<MailboxInfo> {
    let _lock = store::hold_sync_lock(root)?;
    update_password_locked(root, new_password, source, &SsrfHttpsClient::new())
}

/// The caller holds the sync lock from choosing the account through verification.
pub fn update_password_locked(
    root: &Path,
    new_password: &str,
    source: &mut dyn ImapSource,
    google: &dyn OAuthHttpClient,
) -> Result<MailboxInfo> {
    let account = store::read_account(root)?.ok_or(EmailError::NotConnected)?;
    if account.provider.eq_ignore_ascii_case(PROVIDER_MICROSOFT)
        || account.auth_mode.is_microsoft_graph()
    {
        return Err(EmailError::InvalidInput(
            "Microsoft accounts sign in with Microsoft rather than a password".into(),
        ));
    }
    let normalized = store::normalize_password_for_provider(&account.provider, new_password)?;
    let mailboxes = source.list_mailboxes()?;
    let mb = mailboxes
        .into_iter()
        .next()
        .ok_or_else(|| EmailError::Protocol("no selectable mail folders were found".into()))?;
    let mut creds = store::read_credentials(root)?.unwrap_or(store::Credentials {
        provider: account.provider.clone(),
        account: account.account.clone(),
        account_subject: None,
        username: account.username.clone(),
        app_password: String::new(),
        auth_mode: AuthMode::Password,
        oauth_provider_id: None,
        oauth_issuer: None,
        host: account.host.clone(),
        port: account.port,
        tls_mode: account.tls_mode,
        ca_cert_pem: None,
        cert_sha256: account.cert_sha256.clone(),
    });
    creds.auth_mode = AuthMode::Password;
    creds.oauth_provider_id = None;
    creds.oauth_issuer = None;
    creds.app_password = normalized;
    store::write_credentials(root, Some(&creds))?;
    crate::oauth::forget_if_present(root)?;
    // A stopped Google sign-in recovered with an app password reads over IMAP from now on.
    crate::gmail::sign_out(root, google)?;

    let mut state = store::read_state(root)?;
    state.attention_reason = None;
    state.lock_seen = false;
    state.missed_for_lock = false;
    state.temporary_google =
        solstone_core_sign_in_custody::in_memory(root, crate::sign_in::GMAIL_SIGN_IN_REL);
    clear_sync_faults(&mut state);
    state.phase = if !state.scan_complete {
        if state.scan_paused {
            "scan_paused".to_owned()
        } else {
            "scanning".to_owned()
        }
    } else if store::read_choice(root)?.is_some() {
        "steady".to_owned()
    } else {
        "awaiting_choice".to_owned()
    };
    store::write_state(root, &state)?;
    Ok(mb)
}

/// Disconnect email, withdrawing a readable Google sign-in when present, and
/// drop what the journal learned from scanning the mailbox (header index, UID
/// maps, choice, and the decisions about messages it did not bring in), so a
/// reconnect scans again and asks for a choice. All exchanges already in the
/// journal, their decisions, and the landed/tombstone ledger stay.
pub fn disconnect(root: &Path, now: Timestamp) -> Result<()> {
    disconnect_with_google(root, now, &SsrfHttpsClient::new())
}

pub fn disconnect_with_google(
    root: &Path,
    now: Timestamp,
    google: &dyn OAuthHttpClient,
) -> Result<()> {
    store::request_cancel(root)?;
    let _lock = store::hold_sync_lock(root)?;
    {
        let _choice_lock = store::hold_choice_lock(root)?;
        store::write_credentials(root, None)?;
    }
    crate::oauth::forget_if_present(root)?;
    crate::gmail::sign_out(root, google)?;
    // Already under sync.lock so an in-flight token refresh that completed
    // concurrently with disconnect cannot leave tokens behind.
    crate::sign_in::remove_microsoft(root)?;
    store::clear_transient_bodies(root);
    store::clear_cancel(root);

    if let Some(mut account) = store::read_account(root)? {
        account.disconnected_at = Some(now.to_string());
        store::write_account(root, &account)?;
    }
    drop_scan_locked(root)
}

/// Drop the mailbox scan and reset scan progress to `disconnected`. The caller
/// holds the sync lock. State is written even when a file could not be
/// removed, so the owner sees the disconnect, and the error is returned so it
/// is retried (by the owner, or at the next journal start).
fn drop_scan_locked(root: &Path) -> Result<()> {
    // The disconnected state is written even when the drop fails (or its lock
    // is busy), so the start-up sweep finishes the drop later.
    let recovered = landing::recover(root);
    let dropped =
        store::hold_choice_lock(root).and_then(|_choice_lock| store::drop_mailbox_scan(root, true));
    let dropped = dropped.and(recovered);
    let prior = store::read_state(root).unwrap_or_default();
    let state = SourceState {
        phase: "disconnected".to_owned(),
        last_added_at: prior.last_added_at,
        last_checked_at: prior.last_checked_at,
        ..SourceState::default()
    };
    store::write_state(root, &state)?;
    dropped
}

/// Remove a mailbox scan an earlier version left behind when the owner
/// disconnected. Runs once at journal start; does nothing unless the source is
/// disconnected (no saved credentials, phase `disconnected`) and something is
/// left, and skips quietly when a scan or sync holds the lock.
pub fn drop_scan_left_by_disconnect(root: &Path) -> Result<bool> {
    if !store::mailbox_scan_present(root) {
        return Ok(false);
    }
    let Ok(_lock) = store::try_hold_sync_lock(root) else {
        return Ok(false);
    };
    if store::read_credentials(root)?.is_some()
        || store::read_state_optional(root)?.is_none_or(|s| s.phase != "disconnected")
        || !store::mailbox_scan_present(root)
    {
        return Ok(false);
    }
    drop_scan_locked(root)?;
    Ok(true)
}

/// Run (or resume, or catch up) the read-only header-only scan into
/// `cache/email/headers.sqlite` and evaluate selection decisions.
///
/// Reads **zero** message bodies.
pub fn run_header_scan(
    root: &Path,
    source: &mut dyn ImapSource,
    now: Timestamp,
    zone: &TimeZone,
    lock_held: bool,
) -> Result<ScanReport> {
    run_header_scan_with_versions(
        root,
        source,
        now,
        zone,
        lock_held,
        RULES_VERSION,
        STALE_SKIP_BEFORE_VERSION,
    )
}

pub fn run_header_scan_with_versions(
    root: &Path,
    source: &mut dyn ImapSource,
    now: Timestamp,
    zone: &TimeZone,
    lock_held: bool,
    rules_version: u32,
    stale_before_version: u32,
) -> Result<ScanReport> {
    let _lock = if lock_held {
        None
    } else {
        Some(store::hold_sync_lock(root)?)
    };
    let out = run_header_scan_inner(
        root,
        source,
        now,
        zone,
        true,
        rules_version,
        stale_before_version,
    );
    if let Err(err) = &out {
        let _ = record_sync_failure(root, err);
    }
    Ok(out?.report)
}

struct HeaderScanOutput {
    report: ScanReport,
    headers: Option<Vec<Header>>,
    mailboxes: Vec<MailboxInfo>,
    uid_validity_changed: BTreeSet<String>,
}

fn run_header_scan_inner(
    root: &Path,
    source: &mut dyn ImapSource,
    now: Timestamp,
    zone: &TimeZone,
    lock_held: bool,
    rules_version: u32,
    stale_before_version: u32,
) -> Result<HeaderScanOutput> {
    let _lock = if lock_held {
        None
    } else {
        Some(store::hold_sync_lock(root)?)
    };
    landing::recover(root)?;
    // A scan or sync whose source opened before a disconnect finds no saved
    // credentials once it holds the lock, and must not rebuild the index.
    let credentials = store::read_credentials(root)?.ok_or(EmailError::NotConnected)?;
    let mut account = store::read_account(root)?.ok_or(EmailError::NotConnected)?;
    ImapConnectionConfig::from_credentials(&credentials, Some(&account))?;
    store::clear_cancel(root);

    let mailboxes = match source.list_mailboxes() {
        Ok(mbs) if !mbs.is_empty() => mbs,
        Ok(_) => {
            return Err(if account.provider.eq_ignore_ascii_case(PROVIDER_GMAIL) {
                EmailError::AllMailHidden
            } else {
                EmailError::Protocol("no selectable personal mail folders were found".into())
            });
        }
        Err(err) => {
            if let Some(reason) = err.attention_reason() {
                let _ = record_attention(root, reason);
            }
            return Err(err);
        }
    };
    let is_gmail = account.provider.eq_ignore_ascii_case(PROVIDER_GMAIL);
    let primary_mailbox_name = mailboxes
        .first()
        .map(|m| m.name.clone())
        .unwrap_or_default();
    let total_exists: u64 = mailboxes.iter().map(|m| u64::from(m.exists)).sum();
    let folder_cap_warning = if is_gmail {
        mailboxes
            .first()
            .and_then(|mb| detect_folder_cap(u64::from(mb.exists)))
    } else {
        None
    };

    let mut cache = HeaderCache::open(&store::header_cache_path(root))?;
    let mut state = store::read_state(root)?;
    let initial_scan = !state.scan_complete;
    if initial_scan {
        state.phase = "scanning".to_owned();
    }
    state.scan_paused = false;
    state.attention_reason = None;
    state.scan_total = total_exists.max(cache.count()?);
    state.folder_cap_warning = folder_cap_warning;
    store::write_state(root, &state)?;

    // Earlier versions read an `OBJECTID+` server's `OBJECTID (EMAILID id THREADID id)`
    // as the id `EMAILID`, so every message merged into one row under
    // that key. Start such a cache over so each message is scanned again under
    // its real id.
    let mut cache_reset = false;
    if cache.get("oid:EMAILID")?.is_some() || cache.get("oid:THREADID")?.is_some() {
        cache.clear_all()?;
        cache_reset = true;
    }
    let mut fetched_new_rows = false;
    let mut uid_validity_changed: BTreeSet<String> = BTreeSet::new();

    let retries = cache.header_retries()?;
    for mb in &mailboxes {
        let cursor = cache.cursor(&mb.name)?;
        let start_uid = match cursor {
            Some(c) if c.uid_validity == mb.uid_validity => c.last_uid.saturating_add(1),
            Some(_) => {
                cache.clear_mailbox(&mb.name)?;
                cache_reset = true;
                uid_validity_changed.insert(mb.name.clone());
                1
            }
            None => 1,
        };

        let mut pending_uids = match source.discover_uids(mb, start_uid) {
            Ok(uids) => uids,
            Err(err) => {
                if let Some(reason) = err.attention_reason() {
                    let _ = record_attention(root, reason);
                } else if initial_scan {
                    state.scan_paused = true;
                    state.phase = "scan_paused".to_owned();
                    state.scan_checked = cache.count()?;
                    let _ = store::write_state(root, &state);
                }
                return Err(err);
            }
        };

        let retry_uids: BTreeSet<_> = retries
            .iter()
            .filter_map(|(name, validity, uid)| {
                (name == &mb.name && *validity == mb.uid_validity).then_some(*uid)
            })
            .collect();
        if !retry_uids.is_empty() && mb.exists > 0 {
            pending_uids.extend(retry_uids.iter().copied());
            pending_uids.sort_unstable();
            pending_uids.dedup();
        }
        if pending_uids.is_empty() {
            // Do not advance `last_uid` past `start_uid - 1` when a folder
            // answers empty (`EXISTS 0`), so a previously reset cursor still
            // rediscovers returning mail even under its original UIDs.
            let last_uid = if mb.exists == 0 {
                start_uid.saturating_sub(1)
            } else {
                mb.uid_next
                    .saturating_sub(1)
                    .max(start_uid.saturating_sub(1))
            };
            cache.put_page(&mb.name, mb.uid_validity, last_uid, mb.exists, true, &[])?;
            continue;
        }

        let chunks: Vec<&[u32]> = pending_uids.chunks(SCAN_PAGE_SIZE as usize).collect();
        let total_chunks = chunks.len();
        for (chunk_idx, chunk) in chunks.into_iter().enumerate() {
            if store::is_cancel_requested(root) {
                state.scan_paused = true;
                if initial_scan {
                    state.phase = "scan_paused".to_owned();
                }
                state.scan_checked = cache.count()?;
                store::write_state(root, &state)?;
                return Err(EmailError::Cancelled);
            }
            let is_last = chunk_idx + 1 == total_chunks;
            let lo = chunk[0];
            let hi = *chunk.last().unwrap_or(&lo);
            let is_contiguous = usize::try_from(hi.saturating_sub(lo).saturating_add(1))
                .is_ok_and(|span| span == chunk.len());
            let fetch_res = if is_contiguous && is_gmail {
                source.scan_page(mb, lo, hi).map(|rows| (rows, Vec::new()))
            } else {
                source.scan_uid_batch(mb, chunk)
            };
            let (rows, gaps) = match fetch_res.and_then(|(rows, gaps)| {
                if !gaps.is_empty() {
                    // If only a refused tail is left, a page boundary would
                    // otherwise prevent the scanner from ever making progress.
                    // Once the cursor is past it, no control read is needed.
                    let neighbor = if rows.is_empty() && hi >= start_uid {
                        cache.earlier_header(mb, lo, gaps[0])?
                    } else {
                        None
                    };
                    let healthy = if let Some(uid) = neighbor {
                        let (control, _) = source.scan_uid_batch(mb, &[uid])?;
                        control.iter().any(|h| h.location.uid == uid)
                    } else {
                        !rows.is_empty()
                    };
                    cache.remember_unavailable(mb, &gaps, healthy, neighbor)?;
                }
                Ok((rows, gaps))
            }) {
                Ok(rows) => rows,
                Err(err) => {
                    if let Some(reason) = err.attention_reason() {
                        let _ = record_attention(root, reason);
                    } else if initial_scan || matches!(err, EmailError::Cancelled) {
                        state.scan_paused = true;
                        if initial_scan {
                            state.phase = "scan_paused".to_owned();
                        }
                        state.scan_checked = cache.count()?;
                        let _ = store::write_state(root, &state);
                    }
                    return Err(err);
                }
            };
            if !rows.is_empty() {
                fetched_new_rows = true;
            }
            let page_last_uid = start_uid.saturating_sub(1).max(if is_last {
                hi.max(mb.uid_next.saturating_sub(1))
            } else {
                hi
            });
            cache.put_page(
                &mb.name,
                mb.uid_validity,
                page_last_uid,
                mb.exists,
                is_last,
                &rows,
            )?;
            if !retry_uids.is_empty() {
                let resolved: Vec<_> = chunk
                    .iter()
                    .copied()
                    .filter(|uid| retry_uids.contains(uid) && !gaps.contains(uid))
                    .collect();
                if !resolved.is_empty() {
                    cache.finish_header_retries(mb, &resolved)?;
                }
            }
            let checked = cache.count()?;
            state.scan_checked = checked;
            state.scan_total = total_exists.max(checked);
            for h in &rows {
                if !h.is_deleted()
                    && !h.is_trash_or_junk()
                    && (h.is_sent() || is_owner(h, &account.owner_aliases))
                    && !h.is_draft()
                {
                    state.scan_sent_found += 1;
                }
            }
            store::write_state(root, &state)?;
        }
    }

    // Forget any cached folder absent from three consecutive complete, uncapped
    // listings so messages from a renamed folder are judged where they now live.
    if folder_cap_warning.is_none() {
        let listed: HashSet<&str> = mailboxes.iter().map(|m| m.name.as_str()).collect();
        let forgotten =
            cache.record_listed_mailboxes(&listed, reconcile::MISSING_FOLDER_FORGET_LISTINGS)?;
        if !forgotten.is_empty() {
            log::info!(
                "email sync: forgot {} cached folder(s) missing from {} consecutive listings",
                forgotten.len(),
                reconcile::MISSING_FOLDER_FORGET_LISTINGS
            );
            cache_reset = true;
        }
    }

    // Fast path for steady-state ticks with zero new headers and current rules:
    // avoid loading the entire SQLite header index and rewriting decisions.jsonl.
    let rules_current = state.last_rules_version >= rules_version
        && state.last_rules_version >= stale_before_version;
    if state.scan_complete
        && !cache_reset
        && !fetched_new_rows
        && !cache.decisions_pending()?
        && rules_current
        && store::decisions_path(root).is_file()
    {
        let checked = cache.count()?;
        state.scan_checked = checked;
        state.scan_total = total_exists.max(checked);
        state.folder_cap_warning = folder_cap_warning;
        state.last_checked_at = Some(now.to_string());
        if !state.fetching_active {
            state.phase = if store::read_choice(root)?.is_some() {
                "steady".to_owned()
            } else {
                "awaiting_choice".to_owned()
            };
        }
        store::write_state(root, &state)?;
        let left_out_total = state
            .scan_sent_found
            .saturating_sub(state.scan_eligible_sent);
        return Ok(HeaderScanOutput {
            report: ScanReport {
                mailbox: primary_mailbox_name,
                checked: state.scan_checked,
                total: state.scan_total,
                sent_found: state.scan_sent_found,
                eligible_sent: state.scan_eligible_sent,
                left_out_total,
                complete: true,
                earliest_month: state.scan_earliest_month.clone(),
                folder_cap_warning,
                wire: source.wire_audit(),
            },
            headers: None,
            mailboxes,
            uid_validity_changed,
        });
    }

    // Recompute owner aliases and selection decisions across the full header index.
    let mut all_headers = cache.all()?;
    let mut aliases = learn_owner_aliases(&account.account, &all_headers);
    for prev in account
        .owner_aliases
        .iter()
        .chain(account.extra_owner_aliases.iter())
    {
        if !aliases.iter().any(|a| a.eq_ignore_ascii_case(prev)) {
            aliases.push(prev.clone());
        }
    }
    aliases.sort();
    account.owner_aliases = aliases;
    account.mailbox = primary_mailbox_name.clone();
    account.scanned_mailboxes = mailboxes.iter().map(|m| m.name.clone()).collect();
    store::write_account(root, &account)?;

    let existing_decisions = store::read_decisions(root)?;
    let existing_map = store::decision_map(&existing_decisions);
    let landed = store::read_landed(root)?;
    let landed_keys = store::current_landed_keys(root, &landed)?;

    let decisions = evaluate_decisions(
        &account.account,
        &account.owner_aliases,
        &all_headers,
        &existing_map,
        &landed_keys,
        rules_version,
        stale_before_version,
    );
    cache.refresh_attachment_names(source, &mailboxes, &mut all_headers, &decisions, || {
        store::is_cancel_requested(root)
    })?;
    store::write_decisions(root, &decisions)?;

    let eligible_sent = decisions.iter().filter(|d| d.outcome == "selected").count();
    let left_out_total = decisions.iter().filter(|d| d.outcome == "left_out").count();
    let sent_found = eligible_sent + left_out_total;
    let earliest = earliest_sent_month(&decisions, zone);

    state.scan_complete = true;
    state.scan_paused = false;
    state.scan_checked = all_headers.len() as u64;
    state.scan_total = total_exists.max(all_headers.len() as u64);
    state.scan_sent_found = sent_found;
    state.scan_eligible_sent = eligible_sent;
    state.scan_earliest_month = earliest.clone();
    state.folder_cap_warning = folder_cap_warning;
    state.last_checked_at = Some(now.to_string());
    state.last_rules_version = rules_version;
    if !state.fetching_active {
        state.phase = if store::read_choice(root)?.is_some() {
            "steady".to_owned()
        } else {
            "awaiting_choice".to_owned()
        };
    }
    store::write_state(root, &state)?;
    cache.decisions_published()?;

    Ok(HeaderScanOutput {
        report: ScanReport {
            mailbox: primary_mailbox_name,
            checked: state.scan_checked,
            total: state.scan_total,
            sent_found,
            eligible_sent,
            left_out_total,
            complete: true,
            earliest_month: earliest,
            folder_cap_warning,
            wire: source.wire_audit(),
        },
        headers: Some(all_headers),
        mailboxes,
        uid_validity_changed,
    })
}

/// Persist the owner's selective-sync choice (`range` + `types`) and return the
/// updated choice and its live preview delta.
pub fn save_choice(
    root: &Path,
    range: RangePreset,
    types: Vec<MessageType>,
    now: Timestamp,
    zone: &TimeZone,
) -> Result<(Choice, ChoicePreview)> {
    save_choice_with_files(root, range, types, now, zone, None, None)
}

pub fn save_choice_with_files(
    root: &Path,
    range: RangePreset,
    types: Vec<MessageType>,
    now: Timestamp,
    zone: &TimeZone,
    attachments: Option<AttachmentScope>,
    keep_originals: Option<bool>,
) -> Result<(Choice, ChoicePreview)> {
    ChoiceSession::open(root, None)?.save(range, types, now, zone, attachments, keep_originals)
}

/// Serialize preview or save and its scheduling decision with mailbox replacement.
/// Older clients can omit the connection. A switch removes the index before
/// installing credentials, so the intervening window cannot accept an old form.
pub struct ChoiceSession<'a> {
    root: &'a Path,
    _lock: solstone_core_journal_io::FileLock,
}
impl<'a> ChoiceSession<'a> {
    pub fn open(root: &'a Path, connection: Option<&str>) -> Result<Self> {
        let lock = store::hold_choice_lock(root)?;
        if let Some(expected) = connection {
            let account = store::read_account(root)?.ok_or(EmailError::NotConnected)?;
            if account.disconnected_at.is_some()
                || expected != account.connected_at
                || !store::header_cache_path(root).is_file()
                || store::read_credentials(root)?.is_none()
            {
                return Err(EmailError::Busy);
            }
        }
        Ok(Self { root, _lock: lock })
    }
    pub fn save(
        &self,
        range: RangePreset,
        types: Vec<MessageType>,
        now: Timestamp,
        zone: &TimeZone,
        attachments: Option<AttachmentScope>,
        keep_originals: Option<bool>,
    ) -> Result<(Choice, ChoicePreview)> {
        let root = self.root;
        if store::read_credentials(root)?.is_none() {
            return Err(EmailError::NotConnected);
        }
        if types.is_empty() {
            return Err(EmailError::InvalidInput(
                "choose at least one type of message.".into(),
            ));
        }
        let mut deduped = Vec::new();
        for t in types {
            if !deduped.contains(&t) {
                deduped.push(t);
            }
        }
        let prev = store::read_choice(root)?;
        let mut choice = Choice::candidate(prev.as_ref(), range, deduped, now, zone);
        if let Some(scope) = attachments {
            choice.attachments = scope;
        }
        if let Some(keep) = keep_originals {
            choice.keep_originals = keep;
        }
        store::write_choice(root, &choice)?;

        let (decisions, landed_keys) = preview_decisions(root)?;
        let state = store::read_state(root)?;
        let preview = preview_choice(
            &decisions,
            &landed_keys,
            &choice,
            prev.as_ref(),
            now,
            zone,
            state.folder_cap_warning,
        );

        Ok((choice, preview))
    }
}

fn preview_decisions(root: &Path) -> Result<(Vec<Decision>, BTreeSet<String>)> {
    let mut decisions = store::read_decisions(root)?;
    let keys = store::preview_keys(root, &decisions)?;
    decisions.retain(|d| !keys.copies.contains_key(&d.key));
    Ok((decisions, keys.landed))
}

/// Preview a candidate `(range, types)` selection directly from persisted
/// header decisions (zero bodies read).
pub fn choice_preview(
    root: &Path,
    range: RangePreset,
    types: &[MessageType],
    now: Timestamp,
    zone: &TimeZone,
) -> Result<ChoicePreview> {
    let (preview, _, _, _) = choice_preview_with_earliest(root, range, types, now, zone)?;
    Ok(preview)
}

/// Same as [`choice_preview`], also returning the earliest sent month without
/// scanning landed segments on disk.
pub fn choice_preview_with_earliest(
    root: &Path,
    range: RangePreset,
    types: &[MessageType],
    now: Timestamp,
    zone: &TimeZone,
) -> Result<(ChoicePreview, Option<String>, Choice, Option<RangePreset>)> {
    let previous = store::read_choice(root)?;
    let choice = Choice::candidate(previous.as_ref(), range, types.to_vec(), now, zone);
    let (decisions, landed_keys) = preview_decisions(root)?;
    let state = store::read_state(root)?;
    let earliest = earliest_sent_month(&decisions, zone);
    let preview = preview_choice(
        &decisions,
        &landed_keys,
        &choice,
        previous.as_ref(),
        now,
        zone,
        state.folder_cap_warning,
    );
    Ok((preview, earliest, choice, previous.map(|p| p.range)))
}

/// Execute one sync pass: incremental header catch-up, versioned re-reach for
/// stale skips, newest-first batched fetch of chosen unlanded exchanges,
/// extraction, atomic landing into `chronicle/<day>/import.email/<key>/`, and
/// immediate transient body cleanup per batch.
pub fn run_sync(
    root: &Path,
    source: &mut dyn ImapSource,
    now: Timestamp,
    zone: &TimeZone,
    opts: SyncOptions,
) -> Result<SyncReport> {
    run_sync_with_publisher(root, source, now, zone, opts, None)
}

/// Callback invoked after each landed batch of email segments so callers can
/// publish newly written segments into the stream record, search indexer, and
/// supervisor event bus.
pub type BatchPublishHook<'a> = &'a dyn Fn(&str, &[CreatedEmailSegment]) -> Result<bool>;

/// Complete any interrupted ledger changes before examining a run. Keep
/// the guard through removal so another writer cannot reuse a stale plan.
pub fn lock_runs(root: &Path) -> Result<solstone_core_journal_io::FileLock> {
    let lock = store::try_hold_sync_lock(root)?;
    landing::recover(root)?;
    Ok(lock)
}

/// Same as [`run_sync`], invoking `on_batch` after each landed batch so callers
/// can publish newly created segments into the stream record, search indexer,
/// and supervisor event bus while a long sync is still running.
pub fn run_sync_with_publisher(
    root: &Path,
    source: &mut dyn ImapSource,
    now: Timestamp,
    zone: &TimeZone,
    opts: SyncOptions,
    on_batch: Option<BatchPublishHook<'_>>,
) -> Result<SyncReport> {
    run_sync_with_hooks(root, source, now, zone, opts, on_batch, None)
}

/// Run one sync under the source lock and record how it ended: a completed
/// sync clears the fault count, a sync that stopped on a fault adds to it.
pub fn run_sync_with_hooks(
    root: &Path,
    source: &mut dyn ImapSource,
    now: Timestamp,
    zone: &TimeZone,
    opts: SyncOptions,
    on_batch: Option<BatchPublishHook<'_>>,
    on_delete: Option<DeletionReconcileHook<'_>>,
) -> Result<SyncReport> {
    let _lock = if opts.lock_held {
        None
    } else {
        Some(store::hold_sync_lock(root)?)
    };
    let mut state = store::read_state(root)?;
    if state.missed_for_lock || state.lock_seen {
        state.missed_for_lock = false;
        state.lock_seen = false;
        store::write_state(root, &state)?;
    }
    let outcome = run_sync_locked(root, source, now, zone, opts, on_batch, on_delete);
    record_sync_outcome(root, &outcome);
    outcome
}

fn choice_fingerprint(
    choice: &Choice,
) -> (
    RangePreset,
    Vec<MessageType>,
    Option<i64>,
    AttachmentScope,
    bool,
) {
    (
        choice.range,
        choice.types.clone(),
        choice.since_ms,
        choice.attachments,
        choice.keep_originals,
    )
}

fn run_sync_locked(
    root: &Path,
    source: &mut dyn ImapSource,
    now: Timestamp,
    zone: &TimeZone,
    opts: SyncOptions,
    on_batch: Option<BatchPublishHook<'_>>,
    on_delete: Option<DeletionReconcileHook<'_>>,
) -> Result<SyncReport> {
    let _bodies_guard = BodiesCleanup(root);
    let rules_version = opts.rules_version.unwrap_or(RULES_VERSION);
    let stale_before = opts
        .stale_before_version
        .unwrap_or(STALE_SKIP_BEFORE_VERSION);

    landing::replay(root, on_batch)?;
    // Step 1: catch up headers + run re-reach over stale skips.
    let scan_out =
        run_header_scan_inner(root, source, now, zone, true, rules_version, stale_before)?;
    let scan = scan_out.report;
    let mut cached_headers = scan_out.headers;
    let mailboxes = scan_out.mailboxes;
    let uid_validity_changed = scan_out.uid_validity_changed;
    let Some(choice) = store::read_choice(root)? else {
        return Ok(SyncReport {
            run_id: None,
            scanned: scan.checked,
            landed_messages: 0,
            landed_segments: 0,
            skipped_already_landed: 0,
            missing_in_mailbox: 0,
            left_out_in_mailbox: 0,
            deleted_in_mailbox: 0,
            stripped_parents_in_mailbox: 0,
            wire: source.wire_audit(),
            created_segments: Vec::new(),
        });
    };
    let account = store::read_account(root)?.ok_or(EmailError::NotConnected)?;
    let identity = AccountIdentity::from_meta(&account);
    let mut decisions = store::read_decisions(root)?;
    let mut landed = store::read_landed(root)?;

    // Step 2: reconcile authoritative mailbox deletions (provider Trash or
    // permanent deletion) on a healthy, uncapped, completely scanned mailbox set.
    let reconcile_outcome = if let Some(on_delete) = on_delete
        && scan.complete
        && scan.folder_cap_warning.is_none()
    {
        reconcile::reconcile_mailbox_deletions(
            root,
            source,
            &mailboxes,
            &uid_validity_changed,
            &identity,
            false,
            now,
            &mut decisions,
            &mut landed,
            on_delete,
        )?
    } else {
        reconcile::ReconcileOutcome::default()
    };
    if reconcile_outcome.deleted_sent_messages > 0 || reconcile_outcome.stripped_parents > 0 {
        cached_headers = None;
    }

    let mut landed_keys = identity.landed_keys(&landed);
    landed_keys.extend(
        identity
            .copied_messages(&landed, &decisions, None)
            .into_keys(),
    );
    let mailbox_id = identity.storage_key();
    let mut reserved_segments: HashSet<_> = landed.iter().map(|r| r.segment_rel.clone()).collect();

    let skipped_already_landed = decisions
        .iter()
        .filter(|d| choice.includes_decision(d) && landed_keys.contains(&d.key))
        .count();

    let mut runs = store::read_runs(root)?;
    let mut parent_links = store::read_parent_links(root)?;
    reserved_segments.extend(parent_links.iter().map(|l| l.segment_rel.clone()));
    // An interrupted removal may leave only the run's Trash target.
    reserved_segments.extend(runs.iter().flat_map(|run| run.segments.iter().cloned()));
    let mut loaded_headers: Option<Vec<Header>> = cached_headers;
    let mut run_id: Option<String> = None;
    let mut run_record: Option<SyncRunRecord> = None;

    let mut total_landed = 0usize;
    let mut total_segments = 0usize;
    let mut missing_in_mailbox = 0usize;
    let mut left_out_in_mailbox = 0usize;
    let mut remaining_budget = opts.max_messages;
    let mut attempted_keys: HashSet<String> = HashSet::new();
    let mut attempted_requests: HashSet<String> = HashSet::new();
    let mut deferred_files: HashSet<String> = HashSet::new();
    let mut owner_plain_samples: Vec<String> = Vec::new();
    let mut all_created_segments: Vec<CreatedEmailSegment> = Vec::new();

    loop {
        if store::is_cancel_requested(root) {
            let mut state = store::read_state(root)?;
            state.fetching_active = false;
            state.phase = "steady".to_owned();
            store::write_state(root, &state)?;
            return Err(EmailError::Cancelled);
        }
        let Some(current_choice) = store::read_choice(root)? else {
            break;
        };

        let mut pending: Vec<Decision> = decisions
            .iter()
            .filter(|d| {
                current_choice.includes_decision(d)
                    && !landed_keys.contains(&d.key)
                    && !attempted_keys.contains(&d.key)
            })
            .cloned()
            .collect();
        // Newest first so recent days land before older history.
        pending.sort_by(|a, b| b.sent_ms.cmp(&a.sent_ms).then_with(|| a.key.cmp(&b.key)));
        if let Some(budget) = remaining_budget {
            pending.truncate(budget);
        }

        if pending.is_empty() {
            // Keep `fetching_active = true` through attachment landing, even on
            // attachment-only passes where no new messages were queued.
            {
                let mut state = store::read_state(root)?;
                if !state.fetching_active || state.phase != "fetching" {
                    state.fetching_active = true;
                    state.phase = "fetching".to_owned();
                    store::write_state(root, &state)?;
                }
            }
            let choice_before = choice_fingerprint(&current_choice);
            let enrich_res = crate::attachment_sync::enrich(
                root,
                source,
                &identity,
                &current_choice,
                &decisions,
                &landed,
                on_batch,
                &mut attempted_requests,
                &deferred_files,
            );
            if let Err(err) = enrich_res {
                if err.attention_reason().is_none() {
                    let mut state = store::read_state(root)?;
                    state.fetching_active = false;
                    state.phase = "steady".to_owned();
                    let _ = store::write_state(root, &state);
                }
                return Err(err);
            }
            let choice_changed = store::read_choice(root)?
                .as_ref()
                .is_some_and(|c| choice_fingerprint(c) != choice_before);
            let new_requests = crate::attachment_sync::has_unattempted_requests(
                root,
                &mailbox_id,
                &attempted_requests,
            )?;
            if choice_changed || new_requests {
                continue;
            }
            break;
        }

        let batch_len = pending.len().min(FETCH_BATCH_SIZE);
        let batch = &pending[..batch_len];
        if let Some(budget) = &mut remaining_budget {
            *budget = budget.saturating_sub(batch_len);
        }

        if loaded_headers.is_none() {
            let cache = HeaderCache::open(&store::header_cache_path(root))?;
            loaded_headers = Some(cache.all()?);
        }

        let active_run_id = run_id
            .get_or_insert_with(|| make_run_id(&mailbox_id, now, pending.len()))
            .clone();
        let active_run = run_record.get_or_insert_with(|| SyncRunRecord {
            id: active_run_id.clone(),
            synced_at: now.to_string(),
            range_label: Some(current_choice.range),
            messages: 0,
            segments: Vec::new(),
        });
        {
            let mut state = store::read_state(root)?;
            state.fetching_active = true;
            state.fetch_done = total_landed;
            state.fetch_total = total_landed + pending.len();
            state.phase = "fetching".to_owned();
            store::write_state(root, &state)?;
        }

        // Gather all unique keys (selected owner messages + their certain parents)
        // needed for this batch.
        let mut needed_keys = BTreeSet::new();
        for d in batch {
            needed_keys.insert(d.key.clone());
            if let Some(pk) = &d.parent.parent_key {
                needed_keys.insert(pk.clone());
            }
        }

        let bodies: HashMap<String, FetchedBody> = {
            let all_headers = loaded_headers.as_deref().unwrap_or(&[]);
            let by_key: HashMap<&str, &Header> =
                all_headers.iter().map(|h| (h.key.as_str(), h)).collect();
            let mut plan: Vec<(&Header, BodyChoice)> = Vec::new();
            let mut fetch_reqs: Vec<(&Header, &Part)> = Vec::new();
            for key in &needed_keys {
                if let Some(&h) = by_key.get(key.as_str()) {
                    plan.push((h, choose_body(&h.tree)));
                }
            }
            for (h, body_choice) in &plan {
                if let Some(p) = &body_choice.plain {
                    fetch_reqs.push((h, p));
                }
                if let Some(p) = &body_choice.html {
                    fetch_reqs.push((h, p));
                }
            }

            let fetched_parts = match source.fetch_texts(&fetch_reqs) {
                Ok(v) => v,
                Err(err) => {
                    if let Some(reason) = err.attention_reason() {
                        let _ = record_attention(root, reason);
                    } else if let Ok(mut state) = store::read_state(root) {
                        state.fetching_active = false;
                        state.phase = "steady".to_owned();
                        let _ = store::write_state(root, &state);
                    }
                    return Err(err);
                }
            };

            let mut out: HashMap<String, FetchedBody> = HashMap::new();
            let mut cursor_idx = 0usize;
            for (h, body_choice) in &plan {
                let mut fb = FetchedBody::default();
                if let Some(p) = &body_choice.plain {
                    fb.plain = fetched_parts.get(cursor_idx).cloned().flatten();
                    if p.format
                        .as_deref()
                        .is_some_and(|f| f.eq_ignore_ascii_case("flowed"))
                    {
                        fb.flowed = Some(
                            p.delsp
                                .as_deref()
                                .is_some_and(|d| d.eq_ignore_ascii_case("yes")),
                        );
                    }
                    cursor_idx += 1;
                }
                if body_choice.html.is_some() {
                    fb.html = fetched_parts.get(cursor_idx).cloned().flatten();
                    cursor_idx += 1;
                }
                let had_requested_text = body_choice.plain.is_some() || body_choice.html.is_some();
                fb.missing_from_server =
                    had_requested_text && fb.plain.is_none() && fb.html.is_none();
                fb.left_out = fb.missing_from_server && source.left_out(h);
                out.insert(h.key.clone(), fb);
            }
            out
        };

        // Providers such as Microsoft Graph may omit inline-only `cid:` attachments
        // during header scan when `hasAttachments == false`. Refresh those parts now
        // (for both selected owner messages and answered parents) and persist them
        // before building attachment rows or running `land_new_segments`.
        if let Some(hdrs) = loaded_headers.as_mut() {
            let mut cache_opt: Option<HeaderCache> = None;
            for h in hdrs.iter_mut() {
                if !needed_keys.contains(&h.key) {
                    continue;
                }
                let Some(html) = bodies.get(&h.key).and_then(|b| b.html.as_deref()) else {
                    continue;
                };
                if !contains_cid_ref(html) || header_has_inline_part(&h.tree) {
                    continue;
                }
                match source.refresh_inline_attachments(h, html) {
                    Ok(true) => {
                        let cache = match cache_opt.as_mut() {
                            Some(c) => c,
                            None => {
                                cache_opt =
                                    Some(HeaderCache::open(&store::header_cache_path(root))?);
                                cache_opt.as_mut().expect("opened")
                            }
                        };
                        cache.update_header(h)?;
                    }
                    Ok(false) => {}
                    Err(err) => {
                        if let Some(reason) = err.attention_reason() {
                            let _ = record_attention(root, reason);
                            return Err(err);
                        }
                        if err.is_transient() || matches!(err, EmailError::Cancelled) {
                            let mut state = store::read_state(root)?;
                            state.fetching_active = false;
                            state.phase = "steady".to_owned();
                            let _ = store::write_state(root, &state);
                            return Err(err);
                        }
                    }
                }
            }
        }

        let all_headers = loaded_headers.as_deref().unwrap_or(&[]);
        let by_key: HashMap<&str, &Header> =
            all_headers.iter().map(|h| (h.key.as_str(), h)).collect();
        let mut by_msg_id: HashMap<&str, Vec<&Header>> = HashMap::new();
        for h in all_headers {
            for id in h.all_message_ids() {
                by_msg_id.entry(id).or_default().push(h);
            }
        }

        // Accumulate recurring signature samples across owner messages.
        for d in batch {
            if let Some(fb) = bodies.get(&d.key)
                && let Some(p) = &fb.plain
            {
                let unflowed = match fb.flowed {
                    Some(delsp) => extract::unflow(p, delsp),
                    None => p.clone(),
                };
                owner_plain_samples.push(unflowed);
            }
        }
        let recurring = extract::recurring_signatures(&owner_plain_samples);

        // Extract each exchange in this batch.
        let mut prepared: Vec<PreparedExchange> = Vec::new();
        for d in batch {
            let Some(&owner_hdr) = by_key.get(d.key.as_str()) else {
                missing_in_mailbox += 1;
                attempted_keys.insert(d.key.clone());
                continue;
            };
            let Some(owner_body) = bodies.get(&d.key) else {
                missing_in_mailbox += 1;
                attempted_keys.insert(d.key.clone());
                continue;
            };
            // A landed exchange is never read again, so a reply waits for the
            // message it answers instead of landing without it.
            let answered = d.parent.parent_key.as_deref().and_then(|pk| bodies.get(pk));
            if owner_body.left_out || answered.is_some_and(|b| b.left_out) {
                left_out_in_mailbox += 1;
                attempted_keys.insert(d.key.clone());
                continue;
            }
            if owner_body.missing_from_server {
                missing_in_mailbox += 1;
                attempted_keys.insert(d.key.clone());
                continue;
            }

            let parent_hdr = d
                .parent
                .parent_key
                .as_deref()
                .and_then(|pk| by_key.get(pk).copied());
            let parent_evidence = d
                .parent
                .parent_key
                .as_deref()
                .and_then(|pk| bodies.get(pk))
                .map(evidence_text);

            let ev = Evidence {
                parent: parent_evidence.as_deref(),
                recurring_signatures: &recurring,
            };
            let is_reply = !owner_hdr.in_reply_to.is_empty() || !owner_hdr.references.is_empty();
            let owner_ex = extract::extract(
                owner_body.plain.as_deref(),
                owner_body.flowed,
                owner_body.html.as_deref(),
                is_reply,
                &ev,
            );

            let reply_to = match (parent_hdr, d.parent.parent_key.as_deref()) {
                (Some(ph), Some(pk)) => {
                    bodies.get(pk).filter(|b| !b.missing_from_server).map(|pb| {
                        let gp_key = crate::select::resolve_parent(ph, &by_msg_id).parent_key;
                        let gp_evidence = gp_key
                            .as_deref()
                            .and_then(|g| bodies.get(g))
                            .map(evidence_text);
                        let pev = Evidence {
                            parent: gp_evidence.as_deref(),
                            recurring_signatures: &recurring,
                        };
                        let p_is_reply = !ph.in_reply_to.is_empty() || !ph.references.is_empty();
                        let pex = extract::extract(
                            pb.plain.as_deref(),
                            pb.flowed,
                            pb.html.as_deref(),
                            p_is_reply,
                            &pev,
                        );
                        build_reply_to(ph, &pex)
                    })
                }
                _ => None,
            };

            let sent_ms = owner_hdr.when_ms().unwrap_or_else(|| now.as_millisecond());
            prepared.push(PreparedExchange {
                decision: d.clone(),
                owner_hdr: owner_hdr.clone(),
                owner_ex,
                parent_evidence,
                reply_to,
                sent_ms,
            });
        }

        // Group batch exchanges into 5-minute moment windows on the owner's local day.
        let windows = group_moment_windows(prepared, zone);
        let landed_before_batch = landed.len();
        let links_before_batch = parent_links.len();
        let mut transcripts = Vec::new();
        let mut batch_created_segments: Vec<CreatedEmailSegment> = Vec::new();
        for (day, base_hms, start_ts, exchanges) in windows {
            let seg_key = allocate_fresh_segment_key(root, &day, &base_hms, &mut reserved_segments);
            let seg_rel = format!("{day}/{EMAIL_STREAM}/{seg_key}");
            let seg_dir = root.join("chronicle").join(&seg_rel);

            let mut jsonl = String::new();
            let first_sent_at = exchanges
                .first()
                .and_then(|ex| Timestamp::from_millisecond(ex.sent_ms).ok())
                .map(|ts| ts.to_string());
            let last_sent_at = exchanges
                .last()
                .and_then(|ex| Timestamp::from_millisecond(ex.sent_ms).ok())
                .map(|ts| ts.to_string());
            let mut header_obj = Map::new();
            header_obj.insert("source".into(), Value::String("email".into()));
            header_obj.insert("provider".into(), Value::String(account.provider.clone()));
            header_obj.insert("run_id".into(), Value::String(active_run_id.clone()));
            if let Some(ts) = first_sent_at {
                header_obj.insert("first_sent_at".into(), Value::String(ts));
            }
            if let Some(ts) = last_sent_at {
                header_obj.insert("last_sent_at".into(), Value::String(ts));
            }
            let mut email_meta = Map::new();
            email_meta.insert("account".into(), Value::String(account.account.clone()));
            if let Some(id) = &identity.imap_id {
                email_meta.insert("mailbox_id".into(), Value::String(id.clone()));
            }
            if let Some(sub) = &account.account_subject {
                email_meta.insert("account_subject".into(), Value::String(sub.clone()));
            }
            header_obj.insert("email".into(), Value::Object(email_meta));
            let header_line = Value::Object(header_obj);
            jsonl.push_str(&header_line.to_string());
            jsonl.push('\n');

            let mut batch_landed = Vec::new();
            let mut batch_parent_links = Vec::new();
            for ex in &exchanges {
                let mut row = build_turn_row(ex, start_ts, &account.provider);
                crate::attachment_sync::populate_initial_attachments(
                    &mut row,
                    &identity,
                    &ex.owner_hdr,
                    bodies.get(&ex.decision.key).and_then(|b| b.html.as_deref()),
                    ex.parent_evidence.as_deref(),
                    current_choice.attachments != AttachmentScope::Names,
                );
                if let Some(pk) = ex.decision.parent.parent_key.as_deref()
                    && let (Some(reply), Some(&ph)) = (row.get_mut("reply_to"), by_key.get(pk))
                {
                    crate::attachment_sync::populate_initial_attachments(
                        reply,
                        &identity,
                        ph,
                        bodies.get(pk).and_then(|b| b.html.as_deref()),
                        None,
                        current_choice.attachments == AttachmentScope::Both,
                    );
                }
                let row_str = row.to_string();
                let digest = hex_sha256(row_str.as_bytes());
                jsonl.push_str(&row_str);
                jsonl.push('\n');
                batch_landed.push(LandedRecord {
                    copy_digest: identity.copy_digest(ex.owner_hdr.message_id.as_deref()),
                    mailbox_id: Some(mailbox_id.clone()),
                    key: ex.decision.key.clone(),
                    run_id: active_run_id.clone(),
                    day: day.clone(),
                    segment: seg_key.clone(),
                    segment_rel: seg_rel.clone(),
                    landed_at: now.to_string(),
                    sha256: digest,
                });
                if ex.reply_to.is_some()
                    && let Some(pk) = ex.decision.parent.parent_key.as_deref()
                {
                    let ph = by_key.get(pk).copied();
                    let parent_gm_msgid = ph
                        .and_then(|h| h.gm_msgid.clone())
                        .or_else(|| pk.strip_prefix("gm:").map(str::to_owned));
                    let parent_email_id = ph
                        .and_then(|h| h.email_id.clone())
                        .or_else(|| pk.strip_prefix("oid:").map(str::to_owned));
                    batch_parent_links.push(ParentLinkRecord {
                        parent_key: pk.to_owned(),
                        parent_gm_msgid,
                        parent_email_id,
                        parent_message_id: ph.and_then(|h| h.message_id.clone()),
                        parent_mailbox: ph.map(|h| h.location.mailbox.clone()),
                        parent_uid_validity: ph.map_or(0, |h| h.location.uid_validity),
                        parent_uid: ph.map_or(0, |h| h.location.uid),
                        sent_key: ex.decision.key.clone(),
                        day: day.clone(),
                        segment: seg_key.clone(),
                        segment_rel: seg_rel.clone(),
                    });
                }
            }

            let transcript_path = seg_dir.join("conversation_transcript.jsonl");
            transcripts.push(jsonl);

            for rec in &batch_landed {
                landed_keys.insert(rec.key.clone());
                landed.push(rec.clone());
                total_landed += 1;
                active_run.messages += 1;
            }
            for link in batch_parent_links {
                if !parent_links.iter().any(|l| {
                    l.segment_rel == link.segment_rel
                        && l.parent_key == link.parent_key
                        && l.sent_key == link.sent_key
                }) {
                    parent_links.push(link);
                }
            }
            active_run.segments.push(seg_rel);
            batch_created_segments.push(CreatedEmailSegment {
                day,
                segment: seg_key,
                file: transcript_path,
                attachment_files: Vec::new(),
                transcript_created: true,
            });
            total_segments += 1;
        }

        // Persist durable landed ledger + parent links + run record + progress
        // after every batch.
        let newly_landed_slice: Vec<LandedRecord> = landed[landed_before_batch..].to_vec();
        let prefetched_html: HashMap<String, String> = bodies
            .into_iter()
            .filter_map(|(k, fb)| fb.html.map(|h| (k, h)))
            .collect();
        if !transcripts.is_empty() {
            let batch = landing::Batch {
                landed: newly_landed_slice.clone(),
                parents: parent_links[links_before_batch..].to_vec(),
                run: active_run.clone(),
            };
            batch.stage(root, &transcripts)?;
            upsert_run_record(&mut runs, active_run);
            batch.finish(root, &landed, &parent_links, &runs)?;
        }
        {
            let mut state = store::read_state(root)?;
            state.fetch_done = total_landed;
            if total_landed > 0 {
                state.last_added_at = Some(now.to_string());
            }
            store::write_state(root, &state)?;
        }
        store::clear_transient_bodies(root);

        // Fetch and land selected raw attachments for this batch BEFORE calling
        // `on_batch`, so newly published exchanges arrive with `att_<id>.<ext>`
        // already on disk and thinking runs once after Sense settles them.
        if !batch_created_segments.is_empty() {
            if let Err(err) = crate::attachment_sync::land_new_segments(
                root,
                source,
                &identity,
                &current_choice,
                &decisions,
                &newly_landed_slice,
                &prefetched_html,
                &mut batch_created_segments,
                &mut deferred_files,
            ) {
                if err.attention_reason().is_none()
                    && let Ok(mut state) = store::read_state(root)
                {
                    state.fetching_active = false;
                    state.phase = "steady".to_owned();
                    let _ = store::write_state(root, &state);
                }
                // Still publish the already-landed transcripts before returning error.
                landing::publish(root, &active_run_id, &batch_created_segments, on_batch)?;
                return Err(err);
            }
            landing::publish(root, &active_run_id, &batch_created_segments, on_batch)?;
            all_created_segments.extend(batch_created_segments);
        }
    }

    if left_out_in_mailbox > 0 {
        log::warn!(
            "email sync: left {left_out_in_mailbox} exchange(s) for a later check because a \
             message in them is too large or didn't arrive whole"
        );
    }

    // Re-read state AFTER `enrich()` so `file_history_done` / `file_history_total`
    // written during attachment landing are preserved.
    let mut final_state = store::read_state(root)?;
    final_state.fetching_active = false;
    final_state.phase = "steady".to_owned();
    final_state.last_checked_at = Some(now.to_string());
    if total_landed == 0 {
        final_state.fetch_done = 0;
        final_state.fetch_total = 0;
    }
    store::write_state(root, &final_state)?;

    Ok(SyncReport {
        run_id: (total_landed > 0).then(|| run_id.unwrap_or_default()),
        scanned: scan.checked,
        landed_messages: total_landed,
        landed_segments: total_segments,
        skipped_already_landed,
        missing_in_mailbox,
        left_out_in_mailbox,
        deleted_in_mailbox: reconcile_outcome.deleted_sent_messages,
        stripped_parents_in_mailbox: reconcile_outcome.stripped_parents,
        wire: source.wire_audit(),
        created_segments: all_created_segments,
    })
}

/// Build the exact `/app/sources/api/email` JSON status snapshot.
pub fn status_snapshot(root: &Path, zone: &TimeZone) -> Result<StatusSnapshot> {
    status_snapshot_with_activity(root, zone, store::is_sync_locked(root))
}

/// Build the `/app/sources/api/email` status snapshot, reconciling stale
/// in-progress on-disk phases (`scanning` / `fetching`) when no worker is live.
pub fn status_snapshot_with_activity(
    root: &Path,
    zone: &TimeZone,
    worker_active: bool,
) -> Result<StatusSnapshot> {
    let creds = store::read_credentials(root)?;
    let account = store::read_account(root)?;
    let choice = store::read_choice(root)?;
    let state = store::read_state(root)?;
    let mut decisions = store::read_decisions(root)?;
    let landed = store::read_landed(root)?;
    let live_rows = store::landed_liveness(root, &landed);
    let identity = account.as_ref().map(AccountIdentity::from_meta);
    let current = identity.as_ref().map(AccountIdentity::storage_key);
    let copies = identity
        .as_ref()
        .map(|id| id.copied_messages(&landed, &decisions, Some(&live_rows)))
        .unwrap_or_default();
    let mut live_map = copies.clone();
    live_map.extend(
        landed
            .iter()
            .zip(&live_rows)
            .filter(|(r, _)| r.mailbox_id.is_none() || r.mailbox_id == current)
            .map(|(r, live)| (r.key.clone(), *live)),
    );
    let runs = store::read_runs(root)?;

    let accounting = compute_accounting(&decisions, &live_map, choice.as_ref());
    let connected = creds.is_some();
    let effective_attention = match &creds {
        Some(c) => state
            .attention_reason
            .clone()
            .or_else(|| sign_in_attention(root, c.auth_mode).map(str::to_owned)),
        None => None,
    };

    let fetching_active = state.fetching_active && worker_active;
    let scan_paused = if !state.scan_complete {
        state.scan_paused || !worker_active
    } else {
        state.scan_paused
    };

    let phase = if !connected {
        if account.is_some() || !landed.is_empty() {
            "disconnected".to_owned()
        } else {
            "not_connected".to_owned()
        }
    } else if effective_attention.is_some() {
        "needs_attention".to_owned()
    } else if fetching_active {
        "fetching".to_owned()
    } else if !state.scan_complete {
        if scan_paused {
            "scan_paused".to_owned()
        } else {
            "scanning".to_owned()
        }
    } else if choice.is_none() {
        "awaiting_choice".to_owned()
    } else if state.phase == "awaiting_choice"
        || (matches!(state.phase.as_str(), "fetching" | "scanning") && !worker_active)
    {
        "steady".to_owned()
    } else if !state.phase.is_empty() {
        state.phase.clone()
    } else {
        "steady".to_owned()
    };

    let ui_state = match phase.as_str() {
        "not_connected" => "ready_to_set_up",
        "scanning" | "scan_paused" | "awaiting_choice" => "setting_up",
        "fetching" | "steady" => "on",
        "needs_attention" => "needs_attention",
        "disconnected" => "off",
        _ => "ready_to_set_up",
    };

    // Keep the full mailbox tally above. Setup describes only mail that can come in.
    let omit_copies = choice.is_none() && !copies.is_empty();
    let earliest = if omit_copies {
        decisions.retain(|d| !copies.contains_key(&d.key));
        earliest_sent_month(&decisions, zone)
    } else {
        state
            .scan_earliest_month
            .clone()
            .or_else(|| earliest_sent_month(&decisions, zone))
    };
    let eligible_sent = decisions.iter().filter(|d| d.outcome == "selected").count();
    let sent_found = if accounting.sent_total > 0 {
        accounting.sent_total
    } else {
        state.scan_sent_found
    };

    // Build per-run summaries with live segment / message counts so already-trashed
    // runs reflect their current Trash status immediately.
    let mut run_live_msgs: HashMap<&str, usize> = HashMap::new();
    for (rec, live) in landed.iter().zip(live_rows) {
        if live {
            *run_live_msgs.entry(rec.run_id.as_str()).or_default() += 1;
        }
    }
    let mut run_snapshots: Vec<RunSnapshot> = runs
        .iter()
        .rev()
        .filter_map(|r| {
            let live_segments = r
                .segments
                .iter()
                .filter(|seg_rel| {
                    let dir = root.join("chronicle").join(seg_rel);
                    dir.join("conversation_transcript.jsonl").is_file()
                        && !dir.join("tombstone.json").is_file()
                })
                .count();
            let live_messages = run_live_msgs.get(r.id.as_str()).copied().unwrap_or(0);
            if live_segments == 0 && live_messages == 0 {
                return None;
            }
            Some(RunSnapshot {
                id: r.id.clone(),
                synced_at: r.synced_at.clone(),
                range_label: r.range_label,
                messages: r.messages,
                live_messages,
                live_segments,
            })
        })
        .collect();
    // Cap returned runs list to most recent 50 runs for bounded responses.
    run_snapshots.truncate(50);

    Ok(StatusSnapshot {
        connection: account
            .as_ref()
            .filter(|a| a.disconnected_at.is_none())
            .map(|a| a.connected_at.clone()),
        source: "email",
        state: ui_state,
        phase,
        provider: account
            .as_ref()
            .map_or_else(|| PROVIDER_GMAIL.to_owned(), |a| a.provider.clone()),
        auth_mode: creds
            .as_ref()
            .map(|c| c.auth_mode)
            .or_else(|| account.as_ref().map(|a| a.auth_mode))
            .unwrap_or(AuthMode::Password),
        gmail_sign_in_offered: crate::gmail::compiled_sign_in_offered(),
        microsoft_sign_in_offered: crate::microsoft::compiled_sign_in_offered(),
        sign_in_custody: crate::sign_in::custody_status(
            root,
            creds.as_ref().map(|c| c.auth_mode),
            state.temporary_google,
        ),
        gmail_switch_receipt: false,
        oauth_provider_id: creds
            .as_ref()
            .and_then(|c| c.oauth_provider_id.clone())
            .or_else(|| account.as_ref().and_then(|a| a.oauth_provider_id.clone())),
        oauth_issuer: creds
            .as_ref()
            .and_then(|c| c.oauth_issuer.clone())
            .or_else(|| account.as_ref().and_then(|a| a.oauth_issuer.clone())),
        file_progress: account
            .as_ref()
            .map(|a| {
                let key = AccountIdentity::from_meta(a).storage_key();
                crate::attachment_sync::progress(root, &key)
            })
            .transpose()?
            .flatten(),
        host: account.as_ref().and_then(|a| a.host.clone()),
        port: account.as_ref().and_then(|a| a.port),
        tls_mode: account.as_ref().and_then(|a| a.tls_mode),
        username: account.as_ref().and_then(|a| a.username.clone()),
        sent_folder_override: account
            .as_ref()
            .and_then(|a| a.sent_folder_override.clone()),
        scanned_folders: account
            .as_ref()
            .filter(|a| !a.scanned_mailboxes.is_empty())
            .map(|a| a.scanned_mailboxes.len()),
        cert_sha256: account.as_ref().and_then(|a| a.cert_sha256.clone()),
        account: account.map(|a| a.account),
        attention_reason: effective_attention,
        connected,
        syncing: fetching_active || (connected && !state.scan_complete && !scan_paused),
        scan: ScanSnapshot {
            complete: state.scan_complete,
            paused: scan_paused,
            checked: state.scan_checked,
            total: state.scan_total,
            sent_found,
            eligible_sent: if omit_copies || eligible_sent > 0 {
                eligible_sent
            } else {
                state.scan_eligible_sent
            },
            earliest_month: earliest,
            bodies_read: 0,
            folder_cap_warning: state.folder_cap_warning,
        },
        choice: choice.map(|c| ChoiceSnapshot {
            attachments: c.attachments,
            keep_originals: c.keep_originals,
            covered_ranges: covered_ranges_for(c.range),
            confirmed_at_ms: Some(c.confirmed_at_ms),
            range: c.range,
            types: c.types,
            updated_at: c.updated_at,
        }),
        sync: SyncSnapshot {
            active: fetching_active,
            done: state.fetch_done,
            total: state.fetch_total,
            last_added_at: state.last_added_at,
            last_checked_at: state.last_checked_at,
        },
        accounting,
        runs: run_snapshots,
    })
}

// ---------------------------------------------------------------------------
// Internal helpers for extraction, windowing, and segment serialization
// ---------------------------------------------------------------------------

#[derive(Default)]
struct FetchedBody {
    plain: Option<String>,
    html: Option<String>,
    flowed: Option<bool>,
    missing_from_server: bool,
    left_out: bool,
}

fn evidence_text(b: &FetchedBody) -> String {
    match (&b.plain, &b.html) {
        (Some(p), _) if !p.trim().is_empty() => p.clone(),
        (_, Some(h)) => crate::html::render(h),
        _ => String::new(),
    }
}

struct PreparedExchange {
    decision: Decision,
    owner_hdr: Header,
    owner_ex: Extracted,
    parent_evidence: Option<String>,
    reply_to: Option<Value>,
    sent_ms: i64,
}

fn build_reply_to(ph: &Header, pex: &Extracted) -> Value {
    let author = ph
        .from
        .first()
        .map(crate::model::Addr::label)
        .unwrap_or_else(|| "Unknown".to_owned());
    let from_addr = ph.from.first().and_then(|a| a.address.clone());
    let sent_at = ph
        .when_ms()
        .and_then(|ms| Timestamp::from_millisecond(ms).ok())
        .map(|ts| ts.to_string());
    let raw_text = pex.text.trim();
    let capped = if raw_text.is_empty() {
        extract::CappedText {
            text: ANSWERED_NO_TEXT_FALLBACK.to_owned(),
            truncated: false,
            cut_chars: 0,
            cut_at: None,
        }
    } else {
        cap_text(raw_text, CAP_CHARS)
    };
    let mut obj = Map::new();
    obj.insert("key".into(), Value::String(ph.key.clone()));
    if let Some(mid) = &ph.message_id {
        obj.insert("message_id".into(), Value::String(mid.clone()));
    }
    obj.insert("author".into(), Value::String(author));
    if let Some(addr) = from_addr {
        obj.insert("from".into(), Value::String(addr));
    }
    if let Some(ts) = sent_at {
        obj.insert("sent_at".into(), Value::String(ts));
    }
    obj.insert("text".into(), Value::String(capped.text));
    if capped.truncated {
        obj.insert("truncated".into(), Value::Bool(true));
        obj.insert("cut_chars".into(), Value::from(capped.cut_chars as u64));
        if let Some(how) = capped.cut_at {
            obj.insert("cut_at".into(), Value::String(how.to_owned()));
        }
    }
    let atts = ph.named_attachments();
    if !atts.is_empty() {
        obj.insert(
            "attachments".into(),
            serde_json::to_value(&atts).unwrap_or(Value::Null),
        );
    }
    Value::Object(obj)
}

fn serialize_forwarded(blocks: &[ForwardedBlock]) -> Option<Value> {
    if blocks.is_empty() {
        return None;
    }
    let items: Vec<Value> = blocks
        .iter()
        .filter_map(|block| {
            if block.text.trim().is_empty() {
                return None;
            }
            let mut obj = Map::new();
            if let Some(from) = &block.from {
                obj.insert("from".into(), Value::String(from.clone()));
            }
            if let Some(date) = &block.date {
                obj.insert("date".into(), Value::String(date.clone()));
            }
            if let Some(subject) = &block.subject {
                obj.insert("subject".into(), Value::String(subject.clone()));
            }
            obj.insert("text".into(), Value::String(block.text.clone()));
            if block.truncated {
                obj.insert("truncated".into(), Value::Bool(true));
                obj.insert("cut_chars".into(), Value::from(block.cut_chars as u64));
                if let Some(how) = &block.cut_at {
                    obj.insert("cut_at".into(), Value::String(how.clone()));
                }
            }
            Some(Value::Object(obj))
        })
        .collect();
    (!items.is_empty()).then_some(Value::Array(items))
}

fn build_turn_row(ex: &PreparedExchange, seg_start: Timestamp, provider: &str) -> Value {
    let h = &ex.owner_hdr;
    let offset_secs = ex.sent_ms.saturating_sub(seg_start.as_millisecond()).max(0) / 1000;
    let start_str = format!(
        "{:02}:{:02}:{:02}",
        offset_secs / 3600,
        (offset_secs % 3600) / 60,
        offset_secs % 60
    );
    let sent_at = Timestamp::from_millisecond(ex.sent_ms)
        .ok()
        .map(|ts| ts.to_string());
    let to_labels: Vec<String> = h.to.iter().map(crate::model::Addr::label).collect();
    let to_addresses: Vec<Option<String>> = h.to.iter().map(|a| a.address.clone()).collect();
    let cc_labels: Vec<String> = h.cc.iter().map(crate::model::Addr::label).collect();
    let atts = h.named_attachments();
    let file_count = atts.iter().filter(|a| !a.inline).count();
    let inline_count = atts.iter().filter(|a| a.inline).count();
    let has_forwarded = !ex.owner_ex.forwarded.is_empty();

    let (turn_text, uncertain_spans) = if ex.owner_ex.text.trim().is_empty() {
        (
            owner_fallback_text(file_count, inline_count, has_forwarded).to_owned(),
            Vec::new(),
        )
    } else {
        (
            ex.owner_ex.text.clone(),
            ex.owner_ex.uncertain_spans.clone(),
        )
    };

    let mut email_meta = Map::new();
    email_meta.insert("provider".into(), Value::String(provider.to_owned()));
    email_meta.insert("key".into(), Value::String(ex.decision.key.clone()));
    if let Some(mid) = &h.message_id {
        email_meta.insert("message_id".into(), Value::String(mid.clone()));
    }
    if let Some(gm) = &h.gm_msgid {
        email_meta.insert("gm_msgid".into(), Value::String(gm.clone()));
    }
    if let Some(gt) = &h.gm_thrid {
        email_meta.insert("gm_thrid".into(), Value::String(gt.clone()));
    }
    if let Some(from_addr) = h.from.first().and_then(|a| a.address.clone()) {
        email_meta.insert("from".into(), Value::String(from_addr));
    }
    if !to_addresses.is_empty() {
        email_meta.insert(
            "to_addresses".into(),
            serde_json::to_value(&to_addresses).unwrap_or(Value::Null),
        );
    }
    if let Some(mt) = ex.decision.message_type {
        email_meta.insert("message_type".into(), Value::String(mt.as_str().to_owned()));
    }
    email_meta.insert(
        "parent_outcome".into(),
        Value::String(ex.decision.parent.outcome.clone()),
    );
    if let Some(rule) = ex.decision.parent.parent_match_rule {
        email_meta.insert(
            "parent_match_rule".into(),
            Value::String(rule.as_str().to_owned()),
        );
    }
    if let Some(reason) = &ex.decision.parent.reason {
        email_meta.insert("parent_reason".into(), Value::String(reason.clone()));
    }
    email_meta.insert(
        "extractor".into(),
        Value::String(ex.owner_ex.extractor.clone()),
    );
    email_meta.insert(
        "rules_version".into(),
        Value::from(ex.decision.rules_version),
    );

    let mut row = Map::new();
    row.insert("start".into(), Value::String(start_str));
    row.insert("source_ms".into(), Value::from(ex.sent_ms));
    if let Some(ts) = sent_at {
        row.insert("sent_at".into(), Value::String(ts));
    }
    row.insert("speaker".into(), Value::String("You".into()));
    row.insert("is_owner".into(), Value::Bool(true));
    if !to_labels.is_empty() {
        row.insert(
            "to".into(),
            serde_json::to_value(&to_labels).unwrap_or(Value::Null),
        );
    }
    if !cc_labels.is_empty() {
        row.insert(
            "cc".into(),
            serde_json::to_value(&cc_labels).unwrap_or(Value::Null),
        );
    }
    if let Some(subj) = h
        .subject
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        row.insert("subject".into(), Value::String(subj.to_owned()));
    }
    row.insert("text".into(), Value::String(turn_text));
    if !uncertain_spans.is_empty() {
        row.insert(
            "uncertain_spans".into(),
            serde_json::to_value(&uncertain_spans).unwrap_or(Value::Null),
        );
    }
    if let Some(fwd) = serialize_forwarded(&ex.owner_ex.forwarded) {
        row.insert("forwarded".into(), fwd);
    }
    if let Some(reply) = &ex.reply_to {
        row.insert("reply_to".into(), reply.clone());
    }
    if !atts.is_empty() {
        row.insert(
            "attachments".into(),
            serde_json::to_value(&atts).unwrap_or(Value::Null),
        );
    }
    row.insert("email".into(), Value::Object(email_meta));
    Value::Object(row)
}

fn group_moment_windows(
    mut exchanges: Vec<PreparedExchange>,
    zone: &TimeZone,
) -> Vec<(String, String, Timestamp, Vec<PreparedExchange>)> {
    exchanges.sort_by_key(|e| e.sent_ms);
    let mut windows: Vec<(String, String, Timestamp, Vec<PreparedExchange>)> = Vec::new();
    for ex in exchanges {
        let ts = Timestamp::from_millisecond(ex.sent_ms).unwrap_or(Timestamp::UNIX_EPOCH);
        let z = ts.to_zoned_datetime(zone.clone());
        let day = z.strftime("%Y%m%d").to_string();
        if let Some(last) = windows.last_mut()
            && last.0 == day
            && ts.as_second().saturating_sub(last.2.as_second()) < 300
        {
            last.3.push(ex);
            continue;
        }
        let hms = z.strftime("%H%M%S").to_string();
        windows.push((day, hms, ts, vec![ex]));
    }
    windows
}

fn allocate_fresh_segment_key(
    root: &Path,
    day: &str,
    hms: &str,
    reserved: &mut HashSet<String>,
) -> String {
    let stream_dir = root.join("chronicle").join(day).join(EMAIL_STREAM);
    let mut duration = 300u32;
    loop {
        let candidate = format!("{hms}_{duration}");
        if !stream_dir.join(&candidate).exists()
            && reserved.insert(format!("{day}/{EMAIL_STREAM}/{candidate}"))
        {
            return candidate;
        }
        duration = duration.saturating_add(1);
    }
}

fn upsert_run_record(runs: &mut Vec<SyncRunRecord>, updated: &SyncRunRecord) {
    if updated.messages == 0 {
        return;
    }
    if let Some(existing) = runs.iter_mut().find(|r| r.id == updated.id) {
        *existing = updated.clone();
    } else {
        runs.push(updated.clone());
    }
}

fn make_run_id(account: &str, now: Timestamp, count: usize) -> String {
    let stamp = now.strftime("%Y%m%d_%H%M%S");
    let tag = hex_sha256(format!("{account}|{}|{count}", now.as_millisecond()).as_bytes());
    format!("email-{stamp}-{}", &tag[..8])
}

fn hex_sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Build a content-free map of `run_id -> SyncRunRecord` for per-run Trash lookups.
pub fn find_run(root: &Path, run_id: &str) -> Result<Option<SyncRunRecord>> {
    let runs = store::read_runs(root)?;
    Ok(runs.into_iter().find(|r| r.id == run_id))
}

/// Validate a sync run ID before using it in HTTP path lookups.
#[must_use]
pub fn is_valid_run_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id.starts_with("email-")
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// Compute segment/message/day breakdown for a single sync run's Trash preview.
#[must_use]
pub fn run_live_segments(root: &Path, run: &SyncRunRecord) -> Vec<String> {
    run.segments
        .iter()
        .filter(|seg_rel| {
            let dir = root.join("chronicle").join(seg_rel);
            dir.join("conversation_transcript.jsonl").is_file()
                && !dir.join("tombstone.json").is_file()
        })
        .cloned()
        .collect()
}

/// Convenience helper for CLI `--sync email --save [--scheduled]` execution over live IMAP.
/// What a live sync does before it opens the mailbox.
pub(crate) enum LiveStart {
    Open(MailboxConnection),
    Skip(SyncReport),
}

fn skipped_report(state: &SourceState) -> SyncReport {
    SyncReport {
        run_id: None,
        scanned: state.scan_checked,
        landed_messages: 0,
        landed_segments: 0,
        skipped_already_landed: 0,
        missing_in_mailbox: 0,
        left_out_in_mailbox: 0,
        deleted_in_mailbox: 0,
        stripped_parents_in_mailbox: 0,
        wire: WireAudit::default(),
        created_segments: Vec::new(),
    }
}

/// Decide whether this process opens the mailbox. On a computer with no key
/// store (`tier`), the running journal (`memory_holder`) holds a sign-in
/// mailbox's sign-in and runs its hourly sync itself: the scheduled child
/// skips it with success, and nothing here records attention for it.
pub(crate) fn live_start(
    root: &Path,
    scheduled: bool,
    tier: solstone_core_sign_in_custody::Tier,
    memory_holder: bool,
) -> Result<LiveStart> {
    // Read the account and its temporary marker together with respect to
    // install, promotion and disconnect. Release before opening the network.
    let _lock = store::try_hold_sync_lock(root)?;
    let Some(creds) = store::read_credentials(root)? else {
        return Err(EmailError::NotConnected);
    };
    let meta = store::read_account(root)?;
    let cfg = ImapConnectionConfig::from_credentials(&creds, meta.as_ref())?;
    let state = store::read_state(root)?;
    // The scheduler can still open a disk-backed account when a new host
    // probe fails, and cannot use a temporary one until promotion completes.
    let held_by_journal = !memory_holder
        && cfg.auth_mode.is_gmail_api()
        && (state.temporary_google
            || ((scheduled || tier == solstone_core_sign_in_custody::Tier::MemoryOnly)
                && !root.join(crate::sign_in::GMAIL_SIGN_IN_REL).exists()));
    if held_by_journal && !scheduled {
        return Err(EmailError::SignInHeldByJournal);
    }
    if scheduled && (state.attention_reason.is_some() || held_by_journal) {
        return Ok(LiveStart::Skip(skipped_report(&state)));
    }
    if scheduled && crate::sign_in::blocked_by_keyring(root, cfg.auth_mode) {
        if !state.scan_paused && store::read_choice(root)?.is_some() {
            let mut current = state;
            current.missed_for_lock = true;
            store::write_state(root, &current)?;
            return Err(EmailError::SignInStoreUnavailable);
        }
        return Ok(LiveStart::Skip(skipped_report(&state)));
    }
    Ok(LiveStart::Open(MailboxConnection {
        cfg,
        connected_at: meta.map(|m| m.connected_at),
    }))
}

/// The session that an open (including a failed one) belongs to. Never
/// substitute a fresh configuration for a client already opened elsewhere.
#[derive(PartialEq, Eq)]
pub struct MailboxConnection {
    cfg: ImapConnectionConfig,
    connected_at: Option<String>,
}

type Reader = Box<dyn ImapSource + Send>;

impl MailboxConnection {
    pub fn installed(mut cfg: ImapConnectionConfig, now: Timestamp) -> Self {
        cfg.oauth_access_token = None;
        Self {
            cfg,
            connected_at: Some(now.to_string()),
        }
    }

    pub fn current(root: &Path) -> Result<Self> {
        let creds = store::read_credentials(root)?.ok_or(EmailError::NotConnected)?;
        let meta = store::read_account(root)?;
        let cfg = ImapConnectionConfig::from_credentials(&creds, meta.as_ref())?;
        Ok(Self {
            cfg,
            connected_at: meta.map(|m| m.connected_at),
        })
    }

    pub fn connected_at(&self) -> &str {
        self.connected_at.as_deref().unwrap_or_default()
    }

    fn saves_map(&self) -> bool {
        self.cfg.auth_mode.is_gmail_api() || self.cfg.auth_mode.is_microsoft_graph()
    }

    pub fn discard(&self, mut client: Reader) {
        // The API adapters flush a journal-local UID map on logout.
        if !self.saves_map() {
            let _ = client.logout();
        }
    }

    /// Dial outside the lock, then admit the result under the same lock as
    /// every scan and ledger write. This also fences late opener failures.
    pub fn run<T>(
        self,
        root: &Path,
        initial: Option<Reader>,
        opener: impl Fn(&ImapConnectionConfig) -> Result<Reader>,
        backoff: std::time::Duration,
        on_error: impl FnOnce(&EmailError),
        work: impl FnOnce(&mut dyn ImapSource) -> Result<T>,
    ) -> Result<T> {
        let opened = initial.map_or_else(|| opener(&self.cfg), Ok);
        let admitted = store::hold_sync_lock(root).and_then(|lock| match Self::current(root) {
            Ok(current) if current == self => Ok(lock),
            Ok(_) | Err(EmailError::NotConnected) => Err(EmailError::Cancelled),
            Err(err) => Err(err),
        });
        let lock = match admitted {
            Ok(lock) => lock,
            Err(err) => {
                if let Ok(client) = opened {
                    self.discard(client);
                }
                return Err(err);
            }
        };
        let initial = opened.inspect_err(on_error)?;
        let mut client = ReconnectingImapSource::with_initial(
            initial,
            || opener(&self.cfg),
            DEFAULT_RECONNECT_RETRIES,
            backoff,
        );
        let outcome = work(&mut client);
        if !self.saves_map() {
            drop(lock);
        }
        let _ = client.logout();
        outcome
    }
}

pub fn sync_live_email(root: &Path, scheduled: bool, scan_only: bool) -> Result<SyncReport> {
    sync_live_email_with_publisher(root, scheduled, scan_only, None)
}

/// Same as [`sync_live_email`], invoking `on_batch` after each landed batch.
pub fn sync_live_email_with_publisher(
    root: &Path,
    scheduled: bool,
    scan_only: bool,
    on_batch: Option<BatchPublishHook<'_>>,
) -> Result<SyncReport> {
    sync_live_email_with_hooks(root, scheduled, scan_only, on_batch, None)
}

pub fn sync_live_email_with_hooks(
    root: &Path,
    scheduled: bool,
    scan_only: bool,
    on_batch: Option<BatchPublishHook<'_>>,
    on_delete: Option<DeletionReconcileHook<'_>>,
) -> Result<SyncReport> {
    let cfg = match live_start(
        root,
        scheduled,
        solstone_core_sign_in_custody::host_tier().0,
        solstone_core_sign_in_custody::is_memory_holder(),
    )? {
        LiveStart::Open(cfg) => cfg,
        LiveStart::Skip(report) => return Ok(report),
    };
    let now = Timestamp::now();
    let zone = store::journal_timezone(root);
    let open_source = |root: &std::path::Path, cfg: &ImapConnectionConfig| {
        if cfg.auth_mode.is_gmail_api() {
            crate::gmail::open_live(root, cfg)
        } else if cfg.auth_mode.is_microsoft_graph() {
            crate::microsoft::open_live(root, cfg)
        } else {
            crate::oauth::open_live_imap(root, cfg)
        }
    };
    cfg.run(
        root,
        None,
        |cfg| open_source(root, cfg),
        DEFAULT_RECONNECT_BACKOFF,
        |err| {
            let _ = record_sync_failure(root, err);
        },
        |client| {
            if scan_only {
                let scan = run_header_scan(root, client, now, &zone, true)?;
                Ok(SyncReport {
                    run_id: None,
                    scanned: scan.checked,
                    landed_messages: 0,
                    landed_segments: 0,
                    skipped_already_landed: 0,
                    missing_in_mailbox: 0,
                    left_out_in_mailbox: 0,
                    deleted_in_mailbox: 0,
                    stripped_parents_in_mailbox: 0,
                    wire: scan.wire,
                    created_segments: Vec::new(),
                })
            } else {
                run_sync_with_hooks(
                    root,
                    client,
                    now,
                    &zone,
                    SyncOptions {
                        lock_held: true,
                        ..Default::default()
                    },
                    on_batch,
                    on_delete,
                )
            }
        },
    )
}

/// Summary of a single email sync's landed segments by day (used for Trash preview).
#[must_use]
pub fn run_day_bounds(segments: &[String]) -> Option<(String, String)> {
    let mut days: BTreeSet<&str> = BTreeSet::new();
    for seg in segments {
        if let Some(day) = seg.split('/').next()
            && day.len() == 8
        {
            days.insert(day);
        }
    }
    let first = (*days.first()?).to_owned();
    let last = (*days.last()?).to_owned();
    Some((first, last))
}

/// Count live messages belonging to `run_id` using `config/email/landed.jsonl`.
pub fn run_live_message_count(root: &Path, run_id: &str) -> Result<usize> {
    let landed = store::read_landed(root)?;
    Ok(landed
        .iter()
        .zip(store::landed_liveness(root, &landed))
        .filter(|(r, live)| r.run_id == run_id && *live)
        .count())
}

fn contains_cid_ref(html: &str) -> bool {
    html.as_bytes()
        .windows(4)
        .any(|w| w.eq_ignore_ascii_case(b"cid:"))
}

fn header_has_inline_part(tree: &Part) -> bool {
    let mut parts = Vec::new();
    tree.walk(&mut parts);
    parts.into_iter().any(|p| {
        p.content_id.is_some()
            || p.disposition
                .as_deref()
                .is_some_and(|d| d.eq_ignore_ascii_case("inline"))
    })
}

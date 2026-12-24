// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! HTTP routes for the phase 1 email source (`/app/sources/api/email/*`).
//!
//! Aligns with the shared `/app/sources/api/<source>` contract:
//! - `GET    /app/sources/api/email`
//! - `POST   /app/sources/api/email/keyring-seen`
//! - `POST   /app/sources/api/email/discover`
//! - `POST   /app/sources/api/email/oauth/start`
//! - `GET    /app/sources/api/email/oauth/status/{attempt_id}`
//! - `POST   /app/sources/api/email/oauth/finish/{attempt_id}`
//! - `POST   /app/sources/api/email/oauth/cancel`
//! - `POST   /app/sources/api/email/gmail/start`
//! - `GET    /app/sources/api/email/gmail/status/{attempt_id}`
//! - `POST   /app/sources/api/email/gmail/finish/{attempt_id}`
//! - `POST   /app/sources/api/email/gmail/cancel`
//! - `POST   /app/sources/api/email/microsoft/start`
//! - `GET    /app/sources/api/email/microsoft/status/{attempt_id}`
//! - `POST   /app/sources/api/email/microsoft/finish/{attempt_id}`
//! - `POST   /app/sources/api/email/microsoft/cancel`
//! - `GET    /app/sources/api/email/choice-preview`
//! - `POST   /app/sources/api/email/connect`
//! - `POST   /app/sources/api/email/scan/resume`
//! - `POST   /app/sources/api/email/scan/cancel`
//! - `POST   /app/sources/api/email/choice`
//! - `POST   /app/sources/api/email/sync`
//! - `PUT    /app/sources/api/email/password`
//! - `DELETE /app/sources/api/email`
//! - `GET    /app/sources/api/email/runs/{id}/delete`
//! - `DELETE /app/sources/api/email/runs/{id}`

use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::{
    Extension, Router,
    body::Bytes,
    extract::{Path as AxumPath, Query},
    http::{HeaderMap, StatusCode, header::USER_AGENT},
    response::{IntoResponse, Response},
    routing::{delete, get, post, put},
};
use jiff::Timestamp;
use serde::Deserialize;
use serde_json::{Value, json};
use solstone_core_convey_http::coalesce::ResponseLocale;
use solstone_core_convey_http::identity::AccessBasis;
use solstone_core_convey_http::window_catalog::{response_locale, text};
use solstone_core_email::attachment_sync;
use solstone_core_email::choice::AttachmentScope;
use solstone_core_email::discovery::{self, DiscoveryResult};
use solstone_core_email::error::EmailError;
use solstone_core_email::gmail::{self, CustodyGmailTokenStore, GmailTokenStore, GoogleClient};
use solstone_core_email::gmail_sign_in::{
    self, GmailAttemptLookupError, GmailBeginError, GmailSignInAttempt, GmailSignInFailure,
    GmailSignInOutcome, GmailSignInPurpose, GrantedGmailSignIn,
};
use solstone_core_email::imap::{DEFAULT_RECONNECT_BACKOFF, ImapSource};
use solstone_core_email::microsoft::{
    CustodyMicrosoftTokenStore, MicrosoftClient, MicrosoftTokenStore,
};
use solstone_core_email::microsoft_sign_in::{
    self, BrowserReceiveError, DeviceCodeClock, DevicePollTerminal, GrantedMicrosoftSignIn,
    MicrosoftAttemptLookupError, MicrosoftAttemptState, MicrosoftBeginError,
    MicrosoftSignInAttempt, MicrosoftSignInFailure, MicrosoftSignInMode, MicrosoftSignInPurpose,
    MicrosoftSignInReason, SystemDeviceCodeClock,
};
use solstone_core_email::model::{MessageType, RangePreset};
use solstone_core_email::oauth::{
    self as email_oauth, BeginEmailOAuthRequest, CallbackCopy, EmailOAuthAttempt,
    EmailOAuthAttemptState, EmailOAuthBeginError, EmailOAuthOutcome,
};
use solstone_core_email::reconcile::{AppliedMailboxDeletions, MailboxDeletionPlan};
use solstone_core_email::sign_in::{MICROSOFT_SIGN_IN_REL, MICROSOFT_SIGN_IN_RENEWAL_REL};
use solstone_core_email::store::{
    self, AuthMode, EMAIL_STREAM, ImapConnectionConfig, PROVIDER_GMAIL, PROVIDER_IMAP,
    PROVIDER_MICROSOFT, TlsMode,
};
use solstone_core_email::sync::{
    self, CreatedEmailSegment, MailboxConnection, SyncOptions, find_run, is_valid_run_id,
    run_day_bounds, run_live_message_count, run_live_segments,
};
use solstone_core_import::email_delete::{
    EditedSegmentUpdate, EmailDeletionBatch, StripReplyToEdit, WholeSegmentDelete,
    apply_email_deletions,
};
use solstone_core_import::publish::{CreatedSegment, PublicationInput, PublicationStatus, publish};
use solstone_core_indexer_store::RetentionIndex;
use solstone_core_journal_io::whole_journal_restore::{TargetUse, TargetUseOwner};
use solstone_core_oauth::oidc::JwksCache;
use solstone_core_oauth::ssrf::{OAuthHttpClient, SsrfHttpsClient};
use solstone_core_removals::{Action, Page, Surface, Unit};
use solstone_core_retention::notify::IndexNotify;
use solstone_core_segment::{ImportSource, Kind as SegmentKind, StreamHints};
use solstone_core_sign_in_custody::{self as custody, Loaded};

use crate::http::json_response;
use crate::request_body::{JsonBody, json_body};

/// Injectable IMAP connection factory so production uses live read-only
/// TLS/IMAP while tests inject an in-memory mock IMAP server.
pub(crate) type ImapOpener = Arc<
    dyn Fn(&ImapConnectionConfig) -> solstone_core_email::error::Result<Box<dyn ImapSource + Send>>
        + Send
        + Sync,
>;

/// Injectable discovery hook so production uses live zero-leak system DNS
/// + SSRF-safe domain HTTPS while unit tests can stay offline.
pub(crate) type EmailDiscoverer =
    Arc<dyn Fn(&str, bool) -> solstone_core_email::error::Result<DiscoveryResult> + Send + Sync>;

/// What Sign in with Google needs: whether this build offers it, the
/// build's desktop client, and the way to reach Google.
#[derive(Clone)]
pub(crate) struct GoogleSignIn {
    offered: bool,
    client: Option<GoogleClient>,
    http: Arc<dyn OAuthHttpClient>,
}

impl GoogleSignIn {
    fn compiled() -> Self {
        Self {
            offered: solstone_core_email::gmail::compiled_sign_in_offered(),
            client: solstone_core_email::gmail::compiled_google_client(),
            http: Arc::new(SsrfHttpsClient::new()),
        }
    }
}

/// What Sign in with Microsoft needs: offer gate, public Entra client, HTTP client,
/// JWKS cache, and RFC 8628 Device Code polling clock.
#[derive(Clone)]
pub(crate) struct MicrosoftSignIn {
    offered: bool,
    client: Option<MicrosoftClient>,
    http: Arc<dyn OAuthHttpClient>,
    jwks_cache: Arc<JwksCache>,
    clock: Arc<dyn DeviceCodeClock>,
    #[cfg(test)]
    fail_commit_once: Arc<AtomicBool>,
}

impl MicrosoftSignIn {
    fn compiled() -> Self {
        Self {
            offered: solstone_core_email::microsoft::compiled_sign_in_offered(),
            client: solstone_core_email::microsoft::compiled_microsoft_client(),
            http: Arc::new(SsrfHttpsClient::new()),
            jwks_cache: Arc::new(JwksCache::new()),
            clock: Arc::new(SystemDeviceCodeClock),
            #[cfg(test)]
            fail_commit_once: Arc::new(AtomicBool::new(false)),
        }
    }
}

#[derive(Clone)]
pub(crate) struct EmailService {
    target_use: TargetUseOwner,
    root: PathBuf,
    busy: Arc<AtomicBool>,
    resync_requested: Arc<Mutex<Option<String>>>,
    opener: ImapOpener,
    discoverer: EmailDiscoverer,
    reconnect_backoff: Duration,
    google: GoogleSignIn,
    microsoft: MicrosoftSignIn,
}

impl EmailService {
    pub(crate) fn live(root: PathBuf) -> Self {
        let target_use = TargetUseOwner::new(&root);
        Self::live_with_target_use(root, target_use)
    }

    pub(crate) fn live_with_target_use(root: PathBuf, target_use: TargetUseOwner) -> Self {
        let opener_root = root.clone();
        let opener: ImapOpener = Arc::new(move |cfg| {
            if cfg.auth_mode.is_gmail_api() {
                solstone_core_email::gmail::open_live(&opener_root, cfg)
            } else if cfg.auth_mode.is_microsoft_graph() {
                solstone_core_email::microsoft::open_live(&opener_root, cfg)
            } else {
                email_oauth::open_live_imap(&opener_root, cfg)
            }
        });
        let discoverer: EmailDiscoverer = Arc::new(discovery::discover_email_with_options);
        Self {
            target_use,
            root,
            busy: Arc::new(AtomicBool::new(false)),
            resync_requested: Arc::new(Mutex::new(None)),
            opener,
            discoverer,
            reconnect_backoff: DEFAULT_RECONNECT_BACKOFF,
            google: GoogleSignIn::compiled(),
            microsoft: MicrosoftSignIn::compiled(),
        }
    }

    #[cfg(test)]
    pub(crate) fn with_opener(root: PathBuf, opener: ImapOpener) -> Self {
        Self {
            target_use: TargetUseOwner::new(&root),
            root,
            busy: Arc::new(AtomicBool::new(false)),
            resync_requested: Arc::new(Mutex::new(None)),
            opener,
            discoverer: Arc::new(discovery::discover_email_with_options),
            reconnect_backoff: Duration::ZERO,
            google: GoogleSignIn::compiled(),
            microsoft: MicrosoftSignIn::compiled(),
        }
    }

    #[cfg(test)]
    pub(crate) fn with_google(
        mut self,
        client: GoogleClient,
        http: Arc<dyn OAuthHttpClient>,
    ) -> Self {
        self.google = GoogleSignIn {
            offered: true,
            client: Some(client),
            http,
        };
        self
    }

    #[cfg(test)]
    pub(crate) fn with_microsoft(
        mut self,
        offered: bool,
        client: Option<MicrosoftClient>,
        http: Arc<dyn OAuthHttpClient>,
        clock: Arc<dyn DeviceCodeClock>,
    ) -> Self {
        self.microsoft = MicrosoftSignIn {
            offered,
            client,
            http,
            jwks_cache: Arc::new(JwksCache::new()),
            clock,
            fail_commit_once: Arc::new(AtomicBool::new(false)),
        };
        self
    }

    #[cfg(test)]
    pub(crate) fn with_discoverer(mut self, discoverer: EmailDiscoverer) -> Self {
        self.discoverer = discoverer;
        self
    }

    fn begin_background(&self) -> Result<Option<BusyGuard>, EmailError> {
        let target = self.target_use.begin().map_err(|_| EmailError::Cancelled)?;
        if self.busy.swap(true, Ordering::SeqCst) {
            return Ok(None);
        }
        Ok(Some(BusyGuard {
            busy: Arc::clone(&self.busy),
            _target: target,
        }))
    }

    pub(crate) fn is_busy(&self) -> bool {
        self.busy.load(Ordering::SeqCst)
    }
}

struct BusyGuard {
    busy: Arc<AtomicBool>,
    // A detached scan or sync can outlive the HTTP request's target lease.
    _target: TargetUse,
}

impl Drop for BusyGuard {
    fn drop(&mut self) {
        self.busy.store(false, Ordering::SeqCst);
    }
}

/// Fast non-blocking check used by `/api/shell/badges` to surface email
/// `needs_attention` on the `sources` rail item and Home attention count.
#[must_use]
pub fn needs_attention(root: &Path) -> bool {
    sync::needs_attention(root)
}

/// Whether Sign in with Microsoft is offered in this build.
#[must_use]
pub fn microsoft_sign_in_offered() -> bool {
    solstone_core_email::microsoft::compiled_sign_in_offered()
}

/// Fast O(1) read-only catalog summary used by `/app/sources/api/catalog`.
#[must_use]
pub fn catalog_status(root: &Path) -> crate::CatalogSyncStatus {
    let summary = sync::catalog_summary(root);
    let state = match summary.state {
        sync::EmailCatalogState::Connected => crate::CatalogSyncState::Connected,
        sync::EmailCatalogState::SettingUp => crate::CatalogSyncState::SettingUp,
        sync::EmailCatalogState::Attention => crate::CatalogSyncState::Attention,
        sync::EmailCatalogState::Disconnected => crate::CatalogSyncState::Disconnected,
        sync::EmailCatalogState::Available => crate::CatalogSyncState::Available,
    };
    crate::CatalogSyncStatus {
        state,
        attention_code: summary.attention_reason,
    }
}

/// How often the running journal syncs a mailbox whose sign-in it holds in memory.
const HOLDER_SYNC_EVERY: Duration = Duration::from_secs(60 * 60);

/// Make this process, the running journal, the holder of mail sign-ins.
///
/// Seals any plain sign-in file left from before the sign-in store (or, on a
/// computer with no key store, takes a plain Google sign-in into memory), and
/// logs each file's outcome, never its contents. On such a computer the
/// scheduled hourly child cannot see a sign-in held here, so this process
/// syncs a signed-in mailbox every hour itself until `stop` turns true.
pub fn start_sign_in_holder(
    root: PathBuf,
    mut stop: Option<tokio::sync::watch::Receiver<bool>>,
    notice: impl Fn(bool) -> bool + Send + Sync + 'static,
) -> tokio::task::JoinHandle<()> {
    custody::become_memory_holder();
    tokio::spawn(async move {
        let sweep_root = root.clone();
        match tokio::task::spawn_blocking(move || custody::seal_existing(&sweep_root)).await {
            Ok(Ok(entries)) => {
                for entry in entries {
                    log::info!("sign-in store: {} {}", entry.file, entry.outcome);
                }
            }
            Ok(Err(err)) => log::warn!("sign-in store could not check saved sign-ins: {err}"),
            Err(err) => log::warn!("sign-in store check did not finish: {err}"),
        }
        let index_root = root.clone();
        match tokio::task::spawn_blocking(move || sync::drop_scan_left_by_disconnect(&index_root))
            .await
        {
            Ok(Ok(true)) => log::info!("email: removed the index of a disconnected mailbox"),
            Ok(Ok(false)) => {}
            Ok(Err(err)) => {
                log::warn!("email: could not remove the index of a disconnected mailbox: {err}");
            }
            Err(err) => log::warn!("email: disconnected-mailbox check did not finish: {err}"),
        }
        let svc = EmailService::live(root);
        let notice = Arc::new(notice);
        let mut hourly = std::time::Instant::now();
        let mut active = None;
        loop {
            let interval = Duration::from_secs(60);
            if let Some(stop) = stop.as_mut() {
                if tokio::time::timeout(interval, stop.wait_for(|v| *v))
                    .await
                    .is_ok()
                {
                    return;
                }
            } else {
                tokio::time::sleep(interval).await;
            }
            let tick = svc.clone();
            let due = hourly.elapsed() >= HOLDER_SYNC_EVERY;
            let update = Arc::clone(&notice);
            match tokio::task::spawn_blocking(move || {
                let blocked = recover_sign_in(&tick, due)?;
                let recorded = active == Some(blocked) || update(blocked);
                Ok::<_, EmailError>(recorded.then_some(blocked))
            })
            .await
            {
                Ok(Ok(recorded)) => {
                    active = recorded;
                    if due {
                        hourly = std::time::Instant::now();
                    }
                }
                Ok(Err(EmailError::Busy)) => {}
                Ok(Err(err)) => log::warn!("email sign-in check: {err}"),
                Err(err) => log::warn!("email sign-in check did not finish: {err}"),
            }
        }
    })
}

/// The scheduled child records an actual missed sync. Recheck here even
/// without a browser. Never infer a missed sync from the machine's uptime.
fn recover_sign_in(svc: &EmailService, hourly: bool) -> Result<bool, EmailError> {
    use solstone_core_email::sign_in;
    let root = &svc.root;
    let Some(creds) = store::read_credentials(root)? else {
        return Ok(false);
    };
    let Some(rel) = sign_in::sign_in_rel(creds.auth_mode) else {
        return Ok(false);
    };
    let current = store::read_state(root)?;
    let held = custody::in_memory(root, rel);
    if !held
        && !current.missed_for_lock
        && !current.lock_seen
        && !current.temporary_google
        && !custody::is_plain(root, rel)
        && !custody::is_plain(root, &format!("{rel}.renewal"))
    {
        return Ok(false);
    }
    let lock = store::try_hold_sync_lock(root)?;
    if store::read_credentials(root)?.as_ref() != Some(&creds) {
        return Err(EmailError::Busy);
    }
    let mut state = store::read_state(root)?;
    let enabled = state.attention_reason.is_none()
        && !state.scan_paused
        && store::read_choice(root)?.is_some();
    if sign_in::blocked_by_keyring(root, creds.auth_mode) {
        return Ok(enabled && state.missed_for_lock && !state.lock_seen);
    }
    for path in [rel, &format!("{rel}.renewal")] {
        if let Err(err) = custody::promote(root, path) {
            log::warn!("could not protect the mail sign-in yet: {err}");
        }
    }
    let still_held = custody::in_memory(root, rel);
    if state.temporary_google && !still_held && root.join(rel).is_file() {
        state.temporary_google = false;
        store::write_state(root, &state)?;
    }
    let mut resume = false;
    if state.missed_for_lock || state.lock_seen {
        // An unavailable store is not evidence that a lock has cleared.
        match sign_in::presence(root, creds.auth_mode) {
            Some(sign_in::Presence::StoreUnavailable) => {
                return Err(EmailError::SignInStoreUnavailable);
            }
            Some(sign_in::Presence::Held) => resume = enabled && state.missed_for_lock,
            _ => {}
        }
        // A queued worker can lose the race to another process or a restart.
        // Keep the missed check until the mailbox is actually opened.
        if !resume {
            state.missed_for_lock = false;
            state.lock_seen = false;
            store::write_state(root, &state)?;
        }
    }
    drop(lock);
    if (resume && !svc.is_busy()) || (hourly && still_held && enabled) {
        spawn_background_sync_with_optional_source(svc, None)?;
    }
    Ok(false)
}

fn mark_keyring_seen(root: &Path) -> Result<(), EmailError> {
    let _lock = store::try_hold_sync_lock(root)?;
    if let Some(creds) = store::read_credentials(root)?
        && solstone_core_email::sign_in::blocked_by_keyring(root, creds.auth_mode)
    {
        let mut state = store::read_state(root)?;
        if !state.lock_seen {
            state.lock_seen = true;
            store::write_state(root, &state)?;
        }
    }
    Ok(())
}

pub(crate) fn routes_with_service(svc: EmailService) -> Router {
    let s_gmail_start = svc.clone();
    let s_gmail_status = svc.clone();
    let s_gmail_finish = svc.clone();
    let s_ms_start = svc.clone();
    let s_ms_status = svc.clone();
    let s_ms_finish = svc.clone();
    let s_get = svc.clone();
    let s_seen = svc.clone();
    let s_delete = svc.clone();
    let s_discover = svc.clone();
    let s_oauth_start = svc.clone();
    let s_oauth_status = svc.clone();
    let s_oauth_finish = svc.clone();
    let s_preview = svc.clone();
    let s_connect = svc.clone();
    let s_resume = svc.clone();
    let s_cancel = svc.clone();
    let s_choice = svc.clone();
    let s_attachment = svc.clone();
    let s_sync = svc.clone();
    let s_password = svc.clone();
    let s_run_preview = svc.clone();
    let s_run_delete = svc;

    Router::new()
        .route(
            "/app/sources/api/email/keyring-seen",
            post(move |Extension(basis): Extension<AccessBasis>| {
                let root = s_seen.root.clone();
                async move {
                    if gmail_owner(basis).is_none() {
                        return gmail_owner_required_response();
                    }
                    match tokio::task::spawn_blocking(move || mark_keyring_seen(&root)).await {
                        Ok(Ok(())) => axum::Json(json!({"ok":true})).into_response(),
                        Ok(Err(err)) => map_email_error(&err),
                        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
                    }
                }
            }),
        )
        .route(
            "/app/sources/api/email",
            get(move || get_status(s_get.clone()))
                .delete(move || disconnect_email(s_delete.clone())),
        )
        .route(
            "/app/sources/api/email/discover",
            post(move |body| discover_email_route(s_discover.clone(), body)),
        )
        .route(
            "/app/sources/api/email/oauth/start",
            post(move |locale: Option<Extension<ResponseLocale>>, body| {
                oauth_start_route(s_oauth_start.clone(), response_locale(locale), body)
            }),
        )
        .route(
            "/app/sources/api/email/oauth/status/{attempt_id}",
            get(move |path| oauth_status_route(s_oauth_status.clone(), path)),
        )
        .route(
            "/app/sources/api/email/oauth/finish/{attempt_id}",
            post(move |path, body| oauth_finish_route(s_oauth_finish.clone(), path, body)),
        )
        .route(
            "/app/sources/api/email/oauth/cancel",
            post(oauth_cancel_route),
        )
        .route(
            "/app/sources/api/email/gmail/start",
            post(
                move |locale: Option<Extension<ResponseLocale>>, basis, body| {
                    gmail_start_route(s_gmail_start.clone(), response_locale(locale), basis, body)
                },
            ),
        )
        .route(
            "/app/sources/api/email/gmail/status/{attempt_id}",
            get(move |basis, path| gmail_status_route(s_gmail_status.clone(), basis, path)),
        )
        .route(
            "/app/sources/api/email/gmail/finish/{attempt_id}",
            post(move |basis, path, body| {
                gmail_finish_route(s_gmail_finish.clone(), basis, path, body)
            }),
        )
        .route(
            "/app/sources/api/email/gmail/cancel",
            post(gmail_cancel_route),
        )
        .route(
            "/app/sources/api/email/microsoft/start",
            post(
                move |locale: Option<Extension<ResponseLocale>>, basis, body| {
                    microsoft_start_route(s_ms_start.clone(), response_locale(locale), basis, body)
                },
            ),
        )
        .route(
            "/app/sources/api/email/microsoft/status/{attempt_id}",
            get(move |basis, path| microsoft_status_route(s_ms_status.clone(), basis, path)),
        )
        .route(
            "/app/sources/api/email/microsoft/finish/{attempt_id}",
            post(move |basis, path, body| {
                microsoft_finish_route(s_ms_finish.clone(), basis, path, body)
            }),
        )
        .route(
            "/app/sources/api/email/microsoft/cancel",
            post(microsoft_cancel_route),
        )
        .route(
            "/app/sources/api/email/choice-preview",
            get(move |query| get_choice_preview(s_preview.clone(), query)),
        )
        .route(
            "/app/sources/api/email/connect",
            post(move |body| connect_email(s_connect.clone(), body)),
        )
        .route(
            "/app/sources/api/email/scan/resume",
            post(move || resume_scan(s_resume.clone())),
        )
        .route(
            "/app/sources/api/email/scan/cancel",
            post(move || cancel_scan(s_cancel.clone())),
        )
        .route(
            "/app/sources/api/email/attachment",
            post(move |body| select_attachment(s_attachment.clone(), body)),
        )
        .route(
            "/app/sources/api/email/choice",
            post(move |body| save_choice_route(s_choice.clone(), body)),
        )
        .route(
            "/app/sources/api/email/sync",
            post(move || trigger_sync(s_sync.clone())),
        )
        .route(
            "/app/sources/api/email/password",
            put(move |body| replace_password(s_password.clone(), body)),
        )
        .route(
            "/app/sources/api/email/runs/{id}/delete",
            get(move |path| run_delete_preview(s_run_preview.clone(), path)),
        )
        .route(
            "/app/sources/api/email/runs/{id}",
            delete(move |path, headers, body| {
                run_delete_execute(s_run_delete.clone(), path, headers, body)
            }),
        )
}

fn gmail_unavailable() -> Response {
    error_response(
        StatusCode::FORBIDDEN,
        "gmail_sign_in_unavailable",
        "sign in with Google is not offered",
    )
}

/// The connected Gmail mailbox's address a `switch` or `reconnect` must sign
/// back in to. `switch` replaces an app password, so it needs one.
fn expected_gmail_account(
    root: &Path,
    purpose: GmailSignInPurpose,
) -> Result<Option<String>, EmailError> {
    if purpose == GmailSignInPurpose::Connect {
        // Snapshot the mailbox before leaving for Google. Connect may choose
        // a different address, but must not replace a later connection.
        return Ok(store::read_credentials(root)?.map(|c| c.account));
    }
    let creds = store::read_credentials(root)?
        .filter(|creds| creds.provider.eq_ignore_ascii_case(PROVIDER_GMAIL))
        .ok_or(EmailError::NotConnected)?;
    if purpose == GmailSignInPurpose::Switch && !creds.auth_mode.is_password() {
        return Err(EmailError::InvalidInput(
            "this mailbox is not connected with an app password".into(),
        ));
    }
    if purpose == GmailSignInPurpose::Reconnect && !creds.auth_mode.is_gmail_api() {
        return Err(EmailError::Busy);
    }
    Ok(Some(creds.account))
}

fn gmail_owner(basis: AccessBasis) -> Option<Option<String>> {
    match basis {
        AccessBasis::Localhost => Some(None),
        AccessBasis::LinkedDevice { cid, .. } => Some(Some(cid.as_str().to_owned())),
        AccessBasis::PairingPeer { .. } => None,
    }
}

fn gmail_owner_required_response() -> Response {
    error_response(
        StatusCode::FORBIDDEN,
        "owner_required",
        "only the owner or a paired device may manage Google sign-in",
    )
}

fn gmail_owner_mismatch_response() -> Response {
    error_response(
        StatusCode::FORBIDDEN,
        "attempt_owner_mismatch",
        "Google sign-in belongs to another device",
    )
}

fn gmail_invalid_redirect_response() -> Response {
    error_response(
        StatusCode::BAD_REQUEST,
        "invalid_redirect_uri",
        "broker_redirect_uri must be http://127.0.0.1:<port>/callback",
    )
}

fn parse_gmail_broker_redirect_uri(map: &serde_json::Map<String, Value>) -> Option<Option<String>> {
    match map.get("broker_redirect_uri") {
        None | Some(Value::Null) => Some(None),
        Some(Value::String(raw)) => {
            gmail_sign_in::is_allowed_gmail_broker_redirect_uri(raw).then(|| Some(raw.clone()))
        }
        Some(_) => None,
    }
}

async fn gmail_start_route(
    svc: EmailService,
    locale: &str,
    Extension(basis): Extension<AccessBasis>,
    body: Bytes,
) -> Response {
    let Some(owner_id) = gmail_owner(basis) else {
        return gmail_owner_required_response();
    };
    if !svc.google.offered {
        return gmail_unavailable();
    }
    let Some(client) = svc.google.client.clone() else {
        return gmail_unavailable();
    };
    let JsonBody::Value(Value::Object(map)) = json_body(body) else {
        return error_response(
            StatusCode::BAD_REQUEST,
            "invalid_input",
            "expected a JSON body",
        );
    };
    let Some(purpose) = map
        .get("purpose")
        .and_then(Value::as_str)
        .and_then(GmailSignInPurpose::parse)
    else {
        return error_response(
            StatusCode::BAD_REQUEST,
            "invalid_input",
            "purpose must be connect, switch or reconnect",
        );
    };
    let Some(broker_redirect_uri) = parse_gmail_broker_redirect_uri(&map) else {
        return gmail_invalid_redirect_response();
    };
    let login_hint = match map
        .get("email")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|email| !email.is_empty())
        .map(store::normalize_email_address)
        .transpose()
    {
        Ok(hint) => hint,
        Err(err) => return map_email_error(&err),
    };
    if svc.is_busy() {
        return map_email_error(&EmailError::Busy);
    }
    let root = svc.root.clone();
    let begun = tokio::task::spawn_blocking(move || {
        let expected =
            expected_gmail_account(&root, purpose).map_err(GmailBeginError::StartFailed)?;
        match broker_redirect_uri.as_deref() {
            Some(uri) => gmail_sign_in::begin_brokered_for_owner(
                &client,
                purpose,
                expected.as_deref(),
                login_hint.as_deref(),
                uri,
                owner_id,
            ),
            None => gmail_sign_in::begin_for_owner(
                &client,
                purpose,
                expected.as_deref(),
                login_hint.as_deref(),
                owner_id,
            ),
        }
    })
    .await;
    let attempt = match begun {
        Ok(Ok(attempt)) => attempt,
        Ok(Err(GmailBeginError::InvalidRedirectUri)) => return gmail_invalid_redirect_response(),
        Ok(Err(GmailBeginError::Busy)) => {
            return error_response(
                StatusCode::CONFLICT,
                "busy",
                "another Google sign-in is already in progress",
            );
        }
        Ok(Err(GmailBeginError::StartFailed(
            err @ (EmailError::NotConnected | EmailError::InvalidInput(_)),
        ))) => {
            return map_email_error(&err);
        }
        Ok(Err(GmailBeginError::StartFailed(err))) => {
            log::warn!("sign in with Google could not start: {err}");
            return error_response(
                StatusCode::SERVICE_UNAVAILABLE,
                "gmail_sign_in_unavailable",
                "could not start sign in with Google",
            );
        }
        Err(_) => {
            return error_response(
                StatusCode::SERVICE_UNAVAILABLE,
                "gmail_sign_in_unavailable",
                "could not start sign in with Google",
            );
        }
    };

    if attempt.listener.is_some() {
        let bg_svc = svc;
        let bg_attempt = attempt.clone();
        let copy = CallbackCopy {
            success: text(locale, "journal.window.oauth.callback.success"),
            failure: text(locale, "journal.window.oauth.callback.failure"),
        };
        let handle = tokio::runtime::Handle::current();
        std::thread::spawn(move || {
            let _enter = handle.enter();
            match finish_gmail_attempt_and_verify(
                &bg_svc,
                &bg_attempt,
                None,
                OAUTH_LOOPBACK_TIMEOUT,
                &copy,
            ) {
                Ok(_) => gmail_sign_in::finish_signed_in(&bg_attempt),
                // A pasted callback address claimed the attempt and stopped
                // this wait: the paste owns the outcome.
                Err(failure)
                    if failure.outcome == GmailSignInOutcome::Cancelled
                        && bg_attempt.gate.is_claimed() => {}
                Err(failure) => gmail_sign_in::finish_and_clear_attempt(&bg_attempt, &failure),
            }
        });
    }

    json_response(json!({
        "attempt_id": attempt.attempt_id,
        "authorize_url": attempt.authorize_url,
        "expected_state": attempt.expected_state,
        "redirect_uri": attempt.redirect_uri,
    }))
}

/// Switch receipts waiting for their one snapshot, by journal.
static SWITCH_RECEIPTS: Mutex<BTreeSet<PathBuf>> = Mutex::new(BTreeSet::new());

fn record_switch_receipt(root: &Path) {
    SWITCH_RECEIPTS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .insert(root.to_path_buf());
}

fn take_switch_receipt(root: &Path) -> bool {
    SWITCH_RECEIPTS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .remove(root)
}

fn finish_gmail_attempt_and_verify(
    svc: &EmailService,
    attempt: &GmailSignInAttempt,
    callback_input: Option<&str>,
    timeout: Duration,
    copy: &CallbackCopy,
) -> Result<(bool, Value), GmailSignInFailure> {
    let client = svc
        .google
        .client
        .clone()
        .ok_or_else(|| GmailSignInFailure::new(GmailSignInOutcome::Storage))?;
    let granted = gmail_sign_in::receive_and_exchange(
        svc.google.http.as_ref(),
        &client,
        attempt,
        callback_input,
        timeout,
        copy,
        |account, refresh, access| {
            if let Ok(_lock) = store::hold_sync_lock(&svc.root) {
                gmail::withdraw_unused(
                    svc.google.http.as_ref(),
                    &CustodyGmailTokenStore::new(&svc.root),
                    account,
                    refresh,
                    access,
                );
            }
        },
    )?;
    install_gmail_sign_in(
        svc,
        attempt.purpose,
        attempt.expected_account.as_deref(),
        granted,
        Some(attempt),
    )
}

/// Verify without writing provisional credentials, then commit under the
/// mailbox lock. The previous reader can continue until the commit.
fn install_gmail_sign_in(
    svc: &EmailService,
    purpose: GmailSignInPurpose,
    original: Option<&str>,
    mut granted: GrantedGmailSignIn,
    attempt: Option<&GmailSignInAttempt>,
) -> Result<(bool, Value), GmailSignInFailure> {
    let storage =
        |err: EmailError| GmailSignInFailure::with_code(GmailSignInOutcome::Storage, err.code());
    let verify = |err: EmailError| {
        GmailSignInFailure::with_code(GmailSignInOutcome::VerifyFailed, err.code())
    };
    let http = svc.google.http.as_ref();
    let custody = CustodyGmailTokenStore::new(&svc.root);
    let checked = if purpose != GmailSignInPurpose::Connect
        && let Some(expected) = original
        && !expected.eq_ignore_ascii_case(&granted.account)
    {
        Err(GmailSignInFailure::account_mismatch(
            expected,
            &granted.account,
        ))
    } else {
        gmail::verify_mailbox(http, &granted.tokens).map_err(verify)
    };
    let lock = store::hold_sync_lock(&svc.root).map_err(storage)?;
    let (previous, unreadable) = match custody.load() {
        Ok(tokens) => (tokens, false),
        Err(EmailError::GmailSignInNeeded) => (None, true),
        Err(err) => return Err(storage(err)),
    };
    let same = previous
        .as_ref()
        .is_some_and(|old| old.account.eq_ignore_ascii_case(&granted.account));
    let mut installer = None;
    let result = (|| {
        let mut saved = false;
        let result = (|| {
            let mailbox = checked?;
            let current = expected_gmail_account(&svc.root, purpose).map_err(verify)?;
            if current.as_deref() != original {
                return Err(GmailSignInFailure::new(GmailSignInOutcome::Busy));
            }
            let meta = store::read_account(&svc.root).map_err(storage)?;
            let mut cfg = ImapConnectionConfig::gmail_api(&granted.account).map_err(storage)?;
            if let Some(meta) = meta.filter(|m| m.account.eq_ignore_ascii_case(&granted.account)) {
                cfg.sent_folder_override = meta.sent_folder_override;
                cfg.extra_owner_aliases = meta.extra_owner_aliases;
            }
            if same && granted.tokens.refresh_token.is_none() {
                granted.tokens.refresh_token =
                    previous.as_ref().and_then(|old| old.refresh_token.clone());
            }
            installer = attempt.map(gmail_sign_in::begin_install).transpose()?;
            custody.store(&granted.tokens).map_err(storage)?;
            let installed = Timestamp::now();
            let result = (svc.opener)(&cfg).and_then(|reader| {
                // Confirm custody is readable. Logout would write the old UID map.
                // Reopen after the switch with the committed mailbox's map.
                drop(reader);
                sync::connect_and_verify_config_locked(
                    &svc.root,
                    &cfg,
                    &[mailbox],
                    installed,
                    http,
                    || saved = true,
                )
            });
            if !saved {
                if let Some(old) = &previous {
                    custody.store(old).map_err(storage)?;
                } else {
                    custody.clear().map_err(storage)?;
                }
            }
            result.map_err(verify)?;
            Ok((cfg, installed))
        })();
        if !same && !unreadable {
            if saved {
                if let Some(old) = previous {
                    old.withdraw(http);
                }
            } else {
                granted.tokens.withdraw(http);
            }
        }
        drop(lock);
        let (cfg, installed) = result?;
        let source = (svc.opener)(&cfg).map_err(verify)?;
        let connection = MailboxConnection::installed(cfg, installed);
        if purpose == GmailSignInPurpose::Switch {
            record_switch_receipt(&svc.root);
        }
        let has_choice = store::read_choice(&svc.root).map_err(storage)?.is_some();
        let started = if has_choice {
            update_email_schedule(&svc.root, true).map_err(storage)?;
            spawn_background_sync_with_optional_source(svc, Some((source, connection)))
                .map_err(storage)?
        } else {
            spawn_background_scan_with_source(svc, source, connection).map_err(storage)?
        };
        let status = snapshot_value(svc).map_err(storage)?;
        Ok((started, status))
    })();
    if let Some(installer) = installer {
        match &result {
            Ok(_) => gmail_sign_in::finish_signed_in(&installer),
            Err(failure) => gmail_sign_in::finish_and_clear_attempt(&installer, failure),
        }
    }
    result
}

fn gmail_failure_response(failure: &GmailSignInFailure) -> Response {
    let status = match failure.outcome {
        GmailSignInOutcome::Expired | GmailSignInOutcome::Cancelled => StatusCode::GONE,
        GmailSignInOutcome::Busy | GmailSignInOutcome::AccountMismatch => StatusCode::CONFLICT,
        GmailSignInOutcome::Storage => StatusCode::INTERNAL_SERVER_ERROR,
        _ => StatusCode::BAD_REQUEST,
    };
    let mut body = json!({
        "error": "could not finish sign in with Google",
        "code": failure.code(),
        "reason": failure.outcome.as_str(),
    });
    if let Some(obj) = body.as_object_mut() {
        if let Some(expected) = &failure.expected {
            obj.insert("expected".to_owned(), json!(expected));
        }
        if let Some(actual) = &failure.actual {
            obj.insert("actual".to_owned(), json!(actual));
        }
    }
    (status, axum::Json(body)).into_response()
}

async fn gmail_status_route(
    svc: EmailService,
    Extension(basis): Extension<AccessBasis>,
    AxumPath(attempt_id): AxumPath<String>,
) -> Response {
    let Some(owner_id) = gmail_owner(basis) else {
        return gmail_owner_required_response();
    };
    let st = match gmail_sign_in::attempt_status_for_owner(&attempt_id, owner_id.as_deref()) {
        Ok(st) => st,
        Err(_) => return gmail_owner_mismatch_response(),
    };
    let mut payload = serde_json::to_value(&st).unwrap_or_else(|_| json!({}));
    if st.state == EmailOAuthAttemptState::SignedIn {
        let svc_clone = svc.clone();
        if let Ok(Ok(snap)) = tokio::task::spawn_blocking(move || snapshot_value(&svc_clone)).await
            && let Some(obj) = payload.as_object_mut()
        {
            obj.insert("status".to_owned(), snap);
        }
    }
    json_response(payload)
}

async fn gmail_finish_route(
    svc: EmailService,
    Extension(basis): Extension<AccessBasis>,
    AxumPath(attempt_id): AxumPath<String>,
    body: Bytes,
) -> Response {
    let Some(owner_id) = gmail_owner(basis) else {
        return gmail_owner_required_response();
    };
    let JsonBody::Value(Value::Object(map)) = json_body(body) else {
        return error_response(
            StatusCode::BAD_REQUEST,
            "callback_invalid",
            "invalid sign-in callback address",
        );
    };
    let Some(callback_url) = map
        .get("callback_url")
        .or_else(|| map.get("redirect_url"))
        .or_else(|| map.get("url"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
    else {
        return error_response(
            StatusCode::BAD_REQUEST,
            "callback_invalid",
            "missing sign-in callback address",
        );
    };
    let attempt =
        match gmail_sign_in::active_attempt_named_for_owner(&attempt_id, owner_id.as_deref()) {
            Ok(attempt) => attempt,
            Err(GmailAttemptLookupError::OwnerMismatch) => return gmail_owner_mismatch_response(),
            Err(GmailAttemptLookupError::Ended(outcome)) => {
                return gmail_failure_response(&GmailSignInFailure::new(outcome));
            }
        };
    let copy = CallbackCopy::english();
    let svc_bg = svc.clone();
    let attempt_bg = attempt.clone();
    match tokio::task::spawn_blocking(move || {
        finish_gmail_attempt_and_verify(
            &svc_bg,
            &attempt_bg,
            Some(&callback_url),
            OAUTH_PASTE_TIMEOUT,
            &copy,
        )
    })
    .await
    {
        Ok(Ok((started, status))) => {
            gmail_sign_in::finish_signed_in(&attempt);
            // Release the loopback wait; the attempt already ended signed in.
            attempt.gate.cancel();
            json_response(json!({
                "success": true,
                "scan_started": started,
                "status": status,
            }))
        }
        Ok(Err(failure)) => {
            // A pasted address for another attempt never consumed this one:
            // the owner can paste the right address without starting over.
            let keep_active = failure.outcome == GmailSignInOutcome::CallbackInvalid
                && !attempt.gate.is_claimed()
                && !attempt
                    .gate
                    .cancel_flag()
                    .load(std::sync::atomic::Ordering::Acquire);
            if !keep_active {
                gmail_sign_in::finish_and_clear_attempt(&attempt, &failure);
                attempt.gate.cancel();
            }
            gmail_failure_response(&failure)
        }
        Err(_) => error_response(
            StatusCode::INTERNAL_SERVER_ERROR,
            "storage",
            "failed to finish sign in with Google",
        ),
    }
}

fn cancel_target(body: Bytes) -> Result<Option<String>, EmailError> {
    match json_body(body) {
        JsonBody::Missing => Ok(None),
        JsonBody::Value(Value::Object(map)) if !map.contains_key("attempt_id") => Ok(None),
        JsonBody::Value(Value::Object(map)) => map
            .get("attempt_id")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| Some(s.to_owned()))
            .ok_or_else(|| EmailError::InvalidInput("invalid attempt_id".into())),
        _ => Err(EmailError::InvalidInput("expected a JSON body".into())),
    }
}

async fn gmail_cancel_route(Extension(basis): Extension<AccessBasis>, body: Bytes) -> Response {
    let Some(owner_id) = gmail_owner(basis) else {
        return gmail_owner_required_response();
    };
    let attempt_id = match cancel_target(body) {
        Ok(id) => id,
        Err(err) => return map_email_error(&err),
    };
    match gmail_sign_in::cancel_active_attempt_for_owner(owner_id.as_deref(), attempt_id.as_deref())
    {
        Err(_) => gmail_owner_mismatch_response(),
        Ok(false) => map_email_error(&EmailError::Busy),
        Ok(true) => json_response(json!({ "success": true })),
    }
}

fn microsoft_error_response(
    status: StatusCode,
    reason_code: MicrosoftSignInReason,
    message: &str,
    extra: Option<serde_json::Map<String, Value>>,
) -> Response {
    let code = reason_code.as_str();
    let mut obj = serde_json::Map::new();
    obj.insert("reason_code".to_owned(), json!(code));
    obj.insert("code".to_owned(), json!(code));
    obj.insert("error".to_owned(), json!(message));
    if let Some(extra) = extra {
        for (k, v) in extra {
            obj.insert(k, v);
        }
    }
    (status, axum::Json(Value::Object(obj))).into_response()
}

fn microsoft_failure_response(failure: &MicrosoftSignInFailure) -> Response {
    let status = match failure.reason_code {
        MicrosoftSignInReason::MicrosoftSignInUnavailable
        | MicrosoftSignInReason::OwnerRequired
        | MicrosoftSignInReason::AttemptOwnerMismatch => StatusCode::FORBIDDEN,
        MicrosoftSignInReason::Busy
        | MicrosoftSignInReason::MailboxSwitchConfirmationRequired
        | MicrosoftSignInReason::AccountMismatch => StatusCode::CONFLICT,
        MicrosoftSignInReason::NoMailbox => StatusCode::UNPROCESSABLE_ENTITY,
        MicrosoftSignInReason::Expired => StatusCode::GONE,
        MicrosoftSignInReason::Network => StatusCode::SERVICE_UNAVAILABLE,
        MicrosoftSignInReason::ExchangeFailed => StatusCode::BAD_GATEWAY,
        MicrosoftSignInReason::ScopeMismatch
        | MicrosoftSignInReason::AccessDenied
        | MicrosoftSignInReason::CallbackInvalid
        | MicrosoftSignInReason::InvalidRedirectUri => StatusCode::BAD_REQUEST,
    };
    let mut extra = serde_json::Map::new();
    if let Some(expected) = &failure.expected_account {
        extra.insert("expected_account".to_owned(), json!(expected));
    }
    if let Some(actual) = &failure.actual_account {
        extra.insert("actual_account".to_owned(), json!(actual));
    }
    if failure.keep_active {
        extra.insert("keep_active".to_owned(), json!(true));
    }
    microsoft_error_response(status, failure.reason_code, &failure.error, Some(extra))
}

fn microsoft_switch_required_response(root: &Path) -> Result<Option<Response>, EmailError> {
    let Some(creds) = store::read_credentials(root)? else {
        return Ok(None);
    };
    let meta = store::read_account(root)?;
    let mut extra = serde_json::Map::new();
    extra.insert("current_provider".to_owned(), json!(creds.provider));
    extra.insert("current_account".to_owned(), json!(creds.account));
    extra.insert(
        "current_auth_mode".to_owned(),
        json!(creds.auth_mode.as_str()),
    );
    if let Some(m) = meta {
        extra.insert("current_provider".to_owned(), json!(m.provider));
        extra.insert("current_account".to_owned(), json!(m.account));
    }
    Ok(Some(microsoft_error_response(
        StatusCode::CONFLICT,
        MicrosoftSignInReason::MailboxSwitchConfirmationRequired,
        "another mailbox is connected; confirm switching mailboxes before continuing",
        Some(extra),
    )))
}

async fn microsoft_start_route(
    svc: EmailService,
    locale: &str,
    Extension(basis): Extension<AccessBasis>,
    body: Bytes,
) -> Response {
    let Some(owner_id) = gmail_owner(basis) else {
        return microsoft_error_response(
            StatusCode::FORBIDDEN,
            MicrosoftSignInReason::OwnerRequired,
            "only the owner or a paired device may manage Microsoft sign-in",
            None,
        );
    };
    if !svc.microsoft.offered {
        return microsoft_error_response(
            StatusCode::FORBIDDEN,
            MicrosoftSignInReason::MicrosoftSignInUnavailable,
            "sign in with Microsoft is not offered",
            None,
        );
    }
    let Some(client) = svc.microsoft.client.clone() else {
        return microsoft_error_response(
            StatusCode::FORBIDDEN,
            MicrosoftSignInReason::MicrosoftSignInUnavailable,
            "sign in with Microsoft is not offered",
            None,
        );
    };
    let JsonBody::Value(Value::Object(map)) = json_body(body) else {
        return microsoft_error_response(
            StatusCode::BAD_REQUEST,
            MicrosoftSignInReason::ExchangeFailed,
            "expected a JSON body",
            None,
        );
    };
    let Some(purpose) = map
        .get("purpose")
        .and_then(Value::as_str)
        .map(MicrosoftSignInPurpose::parse)
        .unwrap_or(Some(MicrosoftSignInPurpose::Connect))
    else {
        return microsoft_error_response(
            StatusCode::BAD_REQUEST,
            MicrosoftSignInReason::ExchangeFailed,
            "purpose must be connect or reconnect",
            None,
        );
    };
    let Some(mode) = map
        .get("mode")
        .and_then(Value::as_str)
        .map(MicrosoftSignInMode::parse)
        .unwrap_or(Some(MicrosoftSignInMode::Browser))
    else {
        return microsoft_error_response(
            StatusCode::BAD_REQUEST,
            MicrosoftSignInReason::ExchangeFailed,
            "mode must be browser or device_code",
            None,
        );
    };
    let replace_existing = map
        .get("replace_existing")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let prompt_select_account = map
        .get("prompt_select_account")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let login_hint = map
        .get("login_hint")
        .or_else(|| map.get("email"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let broker_redirect_uri = match map.get("broker_redirect_uri") {
        None | Some(Value::Null) => None,
        Some(Value::String(raw)) => {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                None
            } else if microsoft_sign_in::is_allowed_microsoft_broker_redirect_uri(trimmed) {
                Some(trimmed.to_owned())
            } else {
                return microsoft_error_response(
                    StatusCode::BAD_REQUEST,
                    MicrosoftSignInReason::InvalidRedirectUri,
                    "broker_redirect_uri is outside allowed loopback or custom-scheme shapes",
                    None,
                );
            }
        }
        Some(_) => {
            return microsoft_error_response(
                StatusCode::BAD_REQUEST,
                MicrosoftSignInReason::InvalidRedirectUri,
                "broker_redirect_uri must be a string or null",
                None,
            );
        }
    };

    if svc.is_busy() {
        return microsoft_error_response(
            StatusCode::CONFLICT,
            MicrosoftSignInReason::Busy,
            "another email scan or sync is already running",
            None,
        );
    }

    let root = svc.root.clone();
    let http = Arc::clone(&svc.microsoft.http);
    let prep = tokio::task::spawn_blocking(move || -> Result<_, Box<Response>> {
        if purpose == MicrosoftSignInPurpose::Connect
            && !replace_existing
            && let Some(resp) = microsoft_switch_required_response(&root).map_err(|e| {
                Box::new(microsoft_error_response(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    MicrosoftSignInReason::ExchangeFailed,
                    &e.to_string(),
                    None,
                ))
            })?
        {
            return Err(Box::new(resp));
        }
        let (expected_subject, expected_account) = if purpose == MicrosoftSignInPurpose::Reconnect {
            let creds = store::read_credentials(&root)
                .map_err(|e| {
                    Box::new(microsoft_error_response(
                        StatusCode::INTERNAL_SERVER_ERROR,
                        MicrosoftSignInReason::ExchangeFailed,
                        &e.to_string(),
                        None,
                    ))
                })?
                .filter(|c| {
                    c.provider.eq_ignore_ascii_case(PROVIDER_MICROSOFT)
                        || c.auth_mode.is_microsoft_graph()
                });
            let meta = store::read_account(&root).map_err(|e| {
                Box::new(microsoft_error_response(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    MicrosoftSignInReason::ExchangeFailed,
                    &e.to_string(),
                    None,
                ))
            })?;
            let Some(creds) = creds else {
                return Err(Box::new(microsoft_error_response(
                    StatusCode::BAD_REQUEST,
                    MicrosoftSignInReason::ExchangeFailed,
                    "no Microsoft mailbox is connected to reconnect",
                    None,
                )));
            };
            let subject = creds
                .account_subject
                .clone()
                .or_else(|| meta.as_ref().and_then(|m| m.account_subject.clone()));
            let Some(subject) = subject.filter(|s| !s.is_empty()) else {
                return Err(Box::new(microsoft_error_response(
                    StatusCode::BAD_REQUEST,
                    MicrosoftSignInReason::ExchangeFailed,
                    "connected Microsoft mailbox is missing its immutable account subject",
                    None,
                )));
            };
            let account = meta.map_or(creds.account, |m| m.account);
            (Some(subject), Some(account))
        } else {
            (None, None)
        };

        let attempt = match mode {
            MicrosoftSignInMode::Browser => microsoft_sign_in::begin_browser_attempt(
                &client,
                purpose,
                replace_existing,
                expected_subject,
                expected_account,
                login_hint.as_deref(),
                prompt_select_account,
                broker_redirect_uri.as_deref(),
                owner_id.as_deref(),
            ),
            MicrosoftSignInMode::DeviceCode => microsoft_sign_in::begin_device_code_attempt(
                http.as_ref(),
                &client,
                purpose,
                replace_existing,
                expected_subject,
                expected_account,
                owner_id.as_deref(),
            ),
        };
        attempt.map_err(|err| {
            Box::new(match err {
                MicrosoftBeginError::InvalidRedirectUri => microsoft_error_response(
                    StatusCode::BAD_REQUEST,
                    MicrosoftSignInReason::InvalidRedirectUri,
                    &err.to_string(),
                    None,
                ),
                MicrosoftBeginError::Busy => microsoft_error_response(
                    StatusCode::CONFLICT,
                    MicrosoftSignInReason::Busy,
                    &err.to_string(),
                    None,
                ),
                MicrosoftBeginError::Network(msg) => microsoft_error_response(
                    StatusCode::SERVICE_UNAVAILABLE,
                    MicrosoftSignInReason::Network,
                    &msg,
                    None,
                ),
                MicrosoftBeginError::ExchangeFailed(msg) => microsoft_error_response(
                    StatusCode::BAD_GATEWAY,
                    MicrosoftSignInReason::ExchangeFailed,
                    &msg,
                    None,
                ),
                MicrosoftBeginError::StartFailed(e) => microsoft_error_response(
                    StatusCode::SERVICE_UNAVAILABLE,
                    MicrosoftSignInReason::ExchangeFailed,
                    &e.to_string(),
                    None,
                ),
            })
        })
    })
    .await;

    let attempt = match prep {
        Ok(Ok(attempt)) => attempt,
        Ok(Err(resp)) => return *resp,
        Err(_) => {
            return microsoft_error_response(
                StatusCode::SERVICE_UNAVAILABLE,
                MicrosoftSignInReason::ExchangeFailed,
                "could not start sign in with Microsoft",
                None,
            );
        }
    };

    match attempt.mode {
        MicrosoftSignInMode::Browser => {
            if attempt.listener.is_some() {
                let bg_svc = svc;
                let bg_attempt = attempt.clone();
                let copy = CallbackCopy {
                    success: text(locale, "journal.window.oauth.callback.success"),
                    failure: text(locale, "journal.window.oauth.callback.failure"),
                };
                let handle = tokio::runtime::Handle::current();
                std::thread::spawn(move || {
                    let _enter = handle.enter();
                    match finish_microsoft_browser_and_commit(
                        &bg_svc,
                        &bg_attempt,
                        None,
                        Duration::from_secs(bg_attempt.expires_in_secs),
                        &copy,
                    ) {
                        Ok(_) => microsoft_sign_in::finish_completed(&bg_attempt),
                        Err(BrowserReceiveError::ClaimLost) => {}
                        Err(BrowserReceiveError::Cancelled) => {
                            microsoft_sign_in::finish_cancelled(&bg_attempt);
                        }
                        Err(BrowserReceiveError::Failed(failure)) => {
                            microsoft_sign_in::finish_failed(&bg_attempt, &failure);
                        }
                    }
                });
            }
            json_response(json!({
                "attempt_id": attempt.attempt_id,
                "mode": "browser",
                "authorize_url": attempt.authorize_url,
                "expected_state": attempt.expected_state,
                "redirect_uri": attempt.redirect_uri,
                "brokered": attempt.listener.is_none(),
                "expires_in": attempt.expires_in_secs,
            }))
        }
        MicrosoftSignInMode::DeviceCode => {
            let auth = attempt
                .device_auth
                .clone()
                .expect("device_code attempt holds DeviceAuthorization");
            let bg_svc = svc;
            let bg_attempt = attempt.clone();
            let handle = tokio::runtime::Handle::current();
            std::thread::spawn(move || {
                let _enter = handle.enter();
                let Some(client) = bg_svc.microsoft.client.clone() else {
                    microsoft_sign_in::finish_failed(
                        &bg_attempt,
                        &MicrosoftSignInFailure::new(
                            MicrosoftSignInReason::MicrosoftSignInUnavailable,
                            "sign in with Microsoft is not offered",
                        ),
                    );
                    return;
                };
                match microsoft_sign_in::poll_device_code_and_exchange(
                    bg_svc.microsoft.http.as_ref(),
                    bg_svc.microsoft.jwks_cache.as_ref(),
                    &client,
                    &bg_attempt,
                    bg_svc.microsoft.clock.as_ref(),
                ) {
                    Ok(granted) => match keep_microsoft_sign_in(&bg_svc, &bg_attempt, granted) {
                        Ok(_) => microsoft_sign_in::finish_completed(&bg_attempt),
                        Err(CommitMicrosoftError::Cancelled) => {
                            microsoft_sign_in::finish_cancelled(&bg_attempt);
                        }
                        Err(CommitMicrosoftError::Failed(failure)) => {
                            microsoft_sign_in::finish_failed(&bg_attempt, &failure);
                        }
                    },
                    Err(DevicePollTerminal::Cancelled) => {
                        microsoft_sign_in::finish_cancelled(&bg_attempt);
                    }
                    Err(DevicePollTerminal::Failed(failure)) => {
                        microsoft_sign_in::finish_failed(&bg_attempt, &failure);
                    }
                }
            });
            json_response(json!({
                "attempt_id": attempt.attempt_id,
                "mode": "device_code",
                "user_code": auth.user_code,
                "verification_uri": auth.verification_uri,
                "verification_uri_complete": auth.verification_uri_complete,
                "expires_in": auth.expires_in,
                "interval": auth.interval,
            }))
        }
    }
}

enum CommitMicrosoftError {
    Cancelled,
    Failed(MicrosoftSignInFailure),
}

impl From<MicrosoftSignInFailure> for CommitMicrosoftError {
    fn from(failure: MicrosoftSignInFailure) -> Self {
        Self::Failed(failure)
    }
}

fn finish_microsoft_browser_and_commit(
    svc: &EmailService,
    attempt: &MicrosoftSignInAttempt,
    callback_input: Option<&str>,
    timeout: Duration,
    copy: &CallbackCopy,
) -> Result<Value, BrowserReceiveError> {
    let client = svc.microsoft.client.clone().ok_or_else(|| {
        BrowserReceiveError::Failed(MicrosoftSignInFailure::new(
            MicrosoftSignInReason::MicrosoftSignInUnavailable,
            "sign in with Microsoft is not offered",
        ))
    })?;
    microsoft_sign_in::receive_and_exchange_browser(
        svc.microsoft.http.as_ref(),
        svc.microsoft.jwks_cache.as_ref(),
        &client,
        attempt,
        callback_input,
        timeout,
        copy,
        |granted| {
            keep_microsoft_sign_in(svc, attempt, granted).map_err(|err| match err {
                CommitMicrosoftError::Cancelled => BrowserReceiveError::Cancelled,
                CommitMicrosoftError::Failed(f) => BrowserReceiveError::Failed(f),
            })
        },
    )
}

/// Atomically commit a verified Microsoft sign-in under `sync.lock`, rolling back
/// custody cleanly on any failure without disturbing an existing mailbox's `.renewal`
/// sidecar or leaking Account B's live tokens into an unopenable Account A journal.
fn keep_microsoft_sign_in(
    svc: &EmailService,
    attempt: &MicrosoftSignInAttempt,
    granted: GrantedMicrosoftSignIn,
) -> Result<Value, CommitMicrosoftError> {
    if attempt.wake.is_signalled() {
        return Err(CommitMicrosoftError::Cancelled);
    }
    if svc.is_busy() {
        return Err(MicrosoftSignInFailure::new(
            MicrosoftSignInReason::Busy,
            "another email scan or sync is already running",
        )
        .into());
    }

    let _sync_lock = store::try_hold_sync_lock(&svc.root).map_err(|err| match err {
        EmailError::Busy => MicrosoftSignInFailure::new(
            MicrosoftSignInReason::Busy,
            "another email scan or sync is already running",
        ),
        other => {
            MicrosoftSignInFailure::new(MicrosoftSignInReason::ExchangeFailed, other.to_string())
        }
    })?;

    let live_creds = store::read_credentials(&svc.root).map_err(|e| {
        MicrosoftSignInFailure::new(MicrosoftSignInReason::ExchangeFailed, e.to_string())
    })?;
    let live_meta = store::read_account(&svc.root).map_err(|e| {
        MicrosoftSignInFailure::new(MicrosoftSignInReason::ExchangeFailed, e.to_string())
    })?;

    // Step 5(a): Re-check live mailbox state under sync.lock (closes TOCTOU).
    match attempt.purpose {
        MicrosoftSignInPurpose::Reconnect => {
            let Some(ref creds) = live_creds else {
                return Err(MicrosoftSignInFailure::new(
                    MicrosoftSignInReason::ExchangeFailed,
                    "connected Microsoft mailbox was disconnected during sign-in",
                )
                .into());
            };
            if !creds.provider.eq_ignore_ascii_case(PROVIDER_MICROSOFT)
                && !creds.auth_mode.is_microsoft_graph()
            {
                return Err(MicrosoftSignInFailure::new(
                    MicrosoftSignInReason::ExchangeFailed,
                    "connected mailbox changed to another provider during sign-in",
                )
                .into());
            }
            let live_sub = creds.account_subject.as_deref().or_else(|| {
                live_meta
                    .as_ref()
                    .and_then(|m| m.account_subject.as_deref())
            });
            if live_sub != Some(granted.subject.as_str()) {
                let expected = live_meta
                    .as_ref()
                    .map_or(creds.account.as_str(), |m| m.account.as_str());
                return Err(
                    MicrosoftSignInFailure::account_mismatch(expected, &granted.account).into(),
                );
            }
        }
        MicrosoftSignInPurpose::Connect => {
            if let Some(ref creds) = live_creds {
                let same_ms = (creds.provider.eq_ignore_ascii_case(PROVIDER_MICROSOFT)
                    || creds.auth_mode.is_microsoft_graph())
                    && creds.account_subject.as_deref().or_else(|| {
                        live_meta
                            .as_ref()
                            .and_then(|m| m.account_subject.as_deref())
                    }) == Some(granted.subject.as_str());
                if !same_ms && !attempt.replace_existing {
                    return Err(MicrosoftSignInFailure::new(
                        MicrosoftSignInReason::MailboxSwitchConfirmationRequired,
                        "another mailbox is connected; confirm switching mailboxes before continuing",
                    )
                    .into());
                }
            }
        }
    }

    // Step 5(b): Snapshot previous custody state preserving full `Loaded` enum.
    let prev_loaded = match custody::load(&svc.root, MICROSOFT_SIGN_IN_REL) {
        Ok(Loaded::Unavailable) => {
            return Err(MicrosoftSignInFailure::new(
                MicrosoftSignInReason::ExchangeFailed,
                "sign-in key store is temporarily unavailable",
            )
            .into());
        }
        Ok(loaded) => loaded,
        Err(err) => {
            return Err(MicrosoftSignInFailure::new(
                MicrosoftSignInReason::ExchangeFailed,
                err.to_string(),
            )
            .into());
        }
    };

    if !microsoft_sign_in::begin_install(attempt) {
        return Err(CommitMicrosoftError::Cancelled);
    }

    // Step 5(c): Store new tokens in custody WITHOUT deleting `.renewal` yet.
    CustodyMicrosoftTokenStore::new(&svc.root)
        .store(&granted.tokens)
        .map_err(|e| {
            MicrosoftSignInFailure::new(MicrosoftSignInReason::ExchangeFailed, e.to_string())
        })?;

    let mut cfg = ImapConnectionConfig::microsoft_graph(&granted.account, &granted.subject)
        .map_err(|e| {
            rollback_microsoft_custody(&svc.root, &prev_loaded);
            MicrosoftSignInFailure::new(MicrosoftSignInReason::ExchangeFailed, e.to_string())
        })?;
    if let Some(meta) = live_meta
        .as_ref()
        .filter(|m| m.account_subject.as_deref() == Some(granted.subject.as_str()))
    {
        cfg.sent_folder_override = meta.sent_folder_override.clone();
        cfg.extra_owner_aliases = meta.extra_owner_aliases.clone();
    }

    // Step 5(d): Commit config/metadata/cache cleanup while holding sync.lock.
    // Once credentials are written (`saved = true`), later metadata errors must
    // not put the previous grant back under the newly saved mailbox address.
    let mut saved = false;
    #[cfg(test)]
    let commit_res = if svc.microsoft.fail_commit_once.swap(false, Ordering::SeqCst) {
        Err(EmailError::Storage("injected commit failure".into()))
    } else {
        sync::connect_and_verify_config_locked(
            &svc.root,
            &cfg,
            &granted.mailboxes,
            Timestamp::now(),
            svc.google.http.as_ref(),
            || saved = true,
        )
    };
    #[cfg(not(test))]
    let commit_res = sync::connect_and_verify_config_locked(
        &svc.root,
        &cfg,
        &granted.mailboxes,
        Timestamp::now(),
        svc.google.http.as_ref(),
        || saved = true,
    );

    if let Err(err) = commit_res {
        // Step 5(f): Roll back custody cleanly based on full `prev_loaded` only
        // if credentials were not already moved to the new mailbox.
        if !saved {
            rollback_microsoft_custody(&svc.root, &prev_loaded);
        } else {
            let _ = custody::remove(&svc.root, MICROSOFT_SIGN_IN_RENEWAL_REL);
        }
        let reason = match err {
            EmailError::Busy => MicrosoftSignInReason::Busy,
            EmailError::Unreachable(_) => MicrosoftSignInReason::Network,
            _ => MicrosoftSignInReason::ExchangeFailed,
        };
        return Err(MicrosoftSignInFailure::new(reason, err.to_string()).into());
    }

    // Step 5(e): Clear any stale `.renewal` sidecar only AFTER step 5(d) succeeded.
    let _ = custody::remove(&svc.root, MICROSOFT_SIGN_IN_RENEWAL_REL);
    start_installed_mailbox(svc);
    drop(_sync_lock);
    Ok(installed_snapshot(svc))
}

// Called under the installation sync lock. A schedule failure leaves the
// verified sign-in in place and offers the existing storage retry.
fn start_installed_mailbox(svc: &EmailService) -> bool {
    let result = match store::read_choice(&svc.root) {
        Ok(Some(_)) => {
            if let Err(err) = update_email_schedule(&svc.root, true) {
                log::warn!("could not enable email sync schedule after sign-in: {err}");
                if let Err(write) = sync::record_sync_failure(&svc.root, &err) {
                    log::warn!("could not save email sync failure: {write}");
                }
                return false;
            }
            spawn_background_sync_with_optional_source(svc, None)
        }
        Ok(None) => spawn_background_scan(svc),
        Err(err) => Err(err),
    };
    result.unwrap_or_else(|err| {
        log::warn!("could not start email after sign-in: {err}");
        false
    })
}

fn installed_snapshot(svc: &EmailService) -> Value {
    snapshot_value(svc).unwrap_or_else(|err| {
        log::warn!("could not read email status after sign-in: {err}");
        Value::Null
    })
}

fn rollback_microsoft_custody(root: &Path, prev_loaded: &Loaded) {
    match prev_loaded {
        Loaded::Present(prev_bytes) => {
            if let Err(err) = custody::store(root, MICROSOFT_SIGN_IN_REL, prev_bytes) {
                log::warn!("could not restore previous Microsoft sign-in after rollback: {err}");
            }
        }
        Loaded::Absent | Loaded::Unopenable => {
            // Remove newly written Account B tokens so Account A never holds Account B's live
            // sign-in (returning an unopenable Account A journal to `MicrosoftSignInNeeded`).
            if let Err(err) = custody::remove(root, MICROSOFT_SIGN_IN_REL) {
                log::warn!("could not remove unverified Microsoft sign-in after rollback: {err}");
            }
        }
        Loaded::Unavailable => {}
    }
}

async fn microsoft_status_route(
    svc: EmailService,
    Extension(basis): Extension<AccessBasis>,
    AxumPath(attempt_id): AxumPath<String>,
) -> Response {
    let Some(owner_id) = gmail_owner(basis) else {
        return microsoft_error_response(
            StatusCode::FORBIDDEN,
            MicrosoftSignInReason::OwnerRequired,
            "only the owner or a paired device may inspect Microsoft sign-in",
            None,
        );
    };
    let st = match microsoft_sign_in::attempt_status_for_owner(&attempt_id, owner_id.as_deref()) {
        Ok(st) => st,
        Err(_) => {
            return microsoft_error_response(
                StatusCode::FORBIDDEN,
                MicrosoftSignInReason::AttemptOwnerMismatch,
                "Microsoft sign-in belongs to another device",
                None,
            );
        }
    };
    let mut payload = serde_json::to_value(&st).unwrap_or_else(|_| json!({}));
    if st.state == MicrosoftAttemptState::Completed {
        let svc_clone = svc.clone();
        if let Ok(Ok(snap)) = tokio::task::spawn_blocking(move || snapshot_value(&svc_clone)).await
            && let Some(obj) = payload.as_object_mut()
        {
            obj.insert("snapshot".to_owned(), snap);
        }
    }
    json_response(payload)
}

async fn microsoft_finish_route(
    svc: EmailService,
    Extension(basis): Extension<AccessBasis>,
    AxumPath(attempt_id): AxumPath<String>,
    body: Bytes,
) -> Response {
    let Some(owner_id) = gmail_owner(basis) else {
        return microsoft_error_response(
            StatusCode::FORBIDDEN,
            MicrosoftSignInReason::OwnerRequired,
            "only the owner or a paired device may finish Microsoft sign-in",
            None,
        );
    };
    let JsonBody::Value(Value::Object(map)) = json_body(body) else {
        return microsoft_failure_response(&MicrosoftSignInFailure::callback_invalid_keep_active(
            "invalid sign-in callback address",
        ));
    };
    let Some(callback_url) = map
        .get("callback_url")
        .or_else(|| map.get("redirect_url"))
        .or_else(|| map.get("url"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
    else {
        return microsoft_failure_response(&MicrosoftSignInFailure::callback_invalid_keep_active(
            "missing sign-in callback address",
        ));
    };

    let attempt =
        match microsoft_sign_in::active_attempt_named_for_owner(&attempt_id, owner_id.as_deref()) {
            Ok(attempt) => attempt,
            Err(MicrosoftAttemptLookupError::OwnerMismatch) => {
                return microsoft_error_response(
                    StatusCode::FORBIDDEN,
                    MicrosoftSignInReason::AttemptOwnerMismatch,
                    "Microsoft sign-in belongs to another device",
                    None,
                );
            }
            Err(MicrosoftAttemptLookupError::Ended(MicrosoftAttemptState::Completed, _)) => {
                let svc_clone = svc.clone();
                let snap = tokio::task::spawn_blocking(move || snapshot_value(&svc_clone))
                    .await
                    .ok()
                    .and_then(Result::ok)
                    .unwrap_or(Value::Null);
                return json_response(json!({
                    "state": "completed",
                    "snapshot": snap,
                }));
            }
            Err(MicrosoftAttemptLookupError::Ended(_, Some(failure))) => {
                return microsoft_failure_response(&failure);
            }
            Err(MicrosoftAttemptLookupError::Ended(_, None)) => {
                return microsoft_failure_response(&MicrosoftSignInFailure::new(
                    MicrosoftSignInReason::Expired,
                    "Microsoft sign-in attempt has ended",
                ));
            }
        };

    if attempt.mode != MicrosoftSignInMode::Browser {
        return microsoft_failure_response(&MicrosoftSignInFailure::callback_invalid_keep_active(
            "short-code sign-in completes automatically without a callback address",
        ));
    }

    let copy = CallbackCopy::english();
    let svc_bg = svc.clone();
    let attempt_bg = attempt.clone();
    match tokio::task::spawn_blocking(move || {
        let result = finish_microsoft_browser_and_commit(
            &svc_bg,
            &attempt_bg,
            Some(&callback_url),
            OAUTH_PASTE_TIMEOUT,
            &copy,
        );
        match &result {
            Ok(_) => microsoft_sign_in::finish_completed(&attempt_bg),
            Err(BrowserReceiveError::Cancelled) => microsoft_sign_in::finish_cancelled(&attempt_bg),
            Err(BrowserReceiveError::Failed(f)) if !f.keep_active => {
                microsoft_sign_in::finish_failed(&attempt_bg, f)
            }
            _ => {}
        }
        result
    })
    .await
    {
        Ok(Ok(snapshot)) => json_response(json!({
            "state": "completed",
            "snapshot": snapshot,
        })),
        Ok(Err(BrowserReceiveError::ClaimLost)) => {
            // Do NOT overwrite FINISHED_ATTEMPTS or clear ACTIVE_ATTEMPT: the winning
            // handler owns the attempt outcome.
            microsoft_failure_response(&MicrosoftSignInFailure::new(
                MicrosoftSignInReason::Busy,
                "Microsoft sign-in was already claimed",
            ))
        }
        Ok(Err(BrowserReceiveError::Cancelled)) => {
            microsoft_failure_response(&MicrosoftSignInFailure::new(
                MicrosoftSignInReason::Expired,
                "Microsoft sign-in was cancelled",
            ))
        }
        Ok(Err(BrowserReceiveError::Failed(failure))) => {
            if failure.keep_active {
                // Never poison FINISHED_ATTEMPTS or signal `attempt.wake` on a non-terminal
                // paste rejection (even if another handler has already claimed the attempt).
                if attempt.gate.is_claimed() {
                    return microsoft_failure_response(&MicrosoftSignInFailure::new(
                        MicrosoftSignInReason::Busy,
                        "Microsoft sign-in was already claimed",
                    ));
                }
                return microsoft_failure_response(&failure);
            }
            microsoft_failure_response(&failure)
        }
        Err(_) => microsoft_error_response(
            StatusCode::INTERNAL_SERVER_ERROR,
            MicrosoftSignInReason::ExchangeFailed,
            "failed to finish sign in with Microsoft",
            None,
        ),
    }
}

async fn microsoft_cancel_route(Extension(basis): Extension<AccessBasis>, body: Bytes) -> Response {
    let Some(owner_id) = gmail_owner(basis) else {
        return microsoft_error_response(
            StatusCode::FORBIDDEN,
            MicrosoftSignInReason::OwnerRequired,
            "only the owner or a paired device may cancel Microsoft sign-in",
            None,
        );
    };
    let attempt_id = match cancel_target(body) {
        Ok(id) => id,
        Err(err) => return map_email_error(&err),
    };
    match microsoft_sign_in::cancel_attempt_for_owner(owner_id.as_deref(), attempt_id.as_deref()) {
        Err(_) => microsoft_error_response(
            StatusCode::FORBIDDEN,
            MicrosoftSignInReason::AttemptOwnerMismatch,
            "Microsoft sign-in belongs to another device",
            None,
        ),
        Ok(true) => json_response(json!({ "state": "cancelled" })),
        Ok(false) => map_email_error(&EmailError::Busy),
    }
}

fn error_response(status: StatusCode, code: &str, message: &str) -> Response {
    (
        status,
        axum::Json(json!({
            "error": message,
            "code": code,
        })),
    )
        .into_response()
}

fn map_email_error(err: &EmailError) -> Response {
    if let EmailError::TlsUntrustedCert { fingerprint, .. } = err {
        return (
            StatusCode::BAD_REQUEST,
            axum::Json(json!({
                "error": err.to_string(),
                "code": err.code(),
                "fingerprint": fingerprint,
                "loopback": true,
            })),
        )
            .into_response();
    }
    let status = match err {
        EmailError::AuthFailed
        | EmailError::AppPasswordRequired
        | EmailError::WebLoginRequired
        | EmailError::PasswordExpired
        | EmailError::OAuthRequired
        | EmailError::GmailSignInStopped
        | EmailError::GmailSignInNeeded
        | EmailError::MicrosoftSignInStopped
        | EmailError::MicrosoftSignInNeeded
        | EmailError::MailSignInNeeded
        | EmailError::AllMailHidden
        | EmailError::ImapDisabled
        | EmailError::TlsFailed(_)
        | EmailError::TlsUntrustedCert { .. }
        | EmailError::InvalidInput(_)
        | EmailError::NotConnected => StatusCode::BAD_REQUEST,
        EmailError::MicrosoftNoMailbox => StatusCode::UNPROCESSABLE_ENTITY,
        EmailError::Busy | EmailError::SignInHeldByJournal => StatusCode::CONFLICT,
        EmailError::SignInStoreUnavailable => StatusCode::SERVICE_UNAVAILABLE,
        EmailError::RateLimited(_) => StatusCode::TOO_MANY_REQUESTS,
        EmailError::Unreachable(_)
        | EmailError::Protocol(_)
        | EmailError::MessageTooLarge
        | EmailError::MessageIncomplete => StatusCode::SERVICE_UNAVAILABLE,
        EmailError::Cancelled => StatusCode::OK,
        EmailError::ReadOnlyGuard(_) | EmailError::Sqlite(_) | EmailError::Storage(_) => {
            StatusCode::INTERNAL_SERVER_ERROR
        }
    };
    error_response(status, err.code(), &err.to_string())
}

fn notify_raw_attachments(root: &Path, day: &str, segment: &str, paths: &[PathBuf]) -> bool {
    let mut files: Vec<String> = paths
        .iter()
        .filter_map(|p| p.file_name().and_then(|n| n.to_str()))
        .filter(|n| {
            solstone_core_format::content::segment_items::parse_raw_attachment_name(n).is_some()
        })
        .map(str::to_owned)
        .collect();
    files.sort();
    files.dedup();
    if files.is_empty() {
        return true;
    }
    if let Err(err) = solstone_core_ingest::notify_ingested_files(
        root,
        "",
        "email",
        day,
        EMAIL_STREAM,
        segment,
        &files,
    ) {
        log::warn!("email raw attachment notice failed for {day}/{segment}: {err}");
        return false;
    }
    true
}

fn notify_relocated_raw_attachments(root: &Path, pending_raw_files: &[(String, String, PathBuf)]) {
    if pending_raw_files.is_empty() {
        return;
    }
    let mut by_seg: std::collections::BTreeMap<(&str, &str), Vec<PathBuf>> =
        std::collections::BTreeMap::new();
    for (day, seg, path) in pending_raw_files {
        by_seg
            .entry((day.as_str(), seg.as_str()))
            .or_default()
            .push(path.clone());
    }
    for ((day, seg), paths) in by_seg {
        notify_raw_attachments(root, day, seg, &paths);
    }
}

fn publish_email_batch(
    root: &Path,
    run_id: &str,
    created: &[CreatedEmailSegment],
) -> solstone_core_email::error::Result<bool> {
    if created.is_empty() {
        return Ok(true);
    }
    let newly_created: Vec<&CreatedEmailSegment> = created
        .iter()
        .filter(|seg| seg.transcript_created)
        .collect();
    if !newly_created.is_empty() {
        let segments: Vec<CreatedSegment> = newly_created
            .iter()
            .map(|seg| CreatedSegment {
                day: seg.day.clone(),
                segment: seg.segment.clone(),
                stream: EMAIL_STREAM.to_owned(),
                hints: StreamHints {
                    kind: Some(SegmentKind::Imported(ImportSource::Named("email".into()))),
                    host: None,
                    platform: None,
                },
            })
            .collect();
        // Pass only transcript files to `publish()` so `NotContent` raw `att_*` files
        // are not counted in `thinking_file_count`.
        let files: Vec<PathBuf> = newly_created.iter().map(|seg| seg.file.clone()).collect();
        match publish(PublicationInput {
            journal: root,
            import_dir: None,
            import_id: run_id,
            importer: "email",
            revision: None,
            segments: &segments,
            files_created: &files,
            index_only: &[],
            may_write_record: None,
        }) {
            Ok(record) if record.status == PublicationStatus::Success => {}
            Ok(_) => {
                return Err(solstone_core_email::error::EmailError::Storage(
                    "email batch publication incomplete".into(),
                ));
            }
            Err(err) => {
                return Err(solstone_core_email::error::EmailError::Storage(
                    err.to_string(),
                ));
            }
        }
    }
    let mut notified = true;
    for seg in created {
        if !seg.attachment_files.is_empty() {
            notified &= notify_raw_attachments(root, &seg.day, &seg.segment, &seg.attachment_files);
        }
    }
    Ok(notified)
}

fn apply_mailbox_deletions(
    root: &Path,
    plan: &MailboxDeletionPlan,
) -> solstone_core_email::error::Result<AppliedMailboxDeletions> {
    let batch = EmailDeletionBatch {
        whole_segments: plan
            .whole_segments
            .iter()
            .map(|w| WholeSegmentDelete {
                day: w.day.clone(),
                segment: w.segment.clone(),
                segment_rel: w.segment_rel.clone(),
                sent_keys: w.sent_keys.clone(),
                item_ids: w.item_ids.clone(),
            })
            .collect(),
        edited_segments: plan
            .edited_segments
            .iter()
            .map(|e| EditedSegmentUpdate {
                day: e.day.clone(),
                segment: e.segment.clone(),
                segment_rel: e.segment_rel.clone(),
                remove_sent_keys: e.remove_sent_keys.clone(),
                strip_reply_to: e
                    .strip_reply_to
                    .iter()
                    .map(|s| StripReplyToEdit {
                        sent_key: s.sent_key.clone(),
                        parent_key: s.parent_key.clone(),
                    })
                    .collect(),
                remove_item_ids: e.remove_item_ids.clone(),
                vacated_item_ids: e.vacated_item_ids.clone(),
                refresh_digest: e.refresh_digest.clone(),
            })
            .collect(),
        removed_before_restart: plan.removed_before_restart.clone(),
        reindex_paths: plan.reindex_paths.clone(),
    };
    let applied = apply_email_deletions(
        root,
        &batch,
        |root, day, segment, ids| {
            solstone_core_email::attachment_sync::forget_removed_files(root, day, segment, ids)
                .map_err(|e| e.to_string())
        },
        solstone_core_email::reconcile::confirm_whole,
        solstone_core_email::reconcile::prepare_rewrite,
    )
    .map_err(EmailError::Storage)?;
    notify_relocated_raw_attachments(root, &plan.pending_raw_files);
    Ok(AppliedMailboxDeletions {
        deleted_sent_keys: applied.deleted_sent_keys,
        deleted_segments: applied.deleted_segments,
        stripped_parent_links: applied.stripped_parent_links,
        deleted_item_ids: applied.deleted_item_ids,
    })
}

fn update_email_schedule(root: &Path, install: bool) -> Result<(), EmailError> {
    solstone_core_system::schedule::mutate_schedule_entries(
        &root.join("config/schedules.json"),
        |entries| {
            if install {
                entries.insert(
                    "sync:email".to_owned(),
                    json!({
                        "cmd": [
                            "solstone",
                            "journal",
                            "importer",
                            "--sync",
                            "email",
                            "--save",
                            "--scheduled"
                        ],
                        "every": "hourly"
                    }),
                );
            } else {
                entries.remove("sync:email");
            }
            solstone_core_system::schedule::ScheduleMutation {
                changed: true,
                value: (),
            }
        },
    )
    .map_err(|e| EmailError::Storage(e.to_string()))?;
    Ok(())
}

fn snapshot_value(svc: &EmailService) -> Result<Value, EmailError> {
    let zone = store::journal_timezone(&svc.root);
    let worker_active = svc.is_busy() || store::is_sync_locked(&svc.root);
    let mut snap = sync::status_snapshot_with_activity(&svc.root, &zone, worker_active)?;
    if worker_active {
        snap.syncing = true;
    }
    snap.gmail_sign_in_offered = svc.google.offered;
    snap.microsoft_sign_in_offered = svc.microsoft.offered;
    snap.gmail_switch_receipt = take_switch_receipt(&svc.root);
    serde_json::to_value(snap).map_err(|e| EmailError::Storage(e.to_string()))
}

fn drain_pending_resync(svc: &EmailService) {
    let Some(pending) = svc.resync_requested.lock().unwrap().take() else {
        return;
    };
    let Ok(connection) = MailboxConnection::current(&svc.root) else {
        return;
    };
    if connection.connected_at() != pending {
        return;
    }
    if store::is_cancel_requested(&svc.root)
        || store::read_credentials(&svc.root).ok().flatten().is_none()
        || store::read_choice(&svc.root).ok().flatten().is_none()
    {
        return;
    }
    if let Err(err) = spawn_for_connection(svc, None, connection, false)
        && !matches!(err, EmailError::NotConnected | EmailError::Cancelled)
    {
        log::warn!("email deferred resync start failed: {err}");
    }
}

type OpenMailbox = (Box<dyn ImapSource + Send>, MailboxConnection);

fn spawn_background_scan_with_source(
    svc: &EmailService,
    source: Box<dyn ImapSource + Send>,
    connection: MailboxConnection,
) -> Result<bool, EmailError> {
    spawn_mailbox_work(svc, Some((source, connection)), true)
}

fn spawn_background_scan(svc: &EmailService) -> Result<bool, EmailError> {
    spawn_mailbox_work(svc, None, true)
}

fn spawn_background_sync_with_optional_source(
    svc: &EmailService,
    preopened: Option<OpenMailbox>,
) -> Result<bool, EmailError> {
    spawn_mailbox_work(svc, preopened, false)
}

fn spawn_mailbox_work(
    svc: &EmailService,
    preopened: Option<OpenMailbox>,
    scan_only: bool,
) -> Result<bool, EmailError> {
    let (initial, connection) = match preopened {
        Some((source, connection)) => (Some(source), connection),
        None => (None, MailboxConnection::current(&svc.root)?),
    };
    spawn_for_connection(svc, initial, connection, scan_only)
}
fn spawn_for_connection(
    svc: &EmailService,
    initial: Option<Box<dyn ImapSource + Send>>,
    connection: MailboxConnection,
    scan_only: bool,
) -> Result<bool, EmailError> {
    let mut guard = svc.begin_background();
    if matches!(guard, Ok(None)) && !scan_only {
        // Pair with drain_pending_resync so a request during logout isn't lost.
        *svc.resync_requested.lock().unwrap() = Some(connection.connected_at().to_owned());
        guard = svc.begin_background();
        if matches!(guard, Ok(Some(_))) {
            svc.resync_requested.lock().unwrap().take();
        }
    }
    let Ok(Some(guard)) = guard else {
        if let Some(source) = initial {
            connection.discard(source);
        }
        return guard.map(|_| false);
    };
    let svc = svc.clone();
    tokio::task::spawn_blocking(move || {
        let root = &svc.root;
        let zone = store::journal_timezone(root);
        let now = Timestamp::now();
        let outcome = connection.run(
            root,
            initial,
            |cfg| (svc.opener)(cfg),
            svc.reconnect_backoff,
            |err| {
                if scan_only {
                    if let Some(reason) = err.attention_reason() {
                        let _ = sync::record_attention(root, reason);
                    }
                } else {
                    let _ = sync::record_sync_failure(root, err);
                }
            },
            |client| {
                if scan_only {
                    sync::run_header_scan(root, client, now, &zone, true)?;
                } else {
                    let publisher = |run_id: &str, batch: &[CreatedEmailSegment]| {
                        publish_email_batch(root, run_id, batch)
                    };
                    let reconciler = |root: &Path, plan: &MailboxDeletionPlan| {
                        apply_mailbox_deletions(root, plan)
                    };
                    sync::run_sync_with_hooks(
                        root,
                        client,
                        now,
                        &zone,
                        SyncOptions {
                            lock_held: true,
                            ..Default::default()
                        },
                        Some(&publisher),
                        Some(&reconciler),
                    )?;
                }
                Ok(())
            },
        );
        if let Err(err) = outcome
            && !matches!(err, EmailError::Cancelled)
        {
            log::warn!("email background check stopped: {err}");
        }
        drop(guard);
        drain_pending_resync(&svc);
    });
    Ok(true)
}

async fn get_status(svc: EmailService) -> Response {
    let svc_clone = svc.clone();
    match tokio::task::spawn_blocking(move || snapshot_value(&svc_clone)).await {
        Ok(Ok(val)) => json_response(val),
        Ok(Err(err)) => map_email_error(&err),
        Err(_) => error_response(
            StatusCode::INTERNAL_SERVER_ERROR,
            "storage",
            "failed to read email status",
        ),
    }
}

async fn get_choice_preview(
    svc: EmailService,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    let range_raw = params
        .get("range")
        .map(String::as_str)
        .unwrap_or("30d")
        .trim();
    let Some(range) = RangePreset::parse(range_raw) else {
        return error_response(
            StatusCode::BAD_REQUEST,
            "invalid_input",
            "range must be one of 30d, 6m, 1y, all, none",
        );
    };

    let types = match params.get("types") {
        None => vec![
            MessageType::Replies,
            MessageType::NewMessages,
            MessageType::Forwards,
        ],
        Some(raw) if raw.trim().is_empty() => Vec::new(),
        Some(raw) => {
            let mut parsed = Vec::new();
            for token in raw.split(',').map(str::trim).filter(|t| !t.is_empty()) {
                let Some(mt) = MessageType::parse(token) else {
                    return error_response(
                        StatusCode::BAD_REQUEST,
                        "invalid_input",
                        "types must contain only replies, new_messages, forwards",
                    );
                };
                if !parsed.contains(&mt) {
                    parsed.push(mt);
                }
            }
            parsed
        }
    };

    let root = svc.root.clone();
    match tokio::task::spawn_blocking(move || -> Result<Value, EmailError> {
        let zone = store::journal_timezone(&root);
        let now = Timestamp::now();
        let _guard =
            sync::ChoiceSession::open(&root, params.get("connection").map(String::as_str))?;
        let (preview, earliest_month, file_choice, previous) =
            sync::choice_preview_with_earliest(&root, range, &types, now, &zone)?;
        let covered_ranges = previous.map(sync::covered_ranges_for).unwrap_or_default();
        let mut val =
            serde_json::to_value(preview).map_err(|e| EmailError::Storage(e.to_string()))?;
        if let Some(obj) = val.as_object_mut() {
            let counts =
                attachment_sync::preview(&root, &file_choice, &store::read_decisions(&root)?)?;
            obj.insert(
                "files".into(),
                serde_json::to_value(counts).map_err(|e| EmailError::Storage(e.to_string()))?,
            );
            obj.insert(
                "covered_ranges".to_owned(),
                serde_json::to_value(covered_ranges).unwrap_or(Value::Array(Vec::new())),
            );
            if let Some(month) = earliest_month {
                obj.insert("earliest_month".to_owned(), Value::String(month));
            }
        }
        Ok(val)
    })
    .await
    {
        Ok(Ok(val)) => json_response(val),
        Ok(Err(err)) => map_email_error(&err),
        Err(_) => error_response(
            StatusCode::INTERNAL_SERVER_ERROR,
            "storage",
            "failed to compute choice preview",
        ),
    }
}

fn parse_connect_config(value: &Value) -> Result<ImapConnectionConfig, EmailError> {
    let raw_provider = value
        .get("provider")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(PROVIDER_GMAIL);

    let provider = if raw_provider.eq_ignore_ascii_case(PROVIDER_GMAIL) {
        PROVIDER_GMAIL
    } else if raw_provider.eq_ignore_ascii_case(PROVIDER_IMAP) {
        PROVIDER_IMAP
    } else {
        return Err(EmailError::InvalidInput(
            "provider must be gmail or imap".into(),
        ));
    };

    let email = value
        .get("email")
        .or_else(|| value.get("account"))
        .and_then(Value::as_str)
        .unwrap_or("");
    let norm_email = store::normalize_email_address(email)?;

    let raw_password = value
        .get("password")
        .or_else(|| value.get("app_password"))
        .and_then(Value::as_str)
        .unwrap_or("");
    let norm_password = store::normalize_password_for_provider(provider, raw_password)?;

    if provider == PROVIDER_GMAIL {
        return ImapConnectionConfig::gmail(&norm_email, &norm_password);
    }

    let raw_host = value.get("host").and_then(Value::as_str).unwrap_or("");
    let host = store::validate_imap_host(raw_host)?;

    let tls_mode = match value.get("tls_mode").and_then(Value::as_str).map(str::trim) {
        None | Some("") => TlsMode::ImplicitTls,
        Some(raw) => TlsMode::parse(raw).ok_or_else(|| {
            EmailError::InvalidInput("tls_mode must be implicit_tls or starttls".into())
        })?,
    };

    let port = match value.get("port") {
        None | Some(Value::Null) => tls_mode.default_port(),
        Some(Value::Number(n)) => n
            .as_u64()
            .and_then(|v| u16::try_from(v).ok())
            .filter(|&p| p > 0)
            .ok_or_else(|| EmailError::InvalidInput("port must be between 1 and 65535".into()))?,
        Some(Value::String(s)) if !s.trim().is_empty() => s
            .trim()
            .parse::<u16>()
            .ok()
            .filter(|&p| p > 0)
            .ok_or_else(|| EmailError::InvalidInput("port must be between 1 and 65535".into()))?,
        Some(Value::String(_)) => tls_mode.default_port(),
        Some(_) => {
            return Err(EmailError::InvalidInput(
                "port must be between 1 and 65535".into(),
            ));
        }
    };

    let username = match value.get("username").and_then(Value::as_str).map(str::trim) {
        None | Some("") => norm_email.clone(),
        Some(u) => {
            if u.chars().any(|c| c == '\r' || c == '\n' || c == '\0') {
                return Err(EmailError::InvalidInput(
                    "username contains invalid characters".into(),
                ));
            }
            u.to_owned()
        }
    };

    let ca_cert_pem = value
        .get("ca_cert_pem")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let cert_sha256 = match value
        .get("cert_sha256")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        None => None,
        Some(raw) => Some(store::normalize_cert_sha256(raw)?),
    };
    store::validate_loopback_trust(&host, ca_cert_pem.as_deref(), cert_sha256.as_deref())?;

    let sent_folder_override = match value
        .get("sent_folder_override")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        None => None,
        Some(name) => {
            if name.chars().any(|c| c == '\r' || c == '\n' || c == '\0') {
                return Err(EmailError::InvalidInput(
                    "sent folder name contains invalid characters".into(),
                ));
            }
            Some(name.to_owned())
        }
    };

    let mut extra_owner_aliases = Vec::new();
    match value.get("extra_owner_aliases") {
        None | Some(Value::Null) => {}
        Some(Value::Array(items)) => {
            for item in items {
                let raw = item.as_str().ok_or_else(|| {
                    EmailError::InvalidInput("extra_owner_aliases must be strings".into())
                })?;
                if raw.trim().is_empty() {
                    continue;
                }
                let norm = store::normalize_email_address(raw)?;
                if !extra_owner_aliases.contains(&norm) {
                    extra_owner_aliases.push(norm);
                }
            }
        }
        Some(Value::String(raw)) => {
            for token in raw
                .split([',', ';', '\n'])
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                let norm = store::normalize_email_address(token)?;
                if !extra_owner_aliases.contains(&norm) {
                    extra_owner_aliases.push(norm);
                }
            }
        }
        Some(_) => {
            return Err(EmailError::InvalidInput(
                "extra_owner_aliases must be a list of email addresses".into(),
            ));
        }
    }

    Ok(ImapConnectionConfig {
        provider: PROVIDER_IMAP.to_owned(),
        account: norm_email,
        account_subject: None,
        username,
        password: norm_password,
        auth_mode: AuthMode::Password,
        oauth_access_token: None,
        oauth_provider_id: None,
        oauth_issuer: None,
        host,
        port,
        tls_mode,
        ca_cert_pem,
        cert_sha256,
        sent_folder_override,
        extra_owner_aliases,
    })
}

async fn discover_email_route(svc: EmailService, body: Bytes) -> Response {
    let JsonBody::Value(value) = json_body(body) else {
        return error_response(
            StatusCode::BAD_REQUEST,
            "invalid_input",
            "expected a JSON body",
        );
    };
    let email = value
        .get("email")
        .or_else(|| value.get("account"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let discoverer = Arc::clone(&svc.discoverer);
    let ms_offered = svc.microsoft.offered;
    match tokio::task::spawn_blocking(move || (discoverer)(&email, ms_offered)).await {
        Ok(Ok(res)) => match serde_json::to_value(res) {
            Ok(val) => json_response(val),
            Err(_) => error_response(
                StatusCode::INTERNAL_SERVER_ERROR,
                "storage",
                "failed to encode email discovery result",
            ),
        },
        Ok(Err(err)) => map_email_error(&err),
        Err(_) => error_response(
            StatusCode::INTERNAL_SERVER_ERROR,
            "storage",
            "failed to discover email settings",
        ),
    }
}

const OAUTH_LOOPBACK_TIMEOUT: Duration = Duration::from_secs(email_oauth::ATTEMPT_EXPIRATION_SECS);
const OAUTH_PASTE_TIMEOUT: Duration = Duration::from_secs(30);

fn parse_oauth_begin_request(value: &Value) -> Result<BeginEmailOAuthRequest, EmailError> {
    let email = value
        .get("email")
        .or_else(|| value.get("account"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let issuer = value
        .get("issuer")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| EmailError::InvalidInput("missing OAuth issuer".into()))?
        .to_owned();
    let host = value
        .get("host")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| EmailError::InvalidInput("missing IMAP host".into()))?
        .to_owned();
    let tls_mode = match value.get("tls_mode").and_then(Value::as_str).map(str::trim) {
        None | Some("") => TlsMode::ImplicitTls,
        Some(raw) => TlsMode::parse(raw).ok_or_else(|| {
            EmailError::InvalidInput("tls_mode must be implicit_tls or starttls".into())
        })?,
    };
    let port = match value.get("port") {
        None | Some(Value::Null) => tls_mode.default_port(),
        Some(Value::Number(n)) => n
            .as_u64()
            .and_then(|v| u16::try_from(v).ok())
            .filter(|&p| p > 0)
            .ok_or_else(|| EmailError::InvalidInput("port must be between 1 and 65535".into()))?,
        Some(Value::String(s)) if !s.trim().is_empty() => s
            .trim()
            .parse::<u16>()
            .ok()
            .filter(|&p| p > 0)
            .ok_or_else(|| EmailError::InvalidInput("port must be between 1 and 65535".into()))?,
        _ => tls_mode.default_port(),
    };
    let username = value
        .get("username")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let provider_id = value
        .get("provider_id")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let broker_redirect_uri = value
        .get("broker_redirect_uri")
        .or_else(|| value.get("redirect_uri"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let sent_folder_override = value
        .get("sent_folder_override")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let mut extra_owner_aliases = Vec::new();
    if let Some(Value::Array(items)) = value.get("extra_owner_aliases") {
        for item in items {
            if let Some(raw) = item.as_str()
                && !raw.trim().is_empty()
            {
                let norm = store::normalize_email_address(raw)?;
                if !extra_owner_aliases.contains(&norm) {
                    extra_owner_aliases.push(norm);
                }
            }
        }
    }
    Ok(BeginEmailOAuthRequest {
        email,
        username,
        provider_id,
        issuer,
        host,
        port,
        tls_mode,
        broker_redirect_uri,
        sent_folder_override,
        extra_owner_aliases,
    })
}

fn finish_oauth_attempt_and_verify(
    svc: &EmailService,
    attempt: &EmailOAuthAttempt,
    callback_input: Option<&str>,
    timeout: Duration,
    copy: &CallbackCopy,
) -> Result<(bool, Value), (EmailOAuthOutcome, Option<String>)> {
    let started = email_oauth::finish_sign_in(
        &svc.root,
        attempt,
        callback_input,
        timeout,
        copy,
        svc.google.http.as_ref(),
        |cfg| {
            let mut source = (svc.opener)(cfg)?;
            let listed = source.list_mailboxes();
            let _ = source.logout();
            listed
        },
        || start_installed_mailbox(svc),
    )
    .map_err(|outcome| {
        (
            outcome,
            email_oauth::attempt_status(&attempt.attempt_id).error_code,
        )
    })?;
    Ok((started, installed_snapshot(svc)))
}

async fn oauth_start_route(svc: EmailService, locale: &str, body: Bytes) -> Response {
    let JsonBody::Value(value) = json_body(body) else {
        return error_response(
            StatusCode::BAD_REQUEST,
            "invalid_input",
            "expected a JSON body",
        );
    };
    if svc.is_busy() {
        return map_email_error(&EmailError::Busy);
    }
    let req = match parse_oauth_begin_request(&value) {
        Ok(req) => req,
        Err(err) => return map_email_error(&err),
    };
    let root = svc.root.clone();
    let attempt =
        match tokio::task::spawn_blocking(move || email_oauth::begin_sign_in(&root, &req)).await {
            Ok(Ok(attempt)) => attempt,
            Ok(Err(EmailOAuthBeginError::Busy)) => return map_email_error(&EmailError::Busy),
            Ok(Err(EmailOAuthBeginError::InvalidInput(msg))) => {
                return error_response(StatusCode::BAD_REQUEST, "invalid_input", &msg);
            }
            Ok(Err(EmailOAuthBeginError::InvalidRedirectUri)) => {
                return error_response(
                    StatusCode::BAD_REQUEST,
                    "invalid_redirect_uri",
                    "invalid OAuth callback redirect URI",
                );
            }
            Ok(Err(EmailOAuthBeginError::ResourceNotPermitted)) => {
                return error_response(
                    StatusCode::BAD_REQUEST,
                    "oauth_resource_refused",
                    "mail server hostname is not permitted by this authorization server",
                );
            }
            Ok(Err(err)) => {
                log::warn!("email OAuth sign-in begin failed: {err}");
                return error_response(
                    StatusCode::SERVICE_UNAVAILABLE,
                    "oauth_unavailable",
                    "could not start OAuth sign-in with this mail provider",
                );
            }
            Err(_) => {
                return error_response(
                    StatusCode::SERVICE_UNAVAILABLE,
                    "oauth_unavailable",
                    "could not start OAuth sign-in with this mail provider",
                );
            }
        };

    if attempt.listener.is_some() {
        let bg_svc = svc;
        let bg_attempt = attempt.clone();
        let copy = CallbackCopy {
            success: text(locale, "journal.window.oauth.callback.success"),
            failure: text(locale, "journal.window.oauth.callback.failure"),
        };
        let handle = tokio::runtime::Handle::current();
        std::thread::spawn(move || {
            let _enter = handle.enter();
            let _ = finish_oauth_attempt_and_verify(
                &bg_svc,
                &bg_attempt,
                None,
                OAUTH_LOOPBACK_TIMEOUT,
                &copy,
            );
        });
    }

    json_response(json!({
        "attempt_id": attempt.attempt_id,
        "authorize_url": attempt.authorize_url,
        "expected_state": attempt.expected_state,
        "redirect_uri": attempt.redirect_uri,
    }))
}

async fn oauth_status_route(svc: EmailService, AxumPath(attempt_id): AxumPath<String>) -> Response {
    let st = email_oauth::attempt_status(&attempt_id);
    let mut payload = json!({
        "state": st.state,
        "reason": st.reason,
        "error_code": st.error_code,
    });
    if st.state == EmailOAuthAttemptState::SignedIn {
        let svc_clone = svc.clone();
        if let Ok(Ok(snap)) = tokio::task::spawn_blocking(move || snapshot_value(&svc_clone)).await
            && let Some(obj) = payload.as_object_mut()
        {
            obj.insert("status".to_owned(), snap);
        }
    }
    json_response(payload)
}

fn ended_oauth_response(outcome: EmailOAuthOutcome) -> Response {
    // The listener may already have installed this attempt before the paste
    // arrived. Report its success without scheduling a second scan. The page
    // reloads current status, which may now belong to a different mailbox.
    let status = match outcome {
        EmailOAuthOutcome::SignedIn => {
            return json_response(json!({
                "success": true, "scan_started": false, "status": null
            }));
        }
        EmailOAuthOutcome::Expired | EmailOAuthOutcome::Cancelled => StatusCode::GONE,
        EmailOAuthOutcome::Busy => StatusCode::CONFLICT,
        _ => StatusCode::BAD_REQUEST,
    };
    error_response(
        status,
        outcome.as_str(),
        "OAuth sign-in attempt is no longer active",
    )
}

async fn oauth_finish_route(
    svc: EmailService,
    AxumPath(attempt_id): AxumPath<String>,
    body: Bytes,
) -> Response {
    let JsonBody::Value(Value::Object(map)) = json_body(body) else {
        return error_response(
            StatusCode::BAD_REQUEST,
            "callback_invalid",
            "invalid OAuth callback URL",
        );
    };
    let Some(callback_url) = map
        .get("callback_url")
        .or_else(|| map.get("redirect_url"))
        .or_else(|| map.get("url"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
    else {
        return error_response(
            StatusCode::BAD_REQUEST,
            "callback_invalid",
            "missing OAuth callback URL",
        );
    };
    let attempt = match email_oauth::active_attempt_named(&attempt_id) {
        Ok(a) => a,
        Err(outcome) => return ended_oauth_response(outcome),
    };
    let copy = CallbackCopy::english();
    let svc_bg = svc.clone();
    let attempt_bg = attempt.clone();
    match tokio::task::spawn_blocking(move || {
        finish_oauth_attempt_and_verify(
            &svc_bg,
            &attempt_bg,
            Some(&callback_url),
            OAUTH_PASTE_TIMEOUT,
            &copy,
        )
    })
    .await
    {
        Ok(Ok((started, status))) => json_response(json!({
            "success": true,
            "scan_started": started,
            "status": status,
        })),
        Ok(Err((outcome, code))) => {
            let status = match outcome {
                EmailOAuthOutcome::Expired | EmailOAuthOutcome::Cancelled => StatusCode::GONE,
                EmailOAuthOutcome::Busy => StatusCode::CONFLICT,
                EmailOAuthOutcome::Storage => StatusCode::INTERNAL_SERVER_ERROR,
                _ => StatusCode::BAD_REQUEST,
            };
            let err_code = code.as_deref().unwrap_or(outcome.as_str());
            error_response(status, err_code, "could not finish email OAuth sign-in")
        }
        Err(_) => error_response(
            StatusCode::INTERNAL_SERVER_ERROR,
            "storage",
            "failed to finish email OAuth sign-in",
        ),
    }
}

async fn oauth_cancel_route(body: Bytes) -> Response {
    let attempt_id = match cancel_target(body) {
        Ok(id) => id,
        Err(err) => return map_email_error(&err),
    };
    if !email_oauth::cancel_attempt(attempt_id.as_deref()) {
        return map_email_error(&EmailError::Busy);
    }
    json_response(json!({ "success": true }))
}

async fn connect_email(svc: EmailService, body: Bytes) -> Response {
    let JsonBody::Value(value) = json_body(body) else {
        return error_response(
            StatusCode::BAD_REQUEST,
            "invalid_input",
            "expected a JSON body",
        );
    };
    if let Some(provider) = value.get("provider").and_then(Value::as_str)
        && !provider.trim().is_empty()
        && !provider.trim().eq_ignore_ascii_case(PROVIDER_GMAIL)
        && !provider.trim().eq_ignore_ascii_case(PROVIDER_IMAP)
    {
        return error_response(
            StatusCode::BAD_REQUEST,
            "unsupported_provider",
            "unsupported mail provider",
        );
    }

    let cfg = match parse_connect_config(&value) {
        Ok(c) => c,
        Err(err) => return map_email_error(&err),
    };

    if svc.is_busy() {
        return map_email_error(&EmailError::Busy);
    }

    let svc_bg = svc.clone();
    let result = tokio::task::spawn_blocking(move || -> Result<Value, EmailError> {
        let mut source = (svc_bg.opener)(&cfg)?;
        let installed = Timestamp::now();
        if let Err(err) = sync::connect_and_verify_config_with_google(
            &svc_bg.root,
            &cfg,
            source.as_mut(),
            installed,
            svc_bg.google.http.as_ref(),
        ) {
            let _ = source.logout();
            return Err(err);
        }
        let started = spawn_background_scan_with_source(
            &svc_bg,
            source,
            MailboxConnection::installed(cfg, installed),
        )?;
        let status = snapshot_value(&svc_bg)?;
        Ok(json!({
            "success": true,
            "scan_started": started,
            "status": status,
        }))
    })
    .await;

    match result {
        Ok(Ok(val)) => json_response(val),
        Ok(Err(err)) => map_email_error(&err),
        Err(_) => error_response(
            StatusCode::INTERNAL_SERVER_ERROR,
            "storage",
            "failed to connect email",
        ),
    }
}

async fn resume_scan(svc: EmailService) -> Response {
    let svc_bg = svc.clone();
    match tokio::task::spawn_blocking(move || -> Result<Value, EmailError> {
        store::clear_cancel(&svc_bg.root);
        let started = spawn_background_scan(&svc_bg)?;
        let status = snapshot_value(&svc_bg)?;
        Ok(json!({
            "success": true,
            "started": started,
            "status": status,
        }))
    })
    .await
    {
        Ok(Ok(val)) => json_response(val),
        Ok(Err(err)) => map_email_error(&err),
        Err(_) => error_response(
            StatusCode::INTERNAL_SERVER_ERROR,
            "storage",
            "failed to resume header scan",
        ),
    }
}

async fn cancel_scan(svc: EmailService) -> Response {
    let svc_bg = svc.clone();
    match tokio::task::spawn_blocking(move || -> Result<Value, EmailError> {
        store::request_cancel(&svc_bg.root)?;
        let status = snapshot_value(&svc_bg)?;
        Ok(json!({
            "success": true,
            "status": status,
        }))
    })
    .await
    {
        Ok(Ok(val)) => json_response(val),
        Ok(Err(err)) => map_email_error(&err),
        Err(_) => error_response(
            StatusCode::INTERNAL_SERVER_ERROR,
            "storage",
            "failed to cancel header scan",
        ),
    }
}

async fn save_choice_route(svc: EmailService, body: Bytes) -> Response {
    let JsonBody::Value(value) = json_body(body) else {
        return error_response(
            StatusCode::BAD_REQUEST,
            "invalid_input",
            "expected a JSON body",
        );
    };
    let range_str = value.get("range").and_then(Value::as_str).unwrap_or("");
    let Some(range) = RangePreset::parse(range_str.trim()) else {
        return error_response(
            StatusCode::BAD_REQUEST,
            "invalid_input",
            "range must be one of 30d, 6m, 1y, all, none",
        );
    };
    let Some(types_arr) = value.get("types").and_then(Value::as_array) else {
        return error_response(
            StatusCode::BAD_REQUEST,
            "invalid_input",
            "choose at least one type of message.",
        );
    };
    let mut types = Vec::new();
    for item in types_arr {
        let Some(token) = item.as_str() else {
            return error_response(
                StatusCode::BAD_REQUEST,
                "invalid_input",
                "types must contain only replies, new_messages, forwards",
            );
        };
        let Some(mt) = MessageType::parse(token.trim()) else {
            return error_response(
                StatusCode::BAD_REQUEST,
                "invalid_input",
                "types must contain only replies, new_messages, forwards",
            );
        };
        if !types.contains(&mt) {
            types.push(mt);
        }
    }
    if types.is_empty() {
        return error_response(
            StatusCode::BAD_REQUEST,
            "invalid_input",
            "choose at least one type of message.",
        );
    }

    let attachments: Option<AttachmentScope> = match value
        .get("attachments")
        .map(|v| serde_json::from_value(v.clone()))
        .transpose()
    {
        Ok(value) => value,
        Err(_) => {
            return error_response(
                StatusCode::BAD_REQUEST,
                "invalid_input",
                "invalid attachment choice",
            );
        }
    };
    let keep_originals = match value.get("keep_originals") {
        None => None,
        Some(Value::Bool(v)) => Some(*v),
        _ => {
            return error_response(
                StatusCode::BAD_REQUEST,
                "invalid_input",
                "invalid keep originals choice",
            );
        }
    };
    let svc_bg = svc.clone();
    match tokio::task::spawn_blocking(move || -> Result<Value, EmailError> {
        let zone = store::journal_timezone(&svc_bg.root);
        let now = Timestamp::now();
        let expected = value
            .get("connection")
            .map(|val| val.as_str().ok_or(EmailError::Busy))
            .transpose()?;
        let session = sync::ChoiceSession::open(&svc_bg.root, expected)?;
        let choice = session.save(range, types, now, &zone, attachments, keep_originals)?;
        update_email_schedule(&svc_bg.root, true)?;
        let started = spawn_background_sync_with_optional_source(&svc_bg, None)?;
        drop(session);
        let status = snapshot_value(&svc_bg)?;
        Ok(json!({
            "success": true,
            "sync_started": started,
            "choice": choice,
            "status": status,
        }))
    })
    .await
    {
        Ok(Ok(val)) => json_response(val),
        Ok(Err(err)) => map_email_error(&err),
        Err(_) => error_response(
            StatusCode::INTERNAL_SERVER_ERROR,
            "storage",
            "failed to save email choice",
        ),
    }
}

async fn select_attachment(svc: EmailService, body: Bytes) -> Response {
    let JsonBody::Value(value) = json_body(body) else {
        return error_response(
            StatusCode::BAD_REQUEST,
            "invalid_input",
            "expected a JSON body",
        );
    };
    match tokio::task::spawn_blocking(move || -> Result<Value, EmailError> {
        let field = |key: &str| {
            value
                .get(key)
                .and_then(Value::as_str)
                .ok_or_else(|| EmailError::InvalidInput("missing file address".into()))
        };
        attachment_sync::queue_item(
            &svc.root,
            field("day")?,
            field("segment")?,
            field("item_id")?,
        )?;
        let started = spawn_background_sync_with_optional_source(&svc, None)?;
        Ok(json!({"success":true,"sync_started":started}))
    })
    .await
    {
        Ok(Ok(val)) => json_response(val),
        Ok(Err(err)) => map_email_error(&err),
        Err(_) => error_response(
            StatusCode::INTERNAL_SERVER_ERROR,
            "storage",
            "could not select file",
        ),
    }
}

async fn trigger_sync(svc: EmailService) -> Response {
    let svc_bg = svc.clone();
    match tokio::task::spawn_blocking(move || -> Result<Value, EmailError> {
        let root = &svc_bg.root;
        if store::read_state(root)?.attention_reason.as_deref() == Some("storage") {
            let _lock = store::hold_sync_lock(root)?;
            if store::read_state(root)?.attention_reason.as_deref() == Some("storage")
                && store::read_credentials(root)?.is_some()
                && store::read_choice(root)?.is_some()
            {
                update_email_schedule(root, true)?;
            }
        }
        let started = spawn_background_sync_with_optional_source(&svc_bg, None)?;
        let status = snapshot_value(&svc_bg)?;
        Ok(json!({
            "success": true,
            "started": started,
            "status": status,
        }))
    })
    .await
    {
        Ok(Ok(val)) => json_response(val),
        Ok(Err(err)) => map_email_error(&err),
        Err(_) => error_response(
            StatusCode::INTERNAL_SERVER_ERROR,
            "storage",
            "failed to trigger email sync",
        ),
    }
}

async fn replace_password(svc: EmailService, body: Bytes) -> Response {
    let JsonBody::Value(value) = json_body(body) else {
        return error_response(
            StatusCode::BAD_REQUEST,
            "invalid_input",
            "expected a JSON body",
        );
    };
    let raw_password = value
        .get("password")
        .or_else(|| value.get("app_password"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();

    if svc.is_busy() {
        return map_email_error(&EmailError::Busy);
    }

    let svc_bg = svc.clone();
    match tokio::task::spawn_blocking(move || -> Result<Value, EmailError> {
        let lock = store::hold_sync_lock(&svc_bg.root)?;
        let meta = store::read_account(&svc_bg.root)?;
        if let Some(connection) = value.get("connection") {
            let current = meta
                .as_ref()
                .filter(|m| m.disconnected_at.is_none())
                .ok_or(EmailError::Busy)?;
            if connection.as_str() != Some(current.connected_at.as_str()) {
                return Err(EmailError::Busy);
            }
        }
        let creds = store::read_credentials(&svc_bg.root)?;
        let mut cfg = if let Some(ref c) = creds {
            ImapConnectionConfig::from_credentials(c, meta.as_ref())?
        } else if let Some(ref m) = meta {
            ImapConnectionConfig {
                provider: m.provider.clone(),
                account: m.account.clone(),
                account_subject: m.account_subject.clone(),
                username: m.username.clone().unwrap_or_else(|| m.account.clone()),
                password: String::new(),
                auth_mode: m.auth_mode,
                oauth_access_token: None,
                oauth_provider_id: None,
                oauth_issuer: None,
                host: m
                    .host
                    .clone()
                    .unwrap_or_else(|| solstone_core_email::imap::GMAIL_IMAP_HOST.to_owned()),
                port: m.port.unwrap_or(solstone_core_email::imap::GMAIL_IMAP_PORT),
                tls_mode: m.tls_mode.unwrap_or(TlsMode::ImplicitTls),
                ca_cert_pem: None,
                cert_sha256: m.cert_sha256.clone(),
                sent_folder_override: m.sent_folder_override.clone(),
                extra_owner_aliases: m.extra_owner_aliases.clone(),
            }
        } else {
            return Err(EmailError::NotConnected);
        };
        if cfg.is_microsoft() {
            return Err(EmailError::InvalidInput(
                "Microsoft accounts sign in with Microsoft rather than a password".into(),
            ));
        }
        let norm_password = store::normalize_password_for_provider(&cfg.provider, &raw_password)?;
        cfg.password = norm_password.clone();
        // A password reads over IMAP, whatever sign-in the mailbox had before
        // (a stopped Google sign-in recovered with an app password included).
        cfg.auth_mode = AuthMode::Password;
        cfg.oauth_access_token = None;
        cfg.oauth_provider_id = None;
        cfg.oauth_issuer = None;

        let mut source = (svc_bg.opener)(&cfg)?;
        if let Err(err) = sync::update_password_locked(
            &svc_bg.root,
            &norm_password,
            source.as_mut(),
            svc_bg.google.http.as_ref(),
        ) {
            let _ = source.logout();
            return Err(err);
        }
        let connection = MailboxConnection::current(&svc_bg.root)?;
        drop(lock);
        let has_choice = store::read_choice(&svc_bg.root)?.is_some();
        if has_choice {
            update_email_schedule(&svc_bg.root, true)?;
            let _ =
                spawn_background_sync_with_optional_source(&svc_bg, Some((source, connection)))?;
        } else {
            let _ = spawn_background_scan_with_source(&svc_bg, source, connection)?;
        }
        let status = snapshot_value(&svc_bg)?;
        Ok(json!({
            "success": true,
            "status": status,
        }))
    })
    .await
    {
        Ok(Ok(val)) => json_response(val),
        Ok(Err(err)) => map_email_error(&err),
        Err(_) => error_response(
            StatusCode::INTERNAL_SERVER_ERROR,
            "storage",
            "failed to update email password",
        ),
    }
}

async fn disconnect_email(svc: EmailService) -> Response {
    let svc_bg = svc.clone();
    match tokio::task::spawn_blocking(move || -> Result<Value, EmailError> {
        let _ = store::request_cancel(&svc_bg.root);
        update_email_schedule(&svc_bg.root, false)?;
        svc_bg.resync_requested.lock().unwrap().take();
        sync::disconnect_with_google(&svc_bg.root, Timestamp::now(), svc_bg.google.http.as_ref())?;
        let status = snapshot_value(&svc_bg)?;
        Ok(json!({
            "success": true,
            "status": status,
        }))
    })
    .await
    {
        Ok(Ok(val)) => json_response(val),
        Ok(Err(err)) => map_email_error(&err),
        Err(_) => error_response(
            StatusCode::INTERNAL_SERVER_ERROR,
            "storage",
            "failed to disconnect email",
        ),
    }
}

// ---------------------------------------------------------------------------
// Per-run recoverable Trash (/app/sources/api/email/runs/{id}*)
// ---------------------------------------------------------------------------

#[derive(Debug, Default, Deserialize)]
struct DeleteRunBody {
    #[serde(default)]
    erase: bool,
    #[serde(default)]
    backups: bool,
}

async fn run_delete_preview(svc: EmailService, AxumPath(id): AxumPath<String>) -> Response {
    if !is_valid_run_id(&id) {
        return error_response(StatusCode::NOT_FOUND, "not_found", "sync run not found");
    }
    let root = svc.root.clone();
    match tokio::task::spawn_blocking(move || -> Result<Option<Value>, EmailError> {
        let _lock = sync::lock_runs(&root)?;
        let Some(run) = find_run(&root, &id)? else {
            return Ok(None);
        };
        let live_segs = run_live_segments(&root, &run);
        if live_segs.is_empty() {
            return Ok(None);
        }
        let live_msgs = run_live_message_count(&root, &id)?;
        let days = run_day_bounds(&live_segs);
        let erase_after_days = solstone_core_trash::erase_after_days(&root);
        Ok(Some(json!({
            "id": run.id,
            "synced_at": run.synced_at,
            "range_label": run.range_label,
            "messages": live_msgs,
            "segments": live_segs.len(),
            "days": days.map(|(first, last)| json!([first, last])),
            "erase_after_days": erase_after_days,
        })))
    })
    .await
    {
        Ok(Ok(Some(val))) => json_response(val),
        Ok(Ok(None)) => error_response(StatusCode::NOT_FOUND, "not_found", "sync run not found"),
        Ok(Err(err)) => map_email_error(&err),
        Err(_) => error_response(
            StatusCode::INTERNAL_SERVER_ERROR,
            "storage",
            "failed to read sync run",
        ),
    }
}

async fn run_delete_execute(
    svc: EmailService,
    AxumPath(id): AxumPath<String>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if !is_valid_run_id(&id) {
        return error_response(StatusCode::NOT_FOUND, "not_found", "sync run not found");
    }
    let request: DeleteRunBody = if body.iter().all(u8::is_ascii_whitespace) {
        DeleteRunBody::default()
    } else {
        match serde_json::from_slice(&body) {
            Ok(parsed) => parsed,
            Err(_) => {
                return error_response(
                    StatusCode::BAD_REQUEST,
                    "invalid_input",
                    "invalid delete body",
                );
            }
        }
    };
    let surface = Surface::of_request(
        Page::Settings,
        headers.get(USER_AGENT).and_then(|v| v.to_str().ok()),
    );
    let root = svc.root.clone();
    match tokio::task::spawn_blocking(move || -> Result<Option<Value>, EmailError> {
        let _lock = sync::lock_runs(&root)?;
        let Some(run) = find_run(&root, &id)? else {
            return Ok(None);
        };
        let live_segs = run_live_segments(&root, &run);
        if live_segs.is_empty() {
            return Ok(None);
        }
        let live_msgs_before = run_live_message_count(&root, &id)?;
        let mut chosen = Vec::with_capacity(live_segs.len());
        let mut removing_coords = Vec::with_capacity(live_segs.len());
        let mut live_seg_set = HashSet::with_capacity(live_segs.len());
        for seg_rel in &live_segs {
            let parts: Vec<&str> = seg_rel.split('/').collect();
            if parts.len() != 3 || parts[1] != EMAIL_STREAM {
                continue;
            }
            live_seg_set.insert(seg_rel.as_str());
            removing_coords.push((parts[0].to_owned(), parts[2].to_owned()));
            chosen.push(solstone_core_trash::Chosen {
                unit: Unit::Segment {
                    day: parts[0].to_owned(),
                    stream: parts[1].to_owned(),
                    segment: parts[2].to_owned(),
                },
                paths: vec![format!("chronicle/{seg_rel}")],
                label: None,
            });
        }
        if chosen.is_empty() {
            return Ok(None);
        }
        // Relocate any shared parent attachments hosted inside the run's segments
        // that are still referenced by surviving replies outside this run.
        let removing_sent_keys: HashSet<String> = store::read_landed(&root)?
            .into_iter()
            .filter(|rec| live_seg_set.contains(rec.segment_rel.as_str()))
            .map(|rec| rec.key)
            .collect();
        let relocation = attachment_sync::relocate_shared_items_before_removal(
            &root,
            &removing_coords,
            &removing_sent_keys,
            &HashSet::new(),
        )?;
        let relocated_pending_raw = relocation.pending_raw_files;
        let relocated_rel_paths: Vec<String> = relocation
            .reindex_paths
            .into_iter()
            .filter_map(|p| {
                let rel = p.strip_prefix(&root).ok()?;
                let parts: Vec<&str> = rel
                    .components()
                    .filter_map(|c| c.as_os_str().to_str())
                    .collect();
                (!parts.is_empty()).then(|| parts.join("/"))
            })
            .collect();
        if !relocated_rel_paths.is_empty() {
            let _ = RetentionIndex::new(&root).paths_returned(&relocated_rel_paths);
        }
        notify_relocated_raw_attachments(&root, &relocated_pending_raw);
        let results = solstone_core_import::trash_kinds::with_kinds(&root, |kinds| {
            solstone_core_trash::detach_set_with(
                &root,
                kinds,
                chosen,
                Action::SegmentDelete,
                surface,
                request.erase,
                request.backups,
            )
        })
        .map_err(|e| EmailError::Storage(e.to_string()))?;
        for rel in &relocated_rel_paths {
            let _ = solstone_core_indexer_store::todo::enqueue_path(&root, &root.join(rel));
        }

        let mut moved_segments = 0usize;
        let mut failed_segments = 0usize;
        let mut trash_ids = Vec::new();
        let mut erase_at: Option<String> = None;
        let mut all_erased = request.erase;
        for res in results {
            match res {
                solstone_core_trash::SetResult::Moved { item, erased } => {
                    moved_segments += 1;
                    if erase_at.is_none() && !item.erase_at.is_empty() {
                        erase_at = Some(item.erase_at.clone());
                    }
                    all_erased &= erased;
                    if !erased {
                        trash_ids.push(item.id);
                    }
                }
                solstone_core_trash::SetResult::Refused(_) => {
                    failed_segments += 1;
                    all_erased = false;
                }
            }
        }
        let _ = solstone_core_import::made_from::MadeFromIt::new().refresh_search(&root);
        let live_msgs_after = run_live_message_count(&root, &id)?;
        let moved_messages = live_msgs_before.saturating_sub(live_msgs_after);

        Ok(Some(json!({
            "success": true,
            "id": id,
            "moved_segments": moved_segments,
            "moved_messages": moved_messages,
            "failed_segments": failed_segments,
            "trash_ids": trash_ids,
            "erase_at": erase_at,
            "erased": all_erased,
        })))
    })
    .await
    {
        Ok(Ok(Some(val))) => json_response(val),
        Ok(Ok(None)) => error_response(StatusCode::NOT_FOUND, "not_found", "sync run not found"),
        Ok(Err(err)) => map_email_error(&err),
        Err(_) => error_response(
            StatusCode::INTERNAL_SERVER_ERROR,
            "storage",
            "failed to move sync run to trash",
        ),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use axum::body::{Body, to_bytes};
    use axum::http::{Request, StatusCode};
    use serde_json::{Value, json};
    use solstone_core_email::error::{EmailError, Result as EmailResult};
    use solstone_core_email::folders::FolderRole;
    use solstone_core_email::imap::{
        ImapSource, MailboxInfo, RemoteMessageStatus, TrackedMessage, WireAudit,
    };
    use solstone_core_email::model::{Addr, Header, Location, Part};
    use tower::ServiceExt;

    use super::*;

    #[derive(Clone)]
    struct MockMessage {
        header: Header,
        plain: String,
    }

    #[derive(Clone)]
    struct MockMailboxState {
        expected_password: String,
        all_mail_hidden: bool,
        messages: Vec<MockMessage>,
        deleted_keys: Vec<String>,
        bodies_fetched: usize,
    }

    struct MockImapSource {
        state: Arc<Mutex<MockMailboxState>>,
    }

    impl ImapSource for MockImapSource {
        fn list_mailboxes(&mut self) -> EmailResult<Vec<MailboxInfo>> {
            let mb = self.examine_mailbox("[Gmail]/All Mail", FolderRole::All)?;
            Ok(vec![mb])
        }

        fn examine_mailbox(&mut self, name: &str, role: FolderRole) -> EmailResult<MailboxInfo> {
            let st = self.state.lock().expect("lock");
            if st.all_mail_hidden {
                return Err(EmailError::AllMailHidden);
            }
            let max_uid = st
                .messages
                .iter()
                .map(|m| m.header.location.uid)
                .max()
                .unwrap_or(0);
            Ok(MailboxInfo {
                name: name.to_owned(),
                uid_validity: 7001,
                uid_next: max_uid + 1,
                exists: st.messages.len() as u32,
                role,
                is_gmail_all_mail: true,
            })
        }

        fn scan_page(
            &mut self,
            _mb: &MailboxInfo,
            lo_uid: u32,
            hi_uid: u32,
        ) -> EmailResult<Vec<Header>> {
            let st = self.state.lock().expect("lock");
            if st.all_mail_hidden {
                return Err(EmailError::AllMailHidden);
            }
            Ok(st
                .messages
                .iter()
                .filter(|m| m.header.location.uid >= lo_uid && m.header.location.uid <= hi_uid)
                .map(|m| m.header.clone())
                .collect())
        }

        fn fetch_texts(
            &mut self,
            requests: &[(&Header, &Part)],
        ) -> EmailResult<Vec<Option<String>>> {
            let mut st = self.state.lock().expect("lock");
            if st.all_mail_hidden {
                return Err(EmailError::AllMailHidden);
            }
            st.bodies_fetched += requests.len();
            let by_uid: HashMap<u32, String> = st
                .messages
                .iter()
                .map(|m| (m.header.location.uid, m.plain.clone()))
                .collect();
            Ok(requests
                .iter()
                .map(|(h, _)| by_uid.get(&h.location.uid).cloned())
                .collect())
        }

        fn verify_live_messages(
            &mut self,
            _mailboxes: &[MailboxInfo],
            tracked: &[TrackedMessage],
            folder_cap_active: bool,
        ) -> EmailResult<HashMap<String, RemoteMessageStatus>> {
            if folder_cap_active {
                return Ok(HashMap::new());
            }
            let st = self.state.lock().expect("lock");
            if st.all_mail_hidden {
                return Err(EmailError::AllMailHidden);
            }
            let mut out = HashMap::new();
            for item in tracked {
                if st.deleted_keys.contains(&item.key) {
                    out.insert(item.key.clone(), RemoteMessageStatus::InProviderTrash);
                } else {
                    out.insert(item.key.clone(), RemoteMessageStatus::Live);
                }
            }
            Ok(out)
        }

        fn wire_audit(&self) -> WireAudit {
            WireAudit::default()
        }

        fn logout(&mut self) -> EmailResult<()> {
            Ok(())
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn make_header(
        uid: u32,
        gm_msgid: &str,
        from: &str,
        to: &str,
        subject: &str,
        sent_ms: i64,
        labels: &[&str],
        in_reply_to: Option<&str>,
    ) -> Header {
        Header {
            attachment_names_checked: true,
            key: format!("gmail:{gm_msgid}"),
            location: Location {
                mailbox: "[Gmail]/All Mail".to_owned(),
                uid_validity: 7001,
                uid,
            },
            gm_msgid: Some(gm_msgid.to_owned()),
            gm_thrid: Some("t1".to_owned()),
            message_id: Some(format!("<{gm_msgid}@example.test>")),
            in_reply_to: in_reply_to.into_iter().map(str::to_owned).collect(),
            references: Vec::new(),
            subject: Some(subject.to_owned()),
            from: vec![Addr {
                name: None,
                address: Some(from.to_owned()),
            }],
            to: vec![Addr {
                name: None,
                address: Some(to.to_owned()),
            }],
            cc: Vec::new(),
            date_ms: Some(sent_ms),
            internal_date_ms: Some(sent_ms),
            flags: vec!["\\Seen".to_owned()],
            labels: labels.iter().map(|s| (*s).to_owned()).collect(),
            list_id: None,
            auto_submitted: None,
            tree: Part {
                path: vec![1],
                mime: "text/plain".to_owned(),
                size: 64,
                charset: Some("utf-8".to_owned()),
                encoding: Some("7bit".to_owned()),
                ..Default::default()
            },
            size: 128,
            ..Default::default()
        }
    }

    async fn read_json(resp: Response) -> (StatusCode, Value) {
        let status = resp.status();
        let bytes = to_bytes(resp.into_body(), usize::MAX)
            .await
            .expect("body bytes");
        let val = serde_json::from_slice(&bytes).expect("valid JSON");
        (status, val)
    }

    async fn wait_until_idle(svc: &EmailService) {
        for _ in 0..200 {
            if !svc.is_busy() {
                return;
            }
            tokio::time::sleep(Duration::from_millis(15)).await;
        }
        panic!("email background task did not settle in time");
    }

    #[tokio::test]
    async fn background_email_sync_holds_its_original_target_until_retirement() {
        use solstone_core_journal_io::whole_journal_restore::{
            hold_target_for_restore, release_target_for_restore, wait_for_target_use_to_end,
        };
        use std::sync::mpsc;
        let directory = tempfile::tempdir().unwrap();
        let journal = directory.path().join("journal");
        std::fs::create_dir_all(journal.join("config")).unwrap();
        std::fs::write(journal.join("config/journal.json"), "{}").unwrap();
        store::write_credentials(
            &journal,
            Some(&store::Credentials {
                provider: "gmail".into(),
                account: "owner@example.invalid".into(),
                account_subject: None,
                username: None,
                app_password: "fixture".into(),
                auth_mode: AuthMode::Password,
                oauth_provider_id: None,
                oauth_issuer: None,
                host: None,
                port: None,
                tls_mode: None,
                ca_cert_pem: None,
                cert_sha256: None,
            }),
        )
        .unwrap();
        let (entered, opening) = mpsc::channel();
        let (release, blocked) = mpsc::channel();
        let blocked = Mutex::new(blocked);
        let svc = EmailService::with_opener(
            journal.clone(),
            Arc::new(move |_| {
                entered.send(()).unwrap();
                blocked
                    .lock()
                    .unwrap()
                    .recv_timeout(Duration::from_secs(5))
                    .unwrap();
                Err(EmailError::Cancelled)
            }),
        );
        assert!(spawn_background_sync_with_optional_source(&svc, None).unwrap());
        opening.recv_timeout(Duration::from_secs(5)).unwrap();
        hold_target_for_restore(&journal);
        assert!(store::is_cancel_requested(&journal));
        assert!(matches!(svc.begin_background(), Err(EmailError::Cancelled)));
        let (started, waiting) = mpsc::channel();
        let (drained, finished) = mpsc::channel();
        let target = journal.clone();
        let waiter = std::thread::spawn(move || {
            started.send(()).unwrap();
            wait_for_target_use_to_end(&target);
            drained.send(()).unwrap();
        });
        waiting.recv_timeout(Duration::from_secs(5)).unwrap();
        assert!(finished.recv_timeout(Duration::from_millis(75)).is_err());
        release.send(()).unwrap();
        finished.recv_timeout(Duration::from_secs(5)).unwrap();
        waiter.join().unwrap();
        release_target_for_restore(&journal);
        assert!(!svc.is_busy());
        std::fs::rename(&journal, directory.path().join("retired")).unwrap();
        std::fs::create_dir(&journal).unwrap();
        assert!(matches!(svc.begin_background(), Err(EmailError::Cancelled)));
    }

    #[tokio::test]
    async fn replacement_rejects_a_web_preopen_and_a_late_failure() {
        for scan in [true, false] {
            let tmp = crate::test_support::established_root();
            let root = tmp.path();
            let shared = Arc::new(Mutex::new(MockMailboxState {
                expected_password: String::new(),
                all_mail_hidden: false,
                messages: vec![],
                deleted_keys: vec![],
                bodies_fetched: 0,
            }));
            let mut src = MockImapSource { state: shared };
            let now = Timestamp::now();
            let install = |account, reader: &mut MockImapSource| {
                sync::connect_and_verify(root, account, "abcd1234efgh5678", reader, now).unwrap()
            };
            install("one@example.test", &mut src);
            let connection = MailboxConnection::current(root).unwrap();
            let switch = || {
                sync::disconnect(root, now).unwrap();
                install(
                    "two@example.test",
                    &mut MockImapSource {
                        state: Arc::clone(&src.state),
                    },
                );
                store::request_cancel(root).unwrap();
            };
            let (entered, opening) = std::sync::mpsc::channel();
            let (release, blocked) = std::sync::mpsc::channel();
            let blocked = Mutex::new(blocked);
            let svc = EmailService::with_opener(
                root.to_owned(),
                Arc::new(move |_| {
                    entered.send(()).unwrap();
                    blocked
                        .lock()
                        .unwrap()
                        .recv_timeout(Duration::from_secs(5))
                        .unwrap();
                    Err(EmailError::AuthFailed)
                }),
            );
            assert!(spawn_mailbox_work(&svc, None, scan).unwrap());
            opening.recv_timeout(Duration::from_secs(5)).unwrap();
            switch();
            release.send(()).unwrap();
            wait_until_idle(&svc).await;
            assert!(store::read_state(root).unwrap().attention_reason.is_none());
            assert!(spawn_mailbox_work(&svc, Some((Box::new(src), connection)), scan).unwrap());
            wait_until_idle(&svc).await;
            assert!(store::is_cancel_requested(root));
            assert!(!store::header_cache_path(root).exists());
            assert_eq!(
                store::read_account(root).unwrap().unwrap().account,
                "two@example.test"
            );
        }
    }

    #[tokio::test]
    async fn a_check_while_outlook_is_busy_asks_for_the_list_four_times() {
        use solstone_core_email::microsoft::{
            MemoryMicrosoftTokenStore, MicrosoftGraphSource, RetrySleeper, StoredMicrosoftTokens,
        };
        use std::sync::atomic::AtomicUsize;

        struct NoWait;
        impl RetrySleeper for NoWait {
            fn sleep(&self, _: Duration) {}
        }
        #[derive(Clone, Default)]
        struct BusyOutlook {
            lists: Arc<AtomicUsize>,
            busy: Arc<AtomicBool>,
        }
        impl OAuthHttpClient for BusyOutlook {
            fn send(&self, request: &HttpRequest) -> Result<HttpResponse, SsrfFetchError> {
                let (status, body) = if request.url.contains("/mailFolders/") {
                    (200, json!({"id": request.url}))
                } else {
                    assert!(request.url.contains("/me/messages?"), "{}", request.url);
                    self.lists.fetch_add(1, Ordering::SeqCst);
                    let busy = self.busy.load(Ordering::SeqCst);
                    (if busy { 503 } else { 200 }, json!({"value": []}))
                };
                Ok(HttpResponse {
                    status,
                    headers: Vec::new(),
                    body: body.to_string().into_bytes(),
                })
            }
        }

        let tmp = crate::test_support::established_root();
        let root = tmp.path().to_path_buf();
        let http = BusyOutlook::default();
        let (reader_http, reader_root) = (http.clone(), root.clone());
        let opened = Arc::new(AtomicUsize::new(0));
        let opens = Arc::clone(&opened);
        let opener: ImapOpener = Arc::new(move |_| {
            opens.fetch_add(1, Ordering::SeqCst);
            Ok(Box::new(MicrosoftGraphSource::with_dependencies(
                reader_http.clone(),
                MemoryMicrosoftTokenStore::new(Some(StoredMicrosoftTokens {
                    access_token: "access".into(),
                    refresh_token: Some("refresh".into()),
                    expires_at_ms: Some(Timestamp::now().as_millisecond() + 3_600_000),
                    account: "maya@outlook.com".into(),
                    subject: "subject".into(),
                })),
                &reader_root,
                "maya@outlook.com",
                "subject",
                MicrosoftClient {
                    id: "client".into(),
                },
                Arc::new(JwksCache::new()),
                Arc::new(NoWait),
            )?))
        });
        let cfg = ImapConnectionConfig::microsoft_graph("maya@outlook.com", "subject").unwrap();
        let mut source = opener(&cfg).unwrap();
        sync::connect_and_verify_config(&root, &cfg, source.as_mut(), Timestamp::now()).unwrap();
        let svc = EmailService::with_opener(root.clone(), opener);
        http.busy.store(true, Ordering::SeqCst);

        for scan_only in [true, false] {
            for preopened in [true, false] {
                let ready = preopened.then(|| {
                    let connection = MailboxConnection::current(&root).unwrap();
                    ((svc.opener)(&cfg).unwrap(), connection)
                });
                http.lists.store(0, Ordering::SeqCst);
                opened.store(0, Ordering::SeqCst);
                assert!(spawn_mailbox_work(&svc, ready, scan_only).unwrap());
                wait_until_idle(&svc).await;
                assert_eq!(http.lists.load(Ordering::SeqCst), 4);
                assert_eq!(opened.load(Ordering::SeqCst), usize::from(!preopened));
            }
        }
    }

    #[tokio::test]
    async fn run_deletion_counts_only_detached_segments() {
        for blocked in 0..=2 {
            let tmp = crate::test_support::established_root();
            let root = tmp.path();
            let svc = EmailService::with_opener(
                root.to_owned(),
                Arc::new(|_| panic!("local trash only")),
            );
            // A directory where the folder's lock belongs, so nothing can take it.
            std::fs::create_dir_all(root.join("streams/.source-folder.mutation.lock")).unwrap();
            let id = "email-test";
            let mut records = Vec::new();
            for i in 0..2 {
                let day = "20261203";
                let segment = format!("12000{i}_300");
                let rel = format!("{day}/import.email/{segment}");
                let dir = root.join("chronicle").join(&rel);
                std::fs::create_dir_all(&dir).unwrap();
                std::fs::write(dir.join("conversation_transcript.jsonl"), "{}\n").unwrap();
                if i < blocked {
                    // Moving a segment that holds this waits for the folder's lock.
                    let talents = dir.join("talents");
                    std::fs::create_dir(&talents).unwrap();
                    std::fs::write(talents.join("folder_activity.json"), "{}").unwrap();
                }
                records.push(store::LandedRecord {
                    copy_digest: None,
                    mailbox_id: None,
                    day: day.into(),
                    segment,
                    segment_rel: rel,
                    run_id: id.into(),
                    key: format!("m{i}"),
                    sha256: String::new(),
                    landed_at: Timestamp::now().to_string(),
                });
            }
            store::write_landed(root, &records).unwrap();
            store::write_runs(
                root,
                &[store::SyncRunRecord {
                    id: id.into(),
                    synced_at: Timestamp::now().to_string(),
                    range_label: None,
                    messages: 2,
                    segments: records.iter().map(|r| r.segment_rel.clone()).collect(),
                }],
            )
            .unwrap();
            let (status, result) = read_json(
                run_delete_execute(svc, AxumPath(id.into()), HeaderMap::new(), Bytes::new()).await,
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{result}");
            assert_eq!(result["failed_segments"], blocked, "{result}");
            assert_eq!(result["moved_segments"], 2 - blocked);
            assert_eq!(result["moved_messages"], 2 - blocked);
            assert_eq!(result["trash_ids"].as_array().unwrap().len(), 2 - blocked);
            assert_eq!(run_live_message_count(root, id).unwrap(), blocked);
        }
    }

    #[tokio::test]
    async fn full_http_lifecycle_connect_scan_choose_sync_trash_recover_rotate_disconnect() {
        let root = crate::test_support::established_root();
        let now_ms = Timestamp::now().as_millisecond();
        let recent_ms = now_ms - 3 * 86_400 * 1_000;
        let older_ms = now_ms - 120 * 86_400 * 1_000;

        let shared = Arc::new(Mutex::new(MockMailboxState {
            expected_password: "abcd efgh ijkl mnop".to_owned(),
            all_mail_hidden: false,
            deleted_keys: Vec::new(),
            bodies_fetched: 0,
            messages: vec![
                MockMessage {
                    header: make_header(
                        1,
                        "m-parent",
                        "sam@example.test",
                        "maya@example.test",
                        "Trailhead time",
                        recent_ms - 600_000,
                        &["\\Inbox"],
                        None,
                    ),
                    plain: "Meet at 7am by the south lot?".to_owned(),
                },
                MockMessage {
                    header: make_header(
                        2,
                        "m-reply",
                        "maya@example.test",
                        "sam@example.test",
                        "Re: Trailhead time",
                        recent_ms,
                        &["\\Sent"],
                        Some("<m-parent@example.test>"),
                    ),
                    plain: "Sounds good, see you at 7am.\n\nOn Mon Sam wrote:\n> Meet at 7am by the south lot?".to_owned(),
                },
                MockMessage {
                    header: make_header(
                        3,
                        "m-old-new",
                        "maya@example.test",
                        "pat@example.test",
                        "Summer cabin dates",
                        older_ms,
                        &["\\Sent"],
                        None,
                    ),
                    plain: "Let's hold the third weekend of July.".to_owned(),
                },
                MockMessage {
                    header: make_header(
                        4,
                        "m-draft",
                        "maya@example.test",
                        "pat@example.test",
                        "Half written",
                        recent_ms - 10_000,
                        &["\\Sent", "\\Draft"],
                        None,
                    ),
                    plain: "draft body never read".to_owned(),
                },
            ],
        }));

        let opener_state = Arc::clone(&shared);
        let opener: ImapOpener = Arc::new(move |cfg| {
            let st = opener_state.lock().expect("lock");
            let clean_expected: String = st
                .expected_password
                .chars()
                .filter(|c| !c.is_whitespace())
                .collect();
            let clean_got: String = cfg
                .password
                .chars()
                .filter(|c| !c.is_whitespace())
                .collect();
            if clean_got != clean_expected {
                return Err(EmailError::AuthFailed);
            }
            if st.all_mail_hidden {
                return Err(EmailError::AllMailHidden);
            }
            Ok(Box::new(MockImapSource {
                state: Arc::clone(&opener_state),
            }))
        });

        let svc = EmailService::with_opener(root.path().to_path_buf(), opener);
        let router = crate::routes_with_email_service(
            root.path().to_path_buf(),
            solstone_core_journal_io::LockOptions::default(),
            svc.clone(),
        );

        // 1. Fresh state is ready_to_set_up.
        let (st, body) = read_json(
            router
                .clone()
                .oneshot(
                    Request::get("/app/sources/api/email")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(body["source"], "email");
        assert_eq!(body["state"], "ready_to_set_up");
        assert_eq!(body["connected"], false);

        // 2. Wrong password fails with typed auth_failed and saves nothing.
        let (st, body) = read_json(
            router
                .clone()
                .oneshot(
                    Request::post("/app/sources/api/email/connect")
                        .header("content-type", "application/json")
                        .body(Body::from(
                            json!({
                                "provider": "gmail",
                                "email": "maya@example.test",
                                "app_password": "zzzz zzzz zzzz zzzz"
                            })
                            .to_string(),
                        ))
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::BAD_REQUEST);
        assert_eq!(body["code"], "auth_failed");
        assert!(store::read_credentials(root.path()).unwrap().is_none());

        // 3. Connect succeeds and completes header-only scan with 0 bodies fetched.
        let (st, body) = read_json(
            router
                .clone()
                .oneshot(
                    Request::post("/app/sources/api/email/connect")
                        .header("content-type", "application/json")
                        .body(Body::from(
                            json!({
                                "provider": "gmail",
                                "email": "maya@example.test",
                                "app_password": "abcd efgh ijkl mnop"
                            })
                            .to_string(),
                        ))
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(body["success"], true);
        wait_until_idle(&svc).await;
        assert_eq!(shared.lock().unwrap().bodies_fetched, 0);

        // Credentials must remain redacted from /app/settings/api/config.
        let (cfg_st, cfg_body) = read_json(
            router
                .clone()
                .oneshot(
                    Request::get("/app/settings/api/config")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(cfg_st, StatusCode::OK);
        assert!(cfg_body.get("email").is_none());
        assert!(!cfg_body.to_string().contains("abcdefghijklmnop"));

        // 4. Status is setting_up / awaiting_choice, and choice-preview reads 0 bodies.
        let (_, status_after_scan) = read_json(
            router
                .clone()
                .oneshot(
                    Request::get("/app/sources/api/email")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(status_after_scan["state"], "setting_up");
        assert_eq!(status_after_scan["phase"], "awaiting_choice");
        assert_eq!(status_after_scan["scan"]["bodies_read"], 0);
        assert_eq!(status_after_scan["accounting"]["sent_total"], 3);
        assert_eq!(status_after_scan["accounting"]["left_out"]["total"], 1);
        assert_eq!(status_after_scan["accounting"]["left_out"]["drafts"], 1);

        let (prev_st, prev_body) = read_json(
            router
                .clone()
                .oneshot(
                    Request::get("/app/sources/api/email/choice-preview?range=30d&types=replies,new_messages,forwards")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(prev_st, StatusCode::OK);
        assert_eq!(prev_body["selected_messages"], 1);
        assert_eq!(prev_body["ranges"]["30d"], 1);
        assert_eq!(prev_body["ranges"]["6m"], 2);
        assert_eq!(shared.lock().unwrap().bodies_fetched, 0);

        // 5. Empty types is refused cleanly.
        let (bad_st, bad_body) = read_json(
            router
                .clone()
                .oneshot(
                    Request::post("/app/sources/api/email/choice")
                        .header("content-type", "application/json")
                        .body(Body::from(
                            json!({ "range": "30d", "types": [] }).to_string(),
                        ))
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(bad_st, StatusCode::BAD_REQUEST);
        assert_eq!(bad_body["code"], "invalid_input");

        // 6. Save choice (30d) installs hourly sync:email schedule and lands 1 exchange.
        let (ch_st, ch_body) = read_json(
            router
                .clone()
                .oneshot(
                    Request::post("/app/sources/api/email/choice")
                        .header("content-type", "application/json")
                        .body(Body::from(
                            json!({ "range": "30d", "types": ["replies", "new_messages", "forwards"] }).to_string(),
                        ))
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(ch_st, StatusCode::OK);
        assert_eq!(ch_body["success"], true);
        wait_until_idle(&svc).await;

        let schedules: Value = serde_json::from_slice(
            &std::fs::read(root.path().join("config/schedules.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(schedules["sync:email"]["every"], "hourly");
        assert_eq!(
            schedules["sync:email"]["cmd"],
            json!([
                "solstone",
                "journal",
                "importer",
                "--sync",
                "email",
                "--save",
                "--scheduled"
            ])
        );

        let (_, steady) = read_json(
            router
                .clone()
                .oneshot(
                    Request::get("/app/sources/api/email")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(steady["state"], "on");
        assert_eq!(steady["accounting"]["in_journal"], 1);
        assert_eq!(steady["accounting"]["outside_choice"], 1);
        assert_eq!(steady["accounting"]["left_out"]["total"], 1);
        assert_eq!(steady["choice"]["covered_ranges"], json!(["30d"]));
        let run_id = steady["runs"][0]["id"].as_str().expect("run id").to_owned();
        assert!(root.path().join("streams/import.email.json").is_file());

        // 7. Per-run Trash preview + execute moves segment to Trash, then recover restores it.
        let (rp_st, rp_body) = read_json(
            router
                .clone()
                .oneshot(
                    Request::get(format!("/app/sources/api/email/runs/{run_id}/delete"))
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(rp_st, StatusCode::OK);
        assert_eq!(rp_body["messages"], 1);
        assert_eq!(rp_body["segments"], 1);

        let (rd_st, rd_body) = read_json(
            router
                .clone()
                .oneshot(
                    Request::delete(format!("/app/sources/api/email/runs/{run_id}"))
                        .header("content-type", "application/json")
                        .body(Body::from(
                            json!({ "erase": false, "backups": false }).to_string(),
                        ))
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(rd_st, StatusCode::OK);
        assert_eq!(rd_body["moved_segments"], 1);
        assert_eq!(rd_body["moved_messages"], 1);
        let trash_ids = rd_body["trash_ids"].as_array().expect("trash ids").clone();
        assert_eq!(trash_ids.len(), 1);

        // After Trash, accounting shows 0 in_journal and 1 removed_by_owner, and re-sync does NOT re-add it.
        let (_, after_trash) = read_json(
            router
                .clone()
                .oneshot(
                    Request::get("/app/sources/api/email")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(after_trash["accounting"]["in_journal"], 0);
        assert_eq!(after_trash["accounting"]["removed_by_owner"], 1);

        // Recover via standard Trash endpoint brings the exchange back.
        let (rec_st, _) = read_json(
            router
                .clone()
                .oneshot(
                    Request::post("/app/settings/api/trash/recover")
                        .header("content-type", "application/json")
                        .body(Body::from(json!({ "ids": trash_ids }).to_string()))
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(rec_st, StatusCode::OK);
        let (_, after_recover) = read_json(
            router
                .clone()
                .oneshot(
                    Request::get("/app/sources/api/email")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(after_recover["accounting"]["in_journal"], 1);
        assert_eq!(after_recover["accounting"]["removed_by_owner"], 0);

        // 8. Password revocation sets needs_attention; PUT /password clears it and resumes.
        shared.lock().unwrap().expected_password = "qwer tyui opas dfgh".to_owned();
        let (sync_st, _) = read_json(
            router
                .clone()
                .oneshot(
                    Request::post("/app/sources/api/email/sync")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(sync_st, StatusCode::OK);
        wait_until_idle(&svc).await;
        assert!(needs_attention(root.path()));

        let (_, attn) = read_json(
            router
                .clone()
                .oneshot(
                    Request::get("/app/sources/api/email")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(attn["state"], "needs_attention");
        assert_eq!(attn["attention_reason"], "password_rejected");

        let (pw_st, pw_body) = read_json(
            router
                .clone()
                .oneshot(
                    Request::put("/app/sources/api/email/password")
                        .header("content-type", "application/json")
                        .body(Body::from(
                            json!({ "app_password": "qwer tyui opas dfgh" }).to_string(),
                        ))
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(pw_st, StatusCode::OK);
        assert_eq!(pw_body["success"], true);
        wait_until_idle(&svc).await;
        assert!(!needs_attention(root.path()));

        // 9. Disconnect removes credentials + schedule while keeping landed exchange.
        let (dc_st, dc_body) = read_json(
            router
                .clone()
                .oneshot(
                    Request::delete("/app/sources/api/email")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(dc_st, StatusCode::OK);
        assert_eq!(dc_body["status"]["state"], "off");
        assert_eq!(dc_body["status"]["accounting"]["in_journal"], 1);
        assert!(store::read_credentials(root.path()).unwrap().is_none());
        let schedules_after: Value = serde_json::from_slice(
            &std::fs::read(root.path().join("config/schedules.json")).unwrap(),
        )
        .unwrap();
        assert!(schedules_after.get("sync:email").is_none());
    }

    #[tokio::test]
    async fn all_mail_hidden_recovers_via_sync_and_widen_untick_keeps_existing() {
        let root = crate::test_support::established_root();
        let now_ms = Timestamp::now().as_millisecond();
        let recent_ms = now_ms - 2 * 86_400 * 1_000;
        let older_ms = now_ms - 120 * 86_400 * 1_000;

        let shared = Arc::new(Mutex::new(MockMailboxState {
            expected_password: "abcd efgh ijkl mnop".to_owned(),
            all_mail_hidden: true,
            deleted_keys: Vec::new(),
            bodies_fetched: 0,
            messages: vec![
                MockMessage {
                    header: make_header(
                        1,
                        "m-recent-new",
                        "maya@example.test",
                        "sam@example.test",
                        "Recent update",
                        recent_ms,
                        &["\\Sent"],
                        None,
                    ),
                    plain: "Quick check-in from today.".to_owned(),
                },
                MockMessage {
                    header: make_header(
                        2,
                        "m-older-fwd",
                        "maya@example.test",
                        "pat@example.test",
                        "Fwd: Flight itinerary",
                        older_ms,
                        &["\\Sent"],
                        None,
                    ),
                    plain: "Sharing our booking.\n\n---------- Forwarded message ---------\nFrom: Airline\nFlight 42 departs at 9am.".to_owned(),
                },
            ],
        }));

        let opener_state = Arc::clone(&shared);
        let opener: ImapOpener = Arc::new(move |_cfg| {
            let st = opener_state.lock().expect("lock");
            if st.all_mail_hidden {
                return Err(EmailError::AllMailHidden);
            }
            Ok(Box::new(MockImapSource {
                state: Arc::clone(&opener_state),
            }))
        });

        let svc = EmailService::with_opener(root.path().to_path_buf(), opener);
        let router = crate::routes_with_email_service(
            root.path().to_path_buf(),
            solstone_core_journal_io::LockOptions::default(),
            svc.clone(),
        );

        // Connect fails with all_mail_hidden when All Mail is hidden.
        let (st, body) = read_json(
            router
                .clone()
                .oneshot(
                    Request::post("/app/sources/api/email/connect")
                        .header("content-type", "application/json")
                        .body(Body::from(
                            json!({
                                "email": "maya@example.test",
                                "app_password": "abcd efgh ijkl mnop"
                            })
                            .to_string(),
                        ))
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::BAD_REQUEST);
        assert_eq!(body["code"], "all_mail_hidden");

        // Enable All Mail -> connect -> scan -> choose 30d (lands 1).
        shared.lock().unwrap().all_mail_hidden = false;
        let (st, _) = read_json(
            router
                .clone()
                .oneshot(
                    Request::post("/app/sources/api/email/connect")
                        .header("content-type", "application/json")
                        .body(Body::from(
                            json!({
                                "email": "maya@example.test",
                                "app_password": "abcd efgh ijkl mnop"
                            })
                            .to_string(),
                        ))
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        wait_until_idle(&svc).await;

        let (st, _) = read_json(
            router
                .clone()
                .oneshot(
                    Request::post("/app/sources/api/email/choice")
                        .header("content-type", "application/json")
                        .body(Body::from(
                            json!({ "range": "30d", "types": ["replies", "new_messages", "forwards"] }).to_string(),
                        ))
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        wait_until_idle(&svc).await;

        // Hide All Mail later -> manual sync sets needs_attention(all_mail_hidden).
        shared.lock().unwrap().all_mail_hidden = true;
        let _ = router
            .clone()
            .oneshot(
                Request::post("/app/sources/api/email/sync")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        wait_until_idle(&svc).await;
        let (_, hidden_st) = read_json(
            router
                .clone()
                .oneshot(
                    Request::get("/app/sources/api/email")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(hidden_st["state"], "needs_attention");
        assert_eq!(hidden_st["attention_reason"], "all_mail_hidden");

        // Re-enable All Mail -> POST /sync ("try again") clears needs_attention without password change.
        shared.lock().unwrap().all_mail_hidden = false;
        let _ = router
            .clone()
            .oneshot(
                Request::post("/app/sources/api/email/sync")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        wait_until_idle(&svc).await;
        let (_, recovered) = read_json(
            router
                .clone()
                .oneshot(
                    Request::get("/app/sources/api/email")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(recovered["state"], "on");
        assert!(recovered.get("attention_reason").is_none());

        // Widen to 6m while unticking new_messages: keeps already-landed recent new message AND adds older forward!
        let (st, _) = read_json(
            router
                .clone()
                .oneshot(
                    Request::post("/app/sources/api/email/choice")
                        .header("content-type", "application/json")
                        .body(Body::from(
                            json!({ "range": "6m", "types": ["replies", "forwards"] }).to_string(),
                        ))
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        wait_until_idle(&svc).await;
        let (_, widened) = read_json(
            router
                .clone()
                .oneshot(
                    Request::get("/app/sources/api/email")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(widened["accounting"]["in_journal"], 2);
        assert_eq!(widened["choice"]["covered_ranges"], json!(["30d", "6m"]));

        // choice-preview returns earliest_month and covered_ranges directly without status_snapshot.
        let (pv_st, pv_body) = read_json(
            router
                .clone()
                .oneshot(
                    Request::get("/app/sources/api/email/choice-preview?range=all&types=replies,new_messages,forwards")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(pv_st, StatusCode::OK);
        assert_eq!(pv_body["covered_ranges"], json!(["30d", "6m"]));
        assert!(pv_body["earliest_month"].as_str().is_some());

        // Stale "fetching" on disk reconciles to "steady" when no worker is live.
        let mut stale = store::read_state(root.path()).unwrap();
        stale.fetching_active = true;
        stale.phase = "fetching".to_owned();
        store::write_state(root.path(), &stale).unwrap();
        let (_, reconciled) = read_json(
            router
                .clone()
                .oneshot(
                    Request::get("/app/sources/api/email")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(reconciled["phase"], "steady");
        assert_eq!(reconciled["syncing"], false);
        assert_eq!(reconciled["sync"]["active"], false);

        // Moving one landed message to provider Trash and triggering POST /sync
        // removes it immediately (no journal Trash item) and updates accounting.
        {
            let mut st = shared.lock().unwrap();
            st.messages.retain(|m| m.header.key != "gmail:m-recent-new");
            st.deleted_keys.push("gmail:m-recent-new".to_owned());
        }
        let (sync_st, _) = read_json(
            router
                .clone()
                .oneshot(
                    Request::post("/app/sources/api/email/sync")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(sync_st, StatusCode::OK);
        wait_until_idle(&svc).await;
        let (_, after_del) = read_json(
            router
                .clone()
                .oneshot(
                    Request::get("/app/sources/api/email")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(after_del["accounting"]["in_journal"], 1);
        assert!(solstone_core_trash::list(root.path()).unwrap().is_empty());
    }

    #[tokio::test]
    async fn generic_imap_connect_loopback_pin_redaction_and_password_rotation() {
        let root = crate::test_support::established_root();
        let now_ms = Timestamp::now().as_millisecond();
        let seen_cfgs: Arc<Mutex<Vec<ImapConnectionConfig>>> = Arc::new(Mutex::new(Vec::new()));
        let expected_fp = "a1".repeat(32);

        let sent_hdr = Header {
            attachment_names_checked: true,
            key: "mid:imap-1".to_owned(),
            location: Location {
                mailbox: "Sent".to_owned(),
                uid_validity: 55,
                uid: 1,
            },
            mailbox_role: solstone_core_email::folders::FolderRole::Sent,
            message_id: Some("imap-1@example.org".to_owned()),
            subject: Some("Bridge check".to_owned()),
            from: vec![Addr {
                name: None,
                address: Some("maya@example.org".to_owned()),
            }],
            to: vec![Addr {
                name: None,
                address: Some("sam@example.org".to_owned()),
            }],
            date_ms: Some(now_ms - 60_000),
            internal_date_ms: Some(now_ms - 60_000),
            flags: vec!["\\Seen".to_owned()],
            labels: vec!["\\Sent".to_owned()],
            tree: Part {
                path: vec![1],
                mime: "text/plain".to_owned(),
                size: 32,
                charset: Some("utf-8".to_owned()),
                encoding: Some("7bit".to_owned()),
                ..Default::default()
            },
            size: 64,
            ..Default::default()
        };

        struct GenericImapMock {
            sent: Header,
        }
        impl ImapSource for GenericImapMock {
            fn list_mailboxes(&mut self) -> EmailResult<Vec<MailboxInfo>> {
                Ok(vec![self.examine_mailbox("Sent", FolderRole::Sent)?])
            }
            fn examine_mailbox(
                &mut self,
                name: &str,
                role: FolderRole,
            ) -> EmailResult<MailboxInfo> {
                Ok(MailboxInfo {
                    name: name.to_owned(),
                    uid_validity: 55,
                    uid_next: 2,
                    exists: 1,
                    role,
                    is_gmail_all_mail: false,
                })
            }
            fn scan_page(
                &mut self,
                _mb: &MailboxInfo,
                lo_uid: u32,
                hi_uid: u32,
            ) -> EmailResult<Vec<Header>> {
                if self.sent.location.uid >= lo_uid && self.sent.location.uid <= hi_uid {
                    Ok(vec![self.sent.clone()])
                } else {
                    Ok(Vec::new())
                }
            }
            fn fetch_texts(
                &mut self,
                requests: &[(&Header, &Part)],
            ) -> EmailResult<Vec<Option<String>>> {
                Ok(requests
                    .iter()
                    .map(|_| Some("Bridge body".to_owned()))
                    .collect())
            }
            fn wire_audit(&self) -> WireAudit {
                WireAudit::default()
            }
            fn logout(&mut self) -> EmailResult<()> {
                Ok(())
            }
        }

        let seen_clone = Arc::clone(&seen_cfgs);
        let fp_clone = expected_fp.clone();
        let opener: ImapOpener = Arc::new(move |cfg| {
            seen_clone.lock().unwrap().push(cfg.clone());
            if cfg.host == "127.0.0.1" && cfg.cert_sha256.as_deref() != Some(fp_clone.as_str()) {
                return Err(EmailError::TlsUntrustedCert {
                    fingerprint: fp_clone.clone(),
                    detail: "self-signed".into(),
                });
            }
            Ok(Box::new(GenericImapMock {
                sent: sent_hdr.clone(),
            }))
        });

        let svc = EmailService::with_opener(root.path().to_path_buf(), opener);
        let router = crate::routes_with_email_service(
            root.path().to_path_buf(),
            solstone_core_journal_io::LockOptions::default(),
            svc.clone(),
        );

        // 1. Remote host with cert_sha256 is refused upfront.
        let (st, body) = read_json(
            router
                .clone()
                .oneshot(
                    Request::post("/app/sources/api/email/connect")
                        .header("content-type", "application/json")
                        .body(Body::from(
                            json!({
                                "provider": "imap",
                                "email": "maya@example.org",
                                "password": "ab-cd \"café\"",
                                "host": "imap.example.org",
                                "port": 993,
                                "tls_mode": "implicit_tls",
                                "cert_sha256": expected_fp
                            })
                            .to_string(),
                        ))
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::BAD_REQUEST);
        assert_eq!(body["code"], "invalid_input");

        // 2. Loopback without pin returns tls_untrusted_cert + fingerprint.
        let (st, body) = read_json(
            router
                .clone()
                .oneshot(
                    Request::post("/app/sources/api/email/connect")
                        .header("content-type", "application/json")
                        .body(Body::from(
                            json!({
                                "provider": "imap",
                                "email": "maya@example.org",
                                "username": "jdoe",
                                "password": "ab-cd \"café\"",
                                "host": "127.0.0.1",
                                "port": 1143,
                                "tls_mode": "starttls",
                                "sent_folder_override": "Sent",
                                "extra_owner_aliases": ["maya@work.org"]
                            })
                            .to_string(),
                        ))
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::BAD_REQUEST);
        assert_eq!(body["code"], "tls_untrusted_cert");
        assert_eq!(body["fingerprint"], expected_fp);
        assert_eq!(body["loopback"], true);

        // 3. Retry with cert_sha256 connects, preserves hyphenated/UTF-8 password & non-email username.
        let (st, body) = read_json(
            router
                .clone()
                .oneshot(
                    Request::post("/app/sources/api/email/connect")
                        .header("content-type", "application/json")
                        .body(Body::from(
                            json!({
                                "provider": "imap",
                                "email": "maya@example.org",
                                "username": "jdoe",
                                "password": "ab-cd \"café\"",
                                "host": "127.0.0.1",
                                "port": 1143,
                                "tls_mode": "starttls",
                                "cert_sha256": expected_fp,
                                "sent_folder_override": "Sent",
                                "extra_owner_aliases": ["maya@work.org"]
                            })
                            .to_string(),
                        ))
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(body["status"]["provider"], "imap");
        assert_eq!(body["status"]["host"], "127.0.0.1");
        assert_eq!(body["status"]["port"], 1143);
        assert_eq!(body["status"]["tls_mode"], "starttls");
        wait_until_idle(&svc).await;

        let last_cfg = seen_cfgs.lock().unwrap().last().unwrap().clone();
        assert_eq!(last_cfg.username, "jdoe");
        assert_eq!(last_cfg.password, "ab-cd \"café\"");

        // 4. /app/settings/api/config redacts password and cert_sha256 completely.
        let (cfg_st, cfg_body) = read_json(
            router
                .clone()
                .oneshot(
                    Request::get("/app/settings/api/config")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(cfg_st, StatusCode::OK);
        assert!(cfg_body.get("email").is_none());
        let cfg_text = cfg_body.to_string();
        assert!(!cfg_text.contains("ab-cd"));
        assert!(!cfg_text.contains(&expected_fp));

        // 5. PUT /password on imap preserves hyphens/spaces/UTF-8 and keeps pinned cert.
        let (pw_st, pw_body) = read_json(
            router
                .clone()
                .oneshot(
                    Request::put("/app/sources/api/email/password")
                        .header("content-type", "application/json")
                        .body(Body::from(
                            json!({ "password": "new-pass-with-hyphens café" }).to_string(),
                        ))
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(pw_st, StatusCode::OK);
        assert_eq!(pw_body["success"], true);
        wait_until_idle(&svc).await;

        let rotated_cfg = seen_cfgs.lock().unwrap().last().unwrap().clone();
        assert_eq!(rotated_cfg.password, "new-pass-with-hyphens café");
        assert_eq!(
            rotated_cfg.cert_sha256.as_deref(),
            Some(expected_fp.as_str())
        );
        assert_eq!(rotated_cfg.host, "127.0.0.1");
    }

    #[tokio::test]
    async fn late_paste_reports_listener_success_without_restarting_scan() {
        let (status, body) = read_json(ended_oauth_response(EmailOAuthOutcome::SignedIn)).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["success"], true);
        assert_eq!(body["scan_started"], false);
        assert!(body["status"].is_null());
        assert_eq!(
            ended_oauth_response(EmailOAuthOutcome::Cancelled).status(),
            StatusCode::GONE
        );
    }

    #[tokio::test]
    async fn discover_and_oauth_cancel_routes_handle_presets_and_validation() {
        let dir = tempfile::TempDir::new().unwrap();
        let opener: ImapOpener = Arc::new(|_| Err(EmailError::NotConnected));
        let discoverer: EmailDiscoverer =
            Arc::new(solstone_core_email::discovery::discover_email_with_options);
        let svc =
            EmailService::with_opener(dir.path().to_path_buf(), opener).with_discoverer(discoverer);
        let router = routes_with_service(svc);

        // 1. Tier 0 Fastmail -> oauth_and_password
        let (st, body) = read_json(
            router
                .clone()
                .oneshot(
                    Request::post("/app/sources/api/email/discover")
                        .header("content-type", "application/json")
                        .body(Body::from(
                            json!({ "email": "maya@fastmail.com" }).to_string(),
                        ))
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(body["kind"], "oauth_and_password");
        assert_eq!(body["provider_id"], "fastmail");
        assert_eq!(body["oauth"]["issuer"], "https://api.fastmail.com");
        assert_eq!(body["oauth"]["read_write_scope"], true);

        // 2. Spectrum -> honest unsupported notice (rustls)
        let (st2, body2) = read_json(
            router
                .clone()
                .oneshot(
                    Request::post("/app/sources/api/email/discover")
                        .header("content-type", "application/json")
                        .body(Body::from(
                            json!({ "email": "sam@spectrum.net" }).to_string(),
                        ))
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(st2, StatusCode::OK);
        assert_eq!(body2["kind"], "unsupported");
        assert_eq!(body2["unsupported_reason"], "spectrum_legacy_tls");

        // 3. Proton -> local Bridge preset on 127.0.0.1:1143 STARTTLS
        let (st3, body3) = read_json(
            router
                .clone()
                .oneshot(
                    Request::post("/app/sources/api/email/discover")
                        .header("content-type", "application/json")
                        .body(Body::from(json!({ "email": "sam@proton.me" }).to_string()))
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(st3, StatusCode::OK);
        assert_eq!(body3["kind"], "proton_bridge");
        assert_eq!(body3["imap"]["host"], "127.0.0.1");
        assert_eq!(body3["imap"]["port"], 1143);
        assert_eq!(body3["imap"]["tls_mode"], "starttls");

        // 4. Invalid email address -> 400 invalid_input
        let (st4, body4) = read_json(
            router
                .clone()
                .oneshot(
                    Request::post("/app/sources/api/email/discover")
                        .header("content-type", "application/json")
                        .body(Body::from(json!({ "email": "not-an-email" }).to_string()))
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(st4, StatusCode::BAD_REQUEST);
        assert_eq!(body4["code"], "invalid_input");

        // 5. OAuth cancel succeeds cleanly and unknown attempt reports expired.
        let (st5, body5) = read_json(
            router
                .clone()
                .oneshot(
                    Request::post("/app/sources/api/email/oauth/cancel")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(st5, StatusCode::OK);
        assert_eq!(body5["success"], true);

        let (st6, body6) = read_json(
            router
                .oneshot(
                    Request::get("/app/sources/api/email/oauth/status/nonexistent")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(st6, StatusCode::OK);
        assert_eq!(body6["state"], "expired");

        // 6. parse_oauth_begin_request accepts both `broker_redirect_uri` and `redirect_uri`.
        let req_broker = parse_oauth_begin_request(&json!({
            "email": "maya@fastmail.com",
            "issuer": "https://api.fastmail.com",
            "host": "imap.fastmail.com",
            "broker_redirect_uri": "app.solstone:/callback"
        }))
        .unwrap();
        assert_eq!(
            req_broker.broker_redirect_uri.as_deref(),
            Some("app.solstone:/callback")
        );
        let req_alias = parse_oauth_begin_request(&json!({
            "email": "maya@fastmail.com",
            "issuer": "https://api.fastmail.com",
            "host": "imap.fastmail.com",
            "redirect_uri": "http://127.0.0.1:43210/callback"
        }))
        .unwrap();
        assert_eq!(
            req_alias.broker_redirect_uri.as_deref(),
            Some("http://127.0.0.1:43210/callback")
        );
    }

    // ---- Sign in with Google -------------------------------------------

    const GOOGLE_ACCOUNT: &str = "maya@example.test";
    const APP_PASSWORD: &str = "abcd efgh ijkl mnop";

    /// Google's token endpoint and Gmail profile, scripted.
    struct ScriptedGoogle {
        mailbox: Arc<Mutex<MockMailboxState>>,
        withdrawals: Arc<Mutex<Vec<String>>>,
        account: String,
    }

    impl OAuthHttpClient for ScriptedGoogle {
        fn send(
            &self,
            request: &solstone_core_oauth::ssrf::HttpRequest,
        ) -> std::result::Result<
            solstone_core_oauth::ssrf::HttpResponse,
            solstone_core_oauth::ssrf::SsrfFetchError,
        > {
            if request.url.contains("/messages?") && self.mailbox.lock().unwrap().all_mail_hidden {
                return Ok(solstone_core_oauth::ssrf::HttpResponse {
                    status: 403,
                    headers: vec![],
                    body: vec![],
                });
            }
            if request.url == solstone_core_email::gmail::REVOKE_URL {
                assert_eq!(request.method.as_str(), "POST");
                self.withdrawals
                    .lock()
                    .unwrap()
                    .push(String::from_utf8(request.body.clone().unwrap()).unwrap());
            }
            let body = if request
                .url
                .starts_with(solstone_core_email::gmail::TOKEN_URL)
            {
                json!({
                    "access_token": "access-1",
                    "refresh_token": "refresh-1",
                    "expires_in": 3600,
                    "scope": solstone_core_email::gmail::GMAIL_READONLY_SCOPE,
                    "token_type": "Bearer",
                })
            } else if request.url.contains("/messages?") {
                json!({"resultSizeEstimate": 0})
            } else {
                json!({"emailAddress": self.account})
            };
            Ok(solstone_core_oauth::ssrf::HttpResponse {
                status: 200,
                headers: Vec::new(),
                body: body.to_string().into_bytes(),
            })
        }
    }

    fn google_client() -> GoogleClient {
        GoogleClient {
            id: "client.apps.googleusercontent.com".into(),
            secret: None,
        }
    }

    struct GoogleMailbox {
        withdrawals: Arc<Mutex<Vec<String>>>,
        root: tempfile::TempDir,
        svc: EmailService,
        router: Router,
        shared: Arc<Mutex<MockMailboxState>>,
        modes: Arc<Mutex<Vec<AuthMode>>>,
    }

    /// A Gmail mailbox whose reader accepts the app password over IMAP and
    /// a kept Google sign-in through the Gmail API.
    fn google_mailbox() -> GoogleMailbox {
        let root = crate::test_support::established_root();
        let now_ms = Timestamp::now().as_millisecond();
        let shared = Arc::new(Mutex::new(MockMailboxState {
            expected_password: APP_PASSWORD.to_owned(),
            all_mail_hidden: false,
            deleted_keys: Vec::new(),
            bodies_fetched: 0,
            messages: vec![
                MockMessage {
                    header: make_header(
                        1,
                        "g-parent",
                        "sam@example.test",
                        GOOGLE_ACCOUNT,
                        "Trailhead time",
                        now_ms - 86_400_000,
                        &["\\Inbox"],
                        None,
                    ),
                    plain: "Meet at 7am?".to_owned(),
                },
                MockMessage {
                    header: make_header(
                        2,
                        "g-reply",
                        GOOGLE_ACCOUNT,
                        "sam@example.test",
                        "Re: Trailhead time",
                        now_ms - 80_000_000,
                        &["\\Sent"],
                        Some("<g-parent@example.test>"),
                    ),
                    plain: "Sounds good.".to_owned(),
                },
            ],
        }));
        let modes = Arc::new(Mutex::new(Vec::new()));
        let opener_state = Arc::clone(&shared);
        let opener_modes = Arc::clone(&modes);
        let opener_root = root.path().to_path_buf();
        let opener: ImapOpener = Arc::new(move |cfg| {
            opener_modes.lock().unwrap().push(cfg.auth_mode);
            if cfg.auth_mode.is_gmail_api() {
                solstone_core_email::sign_in::require(&opener_root, cfg.auth_mode)?;
            } else {
                let expected = opener_state
                    .lock()
                    .unwrap()
                    .expected_password
                    .replace(' ', "");
                if cfg.password.replace(' ', "") != expected {
                    return Err(EmailError::AuthFailed);
                }
            }
            Ok(Box::new(MockImapSource {
                state: Arc::clone(&opener_state),
            }))
        });
        let withdrawals = Arc::default();
        let svc = EmailService::with_opener(root.path().to_path_buf(), opener).with_google(
            google_client(),
            Arc::new(ScriptedGoogle {
                mailbox: shared.clone(),
                withdrawals: Arc::clone(&withdrawals),
                account: GOOGLE_ACCOUNT.into(),
            }),
        );
        let router = crate::routes_with_email_service(
            root.path().to_path_buf(),
            solstone_core_journal_io::LockOptions::default(),
            svc.clone(),
        );
        GoogleMailbox {
            root,
            withdrawals,
            svc,
            router,
            shared,
            modes,
        }
    }

    impl GoogleMailbox {
        fn path(&self) -> &Path {
            self.root.path()
        }

        async fn send(&self, mut request: Request<Body>) -> (StatusCode, Value) {
            if request.extensions().get::<AccessBasis>().is_none() {
                request.extensions_mut().insert(AccessBasis::Localhost);
            }
            read_json(self.router.clone().oneshot(request).await.unwrap()).await
        }

        async fn send_as(
            &self,
            basis: AccessBasis,
            mut request: Request<Body>,
        ) -> (StatusCode, Value) {
            request.extensions_mut().insert(basis);
            read_json(self.router.clone().oneshot(request).await.unwrap()).await
        }

        async fn connect_with_app_password(&self) {
            let (st, _) = self
                .send(
                    Request::post("/app/sources/api/email/connect")
                        .header("content-type", "application/json")
                        .body(Body::from(
                            json!({
                                "provider": "gmail",
                                "email": GOOGLE_ACCOUNT,
                                "app_password": APP_PASSWORD,
                            })
                            .to_string(),
                        ))
                        .unwrap(),
                )
                .await;
            assert_eq!(st, StatusCode::OK);
            wait_until_idle(&self.svc).await;
            sync::save_choice(
                self.path(),
                RangePreset::All,
                MessageType::ALL.to_vec(),
                Timestamp::now(),
                &store::journal_timezone(self.path()),
            )
            .unwrap();
        }

        fn sign_in_held(&self) -> bool {
            CustodyGmailTokenStore::new(self.path())
                .load()
                .unwrap()
                .is_some()
        }

        fn choice_bytes(&self) -> Vec<u8> {
            std::fs::read(store::config_dir(self.path()).join("choice.json")).unwrap()
        }
    }

    fn keep_gmail_sign_in(
        svc: &EmailService,
        purpose: GmailSignInPurpose,
        granted: GrantedGmailSignIn,
    ) -> Result<(bool, Value), GmailSignInFailure> {
        let original = expected_gmail_account(&svc.root, purpose).unwrap();
        install_gmail_sign_in(svc, purpose, original.as_deref(), granted, None)
    }

    fn granted(account: &str) -> GrantedGmailSignIn {
        GrantedGmailSignIn {
            account: account.into(),
            tokens: solstone_core_email::gmail::StoredGmailTokens {
                access_token: "access-1".into(),
                refresh_token: Some("refresh-1".into()),
                expires_at_ms: Some(i64::MAX / 4),
                account: account.into(),
            },
        }
    }

    #[tokio::test]
    async fn stale_dashboard_cannot_preview_save_or_schedule_a_replacement() {
        let mailbox = google_mailbox();
        mailbox.connect_with_app_password().await;
        let prior = store::read_account(mailbox.path())
            .unwrap()
            .unwrap()
            .connected_at;
        mailbox.connect_with_app_password().await;
        let before = mailbox.choice_bytes();
        let count = mailbox.modes.lock().unwrap().len();
        let (preview, _) = mailbox
            .send(
                Request::get(format!(
                    "/app/sources/api/email/choice-preview?range=none&connection={prior}"
                ))
                .body(Body::empty())
                .unwrap(),
            )
            .await;
        let (save, _) = mailbox
            .send(
                Request::post("/app/sources/api/email/choice")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({"range":"none","types":["replies"],"connection":prior}).to_string(),
                    ))
                    .unwrap(),
            )
            .await;
        wait_until_idle(&mailbox.svc).await;
        assert!(
            !preview.is_success() && !save.is_success(),
            "{preview} {save}"
        );
        assert_eq!(before, mailbox.choice_bytes());
        assert_eq!(count, mailbox.modes.lock().unwrap().len());
    }

    #[tokio::test]
    async fn installed_mailbox_can_retry_a_failed_schedule() {
        let mailbox = google_mailbox();
        mailbox.connect_with_app_password().await;
        let root = mailbox.path();
        let path = root.join("config/schedules.json");
        if path.is_file() {
            std::fs::remove_file(&path).unwrap();
        }
        std::fs::create_dir(&path).unwrap();
        {
            let _lock = store::hold_sync_lock(root).unwrap();
            assert!(!start_installed_mailbox(&mailbox.svc));
        }
        let status = snapshot_value(&mailbox.svc).unwrap();
        assert_eq!(status["connected"], true);
        assert_eq!(status["attention_reason"], "storage");
        // The durable reader set the unreadable schedule aside.
        assert!(!path.exists());
        let reply = trigger_sync(mailbox.svc.clone()).await;
        assert_eq!(reply.status(), StatusCode::OK);
        wait_until_idle(&mailbox.svc).await;
        let schedule: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        assert_eq!(schedule["sync:email"]["every"], "hourly");
        assert!(store::read_state(root).unwrap().attention_reason.is_none());
    }

    #[tokio::test]
    async fn stale_password_never_opens_a_replacement_mailbox() {
        let mailbox = google_mailbox();
        mailbox.connect_with_app_password().await;
        let count = mailbox.modes.lock().unwrap().len();
        let (status, _) = mailbox
            .send(
                Request::put("/app/sources/api/email/password")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({"app_password":APP_PASSWORD,"connection":"old"}).to_string(),
                    ))
                    .unwrap(),
            )
            .await;
        assert!(!status.is_success());
        assert_eq!(count, mailbox.modes.lock().unwrap().len());
    }

    #[tokio::test]
    async fn switching_an_app_password_to_google_keeps_the_choice_and_shows_one_receipt() {
        let mailbox = google_mailbox();
        mailbox.connect_with_app_password().await;
        let choice_before = mailbox.choice_bytes();
        let landed_before = store::read_landed(mailbox.path()).unwrap();

        let (_, status) = keep_gmail_sign_in(
            &mailbox.svc,
            GmailSignInPurpose::Switch,
            granted(GOOGLE_ACCOUNT),
        )
        .unwrap();
        assert_eq!(status["auth_mode"], "gmail_api");
        assert_eq!(status["gmail_switch_receipt"], true);
        wait_until_idle(&mailbox.svc).await;

        let creds = store::read_credentials(mailbox.path()).unwrap().unwrap();
        assert!(creds.auth_mode.is_gmail_api());
        assert!(creds.app_password.is_empty());
        assert!(mailbox.sign_in_held());
        assert_eq!(mailbox.choice_bytes(), choice_before);
        assert!(store::read_landed(mailbox.path()).unwrap().len() >= landed_before.len());
        assert_eq!(
            mailbox.modes.lock().unwrap().last(),
            Some(&AuthMode::GmailApi)
        );

        let (_, again) = mailbox
            .send(
                Request::get("/app/sources/api/email")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await;
        assert_eq!(again["gmail_switch_receipt"], false);
        assert_eq!(again["gmail_sign_in_offered"], true);
        assert_eq!(again["auth_mode"], "gmail_api");
        assert!(again["attention_reason"].is_null());
        assert_eq!(again["sign_in_custody"]["tier"], "hardware");
    }

    #[tokio::test]
    async fn a_different_google_account_is_refused_before_anything_changes() {
        let mailbox = google_mailbox();
        mailbox.connect_with_app_password().await;
        let choice_before = mailbox.choice_bytes();
        let creds_before = store::read_credentials(mailbox.path()).unwrap().unwrap();

        let failure = keep_gmail_sign_in(
            &mailbox.svc,
            GmailSignInPurpose::Switch,
            granted("someone@example.test"),
        )
        .unwrap_err();
        assert_eq!(failure.code(), "account_mismatch");
        let (st, body) = read_json(gmail_failure_response(&failure)).await;
        assert_eq!(st, StatusCode::CONFLICT);
        assert_eq!(body["code"], "account_mismatch");
        assert_eq!(body["expected"], GOOGLE_ACCOUNT);
        assert_eq!(body["actual"], "someone@example.test");

        let creds = store::read_credentials(mailbox.path()).unwrap().unwrap();
        assert!(creds.auth_mode.is_password());
        assert_eq!(creds.app_password, creds_before.app_password);
        assert_eq!(mailbox.choice_bytes(), choice_before);
        assert!(!mailbox.sign_in_held());
        assert!(!mailbox.path().join("config/gmail-sign-in.json").exists());
        assert_eq!(
            snapshot_value(&mailbox.svc).unwrap()["gmail_switch_receipt"],
            false
        );
        assert_eq!(*mailbox.withdrawals.lock().unwrap(), ["token=refresh-1"]);
    }

    #[tokio::test]
    async fn a_google_read_that_fails_keeps_the_app_password_and_forgets_the_sign_in() {
        let mailbox = google_mailbox();
        mailbox.connect_with_app_password().await;
        mailbox.shared.lock().unwrap().all_mail_hidden = true;
        let failure = keep_gmail_sign_in(
            &mailbox.svc,
            GmailSignInPurpose::Switch,
            granted(GOOGLE_ACCOUNT),
        )
        .unwrap_err();
        assert_eq!(failure.outcome, GmailSignInOutcome::VerifyFailed);
        assert_eq!(failure.code(), "gmail_sign_in_stopped");
        let creds = store::read_credentials(mailbox.path()).unwrap().unwrap();
        assert!(creds.auth_mode.is_password());
        assert!(!creds.app_password.is_empty());
        assert!(!mailbox.sign_in_held());
        assert_eq!(*mailbox.withdrawals.lock().unwrap(), ["token=refresh-1"]);
    }

    #[cfg(feature = "full-tests")]
    #[derive(Clone, Default)]
    struct RecoveryGoogle {
        failed_lists: Arc<std::sync::atomic::AtomicUsize>,
        bodies: Arc<std::sync::atomic::AtomicUsize>,
    }

    #[cfg(feature = "full-tests")]
    impl OAuthHttpClient for RecoveryGoogle {
        fn send(
            &self,
            request: &solstone_core_oauth::ssrf::HttpRequest,
        ) -> Result<
            solstone_core_oauth::ssrf::HttpResponse,
            solstone_core_oauth::ssrf::SsrfFetchError,
        > {
            use solstone_core_email::gmail::classify_request;
            let verb = classify_request(request.method.as_str(), &request.url).unwrap();
            assert_eq!(request.method.as_str(), "GET", "unexpected {verb}");
            let auth = &request
                .headers
                .iter()
                .find(|(name, _)| name.eq_ignore_ascii_case("authorization"))
                .unwrap()
                .1;
            if auth == "Bearer candidate" {
                assert_eq!(verb, "GET messages.list");
                self.failed_lists.fetch_add(1, Ordering::SeqCst);
                return Ok(solstone_core_oauth::ssrf::HttpResponse {
                    status: 503,
                    headers: vec![],
                    body: vec![],
                });
            }
            assert_eq!(auth, "Bearer access-1");
            let body = match verb {
                "GET messages.list" => json!({"messages":[{"id":"a1"},{"id":"a2"}]}),
                "GET messages.structure" | "GET messages.get" | "GET messages.labels" => {
                    let reply = request.url.contains("/a2?");
                    let (from, to, id) = if reply {
                        (GOOGLE_ACCOUNT, "sam@example.test", "reply")
                    } else {
                        ("sam@example.test", GOOGLE_ACCOUNT, "parent")
                    };
                    let mut headers = vec![
                        ("From", from),
                        ("To", to),
                        ("Subject", "Trailhead"),
                        (
                            "Message-ID",
                            if reply {
                                "<reply@example.test>"
                            } else {
                                "<parent@example.test>"
                            },
                        ),
                    ];
                    if reply {
                        headers.push(("In-Reply-To", "<parent@example.test>"));
                    }
                    let mut row = json!({"threadId":"b1","labelIds":[if reply {"SENT"} else {"INBOX"}],
                        "internalDate":(Timestamp::now().as_millisecond()-if reply {1000}else{2000}).to_string()});
                    if verb == "GET messages.get" {
                        let mut raw = headers
                            .iter()
                            .map(|(k, v)| format!("{k}: {v}\r\n"))
                            .collect::<String>();
                        raw.push_str(&format!("\r\nMeet at seven. {id}"));
                        row["raw"] = json!(solstone_core_oauth::base64_url_no_pad(raw.as_bytes()));
                        self.bodies.fetch_add(1, Ordering::SeqCst);
                    } else {
                        row["payload"] = json!({"mimeType":"text/plain","body":{"size":20},
                            "headers":headers.iter().map(|(k,v)| json!({"name":k,"value":v})).collect::<Vec<_>>()});
                    }
                    row
                }
                _ => panic!("unexpected {verb}"),
            };
            Ok(solstone_core_oauth::ssrf::HttpResponse {
                status: 200,
                headers: vec![],
                body: body.to_string().into_bytes(),
            })
        }
    }

    #[cfg(feature = "full-tests")]
    #[tokio::test]
    async fn gmail_failed_reconnect_keeps_local_access_and_syncs_without_consent() {
        use solstone_core_email::gmail::GmailApiSource;
        let mut mailbox = google_mailbox();
        mailbox.shared.lock().unwrap().messages.clear();
        keep_gmail_sign_in(
            &mailbox.svc,
            GmailSignInPurpose::Connect,
            granted(GOOGLE_ACCOUNT),
        )
        .unwrap();
        wait_until_idle(&mailbox.svc).await;
        let root = mailbox.path().to_path_buf();
        let zone = store::journal_timezone(&root);
        sync::save_choice(
            &root,
            RangePreset::All,
            MessageType::ALL.to_vec(),
            Timestamp::now(),
            &zone,
        )
        .unwrap();
        let before = mailbox.choice_bytes();
        let http = RecoveryGoogle::default();
        let reader_http = http.clone();
        let path = root.clone();
        mailbox.svc.opener = Arc::new(move |cfg| {
            Ok(Box::new(GmailApiSource::new(
                reader_http.clone(),
                CustodyGmailTokenStore::new(&path),
                &path,
                &cfg.account,
                google_client(),
            )?))
        });
        mailbox.svc.google.http = Arc::new(http.clone());
        let mut candidate = granted(GOOGLE_ACCOUNT);
        candidate.tokens.access_token = "candidate".into();
        candidate.tokens.refresh_token = Some("new-refresh".into());
        let failure =
            keep_gmail_sign_in(&mailbox.svc, GmailSignInPurpose::Reconnect, candidate).unwrap_err();
        assert_eq!(failure.outcome, GmailSignInOutcome::VerifyFailed);
        assert_eq!(http.failed_lists.load(Ordering::SeqCst), 3);
        let held = CustodyGmailTokenStore::new(&root).load().unwrap().unwrap();
        assert_eq!(held.access_token, "access-1");
        assert_eq!(held.refresh_token.as_deref(), Some("refresh-1"));
        assert_eq!(mailbox.choice_bytes(), before);
        assert!(store::read_state(&root).unwrap().attention_reason.is_none());
        let credentials = store::read_credentials(&root).unwrap().unwrap();
        let cfg = ImapConnectionConfig::from_credentials(
            &credentials,
            store::read_account(&root).unwrap().as_ref(),
        )
        .unwrap();
        let mut source = (mailbox.svc.opener)(&cfg).unwrap();
        let report = sync::run_sync(
            &root,
            source.as_mut(),
            Timestamp::now(),
            &zone,
            sync::SyncOptions::default(),
        )
        .unwrap();
        assert!(http.bodies.load(Ordering::SeqCst) > 0);
        assert!(report.landed_messages > 0);
        assert!(
            store::read_landed(&root)
                .unwrap()
                .iter()
                .any(|row| row.key == "gm:162")
        );
    }

    #[tokio::test]
    async fn late_google_reconnect_cannot_undo_a_password_switch_at_the_same_address() {
        let mailbox = google_mailbox();
        keep_gmail_sign_in(
            &mailbox.svc,
            GmailSignInPurpose::Connect,
            granted(GOOGLE_ACCOUNT),
        )
        .unwrap();
        wait_until_idle(&mailbox.svc).await;
        let purpose = GmailSignInPurpose::Reconnect;
        let original = expected_gmail_account(mailbox.path(), purpose).unwrap();
        mailbox.connect_with_app_password().await;
        let failure = install_gmail_sign_in(
            &mailbox.svc,
            purpose,
            original.as_deref(),
            granted(GOOGLE_ACCOUNT),
            None,
        )
        .unwrap_err();
        assert_eq!(failure.code(), "busy");
        assert!(!mailbox.sign_in_held());
        assert!(
            store::read_credentials(mailbox.path())
                .unwrap()
                .unwrap()
                .auth_mode
                .is_password()
        );
    }

    #[tokio::test]
    async fn cancelled_google_callback_after_exchange_cannot_replace_the_kept_sign_in() {
        let _lock = GMAIL_ROUTE_LOCK.lock().await;
        gmail_sign_in::cancel_active_attempt();
        let mailbox = google_mailbox();
        keep_gmail_sign_in(
            &mailbox.svc,
            GmailSignInPurpose::Connect,
            granted(GOOGLE_ACCOUNT),
        )
        .unwrap();
        wait_until_idle(&mailbox.svc).await;
        let purpose = GmailSignInPurpose::Reconnect;
        let original = Some(GOOGLE_ACCOUNT);
        let client = google_client();
        let attempt = gmail_sign_in::begin_brokered_for_owner(
            &client,
            purpose,
            original,
            None,
            "http://127.0.0.1:49152/callback",
            None,
        )
        .unwrap();
        let callback = format!(
            "{}?code=code&state={}",
            attempt.redirect_uri, attempt.expected_state
        );
        let mut candidate = gmail_sign_in::receive_and_exchange(
            mailbox.svc.google.http.as_ref(),
            &client,
            &attempt,
            Some(&callback),
            Duration::from_secs(1),
            &CallbackCopy::english(),
            |_, _, _| panic!("unexpected discard"),
        )
        .unwrap();
        candidate.tokens.access_token = "cancelled".into();
        gmail_sign_in::cancel_active_attempt();
        let failure =
            install_gmail_sign_in(&mailbox.svc, purpose, original, candidate, Some(&attempt))
                .unwrap_err();
        assert_eq!(failure.outcome, GmailSignInOutcome::Cancelled);
        assert_eq!(
            CustodyGmailTokenStore::new(mailbox.path())
                .load()
                .unwrap()
                .unwrap()
                .access_token,
            "access-1"
        );
        assert!(mailbox.withdrawals.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn replacing_a_google_mailbox_releases_only_the_discarded_grant() {
        let mailbox = google_mailbox();
        let purpose = GmailSignInPurpose::Connect;
        keep_gmail_sign_in(&mailbox.svc, purpose, granted(GOOGLE_ACCOUNT)).unwrap();
        wait_until_idle(&mailbox.svc).await;
        let custody = CustodyGmailTokenStore::new(mailbox.path());
        let other = || {
            let mut grant = granted("second@example.test");
            grant.tokens.refresh_token = Some("second".into());
            grant
        };
        let stale =
            install_gmail_sign_in(&mailbox.svc, purpose, None, granted(GOOGLE_ACCOUNT), None)
                .unwrap_err();
        assert_eq!(stale.outcome, GmailSignInOutcome::Busy);
        assert!(mailbox.withdrawals.lock().unwrap().is_empty());
        let stale = install_gmail_sign_in(&mailbox.svc, purpose, None, other(), None).unwrap_err();
        assert_eq!(stale.outcome, GmailSignInOutcome::Busy);
        mailbox.shared.lock().unwrap().all_mail_hidden = true;
        let failed = keep_gmail_sign_in(&mailbox.svc, purpose, other()).unwrap_err();
        assert_eq!(failed.code(), "gmail_sign_in_stopped");
        assert_eq!(custody.load().unwrap().unwrap().account, GOOGLE_ACCOUNT);
        assert_eq!(
            store::read_credentials(mailbox.path())
                .unwrap()
                .unwrap()
                .account,
            GOOGLE_ACCOUNT
        );
        assert_eq!(
            *mailbox.withdrawals.lock().unwrap(),
            ["token=second", "token=second"]
        );
        mailbox.shared.lock().unwrap().all_mail_hidden = false;
        keep_gmail_sign_in(&mailbox.svc, purpose, other()).unwrap();
        wait_until_idle(&mailbox.svc).await;
        assert_eq!(
            custody.load().unwrap().unwrap().account,
            "second@example.test"
        );
        assert_eq!(
            *mailbox.withdrawals.lock().unwrap(),
            ["token=second", "token=second", "token=refresh-1"]
        );
    }

    #[tokio::test]
    async fn google_replacement_restores_choice_when_decisions_cannot_be_removed() {
        let mailbox = google_mailbox();
        mailbox.connect_with_app_password().await;
        let choice = mailbox.choice_bytes();
        let decisions = store::decisions_path(mailbox.path());
        if decisions.is_file() {
            std::fs::remove_file(&decisions).unwrap();
        }
        std::fs::create_dir(&decisions).unwrap();
        assert!(
            keep_gmail_sign_in(
                &mailbox.svc,
                GmailSignInPurpose::Connect,
                granted("second@example.test")
            )
            .is_err()
        );
        assert_eq!(mailbox.choice_bytes(), choice);
        assert!(!mailbox.sign_in_held());
        assert_eq!(
            store::read_credentials(mailbox.path())
                .unwrap()
                .unwrap()
                .account,
            GOOGLE_ACCOUNT
        );
    }

    #[tokio::test]
    async fn a_late_state_error_does_not_withdraw_the_google_mailbox_already_saved() {
        let _lock = GMAIL_ROUTE_LOCK.lock().await;
        gmail_sign_in::cancel_active_attempt();
        let mailbox = google_mailbox();
        let purpose = GmailSignInPurpose::Connect;
        keep_gmail_sign_in(&mailbox.svc, purpose, granted(GOOGLE_ACCOUNT)).unwrap();
        wait_until_idle(&mailbox.svc).await;
        let path = mailbox.path().join("config/email/state.json");
        std::fs::remove_file(&path).unwrap();
        std::fs::create_dir(path).unwrap();
        let mut next = granted("second@example.test");
        next.tokens.refresh_token = Some("second".into());
        let original = Some(GOOGLE_ACCOUNT);
        let attempt = gmail_sign_in::begin_brokered_for_owner(
            &google_client(),
            purpose,
            original,
            None,
            "http://127.0.0.1:49152/callback",
            None,
        )
        .unwrap();
        let failed = install_gmail_sign_in(&mailbox.svc, purpose, original, next, Some(&attempt))
            .unwrap_err();
        gmail_sign_in::cancel_active_attempt();
        let polled = gmail_sign_in::attempt_status(&attempt.attempt_id);
        assert_eq!(polled.reason, Some(failed.outcome));
        assert_eq!(polled.error_code, failed.error_code);
        assert_eq!(
            store::read_credentials(mailbox.path())
                .unwrap()
                .unwrap()
                .account,
            "second@example.test"
        );
        assert_eq!(
            CustodyGmailTokenStore::new(mailbox.path())
                .load()
                .unwrap()
                .unwrap()
                .account,
            "second@example.test"
        );
        assert_eq!(*mailbox.withdrawals.lock().unwrap(), ["token=refresh-1"]);
    }

    #[tokio::test]
    async fn google_switch_reports_schedule_failure_after_keeping_verified_credentials() {
        let _lock = GMAIL_ROUTE_LOCK.lock().await;
        gmail_sign_in::cancel_active_attempt();
        let mailbox = google_mailbox();
        mailbox.connect_with_app_password().await;
        let path = mailbox.path().join("config/schedules.json");
        if path.is_file() {
            std::fs::remove_file(&path).unwrap();
        }
        std::fs::create_dir(path).unwrap();
        let purpose = GmailSignInPurpose::Switch;
        let original = Some(GOOGLE_ACCOUNT);
        let attempt = gmail_sign_in::begin_brokered_for_owner(
            &google_client(),
            purpose,
            original,
            None,
            "http://127.0.0.1:49152/callback",
            None,
        )
        .unwrap();
        let failed = install_gmail_sign_in(
            &mailbox.svc,
            purpose,
            original,
            granted(GOOGLE_ACCOUNT),
            Some(&attempt),
        )
        .unwrap_err();
        assert_eq!(failed.outcome, GmailSignInOutcome::Storage);
        assert!(mailbox.sign_in_held());
        assert!(mailbox.withdrawals.lock().unwrap().is_empty());
        let polled = gmail_sign_in::attempt_status(&attempt.attempt_id);
        assert_eq!(polled.reason, Some(failed.outcome));
        assert_eq!(polled.error_code, failed.error_code);
    }

    #[tokio::test]
    async fn signing_a_stopped_google_mailbox_in_again_clears_its_attention() {
        let mailbox = google_mailbox();
        keep_gmail_sign_in(
            &mailbox.svc,
            GmailSignInPurpose::Connect,
            granted(GOOGLE_ACCOUNT),
        )
        .unwrap();
        wait_until_idle(&mailbox.svc).await;
        sync::record_attention(mailbox.path(), "gmail_sign_in_stopped").unwrap();
        assert_eq!(
            snapshot_value(&mailbox.svc).unwrap()["attention_reason"],
            "gmail_sign_in_stopped"
        );

        let failure = keep_gmail_sign_in(
            &mailbox.svc,
            GmailSignInPurpose::Reconnect,
            granted("someone@example.test"),
        )
        .unwrap_err();
        assert_eq!(failure.code(), "account_mismatch");
        assert_eq!(
            store::read_state(mailbox.path())
                .unwrap()
                .attention_reason
                .as_deref(),
            Some("gmail_sign_in_stopped")
        );

        let (_, status) = keep_gmail_sign_in(
            &mailbox.svc,
            GmailSignInPurpose::Reconnect,
            granted(GOOGLE_ACCOUNT),
        )
        .unwrap();
        wait_until_idle(&mailbox.svc).await;
        assert!(status["attention_reason"].is_null());
        assert_eq!(status["gmail_switch_receipt"], false);
        assert!(mailbox.sign_in_held());
        assert_eq!(*mailbox.withdrawals.lock().unwrap(), ["token=refresh-1"]);
    }

    #[tokio::test]
    async fn a_google_mailbox_whose_sign_in_is_gone_asks_for_a_fresh_one() {
        let mailbox = google_mailbox();
        keep_gmail_sign_in(
            &mailbox.svc,
            GmailSignInPurpose::Connect,
            granted(GOOGLE_ACCOUNT),
        )
        .unwrap();
        wait_until_idle(&mailbox.svc).await;
        // A restored or moved journal: the sealed sign-in is here, its key is not.
        std::fs::remove_file(mailbox.path().join(solstone_core_sign_in_custody::KEY_FILE)).unwrap();
        mailbox.shared.lock().unwrap().all_mail_hidden = true;
        let failed = keep_gmail_sign_in(
            &mailbox.svc,
            GmailSignInPurpose::Reconnect,
            granted(GOOGLE_ACCOUNT),
        )
        .unwrap_err();
        assert_eq!(failed.outcome, GmailSignInOutcome::VerifyFailed);
        assert!(mailbox.withdrawals.lock().unwrap().is_empty());
        let snap = snapshot_value(&mailbox.svc).unwrap();
        assert_eq!(snap["attention_reason"], "gmail_sign_in_needed");
        assert!(needs_attention(mailbox.path()));
        assert!(spawn_background_sync_with_optional_source(&mailbox.svc, None).unwrap());
        wait_until_idle(&mailbox.svc).await;
        // A missed open must still show the actionable reason, without
        // persisting a stale child observation that prevents later recovery.
        assert_eq!(
            snapshot_value(&mailbox.svc).unwrap()["attention_reason"],
            "gmail_sign_in_needed"
        );
        assert!(needs_attention(mailbox.path()));
        assert!(
            store::read_state(mailbox.path())
                .unwrap()
                .attention_reason
                .is_none()
        );
        let (st, _) = mailbox
            .send(
                Request::delete("/app/sources/api/email")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await;
        assert_eq!(st, StatusCode::OK);
        assert!(mailbox.withdrawals.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn an_app_password_recovers_a_stopped_google_mailbox_over_imap() {
        let mailbox = google_mailbox();
        keep_gmail_sign_in(
            &mailbox.svc,
            GmailSignInPurpose::Connect,
            granted(GOOGLE_ACCOUNT),
        )
        .unwrap();
        wait_until_idle(&mailbox.svc).await;
        sync::record_attention(mailbox.path(), "gmail_sign_in_stopped").unwrap();

        let (st, body) = mailbox
            .send(
                Request::put("/app/sources/api/email/password")
                    .header("content-type", "application/json")
                    .body(Body::from(json!({"password": APP_PASSWORD}).to_string()))
                    .unwrap(),
            )
            .await;
        assert_eq!(st, StatusCode::OK, "{body}");
        wait_until_idle(&mailbox.svc).await;
        assert_eq!(
            mailbox.modes.lock().unwrap().last(),
            Some(&AuthMode::Password)
        );
        let creds = store::read_credentials(mailbox.path()).unwrap().unwrap();
        assert!(creds.auth_mode.is_password());
        assert!(!mailbox.sign_in_held());
        assert!(!mailbox.path().join("config/gmail-sign-in.json").exists());
        assert!(body["status"]["attention_reason"].is_null());
        assert_eq!(body["status"]["auth_mode"], "password");
        assert_eq!(*mailbox.withdrawals.lock().unwrap(), ["token=refresh-1"]);
    }

    #[tokio::test]
    async fn disconnecting_a_google_mailbox_forgets_its_sign_in() {
        let mailbox = google_mailbox();
        keep_gmail_sign_in(
            &mailbox.svc,
            GmailSignInPurpose::Connect,
            granted(GOOGLE_ACCOUNT),
        )
        .unwrap();
        wait_until_idle(&mailbox.svc).await;
        assert!(mailbox.sign_in_held());
        let (st, _) = mailbox
            .send(
                Request::delete("/app/sources/api/email")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await;
        assert_eq!(st, StatusCode::OK);
        assert!(!mailbox.sign_in_held());
        assert!(!mailbox.path().join("config/gmail-sign-in.json").exists());
        assert_eq!(*mailbox.withdrawals.lock().unwrap(), ["token=refresh-1"]);
    }

    #[tokio::test]
    async fn sign_in_with_google_starts_only_where_offered_and_for_a_fitting_mailbox() {
        let root = crate::test_support::established_root();
        let plain = EmailService::with_opener(
            root.path().to_path_buf(),
            Arc::new(|_| Err(EmailError::Cancelled)),
        );
        let start = |purpose: Value| {
            Request::post("/app/sources/api/email/gmail/start")
                .extension(AccessBasis::Localhost)
                .header("content-type", "application/json")
                .body(Body::from(purpose.to_string()))
                .unwrap()
        };
        let router = crate::routes_with_email_service(
            root.path().to_path_buf(),
            solstone_core_journal_io::LockOptions::default(),
            plain.clone(),
        );
        if !solstone_core_email::gmail::compiled_sign_in_offered() {
            let (st, body) = read_json(
                router
                    .clone()
                    .oneshot(start(json!({"purpose": "connect"})))
                    .await
                    .unwrap(),
            )
            .await;
            assert_eq!(st, StatusCode::FORBIDDEN);
            assert_eq!(body["code"], "gmail_sign_in_unavailable");
        }

        let mailbox = google_mailbox();
        let (st, body) = mailbox.send(start(json!({}))).await;
        assert_eq!(st, StatusCode::BAD_REQUEST);
        assert_eq!(body["code"], "invalid_input");
        let (st, body) = mailbox.send(start(json!({"purpose": "switch"}))).await;
        assert_eq!(st, StatusCode::BAD_REQUEST);
        assert_eq!(body["code"], "not_connected");

        keep_gmail_sign_in(
            &mailbox.svc,
            GmailSignInPurpose::Connect,
            granted(GOOGLE_ACCOUNT),
        )
        .unwrap();
        wait_until_idle(&mailbox.svc).await;
        let (st, body) = mailbox.send(start(json!({"purpose": "switch"}))).await;
        assert_eq!(st, StatusCode::BAD_REQUEST);
        assert_eq!(body["code"], "invalid_input");
    }

    #[tokio::test]
    async fn a_recovered_mailbox_syncs_the_missed_reply_once_without_a_new_sign_in() {
        let mailbox = google_mailbox();
        let reply = mailbox.shared.lock().unwrap().messages.pop().unwrap();
        assert!(!recover_sign_in(&mailbox.svc, true).unwrap());
        keep_gmail_sign_in(
            &mailbox.svc,
            GmailSignInPurpose::Connect,
            granted(GOOGLE_ACCOUNT),
        )
        .unwrap();
        wait_until_idle(&mailbox.svc).await;
        // No choice yet: the hourly sync waits for one, as the scheduled child does.
        assert!(!recover_sign_in(&mailbox.svc, true).unwrap());
        sync::save_choice(
            mailbox.path(),
            RangePreset::All,
            MessageType::ALL.to_vec(),
            Timestamp::now(),
            &store::journal_timezone(mailbox.path()),
        )
        .unwrap();
        let marker = mailbox.path().join(".test-locked-keyring");
        std::fs::write(&marker, b"").unwrap();
        assert!(!recover_sign_in(&mailbox.svc, false).unwrap());
        mailbox.shared.lock().unwrap().messages.push(reply);
        assert!(matches!(
            sync::sync_live_email(mailbox.path(), true, false),
            Err(EmailError::SignInStoreUnavailable)
        ));
        assert!(recover_sign_in(&mailbox.svc, false).unwrap());
        assert!(store::read_landed(mailbox.path()).unwrap().is_empty());
        mark_keyring_seen(mailbox.path()).unwrap();
        assert!(!recover_sign_in(&mailbox.svc, false).unwrap());
        std::fs::remove_file(marker).unwrap();
        let opens = mailbox.modes.lock().unwrap().len();
        for _ in 0..2 {
            assert!(!recover_sign_in(&mailbox.svc, false).unwrap());
            wait_until_idle(&mailbox.svc).await;
            let landed = store::read_landed(mailbox.path()).unwrap();
            assert_eq!(landed.len(), 1);
            assert_eq!(landed[0].key, "gmail:g-reply");
            assert_eq!(mailbox.modes.lock().unwrap().len(), opens + 1);
            assert!(!store::read_state(mailbox.path()).unwrap().missed_for_lock);
        }

        let password = google_mailbox();
        password.connect_with_app_password().await;
        assert!(!recover_sign_in(&password.svc, true).unwrap());
    }

    /// The page's whole route: start, paste Google's callback address,
    /// poll. Binds the loopback callback port, so it runs with `full-tests`.
    #[cfg(feature = "full-tests")]
    #[tokio::test]
    async fn the_page_signs_in_with_google_by_pasting_the_callback_address() {
        let _lock = GMAIL_ROUTE_LOCK.lock().await;
        gmail_sign_in::cancel_active_attempt();
        let mailbox = google_mailbox();
        let (st, started) = mailbox
            .send(
                Request::post("/app/sources/api/email/gmail/start")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({"purpose": "connect", "email": GOOGLE_ACCOUNT}).to_string(),
                    ))
                    .unwrap(),
            )
            .await;
        assert_eq!(st, StatusCode::OK, "{started}");
        let attempt_id = started["attempt_id"].as_str().unwrap().to_owned();
        let authorize = started["authorize_url"].as_str().unwrap();
        assert!(authorize.contains("gmail.readonly"));
        assert!(authorize.contains("login_hint="));
        let (_, pending) = mailbox
            .send(
                Request::get(format!("/app/sources/api/email/gmail/status/{attempt_id}"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await;
        assert_eq!(pending["state"], "pending");

        let callback = format!(
            "{}?code=code-1&state={}",
            started["redirect_uri"].as_str().unwrap(),
            started["expected_state"].as_str().unwrap()
        );
        let (st, finished) = mailbox
            .send(
                Request::post(format!("/app/sources/api/email/gmail/finish/{attempt_id}"))
                    .header("content-type", "application/json")
                    .body(Body::from(json!({"callback_url": callback}).to_string()))
                    .unwrap(),
            )
            .await;
        assert_eq!(st, StatusCode::OK, "{finished}");
        assert_eq!(finished["success"], true);
        assert_eq!(finished["status"]["auth_mode"], "gmail_api");
        wait_until_idle(&mailbox.svc).await;

        let (_, done) = mailbox
            .send(
                Request::get(format!("/app/sources/api/email/gmail/status/{attempt_id}"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await;
        assert_eq!(done["state"], "signed_in", "{done}");
        assert_eq!(done["status"]["connected"], true);
        assert!(mailbox.sign_in_held());

        let (_, cancelled) = mailbox
            .send(
                Request::post("/app/sources/api/email/gmail/cancel")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await;
        assert_eq!(cancelled["success"], true);
    }

    static GMAIL_ROUTE_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

    fn linked_device(letter: &str) -> AccessBasis {
        use solstone_core_convey_http::identity::{Carrier, LinkedDeviceCid};
        let cid = format!("sha256:{}", letter.repeat(64));
        AccessBasis::LinkedDevice {
            carrier: Carrier::Direct,
            cid: LinkedDeviceCid::try_from(cid.as_str()).unwrap(),
            leaf_spki: vec![],
        }
    }

    fn pairing_peer() -> AccessBasis {
        use solstone_core_convey_http::identity::Carrier;
        AccessBasis::PairingPeer {
            carrier: Carrier::Direct,
        }
    }

    struct CapturingGoogle {
        account: String,
        token_bodies: Arc<Mutex<Vec<String>>>,
    }

    impl OAuthHttpClient for CapturingGoogle {
        fn send(
            &self,
            request: &solstone_core_oauth::ssrf::HttpRequest,
        ) -> std::result::Result<
            solstone_core_oauth::ssrf::HttpResponse,
            solstone_core_oauth::ssrf::SsrfFetchError,
        > {
            let body = if request
                .url
                .starts_with(solstone_core_email::gmail::TOKEN_URL)
            {
                if let Some(raw) = request.body.as_deref() {
                    self.token_bodies
                        .lock()
                        .unwrap()
                        .push(String::from_utf8_lossy(raw).into_owned());
                }
                json!({
                    "access_token": "access-broker",
                    "refresh_token": "refresh-broker",
                    "expires_in": 3600,
                    "scope": solstone_core_email::gmail::GMAIL_READONLY_SCOPE,
                    "token_type": "Bearer",
                })
            } else if request.url.contains("/messages?") {
                json!({"resultSizeEstimate": 0})
            } else {
                json!({"emailAddress": self.account})
            };
            Ok(solstone_core_oauth::ssrf::HttpResponse {
                status: 200,
                headers: Vec::new(),
                body: body.to_string().into_bytes(),
            })
        }
    }

    fn google_mailbox_with_account(account: &str) -> (GoogleMailbox, Arc<Mutex<Vec<String>>>) {
        let mut mailbox = google_mailbox();
        let token_bodies = Arc::new(Mutex::new(Vec::new()));
        let svc = mailbox.svc.clone().with_google(
            google_client(),
            Arc::new(CapturingGoogle {
                account: account.to_owned(),
                token_bodies: Arc::clone(&token_bodies),
            }),
        );
        let router = crate::routes_with_email_service(
            mailbox.path().to_path_buf(),
            solstone_core_journal_io::LockOptions::default(),
            svc.clone(),
        );
        mailbox.svc = svc;
        mailbox.router = router;
        (mailbox, token_bodies)
    }

    #[tokio::test]
    async fn gmail_brokered_round_trip_denial_and_invalid_redirect_preserve_attempt() {
        let _lock = GMAIL_ROUTE_LOCK.lock().await;
        gmail_sign_in::cancel_active_attempt();

        let (mailbox, token_bodies) = google_mailbox_with_account(GOOGLE_ACCOUNT);
        let dev_a = linked_device("a");
        let redirect = "http://127.0.0.1:49152/callback";
        let encoded = "redirect_uri=http%3A%2F%2F127.0.0.1%3A49152%2Fcallback";

        let (st, started) = mailbox
            .send_as(
                dev_a.clone(),
                Request::post("/app/sources/api/email/gmail/start")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({"purpose": "connect", "broker_redirect_uri": redirect}).to_string(),
                    ))
                    .unwrap(),
            )
            .await;
        assert_eq!(st, StatusCode::OK, "{started}");
        assert_eq!(started["redirect_uri"], redirect);
        assert!(started["authorize_url"].as_str().unwrap().contains(encoded));
        let attempt_id = started["attempt_id"].as_str().unwrap().to_owned();
        let state_tok = started["expected_state"].as_str().unwrap().to_owned();
        let dev_a_cid = format!("sha256:{}", "a".repeat(64));
        let active =
            gmail_sign_in::active_attempt_named_for_owner(&attempt_id, Some(&dev_a_cid)).unwrap();
        assert!(active.listener.is_none());

        // Every invalid broker_redirect_uri returns 400 invalid_redirect_uri without disturbing active attempt.
        for bad in [
            json!("app.solstone:/callback"),
            json!("https://evil.example/callback"),
            json!(""),
            json!("   "),
            json!(" http://127.0.0.1:49152/callback "),
            json!(true),
            json!(123),
            json!({}),
        ] {
            let (st, body) = mailbox
                .send_as(
                    dev_a.clone(),
                    Request::post("/app/sources/api/email/gmail/start")
                        .header("content-type", "application/json")
                        .body(Body::from(
                            json!({"purpose": "connect", "broker_redirect_uri": bad}).to_string(),
                        ))
                        .unwrap(),
                )
                .await;
            assert_eq!(st, StatusCode::BAD_REQUEST, "bad={bad}: {body}");
            assert_eq!(body["code"], "invalid_redirect_uri", "bad={bad}: {body}");
        }

        // Wrong-state callback does not consume active attempt.
        let (st, wrong) = mailbox
            .send_as(
                dev_a.clone(),
                Request::post(format!("/app/sources/api/email/gmail/finish/{attempt_id}"))
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({"callback_url": format!("{redirect}?code=c1&state=wrong")})
                            .to_string(),
                    ))
                    .unwrap(),
            )
            .await;
        assert_eq!(st, StatusCode::BAD_REQUEST, "{wrong}");
        assert_eq!(wrong["code"], "callback_invalid");

        // Matching callback succeeds, sends brokered redirect_uri to /token, and persists tokens.
        let (st, finished) = mailbox
            .send_as(
                dev_a.clone(),
                Request::post(format!("/app/sources/api/email/gmail/finish/{attempt_id}"))
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({"callback_url": format!("{redirect}?code=c1&state={state_tok}")})
                            .to_string(),
                    ))
                    .unwrap(),
            )
            .await;
        assert_eq!(st, StatusCode::OK, "{finished}");
        assert_eq!(finished["success"], true);
        wait_until_idle(&mailbox.svc).await;
        assert!(mailbox.sign_in_held());
        {
            let bodies = token_bodies.lock().unwrap();
            assert_eq!(bodies.len(), 1);
            assert!(bodies[0].contains(encoded), "token body: {}", bodies[0]);
        }

        let (st, done) = mailbox
            .send_as(
                dev_a.clone(),
                Request::get(format!("/app/sources/api/email/gmail/status/{attempt_id}"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await;
        assert_eq!(st, StatusCode::OK, "{done}");
        assert_eq!(done["state"], "signed_in");

        // Matching-state access_denied consumes the attempt so replay fails.
        let (st, started2) = mailbox
            .send_as(
                dev_a.clone(),
                Request::post("/app/sources/api/email/gmail/start")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({"purpose": "connect", "broker_redirect_uri": redirect}).to_string(),
                    ))
                    .unwrap(),
            )
            .await;
        assert_eq!(st, StatusCode::OK, "{started2}");
        let id2 = started2["attempt_id"].as_str().unwrap().to_owned();
        let state2 = started2["expected_state"].as_str().unwrap().to_owned();
        let (st, denied) = mailbox
            .send_as(
                dev_a.clone(),
                Request::post(format!("/app/sources/api/email/gmail/finish/{id2}"))
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({"callback_url": format!("{redirect}?error=access_denied&state={state2}")})
                            .to_string(),
                    ))
                    .unwrap(),
            )
            .await;
        assert_eq!(st, StatusCode::BAD_REQUEST, "{denied}");
        assert_eq!(denied["code"], "denied");
        let (st, replay) = mailbox
            .send_as(
                dev_a,
                Request::post(format!("/app/sources/api/email/gmail/finish/{id2}"))
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({"callback_url": format!("{redirect}?code=c2&state={state2}")})
                            .to_string(),
                    ))
                    .unwrap(),
            )
            .await;
        assert_ne!(st, StatusCode::OK, "{replay}");
        gmail_sign_in::cancel_active_attempt();
    }

    #[tokio::test]
    async fn gmail_routes_enforce_access_basis_ownership_finished_privacy_and_expiry() {
        let _lock = GMAIL_ROUTE_LOCK.lock().await;
        gmail_sign_in::cancel_active_attempt();

        let dev_a = linked_device("a");
        let dev_b = linked_device("b");
        let redirect = "http://127.0.0.1:49154/callback";

        // PairingPeer gets 403 owner_required on all 4 routes even when google.offered is false.
        let unoffered_root = crate::test_support::established_root();
        let plain = EmailService::with_opener(
            unoffered_root.path().to_path_buf(),
            Arc::new(|_| Err(EmailError::Cancelled)),
        );
        let plain_router = crate::routes_with_email_service(
            unoffered_root.path().to_path_buf(),
            solstone_core_journal_io::LockOptions::default(),
            plain,
        );
        for req in [
            Request::post("/app/sources/api/email/gmail/start")
                .header("content-type", "application/json")
                .body(Body::from(json!({"purpose": "connect"}).to_string()))
                .unwrap(),
            Request::get("/app/sources/api/email/gmail/status/any")
                .body(Body::empty())
                .unwrap(),
            Request::post("/app/sources/api/email/gmail/finish/any")
                .header("content-type", "application/json")
                .body(Body::from(json!({"callback_url": "x"}).to_string()))
                .unwrap(),
            Request::post("/app/sources/api/email/gmail/cancel")
                .body(Body::empty())
                .unwrap(),
        ] {
            let mut peer_req = req;
            peer_req.extensions_mut().insert(pairing_peer());
            let (st, body) = read_json(plain_router.clone().oneshot(peer_req).await.unwrap()).await;
            assert_eq!(st, StatusCode::FORBIDDEN, "{body}");
            assert_eq!(body["code"], "owner_required", "{body}");
        }

        // Unstamped router (no Extension<AccessBasis>) fails closed (non-2xx).
        let (mailbox, _) = google_mailbox_with_account(GOOGLE_ACCOUNT);
        let unstamped = mailbox
            .router
            .clone()
            .oneshot(
                Request::post("/app/sources/api/email/gmail/start")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({"purpose": "connect", "broker_redirect_uri": redirect}).to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert!(!unstamped.status().is_success(), "{}", unstamped.status());

        // Active attempt owned by LinkedDevice(A) rejects LinkedDevice(B) and Localhost.
        let (st, started_a) = mailbox
            .send_as(
                dev_a.clone(),
                Request::post("/app/sources/api/email/gmail/start")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({"purpose": "connect", "broker_redirect_uri": redirect}).to_string(),
                    ))
                    .unwrap(),
            )
            .await;
        assert_eq!(st, StatusCode::OK, "{started_a}");
        let id_a = started_a["attempt_id"].as_str().unwrap().to_owned();
        let state_a = started_a["expected_state"].as_str().unwrap().to_owned();

        for other in [dev_b.clone(), AccessBasis::Localhost] {
            let (st, body) = mailbox
                .send_as(
                    other.clone(),
                    Request::get(format!("/app/sources/api/email/gmail/status/{id_a}"))
                        .body(Body::empty())
                        .unwrap(),
                )
                .await;
            assert_eq!(st, StatusCode::FORBIDDEN, "{body}");
            assert_eq!(body["code"], "attempt_owner_mismatch");

            let (st, body) = mailbox
                .send_as(
                    other.clone(),
                    Request::post(format!("/app/sources/api/email/gmail/finish/{id_a}"))
                        .header("content-type", "application/json")
                        .body(Body::from(
                            json!({"callback_url": format!("{redirect}?code=c&state={state_a}")})
                                .to_string(),
                        ))
                        .unwrap(),
                )
                .await;
            assert_eq!(st, StatusCode::FORBIDDEN, "{body}");
            assert_eq!(body["code"], "attempt_owner_mismatch");

            let (st, body) = mailbox
                .send_as(
                    other.clone(),
                    Request::post("/app/sources/api/email/gmail/cancel")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await;
            assert_eq!(st, StatusCode::FORBIDDEN, "{body}");
            assert_eq!(body["code"], "attempt_owner_mismatch");

            let (st, body) = mailbox
                .send_as(
                    other,
                    Request::post("/app/sources/api/email/gmail/start")
                        .header("content-type", "application/json")
                        .body(Body::from(
                            json!({"purpose": "connect", "broker_redirect_uri": redirect})
                                .to_string(),
                        ))
                        .unwrap(),
                )
                .await;
            assert_eq!(st, StatusCode::CONFLICT, "{body}");
            assert_eq!(body["code"], "busy");
        }

        // A can supersede its own attempt and then finish it cleanly.
        let (st, started_a2) = mailbox
            .send_as(
                dev_a.clone(),
                Request::post("/app/sources/api/email/gmail/start")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({"purpose": "connect", "broker_redirect_uri": redirect}).to_string(),
                    ))
                    .unwrap(),
            )
            .await;
        assert_eq!(st, StatusCode::OK, "{started_a2}");
        let id_a2 = started_a2["attempt_id"].as_str().unwrap().to_owned();
        let state_a2 = started_a2["expected_state"].as_str().unwrap().to_owned();
        let (st, _) = mailbox
            .send_as(
                dev_a.clone(),
                Request::post(format!("/app/sources/api/email/gmail/finish/{id_a2}"))
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({"callback_url": format!("{redirect}?code=c2&state={state_a2}")})
                            .to_string(),
                    ))
                    .unwrap(),
            )
            .await;
        assert_eq!(st, StatusCode::OK);
        wait_until_idle(&mailbox.svc).await;

        // Post-finish SignedIn: B gets 403 attempt_owner_mismatch with no snapshot leak; A sees signed_in.
        let (st, b_done) = mailbox
            .send_as(
                dev_b.clone(),
                Request::get(format!("/app/sources/api/email/gmail/status/{id_a2}"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await;
        assert_eq!(st, StatusCode::FORBIDDEN);
        assert_eq!(b_done["code"], "attempt_owner_mismatch");
        assert!(b_done.get("status").is_none());
        let (st, b_fin) = mailbox
            .send_as(
                dev_b.clone(),
                Request::post(format!("/app/sources/api/email/gmail/finish/{id_a2}"))
                    .header("content-type", "application/json")
                    .body(Body::from(json!({"callback_url": redirect}).to_string()))
                    .unwrap(),
            )
            .await;
        assert_eq!(st, StatusCode::FORBIDDEN);
        assert_eq!(b_fin["code"], "attempt_owner_mismatch");
        let (st, a_done) = mailbox
            .send_as(
                dev_a.clone(),
                Request::get(format!("/app/sources/api/email/gmail/status/{id_a2}"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(a_done["state"], "signed_in");

        // Post-finish AccountMismatch: B cannot read expected/actual Google email addresses.
        let (mismatch_box, _) = google_mailbox_with_account("other@example.test");
        mismatch_box.connect_with_app_password().await;
        let (st, mm_start) = mismatch_box
            .send_as(
                dev_a.clone(),
                Request::post("/app/sources/api/email/gmail/start")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({"purpose": "switch", "broker_redirect_uri": redirect}).to_string(),
                    ))
                    .unwrap(),
            )
            .await;
        assert_eq!(st, StatusCode::OK, "{mm_start}");
        let mm_id = mm_start["attempt_id"].as_str().unwrap().to_owned();
        let mm_state = mm_start["expected_state"].as_str().unwrap().to_owned();
        let (st, mm_fin) = mismatch_box
            .send_as(
                dev_a.clone(),
                Request::post(format!("/app/sources/api/email/gmail/finish/{mm_id}"))
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({"callback_url": format!("{redirect}?code=cm&state={mm_state}")})
                            .to_string(),
                    ))
                    .unwrap(),
            )
            .await;
        assert_eq!(st, StatusCode::CONFLICT, "{mm_fin}");
        assert_eq!(mm_fin["code"], "account_mismatch");
        let (st, b_mm) = mismatch_box
            .send_as(
                dev_b.clone(),
                Request::get(format!("/app/sources/api/email/gmail/status/{mm_id}"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await;
        assert_eq!(st, StatusCode::FORBIDDEN);
        assert_eq!(b_mm["code"], "attempt_owner_mismatch");
        assert!(b_mm.get("expected").is_none() && b_mm.get("actual").is_none());
        let (st, a_mm) = mismatch_box
            .send_as(
                dev_a.clone(),
                Request::get(format!("/app/sources/api/email/gmail/status/{mm_id}"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(a_mm["error_code"], "account_mismatch");
        assert_eq!(a_mm["expected"], GOOGLE_ACCOUNT);
        assert_eq!(a_mm["actual"], "other@example.test");

        // Reverse twin: Localhost attempt rejects LinkedDevice(A).
        let (st, loc_start) = mailbox
            .send(
                Request::post("/app/sources/api/email/gmail/start")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({"purpose": "connect", "broker_redirect_uri": redirect}).to_string(),
                    ))
                    .unwrap(),
            )
            .await;
        assert_eq!(st, StatusCode::OK);
        let loc_id = loc_start["attempt_id"].as_str().unwrap().to_owned();
        for (st, body) in [
            mailbox
                .send_as(
                    dev_a.clone(),
                    Request::get(format!("/app/sources/api/email/gmail/status/{loc_id}"))
                        .body(Body::empty())
                        .unwrap(),
                )
                .await,
            mailbox
                .send_as(
                    dev_a.clone(),
                    Request::post(format!("/app/sources/api/email/gmail/finish/{loc_id}"))
                        .header("content-type", "application/json")
                        .body(Body::from(json!({"callback_url": redirect}).to_string()))
                        .unwrap(),
                )
                .await,
            mailbox
                .send_as(
                    dev_a.clone(),
                    Request::post("/app/sources/api/email/gmail/cancel")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await,
        ] {
            assert_eq!(st, StatusCode::FORBIDDEN, "{body}");
            assert_eq!(body["code"], "attempt_owner_mismatch");
        }
        let (st, body) = mailbox
            .send_as(
                dev_a,
                Request::post("/app/sources/api/email/gmail/start")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({"purpose": "connect", "broker_redirect_uri": redirect}).to_string(),
                    ))
                    .unwrap(),
            )
            .await;
        assert_eq!(st, StatusCode::CONFLICT, "{body}");
        assert_eq!(body["code"], "busy");
        let (st, _) = mailbox
            .send(
                Request::post("/app/sources/api/email/gmail/cancel")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await;
        assert_eq!(st, StatusCode::OK);

        // Expiry release: an abandoned brokered attempt past ATTEMPT_EXPIRATION_SECS never wedges B.
        let expired_ts = solstone_core_oauth::store::now_unix_secs()
            .saturating_sub(gmail_sign_in::ATTEMPT_EXPIRATION_SECS);
        let _ = gmail_sign_in::begin_brokered_for_owner_at(
            &google_client(),
            GmailSignInPurpose::Connect,
            None,
            None,
            redirect,
            Some(format!("sha256:{}", "a".repeat(64))),
            expired_ts,
        )
        .unwrap();
        let (st, cancelled) = mailbox
            .send_as(
                dev_b.clone(),
                Request::post("/app/sources/api/email/gmail/cancel")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await;
        assert_eq!(st, StatusCode::OK, "{cancelled}");
        assert_eq!(cancelled["success"], true);

        let _ = gmail_sign_in::begin_brokered_for_owner_at(
            &google_client(),
            GmailSignInPurpose::Connect,
            None,
            None,
            redirect,
            Some(format!("sha256:{}", "a".repeat(64))),
            expired_ts,
        )
        .unwrap();
        let (st, started_b) = mailbox
            .send_as(
                dev_b.clone(),
                Request::post("/app/sources/api/email/gmail/start")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({"purpose": "connect", "broker_redirect_uri": redirect}).to_string(),
                    ))
                    .unwrap(),
            )
            .await;
        assert_eq!(st, StatusCode::OK, "{started_b}");
        let (st, _) = mailbox
            .send_as(
                dev_b,
                Request::post("/app/sources/api/email/gmail/cancel")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await;
        assert_eq!(st, StatusCode::OK);
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[tokio::test]
    async fn gmail_omitted_and_null_broker_redirect_bind_local_loopback_listener() {
        let _lock = GMAIL_ROUTE_LOCK.lock().await;
        gmail_sign_in::cancel_active_attempt();
        let mailbox = google_mailbox();
        for payload in [
            json!({"purpose": "connect"}),
            json!({"purpose": "connect", "broker_redirect_uri": Value::Null}),
        ] {
            let (st, started) = mailbox
                .send(
                    Request::post("/app/sources/api/email/gmail/start")
                        .header("content-type", "application/json")
                        .body(Body::from(payload.to_string()))
                        .unwrap(),
                )
                .await;
            assert_eq!(st, StatusCode::OK, "payload={payload}: {started}");
            let id = started["attempt_id"].as_str().unwrap();
            let active = gmail_sign_in::active_attempt_named_for_owner(id, None).unwrap();
            assert!(
                active.listener.is_some(),
                "expected loopback listener for payload={payload}"
            );
            let (st, _) = mailbox
                .send(
                    Request::post("/app/sources/api/email/gmail/cancel")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await;
            assert_eq!(st, StatusCode::OK);
        }
    }

    #[tokio::test]
    async fn scope_e_per_run_trash_relocates_unread_att_and_resync_requested_drains_cleanly() {
        use std::sync::atomic::AtomicUsize;

        struct SharedAttSource {
            headers: Vec<Header>,
            raw_bytes: Vec<u8>,
        }
        impl ImapSource for SharedAttSource {
            fn list_mailboxes(&mut self) -> EmailResult<Vec<MailboxInfo>> {
                Ok(vec![
                    self.examine_mailbox("[Gmail]/All Mail", FolderRole::All)?,
                ])
            }
            fn examine_mailbox(
                &mut self,
                name: &str,
                role: FolderRole,
            ) -> EmailResult<MailboxInfo> {
                let max_uid = self
                    .headers
                    .iter()
                    .map(|h| h.location.uid)
                    .max()
                    .unwrap_or(0);
                Ok(MailboxInfo {
                    name: name.to_owned(),
                    uid_validity: 7001,
                    uid_next: max_uid + 1,
                    exists: self.headers.len() as u32,
                    role,
                    is_gmail_all_mail: true,
                })
            }
            fn scan_page(
                &mut self,
                _mb: &MailboxInfo,
                lo_uid: u32,
                hi_uid: u32,
            ) -> EmailResult<Vec<Header>> {
                Ok(self
                    .headers
                    .iter()
                    .filter(|h| (lo_uid..=hi_uid).contains(&h.location.uid))
                    .cloned()
                    .collect())
            }
            fn fetch_texts(
                &mut self,
                requests: &[(&Header, &Part)],
            ) -> EmailResult<Vec<Option<String>>> {
                Ok(requests
                    .iter()
                    .map(|(h, _)| Some(format!("Body for {}", h.key)))
                    .collect())
            }
            fn fetch_attachment(
                &mut self,
                _h: &Header,
                _p: &Part,
                _max_encoded: usize,
                _max_decoded: usize,
            ) -> EmailResult<Option<Vec<u8>>> {
                Ok(Some(self.raw_bytes.clone()))
            }
            fn wire_audit(&self) -> WireAudit {
                WireAudit::default()
            }
            fn logout(&mut self) -> EmailResult<()> {
                Ok(())
            }
        }

        let root = tempfile::TempDir::new().unwrap();
        let jr = root.path();
        let zone = jiff::tz::TimeZone::UTC;
        let t_parent: Timestamp = "2026-12-01T09:00:00Z".parse().unwrap();
        let t_s1: Timestamp = "2026-12-01T10:00:00Z".parse().unwrap();
        let t_s2: Timestamp = "2026-12-01T12:00:00Z".parse().unwrap();
        let t_s3: Timestamp = "2026-12-01T14:00:00Z".parse().unwrap();
        let now1: Timestamp = "2026-12-06T12:00:00Z".parse().unwrap();
        let now2: Timestamp = "2026-12-06T12:05:00Z".parse().unwrap();

        let raw_bytes = b"%PDF-1.7 unread shared bytes for per-run trash".to_vec();
        let mut parent = make_header(
            1,
            "m-parent",
            "alex@example.test",
            "maya@example.test",
            "Shared plan",
            t_parent.as_millisecond(),
            &["\\Inbox"],
            None,
        );
        parent.tree = Part {
            mime: "multipart/mixed".to_owned(),
            children: vec![
                Part {
                    path: vec![1],
                    mime: "text/plain".to_owned(),
                    size: 64,
                    charset: Some("utf-8".to_owned()),
                    encoding: Some("7bit".to_owned()),
                    ..Default::default()
                },
                Part {
                    path: vec![2],
                    mime: "application/pdf".to_owned(),
                    size: raw_bytes.len() as u64,
                    filename: Some("shared.pdf".to_owned()),
                    disposition: Some("attachment".to_owned()),
                    ..Default::default()
                },
            ],
            ..Default::default()
        };
        let r1 = make_header(
            2,
            "m-r1",
            "maya@example.test",
            "alex@example.test",
            "Re: Shared plan",
            t_s1.as_millisecond(),
            &["\\Sent"],
            Some("<m-parent@example.test>"),
        );
        let r2 = make_header(
            3,
            "m-r2",
            "maya@example.test",
            "alex@example.test",
            "Re: Shared plan",
            t_s2.as_millisecond(),
            &["\\Sent"],
            Some("<m-parent@example.test>"),
        );
        let r3 = make_header(
            4,
            "m-r3",
            "maya@example.test",
            "alex@example.test",
            "Re: Shared plan",
            t_s3.as_millisecond(),
            &["\\Sent"],
            Some("<m-parent@example.test>"),
        );

        let mut src = SharedAttSource {
            headers: vec![parent, r1],
            raw_bytes: raw_bytes.clone(),
        };
        sync::connect_and_verify(jr, "maya@example.test", "abcd1234efgh5678", &mut src, now1)
            .unwrap();
        sync::run_header_scan(jr, &mut src, now1, &zone, false).unwrap();
        sync::save_choice_with_files(
            jr,
            RangePreset::All,
            MessageType::ALL.to_vec(),
            now1,
            &zone,
            Some(solstone_core_email::choice::AttachmentScope::Both),
            Some(false),
        )
        .unwrap();
        sync::run_sync(jr, &mut src, now1, &zone, Default::default()).unwrap();
        let host_run_id = store::read_runs(jr).unwrap()[0].id.clone();

        // Second sync run lands two later replies referencing the same unread parent PDF.
        src.headers.push(r2);
        src.headers.push(r3);
        sync::run_header_scan(jr, &mut src, now2, &zone, false).unwrap();
        sync::run_sync(jr, &mut src, now2, &zone, Default::default()).unwrap();

        let landed = store::read_landed(jr).unwrap();
        let rec1 = landed.iter().find(|r| r.key == "gmail:m-r1").unwrap();
        let rec2 = landed.iter().find(|r| r.key == "gmail:m-r2").unwrap();
        let rec3 = landed.iter().find(|r| r.key == "gmail:m-r3").unwrap();
        let s1 = jr.join("chronicle").join(&rec1.segment_rel);
        let s2 = jr.join("chronicle").join(&rec2.segment_rel);
        let s3 = jr.join("chronicle").join(&rec3.segment_rel);
        assert_ne!(s1, s2);
        assert_ne!(s2, s3);

        let row1: Value = serde_json::from_str(
            std::fs::read_to_string(s1.join("conversation_transcript.jsonl"))
                .unwrap()
                .lines()
                .nth(1)
                .unwrap(),
        )
        .unwrap();
        let id = row1["reply_to"]["attachments"][0]["attachment_id"]
            .as_str()
            .expect("attachment_id")
            .to_owned();
        assert!(
            solstone_core_format::content::segment_items::find_raw_attachment(&s1, &id).is_some(),
            "s1 must initially host unread raw att_*"
        );
        assert!(solstone_core_format::content::segment_items::read_ref(&s2, &id).is_some());
        assert!(solstone_core_format::content::segment_items::read_ref(&s3, &id).is_some());

        let opener_calls = Arc::new(AtomicUsize::new(0));
        let opener_calls_bg = Arc::clone(&opener_calls);
        let svc = EmailService::with_opener(
            jr.to_path_buf(),
            Arc::new(move |_| {
                opener_calls_bg.fetch_add(1, Ordering::SeqCst);
                Err(EmailError::Unreachable("stub offline".into()))
            }),
        );
        let router = crate::routes_with_email_service(
            jr.to_path_buf(),
            solstone_core_journal_io::LockOptions::default(),
            svc.clone(),
        );

        let (st, body) = read_json(
            router
                .oneshot(
                    Request::delete(format!("/app/sources/api/email/runs/{host_run_id}"))
                        .header("content-type", "application/json")
                        .body(Body::from(
                            json!({ "erase": false, "backups": false }).to_string(),
                        ))
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{body}");
        assert_eq!(body["moved_segments"], 1);

        // s2 (first sorted survivor) now hosts the unread raw att_* with its old ref.json removed,
        // and s3's ref.json was updated to point at s2!
        let moved_raw = solstone_core_format::content::segment_items::find_raw_attachment(&s2, &id)
            .expect("s2 must receive relocated unread att_*");
        assert_eq!(std::fs::read(moved_raw).unwrap(), raw_bytes);
        assert!(solstone_core_format::content::segment_items::has_input_file(&s2, &id));
        assert!(solstone_core_format::content::segment_items::read_ref(&s2, &id).is_none());
        let s3_ref = solstone_core_format::content::segment_items::read_ref(&s3, &id)
            .expect("s3 must carry ref.json");
        assert_eq!(s3_ref.day, rec2.day);
        assert_eq!(s3_ref.segment, rec2.segment);

        // Verify resync_requested drain: while busy is held, spawn sets resync_requested = true;
        // dropping guard + drain_pending_resync spawns exactly once when connected + uncancelled,
        // and does NOT spawn when cancel_requested is set.
        let held = svc.begin_background().unwrap().expect("acquire busy");
        let started = spawn_background_sync_with_optional_source(&svc, None).unwrap();
        assert!(!started);
        assert!(svc.resync_requested.lock().unwrap().is_some());
        // Cancel guard prevents reconnect after cancel.
        store::request_cancel(jr).unwrap();
        drop(held);
        drain_pending_resync(&svc);
        wait_until_idle(&svc).await;
        assert_eq!(opener_calls.load(Ordering::SeqCst), 0);

        // Uncancelled: drain launches the deferred sync once.
        store::clear_cancel(jr);
        let held2 = svc.begin_background().unwrap().expect("acquire busy 2");
        assert!(!spawn_background_sync_with_optional_source(&svc, None).unwrap());
        drop(held2);
        drain_pending_resync(&svc);
        wait_until_idle(&svc).await;
        assert_eq!(opener_calls.load(Ordering::SeqCst), 1);
    }

    use solstone_core_oauth::ssrf::{HttpRequest, HttpResponse, SsrfFetchError};

    static MICROSOFT_ROUTE_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

    struct ScriptedMicrosoftHttp {
        account: Mutex<String>,
        subject: Mutex<String>,
        scope: Mutex<String>,
        expected_nonce: Mutex<Option<String>>,
        no_mailbox: AtomicBool,
        probe_hook: Mutex<Option<Box<dyn FnOnce() + Send>>>,
        device_start_resp: Mutex<Option<std::result::Result<HttpResponse, SsrfFetchError>>>,
        device_poll_resps: Mutex<Vec<std::result::Result<HttpResponse, SsrfFetchError>>>,
        client_id: String,
    }

    impl ScriptedMicrosoftHttp {
        fn new(account: &str, subject: &str) -> Self {
            Self {
                account: Mutex::new(account.to_owned()),
                subject: Mutex::new(subject.to_owned()),
                scope: Mutex::new("Mail.Read openid".to_owned()),
                expected_nonce: Mutex::new(None),
                no_mailbox: AtomicBool::new(false),
                probe_hook: Mutex::new(None),
                device_start_resp: Mutex::new(None),
                device_poll_resps: Mutex::new(Vec::new()),
                client_id: "00000000-0000-0000-0000-000000000002".to_owned(),
            }
        }

        fn set_nonce_from_authorize_url(&self, auth_url: &str) {
            let nonce = auth_url.split_once('?').and_then(|(_, q)| {
                q.split('&').find_map(|pair| {
                    let (k, v) = pair.split_once('=')?;
                    (k == "nonce").then(|| v.to_owned())
                })
            });
            *self.expected_nonce.lock().unwrap() = nonce;
        }

        fn token_json(&self, nonce: Option<&str>) -> Value {
            let now = Timestamp::now().as_second();
            let sub = self.subject.lock().unwrap().clone();
            let acct = self.account.lock().unwrap().clone();
            let scope = self.scope.lock().unwrap().clone();
            let mut claims = json!({
                "iss": solstone_core_oauth::oidc::MICROSOFT_CONSUMERS_ISSUER,
                "aud": &self.client_id,
                "sub": &sub,
                "exp": now + 3600,
                "iat": now,
                "email": &acct,
            });
            if let Some(n) = nonce {
                claims["nonce"] = json!(n);
            }
            let id_token =
                solstone_core_oauth::oidc::test_signer::sign_rs256_id_token("ms-web-kid", &claims);
            json!({
                "token_type": "Bearer",
                "access_token": format!("ms-access-{sub}"),
                "refresh_token": format!("ms-refresh-{sub}"),
                "expires_in": 3600,
                "scope": scope,
                "id_token": id_token
            })
        }
    }

    impl OAuthHttpClient for ScriptedMicrosoftHttp {
        fn send(&self, request: &HttpRequest) -> std::result::Result<HttpResponse, SsrfFetchError> {
            use solstone_core_email::microsoft::{DEVICE_CODE_URL, TOKEN_URL};
            use solstone_core_oauth::oidc::MICROSOFT_CONSUMERS_JWKS_URL;

            if request.url == MICROSOFT_CONSUMERS_JWKS_URL {
                return Ok(HttpResponse {
                    status: 200,
                    headers: vec![("content-type".into(), "application/json".into())],
                    body: solstone_core_oauth::oidc::test_signer::jwks_json("ms-web-kid")
                        .into_bytes(),
                });
            }
            if request.url == DEVICE_CODE_URL {
                if let Some(custom) = self.device_start_resp.lock().unwrap().take() {
                    return custom;
                }
                return Ok(HttpResponse {
                    status: 200,
                    headers: vec![("content-type".into(), "application/json".into())],
                    body: serde_json::to_vec(&json!({
                        "device_code": "DEV-CODE-1",
                        "user_code": "ABCD-1234",
                        "verification_uri": "https://www.microsoft.com/link",
                        "verification_uri_complete": "https://www.microsoft.com/link?otc=ABCD-1234",
                        "expires_in": 900,
                        "interval": 5
                    }))
                    .unwrap(),
                });
            }
            if request.url == TOKEN_URL {
                let body_str = String::from_utf8_lossy(request.body.as_deref().unwrap_or_default());
                if body_str
                    .contains("grant_type=urn%3Aietf%3Aparams%3Aoauth%3Agrant-type%3Adevice_code")
                {
                    let mut q = self.device_poll_resps.lock().unwrap();
                    if !q.is_empty() {
                        return q.remove(0);
                    }
                    return Ok(HttpResponse {
                        status: 200,
                        headers: vec![("content-type".into(), "application/json".into())],
                        body: serde_json::to_vec(&self.token_json(None)).unwrap(),
                    });
                }
                let nonce = self.expected_nonce.lock().unwrap().clone();
                return Ok(HttpResponse {
                    status: 200,
                    headers: vec![("content-type".into(), "application/json".into())],
                    body: serde_json::to_vec(&self.token_json(nonce.as_deref())).unwrap(),
                });
            }
            if request
                .url
                .starts_with("https://graph.microsoft.com/v1.0/me?")
            {
                let acct = self.account.lock().unwrap().clone();
                return Ok(HttpResponse {
                    status: 200,
                    headers: vec![("content-type".into(), "application/json".into())],
                    body: serde_json::to_vec(&json!({
                        "id": "me-1",
                        "mail": acct,
                        "userPrincipalName": acct
                    }))
                    .unwrap(),
                });
            }
            if request
                .url
                .starts_with("https://graph.microsoft.com/v1.0/me/mailFolders/sentitems")
            {
                let hook = self.probe_hook.lock().unwrap().take();
                if let Some(f) = hook {
                    f();
                }
                if self.no_mailbox.load(Ordering::SeqCst) {
                    return Ok(HttpResponse {
                        status: 404,
                        headers: vec![("content-type".into(), "application/json".into())],
                        body: serde_json::to_vec(&json!({
                            "error": { "code": "MailboxNotEnabledForRESTAPI", "message": "No mailbox" }
                        }))
                        .unwrap(),
                    });
                }
                return Ok(HttpResponse {
                    status: 200,
                    headers: vec![("content-type".into(), "application/json".into())],
                    body: serde_json::to_vec(&json!({
                        "id": "F-SENT",
                        "displayName": "Sent Items",
                        "totalItemCount": 0
                    }))
                    .unwrap(),
                });
            }
            Ok(HttpResponse {
                status: 404,
                headers: Vec::new(),
                body: b"{}".to_vec(),
            })
        }
    }

    struct DeterministicClock {
        now: std::sync::atomic::AtomicU64,
        waits: Mutex<Vec<Duration>>,
        block_until_signal: AtomicBool,
    }

    impl DeterministicClock {
        fn new() -> Self {
            Self {
                now: std::sync::atomic::AtomicU64::new(solstone_core_oauth::store::now_unix_secs()),
                waits: Mutex::new(Vec::new()),
                block_until_signal: AtomicBool::new(false),
            }
        }
    }

    impl DeviceCodeClock for DeterministicClock {
        fn now_unix(&self) -> u64 {
            self.now.load(Ordering::SeqCst)
        }

        fn wait(
            &self,
            dur: Duration,
            wake: &solstone_core_email::microsoft_sign_in::DeviceCodeWake,
        ) -> bool {
            self.waits.lock().unwrap().push(dur);
            if self.block_until_signal.load(Ordering::SeqCst) {
                return wake.wait_timeout(Duration::from_secs(5));
            }
            self.now.fetch_add(dur.as_secs().max(1), Ordering::SeqCst);
            wake.is_signalled()
        }
    }

    async fn wait_for_ms_status(router: &Router, attempt_id: &str, basis: AccessBasis) -> Value {
        for _ in 0..200 {
            let mut req = Request::get(format!(
                "/app/sources/api/email/microsoft/status/{attempt_id}"
            ))
            .body(Body::empty())
            .unwrap();
            req.extensions_mut().insert(basis.clone());
            let (st, body) = read_json(router.clone().oneshot(req).await.unwrap()).await;
            assert_eq!(st, StatusCode::OK, "{body}");
            if body["state"] != "pending" {
                return body;
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        panic!("timed out waiting for Microsoft sign-in attempt {attempt_id} to settle");
    }

    #[tokio::test]
    async fn microsoft_install_reservation_survives_late_cancel_and_supersession() {
        let _lock = MICROSOFT_ROUTE_LOCK.lock().await;
        microsoft_sign_in::cancel_active_attempt();
        let start = || {
            microsoft_sign_in::begin_browser_attempt(
                &MicrosoftClient {
                    id: "test-client".into(),
                },
                MicrosoftSignInPurpose::Connect,
                false,
                None,
                None,
                None,
                false,
                Some("http://localhost:49158/auth/callback"),
                None,
            )
        };
        let attempt = start().unwrap();
        assert!(microsoft_sign_in::begin_install(&attempt));
        let cancel = || {
            microsoft_cancel_route(
                Extension(AccessBasis::Localhost),
                Bytes::from(json!({"attempt_id": attempt.attempt_id}).to_string()),
            )
        };
        assert_eq!(cancel().await.status(), StatusCode::CONFLICT);
        assert!(!attempt.wake.is_signalled());
        assert!(start().is_err());
        microsoft_sign_in::finish_completed(&attempt);
        assert_eq!(cancel().await.status(), StatusCode::CONFLICT);
        let next = start().unwrap();
        assert!(microsoft_sign_in::cancel_attempt_for_owner(None, Some(&next.attempt_id)).unwrap());
        assert!(!microsoft_sign_in::begin_install(&next));
    }

    #[tokio::test]
    async fn microsoft_routes_offer_gate_auth_owner_scoping_wire_contract_and_password_refusal() {
        let _lock = MICROSOFT_ROUTE_LOCK.lock().await;
        microsoft_sign_in::cancel_active_attempt();

        let dev_a = linked_device("a");
        let dev_b = linked_device("b");
        let peer = pairing_peer();
        let redirect = "http://localhost:49156/auth/callback";

        // 1. Offer OFF: PairingPeer gets 403 owner_required on all 4 routes; owner gets 403 microsoft_sign_in_unavailable.
        let off_root = crate::test_support::established_root();
        let off_svc = EmailService::with_opener(
            off_root.path().to_path_buf(),
            Arc::new(|_| Err(EmailError::Cancelled)),
        );
        let off_router = crate::routes_with_email_service(
            off_root.path().to_path_buf(),
            solstone_core_journal_io::LockOptions::default(),
            off_svc,
        );
        let (st, snap) = read_json(
            off_router
                .clone()
                .oneshot(
                    Request::get("/app/sources/api/email")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(snap["microsoft_sign_in_offered"], false);

        for (method, path, payload) in [
            ("POST", "/app/sources/api/email/microsoft/start", json!({})),
            (
                "GET",
                "/app/sources/api/email/microsoft/status/abc",
                json!(null),
            ),
            (
                "POST",
                "/app/sources/api/email/microsoft/finish/abc",
                json!({"callback_url": "http://localhost:49156/auth/callback?code=1&state=2"}),
            ),
            ("POST", "/app/sources/api/email/microsoft/cancel", json!({})),
        ] {
            let mut req = if method == "GET" {
                Request::get(path).body(Body::empty()).unwrap()
            } else {
                Request::post(path)
                    .header("content-type", "application/json")
                    .body(Body::from(payload.to_string()))
                    .unwrap()
            };
            req.extensions_mut().insert(peer.clone());
            let (st, body) = read_json(off_router.clone().oneshot(req).await.unwrap()).await;
            assert_eq!(st, StatusCode::FORBIDDEN, "{path}: {body}");
            assert_eq!(body["reason_code"], "owner_required");
            assert_eq!(body["code"], "owner_required");
        }
        let mut req = Request::post("/app/sources/api/email/microsoft/start")
            .header("content-type", "application/json")
            .body(Body::from(json!({}).to_string()))
            .unwrap();
        req.extensions_mut().insert(AccessBasis::Localhost);
        let (st, body) = read_json(off_router.oneshot(req).await.unwrap()).await;
        assert_eq!(st, StatusCode::FORBIDDEN);
        assert_eq!(body["reason_code"], "microsoft_sign_in_unavailable");
        assert_eq!(body["code"], "microsoft_sign_in_unavailable");

        // 2. Offer ON: redirect validation, prompt_select_account, cross-owner scoping, wrong-state paste, stale cancel, finish.
        let root = crate::test_support::established_root();
        let opener_calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let opener_bg = Arc::clone(&opener_calls);
        let http = Arc::new(ScriptedMicrosoftHttp::new("maya@outlook.com", "sub-ac11"));
        let clock = Arc::new(DeterministicClock::new());
        let svc = EmailService::with_opener(
            root.path().to_path_buf(),
            Arc::new(move |_| {
                opener_bg.fetch_add(1, Ordering::SeqCst);
                Err(EmailError::Cancelled)
            }),
        )
        .with_microsoft(
            true,
            Some(MicrosoftClient {
                id: http.client_id.clone(),
            }),
            http.clone(),
            clock,
        );
        let router = crate::routes_with_email_service(
            root.path().to_path_buf(),
            solstone_core_journal_io::LockOptions::default(),
            svc.clone(),
        );

        let (st, snap) = read_json(
            router
                .clone()
                .oneshot(
                    Request::get("/app/sources/api/email")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(snap["microsoft_sign_in_offered"], true);

        // Invalid redirect URI rejected with 400 invalid_redirect_uri.
        for bad_redirect in [
            "https://evil.example/auth/callback",
            "http://127.0.0.1:80/auth/callback",
            "http://localhost:49156/wrong-path",
        ] {
            let mut req = Request::post("/app/sources/api/email/microsoft/start")
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({ "broker_redirect_uri": bad_redirect }).to_string(),
                ))
                .unwrap();
            req.extensions_mut().insert(dev_a.clone());
            let (st, body) = read_json(router.clone().oneshot(req).await.unwrap()).await;
            assert_eq!(st, StatusCode::BAD_REQUEST, "{bad_redirect}: {body}");
            assert_eq!(body["reason_code"], "invalid_redirect_uri");
            assert_eq!(body["code"], "invalid_redirect_uri");
        }

        // Custom scheme redirect solstone://oauth/callback accepted, prompt_select_account wired!
        let mut req = Request::post("/app/sources/api/email/microsoft/start")
            .header("content-type", "application/json")
            .body(Body::from(
                json!({
                    "broker_redirect_uri": "solstone://oauth/callback",
                    "prompt_select_account": true
                })
                .to_string(),
            ))
            .unwrap();
        req.extensions_mut().insert(dev_a.clone());
        let (st, body) = read_json(router.clone().oneshot(req).await.unwrap()).await;
        assert_eq!(st, StatusCode::OK, "{body}");
        assert!(
            body["authorize_url"]
                .as_str()
                .unwrap()
                .contains("prompt=select_account")
        );

        // Start browser attempt with loopback broker redirect for dev_a.
        let mut req = Request::post("/app/sources/api/email/microsoft/start")
            .header("content-type", "application/json")
            .body(Body::from(
                json!({ "broker_redirect_uri": redirect }).to_string(),
            ))
            .unwrap();
        req.extensions_mut().insert(dev_a.clone());
        let (st, started) = read_json(router.clone().oneshot(req).await.unwrap()).await;
        assert_eq!(st, StatusCode::OK, "{started}");
        let attempt_id = started["attempt_id"].as_str().unwrap().to_owned();
        let expected_state = started["expected_state"].as_str().unwrap().to_owned();
        http.set_nonce_from_authorize_url(started["authorize_url"].as_str().unwrap());

        // Cross-owner dev_b: start -> 409 busy; status/finish/cancel -> 403 attempt_owner_mismatch.
        let mut req = Request::post("/app/sources/api/email/microsoft/start")
            .header("content-type", "application/json")
            .body(Body::from(
                json!({ "broker_redirect_uri": redirect }).to_string(),
            ))
            .unwrap();
        req.extensions_mut().insert(dev_b.clone());
        let (st, body) = read_json(router.clone().oneshot(req).await.unwrap()).await;
        assert_eq!(st, StatusCode::CONFLICT);
        assert_eq!(body["reason_code"], "busy");
        assert_eq!(body["code"], "busy");

        let mut req = Request::get(format!(
            "/app/sources/api/email/microsoft/status/{attempt_id}"
        ))
        .body(Body::empty())
        .unwrap();
        req.extensions_mut().insert(dev_b.clone());
        let (st, body) = read_json(router.clone().oneshot(req).await.unwrap()).await;
        assert_eq!(st, StatusCode::FORBIDDEN);
        assert_eq!(body["reason_code"], "attempt_owner_mismatch");

        let mut req = Request::post(format!(
            "/app/sources/api/email/microsoft/finish/{attempt_id}"
        ))
        .header("content-type", "application/json")
        .body(Body::from(
            json!({"callback_url": format!("{redirect}?code=c&state={expected_state}")})
                .to_string(),
        ))
        .unwrap();
        req.extensions_mut().insert(dev_b.clone());
        let (st, body) = read_json(router.clone().oneshot(req).await.unwrap()).await;
        assert_eq!(st, StatusCode::FORBIDDEN);
        assert_eq!(body["reason_code"], "attempt_owner_mismatch");

        let mut req = Request::post("/app/sources/api/email/microsoft/cancel")
            .header("content-type", "application/json")
            .body(Body::from(json!({}).to_string()))
            .unwrap();
        req.extensions_mut().insert(dev_b.clone());
        let (st, body) = read_json(router.clone().oneshot(req).await.unwrap()).await;
        assert_eq!(st, StatusCode::FORBIDDEN);
        assert_eq!(body["reason_code"], "attempt_owner_mismatch");

        // Unknown attempt_id -> 200 { state: "failed", reason_code: "expired" }.
        let mut req = Request::get("/app/sources/api/email/microsoft/status/does-not-exist")
            .body(Body::empty())
            .unwrap();
        req.extensions_mut().insert(dev_a.clone());
        let (st, body) = read_json(router.clone().oneshot(req).await.unwrap()).await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(body["state"], "failed");
        assert_eq!(body["reason_code"], "expired");

        // Wrong-state paste -> 400 callback_invalid keep_active: true; attempt stays pending!
        let mut req = Request::post(format!(
            "/app/sources/api/email/microsoft/finish/{attempt_id}"
        ))
        .header("content-type", "application/json")
        .body(Body::from(
            json!({"callback_url": format!("{redirect}?code=c&state=WRONG-STATE")}).to_string(),
        ))
        .unwrap();
        req.extensions_mut().insert(dev_a.clone());
        let (st, body) = read_json(router.clone().oneshot(req).await.unwrap()).await;
        assert_eq!(st, StatusCode::BAD_REQUEST, "{body}");
        assert_eq!(body["reason_code"], "callback_invalid");
        assert_eq!(body["code"], "callback_invalid");
        assert_eq!(body["keep_active"], true);

        // Stale attempt_id cancel does NOT cancel the active attempt!
        let mut req = Request::post("/app/sources/api/email/microsoft/cancel")
            .header("content-type", "application/json")
            .body(Body::from(
                json!({"attempt_id": "stale-older-id"}).to_string(),
            ))
            .unwrap();
        req.extensions_mut().insert(dev_a.clone());
        let (st, _) = read_json(router.clone().oneshot(req).await.unwrap()).await;
        assert_eq!(st, StatusCode::CONFLICT);

        let mut req = Request::get(format!(
            "/app/sources/api/email/microsoft/status/{attempt_id}"
        ))
        .body(Body::empty())
        .unwrap();
        req.extensions_mut().insert(dev_a.clone());
        let (st, body) = read_json(router.clone().oneshot(req).await.unwrap()).await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(body["state"], "pending");

        // Finish succeeds -> 200 { state: "completed", snapshot }.
        let mut req = Request::post(format!(
            "/app/sources/api/email/microsoft/finish/{attempt_id}"
        ))
        .header("content-type", "application/json")
        .body(Body::from(
            json!({"callback_url": format!("{redirect}?code=valid-code&state={expected_state}")})
                .to_string(),
        ))
        .unwrap();
        req.extensions_mut().insert(dev_a.clone());
        let (st, done) = read_json(router.clone().oneshot(req).await.unwrap()).await;
        assert_eq!(st, StatusCode::OK, "{done}");
        assert_eq!(done["state"], "completed");
        assert_eq!(done["snapshot"]["provider"], "microsoft");
        assert_eq!(done["snapshot"]["auth_mode"], "microsoft_graph");
        assert_eq!(done["snapshot"]["account"], "maya@outlook.com");
        wait_until_idle(&svc).await;

        // 3. PUT /app/sources/api/email/password refused with 400 and 0 opener calls across ALL THREE states:
        //    steady, microsoft_sign_in_stopped, AND disconnected (creds == None, account.json provider == microsoft)!
        opener_calls.store(0, Ordering::SeqCst);
        let check_password_refused = |label: &'static str, r: Router| async move {
            let (st, body) = read_json(
                r.oneshot(
                    Request::put("/app/sources/api/email/password")
                        .header("content-type", "application/json")
                        .body(Body::from(
                            json!({"password": "abcd efgh ijkl mnop"}).to_string(),
                        ))
                        .unwrap(),
                )
                .await
                .unwrap(),
            )
            .await;
            assert_eq!(st, StatusCode::BAD_REQUEST, "{label}: {body}");
        };
        // (i) steady
        check_password_refused("steady", router.clone()).await;
        assert_eq!(opener_calls.load(Ordering::SeqCst), 0);
        // (ii) stopped
        sync::record_attention(root.path(), "microsoft_sign_in_stopped").unwrap();
        check_password_refused("stopped", router.clone()).await;
        assert_eq!(opener_calls.load(Ordering::SeqCst), 0);
        // (iii) disconnected (account.json still remembers provider == microsoft)
        sync::disconnect(root.path(), Timestamp::now()).unwrap();
        assert!(store::read_credentials(root.path()).unwrap().is_none());
        check_password_refused("disconnected", router.clone()).await;
        assert_eq!(opener_calls.load(Ordering::SeqCst), 0);

        microsoft_sign_in::cancel_active_attempt();
    }

    #[tokio::test]
    async fn microsoft_switch_guard_zero_disk_probe_post_store_rollback_and_reconnect_toctou() {
        let _lock = MICROSOFT_ROUTE_LOCK.lock().await;
        microsoft_sign_in::cancel_active_attempt();

        let root = crate::test_support::established_root();
        let redirect = "http://localhost:49157/auth/callback";
        let http = Arc::new(ScriptedMicrosoftHttp::new("alice@outlook.com", "sub-a"));
        let clock = Arc::new(DeterministicClock::new());
        let svc = EmailService::with_opener(
            root.path().to_path_buf(),
            Arc::new(|_| Err(EmailError::Cancelled)),
        )
        .with_microsoft(
            true,
            Some(MicrosoftClient {
                id: http.client_id.clone(),
            }),
            http.clone(),
            clock,
        );
        let router = crate::routes_with_email_service(
            root.path().to_path_buf(),
            solstone_core_journal_io::LockOptions::default(),
            svc.clone(),
        );

        let http_for_flow = Arc::clone(&http);
        let finish_flow = move |r: Router, payload: Value| {
            let http_flow = Arc::clone(&http_for_flow);
            async move {
                let mut req = Request::post("/app/sources/api/email/microsoft/start")
                    .header("content-type", "application/json")
                    .body(Body::from(payload.to_string()))
                    .unwrap();
                req.extensions_mut().insert(AccessBasis::Localhost);
                let (st, started) = read_json(r.clone().oneshot(req).await.unwrap()).await;
                assert_eq!(st, StatusCode::OK, "start failed: {started}");
                let aid = started["attempt_id"].as_str().unwrap().to_owned();
                let state = started["expected_state"].as_str().unwrap().to_owned();
                http_flow.set_nonce_from_authorize_url(started["authorize_url"].as_str().unwrap());
                let mut fin =
                    Request::post(format!("/app/sources/api/email/microsoft/finish/{aid}"))
                        .header("content-type", "application/json")
                        .body(Body::from(
                            json!({"callback_url": format!("{redirect}?code=ok&state={state}")})
                                .to_string(),
                        ))
                        .unwrap();
                fin.extensions_mut().insert(AccessBasis::Localhost);
                read_json(r.oneshot(fin).await.unwrap()).await
            }
        };

        // 1. Connect Account A.
        let (st, _) = finish_flow(
            router.clone(),
            json!({"purpose": "connect", "broker_redirect_uri": redirect}),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        wait_until_idle(&svc).await;

        // Seed Account A's microsoft-uids.json and a sealed .renewal sidecar to verify rollback preserves both!
        let uids_path = store::cache_dir(root.path()).join("microsoft-uids.json");
        std::fs::create_dir_all(uids_path.parent().unwrap()).unwrap();
        std::fs::write(
            &uids_path,
            b"{\"uid_validity\":7,\"next_uid\":2,\"active_ids\":{\"A\":1}}\n",
        )
        .unwrap();
        let renewal_payload = b"{\"version\":1,\"spent_refresh_token\":\"old\",\"doc\":{}}";
        solstone_core_sign_in_custody::store(
            root.path(),
            solstone_core_email::sign_in::MICROSOFT_SIGN_IN_RENEWAL_REL,
            renewal_payload,
        )
        .unwrap();
        let token_file_path = root
            .path()
            .join(solstone_core_email::sign_in::MICROSOFT_SIGN_IN_REL);
        let token_bytes_before = std::fs::read(&token_file_path).ok();
        let uids_before = std::fs::read(&uids_path).unwrap();

        // 2. Switch guard without replace_existing -> 409 mailbox_switch_confirmation_required.
        let mut req = Request::post("/app/sources/api/email/microsoft/start")
            .header("content-type", "application/json")
            .body(Body::from(
                json!({"purpose": "connect", "broker_redirect_uri": redirect}).to_string(),
            ))
            .unwrap();
        req.extensions_mut().insert(AccessBasis::Localhost);
        let (st, body) = read_json(router.clone().oneshot(req).await.unwrap()).await;
        assert_eq!(st, StatusCode::CONFLICT, "{body}");
        assert_eq!(body["reason_code"], "mailbox_switch_confirmation_required");
        assert_eq!(body["current_provider"], "microsoft");
        assert_eq!(body["current_account"], "alice@outlook.com");
        assert_eq!(body["current_auth_mode"], "microsoft_graph");

        // 3. Pre-commit failures with replace_existing: true leave Account A byte-identical!
        *http.account.lock().unwrap() = "bob@outlook.com".into();
        *http.subject.lock().unwrap() = "sub-b".into();
        // (a) no_mailbox
        http.no_mailbox.store(true, Ordering::SeqCst);
        let (st, body) = finish_flow(
            router.clone(),
            json!({"purpose": "connect", "replace_existing": true, "broker_redirect_uri": redirect}),
        )
        .await;
        assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
        assert_eq!(body["reason_code"], "no_mailbox");
        assert_eq!(body["actual_account"], "bob@outlook.com");
        http.no_mailbox.store(false, Ordering::SeqCst);
        assert_eq!(std::fs::read(&token_file_path).ok(), token_bytes_before);
        assert_eq!(std::fs::read(&uids_path).unwrap(), uids_before);

        // (b) scope_mismatch
        *http.scope.lock().unwrap() = "Mail.Read Mail.Send".into();
        let (st, body) = finish_flow(
            router.clone(),
            json!({"purpose": "connect", "replace_existing": true, "broker_redirect_uri": redirect}),
        )
        .await;
        assert_eq!(st, StatusCode::BAD_REQUEST, "{body}");
        assert_eq!(body["reason_code"], "scope_mismatch");
        *http.scope.lock().unwrap() = "Mail.Read openid".into();
        assert_eq!(std::fs::read(&token_file_path).ok(), token_bytes_before);
        assert_eq!(std::fs::read(&uids_path).unwrap(), uids_before);

        // (c) sync.lock held -> 409 busy, Account A untouched!
        {
            let _sync_lock = store::hold_sync_lock(root.path()).unwrap();
            let (st, body) = finish_flow(
                router.clone(),
                json!({"purpose": "connect", "replace_existing": true, "broker_redirect_uri": redirect}),
            )
            .await;
            assert_eq!(st, StatusCode::CONFLICT, "{body}");
            assert_eq!(body["reason_code"], "busy");
        }
        assert_eq!(std::fs::read(&token_file_path).ok(), token_bytes_before);
        assert_eq!(std::fs::read(&uids_path).unwrap(), uids_before);

        // 4. Post-store commit failure (Loaded::Present) restores Account A decrypted tokens AND preserves .renewal!
        svc.microsoft.fail_commit_once.store(true, Ordering::SeqCst);
        let (st, body) = finish_flow(
            router.clone(),
            json!({"purpose": "connect", "replace_existing": true, "broker_redirect_uri": redirect}),
        )
        .await;
        assert_eq!(st, StatusCode::BAD_GATEWAY, "{body}");
        let restored = CustodyMicrosoftTokenStore::new(root.path())
            .load()
            .unwrap()
            .expect("Account A tokens restored");
        assert_eq!(restored.subject, "sub-a");
        assert_eq!(restored.account, "alice@outlook.com");
        let renewal_after = solstone_core_sign_in_custody::load(
            root.path(),
            solstone_core_email::sign_in::MICROSOFT_SIGN_IN_RENEWAL_REL,
        )
        .unwrap();
        assert!(
            matches!(renewal_after, solstone_core_sign_in_custody::Loaded::Present(b) if b == renewal_payload),
            "rollback must preserve Account A's .renewal sidecar untouched"
        );

        // 5. Post-store commit failure when Account A custody is Loaded::Unopenable removes newly written Account B tokens!
        let key_file_path = root.path().join(solstone_core_sign_in_custody::KEY_FILE);
        assert!(
            token_file_path.is_file() && key_file_path.is_file(),
            "persistent custody files must exist so Loaded::Unopenable rollback is always exercised"
        );
        {
            std::fs::remove_file(&key_file_path).unwrap();
            assert!(matches!(
                solstone_core_sign_in_custody::load(
                    root.path(),
                    solstone_core_email::sign_in::MICROSOFT_SIGN_IN_REL
                )
                .unwrap(),
                solstone_core_sign_in_custody::Loaded::Unopenable
            ));
            svc.microsoft.fail_commit_once.store(true, Ordering::SeqCst);
            let (st, _) = finish_flow(
                router.clone(),
                json!({"purpose": "connect", "replace_existing": true, "broker_redirect_uri": redirect}),
            )
            .await;
            assert_eq!(st, StatusCode::BAD_GATEWAY);
            assert!(
                matches!(
                    solstone_core_sign_in_custody::load(
                        root.path(),
                        solstone_core_email::sign_in::MICROSOFT_SIGN_IN_REL
                    )
                    .unwrap(),
                    solstone_core_sign_in_custody::Loaded::Absent
                ),
                "Unopenable rollback must remove newly written Account B tokens so Account A never holds them"
            );
        }

        // 6. Reconnect wrong subject -> 409 account_mismatch with expected_account & actual_account!
        let (st, body) = finish_flow(
            router.clone(),
            json!({"purpose": "reconnect", "broker_redirect_uri": redirect}),
        )
        .await;
        assert_eq!(st, StatusCode::CONFLICT, "{body}");
        assert_eq!(body["reason_code"], "account_mismatch");
        assert_eq!(body["expected_account"], "alice@outlook.com");
        assert_eq!(body["actual_account"], "bob@outlook.com");

        // 7. Reconnect TOCTOU: start reconnect for sub-a, disconnect before finish acquires _sync_lock -> fails closed!
        *http.account.lock().unwrap() = "alice@outlook.com".into();
        *http.subject.lock().unwrap() = "sub-a".into();
        let mut req = Request::post("/app/sources/api/email/microsoft/start")
            .header("content-type", "application/json")
            .body(Body::from(
                json!({"purpose": "reconnect", "broker_redirect_uri": redirect}).to_string(),
            ))
            .unwrap();
        req.extensions_mut().insert(AccessBasis::Localhost);
        let (st, started) = read_json(router.clone().oneshot(req).await.unwrap()).await;
        assert_eq!(st, StatusCode::OK);
        let aid = started["attempt_id"].as_str().unwrap().to_owned();
        let state = started["expected_state"].as_str().unwrap().to_owned();
        http.set_nonce_from_authorize_url(started["authorize_url"].as_str().unwrap());
        sync::disconnect(root.path(), Timestamp::now()).unwrap();
        let mut fin = Request::post(format!("/app/sources/api/email/microsoft/finish/{aid}"))
            .header("content-type", "application/json")
            .body(Body::from(
                json!({"callback_url": format!("{redirect}?code=ok&state={state}")}).to_string(),
            ))
            .unwrap();
        fin.extensions_mut().insert(AccessBasis::Localhost);
        let (st, body) = read_json(router.clone().oneshot(fin).await.unwrap()).await;
        assert_eq!(
            st,
            StatusCode::BAD_GATEWAY,
            "reconnect TOCTOU must fail closed: {body}"
        );
        assert!(store::read_credentials(root.path()).unwrap().is_none());

        // 8. Successful switch from Gmail (with landed exchange) -> Microsoft Account B keeps Gmail landed record!
        let mut gmail_cfg = ImapConnectionConfig::gmail_api("maya@gmail.com").unwrap();
        gmail_cfg.account = "maya@gmail.com".into();
        store::write_credentials(root.path(), Some(&gmail_cfg.to_credentials())).unwrap();
        store::write_landed(
            root.path(),
            &[store::LandedRecord {
                copy_digest: None,
                mailbox_id: None,
                key: "gm:legacy-1".into(),
                day: "2026-12-01".into(),
                segment: "seg-gmail-1".into(),
                segment_rel: "2026-12-01/seg-gmail-1".into(),
                sha256: "deadbeef".into(),
                landed_at: "2026-12-01T12:00:00Z".into(),
                run_id: "run-g1".into(),
            }],
        )
        .unwrap();
        *http.account.lock().unwrap() = "bob@outlook.com".into();
        *http.subject.lock().unwrap() = "sub-b".into();
        let (st, done) = finish_flow(
            router,
            json!({"purpose": "connect", "replace_existing": true, "broker_redirect_uri": redirect}),
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{done}");
        assert_eq!(done["snapshot"]["provider"], "microsoft");
        assert_eq!(done["snapshot"]["account"], "bob@outlook.com");
        assert!(
            !uids_path.exists(),
            "old Account A microsoft-uids.json must be cleared on switch"
        );
        assert!(
            store::read_landed(root.path())
                .unwrap()
                .iter()
                .any(|r| r.key == "gm:legacy-1"),
            "switching Gmail -> Microsoft must keep previously landed Gmail exchanges"
        );
        wait_until_idle(&svc).await;
        microsoft_sign_in::cancel_active_attempt();
    }

    #[tokio::test]
    async fn microsoft_device_code_flow_deterministic_clock_errors_cancel_and_supersede() {
        let _lock = MICROSOFT_ROUTE_LOCK.lock().await;
        microsoft_sign_in::cancel_active_attempt();

        let root = crate::test_support::established_root();
        let http = Arc::new(ScriptedMicrosoftHttp::new("maya@outlook.com", "sub-dc"));
        let clock = Arc::new(DeterministicClock::new());
        let svc = EmailService::with_opener(
            root.path().to_path_buf(),
            Arc::new(|_| Err(EmailError::Cancelled)),
        )
        .with_microsoft(
            true,
            Some(MicrosoftClient {
                id: http.client_id.clone(),
            }),
            http.clone(),
            clock.clone(),
        );
        let router = crate::routes_with_email_service(
            root.path().to_path_buf(),
            solstone_core_journal_io::LockOptions::default(),
            svc.clone(),
        );

        // 1. start_device_authorization network error -> 503 network; HTTP 400 -> 502 exchange_failed.
        *http.device_start_resp.lock().unwrap() = Some(Err(SsrfFetchError::Connect));
        let mut req = Request::post("/app/sources/api/email/microsoft/start")
            .header("content-type", "application/json")
            .body(Body::from(json!({"mode": "device_code"}).to_string()))
            .unwrap();
        req.extensions_mut().insert(AccessBasis::Localhost);
        let (st, body) = read_json(router.clone().oneshot(req).await.unwrap()).await;
        assert_eq!(st, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(body["reason_code"], "network");

        *http.device_start_resp.lock().unwrap() = Some(Ok(HttpResponse {
            status: 400,
            headers: Vec::new(),
            body: br#"{"error":"invalid_client"}"#.to_vec(),
        }));
        let mut req = Request::post("/app/sources/api/email/microsoft/start")
            .header("content-type", "application/json")
            .body(Body::from(json!({"mode": "device_code"}).to_string()))
            .unwrap();
        req.extensions_mut().insert(AccessBasis::Localhost);
        let (st, body) = read_json(router.clone().oneshot(req).await.unwrap()).await;
        assert_eq!(st, StatusCode::BAD_GATEWAY);
        assert_eq!(body["reason_code"], "exchange_failed");

        // 2. Happy path: authorization_pending -> slow_down (+5s) -> Authorized!
        *http.device_poll_resps.lock().unwrap() = vec![
            Ok(HttpResponse {
                status: 400,
                headers: Vec::new(),
                body: br#"{"error":"authorization_pending"}"#.to_vec(),
            }),
            Ok(HttpResponse {
                status: 400,
                headers: Vec::new(),
                body: br#"{"error":"slow_down"}"#.to_vec(),
            }),
        ];
        let mut req = Request::post("/app/sources/api/email/microsoft/start")
            .header("content-type", "application/json")
            .body(Body::from(json!({"mode": "device_code"}).to_string()))
            .unwrap();
        req.extensions_mut().insert(AccessBasis::Localhost);
        let (st, started) = read_json(router.clone().oneshot(req).await.unwrap()).await;
        assert_eq!(st, StatusCode::OK, "{started}");
        assert_eq!(started["mode"], "device_code");
        assert_eq!(started["user_code"], "ABCD-1234");
        assert_eq!(
            started["verification_uri"],
            "https://www.microsoft.com/link"
        );
        assert_eq!(
            started["verification_uri_complete"],
            "https://www.microsoft.com/link?otc=ABCD-1234"
        );
        assert_eq!(started["expires_in"], 900);
        assert_eq!(started["interval"], 5);
        let aid = started["attempt_id"].as_str().unwrap().to_owned();
        let settled = wait_for_ms_status(&router, &aid, AccessBasis::Localhost).await;
        assert_eq!(settled["state"], "completed", "{settled}");
        assert_eq!(settled["snapshot"]["provider"], "microsoft");
        assert_eq!(settled["snapshot"]["account"], "maya@outlook.com");
        // Verify slow_down raised interval from 5s -> 10s!
        let waits = clock.waits.lock().unwrap().clone();
        assert!(waits.contains(&Duration::from_secs(5)));
        assert!(waits.contains(&Duration::from_secs(10)));
        wait_until_idle(&svc).await;

        // 3. Error matrix through background poller (access_denied, expired_token, network, no_mailbox, busy).
        for (err_resp, expected_reason, set_no_mailbox, hold_lock) in [
            (
                Some(Ok(HttpResponse {
                    status: 400,
                    headers: Vec::new(),
                    body: br#"{"error":"access_denied"}"#.to_vec(),
                })),
                "access_denied",
                false,
                false,
            ),
            (
                Some(Ok(HttpResponse {
                    status: 400,
                    headers: Vec::new(),
                    body: br#"{"error":"expired_token"}"#.to_vec(),
                })),
                "expired",
                false,
                false,
            ),
            (Some(Err(SsrfFetchError::Connect)), "network", false, false),
            (None, "no_mailbox", true, false),
            (None, "busy", false, true),
        ] {
            if let Some(resp) = err_resp {
                *http.device_poll_resps.lock().unwrap() = vec![resp];
            } else {
                http.device_poll_resps.lock().unwrap().clear();
            }
            http.no_mailbox.store(set_no_mailbox, Ordering::SeqCst);
            let _held = if hold_lock {
                Some(store::hold_sync_lock(root.path()).unwrap())
            } else {
                None
            };
            let mut req = Request::post("/app/sources/api/email/microsoft/start")
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({"mode": "device_code", "replace_existing": true}).to_string(),
                ))
                .unwrap();
            req.extensions_mut().insert(AccessBasis::Localhost);
            let (st, started) = read_json(router.clone().oneshot(req).await.unwrap()).await;
            assert_eq!(st, StatusCode::OK, "{expected_reason}: {started}");
            let aid = started["attempt_id"].as_str().unwrap().to_owned();
            let settled = wait_for_ms_status(&router, &aid, AccessBasis::Localhost).await;
            assert_eq!(settled["state"], "failed", "{expected_reason}: {settled}");
            assert_eq!(settled["reason_code"], expected_reason, "{settled}");
            if set_no_mailbox {
                assert_eq!(settled["actual_account"], "maya@outlook.com");
            }
            http.no_mailbox.store(false, Ordering::SeqCst);
        }

        // 4. Blocking device-code attempt: finish -> 400 callback_invalid keep_active: true; cancel wakes immediately!
        clock.block_until_signal.store(true, Ordering::SeqCst);
        *http.device_poll_resps.lock().unwrap() = vec![
            Ok(HttpResponse {
                status: 400,
                headers: Vec::new(),
                body: br#"{"error":"authorization_pending"}"#.to_vec(),
            }),
            Ok(HttpResponse {
                status: 400,
                headers: Vec::new(),
                body: br#"{"error":"authorization_pending"}"#.to_vec(),
            }),
        ];
        let mut req = Request::post("/app/sources/api/email/microsoft/start")
            .header("content-type", "application/json")
            .body(Body::from(
                json!({"mode": "device_code", "replace_existing": true}).to_string(),
            ))
            .unwrap();
        req.extensions_mut().insert(AccessBasis::Localhost);
        let (st, started) = read_json(router.clone().oneshot(req).await.unwrap()).await;
        assert_eq!(st, StatusCode::OK);
        let aid1 = started["attempt_id"].as_str().unwrap().to_owned();

        let mut fin = Request::post(format!("/app/sources/api/email/microsoft/finish/{aid1}"))
            .header("content-type", "application/json")
            .body(Body::from(
                json!({"callback_url": "http://localhost:49156/auth/callback?code=1&state=2"})
                    .to_string(),
            ))
            .unwrap();
        fin.extensions_mut().insert(AccessBasis::Localhost);
        let (st, body) = read_json(router.clone().oneshot(fin).await.unwrap()).await;
        assert_eq!(st, StatusCode::BAD_REQUEST);
        assert_eq!(body["reason_code"], "callback_invalid");
        assert_eq!(body["keep_active"], true);

        // Same-owner supersede cancels aid1 cleanly!
        let mut req2 = Request::post("/app/sources/api/email/microsoft/start")
            .header("content-type", "application/json")
            .body(Body::from(
                json!({"mode": "device_code", "replace_existing": true}).to_string(),
            ))
            .unwrap();
        req2.extensions_mut().insert(AccessBasis::Localhost);
        let (st, started2) = read_json(router.clone().oneshot(req2).await.unwrap()).await;
        assert_eq!(st, StatusCode::OK);
        let aid2 = started2["attempt_id"].as_str().unwrap().to_owned();
        assert_ne!(aid1, aid2);
        let s1 = wait_for_ms_status(&router, &aid1, AccessBasis::Localhost).await;
        assert_eq!(s1["state"], "cancelled");

        // Explicit cancel wakes aid2 immediately!
        let mut cancel_req = Request::post("/app/sources/api/email/microsoft/cancel")
            .header("content-type", "application/json")
            .body(Body::from(json!({"attempt_id": aid2}).to_string()))
            .unwrap();
        cancel_req.extensions_mut().insert(AccessBasis::Localhost);
        let (st, body) = read_json(router.clone().oneshot(cancel_req).await.unwrap()).await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(body["state"], "cancelled");
        let s2 = wait_for_ms_status(&router, &aid2, AccessBasis::Localhost).await;
        assert_eq!(s2["state"], "cancelled");

        microsoft_sign_in::cancel_active_attempt();
    }

    #[tokio::test]
    async fn discover_route_respects_runtime_microsoft_offered_flag() {
        let root = crate::test_support::established_root();
        let http = Arc::new(ScriptedMicrosoftHttp::new("maya@outlook.com", "sub-d"));
        let clock = Arc::new(DeterministicClock::new());

        // offered == false -> legacy `kind: "microsoft"` + `microsoft_oauth_required`.
        let svc_off = EmailService::with_opener(
            root.path().to_path_buf(),
            Arc::new(|_| Err(EmailError::Cancelled)),
        )
        .with_microsoft(false, None, http.clone(), clock.clone());
        let router_off = crate::routes_with_email_service(
            root.path().to_path_buf(),
            solstone_core_journal_io::LockOptions::default(),
            svc_off,
        );
        let (st, body) = read_json(
            router_off
                .oneshot(
                    Request::post("/app/sources/api/email/discover")
                        .header("content-type", "application/json")
                        .body(Body::from(json!({"email": "maya@outlook.com"}).to_string()))
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{body}");
        assert_eq!(body["kind"], "microsoft");
        assert_eq!(body["provider_name"], "Microsoft Outlook");
        assert_eq!(body["unsupported_reason"], "microsoft_oauth_required");

        // offered == true -> `kind: "microsoft_personal"`, unsupported_reason absent/null.
        let svc_on = EmailService::with_opener(
            root.path().to_path_buf(),
            Arc::new(|_| Err(EmailError::Cancelled)),
        )
        .with_microsoft(
            true,
            Some(MicrosoftClient {
                id: http.client_id.clone(),
            }),
            http,
            clock,
        );
        let router_on = crate::routes_with_email_service(
            root.path().to_path_buf(),
            solstone_core_journal_io::LockOptions::default(),
            svc_on,
        );
        let (st, body) = read_json(
            router_on
                .oneshot(
                    Request::post("/app/sources/api/email/discover")
                        .header("content-type", "application/json")
                        .body(Body::from(json!({"email": "maya@outlook.com"}).to_string()))
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{body}");
        assert_eq!(body["kind"], "microsoft_personal");
        assert!(body.get("unsupported_reason").is_none() || body["unsupported_reason"].is_null());
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[tokio::test]
    async fn microsoft_loopback_post_claim_failure_surfaces_without_hanging() {
        use std::io::{Read, Write};

        let _lock = MICROSOFT_ROUTE_LOCK.lock().await;
        microsoft_sign_in::cancel_active_attempt();

        let root = crate::test_support::established_root();
        let http = Arc::new(ScriptedMicrosoftHttp::new("nomail@outlook.com", "sub-loop"));
        let clock = Arc::new(DeterministicClock::new());
        let svc = EmailService::with_opener(
            root.path().to_path_buf(),
            Arc::new(|_| Err(EmailError::Cancelled)),
        )
        .with_microsoft(
            true,
            Some(MicrosoftClient {
                id: http.client_id.clone(),
            }),
            http.clone(),
            clock,
        );
        let router = crate::routes_with_email_service(
            root.path().to_path_buf(),
            solstone_core_journal_io::LockOptions::default(),
            svc,
        );

        // Desktop non-brokered loopback (`broker_redirect_uri: None`): post-claim `no_mailbox`
        // must record `failed / no_mailbox` and clear ACTIVE_ATTEMPT (never stuck in `pending`).
        for no_mailbox in [true, false] {
            http.no_mailbox.store(no_mailbox, Ordering::SeqCst);
            let mut req = Request::post("/app/sources/api/email/microsoft/start")
                .header("content-type", "application/json")
                .body(Body::from(json!({"purpose": "connect"}).to_string()))
                .unwrap();
            req.extensions_mut().insert(AccessBasis::Localhost);
            let (st, started) = read_json(router.clone().oneshot(req).await.unwrap()).await;
            assert_eq!(st, StatusCode::OK, "{started}");
            assert_eq!(started["brokered"], false);
            let aid = started["attempt_id"].as_str().unwrap().to_owned();
            let state = started["expected_state"].as_str().unwrap().to_owned();
            let redirect_uri = started["redirect_uri"].as_str().unwrap().to_owned();
            http.set_nonce_from_authorize_url(started["authorize_url"].as_str().unwrap());

            let host_port = redirect_uri
                .strip_prefix("http://")
                .unwrap()
                .split('/')
                .next()
                .unwrap()
                .to_owned();
            let port = host_port.rsplit(':').next().unwrap().to_owned();
            // Make admission fail only after a successful probe.
            let _held = (!no_mailbox).then(|| store::hold_sync_lock(root.path()).unwrap());
            tokio::task::spawn_blocking(move || {
            let mut stream =
                std::net::TcpStream::connect(format!("127.0.0.1:{port}")).expect("connect loopback");
            let req_line = format!(
                "GET /auth/callback?code=loopback-code&state={state} HTTP/1.1\r\nHost: {host_port}\r\nConnection: close\r\n\r\n"
            );
            stream.write_all(req_line.as_bytes()).unwrap();
            let mut resp = Vec::new();
            let _ = stream.read_to_end(&mut resp);
            assert!(String::from_utf8_lossy(&resp).starts_with("HTTP/1.1 400"));
        })
        .await
        .unwrap();

            let settled = wait_for_ms_status(&router, &aid, AccessBasis::Localhost).await;
            assert_eq!(settled["state"], "failed", "{settled}");
            if no_mailbox {
                assert_eq!(settled["reason_code"], "no_mailbox", "{settled}");
                assert_eq!(settled["actual_account"], "nomail@outlook.com", "{settled}");
            } else {
                assert_eq!(settled["reason_code"], "busy", "{settled}");
            }
            microsoft_sign_in::cancel_active_attempt();
        }
    }

    #[tokio::test]
    async fn microsoft_finish_claim_race_and_inflight_device_code_cancel_stay_consistent() {
        use std::sync::Barrier;

        let _lock = MICROSOFT_ROUTE_LOCK.lock().await;
        microsoft_sign_in::cancel_active_attempt();

        let root = crate::test_support::established_root();
        let http = Arc::new(ScriptedMicrosoftHttp::new("winner@outlook.com", "sub-win"));
        let clock = Arc::new(DeterministicClock::new());
        let svc = EmailService::with_opener(
            root.path().to_path_buf(),
            Arc::new(|_| Err(EmailError::Cancelled)),
        )
        .with_microsoft(
            true,
            Some(MicrosoftClient {
                id: http.client_id.clone(),
            }),
            http.clone(),
            clock.clone(),
        );
        let router = crate::routes_with_email_service(
            root.path().to_path_buf(),
            solstone_core_journal_io::LockOptions::default(),
            svc.clone(),
        );

        // 1. Concurrent /finish claim-race: valid-code loser, malformed/wrong-state loser, AND
        //    ProviderError loser all get 409 busy WITHOUT poisoning FINISHED_ATTEMPTS or aborting
        //    the winning handler, which finishes as `completed`!
        let redirect = "http://localhost:49158/auth/callback";
        let mut req = Request::post("/app/sources/api/email/microsoft/start")
            .header("content-type", "application/json")
            .body(Body::from(
                json!({"purpose": "connect", "broker_redirect_uri": redirect}).to_string(),
            ))
            .unwrap();
        req.extensions_mut().insert(AccessBasis::Localhost);
        let (st, started) = read_json(router.clone().oneshot(req).await.unwrap()).await;
        assert_eq!(st, StatusCode::OK);
        let aid = started["attempt_id"].as_str().unwrap().to_owned();
        let state = started["expected_state"].as_str().unwrap().to_owned();
        http.set_nonce_from_authorize_url(started["authorize_url"].as_str().unwrap());

        let entered = Arc::new(Barrier::new(2));
        let release = Arc::new(Barrier::new(2));
        let entered_hook = Arc::clone(&entered);
        let release_hook = Arc::clone(&release);
        *http.probe_hook.lock().unwrap() = Some(Box::new(move || {
            entered_hook.wait();
            release_hook.wait();
        }));

        let r_win = router.clone();
        let aid_win = aid.clone();
        let cb_url = format!("{redirect}?code=win-code&state={state}");
        let cb_win = cb_url.clone();
        let win_task = tokio::spawn(async move {
            let mut fin =
                Request::post(format!("/app/sources/api/email/microsoft/finish/{aid_win}"))
                    .header("content-type", "application/json")
                    .body(Body::from(json!({"callback_url": cb_win}).to_string()))
                    .unwrap();
            fin.extensions_mut().insert(AccessBasis::Localhost);
            read_json(r_win.oneshot(fin).await.unwrap()).await
        });

        // Wait until the winning request has claimed the attempt and is paused inside probe_mailbox_in_memory.
        tokio::task::spawn_blocking(move || entered.wait())
            .await
            .unwrap();

        // Losing concurrent /finish (valid code, wrong-state paste, AND access_denied error)
        // must all return 409 busy without poisoning FINISHED_ATTEMPTS or waking/cancelling the winner!
        for losing_url in [
            cb_url.clone(),
            format!("{redirect}?code=bad&state=wrong-state"),
            format!("{redirect}?error=access_denied&state={state}"),
        ] {
            let mut lose_req =
                Request::post(format!("/app/sources/api/email/microsoft/finish/{aid}"))
                    .header("content-type", "application/json")
                    .body(Body::from(json!({"callback_url": losing_url}).to_string()))
                    .unwrap();
            lose_req.extensions_mut().insert(AccessBasis::Localhost);
            let (lose_st, lose_body) =
                read_json(router.clone().oneshot(lose_req).await.unwrap()).await;
            assert_eq!(lose_st, StatusCode::CONFLICT, "{losing_url}: {lose_body}");
            assert_eq!(
                lose_body["reason_code"], "busy",
                "{losing_url}: {lose_body}"
            );
        }

        // Release winner -> succeeds and status reports `completed` (not poisoned by loser)!
        tokio::task::spawn_blocking(move || release.wait())
            .await
            .unwrap();
        let (win_st, win_body) = win_task.await.unwrap();
        assert_eq!(win_st, StatusCode::OK, "{win_body}");
        assert_eq!(win_body["state"], "completed");
        let final_st = wait_for_ms_status(&router, &aid, AccessBasis::Localhost).await;
        assert_eq!(final_st["state"], "completed", "{final_st}");
        wait_until_idle(&svc).await;

        // 3. In-flight Device Code cancel during probe_mailbox_in_memory must NOT overwrite connected mailbox!
        *http.account.lock().unwrap() = "intruder@outlook.com".into();
        *http.subject.lock().unwrap() = "sub-intruder".into();
        http.device_poll_resps.lock().unwrap().clear();
        let dc_entered = Arc::new(Barrier::new(2));
        let dc_release = Arc::new(Barrier::new(2));
        let dc_entered_hook = Arc::clone(&dc_entered);
        let dc_release_hook = Arc::clone(&dc_release);
        *http.probe_hook.lock().unwrap() = Some(Box::new(move || {
            dc_entered_hook.wait();
            dc_release_hook.wait();
        }));
        let mut dc_req = Request::post("/app/sources/api/email/microsoft/start")
            .header("content-type", "application/json")
            .body(Body::from(
                json!({"mode": "device_code", "replace_existing": true}).to_string(),
            ))
            .unwrap();
        dc_req.extensions_mut().insert(AccessBasis::Localhost);
        let (st, dc_started) = read_json(router.clone().oneshot(dc_req).await.unwrap()).await;
        assert_eq!(st, StatusCode::OK);
        let dc_aid = dc_started["attempt_id"].as_str().unwrap().to_owned();

        // Wait until Device Code poller has received Authorized and entered probe_mailbox_in_memory.
        tokio::task::spawn_blocking(move || dc_entered.wait())
            .await
            .unwrap();

        // Cancel while in flight, then release probe!
        let mut cancel_req = Request::post("/app/sources/api/email/microsoft/cancel")
            .header("content-type", "application/json")
            .body(Body::from(json!({"attempt_id": dc_aid}).to_string()))
            .unwrap();
        cancel_req.extensions_mut().insert(AccessBasis::Localhost);
        let (cst, _) = read_json(router.clone().oneshot(cancel_req).await.unwrap()).await;
        assert_eq!(cst, StatusCode::OK);
        tokio::task::spawn_blocking(move || dc_release.wait())
            .await
            .unwrap();
        tokio::time::sleep(Duration::from_millis(50)).await;

        let dc_status = wait_for_ms_status(&router, &dc_aid, AccessBasis::Localhost).await;
        assert_eq!(dc_status["state"], "cancelled", "{dc_status}");
        let creds_after = store::read_credentials(root.path()).unwrap().unwrap();
        assert_eq!(
            creds_after.account, "winner@outlook.com",
            "cancelled Device Code attempt must never overwrite connected credentials"
        );
        let tokens_after = CustodyMicrosoftTokenStore::new(root.path())
            .load()
            .unwrap()
            .unwrap();
        assert_eq!(
            tokens_after.subject, "sub-win",
            "cancelled Device Code attempt must never overwrite custody tokens"
        );

        microsoft_sign_in::cancel_active_attempt();
    }

    #[tokio::test]
    async fn switching_google_to_microsoft_withdraws_google_grant_and_late_state_error_keeps_saved_tokens()
     {
        let _lock = MICROSOFT_ROUTE_LOCK.lock().await;
        microsoft_sign_in::cancel_active_attempt();

        let mailbox = google_mailbox();
        keep_gmail_sign_in(
            &mailbox.svc,
            GmailSignInPurpose::Connect,
            granted(GOOGLE_ACCOUNT),
        )
        .unwrap();
        wait_until_idle(&mailbox.svc).await;

        let ms_http = Arc::new(ScriptedMicrosoftHttp::new("maya@outlook.com", "sub-switch"));
        let clock = Arc::new(DeterministicClock::new());
        let svc = mailbox.svc.clone().with_microsoft(
            true,
            Some(MicrosoftClient {
                id: ms_http.client_id.clone(),
            }),
            ms_http.clone(),
            clock,
        );
        let router = crate::routes_with_email_service(
            mailbox.path().to_path_buf(),
            solstone_core_journal_io::LockOptions::default(),
            svc.clone(),
        );

        let redirect = "http://localhost:49159/auth/callback";
        let mut req = Request::post("/app/sources/api/email/microsoft/start")
            .header("content-type", "application/json")
            .body(Body::from(
                json!({
                    "purpose": "connect",
                    "replace_existing": true,
                    "broker_redirect_uri": redirect
                })
                .to_string(),
            ))
            .unwrap();
        req.extensions_mut().insert(AccessBasis::Localhost);
        let (st, started) = read_json(router.clone().oneshot(req).await.unwrap()).await;
        assert_eq!(st, StatusCode::OK, "{started}");
        let aid = started["attempt_id"].as_str().unwrap().to_owned();
        let state = started["expected_state"].as_str().unwrap().to_owned();
        ms_http.set_nonce_from_authorize_url(started["authorize_url"].as_str().unwrap());

        let mut fin = Request::post(format!("/app/sources/api/email/microsoft/finish/{aid}"))
            .header("content-type", "application/json")
            .body(Body::from(
                json!({"callback_url": format!("{redirect}?code=ms-1&state={state}")}).to_string(),
            ))
            .unwrap();
        fin.extensions_mut().insert(AccessBasis::Localhost);
        let (st, fin_body) = read_json(router.clone().oneshot(fin).await.unwrap()).await;
        assert_eq!(st, StatusCode::OK, "{fin_body}");
        wait_until_idle(&svc).await;

        // Switching from Google to Microsoft withdrew the replaced Google grant and cleared gmail-sign-in.json.
        assert_eq!(*mailbox.withdrawals.lock().unwrap(), ["token=refresh-1"]);
        assert!(!mailbox.path().join("config/gmail-sign-in.json").exists());
        assert_eq!(
            store::read_credentials(mailbox.path())
                .unwrap()
                .unwrap()
                .account,
            "maya@outlook.com"
        );

        // A late state.json write failure AFTER write_credentials must not roll back the newly saved Microsoft tokens.
        let state_path = mailbox.path().join("config/email/state.json");
        std::fs::remove_file(&state_path).unwrap();
        std::fs::create_dir(&state_path).unwrap();
        *ms_http.account.lock().unwrap() = "second@outlook.com".into();
        *ms_http.subject.lock().unwrap() = "sub-second".into();
        let mut req2 = Request::post("/app/sources/api/email/microsoft/start")
            .header("content-type", "application/json")
            .body(Body::from(
                json!({
                    "purpose": "connect",
                    "replace_existing": true,
                    "broker_redirect_uri": redirect
                })
                .to_string(),
            ))
            .unwrap();
        req2.extensions_mut().insert(AccessBasis::Localhost);
        let (st, started2) = read_json(router.clone().oneshot(req2).await.unwrap()).await;
        assert_eq!(st, StatusCode::OK, "{started2}");
        let aid2 = started2["attempt_id"].as_str().unwrap().to_owned();
        let state2 = started2["expected_state"].as_str().unwrap().to_owned();
        ms_http.set_nonce_from_authorize_url(started2["authorize_url"].as_str().unwrap());

        let mut fin2 = Request::post(format!("/app/sources/api/email/microsoft/finish/{aid2}"))
            .header("content-type", "application/json")
            .body(Body::from(
                json!({"callback_url": format!("{redirect}?code=ms-2&state={state2}")}).to_string(),
            ))
            .unwrap();
        fin2.extensions_mut().insert(AccessBasis::Localhost);
        let (st, _) = read_json(router.clone().oneshot(fin2).await.unwrap()).await;
        assert_ne!(st, StatusCode::OK);
        assert_eq!(
            store::read_credentials(mailbox.path())
                .unwrap()
                .unwrap()
                .account,
            "second@outlook.com"
        );
        assert_eq!(
            CustodyMicrosoftTokenStore::new(mailbox.path())
                .load()
                .unwrap()
                .unwrap()
                .subject,
            "sub-second"
        );

        microsoft_sign_in::cancel_active_attempt();
    }

    #[test]
    fn microsoft_sign_in_offered_matches_core_email_compile_flag() {
        assert_eq!(
            microsoft_sign_in_offered(),
            solstone_core_email::microsoft::compiled_sign_in_offered()
        );
    }
}

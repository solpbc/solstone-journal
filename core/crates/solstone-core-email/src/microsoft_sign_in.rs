// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Sign in with Microsoft (personal Outlook/Hotmail/Live/MSN) attempt state
//! machine: PKCE S256 browser/broker flow and RFC 8628 Device Code flow.
//!
//! All pre-commit checks (granted scope allowlist, RS256 OIDC ID-token
//! verification, reconnect subject binding, and zero-disk Graph mailbox probe)
//! execute here before the web layer acquires `sync.lock` or touches custody.

use std::collections::BTreeMap;
use std::fmt;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use solstone_core_oauth::callback::{
    AttemptGate, CallbackCopy, CallbackError, CallbackOutcome, CallbackPolicy, ClaimResult,
    ClaimSource, LoopbackBindSpec, LoopbackHost, LoopbackListener, parse_callback_url,
    receive_loopback_callback_with_copy, respond_to_callback_stream_with_copy,
};
use solstone_core_oauth::device_code::{
    DeviceAuthorization, DeviceCodeError, DevicePollStep, SLOW_DOWN_INCREMENT_SECS,
    poll_device_token_once, start_device_authorization,
};
use solstone_core_oauth::oidc::{JwksCache, OidcVerifyError};
use solstone_core_oauth::ssrf::OAuthHttpClient;
use solstone_core_oauth::store::now_unix_secs;
use solstone_core_oauth::{code_challenge_s256, random_token};

use crate::error::EmailError;
use crate::imap::{MailboxInfo, WireAudit};
use crate::microsoft::{
    DEVICE_CODE_URL, MICROSOFT_REQUEST_SCOPES, MicrosoftClient, MicrosoftProbeError,
    MicrosoftWireError, StoredMicrosoftTokens, TOKEN_URL, authorization_url, exchange_code,
    is_view_only_scope, probe_mailbox_in_memory_with_reconnect_hint, verify_consumer_id_token,
};

pub const MICROSOFT_LOOPBACK_PATH: &str = "/auth/callback";
pub const MICROSOFT_CUSTOM_SCHEME_REDIRECT: &str = "solstone://oauth/callback";
pub const BROWSER_ATTEMPT_EXPIRATION_SECS: u64 = 600;
pub const FINISHED_RETENTION_SECS: u64 = 900;

/// Why the owner is signing in with Microsoft.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MicrosoftSignInPurpose {
    Connect,
    Reconnect,
}

impl MicrosoftSignInPurpose {
    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "" | "connect" => Some(Self::Connect),
            "reconnect" => Some(Self::Reconnect),
            _ => None,
        }
    }
}

/// Transport mode for one Microsoft sign-in attempt.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MicrosoftSignInMode {
    Browser,
    DeviceCode,
}

impl MicrosoftSignInMode {
    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "" | "browser" => Some(Self::Browser),
            "device_code" => Some(Self::DeviceCode),
            _ => None,
        }
    }

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Browser => "browser",
            Self::DeviceCode => "device_code",
        }
    }
}

/// Closed status-state enum for `GET /app/sources/api/email/microsoft/status/{attempt_id}`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MicrosoftAttemptState {
    Pending,
    Completed,
    Failed,
    Cancelled,
}

/// Closed `reason_code` vocabulary aligned with the UI seam contract.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MicrosoftSignInReason {
    MicrosoftSignInUnavailable,
    OwnerRequired,
    AttemptOwnerMismatch,
    Busy,
    MailboxSwitchConfirmationRequired,
    AccountMismatch,
    NoMailbox,
    ScopeMismatch,
    AccessDenied,
    Expired,
    CallbackInvalid,
    InvalidRedirectUri,
    Network,
    ExchangeFailed,
}

impl MicrosoftSignInReason {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::MicrosoftSignInUnavailable => "microsoft_sign_in_unavailable",
            Self::OwnerRequired => "owner_required",
            Self::AttemptOwnerMismatch => "attempt_owner_mismatch",
            Self::Busy => "busy",
            Self::MailboxSwitchConfirmationRequired => "mailbox_switch_confirmation_required",
            Self::AccountMismatch => "account_mismatch",
            Self::NoMailbox => "no_mailbox",
            Self::ScopeMismatch => "scope_mismatch",
            Self::AccessDenied => "access_denied",
            Self::Expired => "expired",
            Self::CallbackInvalid => "callback_invalid",
            Self::InvalidRedirectUri => "invalid_redirect_uri",
            Self::Network => "network",
            Self::ExchangeFailed => "exchange_failed",
        }
    }
}

/// Structured failure returned by Microsoft sign-in start, finish, or polling.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MicrosoftSignInFailure {
    pub reason_code: MicrosoftSignInReason,
    pub error: String,
    pub expected_account: Option<String>,
    pub actual_account: Option<String>,
    pub keep_active: bool,
}

impl MicrosoftSignInFailure {
    #[must_use]
    pub fn new(reason_code: MicrosoftSignInReason, error: impl Into<String>) -> Self {
        Self {
            reason_code,
            error: error.into(),
            expected_account: None,
            actual_account: None,
            keep_active: false,
        }
    }

    #[must_use]
    pub fn callback_invalid_keep_active(error: impl Into<String>) -> Self {
        Self {
            reason_code: MicrosoftSignInReason::CallbackInvalid,
            error: error.into(),
            expected_account: None,
            actual_account: None,
            keep_active: true,
        }
    }

    #[must_use]
    pub fn account_mismatch(expected: &str, actual: &str) -> Self {
        Self {
            reason_code: MicrosoftSignInReason::AccountMismatch,
            error: "signed in with a different Microsoft account than the connected mailbox"
                .to_owned(),
            expected_account: Some(expected.to_owned()),
            actual_account: Some(actual.to_owned()),
            keep_active: false,
        }
    }

    #[must_use]
    pub fn no_mailbox(actual_account: Option<String>) -> Self {
        Self {
            reason_code: MicrosoftSignInReason::NoMailbox,
            error: "this Microsoft account does not have an Outlook.com mailbox".to_owned(),
            expected_account: None,
            actual_account,
            keep_active: false,
        }
    }
}

/// Immediately-wakeable cancellation signal for Device Code background polling.
#[derive(Clone, Default)]
pub struct DeviceCodeWake {
    inner: Arc<(Mutex<bool>, Condvar)>,
}

impl DeviceCodeWake {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn signal(&self) {
        let (lock, cvar) = &*self.inner;
        let mut cancelled = lock.lock().unwrap_or_else(|e| e.into_inner());
        *cancelled = true;
        cvar.notify_all();
    }

    #[must_use]
    pub fn is_signalled(&self) -> bool {
        let (lock, _) = &*self.inner;
        *lock.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Sleep up to `dur`, returning immediately with `true` if signalled before timeout.
    #[must_use]
    pub fn wait_timeout(&self, dur: Duration) -> bool {
        let (lock, cvar) = &*self.inner;
        let guard = lock.lock().unwrap_or_else(|e| e.into_inner());
        if *guard {
            return true;
        }
        let (guard, _) = cvar
            .wait_timeout_while(guard, dur, |cancelled| !*cancelled)
            .unwrap_or_else(|e| e.into_inner());
        *guard
    }
}

/// Clock/waiter abstraction for RFC 8628 polling so unit tests run with zero sleeps.
pub trait DeviceCodeClock: Send + Sync {
    fn now_unix(&self) -> u64;
    /// Wait for `dur` unless `wake` fires. Returns `true` if cancelled.
    fn wait(&self, dur: Duration, wake: &DeviceCodeWake) -> bool;
}

#[derive(Clone, Copy, Default)]
pub struct SystemDeviceCodeClock;

impl DeviceCodeClock for SystemDeviceCodeClock {
    fn now_unix(&self) -> u64 {
        now_unix_secs()
    }

    fn wait(&self, dur: Duration, wake: &DeviceCodeWake) -> bool {
        wake.wait_timeout(dur)
    }
}

/// One in-flight Microsoft sign-in attempt (browser PKCE or Device Code).
#[derive(Clone)]
pub struct MicrosoftSignInAttempt {
    pub attempt_id: String,
    pub purpose: MicrosoftSignInPurpose,
    pub mode: MicrosoftSignInMode,
    pub replace_existing: bool,
    pub expected_subject: Option<String>,
    pub expected_account: Option<String>,
    pub authorize_url: Option<String>,
    pub expected_state: Option<String>,
    pub redirect_uri: Option<String>,
    code_verifier: Option<String>,
    nonce: Option<String>,
    pub device_auth: Option<DeviceAuthorization>,
    pub created_at_unix: u64,
    pub expires_in_secs: u64,
    pub gate: AttemptGate,
    pub wake: DeviceCodeWake,
    installing: bool,
    pub listener: Option<Arc<LoopbackListener>>,
    /// `None` for localhost; `Some(cid)` for a paired client device.
    pub owner_id: Option<String>,
}

impl fmt::Debug for MicrosoftSignInAttempt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MicrosoftSignInAttempt")
            .field("attempt_id", &self.attempt_id)
            .field("purpose", &self.purpose)
            .field("mode", &self.mode)
            .field("replace_existing", &self.replace_existing)
            .field("created_at_unix", &self.created_at_unix)
            .field("expires_in_secs", &self.expires_in_secs)
            .finish_non_exhaustive()
    }
}

/// Verified tokens and zero-disk mailbox probe ready for `keep_microsoft_sign_in`.
#[derive(Clone, Debug)]
pub struct GrantedMicrosoftSignIn {
    pub tokens: StoredMicrosoftTokens,
    pub account: String,
    pub subject: String,
    pub mailboxes: Vec<MailboxInfo>,
}

/// Status payload for `GET /app/sources/api/email/microsoft/status/{attempt_id}`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MicrosoftSignInStatus {
    pub state: MicrosoftAttemptState,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<MicrosoftSignInMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_in_remaining: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason_code: Option<MicrosoftSignInReason>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected_account: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actual_account: Option<String>,
}

impl MicrosoftSignInStatus {
    fn pending(mode: MicrosoftSignInMode, remaining: u64) -> Self {
        Self {
            state: MicrosoftAttemptState::Pending,
            mode: Some(mode),
            expires_in_remaining: Some(remaining),
            reason_code: None,
            error: None,
            expected_account: None,
            actual_account: None,
        }
    }

    fn completed() -> Self {
        Self {
            state: MicrosoftAttemptState::Completed,
            mode: None,
            expires_in_remaining: None,
            reason_code: None,
            error: None,
            expected_account: None,
            actual_account: None,
        }
    }

    fn cancelled() -> Self {
        Self {
            state: MicrosoftAttemptState::Cancelled,
            mode: None,
            expires_in_remaining: None,
            reason_code: None,
            error: None,
            expected_account: None,
            actual_account: None,
        }
    }

    fn failed(failure: &MicrosoftSignInFailure) -> Self {
        Self {
            state: MicrosoftAttemptState::Failed,
            mode: None,
            expires_in_remaining: None,
            reason_code: Some(failure.reason_code),
            error: Some(failure.error.clone()),
            expected_account: failure.expected_account.clone(),
            actual_account: failure.actual_account.clone(),
        }
    }
}

/// Allowed broker redirect URIs for Microsoft consumer public clients:
/// - `solstone://oauth/callback`
/// - `http://localhost:<1024..=65535>/auth/callback`
/// - `http://127.0.0.1:<1024..=65535>/auth/callback`
#[must_use]
pub fn is_allowed_microsoft_broker_redirect_uri(raw: &str) -> bool {
    if raw == MICROSOFT_CUSTOM_SCHEME_REDIRECT {
        return true;
    }
    let rest = raw
        .strip_prefix("http://localhost:")
        .or_else(|| raw.strip_prefix("http://127.0.0.1:"));
    let Some(rest) = rest else {
        return false;
    };
    let Some(port_str) = rest.strip_suffix(MICROSOFT_LOOPBACK_PATH) else {
        return false;
    };
    if !(4..=5).contains(&port_str.len())
        || !port_str.bytes().all(|b| b.is_ascii_digit())
        || port_str.starts_with('0')
    {
        return false;
    }
    port_str.parse::<u16>().is_ok_and(|port| port >= 1024)
}

#[derive(Debug)]
pub enum MicrosoftBeginError {
    InvalidRedirectUri,
    Busy,
    Network(String),
    ExchangeFailed(String),
    StartFailed(EmailError),
}

impl fmt::Display for MicrosoftBeginError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidRedirectUri => f.write_str(
                "broker_redirect_uri must be http://localhost:<port>/auth/callback, http://127.0.0.1:<port>/auth/callback, or solstone://oauth/callback",
            ),
            Self::Busy => f.write_str("another Microsoft sign-in is already in progress"),
            Self::Network(msg) => write!(f, "could not reach Microsoft: {msg}"),
            Self::ExchangeFailed(msg) => write!(f, "Microsoft rejected sign-in start: {msg}"),
            Self::StartFailed(err) => err.fmt(f),
        }
    }
}

impl std::error::Error for MicrosoftBeginError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MicrosoftOwnerMismatch;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MicrosoftAttemptLookupError {
    OwnerMismatch,
    Ended(MicrosoftAttemptState, Option<MicrosoftSignInFailure>),
}

enum FinishedOutcome {
    Completed,
    Cancelled,
    Failed(MicrosoftSignInFailure),
}

struct FinishedAttempt {
    ended_at_unix: u64,
    owner_id: Option<String>,
    outcome: FinishedOutcome,
}

static ACTIVE_ATTEMPT: Mutex<Option<MicrosoftSignInAttempt>> = Mutex::new(None);
static FINISHED_ATTEMPTS: Mutex<BTreeMap<String, FinishedAttempt>> = Mutex::new(BTreeMap::new());

fn is_attempt_expired(attempt: &MicrosoftSignInAttempt, now: u64) -> bool {
    attempt.gate.is_expired(now)
        || now.saturating_sub(attempt.created_at_unix) >= attempt.expires_in_secs
}

fn record_finished_in(
    finished: &mut BTreeMap<String, FinishedAttempt>,
    attempt: &MicrosoftSignInAttempt,
    outcome: FinishedOutcome,
) {
    let now = now_unix_secs();
    finished.retain(|_, rec| now.saturating_sub(rec.ended_at_unix) < FINISHED_RETENTION_SECS);
    finished
        .entry(attempt.attempt_id.clone())
        .or_insert(FinishedAttempt {
            ended_at_unix: now,
            owner_id: attempt.owner_id.clone(),
            outcome,
        });
}

fn evict_expired_active(
    active: &mut Option<MicrosoftSignInAttempt>,
    finished: &mut BTreeMap<String, FinishedAttempt>,
) {
    let now = now_unix_secs();
    if active
        .as_ref()
        .is_some_and(|a| !a.installing && is_attempt_expired(a, now))
        && let Some(expired) = active.take()
    {
        expired.gate.cancel();
        expired.wake.signal();
        record_finished_in(
            finished,
            &expired,
            FinishedOutcome::Failed(MicrosoftSignInFailure::new(
                MicrosoftSignInReason::Expired,
                "Microsoft sign-in expired before completing",
            )),
        );
    }
}

/// Clear all active/finished Microsoft sign-in state (tests only).
#[cfg(test)]
pub fn reset_attempts_for_tests() {
    let mut active = ACTIVE_ATTEMPT.lock().unwrap_or_else(|e| e.into_inner());
    let mut finished = FINISHED_ATTEMPTS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(prev) = active.take() {
        prev.gate.cancel();
        prev.wake.signal();
    }
    finished.clear();
}

/// Start a browser PKCE S256 Microsoft sign-in attempt (native broker or journal loopback).
#[allow(clippy::too_many_arguments)]
pub fn begin_browser_attempt(
    client: &MicrosoftClient,
    purpose: MicrosoftSignInPurpose,
    replace_existing: bool,
    expected_subject: Option<String>,
    expected_account: Option<String>,
    login_hint: Option<&str>,
    prompt_select_account: bool,
    broker_redirect_uri: Option<&str>,
    owner_id: Option<&str>,
) -> std::result::Result<MicrosoftSignInAttempt, MicrosoftBeginError> {
    let broker_uri = broker_redirect_uri.map(str::trim).filter(|s| !s.is_empty());
    if let Some(uri) = broker_uri
        && !is_allowed_microsoft_broker_redirect_uri(uri)
    {
        return Err(MicrosoftBeginError::InvalidRedirectUri);
    }

    // Enforce cross-owner exclusivity before binding any loopback socket.
    {
        let mut active = ACTIVE_ATTEMPT.lock().unwrap_or_else(|e| e.into_inner());
        let mut finished = FINISHED_ATTEMPTS.lock().unwrap_or_else(|e| e.into_inner());
        evict_expired_active(&mut active, &mut finished);
        if let Some(existing) = active.as_ref()
            && (existing.installing || existing.owner_id.as_deref() != owner_id)
        {
            return Err(MicrosoftBeginError::Busy);
        }
    }

    let attempt_id = random_token(16).map_err(|_| {
        MicrosoftBeginError::StartFailed(EmailError::Unreachable("random failed".into()))
    })?;
    let expected_state = random_token(24).map_err(|_| {
        MicrosoftBeginError::StartFailed(EmailError::Unreachable("random failed".into()))
    })?;
    let code_verifier = random_token(32).map_err(|_| {
        MicrosoftBeginError::StartFailed(EmailError::Unreachable("random failed".into()))
    })?;
    let nonce = random_token(16).map_err(|_| {
        MicrosoftBeginError::StartFailed(EmailError::Unreachable("random failed".into()))
    })?;
    let challenge = code_challenge_s256(&code_verifier);

    let (listener, redirect_uri) = match broker_uri {
        Some(uri) => (None, uri.to_owned()),
        None => {
            let spec =
                LoopbackBindSpec::ephemeral(LoopbackHost::Localhost, MICROSOFT_LOOPBACK_PATH);
            let bound = LoopbackListener::bind(&spec).map_err(|err| {
                MicrosoftBeginError::StartFailed(EmailError::Unreachable(err.to_string()))
            })?;
            let uri = bound.redirect_uri().to_owned();
            (Some(Arc::new(bound)), uri)
        }
    };

    let effective_hint = login_hint
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .or(expected_account.as_deref());
    let authorize_url = authorization_url(
        &client.id,
        &redirect_uri,
        &expected_state,
        &challenge,
        &nonce,
        effective_hint,
        prompt_select_account,
    );
    let now = now_unix_secs();
    let attempt = MicrosoftSignInAttempt {
        attempt_id,
        purpose,
        mode: MicrosoftSignInMode::Browser,
        replace_existing,
        expected_subject,
        expected_account,
        authorize_url: Some(authorize_url),
        expected_state: Some(expected_state),
        redirect_uri: Some(redirect_uri),
        code_verifier: Some(code_verifier),
        nonce: Some(nonce),
        device_auth: None,
        created_at_unix: now,
        expires_in_secs: BROWSER_ATTEMPT_EXPIRATION_SECS,
        gate: AttemptGate::new(now, BROWSER_ATTEMPT_EXPIRATION_SECS),
        wake: DeviceCodeWake::new(),
        installing: false,
        listener,
        owner_id: owner_id.map(str::to_owned),
    };

    install_active_attempt(attempt.clone(), owner_id)?;
    Ok(attempt)
}

/// Start an RFC 8628 Device Code Microsoft sign-in attempt.
#[allow(clippy::too_many_arguments)]
pub fn begin_device_code_attempt(
    http: &dyn OAuthHttpClient,
    client: &MicrosoftClient,
    purpose: MicrosoftSignInPurpose,
    replace_existing: bool,
    expected_subject: Option<String>,
    expected_account: Option<String>,
    owner_id: Option<&str>,
) -> std::result::Result<MicrosoftSignInAttempt, MicrosoftBeginError> {
    {
        let mut active = ACTIVE_ATTEMPT.lock().unwrap_or_else(|e| e.into_inner());
        let mut finished = FINISHED_ATTEMPTS.lock().unwrap_or_else(|e| e.into_inner());
        evict_expired_active(&mut active, &mut finished);
        if let Some(existing) = active.as_ref()
            && (existing.installing || existing.owner_id.as_deref() != owner_id)
        {
            return Err(MicrosoftBeginError::Busy);
        }
    }

    let device_auth = start_device_authorization(
        http,
        DEVICE_CODE_URL,
        &client.id,
        Some(MICROSOFT_REQUEST_SCOPES),
        None,
    )
    .map_err(|err| match err {
        DeviceCodeError::Fetch(fe) => MicrosoftBeginError::Network(fe.to_string()),
        other => MicrosoftBeginError::ExchangeFailed(other.to_string()),
    })?;

    let attempt_id = random_token(16).map_err(|_| {
        MicrosoftBeginError::StartFailed(EmailError::Unreachable("random failed".into()))
    })?;
    let now = now_unix_secs();
    let expires_in = device_auth.expires_in.max(60);
    let attempt = MicrosoftSignInAttempt {
        attempt_id,
        purpose,
        mode: MicrosoftSignInMode::DeviceCode,
        replace_existing,
        expected_subject,
        expected_account,
        authorize_url: None,
        expected_state: None,
        redirect_uri: None,
        code_verifier: None,
        nonce: None,
        device_auth: Some(device_auth),
        created_at_unix: now,
        expires_in_secs: expires_in,
        gate: AttemptGate::new(now, expires_in),
        wake: DeviceCodeWake::new(),
        installing: false,
        listener: None,
        owner_id: owner_id.map(str::to_owned),
    };

    install_active_attempt(attempt.clone(), owner_id)?;
    Ok(attempt)
}

fn install_active_attempt(
    attempt: MicrosoftSignInAttempt,
    owner_id: Option<&str>,
) -> std::result::Result<(), MicrosoftBeginError> {
    let mut active = ACTIVE_ATTEMPT.lock().unwrap_or_else(|e| e.into_inner());
    let mut finished = FINISHED_ATTEMPTS.lock().unwrap_or_else(|e| e.into_inner());
    evict_expired_active(&mut active, &mut finished);
    if let Some(existing) = active.as_ref()
        && (existing.installing || existing.owner_id.as_deref() != owner_id)
    {
        return Err(MicrosoftBeginError::Busy);
    }
    if let Some(prev) = active.replace(attempt) {
        prev.gate.cancel();
        prev.wake.signal();
        record_finished_in(&mut finished, &prev, FinishedOutcome::Cancelled);
    }
    Ok(())
}

/// Look up an active attempt by id for `owner_id`.
pub fn active_attempt_named_for_owner(
    attempt_id: &str,
    owner_id: Option<&str>,
) -> std::result::Result<MicrosoftSignInAttempt, MicrosoftAttemptLookupError> {
    let mut active = ACTIVE_ATTEMPT.lock().unwrap_or_else(|e| e.into_inner());
    let mut finished = FINISHED_ATTEMPTS.lock().unwrap_or_else(|e| e.into_inner());
    evict_expired_active(&mut active, &mut finished);
    if let Some(a) = active.as_ref()
        && a.attempt_id == attempt_id
    {
        if a.owner_id.as_deref() != owner_id {
            return Err(MicrosoftAttemptLookupError::OwnerMismatch);
        }
        return Ok(a.clone());
    }
    if let Some(rec) = finished.get(attempt_id) {
        if rec.owner_id.as_deref() != owner_id {
            return Err(MicrosoftAttemptLookupError::OwnerMismatch);
        }
        return Err(match &rec.outcome {
            FinishedOutcome::Completed => {
                MicrosoftAttemptLookupError::Ended(MicrosoftAttemptState::Completed, None)
            }
            FinishedOutcome::Cancelled => {
                MicrosoftAttemptLookupError::Ended(MicrosoftAttemptState::Cancelled, None)
            }
            FinishedOutcome::Failed(f) => {
                MicrosoftAttemptLookupError::Ended(MicrosoftAttemptState::Failed, Some(f.clone()))
            }
        });
    }
    Err(MicrosoftAttemptLookupError::Ended(
        MicrosoftAttemptState::Failed,
        Some(MicrosoftSignInFailure::new(
            MicrosoftSignInReason::Expired,
            "sign-in attempt not found or expired",
        )),
    ))
}

/// Read the polling status of `attempt_id` for `owner_id`.
pub fn attempt_status_for_owner(
    attempt_id: &str,
    owner_id: Option<&str>,
) -> std::result::Result<MicrosoftSignInStatus, MicrosoftOwnerMismatch> {
    let mut active = ACTIVE_ATTEMPT.lock().unwrap_or_else(|e| e.into_inner());
    let mut finished = FINISHED_ATTEMPTS.lock().unwrap_or_else(|e| e.into_inner());
    evict_expired_active(&mut active, &mut finished);
    if let Some(a) = active.as_ref()
        && a.attempt_id == attempt_id
    {
        if a.owner_id.as_deref() != owner_id {
            return Err(MicrosoftOwnerMismatch);
        }
        let elapsed = now_unix_secs().saturating_sub(a.created_at_unix);
        let remaining = a.expires_in_secs.saturating_sub(elapsed);
        return Ok(MicrosoftSignInStatus::pending(a.mode, remaining));
    }
    if let Some(rec) = finished.get(attempt_id) {
        if rec.owner_id.as_deref() != owner_id {
            return Err(MicrosoftOwnerMismatch);
        }
        return Ok(match &rec.outcome {
            FinishedOutcome::Completed => MicrosoftSignInStatus::completed(),
            FinishedOutcome::Cancelled => MicrosoftSignInStatus::cancelled(),
            FinishedOutcome::Failed(f) => MicrosoftSignInStatus::failed(f),
        });
    }
    Ok(MicrosoftSignInStatus::failed(&MicrosoftSignInFailure::new(
        MicrosoftSignInReason::Expired,
        "sign-in attempt not found or expired",
    )))
}

/// Past this point only the installer can report the outcome.
pub fn begin_install(attempt: &MicrosoftSignInAttempt) -> bool {
    let mut active = ACTIVE_ATTEMPT.lock().unwrap_or_else(|e| e.into_inner());
    let mut finished = FINISHED_ATTEMPTS.lock().unwrap_or_else(|e| e.into_inner());
    evict_expired_active(&mut active, &mut finished);
    let Some(current) = active.as_mut().filter(|a| {
        a.attempt_id == attempt.attempt_id && a.owner_id == attempt.owner_id && !a.installing
    }) else {
        return false;
    };
    current.installing = true;
    true
}

/// Mark `attempt` completed and clear it from `ACTIVE_ATTEMPT`.
pub fn finish_completed(attempt: &MicrosoftSignInAttempt) {
    let mut active = ACTIVE_ATTEMPT.lock().unwrap_or_else(|e| e.into_inner());
    let mut finished = FINISHED_ATTEMPTS.lock().unwrap_or_else(|e| e.into_inner());
    record_finished_in(&mut finished, attempt, FinishedOutcome::Completed);
    if active
        .as_ref()
        .is_some_and(|a| a.attempt_id == attempt.attempt_id)
    {
        active.take();
    }
    attempt.gate.cancel();
    attempt.wake.signal();
}

/// Mark `attempt` failed and clear it from `ACTIVE_ATTEMPT`.
pub fn finish_failed(attempt: &MicrosoftSignInAttempt, failure: &MicrosoftSignInFailure) {
    let mut active = ACTIVE_ATTEMPT.lock().unwrap_or_else(|e| e.into_inner());
    let mut finished = FINISHED_ATTEMPTS.lock().unwrap_or_else(|e| e.into_inner());
    record_finished_in(
        &mut finished,
        attempt,
        FinishedOutcome::Failed(failure.clone()),
    );
    if active
        .as_ref()
        .is_some_and(|a| a.attempt_id == attempt.attempt_id)
    {
        active.take();
    }
    attempt.gate.cancel();
    attempt.wake.signal();
}

/// Mark `attempt` cancelled and clear it from `ACTIVE_ATTEMPT`.
pub fn finish_cancelled(attempt: &MicrosoftSignInAttempt) {
    let mut active = ACTIVE_ATTEMPT.lock().unwrap_or_else(|e| e.into_inner());
    let mut finished = FINISHED_ATTEMPTS.lock().unwrap_or_else(|e| e.into_inner());
    record_finished_in(&mut finished, attempt, FinishedOutcome::Cancelled);
    if active
        .as_ref()
        .is_some_and(|a| a.attempt_id == attempt.attempt_id)
    {
        active.take();
    }
    attempt.gate.cancel();
    attempt.wake.signal();
}

/// Cancel the active attempt owned by `owner_id`.
///
/// If `attempt_id_filter` is `Some(id)` and does not match the active attempt,
/// the active attempt is left untouched (so a stale cancel never aborts a newer attempt).
pub fn cancel_attempt_for_owner(
    owner_id: Option<&str>,
    attempt_id_filter: Option<&str>,
) -> std::result::Result<bool, MicrosoftOwnerMismatch> {
    let mut active = ACTIVE_ATTEMPT.lock().unwrap_or_else(|e| e.into_inner());
    let mut finished = FINISHED_ATTEMPTS.lock().unwrap_or_else(|e| e.into_inner());
    evict_expired_active(&mut active, &mut finished);
    let Some(current) = active.as_ref() else {
        return Ok(false);
    };
    if let Some(target_id) = attempt_id_filter
        && current.attempt_id != target_id
    {
        // Only raise owner mismatch if the caller named a finished attempt owned by someone else.
        if let Some(rec) = finished.get(target_id)
            && rec.owner_id.as_deref() != owner_id
        {
            return Err(MicrosoftOwnerMismatch);
        }
        return Ok(false);
    }
    if current.owner_id.as_deref() != owner_id {
        return Err(MicrosoftOwnerMismatch);
    }
    if current.installing {
        return Ok(false);
    }
    let cancelled = active.take().expect("checked");
    cancelled.gate.cancel();
    cancelled.wake.signal();
    record_finished_in(&mut finished, &cancelled, FinishedOutcome::Cancelled);
    Ok(true)
}

/// Cancel a pending Microsoft sign-in attempt (used at shutdown and in tests).
pub fn cancel_active_attempt() {
    let mut active = ACTIVE_ATTEMPT.lock().unwrap_or_else(|e| e.into_inner());
    let mut finished = FINISHED_ATTEMPTS.lock().unwrap_or_else(|e| e.into_inner());
    if !active.as_ref().is_some_and(|a| a.installing)
        && let Some(cancelled) = active.take()
    {
        cancelled.gate.cancel();
        cancelled.wake.signal();
        record_finished_in(&mut finished, &cancelled, FinishedOutcome::Cancelled);
    }
}

/// Validate exchanged tokens, verify the RS256 OIDC ID token, check reconnect
/// subject binding, and perform the zero-disk mailbox probe.
#[allow(clippy::too_many_arguments)]
fn verify_and_probe_tokens(
    http: &dyn OAuthHttpClient,
    jwks_cache: &JwksCache,
    client: &MicrosoftClient,
    purpose: MicrosoftSignInPurpose,
    expected_subject: Option<&str>,
    expected_account: Option<&str>,
    expected_nonce: Option<&str>,
    access_token: String,
    refresh_token: Option<String>,
    expires_at_ms: Option<i64>,
    scope: &str,
    id_token: Option<&str>,
) -> std::result::Result<GrantedMicrosoftSignIn, MicrosoftSignInFailure> {
    if !is_view_only_scope(scope) {
        return Err(MicrosoftSignInFailure::new(
            MicrosoftSignInReason::ScopeMismatch,
            "Microsoft returned permissions outside view-only mail",
        ));
    }
    let Some(refresh_token) = refresh_token.filter(|s| !s.is_empty()) else {
        return Err(MicrosoftSignInFailure::new(
            MicrosoftSignInReason::ScopeMismatch,
            "Microsoft did not grant offline refresh access",
        ));
    };
    let Some(id_token) = id_token.filter(|s| !s.is_empty()) else {
        return Err(MicrosoftSignInFailure::new(
            MicrosoftSignInReason::ExchangeFailed,
            "Microsoft did not return an OIDC ID token",
        ));
    };

    let now_unix = Timestamp::now().as_second();
    let verified = verify_consumer_id_token(
        http,
        jwks_cache,
        &client.id,
        id_token,
        expected_nonce,
        now_unix,
    )
    .map_err(|err| match err {
        OidcVerifyError::JwksFetch(_) => {
            MicrosoftSignInFailure::new(MicrosoftSignInReason::Network, err.to_string())
        }
        other => {
            MicrosoftSignInFailure::new(MicrosoftSignInReason::ExchangeFailed, other.to_string())
        }
    })?;

    let id_email = verified
        .email
        .as_deref()
        .or(verified.preferred_username.as_deref());

    if purpose == MicrosoftSignInPurpose::Reconnect {
        let Some(exp_sub) = expected_subject.filter(|s| !s.is_empty()) else {
            return Err(MicrosoftSignInFailure::new(
                MicrosoftSignInReason::ExchangeFailed,
                "no Microsoft mailbox subject is recorded to reconnect",
            ));
        };
        if verified.subject != exp_sub {
            let actual = id_email.unwrap_or("another Microsoft account");
            let expected = expected_account.unwrap_or("the connected mailbox");
            return Err(MicrosoftSignInFailure::account_mismatch(expected, actual));
        }
    }

    let reconnect_hint = if purpose == MicrosoftSignInPurpose::Reconnect {
        expected_account
    } else {
        None
    };
    let probed =
        probe_mailbox_in_memory_with_reconnect_hint(http, &access_token, id_email, reconnect_hint)
            .map_err(|err| match err {
                MicrosoftProbeError::NoMailbox { actual_account } => {
                    MicrosoftSignInFailure::no_mailbox(actual_account)
                }
                MicrosoftProbeError::Network(msg) => {
                    MicrosoftSignInFailure::new(MicrosoftSignInReason::Network, msg)
                }
                MicrosoftProbeError::Failed(msg) => {
                    MicrosoftSignInFailure::new(MicrosoftSignInReason::ExchangeFailed, msg)
                }
            })?;

    let tokens = StoredMicrosoftTokens {
        access_token,
        refresh_token: Some(refresh_token),
        expires_at_ms,
        account: probed.account.clone(),
        subject: verified.subject.clone(),
    };
    Ok(GrantedMicrosoftSignIn {
        tokens,
        account: probed.account,
        subject: verified.subject,
        mailboxes: probed.mailboxes,
    })
}

/// Distinct outcomes for [`receive_and_exchange_browser`] so claim-loss and
/// pre-claim cancellation never swallow post-claim errors or poison the winner's state.
#[derive(Debug)]
pub enum BrowserReceiveError {
    /// Another handler (loopback or paste) already claimed this attempt.
    ClaimLost,
    /// The attempt was explicitly cancelled or superseded before committing.
    Cancelled,
    /// A real failure owned by this caller (respecting `failure.keep_active`).
    Failed(MicrosoftSignInFailure),
}

fn listener_failure(gate: &AttemptGate, error: CallbackError) -> BrowserReceiveError {
    match gate.try_claim(ClaimSource::Loopback, now_unix_secs()) {
        ClaimResult::AlreadyClaimed { .. } => BrowserReceiveError::ClaimLost,
        ClaimResult::Cancelled => BrowserReceiveError::Cancelled,
        ClaimResult::Expired | ClaimResult::Claimed => match error {
            CallbackError::Cancelled => BrowserReceiveError::Cancelled,
            CallbackError::Timeout => BrowserReceiveError::Failed(MicrosoftSignInFailure::new(
                MicrosoftSignInReason::Expired,
                "Microsoft sign-in timed out",
            )),
            other => BrowserReceiveError::Failed(MicrosoftSignInFailure::new(
                MicrosoftSignInReason::ExchangeFailed,
                other.to_string(),
            )),
        },
    }
}

/// Receive a browser PKCE callback (loopback listener OR pasted/brokered URL),
/// exchange the code, verify the OIDC ID token + scopes, and probe the mailbox.
/// Deliver the browser result only after the winning worker commits the grant.
#[allow(clippy::too_many_arguments)]
pub fn receive_and_exchange_browser<T>(
    http: &dyn OAuthHttpClient,
    jwks_cache: &JwksCache,
    client: &MicrosoftClient,
    attempt: &MicrosoftSignInAttempt,
    callback_input: Option<&str>,
    timeout: Duration,
    copy: &CallbackCopy,
    commit: impl FnOnce(GrantedMicrosoftSignIn) -> std::result::Result<T, BrowserReceiveError>,
) -> std::result::Result<T, BrowserReceiveError> {
    if attempt.mode != MicrosoftSignInMode::Browser {
        return Err(BrowserReceiveError::Failed(
            MicrosoftSignInFailure::callback_invalid_keep_active(
                "this sign-in uses a short code, not a callback address",
            ),
        ));
    }
    let expected_state = attempt.expected_state.as_deref().ok_or_else(|| {
        BrowserReceiveError::Failed(MicrosoftSignInFailure::new(
            MicrosoftSignInReason::ExchangeFailed,
            "missing OAuth state on browser attempt",
        ))
    })?;
    let redirect_uri = attempt.redirect_uri.as_deref().ok_or_else(|| {
        BrowserReceiveError::Failed(MicrosoftSignInFailure::new(
            MicrosoftSignInReason::ExchangeFailed,
            "missing redirect_uri on browser attempt",
        ))
    })?;
    let code_verifier = attempt.code_verifier.as_deref().ok_or_else(|| {
        BrowserReceiveError::Failed(MicrosoftSignInFailure::new(
            MicrosoftSignInReason::ExchangeFailed,
            "missing PKCE verifier on browser attempt",
        ))
    })?;

    let policy = CallbackPolicy::new(expected_state.to_owned(), redirect_uri.to_owned());

    let (code, claim_source, mut loopback_stream) = match callback_input {
        Some(raw) => match parse_callback_url(raw, &policy) {
            CallbackOutcome::Accepted(cb) => (cb.code, ClaimSource::BrokerOrPaste, None),
            CallbackOutcome::ProviderError { error, .. } => {
                match attempt
                    .gate
                    .try_claim(ClaimSource::BrokerOrPaste, now_unix_secs())
                {
                    ClaimResult::Claimed => {
                        let reason = if error == "access_denied" {
                            MicrosoftSignInReason::AccessDenied
                        } else {
                            MicrosoftSignInReason::ExchangeFailed
                        };
                        return Err(BrowserReceiveError::Failed(MicrosoftSignInFailure::new(
                            reason,
                            format!("Microsoft returned {error}"),
                        )));
                    }
                    ClaimResult::AlreadyClaimed { .. } => {
                        return Err(BrowserReceiveError::ClaimLost);
                    }
                    ClaimResult::Cancelled => return Err(BrowserReceiveError::Cancelled),
                    ClaimResult::Expired => {
                        return Err(BrowserReceiveError::Failed(MicrosoftSignInFailure::new(
                            MicrosoftSignInReason::Expired,
                            "Microsoft sign-in expired before completion",
                        )));
                    }
                }
            }
            CallbackOutcome::InvalidForAttempt(_) | CallbackOutcome::Ignored(_) => {
                return Err(BrowserReceiveError::Failed(
                    MicrosoftSignInFailure::callback_invalid_keep_active(
                        "invalid or mismatched sign-in callback address",
                    ),
                ));
            }
        },
        None => {
            let Some(listener) = attempt.listener.as_ref() else {
                return Err(BrowserReceiveError::Failed(MicrosoftSignInFailure::new(
                    MicrosoftSignInReason::ExchangeFailed,
                    "browser attempt has no loopback listener",
                )));
            };
            let cancel_flag = attempt.gate.cancel_flag();
            let mut delivery =
                receive_loopback_callback_with_copy(listener, &policy, timeout, &cancel_flag, copy)
                    .map_err(|err| listener_failure(&attempt.gate, err))?;
            match delivery.outcome {
                CallbackOutcome::Accepted(cb) => {
                    (cb.code, ClaimSource::Loopback, Some(delivery.stream))
                }
                CallbackOutcome::ProviderError { error, .. } => {
                    respond_to_callback_stream_with_copy(Some(&mut delivery.stream), false, copy);
                    match attempt
                        .gate
                        .try_claim(ClaimSource::Loopback, now_unix_secs())
                    {
                        ClaimResult::Claimed => {
                            let reason = if error == "access_denied" {
                                MicrosoftSignInReason::AccessDenied
                            } else {
                                MicrosoftSignInReason::ExchangeFailed
                            };
                            return Err(BrowserReceiveError::Failed(MicrosoftSignInFailure::new(
                                reason,
                                format!("Microsoft returned {error}"),
                            )));
                        }
                        ClaimResult::AlreadyClaimed { .. } => {
                            return Err(BrowserReceiveError::ClaimLost);
                        }
                        ClaimResult::Cancelled => return Err(BrowserReceiveError::Cancelled),
                        ClaimResult::Expired => {
                            return Err(BrowserReceiveError::Failed(MicrosoftSignInFailure::new(
                                MicrosoftSignInReason::Expired,
                                "Microsoft sign-in expired before completion",
                            )));
                        }
                    }
                }
                CallbackOutcome::InvalidForAttempt(_) | CallbackOutcome::Ignored(_) => {
                    respond_to_callback_stream_with_copy(Some(&mut delivery.stream), false, copy);
                    match attempt
                        .gate
                        .try_claim(ClaimSource::Loopback, now_unix_secs())
                    {
                        ClaimResult::Claimed => {
                            return Err(BrowserReceiveError::Failed(MicrosoftSignInFailure::new(
                                MicrosoftSignInReason::CallbackInvalid,
                                "invalid loopback sign-in callback",
                            )));
                        }
                        ClaimResult::AlreadyClaimed { .. } => {
                            return Err(BrowserReceiveError::ClaimLost);
                        }
                        ClaimResult::Cancelled => return Err(BrowserReceiveError::Cancelled),
                        ClaimResult::Expired => {
                            return Err(BrowserReceiveError::Failed(MicrosoftSignInFailure::new(
                                MicrosoftSignInReason::Expired,
                                "Microsoft sign-in expired before completion",
                            )));
                        }
                    }
                }
            }
        }
    };

    match attempt.gate.try_claim(claim_source, now_unix_secs()) {
        ClaimResult::Claimed => {}
        ClaimResult::Expired => {
            respond_to_callback_stream_with_copy(loopback_stream.as_mut(), false, copy);
            return Err(BrowserReceiveError::Failed(MicrosoftSignInFailure::new(
                MicrosoftSignInReason::Expired,
                "Microsoft sign-in expired before completion",
            )));
        }
        ClaimResult::AlreadyClaimed { .. } => {
            respond_to_callback_stream_with_copy(loopback_stream.as_mut(), false, copy);
            return Err(BrowserReceiveError::ClaimLost);
        }
        ClaimResult::Cancelled => {
            respond_to_callback_stream_with_copy(loopback_stream.as_mut(), false, copy);
            return Err(BrowserReceiveError::Cancelled);
        }
    }

    let mut audit = WireAudit::default();
    let exchanged =
        match exchange_code(http, &mut audit, client, redirect_uri, &code, code_verifier) {
            Ok(tok) => tok,
            Err(err) => {
                respond_to_callback_stream_with_copy(loopback_stream.as_mut(), false, copy);
                return Err(BrowserReceiveError::Failed(match err {
                    MicrosoftWireError::Network(msg) => {
                        MicrosoftSignInFailure::new(MicrosoftSignInReason::Network, msg)
                    }
                    other => MicrosoftSignInFailure::new(
                        MicrosoftSignInReason::ExchangeFailed,
                        EmailError::from(other).to_string(),
                    ),
                }));
            }
        };

    if attempt.wake.is_signalled() {
        respond_to_callback_stream_with_copy(loopback_stream.as_mut(), false, copy);
        return Err(BrowserReceiveError::Cancelled);
    }

    let result = verify_and_probe_tokens(
        http,
        jwks_cache,
        client,
        attempt.purpose,
        attempt.expected_subject.as_deref(),
        attempt.expected_account.as_deref(),
        attempt.nonce.as_deref(),
        exchanged.access_token,
        exchanged.refresh_token,
        exchanged.expires_at_ms,
        &exchanged.scope,
        exchanged.id_token.as_deref(),
    );

    if attempt.wake.is_signalled() {
        respond_to_callback_stream_with_copy(loopback_stream.as_mut(), false, copy);
        return Err(BrowserReceiveError::Cancelled);
    }

    let result = result.map_err(BrowserReceiveError::Failed).and_then(commit);
    respond_to_callback_stream_with_copy(loopback_stream.as_mut(), result.is_ok(), copy);
    result
}

/// Poll an active RFC 8628 Device Code attempt until authorized, denied, expired,
/// or cancelled; then verify scopes, RS256 ID token, subject, and mailbox.
pub fn poll_device_code_and_exchange(
    http: &dyn OAuthHttpClient,
    jwks_cache: &JwksCache,
    client: &MicrosoftClient,
    attempt: &MicrosoftSignInAttempt,
    clock: &dyn DeviceCodeClock,
) -> std::result::Result<GrantedMicrosoftSignIn, DevicePollTerminal> {
    let Some(auth) = attempt.device_auth.as_ref() else {
        return Err(DevicePollTerminal::Failed(MicrosoftSignInFailure::new(
            MicrosoftSignInReason::ExchangeFailed,
            "missing device authorization state",
        )));
    };
    let deadline_unix = clock.now_unix().saturating_add(auth.expires_in);
    let mut interval_secs = auth.interval.max(1);

    loop {
        if attempt.gate.cancel_flag().load(Ordering::Acquire) || attempt.wake.is_signalled() {
            return Err(DevicePollTerminal::Cancelled);
        }
        if clock.now_unix() >= deadline_unix {
            return Err(DevicePollTerminal::Failed(MicrosoftSignInFailure::new(
                MicrosoftSignInReason::Expired,
                "Microsoft sign-in code expired",
            )));
        }

        match poll_device_token_once(http, TOKEN_URL, &client.id, &auth.device_code, None) {
            Ok(DevicePollStep::Authorized(tokens)) => {
                if attempt.gate.cancel_flag().load(Ordering::Acquire) || attempt.wake.is_signalled()
                {
                    return Err(DevicePollTerminal::Cancelled);
                }
                match attempt
                    .gate
                    .try_claim(ClaimSource::Loopback, clock.now_unix())
                {
                    ClaimResult::Claimed => {}
                    ClaimResult::Cancelled => return Err(DevicePollTerminal::Cancelled),
                    ClaimResult::Expired => {
                        return Err(DevicePollTerminal::Failed(MicrosoftSignInFailure::new(
                            MicrosoftSignInReason::Expired,
                            "Microsoft sign-in code expired",
                        )));
                    }
                    ClaimResult::AlreadyClaimed { .. } => {
                        return Err(DevicePollTerminal::Failed(MicrosoftSignInFailure::new(
                            MicrosoftSignInReason::Busy,
                            "Microsoft sign-in was already claimed",
                        )));
                    }
                }
                let scope = tokens.scopes.join(" ");
                let expires_at_ms = tokens.expires_in.map(|ei| {
                    Timestamp::now()
                        .as_millisecond()
                        .saturating_add((ei as i64).saturating_mul(1000))
                });
                let granted = verify_and_probe_tokens(
                    http,
                    jwks_cache,
                    client,
                    attempt.purpose,
                    attempt.expected_subject.as_deref(),
                    attempt.expected_account.as_deref(),
                    None,
                    tokens.access_token,
                    tokens.refresh_token,
                    expires_at_ms,
                    &scope,
                    tokens.id_token.as_deref(),
                )
                .map_err(DevicePollTerminal::Failed)?;
                if attempt.wake.is_signalled() {
                    return Err(DevicePollTerminal::Cancelled);
                }
                return Ok(granted);
            }
            Ok(DevicePollStep::Pending) => {}
            Ok(DevicePollStep::SlowDown) => {
                interval_secs = interval_secs.saturating_add(SLOW_DOWN_INCREMENT_SECS);
            }
            Ok(DevicePollStep::AccessDenied) => {
                return Err(DevicePollTerminal::Failed(MicrosoftSignInFailure::new(
                    MicrosoftSignInReason::AccessDenied,
                    "sign-in was cancelled on Microsoft's site",
                )));
            }
            Ok(DevicePollStep::Expired) => {
                return Err(DevicePollTerminal::Failed(MicrosoftSignInFailure::new(
                    MicrosoftSignInReason::Expired,
                    "Microsoft sign-in code expired",
                )));
            }
            Err(DeviceCodeError::Fetch(fe)) => {
                return Err(DevicePollTerminal::Failed(MicrosoftSignInFailure::new(
                    MicrosoftSignInReason::Network,
                    fe.to_string(),
                )));
            }
            Err(other) => {
                return Err(DevicePollTerminal::Failed(MicrosoftSignInFailure::new(
                    MicrosoftSignInReason::ExchangeFailed,
                    other.to_string(),
                )));
            }
        }

        if clock.wait(Duration::from_secs(interval_secs), &attempt.wake) {
            return Err(DevicePollTerminal::Cancelled);
        }
    }
}

/// Terminal outcome for [`poll_device_code_and_exchange`].
#[derive(Debug)]
pub enum DevicePollTerminal {
    Cancelled,
    Failed(MicrosoftSignInFailure),
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;
    use std::sync::atomic::AtomicU64;
    use std::time::Instant;

    use serde_json::json;
    use solstone_core_oauth::oidc::MICROSOFT_CONSUMERS_ISSUER;
    use solstone_core_oauth::oidc::test_signer::{jwks_json, sign_rs256_id_token};
    use solstone_core_oauth::ssrf::{HttpRequest, HttpResponse, SsrfFetchError};

    use super::*;

    #[test]
    fn listener_timeout_cannot_retire_the_paste_winner() {
        let now = now_unix_secs();
        let gate = AttemptGate::new(now, 60);
        assert_eq!(
            gate.try_claim(ClaimSource::BrokerOrPaste, now),
            ClaimResult::Claimed
        );
        assert!(matches!(
            listener_failure(&gate, CallbackError::Timeout),
            BrowserReceiveError::ClaimLost
        ));
    }

    const CLIENT_ID: &str = "00000000-0000-4000-8000-000000000001";

    struct ScriptedHttp {
        responses: Mutex<VecDeque<std::result::Result<HttpResponse, SsrfFetchError>>>,
        requests: Mutex<Vec<HttpRequest>>,
    }

    impl ScriptedHttp {
        fn new(responses: Vec<std::result::Result<HttpResponse, SsrfFetchError>>) -> Self {
            Self {
                responses: Mutex::new(VecDeque::from(responses)),
                requests: Mutex::new(Vec::new()),
            }
        }

        fn ok_json(val: serde_json::Value) -> std::result::Result<HttpResponse, SsrfFetchError> {
            Ok(HttpResponse {
                status: 200,
                headers: vec![],
                body: val.to_string().into_bytes(),
            })
        }

        fn err_json(
            status: u16,
            val: serde_json::Value,
        ) -> std::result::Result<HttpResponse, SsrfFetchError> {
            Ok(HttpResponse {
                status,
                headers: vec![],
                body: val.to_string().into_bytes(),
            })
        }
    }

    impl OAuthHttpClient for ScriptedHttp {
        fn send(&self, request: &HttpRequest) -> std::result::Result<HttpResponse, SsrfFetchError> {
            self.requests.lock().unwrap().push(request.clone());
            self.responses
                .lock()
                .unwrap()
                .pop_front()
                .unwrap_or(Err(SsrfFetchError::Connect))
        }
    }

    struct DeterministicClock {
        now: AtomicU64,
        waits: Mutex<Vec<Duration>>,
    }

    impl DeterministicClock {
        fn new(start: u64) -> Self {
            Self {
                now: AtomicU64::new(start),
                waits: Mutex::new(Vec::new()),
            }
        }
    }

    impl DeviceCodeClock for DeterministicClock {
        fn now_unix(&self) -> u64 {
            self.now.load(Ordering::SeqCst)
        }

        fn wait(&self, dur: Duration, wake: &DeviceCodeWake) -> bool {
            if wake.is_signalled() {
                return true;
            }
            self.waits.lock().unwrap().push(dur);
            self.now.fetch_add(dur.as_secs(), Ordering::SeqCst);
            wake.is_signalled()
        }
    }

    #[test]
    fn allowed_broker_redirect_uri_validator() {
        assert!(is_allowed_microsoft_broker_redirect_uri(
            "solstone://oauth/callback"
        ));
        assert!(is_allowed_microsoft_broker_redirect_uri(
            "http://localhost:54321/auth/callback"
        ));
        assert!(is_allowed_microsoft_broker_redirect_uri(
            "http://127.0.0.1:49152/auth/callback"
        ));
        assert!(!is_allowed_microsoft_broker_redirect_uri(
            "http://localhost:80/auth/callback"
        ));
        assert!(!is_allowed_microsoft_broker_redirect_uri(
            "http://localhost:54321/callback"
        ));
        assert!(!is_allowed_microsoft_broker_redirect_uri(
            "https://evil.example/auth/callback"
        ));
        assert!(!is_allowed_microsoft_broker_redirect_uri(
            "solstone://oauth/other"
        ));
    }

    #[test]
    fn device_code_wake_interrupts_condvar_immediately_without_waiting_poll_interval() {
        let wake = DeviceCodeWake::new();
        let wake_bg = wake.clone();
        let ready = Arc::new(std::sync::Barrier::new(2));
        let ready_bg = Arc::clone(&ready);
        let started = Instant::now();
        let handle = std::thread::spawn(move || {
            ready_bg.wait();
            wake_bg.wait_timeout(Duration::from_secs(30))
        });
        ready.wait();
        wake.signal();
        let cancelled = handle.join().expect("join");
        assert!(cancelled);
        assert!(
            started.elapsed() < Duration::from_secs(2),
            "condvar wake took {:?}",
            started.elapsed()
        );
    }

    #[test]
    fn device_code_poller_handles_pending_slow_down_and_completes_with_zero_sleep() {
        let now_unix = Timestamp::now().as_second();
        let id_token = sign_rs256_id_token(
            "kid-1",
            &json!({
                "iss": MICROSOFT_CONSUMERS_ISSUER,
                "aud": CLIENT_ID,
                "sub": "sub-device-001",
                "exp": now_unix + 3600,
                "email": "maya@outlook.com",
            }),
        );
        let http = ScriptedHttp::new(vec![
            ScriptedHttp::err_json(400, json!({"error": "authorization_pending"})),
            ScriptedHttp::err_json(400, json!({"error": "slow_down"})),
            ScriptedHttp::ok_json(json!({
                "access_token": "ms-access-1",
                "refresh_token": "ms-refresh-1",
                "token_type": "Bearer",
                "expires_in": 3600,
                "scope": "https://graph.microsoft.com/Mail.Read openid",
                "id_token": id_token,
            })),
            Ok(HttpResponse {
                status: 200,
                headers: vec![],
                body: jwks_json("kid-1").into_bytes(),
            }),
            ScriptedHttp::ok_json(json!({
                "id": "u1",
                "mail": "maya@outlook.com",
                "userPrincipalName": "maya@outlook.com"
            })),
            ScriptedHttp::ok_json(json!({
                "id": "folder-sent",
                "displayName": "Sent Items",
                "totalItemCount": 3
            })),
        ]);
        let attempt = MicrosoftSignInAttempt {
            attempt_id: "att-1".into(),
            purpose: MicrosoftSignInPurpose::Connect,
            mode: MicrosoftSignInMode::DeviceCode,
            replace_existing: false,
            expected_subject: None,
            expected_account: None,
            authorize_url: None,
            expected_state: None,
            redirect_uri: None,
            code_verifier: None,
            nonce: None,
            device_auth: Some(DeviceAuthorization {
                device_code: "dev-code-1".into(),
                user_code: "C9M4K2P7".into(),
                verification_uri: "https://www.microsoft.com/link".into(),
                verification_uri_complete: None,
                expires_in: 900,
                interval: 5,
            }),
            created_at_unix: 1000,
            expires_in_secs: 900,
            gate: AttemptGate::new(1000, 900),
            wake: DeviceCodeWake::new(),
            installing: false,
            listener: None,
            owner_id: None,
        };
        let clock = DeterministicClock::new(1000);
        let jwks = JwksCache::new();
        let client = MicrosoftClient {
            id: CLIENT_ID.to_owned(),
        };
        let granted = poll_device_code_and_exchange(&http, &jwks, &client, &attempt, &clock)
            .expect("device code succeeds");
        assert_eq!(granted.account, "maya@outlook.com");
        assert_eq!(granted.subject, "sub-device-001");
        let waits = clock.waits.lock().unwrap().clone();
        assert_eq!(waits, vec![Duration::from_secs(5), Duration::from_secs(10)]);
    }

    #[test]
    fn verify_and_probe_reconnect_hint_honors_verified_subject_boundary_only() {
        let now_unix = Timestamp::now().as_second();
        let openid_only_token = |sub: &str| {
            sign_rs256_id_token(
                "kid-1",
                &json!({
                    "iss": MICROSOFT_CONSUMERS_ISSUER,
                    "aud": CLIENT_ID,
                    "sub": sub,
                    "exp": now_unix + 3600,
                }),
            )
        };
        let client = MicrosoftClient {
            id: CLIENT_ID.to_owned(),
        };
        let jwks_resp = || {
            Ok(HttpResponse {
                status: 200,
                headers: vec![],
                body: jwks_json("kid-1").into_bytes(),
            })
        };
        let shadow_sentitems = || {
            ScriptedHttp::ok_json(json!({
                "@odata.context": "https://graph.microsoft.com/v1.0/$metadata#users('outlook_FF0582EF67273CD7%40outlook.com')/mailFolders/$entity",
                "id": "folder-sent",
                "displayName": "Sent Items",
                "totalItemCount": 0
            }))
        };

        // (a) Reconnect with matching `sub`, `/me` 403, openid-only ID token, empty Sent Items,
        //     and shadow `@odata.context` preserves `expected_account`.
        let jwks = JwksCache::new();
        let http_ok = ScriptedHttp::new(vec![
            jwks_resp(),
            ScriptedHttp::err_json(403, json!({"error": {"code": "UnknownError"}})),
            shadow_sentitems(),
            ScriptedHttp::ok_json(json!({"value": []})),
        ]);
        let granted = verify_and_probe_tokens(
            &http_ok,
            &jwks,
            &client,
            MicrosoftSignInPurpose::Reconnect,
            Some("sub-bound-1"),
            Some("maya.alias@outlook.com"),
            None,
            "at-1".into(),
            Some("rt-1".into()),
            Some(9_999_999_999_000),
            "https://graph.microsoft.com/Mail.Read openid",
            Some(&openid_only_token("sub-bound-1")),
        )
        .expect("matching reconnect preserves expected_account");
        assert_eq!(granted.account, "maya.alias@outlook.com");
        assert_eq!(granted.subject, "sub-bound-1");

        // (b) Reconnect with mismatched `sub` and openid-only ID token fails with AccountMismatch
        //     BEFORE probing Graph (0 Graph requests consumed).
        let http_mismatch = ScriptedHttp::new(vec![jwks_resp()]);
        let err = verify_and_probe_tokens(
            &http_mismatch,
            &JwksCache::new(),
            &client,
            MicrosoftSignInPurpose::Reconnect,
            Some("sub-bound-1"),
            Some("maya.alias@outlook.com"),
            None,
            "at-2".into(),
            Some("rt-2".into()),
            Some(9_999_999_999_000),
            "https://graph.microsoft.com/Mail.Read openid",
            Some(&openid_only_token("sub-different-2")),
        )
        .expect_err("mismatched subject must fail");
        assert_eq!(err.reason_code, MicrosoftSignInReason::AccountMismatch);
        assert_eq!(
            err.expected_account.as_deref(),
            Some("maya.alias@outlook.com")
        );

        // (c) Connect NEVER inherits `expected_account` as a reconnect hint (falls back to shadow @odata.context).
        let http_connect = ScriptedHttp::new(vec![
            jwks_resp(),
            ScriptedHttp::err_json(403, json!({"error": {"code": "UnknownError"}})),
            shadow_sentitems(),
            ScriptedHttp::ok_json(json!({"value": []})),
        ]);
        let granted_connect = verify_and_probe_tokens(
            &http_connect,
            &JwksCache::new(),
            &client,
            MicrosoftSignInPurpose::Connect,
            None,
            Some("must.not.inherit@outlook.com"),
            None,
            "at-3".into(),
            Some("rt-3".into()),
            Some(9_999_999_999_000),
            "https://graph.microsoft.com/Mail.Read openid",
            Some(&openid_only_token("sub-new-3")),
        )
        .expect("connect resolves from mailbox probe without expected_account");
        assert_eq!(
            granted_connect.account,
            "outlook_ff0582ef67273cd7@outlook.com"
        );
    }
}

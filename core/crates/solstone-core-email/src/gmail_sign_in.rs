// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Sign in with Google from the email page.
//!
//! The same shape as the open-provider sign-in attempt in [`crate::oauth`]:
//! the browser is handed Google's authorization page, the journal waits on a
//! loopback callback or takes a pasted callback address, and the page polls
//! the attempt's status. PKCE, the build's desktop client, and the view-only
//! `gmail.readonly` scope alone. The journal exchanges the code itself.
//!
//! Every check that can refuse the sign-in (scope, the Google account) runs
//! here, before anything is stored or reset.

use std::collections::BTreeMap;
use std::fmt;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use solstone_core_oauth::callback::{
    AttemptGate, CallbackCopy, CallbackError, CallbackOutcome, CallbackPolicy, ClaimResult,
    ClaimSource, LoopbackBindSpec, LoopbackHost, LoopbackListener, parse_callback_url,
    receive_loopback_callback_with_copy, respond_to_callback_stream_with_copy,
};
use solstone_core_oauth::ssrf::OAuthHttpClient;
use solstone_core_oauth::store::now_unix_secs;
use solstone_core_oauth::{code_challenge_s256, random_token};

use crate::error::{EmailError, Result};
use crate::gmail::{GoogleClient, StoredGmailTokens, authorization_url, exchange_code};
use crate::oauth::EmailOAuthAttemptState;

pub const GMAIL_LOOPBACK_PATH: &str = "/callback";
pub const GOOGLE_ISSUER: &str = "https://accounts.google.com";
pub const ATTEMPT_EXPIRATION_SECS: u64 = 600;

/// Why the owner is signing in with Google.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GmailSignInPurpose {
    /// Connect a new mailbox read through the Gmail API.
    Connect,
    /// Replace the connected Gmail mailbox's app password with a sign-in.
    Switch,
    /// Sign the connected Gmail mailbox in again.
    Reconnect,
}

impl GmailSignInPurpose {
    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "connect" => Some(Self::Connect),
            "switch" => Some(Self::Switch),
            "reconnect" => Some(Self::Reconnect),
            _ => None,
        }
    }

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Connect => "connect",
            Self::Switch => "switch",
            Self::Reconnect => "reconnect",
        }
    }
}

/// One in-flight Google sign-in.
#[derive(Clone)]
pub struct GmailSignInAttempt {
    pub attempt_id: String,
    pub purpose: GmailSignInPurpose,
    /// For switch and reconnect, the required Google account. For connect,
    /// the mailbox being replaced, if any, so a late callback cannot displace a new one.
    pub expected_account: Option<String>,
    pub authorize_url: String,
    pub expected_state: String,
    pub redirect_uri: String,
    code_verifier: String,
    installing: bool,
    pub created_at_unix: u64,
    pub gate: AttemptGate,
    pub listener: Option<Arc<LoopbackListener>>,
    /// `None` for localhost; `Some(cid)` for a paired client device.
    pub owner_id: Option<String>,
}

/// Whether `raw` is a literal IPv4 loopback `/callback` URI on an unprivileged port.
#[must_use]
pub fn is_allowed_gmail_broker_redirect_uri(raw: &str) -> bool {
    let Some(rest) = raw.strip_prefix("http://127.0.0.1:") else {
        return false;
    };
    let Some(port_str) = rest.strip_suffix(GMAIL_LOOPBACK_PATH) else {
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

/// Why starting a Google sign-in attempt was refused before launch.
#[derive(Debug)]
pub enum GmailBeginError {
    /// Caller supplied a broker redirect URI outside `http://127.0.0.1:<1024..=65535>/callback`.
    InvalidRedirectUri,
    /// Another owner holds a non-expired active Google sign-in attempt.
    Busy,
    /// Loopback bind or random token generation failed.
    StartFailed(EmailError),
}

impl fmt::Display for GmailBeginError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidRedirectUri => {
                f.write_str("broker_redirect_uri must be http://127.0.0.1:<port>/callback")
            }
            Self::Busy => f.write_str("another Google sign-in is already in progress"),
            Self::StartFailed(err) => err.fmt(f),
        }
    }
}

impl std::error::Error for GmailBeginError {}

/// A caller attempted to inspect, finish, or cancel another owner's attempt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GmailOwnerMismatch;

/// Why looking up a Google sign-in attempt by id did not return an active attempt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GmailAttemptLookupError {
    OwnerMismatch,
    Ended(GmailSignInOutcome),
}

impl fmt::Debug for GmailSignInAttempt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GmailSignInAttempt")
            .field("attempt_id", &self.attempt_id)
            .field("purpose", &self.purpose)
            .field("expected_account", &self.expected_account)
            .field("redirect_uri", &self.redirect_uri)
            .field("created_at_unix", &self.created_at_unix)
            .finish_non_exhaustive()
    }
}

/// Closed outcome of a Google sign-in attempt.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GmailSignInOutcome {
    SignedIn,
    Denied,
    CallbackInvalid,
    ExchangeFailed,
    /// The owner chose a Google account other than the connected mailbox's.
    AccountMismatch,
    /// Google granted something other than view-only mail.
    ScopeRefused,
    /// Signed in, but reading the mailbox through the Gmail API failed.
    VerifyFailed,
    Cancelled,
    Expired,
    Storage,
    Busy,
}

impl GmailSignInOutcome {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SignedIn => "signed_in",
            Self::Denied => "denied",
            Self::CallbackInvalid => "callback_invalid",
            Self::ExchangeFailed => "exchange_failed",
            Self::AccountMismatch => "account_mismatch",
            Self::ScopeRefused => "scope_refused",
            Self::VerifyFailed => "verify_failed",
            Self::Cancelled => "cancelled",
            Self::Expired => "expired",
            Self::Storage => "storage",
            Self::Busy => "busy",
        }
    }
}

/// Why a Google sign-in did not finish.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GmailSignInFailure {
    pub outcome: GmailSignInOutcome,
    /// Machine-readable code: `account_mismatch`, `gmail_scope_refused`, or
    /// the mailbox error's code after a failed verification.
    pub error_code: Option<String>,
    /// The connected mailbox's address, on `account_mismatch`.
    pub expected: Option<String>,
    /// The Google account the owner chose, on `account_mismatch`.
    pub actual: Option<String>,
}

impl GmailSignInFailure {
    #[must_use]
    pub fn new(outcome: GmailSignInOutcome) -> Self {
        Self {
            outcome,
            error_code: None,
            expected: None,
            actual: None,
        }
    }

    #[must_use]
    pub fn with_code(outcome: GmailSignInOutcome, code: &str) -> Self {
        Self {
            error_code: Some(code.to_owned()),
            ..Self::new(outcome)
        }
    }

    #[must_use]
    pub fn account_mismatch(expected: &str, actual: &str) -> Self {
        Self {
            outcome: GmailSignInOutcome::AccountMismatch,
            error_code: Some("account_mismatch".to_owned()),
            expected: Some(expected.to_owned()),
            actual: Some(actual.to_owned()),
        }
    }

    /// The code a page acts on: the specific code, else the outcome.
    #[must_use]
    pub fn code(&self) -> &str {
        self.error_code.as_deref().unwrap_or(self.outcome.as_str())
    }
}

/// Status for polling `GET /app/sources/api/email/gmail/status/{attempt_id}`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct GmailSignInStatus {
    pub state: EmailOAuthAttemptState,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<GmailSignInOutcome>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actual: Option<String>,
}

impl GmailSignInStatus {
    fn pending() -> Self {
        Self {
            state: EmailOAuthAttemptState::Pending,
            reason: None,
            error_code: None,
            expected: None,
            actual: None,
        }
    }

    fn ended(failure: &GmailSignInFailure) -> Self {
        let state = match failure.outcome {
            GmailSignInOutcome::SignedIn => EmailOAuthAttemptState::SignedIn,
            GmailSignInOutcome::Expired => EmailOAuthAttemptState::Expired,
            _ => EmailOAuthAttemptState::Failed,
        };
        Self {
            state,
            reason: Some(failure.outcome),
            error_code: failure.error_code.clone(),
            expected: failure.expected.clone(),
            actual: failure.actual.clone(),
        }
    }
}

struct FinishedAttempt {
    created_at_unix: u64,
    owner_id: Option<String>,
    result: GmailSignInFailure,
}

static ACTIVE_ATTEMPT: Mutex<Option<GmailSignInAttempt>> = Mutex::new(None);
static FINISHED_ATTEMPTS: Mutex<BTreeMap<String, FinishedAttempt>> = Mutex::new(BTreeMap::new());

fn past_lifetime(created_at_unix: u64) -> bool {
    now_unix_secs().saturating_sub(created_at_unix) >= ATTEMPT_EXPIRATION_SECS
}

fn is_attempt_expired(attempt: &GmailSignInAttempt) -> bool {
    attempt.gate.is_expired(now_unix_secs()) || past_lifetime(attempt.created_at_unix)
}

fn record_finished_in(
    finished: &mut BTreeMap<String, FinishedAttempt>,
    attempt: &GmailSignInAttempt,
    result: GmailSignInFailure,
) {
    finished.retain(|_, rec| !past_lifetime(rec.created_at_unix));
    finished
        .entry(attempt.attempt_id.clone())
        .or_insert(FinishedAttempt {
            created_at_unix: attempt.created_at_unix,
            owner_id: attempt.owner_id.clone(),
            result,
        });
}

fn evict_expired_active(
    active: &mut Option<GmailSignInAttempt>,
    finished: &mut BTreeMap<String, FinishedAttempt>,
) {
    if active
        .as_ref()
        .is_some_and(|a| !a.installing && is_attempt_expired(a))
        && let Some(expired) = active.take()
    {
        expired.gate.cancel();
        record_finished_in(
            finished,
            &expired,
            GmailSignInFailure::new(GmailSignInOutcome::Expired),
        );
    }
}

/// Reserve the final installation after network verification. No mutex is
/// held over disk or network work. Polling remains pending until the
/// installer records its actual outcome, including any late failure.
pub fn begin_install(
    attempt: &GmailSignInAttempt,
) -> std::result::Result<GmailSignInAttempt, GmailSignInFailure> {
    let mut active = ACTIVE_ATTEMPT.lock().unwrap_or_else(|e| e.into_inner());
    let current = active
        .as_mut()
        .filter(|a| {
            a.attempt_id == attempt.attempt_id && a.owner_id == attempt.owner_id && !a.installing
        })
        .ok_or_else(|| GmailSignInFailure::new(GmailSignInOutcome::Cancelled))?;
    if is_attempt_expired(current) {
        return Err(GmailSignInFailure::new(GmailSignInOutcome::Expired));
    }
    current.installing = true;
    Ok(current.clone())
}

/// Record how `attempt` ended and retire it. The first record wins.
/// Always locks `ACTIVE_ATTEMPT` before `FINISHED_ATTEMPTS`.
pub fn finish_and_clear_attempt(attempt: &GmailSignInAttempt, result: &GmailSignInFailure) {
    let mut active = ACTIVE_ATTEMPT.lock().unwrap_or_else(|e| e.into_inner());
    let mut finished = FINISHED_ATTEMPTS.lock().unwrap_or_else(|e| e.into_inner());
    if active
        .as_ref()
        .is_some_and(|a| a.attempt_id == attempt.attempt_id && a.installing && !attempt.installing)
    {
        return;
    }
    record_finished_in(&mut finished, attempt, result.clone());
    if active
        .as_ref()
        .is_some_and(|a| a.attempt_id == attempt.attempt_id)
    {
        *active = None;
    }
}

/// Record that `attempt` signed in and retire it.
pub fn finish_signed_in(attempt: &GmailSignInAttempt) {
    finish_and_clear_attempt(
        attempt,
        &GmailSignInFailure::new(GmailSignInOutcome::SignedIn),
    );
}

fn set_active_attempt_for_owner(
    attempt: GmailSignInAttempt,
) -> std::result::Result<(), GmailBeginError> {
    let mut active = ACTIVE_ATTEMPT.lock().unwrap_or_else(|e| e.into_inner());
    let mut finished = FINISHED_ATTEMPTS.lock().unwrap_or_else(|e| e.into_inner());
    evict_expired_active(&mut active, &mut finished);
    if let Some(existing) = active.as_ref()
        && (existing.installing || existing.owner_id != attempt.owner_id)
    {
        return Err(GmailBeginError::Busy);
    }
    if let Some(previous) = active.take() {
        previous.gate.cancel();
        record_finished_in(
            &mut finished,
            &previous,
            GmailSignInFailure::new(GmailSignInOutcome::Cancelled),
        );
    }
    *active = Some(attempt);
    Ok(())
}

/// Cancel the active Google sign-in attempt, if any (unscoped local caller).
pub fn cancel_active_attempt() {
    let mut active = ACTIVE_ATTEMPT.lock().unwrap_or_else(|e| e.into_inner());
    let mut finished = FINISHED_ATTEMPTS.lock().unwrap_or_else(|e| e.into_inner());
    evict_expired_active(&mut active, &mut finished);
    if active.as_ref().is_some_and(|a| a.installing) {
        return;
    }
    if let Some(previous) = active.take() {
        previous.gate.cancel();
        record_finished_in(
            &mut finished,
            &previous,
            GmailSignInFailure::new(GmailSignInOutcome::Cancelled),
        );
    }
}

/// Cancel the active Google sign-in attempt if held by `caller_owner` (or none is active).
/// Returns false once installation has started.
pub fn cancel_active_attempt_for_owner(
    caller_owner: Option<&str>,
    attempt_id: Option<&str>,
) -> std::result::Result<bool, GmailOwnerMismatch> {
    let mut active = ACTIVE_ATTEMPT.lock().unwrap_or_else(|e| e.into_inner());
    let mut finished = FINISHED_ATTEMPTS.lock().unwrap_or_else(|e| e.into_inner());
    evict_expired_active(&mut active, &mut finished);
    if let Some(existing) = active.as_ref()
        && existing.owner_id.as_deref() != caller_owner
    {
        return Err(GmailOwnerMismatch);
    }
    if attempt_id.is_some_and(|id| active.as_ref().is_none_or(|a| a.attempt_id != id)) {
        return Ok(false);
    }
    if active.as_ref().is_some_and(|a| a.installing) {
        return Ok(false);
    }
    if let Some(previous) = active.take() {
        previous.gate.cancel();
        record_finished_in(
            &mut finished,
            &previous,
            GmailSignInFailure::new(GmailSignInOutcome::Cancelled),
        );
    }
    Ok(true)
}

/// The active attempt named `attempt_id`, or how it ended, enforcing `caller_owner`
/// across both active and finished records.
pub fn active_attempt_named_for_owner(
    attempt_id: &str,
    caller_owner: Option<&str>,
) -> std::result::Result<GmailSignInAttempt, GmailAttemptLookupError> {
    let mut active = ACTIVE_ATTEMPT.lock().unwrap_or_else(|e| e.into_inner());
    let mut finished = FINISHED_ATTEMPTS.lock().unwrap_or_else(|e| e.into_inner());
    evict_expired_active(&mut active, &mut finished);
    if let Some(attempt) = active.as_ref().filter(|a| a.attempt_id == attempt_id) {
        if attempt.owner_id.as_deref() != caller_owner {
            return Err(GmailAttemptLookupError::OwnerMismatch);
        }
        if attempt.installing {
            return Err(GmailAttemptLookupError::Ended(GmailSignInOutcome::Busy));
        }
        return Ok(attempt.clone());
    }
    match finished.get(attempt_id) {
        Some(rec) if !past_lifetime(rec.created_at_unix) => {
            if rec.owner_id.as_deref() != caller_owner {
                Err(GmailAttemptLookupError::OwnerMismatch)
            } else {
                Err(GmailAttemptLookupError::Ended(rec.result.outcome))
            }
        }
        _ => Err(GmailAttemptLookupError::Ended(GmailSignInOutcome::Expired)),
    }
}

/// The active attempt named `attempt_id`, or how it ended (localhost owner).
pub fn active_attempt_named(
    attempt_id: &str,
) -> std::result::Result<GmailSignInAttempt, GmailSignInOutcome> {
    match active_attempt_named_for_owner(attempt_id, None) {
        Ok(attempt) => Ok(attempt),
        Err(GmailAttemptLookupError::Ended(outcome)) => Err(outcome),
        Err(GmailAttemptLookupError::OwnerMismatch) => Err(GmailSignInOutcome::Busy),
    }
}

/// Poll the status of a Google sign-in attempt, enforcing `caller_owner` across
/// both active and finished records.
pub fn attempt_status_for_owner(
    attempt_id: &str,
    caller_owner: Option<&str>,
) -> std::result::Result<GmailSignInStatus, GmailOwnerMismatch> {
    let mut active = ACTIVE_ATTEMPT.lock().unwrap_or_else(|e| e.into_inner());
    let mut finished = FINISHED_ATTEMPTS.lock().unwrap_or_else(|e| e.into_inner());
    evict_expired_active(&mut active, &mut finished);
    if let Some(rec) = finished.get(attempt_id)
        && !past_lifetime(rec.created_at_unix)
    {
        if rec.owner_id.as_deref() != caller_owner {
            return Err(GmailOwnerMismatch);
        }
        return Ok(GmailSignInStatus::ended(&rec.result));
    }
    if let Some(attempt) = active.as_ref().filter(|a| a.attempt_id == attempt_id) {
        if attempt.owner_id.as_deref() != caller_owner {
            return Err(GmailOwnerMismatch);
        }
        return Ok(GmailSignInStatus::pending());
    }
    Ok(GmailSignInStatus::ended(&GmailSignInFailure::new(
        GmailSignInOutcome::Expired,
    )))
}

/// Poll the status of a Google sign-in attempt (localhost owner).
#[must_use]
pub fn attempt_status(attempt_id: &str) -> GmailSignInStatus {
    attempt_status_for_owner(attempt_id, None).unwrap_or_else(|_| {
        GmailSignInStatus::ended(&GmailSignInFailure::new(GmailSignInOutcome::Busy))
    })
}

/// Start a Google sign-in for `owner_id`, waiting for Google's callback on a loopback port.
pub fn begin_for_owner(
    client: &GoogleClient,
    purpose: GmailSignInPurpose,
    expected_account: Option<&str>,
    login_hint: Option<&str>,
    owner_id: Option<String>,
) -> std::result::Result<GmailSignInAttempt, GmailBeginError> {
    {
        let mut active = ACTIVE_ATTEMPT.lock().unwrap_or_else(|e| e.into_inner());
        let mut finished = FINISHED_ATTEMPTS.lock().unwrap_or_else(|e| e.into_inner());
        evict_expired_active(&mut active, &mut finished);
        if let Some(existing) = active.as_ref()
            && existing.owner_id != owner_id
        {
            return Err(GmailBeginError::Busy);
        }
    }
    let bound = LoopbackListener::bind(&LoopbackBindSpec::ephemeral(
        LoopbackHost::Ipv4Loopback,
        GMAIL_LOOPBACK_PATH,
    ))
    .map_err(|err| GmailBeginError::StartFailed(EmailError::Unreachable(err.to_string())))?;
    let redirect = bound.redirect_uri().to_owned();
    let attempt = prepare_for_owner_at(
        client,
        purpose,
        expected_account,
        login_hint,
        &redirect,
        Some(Arc::new(bound)),
        owner_id,
        now_unix_secs(),
    )
    .map_err(GmailBeginError::StartFailed)?;
    set_active_attempt_for_owner(attempt.clone())?;
    Ok(attempt)
}

/// Start a Google sign-in for `owner_id` returning to a client-hosted loopback broker URI.
/// Does not bind a loopback socket on the journal host.
pub fn begin_brokered_for_owner(
    client: &GoogleClient,
    purpose: GmailSignInPurpose,
    expected_account: Option<&str>,
    login_hint: Option<&str>,
    broker_redirect_uri: &str,
    owner_id: Option<String>,
) -> std::result::Result<GmailSignInAttempt, GmailBeginError> {
    begin_brokered_for_owner_at(
        client,
        purpose,
        expected_account,
        login_hint,
        broker_redirect_uri,
        owner_id,
        now_unix_secs(),
    )
}

/// Clock-injected counterpart to [`begin_brokered_for_owner`].
pub fn begin_brokered_for_owner_at(
    client: &GoogleClient,
    purpose: GmailSignInPurpose,
    expected_account: Option<&str>,
    login_hint: Option<&str>,
    broker_redirect_uri: &str,
    owner_id: Option<String>,
    created_at_unix: u64,
) -> std::result::Result<GmailSignInAttempt, GmailBeginError> {
    if !is_allowed_gmail_broker_redirect_uri(broker_redirect_uri) {
        return Err(GmailBeginError::InvalidRedirectUri);
    }
    let attempt = prepare_for_owner_at(
        client,
        purpose,
        expected_account,
        login_hint,
        broker_redirect_uri,
        None,
        owner_id,
        created_at_unix,
    )
    .map_err(GmailBeginError::StartFailed)?;
    set_active_attempt_for_owner(attempt.clone())?;
    Ok(attempt)
}

/// Start a Google sign-in, waiting for Google's callback on a loopback port.
pub fn begin(
    client: &GoogleClient,
    purpose: GmailSignInPurpose,
    expected_account: Option<&str>,
    login_hint: Option<&str>,
) -> Result<GmailSignInAttempt> {
    begin_for_owner(client, purpose, expected_account, login_hint, None).map_err(|err| match err {
        GmailBeginError::StartFailed(inner) => inner,
        GmailBeginError::Busy => EmailError::Busy,
        GmailBeginError::InvalidRedirectUri => {
            EmailError::InvalidInput("invalid broker redirect URI".into())
        }
    })
}

/// Build a Google sign-in attempt that returns to `redirect_uri`, without
/// making it the active one. With no listener, only a pasted callback
/// address can finish it.
pub fn prepare(
    client: &GoogleClient,
    purpose: GmailSignInPurpose,
    expected_account: Option<&str>,
    login_hint: Option<&str>,
    redirect_uri: &str,
    listener: Option<Arc<LoopbackListener>>,
) -> Result<GmailSignInAttempt> {
    prepare_for_owner_at(
        client,
        purpose,
        expected_account,
        login_hint,
        redirect_uri,
        listener,
        None,
        now_unix_secs(),
    )
}

#[allow(clippy::too_many_arguments)]
fn prepare_for_owner_at(
    client: &GoogleClient,
    purpose: GmailSignInPurpose,
    expected_account: Option<&str>,
    login_hint: Option<&str>,
    redirect_uri: &str,
    listener: Option<Arc<LoopbackListener>>,
    owner_id: Option<String>,
    created_at_unix: u64,
) -> Result<GmailSignInAttempt> {
    let start_failed = |_| EmailError::Unreachable("could not start sign-in".into());
    let code_verifier = random_token(32).map_err(start_failed)?;
    let expected_state = random_token(16).map_err(start_failed)?;
    let attempt_id = random_token(16).map_err(start_failed)?;
    let expected_account = expected_account.map(str::to_owned);
    // For Connect this is the mailbox being replaced, not the one to sign in to.
    let hint = if purpose == GmailSignInPurpose::Connect {
        login_hint
    } else {
        expected_account.as_deref().or(login_hint)
    };
    let authorize_url = authorization_url(
        &client.id,
        redirect_uri,
        &expected_state,
        &code_challenge_s256(&code_verifier),
        hint,
    );
    let attempt = GmailSignInAttempt {
        attempt_id,
        purpose,
        expected_account,
        authorize_url,
        expected_state,
        redirect_uri: redirect_uri.to_owned(),
        code_verifier,
        installing: false,
        created_at_unix,
        gate: AttemptGate::new(created_at_unix, ATTEMPT_EXPIRATION_SECS),
        listener,
        owner_id,
    };
    Ok(attempt)
}

/// A Google sign-in that passed every check and is ready to keep.
#[derive(Debug)]
pub struct GrantedGmailSignIn {
    pub account: String,
    pub tokens: StoredGmailTokens,
}

/// Receive Google's callback (loopback, or `callback_input` pasted by the
/// owner), exchange the code, and check the grant: view-only mail and, for
/// `switch` and `reconnect`, the connected mailbox's Google account. Nothing
/// is stored here.
pub fn receive_and_exchange<H: OAuthHttpClient + ?Sized>(
    http: &H,
    client: &GoogleClient,
    attempt: &GmailSignInAttempt,
    callback_input: Option<&str>,
    timeout: Duration,
    copy: &CallbackCopy,
    discard: impl Fn(Option<&str>, Option<&str>, &str),
) -> std::result::Result<GrantedGmailSignIn, GmailSignInFailure> {
    let policy = CallbackPolicy::new(&attempt.expected_state, &attempt.redirect_uri)
        .with_expected_issuer(GOOGLE_ISSUER, false);
    let (outcome, claim_source, mut stream) = match callback_input {
        Some(raw) => (
            parse_callback_url(raw, &policy),
            ClaimSource::BrokerOrPaste,
            None,
        ),
        None => {
            let Some(listener) = &attempt.listener else {
                return Err(GmailSignInFailure::new(GmailSignInOutcome::CallbackInvalid));
            };
            let cancel = attempt.gate.cancel_flag();
            match receive_loopback_callback_with_copy(listener, &policy, timeout, &cancel, copy) {
                Ok(delivery) => (
                    delivery.outcome,
                    ClaimSource::Loopback,
                    Some(delivery.stream),
                ),
                Err(CallbackError::Cancelled) => {
                    return Err(GmailSignInFailure::new(GmailSignInOutcome::Cancelled));
                }
                Err(CallbackError::Timeout) => {
                    return Err(GmailSignInFailure::new(GmailSignInOutcome::Expired));
                }
                Err(_) => {
                    return Err(GmailSignInFailure::new(GmailSignInOutcome::CallbackInvalid));
                }
            }
        }
    };
    let mut refuse = |failure: GmailSignInFailure| -> std::result::Result<
        GrantedGmailSignIn,
        GmailSignInFailure,
    > {
        respond_to_callback_stream_with_copy(stream.as_mut(), false, copy);
        Err(failure)
    };

    // A wrong state or address never consumes the pending attempt.
    let validated = match outcome {
        CallbackOutcome::Accepted(callback) => callback,
        CallbackOutcome::Ignored(_) => {
            return refuse(GmailSignInFailure::new(GmailSignInOutcome::CallbackInvalid));
        }
        CallbackOutcome::ProviderError { error, .. } => {
            let _ = attempt.gate.try_claim(claim_source, now_unix_secs());
            return refuse(GmailSignInFailure::new(if error == "access_denied" {
                GmailSignInOutcome::Denied
            } else {
                GmailSignInOutcome::ExchangeFailed
            }));
        }
        CallbackOutcome::InvalidForAttempt(_) => {
            let _ = attempt.gate.try_claim(claim_source, now_unix_secs());
            return refuse(GmailSignInFailure::new(GmailSignInOutcome::CallbackInvalid));
        }
    };
    match attempt.gate.try_claim(claim_source, now_unix_secs()) {
        ClaimResult::Claimed => {}
        ClaimResult::Cancelled => {
            return refuse(GmailSignInFailure::new(GmailSignInOutcome::Cancelled));
        }
        ClaimResult::Expired | ClaimResult::AlreadyClaimed { .. } => {
            return refuse(GmailSignInFailure::new(GmailSignInOutcome::Expired));
        }
    }

    let tokens = match exchange_code(
        http,
        client,
        &attempt.redirect_uri,
        &validated.code,
        &attempt.code_verifier,
        &discard,
    ) {
        Ok(tokens) => tokens,
        Err(EmailError::ReadOnlyGuard(_)) => {
            return refuse(GmailSignInFailure::with_code(
                GmailSignInOutcome::ScopeRefused,
                "gmail_scope_refused",
            ));
        }
        Err(err) => {
            return refuse(GmailSignInFailure::with_code(
                GmailSignInOutcome::ExchangeFailed,
                err.code(),
            ));
        }
    };
    if attempt.purpose != GmailSignInPurpose::Connect
        && let Some(expected) = attempt.expected_account.as_deref()
        && !expected.eq_ignore_ascii_case(&tokens.account)
    {
        discard(
            Some(&tokens.account),
            tokens.refresh_token.as_deref(),
            &tokens.access_token,
        );
        return refuse(GmailSignInFailure::account_mismatch(
            expected,
            &tokens.account,
        ));
    }
    respond_to_callback_stream_with_copy(stream.as_mut(), true, copy);
    Ok(GrantedGmailSignIn {
        account: tokens.account.clone(),
        tokens,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use solstone_core_oauth::ssrf::{HttpRequest, HttpResponse, SsrfFetchError};
    use std::sync::Mutex as StdMutex;

    /// Google's token endpoint and Gmail profile, scripted.
    struct ScriptedGoogle {
        pub scope: String,
        pub account: String,
        pub requests: StdMutex<Vec<String>>,
        pub token_bodies: StdMutex<Vec<String>>,
        profile_failures: StdMutex<usize>,
    }

    impl OAuthHttpClient for ScriptedGoogle {
        fn send(&self, request: &HttpRequest) -> std::result::Result<HttpResponse, SsrfFetchError> {
            self.requests.lock().unwrap().push(format!(
                "{} {}",
                request.method.as_str(),
                request.url
            ));
            if request.url.ends_with("/profile") {
                let mut failures = self.profile_failures.lock().unwrap();
                if *failures > 0 {
                    *failures -= 1;
                    return Ok(HttpResponse {
                        status: 503,
                        headers: vec![],
                        body: vec![],
                    });
                }
            }
            let body = if request.url.starts_with(crate::gmail::TOKEN_URL) {
                if let Some(raw) = request.body.as_deref() {
                    self.token_bodies
                        .lock()
                        .unwrap()
                        .push(String::from_utf8_lossy(raw).into_owned());
                }
                serde_json::json!({
                    "access_token": "access-1",
                    "refresh_token": "refresh-1",
                    "expires_in": 3600,
                    "scope": self.scope,
                    "token_type": "Bearer",
                })
            } else {
                serde_json::json!({"emailAddress": self.account})
            };
            Ok(HttpResponse {
                status: 200,
                headers: Vec::new(),
                body: body.to_string().into_bytes(),
            })
        }
    }

    fn discard(http: &ScriptedGoogle) -> impl Fn(Option<&str>, Option<&str>, &str) {
        |account, refresh, access| {
            crate::gmail::withdraw_unused(
                http,
                &crate::gmail::MemoryGmailTokenStore::default(),
                account,
                refresh,
                access,
            )
        }
    }

    fn client() -> GoogleClient {
        GoogleClient {
            id: "client.apps.googleusercontent.com".into(),
            secret: None,
        }
    }

    fn attempt(expected: Option<&str>) -> GmailSignInAttempt {
        prepare(
            &client(),
            if expected.is_some() {
                GmailSignInPurpose::Switch
            } else {
                GmailSignInPurpose::Connect
            },
            expected,
            None,
            "http://127.0.0.1:49152/callback",
            None,
        )
        .unwrap()
    }

    fn pasted(attempt: &GmailSignInAttempt) -> String {
        format!(
            "http://127.0.0.1:49152/callback?code=code-1&state={}&scope=https%3A%2F%2Fwww.googleapis.com%2Fauth%2Fgmail.readonly",
            attempt.expected_state
        )
    }

    fn google(scope: &str, account: &str) -> ScriptedGoogle {
        ScriptedGoogle {
            scope: scope.into(),
            account: account.into(),
            requests: StdMutex::new(Vec::new()),
            token_bodies: StdMutex::new(Vec::new()),
            profile_failures: StdMutex::new(0),
        }
    }

    static ATTEMPT_TEST_LOCK: StdMutex<()> = StdMutex::new(());

    fn reset_attempts_for_test() {
        let mut active = ACTIVE_ATTEMPT.lock().unwrap_or_else(|e| e.into_inner());
        let mut finished = FINISHED_ATTEMPTS.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(prev) = active.take() {
            prev.gate.cancel();
        }
        finished.clear();
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn gmail_pasted_callback_retries_profile_and_only_releases_unused_access() {
        for (failures, prior) in [(1, false), (3, false), (3, true)] {
            let attempt = attempt(None);
            let http = google(crate::gmail::GMAIL_READONLY_SCOPE, "maya@example.com");
            *http.profile_failures.lock().unwrap() = failures;
            let store =
                crate::gmail::MemoryGmailTokenStore::new(prior.then(|| StoredGmailTokens {
                    account: "maya@example.com".into(),
                    access_token: "prior".into(),
                    refresh_token: Some("prior-refresh".into()),
                    expires_at_ms: None,
                }));
            let result = receive_and_exchange(
                &http,
                &client(),
                &attempt,
                Some(&pasted(&attempt)),
                Duration::from_secs(1),
                &CallbackCopy::english(),
                |account, refresh, access| {
                    crate::gmail::withdraw_unused(&http, &store, account, refresh, access);
                },
            );
            assert_eq!(result.is_ok(), failures == 1);
            assert_eq!(http.token_bodies.lock().unwrap().len(), 1);
            let requests = http.requests.lock().unwrap();
            assert_eq!(
                requests.iter().filter(|r| r.ends_with("/profile")).count(),
                (failures + 1).min(3)
            );
            assert_eq!(
                requests
                    .iter()
                    .filter(|r| r.ends_with(crate::gmail::REVOKE_URL))
                    .count(),
                usize::from(failures == 3 && !prior)
            );
        }
    }

    #[test]
    fn a_switch_asks_google_for_the_connected_account_and_view_only_mail() {
        let attempt = attempt(Some("maya@example.com"));
        assert!(
            attempt
                .authorize_url
                .contains("login_hint=maya%40example.com")
        );
        assert!(attempt.authorize_url.contains("gmail.readonly"));
        assert!(attempt.authorize_url.contains("code_challenge_method=S256"));
        let http = google(crate::gmail::GMAIL_READONLY_SCOPE, "Maya@Example.com");
        let granted = receive_and_exchange(
            &http,
            &client(),
            &attempt,
            Some(&pasted(&attempt)),
            Duration::from_secs(1),
            &CallbackCopy::english(),
            discard(&http),
        )
        .unwrap();
        assert_eq!(granted.tokens.refresh_token.as_deref(), Some("refresh-1"));
        assert_eq!(granted.account, "Maya@Example.com");
        assert_eq!(http.requests.lock().unwrap().len(), 2);
    }

    #[test]
    fn a_different_google_account_is_refused_with_both_addresses() {
        let attempt = attempt(Some("maya@example.com"));
        let http = google(crate::gmail::GMAIL_READONLY_SCOPE, "someone@example.com");
        let failure = receive_and_exchange(
            &http,
            &client(),
            &attempt,
            Some(&pasted(&attempt)),
            Duration::from_secs(1),
            &CallbackCopy::english(),
            discard(&http),
        )
        .unwrap_err();
        assert_eq!(failure.outcome, GmailSignInOutcome::AccountMismatch);
        assert_eq!(failure.code(), "account_mismatch");
        assert_eq!(failure.expected.as_deref(), Some("maya@example.com"));
        assert_eq!(failure.actual.as_deref(), Some("someone@example.com"));
        assert_eq!(
            http.requests.lock().unwrap().last().unwrap(),
            "POST https://oauth2.googleapis.com/revoke"
        );
        let status = GmailSignInStatus::ended(&failure);
        let json = serde_json::to_value(&status).unwrap();
        assert_eq!(json["state"], "failed");
        assert_eq!(json["error_code"], "account_mismatch");
        assert_eq!(json["actual"], "someone@example.com");
    }

    #[test]
    fn an_unusable_profile_releases_the_grant() {
        let attempt = attempt(None);
        let http = google(crate::gmail::GMAIL_READONLY_SCOPE, "");
        assert!(
            receive_and_exchange(
                &http,
                &client(),
                &attempt,
                Some(&pasted(&attempt)),
                Duration::from_secs(1),
                &CallbackCopy::english(),
                discard(&http),
            )
            .is_err()
        );
        assert_eq!(
            http.requests.lock().unwrap().last().unwrap(),
            "POST https://oauth2.googleapis.com/revoke"
        );
    }

    #[test]
    fn a_grant_wider_than_view_only_mail_is_refused() {
        let attempt = attempt(None);
        let http = google(
            "https://www.googleapis.com/auth/gmail.readonly https://mail.google.com/",
            "maya@example.com",
        );
        let failure = receive_and_exchange(
            &http,
            &client(),
            &attempt,
            Some(&pasted(&attempt)),
            Duration::from_secs(1),
            &CallbackCopy::english(),
            discard(&http),
        )
        .unwrap_err();
        assert_eq!(failure.outcome, GmailSignInOutcome::ScopeRefused);
        assert_eq!(failure.code(), "gmail_scope_refused");
        // Refused before the profile was read.
        assert_eq!(
            *http.requests.lock().unwrap(),
            [
                "POST https://oauth2.googleapis.com/token",
                "POST https://oauth2.googleapis.com/revoke",
            ]
        );
    }

    #[test]
    fn a_pasted_address_for_another_attempt_leaves_this_one_waiting() {
        let attempt = attempt(None);
        let http = google(crate::gmail::GMAIL_READONLY_SCOPE, "maya@example.com");
        let wrong = "http://127.0.0.1:49152/callback?code=code-1&state=not-this-one";
        let failure = receive_and_exchange(
            &http,
            &client(),
            &attempt,
            Some(wrong),
            Duration::from_secs(1),
            &CallbackCopy::english(),
            discard(&http),
        )
        .unwrap_err();
        assert_eq!(failure.outcome, GmailSignInOutcome::CallbackInvalid);
        assert!(!attempt.gate.is_claimed());
        assert!(http.requests.lock().unwrap().is_empty());
    }

    #[test]
    fn a_purpose_names_itself_on_the_wire() {
        for purpose in [
            GmailSignInPurpose::Connect,
            GmailSignInPurpose::Switch,
            GmailSignInPurpose::Reconnect,
        ] {
            assert_eq!(GmailSignInPurpose::parse(purpose.as_str()), Some(purpose));
        }
        assert_eq!(GmailSignInPurpose::parse("other"), None);
    }

    #[test]
    fn broker_redirect_uri_validator_accepts_only_unprivileged_ipv4_loopback_callback() {
        for valid in [
            "http://127.0.0.1:1024/callback",
            "http://127.0.0.1:49152/callback",
            "http://127.0.0.1:65535/callback",
        ] {
            assert!(
                is_allowed_gmail_broker_redirect_uri(valid),
                "expected valid redirect URI: {valid}"
            );
        }
        for invalid in [
            "http://[::1]:49152/callback",
            "http://[::1]:80/callback",
            "http://[::1]/callback",
            "http://127.0.0.1/callback",
            "http://127.0.0.1:/callback",
            "http://127.0.0.1:+49152/callback",
            "http://127.0.0.1:04915/callback",
            "http://127.0.0.1:0/callback",
            "http://127.0.0.1:80/callback",
            "http://127.0.0.1:1023/callback",
            "http://127.0.0.1:65536/callback",
            " http://127.0.0.1:49152/callback ",
            "",
            "   ",
            "app.solstone:/callback",
            "solstone://oauth/callback",
            "https://127.0.0.1:49152/callback",
            "http://localhost:49152/callback",
            "http://127.0.0.2:49152/callback",
            "http://127.0.0.1:49152/other",
            "http://127.0.0.1:49152/callback/",
            "http://127.0.0.1:49152/callback?a=1",
            "http://127.0.0.1:49152/callback#frag",
            "http://user@127.0.0.1:49152/callback",
            "http://127.0.0.1:49152/../callback",
            "http://127.0.0.1:49152/callback\n",
            "http://127.0.0.1:49152/callback\r",
            "http://127.0.0.1:49152/call\0back",
        ] {
            assert!(
                !is_allowed_gmail_broker_redirect_uri(invalid),
                "expected invalid redirect URI: {invalid:?}"
            );
        }
    }

    #[test]
    fn cancellation_during_gmail_commit_cannot_record_a_cancelled_install() {
        let _guard = ATTEMPT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        reset_attempts_for_test();
        let attempt = attempt(None);
        set_active_attempt_for_owner(attempt.clone()).unwrap();
        assert!(!cancel_active_attempt_for_owner(None, Some("different")).unwrap());
        let installer = begin_install(&attempt).unwrap();
        cancel_active_attempt();
        assert!(!cancel_active_attempt_for_owner(None, None).unwrap());
        assert!(matches!(
            set_active_attempt_for_owner(attempt.clone()),
            Err(GmailBeginError::Busy)
        ));
        finish_and_clear_attempt(
            &attempt,
            &GmailSignInFailure::new(GmailSignInOutcome::Expired),
        );
        assert_eq!(
            attempt_status(&attempt.attempt_id).state,
            EmailOAuthAttemptState::Pending
        );
        finish_signed_in(&installer);
        assert_eq!(
            attempt_status(&attempt.attempt_id).state,
            EmailOAuthAttemptState::SignedIn
        );
    }

    #[test]
    fn begin_brokered_for_owner_wires_redirect_uri_without_listener_and_preserves_state_rules() {
        let _guard = ATTEMPT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        reset_attempts_for_test();

        let redirect = "http://127.0.0.1:49152/callback";
        let encoded = "redirect_uri=http%3A%2F%2F127.0.0.1%3A49152%2Fcallback";
        let owner_a = Some("dev-a".to_owned());

        let first = begin_brokered_for_owner(
            &client(),
            GmailSignInPurpose::Connect,
            None,
            None,
            redirect,
            owner_a.clone(),
        )
        .unwrap();
        assert!(first.listener.is_none());
        assert_eq!(first.redirect_uri, redirect);
        assert!(
            first.authorize_url.contains(encoded),
            "{}",
            first.authorize_url
        );

        // Invalid URI fails before touching the existing active attempt.
        let err = begin_brokered_for_owner(
            &client(),
            GmailSignInPurpose::Connect,
            None,
            None,
            "http://127.0.0.1:+49152/callback",
            owner_a.clone(),
        )
        .unwrap_err();
        assert!(matches!(err, GmailBeginError::InvalidRedirectUri));
        assert!(active_attempt_named_for_owner(&first.attempt_id, Some("dev-a")).is_ok());

        // Wrong state, wrong host, and mismatched port leave attempt unclaimed.
        let http = google(crate::gmail::GMAIL_READONLY_SCOPE, "maya@example.com");
        for stray in [
            "http://127.0.0.1:49152/callback?error=access_denied&state=wrong-state".to_owned(),
            format!(
                "http://localhost:49152/callback?code=code-1&state={}",
                first.expected_state
            ),
            format!(
                "http://127.0.0.1:49153/callback?code=code-1&state={}",
                first.expected_state
            ),
        ] {
            let failure = receive_and_exchange(
                &http,
                &client(),
                &first,
                Some(&stray),
                Duration::from_secs(1),
                &CallbackCopy::english(),
                discard(&http),
            )
            .unwrap_err();
            assert_eq!(failure.outcome, GmailSignInOutcome::CallbackInvalid);
            assert!(!first.gate.is_claimed(), "stray callback consumed: {stray}");
        }
        assert!(http.token_bodies.lock().unwrap().is_empty());

        // Matching valid callback succeeds and sends the exact brokered redirect_uri to /token.
        let granted = receive_and_exchange(
            &http,
            &client(),
            &first,
            Some(&pasted(&first)),
            Duration::from_secs(1),
            &CallbackCopy::english(),
            discard(&http),
        )
        .unwrap();
        assert_eq!(granted.account, "maya@example.com");
        let bodies = http.token_bodies.lock().unwrap();
        assert_eq!(bodies.len(), 1);
        assert!(bodies[0].contains(encoded), "token body: {}", bodies[0]);

        // Matching-state provider denial consumes the attempt so replay cannot succeed.
        let second = begin_brokered_for_owner(
            &client(),
            GmailSignInPurpose::Connect,
            None,
            None,
            redirect,
            owner_a,
        )
        .unwrap();
        let denied_url = format!(
            "{redirect}?error=access_denied&state={}",
            second.expected_state
        );
        let denied = receive_and_exchange(
            &http,
            &client(),
            &second,
            Some(&denied_url),
            Duration::from_secs(1),
            &CallbackCopy::english(),
            discard(&http),
        )
        .unwrap_err();
        assert_eq!(denied.outcome, GmailSignInOutcome::Denied);
        assert!(second.gate.is_claimed());
        let replay = receive_and_exchange(
            &http,
            &client(),
            &second,
            Some(&pasted(&second)),
            Duration::from_secs(1),
            &CallbackCopy::english(),
            discard(&http),
        )
        .unwrap_err();
        assert_eq!(replay.outcome, GmailSignInOutcome::Expired);

        reset_attempts_for_test();
    }
}

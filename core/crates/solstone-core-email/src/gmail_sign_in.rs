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
use crate::gmail::{
    GoogleClient, StoredGmailTokens, authorization_url, exchange_code, fetch_profile_address,
    is_view_only_scope,
};
use crate::imap::WireAudit;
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
    /// The Google account the owner must choose (`switch` and `reconnect`).
    pub expected_account: Option<String>,
    pub authorize_url: String,
    pub expected_state: String,
    pub redirect_uri: String,
    code_verifier: String,
    pub created_at_unix: u64,
    pub gate: AttemptGate,
    pub listener: Option<Arc<LoopbackListener>>,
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
    result: GmailSignInFailure,
}

static ACTIVE_ATTEMPT: Mutex<Option<GmailSignInAttempt>> = Mutex::new(None);
static FINISHED_ATTEMPTS: Mutex<BTreeMap<String, FinishedAttempt>> = Mutex::new(BTreeMap::new());

fn past_lifetime(created_at_unix: u64) -> bool {
    now_unix_secs().saturating_sub(created_at_unix) >= ATTEMPT_EXPIRATION_SECS
}

fn record_finished(attempt: &GmailSignInAttempt, result: GmailSignInFailure) {
    let mut finished = FINISHED_ATTEMPTS.lock().unwrap_or_else(|e| e.into_inner());
    finished.retain(|_, rec| !past_lifetime(rec.created_at_unix));
    finished
        .entry(attempt.attempt_id.clone())
        .or_insert(FinishedAttempt {
            created_at_unix: attempt.created_at_unix,
            result,
        });
}

/// Record how `attempt` ended and retire it. The first record wins.
pub fn finish_and_clear_attempt(attempt: &GmailSignInAttempt, result: &GmailSignInFailure) {
    record_finished(attempt, result.clone());
    let mut active = ACTIVE_ATTEMPT.lock().unwrap_or_else(|e| e.into_inner());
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

fn set_active_attempt(attempt: GmailSignInAttempt) {
    let mut active = ACTIVE_ATTEMPT.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(previous) = active.take() {
        previous.gate.cancel();
        record_finished(
            &previous,
            GmailSignInFailure::new(GmailSignInOutcome::Cancelled),
        );
    }
    *active = Some(attempt);
}

/// Cancel the active Google sign-in attempt, if any.
pub fn cancel_active_attempt() {
    let mut active = ACTIVE_ATTEMPT.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(previous) = active.take() {
        previous.gate.cancel();
        record_finished(
            &previous,
            GmailSignInFailure::new(GmailSignInOutcome::Cancelled),
        );
    }
}

/// The active attempt named `attempt_id`, or how it ended.
pub fn active_attempt_named(
    attempt_id: &str,
) -> std::result::Result<GmailSignInAttempt, GmailSignInOutcome> {
    {
        let active = ACTIVE_ATTEMPT.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(attempt) = active.as_ref().filter(|a| a.attempt_id == attempt_id) {
            if attempt.gate.is_expired(now_unix_secs()) {
                return Err(GmailSignInOutcome::Expired);
            }
            return Ok(attempt.clone());
        }
    }
    let finished = FINISHED_ATTEMPTS.lock().unwrap_or_else(|e| e.into_inner());
    match finished.get(attempt_id) {
        Some(rec) if !past_lifetime(rec.created_at_unix) => Err(rec.result.outcome),
        _ => Err(GmailSignInOutcome::Expired),
    }
}

/// Poll the status of a Google sign-in attempt.
#[must_use]
pub fn attempt_status(attempt_id: &str) -> GmailSignInStatus {
    let active_created = ACTIVE_ATTEMPT
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .filter(|a| a.attempt_id == attempt_id)
        .map(|a| a.created_at_unix);
    let finished = FINISHED_ATTEMPTS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get(attempt_id)
        .map(|rec| (rec.created_at_unix, rec.result.clone()));
    let expired = GmailSignInFailure::new(GmailSignInOutcome::Expired);
    match (finished, active_created) {
        (Some((created, _)), _) | (None, Some(created)) if past_lifetime(created) => {
            GmailSignInStatus::ended(&expired)
        }
        (Some((_, result)), _) => GmailSignInStatus::ended(&result),
        (None, Some(_)) => GmailSignInStatus::pending(),
        (None, None) => GmailSignInStatus::ended(&expired),
    }
}

/// Start a Google sign-in, waiting for Google's callback on a loopback port.
pub fn begin(
    client: &GoogleClient,
    purpose: GmailSignInPurpose,
    expected_account: Option<&str>,
    login_hint: Option<&str>,
) -> Result<GmailSignInAttempt> {
    let bound = LoopbackListener::bind(&LoopbackBindSpec::ephemeral(
        LoopbackHost::Ipv4Loopback,
        GMAIL_LOOPBACK_PATH,
    ))
    .map_err(|err| EmailError::Unreachable(err.to_string()))?;
    let redirect = bound.redirect_uri().to_owned();
    let attempt = prepare(
        client,
        purpose,
        expected_account,
        login_hint,
        &redirect,
        Some(Arc::new(bound)),
    )?;
    set_active_attempt(attempt.clone());
    Ok(attempt)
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
    let start_failed = |_| EmailError::Unreachable("could not start sign-in".into());
    let code_verifier = random_token(32).map_err(start_failed)?;
    let expected_state = random_token(16).map_err(start_failed)?;
    let attempt_id = random_token(16).map_err(start_failed)?;
    let expected_account = expected_account.map(str::to_owned);
    let hint = expected_account.as_deref().or(login_hint);
    let authorize_url = authorization_url(
        &client.id,
        redirect_uri,
        &expected_state,
        &code_challenge_s256(&code_verifier),
        hint,
    );
    let created_at_unix = now_unix_secs();
    let attempt = GmailSignInAttempt {
        attempt_id,
        purpose,
        expected_account,
        authorize_url,
        expected_state,
        redirect_uri: redirect_uri.to_owned(),
        code_verifier,
        created_at_unix,
        gate: AttemptGate::new(created_at_unix, ATTEMPT_EXPIRATION_SECS),
        listener,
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

    let mut audit = WireAudit::default();
    let exchanged = match exchange_code(
        http,
        &mut audit,
        client,
        &attempt.redirect_uri,
        &validated.code,
        &attempt.code_verifier,
    ) {
        Ok(exchanged) => exchanged,
        Err(err) => {
            return refuse(GmailSignInFailure::with_code(
                GmailSignInOutcome::ExchangeFailed,
                err.code(),
            ));
        }
    };
    if !is_view_only_scope(&exchanged.scope) {
        return refuse(GmailSignInFailure::with_code(
            GmailSignInOutcome::ScopeRefused,
            "gmail_scope_refused",
        ));
    }
    let account = match fetch_profile_address(http, &mut audit, &exchanged.access_token) {
        Ok(account) => account,
        Err(err) => {
            return refuse(GmailSignInFailure::with_code(
                GmailSignInOutcome::ExchangeFailed,
                err.code(),
            ));
        }
    };
    if let Some(expected) = attempt.expected_account.as_deref()
        && !expected.eq_ignore_ascii_case(&account)
    {
        return refuse(GmailSignInFailure::account_mismatch(expected, &account));
    }
    respond_to_callback_stream_with_copy(stream.as_mut(), true, copy);
    Ok(GrantedGmailSignIn {
        account: account.clone(),
        tokens: StoredGmailTokens {
            access_token: exchanged.access_token,
            refresh_token: exchanged.refresh_token,
            expires_at_ms: exchanged.expires_at_ms,
            account,
        },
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
    }

    impl OAuthHttpClient for ScriptedGoogle {
        fn send(&self, request: &HttpRequest) -> std::result::Result<HttpResponse, SsrfFetchError> {
            self.requests.lock().unwrap().push(format!(
                "{} {}",
                request.method.as_str(),
                request.url
            ));
            let body = if request.url.starts_with(crate::gmail::TOKEN_URL) {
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
        )
        .unwrap();
        assert_eq!(granted.tokens.refresh_token.as_deref(), Some("refresh-1"));
        assert_eq!(granted.account, "Maya@Example.com");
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
        )
        .unwrap_err();
        assert_eq!(failure.outcome, GmailSignInOutcome::AccountMismatch);
        assert_eq!(failure.code(), "account_mismatch");
        assert_eq!(failure.expected.as_deref(), Some("maya@example.com"));
        assert_eq!(failure.actual.as_deref(), Some("someone@example.com"));
        let status = GmailSignInStatus::ended(&failure);
        let json = serde_json::to_value(&status).unwrap();
        assert_eq!(json["state"], "failed");
        assert_eq!(json["error_code"], "account_mismatch");
        assert_eq!(json["actual"], "someone@example.com");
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
        )
        .unwrap_err();
        assert_eq!(failure.outcome, GmailSignInOutcome::ScopeRefused);
        assert_eq!(failure.code(), "gmail_scope_refused");
        // Refused before the profile was read.
        assert_eq!(http.requests.lock().unwrap().len(), 1);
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
}

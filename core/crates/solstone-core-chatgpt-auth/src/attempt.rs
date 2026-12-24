// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Sign-in session lifecycle and high-level auth workflows for ChatGPT.

use std::collections::BTreeMap;
use std::fmt;
use std::net::TcpListener;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use solstone_core_auth_flow::random_token;
use solstone_core_journal_io::{FileLock, LockError};

use crate::authorize::{DYNAMIC_CLIENT_ID, build_authorize_params};
use crate::callback::{
    CallbackCopy, bind_loopback_listener, broker_redirect_uri, parse_pasted_callback_detailed,
    receive_browser_callback_with_copy, respond_to_callback_stream_with_copy,
};
use crate::credential::{ClosedOutcome, CredentialError};
use crate::exchange::exchange_code_for_tokens;
use crate::overrides::auth_base_url;
use crate::revoke::revoke_refresh_token;
use crate::store::{
    ChatGptAccountIdentity, ChatGptSignInDoc, Registration, acquire_credential_lock,
    credential_lock_options, read_credential, require_key_store, restore_rotated_credential_file,
    rotate_unreadable_credential_file, save_change,
};
use crate::transport::ChatGptTransport;

pub const ATTEMPT_EXPIRATION_SECS: u64 = 600; // 10 minutes

pub fn now_unix_secs() -> u64 {
    crate::store::now_secs()
}

#[derive(Clone)]
pub struct SignInAttempt {
    pub attempt_id: String,
    pub verifier: String,
    pub state: String,
    pub nonce: String,
    pub redirect_uri: String,
    pub client_id: String,
    pub authorize_url: String,
    pub begin_epoch: u64,
    pub begin_registration: Option<Registration>,
    pub created_at_unix: u64,
    pub listener: Option<Arc<TcpListener>>,
}

impl fmt::Debug for SignInAttempt {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("SignInAttempt")
            .field("attempt_id", &self.attempt_id)
            .field("client_id", &self.client_id)
            .field("redirect_uri", &self.redirect_uri)
            .field("created_at_unix", &self.created_at_unix)
            .finish_non_exhaustive()
    }
}

impl SignInAttempt {
    pub fn is_expired(&self) -> bool {
        now_unix_secs().saturating_sub(self.created_at_unix) >= ATTEMPT_EXPIRATION_SECS
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignInResult {
    pub outcome: ClosedOutcome,
    /// Saved, but its action-log line couldn't be written.
    #[serde(default, skip_serializing_if = "is_false")]
    pub saved_unlogged: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignOutResult {
    pub revoked: bool,
    /// Saved, but its action-log line couldn't be written.
    #[serde(default, skip_serializing_if = "is_false")]
    pub saved_unlogged: bool,
}

impl SignOutResult {
    fn saved(revoked: bool) -> Self {
        Self {
            revoked,
            saved_unlogged: false,
        }
    }
}

fn is_false(value: &bool) -> bool {
    !value
}

/// Whether the journal holds a usable ChatGPT sign-in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SignInState {
    SignedOut,
    SignedIn,
}

/// A local, token-free view of the credential file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatGptStatus {
    pub state: SignInState,
    pub signed_in: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<u64>,
    pub plan_usage_declined: bool,
    pub client_refused: bool,
}

impl ChatGptStatus {
    fn from_doc(doc: Option<&ChatGptSignInDoc>) -> Self {
        let tokens = doc.and_then(|doc| doc.tokens.as_ref());
        Self {
            state: if tokens.is_some() {
                SignInState::SignedIn
            } else {
                SignInState::SignedOut
            },
            signed_in: tokens.is_some(),
            email: doc.and_then(|doc| doc.email.clone()),
            expires_at: tokens.map(|tokens| tokens.expires_at),
            plan_usage_declined: doc.is_some_and(|doc| doc.plan_usage_declined),
            client_refused: doc
                .and_then(|doc| doc.registration.as_ref())
                .is_some_and(|registration| registration.client_refused),
        }
    }
}

/// Where a sign-in attempt stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AttemptState {
    Pending,
    SignedIn,
    Failed,
    Expired,
}

/// An attempt's state, with the outcome that ended it once it is no longer pending.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct AttemptStatus {
    pub state: AttemptState,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<ClosedOutcome>,
    /// Saved, but its action-log line couldn't be written.
    #[serde(default, skip_serializing_if = "is_false")]
    pub saved_unlogged: bool,
}

impl AttemptStatus {
    fn ended(outcome: ClosedOutcome) -> Self {
        let state = match outcome {
            ClosedOutcome::SignedIn => AttemptState::SignedIn,
            ClosedOutcome::Expired => AttemptState::Expired,
            _ => AttemptState::Failed,
        };
        Self {
            state,
            reason: Some(outcome),
            saved_unlogged: false,
        }
    }
}

struct ActiveAttemptEntry {
    attempt: SignInAttempt,
    claimed: bool,
}

#[derive(Clone, Copy)]
struct FinishedAttempt {
    created_at_unix: u64,
    outcome: ClosedOutcome,
    saved_unlogged: bool,
}

// Lock order: ACTIVE_ATTEMPT before FINISHED_ATTEMPTS.
static ACTIVE_ATTEMPT: Mutex<Option<ActiveAttemptEntry>> = Mutex::new(None);
static FINISHED_ATTEMPTS: Mutex<BTreeMap<String, FinishedAttempt>> = Mutex::new(BTreeMap::new());

fn past_lifetime(created_at_unix: u64) -> bool {
    now_unix_secs().saturating_sub(created_at_unix) >= ATTEMPT_EXPIRATION_SECS
}

/// Record how an attempt ended. The first outcome recorded for an attempt stands.
fn record_finished(attempt: &SignInAttempt, outcome: ClosedOutcome, saved_unlogged: bool) {
    if let Ok(mut finished) = FINISHED_ATTEMPTS.lock() {
        finished.retain(|_, record| !past_lifetime(record.created_at_unix));
        finished
            .entry(attempt.attempt_id.clone())
            .or_insert(FinishedAttempt {
                created_at_unix: attempt.created_at_unix,
                outcome,
                saved_unlogged,
            });
    }
}

fn finished(attempt_id: &str) -> Option<FinishedAttempt> {
    FINISHED_ATTEMPTS
        .lock()
        .ok()
        .and_then(|finished| finished.get(attempt_id).copied())
}

fn is_cancelled(attempt_id: &str) -> bool {
    finished(attempt_id).is_some_and(|record| record.outcome == ClosedOutcome::Cancelled)
}

/// Record the outcome of an attempt this process is tracking as its active attempt. A replaced
/// attempt already reads `cancelled`, and an attempt begun by another process is not tracked.
fn record_outcome(attempt: &SignInAttempt, outcome: ClosedOutcome, saved_unlogged: bool) {
    if let Ok(guard) = ACTIVE_ATTEMPT.lock()
        && guard
            .as_ref()
            .is_some_and(|entry| entry.attempt.attempt_id == attempt.attempt_id)
    {
        record_finished(attempt, outcome, saved_unlogged);
    }
}

enum Claim {
    Claimed,
    Cancelled,
    AlreadyClaimed,
}

/// Take the single use of an attempt for one callback.
fn claim(attempt: &SignInAttempt) -> Claim {
    let Ok(mut guard) = ACTIVE_ATTEMPT.lock() else {
        return Claim::Claimed;
    };
    if is_cancelled(&attempt.attempt_id) {
        return Claim::Cancelled;
    }
    if let Some(entry) = guard.as_mut()
        && entry.attempt.attempt_id == attempt.attempt_id
    {
        if entry.claimed {
            return Claim::AlreadyClaimed;
        }
        entry.claimed = true;
    }
    Claim::Claimed
}

/// Make `attempt` the one pending attempt; a previous one reads `cancelled` from now on.
pub fn set_active_attempt(attempt: SignInAttempt) {
    if let Ok(mut guard) = ACTIVE_ATTEMPT.lock() {
        if let Some(previous) = guard.take() {
            record_finished(&previous.attempt, ClosedOutcome::Cancelled, false);
        }
        *guard = Some(ActiveAttemptEntry {
            attempt,
            claimed: false,
        });
    }
}

pub fn get_active_attempt() -> Option<SignInAttempt> {
    if let Ok(guard) = ACTIVE_ATTEMPT.lock() {
        guard.as_ref().map(|e| e.attempt.clone())
    } else {
        None
    }
}

/// The active attempt with this id, or the outcome refusing it: `cancelled` for a replaced
/// attempt, `expired` for anything else.
pub fn active_attempt_named(attempt_id: &str) -> Result<SignInAttempt, ClosedOutcome> {
    if let Ok(guard) = ACTIVE_ATTEMPT.lock()
        && let Some(entry) = guard.as_ref()
        && entry.attempt.attempt_id == attempt_id
    {
        if entry.attempt.is_expired() {
            return Err(ClosedOutcome::Expired);
        }
        return Ok(entry.attempt.clone());
    }
    match finished(attempt_id) {
        Some(record)
            if record.outcome == ClosedOutcome::Cancelled
                && !past_lifetime(record.created_at_unix) =>
        {
            Err(ClosedOutcome::Cancelled)
        }
        _ => Err(ClosedOutcome::Expired),
    }
}

/// Where an attempt stands. An unknown id, including one from before a restart, and any attempt
/// past its lifetime read `expired`.
pub fn attempt_status(attempt_id: &str) -> AttemptStatus {
    let active_created_at = ACTIVE_ATTEMPT.lock().ok().and_then(|guard| {
        guard
            .as_ref()
            .filter(|entry| entry.attempt.attempt_id == attempt_id)
            .map(|entry| entry.attempt.created_at_unix)
    });
    match (finished(attempt_id), active_created_at) {
        (
            Some(FinishedAttempt {
                created_at_unix, ..
            }),
            _,
        )
        | (None, Some(created_at_unix))
            if past_lifetime(created_at_unix) =>
        {
            AttemptStatus::ended(ClosedOutcome::Expired)
        }
        (Some(record), _) => AttemptStatus {
            saved_unlogged: record.saved_unlogged,
            ..AttemptStatus::ended(record.outcome)
        },
        (None, Some(_)) => AttemptStatus {
            state: AttemptState::Pending,
            reason: None,
            saved_unlogged: false,
        },
        (None, None) => AttemptStatus::ended(ClosedOutcome::Expired),
    }
}

/// A fresh `urn:uuid:` host id from a random version 4 UUID.
pub fn generate_host_id() -> Result<String, CredentialError> {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).map_err(|e| CredentialError::Io(e.to_string()))?;
    Ok(host_id_from_bytes(bytes))
}

fn host_id_from_bytes(mut bytes: [u8; 16]) -> String {
    bytes[6] = (bytes[6] & 0x0f) | 0x40;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    let hex: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
    format!(
        "urn:uuid:{}-{}-{}-{}-{}",
        &hex[0..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..32]
    )
}

/// Begin a sign-in whose browser callback this journal's own loopback listener catches.
pub fn begin_sign_in(journal: &Path) -> Result<SignInAttempt, CredentialError> {
    begin_with(journal, None)
}

/// Begin a sign-in whose browser callback the solstone app showing this journal catches at
/// `redirect_uri`, on the computer the owner is at. This journal binds no listener of its own,
/// so the app's listener has no rival even when both run on one computer; the app hands the
/// callback back and it finishes through the attempt's single-use finish. An address that is
/// not SIWC's loopback callback is refused as `redirect_invalid`.
pub fn begin_brokered_sign_in(
    journal: &Path,
    redirect_uri: &str,
) -> Result<SignInAttempt, CredentialError> {
    let redirect_uri = broker_redirect_uri(redirect_uri)
        .ok_or_else(|| CredentialError::Refused(Some("redirect_invalid".to_owned())))?;
    begin_with(journal, Some(redirect_uri))
}

fn begin_with(
    journal: &Path,
    broker_redirect: Option<String>,
) -> Result<SignInAttempt, CredentialError> {
    let auth_base = auth_base_url();

    let _lock =
        acquire_credential_lock(journal, credential_lock_options()).map_err(|e| match e {
            LockError::Timeout(_) => CredentialError::Busy,
            other => CredentialError::Io(other.to_string()),
        })?;

    let saved = read_credential(journal)?;
    require_key_store(journal)?;
    let doc = match saved {
        Some(doc) => doc,
        None => {
            let initial = ChatGptSignInDoc::new_initial(generate_host_id()?);
            save_change(journal, &initial)?;
            initial
        }
    };

    let (listener, redirect_uri) = match broker_redirect {
        Some(redirect_uri) => (None, redirect_uri),
        None => {
            let (listener, redirect_uri) = bind_loopback_listener().map_err(|e| {
                CredentialError::Io(format!("failed to bind loopback listener: {e}"))
            })?;
            (Some(Arc::new(listener)), redirect_uri)
        }
    };

    let params = build_authorize_params(
        &auth_base,
        &redirect_uri,
        &doc.host_id,
        doc.registration.as_ref(),
        doc.email.as_deref(),
        doc.plan_usage_declined,
    )
    .map_err(|e| CredentialError::Io(e.to_string()))?;

    let attempt_id = random_token(16).map_err(|e| CredentialError::Io(e.to_string()))?;
    let attempt = SignInAttempt {
        attempt_id,
        verifier: params.verifier,
        state: params.state,
        nonce: params.nonce,
        redirect_uri: params.redirect_uri,
        client_id: params.client_id,
        authorize_url: params.authorize_url,
        begin_epoch: doc.epoch,
        begin_registration: doc.registration.clone(),
        created_at_unix: now_unix_secs(),
        listener,
    };

    set_active_attempt(attempt.clone());

    Ok(attempt)
}

pub fn finish_sign_in(
    journal: &Path,
    transport: &dyn ChatGptTransport,
    attempt: &SignInAttempt,
    callback_input: Option<&str>,
    timeout: Duration,
) -> Result<SignInResult, ClosedOutcome> {
    finish_sign_in_with_copy(
        journal,
        transport,
        attempt,
        callback_input,
        timeout,
        &CallbackCopy::english(),
    )
}

pub fn finish_sign_in_with_copy(
    journal: &Path,
    transport: &dyn ChatGptTransport,
    attempt: &SignInAttempt,
    callback_input: Option<&str>,
    timeout: Duration,
    copy: &CallbackCopy,
) -> Result<SignInResult, ClosedOutcome> {
    finish_sign_in_noting(
        journal,
        transport,
        attempt,
        callback_input,
        timeout,
        copy,
        &|_| true,
    )
}

/// Finish a sign-in and tell `note` how it ended, once. `note` answers whether it could write
/// that down. The attempt reads as finished only after that, so whoever is asking about it
/// hears of a missing log line together with the outcome.
pub fn finish_sign_in_noting(
    journal: &Path,
    transport: &dyn ChatGptTransport,
    attempt: &SignInAttempt,
    callback_input: Option<&str>,
    timeout: Duration,
    copy: &CallbackCopy,
    note: &dyn Fn(ClosedOutcome) -> bool,
) -> Result<SignInResult, ClosedOutcome> {
    let (finished, ends_attempt) =
        run_finish(journal, transport, attempt, callback_input, timeout, copy);
    let outcome = match finished {
        Ok(()) => ClosedOutcome::SignedIn,
        Err(outcome) => outcome,
    };
    let saved_unlogged = !note(outcome) && finished.is_ok();
    if ends_attempt {
        record_outcome(attempt, outcome, saved_unlogged);
    }
    finished.map(|()| SignInResult {
        outcome,
        saved_unlogged,
    })
}

/// How a finish went, and whether that ends the attempt. A refused callback leaves it pending.
fn run_finish(
    journal: &Path,
    transport: &dyn ChatGptTransport,
    attempt: &SignInAttempt,
    callback_input: Option<&str>,
    timeout: Duration,
    copy: &CallbackCopy,
) -> (Result<(), ClosedOutcome>, bool) {
    if attempt.is_expired() {
        return (Err(ClosedOutcome::Expired), false);
    }

    let expected_client_id =
        (attempt.client_id != DYNAMIC_CLIENT_ID).then_some(attempt.client_id.as_str());

    // 1. Receive callback or parse pasted input
    let (code, callback_client_id, mut response_stream) = match callback_input {
        Some(input) => {
            match parse_pasted_callback_detailed(input, &attempt.state, expected_client_id) {
                Ok((c, cid)) => (c, cid, None),
                // A wrong or missing state, or an address that is not the callback, leaves the
                // attempt pending.
                Err(Err(_)) => return (Err(ClosedOutcome::CallbackInvalid), false),
                Err(Ok(outcome)) => return (Err(outcome), claims(attempt)),
            }
        }
        None => {
            let Some(listener) = &attempt.listener else {
                return (Err(ClosedOutcome::CallbackInvalid), false);
            };
            match receive_browser_callback_with_copy(
                listener,
                &attempt.state,
                expected_client_id,
                timeout,
                copy,
            ) {
                Ok(req) => (req.code, req.client_id, req.stream),
                // The listener's wait ending is not the attempt ending; its lifetime decides.
                Err(ClosedOutcome::Expired) => return (Err(ClosedOutcome::Expired), false),
                Err(outcome) => return (Err(outcome), claims(attempt)),
            }
        }
    };

    let (finished, ends_attempt) = match claim(attempt) {
        Claim::Claimed => (
            exchange_and_save(journal, transport, attempt, code, callback_client_id),
            true,
        ),
        Claim::Cancelled => (Err(ClosedOutcome::Cancelled), false),
        Claim::AlreadyClaimed => (Err(ClosedOutcome::CallbackInvalid), false),
    };
    respond_to_callback_stream_with_copy(
        response_stream.as_mut(),
        finished.err().unwrap_or(ClosedOutcome::SignedIn),
        copy,
    );
    (finished, ends_attempt)
}

/// Whether a callback refused before any exchange ends the attempt: not when another callback
/// already holds it.
fn claims(attempt: &SignInAttempt) -> bool {
    matches!(claim(attempt), Claim::Claimed)
}

/// The saved document a result is checked against. With none, a forget won.
fn doc_for_result(journal: &Path) -> Result<ChatGptSignInDoc, ClosedOutcome> {
    read_credential(journal)
        .map_err(|error| match error {
            CredentialError::Io(_) => ClosedOutcome::ReadFailed,
            error => storage_outcome(error),
        })?
        .ok_or(ClosedOutcome::Superseded)
}

/// How a sign-in ends when its document is damaged or can't be saved.
fn storage_outcome(error: CredentialError) -> ClosedOutcome {
    match error {
        CredentialError::StoreUnavailable => ClosedOutcome::StoreUnavailable,
        _ => ClosedOutcome::Storage,
    }
}

/// Step 3: lock and re-read. The registration must still hold this client id and the epoch
/// must match the begin snapshot; otherwise another sign-in or a forget won and this result is
/// discarded. On refusal the lock is already released.
fn lock_for_result(
    journal: &Path,
    attempt: &SignInAttempt,
    client_id: &str,
) -> Result<(FileLock, ChatGptSignInDoc), ClosedOutcome> {
    let lock = acquire_credential_lock(journal, credential_lock_options())
        .map_err(|_| ClosedOutcome::Busy)?;
    if is_cancelled(&attempt.attempt_id) {
        return Err(ClosedOutcome::Cancelled);
    }
    let doc = doc_for_result(journal)?;
    let registration_matches = doc
        .registration
        .as_ref()
        .is_some_and(|registration| registration.client_id == client_id);
    if doc.epoch != attempt.begin_epoch || !registration_matches {
        return Err(ClosedOutcome::Superseded);
    }
    Ok((lock, doc))
}

fn exchange_and_save(
    journal: &Path,
    transport: &dyn ChatGptTransport,
    attempt: &SignInAttempt,
    code: String,
    callback_client_id: Option<String>,
) -> Result<(), ClosedOutcome> {
    let auth_base = auth_base_url();

    // Step 1: Lock. Epoch and registration must still match the begin snapshot.
    let lock =
        acquire_credential_lock(journal, credential_lock_options()).map_err(|e| match e {
            LockError::Timeout(_) => ClosedOutcome::Busy,
            _ => ClosedOutcome::Storage,
        })?;
    let mut doc = doc_for_result(journal)?;
    if doc.epoch != attempt.begin_epoch || doc.registration != attempt.begin_registration {
        return Err(ClosedOutcome::Superseded);
    }
    // The code works once, and what it buys has to be saved.
    require_key_store(journal).map_err(storage_outcome)?;

    let effective_client_id = if attempt.client_id == DYNAMIC_CLIENT_ID {
        let issued_cid = callback_client_id
            .filter(|cid| !cid.is_empty() && cid != DYNAMIC_CLIENT_ID)
            .ok_or(ClosedOutcome::CallbackInvalid)?;
        doc.registration = Some(Registration {
            client_id: issued_cid.clone(),
            client_refused: false,
        });
        // A new registration starts with no account bound to it.
        doc.subject = None;
        doc.email = None;
        save_change(journal, &doc).map_err(storage_outcome)?;
        issued_cid
    } else {
        attempt.client_id.clone()
    };

    let saved_subject = doc.subject.clone();
    drop(lock); // Release lock before exchange

    if is_cancelled(&attempt.attempt_id) {
        return Err(ClosedOutcome::Cancelled);
    }

    // Step 2: Exchange outside the lock.
    let exchange = match exchange_code_for_tokens(
        transport,
        &auth_base,
        &code,
        &attempt.redirect_uri,
        &effective_client_id,
        &attempt.verifier,
        &attempt.nonce,
        saved_subject.as_deref(),
        Duration::from_secs(30),
    ) {
        Ok(exchange) => exchange,
        Err(ClosedOutcome::RegistrationRefused) => {
            // The refusal is written only past the same re-read check as any other result.
            let (_lock, mut doc) = lock_for_result(journal, attempt, &effective_client_id)?;
            if let Some(registration) = &mut doc.registration {
                registration.client_refused = true;
            }
            save_change(journal, &doc).map_err(storage_outcome)?;
            return Err(ClosedOutcome::RegistrationRefused);
        }
        Err(outcome) => return Err(outcome),
    };

    // Step 3: every write from this result happens only past the re-read check. A discarded
    // result's refresh token is revoked after the lock is released.
    let kept =
        lock_for_result(journal, attempt, &effective_client_id).and_then(|(_lock, mut doc)| {
            doc.subject = exchange.subject.clone();
            doc.email = exchange.email.clone();
            doc.plan_usage_declined = !exchange.plan_usage_granted;
            if exchange.plan_usage_granted {
                doc.tokens = exchange.tokens.clone();
                doc.sign_in_id = Some(random_token(16).map_err(|_| ClosedOutcome::Storage)?);
            } else {
                doc.tokens = None;
            }
            save_change(journal, &doc).map_err(storage_outcome)?;
            if exchange.plan_usage_granted {
                Ok(())
            } else {
                Err(ClosedOutcome::PlanUsageNotGranted)
            }
        });
    if kept.is_err() {
        let _ = revoke_refresh_token(
            transport,
            &auth_base,
            &exchange.refresh_token,
            &effective_client_id,
        );
    }
    kept
}

pub fn finish_active_sign_in(
    journal: &Path,
    transport: &dyn ChatGptTransport,
    callback_input: Option<&str>,
    timeout: Duration,
) -> Result<SignInResult, ClosedOutcome> {
    let Some(attempt) = get_active_attempt() else {
        return Err(ClosedOutcome::Expired);
    };
    if attempt.is_expired() {
        return Err(ClosedOutcome::Expired);
    }
    finish_sign_in(journal, transport, &attempt, callback_input, timeout)
}

pub fn sign_out(
    journal: &Path,
    transport: &dyn ChatGptTransport,
    forget: bool,
) -> Result<SignOutResult, CredentialError> {
    let auth_base = auth_base_url();

    let _lock =
        acquire_credential_lock(journal, credential_lock_options()).map_err(|e| match e {
            LockError::Timeout(_) => CredentialError::Busy,
            other => CredentialError::Io(other.to_string()),
        })?;

    let mut doc = match read_credential(journal) {
        Ok(Some(doc)) => doc,
        Ok(None) => return Ok(SignOutResult::saved(true)),
        Err(CredentialError::Storage(_) | CredentialError::Io(_)) if forget => {
            return replace_unreadable(journal);
        }
        Err(error) => return Err(error),
    };
    let to_revoke = doc.tokens.as_ref().and_then(|tokens| {
        let client_id = doc.registration.as_ref()?.client_id.clone();
        Some((tokens.refresh_token.clone(), client_id))
    });

    if forget {
        doc.registration = None;
        doc.tokens = None;
        doc.subject = None;
        doc.email = None;
        doc.plan_usage_declined = false;
        doc.sign_in_id = None;
        doc.epoch = doc.epoch.saturating_add(1);
    } else {
        doc.tokens = None;
        doc.sign_in_id = None;
    }

    save_change(journal, &doc)?;

    drop(_lock); // Release lock before revoking

    // With nothing held, nothing is left to revoke.
    Ok(SignOutResult::saved(to_revoke.is_none_or(
        |(refresh_token, client_id)| {
            revoke_refresh_token(transport, &auth_base, &refresh_token, &client_id)
        },
    )))
}

/// Forget a sign-in that can't be read: its file is kept aside and a new one started. When that
/// can't be saved, the file goes back. The caller holds the credential lock.
fn replace_unreadable(journal: &Path) -> Result<SignOutResult, CredentialError> {
    require_key_store(journal)?;
    let fresh = ChatGptSignInDoc::new_initial(generate_host_id()?);
    let moved = rotate_unreadable_credential_file(journal)
        .map_err(|error| CredentialError::Io(error.to_string()))?;
    save_change(journal, &fresh).inspect_err(|_| {
        if let Some(moved) = &moved {
            restore_rotated_credential_file(journal, moved);
        }
    })?;
    Ok(SignOutResult::saved(false))
}

pub fn get_status(journal: &Path) -> Result<ChatGptStatus, CredentialError> {
    Ok(ChatGptStatus::from_doc(read_credential(journal)?.as_ref()))
}

pub fn registration(journal: &Path) -> Result<Option<Registration>, CredentialError> {
    Ok(read_credential(journal)?.and_then(|doc| doc.registration))
}

pub fn account_identity(journal: &Path) -> Result<ChatGptAccountIdentity, CredentialError> {
    let doc = read_credential(journal)?;
    Ok(ChatGptAccountIdentity {
        client_id: doc
            .as_ref()
            .and_then(|doc| doc.registration.as_ref())
            .map(|registration| registration.client_id.clone()),
        sign_in_id: doc.as_ref().and_then(|doc| doc.sign_in_id.clone()),
        subject: doc.and_then(|doc| doc.subject),
    })
}

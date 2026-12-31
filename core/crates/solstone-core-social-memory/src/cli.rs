// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The `__social` command: sign in to the owner's atproto account with the
//! loopback client, share an activity into a space on that account, keep
//! shared copies in step, follow a space someone shared, and bring what it
//! holds into this journal. The sharing screens' sign-in lives here too.
//!
//! Compiled into every build with `dev-command`, shipped journals included.
//! A rehearsal build also needs the `rig` feature (solstone-core's
//! `social-memory-rig`): with it, `SOLSTONE_SOCIAL_RIG` naming a rig file
//! sends every request to that rig and nowhere else. Without it the variable
//! is never read, and requests go to the owner's real hosts.

use std::ffi::OsString;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use jiff::Timestamp;
use solstone_core_cli_copy::{Value, render_for};
use solstone_core_oauth::atproto::DpopKeyPair;
use solstone_core_oauth::atproto_client::{
    AtprotoAuthServer, AuthorizationStart, DEFAULT_PLC_DIRECTORY, HandleDns, PendingAuthorization,
    begin_authorization, complete_authorization, discover_auth_server, is_atproto_did,
    loopback_client_id, resolve_identity,
};
use solstone_core_oauth::callback::{
    AttemptGate, CallbackError, CallbackOutcome, CallbackPolicy, ClaimResult, ClaimSource,
    LoopbackBindSpec, LoopbackHost, LoopbackListener, parse_callback_url,
    receive_loopback_callback, respond_to_callback_stream,
};
use solstone_core_oauth::random_token;
use solstone_core_oauth::registration::RegistrationMode;
use solstone_core_oauth::ssrf::{OAuthHttpClient, SsrfHttpsClient};
use solstone_core_oauth::store::{
    ClientRegistration, CredentialError, LoadResult, OAuthCredentialDoc, OAuthCredentialManager,
    OAuthTokens, ServiceId, acquire_credential_lock, load_credential_file, now_unix_secs,
    save_credential_file,
};

use crate::dns::SystemHandleDns;
use crate::record::ActivityRef;
#[cfg(feature = "rig")]
use crate::rig::{RigConfig, RigDns, RigHttp};
use crate::sign_in_scope;
use crate::space::{Session, space_authority};
use crate::store::{
    self, ReceiveReport, followed_spaces, receive_space, share_with_readers, shares, sync_shares,
};

/// The journal's stored atproto sign-in, `config/atproto-social-sign-in.json`.
const SERVICE: &str = "atproto-social";
const CALLBACK_PATH: &str = "/callback";
const SIGN_IN_WAIT: Duration = Duration::from_secs(600);

/// The environment variable naming a rehearsal rig file.
#[cfg(feature = "rig")]
pub const RIG_ENV: &str = "SOLSTONE_SOCIAL_RIG";

const EXIT_USAGE: i32 = 64;
const EXIT_FAILURE: i32 = 1;

/// True when the arguments ask only for help, which reads no journal.
pub fn is_help(args: &[OsString]) -> bool {
    args.is_empty() || args.iter().any(|a| a == "-h" || a == "--help")
}

/// Where requests go: the owner's real hosts, or a rehearsal rig.
pub(crate) struct Net {
    pub(crate) http: Arc<dyn OAuthHttpClient>,
    pub(crate) dns: Box<dyn HandleDns>,
    pub(crate) plc: String,
    entryway: String,
    rig_mode: bool,
}

impl Net {
    #[cfg(test)]
    pub(crate) fn for_test(http: Arc<dyn OAuthHttpClient>) -> Self {
        /// No TXT records anywhere, so handles resolve by the well-known file.
        struct NoTxt;
        impl HandleDns for NoTxt {
            fn txt(&self, _name: &str) -> Option<Vec<String>> {
                Some(Vec::new())
            }
        }
        Self {
            http,
            dns: Box::new(NoTxt),
            plc: "https://plc.test".into(),
            entryway: "https://auth.test".into(),
            rig_mode: true,
        }
    }

    /// The owner's real hosts; with the `rig` feature, the rehearsal rig
    /// `SOLSTONE_SOCIAL_RIG` names instead, when it is set.
    pub(crate) fn from_env() -> Result<Self, String> {
        #[cfg(feature = "rig")]
        if let Some(path) = std::env::var_os(RIG_ENV) {
            let config = RigConfig::load(Path::new(&path))?;
            let entryway = config
                .entryway
                .clone()
                .unwrap_or_else(|| format!("https://pds.{}", config.domain));
            let rig = RigHttp::new(config)?;
            let plc = rig.plc().to_owned();
            return Ok(Self {
                http: Arc::new(rig),
                dns: Box::new(RigDns),
                plc,
                entryway,
                rig_mode: true,
            });
        }
        Ok(Self {
            http: Arc::new(SsrfHttpsClient::new()),
            dns: Box::new(SystemHandleDns),
            plc: DEFAULT_PLC_DIRECTORY.to_owned(),
            entryway: "https://bsky.social".to_owned(),
            rig_mode: false,
        })
    }
}

enum Failure {
    Usage,
    /// Already reported.
    Quiet,
    StoreUnavailable,
    SignedOut,
    Message(String),
    Detail(String),
}

impl<E: std::fmt::Display> From<E> for Failure {
    fn from(err: E) -> Self {
        Self::Detail(err.to_string())
    }
}

struct Output<'a> {
    locale: &'a str,
}

impl Output<'_> {
    fn text(&self, id: &str, args: &[(&str, Value<'_>)]) -> String {
        render_for(self.locale, id, args)
    }

    fn line(&self, id: &str, args: &[(&str, Value<'_>)]) {
        println!("{}", self.text(id, args));
        let _ = std::io::stdout().flush();
    }

    fn counted(
        &self,
        id: &str,
        quantity_name: &str,
        display_name: &str,
        quantity: usize,
        extra: &[(&str, Value<'_>)],
    ) {
        let shown = quantity.to_string();
        let mut args: Vec<(&str, Value<'_>)> = vec![
            (quantity_name, Value::Cardinal(quantity as i64)),
            (display_name, Value::String(&shown)),
        ];
        args.extend(extra.iter().cloned());
        self.line(id, &args);
    }
}

/// Run `solstone journal __social …` against `journal`. Returns the exit code.
pub fn run(args: &[OsString], journal: &Path, locale: &str) -> i32 {
    let out = Output { locale };
    if is_help(args) {
        out.line("journal.cli.social.usage", &[]);
        return 0;
    }
    let args: Option<Vec<String>> = args.iter().map(|a| a.to_str().map(str::to_owned)).collect();
    let result = match args {
        Some(args) => Net::from_env()
            .map_err(Failure::Detail)
            .and_then(|net| dispatch(&out, &net, journal, &args)),
        None => Err(Failure::Usage),
    };
    match result {
        Ok(()) => 0,
        Err(Failure::Usage) => {
            eprintln!("{}", out.text("journal.cli.social.usage", &[]));
            EXIT_USAGE
        }
        Err(Failure::Quiet) => EXIT_FAILURE,
        Err(Failure::StoreUnavailable) => {
            eprintln!("{}", out.text("journal.cli.signin.store.unavailable", &[]));
            EXIT_FAILURE
        }
        Err(Failure::SignedOut) => {
            eprintln!("{}", out.text("journal.cli.social.signed.out", &[]));
            EXIT_FAILURE
        }
        Err(Failure::Message(id)) => {
            eprintln!("{}", out.text(&id, &[]));
            EXIT_FAILURE
        }
        Err(Failure::Detail(detail)) => {
            eprintln!(
                "{}",
                out.text(
                    "journal.cli.social.failed",
                    &[("detail", Value::String(&detail))]
                )
            );
            EXIT_FAILURE
        }
    }
}

fn dispatch(out: &Output<'_>, net: &Net, journal: &Path, args: &[String]) -> Result<(), Failure> {
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    match words.as_slice() {
        ["experience-sync"] => {
            // Activity and Experience shares have separate signing/choice stores.
            // A scheduled pass must also revise an earlier activity publication.
            let activities = if shares(journal)?.is_empty() {
                Ok(())
            } else {
                sync(out, net, journal)
            };
            let account = DashboardAccount::new(journal.to_owned());
            if account
                .status()
                .map_err(|e| Failure::Detail(solstone_core_window_catalog::text(out.locale, e.1)))?
                ["signed_in"]
                != true
            {
                return activities;
            }
            let received = crate::sync::sync(journal);
            let sent = crate::shares::sync(journal);
            sent.and(received)
                .map_err(|err| {
                    Failure::Detail(solstone_core_window_catalog::text(out.locale, err.1))
                })
                .and(activities)
        }
        ["resolve", who] => resolve(out, net, who),
        ["sign-in", who] => sign_in(out, net, journal, who),
        ["status"] => status(out, journal),
        ["share", facet, day, id, rest @ ..] => {
            let with = with_list(rest)?;
            share(out, net, journal, &activity(facet, day, id), &with)
        }
        ["sync"] => sync(out, net, journal),
        ["unshare", facet, day, id] => unshare(out, net, journal, &activity(facet, day, id)),
        ["follow", space] => follow(out, net, journal, space),
        ["receive"] => receive(out, net, journal),
        _ => Err(Failure::Usage),
    }
}

fn activity(facet: &str, day: &str, id: &str) -> ActivityRef {
    ActivityRef {
        facet: facet.to_owned(),
        day: day.to_owned(),
        id: id.to_owned(),
    }
}

fn with_list(rest: &[&str]) -> Result<Vec<String>, Failure> {
    let mut with = Vec::new();
    let mut iter = rest.iter();
    while let Some(flag) = iter.next() {
        match (*flag, iter.next()) {
            ("--with", Some(who)) => with.push((*who).to_owned()),
            _ => return Err(Failure::Usage),
        }
    }
    if with.is_empty() {
        return Err(Failure::Usage);
    }
    Ok(with)
}

fn service() -> ServiceId {
    ServiceId::new(SERVICE).expect("constant service id is valid")
}

// ---- resolve -------------------------------------------------------------

fn resolve(out: &Output<'_>, net: &Net, who: &str) -> Result<(), Failure> {
    let identity = resolve_identity(net.http.as_ref(), net.dns.as_ref(), who, &net.plc)?;
    let account = account_label(identity.handle.as_deref(), &identity.did);
    out.line(
        "journal.cli.social.resolve.done",
        &[
            ("account", Value::String(&account)),
            ("did", Value::String(&identity.did)),
            ("host", Value::String(&identity.pds)),
        ],
    );
    Ok(())
}

// ---- sign-in -------------------------------------------------------------

fn sign_in(out: &Output<'_>, net: &Net, journal: &Path, who: &str) -> Result<(), Failure> {
    let (attempt, listener) = start_attempt(net, Some(who), &sign_in_scope(), None, None)?;
    let listener = listener.ok_or_else(|| Failure::Detail("loopback listener missing".into()))?;
    out.line(
        "journal.cli.social.signin.open",
        &[("address", Value::String(&attempt.pending.authorize_url))],
    );
    let account = finish_loopback(
        net,
        journal,
        &service(),
        attempt,
        listener,
        &AtomicBool::new(false),
    )?;
    out.line(
        "journal.cli.social.signin.done",
        &[("account", Value::String(&account))],
    );
    Ok(())
}

pub use solstone_core_oauth::callback::is_allowed_hosted_redirect_uri;

struct Attempt {
    pending: PendingAuthorization,
    key: DpopKeyPair,
    revocation_endpoint: Option<String>,
    handle: Option<String>,
}

enum StartError {
    BadRedirectUri,
    AccountNotFound(String),
    Loopback(String),
    Upstream(String),
}

impl From<StartError> for Failure {
    fn from(err: StartError) -> Self {
        match err {
            StartError::BadRedirectUri => Self::Detail("invalid redirect URI".into()),
            StartError::AccountNotFound(detail)
            | StartError::Loopback(detail)
            | StartError::Upstream(detail) => Self::Detail(detail),
        }
    }
}

fn par_scopes(scope: &str) -> Vec<String> {
    let group = format!("include:{}", crate::AUTH_GROUPS_PERMISSION_SET);
    let group_suffix = format!(" {group}");
    let mut candidates = vec![scope.to_owned()];
    if let Some(no_blob) = scope.strip_suffix(" blob:image/*") {
        candidates.push(no_blob.into());
        if let Some(base) = no_blob.strip_suffix(&group_suffix) {
            candidates.push(format!("{base} blob:image/*"));
            candidates.push(base.into());
        }
    } else if let Some(base) = scope.strip_suffix(&group_suffix) {
        candidates.push(base.into());
    }
    candidates
}

fn start_attempt(
    net: &Net,
    who: Option<&str>,
    scope: &str,
    hosted_client_id: Option<&str>,
    broker_redirect_uri: Option<&str>,
) -> Result<(Attempt, Option<LoopbackListener>), StartError> {
    if let Some(uri) = broker_redirect_uri
        && !is_allowed_hosted_redirect_uri(uri)
    {
        return Err(StartError::BadRedirectUri);
    }
    let http = net.http.as_ref();
    let (server, identity) = match who {
        None => (
            AtprotoAuthServer::from_issuer(http, &net.entryway)
                .map_err(|e| StartError::Upstream(e.to_string()))?,
            None,
        ),
        Some(url) if url.starts_with("https://") => (
            discover_auth_server(http, url).map_err(|e| StartError::Upstream(e.to_string()))?,
            None,
        ),
        Some(account) => {
            let identity =
                resolve_identity(http, net.dns.as_ref(), account, &net.plc).map_err(|err| {
                    match err {
                        solstone_core_oauth::atproto_client::AtprotoClientError::HandleNotResolved
                        | solstone_core_oauth::atproto_client::AtprotoClientError::InvalidIdentifier => {
                            StartError::AccountNotFound(err.to_string())
                        }
                        other => StartError::Upstream(other.to_string()),
                    }
                })?;
            (
                discover_auth_server(http, &identity.pds)
                    .map_err(|e| StartError::Upstream(e.to_string()))?,
                Some(identity),
            )
        }
    };
    let (listener, redirect_uri) = match broker_redirect_uri {
        Some(uri) => (None, uri.to_owned()),
        None => {
            let bound = LoopbackListener::bind(&LoopbackBindSpec::ephemeral(
                LoopbackHost::Ipv4Loopback,
                CALLBACK_PATH,
            ))
            .map_err(|e| StartError::Loopback(e.to_string()))?;
            let uri = bound.redirect_uri().to_owned();
            (Some(bound), uri)
        }
    };
    let key = DpopKeyPair::generate().map_err(|e| StartError::Loopback(e.to_string()))?;
    let authorize = |scope: &str| {
        let client_id = match hosted_client_id {
            Some(id) => id.to_owned(),
            None => loopback_client_id(&redirect_uri, scope),
        };
        begin_authorization(
            http,
            &AuthorizationStart {
                server: &server,
                client_id: &client_id,
                redirect_uri: &redirect_uri,
                scope,
                login_hint: who,
                expected_did: identity.as_ref().map(|i| i.did.as_str()),
                dpop_key: &key,
                now_unix: now_unix_secs(),
            },
        )
    };
    let mut candidates = par_scopes(scope).into_iter();
    let mut candidate = candidates.next().expect("initial scope");
    let pending = loop {
        match authorize(&candidate) {
            Ok(pending) => break pending,
            Err(err) => {
                if matches!(&err, solstone_core_oauth::atproto_client::AtprotoClientError::Par(
                    solstone_core_oauth::atproto::ParError::Rejected { error: Some(code), .. }
                ) if code == "invalid_scope")
                    && let Some(next) = candidates.next()
                {
                    candidate = next;
                    continue;
                }
                return Err(StartError::Upstream(err.to_string()));
            }
        }
    };
    Ok((
        Attempt {
            pending,
            key,
            handle: identity.and_then(|i| i.handle),
            revocation_endpoint: server.metadata.revocation_endpoint,
        },
        listener,
    ))
}

fn exchange_and_save(
    net: &Net,
    journal: &Path,
    service: &ServiceId,
    attempt: Attempt,
    code: &str,
    issuer: Option<&str>,
    abort_if_cancelled: Option<&AtomicBool>,
) -> Result<String, Failure> {
    let Attempt {
        pending,
        key,
        revocation_endpoint,
        handle,
    } = attempt;
    solstone_core_oauth::store::require_key_store(journal)
        .map_err(|_| Failure::StoreUnavailable)?;
    let session = complete_authorization(
        net.http.as_ref(),
        &pending,
        code,
        issuer,
        &key,
        now_unix_secs(),
        &net.plc,
    )?;
    let handle = handle.or_else(|| verified_handle(net, &session.did));
    let _lock = acquire_credential_lock(journal, service, Duration::from_secs(5))?;
    if abort_if_cancelled.is_some_and(|flag| flag.load(Ordering::Acquire)) {
        return Err(Failure::SignedOut);
    }
    solstone_core_oauth::store::require_key_store(journal)
        .map_err(|_| Failure::StoreUnavailable)?;
    let epoch = match load_credential_file(journal, service) {
        LoadResult::Present(existing) => existing.epoch.saturating_add(1),
        LoadResult::Unavailable => return Err(Failure::StoreUnavailable),
        LoadResult::Absent | LoadResult::Unreadable => 1,
    };
    let mut doc = OAuthCredentialDoc::new(service, &session.token_endpoint);
    doc.epoch = epoch;
    doc.issuer = Some(session.issuer.clone());
    doc.revocation_endpoint = revocation_endpoint;
    let started = now_unix_secs();
    doc.extra.insert("pds".into(), session.pds.into());
    doc.extra
        .insert("session_started_at".into(), started.into());
    doc.extra
        .insert("renew_by".into(), started.saturating_add(14 * 86400).into());
    doc.registration = Some(ClientRegistration {
        client_id: session.client_id.clone(),
        client_secret: None,
        mode: RegistrationMode::Static,
        client_refused: false,
    });
    doc.dpop_key_pkcs8_b64 = Some(key.to_pkcs8_b64());
    doc.dpop_nonce = session.tokens.dpop_nonce.clone();
    doc.subject = Some(session.did.clone());
    doc.account_label = handle;
    doc.tokens = Some(OAuthTokens {
        access_token: session.tokens.access_token.clone(),
        refresh_token: session.tokens.refresh_token.clone(),
        token_type: session.tokens.token_type.clone(),
        expires_at: session
            .tokens
            .expires_in
            .map(|secs| now_unix_secs().saturating_add(secs)),
        scopes: session.tokens.scopes.clone(),
    });
    save_credential_file(journal, service, &doc).map_err(|err| {
        if solstone_core_oauth::store::require_key_store(journal).is_err() {
            Failure::StoreUnavailable
        } else {
            err.into()
        }
    })?;
    Ok(account_label(doc.account_label.as_deref(), &session.did))
}

fn finish_loopback(
    net: &Net,
    journal: &Path,
    service: &ServiceId,
    attempt: Attempt,
    listener: LoopbackListener,
    cancel: &AtomicBool,
) -> Result<String, Failure> {
    let policy = CallbackPolicy::new(&attempt.pending.state, &attempt.pending.redirect_uri)
        .with_expected_issuer(&attempt.pending.issuer, true);
    let mut delivery = match receive_loopback_callback(&listener, &policy, SIGN_IN_WAIT, cancel) {
        Ok(delivery) => delivery,
        Err(CallbackError::Timeout) => {
            return Err(Failure::Message(
                "journal.cli.social.signin.expired".to_owned(),
            ));
        }
        Err(err) => return Err(err.into()),
    };
    let callback = match delivery.outcome {
        CallbackOutcome::Accepted(callback) => callback,
        CallbackOutcome::ProviderError { error, .. } => {
            respond_to_callback_stream(Some(&mut delivery.stream), false);
            return Err(if error == "access_denied" {
                Failure::Message("journal.cli.social.signin.declined".to_owned())
            } else {
                Failure::Detail(error)
            });
        }
        CallbackOutcome::InvalidForAttempt(err) => {
            respond_to_callback_stream(Some(&mut delivery.stream), false);
            return Err(err.into());
        }
        CallbackOutcome::Ignored(_) => {
            respond_to_callback_stream(Some(&mut delivery.stream), false);
            return Err(Failure::Message(
                "journal.cli.social.signin.expired".to_owned(),
            ));
        }
    };
    match exchange_and_save(
        net,
        journal,
        service,
        attempt,
        &callback.code,
        callback.issuer.as_deref(),
        Some(cancel),
    ) {
        Ok(account) => {
            respond_to_callback_stream(Some(&mut delivery.stream), true);
            Ok(account)
        }
        Err(err) => {
            respond_to_callback_stream(Some(&mut delivery.stream), false);
            Err(err)
        }
    }
}

fn stored_pds(doc: &OAuthCredentialDoc) -> Option<&str> {
    doc.extra
        .get("pds")
        .and_then(serde_json::Value::as_str)
        .or(doc.resource.as_deref())
}

fn expired(doc: &OAuthCredentialDoc) -> bool {
    doc.extra
        .get("renew_by")
        .and_then(serde_json::Value::as_u64)
        .is_some_and(|end| end <= now_unix_secs())
}

/// Start payload returned to the dashboard so `window.solstoneOAuthBroker`
/// can coordinate native loopback, mobile `app.solstone:/callback`, or manual
/// callback-URL paste alongside direct loopback delivery.
#[derive(Debug, Clone, serde::Serialize)]
pub struct DashboardSignInStart {
    pub attempt_id: String,
    pub authorize_url: String,
    pub expected_state: String,
    pub redirect_uri: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AttemptOutcome {
    Pending,
    SignedIn,
    Failed(&'static str),
    Expired,
}

struct PendingExchange {
    net: Net,
    attempt: Attempt,
}

struct DashboardAttempt {
    attempt_id: String,
    policy: CallbackPolicy,
    gate: AttemptGate,
    outcome: Mutex<AttemptOutcome>,
    exchange: Mutex<Option<PendingExchange>>,
}

/// Owns the current dashboard callback attempt. The command-line grant uses
/// a different scope and credential file, and can be renewed independently.
#[derive(Clone)]
pub struct DashboardAccount {
    journal: PathBuf,
    pending: Arc<Mutex<Option<Arc<DashboardAttempt>>>>,
}

fn dashboard_service() -> ServiceId {
    ServiceId::new("atproto-experiences").expect("constant service id")
}

fn store_error() -> crate::links::Error {
    crate::links::Error(503, "journal.window.signin.store.unavailable")
}

fn has_grant(
    journal: &Path,
    did: &str,
    allows: impl FnOnce(&[String]) -> bool,
) -> Result<bool, crate::links::Error> {
    match load_credential_file(journal, &dashboard_service()) {
        LoadResult::Unavailable => Err(store_error()),
        LoadResult::Absent | LoadResult::Unreadable => Ok(false),
        LoadResult::Present(doc) => Ok(doc.subject.as_deref() == Some(did)
            && !expired(&doc)
            && doc.tokens.is_some_and(|t| allows(&t.scopes))),
    }
}
pub(crate) fn photo_grant(journal: &Path, did: &str) -> Result<bool, crate::links::Error> {
    has_grant(journal, did, |scopes| {
        scopes.iter().any(|scope| {
            matches!(
                scope.as_str(),
                "blob:image/*"
                    | "blob:image/jpeg"
                    | "blob:*/*"
                    | "blob?accept=image/*"
                    | "blob?accept=*/*"
            )
        })
    })
}

pub(crate) fn groups_grant(journal: &Path, did: &str) -> Result<bool, crate::links::Error> {
    has_grant(journal, did, group_read_scopes)
}

fn group_read_scopes(scopes: &[String]) -> bool {
    let includes = format!("include:{}", crate::AUTH_GROUPS_PERMISSION_SET);
    if scopes.contains(&includes) {
        return true;
    }
    [
        crate::ATGRP_META_SPACE_TYPE,
        crate::ATGRP_MEMBERS_SPACE_TYPE,
    ]
    .iter()
    .all(|kind| {
        scopes.iter().any(|s| {
            let Some((name, query)) = s.strip_prefix("space:").and_then(|s| s.split_once('?'))
            else {
                return false;
            };
            if name != "*" && name != *kind {
                return false;
            }
            let mut any_authority = false;
            let mut saw_action = false;
            let mut read = false;
            for field in query.split('&') {
                match field {
                    "authority=*" => any_authority = true,
                    "action=read" => {
                        saw_action = true;
                        read = true;
                    }
                    key if key.starts_with("action=") => saw_action = true,
                    key if key.starts_with("authority=") => return false,
                    key if key.starts_with("skey=") && key != "skey=*" && key != "skey=self" => {
                        return false;
                    }
                    _ => {}
                }
            }
            // @atproto/oauth-scopes omits `action=` when all default actions
            // (read, create, update, delete) are granted, including org.atgrp.members.
            any_authority && (!saw_action || read)
        })
    })
}

impl DashboardAccount {
    pub fn new(journal: PathBuf) -> Self {
        Self {
            journal,
            pending: Default::default(),
        }
    }

    pub fn status(&self) -> Result<serde_json::Value, crate::links::Error> {
        match load_credential_file(&self.journal, &dashboard_service()) {
            LoadResult::Present(doc) if doc.tokens.is_some() && !expired(&doc) => {
                let renew_by = doc
                    .extra
                    .get("renew_by")
                    .and_then(serde_json::Value::as_i64)
                    .and_then(|s| Timestamp::from_second(s).ok())
                    .map(|t| t.to_string());
                Ok(serde_json::json!({"built":true, "signed_in":true,
                    "handle":doc.account_label.or(doc.subject), "renew_by":renew_by}))
            }
            LoadResult::Unavailable => Err(store_error()),
            LoadResult::Unreadable => Err(crate::links::Error(
                500,
                "journal.window.facets.experiences.error.read.sign",
            )),
            _ => Ok(serde_json::json!({"built":true, "signed_in":false})),
        }
    }

    pub fn begin(
        &self,
        handle: Option<&str>,
        broker_redirect_uri: Option<&str>,
    ) -> Result<DashboardSignInStart, crate::links::Error> {
        let net = Net::from_env().map_err(|_| {
            crate::links::Error(500, "journal.window.facets.experiences.error.start.sign")
        })?;
        self.begin_with_net(net, handle, broker_redirect_uri)
    }

    fn begin_with_net(
        &self,
        net: Net,
        handle: Option<&str>,
        broker_redirect_uri: Option<&str>,
    ) -> Result<DashboardSignInStart, crate::links::Error> {
        let handle = handle.map(str::trim).filter(|s| !s.is_empty());
        let broker_redirect_uri = broker_redirect_uri.map(str::trim).filter(|s| !s.is_empty());
        let (hosted_client_id, scope) = if net.rig_mode {
            (None, crate::experience_loopback_scope())
        } else {
            (
                Some(crate::HOSTED_CLIENT_ID),
                crate::experience_sign_in_scope(),
            )
        };
        let (attempt, listener) =
            start_attempt(&net, handle, &scope, hosted_client_id, broker_redirect_uri).map_err(
                |err| match err {
                    StartError::BadRedirectUri => crate::links::Error(
                        400,
                        "journal.window.facets.experiences.error.finish.request",
                    ),
                    StartError::AccountNotFound(_) => crate::links::Error(
                        404,
                        "journal.window.facets.experiences.error.find.account",
                    ),
                    StartError::Loopback(_) => crate::links::Error(
                        500,
                        "journal.window.facets.experiences.error.open.sign.callback",
                    ),
                    StartError::Upstream(_) => crate::links::Error(
                        502,
                        "journal.window.facets.experiences.error.start.sign.account.host",
                    ),
                },
            )?;

        let attempt_id = random_token(24).map_err(|_| {
            crate::links::Error(500, "journal.window.facets.experiences.error.start.sign")
        })?;
        let start_payload = DashboardSignInStart {
            attempt_id: attempt_id.clone(),
            authorize_url: attempt.pending.authorize_url.clone(),
            expected_state: attempt.pending.state.clone(),
            redirect_uri: attempt.pending.redirect_uri.clone(),
        };
        let policy = CallbackPolicy::new(&attempt.pending.state, &attempt.pending.redirect_uri)
            .with_expected_issuer(&attempt.pending.issuer, true);
        let gate = AttemptGate::new(now_unix_secs(), SIGN_IN_WAIT.as_secs());
        let state = Arc::new(DashboardAttempt {
            attempt_id,
            policy,
            gate,
            outcome: Mutex::new(AttemptOutcome::Pending),
            exchange: Mutex::new(Some(PendingExchange { net, attempt })),
        });

        {
            let mut pending = self.pending.lock().map_err(|_| {
                crate::links::Error(500, "journal.window.facets.experiences.error.start.sign")
            })?;
            if let Some(previous) = pending.replace(Arc::clone(&state)) {
                previous.gate.cancel();
            }
        }

        if let Some(listener) = listener {
            let journal = self.journal.clone();
            let thread_state = Arc::clone(&state);
            std::thread::Builder::new()
                .name("account-sign-in".into())
                .spawn(move || {
                    run_dashboard_loopback(&journal, &thread_state, listener);
                })
                .map_err(|_| {
                    state.gate.cancel();
                    crate::links::Error(
                        500,
                        "journal.window.facets.experiences.error.open.sign.callback",
                    )
                })?;
        }

        Ok(start_payload)
    }

    pub fn signin_status(
        &self,
        attempt_id: &str,
    ) -> Result<serde_json::Value, crate::links::Error> {
        let current = {
            let pending = self.pending.lock().map_err(|_| {
                crate::links::Error(500, "journal.window.facets.experiences.error.read.sign")
            })?;
            pending
                .as_ref()
                .filter(|a| a.attempt_id == attempt_id)
                .cloned()
        };
        let Some(attempt) = current else {
            return Ok(serde_json::json!({ "state": "expired" }));
        };
        let outcome = *attempt
            .outcome
            .lock()
            .unwrap_or_else(|err| err.into_inner());
        match outcome {
            AttemptOutcome::Pending => {
                if attempt.gate.is_expired(now_unix_secs()) {
                    Ok(serde_json::json!({ "state": "expired" }))
                } else {
                    Ok(serde_json::json!({ "state": "pending" }))
                }
            }
            AttemptOutcome::SignedIn => Ok(serde_json::json!({
                "state": "signed_in",
                "status": self.status()?,
            })),
            AttemptOutcome::Failed(key) => Ok(serde_json::json!({
                "state": "failed",
                "error_key": key,
            })),
            AttemptOutcome::Expired => Ok(serde_json::json!({ "state": "expired" })),
        }
    }

    pub fn finish_callback(
        &self,
        attempt_id: &str,
        callback_url: &str,
    ) -> Result<serde_json::Value, crate::links::Error> {
        let attempt = {
            let pending = self.pending.lock().map_err(|_| {
                crate::links::Error(500, "journal.window.facets.experiences.error.start.sign")
            })?;
            pending
                .as_ref()
                .filter(|a| a.attempt_id == attempt_id)
                .cloned()
        };
        let Some(attempt) = attempt else {
            return Err(crate::links::Error(
                410,
                "journal.window.facets.experiences.error.open.sign.callback",
            ));
        };
        let validated = match parse_callback_url(callback_url.trim(), &attempt.policy) {
            CallbackOutcome::Accepted(cb) => cb,
            CallbackOutcome::Ignored(_) => {
                return Err(crate::links::Error(
                    400,
                    "journal.window.facets.experiences.error.finish.request",
                ));
            }
            CallbackOutcome::ProviderError { .. } | CallbackOutcome::InvalidForAttempt(_) => {
                let _ = attempt
                    .gate
                    .try_claim(ClaimSource::BrokerOrPaste, now_unix_secs());
                *attempt.outcome.lock().unwrap_or_else(|e| e.into_inner()) =
                    AttemptOutcome::Failed("journal.window.facets.experiences.error.start.sign");
                return Err(crate::links::Error(
                    400,
                    "journal.window.facets.experiences.error.start.sign",
                ));
            }
        };
        match attempt
            .gate
            .try_claim(ClaimSource::BrokerOrPaste, now_unix_secs())
        {
            ClaimResult::Claimed => {}
            ClaimResult::AlreadyClaimed { .. } => {
                if *attempt.outcome.lock().unwrap_or_else(|e| e.into_inner())
                    == AttemptOutcome::SignedIn
                {
                    return Ok(serde_json::json!({
                        "ok": true,
                        "status": self.status()?,
                    }));
                }
                return Err(crate::links::Error(
                    409,
                    "journal.window.facets.experiences.error.open.sign.callback",
                ));
            }
            ClaimResult::Cancelled | ClaimResult::Expired => {
                *attempt.outcome.lock().unwrap_or_else(|e| e.into_inner()) =
                    AttemptOutcome::Expired;
                return Err(crate::links::Error(
                    410,
                    "journal.window.facets.experiences.error.open.sign.callback",
                ));
            }
        }
        let Some(PendingExchange {
            net,
            attempt: inner,
        }) = attempt
            .exchange
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take()
        else {
            return Err(crate::links::Error(
                410,
                "journal.window.facets.experiences.error.open.sign.callback",
            ));
        };
        match exchange_and_save(
            &net,
            &self.journal,
            &dashboard_service(),
            inner,
            &validated.code,
            validated.issuer.as_deref(),
            None,
        ) {
            Ok(_) => {
                *attempt.outcome.lock().unwrap_or_else(|e| e.into_inner()) =
                    AttemptOutcome::SignedIn;
                Ok(serde_json::json!({
                    "ok": true,
                    "status": self.status()?,
                }))
            }
            Err(Failure::StoreUnavailable) => {
                *attempt.outcome.lock().unwrap_or_else(|e| e.into_inner()) =
                    AttemptOutcome::Failed(store_error().1);
                Err(store_error())
            }
            Err(_) => {
                *attempt.outcome.lock().unwrap_or_else(|e| e.into_inner()) = AttemptOutcome::Failed(
                    "journal.window.facets.experiences.error.start.sign.account.host",
                );
                Err(crate::links::Error(
                    502,
                    "journal.window.facets.experiences.error.start.sign.account.host",
                ))
            }
        }
    }

    pub fn cancel_signin(&self, attempt_id: Option<&str>) -> Result<(), crate::links::Error> {
        let mut pending = self.pending.lock().map_err(|_| {
            crate::links::Error(
                500,
                "journal.window.facets.experiences.error.finish.request",
            )
        })?;
        let matches = match (pending.as_ref(), attempt_id) {
            (Some(active), Some(id)) => active.attempt_id == id,
            (Some(_), None) => true,
            (None, _) => false,
        };
        if matches && let Some(active) = pending.take() {
            active.gate.cancel();
            *active.outcome.lock().unwrap_or_else(|e| e.into_inner()) = AttemptOutcome::Expired;
        }
        Ok(())
    }

    pub fn sign_out(&self) -> Result<(), crate::links::Error> {
        {
            let mut pending = self.pending.lock().map_err(|_| {
                crate::links::Error(
                    500,
                    "journal.window.facets.experiences.error.finish.signing.out",
                )
            })?;
            if let Some(active) = pending.take() {
                active.gate.cancel();
            }
        }
        let net = Net::from_env().map_err(|_| {
            crate::links::Error(
                500,
                "journal.window.facets.experiences.error.finish.signing.out",
            )
        })?;
        let manager =
            OAuthCredentialManager::new(self.journal.clone(), dashboard_service(), net.http);
        manager.sign_out(true).map_err(|_| {
            crate::links::Error(500, "journal.window.facets.experiences.error.forget.sign")
        })?;
        Ok(())
    }
}

fn run_dashboard_loopback(journal: &Path, state: &DashboardAttempt, listener: LoopbackListener) {
    let cancel = state.gate.cancel_flag();
    let mut delivery =
        match receive_loopback_callback(&listener, &state.policy, SIGN_IN_WAIT, &cancel) {
            Ok(delivery) => delivery,
            Err(CallbackError::Timeout) => {
                let mut outcome = state.outcome.lock().unwrap_or_else(|e| e.into_inner());
                if *outcome == AttemptOutcome::Pending {
                    *outcome = AttemptOutcome::Expired;
                }
                return;
            }
            Err(_) => return,
        };
    let callback = match delivery.outcome {
        CallbackOutcome::Accepted(cb) => cb,
        CallbackOutcome::ProviderError { .. }
        | CallbackOutcome::InvalidForAttempt(_)
        | CallbackOutcome::Ignored(_) => {
            respond_to_callback_stream(Some(&mut delivery.stream), false);
            let _ = state.gate.try_claim(ClaimSource::Loopback, now_unix_secs());
            *state.outcome.lock().unwrap_or_else(|e| e.into_inner()) =
                AttemptOutcome::Failed("journal.window.facets.experiences.error.start.sign");
            return;
        }
    };
    if state.gate.try_claim(ClaimSource::Loopback, now_unix_secs()) != ClaimResult::Claimed {
        respond_to_callback_stream(Some(&mut delivery.stream), false);
        return;
    }
    let Some(PendingExchange { net, attempt }) = state
        .exchange
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .take()
    else {
        respond_to_callback_stream(Some(&mut delivery.stream), false);
        return;
    };
    match exchange_and_save(
        &net,
        journal,
        &dashboard_service(),
        attempt,
        &callback.code,
        callback.issuer.as_deref(),
        None,
    ) {
        Ok(_) => {
            *state.outcome.lock().unwrap_or_else(|e| e.into_inner()) = AttemptOutcome::SignedIn;
            respond_to_callback_stream(Some(&mut delivery.stream), true);
        }
        Err(Failure::StoreUnavailable) => {
            *state.outcome.lock().unwrap_or_else(|e| e.into_inner()) =
                AttemptOutcome::Failed(store_error().1);
            respond_to_callback_stream(Some(&mut delivery.stream), false);
        }
        Err(_) => {
            *state.outcome.lock().unwrap_or_else(|e| e.into_inner()) = AttemptOutcome::Failed(
                "journal.window.facets.experiences.error.start.sign.account.host",
            );
            respond_to_callback_stream(Some(&mut delivery.stream), false);
        }
    }
}

fn account_label(handle: Option<&str>, did: &str) -> String {
    handle.map_or_else(|| did.to_owned(), ToOwned::to_owned)
}

/// The stored sign-in, refreshed if its access token is about to expire.
pub(crate) struct Signed {
    did: String,
    pds: String,
    access_token: String,
    nonce: Option<String>,
    dpop_key: DpopKeyPair,
}

fn signed_in(net: &Net, journal: &Path) -> Result<Signed, Failure> {
    signed_for(net, journal, service())
}

pub(crate) fn dashboard_signed(net: &Net, journal: &Path) -> Result<Signed, crate::links::Error> {
    signed_for(net, journal, dashboard_service()).map_err(|err| match err {
        Failure::StoreUnavailable => store_error(),
        Failure::SignedOut => crate::links::Error(
            401,
            "journal.window.facets.experiences.error.sign.atmosphere.account.make.change",
        ),
        _ => crate::links::Error(
            502,
            "journal.window.facets.experiences.error.renew.sign.account.host",
        ),
    })
}

fn signed_doc(journal: &Path, service: &ServiceId) -> Result<OAuthCredentialDoc, Failure> {
    match load_credential_file(journal, service) {
        LoadResult::Present(doc) => Ok(doc),
        LoadResult::Unavailable => Err(Failure::StoreUnavailable),
        LoadResult::Unreadable | LoadResult::Absent => Err(Failure::SignedOut),
    }
}

fn signed_for(net: &Net, journal: &Path, service: ServiceId) -> Result<Signed, Failure> {
    let epoch = {
        let _lock = acquire_credential_lock(journal, &service, Duration::from_secs(5))?;
        let mut doc = signed_doc(journal, &service)?;
        if expired(&doc) || doc.tokens.is_none() {
            return Err(Failure::SignedOut);
        }
        if let Some(legacy) = doc.resource.take() {
            doc.extra.entry("pds".to_owned()).or_insert(legacy.into());
            save_credential_file(journal, &service, &doc)?;
        }
        doc.epoch
    };
    let manager = OAuthCredentialManager::new(
        journal.to_path_buf(),
        service.clone(),
        Arc::clone(&net.http),
    );
    let view = match manager.access_token() {
        Ok(view) => view,
        Err(CredentialError::StoreUnavailable) => return Err(Failure::StoreUnavailable),
        Err(CredentialError::SignInRequired) => return Err(Failure::SignedOut),
        Err(err) => return Err(err.into()),
    };
    let current = signed_doc(journal, &service)?;
    if current.epoch != epoch || current.tokens.is_none() {
        return Err(Failure::SignedOut);
    }
    let pds = stored_pds(&current).ok_or(Failure::SignedOut)?.to_owned();
    let did = current.subject.ok_or(Failure::SignedOut)?;
    let dpop_key = view
        .dpop_key_pkcs8_b64
        .as_deref()
        .ok_or(Failure::SignedOut)
        .and_then(|b64| DpopKeyPair::from_pkcs8_b64(b64).map_err(Failure::from))?;
    Ok(Signed {
        did,
        pds,
        access_token: view.access_token,
        nonce: view.dpop_nonce,
        dpop_key,
    })
}

impl Signed {
    pub(crate) fn session<'a>(&'a self, net: &'a Net) -> Session<'a> {
        Session {
            http: net.http.as_ref(),
            did: &self.did,
            pds: &self.pds,
            access_token: &self.access_token,
            dpop_key: &self.dpop_key,
            now_unix: now_unix_secs(),
            nonce: std::sync::Mutex::new(self.nonce.clone()),
        }
    }
}

// ---- status --------------------------------------------------------------

fn status(out: &Output<'_>, journal: &Path) -> Result<(), Failure> {
    match load_credential_file(journal, &service()) {
        LoadResult::Present(doc) if doc.tokens.is_some() && !expired(&doc) => {
            let did = doc.subject.clone().unwrap_or_default();
            let account = account_label(doc.account_label.as_deref(), &did);
            let host = stored_pds(&doc).unwrap_or_default();
            out.line(
                "journal.cli.social.status.account",
                &[
                    ("account", Value::String(&account)),
                    ("host", Value::String(host)),
                ],
            );
        }
        LoadResult::Unavailable => return Err(Failure::StoreUnavailable),
        _ => out.line("journal.cli.social.signed.out", &[]),
    }
    let spaces = followed_spaces(journal)?;
    let mut memories = 0;
    for space in &spaces {
        memories += store::received(journal, &space.space)?.len();
    }
    out.counted(
        "journal.cli.social.status.shares",
        "share_quantity",
        "shares",
        shares(journal)?.len(),
        &[],
    );
    out.counted(
        "journal.cli.social.status.spaces",
        "space_quantity",
        "spaces",
        spaces.len(),
        &[],
    );
    out.counted(
        "journal.cli.social.status.memories",
        "memory_quantity",
        "memories",
        memories,
        &[],
    );
    Ok(())
}

// ---- sharing -------------------------------------------------------------

fn share(
    out: &Output<'_>,
    net: &Net,
    journal: &Path,
    activity: &ActivityRef,
    with: &[String],
) -> Result<(), Failure> {
    let signed = signed_in(net, journal)?;
    let mut readers = Vec::new();
    for who in with {
        let identity = resolve_identity(net.http.as_ref(), net.dns.as_ref(), who, &net.plc)?;
        if identity.did != signed.did {
            readers.push(identity.did);
        }
    }
    if readers.is_empty() {
        return Err(Failure::Usage);
    }
    // Check the activity can be shared before creating a space for it.
    let title =
        crate::record::build_record(journal, activity, Timestamp::now(), Timestamp::now())?.title;
    let session = signed.session(net);
    let shared = share_with_readers(journal, &session, activity, readers, Timestamp::now())?;
    out.line(
        "journal.cli.social.share.done",
        &[
            ("title", Value::String(&title)),
            ("space", Value::String(&shared.space)),
        ],
    );
    Ok(())
}

fn sync(out: &Output<'_>, net: &Net, journal: &Path) -> Result<(), Failure> {
    if shares(journal)?.is_empty() {
        out.counted(
            "journal.cli.social.status.shares",
            "share_quantity",
            "shares",
            0,
            &[],
        );
        return Ok(());
    }
    let signed = signed_in(net, journal)?;
    let report = sync_shares(journal, &signed.session(net), Timestamp::now())?;
    if report.updated == 0 && report.removed == 0 {
        out.line("journal.cli.social.sync.current", &[]);
    }
    if report.updated > 0 {
        out.counted(
            "journal.cli.social.sync.updated",
            "activity_quantity",
            "activities",
            report.updated,
            &[],
        );
    }
    if report.removed > 0 {
        out.counted(
            "journal.cli.social.sync.removed",
            "activity_quantity",
            "activities",
            report.removed,
            &[],
        );
    }
    Ok(())
}

fn unshare(
    out: &Output<'_>,
    net: &Net,
    journal: &Path,
    activity: &ActivityRef,
) -> Result<(), Failure> {
    let held: Vec<_> = shares(journal)?
        .into_iter()
        .filter(|share| &share.activity == activity)
        .collect();
    if held.is_empty() {
        return Err(Failure::Message(
            "journal.cli.social.unshare.unknown".to_owned(),
        ));
    }
    let signed = signed_in(net, journal)?;
    let session = signed.session(net);
    for share in held {
        store::unshare(journal, &session, &share.space, &share.rkey)?;
    }
    out.line("journal.cli.social.unshare.done", &[]);
    Ok(())
}

// ---- receiving -----------------------------------------------------------

/// The sharer's handle, only when it verifies both ways against their DID.
pub(crate) fn verified_handle(net: &Net, did: &str) -> Option<String> {
    is_atproto_did(did)
        .then(|| resolve_identity(net.http.as_ref(), net.dns.as_ref(), did, &net.plc).ok())
        .flatten()
        .and_then(|identity| identity.handle)
}

fn follow(out: &Output<'_>, net: &Net, journal: &Path, space: &str) -> Result<(), Failure> {
    let authority = space_authority(space)?.to_owned();
    let signed = signed_in(net, journal)?;
    let handle = verified_handle(net, &authority);
    let report = receive_space(
        journal,
        &signed.session(net),
        space,
        handle.as_deref(),
        &net.plc,
        Timestamp::now(),
    )?;
    let sharer = account_label(handle.as_deref(), &authority);
    out.line(
        "journal.cli.social.follow.done",
        &[("sharer", Value::String(&sharer))],
    );
    report_receive(out, &sharer, &report);
    Ok(())
}

fn receive(out: &Output<'_>, net: &Net, journal: &Path) -> Result<(), Failure> {
    let spaces = followed_spaces(journal)?;
    if spaces.is_empty() {
        out.line("journal.cli.social.receive.nothing", &[]);
        return Ok(());
    }
    let signed = signed_in(net, journal)?;
    let mut failed = false;
    for followed in spaces {
        let sharer = account_label(
            followed.shared_by.handle.as_deref(),
            &followed.shared_by.did,
        );
        match receive_space(
            journal,
            &signed.session(net),
            &followed.space,
            followed.shared_by.handle.as_deref(),
            &net.plc,
            Timestamp::now(),
        ) {
            Ok(report) => report_receive(out, &sharer, &report),
            Err(err) => {
                failed = true;
                let detail = err.to_string();
                eprintln!(
                    "{}",
                    out.text(
                        "journal.cli.social.receive.failed",
                        &[
                            ("sharer", Value::String(&sharer)),
                            ("detail", Value::String(&detail)),
                        ],
                    )
                );
            }
        }
    }
    if failed { Err(Failure::Quiet) } else { Ok(()) }
}

fn report_receive(out: &Output<'_>, sharer: &str, report: &ReceiveReport) {
    let who = [("sharer", Value::String(sharer))];
    if report.added == 0 && report.updated == 0 && report.removed == 0 {
        out.line("journal.cli.social.receive.none", &who);
    }
    if report.added > 0 {
        out.counted(
            "journal.cli.social.receive.added",
            "activity_quantity",
            "activities",
            report.added,
            &who,
        );
    }
    if report.updated > 0 {
        out.counted(
            "journal.cli.social.receive.updated",
            "activity_quantity",
            "activities",
            report.updated,
            &who,
        );
    }
    if report.removed > 0 {
        out.counted(
            "journal.cli.social.receive.removed",
            "activity_quantity",
            "activities",
            report.removed,
            &who,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(items: &[&str]) -> Vec<OsString> {
        items.iter().map(OsString::from).collect()
    }

    #[test]
    fn a_legacy_grant_refreshes_without_resource_and_keeps_its_pds() {
        use crate::space::tests::Routes;
        let dir = tempfile::tempdir().unwrap();
        let http = Arc::new(Routes::new(vec![(
            "https://auth.test/token",
            200,
            serde_json::json!({
                "access_token":"fresh","refresh_token":"rotated","token_type":"DPoP","scope":"atproto","expires_in":3600
            }),
        )]));
        let net = Net::for_test(http.clone());
        let service = service();
        let mut doc = OAuthCredentialDoc::new(&service, "https://auth.test/token");
        doc.resource = Some("https://owner.test".into());
        doc.subject = Some("did:plc:owner".into());
        doc.registration = Some(ClientRegistration {
            client_id: "http://localhost?x".into(),
            client_secret: None,
            mode: RegistrationMode::Static,
            client_refused: false,
        });
        doc.dpop_key_pkcs8_b64 = Some(DpopKeyPair::generate().unwrap().to_pkcs8_b64());
        doc.dpop_nonce = Some("stored".into());
        doc.tokens = Some(OAuthTokens {
            access_token: "old".into(),
            refresh_token: Some("refresh".into()),
            token_type: "DPoP".into(),
            expires_at: Some(1),
            scopes: vec!["atproto".into()],
        });
        save_credential_file(dir.path(), &service, &doc).unwrap();
        let signed = signed_for(&net, dir.path(), service.clone())
            .ok()
            .expect("refresh existing grant");
        assert_eq!(signed.pds, "https://owner.test");
        assert_eq!(signed.access_token, "fresh");
        let requests = http.requests.lock().unwrap();
        assert_eq!(requests.len(), 1);
        let body = std::str::from_utf8(requests[0].body.as_ref().unwrap()).unwrap();
        assert!(body.contains("grant_type=refresh_token") && !body.contains("resource="));
        let LoadResult::Present(mut current) = load_credential_file(dir.path(), &service) else {
            panic!("stored grant");
        };
        assert!(current.resource.is_none());
        assert_eq!(stored_pds(&current), Some("https://owner.test"));
        current.extra.insert("renew_by".into(), 1.into());
        save_credential_file(dir.path(), &service, &current).unwrap();
        assert!(matches!(
            signed_for(&net, dir.path(), service),
            Err(Failure::SignedOut)
        ));
    }

    #[test]
    fn help_reads_nothing() {
        assert!(is_help(&[]));
        assert!(is_help(&words(&["share", "--help"])));
        assert!(!is_help(&words(&["status"])));
    }

    #[test]
    fn a_share_needs_at_least_one_person() {
        assert!(with_list(&[]).is_err());
        assert!(with_list(&["--with"]).is_err());
        assert!(with_list(&["--to", "bob.test"]).is_err());
        assert_eq!(
            with_list(&["--with", "bob.test", "--with", "carol.test"]).ok(),
            Some(vec!["bob.test".to_owned(), "carol.test".to_owned()])
        );
    }

    #[test]
    fn hosted_redirect_uri_allowlist_matches_client_metadata() {
        for good in [
            "app.solstone:/callback",
            "http://127.0.0.1:49152/callback",
            "http://[::1]:49152/callback",
            "http://127.0.0.1:1024/callback",
            "http://[::1]:65535/callback",
        ] {
            assert!(is_allowed_hosted_redirect_uri(good), "should allow {good}");
        }
        for bad in [
            "https://evil.example/callback",
            "http://127.0.0.1:80/callback",
            "http://127.0.0.1:0/callback",
            "http://127.0.0.1:049152/callback",
            "http://127.0.0.1:49152/other",
            "http://localhost:49152/callback",
            "app.solstone://callback",
            "app.solstone:/callback?code=1",
            "app.solstone:/callback#frag",
            "solstone://oauth/callback",
        ] {
            assert!(!is_allowed_hosted_redirect_uri(bad), "should reject {bad}");
        }
    }

    #[test]
    fn hosted_broker_signin_uses_client_metadata_and_single_use_gate() {
        for rejected in 0..=3 {
            hosted_flow(rejected);
        }
    }

    #[test]
    fn recognizes_only_group_read_grants_for_both_metadata_spaces() {
        let meta = "space:org.atgrp.meta?authority=*&action=read&skey=self";
        let members = "space:org.atgrp.members?skey=self&authority=*&collection=org.atgrp.confirmation&action=read&action=create";
        // Real @atproto/oauth-scopes expansion omits `action=` when all default actions apply.
        let members_default_actions =
            "space:org.atgrp.members?authority=*&collection=org.atgrp.confirmation&skey=self";
        assert!(group_read_scopes(&[meta.into(), members.into()]));
        assert!(group_read_scopes(&[
            meta.into(),
            members_default_actions.into()
        ]));
        assert!(!group_read_scopes(&[meta.into()]));
        assert!(!group_read_scopes(&[
            meta.into(),
            "space:org.atgrp.members?authority=*&skey=self&action=create".into()
        ]));
        assert!(!group_read_scopes(&[
            meta.into(),
            "space:org.atgrp.members?authority=*&skey=self&action=read_self".into()
        ]));
        assert!(!group_read_scopes(&[
            meta.into(),
            members.replace("authority=*", "authority=did:plc:other")
        ]));
        assert!(!group_read_scopes(&[
            meta.into(),
            members.replace("skey=self", "skey=other")
        ]));
        assert!(group_read_scopes(&[
            "space:*?authority=*&action=read".into()
        ]));
        assert!(group_read_scopes(&["space:*?authority=*".into()]));
    }

    #[test]
    fn sharing_signout_and_source_disconnect_are_independent() {
        use solstone_core_import::bluesky::{
            repository::Kind,
            store::{self, Selection},
        };
        let (dir, sharing) = hosted_flow(0);
        let root = dir.path();
        let did = "did:plc:alice1234567890123456";
        let identity = solstone_core_oauth::atproto_client::ResolvedIdentity {
            did: did.into(),
            handle: Some("alice.test".into()),
            pds: "https://pds.test".into(),
        };
        let choice = Selection {
            kinds: [Kind::Post].into_iter().collect(),
            since: None,
            future_only: false,
        };
        assert!(!store::connected(root, did).unwrap());
        store::confirm(root, &identity, choice.clone()).unwrap();
        store::disconnect(root, did).unwrap();
        assert_eq!(sharing.status().unwrap()["signed_in"], true);
        assert!(photo_grant(root, did).unwrap());
        store::confirm(root, &identity, choice).unwrap();
        sharing.sign_out().unwrap();
        assert_eq!(sharing.status().unwrap()["signed_in"], false);
        assert!(store::connected(root, did).unwrap());
    }

    fn hosted_flow(rejected: usize) -> (tempfile::TempDir, DashboardAccount) {
        use crate::space::tests::Routes;
        let dir = tempfile::tempdir().unwrap();
        let mut routes = vec![
            (
                "https://auth.test/.well-known/oauth-authorization-server",
                200,
                serde_json::json!({
                    "issuer": "https://auth.test",
                    "authorization_endpoint": "https://auth.test/oauth/authorize",
                    "token_endpoint": "https://auth.test/oauth/token",
                    "pushed_authorization_request_endpoint": "https://auth.test/oauth/par",
                    "response_types_supported": ["code"],
                    "grant_types_supported": ["authorization_code", "refresh_token"],
                    "code_challenge_methods_supported": ["S256"],
                    "dpop_signing_alg_values_supported": ["ES256"],
                    "scopes_supported": ["atproto", "include:app.solstone.authSocial", "blob:image/*"],
                    "authorization_response_iss_parameter_supported": true,
                    "require_pushed_authorization_requests": true,
                    "client_id_metadata_document_supported": true
                }),
            ),
            (
                "https://auth.test/oauth/par",
                201,
                serde_json::json!({
                    "request_uri": "urn:ietf:params:oauth:request_uri:req-hosted-1",
                    "expires_in": 60
                }),
            ),
            (
                "https://auth.test/oauth/token",
                200,
                serde_json::json!({
                    "access_token": "tok-hosted-1",
                    "refresh_token": "ref-hosted-1",
                    "token_type": "DPoP",
                    "sub": "did:plc:alice1234567890123456",
                    "scope": "atproto include:app.solstone.authSocial blob:image/*",
                    "expires_in": 3600
                }),
            ),
            (
                "https://plc.test/did:plc:alice1234567890123456",
                200,
                serde_json::json!({
                    "id": "did:plc:alice1234567890123456",
                    "alsoKnownAs": ["at://alice.test"],
                    "service": [{
                        "id": "#atproto_pds",
                        "type": "AtprotoPersonalDataServer",
                        "serviceEndpoint": "https://pds.test"
                    }]
                }),
            ),
            (
                "https://pds.test/.well-known/oauth-protected-resource",
                200,
                serde_json::json!({
                    "resource": "https://pds.test",
                    "authorization_servers": ["https://auth.test"]
                }),
            ),
            (
                "https://alice.test/.well-known/atproto-did",
                200,
                serde_json::json!("did:plc:alice1234567890123456"),
            ),
        ];
        let base = "atproto include:app.solstone.authSocial";
        let grouped = format!("{base} include:org.atgrp.authParticipate");
        let scopes = [
            format!("{grouped} blob:image/*"),
            grouped,
            format!("{base} blob:image/*"),
            base.to_owned(),
        ];
        routes[2].2["scope"] = scopes[rejected].clone().into();
        for _ in 0..rejected {
            routes.insert(
                1,
                (
                    "https://auth.test/oauth/par",
                    400,
                    serde_json::json!({"error":"invalid_scope"}),
                ),
            );
        }
        let http = Arc::new(Routes::new(routes));
        let mut net = Net::for_test(http.clone());
        net.rig_mode = false;
        let account = DashboardAccount::new(dir.path().to_path_buf());
        let started = account
            .begin_with_net(net, None, Some("app.solstone:/callback"))
            .expect("hosted broker begin");
        assert_eq!(started.redirect_uri, "app.solstone:/callback");
        assert!(
            started
                .authorize_url
                .contains("client_id=https%3A%2F%2Fsolstone.app%2Foauth-client-metadata.json")
        );

        // Verify PAR sent hosted client_id and published permission set.
        {
            let requests = http.requests.lock().unwrap();
            let pars: Vec<_> = requests
                .iter()
                .filter(|r| r.url.ends_with("/oauth/par"))
                .collect();
            assert_eq!(pars.len(), rejected + 1);
            for (par, scope) in pars.iter().zip(&scopes) {
                let body = std::str::from_utf8(par.body.as_ref().unwrap()).unwrap();
                assert!(
                    body.contains(
                        "client_id=https%3A%2F%2Fsolstone.app%2Foauth-client-metadata.json"
                    )
                );
                assert!(body.contains("redirect_uri=app.solstone%3A%2Fcallback"));
                assert_eq!(
                    body.contains("include%3Aorg.atgrp.authParticipate"),
                    scope.contains("org.atgrp.authParticipate")
                );
                assert_eq!(body.contains("blob%3Aimage"), scope.contains("blob:image"));
            }
        }

        // Wrong state is ignored without consuming the pending attempt.
        let bad_state = "app.solstone:/callback?code=c1&state=wrong&iss=https%3A%2F%2Fauth.test";
        assert_eq!(
            account
                .finish_callback(&started.attempt_id, bad_state)
                .unwrap_err()
                .0,
            400
        );
        assert_eq!(
            account.signin_status(&started.attempt_id).unwrap()["state"],
            "pending"
        );

        // Matching callback succeeds and persists hosted client_id + photo_grant.
        let good_cb = format!(
            "app.solstone:/callback?code=c1&state={}&iss=https%3A%2F%2Fauth.test",
            started.expected_state
        );
        let done = account
            .finish_callback(&started.attempt_id, &good_cb)
            .expect("finish callback");
        assert_eq!(done["ok"], true);
        assert_eq!(done["status"]["signed_in"], true);
        assert_eq!(
            photo_grant(dir.path(), "did:plc:alice1234567890123456").unwrap(),
            scopes[rejected].contains("blob:")
        );
        assert_eq!(
            groups_grant(dir.path(), "did:plc:alice1234567890123456").unwrap(),
            scopes[rejected].contains("org.atgrp")
        );
        let LoadResult::Present(doc) = load_credential_file(dir.path(), &dashboard_service())
        else {
            panic!("saved credential");
        };
        assert_eq!(
            doc.registration.as_ref().map(|r| r.client_id.as_str()),
            Some(crate::HOSTED_CLIENT_ID)
        );
        (dir, account)
    }
}

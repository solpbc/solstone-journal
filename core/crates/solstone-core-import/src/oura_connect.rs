// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use serde_json::{Value, json};
use solstone_core_auth_flow::{
    BrowserInvocation, code_challenge_s256, current_target_os, percent_encode, plan_browser,
    random_token,
};
use solstone_core_journal_config::read_journal_config;
use solstone_core_oauth::callback::{
    CallbackCopy, CallbackError, CallbackOutcome, CallbackPolicy, LoopbackBindSpec, LoopbackHost,
    LoopbackListener, parse_callback_url, receive_loopback_callback_with_copy, write_http_response,
};

use crate::oura_http::{
    app_secret, forget_connection, hold_oura_lock, keep_connection, post_oura_token_form,
};
use crate::{BodyIngestError, BodyIngestErrorKind};

pub const CALLBACK_URL: &str = "http://localhost:8765/callback";
pub const MOBILE_CALLBACK_URL: &str = "solstone://oauth/callback";
const AUTH_URL: &str = "https://cloud.ouraring.com/oauth/authorize";
const OAUTH_SCOPES: [&str; 8] = [
    "daily",
    "heartrate",
    "workout",
    "tag",
    "session",
    "spo2",
    "stress",
    "heart_health",
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OuraConnectOptions {
    pub timeout_seconds: u64,
    /// The owner's own Oura app, given at the terminal. It is saved with the
    /// tokens, only once Oura has said yes, so a mistyped one leaves nothing
    /// behind: its client id in config, its secret in the sign-in. `None` uses
    /// the app this journal already holds.
    pub app: Option<OuraApp>,
}

impl Default for OuraConnectOptions {
    fn default() -> Self {
        Self {
            timeout_seconds: 300,
            app: None,
        }
    }
}

/// An Oura app the owner registered with Oura themselves.
#[derive(Clone, PartialEq, Eq)]
pub struct OuraApp {
    pub client_id: String,
    pub client_secret: String,
}

impl std::fmt::Debug for OuraApp {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("OuraApp")
            .field("client_id", &self.client_id)
            .finish_non_exhaustive()
    }
}

/// Whether a connect stopped because this journal holds no Oura app yet.
pub fn needs_oura_app(error: &BodyIngestError) -> bool {
    matches!(error.stage(), "oura_config_missing" | "client_id_missing")
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OuraConnectReport {
    scopes: Vec<String>,
}

impl OuraConnectReport {
    pub fn scopes(&self) -> &[String] {
        &self.scopes
    }
}

struct OuraClient {
    client_id: String,
    client_secret: Option<String>,
}

struct TokenValues {
    access_token: String,
    refresh_token: String,
    token_type: String,
    expires_at: f64,
}

trait ConnectPlatform {
    fn authorization_code(
        &mut self,
        authorization_url: &str,
        expected_state: &str,
        timeout: Duration,
    ) -> Result<String, BodyIngestError>;

    fn exchange(&mut self, form: &BTreeMap<String, String>) -> Result<Value, BodyIngestError>;
}

/// Caller-supplied plain-text bodies written to the browser tab on Oura OAuth callback.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OuraCallbackCopy {
    pub rejected: String,
    pub declined: String,
    pub allowed: String,
}

impl OuraCallbackCopy {
    pub fn english() -> Self {
        Self {
            rejected: "Oura authorization rejected.".to_owned(),
            declined: "Oura wasn't connected. you can close this tab.".to_owned(),
            allowed: "you allowed it at Oura. you can close this tab; the terminal says when it's connected.".to_owned(),
        }
    }
}

impl Default for OuraCallbackCopy {
    fn default() -> Self {
        Self::english()
    }
}

struct LiveConnectPlatform {
    copy: OuraCallbackCopy,
}

impl ConnectPlatform for LiveConnectPlatform {
    fn authorization_code(
        &mut self,
        authorization_url: &str,
        expected_state: &str,
        timeout: Duration,
    ) -> Result<String, BodyIngestError> {
        let spec = LoopbackBindSpec::fixed(LoopbackHost::Localhost, "/callback", 8765);
        let listener = LoopbackListener::bind(&spec)
            .map_err(|_| source("authorization_callback_unavailable"))?;
        open_browser(authorization_url)?;
        let copy = CallbackCopy {
            success: self.copy.allowed.clone(),
            failure: self.copy.rejected.clone(),
        };
        let mut received = receive_loopback_callback_with_copy(
            &listener,
            &CallbackPolicy::new(expected_state, listener.redirect_uri()),
            timeout,
            &AtomicBool::new(false),
            &copy,
        )
        .map_err(|error| match error {
            CallbackError::Timeout => source("authorization_timeout"),
            _ => source("authorization_callback"),
        })?;
        let (status, reason, body, result) = match received.outcome {
            CallbackOutcome::Accepted(value) => (200, "OK", &self.copy.allowed, Ok(value.code)),
            CallbackOutcome::ProviderError { .. } => (
                400,
                "Bad Request",
                &self.copy.declined,
                Err(source("authorization_declined")),
            ),
            _ => (
                400,
                "Bad Request",
                &self.copy.rejected,
                Err(source("authorization_callback")),
            ),
        };
        let _ = write_http_response(&mut received.stream, status, reason, body);
        result
    }

    fn exchange(&mut self, form: &BTreeMap<String, String>) -> Result<Value, BodyIngestError> {
        post_oura_token_form(form)
    }
}

pub fn connect_oura(
    journal: &Path,
    options: &OuraConnectOptions,
) -> Result<OuraConnectReport, BodyIngestError> {
    connect_oura_with_copy(journal, options, &OuraCallbackCopy::english())
}

pub fn connect_oura_with_copy(
    journal: &Path,
    options: &OuraConnectOptions,
    copy: &OuraCallbackCopy,
) -> Result<OuraConnectReport, BodyIngestError> {
    let mut platform = LiveConnectPlatform { copy: copy.clone() };
    connect_with_platform(journal, options, &mut platform)
}

fn connect_with_platform(
    journal: &Path,
    options: &OuraConnectOptions,
    platform: &mut dyn ConnectPlatform,
) -> Result<OuraConnectReport, BodyIngestError> {
    if options.timeout_seconds == 0 {
        return Err(source("authorization_timeout"));
    }
    let attempt = OuraAuthorization::begin(journal, options.app.clone(), CALLBACK_URL)?;
    let code = platform.authorization_code(
        &attempt.authorize_url,
        &attempt.state,
        Duration::from_secs(options.timeout_seconds),
    )?;
    attempt.exchange(code, |form| platform.exchange(form))
}

/// Private material for a single journal-owned authorization. Never serialized or logged.
pub struct OuraAuthorization {
    journal: PathBuf,
    client: OuraClient,
    app: Option<OuraApp>,
    id: String,
    state: String,
    authorize_url: String,
    redirect_uri: &'static str,
    verifier: String,
}

impl OuraAuthorization {
    pub fn begin(
        journal: &Path,
        app: Option<OuraApp>,
        redirect_uri: &str,
    ) -> Result<Self, BodyIngestError> {
        let redirect_uri = match redirect_uri {
            CALLBACK_URL => CALLBACK_URL,
            MOBILE_CALLBACK_URL => MOBILE_CALLBACK_URL,
            _ => return Err(source("invalid_redirect")),
        };
        let journal = pin_journal_target(journal)?;
        let client = match &app {
            Some(app)
                if !app.client_id.trim().is_empty() && !app.client_secret.trim().is_empty() =>
            {
                OuraClient {
                    client_id: app.client_id.clone(),
                    client_secret: Some(app.client_secret.clone()),
                }
            }
            Some(_) => return Err(source("client_id_missing")),
            None => read_client(&journal)?,
        };
        let state = random_token(32).map_err(|_| source("authorization_random"))?;
        let verifier = random_token(64).map_err(|_| source("authorization_random"))?;
        let authorize_url = authorization_url(
            &client.client_id,
            &state,
            &code_challenge_s256(&verifier),
            redirect_uri,
        );
        let id = random_token(24).map_err(|_| source("authorization_random"))?;
        Ok(Self {
            journal,
            client,
            app,
            id,
            state,
            authorize_url,
            redirect_uri,
            verifier,
        })
    }

    pub fn id(&self) -> &str {
        &self.id
    }
    pub fn authorize_url(&self) -> &str {
        &self.authorize_url
    }
    pub fn expected_state(&self) -> &str {
        &self.state
    }

    /// Ignore a stray browser return without consuming the attempt. A matching
    /// provider denial consumes it just as a valid code does.
    pub fn callback_code(&self, url: &str) -> Option<Result<String, BodyIngestError>> {
        match parse_callback_url(url, &CallbackPolicy::new(&self.state, self.redirect_uri)) {
            CallbackOutcome::Accepted(value) => Some(Ok(value.code)),
            CallbackOutcome::ProviderError { .. } => Some(Err(source("authorization_declined"))),
            CallbackOutcome::InvalidForAttempt(_) => Some(Err(source("authorization_callback"))),
            CallbackOutcome::Ignored(_) => None,
        }
    }

    pub fn finish(self, code: String) -> Result<OuraConnectReport, BodyIngestError> {
        self.exchange(code, post_oura_token_form)
    }

    fn exchange(
        self,
        code: String,
        exchange: impl FnOnce(&BTreeMap<String, String>) -> Result<Value, BodyIngestError>,
    ) -> Result<OuraConnectReport, BodyIngestError> {
        if code.is_empty() {
            return Err(source("authorization_callback"));
        }
        let _lock = hold_oura_lock(&self.journal)?;
        let mut form = BTreeMap::from([
            ("grant_type".to_owned(), "authorization_code".to_owned()),
            ("code".to_owned(), code),
            ("redirect_uri".to_owned(), self.redirect_uri.to_owned()),
            ("client_id".to_owned(), self.client.client_id),
            ("code_verifier".to_owned(), self.verifier),
        ]);
        if let Some(secret) = self.client.client_secret {
            form.insert("client_secret".to_owned(), secret);
        }
        let tokens = token_values(&exchange(&form)?)?;
        persist_tokens(&self.journal, tokens, self.app.as_ref())?;
        Ok(OuraConnectReport {
            scopes: OAUTH_SCOPES.map(str::to_owned).to_vec(),
        })
    }
}

fn read_client(journal: &Path) -> Result<OuraClient, BodyIngestError> {
    let read = read_journal_config(journal).map_err(|_| source("journal_config"))?;
    let config = read
        .config
        .ok_or_else(|| source("journal_config_missing"))?;
    let section = config
        .get("oura")
        .and_then(Value::as_object)
        .ok_or_else(|| source("oura_config_missing"))?;
    let client_id = section
        .get("client_id")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        .ok_or_else(|| source("client_id_missing"))?;
    let client_secret = app_secret(journal, section);
    Ok(OuraClient {
        client_id,
        client_secret,
    })
}

fn token_values(payload: &Value) -> Result<TokenValues, BodyIngestError> {
    let object = payload
        .as_object()
        .ok_or_else(|| source("authorization_response"))?;
    let string = |name| {
        object
            .get(name)
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
            .ok_or_else(|| source("authorization_response"))
    };
    let expires_at = object
        .get("expires_at")
        .and_then(Value::as_f64)
        .or_else(|| {
            object
                .get("expires_in")
                .and_then(Value::as_f64)
                .map(|seconds| jiff::Timestamp::now().as_second() as f64 + seconds)
        })
        .filter(|value| value.is_finite())
        .ok_or_else(|| source("authorization_response"))?;
    Ok(TokenValues {
        access_token: string("access_token")?,
        refresh_token: string("refresh_token")?,
        token_type: object
            .get("token_type")
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
            .unwrap_or("Bearer")
            .to_owned(),
        expires_at,
    })
}

fn persist_tokens(
    journal: &Path,
    tokens: TokenValues,
    app: Option<&OuraApp>,
) -> Result<(), BodyIngestError> {
    keep_connection(
        journal,
        json!({
            "access_token": tokens.access_token,
            "refresh_token": tokens.refresh_token,
            "expires_at": tokens.expires_at,
            "token_type": tokens.token_type,
        }),
        app.map(|app| (app.client_id.clone(), app.client_secret.clone())),
    )
}

/// Disconnect Oura from this journal: its sign-in, any held renewal, and the
/// owner's app go, so connecting again asks for the app. Imported data stays.
///
/// # Errors
///
/// The token lock can't be taken, or config or the sign-in can't be written.
pub fn disconnect_oura(journal: &Path) -> Result<(), BodyIngestError> {
    let journal = pin_journal_target(journal)?;
    let journal = journal.as_path();
    let _lock = hold_oura_lock(journal)?;
    forget_connection(journal)
}

fn authorization_url(client_id: &str, state: &str, challenge: &str, redirect_uri: &str) -> String {
    let values = BTreeMap::from([
        ("client_id", client_id.to_owned()),
        ("code_challenge", challenge.to_owned()),
        ("code_challenge_method", "S256".to_owned()),
        ("redirect_uri", redirect_uri.to_owned()),
        ("response_type", "code".to_owned()),
        ("scope", OAUTH_SCOPES.join(" ")),
        ("state", state.to_owned()),
    ]);
    let query = values
        .iter()
        .map(|(key, value)| format!("{}={}", percent_encode(key), percent_encode(value)))
        .collect::<Vec<_>>()
        .join("&");
    format!("{AUTH_URL}?{query}")
}

pub(crate) trait BrowserRunner {
    fn run(&mut self, invocation: &BrowserInvocation) -> Result<(), BodyIngestError>;
}

struct ProcessBrowserRunner;

impl BrowserRunner for ProcessBrowserRunner {
    fn run(&mut self, invocation: &BrowserInvocation) -> Result<(), BodyIngestError> {
        solstone_core_auth_flow::execute_browser_invocation(invocation)
            .map_err(|_| source("authorization_browser"))
    }
}

fn plan_browser_open(url: &str) -> Result<BrowserInvocation, BodyIngestError> {
    plan_browser(current_target_os(), url).map_err(|_| source("authorization_browser"))
}

fn open_browser(url: &str) -> Result<(), BodyIngestError> {
    open_browser_with(url, &mut ProcessBrowserRunner)
}

pub(crate) fn open_browser_with(
    url: &str,
    runner: &mut dyn BrowserRunner,
) -> Result<(), BodyIngestError> {
    runner.run(&plan_browser_open(url)?)
}

/// The journal this connect is bound to, resolved once so a retargeted link
/// can't move it partway through.
fn pin_journal_target(journal: &Path) -> Result<PathBuf, BodyIngestError> {
    if !journal.is_absolute() {
        return Err(BodyIngestError::gate("target_journal_not_absolute"));
    }
    journal
        .canonicalize()
        .map_err(|_| BodyIngestError::gate("target_journal_unreadable"))
}

const fn source(stage: &'static str) -> BodyIngestError {
    BodyIngestError::new(BodyIngestErrorKind::Source, stage)
}

#[cfg(test)]
mod tests {
    use std::env;
    use std::fs;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    use sha2::{Digest, Sha256};
    use solstone_core_auth_flow::{BrowserInvocation, BrowserStdio, base64_url_no_pad};

    use super::*;

    struct TempDir(PathBuf);

    impl TempDir {
        fn new() -> Self {
            let stamp = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("clock")
                .as_nanos();
            let path = env::temp_dir().join(format!("solstone-oura-connect-{stamp}"));
            fs::create_dir_all(path.join("config")).expect("config directory");
            Self(path)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    struct FakePlatform {
        expected_url: Option<String>,
        expected_state: Option<String>,
        exchange: Value,
        form: Option<BTreeMap<String, String>>,
    }

    impl ConnectPlatform for FakePlatform {
        fn authorization_code(
            &mut self,
            authorization_url: &str,
            expected_state: &str,
            _timeout: Duration,
        ) -> Result<String, BodyIngestError> {
            self.expected_url = Some(authorization_url.to_owned());
            self.expected_state = Some(expected_state.to_owned());
            Ok("synthetic-code".to_owned())
        }

        fn exchange(&mut self, form: &BTreeMap<String, String>) -> Result<Value, BodyIngestError> {
            self.form = Some(form.clone());
            Ok(self.exchange.clone())
        }
    }

    #[test]
    fn pkce_connect_uses_bound_state_and_persists_only_tokens() {
        let journal = TempDir::new();
        fs::write(
            journal.0.join("config/journal.json"),
            serde_json::to_vec(&json!({
                "identity": {"timezone": "UTC"},
                "oura": {
                    "client_id": "synthetic-client",
                    "client_secret": "synthetic-secret",
                    "preserved": {"key": true}
                }
            }))
            .expect("config"),
        )
        .expect("write config");
        let mut platform = FakePlatform {
            expected_url: None,
            expected_state: None,
            exchange: json!({
                "access_token": "synthetic-access",
                "refresh_token": "synthetic-refresh",
                "token_type": "Bearer",
                "expires_at": 4102444800.0
            }),
            form: None,
        };
        let report =
            connect_with_platform(&journal.0, &OuraConnectOptions::default(), &mut platform)
                .expect("connect");
        assert_eq!(report.scopes(), OAUTH_SCOPES);
        let url = platform.expected_url.expect("authorization URL");
        assert!(url.starts_with(AUTH_URL));
        assert!(url.contains("code_challenge_method=S256"));
        assert!(url.contains("redirect_uri=http%3A%2F%2Flocalhost%3A8765%2Fcallback"));
        let state = platform.expected_state.expect("state");
        assert!(url.contains(&format!("state={state}")));
        let form = platform.form.expect("token form");
        assert_eq!(form["code"], "synthetic-code");
        assert_eq!(form["client_secret"], "synthetic-secret");
        assert!(form["code_verifier"].len() >= 43);

        let config = saved_config(&journal);
        assert_eq!(config["oura"]["preserved"]["key"], true);
        assert_eq!(config["oura"]["client_id"], "synthetic-client");
        assert!(config["oura"].get("tokens").is_none(), "{config}");
        assert!(config["oura"].get("client_secret").is_none(), "{config}");
        let kept = crate::oura_http::settings(&journal.0).expect("the kept sign-in");
        assert_eq!(kept.access_token, "synthetic-access");
        assert_eq!(kept.refresh_token, "synthetic-refresh");
        assert_eq!(kept.client_secret.as_deref(), Some("synthetic-secret"));
        assert!(!url.contains("synthetic-secret"));
    }

    fn saved_config(journal: &TempDir) -> Value {
        serde_json::from_slice(&fs::read(journal.0.join("config/journal.json")).expect("config"))
            .expect("config JSON")
    }

    fn app_options() -> OuraConnectOptions {
        OuraConnectOptions {
            app: Some(OuraApp {
                client_id: "typed-client".to_owned(),
                client_secret: "typed-secret".to_owned(),
            }),
            ..OuraConnectOptions::default()
        }
    }

    fn platform_answering(exchange: Value) -> FakePlatform {
        FakePlatform {
            expected_url: None,
            expected_state: None,
            exchange,
            form: None,
        }
    }

    #[test]
    fn a_journal_without_an_app_asks_for_one_and_a_typed_app_is_kept_once_oura_says_yes() {
        let journal = TempDir::new();
        fs::write(journal.0.join("config/journal.json"), b"{}").expect("config");
        let mut platform = platform_answering(json!({}));
        let error =
            connect_with_platform(&journal.0, &OuraConnectOptions::default(), &mut platform)
                .unwrap_err();
        assert!(needs_oura_app(&error), "{error}");
        assert!(platform.expected_url.is_none(), "no browser before an app");

        let mut platform = platform_answering(json!({
            "access_token": "synthetic-access",
            "refresh_token": "synthetic-refresh",
            "expires_in": 3600
        }));
        connect_with_platform(&journal.0, &app_options(), &mut platform).expect("connect");
        assert!(
            platform
                .expected_url
                .expect("authorization URL")
                .contains("client_id=typed-client")
        );
        let form = platform.form.expect("token form");
        assert_eq!(form["client_id"], "typed-client");
        assert_eq!(form["client_secret"], "typed-secret");
        let config = saved_config(&journal);
        assert_eq!(config["oura"]["client_id"], "typed-client");
        assert!(config["oura"].get("client_secret").is_none(), "{config}");
        assert!(config["oura"].get("tokens").is_none(), "{config}");
        let kept = crate::oura_http::settings(&journal.0).expect("the kept sign-in");
        assert_eq!(kept.client_id, "typed-client");
        assert_eq!(kept.client_secret.as_deref(), Some("typed-secret"));
        assert_eq!(kept.access_token, "synthetic-access");
        assert!(!format!("{:?}", app_options()).contains("typed-secret"));
    }

    #[test]
    fn a_typed_app_oura_turns_down_leaves_nothing_saved() {
        let journal = TempDir::new();
        fs::write(journal.0.join("config/journal.json"), b"{}").expect("config");
        let mut platform = platform_answering(json!({"error": "invalid_client"}));
        connect_with_platform(&journal.0, &app_options(), &mut platform).unwrap_err();
        let config = saved_config(&journal);
        assert!(config.get("oura").is_none(), "{config}");
        assert!(!journal.0.join(crate::oura_http::SIGN_IN).exists());
    }

    #[test]
    fn connecting_clears_a_held_renewal() {
        let journal = TempDir::new();
        fs::create_dir_all(journal.0.join("config")).expect("config");
        fs::write(journal.0.join("config/journal.json"), b"{}").expect("config");
        fs::write(journal.0.join("config/oura-renewal.json"), b"{}").expect("old hold");
        fs::write(journal.0.join("config/oura-sign-in.json.renewal"), b"{}").expect("hold");
        persist_tokens(
            &journal.0,
            TokenValues {
                access_token: "a".to_owned(),
                refresh_token: "r".to_owned(),
                token_type: "Bearer".to_owned(),
                expires_at: 1.0,
            },
            None,
        )
        .expect("tokens");
        assert!(!journal.0.join("config/oura-renewal.json").exists());
        assert!(!journal.0.join("config/oura-sign-in.json.renewal").exists());
    }

    #[test]
    fn disconnecting_forgets_the_sign_in_and_connecting_again_asks_for_the_app() {
        let journal = TempDir::new();
        fs::write(
            journal.0.join("config/journal.json"),
            serde_json::to_vec(&json!({"oura": {"preserved": true}})).expect("config"),
        )
        .expect("write config");
        let mut platform = platform_answering(json!({
            "access_token": "synthetic-access",
            "refresh_token": "synthetic-refresh",
            "expires_in": 3600
        }));
        connect_with_platform(&journal.0, &app_options(), &mut platform).expect("connect");
        fs::write(journal.0.join("config/oura-sign-in.json.renewal"), b"{}").expect("hold");
        assert!(journal.0.join(crate::oura_http::SIGN_IN).exists());

        disconnect_oura(&journal.0).expect("disconnect");
        assert!(!journal.0.join(crate::oura_http::SIGN_IN).exists());
        assert!(!journal.0.join("config/oura-sign-in.json.renewal").exists());
        let config = saved_config(&journal);
        assert_eq!(config["oura"], json!({"preserved": true}));
        assert!(crate::oura_http::settings(&journal.0).is_err());
        let error = connect_with_platform(
            &journal.0,
            &OuraConnectOptions::default(),
            &mut platform_answering(json!({})),
        )
        .unwrap_err();
        assert!(needs_oura_app(&error), "{error}");
    }

    #[test]
    fn disconnecting_a_journal_connected_before_the_sign_in_store_clears_config_too() {
        let journal = TempDir::new();
        fs::write(
            journal.0.join("config/journal.json"),
            serde_json::to_vec(&json!({"oura": {
                "client_id": "synthetic-client",
                "client_secret": "synthetic-secret",
                "tokens": {"access_token": "a", "refresh_token": "r"}
            }}))
            .expect("config"),
        )
        .expect("write config");
        disconnect_oura(&journal.0).expect("disconnect");
        assert_eq!(saved_config(&journal)["oura"], json!({}));
        assert!(!journal.0.join(crate::oura_http::SIGN_IN).exists());
    }

    #[test]
    fn brokered_return_requires_the_registered_address_and_current_state() {
        let journal = TempDir::new();
        let attempt =
            OuraAuthorization::begin(&journal.0, app_options().app, CALLBACK_URL).expect("begin");
        let state = attempt.expected_state();
        assert!(
            attempt
                .callback_code(&format!(
                    "https://example.test/callback?state={state}&code=a"
                ))
                .is_none()
        );
        assert!(
            attempt
                .callback_code(&format!("{CALLBACK_URL}?state=wrong&code=a"))
                .is_none()
        );
        assert!(
            attempt
                .callback_code(&format!("{CALLBACK_URL}?code=a&code=b&state={state}"))
                .is_none()
        );
        assert!(
            attempt
                .callback_code(&format!("{CALLBACK_URL}?state={state}&error=access_denied"))
                .unwrap()
                .is_err()
        );
        assert_eq!(
            attempt
                .callback_code(&format!("{CALLBACK_URL}?code=hello%2Bworld&state={state}"))
                .unwrap()
                .unwrap(),
            "hello+world"
        );
    }

    #[test]
    fn mobile_attempt_pins_the_registered_return_through_exchange() {
        let journal = TempDir::new();
        fs::write(journal.0.join("config/journal.json"), b"{}").unwrap();
        assert!(
            OuraAuthorization::begin(&journal.0, app_options().app, "app.solstone:/callback")
                .is_err()
        );
        let attempt =
            OuraAuthorization::begin(&journal.0, app_options().app, MOBILE_CALLBACK_URL).unwrap();
        assert!(
            attempt
                .authorize_url()
                .contains(&percent_encode(MOBILE_CALLBACK_URL))
        );
        let query = format!("?state={}&code=sample", attempt.expected_state());
        assert!(
            attempt
                .callback_code(&format!("{CALLBACK_URL}{query}"))
                .is_none()
        );
        let code = attempt
            .callback_code(&format!("{MOBILE_CALLBACK_URL}{query}"))
            .unwrap()
            .unwrap();
        attempt
            .exchange(code, |form| {
                assert_eq!(form["redirect_uri"], MOBILE_CALLBACK_URL);
                Ok(json!({"access_token":"sample","refresh_token":"refresh","expires_in":3600}))
            })
            .unwrap();
    }

    #[test]
    fn a_failed_replacement_preserves_the_original_journal_connection() {
        let journal = TempDir::new();
        fs::write(journal.0.join("config/journal.json"), b"{}").unwrap();
        for accepted in [true, false] {
            let attempt =
                OuraAuthorization::begin(&journal.0, app_options().app, CALLBACK_URL).unwrap();
            let callback = format!(
                "{CALLBACK_URL}?state={}&code=sample",
                attempt.expected_state()
            );
            let code = attempt.callback_code(&callback).unwrap().unwrap();
            let result = attempt.exchange(code, |form| {
                assert_eq!(form["redirect_uri"], CALLBACK_URL);
                if !accepted {
                    return Err(source("authorization_exchange"));
                }
                Ok(json!({"access_token":"first","refresh_token":"refresh","expires_in":3600}))
            });
            assert_eq!(result.is_ok(), accepted);
        }
        assert_eq!(
            crate::oura_http::connection_status(&journal.0).unwrap(),
            (true, true)
        );
        assert_eq!(
            crate::oura_http::settings(&journal.0).unwrap().access_token,
            "first"
        );
    }

    #[test]
    fn base64_url_encoding_pins_pkce_boundaries() {
        assert_eq!(base64_url_no_pad(b""), "");
        assert_eq!(base64_url_no_pad(b"f"), "Zg");
        assert_eq!(base64_url_no_pad(b"fo"), "Zm8");
        assert_eq!(base64_url_no_pad(b"foo"), "Zm9v");
        assert_eq!(
            base64_url_no_pad(&Sha256::digest(b"synthetic-verifier")),
            "SwisrY-odM5E0NhbqyXlh9EaF96vyb-VtU1Zb4xw37I"
        );
    }

    #[derive(Default)]
    struct RecordingRunner {
        invocations: std::cell::RefCell<Vec<BrowserInvocation>>,
    }

    impl BrowserRunner for RecordingRunner {
        fn run(&mut self, invocation: &BrowserInvocation) -> Result<(), BodyIngestError> {
            self.invocations.borrow_mut().push(invocation.clone());
            Ok(())
        }
    }

    struct DistinctResultRunner {
        invocations: std::cell::RefCell<Vec<BrowserInvocation>>,
    }

    impl BrowserRunner for DistinctResultRunner {
        fn run(&mut self, invocation: &BrowserInvocation) -> Result<(), BodyIngestError> {
            self.invocations.borrow_mut().push(invocation.clone());
            if invocation.args.iter().any(|arg| arg.ends_with("/fail")) {
                Err(source("authorization_browser"))
            } else {
                Ok(())
            }
        }
    }

    #[cfg(target_os = "macos")]
    fn expected_browser_program() -> &'static str {
        "open"
    }

    #[cfg(target_os = "linux")]
    fn expected_browser_program() -> &'static str {
        "xdg-open"
    }

    #[cfg(target_os = "windows")]
    fn expected_browser_program() -> &'static str {
        "rundll32"
    }

    #[cfg(target_os = "windows")]
    fn expected_browser_args(url: &str) -> Vec<String> {
        vec!["url.dll,FileProtocolHandler".to_owned(), url.to_owned()]
    }

    #[cfg(any(target_os = "macos", target_os = "linux"))]
    fn expected_browser_args(url: &str) -> Vec<String> {
        vec![url.to_owned()]
    }

    #[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
    #[test]
    fn planned_browser_invocation_records_program_args_cwd_env_and_null_stdio() {
        let mut runner = RecordingRunner::default();
        open_browser_with("https://example.test/one", &mut runner).expect("plan");
        let recorded = runner.invocations.into_inner();
        assert_eq!(recorded.len(), 1);
        let invocation = &recorded[0];
        assert_eq!(
            invocation.program,
            PathBuf::from(expected_browser_program())
        );
        assert_eq!(
            invocation.args,
            expected_browser_args("https://example.test/one")
        );
        assert_eq!(invocation.cwd, None);
        assert!(invocation.env.is_empty());
        assert_eq!(invocation.stdin, BrowserStdio::Null);
        assert_eq!(invocation.stdout, BrowserStdio::Null);
        assert_eq!(invocation.stderr, BrowserStdio::Null);
    }

    #[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
    #[test]
    fn planned_browser_invocations_differ_by_url() {
        let mut runner = RecordingRunner::default();
        open_browser_with("https://example.test/one", &mut runner).expect("first");
        open_browser_with("https://example.test/two", &mut runner).expect("second");
        let recorded = runner.invocations.into_inner();
        assert_eq!(recorded.len(), 2);
        assert_ne!(recorded[0].args, recorded[1].args);
    }

    #[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
    #[test]
    fn browser_runner_maps_distinct_invocations_to_distinct_results() {
        let mut runner = DistinctResultRunner {
            invocations: std::cell::RefCell::new(Vec::new()),
        };
        assert_eq!(
            open_browser_with("https://example.test/ok", &mut runner),
            Ok(())
        );
        assert_eq!(
            open_browser_with("https://example.test/fail", &mut runner),
            Err(BodyIngestError::new(
                BodyIngestErrorKind::Source,
                "authorization_browser"
            ))
        );
        let recorded = runner.invocations.into_inner();
        assert_ne!(recorded[0].args, recorded[1].args);
    }
}

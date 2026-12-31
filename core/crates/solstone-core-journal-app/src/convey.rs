// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The journal's own loopback routes, the same ones its browser pages and the
//! Mac app call: the journal's name, its identity and mark, setup state and actions,
//! devices and pairing, whether the journal is open to the
//! network, and the running version. Loopback callers need no credential; nothing here
//! leaves this PC.

use std::time::Duration;

use serde_json::Value;
use ureq::Agent;

use crate::setup_flow::{ActionErrorPayload, SetupAction, action_body};

pub const DEFAULT_PORT: u16 = 5015;

/// How long a quick read may take before the window treats the journal as not
/// answering.
const ANSWER_BOUND: Duration = Duration::from_secs(5);

/// Setup's reads and actions run the journal's checks of this PC. On a small
/// PC that is still starting the journal's services for the first time they
/// can take several seconds, and a slow answer is not a stopped setup.
const SETUP_ANSWER_BOUND: Duration = Duration::from_secs(30);

/// The bound for one route: setup's own routes may answer slowly.
fn answer_bound(path: &str) -> Duration {
    if path.starts_with("/init/") {
        SETUP_ANSWER_BOUND
    } else if path == "/app/network/unpair" {
        // Prior writes can take ten seconds to drain after removal commits.
        Duration::from_secs(20)
    } else {
        ANSWER_BOUND
    }
}

/// Whether the journal on this computer's port is this account's own: it
/// answers on the private pipe that only this account can open, and it names
/// the journal this installation is set up for. Port 5015 alone proves nothing,
/// since another account's journal, or anything else, can hold it.
#[cfg(windows)]
pub fn is_own_journal(journal: &str) -> bool {
    own_port(std::path::Path::new(journal)).is_some()
}

#[cfg(windows)]
pub fn active_port() -> Option<u16> {
    crate::status::bound_port(
        solstone_core_local_endpoint::socket_path(),
        || {
            let selected = solstone_core_journal::resolve_current_journal().ok()?.path;
            if !crate::journal::is_bound(&selected) {
                return None;
            }
            own_port(&selected)
        },
        || crate::journal::status().ok()?.port,
    )
}

#[cfg(windows)]
fn own_port(journal: &std::path::Path) -> Option<u16> {
    let record = own_runtime()?;
    (journal.canonicalize().ok()? == record.journal_root.canonicalize().ok()?)
        .then_some(record.tcp_port)
}

#[cfg(windows)]
fn own_runtime() -> Option<solstone_core_local_endpoint::RuntimeRecord> {
    use solstone_core_local_endpoint as endpoint;
    let pipe = endpoint::socket_path().ok().flatten()?;
    let response =
        endpoint::pipe_request(&pipe, "GET", endpoint::RUNTIME_ROUTE, None, ANSWER_BOUND).ok()?;
    if response.status != 200 {
        return None;
    }
    serde_json::from_slice(&response.body).ok()
}

#[cfg(not(windows))]
pub fn is_own_journal(_journal: &str) -> bool {
    true
}

/// A one-time link to a page of this account's journal, minted over its private
/// pipe. A link opens the page even if the account check on the port says no.
#[cfg(windows)]
pub fn mint_link(path: &str, port: u16) -> Result<Option<String>, String> {
    use solstone_core_local_endpoint as endpoint;
    let Some(pipe) = endpoint::socket_path().map_err(|e| e.to_string())? else {
        // Only an explicit socket opt-out uses a plain, scheduler-bound URL.
        return Ok(None);
    };
    let locale = crate::i18n::non_english_locale_for(crate::i18n::locale());
    let request = serde_json::json!({ "path": path }).to_string();
    let header_pair = mint_link_header(locale);
    let headers = header_pair.as_slice();
    let response = endpoint::pipe_request_with_headers(
        &pipe,
        "POST",
        "/_solstone/browser-link",
        headers,
        Some(request.as_bytes()),
        ANSWER_BOUND,
    )
    .map_err(|e| e.to_string())?;
    minted_url(response.status, &response.body, port).map(Some)
}

#[cfg(any(windows, test))]
fn minted_url(status: u16, bytes: &[u8], port: u16) -> Result<String, String> {
    // Never quote a response body or parse error: either can carry the token.
    if status != 200 {
        return Err(format!("POST /_solstone/browser-link: HTTP {status}"));
    }
    let body: Value = serde_json::from_slice(bytes).unwrap_or_default();
    let url = body["url"].as_str().unwrap_or_default();
    let prefix = format!("http://localhost:{port}/?auth=");
    if !url.strip_prefix(&prefix).is_some_and(is_nonce) {
        return Err(crate::i18n::text("error.journal.unexpected"));
    }
    Ok(url.to_owned())
}

/// What the journal says about a link `mint_link` returned. The link goes back
/// over the same private pipe and is never written anywhere.
#[cfg(windows)]
pub fn link_state(link: &str) -> crate::page_watch::LinkState {
    use crate::page_watch::LinkState;
    use solstone_core_local_endpoint as endpoint;
    let Some(pipe) = endpoint::socket_path().ok().flatten() else {
        return LinkState::NoAnswer;
    };
    let request = serde_json::json!({ "url": link }).to_string();
    match endpoint::pipe_request(
        &pipe,
        "POST",
        "/_solstone/browser-link/state",
        Some(request.as_bytes()),
        ANSWER_BOUND,
    ) {
        Ok(response) => read_link_state(response.status, &response.body),
        Err(_) => LinkState::NoAnswer,
    }
}

#[cfg(any(windows, test))]
fn read_link_state(status: u16, body: &[u8]) -> crate::page_watch::LinkState {
    use crate::page_watch::LinkState;
    let body: Value = serde_json::from_slice(body).unwrap_or(Value::Null);
    match (status, body["asked"].as_bool(), body["expired"].as_bool()) {
        (200, Some(true), _) => LinkState::Asked,
        (200, Some(false), Some(true)) => LinkState::Unused,
        (200, Some(false), Some(false)) => LinkState::Waiting,
        _ => LinkState::Unknown,
    }
}

#[cfg(any(windows, test))]
fn mint_link_header(locale: Option<&str>) -> Option<(&'static str, &str)> {
    locale
        .and_then(crate::i18n::non_english_locale_for)
        .map(|tag| ("X-Solstone-Locale", tag))
}

pub struct Convey {
    base: String,
    request_base: String,
    agent: Agent,
    #[cfg(windows)]
    init_error: Option<String>,
}

/// A journal answer that wasn't a success. The page reads `reason_code` to
/// offer the way forward the journal's own pages offer.
#[derive(Debug, Eq, PartialEq)]
pub struct Refusal {
    pub status: Option<u16>,
    pub reason_code: Option<String>,
    pub message: String,
}

impl From<String> for Refusal {
    fn from(message: String) -> Self {
        Self {
            status: None,
            reason_code: None,
            message,
        }
    }
}

/// What `GET /init` says about the first run.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InitProbe {
    Complete,
    Incomplete,
}

impl Convey {
    pub fn new(port: Option<u16>) -> Self {
        let locale = crate::i18n::locale();
        #[cfg(windows)]
        {
            Self::from_socket_result(port, locale, solstone_core_local_endpoint::socket_path())
        }
        #[cfg(not(windows))]
        {
            Self::with_tcp_locale(port, locale)
        }
    }

    #[cfg(windows)]
    fn from_socket_result(
        port: Option<u16>,
        locale: &'static str,
        socket: std::io::Result<Option<std::path::PathBuf>>,
    ) -> Self {
        match socket {
            Ok(Some(pipe)) => Self::with_pipe_and_locale(port, pipe, locale),
            Ok(None) => {
                // Explicit SOLSTONE_JOURNAL_SOCKET="" opt-out: keep loopback TCP
                // and verify own_runtime() before sending a translated locale.
                let locale = if locale != "en-US"
                    && own_runtime()
                        .is_none_or(|record| record.tcp_port != port.unwrap_or(DEFAULT_PORT))
                {
                    "en-US"
                } else {
                    locale
                };
                Self::with_tcp_locale(port, locale)
            }
            Err(error) => {
                // Fail closed on owner_sid() / socket-path errors; never silently
                // downgrade to unverified loopback TCP.
                log::warn!("resolving local journal transport failed: {error}");
                let mut client = Self::with_tcp_locale(port, "en-US");
                client.init_error = Some(crate::i18n::text("error.journal.offline"));
                client
            }
        }
    }

    #[cfg(windows)]
    fn with_pipe_and_locale(
        port: Option<u16>,
        pipe: std::path::PathBuf,
        locale: &'static str,
    ) -> Self {
        let mut config = Agent::config_builder().proxy(None);
        if locale != "en-US" {
            config = config.middleware(
                move |mut request: ureq::http::Request<ureq::SendBody>,
                      next: ureq::middleware::MiddlewareNext| {
                    request.headers_mut().insert(
                        "x-solstone-locale",
                        ureq::http::HeaderValue::from_static(locale),
                    );
                    next.handle(request)
                },
            );
        }
        let config = config
            .timeout_global(Some(ANSWER_BOUND))
            .http_status_as_error(false)
            .max_redirects(0)
            .max_redirects_will_error(false)
            .build();
        let agent = Agent::with_parts(
            config,
            solstone_core_local_endpoint::transport::NamedPipeConnector(pipe),
            ureq::unversioned::resolver::DefaultResolver::default(),
        );
        Self {
            base: format!("http://127.0.0.1:{}", port.unwrap_or(DEFAULT_PORT)),
            request_base: "http://localhost".to_owned(),
            agent,
            init_error: None,
        }
    }

    fn with_tcp_locale(port: Option<u16>, locale: &'static str) -> Self {
        let mut config = Agent::config_builder();
        if locale != "en-US" {
            // A translated request belongs on the private loopback connection,
            // including when this account has an HTTP proxy configured.
            config = config.proxy(None).middleware(
                move |mut request: ureq::http::Request<ureq::SendBody>,
                      next: ureq::middleware::MiddlewareNext| {
                    request.headers_mut().insert(
                        "x-solstone-locale",
                        ureq::http::HeaderValue::from_static(locale),
                    );
                    next.handle(request)
                },
            );
        }
        let agent: Agent = config
            .timeout_global(Some(ANSWER_BOUND))
            .http_status_as_error(false)
            .max_redirects(0)
            .max_redirects_will_error(false)
            .build()
            .into();
        let base = format!("http://127.0.0.1:{}", port.unwrap_or(DEFAULT_PORT));
        Self {
            request_base: base.clone(),
            base,
            agent,
            #[cfg(windows)]
            init_error: None,
        }
    }

    fn check_ready(&self) -> Result<(), String> {
        #[cfg(windows)]
        if let Some(ref error) = self.init_error {
            return Err(error.clone());
        }
        Ok(())
    }

    pub fn base(&self) -> &str {
        &self.base
    }

    fn json(
        &self,
        response: Result<ureq::http::Response<ureq::Body>, ureq::Error>,
    ) -> Result<Value, Refusal> {
        let mut response = response.map_err(|error| {
            log::warn!("journal request failed: {error}");
            crate::i18n::text("error.journal.offline")
        })?;
        let status = response.status().as_u16();
        let text = response.body_mut().read_to_string().map_err(|error| {
            log::warn!("reading journal response body failed: {error}");
            crate::i18n::text("error.journal.unexpected")
        })?;
        let value: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
        if (200..300).contains(&status) {
            return Ok(value);
        }
        Err(refusal(status, &value))
    }

    pub fn get(&self, path: &str) -> Result<Value, Refusal> {
        self.check_ready()?;
        self.json(
            self.agent
                .get(format!("{}{path}", self.request_base))
                .config()
                .timeout_global(Some(answer_bound(path)))
                .build()
                .header("Accept", "application/json")
                .call(),
        )
    }

    pub fn post(&self, path: &str, body: Option<&Value>) -> Result<Value, Refusal> {
        self.check_ready()?;
        let request = self
            .agent
            .post(format!("{}{path}", self.request_base))
            .config()
            .timeout_global(Some(answer_bound(path)))
            .build()
            .header("Accept", "application/json");
        self.json(match body {
            Some(body) => request
                .header("Content-Type", "application/json")
                .send(body.to_string()),
            None => request.send_empty(),
        })
    }

    pub fn put(&self, path: &str, body: &Value) -> Result<Value, Refusal> {
        self.check_ready()?;
        self.json(
            self.agent
                .put(format!("{}{path}", self.request_base))
                .config()
                .timeout_global(Some(answer_bound(path)))
                .build()
                .header("Accept", "application/json")
                .header("Content-Type", "application/json")
                .send(body.to_string()),
        )
    }

    /// The journal's setup state, as the setup window reads it.
    pub fn setup_state(&self) -> Result<Value, String> {
        self.get("/init/api/state")
            .map_err(|refusal| refusal.message)
    }

    /// Apply one setup action; the journal answers with its setup state.
    pub fn setup_action(&self, action: &SetupAction) -> Result<Value, ActionErrorPayload> {
        self.post("/init/api/action", Some(&action_body(action)))
            .map_err(|refusal| ActionErrorPayload {
                reason_code: refusal.reason_code,
                message: refusal.message,
                is_transport: refusal.status.is_none(),
            })
    }

    /// Whether a pairing link has been used, by the nonce pair-start returned.
    pub fn pairing_status(&self, nonce: &str) -> Result<Value, Refusal> {
        if !is_nonce(nonce) {
            return Err(Refusal::from(crate::i18n::text("error.pairing.link")));
        }
        self.get(&format!("/app/network/api/pair/nonce-status?nonce={nonce}"))
    }

    /// Whether the journal answers, and its version when it says. A journal
    /// still in its first run answers every page with that first run, so an
    /// answer of any kind counts; only a finished journal states its version.
    pub fn answer(&self) -> (bool, Option<String>) {
        if self.check_ready().is_err() {
            return (false, None);
        }
        let Ok(mut response) = self
            .agent
            .get(format!("{}/api/system/status", self.request_base))
            .header("Accept", "application/json")
            .call()
        else {
            return (false, None);
        };
        let version = response
            .body_mut()
            .read_to_string()
            .ok()
            .and_then(|text| serde_json::from_str::<Value>(&text).ok())
            .and_then(|status| {
                status
                    .pointer("/version/current")
                    .and_then(Value::as_str)
                    .map(str::to_owned)
            });
        (true, version)
    }
    /// `/init` redirects once the first run is finished, as the Mac app reads it.
    pub fn init_probe(&self) -> Result<InitProbe, String> {
        self.check_ready()?;
        let response = self
            .agent
            .get(format!("{}/init", self.request_base))
            .header("Accept", "text/html")
            .call()
            .map_err(|error| {
                log::warn!("journal /init probe transport failed: {error}");
                crate::i18n::text("error.journal.offline")
            })?;
        match response.status().as_u16() {
            300..=399 => Ok(InitProbe::Complete),
            200 => Ok(InitProbe::Incomplete),
            status => {
                log::warn!("journal /init probe returned unexpected HTTP status {status}");
                Err(crate::i18n::text("error.journal.unexpected"))
            }
        }
    }
}

/// The journal names a refusal for the owner in `error` (or legacy `detail`),
/// and its kind in `reason_code`.
fn refusal(status: u16, value: &Value) -> Refusal {
    let message = ["error", "detail", "message"]
        .iter()
        .find_map(|key| {
            value
                .get(key)
                .and_then(Value::as_str)
                .filter(|text| !text.trim().is_empty())
        })
        .map_or_else(
            || {
                log::warn!("journal refusal returned HTTP status {status} without message");
                crate::i18n::text("error.journal.unexpected")
            },
            str::to_owned,
        );
    Refusal {
        status: Some(status),
        reason_code: value
            .get("reason_code")
            .and_then(Value::as_str)
            .map(str::to_owned),
        message,
    }
}

/// A pair-start nonce goes into a query string as it is, so it may only be
/// the characters the journal mints.
fn is_nonce(nonce: &str) -> bool {
    !nonce.is_empty()
        && nonce.len() <= 128
        && nonce
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{is_nonce, mint_link_header, refusal};

    #[test]
    fn unpair_waits_past_the_writer_drain_limit() {
        assert_eq!(super::answer_bound("/app/network/unpair").as_secs(), 20);
        assert_eq!(super::answer_bound("/app/network/devices").as_secs(), 5);
    }

    #[test]
    fn a_failed_mint_never_yields_a_plain_link_or_echoes_a_token() {
        let reply = br#"{"url":"http://localhost:5016/?auth=synthetic-secret"}"#;
        let url = super::minted_url(200, reply, 5016).unwrap();
        assert!(url.ends_with("synthetic-secret"));
        for result in [
            super::minted_url(503, reply, 5016),
            super::minted_url(200, reply, 5015),
            super::minted_url(200, b"synthetic-secret", 5016),
        ] {
            assert!(!result.unwrap_err().contains("synthetic-secret"));
        }
    }

    #[test]
    fn only_a_clear_answer_says_anything_about_a_link() {
        use crate::page_watch::LinkState;
        for (status, body, expected) in [
            (200, r#"{"asked":true,"expired":false}"#, LinkState::Asked),
            (200, r#"{"asked":true,"expired":true}"#, LinkState::Asked),
            (200, r#"{"asked":false,"expired":true}"#, LinkState::Unused),
            (
                200,
                r#"{"asked":false,"expired":false}"#,
                LinkState::Waiting,
            ),
            // A journal that doesn't know the link, or is older than the question.
            (404, r#"{"asked":false,"expired":true}"#, LinkState::Unknown),
            (404, "", LinkState::Unknown),
            (200, "<!doctype html>", LinkState::Unknown),
            (200, r#"{"asked":false}"#, LinkState::Unknown),
        ] {
            let read = super::read_link_state(status, body.as_bytes());
            assert_eq!(read, expected, "{status} {body}");
        }
    }

    #[test]
    fn a_refusal_keeps_its_reason_code_for_the_page() {
        let closed = refusal(
            409,
            &json!({"reason_code": "local_network_closed", "detail": "closed"}),
        );
        assert_eq!(closed.status, Some(409));
        assert_eq!(closed.reason_code.as_deref(), Some("local_network_closed"));
        assert_eq!(closed.message, "closed");
        let paused = refusal(
            403,
            &json!({"reason_code": "paused", "error": "owner-safe message", "detail": ""}),
        );
        assert_eq!(paused.message, "owner-safe message");
        let preferred = refusal(
            409,
            &json!({"reason_code": "busy", "error": "owner message", "detail": "diagnostic detail"}),
        );
        assert_eq!(preferred.message, "owner message");
        let fallback = refusal(502, &json!(null));
        assert_eq!(fallback.status, Some(502));
        assert_eq!(
            fallback.message,
            crate::i18n::text("error.journal.unexpected")
        );
        assert!(!fallback.message.contains("502"));
    }

    #[test]
    fn only_a_minted_nonce_reaches_the_query_string() {
        assert!(is_nonce("0123abcdEF-_"));
        assert!(!is_nonce(""));
        assert!(!is_nonce("a&nonce=b"));
        assert!(!is_nonce("a b"));
        assert!(!is_nonce(&"a".repeat(129)));
    }

    #[cfg(all(test, feature = "full-tests"))]
    mod full_tests {
        use std::io::{BufRead, BufReader, Read, Write};
        use std::net::{TcpListener, TcpStream};
        use std::path::PathBuf;
        use std::sync::{Arc, Mutex};
        use std::time::{Duration, Instant};

        use serde_json::{Value, json};

        use super::super::Convey;
        use crate::setup_flow::{Effect, Event, Phase, Session, SetupAction, Step, reduce, view};

        #[test]
        fn journal_http_requests_carry_only_their_clients_language() {
            let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
            let port = listener.local_addr().unwrap().port();
            let server = std::thread::spawn(move || {
                for expected in [Some("en-XA"), None] {
                    for (method, path) in [
                        ("GET", "/init/api/state"),
                        ("POST", "/init/api/action"),
                        ("PUT", "/app/settings/api/config"),
                        ("GET", "/api/system/status"),
                        ("GET", "/init"),
                    ] {
                        let (mut stream, _) = listener.accept().unwrap();
                        let mut reader = BufReader::new(&stream);
                        let mut line = String::new();
                        reader.read_line(&mut line).unwrap();
                        assert_eq!(line, format!("{method} {path} HTTP/1.1\r\n"));
                        let mut tags = Vec::new();
                        let mut length = 0;
                        loop {
                            line.clear();
                            assert_ne!(reader.read_line(&mut line).unwrap(), 0);
                            if line == "\r\n" {
                                break;
                            }
                            let (name, value) = line.split_once(':').unwrap();
                            if name.eq_ignore_ascii_case("x-solstone-locale") {
                                tags.push(value.trim().to_owned());
                            } else if name.eq_ignore_ascii_case("content-length") {
                                length = value.trim().parse().unwrap();
                            }
                        }
                        assert_eq!(tags, expected.into_iter().collect::<Vec<_>>());
                        std::io::Read::read_exact(&mut reader, &mut vec![0; length]).unwrap();
                        stream
                        .write_all(
                            b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{}",
                        )
                        .unwrap();
                    }
                }
            });
            for tag in ["en-XA", "en-US"] {
                let client = Convey::with_tcp_locale(Some(port), tag);
                client.setup_state().unwrap();
                client.post("/init/api/action", Some(&json!({}))).unwrap();
                client.put("/app/settings/api/config", &json!({})).unwrap();
                assert!(client.answer().0);
                client.init_probe().unwrap();
            }
            server.join().unwrap();
        }

        #[cfg(windows)]
        #[test]
        fn windows_pipe_routes_all_verbs_keeps_tcp_base_and_fails_closed() {
            use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

            use solstone_core_local_endpoint::BlockingPipeServer;

            use super::super::InitProbe;

            static PIPE_SEQ: AtomicU64 = AtomicU64::new(0);
            let pipe = PathBuf::from(format!(
                r"\\.\pipe\solstone-journal-app-test-{}-{}",
                std::process::id(),
                PIPE_SEQ.fetch_add(1, Ordering::Relaxed)
            ));
            let mut server = BlockingPipeServer::bind(&pipe).unwrap();
            let server_thread = std::thread::spawn(move || {
                for (expected_locale, init_status) in [(Some("en-XA"), 200u16), (None, 302u16)] {
                    for (method, path) in [
                        ("GET", "/init/api/state"),
                        ("POST", "/init/api/action"),
                        ("PUT", "/app/settings/api/config"),
                        ("GET", "/api/system/status"),
                        ("GET", "/init"),
                    ] {
                        let mut stream = server.accept().unwrap();
                        let mut reader = BufReader::new(stream.try_clone().unwrap());
                        let mut line = String::new();
                        reader.read_line(&mut line).unwrap();
                        assert_eq!(line, format!("{method} {path} HTTP/1.1\r\n"));
                        let mut tags = Vec::new();
                        let mut length = 0usize;
                        loop {
                            line.clear();
                            assert_ne!(reader.read_line(&mut line).unwrap(), 0);
                            if line == "\r\n" {
                                break;
                            }
                            let (name, value) = line.split_once(':').unwrap();
                            if name.eq_ignore_ascii_case("x-solstone-locale") {
                                tags.push(value.trim().to_owned());
                            } else if name.eq_ignore_ascii_case("content-length") {
                                length = value.trim().parse().unwrap();
                            }
                        }
                        assert_eq!(tags, expected_locale.into_iter().collect::<Vec<_>>());
                        reader.read_exact(&mut vec![0; length]).unwrap();
                        if path == "/init" {
                            let body = if init_status == 200 {
                                "<html>init</html>"
                            } else {
                                ""
                            };
                            let loc = if init_status == 302 {
                                "Location: /app/\r\n"
                            } else {
                                ""
                            };
                            write!(
                                stream,
                                "HTTP/1.1 {init_status} X\r\n{loc}Content-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                                body.len()
                            )
                            .unwrap();
                        } else if path == "/api/system/status" {
                            let body = r#"{"version":{"current":"2.0.100"}}"#;
                            write!(
                                stream,
                                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                                body.len()
                            )
                            .unwrap();
                        } else {
                            stream
                                .write_all(
                                    b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{}",
                                )
                                .unwrap();
                        }
                        BlockingPipeServer::flush_file(&stream);
                    }
                }
            });

            for (tag, expected_probe) in [
                ("en-XA", InitProbe::Incomplete),
                ("en-US", InitProbe::Complete),
            ] {
                let client = Convey::with_pipe_and_locale(Some(5099), pipe.clone(), tag);
                assert_eq!(client.base(), "http://127.0.0.1:5099");
                client.setup_state().unwrap();
                client.post("/init/api/action", Some(&json!({}))).unwrap();
                client.put("/app/settings/api/config", &json!({})).unwrap();
                assert_eq!(client.answer(), (true, Some("2.0.100".to_owned())));
                assert_eq!(client.init_probe().unwrap(), expected_probe);
            }
            server_thread.join().unwrap();

            // Neither an absent pipe nor Err(_) from socket_path() may fall back to TCP.
            let tcp_listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
            let tcp_port = tcp_listener.local_addr().unwrap().port();
            tcp_listener.set_nonblocking(true).unwrap();
            let tcp_hit = Arc::new(AtomicBool::new(false));
            let absent = PathBuf::from(format!("{}-absent", pipe.display()));
            let absent_client =
                Convey::from_socket_result(Some(tcp_port), "en-US", Ok(Some(absent)));
            assert!(absent_client.get("/api/system/status").is_err());
            let err_client = Convey::from_socket_result(
                Some(tcp_port),
                "en-US",
                Err(std::io::Error::other("owner sid unavailable")),
            );
            assert!(err_client.get("/api/system/status").is_err());
            assert_eq!(err_client.answer(), (false, None));
            assert!(err_client.init_probe().is_err());
            if tcp_listener.accept().is_ok() {
                tcp_hit.store(true, Ordering::SeqCst);
            }
            assert!(!tcp_hit.load(Ordering::SeqCst));
        }

        /// Longer than a quick read is allowed, as the journal answered setup
        /// on a two-core PC while its services were first starting.
        const SLOW: Duration = Duration::from_secs(6);

        fn download() -> Value {
            json!({"state": "idle", "attempt_id": null, "bytes_done": 0,
                   "bytes_total": null, "error": null})
        }

        /// A first-run journal that answers its setup routes, slowly for the
        /// reads that run its checks of this PC.
        struct SlowJournal {
            mark: &'static str,
            choice: Option<String>,
            done: bool,
            first_read: bool,
        }

        impl SlowJournal {
            fn state(&self) -> Value {
                let proposed = self.mark != "unavailable";
                let mut remaining = Vec::new();
                if self.mark != "locked" {
                    remaining.push("mark");
                }
                if self.choice.is_none() {
                    remaining.push("thinking");
                }
                if self.done {
                    remaining.clear();
                }
                json!({
                    "schema": "solstone.setup-state.v1",
                    "journal_ready": true,
                    "mark": {
                        "state": self.mark,
                        "proposal_id": if proposed { json!("first") } else { Value::Null },
                        "render": if proposed { json!({
                            "icon1": {"svg": "<path d=\"M0 0h10v10H0z\"/>", "rot": 0,
                                      "color": {"name": "blue", "hex": "#0000ff"}},
                            "icon2": {"svg": "<circle cx=\"5\" cy=\"5\" r=\"5\"/>", "rot": 45,
                                      "color": {"name": "red", "hex": "#ff0000"}},
                            "words": ["north", "stone"]
                        }) } else { Value::Null },
                    },
                    "thinking": {
                        "choice": self.choice,
                        "saved": self.choice.is_some(),
                        "capability": "unknown",
                        "download_bytes": null
                    },
                    "downloads": {"speech": download(), "thinking": download()},
                    "remaining_required_steps": remaining,
                    "done": self.done,
                    "redirect": "/app/home",
                    "copy": {}
                })
            }

            /// Apply one request and say whether its answer is a slow one.
            fn answer(&mut self, method: &str, path: &str, body: &Value) -> (Value, bool) {
                match (method, path, body["action"].as_str()) {
                    ("GET", "/init/api/state", _) => {
                        let slow = self.first_read;
                        self.first_read = false;
                        (self.state(), slow)
                    }
                    ("POST", "/init/api/action", Some("save_name")) => (self.state(), false),
                    ("POST", "/init/api/action", Some("regenerate_mark")) => {
                        self.mark = "proposed";
                        (self.state(), false)
                    }
                    ("POST", "/init/api/action", Some("commit_mark")) => {
                        self.mark = "locked";
                        (self.state(), false)
                    }
                    ("POST", "/init/api/action", Some("save_thinking")) => {
                        self.choice = body["choice"].as_str().map(str::to_owned);
                        (self.state(), true)
                    }
                    ("POST", "/init/api/action", Some("finalize")) => {
                        self.done = true;
                        (self.state(), true)
                    }
                    other => panic!("the window asked an unexpected route: {other:?}"),
                }
            }
        }

        fn serve(journal: Arc<Mutex<SlowJournal>>, mut stream: TcpStream) {
            let mut reader = BufReader::new(stream.try_clone().expect("clone stream"));
            let mut request_line = String::new();
            reader.read_line(&mut request_line).expect("request line");
            let mut parts = request_line.split_whitespace();
            let method = parts.next().unwrap_or_default().to_owned();
            let path = parts.next().unwrap_or_default().to_owned();
            let mut length = 0;
            loop {
                let mut line = String::new();
                reader.read_line(&mut line).expect("header");
                if line.trim().is_empty() {
                    break;
                }
                if let Some((name, value)) = line.split_once(':')
                    && name.eq_ignore_ascii_case("content-length")
                {
                    length = value.trim().parse().expect("content length");
                }
            }
            let mut body = vec![0; length];
            reader.read_exact(&mut body).expect("body");
            let body: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
            let (answer, slow) = journal.lock().unwrap().answer(&method, &path, &body);
            if slow {
                std::thread::sleep(SLOW);
            }
            let text = answer.to_string();
            let _ = write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\
                 Content-Length: {}\r\nConnection: close\r\n\r\n{text}",
                text.len()
            );
        }

        /// Run the window's journal effects the way the app does, until none
        /// is left. Each reply is applied before the next effect runs.
        fn settle(mut session: Session, mut effects: Vec<Effect>, port: u16) -> Session {
            while !effects.is_empty() {
                let effect = effects.remove(0);
                let generation = session.inflight.unwrap_or(0);
                let event = match effect {
                    Effect::FetchState => Event::StateLoaded {
                        generation,
                        result: Convey::with_tcp_locale(Some(port), "en-US").setup_state(),
                    },
                    Effect::PostAction(action) => Event::ActionCompleted {
                        generation,
                        result: Convey::with_tcp_locale(Some(port), "en-US").setup_action(&action),
                    },
                    Effect::RecordPending {
                        generation,
                        timezone,
                    } => Event::PendingRecorded {
                        generation,
                        timezone,
                        result: Ok(()),
                    },
                    _ => continue,
                };
                let step: Step = reduce(&session, &event);
                session = step.session;
                assert!(
                    view(&session)["error"].is_null(),
                    "the owner saw an error: {}",
                    view(&session)
                );
                effects.extend(step.effects);
            }
            session
        }

        #[test]
        fn a_slow_setup_answer_still_reaches_home() {
            let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
            let port = listener.local_addr().expect("address").port();
            let journal = Arc::new(Mutex::new(SlowJournal {
                mark: "unavailable",
                choice: None,
                done: false,
                first_read: true,
            }));
            let served = journal.clone();
            std::thread::spawn(move || {
                for stream in listener.incoming() {
                    let journal = served.clone();
                    let stream = stream.expect("accept");
                    std::thread::spawn(move || serve(journal, stream));
                }
            });

            let started = Instant::now();
            let mut session = Session::default();
            for event in [
                Event::Boot {
                    task_installed: false,
                },
                Event::CopyLoaded {
                    generation: 1,
                    result: Ok(json!({})),
                },
                Event::AcknowledgeWelcome,
                Event::ContinueSignIn,
                Event::ChooseFolder(PathBuf::from(r"C:\Users\owner\journal")),
                Event::StartSetup,
            ] {
                session = reduce(&session, &event).session;
            }
            let finished = reduce(
                &session,
                &Event::SetupFinished {
                    generation: session.inflight.expect("setup is running"),
                    result: Ok(None),
                },
            );
            session = settle(finished.session, finished.effects, port);
            assert_eq!(session.phase, Phase::Mark, "{}", view(&session));

            let commit = reduce(
                &session,
                &Event::CommitMarkClicked {
                    proposal_id: "first".into(),
                },
            );
            assert_eq!(
                commit.effects,
                vec![Effect::PostAction(SetupAction::CommitMark {
                    proposal_id: "first".into()
                })]
            );
            session = settle(commit.session, commit.effects, port);
            assert_eq!(session.phase, Phase::Thinking, "{}", view(&session));

            let continued = reduce(
                &session,
                &Event::ContinueThinking {
                    choice: "later".into(),
                    timezone: None,
                },
            );
            session = settle(continued.session, continued.effects, port);
            assert_eq!(session.phase, Phase::Home, "{}", view(&session));

            // The first read, the save and the finish each answered slowly.
            assert!(started.elapsed() >= SLOW * 3, "{:?}", started.elapsed());
            assert!(journal.lock().unwrap().done);
        }
    }

    #[test]
    fn mint_link_header_sends_locale_only_outside_english() {
        assert_eq!(mint_link_header(None), None);
        assert_eq!(mint_link_header(Some("en-US")), None);
        assert_eq!(
            mint_link_header(Some("en-XA")),
            Some(("X-Solstone-Locale", "en-XA"))
        );
    }
}

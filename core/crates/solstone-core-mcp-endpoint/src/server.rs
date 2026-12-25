// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! TLS-terminating stream admission for the journal-local MCP endpoint.

use std::fmt;
use std::io;
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};
use std::time::Duration;

use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::sync::{Semaphore, watch};
use tokio::time::timeout;
use tokio_rustls::TlsAcceptor;

use crate::dispatch::{DispatchError, DispatchPrincipal, dispatch_authenticated_tool_call};
use crate::http1::{Http1Connection, Http1Error, HttpMethod, HttpRequest, HttpResponse, MAX_BODY};
use crate::jsonrpc::{
    JsonRpcResponse, McpMethod, ProtocolVersion, classify_method, initialize_result_with_context,
    media_tool_result_with_links, negotiate_protocol_version, parse_request, tool_arguments,
};
use crate::oauth::OAuthRuntime;
use crate::oauth::store::OAuthStore;
use crate::permissions;
use crate::permits::{connection_permit_pool, try_acquire_connection_permit};
use crate::proxy_preface::{ParsedPreface, parse_preface};
use crate::session::{SessionError, SessionTable};
use crate::tokens::{TokenStore, TokenStoreError, VerifiedToken};
use solstone_core_format::agent_memory::SourceKey;

const PROXY_PREFACE_DEADLINE: Duration = Duration::from_secs(2);
const TLS_HANDSHAKE_DEADLINE: Duration = Duration::from_secs(5);

/// Fixed own-memory authority. Only this verified transport module constructs it;
/// a caller-supplied DispatchPrincipal or owner probe cannot do so.
pub(crate) struct MemoryAuthority<'a> {
    verified: &'a VerifiedToken,
    creation_label: String,
    source: SourceKey,
}

impl<'a> MemoryAuthority<'a> {
    fn verified(
        journal: &Path,
        verified: &'a VerifiedToken,
    ) -> Result<Self, crate::agent_state::AgentStateError> {
        let source = crate::agent_state::memory_source(journal, &verified.id)?;
        let label = if verified.id.starts_with("oauth:") {
            OAuthStore::open(journal)
                .list_clients()
                .ok()
                .and_then(|clients| {
                    clients
                        .into_iter()
                        .find(|client| client.client_id == verified.agent_identity)
                        .and_then(|client| client.client_name)
                })
        } else {
            Some(verified.agent_identity.clone())
        };
        let safe = crate::suggestions::submit::sanitize_label(label.as_deref().unwrap_or_default());
        Ok(Self {
            verified,
            creation_label: safe,
            source,
        })
    }

    pub(crate) fn id(&self) -> &str {
        &self.verified.id
    }
    pub(crate) fn agent_identity(&self) -> &str {
        &self.verified.agent_identity
    }
    pub(crate) fn label(&self) -> &str {
        &self.creation_label
    }
    pub(crate) fn source(&self) -> &SourceKey {
        &self.source
    }
}

/// Failure while running the stream accept loop.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub(crate) enum ServerError {
    Accept,
}

impl fmt::Display for ServerError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("MCP listener accept loop failed")
    }
}

impl std::error::Error for ServerError {}

trait StreamAcceptor {
    type Stream: AsyncRead + AsyncWrite + Unpin + Send + 'static;

    async fn accept(&mut self) -> Result<Self::Stream, ServerError>;
}

struct InProcessAcceptor(crate::bridge_forwarder::InProcessListener);

impl StreamAcceptor for InProcessAcceptor {
    type Stream = tokio::io::DuplexStream;

    async fn accept(&mut self) -> Result<Self::Stream, ServerError> {
        self.0.accept().await.ok_or(ServerError::Accept)
    }
}

/// Accept in-process duplex connections using an injected TLS configuration.
pub(crate) async fn serve_in_process(
    listener: crate::bridge_forwarder::InProcessListener,
    tls_config: Arc<rustls::ServerConfig>,
    journal_root: Arc<PathBuf>,
    oauth: Arc<OAuthRuntime>,
    shutdown: watch::Receiver<bool>,
) -> Result<(), ServerError> {
    serve_incoming(
        InProcessAcceptor(listener),
        tls_config,
        journal_root,
        oauth,
        shutdown,
        Arc::new(SessionTable::new()),
        connection_permit_pool(),
    )
    .await
}

#[cfg(all(test, feature = "full-tests"))]
struct TcpAcceptor(tokio::net::TcpListener);

#[cfg(all(test, feature = "full-tests"))]
impl StreamAcceptor for TcpAcceptor {
    type Stream = tokio::net::TcpStream;

    async fn accept(&mut self) -> Result<Self::Stream, ServerError> {
        self.0
            .accept()
            .await
            .map(|(socket, _)| socket)
            .map_err(|_| ServerError::Accept)
    }
}

#[cfg(all(test, feature = "full-tests"))]
async fn serve_with_permit_pool(
    listener: tokio::net::TcpListener,
    tls_config: Arc<rustls::ServerConfig>,
    journal_root: Arc<PathBuf>,
    oauth: Arc<OAuthRuntime>,
    shutdown: watch::Receiver<bool>,
    sessions: Arc<SessionTable>,
    permits: Arc<Semaphore>,
) -> Result<(), ServerError> {
    serve_incoming(
        TcpAcceptor(listener),
        tls_config,
        journal_root,
        oauth,
        shutdown,
        sessions,
        permits,
    )
    .await
}

async fn serve_incoming<A: StreamAcceptor>(
    mut acceptor: A,
    tls_config: Arc<rustls::ServerConfig>,
    journal_root: Arc<PathBuf>,
    oauth: Arc<OAuthRuntime>,
    mut shutdown: watch::Receiver<bool>,
    sessions: Arc<SessionTable>,
    permits: Arc<Semaphore>,
) -> Result<(), ServerError> {
    let mut connections = tokio::task::JoinSet::new();
    let result = loop {
        if *shutdown.borrow() || shutdown.has_changed().is_err() {
            break Ok(());
        }
        tokio::select! {
            changed = shutdown.changed() => {
                if changed.is_err() || *shutdown.borrow() {
                    break Ok(());
                }
            }
            _ = connections.join_next(), if !connections.is_empty() => {}
            accepted = acceptor.accept() => {
                let socket = match accepted {
                    Ok(socket) => socket,
                    Err(error) => {
                        if *shutdown.borrow() || shutdown.has_changed().is_err() {
                            break Ok(());
                        }
                        break Err(error);
                    }
                };
                let Some(permit) = try_acquire_connection_permit(&permits) else {
                    drop(socket);
                    continue;
                };
                let connection_config = Arc::clone(&tls_config);
                let connection_root = Arc::clone(&journal_root);
                let connection_oauth = Arc::clone(&oauth);
                let connection_shutdown = shutdown.clone();
                let connection_sessions = Arc::clone(&sessions);
                connections.spawn(async move {
                    let _permit = permit;
                    let _ = handle_connection(
                        socket,
                        connection_config,
                        connection_root,
                        connection_oauth,
                        connection_sessions,
                        connection_shutdown,
                    )
                    .await;
                });
            }
        }
    };
    drop(acceptor);
    // The embedding runtime survives this listener. Own every accepted task,
    // including peers still in their preface or TLS handshake, through teardown.
    connections.shutdown().await;
    result
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum RequestGuard {
    None,
    Loopback,
    IpLiteral { port: u16 },
    ByoHostname { canonical_hostname: Arc<str> },
}

async fn handle_connection<S: AsyncRead + AsyncWrite + Unpin + Send + 'static>(
    mut socket: S,
    tls_config: Arc<rustls::ServerConfig>,
    journal_root: Arc<PathBuf>,
    oauth: Arc<OAuthRuntime>,
    sessions: Arc<SessionTable>,
    shutdown: watch::Receiver<bool>,
) -> Result<(), ConnectionError> {
    let preface = timeout(PROXY_PREFACE_DEADLINE, parse_preface(&mut socket))
        .await
        .map_err(|_| ConnectionError::PrefaceTimeout)?
        .map_err(|_| ConnectionError::Preface)?;
    let ParsedPreface { source, trailing } = preface;
    let source = source.ip();
    let stream = PrefixedStream::new(socket, trailing);
    let tls_stream = timeout(
        TLS_HANDSHAKE_DEADLINE,
        TlsAcceptor::from(tls_config).accept(stream),
    )
    .await
    .map_err(|_| ConnectionError::TlsTimeout)?
    .map_err(|_| ConnectionError::Tls)?;

    serve_stream(
        tls_stream,
        journal_root,
        oauth,
        sessions,
        source,
        shutdown,
        RequestGuard::None,
    )
    .await
}

pub(crate) async fn serve_stream<S: AsyncRead + AsyncWrite + Unpin>(
    stream: S,
    journal_root: Arc<PathBuf>,
    oauth: Arc<OAuthRuntime>,
    sessions: Arc<SessionTable>,
    source: IpAddr,
    mut shutdown: watch::Receiver<bool>,
    request_guard: RequestGuard,
) -> Result<(), ConnectionError> {
    let mut http = Http1Connection::new(stream);
    let mut waiting_for_next_request = false;
    loop {
        let request = tokio::select! {
            biased;
            changed = shutdown.changed() => {
                let _ = changed;
                return Ok(());
            }
            request = http.read_request(waiting_for_next_request) => request,
        };
        let request = match request {
            Ok(Some(request)) => request,
            Ok(None) | Err(Http1Error::IdleTimeout) => return Ok(()),
            Err(error) => {
                let _ = http.write_response(&http_error_response(error)).await;
                return Ok(());
            }
        };
        // A buffered keep-alive request can win the read immediately after a
        // door cutover. Do not start handling it once shutdown was signaled.
        if *shutdown.borrow() {
            return Ok(());
        }
        if let Some(response) = evaluate_request_guard(&request_guard, &request) {
            let _ = http.write_response_for(request.method, &response).await;
            return Ok(());
        }
        let request_method = request.method;
        let request_close = request.connection_close;
        let Some(response) = process_request(
            request,
            &sessions,
            &journal_root,
            source,
            &oauth,
            &mut shutdown,
            request_guard.clone(),
        )
        .await
        else {
            return Ok(());
        };
        http.write_response_for(request_method, &response)
            .await
            .map_err(|_| ConnectionError::HttpWrite)?;
        if request_close || response.close {
            return Ok(());
        }
        waiting_for_next_request = true;
    }
}

fn evaluate_request_guard(guard: &RequestGuard, request: &HttpRequest) -> Option<HttpResponse> {
    if matches!(guard, RequestGuard::None) {
        return None;
    }
    let method = match request.method {
        HttpMethod::Get => axum::http::Method::GET,
        HttpMethod::Head => axum::http::Method::HEAD,
        HttpMethod::Post => axum::http::Method::POST,
        HttpMethod::Delete => axum::http::Method::DELETE,
        HttpMethod::Options => axum::http::Method::OPTIONS,
    };
    let Ok(uri) = request.target.parse::<axum::http::Uri>() else {
        return Some(HttpResponse::text(403, "Forbidden", "host_not_allowed"));
    };
    let mut header_map = axum::http::HeaderMap::new();
    for (k, v) in request.headers() {
        match (
            axum::http::HeaderName::from_bytes(k.as_bytes()),
            v.parse::<axum::http::HeaderValue>(),
        ) {
            (Ok(name), Ok(value)) => {
                header_map.append(name, value);
            }
            _ => {
                return Some(HttpResponse::text(403, "Forbidden", "host_not_allowed"));
            }
        }
    }
    let refusal = match guard {
        RequestGuard::None => None,
        RequestGuard::Loopback => {
            solstone_core_convey_http::loopback_guard::evaluate_loopback_request(
                &method,
                &uri,
                &header_map,
            )
        }
        RequestGuard::IpLiteral { port } => {
            solstone_core_convey_http::ip_literal_guard::evaluate_ip_literal_request(
                &method,
                &uri,
                &header_map,
                *port,
            )
        }
        RequestGuard::ByoHostname { canonical_hostname } => {
            solstone_core_convey_http::byo_guard::evaluate_byo_hostname_request(
                &method,
                &uri,
                &header_map,
                canonical_hostname,
            )
        }
    };
    refusal.map(|refusal| {
        let reason_code = match refusal {
            solstone_core_convey_http::loopback_guard::LoopbackRefusal::HostNotAllowed => {
                "host_not_allowed"
            }
            solstone_core_convey_http::loopback_guard::LoopbackRefusal::CrossSite
            | solstone_core_convey_http::loopback_guard::LoopbackRefusal::CrossOrigin => {
                "cross_origin_blocked"
            }
        };
        HttpResponse::text(403, "Forbidden", reason_code)
    })
}

#[derive(Debug)]
pub(crate) enum ConnectionError {
    PrefaceTimeout,
    Preface,
    TlsTimeout,
    Tls,
    HttpWrite,
}

const THUNDERBOLT_WEB_ORIGIN: &str = "https://app.thunderbolt.io";
const CORS_ALLOW_HEADERS: &str =
    "Authorization, Content-Type, Accept, Mcp-Session-Id, MCP-Protocol-Version";
const CORS_EXPOSE_HEADERS: &str = "Mcp-Session-Id, WWW-Authenticate";

#[derive(Clone, Copy)]
enum CorsRoute {
    OAuthMetadata,
    OAuthPost,
    Mcp,
}

impl CorsRoute {
    fn allow_methods_header(self) -> &'static str {
        match self {
            Self::OAuthMetadata => "GET",
            Self::OAuthPost => "POST",
            Self::Mcp => "GET, POST, DELETE",
        }
    }

    fn admits_request_method(self, method: &str) -> bool {
        match self {
            Self::OAuthMetadata => method == "GET",
            Self::OAuthPost => method == "POST",
            Self::Mcp => matches!(method, "GET" | "POST" | "DELETE"),
        }
    }
}

fn cors_route_for_request(
    request: &HttpRequest,
    path: &str,
    request_guard: &RequestGuard,
) -> Option<(CorsRoute, &'static str)> {
    if !matches!(request_guard, RequestGuard::None) {
        return None;
    }
    let route = match path {
        "/.well-known/oauth-protected-resource" | "/.well-known/oauth-authorization-server" => {
            CorsRoute::OAuthMetadata
        }
        "/register" | "/token" => CorsRoute::OAuthPost,
        "/mcp" if request.target == "/mcp" => CorsRoute::Mcp,
        _ => return None,
    };
    match request.header("origin") {
        Ok(Some(THUNDERBOLT_WEB_ORIGIN)) => Some((route, THUNDERBOLT_WEB_ORIGIN)),
        _ => None,
    }
}

#[allow(clippy::too_many_arguments)]
async fn process_request(
    request: HttpRequest,
    sessions: &Arc<SessionTable>,
    journal_root: &Arc<PathBuf>,
    source: IpAddr,
    oauth: &Arc<OAuthRuntime>,
    shutdown: &mut watch::Receiver<bool>,
    request_guard: RequestGuard,
) -> Option<HttpResponse> {
    let path = request_path(&request.target).to_owned();
    let cors = cors_route_for_request(&request, &path, &request_guard);
    if request.method == HttpMethod::Options {
        if let Some((route, origin)) = cors
            && matches!(
                request.header("access-control-request-method"),
                Ok(Some(requested)) if route.admits_request_method(requested)
            )
        {
            return Some(
                HttpResponse::empty(204, "No Content")
                    .with_header("Access-Control-Allow-Origin", origin.to_owned())
                    .with_header(
                        "Access-Control-Allow-Methods",
                        route.allow_methods_header().to_owned(),
                    )
                    .with_header(
                        "Access-Control-Allow-Headers",
                        CORS_ALLOW_HEADERS.to_owned(),
                    )
                    .with_header(
                        "Access-Control-Expose-Headers",
                        CORS_EXPOSE_HEADERS.to_owned(),
                    )
                    .with_header("Access-Control-Max-Age", "600".to_owned())
                    .with_header(
                        "Vary",
                        "Origin, Access-Control-Request-Method, Access-Control-Request-Headers"
                            .to_owned(),
                    ),
            );
        }
        return Some(match path.as_str() {
            "/.well-known/oauth-protected-resource" | "/.well-known/oauth-authorization-server" => {
                method_not_allowed_with_allow("GET")
            }
            "/register" | "/token" => method_not_allowed_with_allow("POST"),
            "/authorize" => method_not_allowed_with_allow("GET, POST"),
            "/mcp" if request.target == "/mcp" => method_not_allowed_with_allow("POST, DELETE"),
            _ if crate::icons::is_icon_path(&path) => method_not_allowed_with_allow("GET, HEAD"),
            _ => HttpResponse::error(404, "Not Found", "MCP endpoint was not found"),
        });
    }
    if request.method == HttpMethod::Head {
        if let Some(response) = crate::icons::serve(&path) {
            return Some(response);
        }
        return Some(match path.as_str() {
            "/.well-known/oauth-protected-resource" | "/.well-known/oauth-authorization-server" => {
                method_not_allowed_with_allow("GET")
            }
            "/register" | "/token" => method_not_allowed_with_allow("POST"),
            "/authorize" => method_not_allowed_with_allow("GET, POST"),
            "/mcp" if request.target == "/mcp" => method_not_allowed_with_allow("POST, DELETE"),
            _ => HttpResponse::error(404, "Not Found", "MCP endpoint was not found"),
        });
    }
    if request.method == HttpMethod::Get
        && let Some(response) = crate::icons::serve(&path)
    {
        return Some(response);
    }
    let mut response = match (request.method, path.as_str()) {
        (HttpMethod::Get, "/.well-known/oauth-protected-resource") => {
            let origin = match oauth.published_origin(&request) {
                Ok(origin) => origin,
                Err(response) => return Some(response),
            };
            crate::oauth::metadata::protected_resource(&origin)
        }
        (HttpMethod::Get, "/.well-known/oauth-authorization-server") => {
            let origin = match oauth.published_origin(&request) {
                Ok(origin) => origin,
                Err(response) => return Some(response),
            };
            crate::oauth::metadata::authorization_server(&origin)
        }
        (HttpMethod::Post, "/register") => {
            crate::oauth::dcr::register(&request, source, oauth.as_ref(), shutdown).await
        }
        (HttpMethod::Get, "/authorize") => {
            crate::oauth::authorize::get_authorize(&request, source, oauth.as_ref(), shutdown).await
        }
        (HttpMethod::Get, "/authorize/assets/design.css") => crate::oauth::authorize::design_css(),
        (HttpMethod::Get, "/authorize/assets/Comfortaa-Variable.woff2") => {
            crate::oauth::authorize::comfortaa()
        }
        (HttpMethod::Post, "/authorize") => {
            crate::oauth::authorize::post_authorize(&request, source, oauth.as_ref())
        }
        (HttpMethod::Post, "/token") => crate::oauth::token::token(&request, oauth.as_ref()),
        (_, "/mcp") => {
            let blocking_sessions = Arc::clone(sessions);
            let blocking_root = Arc::clone(journal_root);
            let blocking_oauth = Arc::clone(oauth);
            #[cfg(test)]
            let test_now = crate::oauth::store::current_test_now();
            let mut blocking = tokio::task::spawn_blocking(move || {
                #[cfg(test)]
                let _test_now = crate::oauth::store::ScopedTestNow::enter(test_now);
                let token_store = TokenStore::open(blocking_root.as_path());
                handle_mcp(
                    &request,
                    &token_store,
                    &blocking_sessions,
                    blocking_root.as_path(),
                    &blocking_oauth,
                    request_guard,
                )
            });
            loop {
                if *shutdown.borrow() {
                    return None;
                }
                tokio::select! {
                    biased;
                    changed = shutdown.changed() => {
                        if changed.is_err() || *shutdown.borrow_and_update() {
                            return None;
                        }
                    }
                    result = &mut blocking => {
                        if *shutdown.borrow() {
                            return None;
                        }
                        break match result {
                            Ok(response) => response,
                            Err(_) => HttpResponse::error(
                                500,
                                "Internal Server Error",
                                "MCP request execution failed",
                            ),
                        };
                    }
                }
            }
        }
        (
            HttpMethod::Post | HttpMethod::Delete,
            "/.well-known/oauth-protected-resource" | "/.well-known/oauth-authorization-server",
        ) => method_not_allowed_with_allow("GET"),
        (HttpMethod::Get | HttpMethod::Delete, "/register" | "/token") => {
            method_not_allowed_with_allow("POST")
        }
        (HttpMethod::Post | HttpMethod::Delete, _) if crate::icons::is_icon_path(&path) => {
            method_not_allowed_with_allow("GET, HEAD")
        }
        _ => HttpResponse::error(404, "Not Found", "MCP endpoint was not found"),
    };
    if let Some((_, origin)) = cors {
        response = response
            .with_header("Access-Control-Allow-Origin", origin.to_owned())
            .with_header(
                "Access-Control-Expose-Headers",
                CORS_EXPOSE_HEADERS.to_owned(),
            )
            .with_header("Vary", "Origin".to_owned());
    }
    Some(response)
}

#[cfg(test)]
mod mcp_test_hooks {
    use std::collections::HashMap;
    use std::path::{Path, PathBuf};
    use std::sync::{Arc, Condvar, Mutex, OnceLock};

    pub(super) struct BlockingBarrier {
        state: Mutex<(usize, bool)>,
        entered: Condvar,
        released: Condvar,
    }

    impl BlockingBarrier {
        pub(super) fn new() -> Arc<Self> {
            Arc::new(Self {
                state: Mutex::new((0, false)),
                entered: Condvar::new(),
                released: Condvar::new(),
            })
        }

        pub(super) fn enter_and_wait(&self) {
            let mut guard = self
                .state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            guard.0 += 1;
            self.entered.notify_all();
            while !guard.1 {
                guard = self
                    .released
                    .wait(guard)
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
            }
        }

        pub(super) fn wait_entered_count(
            &self,
            target: usize,
            timeout: std::time::Duration,
        ) -> bool {
            let guard = self
                .state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let (guard, _) = self
                .entered
                .wait_timeout_while(guard, timeout, |state| state.0 < target)
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            guard.0 >= target
        }

        pub(super) fn wait_entered(&self, timeout: std::time::Duration) -> bool {
            self.wait_entered_count(1, timeout)
        }

        pub(super) fn release(&self) {
            let mut guard = self
                .state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            guard.1 = true;
            self.released.notify_all();
        }
    }

    #[derive(Clone)]
    pub(super) enum McpTestHook {
        Block(Arc<BlockingBarrier>),
        Panic,
    }

    fn registry() -> &'static Mutex<HashMap<PathBuf, McpTestHook>> {
        static HOOKS: OnceLock<Mutex<HashMap<PathBuf, McpTestHook>>> = OnceLock::new();
        HOOKS.get_or_init(|| Mutex::new(HashMap::new()))
    }

    pub(super) struct HookGuard {
        root: PathBuf,
        barrier: Option<Arc<BlockingBarrier>>,
    }

    impl Drop for HookGuard {
        fn drop(&mut self) {
            if let Ok(mut map) = registry().lock() {
                map.remove(&self.root);
            }
            if let Some(barrier) = &self.barrier {
                barrier.release();
            }
        }
    }

    pub(super) fn install_block(root: &Path) -> (Arc<BlockingBarrier>, HookGuard) {
        let barrier = BlockingBarrier::new();
        let key = root.to_path_buf();
        registry()
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert(key.clone(), McpTestHook::Block(Arc::clone(&barrier)));
        (
            Arc::clone(&barrier),
            HookGuard {
                root: key,
                barrier: Some(barrier),
            },
        )
    }

    pub(super) fn install_panic(root: &Path) -> HookGuard {
        let key = root.to_path_buf();
        registry()
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert(key.clone(), McpTestHook::Panic);
        HookGuard {
            root: key,
            barrier: None,
        }
    }

    pub(super) fn run(root: &Path) {
        let hook = registry()
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .get(root)
            .cloned();
        match hook {
            Some(McpTestHook::Block(barrier)) => barrier.enter_and_wait(),
            Some(McpTestHook::Panic) => panic!("injected handle_mcp test panic"),
            None => {}
        }
    }
}

fn handle_mcp(
    request: &HttpRequest,
    token_store: &TokenStore,
    sessions: &SessionTable,
    journal_root: &Path,
    oauth: &OAuthRuntime,
    request_guard: RequestGuard,
) -> HttpResponse {
    #[cfg(test)]
    mcp_test_hooks::run(journal_root);
    let origin = match oauth.published_origin(request) {
        Ok(origin) => origin,
        Err(response) => return response,
    };
    let verified = match authenticate(
        request,
        token_store,
        &oauth.store,
        &oauth.binding(),
        &origin,
        request_guard,
    ) {
        Ok(verified) => verified,
        Err(response) => return response,
    };
    if request.target != "/mcp" {
        return HttpResponse::error(404, "Not Found", "MCP endpoint was not found");
    }
    match request.method {
        HttpMethod::Delete => delete_session(request, sessions, &verified),
        HttpMethod::Post => {
            post_json_rpc_with_origin(request, sessions, &verified, journal_root, Some(&origin))
        }
        HttpMethod::Get | HttpMethod::Head | HttpMethod::Options => {
            method_not_allowed_with_allow("POST, DELETE")
        }
    }
}

fn request_path(target: &str) -> &str {
    target.split(['?', '#']).next().unwrap_or(target)
}

fn method_not_allowed_with_allow(method: &'static str) -> HttpResponse {
    HttpResponse::error(405, "Method Not Allowed", "HTTP method is not allowed")
        .with_header("Allow", method.to_owned())
}

fn authenticate(
    request: &HttpRequest,
    token_store: &TokenStore,
    oauth_store: &OAuthStore,
    binding: &crate::oauth::RuntimeBinding,
    resource_origin: &str,
    request_guard: RequestGuard,
) -> Result<VerifiedToken, HttpResponse> {
    let authorization = request
        .header("authorization")
        .map_err(|_| HttpResponse::error(400, "Bad Request", "Authorization header is ambiguous"))?
        .ok_or_else(|| mcp_unauthorized(resource_origin, "Bearer authorization is required"))?;
    let Some(token) = authorization.strip_prefix("Bearer ") else {
        return Err(mcp_unauthorized(
            resource_origin,
            "Bearer authorization is required",
        ));
    };
    if token.is_empty() || token.bytes().any(|byte| byte.is_ascii_whitespace()) {
        return Err(mcp_unauthorized(
            resource_origin,
            "Bearer authorization is malformed",
        ));
    }
    // a static key sent here is exposed before the 401 and is not burned.
    if !matches!(
        request_guard,
        RequestGuard::IpLiteral { .. } | RequestGuard::ByoHostname { .. }
    ) {
        match token_store.verify(token) {
            Ok(verified) => return Ok(verified),
            Err(TokenStoreError::InvalidToken) => {}
            Err(_) => {
                return Err(HttpResponse::error(
                    503,
                    "Service Unavailable",
                    "Bearer token verification is unavailable",
                ));
            }
        }
    }
    match oauth_store.verify_access_token(token, binding) {
        Ok(verified) => Ok(verified),
        Err(crate::oauth::store::OAuthStoreError::InvalidToken) => Err(mcp_unauthorized(
            resource_origin,
            "Bearer token is invalid or revoked",
        )),
        Err(_) => Err(HttpResponse::error(
            503,
            "Service Unavailable",
            "Bearer token verification is unavailable",
        )),
    }
}

fn mcp_unauthorized(resource_origin: &str, message: &'static str) -> HttpResponse {
    HttpResponse::error(401, "Unauthorized", message).with_header(
        "WWW-Authenticate",
        format!(
            "Bearer realm=\"mcp\", resource_metadata=\"{resource_origin}/.well-known/oauth-protected-resource\""
        ),
    )
}

fn delete_session(
    request: &HttpRequest,
    sessions: &SessionTable,
    verified: &VerifiedToken,
) -> HttpResponse {
    if let Err(response) = parse_protocol_version_header(request, true) {
        return response;
    }
    if !request.body.is_empty() {
        return HttpResponse::error(400, "Bad Request", "DELETE requests must not have a body");
    }
    let session_id = match request.header("mcp-session-id") {
        Ok(Some(session_id)) => session_id,
        Ok(None) => {
            return HttpResponse::error(
                400,
                "Bad Request",
                "MCP session ID is required for DELETE",
            );
        }
        Err(_) => return HttpResponse::error(400, "Bad Request", "MCP session ID is ambiguous"),
    };
    match sessions.delete(session_id, &verified.id) {
        Ok(()) => HttpResponse::empty(204, "No Content"),
        Err(SessionError::Foreign) => HttpResponse::error(
            403,
            "Forbidden",
            "MCP session belongs to a different bearer token",
        ),
        Err(SessionError::NotFound) => {
            HttpResponse::error(404, "Not Found", "MCP session is invalid or expired")
        }
        Err(_) => HttpResponse::error(
            503,
            "Service Unavailable",
            "MCP session state is unavailable",
        ),
    }
}

#[cfg(test)]
fn post_json_rpc(
    request: &HttpRequest,
    sessions: &SessionTable,
    verified: &VerifiedToken,
    journal_root: &std::path::Path,
) -> HttpResponse {
    post_json_rpc_with_origin(request, sessions, verified, journal_root, None)
}

fn post_json_rpc_with_origin(
    request: &HttpRequest,
    sessions: &SessionTable,
    verified: &VerifiedToken,
    journal_root: &std::path::Path,
    resource_origin: Option<&str>,
) -> HttpResponse {
    let content_type = match request.header("content-type") {
        Ok(Some(value)) => value,
        Ok(None) | Err(_) => {
            return HttpResponse::error(
                415,
                "Unsupported Media Type",
                "MCP requests require application/json",
            );
        }
    };
    if !content_type
        .split(';')
        .next()
        .is_some_and(|value| value.trim().eq_ignore_ascii_case("application/json"))
    {
        return HttpResponse::error(
            415,
            "Unsupported Media Type",
            "MCP requests require application/json",
        );
    }
    let json_request = match parse_request(&request.body) {
        Ok(request) => request,
        Err(response) => return json_rpc_response(*response),
    };
    let header_protocol =
        match parse_protocol_version_header(request, json_request.method != "initialize") {
            Ok(version) => version,
            Err(response) => return response,
        };
    let session_id = match request.header("mcp-session-id") {
        Ok(session_id) => session_id,
        Err(_) => return HttpResponse::error(400, "Bad Request", "MCP session ID is ambiguous"),
    };
    if let Some(session_id) = session_id
        && let Err(error) = sessions.validate(session_id, &verified.id)
    {
        // Streamable HTTP uses 404 to tell the client to initialize again.
        // A JSON-RPC error in a 200 response makes it retry the dead session.
        return match error {
            SessionError::NotFound => {
                HttpResponse::error(404, "Not Found", "MCP session is invalid or expired")
            }
            _ => json_rpc_response(session_error_response(json_request.id.as_ref(), error)),
        };
    }
    let protocol_version = header_protocol
        .or_else(|| session_id.and_then(|id| sessions.protocol_version(id)))
        .unwrap_or(ProtocolVersion::V2025_03_26);
    // A notification (no id) expects no reply, and ping is answered empty, as
    // Streamable HTTP requires; neither touches the journal.
    if json_request.id.is_none() {
        return HttpResponse::empty(202, "Accepted");
    }
    if json_request.method == "ping" {
        return json_rpc_response(JsonRpcResponse::success(
            json_request.id.as_ref(),
            serde_json::json!({}),
        ));
    }
    match classify_method(&json_request) {
        Ok(McpMethod::Initialize) => {
            let negotiated = negotiate_protocol_version(&json_request);
            match sessions.create_with_protocol(&verified.id, negotiated) {
                Ok(session_id) => {
                    json_rpc_response(JsonRpcResponse::success(json_request.id.as_ref(), {
                        let result = initialize_result_for_journal(
                            negotiated,
                            journal_root,
                            solstone_core_journal_config::packaged_locales(),
                            resource_origin,
                        );
                        #[cfg(feature = "social-memory-dev")]
                        let result = crate::shared::initialize(
                            result,
                            permissions::evaluate_connection_read(journal_root, &verified.id),
                        );
                        result
                    }))
                    .with_session_id(session_id)
                }
                Err(error) => {
                    json_rpc_response(session_error_response(json_request.id.as_ref(), error))
                }
            }
        }
        Ok(McpMethod::ResourcesList) => {
            if let Err(message) =
                crate::resources::validate_list_params(json_request.params.as_ref())
            {
                return json_rpc_response(JsonRpcResponse::invalid_arguments(
                    json_request.id.as_ref(),
                    message.to_owned(),
                ));
            }
            if check_connection_pause(journal_root, &verified.id).is_err() {
                return json_rpc_response(JsonRpcResponse::permission_denied(
                    json_request.id.as_ref(),
                    "no_permission",
                ));
            }
            json_rpc_response(JsonRpcResponse::success(
                json_request.id.as_ref(),
                serde_json::json!({ "resources": [] }),
            ))
        }
        Ok(McpMethod::ResourcesTemplatesList) => {
            if let Err(message) =
                crate::resources::validate_list_params(json_request.params.as_ref())
            {
                return json_rpc_response(JsonRpcResponse::invalid_arguments(
                    json_request.id.as_ref(),
                    message.to_owned(),
                ));
            }
            let pause = match check_connection_pause(journal_root, &verified.id) {
                Ok(p) => p,
                Err(_) => {
                    return json_rpc_response(JsonRpcResponse::permission_denied(
                        json_request.id.as_ref(),
                        "no_permission",
                    ));
                }
            };
            if pause.is_some() {
                return json_rpc_response(JsonRpcResponse::success(
                    json_request.id.as_ref(),
                    serde_json::json!({ "resourceTemplates": [] }),
                ));
            }
            let decision = permissions::evaluate_connection_read(journal_root, &verified.id);
            let templates =
                crate::resources::advertised_resource_templates(journal_root, &decision);
            json_rpc_response(JsonRpcResponse::success(
                json_request.id.as_ref(),
                templates,
            ))
        }
        Ok(McpMethod::ResourcesRead) => {
            let pause = match check_connection_pause(journal_root, &verified.id) {
                Ok(p) => p,
                Err(_) => {
                    return json_rpc_response(JsonRpcResponse::permission_denied(
                        json_request.id.as_ref(),
                        "no_permission",
                    ));
                }
            };
            if let Some(pause) = pause {
                let now = crate::oauth::current_time();
                let mut arguments = serde_json::Map::new();
                if let Some(uri) = json_request
                    .params
                    .as_ref()
                    .and_then(serde_json::Value::as_object)
                    .and_then(|params| params.get("uri"))
                    .and_then(serde_json::Value::as_str)
                {
                    arguments.insert(
                        "uri".to_owned(),
                        serde_json::Value::String(crate::dispatch::reference_fingerprint(uri)),
                    );
                }
                let admission = solstone_core_mcp_audit::Admission {
                    connection: &verified.id,
                    agent_identity: &verified.agent_identity,
                    tool_name: solstone_core_mcp_audit::ToolName::ReadResource,
                    arguments,
                    permission: None,
                };
                if let Ok(coordinates) =
                    crate::audit::write_admitted_interaction(journal_root, now, &admission)
                {
                    let _ = crate::audit::write_described_outcome(
                        journal_root,
                        &coordinates,
                        now,
                        solstone_core_mcp_audit::Outcome::Refused,
                        crate::audit::Reason::Paused,
                        true,
                    );
                }
                let stamp = match pause {
                    ConnectionPause::Owner { pause_id } => pause_id,
                    ConnectionPause::Idle { refresh_expires_at } => refresh_expires_at.to_string(),
                };
                let _ = crate::agent_state::bump_attempts(journal_root, &verified.id, &stamp, now);
                return json_rpc_response(JsonRpcResponse::paused_resource_error(
                    json_request.id.as_ref(),
                ));
            }
            let uri = match crate::resources::extract_read_uri(json_request.params.as_ref()) {
                Ok(uri) => uri,
                Err(message) => {
                    return json_rpc_response(JsonRpcResponse::invalid_arguments(
                        json_request.id.as_ref(),
                        message.to_owned(),
                    ));
                }
            };
            // Non-mutating staleness check: leave `listed_while_paused` intact
            // for the next `tools/call` so a resource read never eats its signal.
            #[cfg(feature = "tiles-dev")]
            let _ = crate::agent_state::ensure_tile_permission_migrated(journal_root, false);
            let tools_list_changed = session_id.is_some_and(|session_id| {
                sessions.tools_list_is_stale(
                    session_id,
                    decision_generation(&permissions::evaluate_connection_read(
                        journal_root,
                        &verified.id,
                    )),
                    crate::registry::include_tiles(journal_root, &verified.id),
                )
            });
            execute_resource_read(
                &json_request,
                uri,
                verified,
                journal_root,
                tools_list_changed,
            )
        }
        Ok(McpMethod::ToolsList) => {
            #[cfg(feature = "tiles-dev")]
            let _ = crate::agent_state::ensure_tile_permission_migrated(journal_root, false);
            let pause = match check_connection_pause(journal_root, &verified.id) {
                Ok(p) => p,
                Err(_) => {
                    return json_rpc_response(JsonRpcResponse::permission_denied(
                        json_request.id.as_ref(),
                        "no_permission",
                    ));
                }
            };
            if pause.is_some() {
                let decision = permissions::evaluate_connection_read(journal_root, &verified.id);
                let include_tiles = crate::registry::include_tiles(journal_root, &verified.id);
                let tools = crate::registry::advertised_tools_list_with_options(
                    &decision,
                    &[],
                    include_tiles,
                );
                if let Some(session_id) = session_id {
                    sessions.record_listed_while_paused(session_id);
                }
                return json_rpc_response(JsonRpcResponse::success(
                    json_request.id.as_ref(),
                    tools,
                ));
            }
            let decision = permissions::evaluate_connection_read(journal_root, &verified.id);
            let generation = decision_generation(&decision);
            let (tools, include_tiles) = crate::registry::advertised_tools_list_for_connection(
                journal_root,
                &verified.id,
                &decision,
            );
            // Remember which grant these schemas describe, so the next call can
            // tell the client its cached list is out of date.
            if let Some(session_id) = session_id {
                sessions.record_advertised_generation(session_id, generation, include_tiles);
            }
            json_rpc_response(JsonRpcResponse::success(json_request.id.as_ref(), tools))
        }
        Ok(McpMethod::ToolsCall(tool_name)) => {
            #[cfg(feature = "tiles-dev")]
            let _ = crate::agent_state::ensure_tile_permission_migrated(journal_root, false);
            let pause = match check_connection_pause(journal_root, &verified.id) {
                Ok(p) => p,
                Err(_) => {
                    return json_rpc_response(JsonRpcResponse::permission_denied(
                        json_request.id.as_ref(),
                        "no_permission",
                    ));
                }
            };
            if let Some(pause) = pause {
                let now = crate::oauth::current_time();
                let audit_name = crate::registry::TOOLS
                    .iter()
                    .find(|t| t.tool_name == tool_name)
                    .map(|t| t.audit_name)
                    .unwrap_or(solstone_core_mcp_audit::ToolName::RecallMemory);
                #[cfg(feature = "tiles-dev")]
                let arguments = if tool_name.is_tile() {
                    crate::tile_tools::redacted_tile_audit_arguments(
                        tool_name,
                        tool_arguments(&json_request),
                    )
                } else {
                    tool_arguments(&json_request)
                        .and_then(|v| v.as_object().cloned())
                        .unwrap_or_default()
                };
                #[cfg(not(feature = "tiles-dev"))]
                let arguments = tool_arguments(&json_request)
                    .and_then(|v| v.as_object().cloned())
                    .unwrap_or_default();
                let admission = solstone_core_mcp_audit::Admission {
                    connection: &verified.id,
                    agent_identity: &verified.agent_identity,
                    tool_name: audit_name,
                    arguments,
                    permission: None,
                };
                let audit = crate::audit::write_admitted_interaction(journal_root, now, &admission)
                    .and_then(|coordinates| {
                        crate::audit::write_described_outcome(
                            journal_root,
                            &coordinates,
                            now,
                            solstone_core_mcp_audit::Outcome::Refused,
                            crate::audit::Reason::Paused,
                            true,
                        )
                    });
                let stamp = match pause {
                    ConnectionPause::Owner { pause_id } => pause_id,
                    ConnectionPause::Idle { refresh_expires_at } => refresh_expires_at.to_string(),
                };
                let _ = crate::agent_state::bump_attempts(journal_root, &verified.id, &stamp, now);

                let response = JsonRpcResponse::success(
                    json_request.id.as_ref(),
                    serde_json::json!({
                        "isError": true,
                        "paused": true,
                        "content": [{
                            "type": "text",
                            // Unlike the closed refusal, which looks the same whatever
                            // the cause, this one says why, so the agent can tell its
                            // person what to do. Only a fully verified credential gets it.
                            "text": "this connection is paused. the owner can resume it in their journal's agents view. nothing was read or saved."
                        }]
                    }),
                );
                return json_rpc_response(if audit.is_err() && tool_name.is_tile() {
                    response.with_flag("audit_incomplete")
                } else {
                    response
                });
            }
            let tools_list_changed = session_id.is_some_and(|session_id| {
                sessions.take_listed_while_paused(session_id)
                    || sessions.tools_list_is_stale(
                        session_id,
                        decision_generation(&permissions::evaluate_connection_read(
                            journal_root,
                            &verified.id,
                        )),
                        crate::registry::include_tiles(journal_root, &verified.id),
                    )
            });
            execute_tool_call(
                &json_request,
                tool_name,
                verified,
                journal_root,
                tools_list_changed,
                protocol_version,
            )
        }
        #[cfg(feature = "tiles-dev")]
        Ok(McpMethod::DeniedTileAction(verb)) => {
            let pause = match check_connection_pause(journal_root, &verified.id) {
                Ok(p) => p,
                Err(_) => {
                    return json_rpc_response(JsonRpcResponse::permission_denied(
                        json_request.id.as_ref(),
                        "no_permission",
                    ));
                }
            };
            if let Some(pause) = pause {
                let now = crate::oauth::current_time();
                let stamp = match pause {
                    ConnectionPause::Owner { pause_id } => pause_id,
                    ConnectionPause::Idle { refresh_expires_at } => refresh_expires_at.to_string(),
                };
                let _ = crate::agent_state::bump_attempts(journal_root, &verified.id, &stamp, now);
                return json_rpc_response(JsonRpcResponse::success(
                    json_request.id.as_ref(),
                    serde_json::json!({
                        "isError": true,
                        "paused": true,
                        "content": [{
                            "type": "text",
                            "text": "this connection is paused. the owner can resume it in their journal's agents view. nothing was read or saved."
                        }]
                    }),
                ));
            }
            json_rpc_response(crate::tile_tools::owner_action_required_response(
                json_request.id.as_ref(),
                verb,
            ))
        }
        Err(response) => json_rpc_response(*response),
    }
}

pub(crate) enum ConnectionPause {
    Owner { pause_id: String },
    Idle { refresh_expires_at: i64 },
}

pub(crate) fn check_connection_pause(
    journal_root: &std::path::Path,
    connection: &str,
) -> Result<Option<ConnectionPause>, crate::agent_state::AgentStateError> {
    if let Some(op) = crate::agent_state::is_owner_paused(journal_root, connection)? {
        return Ok(Some(ConnectionPause::Owner {
            pause_id: op.pause_id,
        }));
    }
    if let Some(grant_id) = connection.strip_prefix("oauth:") {
        let store = OAuthStore::open(journal_root);
        let refresh_expires_at = store
            .grant_refresh_expires_at(grant_id)
            .map_err(|_| crate::agent_state::AgentStateError::Unreadable)?;
        if let Some(refresh_expires_at) = refresh_expires_at {
            let now = crate::oauth::current_time();
            if refresh_expires_at <= now {
                return Ok(Some(ConnectionPause::Idle {
                    refresh_expires_at: refresh_expires_at.as_second(),
                }));
            }
        }
    }
    Ok(None)
}

fn decision_generation(decision: &permissions::PermissionDecision) -> Option<u64> {
    match decision {
        permissions::PermissionDecision::Snapshot(snapshot) => Some(snapshot.generation),
        permissions::PermissionDecision::Denied { .. } => None,
    }
}

fn parse_protocol_version_header(
    request: &HttpRequest,
    reject_unsupported: bool,
) -> Result<Option<ProtocolVersion>, HttpResponse> {
    let raw = match request.header("mcp-protocol-version") {
        Ok(Some(value)) => value.trim(),
        Ok(None) => return Ok(None),
        Err(_) => {
            return Err(HttpResponse::error(
                400,
                "Bad Request",
                "MCP protocol version header is ambiguous",
            ));
        }
    };
    match ProtocolVersion::parse(raw) {
        Some(version) => Ok(Some(version)),
        None if reject_unsupported => Err(HttpResponse::error(
            400,
            "Bad Request",
            "Unsupported MCP-Protocol-Version header",
        )),
        None => Ok(None),
    }
}

fn execute_resource_read(
    request: &crate::jsonrpc::JsonRpcRequest,
    uri: &str,
    verified: &VerifiedToken,
    journal_root: &std::path::Path,
    tools_list_changed: bool,
) -> HttpResponse {
    use crate::resources::{ResourceError, dispatch_authenticated_resource_read};
    use base64::Engine as _;

    let response = match dispatch_authenticated_resource_read(
        journal_root,
        DispatchPrincipal {
            connection: &verified.id,
            agent_identity: &verified.agent_identity,
        },
        uri,
        jiff::Timestamp::now(),
    ) {
        Ok(output) => JsonRpcResponse::success(
            request.id.as_ref(),
            serde_json::json!({
                "contents": [{
                    "uri": output.uri,
                    "mimeType": output.mime_type,
                    "blob": base64::engine::general_purpose::STANDARD.encode(&output.bytes),
                }]
            }),
        ),
        Err(ResourceError::InvalidParams(message)) => {
            JsonRpcResponse::invalid_arguments(request.id.as_ref(), message)
        }
        Err(ResourceError::PermissionDenied(reason)) => {
            JsonRpcResponse::permission_denied(request.id.as_ref(), reason)
        }
        Err(ResourceError::KindDenied(kind)) => {
            JsonRpcResponse::kind_denied(request.id.as_ref(), crate::dispatch::kind_refusal(kind))
        }
        Err(ResourceError::NotFound { reason, message }) => {
            JsonRpcResponse::resource_not_found(request.id.as_ref(), message, uri, reason)
        }
        Err(ResourceError::Failed { reason, message }) => {
            JsonRpcResponse::resource_failed(request.id.as_ref(), reason, message)
        }
        Err(ResourceError::AuditUnavailable) => JsonRpcResponse::internal_error(
            request.id.as_ref(),
            crate::tools::ToolError::AuditUnavailable.agent_message(),
        ),
    };
    json_rpc_response(if tools_list_changed {
        response.with_tools_list_changed()
    } else {
        response
    })
}

fn execute_tool_call(
    request: &crate::jsonrpc::JsonRpcRequest,
    tool_name: crate::jsonrpc::ToolName,
    verified: &VerifiedToken,
    journal_root: &std::path::Path,
    tools_list_changed: bool,
    protocol_version: ProtocolVersion,
) -> HttpResponse {
    if tool_name.is_memory() {
        let authority = match MemoryAuthority::verified(journal_root, verified) {
            Ok(auth) => auth,
            Err(_) => {
                return json_rpc_response(JsonRpcResponse::permission_denied(
                    request.id.as_ref(),
                    "no_permission",
                ));
            }
        };
        return crate::memory_tools::execute(
            journal_root,
            &authority,
            request,
            tool_name,
            jiff::Timestamp::now(),
            tools_list_changed,
        );
    }
    #[cfg(feature = "tiles-dev")]
    if tool_name.is_tile() {
        let authority = match MemoryAuthority::verified(journal_root, verified) {
            Ok(auth) => auth,
            Err(_) => {
                return json_rpc_response(JsonRpcResponse::permission_denied(
                    request.id.as_ref(),
                    "no_permission",
                ));
            }
        };
        return crate::tile_tools::execute(
            journal_root,
            &authority,
            request,
            tool_name,
            jiff::Timestamp::now(),
            tools_list_changed,
        );
    }
    // ⚠ On the wire every refusal stays closed and indistinguishable. The
    // owner's log is where a refusal is told apart from a served call, and the
    // shared dispatcher keeps this denial path identical for wire and probe.
    let response = match dispatch_authenticated_tool_call(
        journal_root,
        DispatchPrincipal {
            connection: &verified.id,
            agent_identity: &verified.agent_identity,
        },
        tool_name,
        tool_arguments(request),
        jiff::Timestamp::now(),
    ) {
        Ok(output) => {
            let links = if protocol_version.supports_resource_links() {
                output.resource_links.as_slice()
            } else {
                &[]
            };
            JsonRpcResponse::success(
                request.id.as_ref(),
                media_tool_result_with_links(
                    output.value,
                    output.empty_note.as_deref(),
                    &output.images,
                    &output.audio,
                    links,
                ),
            )
        }
        Err(DispatchError::InvalidInput) => JsonRpcResponse::invalid_arguments(
            request.id.as_ref(),
            crate::registry::invalid_arguments_message(
                journal_root,
                &permissions::evaluate_connection_read(journal_root, &verified.id),
                tool_name,
                tool_arguments(request),
            ),
        ),
        Err(DispatchError::PermissionDenied(reason)) => {
            JsonRpcResponse::permission_denied(request.id.as_ref(), reason)
        }
        Err(DispatchError::KindDenied(kind)) => {
            JsonRpcResponse::kind_denied(request.id.as_ref(), crate::dispatch::kind_refusal(kind))
        }
        Err(DispatchError::Tool(crate::tools::ToolError::AuditUnavailable)) => {
            JsonRpcResponse::internal_error(
                request.id.as_ref(),
                crate::tools::ToolError::AuditUnavailable.agent_message(),
            )
        }
        Err(DispatchError::Tool(error)) => JsonRpcResponse::tool_failed(request.id.as_ref(), error),
    };
    json_rpc_response(if tools_list_changed {
        response.with_tools_list_changed()
    } else {
        response
    })
}

fn session_error_response(id: Option<&serde_json::Value>, error: SessionError) -> JsonRpcResponse {
    match error {
        SessionError::PrincipalLimit => {
            JsonRpcResponse::internal_error(id, "MCP bearer session limit reached")
        }
        SessionError::GlobalLimit => {
            JsonRpcResponse::internal_error(id, "MCP global session limit reached")
        }
        SessionError::Foreign => {
            JsonRpcResponse::internal_error(id, "MCP session belongs to a different bearer token")
        }
        SessionError::NotFound => {
            JsonRpcResponse::internal_error(id, "MCP session is invalid or expired")
        }
        SessionError::Randomness | SessionError::Unavailable => {
            JsonRpcResponse::internal_error(id, "MCP session state is unavailable")
        }
    }
}

fn initialize_result_for_journal(
    version: ProtocolVersion,
    journal_root: &Path,
    packaged: &[&'static str],
    resource_origin: Option<&str>,
) -> serde_json::Value {
    let output_language =
        solstone_core_journal_config::read_output_language_for(journal_root, packaged);
    initialize_result_with_context(version, output_language, resource_origin)
}

fn json_rpc_response(response: JsonRpcResponse) -> HttpResponse {
    match response.to_bytes() {
        Ok(body) => HttpResponse::json(200, "OK", body),
        Err(_) => HttpResponse::error(
            500,
            "Internal Server Error",
            "MCP response serialization failed",
        ),
    }
}

fn http_error_response(error: Http1Error) -> HttpResponse {
    match error {
        Http1Error::HeaderTimeout | Http1Error::BodyTimeout => {
            HttpResponse::error(408, "Request Timeout", "HTTP request deadline expired")
        }
        Http1Error::BodyTooLarge => HttpResponse::error(
            413,
            "Payload Too Large",
            &format!("HTTP request body exceeds {} KiB", MAX_BODY / 1024),
        ),
        Http1Error::UnsupportedRequest => HttpResponse::error(
            405,
            "Method Not Allowed",
            "HTTP/1.1 GET, HEAD, POST, DELETE, or OPTIONS",
        ),
        _ => HttpResponse::error(400, "Bad Request", "HTTP/1.1 request framing is invalid"),
    }
}

/// An async stream that serves already-read bytes before its underlying stream.
pub(crate) struct PrefixedStream<S> {
    inner: S,
    prefix: Vec<u8>,
    prefix_offset: usize,
}

impl<S> PrefixedStream<S> {
    pub(crate) fn new(inner: S, prefix: Vec<u8>) -> Self {
        Self {
            inner,
            prefix,
            prefix_offset: 0,
        }
    }
}

impl<S: AsyncRead + Unpin> AsyncRead for PrefixedStream<S> {
    fn poll_read(
        mut self: Pin<&mut Self>,
        context: &mut Context<'_>,
        read_buffer: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        let this = self.as_mut().get_mut();
        if this.prefix_offset < this.prefix.len() && read_buffer.remaining() > 0 {
            let count = read_buffer
                .remaining()
                .min(this.prefix.len() - this.prefix_offset);
            read_buffer.put_slice(&this.prefix[this.prefix_offset..this.prefix_offset + count]);
            this.prefix_offset += count;
            return Poll::Ready(Ok(()));
        }
        Pin::new(&mut this.inner).poll_read(context, read_buffer)
    }
}

impl<S: AsyncWrite + Unpin> AsyncWrite for PrefixedStream<S> {
    fn poll_write(
        mut self: Pin<&mut Self>,
        context: &mut Context<'_>,
        bytes: &[u8],
    ) -> Poll<io::Result<usize>> {
        Pin::new(&mut self.as_mut().get_mut().inner).poll_write(context, bytes)
    }

    fn poll_flush(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.as_mut().get_mut().inner).poll_flush(context)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.as_mut().get_mut().inner).poll_shutdown(context)
    }
}

#[cfg(test)]
fn seed_indexed_note(journal: &std::path::Path) {
    use std::fs;

    use rusqlite::params;

    let path = "20260831/default/123456_1/talents/brief.md";
    let source = journal.join("chronicle/20260831/default/123456_1");
    fs::create_dir_all(source.join("talents")).expect("fixture segment directory");
    fs::write(source.join("talents/brief.md"), "MCP fixture search needle")
        .expect("fixture source content");
    fs::write(source.join("talents/facets.json"), "[]").expect("fixture assignments");
    let connection =
        solstone_core_indexer_store::db::open_index(journal).expect("fixture index opens");
    connection
        .execute(
            "INSERT INTO chunks(content, path, day, facet, agent, stream, idx, time_bucket) VALUES (?1, ?2, '20260831', '', 'fixture', 'default', 0, '')",
            params!["MCP fixture search needle", path],
        )
        .expect("fixture chunk inserts");
    connection
        .execute(
            "REPLACE INTO index_build_state(id, schema_version, state, files_count, chunks_count) VALUES (1, 1, 'complete', 1, 1)",
            [],
        )
        .expect("fixture index completes");
    connection
        .execute(
            "INSERT INTO chunk_classification(path, category, basis, eligible, unclassified) VALUES (?1, 'transcripts', 'segment_assigned', 1, 0)",
            params![path],
        )
        .expect("fixture classification inserts");
    connection
        .execute(
            "REPLACE INTO chunk_classification_backfill(id, cursor, completed, stalled, stalled_path, resume_count) VALUES (1, '', 1, 0, NULL, 0)",
            [],
        )
        .expect("fixture classification completes");
}

#[cfg(all(test, feature = "full-tests"))]
mod tests {
    use std::fs;
    use std::io;
    use std::net::{Ipv4Addr, SocketAddr};
    use std::path::Path;
    use std::pin::Pin;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::task::{Context, Poll};

    use rcgen::{CertificateParams, KeyPair, PKCS_ECDSA_P256_SHA256};
    use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer, ServerName};
    use rustls::{ClientConfig, ClientConnection, RootCertStore, ServerConfig};
    use serde_json::{Value, json};
    use tokio::io::{AsyncRead, AsyncReadExt as _, AsyncWrite, AsyncWriteExt as _, ReadBuf};
    use tokio::net::{TcpListener, TcpStream};
    use tokio::sync::{Semaphore, watch};
    use tokio::task::JoinHandle;
    use tokio::time::{Duration, advance};
    use tokio_rustls::{TlsAcceptor, TlsConnector, client::TlsStream};

    use crate::oauth::OAuthRuntime;
    use crate::permits::{
        CONNECTION_PERMITS, connection_permit_pool, try_acquire_connection_permit,
    };
    use crate::session::SessionTable;
    use crate::tokens::TokenStore;

    use super::{ServerError, serve_with_permit_pool};

    const HOSTNAME: &str = "mcp.test";
    const VALID_PROXY_PREFACE: &[u8] = b"PROXY TCP4 198.51.100.12 127.0.0.1 4321 443\r\n";

    struct FragmentingStream<S> {
        inner: S,
        max_write: usize,
        write_count: Arc<AtomicUsize>,
    }

    impl<S: AsyncRead + Unpin> AsyncRead for FragmentingStream<S> {
        fn poll_read(
            mut self: Pin<&mut Self>,
            context: &mut Context<'_>,
            buffer: &mut ReadBuf<'_>,
        ) -> Poll<io::Result<()>> {
            Pin::new(&mut self.inner).poll_read(context, buffer)
        }
    }

    impl<S: AsyncWrite + Unpin> AsyncWrite for FragmentingStream<S> {
        fn poll_write(
            mut self: Pin<&mut Self>,
            context: &mut Context<'_>,
            buffer: &[u8],
        ) -> Poll<io::Result<usize>> {
            let max_write = self.max_write;
            match Pin::new(&mut self.inner)
                .poll_write(context, &buffer[..buffer.len().min(max_write)])
            {
                Poll::Ready(Ok(written)) => {
                    if written > 0 {
                        self.write_count.fetch_add(1, Ordering::Relaxed);
                    }
                    Poll::Ready(Ok(written))
                }
                other => other,
            }
        }

        fn poll_flush(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<io::Result<()>> {
            Pin::new(&mut self.inner).poll_flush(context)
        }

        fn poll_shutdown(
            mut self: Pin<&mut Self>,
            context: &mut Context<'_>,
        ) -> Poll<io::Result<()>> {
            Pin::new(&mut self.inner).poll_shutdown(context)
        }
    }

    struct CoalescingPrefaceStream<S> {
        inner: S,
        preface: Option<Vec<u8>>,
        pending_first_write: Option<(Vec<u8>, usize)>,
        coalesced: Arc<AtomicBool>,
    }

    impl<S: AsyncRead + Unpin> AsyncRead for CoalescingPrefaceStream<S> {
        fn poll_read(
            mut self: Pin<&mut Self>,
            context: &mut Context<'_>,
            buffer: &mut ReadBuf<'_>,
        ) -> Poll<io::Result<()>> {
            Pin::new(&mut self.inner).poll_read(context, buffer)
        }
    }

    impl<S: AsyncWrite + Unpin> AsyncWrite for CoalescingPrefaceStream<S> {
        fn poll_write(
            mut self: Pin<&mut Self>,
            context: &mut Context<'_>,
            buffer: &[u8],
        ) -> Poll<io::Result<usize>> {
            let Some((combined, handshake_len)) = self.pending_first_write.take().or_else(|| {
                self.preface.take().map(|mut preface| {
                    preface.extend_from_slice(buffer);
                    let handshake_len = buffer.len();
                    (preface, handshake_len)
                })
            }) else {
                return Pin::new(&mut self.inner).poll_write(context, buffer);
            };
            match Pin::new(&mut self.inner).poll_write(context, &combined) {
                Poll::Ready(Ok(written)) if written == combined.len() => {
                    self.coalesced.store(true, Ordering::Relaxed);
                    Poll::Ready(Ok(handshake_len))
                }
                Poll::Ready(Ok(_)) => Poll::Ready(Err(io::Error::other(
                    "fixture could not coalesce the PROXY preface and ClientHello",
                ))),
                Poll::Ready(Err(error)) => Poll::Ready(Err(error)),
                Poll::Pending => {
                    self.pending_first_write = Some((combined, handshake_len));
                    Poll::Pending
                }
            }
        }

        fn poll_flush(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<io::Result<()>> {
            Pin::new(&mut self.inner).poll_flush(context)
        }

        fn poll_shutdown(
            mut self: Pin<&mut Self>,
            context: &mut Context<'_>,
        ) -> Poll<io::Result<()>> {
            Pin::new(&mut self.inner).poll_shutdown(context)
        }
    }

    struct ServerHarness {
        address: SocketAddr,
        permits: std::sync::Arc<Semaphore>,
        shutdown: watch::Sender<bool>,
        task: JoinHandle<Result<(), ServerError>>,
        journal: tempfile::TempDir,
        oauth: Arc<OAuthRuntime>,
    }

    impl ServerHarness {
        async fn start(tls_config: std::sync::Arc<ServerConfig>) -> Self {
            let journal = tempfile::Builder::new()
                .prefix("solstone-mcp-server-")
                .tempdir_in(crate::test_scratch())
                .expect("fixture journal directory");
            Self::start_with_journal(tls_config, journal).await
        }

        async fn start_with_journal(
            tls_config: std::sync::Arc<ServerConfig>,
            journal: tempfile::TempDir,
        ) -> Self {
            Self::start_with_journal_override(tls_config, journal, None).await
        }

        async fn start_with_journal_override(
            tls_config: std::sync::Arc<ServerConfig>,
            journal: tempfile::TempDir,
            cimd: Option<(SocketAddr, std::sync::Arc<ClientConfig>)>,
        ) -> Self {
            let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
                .await
                .expect("fixture listener binds");
            let address = listener.local_addr().expect("fixture listener address");
            let permits = connection_permit_pool();
            let (shutdown, receiver) = watch::channel(false);
            let mut oauth = OAuthRuntime::new(journal.path(), format!("https://{HOSTNAME}"));
            if let Some((target, config)) = cimd {
                oauth = oauth.with_cimd_test_target(target, config);
            }
            let oauth = Arc::new(oauth);
            let task = tokio::spawn(serve_with_permit_pool(
                listener,
                tls_config,
                Arc::new(journal.path().to_path_buf()),
                Arc::clone(&oauth),
                receiver,
                Arc::new(SessionTable::new()),
                std::sync::Arc::clone(&permits),
            ));
            Self {
                address,
                permits,
                shutdown,
                task,
                journal,
                oauth,
            }
        }

        fn grant_permission(&self, connection_key: &str) {
            crate::permissions::PermissionStore::open(self.journal.path())
                .set_permission(
                    connection_key,
                    crate::permissions::ReadPermission::default_whole_journal(),
                )
                .expect("fixture grants read permission");
        }

        fn create_token(&self, label: &str) -> crate::tokens::CreatedToken {
            let store = TokenStore::open(self.journal.path());
            let created = store.create(label).expect("fixture creates bearer token");
            let verified = store
                .verify(&created.token)
                .expect("fixture verifies bearer token");
            self.grant_permission(&verified.id);
            created
        }

        fn create_unpermissioned_token(&self, label: &str) -> crate::tokens::CreatedToken {
            TokenStore::open(self.journal.path())
                .create(label)
                .expect("fixture creates bearer token")
        }

        async fn stop(self) -> tempfile::TempDir {
            self.shutdown.send(true).expect("server remains subscribed");
            self.task
                .await
                .expect("server task joins")
                .expect("server exits cleanly");
            self.journal
        }
    }

    fn tls_configs() -> (std::sync::Arc<ServerConfig>, std::sync::Arc<ClientConfig>) {
        tls_pair(HOSTNAME)
    }

    fn tls_pair(hostname: &str) -> (std::sync::Arc<ServerConfig>, std::sync::Arc<ClientConfig>) {
        let key_pair = KeyPair::generate_for(&PKCS_ECDSA_P256_SHA256).expect("fixture key");
        let certificate = CertificateParams::new(vec![hostname.to_owned()])
            .expect("fixture params")
            .self_signed(&key_pair)
            .expect("fixture certificate");
        let certificate = CertificateDer::from(certificate.der().to_vec());
        let private_key = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(key_pair.serialize_der()));
        let provider = std::sync::Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        let mut server = ServerConfig::builder_with_provider(std::sync::Arc::clone(&provider))
            .with_protocol_versions(&[&rustls::version::TLS13])
            .expect("provider supports TLS 1.3")
            .with_no_client_auth()
            .with_single_cert(vec![certificate.clone()], private_key)
            .expect("fixture server certificate");
        server.alpn_protocols = vec![b"http/1.1".to_vec()];

        let mut roots = RootCertStore::empty();
        roots.add(certificate).expect("fixture root");
        let mut client = ClientConfig::builder_with_provider(provider)
            .with_protocol_versions(&[&rustls::version::TLS13])
            .expect("provider supports TLS 1.3")
            .with_root_certificates(roots)
            .with_no_client_auth();
        client.alpn_protocols = vec![b"h2".to_vec(), b"http/1.1".to_vec()];
        (std::sync::Arc::new(server), std::sync::Arc::new(client))
    }

    fn untrusted_client_config() -> std::sync::Arc<ClientConfig> {
        let provider = std::sync::Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        let mut client = ClientConfig::builder_with_provider(provider)
            .with_protocol_versions(&[&rustls::version::TLS13])
            .expect("provider supports TLS 1.3")
            .with_root_certificates(RootCertStore::empty())
            .with_no_client_auth();
        client.alpn_protocols = vec![b"http/1.1".to_vec()];
        std::sync::Arc::new(client)
    }

    async fn connect_tls(
        address: SocketAddr,
        client_config: std::sync::Arc<ClientConfig>,
    ) -> TlsStream<TcpStream> {
        let mut socket = TcpStream::connect(address).await.expect("client connects");
        socket
            .write_all(VALID_PROXY_PREFACE)
            .await
            .expect("client sends PROXY preface");
        let name = ServerName::try_from(HOSTNAME.to_owned()).expect("fixture server name");
        TlsConnector::from(client_config)
            .connect(name, socket)
            .await
            .expect("TLS handshake completes")
    }

    async fn connect_tls_with_fragmented_client_hello(
        address: SocketAddr,
        client_config: std::sync::Arc<ClientConfig>,
    ) -> (TlsStream<FragmentingStream<TcpStream>>, Arc<AtomicUsize>) {
        let mut socket = TcpStream::connect(address).await.expect("client connects");
        socket
            .write_all(VALID_PROXY_PREFACE)
            .await
            .expect("client sends PROXY preface");
        socket.flush().await.expect("client flushes PROXY preface");
        let writes = Arc::new(AtomicUsize::new(0));
        let stream = FragmentingStream {
            inner: socket,
            max_write: 16,
            write_count: Arc::clone(&writes),
        };
        let name = ServerName::try_from(HOSTNAME.to_owned()).expect("fixture server name");
        let client = TlsConnector::from(client_config)
            .connect(name, stream)
            .await
            .expect("fragmented TLS handshake completes");
        (client, writes)
    }

    async fn connect_tls_with_coalesced_proxy_preface(
        address: SocketAddr,
        client_config: std::sync::Arc<ClientConfig>,
    ) -> (
        TlsStream<CoalescingPrefaceStream<TcpStream>>,
        Arc<AtomicBool>,
    ) {
        let socket = TcpStream::connect(address).await.expect("client connects");
        let coalesced = Arc::new(AtomicBool::new(false));
        let stream = CoalescingPrefaceStream {
            inner: socket,
            preface: Some(VALID_PROXY_PREFACE.to_vec()),
            pending_first_write: None,
            coalesced: Arc::clone(&coalesced),
        };
        let name = ServerName::try_from(HOSTNAME.to_owned()).expect("fixture server name");
        let client = TlsConnector::from(client_config)
            .connect(name, stream)
            .await
            .expect("coalesced TLS handshake completes");
        (client, coalesced)
    }

    async fn wait_for_permits(pool: &Semaphore, expected: usize) {
        for _ in 0..100 {
            if pool.available_permits() == expected {
                return;
            }
            tokio::task::yield_now().await;
        }
        panic!("connection permits did not return to expected capacity");
    }

    async fn send_and_confirm_close(address: SocketAddr, bytes: &[u8]) {
        let mut socket = TcpStream::connect(address).await.expect("client connects");
        socket.write_all(bytes).await.expect("client sends bytes");
        socket.shutdown().await.expect("client closes write half");
        let mut response = [0_u8; 1];
        match socket.read(&mut response).await {
            Ok(0) => {}
            Err(error) if error.kind() == std::io::ErrorKind::ConnectionReset => {}
            result => panic!("expected the connection to close before TLS, got {result:?}"),
        }
    }

    async fn post_json<S>(client: &mut TlsStream<S>, token: &str, request: Value) -> Value
    where
        S: AsyncRead + AsyncWrite + Unpin,
    {
        post_json_with_headers(client, token, request, &[]).await.0
    }

    async fn post_json_with_headers<S>(
        client: &mut TlsStream<S>,
        token: &str,
        request: Value,
        headers: &[(&str, &str)],
    ) -> (Value, String)
    where
        S: AsyncRead + AsyncWrite + Unpin,
    {
        let (status, body, head) =
            post_json_response_with_headers(client, token, request, headers).await;
        assert_eq!(status, 200, "MCP request succeeds: {head}");
        (
            serde_json::from_slice(&body).expect("successful response is JSON"),
            head,
        )
    }

    async fn post_json_response_with_headers<S>(
        client: &mut TlsStream<S>,
        token: &str,
        request: Value,
        headers: &[(&str, &str)],
    ) -> (u16, Vec<u8>, String)
    where
        S: AsyncRead + AsyncWrite + Unpin,
    {
        let body = serde_json::to_vec(&request).expect("fixture JSON request");
        let headers = headers
            .iter()
            .map(|(name, value)| format!("{name}: {value}\r\n"))
            .collect::<String>();
        let request = format!(
            "POST /mcp HTTP/1.1\r\nHost: {HOSTNAME}\r\nAuthorization: Bearer {token}\r\nContent-Type: application/json\r\n{headers}Content-Length: {}\r\n\r\n",
            body.len(),
        );
        client
            .write_all(request.as_bytes())
            .await
            .expect("client writes request headers");
        client
            .write_all(&body)
            .await
            .expect("client writes request body");
        client
            .flush()
            .await
            .expect("client flushes complete request");
        let mut head = Vec::new();
        loop {
            let mut byte = [0_u8; 1];
            client
                .read_exact(&mut byte)
                .await
                .expect("client reads response headers");
            head.push(byte[0]);
            if head.ends_with(b"\r\n\r\n") {
                break;
            }
        }
        let head = String::from_utf8(head).expect("response headers are text");
        let status = head
            .split_whitespace()
            .nth(1)
            .expect("response has status")
            .parse::<u16>()
            .expect("response status is numeric");
        let length = head
            .lines()
            .find_map(|line| line.strip_prefix("Content-Length: "))
            .expect("response has content length")
            .parse::<usize>()
            .expect("response length is numeric");
        let mut body = vec![0_u8; length];
        client
            .read_exact(&mut body)
            .await
            .expect("client reads response body");
        (status, body, head)
    }

    fn www_authenticate(head: &str) -> Option<&str> {
        head.lines()
            .find_map(|line| line.strip_prefix("WWW-Authenticate: "))
    }

    async fn exchange_http<S>(client: &mut TlsStream<S>, request: &str) -> (u16, Vec<u8>, String)
    where
        S: AsyncRead + AsyncWrite + Unpin,
    {
        client
            .write_all(request.as_bytes())
            .await
            .expect("client writes request");
        client
            .flush()
            .await
            .expect("client flushes complete request");
        let mut head = Vec::new();
        loop {
            let mut byte = [0_u8; 1];
            client
                .read_exact(&mut byte)
                .await
                .expect("client reads response headers");
            head.push(byte[0]);
            if head.ends_with(b"\r\n\r\n") {
                break;
            }
        }
        let head = String::from_utf8(head).expect("response headers are text");
        let status = head
            .split_whitespace()
            .nth(1)
            .expect("response has status")
            .parse::<u16>()
            .expect("response status is numeric");
        let length = head
            .lines()
            .find_map(|line| line.strip_prefix("Content-Length: "))
            .expect("response has content length")
            .parse::<usize>()
            .expect("response length is numeric");
        let mut body = vec![0_u8; length];
        client
            .read_exact(&mut body)
            .await
            .expect("client reads response body");
        (status, body, head)
    }

    fn session_id(headers: &str) -> String {
        headers
            .lines()
            .find_map(|line| line.strip_prefix("Mcp-Session-Id: "))
            .expect("initialize response has MCP session ID")
            .to_owned()
    }

    fn audit_record_count(journal: &Path) -> usize {
        let chronicle = journal.join("chronicle");
        if !chronicle.exists() {
            return 0;
        }
        fs::read_dir(chronicle)
            .expect("audit day exists")
            .flat_map(|day| {
                fs::read_dir(day.expect("day entry").path().join("mcp.agent"))
                    .ok()
                    .into_iter()
                    .flatten()
            })
            .filter(|entry| {
                entry
                    .as_ref()
                    .expect("audit segment")
                    .path()
                    .join("interaction.json")
                    .is_file()
            })
            .count()
    }

    fn raw_client_hello(client_config: std::sync::Arc<ClientConfig>) -> Vec<u8> {
        let name = ServerName::try_from(HOSTNAME.to_owned()).expect("fixture server name");
        let mut connection = ClientConnection::new(client_config, name).expect("fixture client");
        let mut bytes = Vec::new();
        connection
            .write_tls(&mut bytes)
            .expect("fixture ClientHello serializes");
        bytes
    }

    fn snapshot_tree(root: &Path) -> Vec<(String, Option<Vec<u8>>)> {
        fn visit(root: &Path, directory: &Path, snapshot: &mut Vec<(String, Option<Vec<u8>>)>) {
            let entries = fs::read_dir(directory).expect("snapshot directory reads");
            for entry in entries {
                let entry = entry.expect("snapshot directory entry");
                let path = entry.path();
                let relative = path
                    .strip_prefix(root)
                    .expect("snapshot path stays rooted")
                    .display()
                    .to_string();
                if entry.file_type().expect("snapshot file type").is_dir() {
                    snapshot.push((relative, None));
                    visit(root, &path, snapshot);
                } else {
                    snapshot.push((relative, Some(fs::read(path).expect("snapshot file bytes"))));
                }
            }
        }

        let mut snapshot = Vec::new();
        visit(root, root, &mut snapshot);
        snapshot.sort_by(|left, right| left.0.cmp(&right.0));
        snapshot
    }

    #[tokio::test]
    async fn valid_proxy_preface_completes_tls_with_http11_only() {
        let (server_config, client_config) = tls_configs();
        assert_eq!(server_config.alpn_protocols, vec![b"http/1.1".to_vec()]);
        let server = ServerHarness::start(server_config).await;

        let mut client = connect_tls(server.address, client_config).await;
        assert_eq!(
            client.get_ref().1.alpn_protocol(),
            Some(b"http/1.1".as_slice())
        );
        client.shutdown().await.expect("client closes TLS");
        drop(client);
        wait_for_permits(&server.permits, CONNECTION_PERMITS).await;
        server.stop().await;
    }

    #[tokio::test]
    async fn missing_malformed_and_overlong_prefaces_close_before_tls() {
        let (server_config, client_config) = tls_configs();
        let server = ServerHarness::start(server_config).await;

        send_and_confirm_close(server.address, &raw_client_hello(client_config)).await;
        send_and_confirm_close(
            server.address,
            b"BROXY TCP4 198.51.100.12 127.0.0.1 4321 443\r\n",
        )
        .await;
        send_and_confirm_close(server.address, &[b'x'; 108]).await;
        wait_for_permits(&server.permits, CONNECTION_PERMITS).await;
        server.stop().await;
    }

    #[tokio::test(start_paused = true)]
    async fn proxy_preface_deadline_is_absolute_despite_slow_progress() {
        let (server_config, _) = tls_configs();
        let server = ServerHarness::start(server_config).await;
        let mut client = TcpStream::connect(server.address)
            .await
            .expect("client connects");

        client.write_all(b"P").await.expect("client sends byte");
        tokio::task::yield_now().await;
        advance(Duration::from_secs(1)).await;
        client.write_all(b"R").await.expect("client makes progress");
        tokio::task::yield_now().await;
        advance(Duration::from_secs(1)).await;
        tokio::task::yield_now().await;

        let mut response = [0_u8; 1];
        assert_eq!(client.read(&mut response).await.expect("client reads"), 0);
        wait_for_permits(&server.permits, CONNECTION_PERMITS).await;
        server.stop().await;
    }

    #[tokio::test(start_paused = true)]
    async fn tls_handshake_deadline_releases_the_connection_permit() {
        let (server_config, _) = tls_configs();
        let server = ServerHarness::start(server_config).await;
        let mut client = TcpStream::connect(server.address)
            .await
            .expect("client connects");
        client
            .write_all(VALID_PROXY_PREFACE)
            .await
            .expect("client sends PROXY preface");
        tokio::task::yield_now().await;
        advance(Duration::from_secs(5)).await;
        tokio::task::yield_now().await;

        let mut response = [0_u8; 1];
        assert_eq!(client.read(&mut response).await.expect("client reads"), 0);
        wait_for_permits(&server.permits, CONNECTION_PERMITS).await;
        server.stop().await;
    }

    #[tokio::test]
    async fn server_shutdown_closes_accepted_preface_and_handshake_connections() {
        for send_preface in [false, true] {
            let (server_config, _) = tls_configs();
            let server = ServerHarness::start(server_config).await;
            let permits = Arc::clone(&server.permits);
            let mut socket = TcpStream::connect(server.address).await.unwrap();
            if send_preface {
                socket.write_all(VALID_PROXY_PREFACE).await.unwrap();
            }
            wait_for_permits(&permits, CONNECTION_PERMITS - 1).await;
            tokio::time::timeout(Duration::from_secs(1), server.stop())
                .await
                .expect("shutdown does not wait for handshake deadlines");
            assert_eq!(permits.available_permits(), CONNECTION_PERMITS);
            let mut byte = [0];
            match tokio::time::timeout(Duration::from_secs(1), socket.read(&mut byte))
                .await
                .unwrap()
            {
                Ok(count) => assert_eq!(count, 0),
                Err(error) => assert!(matches!(
                    error.kind(),
                    io::ErrorKind::ConnectionReset | io::ErrorKind::UnexpectedEof
                )),
            }
        }
    }

    #[tokio::test]
    async fn each_connection_exit_path_releases_its_permit() {
        let (server_config, client_config) = tls_configs();
        let server = ServerHarness::start(server_config).await;

        send_and_confirm_close(
            server.address,
            b"BROXY TCP4 198.51.100.12 127.0.0.1 4321 443\r\n",
        )
        .await;
        wait_for_permits(&server.permits, CONNECTION_PERMITS).await;

        let mut socket = TcpStream::connect(server.address)
            .await
            .expect("client connects");
        socket
            .write_all(VALID_PROXY_PREFACE)
            .await
            .expect("client sends PROXY preface");
        let name = ServerName::try_from(HOSTNAME.to_owned()).expect("fixture server name");
        assert!(
            TlsConnector::from(untrusted_client_config())
                .connect(name, socket)
                .await
                .is_err()
        );
        wait_for_permits(&server.permits, CONNECTION_PERMITS).await;

        let mut client = connect_tls(server.address, client_config).await;
        client.shutdown().await.expect("client closes TLS");
        drop(client);
        wait_for_permits(&server.permits, CONNECTION_PERMITS).await;
        server.stop().await;
    }

    #[tokio::test]
    async fn task_cancellation_releases_an_owned_connection_permit() {
        let (server_config, _) = tls_configs();
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
            .await
            .expect("fixture listener binds");
        let address = listener.local_addr().expect("fixture listener address");
        let client = TcpStream::connect(address).await.expect("client connects");
        let (socket, _) = listener.accept().await.expect("listener accepts client");
        let permits = connection_permit_pool();
        let permit = try_acquire_connection_permit(&permits).expect("connection is admitted");
        let (_, shutdown) = watch::channel(false);
        let journal = tempfile::Builder::new()
            .prefix("solstone-mcp-server-")
            .tempdir_in(crate::test_scratch())
            .expect("fixture journal directory");
        let oauth = Arc::new(OAuthRuntime::new(
            journal.path(),
            format!("https://{HOSTNAME}"),
        ));
        let task = tokio::spawn(async move {
            let _permit = permit;
            let _ = super::handle_connection(
                socket,
                server_config,
                Arc::new(journal.path().to_path_buf()),
                oauth,
                Arc::new(SessionTable::new()),
                shutdown,
            )
            .await;
        });
        tokio::task::yield_now().await;
        assert_eq!(permits.available_permits(), CONNECTION_PERMITS - 1);
        task.abort();
        assert!(
            task.await
                .expect_err("task cancellation is reported")
                .is_cancelled()
        );
        wait_for_permits(&permits, CONNECTION_PERMITS).await;
        drop(client);
    }

    #[tokio::test]
    async fn admitted_search_and_fetch_calls_each_publish_an_admission_and_an_outcome() {
        let (server_config, client_config) = tls_configs();
        let server = ServerHarness::start(server_config).await;
        super::seed_indexed_note(server.journal.path());
        let listener = solstone_core_callosum::test_fixture::OneShotListener::bind(
            server.journal.path().join("health/callosum.sock"),
        );
        let token = server.create_token("audit-agent");
        let mut client = connect_tls(server.address, client_config).await;

        let search = post_json(
            &mut client,
            &token.token,
            json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "tools/call",
                "params": {"name": "search", "arguments": {"query": "needle", "limit": 1}}
            }),
        )
        .await;
        let reference = search["result"]["structuredContent"]["results"][0]["reference"]
            .as_str()
            .expect("search returns reference");
        let fetch = post_json(
            &mut client,
            &token.token,
            json!({
                "jsonrpc": "2.0",
                "id": 2,
                "method": "tools/call",
                "params": {"name": "fetch", "arguments": {"reference": reference}}
            }),
        )
        .await;
        assert_eq!(
            fetch["result"]["structuredContent"]["text"],
            "MCP fixture search needle"
        );
        client.shutdown().await.expect("client closes TLS");
        drop(client);

        let segments = fs::read_dir(server.journal.path().join("chronicle"))
            .expect("audit day exists")
            .filter_map(|day| fs::read_dir(day.ok()?.path().join("mcp.agent")).ok())
            .flatten()
            .map(|entry| entry.expect("audit segment").path())
            .collect::<Vec<_>>();
        assert_eq!(segments.len(), 2);
        let mut names = segments
            .iter()
            .map(|segment| {
                let record: Value = serde_json::from_slice(
                    &fs::read(segment.join("interaction.json")).expect("audit record"),
                )
                .expect("audit record is JSON");
                // The admission is closed at schema 3: identity, time, tool,
                // connection and the request — ⛔ no results and no response.
                assert_eq!(record.as_object().expect("record object").len(), 6);
                assert_eq!(record["schema"], 3);
                assert!(record["connection"].as_str().is_some());
                // 🔒 The query is recorded. It is the owner's right to know what
                // was asked of their own memory.
                let arguments = &record["request"]["arguments"];
                assert_eq!(record["request"]["permission"]["generation"], 1);
                assert_eq!(record["request"]["permission"]["scope"], "whole_journal");
                let outcome: Value = serde_json::from_slice(
                    &fs::read(segment.join("outcome.json")).expect("outcome sibling"),
                )
                .expect("outcome is JSON");
                assert_eq!(outcome["outcome"], "served");
                // ⛔ The shape of the result, never the result: a reference and
                // a digest, with no journal text anywhere in the record.
                assert_eq!(outcome["result"]["count"], 1);
                assert_eq!(outcome["result"]["targets"].as_array().unwrap().len(), 1);
                assert_eq!(
                    outcome["result"]["digest"].as_str().expect("digest").len(),
                    64
                );
                let serialized = format!("{record}{outcome}");
                assert!(
                    !serialized.contains("MCP fixture search needle"),
                    "the audit record carried journal content"
                );
                let tool = record["tool_name"].as_str().expect("closed tool name");
                if tool == "search" {
                    assert_eq!(arguments["query"], "needle");
                    assert_eq!(arguments["limit"], 1);
                } else {
                    // ⛔ The opaque reference itself is never recorded: it is a
                    // process-local capability whose bytes tell an owner nothing.
                    assert_eq!(
                        arguments["reference"].as_str().expect("fingerprint").len(),
                        16
                    );
                    assert_ne!(arguments["reference"], reference);
                }
                tool.to_owned()
            })
            .collect::<Vec<_>>();
        names.sort();
        assert_eq!(names, ["fetch", "search"]);
        let mut events = listener.finish(2);
        let mut expected = segments.iter().map(|segment| {
            json!({
                "tract": "observe",
                "event": "observed",
                "day": segment.parent().unwrap().parent().unwrap().file_name().unwrap().to_str().unwrap(),
                "stream": "mcp.agent",
                "segment": segment.file_name().unwrap().to_str().unwrap(),
            })
        }).collect::<Vec<_>>();
        events.sort_by_key(Value::to_string);
        expected.sort_by_key(Value::to_string);
        assert_eq!(events, expected);
        wait_for_permits(&server.permits, CONNECTION_PERMITS).await;
        server.stop().await;
    }

    #[tokio::test]
    async fn ac29_probe_and_wire_prepare_the_same_list_facets_value() {
        let (server_config, client_config) = tls_configs();
        let server = ServerHarness::start(server_config).await;
        fs::create_dir_all(server.journal.path().join("facets")).unwrap();
        let token = server.create_token("probe-wire-agent");
        let connection = TokenStore::open(server.journal.path())
            .verify(&token.token)
            .unwrap()
            .id;
        let probe = crate::run_mcp_probe(
            server.journal.path(),
            &connection,
            "list_facets",
            &json!({}),
        )
        .unwrap();

        let mut client = connect_tls(server.address, client_config).await;
        let wire = post_json(
            &mut client,
            &token.token,
            json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "tools/call",
                "params": {"name": "list_facets", "arguments": {}}
            }),
        )
        .await;
        assert_eq!(probe, wire["result"]["structuredContent"]);
        client.shutdown().await.unwrap();
        drop(client);
        server.stop().await;
    }

    fn seed_two_facets(journal: &Path) -> (String, String) {
        let alpha = "123e4567-e89b-42d3-a456-426614174000";
        let beta = "123e4567-e89b-42d3-a456-426614174001";
        for (name, id, title) in [("alpha", alpha, "Alpha"), ("beta", beta, "Beta")] {
            let directory = journal.join("facets").join(name);
            fs::create_dir_all(&directory).expect("fixture facet directory");
            fs::write(
                directory.join("facet.json"),
                json!({"id": id, "title": title, "description": "fixture"}).to_string(),
            )
            .expect("fixture facet declaration");
        }
        (alpha.to_owned(), beta.to_owned())
    }

    fn assert_tools_without_read_grant(list: &Value) {
        let names = list["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .map(|tool| tool["name"].as_str().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(names, ["save_memory", "recall_memory"]);
    }

    fn advertised_facets(list: &Value, tool: &str) -> Vec<String> {
        list["result"]["tools"]
            .as_array()
            .expect("tool list")
            .iter()
            .find(|entry| entry["name"] == tool)
            .expect("tool is advertised")["inputSchema"]["properties"]["facet"]["enum"]
            .as_array()
            .map(|values| {
                values
                    .iter()
                    .map(|value| value.as_str().expect("facet id").to_owned())
                    .collect()
            })
            .unwrap_or_default()
    }

    #[tokio::test]
    async fn a_connections_tool_schema_enumerates_only_the_facets_it_can_use() {
        let (server_config, client_config) = tls_configs();
        let server = ServerHarness::start(server_config).await;
        let (alpha, beta) = seed_two_facets(server.journal.path());
        let token = server.create_token("schema-agent");
        let verified = TokenStore::open(server.journal.path())
            .verify(&token.token)
            .expect("verifies token");
        let mut client = connect_tls(server.address, client_config).await;

        // Whole-journal: both facets, because both are already reachable
        // through `list_facets` with this grant.
        let wide = post_json(
            &mut client,
            &token.token,
            json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"}),
        )
        .await;
        let mut wide_facets = advertised_facets(&wide, "search");
        wide_facets.sort();
        assert_eq!(wide_facets, [alpha.clone(), beta.clone()]);

        // Narrow to one facet: the schema names that one and not the other.
        crate::permissions::PermissionStore::open(server.journal.path())
            .set_permission(
                &verified.id,
                crate::permissions::ReadPermission {
                    categories: vec!["transcripts".to_owned()],
                    scope: crate::permissions::ReadScope::Facets {
                        ids: vec![alpha.clone()],
                    },
                },
            )
            .expect("fixture narrows the grant");
        let narrow = post_json(
            &mut client,
            &token.token,
            json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"}),
        )
        .await;
        assert_eq!(
            advertised_facets(&narrow, "search"),
            std::slice::from_ref(&alpha)
        );
        // The category axis narrows with it, and the entity tools vanish.
        let names = narrow["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .map(|tool| tool["name"].as_str().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(
            names,
            [
                "save_memory",
                "recall_memory",
                "list_facets",
                "search",
                "fetch",
                "list_transcripts",
                "get_transcript",
            ]
        );
        assert_eq!(
            narrow["result"]["tools"]
                .as_array()
                .unwrap()
                .iter()
                .find(|tool| tool["name"] == "search")
                .unwrap()["inputSchema"]["properties"]["kind"]["anyOf"][0]["enum"],
            json!(["transcripts"])
        );
        // ⛔ Discovery still carries no journal content: identifiers, not titles.
        assert!(!narrow.to_string().contains("Alpha"));
        assert!(!narrow.to_string().contains(&beta));

        drop(client);
        wait_for_permits(&server.permits, CONNECTION_PERMITS).await;
        server.stop().await;
    }

    #[tokio::test]
    async fn narrowing_a_grant_mid_session_tells_the_client_its_tool_list_changed() {
        let (server_config, client_config) = tls_configs();
        let server = ServerHarness::start(server_config).await;
        super::seed_indexed_note(server.journal.path());
        let (alpha, _) = seed_two_facets(server.journal.path());
        let token = server.create_token("stale-schema-agent");
        let verified = TokenStore::open(server.journal.path())
            .verify(&token.token)
            .expect("verifies token");
        let mut client = connect_tls(server.address, client_config).await;

        let (_, headers) = post_json_with_headers(
            &mut client,
            &token.token,
            json!({"jsonrpc": "2.0", "id": 1, "method": "initialize"}),
            &[],
        )
        .await;
        let session = session_id(&headers);
        let list = post_json_with_headers(
            &mut client,
            &token.token,
            json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"}),
            &[("Mcp-Session-Id", &session)],
        )
        .await
        .0;
        assert_eq!(list["result"]["tools"].as_array().unwrap().len(), 12);

        // Control: while the grant has not moved, nothing is flagged.
        let fresh = post_json_with_headers(
            &mut client,
            &token.token,
            json!({
                "jsonrpc": "2.0", "id": 3, "method": "tools/call",
                "params": {"name": "search", "arguments": {"query": "needle"}},
            }),
            &[("Mcp-Session-Id", &session)],
        )
        .await
        .0;
        assert!(fresh["result"]["_meta"].is_null());

        crate::permissions::PermissionStore::open(server.journal.path())
            .set_permission(
                &verified.id,
                crate::permissions::ReadPermission {
                    categories: vec!["transcripts".to_owned()],
                    scope: crate::permissions::ReadScope::Facets {
                        ids: vec![alpha.clone()],
                    },
                },
            )
            .expect("fixture narrows the grant");

        // The client is still holding the wide schema. Its next call names a
        // facet it can no longer use — the exact confusion directive 3 exists
        // to remove — and the refusal now says the tool list moved.
        let refused = post_json_with_headers(
            &mut client,
            &token.token,
            json!({
                "jsonrpc": "2.0", "id": 4, "method": "tools/call",
                "params": {
                    "name": "search",
                    "arguments": {"query": "needle", "facet": "123e4567-e89b-42d3-a456-426614174001"},
                },
            }),
            &[("Mcp-Session-Id", &session)],
        )
        .await
        .0;
        assert_eq!(refused["error"]["code"], -32001);
        // ⚠ The reason itself stays closed — the owner's log is where the two
        // refusals differ — while the staleness hint is about this connection's
        // own grant, which it could re-derive from `tools/list` anyway.
        assert_eq!(refused["error"]["data"]["reason"], "no_permission");
        assert_eq!(refused["error"]["data"]["tools_list_changed"], true);

        // A success after the change carries the same hint out of band, in
        // `_meta`, leaving `structuredContent` untouched.
        let served = post_json_with_headers(
            &mut client,
            &token.token,
            json!({
                "jsonrpc": "2.0", "id": 5, "method": "tools/call",
                "params": {"name": "list_facets", "arguments": {}},
            }),
            &[("Mcp-Session-Id", &session)],
        )
        .await
        .0;
        assert_eq!(served["result"]["_meta"]["tools_list_changed"], true);
        assert!(served["result"]["structuredContent"]["facets"].is_array());
        assert!(served["result"]["structuredContent"].get("_meta").is_none());

        // Re-listing clears it: the client now holds the current schema.
        post_json_with_headers(
            &mut client,
            &token.token,
            json!({"jsonrpc": "2.0", "id": 6, "method": "tools/list"}),
            &[("Mcp-Session-Id", &session)],
        )
        .await;
        let after = post_json_with_headers(
            &mut client,
            &token.token,
            json!({
                "jsonrpc": "2.0", "id": 7, "method": "tools/call",
                "params": {"name": "list_facets", "arguments": {}},
            }),
            &[("Mcp-Session-Id", &session)],
        )
        .await
        .0;
        assert!(after["result"]["_meta"].is_null());

        // ⚠ The mirror case, which a single `Option` would silently miss: a
        // session served a list without a read grant is holding a
        // stale schema the moment one is granted.
        let unpermissioned = server.create_unpermissioned_token("late-grant-agent");
        let (_, unpermissioned_headers) = post_json_with_headers(
            &mut client,
            &unpermissioned.token,
            json!({"jsonrpc": "2.0", "id": 9, "method": "initialize"}),
            &[],
        )
        .await;
        let late_session = session_id(&unpermissioned_headers);
        let before_grant = post_json_with_headers(
            &mut client,
            &unpermissioned.token,
            json!({"jsonrpc": "2.0", "id": 10, "method": "tools/list"}),
            &[("Mcp-Session-Id", &late_session)],
        )
        .await
        .0;
        assert_tools_without_read_grant(&before_grant);
        let late_verified = TokenStore::open(server.journal.path())
            .verify(&unpermissioned.token)
            .expect("verifies token");
        server.grant_permission(&late_verified.id);
        let granted = post_json_with_headers(
            &mut client,
            &unpermissioned.token,
            json!({
                "jsonrpc": "2.0", "id": 11, "method": "tools/call",
                "params": {"name": "list_facets", "arguments": {}},
            }),
            &[("Mcp-Session-Id", &late_session)],
        )
        .await
        .0;
        assert_eq!(granted["result"]["_meta"]["tools_list_changed"], true);

        // ⛔ `listChanged` stays unadvertised: there is no server→client stream
        // to deliver `notifications/tools/list_changed` over at this revision.
        let initialize = post_json(
            &mut client,
            &token.token,
            json!({"jsonrpc": "2.0", "id": 8, "method": "initialize"}),
        )
        .await;
        assert_eq!(
            initialize["result"]["capabilities"],
            json!({"tools": {}, "resources": {}})
        );

        drop(client);
        wait_for_permits(&server.permits, CONNECTION_PERMITS).await;
        server.stop().await;
    }

    #[tokio::test]
    async fn fragmented_and_coalesced_tls_client_hellos_support_the_read_only_mcp_flow() {
        let (server_config, client_config) = tls_configs();
        let server = ServerHarness::start(server_config).await;
        super::seed_indexed_note(server.journal.path());
        let token = server.create_token("full-flow-agent");

        let (mut client, fragmented_writes) =
            connect_tls_with_fragmented_client_hello(server.address, Arc::clone(&client_config))
                .await;
        assert!(
            fragmented_writes.load(Ordering::Relaxed) >= 3,
            "the ClientHello must be split across multiple socket writes"
        );
        assert_eq!(
            client.get_ref().1.alpn_protocol(),
            Some(b"http/1.1".as_slice())
        );

        let (_, headers) = post_json_with_headers(
            &mut client,
            &token.token,
            json!({"jsonrpc": "2.0", "id": 1, "method": "initialize"}),
            &[],
        )
        .await;
        let session = session_id(&headers);
        let list = post_json_with_headers(
            &mut client,
            &token.token,
            json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"}),
            &[("Mcp-Session-Id", &session)],
        )
        .await
        .0;
        assert_eq!(list["result"]["tools"].as_array().unwrap().len(), 12);
        let search = post_json_with_headers(
            &mut client,
            &token.token,
            json!({
                "jsonrpc": "2.0",
                "id": 3,
                "method": "tools/call",
                "params": {"name": "search", "arguments": {"query": "needle", "limit": 10}},
            }),
            &[("Mcp-Session-Id", &session)],
        )
        .await
        .0;
        let reference = search["result"]["structuredContent"]["results"][0]["reference"]
            .as_str()
            .expect("search returns opaque reference");
        assert!(!reference.contains("brief"));
        let fetch = post_json_with_headers(
            &mut client,
            &token.token,
            json!({
                "jsonrpc": "2.0",
                "id": 4,
                "method": "tools/call",
                "params": {"name": "fetch", "arguments": {"reference": reference}},
            }),
            &[("Mcp-Session-Id", &session)],
        )
        .await
        .0;
        assert_eq!(
            fetch["result"]["structuredContent"],
            json!({
                "title": "journal entry from 20260831",
                "date": "20260831",
                "text": "MCP fixture search needle",
                "content_kind": "facets",
                "source": "source unknown"
            })
        );
        client.shutdown().await.expect("client closes TLS");
        drop(client);

        let (mut coalesced_client, coalesced) =
            connect_tls_with_coalesced_proxy_preface(server.address, client_config).await;
        assert!(
            coalesced.load(Ordering::Relaxed),
            "the PROXY preface and ClientHello must share the first socket write"
        );
        let (_, coalesced_headers) = post_json_with_headers(
            &mut coalesced_client,
            &token.token,
            json!({"jsonrpc": "2.0", "id": 5, "method": "initialize"}),
            &[],
        )
        .await;
        assert!(!session_id(&coalesced_headers).is_empty());
        coalesced_client
            .shutdown()
            .await
            .expect("control client closes TLS");
        drop(coalesced_client);

        assert_eq!(audit_record_count(server.journal.path()), 2);
        wait_for_permits(&server.permits, CONNECTION_PERMITS).await;
        server.stop().await;
    }

    #[tokio::test]
    async fn tool_calls_are_contained_to_the_server_journal_root() {
        let (server_config, client_config) = tls_configs();
        let server = ServerHarness::start(server_config).await;
        super::seed_indexed_note(server.journal.path());

        let journal_b = tempfile::tempdir().expect("second fixture journal");
        super::seed_indexed_note(journal_b.path());
        let before_b = snapshot_tree(journal_b.path());

        let token = server.create_token("containment-agent");
        let mut client = connect_tls(server.address, client_config).await;
        let search = post_json(
            &mut client,
            &token.token,
            json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "tools/call",
                "params": {"name": "search", "arguments": {"query": "needle", "limit": 10}}
            }),
        )
        .await;
        let reference = search["result"]["structuredContent"]["results"][0]["reference"]
            .as_str()
            .expect("search returns opaque reference");
        let fetch = post_json(
            &mut client,
            &token.token,
            json!({
                "jsonrpc": "2.0",
                "id": 2,
                "method": "tools/call",
                "params": {"name": "fetch", "arguments": {"reference": reference}}
            }),
        )
        .await;
        assert_eq!(
            fetch["result"]["structuredContent"],
            json!({
                "title": "journal entry from 20260831",
                "date": "20260831",
                "text": "MCP fixture search needle",
                "content_kind": "facets",
                "source": "source unknown"
            })
        );
        client.shutdown().await.expect("client closes TLS");
        drop(client);

        assert_eq!(snapshot_tree(journal_b.path()), before_b);
        let records = fs::read_dir(server.journal.path().join("chronicle"))
            .expect("audit day exists")
            .filter_map(|day| fs::read_dir(day.ok()?.path().join("mcp.agent")).ok())
            .flatten()
            .filter(|entry| {
                entry
                    .as_ref()
                    .expect("audit segment")
                    .path()
                    .join("interaction.json")
                    .is_file()
            })
            .count();
        assert_eq!(records, 2);
        wait_for_permits(&server.permits, CONNECTION_PERMITS).await;
        server.stop().await;
    }

    #[tokio::test]
    async fn revoked_bearer_rejects_an_existing_session_before_tool_dispatch() {
        let (server_config, client_config) = tls_configs();
        let server = ServerHarness::start(server_config).await;
        let token = server.create_token("revoked-session-agent");
        let mut client = connect_tls(server.address, client_config).await;
        let (_, headers) = post_json_with_headers(
            &mut client,
            &token.token,
            json!({"jsonrpc": "2.0", "id": 1, "method": "initialize"}),
            &[],
        )
        .await;
        let session = session_id(&headers);

        TokenStore::open(server.journal.path())
            .revoke("revoked-session-agent")
            .expect("fixture revokes bearer");
        let (status, body, head) = post_json_response_with_headers(
            &mut client,
            &token.token,
            json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"}),
            &[("Mcp-Session-Id", &session)],
        )
        .await;
        assert_eq!(status, 401);
        assert_eq!(body, b"Bearer token is invalid or revoked");
        assert_eq!(
            www_authenticate(&head),
            Some(
                "Bearer realm=\"mcp\", resource_metadata=\"https://mcp.test/.well-known/oauth-protected-resource\""
            )
        );
        assert!(!server.journal.path().join("chronicle").exists());

        drop(client);
        wait_for_permits(&server.permits, CONNECTION_PERMITS).await;
        server.stop().await;
    }

    #[tokio::test]
    async fn oauth_discovery_and_unauthenticated_mcp_use_the_connection_pool() {
        let (server_config, client_config) = tls_configs();
        let server = ServerHarness::start(server_config).await;
        let origin = server.oauth.fixed_resource_origin().to_string();
        let mut client = connect_tls(server.address, Arc::clone(&client_config)).await;

        let (status, body, _) = exchange_http(
            &mut client,
            &format!(
                "GET /.well-known/oauth-protected-resource HTTP/1.1\r\nHost: {HOSTNAME}\r\n\r\n"
            ),
        )
        .await;
        assert_eq!(status, 200);
        assert_eq!(
            serde_json::from_slice::<Value>(&body).expect("protected resource JSON"),
            json!({
                "resource": format!("{origin}/mcp"),
                "authorization_servers": [origin],
                "bearer_methods_supported": ["header"],
            })
        );

        let (status, body, _) = exchange_http(
            &mut client,
            &format!(
                "GET /.well-known/oauth-authorization-server HTTP/1.1\r\nHost: {HOSTNAME}\r\n\r\n"
            ),
        )
        .await;
        assert_eq!(status, 200);
        assert_eq!(
            serde_json::from_slice::<Value>(&body).expect("authorization server JSON"),
            json!({
                "issuer": origin,
                "authorization_endpoint": format!("{origin}/authorize"),
                "token_endpoint": format!("{origin}/token"),
                "registration_endpoint": format!("{origin}/register"),
                "response_types_supported": ["code"],
                "grant_types_supported": ["authorization_code", "refresh_token"],
                "code_challenge_methods_supported": ["S256"],
                "token_endpoint_auth_methods_supported": ["none"],
                "authorization_response_iss_parameter_supported": true,
                "client_id_metadata_document_supported": true,
            })
        );
        drop(client);

        let expected_challenge = format!(
            "Bearer realm=\"mcp\", resource_metadata=\"{origin}/.well-known/oauth-protected-resource\""
        );
        let mut client = connect_tls(server.address, Arc::clone(&client_config)).await;
        let (status, _, head) = exchange_http(
            &mut client,
            &format!("POST /mcp HTTP/1.1\r\nHost: {HOSTNAME}\r\nContent-Type: application/json\r\nContent-Length: 2\r\n\r\n{{}}"),
        )
        .await;
        assert_eq!(status, 401);
        assert_eq!(www_authenticate(&head), Some(expected_challenge.as_str()));
        drop(client);

        let mut client = connect_tls(server.address, client_config).await;
        let (status, _, head) = exchange_http(
            &mut client,
            &format!("GET /mcp HTTP/1.1\r\nHost: {HOSTNAME}\r\n\r\n"),
        )
        .await;
        assert_eq!(status, 401);
        assert_eq!(www_authenticate(&head), Some(expected_challenge.as_str()));
        drop(client);

        wait_for_permits(&server.permits, CONNECTION_PERMITS).await;
        server.stop().await;
    }

    const CIMD_HOST: &str = "cimd.test";
    const CIMD_URL: &str = "https://cimd.test/cimd.json";
    const OAUTH_REDIRECT: &str = "http://127.0.0.1/callback";
    const OAUTH_VERIFIER: &str =
        "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-._~";

    fn pkce_challenge() -> String {
        use base64::Engine as _;
        use sha2::{Digest, Sha256};
        base64::engine::general_purpose::URL_SAFE_NO_PAD
            .encode(Sha256::digest(OAUTH_VERIFIER.as_bytes()))
    }

    fn location_param(location: &str, name: &str) -> String {
        let query = location.split_once('?').expect("redirect has query").1;
        let prefix = format!("{name}=");
        query
            .split('&')
            .find_map(|piece| piece.strip_prefix(&prefix))
            .expect("parameter present")
            .to_owned()
    }

    fn hidden_transaction_id(body: &str) -> String {
        let marker = "name=\"transaction_id\" value=\"";
        let start = body.find(marker).expect("hidden transaction_id") + marker.len();
        let end = start + body[start..].find('"').expect("value terminator");
        body[start..end].to_owned()
    }

    async fn spawn_cimd_fixture() -> (
        SocketAddr,
        std::sync::Arc<ClientConfig>,
        tokio::task::JoinHandle<()>,
    ) {
        let (server_config, client_config) = tls_pair(CIMD_HOST);
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
            .await
            .expect("CIMD fixture binds");
        let address = listener.local_addr().expect("CIMD fixture address");
        let json_body = format!(
            r#"{{"client_id":"{CIMD_URL}","redirect_uris":["{OAUTH_REDIRECT}"],"client_name":"fixture"}}"#
        );
        let response = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{json_body}",
            json_body.len()
        );
        let handle = tokio::spawn(async move {
            let acceptor = TlsAcceptor::from(server_config);
            loop {
                let Ok((socket, _)) = listener.accept().await else {
                    break;
                };
                let acceptor = acceptor.clone();
                let response = response.clone();
                tokio::spawn(async move {
                    let Ok(mut stream) = acceptor.accept(socket).await else {
                        return;
                    };
                    let mut head = Vec::new();
                    loop {
                        let mut byte = [0_u8; 1];
                        if stream.read_exact(&mut byte).await.is_err() {
                            return;
                        }
                        head.push(byte[0]);
                        if head.ends_with(b"\r\n\r\n") {
                            break;
                        }
                        if head.len() > 8192 {
                            return;
                        }
                    }
                    let _ = stream.write_all(response.as_bytes()).await;
                    let _ = stream.shutdown().await;
                });
            }
        });
        (address, client_config, handle)
    }

    async fn oauth_form(
        client: &mut TlsStream<TcpStream>,
        target: &str,
        body: &str,
    ) -> (u16, Vec<u8>, String) {
        exchange_http(
            client,
            &format!(
                "POST {target} HTTP/1.1\r\nHost: {HOSTNAME}\r\nContent-Type: application/x-www-form-urlencoded\r\nContent-Length: {}\r\n\r\n{body}",
                body.len()
            ),
        )
        .await
    }

    struct OauthNowGuard;

    impl Drop for OauthNowGuard {
        fn drop(&mut self) {
            crate::oauth::store::set_test_now(None);
        }
    }

    fn memory_call(name: &str, arguments: Value) -> Value {
        json!({"jsonrpc":"2.0", "id":70, "method":"tools/call", "params":{"name":name,"arguments":arguments}})
    }

    fn memory_result(response: &Value) -> &Value {
        assert!(
            response.get("error").is_none(),
            "memory call must be a tool result"
        );
        assert_ne!(response["result"]["isError"], true);
        let structured = &response["result"]["structuredContent"];
        let text: Value =
            serde_json::from_str(response["result"]["content"][0]["text"].as_str().unwrap())
                .unwrap();
        assert_eq!(
            &text, structured,
            "both representations preserve the same whole result"
        );
        structured
    }

    async fn exercise_memory_postures(
        server: &ServerHarness,
        client: &mut TlsStream<TcpStream>,
        token: &str,
        identity: &str,
    ) {
        use crate::permissions::{PermissionStore, ReadPermission, ReadScope};
        let store = PermissionStore::open(server.journal.path());
        let permission_file = server.journal.path().join("mcp-endpoint/permissions.json");
        for posture in 0..5 {
            match posture {
                0 => {
                    store.remove_connection(identity).unwrap();
                }
                1 => {
                    store
                        .set_permission(
                            identity,
                            ReadPermission {
                                categories: Vec::new(),
                                scope: ReadScope::WholeJournal,
                            },
                        )
                        .unwrap();
                }
                2 => {
                    store
                        .set_permission(
                            identity,
                            ReadPermission {
                                categories: vec!["transcripts".into()],
                                scope: ReadScope::Facets {
                                    ids: vec!["not-this-source".into()],
                                },
                            },
                        )
                        .unwrap();
                }
                3 => {
                    store
                        .set_permission(
                            identity,
                            ReadPermission {
                                categories: vec!["notes".into()],
                                scope: ReadScope::WholeJournal,
                            },
                        )
                        .unwrap();
                }
                4 => fs::write(&permission_file, b"malformed permission ledger").unwrap(),
                _ => unreachable!(),
            }
            let advertised = post_json(
                client,
                token,
                json!({"jsonrpc":"2.0","id":1,"method":"tools/list"}),
            )
            .await;
            let names = advertised["result"]["tools"].as_array().unwrap();
            for name in ["save_memory", "recall_memory"] {
                assert!(names.iter().any(|tool| tool["name"] == name));
            }
            let operation = format!("posture-{posture}");
            let saved = post_json(
                client,
                token,
                memory_call(
                    "save_memory",
                    json!({"operation_id":operation,"content":"posture original exact"}),
                ),
            )
            .await;
            assert_eq!(memory_result(&saved)["status"], "stored");
            assert_eq!(memory_result(&saved)["own_recall"], "ready");
            assert_eq!(memory_result(&saved)["ordinary_readable"], posture == 3);
            assert_eq!(
                memory_result(&saved)["origin"]["source_key"],
                solstone_core_format::agent_memory::SourceKey::from_verified_id(identity).as_str()
            );
            let recalled = post_json(
                client,
                token,
                memory_call("recall_memory", json!({"limit":20})),
            )
            .await;
            assert_eq!(memory_result(&recalled)["complete"], true);
            assert_eq!(
                memory_result(&recalled)["notes"].as_array().unwrap().len(),
                posture + 1
            );
            assert!(
                memory_result(&recalled)["notes"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .all(|note| note["content"] == "posture original exact")
            );
            let replay = post_json(
                client,
                token,
                memory_call(
                    "save_memory",
                    json!({"operation_id":operation,"content":"posture original exact"}),
                ),
            )
            .await;
            let receipt = memory_result(&replay);
            assert_eq!(receipt["status"], "replayed");
            assert_eq!(receipt["own_recall"], "ready");
            assert_eq!(receipt["ordinary_readable"], posture == 3);
        }
        fs::remove_file(permission_file).unwrap();
        server.grant_permission(identity);
    }

    #[tokio::test]
    async fn memory_bearer_wire_postures_identity_cursor_and_revocation() {
        use crate::permissions::PermissionStore;
        let (server_config, client_config) = tls_configs();
        let server = ServerHarness::start(server_config).await;
        let token = server.create_unpermissioned_token("same label");
        let token_store = TokenStore::open(server.journal.path());
        let verified = token_store.verify(&token.token).unwrap();
        let mut client = connect_tls(server.address, Arc::clone(&client_config)).await;
        solstone_core_indexer_store::scan::scan_journal(server.journal.path(), true).unwrap();
        exercise_memory_postures(&server, &mut client, &token.token, &verified.id).await;
        token_store
            .rename_by_id(
                verified.id.strip_prefix("bearer:").unwrap(),
                "renamed agent",
            )
            .unwrap();
        let other = server.create_unpermissioned_token("same label");
        let other_saved = post_json(
            &mut client,
            &other.token,
            memory_call(
                "save_memory",
                json!({"operation_id":"posture-0","content":"other private original"}),
            ),
        )
        .await;
        assert_ne!(
            memory_result(&other_saved)["origin"]["source_key"],
            solstone_core_format::agent_memory::SourceKey::from_verified_id(&verified.id).as_str()
        );
        solstone_core_indexer_store::scan::scan_journal(server.journal.path(), true).unwrap();
        let first = post_json(
            &mut client,
            &token.token,
            memory_call("recall_memory", json!({"limit":1})),
        )
        .await;
        let cursor = memory_result(&first)["continuation"]
            .as_str()
            .unwrap()
            .to_owned();
        let permission_file = server.journal.path().join("mcp-endpoint/permissions.json");
        PermissionStore::open(server.journal.path())
            .remove_connection(&verified.id)
            .unwrap();
        fs::write(&permission_file, b"malformed permission ledger").unwrap();
        let continued = post_json(
            &mut client,
            &token.token,
            memory_call("recall_memory", json!({"limit":20,"continuation":cursor})),
        )
        .await;
        assert_eq!(
            memory_result(&continued)["notes"].as_array().unwrap().len(),
            4
        );
        assert!(
            memory_result(&continued)["notes"]
                .as_array()
                .unwrap()
                .iter()
                .all(|note| note["content"] == "posture original exact")
        );
        let wrong_identity = post_json(
            &mut client,
            &other.token,
            memory_call("recall_memory", json!({"continuation":cursor})),
        )
        .await;
        assert_eq!(
            memory_result(&wrong_identity)["reason"],
            "memory_recall_cursor_invalid"
        );
        assert_eq!(memory_result(&wrong_identity)["complete"], false);
        for (tool, args) in [
            (
                "save_memory",
                json!({"operation_id":"forbidden","content":"redirect","source":"other"}),
            ),
            ("recall_memory", json!({"source_key":"other"})),
            (
                "save_memory",
                json!({"operation_id":"bad","content":"x".repeat(32769)}),
            ),
        ] {
            let invalid = post_json(&mut client, &token.token, memory_call(tool, args)).await;
            assert_eq!(invalid["error"]["code"], -32602);
        }
        let activity = crate::activity::read_activity(
            server.journal.path(),
            &crate::activity::ActivityQuery {
                tool: Some(solstone_core_mcp_audit::ToolName::RecallMemory),
                limit: 100,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(activity.entries.len(), 8);
        assert!(
            activity.entries.iter().all(|entry| entry
                .request
                .as_ref()
                .unwrap()
                .permission
                .is_none())
        );
        let audit_text = serde_json::to_string(
            &activity
                .entries
                .iter()
                .map(|entry| &entry.request)
                .collect::<Vec<_>>(),
        )
        .unwrap();
        assert!(
            !audit_text.contains("posture original exact") && !audit_text.contains(&token.token)
        );
        token_store
            .revoke_by_id(verified.id.strip_prefix("bearer:").unwrap())
            .unwrap();
        let (status, _, _) = post_json_response_with_headers(
            &mut client,
            &token.token,
            memory_call(
                "save_memory",
                json!({"operation_id":"revoked","content":"blocked"}),
            ),
            &[],
        )
        .await;
        assert_eq!(status, 401);
        drop(client);
        server.stop().await;
    }

    #[tokio::test]
    async fn memory_wire_exact_escaped_limits_both_framings_and_whole_page() {
        let (server_config, client_config) = tls_configs();
        let server = ServerHarness::start(server_config).await;
        let token = server.create_unpermissioned_token("bounded note");
        let mut client = connect_tls(server.address, Arc::clone(&client_config)).await;
        let text = "\0".repeat(32768);
        let unit = "🪨\0\r\n\"\\# note\n";
        let mut mixed = unit.repeat(32768 / unit.len());
        mixed.push_str(&"x".repeat(32768 - mixed.len()));
        assert_eq!(mixed.len(), 32768);
        for (operation, content, chunked) in [
            ("escaped-length", &text, false),
            ("escaped-chunked", &text, true),
            ("mixed", &mixed, true),
        ] {
            let request = memory_call(
                "save_memory",
                json!({"operation_id":operation,"content":content}),
            );
            let (status, bytes, _) = if chunked {
                let body = serde_json::to_string(&request).unwrap();
                let request = format!(
                    "POST /mcp HTTP/1.1\r\nHost: {HOSTNAME}\r\nAuthorization: Bearer {}\r\nContent-Type: application/json\r\nTransfer-Encoding: chunked\r\n\r\n{:x}\r\n{}\r\n0\r\n\r\n",
                    token.token,
                    body.len(),
                    body
                );
                exchange_http(&mut client, &request).await
            } else {
                post_json_response_with_headers(&mut client, &token.token, request, &[]).await
            };
            assert_eq!(
                status,
                200,
                "operation={operation} chunked={chunked} response={}",
                String::from_utf8_lossy(&bytes)
            );
            assert_eq!(
                memory_result(&serde_json::from_slice::<Value>(&bytes).unwrap())["byte_count"],
                32768
            );
        }
        solstone_core_indexer_store::scan::scan_journal(server.journal.path(), true).unwrap();
        let (status, bytes, _) = post_json_response_with_headers(
            &mut client,
            &token.token,
            memory_call("recall_memory", json!({"limit":20})),
            &[],
        )
        .await;
        assert_eq!(status, 200);
        assert!(bytes.len() <= 1024 * 1024);
        let value: Value = serde_json::from_slice(&bytes).unwrap();
        let result = memory_result(&value);
        let notes = result["notes"].as_array().unwrap();
        assert_eq!(notes.len(), 2);
        assert_eq!(
            notes
                .iter()
                .map(|note| note["content"].as_str().unwrap().len())
                .sum::<usize>(),
            65536
        );
        assert!(notes.iter().all(|note| {
            [text.as_str(), mixed.as_str()].contains(&note["content"].as_str().unwrap())
        }));
        assert!(result["continuation"].is_string());
        let replay = post_json(
            &mut client,
            &token.token,
            memory_call("recall_memory", json!({"limit":20})),
        )
        .await;
        assert_ne!(
            memory_result(&replay)["continuation"],
            result["continuation"],
            "the token is sealed afresh on every call"
        );
        let recalls = crate::activity::read_activity(
            server.journal.path(),
            &crate::activity::ActivityQuery {
                tool: Some(solstone_core_mcp_audit::ToolName::RecallMemory),
                limit: 100,
                ..Default::default()
            },
        )
        .unwrap();
        let digests = recalls
            .entries
            .iter()
            .map(|entry| entry.result.as_ref().unwrap().digest.as_str())
            .collect::<Vec<_>>();
        assert_eq!(digests.len(), 2);
        assert_eq!(
            digests[0], digests[1],
            "a replay of the same page records the same digest"
        );
        let next = post_json(
            &mut client,
            &token.token,
            memory_call(
                "recall_memory",
                json!({"continuation":result["continuation"]}),
            ),
        )
        .await;
        assert_eq!(memory_result(&next)["notes"].as_array().unwrap().len(), 1);
        let mut request = memory_call("recall_memory", json!({}));
        request["id"] = json!("x".repeat(1025));
        let invalid = post_json(&mut client, &token.token, request).await;
        assert!(invalid.get("error").is_some());
        drop(client);
        server.stop().await;
    }

    #[tokio::test]
    async fn memory_wire_final_receipt_faults_retry_deletion_and_missing_terminal() {
        use crate::memory_tools::faults::{self, Fault};
        let (server_config, client_config) = tls_configs();
        let server = ServerHarness::start(server_config).await;
        let token = server.create_token("fault original");
        let verified = TokenStore::open(server.journal.path())
            .verify(&token.token)
            .unwrap();
        crate::permissions::PermissionStore::open(server.journal.path())
            .set_permission(
                &verified.id,
                crate::permissions::ReadPermission {
                    categories: vec!["notes".into()],
                    scope: crate::permissions::ReadScope::WholeJournal,
                },
            )
            .unwrap();
        let mut client = connect_tls(server.address, Arc::clone(&client_config)).await;
        faults::set(server.journal.path(), Fault::Preparation);
        let call = memory_call(
            "save_memory",
            json!({"operation_id":"prepare","content":"committed secret original"}),
        );
        let failed = post_json(&mut client, &token.token, call.clone()).await;
        assert_eq!(memory_result(&failed)["status"], "uncertain_retry");
        let page = crate::activity::read_activity(
            server.journal.path(),
            &crate::activity::ActivityQuery {
                limit: 100,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(page.entries.len(), 1);
        assert_eq!(
            page.entries[0].outcome,
            crate::activity::RecordedOutcome::Error
        );
        let retry = post_json(&mut client, &token.token, call.clone()).await;
        assert_eq!(memory_result(&retry)["status"], "replayed");
        solstone_core_indexer_store::scan::scan_journal(server.journal.path(), true).unwrap();
        faults::set(server.journal.path(), Fault::RevokeRead);
        let changed_grant = post_json(&mut client, &token.token, call.clone()).await;
        assert_eq!(memory_result(&changed_grant)["status"], "uncertain_retry");
        let retry = post_json(&mut client, &token.token, call.clone()).await;
        assert_eq!(memory_result(&retry)["ordinary_readable"], false);
        faults::set(server.journal.path(), Fault::Delete);
        let deleted_mid_receipt = post_json(&mut client, &token.token, call.clone()).await;
        assert_eq!(
            memory_result(&deleted_mid_receipt)["status"],
            "uncertain_retry"
        );
        let deleted = post_json(&mut client, &token.token, call).await;
        assert_eq!(memory_result(&deleted)["status"], "deleted");
        faults::set(server.journal.path(), Fault::Terminal);
        let call = memory_call(
            "save_memory",
            json!({"operation_id":"terminal","content":"second secret original"}),
        );
        let failed = post_json(&mut client, &token.token, call.clone()).await;
        assert_eq!(memory_result(&failed)["status"], "uncertain_retry");
        let page = crate::activity::read_activity(
            server.journal.path(),
            &crate::activity::ActivityQuery {
                limit: 100,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(page.entries.len(), 7);
        assert_eq!(
            page.entries[0].outcome,
            crate::activity::RecordedOutcome::Uncertain
        );
        let retry = post_json(&mut client, &token.token, call).await;
        assert_eq!(memory_result(&retry)["status"], "replayed");
        solstone_core_indexer_store::scan::scan_journal(server.journal.path(), true).unwrap();
        faults::set(server.journal.path(), Fault::Terminal);
        let recall = post_json(
            &mut client,
            &token.token,
            memory_call("recall_memory", json!({})),
        )
        .await;
        assert_eq!(
            recall["error"]["data"]["reason"],
            "memory_audit_unavailable"
        );
        assert!(recall["result"]["structuredContent"].is_null());
        let page = crate::activity::read_activity(
            server.journal.path(),
            &crate::activity::ActivityQuery {
                limit: 100,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(page.entries.len(), 9);
        assert_eq!(
            page.entries[0].outcome,
            crate::activity::RecordedOutcome::Uncertain
        );
        for entry in &page.entries {
            let text =
                serde_json::to_string(&json!({"request":entry.request,"result":entry.result}))
                    .unwrap();
            assert!(!text.contains("secret original") && !text.contains(&token.token));
        }
        drop(client);
        server.stop().await;
    }

    #[tokio::test]
    async fn memory_wire_owner_day_restart_and_immutable_notifications() {
        use solstone_core_callosum::test_fixture::OneShotListener;
        let (server_config, client_config) = tls_configs();
        let server = ServerHarness::start(Arc::clone(&server_config)).await;
        fs::create_dir_all(server.journal.path().join("config")).unwrap();
        fs::write(
            server.journal.path().join("config/journal.json"),
            json!({"identity":{"timezone":"Pacific/Honolulu"},"think":{"enabled":false}})
                .to_string(),
        )
        .unwrap();
        solstone_core_indexer_store::scan::scan_journal(server.journal.path(), false).unwrap();
        crate::memory_tools::faults::set_now(
            server.journal.path(),
            "2026-09-01T00:30:00Z".parse::<jiff::Timestamp>().unwrap(),
        );
        let token = server.create_unpermissioned_token("immutable original");
        let listener = OneShotListener::bind(server.journal.path().join("health/callosum.sock"));
        let mut client = connect_tls(server.address, Arc::clone(&client_config)).await;
        let call = memory_call(
            "save_memory",
            json!({"operation_id":"zone","content":"immutable day original"}),
        );
        let saved = post_json(&mut client, &token.token, call.clone()).await;
        let coordinate = memory_result(&saved)["coordinate"].clone();
        assert_eq!(coordinate["day"], "20260831");
        let notifications = listener.finish(1);
        assert_eq!(notifications[0]["tract"], "observe");
        assert_eq!(notifications[0]["day"], coordinate["day"]);
        assert_eq!(
            solstone_core_indexer_store::todo::inspect(server.journal.path())
                .unwrap()
                .keys,
            [format!(
                "{}/{}/{}/note.txt",
                coordinate["day"].as_str().unwrap(),
                coordinate["stream"].as_str().unwrap(),
                coordinate["segment"].as_str().unwrap()
            )]
        );
        let activity = crate::activity::read_activity(
            server.journal.path(),
            &crate::activity::ActivityQuery {
                limit: 10,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(activity.entries[0].day, "20260831");
        drop(client);
        let journal = server.stop().await;
        fs::write(
            journal.path().join("config/journal.json"),
            json!({"identity":{"timezone":"Asia/Tokyo"}}).to_string(),
        )
        .unwrap();
        let server = ServerHarness::start_with_journal(server_config, journal).await;
        let listener = OneShotListener::bind(server.journal.path().join("health/callosum.sock"));
        let mut client = connect_tls(server.address, Arc::clone(&client_config)).await;
        let replay = post_json(&mut client, &token.token, call).await;
        assert_eq!(memory_result(&replay)["status"], "replayed");
        assert_eq!(memory_result(&replay)["coordinate"], coordinate);
        let notifications = listener.finish(1);
        assert_eq!(notifications[0]["day"], coordinate["day"]);
        solstone_core_indexer_store::todo::drain(server.journal.path(), Default::default())
            .unwrap();
        let recall = post_json(
            &mut client,
            &token.token,
            memory_call("recall_memory", json!({"day":"20260831"})),
        )
        .await;
        assert_eq!(
            memory_result(&recall)["notes"][0]["content"],
            "immutable day original"
        );
        drop(client);
        server.stop().await;
    }

    #[tokio::test]
    async fn memory_wire_index_states_and_admission_before_original_mutation() {
        let (server_config, client_config) = tls_configs();
        let server = ServerHarness::start(Arc::clone(&server_config)).await;
        let token = server.create_unpermissioned_token("index states");
        solstone_core_indexer_store::scan::scan_journal(server.journal.path(), true).unwrap();
        let mut client = connect_tls(server.address, Arc::clone(&client_config)).await;
        let empty = post_json(
            &mut client,
            &token.token,
            memory_call("recall_memory", json!({})),
        )
        .await;
        assert_eq!(memory_result(&empty)["complete"], true);
        assert_eq!(memory_result(&empty)["notes"], json!([]));
        assert!(!server.journal.path().join("streams").exists());
        let call = memory_call(
            "save_memory",
            json!({"operation_id":"original","content":"exact live original"}),
        );
        let saved = post_json(&mut client, &token.token, call.clone()).await;
        let coordinate = memory_result(&saved)["coordinate"].clone();
        let note_dir = server
            .journal
            .path()
            .join("chronicle")
            .join(coordinate["day"].as_str().unwrap())
            .join(coordinate["stream"].as_str().unwrap())
            .join(coordinate["segment"].as_str().unwrap());
        let conflict = post_json(
            &mut client,
            &token.token,
            memory_call(
                "save_memory",
                json!({"operation_id":"original","content":"changed bytes"}),
            ),
        )
        .await;
        assert_eq!(
            conflict["error"]["data"]["reason"],
            "memory_operation_conflict"
        );
        assert!(
            conflict["error"]["message"]
                .as_str()
                .is_some_and(|message| message.contains("operation_id")),
            "{conflict}"
        );
        assert_eq!(
            fs::read(note_dir.join("note.txt")).unwrap(),
            b"exact live original"
        );
        solstone_core_indexer_store::scan::scan_journal(server.journal.path(), true).unwrap();
        let ready = fs::read(note_dir.join("ready.json")).unwrap();
        fs::remove_file(note_dir.join("ready.json")).unwrap();
        let unready = post_json(
            &mut client,
            &token.token,
            memory_call("recall_memory", json!({})),
        )
        .await;
        assert_eq!(memory_result(&unready)["complete"], false);
        assert_eq!(memory_result(&unready)["notes"], json!([]));
        fs::write(note_dir.join("ready.json"), ready).unwrap();
        solstone_core_indexer_store::scan::scan_journal(server.journal.path(), false).unwrap();
        let live = post_json(
            &mut client,
            &token.token,
            memory_call("recall_memory", json!({})),
        )
        .await;
        assert_eq!(
            memory_result(&live)["notes"][0]["content"],
            "exact live original"
        );
        let database = solstone_core_indexer_store::db::db_path(server.journal.path());
        let backup = database.with_extension("test-backup");
        fs::rename(&database, &backup).unwrap();
        fs::write(&database, b"corrupt sqlite file").unwrap();
        let corrupt = post_json(
            &mut client,
            &token.token,
            memory_call("recall_memory", json!({})),
        )
        .await;
        assert_eq!(memory_result(&corrupt)["complete"], false);
        assert_eq!(
            memory_result(&corrupt)["reason"],
            "memory_index_unavailable"
        );
        let replay = post_json(&mut client, &token.token, call).await;
        assert_eq!(memory_result(&replay)["status"], "replayed");
        assert_eq!(memory_result(&replay)["own_recall"], "unavailable");
        fs::remove_file(&database).unwrap();
        fs::rename(backup, database).unwrap();
        let target = solstone_core_retention::receipt::Target {
            day: coordinate["day"].as_str().unwrap().into(),
            stream: coordinate["stream"].as_str().unwrap().into(),
            dir: coordinate["segment"].as_str().unwrap().into(),
        };
        let removed = solstone_core_retention::door::remove_segments(
            server.journal.path(),
            &[target],
            &solstone_core_time::utc_rfc3339(jiff::Timestamp::now()),
            solstone_core_retention::tombstone::RemovalReason::OwnerSegmentDelete,
            "journal-owner",
        );
        assert!(removed.removed_paths().next().is_some());
        let deleted = post_json(
            &mut client,
            &token.token,
            memory_call("recall_memory", json!({})),
        )
        .await;
        assert_eq!(memory_result(&deleted)["notes"], json!([]));
        drop(client);
        server.stop().await;

        let server = ServerHarness::start(server_config).await;
        let token = server.create_unpermissioned_token("admission failure");
        fs::write(
            server.journal.path().join("chronicle"),
            b"occupied admission namespace",
        )
        .unwrap();
        let mut client = connect_tls(server.address, client_config).await;
        let denied = post_json(
            &mut client,
            &token.token,
            memory_call(
                "save_memory",
                json!({"operation_id":"blocked","content":"must not be written"}),
            ),
        )
        .await;
        assert_eq!(denied["error"]["data"]["reason"], "memory_save_unavailable");
        assert!(!server.journal.path().join("config/agent-memory").exists());
        assert!(
            !fs::read_dir(server.journal.path().join("streams"))
                .unwrap()
                .any(|entry| {
                    entry
                        .unwrap()
                        .path()
                        .extension()
                        .is_some_and(|extension| extension == "json")
                })
        );
        assert_eq!(
            fs::read(server.journal.path().join("chronicle")).unwrap(),
            b"occupied admission namespace"
        );
        drop(client);
        server.stop().await;
    }

    #[tokio::test]
    async fn memory_wire_keyed_supersede_active_default_history_and_bounded_ready() {
        let (server_config, client_config) = tls_configs();
        let server = ServerHarness::start(server_config).await;
        let writer = server.create_unpermissioned_token("primary agent");
        let other = server.create_unpermissioned_token("other agent");
        let reader = server.create_token("ordinary reader");
        let reader_verified = TokenStore::open(server.journal.path())
            .verify(&reader.token)
            .unwrap();
        crate::permissions::PermissionStore::open(server.journal.path())
            .set_permission(
                &reader_verified.id,
                crate::permissions::ReadPermission {
                    categories: vec!["notes".into()],
                    scope: crate::permissions::ReadScope::WholeJournal,
                },
            )
            .unwrap();
        solstone_core_indexer_store::scan::scan_journal(server.journal.path(), true).unwrap();
        let mut client = connect_tls(server.address, Arc::clone(&client_config)).await;

        // Each save gets its own second. Saves sharing a second share a candidate
        // segment key, whose random-walk deconfliction can land a later note on an
        // earlier key, and recall lists newest first by segment path.
        let journal_path = server.journal.path().to_path_buf();
        let base_now = "2026-09-01T12:00:00Z".parse::<jiff::Timestamp>().unwrap();
        let save_at = |second: i64| {
            crate::memory_tools::faults::set_now(
                &journal_path,
                base_now + jiff::SignedDuration::from_secs(second),
            );
        };

        // Unkeyed legacy-shaped note: immediately own_recall: "ready" without manual scan.
        save_at(0);
        let unkeyed = post_json(
            &mut client,
            &writer.token,
            memory_call(
                "save_memory",
                json!({"operation_id":"legacy-note","content":"standing legacy memory"}),
            ),
        )
        .await;
        let unkeyed_result = memory_result(&unkeyed);
        assert_eq!(unkeyed_result["status"], "stored");
        assert_eq!(unkeyed_result["own_recall"], "ready");
        assert!(unkeyed_result.get("key").is_none());
        assert!(unkeyed_result["origin"].get("key").is_none());

        // Keyed v1: immediately own_recall: "ready" and immediately recallable by key.
        save_at(1);
        let v1 = post_json(
            &mut client,
            &writer.token,
            memory_call(
                "save_memory",
                json!({
                    "operation_id":"promises-v1",
                    "key":"promises-2025-open",
                    "content":"promises v1 kemp open alpha"
                }),
            ),
        )
        .await;
        let v1_result = memory_result(&v1);
        assert_eq!(v1_result["status"], "stored");
        assert_eq!(v1_result["own_recall"], "ready");
        assert_eq!(v1_result["key"], "promises-2025-open");
        assert_eq!(v1_result["origin"]["key"], "promises-2025-open");

        let v1_replay = post_json(
            &mut client,
            &writer.token,
            memory_call(
                "save_memory",
                json!({
                    "operation_id":"promises-v1",
                    "key":"promises-2025-open",
                    "content":"promises v1 kemp open alpha"
                }),
            ),
        )
        .await;
        assert_eq!(memory_result(&v1_replay)["status"], "replayed");
        assert_eq!(memory_result(&v1_replay)["key"], "promises-2025-open");

        for conflicting in [
            json!({"operation_id":"promises-v1","key":"promises-2025-open","content":"changed content"}),
            json!({"operation_id":"promises-v1","content":"promises v1 kemp open alpha"}),
            json!({"operation_id":"promises-v1","key":"other-slot","content":"promises v1 kemp open alpha"}),
        ] {
            let conflict = post_json(
                &mut client,
                &writer.token,
                memory_call("save_memory", conflicting),
            )
            .await;
            assert_eq!(
                conflict["error"]["data"]["reason"],
                "memory_operation_conflict"
            );
        }

        for invalid_args in [
            json!({"operation_id":"bad-key-1","key":"has space","content":"note"}),
            json!({"operation_id":"bad-key-2","key":"","content":"note"}),
            json!({"operation_id":"bad-key-3","key":null,"content":"note"}),
        ] {
            let invalid = post_json(
                &mut client,
                &writer.token,
                memory_call("save_memory", invalid_args),
            )
            .await;
            assert_eq!(invalid["error"]["code"], -32602);
        }

        // Keyed v2 supersedes v1 on the same (source_key, key), immediately ready.
        save_at(2);
        let v2 = post_json(
            &mut client,
            &writer.token,
            memory_call(
                "save_memory",
                json!({
                    "operation_id":"promises-v2",
                    "key":"promises-2025-open",
                    "content":"promises v2 beta only"
                }),
            ),
        )
        .await;
        assert_eq!(memory_result(&v2)["status"], "stored");
        assert_eq!(memory_result(&v2)["own_recall"], "ready");

        // Another connection using the same key stays isolated.
        save_at(3);
        let other_save = post_json(
            &mut client,
            &other.token,
            memory_call(
                "save_memory",
                json!({
                    "operation_id":"other-promises",
                    "key":"promises-2025-open",
                    "content":"other connection private promises"
                }),
            ),
        )
        .await;
        assert_eq!(memory_result(&other_save)["status"], "stored");
        assert_eq!(memory_result(&other_save)["own_recall"], "ready");

        // Default recall returns only active notes (v2 + unkeyed) without superseded flag.
        let active = post_json(
            &mut client,
            &writer.token,
            memory_call("recall_memory", json!({})),
        )
        .await;
        let active_result = memory_result(&active);
        assert_eq!(active_result["complete"], true);
        let active_notes = active_result["notes"].as_array().unwrap();
        assert_eq!(active_notes.len(), 2);
        assert_eq!(active_notes[0]["content"], "promises v2 beta only");
        assert_eq!(active_notes[0]["key"], "promises-2025-open");
        assert!(active_notes[0].get("superseded").is_none());
        assert_eq!(active_notes[1]["content"], "standing legacy memory");
        assert!(active_notes[1].get("key").is_none());
        assert!(active_notes[1].get("superseded").is_none());

        // Key filter returns only v2 with complete: true and no bogus continuation.
        let keyed = post_json(
            &mut client,
            &writer.token,
            memory_call(
                "recall_memory",
                json!({"key":"promises-2025-open","limit":1}),
            ),
        )
        .await;
        let keyed_result = memory_result(&keyed);
        assert_eq!(keyed_result["complete"], true);
        assert!(keyed_result["continuation"].is_null());
        assert_eq!(keyed_result["notes"].as_array().unwrap().len(), 1);
        assert_eq!(keyed_result["notes"][0]["content"], "promises v2 beta only");

        // include_superseded: true returns full history with superseded markers.
        let history = post_json(
            &mut client,
            &writer.token,
            memory_call(
                "recall_memory",
                json!({"key":"promises-2025-open","include_superseded":true}),
            ),
        )
        .await;
        let history_notes = memory_result(&history)["notes"].as_array().unwrap();
        assert_eq!(history_notes.len(), 2);
        assert_eq!(history_notes[0]["content"], "promises v2 beta only");
        assert_eq!(history_notes[0]["superseded"], false);
        assert_eq!(history_notes[1]["content"], "promises v1 kemp open alpha");
        assert_eq!(history_notes[1]["superseded"], true);

        // Term removed in v2 is hidden from default recall and visible with include_superseded.
        let default_term = post_json(
            &mut client,
            &writer.token,
            memory_call("recall_memory", json!({"query":"kemp"})),
        )
        .await;
        assert_eq!(memory_result(&default_term)["complete"], true);
        assert_eq!(memory_result(&default_term)["notes"], json!([]));
        let history_term = post_json(
            &mut client,
            &writer.token,
            memory_call(
                "recall_memory",
                json!({"query":"kemp","include_superseded":true}),
            ),
        )
        .await;
        assert_eq!(
            memory_result(&history_term)["notes"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        assert_eq!(memory_result(&history_term)["notes"][0]["superseded"], true);

        // Ordinary search remains additive-only: both v1 and v2 are still retrievable under notes grant.
        let search = post_json(
            &mut client,
            &reader.token,
            memory_call("search", json!({"query":"kemp","kind":"notes"})),
        )
        .await;
        assert!(
            serde_json::to_string(&search)
                .unwrap()
                .contains("promises v1 kemp open alpha"),
            "ordinary search must remain additive-only: {search}"
        );

        // Held index-writer lock: save_memory still succeeds durably with own_recall: "pending".
        let lease = solstone_core_journal_io::hold_lock(
            solstone_core_indexer_store::db::db_path(server.journal.path()),
            Default::default(),
        )
        .unwrap();
        save_at(4);
        let started = std::time::Instant::now();
        let pending_save = post_json(
            &mut client,
            &writer.token,
            memory_call(
                "save_memory",
                json!({
                    "operation_id":"promises-v3-held-lock",
                    "key":"promises-2025-open",
                    "content":"promises v3 written while indexer busy"
                }),
            ),
        )
        .await;
        assert!(
            started.elapsed() < std::time::Duration::from_secs(4),
            "bounded refresh must not stall indefinitely"
        );
        let pending_result = memory_result(&pending_save);
        assert_eq!(pending_result["status"], "stored");
        assert_eq!(pending_result["own_recall"], "pending");
        drop(lease);
        solstone_core_indexer_store::todo::drain(server.journal.path(), Default::default())
            .unwrap();
        let after_drain = post_json(
            &mut client,
            &writer.token,
            memory_call("recall_memory", json!({"key":"promises-2025-open"})),
        )
        .await;
        assert_eq!(memory_result(&after_drain)["complete"], true);
        assert_eq!(
            memory_result(&after_drain)["notes"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        assert_eq!(
            memory_result(&after_drain)["notes"][0]["content"],
            "promises v3 written while indexer busy"
        );

        drop(client);
        server.stop().await;
    }

    #[test]
    fn memory_wire_oauth_agent_identity_matches_read_tools_and_keeps_source_key() {
        let journal = tempfile::Builder::new()
            .prefix("solstone-memory-oauth-audit-")
            .tempdir_in(crate::test_scratch())
            .unwrap();
        solstone_core_indexer_store::scan::scan_journal(journal.path(), true).unwrap();

        let oauth_client_id = "https://claude.ai/oauth/mcp-oauth-client-metadata";
        let verified = crate::tokens::VerifiedToken {
            id: "oauth:audit-identity-grant".to_owned(),
            agent_identity: oauth_client_id.to_owned(),
        };
        crate::permissions::PermissionStore::open(journal.path())
            .set_permission(
                &verified.id,
                crate::permissions::ReadPermission::default_whole_journal(),
            )
            .unwrap();
        let expected_source_key =
            crate::agent_state::memory_source(journal.path(), &verified.id).unwrap();

        let sessions = SessionTable::new();
        let post = |method: &str, params: Value, session: Option<&str>| {
            let mut headers = vec![("content-type".to_owned(), "application/json".to_owned())];
            if let Some(session) = session {
                headers.push(("mcp-session-id".to_owned(), session.to_owned()));
            }
            super::post_json_rpc(
                &crate::http1::HttpRequest::from_test_parts(
                    crate::http1::HttpMethod::Post,
                    headers,
                    serde_json::to_vec(&json!({
                        "jsonrpc": "2.0",
                        "id": 1,
                        "method": method,
                        "params": params,
                    }))
                    .unwrap(),
                ),
                &sessions,
                &verified,
                journal.path(),
            )
        };

        let init = post("initialize", json!({}), None);
        assert_eq!(init.status, 200);
        let session_id = init.session_id.unwrap();

        let facets = post(
            "tools/call",
            json!({"name":"list_facets","arguments":{}}),
            Some(&session_id),
        );
        assert_eq!(facets.status, 200);

        let saved = post(
            "tools/call",
            json!({
                "name":"save_memory",
                "arguments":{
                    "operation_id":"audit-op-1",
                    "key":"promises-2025-open",
                    "content":"oauth audit memory"
                }
            }),
            Some(&session_id),
        );
        assert_eq!(saved.status, 200);
        let saved_json: Value = serde_json::from_slice(&saved.body).unwrap();
        assert_eq!(memory_result(&saved_json)["status"], "stored");
        assert_eq!(memory_result(&saved_json)["own_recall"], "ready");

        // Conflict error save: outcome.json has no result.origin, so source_key in interaction.json
        // arguments preserves provenance on failed saves too.
        let conflict = post(
            "tools/call",
            json!({
                "name":"save_memory",
                "arguments":{
                    "operation_id":"audit-op-1",
                    "key":"promises-2025-open",
                    "content":"different content"
                }
            }),
            Some(&session_id),
        );
        assert_eq!(conflict.status, 200);
        let conflict_json: Value = serde_json::from_slice(&conflict.body).unwrap();
        assert_eq!(
            conflict_json["error"]["data"]["reason"],
            "memory_operation_conflict"
        );

        let recalled = post(
            "tools/call",
            json!({
                "name":"recall_memory",
                "arguments":{"key":"promises-2025-open"}
            }),
            Some(&session_id),
        );
        assert_eq!(recalled.status, 200);
        let recalled_json: Value = serde_json::from_slice(&recalled.body).unwrap();
        assert_eq!(memory_result(&recalled_json)["complete"], true);
        assert_eq!(
            memory_result(&recalled_json)["notes"][0]["content"],
            "oauth audit memory"
        );

        let activity = crate::activity::read_activity(
            journal.path(),
            &crate::activity::ActivityQuery {
                limit: 20,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(activity.entries.len(), 4);
        for entry in &activity.entries {
            assert_eq!(entry.connection.as_deref(), Some(verified.id.as_str()));
            assert_eq!(
                entry.agent_identity, oauth_client_id,
                "tool {:?} logged wrong agent_identity: {:?}",
                entry.tool_name, entry.agent_identity
            );
        }

        let save_entries: Vec<_> = activity
            .entries
            .iter()
            .filter(|e| e.tool_name == solstone_core_mcp_audit::ToolName::SaveMemory)
            .collect();
        assert_eq!(save_entries.len(), 2);
        for entry in &save_entries {
            let args = &entry.request.as_ref().unwrap().arguments;
            assert_eq!(args["source_key"], expected_source_key.as_str());
            assert_eq!(args["key"], "promises-2025-open");
        }
        let stored_entry = save_entries
            .iter()
            .find(|e| e.outcome == crate::activity::RecordedOutcome::Stored)
            .expect("stored entry");
        assert_eq!(
            stored_entry
                .result
                .as_ref()
                .unwrap()
                .origin
                .as_ref()
                .unwrap()["source_key"],
            expected_source_key.as_str()
        );
        assert_eq!(
            stored_entry
                .result
                .as_ref()
                .unwrap()
                .origin
                .as_ref()
                .unwrap()["key"],
            "promises-2025-open"
        );

        let recall_entry = activity
            .entries
            .iter()
            .find(|e| e.tool_name == solstone_core_mcp_audit::ToolName::RecallMemory)
            .expect("recall entry");
        let recall_args = &recall_entry.request.as_ref().unwrap().arguments;
        assert_eq!(recall_args["source_key"], expected_source_key.as_str());
        assert_eq!(recall_args["key"], "promises-2025-open");
    }

    #[tokio::test]
    async fn oauth_end_to_end_through_the_tls_listener() {
        let (server_config, client_config) = tls_configs();
        let (cimd_addr, cimd_client, cimd_server) = spawn_cimd_fixture().await;
        let journal = tempfile::Builder::new()
            .prefix("solstone-mcp-server-")
            .tempdir_in(crate::test_scratch())
            .expect("fixture journal directory");
        super::seed_indexed_note(journal.path());
        let server = ServerHarness::start_with_journal_override(
            server_config,
            journal,
            Some((cimd_addr, cimd_client)),
        )
        .await;
        let origin = server.oauth.fixed_resource_origin().to_string();
        let mut client = connect_tls(server.address, Arc::clone(&client_config)).await;

        let (status, body, _) = exchange_http(
            &mut client,
            &format!(
                "GET /.well-known/oauth-protected-resource HTTP/1.1\r\nHost: {HOSTNAME}\r\n\r\n"
            ),
        )
        .await;
        assert_eq!(status, 200);
        assert_eq!(
            serde_json::from_slice::<Value>(&body).unwrap()["resource"],
            format!("{origin}/mcp")
        );
        let (status, _, _) = exchange_http(
            &mut client,
            &format!(
                "GET /.well-known/oauth-authorization-server HTTP/1.1\r\nHost: {HOSTNAME}\r\n\r\n"
            ),
        )
        .await;
        assert_eq!(status, 200);

        let classic_body = serde_json::to_vec(&json!({
            "redirect_uris": [OAUTH_REDIRECT],
            "token_endpoint_auth_method": "none",
        }))
        .unwrap();
        let register_classic = format!(
            "POST /register HTTP/1.1\r\nHost: {HOSTNAME}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
            classic_body.len(),
            std::str::from_utf8(&classic_body).unwrap()
        );
        // Nothing starts until the owner makes a pairing code in their journal.
        let (status, _, _) = exchange_http(&mut client, &register_classic).await;
        assert_eq!(status, 403);
        drop(client);
        let mut client = connect_tls(server.address, Arc::clone(&client_config)).await;
        let pairing = server
            .oauth
            .store
            .generate_pairing_code_with_door("relay")
            .unwrap();
        let (status, body, _) = exchange_http(&mut client, &register_classic).await;
        assert_eq!(status, 201);
        let classic_id = serde_json::from_slice::<Value>(&body).unwrap()["client_id"]
            .as_str()
            .unwrap()
            .to_owned();
        assert!(classic_id.starts_with("oauth:dcr:"));

        let cimd_body = serde_json::to_vec(&json!({"client_id": CIMD_URL})).unwrap();
        let (status, body, _) = exchange_http(
            &mut client,
            &format!(
                "POST /register HTTP/1.1\r\nHost: {HOSTNAME}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
                cimd_body.len(),
                std::str::from_utf8(&cimd_body).unwrap()
            ),
        )
        .await;
        assert_eq!(status, 201, "{}", String::from_utf8_lossy(&body));
        assert_eq!(
            serde_json::from_slice::<Value>(&body).unwrap()["client_id"],
            CIMD_URL
        );

        let challenge = pkce_challenge();
        let query = format!(
            "client_id={}&redirect_uri={}&response_type=code&code_challenge={}&code_challenge_method=S256&resource={}/mcp&state=st",
            crate::oauth::urlparse::query_value_encode(CIMD_URL),
            crate::oauth::urlparse::query_value_encode(OAUTH_REDIRECT),
            crate::oauth::urlparse::query_value_encode(&challenge),
            crate::oauth::urlparse::query_value_encode(&origin),
        );
        let (status, body, _) = exchange_http(
            &mut client,
            &format!("GET /authorize?{query} HTTP/1.1\r\nHost: {HOSTNAME}\r\n\r\n"),
        )
        .await;
        assert_eq!(status, 200, "{}", String::from_utf8_lossy(&body));
        let html = String::from_utf8(body).unwrap();
        let transaction_id = hidden_transaction_id(&html);
        let (status, step2_body, _) = oauth_form(
            &mut client,
            "/authorize",
            &format!(
                "transaction_id={}&pairing_code={}",
                crate::oauth::urlparse::query_value_encode(&transaction_id),
                crate::oauth::urlparse::query_value_encode(&pairing.code)
            ),
        )
        .await;
        assert_eq!(status, 200);
        let verified_id = hidden_transaction_id(&String::from_utf8(step2_body).unwrap());
        let (status, _, head) = oauth_form(
            &mut client,
            "/authorize",
            &format!(
                "transaction_id={}&preset=custom&all_facets=1&category=transcripts",
                crate::oauth::urlparse::query_value_encode(&verified_id),
            ),
        )
        .await;
        assert_eq!(status, 302);
        assert!(
            head.to_ascii_lowercase()
                .contains("cache-control: no-store")
        );
        let location = head
            .lines()
            .find_map(|line| line.strip_prefix("Location: "))
            .unwrap();
        let code = location_param(location, "code");
        assert!(!location_param(location, "state").is_empty());
        assert!(!location_param(location, "iss").is_empty());

        let (status, body, head) = oauth_form(
            &mut client,
            "/token",
            &format!(
                "grant_type=authorization_code&code={code}&redirect_uri={}&code_verifier={OAUTH_VERIFIER}&client_id={}&resource={origin}/mcp",
                crate::oauth::urlparse::query_value_encode(OAUTH_REDIRECT),
                crate::oauth::urlparse::query_value_encode(CIMD_URL),
            ),
        )
        .await;
        assert_eq!(status, 200, "{}", String::from_utf8_lossy(&body));
        assert!(
            head.to_ascii_lowercase()
                .contains("cache-control: no-store")
        );
        let tokens = serde_json::from_slice::<Value>(&body).unwrap();
        let access = tokens["access_token"].as_str().unwrap().to_owned();
        let refresh = tokens["refresh_token"].as_str().unwrap().to_owned();
        let issued_at = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("wall clock after epoch")
            .as_secs() as i64;

        let verified_oauth = server
            .oauth
            .store
            .verify_access_token(&access, &server.oauth.binding())
            .expect("verifies oauth access token");
        server.grant_permission(&verified_oauth.id);

        let (init, headers) = post_json_with_headers(
            &mut client,
            &access,
            json!({"jsonrpc": "2.0", "id": 1, "method": "initialize"}),
            &[],
        )
        .await;
        assert_eq!(init["jsonrpc"], "2.0");
        let session = session_id(&headers);
        let search = post_json_with_headers(
            &mut client,
            &access,
            json!({
                "jsonrpc": "2.0",
                "id": 2,
                "method": "tools/call",
                "params": {"name": "search", "arguments": {"query": "needle", "limit": 10}},
            }),
            &[("Mcp-Session-Id", &session)],
        )
        .await
        .0;
        let reference = search["result"]["structuredContent"]["results"][0]["reference"]
            .as_str()
            .expect("search returns opaque reference");
        let fetch = post_json_with_headers(
            &mut client,
            &access,
            json!({
                "jsonrpc": "2.0",
                "id": 3,
                "method": "tools/call",
                "params": {"name": "fetch", "arguments": {"reference": reference}},
            }),
            &[("Mcp-Session-Id", &session)],
        )
        .await
        .0;
        assert_eq!(
            fetch["result"]["structuredContent"],
            json!({
                "title": "journal entry from 20260831",
                "date": "20260831",
                "text": "MCP fixture search needle",
                "content_kind": "facets",
                "source": "source unknown"
            })
        );
        assert_eq!(audit_record_count(server.journal.path()), 2);
        exercise_memory_postures(&server, &mut client, &access, &verified_oauth.id).await;

        {
            let _guard = OauthNowGuard;
            // 3601 exceeds ACCESS_TTL_SECS (3600) in oauth/store.rs.
            crate::oauth::store::set_test_now(Some(issued_at + 3601));
            let (status, _, _) = post_json_response_with_headers(
                &mut client,
                &access,
                json!({"jsonrpc": "2.0", "id": 8, "method": "initialize"}),
                &[("Mcp-Session-Id", &session)],
            )
            .await;
            assert_eq!(status, 401, "expired access token is rejected at /mcp");
        }
        drop(client);
        let mut client = connect_tls(server.address, Arc::clone(&client_config)).await;

        let (status, body, _) = oauth_form(
            &mut client,
            "/token",
            &format!(
                "grant_type=refresh_token&refresh_token={refresh}&client_id={}",
                crate::oauth::urlparse::query_value_encode(CIMD_URL)
            ),
        )
        .await;
        assert_eq!(status, 200, "{}", String::from_utf8_lossy(&body));
        let rotated = serde_json::from_slice::<Value>(&body).unwrap();
        let access2 = rotated["access_token"].as_str().unwrap().to_owned();
        let refresh2 = rotated["refresh_token"].as_str().unwrap().to_owned();
        let replay = post_json(
            &mut client,
            &access2,
            memory_call(
                "save_memory",
                json!({"operation_id":"posture-0","content":"posture original exact"}),
            ),
        )
        .await;
        assert_eq!(memory_result(&replay)["status"], "replayed");
        assert_eq!(
            memory_result(&replay)["origin"]["source_key"],
            solstone_core_format::agent_memory::SourceKey::from_verified_id(&verified_oauth.id)
                .as_str()
        );
        drop(client);
        let mut client = connect_tls(server.address, Arc::clone(&client_config)).await;
        post_json_with_headers(
            &mut client,
            &access2,
            json!({"jsonrpc": "2.0", "id": 4, "method": "initialize"}),
            &[],
        )
        .await;
        drop(client);

        let pairing = server
            .oauth
            .store
            .generate_pairing_code_with_door("relay")
            .unwrap();
        let challenge = pkce_challenge();
        let query = format!(
            "client_id={}&redirect_uri={}&response_type=code&code_challenge={}&code_challenge_method=S256&resource={origin}/mcp",
            crate::oauth::urlparse::query_value_encode(&classic_id),
            crate::oauth::urlparse::query_value_encode(OAUTH_REDIRECT),
            crate::oauth::urlparse::query_value_encode(&challenge),
        );
        let mut client = connect_tls(server.address, Arc::clone(&client_config)).await;
        let (status, body, _) = exchange_http(
            &mut client,
            &format!("GET /authorize?{query} HTTP/1.1\r\nHost: {HOSTNAME}\r\n\r\n"),
        )
        .await;
        assert_eq!(status, 200);
        let transaction_id = hidden_transaction_id(&String::from_utf8(body).unwrap());
        let (status, step2_body, _) = oauth_form(
            &mut client,
            "/authorize",
            &format!(
                "transaction_id={}&pairing_code={}",
                crate::oauth::urlparse::query_value_encode(&transaction_id),
                crate::oauth::urlparse::query_value_encode(&pairing.code)
            ),
        )
        .await;
        assert_eq!(status, 200);
        let verified_id = hidden_transaction_id(&String::from_utf8(step2_body).unwrap());
        let (status, _, head) = oauth_form(
            &mut client,
            "/authorize",
            &format!(
                "transaction_id={}&preset=custom&all_facets=1&category=transcripts",
                crate::oauth::urlparse::query_value_encode(&verified_id),
            ),
        )
        .await;
        assert_eq!(status, 302);
        let location = head
            .lines()
            .find_map(|line| line.strip_prefix("Location: "))
            .unwrap();
        let other_code = location_param(location, "code");
        let (status, body, _) = oauth_form(
            &mut client,
            "/token",
            &format!(
                "grant_type=authorization_code&code={other_code}&redirect_uri={}&code_verifier={OAUTH_VERIFIER}&client_id={}&resource={origin}/mcp",
                crate::oauth::urlparse::query_value_encode(OAUTH_REDIRECT),
                crate::oauth::urlparse::query_value_encode(&classic_id),
            ),
        )
        .await;
        assert_eq!(status, 200);
        let other_tokens = serde_json::from_slice::<Value>(&body).unwrap();
        let other_access = other_tokens["access_token"].as_str().unwrap().to_owned();
        drop(client);

        let journal = server.stop().await;
        let (server_config, client_config) = tls_configs();
        let server = ServerHarness::start_with_journal(server_config, journal).await;
        let mut client = connect_tls(server.address, Arc::clone(&client_config)).await;
        let (status, body, _) = oauth_form(
            &mut client,
            "/token",
            &format!(
                "grant_type=refresh_token&refresh_token={refresh2}&client_id={}",
                crate::oauth::urlparse::query_value_encode(CIMD_URL)
            ),
        )
        .await;
        assert_eq!(status, 200, "rotated refresh survives restart");
        let after_restart = serde_json::from_slice::<Value>(&body).unwrap();
        let access3 = after_restart["access_token"].as_str().unwrap().to_owned();
        let refresh3 = after_restart["refresh_token"].as_str().unwrap().to_owned();
        drop(client);
        let mut client = connect_tls(server.address, Arc::clone(&client_config)).await;
        post_json_with_headers(
            &mut client,
            &access3,
            json!({"jsonrpc": "2.0", "id": 5, "method": "initialize"}),
            &[],
        )
        .await;
        drop(client);

        let mut client = connect_tls(server.address, Arc::clone(&client_config)).await;
        let (status, _, _) = oauth_form(
            &mut client,
            "/token",
            &format!(
                "grant_type=refresh_token&refresh_token={refresh}&client_id={}",
                crate::oauth::urlparse::query_value_encode(CIMD_URL)
            ),
        )
        .await;
        assert_eq!(status, 400, "pre-rotation refresh stays dead after restart");
        drop(client);

        server
            .oauth
            .store
            .revoke_client_by_client_id(CIMD_URL)
            .unwrap();
        let mut client = connect_tls(server.address, Arc::clone(&client_config)).await;
        let (status, _, _) = post_json_response_with_headers(
            &mut client,
            &access3,
            json!({"jsonrpc": "2.0", "id": 6, "method": "initialize"}),
            &[],
        )
        .await;
        assert_eq!(status, 401);
        drop(client);
        let mut client = connect_tls(server.address, Arc::clone(&client_config)).await;
        let (status, _, _) = oauth_form(
            &mut client,
            "/token",
            &format!(
                "grant_type=refresh_token&refresh_token={refresh3}&client_id={}",
                crate::oauth::urlparse::query_value_encode(CIMD_URL)
            ),
        )
        .await;
        assert_eq!(status, 400);
        drop(client);
        let mut client = connect_tls(server.address, client_config).await;
        post_json_with_headers(
            &mut client,
            &other_access,
            json!({"jsonrpc": "2.0", "id": 7, "method": "initialize"}),
            &[],
        )
        .await;
        drop(client);
        cimd_server.abort();
        wait_for_permits(&server.permits, CONNECTION_PERMITS).await;
        server.stop().await;
    }

    #[tokio::test]
    async fn oauth_bulkhead_saturation_does_not_block_other_traffic() {
        let (server_config, client_config) = tls_configs();
        let server = ServerHarness::start(server_config).await;
        super::seed_indexed_note(server.journal.path());
        let mut held = Vec::new();
        for octet in 1..=16 {
            held.push(
                server
                    .oauth
                    .cimd_bulkhead
                    .try_acquire(std::net::IpAddr::V4(std::net::Ipv4Addr::new(
                        203, 0, 113, octet,
                    )))
                    .expect("bulkhead admits stalled connector"),
            );
        }
        let mut client = connect_tls(server.address, Arc::clone(&client_config)).await;
        let pairing = server
            .oauth
            .store
            .generate_pairing_code_with_door("relay")
            .unwrap();
        let classic_body = serde_json::to_vec(&json!({
            "redirect_uris": [OAUTH_REDIRECT],
            "token_endpoint_auth_method": "none",
        }))
        .unwrap();
        let (status, body, _) = exchange_http(
            &mut client,
            &format!(
                "POST /register HTTP/1.1\r\nHost: {HOSTNAME}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
                classic_body.len(),
                std::str::from_utf8(&classic_body).unwrap()
            ),
        )
        .await;
        assert_eq!(status, 201);
        let classic_id = serde_json::from_slice::<Value>(&body).unwrap()["client_id"]
            .as_str()
            .unwrap()
            .to_owned();
        let challenge = pkce_challenge();
        let origin = server.oauth.fixed_resource_origin().to_string();
        let query = format!(
            "client_id={}&redirect_uri={}&response_type=code&code_challenge={}&code_challenge_method=S256&resource={origin}/mcp",
            crate::oauth::urlparse::query_value_encode(&classic_id),
            crate::oauth::urlparse::query_value_encode(OAUTH_REDIRECT),
            crate::oauth::urlparse::query_value_encode(&challenge),
        );
        let (status, body, _) = exchange_http(
            &mut client,
            &format!("GET /authorize?{query} HTTP/1.1\r\nHost: {HOSTNAME}\r\n\r\n"),
        )
        .await;
        assert_eq!(status, 200);
        let transaction_id = hidden_transaction_id(&String::from_utf8(body).unwrap());
        let (status, step2_body, _) = oauth_form(
            &mut client,
            "/authorize",
            &format!(
                "transaction_id={}&pairing_code={}",
                crate::oauth::urlparse::query_value_encode(&transaction_id),
                crate::oauth::urlparse::query_value_encode(&pairing.code)
            ),
        )
        .await;
        assert_eq!(status, 200);
        let verified_id = hidden_transaction_id(&String::from_utf8(step2_body).unwrap());
        let (status, _, head) = oauth_form(
            &mut client,
            "/authorize",
            &format!(
                "transaction_id={}&preset=custom&all_facets=1&category=transcripts",
                crate::oauth::urlparse::query_value_encode(&verified_id),
            ),
        )
        .await;
        assert_eq!(status, 302);
        let location = head
            .lines()
            .find_map(|line| line.strip_prefix("Location: "))
            .unwrap();
        let code = location_param(location, "code");
        let (status, body, _) = oauth_form(
            &mut client,
            "/token",
            &format!(
                "grant_type=authorization_code&code={code}&redirect_uri={}&code_verifier={OAUTH_VERIFIER}&client_id={}&resource={origin}/mcp",
                crate::oauth::urlparse::query_value_encode(OAUTH_REDIRECT),
                crate::oauth::urlparse::query_value_encode(&classic_id),
            ),
        )
        .await;
        assert_eq!(status, 200);
        let tokens = serde_json::from_slice::<Value>(&body).unwrap();
        let access = tokens["access_token"].as_str().unwrap().to_owned();
        let refresh = tokens["refresh_token"].as_str().unwrap().to_owned();
        post_json_with_headers(
            &mut client,
            &access,
            json!({"jsonrpc": "2.0", "id": 1, "method": "initialize"}),
            &[],
        )
        .await;
        let static_token = server.create_token("static-agent");
        post_json_with_headers(
            &mut client,
            &static_token.token,
            json!({"jsonrpc": "2.0", "id": 2, "method": "initialize"}),
            &[],
        )
        .await;
        let (status, _, _) = oauth_form(
            &mut client,
            "/token",
            &format!(
                "grant_type=refresh_token&refresh_token={refresh}&client_id={}",
                crate::oauth::urlparse::query_value_encode(&classic_id)
            ),
        )
        .await;
        assert_eq!(status, 200);
        server
            .oauth
            .store
            .revoke_client_by_client_id(&classic_id)
            .unwrap();
        drop(held);
        drop(client);
        wait_for_permits(&server.permits, CONNECTION_PERMITS).await;
        server.stop().await;
    }

    #[tokio::test]
    async fn oauth_endpoints_respond_immediately_on_cold_start() {
        let (server_config, client_config) = tls_configs();
        let server = ServerHarness::start(server_config).await;
        let mut client = connect_tls(server.address, Arc::clone(&client_config)).await;
        let first = tokio::time::timeout(
            Duration::from_secs(2),
            exchange_http(
                &mut client,
                &format!(
                    "GET /.well-known/oauth-protected-resource HTTP/1.1\r\nHost: {HOSTNAME}\r\n\r\n"
                ),
            ),
        )
        .await
        .expect("discovery does not wait on think/indexer");
        assert_eq!(first.0, 200);
        let authorize = tokio::time::timeout(
            Duration::from_secs(2),
            exchange_http(
                &mut client,
                &format!("GET /authorize HTTP/1.1\r\nHost: {HOSTNAME}\r\n\r\n"),
            ),
        )
        .await
        .expect("authorize does not wait on think/indexer");
        assert_eq!(
            authorize.0, 403,
            "with no pairing code open the door answers closed"
        );
        let token = tokio::time::timeout(
            Duration::from_secs(2),
            oauth_form(&mut client, "/token", "grant_type=password"),
        )
        .await
        .expect("token does not wait on think/indexer");
        assert_eq!(token.0, 400);
        drop(client);
        let mut client = connect_tls(server.address, client_config).await;
        let register = tokio::time::timeout(
            Duration::from_secs(2),
            exchange_http(
                &mut client,
                "POST /register HTTP/1.1\r\nHost: mcp.test\r\nContent-Type: application/json\r\nContent-Length: 2\r\n\r\n{}",
            ),
        )
        .await
        .expect("DCR does not wait on think/indexer");
        assert_eq!(
            register.0, 403,
            "with no pairing code open the door answers closed"
        );
        drop(client);
        wait_for_permits(&server.permits, CONNECTION_PERMITS).await;
        server.stop().await;
    }

    #[tokio::test]
    async fn unpermissioned_token_receives_memory_pair_and_ordinary_call_refusal() {
        let (server_config, client_config) = tls_configs();
        let server = ServerHarness::start(server_config).await;
        let token = server.create_unpermissioned_token("unpermissioned-agent");
        let mut client = connect_tls(server.address, client_config).await;

        let list_resp = post_json(
            &mut client,
            &token.token,
            json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "tools/list",
                "params": {}
            }),
        )
        .await;
        assert_tools_without_read_grant(&list_resp);

        let call_resp = post_json(
            &mut client,
            &token.token,
            json!({
                "jsonrpc": "2.0",
                "id": 2,
                "method": "tools/call",
                "params": {"name": "search", "arguments": {"query": "test"}}
            }),
        )
        .await;
        assert_eq!(call_resp["error"]["code"], -32001);
        assert_eq!(call_resp["error"]["data"]["reason"], "no_permission");

        // Assert refusal is audited
        assert_eq!(audit_record_count(server.journal.path()), 1);

        // Now grant permission dynamically and verify access succeeds
        let verified = TokenStore::open(server.journal.path())
            .verify(&token.token)
            .expect("verifies token");
        server.grant_permission(&verified.id);

        let list_after = post_json(
            &mut client,
            &token.token,
            json!({
                "jsonrpc": "2.0",
                "id": 3,
                "method": "tools/list",
                "params": {}
            }),
        )
        .await;
        let (allowed_tools, _) = crate::registry::advertised_tools_list_for_connection(
            server.journal.path(),
            &verified.id,
            &crate::permissions::evaluate_connection_read(server.journal.path(), &verified.id),
        );
        assert_eq!(list_after["result"]["tools"], allowed_tools["tools"]);

        drop(client);
        wait_for_permits(&server.permits, CONNECTION_PERMITS).await;
        server.stop().await;
    }

    #[tokio::test]
    async fn mcp_protocol_version_negotiation_and_header_validation() {
        let (server_config, client_config) = tls_configs();
        let server = ServerHarness::start(server_config).await;
        let token = server.create_token("protocol-version-agent");
        let mut client = connect_tls(server.address, Arc::clone(&client_config)).await;

        for (requested, expected) in [
            ("2025-03-26", "2025-03-26"),
            ("2025-06-18", "2025-06-18"),
            ("2025-11-25", "2025-11-25"),
            ("2026-07-28", "2025-11-25"),
        ] {
            let (init, headers) = post_json_with_headers(
                &mut client,
                &token.token,
                json!({
                    "jsonrpc": "2.0",
                    "id": 1,
                    "method": "initialize",
                    "params": {
                        "protocolVersion": requested,
                        "capabilities": {},
                        "clientInfo": {"name": "test-client", "version": "1.0"}
                    }
                }),
                &[("MCP-Protocol-Version", requested)],
            )
            .await;
            assert_eq!(init["result"]["protocolVersion"], expected);
            assert_eq!(
                init["result"]["capabilities"],
                json!({"tools": {}, "resources": {}})
            );
            let session = session_id(&headers);

            let (list, _) = post_json_with_headers(
                &mut client,
                &token.token,
                json!({
                    "jsonrpc": "2.0",
                    "id": 2,
                    "method": "resources/list",
                    "params": {"_meta": {"progressToken": 2}}
                }),
                &[
                    ("Mcp-Session-Id", &session),
                    ("MCP-Protocol-Version", expected),
                ],
            )
            .await;
            assert_eq!(list["result"]["resources"], json!([]));
        }

        // Unsupported MCP-Protocol-Version on a non-initialize POST or DELETE returns 400.
        let (_, headers) = post_json_with_headers(
            &mut client,
            &token.token,
            json!({
                "jsonrpc": "2.0",
                "id": 10,
                "method": "initialize",
                "params": {"protocolVersion": "2025-11-25"}
            }),
            &[],
        )
        .await;
        let session = session_id(&headers);
        let (bad_status, _, _) = post_json_response_with_headers(
            &mut client,
            &token.token,
            json!({"jsonrpc": "2.0", "id": 11, "method": "resources/list"}),
            &[
                ("Mcp-Session-Id", &session),
                ("MCP-Protocol-Version", "2099-01-01"),
            ],
        )
        .await;
        assert_eq!(bad_status, 400);
        drop(client);

        let mut client = connect_tls(server.address, Arc::clone(&client_config)).await;
        let (dup_status, _, _) = post_json_response_with_headers(
            &mut client,
            &token.token,
            json!({"jsonrpc": "2.0", "id": 12, "method": "resources/list"}),
            &[
                ("Mcp-Session-Id", &session),
                ("MCP-Protocol-Version", "2025-06-18"),
                ("MCP-Protocol-Version", "2025-11-25"),
            ],
        )
        .await;
        assert_eq!(dup_status, 400);
        drop(client);

        let mut client = connect_tls(server.address, client_config).await;
        let bad_delete = format!(
            "DELETE /mcp HTTP/1.1\r\nHost: {HOSTNAME}\r\nAuthorization: Bearer {}\r\nMcp-Session-Id: {session}\r\nMCP-Protocol-Version: 2099-01-01\r\n\r\n",
            token.token
        );
        let (del_status, _, _) = exchange_http(&mut client, &bad_delete).await;
        assert_eq!(del_status, 400);

        drop(client);
        wait_for_permits(&server.permits, CONNECTION_PERMITS).await;
        server.stop().await;
    }

    #[tokio::test]
    async fn mcp_resources_wire_read_resource_link_gating_pause_and_audit() {
        use base64::Engine as _;

        let (server_config, client_config) = tls_configs();
        let server = ServerHarness::start(server_config).await;
        let root = server.journal.path();

        // Seed one imported photo entry and index it.
        let photo_dir = root.join("chronicle/20260831/import.image/120000_1");
        fs::create_dir_all(&photo_dir).unwrap();
        fs::write(
            photo_dir.join("image_transcript.md"),
            "# Photo\n\nresourcephotoneedle\n",
        )
        .unwrap();
        let mut png = Vec::new();
        image::DynamicImage::ImageRgb8(image::RgbImage::from_pixel(
            640,
            480,
            image::Rgb([20, 140, 210]),
        ))
        .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .unwrap();
        fs::write(photo_dir.join("original.png"), &png).unwrap();
        solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();

        let token = server.create_unpermissioned_token("resource-wire-agent");
        let verified = TokenStore::open(root).verify(&token.token).unwrap();
        crate::permissions::PermissionStore::open(root)
            .set_permission(
                &verified.id,
                crate::permissions::ReadPermission {
                    categories: vec!["photos".into()],
                    scope: crate::permissions::ReadScope::WholeJournal,
                },
            )
            .unwrap();

        let mut client = connect_tls(server.address, client_config).await;

        // 1. Legacy 2025-03-26 session: fetch returns image + picture.resource_uri, NO resource_link block.
        let (_, legacy_headers) = post_json_with_headers(
            &mut client,
            &token.token,
            json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "initialize",
                "params": {"protocolVersion": "2025-03-26"}
            }),
            &[],
        )
        .await;
        let legacy_session = session_id(&legacy_headers);
        let search = post_json_with_headers(
            &mut client,
            &token.token,
            json!({
                "jsonrpc": "2.0",
                "id": 2,
                "method": "tools/call",
                "params": {"name": "search", "arguments": {"query": "resourcephotoneedle"}}
            }),
            &[("Mcp-Session-Id", &legacy_session)],
        )
        .await
        .0;
        let photo_ref = search["result"]["structuredContent"]["results"][0]["reference"]
            .as_str()
            .unwrap()
            .to_owned();
        let legacy_fetch = post_json_with_headers(
            &mut client,
            &token.token,
            json!({
                "jsonrpc": "2.0",
                "id": 3,
                "method": "tools/call",
                "params": {"name": "fetch", "arguments": {"reference": photo_ref}}
            }),
            &[("Mcp-Session-Id", &legacy_session)],
        )
        .await
        .0;
        let legacy_content = legacy_fetch["result"]["content"].as_array().unwrap();
        assert_eq!(legacy_content.len(), 2, "2025-03-26 omits resource_link");
        assert_eq!(legacy_content[0]["type"], "text");
        assert_eq!(legacy_content[1]["type"], "image");
        let resource_uri = legacy_fetch["result"]["structuredContent"]["picture"]["resource_uri"]
            .as_str()
            .unwrap()
            .to_owned();
        assert!(resource_uri.starts_with("solstone://media/entry/"));

        // 2. Modern 2025-11-25 session: fetch returns [text, image, resource_link] and resources/read serves exact bytes.
        let (_, modern_headers) = post_json_with_headers(
            &mut client,
            &token.token,
            json!({
                "jsonrpc": "2.0",
                "id": 4,
                "method": "initialize",
                "params": {"protocolVersion": "2025-11-25"}
            }),
            &[],
        )
        .await;
        let modern_session = session_id(&modern_headers);
        let templates = post_json_with_headers(
            &mut client,
            &token.token,
            json!({
                "jsonrpc": "2.0",
                "id": 5,
                "method": "resources/templates/list",
                "params": {"_meta": {"progressToken": 5}}
            }),
            &[
                ("Mcp-Session-Id", &modern_session),
                ("MCP-Protocol-Version", "2025-11-25"),
            ],
        )
        .await
        .0;
        let tpl_list = templates["result"]["resourceTemplates"].as_array().unwrap();
        assert_eq!(tpl_list.len(), 1);
        assert_eq!(
            tpl_list[0]["uriTemplate"],
            "solstone://media/entry/{reference}{?size}"
        );

        let modern_fetch = post_json_with_headers(
            &mut client,
            &token.token,
            json!({
                "jsonrpc": "2.0",
                "id": 6,
                "method": "tools/call",
                "params": {"name": "fetch", "arguments": {"reference": photo_ref}}
            }),
            &[
                ("Mcp-Session-Id", &modern_session),
                ("MCP-Protocol-Version", "2025-11-25"),
            ],
        )
        .await
        .0;
        let modern_content = modern_fetch["result"]["content"].as_array().unwrap();
        assert_eq!(modern_content.len(), 3);
        assert_eq!(modern_content[0]["type"], "text");
        assert_eq!(modern_content[1]["type"], "image");
        assert_eq!(modern_content[2]["type"], "resource_link");
        assert_eq!(modern_content[2]["uri"], resource_uri);
        assert_eq!(modern_content[2]["mimeType"], "image/jpeg");
        let fetch_jpeg = base64::engine::general_purpose::STANDARD
            .decode(modern_content[1]["data"].as_str().unwrap())
            .unwrap();
        assert_eq!(modern_content[2]["size"], fetch_jpeg.len());

        let read_res = post_json_with_headers(
            &mut client,
            &token.token,
            json!({
                "jsonrpc": "2.0",
                "id": 7,
                "method": "resources/read",
                "params": {"_meta": {"progressToken": 7}, "uri": resource_uri}
            }),
            &[
                ("Mcp-Session-Id", &modern_session),
                ("MCP-Protocol-Version", "2025-11-25"),
            ],
        )
        .await
        .0;
        let contents = read_res["result"]["contents"].as_array().unwrap();
        assert_eq!(contents.len(), 1);
        assert_eq!(contents[0]["uri"], resource_uri);
        assert_eq!(contents[0]["mimeType"], "image/jpeg");
        let res_jpeg = base64::engine::general_purpose::STANDARD
            .decode(contents[0]["blob"].as_str().unwrap())
            .unwrap();
        assert_eq!(res_jpeg, fetch_jpeg);

        // Non-null cursor rejected with -32602; unknown URI returns -32002 with data.uri; subscribe returns -32601.
        let bad_cursor = post_json_with_headers(
            &mut client,
            &token.token,
            json!({"jsonrpc": "2.0", "id": 8, "method": "resources/list", "params": {"cursor": "c"}}),
            &[("Mcp-Session-Id", &modern_session)],
        )
        .await
        .0;
        assert_eq!(bad_cursor["error"]["code"], -32602);
        let unknown_uri = post_json_with_headers(
            &mut client,
            &token.token,
            json!({"jsonrpc": "2.0", "id": 9, "method": "resources/read", "params": {"uri": "https://example.com/x.jpg"}}),
            &[("Mcp-Session-Id", &modern_session)],
        )
        .await
        .0;
        assert_eq!(unknown_uri["error"]["code"], -32002);
        assert_eq!(
            unknown_uri["error"]["data"]["uri"],
            "https://example.com/x.jpg"
        );
        let subscribe = post_json_with_headers(
            &mut client,
            &token.token,
            json!({"jsonrpc": "2.0", "id": 10, "method": "resources/subscribe", "params": {"uri": resource_uri}}),
            &[("Mcp-Session-Id", &modern_session)],
        )
        .await
        .0;
        assert_eq!(subscribe["error"]["code"], -32601);

        // 3. Pause connection: templates list returns empty, resources/read refuses with -32001 paused + audit + attempt bump.
        crate::agent_state::set_owner_pause(
            root,
            &verified.id,
            crate::oauth::store::current_time(),
            &crate::tokens::SystemRandomSource,
        )
        .expect("pause succeeds");
        let pause_state = crate::agent_state::is_owner_paused(root, &verified.id)
            .unwrap()
            .unwrap();
        let paused_tpl = post_json_with_headers(
            &mut client,
            &token.token,
            json!({"jsonrpc": "2.0", "id": 11, "method": "resources/templates/list"}),
            &[("Mcp-Session-Id", &modern_session)],
        )
        .await
        .0;
        assert_eq!(paused_tpl["result"]["resourceTemplates"], json!([]));

        let paused_read = post_json_with_headers(
            &mut client,
            &token.token,
            json!({"jsonrpc": "2.0", "id": 12, "method": "resources/read", "params": {"uri": resource_uri}}),
            &[("Mcp-Session-Id", &modern_session)],
        )
        .await
        .0;
        assert_eq!(paused_read["error"]["code"], -32001);
        assert_eq!(paused_read["error"]["data"]["paused"], true);
        assert_eq!(paused_read["error"]["data"]["reason"], "paused");
        let attempts = crate::agent_state::get_attempts_for_stamp(
            root,
            &verified.id,
            Some(&pause_state.pause_id),
        )
        .expect("attempts read");
        assert_eq!(attempts.count, 1);

        // Audit trail includes served and paused read_resource interactions.
        let activity = crate::activity::read_activity(
            root,
            &crate::activity::ActivityQuery {
                connection: Some(verified.id.clone()),
                tool: Some(solstone_core_mcp_audit::ToolName::ReadResource),
                limit: 20,
                ..Default::default()
            },
        )
        .unwrap();
        assert!(activity.entries.iter().any(|e| {
            e.outcome == crate::activity::RecordedOutcome::Served
                && e.result.as_ref().is_some_and(|r| {
                    r.targets
                        .iter()
                        .any(|t| t.contains("import.image/120000_1/image_transcript.md#0"))
                })
        }));
        assert!(
            activity
                .entries
                .iter()
                .any(|e| e.outcome == crate::activity::RecordedOutcome::Refused && e.paused)
        );

        drop(client);
        wait_for_permits(&server.permits, CONNECTION_PERMITS).await;
        server.stop().await;
    }

    #[tokio::test]
    async fn tls_initialize_stays_inert_when_only_english_is_packaged() {
        let base = crate::jsonrpc::initialize_result_for(super::ProtocolVersion::LATEST);
        let (server_config, client_config) = tls_configs();
        let server = ServerHarness::start(server_config).await;
        std::fs::create_dir_all(server.journal.path().join("config")).unwrap();
        std::fs::write(
            server.journal.path().join("config/journal.json"),
            r#"{"identity":{"language":"th"}}"#,
        )
        .unwrap();
        let token = server.create_token("lang-init-agent");
        let mut client = connect_tls(server.address, client_config).await;
        let (resp, _) = post_json_with_headers(
            &mut client,
            &token.token,
            json!({"jsonrpc": "2.0", "id": 1, "method": "initialize"}),
            &[],
        )
        .await;
        let instructions = resp["result"]["instructions"].as_str().unwrap();
        if solstone_core_journal_config::packaged_locales().contains(&"th") {
            assert!(instructions.contains("Thai (th)"));
            assert!(instructions.starts_with(base["instructions"].as_str().unwrap()));
        } else {
            assert_eq!(resp["result"]["instructions"], base["instructions"]);
        }
        drop(client);
        wait_for_permits(&server.permits, CONNECTION_PERMITS).await;
        server.stop().await;
    }

    async fn raw_exchange<S: AsyncRead + AsyncWrite + Unpin>(
        stream: &mut S,
        raw_request: &str,
    ) -> (u16, Vec<(String, String)>, Vec<u8>) {
        stream
            .write_all(raw_request.as_bytes())
            .await
            .expect("write raw HTTP request");
        stream.flush().await.expect("flush raw HTTP request");
        let mut raw = Vec::new();
        let mut chunk = [0_u8; 4096];
        loop {
            match stream.read(&mut chunk).await {
                Ok(0) => break,
                Ok(n) => raw.extend_from_slice(&chunk[..n]),
                Err(err) if err.kind() == std::io::ErrorKind::UnexpectedEof => break,
                Err(err) => panic!("read raw HTTP response: {err}"),
            }
        }
        let split = raw
            .windows(4)
            .position(|window| window == b"\r\n\r\n")
            .expect("HTTP response header terminator");
        let head = std::str::from_utf8(&raw[..split]).expect("UTF-8 response headers");
        let body = raw[split + 4..].to_vec();
        let mut lines = head.split("\r\n");
        let status_line = lines.next().expect("status line");
        let status: u16 = status_line
            .split_whitespace()
            .nth(1)
            .expect("status code")
            .parse()
            .expect("numeric status");
        let headers: Vec<(String, String)> = lines
            .filter_map(|line| line.split_once(':'))
            .map(|(k, v)| (k.trim().to_ascii_lowercase(), v.trim().to_owned()))
            .collect();
        let content_length: usize = find_header(&headers, "content-length")
            .expect("Content-Length header present")
            .parse()
            .expect("numeric Content-Length");
        if !raw_request.starts_with("HEAD ") {
            assert_eq!(
                body.len(),
                content_length,
                "non-HEAD response body must match Content-Length without truncation"
            );
        }
        (status, headers, body)
    }

    fn find_header<'a>(headers: &'a [(String, String)], name: &str) -> Option<&'a str> {
        headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }

    #[tokio::test]
    async fn tls_and_loopback_tcp_serve_icons_and_server_info() {
        use base64::Engine as _;

        // 1. Live HTTPS/TLS proof via ServerHarness (`https://mcp.test`).
        let (server_config, client_config) = tls_configs();
        let server = ServerHarness::start(server_config).await;
        assert_ne!(server.address.port(), 5015);
        let token = server.create_token("icon-tls-proof");

        let mut icon_128_body = Vec::new();
        let mut favicon_len = 0usize;
        for (path, expected_ct) in [
            ("/", "text/html; charset=utf-8"),
            ("/favicon.ico", "image/x-icon"),
            ("/icon-128.png", "image/png"),
            ("/icon-256.png", "image/png"),
        ] {
            let mut client = connect_tls(server.address, Arc::clone(&client_config)).await;
            let req =
                format!("GET {path} HTTP/1.1\r\nHost: {HOSTNAME}\r\nConnection: close\r\n\r\n");
            let (status, headers, body) = raw_exchange(&mut client, &req).await;
            assert_eq!(status, 200, "TLS GET {path}");
            assert_eq!(find_header(&headers, "content-type"), Some(expected_ct));
            assert!(!body.is_empty(), "TLS GET {path} body non-empty");
            if path == "/favicon.ico" {
                assert!(body.starts_with(b"\x00\x00\x01\x00"));
                favicon_len = body.len();
            } else if path == "/icon-128.png" {
                let img = image::load_from_memory_with_format(&body, image::ImageFormat::Png)
                    .expect("128px PNG decodes")
                    .to_rgba8();
                assert_eq!(img.dimensions(), (128, 128));
                assert_eq!(img.get_pixel(0, 0).0[3], 0);
                icon_128_body = body;
            } else if path == "/icon-256.png" {
                let img = image::load_from_memory_with_format(&body, image::ImageFormat::Png)
                    .expect("256px PNG decodes")
                    .to_rgba8();
                assert_eq!(img.dimensions(), (256, 256));
                assert_eq!(img.get_pixel(0, 0).0[3], 0);
            } else if path == "/" {
                let html = std::str::from_utf8(&body).unwrap();
                assert!(html.contains("href=\"/icon-128.png\""));
                assert!(html.contains("href=\"/icon-256.png\""));
                assert!(html.contains("href=\"/favicon.ico\""));
            }
        }

        // HEAD /favicon.ico over TLS emits matching Content-Length and 0 wire body bytes.
        {
            let mut client = connect_tls(server.address, Arc::clone(&client_config)).await;
            let req = format!(
                "HEAD /favicon.ico HTTP/1.1\r\nHost: {HOSTNAME}\r\nConnection: close\r\n\r\n"
            );
            let (status, headers, body) = raw_exchange(&mut client, &req).await;
            assert_eq!(status, 200);
            assert_eq!(
                find_header(&headers, "content-length"),
                Some(favicon_len.to_string().as_str())
            );
            assert!(body.is_empty(), "HEAD must emit zero wire body bytes");
        }

        // POST /mcp initialize over TLS returns title, description, websiteUrl, and 2 icons.
        {
            let mut client = connect_tls(server.address, Arc::clone(&client_config)).await;
            let (resp, _) = post_json_with_headers(
                &mut client,
                &token.token,
                json!({
                    "jsonrpc": "2.0",
                    "id": 1,
                    "method": "initialize",
                    "params": { "protocolVersion": "2025-11-25" }
                }),
                &[],
            )
            .await;
            let info = &resp["result"]["serverInfo"];
            assert_eq!(info["title"], "solstone");
            assert!(
                info["description"]
                    .as_str()
                    .is_some_and(|text| !text.trim().is_empty())
            );
            assert_eq!(info["websiteUrl"], "https://solstone.app");
            let icons = info["icons"].as_array().unwrap();
            assert_eq!(icons.len(), 2);
            let b64 = icons[0]["src"]
                .as_str()
                .unwrap()
                .strip_prefix("data:image/png;base64,")
                .unwrap();
            assert_eq!(
                base64::engine::general_purpose::STANDARD
                    .decode(b64)
                    .unwrap(),
                icon_128_body
            );
            assert_eq!(icons[1]["src"], format!("https://{HOSTNAME}/icon-128.png"));
        }

        wait_for_permits(&server.permits, CONNECTION_PERMITS).await;
        server.stop().await;

        // 2. Live ephemeral-port loopback HTTP proof (`http://127.0.0.1:<port>`, RequestGuard::Loopback).
        let journal = tempfile::Builder::new()
            .prefix("solstone-local-icon-proof-")
            .tempdir_in(crate::test_scratch())
            .unwrap();
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
        let addr = listener.local_addr().unwrap();
        assert_ne!(addr.port(), 5015);
        let local_host = format!("127.0.0.1:{}", addr.port());
        let oauth = Arc::new(OAuthRuntime::new_bound(
            journal.path(),
            format!("http://{local_host}"),
        ));
        let local_token = TokenStore::open(journal.path())
            .create("icon-local-proof")
            .unwrap();
        let sessions = Arc::new(SessionTable::new());
        let (shutdown_tx, shutdown_rx) = watch::channel(false);
        let root = Arc::new(journal.path().to_path_buf());
        let accept_task = tokio::spawn(async move {
            let mut rx = shutdown_rx;
            loop {
                tokio::select! {
                    _ = rx.changed() => break,
                    accepted = listener.accept() => {
                        let Ok((stream, peer)) = accepted else { break; };
                        let root = Arc::clone(&root);
                        let oauth = Arc::clone(&oauth);
                        let sessions = Arc::clone(&sessions);
                        let conn_rx = rx.clone();
                        tokio::spawn(async move {
                            let _ = super::serve_stream(
                                stream,
                                root,
                                oauth,
                                sessions,
                                peer.ip(),
                                conn_rx,
                                super::RequestGuard::Loopback,
                            )
                            .await;
                        });
                    }
                }
            }
        });

        let mut tcp = TcpStream::connect(addr).await.unwrap();
        let (status, headers, body) = raw_exchange(
            &mut tcp,
            &format!(
                "HEAD /favicon.ico HTTP/1.1\r\nHost: {local_host}\r\nConnection: close\r\n\r\n"
            ),
        )
        .await;
        assert_eq!(status, 200);
        assert_eq!(
            find_header(&headers, "content-length"),
            Some(favicon_len.to_string().as_str())
        );
        assert!(body.is_empty());

        let mut tcp = TcpStream::connect(addr).await.unwrap();
        let (status, _, body) = raw_exchange(
            &mut tcp,
            &format!(
                "GET /icon-128.png HTTP/1.1\r\nHost: {local_host}\r\nConnection: close\r\n\r\n"
            ),
        )
        .await;
        assert_eq!(status, 200);
        assert_eq!(body, icon_128_body);

        let mut tcp = TcpStream::connect(addr).await.unwrap();
        let rpc_body = serde_json::to_string(&json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": { "protocolVersion": "2025-11-25" }
        }))
        .unwrap();
        let (status, _, body) = raw_exchange(
            &mut tcp,
            &format!(
                "POST /mcp HTTP/1.1\r\nHost: {local_host}\r\nAuthorization: Bearer {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{rpc_body}",
                local_token.token,
                rpc_body.len()
            ),
        )
        .await;
        assert_eq!(status, 200);
        let parsed: Value = serde_json::from_slice(&body).unwrap();
        let icons = parsed["result"]["serverInfo"]["icons"].as_array().unwrap();
        assert_eq!(icons.len(), 1, "HTTP loopback omits non-https icon URL");
        assert!(
            icons[0]["src"]
                .as_str()
                .unwrap()
                .starts_with("data:image/png;base64,")
        );

        let _ = shutdown_tx.send(true);
        let _ = accept_task.await;
    }
}

#[cfg(all(test, not(feature = "full-tests")))]
mod unit_tests {
    use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
    use serde_json::json;
    use sha2::{Digest, Sha256};
    use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
    use tokio::time::{Duration, advance};

    use super::{PrefixedStream, RequestGuard};
    use crate::http1::{HttpMethod, HttpRequest};
    use crate::oauth::OAuthRuntime;
    use crate::session::SessionTable;
    use crate::tokens::TokenStore;

    #[test]
    fn ping_is_answered_and_notifications_get_no_reply() {
        let journal = tempfile::tempdir().unwrap();
        let sessions = SessionTable::new();
        let verified = crate::tokens::VerifiedToken {
            id: "ping-token".to_owned(),
            agent_identity: "ping-agent".to_owned(),
        };
        let post = |body: serde_json::Value| {
            super::post_json_rpc(
                &crate::http1::HttpRequest::from_test_parts(
                    crate::http1::HttpMethod::Post,
                    vec![("content-type".to_owned(), "application/json".to_owned())],
                    serde_json::to_vec(&body).unwrap(),
                ),
                &sessions,
                &verified,
                journal.path(),
            )
        };
        let ping = post(json!({"jsonrpc": "2.0", "id": 7, "method": "ping"}));
        assert_eq!(ping.status, 200);
        let reply: serde_json::Value = serde_json::from_slice(&ping.body).unwrap();
        assert_eq!(reply["result"], json!({}));
        let note = post(json!({"jsonrpc": "2.0", "method": "notifications/initialized"}));
        assert_eq!(note.status, 202);
        assert!(note.body.is_empty());
    }

    #[tokio::test(start_paused = true)]
    async fn expired_post_sessions_return_404_and_can_initialize_again() {
        let journal = tempfile::tempdir().unwrap();
        let sessions = SessionTable::new();
        let verified = crate::tokens::VerifiedToken {
            id: "session-recovery-token".to_owned(),
            agent_identity: "session-recovery-agent".to_owned(),
        };
        let request = |method: &str, session: Option<&str>| {
            let mut headers = vec![("content-type".to_owned(), "application/json".to_owned())];
            if let Some(session) = session {
                headers.push(("mcp-session-id".to_owned(), session.to_owned()));
            }
            crate::http1::HttpRequest::from_test_parts(
                crate::http1::HttpMethod::Post,
                headers,
                serde_json::to_vec(&json!({
                    "jsonrpc": "2.0", "id": 1, "method": method,
                    "params": {"name": "search", "arguments": {"query": "needle"}},
                }))
                .unwrap(),
            )
        };
        let initialize = super::post_json_rpc(
            &request("initialize", None),
            &sessions,
            &verified,
            journal.path(),
        );
        assert_eq!(initialize.status, 200);
        let session = initialize.session_id.unwrap();
        let list = super::post_json_rpc(
            &request("tools/list", Some(&session)),
            &sessions,
            &verified,
            journal.path(),
        );
        assert_eq!(list.status, 200);

        advance(Duration::from_secs(30 * 60)).await;
        for method in [
            "tools/list",
            "tools/call",
            "initialize",
            "notifications/initialized",
        ] {
            let expired = super::post_json_rpc(
                &request(method, Some(&session)),
                &sessions,
                &verified,
                journal.path(),
            );
            assert_eq!(expired.status, 404, "expired session on {method}");
            assert!(expired.session_id.is_none());
        }

        let recovered = super::post_json_rpc(
            &request("initialize", None),
            &sessions,
            &verified,
            journal.path(),
        );
        assert_eq!(recovered.status, 200);
        let fresh_session = recovered.session_id.unwrap();
        assert_ne!(fresh_session, session);
        assert!(sessions.validate(&fresh_session, &verified.id).is_ok());
        let fresh_list = super::post_json_rpc(
            &request("tools/list", Some(&fresh_session)),
            &sessions,
            &verified,
            journal.path(),
        );
        assert_eq!(fresh_list.status, 200);
    }

    #[tokio::test]
    async fn same_bearer_initialization_reclaims_session_slots_and_serves_tools() {
        let journal = tempfile::Builder::new()
            .prefix("solstone-mcp-server-")
            .tempdir_in(crate::test_scratch())
            .expect("fixture journal directory");
        super::seed_indexed_note(journal.path());
        let sessions = SessionTable::new();
        let verified = crate::tokens::VerifiedToken {
            id: "session-reclaim-token".to_owned(),
            agent_identity: "session-reclaim-agent".to_owned(),
        };
        crate::permissions::PermissionStore::open(journal.path())
            .set_permission(
                &verified.id,
                crate::permissions::ReadPermission::default_whole_journal(),
            )
            .expect("fixture grants read permission");

        let request = |method: &str, session: Option<&str>, params: Option<serde_json::Value>| {
            let mut headers = vec![("content-type".to_owned(), "application/json".to_owned())];
            if let Some(session) = session {
                headers.push(("mcp-session-id".to_owned(), session.to_owned()));
            }
            let mut body = json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": method,
            });
            if let Some(params) = params {
                body["params"] = params;
            }
            HttpRequest::from_test_parts(
                HttpMethod::Post,
                headers,
                serde_json::to_vec(&body).unwrap(),
            )
        };

        let mut session_ids = Vec::new();
        for _ in 0..17 {
            let response = super::post_json_rpc(
                &request("initialize", None, None),
                &sessions,
                &verified,
                journal.path(),
            );
            assert_eq!(response.status, 200);
            let parsed: serde_json::Value =
                serde_json::from_slice(&response.body).expect("initialize body parses");
            assert_eq!(parsed["result"], crate::jsonrpc::initialize_result());
            let session_id = response.session_id.expect("session_id is present");
            session_ids.push(session_id);
        }
        let unique = session_ids
            .iter()
            .collect::<std::collections::HashSet<_>>()
            .len();
        assert_eq!(unique, 17);

        let evicted = super::post_json_rpc(
            &request("initialize", Some(&session_ids[0]), None),
            &sessions,
            &verified,
            journal.path(),
        );
        assert_eq!(evicted.status, 404);
        assert!(evicted.session_id.is_none());
        assert!(sessions.validate(&session_ids[16], &verified.id).is_ok());

        let newest_id = &session_ids[16];
        let list_response = super::post_json_rpc(
            &request("tools/list", Some(newest_id), None),
            &sessions,
            &verified,
            journal.path(),
        );
        assert_eq!(list_response.status, 200);
        let list_body: serde_json::Value =
            serde_json::from_slice(&list_response.body).expect("tools/list parses");
        let tools = list_body["result"]["tools"]
            .as_array()
            .expect("tools array");
        assert!(tools.iter().any(|tool| tool["name"] == "search"));

        let search_response = super::post_json_rpc(
            &request(
                "tools/call",
                Some(newest_id),
                Some(json!({"name": "search", "arguments": {"query": "needle", "limit": 10}})),
            ),
            &sessions,
            &verified,
            journal.path(),
        );
        assert_eq!(search_response.status, 200);
        let search_body: serde_json::Value =
            serde_json::from_slice(&search_response.body).expect("search call parses");
        assert!(search_body.get("error").is_none());
        let reference = search_body["result"]["structuredContent"]["results"][0]["reference"]
            .as_str()
            .expect("search returns reference");

        let fetch_response = super::post_json_rpc(
            &request(
                "tools/call",
                Some(newest_id),
                Some(json!({"name": "fetch", "arguments": {"reference": reference}})),
            ),
            &sessions,
            &verified,
            journal.path(),
        );
        assert_eq!(fetch_response.status, 200);
        let fetch_body: serde_json::Value =
            serde_json::from_slice(&fetch_response.body).expect("fetch call parses");
        assert!(fetch_body.get("error").is_none());
        assert_ne!(fetch_body["result"]["isError"], true);
        let fetched = &fetch_body["result"]["structuredContent"];
        assert_eq!(fetched["title"], "journal entry from 20260831");
        assert_eq!(fetched["date"], "20260831");
        assert_eq!(fetched["text"], "MCP fixture search needle");

        let unpermissioned = crate::tokens::VerifiedToken {
            id: "unpermissioned-reclaim-token".to_owned(),
            agent_identity: "unpermissioned-reclaim-agent".to_owned(),
        };
        let unperm_init = super::post_json_rpc(
            &request("initialize", None, None),
            &sessions,
            &unpermissioned,
            journal.path(),
        );
        assert_eq!(unperm_init.status, 200);
        let unperm_session = unperm_init
            .session_id
            .expect("unpermissioned session ID is present");
        let unperm_list = super::post_json_rpc(
            &request("tools/list", Some(&unperm_session), None),
            &sessions,
            &unpermissioned,
            journal.path(),
        );
        assert_eq!(unperm_list.status, 200);
        let unperm_body: serde_json::Value =
            serde_json::from_slice(&unperm_list.body).expect("unpermissioned tools list parses");
        let unperm_tools = unperm_body["result"]["tools"]
            .as_array()
            .expect("tools array");
        assert!(!unperm_tools.iter().any(|tool| tool["name"] == "search"));

        assert!(sessions.validate(newest_id, &verified.id).is_ok());
    }

    #[tokio::test]
    async fn prefixed_stream_replays_previously_read_bytes_before_the_socket() {
        let (mut writer, reader) = tokio::io::duplex(32);
        writer
            .write_all(b"socket-bytes")
            .await
            .expect("fixture writes socket bytes");
        writer.shutdown().await.expect("fixture closes writer");

        let mut stream = PrefixedStream::new(reader, b"preface-tail".to_vec());
        let mut bytes = Vec::new();
        stream
            .read_to_end(&mut bytes)
            .await
            .expect("prefixed stream reads");
        assert_eq!(bytes, b"preface-tailsocket-bytes");
    }

    #[test]
    fn handle_mcp_cross_runtime_and_unknown_bearer_auth_matches() {
        let journal = tempfile::Builder::new()
            .prefix("solstone-server-test-")
            .tempdir_in(crate::test_scratch())
            .unwrap();
        let unbound = OAuthRuntime::new(journal.path(), "https://mcp.test".to_owned());
        let bound = OAuthRuntime::new_bound(journal.path(), "http://127.0.0.1:7659".to_owned());

        let unbound_client = unbound
            .store
            .register_client(
                "https://client.example/cimd.json",
                vec!["http://127.0.0.1/callback".to_owned()],
                None,
                "192.0.2.1",
            )
            .unwrap();
        let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(b"pkce-verifier"));
        let unbound_pairing = unbound
            .store
            .generate_pairing_code_with_door("relay")
            .unwrap();
        let unbound_tx = unbound
            .store
            .create_transaction(
                &unbound_client.id,
                "http://127.0.0.1/callback",
                "https://mcp.test/mcp",
                "https://mcp.test",
                &challenge,
                "S256",
                None,
                "192.0.2.1",
            )
            .unwrap();
        let unbound_auth = unbound
            .store
            .complete_pairing(&unbound_tx, &unbound_pairing.code, &unbound.binding())
            .unwrap();
        let unbound_tokens = unbound
            .store
            .redeem_authorization_code(
                &unbound_auth.code,
                "https://client.example/cimd.json",
                "http://127.0.0.1/callback",
                "https://mcp.test/mcp",
                "pkce-verifier",
                &unbound.binding(),
            )
            .unwrap();

        let bound_pairing = bound
            .store
            .generate_pairing_code_with_door("local")
            .unwrap();
        let bound_tx = bound
            .store
            .create_transaction(
                &unbound_client.id,
                "http://127.0.0.1/callback",
                "http://127.0.0.1:7659/mcp",
                "http://127.0.0.1:7659",
                &challenge,
                "S256",
                None,
                "192.0.2.1",
            )
            .unwrap();
        let bound_auth = bound
            .store
            .complete_pairing(&bound_tx, &bound_pairing.code, &bound.binding())
            .unwrap();
        let bound_tokens = bound
            .store
            .redeem_authorization_code(
                &bound_auth.code,
                "https://client.example/cimd.json",
                "http://127.0.0.1/callback",
                "http://127.0.0.1:7659/mcp",
                "pkce-verifier",
                &bound.binding(),
            )
            .unwrap();

        let token_store = TokenStore::open(journal.path());
        let sessions = SessionTable::new();

        // 1. Unbound runtime evaluates bound token vs random unknown bearer
        let mut req_cross_to_unbound = HttpRequest::from_test_parts(
            HttpMethod::Post,
            vec![(
                "authorization".to_owned(),
                format!("Bearer {}", bound_tokens.access_token),
            )],
            Vec::new(),
        );
        req_cross_to_unbound.target = "/mcp".to_owned();

        let mut req_unknown_to_unbound = HttpRequest::from_test_parts(
            HttpMethod::Post,
            vec![(
                "authorization".to_owned(),
                "Bearer random-unknown-bearer-1".to_owned(),
            )],
            Vec::new(),
        );
        req_unknown_to_unbound.target = "/mcp".to_owned();

        let resp_cross = super::handle_mcp(
            &req_cross_to_unbound,
            &token_store,
            &sessions,
            journal.path(),
            &unbound,
            RequestGuard::None,
        );
        let resp_unknown = super::handle_mcp(
            &req_unknown_to_unbound,
            &token_store,
            &sessions,
            journal.path(),
            &unbound,
            RequestGuard::None,
        );

        assert_eq!(
            resp_cross.status, 401,
            "actual cross-runtime status on unbound runtime is {}",
            resp_cross.status
        );
        assert_eq!(resp_cross.status, resp_unknown.status);
        assert_eq!(resp_cross.body, resp_unknown.body);
        assert_eq!(resp_cross.extra_headers, resp_unknown.extra_headers);

        // 2. Bound runtime evaluates unbound token vs random unknown bearer
        let mut req_cross_to_bound = HttpRequest::from_test_parts(
            HttpMethod::Post,
            vec![(
                "authorization".to_owned(),
                format!("Bearer {}", unbound_tokens.access_token),
            )],
            Vec::new(),
        );
        req_cross_to_bound.target = "/mcp".to_owned();

        let mut req_unknown_to_bound = HttpRequest::from_test_parts(
            HttpMethod::Post,
            vec![(
                "authorization".to_owned(),
                "Bearer random-unknown-bearer-2".to_owned(),
            )],
            Vec::new(),
        );
        req_unknown_to_bound.target = "/mcp".to_owned();

        let resp_cross_b = super::handle_mcp(
            &req_cross_to_bound,
            &token_store,
            &sessions,
            journal.path(),
            &bound,
            RequestGuard::None,
        );
        let resp_unknown_b = super::handle_mcp(
            &req_unknown_to_bound,
            &token_store,
            &sessions,
            journal.path(),
            &bound,
            RequestGuard::None,
        );

        assert_eq!(
            resp_cross_b.status, 401,
            "actual cross-runtime status on bound runtime is {}",
            resp_cross_b.status
        );
        assert_eq!(resp_cross_b.status, resp_unknown_b.status);
        assert_eq!(resp_cross_b.body, resp_unknown_b.body);
        assert_eq!(resp_cross_b.extra_headers, resp_unknown_b.extra_headers);
    }

    #[test]
    fn static_bearer_key_accepted_on_both_binding_and_unbound_runtimes() {
        let journal = tempfile::Builder::new()
            .prefix("solstone-server-test-")
            .tempdir_in(crate::test_scratch())
            .unwrap();
        let unbound = OAuthRuntime::new(journal.path(), "https://mcp.test".to_owned());
        let bound = OAuthRuntime::new_bound(journal.path(), "http://127.0.0.1:7659".to_owned());

        let token_store = TokenStore::open(journal.path());
        let minted = token_store.create("test-bearer").unwrap();

        let req = HttpRequest::from_test_parts(
            HttpMethod::Post,
            vec![(
                "authorization".to_owned(),
                format!("Bearer {}", minted.token),
            )],
            Vec::new(),
        );

        let unbound_res = super::authenticate(
            &req,
            &token_store,
            &unbound.store,
            &unbound.binding(),
            unbound.fixed_resource_origin(),
            RequestGuard::None,
        );
        assert!(unbound_res.is_ok());

        let bound_res = super::authenticate(
            &req,
            &token_store,
            &bound.store,
            &bound.binding(),
            bound.fixed_resource_origin(),
            RequestGuard::None,
        );
        assert!(bound_res.is_ok());
    }

    #[test]
    fn a_paused_connection_still_gets_the_plain_401_for_any_credential_that_does_not_verify() {
        struct ClockResetGuard;
        impl Drop for ClockResetGuard {
            fn drop(&mut self) {
                crate::oauth::store::set_routine_now(None);
            }
        }
        let _guard = ClockResetGuard;
        let base_now = 1_800_000_000_i64;
        crate::oauth::store::set_routine_now(Some(base_now));

        let journal = tempfile::Builder::new()
            .prefix("solstone-server-test-")
            .tempdir_in(crate::test_scratch())
            .unwrap();
        let root = journal.path();
        std::fs::create_dir_all(root.join("config")).unwrap();
        std::fs::write(
            root.join("config/journal.json"),
            json!({"mcp_endpoint": {"byo_hostname": {
                "hostname": "journal.example", "enabled": true, "generation": 1
            }}})
            .to_string(),
        )
        .unwrap();
        let relay = OAuthRuntime::new_byo(root, "journal.example", 1);
        let binding = relay.binding();
        let client = relay
            .store
            .register_client(
                "https://client.example/c2_agent.json",
                vec!["http://127.0.0.1/callback".to_owned()],
                Some("C2 Agent".to_owned()),
                &relay.source_cohort(std::net::IpAddr::V4(std::net::Ipv4Addr::new(192, 0, 2, 1))),
            )
            .unwrap();
        let pairing = relay.store.generate_pairing_code_with_door("byo").unwrap();
        let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(b"verifier-c2"));
        let transaction = relay
            .store
            .create_transaction_with_generation(
                &client.id,
                "http://127.0.0.1/callback",
                binding.canonical(),
                "https://journal.example",
                &challenge,
                "S256",
                None,
                "192.0.2.1",
                binding.stored_grant_generation(),
            )
            .unwrap();
        let authorization = relay
            .store
            .complete_pairing_with_permission(
                &transaction,
                &pairing.code,
                Some(crate::permissions::ReadPermission::default_whole_journal()),
                &binding,
            )
            .unwrap();
        let tokens = relay
            .store
            .redeem_authorization_code(
                &authorization.code,
                &client.client_id,
                "http://127.0.0.1/callback",
                binding.canonical(),
                "verifier-c2",
                &binding,
            )
            .unwrap();
        let token_store = TokenStore::open(root);
        let key = token_store.create("c2-key").unwrap();
        let bearer_id = token_store.list().unwrap()[0].id.clone();
        for connection in [
            format!("oauth:{}", tokens.token_id),
            format!("bearer:{bearer_id}"),
        ] {
            crate::permissions::PermissionStore::open(root)
                .set_evaluation_only(&connection, "hold")
                .unwrap();
            crate::agent_state::set_owner_pause(
                root,
                &connection,
                crate::oauth::current_time(),
                &crate::tokens::SystemRandomSource,
            )
            .unwrap();
            assert!(
                crate::agent_state::is_owner_paused(root, &connection)
                    .unwrap()
                    .is_some()
            );
        }

        let auth = |runtime: &OAuthRuntime, token: &str| {
            let request = HttpRequest::from_test_parts(
                HttpMethod::Post,
                vec![("authorization".to_owned(), format!("Bearer {token}"))],
                Vec::new(),
            );
            super::authenticate(
                &request,
                &token_store,
                &runtime.store,
                &runtime.binding(),
                runtime.fixed_resource_origin(),
                RequestGuard::None,
            )
        };
        let assert_plain_401 =
            |case: &str, result: Result<crate::tokens::VerifiedToken, super::HttpResponse>| {
                let response = result
                    .err()
                    .unwrap_or_else(|| panic!("{case}: an unverified credential is refused"));
                assert_eq!(response.status, 401);
                assert!(!String::from_utf8_lossy(&response.body).contains("paused"));
            };

        // Fully verified credentials of paused connections pass authentication;
        // the pause gate answers them after it.
        assert!(auth(&relay, &tokens.access_token).is_ok());
        assert!(auth(&relay, &key.token).is_ok());

        // Unknown.
        assert_plain_401("unknown", auth(&relay, "not-a-token-anyone-was-given"));
        // Moved hostname: the owner's hostname changed, or was replaced.
        let moved = OAuthRuntime::new_byo(root, "journal.example", 2);
        assert_plain_401("moved hostname", auth(&moved, &tokens.access_token));
        let replaced = OAuthRuntime::new_byo(root, "other.example", 1);
        assert_plain_401("replaced hostname", auth(&replaced, &tokens.access_token));
        // Expired access token.
        crate::oauth::store::set_routine_now(Some(base_now + 3601));
        assert_plain_401("expired", auth(&relay, &tokens.access_token));
        crate::oauth::store::set_routine_now(Some(base_now));
        // Revoked.
        assert!(relay.store.revoke_grant_by_id(&tokens.token_id).unwrap());
        assert_plain_401("revoked grant", auth(&relay, &tokens.access_token));
        assert!(token_store.revoke_by_id(&bearer_id).unwrap());
        assert_plain_401("revoked key", auth(&relay, &key.token));
    }

    #[test]
    fn paused_tool_call_is_one_result_and_tools_list_hides_facets() {
        use serde_json::Value;
        use std::fs;

        struct ClockResetGuard;
        impl Drop for ClockResetGuard {
            fn drop(&mut self) {
                crate::oauth::store::set_routine_now(None);
            }
        }
        let _guard = ClockResetGuard;

        let base_now = 1_800_000_000_i64;
        crate::oauth::store::set_routine_now(Some(base_now));

        let journal = tempfile::Builder::new()
            .prefix("solstone-server-test-")
            .tempdir_in(crate::test_scratch())
            .unwrap();

        // Build one facet directory the way registry.rs journal_with_two_facets does
        let facet_id = "123e4567-e89b-42d3-a456-426614174000";
        let facet_dir = journal.path().join("facets").join("alpha");
        fs::create_dir_all(&facet_dir).unwrap();
        fs::write(
            facet_dir.join("facet.json"),
            json!({"id": facet_id, "title": "Alpha", "description": "Alpha details"}).to_string(),
        )
        .unwrap();

        // Issue OAuth grant with facets category and ReadScope::Facets with that facet id
        let relay = OAuthRuntime::new(journal.path(), "https://mcp.test".to_owned());
        let binding = relay.binding();
        let client = relay
            .store
            .register_client(
                "https://client.example/oauth_tool_agent.json",
                vec!["http://127.0.0.1/callback".to_owned()],
                Some("Tool Agent".to_owned()),
                &relay.source_cohort(std::net::IpAddr::V4(std::net::Ipv4Addr::new(192, 0, 2, 1))),
            )
            .unwrap();
        let pairing = relay
            .store
            .generate_pairing_code_with_door("relay")
            .unwrap();
        let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(b"verifier-tool-call"));
        let transaction = relay
            .store
            .create_transaction_with_generation(
                &client.id,
                "http://127.0.0.1/callback",
                binding.canonical(),
                "https://mcp.test",
                &challenge,
                "S256",
                None,
                "192.0.2.1",
                binding.stored_grant_generation(),
            )
            .unwrap();
        let authorization = relay
            .store
            .complete_pairing_with_permission(
                &transaction,
                &pairing.code,
                Some(crate::permissions::ReadPermission {
                    categories: vec!["facets".to_owned()],
                    scope: crate::permissions::ReadScope::Facets {
                        ids: vec![facet_id.to_owned()],
                    },
                }),
                &binding,
            )
            .unwrap();
        let tokens = relay
            .store
            .redeem_authorization_code(
                &authorization.code,
                &client.client_id,
                "http://127.0.0.1/callback",
                binding.canonical(),
                "verifier-tool-call",
                &binding,
            )
            .unwrap();
        let grant_id = tokens.token_id;

        let sessions = SessionTable::new();
        let verified = crate::tokens::VerifiedToken {
            id: format!("oauth:{}", grant_id),
            agent_identity: client.client_id.clone(),
        };

        let post = |method: &str, params: serde_json::Value, session: Option<&str>| {
            let mut headers = vec![("content-type".to_owned(), "application/json".to_owned())];
            if let Some(session) = session {
                headers.push(("mcp-session-id".to_owned(), session.to_owned()));
            }
            super::post_json_rpc(
                &crate::http1::HttpRequest::from_test_parts(
                    crate::http1::HttpMethod::Post,
                    headers,
                    serde_json::to_vec(&json!({
                        "jsonrpc": "2.0",
                        "id": 1,
                        "method": method,
                        "params": params,
                    }))
                    .unwrap(),
                ),
                &sessions,
                &verified,
                journal.path(),
            )
        };

        // Initialize to establish session
        let init_resp = post("initialize", json!({}), None);
        assert_eq!(init_resp.status, 200);
        let session_id = init_resp.session_id.unwrap();

        // 1. Before pause, tools/list for the oauth grant enumerates that facet id in a schema enum.
        // Record the tool names.
        let list_before = post("tools/list", json!({}), Some(&session_id));
        assert_eq!(list_before.status, 200);
        let list_before_json: Value = serde_json::from_slice(&list_before.body).unwrap();
        let tools_before = list_before_json["result"]["tools"].as_array().unwrap();
        let tool_names: Vec<String> = tools_before
            .iter()
            .map(|t| t["name"].as_str().unwrap().to_string())
            .collect();
        let list_before_str = serde_json::to_string(&list_before_json).unwrap();
        assert!(
            list_before_str.contains(facet_id),
            "tools/list before pause must enumerate facet id in schema enum"
        );

        // 2. Owner-pause the connection (`set_owner_pause` plus evaluation `hold`).
        // Permission `generation` is unchanged.
        let perm_gen_before = crate::permissions::PermissionStore::open(journal.path())
            .read()
            .unwrap()
            .permissions
            .into_iter()
            .find(|p| p.connection == verified.id)
            .unwrap()
            .generation;
        let now = crate::oauth::store::current_time();
        crate::agent_state::set_owner_pause(
            journal.path(),
            &verified.id,
            now,
            &crate::tokens::SystemRandomSource,
        )
        .unwrap();
        crate::permissions::PermissionStore::open(journal.path())
            .set_evaluation_only(&verified.id, "hold")
            .unwrap();
        let perm_gen_after = crate::permissions::PermissionStore::open(journal.path())
            .read()
            .unwrap()
            .permissions
            .into_iter()
            .find(|p| p.connection == verified.id)
            .unwrap()
            .generation;
        assert_eq!(perm_gen_before, perm_gen_after);

        // 3. tools/list names the same tools, the serialized body contains no facet id,
        // and there is no tools_list_changed anywhere in the JSON.
        // initialize is still a success result and does not advertise listChanged.
        let list_paused = post("tools/list", json!({}), Some(&session_id));
        assert_eq!(list_paused.status, 200);
        let list_paused_json: Value = serde_json::from_slice(&list_paused.body).unwrap();
        let tools_paused = list_paused_json["result"]["tools"].as_array().unwrap();
        let paused_tool_names: Vec<String> = tools_paused
            .iter()
            .map(|t| t["name"].as_str().unwrap().to_string())
            .collect();
        assert_eq!(tool_names, paused_tool_names);
        let list_paused_str = serde_json::to_string(&list_paused_json).unwrap();
        assert!(!list_paused_str.contains(facet_id));
        assert!(!list_paused_str.contains("tools_list_changed"));

        let init_paused = post("initialize", json!({}), None);
        assert_eq!(init_paused.status, 200);
        let init_paused_json: Value = serde_json::from_slice(&init_paused.body).unwrap();
        assert!(init_paused_json["result"].is_object());
        let init_str = serde_json::to_string(&init_paused_json).unwrap();
        assert!(!init_str.contains("listChanged"));

        // 4. tools/call for recall_memory with arguments {} and for list_facets with arguments {"nope":true}
        // are both JSON-RPC successes (result, not error). Both have result.isError == true and result.paused == true.
        // Neither is code -32001 or -32000. Do not compare the text content.
        let call_recall = post(
            "tools/call",
            json!({"name": "recall_memory", "arguments": {}}),
            Some(&session_id),
        );
        assert_eq!(call_recall.status, 200);
        let recall_json: Value = serde_json::from_slice(&call_recall.body).unwrap();
        assert!(recall_json.get("error").is_none());
        assert_eq!(recall_json["result"]["isError"], true);
        assert_eq!(recall_json["result"]["paused"], true);

        let call_facets = post(
            "tools/call",
            json!({"name": "list_facets", "arguments": {"nope": true}}),
            Some(&session_id),
        );
        assert_eq!(call_facets.status, 200);
        let facets_json: Value = serde_json::from_slice(&call_facets.body).unwrap();
        assert!(facets_json.get("error").is_none());
        assert_eq!(facets_json["result"]["isError"], true);
        assert_eq!(facets_json["result"]["paused"], true);

        // 5. read_activity for connection=<oauth id> returns those rows with paused: true, outcome refused,
        // and reason "it was paused, so nothing was read or saved."
        // paused_attempts.count is the number of paused calls.
        let act_page = crate::activity::read_activity(
            journal.path(),
            &crate::activity::ActivityQuery {
                connection: Some(verified.id.clone()),
                limit: 10,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(act_page.entries.len(), 2);
        for entry in &act_page.entries {
            assert!(entry.paused);
            assert_eq!(entry.outcome, crate::activity::RecordedOutcome::Refused);
            assert_eq!(
                entry.reason.as_deref(),
                Some("it was paused, so nothing was read or saved.")
            );
        }
        let pause_rec = crate::agent_state::is_owner_paused(journal.path(), &verified.id)
            .unwrap()
            .unwrap();
        let attempts = crate::agent_state::get_attempts_for_stamp(
            journal.path(),
            &verified.id,
            Some(&pause_rec.pause_id),
        )
        .unwrap();
        assert_eq!(attempts.count, 2);

        // 6. crate::run_mcp_probe on that paused connection for list_facets is not the paused tool result:
        // hold is served, so run_mcp_probe returns the normal tool result, not McpProbeError::PermissionDenied,
        // and the value has no paused field. recall_memory through the probe is still McpProbeError::InvalidTool.
        let probe_facets =
            crate::run_mcp_probe(journal.path(), &verified.id, "list_facets", &json!({}))
                .expect("hold is served, so run_mcp_probe returns normal tool result");
        assert!(probe_facets.get("paused").is_none());

        let probe_recall =
            crate::run_mcp_probe(journal.path(), &verified.id, "recall_memory", &json!({}));
        assert!(matches!(
            probe_recall,
            Err(crate::dispatch::McpProbeError::InvalidTool)
        ));

        // Direct check: with the owner-pause row removed and evaluation left at hold,
        // evaluate_connection_read is Snapshot for the original scope;
        // with evaluation other, it is Denied { reason: "unenforceable" }.
        crate::agent_state::clear_owner_pause(journal.path(), &verified.id).unwrap();
        let dec_hold = crate::permissions::evaluate_connection_read(journal.path(), &verified.id);
        match dec_hold {
            crate::permissions::PermissionDecision::Snapshot(snapshot) => {
                assert_eq!(
                    snapshot.scope,
                    solstone_core_indexer_query::ConnectionScope::ChosenFacets {
                        ids: [facet_id.to_owned()].into_iter().collect(),
                    }
                );
            }
            other => panic!("expected Snapshot for hold with original scope, got {other:?}"),
        }

        crate::permissions::PermissionStore::open(journal.path())
            .set_evaluation_only(&verified.id, "other")
            .unwrap();
        let dec_other = crate::permissions::evaluate_connection_read(journal.path(), &verified.id);
        assert_eq!(
            dec_other,
            crate::permissions::PermissionDecision::Denied {
                reason: "unenforceable",
            }
        );

        // Put the owner pause back before the rest of the test
        crate::permissions::PermissionStore::open(journal.path())
            .set_evaluation_only(&verified.id, "hold")
            .unwrap();
        crate::agent_state::set_owner_pause(
            journal.path(),
            &verified.id,
            now,
            &crate::tokens::SystemRandomSource,
        )
        .unwrap();

        // 7. A malformed agent-state.json makes tools/call and tools/list return permission_denied
        // (error.code == -32001, error.data.reason == "no_permission"), not the paused result.
        // No chronicle directory is created.
        let chronicle_dir = journal.path().join("chronicle");
        if chronicle_dir.exists() {
            fs::remove_dir_all(&chronicle_dir).unwrap();
        }
        fs::write(
            journal.path().join("mcp-endpoint/agent-state.json"),
            b"not valid json",
        )
        .unwrap();

        let malformed_list = post("tools/list", json!({}), Some(&session_id));
        let ml_json: Value = serde_json::from_slice(&malformed_list.body).unwrap();
        assert_eq!(ml_json["error"]["code"], -32001);
        assert_eq!(ml_json["error"]["data"]["reason"], "no_permission");

        let malformed_call = post(
            "tools/call",
            json!({"name": "recall_memory", "arguments": {}}),
            Some(&session_id),
        );
        let mc_json: Value = serde_json::from_slice(&malformed_call.body).unwrap();
        assert_eq!(mc_json["error"]["code"], -32001);
        assert_eq!(mc_json["error"]["data"]["reason"], "no_permission");

        assert!(
            !chronicle_dir.exists(),
            "no chronicle directory must be created on malformed agent-state.json"
        );

        // 8. Clear the bad file, pause again, tools/list while paused, then resume
        // (clear the owner pause and set evaluation enforce, and resume_refresh_expiry if the grant is past its refresh expiry).
        // The next tools/call in that same session carries tools_list_changed: true even though generation did not change.
        // A paused response never carries that flag.
        fs::remove_file(journal.path().join("mcp-endpoint/agent-state.json")).unwrap();
        let now = crate::oauth::store::current_time();
        crate::agent_state::set_owner_pause(
            journal.path(),
            &verified.id,
            now,
            &crate::tokens::SystemRandomSource,
        )
        .unwrap();
        crate::permissions::PermissionStore::open(journal.path())
            .set_evaluation_only(&verified.id, "hold")
            .unwrap();

        let list_paused2 = post("tools/list", json!({}), Some(&session_id));
        let lp2_json: Value = serde_json::from_slice(&list_paused2.body).unwrap();
        assert!(lp2_json["result"]["tools"].is_array());
        assert!(
            !serde_json::to_string(&lp2_json)
                .unwrap()
                .contains("tools_list_changed")
        );

        crate::agent_state::clear_owner_pause(journal.path(), &verified.id).unwrap();
        crate::permissions::PermissionStore::open(journal.path())
            .set_evaluation_only(&verified.id, "enforce")
            .unwrap();

        let call_resumed = post(
            "tools/call",
            json!({"name": "list_facets", "arguments": {}}),
            Some(&session_id),
        );
        let cr_json: Value = serde_json::from_slice(&call_resumed.body).unwrap();
        assert_eq!(cr_json["result"]["_meta"]["tools_list_changed"], true);

        // 9. Repeat the paused tools/call shape for an idle grant:
        // no owner-pause row, clock one second past refresh_expires_at, same result.paused body,
        // and paused_attempts stamp is that expiry's unix seconds (timestamp().to_string()).
        // Resume via resume_refresh_expiry only (no owner-pause row to clear). The next call is not the paused result.
        assert!(
            crate::agent_state::is_owner_paused(journal.path(), &verified.id)
                .unwrap()
                .is_none()
        );
        let expiry = relay
            .store
            .grant_refresh_expires_at(&grant_id)
            .unwrap()
            .unwrap();
        crate::oauth::store::set_routine_now(Some(expiry.as_second() + 1));

        let call_idle = post(
            "tools/call",
            json!({"name": "list_facets", "arguments": {}}),
            Some(&session_id),
        );
        let ci_json: Value = serde_json::from_slice(&call_idle.body).unwrap();
        assert_eq!(ci_json["result"]["isError"], true);
        assert_eq!(ci_json["result"]["paused"], true);

        let idle_attempts = crate::agent_state::get_attempts_for_stamp(
            journal.path(),
            &verified.id,
            Some(&expiry.as_second().to_string()),
        )
        .unwrap();
        assert_eq!(idle_attempts.count, 1);

        relay.store.resume_refresh_expiry(&grant_id).unwrap();

        let call_resumed_idle = post(
            "tools/call",
            json!({"name": "list_facets", "arguments": {}}),
            Some(&session_id),
        );
        let cri_json: Value = serde_json::from_slice(&call_resumed_idle.body).unwrap();
        assert!(cri_json["result"].get("paused").is_none());
    }

    #[tokio::test]
    async fn reconnected_source_recalls_and_names_the_agent() {
        use serde_json::Value;
        use std::net::{IpAddr, Ipv4Addr};

        struct ClockResetGuard;
        impl Drop for ClockResetGuard {
            fn drop(&mut self) {
                crate::oauth::store::set_routine_now(None);
            }
        }
        let _guard = ClockResetGuard;

        let journal = tempfile::Builder::new()
            .prefix("solstone-server-test-")
            .tempdir_in(crate::test_scratch())
            .unwrap();

        let hex = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
        let key =
            solstone_core_format::agent_memory::SourceKey::parse(format!("sha256:{hex}")).unwrap();

        let now = jiff::Timestamp::now();
        let _prepared = crate::memory::prepare_connection_memory(
            journal.path(),
            crate::memory::AuthenticatedMemorySource {
                verified_id: "bearer:setup",
                agent_identity: "bearer:setup",
                creation_label: "setup label",
                source: &key,
            },
            "north-star note",
            "op-1",
            None,
            now,
        )
        .unwrap();

        solstone_core_indexer_store::scan::scan_journal(journal.path(), true).unwrap();

        let relay = OAuthRuntime::new(journal.path(), "https://mcp.test".to_owned());
        let binding = relay.binding();
        let client = relay
            .store
            .register_client(
                "https://client.example/cimd.json",
                vec!["http://127.0.0.1/callback".to_owned()],
                Some("Reconnected Agent".to_owned()),
                &relay.source_cohort(IpAddr::V4(Ipv4Addr::new(192, 0, 2, 1))),
            )
            .unwrap();
        let pairing = relay
            .store
            .generate_pairing_code_with_door_and_reconnect("relay", Some(format!("source:{hex}")))
            .unwrap();
        let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(b"verifier-reconnect"));
        let transaction = relay
            .store
            .create_transaction_with_generation(
                &client.id,
                "http://127.0.0.1/callback",
                binding.canonical(),
                "https://mcp.test",
                &challenge,
                "S256",
                None,
                "192.0.2.1",
                binding.stored_grant_generation(),
            )
            .unwrap();
        let verified_id = relay
            .store
            .verify_pairing(&transaction, &pairing.code, &binding)
            .unwrap();
        let auth = relay
            .store
            .complete_confirm_pairing(
                &verified_id,
                Some(crate::oauth::store::ConsentChoice::read(
                    crate::permissions::ReadPermission::default_whole_journal(),
                )),
                &binding,
            )
            .unwrap()
            .unwrap();
        let tokens = relay
            .store
            .redeem_authorization_code(
                &auth.code,
                &client.client_id,
                "http://127.0.0.1/callback",
                binding.canonical(),
                "verifier-reconnect",
                &binding,
            )
            .unwrap();
        let new_id = tokens.token_id;

        assert_eq!(
            crate::agent_state::memory_source(journal.path(), &format!("oauth:{new_id}")).unwrap(),
            key
        );

        let sessions = SessionTable::new();
        let verified = crate::tokens::VerifiedToken {
            id: format!("oauth:{new_id}"),
            agent_identity: client.client_id.clone(),
        };

        let post = |method: &str, params: serde_json::Value, session: Option<&str>| {
            let mut headers = vec![("content-type".to_owned(), "application/json".to_owned())];
            if let Some(session) = session {
                headers.push(("mcp-session-id".to_owned(), session.to_owned()));
            }
            super::post_json_rpc(
                &crate::http1::HttpRequest::from_test_parts(
                    crate::http1::HttpMethod::Post,
                    headers,
                    serde_json::to_vec(&json!({
                        "jsonrpc": "2.0",
                        "id": 1,
                        "method": method,
                        "params": params,
                    }))
                    .unwrap(),
                ),
                &sessions,
                &verified,
                journal.path(),
            )
        };

        let init = post("initialize", json!({}), None);
        assert_eq!(init.status, 200);
        let session_id = init.session_id.unwrap();

        let call_res = post(
            "tools/call",
            json!({"name": "recall_memory", "arguments": {}}),
            Some(&session_id),
        );
        assert_eq!(call_res.status, 200);
        let resp_json: Value = serde_json::from_slice(&call_res.body).unwrap();
        assert!(
            serde_json::to_string(&resp_json)
                .unwrap()
                .contains("north-star note")
        );

        let conflict_err = match crate::memory::prepare_connection_memory(
            journal.path(),
            crate::memory::AuthenticatedMemorySource {
                verified_id: "bearer:setup",
                agent_identity: "bearer:setup",
                creation_label: "setup label",
                source: &key,
            },
            "different note text",
            "op-1",
            None,
            now,
        ) {
            Err(e) => e,
            Ok(_) => panic!("expected conflict error"),
        };
        assert!(
            conflict_err
                .to_string()
                .contains("operation identifier is bound to different bytes")
        );

        let pairing_normal = relay
            .store
            .generate_pairing_code_with_door("relay")
            .unwrap();
        let client_normal = relay
            .store
            .register_client(
                "https://normal.example/cimd.json",
                vec!["http://127.0.0.1/callback".to_owned()],
                Some("Normal Agent".to_owned()),
                &relay.source_cohort(IpAddr::V4(Ipv4Addr::new(192, 0, 2, 1))),
            )
            .unwrap();
        let challenge_normal = URL_SAFE_NO_PAD.encode(Sha256::digest(b"verifier-normal"));
        let tx_normal = relay
            .store
            .create_transaction_with_generation(
                &client_normal.id,
                "http://127.0.0.1/callback",
                binding.canonical(),
                "https://mcp.test",
                &challenge_normal,
                "S256",
                None,
                "192.0.2.1",
                binding.stored_grant_generation(),
            )
            .unwrap();
        let auth_normal = relay
            .store
            .complete_pairing_with_permission(
                &tx_normal,
                &pairing_normal.code,
                Some(crate::permissions::ReadPermission::default_whole_journal()),
                &binding,
            )
            .unwrap();
        let tokens_normal = relay
            .store
            .redeem_authorization_code(
                &auth_normal.code,
                &client_normal.client_id,
                "http://127.0.0.1/callback",
                binding.canonical(),
                "verifier-normal",
                &binding,
            )
            .unwrap();
        let untargeted_id = tokens_normal.token_id;
        assert!(
            crate::agent_state::get_memory_source(
                journal.path(),
                &format!("oauth:{untargeted_id}")
            )
            .unwrap()
            .is_none()
        );
    }

    #[test]
    fn post_json_rpc_negotiates_protocol_version_and_serves_resource_lists() {
        let journal = tempfile::Builder::new()
            .prefix("solstone-mcp-unit-res-")
            .tempdir_in(crate::test_scratch())
            .unwrap();
        let sessions = SessionTable::new();
        let verified = crate::tokens::VerifiedToken {
            id: "bearer:unit-res".to_owned(),
            agent_identity: "bearer:unit-res".to_owned(),
        };
        crate::permissions::PermissionStore::open(journal.path())
            .set_permission(
                &verified.id,
                crate::permissions::ReadPermission {
                    categories: vec!["photos".into(), "transcripts".into(), "audio_media".into()],
                    scope: crate::permissions::ReadScope::WholeJournal,
                },
            )
            .unwrap();

        let post = |body: serde_json::Value, extra: &[(&str, &str)]| {
            let mut headers = vec![("content-type".to_owned(), "application/json".to_owned())];
            for (k, v) in extra {
                headers.push(((*k).to_owned(), (*v).to_owned()));
            }
            super::post_json_rpc(
                &crate::http1::HttpRequest::from_test_parts(
                    crate::http1::HttpMethod::Post,
                    headers,
                    serde_json::to_vec(&body).unwrap(),
                ),
                &sessions,
                &verified,
                journal.path(),
            )
        };

        let init = post(
            json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "initialize",
                "params": {"protocolVersion": "2025-06-18"}
            }),
            &[],
        );
        assert_eq!(init.status, 200);
        let init_json: serde_json::Value = serde_json::from_slice(&init.body).unwrap();
        assert_eq!(init_json["result"]["protocolVersion"], "2025-06-18");
        assert_eq!(
            init_json["result"]["capabilities"],
            json!({"tools": {}, "resources": {}})
        );
        let sid = init.session_id.expect("session id");

        let bad_hdr = post(
            json!({"jsonrpc": "2.0", "id": 2, "method": "resources/list"}),
            &[
                ("mcp-session-id", &sid),
                ("mcp-protocol-version", "2099-01-01"),
            ],
        );
        assert_eq!(bad_hdr.status, 400);

        let templates = post(
            json!({
                "jsonrpc": "2.0",
                "id": 3,
                "method": "resources/templates/list",
                "params": {"_meta": {"progressToken": 3}}
            }),
            &[
                ("mcp-session-id", &sid),
                ("mcp-protocol-version", "2025-06-18"),
            ],
        );
        assert_eq!(templates.status, 200);
        let tpl_json: serde_json::Value = serde_json::from_slice(&templates.body).unwrap();
        let names: Vec<_> = tpl_json["result"]["resourceTemplates"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t["name"].as_str().unwrap())
            .collect();
        assert_eq!(
            names,
            vec!["journal_entry_picture", "transcript_audio_clip"]
        );
    }
}

#[cfg(test)]
mod output_language_tests {
    use super::ProtocolVersion;

    #[test]
    fn initialize_result_for_journal_reads_identity_language_and_respects_packaged_gate() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("config")).unwrap();
        std::fs::write(
            dir.path().join("config/journal.json"),
            r#"{"identity":{"language":"th"}}"#,
        )
        .unwrap();
        let all_ten = &[
            "en-US", "es-419", "de", "it", "te", "th", "hi", "my", "zh-Hans", "fr",
        ];
        let base = crate::jsonrpc::initialize_result_for(ProtocolVersion::LATEST);
        let en_only = super::initialize_result_for_journal(
            ProtocolVersion::LATEST,
            dir.path(),
            &["en-US"],
            None,
        );
        assert_eq!(en_only, base);
        let active = super::initialize_result_for_journal(
            ProtocolVersion::LATEST,
            dir.path(),
            all_ten,
            None,
        );
        let instructions = active["instructions"].as_str().unwrap();
        assert!(instructions.contains("Thai (th)"));
        assert!(instructions.starts_with(base["instructions"].as_str().unwrap()));

        // Hindi and absent/English controls.
        std::fs::write(
            dir.path().join("config/journal.json"),
            r#"{"identity":{"language":"hi"}}"#,
        )
        .unwrap();
        let hi = super::initialize_result_for_journal(
            ProtocolVersion::LATEST,
            dir.path(),
            all_ten,
            None,
        );
        assert!(hi["instructions"].as_str().unwrap().contains("Hindi (hi)"));

        // Burmese stays English for generated text even when packaged.
        for tag in ["my", "my-MM"] {
            std::fs::write(
                dir.path().join("config/journal.json"),
                format!(r#"{{"identity":{{"language":"{tag}"}}}}"#),
            )
            .unwrap();
            assert_eq!(
                super::initialize_result_for_journal(
                    ProtocolVersion::LATEST,
                    dir.path(),
                    all_ten,
                    None,
                ),
                base,
                "{tag}"
            );
        }

        std::fs::write(
            dir.path().join("config/journal.json"),
            r#"{"identity":{"language":"en-US"}}"#,
        )
        .unwrap();
        assert_eq!(
            super::initialize_result_for_journal(
                ProtocolVersion::LATEST,
                dir.path(),
                all_ten,
                None
            ),
            base
        );
    }
}

#[cfg(test)]
mod in_process_duplex_tests {
    use std::net::{IpAddr, Ipv4Addr};
    use std::sync::Arc;
    use std::time::Duration;

    use rcgen::{CertificateParams, KeyPair, PKCS_ECDSA_P256_SHA256};
    use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer, ServerName};
    use rustls::{ClientConfig, RootCertStore, ServerConfig};
    use serde_json::{Value, json};
    use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
    use tokio::sync::watch;
    use tokio::time::timeout;
    use tokio_rustls::TlsConnector;

    use crate::bridge_forwarder::in_process_channel;
    use crate::oauth::OAuthRuntime;

    use super::{ServerError, serve_in_process};

    const HOSTNAME: &str = "mcp.test";

    fn duplex_tls_configs() -> (Arc<ServerConfig>, Arc<ClientConfig>) {
        let key_pair = KeyPair::generate_for(&PKCS_ECDSA_P256_SHA256).expect("fixture key");
        let cert = CertificateParams::new(vec![HOSTNAME.to_owned()])
            .expect("fixture params")
            .self_signed(&key_pair)
            .expect("fixture certificate");
        let cert_der = CertificateDer::from(cert.der().to_vec());
        let key_der = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(key_pair.serialize_der()));
        let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        let mut server = ServerConfig::builder_with_provider(Arc::clone(&provider))
            .with_protocol_versions(&[&rustls::version::TLS13])
            .expect("TLS 1.3 server")
            .with_no_client_auth()
            .with_single_cert(vec![cert_der.clone()], key_der)
            .expect("server cert");
        server.alpn_protocols = vec![b"http/1.1".to_vec()];
        let mut roots = RootCertStore::empty();
        roots.add(cert_der).expect("root cert");
        let mut client = ClientConfig::builder_with_provider(provider)
            .with_protocol_versions(&[&rustls::version::TLS13])
            .expect("TLS 1.3 client")
            .with_root_certificates(roots)
            .with_no_client_auth();
        client.alpn_protocols = vec![b"http/1.1".to_vec()];
        (Arc::new(server), Arc::new(client))
    }

    #[tokio::test]
    async fn serve_in_process_preserves_proxy_v1_source_cohort_and_rejects_malformed_preface() {
        let (server_tls, client_tls) = duplex_tls_configs();
        let journal = tempfile::tempdir().expect("fixture journal");
        let oauth = Arc::new(OAuthRuntime::new(
            journal.path(),
            format!("https://{HOSTNAME}"),
        ));
        oauth
            .store
            .generate_pairing_code_with_door("relay")
            .expect("pairing code");

        let (listener, connector) = in_process_channel();
        let (shutdown_tx, shutdown_rx) = watch::channel(false);
        let server_task = tokio::spawn(serve_in_process(
            listener,
            server_tls,
            Arc::new(journal.path().to_path_buf()),
            Arc::clone(&oauth),
            shutdown_rx,
        ));

        // Positive: PROXY v1 source IP propagates into OAuth DCR source cohort.
        let mut raw = connector.connect().await.expect("duplex connect");
        raw.write_all(b"PROXY TCP4 198.51.100.12 127.0.0.1 4321 443\r\n")
            .await
            .unwrap();
        let tls_connector = TlsConnector::from(Arc::clone(&client_tls));
        let mut tls = tls_connector
            .connect(ServerName::try_from(HOSTNAME).unwrap(), raw)
            .await
            .expect("TLS handshake over duplex");
        let body = serde_json::to_vec(&json!({
            "redirect_uris": ["http://127.0.0.1/callback"],
            "token_endpoint_auth_method": "none",
        }))
        .unwrap();
        let request = format!(
            "POST /register HTTP/1.1\r\nHost: {HOSTNAME}\r\nConnection: close\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
            body.len(),
            std::str::from_utf8(&body).unwrap()
        );
        tls.write_all(request.as_bytes()).await.unwrap();
        tls.flush().await.unwrap();
        let mut response = Vec::new();
        let mut chunk = [0_u8; 4096];
        timeout(Duration::from_secs(5), async {
            loop {
                match tls.read(&mut chunk).await {
                    Ok(0) => break,
                    Ok(n) => {
                        response.extend_from_slice(&chunk[..n]);
                        if response.windows(4).any(|w| w == b"\r\n\r\n") {
                            break;
                        }
                    }
                    Err(err) if err.kind() == std::io::ErrorKind::UnexpectedEof => break,
                    Err(err) => panic!("unexpected TLS read error: {err}"),
                }
            }
        })
        .await
        .expect("HTTP response");
        let response_text = String::from_utf8_lossy(&response);
        assert!(
            response_text.starts_with("HTTP/1.1 201 "),
            "unexpected status: {response_text}"
        );

        let expected_cohort = oauth.source_cohort(IpAddr::V4(Ipv4Addr::new(198, 51, 100, 12)));
        let loopback_cohort = oauth.source_cohort(IpAddr::V4(Ipv4Addr::LOCALHOST));
        assert_ne!(expected_cohort, loopback_cohort);
        let stored: Value = serde_json::from_slice(
            &std::fs::read(journal.path().join("mcp-endpoint/oauth.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(
            stored["clients"][0]["source"].as_str(),
            Some(expected_cohort.as_str())
        );

        // Negative twin: missing/malformed PROXY v1 preface closes before TLS completes.
        let mut bad_raw = connector.connect().await.expect("duplex connect");
        bad_raw.write_all(b"NOTPROXY\r\n").await.unwrap();
        let bad_tls = timeout(
            Duration::from_secs(5),
            tls_connector.connect(ServerName::try_from(HOSTNAME).unwrap(), bad_raw),
        )
        .await
        .expect("malformed preface rejected promptly");
        assert!(bad_tls.is_err());

        shutdown_tx.send_replace(true);
        drop(connector);
        assert_eq!(
            timeout(Duration::from_secs(5), server_task)
                .await
                .unwrap()
                .unwrap(),
            Ok(())
        );
    }

    #[tokio::test]
    async fn serve_in_process_teardown_polarity_distinguishes_shutdown_from_unexpected_drop() {
        let (server_tls, _client_tls) = duplex_tls_configs();
        let journal = tempfile::tempdir().expect("fixture journal");
        let root = Arc::new(journal.path().to_path_buf());
        let oauth = Arc::new(OAuthRuntime::new(
            journal.path(),
            format!("https://{HOSTNAME}"),
        ));

        // 1. send_replace(true) + dropped connector (even if connector drops before changed() polls) -> Ok(()).
        let (listener, connector) = in_process_channel();
        let (shutdown_tx, shutdown_rx) = watch::channel(false);
        let task = tokio::spawn(serve_in_process(
            listener,
            Arc::clone(&server_tls),
            Arc::clone(&root),
            Arc::clone(&oauth),
            shutdown_rx,
        ));
        tokio::task::yield_now().await;
        shutdown_tx.send_replace(true);
        drop(connector);
        assert_eq!(
            timeout(Duration::from_secs(2), task)
                .await
                .unwrap()
                .unwrap(),
            Ok(())
        );

        // 2. Dropped watch::Sender<bool> + dropped connector -> Ok(()).
        let (listener, connector) = in_process_channel();
        let (shutdown_tx, shutdown_rx) = watch::channel(false);
        let task = tokio::spawn(serve_in_process(
            listener,
            Arc::clone(&server_tls),
            Arc::clone(&root),
            Arc::clone(&oauth),
            shutdown_rx,
        ));
        tokio::task::yield_now().await;
        drop(shutdown_tx);
        drop(connector);
        assert_eq!(
            timeout(Duration::from_secs(2), task)
                .await
                .unwrap()
                .unwrap(),
            Ok(())
        );

        // 3. Negative twin: connector dropped without shutdown -> Err(ServerError::Accept) and active peer aborted.
        let (listener, connector) = in_process_channel();
        let (_keep_shutdown, shutdown_rx) = watch::channel(false);
        let task = tokio::spawn(serve_in_process(
            listener,
            server_tls,
            root,
            oauth,
            shutdown_rx,
        ));
        let mut active_peer = connector.connect().await.expect("active duplex peer");
        tokio::task::yield_now().await;
        drop(connector);
        assert_eq!(
            timeout(Duration::from_secs(2), task)
                .await
                .unwrap()
                .unwrap(),
            Err(ServerError::Accept)
        );
        let mut buf = [0_u8; 8];
        assert_eq!(
            timeout(Duration::from_secs(2), active_peer.read(&mut buf))
                .await
                .unwrap()
                .unwrap(),
            0
        );
    }
}

#[cfg(test)]
mod http_error_tests {
    use super::http_error_response;
    use crate::http1::Http1Error;

    #[test]
    fn body_size_refusal_states_the_reader_limit() {
        let refusal = http_error_response(Http1Error::BodyTooLarge);
        assert_eq!(refusal.status, 413);
        assert_eq!(refusal.content_type, Some("text/plain; charset=utf-8"));
        assert_eq!(refusal.body, b"HTTP request body exceeds 200 KiB");
        assert!(refusal.close);
    }
}

#[cfg(test)]
mod cors_tests {
    use std::net::{IpAddr, Ipv4Addr};
    use std::sync::Arc;

    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::sync::watch;

    use super::{RequestGuard, serve_stream};
    use crate::oauth::OAuthRuntime;
    use crate::session::SessionTable;
    use crate::tokens::TokenStore;

    const TB_ORIGIN: &str = "https://app.thunderbolt.io";
    const SOURCE: IpAddr = IpAddr::V4(Ipv4Addr::new(198, 51, 100, 10));

    struct RawResponse {
        status: u16,
        headers: Vec<(String, String)>,
        body: Vec<u8>,
    }

    impl RawResponse {
        fn header(&self, name: &str) -> Option<&str> {
            self.headers
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case(name))
                .map(|(_, v)| v.as_str())
        }

        fn has_any_cors_header(&self) -> bool {
            self.headers
                .iter()
                .any(|(k, _)| k.to_ascii_lowercase().starts_with("access-control-"))
        }
    }

    async fn exchange(
        journal_root: &std::path::Path,
        oauth: Arc<OAuthRuntime>,
        guard: RequestGuard,
        raw_request: &str,
    ) -> RawResponse {
        let (mut client, server) = tokio::io::duplex(16 * 1024);
        let root = Arc::new(journal_root.to_path_buf());
        let sessions = Arc::new(SessionTable::new());
        let (_tx, shutdown) = watch::channel(false);
        let server_task = tokio::spawn(serve_stream(
            server, root, oauth, sessions, SOURCE, shutdown, guard,
        ));
        client.write_all(raw_request.as_bytes()).await.unwrap();
        client.shutdown().await.unwrap();
        let mut raw = Vec::new();
        client.read_to_end(&mut raw).await.unwrap();
        let _ = server_task.await.unwrap();

        let split = raw
            .windows(4)
            .position(|w| w == b"\r\n\r\n")
            .expect("HTTP response terminator");
        let head = std::str::from_utf8(&raw[..split]).unwrap();
        let body = raw[split + 4..].to_vec();
        let mut lines = head.split("\r\n");
        let status_line = lines.next().unwrap();
        let status: u16 = status_line
            .split_whitespace()
            .nth(1)
            .unwrap()
            .parse()
            .unwrap();
        let headers = lines
            .filter_map(|line| line.split_once(':'))
            .map(|(k, v)| (k.trim().to_owned(), v.trim().to_owned()))
            .collect();
        RawResponse {
            status,
            headers,
            body,
        }
    }

    #[tokio::test]
    async fn byo_authorize_navigation_reaches_pairing_without_cross_origin_reads() {
        let journal = tempfile::tempdir_in(crate::test_scratch()).unwrap();
        let root = journal.path();
        std::fs::create_dir_all(root.join("config")).unwrap();
        std::fs::write(
            root.join("config/journal.json"),
            r#"{"mcp_endpoint":{"byo_hostname":{"hostname":"mcp.example.com","enabled":true,"generation":1}}}"#,
        )
        .unwrap();
        let oauth = Arc::new(OAuthRuntime::new_byo(root, "mcp.example.com", 1));
        let guard = RequestGuard::ByoHostname {
            canonical_hostname: Arc::from("mcp.example.com"),
        };
        let redirect = "https://chatgpt.com/connector_platform_oauth_redirect";
        let client_id = "oauth:dcr:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA";
        oauth
            .store
            .register_client(
                client_id,
                vec![redirect.to_owned()],
                None,
                &oauth.source_cohort(SOURCE),
            )
            .unwrap();
        let target = format!(
            "/authorize?client_id={client_id}&redirect_uri={redirect}&response_type=code&code_challenge=E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM&code_challenge_method=S256&resource=https://mcp.example.com/mcp&state=test"
        );
        let navigation = format!(
            "GET {target} HTTP/1.1\r\nHost: mcp.example.com\r\nSec-Fetch-Site: cross-site\r\nSec-Fetch-Mode: navigate\r\nSec-Fetch-Dest: document\r\nConnection: close\r\n\r\n"
        );
        let closed = exchange(root, oauth.clone(), guard.clone(), &navigation).await;
        assert_eq!(closed.status, 403);
        assert!(!closed.has_any_cors_header());
        let html = std::str::from_utf8(&closed.body).unwrap();
        assert!(
            closed
                .header("content-type")
                .unwrap()
                .starts_with("text/html"),
            "{html}"
        );
        assert!(!html.contains("transaction_id"));

        oauth.store.generate_pairing_code_with_door("byo").unwrap();
        let open = exchange(root, oauth.clone(), guard.clone(), &navigation).await;
        assert_eq!(open.status, 200);
        assert!(!open.has_any_cors_header());
        let form = String::from_utf8(open.body).unwrap();
        assert!(form.contains("name=\"transaction_id\""));
        assert!(form.contains("name=\"pairing_code\""));

        let foreign = "Origin: https://chatgpt.com\r\n";
        let auth = target.as_str();
        let metadata = "/.well-known/oauth-authorization-server";
        let css = "/authorize/assets/design.css";
        for (method, path, mode, dest, origin) in [
            ("GET", auth, "cors", "empty", foreign),
            ("GET", auth, "navigate", "iframe", ""),
            ("GET", auth, "no-cors", "image", ""),
            ("GET", auth, "navigate", "document", foreign),
            ("POST", "/authorize", "navigate", "document", ""),
            ("GET", css, "navigate", "document", ""),
            ("GET", "/mcp", "navigate", "document", ""),
            ("GET", metadata, "navigate", "document", ""),
        ] {
            let req = format!(
                "{method} {path} HTTP/1.1\r\nHost: mcp.example.com\r\nSec-Fetch-Site: cross-site\r\nSec-Fetch-Mode: {mode}\r\nSec-Fetch-Dest: {dest}\r\n{origin}Connection: close\r\n\r\n"
            );
            let resp = exchange(root, oauth.clone(), guard.clone(), &req).await;
            assert_eq!(resp.status, 403, "{req}");
            assert_eq!(resp.body, b"cross_origin_blocked", "{req}");
            assert!(!resp.has_any_cors_header());
        }
    }

    #[tokio::test]
    async fn thunderbolt_preflight_and_actual_responses_on_solstone_me_route() {
        let journal = tempfile::Builder::new()
            .prefix("solstone-cors-")
            .tempdir_in(crate::test_scratch())
            .unwrap();
        let oauth = Arc::new(OAuthRuntime::new(
            journal.path(),
            "https://test1234.solstone.me".to_owned(),
        ));
        let token = TokenStore::open(journal.path())
            .create("cors-test")
            .unwrap();

        // All 5 admitted routes answer 204 on valid preflight with route-specific methods and no ACAC.
        for (path, req_method, expected_allow_methods) in [
            ("/.well-known/oauth-protected-resource", "GET", "GET"),
            ("/.well-known/oauth-authorization-server", "GET", "GET"),
            ("/register", "POST", "POST"),
            ("/token", "POST", "POST"),
            ("/mcp", "POST", "GET, POST, DELETE"),
            ("/mcp", "DELETE", "GET, POST, DELETE"),
            ("/mcp", "GET", "GET, POST, DELETE"),
        ] {
            let req = format!(
                "OPTIONS {path} HTTP/1.1\r\nHost: test1234.solstone.me\r\nOrigin: {TB_ORIGIN}\r\nAccess-Control-Request-Method: {req_method}\r\nConnection: close\r\n\r\n"
            );
            let resp = exchange(journal.path(), Arc::clone(&oauth), RequestGuard::None, &req).await;
            assert_eq!(resp.status, 204, "{path} {req_method}");
            assert_eq!(resp.header("access-control-allow-origin"), Some(TB_ORIGIN));
            assert_eq!(
                resp.header("access-control-allow-methods"),
                Some(expected_allow_methods)
            );
            assert!(resp.header("access-control-allow-headers").is_some());
            assert_eq!(
                resp.header("access-control-expose-headers"),
                Some("Mcp-Session-Id, WWW-Authenticate")
            );
            assert_eq!(resp.header("access-control-max-age"), Some("600"));
            assert_eq!(
                resp.header("vary"),
                Some("Origin, Access-Control-Request-Method, Access-Control-Request-Headers")
            );
            assert!(resp.header("access-control-allow-credentials").is_none());
        }
        // Closed-window OPTIONS /register must not create oauth.json.
        assert!(!journal.path().join("mcp-endpoint/oauth.json").exists());

        // Actual POST /register while closed returns 403 RFC 7591 JSON with CORS headers.
        let body = r#"{"redirect_uris":["https://app.thunderbolt.io/oauth/callback"]}"#;
        let reg_req = format!(
            "POST /register HTTP/1.1\r\nHost: test1234.solstone.me\r\nOrigin: {TB_ORIGIN}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        let reg_resp = exchange(
            journal.path(),
            Arc::clone(&oauth),
            RequestGuard::None,
            &reg_req,
        )
        .await;
        assert_eq!(reg_resp.status, 403);
        assert_eq!(reg_resp.header("content-type"), Some("application/json"));
        assert_eq!(
            reg_resp.header("access-control-allow-origin"),
            Some(TB_ORIGIN)
        );
        assert_eq!(
            reg_resp.header("access-control-expose-headers"),
            Some("Mcp-Session-Id, WWW-Authenticate")
        );
        assert_eq!(reg_resp.header("vary"), Some("Origin"));
        assert!(
            reg_resp
                .header("access-control-allow-credentials")
                .is_none()
        );
        let reg_json: serde_json::Value = serde_json::from_slice(&reg_resp.body).unwrap();
        assert_eq!(reg_json["error"], "access_denied");
        assert!(!journal.path().join("mcp-endpoint/oauth.json").exists());

        // Unauthenticated POST /mcp returns 401 with WWW-Authenticate + CORS headers.
        let unauth_mcp = format!(
            "POST /mcp HTTP/1.1\r\nHost: test1234.solstone.me\r\nOrigin: {TB_ORIGIN}\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{{}}"
        );
        let unauth_resp = exchange(
            journal.path(),
            Arc::clone(&oauth),
            RequestGuard::None,
            &unauth_mcp,
        )
        .await;
        assert_eq!(unauth_resp.status, 401);
        assert!(unauth_resp.header("www-authenticate").is_some());
        assert_eq!(
            unauth_resp.header("access-control-allow-origin"),
            Some(TB_ORIGIN)
        );
        assert_eq!(
            unauth_resp.header("access-control-expose-headers"),
            Some("Mcp-Session-Id, WWW-Authenticate")
        );
        assert_eq!(unauth_resp.header("vary"), Some("Origin"));
        assert!(
            unauth_resp
                .header("access-control-allow-credentials")
                .is_none()
        );

        // Authenticated GET /mcp returns 405 Allow: POST, DELETE with CORS headers.
        let get_mcp = format!(
            "GET /mcp HTTP/1.1\r\nHost: test1234.solstone.me\r\nOrigin: {TB_ORIGIN}\r\nAuthorization: Bearer {}\r\nConnection: close\r\n\r\n",
            token.token
        );
        let get_mcp_resp = exchange(
            journal.path(),
            Arc::clone(&oauth),
            RequestGuard::None,
            &get_mcp,
        )
        .await;
        assert_eq!(get_mcp_resp.status, 405);
        assert_eq!(get_mcp_resp.header("allow"), Some("POST, DELETE"));
        assert_eq!(
            get_mcp_resp.header("access-control-allow-origin"),
            Some(TB_ORIGIN)
        );
        assert_eq!(
            get_mcp_resp.header("access-control-expose-headers"),
            Some("Mcp-Session-Id, WWW-Authenticate")
        );
        assert_eq!(get_mcp_resp.header("vary"), Some("Origin"));
        assert!(
            get_mcp_resp
                .header("access-control-allow-credentials")
                .is_none()
        );
    }

    #[tokio::test]
    async fn disallowed_origins_methods_and_routes_emit_no_cors_headers() {
        let journal = tempfile::Builder::new()
            .prefix("solstone-cors-deny-")
            .tempdir_in(crate::test_scratch())
            .unwrap();
        let oauth = Arc::new(OAuthRuntime::new(
            journal.path(),
            "https://test1234.solstone.me".to_owned(),
        ));
        let token = TokenStore::open(journal.path())
            .create("cors-deny")
            .unwrap();

        // Disallowed, malformed, or duplicate Origin headers get 405 (before auth on /mcp) and no CORS headers.
        for origin_headers in [
            "Origin: https://evil.example\r\n",
            "Origin: https://app.thunderbolt.io.evil\r\n",
            "Origin: http://app.thunderbolt.io\r\n",
            "Origin: https://app.thunderbolt.io:443\r\n",
            "Origin: https://app.thunderbolt.io/\r\n",
            "Origin: https://app.thunderbolt.io\r\nOrigin: https://app.thunderbolt.io\r\n",
            "",
        ] {
            let opt_mcp = format!(
                "OPTIONS /mcp HTTP/1.1\r\nHost: test1234.solstone.me\r\n{origin_headers}Access-Control-Request-Method: POST\r\nConnection: close\r\n\r\n"
            );
            let resp = exchange(
                journal.path(),
                Arc::clone(&oauth),
                RequestGuard::None,
                &opt_mcp,
            )
            .await;
            assert_eq!(resp.status, 405, "{origin_headers:?}");
            assert_eq!(resp.header("allow"), Some("POST, DELETE"));
            assert!(!resp.has_any_cors_header(), "{origin_headers:?}");

            let get_meta = format!(
                "GET /.well-known/oauth-protected-resource HTTP/1.1\r\nHost: test1234.solstone.me\r\n{origin_headers}Connection: close\r\n\r\n"
            );
            let meta_resp = exchange(
                journal.path(),
                Arc::clone(&oauth),
                RequestGuard::None,
                &get_meta,
            )
            .await;
            assert_eq!(meta_resp.status, 200);
            assert!(!meta_resp.has_any_cors_header(), "{origin_headers:?}");
        }

        // Disallowed, lowercase, missing, or duplicate Access-Control-Request-Method fails preflight closed.
        for (path, acrm_headers, expected_allow) in [
            (
                "/.well-known/oauth-protected-resource",
                "Access-Control-Request-Method: POST\r\n",
                "GET",
            ),
            (
                "/register",
                "Access-Control-Request-Method: GET\r\n",
                "POST",
            ),
            (
                "/mcp",
                "Access-Control-Request-Method: PUT\r\n",
                "POST, DELETE",
            ),
            (
                "/mcp",
                "Access-Control-Request-Method: post\r\n",
                "POST, DELETE",
            ),
            ("/mcp", "", "POST, DELETE"),
            (
                "/mcp",
                "Access-Control-Request-Method: POST\r\nAccess-Control-Request-Method: POST\r\n",
                "POST, DELETE",
            ),
        ] {
            let req = format!(
                "OPTIONS {path} HTTP/1.1\r\nHost: test1234.solstone.me\r\nOrigin: {TB_ORIGIN}\r\n{acrm_headers}Connection: close\r\n\r\n"
            );
            let resp = exchange(journal.path(), Arc::clone(&oauth), RequestGuard::None, &req).await;
            assert_eq!(resp.status, 405, "{path} {acrm_headers:?}");
            assert_eq!(resp.header("allow"), Some(expected_allow));
            assert!(!resp.has_any_cors_header(), "{path} {acrm_headers:?}");
        }

        // Exact-target /mcp invariant: /mcp?x=1 never gets CORS on OPTIONS or authenticated POST.
        let opt_query = format!(
            "OPTIONS /mcp?x=1 HTTP/1.1\r\nHost: test1234.solstone.me\r\nOrigin: {TB_ORIGIN}\r\nAccess-Control-Request-Method: POST\r\nConnection: close\r\n\r\n"
        );
        let opt_query_resp = exchange(
            journal.path(),
            Arc::clone(&oauth),
            RequestGuard::None,
            &opt_query,
        )
        .await;
        assert_eq!(opt_query_resp.status, 404);
        assert!(!opt_query_resp.has_any_cors_header());

        let post_query = format!(
            "POST /mcp?x=1 HTTP/1.1\r\nHost: test1234.solstone.me\r\nOrigin: {TB_ORIGIN}\r\nAuthorization: Bearer {}\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{{}}",
            token.token
        );
        let post_query_resp = exchange(
            journal.path(),
            Arc::clone(&oauth),
            RequestGuard::None,
            &post_query,
        )
        .await;
        assert_eq!(post_query_resp.status, 404);
        assert!(!post_query_resp.has_any_cors_header());

        // /authorize and /authorize/assets/* never receive CORS headers on any method.
        for (method, path, expected_status, expected_allow) in [
            ("GET", "/authorize", 403, None),
            ("POST", "/authorize", 400, None),
            ("OPTIONS", "/authorize", 405, Some("GET, POST")),
            ("GET", "/authorize/assets/design.css", 200, None),
            ("OPTIONS", "/authorize/assets/design.css", 404, None),
            ("OPTIONS", "/unknown", 404, None),
        ] {
            let req = format!(
                "{method} {path} HTTP/1.1\r\nHost: test1234.solstone.me\r\nOrigin: {TB_ORIGIN}\r\nAccess-Control-Request-Method: GET\r\nConnection: close\r\n\r\n"
            );
            let resp = exchange(journal.path(), Arc::clone(&oauth), RequestGuard::None, &req).await;
            assert_eq!(resp.status, expected_status, "{method} {path}");
            if let Some(allow) = expected_allow {
                assert_eq!(resp.header("allow"), Some(allow));
            }
            assert!(!resp.has_any_cors_header(), "{method} {path}");
        }
    }

    #[tokio::test]
    async fn non_solstone_me_doors_never_emit_cors_headers_on_options_get_or_post() {
        let journal = tempfile::Builder::new()
            .prefix("solstone-cors-doors-")
            .tempdir_in(crate::test_scratch())
            .unwrap();
        let local_oauth = Arc::new(OAuthRuntime::new_bound(
            journal.path(),
            "http://127.0.0.1:7659".to_owned(),
        ));
        let lan_oauth = Arc::new(OAuthRuntime::new_lan_door(journal.path()));
        let byo_oauth = Arc::new(OAuthRuntime::new_byo(journal.path(), "mcp.example.com", 1));

        // Loopback and IpLiteral: OPTIONS returns 405 (no CORS), GET returns normal status with NO CORS,
        // POST returns 403 cross_origin_blocked with NO CORS.
        for (guard, oauth, host) in [
            (RequestGuard::Loopback, local_oauth, "127.0.0.1:7659"),
            (
                RequestGuard::IpLiteral { port: 7660 },
                lan_oauth,
                "192.168.1.10:7660",
            ),
        ] {
            let opt_mcp = format!(
                "OPTIONS /mcp HTTP/1.1\r\nHost: {host}\r\nOrigin: {TB_ORIGIN}\r\nAccess-Control-Request-Method: POST\r\nConnection: close\r\n\r\n"
            );
            let opt_resp =
                exchange(journal.path(), Arc::clone(&oauth), guard.clone(), &opt_mcp).await;
            assert_eq!(opt_resp.status, 405, "{host} OPTIONS /mcp");
            assert_eq!(opt_resp.header("allow"), Some("POST, DELETE"));
            assert!(!opt_resp.has_any_cors_header(), "{host} OPTIONS /mcp");

            let get_meta = format!(
                "GET /.well-known/oauth-protected-resource HTTP/1.1\r\nHost: {host}\r\nOrigin: {TB_ORIGIN}\r\nConnection: close\r\n\r\n"
            );
            let get_meta_resp =
                exchange(journal.path(), Arc::clone(&oauth), guard.clone(), &get_meta).await;
            assert_eq!(get_meta_resp.status, 200, "{host} GET well-known");
            assert!(
                !get_meta_resp.has_any_cors_header(),
                "{host} GET well-known"
            );

            let get_mcp = format!(
                "GET /mcp HTTP/1.1\r\nHost: {host}\r\nOrigin: {TB_ORIGIN}\r\nConnection: close\r\n\r\n"
            );
            let get_mcp_resp =
                exchange(journal.path(), Arc::clone(&oauth), guard.clone(), &get_mcp).await;
            assert_eq!(get_mcp_resp.status, 401, "{host} GET /mcp");
            assert!(!get_mcp_resp.has_any_cors_header(), "{host} GET /mcp");

            let post_mcp = format!(
                "POST /mcp HTTP/1.1\r\nHost: {host}\r\nOrigin: {TB_ORIGIN}\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{{}}"
            );
            let post_resp = exchange(journal.path(), oauth, guard, &post_mcp).await;
            assert_eq!(post_resp.status, 403, "{host} POST /mcp");
            assert_eq!(post_resp.body, b"cross_origin_blocked");
            assert!(!post_resp.has_any_cors_header(), "{host} POST /mcp");
        }

        // ByoHostname: cross-origin OPTIONS, GET, and POST are all blocked with 403 cross_origin_blocked and no CORS.
        let byo_guard = RequestGuard::ByoHostname {
            canonical_hostname: Arc::from("mcp.example.com"),
        };
        for (method, path) in [
            ("OPTIONS", "/mcp"),
            ("GET", "/.well-known/oauth-protected-resource"),
            ("POST", "/mcp"),
        ] {
            let req = format!(
                "{method} {path} HTTP/1.1\r\nHost: mcp.example.com\r\nOrigin: {TB_ORIGIN}\r\nAccess-Control-Request-Method: POST\r\nConnection: close\r\n\r\n"
            );
            let resp = exchange(
                journal.path(),
                Arc::clone(&byo_oauth),
                byo_guard.clone(),
                &req,
            )
            .await;
            assert_eq!(resp.status, 403, "BYO {method} {path}");
            assert_eq!(resp.body, b"cross_origin_blocked");
            assert!(!resp.has_any_cors_header(), "BYO {method} {path}");
        }
    }
}

#[cfg(test)]
mod icon_and_server_info_tests {
    use std::net::{IpAddr, Ipv4Addr};
    use std::sync::Arc;

    use base64::Engine as _;
    use base64::engine::general_purpose::URL_SAFE_NO_PAD;
    use serde_json::{Value, json};
    use sha2::{Digest, Sha256};
    use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
    use tokio::sync::watch;

    use crate::oauth::OAuthRuntime;
    use crate::session::SessionTable;
    use crate::tokens::TokenStore;

    use super::{RequestGuard, serve_stream};

    const SOURCE: IpAddr = IpAddr::V4(Ipv4Addr::new(198, 51, 100, 10));
    const TB_ORIGIN: &str = "https://app.thunderbolt.io";

    struct RawResponse {
        status: u16,
        headers: Vec<(String, String)>,
        body: Vec<u8>,
    }

    impl RawResponse {
        fn header(&self, name: &str) -> Option<&str> {
            self.headers
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case(name))
                .map(|(_, v)| v.as_str())
        }

        fn has_any_cors_header(&self) -> bool {
            self.headers
                .iter()
                .any(|(k, _)| k.to_ascii_lowercase().starts_with("access-control-"))
        }
    }

    async fn exchange(
        journal_root: &std::path::Path,
        oauth: Arc<OAuthRuntime>,
        guard: RequestGuard,
        raw_request: &str,
    ) -> RawResponse {
        let (mut client, server) = tokio::io::duplex(32 * 1024);
        let root = Arc::new(journal_root.to_path_buf());
        let sessions = Arc::new(SessionTable::new());
        let (_tx, shutdown) = watch::channel(false);
        let server_task = tokio::spawn(serve_stream(
            server, root, oauth, sessions, SOURCE, shutdown, guard,
        ));
        client.write_all(raw_request.as_bytes()).await.unwrap();
        client.shutdown().await.unwrap();
        let mut raw = Vec::new();
        client.read_to_end(&mut raw).await.unwrap();
        let _ = server_task.await.unwrap();

        let split = raw
            .windows(4)
            .position(|window| window == b"\r\n\r\n")
            .expect("HTTP response terminator");
        let head = std::str::from_utf8(&raw[..split]).unwrap();
        let body = raw[split + 4..].to_vec();
        let mut lines = head.split("\r\n");
        let status_line = lines.next().unwrap();
        let status: u16 = status_line
            .split_whitespace()
            .nth(1)
            .unwrap()
            .parse()
            .unwrap();
        let headers = lines
            .filter_map(|line| line.split_once(':'))
            .map(|(k, v)| (k.trim().to_owned(), v.trim().to_owned()))
            .collect();
        RawResponse {
            status,
            headers,
            body,
        }
    }

    fn issue_oauth_token(oauth: &OAuthRuntime, door: &str, issuer: &str) -> String {
        let binding = oauth.binding();
        let client = oauth
            .store
            .register_client(
                &format!("https://client.example/{door}.json"),
                vec!["http://127.0.0.1/callback".to_owned()],
                Some("Icon Test Agent".to_owned()),
                &oauth.source_cohort(SOURCE),
            )
            .unwrap();
        let pairing = oauth.store.generate_pairing_code_with_door(door).unwrap();
        let verifier = format!("verifier-{door}");
        let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
        let transaction = oauth
            .store
            .create_transaction_with_generation(
                &client.id,
                "http://127.0.0.1/callback",
                binding.canonical(),
                issuer,
                &challenge,
                "S256",
                None,
                "198.51.100.10",
                binding.stored_grant_generation(),
            )
            .unwrap();
        let authorization = oauth
            .store
            .complete_pairing_with_permission(
                &transaction,
                &pairing.code,
                Some(crate::permissions::ReadPermission::default_whole_journal()),
                &binding,
            )
            .unwrap();
        oauth
            .store
            .redeem_authorization_code(
                &authorization.code,
                &client.client_id,
                "http://127.0.0.1/callback",
                binding.canonical(),
                &verifier,
                &binding,
            )
            .unwrap()
            .access_token
    }

    #[tokio::test]
    async fn icon_routes_serve_valid_assets_and_head_across_all_doors() {
        let journal = tempfile::Builder::new()
            .prefix("solstone-icons-")
            .tempdir_in(crate::test_scratch())
            .unwrap();
        let doors: Vec<(RequestGuard, Arc<OAuthRuntime>, &str)> = vec![
            (
                RequestGuard::None,
                Arc::new(OAuthRuntime::new(
                    journal.path(),
                    "https://test1234.solstone.me".to_owned(),
                )),
                "test1234.solstone.me",
            ),
            (
                RequestGuard::ByoHostname {
                    canonical_hostname: Arc::from("mcp.example.com"),
                },
                Arc::new(OAuthRuntime::new_byo(journal.path(), "mcp.example.com", 1)),
                "mcp.example.com",
            ),
            (
                RequestGuard::IpLiteral { port: 7660 },
                Arc::new(OAuthRuntime::new_lan_door(journal.path())),
                "192.168.1.10:7660",
            ),
            (
                RequestGuard::Loopback,
                Arc::new(OAuthRuntime::new_bound(
                    journal.path(),
                    "http://127.0.0.1:7659".to_owned(),
                )),
                "127.0.0.1:7659",
            ),
        ];

        for (guard, oauth, host) in doors {
            for (path, expected_ct) in [
                ("/", "text/html; charset=utf-8"),
                ("/favicon.ico", "image/x-icon"),
                ("/favicon.ico?v=1", "image/x-icon"),
                ("/icon-128.png", "image/png"),
                ("/icon-256.png", "image/png"),
            ] {
                let get_req =
                    format!("GET {path} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n");
                let get_resp =
                    exchange(journal.path(), Arc::clone(&oauth), guard.clone(), &get_req).await;
                assert_eq!(get_resp.status, 200, "{host} GET {path}");
                assert_eq!(get_resp.header("content-type"), Some(expected_ct));
                assert_eq!(
                    get_resp.header("cache-control"),
                    Some("public, max-age=86400")
                );
                assert_eq!(get_resp.header("x-content-type-options"), Some("nosniff"));
                assert!(!get_resp.has_any_cors_header(), "{host} GET {path}");
                assert_eq!(
                    get_resp.header("content-length"),
                    Some(get_resp.body.len().to_string().as_str())
                );

                match path {
                    "/" => {
                        let html = std::str::from_utf8(&get_resp.body).unwrap();
                        assert!(html.contains("href=\"/icon-128.png\""));
                        assert!(html.contains("href=\"/icon-256.png\""));
                        assert!(html.contains("href=\"/favicon.ico\""));
                        assert!(!html.contains("apple-touch-icon"));
                        assert!(!html.contains(".svg"));
                        assert_eq!(get_resp.header("x-frame-options"), Some("DENY"));
                        assert_eq!(get_resp.header("referrer-policy"), Some("no-referrer"));
                        assert_eq!(
                            get_resp.header("content-security-policy"),
                            Some("default-src 'none'; img-src 'self'; frame-ancestors 'none'")
                        );
                    }
                    "/favicon.ico" | "/favicon.ico?v=1" => {
                        assert!(
                            get_resp.body.starts_with(b"\x00\x00\x01\x00"),
                            "{host} valid ICO header"
                        );
                    }
                    "/icon-128.png" => {
                        let img = image::load_from_memory_with_format(
                            &get_resp.body,
                            image::ImageFormat::Png,
                        )
                        .expect("128px PNG decodes")
                        .to_rgba8();
                        assert_eq!(img.dimensions(), (128, 128));
                        assert_eq!(img.get_pixel(0, 0).0[3], 0);
                    }
                    "/icon-256.png" => {
                        let img = image::load_from_memory_with_format(
                            &get_resp.body,
                            image::ImageFormat::Png,
                        )
                        .expect("256px PNG decodes")
                        .to_rgba8();
                        assert_eq!(img.dimensions(), (256, 256));
                        assert_eq!(img.get_pixel(0, 0).0[3], 0);
                    }
                    _ => unreachable!(),
                }

                let head_req =
                    format!("HEAD {path} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n");
                let head_resp =
                    exchange(journal.path(), Arc::clone(&oauth), guard.clone(), &head_req).await;
                assert_eq!(head_resp.status, 200, "{host} HEAD {path}");
                assert_eq!(head_resp.header("content-type"), Some(expected_ct));
                assert_eq!(
                    head_resp.header("content-length"),
                    Some(get_resp.body.len().to_string().as_str())
                );
                assert!(head_resp.body.is_empty(), "{host} HEAD {path} body empty");
                assert!(!head_resp.has_any_cors_header(), "{host} HEAD {path}");
            }
        }
    }

    #[tokio::test]
    async fn icon_routes_refuse_mutating_methods_emit_no_cors_and_keep_unknown_paths_404() {
        let journal = tempfile::Builder::new()
            .prefix("solstone-icons-methods-")
            .tempdir_in(crate::test_scratch())
            .unwrap();
        let oauth = Arc::new(OAuthRuntime::new(
            journal.path(),
            "https://test1234.solstone.me".to_owned(),
        ));

        // GET and HEAD with Thunderbolt Origin on solstone.me must still emit zero CORS headers.
        for path in ["/", "/favicon.ico", "/icon-128.png", "/icon-256.png"] {
            for method in ["GET", "HEAD"] {
                let req = format!(
                    "{method} {path} HTTP/1.1\r\nHost: test1234.solstone.me\r\nOrigin: {TB_ORIGIN}\r\nConnection: close\r\n\r\n"
                );
                let resp =
                    exchange(journal.path(), Arc::clone(&oauth), RequestGuard::None, &req).await;
                assert_eq!(resp.status, 200, "{method} {path}");
                assert!(!resp.has_any_cors_header(), "{method} {path}");
                if method == "HEAD" {
                    assert!(resp.body.is_empty(), "HEAD {path}");
                }
            }

            // POST, DELETE, OPTIONS return 405 Allow: GET, HEAD with zero CORS headers.
            for method in ["POST", "DELETE", "OPTIONS"] {
                let req = format!(
                    "{method} {path} HTTP/1.1\r\nHost: test1234.solstone.me\r\nOrigin: {TB_ORIGIN}\r\nAccess-Control-Request-Method: GET\r\nConnection: close\r\n\r\n"
                );
                let resp =
                    exchange(journal.path(), Arc::clone(&oauth), RequestGuard::None, &req).await;
                assert_eq!(resp.status, 405, "{method} {path}");
                assert_eq!(resp.header("allow"), Some("GET, HEAD"), "{method} {path}");
                assert!(!resp.has_any_cors_header(), "{method} {path}");
            }
        }

        // HEAD on existing OAuth/MCP routes returns 405 with exact Allow (and /mcp before auth) and empty body.
        for (path, expected_allow) in [
            ("/.well-known/oauth-protected-resource", "GET"),
            ("/.well-known/oauth-authorization-server", "GET"),
            ("/register", "POST"),
            ("/token", "POST"),
            ("/authorize", "GET, POST"),
            ("/mcp", "POST, DELETE"),
        ] {
            let req = format!(
                "HEAD {path} HTTP/1.1\r\nHost: test1234.solstone.me\r\nOrigin: {TB_ORIGIN}\r\nConnection: close\r\n\r\n"
            );
            let resp = exchange(journal.path(), Arc::clone(&oauth), RequestGuard::None, &req).await;
            assert_eq!(resp.status, 405, "HEAD {path}");
            assert_eq!(resp.header("allow"), Some(expected_allow), "HEAD {path}");
            assert!(resp.body.is_empty(), "HEAD {path} empty body");
            assert!(!resp.has_any_cors_header(), "HEAD {path}");
        }

        // HEAD on asset/query/unknown paths returns 404 with empty body.
        for path in [
            "/authorize/assets/design.css",
            "/mcp?x=1",
            "/apple-touch-icon.png",
            "/favicon.svg",
            "/robots.txt",
            "/unknown",
        ] {
            let head_req = format!(
                "HEAD {path} HTTP/1.1\r\nHost: test1234.solstone.me\r\nConnection: close\r\n\r\n"
            );
            let head_resp = exchange(
                journal.path(),
                Arc::clone(&oauth),
                RequestGuard::None,
                &head_req,
            )
            .await;
            assert_eq!(head_resp.status, 404, "HEAD {path}");
            assert!(head_resp.body.is_empty(), "HEAD {path} empty body");
        }

        // Unopened icon/crawler paths stay 404 on GET.
        for path in [
            "/apple-touch-icon.png",
            "/favicon.svg",
            "/robots.txt",
            "/unknown",
        ] {
            let get_req = format!(
                "GET {path} HTTP/1.1\r\nHost: test1234.solstone.me\r\nConnection: close\r\n\r\n"
            );
            let get_resp = exchange(
                journal.path(),
                Arc::clone(&oauth),
                RequestGuard::None,
                &get_req,
            )
            .await;
            assert_eq!(get_resp.status, 404, "GET {path}");
        }
    }

    #[tokio::test]
    async fn head_guard_refusals_emit_403_with_nonzero_content_length_and_empty_wire_body() {
        let journal = tempfile::Builder::new()
            .prefix("solstone-icons-guard-head-")
            .tempdir_in(crate::test_scratch())
            .unwrap();
        let cases = [
            (
                RequestGuard::Loopback,
                Arc::new(OAuthRuntime::new_bound(
                    journal.path(),
                    "http://127.0.0.1:7659".to_owned(),
                )),
                "HEAD /favicon.ico HTTP/1.1\r\nHost: evil.example\r\nConnection: close\r\n\r\n",
            ),
            (
                RequestGuard::IpLiteral { port: 7660 },
                Arc::new(OAuthRuntime::new_lan_door(journal.path())),
                "HEAD /favicon.ico HTTP/1.1\r\nHost: journal.local\r\nConnection: close\r\n\r\n",
            ),
            (
                RequestGuard::ByoHostname {
                    canonical_hostname: Arc::from("mcp.example.com"),
                },
                Arc::new(OAuthRuntime::new_byo(journal.path(), "mcp.example.com", 1)),
                "HEAD /favicon.ico HTTP/1.1\r\nHost: other.example.com\r\nConnection: close\r\n\r\n",
            ),
            (
                RequestGuard::ByoHostname {
                    canonical_hostname: Arc::from("mcp.example.com"),
                },
                Arc::new(OAuthRuntime::new_byo(journal.path(), "mcp.example.com", 1)),
                "HEAD /favicon.ico HTTP/1.1\r\nHost: mcp.example.com\r\nOrigin: https://evil.example\r\nConnection: close\r\n\r\n",
            ),
        ];

        for (guard, oauth, req) in cases {
            let resp = exchange(journal.path(), oauth, guard, req).await;
            assert_eq!(resp.status, 403, "{req}");
            let len: usize = resp
                .header("content-length")
                .expect("Content-Length present")
                .parse()
                .expect("numeric Content-Length");
            assert!(len > 0, "403 refusal preserves non-zero Content-Length");
            assert!(resp.body.is_empty(), "HEAD 403 omits wire body: {req}");
        }
    }

    #[tokio::test]
    async fn post_mcp_initialize_emits_server_info_per_protocol_version_and_door_origin() {
        let journal = tempfile::Builder::new()
            .prefix("solstone-init-info-")
            .tempdir_in(crate::test_scratch())
            .unwrap();
        std::fs::create_dir_all(journal.path().join("config")).unwrap();
        std::fs::write(
            journal.path().join("config/journal.json"),
            json!({"mcp_endpoint": {"byo_hostname": {
                "hostname": "mcp.example.com", "enabled": true, "generation": 1
            }}})
            .to_string(),
        )
        .unwrap();
        let solstone_me_oauth = Arc::new(OAuthRuntime::new(
            journal.path(),
            "https://test1234.solstone.me".to_owned(),
        ));
        let byo_oauth = Arc::new(OAuthRuntime::new_byo(journal.path(), "mcp.example.com", 1));
        let lan_oauth = Arc::new(OAuthRuntime::new_lan_door(journal.path()));
        let local_oauth = Arc::new(OAuthRuntime::new_bound(
            journal.path(),
            "http://127.0.0.1:7659".to_owned(),
        ));

        let bearer = TokenStore::open(journal.path())
            .create("init-info-bearer")
            .unwrap()
            .token;
        let byo_token = issue_oauth_token(&byo_oauth, "byo", "https://mcp.example.com");
        let lan_token = issue_oauth_token(&lan_oauth, "lan", "https://192.168.1.10:7660");

        // Protocol version gating over POST /mcp initialize.
        for (version, expect_title, expect_metadata) in [
            ("2025-03-26", false, false),
            ("2025-06-18", true, false),
            ("2025-11-25", true, true),
        ] {
            let body = serde_json::to_string(&json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "initialize",
                "params": { "protocolVersion": version }
            }))
            .unwrap();
            let req = format!(
                "POST /mcp HTTP/1.1\r\nHost: test1234.solstone.me\r\nAuthorization: Bearer {bearer}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let resp = exchange(
                journal.path(),
                Arc::clone(&solstone_me_oauth),
                RequestGuard::None,
                &req,
            )
            .await;
            assert_eq!(resp.status, 200, "{version}");
            let parsed: Value = serde_json::from_slice(&resp.body).unwrap();
            let info = parsed["result"]["serverInfo"].as_object().unwrap();
            assert_eq!(info.contains_key("title"), expect_title, "{version}");
            assert_eq!(
                info.contains_key("description"),
                expect_metadata,
                "{version}"
            );
            assert_eq!(
                info.contains_key("websiteUrl"),
                expect_metadata,
                "{version}"
            );
            assert_eq!(info.contains_key("icons"), expect_metadata, "{version}");
        }

        // Across all 4 doors on 2025-11-25: HTTPS doors include icons[1] matching GET /icon-128.png;
        // HTTP loopback includes only icons[0].
        let door_cases = [
            (
                RequestGuard::None,
                solstone_me_oauth,
                "test1234.solstone.me",
                bearer.as_str(),
                Some("https://test1234.solstone.me/icon-128.png"),
            ),
            (
                RequestGuard::ByoHostname {
                    canonical_hostname: Arc::from("mcp.example.com"),
                },
                byo_oauth,
                "mcp.example.com",
                byo_token.as_str(),
                Some("https://mcp.example.com/icon-128.png"),
            ),
            (
                RequestGuard::IpLiteral { port: 7660 },
                lan_oauth,
                "192.168.1.10:7660",
                lan_token.as_str(),
                Some("https://192.168.1.10:7660/icon-128.png"),
            ),
            (
                RequestGuard::Loopback,
                local_oauth,
                "127.0.0.1:7659",
                bearer.as_str(),
                None,
            ),
        ];

        let init_body = serde_json::to_string(&json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": { "protocolVersion": "2025-11-25" }
        }))
        .unwrap();

        for (guard, oauth, host, token, expected_https_icon) in door_cases {
            let init_req = format!(
                "POST /mcp HTTP/1.1\r\nHost: {host}\r\nAuthorization: Bearer {token}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{init_body}",
                init_body.len()
            );
            let init_resp =
                exchange(journal.path(), Arc::clone(&oauth), guard.clone(), &init_req).await;
            assert_eq!(init_resp.status, 200, "{host} initialize");
            let parsed: Value = serde_json::from_slice(&init_resp.body).unwrap();
            let info = &parsed["result"]["serverInfo"];
            assert_eq!(info["name"], "solstone-journal");
            assert_eq!(info["version"], "2.0");
            assert_eq!(info["title"], "solstone");
            assert!(
                info["description"]
                    .as_str()
                    .is_some_and(|text| !text.trim().is_empty())
            );
            assert_eq!(info["websiteUrl"], "https://solstone.app");

            let icons = info["icons"].as_array().unwrap();
            let data_src = icons[0]["src"].as_str().unwrap();
            assert!(data_src.len() <= 10_000, "{host} inline icon <= 10 KB");
            let b64 = data_src.strip_prefix("data:image/png;base64,").unwrap();
            let decoded_png = base64::engine::general_purpose::STANDARD
                .decode(b64)
                .unwrap();

            let icon_get =
                format!("GET /icon-128.png HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n");
            let icon_resp = exchange(journal.path(), oauth, guard, &icon_get).await;
            assert_eq!(icon_resp.status, 200, "{host} GET /icon-128.png");
            assert_eq!(decoded_png, icon_resp.body, "{host} icon parity");

            if let Some(expected_url) = expected_https_icon {
                assert_eq!(icons.len(), 2, "{host} emits data + https icon");
                assert_eq!(icons[1]["src"], expected_url);
                assert_eq!(icons[1]["mimeType"], "image/png");
                assert_eq!(icons[1]["sizes"], json!(["128x128"]));
            } else {
                assert_eq!(icons.len(), 1, "{host} omits non-https icon");
            }
        }
    }
}

#[cfg(test)]
mod blocking_tests {
    use std::net::{IpAddr, Ipv4Addr};
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::sync::watch;
    use tokio::task::JoinSet;
    use tokio::time::timeout;

    use super::{RequestGuard, mcp_test_hooks, serve_stream};
    use crate::bridge_forwarder::{
        FORWARDER_SHUTDOWN_BOUND, forward_stream, in_process_channel, join_generation_tasks,
    };
    use crate::oauth::OAuthRuntime;
    use crate::session::SessionTable;

    const SOURCE: IpAddr = IpAddr::V4(Ipv4Addr::new(198, 51, 100, 10));
    const TB_ORIGIN: &str = "https://app.thunderbolt.io";

    fn test_oauth(root: &std::path::Path) -> Arc<OAuthRuntime> {
        Arc::new(OAuthRuntime::new(
            root,
            "https://example.solstone.me".to_owned(),
        ))
    }

    #[test]
    fn blocked_mcp_call_does_not_stall_concurrent_requests_forwarder_teardown_or_shutdown() {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .enable_all()
            .build()
            .expect("1-worker runtime");

        runtime.block_on(async {
            let journal = tempfile::tempdir().expect("tempdir");
            let root = Arc::new(journal.path().to_path_buf());
            let oauth = test_oauth(journal.path());
            let sessions = Arc::new(SessionTable::new());

            let (barrier, _guard) = mcp_test_hooks::install_block(journal.path());
            let (mut listener, connector) = in_process_channel();
            let (gen_cancel, gen_shutdown) = watch::channel(false);
            let (server_shutdown_tx, server_shutdown_rx) = watch::channel(false);

            let (mut public_client, public_server) = tokio::io::duplex(16 * 1024);
            let mut forward_tasks = JoinSet::new();
            let fwd_connector = connector.clone();
            forward_tasks.spawn(async move {
                forward_stream(public_server, fwd_connector, gen_shutdown).await;
            });

            let accepted = timeout(Duration::from_secs(2), listener.accept())
                .await
                .expect("accept in time")
                .expect("paired stream");
            let blocked_server = tokio::spawn(serve_stream(
                accepted,
                Arc::clone(&root),
                Arc::clone(&oauth),
                Arc::clone(&sessions),
                SOURCE,
                server_shutdown_rx.clone(),
                RequestGuard::None,
            ));

            let body = r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#;
            let mcp_req = format!(
                "POST /mcp HTTP/1.1\r\nHost: example.solstone.me\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            public_client
                .write_all(mcp_req.as_bytes())
                .await
                .expect("send blocked /mcp");

            // Wait until handle_mcp is deterministically blocked inside spawn_blocking.
            let barrier_for_wait = Arc::clone(&barrier);
            let entered = tokio::task::spawn_blocking(move || {
                barrier_for_wait.wait_entered(Duration::from_secs(2))
            })
            .await
            .expect("barrier wait task");
            assert!(entered, "handle_mcp must enter the blocking barrier");

            // 1. While handle_mcp is held blocked on this 1-worker runtime, a concurrent
            //    request on another stream completes promptly.
            let (mut other_client, other_server) = tokio::io::duplex(16 * 1024);
            let other_task = tokio::spawn(serve_stream(
                other_server,
                Arc::clone(&root),
                Arc::clone(&oauth),
                Arc::clone(&sessions),
                SOURCE,
                server_shutdown_rx.clone(),
                RequestGuard::None,
            ));
            let meta_req = "GET /.well-known/oauth-protected-resource HTTP/1.1\r\nHost: example.solstone.me\r\nConnection: close\r\n\r\n";
            other_client
                .write_all(meta_req.as_bytes())
                .await
                .expect("send concurrent request");
            other_client.shutdown().await.expect("close write");
            let mut meta_raw = Vec::new();
            timeout(Duration::from_secs(1), other_client.read_to_end(&mut meta_raw))
                .await
                .expect("concurrent request must not stall behind blocked /mcp")
                .expect("read response");
            let meta_text = std::str::from_utf8(&meta_raw).expect("utf8");
            assert!(meta_text.starts_with("HTTP/1.1 200 "));
            timeout(Duration::from_secs(1), other_task)
                .await
                .expect("concurrent server finishes")
                .expect("join")
                .expect("ok");

            // 2. While handle_mcp is STILL blocked, bridge_forwarder generation teardown
            //    completes well under FORWARDER_SHUTDOWN_BOUND.
            let teardown_started = Instant::now();
            gen_cancel.send_replace(true);
            timeout(
                FORWARDER_SHUTDOWN_BOUND,
                join_generation_tasks(&mut forward_tasks),
            )
            .await
            .expect("forwarder teardown must not wedge on blocked /mcp");
            assert!(
                teardown_started.elapsed() < Duration::from_millis(500),
                "forwarder teardown took {:?}",
                teardown_started.elapsed()
            );

            // 3. Open a direct unsevered duplex blocked inside handle_mcp so shutdown
            //    directly proves serve_stream exits promptly with zero response bytes written.
            let (mut shutdown_client, shutdown_server) = tokio::io::duplex(16 * 1024);
            let shutdown_server_task = tokio::spawn(serve_stream(
                shutdown_server,
                Arc::clone(&root),
                Arc::clone(&oauth),
                Arc::clone(&sessions),
                SOURCE,
                server_shutdown_rx,
                RequestGuard::None,
            ));
            shutdown_client
                .write_all(mcp_req.as_bytes())
                .await
                .expect("send shutdown-probe /mcp");
            let barrier_for_second = Arc::clone(&barrier);
            let entered_second = tokio::task::spawn_blocking(move || {
                barrier_for_second.wait_entered_count(2, Duration::from_secs(2))
            })
            .await
            .expect("second barrier wait task");
            assert!(
                entered_second,
                "second /mcp call must enter the blocking barrier"
            );

            server_shutdown_tx.send_replace(true);
            timeout(Duration::from_secs(1), blocked_server)
                .await
                .expect("forwarded serve_stream must exit promptly on shutdown")
                .expect("join")
                .expect("ok");
            timeout(Duration::from_secs(1), shutdown_server_task)
                .await
                .expect("direct serve_stream must exit promptly on shutdown")
                .expect("join")
                .expect("ok");
            let mut drained = Vec::new();
            timeout(
                Duration::from_secs(1),
                shutdown_client.read_to_end(&mut drained),
            )
            .await
            .expect("unsevered shutdown client observes EOF")
            .expect("read");
            assert!(
                drained.is_empty(),
                "shutdown during blocked /mcp must write zero response bytes"
            );
            // _guard drops here, releasing the barrier so both blocking pool threads exit cleanly.
        });
    }

    #[tokio::test]
    async fn panicking_mcp_blocking_task_returns_500_with_cors_preserved() {
        let journal = tempfile::tempdir().expect("tempdir");
        let root = Arc::new(journal.path().to_path_buf());
        let oauth = test_oauth(journal.path());
        let sessions = Arc::new(SessionTable::new());
        let _guard = mcp_test_hooks::install_panic(journal.path());

        let (mut client, server) = tokio::io::duplex(16 * 1024);
        let (_shutdown_tx, shutdown_rx) = watch::channel(false);
        let server_task = tokio::spawn(serve_stream(
            server,
            root,
            oauth,
            sessions,
            SOURCE,
            shutdown_rx,
            RequestGuard::None,
        ));

        let body = r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#;
        let req = format!(
            "POST /mcp HTTP/1.1\r\nHost: example.solstone.me\r\nOrigin: {TB_ORIGIN}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        client.write_all(req.as_bytes()).await.expect("write");
        client.shutdown().await.expect("shutdown");
        let mut raw = Vec::new();
        client.read_to_end(&mut raw).await.expect("read");
        server_task
            .await
            .expect("connection task must not panic")
            .expect("serve_stream ok");

        let text = std::str::from_utf8(&raw).expect("utf8");
        assert!(
            text.starts_with("HTTP/1.1 500 Internal Server Error\r\n"),
            "expected HTTP 500, got: {text}"
        );
        assert!(
            text.contains(&format!("Access-Control-Allow-Origin: {TB_ORIGIN}\r\n")),
            "expected CORS header on 500 response, got: {text}"
        );
    }
}

#[cfg(all(test, feature = "tiles-dev"))]
#[path = "tile_rpc_tests.rs"]
mod tile_rpc_tests;

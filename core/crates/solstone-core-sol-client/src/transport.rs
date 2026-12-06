// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::io::{Cursor, Read};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::Value as JsonValue;

use crate::error::ClientError;
use crate::seam::{HttpTransport, LinkStatusProbe};

const API_CONNECT_SECONDS: u64 = 2;
const API_READ_SECONDS: u64 = 20;
const API_TOTAL_SECONDS: u64 = 30;
const UPLOAD_CONNECT_SECONDS: u64 = 2;
const UPLOAD_READ_SECONDS: u64 = 120;
const UPLOAD_TOTAL_SECONDS: u64 = 180;
const SSE_CONNECT_SECONDS: u64 = 10;

/// HTTP headers selecting the display language for a human-mode CLI call.
///
/// English and machine-readable invocations send no language header so default
/// requests remain byte-identical to baseline behavior.
#[must_use]
pub fn locale_headers(locale: &str) -> Vec<(String, String)> {
    if locale == solstone_core_cli_copy::ENGLISH {
        Vec::new()
    } else {
        vec![("X-Solstone-Locale".to_owned(), locale.to_owned())]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HttpMethod {
    Delete,
    Get,
    Patch,
    Post,
    Put,
}

impl HttpMethod {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            HttpMethod::Delete => "DELETE",
            HttpMethod::Get => "GET",
            HttpMethod::Patch => "PATCH",
            HttpMethod::Post => "POST",
            HttpMethod::Put => "PUT",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeoutPolicy {
    Api,
    EntityMutation,
    Upload,
    SseOpen,
}

impl TimeoutPolicy {
    #[must_use]
    pub fn spec(self) -> TimeoutSpec {
        match self {
            TimeoutPolicy::Api => TimeoutSpec {
                connect: Duration::from_secs(API_CONNECT_SECONDS),
                read: Some(Duration::from_secs(API_READ_SECONDS)),
                total: Some(Duration::from_secs(API_TOTAL_SECONDS)),
            },
            TimeoutPolicy::EntityMutation | TimeoutPolicy::Upload => TimeoutSpec {
                connect: Duration::from_secs(UPLOAD_CONNECT_SECONDS),
                read: Some(Duration::from_secs(UPLOAD_READ_SECONDS)),
                total: Some(Duration::from_secs(UPLOAD_TOTAL_SECONDS)),
            },
            TimeoutPolicy::SseOpen => TimeoutSpec {
                connect: Duration::from_secs(SSE_CONNECT_SECONDS),
                read: None,
                total: None,
            },
        }
    }

    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            TimeoutPolicy::Api => "api",
            TimeoutPolicy::EntityMutation => "entity-mutation",
            TimeoutPolicy::Upload => "upload",
            TimeoutPolicy::SseOpen => "sse-open",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimeoutSpec {
    pub connect: Duration,
    pub read: Option<Duration>,
    pub total: Option<Duration>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QueryValue {
    Single(String),
    Many(Vec<String>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueryParam {
    pub key: String,
    pub value: QueryValue,
}

impl QueryParam {
    #[must_use]
    pub fn single(key: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            value: QueryValue::Single(value.into()),
        }
    }

    #[must_use]
    pub fn many(key: impl Into<String>, values: Vec<String>) -> Self {
        Self {
            key: key.into(),
            value: QueryValue::Many(values),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ApiRequest {
    pub method: HttpMethod,
    pub path: String,
    pub params: Vec<QueryParam>,
    pub json: Option<JsonValue>,
    pub headers: Vec<(String, String)>,
    pub policy: TimeoutPolicy,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormField {
    pub name: String,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MultipartFile {
    pub field_name: String,
    pub filename: String,
    pub content_type: Option<String>,
    pub body: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UploadRequest {
    pub path: String,
    pub files: Vec<MultipartFile>,
    pub data: Vec<FormField>,
    pub headers: Vec<(String, String)>,
    pub boundary: Option<String>,
    pub policy: TimeoutPolicy,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SseRequest {
    pub path: String,
    pub policy: TimeoutPolicy,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpResponse {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
    pub policy: TimeoutPolicy,
}

pub struct SseStream {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: Box<dyn Read + Send>,
    pub policy: TimeoutPolicy,
}

pub trait BoundaryGenerator: Send + Sync {
    fn boundary(&self) -> String;
}

#[derive(Debug, Default)]
pub struct SystemBoundaryGenerator;

impl BoundaryGenerator for SystemBoundaryGenerator {
    fn boundary(&self) -> String {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        format!("solstone-native-{nanos:x}")
    }
}

pub struct UreqHttpTransport {
    base_url: String,
    api_agent: ureq::Agent,
    upload_agent: ureq::Agent,
    sse_agent: ureq::Agent,
    boundary_generator: Arc<dyn BoundaryGenerator>,
}

impl UreqHttpTransport {
    #[must_use]
    pub fn new(port: i64) -> Self {
        Self::with_base_url(format!("http://127.0.0.1:{port}"))
    }

    #[must_use]
    pub fn with_base_url(base_url: impl Into<String>) -> Self {
        Self::with_boundary_generator(base_url, Arc::new(SystemBoundaryGenerator))
    }

    #[must_use]
    pub fn with_boundary_generator(
        base_url: impl Into<String>,
        boundary_generator: Arc<dyn BoundaryGenerator>,
    ) -> Self {
        Self {
            base_url: base_url.into(),
            api_agent: agent_for(TimeoutPolicy::Api),
            upload_agent: agent_for(TimeoutPolicy::Upload),
            sse_agent: agent_for(TimeoutPolicy::SseOpen),
            boundary_generator,
        }
    }

    /// Prefer the account socket unless a TCP port was explicitly selected.
    #[must_use]
    pub fn for_environment(port: i64, explicit_port: bool) -> Self {
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        if !explicit_port {
            use solstone_core_local_endpoint as endpoint;
            let internal_root = std::env::var_os(endpoint::INTERNAL_ROOT_ENV);
            if let Ok(Some(path)) = endpoint::socket_path()
                && endpoint::owned_socket(&path)
                && internal_root.as_ref().is_none_or(|root| {
                    endpoint::socket_belongs_to_journal(&path, std::path::Path::new(root))
                })
            {
                return Self::with_unix_socket(&path);
            }
            if internal_root.is_some()
                && let Ok(value) = std::env::var(endpoint::INTERNAL_PORT_ENV)
                && let Ok(own_port) = value.parse::<i64>()
            {
                return Self::new(own_port);
            }
        }
        #[cfg(windows)]
        if !explicit_port {
            use solstone_core_local_endpoint as endpoint;
            return Self::for_environment_windows_with(
                port,
                |name| std::env::var_os(name),
                endpoint::socket_path,
                endpoint::pipe_exists,
                |path| endpoint::read_runtime(path, Duration::from_millis(500)),
            );
        }
        let _ = explicit_port;
        Self::new(port)
    }

    #[cfg(windows)]
    fn for_environment_windows_with<E, S, P, R>(
        port: i64,
        lookup_env: E,
        socket_path: S,
        pipe_exists: P,
        read_runtime: R,
    ) -> Self
    where
        E: Fn(&str) -> Option<std::ffi::OsString>,
        S: FnOnce() -> std::io::Result<Option<std::path::PathBuf>>,
        P: FnOnce(&std::path::Path) -> bool,
        R: FnOnce(&std::path::Path) -> std::io::Result<solstone_core_local_endpoint::RuntimeRecord>,
    {
        use solstone_core_local_endpoint as endpoint;

        let internal_root = lookup_env(endpoint::INTERNAL_ROOT_ENV);
        let fallback_port = || {
            if internal_root.is_some()
                && let Some(raw) = lookup_env(endpoint::INTERNAL_PORT_ENV)
                && let Some(text) = raw.to_str()
                && let Ok(own_port) = text.parse::<i64>()
            {
                return own_port;
            }
            port
        };

        let path = match socket_path() {
            Ok(Some(path)) => path,
            Ok(None) => return Self::new(fallback_port()),
            // Fail closed on owner_sid() / invalid socket path errors; never
            // silently downgrade to unverified loopback TCP.
            Err(_) => return Self::with_named_pipe(std::path::Path::new("")),
        };

        let Some(expected_root) = internal_root.as_ref() else {
            if pipe_exists(&path) {
                // Keep busy and wrong-SID/access-denied pipes on the verified
                // named-pipe connector so requests either use full timeouts or
                // fail closed with PermissionDenied.
                return Self::with_named_pipe(&path);
            }
            return Self::new(port);
        };

        let expected = std::fs::canonicalize(expected_root)
            .unwrap_or_else(|_| std::path::PathBuf::from(expected_root));
        match read_runtime(&path) {
            Ok(record) => {
                let actual =
                    std::fs::canonicalize(&record.journal_root).unwrap_or(record.journal_root);
                if actual == expected {
                    Self::with_named_pipe(&path)
                } else {
                    Self::new(fallback_port())
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::PermissionDenied => {
                // Never downgrade a squatted / wrong-SID pipe to unverified TCP.
                Self::with_named_pipe(&path)
            }
            Err(_) => Self::new(fallback_port()),
        }
    }

    #[cfg(windows)]
    #[must_use]
    pub fn with_named_pipe(path: &std::path::Path) -> Self {
        let make_agent = |policy: TimeoutPolicy| {
            let spec = policy.spec();
            let config = ureq::Agent::config_builder()
                .user_agent(concat!("solstone/", env!("CARGO_PKG_VERSION")))
                .http_status_as_error(false)
                .proxy(None)
                .max_redirects(0)
                .timeout_connect(Some(spec.connect))
                .timeout_recv_response(spec.read)
                .timeout_recv_body(spec.read)
                .timeout_global(spec.total)
                .build();
            ureq::Agent::with_parts(
                config,
                solstone_core_local_endpoint::transport::NamedPipeConnector(path.to_owned()),
                ureq::unversioned::resolver::DefaultResolver::default(),
            )
        };
        Self {
            base_url: "http://localhost".into(),
            api_agent: make_agent(TimeoutPolicy::Api),
            upload_agent: make_agent(TimeoutPolicy::Upload),
            sse_agent: make_agent(TimeoutPolicy::SseOpen),
            boundary_generator: Arc::new(SystemBoundaryGenerator),
        }
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[must_use]
    pub fn with_unix_socket(path: &std::path::Path) -> Self {
        let make_agent = |policy: TimeoutPolicy| {
            let spec = policy.spec();
            let config = ureq::Agent::config_builder()
                .user_agent(concat!("solstone/", env!("CARGO_PKG_VERSION")))
                .http_status_as_error(false)
                .proxy(None)
                .max_redirects(0)
                .timeout_connect(Some(spec.connect))
                .timeout_recv_response(spec.read)
                .timeout_recv_body(spec.read)
                .timeout_global(spec.total)
                .build();
            ureq::Agent::with_parts(
                config,
                solstone_core_local_endpoint::transport::UnixConnector(path.to_owned()),
                ureq::unversioned::resolver::DefaultResolver::default(),
            )
        };
        Self {
            base_url: "http://localhost".into(),
            api_agent: make_agent(TimeoutPolicy::Api),
            upload_agent: make_agent(TimeoutPolicy::Upload),
            sse_agent: make_agent(TimeoutPolicy::SseOpen),
            boundary_generator: Arc::new(SystemBoundaryGenerator),
        }
    }

    fn agent(&self, policy: TimeoutPolicy) -> &ureq::Agent {
        match policy {
            TimeoutPolicy::Api => &self.api_agent,
            TimeoutPolicy::EntityMutation | TimeoutPolicy::Upload => &self.upload_agent,
            TimeoutPolicy::SseOpen => &self.sse_agent,
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct UreqLinkStatusProbe;

impl LinkStatusProbe for UreqLinkStatusProbe {
    fn probe(&self, port: u16) -> Result<HttpResponse, ClientError> {
        let config = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .max_redirects(0)
            .proxy(None)
            .timeout_global(Some(Duration::from_secs(5)))
            .build();
        let agent = ureq::Agent::new_with_config(config);
        let url = format!("http://127.0.0.1:{port}/_solstone/link/status");
        let response = agent
            .get(&url)
            .header("Cache-Control", "no-cache")
            .header("Pragma", "no-cache")
            .call()
            .map_err(|error| {
                map_ureq_error(
                    error,
                    TimeoutPolicy::Api,
                    HttpMethod::Get,
                    "/_solstone/link/status",
                )
            })?;
        collect_response(
            response,
            TimeoutPolicy::Api,
            HttpMethod::Get,
            "/_solstone/link/status",
        )
    }
}

impl HttpTransport for UreqHttpTransport {
    fn request(&self, request: ApiRequest) -> Result<HttpResponse, ClientError> {
        assert!(
            request.path.starts_with('/'),
            "convey path must start with '/'"
        );
        let url = build_url(&self.base_url, &request.path, &request.params);
        let policy = request.policy;
        let response = match request.method {
            HttpMethod::Get => {
                let builder = add_headers(self.agent(policy).get(&url), &request.headers);
                builder
                    .call()
                    .map_err(|error| map_ureq_error(error, policy, request.method, &request.path))?
            }
            HttpMethod::Delete => {
                let builder = add_headers(self.agent(policy).delete(&url), &request.headers);
                // A delete that carries a body (a facet's consent, an erase
                // now) sends it, as a post does.
                if let Some(value) = request.json.as_ref() {
                    builder
                        .force_send_body()
                        .header("Content-Type", "application/json")
                        .send(json_body(value)?)
                        .map_err(|error| {
                            map_ureq_error(error, policy, request.method, &request.path)
                        })?
                } else {
                    builder.call().map_err(|error| {
                        map_ureq_error(error, policy, request.method, &request.path)
                    })?
                }
            }
            HttpMethod::Post => {
                let builder = add_headers(self.agent(policy).post(&url), &request.headers);
                if let Some(value) = request.json.as_ref() {
                    builder
                        .header("Content-Type", "application/json")
                        .send(json_body(value)?)
                        .map_err(|error| {
                            map_ureq_error(error, policy, request.method, &request.path)
                        })?
                } else {
                    builder.send_empty().map_err(|error| {
                        map_ureq_error(error, policy, request.method, &request.path)
                    })?
                }
            }
            HttpMethod::Put => {
                let builder = add_headers(self.agent(policy).put(&url), &request.headers);
                if let Some(value) = request.json.as_ref() {
                    builder
                        .header("Content-Type", "application/json")
                        .send(json_body(value)?)
                        .map_err(|error| {
                            map_ureq_error(error, policy, request.method, &request.path)
                        })?
                } else {
                    builder.send_empty().map_err(|error| {
                        map_ureq_error(error, policy, request.method, &request.path)
                    })?
                }
            }
            HttpMethod::Patch => {
                let builder = add_headers(self.agent(policy).patch(&url), &request.headers);
                if let Some(value) = request.json.as_ref() {
                    builder
                        .header("Content-Type", "application/json")
                        .send(json_body(value)?)
                        .map_err(|error| {
                            map_ureq_error(error, policy, request.method, &request.path)
                        })?
                } else {
                    builder.send_empty().map_err(|error| {
                        map_ureq_error(error, policy, request.method, &request.path)
                    })?
                }
            }
        };
        collect_response(response, policy, request.method, &request.path)
    }

    fn upload(&self, request: UploadRequest) -> Result<HttpResponse, ClientError> {
        assert!(
            request.path.starts_with('/'),
            "convey path must start with '/'"
        );
        let boundary = request
            .boundary
            .clone()
            .unwrap_or_else(|| self.boundary_generator.boundary());
        let body = build_multipart_body(&request.data, &request.files, &boundary);
        let content_type = format!("multipart/form-data; boundary={boundary}");
        let mut headers = request.headers.clone();
        headers.push(("Content-Type".to_string(), content_type));
        let url = build_url(&self.base_url, &request.path, &[]);
        let policy = request.policy;
        let builder = add_headers(self.agent(policy).post(&url), &headers);
        let response = builder
            .send(body)
            .map_err(|error| map_ureq_error(error, policy, HttpMethod::Post, &request.path))?;
        collect_response(response, policy, HttpMethod::Post, &request.path)
    }

    fn open_sse(&self, request: SseRequest) -> Result<SseStream, ClientError> {
        assert!(
            request.path.starts_with('/'),
            "convey path must start with '/'"
        );
        let url = build_url(&self.base_url, &request.path, &[]);
        let policy = request.policy;
        let response = self
            .agent(policy)
            .get(&url)
            .call()
            .map_err(|error| map_ureq_error(error, policy, HttpMethod::Get, &request.path))?;
        let status = response.status().as_u16();
        let headers = collect_headers(response.headers());
        Ok(SseStream {
            status,
            headers,
            body: Box::new(response.into_body().into_reader()),
            policy,
        })
    }
}

fn agent_for(policy: TimeoutPolicy) -> ureq::Agent {
    let spec = policy.spec();
    let config = solstone_core_https::agent_config();
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    let config = config.user_agent(concat!("solstone/", env!("CARGO_PKG_VERSION")));
    let config = config
        .http_status_as_error(false)
        .timeout_connect(Some(spec.connect))
        .timeout_recv_response(spec.read)
        .timeout_recv_body(spec.read)
        .timeout_global(spec.total)
        .build();
    ureq::Agent::new_with_config(config)
}

fn add_headers<B>(
    mut builder: ureq::RequestBuilder<B>,
    headers: &[(String, String)],
) -> ureq::RequestBuilder<B> {
    for (name, value) in headers {
        builder = builder.header(name, value);
    }
    builder
}

fn json_body(value: &JsonValue) -> Result<Vec<u8>, ClientError> {
    serde_json::to_vec(value).map_err(|error| {
        ClientError::unreachable(Some(format!("failed to encode JSON request: {error}")))
    })
}

fn collect_response(
    mut response: ureq::http::Response<ureq::Body>,
    policy: TimeoutPolicy,
    method: HttpMethod,
    path: &str,
) -> Result<HttpResponse, ClientError> {
    let status = response.status().as_u16();
    let headers = collect_headers(response.headers());
    let mut body = Vec::new();
    response
        .body_mut()
        .as_reader()
        .read_to_end(&mut body)
        .map_err(|error| map_read_error(error, policy, method, path))?;
    Ok(HttpResponse {
        status,
        headers,
        body,
        policy,
    })
}

fn collect_headers(headers: &ureq::http::HeaderMap) -> Vec<(String, String)> {
    headers
        .iter()
        .map(|(name, value)| {
            (
                name.as_str().to_string(),
                value.to_str().unwrap_or_default().to_string(),
            )
        })
        .collect()
}

fn map_read_error(
    error: std::io::Error,
    policy: TimeoutPolicy,
    method: HttpMethod,
    path: &str,
) -> ClientError {
    if error.kind() == std::io::ErrorKind::TimedOut {
        request_timeout(policy, method, path)
    } else {
        ClientError::unreachable(Some(error.to_string()))
    }
}

fn map_ureq_error(
    error: ureq::Error,
    policy: TimeoutPolicy,
    method: HttpMethod,
    path: &str,
) -> ClientError {
    match error {
        ureq::Error::Timeout(_) => request_timeout(policy, method, path),
        ureq::Error::Io(error) if error.kind() == std::io::ErrorKind::TimedOut => {
            request_timeout(policy, method, path)
        }
        other => ClientError::unreachable(Some(other.to_string())),
    }
}

fn request_timeout(policy: TimeoutPolicy, method: HttpMethod, path: &str) -> ClientError {
    let spec = policy.spec();
    let connect = spec.connect.as_secs();
    let message = match (spec.read, spec.total) {
        (Some(read), Some(total)) => solstone_core_cli_copy::Diagnostic::new(
            "journal.cli.client.transport.timeout",
            [
                ("method", &method.as_str()),
                ("path", &path),
                ("connect", &connect),
                ("read", &read.as_secs()),
                ("total", &total.as_secs()),
            ],
        ),
        _ => solstone_core_cli_copy::Diagnostic::new(
            "journal.cli.client.transport.timeout.open",
            [
                ("method", &method.as_str()),
                ("path", &path),
                ("connect", &connect),
            ],
        ),
    };
    ClientError::Timeout {
        detail: Some(message.render(solstone_core_cli_copy::ENGLISH)),
        presentation: Some(message),
    }
}

#[must_use]
pub fn build_url(base_url: &str, path: &str, params: &[QueryParam]) -> String {
    assert!(path.starts_with('/'), "convey path must start with '/'");
    let mut url = format!("{}{}", base_url.trim_end_matches('/'), path);
    let query = encode_query(params);
    if !query.is_empty() {
        let separator = if url.contains('?') { '&' } else { '?' };
        url.push(separator);
        url.push_str(&query);
    }
    url
}

#[must_use]
pub fn ordered_query_pairs(params: &[QueryParam]) -> Vec<(String, String)> {
    let mut pairs = Vec::new();
    for param in params {
        match &param.value {
            QueryValue::Single(value) => pairs.push((param.key.clone(), value.clone())),
            QueryValue::Many(values) => {
                for value in values {
                    pairs.push((param.key.clone(), value.clone()));
                }
            }
        }
    }
    pairs
}

#[must_use]
pub fn encode_query(params: &[QueryParam]) -> String {
    encode_query_pairs(&ordered_query_pairs(params))
}

#[must_use]
pub fn encode_query_pairs(pairs: &[(String, String)]) -> String {
    pairs
        .iter()
        .map(|(key, value)| format!("{}={}", quote_plus(key), quote_plus(value)))
        .collect::<Vec<_>>()
        .join("&")
}

fn quote_plus(value: &str) -> String {
    let mut encoded = String::new();
    for byte in value.as_bytes() {
        match *byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'_' | b'.' | b'-' | b'~' => {
                encoded.push(*byte as char);
            }
            b' ' => encoded.push('+'),
            other => encoded.push_str(&format!("%{other:02X}")),
        }
    }
    encoded
}

#[must_use]
pub fn build_multipart_body(
    data: &[FormField],
    files: &[MultipartFile],
    boundary: &str,
) -> Vec<u8> {
    let mut body = Vec::new();
    for field in data {
        push_ascii(&mut body, "--");
        push_ascii(&mut body, boundary);
        push_ascii(&mut body, "\r\n");
        push_ascii(
            &mut body,
            &format!(
                "Content-Disposition: form-data; name=\"{}\"\r\n\r\n",
                escape_multipart_quoted(&field.name)
            ),
        );
        body.extend_from_slice(field.value.as_bytes());
        push_ascii(&mut body, "\r\n");
    }
    for file in files {
        push_ascii(&mut body, "--");
        push_ascii(&mut body, boundary);
        push_ascii(&mut body, "\r\n");
        push_ascii(
            &mut body,
            &format!(
                "Content-Disposition: form-data; name=\"{}\"; filename=\"{}\"\r\n",
                escape_multipart_quoted(&file.field_name),
                escape_multipart_quoted(&file.filename)
            ),
        );
        if let Some(content_type) = file.content_type.as_ref() {
            push_ascii(&mut body, &format!("Content-Type: {content_type}\r\n\r\n"));
        } else {
            push_ascii(&mut body, "\r\n");
        }
        body.extend_from_slice(&file.body);
        push_ascii(&mut body, "\r\n");
    }
    push_ascii(&mut body, "--");
    push_ascii(&mut body, boundary);
    push_ascii(&mut body, "--\r\n");
    body
}

fn push_ascii(output: &mut Vec<u8>, value: &str) {
    output.extend_from_slice(value.as_bytes());
}

fn escape_multipart_quoted(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\r', "%0D")
        .replace('\n', "%0A")
}

#[must_use]
pub fn selected_http_client_surface() -> (&'static str, usize) {
    (
        "ureq",
        std::mem::size_of::<ureq::http::Response<ureq::Body>>()
            + std::mem::size_of::<ureq::Error>(),
    )
}

#[must_use]
pub fn memory_sse_stream(chunks: Vec<Vec<u8>>, policy: TimeoutPolicy) -> SseStream {
    let bytes = chunks.into_iter().flatten().collect::<Vec<_>>();
    SseStream {
        status: 200,
        headers: vec![],
        body: Box::new(Cursor::new(bytes)),
        policy,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io;

    #[test]
    fn loopback_api_authority_is_admitted_by_the_native_device_bridge() {
        let port = 49152;
        let transport = UreqHttpTransport::new(port);
        let uri = build_url(&transport.base_url, "/app/network/api/identity", &[])
            .parse::<ureq::http::Uri>()
            .expect("API URI");
        let raw = format!(
            "GET /app/network/api/identity HTTP/1.1\r\nHost: {}\r\n\r\n",
            uri.authority().expect("API authority")
        );
        let request = spl_core::bridge::parse_request_head(raw.as_bytes()).expect("request head");
        assert_eq!(
            spl_core::bridge::check_loopback_host(&request.head, port as u16),
            Ok(())
        );
    }

    #[test]
    fn query_encoding_preserves_order_and_repeats() {
        let params = vec![
            QueryParam::single("day", "20260723"),
            QueryParam::many("facet", vec!["work".to_string(), "personal".to_string()]),
            QueryParam::many(
                "include_hidden",
                vec!["muted items".to_string(), "done/items".to_string()],
            ),
        ];
        assert_eq!(
            ordered_query_pairs(&params),
            vec![
                ("day".to_string(), "20260723".to_string()),
                ("facet".to_string(), "work".to_string()),
                ("facet".to_string(), "personal".to_string()),
                ("include_hidden".to_string(), "muted items".to_string()),
                ("include_hidden".to_string(), "done/items".to_string()),
            ]
        );
        assert_eq!(
            encode_query(&params),
            "day=20260723&facet=work&facet=personal&include_hidden=muted+items&include_hidden=done%2Fitems"
        );
    }

    #[test]
    fn query_encoding_uses_quote_plus_utf8() {
        assert_eq!(
            encode_query(&[QueryParam::single("q", "café & tea")]),
            "q=caf%C3%A9+%26+tea"
        );
    }

    #[test]
    fn url_builder_matches_python_join_and_separator() {
        assert_eq!(
            build_url(
                "http://localhost:5015/",
                "/items?existing=1",
                &[QueryParam::single("next", "two words")]
            ),
            "http://localhost:5015/items?existing=1&next=two+words"
        );
    }

    #[test]
    fn multipart_body_is_deterministic() {
        let body = build_multipart_body(
            &[FormField {
                name: "description".to_string(),
                value: "hello".to_string(),
            }],
            &[MultipartFile {
                field_name: "file".to_string(),
                filename: "note.txt".to_string(),
                content_type: Some("text/plain".to_string()),
                body: b"abc".to_vec(),
            }],
            "BOUNDARY",
        );
        assert_eq!(
            String::from_utf8(body).expect("multipart utf-8 fixture"),
            "--BOUNDARY\r\nContent-Disposition: form-data; name=\"description\"\r\n\r\nhello\r\n--BOUNDARY\r\nContent-Disposition: form-data; name=\"file\"; filename=\"note.txt\"\r\nContent-Type: text/plain\r\n\r\nabc\r\n--BOUNDARY--\r\n"
        );
    }

    #[test]
    fn timeout_specs_are_pinned() {
        assert_eq!(TimeoutPolicy::Api.spec().connect, Duration::from_secs(2));
        assert_eq!(
            TimeoutPolicy::EntityMutation.spec().read,
            Some(Duration::from_secs(120))
        );
        assert_eq!(
            TimeoutPolicy::Upload.spec().read,
            Some(Duration::from_secs(120))
        );
        assert_eq!(TimeoutPolicy::SseOpen.spec().read, None);
    }

    #[test]
    fn api_timeout_detail_includes_method_path_and_limits() {
        assert_eq!(
            request_timeout(TimeoutPolicy::Api, HttpMethod::Get, "/example/resource")
                .detail()
                .unwrap(),
            "GET /example/resource exceeded local convey timeout (connect=2s, read=20s, total=30s)"
        );
    }

    #[test]
    fn upload_timeout_detail_includes_method_path_and_limits() {
        assert_eq!(
            request_timeout(TimeoutPolicy::Upload, HttpMethod::Post, "/example/upload")
                .detail()
                .unwrap(),
            "POST /example/upload exceeded local convey timeout (connect=2s, read=120s, total=180s)"
        );
    }

    #[test]
    fn read_timeout_error_preserves_request_target() {
        assert_eq!(
            map_read_error(
                io::Error::from(io::ErrorKind::TimedOut),
                TimeoutPolicy::Api,
                HttpMethod::Get,
                "/example/resource",
            )
            .detail(),
            Some(
                "GET /example/resource exceeded local convey timeout (connect=2s, read=20s, total=30s)"
            )
        );
    }

    #[test]
    fn only_a_local_timeout_has_a_translatable_detail() {
        let local = request_timeout(TimeoutPolicy::SseOpen, HttpMethod::Get, "/fixture/Δ");
        let source = local.detail().unwrap();
        assert!(source.ends_with("read=none, total=none)"));
        let supplied = ClientError::timeout(Some(source.to_owned()));
        assert_eq!(supplied.detail_for("en-XA").as_deref(), Some(source));
        let requested = solstone_core_cli_copy::packaged_locale(Some("en-XA"));
        let display = local.detail_for(requested).unwrap();
        assert!(display.contains("/fixture/Δ"));
        assert_eq!(
            display == source,
            requested == solstone_core_cli_copy::ENGLISH
        );
    }

    #[test]
    fn read_non_timeout_error_is_unreachable() {
        assert!(matches!(
            map_read_error(
                io::Error::from(io::ErrorKind::ConnectionReset),
                TimeoutPolicy::Api,
                HttpMethod::Get,
                "/example/resource",
            ),
            ClientError::Unreachable { detail: Some(_) }
        ));
    }

    #[test]
    fn ureq_connection_refused_is_unreachable() {
        assert!(matches!(
            map_ureq_error(
                ureq::Error::Io(io::Error::from(io::ErrorKind::ConnectionRefused)),
                TimeoutPolicy::Api,
                HttpMethod::Get,
                "/example/resource",
            ),
            ClientError::Unreachable { .. }
        ));
    }

    #[test]
    fn ureq_io_timeout_is_timeout() {
        assert!(matches!(
            map_ureq_error(
                ureq::Error::Io(io::Error::from(io::ErrorKind::TimedOut)),
                TimeoutPolicy::Api,
                HttpMethod::Get,
                "/example/resource",
            ),
            ClientError::Timeout { .. }
        ));
    }

    #[test]
    fn ureq_timeout_variant_is_timeout() {
        assert!(matches!(
            map_ureq_error(
                ureq::Error::Timeout(ureq::Timeout::RecvBody),
                TimeoutPolicy::Api,
                HttpMethod::Get,
                "/example/resource",
            ),
            ClientError::Timeout { .. }
        ));
    }
}

#[cfg(all(test, feature = "full-tests"))]
mod delete_body_tests {
    use std::collections::BTreeMap;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::thread::JoinHandle;

    use serde_json::{Value, json};

    use super::*;
    use crate::seam::HttpTransport;

    /// A local server that answers one request, handing back its request line
    /// and body.
    fn serve_once() -> (u16, JoinHandle<(String, Vec<u8>)>) {
        let listener = TcpListener::bind("127.0.0.1:0").expect("listener");
        let port = listener.local_addr().expect("address").port();
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("connection");
            let mut received = Vec::new();
            let mut chunk = [0_u8; 1024];
            let head_end = loop {
                let read = stream.read(&mut chunk).expect("read");
                assert!(read > 0, "the request ended before its head");
                received.extend_from_slice(&chunk[..read]);
                if let Some(at) = received.windows(4).position(|w| w == b"\r\n\r\n") {
                    break at + 4;
                }
            };
            let head = String::from_utf8_lossy(&received[..head_end]).into_owned();
            let length = head
                .lines()
                .find_map(|line| {
                    let (name, value) = line.split_once(':')?;
                    name.eq_ignore_ascii_case("content-length")
                        .then(|| value.trim().parse::<usize>().ok())
                        .flatten()
                })
                .unwrap_or(0);
            let mut body = received[head_end..].to_vec();
            while body.len() < length {
                let read = stream.read(&mut chunk).expect("read body");
                assert!(read > 0, "the request ended before its body");
                body.extend_from_slice(&chunk[..read]);
            }
            let answer = br#"{"success":true,"trash":{"id":"t","erase_at":"later"}}"#;
            write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                answer.len()
            )
            .expect("answer head");
            stream.write_all(answer).expect("answer");
            let request_line = head.lines().next().unwrap_or_default().to_owned();
            (request_line, body)
        });
        (port, server)
    }

    #[test]
    fn a_delete_with_a_body_sends_it() {
        let (port, server) = serve_once();
        let transport = UreqHttpTransport::new(i64::from(port));
        let response = transport
            .request(ApiRequest {
                method: HttpMethod::Delete,
                path: "/app/settings/api/facet/work".to_owned(),
                params: vec![],
                json: Some(json!({"consent": true, "erase": true})),
                headers: vec![],
                policy: TimeoutPolicy::Api,
            })
            .expect("response");
        assert_eq!(response.status, 200);
        let (line, body) = server.join().expect("server");
        assert_eq!(line, "DELETE /app/settings/api/facet/work HTTP/1.1");
        let body: Value = serde_json::from_slice(&body).expect("JSON body");
        assert_eq!(body, json!({"consent": true, "erase": true}));
    }

    #[test]
    fn journal_facet_delete_reaches_the_server_with_its_consent() {
        let (port, server) = serve_once();
        let transport = UreqHttpTransport::new(i64::from(port));
        let args = vec!["work".to_owned(), "--yes".to_owned()];
        let (_, handler) =
            crate::aggregate::handler_for(&["journal", "facet", "delete"]).expect("command");
        let output = handler(crate::command::CommandContext {
            args: &args,
            env: &BTreeMap::new(),
            stdin: "".into(),
            transport: &transport,
            clock: None,
            files: None,
            build_identity: None,
            client_item_ids: None,
            notification_sink: None,
            link_pairing: None,
            link_serve: None,
            link_status_probe: None,
        });
        assert_eq!(output.exit, 0, "{}", output.stderr);
        let (line, body) = server.join().expect("server");
        assert_eq!(line, "DELETE /app/settings/api/facet/work HTTP/1.1");
        let body: Value = serde_json::from_slice(&body).expect("JSON body");
        assert_eq!(body["consent"], true);
    }

    #[test]
    fn locale_headers_stay_empty_in_english_and_forward_other_locales() {
        assert!(super::locale_headers(solstone_core_cli_copy::ENGLISH).is_empty());
        assert_eq!(
            super::locale_headers("en-XA"),
            vec![("X-Solstone-Locale".to_owned(), "en-XA".to_owned())]
        );
    }

    #[cfg(all(windows, feature = "full-tests"))]
    #[test]
    fn windows_named_pipe_transport_handles_streaming_routing_and_fail_closed() {
        use std::ffi::OsString;
        use std::io::{Read, Write};
        use std::path::PathBuf;
        use std::sync::atomic::{AtomicU64, Ordering};

        use solstone_core_local_endpoint::{
            BlockingPipeServer, INTERNAL_PORT_ENV, INTERNAL_ROOT_ENV, RuntimeRecord,
        };

        static CLIENT_SEQ: AtomicU64 = AtomicU64::new(0);
        let pipe = PathBuf::from(format!(
            r"\\.\pipe\solstone-cli-client-test-{}-{}",
            std::process::id(),
            CLIENT_SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        let mut server = BlockingPipeServer::bind(&pipe).unwrap();
        let large_len: usize = 17 * 1024 * 1024;
        let server_thread = std::thread::spawn(move || {
            let read_req = |conn: &mut std::fs::File| {
                let mut req = Vec::new();
                let mut buf = [0u8; 4096];
                while !req.windows(4).any(|w| w == b"\r\n\r\n") {
                    let n = conn.read(&mut buf).unwrap();
                    if n == 0 {
                        break;
                    }
                    req.extend_from_slice(&buf[..n]);
                }
                let head_end = req.windows(4).position(|w| w == b"\r\n\r\n").unwrap();
                let head = String::from_utf8_lossy(&req[..head_end]).into_owned();
                let content_len = head
                    .lines()
                    .find_map(|line| {
                        let (k, v) = line.split_once(':')?;
                        k.eq_ignore_ascii_case("content-length")
                            .then(|| v.trim().parse::<usize>().ok())?
                    })
                    .unwrap_or(0);
                while req.len() < head_end + 4 + content_len {
                    let n = conn.read(&mut buf).unwrap();
                    if n == 0 {
                        break;
                    }
                    req.extend_from_slice(&buf[..n]);
                }
                head
            };

            // 1. > 16 MiB body
            let mut c = server.accept().unwrap();
            let head = read_req(&mut c);
            assert!(head.starts_with("GET /api/big HTTP/1.1"));
            write!(
                c,
                "HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nContent-Length: {large_len}\r\nConnection: close\r\n\r\n"
            )
            .unwrap();
            let block: Vec<u8> = (0..65536).map(|i| (i % 241) as u8).collect();
            let mut left = large_len;
            while left > 0 {
                let take = left.min(block.len());
                c.write_all(&block[..take]).unwrap();
                left -= take;
            }
            BlockingPipeServer::flush_file(&c);
            drop(c);

            // 2. Chunked JSON response
            let mut c = server.accept().unwrap();
            let _ = read_req(&mut c);
            c.write_all(
                b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nTransfer-Encoding: chunked\r\n\r\n7\r\n{\"ok\":t\r\n4\r\nrue}\r\n0\r\n\r\n",
            )
            .unwrap();
            BlockingPipeServer::flush_file(&c);
            drop(c);

            // 3. Multipart upload (non-JSON Content-Type)
            let mut c = server.accept().unwrap();
            let head = read_req(&mut c);
            assert!(
                head.to_ascii_lowercase()
                    .contains("content-type: multipart/form-data; boundary=test-bound")
            );
            c.write_all(
                b"HTTP/1.1 201 Created\r\nContent-Type: application/json\r\nContent-Length: 11\r\nConnection: close\r\n\r\n{\"saved\":1}",
            )
            .unwrap();
            BlockingPipeServer::flush_file(&c);
            drop(c);

            // 4. Streaming SSE
            let mut c = server.accept().unwrap();
            let _ = read_req(&mut c);
            c.write_all(
                b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nConnection: close\r\n\r\ndata: first\n\n",
            )
            .unwrap();
            BlockingPipeServer::flush_file(&c);
            std::thread::sleep(Duration::from_millis(60));
            c.write_all(b"data: second\n\n").unwrap();
            BlockingPipeServer::flush_file(&c);
        });

        let selected = UreqHttpTransport::for_environment_windows_with(
            5015,
            |_| None,
            || Ok(Some(pipe.clone())),
            solstone_core_local_endpoint::pipe_exists,
            |_| unreachable!("no runtime probe when INTERNAL_ROOT_ENV is unset"),
        );
        assert_eq!(selected.base_url, "http://localhost");

        let big = selected
            .request(ApiRequest {
                method: HttpMethod::Get,
                path: "/api/big".to_owned(),
                params: vec![],
                json: None,
                headers: vec![],
                policy: TimeoutPolicy::Upload,
            })
            .unwrap();
        assert_eq!(big.body.len(), large_len);

        let chunked = selected
            .request(ApiRequest {
                method: HttpMethod::Get,
                path: "/api/chunked".to_owned(),
                params: vec![],
                json: None,
                headers: vec![],
                policy: TimeoutPolicy::Api,
            })
            .unwrap();
        assert_eq!(chunked.body, br#"{"ok":true}"#);

        let uploaded = selected
            .upload(UploadRequest {
                path: "/api/upload".to_owned(),
                files: vec![MultipartFile {
                    field_name: "file".to_owned(),
                    filename: "note.txt".to_owned(),
                    content_type: Some("text/plain".to_owned()),
                    body: b"hello".to_vec(),
                }],
                data: vec![],
                headers: vec![],
                boundary: Some("test-bound".to_owned()),
                policy: TimeoutPolicy::Upload,
            })
            .unwrap();
        assert_eq!(uploaded.status, 201);

        let mut sse = selected
            .open_sse(SseRequest {
                path: "/api/events".to_owned(),
                policy: TimeoutPolicy::SseOpen,
            })
            .unwrap();
        let mut sse_text = String::new();
        sse.body.read_to_string(&mut sse_text).unwrap();
        assert!(sse_text.contains("data: first") && sse_text.contains("data: second"));
        server_thread.join().unwrap();

        // Explicit --port stays on TCP 127.0.0.1:<port>.
        let explicit = UreqHttpTransport::for_environment(5123, true);
        assert_eq!(explicit.base_url, "http://127.0.0.1:5123");

        // SOLSTONE_JOURNAL_SOCKET="" and absent pipe (NotFound) fall back to TCP.
        let disabled = UreqHttpTransport::for_environment_windows_with(
            5124,
            |_| None,
            || Ok(None),
            |_| unreachable!(),
            |_| unreachable!(),
        );
        assert_eq!(disabled.base_url, "http://127.0.0.1:5124");

        let absent = PathBuf::from(format!("{}-absent", pipe.display()));
        let not_found = UreqHttpTransport::for_environment_windows_with(
            5125,
            |_| None,
            || Ok(Some(absent)),
            solstone_core_local_endpoint::pipe_exists,
            |_| unreachable!(),
        );
        assert_eq!(not_found.base_url, "http://127.0.0.1:5125");

        // PermissionDenied under INTERNAL_ROOT_ENV fails closed (stays on pipe, never TCP).
        let denied = UreqHttpTransport::for_environment_windows_with(
            5126,
            |key| match key {
                k if k == INTERNAL_ROOT_ENV => Some(OsString::from(r"C:\journal-a")),
                k if k == INTERNAL_PORT_ENV => Some(OsString::from("5199")),
                _ => None,
            },
            || Ok(Some(pipe.clone())),
            |_| true,
            |_| {
                Err(std::io::Error::new(
                    std::io::ErrorKind::PermissionDenied,
                    "wrong SID",
                ))
            },
        );
        assert_eq!(denied.base_url, "http://localhost");

        // socket_path Err(_) fails closed (never TCP).
        let sid_err = UreqHttpTransport::for_environment_windows_with(
            5127,
            |_| None,
            || Err(std::io::Error::other("sid error")),
            |_| unreachable!(),
            |_| unreachable!(),
        );
        assert_eq!(sid_err.base_url, "http://localhost");

        // INTERNAL_ROOT_ENV mismatch routes to INTERNAL_PORT_ENV instead of foreign pipe.
        let mismatch = UreqHttpTransport::for_environment_windows_with(
            5015,
            |key| match key {
                k if k == INTERNAL_ROOT_ENV => Some(OsString::from(r"C:\journal-a")),
                k if k == INTERNAL_PORT_ENV => Some(OsString::from("5188")),
                _ => None,
            },
            || Ok(Some(pipe)),
            |_| true,
            |p| {
                Ok(RuntimeRecord {
                    generation: "g".to_owned(),
                    pid: 1,
                    process_start_time: serde_json::json!(1),
                    journal_root: PathBuf::from(r"C:\journal-b"),
                    tcp_port: 5015,
                    socket_path: p.to_path_buf(),
                })
            },
        );
        assert_eq!(mismatch.base_url, "http://127.0.0.1:5188");
    }
}

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::io::{Cursor, Read};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::Value as JsonValue;

#[path = "multipart.rs"]
mod multipart;
use multipart::MultipartBody;
pub use multipart::{UploadError, UploadSource, build_multipart_body};

use crate::error::ClientError;
use crate::seam::{EndpointCall, HttpTransport, LinkStatusProbe};

#[cfg(any(target_os = "linux", target_os = "macos", windows))]
#[path = "local_target.rs"]
mod local_target;

#[cfg(all(
    test,
    feature = "full-tests",
    any(target_os = "linux", target_os = "macos", windows)
))]
#[path = "local_target_tests.rs"]
mod local_target_tests;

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
    StreamingUpload,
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
            TimeoutPolicy::StreamingUpload => TimeoutSpec {
                total: None,
                ..TimeoutPolicy::Upload.spec()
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
            TimeoutPolicy::StreamingUpload => "streaming-upload",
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
pub struct MultipartFile<B = Vec<u8>> {
    pub field_name: String,
    pub filename: String,
    pub content_type: Option<String>,
    pub body: B,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UploadRequest<B = Vec<u8>> {
    pub path: String,
    pub files: Vec<MultipartFile<B>>,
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LocalTargetState {
    Ready,
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    Stopped,
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    Unavailable,
}

pub struct UreqHttpTransport {
    base_url: String,
    api_agent: ureq::Agent,
    upload_agent: ureq::Agent,
    sse_agent: ureq::Agent,
    boundary_generator: Arc<dyn BoundaryGenerator>,
    local_target_state: LocalTargetState,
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
            local_target_state: LocalTargetState::Ready,
        }
    }

    /// Select local IPC or explicitly configured TCP for the current journal.
    #[must_use]
    pub fn for_environment(port: i64, explicit_port: bool) -> Self {
        #[cfg(any(target_os = "linux", target_os = "macos", windows))]
        {
            Self::for_environment_with(
                port,
                explicit_port,
                |name| std::env::var_os(name),
                solstone_core_local_endpoint::socket_path,
                solstone_core_local_endpoint::socket_for_journal,
            )
        }
        #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
        {
            let _ = explicit_port;
            Self::new(port)
        }
    }

    /// Test seam exercising environment-driven target selection with a supplied
    /// lookup function and no reads from the host process environment.
    #[cfg(all(
        feature = "store-test-hooks",
        any(target_os = "linux", target_os = "macos", windows)
    ))]
    #[must_use]
    pub fn for_environment_with_lookup(
        port: i64,
        explicit_port: bool,
        lookup: impl Fn(&str) -> Option<std::ffi::OsString>,
    ) -> Self {
        use solstone_core_local_endpoint as endpoint;
        Self::for_environment_with(
            port,
            explicit_port,
            &lookup,
            || endpoint::socket_path_from(lookup(endpoint::SOCKET_ENV)),
            |journal| endpoint::socket_for_journal_from(journal, lookup(endpoint::SOCKET_ENV)),
        )
    }

    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    fn for_environment_with(
        port: i64,
        explicit_port: bool,
        lookup: impl Fn(&str) -> Option<std::ffi::OsString>,
        socket_path: impl FnOnce() -> std::io::Result<Option<std::path::PathBuf>>,
        socket_for_journal: impl FnOnce(&std::path::Path) -> std::io::Result<Option<std::path::PathBuf>>,
    ) -> Self {
        use solstone_core_local_endpoint as endpoint;
        use ureq::unversioned::transport::TcpConnector;

        let select_root = |name| {
            lookup(name)
                .filter(|value| !value.is_empty())
                .map(std::fs::canonicalize)
                .transpose()
        };
        let (Ok(selected), Ok(internal)) = (
            select_root("SOLSTONE_JOURNAL"),
            select_root(endpoint::INTERNAL_ROOT_ENV),
        ) else {
            return Self::unavailable_local_target();
        };
        if selected.is_some() && internal.is_some() && selected != internal {
            return Self::unavailable_local_target();
        }
        let root = selected.or_else(|| internal.clone());
        if explicit_port {
            return Self::with_local_connector(
                format!("http://127.0.0.1:{port}"),
                TcpConnector::default,
                root,
                true,
                explicit_port,
            );
        }

        let explicit_socket = lookup(endpoint::SOCKET_ENV).is_some();
        let mut stopped_target = false;
        match socket_path() {
            Ok(Some(path)) => {
                let claims_default = !explicit_socket
                    && root.as_deref().is_none_or(|journal| {
                        socket_for_journal(journal).ok().flatten().as_deref()
                            == Some(path.as_path())
                    });
                let allow_stopped = claims_default || internal.is_some();
                #[cfg(any(target_os = "linux", target_os = "macos"))]
                {
                    use std::os::unix::fs::{FileTypeExt, MetadataExt};
                    match std::fs::symlink_metadata(&path) {
                        Ok(metadata)
                            if metadata.file_type().is_socket()
                                && metadata.uid() == endpoint::owner_uid() =>
                        {
                            return Self::with_local_connector(
                                "http://localhost".into(),
                                || endpoint::transport::UnixConnector(path.clone()),
                                root,
                                allow_stopped,
                                false,
                            );
                        }
                        Ok(_) => return Self::unavailable_local_target(),
                        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                            stopped_target = allow_stopped;
                        }
                        Err(_) => return Self::unavailable_local_target(),
                    }
                }
                #[cfg(windows)]
                {
                    if endpoint::pipe_exists(&path) {
                        return Self::with_local_connector(
                            "http://localhost".into(),
                            || endpoint::transport::NamedPipeConnector(path.clone()),
                            root,
                            allow_stopped,
                            false,
                        );
                    }
                    let valid_pipe_name = path
                        .to_str()
                        .is_some_and(|text| !text.is_empty() && !text.contains('\0'));
                    if !valid_pipe_name {
                        return Self::unavailable_local_target();
                    }
                    stopped_target = allow_stopped;
                }
            }
            Ok(None) => {}
            Err(_) => return Self::unavailable_local_target(),
        }

        // A port from the supervisor or sandbox must also carry its root.
        if internal.is_some()
            && let Some(value) = lookup(endpoint::INTERNAL_PORT_ENV)
            && let Some(port) = value.to_str().and_then(|value| value.parse::<u16>().ok())
            && port != 0
        {
            return Self::with_local_connector(
                format!("http://127.0.0.1:{port}"),
                TcpConnector::default,
                root,
                true,
                explicit_port,
            );
        }
        if stopped_target {
            Self::stopped_local_target()
        } else {
            Self::unavailable_local_target()
        }
    }

    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    fn stopped_local_target() -> Self {
        let mut transport = Self::with_base_url("http://localhost");
        transport.local_target_state = LocalTargetState::Stopped;
        transport
    }

    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    fn unavailable_local_target() -> Self {
        let mut transport = Self::with_base_url("http://localhost");
        transport.local_target_state = LocalTargetState::Unavailable;
        transport
    }

    fn check_local_target(&self) -> Result<(), ClientError> {
        match self.local_target_state {
            LocalTargetState::Ready => Ok(()),
            #[cfg(any(target_os = "linux", target_os = "macos", windows))]
            LocalTargetState::Stopped => Err(ClientError::unreachable(None)),
            #[cfg(any(target_os = "linux", target_os = "macos", windows))]
            LocalTargetState::Unavailable => Err(ClientError::LocalTargetUnavailable),
        }
    }

    #[cfg(windows)]
    #[must_use]
    pub fn with_named_pipe(path: &std::path::Path) -> Self {
        Self::with_local_connector(
            "http://localhost".into(),
            || solstone_core_local_endpoint::transport::NamedPipeConnector(path.to_owned()),
            None,
            true,
            false,
        )
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[must_use]
    pub fn with_unix_socket(path: &std::path::Path) -> Self {
        Self::with_local_connector(
            "http://localhost".into(),
            || solstone_core_local_endpoint::transport::UnixConnector(path.to_owned()),
            None,
            true,
            false,
        )
    }

    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    fn with_local_connector<C: ureq::unversioned::transport::Connector>(
        base_url: String,
        connector: impl Fn() -> C,
        root: Option<std::path::PathBuf>,
        allow_stopped_on_refused: bool,
        explicit_port: bool,
    ) -> Self {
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
                local_target::JournalConnector {
                    connector: connector(),
                    root: root.clone(),
                    allow_stopped_on_refused,
                    explicit_port,
                },
                ureq::unversioned::resolver::DefaultResolver::default(),
            )
        };
        Self {
            base_url,
            api_agent: make_agent(TimeoutPolicy::Api),
            upload_agent: make_agent(TimeoutPolicy::Upload),
            sse_agent: make_agent(TimeoutPolicy::SseOpen),
            boundary_generator: Arc::new(SystemBoundaryGenerator),
            local_target_state: LocalTargetState::Ready,
        }
    }

    fn agent(&self, policy: TimeoutPolicy) -> &ureq::Agent {
        match policy {
            TimeoutPolicy::Api => &self.api_agent,
            TimeoutPolicy::EntityMutation
            | TimeoutPolicy::Upload
            | TimeoutPolicy::StreamingUpload => &self.upload_agent,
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

    fn probe_endpoint(&self, endpoint: &std::path::Path) -> EndpointCall {
        endpoint_call(endpoint, HttpMethod::Get, LINK_STATUS_ROUTE)
    }

    fn browser_grant(&self, endpoint: &std::path::Path, path: &str) -> EndpointCall {
        let target = format!("{LINK_GRANT_ROUTE}?path={}", percent_encode_path(path));
        endpoint_call(endpoint, HttpMethod::Post, &target)
    }

    fn open_browser(&self, url: &str) -> bool {
        open_in_default_browser(url)
    }
}

#[cfg(windows)]
fn open_in_default_browser(url: &str) -> bool {
    solstone_core_local_endpoint::open_in_browser(url)
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn open_in_default_browser(url: &str) -> bool {
    let program = if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    std::process::Command::new(program)
        .arg(url)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
fn open_in_default_browser(_url: &str) -> bool {
    false
}

const LINK_STATUS_ROUTE: &str = "/_solstone/link/status";
const LINK_GRANT_ROUTE: &str = "/_bridge/browser-grant";

/// One request to a `link serve` private endpoint. The connector checks that
/// the far end runs as this account before it writes a byte: the runtime
/// record only says where to look.
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
fn endpoint_call(endpoint: &std::path::Path, method: HttpMethod, target: &str) -> EndpointCall {
    let agent = solstone_core_local_endpoint::socket_agent(endpoint, Duration::from_secs(5));
    let url = format!("http://localhost{target}");
    let route = target.split('?').next().unwrap_or(target);
    let sent = match method {
        HttpMethod::Post => agent.post(&url).send_empty(),
        _ => agent
            .get(&url)
            .header("Cache-Control", "no-cache")
            .header("Pragma", "no-cache")
            .call(),
    };
    match sent {
        Ok(response) => match collect_response(response, TimeoutPolicy::Api, method, route) {
            Ok(response) => EndpointCall::Answered(response),
            Err(error) => EndpointCall::Failed(error),
        },
        Err(error) => classify_endpoint_error(error, method, route),
    }
}

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
fn endpoint_call(_endpoint: &std::path::Path, _method: HttpMethod, _target: &str) -> EndpointCall {
    EndpointCall::NotListening
}

#[cfg(any(target_os = "linux", target_os = "macos", windows))]
fn classify_endpoint_error(error: ureq::Error, method: HttpMethod, route: &str) -> EndpointCall {
    if let ureq::Error::Io(io) = &error {
        match io.kind() {
            std::io::ErrorKind::NotFound | std::io::ErrorKind::ConnectionRefused => {
                return EndpointCall::NotListening;
            }
            std::io::ErrorKind::PermissionDenied => return EndpointCall::Unverified,
            _ => {}
        }
    }
    EndpointCall::Failed(map_ureq_error(error, TimeoutPolicy::Api, method, route))
}

/// Percent-encode a browser destination for the grant query. Everything but
/// unreserved characters and `/` is encoded, so the bridge decodes it exactly
/// once back to what was asked for.
fn percent_encode_path(path: &str) -> String {
    let mut encoded = String::with_capacity(path.len());
    for byte in path.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~' | b'/') {
            encoded.push(char::from(byte));
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}

impl HttpTransport for UreqHttpTransport {
    fn request(&self, request: ApiRequest) -> Result<HttpResponse, ClientError> {
        self.check_local_target()?;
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
        let request = request
            .map_bodies(|bytes| Ok(UploadSource::from_bytes(bytes)))
            .expect("an in-memory upload source is infallible");
        self.upload_stream(request).map_err(|error| match error {
            UploadError::Http(error) => error,
            UploadError::Source(error) => ClientError::unreachable(Some(error.to_string())),
        })
    }

    fn upload_stream(
        &self,
        request: UploadRequest<UploadSource>,
    ) -> Result<HttpResponse, UploadError> {
        self.check_local_target()?;
        let boundary = request
            .boundary
            .unwrap_or_else(|| self.boundary_generator.boundary());
        let mut body = MultipartBody::new(&request.data, request.files, &boundary)?;
        let url = build_url(&self.base_url, &request.path, &[]);
        let policy = request.policy;
        let mut builder = add_headers(self.agent(policy).post(&url), &request.headers)
            .header(
                "Content-Type",
                format!("multipart/form-data; boundary={boundary}"),
            )
            .header("Content-Length", body.length.to_string());
        if policy == TimeoutPolicy::StreamingUpload {
            // In pinned ureq 3.4, a header timeout also caps every body write
            // from the instant the headers finished. The connector bounds the
            // header write; give each subsequent body write its own budget.
            builder = builder
                .config()
                .timeout_global(None)
                .timeout_send_body(policy.spec().read)
                .build();
        }
        let result = builder.send(ureq::SendBody::from_reader(&mut body));
        if let Some(error) = body.source_error {
            return Err(UploadError::Source(error));
        }
        let response = result
            .map_err(|error| map_ureq_error(error, policy, HttpMethod::Post, &request.path))?;
        Ok(collect_response(
            response,
            policy,
            HttpMethod::Post,
            &request.path,
        )?)
    }

    fn open_sse(&self, request: SseRequest) -> Result<SseStream, ClientError> {
        self.check_local_target()?;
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

pub(crate) fn map_ureq_error(
    error: ureq::Error,
    policy: TimeoutPolicy,
    method: HttpMethod,
    path: &str,
) -> ClientError {
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    if let ureq::Error::Io(io) = &error
        && let Some(reason) = io
            .get_ref()
            .and_then(|cause| cause.downcast_ref::<local_target::ProbeError>())
    {
        return match reason {
            local_target::ProbeError::ClosedPort => ClientError::LocalAccessClosed,
            local_target::ProbeError::Unverified => ClientError::LocalTargetUnavailable,
        };
    }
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
    if policy == TimeoutPolicy::StreamingUpload {
        return ClientError::timeout(None);
    }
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

    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    #[test]
    fn resolved_explicit_default_port_forces_tcp_while_unset_uses_ipc_discovery() {
        use crate::convey_port::{DEFAULT_CONVEY_PORT, resolve_convey_port_with};
        use solstone_core_local_endpoint as endpoint;

        let explicit = resolve_convey_port_with(
            |_| Some(DEFAULT_CONVEY_PORT.to_string()),
            solstone_core_cli_copy::ENGLISH,
        )
        .expect("explicit 5015 should parse");
        assert!(explicit.explicit);
        assert_eq!(explicit.port, DEFAULT_CONVEY_PORT);
        let tcp_transport = UreqHttpTransport::for_environment_with(
            explicit.port,
            explicit.explicit,
            |name| (name == endpoint::SOCKET_ENV).then(|| "/unused/journal.sock".into()),
            || panic!("explicit 5015 must force TCP without socket discovery"),
            |_| panic!("explicit 5015 must force TCP without journal socket lookup"),
        );
        assert_eq!(tcp_transport.base_url, "http://127.0.0.1:5015");
        assert_eq!(tcp_transport.local_target_state, LocalTargetState::Ready);

        let unset = resolve_convey_port_with(|_| None, solstone_core_cli_copy::ENGLISH)
            .expect("unset port should default");
        assert!(!unset.explicit);
        assert_eq!(unset.port, DEFAULT_CONVEY_PORT);
        let mut looked_up_socket = false;
        let ipc_transport = UreqHttpTransport::for_environment_with(
            unset.port,
            unset.explicit,
            |_| None,
            || {
                looked_up_socket = true;
                Ok(None)
            },
            |_| Ok(None),
        );
        assert!(looked_up_socket);
        assert_eq!(ipc_transport.base_url, "http://localhost");
        assert_eq!(
            ipc_transport.local_target_state,
            LocalTargetState::Unavailable
        );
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
        use std::io::{Read, Write};
        use std::path::PathBuf;
        use std::sync::atomic::{AtomicU64, Ordering};

        use solstone_core_local_endpoint::{BlockingPipeServer, RUNTIME_ROUTE, RuntimeRecord};

        static CLIENT_SEQ: AtomicU64 = AtomicU64::new(0);
        let pipe = PathBuf::from(format!(
            r"\\.\pipe\solstone-cli-client-test-{}-{}",
            std::process::id(),
            CLIENT_SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        let mut server = BlockingPipeServer::bind(&pipe).unwrap();
        let selected_root = tempfile::tempdir().unwrap();
        let record = serde_json::to_vec(&RuntimeRecord {
            journal_root: selected_root.path().canonicalize().unwrap(),
            generation: "test-pipe".into(),
            pid: std::process::id(),
            process_start_time: serde_json::Value::Null,
            tcp_port: 0,
            socket_path: pipe.clone(),
        })
        .unwrap();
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
            drop(c);

            // 5. The verified request follows the runtime probe on this pipe.
            let mut c = server.accept().unwrap();
            let head = read_req(&mut c);
            assert!(head.starts_with(&format!("GET {RUNTIME_ROUTE} HTTP/1.1")));
            write!(
                c,
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n",
                record.len()
            )
            .unwrap();
            c.write_all(&record).unwrap();
            let head = read_req(&mut c);
            assert!(head.starts_with("POST /api/verified HTTP/1.1"));
            c.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{}")
                .unwrap();
            BlockingPipeServer::flush_file(&c);
        });

        let selected = UreqHttpTransport::with_named_pipe(&pipe);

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

        let pipe_for_journal = pipe.clone();
        let selected = UreqHttpTransport::for_environment_with(
            5015,
            false,
            |name| (name == "SOLSTONE_JOURNAL").then(|| selected_root.path().into()),
            || Ok(Some(pipe)),
            |_| Ok(Some(pipe_for_journal)),
        );
        let verified = selected.request(ApiRequest {
            method: HttpMethod::Post,
            path: "/api/verified".into(),
            params: vec![],
            json: Some(serde_json::json!({})),
            headers: vec![],
            policy: TimeoutPolicy::Api,
        });
        assert_eq!(verified.unwrap().status, 200);
        server_thread.join().unwrap();
    }
}

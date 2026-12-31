// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::LoopbackAddr;
use crate::plan::Platform;
use crate::tier::FLOOR_PARALLEL_SLOTS;

const INPUT_SCHEMA: &str = "solstone-local-connect-input-v1";
const TIMEOUT: Duration = Duration::from_secs(1);

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConnectInput {
    pub schema: String,
    pub journal_path: String,
    pub bind_address: LoopbackAddr,
    pub default_model_id: String,
    pub platform: Platform,
}

pub type RefreshAuthorityFn = Box<dyn FnMut(Instant) -> Result<(u64, u16, String), String> + Send>;
pub type RefreshEmbeddedAuthorityFn =
    Box<dyn FnMut(Instant) -> Result<crate::embedded::InferenceCredentials, String> + Send>;

pub struct LocalInferenceAuthority {
    pub generation: u64,
    pub port: u16,
    pub token: String,
    pub refresh: Option<RefreshAuthorityFn>,
    pub refreshed: bool,
    embedded_refresh: Option<RefreshEmbeddedAuthorityFn>,
    pub(crate) retirement: Option<std::sync::Arc<crate::embedded::InferenceRetirement>>,
    deadline: Instant,
}

impl std::fmt::Debug for LocalInferenceAuthority {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LocalInferenceAuthority")
            .field("generation", &self.generation)
            .field("port", &self.port)
            .field("token_len", &self.token.len())
            .field(
                "has_refresh",
                &(self.refresh.is_some() || self.embedded_refresh.is_some()),
            )
            .field("refreshed", &self.refreshed)
            .finish()
    }
}

impl std::fmt::Display for LocalInferenceAuthority {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "LocalInferenceAuthority(gen={}, port={}, token_len={})",
            self.generation,
            self.port,
            self.token.len()
        )
    }
}

impl LocalInferenceAuthority {
    pub fn new(
        generation: u64,
        port: u16,
        token: String,
        refresh: Option<RefreshAuthorityFn>,
    ) -> Self {
        Self {
            generation,
            port,
            token,
            refresh,
            refreshed: false,
            embedded_refresh: None,
            retirement: None,
            deadline: Instant::now() + Duration::from_secs(120),
        }
    }

    pub fn new_embedded(refresh: RefreshEmbeddedAuthorityFn) -> Self {
        let mut authority = Self::new(0, 0, String::new(), None);
        authority.embedded_refresh = Some(refresh);
        authority
    }

    pub fn token(&self) -> &str {
        &self.token
    }

    pub fn generation(&self) -> u64 {
        self.generation
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    /// Take one coherent snapshot for a new operation; never reuse a previous turn's token.
    pub fn begin_operation(&mut self, deadline: Instant) -> Result<(), String> {
        self.deadline = deadline;
        self.refreshed = false;
        self.retirement = None;
        if let Some(refresh) = self.embedded_refresh.as_mut() {
            self.token.clear();
            self.port = 0;
            self.retirement = None;
            let snapshot = refresh(deadline)?;
            self.generation = snapshot.generation;
            self.port = snapshot.port;
            self.token = String::from_utf8(snapshot.token).map_err(|error| error.to_string())?;
            self.retirement = Some(snapshot.retirement);
        } else if let Some(refresh) = self.refresh.as_mut() {
            self.token.clear();
            self.port = 0;
            let (generation, port, token) = refresh(deadline)?;
            self.generation = generation;
            self.port = port;
            self.token = token;
        }
        if Instant::now() >= deadline || self.port == 0 || self.token.is_empty() {
            return Err("local provider credentials unavailable".into());
        }
        Ok(())
    }

    pub fn refresh_if_needed(&mut self) -> Result<bool, String> {
        if self.refreshed {
            return Ok(false);
        }
        if self.embedded_refresh.is_some() {
            self.begin_operation(self.deadline)?;
            self.refreshed = true;
            return Ok(true);
        }
        if let Some(refresh_fn) = self.refresh.as_mut() {
            self.refreshed = true;
            let (generation, port, token) = refresh_fn(self.deadline)?;
            if Instant::now() >= self.deadline || port == 0 || token.is_empty() {
                return Err("local provider credentials unavailable".into());
            }
            self.generation = generation;
            self.port = port;
            self.token = token;
            self.refreshed = true;
            Ok(true)
        } else {
            Ok(false)
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ConnectedServer {
    pub model_id: String,
    pub served_model_id: String,
    pub port: u16,
    pub base_url: String,
    pub parallel_slots: u32,
    pub capacity_source: String,
    pub profile: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "outcome", rename_all = "kebab-case")]
pub enum ConnectOutcome {
    Ready { server: ConnectedServer },
    Loading { reason: String },
    NotReady { reason: String },
    Failed { reason: String },
}

pub(crate) trait ConnectTransport {
    fn get(
        &self,
        base_url: &str,
        path: &str,
        auth_token: Option<&str>,
    ) -> Result<(u16, String), String>;
}

struct UreqConnectTransport {
    deadline: Instant,
}

impl ConnectTransport for UreqConnectTransport {
    fn get(
        &self,
        base_url: &str,
        path: &str,
        auth_token: Option<&str>,
    ) -> Result<(u16, String), String> {
        let remaining = self
            .deadline
            .checked_duration_since(Instant::now())
            .filter(|d| !d.is_zero())
            .ok_or("local connect deadline exceeded")?;
        let timeout = TIMEOUT.min(remaining);
        let config = solstone_core_https::agent_config()
            .proxy(None)
            .http_status_as_error(false)
            .timeout_connect(Some(timeout))
            .timeout_recv_response(Some(timeout))
            .timeout_recv_body(Some(timeout))
            .timeout_global(Some(remaining.min(TIMEOUT * 2)))
            .build();
        let mut req = ureq::Agent::new_with_config(config).get(&format!("{base_url}{path}"));
        if let Some(token) = auth_token.filter(|t| !t.is_empty()) {
            req = req.header("Authorization", &format!("Bearer {token}"));
        }
        let response = req.call().map_err(|error| error.to_string())?;
        let status = response.status().as_u16();
        let mut body = response.into_body();
        body.read_to_string()
            .map(|text| (status, text))
            .map_err(|error| error.to_string())
    }
}

pub fn connect(input: ConnectInput) -> ConnectOutcome {
    connect_with_authority(input, None)
}

pub fn connect_with_authority(
    input: ConnectInput,
    authority: Option<&mut LocalInferenceAuthority>,
) -> ConnectOutcome {
    connect_with_authority_until(input, authority, Instant::now() + TIMEOUT * 4)
}

pub fn connect_with_authority_until(
    input: ConnectInput,
    mut authority: Option<&mut LocalInferenceAuthority>,
    deadline: Instant,
) -> ConnectOutcome {
    if let Some(auth) = authority.as_deref_mut()
        && let Err(reason) = auth.begin_operation(deadline)
    {
        return ConnectOutcome::NotReady { reason };
    }
    connect_with_transport_and_authority(input, &UreqConnectTransport { deadline }, authority)
}

#[allow(dead_code)]
pub(crate) fn connect_with(
    input: ConnectInput,
    transport: &dyn ConnectTransport,
) -> ConnectOutcome {
    connect_with_transport_and_authority(input, transport, None)
}

pub(crate) fn connect_with_transport_and_authority(
    input: ConnectInput,
    transport: &dyn ConnectTransport,
    mut authority: Option<&mut LocalInferenceAuthority>,
) -> ConnectOutcome {
    if input.schema != INPUT_SCHEMA {
        return ConnectOutcome::Failed {
            reason: "unsupported connect input schema".into(),
        };
    }
    if input.platform.requires_runtime_authority()
        && authority
            .as_ref()
            .is_none_or(|auth| auth.port == 0 || auth.token.is_empty())
    {
        return ConnectOutcome::NotReady {
            reason: "local provider credentials unavailable".into(),
        };
    }
    let health_dir = PathBuf::from(&input.journal_path).join("health");
    let mut port = match authority.as_ref() {
        Some(auth) => auth.port,
        None => match std::fs::read_to_string(health_dir.join("local.port"))
            .ok()
            .and_then(|text| text.trim().parse::<u16>().ok())
        {
            Some(port) => port,
            None => {
                return ConnectOutcome::NotReady {
                    reason: "no local service port".into(),
                };
            }
        },
    };
    let mut base_url = format!("http://{}:{port}", input.bind_address);

    let mut health = transport.get(
        &base_url,
        "/health",
        authority.as_ref().map(|auth| auth.token.as_str()),
    );
    if let Ok((401 | 403, _)) = health
        && let Some(auth) = authority.as_mut()
        && auth.refresh_if_needed().unwrap_or(false)
    {
        port = auth.port;
        base_url = format!("http://{}:{port}", input.bind_address);
        health = transport.get(&base_url, "/health", Some(auth.token.as_str()));
    }
    let served_model_id = match health {
        Ok((200, text)) => match serde_json::from_str::<Value>(&text).ok() {
            Some(Value::Object(body)) => match body.get("loaded_model") {
                None => input.default_model_id.clone(),
                Some(Value::String(value)) if !value.trim().is_empty() => value.clone(),
                Some(_) => {
                    return ConnectOutcome::NotReady {
                        reason: "health loaded_model is blank or invalid".into(),
                    };
                }
            },
            _ => input.default_model_id.clone(),
        },
        Ok((503, text)) if text.to_ascii_lowercase().contains("loading model") => {
            return ConnectOutcome::Loading {
                reason: "loading model".into(),
            };
        }
        Ok((status, text)) => {
            return ConnectOutcome::Failed {
                reason: format!("HTTP {status}: {}", truncate(&text)),
            };
        }
        Err(reason) => return ConnectOutcome::Failed { reason },
    };

    let capacity = if input.platform.requires_runtime_authority() {
        let mut auth_token = authority.as_ref().map(|a| a.token.clone());
        let mut props_res = transport.get(&base_url, "/props", auth_token.as_deref());
        if let Ok((401 | 403, _)) = props_res
            && let Some(auth) = authority.as_mut()
            && auth.refresh_if_needed().unwrap_or(false)
        {
            port = auth.port;
            base_url = format!("http://{}:{port}", input.bind_address);
            auth_token = Some(auth.token.clone());
            props_res = transport.get(&base_url, "/props", auth_token.as_deref());
        }
        match props_res {
            Ok((200, text)) => match total_slots(&text) {
                Some(slots) => (slots, "props".into()),
                None => {
                    return ConnectOutcome::Failed {
                        reason: "props response missing total_slots".into(),
                    };
                }
            },
            Ok((503, text)) if text.to_ascii_lowercase().contains("loading model") => {
                return ConnectOutcome::Loading {
                    reason: "loading model".into(),
                };
            }
            Ok((status, text)) => {
                return ConnectOutcome::Failed {
                    reason: format!("HTTP {status}: {}", truncate(&text)),
                };
            }
            Err(reason) => return ConnectOutcome::Failed { reason },
        }
    } else {
        discover_capacity(
            transport,
            &base_url,
            authority.as_ref().map(|auth| auth.token.as_str()),
        )
    };

    ConnectOutcome::Ready {
        server: ConnectedServer {
            model_id: input.default_model_id,
            served_model_id,
            port,
            base_url,
            parallel_slots: capacity.0,
            capacity_source: capacity.1,
            profile: profile_for_slots(input.platform, capacity.0).into(),
        },
    }
}

fn discover_capacity(
    transport: &dyn ConnectTransport,
    base_url: &str,
    auth_token: Option<&str>,
) -> (u32, String) {
    if let Ok((200, text)) = transport.get(base_url, "/props", auth_token)
        && let Some(slots) = total_slots(&text)
    {
        return (slots, "props".into());
    }
    (FLOOR_PARALLEL_SLOTS, "default".into())
}

/// Read the running bundled server's capacity, or use the single-slot floor.
pub fn bundled_parallel_slots(journal: &Path) -> u32 {
    bundled_parallel_slots_with_authority(journal, None)
}

/// Read the running bundled server's capacity with the engine's credential when
/// the caller holds an authority, or use the single-slot floor.
pub fn bundled_parallel_slots_with_authority(
    journal: &Path,
    authority: Option<&mut LocalInferenceAuthority>,
) -> u32 {
    let deadline = Instant::now() + TIMEOUT;
    let (port, token) = match authority {
        Some(auth) => {
            if auth.begin_operation(deadline).is_err() {
                return FLOOR_PARALLEL_SLOTS;
            }
            (auth.port, Some(auth.token.clone()))
        }
        None => match std::fs::read_to_string(journal.join("health/local.port"))
            .ok()
            .and_then(|text| text.trim().parse::<u16>().ok())
            .filter(|port| *port > 0)
        {
            Some(port) => (port, None),
            None => return FLOOR_PARALLEL_SLOTS,
        },
    };
    let transport = UreqConnectTransport { deadline };
    discover_capacity(
        &transport,
        &format!("http://127.0.0.1:{port}"),
        token.as_deref(),
    )
    .0
}

fn total_slots(props: &str) -> Option<u32> {
    serde_json::from_str::<Value>(props)
        .ok()
        .and_then(|value| props_slots(&value))
}

pub(crate) fn props_slots(props: &Value) -> Option<u32> {
    let value = props.get("total_slots")?;
    value
        .as_u64()
        .and_then(|slots| u32::try_from(slots).ok())
        .or_else(|| value.as_str()?.parse().ok())
        .filter(|slots| *slots > 0)
}
fn profile_for_slots(platform: Platform, slots: u32) -> &'static str {
    if platform == Platform::Darwin {
        "apple"
    } else if slots == 2 {
        "capable"
    } else if slots == 1 {
        "floor"
    } else {
        "advertised"
    }
}
fn truncate(text: &str) -> &str {
    &text[..text
        .char_indices()
        .nth(200)
        .map_or(text.len(), |(index, _)| index)]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::path::Path;

    struct ScriptedConnect {
        responses: RefCell<Vec<Result<(u16, String), String>>>,
        calls: RefCell<Vec<String>>,
        tokens: RefCell<Vec<Option<String>>>,
    }

    impl ConnectTransport for ScriptedConnect {
        fn get(
            &self,
            _: &str,
            path: &str,
            auth_token: Option<&str>,
        ) -> Result<(u16, String), String> {
            self.calls.borrow_mut().push(path.to_owned());
            self.tokens.borrow_mut().push(auth_token.map(str::to_owned));
            self.responses.borrow_mut().remove(0)
        }
    }

    // Port is written only so connect_with's file parse succeeds. The scripted
    // transport never opens a socket, so any parseable u16 is fine.
    fn journal(port: Option<u16>, context: Option<&str>) -> tempfile::TempDir {
        let root = tempfile::tempdir().expect("temp journal");
        let health = root.path().join("health");
        std::fs::create_dir_all(&health).expect("health directory");
        if let Some(port) = port {
            std::fs::write(health.join("local.port"), port.to_string()).expect("port");
        }
        if let Some(context) = context {
            std::fs::write(health.join("local.ctx"), context).expect("context");
        }
        root
    }

    fn input(root: &Path) -> ConnectInput {
        ConnectInput {
            schema: INPUT_SCHEMA.into(),
            journal_path: root.display().to_string(),
            bind_address: LoopbackAddr::IPV4_LOOPBACK,
            default_model_id: "default".into(),
            platform: Platform::Linux,
        }
    }

    fn ready(outcome: ConnectOutcome) -> ConnectedServer {
        match outcome {
            ConnectOutcome::Ready { server } => server,
            other => panic!("expected ready, got {other:?}"),
        }
    }

    fn scripted(responses: Vec<Result<(u16, String), String>>) -> ScriptedConnect {
        ScriptedConnect {
            responses: RefCell::new(responses),
            calls: RefCell::new(Vec::new()),
            tokens: RefCell::new(Vec::new()),
        }
    }

    #[test]
    fn slots_and_profiles_follow_advertised_capacity() {
        assert_eq!(total_slots(r#"{"total_slots": 3}"#), Some(3));
        assert_eq!(total_slots(r#"{"total_slots": "2"}"#), Some(2));
        for value in [
            "{}",
            r#"{"total_slots":0}"#,
            r#"{"total_slots":-1}"#,
            r#"{"total_slots":4294967296}"#,
            r#"{"total_slots":"invalid"}"#,
        ] {
            assert_eq!(total_slots(value), None);
        }
        assert_eq!(profile_for_slots(Platform::Darwin, 99), "apple");
        assert_eq!(profile_for_slots(Platform::Linux, 2), "capable");
        assert_eq!(profile_for_slots(Platform::Linux, 1), "floor");
        assert_eq!(profile_for_slots(Platform::Linux, 3), "advertised");
    }

    #[test]
    fn connect_defaults_served_model_and_prefers_props_capacity() {
        let transport = scripted(vec![
            Ok((200, "{}".into())),
            Ok((200, r#"{"total_slots":3}"#.into())),
        ]);
        let root = journal(Some(1), Some("32768"));
        let server = ready(connect_with(input(root.path()), &transport));
        assert_eq!(server.served_model_id, "default");
        assert_eq!(
            (server.parallel_slots, server.capacity_source.as_str()),
            (3, "props")
        );
        assert_eq!(*transport.calls.borrow(), ["/health", "/props"]);
    }

    #[test]
    fn connect_uses_served_model_and_ignores_stale_context_capacity() {
        let transport = scripted(vec![
            Ok((200, r#"{"loaded_model":"served"}"#.into())),
            Ok((200, "{}".into())),
        ]);
        let root = journal(Some(1), Some("32768"));
        let server = ready(connect_with(input(root.path()), &transport));
        assert_eq!(server.served_model_id, "served");
        assert_eq!(
            (server.parallel_slots, server.capacity_source.as_str()),
            (1, "default")
        );
    }

    #[test]
    fn connect_rejects_blank_served_model() {
        let transport = scripted(vec![Ok((200, r#"{"loaded_model":""}"#.into()))]);
        let root = journal(Some(1), None);
        assert!(matches!(
            connect_with(input(root.path()), &transport),
            ConnectOutcome::NotReady { .. }
        ));
    }

    #[test]
    fn connect_rejects_non_string_served_model() {
        let transport = scripted(vec![Ok((200, r#"{"loaded_model":1}"#.into()))]);
        let root = journal(Some(1), None);
        assert!(matches!(
            connect_with(input(root.path()), &transport),
            ConnectOutcome::NotReady { .. }
        ));
    }

    #[test]
    fn connect_rejects_unsupported_schema_and_missing_port() {
        let transport = scripted(vec![]);
        let mut invalid_schema = input(Path::new("/unused"));
        invalid_schema.schema = "unsupported".into();
        assert!(matches!(
            connect_with(invalid_schema, &transport),
            ConnectOutcome::Failed { ref reason } if reason == "unsupported connect input schema"
        ));
        assert!(transport.calls.borrow().is_empty());

        let root = journal(None, None);
        assert!(matches!(
            connect_with(input(root.path()), &transport),
            ConnectOutcome::NotReady { ref reason } if reason == "no local service port"
        ));
        assert!(transport.calls.borrow().is_empty());
    }

    #[test]
    fn connect_reports_loading_and_unexpected_http_status() {
        let loading = scripted(vec![Ok((503, "loading model".into()))]);
        let loading_root = journal(Some(1), None);
        assert!(matches!(
            connect_with(input(loading_root.path()), &loading),
            ConnectOutcome::Loading { ref reason } if reason == "loading model"
        ));

        let failed = scripted(vec![Ok((500, String::new()))]);
        let failed_root = journal(Some(1), None);
        assert!(matches!(
            connect_with(input(failed_root.path()), &failed),
            ConnectOutcome::Failed { ref reason } if reason.starts_with("HTTP 500:")
        ));
    }

    #[test]
    fn connect_uses_default_capacity_when_props_are_unavailable() {
        let transport = scripted(vec![Ok((200, "{}".into())), Ok((500, String::new()))]);
        let root = journal(Some(1), None);
        let server = ready(connect_with(input(root.path()), &transport));
        assert_eq!(
            (server.parallel_slots, server.capacity_source.as_str()),
            (FLOOR_PARALLEL_SLOTS, "default")
        );
    }

    #[test]
    fn connect_with_authority_threads_token_and_refreshes_on_401() {
        let transport = scripted(vec![
            Ok((200, "{}".into())),
            Ok((401, "unauthorized".into())),
            Ok((200, r#"{"total_slots":1}"#.into())),
        ]);
        let root = journal(None, None); // no local.port on disk
        let mut auth = LocalInferenceAuthority::new(
            1,
            8080,
            "secret-token-1".into(),
            Some(Box::new(|_| Ok((2, 9090, "secret-token-2".into())))),
        );
        let mut in_spec = input(root.path());
        in_spec.platform = Platform::Windows;
        let outcome = connect_with_transport_and_authority(in_spec, &transport, Some(&mut auth));
        let serialized = serde_json::to_string(&outcome).unwrap();
        assert!(!serialized.contains("secret-token"));
        let server = ready(outcome);
        assert_eq!(server.port, 9090);
        assert_eq!(auth.generation, 2);
        assert_eq!(auth.port, 9090);
        assert_eq!(auth.token, "secret-token-2");
        assert!(auth.refreshed);
        let tokens = transport.tokens.borrow();
        assert_eq!(tokens[0], Some("secret-token-1".into()));
        assert_eq!(tokens[1], Some("secret-token-1".into()));
        assert_eq!(tokens[2], Some("secret-token-2".into()));
    }

    #[test]
    fn mobile_health_and_capacity_use_the_same_live_generation_credential() {
        for platform in [Platform::Android, Platform::Ios] {
            let transport = scripted(vec![
                Ok((401, "unauthorized".into())),
                Ok((200, "{}".into())),
                Ok((200, r#"{"total_slots":1}"#.into())),
            ]);
            let mut request = input(Path::new("unused"));
            request.platform = platform;
            let mut authority = LocalInferenceAuthority::new(
                1,
                8080,
                "old-credential".into(),
                Some(Box::new(|_| Ok((2, 9090, "new-credential".into())))),
            );
            let server = ready(connect_with_transport_and_authority(
                request.clone(),
                &transport,
                Some(&mut authority),
            ));
            assert_eq!(server.port, 9090);
            assert_eq!(server.parallel_slots, 1);
            assert_eq!(
                *transport.tokens.borrow(),
                vec![
                    Some("old-credential".into()),
                    Some("new-credential".into()),
                    Some("new-credential".into())
                ]
            );
            let no_credentials = scripted(vec![]);
            assert!(matches!(
                connect_with_transport_and_authority(request, &no_credentials, None),
                ConnectOutcome::NotReady { .. }
            ));
            assert!(no_credentials.calls.borrow().is_empty());
        }
    }

    #[test]
    fn windows_health_200_props_401_without_refresh_returns_failed() {
        let transport = scripted(vec![
            Ok((200, "{}".into())),
            Ok((401, "unauthorized".into())),
        ]);
        let root = journal(Some(8080), Some("32768"));
        let mut auth = LocalInferenceAuthority::new(1, 8080, "secret-token-1".into(), None);
        let mut in_spec = input(root.path());
        in_spec.platform = Platform::Windows;
        let outcome = connect_with_transport_and_authority(in_spec, &transport, Some(&mut auth));
        assert!(matches!(
            outcome,
            ConnectOutcome::Failed { ref reason } if reason.contains("401")
        ));
        let serialized = serde_json::to_string(&outcome).unwrap();
        assert!(!serialized.contains("secret-token"));
    }

    #[test]
    fn windows_props_500_does_not_fall_back_to_context_or_default() {
        let transport = scripted(vec![
            Ok((200, "{}".into())),
            Ok((500, "internal error".into())),
        ]);
        let root = journal(Some(8080), Some("32768"));
        let mut in_spec = input(root.path());
        in_spec.platform = Platform::Windows;
        let mut auth = LocalInferenceAuthority::new(1, 8080, "secret-token".into(), None);
        let outcome = connect_with_transport_and_authority(in_spec, &transport, Some(&mut auth));
        assert!(matches!(
            outcome,
            ConnectOutcome::Failed { ref reason } if reason.contains("500")
        ));
    }

    #[test]
    fn windows_without_credentials_never_contacts_a_server() {
        let transport = scripted(vec![]);
        let mut in_spec = input(Path::new("unused"));
        in_spec.platform = Platform::Windows;
        let outcome = connect_with_transport_and_authority(in_spec.clone(), &transport, None);
        assert!(matches!(outcome, ConnectOutcome::NotReady { .. }));
        let mut empty = LocalInferenceAuthority::new(1, 8080, String::new(), None);
        let outcome = connect_with_transport_and_authority(in_spec, &transport, Some(&mut empty));
        assert!(matches!(outcome, ConnectOutcome::NotReady { .. }));
        assert!(transport.calls.borrow().is_empty());
    }

    #[test]
    fn authority_debug_and_display_redacts_token() {
        let auth = LocalInferenceAuthority::new(1, 8080, "sensitive_password_123".into(), None);
        let debug_str = format!("{auth:?}");
        assert!(!debug_str.contains("sensitive_password_123"));
        assert!(debug_str.contains("token_len: 22"));

        let display_str = format!("{auth}");
        assert!(!display_str.contains("sensitive_password_123"));
        assert!(display_str.contains("token_len=22"));
    }
    #[test]
    fn each_turn_gets_a_new_snapshot_and_one_refresh_with_the_same_deadline() {
        let mut generation = 0;
        let deadline = Instant::now() + Duration::from_secs(30);
        let mut auth = LocalInferenceAuthority::new(
            0,
            0,
            String::new(),
            Some(Box::new(move |observed| {
                assert_eq!(observed, deadline);
                generation += 1;
                Ok((generation, 8080, format!("token-{generation}")))
            })),
        );
        for expected in [1, 3, 5] {
            auth.begin_operation(deadline).unwrap();
            assert_eq!(auth.generation(), expected);
            assert!(auth.refresh_if_needed().unwrap());
            assert_eq!(auth.generation(), expected + 1);
            assert!(!auth.refresh_if_needed().unwrap());
        }
    }
}

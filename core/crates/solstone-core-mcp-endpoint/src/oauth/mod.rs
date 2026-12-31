// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Journal-hosted OAuth helpers for the MCP endpoint.

pub(crate) mod access_facts;
pub(crate) mod authorize;
pub(crate) mod bulkhead;
pub(crate) mod cimd;
pub(crate) mod dcr;
pub(crate) mod metadata;
pub(crate) mod pairing;
pub(crate) mod rate_limit;
pub(crate) mod redirect;
pub(crate) mod store;
pub(crate) mod token;
pub(crate) mod urlparse;

use std::path::Path;
use std::sync::Arc;

use crate::http1::{HttpRequest, HttpResponse};

use self::bulkhead::CimdBulkhead;
use self::rate_limit::PairingRateLimiter;
use self::store::{OAuthStore, OAuthStoreError, RegisteredClient};
pub(crate) use store::current_time;

#[cfg(feature = "full-tests")]
use rustls::pki_types::ServerName;
#[cfg(feature = "full-tests")]
use std::io;
#[cfg(feature = "full-tests")]
use std::net::SocketAddr;
#[cfg(feature = "full-tests")]
use tokio_rustls::TlsConnector;

pub(crate) const DCR_MAX_BODY_BYTES: usize = 16 * 1024;
pub(crate) const AUTHORIZE_MAX_BODY_BYTES: usize = 8 * 1024;
pub(crate) const TOKEN_MAX_BODY_BYTES: usize = 8 * 1024;
pub(crate) const MAX_CLIENT_ID_BYTES: usize = 2048;
pub(crate) const MAX_REDIRECT_URI_BYTES: usize = 2048;
pub(crate) const MAX_CLIENT_NAME_BYTES: usize = 256;
pub(crate) const MAX_REDIRECT_URIS_PER_CLIENT: usize = 16;
pub(crate) const MAX_STATE_BYTES: usize = 2 * 1024;
pub(crate) const MAX_CODE_BYTES: usize = 512;
const MAX_URLENCODED_PAIRS: usize = 128;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum RuntimeBinding {
    Unbound { canonical: String },
    Bound { canonical: String },
    Byo { canonical: String, generation: u64 },
}

impl RuntimeBinding {
    pub(crate) fn canonical(&self) -> &str {
        match self {
            Self::Unbound { canonical }
            | Self::Bound { canonical }
            | Self::Byo { canonical, .. } => canonical,
        }
    }

    pub(crate) fn grant_matches(
        &self,
        stored_resource: &Option<String>,
        stored_generation: Option<u64>,
    ) -> bool {
        match (self, stored_resource) {
            (Self::Unbound { .. }, None) => true,
            (Self::Bound { canonical }, Some(stored)) => stored == canonical,
            (
                Self::Byo {
                    canonical,
                    generation,
                },
                Some(stored),
            ) => stored == canonical && stored_generation == Some(*generation),
            _ => false,
        }
    }

    #[allow(dead_code)]
    pub(crate) fn door_name(&self) -> Option<&str> {
        match self {
            Self::Bound { canonical }
                if canonical == solstone_core_journal_config::MCP_LAN_DOOR_RESOURCE =>
            {
                Some("lan")
            }
            Self::Bound { .. } => Some("local"),
            Self::Byo { .. } => Some("byo"),
            Self::Unbound { .. } => None,
        }
    }

    pub(crate) fn stored_grant_resource(&self) -> Option<String> {
        match self {
            Self::Unbound { .. } => None,
            Self::Bound { canonical } | Self::Byo { canonical, .. } => Some(canonical.clone()),
        }
    }

    pub(crate) fn stored_grant_generation(&self) -> Option<u64> {
        match self {
            Self::Byo { generation, .. } => Some(*generation),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ResourceOrigin {
    /// solstone.me (`new`) and the local door (`new_bound`).
    /// Published origin is this string. Grant canonical is `{published}/mcp`.
    Fixed(String),
    /// LAN door. Published origin is `https://` plus the admitted Host, unchanged.
    /// Grant canonical is `MCP_LAN_DOOR_RESOURCE` (`urn:solstone:mcp-door:lan`).
    Request,
    // The owner-hostname door that builds this origin runs on Unix only.
    #[cfg_attr(not(unix), allow(dead_code))]
    Byo { origin: String, generation: u64 },
}

/// Process-local OAuth helpers bound to one journal root.
pub(crate) struct OAuthRuntime {
    pub(crate) journal_root: std::path::PathBuf,
    pub(crate) store: OAuthStore,
    pub(crate) pairing_limiter: PairingRateLimiter,
    pub(crate) cimd_bulkhead: Arc<CimdBulkhead>,
    pub(crate) resource_origin: ResourceOrigin,
    binds_grants: bool,
    #[cfg(feature = "full-tests")]
    pub(crate) cimd_fetch_override: Option<(SocketAddr, Arc<rustls::ClientConfig>)>,
}

impl OAuthRuntime {
    pub(crate) fn new(journal_root: &Path, resource_origin: String) -> Self {
        Self {
            journal_root: journal_root.to_path_buf(),
            store: OAuthStore::open(journal_root),
            pairing_limiter: PairingRateLimiter::new(),
            cimd_bulkhead: CimdBulkhead::new(),
            resource_origin: ResourceOrigin::Fixed(resource_origin),
            binds_grants: false,
            #[cfg(feature = "full-tests")]
            cimd_fetch_override: None,
        }
    }

    pub(crate) fn binding(&self) -> RuntimeBinding {
        match &self.resource_origin {
            ResourceOrigin::Fixed(origin) => {
                let canonical = format!("{origin}/mcp");
                if self.binds_grants {
                    RuntimeBinding::Bound { canonical }
                } else {
                    RuntimeBinding::Unbound { canonical }
                }
            }
            ResourceOrigin::Request => RuntimeBinding::Bound {
                canonical: solstone_core_journal_config::MCP_LAN_DOOR_RESOURCE.to_owned(),
            },
            ResourceOrigin::Byo { origin, generation } => RuntimeBinding::Byo {
                canonical: format!("{origin}/mcp"),
                generation: *generation,
            },
        }
    }

    /// Issues grants that verify only at `{origin}/mcp`.
    pub(crate) fn new_bound(journal_root: &Path, resource_origin: String) -> Self {
        let mut runtime = Self::new(journal_root, resource_origin);
        runtime.binds_grants = true;
        runtime
    }

    /// Construct a LAN-door runtime where the published origin is derived from each request's Host header.
    pub(crate) fn new_lan_door(journal_root: &Path) -> Self {
        Self {
            journal_root: journal_root.to_path_buf(),
            store: OAuthStore::open(journal_root),
            pairing_limiter: PairingRateLimiter::new(),
            cimd_bulkhead: CimdBulkhead::new(),
            resource_origin: ResourceOrigin::Request,
            binds_grants: true,
            #[cfg(feature = "full-tests")]
            cimd_fetch_override: None,
        }
    }

    #[cfg_attr(not(unix), allow(dead_code))]
    pub(crate) fn new_byo(journal_root: &Path, canonical_hostname: &str, generation: u64) -> Self {
        let origin = format!("https://{canonical_hostname}");
        Self {
            journal_root: journal_root.to_path_buf(),
            store: OAuthStore::open(journal_root),
            pairing_limiter: PairingRateLimiter::new(),
            cimd_bulkhead: CimdBulkhead::new(),
            resource_origin: ResourceOrigin::Byo { origin, generation },
            binds_grants: true,
            #[cfg(feature = "full-tests")]
            cimd_fetch_override: None,
        }
    }

    pub(crate) fn is_byo(&self) -> bool {
        matches!(self.resource_origin, ResourceOrigin::Byo { .. })
    }

    pub(crate) fn lookup_client_by_cimd_url(
        &self,
        client_id: &str,
    ) -> Result<Option<RegisteredClient>, OAuthStoreError> {
        self.store
            .lookup_client_by_cimd_url_in_cohort(client_id, self.is_byo())
    }

    pub(crate) fn source_cohort(&self, source: std::net::IpAddr) -> String {
        match &self.resource_origin {
            ResourceOrigin::Byo { origin, .. } => {
                let canonical = format!("{origin}/mcp");
                format!("byo:{canonical}")
            }
            _ => solstone_core_dns::canonicalize_ip(source).to_string(),
        }
    }

    pub(crate) fn published_origin(&self, request: &HttpRequest) -> Result<String, HttpResponse> {
        match &self.resource_origin {
            ResourceOrigin::Fixed(origin) | ResourceOrigin::Byo { origin, .. } => {
                Ok(origin.clone())
            }
            ResourceOrigin::Request => {
                let host = request
                    .header("host")
                    .map_err(|_| HttpResponse::text(403, "Forbidden", "host_not_allowed"))?
                    .ok_or_else(|| HttpResponse::text(403, "Forbidden", "host_not_allowed"))?;
                Ok(format!("https://{host}"))
            }
        }
    }

    #[cfg(test)]
    pub(crate) fn fixed_resource_origin(&self) -> &str {
        match &self.resource_origin {
            ResourceOrigin::Fixed(origin) | ResourceOrigin::Byo { origin, .. } => origin.as_str(),
            ResourceOrigin::Request => panic!("not a fixed resource origin"),
        }
    }

    #[cfg(all(test, feature = "full-tests"))]
    pub(crate) fn with_cimd_test_target(
        mut self,
        target: SocketAddr,
        tls_config: Arc<rustls::ClientConfig>,
    ) -> Self {
        self.cimd_fetch_override = Some((target, tls_config));
        self
    }
}

#[cfg(feature = "full-tests")]
pub(crate) struct LoopbackCimdIo {
    target: SocketAddr,
    tls_connector: TlsConnector,
    server_name: ServerName<'static>,
}

#[cfg(feature = "full-tests")]
impl LoopbackCimdIo {
    pub(crate) fn new(target: SocketAddr, tls_config: Arc<rustls::ClientConfig>) -> Self {
        Self {
            target,
            tls_connector: TlsConnector::from(tls_config),
            server_name: ServerName::try_from("cimd.test".to_owned())
                .expect("CIMD fixture server name"),
        }
    }
}

#[cfg(feature = "full-tests")]
impl cimd::CimdAttemptIo for LoopbackCimdIo {
    type Socket = tokio::net::TcpStream;
    type Connection = tokio_rustls::client::TlsStream<tokio::net::TcpStream>;

    async fn resolve(&mut self, _host: &str, _port: u16) -> io::Result<Vec<SocketAddr>> {
        Ok(vec![SocketAddr::from((
            std::net::Ipv4Addr::new(8, 8, 8, 8),
            443,
        ))])
    }

    async fn connect(&mut self, _address: SocketAddr) -> io::Result<Self::Socket> {
        tokio::net::TcpStream::connect(self.target).await
    }

    async fn tls(
        &mut self,
        socket: Self::Socket,
        _server_name: &str,
    ) -> io::Result<Self::Connection> {
        self.tls_connector
            .connect(self.server_name.clone(), socket)
            .await
            .map_err(io::Error::other)
    }
}

/// Refuse a request whose `Content-Encoding` is present and not `identity`.
pub(crate) fn reject_non_identity_encoding(request: &HttpRequest) -> Result<(), HttpResponse> {
    match request.header("content-encoding") {
        Ok(None) => Ok(()),
        Ok(Some(value)) if value.trim().eq_ignore_ascii_case("identity") => Ok(()),
        Ok(_) | Err(_) => Err(HttpResponse::error(
            400,
            "Bad Request",
            "request content encoding is unsupported",
        )),
    }
}

/// Parse `application/x-www-form-urlencoded` pairs. `+` decodes as space.
pub(crate) fn parse_urlencoded_pairs(input: &str) -> Option<Vec<(String, String)>> {
    if input.is_empty() {
        return Some(Vec::new());
    }
    let mut pairs = Vec::new();
    for piece in input.split('&') {
        if pairs.len() >= MAX_URLENCODED_PAIRS {
            return None;
        }
        let (key, value) = match piece.split_once('=') {
            Some((key, value)) => (key, value),
            None => (piece, ""),
        };
        let key = urlparse::percent_decode(&key.replace('+', " "))?;
        let value = urlparse::percent_decode(&value.replace('+', " "))?;
        pairs.push((key, value));
    }
    Some(pairs)
}

#[cfg(all(test, not(feature = "full-tests")))]
mod tests {
    use super::parse_urlencoded_pairs;
    use super::urlparse::query_value_encode;

    #[test]
    fn urlencoded_pairs_round_trip_and_form_rules() {
        let encoded = format!("state={}&empty=", query_value_encode("a&b=# %"));
        assert_eq!(
            parse_urlencoded_pairs(&encoded),
            Some(vec![
                ("state".to_owned(), "a&b=# %".to_owned()),
                ("empty".to_owned(), String::new()),
            ])
        );
        assert_eq!(
            parse_urlencoded_pairs("a+b=c+d"),
            Some(vec![("a b".to_owned(), "c d".to_owned())])
        );
        assert_eq!(parse_urlencoded_pairs(""), Some(Vec::new()));
        assert_eq!(
            parse_urlencoded_pairs("flag"),
            Some(vec![("flag".to_owned(), String::new())])
        );
        assert_eq!(parse_urlencoded_pairs("a=%ZZ"), None);
        assert_eq!(parse_urlencoded_pairs("a=%80"), None);
        let overflow = (0..129)
            .map(|index| format!("k{index}=v"))
            .collect::<Vec<_>>()
            .join("&");
        assert_eq!(parse_urlencoded_pairs(&overflow), None);
    }
}

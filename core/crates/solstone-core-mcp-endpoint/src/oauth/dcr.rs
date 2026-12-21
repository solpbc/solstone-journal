// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Dynamic client registration for CIMD and classic public clients.

use std::net::IpAddr;

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use serde::Serialize;
use tokio::sync::watch;

#[cfg(all(test, not(feature = "full-tests")))]
use super::cimd::CimdAttemptIo;
#[cfg(any(test, feature = "full-tests"))]
use super::cimd::fetch_cimd_with_io;
use super::cimd::{CimdDocument, fetch_cimd};
use super::redirect::parse_redirect_uri;
use super::store::{OAuthStoreError, RegisteredClient};
use super::urlparse::validate_cimd_url;
use super::{
    DCR_MAX_BODY_BYTES, MAX_CLIENT_ID_BYTES, MAX_CLIENT_NAME_BYTES, MAX_REDIRECT_URI_BYTES,
    MAX_REDIRECT_URIS_PER_CLIENT, OAuthRuntime, reject_non_identity_encoding,
};
use crate::http1::{HttpRequest, HttpResponse};
use crate::tokens::{RandomSource, SystemRandomSource};

const CLIENT_ID_BYTES: usize = 32;

/// Why a CIMD client could not be resolved or registered.
#[derive(Debug)]
pub(crate) enum CimdRegistrationError {
    Fetch,
    NoAllowlistedRedirect,
    RequestedRedirectNotInDocument,
    InvalidName,
    Randomness,
    Store(OAuthStoreError),
}

/// A CIMD client record plus whether this call inserted it.
pub(crate) struct ResolvedCimdClient {
    pub(crate) client: RegisteredClient,
    pub(crate) created: bool,
}

enum ParsedRegistration {
    Cimd {
        client_id: String,
        requested_redirect_uris: Option<Vec<String>>,
    },
    Classic {
        redirect_uris: Vec<String>,
        client_name: Option<String>,
    },
}

/// Register a CIMD or classic public client.
pub(crate) async fn register(
    request: &HttpRequest,
    source: IpAddr,
    oauth: &OAuthRuntime,
    shutdown: &mut watch::Receiver<bool>,
) -> HttpResponse {
    if let Err(response) = require_pairing_window(oauth) {
        return response;
    }
    match parse_registration(request) {
        Ok(ParsedRegistration::Cimd {
            client_id,
            requested_redirect_uris,
        }) => match resolve_or_register_cimd_client(
            oauth,
            source,
            &client_id,
            requested_redirect_uris,
            shutdown,
        )
        .await
        {
            Ok(resolved) => registration_outcome(resolved),
            Err(error) => map_cimd_error(error),
        },
        Ok(ParsedRegistration::Classic {
            redirect_uris,
            client_name,
        }) => complete_classic(
            oauth,
            source,
            redirect_uris,
            client_name,
            &SystemRandomSource,
        ),
        Err(response) => response,
    }
}

#[cfg(all(test, not(feature = "full-tests")))]
pub(crate) async fn register_with_io<IO: CimdAttemptIo>(
    request: &HttpRequest,
    source: IpAddr,
    oauth: &OAuthRuntime,
    shutdown: &mut watch::Receiver<bool>,
    io: IO,
    random: &dyn RandomSource,
) -> HttpResponse {
    if let Err(response) = require_pairing_window(oauth) {
        return response;
    }
    match parse_registration(request) {
        Ok(ParsedRegistration::Cimd {
            client_id,
            requested_redirect_uris,
        }) => {
            match resolve_or_register_cimd_client_with_io(
                oauth,
                source,
                &client_id,
                requested_redirect_uris,
                shutdown,
                io,
                random,
            )
            .await
            {
                Ok(resolved) => registration_outcome(resolved),
                Err(error) => map_cimd_error(error),
            }
        }
        Ok(ParsedRegistration::Classic {
            redirect_uris,
            client_name,
        }) => complete_classic(oauth, source, redirect_uris, client_name, random),
        Err(response) => response,
    }
}

fn parse_registration(request: &HttpRequest) -> Result<ParsedRegistration, HttpResponse> {
    reject_non_identity_encoding(request).map_err(|_| {
        dcr_error(
            400,
            "Bad Request",
            "invalid_client_metadata",
            "request content encoding is unsupported",
        )
    })?;
    if request.body.len() > DCR_MAX_BODY_BYTES {
        return Err(dcr_error(
            413,
            "Payload Too Large",
            "invalid_client_metadata",
            "registration request exceeds its size limit",
        ));
    }
    let value: serde_json::Value =
        serde_json::from_slice(&request.body).map_err(|_| invalid_metadata())?;
    let object = value.as_object().ok_or_else(invalid_metadata)?;

    if let Some(client_id) = object.get("client_id") {
        let client_id = client_id.as_str().ok_or_else(invalid_metadata)?;
        if client_id.len() > MAX_CLIENT_ID_BYTES {
            return Err(invalid_metadata());
        }
    }
    if let Some(name) = object.get("client_name") {
        let name = name.as_str().ok_or_else(invalid_metadata)?;
        if name.len() > MAX_CLIENT_NAME_BYTES {
            return Err(invalid_metadata());
        }
    }
    if let Some(uris) = object.get("redirect_uris") {
        let uris = uris.as_array().ok_or_else(invalid_metadata)?;
        if uris.len() > MAX_REDIRECT_URIS_PER_CLIENT {
            return Err(invalid_metadata());
        }
        for uri in uris {
            let uri = uri.as_str().ok_or_else(invalid_metadata)?;
            if uri.len() > MAX_REDIRECT_URI_BYTES {
                return Err(invalid_metadata());
            }
        }
    }

    if object.contains_key("client_id") {
        let client_id = object
            .get("client_id")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(invalid_metadata)?;
        validate_cimd_url(client_id).map_err(|_| invalid_metadata())?;
        let requested_redirect_uris = match object.get("redirect_uris") {
            Some(uris) => Some(string_list(uris)?),
            None => None,
        };
        return Ok(ParsedRegistration::Cimd {
            client_id: client_id.to_owned(),
            requested_redirect_uris,
        });
    }

    if let Some(method) = object.get("token_endpoint_auth_method")
        && method.as_str() != Some("none")
    {
        return Err(invalid_metadata());
    }
    if let Some(grants) = object.get("grant_types")
        && !grant_types_allowed(grants)
    {
        return Err(invalid_metadata());
    }
    if let Some(responses) = object.get("response_types")
        && !is_exactly_code(responses)
    {
        return Err(invalid_metadata());
    }
    let redirect_uris = match object.get("redirect_uris") {
        Some(uris) => string_list(uris)?,
        None => return Err(invalid_metadata()),
    };
    if redirect_uris.is_empty() {
        return Err(invalid_metadata());
    }
    let client_name = match object.get("client_name") {
        Some(name) => Some(name.as_str().ok_or_else(invalid_metadata)?.to_owned()),
        None => None,
    };
    Ok(ParsedRegistration::Classic {
        redirect_uris,
        client_name,
    })
}

/// Fetch (if needed) and return the registered CIMD client for `client_id`.
pub(crate) async fn resolve_or_register_cimd_client(
    oauth: &OAuthRuntime,
    source: IpAddr,
    client_id: &str,
    requested_redirect_uris: Option<Vec<String>>,
    shutdown: &mut watch::Receiver<bool>,
) -> Result<ResolvedCimdClient, CimdRegistrationError> {
    if let Some(existing) = oauth
        .lookup_client_by_cimd_url(client_id)
        .map_err(CimdRegistrationError::Store)?
    {
        return Ok(ResolvedCimdClient {
            client: existing,
            created: false,
        });
    }
    #[cfg(feature = "full-tests")]
    if let Some((target, config)) = &oauth.cimd_fetch_override {
        let io = super::LoopbackCimdIo::new(*target, std::sync::Arc::clone(config));
        return match fetch_cimd_with_io(client_id, source, &oauth.cimd_bulkhead, shutdown, io).await
        {
            Ok(document) => complete_cimd_document(
                oauth,
                source,
                client_id,
                requested_redirect_uris,
                document,
                &SystemRandomSource,
            ),
            Err(_) => Err(CimdRegistrationError::Fetch),
        };
    }
    match fetch_cimd(client_id, source, &oauth.cimd_bulkhead, shutdown).await {
        Ok(document) => complete_cimd_document(
            oauth,
            source,
            client_id,
            requested_redirect_uris,
            document,
            &SystemRandomSource,
        ),
        Err(_) => Err(CimdRegistrationError::Fetch),
    }
}

#[cfg(all(test, not(feature = "full-tests")))]
pub(crate) async fn resolve_or_register_cimd_client_with_io<IO: CimdAttemptIo>(
    oauth: &OAuthRuntime,
    source: IpAddr,
    client_id: &str,
    requested_redirect_uris: Option<Vec<String>>,
    shutdown: &mut watch::Receiver<bool>,
    io: IO,
    random: &dyn RandomSource,
) -> Result<ResolvedCimdClient, CimdRegistrationError> {
    if let Some(existing) = oauth
        .lookup_client_by_cimd_url(client_id)
        .map_err(CimdRegistrationError::Store)?
    {
        return Ok(ResolvedCimdClient {
            client: existing,
            created: false,
        });
    }
    match fetch_cimd_with_io(client_id, source, &oauth.cimd_bulkhead, shutdown, io).await {
        Ok(document) => complete_cimd_document(
            oauth,
            source,
            client_id,
            requested_redirect_uris,
            document,
            random,
        ),
        Err(_) => Err(CimdRegistrationError::Fetch),
    }
}

fn complete_cimd_document(
    oauth: &OAuthRuntime,
    source: IpAddr,
    client_id: &str,
    requested_redirect_uris: Option<Vec<String>>,
    document: CimdDocument,
    random: &dyn RandomSource,
) -> Result<ResolvedCimdClient, CimdRegistrationError> {
    let selected = match requested_redirect_uris {
        Some(requested) => {
            if requested
                .iter()
                .any(|uri| !document.redirect_uris.iter().any(|listed| listed == uri))
            {
                return Err(CimdRegistrationError::RequestedRedirectNotInDocument);
            }
            requested
        }
        None => document.redirect_uris,
    };
    let redirect_uris = filter_redirect_uris(selected)?;
    let client_name = match document.client_name {
        Some(name) if name.len() > MAX_CLIENT_NAME_BYTES => {
            return Err(CimdRegistrationError::InvalidName);
        }
        other => other,
    };
    let existing = oauth
        .lookup_client_by_cimd_url(client_id)
        .map_err(CimdRegistrationError::Store)?;
    if let Some(existing) = existing {
        return Ok(ResolvedCimdClient {
            client: existing,
            created: false,
        });
    }
    match oauth.store.register_client_with_random(
        client_id,
        redirect_uris,
        client_name,
        &oauth.source_cohort(source),
        random,
    ) {
        Ok(created) => Ok(ResolvedCimdClient {
            client: created,
            created: true,
        }),
        Err(OAuthStoreError::Randomness) => Err(CimdRegistrationError::Randomness),
        Err(error) => Err(CimdRegistrationError::Store(error)),
    }
}

fn registration_outcome(resolved: ResolvedCimdClient) -> HttpResponse {
    if resolved.created {
        registration_response(201, "Created", &resolved.client)
    } else {
        registration_response(200, "OK", &resolved.client)
    }
}

fn map_cimd_error(error: CimdRegistrationError) -> HttpResponse {
    match error {
        CimdRegistrationError::Fetch => cimd_unavailable(),
        CimdRegistrationError::NoAllowlistedRedirect
        | CimdRegistrationError::RequestedRedirectNotInDocument
        | CimdRegistrationError::InvalidName => invalid_metadata(),
        CimdRegistrationError::Randomness => registration_unavailable(),
        CimdRegistrationError::Store(error) => store_error(error),
    }
}

fn complete_classic(
    oauth: &OAuthRuntime,
    source: IpAddr,
    redirect_uris: Vec<String>,
    client_name: Option<String>,
    random: &dyn RandomSource,
) -> HttpResponse {
    let redirect_uris = match filter_redirect_uris(redirect_uris) {
        Ok(uris) => uris,
        Err(_) => return invalid_metadata(),
    };
    let client_id = match mint_client_id(random) {
        Ok(client_id) => client_id,
        Err(response) => return response,
    };
    match oauth.store.register_client_with_random(
        &client_id,
        redirect_uris,
        client_name,
        &oauth.source_cohort(source),
        random,
    ) {
        Ok(created) => registration_response(201, "Created", &created),
        Err(error) => store_error(error),
    }
}

fn filter_redirect_uris(uris: Vec<String>) -> Result<Vec<String>, CimdRegistrationError> {
    let filtered: Vec<String> = uris
        .into_iter()
        .filter(|uri| parse_redirect_uri(uri).is_ok())
        .collect();
    if filtered.is_empty() || filtered.len() > MAX_REDIRECT_URIS_PER_CLIENT {
        return Err(CimdRegistrationError::NoAllowlistedRedirect);
    }
    Ok(filtered)
}

fn mint_client_id(random: &dyn RandomSource) -> Result<String, HttpResponse> {
    let mut bytes = [0_u8; CLIENT_ID_BYTES];
    let written = random
        .fill(&mut bytes)
        .map_err(|_| registration_unavailable())?;
    if written != bytes.len() {
        return Err(registration_unavailable());
    }
    Ok(format!("oauth:dcr:{}", URL_SAFE_NO_PAD.encode(bytes)))
}

fn string_list(value: &serde_json::Value) -> Result<Vec<String>, HttpResponse> {
    let items = value.as_array().ok_or_else(invalid_metadata)?;
    let mut uris = Vec::with_capacity(items.len());
    for item in items {
        uris.push(item.as_str().ok_or_else(invalid_metadata)?.to_owned());
    }
    Ok(uris)
}

fn grant_types_allowed(value: &serde_json::Value) -> bool {
    let Some(items) = value.as_array() else {
        return false;
    };
    let mut has_code = false;
    for item in items {
        match item.as_str() {
            Some("authorization_code") => has_code = true,
            Some("refresh_token") => {}
            _ => return false,
        }
    }
    has_code
}

fn is_exactly_code(value: &serde_json::Value) -> bool {
    matches!(
        value.as_array(),
        Some(items) if items.len() == 1 && items[0].as_str() == Some("code")
    )
}

fn registration_response(
    status: u16,
    reason: &'static str,
    client: &RegisteredClient,
) -> HttpResponse {
    let body = RegistrationBody {
        client_id: &client.client_id,
        redirect_uris: &client.redirect_uris,
        client_name: client.client_name.as_deref(),
        token_endpoint_auth_method: "none",
        grant_types: ["authorization_code", "refresh_token"],
        response_types: ["code"],
        client_id_issued_at: client.created_at.as_second(),
    };
    HttpResponse::json(
        status,
        reason,
        serde_json::to_vec(&body).expect("registration JSON serializes"),
    )
}

#[derive(Serialize)]
struct RegistrationBody<'a> {
    client_id: &'a str,
    redirect_uris: &'a [String],
    #[serde(skip_serializing_if = "Option::is_none")]
    client_name: Option<&'a str>,
    token_endpoint_auth_method: &'static str,
    grant_types: [&'static str; 2],
    response_types: [&'static str; 1],
    client_id_issued_at: i64,
}

fn dcr_error(
    status: u16,
    reason: &'static str,
    error: &'static str,
    description: &'static str,
) -> HttpResponse {
    HttpResponse::json(
        status,
        reason,
        serde_json::to_vec(&serde_json::json!({
            "error": error,
            "error_description": description,
        }))
        .expect("registration error JSON serializes"),
    )
    .with_header("Cache-Control", "no-store".to_owned())
    .with_header("Pragma", "no-cache".to_owned())
}

/// Registration answers only while the owner has a pairing code open for
/// this door. Outside that window the body is not parsed, no client metadata is
/// fetched and nothing is stored.
fn require_pairing_window(oauth: &OAuthRuntime) -> Result<(), HttpResponse> {
    match oauth.store.pairing_window_open(&oauth.binding()) {
        Ok(true) => Ok(()),
        Ok(false) => Err(dcr_error(
            403,
            "Forbidden",
            "access_denied",
            "no pairing code is open; make one in your journal's agents view, then connect again",
        )),
        Err(_) => Err(registration_unavailable()),
    }
}

fn invalid_metadata() -> HttpResponse {
    dcr_error(
        400,
        "Bad Request",
        "invalid_client_metadata",
        "registration metadata is invalid",
    )
}

fn cimd_unavailable() -> HttpResponse {
    dcr_error(
        400,
        "Bad Request",
        "invalid_client_metadata",
        "client metadata could not be retrieved",
    )
}

fn registration_unavailable() -> HttpResponse {
    dcr_error(
        503,
        "Service Unavailable",
        "temporarily_unavailable",
        "OAuth registration is unavailable",
    )
}

fn store_error(error: OAuthStoreError) -> HttpResponse {
    match error {
        OAuthStoreError::Quota => dcr_error(
            429,
            "Too Many Requests",
            "temporarily_unavailable",
            "OAuth registration is unavailable",
        ),
        _ => registration_unavailable(),
    }
}

#[cfg(all(test, not(feature = "full-tests")))]
mod tests {
    use std::io;
    use std::net::{IpAddr, Ipv4Addr, SocketAddr};
    use std::path::Path;
    use std::pin::Pin;
    use std::task::{Context, Poll};

    use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
    use sha2::{Digest, Sha256};
    use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
    use tokio::sync::watch;

    use super::register_with_io;
    use crate::http1::{HttpMethod, HttpRequest, HttpResponse};
    use crate::oauth::cimd::CimdAttemptIo;
    use crate::oauth::store::OAuthStore;
    use crate::oauth::{
        DCR_MAX_BODY_BYTES, MAX_CLIENT_ID_BYTES, MAX_CLIENT_NAME_BYTES, MAX_REDIRECT_URI_BYTES,
        MAX_REDIRECT_URIS_PER_CLIENT, OAuthRuntime,
    };
    use crate::tokens::{RandomSource, RandomSourceError, SystemRandomSource, TokenStore};

    const CIMD_URL: &str = "https://client.example/cimd.json";
    const SOURCE: IpAddr = IpAddr::V4(Ipv4Addr::new(198, 51, 100, 10));
    const ORIGIN: &str = "https://mcp.test";

    fn journal_root() -> tempfile::TempDir {
        tempfile::Builder::new()
            .prefix("solstone-mcp-dcr-")
            .tempdir_in(crate::test_scratch())
            .unwrap()
    }

    /// A solstone.me runtime whose owner has a pairing code open, the only
    /// time registration and authorization answer at all.
    fn runtime(journal: &tempfile::TempDir) -> OAuthRuntime {
        let oauth = closed_runtime(journal);
        oauth
            .store
            .generate_pairing_code_with_door("relay")
            .unwrap();
        oauth
    }

    /// A solstone.me runtime with no pairing code open.
    fn closed_runtime(journal: &tempfile::TempDir) -> OAuthRuntime {
        OAuthRuntime::new(journal.path(), ORIGIN.to_owned())
    }

    fn json_request(body: &str) -> HttpRequest {
        HttpRequest::from_test_parts(HttpMethod::Post, Vec::new(), body.as_bytes().to_vec())
    }

    fn request_with_headers(headers: Vec<(String, String)>, body: Vec<u8>) -> HttpRequest {
        HttpRequest::from_test_parts(HttpMethod::Post, headers, body)
    }

    fn public_addr() -> SocketAddr {
        SocketAddr::from((Ipv4Addr::new(8, 8, 8, 8), 443))
    }

    fn cimd_body(url: &str, redirects: &[&str], name: Option<&str>) -> String {
        let redirects = redirects
            .iter()
            .map(|uri| format!("\"{uri}\""))
            .collect::<Vec<_>>()
            .join(",");
        match name {
            Some(name) => format!(
                r#"{{"client_id":"{url}","redirect_uris":[{redirects}],"client_name":"{name}"}}"#
            ),
            None => format!(r#"{{"client_id":"{url}","redirect_uris":[{redirects}]}}"#),
        }
    }

    fn http_document(body: &str) -> Vec<u8> {
        format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        )
        .into_bytes()
    }

    struct FakeConnection {
        data: Vec<u8>,
        offset: usize,
    }

    impl AsyncRead for FakeConnection {
        fn poll_read(
            mut self: Pin<&mut Self>,
            _context: &mut Context<'_>,
            buf: &mut ReadBuf<'_>,
        ) -> Poll<io::Result<()>> {
            if self.offset >= self.data.len() {
                return Poll::Ready(Ok(()));
            }
            let remaining = self.data.len() - self.offset;
            let take = remaining.min(buf.remaining());
            buf.put_slice(&self.data[self.offset..self.offset + take]);
            self.offset += take;
            Poll::Ready(Ok(()))
        }
    }

    impl AsyncWrite for FakeConnection {
        fn poll_write(
            self: Pin<&mut Self>,
            _context: &mut Context<'_>,
            buf: &[u8],
        ) -> Poll<io::Result<usize>> {
            Poll::Ready(Ok(buf.len()))
        }

        fn poll_flush(self: Pin<&mut Self>, _context: &mut Context<'_>) -> Poll<io::Result<()>> {
            Poll::Ready(Ok(()))
        }

        fn poll_shutdown(self: Pin<&mut Self>, _context: &mut Context<'_>) -> Poll<io::Result<()>> {
            Poll::Ready(Ok(()))
        }
    }

    struct FakeIo {
        addresses: Vec<SocketAddr>,
        response: Vec<u8>,
        fail_tls: bool,
    }

    impl FakeIo {
        fn document(redirects: &[&str], name: Option<&str>) -> Self {
            Self {
                addresses: vec![public_addr()],
                response: http_document(&cimd_body(CIMD_URL, redirects, name)),
                fail_tls: false,
            }
        }

        fn fail() -> Self {
            Self {
                addresses: vec![public_addr()],
                response: Vec::new(),
                fail_tls: true,
            }
        }
    }

    impl CimdAttemptIo for FakeIo {
        type Socket = ();
        type Connection = FakeConnection;

        async fn resolve(&mut self, _host: &str, _port: u16) -> io::Result<Vec<SocketAddr>> {
            Ok(self.addresses.clone())
        }

        async fn connect(&mut self, _address: SocketAddr) -> io::Result<Self::Socket> {
            Ok(())
        }

        async fn tls(
            &mut self,
            _socket: Self::Socket,
            _server_name: &str,
        ) -> io::Result<Self::Connection> {
            if self.fail_tls {
                return Err(io::Error::other("CIMD TLS failed"));
            }
            Ok(FakeConnection {
                data: self.response.clone(),
                offset: 0,
            })
        }
    }

    struct UnusedIo;

    impl CimdAttemptIo for UnusedIo {
        type Socket = ();
        type Connection = FakeConnection;

        async fn resolve(&mut self, _host: &str, _port: u16) -> io::Result<Vec<SocketAddr>> {
            Err(io::Error::other("classic DCR must not fetch CIMD"))
        }

        async fn connect(&mut self, _address: SocketAddr) -> io::Result<Self::Socket> {
            Err(io::Error::other("classic DCR must not fetch CIMD"))
        }

        async fn tls(
            &mut self,
            _socket: Self::Socket,
            _server_name: &str,
        ) -> io::Result<Self::Connection> {
            Err(io::Error::other("classic DCR must not fetch CIMD"))
        }
    }

    struct ShortRandom;

    impl RandomSource for ShortRandom {
        fn fill(&self, bytes: &mut [u8]) -> Result<usize, RandomSourceError> {
            let count = bytes.len().saturating_sub(1);
            bytes[..count].fill(0x5a);
            Ok(count)
        }
    }

    async fn register_json(oauth: &OAuthRuntime, io: FakeIo, body: &str) -> HttpResponse {
        let (_tx, mut shutdown) = watch::channel(false);
        register_with_io(
            &json_request(body),
            SOURCE,
            oauth,
            &mut shutdown,
            io,
            &SystemRandomSource,
        )
        .await
    }

    async fn register_classic(oauth: &OAuthRuntime, body: &str) -> HttpResponse {
        let (_tx, mut shutdown) = watch::channel(false);
        register_with_io(
            &json_request(body),
            SOURCE,
            oauth,
            &mut shutdown,
            UnusedIo,
            &SystemRandomSource,
        )
        .await
    }

    fn json_value(response: &HttpResponse) -> serde_json::Value {
        serde_json::from_slice(&response.body).expect("registration body is JSON")
    }

    fn oauth_path(journal: &Path) -> std::path::PathBuf {
        journal.join("mcp-endpoint/oauth.json")
    }

    /// Nothing was registered or started. The open pairing code is the only
    /// thing in the ledger.
    fn assert_no_client_stored(journal: &Path) {
        let value: serde_json::Value =
            serde_json::from_slice(&std::fs::read(oauth_path(journal)).unwrap()).unwrap();
        assert_eq!(value["clients"], serde_json::json!([]));
        assert_eq!(value["pending"], serde_json::json!([]));
    }

    fn pkce_challenge() -> String {
        URL_SAFE_NO_PAD.encode(Sha256::digest(b"pkce-verifier"))
    }

    fn redeem(store: &OAuthStore, client_record_id: &str, client_id: &str) -> String {
        let binding = crate::oauth::RuntimeBinding::Unbound {
            canonical: "https://mcp.test/mcp".to_owned(),
        };
        let pairing = store.generate_pairing_code_with_door("relay").unwrap();
        let transaction = store
            .create_transaction(
                client_record_id,
                "http://127.0.0.1/callback",
                "https://mcp.test/mcp",
                ORIGIN,
                &pkce_challenge(),
                "S256",
                Some("state-1"),
                "192.0.2.1",
            )
            .unwrap();
        let issued = store
            .complete_pairing(&transaction, &pairing.code, &binding)
            .unwrap();
        store
            .redeem_authorization_code(
                &issued.code,
                client_id,
                "http://127.0.0.1/callback",
                "https://mcp.test/mcp",
                "pkce-verifier",
                &binding,
            )
            .unwrap()
            .access_token
    }

    #[tokio::test(start_paused = true)]
    async fn cimd_registration_uses_the_document_url() {
        let journal = journal_root();
        let oauth = runtime(&journal);
        let body = format!(r#"{{"client_id":"{CIMD_URL}"}}"#);
        let response = register_json(
            &oauth,
            FakeIo::document(&["http://127.0.0.1/callback"], Some("fixture")),
            &body,
        )
        .await;
        assert_eq!(response.status, 201);
        let json = json_value(&response);
        assert_eq!(json["client_id"], CIMD_URL);
        assert_eq!(
            json["redirect_uris"],
            serde_json::json!(["http://127.0.0.1/callback"])
        );
        assert_eq!(json["client_name"], "fixture");
        assert_eq!(json["token_endpoint_auth_method"], "none");
        let stored = oauth
            .store
            .lookup_client_by_cimd_url(CIMD_URL)
            .unwrap()
            .expect("CIMD client persisted");
        assert_eq!(stored.client_id, CIMD_URL);
    }

    #[tokio::test(start_paused = true)]
    async fn repeating_the_same_cimd_url_returns_the_existing_record() {
        let journal = journal_root();
        let oauth = runtime(&journal);
        let body = format!(r#"{{"client_id":"{CIMD_URL}"}}"#);
        let first = register_json(
            &oauth,
            FakeIo::document(&["http://127.0.0.1/callback"], Some("fixture")),
            &body,
        )
        .await;
        let (_tx, mut shutdown) = watch::channel(false);
        let second = register_with_io(
            &json_request(&body),
            SOURCE,
            &oauth,
            &mut shutdown,
            UnusedIo,
            &SystemRandomSource,
        )
        .await;
        assert_eq!(first.status, 201);
        assert_eq!(second.status, 200);
        assert_eq!(
            json_value(&first)["client_id"],
            json_value(&second)["client_id"]
        );
        assert_eq!(
            json_value(&first)["client_id_issued_at"],
            json_value(&second)["client_id_issued_at"]
        );
    }

    #[tokio::test(start_paused = true)]
    async fn cimd_fetch_failure_does_not_persist_a_client() {
        let journal = journal_root();
        let oauth = runtime(&journal);
        let body = format!(r#"{{"client_id":"{CIMD_URL}"}}"#);
        let response = register_json(&oauth, FakeIo::fail(), &body).await;
        assert_eq!(response.status, 400);
        assert!(
            oauth
                .store
                .lookup_client_by_cimd_url(CIMD_URL)
                .unwrap()
                .is_none()
        );
        assert_no_client_stored(journal.path());
    }

    #[tokio::test(start_paused = true)]
    async fn requested_redirect_outside_the_document_is_refused() {
        let journal = journal_root();
        let oauth = runtime(&journal);
        let body =
            format!(r#"{{"client_id":"{CIMD_URL}","redirect_uris":["http://127.0.0.1/other"]}}"#);
        let response = register_json(
            &oauth,
            FakeIo::document(&["http://127.0.0.1/callback"], None),
            &body,
        )
        .await;
        assert_eq!(response.status, 400);
        assert!(
            oauth
                .store
                .lookup_client_by_cimd_url(CIMD_URL)
                .unwrap()
                .is_none()
        );
    }

    #[tokio::test(start_paused = true)]
    async fn non_allowlisted_redirects_are_dropped_when_one_survives() {
        let journal = journal_root();
        let oauth = runtime(&journal);
        let body = format!(r#"{{"client_id":"{CIMD_URL}"}}"#);
        let response = register_json(
            &oauth,
            FakeIo::document(
                &["http://127.0.0.1/callback", "https://evil.example/cb"],
                None,
            ),
            &body,
        )
        .await;
        assert_eq!(response.status, 201);
        assert_eq!(
            json_value(&response)["redirect_uris"],
            serde_json::json!(["http://127.0.0.1/callback"])
        );
    }

    #[tokio::test(start_paused = true)]
    async fn all_non_allowlisted_redirects_are_refused() {
        let journal = journal_root();
        let oauth = runtime(&journal);
        let body = format!(r#"{{"client_id":"{CIMD_URL}"}}"#);
        let response = register_json(
            &oauth,
            FakeIo::document(&["https://evil.example/cb"], None),
            &body,
        )
        .await;
        assert_eq!(response.status, 400);
        assert!(
            oauth
                .store
                .lookup_client_by_cimd_url(CIMD_URL)
                .unwrap()
                .is_none()
        );
    }

    #[tokio::test(start_paused = true)]
    async fn classic_registration_mints_a_fresh_prefixed_id_each_call() {
        let journal = journal_root();
        let oauth = runtime(&journal);
        let body = r#"{"redirect_uris":["http://127.0.0.1/callback"]}"#;
        let first = register_classic(&oauth, body).await;
        let second = register_classic(&oauth, body).await;
        assert_eq!(first.status, 201);
        assert_eq!(second.status, 201);
        let first_id = json_value(&first)["client_id"].as_str().unwrap().to_owned();
        let second_id = json_value(&second)["client_id"]
            .as_str()
            .unwrap()
            .to_owned();
        assert!(first_id.starts_with("oauth:dcr:"));
        assert!(second_id.starts_with("oauth:dcr:"));
        assert_ne!(first_id, second_id);
    }

    #[tokio::test(start_paused = true)]
    async fn registration_with_no_code_open_stores_and_fetches_nothing() {
        let journal = journal_root();
        let oauth = closed_runtime(&journal);
        let classic =
            register_classic(&oauth, r#"{"redirect_uris":["http://127.0.0.1/callback"]}"#).await;
        assert_eq!(classic.status, 403);
        // UnusedIo refuses any fetch, which would answer 400; the closed door answers first.
        let (_tx, mut shutdown) = watch::channel(false);
        let cimd = register_with_io(
            &json_request(&format!(r#"{{"client_id":"{CIMD_URL}"}}"#)),
            SOURCE,
            &oauth,
            &mut shutdown,
            UnusedIo,
            &SystemRandomSource,
        )
        .await;
        assert_eq!(cimd.status, 403);
        assert!(
            !oauth_path(journal.path()).exists(),
            "a closed door stores nothing"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn classic_registration_requires_redirect_uris() {
        let journal = journal_root();
        let oauth = runtime(&journal);
        let response = register_classic(&oauth, "{}").await;
        assert_eq!(response.status, 400);
        assert_no_client_stored(journal.path());
    }

    #[tokio::test(start_paused = true)]
    async fn classic_registration_rejects_a_confidential_auth_method() {
        let journal = journal_root();
        let oauth = runtime(&journal);
        let response = register_classic(
            &oauth,
            r#"{"redirect_uris":["http://127.0.0.1/callback"],"token_endpoint_auth_method":"client_secret_basic"}"#,
        )
        .await;
        assert_eq!(response.status, 400);
        assert_no_client_stored(journal.path());
    }

    #[tokio::test(start_paused = true)]
    async fn classic_registration_rejects_a_disallowed_grant_type() {
        let journal = journal_root();
        let oauth = runtime(&journal);
        let response = register_classic(
            &oauth,
            r#"{"redirect_uris":["http://127.0.0.1/callback"],"grant_types":["authorization_code","password"]}"#,
        )
        .await;
        assert_eq!(response.status, 400);
        assert_no_client_stored(journal.path());
    }

    #[tokio::test(start_paused = true)]
    async fn classic_registration_rejects_more_than_sixteen_redirects() {
        let journal = journal_root();
        let oauth = runtime(&journal);
        let uris = (0..=MAX_REDIRECT_URIS_PER_CLIENT)
            .map(|index| format!("\"http://127.0.0.1/cb{index}\""))
            .collect::<Vec<_>>()
            .join(",");
        let body = format!(r#"{{"redirect_uris":[{uris}]}}"#);
        let response = register_classic(&oauth, &body).await;
        assert_eq!(response.status, 400);
        assert_no_client_stored(journal.path());
    }

    #[tokio::test(start_paused = true)]
    async fn short_read_randomness_persists_nothing() {
        let journal = journal_root();
        let oauth = runtime(&journal);
        let (_tx, mut shutdown) = watch::channel(false);
        let response = register_with_io(
            &json_request(r#"{"redirect_uris":["http://127.0.0.1/callback"]}"#),
            SOURCE,
            &oauth,
            &mut shutdown,
            UnusedIo,
            &ShortRandom,
        )
        .await;
        assert_eq!(response.status, 503);
        assert_no_client_stored(journal.path());
    }

    #[tokio::test(start_paused = true)]
    async fn oversize_body_is_refused_before_parsing() {
        let journal = journal_root();
        let oauth = runtime(&journal);
        let mut body = br#"{"redirect_uris":["http://127.0.0.1/callback"],"pad":""#.to_vec();
        body.resize(DCR_MAX_BODY_BYTES + 1, b'x');
        let (_tx, mut shutdown) = watch::channel(false);
        let response = register_with_io(
            &request_with_headers(Vec::new(), body),
            SOURCE,
            &oauth,
            &mut shutdown,
            UnusedIo,
            &SystemRandomSource,
        )
        .await;
        assert_eq!(response.status, 413);
        assert_no_client_stored(journal.path());
    }

    #[tokio::test(start_paused = true)]
    async fn non_identity_encoding_is_refused_before_the_body() {
        let journal = journal_root();
        let oauth = runtime(&journal);
        let (_tx, mut shutdown) = watch::channel(false);
        let response = register_with_io(
            &request_with_headers(
                vec![("Content-Encoding".to_owned(), "gzip".to_owned())],
                br#"{"redirect_uris":["http://127.0.0.1/callback"]}"#.to_vec(),
            ),
            SOURCE,
            &oauth,
            &mut shutdown,
            UnusedIo,
            &SystemRandomSource,
        )
        .await;
        assert_eq!(response.status, 400);
        assert_no_client_stored(journal.path());
    }

    #[tokio::test(start_paused = true)]
    async fn oversize_fields_are_refused() {
        let journal = journal_root();
        let oauth = runtime(&journal);
        let oversize_id = format!(
            "https://client.example/{}/cimd.json",
            "a".repeat(MAX_CLIENT_ID_BYTES)
        );
        let oversize_uri = format!("http://127.0.0.1/{}", "a".repeat(MAX_REDIRECT_URI_BYTES));
        let oversize_name = "n".repeat(MAX_CLIENT_NAME_BYTES + 1);
        for body in [
            format!(r#"{{"client_id":"{oversize_id}"}}"#),
            format!(r#"{{"redirect_uris":["{oversize_uri}"]}}"#),
            format!(
                r#"{{"redirect_uris":["http://127.0.0.1/callback"],"client_name":"{oversize_name}"}}"#
            ),
        ] {
            let response = register_classic(&oauth, &body).await;
            assert_eq!(response.status, 400, "{body}");
            assert_no_client_stored(journal.path());
        }
    }

    #[tokio::test(start_paused = true)]
    async fn registered_identities_are_disjoint_from_static_labels() {
        let journal = journal_root();
        let oauth = runtime(&journal);
        let cimd = register_json(
            &oauth,
            FakeIo::document(&["http://127.0.0.1/callback"], Some("fixture")),
            &format!(r#"{{"client_id":"{CIMD_URL}"}}"#),
        )
        .await;
        let classic =
            register_classic(&oauth, r#"{"redirect_uris":["http://127.0.0.1/callback"]}"#).await;
        let cimd_id = json_value(&cimd)["client_id"].as_str().unwrap().to_owned();
        let classic_id = json_value(&classic)["client_id"]
            .as_str()
            .unwrap()
            .to_owned();
        let cimd_record = oauth
            .store
            .lookup_client_by_cimd_url(&cimd_id)
            .unwrap()
            .unwrap();
        let classic_record = oauth
            .store
            .lookup_client_by_cimd_url(&classic_id)
            .unwrap()
            .unwrap();
        let cimd_token = redeem(&oauth.store, &cimd_record.id, &cimd_id);
        let classic_token = redeem(&oauth.store, &classic_record.id, &classic_id);
        let cimd_verified = oauth
            .store
            .verify_access_token(&cimd_token, &oauth.binding())
            .unwrap();
        let classic_verified = oauth
            .store
            .verify_access_token(&classic_token, &oauth.binding())
            .unwrap();
        assert_eq!(cimd_verified.agent_identity, CIMD_URL);
        assert_eq!(classic_verified.agent_identity, classic_id);
        assert!(classic_verified.agent_identity.starts_with("oauth:dcr:"));
        assert!(
            !classic_verified
                .agent_identity
                .starts_with("oauth:dcr:oauth:dcr:")
        );
        assert!(cimd_verified.agent_identity.contains(':'));
        assert!(classic_verified.agent_identity.contains(':'));
        let tokens = TokenStore::open(journal.path());
        assert!(tokens.create(&cimd_verified.agent_identity).is_err());
        assert!(tokens.create(&classic_verified.agent_identity).is_err());
    }

    #[test]
    fn parse_rejects_a_malformed_present_client_id() {
        let request = json_request(r#"{"client_id":"http://client.example/cimd.json"}"#);
        assert!(matches!(
            super::parse_registration(&request),
            Err(response) if response.status == 400
        ));
    }

    #[test]
    fn gemini_classic_metadata_retains_public_auth_and_exact_callback() {
        let callback = "https://oauth-redirect.googleusercontent.com/r/user_bound_custom-mcp-100000000000000000001-test_solstone_me";
        let request = json_request(&format!(
            r#"{{"redirect_uris":["{callback}"],"token_endpoint_auth_method":"none","grant_types":["authorization_code","refresh_token"],"response_types":["code"]}}"#
        ));
        let Ok(super::ParsedRegistration::Classic { redirect_uris, .. }) =
            super::parse_registration(&request)
        else {
            panic!("expected classic registration");
        };
        assert_eq!(
            super::filter_redirect_uris(redirect_uris).unwrap(),
            [callback]
        );
        for method in ["client_secret_basic", "client_secret_post"] {
            let request = json_request(&format!(
                r#"{{"redirect_uris":["{callback}"],"token_endpoint_auth_method":"{method}"}}"#
            ));
            assert!(matches!(
                super::parse_registration(&request),
                Err(response) if response.status == 400
            ));
        }
    }

    fn response_header<'a>(response: &'a HttpResponse, name: &str) -> Option<&'a str> {
        response
            .extra_headers
            .iter()
            .find(|(candidate, _)| candidate.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }

    fn assert_rfc7591_error(response: &HttpResponse, expected_status: u16, expected_error: &str) {
        assert_eq!(response.status, expected_status);
        assert_eq!(response.content_type, Some("application/json"));
        assert_eq!(response_header(response, "Cache-Control"), Some("no-store"));
        assert_eq!(response_header(response, "Pragma"), Some("no-cache"));
        let body: serde_json::Value =
            serde_json::from_slice(&response.body).expect("RFC 7591 error body must be JSON");
        assert_eq!(body["error"], expected_error);
        assert!(
            body["error_description"]
                .as_str()
                .is_some_and(|desc| !desc.is_empty()),
            "expected non-empty error_description in {body}"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn registration_errors_are_rfc7591_json_and_closed_window_takes_precedence() {
        let journal = journal_root();
        let closed = closed_runtime(&journal);
        let (_tx, mut shutdown) = watch::channel(false);

        // Closed pairing window takes precedence over malformed JSON, non-identity encoding,
        // oversized body, and CIMD fetch, returning 403 access_denied JSON without writing oauth.json.
        let malformed_closed = register_classic(&closed, "not-json").await;
        assert_rfc7591_error(&malformed_closed, 403, "access_denied");

        let gzip_closed = register_with_io(
            &request_with_headers(
                vec![("Content-Encoding".to_owned(), "gzip".to_owned())],
                b"{}".to_vec(),
            ),
            SOURCE,
            &closed,
            &mut shutdown,
            UnusedIo,
            &SystemRandomSource,
        )
        .await;
        assert_rfc7591_error(&gzip_closed, 403, "access_denied");

        let mut oversize = br#"{"redirect_uris":["http://127.0.0.1/callback"],"pad":""#.to_vec();
        oversize.resize(DCR_MAX_BODY_BYTES + 1, b'x');
        let oversize_closed = register_with_io(
            &request_with_headers(Vec::new(), oversize.clone()),
            SOURCE,
            &closed,
            &mut shutdown,
            UnusedIo,
            &SystemRandomSource,
        )
        .await;
        assert_rfc7591_error(&oversize_closed, 403, "access_denied");

        let cimd_closed = register_with_io(
            &json_request(&format!(r#"{{"client_id":"{CIMD_URL}"}}"#)),
            SOURCE,
            &closed,
            &mut shutdown,
            UnusedIo,
            &SystemRandomSource,
        )
        .await;
        assert_rfc7591_error(&cimd_closed, 403, "access_denied");
        assert!(!oauth_path(journal.path()).exists());

        // Wrong door pairing code also answers 403 access_denied JSON.
        closed
            .store
            .generate_pairing_code_with_door("local")
            .unwrap();
        let wrong_door = register_classic(
            &closed,
            r#"{"redirect_uris":["http://127.0.0.1/callback"]}"#,
        )
        .await;
        assert_rfc7591_error(&wrong_door, 403, "access_denied");

        // Open pairing window: verify 400, 413, 503, and 429 JSON errors.
        let open = runtime(&journal);
        let bad_metadata = register_classic(&open, "{}").await;
        assert_rfc7591_error(&bad_metadata, 400, "invalid_client_metadata");

        let bad_redirect = register_classic(
            &open,
            r#"{"redirect_uris":["https://evil.example/oauth/callback"]}"#,
        )
        .await;
        assert_rfc7591_error(&bad_redirect, 400, "invalid_client_metadata");

        let bad_encoding = register_with_io(
            &request_with_headers(
                vec![("Content-Encoding".to_owned(), "gzip".to_owned())],
                br#"{"redirect_uris":["http://127.0.0.1/callback"]}"#.to_vec(),
            ),
            SOURCE,
            &open,
            &mut shutdown,
            UnusedIo,
            &SystemRandomSource,
        )
        .await;
        assert_rfc7591_error(&bad_encoding, 400, "invalid_client_metadata");

        let cimd_fetch_err = register_with_io(
            &json_request(&format!(r#"{{"client_id":"{CIMD_URL}"}}"#)),
            SOURCE,
            &open,
            &mut shutdown,
            UnusedIo,
            &SystemRandomSource,
        )
        .await;
        assert_rfc7591_error(&cimd_fetch_err, 400, "invalid_client_metadata");

        let oversize_open = register_with_io(
            &request_with_headers(Vec::new(), oversize),
            SOURCE,
            &open,
            &mut shutdown,
            UnusedIo,
            &SystemRandomSource,
        )
        .await;
        assert_rfc7591_error(&oversize_open, 413, "invalid_client_metadata");

        let unavailable = register_with_io(
            &json_request(r#"{"redirect_uris":["http://127.0.0.1/callback"]}"#),
            SOURCE,
            &open,
            &mut shutdown,
            UnusedIo,
            &ShortRandom,
        )
        .await;
        assert_rfc7591_error(&unavailable, 503, "temporarily_unavailable");

        // Fill all 16 per-source client slots with active grants so none are idle/evictable,
        // then confirm the 17th registration returns 429 temporarily_unavailable JSON.
        let quota_journal = journal_root();
        let quota_oauth = closed_runtime(&quota_journal);
        let verifier = "fixture_quota_verifier_00000000000000000000000";
        let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
        let cohort = quota_oauth.source_cohort(SOURCE);
        let binding = quota_oauth.binding();
        for index in 0..16 {
            let pairing = quota_oauth
                .store
                .generate_pairing_code_with_door("relay")
                .unwrap();
            let redirect = format!("http://127.0.0.1/cb/{index}");
            let stored = quota_oauth
                .store
                .register_client(
                    &format!("oauth:dcr:quota-fixture-{index}"),
                    vec![redirect.clone()],
                    None,
                    &cohort,
                )
                .unwrap();
            let tx = quota_oauth
                .store
                .create_transaction(
                    &stored.id,
                    &redirect,
                    &format!("{ORIGIN}/mcp"),
                    ORIGIN,
                    &challenge,
                    "S256",
                    None,
                    &cohort,
                )
                .unwrap();
            let auth = quota_oauth
                .store
                .complete_pairing(&tx, &pairing.code, &binding)
                .unwrap();
            quota_oauth
                .store
                .redeem_authorization_code(
                    &auth.code,
                    &stored.client_id,
                    &redirect,
                    &format!("{ORIGIN}/mcp"),
                    verifier,
                    &binding,
                )
                .unwrap();
        }
        quota_oauth
            .store
            .generate_pairing_code_with_door("relay")
            .unwrap();
        let quota_hit = register_classic(
            &quota_oauth,
            r#"{"redirect_uris":["http://127.0.0.1/cb/overflow"]}"#,
        )
        .await;
        assert_rfc7591_error(&quota_hit, 429, "temporarily_unavailable");
    }
}

#[cfg(all(test, feature = "full-tests"))]
mod hosted_callback_tests {
    use std::net::{IpAddr, Ipv4Addr};

    use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
    use sha2::{Digest, Sha256};
    use tokio::io::AsyncWriteExt;
    use tokio::sync::watch;

    use crate::http1::{Http1Connection, HttpRequest, HttpResponse};
    use crate::oauth::urlparse::query_value_encode;
    use crate::oauth::{OAuthRuntime, parse_urlencoded_pairs};

    const SOURCE: IpAddr = IpAddr::V4(Ipv4Addr::new(198, 51, 100, 10));
    const ORIGIN: &str = "https://mcp.test";
    const RESOURCE: &str = "https://mcp.test/mcp";
    const CALLBACK: &str = "https://oauth-redirect.googleusercontent.com/r/user_bound_custom-mcp-100000000000000000001-test_solstone_me";
    const OTHER_CALLBACK: &str = "https://oauth-redirect.googleusercontent.com/r/user_bound_custom-mcp-100000000000000000002-test_solstone_me";
    const VERIFIER: &str = "fixture_pkce_verifier_000000000000000000000000";

    async fn request(method: &str, target: &str, body: &str) -> HttpRequest {
        let framed = format!(
            "{method} {target} HTTP/1.1\r\nHost: mcp.test\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        );
        let (client, mut server) = tokio::io::duplex(4096);
        let ((), request) = tokio::join!(
            async { server.write_all(framed.as_bytes()).await.unwrap() },
            async {
                Http1Connection::new(client)
                    .read_request(false)
                    .await
                    .unwrap()
                    .unwrap()
            }
        );
        request
    }

    async fn redeem(
        oauth: &OAuthRuntime,
        code: &str,
        client: &str,
        callback: &str,
        verifier: &str,
    ) -> HttpResponse {
        let body = encoded(&[
            ("grant_type", "authorization_code"),
            ("code", code),
            ("client_id", client),
            ("redirect_uri", callback),
            ("resource", RESOURCE),
            ("code_verifier", verifier),
        ]);
        crate::oauth::token::token(&request("POST", "/token", &body).await, oauth)
    }

    fn encoded(pairs: &[(&str, &str)]) -> String {
        pairs
            .iter()
            .map(|(name, value)| {
                format!("{}={}", query_value_encode(name), query_value_encode(value))
            })
            .collect::<Vec<_>>()
            .join("&")
    }

    fn header<'a>(response: &'a HttpResponse, name: &str) -> Option<&'a str> {
        response
            .extra_headers
            .iter()
            .find(|(candidate, _)| candidate.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }

    async fn authorize(
        oauth: &OAuthRuntime,
        client: &str,
        callback: &str,
        method: &str,
        state: &str,
    ) -> HttpResponse {
        let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(VERIFIER.as_bytes()));
        let query = encoded(&[
            ("client_id", client),
            ("redirect_uri", callback),
            ("response_type", "code"),
            ("code_challenge", &challenge),
            ("code_challenge_method", method),
            ("resource", RESOURCE),
            ("state", state),
        ]);
        let request = request("GET", &format!("/authorize?{query}"), "").await;
        let (_tx, mut shutdown) = watch::channel(false);
        crate::oauth::authorize::get_authorize(&request, SOURCE, oauth, &mut shutdown).await
    }

    #[tokio::test(start_paused = true)]
    async fn gemini_registration_pairing_consent_and_redemption_keep_exact_callback_binding() {
        assert_hosted_callback_flow(
            CALLBACK,
            OTHER_CALLBACK,
            "https://oauth-redirect.googleusercontent.com",
        )
        .await;
    }

    #[tokio::test(start_paused = true)]
    async fn grok_registration_pairing_consent_and_redemption_keep_exact_callback_binding() {
        assert_hosted_callback_flow(
            "https://grok.com/connectors-oauth-exchange-code/",
            "https://claude.ai/api/mcp/auth_callback",
            "https://grok.com",
        )
        .await;
    }

    #[tokio::test(start_paused = true)]
    async fn thunderbolt_registration_pairing_consent_and_redemption_keep_exact_callback_binding() {
        assert_hosted_callback_flow(
            "https://app.thunderbolt.io/oauth/callback",
            "https://claude.ai/api/mcp/auth_callback",
            "https://app.thunderbolt.io",
        )
        .await;
    }

    async fn assert_hosted_callback_flow(
        callback: &str,
        other_callback: &str,
        callback_origin: &str,
    ) {
        // The observed hosted request used 1112 bytes of state. Exercise that
        // size and the exact 2 KiB decoded UTF-8 boundary through real framing.
        let states = ["g".repeat(1112), "é".repeat(1024)];
        for state in &states {
            // A binding mismatch consumes its code. Each scenario needs its own
            // owner pairing and consent; successful issuance is a separate flow.
            for (redemption_callback, redemption_verifier, expected_status) in [
                (other_callback, VERIFIER, 400),
                (
                    callback,
                    "wrong_pkce_verifier_000000000000000000000000000",
                    400,
                ),
                (callback, VERIFIER, 200),
            ] {
                let journal = tempfile::Builder::new()
                    .prefix("solstone-hosted-callback-")
                    .tempdir_in(crate::test_scratch())
                    .unwrap();
                let oauth = OAuthRuntime::new(journal.path(), ORIGIN.to_owned());
                let registration_request = request("POST", "/register", &format!(
            r#"{{"redirect_uris":["{callback}"],"token_endpoint_auth_method":"none","grant_types":["authorization_code","refresh_token"],"response_types":["code"]}}"#
        )).await;
                let (_tx, mut shutdown) = watch::channel(false);

                let closed =
                    super::register(&registration_request, SOURCE, &oauth, &mut shutdown).await;
                assert_eq!(closed.status, 403);
                assert!(!journal.path().join("mcp-endpoint/oauth.json").exists());
                oauth
                    .store
                    .generate_pairing_code_with_door("local")
                    .unwrap();
                let wrong_door =
                    super::register(&registration_request, SOURCE, &oauth, &mut shutdown).await;
                assert_eq!(wrong_door.status, 403);
                assert!(oauth.store.list_clients().unwrap().is_empty());

                let pairing = oauth
                    .store
                    .generate_pairing_code_with_door("relay")
                    .unwrap();
                let registered =
                    super::register(&registration_request, SOURCE, &oauth, &mut shutdown).await;
                assert_eq!(registered.status, 201);
                let metadata: serde_json::Value = serde_json::from_slice(&registered.body).unwrap();
                assert_eq!(metadata["redirect_uris"], serde_json::json!([callback]));
                assert_eq!(metadata["token_endpoint_auth_method"], "none");
                assert!(metadata.get("client_secret").is_none());
                let client = metadata["client_id"].as_str().unwrap();

                let mismatched =
                    authorize(&oauth, client, other_callback, "S256", "fixture-state").await;
                assert_eq!(mismatched.status, 400);
                assert!(header(&mismatched, "Location").is_none());
                let plain = authorize(&oauth, client, callback, "plain", "fixture-state").await;
                assert_eq!(plain.status, 302);
                assert!(
                    header(&plain, "Location")
                        .unwrap()
                        .contains("error=invalid_request")
                );

                for oversized in ["g".repeat(2049), "é".repeat(1025)] {
                    let refused = authorize(&oauth, client, callback, "S256", &oversized).await;
                    assert_eq!(refused.status, 400);
                    assert!(header(&refused, "Location").is_none());
                }
                let assert_callback_csp = |response: &HttpResponse| {
                    let csp = header(response, "Content-Security-Policy").unwrap();
                    assert!(csp.contains(&format!("form-action 'self' {callback_origin};")));
                    for other_origin in [
                        "https://oauth-redirect.googleusercontent.com",
                        "https://chatgpt.com",
                        "https://claude.ai",
                        "https://grok.com",
                        "https://app.thunderbolt.io",
                    ] {
                        if other_origin != callback_origin {
                            assert!(!csp.contains(other_origin));
                        }
                    }
                };
                let extract_transaction = |response: &HttpResponse| {
                    let body = String::from_utf8(response.body.clone()).unwrap();
                    let marker = "name=\"transaction_id\" value=\"";
                    let remainder = body.split_once(marker).unwrap().1;
                    remainder.split_once('"').unwrap().0.to_owned()
                };
                let consent = authorize(&oauth, client, callback, "S256", state).await;
                assert_eq!(consent.status, 200);
                assert_callback_csp(&consent);
                let transaction = extract_transaction(&consent);
                let step2 = crate::oauth::authorize::post_authorize(
                    &request(
                        "POST",
                        "/authorize",
                        &encoded(&[
                            ("transaction_id", &transaction),
                            ("pairing_code", &pairing.code),
                        ]),
                    )
                    .await,
                    SOURCE,
                    &oauth,
                );
                assert_eq!(step2.status, 200);
                assert!(header(&step2, "Location").is_none());
                assert_callback_csp(&step2);
                let verified_transaction = extract_transaction(&step2);
                assert_ne!(verified_transaction, transaction);
                let completed = crate::oauth::authorize::post_authorize(
                    &request(
                        "POST",
                        "/authorize",
                        &encoded(&[
                            ("transaction_id", &verified_transaction),
                            ("preset", "custom"),
                            ("all_facets", "1"),
                            ("category", "transcripts"),
                        ]),
                    )
                    .await,
                    SOURCE,
                    &oauth,
                );
                assert_eq!(completed.status, 302);
                let location = header(&completed, "Location").unwrap();
                let (redirect, query) = location.split_once('?').unwrap();
                assert_eq!(redirect, callback);
                let pairs = parse_urlencoded_pairs(query).unwrap();
                let field = |name: &str| {
                    pairs
                        .iter()
                        .find(|(key, _)| key == name)
                        .unwrap()
                        .1
                        .as_str()
                };
                assert_eq!(field("state"), state);
                assert_eq!(field("iss"), ORIGIN);
                assert!(
                    !pairs
                        .iter()
                        .any(|(key, _)| matches!(key.as_str(), "access_token" | "refresh_token"))
                );
                let code = field("code");

                let response = redeem(
                    &oauth,
                    code,
                    client,
                    redemption_callback,
                    redemption_verifier,
                )
                .await;
                assert_eq!(response.status, expected_status);
                let tokens: serde_json::Value = serde_json::from_slice(&response.body).unwrap();
                if expected_status == 200 {
                    assert!(!tokens["access_token"].as_str().unwrap().is_empty());
                    assert!(!tokens["refresh_token"].as_str().unwrap().is_empty());
                } else {
                    assert_eq!(tokens["error"], "invalid_grant");
                }
                assert_eq!(
                    redeem(&oauth, code, client, callback, VERIFIER)
                        .await
                        .status,
                    400,
                    "authorization code is single-use"
                );
                assert_eq!(
                    super::register(&registration_request, SOURCE, &oauth, &mut shutdown)
                        .await
                        .status,
                    403,
                    "consumed pairing window is closed"
                );
            }
        }
    }
}

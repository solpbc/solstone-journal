// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Public ATProto `ing.dasl.masl` tile record resolution and SSRF-safe blob
//! download with full DRISL & raw CID verification.
//!
//! All network calls in this module complete BEFORE any registry lock is acquired.

use std::collections::BTreeMap;
use std::time::Duration;

use serde_json::Value;
use solstone_core_oauth::atproto_client::{
    AtprotoClientError, HandleDns, is_atproto_did, normalize_handle, resolve_identity, xrpc_url,
};
use solstone_core_oauth::ssrf::{
    HttpRequest, HttpResponse, OAuthHttpClient, SsrfFetchError, SsrfHttpsClient,
};

use crate::dasl::{
    CidCodec, DaslCid, atproto_json_to_ipld, drisl_cid, encode_drisl, parse_cid_with_codec, raw_cid,
};
use crate::error::{TileError, TileReasonCode};
use crate::manifest::{extract_atproto_blob_plan, validate_ipld_manifest_with_blobs};
use crate::model::SourceFormat;
use crate::store::ValidatedPackage;
use crate::{
    DEFAULT_PLC_DIRECTORY, MAX_ASSET_BYTES, MAX_MANIFEST_BYTES, MAX_REDIRECT_HOPS, MAX_TOTAL_BYTES,
};

/// Exact ATProto collection required for public DASL Web Tile records.
pub const MASL_COLLECTION: &str = "ing.dasl.masl";
const DNS_TIMEOUT: Duration = Duration::from_secs(5);
const RECORD_TIMEOUT: Duration = Duration::from_secs(15);
const BLOB_TIMEOUT: Duration = Duration::from_secs(30);

/// Parsed and strictly validated `at://<authority>/ing.dasl.masl/<rkey>` URI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AtTileUri {
    pub authority: String,
    pub rkey: String,
}

impl AtTileUri {
    /// Parse an `at://` URI pointing strictly at `ing.dasl.masl`.
    pub fn parse(raw: &str) -> Result<Self, TileError> {
        let trimmed = raw.trim();
        let Some(rest) = trimmed.strip_prefix("at://") else {
            return Err(TileError::new(
                TileReasonCode::InvalidAtUri,
                "address must start with at://",
            ));
        };
        if rest.is_empty()
            || rest
                .bytes()
                .any(|b| b <= 0x20 || b == 0x7f || matches!(b, b'?' | b'#' | b'\\'))
        {
            return Err(TileError::new(
                TileReasonCode::InvalidAtUri,
                "address contains forbidden characters, query, or fragment",
            ));
        }
        let parts: Vec<&str> = rest.split('/').collect();
        if parts.len() != 3 {
            return Err(TileError::new(
                TileReasonCode::InvalidAtUri,
                "address must match at://<did-or-handle>/ing.dasl.masl/<rkey>",
            ));
        }
        let authority = parts[0];
        let collection = parts[1];
        let rkey = parts[2];
        if collection != MASL_COLLECTION {
            return Err(TileError::new(
                TileReasonCode::InvalidAtUri,
                format!("collection must be {MASL_COLLECTION}"),
            ));
        }
        if !is_valid_rkey(rkey) {
            return Err(TileError::new(
                TileReasonCode::InvalidAtUri,
                "invalid record key",
            ));
        }
        let normalized_auth = if authority.starts_with("did:") {
            if !is_atproto_did(authority) {
                return Err(TileError::new(
                    TileReasonCode::InvalidAtUri,
                    "invalid ATProto DID",
                ));
            }
            if let Some(web_host) = authority.strip_prefix("did:web:")
                && web_host.contains(':')
            {
                return Err(TileError::new(
                    TileReasonCode::InvalidAtUri,
                    "path-based did:web is not valid in ATProto",
                ));
            }
            authority.to_owned()
        } else {
            normalize_handle(authority).ok_or_else(|| {
                TileError::new(TileReasonCode::InvalidAtUri, "invalid ATProto handle")
            })?
        };
        Ok(Self {
            authority: normalized_auth,
            rkey: rkey.to_owned(),
        })
    }

    #[must_use]
    pub fn canonical_with_did(&self, did: &str) -> String {
        format!("at://{did}/{MASL_COLLECTION}/{}", self.rkey)
    }
}

fn is_valid_rkey(rkey: &str) -> bool {
    !rkey.is_empty()
        && rkey.len() <= 512
        && rkey != "."
        && rkey != ".."
        && rkey
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b':' | b'~' | b'-'))
}

/// Outbound HTTP abstraction used by ATProto tile fetches so unit tests can
/// inject deterministic mocks covering redirect chains and SSRF refusals.
pub trait TileHttpClient: OAuthHttpClient {
    fn send_following_redirects(
        &self,
        request: &HttpRequest,
        max_hops: usize,
    ) -> Result<HttpResponse, SsrfFetchError>;
}

/// Production SSRF-safe client backed by [`SsrfHttpsClient`].
#[derive(Debug, Default, Clone)]
pub struct SsrfTileHttpClient(SsrfHttpsClient);

impl SsrfTileHttpClient {
    #[must_use]
    pub fn new() -> Self {
        Self(SsrfHttpsClient::new())
    }
}

impl OAuthHttpClient for SsrfTileHttpClient {
    fn send(&self, request: &HttpRequest) -> Result<HttpResponse, SsrfFetchError> {
        self.0.send(request)
    }
}

impl TileHttpClient for SsrfTileHttpClient {
    fn send_following_redirects(
        &self,
        request: &HttpRequest,
        max_hops: usize,
    ) -> Result<HttpResponse, SsrfFetchError> {
        self.0.send_following_redirects(request, max_hops)
    }
}

/// Production DNS TXT resolver backed by `solstone-core-dns`.
#[derive(Debug, Default, Clone)]
pub struct SystemHandleDns;

impl HandleDns for SystemHandleDns {
    fn txt(&self, name: &str) -> Option<Vec<String>> {
        solstone_core_dns::lookup_txt(name, DNS_TIMEOUT).ok()
    }
}

/// Fully downloaded and cryptographically verified public ATProto tile.
#[derive(Debug, Clone)]
pub struct FetchedAtprotoTile {
    pub canonical_uri: String,
    pub did: String,
    pub handle_hint: Option<String>,
    pub rkey: String,
    pub record_cid: String,
    pub package: ValidatedPackage,
}

/// Map `SsrfFetchError` consistently with owner-facing copy: `Url` and
/// `UnusableAddress` map to `SsrfBlocked`; `Redirect` and transport failures
/// map to `PdsFetchFailed`. For `getBlob`, `BodyCap` means a `200 OK` response
/// exceeded the expected blob byte cap (`BlobSizeMismatch`).
fn map_ssrf_error(err: SsrfFetchError, is_blob: bool) -> TileError {
    match err {
        SsrfFetchError::Url | SsrfFetchError::UnusableAddress => {
            TileError::new(TileReasonCode::SsrfBlocked, err.to_string())
        }
        SsrfFetchError::BodyCap if is_blob => TileError::new(
            TileReasonCode::BlobSizeMismatch,
            "blob response exceeded declared size",
        ),
        other => TileError::new(TileReasonCode::PdsFetchFailed, other.to_string()),
    }
}

fn map_atproto_error(err: AtprotoClientError) -> TileError {
    match err {
        AtprotoClientError::Fetch(
            fetch @ (SsrfFetchError::Url | SsrfFetchError::UnusableAddress),
        ) => TileError::new(TileReasonCode::SsrfBlocked, fetch.to_string()),
        AtprotoClientError::InvalidIdentifier => {
            TileError::new(TileReasonCode::InvalidAtUri, err.to_string())
        }
        other => TileError::new(TileReasonCode::DidResolutionFailed, other.to_string()),
    }
}

/// Fetch and verify a public `ing.dasl.masl` tile record using default PLC and
/// production SSRF-safe HTTPS + DNS clients. Runs with NO locks held.
pub fn fetch_public_tile(uri: &str) -> Result<FetchedAtprotoTile, TileError> {
    let http = SsrfTileHttpClient::new();
    let dns = SystemHandleDns;
    fetch_public_tile_with(&http, &dns, uri, DEFAULT_PLC_DIRECTORY, MAX_TOTAL_BYTES)
}

/// Fetch and verify a public `ing.dasl.masl` tile record using injected HTTP/DNS.
pub fn fetch_public_tile_with(
    http: &dyn TileHttpClient,
    dns: &dyn HandleDns,
    raw_uri: &str,
    plc_directory: &str,
    max_total_bytes: u64,
) -> Result<FetchedAtprotoTile, TileError> {
    let parsed = AtTileUri::parse(raw_uri)?;
    let identity =
        resolve_identity(http, dns, &parsed.authority, plc_directory).map_err(map_atproto_error)?;

    let record_url = xrpc_url(
        &identity.pds,
        "com.atproto.repo.getRecord",
        &[
            ("repo", identity.did.as_str()),
            ("collection", MASL_COLLECTION),
            ("rkey", parsed.rkey.as_str()),
        ],
    );
    let record_req = HttpRequest::get(record_url)
        .with_timeout(RECORD_TIMEOUT)
        .with_max_body_bytes(MAX_MANIFEST_BYTES);
    let record_resp = http
        .send(&record_req)
        .map_err(|e| map_ssrf_error(e, false))?;
    if record_resp.status != 200 {
        return Err(TileError::new(
            TileReasonCode::PdsFetchFailed,
            format!("getRecord returned HTTP {}", record_resp.status),
        ));
    }

    let envelope: Value = serde_json::from_slice(&record_resp.body).map_err(|e| {
        TileError::new(
            TileReasonCode::InvalidDrisl,
            format!("invalid getRecord JSON: {e}"),
        )
    })?;
    let outer_cid_str = envelope.get("cid").and_then(Value::as_str).ok_or_else(|| {
        TileError::new(TileReasonCode::ManifestCidMismatch, "getRecord missing cid")
    })?;
    let outer_cid = parse_cid_with_codec(outer_cid_str, CidCodec::Drisl).map_err(|_| {
        TileError::new(
            TileReasonCode::ManifestCidMismatch,
            "invalid outer record CID",
        )
    })?;
    let value = envelope
        .get("value")
        .ok_or_else(|| TileError::new(TileReasonCode::InvalidDrisl, "getRecord missing value"))?;
    if value.get("$type").and_then(Value::as_str) != Some(MASL_COLLECTION) {
        return Err(TileError::new(
            TileReasonCode::InvalidDrisl,
            format!("record $type must be {MASL_COLLECTION}"),
        ));
    }
    let declared_tile_cid_str = value.get("cid").and_then(Value::as_str).ok_or_else(|| {
        TileError::new(
            TileReasonCode::ManifestCidMismatch,
            "record value missing cid",
        )
    })?;
    let declared_tile_cid =
        parse_cid_with_codec(declared_tile_cid_str, CidCodec::Drisl).map_err(|_| {
            TileError::new(
                TileReasonCode::ManifestCidMismatch,
                "invalid record value.cid",
            )
        })?;
    let tile_json = value
        .get("tile")
        .ok_or_else(|| TileError::new(TileReasonCode::InvalidDrisl, "record value missing tile"))?;

    // Verify outer record.cid == DRISL_CID(value) and inner value.cid == DRISL_CID(value.tile)
    // while keeping $type: "blob" wrappers intact.
    let value_ipld = atproto_json_to_ipld(value)?;
    let value_drisl = encode_drisl(&value_ipld)?;
    if drisl_cid(&value_drisl) != outer_cid {
        return Err(TileError::new(
            TileReasonCode::ManifestCidMismatch,
            "outer record CID does not match canonical DRISL of record value",
        ));
    }
    let tile_ipld = atproto_json_to_ipld(tile_json)?;
    let tile_drisl = encode_drisl(&tile_ipld)?;
    if drisl_cid(&tile_drisl) != declared_tile_cid {
        return Err(TileError::new(
            TileReasonCode::ManifestCidMismatch,
            "value.cid does not match canonical DRISL of value.tile",
        ));
    }

    // Enforce count / single-asset / total-byte caps BEFORE issuing any getBlob call.
    let plan = extract_atproto_blob_plan(&tile_ipld, max_total_bytes)?;

    let mut raw_blocks: BTreeMap<DaslCid, Vec<u8>> = BTreeMap::new();
    for item in plan {
        let cid_str = item.cid.to_canonical_string();
        let blob_url = xrpc_url(
            &identity.pds,
            "com.atproto.sync.getBlob",
            &[("did", identity.did.as_str()), ("cid", cid_str.as_str())],
        );
        // Allow +1 above expected_size up to MAX_ASSET_BYTES + 1 so exact
        // 1 MiB blobs pass while 1 MiB + 1 trips BodyCap -> BlobSizeMismatch.
        let body_cap = usize::try_from(item.expected_size)
            .unwrap_or(MAX_ASSET_BYTES)
            .saturating_add(1)
            .min(MAX_ASSET_BYTES + 1);
        let blob_req = HttpRequest::get(blob_url)
            .with_header("Accept", "*/*")
            .with_timeout(BLOB_TIMEOUT)
            .with_max_body_bytes(body_cap);
        let blob_resp = http
            .send_following_redirects(&blob_req, MAX_REDIRECT_HOPS)
            .map_err(|e| map_ssrf_error(e, true))?;
        if blob_resp.status != 200 {
            return Err(TileError::new(
                TileReasonCode::PdsFetchFailed,
                format!("getBlob for {cid_str} returned HTTP {}", blob_resp.status),
            ));
        }
        if blob_resp.body.len() as u64 != item.expected_size {
            return Err(TileError::new(
                TileReasonCode::BlobSizeMismatch,
                format!(
                    "blob {cid_str} expected {} bytes, got {}",
                    item.expected_size,
                    blob_resp.body.len()
                ),
            ));
        }
        if raw_cid(&blob_resp.body) != item.cid {
            return Err(TileError::new(
                TileReasonCode::CidMismatch,
                format!("blob {cid_str} failed checksum verification"),
            ));
        }
        raw_blocks.insert(item.cid, blob_resp.body);
    }

    let package = validate_ipld_manifest_with_blobs(
        declared_tile_cid,
        tile_drisl,
        &tile_ipld,
        raw_blocks,
        SourceFormat::AtprotoRecord,
        max_total_bytes,
    )?;

    Ok(FetchedAtprotoTile {
        canonical_uri: parsed.canonical_with_did(&identity.did),
        did: identity.did,
        handle_hint: identity.handle,
        rkey: parsed.rkey,
        record_cid: outer_cid.to_canonical_string(),
        package,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct StaticDns(BTreeMap<String, Vec<String>>);

    impl HandleDns for StaticDns {
        fn txt(&self, name: &str) -> Option<Vec<String>> {
            Some(self.0.get(name).cloned().unwrap_or_default())
        }
    }

    struct MockHttp {
        routes: BTreeMap<String, Result<HttpResponse, SsrfFetchError>>,
        blob_calls: AtomicUsize,
    }

    impl MockHttp {
        fn new() -> Self {
            Self {
                routes: BTreeMap::new(),
                blob_calls: AtomicUsize::new(0),
            }
        }

        fn insert_ok(&mut self, url: impl Into<String>, body: Vec<u8>) {
            self.routes.insert(
                url.into(),
                Ok(HttpResponse {
                    status: 200,
                    headers: Vec::new(),
                    body,
                }),
            );
        }
    }

    impl OAuthHttpClient for MockHttp {
        fn send(&self, request: &HttpRequest) -> Result<HttpResponse, SsrfFetchError> {
            self.routes
                .get(&request.url)
                .cloned()
                .unwrap_or(Ok(HttpResponse {
                    status: 404,
                    headers: Vec::new(),
                    body: Vec::new(),
                }))
        }
    }

    impl TileHttpClient for MockHttp {
        fn send_following_redirects(
            &self,
            request: &HttpRequest,
            _max_hops: usize,
        ) -> Result<HttpResponse, SsrfFetchError> {
            self.blob_calls.fetch_add(1, Ordering::SeqCst);
            assert!(
                request
                    .headers
                    .iter()
                    .any(|(k, v)| k.eq_ignore_ascii_case("accept") && v == "*/*"),
                "getBlob must send Accept: */*"
            );
            match self.routes.get(&request.url).cloned() {
                Some(Ok(resp))
                    if resp.status == 200 && resp.body.len() > request.max_body_bytes =>
                {
                    Err(SsrfFetchError::BodyCap)
                }
                Some(other) => other,
                None => Ok(HttpResponse {
                    status: 404,
                    headers: Vec::new(),
                    body: b"not found".to_vec(),
                }),
            }
        }
    }

    fn build_synthetic_record(html: &[u8], icon: &[u8]) -> (Value, String, String) {
        let html_cid = raw_cid(html).to_canonical_string();
        let icon_cid = raw_cid(icon).to_canonical_string();
        let tile = serde_json::json!({
            "name": "Synthetic Tile",
            "description": "Offline ATProto fixture.",
            "icons": [{"src": "/icon.png"}],
            "sizing": {"width": 400, "height": 300},
            "resources": {
                "/": {
                    "src": {
                        "$type": "blob",
                        "ref": {"$link": html_cid},
                        "mimeType": "application/octet-stream",
                        "size": html.len()
                    },
                    "content-type": "text/html; charset=utf-8"
                },
                "/icon.png": {
                    "src": {
                        "$type": "blob",
                        "ref": {"$link": icon_cid},
                        "mimeType": "image/png",
                        "size": icon.len()
                    },
                    "content-type": "image/png"
                }
            }
        });
        let tile_drisl = encode_drisl(&atproto_json_to_ipld(&tile).unwrap()).unwrap();
        let tile_cid = drisl_cid(&tile_drisl).to_canonical_string();
        let value = serde_json::json!({
            "$type": "ing.dasl.masl",
            "cid": tile_cid,
            "tile": tile,
            "createdAt": "2026-12-06T00:00:00Z"
        });
        let value_drisl = encode_drisl(&atproto_json_to_ipld(&value).unwrap()).unwrap();
        let record_cid = drisl_cid(&value_drisl).to_canonical_string();
        (
            serde_json::json!({
                "uri": "at://did:plc:abcdefghijklmnopqrstuvwx/ing.dasl.masl/3mcjwwoqjqs2v",
                "cid": record_cid,
                "value": value
            }),
            html_cid,
            icon_cid,
        )
    }

    #[test]
    fn at_uri_parser_enforces_strict_collection_did_and_rkey() {
        assert!(
            AtTileUri::parse("at://did:plc:izttpdp3l6vss5crelt5kcux/ing.dasl.masl/3mcjwwoqjqs2v")
                .is_ok()
        );
        assert!(AtTileUri::parse("at://alice.example.com/ing.dasl.masl/abc-123").is_ok());
        for bad in [
            "https://example.com/tile",
            "at://alice.example.com/app.bsky.feed.post/123",
            "at://did:web:example.com:sub/ing.dasl.masl/123",
            "at://alice.example.com/ing.dasl.masl/..",
            "at://alice.example.com/ing.dasl.masl/123?x=1",
            "at://alice.example.com/ing.dasl.masl/123/",
        ] {
            assert_eq!(
                AtTileUri::parse(bad).unwrap_err().code,
                TileReasonCode::InvalidAtUri,
                "bad={bad}"
            );
        }
    }

    #[test]
    fn synthetic_atproto_fetch_verifies_cids_sizes_errors_and_prefetch_caps() {
        let did = "did:plc:abcdefghijklmnopqrstuvwx";
        let plc = "https://plc.example.com";
        let pds = "https://pds.example.com";
        let html = b"<!doctype html><p>hello</p>";
        let icon = b"\x89PNG\r\n\x1a\nfake";
        let (envelope, html_cid, icon_cid) = build_synthetic_record(html, icon);
        let did_doc = serde_json::json!({
            "id": did,
            "alsoKnownAs": ["at://alice.example.com"],
            "service": [{
                "id": "#atproto_pds",
                "type": "AtprotoPersonalDataServer",
                "serviceEndpoint": pds
            }]
        });

        let mut dns_map = BTreeMap::new();
        dns_map.insert(
            "_atproto.alice.example.com".to_owned(),
            vec![format!("did={did}")],
        );
        let dns = StaticDns(dns_map);

        let record_url = xrpc_url(
            pds,
            "com.atproto.repo.getRecord",
            &[
                ("repo", did),
                ("collection", MASL_COLLECTION),
                ("rkey", "3mcjwwoqjqs2v"),
            ],
        );
        let html_url = xrpc_url(
            pds,
            "com.atproto.sync.getBlob",
            &[("did", did), ("cid", &html_cid)],
        );
        let icon_url = xrpc_url(
            pds,
            "com.atproto.sync.getBlob",
            &[("did", did), ("cid", &icon_cid)],
        );

        let mut http = MockHttp::new();
        http.insert_ok(
            format!("{plc}/{did}"),
            serde_json::to_vec(&did_doc).unwrap(),
        );
        http.insert_ok(&record_url, serde_json::to_vec(&envelope).unwrap());
        http.insert_ok(&html_url, html.to_vec());
        http.insert_ok(&icon_url, icon.to_vec());

        // Happy path via handle (bidirectional match).
        let fetched = fetch_public_tile_with(
            &http,
            &dns,
            "at://alice.example.com/ing.dasl.masl/3mcjwwoqjqs2v",
            plc,
            MAX_TOTAL_BYTES,
        )
        .expect("fetch succeeds");
        assert_eq!(fetched.did, did);
        assert_eq!(fetched.handle_hint.as_deref(), Some("alice.example.com"));
        assert_eq!(fetched.package.meta.name, "Synthetic Tile");
        assert_eq!(fetched.package.meta.icons.len(), 1);

        // Bidirectional handle mismatch fails closed.
        let mut wrong_dns_map = BTreeMap::new();
        wrong_dns_map.insert(
            "_atproto.bob.example.com".to_owned(),
            vec![format!("did={did}")],
        );
        let wrong_dns = StaticDns(wrong_dns_map);
        assert_eq!(
            fetch_public_tile_with(
                &http,
                &wrong_dns,
                "at://bob.example.com/ing.dasl.masl/3mcjwwoqjqs2v",
                plc,
                MAX_TOTAL_BYTES,
            )
            .unwrap_err()
            .code,
            TileReasonCode::DidResolutionFailed
        );

        // 1-bit flipped blob -> CidMismatch.
        let mut bad_blob = html.to_vec();
        bad_blob[0] ^= 0x01;
        http.insert_ok(&html_url, bad_blob);
        assert_eq!(
            fetch_public_tile_with(
                &http,
                &dns,
                &format!("at://{did}/ing.dasl.masl/3mcjwwoqjqs2v"),
                plc,
                MAX_TOTAL_BYTES,
            )
            .unwrap_err()
            .code,
            TileReasonCode::CidMismatch
        );

        // Oversized 200 OK blob (BodyCap) -> BlobSizeMismatch (not PdsFetchFailed).
        http.insert_ok(&html_url, vec![b'a'; 1024]);
        assert_eq!(
            fetch_public_tile_with(
                &http,
                &dns,
                &format!("at://{did}/ing.dasl.masl/3mcjwwoqjqs2v"),
                plc,
                MAX_TOTAL_BYTES,
            )
            .unwrap_err()
            .code,
            TileReasonCode::BlobSizeMismatch
        );

        // 404 JSON error on small blob -> PdsFetchFailed (not BlobSizeMismatch).
        http.routes.insert(
            html_url.clone(),
            Ok(HttpResponse {
                status: 404,
                headers: Vec::new(),
                body: vec![b'e'; 512],
            }),
        );
        assert_eq!(
            fetch_public_tile_with(
                &http,
                &dns,
                &format!("at://{did}/ing.dasl.masl/3mcjwwoqjqs2v"),
                plc,
                MAX_TOTAL_BYTES,
            )
            .unwrap_err()
            .code,
            TileReasonCode::PdsFetchFailed
        );

        // Pre-fetch total cap emits ZERO getBlob calls.
        let mut cap_http = MockHttp::new();
        cap_http.insert_ok(
            format!("{plc}/{did}"),
            serde_json::to_vec(&did_doc).unwrap(),
        );
        cap_http.insert_ok(&record_url, serde_json::to_vec(&envelope).unwrap());
        assert_eq!(
            fetch_public_tile_with(
                &cap_http,
                &dns,
                &format!("at://{did}/ing.dasl.masl/3mcjwwoqjqs2v"),
                plc,
                10,
            )
            .unwrap_err()
            .code,
            TileReasonCode::PackageTooLarge
        );
        assert_eq!(cap_http.blob_calls.load(Ordering::SeqCst), 0);

        // did:web hitting unusable address maps to SsrfBlocked.
        let mut ssrf_http = MockHttp::new();
        ssrf_http.routes.insert(
            "https://internal.example.com/.well-known/did.json".to_owned(),
            Err(SsrfFetchError::UnusableAddress),
        );
        assert_eq!(
            fetch_public_tile_with(
                &ssrf_http,
                &dns,
                "at://did:web:internal.example.com/ing.dasl.masl/abc",
                plc,
                MAX_TOTAL_BYTES,
            )
            .unwrap_err()
            .code,
            TileReasonCode::SsrfBlocked
        );
    }

    #[test]
    fn atproto_repeated_cid_enforces_per_path_total_before_any_blob_fetch() {
        const MAX_FILES: usize = 128;
        const ONE_MIB: usize = 1024 * 1024;
        const FOUR_MIB: u64 = 4 * 1024 * 1024;

        let did = "did:plc:abcdefghijklmnopqrstuvwx";
        let plc = "https://plc.example.com";
        let pds = "https://pds.example.com";
        let blob = vec![b'a'; ONE_MIB];
        let blob_cid = raw_cid(&blob).to_canonical_string();
        let did_doc = serde_json::json!({
            "id": did,
            "alsoKnownAs": ["at://alice.example.com"],
            "service": [{
                "id": "#atproto_pds",
                "type": "AtprotoPersonalDataServer",
                "serviceEndpoint": pds
            }]
        });
        let dns = StaticDns(BTreeMap::new());
        let blob_url = xrpc_url(
            pds,
            "com.atproto.sync.getBlob",
            &[("did", did), ("cid", &blob_cid)],
        );

        let build_record = |paths: &[String], cid_str: &str, declared_size: usize, rkey: &str| {
            let mut resources = serde_json::Map::new();
            for (idx, path) in paths.iter().enumerate() {
                resources.insert(
                    path.clone(),
                    serde_json::json!({
                        "src": {
                            "$type": "blob",
                            "ref": { "$link": cid_str },
                            "mimeType": "application/octet-stream",
                            "size": declared_size
                        },
                        "content-type": if idx == 0 { "text/html" } else { "application/octet-stream" }
                    }),
                );
            }
            let tile = serde_json::json!({
                "name": "Repeat",
                "resources": resources
            });
            let tile_drisl = encode_drisl(&atproto_json_to_ipld(&tile).unwrap()).unwrap();
            let tile_cid = drisl_cid(&tile_drisl).to_canonical_string();
            let value = serde_json::json!({
                "$type": "ing.dasl.masl",
                "cid": tile_cid,
                "tile": tile,
                "createdAt": "2026-12-12T00:00:00Z"
            });
            let value_drisl = encode_drisl(&atproto_json_to_ipld(&value).unwrap()).unwrap();
            let record_cid = drisl_cid(&value_drisl).to_canonical_string();
            serde_json::json!({
                "uri": format!("at://{did}/ing.dasl.masl/{rkey}"),
                "cid": record_cid,
                "value": value
            })
        };

        // 5 paths referencing 1 MiB blob == 5 MiB per-path (1 MiB unique) -> PackageTooLarge
        // with ZERO getBlob HTTP requests.
        let rkey_over = "repeat5";
        let env_over = build_record(
            &[
                "/".into(),
                "/a".into(),
                "/b".into(),
                "/c".into(),
                "/d".into(),
            ],
            &blob_cid,
            blob.len(),
            rkey_over,
        );
        let rec_url_over = xrpc_url(
            pds,
            "com.atproto.repo.getRecord",
            &[
                ("repo", did),
                ("collection", MASL_COLLECTION),
                ("rkey", rkey_over),
            ],
        );
        let mut http_over = MockHttp::new();
        http_over.insert_ok(
            format!("{plc}/{did}"),
            serde_json::to_vec(&did_doc).unwrap(),
        );
        http_over.insert_ok(&rec_url_over, serde_json::to_vec(&env_over).unwrap());
        http_over.insert_ok(&blob_url, blob.clone());
        assert_eq!(
            fetch_public_tile_with(
                &http_over,
                &dns,
                &format!("at://{did}/ing.dasl.masl/{rkey_over}"),
                plc,
                FOUR_MIB,
            )
            .unwrap_err()
            .code,
            TileReasonCode::PackageTooLarge
        );
        assert_eq!(http_over.blob_calls.load(Ordering::SeqCst), 0);

        // 4 paths referencing 1 MiB blob == 4 MiB per-path -> succeeds with 1 getBlob call.
        let rkey_ok = "repeat4";
        let env_ok = build_record(
            &["/".into(), "/a".into(), "/b".into(), "/c".into()],
            &blob_cid,
            blob.len(),
            rkey_ok,
        );
        let rec_url_ok = xrpc_url(
            pds,
            "com.atproto.repo.getRecord",
            &[
                ("repo", did),
                ("collection", MASL_COLLECTION),
                ("rkey", rkey_ok),
            ],
        );
        let mut http_ok = MockHttp::new();
        http_ok.insert_ok(
            format!("{plc}/{did}"),
            serde_json::to_vec(&did_doc).unwrap(),
        );
        http_ok.insert_ok(&rec_url_ok, serde_json::to_vec(&env_ok).unwrap());
        http_ok.insert_ok(&blob_url, blob);
        let fetched = fetch_public_tile_with(
            &http_ok,
            &dns,
            &format!("at://{did}/ing.dasl.masl/{rkey_ok}"),
            plc,
            FOUR_MIB,
        )
        .expect("4 MiB per-path repeat passes");
        assert_eq!(fetched.package.meta.total_bytes, FOUR_MIB);
        assert_eq!(http_ok.blob_calls.load(Ordering::SeqCst), 1);

        // 129 declared resources -> TooManyResources with ZERO getBlob calls.
        let small = b"x";
        let small_cid = raw_cid(small).to_canonical_string();
        let mut paths_129 = vec!["/".to_owned()];
        for i in 1..=MAX_FILES {
            paths_129.push(format!("/f{i}.txt"));
        }
        let rkey_129 = "count129";
        let env_129 = build_record(&paths_129, &small_cid, small.len(), rkey_129);
        let rec_url_129 = xrpc_url(
            pds,
            "com.atproto.repo.getRecord",
            &[
                ("repo", did),
                ("collection", MASL_COLLECTION),
                ("rkey", rkey_129),
            ],
        );
        let mut http_129 = MockHttp::new();
        http_129.insert_ok(
            format!("{plc}/{did}"),
            serde_json::to_vec(&did_doc).unwrap(),
        );
        http_129.insert_ok(&rec_url_129, serde_json::to_vec(&env_129).unwrap());
        assert_eq!(
            fetch_public_tile_with(
                &http_129,
                &dns,
                &format!("at://{did}/ing.dasl.masl/{rkey_129}"),
                plc,
                FOUR_MIB,
            )
            .unwrap_err()
            .code,
            TileReasonCode::TooManyResources
        );
        assert_eq!(http_129.blob_calls.load(Ordering::SeqCst), 0);

        // Single resource declaring 1 MiB + 1 B -> AssetTooLarge with ZERO getBlob calls.
        let rkey_big_asset = "assetover";
        let env_big_asset = build_record(&["/".to_owned()], &blob_cid, ONE_MIB + 1, rkey_big_asset);
        let rec_url_big_asset = xrpc_url(
            pds,
            "com.atproto.repo.getRecord",
            &[
                ("repo", did),
                ("collection", MASL_COLLECTION),
                ("rkey", rkey_big_asset),
            ],
        );
        let mut http_big_asset = MockHttp::new();
        http_big_asset.insert_ok(
            format!("{plc}/{did}"),
            serde_json::to_vec(&did_doc).unwrap(),
        );
        http_big_asset.insert_ok(
            &rec_url_big_asset,
            serde_json::to_vec(&env_big_asset).unwrap(),
        );
        assert_eq!(
            fetch_public_tile_with(
                &http_big_asset,
                &dns,
                &format!("at://{did}/ing.dasl.masl/{rkey_big_asset}"),
                plc,
                FOUR_MIB,
            )
            .unwrap_err()
            .code,
            TileReasonCode::AssetTooLarge
        );
        assert_eq!(http_big_asset.blob_calls.load(Ordering::SeqCst), 0);
    }

    #[cfg(feature = "full-tests")]
    #[test]
    #[ignore = "requires outbound internet access; verifies live public Minesweeper record"]
    fn live_public_minesweeper_record_fetches_and_verifies() {
        let fetched =
            fetch_public_tile("at://did:plc:izttpdp3l6vss5crelt5kcux/ing.dasl.masl/3mcjwwoqjqs2v")
                .expect("live minesweeper fetch");
        assert_eq!(
            fetched.record_cid,
            "bafyreifgp34h3kkv5mohjovxkhj5di2pii3ldmqc6xdw7spsa2wbstybwi"
        );
        assert_eq!(
            fetched.package.meta.manifest_cid,
            "bafyreiei43iqqdbyvllk4uwt72k3lippamhgodlnlxuyapttkouvx4umq4"
        );
        assert_eq!(fetched.package.meta.resources.len(), 5);
        assert!(!fetched.package.meta.has_wasm_asset);
    }
}

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::pin::Pin;
use std::task::{Context, Poll};

use axum::Router;
use axum::body::{Body, Bytes, HttpBody};
use axum::extract::Extension;
use axum::http::header::{
    CACHE_CONTROL, CONTENT_ENCODING, CONTENT_SECURITY_POLICY, CONTENT_TYPE, ETAG, REFERRER_POLICY,
    X_FRAME_OPTIONS,
};
use axum::http::{Extensions, HeaderMap, HeaderValue, StatusCode, Version};
use axum::response::Response;
use hyper::body::{Frame, SizeHint};
use hyper::server::conn::http1;
use hyper_util::rt::TokioIo;
use hyper_util::service::TowerToHyperService;
use tokio::io::{AsyncRead, AsyncWrite};
use tower_http::compression::CompressionLayer;
use tower_http::compression::predicate::{Predicate, SizeAbove};
use tower_http::limit::RequestBodyLimitLayer;

use crate::identity::AccessBasis;

/// Maximum request body size accepted by the transport substrate.
///
/// Sized for SAVE (4 GiB + 1 MiB). Narrower routes pin their own extractor
/// ceilings with [`STANDARD_BODY_LIMIT`].
pub const REQUEST_BODY_LIMIT: usize = 4 * 1024 * 1024 * 1024 + 1024 * 1024;
/// Historical 128 MiB extractor ceiling for every route except SAVE.
pub const STANDARD_BODY_LIMIT: usize = 128 * 1024 * 1024;
/// Maximum number of HTTP/1 request headers accepted by the parser.
pub const MAX_HEADERS: usize = 32;
/// Maximum HTTP/1 read/write buffer size per connection.
pub const MAX_BUFFER_SIZE: usize = 64 * 1024;

/// The content security policy on every convey response that does not set its
/// own. Another site must not frame the owner's journal: a framed page's own
/// requests are same-origin, so the loopback guard cannot tell them from the
/// owner's clicks. All fetches default to this origin. The shell's inline
/// scripts and styles and local blob media require narrow exceptions.
pub const CONVEY_CONTENT_SECURITY_POLICY: &str = "default-src 'self'; script-src 'self' 'unsafe-inline'; style-src 'self' 'unsafe-inline'; media-src 'self' blob:; form-action 'self'; frame-ancestors 'none'; object-src 'none'; base-uri 'self'";

/// Responses smaller than this are sent as they are; gzip framing outweighs the
/// saving below about a kilobyte.
pub const COMPRESSION_MIN_BYTES: u16 = 1024;

struct LazyBytesBody {
    exact_len: usize,
    produce: Option<Box<dyn FnOnce() -> Bytes + Send>>,
}

impl HttpBody for LazyBytesBody {
    type Data = Bytes;
    type Error = std::io::Error;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        _: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Self::Data>, Self::Error>>> {
        if self.exact_len == 0 {
            self.produce = None;
            return Poll::Ready(None);
        }
        let Some(produce) = self.produce.take() else {
            return Poll::Ready(None);
        };
        let bytes = produce();
        if bytes.len() != self.exact_len {
            return Poll::Ready(Some(Err(std::io::Error::other(format!(
                "lazy body length mismatch: expected {} bytes, got {}",
                self.exact_len,
                bytes.len()
            )))));
        }
        Poll::Ready(Some(Ok(Frame::data(bytes))))
    }

    fn is_end_stream(&self) -> bool {
        self.exact_len == 0 || self.produce.is_none()
    }

    fn size_hint(&self) -> SizeHint {
        if self.exact_len == 0 || self.produce.is_none() {
            SizeHint::with_exact(0)
        } else {
            SizeHint::with_exact(self.exact_len as u64)
        }
    }
}

/// Construct an HTTP body whose exact length is reported via [`HttpBody::size_hint`]
/// without invoking `produce` until a consumer actually polls its frame.
pub fn lazy_bytes_body<F>(exact_len: usize, produce: F) -> Body
where
    F: FnOnce() -> Bytes + Send + 'static,
{
    Body::new(LazyBytesBody {
        exact_len,
        produce: Some(Box::new(produce)),
    })
}

/// Whether a response's content type is text that gzip shrinks. An allowlist,
/// so media, archives and anything streamed byte-for-byte never get re-encoded;
/// event streams stay uncompressed so each event reaches the client at once.
pub fn compressible_content_type(headers: &HeaderMap) -> bool {
    let Some(content_type) = headers
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
    else {
        return false;
    };
    let essence = content_type
        .split(';')
        .next()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    match essence.as_str() {
        "text/event-stream" => false,
        "application/json"
        | "application/javascript"
        | "application/manifest+json"
        | "image/svg+xml" => true,
        other => other.starts_with("text/") || other.ends_with("+json"),
    }
}

fn compressible(_: StatusCode, _: Version, headers: &HeaderMap, _: &Extensions) -> bool {
    compressible_content_type(headers)
}

/// Construct the HTTP/1 settings for a TCP connection.
pub fn tcp_builder() -> http1::Builder {
    let mut builder = common_builder();
    builder.keep_alive(true);
    builder
}

/// Construct the HTTP/1 settings for a multiplexed stream connection.
pub fn mux_builder() -> http1::Builder {
    let mut builder = common_builder();
    // SPL CLOSE is a request half-close, not TCP connection destruction. Hyper
    // must continue writing the response after the peer has finished uploading.
    builder.keep_alive(false).half_close(true);
    builder
}

fn common_builder() -> http1::Builder {
    let mut builder = http1::Builder::new();
    builder
        .max_headers(MAX_HEADERS)
        .max_buf_size(MAX_BUFFER_SIZE);
    builder
}

/// Serve one HTTP/1 connection using accept-time access identity.
pub async fn serve_connection<I>(
    io: I,
    router: Router,
    identity: AccessBasis,
    builder: &http1::Builder,
) -> Result<(), hyper::Error>
where
    I: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    serve_with_layers(
        io,
        common_layers(router).layer(Extension(identity)),
        builder,
    )
    .await
}

/// Serve one connection unstamped, with a per-connection value its handlers can
/// read as a request extension.
pub async fn serve_connection_with<I, T>(
    io: I,
    router: Router,
    connection: T,
    builder: &http1::Builder,
) -> Result<(), hyper::Error>
where
    I: AsyncRead + AsyncWrite + Unpin + Send + 'static,
    T: Clone + Send + Sync + 'static,
{
    serve_with_layers(
        io,
        common_layers(router).layer(Extension(connection)),
        builder,
    )
    .await
}

/// Serve one HTTP/1 connection with no accept-time identity.
///
/// The router must supply an [`AccessBasis`] per request, after its own
/// admission check; a route reached without one has no basis.
pub async fn serve_connection_unstamped<I>(
    io: I,
    router: Router,
    builder: &http1::Builder,
) -> Result<(), hyper::Error>
where
    I: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    serve_with_layers(io, common_layers(router), builder).await
}

async fn serve_with_layers<I>(
    io: I,
    router: Router,
    builder: &http1::Builder,
) -> Result<(), hyper::Error>
where
    I: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    let service = TowerToHyperService::new(router);
    builder.serve_connection(TokioIo::new(io), service).await
}

#[allow(clippy::type_complexity)]
pub(crate) fn compression_layer() -> CompressionLayer<
    tower_http::compression::predicate::And<
        SizeAbove,
        fn(StatusCode, Version, &HeaderMap, &Extensions) -> bool,
    >,
> {
    CompressionLayer::new()
        .no_br()
        .no_deflate()
        .no_zstd()
        .compress_when(SizeAbove::new(COMPRESSION_MIN_BYTES).and(compressible))
}

/// The layers every connection's router is served through: framing refusals,
/// gzip for clients that ask, the encoded validator and the body limit.
/// Public so a dashboard test can answer exactly as a connection does.
pub fn common_layers(router: Router) -> Router {
    router
        .layer(axum::middleware::map_response(refuse_framing))
        // Every convey page and API answer crosses the relay as-is otherwise; a
        // journal-sized JSON state is ten times smaller gzipped. Only clients
        // that ask (Accept-Encoding) get it, and range responses never do.
        .layer(compression_layer())
        .layer(axum::middleware::map_response(mark_encoded_validator))
        .layer(RequestBodyLimitLayer::new(REQUEST_BODY_LIMIT))
}

/// `If-None-Match` uses weak comparison, and the server marks a gzipped
/// answer's tag with its encoding, so both forms of our tag match.
pub fn matching_validator<'a>(
    validators: &'a str,
    tag: &'a str,
    allow_gzip: bool,
) -> Option<&'a str> {
    validators.split(',').map(str::trim).find_map(|candidate| {
        if candidate == "*" {
            return Some(tag);
        }
        let candidate = candidate.strip_prefix("W/").unwrap_or(candidate);
        if candidate == tag {
            return Some(tag);
        }
        if allow_gzip && candidate.strip_suffix("-gzip\"")? == tag.strip_suffix('"')? {
            return Some(candidate);
        }
        None
    })
}

/// A strong validator names one representation, and a gzipped answer is a
/// different one from the plain bytes, so it gets its own tag. The dashboard's
/// `If-None-Match` check accepts either form of its own tags.
async fn mark_encoded_validator(mut response: Response) -> Response {
    let headers = response.headers_mut();
    let Some(encoding) = headers
        .get(CONTENT_ENCODING)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned)
    else {
        return response;
    };
    let tagged = headers
        .get(ETAG)
        .and_then(|value| value.to_str().ok())
        .and_then(|tag| tag.strip_prefix('"')?.strip_suffix('"').map(str::to_owned));
    if let Some(tag) = tagged
        && let Ok(value) = HeaderValue::from_str(&format!("\"{tag}-{encoding}\""))
    {
        headers.insert(ETAG, value);
    }
    response
}

async fn refuse_framing(mut response: Response) -> Response {
    let headers = response.headers_mut();
    headers
        .entry(CONTENT_SECURITY_POLICY)
        .or_insert(HeaderValue::from_static(CONVEY_CONTENT_SECURITY_POLICY));
    headers.insert(X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));
    // A page's address holds what was searched for or opened, and another journal can
    // answer at the same place. So a request says only which host its page came from.
    // `no-referrer` would say less, but a browser then sends `Origin: null` with a
    // write, and the guards refuse that.
    headers
        .entry(REFERRER_POLICY)
        .or_insert(HeaderValue::from_static("strict-origin"));
    // Nothing is cached unless the router classed it: a gate's refusal, a
    // redirect or any answer from outside the dashboard router is never kept.
    headers
        .entry(CACHE_CONTROL)
        .or_insert(HeaderValue::from_static("no-store"));
    response
}

#[cfg(test)]
mod tests {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    use super::{
        CONVEY_CONTENT_SECURITY_POLICY, REQUEST_BODY_LIMIT, mux_builder, serve_connection,
        tcp_builder,
    };
    use crate::envelope::probe_router;
    use crate::identity::{AccessBasis, Carrier, LinkedDeviceCid};

    const VALID_CID: &str =
        "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

    const REQUEST: &str = "GET /missing HTTP/1.1\r\nHost: localhost\r\n\r\n";
    const OVER_LIMIT_HEADER_COUNT: usize = 34;
    const OVERSIZED_HEADER_BYTES: usize = 64 * 1024 + 1;

    async fn response_after_one_read<B>(
        identity: AccessBasis,
        make_builder: B,
        request: &str,
    ) -> String
    where
        B: FnOnce() -> hyper::server::conn::http1::Builder,
    {
        let (server, mut client) = tokio::io::duplex(128 * 1024);
        let builder = make_builder();
        let serve = serve_connection(server, probe_router(), identity, &builder);
        let exchange = async {
            client.write_all(request.as_bytes()).await.unwrap();
            let mut bytes = [0_u8; 8192];
            let read = client.read(&mut bytes).await.unwrap();
            client.shutdown().await.unwrap();
            String::from_utf8(bytes[..read].to_vec()).unwrap()
        };
        let (served, body) = tokio::join!(serve, exchange);
        served.unwrap();
        body
    }

    async fn response_until_closed<B>(
        identity: AccessBasis,
        make_builder: B,
        request: String,
        close_write_after_request: bool,
    ) -> String
    where
        B: FnOnce() -> hyper::server::conn::http1::Builder,
    {
        let (server, mut client) = tokio::io::duplex(128 * 1024);
        let builder = make_builder();
        let serve = serve_connection(server, probe_router(), identity, &builder);
        let exchange = async {
            client.write_all(request.as_bytes()).await.unwrap();
            if close_write_after_request {
                client.shutdown().await.unwrap();
            }
            let mut bytes = Vec::new();
            client.read_to_end(&mut bytes).await.unwrap();
            String::from_utf8(bytes).unwrap()
        };
        let (_, body) = tokio::join!(serve, exchange);
        body
    }

    #[tokio::test]
    async fn tcp_and_mux_stream_use_the_shared_http1_path() {
        let tcp = response_after_one_read(AccessBasis::Localhost, tcp_builder, REQUEST).await;
        let mux = response_after_one_read(AccessBasis::Localhost, mux_builder, REQUEST).await;

        assert!(tcp.starts_with("HTTP/1.1 404"));
        assert!(mux.starts_with("HTTP/1.1 404"));
        assert!(!tcp.to_ascii_lowercase().contains("connection: close"));
        assert!(mux.to_ascii_lowercase().contains("connection: close"));
    }

    // Falsified by dropping the framing layer: another site could frame the owner's
    // journal UI, and the loopback guard admits the framed page's same-origin requests.
    #[tokio::test]
    async fn every_response_refuses_to_be_framed_on_both_carriers() {
        for make_builder in [tcp_builder, mux_builder] {
            let response = response_after_one_read(
                AccessBasis::Localhost,
                make_builder,
                "GET /missing HTTP/1.1\r\nHost: localhost\r\n\r\n",
            )
            .await
            .to_ascii_lowercase();
            assert!(response.contains(&format!(
                "content-security-policy: {CONVEY_CONTENT_SECURITY_POLICY}\r\n"
            )));
            assert!(CONVEY_CONTENT_SECURITY_POLICY.contains("frame-ancestors 'none'"));
            assert!(CONVEY_CONTENT_SECURITY_POLICY.contains("default-src 'self'"));
            assert!(CONVEY_CONTENT_SECURITY_POLICY.contains("form-action 'self'"));
            assert!(response.contains("x-frame-options: deny\r\n"));
        }
    }

    // Falsified by dropping the header (the next request names the whole address) or by
    // `no-referrer` (a write then has no origin of its own).
    #[tokio::test]
    async fn a_page_names_only_its_origin_to_the_next_request_on_both_carriers() {
        for make_builder in [tcp_builder, mux_builder] {
            let response = response_after_one_read(
                AccessBasis::Localhost,
                make_builder,
                "GET /missing HTTP/1.1\r\nHost: localhost\r\n\r\n",
            )
            .await
            .to_ascii_lowercase();
            assert!(response.contains("referrer-policy: strict-origin\r\n"));
        }
    }

    #[tokio::test]
    async fn request_data_cannot_replace_accept_time_access_basis() {
        let response = response_until_closed(
            AccessBasis::LinkedDevice {
                carrier: Carrier::ViaSpl,
                cid: LinkedDeviceCid::try_from(VALID_CID).unwrap(),
                leaf_spki: vec![0x30, 0x00],
            },
            mux_builder,
            "GET /Localhost?basis=Localhost HTTP/1.1\r\nHost: localhost\r\nX-Access-Basis: Localhost\r\nConnection: close\r\n\r\n".to_owned(),
            false,
        )
        .await;

        assert!(response.contains("LinkedDevice { carrier: ViaSpl, cid: LinkedDeviceCid"));
        assert!(!response.contains("\"detail\":\"Localhost\""));
    }

    #[tokio::test]
    async fn configured_body_header_and_buffer_bounds_are_enforced() {
        let body_response = response_until_closed(
            AccessBasis::Localhost,
            mux_builder,
            format!(
                "POST /missing HTTP/1.1\r\nHost: localhost\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                REQUEST_BODY_LIMIT + 1
            ),
            false,
        )
        .await;
        assert!(body_response.starts_with("HTTP/1.1 413"));

        let mut too_many_headers = String::from("GET /missing HTTP/1.1\r\nHost: localhost\r\n");
        for index in 0..(OVER_LIMIT_HEADER_COUNT - 2) {
            too_many_headers.push_str(&format!("X-Test-{index}: value\r\n"));
        }
        too_many_headers.push_str("Connection: close\r\n\r\n");
        let header_response =
            response_until_closed(AccessBasis::Localhost, mux_builder, too_many_headers, false)
                .await;
        assert!(header_response.starts_with("HTTP/1.1 431"));

        let large_header = "x".repeat(OVERSIZED_HEADER_BYTES);
        let buffer_response = response_until_closed(
            AccessBasis::Localhost,
            mux_builder,
            format!("GET /missing HTTP/1.1\r\nHost: localhost\r\nX-Large: {large_header}"),
            true,
        )
        .await;
        assert!(buffer_response.starts_with("HTTP/1.1 431"));
    }

    async fn compression_exchange(path: &str, accept_gzip: bool) -> String {
        use axum::http::header::CONTENT_TYPE;
        use axum::http::header::{CACHE_CONTROL, ETAG};
        use axum::routing::get;

        let big = "x".repeat(4096);
        let small = "{}".to_owned();
        let router = axum::Router::new()
            .route(
                "/json",
                get({
                    let big = big.clone();
                    move || async move { ([(CONTENT_TYPE, "application/json")], big) }
                }),
            )
            .route(
                "/html",
                get({
                    let big = big.clone();
                    move || async move { ([(CONTENT_TYPE, "text/html; charset=utf-8")], big) }
                }),
            )
            .route(
                "/audio",
                get({
                    let big = big.clone();
                    move || async move { ([(CONTENT_TYPE, "audio/mp4")], big) }
                }),
            )
            .route(
                "/events",
                get({
                    let big = big.clone();
                    move || async move { ([(CONTENT_TYPE, "text/event-stream")], big) }
                }),
            )
            .route(
                "/small",
                get(move || async move { ([(CONTENT_TYPE, "application/json")], small) }),
            )
            .route(
                "/tagged",
                get({
                    let big = big.clone();
                    move || async move {
                        (
                            [
                                (CONTENT_TYPE, "text/html; charset=utf-8"),
                                (ETAG, "\"abc\""),
                                (CACHE_CONTROL, "no-cache"),
                            ],
                            big,
                        )
                    }
                }),
            );
        let accept = if accept_gzip {
            "Accept-Encoding: gzip, deflate, br\r\n"
        } else {
            ""
        };
        let request =
            format!("GET {path} HTTP/1.1\r\nHost: localhost\r\n{accept}Connection: close\r\n\r\n");

        let (server, mut client) = tokio::io::duplex(128 * 1024);
        let builder = mux_builder();
        let serve = serve_connection(server, router, AccessBasis::Localhost, &builder);
        let exchange = async {
            client.write_all(request.as_bytes()).await.unwrap();
            let mut bytes = Vec::new();
            client.read_to_end(&mut bytes).await.unwrap();
            let head_end = bytes.windows(4).position(|w| w == b"\r\n\r\n").unwrap();
            String::from_utf8(bytes[..head_end].to_vec())
                .unwrap()
                .to_ascii_lowercase()
        };
        let (_, head) = tokio::join!(serve, exchange);
        head
    }

    // Falsified by removing the compression layer: a journal-sized JSON state then
    // crosses the relay at full size. Media, event streams, small answers and
    // clients that did not ask keep their bytes as they are.
    #[tokio::test]
    async fn text_answers_are_gzipped_only_for_clients_that_ask() {
        for path in ["/json", "/html"] {
            let head = compression_exchange(path, true).await;
            assert!(head.contains("content-encoding: gzip"), "{path}: {head}");
            let head = compression_exchange(path, false).await;
            assert!(!head.contains("content-encoding"), "{path}: {head}");
        }
        for path in ["/audio", "/events", "/small"] {
            let head = compression_exchange(path, true).await;
            assert!(!head.contains("content-encoding"), "{path}: {head}");
        }
    }

    // Nothing is cached unless the router classed it, and a gzipped answer's
    // validator names the gzipped representation, on one header line each.
    #[tokio::test]
    async fn unclassed_answers_store_nothing_and_gzip_has_its_own_validator() {
        let head = compression_exchange("/json", true).await;
        assert!(head.contains("cache-control: no-store"), "{head}");
        let head = compression_exchange("/tagged", true).await;
        assert!(head.contains("cache-control: no-cache"), "{head}");
        assert!(head.contains("etag: \"abc-gzip\""), "{head}");
        let head = compression_exchange("/tagged", false).await;
        assert!(head.contains("etag: \"abc\""), "{head}");
        for path in ["/json", "/tagged"] {
            for gzip in [true, false] {
                let head = compression_exchange(path, gzip).await;
                let mut names: Vec<_> = head
                    .lines()
                    .skip(1)
                    .filter_map(|line| line.split_once(':').map(|(name, _)| name.to_owned()))
                    .collect();
                let count = names.len();
                names.sort();
                names.dedup();
                assert_eq!(names.len(), count, "{path} repeats a header: {head}");
            }
        }
    }

    #[tokio::test]
    async fn lazy_bytes_body_defers_materialization_and_checks_exact_length() {
        use std::sync::Arc;
        use std::sync::atomic::{AtomicUsize, Ordering};

        use axum::body::{Bytes, HttpBody};

        use super::lazy_bytes_body;

        // Dropping unread never invokes produce, while size_hint reports exact_len.
        let unread_hits = Arc::new(AtomicUsize::new(0));
        let unread_hits_clone = Arc::clone(&unread_hits);
        let unread = lazy_bytes_body(12, move || {
            unread_hits_clone.fetch_add(1, Ordering::SeqCst);
            Bytes::from_static(b"hello world!")
        });
        assert_eq!(unread.size_hint().exact(), Some(12));
        assert!(!unread.is_end_stream());
        assert_eq!(unread_hits.load(Ordering::SeqCst), 0);
        drop(unread);
        assert_eq!(unread_hits.load(Ordering::SeqCst), 0);

        // Collecting invokes produce exactly once and yields exact bytes.
        let read_hits = Arc::new(AtomicUsize::new(0));
        let read_hits_clone = Arc::clone(&read_hits);
        let readable = lazy_bytes_body(12, move || {
            read_hits_clone.fetch_add(1, Ordering::SeqCst);
            Bytes::from_static(b"hello world!")
        });
        assert_eq!(readable.size_hint().exact(), Some(12));
        let collected = axum::body::to_bytes(readable, usize::MAX).await.unwrap();
        assert_eq!(collected.as_ref(), b"hello world!");
        assert_eq!(read_hits.load(Ordering::SeqCst), 1);

        // Zero-length body polled to completion never invokes produce.
        let zero_hits = Arc::new(AtomicUsize::new(0));
        let zero_hits_clone = Arc::clone(&zero_hits);
        let zero = lazy_bytes_body(0, move || {
            zero_hits_clone.fetch_add(1, Ordering::SeqCst);
            Bytes::new()
        });
        assert_eq!(zero.size_hint().exact(), Some(0));
        assert!(zero.is_end_stream());
        let empty = axum::body::to_bytes(zero, usize::MAX).await.unwrap();
        assert!(empty.is_empty());
        assert_eq!(zero_hits.load(Ordering::SeqCst), 0);

        // Length mismatch errors rather than yielding a lying frame.
        let bad = lazy_bytes_body(10, || Bytes::from_static(b"short"));
        assert!(axum::body::to_bytes(bad, usize::MAX).await.is_err());
    }
}

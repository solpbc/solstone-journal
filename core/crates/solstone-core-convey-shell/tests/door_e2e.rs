// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Focused host-door coverage. The body-echo route is deliberately in this
//! integration-test crate, stronger than a feature-gated library test surface.

use std::collections::HashMap;
use std::fs::{self, File, OpenOptions};
use std::io;
use std::net::{Ipv4Addr, SocketAddr};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll};
use std::time::{Duration, Instant, SystemTime};

use axum::Extension;
use axum::Router;
use axum::http::StatusCode;
use axum::routing::{get, post};
use futures_util::{Sink, SinkExt, Stream, StreamExt};
use nix::sys::stat::Mode;
use nix::unistd::mkfifo;
use sha2::{Digest, Sha256};
use solstone_core_convey_http::identity::AccessBasis;
use solstone_core_convey_shell::authorization_gate::authorized_router;
use solstone_core_convey_shell::{
    ConveyServeOptions, DoorOutcome, DoorWithheldReason, bind_with_authorization, router, serve,
};
use solstone_core_sol_link::ledger::{
    AuthorizationLedger, AuthorizedClientsRead, read_authorized_clients,
};
use solstone_core_sol_link::pairing::addresses::{EndpointScope, LocalEndpoint, PairingSnapshot};
use solstone_core_sol_link::{DeviceDoorAuthorization, authorization_publication_ticks};
use spl_core::frame::{
    FLAG_CLOSE, FLAG_DATA, FLAG_OPEN, FLAG_RESET, Frame, FrameDecoder, FrameDialer, RESET_CANCEL,
    RESET_STREAM_LIMIT_EXCEEDED,
};
use spl_core::mux::{ResponseAssembler, WindowedUpload};
use spl_transport::client::TransportClient;
use spl_transport::connection::request_once;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, ReadBuf};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{mpsc, oneshot, watch};
use tokio_rustls::TlsConnector;
use tokio_tungstenite::{
    MaybeTlsStream, WebSocketStream, accept_hdr_async, connect_async,
    tungstenite::{
        Message,
        client::IntoClientRequest,
        handshake::server::Request as ServerRequest,
        http::{HeaderValue, StatusCode as WsStatusCode, header::AUTHORIZATION},
    },
};
use x509_parser::extensions::ParsedExtension;
use x509_parser::oid_registry::{OID_EC_P256, OID_KEY_TYPE_EC_PUBLIC_KEY};
use x509_parser::pem::parse_x509_pem;

use crate::door_support::{
    EchoObservation, Fixture, body_echo_router, body_echo_router_with_observations,
    get_over_carrier, multiplexed_requests, tree,
};
use crate::warn_capture;

#[derive(Debug)]
struct AcceptAnyServerCertificate;

impl rustls::client::danger::ServerCertVerifier for AcceptAnyServerCertificate {
    fn verify_server_cert(
        &self,
        _: &rustls::pki_types::CertificateDer<'_>,
        _: &[rustls::pki_types::CertificateDer<'_>],
        _: &rustls::pki_types::ServerName<'_>,
        _: &[u8],
        _: rustls::pki_types::UnixTime,
    ) -> Result<rustls::client::danger::ServerCertVerified, rustls::Error> {
        Ok(rustls::client::danger::ServerCertVerified::assertion())
    }
    fn verify_tls12_signature(
        &self,
        _: &[u8],
        _: &rustls::pki_types::CertificateDer<'_>,
        _: &rustls::DigitallySignedStruct,
    ) -> Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> {
        Ok(rustls::client::danger::HandshakeSignatureValid::assertion())
    }
    fn verify_tls13_signature(
        &self,
        _: &[u8],
        _: &rustls::pki_types::CertificateDer<'_>,
        _: &rustls::DigitallySignedStruct,
    ) -> Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> {
        Ok(rustls::client::danger::HandshakeSignatureValid::assertion())
    }
    fn supported_verify_schemes(&self) -> Vec<rustls::SignatureScheme> {
        rustls::crypto::aws_lc_rs::default_provider()
            .signature_verification_algorithms
            .supported_schemes()
    }
}

fn test_client_config(
    versions: &[&'static rustls::SupportedProtocolVersion],
    client: Option<(
        rustls::pki_types::CertificateDer<'static>,
        rustls::pki_types::PrivateKeyDer<'static>,
    )>,
) -> rustls::ClientConfig {
    let builder = rustls::ClientConfig::builder_with_provider(Arc::new(
        rustls::crypto::aws_lc_rs::default_provider(),
    ))
    .with_protocol_versions(versions)
    .expect("protocol versions")
    .dangerous()
    .with_custom_certificate_verifier(Arc::new(AcceptAnyServerCertificate));
    match client {
        Some((certificate, key)) => builder
            .with_client_auth_cert(vec![certificate], key)
            .expect("client identity"),
        None => builder.with_no_client_auth(),
    }
}

async fn tls_handshake(config: rustls::ClientConfig, port: u16) -> std::io::Result<()> {
    let stream = tokio::net::TcpStream::connect((Ipv4Addr::LOCALHOST, port))
        .await
        .expect("TCP connects");
    let mut stream = TlsConnector::from(Arc::new(config))
        .connect(
            rustls::pki_types::ServerName::try_from("spl.local").expect("name"),
            stream,
        )
        .await?;
    let mut byte = [0_u8; 1];
    match tokio::time::timeout(
        Duration::from_secs(1),
        tokio::io::AsyncReadExt::read(&mut stream, &mut byte),
    )
    .await
    {
        Ok(Err(error)) => Err(error),
        Ok(Ok(0)) => Err(std::io::Error::new(
            std::io::ErrorKind::ConnectionAborted,
            "TLS peer closed after handshake",
        )),
        Ok(Ok(_)) => Ok(()),
        Err(_) => Ok(()),
    }
}

fn assert_tls_alert(result: std::io::Result<()>, alert: rustls::AlertDescription) {
    let error = result.expect_err("TLS handshake must fail");
    let rustls_error = error
        .get_ref()
        .and_then(|source| source.downcast_ref::<rustls::Error>());
    assert!(matches!(
        rustls_error,
        Some(rustls::Error::AlertReceived(received)) if *received == alert
    ));
}

struct BlockingAuthorizationFifo {
    path: std::path::PathBuf,
    drain: Option<File>,
}

impl BlockingAuthorizationFifo {
    fn replace(path: std::path::PathBuf) -> Self {
        let _ = fs::remove_file(&path);
        mkfifo(&path, Mode::S_IRUSR | Mode::S_IWUSR).expect("authorization FIFO creates");
        let drain = OpenOptions::new()
            .read(true)
            .write(true)
            .open(&path)
            .expect("authorization FIFO drain opens");
        Self {
            path,
            drain: Some(drain),
        }
    }
}

impl Drop for BlockingAuthorizationFifo {
    fn drop(&mut self) {
        self.drain.take();
        let _ = fs::remove_file(&self.path);
    }
}

async fn exchange_over_carrier<S>(
    carrier: &mut tokio_rustls::client::TlsStream<S>,
    decoder: &mut FrameDecoder,
    stream_id: u32,
    method: &str,
    path: &str,
    headers: &[(String, String)],
    body: &[u8],
) -> std::io::Result<spl_core::http::HttpResponse>
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    let request = spl_core::http::build_request(method, path, headers, body);
    carrier
        .write_all(
            &Frame::new(stream_id, FLAG_OPEN | FLAG_DATA, request.to_vec())
                .encode()
                .expect("request frame"),
        )
        .await?;
    carrier
        .write_all(
            &Frame::new(stream_id, FLAG_CLOSE, Vec::new())
                .encode()
                .expect("close frame"),
        )
        .await?;
    carrier.flush().await?;
    let mut buffer = [0_u8; 4096];
    let mut assembler = ResponseAssembler::new(stream_id);
    loop {
        let read = carrier.read(&mut buffer).await?;
        if read == 0 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::ConnectionAborted,
                "carrier closed",
            ));
        }
        decoder.feed(&buffer[..read]);
        for frame in decoder
            .drain()
            .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))?
        {
            if frame.stream_id == stream_id {
                let output = assembler
                    .feed(&frame.encode().map_err(std::io::Error::other)?)
                    .map_err(std::io::Error::other)?;
                for control in output.pongs.into_iter().chain(output.emit_frames) {
                    carrier.write_all(&control).await?;
                }
                carrier.flush().await?;
                if assembler.is_closed() {
                    return assembler.into_response().map_err(std::io::Error::other);
                }
            }
        }
    }
}

/// Read a stalled stream's frames without returning WINDOW credit, until the
/// server resets it. Raw reads do not make the stream progress: only WINDOW
/// grants return its 1 MiB receive credit.
async fn await_stalled_stream_reset(
    carrier: &mut tokio_rustls::client::TlsStream<tokio::net::TcpStream>,
    decoder: &mut FrameDecoder,
    stream_id: u32,
) {
    let mut buffer = [0_u8; 64 * 1024];
    loop {
        let read = carrier
            .read(&mut buffer)
            .await
            .expect("stalled stream reads");
        assert!(
            read > 0,
            "carrier closed instead of resetting only stream A"
        );
        decoder.feed(&buffer[..read]);
        for frame in decoder.drain().expect("stalled stream frames") {
            if frame.stream_id == stream_id && frame.flags & FLAG_RESET != 0 {
                return;
            }
        }
    }
}

async fn await_stream_reset_code(
    carrier: &mut tokio_rustls::client::TlsStream<tokio::net::TcpStream>,
    decoder: &mut FrameDecoder,
    stream_id: u32,
) -> u8 {
    let mut buffer = [0_u8; 4096];
    loop {
        let read = carrier.read(&mut buffer).await.expect("stream reset reads");
        assert!(read > 0, "carrier closed before stream {stream_id} reset");
        decoder.feed(&buffer[..read]);
        for frame in decoder.drain().expect("stream reset frames") {
            if frame.stream_id == stream_id && frame.flags & FLAG_RESET != 0 {
                return *frame.payload.first().expect("reset reason byte");
            }
        }
    }
}

async fn complete_status_exchange(
    carrier: &mut tokio_rustls::client::TlsStream<tokio::net::TcpStream>,
    decoder: &mut FrameDecoder,
    stream_id: u32,
) -> spl_core::http::HttpResponse {
    let request =
        b"GET /api/system/status HTTP/1.1\r\nhost: spl.local\r\ncontent-length: 0\r\n\r\n";
    carrier
        .write_all(
            &Frame::new(stream_id, FLAG_OPEN | FLAG_DATA, request.to_vec())
                .encode()
                .expect("stream B request frame"),
        )
        .await
        .expect("stream B request writes");
    carrier
        .write_all(
            &Frame::new(stream_id, FLAG_CLOSE, Vec::new())
                .encode()
                .expect("stream B close frame"),
        )
        .await
        .expect("stream B close writes");
    carrier.flush().await.expect("stream B request flushes");

    let mut assembler = ResponseAssembler::new(stream_id);
    let mut buffer = [0_u8; 64 * 1024];
    loop {
        let read = carrier.read(&mut buffer).await.expect("stream B reads");
        assert!(read > 0, "carrier closed before stream B completed");
        decoder.feed(&buffer[..read]);
        for frame in decoder.drain().expect("stream B frames") {
            if frame.stream_id != stream_id {
                continue;
            }
            let output = assembler
                .feed(&frame.encode().expect("routed stream B frame"))
                .expect("stream B response assembly");
            for frame in output.pongs.into_iter().chain(output.emit_frames) {
                carrier.write_all(&frame).await.expect("stream B controls");
            }
            carrier.flush().await.expect("stream B control flushes");
            if assembler.is_closed() {
                return assembler
                    .into_response()
                    .expect("complete stream B response");
            }
        }
    }
}

async fn live_carrier(
    fixture: &Fixture,
    port: u16,
) -> tokio_rustls::client::TlsStream<tokio::net::TcpStream> {
    let tcp = tokio::net::TcpStream::connect((Ipv4Addr::LOCALHOST, port))
        .await
        .expect("one TCP carrier");
    TlsConnector::from(Arc::new(fixture.client_config(0)))
        .connect(
            rustls::pki_types::ServerName::try_from("spl.local").expect("name"),
            tcp,
        )
        .await
        .expect("mTLS carrier")
}

async fn live_certless_carrier(
    port: u16,
) -> std::io::Result<tokio_rustls::client::TlsStream<tokio::net::TcpStream>> {
    let tcp = tokio::net::TcpStream::connect((Ipv4Addr::LOCALHOST, port))
        .await
        .expect("certless TCP carrier");
    certless_carrier(tcp).await
}

async fn certless_carrier<S>(stream: S) -> std::io::Result<tokio_rustls::client::TlsStream<S>>
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    TlsConnector::from(Arc::new(test_client_config(
        &[&rustls::version::TLS13],
        None,
    )))
    .connect(
        rustls::pki_types::ServerName::try_from("spl.local").expect("name"),
        stream,
    )
    .await
}

fn pairing_now() -> i64 {
    SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock")
        .as_secs() as i64
}

fn open_pairing_window(fixture: &Fixture, nonce: &str) {
    let now = pairing_now();
    solstone_core_sol_link::pairing::nonces::NonceStore::new(&fixture.root)
        .add(nonce.into(), "phone".into(), "".into(), false, now)
        .expect("open pairing window");
}

fn foreign_client_config() -> rustls::ClientConfig {
    let foreign_key =
        rcgen::KeyPair::generate_for(&rcgen::PKCS_ECDSA_P256_SHA256).expect("foreign key");
    let foreign_ca_key =
        rcgen::KeyPair::generate_for(&rcgen::PKCS_ECDSA_P256_SHA256).expect("foreign CA key");
    let mut ca_params = rcgen::CertificateParams::default();
    ca_params.is_ca = rcgen::IsCa::Ca(rcgen::BasicConstraints::Constrained(0));
    ca_params.key_usages = vec![
        rcgen::KeyUsagePurpose::KeyCertSign,
        rcgen::KeyUsagePurpose::DigitalSignature,
    ];
    let foreign_ca = ca_params.self_signed(&foreign_ca_key).expect("foreign CA");
    let mut client_params = rcgen::CertificateParams::default();
    client_params.extended_key_usages = vec![rcgen::ExtendedKeyUsagePurpose::ClientAuth];
    let foreign_client = client_params
        .signed_by(&foreign_key, &foreign_ca, &foreign_ca_key)
        .expect("foreign client");
    test_client_config(
        &[&rustls::version::TLS13],
        Some((
            rustls::pki_types::CertificateDer::from(foreign_client.der().to_vec()),
            rustls::pki_types::PrivateKeyDer::Pkcs8(rustls::pki_types::PrivatePkcs8KeyDer::from(
                foreign_key.serialize_der(),
            )),
        )),
    )
}

async fn assert_certless_tls_refused(fixture: &Fixture) {
    let handle = serve(options(fixture, router(fixture.root.clone()), 0))
        .await
        .expect("serve closed window");
    let error = tls_handshake(
        test_client_config(&[&rustls::version::TLS13], None),
        door_port(handle.door_outcome()),
    )
    .await
    .expect_err("closed pairing window requires a client certificate");
    assert!(matches!(
        error.kind(),
        std::io::ErrorKind::InvalidData
            | std::io::ErrorKind::ConnectionAborted
            | std::io::ErrorKind::ConnectionReset
    ));
    handle.shutdown();
}

/// Send part of a declared upload, return all server window grants, then drop
/// the carrier without the request's explicit SPL close. `spl-home` maps that
/// carrier loss to `UnexpectedEof`; only an explicit `ReadEof` is clean EOF.
async fn partial_upload_then_drop(
    carrier: tokio_rustls::client::TlsStream<tokio::net::TcpStream>,
    declared_body_len: usize,
    sent_body_len: usize,
) {
    let head = format!(
        "POST /__door_test/echo HTTP/1.1\r\nhost: spl.local\r\ncontent-length: {declared_body_len}\r\n\r\n"
    );
    partial_request_then_drop(carrier, head, declared_body_len, vec![b'x'; sent_body_len]).await;
}

/// Send valid chunked HTTP framing without its terminal chunk, then lose the
/// carrier. The intended decoded body is 2 MiB while the peer sends 1.5 MiB,
/// well past SPL's initial 1 MiB window.
async fn partial_chunked_upload_then_drop(
    carrier: tokio_rustls::client::TlsStream<tokio::net::TcpStream>,
    intended_body_len: usize,
    sent_body_len: usize,
) {
    const CHUNK_LEN: usize = 256 * 1024;
    assert_eq!(sent_body_len % CHUNK_LEN, 0, "whole HTTP chunks");

    let mut body = Vec::with_capacity(sent_body_len + 128);
    for _ in 0..sent_body_len / CHUNK_LEN {
        body.extend_from_slice(format!("{CHUNK_LEN:x}\r\n").as_bytes());
        body.extend(std::iter::repeat_n(b'x', CHUNK_LEN));
        body.extend_from_slice(b"\r\n");
    }
    let head =
        "POST /__door_test/echo HTTP/1.1\r\nhost: spl.local\r\ntransfer-encoding: chunked\r\n\r\n"
            .to_owned();
    // This length belongs only to WindowedUpload's SPL staging; the HTTP
    // message deliberately has no Content-Length and no terminal chunk.
    let declared_wire_len = body.len() + (intended_body_len - sent_body_len) + 32;
    partial_request_then_drop(carrier, head, declared_wire_len, body).await;
}

async fn partial_request_then_drop(
    mut carrier: tokio_rustls::client::TlsStream<tokio::net::TcpStream>,
    head: String,
    declared_wire_len: usize,
    body: Vec<u8>,
) {
    let stream_id = FrameDialer::default().allocate();
    let sent_body_len = body.len();
    let mut upload = WindowedUpload::new(stream_id, head.as_bytes(), declared_wire_len);
    let mut assembler = ResponseAssembler::new(stream_id);
    let mut decoder = FrameDecoder::new();
    let mut body_offset = 0;

    while upload.emitted_body_len() < sent_body_len {
        let mut wrote = false;
        loop {
            let capacity = upload.body_capacity();
            if capacity > 0 && body_offset < body.len() {
                let end = (body_offset + capacity).min(body.len());
                upload
                    .feed_body(&body[body_offset..end])
                    .expect("partial upload staging");
                body_offset = end;
            }
            let Some(frame) = upload.poll_send().expect("partial upload frame") else {
                break;
            };
            carrier
                .write_all(&frame)
                .await
                .expect("partial upload write");
            wrote = true;
        }
        if wrote {
            carrier.flush().await.expect("partial upload flush");
        }
        if upload.emitted_body_len() == sent_body_len {
            break;
        }

        let mut bytes = [0_u8; 64 * 1024];
        let read = carrier.read(&mut bytes).await.expect("window grant reads");
        assert!(
            read > 0,
            "carrier closed before partial upload reached target"
        );
        decoder.feed(&bytes[..read]);
        for frame in decoder.drain().expect("window grant frames") {
            let output = assembler
                .feed(&frame.encode().expect("routed window frame"))
                .expect("window grant assembly");
            for credit in output.window_grants {
                upload.grant(credit).expect("window credit");
            }
            for frame in output.pongs.into_iter().chain(output.emit_frames) {
                carrier
                    .write_all(&frame)
                    .await
                    .expect("window control write");
            }
        }
        carrier.flush().await.expect("window control flush");
    }
    assert_eq!(upload.emitted_body_len(), sent_body_len);
    drop(carrier);
}

async fn wait_for_echo_observation(
    observations: Arc<Mutex<Vec<EchoObservation>>>,
) -> EchoObservation {
    tokio::time::timeout(Duration::from_secs(10), async move {
        loop {
            if let Some(observation) = observations
                .lock()
                .expect("echo observations lock")
                .first()
                .cloned()
            {
                return observation;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("body handler observed the carrier drop")
}

fn options(fixture: &Fixture, app: Router, door_port: u16) -> ConveyServeOptions {
    ConveyServeOptions {
        journal_root: fixture.root.clone(),
        loopback_port: 0,
        door_port,
        handshake_timeout: Duration::from_secs(2),
        stream_stall_timeout: Duration::from_secs(2),
        router: app,
        carrier_loop_iterations: Arc::new(AtomicU64::new(0)),
        handshake_authorization_read_ticks: Arc::new(AtomicU64::new(0)),
    }
}

async fn join_door(handle: solstone_core_convey_shell::ConveyServeHandle) {
    tokio::time::timeout(Duration::from_secs(10), handle.shutdown_and_join_door())
        .await
        .expect("door drained and journal released");
}

fn door_port(outcome: &DoorOutcome) -> u16 {
    match outcome {
        DoorOutcome::Bound(address) => address.port(),
        other => panic!("door did not bind: {other:?}"),
    }
}

async fn request(
    fixture: &Fixture,
    client: usize,
    port: u16,
    path: &str,
) -> spl_core::http::HttpResponse {
    request_once(
        Arc::new(fixture.client_config(client)),
        "127.0.0.1",
        port,
        "GET",
        path,
        &[],
        &[],
    )
    .await
    .expect("door request")
}

async fn loopback_post(address: SocketAddr, path: &str, body: &[u8]) -> u16 {
    let mut stream = tokio::net::TcpStream::connect(address)
        .await
        .expect("loopback connects");
    let request = format!(
        "POST {path} HTTP/1.1\r\nhost: localhost\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
        body.len()
    );
    stream
        .write_all(request.as_bytes())
        .await
        .expect("request headers write");
    stream.write_all(body).await.expect("request body writes");
    let mut response = Vec::new();
    stream.read_to_end(&mut response).await.expect("response");
    std::str::from_utf8(&response)
        .expect("response is text")
        .split_whitespace()
        .nth(1)
        .expect("status token")
        .parse()
        .expect("status parses")
}

async fn loopback_post_with_body(address: SocketAddr, path: &str, body: &[u8]) -> (u16, String) {
    let mut stream = tokio::net::TcpStream::connect(address)
        .await
        .expect("loopback connects");
    let request = format!(
        "POST {path} HTTP/1.1\r\nhost: localhost\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
        body.len()
    );
    stream
        .write_all(request.as_bytes())
        .await
        .expect("request headers write");
    stream.write_all(body).await.expect("request body writes");
    let mut response = Vec::new();
    stream.read_to_end(&mut response).await.expect("response");
    let text = std::str::from_utf8(&response).expect("response is text");
    let status: u16 = text
        .split_whitespace()
        .nth(1)
        .expect("status token")
        .parse()
        .expect("status parses");
    let body_text = text.split("\r\n\r\n").nth(1).unwrap_or("").to_string();
    (status, body_text)
}

async fn loopback_status(address: SocketAddr) -> std::io::Result<u16> {
    let mut stream = tokio::net::TcpStream::connect(address).await?;
    stream
        .write_all(
            b"GET /api/system/status HTTP/1.1\r\nhost: localhost\r\nconnection: close\r\n\r\n",
        )
        .await?;
    let mut response = Vec::new();
    stream.read_to_end(&mut response).await?;
    std::str::from_utf8(&response)
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))?
        .split_whitespace()
        .nth(1)
        .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidData, "missing status"))?
        .parse()
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))
}

async fn collect_callosum_events(
    listener: tokio::net::UnixListener,
    expected_events: &'static [&'static str],
    expected_count: usize,
) -> Vec<serde_json::Value> {
    let mut events = Vec::with_capacity(expected_count);
    let mut reads = tokio::task::JoinSet::new();
    while events.len() < expected_count {
        tokio::select! {
            accepted = listener.accept() => {
                let (mut stream, _) = accepted.expect("Callosum accepts");
                reads.spawn(async move {
                    let mut line = String::new();
                    stream
                        .read_to_string(&mut line)
                        .await
                        .expect("Callosum line reads");
                    serde_json::from_str::<serde_json::Value>(&line)
                        .expect("Callosum JSON")
                });
            }
            message = reads.join_next(), if !reads.is_empty() => {
                let message = message
                    .expect("Callosum read task")
                    .expect("Callosum read task completes");
                if expected_events
                    .iter()
                    .any(|expected| message["event"] == *expected)
                {
                    events.push(message);
                }
            }
        }
    }
    events
}

async fn loopback_json_request(
    address: SocketAddr,
    method: &str,
    path: &str,
    body: &serde_json::Value,
) -> (u16, Vec<u8>) {
    let body = serde_json::to_vec(body).expect("loopback request JSON");
    let request = format!(
        "{method} {path} HTTP/1.1\r\nhost: localhost\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
        body.len()
    );
    let mut stream = tokio::net::TcpStream::connect(address)
        .await
        .expect("loopback connects");
    stream
        .write_all(request.as_bytes())
        .await
        .expect("request head");
    stream.write_all(&body).await.expect("request body");
    let mut response = Vec::new();
    stream
        .read_to_end(&mut response)
        .await
        .expect("response reads");
    let header_end = response
        .windows(4)
        .position(|window| window == b"\r\n\r\n")
        .expect("HTTP response headers")
        + 4;
    let status = std::str::from_utf8(&response[..header_end])
        .expect("response headers UTF-8")
        .split_whitespace()
        .nth(1)
        .expect("response status")
        .parse()
        .expect("numeric response status");
    (status, response[header_end..].to_vec())
}

async fn mint_from_loopback(
    handle: &solstone_core_convey_shell::ConveyServeHandle,
    label: &str,
) -> serde_json::Value {
    let (status, body) = loopback_json_request(
        handle.loopback_ipv4_addr(),
        "POST",
        "/app/network/pair-start",
        &serde_json::json!({"device_label": label, "same_machine": true}),
    )
    .await;
    assert_eq!(
        status,
        200,
        "pair-start: {}",
        String::from_utf8_lossy(&body)
    );
    serde_json::from_slice(&body).expect("pair-start JSON")
}

async fn mint_relay_from_loopback(
    handle: &solstone_core_convey_shell::ConveyServeHandle,
    label: &str,
) -> serde_json::Value {
    let (status, body) = loopback_json_request(
        handle.loopback_ipv4_addr(),
        "POST",
        "/app/network/pair-start",
        &serde_json::json!({"device_label": label, "same_machine": false}),
    )
    .await;
    assert_eq!(
        status,
        200,
        "relay pair-start: {}",
        String::from_utf8_lossy(&body)
    );
    serde_json::from_slice(&body).expect("relay pair-start JSON")
}

fn configure_relay_pairing(fixture: &Fixture, relay_origin: &str) {
    let config = serde_json::json!({
        "setup": {"completed_at": 1},
        "link": {"posture": "spl", "relay_url": relay_origin},
    });
    fs::write(
        fixture.root.join("config/journal.json"),
        serde_json::to_vec(&config).expect("relay config JSON"),
    )
    .expect("relay config writes");
    let token = fixture.root.join("link/tokens/account.json");
    fs::create_dir_all(token.parent().expect("token parent")).expect("token parent creates");
    fs::write(token, br#"{"service_token":"door-e2e-service-token"}"#)
        .expect("service token writes");
}

fn configure_direct_port(fixture: &Fixture, port: u16) {
    let path = fixture.root.join("config/journal.json");
    let mut config: serde_json::Value =
        serde_json::from_slice(&fs::read(&path).expect("config reads")).expect("config parses");
    let pairing = config
        .as_object_mut()
        .expect("config object")
        .entry("pairing")
        .or_insert_with(|| serde_json::json!({}));
    pairing
        .as_object_mut()
        .expect("pairing object")
        .insert("direct_port".to_owned(), serde_json::json!(port));
    fs::write(
        &path,
        serde_json::to_vec(&config).expect("config serializes"),
    )
    .expect("config writes");
}

fn pairing_snapshot() -> PairingSnapshot {
    PairingSnapshot {
        endpoints: vec![LocalEndpoint {
            ip: Ipv4Addr::new(10, 0, 0, 8).into(),
            scope: EndpointScope::Lan,
        }],
        route_ipv4: Some(Ipv4Addr::new(10, 0, 0, 8)),
    }
}

fn pairing_router(fixture: &Fixture, snapshot: PairingSnapshot) -> Router {
    router(fixture.root.clone()).layer(Extension(snapshot))
}

fn tree_paths(root: &Path) -> Vec<PathBuf> {
    let mut paths = std::fs::read_dir(root)
        .expect("tree reads")
        .map(|entry| entry.expect("tree entry").path())
        .collect::<Vec<_>>();
    paths.sort();
    let mut output = Vec::new();
    for path in paths {
        if path.is_dir() {
            output.extend(tree_paths(&path));
        } else {
            output.push(path);
        }
    }
    output
}

fn csr_pem(_label: &str) -> String {
    let key = rcgen::KeyPair::generate_for(&rcgen::PKCS_ECDSA_P256_SHA256).expect("device key");
    rcgen::CertificateParams::default()
        .serialize_request(&key)
        .expect("device CSR")
        .pem()
        .expect("device CSR PEM")
}

async fn post_pair_over_certless_carrier(
    port: u16,
    token: Option<&str>,
    body: serde_json::Value,
) -> spl_core::http::HttpResponse {
    let mut carrier = live_certless_carrier(port)
        .await
        .expect("certless pairing carrier");
    post_pair_over_certless_stream(&mut carrier, token, body).await
}

async fn post_pair_over_certless_stream<S>(
    carrier: &mut tokio_rustls::client::TlsStream<S>,
    token: Option<&str>,
    body: serde_json::Value,
) -> spl_core::http::HttpResponse
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    let mut decoder = FrameDecoder::new();
    let path = token.map_or_else(
        || spl_core::PAIR_PATH.to_owned(),
        |token| format!("{}?token={token}", spl_core::PAIR_PATH),
    );
    exchange_over_carrier(
        carrier,
        &mut decoder,
        1,
        "POST",
        &path,
        &[("content-type".into(), "application/json".into())],
        &serde_json::to_vec(&body).expect("pair request JSON"),
    )
    .await
    .expect("pair response")
}

const RELAY_TUNNEL_WRITE_MAX: usize = 64 * 1024;

type PairRelaySocket = WebSocketStream<TcpStream>;

/// A test-only relay that brokers one mobile pair-dial into the matching home
/// attach tunnel. It rejects application credentials in URLs, and it binds
/// the tunnel attachment to the registration bearer before upgrading either
/// side into the byte bridge.
struct SinglePairRelay {
    origin: String,
    listener_task: tokio::task::JoinHandle<()>,
}

#[derive(Default)]
struct SinglePairRelayState {
    instance_id: Option<String>,
    windows: HashMap<String, PairRelayWindow>,
    tunnels: HashMap<String, PairRelayTunnel>,
    next_tunnel: u64,
}

struct PairRelayWindow {
    token: String,
    offers: mpsc::UnboundedSender<String>,
}

struct PairRelayTunnel {
    token: String,
    relay_key: String,
    attach: Option<oneshot::Sender<PairRelaySocket>>,
}

enum PairRelayConnection {
    Registration {
        relay_key: String,
        token: String,
    },
    PairDial {
        relay_key: String,
    },
    TunnelAttach {
        attach: oneshot::Sender<PairRelaySocket>,
    },
}

impl SinglePairRelay {
    #[allow(dead_code)]
    async fn bind() -> Self {
        Self::bind_with_instance(None).await
    }

    async fn bind_for_instance(instance_id: &str) -> Self {
        Self::bind_with_instance(Some(instance_id.to_string())).await
    }

    async fn bind_with_instance(instance_id: Option<String>) -> Self {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
            .await
            .expect("pair relay listener binds");
        let origin = format!(
            "http://{}",
            listener.local_addr().expect("pair relay listener address")
        );
        let state = Arc::new(Mutex::new(SinglePairRelayState {
            instance_id,
            ..Default::default()
        }));
        let listener_state = Arc::clone(&state);
        let listener_task = tokio::spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                let state = Arc::clone(&listener_state);
                std::mem::drop(tokio::spawn(async move {
                    serve_single_pair_relay_connection(stream, state).await;
                }));
            }
        });
        Self {
            origin,
            listener_task,
        }
    }

    fn origin(&self) -> &str {
        &self.origin
    }
}

impl Drop for SinglePairRelay {
    fn drop(&mut self) {
        self.listener_task.abort();
    }
}

#[allow(clippy::result_large_err)]
async fn serve_single_pair_relay_connection(
    mut stream: TcpStream,
    state: Arc<Mutex<SinglePairRelayState>>,
) {
    if is_pair_relay_enroll_request(&stream).await {
        serve_pair_relay_enroll(&mut stream, &state).await;
        return;
    }
    let accepted = Arc::new(Mutex::new(None));
    let accepted_for_callback = Arc::clone(&accepted);
    let state_for_callback = Arc::clone(&state);
    let websocket = accept_hdr_async(stream, move |request: &ServerRequest, response| {
        match inspect_single_pair_relay_request(request, &state_for_callback) {
            Ok(connection) => {
                *lock_pair_relay(&accepted_for_callback) = Some(connection);
                Ok(response)
            }
            Err(status) => Err(pair_relay_rejection(status)),
        }
    })
    .await;
    let Ok(websocket) = websocket else {
        return;
    };
    let Some(accepted) = lock_pair_relay(&accepted).take() else {
        return;
    };

    match accepted {
        PairRelayConnection::Registration { relay_key, token } => {
            let (offers, receiver) = mpsc::unbounded_channel();
            lock_pair_relay(&state)
                .windows
                .insert(relay_key.clone(), PairRelayWindow { token, offers });
            serve_single_pair_relay_registration(websocket, receiver).await;
            lock_pair_relay(&state).windows.remove(&relay_key);
        }
        PairRelayConnection::PairDial { relay_key } => {
            serve_single_pair_dial(websocket, state, &relay_key).await;
        }
        PairRelayConnection::TunnelAttach { attach } => {
            let _ = attach.send(websocket);
        }
    }
}

fn make_door_e2e_jwt(iss: &str, instance_id: &str, iat: i64, exp: i64) -> (String, String) {
    let header = "eyJhbGciOiJub25lIiwidHlwIjoiSldUIn0";
    let payload = serde_json::json!({
        "iss": iss,
        "sub": format!("instance:{instance_id}"),
        "aud": "spl-relay",
        "scope": "session.dial",
        "ver": 2,
        "instance_id": instance_id,
        "iat": iat,
        "exp": exp,
        "jti": "jti-door-e2e-test",
    });
    let payload_str = serde_json::to_string(&payload).unwrap();
    const CHARS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let bytes = payload_str.as_bytes();
    let mut payload_b64 = String::new();
    for chunk in bytes.chunks(3) {
        let mut b = (chunk[0] as u32) << 16;
        if chunk.len() > 1 {
            b |= (chunk[1] as u32) << 8;
        }
        if chunk.len() > 2 {
            b |= chunk[2] as u32;
        }
        payload_b64.push(CHARS[((b >> 18) & 0x3F) as usize] as char);
        payload_b64.push(CHARS[((b >> 12) & 0x3F) as usize] as char);
        if chunk.len() > 1 {
            payload_b64.push(CHARS[((b >> 6) & 0x3F) as usize] as char);
        }
        if chunk.len() > 2 {
            payload_b64.push(CHARS[(b & 0x3F) as usize] as char);
        }
    }
    let token = format!("{header}.{payload_b64}.sig");
    let exp_dt = time::OffsetDateTime::from_unix_timestamp(exp).unwrap();
    let expires_at = exp_dt
        .format(&time::format_description::well_known::Rfc3339)
        .unwrap();
    (token, expires_at)
}

async fn is_pair_relay_enroll_request(stream: &TcpStream) -> bool {
    tokio::time::timeout(Duration::from_secs(1), async {
        let mut preview = [0_u8; 256];
        loop {
            let count = stream.peek(&mut preview).await.ok()?;
            if count == 0 {
                return None;
            }
            if let Some(line_end) = preview[..count].windows(2).position(|item| item == b"\r\n") {
                let line = &preview[..line_end];
                return Some(
                    line.starts_with(b"POST /enroll/device HTTP/")
                        || line.starts_with(b"POST /token/access HTTP/"),
                );
            }
            if count == preview.len() {
                return Some(false);
            }
            tokio::task::yield_now().await;
        }
    })
    .await
    .ok()
    .flatten()
    .unwrap_or(false)
}

async fn serve_pair_relay_enroll(stream: &mut TcpStream, state: &Arc<Mutex<SinglePairRelayState>>) {
    let mut request = Vec::new();
    let mut header_end = None;
    let mut content_length = None;
    let mut buffer = [0_u8; 1024];
    while request.len() < 64 * 1024 {
        let Ok(count) = stream.read(&mut buffer).await else {
            return;
        };
        if count == 0 {
            return;
        }
        request.extend_from_slice(&buffer[..count]);
        if header_end.is_none()
            && let Some(offset) = request.windows(4).position(|item| item == b"\r\n\r\n")
        {
            let end = offset + 4;
            header_end = Some(end);
            content_length = std::str::from_utf8(&request[..offset])
                .ok()
                .and_then(|headers| {
                    headers.lines().find_map(|line| {
                        let (name, value) = line.split_once(':')?;
                        name.eq_ignore_ascii_case("content-length")
                            .then(|| value.trim().parse::<usize>().ok())
                            .flatten()
                    })
                });
        }
        if header_end.is_some_and(|end| request.len() >= end + content_length.unwrap_or(0)) {
            break;
        }
    }

    let instance_id = header_end
        .and_then(|end| {
            let body_bytes = &request[end..];
            let v: serde_json::Value = serde_json::from_slice(body_bytes).ok()?;
            v.get("instance_id")?.as_str().map(String::from)
        })
        .or_else(|| lock_pair_relay(state).instance_id.clone())
        .unwrap_or_else(|| "test-instance".to_string());

    let now = time::OffsetDateTime::now_utc().unix_timestamp();
    let exp = now + 3600;
    let (device_token, expires_at) = make_door_e2e_jwt(
        solstone_core_spl::relay_access::DEFAULT_RELAY_ISSUER,
        &instance_id,
        now,
        exp,
    );
    let body = serde_json::to_vec(&serde_json::json!({
        "protocol_version": 2,
        "device_token": device_token,
        "expires_at": expires_at,
    }))
    .expect("json");
    let response = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    if stream.write_all(response.as_bytes()).await.is_ok() {
        let _ = stream.write_all(&body).await;
        let _ = stream.shutdown().await;
    }
}

fn inspect_single_pair_relay_request(
    request: &ServerRequest,
    state: &Arc<Mutex<SinglePairRelayState>>,
) -> Result<PairRelayConnection, WsStatusCode> {
    match request.uri().path() {
        "/session/pair-window" => inspect_pair_window_registration(request),
        "/session/pair-dial" => inspect_pair_dial(request, state),
        path if path.starts_with("/tunnel/") => inspect_pair_tunnel_attach(request, state),
        _ => Err(WsStatusCode::NOT_FOUND),
    }
}

fn inspect_pair_window_registration(
    request: &ServerRequest,
) -> Result<PairRelayConnection, WsStatusCode> {
    let Some(token) = pair_relay_bearer(request) else {
        return Err(WsStatusCode::UNAUTHORIZED);
    };
    let Some(relay_key) = pair_relay_header(request, "sec-pair-key") else {
        return Err(WsStatusCode::BAD_REQUEST);
    };
    if request.uri().query().is_some() {
        return Err(WsStatusCode::BAD_REQUEST);
    }
    Ok(PairRelayConnection::Registration { relay_key, token })
}

fn inspect_pair_dial(
    request: &ServerRequest,
    state: &Arc<Mutex<SinglePairRelayState>>,
) -> Result<PairRelayConnection, WsStatusCode> {
    let Some(relay_key) = pair_relay_header(request, "sec-pair-key") else {
        return Err(WsStatusCode::BAD_REQUEST);
    };
    if request.uri().query().is_some() || request.headers().contains_key(AUTHORIZATION) {
        return Err(WsStatusCode::BAD_REQUEST);
    }
    if !lock_pair_relay(state).windows.contains_key(&relay_key) {
        return Err(WsStatusCode::UNAUTHORIZED);
    }
    Ok(PairRelayConnection::PairDial { relay_key })
}

fn inspect_pair_tunnel_attach(
    request: &ServerRequest,
    state: &Arc<Mutex<SinglePairRelayState>>,
) -> Result<PairRelayConnection, WsStatusCode> {
    let Some(token) = pair_relay_bearer(request) else {
        return Err(WsStatusCode::UNAUTHORIZED);
    };
    let Some(tunnel_id) = request.uri().path().strip_prefix("/tunnel/") else {
        return Err(WsStatusCode::NOT_FOUND);
    };
    let Some(relay_key) = pair_relay_header(request, "sec-pair-key") else {
        return Err(WsStatusCode::BAD_REQUEST);
    };
    if request.uri().query().is_some() || tunnel_id.is_empty() {
        return Err(WsStatusCode::BAD_REQUEST);
    }
    let mut state = lock_pair_relay(state);
    let Some(tunnel) = state.tunnels.get_mut(tunnel_id) else {
        return Err(WsStatusCode::NOT_FOUND);
    };
    if tunnel.token != token {
        return Err(WsStatusCode::FORBIDDEN);
    }
    if tunnel.relay_key != relay_key {
        return Err(WsStatusCode::FORBIDDEN);
    }
    let Some(attach) = tunnel.attach.take() else {
        return Err(WsStatusCode::UNAUTHORIZED);
    };
    Ok(PairRelayConnection::TunnelAttach { attach })
}

fn pair_relay_bearer(request: &ServerRequest) -> Option<String> {
    request
        .headers()
        .get(AUTHORIZATION)?
        .to_str()
        .ok()?
        .strip_prefix("Bearer ")
        .filter(|token| !token.is_empty())
        .map(str::to_owned)
}

fn pair_relay_header(request: &ServerRequest, name: &str) -> Option<String> {
    request
        .headers()
        .get(name)?
        .to_str()
        .ok()
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

fn pair_relay_rejection(
    status: WsStatusCode,
) -> tokio_tungstenite::tungstenite::handshake::server::ErrorResponse {
    tokio_tungstenite::tungstenite::http::Response::builder()
        .status(status)
        .body(Some("pair relay rejected".to_owned()))
        .expect("pair relay rejection response")
}

async fn serve_single_pair_relay_registration(
    mut websocket: PairRelaySocket,
    mut offers: mpsc::UnboundedReceiver<String>,
) {
    loop {
        tokio::select! {
            Some(tunnel_id) = offers.recv() => {
                let control = format!(r#"{{"type":"incoming","tunnel_id":"{tunnel_id}"}}"#);
                if websocket.send(Message::Text(control.into())).await.is_err() {
                    return;
                }
            }
            message = websocket.next() => match message {
                Some(Ok(Message::Close(_))) | Some(Err(_)) | None => return,
                Some(Ok(Message::Ping(payload))) => {
                    if websocket.send(Message::Pong(payload)).await.is_err() {
                        return;
                    }
                }
                Some(Ok(Message::Binary(_) | Message::Text(_) | Message::Pong(_) | Message::Frame(_))) => {}
            },
        }
    }
}

async fn serve_single_pair_dial(
    websocket: PairRelaySocket,
    state: Arc<Mutex<SinglePairRelayState>>,
    relay_key: &str,
) {
    let receiver = {
        let mut state = lock_pair_relay(&state);
        let Some(window) = state.windows.get(relay_key) else {
            return;
        };
        let token = window.token.clone();
        let offers = window.offers.clone();
        let tunnel_id = format!("door-e2e-pair-window-{}", state.next_tunnel);
        state.next_tunnel += 1;
        let (attach, receiver) = oneshot::channel();
        state.tunnels.insert(
            tunnel_id.clone(),
            PairRelayTunnel {
                token,
                relay_key: relay_key.to_owned(),
                attach: Some(attach),
            },
        );
        if offers.send(tunnel_id.clone()).is_err() {
            state.tunnels.remove(&tunnel_id);
            return;
        }
        (tunnel_id, receiver)
    };
    let (tunnel_id, receiver) = receiver;
    let Ok(attach) = receiver.await else {
        return;
    };
    bridge_pair_relay_sockets(websocket, attach).await;
    lock_pair_relay(&state).tunnels.remove(&tunnel_id);
}

async fn bridge_pair_relay_sockets(mobile: PairRelaySocket, home: PairRelaySocket) {
    let (mobile_side, home_side) = tokio::io::duplex(2 * 1024 * 1024);
    tokio::select! {
        _ = pump_pair_relay_socket(mobile, mobile_side) => {}
        _ = pump_pair_relay_socket(home, home_side) => {}
    }
}

async fn pump_pair_relay_socket(
    websocket: PairRelaySocket,
    stream: tokio::io::DuplexStream,
) -> io::Result<()> {
    let (mut websocket_sink, mut websocket_stream) = websocket.split();
    let (mut stream_reader, mut stream_writer) = tokio::io::split(stream);
    let to_stream = async move {
        while let Some(message) = websocket_stream.next().await {
            match message.map_err(|_| io::Error::other("pair relay websocket receive failed"))? {
                Message::Binary(bytes) => {
                    stream_writer.write_all(&bytes).await?;
                    stream_writer.flush().await?;
                }
                Message::Close(_) => {
                    let _ = stream_writer.shutdown().await;
                    return Ok(());
                }
                Message::Ping(_) | Message::Pong(_) => {}
                Message::Text(_) | Message::Frame(_) => {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "pair relay received a non-binary tunnel message",
                    ));
                }
            }
        }
        Ok(())
    };
    let to_websocket = async move {
        let mut buffer = [0_u8; RELAY_TUNNEL_WRITE_MAX];
        loop {
            let count = stream_reader.read(&mut buffer).await?;
            if count == 0 {
                let _ = websocket_sink.close().await;
                return Ok(());
            }
            websocket_sink
                .send(Message::Binary(buffer[..count].to_vec().into()))
                .await
                .map_err(|_| io::Error::other("pair relay websocket send failed"))?;
        }
    };
    tokio::select! {
        result = to_stream => result,
        result = to_websocket => result,
    }
}

fn lock_pair_relay<T>(value: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    value
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// WebSocket binary frames exposed as the raw stream the pairing TLS ceremony
/// already uses. This is test-only outer-transport plumbing; the ceremony
/// itself continues through `post_pair_over_certless_stream` above.
struct RelayByteStream<S> {
    socket: WebSocketStream<S>,
    read_tail: Vec<u8>,
    read_pos: usize,
}

impl<S> RelayByteStream<S> {
    fn new(socket: WebSocketStream<S>) -> Self {
        Self {
            socket,
            read_tail: Vec::new(),
            read_pos: 0,
        }
    }

    fn copy_tail(&mut self, buffer: &mut ReadBuf<'_>) -> bool {
        if self.read_pos >= self.read_tail.len() {
            self.read_tail.clear();
            self.read_pos = 0;
            return false;
        }
        let count = buffer
            .remaining()
            .min(self.read_tail.len().saturating_sub(self.read_pos));
        if count == 0 {
            return true;
        }
        buffer.put_slice(&self.read_tail[self.read_pos..self.read_pos + count]);
        self.read_pos += count;
        if self.read_pos == self.read_tail.len() {
            self.read_tail.clear();
            self.read_pos = 0;
        }
        true
    }
}

impl<S> AsyncRead for RelayByteStream<S>
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    fn poll_read(
        mut self: Pin<&mut Self>,
        context: &mut Context<'_>,
        buffer: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        if buffer.remaining() == 0 || self.copy_tail(buffer) {
            return Poll::Ready(Ok(()));
        }
        loop {
            match Stream::poll_next(Pin::new(&mut self.socket), context) {
                Poll::Ready(Some(Ok(Message::Binary(bytes)))) => {
                    if bytes.is_empty() {
                        continue;
                    }
                    self.read_tail = bytes.to_vec();
                    self.read_pos = 0;
                    let _ = self.copy_tail(buffer);
                    return Poll::Ready(Ok(()));
                }
                Poll::Ready(Some(Ok(Message::Ping(_) | Message::Pong(_)))) => continue,
                Poll::Ready(Some(Ok(Message::Close(_))) | None) => return Poll::Ready(Ok(())),
                Poll::Ready(Some(Ok(Message::Text(_) | Message::Frame(_)))) => {
                    return Poll::Ready(Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "unexpected pair relay websocket message",
                    )));
                }
                Poll::Ready(Some(Err(_))) => {
                    return Poll::Ready(Err(io::Error::new(
                        io::ErrorKind::BrokenPipe,
                        "pair relay websocket read failed",
                    )));
                }
                Poll::Pending => return Poll::Pending,
            }
        }
    }
}

impl<S> AsyncWrite for RelayByteStream<S>
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    fn poll_write(
        mut self: Pin<&mut Self>,
        context: &mut Context<'_>,
        buffer: &[u8],
    ) -> Poll<io::Result<usize>> {
        if buffer.is_empty() {
            return Poll::Ready(Ok(0));
        }
        let mut socket = Pin::new(&mut self.socket);
        match Sink::poll_ready(socket.as_mut(), context) {
            Poll::Ready(Ok(())) => {
                let count = buffer.len().min(RELAY_TUNNEL_WRITE_MAX);
                Sink::start_send(socket, Message::Binary(buffer[..count].to_vec().into()))
                    .map_or_else(
                        |_| {
                            Poll::Ready(Err(io::Error::new(
                                io::ErrorKind::BrokenPipe,
                                "pair relay websocket write failed",
                            )))
                        },
                        |_| Poll::Ready(Ok(count)),
                    )
            }
            Poll::Ready(Err(_)) => Poll::Ready(Err(io::Error::new(
                io::ErrorKind::BrokenPipe,
                "pair relay websocket not ready",
            ))),
            Poll::Pending => Poll::Pending,
        }
    }

    fn poll_flush(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<io::Result<()>> {
        Sink::poll_flush(Pin::new(&mut self.socket), context).map_err(|_| {
            io::Error::new(
                io::ErrorKind::BrokenPipe,
                "pair relay websocket flush failed",
            )
        })
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<io::Result<()>> {
        Sink::poll_close(Pin::new(&mut self.socket), context).map_err(|_| {
            io::Error::new(
                io::ErrorKind::BrokenPipe,
                "pair relay websocket close failed",
            )
        })
    }
}

async fn fake_mobile_pair_dial(
    relay_origin: &str,
    relay_key: &str,
) -> RelayByteStream<MaybeTlsStream<TcpStream>> {
    let url = spl_core::relay::pair_dial_url(relay_origin).expect("pair dial URL");
    let mut request = url.into_client_request().expect("pair dial request");
    request.headers_mut().insert(
        "sec-pair-key",
        HeaderValue::from_str(relay_key).expect("relay key header"),
    );
    let (socket, _) = connect_async(request).await.expect("mobile pair dial");
    RelayByteStream::new(socket)
}

fn relay_key_hex(secret: &[u8; 8]) -> String {
    let bytes = spl_core::relay_window::derive_rk(secret);
    let mut value = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        use std::fmt::Write;
        write!(&mut value, "{byte:02x}").expect("hex string writes");
    }
    value
}

fn relay_key_from_pair_link(pair_link: &str, relay_origin: &str) -> String {
    match spl_core::pairlink::parse(pair_link).expect("relay pair link parses") {
        spl_core::pairlink::ParsedPairLink::Relay(link) => {
            assert_eq!(link.relay_origin, relay_origin);
            relay_key_hex(&link.s)
        }
        spl_core::pairlink::ParsedPairLink::Direct(_) => {
            panic!("SPL off-machine mint must emit a v06 relay link")
        }
    }
}

async fn two_pair_requests_on_one_carrier(
    carrier: &mut tokio_rustls::client::TlsStream<tokio::net::TcpStream>,
    nonce: &str,
) -> Vec<spl_core::http::HttpResponse> {
    let mut decoder = FrameDecoder::new();
    // Admit both streams before either ceremony consumes the nonce. A response
    // on the following stream acknowledges their preceding OPEN frames.
    for stream_id in [1, 3] {
        carrier
            .write_all(
                &Frame::new(stream_id, FLAG_OPEN, Vec::new())
                    .encode()
                    .expect("admitted stream"),
            )
            .await
            .expect("stream opens");
    }
    let probe = exchange_over_carrier(
        carrier,
        &mut decoder,
        5,
        "GET",
        spl_core::PAIR_PATH,
        &[],
        &[],
    )
    .await
    .expect("stream admission probe");
    assert_eq!(probe.status, 403);
    assert_eq!(probe.body, b"pairing tunnel may only use /app/network/pair");
    for stream_id in [1, 3] {
        let body = serde_json::to_vec(&serde_json::json!({
            "csr": csr_pem("concurrent"),
            "device_label": "concurrent",
        }))
        .expect("pair body");
        let request = spl_core::http::build_request(
            "POST",
            &format!("{}?token={nonce}", spl_core::PAIR_PATH),
            &[("content-type".to_owned(), "application/json".to_owned())],
            &body,
        );
        carrier
            .write_all(
                &Frame::new(stream_id, FLAG_DATA, request.to_vec())
                    .encode()
                    .expect("open frame"),
            )
            .await
            .expect("request writes");
        carrier
            .write_all(
                &Frame::new(stream_id, FLAG_CLOSE, Vec::new())
                    .encode()
                    .expect("close frame"),
            )
            .await
            .expect("request close writes");
    }
    carrier.flush().await.expect("concurrent request flush");
    let mut assemblers = std::collections::BTreeMap::from([
        (1_u32, ResponseAssembler::new(1)),
        (3_u32, ResponseAssembler::new(3)),
    ]);
    let mut responses = Vec::new();
    let mut bytes = [0_u8; 4096];
    while responses.len() < 2 {
        let read = carrier.read(&mut bytes).await.expect("response reads");
        assert!(
            read > 0,
            "carrier stays open until concurrent responses finish"
        );
        decoder.feed(&bytes[..read]);
        for frame in decoder.drain().expect("response frames") {
            let Some(assembler) = assemblers.get_mut(&frame.stream_id) else {
                continue;
            };
            let output = assembler
                .feed(&frame.encode().expect("response frame"))
                .expect("response assembly");
            for control in output.pongs.into_iter().chain(output.emit_frames) {
                carrier
                    .write_all(&control)
                    .await
                    .expect("response controls");
            }
            carrier.flush().await.expect("response control flush");
            if assembler.is_closed() {
                let assembler = assemblers
                    .remove(&frame.stream_id)
                    .expect("completed assembler");
                responses.push(assembler.into_response().expect("response"));
            }
        }
    }
    responses
}

async fn request_result(
    fixture: &Fixture,
    client: usize,
    port: u16,
) -> Result<spl_core::http::HttpResponse, spl_transport::TransportError> {
    request_once(
        Arc::new(fixture.client_config(client)),
        "127.0.0.1",
        port,
        "GET",
        "/api/system/status",
        &[],
        &[],
    )
    .await
}

#[derive(Debug, PartialEq, Eq)]
enum DoorConnectionOutcome {
    TcpRefused,
    AcceptedThenAlert,
    AcceptedThenTimeout,
}

async fn door_connection_outcome(fixture: &Fixture, port: u16) -> DoorConnectionOutcome {
    match tokio::time::timeout(Duration::from_secs(3), async {
        let stream = match tokio::net::TcpStream::connect((Ipv4Addr::LOCALHOST, port)).await {
            Ok(stream) => stream,
            Err(_) => return DoorConnectionOutcome::TcpRefused,
        };
        let mut stream = match TlsConnector::from(Arc::new(fixture.client_config(0)))
            .connect(
                rustls::pki_types::ServerName::try_from("spl.local").expect("server name"),
                stream,
            )
            .await
        {
            Ok(stream) => stream,
            Err(_) => return DoorConnectionOutcome::AcceptedThenAlert,
        };
        let mut byte = [0_u8; 1];
        match tokio::time::timeout(Duration::from_secs(1), stream.read(&mut byte)).await {
            Ok(Err(_)) | Ok(Ok(0)) => DoorConnectionOutcome::AcceptedThenAlert,
            Ok(Ok(_)) | Err(_) => DoorConnectionOutcome::AcceptedThenTimeout,
        }
    })
    .await
    {
        Ok(outcome) => outcome,
        Err(_) => DoorConnectionOutcome::AcceptedThenTimeout,
    }
}

async fn fresh_door_connection_is_refused(fixture: &Fixture, port: u16) -> bool {
    match tokio::time::timeout(Duration::from_secs(3), async {
        match tokio::net::TcpStream::connect((Ipv4Addr::LOCALHOST, port)).await {
            Err(_) => true,
            Ok(stream) => match TlsConnector::from(Arc::new(fixture.client_config(0)))
                .connect(
                    rustls::pki_types::ServerName::try_from("spl.local").expect("server name"),
                    stream,
                )
                .await
            {
                Err(_) => true,
                Ok(mut stream) => {
                    let mut byte = [0_u8; 1];
                    matches!(
                        tokio::time::timeout(Duration::from_secs(1), stream.read(&mut byte)).await,
                        Ok(Err(_)) | Ok(Ok(0))
                    )
                }
            },
        }
    })
    .await
    {
        Ok(refused) => refused,
        Err(_) => panic!("fresh door connection timed out after shutdown"),
    }
}

#[test]
fn ac3_serve_accepts_only_the_prebuilt_router() {
    // `__door_test/basis` and the test-crate body-echo route are the only test
    // surfaces. The body-echo route is AC3's permitted exception, and both
    // live in this integration-test crate, stronger than a feature-gated route.
    let source = include_str!("../src/lib.rs");
    let serve = source
        .split("pub async fn serve")
        .nth(1)
        .expect("serve entry exists")
        .split("async fn serve_loopback")
        .next()
        .expect("serve body ends");
    assert!(!serve.contains("router("));
    assert!(!serve.contains("solstone_core_sol_link::http::router"));
    assert_eq!(source.matches("pub async fn serve").count(), 1);
    assert!(serve.contains("ConveyServeHandle {"));
}

fn ledger_posture(fixture: &Fixture) -> AuthorizedClientsRead {
    AuthorizationLedger::new(&fixture.root).read_state()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn embedded_door_returns_complete_original_beyond_initial_window() {
    let fixture = Fixture::established(1);
    let path = fixture
        .root
        .join("chronicle/20261024/device_long_audio/120000_120/audio.wav");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let original: Vec<u8> = (0..3_840_044).map(|index| (index % 251) as u8).collect();
    fs::write(&path, &original).unwrap();
    let handle = solstone_core_convey_shell::bind_embedded_device_door(
        fixture.root.clone(),
        std::net::SocketAddrV4::new(Ipv4Addr::LOCALHOST, 0),
        None,
    )
    .await
    .expect("embedded door");
    let address = handle.live_door_addr().expect("established door");
    let uri = "/app/transcripts/api/serve_file/20261024/device_long_audio/120000_120/audio.wav";
    let owner = handle
        .request_owner(
            axum::http::Request::builder()
                .uri(uri)
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await;
    assert_eq!(owner.status(), StatusCode::OK);
    assert_eq!(
        axum::body::to_bytes(owner.into_body(), original.len())
            .await
            .unwrap(),
        original
    );
    let range = request_once(
        Arc::new(fixture.client_config(0)),
        "127.0.0.1",
        address.port(),
        "GET",
        uri,
        &[("Range".into(), "bytes=0-262143".into())],
        &[],
    )
    .await
    .expect("bounded range control");
    assert_eq!(range.status, 206);
    assert_eq!(range.body, original[..262_144]);
    let full = tokio::time::timeout(
        Duration::from_secs(15),
        request_once(
            Arc::new(fixture.client_config(0)),
            "127.0.0.1",
            address.port(),
            "GET",
            uri,
            &[],
            &[],
        ),
    )
    .await
    .expect("full original read must finish")
    .expect("full original response");
    assert_eq!(full.status, 200);
    assert_eq!(full.body, original);
    handle.shutdown();
}

#[tokio::test]
async fn embedded_door_composes_production_auth_and_refuses_replaced_root() {
    let fixture = Fixture::established(1);
    let handle = solstone_core_convey_shell::bind_embedded_device_door(
        fixture.root.clone(),
        std::net::SocketAddrV4::new(Ipv4Addr::LOCALHOST, 0),
        None,
    )
    .await
    .expect("embedded door");
    let address = handle.live_door_addr().expect("established door");
    assert_eq!(address.ip(), Ipv4Addr::LOCALHOST);
    let owner = || {
        axum::http::Request::builder()
            .uri("/api/system/status")
            .body(axum::body::Body::empty())
            .unwrap()
    };
    assert_eq!(handle.request_owner(owner()).await.status(), StatusCode::OK);
    let mut carrier = live_carrier(&fixture, address.port()).await;
    let mut decoder = FrameDecoder::new();
    let mut ids = FrameDialer::default();
    assert_eq!(
        get_over_carrier(&mut carrier, &mut decoder, &mut ids, "/api/system/status")
            .await
            .status,
        200
    );

    // Pairing admission never grants access to journal or unmatched routes.
    open_pairing_window(&fixture, "embedded-window");
    let mut pairing = live_certless_carrier(address.port())
        .await
        .expect("pairing carrier");
    let forbidden = exchange_over_carrier(
        &mut pairing,
        &mut FrameDecoder::new(),
        FrameDialer::default().allocate(),
        "GET",
        "/api/system/status",
        &[],
        &[],
    )
    .await
    .expect("confined response");
    assert_eq!(forbidden.status, 403);

    let original = fixture.root.with_extension("retained");
    fs::rename(&fixture.root, &original).unwrap();
    fs::create_dir(&fixture.root).unwrap();
    assert_eq!(
        handle.request_owner(owner()).await.status(),
        StatusCode::SERVICE_UNAVAILABLE
    );
    assert_eq!(
        get_over_carrier(&mut carrier, &mut decoder, &mut ids, "/api/system/status")
            .await
            .status,
        503
    );
    handle.shutdown();
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert!(
        TcpStream::connect(address).await.is_err(),
        "shutdown closes listener"
    );
    fs::remove_dir(&fixture.root).unwrap_or_else(|error| {
        panic!(
            "replacement root cleanup: {error}; entries: {:?}",
            tree(&fixture.root)
        );
    });
    fs::rename(&original, &fixture.root).unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn recovery_reloads_restored_identity_and_policy_and_retires_old_loopback_carriers() {
    use solstone_core_convey_shell::recovery_drain::{
        relinquish_admitted_work, resume_after_whole_journal_restore,
    };
    use solstone_core_journal_io::whole_journal_restore::{
        WholeJournalRestoreSource, clear_whole_journal_restore, publish_whole_journal_restore,
    };

    for replace_identity in [false, true] {
        let fixture = Fixture::established(2);
        let restored = Fixture::established(2);
        restored.remove_authorization(1);
        let source_files = [
            "link/ca/cert.pem",
            "link/ca/private.pem",
            "link/state.json",
            "link/authorized_clients.json",
        ];
        let source_before: Vec<_> = source_files
            .iter()
            .map(|name| fs::read(restored.root.join(name)).unwrap())
            .collect();
        let handle = solstone_core_convey_shell::bind_embedded_device_door(
            fixture.root.clone(),
            std::net::SocketAddrV4::new(Ipv4Addr::LOCALHOST, 0),
            None,
        )
        .await
        .unwrap();
        let address = handle.live_door_addr().unwrap();
        let mut old_carrier = live_carrier(&fixture, address.port()).await;
        let mut decoder = FrameDecoder::new();
        let mut ids = FrameDialer::default();
        assert_eq!(
            get_over_carrier(
                &mut old_carrier,
                &mut decoder,
                &mut ids,
                "/api/system/status"
            )
            .await
            .status,
            200
        );
        let record = publish_whole_journal_restore(
            &fixture.root,
            &WholeJournalRestoreSource::Byo {
                repository: "synthetic-door-recovery".into(),
                backend: "s3".into(),
            },
            &"a".repeat(64),
            "/journal",
        )
        .unwrap();
        let target = fixture.root.clone();
        tokio::task::spawn_blocking(move || relinquish_admitted_work(&target))
            .await
            .unwrap()
            .unwrap();
        assert!(handle.live_door_addr().is_none());
        let old_request = tokio::time::timeout(
            Duration::from_secs(2),
            exchange_over_carrier(
                &mut old_carrier,
                &mut decoder,
                ids.allocate(),
                "GET",
                "/api/system/status",
                &[],
                &[],
            ),
        )
        .await
        .expect("retired loopback carrier closes promptly");
        assert!(
            old_request.is_err(),
            "old carrier cannot survive recovery pause"
        );

        if replace_identity {
            // The restored snapshot predates device generations.
            #[cfg(feature = "spl2")]
            fs::remove_file(fixture.root.join("link/spl2.json")).unwrap();
            for name in source_files {
                fs::copy(restored.root.join(name), fixture.root.join(name)).unwrap();
            }
        }
        clear_whole_journal_restore(&fixture.root, &record).unwrap();
        let target = fixture.root.clone();
        tokio::task::spawn_blocking(move || resume_after_whole_journal_restore(&target))
            .await
            .unwrap();
        assert_eq!(handle.live_door_addr(), Some(address));
        let current = if replace_identity {
            &restored
        } else {
            &fixture
        };
        let response = request_once(
            Arc::new(current.client_config(0)),
            "127.0.0.1",
            address.port(),
            "GET",
            "/api/system/status",
            &[],
            &[],
        )
        .await
        .unwrap();
        assert_eq!(response.status, 200);
        let config: serde_json::Value =
            serde_json::from_slice(&fs::read(fixture.root.join("config/journal.json")).unwrap())
                .unwrap();
        assert_eq!(config["pairing"]["direct_port"], address.port());
        if replace_identity {
            for (authority, index) in [(&fixture, 0), (&restored, 1)] {
                let refused = request_once(
                    Arc::new(authority.client_config(index)),
                    "127.0.0.1",
                    address.port(),
                    "GET",
                    "/api/system/status",
                    &[],
                    &[],
                )
                .await;
                assert!(
                    refused.is_err(),
                    "restored identity and ledger govern admission"
                );
            }
        }
        for (name, before) in source_files.iter().zip(source_before) {
            assert_eq!(fs::read(restored.root.join(name)).unwrap(), before);
        }
        let mut stopping_carrier = live_carrier(current, address.port()).await;
        let mut stopping_decoder = FrameDecoder::new();
        let mut stopping_ids = FrameDialer::default();
        assert_eq!(
            get_over_carrier(
                &mut stopping_carrier,
                &mut stopping_decoder,
                &mut stopping_ids,
                "/api/system/status",
            )
            .await
            .status,
            200
        );
        handle.shutdown_and_wait().await;
        assert!(
            tokio::time::timeout(
                Duration::from_secs(2),
                exchange_over_carrier(
                    &mut stopping_carrier,
                    &mut stopping_decoder,
                    stopping_ids.allocate(),
                    "GET",
                    "/api/system/status",
                    &[],
                    &[],
                ),
            )
            .await
            .expect("joined Stop closes the live carrier")
            .is_err()
        );
        assert!(TcpStream::connect(address).await.is_err());
    }
}

#[tokio::test]
async fn ac1_carrier_loop_counter_advances() {
    let fixture = Fixture::established(1);
    let carrier_loop_iterations = Arc::new(AtomicU64::new(0));
    let handle = serve(ConveyServeOptions {
        journal_root: fixture.root.clone(),
        loopback_port: 0,
        door_port: 0,
        handshake_timeout: Duration::from_secs(2),
        stream_stall_timeout: Duration::from_secs(2),
        router: router(fixture.root.clone()),
        carrier_loop_iterations: carrier_loop_iterations.clone(),
        handshake_authorization_read_ticks: Arc::new(AtomicU64::new(0)),
    })
    .await
    .expect("serve");
    let mut carrier = live_carrier(&fixture, door_port(handle.door_outcome())).await;
    let mut decoder = FrameDecoder::new();
    let mut ids = FrameDialer::default();
    exchange_over_carrier(
        &mut carrier,
        &mut decoder,
        ids.allocate(),
        "GET",
        "/api/system/status",
        &[],
        &[],
    )
    .await
    .expect("carrier exchange");
    assert!(carrier_loop_iterations.load(Ordering::Relaxed) > 0);
    handle.shutdown();
}

#[tokio::test]
async fn ac1_publication_tick_counter_advances() {
    let fixture = Fixture::established(1);
    let before = authorization_publication_ticks();
    let handle = serve(options(&fixture, router(fixture.root.clone()), 0))
        .await
        .expect("serve");
    tokio::time::sleep(Duration::from_millis(600)).await;
    assert!(authorization_publication_ticks() > before);
    handle.shutdown();
}

#[tokio::test]
async fn ac2_stop_authorization_refresh_stops_only_the_publisher() {
    let fixture = Fixture::established(1);
    assert!(fixture.remove_authorization(0).authorized_removed);
    let (authorization_sender, mut authorization_receiver) = watch::channel(
        DeviceDoorAuthorization::from(AuthorizedClientsRead::Missing),
    );
    let mut handle = solstone_core_convey_shell::bind_with_authorization(
        ConveyServeOptions {
            journal_root: fixture.root.clone(),
            loopback_port: 0,
            door_port: 0,
            handshake_timeout: Duration::from_secs(2),
            stream_stall_timeout: Duration::from_secs(2),
            router: router(fixture.root.clone()),
            carrier_loop_iterations: Arc::new(AtomicU64::new(0)),
            handshake_authorization_read_ticks: Arc::new(AtomicU64::new(0)),
        },
        solstone_core_convey_shell::authorization_gate::DoorRouter::unconfined(router(
            fixture.root.clone(),
        )),
        authorization_sender,
    )
    .await
    .expect("serve");
    let port = door_port(handle.door_outcome());

    handle.stop_authorization_refresh().await;
    authorization_receiver.borrow_and_update();
    assert!(
        tokio::time::timeout(Duration::from_millis(600), authorization_receiver.changed())
            .await
            .is_err(),
        "the stopped door publisher must not update its own authorization watch"
    );
    let outcome = door_connection_outcome(&fixture, port).await;
    assert_eq!(
        outcome,
        DoorConnectionOutcome::AcceptedThenAlert,
        "door connection after refresh stop had unexpected outcome: {outcome:?}"
    );
    assert!(matches!(
        loopback_status(handle.loopback_ipv4_addr()).await,
        Ok(200)
    ));
    handle.shutdown();
}

#[tokio::test]
async fn ac3_stop_authorization_refresh_is_noop_when_door_is_withheld() {
    let root = std::env::temp_dir().join(format!(
        "solstone-door-stop-refresh-withheld-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("config")).expect("config");
    let mut handle = serve(ConveyServeOptions {
        journal_root: root.clone(),
        loopback_port: 0,
        door_port: 0,
        handshake_timeout: Duration::from_secs(1),
        stream_stall_timeout: Duration::from_secs(1),
        router: Router::new(),
        carrier_loop_iterations: Arc::new(AtomicU64::new(0)),
        handshake_authorization_read_ticks: Arc::new(AtomicU64::new(0)),
    })
    .await
    .expect("loopback");
    assert!(matches!(handle.door_outcome(), DoorOutcome::Withheld(_)));
    handle.stop_authorization_refresh().await;
    handle.shutdown();
    std::fs::remove_dir_all(root).expect("temporary root removes");
}

#[tokio::test]
async fn finalize_starts_the_door_boot_withheld_for_an_unestablished_journal() {
    let root = std::env::temp_dir().join(format!(
        "solstone-door-finalize-opens-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&root);
    crate::door_support::private_tree(&root.join("config"));
    let handle = serve(ConveyServeOptions {
        journal_root: root.clone(),
        loopback_port: 0,
        door_port: 0,
        handshake_timeout: Duration::from_secs(2),
        stream_stall_timeout: Duration::from_secs(2),
        router: solstone_core_sol_link::http::init_router(root.clone()),
        carrier_loop_iterations: Arc::new(AtomicU64::new(0)),
        handshake_authorization_read_ticks: Arc::new(AtomicU64::new(0)),
    })
    .await
    .expect("loopback");
    assert!(matches!(
        handle.door_outcome(),
        DoorOutcome::Withheld(DoorWithheldReason::Unestablished)
    ));
    assert!(handle.live_door_addr().is_none());

    let loopback = handle.loopback_ipv4_addr();
    let (status, regen_body) =
        loopback_post_with_body(loopback, "/init/mark/regenerate", b"{}").await;
    assert_eq!(status, 200, "wizard mark regenerate");
    let regen_json: serde_json::Value = serde_json::from_str(&regen_body).expect("json");
    let proposal_id = regen_json["proposal_id"]
        .as_str()
        .expect("proposal_id")
        .to_string();
    let lock_body = serde_json::json!({"proposal_id": proposal_id}).to_string();
    assert_eq!(
        loopback_post(loopback, "/init/mark/lock", lock_body.as_bytes()).await,
        200,
        "wizard mark lock"
    );
    assert!(
        handle.live_door_addr().is_none(),
        "locking the journal id does not start the door"
    );
    assert_eq!(
        loopback_post(loopback, "/init/finalize", br#"{"name":"Ada"}"#).await,
        200,
        "wizard finalize"
    );
    let address = handle
        .live_door_addr()
        .expect("finalize starts the withheld door");
    let peer_root = std::env::temp_dir().join(format!(
        "solstone-door-finalize-peer-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&peer_root);
    fs::create_dir_all(peer_root.join("config")).expect("peer config");
    let peer = serve(ConveyServeOptions {
        journal_root: peer_root.clone(),
        loopback_port: 0,
        door_port: 0,
        handshake_timeout: Duration::from_secs(2),
        stream_stall_timeout: Duration::from_secs(2),
        router: Router::new(),
        carrier_loop_iterations: Arc::new(AtomicU64::new(0)),
        handshake_authorization_read_ticks: Arc::new(AtomicU64::new(0)),
    })
    .await
    .expect("peer loopback");
    assert!(
        tokio::net::TcpStream::connect(address).await.is_ok(),
        "the second journal can reach the home door"
    );
    peer.shutdown();
    handle.shutdown();
    fs::remove_dir_all(peer_root).expect("peer root removes");
    fs::remove_dir_all(root).expect("temporary root removes");
}

#[tokio::test]
async fn action_finalize_starts_the_door_boot_withheld_for_an_unestablished_journal() {
    let root = std::env::temp_dir().join(format!(
        "solstone-door-action-finalize-opens-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&root);
    crate::door_support::private_tree(&root.join("config"));
    let mut handle = serve(ConveyServeOptions {
        journal_root: root.clone(),
        loopback_port: 0,
        door_port: 0,
        handshake_timeout: Duration::from_secs(2),
        stream_stall_timeout: Duration::from_secs(2),
        router: solstone_core_sol_link::http::init_router(root.clone()),
        carrier_loop_iterations: Arc::new(AtomicU64::new(0)),
        handshake_authorization_read_ticks: Arc::new(AtomicU64::new(0)),
    })
    .await
    .expect("loopback");
    assert!(matches!(
        handle.door_outcome(),
        DoorOutcome::Withheld(DoorWithheldReason::Unestablished)
    ));
    assert!(handle.live_door_addr().is_none());

    let loopback = handle.loopback_ipv4_addr();
    let (status, regen_body) =
        loopback_post_with_body(loopback, "/init/mark/regenerate", b"{}").await;
    assert_eq!(status, 200, "wizard mark regenerate");
    let regen_json: serde_json::Value = serde_json::from_str(&regen_body).expect("json");
    let proposal_id = regen_json["proposal_id"]
        .as_str()
        .expect("proposal_id")
        .to_string();
    let lock_body = serde_json::json!({"proposal_id": proposal_id}).to_string();
    assert_eq!(
        loopback_post(loopback, "/init/mark/lock", lock_body.as_bytes()).await,
        200,
        "wizard mark lock"
    );
    assert!(
        handle.live_door_addr().is_none(),
        "locking the journal id does not start the door"
    );

    let (status, _) = loopback_post_with_body(
        loopback,
        "/init/api/action",
        br#"{"action":"finalize","name":"Ada"}"#,
    )
    .await;
    assert_ne!(status, 200, "finalize without saved choice is non-2xx");
    assert!(
        handle.live_door_addr().is_none(),
        "unsuccessful finalize does not start the door"
    );

    let (status, _) = loopback_post_with_body(
        loopback,
        "/init/api/action",
        br#"{"action":"save_thinking","choice":"later"}"#,
    )
    .await;
    assert_eq!(status, 200, "save_thinking later");

    let (status, _) = loopback_post_with_body(
        loopback,
        "/init/api/action",
        br#"{"action":"finalize","name":"Ada"}"#,
    )
    .await;
    assert_eq!(status, 200, "finalize starts the door");
    assert!(
        handle.live_door_addr().is_some(),
        "finalize starts the withheld door"
    );

    let (status, _) = loopback_post_with_body(
        loopback,
        "/init/api/action",
        br#"{"action":"finalize","name":"Ada"}"#,
    )
    .await;
    assert_eq!(status, 200, "second finalize is 2xx");
    assert!(
        handle.live_door_addr().is_some(),
        "door remains started on repeated finalize"
    );

    handle.stop_authorization_refresh().await;
    handle.shutdown();
    let _ = fs::remove_dir_all(&root);
}

#[tokio::test]
async fn ac4_shutdown_aborts_every_listener_task() {
    let fixture = Fixture::established(1);
    let (authorization_sender, mut authorization_receiver) = watch::channel(
        DeviceDoorAuthorization::from(AuthorizedClientsRead::Missing),
    );
    let handle = bind_with_authorization(
        options(&fixture, router(fixture.root.clone()), 0),
        solstone_core_convey_shell::authorization_gate::DoorRouter::unconfined(router(
            fixture.root.clone(),
        )),
        authorization_sender,
    )
    .await
    .expect("serve");
    let loopback = handle.loopback_ipv4_addr();
    let port = door_port(handle.door_outcome());
    assert!(matches!(loopback_status(loopback).await, Ok(200)));
    let mut carrier = live_carrier(&fixture, port).await;
    let mut decoder = FrameDecoder::new();
    let mut ids = FrameDialer::default();
    exchange_over_carrier(
        &mut carrier,
        &mut decoder,
        ids.allocate(),
        "GET",
        "/api/system/status",
        &[],
        &[],
    )
    .await
    .expect("carrier exchange");

    handle.shutdown();
    authorization_receiver.borrow_and_update();
    assert!(!matches!(
        tokio::time::timeout(Duration::from_secs(1), loopback_status(loopback)).await,
        Ok(Ok(200))
    ));
    assert!(fresh_door_connection_is_refused(&fixture, port).await);
    assert!(
        tokio::time::timeout(Duration::from_millis(600), authorization_receiver.changed())
            .await
            .is_err(),
        "shutdown must stop this door's authorization publisher"
    );
}

#[test]
fn ac5_posture_induction_helpers_change_inodes_and_postures() {
    let fixture = Fixture::established(1);
    let path = fixture.root.join("link/authorized_clients.json");
    let mut previous = File::open(&path).expect("authorization file opens");

    fixture.warm_authorization_to_present();
    assert!(matches!(
        read_authorized_clients(&path),
        AuthorizedClientsRead::Present(_)
    ));
    let warmed_inode = std::fs::metadata(&path).expect("warmed metadata").ino();
    assert_ne!(
        warmed_inode,
        previous.metadata().expect("original metadata").ino()
    );
    previous = File::open(&path).expect("warmed authorization opens");

    fixture.induce_unreadable_authorization();
    assert_eq!(
        read_authorized_clients(&path),
        AuthorizedClientsRead::Unreadable
    );
    let unreadable_inode = std::fs::metadata(&path).expect("unreadable metadata").ino();
    assert_ne!(
        unreadable_inode,
        previous.metadata().expect("warmed metadata").ino()
    );
    previous = File::open(&path).expect("unreadable authorization directory opens");

    fixture.warm_authorization_to_present();
    assert!(matches!(
        read_authorized_clients(&path),
        AuthorizedClientsRead::Present(_)
    ));
    let rewarmed_inode = std::fs::metadata(&path).expect("rewarmed metadata").ino();
    assert_ne!(
        rewarmed_inode,
        previous.metadata().expect("unreadable metadata").ino()
    );
    previous = File::open(&path).expect("rewarmed authorization opens");

    fixture.induce_malformed_authorization();
    assert_eq!(
        read_authorized_clients(&path),
        AuthorizedClientsRead::Malformed
    );
    let malformed_inode = std::fs::metadata(&path).expect("malformed metadata").ino();
    assert_ne!(
        malformed_inode,
        previous.metadata().expect("rewarmed metadata").ino()
    );
    previous = File::open(&path).expect("malformed authorization opens");

    fixture.warm_authorization_to_present();
    assert!(matches!(
        read_authorized_clients(&path),
        AuthorizedClientsRead::Present(_)
    ));
    assert_ne!(
        std::fs::metadata(&path)
            .expect("final warmed metadata")
            .ino(),
        previous.metadata().expect("malformed metadata").ino()
    );
}

#[test]
fn ac6_remove_authorization_uses_the_ledger_writer() {
    let fixture = Fixture::established(1);
    let path = fixture.root.join("link/authorized_clients.json");
    let before_inode = std::fs::metadata(&path)
        .expect("authorization metadata")
        .ino();
    let cid = format!("sha256:{}", spl_core::ca::sha256_hex(fixture.client_der(0)));

    let outcome = fixture.remove_authorization(0);

    assert!(outcome.authorized_removed);
    assert!(matches!(
        read_authorized_clients(&path),
        AuthorizedClientsRead::Present(entries) if !entries.iter().any(|entry| entry.fingerprint == cid)
    ));
    assert_ne!(
        std::fs::metadata(&path)
            .expect("updated authorization metadata")
            .ino(),
        before_inode
    );
    assert!(
        fixture
            .root
            .join("link/authorized_clients.json.lock")
            .exists()
    );
}

async fn presented_chain(
    fixture: &Fixture,
    port: u16,
) -> Vec<rustls::pki_types::CertificateDer<'static>> {
    let stream = tokio::net::TcpStream::connect((Ipv4Addr::LOCALHOST, port))
        .await
        .expect("door TCP connect");
    let stream = TlsConnector::from(Arc::new(fixture.client_config(0)))
        .connect(
            rustls::pki_types::ServerName::try_from("spl.local").expect("server name"),
            stream,
        )
        .await
        .expect("mTLS handshake");
    stream
        .get_ref()
        .1
        .peer_certificates()
        .expect("server chain")
        .to_vec()
}

#[tokio::test]
async fn ac1_binds_door_beside_loopback() {
    let fixture = Fixture::established(1);
    let handle = serve(options(&fixture, router(fixture.root.clone()), 0))
        .await
        .expect("loopback bind");
    assert!(handle.loopback_ipv4_addr().ip().is_loopback());
    assert!(
        matches!(loopback_status(handle.loopback_ipv4_addr()).await, Ok(200)),
        "loopback IPv4 accepts a live HTTP request"
    );
    assert!(
        matches!(loopback_status(handle.loopback_ipv6_addr()).await, Ok(200)),
        "loopback IPv6 accepts a live HTTP request"
    );
    let port = door_port(handle.door_outcome());
    assert!(
        tokio::net::TcpStream::connect((Ipv4Addr::LOCALHOST, port))
            .await
            .is_ok()
    );
    handle.shutdown();
}

#[tokio::test]
async fn ac2_process_router_status_answers_over_door() {
    let fixture = Fixture::established(1);
    let handle = serve(options(&fixture, router(fixture.root.clone()), 0))
        .await
        .expect("serve");
    let response = request(
        &fixture,
        0,
        door_port(handle.door_outcome()),
        "/api/system/status",
    )
    .await;
    assert_eq!(response.status, 200);
    handle.shutdown();
}

async fn basis(Extension(basis): Extension<AccessBasis>) -> String {
    format!("{basis:?}")
}

#[tokio::test]
async fn ac4_accepted_leaf_digest_is_the_cid() {
    let fixture = Fixture::established(2);
    let app =
        router(fixture.root.clone()).merge(Router::new().route("/__door_test/basis", get(basis)));
    let handle = serve(options(&fixture, app, 0)).await.expect("serve");
    let port = door_port(handle.door_outcome());
    let first = String::from_utf8(request(&fixture, 0, port, "/__door_test/basis").await.body)
        .expect("basis");
    let second = String::from_utf8(request(&fixture, 1, port, "/__door_test/basis").await.body)
        .expect("basis");
    let digest = |der: &[u8]| format!("sha256:{:x}", Sha256::digest(der));
    assert!(first.contains(&digest(fixture.client_der(0))));
    assert!(second.contains(&digest(fixture.client_der(1))));
    assert_ne!(first, second);
    handle.shutdown();
}

#[tokio::test]
async fn ac5_loopback_connection_is_via_spl() {
    // An isolated checkout cannot originate an off-host connection; pure vectors cover Direct.
    let fixture = Fixture::established(1);
    let app =
        router(fixture.root.clone()).merge(Router::new().route("/__door_test/basis", get(basis)));
    let handle = serve(options(&fixture, app, 0)).await.expect("serve");
    let response = request(
        &fixture,
        0,
        door_port(handle.door_outcome()),
        "/__door_test/basis",
    )
    .await;
    assert!(
        String::from_utf8(response.body)
            .expect("basis")
            .contains("ViaSpl")
    );
    handle.shutdown();
}

#[tokio::test]
async fn ac12_ca_chain_is_the_committed_on_disk_der() {
    let fixture = Fixture::established(1);
    let before = std::fs::read(fixture.root.join("link/ca/cert.pem")).expect("CA bytes");
    let handle = serve(options(&fixture, router(fixture.root.clone()), 0))
        .await
        .expect("serve");
    let chain = presented_chain(&fixture, door_port(handle.door_outcome())).await;
    assert_eq!(chain.len(), 2);
    assert_eq!(chain[1].as_ref(), fixture.ca_der());
    let (_, leaf) = x509_parser::parse_x509_certificate(chain[0].as_ref()).expect("leaf parses");
    let (_, ca) = x509_parser::parse_x509_certificate(fixture.ca_der()).expect("CA parses");
    leaf.verify_signature(Some(ca.public_key()))
        .expect("served leaf verifies under the committed CA key");
    assert_eq!(
        std::fs::read(fixture.root.join("link/ca/cert.pem")).expect("CA bytes"),
        before
    );
    // This same mTLS config made the handshake above, proving its CA-fingerprint
    // pin interoperates with the committed CA rather than only structural parsing.
    handle.shutdown();
}

#[tokio::test]
async fn ac16_server_leaf_matches_reference_contract_and_is_fresh() {
    let fixture = Fixture::established(1);
    let first = serve(options(&fixture, router(fixture.root.clone()), 0))
        .await
        .expect("first serve");
    let first_chain = presented_chain(&fixture, door_port(first.door_outcome())).await;
    join_door(first).await;
    let second = serve(options(&fixture, router(fixture.root.clone()), 0))
        .await
        .expect("second serve");
    let second_chain = presented_chain(&fixture, door_port(second.door_outcome())).await;
    let (_, leaf) =
        x509_parser::parse_x509_certificate(first_chain[0].as_ref()).expect("leaf parses");
    let (_, ca) = x509_parser::parse_x509_certificate(fixture.ca_der()).expect("CA parses");
    let expected_cn = format!(
        "solstone link ({})",
        solstone_core_sol_link::mark::mark_words_from_jid(&fixture.instance_id)
            .expect("mark words")
    );
    assert_eq!(
        leaf.subject()
            .iter_common_name()
            .next()
            .and_then(|value| value.as_str().ok()),
        Some(expected_cn.as_str())
    );
    assert_eq!(leaf.issuer().as_raw(), ca.subject().as_raw());
    assert_eq!(
        leaf.tbs_certificate.subject_pki.algorithm.algorithm,
        OID_KEY_TYPE_EC_PUBLIC_KEY
    );
    assert_eq!(
        leaf.tbs_certificate
            .subject_pki
            .algorithm
            .parameters
            .as_ref()
            .and_then(|value| value.as_oid().ok()),
        Some(OID_EC_P256)
    );
    let now = time::OffsetDateTime::now_utc().unix_timestamp();
    assert!((leaf.validity().not_before.timestamp() - (now - 300)).abs() <= 5);
    assert!((leaf.validity().not_after.timestamp() - (now + 30 * 86_400)).abs() <= 5);
    let constraints = leaf
        .basic_constraints()
        .expect("basic constraints")
        .expect("basic constraints present");
    assert!(constraints.critical && !constraints.value.ca);
    let usage = leaf
        .extended_key_usage()
        .expect("EKU")
        .expect("EKU present");
    assert!(!usage.critical && usage.value.server_auth);
    assert!(!leaf.extensions().iter().any(|extension| matches!(
        extension.parsed_extension(),
        ParsedExtension::SubjectAlternativeName(_)
    )));
    let (_, second_leaf) =
        x509_parser::parse_x509_certificate(second_chain[0].as_ref()).expect("second leaf parses");
    assert_ne!(leaf.raw_serial(), second_leaf.raw_serial());
    assert_ne!(
        leaf.tbs_certificate.subject_pki.raw,
        second_leaf.tbs_certificate.subject_pki.raw
    );
    second.shutdown();
}

#[tokio::test]
async fn ac6_ca_signed_but_unlisted_client_is_refused() {
    let fixture = Fixture::established(1);
    fixture.remove_authorization(0);
    assert_eq!(
        ledger_posture(&fixture),
        AuthorizedClientsRead::Present(Vec::new())
    );
    let handle = serve(options(&fixture, router(fixture.root.clone()), 0))
        .await
        .expect("serve");
    assert!(
        request_result(&fixture, 0, door_port(handle.door_outcome()))
            .await
            .is_err()
    );
    handle.shutdown();
}

#[tokio::test]
async fn a_carrier_at_its_stream_cap_records_the_refusal_against_the_device() {
    // The real failure, at the granularity it actually happens: MAX_CONCURRENT_STREAMS
    // is per carrier, so this holds sixteen streams open on ONE mTLS carrier and
    // opens a seventeenth. ⛔ Sixteen TCP connections at the door proves nothing.
    //
    // The seventeenth is refused, the carrier deliberately stays up, and before this
    // change nothing anywhere recorded that -- which is why the client's
    // "the network connection was lost" was indistinguishable from a real one.
    //
    // Asserted while the carrier is still OPEN, on purpose: a report that only
    // fired at carrier end would be empty for exactly as long as the owner is
    // watching uploads fail.
    let fixture = Fixture::established(1);
    let cid = format!("sha256:{}", spl_core::ca::sha256_hex(fixture.client_der(0)));
    let handle = serve(options(&fixture, router(fixture.root.clone()), 0))
        .await
        .expect("serve");
    let port = door_port(handle.door_outcome());
    let mut carrier = live_carrier(&fixture, port).await;

    // Bare OPENs allocate a stream each and never complete, so all sixteen slots
    // stay held. Odd ids are the peer's half of the parity split.
    for stream_id in (1..=31).step_by(2) {
        carrier
            .write_all(
                &Frame::new(stream_id as u32, FLAG_OPEN, Vec::new())
                    .encode()
                    .expect("open frame"),
            )
            .await
            .expect("cap-filling opens write");
    }
    carrier.flush().await.expect("cap-filling flush");
    carrier
        .write_all(
            &Frame::new(33, FLAG_OPEN, Vec::new())
                .encode()
                .expect("seventeenth open frame"),
        )
        .await
        .expect("seventeenth open writes");
    carrier.flush().await.expect("seventeenth open flush");

    let mut decoder = FrameDecoder::new();
    assert_eq!(
        await_stream_reset_code(&mut carrier, &mut decoder, 33).await,
        RESET_STREAM_LIMIT_EXCEEDED,
        "stream 17 is refused for the configured capacity"
    );

    let refusal = await_transport_refusal(&fixture, &cid).await;
    assert_eq!(
        refusal["reason_code"].as_str(),
        Some("stream_limit"),
        "the seventeenth stream is refused for the cap, not for anything else"
    );
    assert_eq!(
        refusal["active_count"].as_u64(),
        Some(1),
        "the single over-cap open is counted exactly once: {refusal}"
    );

    carrier
        .write_all(
            &Frame::reset(1, RESET_CANCEL)
                .encode()
                .expect("held stream reset frame"),
        )
        .await
        .expect("held stream reset writes");
    carrier.flush().await.expect("held stream reset flushes");
    let restored = complete_status_exchange(&mut carrier, &mut decoder, 35).await;
    assert_eq!(
        restored.status, 200,
        "freeing one slot restores service on the same carrier"
    );
    drop(carrier);
    handle.shutdown();
}

#[tokio::test]
async fn certless_pairing_carrier_uses_the_same_stream_budget_and_survives_refusal() {
    let fixture = Fixture::established(0);
    open_pairing_window(&fixture, "capacity-window");
    let handle = serve(options(
        &fixture,
        pairing_router(&fixture, pairing_snapshot()),
        0,
    ))
    .await
    .expect("serve");
    let mut carrier = live_certless_carrier(door_port(handle.door_outcome()))
        .await
        .expect("certless carrier");

    for stream_id in (1..=31).step_by(2) {
        carrier
            .write_all(
                &Frame::new(stream_id, FLAG_OPEN, Vec::new())
                    .encode()
                    .expect("certless held open frame"),
            )
            .await
            .expect("certless held open writes");
    }
    carrier
        .write_all(
            &Frame::new(33, FLAG_OPEN, Vec::new())
                .encode()
                .expect("certless seventeenth open frame"),
        )
        .await
        .expect("certless seventeenth open writes");
    carrier.flush().await.expect("certless opens flush");

    let mut decoder = FrameDecoder::new();
    assert_eq!(
        await_stream_reset_code(&mut carrier, &mut decoder, 33).await,
        RESET_STREAM_LIMIT_EXCEEDED
    );
    carrier
        .write_all(
            &Frame::reset(1, RESET_CANCEL)
                .encode()
                .expect("certless held reset frame"),
        )
        .await
        .expect("certless held reset writes");
    carrier.flush().await.expect("certless held reset flushes");

    let response = exchange_over_carrier(
        &mut carrier,
        &mut decoder,
        35,
        "POST",
        "/app/network/pair?token=capacity-window",
        &[("content-type".into(), "application/json".into())],
        br#"{"csr":"not a CSR","device_label":"phone"}"#,
    )
    .await
    .expect("certless carrier stays usable after one slot frees");
    assert_eq!(response.status, 400);
    handle.shutdown();
}

#[tokio::test]
async fn a_carrier_under_its_stream_cap_records_no_refusal_at_all() {
    // The negative control. Without it a nonzero reading proves nothing: the
    // record has to be absent on an ordinary healthy carrier, or "your journal
    // turned requests away" becomes noise the owner learns to ignore.
    let fixture = Fixture::established(1);
    let cid = format!("sha256:{}", spl_core::ca::sha256_hex(fixture.client_der(0)));
    let handle = serve(options(&fixture, router(fixture.root.clone()), 0))
        .await
        .expect("serve");
    let port = door_port(handle.door_outcome());
    let mut carrier = live_carrier(&fixture, port).await;
    for stream_id in (1..=29).step_by(2) {
        carrier
            .write_all(
                &Frame::new(stream_id, FLAG_OPEN, Vec::new())
                    .encode()
                    .expect("held open frame"),
            )
            .await
            .expect("held open writes");
    }
    carrier.flush().await.expect("held opens flush");

    let mut decoder = FrameDecoder::new();
    let mut next_stream_id = 31;
    for cycle in 0..32 {
        let response = complete_status_exchange(&mut carrier, &mut decoder, next_stream_id).await;
        assert_eq!(response.status, 200, "ordinary replacement cycle {cycle}");
        next_stream_id += 2;
    }
    drop(carrier);
    handle.shutdown();

    assert!(
        read_transport_refusal(&fixture, &cid).is_none(),
        "an ordinary carrier records no refusal"
    );
}

#[tokio::test]
async fn peer_resets_at_capacity_do_not_ratchet_the_carrier_budget() {
    let fixture = Fixture::established(1);
    let cid = format!("sha256:{}", spl_core::ca::sha256_hex(fixture.client_der(0)));
    let handle = serve(options(&fixture, router(fixture.root.clone()), 0))
        .await
        .expect("serve");
    let mut carrier = live_carrier(&fixture, door_port(handle.door_outcome())).await;

    for stream_id in (1..=29).step_by(2) {
        carrier
            .write_all(
                &Frame::new(stream_id, FLAG_OPEN, Vec::new())
                    .encode()
                    .expect("held open frame"),
            )
            .await
            .expect("held open writes");
    }
    carrier.flush().await.expect("held opens flush");

    let mut decoder = FrameDecoder::new();
    let mut next_stream_id = 31;
    for cycle in 0..32 {
        let abandoned = next_stream_id;
        next_stream_id += 2;
        carrier
            .write_all(
                &Frame::new(abandoned, FLAG_OPEN, Vec::new())
                    .encode()
                    .expect("abandoned open frame"),
            )
            .await
            .expect("abandoned open writes");
        carrier
            .write_all(
                &Frame::reset(abandoned, RESET_CANCEL)
                    .encode()
                    .expect("peer reset frame"),
            )
            .await
            .expect("peer reset writes");
        carrier.flush().await.expect("peer reset flushes");

        let response = complete_status_exchange(&mut carrier, &mut decoder, next_stream_id).await;
        assert_eq!(response.status, 200, "peer-reset replacement cycle {cycle}");
        next_stream_id += 2;
    }

    drop(carrier);
    handle.shutdown();
    assert!(
        read_transport_refusal(&fixture, &cid).is_none(),
        "peer-reset turnover below the cap records no refusal"
    );
}

fn read_transport_refusal(fixture: &Fixture, cid: &str) -> Option<serde_json::Value> {
    let bytes = fs::read(fixture.root.join("link/devices.json")).ok()?;
    let devices = serde_json::from_slice::<serde_json::Value>(&bytes).ok()?;
    devices
        .get(cid)?
        .get("transport_refusal")
        .filter(|value| !value.is_null())
        .cloned()
}

/// Poll for the refusal record while the carrier is still open.
///
/// The door reads its carrier's running tally on a timer rather than being
/// notified, so this waits out one report interval instead of racing it.
async fn await_transport_refusal(fixture: &Fixture, cid: &str) -> serde_json::Value {
    let deadline = std::time::Instant::now() + Duration::from_secs(20);
    loop {
        if let Some(refusal) = read_transport_refusal(fixture, cid) {
            return refusal;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "the door never recorded a stream-limit refusal for {cid}"
        );
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
}

#[tokio::test]
async fn ac6_authorized_client_is_admitted() {
    let fixture = Fixture::established(1);
    let cid = format!("sha256:{}", spl_core::ca::sha256_hex(fixture.client_der(0)));
    assert!(matches!(
        ledger_posture(&fixture),
        AuthorizedClientsRead::Present(entries) if entries.iter().any(|entry| entry.fingerprint == cid)
    ));
    let handle = serve(options(&fixture, router(fixture.root.clone()), 0))
        .await
        .expect("serve");
    assert!(
        request_result(&fixture, 0, door_port(handle.door_outcome()))
            .await
            .is_ok(),
        "Present authorization admits the listed client"
    );
    handle.shutdown();
}

#[tokio::test]
async fn two_journal_custom_ports_complete_own_pairings_and_refuse_cross_root_certificates() {
    let fixture_a = Fixture::established(1);
    let fixture_b = Fixture::established(1);
    let handle_a = serve(options(
        &fixture_a,
        pairing_router(&fixture_a, pairing_snapshot()),
        0,
    ))
    .await
    .expect("serve A");
    let handle_b = serve(options(
        &fixture_b,
        pairing_router(&fixture_b, pairing_snapshot()),
        0,
    ))
    .await
    .expect("serve B");
    let port_a = door_port(handle_a.door_outcome());
    let port_b = door_port(handle_b.door_outcome());
    assert_ne!(port_a, 0);
    assert_ne!(port_b, 0);
    assert_ne!(port_a, port_b);
    configure_direct_port(&fixture_a, port_a);
    configure_direct_port(&fixture_b, port_b);

    let mint_a = mint_from_loopback(&handle_a, "A phone").await;
    let mint_b = mint_from_loopback(&handle_b, "B phone").await;
    let link_a = mint_a["pair_link"].as_str().expect("A pair link");
    let link_b = mint_b["pair_link"].as_str().expect("B pair link");
    for (link, port) in [(link_a, port_a), (link_b, port_b)] {
        let spl_core::pairlink::ParsedPairLink::Direct(parsed) =
            spl_core::pairlink::parse(link).expect("pair link parses")
        else {
            panic!("local pairing must emit a direct link");
        };
        assert_eq!(parsed.candidates[0].port, port);
    }
    let credential_a =
        spl_transport::pairing::pair_from_link(link_a, "A phone", &serde_json::Map::new())
            .await
            .expect("A completes its own pairing ceremony");
    let credential_b =
        spl_transport::pairing::pair_from_link(link_b, "B phone", &serde_json::Map::new())
            .await
            .expect("B completes its own pairing ceremony");
    TransportClient::new(credential_a, None)
        .expect("A credential has strict mTLS configuration")
        .dial_carrier()
        .await
        .expect("A credential authenticates to A");
    TransportClient::new(credential_b, None)
        .expect("B credential has strict mTLS configuration")
        .dial_carrier()
        .await
        .expect("B credential authenticates to B");

    let error_a_on_b = tls_handshake(
        test_client_config(
            &[&rustls::version::TLS13],
            Some(fixture_a.client_identity(0)),
        ),
        port_b,
    )
    .await
    .expect_err("A's cert must fail at B's TLS authorization layer");
    assert!(
        matches!(
            error_a_on_b.kind(),
            std::io::ErrorKind::InvalidData
                | std::io::ErrorKind::ConnectionAborted
                | std::io::ErrorKind::ConnectionReset
        ),
        "A-against-B must fail at TLS, not connect-refused: {error_a_on_b:?}"
    );
    let error_b_on_a = tls_handshake(
        test_client_config(
            &[&rustls::version::TLS13],
            Some(fixture_b.client_identity(0)),
        ),
        port_a,
    )
    .await
    .expect_err("B's cert must fail at A's TLS authorization layer");
    assert!(
        matches!(
            error_b_on_a.kind(),
            std::io::ErrorKind::InvalidData
                | std::io::ErrorKind::ConnectionAborted
                | std::io::ErrorKind::ConnectionReset
        ),
        "B-against-A must fail at TLS, not connect-refused: {error_b_on_a:?}"
    );

    handle_a.shutdown();
    handle_b.shutdown();
}

#[tokio::test]
async fn ac6_no_client_certificate_fails_at_tls() {
    let fixture = Fixture::established(1);
    assert!(matches!(
        ledger_posture(&fixture),
        AuthorizedClientsRead::Present(_)
    ));
    let handle = serve(options(&fixture, router(fixture.root.clone()), 0))
        .await
        .expect("serve");
    let error = tls_handshake(
        test_client_config(&[&rustls::version::TLS13], None),
        door_port(handle.door_outcome()),
    )
    .await
    .expect_err("server must reject an absent client certificate during TLS");
    assert!(matches!(
        error.kind(),
        std::io::ErrorKind::InvalidData
            | std::io::ErrorKind::ConnectionAborted
            | std::io::ErrorKind::ConnectionReset
    ));
    handle.shutdown();
}

#[tokio::test]
async fn ac6_client_not_signed_by_journal_ca_is_refused() {
    let fixture = Fixture::established(1);
    assert!(matches!(
        ledger_posture(&fixture),
        AuthorizedClientsRead::Present(_)
    ));
    let foreign_key =
        rcgen::KeyPair::generate_for(&rcgen::PKCS_ECDSA_P256_SHA256).expect("foreign key");
    let foreign_ca_key =
        rcgen::KeyPair::generate_for(&rcgen::PKCS_ECDSA_P256_SHA256).expect("foreign CA key");
    let mut ca_params = rcgen::CertificateParams::default();
    ca_params.is_ca = rcgen::IsCa::Ca(rcgen::BasicConstraints::Constrained(0));
    ca_params.key_usages = vec![
        rcgen::KeyUsagePurpose::KeyCertSign,
        rcgen::KeyUsagePurpose::DigitalSignature,
    ];
    let foreign_ca = ca_params.self_signed(&foreign_ca_key).expect("foreign CA");
    let mut client_params = rcgen::CertificateParams::default();
    client_params.extended_key_usages = vec![rcgen::ExtendedKeyUsagePurpose::ClientAuth];
    let foreign_client = client_params
        .signed_by(&foreign_key, &foreign_ca, &foreign_ca_key)
        .expect("foreign client");
    let config = test_client_config(
        &[&rustls::version::TLS13],
        Some((
            rustls::pki_types::CertificateDer::from(foreign_client.der().to_vec()),
            rustls::pki_types::PrivateKeyDer::Pkcs8(rustls::pki_types::PrivatePkcs8KeyDer::from(
                foreign_key.serialize_der(),
            )),
        )),
    );
    let handle = serve(options(&fixture, router(fixture.root.clone()), 0))
        .await
        .expect("serve");
    assert!(
        tls_handshake(config, door_port(handle.door_outcome()))
            .await
            .is_err()
    );
    handle.shutdown();
}

#[tokio::test]
async fn pairing_window_admits_a_certless_carrier_only_for_the_pair_route() {
    let fixture = Fixture::established(0);
    let (authorization_sender, authorization) = watch::channel(DeviceDoorAuthorization::from(
        AuthorizedClientsRead::Missing,
    ));
    let door_base = pairing_router(&fixture, pairing_snapshot());
    let handle = bind_with_authorization(
        options(&fixture, pairing_router(&fixture, pairing_snapshot()), 0),
        solstone_core_convey_shell::authorization_gate::authorized_router_with_router(
            door_base,
            fixture.root.clone(),
            authorization,
        ),
        authorization_sender,
    )
    .await
    .expect("serve");
    // The door was already serving with no nonce file. This proves optional
    // client auth is decided per carrier, not frozen at bind time.
    open_pairing_window(&fixture, "certless");
    let port = door_port(handle.door_outcome());
    let mut carrier = live_certless_carrier(port)
        .await
        .expect("certless TLS admission");
    let mut decoder = FrameDecoder::new();
    let mut ids = FrameDialer::default();
    for (method, path, body) in [
        ("POST", "/app/network/pair-start", br#"{}"#.as_slice()),
        (
            "GET",
            "/app/network/api/pair/nonce-status?nonce=certless",
            b"".as_slice(),
        ),
    ] {
        let response = exchange_over_carrier(
            &mut carrier,
            &mut decoder,
            ids.allocate(),
            method,
            path,
            &[],
            body,
        )
        .await
        .expect("carrier response");
        assert_eq!(response.status, 403, "pairing peer cannot use owner route");
    }
    let response = exchange_over_carrier(
        &mut carrier,
        &mut decoder,
        ids.allocate(),
        "POST",
        "/app/network/pair?token=certless",
        &[("content-type".into(), "application/json".into())],
        br#"{"csr":"not a CSR","device_label":"phone"}"#,
    )
    .await
    .expect("pair route reaches handler");
    assert_eq!(
        response.status,
        400,
        "pair route reached the ceremony rather than confinement: {}",
        String::from_utf8_lossy(&response.body)
    );
    assert!(
        tls_handshake(foreign_client_config(), port).await.is_err(),
        "an open pairing window still refuses a foreign-CA client certificate"
    );
    handle.shutdown();

    let no_file = Fixture::established(0);
    let no_file_store = solstone_core_sol_link::pairing::nonces::NonceStore::new(&no_file.root);
    assert!(!no_file_store.path().exists(), "no nonce file fixture");
    assert!(
        no_file_store.snapshot().is_empty(),
        "no nonce file reads empty"
    );
    assert!(
        !solstone_core_sol_link::pairing::nonces::direct_pairing_window_open(
            &no_file_store,
            pairing_now()
        )
    );
    assert_certless_tls_refused(&no_file).await;

    let used = Fixture::established(0);
    let used_store = solstone_core_sol_link::pairing::nonces::NonceStore::new(&used.root);
    let used_now = pairing_now();
    used_store
        .add("used".into(), "phone".into(), "".into(), false, used_now)
        .expect("used nonce writes");
    assert!(
        used_store
            .consume("used", used_now)
            .expect("used nonce consumes")
            .expect("entry")
            .used
    );
    assert!(
        used_store.snapshot().iter().all(|entry| entry.used),
        "all entries are used"
    );
    assert!(
        !solstone_core_sol_link::pairing::nonces::direct_pairing_window_open(&used_store, used_now)
    );
    assert_certless_tls_refused(&used).await;

    let expired = Fixture::established(0);
    let expired_store = solstone_core_sol_link::pairing::nonces::NonceStore::new(&expired.root);
    let expired_now = pairing_now();
    expired_store
        .add(
            "expired".into(),
            "phone".into(),
            "".into(),
            false,
            expired_now - 301,
        )
        .expect("expired nonce writes");
    assert!(
        expired_store
            .snapshot()
            .iter()
            .all(|entry| entry.expires_at <= expired_now),
        "all entries are expired"
    );
    assert!(
        !solstone_core_sol_link::pairing::nonces::direct_pairing_window_open(
            &expired_store,
            expired_now
        )
    );
    assert_certless_tls_refused(&expired).await;

    let consumed_last = Fixture::established(0);
    let consumed_store =
        solstone_core_sol_link::pairing::nonces::NonceStore::new(&consumed_last.root);
    let consumed_now = pairing_now();
    consumed_store
        .add(
            "last".into(),
            "phone".into(),
            "".into(),
            false,
            consumed_now,
        )
        .expect("last nonce writes");
    consumed_store
        .consume("last", consumed_now)
        .expect("last nonce consumes")
        .expect("last entry");
    assert!(
        consumed_store
            .peek("last")
            .expect("last nonce remains observable")
            .used,
        "last nonce was just consumed"
    );
    assert!(
        !solstone_core_sol_link::pairing::nonces::direct_pairing_window_open(
            &consumed_store,
            consumed_now
        )
    );
    assert_certless_tls_refused(&consumed_last).await;
}

#[tokio::test]
async fn pairing_peer_unpair_on_either_prefix_is_confined_and_does_not_mutate_the_ledger() {
    let fixture = Fixture::established(1);
    let ledger_path = fixture.root.join("link/authorized_clients.json");
    let before = fs::read(&ledger_path).expect("ledger before");
    let fingerprint = serde_json::from_slice::<serde_json::Value>(&before).expect("ledger JSON")[0]
        ["fingerprint"]
        .as_str()
        .expect("fingerprint")
        .to_owned();
    let (authorization_sender, authorization) = watch::channel(DeviceDoorAuthorization::from(
        AuthorizedClientsRead::Missing,
    ));
    let handle = bind_with_authorization(
        options(&fixture, pairing_router(&fixture, pairing_snapshot()), 0),
        solstone_core_convey_shell::authorization_gate::authorized_router_with_router(
            pairing_router(&fixture, pairing_snapshot()),
            fixture.root.clone(),
            authorization,
        ),
        authorization_sender,
    )
    .await
    .expect("serve");
    open_pairing_window(&fixture, "unpair-confined");
    let mut carrier = live_certless_carrier(door_port(handle.door_outcome()))
        .await
        .expect("certless TLS admission");
    let mut decoder = FrameDecoder::new();
    let mut ids = FrameDialer::default();
    let tunnel_body = b"pairing tunnel may only use /app/network/pair".to_vec();
    let body = format!(r#"{{"fingerprint":"{fingerprint}"}}"#);
    for path in ["/app/network/unpair", "/app/link/unpair"] {
        let response = exchange_over_carrier(
            &mut carrier,
            &mut decoder,
            ids.allocate(),
            "POST",
            path,
            &[("content-type".into(), "application/json".into())],
            body.as_bytes(),
        )
        .await
        .expect("carrier response");
        assert_eq!(response.status, 403, "{path}");
        assert_eq!(response.body, tunnel_body, "{path}");
    }
    assert_eq!(fs::read(&ledger_path).expect("ledger after"), before);
    handle.shutdown();
}

#[tokio::test]
async fn corrupt_nonce_store_closes_certless_admission_but_a_real_open_window_admits() {
    let fixture = Fixture::established(0);
    std::fs::create_dir_all(fixture.root.join("link")).expect("link directory");
    std::fs::write(fixture.root.join("link/nonces.json"), b"not JSON")
        .expect("corrupt nonce store");
    let closed = serve(options(&fixture, router(fixture.root.clone()), 0))
        .await
        .expect("serve closed window");
    assert!(
        tls_handshake(
            test_client_config(&[&rustls::version::TLS13], None),
            door_port(closed.door_outcome()),
        )
        .await
        .is_err(),
        "corrupt store is closed"
    );
    join_door(closed).await;

    open_pairing_window(&fixture, "opened-after-corruption");
    let open = serve(options(
        &fixture,
        pairing_router(&fixture, pairing_snapshot()),
        0,
    ))
    .await
    .expect("serve open window");
    let mut carrier = live_certless_carrier(door_port(open.door_outcome()))
        .await
        .expect("open window admits certless TLS");
    let mut decoder = FrameDecoder::new();
    let response = exchange_over_carrier(
        &mut carrier,
        &mut decoder,
        1,
        "POST",
        "/app/network/pair?token=opened-after-corruption",
        &[("content-type".into(), "application/json".into())],
        br#"{"csr":"not a CSR","device_label":"phone"}"#,
    )
    .await
    .expect("admitted carrier reaches pair route");
    assert_eq!(response.status, 400);
    open.shutdown();
}

#[tokio::test]
async fn pairing_confinement_applies_to_real_certless_carriers_and_unmatched_paths() {
    let fixture = Fixture::established(0);
    let (authorization_sender, authorization) = watch::channel(DeviceDoorAuthorization::from(
        AuthorizedClientsRead::Missing,
    ));
    // This probe is intentionally integration-test-only. It is a named route
    // outside the pairing allow-list; the second probe below matches no route.
    let door_base = router(fixture.root.clone()).merge(Router::new().route(
        "/__door_test/pairing-probe",
        post(|| async { StatusCode::OK }),
    ));
    let door_router = solstone_core_convey_shell::authorization_gate::authorized_router_with_router(
        door_base,
        fixture.root.clone(),
        authorization,
    );
    let handle = bind_with_authorization(
        options(&fixture, router(fixture.root.clone()), 0),
        door_router,
        authorization_sender,
    )
    .await
    .expect("serve");
    let store = solstone_core_sol_link::pairing::nonces::NonceStore::new(&fixture.root);
    let now = pairing_now();
    store
        .add("first".into(), "phone".into(), "".into(), false, now)
        .expect("open window");
    assert!(
        solstone_core_sol_link::pairing::nonces::direct_pairing_window_open(&store, now),
        "open fixture"
    );
    let mut carrier = live_certless_carrier(door_port(handle.door_outcome()))
        .await
        .expect("open window admits certless carrier");
    let mut decoder = FrameDecoder::new();
    let mut ids = FrameDialer::default();

    store
        .consume("first", now)
        .expect("consume")
        .expect("first nonce");
    assert!(
        store.peek("first").expect("used nonce remains").used,
        "closed fixture is consumed"
    );
    assert!(
        !solstone_core_sol_link::pairing::nonces::direct_pairing_window_open(&store, now),
        "window closes before route"
    );
    let closed = exchange_over_carrier(
        &mut carrier,
        &mut decoder,
        ids.allocate(),
        "POST",
        "/app/network/pair?token=first",
        &[],
        &[],
    )
    .await
    .expect("closed response");
    assert_eq!(closed.status, 403);
    assert_eq!(closed.body, b"pairing window closed");

    store
        .add("second".into(), "phone".into(), "".into(), false, now)
        .expect("reopen window");
    assert!(
        solstone_core_sol_link::pairing::nonces::direct_pairing_window_open(&store, now),
        "reopened fixture"
    );
    let tunnel_body = b"pairing tunnel may only use /app/network/pair".to_vec();
    for path in [
        "/app/network/%70air?token=second",
        "/__door_test/pairing-probe",
        "/__door_test/no-such-route",
    ] {
        let response = exchange_over_carrier(
            &mut carrier,
            &mut decoder,
            ids.allocate(),
            "POST",
            path,
            &[],
            &[],
        )
        .await
        .expect("confinement response");
        assert_eq!(response.status, 403, "{path}");
        assert_eq!(response.body, tunnel_body, "{path}");
    }
    assert_ne!(
        closed.body, tunnel_body,
        "window body remains distinct from tunnel body"
    );
    handle.shutdown();
}

#[tokio::test]
async fn stopped_reaper_cannot_replace_request_level_closed_window_refusal() {
    let fixture = Fixture::established(0);
    let (authorization_sender, authorization) = watch::channel(DeviceDoorAuthorization::from(
        AuthorizedClientsRead::Missing,
    ));
    let door_base = pairing_router(&fixture, pairing_snapshot());
    let mut handle = bind_with_authorization(
        options(&fixture, pairing_router(&fixture, pairing_snapshot()), 0),
        solstone_core_convey_shell::authorization_gate::authorized_router_with_router(
            door_base,
            fixture.root.clone(),
            authorization,
        ),
        authorization_sender,
    )
    .await
    .expect("serve");
    open_pairing_window(&fixture, "reaper-stopped");
    let port = door_port(handle.door_outcome());
    let mut carrier = live_certless_carrier(port)
        .await
        .expect("open window admits carrier");
    handle.stop_pairing_reaper().await;
    let store = solstone_core_sol_link::pairing::nonces::NonceStore::new(&fixture.root);
    store
        .consume("reaper-stopped", pairing_now())
        .expect("consume")
        .expect("entry");
    assert!(store.peek("reaper-stopped").expect("used entry").used);
    let mut decoder = FrameDecoder::new();
    let response = exchange_over_carrier(
        &mut carrier,
        &mut decoder,
        1,
        "POST",
        "/app/network/pair?token=reaper-stopped",
        &[("content-type".into(), "application/json".into())],
        br#"{"csr":"not a CSR","device_label":"phone"}"#,
    )
    .await
    .expect("confinement response with reaper stopped");
    assert_eq!(response.status, 403);
    assert_eq!(response.body, b"pairing window closed");
    handle.shutdown();
}

#[tokio::test]
async fn fifth_certless_pairing_carrier_closes_after_tls_without_a_response() {
    let fixture = Fixture::established(0);
    let (authorization_sender, authorization) = watch::channel(DeviceDoorAuthorization::from(
        AuthorizedClientsRead::Missing,
    ));
    let door_base = pairing_router(&fixture, pairing_snapshot());
    let handle = bind_with_authorization(
        options(&fixture, pairing_router(&fixture, pairing_snapshot()), 0),
        solstone_core_convey_shell::authorization_gate::authorized_router_with_router(
            door_base,
            fixture.root.clone(),
            authorization,
        ),
        authorization_sender,
    )
    .await
    .expect("serve");
    open_pairing_window(&fixture, "cap");
    let port = door_port(handle.door_outcome());
    let mut admitted = Vec::new();
    for _ in 0..4 {
        admitted.push(
            live_certless_carrier(port)
                .await
                .expect("first four TLS handshakes complete"),
        );
    }
    let mut fifth = live_certless_carrier(port)
        .await
        .expect("fifth TLS handshake completes before cap refusal");
    let mut byte = [0_u8; 1];
    let closed_without_response = match fifth.read(&mut byte).await {
        Ok(0) => true,
        Err(error) => error.kind() == std::io::ErrorKind::UnexpectedEof,
        Ok(_) => false,
    };
    assert!(
        closed_without_response,
        "cap writes no HTTP/mux response before closing the carrier"
    );
    assert_eq!(
        handle.pairing_cap_refusals(),
        1,
        "cap refusal is logged/observable"
    );
    drop(admitted);
    handle.shutdown();
}

#[tokio::test]
async fn concurrent_pair_requests_on_one_carrier_leave_one_ledger_entry_and_one_burned_nonce() {
    let fixture = Fixture::established(0);
    let (authorization_sender, authorization) = watch::channel(DeviceDoorAuthorization::from(
        AuthorizedClientsRead::Missing,
    ));
    let door_base = pairing_router(&fixture, pairing_snapshot());
    let handle = bind_with_authorization(
        options(&fixture, pairing_router(&fixture, pairing_snapshot()), 0),
        solstone_core_convey_shell::authorization_gate::authorized_router_with_router(
            door_base,
            fixture.root.clone(),
            authorization,
        ),
        authorization_sender,
    )
    .await
    .expect("serve");
    let mint = mint_from_loopback(&handle, "concurrent").await;
    let nonce = mint["nonce"].as_str().expect("mint nonce");
    let mut carrier = live_certless_carrier(door_port(handle.door_outcome()))
        .await
        .expect("certless carrier");
    let responses = tokio::time::timeout(
        Duration::from_secs(30),
        two_pair_requests_on_one_carrier(&mut carrier, nonce),
    )
    .await
    .expect("both concurrent pairing responses complete");
    let statuses = responses
        .iter()
        .map(|response| response.status)
        .collect::<Vec<_>>();
    assert!(statuses.contains(&200), "statuses: {statuses:?}");
    assert!(statuses.contains(&410), "statuses: {statuses:?}");
    let store = solstone_core_sol_link::pairing::nonces::NonceStore::new(&fixture.root);
    assert!(
        store.peek(nonce).is_none(),
        "the losing consume collects the burned nonce"
    );
    let mut ledger = AuthorizationLedger::new(&fixture.root);
    assert_eq!(
        ledger.snapshot().len(),
        1,
        "one ceremony reached the ledger"
    );
    handle.shutdown();
}

#[tokio::test]
async fn pair_start_pins_the_committed_ca_across_a_real_door_restart() {
    let fixture = Fixture::established(1);
    let first = serve(options(
        &fixture,
        pairing_router(&fixture, pairing_snapshot()),
        0,
    ))
    .await
    .expect("first serve");
    let first_mint = mint_from_loopback(&first, "first device").await;
    let first_link =
        spl_core::pairlink::parse(first_mint["pair_link"].as_str().expect("pair link"))
            .expect("first pair link");
    let spl_core::pairlink::ParsedPairLink::Direct(first_link) = first_link else {
        panic!("same-machine mint emits a direct pair link");
    };
    join_door(first).await;

    let second = serve(options(
        &fixture,
        pairing_router(&fixture, pairing_snapshot()),
        0,
    ))
    .await
    .expect("second serve");
    let second_mint = mint_from_loopback(&second, "second device").await;
    let second_link =
        spl_core::pairlink::parse(second_mint["pair_link"].as_str().expect("pair link"))
            .expect("second pair link");
    let spl_core::pairlink::ParsedPairLink::Direct(second_link) = second_link else {
        panic!("same-machine mint emits a direct pair link");
    };
    assert_eq!(first_link.ca_fp_prefix, second_link.ca_fp_prefix);
    let committed_digest = spl_core::ca::sha256_hex(fixture.ca_der());
    assert_eq!(first_mint["ca_fingerprint"], committed_digest);
    assert_eq!(
        first_link.ca_fp_prefix,
        spl_core::ca::sha256(fixture.ca_der())[..16]
    );
    let identity = solstone_core_sol_link::committed::load_committed_identity(&fixture.root)
        .expect("committed identity");
    assert_ne!(
        first_mint["ca_fingerprint"],
        spl_core::ca::sha256_hex(identity.ca().spki_der()),
        "the advertised pin is certificate DER, never CA SPKI DER"
    );
    second.shutdown();
}

#[tokio::test]
async fn pair_link_prefix_matches_the_live_door_chain_but_not_its_leaf() {
    let fixture = Fixture::established(1);
    let handle = serve(options(
        &fixture,
        pairing_router(&fixture, pairing_snapshot()),
        0,
    ))
    .await
    .expect("serve");
    let mint = mint_from_loopback(&handle, "phone").await;
    let parsed = spl_core::pairlink::parse(mint["pair_link"].as_str().expect("pair link"))
        .expect("pair link parses");
    let spl_core::pairlink::ParsedPairLink::Direct(parsed) = parsed else {
        panic!("mint emits direct pair link");
    };
    let chain = presented_chain(&fixture, door_port(handle.door_outcome())).await;
    let chain = chain
        .iter()
        .map(|certificate| certificate.as_ref().to_vec())
        .collect::<Vec<_>>();
    assert!(spl_core::ca::chain_matches_prefix(
        &chain,
        &parsed.ca_fp_prefix
    ));
    assert!(
        !spl_core::ca::cert_matches_prefix(&chain[0], &parsed.ca_fp_prefix),
        "the pin matches the presented CA chain member, not the fresh leaf"
    );
    handle.shutdown();
}

#[tokio::test]
async fn pair_response_is_canonical_and_omits_empty_local_endpoints_on_raw_json() {
    let fixture = Fixture::established(0);
    let handle = serve(options(
        &fixture,
        pairing_router(&fixture, pairing_snapshot()),
        0,
    ))
    .await
    .expect("serve populated snapshot");
    let mint = mint_from_loopback(&handle, "response device").await;
    let nonce = mint["nonce"].as_str().expect("nonce");
    let response = post_pair_over_certless_carrier(
        door_port(handle.door_outcome()),
        Some(nonce),
        serde_json::json!({
            "csr": csr_pem("response device"),
            "device_label": "response device",
            "ignored_by_canonical_request": true,
        }),
    )
    .await;
    assert_eq!(
        response.status,
        200,
        "{}",
        String::from_utf8_lossy(&response.body)
    );
    let raw: serde_json::Value = serde_json::from_slice(&response.body).expect("raw response JSON");
    assert!(
        raw["local_endpoints"]
            .as_array()
            .is_some_and(|items| !items.is_empty())
    );
    let pair: spl_core::PairResponse =
        serde_json::from_slice(&response.body).expect("canonical PairResponse");
    let (_, certificate) = parse_x509_pem(pair.client_cert.as_bytes()).expect("client PEM");
    assert_eq!(
        pair.fingerprint,
        format!("sha256:{}", spl_core::ca::sha256_hex(&certificate.contents))
    );
    let identity = solstone_core_sol_link::committed::load_committed_identity(&fixture.root)
        .expect("committed identity");
    assert_eq!(
        pair.instance_id,
        solstone_core_sol_link::ca::jid_from_spki(identity.ca().spki_der()).expect("CA JID")
    );
    assert_eq!(
        pair.home_label,
        solstone_core_sol_link::mark::mark_words_from_jid(&pair.instance_id).expect("mark words")
    );
    assert_eq!(pair.ca_chain.len(), 1);
    let (_, returned_ca) = parse_x509_pem(pair.ca_chain[0].as_bytes()).expect("returned CA PEM");
    assert_eq!(returned_ca.contents, fixture.ca_der());
    let attestation = pair.home_attestation.as_deref().expect("home attestation");
    assert!(
        solstone_core_sol_link::pairing::attestation::home_attestation_verifies(
            fixture.ca_der(),
            attestation
        )
    );
    let (header, claims, signature_length) =
        solstone_core_sol_link::pairing::attestation::inspect_home_attestation(attestation)
            .expect("attestation parses");
    assert_eq!(
        header,
        serde_json::json!({"alg":"ES256","typ":"home-attest"})
    );
    assert_eq!(claims["iss"], format!("home:{}", pair.instance_id));
    assert_eq!(claims["aud"], "spl-relay");
    assert_eq!(claims["scope"], "device.enroll");
    assert_eq!(claims["instance_id"], pair.instance_id);
    assert_eq!(claims["device_fp"], pair.fingerprint);
    assert_eq!(
        claims["exp"].as_i64().expect("exp") - claims["iat"].as_i64().expect("iat"),
        240
    );
    assert!(claims["jti"].as_str().is_some_and(|jti| !jti.contains('=')));
    assert_eq!(signature_length, 64);
    handle.shutdown();

    let empty = Fixture::established(0);
    let empty_handle = serve(options(
        &empty,
        pairing_router(&empty, PairingSnapshot::default()),
        0,
    ))
    .await
    .expect("serve empty snapshot");
    let empty_mint = mint_from_loopback(&empty_handle, "empty endpoints").await;
    let empty_response = post_pair_over_certless_carrier(
        door_port(empty_handle.door_outcome()),
        Some(empty_mint["nonce"].as_str().expect("nonce")),
        serde_json::json!({"csr": csr_pem("empty endpoints"), "device_label": "empty endpoints"}),
    )
    .await;
    assert_eq!(empty_response.status, 200);
    let empty_raw: serde_json::Value =
        serde_json::from_slice(&empty_response.body).expect("empty raw response JSON");
    assert!(
        empty_raw.get("local_endpoints").is_none(),
        "the canonical type would serialize None as null, so raw JSON must omit the key"
    );
    empty_handle.shutdown();
}

#[tokio::test]
async fn relay_pair_window_round_trip_delivers_the_complete_pair_response() {
    tokio::time::timeout(Duration::from_secs(15), async {
        let fixture = Fixture::established(0);
        let relay = SinglePairRelay::bind_for_instance(&fixture.instance_id).await;
        configure_relay_pairing(&fixture, relay.origin());
        let (authorization_sender, authorization) = watch::channel(DeviceDoorAuthorization::from(
            AuthorizedClientsRead::Missing,
        ));
        let door_base = pairing_router(&fixture, pairing_snapshot());
        let handle = bind_with_authorization(
            options(&fixture, door_base.clone(), 0),
            solstone_core_convey_shell::authorization_gate::authorized_router_with_router(
                door_base,
                fixture.root.clone(),
                authorization,
            ),
            authorization_sender,
        )
        .await
        .expect("serve relay pairing Door");
        let port = door_port(handle.door_outcome());
        assert_ne!(port, 0, "relay pairing Door must bind an OS-selected port");

        let other_fixture = Fixture::established(0);
        let (other_authorization_sender, other_authorization) = watch::channel(
            DeviceDoorAuthorization::from(AuthorizedClientsRead::Missing),
        );
        let other_door_base = pairing_router(&other_fixture, pairing_snapshot());
        let other_handle = bind_with_authorization(
            options(&other_fixture, other_door_base.clone(), 0),
            solstone_core_convey_shell::authorization_gate::authorized_router_with_router(
                other_door_base,
                other_fixture.root.clone(),
                other_authorization,
            ),
            other_authorization_sender,
        )
        .await
        .expect("serve concurrent relay pairing Door");
        let other_port = door_port(other_handle.door_outcome());
        assert_ne!(
            other_port, 0,
            "concurrent relay pairing Door must bind a port"
        );
        assert_ne!(
            port, other_port,
            "concurrent Doors must not share a fixed port"
        );
        other_handle.shutdown();

        let mint_a = mint_relay_from_loopback(&handle, "relay phone A").await;
        let nonce_a = mint_a["nonce"].as_str().expect("relay nonce A").to_owned();
        let relay_key_a = relay_key_from_pair_link(
            mint_a["pair_link"].as_str().expect("relay pair link A"),
            relay.origin(),
        );
        assert!(
            !solstone_core_sol_link::pairing::nonces::direct_pairing_window_open(
                &solstone_core_sol_link::pairing::nonces::NonceStore::new(&fixture.root),
                pairing_now(),
            ),
            "the relay-only fixture has no direct pairing nonce"
        );

        let error = tls_handshake(test_client_config(&[&rustls::version::TLS13], None), port)
            .await
            .expect_err("an unregistered loopback address cannot claim relay A admission");
        assert!(matches!(
            error.kind(),
            std::io::ErrorKind::InvalidData
                | std::io::ErrorKind::ConnectionAborted
                | std::io::ErrorKind::ConnectionReset
        ));

        let direct = mint_from_loopback(&handle, "direct phone").await;
        let direct_nonce = direct["nonce"].as_str().expect("direct nonce");
        let mut direct_carrier = live_certless_carrier(port)
            .await
            .expect("direct pairing carrier");
        let direct_relay_attempt = post_pair_over_certless_stream(
            &mut direct_carrier,
            Some(&nonce_a),
            serde_json::json!({
                "csr": csr_pem("direct phone against relay A"),
                "device_label": "direct phone against relay A",
            }),
        )
        .await;
        assert_eq!(
            direct_relay_attempt.status, 403,
            "a direct carrier cannot consume relay A"
        );
        let store = solstone_core_sol_link::pairing::nonces::NonceStore::new(&fixture.root);
        assert!(
            solstone_core_sol_link::pairing::nonces::relay_pairing_nonce_open(
                &store,
                &nonce_a,
                pairing_now(),
            ),
            "the rejected direct request does not consume relay A"
        );
        assert_eq!(
            AuthorizationLedger::new(&fixture.root).snapshot().len(),
            0,
            "the rejected direct request does not issue a certificate or mutate the ledger"
        );
        drop(direct_carrier);

        let stale = mint_relay_from_loopback(&handle, "stale relay phone").await;
        let stale_nonce = stale["nonce"]
            .as_str()
            .expect("stale relay nonce")
            .to_owned();
        let stale_relay_key = relay_key_from_pair_link(
            stale["pair_link"].as_str().expect("stale relay pair link"),
            relay.origin(),
        );
        store
            .consume(&stale_nonce, pairing_now())
            .expect("consume stale relay nonce")
            .expect("stale relay nonce was live");
        assert!(
            !solstone_core_sol_link::pairing::nonces::relay_pairing_nonce_open(
                &store,
                &stale_nonce,
                pairing_now(),
            ),
            "the brokered relay authority is stale before Door admission"
        );
        let stale_mobile = fake_mobile_pair_dial(relay.origin(), &stale_relay_key).await;
        let mut stale_carrier = certless_carrier(stale_mobile)
            .await
            .expect("a stale relay is admitted only as a confined pairing peer");
        let mut decoder = FrameDecoder::new();
        let downgrade_path = format!("{}?token={direct_nonce}", spl_core::PAIR_PATH);
        let downgrade_body = serde_json::to_vec(&serde_json::json!({
            "csr": csr_pem("stale relay against direct D"),
            "device_label": "stale relay against direct D",
        }))
        .expect("stale relay downgrade body");
        let downgrade = exchange_over_carrier(
            &mut stale_carrier,
            &mut decoder,
            1,
            "POST",
            &downgrade_path,
            &[("content-type".into(), "application/json".into())],
            &downgrade_body,
        )
        .await
        .expect("an admitted stale relay carrier returns its authorization refusal");
        assert_eq!(
            downgrade.status, 403,
            "a stale brokered relay carrier cannot inherit direct D admission"
        );
        assert!(
            solstone_core_sol_link::pairing::nonces::direct_pairing_window_open(
                &store,
                pairing_now(),
            ),
            "the refused stale relay carrier leaves direct D live"
        );
        assert_eq!(
            AuthorizationLedger::new(&fixture.root).snapshot().len(),
            0,
            "the stale relay authority downgrade is refused before ledger mutation"
        );

        let direct_response = post_pair_over_certless_carrier(
            port,
            Some(direct_nonce),
            serde_json::json!({
                "csr": csr_pem("direct phone"),
                "device_label": "direct phone",
            }),
        )
        .await;
        assert_eq!(
            direct_response.status, 200,
            "direct pairing remains available"
        );
        assert!(
            solstone_core_sol_link::pairing::nonces::relay_pairing_nonce_open(
                &store,
                &nonce_a,
                pairing_now(),
            ),
            "direct pairing does not consume relay A"
        );

        let mint_b = mint_relay_from_loopback(&handle, "relay phone B").await;
        let nonce_b = mint_b["nonce"].as_str().expect("relay nonce B").to_owned();
        let pair_link_b = mint_b["pair_link"]
            .as_str()
            .expect("relay pair link B")
            .to_owned();
        let _ = relay_key_from_pair_link(&pair_link_b, relay.origin());
        let credential = spl_transport::pairing::pair_from_link(
            &pair_link_b,
            "relay phone B",
            &serde_json::Map::new(),
        )
        .await
        .expect("the shipped relay pair-dial client completes the bridge and ceremony");
        assert_eq!(
            spl_transport::tls::pinned_ca_jid(&credential.ca_chain_pem, &credential.ca_fp_prefix)
                .as_deref(),
            Some(credential.instance_id.as_str()),
            "a real journal's stored pairing reads its id from the CA it pins"
        );
        let (_, certificate) =
            parse_x509_pem(credential.client_cert_pem.as_bytes()).expect("issued client PEM");
        let fingerprint = format!("sha256:{}", spl_core::ca::sha256_hex(&certificate.contents));
        // The consumed nonce remains until the next ordinary GC pass, but is
        // no longer live authority and cannot be cancelled or reused.
        let consumed = store
            .peek(&nonce_b)
            .expect("consumed relay nonce remains observable before GC");
        assert!(
            consumed.used,
            "relay nonce was consumed by the pairing ceremony"
        );

        let mint_c = mint_relay_from_loopback(&handle, "relay phone C").await;
        let nonce_c = mint_c["nonce"].as_str().expect("relay nonce C").to_owned();
        let mint_d = mint_relay_from_loopback(&handle, "relay phone D").await;
        let nonce_d = mint_d["nonce"].as_str().expect("relay nonce D").to_owned();
        let relay_key_d = relay_key_from_pair_link(
            mint_d["pair_link"].as_str().expect("relay pair link D"),
            relay.origin(),
        );

        let mobile_a = fake_mobile_pair_dial(relay.origin(), &relay_key_a).await;
        let mut carrier_a = certless_carrier(mobile_a)
            .await
            .expect("relay bridge A reaches certless Door admission");
        let mut decoder = FrameDecoder::new();
        let mut ids = FrameDialer::default();
        let mismatched_path = format!("{}?token={nonce_c}", spl_core::PAIR_PATH);
        let mismatched_body = serde_json::to_vec(&serde_json::json!({
            "csr": csr_pem("relay phone C mismatch"),
            "device_label": "relay phone C mismatch",
        }))
        .expect("mismatched pair request JSON");
        let mismatched = exchange_over_carrier(
            &mut carrier_a,
            &mut decoder,
            ids.allocate(),
            "POST",
            &mismatched_path,
            &[("content-type".into(), "application/json".into())],
            &mismatched_body,
        )
        .await
        .expect("mismatched relay request returns its authorization refusal");
        assert_eq!(mismatched.status, 403, "relay A cannot submit relay C");
        assert!(
            solstone_core_sol_link::pairing::nonces::relay_pairing_nonce_open(
                &store,
                &nonce_c,
                pairing_now(),
            ),
            "relay C remains live after A's mismatched request"
        );
        let mut ledger_after_mismatch = AuthorizationLedger::new(&fixture.root);
        assert_eq!(
            ledger_after_mismatch.snapshot().len(),
            2,
            "the mismatched relay request cannot issue a certificate or mutate the ledger"
        );
        drop(carrier_a);

        let mobile_d = fake_mobile_pair_dial(relay.origin(), &relay_key_d).await;
        let mut carrier_d = certless_carrier(mobile_d)
            .await
            .expect("relay bridge D reaches certless Door admission");
        let confined = exchange_over_carrier(
            &mut carrier_d,
            &mut FrameDecoder::new(),
            1,
            "POST",
            "/app/network/pair-start",
            &[],
            b"{}",
        )
        .await
        .expect("path-confined relay request returns its authorization refusal");
        assert_eq!(
            confined.status, 403,
            "relay admission remains pair-path confined"
        );
        drop(carrier_d);
        let relay_d_revoked_by = Instant::now() + Duration::from_secs(2);
        while solstone_core_sol_link::pairing::nonces::relay_pairing_nonce_open(
            &store,
            &nonce_d,
            pairing_now(),
        ) && Instant::now() < relay_d_revoked_by
        {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        assert!(
            !solstone_core_sol_link::pairing::nonces::relay_pairing_nonce_open(
                &store,
                &nonce_d,
                pairing_now(),
            ),
            "closing the path-confined bridge revokes relay D's exact authority"
        );
        assert_eq!(
            ledger_after_mismatch.snapshot().len(),
            2,
            "the path-confined relay request cannot mutate the ledger"
        );

        let mut ledger = AuthorizationLedger::new(&fixture.root);
        let entries = ledger.snapshot();
        assert_eq!(
            entries.len(),
            2,
            "direct and relay B pairing add one client each"
        );
        assert!(entries.iter().any(|entry| entry.fingerprint == fingerprint));

        handle.shutdown();
    })
    .await
    .expect("relay pairing round trip completes within its bounded timeout");
}

#[tokio::test]
async fn minted_pair_link_drives_the_shipped_client_and_reconnects_as_its_fingerprint() {
    let fixture = Fixture::established(0);
    let handle = serve(options(
        &fixture,
        pairing_router(&fixture, pairing_snapshot()),
        0,
    ))
    .await
    .expect("serve");
    let port = door_port(handle.door_outcome());
    configure_direct_port(&fixture, port);
    let mint = mint_from_loopback(&handle, "paired phone").await;
    let link = mint["pair_link"].as_str().expect("minted pair link");
    let spl_core::pairlink::ParsedPairLink::Direct(parsed) =
        spl_core::pairlink::parse(link).expect("minted direct pair link parses")
    else {
        panic!("same-machine mint emits a direct link");
    };
    assert_eq!(parsed.candidates[0].port, port);
    let credential =
        spl_transport::pairing::pair_from_link(link, "paired phone", &serde_json::Map::new())
            .await
            .expect("shipped pairing client completes ceremony");
    assert_eq!(
        spl_transport::tls::pinned_ca_jid(&credential.ca_chain_pem, &credential.ca_fp_prefix)
            .as_deref(),
        Some(credential.instance_id.as_str()),
        "a real journal's stored pairing reads its id from the CA it pins"
    );
    let (_, certificate) =
        parse_x509_pem(credential.client_cert_pem.as_bytes()).expect("credential cert");
    let fingerprint = format!("sha256:{}", spl_core::ca::sha256_hex(&certificate.contents));
    let mut ledger = AuthorizationLedger::new(&fixture.root);
    assert_eq!(
        ledger
            .get(&fingerprint)
            .expect("paired fingerprint record")
            .fingerprint,
        fingerprint
    );
    TransportClient::new(credential, None)
        .expect("credential has strict mTLS configuration")
        .dial_carrier()
        .await
        .expect("credential reconnects as the linked device");
    handle.shutdown();
}

#[tokio::test]
async fn minted_pair_link_reconnects_after_a_door_restart_with_a_fresh_leaf() {
    let fixture = Fixture::established(1);
    let first = serve(options(
        &fixture,
        pairing_router(&fixture, pairing_snapshot()),
        0,
    ))
    .await
    .expect("first serve");
    let first_port = door_port(first.door_outcome());
    configure_direct_port(&fixture, first_port);
    let mint = mint_from_loopback(&first, "restart phone").await;
    let link = mint["pair_link"].as_str().expect("minted pair link");
    let credential =
        spl_transport::pairing::pair_from_link(link, "restart phone", &serde_json::Map::new())
            .await
            .expect("shipped pairing client completes ceremony");
    let first_chain = presented_chain(&fixture, door_port(first.door_outcome())).await;
    let (_, first_leaf) =
        x509_parser::parse_x509_certificate(first_chain[0].as_ref()).expect("first leaf parses");
    let restart_port = door_port(first.door_outcome());
    join_door(first).await;
    let second = serve(options(
        &fixture,
        pairing_router(&fixture, pairing_snapshot()),
        restart_port,
    ))
    .await
    .expect("second serve starts");
    assert_eq!(door_port(second.door_outcome()), restart_port);
    let second_chain = presented_chain(&fixture, door_port(second.door_outcome())).await;
    let (_, second_leaf) =
        x509_parser::parse_x509_certificate(second_chain[0].as_ref()).expect("second leaf parses");
    assert_ne!(
        first_leaf.raw_serial(),
        second_leaf.raw_serial(),
        "a restart that reused the first leaf would make this reconnect test pass vacuously"
    );
    TransportClient::new(credential, None)
        .expect("credential has strict mTLS configuration")
        .dial_carrier()
        .await
        .expect("stored credential reconnects after the door reminted its leaf");
    second.shutdown();
}

#[cfg(unix)]
#[tokio::test]
async fn ceremony_preserves_ca_burns_nonces_and_emits_distinct_label_notices() {
    let fixture = Fixture::established(0);
    let health = fixture.root.join("health");
    std::fs::create_dir(&health).expect("health directory");
    let socket = health.join("callosum.sock");
    let listener = tokio::net::UnixListener::bind(&socket).expect("Callosum listener");
    let notices = tokio::spawn(collect_callosum_events(
        listener,
        &["pair_complete", "raise"],
        4,
    ));
    let handle = serve(options(
        &fixture,
        pairing_router(&fixture, pairing_snapshot()),
        0,
    ))
    .await
    .expect("serve");
    let ca_before = tree_paths(&fixture.root.join("link/ca"))
        .into_iter()
        .map(|path| {
            (
                path.strip_prefix(&fixture.root)
                    .expect("relative")
                    .to_path_buf(),
                std::fs::read(path).expect("CA bytes"),
            )
        })
        .collect::<Vec<_>>();
    let first_mint = mint_from_loopback(&handle, "collision").await;
    // Keep another minted nonce live while exercising the consumed-nonce
    // refusal through the door: confinement correctly closes a carrier only
    // when this is the final nonce.
    let second_mint = mint_from_loopback(&handle, "collision").await;
    let link_before = tree_paths(&fixture.root.join("link"))
        .into_iter()
        .map(|path| {
            path.strip_prefix(fixture.root.join("link"))
                .expect("link relative")
                .to_path_buf()
        })
        .collect::<Vec<_>>();
    let first_nonce = first_mint["nonce"].as_str().expect("first nonce");
    let first = post_pair_over_certless_carrier(
        door_port(handle.door_outcome()),
        None,
        serde_json::json!({
            "nonce": first_nonce,
            "csr": csr_pem("collision"),
            "device_label": "collision",
            "arbitrary_unknown_top_level_field": {"accepted": true},
        }),
    )
    .await;
    assert_eq!(first.status, 200, "unknown fields remain accepted");
    let first_pair: spl_core::PairResponse =
        serde_json::from_slice(&first.body).expect("first pair response");
    let retry = post_pair_over_certless_carrier(
        door_port(handle.door_outcome()),
        Some(first_nonce),
        serde_json::json!({"csr": csr_pem("retry"), "device_label": "collision"}),
    )
    .await;
    assert_eq!(retry.status, 410, "successful ceremony burns its nonce");

    let failed_mint = mint_from_loopback(&handle, "failed phone").await;
    let failed_nonce = failed_mint["nonce"].as_str().expect("failed nonce");
    let ledger_before_failed_phone = AuthorizationLedger::new(&fixture.root).snapshot();
    let failed_phone = post_pair_over_certless_carrier(
        door_port(handle.door_outcome()),
        Some(failed_nonce),
        serde_json::json!({"csr":"not a CSR","device_label":"failed phone"}),
    )
    .await;
    assert_eq!(failed_phone.status, 400, "invalid phone CSR refuses");
    assert_eq!(
        AuthorizationLedger::new(&fixture.root).snapshot(),
        ledger_before_failed_phone,
        "failed phone ceremony adds no ledger artifact"
    );
    let failed_retry = post_pair_over_certless_carrier(
        door_port(handle.door_outcome()),
        Some(failed_nonce),
        serde_json::json!({"csr":csr_pem("failed retry"),"device_label":"failed phone"}),
    )
    .await;
    assert_eq!(
        failed_retry.status, 410,
        "failed phone ceremony also burns its nonce"
    );

    let second_nonce = second_mint["nonce"].as_str().expect("second nonce");
    // The peer role is retired: minting one is refused before any nonce exists.
    let peer_request = serde_json::json!({"device_label":"peer", "role":"peer"});
    let (peer_status, peer_mint_body) = loopback_json_request(
        handle.loopback_ipv4_addr(),
        "POST",
        "/app/network/pair-start",
        &peer_request,
    )
    .await;
    assert_eq!(peer_status, 400);
    let peer_mint: serde_json::Value =
        serde_json::from_slice(&peer_mint_body).expect("peer mint refusal JSON");
    assert_eq!(peer_mint["reason_code"], "pairing_request_invalid");
    assert_eq!(peer_mint["detail"], "role is invalid");
    let second = post_pair_over_certless_carrier(
        door_port(handle.door_outcome()),
        Some(second_nonce),
        serde_json::json!({
            "csr": csr_pem("collision"),
            "device_label": "collision",
        }),
    )
    .await;
    assert_eq!(second.status, 200);

    let ca_after = tree_paths(&fixture.root.join("link/ca"))
        .into_iter()
        .map(|path| {
            (
                path.strip_prefix(&fixture.root)
                    .expect("relative")
                    .to_path_buf(),
                std::fs::read(path).expect("CA bytes"),
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(
        ca_after, ca_before,
        "ceremony never rewrites committed CA material"
    );
    let link_after = tree_paths(&fixture.root.join("link"))
        .into_iter()
        .map(|path| {
            path.strip_prefix(fixture.root.join("link"))
                .expect("link relative")
                .to_path_buf()
        })
        .collect::<Vec<_>>();
    let new_paths = link_after
        .into_iter()
        .filter(|path| !link_before.contains(path))
        .collect::<Vec<_>>();
    assert!(
        new_paths
            .iter()
            .all(|path| path == std::path::Path::new("authorized_clients.json.lock")),
        "unexpected pairing files: {new_paths:?}"
    );
    let mut ledger = AuthorizationLedger::new(&fixture.root);
    let entries = ledger.snapshot();
    assert_eq!(entries.len(), 2, "a refused role adds no ledger entry");
    assert_eq!(entries[0].display_label(), "collision");
    assert_eq!(entries[0].label_ordinal, 1);
    assert_eq!(entries[1].display_label(), "collision (2)");
    assert_eq!(entries[1].label_ordinal, 2);
    assert_eq!(entries[0].fingerprint, first_pair.fingerprint);
    let (notices, access): (Vec<_>, Vec<_>) = notices
        .await
        .expect("notice task")
        .into_iter()
        .partition(|message| message["event"] == "pair_complete");
    // Each successful ceremony, and only those, tells the owner a device can
    // now reach the journal, under the new client id it was issued.
    let mut access_keys = access
        .iter()
        .map(|notice| {
            assert_eq!(notice["tract"], "owner_notice");
            assert_eq!(notice["action"], "/app/network");
            assert!(
                notice["title"]
                    .as_str()
                    .expect("title")
                    .contains("collision"),
                "the notice names the device by its label"
            );
            for words in [&notice["title"], &notice["message"]] {
                let words = words.as_str().expect("owner words");
                assert!(!words.contains("sha256"), "{words}");
            }
            assert_eq!(notice["record"], "event");
            assert_eq!(notice["action"], "/app/network");
            let target = notice["history_target"].as_str().expect("history target");
            assert!(target.starts_with("/app/network?highlight="), "{target}");
            let occurrence = target
                .strip_prefix("/app/network?highlight=")
                .expect("highlight");
            assert_eq!(occurrence.len(), 32, "{target}");
            assert!(
                occurrence
                    .bytes()
                    .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')),
                "{target}"
            );
            assert!(!notice["key"].as_str().expect("key").contains("sha256"));
            notice["key"].as_str().expect("key").to_owned()
        })
        .collect::<Vec<_>>();
    access_keys.sort();
    let facts: serde_json::Value = serde_json::from_slice(
        &fs::read(fixture.root.join("health/access-notice-facts.json")).expect("facts"),
    )
    .expect("facts json");
    let fact_text = facts.to_string();
    for entry in &entries {
        assert!(
            !fact_text.contains(&entry.fingerprint),
            "the fact file keeps the fingerprint out"
        );
    }
    let mut expected_keys = entries
        .iter()
        .map(|entry| {
            let lookup = Sha256::digest(entry.fingerprint.as_bytes())
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect::<String>();
            let occurrence = facts["facts"]
                .as_array()
                .expect("facts")
                .iter()
                .find(|row| row["kind"] == "device" && row["lookup"] == lookup)
                .and_then(|row| row["occurrence"].as_str())
                .expect("occurrence for this device");
            format!("access:{occurrence}")
        })
        .collect::<Vec<_>>();
    expected_keys.sort();
    assert_eq!(access_keys, expected_keys);
    let titles = access
        .iter()
        .map(|notice| notice["title"].as_str().expect("title"))
        .collect::<Vec<_>>();
    assert!(titles.iter().any(|title| title.contains("collision (2)")));
    assert_eq!(notices.len(), 2);
    assert_eq!(notices[0]["tract"], "link");
    assert_eq!(notices[0]["event"], "pair_complete");
    assert_eq!(notices[0]["device_label"], "collision");
    assert_eq!(notices[1]["device_label"], "collision (2)");
    handle.shutdown();
}

#[test]
fn production_pairing_paths_do_not_create_ca_material() {
    // Scope this check to the handlers and their direct pairing-domain callee,
    // not a repo-wide grep: fixtures legitimately generate CAs elsewhere.
    let handler = include_str!("../src/network.rs")
        .split("#[cfg(test)]")
        .next()
        .expect("production handler source");
    let domain = include_str!("../../solstone-core-sol-link/src/pairing/mod.rs")
        .split("#[cfg(all(test, feature = \"full-tests\"))]")
        .next()
        .expect("production pairing source");
    let committed = include_str!("../../solstone-core-sol-link/src/committed.rs")
        .split("#[cfg(all(test, feature = \"full-tests\"))]")
        .next()
        .expect("production committed identity source");
    let attestation = include_str!("../../solstone-core-sol-link/src/pairing/attestation.rs")
        .split("#[cfg(all(test, not(feature = \"full-tests\")))]")
        .next()
        .expect("production attestation source");
    let signing = include_str!("../../solstone-core-sol-link/src/ca.rs")
        .split("pub fn sign_csr")
        .nth(1)
        .expect("signing direct callee")
        .split("#[cfg(all(test, not(feature = \"full-tests\")))]")
        .next()
        .expect("production signing source");
    assert!(!handler.contains("generate_ca"));
    assert!(!domain.contains("generate_ca"));
    assert!(!committed.contains("generate_ca"));
    assert!(!attestation.contains("generate_ca"));
    assert!(!signing.contains("generate_ca"));
}

#[cfg(all(
    feature = "spl2",
    any(target_os = "linux", target_os = "macos", windows)
))]
#[tokio::test]
async fn managed_bind_reserves_the_root_before_loopback_and_releases_after_join() {
    use solstone_core_sol_link::pairing::nonces::{NonceStore, relay_pairing_nonce_open};
    let fixture = Fixture::established(1);
    let occupied = std::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let port = occupied.local_addr().unwrap().port();
    let start = |port| {
        let mut opts = options(&fixture, router(fixture.root.clone()), 0);
        opts.loopback_port = port;
        serve(opts)
    };
    let first = solstone_core_convey_shell::bind_embedded_device_door(
        fixture.root.clone(),
        std::net::SocketAddrV4::new(Ipv4Addr::LOCALHOST, 0),
        None,
    )
    .await
    .unwrap();
    let windows = NonceStore::new(&fixture.root);
    windows
        .add_relay("window".into(), "phone".into(), "".into(), pairing_now())
        .unwrap();
    for attempt in [port, 0] {
        assert!(start(attempt).await.is_err());
        assert!(relay_pairing_nonce_open(&windows, "window", pairing_now()));
    }
    first.shutdown_and_wait().await;
    assert!(start(port).await.is_err());
    assert!(!relay_pairing_nonce_open(&windows, "window", pairing_now()));
    start(0).await.unwrap().shutdown();
}

#[tokio::test]
async fn ac11_tls12_only_client_is_refused() {
    let fixture = Fixture::established(1);
    let config = test_client_config(&[&rustls::version::TLS12], Some(fixture.client_identity(0)));
    let handle = serve(options(&fixture, router(fixture.root.clone()), 0))
        .await
        .expect("serve");
    assert!(
        tls_handshake(config, door_port(handle.door_outcome()))
            .await
            .is_err()
    );
    handle.shutdown();
}

async fn assert_bad_ledger_refused(fixture: &Fixture, clients: usize) {
    let handle = serve(options(fixture, router(fixture.root.clone()), 0))
        .await
        .unwrap();
    if cfg!(feature = "spl2") {
        assert!(matches!(
            handle.door_outcome(),
            DoorOutcome::Withheld(DoorWithheldReason::JournalUnavailable)
        ));
    } else {
        let port = door_port(handle.door_outcome());
        for client in 0..clients {
            assert!(request_result(fixture, client, port).await.is_err());
        }
    }
    handle.shutdown();
}

#[cfg(feature = "spl2")]
#[tokio::test]
async fn loose_ledger_refuses_a_listed_device_until_permissions_are_corrected() {
    use std::os::unix::fs::PermissionsExt;
    let fixture = Fixture::established(1);
    let ledger = fixture.root.join("link/authorized_clients.json");
    let bytes = fs::read(&ledger).unwrap();
    let mode = || fs::metadata(&ledger).unwrap().permissions().mode() & 0o777;
    let original = mode();
    let start = || serve(options(&fixture, router(fixture.root.clone()), 0));
    fs::set_permissions(&ledger, fs::Permissions::from_mode(0o644)).unwrap();
    // A fixed-mode drive cannot represent the loose-copy case. It must still
    // admit this peer in the positive control below.
    if mode() != original {
        assert_eq!(original, 0o600);
        assert_eq!(mode(), 0o644);
        let handle = start().await.unwrap();
        let port = door_port(handle.door_outcome());
        assert!(request_result(&fixture, 0, port).await.is_err());
        assert_eq!(mode(), 0o644);
        assert_eq!(fs::read(&ledger).unwrap(), bytes);
        join_door(handle).await;
        fs::set_permissions(&ledger, fs::Permissions::from_mode(0o600)).unwrap();
    }
    let handle = start().await.unwrap();
    assert!(start().await.is_err());
    assert_eq!(
        request_result(&fixture, 0, door_port(handle.door_outcome()))
            .await
            .unwrap()
            .status,
        200
    );
    join_door(handle).await;
}

#[tokio::test]
async fn ac6_unreadable_ledger_is_refused() {
    let fixture = Fixture::established(1);
    fixture.induce_unreadable_authorization();
    assert_eq!(ledger_posture(&fixture), AuthorizedClientsRead::Unreadable);
    assert_bad_ledger_refused(&fixture, 1).await;
}

#[tokio::test]
async fn ac6_malformed_ledger_is_refused() {
    let fixture = Fixture::established(1);
    fixture.induce_malformed_authorization();
    assert_eq!(ledger_posture(&fixture), AuthorizedClientsRead::Malformed);
    assert_bad_ledger_refused(&fixture, 1).await;
}

#[tokio::test]
async fn ac6_duplicate_cid_ledger_is_refused() {
    let fixture = Fixture::established(2);
    fixture.induce_duplicate_cid_authorization();
    assert_eq!(
        ledger_posture(&fixture),
        AuthorizedClientsRead::DuplicateCid
    );
    assert_bad_ledger_refused(&fixture, 2).await;
}

#[tokio::test]
async fn ac7_missing_ledger_is_refused() {
    let fixture = Fixture::established(1);
    std::fs::remove_file(fixture.root.join("link/authorized_clients.json"))
        .expect("authorization removes");
    assert_eq!(ledger_posture(&fixture), AuthorizedClientsRead::Missing);
    let handle = serve(options(&fixture, router(fixture.root.clone()), 0))
        .await
        .expect("serve");
    assert!(
        request_result(&fixture, 0, door_port(handle.door_outcome()))
            .await
            .is_err()
    );
    handle.shutdown();
}

#[tokio::test]
async fn ac9_revocation_refuses_a_new_connection_after_the_present_transition() {
    let fixture = Fixture::established(1);
    assert!(matches!(
        ledger_posture(&fixture),
        AuthorizedClientsRead::Present(_)
    ));
    let handle = serve(options(&fixture, router(fixture.root.clone()), 0))
        .await
        .expect("serve");
    let port = door_port(handle.door_outcome());
    assert!(request_result(&fixture, 0, port).await.is_ok());
    fixture.remove_authorization(0);
    assert_eq!(
        ledger_posture(&fixture),
        AuthorizedClientsRead::Present(Vec::new())
    );
    let refused = tokio::time::timeout(Duration::from_secs(3), async {
        loop {
            if request_result(&fixture, 0, port).await.is_err() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    })
    .await;
    assert!(refused.is_ok(), "new dial did not observe revocation");
    handle.shutdown();
}

#[tokio::test]
async fn ac3_handshake_uses_the_ledger_while_publication_is_stale() {
    let fixture = Fixture::established(1);
    let (sender, publication) = watch::channel(DeviceDoorAuthorization::from(
        AuthorizedClientsRead::Missing,
    ));
    let mut handle = solstone_core_convey_shell::bind_with_authorization(
        options(&fixture, router(fixture.root.clone()), 0),
        solstone_core_convey_shell::authorization_gate::DoorRouter::unconfined(router(
            fixture.root.clone(),
        )),
        sender,
    )
    .await
    .expect("serve");
    let port = door_port(handle.door_outcome());
    let cid = format!("sha256:{}", spl_core::ca::sha256_hex(fixture.client_der(0)));

    let established = tokio::time::timeout(Duration::from_secs(3), async {
        loop {
            if matches!(
                publication.borrow().as_read(),
                AuthorizedClientsRead::Present(entries)
                    if entries.iter().any(|entry| entry.fingerprint == cid)
            ) {
                return;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
    })
    .await;
    assert!(
        established.is_ok(),
        "publisher never reported the listed client"
    );

    assert!(fixture.remove_authorization(0).authorized_removed);
    assert!(matches!(
        publication.borrow().as_read(),
        AuthorizedClientsRead::Present(entries)
            if entries.iter().any(|entry| entry.fingerprint == cid)
    ));
    assert!(
        fresh_door_connection_is_refused(&fixture, port).await,
        "the TLS verifier must read the ledger instead of the stale publication"
    );
    handle.stop_authorization_refresh().await;
    handle.shutdown();
}

#[tokio::test]
async fn ac4_each_carrier_snapshots_a_fresh_ledger_read() {
    let fixture = Fixture::established(1);
    let handshake_authorization_read_ticks = Arc::new(AtomicU64::new(0));
    let (sender, _) = watch::channel(DeviceDoorAuthorization::from(
        AuthorizedClientsRead::Missing,
    ));
    let mut handle = solstone_core_convey_shell::bind_with_authorization(
        ConveyServeOptions {
            journal_root: fixture.root.clone(),
            loopback_port: 0,
            door_port: 0,
            handshake_timeout: Duration::from_secs(2),
            stream_stall_timeout: Duration::from_secs(2),
            router: router(fixture.root.clone()),
            carrier_loop_iterations: Arc::new(AtomicU64::new(0)),
            handshake_authorization_read_ticks: handshake_authorization_read_ticks.clone(),
        },
        solstone_core_convey_shell::authorization_gate::DoorRouter::unconfined(router(
            fixture.root.clone(),
        )),
        sender,
    )
    .await
    .expect("serve");
    let port = door_port(handle.door_outcome());
    let before = handshake_authorization_read_ticks.load(Ordering::Relaxed);

    drop(live_carrier(&fixture, port).await);
    handle.stop_authorization_refresh().await;
    assert!(fixture.remove_authorization(0).authorized_removed);
    assert_eq!(
        ledger_posture(&fixture),
        AuthorizedClientsRead::Present(Vec::new())
    );
    assert!(fresh_door_connection_is_refused(&fixture, port).await);
    fixture.restore_authorization(0);
    drop(live_carrier(&fixture, port).await);

    // These three dials are the only carriers against this door in this window.
    assert_eq!(
        handshake_authorization_read_ticks.load(Ordering::Relaxed) - before,
        3
    );
    handle.shutdown();
}

#[tokio::test]
async fn ac5b_non_regular_handshake_ledger_fails_closed_and_recovers() {
    let fixture = Fixture::established(1);
    let (sender, _) = watch::channel(DeviceDoorAuthorization::from(
        AuthorizedClientsRead::Missing,
    ));
    let mut handle = solstone_core_convey_shell::bind_with_authorization(
        options(&fixture, router(fixture.root.clone()), 0),
        solstone_core_convey_shell::authorization_gate::DoorRouter::unconfined(router(
            fixture.root.clone(),
        )),
        sender,
    )
    .await
    .expect("serve");
    let port = door_port(handle.door_outcome());
    handle.stop_authorization_refresh().await;
    let path = fixture.root.join("link/authorized_clients.json");

    let _warn_capture = warn_capture::install_and_clear();
    log::warn!("handshake warn capture control");
    assert!(warn_capture::contains("warn capture control"));
    warn_capture::clear();
    let started = Instant::now();
    let result = {
        let _fifo = BlockingAuthorizationFifo::replace(path);
        tls_handshake(fixture.client_config(0), port).await
    };
    assert!(
        started.elapsed() < Duration::from_secs(1),
        "non-regular ledger must be rejected before it can block"
    );
    assert_tls_alert(result, rustls::AlertDescription::CertificateUnknown);
    assert!(!warn_capture::contains(
        "handshake authorization read timed out"
    ));

    warn_capture::clear();
    fixture.restore_authorization(0);
    drop(live_carrier(&fixture, port).await);
    assert!(
        !warn_capture::contains("handshake authorization read timed out"),
        "restored regular ledger must not emit the timeout warning"
    );
    handle.shutdown();
}

#[tokio::test]
async fn ac7b_stale_publication_does_not_close_a_freshly_admitted_carrier() {
    let fixture = Fixture::established(1);
    assert!(fixture.remove_authorization(0).authorized_removed);
    let (sender, receiver) = watch::channel(DeviceDoorAuthorization::from(
        AuthorizedClientsRead::Missing,
    ));
    let publication = receiver.clone();
    let door_router = authorized_router(fixture.root.clone(), receiver);
    let mut handle = bind_with_authorization(
        options(&fixture, router(fixture.root.clone()), 0),
        door_router,
        sender,
    )
    .await
    .expect("serve");
    assert_eq!(
        publication.borrow().as_read(),
        &AuthorizedClientsRead::Present(Vec::new()),
        "the stopped publisher retains the pre-restore revocation"
    );
    handle.stop_authorization_refresh().await;
    fixture.restore_authorization(0);

    // On origin/main this stale `Present([])` publication rejects the TLS
    // handshake. Without D6, the fresh handshake succeeds but this first
    // ready watch notification can close the carrier before request two.
    let mut carrier = live_carrier(&fixture, door_port(handle.door_outcome())).await;
    let mut decoder = FrameDecoder::new();
    let mut dialer = FrameDialer::default();
    let first = get_over_carrier(
        &mut carrier,
        &mut decoder,
        &mut dialer,
        "/api/system/status",
    )
    .await;
    assert_eq!(first.status, 200);
    // The first response is fully assembled before this second request wakes
    // `accept_stream`, making the stale watch arm deterministically ready.
    let second = get_over_carrier(
        &mut carrier,
        &mut decoder,
        &mut dialer,
        "/api/system/status",
    )
    .await;
    assert_eq!(second.status, 200);
    handle.shutdown();
}

#[tokio::test]
async fn ac8_dead_publisher_keeps_existing_and_fresh_carriers_usable() {
    let fixture = Fixture::established(1);
    let (sender, receiver) = watch::channel(DeviceDoorAuthorization::from(
        AuthorizedClientsRead::Missing,
    ));
    let mut publication = receiver.clone();
    let door_router = authorized_router(fixture.root.clone(), receiver);
    let mut handle = bind_with_authorization(
        options(&fixture, router(fixture.root.clone()), 0),
        door_router,
        sender,
    )
    .await
    .expect("serve");
    let port = door_port(handle.door_outcome());
    let mut existing = live_carrier(&fixture, port).await;
    handle.stop_authorization_refresh().await;
    publication.borrow_and_update();
    assert!(
        tokio::time::timeout(Duration::from_millis(600), publication.changed())
            .await
            .is_err(),
        "the stopped door publisher must not update its own authorization watch"
    );

    let mut existing_decoder = FrameDecoder::new();
    let mut existing_dialer = FrameDialer::default();
    assert_eq!(
        get_over_carrier(
            &mut existing,
            &mut existing_decoder,
            &mut existing_dialer,
            "/api/system/status",
        )
        .await
        .status,
        200
    );

    let mut fresh = live_carrier(&fixture, port).await;
    tokio::time::sleep(Duration::from_secs(1)).await;
    let mut fresh_decoder = FrameDecoder::new();
    let mut fresh_dialer = FrameDialer::default();
    assert_eq!(
        get_over_carrier(
            &mut fresh,
            &mut fresh_decoder,
            &mut fresh_dialer,
            "/api/system/status",
        )
        .await
        .status,
        200
    );
    handle.shutdown();
}

#[tokio::test]
async fn ac9_dead_publisher_leaves_gate_and_boot_asset_behavior_intact() {
    let fixture = Fixture::established(1);
    let (sender, receiver) = watch::channel(DeviceDoorAuthorization::from(
        AuthorizedClientsRead::Missing,
    ));
    let door_router = authorized_router(fixture.root.clone(), receiver);
    let mut handle = bind_with_authorization(
        options(&fixture, router(fixture.root.clone()), 0),
        door_router,
        sender,
    )
    .await
    .expect("serve");
    let port = door_port(handle.door_outcome());
    let mut carrier = live_carrier(&fixture, port).await;
    let mut decoder = FrameDecoder::new();
    let mut dialer = FrameDialer::default();
    assert_eq!(
        get_over_carrier(
            &mut carrier,
            &mut decoder,
            &mut dialer,
            "/api/system/status",
        )
        .await
        .status,
        200
    );

    handle.stop_authorization_refresh().await;
    assert!(fixture.remove_authorization(0).authorized_removed);
    assert_eq!(
        get_over_carrier(
            &mut carrier,
            &mut decoder,
            &mut dialer,
            "/api/system/status",
        )
        .await
        .status,
        403
    );
    assert!(fresh_door_connection_is_refused(&fixture, port).await);
    for path in ["/favicon.ico", "/static/shell.html"] {
        assert_eq!(
            get_over_carrier(&mut carrier, &mut decoder, &mut dialer, path)
                .await
                .status,
            200,
            "{path} remains a boot-asset exemption"
        );
    }
    handle.shutdown();
}

#[tokio::test]
async fn ac10_closed_publisher_does_not_spin_the_carrier_loop() {
    let fixture = Fixture::established(1);
    let carrier_loop_iterations = Arc::new(AtomicU64::new(0));
    let (sender, receiver) = watch::channel(DeviceDoorAuthorization::from(
        AuthorizedClientsRead::Missing,
    ));
    let door_router = authorized_router(fixture.root.clone(), receiver);
    let mut handle = bind_with_authorization(
        ConveyServeOptions {
            journal_root: fixture.root.clone(),
            loopback_port: 0,
            door_port: 0,
            handshake_timeout: Duration::from_secs(2),
            stream_stall_timeout: Duration::from_secs(2),
            router: router(fixture.root.clone()),
            carrier_loop_iterations: carrier_loop_iterations.clone(),
            handshake_authorization_read_ticks: Arc::new(AtomicU64::new(0)),
        },
        door_router,
        sender,
    )
    .await
    .expect("serve");
    let mut carrier = live_carrier(&fixture, door_port(handle.door_outcome())).await;
    handle.stop_authorization_refresh().await;

    // Exactly one carrier is open for this entire measurement window; no
    // other dial may contribute to this per-door-start counter.
    let t0 = tokio::time::timeout(Duration::from_secs(2), async {
        for _ in 0..10 {
            let before = carrier_loop_iterations.load(Ordering::Relaxed);
            tokio::time::sleep(Duration::from_millis(100)).await;
            if carrier_loop_iterations.load(Ordering::Relaxed) == before {
                return before;
            }
        }
        panic!("carrier loop did not become idle after publisher closure");
    })
    .await
    .expect("carrier loop stabilization is bounded");
    tokio::time::sleep(Duration::from_secs(1)).await;
    assert_eq!(carrier_loop_iterations.load(Ordering::Relaxed), t0);

    let mut decoder = FrameDecoder::new();
    let mut dialer = FrameDialer::default();
    assert_eq!(
        get_over_carrier(
            &mut carrier,
            &mut decoder,
            &mut dialer,
            "/api/system/status",
        )
        .await
        .status,
        200
    );
    let before_requests = carrier_loop_iterations.load(Ordering::Relaxed);
    for _ in 0..5 {
        assert_eq!(
            get_over_carrier(
                &mut carrier,
                &mut decoder,
                &mut dialer,
                "/api/system/status",
            )
            .await
            .status,
            200
        );
    }
    assert!(
        carrier_loop_iterations.load(Ordering::Relaxed) - before_requests >= 5,
        "request work advances the same counter"
    );
    handle.shutdown();
}

#[tokio::test]
async fn ac13_python_shaped_state_with_and_without_locked_at_opens_the_door() {
    for locked_at in [None, Some("2026-01-01T00:00:00Z")] {
        let fixture = Fixture::established(1);
        let state: serde_json::Value = serde_json::from_slice(
            &std::fs::read(fixture.root.join("link/state.json")).expect("state reads"),
        )
        .expect("state parses");
        let instance_id = state["instance_id"].as_str().expect("instance");
        // These are deliberately hand-written, verbatim Python-shaped literals.
        let python_state = match locked_at {
            None => r#"{"instance_id":"__INSTANCE_ID__","home_label":"test home"}"#,
            Some(_) => r#"{"instance_id":"__INSTANCE_ID__","home_label":"test home","locked_at":"2026-01-01T00:00:00Z"}"#,
        }
        .replace("__INSTANCE_ID__", instance_id);
        std::fs::write(fixture.root.join("link/state.json"), python_state)
            .expect("Python-shaped state writes");
        let handle = serve(options(&fixture, router(fixture.root.clone()), 0))
            .await
            .expect("serve");
        let chain = presented_chain(&fixture, door_port(handle.door_outcome())).await;
        assert_eq!(chain[1].as_ref(), fixture.ca_der());
        handle.shutdown();
    }
}

#[tokio::test]
async fn ac15_absent_ca_withholds_door_without_minting_link_material() {
    let fixture = Fixture::established(0);
    std::fs::remove_dir_all(fixture.root.join("link/ca")).expect("CA removes");
    let before = tree(&fixture.root.join("link"));
    let handle = serve(options(&fixture, router(fixture.root.clone()), 0))
        .await
        .expect("loopback serves");
    assert!(matches!(
        handle.door_outcome(),
        DoorOutcome::Withheld(DoorWithheldReason::CommittedIdentityUnavailable)
    ));
    let after = tree(&fixture.root.join("link"))
        .into_iter()
        .filter(|path| path != Path::new("nonces.json.lock"))
        .collect::<Vec<_>>();
    assert_eq!(after, before);
    handle.shutdown();
}

#[tokio::test]
async fn ac10_revocation_closes_the_already_open_carrier_without_redial() {
    let fixture = Fixture::established(1);
    let handle = serve(options(&fixture, router(fixture.root.clone()), 0))
        .await
        .expect("serve");
    let mut carrier = live_carrier(&fixture, door_port(handle.door_outcome())).await;
    let mut decoder = FrameDecoder::new();
    let mut ids = FrameDialer::default();
    assert!(
        exchange_over_carrier(
            &mut carrier,
            &mut decoder,
            ids.allocate(),
            "GET",
            "/api/system/status",
            &[],
            &[]
        )
        .await
        .is_ok()
    );
    fixture.remove_authorization(0);
    assert_eq!(
        ledger_posture(&fixture),
        AuthorizedClientsRead::Present(Vec::new())
    );
    let transitioned = tokio::time::timeout(Duration::from_secs(3), async {
        loop {
            if exchange_over_carrier(
                &mut carrier,
                &mut decoder,
                ids.allocate(),
                "GET",
                "/api/system/status",
                &[],
                &[],
            )
            .await
            .is_err()
            {
                break;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    })
    .await;
    assert!(
        transitioned.is_ok(),
        "the same TLS carrier did not close after revocation"
    );
    handle.shutdown();
}

#[tokio::test]
async fn ac10_transient_unreadable_posture_does_not_close_admitted_carrier() {
    let fixture = Fixture::established(1);
    let handle = serve(options(&fixture, router(fixture.root.clone()), 0))
        .await
        .expect("serve");
    let mut carrier = live_carrier(&fixture, door_port(handle.door_outcome())).await;
    let mut decoder = FrameDecoder::new();
    let mut ids = FrameDialer::default();
    assert!(
        exchange_over_carrier(
            &mut carrier,
            &mut decoder,
            ids.allocate(),
            "GET",
            "/api/system/status",
            &[],
            &[]
        )
        .await
        .is_ok()
    );
    let authorization = fixture.root.join("link/authorized_clients.json");
    fixture.induce_unreadable_authorization();
    assert_eq!(ledger_posture(&fixture), AuthorizedClientsRead::Unreadable);
    tokio::time::sleep(Duration::from_millis(1_600)).await;
    assert!(
        exchange_over_carrier(
            &mut carrier,
            &mut decoder,
            ids.allocate(),
            "GET",
            "/api/system/status",
            &[],
            &[]
        )
        .await
        .is_ok(),
        "unreadable posture closed an admitted carrier"
    );
    std::fs::remove_dir(&authorization).expect("unreadable directory removes");
    std::fs::write(&authorization, b"[]").expect("definite revocation writes");
    assert_eq!(
        ledger_posture(&fixture),
        AuthorizedClientsRead::Present(Vec::new())
    );
    let transitioned = tokio::time::timeout(Duration::from_secs(3), async {
        loop {
            if exchange_over_carrier(
                &mut carrier,
                &mut decoder,
                ids.allocate(),
                "GET",
                "/api/system/status",
                &[],
                &[],
            )
            .await
            .is_err()
            {
                break;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    })
    .await;
    assert!(
        transitioned.is_ok(),
        "definite Present removal did not close carrier"
    );
    handle.shutdown();
}

#[tokio::test]
async fn ac10_transient_duplicate_cid_posture_does_not_close_admitted_carrier() {
    let fixture = Fixture::established(1);
    let handle = serve(options(&fixture, router(fixture.root.clone()), 0))
        .await
        .expect("serve");
    let mut carrier = live_carrier(&fixture, door_port(handle.door_outcome())).await;
    let mut decoder = FrameDecoder::new();
    let mut ids = FrameDialer::default();
    assert!(
        exchange_over_carrier(
            &mut carrier,
            &mut decoder,
            ids.allocate(),
            "GET",
            "/api/system/status",
            &[],
            &[]
        )
        .await
        .is_ok()
    );
    let authorization = fixture.root.join("link/authorized_clients.json");
    fixture.induce_duplicate_cid_authorization();
    assert_eq!(
        ledger_posture(&fixture),
        AuthorizedClientsRead::DuplicateCid
    );
    tokio::time::sleep(Duration::from_millis(1_600)).await;
    assert!(
        exchange_over_carrier(
            &mut carrier,
            &mut decoder,
            ids.allocate(),
            "GET",
            "/api/system/status",
            &[],
            &[]
        )
        .await
        .is_ok(),
        "duplicate-CID posture closed an admitted carrier"
    );
    std::fs::remove_file(&authorization).expect("duplicate ledger removes");
    std::fs::write(&authorization, b"[]").expect("definite revocation writes");
    assert_eq!(
        ledger_posture(&fixture),
        AuthorizedClientsRead::Present(Vec::new())
    );
    let transitioned = tokio::time::timeout(Duration::from_secs(3), async {
        loop {
            if exchange_over_carrier(
                &mut carrier,
                &mut decoder,
                ids.allocate(),
                "GET",
                "/api/system/status",
                &[],
                &[],
            )
            .await
            .is_err()
            {
                break;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    })
    .await;
    assert!(
        transitioned.is_ok(),
        "definite Present removal did not close carrier"
    );
    handle.shutdown();
}

#[cfg(unix)]
#[tokio::test]
async fn ac21_handshake_touches_native_devices_ledger_and_emits_callosum() {
    let fixture = Fixture::established(1);
    let health = fixture.root.join("health");
    std::fs::create_dir(&health).expect("health directory");
    let socket = health.join("callosum.sock");
    let listener = tokio::net::UnixListener::bind(&socket).expect("Callosum listener");
    let received = tokio::spawn(collect_callosum_events(listener, &["last_seen"], 1));
    let handle = serve(options(&fixture, router(fixture.root.clone()), 0))
        .await
        .expect("serve");
    let port = door_port(handle.door_outcome());
    assert!(request_result(&fixture, 0, port).await.is_ok());
    let cid = format!("sha256:{}", spl_core::ca::sha256_hex(fixture.client_der(0)));
    let message = received
        .await
        .expect("Callosum task")
        .into_iter()
        .next()
        .expect("last_seen message");
    assert_eq!(message["tract"], "link");
    assert_eq!(message["event"], "last_seen");
    assert_eq!(message["fingerprint"], cid);
    let devices: serde_json::Value = serde_json::from_slice(
        &std::fs::read(fixture.root.join("link/devices.json")).expect("devices ledger"),
    )
    .expect("devices ledger JSON");
    let last_seen_at = devices[&cid]["last_seen_at"]
        .as_str()
        .expect("accepted device records last_seen_at");
    let parsed =
        time::OffsetDateTime::parse(last_seen_at, &time::format_description::well_known::Rfc3339)
            .expect("last_seen_at is RFC3339");
    assert_eq!(parsed.offset(), time::UtcOffset::UTC, "last_seen_at is UTC");
    let now = time::OffsetDateTime::now_utc();
    assert!(
        parsed >= now - time::Duration::minutes(5) && parsed <= now + time::Duration::minutes(1),
        "last_seen_at is plausibly current"
    );
    handle.shutdown();

    let without_socket = Fixture::established(1);
    let handle = serve(options(
        &without_socket,
        router(without_socket.root.clone()),
        0,
    ))
    .await
    .expect("serve without Callosum");
    assert!(
        request_result(&without_socket, 0, door_port(handle.door_outcome()))
            .await
            .is_ok()
    );
    handle.shutdown();
}

#[tokio::test]
async fn ac17_two_streams_and_bidirectional_two_mib_complete() {
    const TWO_MIB: usize = 2 * 1024 * 1024;
    let fixture = Fixture::established(1);
    // This test-crate route is the D-9 exception: `serve` still receives the
    // prebuilt merged router and the library constructs no test surface.
    let app = router(fixture.root.clone()).merge(body_echo_router());
    let handle = serve(options(&fixture, app, 0)).await.expect("serve");
    let port = door_port(handle.door_outcome());
    let mut carrier = live_carrier(&fixture, port).await;
    let responses = tokio::time::timeout(
        Duration::from_secs(60),
        multiplexed_requests(
            &mut carrier,
            vec![
                (
                    "/__door_test/echo?response_bytes=2097152",
                    vec![b'a'; TWO_MIB],
                ),
                ("/__door_test/echo", vec![b'b'; TWO_MIB]),
            ],
        ),
    )
    .await
    .expect("one-carrier multiplexed exchange must complete");
    assert_eq!(responses.len(), 2);
    let first = &responses[0];
    let second = &responses[1];
    assert_eq!(first.status, 200);
    assert_eq!(first.body.len(), TWO_MIB);
    assert_eq!(second.status, 200);
    assert_eq!(second.header("x-body-bytes"), Some("2097152"));
    assert_eq!(second.header("x-body-complete"), Some("true"));
    handle.shutdown();
}

#[tokio::test]
async fn ac18_mid_body_carrier_death_is_not_a_complete_echo() {
    const TWO_MIB: usize = 2 * 1024 * 1024;
    const SENT_BODY: usize = 3 * TWO_MIB / 4;
    let fixture = Fixture::established(1);
    let observations = Arc::new(Mutex::new(Vec::new()));
    let app = router(fixture.root.clone())
        .merge(body_echo_router_with_observations(observations.clone()));
    let handle = serve(options(&fixture, app, 0)).await.expect("serve");
    let carrier = live_carrier(&fixture, door_port(handle.door_outcome())).await;

    // `spl-home` maps STREAM_GONE to UnexpectedEof and STREAM_RESET to
    // ConnectionReset; only explicit ReadEof is clean. Nothing upstream pins
    // that mapping, so this is regression coverage for the pinned dependency.
    partial_upload_then_drop(carrier, TWO_MIB, SENT_BODY).await;
    let observation = wait_for_echo_observation(observations).await;
    assert!(
        !(200..300).contains(&observation.status),
        "a mid-body carrier death must not produce a 2xx: {observation:?}"
    );
    assert_ne!(
        observation.body_bytes, TWO_MIB,
        "a mid-body carrier death must not report the declared body as complete"
    );
    assert!(
        !observation.complete || observation.body_error.is_some(),
        "a short body must be distinguished from a clean complete body: {observation:?}"
    );
    handle.shutdown();

    let fixture = Fixture::established(1);
    let observations = Arc::new(Mutex::new(Vec::new()));
    let app = router(fixture.root.clone())
        .merge(body_echo_router_with_observations(observations.clone()));
    let handle = serve(options(&fixture, app, 0)).await.expect("serve");
    let carrier = live_carrier(&fixture, door_port(handle.door_outcome())).await;

    // Unlike the length-delimited case above, this request has no length oracle:
    // chunked HTTP framing is valid until the deliberately omitted terminal chunk.
    // STREAM_GONE must therefore remain an I/O error rather than clean EOF. Hyper
    // independently rejects a clean EOF before the terminal chunk, so this is
    // regression coverage over hyper plus pinned spl-home, not proof that this
    // door wrapper alone preserves the mapping.
    partial_chunked_upload_then_drop(carrier, TWO_MIB, SENT_BODY).await;
    let observation = wait_for_echo_observation(observations).await;
    assert!(
        !(200..300).contains(&observation.status),
        "a chunked mid-body carrier death must not produce a 2xx: {observation:?}"
    );
    assert!(
        !observation.complete,
        "a chunked mid-body carrier death must not be a clean end: {observation:?}"
    );
    assert!(
        observation.body_error.is_some(),
        "a chunked mid-body carrier death must reach the handler as an error: {observation:?}"
    );
    assert_ne!(
        observation.body_bytes, TWO_MIB,
        "a chunked mid-body carrier death must not report the intended body as complete"
    );
    handle.shutdown();
}

#[tokio::test]
async fn ac19_silent_tcp_handshake_times_out_without_blocking_next_client() {
    let fixture = Fixture::established(1);
    let mut serve_options = options(&fixture, router(fixture.root.clone()), 0);
    serve_options.handshake_timeout = Duration::from_millis(100);
    let handle = serve(serve_options).await.expect("serve");
    let port = door_port(handle.door_outcome());
    let mut silent = tokio::net::TcpStream::connect((Ipv4Addr::LOCALHOST, port))
        .await
        .expect("silent TCP peer connects");

    let admitted = request_result(&fixture, 0, port);
    let silent_dropped = async {
        let mut byte = [0_u8; 1];
        match silent.read(&mut byte).await {
            Ok(0) | Err(_) => (),
            Ok(_) => panic!("silent peer received unexpected handshake data"),
        }
    };
    let (admitted, silent_dropped) = tokio::join!(
        tokio::time::timeout(Duration::from_secs(10), admitted),
        tokio::time::timeout(Duration::from_secs(10), silent_dropped),
    );
    assert!(
        admitted
            .expect("authorized device admission completed")
            .is_ok(),
        "a silent handshake must not block the next authorized client"
    );
    silent_dropped.expect("silent TCP handshake was dropped");
    handle.shutdown();
}

#[tokio::test]
async fn ac20_stalled_reader_resets_only_its_stream() {
    const TWO_MIB: usize = 2 * 1024 * 1024;
    let fixture = Fixture::established(1);
    let mut serve_options = options(
        &fixture,
        router(fixture.root.clone()).merge(body_echo_router()),
        0,
    );
    serve_options.stream_stall_timeout = Duration::from_millis(100);
    let handle = serve(serve_options).await.expect("serve");
    let mut carrier = live_carrier(&fixture, door_port(handle.door_outcome())).await;

    tokio::time::timeout(Duration::from_secs(60), async {
        let mut ids = FrameDialer::default();
        for _ in 0..15 {
            let held = ids.allocate();
            carrier
                .write_all(
                    &Frame::new(held, FLAG_OPEN, Vec::new())
                        .encode()
                        .expect("held stream frame"),
                )
                .await
                .expect("held stream writes");
        }
        carrier.flush().await.expect("held streams flush");
        let mut decoder = FrameDecoder::new();
        for cycle in 0..32 {
            let stalled_stream = ids.allocate();
            let request = format!(
                "POST /__door_test/echo?response_bytes={TWO_MIB} HTTP/1.1\r\nhost: spl.local\r\ncontent-length: 0\r\n\r\n"
            );
            carrier
                .write_all(
                    &Frame::new(stalled_stream, FLAG_OPEN | FLAG_DATA, request.into_bytes())
                        .encode()
                        .expect("stalled request frame"),
                )
                .await
                .expect("stalled request writes");
            carrier
                .write_all(
                    &Frame::new(stalled_stream, FLAG_CLOSE, Vec::new())
                        .encode()
                        .expect("stalled request close"),
                )
                .await
                .expect("stalled request close writes");
            carrier.flush().await.expect("stalled request flushes");

            await_stalled_stream_reset(&mut carrier, &mut decoder, stalled_stream).await;
            let response =
                complete_status_exchange(&mut carrier, &mut decoder, ids.allocate()).await;
            assert_eq!(
                response.status, 200,
                "local-reset replacement cycle {cycle} remains on the carrier"
            );
        }
    })
    .await
    .expect("32 stalled stream resets and same-carrier replacements must complete");
    handle.shutdown();
}

#[tokio::test]
async fn ac22_door_bind_failure_preserves_live_loopback_and_is_structured() {
    let fixture = Fixture::established(0);
    let held = std::net::TcpListener::bind(SocketAddr::from((Ipv4Addr::UNSPECIFIED, 0)))
        .expect("hold door port");
    let port = held.local_addr().expect("held address").port();
    let handle = serve(options(&fixture, router(fixture.root.clone()), port))
        .await
        .expect("loopback survives");
    assert!(
        matches!(handle.door_outcome(), DoorOutcome::BindFailed { port: actual, .. } if *actual == port)
    );
    assert!(
        matches!(loopback_status(handle.loopback_ipv4_addr()).await, Ok(200)),
        "loopback answers a live request after the door bind failure"
    );
    assert_eq!(held.local_addr().expect("holder remains").port(), port);
    handle.shutdown();
}

#[tokio::test]
async fn ac23_unestablished_or_corrupt_session_withholds_door_without_ca_write() {
    for corrupt in [false, true] {
        let root = std::env::temp_dir().join(format!(
            "solstone-door-withheld-{}-{corrupt}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("config")).expect("config");
        if corrupt {
            std::fs::write(root.join("config/journal.json"), b"{").expect("corrupt config");
        }
        let before = tree(&root.join("link"));
        let handle = serve(ConveyServeOptions {
            journal_root: root.clone(),
            loopback_port: 0,
            door_port: 0,
            handshake_timeout: Duration::from_secs(1),
            stream_stall_timeout: Duration::from_secs(1),
            router: Router::new(),
            carrier_loop_iterations: Arc::new(AtomicU64::new(0)),
            handshake_authorization_read_ticks: Arc::new(AtomicU64::new(0)),
        })
        .await
        .expect("loopback");
        assert!(matches!(
            handle.door_outcome(),
            DoorOutcome::Withheld(DoorWithheldReason::Unestablished | DoorWithheldReason::Corrupt)
        ));
        let after = tree(&root.join("link"))
            .into_iter()
            .filter(|path| path != Path::new("nonces.json.lock"))
            .collect::<Vec<_>>();
        assert_eq!(after, before);
        handle.shutdown();
        let _ = std::fs::remove_dir_all(root);
    }
}

async fn loopback_exchange(
    address: SocketAddr,
    method: &str,
    path: &str,
    headers: &[(&str, &str)],
    body: &[u8],
) -> (u16, String) {
    let mut request = format!(
        "{method} {path} HTTP/1.1\r\nConnection: close\r\nContent-Length: {}\r\n",
        body.len()
    );
    for (name, value) in headers {
        request.push_str(&format!("{name}: {value}\r\n"));
    }
    request.push_str("\r\n");
    let mut stream = TcpStream::connect(address)
        .await
        .expect("loopback connects");
    stream
        .write_all(request.as_bytes())
        .await
        .expect("request writes");
    stream.write_all(body).await.expect("body writes");
    let mut bytes = Vec::new();
    stream
        .read_to_end(&mut bytes)
        .await
        .expect("response reads");
    let text = String::from_utf8_lossy(&bytes).into_owned();
    let status = text
        .split_whitespace()
        .nth(1)
        .expect("status")
        .parse()
        .expect("status number");
    let body = text.split("\r\n\r\n").nth(1).unwrap_or_default().to_owned();
    (status, body)
}

#[tokio::test]
async fn the_loopback_guard_stops_at_the_loopback_listener_and_the_door_serves_the_same_routes() {
    let fixture = Fixture::established(1);
    // The wiring `run_convey_bound` uses: one router, and the door's own copy of it.
    let observations = Arc::new(Mutex::new(Vec::new()));
    let app = router(fixture.root.clone())
        .merge(body_echo_router_with_observations(observations.clone()));
    let (sender, receiver) = watch::channel(DeviceDoorAuthorization::from(
        AuthorizedClientsRead::Missing,
    ));
    let door_router = solstone_core_convey_shell::authorization_gate::authorized_router_with_router(
        app.clone(),
        fixture.root.clone(),
        receiver,
    );
    let handle = bind_with_authorization(options(&fixture, app, 0), door_router, sender)
        .await
        .expect("serve");

    // Loopback: the guard refuses a foreign Host, a door Host, and a cross-site write.
    for address in [handle.loopback_ipv4_addr(), handle.loopback_ipv6_addr()] {
        let name = match address {
            SocketAddr::V4(_) => format!("127.0.0.1:{}", address.port()),
            SocketAddr::V6(_) => format!("[::1]:{}", address.port()),
        };
        for foreign in ["evil.example", "evil.example:5015", "spl.local"] {
            let (status, body) = loopback_exchange(
                address,
                "GET",
                "/api/system/status",
                &[("Host", foreign)],
                b"",
            )
            .await;
            assert_eq!(status, 403, "{address} {foreign}");
            assert!(body.contains("host_not_allowed"), "{body}");
        }
        let (status, body) =
            loopback_exchange(address, "GET", "/api/system/status", &[], b"").await;
        assert_eq!(
            (status, body.contains("host_not_allowed")),
            (403, true),
            "no Host"
        );
        for allowed in [
            name.as_str(),
            "localhost",
            "localhost:5015",
            "127.0.0.1",
            "[::1]",
        ] {
            let (status, _) = loopback_exchange(
                address,
                "GET",
                "/api/system/status",
                &[("Host", allowed)],
                b"",
            )
            .await;
            assert_eq!(status, 200, "{address} {allowed}");
        }
        for cross_site in [
            ("Sec-Fetch-Site", "cross-site"),
            ("Origin", "https://evil.example"),
        ] {
            let (status, body) = loopback_exchange(
                address,
                "POST",
                "/__door_test/echo",
                &[("Host", &name), cross_site],
                b"refused",
            )
            .await;
            assert_eq!(status, 403, "{address} {cross_site:?}");
            assert!(body.contains("cross_origin_blocked"), "{body}");
        }
        // The owner's browser (same origin) and the CLI (no provenance headers) still write.
        let origin = format!("http://{name}");
        for headers in [
            vec![("Host", name.as_str())],
            vec![
                ("Host", name.as_str()),
                ("Origin", origin.as_str()),
                ("Sec-Fetch-Site", "same-origin"),
            ],
        ] {
            let (status, body) =
                loopback_exchange(address, "POST", "/__door_test/echo", &headers, b"written").await;
            assert_eq!(status, 200, "{address} {headers:?}");
            assert!(body.contains(r#""body_bytes":7"#), "{body}");
        }
    }
    // Only the four permitted writes ran a handler; no refused request reached one.
    assert_eq!(
        observations.lock().expect("observations").len(),
        4,
        "a refused loopback request reached the handler"
    );

    // Door: a paired device carries `Host: spl.local`, the very Host the loopback
    // listener just refused, and here a cross-site Origin too. Still served.
    let mut carrier = live_carrier(&fixture, door_port(handle.door_outcome())).await;
    let mut decoder = FrameDecoder::new();
    let mut ids = FrameDialer::default();
    let cross_site = [
        ("origin".to_owned(), "https://evil.example".to_owned()),
        ("sec-fetch-site".to_owned(), "cross-site".to_owned()),
    ];
    let read = exchange_over_carrier(
        &mut carrier,
        &mut decoder,
        ids.allocate(),
        "GET",
        "/api/system/status",
        &cross_site,
        &[],
    )
    .await
    .expect("paired device reads");
    assert_eq!(read.status, 200);
    let write = exchange_over_carrier(
        &mut carrier,
        &mut decoder,
        ids.allocate(),
        "POST",
        "/__door_test/echo",
        &cross_site,
        b"paired",
    )
    .await
    .expect("paired device writes");
    assert_eq!(write.status, 200);
    assert_eq!(write.header("x-body-bytes"), Some("6"));
    assert_eq!(observations.lock().expect("observations").len(), 5);
    handle.shutdown();
}

#[cfg(unix)]
#[tokio::test]
async fn linked_device_reads_local_network_status_but_cannot_change_it() {
    // A closed door remains reachable over loopback, as it is from the relay.
    for confined in [false, true] {
        let fixture = Fixture::established(1);
        let config_path = fixture.root.join("config/journal.json");
        let config = br#"{"setup":{"completed_at":1},"pairing":{"local_network":false}}"#;
        fs::write(&config_path, config).expect("closed journal");
        let app = router(fixture.root.clone());
        let handle = if confined {
            let (sender, receiver) = watch::channel(DeviceDoorAuthorization::from(
                AuthorizedClientsRead::Missing,
            ));
            bind_with_authorization(
                options(&fixture, app.clone(), 0),
                solstone_core_convey_shell::authorization_gate::authorized_router_with_router(
                    app,
                    fixture.root.clone(),
                    receiver,
                ),
                sender,
            )
            .await
            .expect("authorized serve")
        } else {
            serve(options(&fixture, app, 0)).await.expect("serve")
        };
        let port = door_port(handle.door_outcome());
        let mut carrier = live_carrier(&fixture, port).await;
        let mut decoder = FrameDecoder::new();
        let mut ids = FrameDialer::default();
        let page = exchange_over_carrier(
            &mut carrier,
            &mut decoder,
            ids.allocate(),
            "GET",
            "/app/network/",
            &[],
            &[],
        )
        .await
        .expect("network page");
        assert_eq!(page.status, 200);

        for prefix in ["/app/network", "/app/link"] {
            let path = format!("{prefix}/api/local-network");
            let response = exchange_over_carrier(
                &mut carrier,
                &mut decoder,
                ids.allocate(),
                "GET",
                &path,
                &[],
                &[],
            )
            .await
            .expect("local network status");
            assert_eq!(response.status, 200);
            let mut body: serde_json::Value =
                serde_json::from_slice(&response.body).expect("status JSON");
            assert_eq!(body["open"], false);
            assert_eq!(body["can_change"], false);
            assert_eq!(body["listening_on"], "this_pc");
            assert_eq!(body["port"], port);
            let (status, local) = loopback_exchange(
                handle.loopback_ipv4_addr(),
                "GET",
                &path,
                &[("host", "localhost")],
                &[],
            )
            .await;
            assert_eq!(status, 200);
            let mut local: serde_json::Value = serde_json::from_str(&local).expect("owner status");
            assert_eq!(local["can_change"], true);
            body.as_object_mut()
                .expect("status object")
                .remove("can_change");
            local
                .as_object_mut()
                .expect("status object")
                .remove("can_change");
            assert_eq!(body, local);
            for action in ["open", "close"] {
                let response = exchange_over_carrier(
                    &mut carrier,
                    &mut decoder,
                    ids.allocate(),
                    "POST",
                    &format!("{prefix}/local-network/{action}"),
                    &[],
                    &[],
                )
                .await
                .expect("local network write");
                assert_eq!(response.status, 404);
            }
        }
        assert_eq!(fs::read(&config_path).expect("config after reads"), config);
        assert_eq!(door_port(handle.door_outcome()), port);
        handle.shutdown();
    }
}

#[tokio::test]
async fn linked_device_can_manage_agents_and_unpair_over_confined_door() {
    let fixture = Fixture::established(2);
    let ledger_path = fixture.root.join("link/authorized_clients.json");
    let before = fs::read(&ledger_path).expect("ledger before");
    let ledger_val: serde_json::Value = serde_json::from_slice(&before).expect("ledger JSON");
    let fp_second = ledger_val[1]["fingerprint"]
        .as_str()
        .expect("fingerprint")
        .to_owned();

    let (authorization_sender, authorization) = watch::channel(DeviceDoorAuthorization::from(
        AuthorizedClientsRead::Missing,
    ));
    let composed = router(fixture.root.clone()).merge(solstone_core_mcp_endpoint::owner_routes(
        fixture.root.clone(),
    ));
    let handle = bind_with_authorization(
        options(&fixture, composed.clone(), 0),
        solstone_core_convey_shell::authorization_gate::authorized_router_with_router(
            composed,
            fixture.root.clone(),
            authorization,
        ),
        authorization_sender,
    )
    .await
    .expect("serve");

    let mut carrier = live_carrier(&fixture, door_port(handle.door_outcome())).await;
    let mut decoder = FrameDecoder::new();
    let mut ids = FrameDialer::default();

    // GET /app/agents/api/state -> 200
    let res = exchange_over_carrier(
        &mut carrier,
        &mut decoder,
        ids.allocate(),
        "GET",
        "/app/agents/api/state",
        &[],
        &[],
    )
    .await
    .expect("get state");
    assert_eq!(res.status, 200);

    // PUT /app/agents/api/capability -> 200 and enabled: true
    let res = exchange_over_carrier(
        &mut carrier,
        &mut decoder,
        ids.allocate(),
        "PUT",
        "/app/agents/api/capability",
        &[("content-type".into(), "application/json".into())],
        br#"{"enabled":true}"#,
    )
    .await
    .expect("put capability");
    assert_eq!(res.status, 200);
    let body: serde_json::Value = serde_json::from_slice(&res.body).expect("json body");
    assert_eq!(body["enabled"], true);

    // POST /app/network/unpair with fingerprint of second client -> 200 and client removed
    let unpair_body = format!(r#"{{"fingerprint":"{fp_second}"}}"#);
    let res = exchange_over_carrier(
        &mut carrier,
        &mut decoder,
        ids.allocate(),
        "POST",
        "/app/network/unpair",
        &[("content-type".into(), "application/json".into())],
        unpair_body.as_bytes(),
    )
    .await
    .expect("unpair second client");
    assert_eq!(res.status, 200);
    let after: serde_json::Value =
        serde_json::from_slice(&fs::read(&ledger_path).expect("ledger after")).expect("json");
    assert_eq!(after.as_array().unwrap().len(), 1);
    assert_ne!(after[0]["fingerprint"], fp_second);

    handle.shutdown();
}

#[cfg(unix)]
#[tokio::test]
async fn pairing_peer_is_confined_from_agents_pair_start_and_label_patch() {
    let fixture = Fixture::established(1);
    let cid = format!("sha256:{:x}", Sha256::digest(fixture.client_der(0)));
    let (authorization_sender, authorization) = watch::channel(DeviceDoorAuthorization::from(
        AuthorizedClientsRead::Missing,
    ));
    let composed = router(fixture.root.clone()).merge(solstone_core_mcp_endpoint::owner_routes(
        fixture.root.clone(),
    ));
    let handle = bind_with_authorization(
        options(&fixture, composed.clone(), 0),
        solstone_core_convey_shell::authorization_gate::authorized_router_with_router(
            composed,
            fixture.root.clone(),
            authorization,
        ),
        authorization_sender,
    )
    .await
    .expect("serve");
    open_pairing_window(&fixture, "confined-peer");
    let mut carrier = live_certless_carrier(door_port(handle.door_outcome()))
        .await
        .expect("certless TLS admission");
    let mut decoder = FrameDecoder::new();
    let mut ids = FrameDialer::default();
    let tunnel_body = b"pairing tunnel may only use /app/network/pair".to_vec();

    let label_path_network = format!("/app/network/api/clients/{cid}/label");
    let label_path_link = format!("/app/link/api/clients/{cid}/label");
    let cases: [(&str, &str, &[u8]); 7] = [
        ("GET", "/app/network/api/local-network", b""),
        ("GET", "/app/link/api/local-network", b""),
        ("GET", "/app/agents/api/state", b""),
        (
            "POST",
            "/app/network/pair-start",
            br#"{"device_label":"peer"}"#,
        ),
        (
            "POST",
            "/app/link/pair-start",
            br#"{"device_label":"peer"}"#,
        ),
        ("PATCH", &label_path_network, br#"{"label":"new"}"#),
        ("PATCH", &label_path_link, br#"{"label":"new"}"#),
    ];
    for (method, path, body) in cases {
        let headers = if body.is_empty() {
            vec![]
        } else {
            vec![("content-type".into(), "application/json".into())]
        };
        let response = exchange_over_carrier(
            &mut carrier,
            &mut decoder,
            ids.allocate(),
            method,
            path,
            &headers,
            body,
        )
        .await
        .expect("carrier response");
        assert_eq!(response.status, 403, "{method} {path}");
        assert_eq!(response.body, tunnel_body, "{method} {path}");
    }
    handle.shutdown();
}

async fn loopback_json_get(address: SocketAddr, path: &str) -> serde_json::Value {
    let request = format!("GET {path} HTTP/1.0\r\nhost: localhost\r\n\r\n");
    let mut stream = TcpStream::connect(address)
        .await
        .expect("loopback connects");
    stream
        .write_all(request.as_bytes())
        .await
        .expect("loopback request writes");
    let mut response = Vec::new();
    stream
        .read_to_end(&mut response)
        .await
        .expect("loopback response reads");
    let split = response
        .windows(4)
        .position(|window| window == b"\r\n\r\n")
        .expect("HTTP header terminator");
    let head = std::str::from_utf8(&response[..split]).expect("UTF-8 HTTP head");
    let status: u16 = head
        .split_whitespace()
        .nth(1)
        .expect("HTTP status code")
        .parse()
        .expect("numeric status");
    assert_eq!(status, 200, "GET {path} returned {status}: {head}");
    serde_json::from_slice(&response[split + 4..]).expect("JSON response body")
}

async fn send_carrier_ping_and_await_pong(
    carrier: &mut tokio_rustls::client::TlsStream<TcpStream>,
    decoder: &mut FrameDecoder,
    nonce: [u8; 8],
) {
    carrier
        .write_all(&Frame::control_ping(nonce).encode().expect("ping frame"))
        .await
        .expect("ping writes");
    carrier.flush().await.expect("ping flushes");
    let mut buffer = [0_u8; 4096];
    tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            let read = carrier.read(&mut buffer).await.expect("carrier reads pong");
            assert!(read > 0, "carrier closed while awaiting pong");
            decoder.feed(&buffer[..read]);
            for frame in decoder.drain().expect("pong frame decode") {
                if frame.stream_id == 0
                    && frame.flags == spl_core::frame::FLAG_PONG
                    && frame.control_pong_nonce() == Some(nonce)
                {
                    return;
                }
            }
        }
    })
    .await
    .expect("carrier answered mux PING within 5 s");
}

fn rfc3339_age_ms_now(stamp: &str) -> i64 {
    let parsed = time::OffsetDateTime::parse(stamp, &time::format_description::well_known::Rfc3339)
        .unwrap_or_else(|error| panic!("invalid RFC3339 timestamp '{stamp}': {error}"));
    let now = time::OffsetDateTime::now_utc();
    ((now - parsed).whole_milliseconds() as i64).max(0)
}

async fn assert_all_live_surfaces_connected(
    loopback: SocketAddr,
    journal_root: &Path,
    cid: &str,
    context: &str,
) {
    let clients = loopback_json_get(loopback, "/app/network/api/clients").await;
    assert_eq!(
        clients["clients"][0]["state"], "connected",
        "{context}: /app/network/api/clients must stay connected: {clients}"
    );
    let elapsed_ms = clients["clients"][0]["elapsed_ms"]
        .as_i64()
        .expect("elapsed_ms integer");
    assert!(
        elapsed_ms < 30_000,
        "{context}: /app/network/api/clients elapsed_ms={elapsed_ms} exceeded 30 s"
    );

    let sources = loopback_json_get(loopback, "/app/network/api/sources").await;
    let source_seen = sources["devices"][0]["device_last_seen_at"]
        .as_str()
        .expect("sources device_last_seen_at");
    let source_age = rfc3339_age_ms_now(source_seen);
    assert!(
        source_age < 30_000,
        "{context}: /app/network/api/sources age={source_age}ms exceeded 30 s"
    );

    let devices_api = loopback_json_get(loopback, "/app/network/api/devices").await;
    let devices_seen = devices_api["devices"][0]["last_seen_at"]
        .as_str()
        .expect("devices last_seen_at");
    let devices_age = rfc3339_age_ms_now(devices_seen);
    assert!(
        devices_age < 30_000,
        "{context}: /app/network/api/devices age={devices_age}ms exceeded 30 s"
    );

    let pulse = loopback_json_get(loopback, "/app/home/api/pulse").await;
    assert_eq!(
        pulse["capture_health"]["unassessed"][0]["reach"], "active",
        "{context}: /app/home/api/pulse reach must stay active"
    );

    let disk_devices: serde_json::Value = serde_json::from_slice(
        &fs::read(journal_root.join("link/devices.json")).expect("on-disk devices.json"),
    )
    .expect("valid devices.json");
    let disk_seen = disk_devices[cid]["last_seen_at"]
        .as_str()
        .expect("on-disk last_seen_at");
    let disk_age = rfc3339_age_ms_now(disk_seen);
    assert!(
        disk_age < 30_000,
        "{context}: on-disk link/devices.json age={disk_age}ms exceeded 30 s"
    );
}

#[tokio::test]
async fn ios_browser_upload_populates_safari_on_network_sources_endpoint() {
    let fixture = Fixture::established(1);
    fs::create_dir_all(fixture.root.join("health")).expect("health dir");
    let callosum = solstone_core_callosum::CallosumSocketServer::bind(
        fixture.root.join("health/callosum.sock"),
    )
    .await
    .expect("Callosum server");
    let cid = format!("sha256:{}", spl_core::ca::sha256_hex(fixture.client_der(0)));
    let handle = serve(options(&fixture, router(fixture.root.clone()), 0))
        .await
        .expect("serve");
    let port = door_port(handle.door_outcome());
    let mut carrier = live_carrier(&fixture, port).await;
    let mut decoder = FrameDecoder::new();
    let mut ids = FrameDialer::default();

    let declare = exchange_over_carrier(
        &mut carrier,
        &mut decoder,
        ids.allocate(),
        "PUT",
        "/app/network/api/clients/self/sources",
        &[("content-type".into(), "application/json".into())],
        br#"[{"source":"safari","state":"on"}]"#,
    )
    .await
    .expect("declare safari");
    assert_eq!(declare.status, 204);

    let boundary = "safari-ingest-boundary";
    let envelope = r#"{"day":"20260804","segment":"120000_1","source":"browser","files":[{"submitted":"browser_pages.jsonl"}]}"#;
    let jsonl =
        "{\"t\":\"segment_start\",\"ts\":1000,\"blocks\":[{\"text\":\"safari history\"}]}\n";
    let multipart_body = format!(
        "--{boundary}\r\nContent-Disposition: form-data; name=\"envelope\"\r\n\r\n{envelope}\r\n--{boundary}\r\nContent-Disposition: form-data; name=\"files\"; filename=\"browser_pages.jsonl\"\r\nContent-Type: application/octet-stream\r\n\r\n{jsonl}\r\n--{boundary}--\r\n"
    );
    let upload = exchange_over_carrier(
        &mut carrier,
        &mut decoder,
        ids.allocate(),
        "POST",
        "/app/devices/ingest",
        &[
            (
                "content-type".into(),
                format!("multipart/form-data; boundary={boundary}"),
            ),
            ("x-solstone-protocol-version".into(), "3".into()),
        ],
        multipart_body.as_bytes(),
    )
    .await
    .expect("upload browser segment");
    assert_eq!(
        upload.status,
        200,
        "upload body: {}",
        String::from_utf8_lossy(&upload.body)
    );

    let sources = loopback_json_get(handle.loopback_ipv4_addr(), "/app/network/api/sources").await;
    let device = sources["devices"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["cid"] == cid)
        .expect("paired device in sources");
    assert_eq!(device["sources"][0]["source"], "safari");
    assert!(
        device["sources"][0]["last_synced_at"]
            .as_str()
            .is_some_and(|s| !s.is_empty()),
        "safari last_synced_at must be populated: {device}"
    );
    handle.shutdown();
    callosum.stop().await;
}

#[tokio::test]
async fn carrier_ping_and_linked_device_http_keep_live_presence_connected_while_silent_carrier_ages_out()
 {
    let ping_arm = async {
        let fixture = Fixture::established(1);
        let cid = format!("sha256:{}", spl_core::ca::sha256_hex(fixture.client_der(0)));
        let mut serve_opts = options(&fixture, router(fixture.root.clone()), 0);
        serve_opts.stream_stall_timeout = Duration::from_secs(60);
        let handle = serve(serve_opts).await.expect("serve ping fixture");
        let loopback = handle.loopback_ipv4_addr();
        let mut carrier = live_carrier(&fixture, door_port(handle.door_outcome())).await;
        let mut decoder = FrameDecoder::new();
        let started = Instant::now();

        // Answer mux PINGs every 18 s across multiple 30 s windows (up to 62 s) with zero HTTP requests on the carrier.
        let mut next_ping_idx = 0_u64;
        let ping_secs = [18_u64, 36, 54];
        let check_secs = [22_u64, 34, 42, 52, 62];
        let mut next_check_idx = 0_usize;

        while next_check_idx < check_secs.len() {
            let next_ping_at = ping_secs
                .get(next_ping_idx as usize)
                .copied()
                .unwrap_or(u64::MAX);
            let next_check_at = check_secs[next_check_idx];
            let target_sec = next_ping_at.min(next_check_at);
            let target = Duration::from_secs(target_sec);
            if let Some(rem) = target.checked_sub(started.elapsed()) {
                tokio::time::sleep(rem).await;
            }
            if next_ping_at <= next_check_at {
                next_ping_idx += 1;
                send_carrier_ping_and_await_pong(
                    &mut carrier,
                    &mut decoder,
                    next_ping_idx.to_be_bytes(),
                )
                .await;
                // Allow the 2 s door carrier ping poll to observe `pings_answered` and write through.
                tokio::time::sleep(Duration::from_millis(2500)).await;
            } else {
                next_check_idx += 1;
                assert_all_live_surfaces_connected(
                    loopback,
                    &fixture.root,
                    &cid,
                    &format!("mux-ping t={next_check_at}s"),
                )
                .await;
            }
        }
        handle.shutdown();
    };

    let http_probe_arm = async {
        let fixture = Fixture::established(1);
        let cid = format!("sha256:{}", spl_core::ca::sha256_hex(fixture.client_der(0)));
        let mut serve_opts = options(&fixture, router(fixture.root.clone()), 0);
        serve_opts.stream_stall_timeout = Duration::from_secs(60);
        let handle = serve(serve_opts).await.expect("serve http fixture");
        let loopback = handle.loopback_ipv4_addr();
        let mut carrier = live_carrier(&fixture, door_port(handle.door_outcome())).await;
        let mut decoder = FrameDecoder::new();
        let mut ids = FrameDialer::default();
        let started = Instant::now();

        // Send LinkedDevice HTTP status probes every 15 s across multiple 30 s windows with zero mux PINGs.
        let probe_secs = [15_u64, 30, 45, 60];
        let check_secs = [22_u64, 34, 50, 62];
        let mut probe_idx = 0_usize;
        let mut check_idx = 0_usize;

        while check_idx < check_secs.len() {
            let next_probe = probe_secs.get(probe_idx).copied().unwrap_or(u64::MAX);
            let next_check = check_secs[check_idx];
            let target = Duration::from_secs(next_probe.min(next_check));
            if let Some(rem) = target.checked_sub(started.elapsed()) {
                tokio::time::sleep(rem).await;
            }
            if next_probe <= next_check {
                probe_idx += 1;
                let resp =
                    complete_status_exchange(&mut carrier, &mut decoder, ids.allocate()).await;
                assert_eq!(resp.status, 200);
            } else {
                check_idx += 1;
                assert_all_live_surfaces_connected(
                    loopback,
                    &fixture.root,
                    &cid,
                    &format!("http-probe t={next_check}s"),
                )
                .await;
            }
        }
        handle.shutdown();
    };

    let silent_arm = async {
        let fixture = Fixture::established(1);
        let mut serve_opts = options(&fixture, router(fixture.root.clone()), 0);
        serve_opts.stream_stall_timeout = Duration::from_secs(60);
        let handle = serve(serve_opts).await.expect("serve silent fixture");
        let loopback = handle.loopback_ipv4_addr();
        let mut carrier = live_carrier(&fixture, door_port(handle.door_outcome())).await;
        let mut decoder = FrameDecoder::new();
        let mut ids = FrameDialer::default();
        // Wait for the initial carrier handshake record to settle on disk before starting the silent clock.
        for _ in 0..50 {
            if fixture.root.join("link/devices.json").exists() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        let started = Instant::now();

        // At 35 s (> 30 s CLIENT_ACTIVE_MS, < 120 s CLIENT_STALE_MS), an open carrier with zero new
        // pings_answered and zero HTTP requests ages out to Stale.
        tokio::time::sleep(Duration::from_secs(35).saturating_sub(started.elapsed())).await;
        let stale_clients = loopback_json_get(loopback, "/app/network/api/clients").await;
        assert_eq!(
            stale_clients["clients"][0]["state"], "stale",
            "silent open carrier must age to stale after 30 s: {stale_clients}"
        );
        let stale_pulse = loopback_json_get(loopback, "/app/home/api/pulse").await;
        assert_eq!(
            stale_pulse["capture_health"]["unassessed"][0]["reach"], "stale",
            "silent open carrier must report stale reach on Home after 30 s"
        );

        // At 122 s (> 120 s CLIENT_STALE_MS), the still-open silent carrier ages out to Disconnected.
        tokio::time::sleep(Duration::from_secs(122).saturating_sub(started.elapsed())).await;
        let disc_clients = loopback_json_get(loopback, "/app/network/api/clients").await;
        assert_eq!(
            disc_clients["clients"][0]["state"], "disconnected",
            "silent open carrier must age to disconnected after 120 s: {disc_clients}"
        );
        let disc_pulse = loopback_json_get(loopback, "/app/home/api/pulse").await;
        assert_eq!(
            disc_pulse["capture_health"]["unassessed"][0]["reach"], "offline",
            "silent open carrier must report offline reach on Home after 120 s"
        );

        // Prove the carrier remained open the entire 122 s, and one real LinkedDevice HTTP request revives it.
        let revived = complete_status_exchange(&mut carrier, &mut decoder, ids.allocate()).await;
        assert_eq!(revived.status, 200);
        let active_again = loopback_json_get(loopback, "/app/network/api/clients").await;
        assert_eq!(active_again["clients"][0]["state"], "connected");
        handle.shutdown();
    };

    tokio::join!(ping_arm, http_probe_arm, silent_arm);
}

#[cfg(unix)]
#[tokio::test]
async fn linked_device_lan_door_remote_enable_requires_open_local_network() {
    let fixture = Fixture::established(1);
    let config_path = fixture.root.join("config/journal.json");
    let closed_off = br#"{"setup":{"completed_at":1},"pairing":{"local_network":false},"mcp_endpoint":{"lan_door":false}}"#;
    fs::write(&config_path, closed_off).expect("closed config");

    let (authorization_sender, authorization) = watch::channel(DeviceDoorAuthorization::from(
        AuthorizedClientsRead::Missing,
    ));
    let composed = router(fixture.root.clone()).merge(solstone_core_mcp_endpoint::owner_routes(
        fixture.root.clone(),
    ));
    let handle = bind_with_authorization(
        options(&fixture, composed.clone(), 0),
        solstone_core_convey_shell::authorization_gate::authorized_router_with_router(
            composed,
            fixture.root.clone(),
            authorization,
        ),
        authorization_sender,
    )
    .await
    .expect("serve");

    let mut carrier = live_carrier(&fixture, door_port(handle.door_outcome())).await;
    let mut decoder = FrameDecoder::new();
    let mut ids = FrameDialer::default();

    // GET /app/agents/api/state reports lan_door.can_enable == false over LinkedDevice when closed.
    let state_res = exchange_over_carrier(
        &mut carrier,
        &mut decoder,
        ids.allocate(),
        "GET",
        "/app/agents/api/state",
        &[],
        &[],
    )
    .await
    .expect("get state");
    assert_eq!(state_res.status, 200);
    let state_json: serde_json::Value =
        serde_json::from_slice(&state_res.body).expect("state json");
    assert_eq!(state_json["lan_door"]["can_enable"], false);

    // PUT /app/agents/api/lan-door {"enabled":true} is refused 409 local_network_closed without mutating config.
    let enable_res = exchange_over_carrier(
        &mut carrier,
        &mut decoder,
        ids.allocate(),
        "PUT",
        "/app/agents/api/lan-door",
        &[("content-type".into(), "application/json".into())],
        br#"{"enabled":true}"#,
    )
    .await
    .expect("put lan-door on");
    assert_eq!(enable_res.status, 409);
    let enable_json: serde_json::Value =
        serde_json::from_slice(&enable_res.body).expect("refusal json");
    assert_eq!(enable_json["reason_code"], "local_network_closed");
    assert_eq!(
        fs::read(&config_path).expect("config after refusal"),
        closed_off
    );

    // Sibling PUT /app/agents/api/local-door {"enabled":false} stays writable from LinkedDevice.
    let local_off_res = exchange_over_carrier(
        &mut carrier,
        &mut decoder,
        ids.allocate(),
        "PUT",
        "/app/agents/api/local-door",
        &[("content-type".into(), "application/json".into())],
        br#"{"enabled":false}"#,
    )
    .await
    .expect("put local-door off");
    assert_eq!(local_off_res.status, 200);
    let after_local: serde_json::Value =
        serde_json::from_slice(&fs::read(&config_path).expect("config after local")).expect("json");
    assert_eq!(after_local["mcp_endpoint"]["local_door"], false);

    // When lan_door is already true while local_network is false, LinkedDevice can turn it OFF.
    fs::write(
        &config_path,
        br#"{"setup":{"completed_at":1},"pairing":{"local_network":false},"mcp_endpoint":{"lan_door":true}}"#,
    )
    .expect("lan on while closed");
    let disable_res = exchange_over_carrier(
        &mut carrier,
        &mut decoder,
        ids.allocate(),
        "PUT",
        "/app/agents/api/lan-door",
        &[("content-type".into(), "application/json".into())],
        br#"{"enabled":false}"#,
    )
    .await
    .expect("put lan-door off");
    assert_eq!(disable_res.status, 200);
    let after_disable: serde_json::Value =
        serde_json::from_slice(&fs::read(&config_path).expect("config after off")).expect("json");
    assert_eq!(after_disable["mcp_endpoint"]["lan_door"], false);
    assert_eq!(after_disable["pairing"]["local_network"], false);

    handle.shutdown();
}

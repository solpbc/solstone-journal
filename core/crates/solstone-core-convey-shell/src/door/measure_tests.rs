// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A real loopback carrier through `accept_measured`, so the close line's
//! handshake, age and post-handshake byte fields are checked against the
//! sockets and TLS stack the door actually serves.

#![cfg(all(test, feature = "full-tests"))]

use super::selection_tests::support::Fixture;
use super::*;
use spl_core::frame::{FLAG_PONG, Frame, FrameDecoder};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::sync::oneshot;
use tokio::time::timeout;
use tokio_rustls::TlsConnector;

const LIMIT: Duration = Duration::from_secs(10);

/// A door-shaped TLS configuration: a leaf issued by the journal's own CA, so
/// the client's CA-fingerprint pin passes, and the fixture's devices admitted.
async fn home_config(fixture: &Fixture) -> HomeConfig {
    let identity = load_committed_identity(&fixture.root).expect("committed identity");
    let now = unix_seconds();
    let label =
        solstone_core_sol_link::mark::mark_words_from_jid(identity.instance_id()).expect("label");
    let issued = issue_server_certificate(identity.ca(), &label, now).expect("server leaf");
    let (certificate_chain, private_key) = server_identity_for_admission(
        Arc::new(Mutex::new(ServerIdentity { identity, issued })),
        now,
    )
    .await
    .expect("server identity");
    let mut roots = RootCertStore::empty();
    roots
        .add(CertificateDer::from(fixture.ca_der().to_vec()))
        .expect("CA root");
    let client_cert_verifier = rustls::server::WebPkiClientVerifier::builder_with_provider(
        Arc::new(roots),
        Arc::new(rustls::crypto::aws_lc_rs::default_provider()),
    )
    .build()
    .expect("client verifier");
    HomeConfig {
        certificate_chain,
        private_key,
        client_cert_verifier,
        mux_limits: MuxLimits {
            max_concurrent_streams: MAX_CONCURRENT_STREAMS,
            decoder_buffer_bytes: DEFAULT_DECODER_BUFFER_BYTES,
        },
    }
}

/// How the test client behaves on its one carrier.
struct Client {
    /// Between TCP connect and the ClientHello.
    hello_delay: Duration,
    /// Send one PING after the server side has returned, and wait for its PONG.
    ping: bool,
    /// How long to hold the carrier after the server side has returned.
    hold: Duration,
}

/// Serves one carrier through `accept_measured` and returns its close context
/// once the carrier's driver has stopped.
///
/// ⚠ Runs on the test's current-thread runtime. `accepted` is sent with no
/// await before `accept_measured` takes `handshake_started`, so the client
/// cannot begin its hello delay before that instant.
async fn serve_one(
    listener: TcpListener,
    config: HomeConfig,
    accepted: oneshot::Sender<()>,
    established: oneshot::Sender<()>,
) -> CarrierCloseContext {
    let (stream, _) = listener.accept().await.expect("TCP accept");
    accepted.send(()).expect("client waits for accept");
    let (mut connection, measure) = accept_measured(CountingIo::new(stream), config)
        .await
        .expect("handshake completes");
    established.send(()).expect("client waits for the server");
    // The stream channel closes when the driver stops, after the peer is gone.
    assert!(
        timeout(LIMIT, connection.accept_stream())
            .await
            .expect("carrier ends")
            .is_err(),
        "the test client opens no streams"
    );
    measure.close_context("127.0.0.1:0", std::time::Instant::now())
}

async fn carrier(fixture: &Fixture, client: Client) -> CarrierCloseContext {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .await
        .expect("listener binds");
    let address = listener.local_addr().expect("listener address");
    let config = home_config(fixture).await;
    let (accepted_sender, accepted) = oneshot::channel();
    let (established_sender, established) = oneshot::channel();
    let server = tokio::spawn(serve_one(
        listener,
        config,
        accepted_sender,
        established_sender,
    ));

    let tcp = TcpStream::connect(address).await.expect("TCP connects");
    accepted.await.expect("server accepted");
    sleep(client.hello_delay).await;
    let mut tls = TlsConnector::from(Arc::new(fixture.client_config(0)))
        .connect("spl.local".try_into().expect("name"), tcp)
        .await
        .expect("mTLS handshake");
    established.await.expect("server side returned");

    if client.ping {
        tls.write_all(&Frame::control_ping([7; 8]).encode().expect("PING encodes"))
            .await
            .expect("PING writes");
        tls.flush().await.expect("PING flushes");
        let mut decoder = FrameDecoder::new();
        let mut buffer = [0_u8; 4096];
        let answered = timeout(LIMIT, async {
            loop {
                let read = tls.read(&mut buffer).await.expect("carrier reads");
                assert!(read > 0, "carrier closed before the PONG");
                decoder.feed(&buffer[..read]);
                if decoder
                    .drain()
                    .expect("frames decode")
                    .iter()
                    .any(|frame| frame.stream_id == 0 && frame.flags == FLAG_PONG)
                {
                    return;
                }
            }
        })
        .await;
        assert!(answered.is_ok(), "the PING is answered");
    }

    sleep(client.hold).await;
    // Drop the socket itself: no close_notify, as a phone losing its path does.
    let (tcp, _) = tls.into_inner();
    drop(tcp);
    timeout(LIMIT, server)
        .await
        .expect("server finishes")
        .expect("server task")
}

#[tokio::test]
async fn a_peer_that_sends_nothing_after_the_handshake_reads_zero_bytes() {
    let fixture = Fixture::established(1);
    let context = carrier(
        &fixture,
        Client {
            hello_delay: Duration::ZERO,
            ping: false,
            hold: Duration::ZERO,
        },
    )
    .await;
    assert_eq!(context.bytes_in_after_handshake, 0);
    assert_eq!(context.streams, 0);
}

#[tokio::test]
async fn a_ping_after_the_handshake_reads_as_post_handshake_bytes() {
    let fixture = Fixture::established(1);
    let context = carrier(
        &fixture,
        Client {
            hello_delay: Duration::ZERO,
            ping: true,
            hold: Duration::ZERO,
        },
    )
    .await;
    assert!(
        context.bytes_in_after_handshake > 0,
        "the PING's TLS record was read after the handshake: {context:?}"
    );
}

#[tokio::test]
async fn handshake_time_includes_a_slow_hello_and_age_starts_at_completion() {
    const HELLO_DELAY_MS: u64 = 400;
    const HOLD_MS: u64 = 300;
    let fixture = Fixture::established(1);
    let context = carrier(
        &fixture,
        Client {
            hello_delay: Duration::from_millis(HELLO_DELAY_MS),
            ping: false,
            hold: Duration::from_millis(HOLD_MS),
        },
    )
    .await;
    assert!(
        context.handshake_ms >= HELLO_DELAY_MS,
        "handshake_ms counts the wait for the hello: {context:?}"
    );
    // Age measured from TCP accept or from the start of TLS would include the
    // hello delay and break the upper bound.
    assert!(
        (HOLD_MS..HOLD_MS + HELLO_DELAY_MS / 2).contains(&context.age_ms),
        "age_ms runs from handshake completion to close: {context:?}"
    );
}

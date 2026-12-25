// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#![cfg(all(test, feature = "full-tests"))]

use super::*;
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::crypto::{aws_lc_rs::default_provider, verify_tls13_signature};
use rustls::pki_types::ServerName;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::time::{Instant, timeout};
use tokio_rustls::{TlsConnector, client::TlsStream};

#[path = "../../tests/door_support.rs"]
pub(super) mod support;
use support::{Fixture, get_over_carrier};

const SPL: &[u8] = b"solstone-spl/2";
const LIMIT: Duration = Duration::from_secs(10);

#[derive(Debug)]
struct TransportLeaf;

impl ServerCertVerifier for TransportLeaf {
    fn verify_server_cert(
        &self,
        cert: &CertificateDer<'_>,
        chain: &[CertificateDer<'_>],
        _: &ServerName<'_>,
        _: &[u8],
        _: UnixTime,
    ) -> Result<ServerCertVerified, RustlsError> {
        assert!(chain.is_empty());
        let (rest, leaf) = x509_parser::parse_x509_certificate(cert).unwrap();
        assert!(rest.is_empty());
        assert_eq!(leaf.subject(), leaf.issuer());
        assert_eq!(leaf.subject().to_string(), "CN=SPL");
        assert!(leaf.extensions().is_empty());
        leaf.verify_signature(None).unwrap();
        Ok(ServerCertVerified::assertion())
    }
    fn verify_tls12_signature(
        &self,
        _: &[u8],
        _: &CertificateDer<'_>,
        _: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, RustlsError> {
        unreachable!()
    }
    fn verify_tls13_signature(
        &self,
        msg: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, RustlsError> {
        verify_tls13_signature(
            msg,
            cert,
            dss,
            &default_provider().signature_verification_algorithms,
        )
    }
    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        vec![SignatureScheme::ECDSA_NISTP384_SHA384]
    }
}

fn device(offers: &[&[u8]]) -> rustls::ClientConfig {
    let mut cfg = rustls::ClientConfig::builder_with_provider(Arc::new(default_provider()))
        .with_protocol_versions(&[&rustls::version::TLS13])
        .unwrap()
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(TransportLeaf))
        .with_no_client_auth();
    cfg.alpn_protocols = offers.iter().map(|p| p.to_vec()).collect();
    cfg
}

fn door(f: &Fixture, limit: Duration) -> Arc<DoorLifecycle> {
    door_with_router(
        f,
        limit,
        Router::new().route("/test", axum::routing::get(|| async { "ok" })),
    )
}

fn door_with_router(f: &Fixture, limit: Duration, router: Router) -> Arc<DoorLifecycle> {
    let (authorization_sender, _) = watch::channel(DeviceDoorAuthorization::from(
        AuthorizedClientsRead::Missing,
    ));
    DoorLifecycle::new(DoorStartOptions {
        journal_root: f.root.clone(),
        port: 0,
        network_ipv4: None,
        handshake_timeout: limit,
        stream_stall_timeout: LIMIT,
        router,
        carrier_loop_iterations: Default::default(),
        handshake_authorization_read_ticks: Default::default(),
        authorization_sender,
        relay_admissions: Arc::new(RelayAdmissionRegistry::new()),
    })
}

async fn tls(stream: TcpStream, cfg: rustls::ClientConfig) -> TlsStream<TcpStream> {
    TlsConnector::from(Arc::new(cfg))
        .connect("spl.local".try_into().unwrap(), stream)
        .await
        .unwrap()
}

async fn closed(io: &mut (impl AsyncRead + Unpin)) {
    let mut buf = [0; 1];
    match timeout(Duration::from_secs(2), io.read(&mut buf))
        .await
        .unwrap()
    {
        Ok(0) => {}
        Err(e)
            if matches!(
                e.kind(),
                std::io::ErrorKind::UnexpectedEof
                    | std::io::ErrorKind::ConnectionReset
                    | std::io::ErrorKind::ConnectionAborted
            ) => {}
        other => panic!("expected closure without further bytes, got {other:?}"),
    }
}

async fn silent(mut stream: TcpStream, cfg: rustls::ClientConfig) {
    let mut client =
        rustls::ClientConnection::new(Arc::new(cfg), "spl.local".try_into().unwrap()).unwrap();
    let mut hello = Vec::new();
    client.write_tls(&mut hello).unwrap();
    assert!(!hello.is_empty());
    stream.write_all(&hello).await.unwrap();
    closed(&mut stream).await;
}

pub(super) async fn offered(addr: SocketAddr, kind: Option<u8>) -> (Vec<u8>, Vec<u8>) {
    let offers: &[&[u8]] = if kind == Some(0) {
        &[SPL]
    } else {
        &[b"h2", SPL]
    };
    let mut peer = tls(TcpStream::connect(addr).await.unwrap(), device(offers)).await;
    let session = peer.get_ref().1;
    assert_eq!(session.alpn_protocol(), Some(SPL));
    let leaf = session.peer_certificates().unwrap()[0].to_vec();
    let mut frame = kind.map_or_else(|| vec![0x11], |id| vec![1, 2, id]);
    frame.extend([7; 48]);
    peer.write_all(&frame).await.unwrap();
    peer.flush().await.unwrap();
    let mut reply = Vec::new();
    if kind.is_some() {
        reply.resize(34, 0);
        timeout(Duration::from_secs(2), peer.read_exact(&mut reply))
            .await
            .unwrap()
            .unwrap();
        assert_eq!(&reply[..2], &[2, 3]);
    }
    closed(&mut peer).await;
    (leaf, reply)
}

fn local(door: &DoorLifecycle) -> SocketAddr {
    (Ipv4Addr::LOCALHOST, door.bound_addr().unwrap().port()).into()
}

#[tokio::test]
async fn network_transport_unavailable_does_not_publish_or_fall_back() {
    let f = Fixture::established(1);
    let failed = door(&f, LIMIT);
    failed.loopback_carriers.fail_transport(&f.instance_id);
    assert!(!failed.ensure_started().await);
    assert!(!failed.rebind().await);
    assert!(matches!(
        failed.clone_outcome(),
        Some(DoorOutcome::Withheld(
            DoorWithheldReason::JournalUnavailable
        ))
    ));
    assert!(failed.bound_addr().is_none());
    assert!(
        failed
            .options
            .relay_admissions
            .door_availability()
            .is_none()
    );
    failed.shutdown_and_wait().await;
    let ready = door(&f, LIMIT);
    assert!(ready.ensure_started().await);
    assert!(ready.bound_addr().is_some());
    assert!(ready.options.relay_admissions.door_availability().is_some());
    ready.shutdown_and_wait().await;
}

#[tokio::test]
async fn network_offers_do_not_touch_legacy_and_only_one_boot_shares_a_leaf() {
    let f = Fixture::established(1);
    let d = door(&f, LIMIT);
    assert!(d.ensure_started().await);
    let addr = local(&d);
    silent(
        TcpStream::connect(addr).await.unwrap(),
        device(&[b"solstone-spl/20"]),
    )
    .await;
    let (first, traffic) = offered(addr, Some(0)).await;
    let (second, movement) = offered(addr, Some(1)).await;
    assert_eq!(first, second);
    assert_ne!(traffic, movement);
    assert_eq!(first, offered(addr, None).await.0);
    assert_eq!(d.options.carrier_loop_iterations.load(Ordering::Relaxed), 0);
    assert_eq!(
        d.options
            .handshake_authorization_read_ticks
            .load(Ordering::Relaxed),
        0
    );
    let mut peer = tls(TcpStream::connect(addr).await.unwrap(), f.client_config(0)).await;
    let mut decoder = spl_core::frame::FrameDecoder::new();
    let mut dialer = spl_core::frame::FrameDialer::default();
    for round in 0..2 {
        if round == 1 {
            assert!(d.rebind().await);
            assert_eq!(first, offered(local(&d), Some(0)).await.0);
        }
        assert_eq!(
            timeout(
                LIMIT,
                get_over_carrier(&mut peer, &mut decoder, &mut dialer, "/test")
            )
            .await
            .unwrap()
            .status,
            200
        );
    }
    #[cfg(debug_assertions)]
    assert_eq!(
        d.options
            .handshake_authorization_read_ticks
            .load(Ordering::Relaxed),
        1
    );
    d.pause_for_recovery(&f.root).await.unwrap();
    closed(&mut peer).await;
    d.shutdown_and_wait().await;
    let another = Fixture::established(1);
    for home in [&another, &f] {
        let next = door(home, LIMIT);
        assert!(next.ensure_started().await);
        assert_ne!(first, offered(local(&next), Some(0)).await.0);
        offered(local(&next), Some(1)).await;
        paired(home, local(&next)).await;
        next.shutdown_and_wait().await;
    }
}

fn active_config(d: &DoorLifecycle) -> Arc<DoorConnectionConfig> {
    d.loopback_carriers
        .connection
        .lock()
        .unwrap()
        .upgrade()
        .unwrap()
}

// A real TCP pair with time already spent between accept and the first
// poll of serve_carrier. Exercise the same slot and driver as accept_loop.
async fn delayed(d: &DoorLifecycle, elapsed: Duration) -> (TcpStream, tokio::task::JoinHandle<()>) {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
    let client = TcpStream::connect(listener.local_addr().unwrap())
        .await
        .unwrap();
    let (stream, peer) = listener.accept().await.unwrap();
    let config = active_config(d);
    let accepted = Instant::now() - elapsed;
    let slot = preauth::reserve(peer, accepted, config.handshake_timeout)
        .unwrap()
        .enter()
        .await
        .unwrap();
    assert_eq!(slot.accepted, accepted);
    let router = d.options.router.clone();
    let task = tokio::spawn(async move {
        let mut scope = recovery::Scope::default();
        serve_carrier(
            stream,
            Some(peer),
            router,
            config,
            LIMIT,
            (slot, None),
            &mut scope,
        )
        .await;
        scope.finish().await;
    });
    (client, task)
}

#[tokio::test]
async fn network_budget_is_measured_from_accept() {
    let f = Fixture::established(1);
    let d = door(&f, Duration::from_secs(30));
    assert!(d.ensure_started().await);
    let (stream, task) = delayed(&d, Duration::from_secs(5)).await;
    silent(stream, device(&[SPL])).await;
    task.await.unwrap();
    let (stream, task) = delayed(&d, Duration::from_secs(6)).await;
    let mut peer = tls(stream, f.client_config(0)).await;
    let response = timeout(
        LIMIT,
        get_over_carrier(
            &mut peer,
            &mut Default::default(),
            &mut Default::default(),
            "/test",
        ),
    )
    .await
    .unwrap();
    assert_eq!(response.status, 200);
    drop(peer);
    timeout(LIMIT, task).await.unwrap().unwrap();
    assert!(
        preauth::reserve(
            local(&d),
            Instant::now() - LIMIT,
            d.options.handshake_timeout
        )
        .is_none()
    );
    d.shutdown_and_wait().await;
    let d = door(&f, Duration::from_secs(3));
    assert!(d.ensure_started().await);
    let (stream, task) = delayed(&d, Duration::from_secs(2)).await;
    let mut peer = tls(stream, device(&[SPL])).await;
    // The first frame never arrives, so only the original second remains.
    closed(&mut peer).await;
    task.await.unwrap();
    d.shutdown_and_wait().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn network_blocked_legacy_certificate_cannot_hold_selection_or_extend_budget() {
    let f = Fixture::established(1);
    let d = door(&f, LIMIT);
    assert!(d.ensure_started().await);
    let config = active_config(&d);
    let (ready, entered) = tokio::sync::oneshot::channel();
    let (release, held) = std::sync::mpsc::channel();
    let worker = tokio::task::spawn_blocking(move || {
        let _guard = config.server_identity.lock().unwrap();
        ready.send(()).unwrap();
        let _ = held.recv_timeout(LIMIT);
    });
    entered.await.unwrap();
    let (stream, task) = delayed(&d, Duration::from_secs(9)).await;
    let ((), _) = tokio::join!(
        silent(stream, f.client_config(0)),
        offered(local(&d), Some(1))
    );
    task.await.unwrap();
    release.send(()).unwrap();
    worker.await.unwrap();
    #[cfg(debug_assertions)]
    assert_eq!(
        d.options
            .handshake_authorization_read_ticks
            .load(Ordering::Relaxed),
        1
    );
    d.shutdown_and_wait().await;
}

// Signal when an admitted driver's reply is genuinely parked on output.
struct Parked {
    stream: TcpStream,
    park: Arc<AtomicBool>,
    waiting: Arc<tokio::sync::Notify>,
}

impl AsyncRead for Parked {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<std::io::Result<()>> {
        Pin::new(&mut self.stream).poll_read(cx, buf)
    }
}
impl AsyncWrite for Parked {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<std::io::Result<usize>> {
        if self.park.load(Ordering::Acquire) {
            self.waiting.notify_one();
            return Poll::Pending;
        }
        Pin::new(&mut self.stream).poll_write(cx, buf)
    }
    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        Pin::new(&mut self.stream).poll_flush(cx)
    }
    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        Pin::new(&mut self.stream).poll_shutdown(cx)
    }
}

async fn controlled(
    d: &DoorLifecycle,
    network: bool,
    cfg: rustls::ClientConfig,
) -> (
    TlsStream<TcpStream>,
    Arc<AtomicBool>,
    Arc<tokio::sync::Notify>,
) {
    controlled_until(d, network, cfg, LIMIT).await
}
async fn controlled_until(
    d: &DoorLifecycle,
    network: bool,
    cfg: rustls::ClientConfig,
    limit: Duration,
) -> (
    TlsStream<TcpStream>,
    Arc<AtomicBool>,
    Arc<tokio::sync::Notify>,
) {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
    let client = TcpStream::connect(listener.local_addr().unwrap())
        .await
        .unwrap();
    let (stream, local) = listener.accept().await.unwrap();
    let peer = if network {
        ([192, 0, 2, 78], local.port()).into()
    } else {
        local
    };
    let slot = preauth::reserve(peer, Instant::now(), limit)
        .unwrap()
        .enter()
        .await
        .unwrap();
    let park = Arc::new(AtomicBool::new(false));
    let waiting = Arc::new(tokio::sync::Notify::new());
    let carriers = if network {
        d.running
            .lock()
            .unwrap()
            .as_ref()
            .unwrap()
            .network_carriers
            .as_ref()
            .unwrap()
            .clone()
    } else {
        d.loopback_carriers.clone()
    };
    let router = d.options.router.clone();
    let config = active_config(d);
    let stream = Parked {
        stream,
        park: park.clone(),
        waiting: waiting.clone(),
    };
    carriers.spawn(move |scope| {
        Box::pin(serve_carrier(
            stream,
            Some(peer),
            router,
            config,
            LIMIT,
            (slot, None),
            scope,
        ))
    });
    (tls(client, cfg).await, park, waiting)
}

// TLS finishes before ledger admission. In fixtures with one new leg at a
// time, separate its presence write from the next handshake or timed drain.
async fn handshake_recorded(d: &DoorLifecycle) {
    let config = active_config(d);
    timeout(LIMIT, config.dual.buffered.handshake_recorded.notified())
        .await
        .expect("handshake presence");
}

async fn blocked(f: &Fixture, d: &DoorLifecycle, network: bool) -> TlsStream<TcpStream> {
    let (mut peer, park, waiting) = controlled(d, network, f.client_config(0)).await;
    assert_eq!(
        timeout(
            LIMIT,
            get_over_carrier(
                &mut peer,
                &mut Default::default(),
                &mut Default::default(),
                "/test"
            )
        )
        .await
        .unwrap()
        .status,
        200
    );
    park.store(true, Ordering::Release);
    peer.write_all(
        &spl_core::frame::Frame::control_ping([1; 8])
            .encode()
            .unwrap(),
    )
    .await
    .unwrap();
    peer.flush().await.unwrap();
    timeout(LIMIT, waiting.notified()).await.unwrap();
    peer
}

#[tokio::test]
async fn network_rebind_and_shutdown_join_drivers_even_on_blocked_output() {
    let f = Fixture::established(1);
    let d = door(&f, LIMIT);
    assert!(d.ensure_started().await);
    let mut network = blocked(&f, &d, true).await;
    handshake_recorded(&d).await;
    let mut local = blocked(&f, &d, false).await;
    handshake_recorded(&d).await;
    assert!(timeout(Duration::from_secs(2), d.rebind()).await.unwrap());
    closed(&mut network).await;
    let mut replacement = blocked(&f, &d, true).await;
    handshake_recorded(&d).await;
    timeout(Duration::from_secs(2), d.shutdown_and_wait())
        .await
        .unwrap();
    closed(&mut replacement).await;
    closed(&mut local).await;
}

#[tokio::test]
async fn network_recovery_joins_parked_drivers_before_changing_home() {
    let f = Fixture::established(1);
    let d = door(&f, LIMIT);
    assert!(d.ensure_started().await);
    let addr = local(&d);
    let leaf = offered(addr, Some(0)).await.0;
    let mut network = blocked(&f, &d, true).await;
    let mut loopback = blocked(&f, &d, false).await;
    timeout(Duration::from_secs(2), d.pause_for_recovery(&f.root))
        .await
        .unwrap()
        .unwrap();
    closed(&mut network).await;
    closed(&mut loopback).await;
    let restored = Fixture::established(1);
    for file in [
        "link/ca/cert.pem",
        "link/ca/private.pem",
        "link/state.json",
        "link/authorized_clients.json",
    ] {
        std::fs::copy(restored.root.join(file), f.root.join(file)).unwrap();
    }
    d.resume_after_recovery(&f.root).await.unwrap();
    // These options ask for any free port. Recovery returns to the one in use.
    assert_eq!(local(&d), addr);
    assert_ne!(leaf, offered(addr, Some(0)).await.0);
    offered(addr, Some(1)).await;
    paired(&restored, addr).await;
    d.shutdown_and_wait().await;
}

// A device already paired with this home signs in and gets a reply.
async fn paired(home: &Fixture, addr: SocketAddr) {
    let mut peer = tls(
        TcpStream::connect(addr).await.unwrap(),
        home.client_config(0),
    )
    .await;
    let mut decoder = spl_core::frame::FrameDecoder::new();
    let mut dialer = spl_core::frame::FrameDialer::default();
    let reply = get_over_carrier(&mut peer, &mut decoder, &mut dialer, "/test");
    assert_eq!(timeout(LIMIT, reply).await.unwrap().status, 200);
}

async fn certless(f: &Fixture, d: &DoorLifecycle) -> TlsStream<TcpStream> {
    let cfg = spl_transport::tls::pairing_config(&spl_core::ca::sha256(f.ca_der())[..16]).unwrap();
    tls(TcpStream::connect(local(d)).await.unwrap(), cfg).await
}

#[track_caller]
fn ping(peer: &mut TlsStream<TcpStream>) -> impl Future<Output = ()> + '_ {
    let caller = std::panic::Location::caller();
    async move {
        let ping = spl_core::frame::Frame::control_ping([5; 8])
            .encode()
            .unwrap();
        peer.write_all(&ping).await.unwrap();
        peer.flush().await.unwrap();
        let mut bytes = vec![0; ping.len()];
        timeout(Duration::from_secs(2), peer.read_exact(&mut bytes))
            .await
            .unwrap_or_else(|_| panic!("pong deadline at {caller}"))
            .unwrap_or_else(|error| panic!("pong at {caller}: {error}"));
        let mut decoder = spl_core::frame::FrameDecoder::new();
        decoder.feed(&bytes);
        assert_eq!(
            decoder.drain().unwrap()[0].control_pong_nonce(),
            Some([5; 8])
        );
    }
}

#[tokio::test]
async fn network_pairing_survivors_keep_slots_and_expiry_across_rebind() {
    let f = Fixture::established(0);
    let d = door(&f, LIMIT);
    assert!(d.ensure_started().await);
    let store = NonceStore::new(&f.root);
    let open = |nonce: &str| {
        store
            .add(
                nonce.into(),
                "phone".into(),
                "".into(),
                false,
                unix_seconds(),
            )
            .unwrap()
    };
    let old = active_config(&d);
    open("before");
    let mut peers = Vec::new();
    for _ in 0..4 {
        let mut peer = certless(&f, &d).await;
        ping(&mut peer).await;
        peers.push(peer);
    }
    assert!(d.rebind().await);
    for peer in &mut peers {
        ping(peer).await;
    }
    let mut excess = certless(&f, &d).await;
    closed(&mut excess).await;
    assert_eq!(d.pairing_cap_refusals(), 1);
    store.consume("before", unix_seconds()).unwrap().unwrap();
    // Observe the close after the normal expiry grace.
    timeout(LIMIT, async {
        for peer in &mut peers {
            let mut b = [0; 1];
            match peer.read(&mut b).await {
                Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => {}
                Ok(0) => {}
                other => panic!("surviving pairing carrier was not retired: {other:?}"),
            }
        }
    })
    .await
    .unwrap();
    assert_eq!(
        active_config(&d)
            .pairing_registry
            .active
            .load(Ordering::Acquire),
        0
    );
    assert_eq!(
        *old.dual.closed.borrow(),
        Some(spl_home::CarrierClose::LocalClose)
    );
    open("after");
    let mut fresh = certless(&f, &d).await;
    ping(&mut fresh).await;
    d.shutdown_and_wait().await;
}

#[tokio::test]
async fn network_revocation_reports_local_close_even_with_parked_output() {
    let f = Fixture::established(1);
    let d = door(&f, LIMIT);
    assert!(d.ensure_started().await);
    let mut peer = blocked(&f, &d, false).await;
    let mut closed_signal = active_config(&d).dual.closed.subscribe();
    assert!(f.remove_authorization(0).authorized_removed);
    timeout(Duration::from_secs(3), closed_signal.changed())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        *closed_signal.borrow(),
        Some(spl_home::CarrierClose::LocalClose)
    );
    closed(&mut peer).await;
    d.shutdown_and_wait().await;
}

#[tokio::test]
async fn network_refusal_report_contention_permits_ping_and_stop() {
    use solstone_core_journal_io::{LockOptions, hold_lock};
    use spl_core::frame::{FLAG_OPEN, Frame, FrameDecoder};
    let f = Fixture::established(1);
    let d = door(&f, LIMIT);
    assert!(d.ensure_started().await);
    let config = active_config(&d);
    let mut peer = tls(
        TcpStream::connect(local(&d)).await.unwrap(),
        f.client_config(0),
    )
    .await;
    // Contend only with the refusal reporter. Recovery deliberately
    // joins a blocked handshake writer, covered by the presence test.
    timeout(LIMIT, config.dual.buffered.handshake_recorded.notified())
        .await
        .unwrap();
    for id in (1..=33).step_by(2) {
        peer.write_all(&Frame::new(id, FLAG_OPEN, Vec::new()).encode().unwrap())
            .await
            .unwrap();
    }
    peer.flush().await.unwrap();
    let mut decoder = FrameDecoder::new();
    timeout(Duration::from_secs(2), async {
        let mut buffer = [0; 4096];
        loop {
            let n = peer.read(&mut buffer).await.unwrap();
            assert!(n > 0);
            decoder.feed(&buffer[..n]);
            if decoder
                .drain()
                .unwrap()
                .iter()
                .any(|frame| frame.stream_id == 33)
            {
                break;
            }
        }
    })
    .await
    .unwrap();
    let held = hold_lock(
        &config.authorized_clients_path,
        LockOptions {
            mode: Some(0o600),
            ..Default::default()
        },
    )
    .unwrap();
    let start = Instant::now();
    timeout(LIMIT, config.dual.reporting.notified())
        .await
        .unwrap();
    ping(&mut peer).await;
    timeout(Duration::from_secs(2), d.shutdown_and_wait())
        .await
        .unwrap();
    closed(&mut peer).await;
    assert!(start.elapsed() < Duration::from_secs(9));
    drop(held);
}

#[tokio::test]
async fn network_enforcement_joins_parked_drivers_across_rebind_and_spares_other_devices() {
    let f = Fixture::established(2);
    let d = door(&f, LIMIT);
    assert!(d.ensure_started().await);
    let old = active_config(&d);
    let mut forwarded = blocked(&f, &d, false).await;
    let mut control = tls(
        TcpStream::connect(local(&d)).await.unwrap(),
        f.client_config(1),
    )
    .await;
    ping(&mut control).await;
    assert!(d.rebind().await);
    let config = active_config(&d);
    assert!(Arc::ptr_eq(&old.dual.live, &config.dual.live));
    let mut direct = blocked(&f, &d, true).await;
    let nonce = NonceStore::new(&f.root);
    nonce
        .add(
            "active".into(),
            "phone".into(),
            "".into(),
            false,
            unix_seconds(),
        )
        .unwrap();
    let mut pairing = certless(&f, &d).await;
    ping(&mut pairing).await;
    let digest = spl_core::ca::sha256(f.client_der(0));
    timeout(LIMIT, config.dual.live.enforce(digest).wait())
        .await
        .unwrap();
    closed(&mut direct).await;
    closed(&mut forwarded).await;
    ping(&mut control).await;
    ping(&mut pairing).await;
    timeout(LIMIT, config.dual.live.disable_legacy().wait())
        .await
        .unwrap();
    closed(&mut control).await;
    closed(&mut pairing).await;
    d.shutdown_and_wait().await;
}

#[tokio::test]
async fn network_explicit_retirement_stops_an_open_handler_and_an_idle_stream() {
    stalled_handler(false).await;
}

#[tokio::test]
async fn network_disconnect_bounds_handler_drain_and_keeps_replacement() {
    stalled_handler(true).await;
}

async fn stalled_handler(disconnect: bool) {
    use solstone_core_sol_link::generations::Removal;
    use spl_core::frame::{FLAG_DATA, FLAG_OPEN, Frame};
    struct Running(Arc<AtomicBool>, Arc<tokio::sync::Notify>);
    impl Drop for Running {
        fn drop(&mut self) {
            self.0.store(false, Ordering::Release);
            self.1.notify_one();
        }
    }
    let f = Fixture::established(1);
    let active = Arc::new(AtomicBool::new(false));
    let ready = Arc::new(tokio::sync::Notify::new());
    let ended = Arc::new(tokio::sync::Notify::new());
    let finish = ended.clone();
    let task = active.clone();
    let start = ready.clone();
    // Use the listener's production stream dispatcher with a handler
    // that would never finish without explicit cancellation.
    let stalled = Router::new().route(
        "/wait",
        axum::routing::get(move || async move {
            task.store(true, Ordering::Release);
            let _running = Running(task, finish);
            start.notify_one();
            std::future::pending::<String>().await
        }),
    );
    let d = door_with_router(&f, LIMIT, stalled);
    assert!(d.ensure_started().await);
    let mut peer = tls(
        TcpStream::connect(local(&d)).await.unwrap(),
        f.client_config(0),
    )
    .await;
    for frame in [
        Frame::new(
            1,
            FLAG_OPEN | FLAG_DATA,
            b"GET /wait HTTP/1.1\r\nHost: fixture\r\n\r\n".to_vec(),
        ),
        Frame::new(3, FLAG_OPEN, Vec::new()),
    ] {
        peer.write_all(&frame.encode().unwrap()).await.unwrap();
    }
    peer.flush().await.unwrap();
    timeout(LIMIT, ready.notified()).await.unwrap();
    assert!(active.load(Ordering::Acquire));
    if disconnect {
        drop(peer);
        let mut replacement = tls(
            TcpStream::connect(local(&d)).await.unwrap(),
            f.client_config(0),
        )
        .await;
        ping(&mut replacement).await;
        timeout(Duration::from_secs(4), ended.notified())
            .await
            .unwrap();
        assert!(!active.load(Ordering::Acquire));
        ping(&mut replacement).await;
        d.shutdown_and_wait().await;
        return;
    }
    let removed = Removal {
        certificates: [spl_core::ca::sha256(f.client_der(0))].into(),
        generations: Default::default(),
    };
    timeout(LIMIT, active_config(&d).dual.live.retire(&removed).wait())
        .await
        .unwrap();
    assert!(!active.load(Ordering::Acquire));
    closed(&mut peer).await;
    d.shutdown_and_wait().await;
}

#[derive(Default)]
pub(super) struct Buffered {
    pub(super) handshake_recorded: tokio::sync::Notify,
    pub(super) pause: AtomicBool,
    pub(super) waiting: tokio::sync::Notify,
    pub(super) eof: tokio::sync::Notify,
}

#[tokio::test]
async fn network_buffered_open_at_eof_preserves_body_error_and_stops_dispatch() {
    use spl_core::frame::{FLAG_DATA, FLAG_OPEN, Frame};
    let f = Fixture::established(1);
    let entered = Arc::new(tokio::sync::Notify::new());
    let body_error = Arc::new(tokio::sync::Notify::new());
    let ready = entered.clone();
    let error = body_error.clone();
    let calls = Arc::new(AtomicUsize::new(0));
    let count = calls.clone();
    let router = Router::new().route(
        "/upload",
        axum::routing::post(move |body: Body| async move {
            count.fetch_add(1, Ordering::SeqCst);
            ready.notify_one();
            if axum::body::to_bytes(body, 4096).await.is_err() {
                error.notify_one();
            }
            StatusCode::BAD_REQUEST
        }),
    );
    let d = door_with_router(&f, LIMIT, router);
    assert!(d.ensure_started().await);
    let config = active_config(&d);
    let mut peer = tls(
        TcpStream::connect(local(&d)).await.unwrap(),
        f.client_config(0),
    )
    .await;
    for id in [1, 3] {
        let frame = Frame::new(
            id,
            FLAG_OPEN | FLAG_DATA,
            b"POST /upload HTTP/1.1\r\nHost: fixture\r\nContent-Length: 64\r\n\r\nstart".to_vec(),
        );
        peer.write_all(&frame.encode().unwrap()).await.unwrap();
        peer.flush().await.unwrap();
        if id == 1 {
            timeout(LIMIT, entered.notified()).await.unwrap();
            config.dual.buffered.pause.store(true, Ordering::Release);
        }
    }
    timeout(LIMIT, config.dual.buffered.waiting.notified())
        .await
        .unwrap();
    let iterations = config.carrier_loop_iterations.load(Ordering::Relaxed);
    let mut closed = config.dual.closed.subscribe();
    drop(peer);
    timeout(LIMIT, body_error.notified()).await.unwrap();
    timeout(LIMIT, closed.changed()).await.unwrap().unwrap();
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert_eq!(
        config.carrier_loop_iterations.load(Ordering::Relaxed),
        iterations
    );
    d.shutdown_and_wait().await;
}

#[cfg(unix)]
#[path = "linked_tests.rs"]
mod linked_tests;

#[tokio::test]
async fn network_presence_worker_keeps_target_until_recovery_drain() {
    use solstone_core_journal_io::whole_journal_restore::TargetRestoreHold;
    for (handshake, admitted) in [(true, false), (true, true), (false, true)] {
        let f = Fixture::established(2);
        let d = door(&f, LIMIT);
        assert!(d.ensure_started().await);
        let config = active_config(&d);
        let (release, hold) = std::sync::mpsc::channel();
        let (signal, started) = tokio::sync::oneshot::channel();
        *config.dual.hold_presence.lock().unwrap() = Some((handshake, admitted, signal, hold));
        let mut peer = tls(
            TcpStream::connect(local(&d)).await.unwrap(),
            f.client_config(0),
        )
        .await;
        if !handshake {
            ping(&mut peer).await;
        }
        timeout(LIMIT, started).await.unwrap().unwrap();
        // The worker is blocked. Both this driver and another must make progress.
        ping(&mut peer).await;
        let mut other = tls(
            TcpStream::connect(local(&d)).await.unwrap(),
            f.client_config(1),
        )
        .await;
        ping(&mut other).await;
        let _target = TargetRestoreHold::acquire(config.dual.target.root().unwrap()).unwrap();
        let mut pause = std::pin::pin!(d.pause_for_recovery(&f.root));
        assert!(
            timeout(Duration::from_millis(100), pause.as_mut())
                .await
                .is_err()
        );
        closed(&mut peer).await;
        closed(&mut other).await;
        release.send(()).unwrap();
        timeout(LIMIT, pause).await.unwrap().unwrap();
        let devices = f.root.join("link/devices.json");
        use solstone_core_sol_link::ledger::{DeviceActivityRead, read_device_activity};
        let original = format!("sha256:{}", spl_core::ca::sha256_hex(f.client_der(0)));
        let persisted = match read_device_activity(&devices) {
            DeviceActivityRead::Present(rows) => rows.contains_key(&original),
            DeviceActivityRead::Missing => false,
            _ => panic!("invalid activity ledger after recovery drain"),
        };
        assert_eq!(persisted, admitted);
        std::fs::write(&devices, b"{}").unwrap();
        d.shutdown_and_wait().await;
        assert_eq!(std::fs::read(devices).unwrap(), b"{}");
    }
}

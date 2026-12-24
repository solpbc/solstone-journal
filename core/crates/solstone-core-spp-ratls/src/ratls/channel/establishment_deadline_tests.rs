// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#![cfg(all(test, feature = "full-tests"))]

//! Establishment waits over loopback sockets, on a clock the peer moves
//! between its own writes. No test waits out a real allowance.

use super::*;
use crate::{CompositeVerdict, CompositeVerificationError, CompositeVerificationInput};
use rcgen::{CertificateParams, KeyPair};
use rustls::pki_types::{PrivateKeyDer, PrivatePkcs8KeyDer};
use rustls::{ServerConfig, ServerConnection};
use solstone_core_spp_attest::CpuBundle;
use std::net::TcpListener;
use std::thread;

const ALLOWANCE: Duration = Duration::from_secs(120);
/// Real time a caller may still wait once a peer has moved the clock this close.
const LEFT: Duration = Duration::from_millis(200);
/// Real time a silent peer waits for the caller to leave first.
const HOLD: Duration = Duration::from_secs(3);

struct MovedClock(Mutex<Instant>);

impl MovedClock {
    fn new() -> Self {
        Self(Mutex::new(Instant::now()))
    }

    fn advance(&self, by: Duration) {
        *self.0.lock().unwrap() += by;
    }
}

impl AdmissionClock for MovedClock {
    fn now_system(&self) -> SystemTime {
        SystemTime::UNIX_EPOCH
    }
    fn now_monotonic(&self) -> Instant {
        *self.0.lock().unwrap()
    }
}

struct NeverReached;

impl CompositeVerifier for NeverReached {
    fn verify(
        &self,
        _: CpuBundle<'_>,
        _: CompositeVerificationInput<'_>,
    ) -> Result<CompositeVerdict, CompositeVerificationError> {
        unreachable!("no peer here presents evidence")
    }
}

fn listen() -> (TcpListener, SocketAddr) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    (listener, address)
}

/// The reported refusal and how many engines were tried.
fn refusal(addresses: &[SocketAddr], clock: &MovedClock) -> (&'static str, u8) {
    let error = establish_within_deadline(
        addresses,
        &RatlsEndpoint::new("127.0.0.1", 9443),
        &[7; 32],
        Path::new("."),
        SystemTime::UNIX_EPOCH,
        None,
        None,
        None,
        &NeverReached,
        ALLOWANCE,
        1,
        clock,
    )
    .err()
    .expect("no peer here is admitted");
    let attempted = error
        .selected_failure
        .map_or(0, |failure| failure.attempted);
    (error.reason_code, attempted)
}

fn accept_preface(listener: &TcpListener) -> (TcpStream, [u8; 40]) {
    listener.set_nonblocking(true).unwrap();
    let limit = Instant::now() + HOLD;
    let (mut socket, _) = loop {
        match listener.accept() {
            Err(error) if error.kind() == ErrorKind::WouldBlock && Instant::now() < limit => {
                thread::sleep(Duration::from_millis(5));
            }
            accepted => break accepted.expect("the caller connects"),
        }
    };
    socket.set_nonblocking(false).unwrap();
    socket.set_read_timeout(Some(HOLD)).unwrap();
    let mut preface = [0; 40];
    socket.read_exact(&mut preface).unwrap();
    (socket, preface)
}

/// The server's whole first flight, unsent.
fn server_flight(socket: &mut TcpStream) -> Vec<u8> {
    let key = KeyPair::generate().unwrap();
    let certificate = CertificateParams::new(vec!["spp-engine".to_owned()])
        .unwrap()
        .self_signed(&key)
        .unwrap();
    let config = ServerConfig::builder_with_provider(Arc::new(
        rustls::crypto::aws_lc_rs::default_provider(),
    ))
    .with_protocol_versions(&[&rustls::version::TLS13])
    .unwrap()
    .with_no_client_auth()
    .with_single_cert(
        vec![certificate.der().clone()],
        PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(key.serialize_der())),
    )
    .unwrap();
    let mut server = ServerConnection::new(Arc::new(config)).unwrap();
    while !server.wants_write() {
        server.read_tls(socket).unwrap();
        server.process_new_packets().unwrap();
    }
    let mut flight = Vec::new();
    while server.wants_write() {
        server.write_tls(&mut flight).unwrap();
    }
    flight
}

/// Bytes the caller sends from here on, and whether it left before the peer
/// stopped holding the connection open.
fn until_caller_leaves(socket: &mut TcpStream) -> (usize, bool) {
    let mut received = 0;
    let mut buffer = [0; 512];
    loop {
        match socket.read(&mut buffer) {
            Ok(0) => return (received, true),
            Ok(count) => received += count,
            Err(error) => {
                return (
                    received,
                    !matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut),
                );
            }
        }
    }
}

#[test]
fn handshake_waits_share_the_allowance() {
    // Bytes per piece, pieces sent, and how far the clock moves before each.
    for (label, size, pieces, step) in [
        ("slow pieces", 32, 5, Duration::from_secs(30)),
        ("silence near the end", 32, 1, ALLOWANCE - LEFT),
        ("whole flight too late", usize::MAX, 1, ALLOWANCE),
    ] {
        let clock = MovedClock::new();
        let (listener, address) = listen();
        thread::scope(|scope| {
            let peer = scope.spawn(|| {
                let (mut socket, _) = accept_preface(&listener);
                let flight = server_flight(&mut socket);
                for piece in flight.chunks(size).take(pieces) {
                    clock.advance(step);
                    if socket.write_all(piece).is_err() {
                        break;
                    }
                }
                until_caller_leaves(&mut socket)
            });
            assert_eq!(
                refusal(&[address], &clock),
                ("gateway_unreachable", 1),
                "{label}"
            );
            assert_eq!(peer.join().unwrap(), (0, true), "{label}");
        });
    }
}

#[test]
fn a_second_engine_gets_only_what_the_first_left() {
    let clock = MovedClock::new();
    let (first, first_address) = listen();
    let (second, second_address) = listen();
    thread::scope(|scope| {
        let stalled = scope.spawn(|| {
            let (_socket, preface) = accept_preface(&first);
            clock.advance(ALLOWANCE - LEFT);
            preface
        });
        let silent = scope.spawn(|| {
            let (mut socket, preface) = accept_preface(&second);
            (preface, until_caller_leaves(&mut socket).1)
        });
        assert_eq!(
            refusal(&[first_address, second_address], &clock),
            ("gateway_unreachable", 2)
        );
        let first_preface = stalled.join().unwrap();
        let (second_preface, left) = silent.join().unwrap();
        assert!(
            left,
            "the second engine held the caller for a fresh allowance"
        );
        assert_ne!(
            first_preface, second_preface,
            "each attempt has its own nonce"
        );
    });
}

#[test]
fn a_spent_allowance_never_reaches_the_second_engine() {
    let clock = MovedClock::new();
    let (first, first_address) = listen();
    let (second, second_address) = listen();
    second.set_nonblocking(true).unwrap();
    thread::scope(|scope| {
        scope.spawn(|| {
            let _connection = accept_preface(&first);
            clock.advance(ALLOWANCE);
        });
        assert_eq!(
            refusal(&[first_address, second_address], &clock),
            ("gateway_unreachable", 1)
        );
    });
    assert_eq!(second.accept().unwrap_err().kind(), ErrorKind::WouldBlock);
}

/// Only Linux leaves a connection waiting when the listener's queue is full.
#[cfg(target_os = "linux")]
#[test]
fn connecting_waits_only_for_what_is_left() {
    use socket2::{Domain, Socket, Type};

    let clock = MovedClock::new();
    let (first, first_address) = listen();
    let full = Socket::new(Domain::IPV4, Type::STREAM, None).unwrap();
    full.bind(&SocketAddr::from(([127, 0, 0, 1], 0)).into())
        .unwrap();
    full.listen(0).unwrap();
    let full_address = full.local_addr().unwrap().as_socket().unwrap();
    let _queued = TcpStream::connect(full_address).unwrap();
    thread::scope(|scope| {
        scope.spawn(|| {
            let _connection = accept_preface(&first);
            clock.advance(ALLOWANCE - LEFT);
        });
        let started = Instant::now();
        assert_eq!(
            refusal(&[first_address, full_address], &clock),
            ("gateway_unreachable", 2)
        );
        assert!(started.elapsed() < MULTI_ADDRESS_CONNECT_TIMEOUT / 2);
    });
}

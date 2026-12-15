// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#![cfg(all(test, feature = "full-tests"))]

use super::*;
use solstone_core_sol_link::generations::{HomeFiles, publication};
use spl_core::{
    generation::Parents,
    proof::{Outcome, Pending, ProofKind},
};
use std::os::unix::fs::PermissionsExt;

const ID: [u8; 16] = [41; 16];
const DEV: [u8; 32] = [42; 32];
const MIG: [u8; 32] = [43; 32];
type Client = TlsStream<TcpStream>;

enum Seed {
    Empty,
    Migration,
    Provisional,
    Expired,
}

fn now() -> u64 {
    unix_seconds().try_into().unwrap()
}

fn private_ledger(f: &Fixture) {
    std::fs::set_permissions(
        f.root.join("link/authorized_clients.json"),
        std::fs::Permissions::from_mode(0o600),
    )
    .unwrap();
}

fn install(f: &Fixture, d: &DoorLifecycle, seed: Seed) -> tempfile::TempDir {
    install_with_limit(f, d, seed, Duration::from_secs(10))
}
fn install_with_limit(
    f: &Fixture,
    d: &DoorLifecycle,
    seed: Seed,
    choice_drain_limit: Duration,
) -> tempfile::TempDir {
    let account = tempfile::tempdir_in(f.root.parent().unwrap()).unwrap();
    for path in [&f.root, &f.root.join("link"), &account.path().to_path_buf()] {
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o700)).unwrap();
    }
    private_ledger(f);
    let jid = f.instance_id.replace('-', "");
    let jid = std::array::from_fn(|i| u8::from_str_radix(&jid[2 * i..2 * i + 2], 16).unwrap());
    let files = HomeFiles::open(&f.root, account.path(), jid).unwrap();
    let cid = spl_core::ca::sha256(f.client_der(0));
    let view = files
        .with_lock(true, |store| {
            let t = if matches!(seed, Seed::Expired) {
                now() - 901
            } else {
                now()
            };
            publication::initialize(store, t).unwrap();
            let keys = Parents { dev: DEV, mig: MIG };
            match seed {
                Seed::Empty => (),
                Seed::Migration => publication::migrate(store, ID, cid, keys, t).unwrap(),
                Seed::Provisional | Seed::Expired => {
                    let ticket = publication::issue(store, ID, cid, t).unwrap();
                    publication::commit(store, ticket, keys, t).unwrap();
                }
            }
            publication::start_view(store, now()).unwrap()
        })
        .unwrap();
    d.loopback_carriers.attach(Arc::new(linked::Service {
        direct: Default::default(),
        migration: Default::default(),
        files,
        view,
        stopped: Default::default(),
        locking: Default::default(),
        lose_registration: Default::default(),
        interrupt_pair: Default::default(),
        registered: Default::default(),
        draining: Default::default(),
        choice_drain_limit,
        hold_legacy: Default::default(),
        hold_move: Default::default(),
    }));
    account
}

fn identity_door(f: &Fixture) -> Arc<DoorLifecycle> {
    routes(f, Router::new())
}

fn routes(f: &Fixture, extra: Router) -> Arc<DoorLifecycle> {
    let router = Router::new()
        .route(
            "/who",
            axum::routing::get(|Extension(identity): Extension<AccessBasis>| async move {
                let AccessBasis::LinkedDevice {
                    cid,
                    carrier,
                    leaf_spki,
                } = identity
                else {
                    panic!("missing linked identity")
                };
                assert!(leaf_spki.is_empty());
                format!("{carrier:?} {}", cid.as_str())
            }),
        )
        .route("/test", axum::routing::get(|| async { "ok" }));
    let router = crate::authorization_gate::authorized_router_with_router(
        router.merge(extra),
        f.root.clone(),
        watch::channel(DeviceDoorAuthorization::from(
            AuthorizedClientsRead::Missing,
        ))
        .1,
    )
    .into_inner();
    door_with_router(f, LIMIT, router)
}

async fn open(d: &DoorLifecycle) -> Client {
    tls(TcpStream::connect(local(d)).await.unwrap(), device(&[SPL])).await
}
async fn submit(peer: &mut Client, id: [u8; 16], kind: ProofKind, wrong_binding: bool) -> Pending {
    let mut binding = peer
        .get_ref()
        .1
        .export_keying_material([0; 32], b"EXPORTER-Channel-Binding", Some(&[]))
        .unwrap();
    if wrong_binding {
        binding[0] ^= 1;
    }
    let (pending, auth) = Pending::begin(
        kind,
        id,
        binding,
        if kind == ProofKind::Traffic {
            &DEV
        } else {
            &MIG
        },
    )
    .unwrap();
    peer.write_all(&auth).await.unwrap();
    peer.flush().await.unwrap();
    pending
}
async fn verdict(peer: &mut Client, pending: Pending, expected: u8) {
    let mut reply = [0; 34];
    timeout(LIMIT, peer.read_exact(&mut reply))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(&reply[..2], &[2, expected]);
    let outcome = pending.finish(&reply);
    match expected {
        0 => assert!(outcome == Outcome::Traffic(ID)),
        1 => assert!(outcome == Outcome::Revoked(ID)),
        _ => assert!(outcome == Outcome::Retry),
    }
    if expected != 0 {
        closed(peer).await;
    }
}
#[path = "migration_tests.rs"]
mod migration_tests;
#[path = "pair_issue_tests.rs"]
mod pair_issue_tests;
#[path = "successor_tests.rs"]
mod successor_tests;

async fn move_leg(mut peer: Client) -> Client {
    let pending = submit(&mut peer, ID, ProofKind::Move, false).await;
    identified(peer, pending, ID).await
}
async fn identified(mut peer: Client, pending: Pending, id: [u8; 16]) -> Client {
    let mut reply = [0; 34];
    timeout(LIMIT, peer.read_exact(&mut reply))
        .await
        .unwrap()
        .unwrap();
    assert!(pending.finish(&reply) == Outcome::MoveOnly(id));
    let mut head = [0; 3];
    timeout(LIMIT, peer.read_exact(&mut head))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(head[0], 0x33);
    let size = usize::from(u16::from_be_bytes([head[1], head[2]]));
    assert!((8..=72).contains(&size));
    timeout(LIMIT, peer.read_exact(&mut vec![0; size]))
        .await
        .unwrap()
        .unwrap();
    peer
}
async fn refuse(d: &DoorLifecycle, expected: u8, kind: ProofKind) {
    let mut peer = open(d).await;
    let pending = submit(&mut peer, ID, kind, false).await;
    verdict(&mut peer, pending, expected).await;
}
async fn accepted(mut peer: Client, f: &Fixture, carrier: Carrier) -> Client {
    let pending = submit(&mut peer, ID, ProofKind::Traffic, false).await;
    verdict(&mut peer, pending, 0).await;
    let response = timeout(
        LIMIT,
        get_over_carrier(
            &mut peer,
            &mut Default::default(),
            &mut Default::default(),
            "/who",
        ),
    )
    .await
    .unwrap();
    assert_eq!(response.status, 200);
    assert_eq!(
        response.body,
        format!(
            "{carrier:?} sha256:{}",
            spl_core::ca::sha256_hex(f.client_der(0))
        )
        .as_bytes()
    );
    peer
}
async fn legacy(f: &Fixture, d: &DoorLifecycle, index: usize) -> Client {
    tls(
        TcpStream::connect(local(d)).await.unwrap(),
        f.client_config(index),
    )
    .await
}

#[tokio::test]
async fn migration_closes_both_legacy_routes_before_ok_and_preserves_control() {
    let f = Fixture::established(2);
    let d = identity_door(&f);
    let _account = install(&f, &d, Seed::Migration);
    assert!(d.ensure_started().await);
    let mut local_old = blocked(&f, &d, false).await;
    let mut network_old = blocked(&f, &d, true).await;
    let mut control = legacy(&f, &d, 1).await;
    ping(&mut control).await;
    let mut keyed = accepted(open(&d).await, &f, Carrier::ViaSpl).await;
    closed(&mut local_old).await;
    closed(&mut network_old).await;
    closed(&mut legacy(&f, &d, 0).await).await;
    assert!(d.rebind().await);
    ping(&mut keyed).await;
    ping(&mut control).await;
    closed(&mut legacy(&f, &d, 0).await).await;
    let mut retry = accepted(open(&d).await, &f, Carrier::ViaSpl).await;
    ping(&mut retry).await;
    d.shutdown_and_wait().await;
    closed(&mut keyed).await;
    closed(&mut retry).await;
}

#[tokio::test]
async fn provisional_never_permits_legacy_and_expires_without_a_tombstone() {
    for seed in [Seed::Provisional, Seed::Expired] {
        let f = Fixture::established(1);
        let d = identity_door(&f);
        let expired = matches!(seed, Seed::Expired);
        let _account = install(&f, &d, seed);
        assert!(d.ensure_started().await);
        closed(&mut legacy(&f, &d, 0).await).await;
        if expired {
            refuse(&d, 2, ProofKind::Traffic).await;
        } else {
            refuse(&d, 2, ProofKind::Move).await;
            let mut peer = accepted(open(&d).await, &f, Carrier::ViaSpl).await;
            ping(&mut peer).await;
        }
        d.shutdown_and_wait().await;
    }
}

#[tokio::test]
async fn ledger_loss_never_promotes_and_revocation_does_not_require_membership() {
    let f = Fixture::established(2);
    let d = identity_door(&f);
    let _account = install(&f, &d, Seed::Migration);
    assert!(d.ensure_started().await);
    // Another device in a valid ledger cannot authorize this generation.
    assert!(f.remove_authorization(0).authorized_removed);
    refuse(&d, 2, ProofKind::Traffic).await;
    ping(&mut legacy(&f, &d, 1).await).await;
    f.restore_authorization(0);
    ping(&mut legacy(&f, &d, 0).await).await;
    f.induce_malformed_authorization();
    private_ledger(&f);
    refuse(&d, 3, ProofKind::Traffic).await;
    std::fs::remove_file(f.root.join("link/authorized_clients.json")).unwrap();
    refuse(&d, 2, ProofKind::Traffic).await;
    f.warm_authorization_to_present();
    private_ledger(&f);
    ping(&mut legacy(&f, &d, 0).await).await;
    let mut peer = accepted(open(&d).await, &f, Carrier::ViaSpl).await;
    let config = active_config(&d);
    let service = config.dual.proofs.as_ref().unwrap();
    let removed = service
        .files
        .with_lock(false, |store| {
            publication::revoke(store, spl_core::ca::sha256(f.client_der(0)), now())
        })
        .unwrap()
        .unwrap();
    timeout(LIMIT, config.dual.live.retire(&removed).wait())
        .await
        .unwrap();
    closed(&mut peer).await;
    assert!(f.remove_authorization(0).authorized_removed);
    for kind in [ProofKind::Traffic, ProofKind::Move] {
        refuse(&d, 1, kind).await;
    }
    d.shutdown_and_wait().await;
}

#[tokio::test]
async fn invalid_proof_skips_the_ledger_and_restore_holds_both_protocols() {
    use solstone_core_journal_io::whole_journal_restore::{
        hold_target_for_restore, release_target_for_restore,
    };
    let f = Fixture::established(1);
    let d = identity_door(&f);
    let _account = install(&f, &d, Seed::Migration);
    assert!(d.ensure_started().await);
    let config = active_config(&d);
    let service = config.dual.proofs.as_ref().unwrap();
    let held =
        solstone_core_journal_io::hold_lock(&config.authorized_clients_path, Default::default())
            .unwrap();
    for (id, bad) in [(ID, true), ([0; 16], false)] {
        let mut peer = open(&d).await;
        let pending = submit(&mut peer, id, ProofKind::Traffic, bad).await;
        timeout(Duration::from_secs(2), verdict(&mut peer, pending, 2))
            .await
            .unwrap();
    }
    assert!(
        timeout(Duration::from_millis(30), service.locking.notified())
            .await
            .is_err()
    );
    drop(held);
    hold_target_for_restore(&f.root);
    refuse(&d, 3, ProofKind::Traffic).await;
    closed(&mut legacy(&f, &d, 0).await).await;
    release_target_for_restore(&f.root);
    let (peer, _, _) = controlled(&d, true, device(&[SPL])).await;
    let mut direct = accepted(peer, &f, Carrier::Direct).await;
    let mut moving = move_leg(open(&d).await).await;
    let ping_frame = spl_core::frame::Frame::control_ping([5; 8])
        .encode()
        .unwrap();
    moving.write_all(&ping_frame).await.unwrap();
    moving.flush().await.unwrap();
    closed(&mut moving).await;
    ping(&mut direct).await;
    d.shutdown_and_wait().await;
    closed(&mut direct).await;
}

#[tokio::test]
async fn blocked_verdict_and_lost_registration_do_not_relax_the_floor() {
    let f = Fixture::established(1);
    let d = identity_door(&f);
    let _account = install(&f, &d, Seed::Migration);
    assert!(d.ensure_started().await);
    let config = active_config(&d);
    let service = config.dual.proofs.as_ref().unwrap();
    let mut old = legacy(&f, &d, 0).await;
    ping(&mut old).await;
    service.lose_registration.store(true, Ordering::Release);
    refuse(&d, 3, ProofKind::Traffic).await;
    closed(&mut old).await;
    closed(&mut legacy(&f, &d, 0).await).await;
    refuse(&d, 3, ProofKind::Traffic).await;
    let cid = spl_core::ca::sha256(f.client_der(0));
    service
        .files
        .with_lock(false, |store| {
            publication::inspect(store, now(), |home, _| {
                assert!(!home.permits_legacy(cid));
                Ok(())
            })
        })
        .unwrap()
        .unwrap();
    let (mut blocked, park, waiting) = controlled(&d, true, device(&[SPL])).await;
    park.store(true, Ordering::Release);
    let _pending = submit(&mut blocked, ID, ProofKind::Traffic, false).await;
    timeout(LIMIT, waiting.notified()).await.unwrap();
    let mut retry = accepted(open(&d).await, &f, Carrier::ViaSpl).await;
    assert!(d.rebind().await);
    closed(&mut blocked).await;
    closed(&mut legacy(&f, &d, 0).await).await;
    ping(&mut retry).await;
    d.shutdown_and_wait().await;
}

#[tokio::test]
async fn superseded_view_or_copied_home_cannot_admit() {
    let f = Fixture::established(1);
    let d = identity_door(&f);
    let _account = install(&f, &d, Seed::Migration);
    let service = d.loopback_carriers.proofs().unwrap();
    let copy = Fixture::established(1);
    for file in [
        "link/state.json",
        "link/ca/cert.pem",
        "link/ca/private.pem",
        "link/authorized_clients.json",
    ] {
        std::fs::copy(f.root.join(file), copy.root.join(file)).unwrap();
    }
    let other = identity_door(&copy);
    other.loopback_carriers.attach(service.clone());
    assert!(!other.ensure_started().await);
    assert!(other.bound_addr().is_none());
    assert!(d.ensure_started().await);
    let _current = service
        .files
        .with_lock(false, |store| publication::start_view(store, now()))
        .unwrap()
        .unwrap();
    refuse(&d, 3, ProofKind::Traffic).await;
    closed(&mut legacy(&f, &d, 0).await).await;
    d.shutdown_and_wait().await;
    other.shutdown_and_wait().await;
}

#[tokio::test]
async fn recovery_waits_for_the_admission_worker_and_refuses_stale_service() {
    for direct in [true, false] {
        let f = Fixture::established(1);
        let d = identity_door(&f);
        let _account = install(&f, &d, Seed::Migration);
        assert!(d.ensure_started().await);
        let config = active_config(&d);
        let service = config.dual.proofs.as_ref().unwrap();
        let held = solstone_core_journal_io::hold_lock(
            &config.authorized_clients_path,
            Default::default(),
        )
        .unwrap();
        let (mut peer, _, _) = controlled(&d, direct, device(&[SPL])).await;
        let _pending = submit(&mut peer, ID, ProofKind::Traffic, false).await;
        timeout(LIMIT, service.locking.notified()).await.unwrap();
        let mut pause = std::pin::pin!(d.pause_for_recovery(&f.root));
        assert!(
            timeout(Duration::from_millis(100), pause.as_mut())
                .await
                .is_err()
        );
        assert!(service.stopped.load(Ordering::Acquire));
        drop(held);
        timeout(LIMIT, pause).await.unwrap().unwrap();
        closed(&mut peer).await;
        assert!(d.resume_after_recovery(&f.root).await.is_err());
        let cid = spl_core::ca::sha256(f.client_der(0));
        service
            .files
            .with_lock(false, |store| {
                publication::inspect(store, now(), |home, _| {
                    assert!(home.permits_legacy(cid));
                    Ok(())
                })
            })
            .unwrap()
            .unwrap();
        d.shutdown_and_wait().await;
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn lost_waiter_cannot_release_ok_while_a_legacy_handler_is_running() {
    use solstone_core_sol_link::generations::carriers::Work;
    use spl_core::frame::{FLAG_DATA, FLAG_OPEN, Frame};
    let f = Fixture::established(2);
    let (entered, mut started) = tokio::sync::mpsc::channel(1);
    let (resume, rx) = std::sync::mpsc::channel();
    let held = Arc::new(Mutex::new(rx));
    let ended = Arc::new(AtomicBool::new(false));
    let finished = ended.clone();
    // Simulate the in-progress poll of an issuance handler. A real writer
    // also rechecks inside its own transaction before publishing a leaf.
    let extra = Router::new().route(
        "/held",
        axum::routing::post(move |Extension(work): Extension<Work>| async move {
            entered.try_send(work.clone()).unwrap();
            held.lock().unwrap().recv_timeout(LIMIT).unwrap();
            assert!(!work.live());
            finished.store(true, Ordering::Release);
            StatusCode::SERVICE_UNAVAILABLE
        }),
    );
    let d = routes(&f, extra);
    let _account = install(&f, &d, Seed::Migration);
    assert!(d.ensure_started().await);
    let mut old = legacy(&f, &d, 0).await;
    handshake_recorded(&d).await;
    let mut control = legacy(&f, &d, 1).await;
    handshake_recorded(&d).await;
    ping(&mut old).await;
    ping(&mut control).await;
    let (mut first, _, _) = controlled(&d, true, device(&[SPL])).await;
    let service = d.loopback_carriers.proofs().unwrap();
    old.write_all(
        &Frame::new(
            1,
            FLAG_OPEN | FLAG_DATA,
            b"POST /held HTTP/1.1\r\nHost: fixture\r\nContent-Length: 0\r\n\r\n".to_vec(),
        )
        .encode()
        .unwrap(),
    )
    .await
    .unwrap();
    old.flush().await.unwrap();
    let work = timeout(LIMIT, started.recv()).await.unwrap().unwrap();
    assert!(work.live());
    let _lost = submit(&mut first, ID, ProofKind::Traffic, false).await;
    timeout(LIMIT, service.registered.notified()).await.unwrap();
    assert!(!work.live());
    assert!(timeout(LIMIT, d.rebind()).await.unwrap());
    closed(&mut first).await;
    let mut retry = open(&d).await;
    let pending = submit(&mut retry, ID, ProofKind::Traffic, false).await;
    timeout(LIMIT, service.registered.notified()).await.unwrap();
    ping(&mut control).await;
    assert!(
        timeout(Duration::from_millis(100), retry.read_u8())
            .await
            .is_err()
    );
    assert!(!ended.load(Ordering::Acquire));
    resume.send(()).unwrap();
    verdict(&mut retry, pending, 0).await;
    assert!(ended.load(Ordering::Acquire));
    closed(&mut old).await;
    ping(&mut retry).await;
    d.shutdown_and_wait().await;
}

#[tokio::test]
async fn timeout_or_direct_rebind_while_waiting_for_ledger_cannot_promote() {
    for rebind in [true, false] {
        let f = Fixture::established(1);
        let d = identity_door(&f);
        let _account = install(&f, &d, Seed::Migration);
        assert!(d.ensure_started().await);
        let config = active_config(&d);
        let service = config.dual.proofs.as_ref().unwrap();
        let held = solstone_core_journal_io::hold_lock(
            &config.authorized_clients_path,
            Default::default(),
        )
        .unwrap();
        let budget = if rebind {
            LIMIT
        } else {
            Duration::from_secs(1)
        };
        let (mut peer, _, _) = controlled_until(&d, true, device(&[SPL]), budget).await;
        let _pending = submit(&mut peer, ID, ProofKind::Traffic, false).await;
        timeout(LIMIT, service.locking.notified()).await.unwrap();
        if rebind {
            let mut change = std::pin::pin!(d.rebind());
            assert!(
                timeout(Duration::from_millis(100), change.as_mut())
                    .await
                    .is_err()
            );
            drop(held);
            assert!(timeout(LIMIT, change).await.unwrap());
        } else {
            tokio::time::sleep(budget).await;
            drop(held);
        }
        closed(&mut peer).await;
        assert!(!service.stopped.load(Ordering::Acquire));
        ping(&mut legacy(&f, &d, 0).await).await;
        d.shutdown_and_wait().await;
    }
}

#[tokio::test]
async fn concurrent_admission_holds_legacy_registration_under_the_promotion_guard() {
    let f = Fixture::established(2);
    let d = identity_door(&f);
    let _account = install(&f, &d, Seed::Migration);
    assert!(d.ensure_started().await);
    let config = active_config(&d);
    let service = config.dual.proofs.as_ref().unwrap();
    let mut control = legacy(&f, &d, 1).await;
    ping(&mut control).await;
    timeout(LIMIT, service.locking.notified()).await.unwrap();
    let (signal, entered) = tokio::sync::oneshot::channel();
    let (release, held) = std::sync::mpsc::channel();
    *service.hold_legacy.lock().unwrap() = Some((signal, held));
    let mut peer = open(&d).await;
    let mut old = legacy(&f, &d, 0).await;
    timeout(LIMIT, entered).await.unwrap().unwrap();
    // The legacy check has passed but the lease does not yet exist.
    // Screening cannot use a view in the middle of recovery.
    let pending = submit(&mut peer, ID, ProofKind::Traffic, false).await;
    verdict(&mut peer, pending, 3).await;
    release.send(()).unwrap();
    ping(&mut old).await;
    let mut retry = accepted(open(&d).await, &f, Carrier::ViaSpl).await;
    closed(&mut old).await;
    ping(&mut retry).await;
    ping(&mut control).await;
    d.shutdown_and_wait().await;
}

async fn post_rekey(mut peer: Client, raw: Vec<u8>, status: u16) -> serde_json::Value {
    let mut responses = timeout(
        LIMIT,
        support::multiplexed_requests(
            &mut peer,
            vec![("/app/network/api/clients/self/rekey", raw)],
        ),
    )
    .await
    .unwrap();
    let response = responses.pop().unwrap();
    assert_eq!(response.status, status);
    serde_json::from_slice(&response.body).unwrap()
}

#[tokio::test]
async fn attached_rekey_returns_one_usable_child_and_refuses_a_stale_view() {
    use rcgen::{CertificateParams, KeyPair, PKCS_ECDSA_P256_SHA256};
    use rustls::pki_types::{PrivatePkcs8KeyDer, pem::PemObject};
    let f = Fixture::established(1);
    let router = crate::authorization_gate::authorized_router(
        f.root.clone(),
        watch::channel(DeviceDoorAuthorization::from(
            AuthorizedClientsRead::Missing,
        ))
        .1,
    )
    .into_inner();
    let d = door_with_router(&f, LIMIT, router);
    let _account = install(&f, &d, Seed::Migration);
    assert!(d.ensure_started().await);
    let new_key = KeyPair::generate_for(&PKCS_ECDSA_P256_SHA256).unwrap();
    let csr = CertificateParams::default()
        .serialize_request(&new_key)
        .unwrap()
        .pem()
        .unwrap();
    let request = |op: &str| {
        serde_json::to_vec(&json!({
            "protocol_version":1, "operation_id":op, "csr":csr,
            "device_label":"Phone","client_label":"Phone","platform":"ios"
        }))
        .unwrap()
    };
    let raw = request("123e4567-e89b-42d3-a456-426614174050");
    let (direct, _, _) = controlled(&d, true, f.client_config(0)).await;
    let first = post_rekey(direct, raw.clone(), 201).await;
    let retry = post_rekey(legacy(&f, &d, 0).await, raw.clone(), 200).await;
    assert_eq!(retry, first);
    let cert = CertificateDer::from_pem_slice(
        first["pairing"]["client_cert"].as_str().unwrap().as_bytes(),
    )
    .unwrap();
    let child = spl_core::ca::sha256(&cert);
    let cfg = spl_transport::tls::mtls_config(
        &spl_core::ca::sha256(f.ca_der())[..16],
        vec![cert],
        PrivatePkcs8KeyDer::from(new_key.serialize_der()).into(),
    )
    .unwrap();
    let mut adopted = tls(TcpStream::connect(local(&d)).await.unwrap(), cfg).await;
    ping(&mut adopted).await;
    let service = d.loopback_carriers.proofs().unwrap();
    let issuer = spl_core::ca::sha256(f.client_der(0));
    let mut stale = legacy(&f, &d, 0).await;
    ping(&mut stale).await;
    let _other = service
        .files
        .with_lock(false, |s| publication::start_view(s, now()))
        .unwrap()
        .unwrap();
    let fresh = "123e4567-e89b-42d3-a456-426614174051";
    let error = post_rekey(stale, request(fresh), 503).await;
    assert!(error.get("pairing").is_none());
    assert!(
        !f.root
            .join("link/device-migrations/operations")
            .join(format!("{fresh}.json"))
            .exists()
    );
    d.shutdown_and_wait().await;
    // Reopen the store and observe the exact edge by its removal effect.
    let removed = service
        .files
        .with_lock(false, |s| publication::revoke(s, issuer, now()))
        .unwrap()
        .unwrap();
    assert_eq!(removed.certificates, [issuer, child].into());
}

async fn choose_device(peer: &mut Client, cid: &str) {
    use spl_core::frame::{FLAG_CLOSE, FLAG_DATA, FLAG_OPEN, Frame};
    let bytes = json!({"protocol_version":1,"operation_id":"123e4567-e89b-42d3-a456-426614174090",
        "choice":"replace_device","replaces_cid":cid})
    .to_string();
    let request = format!(
        "PUT /app/network/api/clients/self/migration HTTP/1.1\r\nHost: spl.local\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{bytes}",
        bytes.len()
    );
    for frame in [
        Frame::new(1, FLAG_OPEN | FLAG_DATA, request.into_bytes()),
        Frame::new(1, FLAG_CLOSE, vec![]),
    ] {
        peer.write_all(&frame.encode().unwrap()).await.unwrap();
    }
    peer.flush().await.unwrap();
}
async fn choice_response(peer: &mut Client, status: u16) -> serde_json::Value {
    serde_json::from_slice(&binary_response(peer, status).await).unwrap()
}
async fn binary_response(peer: &mut Client, status: u16) -> Vec<u8> {
    let mut response = spl_core::mux::ResponseAssembler::new(1);
    let mut bytes = [0; 8192];
    timeout(LIMIT, async {
        while !response.is_closed() {
            let n = peer.read(&mut bytes).await.unwrap();
            assert!(n > 0);
            response.feed(&bytes[..n]).unwrap();
        }
    })
    .await
    .unwrap();
    let result = response.into_response().unwrap();
    assert_eq!(result.status, status);
    result.body
}

#[tokio::test(flavor = "multi_thread", worker_threads = 5)]
async fn both_matching_replacements_wait_for_running_target_then_return_one_decision() {
    held_replacement(false, false).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 5)]
async fn timed_out_replacement_rejoins_the_committed_retirement() {
    held_replacement(true, false).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 5)]
async fn both_removals_join_held_target_after_ledger_deletion() {
    held_replacement(false, true).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 5)]
async fn timed_out_removals_keep_the_original_retirement() {
    held_replacement(true, true).await;
}

async fn held_replacement(expire: bool, remove: bool) {
    use spl_core::frame::{FLAG_DATA, FLAG_OPEN, Frame};
    let f = Fixture::established(3);
    let (start, entered) = tokio::sync::oneshot::channel();
    let start = Arc::new(Mutex::new(Some(start)));
    let (release, held) = std::sync::mpsc::channel();
    let held = Arc::new(Mutex::new(held));
    let router = crate::router(f.root.clone()).route(
        "/held",
        axum::routing::get(move || async move {
            start.lock().unwrap().take().unwrap().send(()).unwrap();
            held.lock().unwrap().recv_timeout(LIMIT).unwrap();
            StatusCode::OK
        }),
    );
    let router = crate::authorization_gate::authorized_router_with_router(
        router,
        f.root.clone(),
        watch::channel(DeviceDoorAuthorization::from(
            AuthorizedClientsRead::Missing,
        ))
        .1,
    )
    .into_inner();
    let d = door_with_router(&f, LIMIT, router);
    let _account = install_with_limit(
        &f,
        &d,
        Seed::Migration,
        if expire {
            Duration::from_millis(450)
        } else {
            LIMIT
        },
    );
    assert!(d.ensure_started().await);
    let service = d.loopback_carriers.proofs().unwrap();
    let target = format!("sha256:{}", spl_core::ca::sha256_hex(f.client_der(0)));
    let mut old = legacy(&f, &d, 0).await;
    handshake_recorded(&d).await;
    let mut control = legacy(&f, &d, 2).await;
    handshake_recorded(&d).await;
    let (mut first, _, _) = controlled(&d, true, f.client_config(1)).await;
    handshake_recorded(&d).await;
    let mut second = legacy(&f, &d, 1).await;
    handshake_recorded(&d).await;
    for leg in [&mut first, &mut second, &mut old, &mut control] {
        ping(leg).await;
    }
    old.write_all(
        &Frame::new(
            1,
            FLAG_OPEN | FLAG_DATA,
            b"GET /held HTTP/1.1\r\nHost: spl.local\r\n\r\n".to_vec(),
        )
        .encode()
        .unwrap(),
    )
    .await
    .unwrap();
    old.flush().await.unwrap();
    timeout(LIMIT, entered).await.unwrap().unwrap();
    let history = _account
        .path()
        .join(f.instance_id.replace('-', ""))
        .join("history");
    let retired_at = || {
        let data: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&history).unwrap()).unwrap();
        data[1]["Committed"]["rows"][0][1]["phase"]["Retired"][1]
            .as_u64()
            .unwrap()
    };
    let mut original = None;
    for leg in [&mut first, &mut second] {
        if remove {
            delete_device(leg, &target).await;
        } else {
            choose_device(leg, &target).await;
        }
        timeout(LIMIT, service.draining.notified()).await.unwrap();
        if let Some(when) = original {
            assert_eq!(retired_at(), when);
        } else {
            let when = retired_at();
            original = Some(when);
            service
                .files
                .with_lock(false, |s| {
                    publication::inspect(s, when + 3600, |_, _| Ok(()))
                })
                .unwrap()
                .unwrap();
        }
        assert!(
            timeout(Duration::from_millis(70), leg.read_u8())
                .await
                .is_err()
        );
    }
    ping(&mut control).await;
    if expire {
        for leg in [&mut first, &mut second] {
            assert_eq!(
                choice_response(leg, 503).await["reason_code"],
                "migration_state_unavailable"
            );
        }
    }
    release.send(()).unwrap();
    if expire {
        closed(&mut old).await;
        first = legacy(&f, &d, 1).await;
        second = legacy(&f, &d, 1).await;
        if remove {
            delete_device(&mut first, &target).await;
            delete_device(&mut second, &target).await;
            for leg in [&mut first, &mut second] {
                assert_eq!(
                    choice_response(leg, 404).await["reason_code"],
                    "paired_device_not_found"
                );
            }
            assert_eq!(Some(retired_at()), original);
            assert!(AuthorizationLedger::new(&f.root).get(&target).is_none());
            d.shutdown_and_wait().await;
            return;
        }
        choose_device(&mut first, &target).await;
        choose_device(&mut second, &target).await;
    }
    let response = choice_response(&mut first, 200).await;
    if remove {
        assert_eq!(response["unpaired"], target);
        assert_eq!(
            choice_response(&mut second, 404).await["reason_code"],
            "paired_device_not_found"
        );
    } else {
        assert_eq!(response["replaced_cid"], target);
        assert_eq!(choice_response(&mut second, 200).await, response);
    }
    if !expire {
        closed(&mut old).await;
    }
    assert_eq!(Some(retired_at()), original);
    refuse(&d, 1, ProofKind::Traffic).await;
    ping(&mut control).await;
    d.shutdown_and_wait().await;
}

#[tokio::test]
async fn generation_may_choose_but_a_legacy_chooser_cannot_retire_it() {
    let f = Fixture::established(2);
    let router = crate::authorization_gate::authorized_router(
        f.root.clone(),
        watch::channel(DeviceDoorAuthorization::from(
            AuthorizedClientsRead::Missing,
        ))
        .1,
    )
    .into_inner();
    let d = door_with_router(&f, LIMIT, router);
    let _account = install(&f, &d, Seed::Migration);
    assert!(d.ensure_started().await);
    let mut keyed = open(&d).await;
    let pending = submit(&mut keyed, ID, ProofKind::Traffic, false).await;
    verdict(&mut keyed, pending, 0).await;
    let mut older = legacy(&f, &d, 1).await;
    let target = |i| format!("sha256:{}", spl_core::ca::sha256_hex(f.client_der(i)));
    choose_device(&mut older, &target(0)).await;
    assert_eq!(
        choice_response(&mut older, 403).await["reason_code"],
        "migration_forbidden"
    );
    assert!(!f.root.join("link/device-migrations/decisions").exists());
    choose_device(&mut keyed, &target(1)).await;
    assert_eq!(
        choice_response(&mut keyed, 200).await["replaced_cid"],
        target(1)
    );
    closed(&mut older).await;
    d.shutdown_and_wait().await;
}

async fn delete_device(peer: &mut Client, cid: &str) {
    use spl_core::frame::{FLAG_CLOSE, FLAG_DATA, FLAG_OPEN, Frame};
    let wire = format!(
        "DELETE /app/network/api/clients/{cid} HTTP/1.1\r\nHost: spl.local\r\nContent-Length: 0\r\n\r\n"
    );
    for frame in [
        Frame::new(1, FLAG_OPEN | FLAG_DATA, wire.into_bytes()),
        Frame::new(1, FLAG_CLOSE, vec![]),
    ] {
        peer.write_all(&frame.encode().unwrap()).await.unwrap();
    }
    peer.flush().await.unwrap();
}

fn target(f: &Fixture, i: usize) -> String {
    format!("sha256:{}", spl_core::ca::sha256_hex(f.client_der(i)))
}

fn removal_door(f: &Fixture) -> Arc<DoorLifecycle> {
    let router = crate::authorization_gate::authorized_router_with_router(
        crate::router(f.root.clone()),
        f.root.clone(),
        watch::channel(DeviceDoorAuthorization::from(
            AuthorizedClientsRead::Missing,
        ))
        .1,
    )
    .into_inner();
    door_with_router(f, LIMIT, router)
}

#[tokio::test]
async fn explicit_self_delete_stands_when_the_requesting_leg_closes() {
    for keyed in [false, true] {
        let f = Fixture::established(2);
        let d = removal_door(&f);
        let _account = install(&f, &d, Seed::Migration);
        assert!(d.ensure_started().await);
        let mut peer = if keyed {
            let mut peer = open(&d).await;
            let pending = submit(&mut peer, ID, ProofKind::Traffic, false).await;
            verdict(&mut peer, pending, 0).await;
            peer
        } else {
            legacy(&f, &d, 0).await
        };
        ping(&mut peer).await;
        let mut other = legacy(&f, &d, 1).await;
        ping(&mut other).await;
        let cid = target(&f, 0);
        if keyed {
            delete_device(&mut other, &cid).await;
            assert_eq!(
                choice_response(&mut other, 403).await["reason_code"],
                "migration_forbidden"
            );
        }
        let path = f.root.join("config/push-registry.json");
        let row = |i| {
            json!({
                "platform":"ios","cid":target(&f,i),"device_token":format!("{i:016}"),
                "bundle_id":"org.example.app","environment":"development",
                "push_key":"KioqKioqKioqKioqKioqKioqKioqKioqKioqKioqKio",
                "registered_at":"2026-08-13T00:00:00Z"
            })
        };
        std::fs::write(
            &path,
            json!({"version":2,"devices":[row(0),row(1)]}).to_string(),
        )
        .unwrap();
        let service = d.loopback_carriers.proofs().unwrap();
        delete_device(&mut peer, &cid).await;
        closed(&mut peer).await;
        timeout(LIMIT, service.draining.notified()).await.unwrap();
        let data: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(data["devices"].as_array().unwrap().len(), 1);
        assert_eq!(data["devices"][0]["cid"], target(&f, 1));
        assert!(AuthorizationLedger::new(&f.root).get(&cid).is_none());
        refuse(&d, 1, ProofKind::Traffic).await;
        ping(&mut other).await;
        d.shutdown_and_wait().await;
    }
}

async fn owner_remove(
    f: &Fixture,
    d: &Arc<DoorLifecycle>,
    path: &str,
    body: &str,
    method: &str,
) -> u16 {
    use tower::ServiceExt;
    let app = crate::router(f.root.clone()).layer(Extension(RemovalContext::owner(d)));
    let req = axum::http::Request::builder()
        .method(method)
        .uri(path)
        .extension(AccessBasis::Localhost)
        .body(axum::body::Body::from(body.to_owned()))
        .unwrap();
    timeout(LIMIT, app.oneshot(req))
        .await
        .unwrap()
        .unwrap()
        .status()
        .as_u16()
}

#[tokio::test]
async fn corrupt_push_state_withholds_success_and_retry_finishes_with_no_row() {
    let f = Fixture::established(2);
    let d = removal_door(&f);
    let _account = install(&f, &d, Seed::Migration);
    assert!(d.ensure_started().await);
    let mut peer = legacy(&f, &d, 0).await;
    ping(&mut peer).await;
    let path = f.root.join("config/push-registry.json");
    std::fs::write(&path, b"{").unwrap();
    let cid = target(&f, 0);
    let request = json!({"fingerprint":cid}).to_string();
    assert_eq!(
        owner_remove(&f, &d, "/app/link/unpair", &request, "POST").await,
        503
    );
    closed(&mut peer).await;
    refuse(&d, 1, ProofKind::Traffic).await;
    assert!(AuthorizationLedger::new(&f.root).get(&cid).is_none());
    let row = |i| {
        json!({
            "platform":"ios","cid":target(&f,i),"device_token":format!("{i:016}"),
            "bundle_id":"org.example.app","environment":"development",
            "push_key":"KioqKioqKioqKioqKioqKioqKioqKioqKioqKioqKio",
            "registered_at":"2026-08-13T00:00:00Z"
        })
    };
    std::fs::write(
        &path,
        json!({"version":2,"devices":[row(0),row(1)]}).to_string(),
    )
    .unwrap();
    assert_eq!(
        owner_remove(&f, &d, "/app/network/unpair", &request, "POST").await,
        400
    );
    let data: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    assert_eq!(data["devices"].as_array().unwrap().len(), 1);
    assert_eq!(data["devices"][0]["cid"], target(&f, 1));
    d.shutdown_and_wait().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 5)]
async fn detached_photo_status_cannot_repopulate_removed_rows() {
    for recover in [false, true] {
        held_photo_status(recover).await;
    }
}
async fn held_photo_status(recover: bool) {
    use spl_core::frame::{FLAG_CLOSE, FLAG_DATA, FLAG_OPEN, Frame};
    let f = Fixture::established(2);
    let (started, wait) = tokio::sync::oneshot::channel();
    let (release, hold) = std::sync::mpsc::channel();
    let pause = crate::photos_library::StatusPause(Arc::new(Mutex::new(Some((started, hold)))));
    let app = crate::authorization_gate::authorized_router(
        f.root.clone(),
        watch::channel(DeviceDoorAuthorization::from(
            AuthorizedClientsRead::Missing,
        ))
        .1,
    )
    .into_inner()
    .layer(Extension(pause));
    let d = door_with_router(&f, LIMIT, app);
    let _host = desktop::managed_host(&f, &d);
    assert!(d.ensure_started().await);
    let mut phone = legacy(&f, &d, 0).await;
    let mut remover = legacy(&f, &d, 1).await;
    ping(&mut remover).await;
    let body =
        json!({"device_kind":"iphone","device_name":"New","access_state":"authorized"}).to_string();
    let request = format!(
        "POST /app/devices/photos-library/status HTTP/1.1\r\nHost: spl.local\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    );
    for frame in [
        Frame::new(1, FLAG_OPEN | FLAG_DATA, request.into_bytes()),
        Frame::new(1, FLAG_CLOSE, vec![]),
    ] {
        phone.write_all(&frame.encode().unwrap()).await.unwrap();
    }
    phone.flush().await.unwrap();
    timeout(LIMIT, wait).await.unwrap().unwrap();
    let id = target(&f, 0);
    if recover {
        assert!(
            timeout(Duration::from_millis(70), d.pause_for_recovery(&f.root))
                .await
                .is_err()
        );
        closed(&mut phone).await;
        assert!(
            timeout(Duration::from_millis(70), d.pause_for_recovery(&f.root))
                .await
                .is_err()
        );
        release.send(()).unwrap();
        d.pause_for_recovery(&f.root).await.unwrap();
        d.resume_after_recovery(&f.root).await.unwrap();
        remover = legacy(&f, &d, 1).await;
        delete_device(&mut remover, &id).await;
    } else {
        delete_device(&mut remover, &id).await;
        closed(&mut phone).await;
        assert!(
            timeout(Duration::from_millis(70), remover.read_u8())
                .await
                .is_err()
        );
        release.send(()).unwrap();
    }
    assert_eq!(choice_response(&mut remover, 200).await["unpaired"], id);
    for name in [
        "config/photos/capable_devices.json",
        "config/photos-library/devices.json",
    ] {
        let saved: serde_json::Value =
            serde_json::from_slice(&std::fs::read(f.root.join(name)).unwrap()).unwrap();
        assert!(!saved["devices"].as_object().unwrap().contains_key(&id));
    }
    d.shutdown_and_wait().await;
}

#[tokio::test]
async fn refusal_and_repair_after_a_failed_notice_clear() {
    use tower::ServiceExt;
    let f = Fixture::established(2);
    let d = removal_door(&f);
    let _account = install(&f, &d, Seed::Migration);
    assert!(d.ensure_started().await);
    let id = target(&f, 0);
    let path = format!("/app/link/api/clients/{id}");
    let bare = crate::router(f.root.clone())
        .oneshot(
            axum::http::Request::delete(&path)
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(bare.status(), 503);
    assert!(AuthorizationLedger::new(&f.root).get(&id).is_some());
    std::fs::create_dir_all(f.root.join("health")).unwrap();
    let file = f.root.join("health/owner-notices.json");
    std::fs::write(&file, b"{").unwrap();
    assert_eq!(owner_remove(&f, &d, &path, "", "DELETE").await, 503);
    assert_eq!(std::fs::read(&file).unwrap(), b"{");
    assert!(d.rebind().await);
    let key = solstone_core_ingest::ingest_rejected_notice_key(&id);
    let saved = json!({"version":1,"active":{(key.clone()):{"since":"t"},"other":{"since":"t"}}});
    std::fs::write(&file, saved.to_string()).unwrap();
    assert_eq!(owner_remove(&f, &d, &path, "", "DELETE").await, 404);
    let after: serde_json::Value = serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap();
    assert_eq!(after["active"], json!({"other":{"since":"t"}}));
    d.shutdown_and_wait().await;
}

#[tokio::test]
async fn stale_cid_follows_replacement_but_label_and_forget_require_current_rows() {
    for unpair in [false, true] {
        let f = Fixture::established(3);
        let d = removal_door(&f);
        let _account = install(&f, &d, Seed::Migration);
        assert!(d.ensure_started().await);
        let id = target(&f, 0);
        let mut chooser = legacy(&f, &d, 1).await;
        choose_device(&mut chooser, &id).await;
        choice_response(&mut chooser, 200).await;
        let stale = format!("/app/network/api/devices/{id}/forget");
        assert_eq!(owner_remove(&f, &d, &stale, "", "POST").await, 404);
        assert_eq!(
            owner_remove(
                &f,
                &d,
                "/app/link/unpair",
                r#"{"device_label":"device 1"}"#,
                "POST"
            )
            .await,
            400
        );
        assert!(
            AuthorizationLedger::new(&f.root)
                .get(&target(&f, 1))
                .is_some()
        );
        let code = if unpair {
            owner_remove(
                &f,
                &d,
                "/app/network/unpair",
                &json!({"fingerprint":id}).to_string(),
                "POST",
            )
            .await
        } else {
            owner_remove(&f, &d, &format!("/app/link/api/clients/{id}"), "", "DELETE").await
        };
        assert_eq!(code, 200);
        closed(&mut chooser).await;
        assert!(
            AuthorizationLedger::new(&f.root)
                .get(&target(&f, 1))
                .is_none()
        );
        assert!(
            AuthorizationLedger::new(&f.root)
                .get(&target(&f, 2))
                .is_some()
        );
        d.shutdown_and_wait().await;
    }
}

#[tokio::test]
async fn embedded_owner_preserves_forget_checks_and_revokes_by_label_after_rebind() {
    use axum::{body::Body, http::Request};
    let f = Fixture::established(3);
    let handle = crate::bind_embedded_device_door(
        f.root.clone(),
        std::net::SocketAddrV4::new(std::net::Ipv4Addr::LOCALHOST, 0),
        None,
    )
    .await
    .unwrap();
    let d = &handle.door;
    let _account = install(&f, d, Seed::Migration);
    assert!(d.rebind().await);
    let cid = target(&f, 0);
    let forget = |host: &str| {
        Request::post(format!("/app/network/api/devices/{cid}/forget"))
            .extension(crate::HostLabelOverride(host.to_owned()))
            .body(Body::empty())
            .unwrap()
    };
    assert_eq!(handle.request_owner(forget("device 0")).await.status(), 409);
    std::fs::write(f.root.join("link/devices.json"),serde_json::json!({(cid.clone()):{"last_seen_at":"2026-09-06T15:17:10Z","last_accepted_ingest_at":"2026-09-06T15:16:00Z"}}).to_string()).unwrap();
    assert_eq!(handle.request_owner(forget("other")).await.status(), 409);

    let unpair = |name: &str| {
        Request::post("/app/network/unpair")
            .header("content-type", "application/json")
            .body(Body::from(
                serde_json::json!({"device_label":name}).to_string(),
            ))
            .unwrap()
    };
    let mut ledger = AuthorizationLedger::new(&f.root);
    ledger
        .update_label(&target(&f, 1), "device 0")
        .unwrap()
        .unwrap();
    ledger
        .update_label(&target(&f, 2), "device 0 (2)")
        .unwrap()
        .unwrap();
    assert_eq!(
        handle.request_owner(unpair("device 0 (2)")).await.status(),
        400
    );
    for i in 0..3 {
        assert!(ledger.get(&target(&f, i)).is_some());
    }
    assert_eq!(handle.request_owner(unpair("device 0")).await.status(), 200);
    assert!(ledger.get(&cid).is_none());
    for i in 1..3 {
        assert!(ledger.get(&target(&f, i)).is_some());
    }
    refuse(d, 1, ProofKind::Traffic).await;
    assert_eq!(handle.request_owner(forget("other")).await.status(), 404);
    handle.shutdown_and_wait().await;
}

#[cfg(feature = "host")]
#[tokio::test]
async fn desktop_owner_revokes_on_the_rebound_door() {
    let f = Fixture::established(2);
    let handle = crate::serve(crate::ConveyServeOptions {
        journal_root: f.root.clone(),
        loopback_port: 0,
        door_port: 0,
        handshake_timeout: LIMIT,
        stream_stall_timeout: LIMIT,
        router: crate::router(f.root.clone()),
        carrier_loop_iterations: Default::default(),
        handshake_authorization_read_ticks: Default::default(),
    })
    .await
    .unwrap();
    let d = &handle.door;
    let _account = install(&f, d, Seed::Migration);
    assert!(d.rebind().await);
    let mut stream = TcpStream::connect(handle.loopback_ipv4_addr())
        .await
        .unwrap();
    let body = serde_json::json!({"fingerprint":target(&f,0)}).to_string();
    let request = format!(
        "POST /app/network/unpair HTTP/1.1\r\nhost: localhost\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
        body.len()
    );
    stream.write_all(request.as_bytes()).await.unwrap();
    let mut response = Vec::new();
    timeout(LIMIT, stream.read_to_end(&mut response))
        .await
        .unwrap()
        .unwrap();
    assert!(
        response.starts_with(b"HTTP/1.1 200 "),
        "{:?}",
        String::from_utf8_lossy(&response)
    );
    let mut ledger = AuthorizationLedger::new(&f.root);
    assert!(ledger.get(&target(&f, 0)).is_none());
    assert!(ledger.get(&target(&f, 1)).is_some());
    refuse(d, 1, ProofKind::Traffic).await;
    handle.shutdown();
    d.shutdown_and_wait().await;
}

#[tokio::test]
async fn missing_or_stopped_owner_context_never_selects_the_uninstalled_writer() {
    use tower::ServiceExt;
    let f = Fixture::established(2);
    let d = removal_door(&f);
    let _account = install(&f, &d, Seed::Migration);
    assert!(d.ensure_started().await);
    let cid = target(&f, 0);
    let path = format!("/app/network/api/clients/{cid}");
    let request = || {
        axum::http::Request::delete(&path)
            .extension(AccessBasis::Localhost)
            .body(axum::body::Body::empty())
            .unwrap()
    };
    let app = crate::router(f.root.clone());
    assert_eq!(app.clone().oneshot(request()).await.unwrap().status(), 503);
    let bound = app.layer(Extension(RemovalContext::owner(&d)));
    d.shutdown_and_wait().await;
    assert_eq!(bound.oneshot(request()).await.unwrap().status(), 503);
    assert!(AuthorizationLedger::new(&f.root).get(&cid).is_some());
}

#[tokio::test]
async fn old_network_carrier_cannot_remove_after_service_attachment() {
    let f = Fixture::established(2);
    let d = removal_door(&f);
    assert!(d.ensure_started().await);
    let (mut stale, _, _) = controlled(&d, true, f.client_config(1)).await;
    ping(&mut stale).await;
    let _account = install(&f, &d, Seed::Migration);
    let before = std::fs::read(f.root.join("link/authorized_clients.json")).unwrap();
    let cid = target(&f, 0);
    delete_device(&mut stale, &cid).await;
    // Dropping a refused HomeStream queues a cancellation. The driver may
    // flush that reset before it observes carrier shutdown. Never allow
    // application data, an unrelated frame or an open carrier.
    let cancel = spl_core::frame::Frame::reset(1, spl_core::frame::RESET_CANCEL)
        .encode()
        .unwrap();
    let mut bytes = Vec::new();
    let end = timeout(
        Duration::from_secs(2),
        (&mut stale)
            .take((cancel.len() + 1) as u64)
            .read_to_end(&mut bytes),
    )
    .await
    .unwrap();
    if let Err(e) = end {
        assert!(matches!(
            e.kind(),
            std::io::ErrorKind::UnexpectedEof
                | std::io::ErrorKind::ConnectionReset
                | std::io::ErrorKind::ConnectionAborted
        ));
    }
    assert!(bytes.is_empty() || bytes == cancel);
    assert_eq!(
        std::fs::read(f.root.join("link/authorized_clients.json")).unwrap(),
        before
    );
    assert!(d.rebind().await);
    let mut peer = open(&d).await;
    let proof = submit(&mut peer, ID, ProofKind::Traffic, false).await;
    verdict(&mut peer, proof, 0).await;
    ping(&mut peer).await;
    d.shutdown_and_wait().await;
}

#[tokio::test]
async fn forget_rejects_broken_delivery_history_before_revocation() {
    let f = Fixture::established(2);
    let d = removal_door(&f);
    let account = install(&f, &d, Seed::Migration);
    let metadata = f.root.join("link/devices.json");
    std::os::unix::fs::symlink("missing", &metadata).unwrap();
    assert!(d.ensure_started().await);
    let mut peer = open(&d).await;
    let proof = submit(&mut peer, ID, ProofKind::Traffic, false).await;
    verdict(&mut peer, proof, 0).await;
    ping(&mut peer).await;
    let cid = target(&f, 0);
    let path = format!("/app/network/api/devices/{cid}/forget");
    let history = account
        .path()
        .join(f.instance_id.replace('-', ""))
        .join("history");
    let before = std::fs::read(&history).unwrap();
    // Wait for the actual background presence write attempt before forget.
    let config = active_config(&d);
    timeout(LIMIT, config.dual.buffered.handshake_recorded.notified())
        .await
        .unwrap();
    assert!(metadata.is_symlink());
    assert_eq!(owner_remove(&f, &d, &path, "", "POST").await, 503);
    assert!(AuthorizationLedger::new(&f.root).get(&cid).is_some());
    assert_eq!(std::fs::read(&history).unwrap(), before);
    assert!(metadata.is_symlink());
    ping(&mut peer).await;
    d.shutdown_and_wait().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn pre_attachment_dashboard_cannot_delete_a_surviving_scan_after_removal() {
    use spl_core::frame::{FLAG_CLOSE, FLAG_DATA, FLAG_OPEN, Frame};
    let f = Fixture::established(2);
    let (started, wait) = tokio::sync::oneshot::channel();
    let (release, hold) = std::sync::mpsc::channel();
    let (finished, done) = tokio::sync::oneshot::channel();
    let pause = crate::photos_library::BeforeTurnOff(
        crate::photos_library::StatusPause(Arc::new(Mutex::new(Some((started, hold))))),
        Arc::new(Mutex::new(Some(finished))),
    );
    let app = crate::authorization_gate::authorized_router(
        f.root.clone(),
        watch::channel(DeviceDoorAuthorization::from(
            AuthorizedClientsRead::Missing,
        ))
        .1,
    )
    .into_inner()
    .layer(Extension(pause));
    let d = door_with_router(&f, LIMIT, app);
    let survivor = target(&f, 0);
    solstone_core_photos_library::update_device_status(
        &f.root,
        &survivor,
        Some("Phone"),
        Some("iphone"),
        Some("authorized"),
        None,
        None,
        None,
    )
    .unwrap();
    let file = f.root.join("config/photos-library/devices.json");
    let before = std::fs::read(&file).unwrap();
    assert!(d.ensure_started().await);
    let (mut peer, _, _) = controlled(&d, true, f.client_config(1)).await;
    ping(&mut peer).await;
    let request=b"POST /app/sources/photos/api/turn-off HTTP/1.1\r\nHost: spl.local\r\nContent-Length: 0\r\n\r\n";
    for frame in [
        Frame::new(1, FLAG_OPEN | FLAG_DATA, request.to_vec()),
        Frame::new(1, FLAG_CLOSE, vec![]),
    ] {
        peer.write_all(&frame.encode().unwrap()).await.unwrap();
    }
    peer.flush().await.unwrap();
    timeout(LIMIT, wait).await.unwrap().unwrap();
    let _account = install(&f, &d, Seed::Migration);
    let cid = target(&f, 1);
    assert_eq!(
        owner_remove(
            &f,
            &d,
            &format!("/app/network/api/clients/{cid}"),
            "",
            "DELETE"
        )
        .await,
        200
    );
    closed(&mut peer).await;
    release.send(()).unwrap();
    assert!(timeout(LIMIT, done).await.unwrap().is_err());
    assert_eq!(std::fs::read(&file).unwrap(), before);
    d.shutdown_and_wait().await;
}

#[tokio::test]
async fn rekey_and_choice_dispatched_before_attachment_cannot_mutate_afterward() {
    use rcgen::{CertificateParams, KeyPair, PKCS_ECDSA_P256_SHA256};
    use solstone_core_sol_link::device_migration::{MigrationError, MigrationReasonCode};
    let f = Fixture::established(2);
    let (tx, mut rx) = tokio::sync::mpsc::channel(1);
    let d = routes(
        &f,
        Router::new().route(
            "/capture",
            axum::routing::get(
                move |Extension(context): Extension<linked::RekeyContext>,
                      Extension(basis): Extension<AccessBasis>| async move {
                    assert!(tx.send((context, basis)).await.is_ok());
                    StatusCode::OK
                },
            ),
        ),
    );
    assert!(d.ensure_started().await);
    let (mut peer, _, _) = controlled(&d, true, f.client_config(1)).await;
    let response = timeout(
        LIMIT,
        get_over_carrier(
            &mut peer,
            &mut Default::default(),
            &mut Default::default(),
            "/capture",
        ),
    )
    .await
    .unwrap();
    assert_eq!(response.status, 200);
    let (context, AccessBasis::LinkedDevice { cid, leaf_spki, .. }) = rx.recv().await.unwrap()
    else {
        panic!("expected linked device")
    };
    assert_eq!(cid.as_str(), target(&f, 1));
    assert!(!leaf_spki.is_empty());
    let _account = install(&f, &d, Seed::Migration);
    let ledger = f.root.join("link/authorized_clients.json");
    let before = std::fs::read(&ledger).unwrap();
    let key = KeyPair::generate_for(&PKCS_ECDSA_P256_SHA256).unwrap();
    let csr = CertificateParams::default()
        .serialize_request(&key)
        .unwrap()
        .pem()
        .unwrap();
    let rekey = json!({"protocol_version":1,"operation_id":"123e4567-e89b-42d3-a456-426614174050","csr":csr,
        "device_label":"Phone","client_label":"Phone","platform":"ios"}).to_string();
    let choice = json!({"protocol_version":1,"operation_id":"123e4567-e89b-42d3-a456-426614174090",
        "choice":"replace_device","replaces_cid":target(&f,0)})
    .to_string();
    let off = MigrationError {
        reason: MigrationReasonCode::MigrationStateUnavailable,
    };
    assert!(
        matches!(context.run(&f.root,cid.as_str(),&leaf_spki,rekey.as_bytes(),&Default::default()), Err(e) if e.reason == off.reason)
    );
    assert!(
        matches!(context.choose(&f.root,cid.as_str(),false,choice.as_bytes()).await, Err(e) if e.reason == off.reason)
    );
    ping(&mut peer).await;
    assert_eq!(std::fs::read(&ledger).unwrap(), before);
    assert!(!f.root.join("link/device-migrations").exists());
    d.shutdown_and_wait().await;
}

fn restart(
    f: &Fixture,
    d: &DoorLifecycle,
    account: &tempfile::TempDir,
) -> Result<Arc<linked::Service>, solstone_core_sol_link::device_migration::MigrationError> {
    let jid = f.instance_id.replace('-', "");
    let jid = std::array::from_fn(|i| u8::from_str_radix(&jid[2 * i..2 * i + 2], 16).unwrap());
    let files = HomeFiles::open(&f.root, account.path(), jid).unwrap();
    removal::reopen(files, &d.target_use.begin().unwrap())
}

#[tokio::test]
async fn restart_completes_explicit_cleanup_even_after_a_failed_retry() {
    let f = Fixture::established(2);
    let d = removal_door(&f);
    let host = desktop::attach(&f, &d);
    let id = target(&f, 0);
    let cid = spl_core::ca::sha256(f.client_der(0));
    let other = target(&f, 1);
    let path = f.root.join("config/push-registry.json");
    std::fs::write(&path, b"{").unwrap();
    let key = solstone_core_ingest::ingest_rejected_notice_key(&id);
    let notices = f.root.join("health/owner-notices.json");
    std::fs::create_dir_all(f.root.join("health")).unwrap();
    std::fs::write(
        &notices,
        json!({"version":1,"active":{(key):{"since":"t"},"other":{"since":"t"}}}).to_string(),
    )
    .unwrap();
    let service = d.loopback_carriers.proofs().unwrap();
    service
        .files
        .with_lock(false, |s| publication::revoke(s, cid, now()))
        .unwrap()
        .unwrap();
    let history = host
        .path("spl-lineage")
        .join(f.instance_id.replace('-', ""))
        .join("history");
    let tombstone = || {
        let data: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&history).unwrap()).unwrap();
        data[1]["Committed"]["rows"][0][1]["phase"]["Retired"][1]
            .as_u64()
            .unwrap()
    };
    let original = tombstone();
    drop(service);
    d.shutdown_and_wait().await;
    drop(d);
    let next = removal_door(&f);
    let mut ledger = AuthorizationLedger::new(&f.root);
    assert!(ledger.get(&id).is_some());
    for _ in 0..2 {
        assert!(host.boot().is_err());
        assert!(ledger.get(&id).is_none());
        assert!(next.loopback_carriers.proofs().is_none());
    }
    let row = |i| json!({"platform":"ios","cid":target(&f,i),"device_token":format!("{i:016}"),"bundle_id":"org.example.app","environment":"development","push_key":"KioqKioqKioqKioqKioqKioqKioqKioqKioqKioqKio","registered_at":"2026-08-13T00:00:00Z"});
    std::fs::write(
        &path,
        json!({"version":2,"devices":[row(0),row(1)]}).to_string(),
    )
    .unwrap();
    next.loopback_carriers.attach(host.boot().unwrap());
    let read = |path: &std::path::Path| {
        serde_json::from_slice::<serde_json::Value>(&std::fs::read(path).unwrap()).unwrap()
    };
    assert_eq!(read(&notices)["active"], json!({"other":{"since":"t"}}));
    let devices = read(&path);
    assert_eq!(devices["devices"].as_array().unwrap().len(), 1);
    assert_eq!(devices["devices"][0]["cid"], other);
    assert!(ledger.get(&other).is_some());
    assert_eq!(original, tombstone());
    assert!(next.ensure_started().await);
    refuse(&next, 1, ProofKind::Traffic).await;
    ping(&mut legacy(&f, &next, 1).await).await;
    next.shutdown_and_wait().await;
}

#[tokio::test]
async fn restart_after_purge_keeps_removal_and_cleans_residual_photo_authority() {
    let f = Fixture::established(2);
    let d = removal_door(&f);
    let account = install(&f, &d, Seed::Migration);
    let gone = target(&f, 0);
    let keep = target(&f, 1);
    for id in [&gone, &keep] {
        assert!(
            solstone_core_photos_library::record_capable_device(
                &f.root,
                id,
                Some("Phone"),
                Some("iphone")
            )
            .unwrap()
        );
    }
    let cid = spl_core::ca::sha256(f.client_der(0));
    let service = d.loopback_carriers.proofs().unwrap();
    let t = now();
    service
        .files
        .with_lock(false, |s| {
            publication::revoke(s, cid, t).unwrap();
            publication::start_view(s, t + 90 * 86400).unwrap();
        })
        .unwrap();
    drop(service);
    d.shutdown_and_wait().await;
    drop(d);
    let next = removal_door(&f);
    let service = restart(&f, &next, &account).unwrap();
    assert!(
        !service
            .files
            .with_lock(false, |s| publication::inspect_legacy(
                s,
                &service.view,
                now(),
                |h| h.permits_legacy(cid)
            ))
            .unwrap()
            .unwrap()
    );
    let photos: serde_json::Value = serde_json::from_slice(
        &std::fs::read(f.root.join("config/photos/capable_devices.json")).unwrap(),
    )
    .unwrap();
    assert!(photos["devices"].get(&gone).is_none());
    assert!(photos["devices"].get(&keep).is_some());
    next.loopback_carriers.attach(service);
    assert!(next.ensure_started().await);
    refuse(&next, 2, ProofKind::Traffic).await;
    next.shutdown_and_wait().await;
}

fn interrupt_transfer(
    f: &Fixture,
    d: &DoorLifecycle,
    old: &str,
    child: &str,
    keyed: bool,
) -> String {
    use solstone_core_segment::{read_continuity, resolve_stream, with_takeover_stream_boundary};
    use solstone_core_sol_link::device_migration::{
        ChoiceAccess, MigrationError, MigrationReasonCode, RekeyAccess, decide_checked,
    };
    let stream = resolve_stream(
        &f.root,
        "20261212",
        "120000_60",
        "camera",
        old,
        "",
        Default::default(),
    )
    .unwrap()
    .stream;
    {
        let service = d.loopback_carriers.proofs().unwrap();
        let live = d.loopback_carriers.live();
        let target = d.target_use.begin().unwrap();
        let access = ChoiceAccess {
            link: RekeyAccess {
                files: &service.files,
                view: &service.view,
                target: &target,
                active: &|| true,
            },
            keyed,
            live: &live,
            drain: Default::default(),
        };
        let raw=json!({"protocol_version":1,"operation_id":"123e4567-e89b-42d3-a456-426614174090","choice":"replace_device","replaces_cid":old}).to_string();
        let off = MigrationError {
            reason: MigrationReasonCode::MigrationStateUnavailable,
        };
        let mut interrupted = false;
        let result = decide_checked(
            &f.root,
            child,
            raw.as_bytes(),
            &mut |new, previous, _, apply| {
                with_takeover_stream_boundary(&f.root, new, previous, |g| {
                    let plan = g.plan(new, previous);
                    assert_eq!(plan.sources[0].stream.as_ref(), Some(&stream));
                    Ok(apply(serde_json::to_value(plan).unwrap(), &mut |_| {
                        interrupted = true;
                        Err(off)
                    }))
                })
                .unwrap()
            },
            Some(&access),
        );
        assert_eq!(result, Err(off));
        assert!(interrupted);
        assert!(read_continuity(&f.root).unwrap().streams.is_empty());
    }
    stream
}

#[tokio::test]
async fn offline_restart_finishes_the_original_stream_with_or_without_the_chooser() {
    for removed in [true, false] {
        use solstone_core_segment::{read_continuity, resolve_stream};
        let f = Fixture::established(3);
        let d = removal_door(&f);
        let host = desktop::attach(&f, &d);
        let old = target(&f, 0);
        let child = target(&f, 1);
        let stream = interrupt_transfer(&f, &d, &old, &child, false);
        if removed {
            let service = d.loopback_carriers.proofs().unwrap();
            let cid = spl_core::ca::sha256(f.client_der(1));
            service
                .files
                .with_lock(false, |s| publication::revoke(s, cid, now()))
                .unwrap()
                .unwrap();
        }
        d.shutdown_and_wait().await;
        drop(d);
        let next = removal_door(&f);
        let other = resolve_stream(
            &f.root,
            "20261212",
            "120100_60",
            "second",
            &target(&f, 2),
            "",
            Default::default(),
        )
        .unwrap()
        .stream;
        let file = f
            .root
            .join("link/device-migrations/decisions/123e4567-e89b-42d3-a456-426614174090.json");
        let bytes = std::fs::read(&file).unwrap();
        if !removed {
            use solstone_core_sol_link::client_description_store::read_descriptions;
            let labels = read_descriptions(&f.root).unwrap();
            for label in ["   ", " Phone "] {
                let mut bad: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
                bad["response"]["display_label"] = json!(label);
                std::fs::write(&file, bad.to_string()).unwrap();
                assert!(host.boot().is_err());
                assert!(read_continuity(&f.root).unwrap().streams.is_empty());
                assert_eq!(read_descriptions(&f.root).unwrap(), labels);
                assert!(AuthorizationLedger::new(&f.root).get(&old).is_some());
            }
        }
        let mut damaged: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        damaged["continuity_plan"]["sources"][0]["stream"] = json!(other);
        std::fs::write(&file, damaged.to_string()).unwrap();
        assert!(host.boot().is_err());
        assert!(read_continuity(&f.root).unwrap().streams.is_empty());
        std::fs::write(&file, bytes).unwrap();
        for _ in 0..2 {
            let _service = host.boot().unwrap();
            let mut ledger = AuthorizationLedger::new(&f.root);
            assert_eq!(ledger.get(&child).is_none(), removed);
            if !removed {
                assert_eq!(
                    resolve_stream(
                        &f.root,
                        "20261212",
                        "120200_60",
                        "new",
                        &child,
                        "",
                        Default::default()
                    )
                    .unwrap()
                    .stream,
                    stream
                );
                let saved: serde_json::Value =
                    serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
                assert_eq!(saved["checkpoint"], "complete");
            }
            assert!(ledger.get(&old).is_none());
            assert!(ledger.get(&target(&f, 2)).is_some());
            assert_eq!(
                read_continuity(&f.root).unwrap().streams[&stream].writers,
                [old.clone(), child.clone()]
            );
        }
        next.shutdown_and_wait().await;
    }
}

#[tokio::test]
async fn older_push_cleanup_preserves_the_latest_transfer_and_owner_rename() {
    use solstone_core_segment::{read_continuity, resolve_stream, with_takeover_stream_boundary};
    use solstone_core_sol_link::{
        client_description::{JournalIdentityMeta, current_display_label},
        client_description_store::{patch_owner_label, read_descriptions},
        device_migration::{
            ChoiceAccess, MigrationError, MigrationReasonCode, RekeyAccess, decide_checked,
            record_push_result_checked,
        },
    };
    let f = Fixture::established(3);
    let d = removal_door(&f);
    let account = install(&f, &d, Seed::Migration);
    let old = target(&f, 0);
    let child = target(&f, 1);
    let later = target(&f, 2);
    let resolve = |key, cid| {
        resolve_stream(
            &f.root,
            "20261212",
            key,
            "camera",
            cid,
            "",
            Default::default(),
        )
        .unwrap()
        .stream
    };
    let first = resolve("120000_60", &old);
    let second = resolve("120100_60", &later);
    let operation = "123e4567-e89b-42d3-a456-426614174090";
    let raw = |id: &str, cid: &str| {
        json!({"protocol_version":1,"operation_id":id,"choice":"replace_device","replaces_cid":cid})
            .to_string()
    };
    let a = raw(operation, &old);
    let b = raw("123e4567-e89b-42d3-a456-426614174091", &later);
    let (early, recent) = {
        let service = d.loopback_carriers.proofs().unwrap();
        let live = d.loopback_carriers.live();
        let target = d.target_use.begin().unwrap();
        let access = ChoiceAccess {
            link: RekeyAccess {
                files: &service.files,
                view: &service.view,
                target: &target,
                active: &|| true,
            },
            keyed: false,
            live: &live,
            drain: Default::default(),
        };
        let off = MigrationError {
            reason: MigrationReasonCode::MigrationStateUnavailable,
        };
        let early = decide_checked(
            &f.root,
            &child,
            a.as_bytes(),
            &mut |new, previous, _, apply| {
                with_takeover_stream_boundary(&f.root, new, previous, |g| {
                    let plan = g.plan(new, previous);
                    Ok(apply(serde_json::to_value(&plan).unwrap(), &mut |_| {
                        g.publish_checked(&plan).map_err(|_| off)
                    }))
                })
                .unwrap()
            },
            Some(&access),
        )
        .unwrap();
        assert_eq!(
            record_push_result_checked(&f.root, &child, operation, false, Some(&access)),
            Err(off)
        );
        let recent =
            crate::device_migration::decide_linked(&f.root, &child, b.as_bytes(), Some(&access))
                .unwrap();
        patch_owner_label(
            &f.root,
            &child,
            Some("Renamed".into()),
            time::OffsetDateTime::now_utc(),
            JournalIdentityMeta {
                name: None,
                version: "1".into(),
            },
        )
        .unwrap();
        (early, recent)
    };
    let before = read_continuity(&f.root).unwrap();
    assert_ne!(first, second);
    assert!(before.streams.contains_key(&first));
    assert_eq!(before.write_streams[""], second);
    d.shutdown_and_wait().await;
    drop(d);
    let next = removal_door(&f);
    let checkpoint = || {
        let path = f
            .root
            .join(format!("link/device-migrations/decisions/{operation}.json"));
        serde_json::from_slice::<serde_json::Value>(&std::fs::read(path).unwrap()).unwrap()["checkpoint"].clone()
    };
    assert_eq!(checkpoint(), "awaiting_push");
    let file = f
        .root
        .join(format!("link/device-migrations/decisions/{operation}.json"));
    let bytes = std::fs::read(&file).unwrap();
    let mut stale: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    stale["checkpoint"] = json!("prepared");
    std::fs::write(&file, stale.to_string()).unwrap();
    assert!(restart(&f, &next, &account).is_err());
    assert_eq!(read_continuity(&f.root).unwrap(), before);
    let row = AuthorizationLedger::new(&f.root).get(&child).unwrap();
    assert_eq!(
        current_display_label(&row, read_descriptions(&f.root).unwrap().get(&child)),
        "Renamed"
    );
    std::fs::write(&file, bytes).unwrap();
    residuals(&f, 0, 1);
    let service = restart(&f, &next, &account).unwrap();
    assert_eq!(checkpoint(), "complete");
    check_residuals(&f, 1);
    {
        let live = next.loopback_carriers.live();
        let target = next.target_use.begin().unwrap();
        let access = ChoiceAccess {
            link: RekeyAccess {
                files: &service.files,
                view: &service.view,
                target: &target,
                active: &|| true,
            },
            keyed: false,
            live: &live,
            drain: Default::default(),
        };
        for (raw, expected) in [(a, early), (b, recent)] {
            assert_eq!(
                crate::device_migration::decide_linked(
                    &f.root,
                    &child,
                    raw.as_bytes(),
                    Some(&access)
                )
                .unwrap(),
                expected
            );
        }
    }
    let row = AuthorizationLedger::new(&f.root).get(&child).unwrap();
    assert_eq!(
        current_display_label(&row, read_descriptions(&f.root).unwrap().get(&child)),
        "Renamed"
    );
    assert_eq!(read_continuity(&f.root).unwrap(), before);
    assert_eq!(resolve("120200_60", &child), second);
    next.loopback_carriers.attach(service);
    assert!(next.ensure_started().await);
    ping(&mut legacy(&f, &next, 1).await).await;
    next.shutdown_and_wait().await;
}

fn residuals(f: &Fixture, old: usize, keep: usize) {
    let row = |i| json!({"platform":"ios","cid":target(f,i),"device_token":format!("{i:016}"),"bundle_id":"org.example.app","environment":"development","push_key":"KioqKioqKioqKioqKioqKioqKioqKioqKioqKioqKio","registered_at":"2026-08-13T00:00:00Z"});
    std::fs::write(
        f.root.join("config/push-registry.json"),
        json!({"version":2,"devices":[row(old),row(keep)]}).to_string(),
    )
    .unwrap();
    std::fs::create_dir_all(f.root.join("health")).unwrap();
    let key = |i| solstone_core_ingest::ingest_rejected_notice_key(&target(f, i));
    std::fs::write(
        f.root.join("health/owner-notices.json"),
        json!({"version":1,"active":{(key(old)):{"since":"t"},(key(keep)):{"since":"t"}}})
            .to_string(),
    )
    .unwrap();
    for i in [old, keep] {
        assert!(
            solstone_core_photos_library::record_capable_device(
                &f.root,
                &target(f, i),
                Some("Phone"),
                Some("iphone")
            )
            .unwrap()
        );
    }
}
fn check_residuals(f: &Fixture, keep: usize) {
    let read = |file: &str| {
        serde_json::from_slice::<serde_json::Value>(&std::fs::read(f.root.join(file)).unwrap())
            .unwrap()
    };
    let push = read("config/push-registry.json");
    let saved = target(f, keep);
    assert_eq!(push["devices"].as_array().unwrap().len(), 1);
    assert_eq!(push["devices"][0]["cid"], saved);
    let photos = read("config/photos/capable_devices.json");
    assert_eq!(photos["devices"].as_object().unwrap().len(), 1);
    assert!(photos["devices"].get(&saved).is_some());
    let key = solstone_core_ingest::ingest_rejected_notice_key(&saved);
    assert_eq!(
        read("health/owner-notices.json")["active"],
        json!({(key):{"since":"t"}})
    );
}

#[tokio::test]
async fn completed_predecessor_cleanup_survives_removal_of_the_successor() {
    let f = Fixture::established(3);
    let d = removal_door(&f);
    let account = install(&f, &d, Seed::Migration);
    assert!(d.ensure_started().await);
    let mut peer = legacy(&f, &d, 1).await;
    choose_device(&mut peer, &target(&f, 0)).await;
    choice_response(&mut peer, 200).await;
    let path = format!("/app/network/api/clients/{}", target(&f, 1));
    assert_eq!(owner_remove(&f, &d, &path, "", "DELETE").await, 200);
    d.shutdown_and_wait().await;
    drop(d);
    residuals(&f, 0, 2);
    let next = removal_door(&f);
    let _service = restart(&f, &next, &account).unwrap();
    check_residuals(&f, 2);
    next.shutdown_and_wait().await;
}

#[path = "installed_tests.rs"]
mod desktop;

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn move_loss_after_publication_preserves_exact_retry_until_revocation() {
    use spl_core::movement::MoveRequest;
    let f = Fixture::established(1);
    let d = identity_door(&f);
    let _account = install(&f, &d, Seed::Migration);
    assert!(d.ensure_started().await);
    let config = active_config(&d);
    let service = config.dual.proofs.as_ref().unwrap();
    let mut traffic = accepted(open(&d).await, &f, Carrier::ViaSpl).await;
    let key = rcgen::KeyPair::generate().unwrap();
    let csr = rcgen::CertificateParams::default()
        .serialize_request(&key)
        .unwrap();
    let wire = MoveRequest::encode(&[7; 16], &[8; 32], csr.der()).unwrap();
    let request = MoveRequest::decode(&wire).unwrap();
    let saved = || {
        service
            .files
            .with_lock(false, |store| {
                publication::inspect(store, now(), |home, t| {
                    let receipt = home.retry(ID, &request, t)?.unwrap();
                    Ok(receipt.protected_wires(ID).unwrap().1)
                })
                .unwrap()
            })
            .unwrap()
    };
    let mut original = None;
    for revoke in [false, true] {
        let (notify, ready) = tokio::sync::oneshot::channel();
        let (release, hold) = std::sync::mpsc::channel();
        *service.hold_move.lock().unwrap() = Some((notify, hold));
        let (peer, _, _) = controlled(&d, true, device(&[SPL])).await;
        let mut leg = move_leg(peer).await;
        leg.write_all(&wire).await.unwrap();
        leg.flush().await.unwrap();
        timeout(LIMIT, ready).await.unwrap().unwrap();
        let bytes = saved();
        if revoke {
            assert!(original.as_ref() == Some(&bytes));
            let removed = service
                .files
                .with_lock(false, |store| {
                    publication::revoke(store, spl_core::ca::sha256(f.client_der(0)), now())
                        .unwrap()
                })
                .unwrap();
            let drain = config.dual.live.retire(&removed);
            release.send(()).unwrap();
            timeout(LIMIT, drain.wait()).await.unwrap();
            closed(&mut leg).await;
            closed(&mut traffic).await;
            refuse(&d, 1, ProofKind::Move).await;
            break;
        }
        // Lose the result at the blocking worker boundary, after publication.
        drop(release);
        closed(&mut leg).await;
        let mut changed = wire.clone();
        changed[17] ^= 1;
        let mut bad = move_leg(open(&d).await).await;
        bad.write_all(&changed).await.unwrap();
        bad.flush().await.unwrap();
        closed(&mut bad).await;
        let mut retry = move_leg(open(&d).await).await;
        retry.write_all(&wire).await.unwrap();
        retry.flush().await.unwrap();
        let mut replay = vec![0; bytes.len()];
        timeout(LIMIT, retry.read_exact(&mut replay))
            .await
            .unwrap()
            .unwrap();
        assert!(replay == bytes);
        closed(&mut retry).await;
        original = Some(bytes);
        ping(&mut traffic).await;
    }
    d.shutdown_and_wait().await;
}

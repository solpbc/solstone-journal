// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#![cfg(all(test, feature = "full-tests"))]

use super::*;
use solstone_core_sol_link::generations::{
    AdmissionLedger, publication::admission::pairing::Direct,
};
use spl_core::{
    frame::{FLAG_CLOSE, FLAG_DATA, FLAG_OPEN, Frame},
    pairing::{Pending as Hello, Secret, Version},
};
use tokio::net::TcpListener;

const W: [u8; 16] = [33; 16];
const KEY: [u8; 32] = [89; 32];

fn lock(config: &DoorConnectionConfig) -> AdmissionLedger<'_> {
    let service = config.dual.proofs.as_ref().unwrap();
    service
        .files
        .admission_ledger(config.dual.target.begin().unwrap())
        .unwrap()
}

async fn serve(listener: TcpListener, config: &DoorConnectionConfig, case: &str) -> bool {
    let service = config.dual.proofs.as_ref().unwrap();
    let window = Direct::open(&service.view, W, Secret::new(KEY));
    exchange(listener, config, case, &window).await
}

async fn exchange(
    listener: TcpListener,
    config: &DoorConnectionConfig,
    case: &str,
    window: &Direct,
) -> bool {
    let service = config.dual.proofs.as_ref().unwrap();
    let (io, _) = listener.accept().await.unwrap();
    let spl_home::SelectedTls::Pair(leg) = config
        .dual
        .transport
        .select(io, || None, Instant::now() + LIMIT)
        .await
        .unwrap()
    else {
        panic!()
    };
    let claim = window.claim(leg).unwrap();
    let challenge = lock(config)
        .pair_challenge(&service.view, claim, &|| true)
        .unwrap();
    let Ok(request) = challenge.request().await else {
        assert!(matches!(case, "wrong" | "early"));
        return false;
    };
    let began = std::cell::Cell::new(false);
    let active = || case != "stale" || !began.replace(true);
    let Ok(offer) = lock(config).issue_pair(&service.view, request, &active) else {
        assert!(matches!(case, "stale" | "bad-csr" | "wrong-key"));
        return false;
    };
    if case == "cancel-offer" {
        // Close after the durable exclusion but before sending the leaf.
        window.close();
    }
    let Ok(pending) = offer.verify().await else {
        return false;
    };
    if matches!(case, "one" | "two") {
        return true;
    }
    let began = std::cell::Cell::new(false);
    let active = || {
        if began.replace(true) {
            if case == "close-window" {
                window.close();
            }
            return case != "cancel-commit";
        }
        true
    };
    let Ok(stored) = lock(config).commit_pair(&service.view, pending, &active) else {
        assert!(matches!(case, "cancel-commit" | "close-window"));
        return false;
    };
    if case != "lost-ack" {
        stored.acknowledge().await.unwrap();
    }
    true
}

async fn send(peer: &mut Client, id: u32, open: bool, close: bool, path: &str, body: &[u8]) {
    let msg = spl_core::http::build_request("POST", path, &[], body);
    for (i, part) in [&msg[..11], &msg[11..]].iter().enumerate() {
        let mut flags = FLAG_DATA;
        if i == 0 && open {
            flags |= FLAG_OPEN;
        }
        if i == 1 && close {
            flags |= FLAG_CLOSE;
        }
        let wire = Frame::new(id, flags, part.to_vec()).encode().unwrap();
        peer.write_all(&wire).await.unwrap();
    }
    peer.flush().await.unwrap();
}

async fn response(peer: &mut Client, two: bool) -> Vec<u8> {
    let mut bytes = Vec::new();
    loop {
        let id = peer.read_u32().await.unwrap();
        assert_eq!(id, 1);
        let flags = peer.read_u8().await.unwrap();
        let mut len = [0; 4];
        peer.read_exact(&mut len[1..]).await.unwrap();
        let size = u32::from_be_bytes(len) as usize;
        assert!(size <= 65536);
        let start = bytes.len();
        bytes.resize(start + size, 0);
        peer.read_exact(&mut bytes[start..]).await.unwrap();
        if let Some(end) = bytes.windows(4).position(|w| w == b"\r\n\r\n") {
            let head = std::str::from_utf8(&bytes[..end]).unwrap();
            assert!(head.starts_with("HTTP/1.1 200 OK\r\n"));
            let len: usize = head
                .lines()
                .find_map(|line| line.strip_prefix("Content-Length: "))
                .unwrap()
                .parse()
                .unwrap();
            if bytes.len() == end + 4 + len {
                assert_eq!(flags & FLAG_CLOSE != 0, two);
                return bytes[end + 4..].to_vec();
            }
        }
    }
}

fn fixture_jid(f: &Fixture) -> [u8; 16] {
    let jid = f.instance_id.replace('-', "");
    std::array::from_fn(|i| u8::from_str_radix(&jid[2 * i..2 * i + 2], 16).unwrap())
}

async fn handshake(addr: SocketAddr, f: &Fixture) -> (Client, spl_core::pairing::Transcript) {
    let mut peer = tls(TcpStream::connect(addr).await.unwrap(), device(&[SPL])).await;
    let cb = peer
        .get_ref()
        .1
        .export_keying_material([0; 32], b"EXPORTER-Channel-Binding", Some(&[]))
        .unwrap();
    let (pending, hello) =
        Hello::begin(Version::Direct, W, Arc::new(Secret::new(KEY)), cb).unwrap();
    peer.write_all(&hello).await.unwrap();
    peer.flush().await.unwrap();
    let mut head = [0; 3];
    peer.read_exact(&mut head).await.unwrap();
    let mut wire = vec![0; 35 + usize::from(u16::from_be_bytes([head[1], head[2]]))];
    wire[..3].copy_from_slice(&head);
    peer.read_exact(&mut wire[3..]).await.unwrap();
    let home = pending.verify_home(&wire).unwrap();
    assert!(home.ca == f.ca_der() && home.bundle.is_empty());
    (peer, home.transcript)
}

type Observation = ([u8; 16], Option<([u8; 32], spl_core::generation::Parents)>);
async fn pair_client(addr: SocketAddr, f: &Fixture, case: &str) -> Option<Observation> {
    use rustls::pki_types::pem::PemObject;
    let (mut peer, transcript) = handshake(addr, f).await;
    if case == "delayed" {
        tokio::time::pause();
        tokio::time::advance(Duration::from_secs(12)).await;
        tokio::time::resume();
    }
    let id = transcript.id();
    let key = if case == "wrong-key" {
        rcgen::KeyPair::generate_for(&rcgen::PKCS_ECDSA_P384_SHA384).unwrap()
    } else {
        rcgen::KeyPair::generate().unwrap()
    };
    let csr = rcgen::CertificateParams::new(vec!["unwanted.example".to_owned()])
        .unwrap()
        .serialize_request(&key)
        .unwrap();
    let mut pem = csr.pem().unwrap();
    if case == "bad-csr" {
        pem.replace_range(40..44, "AAAA");
    }
    let data =
        serde_json::json!({"csr":pem,"device_label":"Bench","client_label":42,"platform":"linux"})
            .to_string();
    let two = matches!(case, "two" | "two-ack");
    let path = if case == "wrong" {
        "/app/network/pair?token=x"
    } else {
        "/app/network/pair"
    };
    if case == "early" {
        let mut msg = spl_core::http::build_request("POST", path, &[], data.as_bytes());
        msg.extend(spl_core::http::build_request(
            "POST",
            "/app/network/pair/commit",
            &[],
            &[0; 33],
        ));
        peer.write_all(&Frame::new(1, FLAG_OPEN | FLAG_DATA, msg).encode().unwrap())
            .await
            .unwrap();
        peer.flush().await.unwrap();
        closed(&mut peer).await;
        return None;
    }
    send(&mut peer, 1, true, two, path, data.as_bytes()).await;
    if matches!(case, "cancel-offer" | "stale") {
        closed(&mut peer).await;
        return Some((id, None));
    }
    if matches!(case, "wrong" | "bad-csr" | "wrong-key") {
        closed(&mut peer).await;
        return None;
    }
    let body = response(&mut peer, two).await;
    let obj: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(obj.as_object().unwrap().len(), 2);
    let leaf =
        CertificateDer::from_pem_slice(obj["client_cert"].as_str().unwrap().as_bytes()).unwrap();
    assert!(obj["cid"] == format!("sha256:{}", spl_core::ca::sha256_hex(&leaf)));
    let ([], issuer) = x509_parser::parse_x509_certificate(f.ca_der()).unwrap() else {
        panic!()
    };
    let ([], cert) = x509_parser::parse_x509_certificate(&leaf).unwrap() else {
        panic!()
    };
    cert.verify_signature(Some(issuer.public_key())).unwrap();
    assert_eq!(cert.issuer(), issuer.subject());
    assert_eq!(cert.public_key().raw, key.public_key_der());
    assert!(cert.subject_alternative_name().unwrap().is_none());
    assert!(
        cert.extended_key_usage()
            .unwrap()
            .unwrap()
            .value
            .client_auth
    );
    assert_eq!(cert.subject().to_string(), "CN=Bench");
    let jid = fixture_jid(f);
    let staged = transcript
        .stage(jid, csr.der(), &leaf, |label, context| {
            peer.get_ref()
                .1
                .export_keying_material([0; 32], label, Some(context))
                .ok()
        })
        .unwrap();
    if case != "lost" {
        send(
            &mut peer,
            if two { 3 } else { 1 },
            two,
            true,
            "/app/network/pair/commit",
            &staged.commit,
        )
        .await;
        if matches!(case, "one-ack" | "two-ack" | "delayed") {
            let expected = Frame::new(
                if two { 3 } else { 1 },
                FLAG_DATA | FLAG_CLOSE,
                b"HTTP/1.1 204 No Content\r\n\r\n".to_vec(),
            )
            .encode()
            .unwrap();
            let mut actual = vec![0; expected.len()];
            peer.read_exact(&mut actual).await.unwrap();
            assert_eq!(actual, expected);
        }
        closed(&mut peer).await;
    }
    Some((id, Some((spl_core::ca::sha256(&leaf), staged.parents))))
}

#[tokio::test]
async fn issuance_excludes_immediately_and_hands_off_only_a_verified_commit() {
    let f = Fixture::established(2);
    let d = identity_door(&f);
    let account = install(&f, &d, Seed::Migration);
    assert!(d.ensure_started().await);
    let config = active_config(&d);
    let mut issued = Vec::new();
    for case in [
        "wrong",
        "early",
        "bad-csr",
        "wrong-key",
        "stale",
        "cancel-offer",
        "lost",
        "two",
        "one",
    ] {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let (verified, result) = timeout(LIMIT, async {
            tokio::join!(serve(listener, &config, case), pair_client(addr, &f, case))
        })
        .await
        .unwrap();
        assert_eq!(verified, matches!(case, "two" | "one"), "{case}");
        if let Some((id, observed)) = result {
            let stored = config
                .dual
                .proofs
                .as_ref()
                .unwrap()
                .files
                .with_lock(false, |s| {
                    publication::inspect(s, now(), |home, _| Ok(home.issued_for_test(id)))
                })
                .unwrap()
                .unwrap();
            if case == "stale" {
                assert!(stored.is_none());
                continue;
            }
            let cid = stored.unwrap();
            if case != "cancel-offer" {
                assert!(observed.is_some_and(|(actual, _)| actual == cid));
            }
            assert!(!lock(&config).permits(cid).unwrap());
            issued.push((id, cid));
        }
    }
    ping(&mut legacy(&f, &d, 1).await).await;
    d.shutdown_and_wait().await;
    drop(config);
    let jid = fixture_jid(&f);
    let files = HomeFiles::open(&f.root, account.path(), jid).unwrap();
    files
        .with_lock(false, |s| {
            publication::inspect(s, now(), |home, t| {
                assert!(home.permits_legacy(spl_core::ca::sha256(f.client_der(1))));
                assert_eq!(issued.len(), 4);
                for (id, cid) in issued {
                    assert!(home.issued_for_test(id) == Some(cid));
                    assert!(!home.permits_legacy(cid));
                    assert!(matches!(
                        home.lookup(id, ProofKind::Traffic, t),
                        spl_core::proof::Lookup::Unknown
                    ));
                }
                Ok(())
            })
        })
        .unwrap()
        .unwrap();
}

#[tokio::test]
async fn commit_is_durable_before_ack_without_ordinary_access() {
    let f = Fixture::established(2);
    let d = identity_door(&f);
    let account = install(&f, &d, Seed::Migration);
    assert!(d.ensure_started().await);
    let config = active_config(&d);
    let view = &config.dual.proofs.as_ref().unwrap().view;
    let mut pairs = Vec::new();
    for case in ["one-ack", "two-ack", "lost-ack", "close-window"] {
        let window = Direct::open(view, W, Secret::new(KEY));
        let deadline = window.deadline();
        for step in ["cancel-commit", case] {
            let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
            let addr = listener.local_addr().unwrap();
            let (ok, observed) = timeout(LIMIT, async {
                tokio::join!(
                    exchange(listener, &config, step, &window),
                    pair_client(addr, &f, step)
                )
            })
            .await
            .unwrap();
            assert_eq!(ok, step == case && step != "close-window");
            assert_eq!(window.deadline(), deadline);
            let (id, material) = observed.unwrap();
            let (cid, parents) = material.unwrap();
            assert!(!lock(&config).permits(cid).unwrap());
            pairs.push((id, cid, parents, ok));
        }
    }
    ping(&mut legacy(&f, &d, 1).await).await;
    d.shutdown_and_wait().await;
    drop(config);
    let files = HomeFiles::open(&f.root, account.path(), fixture_jid(&f)).unwrap();
    files
        .with_lock(false, |s| {
            publication::inspect(s, now(), |home, t| {
                for (id, cid, parents, ok) in pairs {
                    assert!(!home.permits_legacy(cid));
                    assert!(matches!(
                        home.lookup(id, ProofKind::Move, t),
                        spl_core::proof::Lookup::Unknown
                    ));
                    if ok {
                        let spl_core::proof::Lookup::Live { dev, mig, .. } =
                            home.lookup(id, ProofKind::Traffic, t)
                        else {
                            panic!()
                        };
                        assert!(dev == &parents.dev && mig == &parents.mig);
                    } else {
                        assert!(home.issued_for_test(id) == Some(cid));
                    }
                }
                Ok(())
            })
        })
        .unwrap()
        .unwrap();
}

async fn staged_device(f: &Fixture, d: &DoorLifecycle) -> successor_tests::Device {
    let config = active_config(d);
    config
        .dual
        .proofs
        .as_ref()
        .unwrap()
        .open_direct(W, Secret::new(KEY))
        .unwrap();
    let observed = timeout(LIMIT, pair_client(local(d), f, "two-ack"))
        .await
        .unwrap();
    let (id, material) = observed.unwrap();
    let (cid, parents) = material.unwrap();
    assert!(!lock(&config).permits(cid).unwrap());
    let digest = cid.iter().map(|b| format!("{b:02x}")).collect::<String>();
    successor_tests::Device {
        id,
        parents,
        cid: format!("sha256:{digest}"),
    }
}

#[tokio::test]
async fn first_traffic_projects_one_ordinary_row_and_preserves_siblings() {
    let f = Fixture::established(2);
    let d = identity_door(&f);
    let _account = install(&f, &d, Seed::Migration);
    assert!(d.ensure_started().await);
    let path = f.root.join("link/authorized_clients.json");
    let mut rows: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    rows[0]["device_label"] = json!("Bench");
    rows[0]["future"] = json!({"untouched":[123]});
    std::fs::write(&path, serde_json::to_vec(&rows).unwrap()).unwrap();
    let device = staged_device(&f, &d).await;
    let mut ledger = AuthorizationLedger::new(&f.root);
    assert!(ledger.get(&device.cid).is_none());
    ping(&mut device.connect(&d).await).await;
    let entry = ledger.get(&device.cid).unwrap();
    assert_eq!(entry.device_label, "Bench");
    assert_eq!(entry.label_ordinal, 2);
    assert!(entry.client_label.is_empty());
    assert_eq!(entry.platform.unwrap().as_wire(), "linux");
    let current = std::fs::read(&path).unwrap();
    let after: serde_json::Value = serde_json::from_slice(&current).unwrap();
    assert_eq!(
        after.as_array().unwrap().len(),
        rows.as_array().unwrap().len() + 1
    );
    assert_eq!(after[0], rows[0]);
    ping(&mut device.connect(&d).await).await;
    assert!(std::fs::read(&path).unwrap() == current);
    d.shutdown_and_wait().await;
}

#[tokio::test]
async fn interrupted_pairing_retries_only_this_committed_generation() {
    for step in [1, 2, 3] {
        for action in ["retry", "restart", "remove"] {
            let f = Fixture::established(2);
            let mut d = identity_door(&f);
            let account = install(&f, &d, Seed::Migration);
            assert!(d.ensure_started().await);
            let pair = staged_device(&f, &d).await;
            let service = d.loopback_carriers.proofs().unwrap();
            if step == 3 {
                service.lose_registration.store(true, Ordering::Release);
            } else {
                service.interrupt_pair.store(step, Ordering::Release);
            }
            pair.refused(&d, ProofKind::Traffic, 3).await;
            let mut ledger = AuthorizationLedger::new(&f.root);
            assert_eq!(ledger.get(&pair.cid).is_some(), step != 1);
            if step == 2 {
                pair.refused(&d, ProofKind::Move, 2).await;
            }
            if action == "restart" {
                d.shutdown_and_wait().await;
                d = identity_door(&f);
                let files = HomeFiles::open(&f.root, account.path(), fixture_jid(&f)).unwrap();
                let view = files
                    .with_lock(false, |s| publication::start_view(s, now() + 1000).unwrap())
                    .unwrap();
                d.loopback_carriers
                    .attach(crate::door::removal::service(files, view));
                assert!(d.ensure_started().await);
            }
            if action == "remove" {
                let request = json!({"fingerprint":pair.cid}).to_string();
                let status = owner_remove(&f, &d, "/app/link/unpair", &request, "POST").await;
                // The legacy unpair response reports whether an ordinary
                // row was removed. The proof below checks actual revocation.
                assert_eq!(status, if step == 1 { 400 } else { 200 });
                pair.refused(&d, ProofKind::Traffic, 1).await;
                assert!(ledger.get(&pair.cid).is_none());
            } else {
                ping(&mut legacy(&f, &d, 1).await).await;
                ping(&mut pair.connect(&d).await).await;
                assert!(ledger.get(&pair.cid).is_some());
            }
            d.shutdown_and_wait().await;
        }
    }
}

#[tokio::test]
async fn first_traffic_can_create_the_ledger_but_cannot_rewrite_it() {
    let f = Fixture::established(2);
    let d = identity_door(&f);
    let _account = install(&f, &d, Seed::Migration);
    assert!(d.ensure_started().await);
    let path = f.root.join("link/authorized_clients.json");
    std::fs::remove_file(&path).unwrap();
    let pair = staged_device(&f, &d).await;
    assert!(!path.exists());
    std::fs::write(&path, b"{").unwrap();
    private_ledger(&f);
    pair.refused(&d, ProofKind::Traffic, 3).await;
    assert_eq!(std::fs::read(&path).unwrap(), b"{");
    std::fs::remove_file(&path).unwrap();
    ping(&mut pair.connect(&d).await).await;
    let mut ledger = AuthorizationLedger::new(&f.root);
    assert_eq!(ledger.snapshot().len(), 1);
    assert!(ledger.get(&pair.cid).is_some());
    let second = staged_device(&f, &d).await;
    let mut rows: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    rows[0]["fingerprint"] = json!(second.cid);
    let collision = serde_json::to_vec(&rows).unwrap();
    std::fs::write(&path, &collision).unwrap();
    second.refused(&d, ProofKind::Traffic, 3).await;
    assert!(std::fs::read(&path).unwrap() == collision);
    d.shutdown_and_wait().await;
}
async fn refused_hello(d: &DoorLifecycle) {
    let mut peer = tls(TcpStream::connect(local(d)).await.unwrap(), device(&[SPL])).await;
    let cb = peer
        .get_ref()
        .1
        .export_keying_material([0; 32], b"EXPORTER-Channel-Binding", Some(&[]))
        .unwrap();
    let (_, hello) = Hello::begin(Version::Direct, W, Arc::new(Secret::new(KEY)), cb).unwrap();
    peer.write_all(&hello).await.unwrap();
    peer.flush().await.unwrap();
    closed(&mut peer).await;
}

#[tokio::test]
async fn listener_shares_one_direct_window_and_never_admits_pair_as_traffic() {
    let f = Fixture::established(2);
    let d = identity_door(&f);
    let _account = install(&f, &d, Seed::Migration);
    assert!(d.ensure_started().await);
    let service = d.loopback_carriers.proofs().unwrap();
    refused_hello(&d).await;
    service.open_direct(W, Secret::new(KEY)).unwrap();
    let (mut held, _) = handshake(local(&d), &f).await;
    assert!(d.rebind().await);
    refused_hello(&d).await;
    service.open_direct(W, Secret::new(KEY)).unwrap();
    closed(&mut held).await;
    assert!(pair_client(local(&d), &f, "wrong").await.is_none());
    let (lost, _) = pair_client(local(&d), &f, "lost").await.unwrap();
    timeout(LIMIT, service.direct.abandoned.notified())
        .await
        .unwrap();
    let (id, material) = pair_client(local(&d), &f, "one-ack").await.unwrap();
    assert_ne!(lost, id);
    let (cid, _) = material.unwrap();
    assert!(!lock(&active_config(&d)).permits(cid).unwrap());
    refused_hello(&d).await;
    let device = staged_device(&f, &d).await;
    assert_ne!(device.id, id);
    refused_hello(&d).await;
    ping(&mut device.connect(&d).await).await;
    ping(&mut legacy(&f, &d, 1).await).await;
    service.open_direct(W, Secret::new(KEY)).unwrap();
    let (mut held, _) = handshake(local(&d), &f).await;
    d.shutdown_and_wait().await;
    closed(&mut held).await;
    assert!(service.open_direct(W, Secret::new(KEY)).is_none());
}

#[tokio::test]
async fn direct_close_serializes_with_the_commit_decision_on_the_pinned_transport() {
    let f = Fixture::established(2);
    let d = identity_door(&f);
    let _account = install(&f, &d, Seed::Migration);
    assert!(d.ensure_started().await);
    let service = d.loopback_carriers.proofs().unwrap();
    for inside in [false, true] {
        service.open_direct(W, Secret::new(KEY)).unwrap();
        let (notify, ready) = tokio::sync::oneshot::channel();
        let (release, hold) = std::sync::mpsc::channel();
        *service.direct.hold.lock().unwrap() = Some((inside, (notify, hold)));
        let close = async {
            timeout(LIMIT, ready).await.unwrap().unwrap();
            if inside {
                assert!(service.direct.busy());
                let other = service.clone();
                let stop = tokio::task::spawn_blocking(move || other.direct.close());
                timeout(LIMIT, service.direct.waiting.notified())
                    .await
                    .unwrap();
                assert!(!stop.is_finished());
                release.send(()).unwrap();
                stop.await.unwrap();
            } else {
                service.direct.close();
                release.send(()).unwrap();
            }
        };
        let case = if inside { "one-ack" } else { "close-window" };
        let (result, ()) = tokio::join!(pair_client(local(&d), &f, case), close);
        let (id, material) = result.unwrap();
        let (cid, _) = material.unwrap();
        assert!(service.direct.idle());
        assert!(!lock(&active_config(&d)).permits(cid).unwrap());
        service
            .files
            .with_lock(false, |store| {
                publication::inspect(store, now(), |home, t| {
                    assert_eq!(
                        matches!(
                            home.lookup(id, ProofKind::Traffic, t),
                            spl_core::proof::Lookup::Live { .. }
                        ),
                        inside
                    );
                    assert_eq!(home.issued_for_test(id).is_some(), !inside);
                    Ok(())
                })
            })
            .unwrap()
            .unwrap();
    }
    d.shutdown_and_wait().await;
}

#[tokio::test]
async fn direct_window_owns_the_clock_after_hello_and_expires_while_idle() {
    let f = Fixture::established(2);
    let d = identity_door(&f);
    let _account = install(&f, &d, Seed::Migration);
    assert!(d.ensure_started().await);
    let service = d.loopback_carriers.proofs().unwrap();
    service.open_direct(W, Secret::new(KEY)).unwrap();
    tokio::time::pause();
    tokio::time::advance(Duration::from_secs(200)).await;
    service.open_direct(W, Secret::new(KEY)).unwrap();
    tokio::time::advance(Duration::from_secs(110)).await;
    tokio::time::resume();
    pair_client(local(&d), &f, "delayed").await.unwrap();
    service.open_direct(W, Secret::new(KEY)).unwrap();
    tokio::time::pause();
    tokio::time::advance(Duration::from_secs(301)).await;
    tokio::time::resume();
    timeout(LIMIT, service.direct.expired.notified())
        .await
        .unwrap();
    assert!(service.direct.idle());
    refused_hello(&d).await;
    d.shutdown_and_wait().await;
}

#[tokio::test]
async fn replacement_refuses_queued_issuance_before_it_can_exclude_a_leaf() {
    let f = Fixture::established(2);
    let d = identity_door(&f);
    let _account = install(&f, &d, Seed::Migration);
    assert!(d.ensure_started().await);
    let service = d.loopback_carriers.proofs().unwrap();
    service.open_direct(W, Secret::new(KEY)).unwrap();
    let (notify, ready) = tokio::sync::oneshot::channel();
    let (release, hold) = std::sync::mpsc::channel();
    *service.direct.queued_issue.lock().unwrap() = Some((notify, hold));
    let replace = async {
        timeout(LIMIT, ready).await.unwrap().unwrap();
        service.open_direct(W, Secret::new(KEY)).unwrap();
        release.send(()).unwrap();
    };
    let (result, ()) = tokio::join!(pair_client(local(&d), &f, "stale"), replace);
    let (id, material) = result.unwrap();
    assert!(material.is_none());
    pair_client(local(&d), &f, "two-ack").await.unwrap();
    d.shutdown_and_wait().await;
    service
        .files
        .with_lock(false, |store| {
            publication::inspect(store, now(), |home, t| {
                assert!(home.issued_for_test(id).is_none());
                assert!(matches!(
                    home.lookup(id, ProofKind::Traffic, t),
                    spl_core::proof::Lookup::Unknown
                ));
                Ok(())
            })
        })
        .unwrap()
        .unwrap();
}

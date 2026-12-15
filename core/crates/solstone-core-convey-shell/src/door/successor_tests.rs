// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use spl_core::movement::{MoveRequest, Moved};
use std::os::unix::fs::MetadataExt;

pub(super) struct Device {
    pub(super) id: [u8; 16],
    pub(super) parents: Parents,
    pub(super) cid: String,
}

impl Device {
    fn first(f: &Fixture) -> Self {
        Self {
            id: ID,
            parents: Parents { dev: DEV, mig: MIG },
            cid: format!("sha256:{}", spl_core::ca::sha256_hex(f.client_der(0))),
        }
    }

    async fn prove(&self, peer: &mut Client, kind: ProofKind) -> Pending {
        let binding = peer
            .get_ref()
            .1
            .export_keying_material([0; 32], b"EXPORTER-Channel-Binding", Some(&[]))
            .unwrap();
        let key = if kind == ProofKind::Move {
            &self.parents.mig
        } else {
            &self.parents.dev
        };
        let (pending, auth) = Pending::begin(kind, self.id, binding, key).unwrap();
        peer.write_all(&auth).await.unwrap();
        peer.flush().await.unwrap();
        pending
    }
    async fn successor(&self, d: &DoorLifecycle, f: &Fixture) -> Self {
        let mut peer = open(d).await;
        let pending = self.prove(&mut peer, ProofKind::Move).await;
        let mut leg = identified(peer, pending, self.id).await;
        let key = rcgen::KeyPair::generate().unwrap();
        let csr = rcgen::CertificateParams::default()
            .serialize_request(&key)
            .unwrap();
        let wire = MoveRequest::encode(&[17; 16], &[23; 32], csr.der()).unwrap();
        leg.write_all(&wire).await.unwrap();
        leg.flush().await.unwrap();
        let mut response = vec![0; 67];
        timeout(LIMIT, leg.read_exact(&mut response))
            .await
            .unwrap()
            .unwrap();
        response.resize(
            67 + usize::from(u16::from_be_bytes([response[65], response[66]])),
            0,
        );
        timeout(LIMIT, leg.read_exact(&mut response[67..]))
            .await
            .unwrap()
            .unwrap();
        let moved = Moved::decode(&response).unwrap();
        let jid = f.instance_id.replace('-', "");
        let jid = std::array::from_fn(|i| u8::from_str_radix(&jid[2 * i..2 * i + 2], 16).unwrap());
        let parents = moved
            .parents(
                &MoveRequest::decode(&wire).unwrap(),
                &self.parents.mig,
                &jid,
            )
            .unwrap();
        Self {
            id: moved.successor(),
            parents,
            cid: format!("sha256:{}", spl_core::ca::sha256_hex(moved.leaf())),
        }
    }
    pub(super) async fn refused(&self, d: &DoorLifecycle, kind: ProofKind, status: u8) {
        let mut peer = open(d).await;
        let pending = self.prove(&mut peer, kind).await;
        let mut reply = [0; 34];
        timeout(LIMIT, peer.read_exact(&mut reply))
            .await
            .unwrap()
            .unwrap();
        assert_eq!(reply[1], status);
        assert!(
            pending.finish(&reply)
                == if status == 1 {
                    Outcome::Revoked(self.id)
                } else {
                    Outcome::Retry
                }
        );
        closed(&mut peer).await;
    }
    async fn finish(&self, mut peer: Client, pending: Pending) -> Client {
        let mut reply = [0; 34];
        timeout(LIMIT, peer.read_exact(&mut reply))
            .await
            .unwrap()
            .unwrap();
        assert!(pending.finish(&reply) == Outcome::Traffic(self.id));
        let res = timeout(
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
        assert_eq!(res.status, 200);
        assert!(res.body == format!("ViaSpl {}", self.cid).as_bytes());
        peer
    }
    pub(super) async fn connect(&self, d: &DoorLifecycle) -> Client {
        let mut peer = open(d).await;
        let pending = self.prove(&mut peer, ProofKind::Traffic).await;
        self.finish(peer, pending).await
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn active_retry_repairs_committed_move_without_manual_inspection() {
    for restart in [false, true] {
        let f = Fixture::established(2);
        let mut d = identity_door(&f);
        let account = install(&f, &d, Seed::Migration);
        assert!(d.ensure_started().await);
        let first = Device::first(&f);
        let mut old = first.connect(&d).await;
        let next = first.successor(&d, &f).await;
        let path = f.root.join("link/authorized_clients.json");
        let mut rows: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        let row = rows
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|r| r["fingerprint"] == first.cid)
            .unwrap();
        row["unknown"] = serde_json::json!({"future":[true,99]});
        rows.as_array_mut()
            .unwrap()
            .push(serde_json::json!({"kind":"other","opaque":1}));
        let before = serde_json::to_vec(&rows).unwrap();
        std::fs::write(&path, &before).unwrap();
        let service = d.loopback_carriers.proofs().unwrap();
        service.lose_registration.store(true, Ordering::Release);
        next.refused(&d, ProofKind::Traffic, 3).await;
        closed(&mut old).await;
        if restart {
            d.shutdown_and_wait().await;
            d = identity_door(&f);
            let jid = f.instance_id.replace('-', "");
            let jid =
                std::array::from_fn(|i| u8::from_str_radix(&jid[2 * i..2 * i + 2], 16).unwrap());
            let files = HomeFiles::open(&f.root, account.path(), jid).unwrap();
            let view = files
                .with_lock(false, |s| publication::start_view(s, now()).unwrap())
                .unwrap();
            d.loopback_carriers
                .attach(crate::door::removal::service(files, view));
            assert!(d.ensure_started().await);
        }
        next.refused(&d, ProofKind::Move, 3).await;
        assert!(std::fs::read(&path).unwrap() == before);
        let mut current = next.connect(&d).await;
        let inode = std::fs::metadata(&path).unwrap().ino();
        first.refused(&d, ProofKind::Traffic, 1).await;
        first.refused(&d, ProofKind::Move, 1).await;
        let mut retired = legacy(&f, &d, 0).await;
        let err = timeout(LIMIT, retired.read_u8())
            .await
            .unwrap()
            .unwrap_err();
        assert!(matches!(
            err.get_ref()
                .and_then(|e| e.downcast_ref::<rustls::Error>()),
            Some(rustls::Error::AlertReceived(
                rustls::AlertDescription::AccessDenied
            ))
        ));
        ping(&mut next.connect(&d).await).await;
        assert_eq!(std::fs::metadata(&path).unwrap().ino(), inode);
        rows.as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|r| r["fingerprint"] == first.cid)
            .unwrap()["fingerprint"] = serde_json::json!(next.cid);
        let saved: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(saved, rows);
        let last = next.successor(&d, &f).await;
        let mut final_peer = last.connect(&d).await;
        closed(&mut current).await;
        next.refused(&d, ProofKind::Traffic, 1).await;
        remove_original(&f, &d, &first, &last).await;
        closed(&mut final_peer).await;
        last.refused(&d, ProofKind::Traffic, 1).await;
        ping(&mut legacy(&f, &d, 1).await).await;
        d.shutdown_and_wait().await;
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn detached_predecessor_writer_blocks_both_verdicts_but_not_a_sibling() {
    use solstone_core_sol_link::generations::publication::admission::Identity;
    let f = Fixture::established(2);
    let d = identity_door(&f);
    let _account = install(&f, &d, Seed::Migration);
    assert!(d.ensure_started().await);
    let first = Device::first(&f);
    let mut old = first.connect(&d).await;
    let next = first.successor(&d, &f).await;
    let config = active_config(&d);
    let live = &config.dual.live;
    let service = config.dual.proofs.as_ref().unwrap();
    timeout(LIMIT, service.registered.notified()).await.unwrap();
    let who = Identity {
        id: ID,
        cid: spl_core::ca::sha256(f.client_der(0)),
    };
    let (lease, _) = live.generation(who).unwrap();
    let writer = lease.work().writer().unwrap();
    drop(lease);
    let mut pending = Vec::new();
    for _ in 0..2 {
        let mut peer = open(&d).await;
        let proof = next.prove(&mut peer, ProofKind::Traffic).await;
        timeout(LIMIT, service.registered.notified()).await.unwrap();
        assert!(
            timeout(Duration::from_millis(50), peer.read_u8())
                .await
                .is_err()
        );
        pending.push((peer, proof));
    }
    closed(&mut old).await;
    ping(&mut legacy(&f, &d, 1).await).await;
    drop(writer);
    for (peer, proof) in pending {
        ping(&mut next.finish(peer, proof).await).await;
    }
    d.shutdown_and_wait().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn original_removal_fences_both_sides_of_the_first_verdict() {
    for promoted in [false, true] {
        let f = Fixture::established(1);
        let d = identity_door(&f);
        let _account = install(&f, &d, Seed::Migration);
        assert!(d.ensure_started().await);
        let first = Device::first(&f);
        let mut old = first.connect(&d).await;
        let next = first.successor(&d, &f).await;
        let (mut peer, park, waiting) = controlled(&d, true, device(&[SPL])).await;
        if promoted {
            park.store(true, Ordering::Release);
            let _ = next.prove(&mut peer, ProofKind::Traffic).await;
            timeout(LIMIT, waiting.notified()).await.unwrap();
        }
        remove_original(&f, &d, &first, &next).await;
        if promoted {
            park.store(false, Ordering::Release);
            closed(&mut peer).await;
        }
        closed(&mut old).await;
        first.refused(&d, ProofKind::Traffic, 1).await;
        next.refused(&d, ProofKind::Traffic, 1).await;
        d.shutdown_and_wait().await;
    }
}

#[tokio::test]
async fn missing_conflicting_or_damaged_ledger_cannot_authorize_a_successor() {
    let f = Fixture::established(1);
    let d = identity_door(&f);
    let _account = install(&f, &d, Seed::Migration);
    assert!(d.ensure_started().await);
    let first = Device::first(&f);
    let mut old = first.connect(&d).await;
    let next = first.successor(&d, &f).await;
    let path = f.root.join("link/authorized_clients.json");
    let before = std::fs::read(&path).unwrap();
    let rows: Vec<serde_json::Value> = serde_json::from_slice(&before).unwrap();
    let mut conflicting = rows[0].clone();
    conflicting["fingerprint"] = serde_json::json!(next.cid);
    for damaged in [
        b"[]".to_vec(),
        b"{".to_vec(),
        serde_json::to_vec(&[&rows[0], &conflicting]).unwrap(),
        serde_json::to_vec(&[&conflicting]).unwrap(),
    ] {
        std::fs::write(&path, &damaged).unwrap();
        if damaged == b"[]" {
            // A valid empty authorization list retires the live carrier
            // at the next refresh. Only the later reconnect can prove
            // the failed promotions left the original generation active.
            let mut watch = active_config(&d).authorization.clone();
            drop(timeout(LIMIT,watch.wait_for(|value|matches!(value.as_read(),AuthorizedClientsRead::Present(entries) if entries.is_empty()))).await.unwrap().unwrap());
            closed(&mut old).await;
        }
        next.refused(&d, ProofKind::Traffic, 3).await;
        assert!(std::fs::read(&path).unwrap() == damaged);
    }
    std::fs::write(&path, &before).unwrap();
    let mut watch = active_config(&d).authorization.clone();
    drop(timeout(LIMIT,watch.wait_for(|value|matches!(value.as_read(),AuthorizedClientsRead::Present(entries) if entries.iter().any(|e|e.fingerprint==first.cid)))).await.unwrap().unwrap());
    ping(&mut first.connect(&d).await).await;
    ping(&mut next.connect(&d).await).await;
    d.shutdown_and_wait().await;
}

async fn remove_original(f: &Fixture, d: &Arc<DoorLifecycle>, first: &Device, current: &Device) {
    let path = format!("/app/link/api/clients/{}", first.cid);
    assert_eq!(owner_remove(f, d, &path, "", "DELETE").await, 200);
    let bytes = std::fs::read(f.root.join("link/authorized_clients.json")).unwrap();
    let rows: Vec<serde_json::Value> = serde_json::from_slice(&bytes).unwrap();
    assert!(
        !rows
            .iter()
            .any(|r| r["fingerprint"] == current.cid || r["fingerprint"] == first.cid)
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn successor_waits_for_interrupted_transfer_and_final_cleanup() {
    let f = Fixture::established(3);
    let d = removal_door(&f);
    let host = desktop::attach(&f, &d);
    assert!(d.ensure_started().await);
    let caller = Device::first(&f);
    let choose = async || {
        let mut peer = open(&d).await;
        let pending = submit(&mut peer, ID, ProofKind::Traffic, false).await;
        verdict(&mut peer, pending, 0).await;
        peer
    };
    let mut peer = choose().await;
    let successor = caller.successor(&d, &f).await;
    let old = target(&f, 1);
    let mut control = legacy(&f, &d, 2).await;
    ping(&mut control).await;
    let path = f.root.join("link/authorized_clients.json");
    let mut rows: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    let sibling = rows
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|r| r["fingerprint"] == target(&f, 2))
        .unwrap();
    sibling["unknown"] = json!({"future":41});
    let before = sibling.clone();
    std::fs::write(&path, rows.to_string()).unwrap();
    let stream = interrupt_transfer(&f, &d, &old, &caller.cid, true);
    let decision = f
        .root
        .join("link/device-migrations/decisions/123e4567-e89b-42d3-a456-426614174090.json");
    let exact = std::fs::read(&decision).unwrap();
    let frozen: serde_json::Value = serde_json::from_slice(&exact).unwrap();
    std::fs::remove_file(&decision).unwrap();
    successor.refused(&d, ProofKind::Traffic, 3).await;
    std::fs::write(&decision, exact).unwrap();
    successor.refused(&d, ProofKind::Traffic, 3).await;
    ping(&mut control).await;
    let writer = {
        let (lease, _) = d
            .loopback_carriers
            .live()
            .generation(publication::admission::Identity {
                id: [22; 16],
                cid: spl_core::ca::sha256(f.client_der(1)),
            })
            .unwrap();
        lease.work().writer().unwrap()
    };
    std::fs::create_dir_all(f.root.join("health")).unwrap();
    let notices = f.root.join("health/owner-notices.json");
    std::fs::write(&notices, b"{").unwrap();
    choose_device(&mut peer, &old).await;
    assert!(
        timeout(Duration::from_millis(100), peer.read_u8())
            .await
            .is_err()
    );
    ping(&mut control).await;
    drop(writer);
    choice_response(&mut peer, 503).await;
    assert!(AuthorizationLedger::new(&f.root).get(&old).is_none());
    let after: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    assert!(after.as_array().unwrap().contains(&before));
    successor.refused(&d, ProofKind::Traffic, 3).await;
    let key = solstone_core_ingest::ingest_rejected_notice_key(&old);
    let saved = json!({"version":1,"active":{(key):{"since":"t"},"other":{"since":"t"}}});
    std::fs::write(&notices, saved.to_string()).unwrap();
    let mut retry = choose().await;
    choose_device(&mut retry, &old).await;
    assert_eq!(choice_response(&mut retry, 200).await, frozen["response"]);
    let done: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&decision).unwrap()).unwrap();
    assert_eq!(done["checkpoint"], "complete");
    for name in ["caller_cid", "response", "continuity_plan"] {
        assert_eq!(done[name], frozen[name]);
    }
    let saved: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&notices).unwrap()).unwrap();
    assert_eq!(saved["active"], json!({"other":{"since":"t"}}));
    assert_eq!(
        solstone_core_segment::read_continuity(&f.root)
            .unwrap()
            .streams[&stream]
            .writers,
        [old, caller.cid.clone()]
    );
    let mut moved = open(&d).await;
    let pending = successor.prove(&mut moved, ProofKind::Traffic).await;
    let mut reply = [0; 34];
    timeout(LIMIT, moved.read_exact(&mut reply))
        .await
        .unwrap()
        .unwrap();
    assert!(pending.finish(&reply) == Outcome::Traffic(successor.id));
    ping(&mut control).await;
    d.shutdown_and_wait().await;
    host.boot().unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn pending_successor_survives_restart_during_transfer() {
    let f = Fixture::established(2);
    let d = identity_door(&f);
    let host = desktop::attach(&f, &d);
    assert!(d.ensure_started().await);
    let caller = Device::first(&f);
    drop(caller.connect(&d).await);
    let next = caller.successor(&d, &f).await;
    let old = target(&f, 1);
    interrupt_transfer(&f, &d, &old, &caller.cid, true);
    next.refused(&d, ProofKind::Traffic, 3).await;
    let file = f
        .root
        .join("link/device-migrations/decisions/123e4567-e89b-42d3-a456-426614174090.json");
    let read =
        || serde_json::from_slice::<serde_json::Value>(&std::fs::read(&file).unwrap()).unwrap();
    let prepared = read();
    assert_eq!(prepared["checkpoint"], "prepared");
    d.shutdown_and_wait().await;
    drop(d);
    let restarted = identity_door(&f);
    restarted.loopback_carriers.attach(host.boot().unwrap());
    assert!(restarted.ensure_started().await);
    let done = read();
    assert_eq!(done["checkpoint"], "complete");
    for name in ["caller_cid", "response", "continuity_plan"] {
        assert_eq!(done[name], prepared[name]);
    }
    assert!(AuthorizationLedger::new(&f.root).get(&old).is_none());
    drop(next.connect(&restarted).await);
    caller.refused(&restarted, ProofKind::Traffic, 1).await;
    restarted.shutdown_and_wait().await;
}

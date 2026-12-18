// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use spl_core::{
    frame::{FLAG_CLOSE, FLAG_DATA, FLAG_OPEN, Frame},
    migration::Migration,
};
use successor_tests::Device;

const PATH: &str = "/app/network/spl-migrate";

fn start(f: &Fixture) -> (Migration, [u8; 33]) {
    let jid = f.instance_id.replace('-', "");
    let jid = std::array::from_fn(|i| u8::from_str_radix(&jid[2 * i..2 * i + 2], 16).unwrap());
    Migration::start(jid, spl_core::ca::sha256(f.client_der(0)), [37; 32])
}

async fn send(peer: &mut Client, method: &str, path: &str, body: &[u8]) {
    let wire = spl_core::http::build_request(method, path, &[], body);
    for frame in [
        Frame::new(1, FLAG_OPEN | FLAG_DATA, wire),
        Frame::new(1, FLAG_CLOSE, vec![]),
    ] {
        peer.write_all(&frame.encode().unwrap()).await.unwrap();
    }
    peer.flush().await.unwrap();
}

async fn migrated(f: &Fixture, d: &DoorLifecycle) -> (Device, Client) {
    let mut peer = legacy(f, d, 0).await;
    let (attempt, wire) = start(f);
    send(&mut peer, "POST", PATH, &wire).await;
    let response = binary_response(&mut peer, 200).await;
    let (id, parents) = attempt
        .accept(&response, |label, context| {
            peer.get_ref()
                .1
                .export_keying_material([0; 32], label, Some(context))
                .ok()
        })
        .unwrap();
    (
        Device {
            id,
            parents,
            cid: target(f, 0),
        },
        peer,
    )
}

fn pending(service: &linked::Service, f: &Fixture, id: [u8; 16], live: bool) {
    let cid = spl_core::ca::sha256(f.client_der(0));
    service
        .files
        .with_lock(|s| {
            publication::inspect(s, now(), |home, t| {
                assert!(home.permits_legacy(cid));
                assert_eq!(
                    matches!(
                        home.lookup(id, ProofKind::Traffic, t),
                        spl_core::proof::Lookup::Live { .. }
                    ),
                    live
                );
                Ok(())
            })
        })
        .unwrap()
        .unwrap()
}

#[tokio::test]
async fn only_an_opted_in_legacy_stream_can_publish_then_fresh_traffic_enforces() {
    let f = Fixture::established(2);
    let d = identity_door(&f);
    let _account = install(&f, &d, Seed::Empty);
    assert!(d.ensure_started().await);
    let service = d.loopback_carriers.proofs().unwrap();
    let mut disabled = legacy(&f, &d, 0).await;
    let (_, wire) = start(&f);
    send(&mut disabled, "POST", PATH, &wire).await;
    binary_response(&mut disabled, 404).await;
    let mut dialer = spl_core::frame::FrameDialer::default();
    assert_eq!(dialer.allocate(), 1);
    let response = timeout(
        LIMIT,
        get_over_carrier(&mut disabled, &mut Default::default(), &mut dialer, "/test"),
    )
    .await
    .unwrap();
    assert_eq!(response.status, 200);
    assert_eq!(response.body, b"ok");
    service.migration.enabled.store(true, Ordering::Release);
    let (first, mut other) = migrated(&f, &d).await;
    pending(&service, &f, first.id, true);
    for (method, path, data, status) in [
        ("POST", "/app/link/spl-migrate", &wire[..], 404),
        ("GET", PATH, &wire[..], 405),
        ("POST", "/app/network/spl-migrate?x", &wire[..], 400),
        ("POST", PATH, &wire[..32], 503),
        ("POST", PATH, &[0; 33][..], 503),
        ("POST", PATH, &[0; 34][..], 503),
    ] {
        let mut bad = legacy(&f, &d, 0).await;
        send(&mut bad, method, path, data).await;
        binary_response(&mut bad, status).await;
        pending(&service, &f, first.id, true);
    }
    let (second, mut last) = migrated(&f, &d).await;
    assert_ne!(first.id, second.id);
    first.refused(&d, ProofKind::Traffic, 2).await;
    pending(&service, &f, second.id, true);
    let mut sibling = legacy(&f, &d, 1).await;
    ping(&mut sibling).await;
    ping(&mut second.connect(&d).await).await;
    closed(&mut disabled).await;
    closed(&mut other).await;
    closed(&mut last).await;
    ping(&mut sibling).await;
    d.shutdown_and_wait().await;
}

#[tokio::test]
async fn publication_survives_lost_migrated_and_retry_supersedes_only_the_pending_handle() {
    let f = Fixture::established(2);
    let d = identity_door(&f);
    let _account = install(&f, &d, Seed::Empty);
    let service = d.loopback_carriers.proofs().unwrap();
    service.migration.enabled.store(true, Ordering::Release);
    assert!(d.ensure_started().await);
    let mut peer = legacy(&f, &d, 0).await;
    let (notify, ready) = tokio::sync::oneshot::channel();
    let (release, hold) = std::sync::mpsc::channel();
    *service.migration.after_save.lock().unwrap() = Some((notify, hold));
    send(&mut peer, "POST", PATH, &start(&f).1).await;
    let id = timeout(LIMIT, ready).await.unwrap().unwrap();
    drop(peer);
    drop(release);
    d.shutdown_and_wait().await;
    let d = identity_door(&f);
    let files = HomeFiles::open(&f.root, service.view.journal_id()).unwrap();
    let view = files
        .with_lock(|s| publication::start_view(s, now() + 86400).unwrap())
        .unwrap();
    let fresh = crate::door::removal::service(files, view);
    pending(&fresh, &f, id, true);
    fresh.migration.enabled.store(true, Ordering::Release);
    d.loopback_carriers.attach(fresh.clone());
    assert!(d.ensure_started().await);
    let (new, _) = migrated(&f, &d).await;
    assert_ne!(id, new.id);
    pending(&fresh, &f, id, false);
    ping(&mut new.connect(&d).await).await;
    d.shutdown_and_wait().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn queued_retry_cannot_replace_a_promoted_or_removed_generation() {
    for remove in [false, true] {
        let f = Fixture::established(2);
        let d = identity_door(&f);
        let _account = install(&f, &d, Seed::Empty);
        let service = d.loopback_carriers.proofs().unwrap();
        service.migration.enabled.store(true, Ordering::Release);
        assert!(d.ensure_started().await);
        let (device, mut original) = migrated(&f, &d).await;
        let mut queued = legacy(&f, &d, 0).await;
        let (notify, ready) = tokio::sync::oneshot::channel();
        let (release, hold) = std::sync::mpsc::channel();
        *service.migration.before_save.lock().unwrap() = Some((notify, hold));
        send(&mut queued, "POST", PATH, &start(&f).1).await;
        timeout(LIMIT, ready).await.unwrap().unwrap();
        if remove {
            let request = json!({"fingerprint":target(&f,0)}).to_string();
            assert_eq!(
                owner_remove(&f, &d, "/app/link/unpair", &request, "POST").await,
                200
            );
        } else {
            ping(&mut device.connect(&d).await).await;
        }
        let _ = release.send(());
        closed(&mut original).await;
        closed(&mut queued).await;
        if remove {
            device.refused(&d, ProofKind::Traffic, 1).await;
        } else {
            ping(&mut device.connect(&d).await).await;
        }
        ping(&mut legacy(&f, &d, 1).await).await;
        d.shutdown_and_wait().await;
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn reset_and_failed_replacement_keep_the_live_view_without_inspection() {
    let f = Fixture::established(2);
    let d = identity_door(&f);
    let _account = install(&f, &d, Seed::Empty);
    let service = d.loopback_carriers.proofs().unwrap();
    service.migration.enabled.store(true, Ordering::Release);
    assert!(d.ensure_started().await);
    let (first, _peer) = migrated(&f, &d).await;
    let mut reset = legacy(&f, &d, 0).await;
    let (notify, ready) = tokio::sync::oneshot::channel();
    let (release, hold) = std::sync::mpsc::channel();
    service.files.pause_after_migration_read(move || {
        notify.send(()).unwrap();
        hold.recv_timeout(LIMIT).unwrap();
    });
    send(&mut reset, "POST", PATH, &start(&f).1).await;
    timeout(LIMIT, ready).await.unwrap().unwrap();
    reset
        .write_all(
            &Frame::reset(1, spl_core::frame::RESET_CANCEL)
                .encode()
                .unwrap(),
        )
        .await
        .unwrap();
    ping(&mut reset).await;
    let _ = release.send(());
    let mut refused = legacy(&f, &d, 0).await;
    service.files.fail_next_write();
    send(&mut refused, "POST", PATH, &start(&f).1).await;
    binary_response(&mut refused, 503).await;
    ping(&mut legacy(&f, &d, 1).await).await;
    ping(&mut first.connect(&d).await).await;
    d.shutdown_and_wait().await;
}

#[tokio::test]
async fn incomplete_body_deadline_leaves_the_previous_handle_usable() {
    let f = Fixture::established(2);
    let d = identity_door(&f);
    let _account = install(&f, &d, Seed::Empty);
    let service = d.loopback_carriers.proofs().unwrap();
    service.migration.enabled.store(true, Ordering::Release);
    assert!(d.ensure_started().await);
    let (first, _peer) = migrated(&f, &d).await;
    let mut stalled = legacy(&f, &d, 0).await;
    let mut wire = spl_core::http::build_request("POST", PATH, &[], &start(&f).1);
    wire.pop();
    stalled
        .write_all(&Frame::new(1, FLAG_OPEN | FLAG_DATA, wire).encode().unwrap())
        .await
        .unwrap();
    stalled.flush().await.unwrap();
    // No CLOSE or final body byte. Wait for the handler deadline itself.
    let mut response = spl_core::mux::ResponseAssembler::new(1);
    timeout(Duration::from_secs(15), async {
        let mut buffer = [0; 8192];
        while !response.is_closed() {
            let n = stalled.read(&mut buffer).await.unwrap();
            assert!(n > 0);
            response.feed(&buffer[..n]).unwrap();
        }
    })
    .await
    .unwrap();
    assert_eq!(response.into_response().unwrap().status, 503);
    ping(&mut first.connect(&d).await).await;
    d.shutdown_and_wait().await;
}

// A row keeps the id its journal had when it was paired. Journals paired
// before the id came from the certificate authority hold a random one.
fn pair_under_earlier_id(f: &Fixture, index: usize) -> Vec<u8> {
    let path = f.root.join("link/authorized_clients.json");
    let mut rows: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    let row = rows
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|row| row["fingerprint"] == target(f, index))
        .unwrap();
    row["instance_id"] = json!("00000000-0000-4000-8000-000000000001");
    let bytes = serde_json::to_vec_pretty(&rows).unwrap();
    std::fs::write(&path, &bytes).unwrap();
    private_ledger(f);
    bytes
}

#[tokio::test]
async fn one_row_under_an_earlier_id_never_withholds_the_door_or_gains_an_upgrade() {
    let f = Fixture::established(2);
    for path in [&f.root, &f.root.join("link")] {
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o700)).unwrap();
    }
    let rows = pair_under_earlier_id(&f, 1);
    let ledger = f.root.join("link/authorized_clients.json");
    let state = f.root.join("link/spl2.json");
    let jid = f.instance_id.replace('-', "");
    let jid = std::array::from_fn(|i| u8::from_str_radix(&jid[2 * i..2 * i + 2], 16).unwrap());
    for restarted in [false, true] {
        assert_eq!(state.exists(), restarted);
        let d = removal_door(&f);
        d.loopback_carriers.enable_managed();
        assert!(d.ensure_started().await, "restarted: {restarted}");
        ping(&mut legacy(&f, &d, 0).await).await;
        // Its certificate still comes from this journal, so it connects as before.
        ping(&mut legacy(&f, &d, 1).await).await;

        let service = d.loopback_carriers.proofs().unwrap();
        service.migration.enabled.store(true, Ordering::Release);
        for (index, status) in [(1, 503), (0, 200)] {
            let cid = spl_core::ca::sha256(f.client_der(index));
            let (_, wire) = Migration::start(jid, cid, [37; 32]);
            let mut peer = legacy(&f, &d, index).await;
            send(&mut peer, "POST", PATH, &wire).await;
            binary_response(&mut peer, status).await;
        }
        let mut peer = legacy(&f, &d, 1).await;
        delete_device(&mut peer, &target(&f, 0)).await;
        choice_response(&mut peer, 503).await;
        assert_eq!(std::fs::read(&ledger).unwrap(), rows);
        d.shutdown_and_wait().await;
    }

    let d = removal_door(&f);
    d.loopback_carriers.enable_managed();
    assert!(d.ensure_started().await);
    let request = json!({"fingerprint":target(&f, 1)}).to_string();
    assert_eq!(
        owner_remove(&f, &d, "/app/link/unpair", &request, "POST").await,
        200
    );
    let mut left = AuthorizationLedger::new(&f.root);
    assert!(left.get(&target(&f, 0)).is_some());
    assert!(left.get(&target(&f, 1)).is_none());
    let mut removed = legacy(&f, &d, 1).await;
    let refused = timeout(LIMIT, removed.read(&mut [0; 1])).await.unwrap();
    assert!(refused.is_err(), "{refused:?}");
    ping(&mut legacy(&f, &d, 0).await).await;
    d.shutdown_and_wait().await;
}

#[tokio::test]
async fn a_shared_link_folder_from_an_older_install_opens_private() {
    let f = Fixture::established(1);
    let link = f.root.join("link");
    std::fs::set_permissions(&f.root, std::fs::Permissions::from_mode(0o700)).unwrap();
    std::fs::set_permissions(&link, std::fs::Permissions::from_mode(0o775)).unwrap();
    private_ledger(&f);
    let d = identity_door(&f);
    d.loopback_carriers.enable_managed();
    assert!(d.ensure_started().await);
    ping(&mut legacy(&f, &d, 0).await).await;
    let mode = std::fs::metadata(&link).unwrap().permissions().mode();
    assert_eq!(mode & 0o022, 0);
    d.shutdown_and_wait().await;
}

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::fs::{self, File, OpenOptions};
use std::net::Ipv4Addr;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode, header};
use nix::sys::stat::Mode;
use nix::unistd::mkfifo;
use serde_json::{Value, json};
use solstone_core_convey_http::identity::{AccessBasis, Carrier, LinkedDeviceCid};
use solstone_core_convey_shell::authorization_gate::{
    AuthorizationGateReadProbe, authorized_router, authorized_router_with_read_probe,
};
use solstone_core_convey_shell::{
    ConveyServeOptions, DoorOutcome, bind_with_authorization, router,
};
use solstone_core_sol_link::DeviceDoorAuthorization;
use solstone_core_sol_link::ledger::{AuthorizationLedger, AuthorizedClientsRead};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::sync::watch;
use tower::ServiceExt;

use crate::door_support::{Fixture, get_over_carrier};
use crate::warn_capture;

fn linked_device(fixture: &Fixture, index: usize) -> AccessBasis {
    let cid = format!(
        "sha256:{}",
        spl_core::ca::sha256_hex(fixture.client_der(index))
    );
    AccessBasis::LinkedDevice {
        carrier: Carrier::Direct,
        cid: LinkedDeviceCid::try_from(cid.as_str()).expect("fixture CID"),
        leaf_spki: vec![0x30, 0x00],
    }
}

fn unlisted_linked_device() -> AccessBasis {
    AccessBasis::LinkedDevice {
        carrier: Carrier::Direct,
        cid: LinkedDeviceCid::try_from(
            "sha256:0000000000000000000000000000000000000000000000000000000000000000",
        )
        .expect("syntactically valid unlisted CID"),
        leaf_spki: vec![0x30, 0x00],
    }
}

fn posture(fixture: &Fixture) -> DeviceDoorAuthorization {
    DeviceDoorAuthorization::from(AuthorizationLedger::new(&fixture.root).read_state())
}

async fn request_bytes(
    app: axum::Router,
    path: &str,
    basis: Option<AccessBasis>,
) -> (StatusCode, Vec<u8>) {
    let mut request = Request::get(path)
        .body(Body::empty())
        .expect("request builds");
    if let Some(basis) = basis {
        request.extensions_mut().insert(basis);
    }
    let response = app.oneshot(request).await.expect("router responds");
    let status = response.status();
    let body = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("response reads")
        .to_vec();
    (status, body)
}

async fn request(app: axum::Router, path: &str, basis: Option<AccessBasis>) -> (StatusCode, Value) {
    let (status, body) = request_bytes(app, path, basis).await;
    let json = serde_json::from_slice(&body).unwrap_or_else(|_| json!({}));
    (status, json)
}

fn revoked_body() -> Value {
    json!({
        "error": "that paired device couldn't be used because it was revoked.",
        "reason": "pl_revoked",
        "reason_code": "pl_revoked",
        "detail": "paired device revoked",
    })
}

/// A ledger that cannot be read revokes nobody: the device is told to retry, never that it
/// was revoked. The paired-device door makes the same split (46 versus 49).
fn unavailable_body() -> Value {
    #[cfg(target_os = "macos")]
    let error = "your journal couldn't check which devices are paired with it. if this keeps happening, open the admin terminal from the journal app's journal menu on the mac your journal runs on, and run `solstone journal doctor --verbose`.";
    #[cfg(not(target_os = "macos"))]
    let error = "your journal couldn't check which devices are paired with it. if this keeps happening, run `solstone journal doctor --verbose` on the computer your journal runs on.";
    json!({
        "error": error,
        "reason": "service_busy",
        "reason_code": "service_busy",
        "detail": "paired device authorization unavailable",
    })
}

fn authorization_path(fixture: &Fixture) -> PathBuf {
    fixture.root.join("link/authorized_clients.json")
}

fn remove_authorization_path(path: &Path) {
    match fs::metadata(path) {
        Ok(metadata) if metadata.is_dir() => {
            fs::remove_dir(path).expect("authorization directory removes")
        }
        Ok(_) => fs::remove_file(path).expect("authorization file removes"),
        Err(_) => {}
    }
}

#[derive(Clone, Copy)]
enum DiskPosture {
    Present,
    Missing,
    Unreadable,
    Malformed,
}

fn induce_posture(fixture: &Fixture, posture: DiskPosture) {
    match posture {
        DiskPosture::Present => fixture.warm_authorization_to_present(),
        DiskPosture::Missing => remove_authorization_path(&authorization_path(fixture)),
        DiskPosture::Unreadable => {
            fixture.warm_authorization_to_present();
            fixture.induce_unreadable_authorization();
        }
        DiskPosture::Malformed => {
            fixture.warm_authorization_to_present();
            fixture.induce_malformed_authorization();
        }
    }
}

/// Keeps both FIFO ends open so a blocking `fs::read` cannot observe EOF.
struct BlockingAuthorizationFifo {
    path: PathBuf,
    drain: Option<File>,
}

impl BlockingAuthorizationFifo {
    fn replace(path: PathBuf) -> Self {
        remove_authorization_path(&path);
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

fn door_port(outcome: &DoorOutcome) -> u16 {
    match outcome {
        DoorOutcome::Bound(address) => address.port(),
        other => panic!("door did not bind: {other:?}"),
    }
}

async fn live_carrier(
    fixture: &Fixture,
    port: u16,
) -> tokio_rustls::client::TlsStream<tokio::net::TcpStream> {
    let tcp = tokio::net::TcpStream::connect((Ipv4Addr::LOCALHOST, port))
        .await
        .expect("TCP carrier");
    tokio_rustls::TlsConnector::from(Arc::new(fixture.client_config(0)))
        .connect(
            rustls::pki_types::ServerName::try_from("spl.local").expect("server name"),
            tcp,
        )
        .await
        .expect("mTLS carrier")
}

#[tokio::test]
async fn ac1_disk_revocation_wins_over_stale_present_channel_and_ac2_disk_present_wins() {
    let fixture = Fixture::established(1);
    let listed = linked_device(&fixture, 0);
    let (sender, receiver) = watch::channel(posture(&fixture));
    let app = authorized_router(fixture.root.clone(), receiver).into_inner();

    assert!(fixture.remove_authorization(0).authorized_removed);
    let (status, body) = request(app.clone(), "/api/system/status", Some(listed.clone())).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(body, revoked_body());

    fixture.warm_authorization_to_present();
    sender.send_replace(DeviceDoorAuthorization::from(
        AuthorizedClientsRead::Unreadable,
    ));
    let (status, _) = request(app, "/api/system/status", Some(listed)).await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn local_network_status_refuses_a_revoked_device() {
    let fixture = Fixture::established(1);
    let listed = linked_device(&fixture, 0);
    let (_, receiver) = watch::channel(posture(&fixture));
    let app = authorized_router(fixture.root.clone(), receiver).into_inner();
    assert!(fixture.remove_authorization(0).authorized_removed);
    for path in [
        "/app/network/api/local-network",
        "/app/link/api/local-network",
    ] {
        let (status, body) = request(app.clone(), path, Some(listed.clone())).await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        assert_eq!(body, revoked_body());
    }
}

#[tokio::test]
async fn ac3_authorization_postures_refuse_except_for_a_listed_device() {
    let fixture = Fixture::established(1);
    let listed = linked_device(&fixture, 0);
    let (_, receiver) = watch::channel(DeviceDoorAuthorization::from(
        AuthorizedClientsRead::Missing,
    ));
    let app = authorized_router(fixture.root.clone(), receiver).into_inner();

    for (posture, expected_status, expected_body) in [
        (DiskPosture::Missing, StatusCode::FORBIDDEN, revoked_body()),
        (
            DiskPosture::Unreadable,
            StatusCode::SERVICE_UNAVAILABLE,
            unavailable_body(),
        ),
        (
            DiskPosture::Malformed,
            StatusCode::SERVICE_UNAVAILABLE,
            unavailable_body(),
        ),
    ] {
        induce_posture(&fixture, posture);
        let (status, body) = request(app.clone(), "/api/system/status", Some(listed.clone())).await;
        assert_eq!(status, expected_status);
        assert_eq!(body, expected_body);
    }

    induce_posture(&fixture, DiskPosture::Present);
    let (status, _) = request(app, "/api/system/status", Some(listed)).await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn ac4_localhost_passes_and_unlisted_linked_device_refuses() {
    let fixture = Fixture::established(1);
    let (_, receiver) = watch::channel(posture(&fixture));
    let app = authorized_router(fixture.root.clone(), receiver).into_inner();

    let (localhost_status, _) = request(
        app.clone(),
        "/api/system/status",
        Some(AccessBasis::Localhost),
    )
    .await;
    assert_eq!(localhost_status, StatusCode::OK);

    let (linked_status, body) =
        request(app, "/api/system/status", Some(unlisted_linked_device())).await;
    assert_eq!(linked_status, StatusCode::FORBIDDEN);
    assert_eq!(body, revoked_body());
}

#[tokio::test]
async fn ac5_missing_access_basis_refuses_before_the_route() {
    let fixture = Fixture::established(1);
    let (_, receiver) = watch::channel(posture(&fixture));
    let (status, body) = request(
        authorized_router(fixture.root.clone(), receiver).into_inner(),
        "/api/system/status",
        None,
    )
    .await;

    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(body, revoked_body());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ac6_gate_rejects_non_regular_ledger_without_blocking() {
    let fixture = Fixture::established(1);
    let listed = linked_device(&fixture, 0);
    let (_, receiver) = watch::channel(DeviceDoorAuthorization::from(
        AuthorizedClientsRead::Missing,
    ));
    let app = authorized_router(fixture.root.clone(), receiver).into_inner();
    let path = authorization_path(&fixture);

    let _warn_capture = warn_capture::install_and_clear();
    log::warn!("authorization-gate warn capture control");
    assert!(warn_capture::contains("warn capture control"));

    warn_capture::clear();
    let (status, _) = request(app.clone(), "/api/system/status", Some(listed.clone())).await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        !warn_capture::contains("authorization read timed out"),
        "normal ledger read must not emit the timeout warning"
    );

    induce_posture(&fixture, DiskPosture::Unreadable);
    let (_, expected_body) =
        request_bytes(app.clone(), "/api/system/status", Some(listed.clone())).await;
    assert_eq!(
        serde_json::from_slice::<Value>(&expected_body).expect("unavailable baseline JSON"),
        unavailable_body()
    );
    fixture.warm_authorization_to_present();

    warn_capture::clear();
    let started = Instant::now();
    let (status, body) = {
        let _fifo = BlockingAuthorizationFifo::replace(path.clone());
        request_bytes(app, "/api/system/status", Some(listed)).await
    };
    assert!(
        started.elapsed() < Duration::from_secs(1),
        "non-regular ledger must be rejected before it can block"
    );
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(
        body, expected_body,
        "non-regular ledger refusal body is byte-identical"
    );
    assert!(
        !warn_capture::contains("authorization read timed out"),
        "rejection happens before the timeout path"
    );
}

#[tokio::test]
async fn ac7_gate_reads_every_matched_request_without_posture_memoization() {
    let fixture = Fixture::established(1);
    let listed = linked_device(&fixture, 0);
    let (_, receiver) = watch::channel(DeviceDoorAuthorization::from(
        AuthorizedClientsRead::Missing,
    ));
    let reads = AuthorizationGateReadProbe::new();
    let app = authorized_router_with_read_probe(fixture.root.clone(), receiver, reads.clone())
        .into_inner();

    for (posture, expected) in [
        (DiskPosture::Present, StatusCode::OK),
        (DiskPosture::Missing, StatusCode::FORBIDDEN),
        (DiskPosture::Unreadable, StatusCode::SERVICE_UNAVAILABLE),
        (DiskPosture::Malformed, StatusCode::SERVICE_UNAVAILABLE),
    ] {
        induce_posture(&fixture, posture);
        let before = reads.reads();
        for _ in 0..2 {
            let (status, _) =
                request(app.clone(), "/api/system/status", Some(listed.clone())).await;
            assert_eq!(status, expected);
        }
        assert_eq!(reads.reads() - before, 2);
    }
}

#[tokio::test]
async fn ac7_only_boot_assets_are_exempt() {
    let fixture = Fixture::established(1);
    induce_posture(&fixture, DiskPosture::Missing);
    let (_, receiver) = watch::channel(posture(&fixture));
    let app = authorized_router(fixture.root.clone(), receiver).into_inner();

    for path in ["/favicon.ico", "/static/shell.html"] {
        let (status, _) = request(app.clone(), path, Some(linked_device(&fixture, 0))).await;
        assert_eq!(status, StatusCode::OK, "{path}");
    }
    // The front door is a page like the home view, not a boot asset.
    for path in ["/api/shell", "/", "/app/home/"] {
        let (status, body) = request(app.clone(), path, Some(linked_device(&fixture, 0))).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{path}");
        assert_eq!(body, revoked_body(), "{path}");
    }
}

#[tokio::test]
async fn ac8_unmatched_path_keeps_the_shell_fallback() {
    let fixture = Fixture::established(1);
    induce_posture(&fixture, DiskPosture::Missing);
    let (_, receiver) = watch::channel(posture(&fixture));
    let (status, _) = request(
        authorized_router(fixture.root.clone(), receiver).into_inner(),
        "/no-such-route",
        Some(linked_device(&fixture, 0)),
    )
    .await;

    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn ac9_refusal_body_has_the_reference_shape() {
    for (disk, expected_status, expected_body) in [
        (DiskPosture::Missing, StatusCode::FORBIDDEN, revoked_body()),
        (
            DiskPosture::Malformed,
            StatusCode::SERVICE_UNAVAILABLE,
            unavailable_body(),
        ),
    ] {
        let fixture = Fixture::established(1);
        induce_posture(&fixture, disk);
        let (_, receiver) = watch::channel(posture(&fixture));
        let (status, body) = request(
            authorized_router(fixture.root.clone(), receiver).into_inner(),
            "/api/system/status",
            Some(linked_device(&fixture, 0)),
        )
        .await;

        assert_eq!(status, expected_status);
        assert_eq!(body, expected_body);
        assert_eq!(body.as_object().expect("object").len(), 4);
    }
}

#[tokio::test]
async fn ac12_every_composed_shell_route_is_gated() {
    let fixture = Fixture::established(1);
    induce_posture(&fixture, DiskPosture::Unreadable);
    let (_, receiver) = watch::channel(posture(&fixture));
    let (status, body) = request(
        authorized_router(fixture.root.clone(), receiver).into_inner(),
        "/app/speakers/api/state",
        Some(linked_device(&fixture, 0)),
    )
    .await;

    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body, unavailable_body());
}

#[tokio::test]
async fn ac14_authorization_refusal_precedes_a_corrupt_session_response() {
    let fixture = Fixture::established(1);
    fs::write(fixture.root.join("config/journal.json"), b"{bad").expect("corrupt config");
    induce_posture(&fixture, DiskPosture::Missing);
    let (_, receiver) = watch::channel(posture(&fixture));
    let (status, body) = request(
        authorized_router(fixture.root.clone(), receiver).into_inner(),
        "/api/system/status",
        Some(linked_device(&fixture, 0)),
    )
    .await;

    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(body, revoked_body());
}

#[tokio::test]
async fn ac17_route_layer_gates_a_405_without_converting_a_strict_slash_404() {
    let fixture = Fixture::established(1);
    induce_posture(&fixture, DiskPosture::Missing);
    let (_, receiver) = watch::channel(posture(&fixture));
    let app = authorized_router(fixture.root.clone(), receiver).into_inner();
    let mut method_mismatch = Request::post("/api/system/status")
        .body(Body::empty())
        .expect("request builds");
    method_mismatch
        .extensions_mut()
        .insert(linked_device(&fixture, 0));
    assert_eq!(
        app.clone()
            .oneshot(method_mismatch)
            .await
            .expect("router responds")
            .status(),
        StatusCode::FORBIDDEN,
    );

    let (status, _) = request(app, "/api/system/status/", Some(linked_device(&fixture, 0))).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn ac1_unreadable_answers_unavailable_on_an_open_carrier_then_ac2_revocation_closes_it() {
    let fixture = Fixture::established(1);
    let (authorization_sender, authorization_receiver) = watch::channel(posture(&fixture));
    // The gate reads the ledger per request, so a separately built router is an
    // equivalent in-process view of the same on-disk authorization state.
    let app =
        authorized_router(fixture.root.clone(), authorization_sender.subscribe()).into_inner();
    let door_router = authorized_router(fixture.root.clone(), authorization_receiver);
    let mut handle = bind_with_authorization(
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
        door_router,
        authorization_sender,
    )
    .await
    .expect("serve");
    let mut carrier = live_carrier(&fixture, door_port(handle.door_outcome())).await;
    let mut decoder = spl_core::frame::FrameDecoder::new();
    let mut dialer = spl_core::frame::FrameDialer::default();
    let path = "/api/system/status";

    let initial = get_over_carrier(&mut carrier, &mut decoder, &mut dialer, path).await;
    assert_eq!(initial.status, 200, "listed device opens the carrier");

    let authorization_path = authorization_path(&fixture);
    fixture.induce_unreadable_authorization();
    let refused = tokio::time::timeout(Duration::from_secs(3), async {
        loop {
            let response = get_over_carrier(&mut carrier, &mut decoder, &mut dialer, path).await;
            if response.status == 503 {
                return response;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    })
    .await
    .expect("unreadable posture reaches the shared authorization gate");
    assert_eq!(
        serde_json::from_slice::<Value>(&refused.body).expect("503 body JSON"),
        unavailable_body()
    );

    tokio::time::sleep(Duration::from_millis(700)).await;
    let held = get_over_carrier(&mut carrier, &mut decoder, &mut dialer, path).await;
    assert_eq!(held.status, 503, "unreadable posture keeps carrier open");
    assert_eq!(
        serde_json::from_slice::<Value>(&held.body).expect("503 body JSON"),
        unavailable_body()
    );

    fs::remove_dir(&authorization_path).expect("unreadable directory removes");
    fs::write(&authorization_path, b"[]").expect("explicit revocation writes");
    let closed = tokio::time::timeout(Duration::from_secs(3), async {
        let mut buffer = [0_u8; 1024];
        loop {
            match carrier.read(&mut buffer).await {
                Ok(0) | Err(_) => break,
                Ok(_) => continue,
            }
        }
    })
    .await;
    assert!(
        closed.is_ok(),
        "carrier did not close after definite authorization absence"
    );

    // AC12b: this is a fresh request after the publisher is stopped, so recovery
    // proves the gate itself has no remembered unreadable posture.
    handle.stop_authorization_refresh().await;
    fixture.warm_authorization_to_present();
    fixture.induce_unreadable_authorization();
    let (status, body) = request(
        app.clone(),
        "/api/system/status",
        Some(linked_device(&fixture, 0)),
    )
    .await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body, unavailable_body());

    fixture.warm_authorization_to_present();
    let recovered = tokio::time::timeout(
        Duration::from_secs(2),
        request(app, "/api/system/status", Some(linked_device(&fixture, 0))),
    )
    .await
    .expect("valid ledger recovers promptly");
    assert_eq!(recovered.0, StatusCode::OK);
    handle.shutdown();
}

#[tokio::test]
async fn about_facts_use_the_production_authorization_and_pairing_layers() {
    let fixture = Fixture::established(1);
    let (_, receiver) = watch::channel(posture(&fixture));
    let app = authorized_router(fixture.root.clone(), receiver).into_inner();
    let listed = linked_device(&fixture, 0);
    let AccessBasis::LinkedDevice { cid, .. } = listed.clone() else {
        panic!("linked basis")
    };
    for basis in [
        listed.clone(),
        AccessBasis::LinkedDevice {
            carrier: Carrier::ViaSpl,
            cid,
            leaf_spki: vec![0x30, 0x00],
        },
        AccessBasis::Localhost,
    ] {
        let (status, value) = request(app.clone(), "/api/system/about", Some(basis)).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(value["protocol_version"], 1);
        assert!(value["about"].as_str().unwrap().starts_with("journal "));
        let mut keys = value
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect::<Vec<_>>();
        keys.sort();
        // build is allowed only for a real Apple bundle; test binary has none.
        assert_eq!(
            keys,
            [
                "about",
                "arch",
                "os",
                "os_version",
                "protocol_version",
                "version"
            ]
        );
    }
    for basis in [
        None,
        Some(unlisted_linked_device()),
        Some(AccessBasis::PairingPeer {
            carrier: Carrier::Direct,
        }),
        Some(AccessBasis::PairingPeer {
            carrier: Carrier::ViaSpl,
        }),
    ] {
        let (status, _) = request(app.clone(), "/api/system/about", basis).await;
        assert_eq!(status, StatusCode::FORBIDDEN);
    }
    for disk in [DiskPosture::Unreadable, DiskPosture::Malformed] {
        induce_posture(&fixture, disk);
        let (status, value) = request(app.clone(), "/api/system/about", Some(listed.clone())).await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(value, unavailable_body());
    }
    induce_posture(&fixture, DiskPosture::Missing);
    let (status, value) = request(app, "/api/system/about", Some(listed)).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(value, revoked_body());
}

/// Home's getting-started card reads setup progress through first minutes, the
/// one route a linked device can reach; `/init/api/state` stays local-only.
#[tokio::test]
async fn first_minutes_serves_setup_progress_to_a_linked_device_and_not_a_pairing_peer() {
    let fixture = Fixture::established(1);
    let now_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock")
        .as_millis() as i64;
    fs::write(
        fixture.root.join("config/journal.json"),
        json!({
            "setup": {"completed_at": now_ms, "thinking_choice": "byo"},
            "transcribe": {"language": "sv"}
        })
        .to_string(),
    )
    .expect("open-window config");
    // `/init/api/state` reads the mark from the committed identity bundle.
    fs::write(
        fixture.root.join("link/ca/state.json"),
        json!({"instance_id": fixture.instance_id, "home_label": "test home", "locked_at": 1})
            .to_string(),
    )
    .expect("committed identity state");
    // Only speech has a live installer. Its progress takes precedence even
    // on a Mac with a verified speech model in the user's home directory.
    fs::create_dir_all(fixture.root.join("health/providers")).expect("providers directory");
    let _speech_lease = solstone_core_local::install::lease::acquire(&fixture.root, "parakeet")
        .expect("speech lease")
        .expect("uncontested fixture");
    let record = |provider: &str| {
        json!({
            "schema_version": 1,
            "provider": provider,
            "revision": 3,
            "install_state": "downloading",
            "attempt_id": format!("{provider}-attempt"),
            "target_fingerprint_json": null,
            "target_fingerprint_sha256": null,
            "started_at": null,
            "last_transition_at": null,
            "last_progress_at": null,
            "completed_at": null,
            "progress_bytes_received": 512,
            "progress_bytes_total": 2048,
            "install_error": null,
            "error_code": null,
            "owner": null,
        })
        .to_string()
    };
    fs::write(
        fixture.root.join("health/providers/local.json"),
        record("local"),
    )
    .expect("thinking record");
    fs::write(
        fixture.root.join("health/providers/parakeet.json"),
        record("parakeet"),
    )
    .expect("speech record");

    let (_, receiver) = watch::channel(posture(&fixture));
    let app = authorized_router(fixture.root.clone(), receiver).into_inner();
    let listed = linked_device(&fixture, 0);

    let (status, local_state) =
        request(app.clone(), "/init/api/state", Some(AccessBasis::Localhost)).await;
    assert_eq!(status, StatusCode::OK, "{local_state}");
    let (status, _) = request(app.clone(), "/init/api/state", Some(listed.clone())).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "init state stays local-only");

    for (basis, actions) in [(AccessBasis::Localhost, true), (listed, false)] {
        let (status, body) = request(
            app.clone(),
            "/app/home/api/first-minutes",
            Some(basis.clone()),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{basis:?}: {body}");
        assert_eq!(body["window_open"], true, "{basis:?}");
        let setup = &body["setup"];
        assert_eq!(setup["downloads"], local_state["downloads"], "{basis:?}");
        assert_eq!(
            setup["thinking"]["capability"], local_state["thinking"]["capability"],
            "{basis:?}"
        );
        assert_eq!(
            setup["thinking"]["choice"], local_state["thinking"]["choice"],
            "{basis:?}"
        );
        assert_eq!(setup["thinking"]["choice"], "byo");
        assert_eq!(setup["actions"], actions, "{basis:?}");
        // No setup or mark data beyond progress and the saved choice.
        let mut keys = setup
            .as_object()
            .unwrap()
            .keys()
            .cloned()
            .collect::<Vec<_>>();
        keys.sort();
        assert_eq!(keys, ["actions", "downloads", "thinking"]);
    }
    assert_eq!(local_state["downloads"]["thinking"]["state"], "error");
    assert_eq!(
        local_state["downloads"]["thinking"]["error"]["code"],
        "install_interrupted"
    );
    let speech = &local_state["downloads"]["speech"];
    assert_eq!(speech["state"], "downloading");
    assert_eq!(speech["bytes_done"], 512);
    assert_eq!(speech["bytes_total"], 2048);

    for carrier in [Carrier::Direct, Carrier::ViaSpl] {
        let (status, body) = request(
            app.clone(),
            "/app/home/api/first-minutes",
            Some(AccessBasis::PairingPeer { carrier }),
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{body}");
        assert!(body.get("setup").is_none());
    }
}

const CHANGE_NAME: &str = "00112233445566778899aabbccddeeff";

/// A route that counts how often it is carried out, beside the real ones.
fn counted(root: &Path) -> (axum::Router, Arc<AtomicUsize>) {
    let made = Arc::new(AtomicUsize::new(0));
    let count = Arc::clone(&made);
    let add = axum::routing::post(move || async move {
        count.fetch_add(1, Ordering::SeqCst);
        StatusCode::NO_CONTENT
    });
    (router(root.to_path_buf()).route("/__test/add", add), made)
}

async fn send_change(app: &axum::Router, path: &str, basis: AccessBasis) -> (StatusCode, bool) {
    let request = Request::post(path)
        .header("x-solstone-change", CHANGE_NAME)
        .extension(basis)
        .body(Body::empty())
        .expect("request builds");
    let response = app.clone().oneshot(request).await.expect("router responds");
    let taken = response
        .headers()
        .get(header::CONTENT_TYPE)
        .is_some_and(|kind| kind == "application/json; solstone-change=taken");
    (response.status(), taken)
}

#[tokio::test]
async fn a_device_makes_a_repeated_change_once_and_one_turned_away_keeps_its_name_free() {
    let fixture = Fixture::established(1);
    let (sender, authorization) = watch::channel(posture(&fixture));
    let (routes, made) = counted(&fixture.root);
    let app = solstone_core_convey_shell::authorization_gate::authorized_router_with_router(
        routes,
        fixture.root.clone(),
        authorization,
    )
    .into_inner();
    let device = || linked_device(&fixture, 0);

    fixture.remove_authorization(0);
    sender.send_replace(posture(&fixture));
    for _ in 0..2 {
        let answer = send_change(&app, "/__test/add", device()).await;
        assert_eq!(answer, (StatusCode::FORBIDDEN, false));
    }
    assert_eq!(made.load(Ordering::SeqCst), 0);

    fixture.restore_authorization(0);
    sender.send_replace(posture(&fixture));
    let first = send_change(&app, "/__test/add", device()).await;
    assert_eq!(first, (StatusCode::NO_CONTENT, false), "the same name");
    let again = send_change(&app, "/__test/add", device()).await;
    assert_eq!(again, (StatusCode::INTERNAL_SERVER_ERROR, true));
    assert_eq!(made.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn a_change_refused_before_setup_is_done_has_its_name_taken() {
    // `session_gate` is inside the layer that takes names, so a copy of what it
    // refused hears that the outcome isn't known.
    let root = tempfile::tempdir().expect("journal root");
    let fixture = Fixture::established(1);
    let app = authorized_router_over(&fixture, router(root.path().to_path_buf()));
    let path = "/api/system/updates/retry";
    let device = || linked_device(&fixture, 0);
    let refused = send_change(&app, path, device()).await;
    assert_eq!(refused, (StatusCode::FOUND, false));
    let copy = send_change(&app, path, device()).await;
    assert_eq!(copy, (StatusCode::INTERNAL_SERVER_ERROR, true));
}

fn authorized_router_over(fixture: &Fixture, routes: axum::Router) -> axum::Router {
    let (_sender, authorization) = watch::channel(posture(fixture));
    solstone_core_convey_shell::authorization_gate::authorized_router_with_router(
        routes,
        fixture.root.clone(),
        authorization,
    )
    .into_inner()
}

async fn change_over(
    mut stream: impl tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin,
) -> String {
    let request = format!(
        "POST /__test/add HTTP/1.1\r\nhost: localhost\r\nx-solstone-change: {CHANGE_NAME}\r\ncontent-length: 0\r\nconnection: close\r\n\r\n"
    );
    stream
        .write_all(request.as_bytes())
        .await
        .expect("request writes");
    let mut response = String::new();
    stream
        .read_to_string(&mut response)
        .await
        .expect("response reads");
    response
}

#[tokio::test]
async fn the_local_port_and_the_owners_socket_make_a_repeated_change_once_between_them() {
    // The environment says where the socket is, and every test here shares that.
    // So this one runs again by itself, with a socket of its own.
    let Some(socket) = std::env::var_os("CHANGE_TEST_SOCKET") else {
        let place = tempfile::tempdir().expect("socket directory");
        // The journal makes the socket's own directory. It takes none that
        // others can open, as a temporary one often is.
        let socket = place.path().join("own").join("s");
        let ran = std::process::Command::new(std::env::current_exe().expect("test binary"))
            .args([
                "--exact",
                "authorization_gate::the_local_port_and_the_owners_socket_make_a_repeated_change_once_between_them",
            ])
            .env("CHANGE_TEST_SOCKET", &socket)
            .env(solstone_core_local_endpoint::SOCKET_ENV, &socket)
            .output()
            .expect("the test runs again");
        let said = String::from_utf8_lossy(&ran.stdout);
        assert!(ran.status.success() && said.contains("1 passed"), "{said}");
        return;
    };
    let fixture = Fixture::established(0);
    let (authorization_sender, authorization) = watch::channel(posture(&fixture));
    let (routes, made) = counted(&fixture.root);
    let handle = bind_with_authorization(
        ConveyServeOptions {
            journal_root: fixture.root.clone(),
            loopback_port: 0,
            door_port: 0,
            handshake_timeout: Duration::from_secs(2),
            stream_stall_timeout: Duration::from_secs(2),
            router: routes,
            carrier_loop_iterations: Arc::new(AtomicU64::new(0)),
            handshake_authorization_read_ticks: Arc::new(AtomicU64::new(0)),
        },
        authorized_router(fixture.root.clone(), authorization),
        authorization_sender,
    )
    .await
    .expect("serve");
    let address = handle.loopback_ipv4_addr();
    let over_port = || async {
        let stream = tokio::net::TcpStream::connect(address).await;
        change_over(stream.expect("loopback connects")).await
    };
    let over_socket = || async {
        let stream = tokio::net::UnixStream::connect(&socket).await;
        change_over(stream.expect("socket connects")).await
    };
    let (one, other) = tokio::join!(over_port(), over_port());
    for _ in 0..2 {
        let copy = over_socket().await;
        assert!(copy.starts_with("HTTP/1.1 500"), "{copy}");
    }
    let mut answers = [one, other];
    answers.sort();
    assert!(answers[0].starts_with("HTTP/1.1 204"), "{}", answers[0]);
    assert!(answers[1].starts_with("HTTP/1.1 500"), "{}", answers[1]);
    assert!(answers[1].contains("application/json; solstone-change=taken"));
    assert_eq!(made.load(Ordering::SeqCst), 1);
    handle.shutdown();
}

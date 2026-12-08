// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::fs;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

use serde_json::Value;
use sha2::{Digest, Sha256};
use solstone_core_origin::gate::{GateTarget, head_gate_targets, verify_targets};
use solstone_core_origin::mirror::{
    MULTIPART_THRESHOLD_BYTES, MirrorError, MirrorOutcome, MirrorTarget, PublishBackend,
    PublishMode, PublishRequest, UpstreamHostPolicy, UpstreamMetadataKind, UpstreamVerification,
    mirror_one, select_publish_mode,
};

struct LoopbackServer {
    base: String,
    accepted: Arc<AtomicU64>,
    request_lines: Arc<Mutex<Vec<String>>>,
    stop: Arc<AtomicBool>,
    addr: SocketAddr,
    handle: Option<JoinHandle<()>>,
}

impl LoopbackServer {
    fn accepted(&self) -> u64 {
        self.accepted.load(Ordering::Relaxed)
    }

    fn request_lines(&self) -> Vec<String> {
        self.request_lines.lock().unwrap().clone()
    }

    fn shutdown(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        let _ = TcpStream::connect(self.addr);
        if let Some(handle) = self.handle.take() {
            match handle.join() {
                Ok(()) => {}
                Err(payload) => std::panic::resume_unwind(payload),
            }
        }
    }
}

impl Drop for LoopbackServer {
    fn drop(&mut self) {
        self.shutdown();
    }
}

fn temp(name: &str) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let path = std::env::temp_dir().join(format!(
        "solstone-origin-{name}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&path).unwrap();
    path
}

fn sha256(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn origin_policy() -> UpstreamHostPolicy<'static> {
    UpstreamHostPolicy {
        allowed_hosts: &["127.0.0.1"],
        allow_http: true,
    }
}

fn upstream_policy() -> UpstreamHostPolicy<'static> {
    UpstreamHostPolicy {
        allowed_hosts: &["127.0.0.1"],
        allow_http: true,
    }
}

fn read_request(stream: &mut TcpStream) -> String {
    stream
        .set_read_timeout(Some(std::time::Duration::from_secs(2)))
        .unwrap();
    let mut request = Vec::new();
    let mut chunk = [0_u8; 1024];
    while !request.windows(4).any(|window| window == b"\r\n\r\n") {
        let read = stream.read(&mut chunk).unwrap();
        assert_ne!(read, 0, "request ended before headers");
        request.extend_from_slice(&chunk[..read]);
    }
    String::from_utf8(request).unwrap()
}

fn spawn_server<F>(mut write_response: F) -> LoopbackServer
where
    F: FnMut(&str, &mut TcpStream) + Send + 'static,
{
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let accepted = Arc::new(AtomicU64::new(0));
    let request_lines = Arc::new(Mutex::new(Vec::new()));
    let stop = Arc::new(AtomicBool::new(false));
    let thread_accepted = Arc::clone(&accepted);
    let thread_request_lines = Arc::clone(&request_lines);
    let thread_stop = Arc::clone(&stop);
    let handle = thread::spawn(move || {
        loop {
            let (mut stream, _) = listener.accept().unwrap();
            if thread_stop.load(Ordering::SeqCst) {
                break;
            }
            thread_accepted.fetch_add(1, Ordering::Relaxed);
            let request = read_request(&mut stream);
            thread_request_lines
                .lock()
                .unwrap()
                .push(request.lines().next().unwrap_or_default().to_owned());
            write_response(&request, &mut stream);
        }
    });
    LoopbackServer {
        base: format!("http://{addr}"),
        accepted,
        request_lines,
        stop,
        addr,
        handle: Some(handle),
    }
}

fn server<F>(response: F) -> LoopbackServer
where
    F: Fn(&str) -> (String, Vec<u8>) + Send + 'static,
{
    spawn_server(move |request, stream| {
        let (headers, body) = response(request);
        if headers.to_ascii_lowercase().contains("content-length:") {
            write!(
                stream,
                "HTTP/1.1 200 OK\r\n{headers}Connection: close\r\n\r\n"
            )
            .unwrap();
        } else {
            write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\n{}Connection: close\r\n\r\n",
                body.len(),
                headers
            )
            .unwrap();
        }
        stream.write_all(&body).unwrap();
    })
}

fn status_server<F>(response: F) -> LoopbackServer
where
    F: Fn(&str) -> (u16, String, Vec<u8>) + Send + 'static,
{
    spawn_server(move |request, stream| {
        let (status, headers, body) = response(request);
        write!(
            stream,
            "HTTP/1.1 {status} Fixture\r\nContent-Length: {}\r\n{headers}Connection: close\r\n\r\n",
            body.len()
        )
        .unwrap();
        stream.write_all(&body).unwrap();
    })
}

fn target(key: &str, bytes: &[u8]) -> GateTarget {
    GateTarget {
        origin_key: key.to_owned(),
        sha256: sha256(bytes),
        size_bytes: Some(bytes.len() as u64),
        unit: "fixture".to_owned(),
        version: Some("fixture".to_owned()),
        upstream_url: None,
    }
}

struct FixtureBackend {
    modes: Mutex<Vec<PublishMode>>,
}

impl PublishBackend for FixtureBackend {
    fn publish(&self, mode: PublishMode, _request: PublishRequest<'_>) -> Result<(), MirrorError> {
        self.modes.lock().unwrap().push(mode);
        Ok(())
    }
}

fn mirror_target(base: &str, bytes: &[u8], kind: UpstreamMetadataKind) -> MirrorTarget {
    MirrorTarget {
        origin_key: "assets/fixture/file.bin".to_owned(),
        sha256: sha256(bytes),
        size_bytes: bytes.len() as u64,
        upstream_url: format!("{base}/upstream"),
        unit: "fixture".to_owned(),
        version: "fixture".to_owned(),
        filename: "file.bin".to_owned(),
        metadata_kind: kind,
        metadata_url: format!("{base}/metadata"),
    }
}

#[test]
fn gate_loopback_verifies_bytes_and_inner_slash_origin_key() {
    let body = b"fixture-origin".to_vec();
    let mut origin = server(move |_| (String::new(), body.clone()));
    let target = target(
        "assets/parakeet-coreml/aed02740059203c4a87495924f685de3722ae9ce/Decoder.mlmodelc/analytics/coremldata.bin",
        b"fixture-origin",
    );
    verify_targets(
        &[target],
        &temp("gate-inner-slash"),
        &origin.base,
        &origin_policy(),
    )
    .unwrap();
    origin.shutdown();
    assert_eq!(
        origin.request_lines(),
        vec![
            "GET /assets/parakeet-coreml/aed02740059203c4a87495924f685de3722ae9ce/Decoder.mlmodelc/analytics/coremldata.bin HTTP/1.1"
                .to_owned()
        ]
    );
}

#[test]
fn gate_rejects_wrong_bytes_even_with_matching_content_length() {
    let origin = server(|_| (String::new(), b"wrong".to_vec()));
    let target = target("assets/fixture", b"right");
    let error = verify_targets(
        &[target],
        &temp("gate-wrong"),
        &origin.base,
        &origin_policy(),
    )
    .unwrap_err();
    assert!(error.to_string().contains("origin verification failed"));
}

#[test]
fn gate_rejects_short_body_even_when_digest_would_be_checked_later() {
    let origin = server(|_| (String::new(), b"short".to_vec()));
    let mut target = target("assets/fixture", b"shorter");
    target.sha256 = sha256(b"short");
    let error = verify_targets(
        &[target],
        &temp("gate-short"),
        &origin.base,
        &origin_policy(),
    )
    .unwrap_err();
    assert!(error.to_string().contains("origin verification failed"));
}

#[test]
fn full_head_target_set_can_be_verified_when_authority_sizes_are_absent() {
    let body = b"head-target-fixture";
    let mut targets = head_gate_targets().unwrap();
    for target in &mut targets {
        target.sha256 = sha256(body);
        if target.size_bytes.is_some() {
            target.size_bytes = Some(body.len() as u64);
        }
    }
    let origin = server(move |_| (String::new(), body.to_vec()));
    verify_targets(
        &targets,
        &temp("full-head-target-set"),
        &origin.base,
        &origin_policy(),
    )
    .unwrap();
}

#[test]
fn mirror_uses_loopback_github_digest_metadata_then_reads_back() {
    let body = b"mirror-body".to_vec();
    let digest = sha256(&body);
    let origin = server(move |request| {
        if request.starts_with("GET /metadata ") {
            (
                String::new(),
                format!(r#"{{"assets":[{{"name":"file.bin","digest":"sha256:{digest}"}}]}}"#)
                    .into_bytes(),
            )
        } else {
            (String::new(), body.clone())
        }
    });
    let target = mirror_target(
        &origin.base,
        b"mirror-body",
        UpstreamMetadataKind::GithubRelease,
    );
    let backend = FixtureBackend {
        modes: Mutex::new(Vec::new()),
    };
    let root = temp("mirror-github");
    let outcome = mirror_one(
        &target,
        &backend,
        &root,
        &root.join("log.jsonl"),
        &origin.base,
        &origin_policy(),
        &upstream_policy(),
    )
    .unwrap();
    assert_eq!(
        outcome,
        MirrorOutcome::Mirrored {
            origin_key: target.origin_key,
            verification: UpstreamVerification::UpstreamSha256,
        }
    );
}

#[test]
fn mirror_follows_validated_loopback_redirects() {
    let body = b"redirected-object".to_vec();
    let digest = sha256(&body);
    let mut origin = status_server(move |request| {
        if request.starts_with("GET /metadata ") {
            (
                200,
                String::new(),
                format!(r#"{{"assets":[{{"name":"file.bin","digest":"sha256:{digest}"}}]}}"#)
                    .into_bytes(),
            )
        } else if request.starts_with("GET /upstream ") {
            (302, "Location: /object\r\n".to_owned(), Vec::new())
        } else {
            (200, String::new(), body.clone())
        }
    });
    let target = mirror_target(
        &origin.base,
        b"redirected-object",
        UpstreamMetadataKind::GithubRelease,
    );
    let backend = FixtureBackend {
        modes: Mutex::new(Vec::new()),
    };
    let root = temp("mirror-redirect");
    assert!(matches!(
        mirror_one(
            &target,
            &backend,
            &root,
            &root.join("log.jsonl"),
            &origin.base,
            &origin_policy(),
            &upstream_policy(),
        ),
        Ok(MirrorOutcome::Mirrored { .. })
    ));
    origin.shutdown();
    assert_eq!(origin.accepted(), 4);
    assert_eq!(
        origin.request_lines(),
        vec![
            "GET /metadata HTTP/1.1".to_owned(),
            "GET /upstream HTTP/1.1".to_owned(),
            "GET /object HTTP/1.1".to_owned(),
            "GET /assets/fixture/file.bin HTTP/1.1".to_owned(),
        ]
    );
}

#[test]
fn mirror_refuses_redirect_to_a_disallowed_host() {
    let body = b"redirect-refusal".to_vec();
    let digest = sha256(&body);
    let mut origin = status_server(move |request| {
        if request.starts_with("GET /metadata ") {
            (
                200,
                String::new(),
                format!(r#"{{"assets":[{{"name":"file.bin","digest":"sha256:{digest}"}}]}}"#)
                    .into_bytes(),
            )
        } else {
            (
                302,
                "Location: http://127.0.0.2:9/object\r\n".to_owned(),
                Vec::new(),
            )
        }
    });
    let target = mirror_target(
        &origin.base,
        b"redirect-refusal",
        UpstreamMetadataKind::GithubRelease,
    );
    let backend = FixtureBackend {
        modes: Mutex::new(Vec::new()),
    };
    let root = temp("mirror-redirect-refusal");
    assert!(matches!(
        mirror_one(
            &target,
            &backend,
            &root,
            &root.join("log.jsonl"),
            &origin.base,
            &origin_policy(),
            &upstream_policy(),
        ),
        Err(MirrorError::UpstreamHostRefused { .. })
    ));
    origin.shutdown();
    assert_eq!(origin.accepted(), 2);
    assert_eq!(
        origin.request_lines(),
        vec![
            "GET /metadata HTTP/1.1".to_owned(),
            "GET /upstream HTTP/1.1".to_owned(),
        ]
    );
}

#[test]
fn mirror_uses_loopback_huggingface_git_blob_metadata() {
    const CONFIG_JSON_BLOB_OID: &str = "9e26dfeeb6e641a33dae4961196235bdb965b21b";
    const CONFIG_JSON_SHA256: &str =
        "44136fa355b3678a1146ad16f7e8649e94fb4fc21fe77e8310c060f61caaff8a";

    let body = b"{}".to_vec();
    let origin = server(move |request| {
        if request.starts_with("GET /metadata ") {
            (
                format!("x-linked-etag: {CONFIG_JSON_BLOB_OID}\r\n"),
                Vec::new(),
            )
        } else {
            (String::new(), body.clone())
        }
    });
    let mut target = mirror_target(&origin.base, b"{}", UpstreamMetadataKind::HuggingFace);
    target.origin_key =
        "assets/parakeet-coreml/aed02740059203c4a87495924f685de3722ae9ce/config.json".to_owned();
    assert_eq!(target.sha256, CONFIG_JSON_SHA256);
    assert_eq!(target.size_bytes, 2);
    let backend = FixtureBackend {
        modes: Mutex::new(Vec::new()),
    };
    let root = temp("mirror-hf");
    let log = root.join("log.jsonl");
    let outcome = mirror_one(
        &target,
        &backend,
        &root,
        &log,
        &origin.base,
        &origin_policy(),
        &upstream_policy(),
    )
    .unwrap();
    assert!(matches!(
        outcome,
        MirrorOutcome::Mirrored {
            verification: UpstreamVerification::UpstreamGitBlobSha1,
            ..
        }
    ));
    let provenance: Value = serde_json::from_str(fs::read_to_string(log).unwrap().trim()).unwrap();
    assert_eq!(provenance["verified"], "upstream-git-blob-sha1");
}

#[test]
fn mirror_refuses_huggingface_git_blob_etag_that_does_not_match_the_body() {
    // This did not fail under the old allowlist, which rejected the metadata
    // before it fetched the body. It now proves the body identity is checked.
    let body = b"unlisted-hf".to_vec();
    let origin = server(move |request| {
        if request.starts_with("GET /metadata ") {
            (
                "x-linked-etag: 688882a700000000000000000000000000000000\r\n".to_owned(),
                Vec::new(),
            )
        } else {
            (String::new(), body.clone())
        }
    });
    let target = mirror_target(
        &origin.base,
        b"unlisted-hf",
        UpstreamMetadataKind::HuggingFace,
    );
    let backend = FixtureBackend {
        modes: Mutex::new(Vec::new()),
    };
    let root = temp("mirror-unlisted-size-only");
    assert!(matches!(
        mirror_one(
            &target,
            &backend,
            &root,
            &root.join("log.jsonl"),
            &origin.base,
            &origin_policy(),
            &upstream_policy(),
        ),
        Err(MirrorError::UpstreamGitBlobDigestMismatch { .. })
    ));
    assert!(backend.modes.lock().unwrap().is_empty());
}

#[test]
fn mirror_uses_loopback_huggingface_sha256_metadata() {
    let body = b"lfs-hf".to_vec();
    let digest = sha256(&body);
    let origin = server(move |request| {
        if request.starts_with("GET /metadata ") {
            (format!("x-linked-etag: sha256:{digest}\r\n"), Vec::new())
        } else {
            (String::new(), body.clone())
        }
    });
    let target = mirror_target(&origin.base, b"lfs-hf", UpstreamMetadataKind::HuggingFace);
    let backend = FixtureBackend {
        modes: Mutex::new(Vec::new()),
    };
    let root = temp("mirror-hf-sha256");
    let outcome = mirror_one(
        &target,
        &backend,
        &root,
        &root.join("log.jsonl"),
        &origin.base,
        &origin_policy(),
        &upstream_policy(),
    )
    .unwrap();
    assert!(matches!(
        outcome,
        MirrorOutcome::Mirrored {
            verification: UpstreamVerification::UpstreamSha256,
            ..
        }
    ));
}

#[test]
fn mirror_read_back_failure_leaves_no_provenance_row() {
    let body = b"mirror-failure".to_vec();
    let digest = sha256(&body);
    let origin = server(move |request| {
        if request.starts_with("GET /metadata ") {
            (
                String::new(),
                format!(r#"{{"assets":[{{"name":"file.bin","digest":"sha256:{digest}"}}]}}"#)
                    .into_bytes(),
            )
        } else if request.starts_with("GET /upstream ") {
            (String::new(), body.clone())
        } else {
            (String::new(), b"wrong-origin".to_vec())
        }
    });
    let target = mirror_target(
        &origin.base,
        b"mirror-failure",
        UpstreamMetadataKind::GithubRelease,
    );
    let backend = FixtureBackend {
        modes: Mutex::new(Vec::new()),
    };
    let root = temp("mirror-readback-failure");
    let log = root.join("log.jsonl");
    assert!(
        mirror_one(
            &target,
            &backend,
            &root,
            &log,
            &origin.base,
            &origin_policy(),
            &upstream_policy()
        )
        .is_err()
    );
    assert!(!log.exists());
}

#[test]
fn mirror_read_back_is_shared_after_single_shot_publish() {
    let body = b"shared-read-back".to_vec();
    let digest = sha256(&body);
    let origin = server(move |request| {
        if request.starts_with("GET /metadata ") {
            (
                String::new(),
                format!(r#"{{"assets":[{{"name":"file.bin","digest":"sha256:{digest}"}}]}}"#)
                    .into_bytes(),
            )
        } else {
            (String::new(), body.clone())
        }
    });
    let target = mirror_target(
        &origin.base,
        b"shared-read-back",
        UpstreamMetadataKind::GithubRelease,
    );
    let backend = FixtureBackend {
        modes: Mutex::new(Vec::new()),
    };
    let root = temp("mirror-shared-read-back");
    let first_log = root.join("single.jsonl");
    let second_log = root.join("second-single.jsonl");
    // `PublishMode` is selected solely at the backend call. Both calls below
    // therefore take the unconditional shared read-back below that call.
    mirror_one(
        &target,
        &backend,
        &root.join("single"),
        &first_log,
        &origin.base,
        &origin_policy(),
        &upstream_policy(),
    )
    .unwrap();
    mirror_one(
        &target,
        &backend,
        &root.join("multipart"),
        &second_log,
        &origin.base,
        &origin_policy(),
        &upstream_policy(),
    )
    .unwrap();
    let first: Value = serde_json::from_str(fs::read_to_string(first_log).unwrap().trim()).unwrap();
    let second: Value =
        serde_json::from_str(fs::read_to_string(second_log).unwrap().trim()).unwrap();
    for field in [
        "origin_key",
        "pin_sha256",
        "read_back",
        "size_bytes",
        "unit",
        "upstream_url",
        "verified",
        "version",
    ] {
        assert_eq!(first.get(field), second.get(field));
    }
    assert_eq!(
        backend.modes.lock().unwrap().as_slice(),
        &[PublishMode::SingleShot, PublishMode::SingleShot]
    );
    assert_eq!(
        [
            select_publish_mode(MULTIPART_THRESHOLD_BYTES),
            select_publish_mode(MULTIPART_THRESHOLD_BYTES + 1),
        ],
        [PublishMode::SingleShot, PublishMode::Multipart]
    );
}

#[test]
fn gate_never_falls_back_to_the_upstream_listener() {
    let origin_body = b"origin-only".to_vec();
    let origin = server(move |_| (String::new(), origin_body.clone()));
    // 127.0.0.1 with its own ephemeral port, not 127.0.0.2: macOS configures
    // only 127.0.0.1 on lo0, so the second loopback IP is unbindable there and
    // this test panicked before asserting anything. What it proves is unchanged
    // -- the gate contacts the origin and no other listening endpoint.
    let witness = TcpListener::bind("127.0.0.1:0").unwrap();
    witness.set_nonblocking(true).unwrap();
    let witness_url = format!("http://{}", witness.local_addr().unwrap());
    let mut target = target("assets/origin-only", b"origin-only");
    target.upstream_url = Some(witness_url);
    verify_targets(
        &[target],
        &temp("origin-no-fallback"),
        &origin.base,
        &origin_policy(),
    )
    .unwrap();
    match witness.accept() {
        Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {}
        Ok(_) => panic!("gate contacted the unused witness listener"),
        Err(error) => panic!("witness listener failed: {error}"),
    }
}

mod local_publish_lifecycle {
    use std::io::Write;
    use std::path::{Path, PathBuf};

    use serde_json::Value;
    use sha2::{Digest, Sha256};
    use solstone_core_origin::local_publish::{
        LocalOriginTarget, LocalPublishBackend, LocalPublishError, LocalPublishOutcome,
        LocalPublishRequest, PublishCreateResult, publish_local_one,
        publish_local_one_with_threshold, select_publish_mode_with_threshold,
    };
    use solstone_core_origin::mirror::{PublishMode, UpstreamHostPolicy};

    use std::collections::HashMap;
    use std::io::{BufRead, BufReader};
    use std::net::{TcpListener, TcpStream};
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::{Arc, Barrier, Mutex};
    use std::thread;

    use tempfile::TempDir;

    fn sha256_hex(bytes: &[u8]) -> String {
        format!("{:x}", Sha256::digest(bytes))
    }

    #[derive(Clone)]
    enum RouteBehavior {
        Store,
        FixedStatus(u16),
        Redirect(String),
        CorruptReadback { key: String, bad_bytes: Vec<u8> },
        FailReadbackAfterPublish { key: String, status: u16 },
    }

    struct OriginFixtureServer {
        base_url: String,
        store: Arc<Mutex<HashMap<String, Vec<u8>>>>,
        behavior: Arc<Mutex<RouteBehavior>>,
        shutdown: Arc<AtomicBool>,
        addr: std::net::SocketAddr,
        handle: Option<thread::JoinHandle<()>>,
    }

    impl OriginFixtureServer {
        fn start() -> Self {
            let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
            let addr = listener.local_addr().expect("local_addr");
            let store = Arc::new(Mutex::new(HashMap::new()));
            let behavior = Arc::new(Mutex::new(RouteBehavior::Store));
            let shutdown = Arc::new(AtomicBool::new(false));
            let store_clone = Arc::clone(&store);
            let behavior_clone = Arc::clone(&behavior);
            let shutdown_clone = Arc::clone(&shutdown);
            let handle = thread::spawn(move || {
                for incoming in listener.incoming() {
                    if shutdown_clone.load(Ordering::Acquire) {
                        break;
                    }
                    let Ok(stream) = incoming else {
                        continue;
                    };
                    handle_connection(stream, &store_clone, &behavior_clone);
                }
            });
            Self {
                base_url: format!("http://127.0.0.1:{}", addr.port()),
                store,
                behavior,
                shutdown,
                addr,
                handle: Some(handle),
            }
        }

        fn set_behavior(&self, next: RouteBehavior) {
            *self.behavior.lock().expect("lock behavior") = next;
        }
    }

    impl Drop for OriginFixtureServer {
        fn drop(&mut self) {
            self.shutdown.store(true, Ordering::Release);
            let _ = TcpStream::connect(self.addr);
            if let Some(handle) = self.handle.take() {
                let _ = handle.join();
            }
        }
    }

    fn handle_connection(
        mut stream: TcpStream,
        store: &Arc<Mutex<HashMap<String, Vec<u8>>>>,
        behavior: &Arc<Mutex<RouteBehavior>>,
    ) {
        let mut reader = BufReader::new(match stream.try_clone() {
            Ok(s) => s,
            Err(_) => return,
        });
        let mut request_line = String::new();
        if reader.read_line(&mut request_line).is_err() {
            return;
        }
        loop {
            let mut line = String::new();
            if reader.read_line(&mut line).is_err() || line.trim().is_empty() {
                break;
            }
        }
        let path = request_line
            .split_whitespace()
            .nth(1)
            .unwrap_or("/")
            .trim_start_matches('/')
            .to_owned();

        let current_behavior = behavior.lock().expect("lock behavior").clone();
        match current_behavior {
            RouteBehavior::FixedStatus(code) => {
                let _ = write!(
                    stream,
                    "HTTP/1.1 {code} Error\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                );
            }
            RouteBehavior::Redirect(location) => {
                let _ = write!(
                    stream,
                    "HTTP/1.1 302 Found\r\nLocation: {location}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                );
            }
            RouteBehavior::CorruptReadback { key, bad_bytes } if path == key => {
                let _ = write!(
                    stream,
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    bad_bytes.len()
                );
                let _ = stream.write_all(&bad_bytes);
            }
            RouteBehavior::FailReadbackAfterPublish { key, status }
                if path == key && store.lock().expect("store").contains_key(&key) =>
            {
                let _ = write!(
                    stream,
                    "HTTP/1.1 {status} Unavailable\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                );
            }
            _ => {
                let maybe_body = store.lock().expect("store").get(&path).cloned();
                match maybe_body {
                    Some(body) => {
                        let _ = write!(
                            stream,
                            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                            body.len()
                        );
                        let _ = stream.write_all(&body);
                    }
                    None => {
                        let _ = write!(
                            stream,
                            "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                        );
                    }
                }
            }
        }
        let _ = stream.flush();
    }

    struct RecordingConditionalBackend {
        store: Arc<Mutex<HashMap<String, Vec<u8>>>>,
        calls: Arc<Mutex<Vec<(String, PublishMode)>>>,
        publish_count: Arc<AtomicUsize>,
        barrier: Option<Arc<Barrier>>,
        on_after_insert: Option<Arc<dyn Fn() + Send + Sync>>,
    }

    impl RecordingConditionalBackend {
        fn new(store: Arc<Mutex<HashMap<String, Vec<u8>>>>) -> Self {
            Self {
                store,
                calls: Arc::new(Mutex::new(Vec::new())),
                publish_count: Arc::new(AtomicUsize::new(0)),
                barrier: None,
                on_after_insert: None,
            }
        }
    }

    impl LocalPublishBackend for RecordingConditionalBackend {
        fn publish_create_only(
            &self,
            mode: PublishMode,
            request: LocalPublishRequest<'_>,
        ) -> Result<PublishCreateResult, LocalPublishError> {
            self.publish_count.fetch_add(1, Ordering::SeqCst);
            self.calls
                .lock()
                .expect("calls")
                .push((request.target.origin_key.clone(), mode));
            let bytes =
                std::fs::read(request.source).map_err(|source| LocalPublishError::LocalRead {
                    path: request.source.to_path_buf(),
                    source,
                })?;
            if let Some(barrier) = &self.barrier {
                barrier.wait();
            }
            let result = {
                let mut guard = self.store.lock().expect("store");
                if guard.contains_key(&request.target.origin_key) {
                    PublishCreateResult::AlreadyExists
                } else {
                    guard.insert(request.target.origin_key.clone(), bytes);
                    PublishCreateResult::Created
                }
            };
            if let Some(hook) = &self.on_after_insert {
                hook();
            }
            Ok(result)
        }
    }

    fn loopback_policy() -> UpstreamHostPolicy<'static> {
        UpstreamHostPolicy {
            allowed_hosts: &["127.0.0.1"],
            allow_http: true,
        }
    }

    fn make_fixture_files(dir: &Path) -> (PathBuf, String, PathBuf, String) {
        let recipe_path = dir.join("recipe.toml");
        let notice_path = dir.join("NOTICE.txt");
        let recipe_bytes = b"schema = 1\nfamily_id = \"indic-600m-ext2\"\nrevision = \"r1\"\n";
        let notice_bytes = b"MIT License - IndicConformer attribution\n";
        std::fs::write(&recipe_path, recipe_bytes).expect("write recipe");
        std::fs::write(&notice_path, notice_bytes).expect("write notice");
        (
            recipe_path,
            sha256_hex(recipe_bytes),
            notice_path,
            sha256_hex(notice_bytes),
        )
    }

    fn make_target(
        dir: &Path,
        filename: &str,
        bytes: &[u8],
        recipe_path: &Path,
        recipe_sha256: &str,
        notice_path: &Path,
        notice_sha256: &str,
    ) -> (LocalOriginTarget, PathBuf) {
        let local_path = dir.join(filename);
        std::fs::write(&local_path, bytes).expect("write local artifact");
        let target = LocalOriginTarget {
            origin_key: format!("assets/speech-indic-600m-ext2/r1/{filename}"),
            sha256: sha256_hex(bytes),
            size_bytes: bytes.len() as u64,
            unit: "speech-indic-600m-ext2".to_owned(),
            version: "r1".to_owned(),
            filename: filename.to_owned(),
            upstream_source: "https://huggingface.co/Docglasses-AI/indic-conformer-600m-sherpa-onnx-int8@9fa6d9a76a863c4449935086f56155d3bc3994c1".to_owned(),
            recipe_path: recipe_path.to_path_buf(),
            recipe_sha256: recipe_sha256.to_owned(),
            notice_path: notice_path.to_path_buf(),
            notice_sha256: notice_sha256.to_owned(),
        };
        (target, local_path)
    }

    #[test]
    fn publishes_five_members_with_single_shot_and_multipart_readback_and_provenance() {
        let tmp = TempDir::new().expect("tempdir");
        let server = OriginFixtureServer::start();
        let backend = RecordingConditionalBackend::new(Arc::clone(&server.store));
        let (recipe_path, recipe_sha, notice_path, notice_sha) = make_fixture_files(tmp.path());
        let provenance = tmp.path().join("provenance.jsonl");
        let readback = tmp.path().join("readback");
        let policy = loopback_policy();

        let members: [(&str, Vec<u8>, PublishMode); 5] = [
            (
                "indic-conformer-600m.int8.weights",
                vec![0x5Au8; 4096],
                PublishMode::Multipart,
            ),
            ("hi.int8.onnx", vec![0x11u8; 512], PublishMode::SingleShot),
            ("te.int8.onnx", vec![0x22u8; 512], PublishMode::SingleShot),
            ("tokens.txt", b"a\nb\nc\n".to_vec(), PublishMode::SingleShot),
            (
                "NOTICE.txt",
                std::fs::read(&notice_path).expect("notice"),
                PublishMode::SingleShot,
            ),
        ];

        // Use a 1024-byte multipart threshold so weights exercise Multipart through publish_local_one.
        for (name, bytes, expected_mode) in &members {
            let (target, local_path) = make_target(
                tmp.path(),
                name,
                bytes,
                &recipe_path,
                &recipe_sha,
                &notice_path,
                &notice_sha,
            );
            let outcome = publish_local_one_with_threshold(
                &target,
                &local_path,
                &backend,
                &readback,
                &provenance,
                &server.base_url,
                &policy,
                1024,
            )
            .expect("publish member");
            assert_eq!(
                outcome,
                LocalPublishOutcome::Published {
                    origin_key: target.origin_key.clone(),
                    mode: *expected_mode,
                }
            );

            // Repeat publish of identical verified bytes returns AlreadyPublished
            // without calling backend or appending duplicate provenance.
            let repeat = publish_local_one_with_threshold(
                &target,
                &local_path,
                &backend,
                &readback,
                &provenance,
                &server.base_url,
                &policy,
                1024,
            )
            .expect("repeat publish");
            assert_eq!(
                repeat,
                LocalPublishOutcome::AlreadyPublished {
                    origin_key: target.origin_key,
                }
            );
        }

        let recorded = backend.calls.lock().expect("calls").clone();
        assert_eq!(recorded.len(), 5);
        assert_eq!(recorded[0].1, PublishMode::Multipart);
        for item in &recorded[1..] {
            assert_eq!(item.1, PublishMode::SingleShot);
        }

        let lines: Vec<Value> = std::fs::read_to_string(&provenance)
            .expect("read provenance")
            .lines()
            .map(|line| serde_json::from_str(line).expect("valid JSONL"))
            .collect();
        assert_eq!(lines.len(), 5);
        assert_eq!(lines[0]["publish_mode"], "multipart");
        assert_eq!(lines[0]["verified"], "controlled-local-build");
        assert_eq!(lines[0]["read_back"], "sha256");
        assert_eq!(lines[0]["recipe_sha256"], recipe_sha);
        assert_eq!(lines[0]["notice_sha256"], notice_sha);
    }

    #[test]
    fn refuses_local_mismatch_before_probing_even_when_origin_already_has_valid_object() {
        let tmp = TempDir::new().expect("tempdir");
        let server = OriginFixtureServer::start();
        let backend = RecordingConditionalBackend::new(Arc::clone(&server.store));
        let (recipe_path, recipe_sha, notice_path, notice_sha) = make_fixture_files(tmp.path());
        let valid_bytes = b"valid-model-bytes";
        let (target, local_path) = make_target(
            tmp.path(),
            "tokens.txt",
            valid_bytes,
            &recipe_path,
            &recipe_sha,
            &notice_path,
            &notice_sha,
        );

        // Pre-populate origin with the valid object.
        server
            .store
            .lock()
            .expect("store")
            .insert(target.origin_key.clone(), valid_bytes.to_vec());

        // Tamper local file with same size -> must refuse LocalDigestMismatch, NOT AlreadyPublished.
        std::fs::write(&local_path, b"corrupt-model-xxx").expect("tamper local");
        let err = publish_local_one(
            &target,
            &local_path,
            &backend,
            &tmp.path().join("readback"),
            &tmp.path().join("prov.jsonl"),
            &server.base_url,
            &loopback_policy(),
        )
        .expect_err("corrupt local file must fail");
        assert!(matches!(err, LocalPublishError::LocalDigestMismatch { .. }));
        assert_eq!(backend.publish_count.load(Ordering::SeqCst), 0);

        // Wrong local size -> LocalSizeMismatch.
        std::fs::write(&local_path, b"short").expect("short local");
        let err = publish_local_one(
            &target,
            &local_path,
            &backend,
            &tmp.path().join("readback"),
            &tmp.path().join("prov.jsonl"),
            &server.base_url,
            &loopback_policy(),
        )
        .expect_err("short local file must fail");
        assert!(matches!(err, LocalPublishError::LocalSizeMismatch { .. }));
        assert_eq!(backend.publish_count.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn refuses_recipe_or_notice_digest_mismatch_before_publish() {
        let tmp = TempDir::new().expect("tempdir");
        let server = OriginFixtureServer::start();
        let backend = RecordingConditionalBackend::new(Arc::clone(&server.store));
        let (recipe_path, recipe_sha, notice_path, notice_sha) = make_fixture_files(tmp.path());
        let (mut target, local_path) = make_target(
            tmp.path(),
            "tokens.txt",
            b"tokens",
            &recipe_path,
            &recipe_sha,
            &notice_path,
            &notice_sha,
        );
        target.notice_sha256 = "0".repeat(64);
        let err = publish_local_one(
            &target,
            &local_path,
            &backend,
            &tmp.path().join("readback"),
            &tmp.path().join("prov.jsonl"),
            &server.base_url,
            &loopback_policy(),
        )
        .expect_err("notice mismatch must fail");
        assert!(matches!(
            err,
            LocalPublishError::ProvenanceInputMismatch { kind: "notice", .. }
        ));
        assert_eq!(backend.publish_count.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn refuses_conflict_non_404_probe_disallowed_redirect_and_bad_readback_without_provenance() {
        let tmp = TempDir::new().expect("tempdir");
        let server = OriginFixtureServer::start();
        let backend = RecordingConditionalBackend::new(Arc::clone(&server.store));
        let (recipe_path, recipe_sha, notice_path, notice_sha) = make_fixture_files(tmp.path());
        let provenance = tmp.path().join("prov.jsonl");
        let readback = tmp.path().join("readback");
        let (target, local_path) = make_target(
            tmp.path(),
            "hi.int8.onnx",
            b"expected-hi-graph",
            &recipe_path,
            &recipe_sha,
            &notice_path,
            &notice_sha,
        );

        // 1. Disallowed host / insecure scheme refused before publish.
        let strict_policy = UpstreamHostPolicy {
            allowed_hosts: &["127.0.0.1"],
            allow_http: false,
        };
        let err = publish_local_one(
            &target,
            &local_path,
            &backend,
            &readback,
            &provenance,
            &server.base_url,
            &strict_policy,
        )
        .expect_err("http must be refused when allow_http=false");
        assert!(matches!(err, LocalPublishError::OriginPolicy { .. }));
        assert_eq!(backend.publish_count.load(Ordering::SeqCst), 0);

        // 2. Non-404 probe (503 / 403) fails closed without calling backend.
        for code in [503_u16, 403_u16] {
            server.set_behavior(RouteBehavior::FixedStatus(code));
            let err = publish_local_one(
                &target,
                &local_path,
                &backend,
                &readback,
                &provenance,
                &server.base_url,
                &loopback_policy(),
            )
            .expect_err("non-404 probe must fail closed");
            assert!(matches!(err, LocalPublishError::OriginProbeFailed { .. }));
            assert_eq!(backend.publish_count.load(Ordering::SeqCst), 0);
        }

        // 3. 302 redirect to disallowed host fails closed without calling backend.
        server.set_behavior(RouteBehavior::Redirect(
            "https://evil.invalid/hijack".to_owned(),
        ));
        let err = publish_local_one(
            &target,
            &local_path,
            &backend,
            &readback,
            &provenance,
            &server.base_url,
            &loopback_policy(),
        )
        .expect_err("redirect to disallowed host must fail");
        assert!(matches!(err, LocalPublishError::OriginPolicy { .. }));
        assert_eq!(backend.publish_count.load(Ordering::SeqCst), 0);

        // 4. Existing key with different bytes refuses ImmutableKeyConflict without calling backend.
        server.set_behavior(RouteBehavior::Store);
        server.store.lock().expect("store").insert(
            target.origin_key.clone(),
            b"different-existing-bytes".to_vec(),
        );
        let err = publish_local_one(
            &target,
            &local_path,
            &backend,
            &readback,
            &provenance,
            &server.base_url,
            &loopback_policy(),
        )
        .expect_err("different existing bytes must refuse conflict");
        assert!(matches!(
            err,
            LocalPublishError::ImmutableKeyConflict { .. }
        ));
        assert_eq!(backend.publish_count.load(Ordering::SeqCst), 0);
        assert!(!provenance.exists());

        // 5. Failed post-publish readback appends ZERO provenance rows.
        server.store.lock().expect("store").clear();
        let corrupt_server = Arc::clone(&server.behavior);
        let key_for_hook = target.origin_key.clone();
        let mut hook_backend = RecordingConditionalBackend::new(Arc::clone(&server.store));
        hook_backend.on_after_insert = Some(Arc::new(move || {
            *corrupt_server.lock().expect("behavior") = RouteBehavior::CorruptReadback {
                key: key_for_hook.clone(),
                bad_bytes: b"tampered-on-read!".to_vec(),
            };
        }));
        let err = publish_local_one(
            &target,
            &local_path,
            &hook_backend,
            &readback,
            &provenance,
            &server.base_url,
            &loopback_policy(),
        )
        .expect_err("corrupt readback must fail");
        assert!(matches!(err, LocalPublishError::OriginReadBack(_)));
        assert!(
            !provenance.exists(),
            "failed readback must append zero provenance rows"
        );
    }

    #[test]
    fn concurrent_identical_publishers_single_shot_and_multipart_both_succeed_with_single_provenance()
     {
        for (label, payload_size, threshold) in [
            ("single-shot", 512_usize, 1024_u64),
            ("multipart", 4096_usize, 1024_u64),
        ] {
            let tmp = TempDir::new().expect("tempdir");
            let server = OriginFixtureServer::start();
            let (recipe_path, recipe_sha, notice_path, notice_sha) = make_fixture_files(tmp.path());
            let bytes = vec![0xABu8; payload_size];
            let (target, local_path) = make_target(
                tmp.path(),
                "indic-conformer-600m.int8.weights",
                &bytes,
                &recipe_path,
                &recipe_sha,
                &notice_path,
                &notice_sha,
            );
            let provenance = tmp.path().join("prov.jsonl");
            let barrier = Arc::new(Barrier::new(2));

            let b1 = RecordingConditionalBackend {
                barrier: Some(Arc::clone(&barrier)),
                ..RecordingConditionalBackend::new(Arc::clone(&server.store))
            };
            let b2 = RecordingConditionalBackend {
                barrier: Some(Arc::clone(&barrier)),
                ..RecordingConditionalBackend::new(Arc::clone(&server.store))
            };

            let t1 = target.clone();
            let p1 = local_path.clone();
            let r1 = tmp.path().join("rb1");
            let prov1 = provenance.clone();
            let url1 = server.base_url.clone();

            let t2 = target.clone();
            let p2 = local_path.clone();
            let r2 = tmp.path().join("rb2");
            let prov2 = provenance.clone();
            let url2 = server.base_url.clone();

            let h1 = thread::spawn(move || {
                publish_local_one_with_threshold(
                    &t1,
                    &p1,
                    &b1,
                    &r1,
                    &prov1,
                    &url1,
                    &loopback_policy(),
                    threshold,
                )
            });
            let h2 = thread::spawn(move || {
                publish_local_one_with_threshold(
                    &t2,
                    &p2,
                    &b2,
                    &r2,
                    &prov2,
                    &url2,
                    &loopback_policy(),
                    threshold,
                )
            });

            let o1 = h1.join().expect("join 1").expect("publisher 1 ok");
            let o2 = h2.join().expect("join 2").expect("publisher 2 ok");
            let expected_mode = select_publish_mode_with_threshold(payload_size as u64, threshold);
            let outcomes = [o1, o2];
            assert_eq!(
                outcomes
                    .iter()
                    .filter(|o| matches!(o, LocalPublishOutcome::Published { mode, .. } if *mode == expected_mode))
                    .count(),
                1,
                "{label}: exactly one concurrent publisher must create"
            );
            assert_eq!(
                outcomes
                    .iter()
                    .filter(|o| matches!(o, LocalPublishOutcome::AlreadyPublished { .. }))
                    .count(),
                1,
                "{label}: racing identical publisher must verify existing bytes and return AlreadyPublished"
            );

            let lines: Vec<String> = std::fs::read_to_string(&provenance)
                .expect("read provenance")
                .lines()
                .map(str::to_owned)
                .collect();
            assert_eq!(
                lines.len(),
                1,
                "{label}: identical race must append exactly one provenance row"
            );
        }
    }

    #[test]
    fn concurrent_conflicting_publishers_preserve_winner_and_refuse_loser() {
        for (label, payload_size, threshold) in [
            ("single-shot", 512_usize, 1024_u64),
            ("multipart", 4096_usize, 1024_u64),
        ] {
            let tmp = TempDir::new().expect("tempdir");
            let server = OriginFixtureServer::start();
            let (recipe_path, recipe_sha, notice_path, notice_sha) = make_fixture_files(tmp.path());
            let provenance = tmp.path().join("prov.jsonl");
            let barrier = Arc::new(Barrier::new(2));

            let bytes_a = vec![0x11u8; payload_size];
            let bytes_b = vec![0x22u8; payload_size];
            let path_a = tmp.path().join("a.bin");
            let path_b = tmp.path().join("b.bin");
            std::fs::write(&path_a, &bytes_a).expect("write a");
            std::fs::write(&path_b, &bytes_b).expect("write b");

            let key = "assets/speech-indic-600m-ext2/r1/indic-conformer-600m.int8.weights";
            let target_a = LocalOriginTarget {
                origin_key: key.to_owned(),
                sha256: sha256_hex(&bytes_a),
                size_bytes: bytes_a.len() as u64,
                unit: "speech-indic-600m-ext2".to_owned(),
                version: "r1".to_owned(),
                filename: "indic-conformer-600m.int8.weights".to_owned(),
                upstream_source: "https://huggingface.co/Docglasses-AI/indic-conformer-600m-sherpa-onnx-int8@9fa6d9a76a863c4449935086f56155d3bc3994c1".to_owned(),
                recipe_path: recipe_path.clone(),
                recipe_sha256: recipe_sha.clone(),
                notice_path: notice_path.clone(),
                notice_sha256: notice_sha.clone(),
            };
            let target_b = LocalOriginTarget {
                sha256: sha256_hex(&bytes_b),
                size_bytes: bytes_b.len() as u64,
                ..target_a.clone()
            };

            let b1 = RecordingConditionalBackend {
                barrier: Some(Arc::clone(&barrier)),
                ..RecordingConditionalBackend::new(Arc::clone(&server.store))
            };
            let b2 = RecordingConditionalBackend {
                barrier: Some(Arc::clone(&barrier)),
                ..RecordingConditionalBackend::new(Arc::clone(&server.store))
            };

            let r1 = tmp.path().join("rb1");
            let r2 = tmp.path().join("rb2");
            let prov1 = provenance.clone();
            let prov2 = provenance.clone();
            let url1 = server.base_url.clone();
            let url2 = server.base_url.clone();

            let h1 = thread::spawn(move || {
                publish_local_one_with_threshold(
                    &target_a,
                    &path_a,
                    &b1,
                    &r1,
                    &prov1,
                    &url1,
                    &loopback_policy(),
                    threshold,
                )
            });
            let h2 = thread::spawn(move || {
                publish_local_one_with_threshold(
                    &target_b,
                    &path_b,
                    &b2,
                    &r2,
                    &prov2,
                    &url2,
                    &loopback_policy(),
                    threshold,
                )
            });

            let res1 = h1.join().expect("join 1");
            let res2 = h2.join().expect("join 2");
            let (ok_bytes, err) = match (res1, res2) {
                (Ok(LocalPublishOutcome::Published { .. }), Err(err)) => (bytes_a, err),
                (Err(err), Ok(LocalPublishOutcome::Published { .. })) => (bytes_b, err),
                (a, b) => {
                    panic!("{label}: expected one winner and one conflict, got ({a:?}, {b:?})")
                }
            };
            assert!(
                matches!(err, LocalPublishError::ImmutableKeyConflict { .. }),
                "{label}: loser must fail with ImmutableKeyConflict, got {err:?}"
            );
            assert_eq!(
                server.store.lock().expect("store").get(key),
                Some(&ok_bytes),
                "{label}: winner's immutable bytes must remain intact"
            );
        }
    }

    #[test]
    fn already_exists_followed_by_503_readback_returns_retryable_probe_error_not_conflict() {
        let tmp = TempDir::new().expect("tempdir");
        let server = OriginFixtureServer::start();
        let (recipe_path, recipe_sha, notice_path, notice_sha) = make_fixture_files(tmp.path());
        let (target, local_path) = make_target(
            tmp.path(),
            "te.int8.onnx",
            b"te-graph-bytes",
            &recipe_path,
            &recipe_sha,
            &notice_path,
            &notice_sha,
        );
        let provenance = tmp.path().join("prov.jsonl");

        struct AlreadyExistsWith503 {
            store: Arc<Mutex<HashMap<String, Vec<u8>>>>,
            behavior: Arc<Mutex<RouteBehavior>>,
        }
        impl LocalPublishBackend for AlreadyExistsWith503 {
            fn publish_create_only(
                &self,
                _mode: PublishMode,
                request: LocalPublishRequest<'_>,
            ) -> Result<PublishCreateResult, LocalPublishError> {
                self.store.lock().expect("store").insert(
                    request.target.origin_key.clone(),
                    b"te-graph-bytes".to_vec(),
                );
                *self.behavior.lock().expect("behavior") =
                    RouteBehavior::FailReadbackAfterPublish {
                        key: request.target.origin_key.clone(),
                        status: 503,
                    };
                Ok(PublishCreateResult::AlreadyExists)
            }
        }

        let backend = AlreadyExistsWith503 {
            store: Arc::clone(&server.store),
            behavior: Arc::clone(&server.behavior),
        };
        let err = publish_local_one(
            &target,
            &local_path,
            &backend,
            &tmp.path().join("readback"),
            &provenance,
            &server.base_url,
            &loopback_policy(),
        )
        .expect_err("503 during AlreadyExists readback must fail");
        assert!(
            matches!(err, LocalPublishError::OriginProbeFailed { .. }),
            "expected retryable OriginProbeFailed, got {err:?}"
        );
        assert!(
            !provenance.exists(),
            "503 post-race readback must append zero provenance rows"
        );
    }
}

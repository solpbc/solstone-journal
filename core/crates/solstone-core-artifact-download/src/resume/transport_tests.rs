// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use sha2::{Digest, Sha256};
use std::net::TcpListener;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Barrier, Mutex};
use std::thread;
use std::time::Instant;

struct Server {
    url: String,
    requests: Arc<Mutex<Vec<String>>>,
    worker: thread::JoinHandle<()>,
}

impl Server {
    fn new(responses: Vec<Vec<u8>>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let url = format!("http://{}/file", listener.local_addr().unwrap());
        let requests = Arc::new(Mutex::new(Vec::new()));
        let observed = requests.clone();
        let worker = thread::spawn(move || {
            for response in responses {
                let deadline = Instant::now() + Duration::from_secs(5);
                let (mut connection, _) = loop {
                    match listener.accept() {
                        Ok(connection) => break connection,
                        Err(error)
                            if error.kind() == io::ErrorKind::WouldBlock
                                && Instant::now() < deadline =>
                        {
                            thread::sleep(Duration::from_millis(10))
                        }
                        result => panic!("expected artifact request: {result:?}"),
                    }
                };
                // Windows hands back a socket that inherits the listener's
                // non-blocking mode; read it blocking with a timeout everywhere.
                connection.set_nonblocking(false).unwrap();
                connection
                    .set_read_timeout(Some(Duration::from_secs(2)))
                    .unwrap();
                let mut request = Vec::new();
                while !request.ends_with(b"\r\n\r\n") {
                    let mut byte = [0];
                    connection.read_exact(&mut byte).unwrap();
                    request.push(byte[0]);
                    assert!(request.len() < 16 * 1024);
                }
                observed
                    .lock()
                    .unwrap()
                    .push(String::from_utf8(request).unwrap().to_ascii_lowercase());
                connection.write_all(&response).unwrap();
            }
        });
        Self {
            url,
            requests,
            worker,
        }
    }

    fn finish(self) -> Vec<String> {
        self.worker.join().unwrap();
        Arc::try_unwrap(self.requests)
            .unwrap()
            .into_inner()
            .unwrap()
    }
}

fn response(status: &str, headers: &str, body: &[u8]) -> Vec<u8> {
    let mut bytes = format!("HTTP/1.1 {status}\r\nConnection: close\r\n{headers}\r\n").into_bytes();
    bytes.extend_from_slice(body);
    bytes
}

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn fetch(server: &Server, target: &Path, pin: &[u8]) -> Result<bool, ArchiveError> {
    download_verified_url_internal(
        &server.url,
        &digest(pin),
        Some(pin.len() as u64),
        target,
        &DownloadHostPolicy {
            allowed_hosts: &["127.0.0.1"],
            allow_http: true,
        },
        &mut |_, _| {},
        None,
    )
}

fn seed(target: &Path, pin: &[u8], prefix: &[u8]) -> (PathBuf, PathBuf) {
    let (partial, metadata, mut binding) = partial_paths(target, &digest(pin)).unwrap();
    binding.size_bytes = Some(pin.len() as u64);
    fs::write(&partial, prefix).unwrap();
    fs::write(&metadata, serde_json::to_vec(&binding).unwrap()).unwrap();
    (partial, metadata)
}

fn cancelled(error: ArchiveError) {
    assert!(matches!(error, ArchiveError::Io(error) if error.kind() == io::ErrorKind::Interrupted));
}

#[test]
fn cancellation_before_download_does_not_create_a_destination_or_partial() {
    let root = tempfile::tempdir().unwrap();
    let target = root.path().join("absent/model");
    cancelled(
        download_verified_url_internal(
            "http://127.0.0.1:1/file",
            &digest(b"abcd"),
            Some(4),
            &target,
            &DownloadHostPolicy {
                allowed_hosts: &["127.0.0.1"],
                allow_http: true,
            },
            &mut |_, _| panic!("cancelled download made progress"),
            Some(&|| true),
        )
        .unwrap_err(),
    );
    assert!(!target.parent().unwrap().exists());
}

#[test]
fn cancellation_mid_transfer_preserves_a_pinned_prefix_for_ordinary_resume() {
    let root = tempfile::tempdir().unwrap();
    let target = root.path().join("model");
    let bytes = vec![b'x'; 128 * 1024];
    let server = Server::new(vec![response(
        "200 OK",
        &format!("Content-Length: {}\r\n", bytes.len()),
        &bytes,
    )]);
    let stop = AtomicBool::new(false);
    cancelled(
        download_verified_url_internal(
            &server.url,
            &digest(&bytes),
            Some(bytes.len() as u64),
            &target,
            &DownloadHostPolicy {
                allowed_hosts: &["127.0.0.1"],
                allow_http: true,
            },
            &mut |received, _| {
                if received > 0 {
                    stop.store(true, Ordering::Release);
                }
            },
            Some(&|| stop.load(Ordering::Acquire)),
        )
        .unwrap_err(),
    );
    server.finish();
    assert!(!target.exists());
    let prefix = retained_prefix_bytes(&target, &digest(&bytes), bytes.len() as u64) as usize;
    assert!(prefix > 0 && prefix < bytes.len());
    let (partial, _, _) = partial_paths(&target, &digest(&bytes)).unwrap();
    assert_eq!(fs::read(partial).unwrap(), bytes[..prefix]);
    let server = Server::new(vec![response(
        "206 Partial Content",
        &format!(
            "Content-Range: bytes {}-{}/{}\r\nContent-Length: {}\r\n",
            prefix,
            bytes.len() - 1,
            bytes.len(),
            bytes.len() - prefix
        ),
        &bytes[prefix..],
    )]);
    assert!(fetch(&server, &target, &bytes).unwrap());
    assert_eq!(fs::read(target).unwrap(), bytes);
    assert!(server.finish()[0].contains(&format!("range: bytes={prefix}-\r\n")));
}

#[test]
fn cancellation_while_waiting_for_a_destination_lease_retires_without_fetching() {
    let root = tempfile::tempdir().unwrap();
    let target = root.path().join("model");
    let _held = hold_lock(&target, LockOptions::default()).unwrap();
    let stop = Arc::new(AtomicBool::new(false));
    let cancel = stop.clone();
    let started = Instant::now();
    let worker = thread::spawn(move || {
        download_verified_url_internal(
            "http://127.0.0.1:1/file",
            &digest(b"abcd"),
            Some(4),
            &target,
            &DownloadHostPolicy {
                allowed_hosts: &["127.0.0.1"],
                allow_http: true,
            },
            &mut |_, _| panic!("held-lease download made progress"),
            Some(&|| cancel.load(Ordering::Acquire)),
        )
    });
    thread::sleep(Duration::from_millis(100));
    stop.store(true, Ordering::Release);
    cancelled(worker.join().unwrap().unwrap_err());
    assert!(started.elapsed() < Duration::from_secs(2));
}

#[test]
fn idle_reads_remain_resumable_network_failures_or_cancel_without_losing_the_prefix() {
    for should_cancel in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let target = root.path().join("model");
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/file", listener.local_addr().unwrap());
        let (ready_tx, ready_rx) = std::sync::mpsc::channel();
        let (release_tx, release_rx) = std::sync::mpsc::channel();
        let server = thread::spawn(move || {
            let (mut connection, _) = listener.accept().unwrap();
            connection
                .set_read_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            let mut request = Vec::new();
            while !request.ends_with(b"\r\n\r\n") {
                let mut byte = [0];
                connection.read_exact(&mut byte).unwrap();
                request.push(byte[0]);
            }
            connection
                .write_all(&response("200 OK", "Content-Length: 4\r\n", b"ab"))
                .unwrap();
            ready_tx.send(()).unwrap();
            release_rx.recv_timeout(Duration::from_secs(6)).unwrap();
        });
        let stop = Arc::new(AtomicBool::new(false));
        let cancel = stop.clone();
        let worker_target = target.clone();
        let worker = thread::spawn(move || {
            download_verified_url_internal(
                &url,
                &digest(b"abcd"),
                Some(4),
                &worker_target,
                &DownloadHostPolicy {
                    allowed_hosts: &["127.0.0.1"],
                    allow_http: true,
                },
                &mut |_, _| {},
                Some(&|| cancel.load(Ordering::Acquire)),
            )
        });
        ready_rx.recv_timeout(Duration::from_secs(3)).unwrap();
        // Let the first body bytes reach the partial before cancelling a blocked read.
        thread::sleep(Duration::from_millis(100));
        let stopped = Instant::now();
        stop.store(should_cancel, Ordering::Release);
        let result = worker.join().unwrap();
        release_tx.send(()).unwrap();
        server.join().unwrap();
        if should_cancel {
            cancelled(result.unwrap_err());
        } else {
            assert!(matches!(
                result.unwrap_err(),
                ArchiveError::OriginUnavailable { .. }
            ));
        }
        assert!(stopped.elapsed() < Duration::from_secs(4));
        assert_eq!(retained_prefix_bytes(&target, &digest(b"abcd"), 4), 2);
        assert!(!target.exists());
        let server = Server::new(vec![response(
            "206 Partial Content",
            "Content-Range: bytes 2-3/4\r\nContent-Length: 2\r\n",
            b"cd",
        )]);
        assert!(fetch(&server, &target, b"abcd").unwrap());
        assert_eq!(fs::read(target).unwrap(), b"abcd");
        server.finish();
    }
}

#[test]
fn truncated_transfer_resumes_exact_prefix_and_reuses_completed_cache() {
    for first in [
        response("200 OK", "Content-Length: 4\r\n", b"ab"),
        response("200 OK", "", b"ab"),
    ] {
        let root = tempfile::tempdir().unwrap();
        let target = root.path().join("model");
        let server = Server::new(vec![
            first,
            response(
                "206 Partial Content",
                "Content-Range: bytes 2-3/4\r\nContent-Length: 2\r\n",
                b"cd",
            ),
        ]);
        assert!(fetch(&server, &target, b"abcd").is_err());
        assert_eq!(retained_prefix_bytes(&target, &digest(b"abcd"), 4), 2);
        assert!(fetch(&server, &target, b"abcd").unwrap());
        assert!(!fetch(&server, &target, b"abcd").unwrap());
        assert_eq!(fs::read(&target).unwrap(), b"abcd");
        let requests = server.finish();
        assert_eq!(requests.len(), 2);
        assert!(!requests[0].contains("range:"));
        assert!(requests[1].contains("range: bytes=2-\r\n"));
        assert!(
            requests
                .iter()
                .all(|request| request.contains("accept-encoding: identity\r\n"))
        );
    }
}

#[test]
fn ignored_range_restarts_and_redirected_range_keeps_its_binding() {
    for redirected in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let target = root.path().join("model");
        seed(&target, b"abcd", b"ab");
        let responses = if redirected {
            vec![
                response("302 Found", "Location: /next\r\nContent-Length: 0\r\n", b""),
                response(
                    "206 Partial Content",
                    "Content-Range: bytes 2-3/4\r\nContent-Length: 2\r\n",
                    b"cd",
                ),
            ]
        } else {
            vec![response("200 OK", "Content-Length: 4\r\n", b"abcd")]
        };
        let server = Server::new(responses);
        assert!(fetch(&server, &target, b"abcd").unwrap());
        assert_eq!(fs::read(target).unwrap(), b"abcd");
        assert!(
            server
                .finish()
                .iter()
                .all(|request| request.contains("range: bytes=2-\r\n"))
        );
    }
}

fn fetch_with_receipt(
    url: &str,
    target: &Path,
    pin: &[u8],
    progress: &mut dyn FnMut(FetchProgress),
) -> Result<FetchReceipt, ArchiveError> {
    fetch_verified_url(
        url,
        &digest(pin),
        Some(pin.len() as u64),
        target,
        &DownloadHostPolicy {
            allowed_hosts: &["127.0.0.1"],
            allow_http: true,
        },
        progress,
        None,
    )
}

#[test]
fn a_transfer_reports_the_starting_point_the_origin_answered_with() {
    let whole = response("200 OK", "Content-Length: 4\r\n", b"abcd");
    let rest = response(
        "206 Partial Content",
        "Content-Range: bytes 2-3/4\r\nContent-Length: 2\r\n",
        b"cd",
    );
    for (label, retained, answer, resumed) in [
        ("nothing retained", &b""[..], whole.clone(), 0),
        ("range honored", &b"ab"[..], rest, 2),
        ("range ignored", &b"ab"[..], whole, 0),
    ] {
        let root = tempfile::tempdir().unwrap();
        let target = root.path().join("model");
        if !retained.is_empty() {
            seed(&target, b"abcd", retained);
        }
        let server = Server::new(vec![answer]);
        let mut seen = Vec::new();
        let receipt =
            fetch_with_receipt(&server.url, &target, b"abcd", &mut |at| seen.push(at)).unwrap();
        assert_eq!(
            receipt,
            FetchReceipt {
                published: true,
                resumed_bytes: resumed,
                transferred_bytes: 4 - resumed,
            },
            "{label}"
        );
        assert!(seen.iter().all(|at| at.resumed_bytes == resumed), "{label}");
        if resumed > 0 {
            assert_eq!(seen[0].received_bytes, resumed, "{label}");
        }
        assert_eq!(seen.last().unwrap().received_bytes, 4, "{label}");
        assert_eq!(fs::read(&target).unwrap(), b"abcd", "{label}");
        assert_eq!(server.finish().len(), 1, "{label}");
    }
}

// The first value of a restarted transfer can equal the length of the partial
// it replaced. One byte is sent and the rest is held until the client reports
// it, so the first read can only be that byte.
#[test]
fn a_restart_whose_first_block_matches_the_old_partial_is_not_a_resume() {
    let root = tempfile::tempdir().unwrap();
    let target = root.path().join("model");
    seed(&target, b"abcd", b"a");
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/file", listener.local_addr().unwrap());
    let (reported_tx, reported_rx) = std::sync::mpsc::channel();
    let server = thread::spawn(move || {
        let (mut connection, _) = listener.accept().unwrap();
        connection
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        let mut request = Vec::new();
        while !request.ends_with(b"\r\n\r\n") {
            let mut byte = [0];
            connection.read_exact(&mut byte).unwrap();
            request.push(byte[0]);
        }
        connection
            .write_all(&response("200 OK", "Content-Length: 4\r\n", b"a"))
            .unwrap();
        reported_rx.recv_timeout(Duration::from_secs(6)).unwrap();
        connection.write_all(b"bcd").unwrap();
        String::from_utf8(request).unwrap().to_ascii_lowercase()
    });
    let mut seen = Vec::new();
    let receipt = fetch_with_receipt(&url, &target, b"abcd", &mut |at| {
        if seen.is_empty() {
            reported_tx.send(()).unwrap();
        }
        seen.push(at);
    })
    .unwrap();
    assert!(server.join().unwrap().contains("range: bytes=1-\r\n"));
    assert_eq!(
        seen[0],
        FetchProgress {
            received_bytes: 1,
            resumed_bytes: 0,
        }
    );
    assert!(seen.iter().all(|at| at.resumed_bytes == 0));
    assert_eq!(
        receipt,
        FetchReceipt {
            published: true,
            resumed_bytes: 0,
            transferred_bytes: 4,
        }
    );
    assert_eq!(fs::read(&target).unwrap(), b"abcd");
}

#[test]
fn invalid_resume_framing_and_redirects_preserve_the_prefix_and_incumbent() {
    for (status, headers, body) in [
        (
            "206 Partial Content",
            "Content-Range: bytes 1-2/4\r\nContent-Length: 2\r\n",
            &b"cd"[..],
        ),
        (
            "206 Partial Content",
            "Content-Range: bytes 2-3/*\r\nContent-Length: 2\r\n",
            &b"cd"[..],
        ),
        (
            "206 Partial Content",
            "Content-Range: bytes 2-3/4\r\nContent-Length: 3\r\n",
            &b"cde"[..],
        ),
        (
            "206 Partial Content",
            "Content-Range: bytes 2-3/4\r\nContent-Encoding: gzip\r\nContent-Length: 2\r\n",
            &b"cd"[..],
        ),
        (
            "416 Range Not Satisfiable",
            "Content-Range: bytes */4\r\nContent-Length: 0\r\n",
            &b""[..],
        ),
        (
            "302 Found",
            "Location: http://localhost:1/file\r\nContent-Length: 0\r\n",
            &b""[..],
        ),
    ] {
        let root = tempfile::tempdir().unwrap();
        let target = root.path().join("model");
        fs::write(&target, b"old!").unwrap();
        let (partial, _) = seed(&target, b"abcd", b"ab");
        let server = Server::new(vec![response(status, headers, body)]);
        assert!(fetch(&server, &target, b"abcd").is_err(), "{headers}");
        assert_eq!(fs::read(partial).unwrap(), b"ab");
        assert_eq!(fs::read(target).unwrap(), b"old!");
        assert_eq!(server.finish().len(), 1);
    }
}

#[test]
fn bad_full_digest_resets_without_replacing_the_incumbent() {
    let root = tempfile::tempdir().unwrap();
    let target = root.path().join("model");
    fs::write(&target, b"old!").unwrap();
    let server = Server::new(vec![response("200 OK", "Content-Length: 4\r\n", b"bad!")]);
    assert!(matches!(
        fetch(&server, &target, b"abcd"),
        Err(ArchiveError::DigestMismatch { .. })
    ));
    assert_eq!(retained_prefix_bytes(&target, &digest(b"abcd"), 4), 0);
    assert_eq!(fs::read(target).unwrap(), b"old!");
    assert_eq!(server.finish().len(), 1);
}

#[test]
fn changed_pins_and_malformed_metadata_do_not_mix_or_block_retry() {
    let root = tempfile::tempdir().unwrap();
    let target = root.path().join("model");
    let (old_partial, _) = seed(&target, b"old!", b"ol");
    let (partial, meta) = seed(&target, b"abcd", b"untrusted");
    fs::write(&meta, b"{").unwrap();
    let server = Server::new(vec![response("200 OK", "Content-Length: 4\r\n", b"abcd")]);
    assert!(fetch(&server, &target, b"abcd").unwrap());
    assert_eq!(fs::read(old_partial).unwrap(), b"ol");
    assert!(!partial.exists());
    let preserved = fs::read_dir(root.path())
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .find(|path| path.is_dir())
        .unwrap();
    assert_eq!(fs::read(preserved.join("payload")).unwrap(), b"untrusted");
    assert_eq!(fs::read(preserved.join("binding.json")).unwrap(), b"{");
    assert!(!server.finish()[0].contains("range:"));
}

#[test]
fn simultaneous_writers_share_one_verified_publication() {
    let root = tempfile::tempdir().unwrap();
    let target = root.path().join("model");
    let server = Server::new(vec![response("200 OK", "Content-Length: 4\r\n", b"abcd")]);
    let barrier = Arc::new(Barrier::new(3));
    let workers = (0..2)
        .map(|_| {
            let target = target.clone();
            let url = server.url.clone();
            let barrier = barrier.clone();
            thread::spawn(move || {
                barrier.wait();
                download_verified_url_internal(
                    &url,
                    &digest(b"abcd"),
                    Some(4),
                    &target,
                    &DownloadHostPolicy {
                        allowed_hosts: &["127.0.0.1"],
                        allow_http: true,
                    },
                    &mut |_, _| {},
                    None,
                )
                .unwrap()
            })
        })
        .collect::<Vec<_>>();
    barrier.wait();
    let mut fetched = workers
        .into_iter()
        .map(|worker| worker.join().unwrap())
        .collect::<Vec<_>>();
    fetched.sort();
    assert_eq!(fetched, [false, true]);
    assert_eq!(server.finish().len(), 1);
}

// A slow download used to die once the header timeout lapsed mid-body. The
// bound is per wait: a transfer that keeps sending runs past it, and a silence
// longer than it fails resumably.
#[test]
fn a_flowing_transfer_outlasts_the_idle_bound_and_a_silence_does_not() {
    for stall in [true, false] {
        let root = tempfile::tempdir().unwrap();
        let target = root.path().join("model");
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/file", listener.local_addr().unwrap());
        let gap = IDLE_BOUND * 6 / 10;
        let server = thread::spawn(move || {
            let (mut connection, _) = listener.accept().unwrap();
            connection
                .set_read_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            let mut request = Vec::new();
            while !request.ends_with(b"\r\n\r\n") {
                let mut byte = [0];
                connection.read_exact(&mut byte).unwrap();
                request.push(byte[0]);
            }
            connection
                .write_all(&response("200 OK", "Content-Length: 4\r\n", b""))
                .unwrap();
            for (index, byte) in b"abcd".iter().enumerate() {
                if stall && index == 2 {
                    // Hold the connection open well past the bound.
                    thread::sleep(IDLE_BOUND * 4);
                    return;
                }
                connection.write_all(&[*byte]).unwrap();
                thread::sleep(gap);
            }
        });
        let started = Instant::now();
        let result = download_verified_url_internal(
            &url,
            &digest(b"abcd"),
            Some(4),
            &target,
            &DownloadHostPolicy {
                allowed_hosts: &["127.0.0.1"],
                allow_http: true,
            },
            &mut |_, _| {},
            None,
        );
        let elapsed = started.elapsed();
        server.join().unwrap();
        if stall {
            assert!(result.is_err());
            // The client gave up on its own bound, not when the server closed.
            assert!(elapsed < gap * 2 + IDLE_BOUND * 2, "{elapsed:?}");
            assert_eq!(retained_prefix_bytes(&target, &digest(b"abcd"), 4), 2);
            assert!(!target.exists());
        } else {
            assert!(result.unwrap());
            assert!(elapsed > IDLE_BOUND, "{elapsed:?}");
            assert_eq!(fs::read(&target).unwrap(), b"abcd");
        }
    }
}

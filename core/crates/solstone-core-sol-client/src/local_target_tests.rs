// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#![cfg(all(test, feature = "full-tests"))]

use super::*;
use crate::transport::{FormField, HttpMethod, MultipartFile, TimeoutPolicy};
use solstone_core_local_endpoint::{self as endpoint, RUNTIME_ROUTE, RuntimeRecord};
use std::io::{self, BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

fn tcp_listener() -> TcpListener {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    listener
}

fn accept<T>(mut try_accept: impl FnMut() -> io::Result<T>) -> T {
    let deadline = Instant::now() + Duration::from_secs(4);
    loop {
        match try_accept() {
            Ok(connection) => return connection,
            Err(error)
                if error.kind() == io::ErrorKind::WouldBlock && Instant::now() < deadline =>
            {
                std::thread::sleep(Duration::from_millis(5));
            }
            Err(error) => panic!("test listener did not receive a connection: {error}"),
        }
    }
}

fn runtime_response(root: &Path) -> Vec<u8> {
    serde_json::to_vec(&RuntimeRecord {
        journal_root: root.canonicalize().unwrap(),
        generation: "test-runtime".into(),
        pid: std::process::id(),
        process_start_time: JsonValue::Null,
        tcp_port: 0,
        socket_path: PathBuf::new(),
    })
    .unwrap()
}

fn request(stream: &mut impl Read) -> (String, Vec<u8>) {
    let mut reader = BufReader::new(stream);
    let mut request_line = String::new();
    reader.read_line(&mut request_line).unwrap();
    if request_line.is_empty() {
        return (request_line, Vec::new());
    }
    let mut length = 0;
    loop {
        let mut header = String::new();
        assert!(reader.read_line(&mut header).unwrap() > 0);
        if header == "\r\n" {
            break;
        }
        if let Some((key, value)) = header.split_once(':')
            && key.eq_ignore_ascii_case("content-length")
        {
            length = value.trim().parse().unwrap();
        }
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body).unwrap();
    (request_line, body)
}

fn answer(stream: &mut impl Write, status: u16, body: &[u8], connection: &str) {
    let mut response = format!(
        "HTTP/1.1 {status} response\r\nContent-Length: {}\r\n{connection}\r\n",
        body.len()
    )
    .into_bytes();
    response.extend_from_slice(body);
    stream.write_all(&response).unwrap();
    stream.flush().unwrap();
}

fn probe(stream: &mut (impl Read + Write), status: u16, body: &[u8]) {
    assert_eq!(
        request(stream).0,
        format!("GET {RUNTIME_ROUTE} HTTP/1.1\r\n")
    );
    answer(stream, status, body, "");
}

fn assert_no_request(stream: &mut impl Read) {
    match stream.read(&mut [0]) {
        Ok(0) => {}
        Err(error)
            if matches!(
                error.kind(),
                io::ErrorKind::ConnectionReset | io::ErrorKind::BrokenPipe
            ) => {}
        result => panic!("expected the client to close without sending a request: {result:?}"),
    }
}

fn save(transport: &UreqHttpTransport) -> Result<HttpResponse, ClientError> {
    transport
        .upload_stream(UploadRequest {
            path: "/import/save".into(),
            files: vec![MultipartFile {
                field_name: "file".into(),
                filename: "fixture.txt".into(),
                content_type: Some("text/plain".into()),
                body: UploadSource::from_bytes(b"synthetic fixture payload".to_vec()),
            }],
            data: vec![FormField {
                name: "source".into(),
                value: "test".into(),
            }],
            headers: vec![],
            boundary: None,
            policy: TimeoutPolicy::StreamingUpload,
        })
        .map_err(|error| match error {
            UploadError::Http(error) => error,
            UploadError::Source(error) => panic!("in-memory upload fixture failed: {error}"),
        })
}

fn get_status(transport: &UreqHttpTransport) -> Result<HttpResponse, ClientError> {
    transport.request(ApiRequest {
        method: HttpMethod::Get,
        path: "/app/network/api/status".into(),
        params: vec![],
        json: None,
        headers: vec![],
        policy: TimeoutPolicy::Api,
    })
}

fn request_with_open_timeout(transport: &UreqHttpTransport) -> Result<HttpResponse, ClientError> {
    transport.request(ApiRequest {
        method: HttpMethod::Get,
        path: "/app/network/api/status".into(),
        params: vec![],
        json: None,
        headers: vec![],
        policy: TimeoutPolicy::SseOpen,
    })
}

fn supervised_tcp(port: u16, root: &Path) -> UreqHttpTransport {
    UreqHttpTransport::for_environment_with(
        5015,
        false,
        |name| match name {
            "SOLSTONE_JOURNAL" | endpoint::INTERNAL_ROOT_ENV => Some(root.into()),
            endpoint::INTERNAL_PORT_ENV => Some(port.to_string().into()),
            _ => None,
        },
        || Ok(None),
        |_| Ok(None),
    )
}

#[test]
fn implicit_port_is_never_contacted() {
    let listener = tcp_listener();
    let port = i64::from(listener.local_addr().unwrap().port());
    let journal = tempfile::tempdir().unwrap();
    let transport = UreqHttpTransport::for_environment_with(
        port,
        false,
        |name| (name == "SOLSTONE_JOURNAL").then(|| journal.path().into()),
        || Ok(None),
        |_| Ok(None),
    );
    assert!(matches!(
        save(&transport),
        Err(ClientError::LocalTargetUnavailable)
    ));
    assert_eq!(
        listener.accept().unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );
}

#[test]
fn supervised_tcp_only_uploads_on_a_matching_connection() {
    for matches_root in [false, true] {
        let selected = tempfile::tempdir().unwrap();
        let other = tempfile::tempdir().unwrap();
        let listener = tcp_listener();
        let port = listener.local_addr().unwrap().port();
        let transport = supervised_tcp(port, selected.path());
        let record = runtime_response(if matches_root {
            selected.path()
        } else {
            other.path()
        });

        std::thread::scope(|scope| {
            let server = scope.spawn(|| {
                let (mut stream, _) = accept(|| listener.accept());
                stream.set_nonblocking(false).unwrap();
                stream
                    .set_read_timeout(Some(Duration::from_secs(4)))
                    .unwrap();
                probe(&mut stream, 200, &record);
                if matches_root {
                    let (line, body) = request(&mut stream);
                    assert_eq!(line, "POST /import/save HTTP/1.1\r\n");
                    assert!(
                        body.windows(25)
                            .any(|part| part == b"synthetic fixture payload")
                    );
                    answer(&mut stream, 201, b"{}", "Connection: close\r\n");
                } else {
                    assert_no_request(&mut stream);
                }
            });
            let result = save(&transport);
            if matches_root {
                assert_eq!(result.unwrap().status, 201);
            } else {
                assert!(matches!(result, Err(ClientError::LocalTargetUnavailable)));
            }
            server.join().unwrap();
        });
    }
}

#[test]
fn only_explicit_tcp_reports_closed_access_from_a_complete_probe() {
    let closed =
        br#"{"reason_code":"local_access_closed","error":"untrusted","detail":"untrusted"}"#;
    for (explicit, status, body, reports_closed) in [
        (true, 409, closed.as_slice(), true),
        (false, 409, closed, false),
        (true, 403, closed, false),
        (true, 409, br#"{"reason_code":"other"}"#, false),
        (true, 409, br#"["local_access_closed"]"#, false),
        (
            true,
            409,
            b"{\"reason_code\":\"local_access_closed\",\"detail\":\"\xff\"}",
            false,
        ),
        (true, 409, &closed[..closed.len() - 1], false),
    ] {
        let selected = tempfile::tempdir().unwrap();
        let listener = tcp_listener();
        let port = listener.local_addr().unwrap().port();
        let transport = if explicit {
            UreqHttpTransport::for_environment_with(
                port.into(),
                true,
                |name| (name == "SOLSTONE_JOURNAL").then(|| selected.path().into()),
                || panic!("unexpected socket lookup"),
                |_| panic!("unexpected socket lookup"),
            )
        } else {
            supervised_tcp(port, selected.path())
        };
        std::thread::scope(|scope| {
            scope.spawn(|| {
                let (mut stream, _) = accept(|| listener.accept());
                stream.set_nonblocking(false).unwrap();
                stream
                    .set_read_timeout(Some(Duration::from_secs(4)))
                    .unwrap();
                probe(&mut stream, status, body);
                assert_no_request(&mut stream);
            });
            let error = get_status(&transport).unwrap_err();
            assert_eq!(
                error,
                if reports_closed {
                    ClientError::LocalAccessClosed
                } else {
                    ClientError::LocalTargetUnavailable
                }
            );
        });
    }
}

#[test]
fn explicit_tcp_without_a_root_works_with_a_legacy_listener() {
    let listener = tcp_listener();
    let port = i64::from(listener.local_addr().unwrap().port());
    let transport = UreqHttpTransport::for_environment_with(
        port,
        true,
        |_| None,
        || panic!("an explicit TCP selection does not need IPC discovery"),
        |_| panic!("an explicit TCP selection does not need journal socket lookup"),
    );
    std::thread::scope(|scope| {
        scope.spawn(|| {
            let (mut stream, _) = accept(|| listener.accept());
            stream.set_nonblocking(false).unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(4)))
                .unwrap();
            assert_eq!(request(&mut stream).0, "POST /import/save HTTP/1.1\r\n");
            answer(&mut stream, 201, b"{}", "Connection: close\r\n");
        });
        assert_eq!(save(&transport).unwrap().status, 201);
    });
}

#[test]
fn contradicting_roots_never_open_a_connection() {
    let selected = tempfile::tempdir().unwrap();
    let internal = tempfile::tempdir().unwrap();
    let transport = UreqHttpTransport::for_environment_with(
        5015,
        true,
        |name| match name {
            "SOLSTONE_JOURNAL" => Some(selected.path().into()),
            endpoint::INTERNAL_ROOT_ENV => Some(internal.path().into()),
            _ => None,
        },
        || panic!("contradictory roots must fail before endpoint selection"),
        |_| panic!("contradictory roots must fail before journal socket lookup"),
    );
    assert!(matches!(
        save(&transport),
        Err(ClientError::LocalTargetUnavailable)
    ));
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
fn a_socket_for_another_journal_receives_no_upload() {
    use std::os::unix::net::UnixListener;

    let scratch = tempfile::tempdir().unwrap();
    let selected = scratch.path();
    let other = tempfile::tempdir().unwrap();
    let path = scratch.path().join("journal.sock");
    let listener = UnixListener::bind(&path).unwrap();
    listener.set_nonblocking(true).unwrap();
    let path_for_journal = path.clone();
    let transport = UreqHttpTransport::for_environment_with(
        5015,
        false,
        |name| (name == "SOLSTONE_JOURNAL").then(|| selected.into()),
        || Ok(Some(path)),
        |_| Ok(Some(path_for_journal)),
    );
    std::thread::scope(|scope| {
        scope.spawn(|| {
            let (mut stream, _) = accept(|| listener.accept());
            stream.set_nonblocking(false).unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(4)))
                .unwrap();
            probe(&mut stream, 200, &runtime_response(other.path()));
            assert_no_request(&mut stream);
        });
        assert!(matches!(
            save(&transport),
            Err(ClientError::LocalTargetUnavailable)
        ));
    });
}

#[test]
fn connection_closing_after_probe_does_not_send_an_upload() {
    let selected = tempfile::tempdir().unwrap();
    let listener = tcp_listener();
    let transport = supervised_tcp(listener.local_addr().unwrap().port(), selected.path());
    std::thread::scope(|scope| {
        scope.spawn(|| {
            let (mut stream, _) = accept(|| listener.accept());
            stream.set_nonblocking(false).unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(4)))
                .unwrap();
            assert_eq!(
                request(&mut stream).0,
                format!("GET {RUNTIME_ROUTE} HTTP/1.1\r\n")
            );
            answer(
                &mut stream,
                200,
                &runtime_response(selected.path()),
                "Connection: close\r\n",
            );
            assert_no_request(&mut stream);
        });
        assert!(matches!(
            save(&transport),
            Err(ClientError::LocalTargetUnavailable)
        ));
    });
}

#[test]
fn abrupt_disconnect_after_probe_does_not_open_a_second_connection() {
    let selected = tempfile::tempdir().unwrap();
    let listener = tcp_listener();
    let transport = supervised_tcp(listener.local_addr().unwrap().port(), selected.path());
    std::thread::scope(|scope| {
        scope.spawn(|| {
            let (mut stream, _) = accept(|| listener.accept());
            stream.set_nonblocking(false).unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(4)))
                .unwrap();
            probe(&mut stream, 200, &runtime_response(selected.path()));
            stream.shutdown(std::net::Shutdown::Both).unwrap();
        });
        assert!(save(&transport).is_err());
    });
    assert_eq!(
        listener.accept().unwrap_err().kind(),
        io::ErrorKind::WouldBlock
    );
}

#[test]
fn explicit_tcp_with_only_public_root_is_also_verified() {
    let selected = tempfile::tempdir().unwrap();
    let listener = tcp_listener();
    let transport = UreqHttpTransport::for_environment_with(
        i64::from(listener.local_addr().unwrap().port()),
        true,
        |name| (name == "SOLSTONE_JOURNAL").then(|| selected.path().into()),
        || panic!("TCP was requested"),
        |_| panic!("TCP was requested"),
    );
    std::thread::scope(|scope| {
        scope.spawn(|| {
            let (mut stream, _) = accept(|| listener.accept());
            stream.set_nonblocking(false).unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(4)))
                .unwrap();
            probe(&mut stream, 200, &runtime_response(selected.path()));
            assert_eq!(request(&mut stream).0, "POST /import/start HTTP/1.1\r\n");
            answer(&mut stream, 200, b"{}", "Connection: close\r\n");
        });
        let started = transport.request(ApiRequest {
            method: HttpMethod::Post,
            path: "/import/start".into(),
            params: vec![],
            json: Some(serde_json::json!({"fixture": "synthetic"})),
            headers: vec![],
            policy: TimeoutPolicy::Api,
        });
        assert_eq!(started.unwrap().status, 200);
    });
}

#[test]
fn stopped_default_endpoint_returns_unreachable_without_contacting_implicit_port() {
    let listener = tcp_listener();
    let port = i64::from(listener.local_addr().unwrap().port());
    let configured = tempfile::tempdir().unwrap();
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    let scratch = tempfile::tempdir().unwrap();
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    let missing_endpoint = scratch.path().join("journal.sock");
    #[cfg(windows)]
    let missing_endpoint = PathBuf::from(format!(
        r"\\.\pipe\solstone-stopped-default-{}",
        std::process::id()
    ));

    for journal in [None, Some(configured.path())] {
        let ep = missing_endpoint.clone();
        let ep_for_journal = missing_endpoint.clone();
        let transport = UreqHttpTransport::for_environment_with(
            port,
            false,
            |name| {
                if name == "SOLSTONE_JOURNAL" {
                    journal.map(Into::into)
                } else {
                    None
                }
            },
            || Ok(Some(ep)),
            |_| Ok(Some(ep_for_journal)),
        );
        assert!(matches!(
            get_status(&transport),
            Err(ClientError::Unreachable { .. })
        ));
        assert!(matches!(
            save(&transport),
            Err(ClientError::Unreachable { .. })
        ));
        assert!(matches!(
            request_with_open_timeout(&transport),
            Err(ClientError::Unreachable { .. })
        ));
    }
    assert_eq!(
        listener.accept().unwrap_err().kind(),
        io::ErrorKind::WouldBlock
    );
}

#[test]
fn explicit_missing_or_empty_socket_fails_closed_with_and_without_root() {
    let listener = tcp_listener();
    let port = i64::from(listener.local_addr().unwrap().port());
    let scratch = tempfile::tempdir().unwrap();
    let configured = tempfile::tempdir().unwrap();
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    let missing_endpoint = scratch.path().join("explicit-missing.sock");
    #[cfg(windows)]
    let missing_endpoint = PathBuf::from(format!(
        r"\\.\pipe\solstone-explicit-missing-{}",
        std::process::id()
    ));

    for journal in [None, Some(configured.path())] {
        let ep = missing_endpoint.clone();
        let ep_for_journal = missing_endpoint.clone();
        let transport_missing = UreqHttpTransport::for_environment_with(
            port,
            false,
            |name| match name {
                "SOLSTONE_JOURNAL" => journal.map(Into::into),
                endpoint::SOCKET_ENV => Some(missing_endpoint.clone().into()),
                _ => None,
            },
            || Ok(Some(ep)),
            |_| Ok(Some(ep_for_journal)),
        );
        assert!(matches!(
            get_status(&transport_missing),
            Err(ClientError::LocalTargetUnavailable)
        ));
        assert!(matches!(
            save(&transport_missing),
            Err(ClientError::LocalTargetUnavailable)
        ));
        assert!(matches!(
            request_with_open_timeout(&transport_missing),
            Err(ClientError::LocalTargetUnavailable)
        ));

        let transport_empty = UreqHttpTransport::for_environment_with(
            port,
            false,
            |name| match name {
                "SOLSTONE_JOURNAL" => journal.map(Into::into),
                endpoint::SOCKET_ENV => Some(std::ffi::OsString::new()),
                _ => None,
            },
            || Ok(None),
            |_| Ok(None),
        );
        assert!(matches!(
            get_status(&transport_empty),
            Err(ClientError::LocalTargetUnavailable)
        ));
        assert!(matches!(
            save(&transport_empty),
            Err(ClientError::LocalTargetUnavailable)
        ));
        assert!(matches!(
            request_with_open_timeout(&transport_empty),
            Err(ClientError::LocalTargetUnavailable)
        ));
    }

    let nonexistent = scratch.path().join("no-such-journal");
    let transport_bad_root = UreqHttpTransport::for_environment_with(
        port,
        false,
        |name| (name == "SOLSTONE_JOURNAL").then(|| nonexistent.clone().into()),
        || panic!("uncanonicalizable root must fail before endpoint selection"),
        |_| panic!("uncanonicalizable root must fail before journal socket lookup"),
    );
    assert!(matches!(
        get_status(&transport_bad_root),
        Err(ClientError::LocalTargetUnavailable)
    ));

    assert_eq!(
        listener.accept().unwrap_err().kind(),
        io::ErrorKind::WouldBlock
    );
}

#[test]
fn explicit_and_supervised_tcp_distinguish_refused_from_wrong_root() {
    let selected = tempfile::tempdir().unwrap();
    let other = tempfile::tempdir().unwrap();

    // Closed port: ConnectionRefused -> ClientError::Unreachable.
    let closed_listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let closed_port = closed_listener.local_addr().unwrap().port();
    drop(closed_listener);

    // Use SseOpen (10s connect timeout) so Windows loopback TCP's ~2s SYN retry
    // before WSAECONNREFUSED does not race TimeoutPolicy::Api's 2s connect deadline.
    let explicit_stopped = UreqHttpTransport::for_environment_with(
        i64::from(closed_port),
        true,
        |name| (name == "SOLSTONE_JOURNAL").then(|| selected.path().into()),
        || panic!("explicit TCP does not call socket_path"),
        |_| panic!("explicit TCP does not call socket_for_journal"),
    );
    assert!(matches!(
        request_with_open_timeout(&explicit_stopped),
        Err(ClientError::Unreachable { .. })
    ));

    let supervised_stopped = UreqHttpTransport::for_environment_with(
        5015,
        false,
        |name| match name {
            endpoint::INTERNAL_ROOT_ENV => Some(selected.path().into()),
            endpoint::INTERNAL_PORT_ENV => Some(closed_port.to_string().into()),
            endpoint::SOCKET_ENV => Some(std::ffi::OsString::new()),
            _ => None,
        },
        || Ok(None),
        |_| Ok(None),
    );
    assert!(matches!(
        request_with_open_timeout(&supervised_stopped),
        Err(ClientError::Unreachable { .. })
    ));

    // Live listener answering for a different journal -> LocalTargetUnavailable, 0 request bytes.
    for is_explicit in [true, false] {
        let listener = tcp_listener();
        let port = listener.local_addr().unwrap().port();
        let transport = if is_explicit {
            UreqHttpTransport::for_environment_with(
                i64::from(port),
                true,
                |name| (name == "SOLSTONE_JOURNAL").then(|| selected.path().into()),
                || panic!("explicit TCP does not call socket_path"),
                |_| panic!("explicit TCP does not call socket_for_journal"),
            )
        } else {
            UreqHttpTransport::for_environment_with(
                5015,
                false,
                |name| match name {
                    endpoint::INTERNAL_ROOT_ENV => Some(selected.path().into()),
                    endpoint::INTERNAL_PORT_ENV => Some(port.to_string().into()),
                    endpoint::SOCKET_ENV => Some(std::ffi::OsString::new()),
                    _ => None,
                },
                || Ok(None),
                |_| Ok(None),
            )
        };
        let wrong_record = runtime_response(other.path());
        std::thread::scope(|scope| {
            scope.spawn(|| {
                let (mut stream, _) = accept(|| listener.accept());
                stream.set_nonblocking(false).unwrap();
                stream
                    .set_read_timeout(Some(Duration::from_secs(4)))
                    .unwrap();
                probe(&mut stream, 200, &wrong_record);
                assert_no_request(&mut stream);
            });
            assert!(matches!(
                save(&transport),
                Err(ClientError::LocalTargetUnavailable)
            ));
        });
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
fn stale_default_socket_distinguishes_claimed_journal_from_non_configured_and_config_errors() {
    use std::os::unix::net::UnixListener;

    let scratch = tempfile::tempdir().unwrap();
    let configured = tempfile::tempdir().unwrap();
    let other = tempfile::tempdir().unwrap();
    let path = scratch.path().join("journal.sock");
    drop(UnixListener::bind(&path).unwrap());

    let t_unset = UreqHttpTransport::for_environment_with(
        5015,
        false,
        |_| None,
        || Ok(Some(path.clone())),
        |_| panic!("root is unset"),
    );
    assert!(matches!(
        get_status(&t_unset),
        Err(ClientError::Unreachable { .. })
    ));

    let p = path.clone();
    let t_claimed = UreqHttpTransport::for_environment_with(
        5015,
        false,
        |name| (name == "SOLSTONE_JOURNAL").then(|| configured.path().into()),
        || Ok(Some(path.clone())),
        |_| Ok(Some(p)),
    );
    assert!(matches!(
        get_status(&t_claimed),
        Err(ClientError::Unreachable { .. })
    ));

    let t_non_configured = UreqHttpTransport::for_environment_with(
        5015,
        false,
        |name| (name == "SOLSTONE_JOURNAL").then(|| other.path().into()),
        || Ok(Some(path.clone())),
        |_| Ok(None),
    );
    assert!(matches!(
        get_status(&t_non_configured),
        Err(ClientError::LocalTargetUnavailable)
    ));

    let t_config_err = UreqHttpTransport::for_environment_with(
        5015,
        false,
        |name| (name == "SOLSTONE_JOURNAL").then(|| other.path().into()),
        || Ok(Some(path.clone())),
        |_| Err(io::Error::other("malformed config")),
    );
    assert!(matches!(
        get_status(&t_config_err),
        Err(ClientError::LocalTargetUnavailable)
    ));
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
fn stale_and_unlinked_explicit_sockets_fail_closed_with_and_without_root() {
    use std::os::unix::net::UnixListener;

    let scratch = tempfile::tempdir().unwrap();
    let selected = tempfile::tempdir().unwrap();

    // Stale explicit socket (ConnectionRefused).
    let stale = scratch.path().join("stale.sock");
    drop(UnixListener::bind(&stale).unwrap());
    for journal in [None, Some(selected.path())] {
        let s = stale.clone();
        let transport = UreqHttpTransport::for_environment_with(
            5015,
            false,
            |name| match name {
                "SOLSTONE_JOURNAL" => journal.map(Into::into),
                endpoint::SOCKET_ENV => Some(stale.clone().into()),
                _ => None,
            },
            || Ok(Some(s)),
            |_| Ok(Some(stale.clone())),
        );
        assert!(matches!(
            get_status(&transport),
            Err(ClientError::LocalTargetUnavailable)
        ));
    }

    // Socket unlinked after transport construction (NotFound through connector).
    for (explicit_socket, journal, claims_default, expect_unreachable) in [
        (false, None, true, true),
        (false, Some(selected.path()), true, true),
        (false, Some(selected.path()), false, false),
        (true, None, false, false),
        (true, Some(selected.path()), true, false),
    ] {
        let raced = scratch.path().join("raced.sock");
        let listener = UnixListener::bind(&raced).unwrap();
        let s = raced.clone();
        let s_for_journal = raced.clone();
        let transport = UreqHttpTransport::for_environment_with(
            5015,
            false,
            |name| match name {
                "SOLSTONE_JOURNAL" => journal.map(Into::into),
                endpoint::SOCKET_ENV if explicit_socket => Some(raced.clone().into()),
                _ => None,
            },
            || Ok(Some(s)),
            |_| Ok(claims_default.then_some(s_for_journal)),
        );
        drop(listener);
        std::fs::remove_file(&raced).unwrap();
        let result = get_status(&transport);
        if expect_unreachable {
            assert!(
                matches!(result, Err(ClientError::Unreachable { .. })),
                "expected Unreachable, got {result:?}"
            );
        } else {
            assert!(
                matches!(result, Err(ClientError::LocalTargetUnavailable)),
                "expected LocalTargetUnavailable, got {result:?}"
            );
        }
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
fn non_configured_or_unreadable_config_fails_closed_when_absent_but_verifies_live_socket() {
    use std::os::unix::net::UnixListener;

    let scratch = tempfile::tempdir().unwrap();
    let selected = tempfile::tempdir().unwrap();
    let missing = scratch.path().join("absent.sock");

    for is_error in [false, true] {
        let m = missing.clone();
        let transport = UreqHttpTransport::for_environment_with(
            5015,
            false,
            |name| (name == "SOLSTONE_JOURNAL").then(|| selected.path().into()),
            || Ok(Some(m)),
            |_| {
                if is_error {
                    Err(io::Error::other("corrupt config"))
                } else {
                    Ok(None)
                }
            },
        );
        assert!(matches!(
            get_status(&transport),
            Err(ClientError::LocalTargetUnavailable)
        ));
    }

    // Positive twin: live matching socket still verifies and succeeds under Ok(None) / Err(_).
    for is_error in [false, true] {
        let live_path = scratch.path().join(format!("live-{is_error}.sock"));
        let listener = UnixListener::bind(&live_path).unwrap();
        listener.set_nonblocking(true).unwrap();
        let p = live_path.clone();
        let transport = UreqHttpTransport::for_environment_with(
            5015,
            false,
            |name| (name == "SOLSTONE_JOURNAL").then(|| selected.path().into()),
            || Ok(Some(p)),
            |_| {
                if is_error {
                    Err(io::Error::other("corrupt config"))
                } else {
                    Ok(None)
                }
            },
        );
        let record = runtime_response(selected.path());
        std::thread::scope(|scope| {
            scope.spawn(|| {
                let (mut stream, _) = accept(|| listener.accept());
                stream.set_nonblocking(false).unwrap();
                stream
                    .set_read_timeout(Some(Duration::from_secs(4)))
                    .unwrap();
                probe(&mut stream, 200, &record);
                assert_eq!(request(&mut stream).0, "POST /import/save HTTP/1.1\r\n");
                answer(&mut stream, 201, b"{}", "Connection: close\r\n");
            });
            assert_eq!(save(&transport).unwrap().status, 201);
        });
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
fn occupied_unreadable_and_raced_socket_paths_fail_closed_with_and_without_root() {
    use std::os::unix::net::UnixListener;

    let scratch = tempfile::tempdir().unwrap();
    let configured = tempfile::tempdir().unwrap();

    let regular = scratch.path().join("regular.sock");
    std::fs::write(&regular, b"not a socket").unwrap();
    let dangling = scratch.path().join("dangling.sock");
    std::os::unix::fs::symlink(scratch.path().join("absent-target"), &dangling).unwrap();
    let not_a_dir_child = regular.join("journal.sock");

    for occupied in [&regular, &dangling, &not_a_dir_child] {
        for journal in [None, Some(configured.path())] {
            let p = occupied.clone();
            let p_for_journal = occupied.clone();
            let transport = UreqHttpTransport::for_environment_with(
                5015,
                false,
                |name| {
                    (name == "SOLSTONE_JOURNAL")
                        .then_some(journal)
                        .flatten()
                        .map(Into::into)
                },
                || Ok(Some(p)),
                |_| Ok(Some(p_for_journal)),
            );
            assert!(
                matches!(
                    get_status(&transport),
                    Err(ClientError::LocalTargetUnavailable)
                ),
                "occupied={occupied:?} journal={journal:?}"
            );
        }
    }

    // Socket passes selection pre-check and is swapped to a regular file or dangling symlink
    // before request() runs (PermissionDenied from local_endpoint::connect).
    for replace_with_symlink in [false, true] {
        for journal in [None, Some(configured.path())] {
            let swapped = scratch
                .path()
                .join(format!("swap-{replace_with_symlink}.sock"));
            let _ = std::fs::remove_file(&swapped);
            let listener = UnixListener::bind(&swapped).unwrap();
            let p = swapped.clone();
            let p_for_journal = swapped.clone();
            let transport = UreqHttpTransport::for_environment_with(
                5015,
                false,
                |name| {
                    (name == "SOLSTONE_JOURNAL")
                        .then_some(journal)
                        .flatten()
                        .map(Into::into)
                },
                || Ok(Some(p)),
                |_| Ok(Some(p_for_journal)),
            );
            drop(listener);
            std::fs::remove_file(&swapped).unwrap();
            if replace_with_symlink {
                std::os::unix::fs::symlink(scratch.path().join("absent"), &swapped).unwrap();
            } else {
                std::fs::write(&swapped, b"squatter").unwrap();
            }
            assert!(
                matches!(
                    get_status(&transport),
                    Err(ClientError::LocalTargetUnavailable)
                ),
                "symlink={replace_with_symlink} journal={journal:?}"
            );
        }
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
fn supervised_child_handles_stale_absent_and_occupied_sockets_consistently() {
    use std::os::unix::net::UnixListener;

    let scratch = tempfile::tempdir().unwrap();
    let selected = tempfile::tempdir().unwrap();

    // 1. Stale supervised socket with INTERNAL_PORT_ENV set -> Unreachable.
    let stale = scratch.path().join("sup-stale.sock");
    drop(UnixListener::bind(&stale).unwrap());
    let s = stale.clone();
    let t_stale = UreqHttpTransport::for_environment_with(
        5015,
        false,
        |name| match name {
            endpoint::INTERNAL_ROOT_ENV => Some(selected.path().into()),
            endpoint::INTERNAL_PORT_ENV => Some("5015".into()),
            endpoint::SOCKET_ENV => Some(stale.clone().into()),
            _ => None,
        },
        || Ok(Some(s)),
        |_| Ok(None),
    );
    assert!(matches!(
        get_status(&t_stale),
        Err(ClientError::Unreachable { .. })
    ));

    // 2. Cleanly absent supervised socket with live matching INTERNAL_PORT_ENV -> succeeds.
    let absent = scratch.path().join("sup-absent.sock");
    let listener = tcp_listener();
    let port = listener.local_addr().unwrap().port();
    let a = absent.clone();
    let t_live_tcp = UreqHttpTransport::for_environment_with(
        5015,
        false,
        |name| match name {
            endpoint::INTERNAL_ROOT_ENV => Some(selected.path().into()),
            endpoint::INTERNAL_PORT_ENV => Some(port.to_string().into()),
            endpoint::SOCKET_ENV => Some(absent.clone().into()),
            _ => None,
        },
        || Ok(Some(a)),
        |_| Ok(None),
    );
    let record = runtime_response(selected.path());
    std::thread::scope(|scope| {
        scope.spawn(|| {
            let (mut stream, _) = accept(|| listener.accept());
            stream.set_nonblocking(false).unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(4)))
                .unwrap();
            probe(&mut stream, 200, &record);
            assert_eq!(request(&mut stream).0, "POST /import/save HTTP/1.1\r\n");
            answer(&mut stream, 201, b"{}", "Connection: close\r\n");
        });
        assert_eq!(save(&t_live_tcp).unwrap().status, 201);
    });

    // 3. Cleanly absent supervised socket with stopped INTERNAL_PORT_ENV -> Unreachable.
    let closed = TcpListener::bind("127.0.0.1:0").unwrap();
    let closed_port = closed.local_addr().unwrap().port();
    drop(closed);
    let a2 = absent.clone();
    let t_stopped_tcp = UreqHttpTransport::for_environment_with(
        5015,
        false,
        |name| match name {
            endpoint::INTERNAL_ROOT_ENV => Some(selected.path().into()),
            endpoint::INTERNAL_PORT_ENV => Some(closed_port.to_string().into()),
            endpoint::SOCKET_ENV => Some(absent.clone().into()),
            _ => None,
        },
        || Ok(Some(a2)),
        |_| Ok(None),
    );
    assert!(matches!(
        get_status(&t_stopped_tcp),
        Err(ClientError::Unreachable { .. })
    ));

    // 4. Cleanly absent supervised socket with INTERNAL_PORT_ENV unset -> Unreachable.
    let a3 = absent.clone();
    let t_no_port = UreqHttpTransport::for_environment_with(
        5015,
        false,
        |name| match name {
            endpoint::INTERNAL_ROOT_ENV => Some(selected.path().into()),
            endpoint::SOCKET_ENV => Some(absent.clone().into()),
            _ => None,
        },
        || Ok(Some(a3)),
        |_| Ok(None),
    );
    assert!(matches!(
        get_status(&t_no_port),
        Err(ClientError::Unreachable { .. })
    ));

    // 5. Occupied supervised socket (regular file or dangling symlink) must fail closed
    // immediately without falling through to a live INTERNAL_PORT_ENV listener.
    let live_decoy = tcp_listener();
    let decoy_port = live_decoy.local_addr().unwrap().port();
    let regular = scratch.path().join("sup-regular.sock");
    std::fs::write(&regular, b"not a socket").unwrap();
    let dangling = scratch.path().join("sup-dangling.sock");
    std::os::unix::fs::symlink(scratch.path().join("absent"), &dangling).unwrap();
    for occupied in [&regular, &dangling] {
        let p = occupied.clone();
        let t_occupied = UreqHttpTransport::for_environment_with(
            5015,
            false,
            |name| match name {
                endpoint::INTERNAL_ROOT_ENV => Some(selected.path().into()),
                endpoint::INTERNAL_PORT_ENV => Some(decoy_port.to_string().into()),
                endpoint::SOCKET_ENV => Some(occupied.clone().into()),
                _ => None,
            },
            || Ok(Some(p)),
            |_| Ok(None),
        );
        assert!(matches!(
            get_status(&t_occupied),
            Err(ClientError::LocalTargetUnavailable)
        ));
    }
    assert_eq!(
        live_decoy.accept().unwrap_err().kind(),
        io::ErrorKind::WouldBlock
    );
}

#[cfg(windows)]
#[test]
fn windows_named_pipe_distinguishes_stopped_explicit_missing_and_wrong_root() {
    use solstone_core_local_endpoint::BlockingPipeServer;
    use std::sync::atomic::{AtomicU64, Ordering};

    static WIN_TARGET_SEQ: AtomicU64 = AtomicU64::new(0);
    let selected = tempfile::tempdir().unwrap();
    let other = tempfile::tempdir().unwrap();

    // Pin Windows's single-active-journal pipe contract: socket_for_journal returns the
    // account pipe for any existing journal directory.
    assert_eq!(
        endpoint::socket_for_journal(selected.path()).unwrap(),
        endpoint::socket_path().unwrap()
    );

    // Live pipe answering for a different journal fails closed with zero request bytes sent.
    let pipe = PathBuf::from(format!(
        r"\\.\pipe\solstone-wrong-root-{}-{}",
        std::process::id(),
        WIN_TARGET_SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    let mut server = BlockingPipeServer::bind(&pipe).unwrap();
    let wrong_record = runtime_response(other.path());
    let server_thread = std::thread::spawn(move || {
        let mut conn = server.accept().unwrap();
        probe(&mut conn, 200, &wrong_record);
        BlockingPipeServer::flush_file(&conn);
        assert_no_request(&mut conn);
    });
    let pipe_for_journal = pipe.clone();
    let transport = UreqHttpTransport::for_environment_with(
        5015,
        false,
        |name| (name == "SOLSTONE_JOURNAL").then(|| selected.path().into()),
        || Ok(Some(pipe)),
        |_| Ok(Some(pipe_for_journal)),
    );
    assert!(matches!(
        save(&transport),
        Err(ClientError::LocalTargetUnavailable)
    ));
    server_thread.join().unwrap();
}

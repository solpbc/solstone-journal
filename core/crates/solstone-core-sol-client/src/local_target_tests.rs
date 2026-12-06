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
        Err(error) if error.kind() == io::ErrorKind::ConnectionReset => {}
        result => panic!("expected the client to close without sending a request: {result:?}"),
    }
}

fn save(transport: &UreqHttpTransport) -> Result<HttpResponse, ClientError> {
    transport.upload(UploadRequest {
        path: "/import/save".into(),
        files: vec![MultipartFile {
            field_name: "file".into(),
            filename: "fixture.txt".into(),
            content_type: Some("text/plain".into()),
            body: b"synthetic fixture payload".to_vec(),
        }],
        data: vec![FormField {
            name: "source".into(),
            value: "test".into(),
        }],
        headers: vec![],
        boundary: None,
        policy: TimeoutPolicy::Upload,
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
fn explicit_tcp_without_a_root_works_with_a_legacy_listener() {
    let listener = tcp_listener();
    let port = i64::from(listener.local_addr().unwrap().port());
    let transport = UreqHttpTransport::for_environment_with(
        port,
        true,
        |_| None,
        || panic!("an explicit TCP selection does not need IPC discovery"),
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
    let transport = UreqHttpTransport::for_environment_with(
        5015,
        false,
        |name| (name == "SOLSTONE_JOURNAL").then(|| selected.into()),
        || Ok(Some(path)),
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

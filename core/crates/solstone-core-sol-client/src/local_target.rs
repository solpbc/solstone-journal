// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Verify the selected journal on the very connection that will carry a request.

use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use solstone_core_local_endpoint::{RUNTIME_ROUTE, RuntimeRecord};
use ureq::unversioned::transport::{ConnectionDetails, Connector, NextTimeout, Transport};

const MAX_RUNTIME_RESPONSE: usize = 16 * 1024;

// Kept as a distinct I/O cause so commands can show the target diagnostic.
#[derive(Debug)]
pub(super) enum ProbeError {
    Unverified,
    ClosedPort,
}

use ProbeError::Unverified;

impl std::fmt::Display for ProbeError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("the local runtime did not confirm the selected journal")
    }
}

impl std::error::Error for ProbeError {}

#[derive(Debug)]
pub(super) struct JournalConnector<C> {
    pub(super) connector: C,
    pub(super) root: Option<PathBuf>,
    pub(super) allow_stopped_on_refused: bool,
    pub(super) explicit_port: bool,
}

fn is_stopped_connect_error(error: &ureq::Error) -> bool {
    matches!(
        error,
        ureq::Error::Io(io_err)
            if matches!(
                io_err.kind(),
                io::ErrorKind::ConnectionRefused | io::ErrorKind::NotFound
            )
    )
}

fn is_timeout_connect_error(error: &ureq::Error) -> bool {
    matches!(error, ureq::Error::Timeout(_))
        || matches!(
            error,
            ureq::Error::Io(io_err) if io_err.kind() == io::ErrorKind::TimedOut
        )
}

impl<C: Connector> Connector for JournalConnector<C> {
    type Out = C::Out;

    fn connect(
        &self,
        details: &ConnectionDetails,
        _: Option<()>,
    ) -> Result<Option<Self::Out>, ureq::Error> {
        let mut stream = match self.connector.connect(details, None) {
            Ok(Some(stream)) => stream,
            Ok(None) => return Err(io::Error::other(Unverified).into()),
            Err(error) if self.allow_stopped_on_refused && is_stopped_connect_error(&error) => {
                return Err(error);
            }
            Err(error) if is_timeout_connect_error(&error) => return Err(error),
            Err(_) => return Err(io::Error::other(Unverified).into()),
        };
        let Some(root) = &self.root else {
            return Ok(Some(stream));
        };
        let authority = details
            .uri
            .authority()
            .ok_or_else(|| io::Error::other(Unverified))?;
        verify(
            &mut stream,
            authority.as_str(),
            root,
            details.timeout,
            self.explicit_port,
        )
        .map_err(io::Error::other)?;
        Ok(Some(stream))
    }
}

fn verify(
    stream: &mut impl Transport,
    authority: &str,
    expected: &Path,
    timeout: NextTimeout,
    explicit_port: bool,
) -> Result<(), ProbeError> {
    // One short deadline covers all probe I/O, even if the peer dribbles bytes.
    let deadline = Instant::now()
        + timeout
            .not_zero()
            .map_or(Duration::from_secs(2), |value| *value);
    let remaining = || {
        let after = deadline.checked_duration_since(Instant::now())?;
        (!after.is_zero()).then_some(NextTimeout {
            after: after.into(),
            ..timeout
        })
    };
    let request = format!(
        "GET {RUNTIME_ROUTE} HTTP/1.1\r\nHost: {authority}\r\nUser-Agent: solstone-internal\r\n\r\n"
    );
    let Some(out) = stream.buffers().output().get_mut(..request.len()) else {
        return Err(Unverified);
    };
    out.copy_from_slice(request.as_bytes());
    let Some(write_timeout) = remaining() else {
        return Err(Unverified);
    };
    if stream
        .transmit_output(request.len(), write_timeout)
        .is_err()
    {
        return Err(Unverified);
    }

    loop {
        let input = stream.buffers().input();
        if input.len() >= MAX_RUNTIME_RESPONSE {
            return Err(Unverified);
        }
        if let Some(record) = runtime_response(input, explicit_port)? {
            let matches = record.journal_root == expected;
            let count = input.len();
            stream.buffers().input_consume(count);
            return matches.then_some(()).ok_or(Unverified);
        }
        let Some(read_timeout) = remaining() else {
            return Err(Unverified);
        };
        // No progress with a full transport buffer means the response is too large.
        let previous = input.len();
        if !stream.await_input(read_timeout).unwrap_or(false)
            || stream.buffers().input().len() <= previous
        {
            return Err(Unverified);
        }
    }
}

fn runtime_response(
    bytes: &[u8],
    explicit_port: bool,
) -> Result<Option<RuntimeRecord>, ProbeError> {
    let mut headers = [httparse::EMPTY_HEADER; 32];
    let mut response = httparse::Response::new(&mut headers);
    let httparse::Status::Complete(offset) = response.parse(bytes).map_err(|_| Unverified)? else {
        return Ok(None);
    };
    let conflict = explicit_port && response.code == Some(409);
    if (response.code != Some(200) && !conflict) || response.version != Some(1) {
        return Err(Unverified);
    }
    // The local runtime route serves a small, fixed-length JSON response.
    // Reject framing that cannot leave this connection ready for a request.
    let mut length = None;
    for header in response.headers.iter() {
        if header.name.eq_ignore_ascii_case("Transfer-Encoding")
            || header.name.eq_ignore_ascii_case("Connection")
                && header
                    .value
                    .split(|&byte| byte == b',')
                    .any(|token| token.trim_ascii().eq_ignore_ascii_case(b"close"))
        {
            return Err(Unverified);
        }
        if header.name.eq_ignore_ascii_case("Content-Length") {
            let value = std::str::from_utf8(header.value).map_err(|_| Unverified)?;
            if conflict && !value.bytes().all(|byte| byte.is_ascii_digit()) {
                return Err(Unverified);
            }
            let value = value.trim().parse::<usize>().map_err(|_| Unverified)?;
            if length.replace(value).is_some() {
                return Err(Unverified);
            }
        }
    }
    let length = length.ok_or(Unverified)?;
    let body = &bytes[offset..];
    if length > MAX_RUNTIME_RESPONSE - offset || body.len() > length {
        return Err(Unverified);
    }
    if body.len() < length {
        return Ok(None);
    }
    if conflict {
        // A refusal can explain the failure but never identifies the journal.
        // Serde also accepts positional arrays for named structs.
        let body = std::str::from_utf8(body).map_err(|_| Unverified)?;
        if !body.trim_ascii_start().starts_with('{') {
            return Err(Unverified);
        }
        #[derive(serde::Deserialize)]
        struct Refusal {
            reason_code: String,
        }
        return match serde_json::from_str::<Refusal>(body) {
            Ok(reason) if reason.reason_code == "local_access_closed" => {
                Err(ProbeError::ClosedPort)
            }
            _ => Err(Unverified),
        };
    }
    serde_json::from_slice(body)
        .map(Some)
        .map_err(|_| Unverified)
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use ureq::unversioned::transport::{Buffers, LazyBuffers};

    use super::*;
    use crate::error::ClientError;
    use crate::transport::{HttpMethod, TimeoutPolicy, map_ureq_error};

    #[derive(Debug)]
    struct StubTransport {
        buffers: LazyBuffers,
        transmitted: Arc<Mutex<Vec<Vec<u8>>>>,
        stall_on_read: bool,
    }

    impl Transport for StubTransport {
        fn buffers(&mut self) -> &mut dyn Buffers {
            &mut self.buffers
        }

        fn transmit_output(
            &mut self,
            amount: usize,
            _timeout: NextTimeout,
        ) -> Result<(), ureq::Error> {
            let chunk = self.buffers.output()[..amount].to_vec();
            self.transmitted.lock().unwrap().push(chunk);
            Ok(())
        }

        fn await_input(&mut self, timeout: NextTimeout) -> Result<bool, ureq::Error> {
            if self.stall_on_read {
                let wait = timeout.not_zero().map_or(Duration::from_millis(10), |d| {
                    (*d).min(Duration::from_millis(50))
                });
                std::thread::sleep(wait);
                return Err(ureq::Error::Timeout(timeout.reason));
            }
            Ok(false)
        }

        fn is_open(&mut self) -> bool {
            false
        }
    }

    #[derive(Debug)]
    enum StubOutcome {
        None,
        Refused,
        NotFound,
        PermissionDenied,
        UreqTimeout,
        IoTimedOut,
        StallProbe(Arc<Mutex<Vec<Vec<u8>>>>),
    }

    #[derive(Debug)]
    struct StubConnector(StubOutcome);

    impl Connector for StubConnector {
        type Out = StubTransport;

        fn connect(
            &self,
            _details: &ConnectionDetails,
            _: Option<()>,
        ) -> Result<Option<Self::Out>, ureq::Error> {
            match &self.0 {
                StubOutcome::None => Ok(None),
                StubOutcome::Refused => {
                    Err(io::Error::from(io::ErrorKind::ConnectionRefused).into())
                }
                StubOutcome::NotFound => Err(io::Error::from(io::ErrorKind::NotFound).into()),
                StubOutcome::PermissionDenied => {
                    Err(io::Error::from(io::ErrorKind::PermissionDenied).into())
                }
                StubOutcome::UreqTimeout => Err(ureq::Error::Timeout(ureq::Timeout::Connect)),
                StubOutcome::IoTimedOut => Err(io::Error::from(io::ErrorKind::TimedOut).into()),
                StubOutcome::StallProbe(transmitted) => Ok(Some(StubTransport {
                    buffers: LazyBuffers::new(4096, 4096),
                    transmitted: Arc::clone(transmitted),
                    stall_on_read: true,
                })),
            }
        }
    }

    #[test]
    fn malformed_conflict_does_not_identify_a_closed_port() {
        let body = r#"{"reason_code":"local_access_closed"}"#;
        let response = format!(
            "HTTP/1.1 409 Conflict\r\nContent-Length: +{}\r\n\r\n{body}",
            body.len()
        );
        assert!(matches!(
            runtime_response(response.as_bytes(), true),
            Err(Unverified)
        ));
    }

    fn run_stub(
        outcome: StubOutcome,
        root: Option<PathBuf>,
        allow_stopped_on_refused: bool,
        connect_timeout: Duration,
    ) -> ClientError {
        let config = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .proxy(None)
            .max_redirects(0)
            .timeout_connect(Some(connect_timeout))
            .timeout_global(Some(Duration::from_secs(2)))
            .build();
        let agent = ureq::Agent::with_parts(
            config,
            JournalConnector {
                connector: StubConnector(outcome),
                root,
                allow_stopped_on_refused,
                explicit_port: false,
            },
            ureq::unversioned::resolver::DefaultResolver::default(),
        );
        let error = agent.get("http://localhost/app/test").call().unwrap_err();
        map_ureq_error(error, TimeoutPolicy::Api, HttpMethod::Get, "/app/test")
    }

    #[test]
    fn connect_errors_classify_uniformly_with_and_without_root() {
        let roots = [None, Some(PathBuf::from("/tmp/selected-journal"))];
        for root in roots {
            for allow_stopped in [false, true] {
                assert!(matches!(
                    run_stub(
                        StubOutcome::UreqTimeout,
                        root.clone(),
                        allow_stopped,
                        Duration::from_millis(50)
                    ),
                    ClientError::Timeout { .. }
                ));
                assert!(matches!(
                    run_stub(
                        StubOutcome::IoTimedOut,
                        root.clone(),
                        allow_stopped,
                        Duration::from_millis(50)
                    ),
                    ClientError::Timeout { .. }
                ));
                assert!(matches!(
                    run_stub(
                        StubOutcome::PermissionDenied,
                        root.clone(),
                        allow_stopped,
                        Duration::from_millis(50)
                    ),
                    ClientError::LocalTargetUnavailable
                ));
                assert!(matches!(
                    run_stub(
                        StubOutcome::None,
                        root.clone(),
                        allow_stopped,
                        Duration::from_millis(50)
                    ),
                    ClientError::LocalTargetUnavailable
                ));
            }

            assert!(matches!(
                run_stub(
                    StubOutcome::Refused,
                    root.clone(),
                    true,
                    Duration::from_millis(50)
                ),
                ClientError::Unreachable { .. }
            ));
            assert!(matches!(
                run_stub(
                    StubOutcome::NotFound,
                    root.clone(),
                    true,
                    Duration::from_millis(50)
                ),
                ClientError::Unreachable { .. }
            ));
            assert!(matches!(
                run_stub(
                    StubOutcome::Refused,
                    root.clone(),
                    false,
                    Duration::from_millis(50)
                ),
                ClientError::LocalTargetUnavailable
            ));
            assert!(matches!(
                run_stub(
                    StubOutcome::NotFound,
                    root.clone(),
                    false,
                    Duration::from_millis(50)
                ),
                ClientError::LocalTargetUnavailable
            ));
        }
    }

    #[test]
    fn probe_timeout_fails_closed_without_sending_caller_request() {
        let transmitted = Arc::new(Mutex::new(Vec::new()));
        let error = run_stub(
            StubOutcome::StallProbe(Arc::clone(&transmitted)),
            Some(PathBuf::from("/tmp/selected-journal")),
            true,
            Duration::from_millis(30),
        );
        assert!(matches!(error, ClientError::LocalTargetUnavailable));
        let sent = transmitted.lock().unwrap();
        assert_eq!(sent.len(), 1);
        let first = String::from_utf8_lossy(&sent[0]);
        assert!(first.starts_with(&format!("GET {RUNTIME_ROUTE} HTTP/1.1\r\n")));
        assert!(!first.contains("/app/test"));
    }
}

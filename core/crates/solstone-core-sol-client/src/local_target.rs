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
pub(super) struct UnverifiedJournal;

impl std::fmt::Display for UnverifiedJournal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("the local runtime did not confirm the selected journal")
    }
}

impl std::error::Error for UnverifiedJournal {}

#[derive(Debug)]
pub(super) struct JournalConnector<C> {
    pub(super) connector: C,
    pub(super) root: Option<PathBuf>,
}

impl<C: Connector> Connector for JournalConnector<C> {
    type Out = C::Out;

    fn connect(
        &self,
        details: &ConnectionDetails,
        _: Option<()>,
    ) -> Result<Option<Self::Out>, ureq::Error> {
        let connection = self.connector.connect(details, None);
        let Some(root) = &self.root else {
            return connection;
        };
        let unavailable = |_| io::Error::other(UnverifiedJournal);
        let mut stream = connection
            .map_err(unavailable)?
            .ok_or_else(|| io::Error::other(UnverifiedJournal))?;
        let authority = details
            .uri
            .authority()
            .ok_or_else(|| io::Error::other(UnverifiedJournal))?;
        if !verify(&mut stream, authority.as_str(), root, details.timeout) {
            return Err(io::Error::other(UnverifiedJournal).into());
        }
        Ok(Some(stream))
    }
}

fn verify(
    stream: &mut impl Transport,
    authority: &str,
    expected: &Path,
    timeout: NextTimeout,
) -> bool {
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
        return false;
    };
    out.copy_from_slice(request.as_bytes());
    let Some(write_timeout) = remaining() else {
        return false;
    };
    if stream
        .transmit_output(request.len(), write_timeout)
        .is_err()
    {
        return false;
    }

    loop {
        let input = stream.buffers().input();
        if input.len() >= MAX_RUNTIME_RESPONSE {
            return false;
        }
        match runtime_response(input) {
            Ok(Some(record)) => {
                let matches = record.journal_root == expected;
                let count = input.len();
                stream.buffers().input_consume(count);
                return matches;
            }
            Ok(None) => {}
            Err(()) => return false,
        }
        let Some(read_timeout) = remaining() else {
            return false;
        };
        // No progress with a full transport buffer means the response is too large.
        let previous = input.len();
        if !stream.await_input(read_timeout).unwrap_or(false)
            || stream.buffers().input().len() <= previous
        {
            return false;
        }
    }
}

fn runtime_response(bytes: &[u8]) -> Result<Option<RuntimeRecord>, ()> {
    let mut headers = [httparse::EMPTY_HEADER; 32];
    let mut response = httparse::Response::new(&mut headers);
    let httparse::Status::Complete(offset) = response.parse(bytes).map_err(|_| ())? else {
        return Ok(None);
    };
    if response.code != Some(200) || response.version != Some(1) {
        return Err(());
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
            return Err(());
        }
        if header.name.eq_ignore_ascii_case("Content-Length") {
            let value = std::str::from_utf8(header.value).map_err(|_| ())?;
            let value = value.trim().parse::<usize>().map_err(|_| ())?;
            if length.replace(value).is_some() {
                return Err(());
            }
        }
    }
    let length = length.ok_or(())?;
    let body = &bytes[offset..];
    if length > MAX_RUNTIME_RESPONSE - offset || body.len() > length {
        return Err(());
    }
    if body.len() < length {
        return Ok(None);
    }
    serde_json::from_slice(body).map(Some).map_err(|_| ())
}

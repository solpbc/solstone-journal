// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Synchronous named-pipe I/O bounded by the caller's deadline.

use interprocess::ConnectWaitMode;
use interprocess::local_socket::Stream;
use interprocess::os::windows::named_pipe::{DuplexPipeStream, pipe_mode::Bytes};
use std::io;
use std::os::windows::io::{AsHandle, AsRawHandle};
use std::time::Instant;

pub(crate) fn connect_before(name: &str, deadline: Instant) -> io::Result<Stream> {
    let remaining = deadline.saturating_duration_since(Instant::now());
    if remaining.is_zero() {
        return Err(io::ErrorKind::TimedOut.into());
    }
    // The local-socket wrapper opens with an unbounded wait on Windows.
    let pipe = DuplexPipeStream::<Bytes>::connect_by_path_with_wait_mode(
        name,
        ConnectWaitMode::Timeout(remaining),
    )?;
    pipe.set_nonblocking(true)?;
    Ok(Stream::NamedPipe(pipe.into()))
}

// Windows nonblocking pipes may report zero until their peer posts a read/write.
// Keep those stalls outside the exchange parser, under its original deadline.
pub(crate) struct DeadlinePipe<'a> {
    pub(crate) stream: &'a Stream,
    pub(crate) deadline: Instant,
}

impl DeadlinePipe<'_> {
    fn retry(
        &self,
        mut operation: impl FnMut() -> std::io::Result<usize>,
    ) -> std::io::Result<usize> {
        loop {
            if Instant::now() >= self.deadline {
                return Err(std::io::ErrorKind::TimedOut.into());
            }
            match operation() {
                Ok(0) => {}
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {}
                result => return result,
            }
            std::thread::sleep(
                std::time::Duration::from_millis(1)
                    .min(self.deadline.saturating_duration_since(Instant::now())),
            );
        }
    }
}

impl std::io::Read for DeadlinePipe<'_> {
    fn read(&mut self, bytes: &mut [u8]) -> std::io::Result<usize> {
        let mut stream = self.stream;
        if bytes.is_empty() {
            return Ok(0);
        }
        self.retry(|| {
            let n = std::io::Read::read(&mut stream, bytes)?;
            if n == 0 {
                // The wrapper reports zero for both an empty pipe and a disconnected peer.
                let mut available = 0;
                let Stream::NamedPipe(pipe) = stream;
                // SAFETY: the handle is borrowed from the live stream; only the count is requested.
                #[allow(unsafe_code)]
                if unsafe {
                    windows_sys::Win32::System::Pipes::PeekNamedPipe(
                        pipe.as_handle().as_raw_handle(),
                        std::ptr::null_mut(),
                        0,
                        std::ptr::null_mut(),
                        &mut available,
                        std::ptr::null_mut(),
                    )
                } == 0
                {
                    return Err(io::Error::last_os_error());
                }
            }
            Ok(n)
        })
    }
}

impl std::io::Write for DeadlinePipe<'_> {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        let mut stream = self.stream;
        if bytes.is_empty() {
            return Ok(0);
        }
        self.retry(|| std::io::Write::write(&mut stream, bytes))
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

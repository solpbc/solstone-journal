// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A private request channel over an authenticated named pipe.
//!
//! The pipe takes its name from a journal socket path, as Callosum's does, and
//! admits a caller by the same two checks: a DACL that grants the owner's
//! account alone, with remote clients refused, and a challenge answered with
//! the journal's pipe secret. Each connection then carries whatever its two
//! ends agree on; a call that does not finish the challenge is dropped.

use std::io::{self, Read, Write};
use std::path::Path;
use std::time::Duration;

use hmac::{Hmac, Mac};
use sha2::Sha256;

use interprocess::local_socket::traits::{Listener as _, Stream as _};
use interprocess::local_socket::{
    Listener, ListenerNonblockingMode, ListenerOptions, Stream, ToFsName,
};
use interprocess::os::windows::local_socket::{ListenerOptionsExt as _, NamedPipe};

use crate::windows::{
    PIPE_CHALLENGE_LEN, PIPE_HANDSHAKE_LEN, client_proof, create_or_read_secret, pipe_name,
    read_secret, server_greeting, verify_client_proof,
};

/// A connected private pipe, both ways.
pub type PrivatePipeStream = Stream;

/// The server answers the caller's own challenge too, so a caller never sends
/// a call to whatever took the pipe's name first.
const SERVER_PROOF_DOMAIN: &[u8] = b"solstone-private-pipe-server-proof-v1\0";

fn server_proof(
    secret: &[u8; PIPE_CHALLENGE_LEN],
    challenge: &[u8; PIPE_CHALLENGE_LEN],
) -> [u8; 32] {
    let mut mac = Hmac::<Sha256>::new_from_slice(secret).expect("HMAC takes any key length");
    mac.update(SERVER_PROOF_DOMAIN);
    mac.update(challenge);
    mac.finalize().into_bytes().into()
}

fn verify_server_proof(
    secret: &[u8; PIPE_CHALLENGE_LEN],
    challenge: &[u8; PIPE_CHALLENGE_LEN],
    answer: &[u8; 32],
) -> bool {
    let mut mac = Hmac::<Sha256>::new_from_slice(secret).expect("HMAC takes any key length");
    mac.update(SERVER_PROOF_DOMAIN);
    mac.update(challenge);
    mac.verify_slice(answer).is_ok()
}

/// Accepts callers of one private pipe. Accepting never blocks.
pub struct PrivatePipeListener {
    listener: Listener,
    secret: [u8; PIPE_CHALLENGE_LEN],
}

/// A caller that has connected and not yet answered the challenge.
pub struct PendingCaller {
    stream: Stream,
    secret: [u8; PIPE_CHALLENGE_LEN],
}

impl PrivatePipeListener {
    /// Serve the pipe named for `socket_path`.
    ///
    /// # Errors
    /// Returns the naming, secret or pipe-creation error.
    pub fn bind(socket_path: &Path) -> io::Result<Self> {
        let name = pipe_name(socket_path)?.to_fs_name::<NamedPipe>()?;
        let secret = create_or_read_secret(socket_path)?;
        let listener = ListenerOptions::new()
            .name(name)
            .security_descriptor(crate::windows::current_user_pipe_security_descriptor()?)
            .nonblocking(ListenerNonblockingMode::Accept)
            .create_sync()?;
        Ok(Self { listener, secret })
    }

    /// The next caller, or `None` when none is waiting.
    ///
    /// # Errors
    /// Returns an accept error other than an empty queue.
    pub fn accept(&self) -> io::Result<Option<PendingCaller>> {
        match self.listener.accept() {
            Ok(stream) => Ok(Some(PendingCaller {
                stream,
                secret: self.secret,
            })),
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => Ok(None),
            Err(error) => Err(error),
        }
    }
}

impl PendingCaller {
    /// Challenge the caller; a caller that answers with the journal's secret
    /// is admitted. This blocks on the caller, so run it off the accept loop.
    ///
    /// # Errors
    /// Returns an error for a caller that fails or abandons the challenge.
    pub fn admit(mut self) -> io::Result<PrivatePipeStream> {
        let mut challenge = [0_u8; PIPE_CHALLENGE_LEN];
        getrandom::fill(&mut challenge).map_err(|error| io::Error::other(error.to_string()))?;
        let greeting = server_greeting(challenge);
        self.stream.write_all(&greeting)?;
        self.stream.flush()?;
        let mut proof = [0_u8; PIPE_HANDSHAKE_LEN];
        self.stream.read_exact(&mut proof)?;
        if !verify_client_proof(&self.secret, &greeting, &proof) {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "private pipe caller failed the challenge",
            ));
        }
        let mut theirs = [0_u8; PIPE_CHALLENGE_LEN];
        self.stream.read_exact(&mut theirs)?;
        self.stream
            .write_all(&server_proof(&self.secret, &theirs))?;
        self.stream.flush()?;
        Ok(self.stream)
    }
}

/// Connect to the private pipe named for `socket_path`, answer its
/// challenge and check the server's answer to ours. `None` means no one
/// serves that pipe, or no one answered within `wait`; the caller then works
/// without it.
///
/// # Errors
/// Returns an error when the server failed to prove it holds the secret.
pub fn connect_private_pipe(
    socket_path: &Path,
    wait: Duration,
) -> io::Result<Option<PrivatePipeStream>> {
    use crate::windows_pipe_io::{DeadlinePipe, connect_before};

    let Some(deadline) = std::time::Instant::now().checked_add(wait) else {
        return Err(io::ErrorKind::InvalidInput.into());
    };
    let Ok(name) = pipe_name(socket_path) else {
        return Ok(None);
    };
    let Ok(secret) = read_secret(socket_path) else {
        return Ok(None);
    };
    let Ok(stream) = connect_before(&name, deadline) else {
        return Ok(None);
    };
    let mut io = DeadlinePipe {
        stream: &stream,
        deadline,
    };
    let result = (|| {
        let mut greeting = [0_u8; PIPE_HANDSHAKE_LEN];
        io.read_exact(&mut greeting)?;
        io.write_all(&client_proof(&secret, &greeting)?)?;
        let mut ours = [0_u8; PIPE_CHALLENGE_LEN];
        getrandom::fill(&mut ours).map_err(|error| io::Error::other(error.to_string()))?;
        io.write_all(&ours)?;
        let mut answer = [0_u8; 32];
        io.read_exact(&mut answer)?;
        if !verify_server_proof(&secret, &ours, &answer) {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "private pipe server failed the challenge",
            ));
        }
        stream.set_nonblocking(false)
    })();
    if let Err(error) = result {
        // The unfinished exchange has no payload to deliver on close.
        let Stream::NamedPipe(pipe) = &stream;
        pipe.inner().assume_flushed();
        if error.kind() == io::ErrorKind::TimedOut {
            return Ok(None);
        }
        return Err(error);
    }
    Ok(Some(stream))
}

/// Split a connected pipe into its receiving and sending halves.
pub fn split_private_pipe(
    stream: PrivatePipeStream,
) -> (impl Read + Send + 'static, impl Write + Send + 'static) {
    stream.split()
}

/// Async overlapped named-pipe listener with owner-only SDDL (`O:{sid}D:P(A;;GA;;;{sid})`),
/// remote-client rejection, and timeout-bounded mutual HMAC admission.
#[cfg(feature = "wire")]
pub struct AsyncPrivatePipeListener {
    name: String,
    secret: [u8; PIPE_CHALLENGE_LEN],
    next: Option<tokio::net::windows::named_pipe::NamedPipeServer>,
}

/// A connected overlapped named-pipe caller awaiting mutual HMAC admission.
#[cfg(feature = "wire")]
pub struct AsyncPendingCaller {
    stream: tokio::net::windows::named_pipe::NamedPipeServer,
    secret: [u8; PIPE_CHALLENGE_LEN],
}

#[cfg(feature = "wire")]
impl AsyncPrivatePipeListener {
    /// Claim the named pipe derived from `socket_path` (`first_pipe_instance = true`).
    ///
    /// # Errors
    /// Returns the naming, secret, or pipe-creation error.
    pub fn bind(socket_path: &Path) -> io::Result<Self> {
        let name = pipe_name(socket_path)?;
        let secret = create_or_read_secret(socket_path)?;
        let next = crate::windows::overlapped::create_pipe_instance(&name, true)?;
        Ok(Self {
            name,
            secret,
            next: Some(next),
        })
    }

    /// Wait for the next caller and install a replacement listener instance so one
    /// failed connection never stops accepting subsequent clients.
    ///
    /// # Errors
    /// Returns the connect or replacement pipe-creation error.
    pub async fn accept(&mut self) -> io::Result<AsyncPendingCaller> {
        let current = match self.next.take() {
            Some(instance) => instance,
            None => crate::windows::overlapped::create_pipe_instance(&self.name, false)?,
        };
        let connected = current.connect().await;
        match crate::windows::overlapped::create_pipe_instance(&self.name, false) {
            Ok(fresh) => self.next = Some(fresh),
            Err(error) => {
                // Keep `self.next` as `None` so a future `accept()` never re-awaits a
                // connected handle; surface creation error only if connect also failed.
                if connected.is_err() {
                    return Err(error);
                }
            }
        }
        connected?;
        Ok(AsyncPendingCaller {
            stream: current,
            secret: self.secret,
        })
    }
}

#[cfg(feature = "wire")]
impl AsyncPendingCaller {
    /// Perform the mutual HMAC-SHA256 handshake within `timeout`.
    ///
    /// # Errors
    /// Returns `TimedOut` if the caller stalls, `PermissionDenied` on bad proof, or the I/O error.
    pub async fn admit(
        mut self,
        timeout: Duration,
    ) -> io::Result<tokio::net::windows::named_pipe::NamedPipeServer> {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let secret = self.secret;
        tokio::time::timeout(timeout, async move {
            let mut challenge = [0_u8; PIPE_CHALLENGE_LEN];
            getrandom::fill(&mut challenge).map_err(|error| io::Error::other(error.to_string()))?;
            let greeting = server_greeting(challenge);
            self.stream.write_all(&greeting).await?;
            self.stream.flush().await?;
            let mut proof = [0_u8; PIPE_HANDSHAKE_LEN];
            self.stream.read_exact(&mut proof).await?;
            if !verify_client_proof(&secret, &greeting, &proof) {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "private pipe caller failed the challenge",
                ));
            }
            let mut theirs = [0_u8; PIPE_CHALLENGE_LEN];
            self.stream.read_exact(&mut theirs).await?;
            self.stream
                .write_all(&server_proof(&secret, &theirs))
                .await?;
            self.stream.flush().await?;
            Ok(self.stream)
        })
        .await
        .map_err(|_| io::Error::new(io::ErrorKind::TimedOut, "private pipe admission timed out"))?
    }
}

/// Connect to the private pipe derived from `socket_path` using overlapped async I/O and
/// verify mutual HMAC proof within one overall `timeout` (spawning no detached threads).
///
/// # Errors
/// Preserves `NotFound` when no listener serves the pipe, `TimedOut` when busy/stalled,
/// `PermissionDenied` on server proof failure, and `InvalidData` on malformed handshake/secret.
#[cfg(feature = "wire")]
pub async fn connect_private_pipe_async(
    socket_path: &Path,
    timeout: Duration,
) -> io::Result<tokio::net::windows::named_pipe::NamedPipeClient> {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::windows::named_pipe::ClientOptions;

    const ERROR_PIPE_BUSY: i32 = 231;

    let name = pipe_name(socket_path)?;
    let secret = read_secret(socket_path)?;
    tokio::time::timeout(timeout, async move {
        let mut stream = loop {
            match ClientOptions::new().open(&name) {
                Ok(client) => break client,
                Err(error) if error.raw_os_error() == Some(ERROR_PIPE_BUSY) => {
                    tokio::time::sleep(Duration::from_millis(10)).await;
                }
                Err(error) => return Err(error),
            }
        };
        let mut greeting = [0_u8; PIPE_HANDSHAKE_LEN];
        stream.read_exact(&mut greeting).await?;
        stream.write_all(&client_proof(&secret, &greeting)?).await?;
        let mut ours = [0_u8; PIPE_CHALLENGE_LEN];
        getrandom::fill(&mut ours).map_err(|error| io::Error::other(error.to_string()))?;
        stream.write_all(&ours).await?;
        stream.flush().await?;
        let mut answer = [0_u8; 32];
        stream.read_exact(&mut answer).await?;
        if !verify_server_proof(&secret, &ours, &answer) {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "private pipe server failed the challenge",
            ));
        }
        Ok(stream)
    })
    .await
    .map_err(|_| io::Error::new(io::ErrorKind::TimedOut, "private pipe connect timed out"))?
}

/// Name a test's private pipe without an installation binding, as
/// Callosum's own native tests do. Absent from builds without test-fixtures.
#[cfg(feature = "test-fixtures")]
#[must_use]
pub fn test_pipe_namespace(socket_path: &Path) -> impl Drop + use<> {
    crate::windows::namespace_fixture::Guard::register(socket_path)
}

#[cfg(all(test, feature = "full-tests"))]
mod tests {
    use super::*;

    #[test]
    fn a_caller_with_the_secret_is_admitted_and_both_ends_talk() {
        let journal = tempfile::tempdir().unwrap();
        let health = journal.path().join("health");
        std::fs::create_dir_all(&health).unwrap();
        let socket = health.join("private-test.sock");
        let _namespace = crate::windows::namespace_fixture::Guard::register(&socket);
        let listener = PrivatePipeListener::bind(&socket).unwrap();
        let client = {
            let socket = socket.clone();
            std::thread::spawn(move || {
                let mut stream = connect_private_pipe(&socket, Duration::from_secs(5))
                    .unwrap()
                    .expect("served");
                stream.write_all(b"ping").unwrap();
                let mut reply = [0_u8; 4];
                stream.read_exact(&mut reply).unwrap();
                reply
            })
        };
        let pending = loop {
            if let Some(pending) = listener.accept().unwrap() {
                break pending;
            }
            std::thread::sleep(Duration::from_millis(10));
        };
        let (mut receive, mut send) = split_private_pipe(pending.admit().unwrap());
        let mut asked = [0_u8; 4];
        receive.read_exact(&mut asked).unwrap();
        assert_eq!(&asked, b"ping");
        send.write_all(b"pong").unwrap();
        assert_eq!(&client.join().unwrap(), b"pong");
    }

    #[test]
    fn a_caller_without_the_secret_is_refused() {
        let journal = tempfile::tempdir().unwrap();
        let health = journal.path().join("health");
        std::fs::create_dir_all(&health).unwrap();
        let socket = health.join("refused-test.sock");
        let _namespace = crate::windows::namespace_fixture::Guard::register(&socket);
        let listener = PrivatePipeListener::bind(&socket).unwrap();
        // The caller holds a different secret than the server's.
        std::fs::write(crate::windows::secret_path(&socket).unwrap(), [7_u8; 32]).unwrap();
        let client = {
            let socket = socket.clone();
            std::thread::spawn(move || connect_private_pipe(&socket, Duration::from_secs(5)))
        };
        let pending = loop {
            if let Some(pending) = listener.accept().unwrap() {
                break pending;
            }
            std::thread::sleep(Duration::from_millis(10));
        };
        assert!(pending.admit().is_err());
        assert!(!matches!(client.join().unwrap(), Ok(Some(_))));
    }

    #[test]
    fn a_pipe_no_one_serves_reads_as_absent() {
        let journal = tempfile::tempdir().unwrap();
        let health = journal.path().join("health");
        std::fs::create_dir_all(&health).unwrap();
        let socket = health.join("absent-test.sock");
        let _namespace = crate::windows::namespace_fixture::Guard::register(&socket);
        // As in a journal, the pipe secret exists; only the server is missing.
        create_or_read_secret(&socket).unwrap();
        assert!(
            connect_private_pipe(&socket, Duration::from_millis(100))
                .unwrap()
                .is_none()
        );
    }

    #[tokio::test(flavor = "current_thread")]
    async fn sync_connect_obeys_its_wait_while_the_only_pipe_instance_is_busy() {
        use tokio::net::windows::named_pipe::{ClientOptions, ServerOptions};
        let journal = tempfile::tempdir().unwrap();
        let socket = journal.path().join("broker.sock");
        let _namespace = crate::windows::namespace_fixture::Guard::register(&socket);
        create_or_read_secret(&socket).unwrap();
        let name = pipe_name(&socket).unwrap();
        let server = ServerOptions::new().max_instances(1).create(&name).unwrap();
        let held = ClientOptions::new().open(&name).unwrap();
        server.connect().await.unwrap();
        let (tx, rx) = std::sync::mpsc::channel();
        let client = std::thread::spawn(move || {
            let _ = tx.send(
                connect_private_pipe(&socket, Duration::from_millis(100)).map(|s| s.is_none()),
            );
        });
        let result = rx.recv_timeout(Duration::from_secs(3));
        drop(held);
        drop(server);
        client.join().unwrap();
        assert!(result.unwrap().unwrap());
    }

    #[test]
    fn sync_connect_distinguishes_stalled_closed_and_incorrect_answers() {
        enum Reply {
            Wait,
            Close,
            Incorrect,
        }
        for reply in [Reply::Wait, Reply::Close, Reply::Incorrect] {
            let journal = tempfile::tempdir().unwrap();
            let socket = journal.path().join("broker.sock");
            let _namespace = crate::windows::namespace_fixture::Guard::register(&socket);
            let listener = PrivatePipeListener::bind(&socket).unwrap();
            let (tx, rx) = std::sync::mpsc::channel();
            let client = std::thread::spawn(move || {
                let result = connect_private_pipe(&socket, Duration::from_millis(500))
                    .map(|s| s.is_some())
                    .map_err(|error| error.kind());
                let _ = tx.send(result);
            });
            let end = std::time::Instant::now() + Duration::from_secs(3);
            let mut pending = loop {
                if let Some(pending) = listener.accept().unwrap() {
                    break pending;
                }
                assert!(std::time::Instant::now() < end);
                std::thread::sleep(Duration::from_millis(2));
            };
            match reply {
                Reply::Wait => {
                    assert_eq!(rx.recv_timeout(Duration::from_secs(3)).unwrap(), Ok(false))
                }
                Reply::Close => {
                    drop(pending);
                    assert!(rx.recv_timeout(Duration::from_secs(3)).unwrap().is_err());
                }
                Reply::Incorrect => {
                    pending
                        .stream
                        .write_all(&server_greeting([1; PIPE_CHALLENGE_LEN]))
                        .unwrap();
                    let mut proofs = [0; PIPE_HANDSHAKE_LEN + PIPE_CHALLENGE_LEN];
                    pending.stream.read_exact(&mut proofs).unwrap();
                    pending.stream.write_all(&[0; 32]).unwrap();
                    assert_eq!(
                        rx.recv_timeout(Duration::from_secs(3)).unwrap(),
                        Err(io::ErrorKind::PermissionDenied)
                    );
                }
            }
            client.join().unwrap();
        }
    }

    #[tokio::test(flavor = "current_thread")]
    async fn async_private_pipe_round_trip_rejects_bad_secret_and_times_out_silent_peer() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let journal = tempfile::tempdir().unwrap();
        let health = journal.path().join("health");
        std::fs::create_dir_all(&health).unwrap();
        let socket = health.join("async-private.sock");
        let _namespace = crate::windows::namespace_fixture::Guard::register(&socket);

        // Absent listener -> NotFound immediately (after secret exists).
        create_or_read_secret(&socket).unwrap();
        let absent = connect_private_pipe_async(&socket, Duration::from_secs(2))
            .await
            .unwrap_err();
        assert_eq!(absent.kind(), io::ErrorKind::NotFound);

        let mut listener = AsyncPrivatePipeListener::bind(&socket).unwrap();

        // Happy round trip.
        let client_socket = socket.clone();
        let client = tokio::spawn(async move {
            let mut stream = connect_private_pipe_async(&client_socket, Duration::from_secs(2))
                .await
                .unwrap();
            stream.write_all(b"ping").await.unwrap();
            let mut buf = [0_u8; 4];
            stream.read_exact(&mut buf).await.unwrap();
            buf
        });
        let pending = listener.accept().await.unwrap();
        let mut server = pending.admit(Duration::from_secs(2)).await.unwrap();
        let mut asked = [0_u8; 4];
        server.read_exact(&mut asked).await.unwrap();
        assert_eq!(&asked, b"ping");
        server.write_all(b"pong").await.unwrap();
        assert_eq!(&client.await.unwrap(), b"pong");

        // Stalled silent client times out inside admit without hanging.
        let raw_name = pipe_name(&socket).unwrap();
        let silent = tokio::spawn(async move {
            let _hold = tokio::net::windows::named_pipe::ClientOptions::new()
                .open(&raw_name)
                .unwrap();
            tokio::time::sleep(Duration::from_millis(400)).await;
        });
        let pending = listener.accept().await.unwrap();
        let err = pending.admit(Duration::from_millis(80)).await.unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::TimedOut);
        silent.await.unwrap();

        // Wrong secret rejected with PermissionDenied.
        std::fs::write(crate::windows::secret_path(&socket).unwrap(), [9_u8; 32]).unwrap();
        let bad_socket = socket.clone();
        let bad_client = tokio::spawn(async move {
            connect_private_pipe_async(&bad_socket, Duration::from_secs(2)).await
        });
        let pending = listener.accept().await.unwrap();
        let server_err = pending.admit(Duration::from_secs(2)).await.unwrap_err();
        assert_eq!(server_err.kind(), io::ErrorKind::PermissionDenied);
        assert!(bad_client.await.unwrap().is_err());
    }
}

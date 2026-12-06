// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Owner-scoped IPC transport for the bundled Parakeet speech helper.
//!
//! - Desktop Unix (`linux`, `macos`): Unix domain socket bound via a `0o700`
//!   staging directory + `chmod 0o600` + atomic `rename()` (works inside
//!   existing `0o755` `health/` directories without mutating `health/` mode),
//!   with deterministic short-path fallback when `sun_path` would be exceeded,
//!   and bidirectional kernel peer-UID checks (`peer_cred().uid() == owner_uid()`).
//! - Windows: async overlapped named pipe via `solstone_core_callosum::private_pipe`
//!   (`O:{sid}D:P(A;;GA;;;{sid})` protected DACL, remote-client rejection, and
//!   timeout-bounded mutual HMAC-SHA256 admission).

use std::fmt;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use tokio::io::{AsyncRead, AsyncWrite};

use crate::frame::{
    DEFAULT_MAX_AUDIO_SECONDS, DEFAULT_MAX_OUTPUT_BYTES, DEFAULT_MAX_REQUEST_BODY_BYTES, ErrorCode,
    ErrorResponse, Frame, FrameError, HealthResponse, MessageKind, SAMPLE_RATE, ShutdownAck,
    ShutdownRequest, TranscribePcmRequest, TranscribePcmResponse, encode_pcm_f32le, read_frame,
    write_frame,
};
use crate::normalize::NormalizedTranscript;

pub const SOCKET_FILENAME: &str = "parakeet.sock";
pub const BIND_LOCK_FILENAME: &str = "parakeet.bind.lock";

/// Fixed byte length of both `"/parakeet.sock"` and `"/.p-01234567/s"` (excluding NUL).
/// Using an identical fixed-width staging suffix guarantees client and server always
/// make the same `sun_path` fallback decision regardless of PID digit count.
pub const FIXED_SOCKET_SUFFIX_BYTES: usize = 14;

/// Maximum non-NUL `sun_path` length per desktop Unix platform (`107` Linux, `103` macOS).
#[cfg(target_os = "macos")]
pub const MAX_SUN_PATH_BYTES: usize = 103;
#[cfg(not(target_os = "macos"))]
pub const MAX_SUN_PATH_BYTES: usize = 107;

#[derive(Debug)]
pub enum ClientError {
    Io(io::Error),
    Frame(FrameError),
    PeerAuth,
    Remote(ErrorResponse),
    UnexpectedResponse(MessageKind),
    InvalidPayload,
    DigestMismatch,
    UnsupportedPlatform,
}

impl ClientError {
    #[must_use]
    pub fn is_retryable(&self) -> bool {
        match self {
            Self::Io(error) => matches!(
                error.kind(),
                io::ErrorKind::NotFound
                    | io::ErrorKind::ConnectionRefused
                    | io::ErrorKind::ConnectionReset
                    | io::ErrorKind::ConnectionAborted
                    | io::ErrorKind::BrokenPipe
                    | io::ErrorKind::UnexpectedEof
                    | io::ErrorKind::TimedOut
                    | io::ErrorKind::WouldBlock
            ),
            Self::Frame(FrameError::Io(_)) => true,
            Self::Remote(err) => err.retryable || err.code.is_retryable(),
            _ => false,
        }
    }

    #[must_use]
    pub fn remote_code(&self) -> Option<ErrorCode> {
        match self {
            Self::Remote(err) => Some(err.code),
            _ => None,
        }
    }
}

impl fmt::Display for ClientError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "transport I/O error: {error}"),
            Self::Frame(error) => write!(f, "{error}"),
            Self::PeerAuth => f.write_str("peer credentials did not match current OS account"),
            Self::Remote(err) => write!(f, "helper error ({:?}): {}", err.code, err.message),
            Self::UnexpectedResponse(kind) => write!(f, "unexpected helper frame {kind:?}"),
            Self::InvalidPayload => f.write_str("invalid transcript JSON from helper"),
            Self::DigestMismatch => f.write_str("helper echoed mismatched audio SHA-256"),
            Self::UnsupportedPlatform => f.write_str("Parakeet helper IPC unsupported on platform"),
        }
    }
}

impl std::error::Error for ClientError {}

impl From<io::Error> for ClientError {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}

impl From<FrameError> for ClientError {
    fn from(value: FrameError) -> Self {
        Self::Frame(value)
    }
}

/// Deterministic socket path selection given an already-canonicalized journal directory,
/// optional home directory, canonicalized `/var/tmp` base, owner UID, and `sun_path` limit.
///
/// Returned boolean is `true` when the path fell back to a private per-UID runtime directory
/// (which both binder and connector must verify is `0o700`, owned by `uid`, and not a symlink).
#[must_use]
pub fn choose_unix_socket_path(
    canonical_journal: &Path,
    home_dir: Option<&Path>,
    var_tmp_dir: &Path,
    uid: u32,
    max_sun_path_bytes: usize,
) -> (PathBuf, bool) {
    let health = canonical_journal.join("health");
    if dir_fits_fixed_socket(&health, max_sun_path_bytes) {
        return (health.join(SOCKET_FILENAME), false);
    }
    let key = short_journal_hash(canonical_journal);
    let filename = format!("pk-{key}.sock");
    if let Some(home) = home_dir {
        let candidate_dir = home.join(".local/run/solstone");
        if dir_fits_filename(&candidate_dir, &filename, max_sun_path_bytes) {
            return (candidate_dir.join(filename), true);
        }
    }
    let fallback_dir = var_tmp_dir.join(format!("solstone-{uid}"));
    (fallback_dir.join(filename), true)
}

fn path_byte_len(path: &Path) -> usize {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        path.as_os_str().as_bytes().len()
    }
    #[cfg(not(unix))]
    {
        path.to_string_lossy().len()
    }
}

fn dir_fits_fixed_socket(dir: &Path, max_sun_path_bytes: usize) -> bool {
    path_byte_len(dir) + FIXED_SOCKET_SUFFIX_BYTES <= max_sun_path_bytes
}

fn dir_fits_filename(dir: &Path, filename: &str, max_sun_path_bytes: usize) -> bool {
    let dir_len = path_byte_len(dir);
    let max_tail = (1 + filename.len()).max(FIXED_SOCKET_SUFFIX_BYTES);
    dir_len + max_tail <= max_sun_path_bytes
}

fn short_journal_hash(canonical_journal: &Path) -> String {
    use sha2::{Digest, Sha256};

    #[cfg(unix)]
    let raw = {
        use std::os::unix::ffi::OsStrExt;
        canonical_journal.as_os_str().as_bytes()
    };
    #[cfg(not(unix))]
    let raw_owned = canonical_journal.to_string_lossy().into_owned();
    #[cfg(not(unix))]
    let raw = raw_owned.as_bytes();

    let digest = Sha256::digest(raw);
    let mut out = String::with_capacity(16);
    for byte in &digest[..8] {
        use std::fmt::Write as _;
        let _ = write!(&mut out, "{byte:02x}");
    }
    out
}

/// Logical `<journal>/health/parakeet.sock` path (used directly for Windows pipe naming).
#[must_use]
pub fn logical_socket_path(journal_dir: &Path) -> PathBuf {
    journal_dir.join("health").join(SOCKET_FILENAME)
}

/// Desktop Unix resolved socket path + bind lease + mutual `peer_cred()` verification.
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub mod unix {
    use std::fs::{DirBuilder, OpenOptions};
    use std::io;
    use std::os::unix::fs::{
        DirBuilderExt, FileTypeExt, MetadataExt, OpenOptionsExt, PermissionsExt,
    };
    use std::path::{Path, PathBuf};
    use std::time::Duration;

    use nix::errno::Errno;
    use nix::fcntl::{Flock, FlockArg, OFlag};
    use solstone_core_local_endpoint::{owner_home, owner_uid};

    use super::{MAX_SUN_PATH_BYTES, choose_unix_socket_path, path_byte_len};

    const STALE_PROBE_TIMEOUT: Duration = Duration::from_millis(200);

    #[derive(Clone, Debug, Eq, PartialEq)]
    pub struct ResolvedUnixSocket {
        pub path: PathBuf,
        pub is_fallback_runtime_dir: bool,
    }

    /// Resolve the deterministic Unix domain socket path for `journal_dir`.
    /// Canonicalizes both `journal_dir` and `/var/tmp` (so macOS uses `/private/var/tmp`).
    pub fn resolve_unix_socket_path(journal_dir: &Path) -> io::Result<ResolvedUnixSocket> {
        let canonical = std::fs::canonicalize(journal_dir)?;
        let home = owner_home().ok();
        let var_tmp =
            std::fs::canonicalize("/var/tmp").unwrap_or_else(|_| PathBuf::from("/var/tmp"));
        let (path, is_fallback_runtime_dir) = choose_unix_socket_path(
            &canonical,
            home.as_deref(),
            &var_tmp,
            owner_uid(),
            MAX_SUN_PATH_BYTES,
        );
        if path_byte_len(&path) > MAX_SUN_PATH_BYTES {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "resolved Parakeet socket path exceeds sun_path limit",
            ));
        }
        Ok(ResolvedUnixSocket {
            path,
            is_fallback_runtime_dir,
        })
    }

    /// Verify a fallback runtime directory is a real directory (not a symlink), mode `0o700`,
    /// and owned by the current effective UID.
    pub fn verify_private_dir(dir: &Path) -> io::Result<()> {
        let meta = std::fs::symlink_metadata(dir)?;
        if meta.file_type().is_symlink() || !meta.file_type().is_dir() {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Parakeet runtime directory is not a real directory",
            ));
        }
        if meta.uid() != owner_uid() {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Parakeet runtime directory is owned by another account",
            ));
        }
        if meta.mode() & 0o777 != 0o700 {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Parakeet runtime directory permissions are wider than 0700",
            ));
        }
        Ok(())
    }

    fn ensure_private_dir(dir: &Path) -> io::Result<()> {
        if let Some(parent) = dir.parent()
            && !parent.exists()
        {
            std::fs::create_dir_all(parent)?;
        }
        match DirBuilder::new().mode(0o700).create(dir) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
        verify_private_dir(dir)
    }

    /// True iff the kernel-recorded peer effective UID matches the current account.
    #[must_use]
    pub fn peer_is_this_account(stream: &tokio::net::UnixStream) -> bool {
        stream
            .peer_cred()
            .is_ok_and(|cred| cred.uid() == owner_uid())
    }

    struct StagingCleanup {
        staged_socket: PathBuf,
        staging_dir: PathBuf,
    }

    impl Drop for StagingCleanup {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.staged_socket);
            let _ = std::fs::remove_dir(&self.staging_dir);
        }
    }

    /// Owns a bound Unix domain socket listener and removes the socket path on `Drop`
    /// only when its `(dev, ino)` identity still matches.
    pub struct UnixSocketLease {
        listener: tokio::net::UnixListener,
        path: PathBuf,
        identity: (u64, u64),
    }

    impl UnixSocketLease {
        /// Bind the resolved socket path safely inside either a `0o755` `health/` directory
        /// (without altering `health/` permissions) or a verified `0o700` runtime fallback dir.
        pub async fn bind(resolved: &ResolvedUnixSocket) -> io::Result<Self> {
            let path = &resolved.path;
            let parent = path.parent().ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidInput, "socket path has no parent")
            })?;
            if resolved.is_fallback_runtime_dir {
                ensure_private_dir(parent)?;
            } else {
                std::fs::create_dir_all(parent)?;
            }

            // Acquire companion bind lock (never unlinked, so locks cannot split across inodes).
            let lock_path = path.with_extension("bind.lock");
            let lock_file = OpenOptions::new()
                .create(true)
                .read(true)
                .write(true)
                .mode(0o600)
                .custom_flags((OFlag::O_NOFOLLOW | OFlag::O_NONBLOCK).bits())
                .open(&lock_path)?;
            let lock_meta = lock_file.metadata()?;
            if !lock_meta.file_type().is_file() || lock_meta.uid() != owner_uid() {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "Parakeet bind lock has unexpected type or owner",
                ));
            }
            let _lock =
                Flock::lock(lock_file, FlockArg::LockExclusiveNonblock).map_err(|(_, errno)| {
                    match errno {
                        Errno::EAGAIN => {
                            io::Error::new(io::ErrorKind::AddrInUse, "Parakeet bind lock held")
                        }
                        other => io::Error::from_raw_os_error(other as i32),
                    }
                })?;

            probe_existing_socket(path).await?;

            // Fixed-width 14-byte suffix `/.p-<8hex>/s` matching `"/parakeet.sock"`.
            let mut nonce = [0_u8; 4];
            getrandom::fill(&mut nonce).map_err(|error| io::Error::other(error.to_string()))?;
            let hex: String = nonce.iter().map(|b| format!("{b:02x}")).collect();
            let staging_dir = parent.join(format!(".p-{hex}"));
            let staged_socket = staging_dir.join("s");
            if path_byte_len(&staged_socket) > MAX_SUN_PATH_BYTES {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "staging socket path exceeds sun_path limit",
                ));
            }
            DirBuilder::new().mode(0o700).create(&staging_dir)?;
            let _cleanup = StagingCleanup {
                staged_socket: staged_socket.clone(),
                staging_dir: staging_dir.clone(),
            };

            let std_listener = std::os::unix::net::UnixListener::bind(&staged_socket)?;
            std::fs::set_permissions(&staged_socket, std::fs::Permissions::from_mode(0o600))?;
            std::fs::rename(&staged_socket, path)?;
            let meta = std::fs::symlink_metadata(path)?;
            std_listener.set_nonblocking(true)?;
            let listener = tokio::net::UnixListener::from_std(std_listener)?;
            Ok(Self {
                listener,
                path: path.to_path_buf(),
                identity: (meta.dev(), meta.ino()),
            })
        }

        #[must_use]
        pub fn path(&self) -> &Path {
            &self.path
        }

        #[must_use]
        pub fn listener(&self) -> &tokio::net::UnixListener {
            &self.listener
        }

        #[must_use]
        pub fn identity(&self) -> (u64, u64) {
            self.identity
        }
    }

    impl Drop for UnixSocketLease {
        fn drop(&mut self) {
            if std::fs::symlink_metadata(&self.path)
                .is_ok_and(|meta| (meta.dev(), meta.ino()) == self.identity)
            {
                let _ = std::fs::remove_file(&self.path);
            }
        }
    }

    async fn probe_existing_socket(path: &Path) -> io::Result<()> {
        let meta = match std::fs::symlink_metadata(path) {
            Ok(meta) => meta,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(error),
        };
        if meta.file_type().is_symlink() || !meta.file_type().is_socket() {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "existing Parakeet socket path is not a Unix socket",
            ));
        }
        if meta.uid() != owner_uid() {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "existing Parakeet socket is owned by another account",
            ));
        }
        match tokio::time::timeout(STALE_PROBE_TIMEOUT, tokio::net::UnixStream::connect(path)).await
        {
            Ok(Ok(_live)) => Err(io::Error::new(
                io::ErrorKind::AddrInUse,
                "Parakeet helper socket is already served",
            )),
            Err(_elapsed) => Err(io::Error::new(
                io::ErrorKind::AddrInUse,
                "Parakeet helper socket probe timed out (treating as live)",
            )),
            Ok(Err(error))
                if matches!(
                    error.kind(),
                    io::ErrorKind::ConnectionRefused | io::ErrorKind::NotFound
                ) =>
            {
                match std::fs::remove_file(path) {
                    Ok(()) => Ok(()),
                    Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(()),
                    Err(err) => Err(err),
                }
            }
            Ok(Err(error)) => Err(error),
        }
    }
}

/// Reusable async framed client generic over any bidirectional stream (`UnixStream`,
/// `NamedPipeClient`, or in-memory `tokio::io::DuplexStream`).
pub struct FramedClient<S> {
    stream: S,
    max_audio_seconds: u32,
    max_request_bytes: usize,
    max_output_bytes: usize,
}

impl<S: AsyncRead + AsyncWrite + Unpin> FramedClient<S> {
    pub fn new(stream: S) -> Self {
        Self {
            stream,
            max_audio_seconds: DEFAULT_MAX_AUDIO_SECONDS,
            max_request_bytes: DEFAULT_MAX_REQUEST_BODY_BYTES,
            max_output_bytes: DEFAULT_MAX_OUTPUT_BYTES,
        }
    }

    #[must_use]
    pub fn with_limits(
        mut self,
        max_audio_seconds: u32,
        max_request_bytes: usize,
        max_output_bytes: usize,
    ) -> Self {
        self.max_audio_seconds = max_audio_seconds;
        self.max_request_bytes = max_request_bytes;
        self.max_output_bytes = max_output_bytes;
        self
    }

    pub async fn health(&mut self, timeout: Duration) -> Result<HealthResponse, ClientError> {
        let req = Frame::encode_json(
            MessageKind::HealthRequest,
            &serde_json::json!({}),
            Vec::new(),
        )?;
        let reply = self.round_trip(&req, timeout).await?;
        match reply.kind {
            MessageKind::HealthResponse => Ok(reply.decode_header()?),
            MessageKind::ErrorResponse => Err(ClientError::Remote(reply.decode_header()?)),
            other => Err(ClientError::UnexpectedResponse(other)),
        }
    }

    pub async fn transcribe_pcm(
        &mut self,
        request_id: u64,
        samples: &[f32],
        timeout: Duration,
    ) -> Result<(TranscribePcmResponse, NormalizedTranscript), ClientError> {
        let (body, digest) = encode_pcm_f32le(samples, self.max_audio_seconds)?;
        let samples_len = u32::try_from(samples.len()).map_err(|_| FrameError::AudioTooLong {
            samples: samples.len(),
            max_samples: self.max_audio_seconds as usize * SAMPLE_RATE as usize,
        })?;
        let header = TranscribePcmRequest {
            request_id,
            sample_rate: SAMPLE_RATE,
            samples_len,
            audio_sha256: digest.clone(),
            decoder: 0,
        };
        let req = Frame::encode_json(MessageKind::TranscribePcmRequest, &header, body)?;
        let reply = self.round_trip(&req, timeout).await?;
        match reply.kind {
            MessageKind::TranscribePcmResponse => {
                let meta: TranscribePcmResponse = reply.decode_header()?;
                if meta.request_id != request_id {
                    return Err(ClientError::Frame(FrameError::RequestIdMismatch {
                        expected: request_id,
                        actual: meta.request_id,
                    }));
                }
                if meta.audio_sha256 != digest {
                    return Err(ClientError::DigestMismatch);
                }
                let transcript: NormalizedTranscript =
                    serde_json::from_slice(&reply.body).map_err(|_| ClientError::InvalidPayload)?;
                Ok((meta, transcript))
            }
            MessageKind::ErrorResponse => Err(ClientError::Remote(reply.decode_header()?)),
            other => Err(ClientError::UnexpectedResponse(other)),
        }
    }

    pub async fn shutdown(&mut self, timeout: Duration) -> Result<ShutdownAck, ClientError> {
        let req = Frame::encode_json(
            MessageKind::ShutdownRequest,
            &ShutdownRequest {},
            Vec::new(),
        )?;
        let reply = self.round_trip(&req, timeout).await?;
        match reply.kind {
            MessageKind::ShutdownAck => Ok(reply.decode_header()?),
            MessageKind::ErrorResponse => Err(ClientError::Remote(reply.decode_header()?)),
            other => Err(ClientError::UnexpectedResponse(other)),
        }
    }

    async fn round_trip(&mut self, req: &Frame, timeout: Duration) -> Result<Frame, ClientError> {
        let max_req = self.max_request_bytes;
        let max_out = self.max_output_bytes;
        tokio::time::timeout(timeout, async {
            write_frame(&mut self.stream, req, max_req).await?;
            read_frame(&mut self.stream, max_out).await
        })
        .await
        .map_err(|_| {
            ClientError::Io(io::Error::new(
                io::ErrorKind::TimedOut,
                "Parakeet helper request timed out",
            ))
        })?
        .map_err(ClientError::Frame)
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub type ParakeetClient = FramedClient<tokio::net::UnixStream>;

#[cfg(windows)]
pub type ParakeetClient = FramedClient<tokio::net::windows::named_pipe::NamedPipeClient>;

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub async fn connect_journal(
    journal_dir: &Path,
    timeout: Duration,
) -> Result<ParakeetClient, ClientError> {
    let resolved = unix::resolve_unix_socket_path(journal_dir)?;
    connect_resolved_unix(&resolved, timeout).await
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub async fn connect_resolved_unix(
    resolved: &unix::ResolvedUnixSocket,
    timeout: Duration,
) -> Result<ParakeetClient, ClientError> {
    if resolved.is_fallback_runtime_dir {
        let parent = resolved.path.parent().ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidInput, "socket path has no parent")
        })?;
        unix::verify_private_dir(parent)?;
    }
    let stream = tokio::time::timeout(timeout, tokio::net::UnixStream::connect(&resolved.path))
        .await
        .map_err(|_| {
            io::Error::new(
                io::ErrorKind::TimedOut,
                "Parakeet helper Unix socket connect timed out",
            )
        })??;
    if !unix::peer_is_this_account(&stream) {
        return Err(ClientError::PeerAuth);
    }
    Ok(FramedClient::new(stream))
}

#[cfg(windows)]
pub async fn connect_journal(
    journal_dir: &Path,
    timeout: Duration,
) -> Result<ParakeetClient, ClientError> {
    let logical = logical_socket_path(journal_dir);
    let stream =
        solstone_core_callosum::private_pipe::connect_private_pipe_async(&logical, timeout).await?;
    Ok(FramedClient::new(stream))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn socket_path_selection_is_deterministic_and_respects_fixed_sun_path_budget() {
        assert_eq!(
            format!("/{SOCKET_FILENAME}").len(),
            FIXED_SOCKET_SUFFIX_BYTES
        );
        assert_eq!("/.p-01234567/s".len(), FIXED_SOCKET_SUFFIX_BYTES);

        let short_journal = Path::new("/tmp/j");
        let (path, fallback) = choose_unix_socket_path(
            short_journal,
            Some(Path::new("/home/owner")),
            Path::new("/var/tmp"),
            1000,
            107,
        );
        assert!(!fallback);
        assert_eq!(path, Path::new("/tmp/j/health/parakeet.sock"));

        // Exact boundary fits; 1 byte longer switches to deterministic home runtime path.
        let health_prefix =
            "/".to_owned() + &"a".repeat(107 - "/health".len() - FIXED_SOCKET_SUFFIX_BYTES - 1);
        let at_limit = PathBuf::from(&health_prefix);
        let (fit_path, fit_fb) = choose_unix_socket_path(
            &at_limit,
            Some(Path::new("/home/u")),
            Path::new("/var/tmp"),
            1000,
            107,
        );
        assert!(!fit_fb);
        assert_eq!(path_byte_len(&fit_path), 107);

        let over_limit = PathBuf::from(format!("{health_prefix}b"));
        let (fb_path, is_fb) = choose_unix_socket_path(
            &over_limit,
            Some(Path::new("/home/u")),
            Path::new("/var/tmp"),
            1000,
            107,
        );
        assert!(is_fb);
        assert!(
            fb_path
                .to_string_lossy()
                .replace('\\', "/")
                .starts_with("/home/u/.local/run/solstone/pk-")
        );
        assert!(path_byte_len(&fb_path) <= 107);

        // Long home dir falls back to canonical /private/var/tmp/solstone-<uid> under macOS 103-byte cap.
        let long_home = PathBuf::from("/".to_owned() + &"h".repeat(90));
        let (vt_path, vt_fb) = choose_unix_socket_path(
            &over_limit,
            Some(&long_home),
            Path::new("/private/var/tmp"),
            u32::MAX,
            103,
        );
        assert!(vt_fb);
        assert!(
            vt_path
                .to_string_lossy()
                .replace('\\', "/")
                .starts_with("/private/var/tmp/solstone-4294967295/pk-")
        );
        assert!(path_byte_len(&vt_path) <= 103);

        // Calling repeatedly yields identical path (zero PID dependence).
        let (vt_path_2, _) = choose_unix_socket_path(
            &over_limit,
            Some(&long_home),
            Path::new("/private/var/tmp"),
            u32::MAX,
            103,
        );
        assert_eq!(vt_path, vt_path_2);
    }
}

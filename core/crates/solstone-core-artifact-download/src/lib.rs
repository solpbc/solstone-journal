// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Verified artifact download primitives shared by native installers.

#[cfg(any(unix, test, feature = "runtime-fetch-test"))]
use std::fs;
use std::fs::File;
use std::io::Read;
use std::path::Path;

use sha2::{Digest, Sha256};
use solstone_core_assets::RuntimeFetchHandle;
use thiserror::Error;

const MAX_REDIRECT_HOPS: u8 = 5;
const OWNER_ORIGIN_HOST: &str = "updates.solstone.app";

const BUILDER_INPUT_ALLOWED_HOSTS: &[&str] = &[
    "github.com",
    "codeload.github.com",
    "objects.githubusercontent.com",
    "release-assets.githubusercontent.com",
    "github-releases.githubusercontent.com",
    "ziglang.org",
    "cmake.org",
    "static.rust-lang.org",
    "www.python.org",
    "files.pythonhosted.org",
    // Controlled Windows FFmpeg builder inputs. These remain builder-only;
    // every archive is byte-pinned by the distribution input table.
    "repo.msys2.org",
    "www.nasm.us",
    // Screen OCR detector, recognizer and dictionary inputs. Each is pinned
    // by commit and SHA-256 in core/screen-ocr-helper/recipe.toml; the
    // resolve URL redirects to Hugging Face's Xet CDN.
    "huggingface.co",
    "us.aws.cdn.hf.co",
    "cas-bridge.xethub.hf.co",
];

#[derive(Debug, Clone, Copy)]
struct DownloadHostPolicy<'a> {
    allowed_hosts: &'a [&'a str],
    allow_http: bool,
}

#[derive(Debug, Error)]
pub enum ArchiveError {
    #[error("archive member escapes destination: {0}")]
    PathEscape(String),
    #[error("sha256 mismatch: expected {expected}, got {actual}")]
    DigestMismatch { expected: String, actual: String },
    #[error("download size mismatch: expected {expected} bytes, got {actual}")]
    SizeMismatch { expected: u64, actual: u64 },
    #[error("download host refused: {host}")]
    HostRefused { host: String },
    #[error("download scheme refused for {host}: {scheme}")]
    InsecureScheme { scheme: String, host: String },
    #[error("download redirect hop limit exceeded: {limit}")]
    RedirectHopLimitExceeded { limit: u8 },
    #[error("download URL authority must not include userinfo: {authority}")]
    UrlUserinfoRefused { authority: String },
    #[error("download origin unavailable at {host}: {message}")]
    OriginUnavailable { host: String, message: String },
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error("download failed: {0}")]
    Download(String),
}

/// Where the bytes of a verified artifact came from.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FetchReceipt {
    /// Whether this call put the artifact at its destination. False when the
    /// destination already held it.
    pub published: bool,
    /// Bytes already on disk that this call kept.
    pub resumed_bytes: u64,
    /// Response body bytes this call received.
    pub transferred_bytes: u64,
}

/// How far a fetch has come, and where it started.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FetchProgress {
    /// Bytes of the artifact on disk so far, `resumed_bytes` included.
    pub received_bytes: u64,
    /// Bytes already on disk that this call kept. Zero when the origin sent
    /// the whole artifact, whatever was there before.
    pub resumed_bytes: u64,
}

#[cfg(feature = "runtime-fetch-test")]
pub trait FakeRuntimeFetch: 'static {
    fn fetch(&self, url: &str, sha256: &str, size_bytes: u64) -> Result<Vec<u8>, ArchiveError>;
}

#[cfg(feature = "runtime-fetch-test")]
#[derive(Debug, Clone)]
pub struct RuntimeFetchLoopback {
    pub base_url: String,
    pub allowed_hosts: Vec<String>,
    pub allow_http: bool,
}

#[cfg(feature = "runtime-fetch-test")]
thread_local! {
    static FAKE_RUNTIME_FETCH: std::cell::RefCell<Option<std::rc::Rc<dyn FakeRuntimeFetch>>> =
        const { std::cell::RefCell::new(None) };
    static RUNTIME_FETCH_LOOPBACK: std::cell::RefCell<Option<RuntimeFetchLoopback>> =
        const { std::cell::RefCell::new(None) };
    static BUILDER_FETCH_LOOPBACK: std::cell::RefCell<Option<(Vec<String>, bool)>> =
        const { std::cell::RefCell::new(None) };
}

#[cfg(feature = "runtime-fetch-test")]
pub fn with_fake_runtime_fetch<F: FakeRuntimeFetch, T>(
    fake: &std::rc::Rc<F>,
    f: impl FnOnce() -> T,
) -> T {
    struct Guard(Option<std::rc::Rc<dyn FakeRuntimeFetch>>);
    impl Drop for Guard {
        fn drop(&mut self) {
            FAKE_RUNTIME_FETCH.with(|cell| *cell.borrow_mut() = self.0.take());
        }
    }
    let prev = FAKE_RUNTIME_FETCH.with(|cell| cell.borrow_mut().replace(fake.clone()));
    let _guard = Guard(prev);
    f()
}

#[cfg(feature = "runtime-fetch-test")]
pub fn with_runtime_fetch_loopback<T>(loopback: RuntimeFetchLoopback, f: impl FnOnce() -> T) -> T {
    struct Guard(Option<RuntimeFetchLoopback>);
    impl Drop for Guard {
        fn drop(&mut self) {
            RUNTIME_FETCH_LOOPBACK.with(|cell| *cell.borrow_mut() = self.0.take());
        }
    }
    let prev = RUNTIME_FETCH_LOOPBACK.with(|cell| cell.borrow_mut().replace(loopback));
    let _guard = Guard(prev);
    f()
}

#[cfg(feature = "runtime-fetch-test")]
pub fn with_builder_fetch_loopback<T>(
    extra_hosts: &[&str],
    allow_http: bool,
    f: impl FnOnce() -> T,
) -> T {
    struct Guard(Option<(Vec<String>, bool)>);
    impl Drop for Guard {
        fn drop(&mut self) {
            BUILDER_FETCH_LOOPBACK.with(|cell| *cell.borrow_mut() = self.0.take());
        }
    }
    let hosts = extra_hosts.iter().map(|s| (*s).to_owned()).collect();
    let prev = BUILDER_FETCH_LOOPBACK.with(|cell| cell.borrow_mut().replace((hosts, allow_http)));
    let _guard = Guard(prev);
    f()
}

pub fn verify_sha256(path: &Path, expected: &str) -> Result<String, ArchiveError> {
    verify_sha256_with_cancel(path, expected, None)
}

/// Verify every byte unless this operation is cancelled. Interruption never
/// means digest corruption and must not discard a retained download.
pub fn verify_sha256_with_cancel(
    path: &Path,
    expected: &str,
    cancelled: Option<&dyn Fn() -> bool>,
) -> Result<String, ArchiveError> {
    let actual = sha256_file_with_cancel(path, cancelled)?;
    if !actual.eq_ignore_ascii_case(expected) {
        return Err(ArchiveError::DigestMismatch {
            expected: expected.to_owned(),
            actual,
        });
    }
    Ok(actual)
}

/// Hash a whole file with an operation-local cancellation checkpoint between
/// bounded reads. A blocked filesystem read still has to return before joining.
pub fn sha256_file_with_cancel(
    path: &Path,
    cancelled: Option<&dyn Fn() -> bool>,
) -> Result<String, ArchiveError> {
    resume::checkpoint(cancelled)?;
    let mut file = File::open(path)?;
    let mut digest = Sha256::new();
    let mut chunk = vec![0_u8; 1024 * 1024];
    loop {
        resume::checkpoint(cancelled)?;
        let size = match file.read(&mut chunk) {
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            result => result?,
        };
        if size == 0 {
            break;
        }
        digest.update(&chunk[..size]);
    }
    resume::checkpoint(cancelled)?;
    let actual: String = digest
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    Ok(actual)
}

/// Download an owner runtime artifact verified by a [`RuntimeFetchHandle`].
///
/// Skips network when `destination` already exists and matches SHA-256 (returning `Ok(false)`).
/// Otherwise writes `destination` atomically via a temporary file and returns `Ok(true)`.
pub fn download_runtime_fetch(
    handle: &RuntimeFetchHandle,
    destination: &Path,
    progress: impl FnMut(u64, Option<u64>),
) -> Result<bool, ArchiveError> {
    download_runtime_fetch_with_cancel(handle, destination, progress, None)
}

/// Cooperatively stop an app-owned fetch, retaining its bound resumable prefix.
/// Cancellation is `ArchiveError::Io` with `ErrorKind::Interrupted`. Network
/// reads have a two-second idle bound and hashing checks between 1 MiB reads.
/// Connect/header work and filesystem I/O can take longer, so callers must
/// retain their worker until it has actually joined.
pub fn download_runtime_fetch_cancellable(
    handle: &RuntimeFetchHandle,
    destination: &Path,
    progress: impl FnMut(u64, Option<u64>),
    cancelled: &dyn Fn() -> bool,
) -> Result<bool, ArchiveError> {
    download_runtime_fetch_with_cancel(handle, destination, progress, Some(cancelled))
}

/// [`download_runtime_fetch_cancellable`], reporting how much was already on
/// disk and how much came over the network.
pub fn download_runtime_fetch_with_receipt(
    handle: &RuntimeFetchHandle,
    destination: &Path,
    mut progress: impl FnMut(FetchProgress),
    cancelled: &dyn Fn() -> bool,
) -> Result<FetchReceipt, ArchiveError> {
    fetch_runtime(handle, destination, &mut progress, Some(cancelled))
}

fn download_runtime_fetch_with_cancel(
    handle: &RuntimeFetchHandle,
    destination: &Path,
    mut progress: impl FnMut(u64, Option<u64>),
    cancelled: Option<&dyn Fn() -> bool>,
) -> Result<bool, ArchiveError> {
    let total = Some(handle.size_bytes());
    fetch_runtime(
        handle,
        destination,
        &mut |at| progress(at.received_bytes, total),
        cancelled,
    )
    .map(|receipt| receipt.published)
}

fn fetch_runtime(
    handle: &RuntimeFetchHandle,
    destination: &Path,
    progress: &mut dyn FnMut(FetchProgress),
    cancelled: Option<&dyn Fn() -> bool>,
) -> Result<FetchReceipt, ArchiveError> {
    resume::checkpoint(cancelled)?;
    #[cfg(feature = "runtime-fetch-test")]
    {
        let fake_opt = FAKE_RUNTIME_FETCH.with(|cell| cell.borrow().clone());
        if let Some(fake) = fake_opt {
            if destination.is_file()
                && destination
                    .metadata()
                    .is_ok_and(|meta| meta.len() == handle.size_bytes())
                && resume::verified_or_mismatch(destination, handle.sha256(), cancelled)?
            {
                return Ok(FetchReceipt {
                    published: false,
                    resumed_bytes: handle.size_bytes(),
                    transferred_bytes: 0,
                });
            }
            let url = format!("https://{OWNER_ORIGIN_HOST}/{}", handle.origin_key());
            let bytes = fake.fetch(&url, handle.sha256(), handle.size_bytes())?;
            resume::checkpoint(cancelled)?;
            write_and_verify_bytes(&bytes, handle.sha256(), handle.size_bytes(), destination)?;
            return Ok(FetchReceipt {
                published: true,
                resumed_bytes: 0,
                transferred_bytes: handle.size_bytes(),
            });
        }
    }

    let origin_key = handle.origin_key();
    let expected_size = handle.size_bytes();
    let sha256 = handle.sha256();

    #[cfg(feature = "runtime-fetch-test")]
    let (url, loopback_hosts, allow_http) = {
        let loopback_opt = RUNTIME_FETCH_LOOPBACK.with(|cell| cell.borrow().clone());
        if let Some(loopback) = loopback_opt {
            let url = format!("{}/{}", loopback.base_url.trim_end_matches('/'), origin_key);
            (url, loopback.allowed_hosts, loopback.allow_http)
        } else {
            let url = format!("https://{OWNER_ORIGIN_HOST}/{origin_key}");
            (url, vec![OWNER_ORIGIN_HOST.to_string()], false)
        }
    };
    #[cfg(feature = "runtime-fetch-test")]
    let host_refs: Vec<&str> = loopback_hosts.iter().map(|s| s.as_str()).collect();
    #[cfg(feature = "runtime-fetch-test")]
    let policy = DownloadHostPolicy {
        allowed_hosts: &host_refs,
        allow_http,
    };

    #[cfg(not(feature = "runtime-fetch-test"))]
    let (url, policy) = {
        let url = format!("https://{OWNER_ORIGIN_HOST}/{origin_key}");
        let policy = DownloadHostPolicy {
            allowed_hosts: &[OWNER_ORIGIN_HOST],
            allow_http: false,
        };
        (url, policy)
    };

    fetch_verified_url(
        &url,
        sha256,
        Some(expected_size),
        destination,
        &policy,
        progress,
        cancelled,
    )
}

#[cfg(feature = "runtime-fetch-test")]
fn write_and_verify_bytes(
    bytes: &[u8],
    expected_sha256: &str,
    expected_size: u64,
    destination: &Path,
) -> Result<(), ArchiveError> {
    if bytes.len() as u64 != expected_size {
        return Err(ArchiveError::SizeMismatch {
            expected: expected_size,
            actual: bytes.len() as u64,
        });
    }
    let actual_sha = format!("{:x}", Sha256::digest(bytes));
    if actual_sha != expected_sha256 {
        return Err(ArchiveError::DigestMismatch {
            expected: expected_sha256.to_owned(),
            actual: actual_sha,
        });
    }
    let parent = destination
        .parent()
        .ok_or_else(|| ArchiveError::Download("destination has no parent".to_owned()))?;
    fs::create_dir_all(parent)?;
    let filename = destination
        .file_name()
        .ok_or_else(|| ArchiveError::Download("destination has no file name".to_owned()))?;
    let temporary = parent.join(format!(".{}.part", filename.to_string_lossy()));
    fs::write(&temporary, bytes)?;
    fs::rename(&temporary, destination)?;
    Ok(())
}

/// Fetch builder inputs from allowed upstream hosts.
///
/// Refuses `OWNER_ORIGIN_HOST` unconditionally before any network attempt or fake consultation.
pub fn ensure_verified_url(
    url: &str,
    sha256: &str,
    expected_size: Option<u64>,
    destination: &Path,
    mut progress: impl FnMut(u64, Option<u64>),
) -> Result<bool, ArchiveError> {
    let parsed = parse_absolute_url(url)?;
    if parsed.host.eq_ignore_ascii_case(OWNER_ORIGIN_HOST) {
        return Err(ArchiveError::HostRefused { host: parsed.host });
    }

    #[cfg(feature = "runtime-fetch-test")]
    let (extra_hosts, allow_http) = BUILDER_FETCH_LOOPBACK
        .with(|cell| cell.borrow().clone())
        .unwrap_or_default();
    #[cfg(feature = "runtime-fetch-test")]
    let mut allowed_strings: Vec<String> = BUILDER_INPUT_ALLOWED_HOSTS
        .iter()
        .map(|s| (*s).to_owned())
        .collect();
    #[cfg(feature = "runtime-fetch-test")]
    for h in extra_hosts {
        if !h.eq_ignore_ascii_case(OWNER_ORIGIN_HOST) {
            allowed_strings.push(h);
        }
    }
    #[cfg(feature = "runtime-fetch-test")]
    let host_refs: Vec<&str> = allowed_strings.iter().map(|s| s.as_str()).collect();
    #[cfg(feature = "runtime-fetch-test")]
    let policy = DownloadHostPolicy {
        allowed_hosts: &host_refs,
        allow_http,
    };

    #[cfg(not(feature = "runtime-fetch-test"))]
    let policy = DownloadHostPolicy {
        allowed_hosts: BUILDER_INPUT_ALLOWED_HOSTS,
        allow_http: false,
    };

    download_verified_url_internal(
        url,
        sha256,
        expected_size,
        destination,
        &policy,
        &mut progress,
        None,
    )
}

/// Fetch a builder input sol pbc builds itself (a `-sol` catalog row whose
/// upstream is the owner origin), from the owner origin only, by the row's
/// own origin key. The bytes are pinned like any builder input. Third-party
/// inputs keep going through [`ensure_verified_url`], which never admits the
/// owner origin.
pub fn ensure_verified_owner_built_input(
    origin_key: &str,
    sha256: &str,
    expected_size: Option<u64>,
    destination: &Path,
    mut progress: impl FnMut(u64, Option<u64>),
) -> Result<bool, ArchiveError> {
    if origin_key.is_empty()
        || origin_key.starts_with('/')
        || origin_key.contains("..")
        || origin_key.contains("://")
    {
        return Err(ArchiveError::Download(format!(
            "owner-built input key refused: {origin_key}"
        )));
    }
    let url = format!("https://{OWNER_ORIGIN_HOST}/{origin_key}");
    let policy = DownloadHostPolicy {
        allowed_hosts: &[OWNER_ORIGIN_HOST],
        allow_http: false,
    };
    download_verified_url_internal(
        &url,
        sha256,
        expected_size,
        destination,
        &policy,
        &mut progress,
        None,
    )
}

/// Whether a catalog row is one sol pbc builds and serves itself: its
/// upstream is exactly the owner origin at its own key.
#[must_use]
pub fn is_owner_built(upstream_url: &str, origin_key: &str) -> bool {
    upstream_url == format!("https://{OWNER_ORIGIN_HOST}/{origin_key}")
}

pub mod generation;

mod resume;

use resume::{download_verified_url_internal, fetch_verified_url};
pub use resume::{retained_prefix_bytes, retained_prefix_bytes_with_cancel};

#[derive(Debug, Clone)]
struct AbsoluteUrl {
    scheme: String,
    authority: String,
    host: String,
    path_and_query: String,
}

impl AbsoluteUrl {
    fn as_str(&self) -> String {
        format!(
            "{}://{}{}",
            self.scheme, self.authority, self.path_and_query
        )
    }
}

fn validate_url(url: &str, policy: &DownloadHostPolicy<'_>) -> Result<AbsoluteUrl, ArchiveError> {
    let parsed = parse_absolute_url(url)?;
    if !policy
        .allowed_hosts
        .iter()
        .any(|allowed| allowed.eq_ignore_ascii_case(&parsed.host))
    {
        return Err(ArchiveError::HostRefused {
            host: parsed.host.clone(),
        });
    }
    if parsed.scheme == "http" && !policy.allow_http {
        return Err(ArchiveError::InsecureScheme {
            scheme: parsed.scheme.clone(),
            host: parsed.host.clone(),
        });
    }
    Ok(parsed)
}

fn parse_absolute_url(url: &str) -> Result<AbsoluteUrl, ArchiveError> {
    let url = url.split('#').next().unwrap_or_default();
    let (scheme, rest) = url
        .split_once("://")
        .ok_or_else(|| ArchiveError::Download("URL must be absolute http(s) URL".to_owned()))?;
    if !is_scheme(scheme) {
        return Err(ArchiveError::Download(
            "URL has malformed scheme".to_owned(),
        ));
    }
    let scheme = scheme.to_ascii_lowercase();
    if scheme != "http" && scheme != "https" {
        return Err(ArchiveError::Download(format!(
            "unsupported URL scheme: {scheme}"
        )));
    }
    let authority_end = rest.find(['/', '?']).unwrap_or(rest.len());
    let authority = &rest[..authority_end];
    if authority.contains('@') {
        return Err(ArchiveError::UrlUserinfoRefused {
            authority: authority.to_owned(),
        });
    }
    let (host, authority) = parse_authority(authority)?;
    let path_and_query = match &rest[authority_end..] {
        "" => "/".to_owned(),
        query if query.starts_with('?') => format!("/{query}"),
        path => path.to_owned(),
    };
    Ok(AbsoluteUrl {
        scheme,
        authority,
        host,
        path_and_query,
    })
}

fn parse_authority(authority: &str) -> Result<(String, String), ArchiveError> {
    if authority.is_empty() || authority.bytes().any(|byte| byte.is_ascii_whitespace()) {
        return Err(ArchiveError::Download(
            "URL has malformed authority".to_owned(),
        ));
    }
    if let Some(bracketed) = authority.strip_prefix('[') {
        let Some((host, tail)) = bracketed.split_once(']') else {
            return Err(ArchiveError::Download(
                "URL has malformed bracketed IPv6 host".to_owned(),
            ));
        };
        let port = parse_port(tail)?;
        if host.is_empty() {
            return Err(ArchiveError::Download("URL has empty host".to_owned()));
        }
        let host = host.to_ascii_lowercase();
        let authority = match port {
            Some(port) => format!("[{host}]:{port}"),
            None => format!("[{host}]"),
        };
        return Ok((host, authority));
    }
    if authority.contains(['[', ']']) {
        return Err(ArchiveError::Download("URL has malformed host".to_owned()));
    }
    let (host, port) = match authority.split_once(':') {
        Some((host, port)) if !port.contains(':') => (host, Some(parse_port_suffix(port)?)),
        Some(_) => return Err(ArchiveError::Download("URL has malformed host".to_owned())),
        None => (authority, None),
    };
    if host.is_empty() {
        return Err(ArchiveError::Download("URL has empty host".to_owned()));
    }
    let host = host.to_ascii_lowercase();
    let authority = port.map_or_else(|| host.clone(), |port| format!("{host}:{port}"));
    Ok((host, authority))
}

fn parse_port(tail: &str) -> Result<Option<u16>, ArchiveError> {
    if tail.is_empty() {
        return Ok(None);
    }
    let Some(port) = tail.strip_prefix(':') else {
        return Err(ArchiveError::Download(
            "URL has malformed bracketed IPv6 host".to_owned(),
        ));
    };
    Ok(Some(parse_port_suffix(port)?))
}

fn parse_port_suffix(port: &str) -> Result<u16, ArchiveError> {
    if port.is_empty() || !port.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(ArchiveError::Download("URL has malformed port".to_owned()));
    }
    port.parse()
        .map_err(|_| ArchiveError::Download("URL has malformed port".to_owned()))
}

fn resolve_location(current: &AbsoluteUrl, location: &str) -> Result<AbsoluteUrl, ArchiveError> {
    let location = location.split('#').next().unwrap_or_default();
    if location.is_empty() {
        return Err(ArchiveError::Download(
            "redirect Location is empty".to_owned(),
        ));
    }
    if has_scheme_prefix(location) {
        return parse_absolute_url(location);
    }
    if location.starts_with("//") {
        return parse_absolute_url(&format!("{}:{location}", current.scheme));
    }
    let path_and_query =
        if location.starts_with('/') {
            location.to_owned()
        } else if location.starts_with('?') {
            let path = current.path_and_query.split('?').next().unwrap_or("/");
            format!("{path}{location}")
        } else {
            let (relative_path, query) = location
                .split_once('?')
                .map_or((location, None), |(path, query)| (path, Some(query)));
            let current_path = current.path_and_query.split('?').next().unwrap_or("/");
            let base = current_path.rsplit_once('/').map_or("/", |(parent, _)| {
                if parent.is_empty() { "/" } else { parent }
            });
            let path = normalize_path(&format!("{base}/{relative_path}"));
            query.map_or(path.clone(), |query| format!("{path}?{query}"))
        };
    parse_absolute_url(&format!(
        "{}://{}{}",
        current.scheme, current.authority, path_and_query
    ))
}

fn normalize_path(path: &str) -> String {
    let trailing_slash = path.ends_with('/');
    let mut components = Vec::new();
    for component in path.split('/') {
        match component {
            "" | "." => {}
            ".." => {
                components.pop();
            }
            value => components.push(value),
        }
    }
    let mut normalized = format!("/{}", components.join("/"));
    if trailing_slash && normalized != "/" {
        normalized.push('/');
    }
    normalized
}

fn has_scheme_prefix(value: &str) -> bool {
    value
        .split_once(':')
        .is_some_and(|(scheme, _)| is_scheme(scheme))
}

fn is_scheme(value: &str) -> bool {
    !value.is_empty()
        && value.bytes().enumerate().all(|(index, byte)| {
            byte.is_ascii_alphabetic() || (index > 0 && matches!(byte, b'+' | b'-' | b'.'))
        })
}

#[cfg(unix)]
pub fn make_executable(path: &Path) -> Result<(), ArchiveError> {
    use std::os::unix::fs::PermissionsExt;
    let metadata = fs::metadata(path)?;
    let mut permissions = metadata.permissions();
    permissions.set_mode(permissions.mode() | 0o111);
    fs::set_permissions(path, permissions)?;
    Ok(())
}

#[cfg(not(unix))]
pub fn make_executable(_path: &Path) -> Result<(), ArchiveError> {
    Ok(())
}

#[cfg(target_os = "macos")]
pub fn clear_macos_quarantine(path: &Path) -> Result<(), ArchiveError> {
    use std::process::Command;
    let status = Command::new("xattr")
        .arg("-r")
        .arg("-d")
        .arg("com.apple.quarantine")
        .arg(path)
        .status();
    if let Ok(status) = status
        && !status.success()
    {
        let _ = status;
    }
    Ok(())
}

#[cfg(not(target_os = "macos"))]
pub fn clear_macos_quarantine(_path: &Path) -> Result<(), ArchiveError> {
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn whole_file_digest_cancels_between_reads_without_accepting_an_unread_tail() {
        use super::*;
        use std::cell::Cell;
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("weights");
        let bytes = vec![23_u8; 2 * 1024 * 1024 + 1];
        let expected = format!("{:x}", Sha256::digest(&bytes));
        fs::write(&path, &bytes).unwrap();
        let checkpoints = Cell::new(0);
        let error = verify_sha256_with_cancel(
            &path,
            &expected,
            Some(&|| {
                checkpoints.set(checkpoints.get() + 1);
                checkpoints.get() >= 3
            }),
        )
        .unwrap_err();
        assert!(
            matches!(error, ArchiveError::Io(error) if error.kind() == std::io::ErrorKind::Interrupted)
        );
        assert_eq!(fs::read(&path).unwrap(), bytes);
        assert_eq!(
            verify_sha256_with_cancel(&path, &expected, Some(&|| false)).unwrap(),
            expected
        );
        let mut changed = bytes;
        *changed.last_mut().unwrap() ^= 1;
        fs::write(&path, changed).unwrap();
        assert!(matches!(
            verify_sha256_with_cancel(&path, &expected, Some(&|| false)),
            Err(ArchiveError::DigestMismatch { .. })
        ));
    }

    use super::*;
    use std::io::Write;

    #[test]
    fn sha256_mismatch_is_rejected() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("asset");
        File::create(&path).unwrap().write_all(b"asset").unwrap();
        let error = verify_sha256(&path, "00").expect_err("must refuse wrong digest");
        let ArchiveError::DigestMismatch { expected, actual } = error else {
            panic!("expected digest mismatch");
        };
        assert_eq!(expected, "00");
        assert_eq!(
            actual,
            "d59386e0ae435e292fbe0ebcdb954b75ed5fb3922091277cb19f798fc5d50718"
        );
    }

    #[test]
    fn digest_verification_fits_a_one_mib_stack() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("asset");
        File::create(&path)
            .unwrap()
            .write_all(&vec![0x5a_u8; 3 * 1024 * 1024])
            .unwrap();
        let expected = {
            let mut digest = Sha256::new();
            digest.update(vec![0x5a_u8; 3 * 1024 * 1024]);
            digest
                .finalize()
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect::<String>()
        };
        let probe = path.clone();
        let reference = expected.clone();
        let actual = std::thread::Builder::new()
            .stack_size(1024 * 1024)
            .spawn(move || verify_sha256(&probe, &reference).expect("hash the asset"))
            .expect("spawn worker with a Windows-sized stack")
            .join()
            .expect("hashing worker finished");
        assert_eq!(actual, expected);
    }

    #[test]
    fn allowed_host_comparison_is_case_insensitive_without_a_network_request() {
        let policy = DownloadHostPolicy {
            allowed_hosts: &["MiXeD.ExAmPlE"],
            allow_http: false,
        };
        assert_eq!(
            validate_url("https://mixed.example/asset", &policy)
                .unwrap()
                .host,
            "mixed.example"
        );
    }

    #[test]
    fn builder_input_policy_refuses_the_owner_origin() {
        let error = ensure_verified_url(
            "https://updates.solstone.app/assets/tool",
            "00",
            Some(10),
            Path::new("/nonexistent"),
            |_, _| {},
        )
        .expect_err("builder-input policy must not admit the owner origin");
        assert!(matches!(
            error,
            ArchiveError::HostRefused { host } if host == "updates.solstone.app"
        ));
    }

    #[test]
    fn only_a_row_at_its_own_owner_origin_key_is_owner_built() {
        assert!(is_owner_built(
            "https://updates.solstone.app/assets/x/1/x.bz2",
            "assets/x/1/x.bz2"
        ));
        assert!(!is_owner_built(
            "https://updates.solstone.app/assets/x/1/x.bz2",
            "assets/y/1/y.bz2"
        ));
        assert!(!is_owner_built("https://github.com/x/x.bz2", "x.bz2"));
        for key in ["", "/abs", "a/../b", "https://example.com/x"] {
            assert!(
                ensure_verified_owner_built_input(
                    key,
                    "00",
                    Some(1),
                    Path::new("/nonexistent"),
                    |_, _| {}
                )
                .is_err(),
                "{key}"
            );
        }
    }

    #[test]
    fn builder_input_policy_admits_each_pinned_upstream() {
        let policy = DownloadHostPolicy {
            allowed_hosts: BUILDER_INPUT_ALLOWED_HOSTS,
            allow_http: false,
        };
        for url in [
            "https://github.com/FFmpeg/FFmpeg/archive/deadbeef.tar.gz",
            "https://ziglang.org/download/0.16.0/zig-x86_64-linux-0.16.0.tar.xz",
            "https://cmake.org/files/v3.31/cmake-3.31.12-windows-x86_64.zip",
            "https://static.rust-lang.org/dist/rust-std.tar.xz",
            "https://www.python.org/ftp/python/3.12.10/python-3.12.10-embed-amd64.zip",
            "https://files.pythonhosted.org/packages/onnxruntime.whl",
            // Redirect targets of the screen OCR recipe's resolve URLs.
            "https://huggingface.co/api/resolve-cache/models/PaddlePaddle/PP-OCRv6_tiny_rec_onnx/2612ab37152ae0a677521bae4e1e3d4fb4cf7c30/inference.yml",
            "https://us.aws.cdn.hf.co/xet-bridge-us/6a279271dc67269551b59313/0f0b672e7a5f",
            "https://cas-bridge.xethub.hf.co/xet-bridge-us/6a279271dc67269551b59313/0f0b672e7a5f",
        ] {
            validate_url(url, &policy).unwrap_or_else(|error| panic!("{url}: {error}"));
        }
    }

    #[test]
    fn builder_input_policy_admits_every_screen_ocr_recipe_url() {
        let policy = DownloadHostPolicy {
            allowed_hosts: BUILDER_INPUT_ALLOWED_HOSTS,
            allow_http: false,
        };
        let recipe = std::fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../screen-ocr-helper/recipe.toml"),
        )
        .expect("read the screen OCR recipe");
        let urls: Vec<&str> = recipe
            .lines()
            .filter_map(|line| {
                let (key, value) = line.split_once('=')?;
                matches!(key.trim(), "url" | "source_url").then(|| value.trim().trim_matches('"'))
            })
            .collect();
        assert!(urls.len() >= 4, "recipe URLs not found: {urls:?}");
        for url in urls {
            validate_url(url, &policy).unwrap_or_else(|error| panic!("{url}: {error}"));
        }
    }

    #[test]
    fn ensure_verified_url_skips_a_matching_cache() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("cached");
        File::create(&path).unwrap().write_all(b"cached").unwrap();
        let digest: String = Sha256::digest(b"cached")
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        let fetched = ensure_verified_url(
            "https://github.com/example/missing",
            &digest,
            Some(6),
            &path,
            |_, _| {},
        )
        .expect("matching cache must not fetch");
        assert!(!fetched);
    }

    #[cfg(feature = "runtime-fetch-test")]
    #[test]
    fn fake_runtime_fetch_records_url_digest_and_size() {
        use solstone_core_assets::runtime_fetch_handle_fixture;
        use std::cell::RefCell;

        struct TestFake {
            calls: RefCell<Vec<(String, String, u64)>>,
            body: Vec<u8>,
        }
        impl FakeRuntimeFetch for TestFake {
            fn fetch(
                &self,
                url: &str,
                sha256: &str,
                size_bytes: u64,
            ) -> Result<Vec<u8>, ArchiveError> {
                self.calls
                    .borrow_mut()
                    .push((url.to_owned(), sha256.to_owned(), size_bytes));
                Ok(self.body.clone())
            }
        }

        let body = b"valid payload".to_vec();
        let sha256: &'static str =
            Box::leak(format!("{:x}", Sha256::digest(&body)).into_boxed_str());
        let size = body.len() as u64;

        let fake = std::rc::Rc::new(TestFake {
            calls: RefCell::new(Vec::new()),
            body: body.clone(),
        });

        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("target");
        let handle = runtime_fetch_handle_fixture("test-unit", "assets/test-key", sha256, size);

        with_fake_runtime_fetch(&fake, || {
            let fetched = download_runtime_fetch(&handle, &path, |_, _| {}).unwrap();
            assert!(fetched);
            assert_eq!(fs::read(&path).unwrap(), body);
            let again =
                download_runtime_fetch_with_receipt(&handle, &path, |_| {}, &|| false).unwrap();
            assert_eq!(
                again,
                FetchReceipt {
                    published: false,
                    resumed_bytes: size,
                    transferred_bytes: 0,
                }
            );
        });

        assert_eq!(fake.calls.borrow().len(), 1);
        let (url, recorded_sha, recorded_size) = &fake.calls.borrow()[0];
        assert_eq!(url, "https://updates.solstone.app/assets/test-key");
        assert_eq!(recorded_sha, &sha256);
        assert_eq!(*recorded_size, size);

        // Wrong bytes -> digest mismatch
        let bad_fake = std::rc::Rc::new(TestFake {
            calls: RefCell::new(Vec::new()),
            body: b"wrong payload".to_vec(),
        });
        let bad_path = directory.path().join("bad_target");
        with_fake_runtime_fetch(&bad_fake, || {
            let err = download_runtime_fetch(&handle, &bad_path, |_, _| {}).unwrap_err();
            assert!(matches!(err, ArchiveError::DigestMismatch { .. }));
        });

        // Short body -> size mismatch
        let short_fake = std::rc::Rc::new(TestFake {
            calls: RefCell::new(Vec::new()),
            body: b"short".to_vec(),
        });
        with_fake_runtime_fetch(&short_fake, || {
            let err = download_runtime_fetch(&handle, &bad_path, |_, _| {}).unwrap_err();
            assert!(matches!(err, ArchiveError::SizeMismatch { .. }));
        });

        // Builder fetch of owner origin records nothing and refuses
        let err = ensure_verified_url(
            "https://updates.solstone.app/assets/test-key",
            sha256,
            Some(size),
            &bad_path,
            |_, _| {},
        )
        .unwrap_err();
        assert!(matches!(err, ArchiveError::HostRefused { .. }));
        assert_eq!(fake.calls.borrow().len(), 1);
    }
}

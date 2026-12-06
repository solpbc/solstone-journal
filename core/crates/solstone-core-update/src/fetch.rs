// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::fs;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::time::Duration;

pub const UPDATE_ORIGIN: &str = "https://updates.solstone.app";

pub const PLATFORM_INSTALLER_URL: &str = "https://solstone.app/install.sh";
pub const PLATFORM_HOST: &str = "solstone.app";

pub const NATIVE_BOOTSTRAP_URL: &str = "https://updates.solstone.app/solstone-journal/install.sh";
pub const NATIVE_HOST: &str = "updates.solstone.app";

/// Where update requests go, and the one host they may reach: the update
/// origin. A build with the test-only `update-test-origin` feature takes a
/// loopback origin from `SOLSTONE_UPDATE_TEST_ORIGIN` instead.
pub fn update_origin() -> (String, &'static str) {
    #[cfg(feature = "update-test-origin")]
    if let Some(origin) = std::env::var("SOLSTONE_UPDATE_TEST_ORIGIN")
        .ok()
        .filter(|origin| origin.starts_with("http://127.0.0.1:"))
    {
        return (origin, "127.0.0.1");
    }
    (UPDATE_ORIGIN.to_owned(), NATIVE_HOST)
}

/// The key the catalogue and the advisory are signed with: the compiled
/// platform release key, or with `update-test-origin`, the key in
/// `SOLSTONE_UPDATE_TEST_PLATFORM_PUB`.
pub fn update_platform_key() -> Option<minisign::PublicKey> {
    #[cfg(feature = "update-test-origin")]
    if let Ok(key) = std::env::var("SOLSTONE_UPDATE_TEST_PLATFORM_PUB") {
        return minisign::PublicKey::from_base64(key.trim()).ok();
    }
    solstone_core_installed_payload::platform_pin().ok()
}

pub const MAX_REDIRECT_HOPS: u8 = 5;
pub const MAX_SCRIPT_SIZE: u64 = 1024 * 1024; // 1 MiB

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallerSource {
    Platform,
    Native,
}

impl InstallerSource {
    pub fn url(&self) -> &'static str {
        match self {
            Self::Platform => PLATFORM_INSTALLER_URL,
            Self::Native => NATIVE_BOOTSTRAP_URL,
        }
    }

    pub fn host(&self) -> &'static str {
        match self {
            Self::Platform => PLATFORM_HOST,
            Self::Native => NATIVE_HOST,
        }
    }
}

/// Structured failure from an update origin GET so callers can distinguish
/// genuine transport outage (`Offline`) from HTTP status refusals (`HttpStatus`,
/// such as HTTP 404 when a required authorization artifact is absent) and
/// confinement/size violations (`Invalid`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FetchError {
    /// Transport could not connect, resolve, or finish reading the response.
    Offline(String),
    /// The origin answered with a non-200 HTTP status.
    HttpStatus(u16),
    /// The URL, redirect, or response violated confinement or size limits.
    Invalid(String),
}

impl FetchError {
    fn into_io(self) -> std::io::Error {
        match self {
            Self::Offline(msg) => std::io::Error::new(std::io::ErrorKind::ConnectionRefused, msg),
            Self::HttpStatus(code) => {
                std::io::Error::other(format!("download failed with status {code}"))
            }
            Self::Invalid(msg) => std::io::Error::new(std::io::ErrorKind::InvalidData, msg),
        }
    }
}

pub trait InstallerFetch: Send + Sync {
    fn fetch(&self, source: InstallerSource) -> std::io::Result<PathBuf>;
    fn cleanup(&self, _path: &std::path::Path) {}
    /// Fetch exact bytes for a coordinate-scoped installer copy at `origin_path`
    /// (relative to the update origin, no leading slash), accepting only bytes
    /// matching `(expected_length, expected_sha256)`.
    fn fetch_verified_bytes(
        &self,
        source: InstallerSource,
        _origin_path: &str,
        expected_length: u64,
        expected_sha256: &str,
    ) -> Result<Vec<u8>, CopyFetchError> {
        if expected_length > MAX_SCRIPT_SIZE {
            return Err(CopyFetchError::DigestMismatch);
        }
        let path = self.fetch(source).map_err(|err| {
            if err.kind() == std::io::ErrorKind::ConnectionRefused {
                CopyFetchError::Offline
            } else {
                CopyFetchError::Unavailable
            }
        })?;
        let read_res = fs::read(&path);
        self.cleanup(&path);
        let bytes = read_res.map_err(|_| CopyFetchError::Unavailable)?;
        if bytes.len() as u64 != expected_length
            || crate::auth::hex(&crate::auth::sha256(&bytes)) != expected_sha256
        {
            return Err(CopyFetchError::DigestMismatch);
        }
        Ok(bytes)
    }
}

pub struct RealInstallerFetch;

impl InstallerFetch for RealInstallerFetch {
    fn cleanup(&self, path: &std::path::Path) {
        let _ = fs::remove_file(path);
    }
    fn fetch(&self, source: InstallerSource) -> std::io::Result<PathBuf> {
        download_installer(source.url(), source.host())
    }
    fn fetch_verified_bytes(
        &self,
        _source: InstallerSource,
        origin_path: &str,
        expected_length: u64,
        expected_sha256: &str,
    ) -> Result<Vec<u8>, CopyFetchError> {
        if origin_path.starts_with('/') || origin_path.contains('?') {
            return Err(CopyFetchError::Unavailable);
        }
        let (origin, host) = update_origin();
        download_verified_target_bytes(
            &format!("{origin}/{origin_path}"),
            host,
            expected_length,
            expected_sha256,
        )
    }
}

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

fn parse_absolute_url(url: &str) -> Result<AbsoluteUrl, FetchError> {
    let url = url.split('#').next().unwrap_or_default();
    if url.contains('?') {
        return Err(FetchError::Invalid(
            "query strings are not permitted in update URLs".to_owned(),
        ));
    }
    let (scheme, rest) = url
        .split_once("://")
        .ok_or_else(|| FetchError::Invalid("URL must be absolute".to_owned()))?;

    let scheme = scheme.to_ascii_lowercase();
    #[cfg(feature = "update-test-origin")]
    let scheme_allowed = scheme == "https"
        || (scheme == "http" && rest.starts_with("127.0.0.1:") && update_origin().1 == "127.0.0.1");
    #[cfg(not(feature = "update-test-origin"))]
    let scheme_allowed = scheme == "https";
    if !scheme_allowed {
        return Err(FetchError::Invalid("URL scheme must be https".to_owned()));
    }

    let authority_end = rest.find('/').unwrap_or(rest.len());
    let authority = &rest[..authority_end];
    if authority.contains('@') {
        return Err(FetchError::Invalid(
            "userinfo is not permitted in URL".to_owned(),
        ));
    }

    let host = if let Some((h, _port)) = authority.split_once(':') {
        h.to_ascii_lowercase()
    } else {
        authority.to_ascii_lowercase()
    };

    if host.is_empty() {
        return Err(FetchError::Invalid("URL host cannot be empty".to_owned()));
    }

    let path_and_query = match &rest[authority_end..] {
        "" => "/".to_owned(),
        path => path.to_owned(),
    };

    Ok(AbsoluteUrl {
        scheme,
        authority: authority.to_owned(),
        host,
        path_and_query,
    })
}

fn resolve_redirect(
    current: &AbsoluteUrl,
    location: &str,
    expected_host: &str,
) -> Result<AbsoluteUrl, FetchError> {
    let location = location.split('#').next().unwrap_or_default();
    if location.is_empty() {
        return Err(FetchError::Invalid(
            "redirect Location header is empty".to_owned(),
        ));
    }
    if location.contains('?') {
        return Err(FetchError::Invalid(
            "redirect with query string is refused".to_owned(),
        ));
    }

    let lower = location.to_ascii_lowercase();
    let resolved = if lower.starts_with("https://") {
        parse_absolute_url(location)?
    } else if lower.starts_with("http://") {
        #[cfg(feature = "update-test-origin")]
        {
            if current.scheme == "http" && current.host == "127.0.0.1" {
                parse_absolute_url(location)?
            } else {
                return Err(FetchError::Invalid(
                    "redirect to insecure http is refused".to_owned(),
                ));
            }
        }
        #[cfg(not(feature = "update-test-origin"))]
        {
            return Err(FetchError::Invalid(
                "redirect to insecure http is refused".to_owned(),
            ));
        }
    } else if location.starts_with("//") {
        parse_absolute_url(&format!("{}:{location}", current.scheme))?
    } else if location.starts_with('/') {
        AbsoluteUrl {
            scheme: current.scheme.clone(),
            authority: current.authority.clone(),
            host: current.host.clone(),
            path_and_query: location.to_owned(),
        }
    } else {
        let base_path = current.path_and_query.as_str();
        let dir = match base_path.rfind('/') {
            Some(idx) => &base_path[..=idx],
            None => "/",
        };
        AbsoluteUrl {
            scheme: current.scheme.clone(),
            authority: current.authority.clone(),
            host: current.host.clone(),
            path_and_query: format!("{dir}{location}"),
        }
    };

    if resolved.scheme != current.scheme {
        return Err(FetchError::Invalid(
            "redirect scheme change is refused".to_owned(),
        ));
    }

    if !resolved.host.eq_ignore_ascii_case(expected_host) {
        return Err(FetchError::Invalid(format!(
            "redirect to different host '{}' refused",
            resolved.host
        )));
    }

    if !resolved.authority.eq_ignore_ascii_case(&current.authority) {
        return Err(FetchError::Invalid(format!(
            "redirect to different authority '{}' refused",
            resolved.authority
        )));
    }

    Ok(resolved)
}

/// Follow at most [`MAX_REDIRECT_HOPS`] bare same-origin redirects confined to
/// `expected_host` and the initial authority (host + port), returning the body
/// of the final HTTP 200 response or a typed [`FetchError`].
fn open_confined_checked(initial_url: &str, expected_host: &str) -> Result<ureq::Body, FetchError> {
    let mut current = parse_absolute_url(initial_url)?;
    if !current.host.eq_ignore_ascii_case(expected_host) {
        return Err(FetchError::Invalid(format!(
            "initial host '{}' does not match expected '{}'",
            current.host, expected_host
        )));
    }

    let agent = solstone_core_https::agent_config()
        .timeout_connect(Some(Duration::from_secs(5)))
        .timeout_global(Some(Duration::from_secs(20)))
        .max_redirects(0)
        .http_status_as_error(false)
        .build()
        .new_agent();

    let mut followed_hops = 0_u8;

    let response = loop {
        let resp = agent
            .get(current.as_str())
            .call()
            .map_err(|e| FetchError::Offline(e.to_string()))?;

        let status = resp.status().as_u16();
        if (300..400).contains(&status) {
            if followed_hops >= MAX_REDIRECT_HOPS {
                return Err(FetchError::Invalid(
                    "download redirect hop limit exceeded".to_owned(),
                ));
            }

            let loc = resp
                .headers()
                .get("location")
                .and_then(|v| v.to_str().ok())
                .ok_or_else(|| {
                    FetchError::Invalid("missing Location header on redirect".to_owned())
                })?;

            current = resolve_redirect(&current, loc, expected_host)?;
            followed_hops += 1;
            continue;
        }

        if status != 200 {
            return Err(FetchError::HttpStatus(status));
        }

        break resp;
    };
    Ok(response.into_body())
}

fn open_confined(initial_url: &str, expected_host: &str) -> std::io::Result<ureq::Body> {
    open_confined_checked(initial_url, expected_host).map_err(FetchError::into_io)
}

pub fn download_installer(initial_url: &str, expected_host: &str) -> std::io::Result<PathBuf> {
    let mut body = open_confined(initial_url, expected_host)?.into_reader();
    let mut file = tempfile::Builder::new()
        .prefix("solstone-installer-")
        .suffix(".sh")
        .tempfile()?;
    let mut buf = [0_u8; 32 * 1024];
    let mut total_read = 0_u64;
    loop {
        let n = body.read(&mut buf)?;
        if n == 0 {
            break;
        }
        total_read += n as u64;
        if total_read > MAX_SCRIPT_SIZE {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "installer script exceeds 1 MiB body cap",
            ));
        }
        file.write_all(&buf[..n])?;
    }
    file.as_file().sync_all()?;
    let (_file, path) = file.keep().map_err(std::io::Error::other)?;
    Ok(path)
}

/// Why an installer copy was not fetched.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CopyFetchError {
    /// The origin could not be reached.
    Offline,
    /// The origin answered, but not with the copy.
    Unavailable,
    /// The bytes are not the ones the signed catalogue names.
    DigestMismatch,
}

/// Download the installer copy at `url` into a private temporary file, and
/// keep it only if its SHA-256 is `expected_sha256`.
pub fn download_installer_copy(
    url: &str,
    expected_host: &str,
    expected_sha256: &str,
) -> Result<PathBuf, CopyFetchError> {
    use sha2::{Digest, Sha256};
    let body = open_confined(url, expected_host).map_err(|error| {
        if error.kind() == std::io::ErrorKind::ConnectionRefused {
            CopyFetchError::Offline
        } else {
            CopyFetchError::Unavailable
        }
    })?;
    let mut reader = body.into_reader();
    let mut file = tempfile::Builder::new()
        .prefix("solstone-installer-")
        .suffix(".sh")
        .tempfile()
        .map_err(|_| CopyFetchError::Unavailable)?;
    let mut hasher = Sha256::new();
    let mut buf = [0_u8; 32 * 1024];
    let mut total_read = 0_u64;
    loop {
        let n = reader.read(&mut buf).map_err(|_| CopyFetchError::Offline)?;
        if n == 0 {
            break;
        }
        total_read += n as u64;
        if total_read > MAX_SCRIPT_SIZE {
            return Err(CopyFetchError::DigestMismatch);
        }
        hasher.update(&buf[..n]);
        file.write_all(&buf[..n])
            .map_err(|_| CopyFetchError::Unavailable)?;
    }
    let digest: String = hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    if digest != expected_sha256 {
        return Err(CopyFetchError::DigestMismatch);
    }
    file.as_file()
        .sync_all()
        .map_err(|_| CopyFetchError::Unavailable)?;
    let (_file, path) = file.keep().map_err(|_| CopyFetchError::Unavailable)?;
    Ok(path)
}

/// Download a small document whole, refusing a body over `max_bytes` and
/// preserving the distinction between transport errors and HTTP statuses.
pub fn download_bytes_checked(
    initial_url: &str,
    expected_host: &str,
    max_bytes: u64,
) -> Result<Vec<u8>, FetchError> {
    let mut bytes = Vec::new();
    open_confined_checked(initial_url, expected_host)?
        .into_reader()
        .take(max_bytes.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|e| FetchError::Offline(e.to_string()))?;
    if bytes.len() as u64 > max_bytes {
        return Err(FetchError::Invalid(format!(
            "response exceeds {max_bytes} bytes"
        )));
    }
    Ok(bytes)
}

/// Download a bounded script target and accept it only when both exact byte
/// length and SHA-256 match the authenticated metadata.
pub fn download_verified_target_bytes(
    url: &str,
    expected_host: &str,
    expected_length: u64,
    expected_sha256: &str,
) -> Result<Vec<u8>, CopyFetchError> {
    if expected_length > MAX_SCRIPT_SIZE {
        return Err(CopyFetchError::DigestMismatch);
    }
    let bytes =
        download_bytes_checked(url, expected_host, expected_length).map_err(|err| match err {
            FetchError::Offline(_) => CopyFetchError::Offline,
            FetchError::HttpStatus(_) => CopyFetchError::Unavailable,
            FetchError::Invalid(msg) if msg.contains("exceeds") => CopyFetchError::DigestMismatch,
            FetchError::Invalid(_) => CopyFetchError::Unavailable,
        })?;
    if bytes.len() as u64 != expected_length
        || crate::auth::hex(&crate::auth::sha256(&bytes)) != expected_sha256
    {
        return Err(CopyFetchError::DigestMismatch);
    }
    Ok(bytes)
}

/// Download a small document whole, refusing a body over `max_bytes`.
pub fn download_bytes(
    initial_url: &str,
    expected_host: &str,
    max_bytes: u64,
) -> std::io::Result<Vec<u8>> {
    download_bytes_checked(initial_url, expected_host, max_bytes).map_err(FetchError::into_io)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redirects_refuse_query_strings_port_changes_cross_host_and_http_downgrade() {
        let base = parse_absolute_url("https://updates.example.test/solstone/release/latest")
            .expect("valid https url");
        // Bare same-origin redirects are permitted.
        let ok = resolve_redirect(&base, "/solstone/release/other", "updates.example.test")
            .expect("relative bare redirect allowed");
        assert_eq!(ok.authority, "updates.example.test");
        assert_eq!(ok.path_and_query, "/solstone/release/other");

        let ok_abs = resolve_redirect(
            &base,
            "https://updates.example.test/solstone/release/other",
            "updates.example.test",
        )
        .expect("absolute same-authority redirect allowed");
        assert_eq!(ok_abs.path_and_query, "/solstone/release/other");

        for bad in [
            "/solstone/release/latest?id=1",
            "https://updates.example.test/solstone/release/latest?v=2",
            "https://updates.example.test:8443/solstone/release/latest",
            "https://evil.example.test/solstone/release/latest",
            "http://updates.example.test/solstone/release/latest",
            "//updates.example.test:8443/solstone/release/latest",
            "https://user@updates.example.test/solstone/release/latest",
            "",
        ] {
            assert!(
                resolve_redirect(&base, bad, "updates.example.test").is_err(),
                "expected refusal for redirect {bad:?}"
            );
        }
        assert!(
            parse_absolute_url("https://updates.example.test/solstone/release/latest?token=1")
                .is_err()
        );
    }

    #[cfg(not(feature = "update-test-origin"))]
    #[test]
    fn default_build_ignores_test_origin_and_platform_key_env() {
        let (origin, host) = update_origin();
        assert_eq!(origin, UPDATE_ORIGIN);
        assert_eq!(host, NATIVE_HOST);
        assert!(update_platform_key().is_some());
    }
}

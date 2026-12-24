// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Linux: the operating system's own credential encryption, `systemd-creds
//! --user` (systemd 256 or later). The system's credential broker seals with
//! the TPM and the host secret where it has a TPM, and with the host secret
//! alone where it has none; the sealed header says which, so the tier is read
//! from the result, never assumed from success.

mod dbus;
mod secret_service;

use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crate::guard::{GuardError, KeyGuard, Tier, key_from_slice};

pub(super) const MECHANISM: &str = "systemd-creds";
const TIMEOUT: Duration = Duration::from_secs(20);

/// Seal types whose key includes the TPM (systemd `creds-util.h`).
const TPM_SEALS: &[[u8; 16]] = &[
    hex16("0c7cc07b117645919c4b0bea08bc20fe"),
    hex16("faf7eb9341e3412ca1a436f95a29362f"),
    hex16("93a894094874449090caf2fc93cab553"),
    hex16("ef4ac13679a9480ea7db68897f9f165d"),
    hex16("af4950a849134eb1a73846304ff30c05"),
    hex16("adbc4ca3efb64201ba881b6f2e4095ea"),
    hex16("d4062dfb71ad4c86804b40ef1180f1fc"),
    hex16("5e2d5c7603724eaf843c6fb5f64098f5"),
    hex16("1414258818a240cd900bce862db5c7b9"),
    hex16("2a1f877a4275431ab3f9ed1f5d8f6601"),
    hex16("afbfeaaceb6a4a3795419d135c47f37b"),
    hex16("16e492949f94400286758f94b7c52bc7"),
];

/// Seal types bound to the host secret alone.
const HOST_SEALS: &[[u8; 16]] = &[
    hex16("5a1c6a86df9d4096b1d5a65e0862f19a"),
    hex16("55b9ed1d38594d43a8319d2ebb332ac6"),
];

const fn hex16(text: &str) -> [u8; 16] {
    let bytes = text.as_bytes();
    let mut out = [0u8; 16];
    let mut i = 0;
    let mut j = 0;
    while i < bytes.len() {
        if bytes[i] == b' ' {
            i += 1;
            continue;
        }
        let hi = nibble(bytes[i]);
        let lo = nibble(bytes[i + 1]);
        out[j] = (hi << 4) | lo;
        j += 1;
        i += 2;
    }
    assert!(j == 16);
    out
}

const fn nibble(c: u8) -> u8 {
    match c {
        b'0'..=b'9' => c - b'0',
        b'a'..=b'f' => c - b'a' + 10,
        _ => panic!("bad hex"),
    }
}

/// `systemd-creds` when it works; the Secret Service keyring only otherwise,
/// so a host with both never writes probe items into the owner's keyring.
pub(super) fn candidates() -> Vec<Box<dyn KeyGuard>> {
    match SystemdCreds::detect() {
        Some(guard) => vec![Box::new(guard)],
        None => vec![Box::new(secret_service::SecretService)],
    }
}

pub(super) fn by_name(name: &str) -> Option<Box<dyn KeyGuard>> {
    match name {
        MECHANISM => {
            let binary = find_binary().unwrap_or_else(|| PathBuf::from("systemd-creds"));
            Some(Box::new(SystemdCreds {
                binary,
                tier: Tier::OsStore,
            }))
        }
        secret_service::MECHANISM => Some(Box::new(secret_service::SecretService)),
        _ => None,
    }
}

pub(super) struct SystemdCreds {
    binary: PathBuf,
    tier: Tier,
}

impl SystemdCreds {
    fn detect() -> Option<Self> {
        let binary = find_binary()?;
        let probe = Self {
            binary,
            tier: Tier::OsStore,
        };
        let mut sample = [0u8; 32];
        getrandom::fill(&mut sample).ok()?;
        let blob = probe.encrypt("solstone-sign-in-probe", &sample).ok()?;
        let tier = classify(&blob)?;
        Some(Self { tier, ..probe })
    }

    fn encrypt(&self, label: &str, key: &[u8]) -> Result<Vec<u8>, GuardError> {
        run(
            &self.binary,
            &["--user", "encrypt", &format!("--name={label}"), "-", "-"],
            key,
        )
    }
}

impl KeyGuard for SystemdCreds {
    fn mechanism(&self) -> &'static str {
        MECHANISM
    }

    fn tier(&self) -> Tier {
        self.tier
    }

    fn wrap(&self, label: &str, key: &[u8; 32]) -> Result<Vec<u8>, GuardError> {
        let blob = self.encrypt(label, key)?;
        match classify(&blob) {
            Some(tier) if tier == self.tier => Ok(blob),
            Some(tier) => Err(GuardError::Unavailable(format!(
                "credential sealed as {tier}, expected {}",
                self.tier
            ))),
            None => Err(GuardError::Unavailable(
                "unrecognized credential seal".into(),
            )),
        }
    }

    fn unwrap(&self, label: &str, blob: &[u8]) -> Result<[u8; 32], GuardError> {
        let key = run(
            &self.binary,
            &["--user", "decrypt", &format!("--name={label}"), "-", "-"],
            blob,
        )?;
        key_from_slice(&key)
    }

    fn sealed_tier(&self, blob: &[u8]) -> Tier {
        classify(blob).unwrap_or(Tier::OsStore)
    }
}

/// Which tier a sealed credential's header names, if any we know.
fn classify(blob: &[u8]) -> Option<Tier> {
    let text = std::str::from_utf8(blob).ok()?;
    let head: String = text
        .chars()
        .filter(|c| !c.is_whitespace())
        .take(24)
        .collect();
    let decoded = base64_decode(&head)?;
    let id: [u8; 16] = decoded.get(..16)?.try_into().ok()?;
    if TPM_SEALS.contains(&id) {
        Some(Tier::Hardware)
    } else if HOST_SEALS.contains(&id) {
        Some(Tier::OsStore)
    } else {
        None
    }
}

fn base64_decode(text: &str) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let mut acc = 0u32;
    let mut bits = 0;
    for c in text.bytes() {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            b'=' => break,
            _ => return None,
        };
        acc = (acc << 6) | u32::from(v);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(u8::try_from((acc >> bits) & 0xff).ok()?);
        }
    }
    Some(out)
}

fn find_binary() -> Option<PathBuf> {
    let mut dirs: Vec<PathBuf> = std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).collect())
        .unwrap_or_default();
    dirs.extend(["/usr/bin", "/bin", "/usr/local/bin"].map(PathBuf::from));
    dirs.into_iter()
        .map(|dir| dir.join("systemd-creds"))
        .find(|path| path.is_file())
}

fn run(binary: &PathBuf, args: &[&str], input: &[u8]) -> Result<Vec<u8>, GuardError> {
    let mut child = Command::new(binary)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .env("SYSTEMD_LOG_LEVEL", "err")
        .spawn()
        .map_err(|err| GuardError::Unavailable(format!("systemd-creds: {err}")))?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(input)
            .map_err(|err| GuardError::Unavailable(format!("systemd-creds stdin: {err}")))?;
    }
    let deadline = Instant::now() + TIMEOUT;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(10)),
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(GuardError::Unavailable("systemd-creds timed out".into()));
            }
            Err(err) => return Err(GuardError::Unavailable(err.to_string())),
        }
    };
    let mut stdout = Vec::new();
    let mut stderr = String::new();
    if let Some(mut out) = child.stdout.take() {
        let _ = out.read_to_end(&mut stdout);
    }
    if let Some(mut err) = child.stderr.take() {
        let _ = err.read_to_string(&mut stderr);
    }
    if status.success() {
        return Ok(stdout);
    }
    let detail = stderr.trim().to_owned();
    if is_unavailable(&detail) {
        Err(GuardError::Unavailable(detail))
    } else {
        Err(GuardError::Refused(detail))
    }
}

/// The broker or user manager could not be reached: the credential may still
/// open later.
fn is_unavailable(detail: &str) -> bool {
    let lower = detail.to_ascii_lowercase();
    [
        "failed to connect",
        "connection refused",
        "no such file or directory",
        "transport endpoint",
        "timed out",
        "not available in",
        "resource temporarily unavailable",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classify_reads_the_seal_type_from_the_header() {
        // Headers captured from `systemd-creds --user encrypt` on a TPM host
        // (systemd 262) and a host with no TPM (systemd 261).
        assert_eq!(
            classify(b"Kh+HekJ1Qxqz+e0fXY9mASAAAAABAAAA"),
            Some(Tier::Hardware)
        );
        assert_eq!(
            classify(b"VbntHThZTUOoMZ0uuzMqxiAAAAABAAAA"),
            Some(Tier::OsStore)
        );
        assert_eq!(classify(b"not a credential"), None);
    }

    #[test]
    fn a_reopened_seal_reports_the_tier_in_its_header() {
        let reopened = by_name(MECHANISM).expect("a guard for a saved seal");
        for (seal, tier) in [
            (&b"Kh+HekJ1Qxqz+e0fXY9mASAAAAABAAAA"[..], Tier::Hardware),
            (b"VbntHThZTUOoMZ0uuzMqxiAAAAABAAAA", Tier::OsStore),
            (b"AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA", Tier::OsStore),
            (b"not a credential", Tier::OsStore),
        ] {
            assert_eq!(reopened.sealed_tier(seal), tier);
        }
    }
}

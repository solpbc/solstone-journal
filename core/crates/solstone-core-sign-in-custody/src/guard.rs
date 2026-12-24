// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Host mechanisms that wrap the journal's sign-in data key.

use std::fmt;

/// Where a sign-in is kept on this host, strongest first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Tier {
    /// Under a key bound to this computer's hardware.
    Hardware,
    /// In the operating system's own protected store, opened without asking.
    OsStore,
    /// Nothing usable: a mail sign-in is held in the running journal's memory.
    MemoryOnly,
}

impl Tier {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Hardware => "hardware",
            Self::OsStore => "os_store",
            Self::MemoryOnly => "memory_only",
        }
    }

    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "hardware" => Some(Self::Hardware),
            "os_store" => Some(Self::OsStore),
            "memory_only" => Some(Self::MemoryOnly),
            _ => None,
        }
    }
}

impl fmt::Display for Tier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Why a wrapped key did not open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GuardError {
    /// The mechanism is not reachable right now (store locked, broker down).
    /// The wrapped key may open later; nothing is discarded.
    Unavailable(String),
    /// The default keyring positively reported a lock.
    Locked,
    /// The mechanism answered and refused this blob: another computer,
    /// another account, a cleared TPM. It will not open here again.
    Refused(String),
}

impl fmt::Display for GuardError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Locked => f.write_str("the default keyring is locked"),
            Self::Unavailable(detail) => write!(f, "key store unavailable: {detail}"),
            Self::Refused(detail) => write!(f, "key store refused the saved key: {detail}"),
        }
    }
}

impl std::error::Error for GuardError {}

/// One way of wrapping a 32-byte data key on this host. Every call must
/// complete without asking the owner anything.
pub trait KeyGuard: Send + Sync {
    /// Stable mechanism name, recorded beside the wrapped key.
    fn mechanism(&self) -> &'static str;
    /// The tier this mechanism gives on this host.
    fn tier(&self) -> Tier;
    /// Wrap `key`, bound to `label` (stable per journal key).
    fn wrap(&self, label: &str, key: &[u8; 32]) -> Result<Vec<u8>, GuardError>;
    /// Open a blob made by [`KeyGuard::wrap`] with the same `label`.
    fn unwrap(&self, label: &str, blob: &[u8]) -> Result<[u8; 32], GuardError>;
    /// The tier a blob that has opened here was sealed at. A mechanism with
    /// more than one tier reads it from the blob.
    fn sealed_tier(&self, _blob: &[u8]) -> Tier {
        self.tier()
    }
    /// Remove any host-side state for `label` (a TPM key, a keyring item).
    fn forget(&self, _label: &str) {}
    /// Whether the probe keeps one fixed key on the host and reuses it
    /// (where making one is slow, as a TPM key is). Otherwise each probe uses
    /// its own label and removes what it made.
    fn keeps_probe_key(&self) -> bool {
        false
    }
}

pub(crate) fn key_from_slice(bytes: &[u8]) -> Result<[u8; 32], GuardError> {
    bytes
        .try_into()
        .map_err(|_| GuardError::Refused(format!("unwrapped key is {} bytes", bytes.len())))
}

/// The mechanisms this host offers, strongest first. Each was proven by a
/// silent wrap and unwrap of a throwaway key.
pub(crate) fn probe_host() -> Vec<Box<dyn KeyGuard>> {
    probe_host_with_lock().0
}

pub(crate) fn probe_host_with_lock() -> (Vec<Box<dyn KeyGuard>>, bool) {
    let mut locked = false;
    let mut found: Vec<Box<dyn KeyGuard>> = Vec::new();
    for guard in crate::platform::candidates() {
        if probe(guard.as_ref(), &mut locked) {
            found.push(guard);
        }
    }
    found.sort_by_key(|guard| guard.tier());
    (found, locked)
}

fn probe(guard: &dyn KeyGuard, locked: &mut bool) -> bool {
    let mut key = [0u8; 32];
    let mut id = [0u8; 8];
    if getrandom::fill(&mut key).is_err() || getrandom::fill(&mut id).is_err() {
        return false;
    }
    // A kept probe key is shared and reused; otherwise each probe has its own
    // label, so processes probing at once never meet in a shared store.
    let label = if guard.keeps_probe_key() {
        "probe".to_owned()
    } else {
        format!("solstone-sign-in-probe-{}", crate::seal::hex_encode(&id))
    };
    let result = guard
        .wrap(&label, &key)
        .and_then(|blob| guard.unwrap(&label, &blob));
    if !guard.keeps_probe_key() {
        guard.forget(&label);
    }
    match result {
        Ok(opened) if opened == key => true,
        Ok(_) => {
            log::warn!(
                "sign-in key store {} returned a different key",
                guard.mechanism()
            );
            false
        }
        Err(GuardError::Locked) => {
            *locked = true;
            false
        }
        Err(err) => {
            log::info!("sign-in key store {} not usable: {err}", guard.mechanism());
            false
        }
    }
}

/// Test builds only: "wraps" by storing the key as is. Never in a release.
#[cfg(feature = "test-software-guard")]
pub(crate) struct SoftwareTestGuard;

#[cfg(feature = "test-software-guard")]
impl KeyGuard for SoftwareTestGuard {
    fn mechanism(&self) -> &'static str {
        "test-software"
    }
    fn tier(&self) -> Tier {
        Tier::Hardware
    }
    fn wrap(&self, _label: &str, key: &[u8; 32]) -> Result<Vec<u8>, GuardError> {
        Ok(key.to_vec())
    }
    fn unwrap(&self, _label: &str, blob: &[u8]) -> Result<[u8; 32], GuardError> {
        key_from_slice(blob)
    }
}

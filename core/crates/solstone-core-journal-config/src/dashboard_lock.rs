// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The private dashboard PIN policy. Only absence means the dashboard is open.
use std::path::Path;

use base64::{Engine, engine::general_purpose::STANDARD_NO_PAD};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

pub const SECTION: &str = "dashboard_lock";
pub const OFF: &str = "off";
pub const DEFAULT_TIMEOUT_SECONDS: u64 = 300;

#[derive(Clone, Eq, PartialEq, Deserialize, Serialize)]
pub struct Policy {
    pub revision: String,
    pub timeout_seconds: u64,
    pub verifier: String,
}

pub fn valid_timeout(seconds: u64) -> bool {
    matches!(seconds, 0 | 60 | 300 | 900)
}

/// Version one stores only this Argon2id profile. Do not let corrupt settings
/// choose arbitrary CPU/memory costs at verification time.
fn valid_verifier(value: &str) -> bool {
    let Some(parts) = value.strip_prefix("$argon2id$v=19$m=19456,t=2,p=1$") else {
        return false;
    };
    let Some((salt, hash)) = parts.split_once('$') else {
        return false;
    };
    // A 16-byte salt and 32-byte output, in the PHC unpadded base64 alphabet.
    salt.len() == 22
        && hash.len() == 43
        && STANDARD_NO_PAD.decode(salt).is_ok()
        && STANDARD_NO_PAD.decode(hash).is_ok()
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReadError {
    Unavailable,
    Invalid,
}

pub fn from_config(config: &Map<String, Value>) -> Result<Option<Policy>, ReadError> {
    let Some(raw) = config.get(SECTION) else {
        return Ok(None);
    };
    let policy: Policy = Policy::deserialize(raw).map_err(|_| ReadError::Invalid)?;
    if policy.revision.len() != 32
        || !policy.revision.bytes().all(|b| b.is_ascii_hexdigit())
        || !valid_timeout(policy.timeout_seconds)
        || !valid_verifier(&policy.verifier)
    {
        return Err(ReadError::Invalid);
    }
    Ok(Some(policy))
}

#[cfg(any(unix, windows))]
pub fn read_bound(
    root: &solstone_core_journal_io::journal_root::JournalRoot,
) -> Result<Option<Policy>, ReadError> {
    let config = crate::read_journal_config_bound(root).map_err(|_| ReadError::Unavailable)?;
    from_config(&config.config.unwrap_or_default())
}

pub fn read(journal: &Path) -> Result<Option<Policy>, ReadError> {
    #[cfg(any(unix, windows))]
    {
        let root = solstone_core_journal_io::journal_root::JournalRoot::open(journal)
            .map_err(|_| ReadError::Unavailable)?;
        read_bound(&root)
    }
    #[cfg(not(any(unix, windows)))]
    {
        let config = crate::read_journal_config(journal).map_err(|_| ReadError::Unavailable)?;
        from_config(&config.config.unwrap_or_default())
    }
}

pub fn revision(policy: Option<&Policy>) -> &str {
    policy.map_or(OFF, |p| p.revision.as_str())
}

pub fn enabled(journal: &Path) -> Result<bool, String> {
    read(journal)
        .map(|p| p.is_some())
        .map_err(|e| format!("{e:?}"))
}

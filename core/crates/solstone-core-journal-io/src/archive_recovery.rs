// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The backup session a restore record may name. Records written by any release
//! must still read, so this stays strict data: decoding it acquires, recovers,
//! settles and retires nothing.

use crate::archive_origin::ArchiveOriginEvidence;
use crate::media::MediaIdentity;
use serde::{Deserialize, Serialize};
use std::{fmt, io};

const LOCK_NAME: &str = "backup-activity.lock";
const RESERVATION_PREFIX: &str = ".tmp-offload-";

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct RecoveryLockObservation {
    device: u64,
    inode: u64,
    size: u64,
    modified_seconds: i64,
    modified_nanoseconds: i64,
    changed_seconds: i64,
    changed_nanoseconds: i64,
    mode: u32,
    links: u64,
}

#[derive(Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct BindingWire {
    format_version: u8,
    #[serde(deserialize_with = "crate::archive_origin::deserialize_evidence")]
    origin: ArchiveOriginEvidence,
    reservation_name: String,
    reservation_identity: MediaIdentity,
    activity_lock_name: String,
    activity_lock: RecoveryLockObservation,
    repository_id: String,
}

/// Immutable observations only. Native record decoding does not mint an owner.
#[derive(Clone, Eq, PartialEq, Serialize)]
#[serde(transparent)]
pub struct ArchiveRecoveryBinding(BindingWire);

impl fmt::Debug for ArchiveRecoveryBinding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ArchiveRecoveryBinding { observations: redacted }")
    }
}

impl<'de> Deserialize<'de> for ArchiveRecoveryBinding {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let wire = BindingWire::deserialize(deserializer)?;
        validate(&wire).map_err(serde::de::Error::custom)?;
        Ok(Self(wire))
    }
}

fn lower_hex(value: &str, length: usize) -> bool {
    value.len() == length
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
fn invalid() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "invalid original recovery observations",
    )
}
fn validate(wire: &BindingWire) -> io::Result<()> {
    let device = wire.origin.root_device();
    let lock = &wire.activity_lock;
    if wire.format_version != 1
        || device == 0
        || !matches!(wire.reservation_identity, MediaIdentity::Unix { device: d, inode } if d == device && inode != 0)
        || !wire
            .reservation_name
            .strip_prefix(RESERVATION_PREFIX)
            .is_some_and(|s| lower_hex(s, 32))
        || wire.activity_lock_name != LOCK_NAME
        || lock.device != device
        || lock.inode == 0
        || lock.links != 1
        || lock.mode & 0o170000 != 0o100000
        || !matches!(lock.mode & 0o7777, 0o600 | 0o644)
        || !(0..1_000_000_000).contains(&lock.modified_nanoseconds)
        || !(0..1_000_000_000).contains(&lock.changed_nanoseconds)
        || !lower_hex(&wire.repository_id, 64)
    {
        return Err(invalid());
    }
    Ok(())
}

impl ArchiveRecoveryBinding {
    pub fn repository_id(&self) -> &str {
        &self.0.repository_id
    }
    pub fn reservation_name(&self) -> &str {
        &self.0.reservation_name
    }
}

#[cfg(test)]
mod tests;

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Where a backup session ran, as a restore record may name it. This is data
//! only: nothing observes a machine to make one, and it grants no authority.

use crate::journal_root::is_canonical_identity_observation;
use serde::{Deserialize, Serialize};
use std::fmt;

const MAX_CHAIN: usize = 64;
const MAX_NATIVE_PATH: usize = 4096;

#[derive(Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Device {
    major: u64,
    minor: u64,
}

// Evidence v1 stores the Linux dev_t observation, even when decoded on another OS.
fn linux_device(raw: u64) -> Device {
    Device {
        major: ((raw >> 8) & 0xfff) | ((raw >> 32) & 0xffff_f000),
        minor: (raw & 0xff) | ((raw >> 12) & 0xffff_ff00),
    }
}

#[derive(Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ChainEntry {
    name: Vec<u8>,
    identity: String,
}

#[derive(Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct EvidenceWire {
    format_version: u8,
    boot_id: String,
    machine_app_id_sha256: String,
    root_identity: String,
    canonical_chain: Vec<ChainEntry>,
    filesystem: String,
    storage_topology: String,
    filesystem_device: Device,
    namespace_device: Device,
    partition: Option<u32>,
}

/// Strict immutable data. Decoding it observes nothing.
#[derive(Clone, Eq, PartialEq, Serialize)]
#[serde(transparent)]
pub(crate) struct ArchiveOriginEvidence(EvidenceWire);

impl ArchiveOriginEvidence {
    pub(crate) fn root_device(&self) -> u64 {
        unix_observation(&self.0.root_identity).expect("validated origin identity")
    }
}

impl<'de> Deserialize<'de> for ArchiveOriginEvidence {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let wire = EvidenceWire::deserialize(deserializer)?;
        validate_evidence(&wire).map_err(serde::de::Error::custom)?;
        Ok(Self(wire))
    }
}

struct InvalidEvidence;
impl fmt::Display for InvalidEvidence {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("invalid archive origin evidence")
    }
}

fn lower_hex(bytes: &[u8]) -> bool {
    bytes
        .iter()
        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(b))
}

fn is_boot_id(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 36
        && bytes.iter().enumerate().all(|(i, b)| {
            if [8, 13, 18, 23].contains(&i) {
                *b == b'-'
            } else {
                lower_hex(&[*b])
            }
        })
        && bytes.iter().any(|b| !matches!(b, b'-' | b'0'))
}

fn unix_observation(value: &str) -> Option<u64> {
    if !value.starts_with("native-root-v1:unix:") || !is_canonical_identity_observation(value) {
        return None;
    }
    u64::from_str_radix(
        value
            .strip_prefix("native-root-v1:unix:")?
            .split(':')
            .next()?,
        16,
    )
    .ok()
}

fn validate_evidence(wire: &EvidenceWire) -> Result<(), InvalidEvidence> {
    let invalid = || InvalidEvidence;
    let chain = &wire.canonical_chain;
    let root_device = unix_observation(&wire.root_identity).ok_or_else(invalid)?;
    if wire.format_version != 1
        || !is_boot_id(&wire.boot_id)
        || wire.machine_app_id_sha256.len() != 64
        || !lower_hex(wire.machine_app_id_sha256.as_bytes())
        || wire.filesystem != "ext4"
        || wire.storage_topology != "direct-pcie-nvme"
        || wire.filesystem_device != linux_device(root_device)
        || wire.namespace_device.major > u32::MAX.into()
        || wire.namespace_device.minor > u32::MAX.into()
        || wire.partition == Some(0)
        || chain.is_empty()
        || chain.len() > MAX_CHAIN
        || chain
            .last()
            .is_none_or(|v| v.identity != wire.root_identity)
        || !chain[0].name.is_empty()
    {
        return Err(invalid());
    }
    let mut path_bytes = 1usize;
    for (index, entry) in chain.iter().enumerate() {
        if unix_observation(&entry.identity).is_none()
            || (index != 0
                && (entry.name.is_empty()
                    || entry.name.len() > 255
                    || entry.name == b"."
                    || entry.name == b".."
                    || entry.name.contains(&b'/')
                    || entry.name.contains(&0)))
        {
            return Err(invalid());
        }
        path_bytes = path_bytes
            .checked_add(entry.name.len() + 1)
            .ok_or_else(invalid)?;
    }
    if path_bytes > MAX_NATIVE_PATH {
        return Err(invalid());
    }
    if wire.partition.is_none() && wire.filesystem_device != wire.namespace_device {
        return Err(invalid());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn evidence() -> ArchiveOriginEvidence {
        let root = "native-root-v1:unix:0000000000010306:0000000000000002".to_owned();
        ArchiveOriginEvidence(EvidenceWire {
            format_version: 1,
            boot_id: "11111111-1111-1111-1111-111111111111".into(),
            machine_app_id_sha256: "a".repeat(64),
            root_identity: root.clone(),
            canonical_chain: vec![
                ChainEntry {
                    name: Vec::new(),
                    identity: "native-root-v1:unix:0000000000010306:0000000000000001".into(),
                },
                ChainEntry {
                    name: b"journal".to_vec(),
                    identity: root,
                },
            ],
            filesystem: "ext4".into(),
            storage_topology: "direct-pcie-nvme".into(),
            filesystem_device: Device {
                major: 259,
                minor: 6,
            },
            namespace_device: Device {
                major: 259,
                minor: 0,
            },
            partition: Some(1),
        })
    }

    fn decode(bytes: &[u8]) -> serde_json::Result<ArchiveOriginEvidence> {
        serde_json::from_slice(bytes)
    }

    #[test]
    fn strict_origin_data_rejects_invalid_inputs() {
        let original = evidence();
        let bytes = serde_json::to_vec(&original).unwrap();
        assert!(decode(&bytes).unwrap() == original);
        for mutate in 0..9 {
            let mut value = serde_json::to_value(&original).unwrap();
            match mutate {
                0 => value["extra"] = true.into(),
                1 => value["format_version"] = 2.into(),
                2 => value["canonical_chain"][1]["name"] = serde_json::json!([46, 46]),
                3 => value["filesystem_device"]["minor"] = 7.into(),
                4 => value["boot_id"] = "00000000-0000-0000-0000-000000000000".into(),
                5 => value["boot_id"] = "11111111-1111-1111-1111-11111111111\n".into(),
                6 => value["machine_app_id_sha256"] = "A".repeat(64).into(),
                7 => value["filesystem"] = "other".into(),
                _ => value["storage_topology"] = "other".into(),
            }
            assert!(
                decode(&serde_json::to_vec(&value).unwrap()).is_err(),
                "{mutate}"
            );
        }
        let duplicate = String::from_utf8(bytes).unwrap().replacen(
            "\"format_version\":1",
            "\"format_version\":1,\"format_version\":1",
            1,
        );
        assert!(decode(duplicate.as_bytes()).is_err());
    }
}

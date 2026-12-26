// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Pin inputs owned by the repository rather than a shipped runtime package.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use thiserror::Error;

include!(concat!(env!("OUT_DIR"), "/pin_snapshots.rs"));

const AUTHORITY_PATH: &str = "core/fixtures/nvattest_authority_v1.json";
const TRANSPARENCY_LOG_PATH: &str = "transparency-head-log.jsonl";
const V2_RELEASE_REGISTRY_PATH: &str = "core/crates/solstone-core-origin/v2-release-registry.json";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OriginPin {
    pub origin_key: String,
    pub sha256: String,
    pub unit: String,
    pub version: Option<String>,
    pub size_bytes: Option<u64>,
    pub upstream_url: Option<String>,
}

#[derive(Debug, Error)]
pub enum PinsError {
    #[error("cannot resolve repository root from {manifest_dir}")]
    RepositoryRootUnavailable { manifest_dir: PathBuf },
    #[error("cannot read nvattest authority {path}: {source}")]
    AuthorityRead {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("cannot parse nvattest authority {path}: {source}")]
    AuthorityParse {
        path: PathBuf,
        source: serde_json::Error,
    },
    #[error("cannot read transparency log {path}: {source}")]
    TransparencyLogRead {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("cannot parse transparency log {path} at line {line}: {source}")]
    TransparencyLogParse {
        path: PathBuf,
        line: usize,
        source: serde_json::Error,
    },
    #[error("transparency log {path} has no release rows")]
    TransparencyLogEmpty { path: PathBuf },
    #[error("no compiled pin snapshots are present")]
    SnapshotsEmpty,
    #[error("cannot parse pin snapshot for release {release_version}: {source}")]
    SnapshotParse {
        release_version: String,
        source: serde_json::Error,
    },
    #[error("pin snapshots repeat release {release_version}")]
    SnapshotDuplicateRelease { release_version: String },
    #[error("pin snapshot {release_version} has unsupported schema_version {schema_version}")]
    SnapshotSchemaVersion {
        release_version: String,
        schema_version: u8,
    },
    #[error(
        "pin snapshot filename version {filename_version} disagrees with document version {document_version}"
    )]
    SnapshotVersionMismatch {
        filename_version: String,
        document_version: String,
    },
    #[error("pin snapshot {release_version} is invalid: {detail}")]
    SnapshotInvalid {
        release_version: String,
        detail: String,
    },
    #[error("pin snapshot {release_version} repeats origin key {origin_key}")]
    SnapshotDuplicateOriginKey {
        release_version: String,
        origin_key: String,
    },
    #[error("nvattest authority has invalid target {target}: {detail}")]
    AuthorityTargetInvalid { target: String, detail: String },
    #[error("nvattest authority {path} has no targets")]
    AuthorityTargetsEmpty { path: PathBuf },
    #[error("head pin set repeats origin key {origin_key}")]
    HeadDuplicateOriginKey { origin_key: String },
    #[error(transparent)]
    V2Registry(#[from] crate::v2_registry::V2RegistryError),
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Snapshot {
    schema_version: u8,
    release_version: String,
    non_origin_upstream_hosts: Vec<String>,
    origin_pins: Vec<SnapshotPin>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct SnapshotPin {
    origin_key: String,
    sha256: String,
    unit: String,
}

#[derive(Debug, Deserialize)]
struct TransparencyRow {
    version: String,
}

fn valid_sha256(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn non_empty_trimmed(value: &str) -> bool {
    !value.is_empty() && value.trim() == value
}

pub fn repository_root() -> Result<PathBuf, PinsError> {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest_dir
        .ancestors()
        .nth(3)
        .filter(|root| root.join("core").is_dir() && root.join("solstone").is_dir())
        .map(Path::to_path_buf)
        .ok_or(PinsError::RepositoryRootUnavailable { manifest_dir })
}

pub fn transparency_log_path() -> Result<PathBuf, PinsError> {
    Ok(repository_root()?.join(TRANSPARENCY_LOG_PATH))
}

pub fn v2_release_registry_path() -> Result<PathBuf, PinsError> {
    Ok(repository_root()?.join(V2_RELEASE_REGISTRY_PATH))
}

pub fn authority_path() -> Result<PathBuf, PinsError> {
    Ok(repository_root()?.join(AUTHORITY_PATH))
}

pub fn supported_release_versions() -> Result<BTreeSet<String>, PinsError> {
    let v1_path = transparency_log_path()?;
    let v2_path = v2_release_registry_path()?;
    supported_release_versions_from_paths(&v1_path, &v2_path)
}

fn supported_release_versions_from_paths(
    v1_path: &Path,
    v2_path: &Path,
) -> Result<BTreeSet<String>, PinsError> {
    let mut versions = supported_release_versions_from_path(v1_path)?;
    versions.extend(crate::v2_registry::versions(v2_path)?);
    Ok(versions)
}

fn supported_release_versions_from_path(path: &Path) -> Result<BTreeSet<String>, PinsError> {
    let text = fs::read_to_string(path).map_err(|source| PinsError::TransparencyLogRead {
        path: path.to_path_buf(),
        source,
    })?;
    let versions = text
        .lines()
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty())
        .map(|(index, line)| {
            serde_json::from_str::<TransparencyRow>(line)
                .map(|row| row.version)
                .map_err(|source| PinsError::TransparencyLogParse {
                    path: path.to_path_buf(),
                    line: index + 1,
                    source,
                })
        })
        .collect::<Result<BTreeSet<_>, _>>()?;
    if versions.is_empty() {
        return Err(PinsError::TransparencyLogEmpty {
            path: path.to_path_buf(),
        });
    }
    Ok(versions)
}

#[cfg(test)]
pub(super) fn supported_release_versions_from_test_path(
    path: &Path,
) -> Result<BTreeSet<String>, PinsError> {
    supported_release_versions_from_path(path)
}

#[cfg(test)]
pub(super) fn supported_release_versions_from_test_paths(
    v1_path: &Path,
    v2_path: &Path,
) -> Result<BTreeSet<String>, PinsError> {
    supported_release_versions_from_paths(v1_path, v2_path)
}

pub fn snapshot_versions() -> Result<BTreeSet<String>, PinsError> {
    snapshots().map(|items| items.into_keys().collect())
}

pub fn historical_origin_pins() -> Result<BTreeMap<String, Vec<OriginPin>>, PinsError> {
    snapshots()
}

pub fn head_origin_pins() -> Result<Vec<OriginPin>, PinsError> {
    let mut pins = catalog_origin_pins();
    pins.extend(authority_origin_pins()?);
    let mut keys = BTreeSet::new();
    for pin in &pins {
        if !keys.insert(pin.origin_key.clone()) {
            return Err(PinsError::HeadDuplicateOriginKey {
                origin_key: pin.origin_key.clone(),
            });
        }
    }
    Ok(pins)
}

pub fn catalog_origin_pins() -> Vec<OriginPin> {
    solstone_core_assets::catalog()
        .iter()
        .map(|artifact| OriginPin {
            origin_key: artifact.origin_key.to_owned(),
            sha256: artifact.sha256.to_owned(),
            unit: artifact.unit.to_owned(),
            version: Some(artifact.version.to_owned()),
            size_bytes: Some(artifact.size_bytes),
            upstream_url: Some(artifact.upstream_url.to_owned()),
        })
        .collect()
}

fn snapshots() -> Result<BTreeMap<String, Vec<OriginPin>>, PinsError> {
    parse_snapshots(SNAPSHOTS)
}

pub(crate) fn parse_snapshots(
    entries: &[(&str, &str)],
) -> Result<BTreeMap<String, Vec<OriginPin>>, PinsError> {
    if entries.is_empty() {
        return Err(PinsError::SnapshotsEmpty);
    }
    let mut releases = BTreeMap::new();
    for (filename_version, text) in entries {
        let snapshot =
            serde_json::from_str::<Snapshot>(text).map_err(|source| PinsError::SnapshotParse {
                release_version: (*filename_version).to_owned(),
                source,
            })?;
        if snapshot.schema_version != 1 {
            return Err(PinsError::SnapshotSchemaVersion {
                release_version: (*filename_version).to_owned(),
                schema_version: snapshot.schema_version,
            });
        }
        if snapshot.release_version != *filename_version {
            return Err(PinsError::SnapshotVersionMismatch {
                filename_version: (*filename_version).to_owned(),
                document_version: snapshot.release_version,
            });
        }
        if snapshot.non_origin_upstream_hosts.is_empty()
            || snapshot
                .non_origin_upstream_hosts
                .iter()
                .any(|host| !non_empty_trimmed(host))
        {
            return Err(PinsError::SnapshotInvalid {
                release_version: (*filename_version).to_owned(),
                detail: "non_origin_upstream_hosts must contain non-empty trimmed hostnames"
                    .to_owned(),
            });
        }
        if snapshot.origin_pins.is_empty() {
            return Err(PinsError::SnapshotInvalid {
                release_version: (*filename_version).to_owned(),
                detail: "origin_pins must not be empty".to_owned(),
            });
        }
        let mut keys = BTreeSet::new();
        let pins = snapshot
            .origin_pins
            .into_iter()
            .map(|pin| {
                if !non_empty_trimmed(&pin.origin_key) {
                    return Err(PinsError::SnapshotInvalid {
                        release_version: (*filename_version).to_owned(),
                        detail: "origin_key must be non-empty and trimmed".to_owned(),
                    });
                }
                if !non_empty_trimmed(&pin.unit) {
                    return Err(PinsError::SnapshotInvalid {
                        release_version: (*filename_version).to_owned(),
                        detail: format!("pin {} has invalid unit", pin.origin_key),
                    });
                }
                if !valid_sha256(&pin.sha256) {
                    return Err(PinsError::SnapshotInvalid {
                        release_version: (*filename_version).to_owned(),
                        detail: format!("pin {} sha256 must be lowercase SHA-256", pin.origin_key),
                    });
                }
                if !keys.insert(pin.origin_key.clone()) {
                    return Err(PinsError::SnapshotDuplicateOriginKey {
                        release_version: (*filename_version).to_owned(),
                        origin_key: pin.origin_key,
                    });
                }
                Ok(OriginPin {
                    origin_key: pin.origin_key,
                    sha256: pin.sha256,
                    unit: pin.unit,
                    version: Some((*filename_version).to_owned()),
                    size_bytes: None,
                    upstream_url: None,
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        if releases
            .insert((*filename_version).to_owned(), pins)
            .is_some()
        {
            return Err(PinsError::SnapshotDuplicateRelease {
                release_version: (*filename_version).to_owned(),
            });
        }
    }
    Ok(releases)
}

pub fn authority_origin_pins() -> Result<Vec<OriginPin>, PinsError> {
    let path = authority_path()?;
    authority_origin_pins_from_path(&path)
}

fn authority_origin_pins_from_path(path: &Path) -> Result<Vec<OriginPin>, PinsError> {
    let text = fs::read_to_string(path).map_err(|source| PinsError::AuthorityRead {
        path: path.to_path_buf(),
        source,
    })?;
    let authority = solstone_core_nvattest_authority::parse(&text).map_err(|source| {
        PinsError::AuthorityTargetInvalid {
            target: path.display().to_string(),
            detail: source.to_string(),
        }
    })?;
    if authority.targets.is_empty() {
        return Err(PinsError::AuthorityTargetsEmpty {
            path: path.to_path_buf(),
        });
    }
    let raw_pins = solstone_core_nvattest_authority::origin_pins(&authority).map_err(|source| {
        PinsError::AuthorityTargetInvalid {
            target: path.display().to_string(),
            detail: source.to_string(),
        }
    })?;
    let pins = raw_pins
        .into_iter()
        .map(|pin| OriginPin {
            origin_key: format!("providers/nvattest/{}", pin.origin_key),
            sha256: pin.sha256,
            unit: "nvattest".to_owned(),
            version: Some(pin.version),
            size_bytes: pin.size_bytes,
            upstream_url: Some(pin.upstream_url),
        })
        .collect();
    Ok(pins)
}

#[cfg(test)]
pub(super) fn authority_origin_pins_from_test_path(
    path: &Path,
) -> Result<Vec<OriginPin>, PinsError> {
    authority_origin_pins_from_path(path)
}

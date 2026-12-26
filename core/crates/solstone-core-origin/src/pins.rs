// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Pin inputs owned by the repository rather than a shipped runtime package.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use thiserror::Error;

const SNAPSHOTS: &[(&str, &str)] = &[
    ("1.0.12", include_str!("../pins/v1.0.12.json")),
    ("1.0.13", include_str!("../pins/v1.0.13.json")),
    ("1.0.15", include_str!("../pins/v1.0.15.json")),
    ("1.0.16", include_str!("../pins/v1.0.16.json")),
    ("1.0.17", include_str!("../pins/v1.0.17.json")),
    ("1.0.18", include_str!("../pins/v1.0.18.json")),
    ("1.0.19", include_str!("../pins/v1.0.19.json")),
    ("1.0.20", include_str!("../pins/v1.0.20.json")),
    ("1.0.21", include_str!("../pins/v1.0.21.json")),
    ("1.0.22", include_str!("../pins/v1.0.22.json")),
    ("2.0.0", include_str!("../pins/v2.0.0.json")),
    ("2.0.1", include_str!("../pins/v2.0.1.json")),
    ("2.0.3", include_str!("../pins/v2.0.3.json")),
    ("2.0.4", include_str!("../pins/v2.0.4.json")),
    ("2.0.5", include_str!("../pins/v2.0.5.json")),
    ("2.0.6", include_str!("../pins/v2.0.6.json")),
    ("2.0.7", include_str!("../pins/v2.0.7.json")),
    ("2.0.8", include_str!("../pins/v2.0.8.json")),
    ("2.0.9", include_str!("../pins/v2.0.9.json")),
    ("2.0.10", include_str!("../pins/v2.0.10.json")),
    ("2.0.11", include_str!("../pins/v2.0.11.json")),
    ("2.0.12", include_str!("../pins/v2.0.12.json")),
    ("2.0.13", include_str!("../pins/v2.0.13.json")),
    ("2.0.14", include_str!("../pins/v2.0.14.json")),
    ("2.0.15", include_str!("../pins/v2.0.15.json")),
    ("2.0.16", include_str!("../pins/v2.0.16.json")),
    ("2.0.17", include_str!("../pins/v2.0.17.json")),
    ("2.0.18", include_str!("../pins/v2.0.18.json")),
    ("2.0.19", include_str!("../pins/v2.0.19.json")),
    ("2.0.22", include_str!("../pins/v2.0.22.json")),
    ("2.0.23", include_str!("../pins/v2.0.23.json")),
    ("2.0.24", include_str!("../pins/v2.0.24.json")),
    ("2.0.26", include_str!("../pins/v2.0.26.json")),
    ("2.0.27", include_str!("../pins/v2.0.27.json")),
    ("2.0.28", include_str!("../pins/v2.0.28.json")),
    ("2.0.29", include_str!("../pins/v2.0.29.json")),
    ("2.0.30", include_str!("../pins/v2.0.30.json")),
    ("2.0.31", include_str!("../pins/v2.0.31.json")),
    ("2.0.32", include_str!("../pins/v2.0.32.json")),
    ("2.0.33", include_str!("../pins/v2.0.33.json")),
    ("2.0.34", include_str!("../pins/v2.0.34.json")),
    ("2.0.35", include_str!("../pins/v2.0.35.json")),
    ("2.0.37", include_str!("../pins/v2.0.37.json")),
    ("2.0.38", include_str!("../pins/v2.0.38.json")),
    ("2.0.40", include_str!("../pins/v2.0.40.json")),
    ("2.0.41", include_str!("../pins/v2.0.41.json")),
    ("2.0.42", include_str!("../pins/v2.0.42.json")),
    ("2.0.43", include_str!("../pins/v2.0.43.json")),
    ("2.0.45", include_str!("../pins/v2.0.45.json")),
    ("2.0.46", include_str!("../pins/v2.0.46.json")),
    ("2.0.47", include_str!("../pins/v2.0.47.json")),
    ("2.0.48", include_str!("../pins/v2.0.48.json")),
    ("2.0.49", include_str!("../pins/v2.0.49.json")),
    ("2.0.50", include_str!("../pins/v2.0.50.json")),
    ("2.0.51", include_str!("../pins/v2.0.51.json")),
    ("2.0.52", include_str!("../pins/v2.0.52.json")),
    ("2.0.53", include_str!("../pins/v2.0.53.json")),
    ("2.0.54", include_str!("../pins/v2.0.54.json")),
    ("2.0.55", include_str!("../pins/v2.0.55.json")),
    ("2.0.56", include_str!("../pins/v2.0.56.json")),
    ("2.0.57", include_str!("../pins/v2.0.57.json")),
    ("2.0.58", include_str!("../pins/v2.0.58.json")),
    ("2.0.59", include_str!("../pins/v2.0.59.json")),
    ("2.0.60", include_str!("../pins/v2.0.60.json")),
    ("2.0.61", include_str!("../pins/v2.0.61.json")),
    ("2.0.62", include_str!("../pins/v2.0.62.json")),
    ("2.0.63", include_str!("../pins/v2.0.63.json")),
    ("2.0.64", include_str!("../pins/v2.0.64.json")),
    ("2.0.65", include_str!("../pins/v2.0.65.json")),
    ("2.0.66", include_str!("../pins/v2.0.66.json")),
    ("2.0.67", include_str!("../pins/v2.0.67.json")),
    ("2.0.68", include_str!("../pins/v2.0.68.json")),
    ("2.0.69", include_str!("../pins/v2.0.69.json")),
    ("2.0.70", include_str!("../pins/v2.0.70.json")),
    ("2.0.71", include_str!("../pins/v2.0.71.json")),
    ("2.0.72", include_str!("../pins/v2.0.72.json")),
    ("2.0.73", include_str!("../pins/v2.0.73.json")),
    ("2.0.74", include_str!("../pins/v2.0.74.json")),
    ("2.0.75", include_str!("../pins/v2.0.75.json")),
    ("2.0.76", include_str!("../pins/v2.0.76.json")),
    ("2.0.78", include_str!("../pins/v2.0.78.json")),
    ("2.0.79", include_str!("../pins/v2.0.79.json")),
    ("2.0.80", include_str!("../pins/v2.0.80.json")),
    ("2.0.81", include_str!("../pins/v2.0.81.json")),
    ("2.0.82", include_str!("../pins/v2.0.82.json")),
    ("2.0.83", include_str!("../pins/v2.0.83.json")),
    ("2.0.84", include_str!("../pins/v2.0.84.json")),
    ("2.0.85", include_str!("../pins/v2.0.85.json")),
    ("2.0.86", include_str!("../pins/v2.0.86.json")),
    ("2.0.87", include_str!("../pins/v2.0.87.json")),
    ("2.0.88", include_str!("../pins/v2.0.88.json")),
    ("2.0.89", include_str!("../pins/v2.0.89.json")),
    ("2.0.90", include_str!("../pins/v2.0.90.json")),
    ("2.0.91", include_str!("../pins/v2.0.91.json")),
    ("2.0.92", include_str!("../pins/v2.0.92.json")),
    ("2.0.93", include_str!("../pins/v2.0.93.json")),
    ("2.0.94", include_str!("../pins/v2.0.94.json")),
    ("2.0.95", include_str!("../pins/v2.0.95.json")),
    ("2.0.96", include_str!("../pins/v2.0.96.json")),
    ("2.0.97", include_str!("../pins/v2.0.97.json")),
    ("2.0.98", include_str!("../pins/v2.0.98.json")),
    ("2.0.99", include_str!("../pins/v2.0.99.json")),
    ("2.0.100", include_str!("../pins/v2.0.100.json")),
    ("2.0.102", include_str!("../pins/v2.0.102.json")),
    ("2.0.103", include_str!("../pins/v2.0.103.json")),
    ("2.0.104", include_str!("../pins/v2.0.104.json")),
    ("2.0.105", include_str!("../pins/v2.0.105.json")),
    ("2.0.106", include_str!("../pins/v2.0.106.json")),
    ("2.0.107", include_str!("../pins/v2.0.107.json")),
    ("2.0.108", include_str!("../pins/v2.0.108.json")),
    ("2.0.109", include_str!("../pins/v2.0.109.json")),
    ("2.0.110", include_str!("../pins/v2.0.110.json")),
    ("2.0.111", include_str!("../pins/v2.0.111.json")),
    ("2.0.112", include_str!("../pins/v2.0.112.json")),
    ("2.0.114", include_str!("../pins/v2.0.114.json")),
    ("2.0.115", include_str!("../pins/v2.0.115.json")),
    ("2.0.116", include_str!("../pins/v2.0.116.json")),
    ("2.0.117", include_str!("../pins/v2.0.117.json")),
    ("2.0.118", include_str!("../pins/v2.0.118.json")),
    ("2.0.119", include_str!("../pins/v2.0.119.json")),
    ("2.0.120", include_str!("../pins/v2.0.120.json")),
    ("2.0.121", include_str!("../pins/v2.0.121.json")),
    ("2.0.122", include_str!("../pins/v2.0.122.json")),
];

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
    #[error("cannot parse pin snapshot for release {release_version}: {source}")]
    SnapshotParse {
        release_version: String,
        source: serde_json::Error,
    },
    #[error(
        "pin snapshot filename version {filename_version} disagrees with document version {document_version}"
    )]
    SnapshotVersionMismatch {
        filename_version: String,
        document_version: String,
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
struct Snapshot {
    schema_version: u8,
    release_version: String,
    non_origin_upstream_hosts: Vec<String>,
    origin_pins: Vec<SnapshotPin>,
}

#[derive(Debug, Deserialize)]
struct SnapshotPin {
    origin_key: String,
    sha256: String,
    unit: String,
}

#[derive(Debug, Deserialize)]
struct TransparencyRow {
    version: String,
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
    SNAPSHOTS
        .iter()
        .map(|(filename_version, text)| {
            let snapshot = serde_json::from_str::<Snapshot>(text).map_err(|source| {
                PinsError::SnapshotParse {
                    release_version: (*filename_version).to_owned(),
                    source,
                }
            })?;
            if snapshot.release_version != *filename_version {
                return Err(PinsError::SnapshotVersionMismatch {
                    filename_version: (*filename_version).to_owned(),
                    document_version: snapshot.release_version,
                });
            }
            let _hosts = snapshot.non_origin_upstream_hosts;
            let _schema = snapshot.schema_version;
            let mut keys = BTreeSet::new();
            let pins = snapshot
                .origin_pins
                .into_iter()
                .map(|pin| {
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
            Ok(((*filename_version).to_owned(), pins))
        })
        .collect()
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

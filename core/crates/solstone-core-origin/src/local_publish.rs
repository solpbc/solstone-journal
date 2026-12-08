// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Controlled local-artifact publication, readback verification, and provenance.
//!
//! Locally transformed model packs and generated notices do not mirror a single
//! upstream file byte-for-byte. This producer enforces the same immutability,
//! host-policy readback, multipart threshold, and append-only provenance rules
//! as `mirror.rs`, adding conditional-create race handling so concurrent
//! publishers can neither overwrite an immutable origin key nor log unverified
//! bytes.

use std::collections::BTreeMap;
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use jiff::Timestamp;
use serde_json::Value;
use sha2::{Digest, Sha256};
use solstone_core_time::{Precision, utc_z};
use thiserror::Error;

use crate::gate::{GateError, GateTarget, verify_targets};
use crate::mirror::{
    MAX_REDIRECT_HOPS, MULTIPART_THRESHOLD_BYTES, MirrorError, PublishMode, UpstreamHostPolicy,
    resolve_location, validate_url,
};

/// Controlled local artifact pinned for immutable first-party origin publication.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalOriginTarget {
    pub origin_key: String,
    pub sha256: String,
    pub size_bytes: u64,
    pub unit: String,
    pub version: String,
    pub filename: String,
    pub upstream_source: String,
    pub recipe_path: PathBuf,
    pub recipe_sha256: String,
    pub notice_path: PathBuf,
    pub notice_sha256: String,
}

/// Request handed to a conditional-create origin publisher backend.
pub struct LocalPublishRequest<'a> {
    pub target: &'a LocalOriginTarget,
    pub source: &'a Path,
}

/// Outcome of a conditional-create upload (`If-None-Match: *` / serialized store).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PublishCreateResult {
    /// This publisher created the immutable object at `origin_key`.
    Created,
    /// Another publisher created `origin_key` first; existing bytes must be
    /// verified before deciding between idempotent success and conflict.
    AlreadyExists,
}

/// Conditional-create backend for locally produced immutable origin objects.
///
/// Implementations MUST enforce create-only immutability at commit time
/// (including multipart upload completion) rather than overwriting existing keys.
pub trait LocalPublishBackend {
    fn publish_create_only(
        &self,
        mode: PublishMode,
        request: LocalPublishRequest<'_>,
    ) -> Result<PublishCreateResult, LocalPublishError>;
}

/// Outcome of [`publish_local_one`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LocalPublishOutcome {
    Published {
        origin_key: String,
        mode: PublishMode,
    },
    AlreadyPublished {
        origin_key: String,
    },
}

#[derive(Debug, Error)]
pub enum LocalPublishError {
    #[error("invalid local origin target: {detail}")]
    InvalidTarget { detail: String },
    #[error("cannot open local source {path}: {source}")]
    LocalOpen {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("cannot read local source {path}: {source}")]
    LocalRead {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("local artifact size mismatch for {origin_key}: expected {expected}, got {actual}")]
    LocalSizeMismatch {
        origin_key: String,
        expected: u64,
        actual: u64,
    },
    #[error("local artifact digest mismatch for {origin_key}: expected {expected}, got {actual}")]
    LocalDigestMismatch {
        origin_key: String,
        expected: String,
        actual: String,
    },
    #[error("provenance input {kind} digest mismatch at {path}: expected {expected}, got {actual}")]
    ProvenanceInputMismatch {
        kind: &'static str,
        path: PathBuf,
        expected: String,
        actual: String,
    },
    #[error("origin policy refused {url}: {source}")]
    OriginPolicy {
        url: String,
        #[source]
        source: MirrorError,
    },
    #[error("origin probe failed for {origin_key} at {url}: {detail}")]
    OriginProbeFailed {
        origin_key: String,
        url: String,
        detail: String,
    },
    #[error(
        "immutable origin key conflict for {origin_key}: expected size {expected_size} sha256 {expected_sha256}, origin serves size {actual_size} sha256 {actual_sha256}"
    )]
    ImmutableKeyConflict {
        origin_key: String,
        expected_size: u64,
        expected_sha256: String,
        actual_size: u64,
        actual_sha256: String,
    },
    #[error("backend publish failed for {origin_key}: {message}")]
    Backend { origin_key: String, message: String },
    #[error(transparent)]
    OriginReadBack(#[from] GateError),
    #[error("cannot append provenance {path}: {source}")]
    ProvenanceAppend {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("cannot serialize provenance: {source}")]
    ProvenanceSerialize { source: serde_json::Error },
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum OriginProbeStatus {
    Missing,
    Matches,
    Conflict {
        actual_size: u64,
        actual_sha256: String,
    },
}

/// Publish one controlled local artifact using the default 300 MiB multipart threshold.
pub fn publish_local_one(
    target: &LocalOriginTarget,
    local_source: &Path,
    backend: &impl LocalPublishBackend,
    readback_dir: &Path,
    provenance_log: &Path,
    origin_base_url: &str,
    origin_policy: &UpstreamHostPolicy<'_>,
) -> Result<LocalPublishOutcome, LocalPublishError> {
    publish_local_one_with_threshold(
        target,
        local_source,
        backend,
        readback_dir,
        provenance_log,
        origin_base_url,
        origin_policy,
        MULTIPART_THRESHOLD_BYTES,
    )
}

/// Publish one controlled local artifact with an explicit multipart threshold.
///
/// Order of checks:
/// 1. Validate target metadata, URL host policy, and on-disk recipe/notice digests.
/// 2. Verify local artifact size and SHA-256 against the pinned target BEFORE any
///    origin probe or backend call.
/// 3. Probe the origin key with a streaming status-aware GET (`404` absent, `200`
///    matching bytes -> `AlreadyPublished` without duplicate provenance, `200`
///    differing bytes -> `ImmutableKeyConflict`, any other status/error -> fail closed).
/// 4. Publish via conditional-create (`SingleShot` <= threshold, `Multipart` > threshold).
///    On `AlreadyExists`, stream-verify existing origin bytes (match -> `AlreadyPublished`,
///    mismatch -> `ImmutableKeyConflict`, transient error -> `OriginProbeFailed`).
/// 5. On `Created`, verify full readback through `gate::verify_targets` under
///    `origin_policy` before appending one `controlled-local-build` provenance row.
#[allow(clippy::too_many_arguments)]
pub fn publish_local_one_with_threshold(
    target: &LocalOriginTarget,
    local_source: &Path,
    backend: &impl LocalPublishBackend,
    readback_dir: &Path,
    provenance_log: &Path,
    origin_base_url: &str,
    origin_policy: &UpstreamHostPolicy<'_>,
    multipart_threshold_bytes: u64,
) -> Result<LocalPublishOutcome, LocalPublishError> {
    validate_target(target)?;
    let origin_url = build_origin_url(origin_base_url, &target.origin_key)?;
    validate_url(&origin_url, origin_policy).map_err(|source| LocalPublishError::OriginPolicy {
        url: origin_url.clone(),
        source,
    })?;

    verify_provenance_input("recipe", &target.recipe_path, &target.recipe_sha256)?;
    verify_provenance_input("notice", &target.notice_path, &target.notice_sha256)?;
    verify_local_file(local_source, target)?;

    match probe_origin_object(target, &origin_url, origin_policy)? {
        OriginProbeStatus::Matches => {
            return Ok(LocalPublishOutcome::AlreadyPublished {
                origin_key: target.origin_key.clone(),
            });
        }
        OriginProbeStatus::Conflict {
            actual_size,
            actual_sha256,
        } => {
            return Err(LocalPublishError::ImmutableKeyConflict {
                origin_key: target.origin_key.clone(),
                expected_size: target.size_bytes,
                expected_sha256: target.sha256.clone(),
                actual_size,
                actual_sha256,
            });
        }
        OriginProbeStatus::Missing => {}
    }

    let mode = select_publish_mode_with_threshold(target.size_bytes, multipart_threshold_bytes);
    match backend.publish_create_only(
        mode,
        LocalPublishRequest {
            target,
            source: local_source,
        },
    )? {
        PublishCreateResult::AlreadyExists => {
            match probe_origin_object(target, &origin_url, origin_policy)? {
                OriginProbeStatus::Matches => Ok(LocalPublishOutcome::AlreadyPublished {
                    origin_key: target.origin_key.clone(),
                }),
                OriginProbeStatus::Conflict {
                    actual_size,
                    actual_sha256,
                } => Err(LocalPublishError::ImmutableKeyConflict {
                    origin_key: target.origin_key.clone(),
                    expected_size: target.size_bytes,
                    expected_sha256: target.sha256.clone(),
                    actual_size,
                    actual_sha256,
                }),
                OriginProbeStatus::Missing => Err(LocalPublishError::OriginProbeFailed {
                    origin_key: target.origin_key.clone(),
                    url: origin_url,
                    detail: "backend reported AlreadyExists but origin returned 404".to_owned(),
                }),
            }
        }
        PublishCreateResult::Created => {
            let gate_target = GateTarget {
                origin_key: target.origin_key.clone(),
                sha256: target.sha256.clone(),
                size_bytes: Some(target.size_bytes),
                unit: target.unit.clone(),
                version: Some(target.version.clone()),
                upstream_url: Some(target.upstream_source.clone()),
            };
            verify_targets(&[gate_target], readback_dir, origin_base_url, origin_policy)?;
            append_local_provenance(provenance_log, target, mode)?;
            Ok(LocalPublishOutcome::Published {
                origin_key: target.origin_key.clone(),
                mode,
            })
        }
    }
}

pub fn select_publish_mode_with_threshold(
    size_bytes: u64,
    multipart_threshold_bytes: u64,
) -> PublishMode {
    if size_bytes <= multipart_threshold_bytes {
        PublishMode::SingleShot
    } else {
        PublishMode::Multipart
    }
}

fn validate_target(target: &LocalOriginTarget) -> Result<(), LocalPublishError> {
    if target.origin_key.is_empty()
        || target.origin_key.starts_with('/')
        || target.origin_key.contains("..")
        || target.origin_key.contains('\\')
        || target.origin_key.contains("://")
    {
        return Err(LocalPublishError::InvalidTarget {
            detail: format!("unsafe origin_key {}", target.origin_key),
        });
    }
    if target.size_bytes == 0 {
        return Err(LocalPublishError::InvalidTarget {
            detail: format!("zero-byte size for {}", target.origin_key),
        });
    }
    if !is_lower_sha256(&target.sha256) {
        return Err(LocalPublishError::InvalidTarget {
            detail: format!("invalid sha256 for {}", target.origin_key),
        });
    }
    if !is_lower_sha256(&target.recipe_sha256) {
        return Err(LocalPublishError::InvalidTarget {
            detail: "invalid recipe_sha256".to_owned(),
        });
    }
    if !is_lower_sha256(&target.notice_sha256) {
        return Err(LocalPublishError::InvalidTarget {
            detail: "invalid notice_sha256".to_owned(),
        });
    }
    if target.unit.is_empty()
        || target.version.is_empty()
        || target.filename.is_empty()
        || target.upstream_source.is_empty()
    {
        return Err(LocalPublishError::InvalidTarget {
            detail: "unit, version, filename, and upstream_source must be non-empty".to_owned(),
        });
    }
    Ok(())
}

fn is_lower_sha256(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

fn build_origin_url(origin_base_url: &str, origin_key: &str) -> Result<String, LocalPublishError> {
    let base = origin_base_url.trim_end_matches('/');
    let key = origin_key.trim_start_matches('/');
    if base.is_empty() || key.is_empty() {
        return Err(LocalPublishError::InvalidTarget {
            detail: "origin_base_url and origin_key must be non-empty".to_owned(),
        });
    }
    Ok(format!("{base}/{key}"))
}

fn hash_file(path: &Path) -> Result<(u64, String), LocalPublishError> {
    let mut file = File::open(path).map_err(|source| LocalPublishError::LocalOpen {
        path: path.to_path_buf(),
        source,
    })?;
    let mut digest = Sha256::new();
    let mut size = 0_u64;
    let mut buf = [0_u8; 64 * 1024];
    loop {
        let read = file
            .read(&mut buf)
            .map_err(|source| LocalPublishError::LocalRead {
                path: path.to_path_buf(),
                source,
            })?;
        if read == 0 {
            break;
        }
        digest.update(&buf[..read]);
        size = size.saturating_add(read as u64);
    }
    Ok((size, format!("{:x}", digest.finalize())))
}

fn verify_local_file(path: &Path, target: &LocalOriginTarget) -> Result<(), LocalPublishError> {
    let (actual_size, actual_sha256) = hash_file(path)?;
    if actual_size != target.size_bytes {
        return Err(LocalPublishError::LocalSizeMismatch {
            origin_key: target.origin_key.clone(),
            expected: target.size_bytes,
            actual: actual_size,
        });
    }
    if actual_sha256 != target.sha256 {
        return Err(LocalPublishError::LocalDigestMismatch {
            origin_key: target.origin_key.clone(),
            expected: target.sha256.clone(),
            actual: actual_sha256,
        });
    }
    Ok(())
}

fn verify_provenance_input(
    kind: &'static str,
    path: &Path,
    expected_sha256: &str,
) -> Result<(), LocalPublishError> {
    let (_, actual_sha256) = hash_file(path)?;
    if actual_sha256 != expected_sha256 {
        return Err(LocalPublishError::ProvenanceInputMismatch {
            kind,
            path: path.to_path_buf(),
            expected: expected_sha256.to_owned(),
            actual: actual_sha256,
        });
    }
    Ok(())
}

fn probe_origin_object(
    target: &LocalOriginTarget,
    url: &str,
    policy: &UpstreamHostPolicy<'_>,
) -> Result<OriginProbeStatus, LocalPublishError> {
    let mut current =
        validate_url(url, policy).map_err(|source| LocalPublishError::OriginPolicy {
            url: url.to_owned(),
            source,
        })?;
    let agent = solstone_core_https::agent_config().build().new_agent();
    let mut followed = 0_u8;
    let response = loop {
        let response = agent
            .get(current.as_str())
            .config()
            .max_redirects(0)
            .http_status_as_error(false)
            .build()
            .call()
            .map_err(|error| LocalPublishError::OriginProbeFailed {
                origin_key: target.origin_key.clone(),
                url: current.as_str(),
                detail: error.to_string(),
            })?;
        if response.status().is_redirection() {
            if followed == MAX_REDIRECT_HOPS {
                return Err(LocalPublishError::OriginPolicy {
                    url: current.as_str(),
                    source: MirrorError::UpstreamRedirectHopLimitExceeded {
                        limit: MAX_REDIRECT_HOPS,
                    },
                });
            }
            let location = response
                .headers()
                .get("location")
                .and_then(|value| value.to_str().ok())
                .ok_or_else(|| LocalPublishError::OriginPolicy {
                    url: current.as_str(),
                    source: MirrorError::UpstreamUrlInvalid {
                        detail: "redirect response has no Location header".to_owned(),
                    },
                })?;
            let resolved = resolve_location(&current, location).map_err(|source| {
                LocalPublishError::OriginPolicy {
                    url: current.as_str(),
                    source,
                }
            })?;
            current = validate_url(&resolved.as_str(), policy).map_err(|source| {
                LocalPublishError::OriginPolicy {
                    url: resolved.as_str(),
                    source,
                }
            })?;
            followed += 1;
            continue;
        }
        break response;
    };

    let status = response.status().as_u16();
    if status == 404 {
        return Ok(OriginProbeStatus::Missing);
    }
    if status != 200 {
        return Err(LocalPublishError::OriginProbeFailed {
            origin_key: target.origin_key.clone(),
            url: current.as_str(),
            detail: format!("unexpected HTTP status {status}"),
        });
    }

    let mut digest = Sha256::new();
    let mut actual_size = 0_u64;
    let mut reader = response.into_body().into_reader();
    let mut chunk = [0_u8; 64 * 1024];
    loop {
        let read =
            reader
                .read(&mut chunk)
                .map_err(|error| LocalPublishError::OriginProbeFailed {
                    origin_key: target.origin_key.clone(),
                    url: current.as_str(),
                    detail: error.to_string(),
                })?;
        if read == 0 {
            break;
        }
        digest.update(&chunk[..read]);
        actual_size = actual_size.saturating_add(read as u64);
    }
    let actual_sha256 = format!("{:x}", digest.finalize());
    if actual_size == target.size_bytes && actual_sha256 == target.sha256 {
        Ok(OriginProbeStatus::Matches)
    } else {
        Ok(OriginProbeStatus::Conflict {
            actual_size,
            actual_sha256,
        })
    }
}

fn provenance_row(
    target: &LocalOriginTarget,
    mode: PublishMode,
    timestamp: &str,
) -> BTreeMap<&'static str, Value> {
    let publish_mode = match mode {
        PublishMode::SingleShot => "single-shot",
        PublishMode::Multipart => "multipart",
    };
    let mut row = BTreeMap::new();
    row.insert("filename", serde_json::json!(target.filename));
    row.insert("notice_path", serde_json::json!(target.notice_path));
    row.insert("notice_sha256", serde_json::json!(target.notice_sha256));
    row.insert("origin_key", serde_json::json!(target.origin_key));
    row.insert("pin_sha256", serde_json::json!(target.sha256));
    row.insert("publish_mode", serde_json::json!(publish_mode));
    row.insert("read_back", serde_json::json!("sha256"));
    row.insert("recipe_path", serde_json::json!(target.recipe_path));
    row.insert("recipe_sha256", serde_json::json!(target.recipe_sha256));
    row.insert("size_bytes", serde_json::json!(target.size_bytes));
    row.insert("timestamp", serde_json::json!(timestamp));
    row.insert("unit", serde_json::json!(target.unit));
    row.insert("upstream_source", serde_json::json!(target.upstream_source));
    row.insert("verified", serde_json::json!("controlled-local-build"));
    row.insert("version", serde_json::json!(target.version));
    row
}

fn append_local_provenance(
    path: &Path,
    target: &LocalOriginTarget,
    mode: PublishMode,
) -> Result<(), LocalPublishError> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent).map_err(|source| LocalPublishError::ProvenanceAppend {
            path: path.to_path_buf(),
            source,
        })?;
    }
    let row = provenance_row(target, mode, &utc_z(Timestamp::now(), Precision::Secs));
    let serialized = serde_json::to_string(&row)
        .map_err(|source| LocalPublishError::ProvenanceSerialize { source })?;
    let mut log = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|source| LocalPublishError::ProvenanceAppend {
            path: path.to_path_buf(),
            source,
        })?;
    writeln!(log, "{serialized}").map_err(|source| LocalPublishError::ProvenanceAppend {
        path: path.to_path_buf(),
        source,
    })
}

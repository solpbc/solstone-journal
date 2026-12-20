// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Durable schema-versioned host-local claim and operation state (`state.json`)
//! plus advisory active-job progress (`job.json`).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::Path;
use std::thread;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use solstone_core_journal_io::{
    AtomicWriteOptions, FileLock, LockOptions, atomic_replace, hold_lock,
};
use thiserror::Error;

use crate::paths::OcrPackPaths;
use crate::types::JournalScope;

/// Current durable schema version for `<state_root>/state.json`.
pub const STATE_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Error)]
pub enum StoreError {
    #[error("unsupported future OCR pack state schema version {0}")]
    UnsupportedFutureSchema(u32),
    #[error("corrupt OCR pack state file: {detail}")]
    CorruptState { detail: String },
    #[error("OCR pack state lock error: {0}")]
    Lock(String),
    #[error("OCR pack state I/O error: {0}")]
    Io(#[from] io::Error),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FailureKind {
    Offline,
    LowDisk,
    Integrity,
    MeteredHold,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FailureRecord {
    pub kind: FailureKind,
    pub reason_code: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub required_bytes: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub available_bytes: Option<u64>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PackRecord {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active_generation_key: Option<String>,
    #[serde(default)]
    pub claims: BTreeSet<JournalScope>,
    #[serde(default)]
    pub operation_epoch: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active_operation_id: Option<String>,
    #[serde(default)]
    pub one_shot_metered_override: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_cancel_operation_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_failure: Option<FailureRecord>,
    #[serde(default)]
    pub deferred_gc_keys: BTreeSet<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OcrPackStateFile {
    pub schema_version: u32,
    #[serde(default)]
    pub packs: BTreeMap<String, PackRecord>,
}

impl Default for OcrPackStateFile {
    fn default() -> Self {
        Self {
            schema_version: STATE_SCHEMA_VERSION,
            packs: BTreeMap::new(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JobPhase {
    Downloading,
    Verifying,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JobRecord {
    pub pack_id: String,
    pub operation_id: String,
    pub phase: JobPhase,
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
}

/// Strictly read-only load of `<state_root>/state.json` (never creates directories or lock files).
///
/// Fails closed on corrupt JSON or `schema_version != STATE_SCHEMA_VERSION`.
/// Retries transient Windows sharing violations (`32`/`33`/`5`) on lock-free reads.
pub fn read_state_read_only(paths: &OcrPackPaths) -> Result<OcrPackStateFile, StoreError> {
    let path = paths.state_file();
    let bytes = match read_bytes_with_windows_retry(&path) {
        Ok(bytes) => bytes,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(OcrPackStateFile::default()),
        Err(err) => return Err(StoreError::Io(err)),
    };
    let raw: serde_json::Value =
        serde_json::from_slice(&bytes).map_err(|err| StoreError::CorruptState {
            detail: err.to_string(),
        })?;
    let version = raw
        .get("schema_version")
        .and_then(serde_json::Value::as_u64)
        .ok_or_else(|| StoreError::CorruptState {
            detail: "missing numeric schema_version".into(),
        })?;
    let version_u32 = u32::try_from(version).unwrap_or(u32::MAX);
    if version_u32 > STATE_SCHEMA_VERSION {
        return Err(StoreError::UnsupportedFutureSchema(version_u32));
    }
    if version_u32 != STATE_SCHEMA_VERSION {
        return Err(StoreError::CorruptState {
            detail: format!("invalid schema_version {version_u32}"),
        });
    }
    serde_json::from_value(raw).map_err(|err| StoreError::CorruptState {
        detail: err.to_string(),
    })
}

pub fn lock_state(paths: &OcrPackPaths) -> Result<FileLock, StoreError> {
    if let Some(parent) = paths.state_file().parent() {
        fs::create_dir_all(parent)?;
    }
    hold_lock(paths.state_file(), LockOptions::default())
        .map_err(|err| StoreError::Lock(err.to_string()))
}

pub fn write_state_locked(
    paths: &OcrPackPaths,
    _lock: &FileLock,
    state: &OcrPackStateFile,
) -> Result<(), StoreError> {
    if state.schema_version != STATE_SCHEMA_VERSION {
        return Err(StoreError::UnsupportedFutureSchema(state.schema_version));
    }
    if let Some(parent) = paths.state_file().parent() {
        fs::create_dir_all(parent)?;
    }
    let mut bytes = serde_json::to_vec_pretty(state)
        .map_err(|err| io::Error::other(format!("serialize state: {err}")))?;
    bytes.push(b'\n');
    atomic_replace(paths.state_file(), &bytes, AtomicWriteOptions::default())
        .map_err(|err| io::Error::other(err.to_string()))?;
    Ok(())
}

/// Atomically mutate `state.json` under its short sidecar lock.
/// Validates existing state BEFORE creating any directory or lock sidecar so
/// corrupt/future schema files fail closed with zero disk mutations.
pub fn update_state<T>(
    paths: &OcrPackPaths,
    mutate: impl FnOnce(&mut OcrPackStateFile) -> Result<T, StoreError>,
) -> Result<T, StoreError> {
    let _ = read_state_read_only(paths)?;
    let lock = lock_state(paths)?;
    let mut state = read_state_read_only(paths)?;
    let value = mutate(&mut state)?;
    write_state_locked(paths, &lock, &state)?;
    Ok(value)
}

/// Strictly read-only read of `<cache_root>/job.json`.
#[must_use]
pub fn read_job_read_only(paths: &OcrPackPaths) -> Option<JobRecord> {
    let bytes = read_bytes_with_windows_retry(&paths.job_file()).ok()?;
    serde_json::from_slice(&bytes).ok()
}

pub fn write_job(paths: &OcrPackPaths, job: &JobRecord) -> io::Result<()> {
    fs::create_dir_all(&paths.cache_root)?;
    let mut bytes = serde_json::to_vec_pretty(job).map_err(io::Error::other)?;
    bytes.push(b'\n');
    atomic_replace(paths.job_file(), &bytes, AtomicWriteOptions::default())
        .map_err(|err| io::Error::other(err.to_string()))
}

pub fn remove_job(paths: &OcrPackPaths) {
    let _ = fs::remove_file(paths.job_file());
}

fn read_bytes_with_windows_retry(path: &Path) -> io::Result<Vec<u8>> {
    #[cfg(windows)]
    {
        for attempt in 0..6 {
            match fs::read(path) {
                Ok(bytes) => return Ok(bytes),
                Err(err)
                    if attempt < 5
                        && matches!(err.raw_os_error(), Some(32) | Some(33) | Some(5)) =>
                {
                    thread::sleep(Duration::from_millis(2));
                }
                Err(err) => return Err(err),
            }
        }
        fs::read(path)
    }
    #[cfg(not(windows))]
    {
        let _ = (thread::yield_now, Duration::ZERO);
        fs::read(path)
    }
}

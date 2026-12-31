// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Append-only speaker keep-separate assertions.

use std::fs;
use std::path::{Path, PathBuf};

use jiff::Timestamp;
use serde_json::json;
pub use solstone_core_entity::keep_separate::{
    KeepSeparateAssertion, KeepSeparateReadError, KeepSeparateSource, fold_assertions, pair_key,
};
use solstone_core_entity::keep_separate::{SCHEMA_VERSION, keep_separate_path, validate_row};
use solstone_core_journal_io::{AppendError, LockError, LockOptions, append_jsonl, hold_lock};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum KeepSeparateError {
    #[error(transparent)]
    Store(#[from] KeepSeparateReadError),
    #[error("keep-separate directory failed at {path}: {source}")]
    Directory {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("keep-separate lock failed: {0}")]
    Lock(#[from] LockError),
    #[error("keep-separate append failed: {0}")]
    Append(#[from] AppendError),
}

pub fn find_assertion(
    journal_root: &Path,
    entity_id_a: &str,
    entity_id_b: &str,
) -> Result<Option<KeepSeparateAssertion>, KeepSeparateError> {
    let wanted = pair_key(entity_id_a, entity_id_b);
    Ok(fold_assertions(journal_root)?.remove(&wanted))
}

pub fn record_keep_separate_assertion(
    journal_root: &Path,
    entity_id_a: &str,
    entity_id_b: &str,
    source_kind: &str,
    operation_id: Option<&str>,
    detection_count: i64,
) -> Result<(), KeepSeparateError> {
    let path = keep_separate_path(journal_root);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|source| KeepSeparateError::Directory {
            path: parent.to_path_buf(),
            source,
        })?;
    }
    let _lock = hold_lock(&path, LockOptions::default())?;
    let (left, right) = if entity_id_a <= entity_id_b {
        (entity_id_a, entity_id_b)
    } else {
        (entity_id_b, entity_id_a)
    };
    let row = json!({
        "schema_version": SCHEMA_VERSION,
        "event_kind": "assert_source",
        "pair_key": pair_key(left, right),
        "entity_id_a": left,
        "entity_id_b": right,
        "source_kind": source_kind,
        "operation_id": operation_id,
        "detection_count": detection_count,
        "ts": solstone_core_time::utc_z(Timestamp::now(), solstone_core_time::Precision::Secs),
    });
    validate_row(&row).map_err(|detail| KeepSeparateReadError::InvalidRow {
        path: path.clone(),
        line: 0,
        detail,
    })?;
    append_jsonl(&path, &row)?;
    Ok(())
}

/// Append tombstones for every active keep-separate source owned by an operation.
pub fn remove_operation_sources(
    journal_root: &Path,
    operation_id: &str,
    pair_keys: &[String],
) -> Result<usize, KeepSeparateError> {
    let path = keep_separate_path(journal_root);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|source| KeepSeparateError::Directory {
            path: parent.to_path_buf(),
            source,
        })?;
    }
    let _lock = hold_lock(&path, LockOptions::default())?;
    let assertions = fold_assertions(journal_root)?;
    let mut removed = 0usize;
    for pair_key in pair_keys {
        let Some(assertion) = assertions.get(pair_key) else {
            continue;
        };
        for source in &assertion.sources {
            if source.operation_id.as_deref() != Some(operation_id) {
                continue;
            }
            let row = json!({
                "schema_version": SCHEMA_VERSION,
                "event_kind": "source_removed",
                "pair_key": pair_key,
                "source_kind": source.source_kind,
                "operation_id": operation_id,
                "ts": solstone_core_time::utc_z(Timestamp::now(), solstone_core_time::Precision::Secs),
            });
            validate_row(&row).map_err(|detail| KeepSeparateReadError::InvalidRow {
                path: path.clone(),
                line: 0,
                detail,
            })?;
            append_jsonl(&path, &row)?;
            removed += 1;
        }
    }
    Ok(removed)
}

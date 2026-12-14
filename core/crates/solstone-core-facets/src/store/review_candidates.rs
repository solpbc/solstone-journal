// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Durable facet review candidates.

use std::error::Error;
use std::fmt;
use std::path::Path;

use jiff::Timestamp;
use serde_json::{Map, Value, json};
use solstone_core_journal_io::durability::{ArtifactId, read_jsonl_durable};
use solstone_core_journal_io::{
    AtomicWriteError, AtomicWriteOptions, LockError, LockOptions, hold_lock, write_text,
};
use solstone_core_time::Precision;

use crate::{FacetTrustLockError, hold_facet_trust_lock};
use crate::{SpeculativeFacetCandidate, SpeculativeFacetSample};

use super::error::FacetStoreError;
use super::paths::review_candidates_path;

/// Failure while reading or modifying durable facet review candidates.
#[derive(Debug)]
pub enum FacetReviewCandidateError {
    TrustLock(FacetTrustLockError),
    Store(FacetStoreError),
    Lock(LockError),
    Write(AtomicWriteError),
    Cancelled(String),
}

impl fmt::Display for FacetReviewCandidateError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TrustLock(error) => error.fmt(formatter),
            Self::Store(error) => error.fmt(formatter),
            Self::Lock(error) => error.fmt(formatter),
            Self::Write(error) => error.fmt(formatter),
            Self::Cancelled(message) => formatter.write_str(message),
        }
    }
}

impl Error for FacetReviewCandidateError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::TrustLock(error) => Some(error),
            Self::Store(error) => Some(error),
            Self::Lock(error) => Some(error),
            Self::Write(error) => Some(error),
            Self::Cancelled(_) => None,
        }
    }
}

/// Load facet review candidates, skipping malformed and non-object rows.
pub fn load_candidates(journal_root: &Path) -> Result<Vec<Value>, FacetReviewCandidateError> {
    let path = review_candidates_path(journal_root).map_err(FacetReviewCandidateError::Store)?;
    let result =
        read_jsonl_durable::<Value>(ArtifactId::FacetReviewCandidates, &path).map_err(|error| {
            FacetReviewCandidateError::Store(FacetStoreError::from(
                solstone_core_journal_io::ReadError::Io {
                    path: path.clone(),
                    source: error,
                },
            ))
        })?;
    Ok(result
        .records
        .into_iter()
        .filter(Value::is_object)
        .collect())
}

/// Mark a facet review candidate accepted.
pub fn accept_candidate(
    journal_root: &Path,
    name_key: &str,
) -> Result<Option<Value>, FacetReviewCandidateError> {
    modify_candidates(journal_root, &|| Ok(()), |rows| {
        let row = rows
            .iter_mut()
            .find(|row| row.get("name_key").and_then(Value::as_str) == Some(name_key))?;
        let object = row
            .as_object_mut()
            .expect("candidate reader returns objects");
        object.insert("status".to_owned(), Value::String("accepted".to_owned()));
        object.insert("updated_at".to_owned(), Value::String(now_iso()));
        Some(row.clone())
    })
}

/// Mark a facet review candidate dismissed and preserve its count watermark.
pub fn dismiss_candidate(
    journal_root: &Path,
    name_key: &str,
) -> Result<Option<Value>, FacetReviewCandidateError> {
    modify_candidates(journal_root, &|| Ok(()), |rows| {
        let row = rows
            .iter_mut()
            .find(|row| row.get("name_key").and_then(Value::as_str) == Some(name_key))?;
        let object = row
            .as_object_mut()
            .expect("candidate reader returns objects");
        let count = object.get("count").cloned().unwrap_or(Value::Null);
        object.insert("status".to_owned(), Value::String("dismissed".to_owned()));
        object.insert("dismissed_count".to_owned(), count);
        object.insert("updated_at".to_owned(), Value::String(now_iso()));
        Some(row.clone())
    })
}

/// Reopen a previously dismissed facet review candidate (undo dismissal).
pub fn reopen_candidate(
    journal_root: &Path,
    name_key: &str,
) -> Result<Option<Value>, FacetReviewCandidateError> {
    modify_candidates(journal_root, &|| Ok(()), |rows| {
        let row = rows
            .iter_mut()
            .find(|row| row.get("name_key").and_then(Value::as_str) == Some(name_key))?;
        let object = row
            .as_object_mut()
            .expect("candidate reader returns objects");
        object.insert("status".to_owned(), Value::String("open".to_owned()));
        object.remove("dismissed_count");
        object.insert("updated_at".to_owned(), Value::String(now_iso()));
        Some(row.clone())
    })
}

/// Record a batch of recurring speculative facet candidates.
///
/// Unlike Python's `record_facet_candidate`, this records the complete batch in
/// one locked read-modify-write cycle rather than acquiring the candidate-file
/// lock once per candidate.
///
/// This native path also holds the facet trust lock in addition to the
/// review-candidate file lock; the Python reference holds only its
/// candidate-file lock.
pub fn record_facet_candidates(
    journal_root: &Path,
    day: &str,
    candidates: &[SpeculativeFacetCandidate],
) -> Result<usize, FacetReviewCandidateError> {
    record_facet_candidates_checked(journal_root, day, candidates, &|| Ok(()))
}

pub fn record_facet_candidates_checked(
    journal_root: &Path,
    day: &str,
    candidates: &[SpeculativeFacetCandidate],
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<usize, FacetReviewCandidateError> {
    if candidates.is_empty() {
        return Ok(0);
    }

    modify_candidates(journal_root, checkpoint, |rows| {
        let mut touched = 0;
        for candidate in candidates {
            let samples = samples_value(&candidate.samples);
            let now = now_iso();
            if let Some(row) = rows.iter_mut().find(|row| {
                row.get("name_key").and_then(Value::as_str) == Some(candidate.name_key.as_str())
            }) {
                let object = row
                    .as_object_mut()
                    .expect("candidate reader returns objects");
                update_evidence_samples(object, samples);
                object.insert("count".to_owned(), Value::from(candidate.count));
                object.insert("window_days".to_owned(), Value::from(candidate.window_days));
                object.insert("last_surfaced".to_owned(), Value::String(day.to_owned()));
                object.insert("updated_at".to_owned(), Value::String(now));
            } else {
                rows.push(json!({
                    "name": candidate.name,
                    "name_key": candidate.name_key,
                    "status": "open",
                    "count": candidate.count,
                    "window_days": candidate.window_days,
                    "evidence": {"samples": samples},
                    "first_surfaced": day,
                    "last_surfaced": day,
                    "created_at": now,
                    "updated_at": now,
                }));
            }
            touched += 1;
        }
        touched
    })
}

/// Humanize a speculative-facet candidate name for use as a created facet's
/// display title. Older candidates were suggested before naming guidance
/// improved and are stored slug-style (e.g. "low_light_capture"); this never
/// lets that raw punctuation become an owner-visible facet title.
pub fn humanize_facet_title(name: &str) -> String {
    name.split(['_', '-'])
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Derive the facet directory slug used by the Python facet creator.
pub fn facet_slug(title: &str) -> String {
    let mut slug = String::new();
    let mut separator = false;
    for character in title.trim().chars() {
        if character.is_ascii_alphanumeric() {
            if separator && !slug.is_empty() {
                slug.push('-');
            }
            slug.push(character.to_ascii_lowercase());
            separator = false;
        } else if !slug.is_empty() {
            separator = true;
        }
    }
    slug
}

fn modify_candidates<T>(
    journal_root: &Path,
    checkpoint: &dyn Fn() -> Result<(), String>,
    modify: impl FnOnce(&mut Vec<Value>) -> T,
) -> Result<T, FacetReviewCandidateError> {
    let _trust =
        hold_facet_trust_lock(journal_root).map_err(FacetReviewCandidateError::TrustLock)?;
    let path = review_candidates_path(journal_root).map_err(FacetReviewCandidateError::Store)?;
    let _lock = hold_lock(
        &path,
        LockOptions {
            mode: Some(0o600),
            ..LockOptions::default()
        },
    )
    .map_err(FacetReviewCandidateError::Lock)?;
    let mut rows = load_candidates(journal_root)?;
    let result = modify(&mut rows);
    checkpoint().map_err(FacetReviewCandidateError::Cancelled)?;
    let contents = rows
        .iter()
        .map(|row| serde_json::to_string(row).expect("value serializes") + "\n")
        .collect::<String>();
    write_text(&path, &contents, AtomicWriteOptions { mode: Some(0o600) })
        .map_err(FacetReviewCandidateError::Write)?;
    Ok(result)
}

fn now_iso() -> String {
    solstone_core_time::utc_z(Timestamp::now(), Precision::Secs)
}

fn samples_value(samples: &[SpeculativeFacetSample]) -> Value {
    serde_json::to_value(samples).expect("speculative facet samples serialize")
}

fn update_evidence_samples(object: &mut Map<String, Value>, samples: Value) {
    let evidence = object
        .entry("evidence".to_owned())
        .or_insert_with(|| Value::Object(Map::new()));
    if let Some(evidence) = evidence.as_object_mut() {
        evidence.insert("samples".to_owned(), samples);
    } else {
        *evidence = json!({"samples": samples});
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recording_heals_a_damaged_store_under_the_lock_it_already_holds() {
        let journal = tempfile::tempdir().unwrap();
        let path = review_candidates_path(journal.path()).unwrap();
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(
            &path,
            b"{\"name_key\":\"kept\",\"status\":\"open\"}\n{cut\n",
        )
        .unwrap();
        let candidate = SpeculativeFacetCandidate {
            name: "Garden".to_owned(),
            name_key: "garden".to_owned(),
            count: 3,
            window_days: 14,
            samples: Vec::new(),
        };
        assert_eq!(
            record_facet_candidates(journal.path(), "20260810", &[candidate]).unwrap(),
            1
        );
        let rows = load_candidates(journal.path()).unwrap();
        assert_eq!(
            rows.iter()
                .map(|row| row["name_key"].as_str().unwrap())
                .collect::<Vec<_>>(),
            vec!["kept", "garden"]
        );
    }

    #[test]
    fn reopen_candidate_restores_dismissed_row_to_open() {
        let journal = tempfile::tempdir().unwrap();
        let candidate = SpeculativeFacetCandidate {
            name: "Garden".to_owned(),
            name_key: "garden".to_owned(),
            count: 4,
            window_days: 14,
            samples: Vec::new(),
        };
        record_facet_candidates(journal.path(), "20260810", &[candidate]).unwrap();
        let dismissed = dismiss_candidate(journal.path(), "garden")
            .unwrap()
            .expect("dismissed row");
        assert_eq!(dismissed["status"], "dismissed");
        assert_eq!(dismissed["dismissed_count"], 4);

        let reopened = reopen_candidate(journal.path(), "garden")
            .unwrap()
            .expect("reopened row");
        assert_eq!(reopened["status"], "open");
        assert!(reopened.get("dismissed_count").is_none());
    }
}

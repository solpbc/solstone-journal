// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Durable facet review candidates.

use std::error::Error;
use std::fmt;
use std::path::Path;

use jiff::Timestamp;
use jiff::civil::Date;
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

/// How many days an open suggestion is listed after something last backed it,
/// or after it first surfaced where that was later.
const FACET_CANDIDATE_LISTED_DAYS: i64 = 60;

/// Facet review candidates as they are listed and counted on `today`, the
/// owner's own day. An open one that nothing new has backed lately is left out.
/// Its row stays as it is, so an answer to it still holds, and it is listed
/// again once something new backs it.
pub fn load_listed_candidates(
    journal_root: &Path,
    today: Date,
) -> Result<Vec<Value>, FacetReviewCandidateError> {
    let mut rows = load_candidates(journal_root)?;
    rows.retain(|row| {
        row.get("status").and_then(Value::as_str) != Some("open")
            || !left_the_list(newest_backing(row), day(row.get("first_surfaced")), today)
    });
    Ok(rows)
}

/// Whether an open suggestion has left the list by `today`, by the newest day
/// behind it and the day it first surfaced: one drawn from an old import is
/// new to the owner. A day that isn't known hides nothing.
pub(crate) fn left_the_list(
    newest: Option<Date>,
    first_surfaced: Option<Date>,
    today: Date,
) -> bool {
    newest.zip(first_surfaced).is_some_and(|(newest, first)| {
        today.duration_since(newest.max(first)).as_hours() / 24 >= FACET_CANDIDATE_LISTED_DAYS
    })
}

fn day(value: Option<&Value>) -> Option<Date> {
    solstone_core_time::parse_day(value?.as_str()?)
}

/// The newest day something backed a stored suggestion. A row the scan hasn't
/// written since it records that day has its samples, when they are all there
/// is, and otherwise the day it last surfaced.
fn newest_backing(row: &Value) -> Option<Date> {
    let sampled = || {
        let samples = row.get("evidence")?.get("samples")?.as_array()?;
        let count = usize::try_from(row.get("count")?.as_u64()?).ok()?;
        if samples.len() < count {
            return None;
        }
        let days = samples
            .iter()
            .map(|sample| day(sample.get("day")))
            .collect::<Option<Vec<_>>>()?;
        days.into_iter().max()
    };
    day(row.get("last_backed"))
        .or_else(sampled)
        .or_else(|| day(row.get("last_surfaced")))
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
                object.insert(
                    "last_backed".to_owned(),
                    Value::String(candidate.last_backed.clone()),
                );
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
                    "last_backed": candidate.last_backed,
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
            last_backed: "20260810".to_owned(),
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
    fn an_open_suggestion_is_listed_until_nothing_has_backed_it_for_sixty_days() {
        let today = jiff::civil::date(2026, 8, 10);
        let samples = |days: &[&str]| json!({"samples": days.iter().map(|day| json!({"day": day})).collect::<Vec<_>>()});
        // 60 days before is 20260611, and 59 days before is 20260612.
        for (listed, row) in [
            (
                false,
                json!({"last_backed": "20260611", "last_surfaced": "20260809"}),
            ),
            (
                true,
                json!({"last_backed": "20260612", "last_surfaced": "20260612"}),
            ),
            (true, json!({"last_backed": "20260810"})),
            // The clock was wrong once.
            (true, json!({"last_backed": "20270101"})),
            // Written before the day was: every moment is there, or it isn't.
            (
                false,
                json!({"count": 2, "last_surfaced": "20260809",
                    "evidence": samples(&["20260601", "20260611"])}),
            ),
            (
                true,
                json!({"count": 2, "last_surfaced": "20260501",
                    "evidence": samples(&["20260601", "20260612"])}),
            ),
            (
                true,
                json!({"count": 9, "last_surfaced": "20260809",
                    "evidence": samples(&["20260101", "20260102"])}),
            ),
            (
                false,
                json!({"count": 9, "last_surfaced": "20260611",
                    "evidence": samples(&["20260101"])}),
            ),
            // It first surfaced later than anything behind it.
            (
                false,
                json!({"last_backed": "20210324", "first_surfaced": "20260611"}),
            ),
            (
                true,
                json!({"last_backed": "20210324", "first_surfaced": "20260612"}),
            ),
            // A day that can't be read or isn't there hides nothing.
            (true, json!({})),
            (
                true,
                json!({"last_backed": "20260101", "first_surfaced": "last spring"}),
            ),
            (
                true,
                json!({"last_backed": "20260101", "first_surfaced": null}),
            ),
            (true, json!({"last_surfaced": "last spring"})),
            (
                true,
                json!({"last_backed": 20260101, "last_surfaced": "20260809"}),
            ),
            (
                true,
                json!({"count": 2, "last_surfaced": "20260809",
                    "evidence": samples(&["20260101", "soon"])}),
            ),
            // What the owner answered isn't waiting, however old.
            (
                true,
                json!({"status": "dismissed", "last_backed": "20260101"}),
            ),
            (
                true,
                json!({"status": "accepted", "last_backed": "20260101"}),
            ),
        ] {
            let journal = tempfile::tempdir().unwrap();
            let path = review_candidates_path(journal.path()).unwrap();
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            let mut stored = json!({"name": "Garden", "name_key": "garden", "status": "open",
                "first_surfaced": "20260101"});
            stored
                .as_object_mut()
                .unwrap()
                .extend(row.as_object().unwrap().clone());
            let before = format!("{stored}\n");
            std::fs::write(&path, &before).unwrap();
            let rows = load_listed_candidates(journal.path(), today).unwrap();
            assert_eq!(!rows.is_empty(), listed, "{stored}");
            assert_eq!(std::fs::read_to_string(&path).unwrap(), before);
        }
    }

    // Rows the scan wrote before it recorded the newest day behind each.
    #[test]
    fn suggestions_that_have_waited_for_months_are_not_listed() {
        let journal = tempfile::tempdir().unwrap();
        let path = review_candidates_path(journal.path()).unwrap();
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let rows = [("20260705", "20260712"), ("20260927", "20260927")].map(|(first, last)| {
            let row = json!({"name": first, "name_key": first, "status": "open", "count": 9,
                "first_surfaced": first, "last_surfaced": last,
                "evidence": {"samples": [{"day": "20260622"}, {"day": "20260623"}, {"day": "20260625"}]}});
            format!("{row}\n")
        });
        std::fs::write(&path, rows.concat()).unwrap();
        let listed = |month, day| {
            load_listed_candidates(journal.path(), jiff::civil::date(2026, month, day))
                .unwrap()
                .len()
        };
        assert_eq!(listed(12, 24), 0);
        assert_eq!(listed(9, 27), 1);
    }

    #[test]
    fn a_former_area_is_listed_for_sixty_days_and_returns_only_when_something_new_backs_it() {
        let journal = tempfile::tempdir().unwrap();
        let backed = |day: &str| SpeculativeFacetCandidate {
            name: "Garden".to_owned(),
            name_key: "garden".to_owned(),
            count: 4,
            window_days: 14,
            last_backed: day.to_owned(),
            samples: Vec::new(),
        };
        let listed = |year, month, day| {
            load_listed_candidates(journal.path(), jiff::civil::date(year, month, day))
                .unwrap()
                .iter()
                .map(|row| row["status"].as_str().unwrap().to_owned())
                .collect::<Vec<_>>()
        };
        record_facet_candidates(journal.path(), "20261224", &[backed("20210324")]).unwrap();
        assert_eq!(listed(2026, 12, 24), ["open"]);
        assert_eq!(listed(2027, 2, 21), ["open"]);
        assert!(listed(2027, 2, 22).is_empty());
        // The same old moments, found again by a later scan, are nothing new.
        record_facet_candidates(journal.path(), "20270221", &[backed("20210324")]).unwrap();
        assert!(listed(2027, 2, 22).is_empty());
        // It can still be answered.
        dismiss_candidate(journal.path(), "garden")
            .unwrap()
            .unwrap();
        assert_eq!(listed(2027, 2, 22), ["dismissed"]);
        reopen_candidate(journal.path(), "garden").unwrap().unwrap();
        assert!(listed(2027, 2, 22).is_empty());
        record_facet_candidates(journal.path(), "20270222", &[backed("20270220")]).unwrap();
        assert_eq!(listed(2027, 2, 22), ["open"]);
    }

    #[test]
    fn reopen_candidate_restores_dismissed_row_to_open() {
        let journal = tempfile::tempdir().unwrap();
        let candidate = SpeculativeFacetCandidate {
            name: "Garden".to_owned(),
            name_key: "garden".to_owned(),
            count: 4,
            window_days: 14,
            last_backed: "20260810".to_owned(),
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

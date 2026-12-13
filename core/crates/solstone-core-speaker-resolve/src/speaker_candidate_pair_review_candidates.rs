// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Durable speaker candidate-pair review candidates.

use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

use jiff::Timestamp;
use serde_json::{Value, json};
use solstone_core_journal_io::durability::{ArtifactId, read_jsonl_durable};
use solstone_core_journal_io::{
    AtomicWriteError, AtomicWriteOptions, FileLock, LockError, LockOptions, ReadError, hold_lock,
    hold_lock_checked, write_jsonl,
};
use solstone_core_time::{Precision, utc_z};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SpeakerCandidatePairReviewCandidateError {
    #[error("speaker candidate-pair review candidates directory failed at {path}: {source}")]
    Directory {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("speaker candidate-pair review candidates read failed: {0}")]
    Read(#[from] ReadError),
    #[error("speaker candidate-pair review candidates lock failed: {0}")]
    Lock(#[from] LockError),
    #[error("speaker candidate-pair review candidates write failed: {0}")]
    Write(#[from] AtomicWriteError),
    #[error("invalid speaker candidate-pair review record: {0}")]
    InvalidRow(&'static str),
    #[error("{0}")]
    Cancelled(String),
}

/// One detected pair, addressed by stable source anchors rather than pool IDs.
pub struct CandidatePairSuggestion {
    pub source_anchors: BTreeSet<String>,
    pub target_anchors: BTreeSet<String>,
    pub similarity: f32,
    pub source_intervals: usize,
    pub target_intervals: usize,
    pub source_samples: Vec<Value>,
    pub target_samples: Vec<Value>,
}

/// Borrowed view of one candidate-pair suggestion for batch recording without
/// cloning anchor sets or sample lists per pair.
pub(crate) struct CandidatePairSuggestionRef<'a> {
    pub source_anchors: &'a BTreeSet<String>,
    pub target_anchors: &'a BTreeSet<String>,
    pub similarity: f32,
    pub source_intervals: usize,
    pub target_intervals: usize,
    pub source_samples: &'a [Value],
    pub target_samples: &'a [Value],
}

/// Outcome counts of recording a batch of candidate-pair suggestions.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct CandidatePairBatchOutcome {
    pub created: usize,
    pub updated: usize,
    pub suppressed: usize,
}

#[cfg(test)]
std::thread_local! {
    static WRITE_JSONL_CALLS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static POST_LOAD_HOOK: std::cell::RefCell<Option<Box<dyn FnMut()>>> =
        const { std::cell::RefCell::new(None) };
}

#[cfg(test)]
pub(crate) struct WriteJsonlCountGuard {
    prev: usize,
}

#[cfg(test)]
impl WriteJsonlCountGuard {
    pub(crate) fn new() -> Self {
        let prev = WRITE_JSONL_CALLS.with(|cell| cell.replace(0));
        Self { prev }
    }

    pub(crate) fn count(&self) -> usize {
        WRITE_JSONL_CALLS.with(std::cell::Cell::get)
    }
}

#[cfg(test)]
impl Drop for WriteJsonlCountGuard {
    fn drop(&mut self) {
        WRITE_JSONL_CALLS.with(|cell| cell.set(self.prev));
    }
}

#[cfg(test)]
pub(crate) struct PostLoadHookGuard {
    prev: Option<Box<dyn FnMut()>>,
}

#[cfg(test)]
impl PostLoadHookGuard {
    pub(crate) fn install(hook: impl FnMut() + 'static) -> Self {
        let prev = POST_LOAD_HOOK.with(|cell| cell.borrow_mut().replace(Box::new(hook)));
        Self { prev }
    }
}

#[cfg(test)]
impl Drop for PostLoadHookGuard {
    fn drop(&mut self) {
        POST_LOAD_HOOK.with(|cell| {
            *cell.borrow_mut() = self.prev.take();
        });
    }
}

#[cfg(test)]
fn run_post_load_hook() {
    POST_LOAD_HOOK.with(|cell| {
        if let Some(hook) = cell.borrow_mut().as_mut() {
            hook();
        }
    });
}

/// Load candidate-pair review candidates, skipping malformed JSONL rows.
pub fn load_candidates(
    journal_root: &Path,
) -> Result<Vec<Value>, SpeakerCandidatePairReviewCandidateError> {
    let path = review_candidates_path(journal_root);
    let result = read_jsonl_durable::<Value>(ArtifactId::SpeakerPairReviewCandidates, &path)
        .map_err(|e| ReadError::Io {
            path: path.clone(),
            source: e,
        })?;
    Ok(result
        .records
        .into_iter()
        .filter(Value::is_object)
        .collect())
}

#[derive(serde::Deserialize)]
struct CandidatePairStatusRow {
    #[serde(default)]
    status: Option<String>,
}

/// Count candidate-pair review rows with `"status": "open"` without allocating
/// full JSON trees for every evidence sample.
pub fn count_open_candidates(
    journal_root: &Path,
) -> Result<usize, SpeakerCandidatePairReviewCandidateError> {
    let path = review_candidates_path(journal_root);
    let result = read_jsonl_durable::<CandidatePairStatusRow>(
        ArtifactId::SpeakerPairReviewCandidates,
        &path,
    )
    .map_err(|e| ReadError::Io {
        path: path.clone(),
        source: e,
    })?;
    Ok(result
        .records
        .into_iter()
        .filter(|row| row.status.as_deref() == Some("open"))
        .count())
}

/// Record a pair while preserving prior decisions, including after pool merges.
pub fn record_candidate_pair(
    journal_root: &Path,
    suggestion: &CandidatePairSuggestion,
) -> Result<(Option<Value>, bool, bool), SpeakerCandidatePairReviewCandidateError> {
    record_candidate_pair_checked(journal_root, suggestion, &|| Ok(()))
}

pub fn record_candidate_pair_checked(
    journal_root: &Path,
    suggestion: &CandidatePairSuggestion,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<(Option<Value>, bool, bool), SpeakerCandidatePairReviewCandidateError> {
    let source = suggestion.source_anchors.first().ok_or(
        SpeakerCandidatePairReviewCandidateError::InvalidRow("source has no anchors"),
    )?;
    let target = suggestion.target_anchors.first().ok_or(
        SpeakerCandidatePairReviewCandidateError::InvalidRow("target has no anchors"),
    )?;
    let path = review_candidates_path(journal_root);
    let _lock = acquire_review_lock_checked(&path, checkpoint)?;
    let mut rows = load_candidates(journal_root)?;
    #[cfg(test)]
    run_post_load_hook();
    if rows.iter().any(|row| !row.is_object()) {
        return Err(SpeakerCandidatePairReviewCandidateError::InvalidRow(
            "expected JSON objects",
        ));
    }
    if rows.iter().any(|row| {
        row_dismissed_anchors(row).is_some_and(|(a, b)| {
            pair_matches_anchors(a, b, &suggestion.source_anchors, &suggestion.target_anchors)
        })
    }) {
        return Ok((None, false, true));
    }
    let key = candidate_key(source, target);
    let (anchor_a, anchor_b) = sorted_anchors(source, target);
    let now = now_iso();
    let existing_idx = rows
        .iter()
        .position(|row| row.get("key").and_then(Value::as_str) == Some(key.as_str()));
    let suggestion_ref = CandidatePairSuggestionRef {
        source_anchors: &suggestion.source_anchors,
        target_anchors: &suggestion.target_anchors,
        similarity: suggestion.similarity,
        source_intervals: suggestion.source_intervals,
        target_intervals: suggestion.target_intervals,
        source_samples: &suggestion.source_samples,
        target_samples: &suggestion.target_samples,
    };
    let (idx, created) = upsert_candidate_row(
        &mut rows,
        existing_idx,
        key,
        anchor_a,
        anchor_b,
        &suggestion_ref,
        &now,
    );
    let written = rows[idx].clone();
    checkpoint().map_err(SpeakerCandidatePairReviewCandidateError::Cancelled)?;
    write_candidates_jsonl(&path, rows)?;
    Ok((Some(written), created, false))
}

/// Record a batch of candidate-pair suggestions under one lock and at most one atomic write.
pub(crate) fn record_candidate_pairs_batch_checked(
    journal_root: &Path,
    suggestions: &[CandidatePairSuggestionRef<'_>],
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<CandidatePairBatchOutcome, SpeakerCandidatePairReviewCandidateError> {
    if suggestions.is_empty() {
        return Ok(CandidatePairBatchOutcome::default());
    }
    for suggestion in suggestions {
        if suggestion.source_anchors.is_empty() {
            return Err(SpeakerCandidatePairReviewCandidateError::InvalidRow(
                "source has no anchors",
            ));
        }
        if suggestion.target_anchors.is_empty() {
            return Err(SpeakerCandidatePairReviewCandidateError::InvalidRow(
                "target has no anchors",
            ));
        }
    }
    let path = review_candidates_path(journal_root);
    let _lock = acquire_review_lock_checked(&path, checkpoint)?;
    let mut rows = load_candidates(journal_root)?;
    #[cfg(test)]
    run_post_load_hook();
    if rows.iter().any(|row| !row.is_object()) {
        return Err(SpeakerCandidatePairReviewCandidateError::InvalidRow(
            "expected JSON objects",
        ));
    }
    let dismissed = DismissedPairIndex::from_rows(&rows);
    let mut key_to_index: HashMap<String, usize> = HashMap::with_capacity(rows.len());
    for (idx, row) in rows.iter().enumerate() {
        if let Some(key) = row.get("key").and_then(Value::as_str) {
            key_to_index.entry(key.to_owned()).or_insert(idx);
        }
    }
    let now = now_iso();
    let mut outcome = CandidatePairBatchOutcome::default();
    for suggestion in suggestions {
        if dismissed.is_suppressed(suggestion.source_anchors, suggestion.target_anchors) {
            outcome.suppressed += 1;
            continue;
        }
        let source = suggestion
            .source_anchors
            .first()
            .expect("pre-validated non-empty source anchors");
        let target = suggestion
            .target_anchors
            .first()
            .expect("pre-validated non-empty target anchors");
        let key = candidate_key(source, target);
        let (anchor_a, anchor_b) = sorted_anchors(source, target);
        let existing_idx = key_to_index.get(&key).copied();
        let (idx, created) = upsert_candidate_row(
            &mut rows,
            existing_idx,
            key.clone(),
            anchor_a,
            anchor_b,
            suggestion,
            &now,
        );
        if created {
            key_to_index.insert(key, idx);
            outcome.created += 1;
        } else {
            outcome.updated += 1;
        }
    }
    if outcome.created > 0 || outcome.updated > 0 {
        checkpoint().map_err(SpeakerCandidatePairReviewCandidateError::Cancelled)?;
        write_candidates_jsonl(&path, rows)?;
    }
    Ok(outcome)
}

fn acquire_review_lock_checked(
    path: &Path,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<FileLock, SpeakerCandidatePairReviewCandidateError> {
    checkpoint().map_err(SpeakerCandidatePairReviewCandidateError::Cancelled)?;
    create_parent(path)?;
    match hold_lock_checked(path, LockOptions::default(), checkpoint) {
        Ok(lock) => Ok(lock),
        Err(error) => {
            checkpoint().map_err(SpeakerCandidatePairReviewCandidateError::Cancelled)?;
            Err(error.into())
        }
    }
}

fn write_candidates_jsonl(
    path: &Path,
    rows: Vec<Value>,
) -> Result<(), SpeakerCandidatePairReviewCandidateError> {
    #[cfg(test)]
    WRITE_JSONL_CALLS.with(|cell| cell.set(cell.get() + 1));
    write_jsonl(path, rows, AtomicWriteOptions::default())?;
    Ok(())
}

fn row_dismissed_anchors(row: &Value) -> Option<(&str, &str)> {
    if row.get("status").and_then(Value::as_str) != Some("dismissed") {
        return None;
    }
    Some((
        row.get("dismissed_anchor_a")?.as_str()?,
        row.get("dismissed_anchor_b")?.as_str()?,
    ))
}

fn pair_matches_anchors(
    anchor_a: &str,
    anchor_b: &str,
    source_anchors: &BTreeSet<String>,
    target_anchors: &BTreeSet<String>,
) -> bool {
    (source_anchors.contains(anchor_a) && target_anchors.contains(anchor_b))
        || (source_anchors.contains(anchor_b) && target_anchors.contains(anchor_a))
}

struct DismissedPairIndex {
    pairs: Vec<(String, String)>,
    by_anchor: HashMap<String, Vec<usize>>,
}

impl DismissedPairIndex {
    fn from_rows(rows: &[Value]) -> Self {
        let mut pairs = Vec::new();
        let mut by_anchor: HashMap<String, Vec<usize>> = HashMap::new();
        for row in rows {
            if let Some((a, b)) = row_dismissed_anchors(row) {
                let idx = pairs.len();
                let a = a.to_owned();
                let b = b.to_owned();
                by_anchor.entry(a.clone()).or_default().push(idx);
                if b != a {
                    by_anchor.entry(b.clone()).or_default().push(idx);
                }
                pairs.push((a, b));
            }
        }
        Self { pairs, by_anchor }
    }

    fn is_suppressed(
        &self,
        source_anchors: &BTreeSet<String>,
        target_anchors: &BTreeSet<String>,
    ) -> bool {
        if self.pairs.is_empty() {
            return false;
        }
        let (smaller, larger) = if source_anchors.len() <= target_anchors.len() {
            (source_anchors, target_anchors)
        } else {
            (target_anchors, source_anchors)
        };
        if smaller.len() < self.pairs.len() {
            smaller.iter().any(|anchor| {
                self.by_anchor.get(anchor).is_some_and(|indices| {
                    indices.iter().any(|&idx| {
                        let (a, b) = &self.pairs[idx];
                        (a == anchor && larger.contains(b)) || (b == anchor && larger.contains(a))
                    })
                })
            })
        } else {
            self.pairs
                .iter()
                .any(|(a, b)| pair_matches_anchors(a, b, source_anchors, target_anchors))
        }
    }
}

fn upsert_candidate_row(
    rows: &mut Vec<Value>,
    existing_idx: Option<usize>,
    key: String,
    anchor_a: String,
    anchor_b: String,
    suggestion: &CandidatePairSuggestionRef<'_>,
    now: &str,
) -> (usize, bool) {
    let fields = json!({
        "key": key,
        "anchor_a": anchor_a,
        "anchor_b": anchor_b,
        "similarity": suggestion.similarity,
        "evidence": {
            "basis": "speaker-candidate-pair",
            "similarity": suggestion.similarity,
            "source_intervals": suggestion.source_intervals,
            "target_intervals": suggestion.target_intervals,
            "source_samples": suggestion.source_samples,
            "target_samples": suggestion.target_samples,
        },
        "last_surfaced": now,
        "updated_at": now,
    })
    .as_object()
    .expect("object literal")
    .clone();
    if let Some(idx) = existing_idx {
        rows[idx]
            .as_object_mut()
            .expect("validated object")
            .extend(fields);
        (idx, false)
    } else {
        let mut row = json!({
            "status": "open",
            "first_surfaced": now,
            "created_at": now,
        });
        row.as_object_mut().expect("object literal").extend(fields);
        let idx = rows.len();
        rows.push(row);
        (idx, true)
    }
}

/// Mark one candidate-pair review candidate accepted when it exists.
pub fn accept_candidate(
    journal_root: &Path,
    anchor_a: &str,
    anchor_b: &str,
) -> Result<Option<Value>, SpeakerCandidatePairReviewCandidateError> {
    mutate_candidates(journal_root, |rows| {
        let existing = find_candidate(rows, anchor_a, anchor_b)?;
        let object = existing
            .as_object_mut()
            .expect("candidate reader returns JSON objects");
        object.insert("status".to_owned(), Value::String("accepted".to_owned()));
        object.insert("updated_at".to_owned(), Value::String(now_iso()));
        Some(existing.clone())
    })
}

/// Mark one candidate-pair review candidate dismissed when it exists.
pub fn dismiss_candidate(
    journal_root: &Path,
    anchor_a: &str,
    anchor_b: &str,
) -> Result<Option<Value>, SpeakerCandidatePairReviewCandidateError> {
    mutate_candidates(journal_root, |rows| {
        let existing = find_candidate(rows, anchor_a, anchor_b)?;
        let (left, right) = sorted_anchors(anchor_a, anchor_b);
        let timestamp = now_iso();
        let object = existing
            .as_object_mut()
            .expect("candidate reader returns JSON objects");
        object.insert("status".to_owned(), Value::String("dismissed".to_owned()));
        object.insert("dismissed_anchor_a".to_owned(), Value::String(left));
        object.insert("dismissed_anchor_b".to_owned(), Value::String(right));
        object.insert("dismissed_at".to_owned(), Value::String(timestamp.clone()));
        object.insert("updated_at".to_owned(), Value::String(timestamp));
        Some(existing.clone())
    })
}

fn mutate_candidates<T>(
    journal_root: &Path,
    mutate: impl FnOnce(&mut [Value]) -> T,
) -> Result<T, SpeakerCandidatePairReviewCandidateError> {
    let path = review_candidates_path(journal_root);
    create_parent(&path)?;
    let _lock = hold_lock(&path, LockOptions::default())?;
    let mut rows = load_candidates(journal_root)?;
    let result = mutate(&mut rows);
    write_jsonl(&path, rows, AtomicWriteOptions::default())?;
    Ok(result)
}

fn find_candidate<'a>(
    rows: &'a mut [Value],
    anchor_a: &str,
    anchor_b: &str,
) -> Option<&'a mut Value> {
    let target = candidate_key(anchor_a, anchor_b);
    rows.iter_mut()
        .find(|row| row.get("key").and_then(Value::as_str) == Some(target.as_str()))
}

fn candidate_key(anchor_a: &str, anchor_b: &str) -> String {
    let (left, right) = sorted_anchors(anchor_a, anchor_b);
    json!([left, right]).to_string()
}

fn sorted_anchors(anchor_a: &str, anchor_b: &str) -> (String, String) {
    if anchor_a <= anchor_b {
        (anchor_a.to_owned(), anchor_b.to_owned())
    } else {
        (anchor_b.to_owned(), anchor_a.to_owned())
    }
}

fn review_candidates_path(journal_root: &Path) -> PathBuf {
    journal_root.join("speakers/candidate-pair-review-candidates.jsonl")
}

fn create_parent(path: &Path) -> Result<(), SpeakerCandidatePairReviewCandidateError> {
    let Some(parent) = path.parent() else {
        return Ok(());
    };
    fs::create_dir_all(parent).map_err(|source| {
        SpeakerCandidatePairReviewCandidateError::Directory {
            path: parent.to_owned(),
            source,
        }
    })
}

fn now_iso() -> String {
    utc_z(Timestamp::now(), Precision::Secs)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn temporary_journal(name: &str) -> tempfile::TempDir {
        tempfile::Builder::new()
            .prefix(&format!("solstone-speaker-pair-{name}-"))
            .tempdir()
            .unwrap()
    }

    fn seed(journal: &Path) {
        let path = review_candidates_path(journal);
        create_parent(&path).unwrap();
        write_jsonl(
            &path,
            vec![json!({
                "key": candidate_key("anchor-a", "anchor-b"),
                "status": "open",
                "updated_at": "20260101T000000Z",
            })],
            AtomicWriteOptions::default(),
        )
        .unwrap();
    }

    #[test]
    fn accept_marks_row_and_persists() {
        let journal = temporary_journal("accept");
        seed(journal.path());

        let accepted = accept_candidate(journal.path(), "anchor-b", "anchor-a")
            .unwrap()
            .unwrap();

        assert_eq!(accepted["status"], "accepted");
        assert_eq!(
            load_candidates(journal.path()).unwrap()[0]["status"],
            "accepted"
        );
    }

    #[test]
    fn dismiss_records_sorted_anchors_and_shared_timestamp() {
        let journal = temporary_journal("dismiss");
        seed(journal.path());

        let dismissed = dismiss_candidate(journal.path(), "anchor-b", "anchor-a")
            .unwrap()
            .unwrap();

        assert_eq!(dismissed["status"], "dismissed");
        assert_eq!(dismissed["dismissed_anchor_a"], "anchor-a");
        assert_eq!(dismissed["dismissed_anchor_b"], "anchor-b");
        assert_eq!(dismissed["dismissed_at"], dismissed["updated_at"]);
    }

    #[test]
    fn missing_candidate_returns_none_without_creating_a_row() {
        let journal = temporary_journal("missing");
        seed(journal.path());

        assert!(
            dismiss_candidate(journal.path(), "missing-a", "missing-b")
                .unwrap()
                .is_none()
        );
        assert_eq!(load_candidates(journal.path()).unwrap().len(), 1);
    }

    #[test]
    fn concurrent_pair_recorders_preserve_each_others_rows() {
        let journal = temporary_journal("concurrent");
        std::thread::scope(|scope| {
            let mut handles = Vec::new();
            for worker in 0..4 {
                let root = journal.path();
                handles.push(scope.spawn(move || {
                    for pair in 0..6 {
                        let suggestion = CandidatePairSuggestion {
                            source_anchors: BTreeSet::from([format!("source-{worker}-{pair}")]),
                            target_anchors: BTreeSet::from(["target".to_owned()]),
                            similarity: 0.5,
                            source_intervals: 30,
                            target_intervals: 30,
                            source_samples: Vec::new(),
                            target_samples: Vec::new(),
                        };
                        record_candidate_pair(root, &suggestion).unwrap();
                    }
                }));
            }
            for handle in handles {
                handle.join().unwrap();
            }
        });
        let rows = load_candidates(journal.path()).unwrap();
        assert_eq!(rows.len(), 24);
        let keys = rows
            .iter()
            .map(|row| row["key"].as_str().unwrap())
            .collect::<BTreeSet<_>>();
        assert_eq!(keys.len(), 24);
    }

    fn aside_files(journal: &Path) -> Vec<PathBuf> {
        let dir = journal.join("speakers");
        let Ok(entries) = fs::read_dir(&dir) else {
            return Vec::new();
        };
        entries
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| {
                path.file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.contains(".wedged-"))
            })
            .collect()
    }

    #[test]
    fn dismissed_pair_index_matches_naive_scan_across_shapes() {
        let naive = |rows: &[Value], source: &BTreeSet<String>, target: &BTreeSet<String>| {
            rows.iter().any(|row| {
                row_dismissed_anchors(row)
                    .is_some_and(|(a, b)| pair_matches_anchors(a, b, source, target))
            })
        };

        // Case 1: small D with shared-anchor fan-out, self-anchor a==b, and large anchor sets.
        let small_rows = vec![
            json!({"status": "dismissed", "dismissed_anchor_a": "a", "dismissed_anchor_b": "b"}),
            json!({"status": "dismissed", "dismissed_anchor_a": "a", "dismissed_anchor_b": "c"}),
            json!({"status": "dismissed", "dismissed_anchor_a": "self", "dismissed_anchor_b": "self"}),
            json!({"status": "open", "dismissed_anchor_a": "x", "dismissed_anchor_b": "y"}),
            json!({"status": "dismissed"}),
        ];
        let small_index = DismissedPairIndex::from_rows(&small_rows);
        let large_a: BTreeSet<String> = (0..30)
            .map(|i| format!("src-{i}"))
            .chain(["a".into()])
            .collect();
        let large_c: BTreeSet<String> = (0..30)
            .map(|i| format!("tgt-{i}"))
            .chain(["c".into()])
            .collect();
        let same_side_ab: BTreeSet<String> = ["a".into(), "b".into(), "other".into()].into();
        // Give disjoint_target >= self.pairs.len() (3) anchors so Case 1 exercises the
        // direct-scan (`else`) branch on both same-side and self-anchor negatives.
        let disjoint_target: BTreeSet<String> =
            ["z0".into(), "z1".into(), "z2".into(), "z3".into()].into();
        let self_only_left: BTreeSet<String> =
            ["self".into(), "left-1".into(), "left-2".into()].into();
        let self_both_right: BTreeSet<String> =
            ["self".into(), "right-1".into(), "right-2".into()].into();

        for (src, tgt, expected) in [
            (&large_a, &large_c, true),
            (&large_c, &large_a, true),
            (&same_side_ab, &disjoint_target, false),
            (&disjoint_target, &same_side_ab, false),
            (&self_only_left, &disjoint_target, false),
            (&self_only_left, &self_both_right, true),
        ] {
            assert_eq!(naive(&small_rows, src, tgt), expected);
            assert_eq!(small_index.is_suppressed(src, tgt), expected);
        }

        // Case 2: large D (triggers by_anchor index branch) with small anchor sets,
        // shared-anchor fan-out, a==b, and same-side negative.
        let mut large_rows: Vec<Value> = (0..25)
            .map(|i| {
                json!({
                    "status": "dismissed",
                    "dismissed_anchor_a": format!("d-{i}-a"),
                    "dismissed_anchor_b": format!("d-{i}-b"),
                })
            })
            .collect();
        large_rows.push(
            json!({"status": "dismissed", "dismissed_anchor_a": "hub", "dismissed_anchor_b": "p1"}),
        );
        large_rows.push(
            json!({"status": "dismissed", "dismissed_anchor_a": "hub", "dismissed_anchor_b": "p2"}),
        );
        large_rows.push(
            json!({"status": "dismissed", "dismissed_anchor_a": "dup", "dismissed_anchor_b": "dup"}),
        );
        let large_index = DismissedPairIndex::from_rows(&large_rows);

        let hub_only: BTreeSet<String> = ["hub".into()].into();
        let p2_only: BTreeSet<String> = ["p2".into()].into();
        let hub_and_p1: BTreeSet<String> = ["hub".into(), "p1".into()].into();
        let dup_left: BTreeSet<String> = ["dup".into()].into();
        let dup_right: BTreeSet<String> = ["dup".into(), "extra".into()].into();
        // Give miss > hub_and_p1.len() (and < self.pairs.len()) anchors so hub_and_p1 is
        // chosen as `smaller` and actually probes `by_anchor` for "hub" and "p1".
        let miss: BTreeSet<String> = [
            "unrelated-0".into(),
            "unrelated-1".into(),
            "unrelated-2".into(),
            "unrelated-3".into(),
        ]
        .into();

        for (src, tgt, expected) in [
            (&hub_only, &p2_only, true),
            (&p2_only, &hub_only, true),
            (&hub_and_p1, &miss, false),
            (&miss, &hub_and_p1, false),
            (&dup_left, &miss, false),
            (&dup_left, &dup_right, true),
        ] {
            assert_eq!(naive(&large_rows, src, tgt), expected);
            assert_eq!(large_index.is_suppressed(src, tgt), expected);
        }
    }

    #[test]
    fn batch_prevalidation_precedes_checkpoint_and_disk_touch() {
        let journal = temporary_journal("batch-prevalidate");
        let valid_src = BTreeSet::from(["a".to_owned()]);
        let valid_tgt = BTreeSet::from(["b".to_owned()]);
        let empty = BTreeSet::new();
        let samples = Vec::new();
        let batch = vec![
            CandidatePairSuggestionRef {
                source_anchors: &valid_src,
                target_anchors: &valid_tgt,
                similarity: 0.55,
                source_intervals: 30,
                target_intervals: 30,
                source_samples: &samples,
                target_samples: &samples,
            },
            CandidatePairSuggestionRef {
                source_anchors: &empty,
                target_anchors: &valid_tgt,
                similarity: 0.55,
                source_intervals: 30,
                target_intervals: 30,
                source_samples: &samples,
                target_samples: &samples,
            },
        ];

        let writes = WriteJsonlCountGuard::new();
        let err = record_candidate_pairs_batch_checked(journal.path(), &batch, &|| {
            Err("stopped".to_owned())
        })
        .unwrap_err();
        assert!(
            matches!(
                err,
                SpeakerCandidatePairReviewCandidateError::InvalidRow("source has no anchors")
            ),
            "expected InvalidRow before Cancelled, got {err:?}"
        );
        assert_eq!(writes.count(), 0);
        assert!(!journal.path().join("speakers").exists());

        // Same check for empty target anchors.
        let batch_target = vec![CandidatePairSuggestionRef {
            source_anchors: &valid_src,
            target_anchors: &empty,
            similarity: 0.55,
            source_intervals: 30,
            target_intervals: 30,
            source_samples: &samples,
            target_samples: &samples,
        }];
        let err = record_candidate_pairs_batch_checked(journal.path(), &batch_target, &|| {
            Err("stopped".to_owned())
        })
        .unwrap_err();
        assert!(matches!(
            err,
            SpeakerCandidatePairReviewCandidateError::InvalidRow("target has no anchors")
        ));
        assert_eq!(writes.count(), 0);
        assert!(!journal.path().join("speakers").exists());
    }

    #[test]
    fn empty_batch_does_not_touch_absent_or_malformed_store() {
        let absent = temporary_journal("empty-absent");
        {
            let writes = WriteJsonlCountGuard::new();
            let outcome =
                record_candidate_pairs_batch_checked(absent.path(), &[], &|| Ok(())).unwrap();
            assert_eq!(outcome, CandidatePairBatchOutcome::default());
            assert_eq!(writes.count(), 0);
            assert!(!absent.path().join("speakers").exists());
        }

        let malformed = temporary_journal("empty-malformed");
        let path = review_candidates_path(malformed.path());
        create_parent(&path).unwrap();
        fs::write(&path, b"{bad\n").unwrap();
        let writes = WriteJsonlCountGuard::new();
        let outcome =
            record_candidate_pairs_batch_checked(malformed.path(), &[], &|| Ok(())).unwrap();
        assert_eq!(outcome, CandidatePairBatchOutcome::default());
        assert_eq!(writes.count(), 0);
        assert_eq!(fs::read(&path).unwrap(), b"{bad\n");
        assert!(aside_files(malformed.path()).is_empty());
        assert!(
            !malformed
                .path()
                .join("speakers/candidate-pair-review-candidates.jsonl.lock")
                .exists()
        );
    }

    #[test]
    fn batch_upserts_mixed_state_disk_and_batch_duplicates_in_one_write() {
        let journal = temporary_journal("batch-mixed");
        let path = review_candidates_path(journal.path());
        create_parent(&path).unwrap();

        let key_open = candidate_key("open-a", "open-b");
        let key_accepted = candidate_key("acc-a", "acc-b");
        let key_dup = candidate_key("dup-a", "dup-b");
        let key_dismissed = candidate_key("dis-a-old", "dis-b");
        let key_unrelated = candidate_key("keep-a", "keep-b");

        write_jsonl(
            &path,
            vec![
                json!({
                    "key": key_open,
                    "anchor_a": "open-a",
                    "anchor_b": "open-b",
                    "status": "open",
                    "similarity": 0.48,
                    "first_surfaced": "20260101T000000Z",
                    "created_at": "20260101T000000Z",
                    "updated_at": "20260101T000000Z"
                }),
                json!({
                    "key": key_accepted,
                    "anchor_a": "acc-a",
                    "anchor_b": "acc-b",
                    "status": "accepted",
                    "similarity": 0.50,
                    "first_surfaced": "20260102T000000Z",
                    "created_at": "20260102T000000Z",
                    "custom_note": "keep-me"
                }),
                // Pre-existing duplicate canonical key on disk: only first row should update.
                json!({
                    "key": key_dup,
                    "anchor_a": "dup-a",
                    "anchor_b": "dup-b",
                    "status": "open",
                    "similarity": 0.46,
                    "first_surfaced": "20260103T000000Z",
                    "created_at": "20260103T000000Z",
                    "marker": "first"
                }),
                json!({
                    "key": key_dup,
                    "anchor_a": "dup-a",
                    "anchor_b": "dup-b",
                    "status": "open",
                    "similarity": 0.47,
                    "first_surfaced": "20260104T000000Z",
                    "created_at": "20260104T000000Z",
                    "marker": "second"
                }),
                json!({
                    "key": key_dismissed,
                    "anchor_a": "dis-a-old",
                    "anchor_b": "dis-b",
                    "status": "dismissed",
                    "dismissed_anchor_a": "dis-a-old",
                    "dismissed_anchor_b": "dis-b",
                    "dismissed_at": "20260105T000000Z"
                }),
                json!({
                    "key": key_unrelated,
                    "anchor_a": "keep-a",
                    "anchor_b": "keep-b",
                    "status": "open",
                    "similarity": 0.60,
                    "first_surfaced": "20260106T000000Z"
                }),
            ],
            AtomicWriteOptions::default(),
        )
        .unwrap();

        let s_open_a = BTreeSet::from(["open-a".to_owned()]);
        let s_open_b = BTreeSet::from(["open-b".to_owned()]);
        let s_acc_a = BTreeSet::from(["acc-a".to_owned()]);
        let s_acc_b = BTreeSet::from(["acc-b".to_owned()]);
        let s_dup_a = BTreeSet::from(["dup-a".to_owned()]);
        let s_dup_b = BTreeSet::from(["dup-b".to_owned()]);
        // Shifted canonical anchor ("dis-a-earlier" < "dis-a-old") still suppressed by "dis-a-old".
        let s_dis_a = BTreeSet::from(["dis-a-earlier".to_owned(), "dis-a-old".to_owned()]);
        let s_dis_b = BTreeSet::from(["dis-b".to_owned()]);
        let s_new_a = BTreeSet::from(["new-a".to_owned()]);
        let s_new_b = BTreeSet::from(["new-b".to_owned()]);
        let samples = Vec::new();

        let batch = vec![
            CandidatePairSuggestionRef {
                source_anchors: &s_open_a,
                target_anchors: &s_open_b,
                similarity: 0.52,
                source_intervals: 31,
                target_intervals: 32,
                source_samples: &samples,
                target_samples: &samples,
            },
            CandidatePairSuggestionRef {
                source_anchors: &s_acc_a,
                target_anchors: &s_acc_b,
                similarity: 0.58,
                source_intervals: 35,
                target_intervals: 40,
                source_samples: &samples,
                target_samples: &samples,
            },
            CandidatePairSuggestionRef {
                source_anchors: &s_dup_a,
                target_anchors: &s_dup_b,
                similarity: 0.59,
                source_intervals: 33,
                target_intervals: 34,
                source_samples: &samples,
                target_samples: &samples,
            },
            CandidatePairSuggestionRef {
                source_anchors: &s_dis_a,
                target_anchors: &s_dis_b,
                similarity: 0.61,
                source_intervals: 30,
                target_intervals: 30,
                source_samples: &samples,
                target_samples: &samples,
            },
            // Same new key twice within the batch: first creates, second updates in place.
            CandidatePairSuggestionRef {
                source_anchors: &s_new_a,
                target_anchors: &s_new_b,
                similarity: 0.53,
                source_intervals: 30,
                target_intervals: 30,
                source_samples: &samples,
                target_samples: &samples,
            },
            CandidatePairSuggestionRef {
                source_anchors: &s_new_b,
                target_anchors: &s_new_a,
                similarity: 0.57,
                source_intervals: 41,
                target_intervals: 42,
                source_samples: &samples,
                target_samples: &samples,
            },
        ];

        let writes = WriteJsonlCountGuard::new();
        let outcome =
            record_candidate_pairs_batch_checked(journal.path(), &batch, &|| Ok(())).unwrap();
        assert_eq!(writes.count(), 1, "batch must write JSONL exactly once");
        assert_eq!(
            outcome,
            CandidatePairBatchOutcome {
                created: 1,
                updated: 4,
                suppressed: 1,
            }
        );

        let rows = load_candidates(journal.path()).unwrap();
        assert_eq!(rows.len(), 7);
        // Open row updated while preserving first_surfaced / created_at.
        assert_eq!(rows[0]["first_surfaced"], "20260101T000000Z");
        assert_eq!(rows[0]["created_at"], "20260101T000000Z");
        assert_eq!(
            serde_json::from_value::<f32>(rows[0]["similarity"].clone()).unwrap(),
            0.52_f32
        );
        // Accepted row preserves status, first_surfaced, created_at, and custom_note.
        assert_eq!(rows[1]["status"], "accepted");
        assert_eq!(rows[1]["first_surfaced"], "20260102T000000Z");
        assert_eq!(rows[1]["created_at"], "20260102T000000Z");
        assert_eq!(rows[1]["custom_note"], "keep-me");
        assert_eq!(
            serde_json::from_value::<f32>(rows[1]["similarity"].clone()).unwrap(),
            0.58_f32
        );
        // Disk duplicate: first row updated, second row untouched.
        assert_eq!(rows[2]["marker"], "first");
        assert_eq!(
            serde_json::from_value::<f32>(rows[2]["similarity"].clone()).unwrap(),
            0.59_f32
        );
        assert_eq!(rows[3]["marker"], "second");
        assert_eq!(
            serde_json::from_value::<f32>(rows[3]["similarity"].clone()).unwrap(),
            0.47_f32
        );
        // Dismissed and unrelated rows preserved untouched.
        assert_eq!(rows[4]["status"], "dismissed");
        assert_eq!(rows[5]["key"], key_unrelated);
        assert_eq!(rows[5]["first_surfaced"], "20260106T000000Z");
        // Within-batch duplicate produced a single row with the second suggestion's latest values.
        assert_eq!(rows[6]["key"], candidate_key("new-a", "new-b"));
        assert_eq!(rows[6]["status"], "open");
        assert_eq!(
            serde_json::from_value::<f32>(rows[6]["similarity"].clone()).unwrap(),
            0.57_f32
        );
        assert_eq!(rows[6]["evidence"]["source_intervals"], 41);
        assert_eq!(rows[6]["evidence"]["target_intervals"], 42);
    }

    #[test]
    fn all_suppressed_batch_skips_write_jsonl_and_preserves_file_bytes() {
        let journal = temporary_journal("all-suppressed");
        let path = review_candidates_path(journal.path());
        create_parent(&path).unwrap();
        write_jsonl(
            &path,
            vec![
                json!({
                    "key": candidate_key("a1", "b1"),
                    "status": "dismissed",
                    "dismissed_anchor_a": "a1",
                    "dismissed_anchor_b": "b1"
                }),
                json!({
                    "key": candidate_key("a2", "b2"),
                    "status": "dismissed",
                    "dismissed_anchor_a": "a2",
                    "dismissed_anchor_b": "b2"
                }),
            ],
            AtomicWriteOptions::default(),
        )
        .unwrap();
        let before = fs::read(&path).unwrap();

        let s1 = BTreeSet::from(["a0".to_owned(), "a1".to_owned()]);
        let t1 = BTreeSet::from(["b1".to_owned()]);
        let s2 = BTreeSet::from(["a2".to_owned()]);
        let t2 = BTreeSet::from(["b2".to_owned()]);
        let samples = Vec::new();
        let batch = vec![
            CandidatePairSuggestionRef {
                source_anchors: &s1,
                target_anchors: &t1,
                similarity: 0.5,
                source_intervals: 30,
                target_intervals: 30,
                source_samples: &samples,
                target_samples: &samples,
            },
            CandidatePairSuggestionRef {
                source_anchors: &s2,
                target_anchors: &t2,
                similarity: 0.55,
                source_intervals: 30,
                target_intervals: 30,
                source_samples: &samples,
                target_samples: &samples,
            },
        ];
        let writes = WriteJsonlCountGuard::new();
        let outcome =
            record_candidate_pairs_batch_checked(journal.path(), &batch, &|| Ok(())).unwrap();
        assert_eq!(
            outcome,
            CandidatePairBatchOutcome {
                created: 0,
                updated: 0,
                suppressed: 2,
            }
        );
        assert_eq!(writes.count(), 0);
        assert_eq!(fs::read(&path).unwrap(), before);
    }

    #[test]
    fn cancellation_fences_pre_lock_contended_lock_and_post_load_for_batch_and_single() {
        let src = BTreeSet::from(["src-1".to_owned()]);
        let tgt = BTreeSet::from(["tgt-1".to_owned()]);
        let samples = Vec::new();
        let single = CandidatePairSuggestion {
            source_anchors: src.clone(),
            target_anchors: tgt.clone(),
            similarity: 0.55,
            source_intervals: 30,
            target_intervals: 30,
            source_samples: Vec::new(),
            target_samples: Vec::new(),
        };
        let batch_item = CandidatePairSuggestionRef {
            source_anchors: &src,
            target_anchors: &tgt,
            similarity: 0.55,
            source_intervals: 30,
            target_intervals: 30,
            source_samples: &samples,
            target_samples: &samples,
        };

        // 1. Pre-lock cancellation against absent dir and pre-existing malformed store.
        for is_batch in [true, false] {
            let absent = temporary_journal("cancel-absent");
            let writes = WriteJsonlCountGuard::new();
            let err = if is_batch {
                record_candidate_pairs_batch_checked(
                    absent.path(),
                    std::slice::from_ref(&batch_item),
                    &|| Err("stopped".to_owned()),
                )
                .unwrap_err()
            } else {
                record_candidate_pair_checked(absent.path(), &single, &|| Err("stopped".to_owned()))
                    .unwrap_err()
            };
            assert!(
                matches!(err, SpeakerCandidatePairReviewCandidateError::Cancelled(ref msg) if msg == "stopped"),
                "expected Cancelled(\"stopped\"), got {err:?}"
            );
            assert_eq!(writes.count(), 0);
            assert!(!absent.path().join("speakers").exists());

            let malformed = temporary_journal("cancel-malformed");
            let path = review_candidates_path(malformed.path());
            create_parent(&path).unwrap();
            fs::write(&path, b"{bad\n").unwrap();
            let err = if is_batch {
                record_candidate_pairs_batch_checked(
                    malformed.path(),
                    std::slice::from_ref(&batch_item),
                    &|| Err("stopped".to_owned()),
                )
                .unwrap_err()
            } else {
                record_candidate_pair_checked(malformed.path(), &single, &|| {
                    Err("stopped".to_owned())
                })
                .unwrap_err()
            };
            assert!(
                matches!(err, SpeakerCandidatePairReviewCandidateError::Cancelled(ref msg) if msg == "stopped"),
                "expected Cancelled(\"stopped\") on malformed store, got {err:?}"
            );
            assert_eq!(writes.count(), 0);
            assert_eq!(fs::read(&path).unwrap(), b"{bad\n");
            assert!(aside_files(malformed.path()).is_empty());
        }

        // 2. Contended-lock cancellation maps hold_lock_checked interruption to Cancelled (not Lock).
        for is_batch in [true, false] {
            let contended = temporary_journal("cancel-contended");
            let path = review_candidates_path(contended.path());
            create_parent(&path).unwrap();
            fs::write(&path, b"{bad\n").unwrap();
            let _holder = hold_lock(&path, LockOptions::default()).unwrap();
            let root = contended.path().to_path_buf();
            let worker = std::thread::spawn(move || {
                let writes = WriteJsonlCountGuard::new();
                let calls = std::cell::Cell::new(0usize);
                let checkpoint = || {
                    let n = calls.get() + 1;
                    calls.set(n);
                    // Calls 1..=4 occur even on an uncontended acquisition; call 5 is
                    // reachable only on the retry loop after genuine lock contention.
                    if n >= 5 {
                        Err("stopped".to_owned())
                    } else {
                        Ok(())
                    }
                };
                let src = BTreeSet::from(["src-1".to_owned()]);
                let tgt = BTreeSet::from(["tgt-1".to_owned()]);
                let samples = Vec::new();
                let err = if is_batch {
                    let item = CandidatePairSuggestionRef {
                        source_anchors: &src,
                        target_anchors: &tgt,
                        similarity: 0.55,
                        source_intervals: 30,
                        target_intervals: 30,
                        source_samples: &samples,
                        target_samples: &samples,
                    };
                    record_candidate_pairs_batch_checked(&root, &[item], &checkpoint).unwrap_err()
                } else {
                    let item = CandidatePairSuggestion {
                        source_anchors: src,
                        target_anchors: tgt,
                        similarity: 0.55,
                        source_intervals: 30,
                        target_intervals: 30,
                        source_samples: Vec::new(),
                        target_samples: Vec::new(),
                    };
                    record_candidate_pair_checked(&root, &item, &checkpoint).unwrap_err()
                };
                (err, writes.count())
            });
            let (err, write_count) = worker.join().unwrap();
            assert!(
                matches!(err, SpeakerCandidatePairReviewCandidateError::Cancelled(ref msg) if msg == "stopped"),
                "contended cancellation must return Cancelled, got {err:?}"
            );
            assert_eq!(write_count, 0);
            assert_eq!(fs::read(&path).unwrap(), b"{bad\n");
            assert!(aside_files(contended.path()).is_empty());
        }

        // 3. Post-load cancellation: flip strictly after load_candidates returns on a dirty batch.
        let post_load = temporary_journal("cancel-post-load");
        let path = review_candidates_path(post_load.path());
        create_parent(&path).unwrap();
        let existing_key = candidate_key("existing-a", "existing-b");
        fs::write(
            &path,
            format!(
                "{{\"key\":{},\"status\":\"open\"}}\n{{bad\n",
                serde_json::to_string(&existing_key).unwrap()
            ),
        )
        .unwrap();
        let loaded_flag = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let hook_flag = loaded_flag.clone();
        let _post_load_hook = PostLoadHookGuard::install(move || {
            hook_flag.store(true, std::sync::atomic::Ordering::Release);
        });
        let writes = WriteJsonlCountGuard::new();
        let err = record_candidate_pairs_batch_checked(
            post_load.path(),
            std::slice::from_ref(&batch_item),
            &|| {
                if loaded_flag.load(std::sync::atomic::Ordering::Acquire) {
                    Err("stopped".to_owned())
                } else {
                    Ok(())
                }
            },
        )
        .unwrap_err();
        assert!(
            matches!(err, SpeakerCandidatePairReviewCandidateError::Cancelled(ref msg) if msg == "stopped"),
            "expected post-load Cancelled(\"stopped\"), got {err:?}"
        );
        assert!(
            loaded_flag.load(std::sync::atomic::Ordering::Acquire),
            "post-load hook must have proved load_candidates completed"
        );
        assert_eq!(writes.count(), 0);
        assert!(
            !aside_files(post_load.path()).is_empty(),
            "read_jsonl_durable should have quarantined damaged line before post-load cancel"
        );
        let persisted = load_candidates(post_load.path()).unwrap();
        assert_eq!(persisted.len(), 1);
        assert_eq!(persisted[0]["key"], existing_key);
    }

    #[test]
    fn malformed_jsonl_quarantines_aside_and_writes_batch_once() {
        let journal = temporary_journal("malformed-batch");
        let path = review_candidates_path(journal.path());
        create_parent(&path).unwrap();
        let keep_key = candidate_key("keep-a", "keep-b");
        fs::write(
            &path,
            format!(
                "{{\"key\":{},\"anchor_a\":\"keep-a\",\"anchor_b\":\"keep-b\",\"status\":\"open\"}}\n{{bad\n",
                serde_json::to_string(&keep_key).unwrap()
            ),
        )
        .unwrap();

        let s1 = BTreeSet::from(["new-1a".to_owned()]);
        let t1 = BTreeSet::from(["new-1b".to_owned()]);
        let s2 = BTreeSet::from(["new-2a".to_owned()]);
        let t2 = BTreeSet::from(["new-2b".to_owned()]);
        let samples = Vec::new();
        let batch = vec![
            CandidatePairSuggestionRef {
                source_anchors: &s1,
                target_anchors: &t1,
                similarity: 0.51,
                source_intervals: 30,
                target_intervals: 30,
                source_samples: &samples,
                target_samples: &samples,
            },
            CandidatePairSuggestionRef {
                source_anchors: &s2,
                target_anchors: &t2,
                similarity: 0.52,
                source_intervals: 30,
                target_intervals: 30,
                source_samples: &samples,
                target_samples: &samples,
            },
        ];

        let writes = WriteJsonlCountGuard::new();
        let outcome =
            record_candidate_pairs_batch_checked(journal.path(), &batch, &|| Ok(())).unwrap();
        assert_eq!(writes.count(), 1);
        assert_eq!(
            outcome,
            CandidatePairBatchOutcome {
                created: 2,
                updated: 0,
                suppressed: 0,
            }
        );
        assert_eq!(aside_files(journal.path()).len(), 1);
        let rows = load_candidates(journal.path()).unwrap();
        assert_eq!(rows.len(), 3);
        let keys: BTreeSet<&str> = rows
            .iter()
            .map(|row| row["key"].as_str().unwrap())
            .collect();
        assert!(keys.contains(keep_key.as_str()));
        assert!(keys.contains(candidate_key("new-1a", "new-1b").as_str()));
        assert!(keys.contains(candidate_key("new-2a", "new-2b").as_str()));
    }
}

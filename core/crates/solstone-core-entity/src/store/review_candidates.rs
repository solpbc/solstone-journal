// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Durable entity merge-review candidates.

pub(super) mod display;

use std::collections::{HashMap, HashSet};
use std::error::Error;
use std::fmt;
use std::path::Path;

use jiff::Timestamp;
use serde_json::{Map, Value};
use solstone_core_journal_io::AtomicWriteError;
use solstone_core_journal_io::AtomicWriteOptions;
use solstone_core_journal_io::LockError;
use solstone_core_journal_io::LockOptions;
use solstone_core_journal_io::hold_lock;
use solstone_core_journal_io::write_text;
use solstone_core_journal_io::{MalformedPolicy, read_jsonl};
use solstone_core_time::{Precision, utc_z};

use crate::{EntityTrustLockError, hold_entity_trust_lock};

use super::error::EntityStoreError;
use super::paths::review_candidates_path;

const DEFAULT_BASIS: &str = "name-variant";

/// Failure while recording a durable entity merge-review candidate.
#[derive(Debug)]
pub enum EntityReviewCandidateError {
    TrustLock(EntityTrustLockError),
    Store(EntityStoreError),
    Lock(LockError),
    Write(AtomicWriteError),
    RecordedMerge(String),
    NoActiveRecordedMerge,
    PublicationRefused(String),
}

impl EntityReviewCandidateError {
    pub const NO_ACTIVE_RECORD: &'static str =
        "journal.window.entities.response.candidate.record.missing";
}

impl fmt::Display for EntityReviewCandidateError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TrustLock(error) => error.fmt(formatter),
            Self::Store(error) => error.fmt(formatter),
            Self::Lock(error) => error.fmt(formatter),
            Self::Write(error) => error.fmt(formatter),
            Self::NoActiveRecordedMerge => {
                formatter.write_str(&solstone_core_window_catalog::text(
                    solstone_core_window_catalog::ENGLISH,
                    Self::NO_ACTIVE_RECORD,
                ))
            }
            Self::RecordedMerge(error) | Self::PublicationRefused(error) => {
                formatter.write_str(error)
            }
        }
    }
}

impl Error for EntityReviewCandidateError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::TrustLock(error) => Some(error),
            Self::Store(error) => Some(error),
            Self::Lock(error) => Some(error),
            Self::Write(error) => Some(error),
            Self::RecordedMerge(_) | Self::NoActiveRecordedMerge | Self::PublicationRefused(_) => {
                None
            }
        }
    }
}

/// Create or update one entity merge-review candidate.
#[allow(clippy::too_many_arguments)]
pub fn record_merge_candidate(
    journal_root: &Path,
    facet: &str,
    day: &str,
    source: &str,
    source_slug: &str,
    target: &str,
    target_slug: &str,
    evidence: &str,
    basis: Option<&str>,
    detections: Option<i64>,
    needs: Option<i64>,
) -> Result<(Value, bool), EntityReviewCandidateError> {
    record_merge_candidate_checked(
        journal_root,
        facet,
        day,
        source,
        source_slug,
        target,
        target_slug,
        evidence,
        basis,
        detections,
        needs,
        &|| Ok(()),
    )
}

#[allow(clippy::too_many_arguments)]
pub fn record_merge_candidate_checked(
    journal_root: &Path,
    facet: &str,
    day: &str,
    source: &str,
    source_slug: &str,
    target: &str,
    target_slug: &str,
    evidence: &str,
    basis: Option<&str>,
    detections: Option<i64>,
    needs: Option<i64>,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<(Value, bool), EntityReviewCandidateError> {
    record_evidence(
        journal_root,
        facet,
        day,
        source,
        source_slug,
        target,
        target_slug,
        evidence,
        basis,
        detections,
        needs,
        false,
        checkpoint,
    )
}

/// Only the cross-person reconciliation calls this constructor. The general
/// writer accepts arbitrary caller words, including an identical sentence.
pub(super) fn record_meeting_photo_candidate(
    root: &Path,
    facet: &str,
    day: &str,
    source: &str,
    source_slug: &str,
    target: &str,
    target_slug: &str,
) -> Result<(Value, bool), EntityReviewCandidateError> {
    let english = solstone_core_window_catalog::text(
        solstone_core_window_catalog::ENGLISH,
        display::FACE_MESSAGE,
    );
    record_evidence(
        root,
        facet,
        day,
        source,
        source_slug,
        target,
        target_slug,
        &english,
        Some(crate::faceprints::cross::MERGE_BASIS),
        None,
        None,
        true,
        &|| Ok(()),
    )
}

#[allow(clippy::too_many_arguments)]
fn record_evidence(
    journal_root: &Path,
    facet: &str,
    day: &str,
    source: &str,
    source_slug: &str,
    target: &str,
    target_slug: &str,
    evidence: &str,
    basis: Option<&str>,
    detections: Option<i64>,
    needs: Option<i64>,
    meeting_photos: bool,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<(Value, bool), EntityReviewCandidateError> {
    let _trust =
        hold_entity_trust_lock(journal_root).map_err(EntityReviewCandidateError::TrustLock)?;
    let census = super::census::scan_identity_census(journal_root)
        .map_err(EntityReviewCandidateError::Store)?;
    let key = candidate_key(facet, source_slug, target_slug);
    let basis = basis.unwrap_or(DEFAULT_BASIS);
    mutate_candidates_checked(
        journal_root,
        checkpoint,
        Some((&key, meeting_photos)),
        |rows| {
            let now = candidate_now_iso();
            if let Some(existing) = rows
                .iter_mut()
                .find(|row| candidate_key_for_row(row) == key)
            {
                let object = existing
                    .as_object_mut()
                    .expect("candidate reader returns objects");
                let evidence_value = object
                    .entry("evidence".to_owned())
                    .or_insert_with(|| Value::Object(Map::new()));
                let evidence_object = evidence_value
                    .as_object_mut()
                    .expect("candidate evidence is an object");
                evidence_object.insert("basis".to_owned(), Value::String(basis.to_owned()));
                evidence_object.insert("summary".to_owned(), Value::String(evidence.to_owned()));
                if let Some(detections) = detections {
                    evidence_object.insert("detection_count".to_owned(), Value::from(detections));
                }
                if let Some(needs) = needs {
                    evidence_object.insert("needs".to_owned(), Value::from(needs));
                }
                object.insert("last_surfaced".to_owned(), Value::String(day.to_owned()));
                object.insert("updated_at".to_owned(), Value::String(now.clone()));
                super::review_policy::apply_merge_candidate_review_policy(object, &census, &now);
                return Ok((existing.clone(), false));
            }

            let mut row = serde_json::json!({
                "facet": facet,
                "source": source,
                "source_slug": source_slug,
                "target": target,
                "target_slug": target_slug,
                "status": "open",
                "evidence": {
                    "basis": basis,
                    "summary": evidence,
                    "detection_count": detections,
                    "needs": needs,
                },
                "first_surfaced": day,
                "last_surfaced": day,
                "created_at": now,
                "updated_at": now,
            });
            super::review_policy::apply_merge_candidate_review_policy(
                row.as_object_mut().expect("candidate object"),
                &census,
                &now,
            );
            rows.push(row.clone());
            Ok((row, true))
        },
    )
}

/// Prepared proposal file; owner decisions are preserved in the after-image.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PreparedMergeProposals {
    pub before: Option<String>,
    pub after: String,
}

pub fn prepare_merge_proposals(
    root: &Path,
    proposals: &[Value],
) -> Result<PreparedMergeProposals, String> {
    let _trust = hold_entity_trust_lock(root).map_err(|e| e.to_string())?;
    let census = super::census::scan_identity_census(root).map_err(|e| e.to_string())?;
    let path = review_candidates_path(root).map_err(|e| e.to_string())?;
    let _lock = hold_lock(&path, LockOptions::default()).map_err(|e| e.to_string())?;
    let before = proposal_bytes(&path)?;
    let mut rows: Vec<Value> = before
        .as_deref()
        .unwrap_or_default()
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            serde_json::from_str(line).map_err(|e| format!("malformed merge candidate: {e}"))
        })
        .collect::<Result<_, _>>()?;
    if rows.iter().any(|row| !row.is_object()) {
        return Err("malformed merge candidate object".into());
    }
    let merges = super::retired::ConfirmedMerges::load(root)?;
    let dismissed = dismissed_canonical_pairs(&rows, &merges)?;
    let now = candidate_now_iso();
    for proposal in proposals {
        for key in [
            "facet",
            "source",
            "source_slug",
            "target",
            "target_slug",
            "day",
            "summary",
        ] {
            if proposal.get(key).and_then(Value::as_str).is_none() {
                return Err(format!("merge proposal missing {key}"));
            }
        }
        let source_slug = proposal["source_slug"].as_str().unwrap_or_default();
        let target_slug = proposal["target_slug"].as_str().unwrap_or_default();
        let Some(canonical) = merges.canonical_pair(source_slug, target_slug)? else {
            continue;
        };
        if dismissed.contains(&canonical) {
            continue;
        }
        let key = candidate_key_for_row(proposal);
        if let Some(existing) = rows
            .iter_mut()
            .find(|row| candidate_key_for_row(row) == key)
        {
            if matches!(
                existing.get("status").and_then(Value::as_str),
                Some("accepted" | "dismissed" | "resolved")
            ) {
                continue;
            }
            let object = existing.as_object_mut().ok_or("malformed candidate")?;
            object.insert("last_surfaced".into(), proposal["day"].clone());
            object.insert("updated_at".into(), Value::String(now.clone()));
            object.insert("evidence".into(), serde_json::json!({"basis":"name-variant", "summary":proposal["summary"], "detection_count":null, "needs":null}));
        } else {
            rows.push(serde_json::json!({
                "facet":proposal["facet"], "source":proposal["source"], "source_slug":proposal["source_slug"],
                "target":proposal["target"], "target_slug":proposal["target_slug"], "status":"open",
                "evidence":{"basis":"name-variant", "summary":proposal["summary"], "detection_count":null, "needs":null},
                "first_surfaced":proposal["day"], "last_surfaced":proposal["day"], "created_at":now, "updated_at":now,
            }));
        }
    }
    for row in rows.iter_mut().filter_map(Value::as_object_mut) {
        super::review_policy::apply_merge_candidate_review_policy(row, &census, &now);
    }
    let after = rows
        .iter()
        .map(|row| serde_json::to_string(row).expect("Value serializes") + "\n")
        .collect();
    Ok(PreparedMergeProposals { before, after })
}

fn proposal_bytes(path: &Path) -> Result<Option<String>, String> {
    solstone_core_journal_io::read_optional_text(path).map_err(|error| error.to_string())
}

pub fn publish_merge_proposals(
    root: &Path,
    batch: &PreparedMergeProposals,
    allow_before: bool,
    start: impl FnOnce() -> Result<(), String>,
    receipt: impl FnOnce() -> Result<(), String>,
) -> Result<(), crate::ReviewOwnerError> {
    use crate::{ReviewOwnerConflictKind, ReviewOwnerError};
    let _trust =
        hold_entity_trust_lock(root).map_err(|e| ReviewOwnerError::failed(e.to_string()))?;
    let path = review_candidates_path(root).map_err(|e| ReviewOwnerError::failed(e.to_string()))?;
    let _lock = hold_lock(&path, LockOptions::default())
        .map_err(|e| ReviewOwnerError::failed(e.to_string()))?;
    let current = proposal_bytes(&path).map_err(ReviewOwnerError::failed)?;
    if current.as_deref() != Some(batch.after.as_str()) {
        match rebase_merge_proposals(batch, current.as_deref()).map_err(ReviewOwnerError::failed)? {
            Rebase::Published => {}
            Rebase::Pending(bytes) if allow_before => {
                start().map_err(ReviewOwnerError::failed)?;
                let dir = display::directory(root);
                let previous = display::origins(dir.as_deref());
                write_text(&path, &bytes, AtomicWriteOptions { mode: Some(0o600) })
                    .map_err(|e| ReviewOwnerError::failed(e.to_string()))?;
                if !previous.is_empty()
                    && let Some(dir) = dir
                    && let Err(error) = display::write_prepared(
                        &dir,
                        &previous,
                        current.as_deref().unwrap_or_default(),
                        &bytes,
                    )
                {
                    log::warn!("merge candidate display receipt unavailable: {error}");
                }
            }
            Rebase::Pending(_) | Rebase::Conflict => {
                return Err(ReviewOwnerError::conflict_message(
                    ReviewOwnerConflictKind::MergeProposalsChanged,
                    solstone_core_cli_copy::MessageDetail::message(
                        "journal.cli.talent.daily.owner.merge.proposals.changed",
                        [],
                    ),
                ));
            }
        }
    }
    receipt().map_err(ReviewOwnerError::failed)
}

enum Rebase {
    Published,
    Pending(String),
    Conflict,
}

/// The candidate file is journal-wide, while a batch owns only the rows it
/// changes. Rows other facets wrote since preparation are kept as they are; the
/// batch conflicts only when one of its own rows moved.
fn rebase_merge_proposals(
    batch: &PreparedMergeProposals,
    current: Option<&str>,
) -> Result<Rebase, String> {
    let whole_file = || -> Result<Rebase, String> {
        Ok(if current == batch.before.as_deref() {
            Rebase::Pending(batch.after.clone())
        } else {
            Rebase::Conflict
        })
    };
    let (Some(before), Some(after), Some(current_rows)) = (
        keyed_lines(batch.before.as_deref())?,
        keyed_lines(Some(&batch.after))?,
        keyed_lines(current)?,
    ) else {
        return whole_file();
    };
    let before: HashMap<&str, &str> = before.iter().map(|(k, l)| (k.as_str(), *l)).collect();
    let after_keys: HashSet<&str> = after.iter().map(|(k, _)| k.as_str()).collect();
    if before.keys().any(|key| !after_keys.contains(key)) {
        return whole_file();
    }
    let changed: Vec<(&str, &str)> = after
        .iter()
        .map(|(k, l)| (k.as_str(), *l))
        .filter(|(key, line)| before.get(key) != Some(line))
        .collect();
    let now: HashMap<&str, &str> = current_rows.iter().map(|(k, l)| (k.as_str(), *l)).collect();
    if changed.iter().all(|(key, line)| now.get(key) == Some(line)) {
        return Ok(Rebase::Published);
    }
    if !changed
        .iter()
        .all(|(key, _)| now.get(key) == before.get(key))
    {
        return Ok(Rebase::Conflict);
    }
    let replacements: HashMap<&str, &str> = changed.iter().copied().collect();
    let mut bytes = String::new();
    for (key, line) in &current_rows {
        bytes.push_str(replacements.get(key.as_str()).unwrap_or(line));
        bytes.push('\n');
    }
    for (key, line) in &changed {
        if !now.contains_key(key) {
            bytes.push_str(line);
            bytes.push('\n');
        }
    }
    Ok(Rebase::Pending(bytes))
}

/// Candidate lines keyed by facet and pair; `None` when a key repeats.
fn keyed_lines(text: Option<&str>) -> Result<Option<Vec<(String, &str)>>, String> {
    let mut seen = HashSet::new();
    let mut rows = Vec::new();
    for line in text.unwrap_or_default().lines() {
        if line.trim().is_empty() {
            continue;
        }
        let row: Value =
            serde_json::from_str(line).map_err(|e| format!("malformed merge candidate: {e}"))?;
        if !row.is_object() {
            return Err("malformed merge candidate object".into());
        }
        let key = candidate_key_for_row(&row);
        if !seen.insert(key.clone()) {
            return Ok(None);
        }
        rows.push((key, line));
    }
    Ok(Some(rows))
}

/// The id of the merge that made `source_slug` part of `target_slug`, when
/// the record shows it still stands. `None` means no merge can be reused, and
/// the caller merges instead.
pub fn find_active_recorded_merge(
    journal_root: &Path,
    source_slug: &str,
    target_slug: &str,
) -> Result<Option<String>, EntityReviewCandidateError> {
    Ok(super::retired::standing_merge(journal_root, source_slug)
        .map_err(EntityReviewCandidateError::RecordedMerge)?
        .filter(|merge| merge.target == target_slug)
        .map(|merge| merge.merge_id))
}

/// Whether the record shows exactly this merge of `source_slug` into
/// `target_slug` still standing.
fn recorded_merge_matches(
    journal_root: &Path,
    source_slug: &str,
    target_slug: &str,
    merge_id: &str,
) -> Result<bool, EntityReviewCandidateError> {
    Ok(super::retired::standing_merge(journal_root, source_slug)
        .map_err(EntityReviewCandidateError::RecordedMerge)?
        .is_some_and(|merge| merge.target == target_slug && merge.merge_id == merge_id))
}

/// The merge to accept a suggestion for `source_slug` into `target_slug`
/// against, when that pair was already merged elsewhere: the merge the record
/// holds as standing, after settling a merge that stopped partway. `None`
/// while the source is live or when no merge of the pair stands, and then the
/// caller commits the merge itself.
pub fn standing_merge_for_suggestion(
    journal_root: &Path,
    source_slug: &str,
    target_slug: &str,
) -> Result<Option<String>, EntityReviewCandidateError> {
    {
        let _trust =
            hold_entity_trust_lock(journal_root).map_err(EntityReviewCandidateError::TrustLock)?;
        super::merge_rollback::recover_interrupted_entity_merge(journal_root)
            .map_err(EntityReviewCandidateError::RecordedMerge)?;
    }
    // A merge stands only while no folder holds an entity answering to the
    // source's id, whatever the folder is named.
    find_active_recorded_merge(journal_root, source_slug, target_slug)
}

/// Reconcile every open suggestion whose source identity was merged by
/// `merge_id`, which the record must hold as standing for the pair.
pub fn accept_merge_candidate(
    journal_root: &Path,
    facet: &str,
    source_slug: &str,
    target_slug: &str,
    merge_id: &str,
) -> Result<Option<Value>, EntityReviewCandidateError> {
    let _trust =
        hold_entity_trust_lock(journal_root).map_err(EntityReviewCandidateError::TrustLock)?;
    // A merge that stopped partway may have written its record entry; settle
    // it first, so a merge that is rolled back is never taken as standing.
    super::merge_rollback::recover_interrupted_entity_merge(journal_root)
        .map_err(EntityReviewCandidateError::RecordedMerge)?;
    if !recorded_merge_matches(journal_root, source_slug, target_slug, merge_id)? {
        return Err(EntityReviewCandidateError::NoActiveRecordedMerge);
    }
    let key = candidate_key(facet, source_slug, target_slug);
    mutate_candidates(journal_root, |rows| {
        if !rows.iter().any(|row| candidate_key_for_row(row) == key) {
            return Ok(None);
        }
        let now = candidate_now_iso();
        for row in rows.iter_mut() {
            if row.get("status").and_then(Value::as_str) != Some("open") {
                continue;
            }
            let source = row.get("source_slug").and_then(Value::as_str);
            let target = row.get("target_slug").and_then(Value::as_str);
            let same_pair = source == Some(source_slug) && target == Some(target_slug);
            if !same_pair && source != Some(source_slug) && target != Some(source_slug) {
                continue;
            }
            let object = row
                .as_object_mut()
                .expect("candidate reader returns objects");
            object.insert("updated_at".to_owned(), Value::String(now.clone()));
            if same_pair {
                object.insert("status".to_owned(), Value::String("accepted".to_owned()));
                object.insert("merge_id".to_owned(), Value::String(merge_id.to_owned()));
            } else {
                object.insert("status".to_owned(), Value::String("resolved".to_owned()));
                object.insert(
                    "resolved_by_merge_id".to_owned(),
                    Value::String(merge_id.to_owned()),
                );
            }
        }
        Ok(rows
            .iter()
            .find(|row| candidate_key_for_row(row) == key)
            .cloned())
    })
}

/// Mark one entity merge-review candidate dismissed, when it exists.
pub fn dismiss_merge_candidate(
    journal_root: &Path,
    facet: &str,
    source_slug: &str,
    target_slug: &str,
) -> Result<Option<Value>, EntityReviewCandidateError> {
    let _trust =
        hold_entity_trust_lock(journal_root).map_err(EntityReviewCandidateError::TrustLock)?;
    let key = candidate_key(facet, source_slug, target_slug);
    mutate_candidates(journal_root, |rows| {
        let Some(existing) = rows
            .iter_mut()
            .find(|row| candidate_key_for_row(row) == key)
        else {
            return Ok(None);
        };
        let dismissed_detection_count = existing
            .get("evidence")
            .and_then(Value::as_object)
            .and_then(|evidence| evidence.get("detection_count"))
            .cloned()
            .unwrap_or(Value::Null);
        let object = existing
            .as_object_mut()
            .expect("candidate reader returns objects");
        object.insert("status".to_owned(), Value::String("dismissed".to_owned()));
        object.insert(
            "dismissed_detection_count".to_owned(),
            dismissed_detection_count,
        );
        object.insert("updated_at".to_owned(), Value::String(candidate_now_iso()));
        Ok(Some(existing.clone()))
    })
}

/// Remove every open suggestion that names `entity_id` on either side, as the
/// entity leaves the journal. Owner answers (dismissed, accepted) and resolved
/// rows stay; nothing is marked resolved, so a later discovery can suggest the
/// pair again once the entity is back. Returns how many rows went.
pub fn remove_open_merge_candidates_for(
    journal_root: &Path,
    entity_id: &str,
) -> Result<usize, EntityReviewCandidateError> {
    let _trust =
        hold_entity_trust_lock(journal_root).map_err(EntityReviewCandidateError::TrustLock)?;
    let names = |row: &Value| {
        row.get("status").and_then(Value::as_str).unwrap_or("open") == "open"
            && [row.get("source_slug"), row.get("target_slug")]
                .iter()
                .any(|side| side.and_then(Value::as_str) == Some(entity_id))
    };
    // Nothing to remove leaves the file as it is, and absent when it is.
    if !load_merge_candidates_strict(journal_root)
        .map_err(EntityReviewCandidateError::Store)?
        .iter()
        .any(names)
    {
        return Ok(0);
    }
    mutate_candidates(journal_root, |rows| {
        let before = rows.len();
        rows.retain(|row| !names(row));
        Ok(before - rows.len())
    })
}

/// One duplicate pair a deterministic pass found between two saved entities.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscoveredMergeCandidate {
    /// A facet one of the two entities is attached to.
    pub facet: String,
    pub source: String,
    pub source_slug: String,
    pub target: String,
    pub target_slug: String,
    /// Why the pair was found (`name-variant`, `same-email`, `shared-alias`).
    pub basis: String,
    /// The shared value that formed the pair, as the journal holds it.
    pub summary: String,
}

/// Record discovered pairs as open suggestions. A pair that already has a row
/// in any facet, in either direction and with any status, is left alone, so an
/// owner's answer is never reopened and a standing suggestion is never
/// repeated. Returns how many rows were added.
pub fn record_discovered_merge_candidates(
    journal_root: &Path,
    day: &str,
    discovered: &[DiscoveredMergeCandidate],
) -> Result<usize, EntityReviewCandidateError> {
    if discovered.is_empty() {
        return Ok(0);
    }
    let _trust =
        hold_entity_trust_lock(journal_root).map_err(EntityReviewCandidateError::TrustLock)?;
    let pair = |a: &str, b: &str| {
        if a <= b {
            (a.to_owned(), b.to_owned())
        } else {
            (b.to_owned(), a.to_owned())
        }
    };
    let known = |rows: &[Value]| {
        rows.iter()
            .map(|row| {
                pair(
                    row.get("source_slug")
                        .and_then(Value::as_str)
                        .unwrap_or_default(),
                    row.get("target_slug")
                        .and_then(Value::as_str)
                        .unwrap_or_default(),
                )
            })
            .collect::<HashSet<_>>()
    };
    let merges = super::retired::ConfirmedMerges::load(journal_root)
        .map_err(EntityReviewCandidateError::RecordedMerge)?;
    let current_rows =
        load_merge_candidates_strict(journal_root).map_err(EntityReviewCandidateError::Store)?;
    let existing = known(&current_rows);
    let dismissed = dismissed_canonical_pairs(&current_rows, &merges)
        .map_err(EntityReviewCandidateError::RecordedMerge)?;
    let mut any_new = false;
    for found in discovered {
        if found.source_slug == found.target_slug
            || existing.contains(&pair(&found.source_slug, &found.target_slug))
        {
            continue;
        }
        let Some(canonical) = merges
            .canonical_pair(&found.source_slug, &found.target_slug)
            .map_err(EntityReviewCandidateError::RecordedMerge)?
        else {
            continue;
        };
        if !dismissed.contains(&canonical) {
            any_new = true;
            break;
        }
    }
    if !any_new {
        return Ok(0);
    }
    let census = super::census::scan_identity_census(journal_root)
        .map_err(EntityReviewCandidateError::Store)?;
    mutate_candidates(journal_root, |rows| {
        let mut seen = known(rows);
        let dismissed = dismissed_canonical_pairs(rows, &merges)
            .map_err(EntityReviewCandidateError::RecordedMerge)?;
        let now = candidate_now_iso();
        let mut added = 0;
        for found in discovered {
            if found.source_slug == found.target_slug {
                continue;
            }
            let Some(canonical) = merges
                .canonical_pair(&found.source_slug, &found.target_slug)
                .map_err(EntityReviewCandidateError::RecordedMerge)?
            else {
                continue;
            };
            if dismissed.contains(&canonical)
                || !seen.insert(pair(&found.source_slug, &found.target_slug))
            {
                continue;
            }
            let mut row = serde_json::json!({
                "facet": found.facet,
                "source": found.source,
                "source_slug": found.source_slug,
                "target": found.target,
                "target_slug": found.target_slug,
                "status": "open",
                "evidence": {
                    "basis": found.basis,
                    "summary": found.summary,
                    "detection_count": null,
                    "needs": null,
                },
                "first_surfaced": day,
                "last_surfaced": day,
                "created_at": now,
                "updated_at": now,
            });
            super::review_policy::apply_merge_candidate_review_policy(
                row.as_object_mut().expect("candidate object"),
                &census,
                &now,
            );
            rows.push(row);
            added += 1;
        }
        Ok(added)
    })
}

/// Load durable entity merge-review candidates, optionally filtered by facet and status.
pub fn load_merge_candidates(
    journal_root: &Path,
    facet: Option<&str>,
    status: Option<&str>,
) -> Result<Vec<Value>, EntityStoreError> {
    let path = review_candidates_path(journal_root)?;
    let result = read_candidate_rows(&path, MalformedPolicy::Skip)?;
    Ok(result
        .into_iter()
        .filter(|row| {
            facet.is_none_or(|facet| row.get("facet").and_then(Value::as_str) == Some(facet))
        })
        .filter(|row| {
            status.is_none_or(|status| row.get("status").and_then(Value::as_str) == Some(status))
        })
        .collect())
}

/// Owner presentation of the candidate list. The raw store, command and machine
/// routes continue to return the original evidence summary.
pub fn load_merge_candidates_for_display(
    root: &Path,
    facet: Option<&str>,
    status: Option<&str>,
    locale: &str,
) -> Result<Vec<Value>, EntityStoreError> {
    if locale == solstone_core_window_catalog::ENGLISH {
        return load_merge_candidates(root, facet, status);
    }
    let dir = display::directory(root);
    let receipt = dir.as_deref().and_then(display::read);
    let mut rows = load_merge_candidates(root, facet, status)?;
    if let Some((version, origins)) = receipt
        && dir.as_deref().and_then(display::version) == Some(version)
    {
        display::project(&mut rows, &origins, locale);
    }
    Ok(rows)
}

/// A write admission must distinguish a missing owner answer from damaged rows.
pub fn load_merge_candidates_strict(journal_root: &Path) -> Result<Vec<Value>, EntityStoreError> {
    read_candidate_rows(
        &review_candidates_path(journal_root)?,
        MalformedPolicy::Raise,
    )
}

pub(crate) fn mutate_candidates<T>(
    journal_root: &Path,
    mutate: impl FnOnce(&mut Vec<Value>) -> Result<T, EntityReviewCandidateError>,
) -> Result<T, EntityReviewCandidateError> {
    mutate_candidates_checked(journal_root, &|| Ok(()), None, mutate)
}

fn mutate_candidates_checked<T>(
    journal_root: &Path,
    checkpoint: &dyn Fn() -> Result<(), String>,
    authored: Option<(&str, bool)>,
    mutate: impl FnOnce(&mut Vec<Value>) -> Result<T, EntityReviewCandidateError>,
) -> Result<T, EntityReviewCandidateError> {
    let path = review_candidates_path(journal_root).map_err(EntityReviewCandidateError::Store)?;
    let _lock = hold_lock(
        &path,
        LockOptions {
            mode: Some(0o600),
            ..LockOptions::default()
        },
    )
    .map_err(EntityReviewCandidateError::Lock)?;
    let mut rows = read_candidate_rows(&path, MalformedPolicy::Raise)
        .map_err(EntityReviewCandidateError::Store)?;
    checkpoint().map_err(EntityReviewCandidateError::PublicationRefused)?;
    let dir = display::directory(journal_root);
    let previous = display::origins(dir.as_deref());
    let result = mutate(&mut rows)?;
    let contents = rows
        .iter()
        .map(|row| serde_json::to_string(row).expect("value serializes") + "\n")
        .collect::<String>();
    checkpoint().map_err(EntityReviewCandidateError::PublicationRefused)?;
    write_text(&path, &contents, AtomicWriteOptions { mode: Some(0o600) })
        .map_err(EntityReviewCandidateError::Write)?;
    if let Some(dir) = dir
        && let Err(error) = display::write(&dir, &previous, &rows, authored)
    {
        log::warn!("merge candidate display receipt unavailable: {error}");
    }
    Ok(result)
}

fn read_candidate_rows(
    path: &Path,
    policy: MalformedPolicy,
) -> Result<Vec<Value>, EntityStoreError> {
    let rows = read_jsonl::<Map<String, Value>>(path, Vec::new(), policy)?;
    for row in &rows {
        if let Some(review) = row.get("review") {
            let valid = review
                .as_object()
                .ok_or("review must be an object")
                .and_then(|review| super::review_policy::validate_review_object(review, true));
            if let Err(detail) = valid {
                return Err(solstone_core_journal_io::ReadError::Io {
                    path: path.to_owned(),
                    source: std::io::Error::new(std::io::ErrorKind::InvalidData, detail),
                }
                .into());
            }
        }
    }
    Ok(rows.into_iter().map(Value::Object).collect())
}

fn candidate_key(facet: &str, source_slug: &str, target_slug: &str) -> String {
    format!("{facet}|{source_slug}|{target_slug}")
}

fn dismissed_canonical_pairs(
    rows: &[Value],
    merges: &super::retired::ConfirmedMerges,
) -> Result<HashSet<(String, String)>, String> {
    let mut dismissed = HashSet::new();
    for row in rows {
        if row.get("status").and_then(Value::as_str) != Some("dismissed") {
            continue;
        }
        let (Some(source), Some(target)) = (
            row.get("source_slug")
                .and_then(Value::as_str)
                .filter(|value| !value.is_empty()),
            row.get("target_slug")
                .and_then(Value::as_str)
                .filter(|value| !value.is_empty()),
        ) else {
            continue;
        };
        if let Some(pair) = merges.canonical_pair(source, target)? {
            dismissed.insert(pair);
        }
    }
    Ok(dismissed)
}

fn candidate_key_for_row(row: &Value) -> String {
    candidate_key(
        row.get("facet").and_then(Value::as_str).unwrap_or_default(),
        row.get("source_slug")
            .and_then(Value::as_str)
            .unwrap_or_default(),
        row.get("target_slug")
            .and_then(Value::as_str)
            .unwrap_or_default(),
    )
}

fn candidate_now_iso() -> String {
    utc_z(Timestamp::now(), Precision::Secs)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntityMergeOpenClass {
    Open,
    SuppressedOpen,
    Other,
}

pub fn entity_merge_open_class(row: &Value) -> EntityMergeOpenClass {
    let status = row.get("status").and_then(Value::as_str).unwrap_or("open");
    let suppressed = row
        .get("review")
        .and_then(Value::as_object)
        .and_then(|r| r.get("suppression"))
        .is_some_and(|s| !s.is_null());
    if status == "open" {
        if suppressed {
            EntityMergeOpenClass::SuppressedOpen
        } else {
            EntityMergeOpenClass::Open
        }
    } else {
        EntityMergeOpenClass::Other
    }
}

pub fn json_i64(value: Option<&Value>) -> i64 {
    value
        .and_then(Value::as_i64)
        .or_else(|| {
            value
                .and_then(Value::as_str)
                .and_then(|value| value.parse().ok())
        })
        .unwrap_or_default()
}

pub fn entity_merge_row_key(facet: &str, source_slug: &str, target_slug: &str) -> String {
    format!("{facet}|{source_slug}|{target_slug}")
}

pub fn cmp_composite_then_key(
    left_composite: f64,
    left_key: &str,
    right_composite: f64,
    right_key: &str,
) -> std::cmp::Ordering {
    right_composite
        .total_cmp(&left_composite)
        .then_with(|| left_key.cmp(right_key))
}

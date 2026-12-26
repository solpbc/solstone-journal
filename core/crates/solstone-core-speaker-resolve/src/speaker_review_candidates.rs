// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Durable speaker name-variant review candidates.

use std::fs;
use std::path::{Path, PathBuf};

use jiff::Timestamp;
use serde_json::Value;
use solstone_core_entity::{ConfirmedMerges, EntityTrustLockError, hold_entity_trust_lock};
use solstone_core_journal_io::durability::{ArtifactId, read_jsonl_durable};
use solstone_core_journal_io::{
    AtomicWriteError, AtomicWriteOptions, LockError, LockOptions, ReadError, hold_lock,
    hold_or_reuse_lock, write_jsonl,
};
use solstone_core_time::{Precision, utc_z};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SpeakerReviewCandidateError {
    #[error("speaker review candidate entity trust lock: {0}")]
    Trust(#[from] EntityTrustLockError),
    #[error("speaker review candidates directory failed at {path}: {source}")]
    Directory {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("speaker review candidates read failed: {0}")]
    Read(#[from] ReadError),
    #[error("speaker review candidates lock failed: {0}")]
    Lock(#[from] LockError),
    #[error("speaker review candidates write failed: {0}")]
    Write(#[from] AtomicWriteError),
    #[error("invalid speaker review candidate: {0}")]
    InvalidRow(&'static str),
    #[error("speaker keep-separate read failed: {0}")]
    KeepSeparate(#[from] crate::keep_separate::KeepSeparateError),
    #[error("speaker review merge history failed: {0}")]
    MergeHistory(String),
    #[error("{0}")]
    Cancelled(String),
}

/// Load name-variant review candidates, skipping malformed JSONL rows.
pub fn load_candidates(journal_root: &Path) -> Result<Vec<Value>, SpeakerReviewCandidateError> {
    let path = review_candidates_path(journal_root);
    let result =
        read_jsonl_durable::<Value>(ArtifactId::SpeakerReviewCandidates, &path).map_err(|e| {
            ReadError::Io {
                path: path.clone(),
                source: e,
            }
        })?;
    Ok(result
        .records
        .into_iter()
        .filter(Value::is_object)
        .collect())
}

/// Read without repair when checking an owner's answer before another write.
pub fn load_candidates_strict(
    journal_root: &Path,
) -> Result<Vec<Value>, SpeakerReviewCandidateError> {
    let rows = solstone_core_journal_io::read_jsonl::<serde_json::Map<String, Value>>(
        &review_candidates_path(journal_root),
        Vec::new(),
        solstone_core_journal_io::MalformedPolicy::Raise,
    )?;
    Ok(rows.into_iter().map(Value::Object).collect())
}

/// Record a detected name variant without reopening an accepted or dismissed pair.
pub fn record_name_variant_candidate(
    journal_root: &Path,
    candidate: &crate::name_variant_scan::NameVariantCandidate,
) -> Result<(Value, bool, bool), SpeakerReviewCandidateError> {
    record_name_variant_candidate_checked(journal_root, candidate, &|| Ok(()))
}

pub fn record_name_variant_candidate_checked(
    journal_root: &Path,
    candidate: &crate::name_variant_scan::NameVariantCandidate,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<(Value, bool, bool), SpeakerReviewCandidateError> {
    let _trust = hold_entity_trust_lock(journal_root)?;
    let path = review_candidates_path(journal_root);
    create_parent(&path)?;
    let _lock = hold_lock(&path, LockOptions::default())?;
    let merges =
        ConfirmedMerges::load(journal_root).map_err(SpeakerReviewCandidateError::MergeHistory)?;
    let _ = merges
        .canonical_pair(&candidate.source_id, &candidate.target_id)
        .map_err(SpeakerReviewCandidateError::MergeHistory)?;
    let mut rows = load_candidates(journal_root)?;
    if rows.iter().any(|row| !row.is_object()) {
        return Err(SpeakerReviewCandidateError::InvalidRow(
            "expected JSON objects",
        ));
    }
    let literal_terminal = find_candidate(&mut rows, &candidate.source_id, &candidate.target_id)
        .is_some_and(|existing| {
            matches!(
                existing.get("status").and_then(Value::as_str),
                Some("accepted" | "dismissed")
            )
        });
    if !literal_terminal {
        let mut cycle_error: Option<String> = None;
        for row in &rows {
            if row.get("status").and_then(Value::as_str) != Some("dismissed") {
                continue;
            }
            let (Some(source), Some(target)) = (
                row.get("source_id")
                    .and_then(Value::as_str)
                    .filter(|value| !value.is_empty()),
                row.get("target_id")
                    .and_then(Value::as_str)
                    .filter(|value| !value.is_empty()),
            ) else {
                continue;
            };
            match merges.pairs_match(&candidate.source_id, &candidate.target_id, source, target) {
                Ok(true) => return Ok((row.clone(), false, false)),
                Ok(false) => {}
                Err(error) => {
                    cycle_error.get_or_insert(error);
                }
            }
        }
        if let Some(error) = cycle_error {
            return Err(SpeakerReviewCandidateError::MergeHistory(error));
        }
    }
    let existing = find_candidate(&mut rows, &candidate.source_id, &candidate.target_id);
    let created = existing.is_none();
    let mut row = existing.cloned().unwrap_or_else(|| serde_json::json!({}));
    let mut evidence = row
        .get("evidence")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let count = evidence
        .get("detection_count")
        .and_then(Value::as_i64)
        .unwrap_or(0)
        .checked_add(1)
        .ok_or(SpeakerReviewCandidateError::InvalidRow(
            "detection count overflow",
        ))?;
    let mut suppressed_now = false;
    let mut assertion_cycle_error: Option<String> = None;
    for assertion in crate::keep_separate::fold_assertions(journal_root)?.into_values() {
        match merges.pairs_match(
            &candidate.source_id,
            &candidate.target_id,
            &assertion.entity_id_a,
            &assertion.entity_id_b,
        ) {
            Ok(true) => {
                if assertion
                    .sources
                    .iter()
                    .any(|source| count <= source.detection_count)
                {
                    suppressed_now = true;
                }
            }
            Ok(false) => {}
            Err(error) => {
                assertion_cycle_error.get_or_insert(error);
            }
        }
    }
    if !suppressed_now && let Some(error) = assertion_cycle_error {
        return Err(SpeakerReviewCandidateError::MergeHistory(error));
    }
    let now = now_iso();
    evidence.extend(serde_json::json!({
        "basis": "speaker-name-variant",
        "summary": format!("{} and {} have matching speaker voiceprints (similarity {:.4}).", candidate.source_label, candidate.target_label, candidate.similarity),
        "similarity": candidate.similarity,
        "detection_count": count,
        "readiness": candidate.readiness,
    }).as_object().expect("object literal").clone());
    let object = row.as_object_mut().expect("validated object");
    object.extend(
        serde_json::json!({
            "source_id": candidate.source_id, "source_label": candidate.source_label,
            "target_id": candidate.target_id, "target_label": candidate.target_label,
            "similarity": candidate.similarity, "readiness": candidate.readiness,
            "evidence": evidence, "last_surfaced": now, "updated_at": now,
        })
        .as_object()
        .expect("object literal")
        .clone(),
    );
    if created {
        object.insert("first_surfaced".into(), Value::String(now.clone()));
        object.insert("created_at".into(), Value::String(now));
        object.insert("status".into(), Value::String("open".into()));
    }
    let terminal = matches!(
        object.get("status").and_then(Value::as_str),
        Some("accepted" | "dismissed")
    );
    let suppressed = suppressed_now && !terminal;
    if !terminal {
        if suppressed {
            object.insert("status".into(), Value::String("suppressed".into()));
            object.insert("suppressed_by_keep_separate".into(), Value::Bool(true));
            object.insert("suppressed_detection_count".into(), Value::from(count));
        } else if object.get("suppressed_by_keep_separate") == Some(&Value::Bool(true)) {
            object.insert("status".into(), Value::String("open".into()));
            object.remove("suppressed_by_keep_separate");
            object.remove("suppressed_detection_count");
        }
    }
    if let Some(existing) = find_candidate(&mut rows, &candidate.source_id, &candidate.target_id) {
        *existing = row.clone();
    } else {
        rows.push(row.clone());
    }
    checkpoint().map_err(SpeakerReviewCandidateError::Cancelled)?;
    write_jsonl(&path, rows, AtomicWriteOptions::default())?;
    Ok((row, created, suppressed))
}

/// Mark one name-variant review candidate accepted when it exists.
pub fn accept_candidate(
    journal_root: &Path,
    id_a: &str,
    id_b: &str,
    merge_id: Option<&str>,
) -> Result<Option<Value>, SpeakerReviewCandidateError> {
    mutate_candidates(journal_root, |rows| {
        let existing = find_candidate(rows, id_a, id_b)?;
        let object = existing
            .as_object_mut()
            .expect("candidate reader returns JSON objects");
        object.insert("status".to_owned(), Value::String("accepted".to_owned()));
        if let Some(merge_id) = merge_id.filter(|value| !value.is_empty()) {
            object.insert("merge_id".to_owned(), Value::String(merge_id.to_owned()));
        }
        object.insert("updated_at".to_owned(), Value::String(now_iso()));
        Some(existing.clone())
    })
}

/// Mark one name-variant review candidate dismissed when it exists.
pub fn dismiss_candidate(
    journal_root: &Path,
    id_a: &str,
    id_b: &str,
) -> Result<Option<Value>, SpeakerReviewCandidateError> {
    mutate_candidates(journal_root, |rows| {
        let existing = find_candidate(rows, id_a, id_b)?;
        let dismissed_detection_count = existing
            .get("evidence")
            .and_then(Value::as_object)
            .and_then(|evidence| evidence.get("detection_count"))
            .cloned()
            .unwrap_or(Value::Null);
        let object = existing
            .as_object_mut()
            .expect("candidate reader returns JSON objects");
        object.insert("status".to_owned(), Value::String("dismissed".to_owned()));
        object.insert(
            "dismissed_detection_count".to_owned(),
            dismissed_detection_count,
        );
        object.insert("updated_at".to_owned(), Value::String(now_iso()));
        Some(existing.clone())
    })
}

/// Remove only `"open"` review candidates referencing `entity_id`, preserving
/// `"dismissed"`, `"accepted"`, and `"suppressed"` decisions.
///
/// Leaves an absent file absent so trashing an entity never creates
/// `speakers/review-candidates.jsonl`.
pub fn remove_open_candidates_for_entity(
    journal_root: &Path,
    entity_id: &str,
) -> Result<usize, SpeakerReviewCandidateError> {
    let _trust = hold_entity_trust_lock(journal_root)?;
    let path = review_candidates_path(journal_root);
    if !path.exists() {
        return Ok(0);
    }
    let _lock = hold_or_reuse_lock(&path, LockOptions::default())?;
    let mut rows = load_candidates(journal_root)?;
    let names = |row: &Value| {
        row.get("status").and_then(Value::as_str).unwrap_or("open") == "open"
            && [row.get("source_id"), row.get("target_id")]
                .iter()
                .any(|side| side.and_then(Value::as_str) == Some(entity_id))
    };
    let before = rows.len();
    rows.retain(|row| !names(row));
    let removed = before - rows.len();
    if removed > 0 {
        write_jsonl(&path, rows, AtomicWriteOptions::default())?;
    }
    Ok(removed)
}

fn mutate_candidates<T>(
    journal_root: &Path,
    mutate: impl FnOnce(&mut [Value]) -> T,
) -> Result<T, SpeakerReviewCandidateError> {
    let _trust = hold_entity_trust_lock(journal_root)?;
    let path = review_candidates_path(journal_root);
    create_parent(&path)?;
    let _lock = hold_lock(&path, LockOptions::default())?;
    let mut rows = load_candidates(journal_root)?;
    let result = mutate(&mut rows);
    write_jsonl(&path, rows, AtomicWriteOptions::default())?;
    Ok(result)
}

fn find_candidate<'a>(rows: &'a mut [Value], id_a: &str, id_b: &str) -> Option<&'a mut Value> {
    let target = candidate_key(id_a, id_b);
    rows.iter_mut().find(|row| {
        candidate_key(
            row.get("source_id")
                .and_then(Value::as_str)
                .unwrap_or_default(),
            row.get("target_id")
                .and_then(Value::as_str)
                .unwrap_or_default(),
        ) == target
    })
}

fn candidate_key(id_a: &str, id_b: &str) -> String {
    let (left, right) = if id_a <= id_b {
        (id_a, id_b)
    } else {
        (id_b, id_a)
    };
    format!("{left}|{right}")
}

fn review_candidates_path(journal_root: &Path) -> PathBuf {
    journal_root.join("speakers/review-candidates.jsonl")
}

fn create_parent(path: &Path) -> Result<(), SpeakerReviewCandidateError> {
    let Some(parent) = path.parent() else {
        return Ok(());
    };
    fs::create_dir_all(parent).map_err(|source| SpeakerReviewCandidateError::Directory {
        path: parent.to_owned(),
        source,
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
            .prefix(&format!("solstone-speaker-review-{name}-"))
            .tempdir_in("/var/tmp")
            .unwrap()
    }

    fn detection() -> crate::name_variant_scan::NameVariantCandidate {
        crate::name_variant_scan::NameVariantCandidate {
            source_id: "alice".into(),
            source_label: "Alice".into(),
            target_id: "alicia".into(),
            target_label: "Alicia".into(),
            similarity: 0.97,
            readiness: "ready".into(),
        }
    }

    #[test]
    fn recording_updates_one_symmetric_pair_and_preserves_extra_evidence() {
        let journal = temporary_journal("record");
        let (first, created, suppressed) =
            record_name_variant_candidate(journal.path(), &detection()).unwrap();
        assert!(created && !suppressed);
        assert_eq!(first["evidence"]["detection_count"], 1);
        let mut stored = first.clone();
        stored["evidence"]["retained"] = json!("original");
        write_jsonl(
            review_candidates_path(journal.path()),
            vec![stored],
            AtomicWriteOptions::default(),
        )
        .unwrap();
        let mut reverse = detection();
        std::mem::swap(&mut reverse.source_id, &mut reverse.target_id);
        std::mem::swap(&mut reverse.source_label, &mut reverse.target_label);
        let (second, created, suppressed) =
            record_name_variant_candidate(journal.path(), &reverse).unwrap();
        assert!(!created && !suppressed);
        assert_eq!(second["evidence"]["detection_count"], 2);
        assert_eq!(second["evidence"]["retained"], "original");
        assert_eq!(second["first_surfaced"], first["first_surfaced"]);
        assert_eq!(second["created_at"], first["created_at"]);
        assert_eq!(load_candidates(journal.path()).unwrap().len(), 1);
    }

    #[test]
    fn writers_holding_the_store_lock_heal_and_append_without_waiting_on_themselves() {
        let journal = temporary_journal("held-lock");
        let path = review_candidates_path(journal.path());
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, b"{\"source_id\":\"x\"}\n{cut\n").unwrap();
        // The record holds the store's lock and reads through the healing reader.
        let (_, created, _) = record_name_variant_candidate(journal.path(), &detection()).unwrap();
        assert!(created);
        assert_eq!(load_candidates(journal.path()).unwrap().len(), 2);
        // Keep-separate holds its log's lock and appends to it.
        crate::keep_separate::record_keep_separate_assertion(
            journal.path(),
            "alice",
            "alicia",
            "review",
            Some("operation"),
            1,
        )
        .unwrap();
        let removed = crate::keep_separate::remove_operation_sources(
            journal.path(),
            "operation",
            &[crate::keep_separate::pair_key("alice", "alicia")],
        )
        .unwrap();
        assert_eq!(removed, 1);
    }

    #[test]
    fn keep_separate_watermark_expires_but_owner_terminal_choices_never_reopen() {
        let journal = temporary_journal("suppression");
        crate::keep_separate::record_keep_separate_assertion(
            journal.path(),
            "alice",
            "alicia",
            "review",
            None,
            1,
        )
        .unwrap();
        let (first, _, suppressed) =
            record_name_variant_candidate(journal.path(), &detection()).unwrap();
        assert!(suppressed);
        assert_eq!(first["status"], "suppressed");
        let (second, _, suppressed) =
            record_name_variant_candidate(journal.path(), &detection()).unwrap();
        assert!(!suppressed);
        assert_eq!(second["status"], "open");
        assert!(second.get("suppressed_by_keep_separate").is_none());
        dismiss_candidate(journal.path(), "alice", "alicia").unwrap();
        assert_eq!(
            record_name_variant_candidate(journal.path(), &detection())
                .unwrap()
                .0["status"],
            "dismissed"
        );
        accept_candidate(journal.path(), "alice", "alicia", Some("merge-1")).unwrap();
        crate::keep_separate::record_keep_separate_assertion(
            journal.path(),
            "alice",
            "alicia",
            "review",
            None,
            99,
        )
        .unwrap();
        let (accepted, _, suppressed) =
            record_name_variant_candidate(journal.path(), &detection()).unwrap();
        assert!(!suppressed);
        assert_eq!(accepted["status"], "accepted");
        assert_eq!(accepted["merge_id"], "merge-1");
    }

    #[test]
    fn concurrent_recorders_keep_every_detection_in_one_pair() {
        let journal = temporary_journal("concurrent");
        std::thread::scope(|scope| {
            for _ in 0..4 {
                let root = journal.path();
                scope.spawn(move || {
                    for _ in 0..10 {
                        record_name_variant_candidate(root, &detection()).unwrap();
                    }
                });
            }
        });
        let rows = load_candidates(journal.path()).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["evidence"]["detection_count"], 40);
    }

    #[test]
    fn recording_sets_aside_damaged_stores() {
        let journal = temporary_journal("damaged");
        let path = review_candidates_path(journal.path());
        create_parent(&path).unwrap();
        fs::write(&path, "{bad\n").unwrap();
        assert!(record_name_variant_candidate(journal.path(), &detection()).is_ok());
    }

    fn row() -> Value {
        json!({
            "source_id": "alice",
            "target_id": "alicia",
            "status": "open",
            "evidence": {"detection_count": 7},
            "updated_at": "20260101T000000Z",
        })
    }

    fn seed(journal: &Path) {
        let path = review_candidates_path(journal);
        create_parent(&path).unwrap();
        write_jsonl(&path, vec![row()], AtomicWriteOptions::default()).unwrap();
    }

    #[test]
    fn accept_marks_row_and_persists_merge_id() {
        let journal = temporary_journal("accept");
        seed(journal.path());

        let accepted = accept_candidate(journal.path(), "alicia", "alice", Some("merge-7"))
            .unwrap()
            .unwrap();

        assert_eq!(accepted["status"], "accepted");
        assert_eq!(accepted["merge_id"], "merge-7");
        assert!(accepted["updated_at"].as_str().unwrap().ends_with('Z'));
        assert_eq!(
            load_candidates(journal.path()).unwrap()[0]["status"],
            "accepted"
        );
    }

    #[test]
    fn dismiss_captures_detection_count_and_persists() {
        let journal = temporary_journal("dismiss");
        seed(journal.path());

        let dismissed = dismiss_candidate(journal.path(), "alice", "alicia")
            .unwrap()
            .unwrap();

        assert_eq!(dismissed["status"], "dismissed");
        assert_eq!(dismissed["dismissed_detection_count"], 7);
        assert_eq!(
            load_candidates(journal.path()).unwrap()[0]["dismissed_detection_count"],
            7
        );
    }

    #[test]
    fn missing_candidate_returns_none_without_creating_a_row() {
        let journal = temporary_journal("missing");
        seed(journal.path());

        assert!(
            accept_candidate(journal.path(), "missing", "candidate", None)
                .unwrap()
                .is_none()
        );
        assert_eq!(load_candidates(journal.path()).unwrap().len(), 1);
    }

    #[test]
    fn remove_open_candidates_for_entity_prunes_only_open_rows_and_preserves_decisions() {
        let journal = temporary_journal("prune-entity");
        let path = review_candidates_path(journal.path());
        assert_eq!(
            remove_open_candidates_for_entity(journal.path(), "alice").unwrap(),
            0
        );
        assert!(!path.exists(), "absent file must remain absent");

        create_parent(&path).unwrap();
        write_jsonl(
            &path,
            vec![
                json!({"source_id": "alice", "target_id": "alicia", "status": "open"}),
                json!({"source_id": "ally", "target_id": "alice", "status": "open"}),
                json!({"source_id": "alice", "target_id": "bob", "status": "dismissed"}),
                json!({"source_id": "carol", "target_id": "alice", "status": "accepted", "merge_id": "m1"}),
                json!({"source_id": "alice", "target_id": "dave", "status": "suppressed"}),
                json!({"source_id": "erin", "target_id": "frank", "status": "open"}),
            ],
            AtomicWriteOptions::default(),
        )
        .unwrap();

        let removed = remove_open_candidates_for_entity(journal.path(), "alice").unwrap();
        assert_eq!(removed, 2);

        let remaining = load_candidates(journal.path()).unwrap();
        assert_eq!(remaining.len(), 4);
        assert!(remaining.iter().any(|row| {
            row["source_id"] == "alice" && row["target_id"] == "bob" && row["status"] == "dismissed"
        }));
        assert!(remaining.iter().any(|row| {
            row["source_id"] == "carol"
                && row["target_id"] == "alice"
                && row["status"] == "accepted"
        }));
        assert!(remaining.iter().any(|row| {
            row["source_id"] == "alice"
                && row["target_id"] == "dave"
                && row["status"] == "suppressed"
        }));
        assert!(remaining.iter().any(|row| {
            row["source_id"] == "erin" && row["target_id"] == "frank" && row["status"] == "open"
        }));
    }

    #[test]
    fn confirmed_merge_carries_dismissed_and_keep_separate_watermark_while_phase_stays_literal() {
        use solstone_core_entity::{
            EncoderIdentity, EntityMergeOptions, commit_entity_merge, save_entity_identity,
        };
        let encoder = EncoderIdentity {
            id: "unresolved".into(),
            sha256: "0".repeat(64),
            width: 256,
        };
        let survivor_detection = crate::name_variant_scan::NameVariantCandidate {
            source_id: "alex".into(),
            source_label: "Alex".into(),
            target_id: "alex_chen_lee".into(),
            target_label: "Alex Chen Lee".into(),
            similarity: 0.97,
            readiness: "ready".into(),
        };

        let seed_trio = |root: &Path| {
            for (id, name) in [
                ("alex_chen", "Alex Chen"),
                ("alex_chen_lee", "Alex Chen Lee"),
                ("alex", "Alex"),
            ] {
                save_entity_identity(
                    root,
                    id,
                    &json!({"id":id,"name":name,"type":"Person"}),
                    None,
                )
                .unwrap();
            }
        };
        let merge_alex = |root: &Path| {
            commit_entity_merge(
                root,
                "alex_chen",
                "alex_chen_lee",
                EntityMergeOptions {
                    keep_source_as_aka: true,
                },
                &encoder,
            )
            .unwrap();
        };

        // 1. Carried dismissal blocks new row AND leaves pre-existing open row untouched on disk.
        let journal = tempfile::tempdir().unwrap();
        seed_trio(journal.path());
        record_name_variant_candidate(
            journal.path(),
            &crate::name_variant_scan::NameVariantCandidate {
                source_id: "alex".into(),
                source_label: "Alex".into(),
                target_id: "alex_chen".into(),
                target_label: "Alex Chen".into(),
                similarity: 0.97,
                readiness: "ready".into(),
            },
        )
        .unwrap();
        dismiss_candidate(journal.path(), "alex", "alex_chen").unwrap();
        // Pre-existing open survivor row.
        let (open_before, created, _) =
            record_name_variant_candidate(journal.path(), &survivor_detection).unwrap();
        assert!(created && open_before["status"] == "open");
        merge_alex(journal.path());
        let file_before = fs::read(review_candidates_path(journal.path())).unwrap();
        let (returned, created, suppressed) =
            record_name_variant_candidate(journal.path(), &survivor_detection).unwrap();
        assert!(!created && !suppressed && returned["status"] == "dismissed");
        assert_eq!(
            fs::read(review_candidates_path(journal.path())).unwrap(),
            file_before,
            "pre-existing open row must not be reopened or refreshed"
        );
        // Remove the pre-existing open row and verify no new open row is created either.
        assert_eq!(
            remove_open_candidates_for_entity(journal.path(), "alex_chen_lee").unwrap(),
            1
        );
        let file_after_prune = fs::read(review_candidates_path(journal.path())).unwrap();
        let (returned2, created2, suppressed2) =
            record_name_variant_candidate(journal.path(), &survivor_detection).unwrap();
        assert!(!created2 && !suppressed2 && returned2["status"] == "dismissed");
        assert_eq!(
            fs::read(review_candidates_path(journal.path())).unwrap(),
            file_after_prune
        );

        // 2. Carried keep-separate watermark suppresses detection 1 and re-opens on detection 2.
        let ks_journal = tempfile::tempdir().unwrap();
        seed_trio(ks_journal.path());
        crate::keep_separate::record_keep_separate_assertion(
            ks_journal.path(),
            "alex_chen",
            "alex",
            "review",
            Some("op_other"),
            1,
        )
        .unwrap();
        merge_alex(ks_journal.path());
        let (first, created, suppressed) =
            record_name_variant_candidate(ks_journal.path(), &survivor_detection).unwrap();
        assert!(created && suppressed && first["status"] == "suppressed");
        let (second, created, suppressed) =
            record_name_variant_candidate(ks_journal.path(), &survivor_detection).unwrap();
        assert!(!created && !suppressed && second["status"] == "open");
        // phase_keep_separate and undo remove_operation_sources stay strictly literal.
        let phase = crate::identify_forward_phases::phase_keep_separate(
            ks_journal.path(),
            "op_new",
            &[crate::identify_forward_phases::KeepSeparatePhaseEntry {
                pair_key: crate::keep_separate::pair_key("alex_chen_lee", "alex"),
                entity_id_a: "alex".into(),
                entity_id_b: "alex_chen_lee".into(),
                source_kind: "review".into(),
                detection_count_used: 3,
            }],
        )
        .unwrap();
        assert_eq!(phase.fields["recorded_count"], 1);
        let removed = crate::keep_separate::remove_operation_sources(
            ks_journal.path(),
            "op_new",
            &[crate::keep_separate::pair_key("alex_chen_lee", "alex")],
        )
        .unwrap();
        assert_eq!(removed, 1);
        // op_other's assertion on (alex_chen, alex) must remain completely intact!
        assert!(
            crate::keep_separate::find_assertion(ks_journal.path(), "alex_chen", "alex")
                .unwrap()
                .is_some()
        );

        // 3. Cycle on stored dismissal fails closed with MergeHistory.
        fs::create_dir_all(ks_journal.path().join("logs")).unwrap();
        fs::write(
            ks_journal.path().join("logs/entity-merges.jsonl"),
            "{\"source_id\":\"cyc_a\",\"target_id\":\"cyc_b\"}\n{\"source_id\":\"cyc_b\",\"target_id\":\"cyc_a\"}\n",
        )
        .unwrap();
        crate::keep_separate::record_keep_separate_assertion(
            ks_journal.path(),
            "cyc_a",
            "alex",
            "review",
            None,
            1,
        )
        .unwrap();
        assert!(matches!(
            record_name_variant_candidate(ks_journal.path(), &survivor_detection),
            Err(SpeakerReviewCandidateError::MergeHistory(_))
        ));
    }
}

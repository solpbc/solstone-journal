// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#![allow(clippy::disallowed_methods, clippy::disallowed_types)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::json;

use crate::{
    accept_merge_candidate, dismiss_merge_candidate, load_merge_candidates, record_merge_candidate,
};

static NEXT_TEMP_DIR: AtomicU64 = AtomicU64::new(0);

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new() -> Self {
        let sequence = NEXT_TEMP_DIR.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "solstone-core-entity-review-candidates-{}-{sequence}",
            std::process::id()
        ));
        fs::create_dir_all(&path).unwrap();
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

#[test]
fn load_merge_candidates_filters_object_rows_and_skips_malformed_rows() {
    let temporary = TempDir::new();
    let path = temporary.path().join("entities/review-candidates.jsonl");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(
        &path,
        concat!(
            "{\"facet\":\"work\",\"status\":\"open\",\"source\":\"one\"}\n",
            "not json\n",
            "[\"not an object\"]\n",
            "{\"facet\":\"work\",\"status\":\"accepted\",\"source\":\"two\"}\n",
            "{\"facet\":\"home\",\"status\":\"open\",\"source\":\"three\"}\n",
        ),
    )
    .unwrap();

    let before = fs::read(&path).unwrap();
    assert_eq!(
        load_merge_candidates(temporary.path(), Some("work"), Some("open")).unwrap(),
        vec![json!({"facet":"work","status":"open","source":"one"})]
    );
    assert_eq!(
        load_merge_candidates(temporary.path(), None, Some("open"))
            .unwrap()
            .len(),
        2
    );
    assert_eq!(fs::read(&path).unwrap(), before);
    assert_eq!(fs::read_dir(path.parent().unwrap()).unwrap().count(), 1);
}

fn record_candidate(
    temporary: &TempDir,
    source_slug: &str,
    target_slug: &str,
    detections: Option<i64>,
) {
    record_merge_candidate(
        temporary.path(),
        "work",
        "20260101",
        source_slug,
        source_slug,
        target_slug,
        target_slug,
        "evidence",
        None,
        detections,
        None,
    )
    .unwrap();
}

/// The one suggestion a journal already holds, however damaged its record of
/// merges is now.
fn suggested_earlier(temporary: &TempDir, source: &str, target: &str) {
    let row = json!({"facet": "work", "source": source, "source_slug": source,
        "target": target, "target_slug": target, "status": "open", "evidence": {}});
    let path = temporary.path().join("entities/review-candidates.jsonl");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, format!("{row}\n")).unwrap();
}

#[test]
fn dismiss_merge_candidate_preserves_detection_count_watermark() {
    let temporary = TempDir::new();
    record_candidate(&temporary, "source-one", "target-one", Some(7));
    let dismissed = dismiss_merge_candidate(temporary.path(), "work", "source-one", "target-one")
        .unwrap()
        .unwrap();
    assert_eq!(dismissed["status"], "dismissed");
    assert_eq!(dismissed["dismissed_detection_count"], 7);
    assert!(dismissed["updated_at"].is_string());

    record_candidate(&temporary, "source-two", "target-two", None);
    let dismissed = dismiss_merge_candidate(temporary.path(), "work", "source-two", "target-two")
        .unwrap()
        .unwrap();
    assert_eq!(
        dismissed["dismissed_detection_count"],
        serde_json::Value::Null
    );
}

#[test]
fn dismissing_an_absent_candidate_returns_none() {
    let temporary = TempDir::new();
    assert_eq!(
        dismiss_merge_candidate(temporary.path(), "work", "source", "target").unwrap(),
        None
    );
}

#[test]
fn accept_with_a_standing_merge_marks_the_row_and_an_absent_row_is_none() {
    let temporary = TempDir::new();
    write_record(
        &temporary,
        json!({"source-one": {"state": "merged", "dir": "source-one", "successor": "target-one", "merge_id": "em_1"}}),
    );
    assert_eq!(
        accept_merge_candidate(temporary.path(), "work", "source-one", "target-one", "em_1")
            .unwrap(),
        None
    );
    record_candidate(&temporary, "source-one", "target-one", None);
    let accepted =
        accept_merge_candidate(temporary.path(), "work", "source-one", "target-one", "em_1")
            .unwrap()
            .unwrap();
    assert_eq!(accepted["status"], "accepted");
    assert_eq!(accepted["merge_id"], "em_1");
    assert!(accepted["updated_at"].is_string());
}

// The review queue reuses a merge only when the record shows it standing.

fn write_record(temporary: &TempDir, ids: serde_json::Value) {
    let entities = temporary.path().join("entities");
    fs::create_dir_all(&entities).unwrap();
    fs::write(
        entities.join("retired.json"),
        serde_json::to_vec(&json!({ "ids": ids })).unwrap(),
    )
    .unwrap();
}

fn write_log_row(temporary: &TempDir, source: &str, target: &str, merge_id: &str) {
    let logs = temporary.path().join("logs");
    fs::create_dir_all(&logs).unwrap();
    let path = logs.join("entity-merges.jsonl");
    let mut text = fs::read_to_string(&path).unwrap_or_default();
    text.push_str(&format!(
        "{}\n",
        json!({"ts": 1, "merge_id": merge_id, "source_id": source, "target_id": target})
    ));
    fs::write(path, text).unwrap();
}

fn merged(successor: &str, merge_id: &str) -> serde_json::Value {
    json!({"state": "merged", "dir": "ada", "successor": successor, "merge_id": merge_id})
}

fn find(temporary: &TempDir, target: &str) -> Option<String> {
    crate::find_active_recorded_merge(temporary.path(), "ada", target).unwrap()
}

/// Whether accepting the `(ada, target)` candidate with `merge_id` passes the
/// recorded-merge check.
fn accepts(temporary: &TempDir, target: &str, merge_id: &str) -> bool {
    suggested_earlier(temporary, "ada", target);
    match accept_merge_candidate(temporary.path(), "work", "ada", target, merge_id) {
        Ok(Some(row)) => {
            assert_eq!(row["status"], "accepted");
            true
        }
        Err(crate::EntityReviewCandidateError::NoActiveRecordedMerge) => false,
        other => panic!("unexpected accept outcome: {other:?}"),
    }
}

#[test]
fn a_merge_the_record_holds_is_reused_and_matched_exactly() {
    let temporary = TempDir::new();
    write_record(&temporary, json!({"ada": merged("grace", "em_1")}));
    assert_eq!(find(&temporary, "grace").as_deref(), Some("em_1"));
    assert_eq!(find(&temporary, "linus"), None);
    assert!(!accepts(&temporary, "grace", "em_2"));
    assert!(!accepts(&temporary, "linus", "em_1"));
    assert!(accepts(&temporary, "grace", "em_1"));
}

#[test]
fn only_a_complete_merged_entry_answers_and_the_log_never_does() {
    let entries = [
        json!({"state": "deleted", "dir": "ada"}),
        json!({"state": "renamed", "dir": "ada", "successor": "grace", "merge_id": "em_1"}),
        json!({"state": "merged", "dir": "ada", "successor": "grace"}),
        json!({"state": "merged", "successor": "grace", "merge_id": "em_1"}),
        json!({"state": "merged", "dir": "ada", "successor": "", "merge_id": "em_1"}),
        json!({"state": "merged", "dir": "ada", "successor": "grace", "merge_id": "em_1", "seeded": true}),
        json!("merged"),
    ];
    for entry in entries {
        let temporary = TempDir::new();
        write_log_row(&temporary, "ada", "grace", "em_1");
        write_record(&temporary, json!({ "ada": entry.clone() }));
        assert_eq!(find(&temporary, "grace"), None, "{entry}");
        assert!(!accepts(&temporary, "grace", "em_1"), "{entry}");
    }

    // A log row with no record entry is no answer either.
    let temporary = TempDir::new();
    write_log_row(&temporary, "ada", "grace", "em_1");
    assert_eq!(find(&temporary, "grace"), None);
    write_record(&temporary, json!({"ada": merged("grace", "em_1")}));
    assert_eq!(find(&temporary, "grace").as_deref(), Some("em_1"));
}

#[test]
fn a_source_with_anything_at_its_id_or_directory_is_not_merged_away() {
    for folder in ["ada", "ada_dir"] {
        let temporary = TempDir::new();
        write_record(
            &temporary,
            json!({"ada": {"state": "merged", "dir": "ada_dir", "successor": "grace", "merge_id": "em_1"}}),
        );
        fs::create_dir_all(temporary.path().join("entities").join(folder)).unwrap();
        fs::write(
            temporary
                .path()
                .join("entities")
                .join(folder)
                .join("entity.json"),
            b"{\"id\": ",
        )
        .unwrap();
        assert_eq!(find(&temporary, "grace"), None, "{folder}");
        assert!(!accepts(&temporary, "grace", "em_1"), "{folder}");
        fs::remove_dir_all(temporary.path().join("entities").join(folder)).unwrap();
        assert_eq!(
            find(&temporary, "grace").as_deref(),
            Some("em_1"),
            "{folder}"
        );
    }
}

#[test]
fn another_entity_in_a_folder_named_by_the_id_does_not_hide_the_merge() {
    let temporary = TempDir::new();
    write_record(
        &temporary,
        json!({"ada": {"state": "merged", "dir": "ada_dir", "successor": "grace", "merge_id": "em_1"}}),
    );
    let folder = temporary.path().join("entities/ada");
    fs::create_dir_all(&folder).unwrap();
    fs::write(
        folder.join("entity.json"),
        br#"{"id": "linus", "name": "Linus"}"#,
    )
    .unwrap();
    assert_eq!(find(&temporary, "grace").as_deref(), Some("em_1"));
    assert!(accepts(&temporary, "grace", "em_1"));

    // The same folder naming the merged id, or naming none, is that entity.
    for identity in [
        &br#"{"id": "ada", "name": "Ada"}"#[..],
        br#"{"name": "Ada"}"#,
    ] {
        fs::write(folder.join("entity.json"), identity).unwrap();
        assert_eq!(find(&temporary, "grace"), None);
    }
}

#[test]
fn a_source_live_in_another_folder_is_not_merged_away() {
    let temporary = TempDir::new();
    write_record(&temporary, json!({"ada": merged("grace", "em_1")}));
    let folder = temporary.path().join("entities/restored");
    fs::create_dir_all(&folder).unwrap();
    fs::write(
        folder.join("entity.json"),
        br#"{"id": "ada", "name": "Ada"}"#,
    )
    .unwrap();
    assert_eq!(find(&temporary, "grace"), None);
    assert!(!accepts(&temporary, "grace", "em_1"));
    fs::remove_dir_all(&folder).unwrap();
    assert_eq!(find(&temporary, "grace").as_deref(), Some("em_1"));
}

#[test]
fn a_damaged_record_is_an_error_not_a_fallback_to_the_log() {
    let temporary = TempDir::new();
    write_log_row(&temporary, "ada", "grace", "em_1");
    fs::create_dir_all(temporary.path().join("entities")).unwrap();
    fs::write(temporary.path().join("entities/retired.json"), b"{broken").unwrap();
    assert!(matches!(
        crate::find_active_recorded_merge(temporary.path(), "ada", "grace"),
        Err(crate::EntityReviewCandidateError::RecordedMerge(_))
    ));
    suggested_earlier(&temporary, "ada", "grace");
    assert!(matches!(
        accept_merge_candidate(temporary.path(), "work", "ada", "grace", "em_1"),
        Err(crate::EntityReviewCandidateError::RecordedMerge(_))
    ));
}

#[test]
fn a_merge_into_an_entity_later_merged_or_deleted_still_stands() {
    let temporary = TempDir::new();
    write_record(
        &temporary,
        json!({
            "ada": merged("grace", "em_1"),
            "grace": {"state": "merged", "dir": "grace", "successor": "linus", "merge_id": "em_2"},
        }),
    );
    assert_eq!(find(&temporary, "grace").as_deref(), Some("em_1"));
    assert_eq!(find(&temporary, "linus"), None);
    assert!(accepts(&temporary, "grace", "em_1"));
}

#[test]
fn entity_merge_open_class_partitions_status_and_suppression() {
    use crate::{EntityMergeOpenClass, entity_merge_open_class};

    let missing_status = json!({});
    assert!(matches!(
        entity_merge_open_class(&missing_status),
        EntityMergeOpenClass::Open
    ));

    let explicit_open = json!({"status": "open"});
    assert!(matches!(
        entity_merge_open_class(&explicit_open),
        EntityMergeOpenClass::Open
    ));

    let suppressed_open = json!({
        "status": "open",
        "review": {
            "suppression": {
                "reason": "stale",
                "at": "2026-01-01T00:00:00Z",
                "evidence_key": "k"
            }
        }
    });
    assert!(matches!(
        entity_merge_open_class(&suppressed_open),
        EntityMergeOpenClass::SuppressedOpen
    ));

    let null_suppression = json!({
        "status": "open",
        "review": {
            "suppression": null
        }
    });
    assert!(matches!(
        entity_merge_open_class(&null_suppression),
        EntityMergeOpenClass::Open
    ));

    let accepted = json!({"status": "accepted"});
    assert!(matches!(
        entity_merge_open_class(&accepted),
        EntityMergeOpenClass::Other
    ));

    let dismissed = json!({"status": "dismissed"});
    assert!(matches!(
        entity_merge_open_class(&dismissed),
        EntityMergeOpenClass::Other
    ));
}

#[test]
fn json_i64_reads_number_or_numeric_string() {
    use crate::json_i64;

    assert_eq!(json_i64(Some(&json!(42))), 42);
    assert_eq!(json_i64(Some(&json!("123"))), 123);
    assert_eq!(json_i64(None), 0);
    assert_eq!(json_i64(Some(&json!("junk"))), 0);
    assert_eq!(json_i64(Some(&json!({"a": 1}))), 0);
    assert_eq!(json_i64(Some(&json!(true))), 0);
    assert_eq!(json_i64(Some(&json!(null))), 0);
}

#[test]
fn cmp_composite_then_key_orders_strength_then_key() {
    use crate::cmp_composite_then_key;
    use std::cmp::Ordering;

    // Higher composite comes first (Less)
    assert_eq!(cmp_composite_then_key(10.0, "k", 5.0, "k"), Ordering::Less);
    assert_eq!(
        cmp_composite_then_key(5.0, "k", 10.0, "k"),
        Ordering::Greater
    );
    // Equal composite tiebreaks by key ascending
    assert_eq!(cmp_composite_then_key(5.0, "a", 5.0, "b"), Ordering::Less);
    assert_eq!(
        cmp_composite_then_key(5.0, "b", 5.0, "a"),
        Ordering::Greater
    );
    assert_eq!(cmp_composite_then_key(5.0, "a", 5.0, "a"), Ordering::Equal);
}

#[test]
fn discovered_and_prepared_candidates_carry_dismissals_without_carrying_open_or_resolved() {
    use crate::store::test_counters::test_instrumentation as counters;
    use crate::{
        DiscoveredMergeCandidate, EncoderIdentity, EntityMergeOptions, commit_entity_merge,
        prepare_merge_proposals, record_discovered_merge_candidates,
        remove_open_merge_candidates_for, save_entity_identity,
    };

    let temporary = TempDir::new();
    let root = temporary.path();
    for (id, name) in [
        ("alex_chen", "Alex Chen"),
        ("alex_chen_lee", "Alex Chen Lee"),
        ("alex", "Alex"),
        ("sam_patel", "Sam Patel"),
        ("sam_patel_jr", "Sam Patel Jr"),
        ("sam", "Sam"),
    ] {
        save_entity_identity(
            root,
            id,
            &json!({"id":id,"name":name,"type":"Person"}),
            None,
        )
        .unwrap();
    }
    // Dismiss (alex_chen, alex); leave (sam_patel, sam) open (will be marked resolved on merge).
    record_candidate(&temporary, "alex_chen", "alex", None);
    dismiss_merge_candidate(root, "work", "alex_chen", "alex").unwrap();
    record_candidate(&temporary, "sam_patel", "sam", None);
    // Pre-existing open survivor row on (alex_chen_lee, alex) should NOT be refreshed by prepare_merge_proposals.
    record_candidate(&temporary, "alex_chen_lee", "alex", None);
    let before_open = load_merge_candidates(root, Some("work"), Some("open"))
        .unwrap()
        .into_iter()
        .find(|row| row["source_slug"] == "alex_chen_lee" && row["target_slug"] == "alex")
        .unwrap();

    let encoder = EncoderIdentity {
        id: "unresolved".into(),
        sha256: "0".repeat(64),
        width: 256,
    };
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
    let sam_report = commit_entity_merge(
        root,
        "sam_patel",
        "sam_patel_jr",
        EntityMergeOptions {
            keep_source_as_aka: true,
        },
        &encoder,
    )
    .unwrap();
    // Mark (sam_patel, sam) resolved via a merge-candidate accept on sam_patel -> sam_patel_jr.
    record_candidate(&temporary, "sam_patel", "sam_patel_jr", None);
    accept_merge_candidate(
        root,
        "work",
        "sam_patel",
        "sam_patel_jr",
        &sam_report.merge_id,
    )
    .unwrap();

    // prepare_merge_proposals skips refreshing pre-existing open (alex_chen_lee, alex) and skips adding reversed/new row.
    let prepared = prepare_merge_proposals(
        root,
        &[
            json!({"facet":"work","day":"20260909","source":"Alex Chen Lee","source_slug":"alex_chen_lee","target":"Alex","target_slug":"alex","summary":"should not refresh"}),
            json!({"facet":"home","day":"20260909","source":"Alex","source_slug":"alex","target":"Alex Chen Lee","target_slug":"alex_chen_lee","summary":"should not add"}),
            json!({"facet":"work","day":"20260909","source":"Sam","source_slug":"sam","target":"Sam Patel Jr","target_slug":"sam_patel_jr","summary":"resolved is not dismissal"}),
        ],
    )
    .unwrap();
    let after_rows: Vec<serde_json::Value> = prepared
        .after
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    let refreshed = after_rows
        .iter()
        .find(|row| row["source_slug"] == "alex_chen_lee" && row["target_slug"] == "alex")
        .unwrap();
    assert_eq!(refreshed["last_surfaced"], before_open["last_surfaced"]);
    assert!(!after_rows.iter().any(|row| row["facet"] == "home"));
    assert!(after_rows.iter().any(|row| {
        row["source_slug"] == "sam"
            && row["target_slug"] == "sam_patel_jr"
            && row["status"] == "open"
    }));

    // Tombstone removal of open survivor row keeps dismissed (alex_chen, alex) intact.
    assert_eq!(
        remove_open_merge_candidates_for(root, "alex_chen_lee").unwrap(),
        1
    );

    // record_discovered_merge_candidates skips carried dismissal cleanly with early return (no census scan).
    let file_before = fs::read(root.join("entities/review-candidates.jsonl")).unwrap();
    counters::reset_test_counters();
    let added = record_discovered_merge_candidates(
        root,
        "20260909",
        &[DiscoveredMergeCandidate {
            facet: "home".into(),
            source: "Alex".into(),
            source_slug: "alex".into(),
            target: "Alex Chen Lee".into(),
            target_slug: "alex_chen_lee".into(),
            basis: "name-variant".into(),
            summary: String::new(),
        }],
    )
    .unwrap();
    assert_eq!(added, 0);
    assert_eq!(
        fs::read(root.join("entities/review-candidates.jsonl")).unwrap(),
        file_before
    );
    // ConfirmedMerges::load does 1 entities/ listing; scan_identity_census would have done a 2nd.
    assert_eq!(counters::entities_dir_listing_count(), 1);

    // Resolved (sam_patel, sam) does NOT suppress discovering (sam, sam_patel_jr).
    let sam_added = record_discovered_merge_candidates(
        root,
        "20260909",
        &[DiscoveredMergeCandidate {
            facet: "work".into(),
            source: "Sam".into(),
            source_slug: "sam".into(),
            target: "Sam Patel Jr".into(),
            target_slug: "sam_patel_jr".into(),
            basis: "name-variant".into(),
            summary: String::new(),
        }],
    )
    .unwrap();
    assert_eq!(sam_added, 1);
}

/// Each way a pair gets suggested, given the pairs to suggest. False when it
/// says it can't.
type Proposer = fn(&Path, &[(&str, &str)]) -> bool;

const PROPOSERS: [(&str, Proposer); 3] = [
    ("recorded", |root, pairs| {
        pairs.iter().all(|(source, target)| {
            record_merge_candidate(
                root, "work", "20260909", source, source, target, target, "", None, None, None,
            )
            .is_ok()
        })
    }),
    ("daily", |root, pairs| {
        let proposals: Vec<_> = pairs
            .iter()
            .map(|(source, target)| {
                json!({"facet":"work","day":"20260909","source":source,"source_slug":source,
                    "target":target,"target_slug":target,"summary":"alike"})
            })
            .collect();
        crate::prepare_merge_proposals(root, &proposals).is_ok_and(|batch| {
            crate::publish_merge_proposals(root, &batch, true, || Ok(()), || Ok(())).is_ok()
        })
    }),
    ("discovered", |root, pairs| {
        let found: Vec<_> = pairs
            .iter()
            .map(|(source, target)| crate::DiscoveredMergeCandidate {
                facet: "work".into(),
                source: (*source).to_owned(),
                source_slug: (*source).to_owned(),
                target: (*target).to_owned(),
                target_slug: (*target).to_owned(),
                basis: "name-variant".into(),
                summary: String::new(),
            })
            .collect();
        crate::record_discovered_merge_candidates(root, "20260909", &found).is_ok()
    }),
];

fn seed_pairs() -> TempDir {
    let temporary = TempDir::new();
    for id in ["alex_chen", "alex_chen_lee", "alex", "bo", "bob"] {
        crate::save_entity_identity(
            temporary.path(),
            id,
            &json!({"id":id,"name":id,"type":"Person"}),
            None,
        )
        .unwrap();
    }
    temporary
}

#[test]
fn a_pair_kept_separate_in_any_store_is_not_suggested_again() {
    for store in crate::test_refusals::REFUSAL_STORES {
        for merged in [false, true] {
            for (proposer, propose) in PROPOSERS {
                let journal = seed_pairs();
                let root = journal.path();
                crate::test_refusals::keep_separate_in(root, store, "alex_chen", "alex");
                let mut asked = "alex_chen";
                if merged {
                    asked = "alex_chen_lee";
                    crate::commit_entity_merge(
                        root,
                        "alex_chen",
                        asked,
                        crate::EntityMergeOptions {
                            keep_source_as_aka: true,
                        },
                        &crate::EncoderIdentity {
                            id: "unresolved".into(),
                            sha256: "0".repeat(64),
                            width: 256,
                        },
                    )
                    .unwrap();
                }
                propose(root, &[("bo", "bob"), (asked, "alex")]);
                let open: Vec<_> = load_merge_candidates(root, None, Some("open"))
                    .unwrap()
                    .iter()
                    .map(|row| row["source_slug"].clone())
                    .collect();
                assert_eq!(open, ["bo"], "{store}, {proposer}, merged: {merged}");
            }
        }
    }
}

#[test]
fn nothing_is_suggested_while_an_answer_can_not_be_read() {
    for store in crate::test_refusals::REFUSAL_STORES {
        for (proposer, propose) in PROPOSERS {
            let journal = seed_pairs();
            let root = journal.path();
            crate::test_refusals::damage_refusals(root, store);
            assert!(!propose(root, &[("bo", "bob")]), "{store}, {proposer}");
            assert!(
                load_merge_candidates(root, None, None).unwrap().is_empty(),
                "{store}, {proposer}"
            );
        }
    }
}

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What the owner has already answered about whether two people are the same.

use std::fs;
use std::io;
use std::path::Path;

use serde_json::Value;
use solstone_core_entity::{
    ConfirmedMerges, EntityMergeOpenClass, entity_merge_open_class, load_merge_candidates_strict,
};

use crate::keep_separate::fold_assertions;
use crate::speaker_review_candidates::load_candidates_strict;

const SUGGESTION_RECORDS_DIR: &str = "mcp-endpoint/correction-suggestions/records";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PairState {
    Free,
    OwnerAnswered,
    JournalCandidate,
}

#[must_use]
pub fn same_pair(first: &str, second: &str, left: &str, right: &str) -> bool {
    (first == left && second == right) || (first == right && second == left)
}

/// Whether the owner kept this pair separate, or the journal is still asking.
///
/// Refusals carry across confirmed entity merges; still-open journal questions
/// remain literal to their stored IDs. Agents' suggestions are not read here:
/// see [`suggestion_dismissed`].
pub fn pair_state(root: &Path, first: &str, second: &str) -> Result<PairState, String> {
    let merges = ConfirmedMerges::load(root)?;
    pair_state_with_merges(root, first, second, &merges)
}

/// [`pair_state`] reusing a preloaded [`ConfirmedMerges`] snapshot.
pub fn pair_state_with_merges(
    root: &Path,
    first: &str,
    second: &str,
    merges: &ConfirmedMerges,
) -> Result<PairState, String> {
    let _ = merges.canonical_pair(first, second)?;
    let mut candidate = false;
    let mut cycle_error: Option<String> = None;
    for row in load_merge_candidates_strict(root).map_err(|error| error.to_string())? {
        let (Some(source), Some(target)) = (
            row["source_slug"]
                .as_str()
                .filter(|value| !value.is_empty()),
            row["target_slug"]
                .as_str()
                .filter(|value| !value.is_empty()),
        ) else {
            continue;
        };
        if row["status"] == "dismissed" {
            match merges.pairs_match(first, second, source, target) {
                Ok(true) => return Ok(PairState::OwnerAnswered),
                Ok(false) => {}
                Err(error) => {
                    cycle_error.get_or_insert(error);
                }
            }
            continue;
        }
        if same_pair(first, second, source, target) {
            candidate |= entity_merge_open_class(&row) != EntityMergeOpenClass::Other;
        }
    }
    for row in load_candidates_strict(root).map_err(|error| error.to_string())? {
        let (Some(source), Some(target)) = (
            row["source_id"].as_str().filter(|value| !value.is_empty()),
            row["target_id"].as_str().filter(|value| !value.is_empty()),
        ) else {
            continue;
        };
        if row["status"] == "dismissed" {
            match merges.pairs_match(first, second, source, target) {
                Ok(true) => return Ok(PairState::OwnerAnswered),
                Ok(false) => {}
                Err(error) => {
                    cycle_error.get_or_insert(error);
                }
            }
            continue;
        }
        if same_pair(first, second, source, target) {
            candidate |= row["status"] == "open";
        }
    }
    for assertion in fold_assertions(root)
        .map_err(|error| error.to_string())?
        .into_values()
    {
        match merges.pairs_match(
            first,
            second,
            &assertion.entity_id_a,
            &assertion.entity_id_b,
        ) {
            Ok(true) => return Ok(PairState::OwnerAnswered),
            Ok(false) => {}
            Err(error) => {
                cycle_error.get_or_insert(error);
            }
        }
    }
    if let Some(error) = cycle_error {
        return Err(error);
    }
    Ok(if candidate {
        PairState::JournalCandidate
    } else {
        PairState::Free
    })
}

/// Whether the owner dismissed an agent's suggestion that this pair is one person.
///
/// Reads the records the MCP endpoint's suggestion store writes, and never
/// writes them. A record that can't be read is an error, not a missing answer.
pub fn suggestion_dismissed(root: &Path, first: &str, second: &str) -> Result<bool, String> {
    let merges = ConfirmedMerges::load(root)?;
    suggestion_dismissed_with_merges(root, first, second, &merges)
}

/// [`suggestion_dismissed`] reusing a preloaded [`ConfirmedMerges`] snapshot.
pub fn suggestion_dismissed_with_merges(
    root: &Path,
    first: &str,
    second: &str,
    merges: &ConfirmedMerges,
) -> Result<bool, String> {
    let _ = merges.canonical_pair(first, second)?;
    let directory = root.join(SUGGESTION_RECORDS_DIR);
    let entries = match fs::read_dir(&directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(format!("{}: {error}", directory.display())),
    };
    let mut deferred_error: Option<String> = None;
    for entry in entries {
        let path = entry
            .map_err(|error| format!("{}: {error}", directory.display()))?
            .path();
        if path.extension().and_then(|extension| extension.to_str()) != Some("json") {
            continue;
        }
        let unreadable = |detail: &str| format!("{}: {detail}", path.display());
        let bytes = fs::read(&path).map_err(|error| unreadable(&error.to_string()))?;
        let record: Value =
            serde_json::from_slice(&bytes).map_err(|error| unreadable(&error.to_string()))?;
        let (Some(kind), Some(status)) = (record["kind"].as_str(), record["status"].as_str())
        else {
            return Err(unreadable("not a suggestion record"));
        };
        if kind != "same_person" || status != "dismissed" {
            continue;
        }
        let target = &record["target"];
        let (Some(left), Some(right)) = (
            target["entity_id"]
                .as_str()
                .filter(|value| !value.is_empty()),
            target["other_entity_id"]
                .as_str()
                .filter(|value| !value.is_empty()),
        ) else {
            deferred_error
                .get_or_insert_with(|| unreadable("a dismissed suggestion without both people"));
            continue;
        };
        match merges.pairs_match(first, second, left, right) {
            Ok(true) => return Ok(true),
            Ok(false) => {}
            Err(error) => {
                deferred_error.get_or_insert(error);
            }
        }
    }
    if let Some(error) = deferred_error {
        return Err(error);
    }
    Ok(false)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use serde_json::json;
    use solstone_core_entity::{
        EncoderIdentity, EntityMergeOptions, commit_entity_merge, dismiss_merge_candidate,
        record_merge_candidate, save_entity_identity,
    };

    use super::{PairState, pair_state, suggestion_dismissed};
    use crate::keep_separate::record_keep_separate_assertion;
    use crate::name_variant_scan::NameVariantCandidate;
    use crate::speaker_review_candidates::{dismiss_candidate, record_name_variant_candidate};

    fn encoder() -> EncoderIdentity {
        EncoderIdentity {
            id: "unresolved".into(),
            sha256: "0".repeat(64),
            width: 256,
        }
    }

    fn seed_people(root: &Path) {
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
    }

    fn write_suggestion(root: &Path, id: &str, status: &str, left: &str, right: &str) {
        let dir = root.join("mcp-endpoint/correction-suggestions/records");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join(format!("{id}.json")),
            serde_json::to_vec(&json!({
                "kind": "same_person",
                "status": status,
                "target": {"entity_id": left, "other_entity_id": right},
            }))
            .unwrap(),
        )
        .unwrap();
    }

    #[test]
    fn refusals_carry_across_confirmed_merges_across_all_four_sources_while_open_stays_literal() {
        for source in ["entity", "speaker", "keep_separate", "agent"] {
            let temp = tempfile::tempdir().unwrap();
            let root = temp.path();
            seed_people(root);
            match source {
                "entity" => {
                    record_merge_candidate(
                        root,
                        "work",
                        "20260808",
                        "Alex Chen",
                        "alex_chen",
                        "Alex",
                        "alex",
                        "synthetic",
                        None,
                        None,
                        None,
                    )
                    .unwrap();
                    dismiss_merge_candidate(root, "work", "alex_chen", "alex").unwrap();
                }
                "speaker" => {
                    record_name_variant_candidate(
                        root,
                        &NameVariantCandidate {
                            source_id: "alex".into(),
                            source_label: "Alex".into(),
                            target_id: "alex_chen".into(),
                            target_label: "Alex Chen".into(),
                            similarity: 0.99,
                            readiness: "ready".into(),
                        },
                    )
                    .unwrap();
                    dismiss_candidate(root, "alex", "alex_chen").unwrap();
                }
                "keep_separate" => {
                    record_keep_separate_assertion(root, "alex_chen", "alex", "review", None, 1)
                        .unwrap();
                }
                "agent" => {
                    write_suggestion(root, "sc_1", "dismissed", "alex_chen", "alex");
                }
                _ => unreachable!(),
            }
            commit_entity_merge(
                root,
                "alex_chen",
                "alex_chen_lee",
                EntityMergeOptions {
                    keep_source_as_aka: true,
                },
                &encoder(),
            )
            .unwrap();

            if source == "agent" {
                assert_eq!(
                    pair_state(root, "alex_chen_lee", "alex").unwrap(),
                    PairState::Free
                );
                assert!(suggestion_dismissed(root, "alex_chen_lee", "alex").unwrap());
                assert!(suggestion_dismissed(root, "alex", "alex_chen_lee").unwrap());
            } else {
                assert_eq!(
                    pair_state(root, "alex_chen_lee", "alex").unwrap(),
                    PairState::OwnerAnswered,
                    "{source}"
                );
                assert_eq!(
                    pair_state(root, "alex", "alex_chen_lee").unwrap(),
                    PairState::OwnerAnswered,
                    "{source}"
                );
                assert!(!suggestion_dismissed(root, "alex_chen_lee", "alex").unwrap());
            }
        }

        // Open entity, open speaker, and pending agent suggestions do NOT carry forward.
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        seed_people(root);
        record_merge_candidate(
            root,
            "work",
            "20260808",
            "Alex Chen",
            "alex_chen",
            "Alex",
            "alex",
            "synthetic",
            None,
            None,
            None,
        )
        .unwrap();
        record_name_variant_candidate(
            root,
            &NameVariantCandidate {
                source_id: "alex".into(),
                source_label: "Alex".into(),
                target_id: "alex_chen".into(),
                target_label: "Alex Chen".into(),
                similarity: 0.99,
                readiness: "ready".into(),
            },
        )
        .unwrap();
        write_suggestion(root, "sc_2", "pending", "alex_chen", "alex");
        commit_entity_merge(
            root,
            "alex_chen",
            "alex_chen_lee",
            EntityMergeOptions {
                keep_source_as_aka: true,
            },
            &encoder(),
        )
        .unwrap();
        assert_eq!(
            pair_state(root, "alex_chen_lee", "alex").unwrap(),
            PairState::Free
        );
        assert!(!suggestion_dismissed(root, "alex_chen_lee", "alex").unwrap());
    }

    #[test]
    fn pair_answers_fail_closed_on_cycles_and_empty_dismissed_agent_ids() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        seed_people(root);
        write_suggestion(root, "sc_empty", "dismissed", "alex_chen", "");
        assert!(suggestion_dismissed(root, "alex_chen_lee", "alex").is_err());

        let temp_cycle = tempfile::tempdir().unwrap();
        let croot = temp_cycle.path();
        seed_people(croot);
        fs::create_dir_all(croot.join("logs")).unwrap();
        fs::write(
            croot.join("logs/entity-merges.jsonl"),
            "{\"source_id\":\"cyc_a\",\"target_id\":\"cyc_b\"}\n{\"source_id\":\"cyc_b\",\"target_id\":\"cyc_a\"}\n",
        )
        .unwrap();
        record_keep_separate_assertion(croot, "cyc_a", "alex", "review", None, 1).unwrap();
        assert!(pair_state(croot, "alex_chen_lee", "alex").is_err());
    }
}

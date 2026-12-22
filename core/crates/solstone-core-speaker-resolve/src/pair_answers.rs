// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What the owner has already answered about whether two people are the same.

use std::fs;
use std::io;
use std::path::Path;

use serde_json::Value;
use solstone_core_entity::{
    EntityMergeOpenClass, entity_merge_open_class, load_merge_candidates_strict,
};

use crate::keep_separate::find_assertion;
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
/// Agents' suggestions are not read here: see [`suggestion_dismissed`].
pub fn pair_state(root: &Path, first: &str, second: &str) -> Result<PairState, String> {
    let mut candidate = false;
    for row in load_merge_candidates_strict(root).map_err(|error| error.to_string())? {
        let (Some(source), Some(target)) =
            (row["source_slug"].as_str(), row["target_slug"].as_str())
        else {
            continue;
        };
        if !same_pair(first, second, source, target) {
            continue;
        }
        if row["status"] == "dismissed" {
            return Ok(PairState::OwnerAnswered);
        }
        candidate |= entity_merge_open_class(&row) != EntityMergeOpenClass::Other;
    }
    for row in load_candidates_strict(root).map_err(|error| error.to_string())? {
        let (Some(source), Some(target)) = (row["source_id"].as_str(), row["target_id"].as_str())
        else {
            continue;
        };
        if !same_pair(first, second, source, target) {
            continue;
        }
        if row["status"] == "dismissed" {
            return Ok(PairState::OwnerAnswered);
        }
        candidate |= row["status"] == "open";
    }
    if find_assertion(root, first, second)
        .map_err(|error| error.to_string())?
        .is_some()
    {
        return Ok(PairState::OwnerAnswered);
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
    let directory = root.join(SUGGESTION_RECORDS_DIR);
    let entries = match fs::read_dir(&directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(format!("{}: {error}", directory.display())),
    };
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
            target["entity_id"].as_str(),
            target["other_entity_id"].as_str(),
        ) else {
            return Err(unreadable("a dismissed suggestion without both people"));
        };
        if same_pair(first, second, left, right) {
            return Ok(true);
        }
    }
    Ok(false)
}

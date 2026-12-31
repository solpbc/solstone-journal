// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Which pairs of entities the owner has said to keep separate.
//!
//! The answer is kept wherever the question was asked: with the suggested
//! duplicates, with the suggested speakers, with the voices kept apart, or with
//! an agent's suggestion. Each keeps its own file, and an answer in any of them
//! is an answer everywhere. Nothing here writes.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::path::Path;

use serde_json::{Map, Value};
use solstone_core_journal_io::{
    MalformedPolicy, ReadError, list_dir_entries, read_jsonl, read_optional_text,
};

use super::keep_separate::fold_assertions;
use super::retired::ConfirmedMerges;
use super::review_candidates::load_merge_candidates_strict;

const SPEAKER_CANDIDATES_FILE: &str = "speakers/review-candidates.jsonl";
const AGENT_SUGGESTIONS_DIR: &str = "mcp-endpoint/correction-suggestions/records";

/// Where an owner's answer is kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefusalStore {
    /// Suggested duplicates the owner dismissed, in any facet.
    Duplicates,
    /// Suggested speakers the owner dismissed.
    Speakers,
    /// Voices the owner keeps apart. This alone wears off: finding the two
    /// alike more often than when they answered is a new question.
    KeptSeparate,
    /// Agents' suggestions the owner dismissed.
    Agents,
}

impl RefusalStore {
    pub const ALL: [Self; 4] = [
        Self::Duplicates,
        Self::Speakers,
        Self::KeptSeparate,
        Self::Agents,
    ];
}

/// The pairs the owner keeps separate, read once. An answer about an entity
/// that has since been merged is an answer about the one it joined.
#[derive(Debug, Clone, Default)]
pub struct PairRefusals<'a> {
    merges: Cow<'a, ConfirmedMerges>,
    /// Each pair by its merged ids, with how many detections its answer covers.
    pairs: BTreeMap<(String, String), i64>,
    /// Why some answer couldn't be placed: it might be about any pair.
    unplaced: Option<String>,
}

impl PairRefusals<'static> {
    /// Every store. One that can't be read is an error, not a missing answer.
    pub fn load(root: &Path) -> Result<Self, String> {
        Self::read(
            root,
            Cow::Owned(ConfirmedMerges::load(root)?),
            &RefusalStore::ALL,
        )
    }
}

impl<'a> PairRefusals<'a> {
    /// Only `stores`, with merges the caller has read.
    pub fn load_from(
        root: &Path,
        merges: &'a ConfirmedMerges,
        stores: &[RefusalStore],
    ) -> Result<Self, String> {
        Self::read(root, Cow::Borrowed(merges), stores)
    }

    fn read(
        root: &Path,
        merges: Cow<'a, ConfirmedMerges>,
        stores: &[RefusalStore],
    ) -> Result<Self, String> {
        let mut refusals = Self {
            merges,
            pairs: BTreeMap::new(),
            unplaced: None,
        };
        for store in stores {
            match store {
                RefusalStore::Duplicates => refusals.add_dismissed(
                    &load_merge_candidates_strict(root).map_err(|error| error.to_string())?,
                    ["source_slug", "target_slug"],
                ),
                RefusalStore::Speakers => refusals.add_dismissed(
                    &load_speaker_candidates_strict(root).map_err(|error| error.to_string())?,
                    ["source_id", "target_id"],
                ),
                RefusalStore::KeptSeparate => {
                    for assertion in fold_assertions(root)
                        .map_err(|error| error.to_string())?
                        .into_values()
                    {
                        let detections = assertion
                            .sources
                            .iter()
                            .map(|source| source.detection_count)
                            .max();
                        if let Some(detections) = detections {
                            refusals.add(
                                &assertion.entity_id_a,
                                &assertion.entity_id_b,
                                detections,
                            );
                        }
                    }
                }
                RefusalStore::Agents => refusals.add_agents(root)?,
            }
        }
        Ok(refusals)
    }

    pub fn merges(&self) -> &ConfirmedMerges {
        &self.merges
    }

    /// Whether the owner keeps this pair separate.
    pub fn refused(&self, first: &str, second: &str) -> Result<bool, String> {
        self.refused_at(first, second, 0)
    }

    /// Whether the owner keeps this pair separate even now that their voices
    /// were found alike `detections` times.
    pub fn refused_at(&self, first: &str, second: &str, detections: i64) -> Result<bool, String> {
        let Some(pair) = self.merges.canonical_pair(first, second)? else {
            return Ok(false);
        };
        if (self.pairs.get(&pair)).is_some_and(|covered| detections <= *covered) {
            return Ok(true);
        }
        self.unplaced.clone().map_or(Ok(false), Err)
    }

    /// Whether this pair can be suggested: two entities still, that the owner
    /// doesn't keep separate.
    pub fn may_suggest(&self, first: &str, second: &str) -> Result<bool, String> {
        Ok(self.merges.canonical_pair(first, second)?.is_some() && !self.refused(first, second)?)
    }

    fn add(&mut self, left: &str, right: &str, detections: i64) {
        match self.merges.canonical_pair(left, right) {
            Ok(Some(pair)) => {
                let covered = self.pairs.entry(pair).or_insert(detections);
                *covered = (*covered).max(detections);
            }
            // They were merged after all.
            Ok(None) => {}
            Err(error) => {
                self.unplaced.get_or_insert(error);
            }
        }
    }

    fn add_dismissed(&mut self, rows: &[Value], sides: [&str; 2]) {
        for row in rows.iter().filter(|row| row["status"] == "dismissed") {
            if let [Some(left), Some(right)] = sides.map(|side| named(&row[side])) {
                self.add(left, right, i64::MAX);
            }
        }
    }

    /// The records the MCP endpoint's suggestion store writes.
    fn add_agents(&mut self, root: &Path) -> Result<(), String> {
        for entry in list_dir_entries(&root.join(AGENT_SUGGESTIONS_DIR))
            .map_err(|error| error.to_string())?
        {
            let path = entry.path;
            if path.extension().and_then(|extension| extension.to_str()) != Some("json") {
                continue;
            }
            let unreadable = |detail: &str| format!("{}: {detail}", path.display());
            let Some(text) = read_optional_text(&path).map_err(|error| error.to_string())? else {
                continue;
            };
            let record: Value =
                serde_json::from_str(&text).map_err(|error| unreadable(&error.to_string()))?;
            let (Some(kind), Some(status)) = (record["kind"].as_str(), record["status"].as_str())
            else {
                return Err(unreadable("not a suggestion record"));
            };
            if kind != "same_person" || status != "dismissed" {
                continue;
            }
            let target = &record["target"];
            match ["entity_id", "other_entity_id"].map(|side| named(&target[side])) {
                [Some(left), Some(right)] => self.add(left, right, i64::MAX),
                _ => {
                    self.unplaced.get_or_insert_with(|| {
                        unreadable("a dismissed suggestion without both people")
                    });
                }
            }
        }
        Ok(())
    }
}

fn named(id: &Value) -> Option<&str> {
    id.as_str().filter(|id| !id.is_empty())
}

/// Suggested speakers, without setting a damaged row aside.
pub fn load_speaker_candidates_strict(root: &Path) -> Result<Vec<Value>, ReadError> {
    let rows = read_jsonl::<Map<String, Value>>(
        root.join(SPEAKER_CANDIDATES_FILE),
        Vec::new(),
        MalformedPolicy::Raise,
    )?;
    Ok(rows.into_iter().map(Value::Object).collect())
}

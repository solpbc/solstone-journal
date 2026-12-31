// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! An owner's "keep these separate" as each of the four stores holds it.

#![allow(clippy::disallowed_methods, clippy::disallowed_types)]

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use serde_json::json;

/// Suggested duplicates (in a facet of their own), suggested speakers, voices
/// kept apart, and agents' suggestions.
pub const REFUSAL_STORES: [&str; 4] = ["duplicate", "speaker", "kept_separate", "agent"];

fn file(root: &Path, store: &str) -> PathBuf {
    let file = root.join(match store {
        "duplicate" => "entities/review-candidates.jsonl",
        "speaker" => "speakers/review-candidates.jsonl",
        "kept_separate" => "speakers/keep-separate.jsonl",
        "agent" => "mcp-endpoint/correction-suggestions/records/sc_refused.json",
        other => panic!("no refusal store {other}"),
    });
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    file
}

/// Keep `one` and `other` separate, in that store alone.
pub fn keep_separate_in(root: &Path, store: &str, one: &str, other: &str) {
    let answer = match store {
        "duplicate" => json!({
            "facet": "elsewhere", "source": one, "source_slug": one, "target": other,
            "target_slug": other, "status": "dismissed",
        }),
        "speaker" => json!({
            "source_id": one, "source_label": one, "target_id": other, "target_label": other,
            "status": "dismissed", "evidence": {"detection_count": 1},
        }),
        "kept_separate" => {
            let (left, right) = (one.min(other), one.max(other));
            json!({
                "schema_version": 1, "event_kind": "assert_source",
                "pair_key": format!("{left}|{right}"), "entity_id_a": left, "entity_id_b": right,
                "source_kind": "review", "operation_id": null, "detection_count": 1,
                "ts": "2026-01-01T00:00:00Z",
            })
        }
        _ => json!({
            "kind": "same_person", "status": "dismissed",
            "target": {"entity_id": one, "other_entity_id": other},
        }),
    };
    append(&file(root, store), &answer.to_string());
}

/// Leave that store with something in it that can't be read.
pub fn damage_refusals(root: &Path, store: &str) {
    append(&file(root, store), "{broken");
}

fn append(file: &Path, line: &str) {
    let mut open = OpenOptions::new()
        .create(true)
        .append(true)
        .open(file)
        .unwrap();
    writeln!(open, "{line}").unwrap();
}

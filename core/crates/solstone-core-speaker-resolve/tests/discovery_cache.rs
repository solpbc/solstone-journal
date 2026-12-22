// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::{Value, json};
use solstone_core_journal_io::SegmentLayout;
use solstone_core_speaker_resolve::discovery_cache::{
    canonical_members, discovery_cache_path, load_discovery_cache,
};
use solstone_core_speaker_resolve::identify_operations::MemberProvenance;

static NEXT: AtomicUsize = AtomicUsize::new(0);

struct TempJournal(PathBuf);

impl TempJournal {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "solstone-discovery-cache-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed),
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn cache_path(&self) -> PathBuf {
        discovery_cache_path(&self.0)
    }
}

impl Drop for TempJournal {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn write_cache(journal: &TempJournal, value: &Value) {
    let path = journal.cache_path();
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, serde_json::to_vec(value).unwrap()).unwrap();
}

#[test]
fn discovery_cache_read_tolerates_missing_malformed_and_invalid_artifacts() {
    let journal = TempJournal::new();
    assert_eq!(load_discovery_cache(&journal.0), None);

    let path = journal.cache_path();
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, b"{not json}").unwrap();
    assert_eq!(load_discovery_cache(&journal.0), None);

    write_cache(&journal, &json!({"clusters": []}));
    assert_eq!(load_discovery_cache(&journal.0), None);

    write_cache(&journal, &json!(["not-an-object"]));
    assert_eq!(load_discovery_cache(&journal.0), None);
}

#[test]
fn discovery_cache_read_returns_a_valid_cache_without_rewriting_it() {
    let journal = TempJournal::new();
    let cache = json!({"clusters": {"7": [{"day": "20260101"}]}, "generated_at": "now"});
    write_cache(&journal, &cache);

    assert_eq!(load_discovery_cache(&journal.0), Some(cache));
}

#[test]
fn canonical_members_sort_the_shared_provenance_type() {
    let raw = vec![
        json!({
            "day": "20260101", "stream": "mic", "segment_key": "seg-b",
            "source": "audio", "sentence_id": 2,
        }),
        json!({
            "day": "20260101", "stream": "mic", "segment_key": "seg-a",
            "source": "audio", "sentence_id": 1,
        }),
    ];

    assert_eq!(
        canonical_members(&raw).unwrap(),
        vec![
            MemberProvenance {
                day: "20260101".into(),
                stream_layout: SegmentLayout::Named,
                stream: "mic".into(),
                segment_key: "seg-a".into(),
                source: "audio".into(),
                sentence_id: 1,
            },
            MemberProvenance {
                day: "20260101".into(),
                stream_layout: SegmentLayout::Named,
                stream: "mic".into(),
                segment_key: "seg-b".into(),
                source: "audio".into(),
                sentence_id: 2,
            },
        ],
    );
}

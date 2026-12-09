// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! End-to-end SQLite FTS5 (`unicode61`) search and fetch tests for Simplified
//! Mandarin transcripts with unspaced Han text, mixed Mandarin/English terms,
//! spoken clock phrases, and multi-speaker attribution.
//!
//! All transcripts in this test are freshly authored synthetic fixtures.
//! These tests intentionally verify the unmodified `unicode61` tokenizer
//! contract without adding a CJK word-segmentation tokenizer or schema change:
//! punctuation- or space-delimited Han runs, prefix queries, and mixed Latin
//! terms hit cleanly while interior substrings inside continuous unspaced Han
//! clauses miss.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::dispatch::{McpProbeError, run_mcp_probe};
use crate::permissions::{PermissionStore, ReadPermission, ReadScope};

const CONNECTION: &str = "bearer:speech-search-mandarin-test";
const FACET_MAIN: &str = "123e4567-e89b-42d3-a456-426614174022";

fn fixture(prefix: &str) -> tempfile::TempDir {
    let journal = tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(crate::test_scratch())
        .unwrap();
    fs::create_dir_all(journal.path().join("config")).unwrap();
    fs::write(
        journal.path().join("config/journal.json"),
        json!({"identity": {"name": "Lin Wei", "timezone": "UTC"}}).to_string(),
    )
    .unwrap();
    let facet_dir = journal.path().join("facets").join("daily");
    fs::create_dir_all(&facet_dir).unwrap();
    fs::write(
        facet_dir.join("facet.json"),
        json!({"id": FACET_MAIN, "title": "Daily", "description": "Daily"}).to_string(),
    )
    .unwrap();
    journal
}

fn segment_dir(journal: &Path, day: &str, stream: &str, seg: &str) -> PathBuf {
    let dir = journal.join("chronicle").join(day).join(stream).join(seg);
    fs::create_dir_all(dir.join("talents")).unwrap();
    dir
}

fn add_entity(journal: &Path, id: &str, name: &str, principal: bool) {
    let dir = journal.join("entities").join(id);
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("entity.json"),
        json!({"id": id, "name": name, "type": "Person", "is_principal": principal}).to_string(),
    )
    .unwrap();
    let link = journal.join("facets/daily/entities").join(id);
    fs::create_dir_all(&link).unwrap();
    fs::write(
        link.join("entity.json"),
        json!({"entity_id": id}).to_string(),
    )
    .unwrap();
}

fn grant(journal: &Path, categories: &[&str], scope: ReadScope) {
    PermissionStore::open(journal)
        .set_permission(
            CONNECTION,
            ReadPermission {
                categories: categories.iter().map(|c| (*c).to_owned()).collect(),
                scope,
            },
        )
        .unwrap();
}

fn probe(journal: &Path, tool: &str, arguments: Value) -> Result<Value, McpProbeError> {
    run_mcp_probe(journal, CONNECTION, tool, &arguments)
}

#[test]
fn mandarin_fts5_unicode61_search_hits_misses_and_speaker_filtering() {
    let journal = fixture("solstone-mcp-speech-mandarin-");
    add_entity(journal.path(), "lin_wei", "Lin Wei", true);
    add_entity(journal.path(), "chen_mei", "Chen Mei", false);
    add_entity(journal.path(), "zhou_han", "Zhou Han", false);

    // Freshly authored synthetic mixed Mandarin/English dialogue with spoken clock phrases.
    let seg_dialogue = segment_dir(journal.path(), "20260412", "talk", "090000_040");
    fs::write(
        seg_dialogue.join("talents/facets.json"),
        json!([{"facet": "daily"}]).to_string(),
    )
    .unwrap();
    fs::write(
        seg_dialogue.join("audio.jsonl"),
        concat!(
            "{\"raw\":\"synthetic-mandarin-dialogue.wav\",\"timing_granularity\":\"token_starts\"}\n",
            "{\"sentence_id\":1,\"start\":\"09:00:01\",\"speaker\":1,\"text\":\"样品容器的 pH 指标稳定，明天上午九点二十五复检。\"}\n",
            "{\"sentence_id\":2,\"start\":\"09:00:15\",\"speaker\":2,\"text\":\"我先把 East Bay 站点的 Docker 服务日志归档，下午三点十五分同步。\"}\n",
            "{\"sentence_id\":3,\"start\":\"09:00:28\",\"speaker\":1,\"text\":\"请顺便确认化学品存储清单已经完成备份。\"}\n",
            "{\"sentence_id\":4,\"start\":\"09:00:35\",\"speaker\":2,\"text\":\"已经核对过 West Park 线路状态，没有异常。\"}\n",
        ),
    )
    .unwrap();
    fs::write(
        seg_dialogue.join("talents/speaker_labels.json"),
        json!({
            "attribution_policy": 2,
            "labels": [
                {"sentence_id": 1, "speaker": "chen_mei", "method": "acoustic", "confidence": "high", "attribution_policy": 2},
                {"sentence_id": 2, "speaker": "zhou_han", "method": "acoustic", "confidence": "high", "attribution_policy": 2},
                {"sentence_id": 3, "speaker": "chen_mei", "method": "acoustic", "confidence": "high", "attribution_policy": 2},
                {"sentence_id": 4, "speaker": "zhou_han", "method": "acoustic", "confidence": "high", "attribution_policy": 2}
            ]
        })
        .to_string(),
    )
    .unwrap();

    solstone_core_indexer_store::scan::scan_journal(journal.path(), true).unwrap();
    grant(
        journal.path(),
        &["transcripts", "entities"],
        ReadScope::WholeJournal,
    );

    // 1. Mixed English terms (case-insensitive under unicode61), exact punctuation- or
    //    space-delimited Han runs, and prefix queries HIT and return exact fetched text/time.
    for (query, expected_time, expected_substr) in [
        ("pH", "09:00:01", "pH 指标稳定"),
        ("ph", "09:00:01", "pH 指标稳定"),
        ("East", "09:00:15", "East Bay"),
        ("Bay", "09:00:15", "East Bay"),
        ("Docker", "09:00:15", "Docker 服务日志归档"),
        ("docker", "09:00:15", "Docker 服务日志归档"),
        ("West", "09:00:35", "West Park"),
        ("Park", "09:00:35", "West Park"),
        ("样品容器的", "09:00:01", "样品容器的 pH 指标稳定"),
        ("明天上午九点二十五复检", "09:00:01", "九点二十五"),
        ("明天上午*", "09:00:01", "九点二十五"),
        ("线路状态", "09:00:35", "West Park 线路状态"),
        ("没有异常", "09:00:35", "没有异常"),
        ("请顺便确认*", "09:00:28", "化学品存储清单"),
    ] {
        let res = probe(journal.path(), "search", json!({"query": query})).unwrap();
        let hits = res["results"].as_array().unwrap();
        assert_eq!(hits.len(), 1, "expected 1 hit for query={query:?}: {res}");
        assert_eq!(hits[0]["time"], expected_time, "query={query:?}");
        let fetched = probe(
            journal.path(),
            "fetch",
            json!({"reference": hits[0]["reference"]}),
        )
        .unwrap();
        assert!(
            fetched["text"].as_str().unwrap().contains(expected_substr),
            "fetch for query={query:?} missing {expected_substr:?}: {fetched}"
        );
    }

    // 2. Interior unspaced Han substrings (glued inside continuous Han runs with no space
    //    or punctuation boundary) MISS under unmodified SQLite FTS5 unicode61.
    for miss_query in [
        "化学品",
        "存储清单",
        "九点二十五",
        "三点十五分",
        "核对",
        "状态",
        "日志归档",
    ] {
        let res = probe(journal.path(), "search", json!({"query": miss_query})).unwrap();
        let hits = res["results"].as_array().unwrap();
        assert_eq!(
            hits.len(),
            0,
            "interior unspaced Han term {miss_query:?} unexpectedly matched under unicode61: {res}"
        );
    }

    // 3. Speaker-scoped Mandarin search hits the speaking participant and returns 0 for the other.
    let chen_ph = probe(
        journal.path(),
        "search",
        json!({"query": "pH", "speaker": "Chen Mei"}),
    )
    .unwrap();
    let chen_hits = chen_ph["results"].as_array().unwrap();
    assert_eq!(chen_hits.len(), 1, "{chen_ph}");
    assert_eq!(chen_hits[0]["speaker"], "Chen Mei");
    assert_eq!(chen_hits[0]["time"], "09:00:01");

    let zhou_ph = probe(
        journal.path(),
        "search",
        json!({"query": "pH", "speaker": "Zhou Han"}),
    )
    .unwrap();
    assert_eq!(zhou_ph["results"].as_array().unwrap().len(), 0);

    let zhou_docker = probe(
        journal.path(),
        "search",
        json!({"query": "Docker", "speaker": "Zhou Han"}),
    )
    .unwrap();
    let zhou_hits = zhou_docker["results"].as_array().unwrap();
    assert_eq!(zhou_hits.len(), 1, "{zhou_docker}");
    assert_eq!(zhou_hits[0]["speaker"], "Zhou Han");
    assert_eq!(zhou_hits[0]["time"], "09:00:15");

    let chen_docker = probe(
        journal.path(),
        "search",
        json!({"query": "Docker", "speaker": "Chen Mei"}),
    )
    .unwrap();
    assert_eq!(chen_docker["results"].as_array().unwrap().len(), 0);
}

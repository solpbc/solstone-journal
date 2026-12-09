// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! End-to-end SQLite FTS5 (`unicode61`) search and fetch tests for Burmese
//! transcripts with unspaced Myanmar text, mixed Burmese/English terms, and
//! multi-speaker attribution.
//!
//! These tests intentionally verify the unmodified `unicode61` tokenizer
//! contract without adding a Burmese word-segmentation tokenizer or schema
//! change: exact Burmese tokens, prefixes, verbatim Latin terms, and interior
//! Burmese words bounded by Myanmar combining marks (`Mn`/`Mc`) match, while
//! interior unspaced Myanmar substrings glued directly to adjacent bare `Lo`
//! consonants miss.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::dispatch::{McpProbeError, run_mcp_probe};
use crate::permissions::{PermissionStore, ReadPermission, ReadScope};

const CONNECTION: &str = "bearer:speech-search-burmese-test";
const FACET_MAIN: &str = "123e4567-e89b-42d3-a456-426614174029";

fn fixture(prefix: &str) -> tempfile::TempDir {
    let journal = tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(crate::test_scratch())
        .unwrap();
    fs::create_dir_all(journal.path().join("config")).unwrap();
    fs::write(
        journal.path().join("config/journal.json"),
        json!({"identity": {"name": "Kyaw Min", "timezone": "UTC"}}).to_string(),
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
fn burmese_fts5_unicode61_search_hits_misses_and_speaker_filtering() {
    let journal = fixture("solstone-mcp-speech-burmese-");
    add_entity(journal.path(), "kyaw_min", "Kyaw Min", true);
    add_entity(journal.path(), "thura_aung", "Thura Aung", false);
    add_entity(journal.path(), "su_myat", "Su Myat", false);

    // Separately authored synthetic Burmese + English multi-speaker dialogue.
    let seg_dialogue = segment_dir(journal.path(), "20260412", "talk", "140000_032");
    fs::write(
        seg_dialogue.join("talents/facets.json"),
        json!([{"facet": "daily"}]).to_string(),
    )
    .unwrap();
    fs::write(
        seg_dialogue.join("audio.jsonl"),
        concat!(
            "{\"raw\":\"synthetic-burmese-dialogue.wav\",\"timing_granularity\":\"token_starts\"}\n",
            "{\"sentence_id\":1,\"start\":\"14:00:01\",\"speaker\":1,\"text\":\"မနက်ဖြန်အစည်းအဝေးမှာ USGS အစီရင်ခံစာနဲ့ Apple စက်ပစ္စည်းအသစ်အကြောင်းဆွေးနွေးမယ်။\"}\n",
            "{\"sentence_id\":2,\"start\":\"14:00:09\",\"speaker\":2,\"text\":\"ဟုတ်ကဲ့ဒီနေ့အလုပ်ကိစ္စကမဟုတ်ဘူးမနက်ဖြန်မှစမယ်။\"}\n",
            "{\"sentence_id\":3,\"start\":\"14:00:18\",\"speaker\":1,\"text\":\"ရန်ကုန်ကနေ မန္တလေးအထိ ရထားလက်မှတ်ဝယ်ပြီးပြီ။\"}\n",
            "{\"sentence_id\":4,\"start\":\"14:00:26\",\"speaker\":2,\"text\":\"ကော်ဖီဆိုင်မှာဆုံကြမယ်။\"}\n",
        ),
    )
    .unwrap();
    fs::write(
        seg_dialogue.join("talents/speaker_labels.json"),
        json!({
            "attribution_policy": 2,
            "labels": [
                {"sentence_id": 1, "speaker": "thura_aung", "method": "acoustic", "confidence": "high", "attribution_policy": 2},
                {"sentence_id": 2, "speaker": "su_myat", "method": "acoustic", "confidence": "high", "attribution_policy": 2},
                {"sentence_id": 3, "speaker": "thura_aung", "method": "acoustic", "confidence": "high", "attribution_policy": 2},
                {"sentence_id": 4, "speaker": "su_myat", "method": "acoustic", "confidence": "high", "attribution_policy": 2}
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

    // 1. Verbatim Latin terms, exact Burmese phrases, prefix queries, and combining-mark-delimited
    //    interior Burmese words HIT cleanly under unmodified FTS5 unicode61.
    for (query, expected_time, expected_substr) in [
        ("USGS", "14:00:01", "USGS"),
        ("usgs", "14:00:01", "USGS"),
        ("Apple", "14:00:01", "Apple"),
        ("အစီရင်ခံစာ", "14:00:01", "အစီရင်ခံစာ"),
        ("ပစ္စည်း", "14:00:01", "စက်ပစ္စည်း"),
        ("အသစ်", "14:00:01", "အသစ်"),
        ("ဆွေးနွေးမယ်", "14:00:01", "ဆွေးနွေးမယ်"),
        ("မန္တလေး", "14:00:18", "မန္တလေးအထိ"),
        ("ရန်ကုန်*", "14:00:18", "ရန်ကုန်ကနေ"),
        ("ကော်ဖီဆိုင်", "14:00:26", "ကော်ဖီဆိုင်မှာ"),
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

    // 2. Interior unspaced Myanmar substrings glued to a preceding bare Lo consonant
    //    (e.g. `ကမ`+`ဟုတ်ဘူး`, `မန္တ`+`လေး`, `အ`+`လုပ်`, `ရ`+`ထား`, `စ`+`ကမဟုတ်`)
    //    MISS (0 hits) under unmodified FTS5 unicode61 even after relaxed-prefix rungs.
    for miss_query in ["ဟုတ်ဘူး", "လေး", "လုပ်", "ထား", "ကမဟုတ်"]
    {
        let res = probe(journal.path(), "search", json!({"query": miss_query})).unwrap();
        let hits = res["results"].as_array().unwrap();
        assert_eq!(
            hits.len(),
            0,
            "interior Lo-glued Burmese substring {miss_query:?} unexpectedly matched under unicode61: {res}"
        );
    }

    // 2b. A combining-mark-preceded Burmese word whose final Lo consonant glues into the
    //     next word (`အလုပ်` + `ကိစ္စ` + `ကမဟုတ်`) misses strict matching and resolves only
    //     via the query ladder's relaxed prefix rung (`relaxed: true`).
    let relaxed_prefix = probe(journal.path(), "search", json!({"query": "ကိစ္စ"})).unwrap();
    assert_eq!(relaxed_prefix["relaxed"], json!(true), "{relaxed_prefix}");
    assert_eq!(
        relaxed_prefix["results"].as_array().unwrap().len(),
        1,
        "{relaxed_prefix}"
    );
    assert_eq!(relaxed_prefix["results"][0]["time"], "14:00:09");

    // 3. Speaker-scoped Burmese & mixed-Latin search positive and negative twins.
    let thura_usgs = probe(
        journal.path(),
        "search",
        json!({"query": "USGS", "speaker": "Thura Aung"}),
    )
    .unwrap();
    let thura_hits = thura_usgs["results"].as_array().unwrap();
    assert_eq!(thura_hits.len(), 1, "{thura_usgs}");
    assert_eq!(thura_hits[0]["speaker"], "Thura Aung");

    let su_usgs = probe(
        journal.path(),
        "search",
        json!({"query": "USGS", "speaker": "Su Myat"}),
    )
    .unwrap();
    assert_eq!(su_usgs["results"].as_array().unwrap().len(), 0);

    let su_coffee = probe(
        journal.path(),
        "search",
        json!({"query": "ကော်ဖီဆိုင်", "speaker": "Su Myat"}),
    )
    .unwrap();
    let su_hits = su_coffee["results"].as_array().unwrap();
    assert_eq!(su_hits.len(), 1, "{su_coffee}");
    assert_eq!(su_hits[0]["speaker"], "Su Myat");
    assert_eq!(su_hits[0]["time"], "14:00:26");

    let thura_coffee = probe(
        journal.path(),
        "search",
        json!({"query": "ကော်ဖီဆိုင်", "speaker": "Thura Aung"}),
    )
    .unwrap();
    assert_eq!(thura_coffee["results"].as_array().unwrap().len(), 0);
}

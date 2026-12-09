// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! End-to-end SQLite FTS5 (`unicode61`) search and fetch tests for Thai
//! transcripts with unspaced Thai text, mixed Thai/English acronyms, and
//! multi-speaker attribution.
//!
//! These tests intentionally verify the unmodified `unicode61` tokenizer
//! contract without adding a Thai word-segmentation tokenizer or schema change:
//! whitespace-delimited tokens, prefixes, and mixed Latin terms match while
//! interior substrings inside continuous unspaced Thai clauses miss.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::dispatch::{McpProbeError, run_mcp_probe};
use crate::permissions::{PermissionStore, ReadPermission, ReadScope};

const CONNECTION: &str = "bearer:speech-search-thai-test";
const FACET_MAIN: &str = "123e4567-e89b-42d3-a456-426614174021";

fn fixture(prefix: &str) -> tempfile::TempDir {
    let journal = tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(crate::test_scratch())
        .unwrap();
    fs::create_dir_all(journal.path().join("config")).unwrap();
    fs::write(
        journal.path().join("config/journal.json"),
        json!({"identity": {"name": "Niran Somchai", "timezone": "UTC"}}).to_string(),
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
fn thai_fts5_unicode61_search_hits_misses_and_speaker_filtering() {
    let journal = fixture("solstone-mcp-speech-thai-");
    add_entity(journal.path(), "niran_somchai", "Niran Somchai", true);
    add_entity(journal.path(), "suda_chai", "Suda Chai", false);
    add_entity(journal.path(), "kanya_wattana", "Kanya Wattana", false);

    // Public-corpus Thai transcripts: mixed Thai/English (CC BY 4.0 FLEURS)
    // and unspaced conversational Thai (MIT Gowajee).
    let seg_dialogue = segment_dir(journal.path(), "20260410", "talk", "140000_047");
    fs::write(
        seg_dialogue.join("talents/facets.json"),
        json!([{"facet": "daily"}]).to_string(),
    )
    .unwrap();
    fs::write(
        seg_dialogue.join("audio.jsonl"),
        concat!(
            "{\"raw\":\"thai-multivoice-dialogue-v1.wav\",\"timing_granularity\":\"token_starts\"}\n",
            "{\"sentence_id\":1,\"start\":\"14:00:01\",\"speaker\":1,\"text\":\"สกุลเงินที่ใช้อย่างเป็นทางการในฟอล์กแลนด์คือปอนด์ฟอล์กแลนด์ fkp ซึ่งมีมูลค่าเท่ากับหนึ่งปอนด์อังกฤษ gbp\"}\n",
            "{\"sentence_id\":2,\"start\":\"14:00:18\",\"speaker\":2,\"text\":\"จองสิบที่ห้องแอร์สองทุ่มครึ่ง\"}\n",
            "{\"sentence_id\":3,\"start\":\"14:00:27\",\"speaker\":1,\"text\":\"เมื่อวานนี้มาเทอร์รีได้สาบานต่อสภาการเลือกตั้งเฉพาะการ\"}\n",
            "{\"sentence_id\":4,\"start\":\"14:00:32\",\"speaker\":1,\"text\":\"c ep ใหม่ที่มีสมาชิกเก้าคน\"}\n",
            "{\"sentence_id\":5,\"start\":\"14:00:41\",\"speaker\":2,\"text\":\"หิวไส้จะขาดแล้วอะไรก็ได้\"}\n",
            "{\"sentence_id\":6,\"start\":\"14:00:45\",\"speaker\":2,\"text\":\"จานนึง\"}\n",
        ),
    )
    .unwrap();
    fs::write(
        seg_dialogue.join("talents/speaker_labels.json"),
        json!({
            "attribution_policy": 2,
            "labels": [
                {"sentence_id": 1, "speaker": "suda_chai", "method": "acoustic", "confidence": "high", "attribution_policy": 2},
                {"sentence_id": 2, "speaker": "kanya_wattana", "method": "acoustic", "confidence": "high", "attribution_policy": 2},
                {"sentence_id": 3, "speaker": "suda_chai", "method": "acoustic", "confidence": "high", "attribution_policy": 2},
                {"sentence_id": 4, "speaker": "suda_chai", "method": "acoustic", "confidence": "high", "attribution_policy": 2},
                {"sentence_id": 5, "speaker": "kanya_wattana", "method": "acoustic", "confidence": "high", "attribution_policy": 2},
                {"sentence_id": 6, "speaker": "kanya_wattana", "method": "acoustic", "confidence": "high", "attribution_policy": 2}
            ]
        })
        .to_string(),
    )
    .unwrap();

    let seg_science = segment_dir(journal.path(), "20260410", "talk", "141000_009");
    fs::write(
        seg_science.join("talents/facets.json"),
        json!([{"facet": "daily"}]).to_string(),
    )
    .unwrap();
    fs::write(
        seg_science.join("audio.jsonl"),
        concat!(
            "{\"raw\":\"fleurs-th_th-test-93.wav\",\"timing_granularity\":\"token_starts\"}\n",
            "{\"sentence_id\":1,\"start\":\"14:10:01\",\"speaker\":1,\"text\":\"สิ่งนี้เรียกว่าค่า pH ของสารเคมีคุณสามารถสร้างตัวระบุได้โดยใช้น้ำกะหล่ำปลีแดง\"}\n",
        ),
    )
    .unwrap();
    fs::write(
        seg_science.join("talents/speaker_labels.json"),
        json!({
            "attribution_policy": 2,
            "labels": [
                {"sentence_id": 1, "speaker": "suda_chai", "method": "acoustic", "confidence": "high", "attribution_policy": 2}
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

    // 1. Mixed English acronyms, exact whitespace-delimited Thai tokens, prefix queries,
    //    and interior Thai words coincidentally bounded by Unicode Mn combining marks
    //    (e.g. `ห้องแอร์` bounded by `ี`/`่` before and `์` after; `ฟอล์กแลนด์` after `ปอนด์`)
    //    HIT under unmodified FTS5 unicode61.
    for (query, expected_time, expected_substr) in [
        ("fkp", "14:00:01", "fkp"),
        ("gbp", "14:00:01", "gbp"),
        ("pH", "14:10:01", "pH"),
        ("ph", "14:10:01", "pH"),
        ("ep", "14:00:32", "c ep"),
        ("จานนึง", "14:00:45", "จานนึง"),
        ("ห้องแอร์", "14:00:18", "จองสิบที่ห้องแอร์สองทุ่มครึ่ง"),
        ("ฟอล์กแลนด์", "14:00:01", "ปอนด์ฟอล์กแลนด์"),
        ("จองสิบที่ห้องแอร์สองทุ่มครึ่ง", "14:00:18", "จองสิบที่ห้องแอร์สองทุ่มครึ่ง"),
        ("จองสิบที่*", "14:00:18", "จองสิบที่ห้องแอร์สองทุ่มครึ่ง"),
        ("ของสารเคมี*", "14:10:01", "ของสารเคมี"),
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

    // 2. Interior Thai words glued to preceding Lo consonants or spacing vowels
    //    (e.g. `ของ`+`สารเคมี`, `ำ`+`กะหล่ำปลี`, `สภาการ`+`เลือกตั้ง`, `ตั้ง`+`เฉพาะการ`)
    //    MISS under unmodified FTS5 unicode61.
    for miss_query in ["สารเคมี", "กะหล่ำปลี", "เลือกตั้ง", "เฉพาะการ"]
    {
        let res = probe(journal.path(), "search", json!({"query": miss_query})).unwrap();
        let hits = res["results"].as_array().unwrap();
        assert_eq!(
            hits.len(),
            0,
            "interior unspaced Thai term {miss_query:?} unexpectedly matched under unicode61: {res}"
        );
    }

    // 3. Speaker-scoped Thai search attributes turns cleanly to the speaking participant.
    let suda_fkp = probe(
        journal.path(),
        "search",
        json!({"query": "fkp", "speaker": "Suda Chai"}),
    )
    .unwrap();
    let suda_hits = suda_fkp["results"].as_array().unwrap();
    assert_eq!(suda_hits.len(), 1, "{suda_fkp}");
    assert_eq!(suda_hits[0]["speaker"], "Suda Chai");

    let kanya_fkp = probe(
        journal.path(),
        "search",
        json!({"query": "fkp", "speaker": "Kanya Wattana"}),
    )
    .unwrap();
    assert_eq!(kanya_fkp["results"].as_array().unwrap().len(), 0);

    let kanya_dish = probe(
        journal.path(),
        "search",
        json!({"query": "จานนึง", "speaker": "Kanya Wattana"}),
    )
    .unwrap();
    let kanya_hits = kanya_dish["results"].as_array().unwrap();
    assert_eq!(kanya_hits.len(), 1, "{kanya_dish}");
    assert_eq!(kanya_hits[0]["speaker"], "Kanya Wattana");
    assert_eq!(kanya_hits[0]["time"], "14:00:45");

    let suda_dish = probe(
        journal.path(),
        "search",
        json!({"query": "จานนึง", "speaker": "Suda Chai"}),
    )
    .unwrap();
    assert_eq!(suda_dish["results"].as_array().unwrap().len(), 0);
}

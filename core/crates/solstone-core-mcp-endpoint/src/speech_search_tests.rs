// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! End-to-end MCP boundary, speaker display, clock, link, and BM25 ranking tests
//! for indexed speech transcripts.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use solstone_core_indexer_query::{AdmittedCategory, ConnectionScope};
use solstone_core_possible_names::{Sidecar, SidecarEntry, SidecarSource, source_sha256};

use crate::dispatch::{McpProbeError, run_mcp_probe};
use crate::permissions::{
    ConnectionReadSnapshot, PermissionDecision, PermissionStore, ReadPermission, ReadScope,
    evaluate_connection_read,
};

const CONNECTION: &str = "bearer:speech-search-test";
const FACET_A: &str = "123e4567-e89b-42d3-a456-426614174010";
const FACET_B: &str = "123e4567-e89b-42d3-a456-426614174011";

fn fixture(prefix: &str) -> tempfile::TempDir {
    let journal = tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(crate::test_scratch())
        .unwrap();
    fs::create_dir_all(journal.path().join("config")).unwrap();
    fs::write(
        journal.path().join("config/journal.json"),
        json!({"identity": {"name": "William Shakespeare", "timezone": "UTC"}}).to_string(),
    )
    .unwrap();
    for (name, id, title) in [("alpha", FACET_A, "Alpha"), ("beta", FACET_B, "Beta")] {
        let dir = journal.path().join("facets").join(name);
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("facet.json"),
            json!({"id": id, "title": title, "description": title}).to_string(),
        )
        .unwrap();
    }
    journal
}

fn segment_dir(journal: &Path, day: &str, stream: &str, seg: &str) -> PathBuf {
    let dir = journal.join("chronicle").join(day).join(stream).join(seg);
    fs::create_dir_all(dir.join("talents")).unwrap();
    dir
}

fn add_entity(journal: &Path, id: &str, name: &str, principal: bool, facet: &str) {
    let dir = journal.join("entities").join(id);
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("entity.json"),
        json!({"id": id, "name": name, "type": "Person", "is_principal": principal}).to_string(),
    )
    .unwrap();
    let link = journal.join("facets").join(facet).join("entities").join(id);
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
fn speech_search_enforces_transcripts_permission_chosen_facets_and_deletion() {
    let journal = fixture("solstone-mcp-speech-boundary-");
    let alpha_dir = segment_dir(journal.path(), "20250220", "talk", "163500_720");
    fs::write(
        alpha_dir.join("talents/facets.json"),
        json!([{"facet": "alpha"}]).to_string(),
    )
    .unwrap();
    fs::write(
        alpha_dir.join("audio.jsonl"),
        concat!(
            "{\"raw\":\"audio.flac\"}\n",
            "{\"start\":\"16:37:14\",\"speaker\":1,\"text\":\"false beards in the tiring house\"}\n",
        ),
    )
    .unwrap();

    let beta_dir = segment_dir(journal.path(), "20250220", "talk", "173500_720");
    fs::write(
        beta_dir.join("talents/facets.json"),
        json!([{"facet": "beta"}]).to_string(),
    )
    .unwrap();
    fs::write(
        beta_dir.join("audio.jsonl"),
        concat!(
            "{\"raw\":\"audio.flac\"}\n",
            "{\"start\":\"17:37:14\",\"speaker\":1,\"text\":\"false beards secret beta remark\"}\n",
        ),
    )
    .unwrap();

    let unassigned_dir = segment_dir(journal.path(), "20250220", "talk", "183500_720");
    fs::write(
        unassigned_dir.join("audio.jsonl"),
        concat!(
            "{\"raw\":\"audio.flac\"}\n",
            "{\"start\":\"18:37:14\",\"speaker\":1,\"text\":\"false beards unassigned remark\"}\n",
        ),
    )
    .unwrap();

    solstone_core_indexer_store::scan::scan_journal(journal.path(), true).unwrap();

    // 1. Without transcripts permission (even with facets + entities), zero speech results leak.
    grant(
        journal.path(),
        &["facets", "entities"],
        ReadScope::WholeJournal,
    );
    let denied = probe(journal.path(), "search", json!({"query": "beards"})).unwrap();
    assert_eq!(denied["results"].as_array().unwrap().len(), 0);

    // 2. With transcripts permission limited to alpha, only alpha matches.
    grant(
        journal.path(),
        &["transcripts"],
        ReadScope::Facets {
            ids: vec![FACET_A.to_owned()],
        },
    );
    let scoped = probe(journal.path(), "search", json!({"query": "beards"})).unwrap();
    let hits = scoped["results"].as_array().unwrap();
    assert_eq!(hits.len(), 1, "{scoped}");
    assert_eq!(hits[0]["time"], "16:37:14");
    assert!(hits[0]["snippet"].as_str().unwrap().contains("tiring"));
    let alpha_ref = hits[0]["reference"].as_str().unwrap().to_owned();

    // 3. Removing the transcript file after indexing drops the hit live on search and fetch.
    fs::remove_file(alpha_dir.join("audio.jsonl")).unwrap();
    let after_delete = probe(journal.path(), "search", json!({"query": "beards"})).unwrap();
    assert_eq!(after_delete["results"].as_array().unwrap().len(), 0);
    assert!(probe(journal.path(), "fetch", json!({"reference": alpha_ref})).is_err());
}

#[test]
fn speech_search_and_fetch_match_get_transcript_speaker_display_clock_links_and_possible_names() {
    let journal = fixture("solstone-mcp-speech-display-");
    add_entity(
        journal.path(),
        "william_shakespeare",
        "William Shakespeare",
        true,
        "alpha",
    );
    add_entity(
        journal.path(),
        "nick_sorrell",
        "Nick Sorrell",
        false,
        "alpha",
    );
    add_entity(
        journal.path(),
        "robert_southwell",
        "Robert Southwell",
        false,
        "alpha",
    );

    let dir = segment_dir(journal.path(), "20250220", "talk", "163500_720");
    fs::write(
        dir.join("talents/facets.json"),
        json!([{"facet": "alpha"}]).to_string(),
    )
    .unwrap();
    fs::write(
        dir.join("audio.jsonl"),
        concat!(
            "{\"raw\":\"audio.flac\"}\n",
            "{\"start\":\"16:37:14\",\"speaker\":\"nick_sorrell\",\"sentence_id\":1,\"text\":\"false beards for Fryer tonight\"}\n",
            "{\"start\":\"16:38:02\",\"speaker\":\"(the templar)\",\"sentence_id\":2,\"text\":\"benchers knew the verses by heart\"}\n",
            "{\"start\":\"16:39:05\",\"speaker\":1,\"sentence_id\":3,\"text\":\"cleared speaker fallback check\"}\n",
            "{\"start\":\"16:39:06\",\"speaker\":2,\"sentence_id\":4,\"text\":\"polished fiddle string\"}\n",
        ),
    )
    .unwrap();
    fs::write(
        dir.join("talents/speaker_labels.json"),
        json!({"labels": [
            {"sentence_id": 1, "speaker": "nick_sorrell", "method": "acoustic", "confidence":"high","attribution_policy":2},
            {"sentence_id": 3, "speaker": "william_shakespeare", "method": "user_assigned"},
            {"sentence_id": 4, "speaker": null, "candidate":"nick_sorrell","method": "acoustic","confidence":"medium"}
        ]})
        .to_string(),
    )
    .unwrap();
    // Owner explicitly clears sentence 3 back to anonymous (null).
    let cleared_sha = {
        use sha2::{Digest, Sha256};
        format!("{:x}", Sha256::digest(b"cleared speaker fallback check"))
    };
    fs::write(
        dir.join("talents/owner_line_labels.json"),
        json!({
            "version": 1,
            "entries": [{
                "source": "audio",
                "sentence_id": 3,
                "start": "16:39:05",
                "text_sha256": cleared_sha,
                "speaker": null,
                "set_at": "2026-11-25T00:00:00Z"
            }]
        })
        .to_string(),
    )
    .unwrap();

    let sidecar = Sidecar::new(
        "test-1",
        SidecarSource {
            file: "audio.jsonl".to_owned(),
            sha256: source_sha256(&dir, "audio.jsonl").unwrap(),
        },
        "rev",
        1,
        vec![SidecarEntry {
            sentence: 1,
            start_byte: "false beards for ".len(),
            end_byte: "false beards for Fryer".len(),
            heard: "Fryer".to_owned(),
            entity_id: "robert_southwell".to_owned(),
            name: "Robert Southwell".to_owned(),
        }],
    );
    fs::write(
        dir.join("talents/possible_names.json"),
        serde_json::to_string(&sidecar).unwrap(),
    )
    .unwrap();

    // Untimed recording omits `time` and sets `untimed: true`.
    let untimed_dir = segment_dir(journal.path(), "20250221", "talk", "100000_300");
    fs::write(
        untimed_dir.join("talents/facets.json"),
        json!([{"facet": "alpha"}]).to_string(),
    )
    .unwrap();
    fs::write(
        untimed_dir.join("audio.jsonl"),
        concat!(
            "{\"raw\":\"audio.flac\",\"untimed\":true}\n",
            "{\"start\":\"10:01:00\",\"speaker\":1,\"text\":\"untimed lantern rehearsal\"}\n",
        ),
    )
    .unwrap();

    solstone_core_indexer_store::scan::scan_journal(journal.path(), true).unwrap();

    // Transcripts WITHOUT entities: human-readable voice name shows, possible_names does NOT leak.
    grant(journal.path(), &["transcripts"], ReadScope::WholeJournal);
    let beards = probe(journal.path(), "search", json!({"query": "beards"})).unwrap();
    let hit = &beards["results"].as_array().unwrap()[0];
    assert_eq!(hit["speaker"], "Nick Sorrell");
    assert_eq!(hit["time"], "16:37:14");
    assert!(!hit["snippet"].as_str().unwrap().contains("nick_sorrell"));
    assert!(
        !hit["snippet"]
            .as_str()
            .unwrap()
            .contains("Robert Southwell")
    );
    assert!(
        hit["link"]
            .as_str()
            .unwrap()
            .starts_with("https://go.solstone.app/j#")
    );
    assert!(!hit["segments"].as_array().unwrap().is_empty());

    let fetched = probe(
        journal.path(),
        "fetch",
        json!({"reference": hit["reference"]}),
    )
    .unwrap();
    assert_eq!(fetched["speaker"], "Nick Sorrell");
    assert_eq!(fetched["time"], "16:37:14");
    assert!(
        fetched["link"]
            .as_str()
            .unwrap()
            .starts_with("https://go.solstone.app/j#")
    );
    assert!(!fetched["text"].as_str().unwrap().contains("nick_sorrell"));
    assert!(
        !fetched["text"]
            .as_str()
            .unwrap()
            .contains("Robert Southwell")
    );

    let results = probe(
        journal.path(),
        "search",
        json!({"query":"polished fiddle string"}),
    )
    .unwrap();
    let maybe = &results["results"][0];
    assert_eq!(
        maybe["speaker_candidate"],
        json!({"state":"maybe","name":"Nick Sorrell"})
    );
    assert_eq!(maybe["speaker"], "Speaker 2");
    let fetched = probe(
        journal.path(),
        "fetch",
        json!({"reference":maybe["reference"]}),
    )
    .unwrap();
    assert_eq!(fetched["speaker_candidate"], maybe["speaker_candidate"]);
    // Unnamed parenthetical speaker preserved verbatim.
    let templar = probe(journal.path(), "search", json!({"query": "benchers"})).unwrap();
    let templar_hit = &templar["results"].as_array().unwrap()[0];
    assert_eq!(templar_hit["speaker"], "(the templar)");
    assert_eq!(templar_hit["time"], "16:38:02");

    // Owner-cleared line falls back to anonymous speaker, matching get_transcript.
    let cleared = probe(journal.path(), "search", json!({"query": "fallback check"})).unwrap();
    let cleared_hit = &cleared["results"].as_array().unwrap()[0];
    assert_eq!(cleared_hit["speaker"], "Speaker 1");
    assert!(!cleared_hit["snippet"].as_str().unwrap().contains("William"));

    // Untimed recording carries untimed: true and omits time.
    let untimed = probe(
        journal.path(),
        "search",
        json!({"query": "lantern rehearsal"}),
    )
    .unwrap();
    let untimed_hit = &untimed["results"].as_array().unwrap()[0];
    assert_eq!(untimed_hit["untimed"], true);
    assert!(untimed_hit.get("time").is_none());

    // Transcripts WITH entities: possible_names annotation appears on both search and fetch.
    grant(
        journal.path(),
        &["transcripts", "entities"],
        ReadScope::WholeJournal,
    );
    let beards_with_entities = probe(journal.path(), "search", json!({"query": "beards"})).unwrap();
    let speech_hit = beards_with_entities["results"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row.get("possible_name").is_none())
        .expect("speech line hit");
    assert!(
        speech_hit["snippet"]
            .as_str()
            .unwrap()
            .contains("Robert Southwell"),
        "{speech_hit}"
    );
    let fetched_with_entities = probe(
        journal.path(),
        "fetch",
        json!({"reference": speech_hit["reference"]}),
    )
    .unwrap();
    assert!(
        fetched_with_entities["text"]
            .as_str()
            .unwrap()
            .contains("Robert Southwell"),
        "{fetched_with_entities}"
    );
}

#[test]
fn speech_search_handles_split_audio_and_named_transcript_files() {
    let journal = fixture("solstone-mcp-speech-split-");
    let split_dir = segment_dir(journal.path(), "20250301", "talk", "110000_300");
    fs::write(
        split_dir.join("mic_audio.jsonl"),
        "{\"start\":\"11:01:02\",\"speaker\":1,\"text\":\"split microphone phrase\"}\n",
    )
    .unwrap();
    fs::write(
        split_dir.join("sys_audio.jsonl"),
        "{\"start\":\"11:02:03\",\"text\":\"split computer audio phrase\"}\n",
    )
    .unwrap();
    let named_dir = segment_dir(journal.path(), "20250301", "talk", "120000_300");
    fs::write(
        named_dir.join("session_transcript.jsonl"),
        "{\"start\":\"12:03:04\",\"speaker\":2,\"text\":\"named transcript phrase\"}\n",
    )
    .unwrap();

    solstone_core_indexer_store::scan::scan_journal(journal.path(), true).unwrap();
    grant(journal.path(), &["transcripts"], ReadScope::WholeJournal);

    for (query, expected_time, expected_speaker) in [
        ("microphone phrase", "11:01:02", "Speaker 1"),
        ("computer audio phrase", "11:02:03", "Someone else"),
        ("named transcript phrase", "12:03:04", "Speaker 2"),
    ] {
        let res = probe(journal.path(), "search", json!({"query": query})).unwrap();
        let hits = res["results"].as_array().unwrap();
        assert_eq!(hits.len(), 1, "{query}: {res}");
        assert_eq!(hits[0]["time"], expected_time, "{query}");
        assert_eq!(hits[0]["speaker"], expected_speaker, "{query}");
        let fetched = probe(
            journal.path(),
            "fetch",
            json!({"reference": hits[0]["reference"]}),
        )
        .unwrap();
        assert_eq!(fetched["time"], expected_time, "{query}");
        assert_eq!(fetched["speaker"], expected_speaker, "{query}");
    }
}

#[test]
fn mcp_search_ranks_multi_term_relaxed_or_ahead_of_recency_flood_and_paginates_without_dups() {
    let journal = fixture("solstone-mcp-bm25-");
    for day in 1..=10 {
        let dir = segment_dir(
            journal.path(),
            &format!("202512{day:02}"),
            "talk",
            "180000_300",
        );
        fs::write(
            dir.join("talents/audio.md"),
            format!("December day {day} quiet supper at home.\n"),
        )
        .unwrap();
    }
    let feb_dir = segment_dir(journal.path(), "20250220", "talk", "194000_720");
    fs::write(
        feb_dir.join("audio.jsonl"),
        concat!(
            "{\"raw\":\"audio.flac\"}\n",
            "{\"start\":\"19:41:16\",\"speaker\":\"(the templar)\",\"text\":\"Southwell supper stranger verses by heart\"}\n",
        ),
    )
    .unwrap();

    solstone_core_indexer_store::scan::scan_journal(journal.path(), true).unwrap();
    grant(journal.path(), &["transcripts"], ReadScope::WholeJournal);

    let full = probe(
        journal.path(),
        "search",
        json!({"query": "Southwell supper stranger quicksilver", "limit": 20}),
    )
    .unwrap();
    assert_eq!(full["relaxed"], true);
    let full_hits = full["results"].as_array().unwrap();
    assert_eq!(full_hits.len(), 11);
    assert_eq!(full_hits[0]["date"], "20250220");
    assert_eq!(full_hits[0]["time"], "19:41:16");
    assert_eq!(full_hits[0]["speaker"], "(the templar)");

    // Paginate limit=2 via opaque next_cursor and verify zero duplicates and zero skips.
    let mut seen_snippets = Vec::new();
    let mut cursor: Option<String> = None;
    loop {
        let mut args = json!({"query": "Southwell supper stranger quicksilver", "limit": 2});
        if let Some(token) = &cursor {
            args["cursor"] = Value::String(token.clone());
        }
        let page = probe(journal.path(), "search", args).unwrap();
        for row in page["results"].as_array().unwrap() {
            seen_snippets.push((
                row["date"].as_str().unwrap().to_owned(),
                row["snippet"].as_str().unwrap().to_owned(),
            ));
        }
        match page["next_cursor"].as_str() {
            Some(next) => cursor = Some(next.to_owned()),
            None => break,
        }
    }
    let expected: Vec<(String, String)> = full_hits
        .iter()
        .map(|row| {
            (
                row["date"].as_str().unwrap().to_owned(),
                row["snippet"].as_str().unwrap().to_owned(),
            )
        })
        .collect();
    assert_eq!(seen_snippets, expected);
    let unique: BTreeSet<_> = seen_snippets.iter().collect();
    assert_eq!(unique.len(), expected.len());
}

#[test]
fn tools_list_preserves_13_tools_plain_object_root_schemas_and_annotations() {
    let journal = fixture("solstone-mcp-tools-list-");
    let snapshot = ConnectionReadSnapshot {
        categories: [
            AdmittedCategory::Transcripts,
            AdmittedCategory::Messages,
            AdmittedCategory::Facets,
            AdmittedCategory::Entities,
            AdmittedCategory::ScreenText,
            AdmittedCategory::Body,
            AdmittedCategory::WomensHealth,
            AdmittedCategory::Notes,
            AdmittedCategory::Documents,
            AdmittedCategory::Transactions,
            AdmittedCategory::Home,
            AdmittedCategory::Calendar,
            AdmittedCategory::Places,
            AdmittedCategory::Photos,
        ]
        .into_iter()
        .collect(),
        scope: ConnectionScope::WholeJournal,
        generation: 1,
        places_precision: Some(solstone_core_format::content::kinds::PlacesPrecision::Full),
    };
    let listed = crate::registry::advertised_tools_list(
        journal.path(),
        &PermissionDecision::Snapshot(snapshot),
    );
    let tools = listed["tools"].as_array().unwrap();
    let base_tools = if cfg!(feature = "tiles-dev") { 15 } else { 13 };
    let expected_count = if crate::suggestions::suggestions_ready() {
        base_tools
    } else {
        base_tools - 1
    };
    assert_eq!(tools.len(), expected_count);
    assert_eq!(crate::registry::TOOLS.len(), base_tools);
    for tool in tools {
        let schema = &tool["inputSchema"];
        assert_eq!(schema["type"], "object", "{tool}");
        for forbidden in ["oneOf", "anyOf", "allOf"] {
            assert!(
                schema.get(forbidden).is_none(),
                "{} must keep plain-object root schema without top-level {forbidden}",
                tool["name"]
            );
        }
    }
}

#[test]
fn mcp_search_collapses_chronicle_segments_preserves_boundaries_fidelity_and_pagination() {
    let journal = fixture("solstone-mcp-segment-collapse-");
    add_entity(
        journal.path(),
        "nick_sorrell",
        "Nick Sorrell",
        false,
        "alpha",
    );
    add_entity(
        journal.path(),
        "robert_southwell",
        "Robert Southwell",
        false,
        "alpha",
    );

    // Segment 1 (alpha): audio.jsonl (2 lines), topics.md (multi-chunk), activity.md, sense.md.
    let seg1 = segment_dir(journal.path(), "20250211", "talk", "082200_480");
    fs::write(
        seg1.join("talents/facets.json"),
        json!([{"facet": "alpha"}]).to_string(),
    )
    .unwrap();
    fs::write(
        seg1.join("audio.jsonl"),
        concat!(
            "{\"raw\":\"audio.flac\"}\n",
            "{\"start\":\"08:22:16\",\"speaker\":\"nick_sorrell\",\"sentence_id\":1,\"text\":\"Raleigh gold in Guiana for Fryer\"}\n",
            "{\"start\":\"08:23:26\",\"speaker\":\"(the sailor)\",\"sentence_id\":2,\"text\":\"faces in their chests and gold\"}\n",
        ),
    )
    .unwrap();
    fs::write(
        seg1.join("talents/topics.md"),
        "## Topics\n\n- Raleigh city of gold faces in their chests\n\n## Quotes\n\n- Raleigh gold faces chests\n",
    )
    .unwrap();
    fs::write(
        seg1.join("talents/activity.md"),
        "Heard about Raleigh city of gold and faces in their chests.\n",
    )
    .unwrap();
    fs::write(
        seg1.join("talents/sense.md"),
        "Raleigh gold mention at the stairs.\n",
    )
    .unwrap();
    let sidecar = Sidecar::new(
        "seg1-pn",
        SidecarSource {
            file: "audio.jsonl".to_owned(),
            sha256: source_sha256(&seg1, "audio.jsonl").unwrap(),
        },
        "rev",
        1,
        vec![SidecarEntry {
            sentence: 1,
            start_byte: "Raleigh gold in Guiana for ".len(),
            end_byte: "Raleigh gold in Guiana for Fryer".len(),
            heard: "Fryer".to_owned(),
            entity_id: "robert_southwell".to_owned(),
            name: "Robert Southwell".to_owned(),
        }],
    );
    fs::write(
        seg1.join("talents/possible_names.json"),
        serde_json::to_string(&sidecar).unwrap(),
    )
    .unwrap();

    // Segment 2 (alpha): exact BM25 tie between audio.jsonl and talents/sense.md
    // (identical rendered tokens since audio.jsonl indexes `[start] speaker: text`).
    // audio.jsonl must win the tie and deliver exact clock + unnamed speaker.
    let seg2 = segment_dir(journal.path(), "20250922", "talk", "091500_840");
    fs::write(
        seg2.join("talents/facets.json"),
        json!([{"facet": "alpha"}]).to_string(),
    )
    .unwrap();
    fs::write(
        seg2.join("audio.jsonl"),
        concat!(
            "{\"raw\":\"audio.flac\"}\n",
            "{\"start\":\"09:15:44\",\"speaker\":\"(a clerk by the pillar)\",\"text\":\"Raleigh pillar rumour\"}\n",
        ),
    )
    .unwrap();
    fs::write(
        seg2.join("talents/sense.md"),
        "[09:15:44] (a clerk by the pillar): Raleigh pillar rumour\n",
    )
    .unwrap();

    // Segment 3 (alpha): separate conversation.
    let seg3 = segment_dir(journal.path(), "20250315", "talk", "073000_480");
    fs::write(
        seg3.join("talents/facets.json"),
        json!([{"facet": "alpha"}]).to_string(),
    )
    .unwrap();
    fs::write(
        seg3.join("audio.jsonl"),
        concat!(
            "{\"raw\":\"audio.flac\"}\n",
            "{\"start\":\"07:30:50\",\"speaker\":\"nick_sorrell\",\"text\":\"Raleigh sailed away\"}\n",
        ),
    )
    .unwrap();
    fs::write(seg3.join("talents/activity.md"), "Raleigh sailing note.\n").unwrap();

    // Segment 4 (beta — out of scope for alpha-only grant): must never leak.
    let seg4_beta = segment_dir(journal.path(), "20250401", "talk", "110000_300");
    fs::write(
        seg4_beta.join("talents/facets.json"),
        json!([{"facet": "beta"}]).to_string(),
    )
    .unwrap();
    fs::write(
        seg4_beta.join("audio.jsonl"),
        concat!(
            "{\"raw\":\"audio.flac\"}\n",
            "{\"start\":\"11:01:00\",\"speaker\":1,\"text\":\"Raleigh gold secret beta remark\"}\n",
        ),
    )
    .unwrap();

    // Segment 5 (hidden body day on alpha): must never leak even when body + facets are granted.
    let hidden_day = "20250402";
    let seg5_hidden = segment_dir(
        journal.path(),
        hidden_day,
        "import.apple_health",
        "080000_300",
    );
    fs::write(
        seg5_hidden.join("talents/facets.json"),
        json!([{"facet": "alpha"}]).to_string(),
    )
    .unwrap();
    fs::write(
        seg5_hidden.join("body.jsonl"),
        "{\"type\":\"workout\",\"activity\":\"Raleigh gold hidden body workout\"}\n",
    )
    .unwrap();
    fs::write(
        seg5_hidden.join("talents/activity.md"),
        "Raleigh gold hidden body day activity summary.\n",
    )
    .unwrap();
    fs::write(
        journal
            .path()
            .join(format!("chronicle/{hidden_day}/body.md")),
        "Raleigh gold hidden body day summary.\n",
    )
    .unwrap();
    let hidden_path =
        solstone_core_format::content::body_hidden_days::hidden_days_path(journal.path());
    fs::create_dir_all(hidden_path.parent().unwrap()).unwrap();
    fs::write(
        hidden_path,
        solstone_core_format::content::body_hidden_days::hidden_days_bytes(
            &[hidden_day.to_owned()].into(),
        ),
    )
    .unwrap();

    // Two distinct photos on the same day to verify blank-query chronological photo browse.
    for (seg, time_label, desc) in [
        ("090000_0", "09:00", "Morning stage sketch"),
        (
            "170500_0",
            "17:05",
            "Evening yellow slippers by the cittern",
        ),
    ] {
        let pdir = segment_dir(journal.path(), "20250508", "import.image", seg);
        fs::write(
            pdir.join("talents/facets.json"),
            json!([{"facet": "alpha"}]).to_string(),
        )
        .unwrap();
        fs::write(
            pdir.join("image_transcript.md"),
            format!("# Photo {time_label}\n\n## Description\n\n{desc}\n"),
        )
        .unwrap();
    }

    solstone_core_indexer_store::scan::scan_journal(journal.path(), true).unwrap();

    // 1. Full categories including messages (matching Claude's OAuth connection) scoped to alpha:
    //    3 distinct alpha segments -> exactly 3 hits (never 7+ duplicated chunks), 0 beta leaks.
    grant(
        journal.path(),
        &[
            "transcripts",
            "messages",
            "facets",
            "entities",
            "screen_text",
            "body",
            "notes",
            "documents",
            "calendar",
            "photos",
        ],
        ReadScope::Facets {
            ids: vec![FACET_A.to_owned()],
        },
    );
    let full = probe(
        journal.path(),
        "search",
        json!({"query": "Raleigh city gold faces chests ElDorado", "limit": 10}),
    )
    .unwrap();
    let full_rows = full["results"].as_array().unwrap();
    assert_eq!(full_rows.len(), 3, "{full}");
    assert!(
        full_rows.iter().all(|row| {
            let snippet = row["snippet"].as_str().unwrap_or("");
            !snippet.contains("secret beta") && !snippet.contains("hidden body")
        }),
        "{full}"
    );
    let full_dates: BTreeSet<&str> = full_rows
        .iter()
        .map(|row| row["date"].as_str().unwrap())
        .collect();
    assert_eq!(
        full_dates,
        BTreeSet::from(["20250211", "20250315", "20250922"]),
        "{full}"
    );

    // Single-term strict-AND query across all 8 matching chunks also collapses cleanly to 3 segments.
    let single_term = probe(
        journal.path(),
        "search",
        json!({"query": "Raleigh", "limit": 10}),
    )
    .unwrap();
    assert_eq!(
        single_term["results"].as_array().unwrap().len(),
        3,
        "{single_term}"
    );

    // 2. Exact BM25 tie on Segment 2: audio.jsonl wins with exact clock, unnamed speaker, link, segments.
    let tie = probe(
        journal.path(),
        "search",
        json!({"query": "pillar rumour", "limit": 10}),
    )
    .unwrap();
    let tie_rows = tie["results"].as_array().unwrap();
    assert_eq!(tie_rows.len(), 1, "{tie}");
    assert_eq!(tie_rows[0]["date"], "20250922");
    assert_eq!(tie_rows[0]["time"], "09:15:44");
    assert_eq!(tie_rows[0]["speaker"], "(a clerk by the pillar)");
    assert!(
        tie_rows[0]["link"]
            .as_str()
            .unwrap()
            .starts_with("https://go.solstone.app/j#")
    );
    assert!(!tie_rows[0]["segments"].as_array().unwrap().is_empty());

    // 3. Page 1 -> Page 2 -> Page 3 cursor pagination (limit=1) produces exact same 3 segments,
    //    zero cross-page duplicates, and zero skips.
    let mut paged_dates = Vec::new();
    let mut cursor: Option<String> = None;
    loop {
        let mut args = json!({"query": "Raleigh city gold faces chests ElDorado", "limit": 1});
        if let Some(token) = &cursor {
            args["cursor"] = Value::String(token.clone());
        }
        let page = probe(journal.path(), "search", args).unwrap();
        let rows = page["results"].as_array().unwrap();
        assert!(rows.len() <= 1, "{page}");
        for row in rows {
            paged_dates.push(row["date"].as_str().unwrap().to_owned());
        }
        match page["next_cursor"].as_str() {
            Some(next) => cursor = Some(next.to_owned()),
            None => break,
        }
    }
    let expected_dates: Vec<String> = full_rows
        .iter()
        .map(|row| row["date"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(paged_dates, expected_dates);

    // 4. Messages denied (topics.md rejected in row_clause) & entities denied (possible_names blocked):
    //    Segment 1 still surfaces cleanly (not dropped!) and possible_names never leaks.
    grant(
        journal.path(),
        &["transcripts", "facets"],
        ReadScope::Facets {
            ids: vec![FACET_A.to_owned()],
        },
    );
    let no_msg = probe(
        journal.path(),
        "search",
        json!({"query": "Raleigh city gold faces chests ElDorado", "limit": 10}),
    )
    .unwrap();
    let no_msg_rows = no_msg["results"].as_array().unwrap();
    assert_eq!(no_msg_rows.len(), 3, "{no_msg}");
    let no_msg_pn = probe(
        journal.path(),
        "search",
        json!({"query": "Robert Southwell", "limit": 10}),
    )
    .unwrap();
    assert_eq!(no_msg_pn["results"].as_array().unwrap().len(), 0);

    // 5. Transcripts denied (facets only): zero audio.jsonl/topics.md leaks, all 3 segments
    //    still surface via admitted activity.md / sense.md.
    grant(
        journal.path(),
        &["facets"],
        ReadScope::Facets {
            ids: vec![FACET_A.to_owned()],
        },
    );
    let no_tx = probe(
        journal.path(),
        "search",
        json!({"query": "Raleigh", "limit": 10}),
    )
    .unwrap();
    let no_tx_rows = no_tx["results"].as_array().unwrap();
    assert_eq!(no_tx_rows.len(), 3, "{no_tx}");
    assert!(no_tx_rows.iter().all(|row| row.get("speaker").is_none()));

    // 6. Blank-query chronological photo browse preserves both distinct photos on 20250508 in order.
    grant(
        journal.path(),
        &["photos"],
        ReadScope::Facets {
            ids: vec![FACET_A.to_owned()],
        },
    );
    let photos = probe(
        journal.path(),
        "search",
        json!({"day": "20250508", "kind": ["photos"], "limit": 10}),
    )
    .unwrap();
    let photo_rows = photos["results"].as_array().unwrap();
    assert_eq!(photo_rows.len(), 2, "{photos}");
    assert_eq!(photo_rows[0]["time"], "09:00:00");
    assert_eq!(photo_rows[1]["time"], "17:05:00");
}

fn add_stream(journal: &Path, name: &str) {
    fs::create_dir_all(journal.join("streams")).unwrap();
    fs::write(
        journal.join("streams").join(format!("{name}.json")),
        json!({
            "name": name,
            "kind": "observer",
            "host": null,
            "platform": null,
            "created_at": 1735689600000_i64,
            "last_day": null,
            "last_segment": null,
            "seq": 1,
            "source": name
        })
        .to_string(),
    )
    .unwrap();
}

#[test]
fn get_transcript_names_fetch_when_given_a_search_rows_own_reference() {
    use crate::dispatch::{DispatchError, DispatchPrincipal, dispatch_authenticated_tool_call};
    use crate::tools::ToolError;

    let journal = fixture("solstone-mcp-speech-use-fetch-");
    let root = journal.path();
    let talk = segment_dir(root, "20250220", "talk", "163500_720");
    fs::write(
        talk.join("audio.jsonl"),
        concat!(
            "{\"raw\":\"audio.flac\"}\n",
            "{\"start\":\"16:37:14\",\"speaker\":1,\"text\":\"lantern oil for the tiring house\"}\n",
        ),
    )
    .unwrap();
    let note = segment_dir(root, "20250220", "import.text", "180000_0");
    fs::write(
        note.join("note_transcript.md"),
        "# Errands\n\nlantern wicks\n",
    )
    .unwrap();
    solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();
    grant(root, &["transcripts", "notes"], ReadScope::WholeJournal);

    let row = |kind: &str| {
        let found = probe(root, "search", json!({"query": "lantern", "kind": [kind]})).unwrap();
        assert_eq!(found["results"].as_array().unwrap().len(), 1, "{found}");
        found["results"][0].clone()
    };
    let speech = row("transcripts");
    let entry = &speech["reference"];
    let segment = &speech["segments"][0]["reference"];

    let refusal = |connection: &str, reference: &Value| match dispatch_authenticated_tool_call(
        root,
        DispatchPrincipal {
            connection,
            agent_identity: connection,
        },
        crate::jsonrpc::ToolName::GetTranscript,
        Some(&json!({"reference": reference})),
        jiff::Timestamp::now(),
    ) {
        Err(DispatchError::Tool(error)) => error,
        other => panic!("expected a refusal, got {:?}", other.map(|read| read.value)),
    };
    assert_eq!(refusal(CONNECTION, entry), ToolError::UseFetch);
    assert_eq!(
        refusal(CONNECTION, &row("notes")["reference"]),
        ToolError::UseFetch
    );
    assert_eq!(
        probe(root, "get_transcript", json!({"reference": entry})),
        Err(McpProbeError::InvalidInput)
    );

    // A token this connection holds that `fetch` doesn't read is never sent there.
    let page = probe(root, "search", json!({"query": "lantern", "limit": 1})).unwrap();
    assert!(page["next_cursor"].is_string(), "{page}");
    assert_eq!(
        refusal(CONNECTION, &page["next_cursor"]),
        ToolError::ReferenceNotFound
    );

    // Another connection's entry reads as one that isn't there, at the same
    // permission generation, so only the connection tells them apart.
    let other = "bearer:speech-search-other";
    PermissionStore::open(root)
        .set_permission(
            other,
            ReadPermission {
                categories: vec!["transcripts".to_owned(), "notes".to_owned()],
                scope: ReadScope::WholeJournal,
            },
        )
        .unwrap();
    let generation = |connection: &str| match evaluate_connection_read(root, connection) {
        PermissionDecision::Snapshot(snapshot) => snapshot.generation,
        PermissionDecision::Denied { reason } => panic!("denied: {reason}"),
    };
    assert_eq!(generation(other), generation(CONNECTION));
    assert_eq!(refusal(other, entry), ToolError::ReferenceNotFound);

    // In a batch, only the entry is refused, and its error names the way on.
    let batch = probe(
        root,
        "get_transcript",
        json!({"references": [entry, segment, "missing"]}),
    )
    .unwrap();
    let error = &batch["items"][0]["error"];
    assert_eq!(error["code"], "invalid_tool_input", "{batch}");
    assert_eq!(error["message"], ToolError::UseFetch.agent_message());
    assert!(
        batch["items"][1]["result"]["entries"]
            .to_string()
            .contains("lantern oil"),
        "{batch}"
    );
    assert_eq!(batch["items"][2]["error"]["code"], "not_found");

    // Both ways on lead somewhere.
    let fetched = probe(root, "fetch", json!({"reference": entry})).unwrap();
    assert!(fetched["text"].as_str().unwrap().contains("lantern oil"));
    let onward = &fetched["segments"][0]["reference"];
    assert_eq!(onward, segment);
}

#[test]
fn get_transcript_date_range_speaker_context_and_boundaries() {
    use solstone_core_format::markdown::literal_text;

    let journal = fixture("solstone-mcp-range-scan-");
    add_stream(journal.path(), "talk");
    add_stream(journal.path(), "calls");
    add_entity(journal.path(), "owner_alex", "Alex Rivera", true, "alpha");
    add_entity(journal.path(), "sam_patel", "Sam Patel", false, "alpha");
    add_entity(journal.path(), "beta_only", "Morgan Lee", false, "beta");

    // Day 1 (alpha, talk): owner + Sam + unnamed (the templar) + cleared owner line.
    let seg1 = segment_dir(journal.path(), "20251001", "talk", "193000_720");
    fs::write(
        seg1.join("talents/facets.json"),
        json!([{"facet": "alpha"}]).to_string(),
    )
    .unwrap();
    fs::write(
        seg1.join("audio.jsonl"),
        concat!(
            "{\"raw\":\"audio.flac\"}\n",
            "{\"sentence_id\":1,\"speaker\":1,\"start\":\"19:30:02\",\"text\":\"Will you send the parcel?\"}\n",
            "{\"sentence_id\":2,\"speaker\":2,\"start\":\"19:30:10\",\"text\":\"I will send the parcel before noon.\"}\n",
            "{\"sentence_id\":3,\"speaker\":\"(the templar)\",\"start\":\"19:30:22\",\"text\":\"Keep the seal intact.\"}\n",
            "{\"sentence_id\":4,\"speaker\":10,\"start\":\"19:30:35\",\"text\":\"Speaker ten remark.\"}\n",
            "{\"sentence_id\":5,\"speaker\":1,\"start\":\"19:30:45\",\"text\":\"Cleared owner line.\"}\n",
        ),
    )
    .unwrap();
    fs::write(
        seg1.join("talents/speaker_labels.json"),
        json!({
            "labels": [
                {"sentence_id": 1, "speaker": "sam_patel", "method": "user_assigned", "confidence": "high"},
                {"sentence_id": 2, "speaker": "owner_alex", "method": "user_assigned", "confidence": "high"},
                {"sentence_id": 5, "speaker": "owner_alex", "method": "user_assigned", "confidence": "high"}
            ]
        })
        .to_string(),
    )
    .unwrap();
    let cleared_sha = {
        use sha2::{Digest, Sha256};
        format!("{:x}", Sha256::digest(b"Cleared owner line."))
    };
    fs::write(
        seg1.join("talents/owner_line_labels.json"),
        json!({
            "version": 1,
            "entries": [{
                "source": "audio",
                "sentence_id": 5,
                "start": "19:30:45",
                "text_sha256": cleared_sha,
                "speaker": null,
                "set_at": "2025-10-01T20:00:00Z"
            }]
        })
        .to_string(),
    )
    .unwrap();

    // Day 2 (alpha, calls): owner line on a second stream + non-spoken sibling note segment.
    let seg2 = segment_dir(journal.path(), "20251005", "calls", "110000_360");
    fs::write(
        seg2.join("talents/facets.json"),
        json!([{"facet": "alpha"}]).to_string(),
    )
    .unwrap();
    fs::write(
        seg2.join("audio.jsonl"),
        concat!(
            "{\"raw\":\"audio.flac\"}\n",
            "{\"sentence_id\":1,\"speaker\":1,\"start\":\"11:00:15\",\"text\":\"Let us check the numbers.\"}\n",
            "{\"sentence_id\":2,\"speaker\":2,\"start\":\"11:01:04\",\"text\":\"I will post the ledger tonight.\"}\n",
        ),
    )
    .unwrap();
    fs::write(
        seg2.join("talents/speaker_labels.json"),
        json!({
            "labels": [
                {"sentence_id": 1, "speaker": "sam_patel", "method": "user_assigned", "confidence": "high"},
                {"sentence_id": 2, "speaker": "owner_alex", "method": "user_assigned", "confidence": "high"}
            ]
        })
        .to_string(),
    )
    .unwrap();

    let note_seg = segment_dir(journal.path(), "20251005", "import.obsidian", "120000_60");
    fs::write(
        note_seg.join("talents/facets.json"),
        json!([{"facet": "alpha"}]).to_string(),
    )
    .unwrap();
    fs::write(
        note_seg.join("note_transcript.md"),
        "Private note never spoken\n",
    )
    .unwrap();

    // Day 3 (beta, talk): must stay invisible to alpha-scoped connection.
    let beta_seg = segment_dir(journal.path(), "20251008", "talk", "140000_300");
    fs::write(
        beta_seg.join("talents/facets.json"),
        json!([{"facet": "beta"}]).to_string(),
    )
    .unwrap();
    fs::write(
        beta_seg.join("audio.jsonl"),
        concat!(
            "{\"raw\":\"audio.flac\"}\n",
            "{\"sentence_id\":1,\"speaker\":1,\"start\":\"14:00:05\",\"text\":\"Beta secret owner line.\"}\n",
        ),
    )
    .unwrap();
    fs::write(
        beta_seg.join("talents/speaker_labels.json"),
        json!({
            "labels": [
                {"sentence_id": 1, "speaker": "owner_alex", "method": "user_assigned", "confidence": "high"}
            ]
        })
        .to_string(),
    )
    .unwrap();

    // Future day (alpha, talk): must always be omitted.
    let future_seg = segment_dir(journal.path(), "20990101", "talk", "090000_300");
    fs::write(
        future_seg.join("talents/facets.json"),
        json!([{"facet": "alpha"}]).to_string(),
    )
    .unwrap();
    fs::write(
        future_seg.join("audio.jsonl"),
        concat!(
            "{\"raw\":\"audio.flac\"}\n",
            "{\"sentence_id\":1,\"speaker\":1,\"start\":\"09:00:05\",\"text\":\"Future day line.\"}\n",
        ),
    )
    .unwrap();
    fs::write(
        future_seg.join("talents/speaker_labels.json"),
        json!({
            "labels": [
                {"sentence_id": 1, "speaker": "owner_alex", "method": "user_assigned", "confidence": "high"}
            ]
        })
        .to_string(),
    )
    .unwrap();

    // 1. Without transcripts permission (notes + facets only), date-range get_transcript is refused.
    grant(
        journal.path(),
        &["notes", "facets"],
        ReadScope::WholeJournal,
    );
    assert!(
        probe(
            journal.path(),
            "get_transcript",
            json!({"day_from": "20251001", "day_to": "20251010", "speaker": "owner"})
        )
        .is_err()
    );

    // 2. Transcripts-only on alpha (NO entities permission!): owner filter works, skips note,
    //    omits beta and future day, excludes cleared owner line, preserves clocks and speakers.
    grant(
        journal.path(),
        &["transcripts"],
        ReadScope::Facets {
            ids: vec![FACET_A.to_owned()],
        },
    );
    let range_owner = probe(
        journal.path(),
        "get_transcript",
        json!({"day_from": "20251001", "day_to": "20990101", "speaker": "owner"}),
    )
    .unwrap();
    let segs = range_owner["segments"].as_array().unwrap();
    assert_eq!(segs.len(), 2, "{range_owner}");
    assert_eq!(segs[0]["date"], "20251001");
    let talk_label = segs[0]["source"].as_str().unwrap().to_owned();
    let calls_label = segs[1]["source"].as_str().unwrap().to_owned();
    assert_ne!(talk_label, calls_label);
    assert_eq!(segs[0]["content_kinds"], json!(["transcripts"]));
    assert_eq!(
        segs[0]["entries"],
        json!([literal_text(
            "[19:30:10] Alex Rivera (owner): I will send the parcel before noon."
        )])
    );
    assert!(
        segs[0]["speakers"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v == "Sam Patel")
    );
    assert!(segs[0]["reference"].as_str().is_some());
    assert_eq!(segs[1]["date"], "20251005");
    assert_eq!(
        segs[1]["entries"],
        json!([literal_text(
            "[11:01:04] Alex Rivera (owner): I will post the ledger tonight."
        )])
    );

    // 3. context_lines: 1 includes immediately adjacent lines on both sides.
    let with_ctx = probe(
        journal.path(),
        "get_transcript",
        json!({"day": "20251001", "speaker": "owner", "context_lines": 1}),
    )
    .unwrap();
    let ctx_entries = with_ctx["segments"][0]["entries"].as_array().unwrap();
    assert_eq!(ctx_entries.len(), 3, "{with_ctx}");
    assert!(ctx_entries[0].as_str().unwrap().contains("Sam Patel"));
    assert!(ctx_entries[1].as_str().unwrap().contains("Alex Rivera"));
    assert!(ctx_entries[2].as_str().unwrap().contains("the templar"));

    // 4. Unnamed and numbered speaker filtering keeps Speaker 1 distinct from Speaker 10.
    let templar = probe(
        journal.path(),
        "get_transcript",
        json!({"day": "20251001", "speaker": "(the templar)"}),
    )
    .unwrap();
    assert_eq!(
        templar["segments"][0]["entries"],
        json!([literal_text(
            "[19:30:22] (the templar): Keep the seal intact."
        )])
    );
    let speaker1 = probe(
        journal.path(),
        "get_transcript",
        json!({"day": "20251001", "speaker": "Speaker 1"}),
    )
    .unwrap();
    let s1_entries = speaker1["segments"][0]["entries"].as_array().unwrap();
    assert_eq!(s1_entries.len(), 1, "{speaker1}");
    assert!(
        s1_entries[0]
            .as_str()
            .unwrap()
            .contains("Cleared owner line")
    );

    // 5. Source filter in date-range mode narrows to calls only.
    let calls_only = probe(
        journal.path(),
        "get_transcript",
        json!({"day_from": "20251001", "day_to": "20251010", "source": calls_label, "speaker": "owner"}),
    )
    .unwrap();
    assert_eq!(calls_only["segments"].as_array().unwrap().len(), 1);
    assert_eq!(calls_only["segments"][0]["date"], "20251005");

    // 6. Single-segment get_transcript with speaker + context_lines works on segment reference.
    let seg1_ref = segs[0]["reference"].as_str().unwrap();
    let single = probe(
        journal.path(),
        "get_transcript",
        json!({"reference": seg1_ref, "speaker": "owner", "context_lines": 1}),
    )
    .unwrap();
    assert_eq!(single["entries"].as_array().unwrap().len(), 3, "{single}");

    // 7. Entity token as speaker requires entities permission and fails closed without it.
    grant(
        journal.path(),
        &["transcripts", "entities"],
        ReadScope::Facets {
            ids: vec![FACET_A.to_owned()],
        },
    );
    let entities = probe(journal.path(), "list_entities", json!({})).unwrap();
    let sam_ref = entities["entities"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["name"] == "Sam Patel")
        .unwrap()["reference"]
        .as_str()
        .unwrap()
        .to_owned();
    let by_token = probe(
        journal.path(),
        "get_transcript",
        json!({"day_from": "20251001", "day_to": "20251010", "speaker": sam_ref}),
    )
    .unwrap();
    assert_eq!(
        by_token["segments"].as_array().unwrap().len(),
        2,
        "{by_token}"
    );
    // Revoke entities: entity token must fail closed.
    grant(
        journal.path(),
        &["transcripts"],
        ReadScope::Facets {
            ids: vec![FACET_A.to_owned()],
        },
    );
    assert!(
        probe(
            journal.path(),
            "get_transcript",
            json!({"day_from": "20251001", "day_to": "20251010", "speaker": sam_ref})
        )
        .is_err()
    );
}

#[test]
fn list_transcripts_relaxes_non_body_source_and_supports_speaker_filter() {
    let journal = fixture("solstone-mcp-list-tx-");
    add_stream(journal.path(), "calls");
    add_stream(journal.path(), "talk");
    add_entity(journal.path(), "owner_alex", "Alex Rivera", true, "alpha");
    add_entity(journal.path(), "sam_patel", "Sam Patel", false, "alpha");

    let seg1 = segment_dir(journal.path(), "20251001", "calls", "090000_300");
    fs::write(
        seg1.join("talents/facets.json"),
        json!([{"facet": "alpha"}]).to_string(),
    )
    .unwrap();
    fs::write(
        seg1.join("audio.jsonl"),
        "{\"raw\":\"audio.flac\"}\n{\"sentence_id\":1,\"speaker\":1,\"start\":\"09:00:05\",\"text\":\"Owner call one.\"}\n",
    )
    .unwrap();
    fs::write(
        seg1.join("talents/speaker_labels.json"),
        json!({"labels": [{"sentence_id": 1, "speaker": "owner_alex", "method": "user_assigned", "confidence": "high"}]}).to_string(),
    )
    .unwrap();

    let seg2 = segment_dir(journal.path(), "20251003", "calls", "100000_300");
    fs::write(
        seg2.join("talents/facets.json"),
        json!([{"facet": "alpha"}]).to_string(),
    )
    .unwrap();
    fs::write(
        seg2.join("audio.jsonl"),
        "{\"raw\":\"audio.flac\"}\n{\"sentence_id\":1,\"speaker\":1,\"start\":\"10:00:05\",\"text\":\"Only Sam spoke here.\"}\n",
    )
    .unwrap();
    fs::write(
        seg2.join("talents/speaker_labels.json"),
        json!({"labels": [{"sentence_id": 1, "speaker": "sam_patel", "method": "user_assigned", "confidence": "high"}]}).to_string(),
    )
    .unwrap();

    let seg3 = segment_dir(journal.path(), "20251005", "talk", "110000_300");
    fs::write(
        seg3.join("talents/facets.json"),
        json!([{"facet": "alpha"}]).to_string(),
    )
    .unwrap();
    fs::write(
        seg3.join("audio.jsonl"),
        "{\"raw\":\"audio.flac\"}\n{\"sentence_id\":1,\"speaker\":1,\"start\":\"11:00:05\",\"text\":\"Owner talk two.\"}\n",
    )
    .unwrap();
    fs::write(
        seg3.join("talents/speaker_labels.json"),
        json!({"labels": [{"sentence_id": 1, "speaker": "owner_alex", "method": "user_assigned", "confidence": "high"}]}).to_string(),
    )
    .unwrap();

    grant(journal.path(), &["transcripts"], ReadScope::WholeJournal);

    let grouped = || {
        probe(
            journal.path(),
            "list_transcripts",
            json!({
                "group_by":"speaker", "day_from":"20251001", "day_to":"20251010"
            }),
        )
    };
    let transcript_only = grouped().unwrap();
    assert_eq!(transcript_only["speakers"], json!([]));
    assert_eq!(transcript_only["owner_lines"], 2);
    assert_eq!(transcript_only["unattributed_lines"], 1);
    assert_eq!(transcript_only["total_lines"], 3);
    grant(
        journal.path(),
        &["transcripts", "entities"],
        ReadScope::WholeJournal,
    );
    let named = grouped().unwrap();
    assert_eq!(
        named["speakers"],
        json!([{"id":"sam_patel","name":"Sam Patel","lines":1}])
    );
    assert_eq!(named["unattributed_lines"], 0);
    grant(
        journal.path(),
        &["messages", "entities"],
        ReadScope::WholeJournal,
    );
    assert!(grouped().is_err());
    grant(
        journal.path(),
        &["transcripts", "entities"],
        ReadScope::Facets {
            ids: vec![FACET_B.to_owned()],
        },
    );
    assert_eq!(grouped().unwrap()["total_lines"], 0);
    grant(journal.path(), &["transcripts"], ReadScope::WholeJournal);

    // Non-body source across a multi-day range AND with facet works (passing the label shown on rows).
    let all = probe(
        journal.path(),
        "list_transcripts",
        json!({"day_from": "20251001", "day_to": "20251010"}),
    )
    .unwrap();
    let calls_label = all["transcripts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["date"] == "20251001")
        .unwrap()["source"]
        .as_str()
        .unwrap()
        .to_owned();
    let calls = probe(
        journal.path(),
        "list_transcripts",
        json!({"day_from": "20251001", "day_to": "20251010", "source": calls_label, "facet": FACET_A}),
    )
    .unwrap();
    assert_eq!(calls["transcripts"].as_array().unwrap().len(), 2, "{calls}");

    // Speaker filter lists only segments with a matching line and paginates with cursor.
    let page1 = probe(
        journal.path(),
        "list_transcripts",
        json!({"day_from": "20251001", "day_to": "20251010", "speaker": "owner", "limit": 1}),
    )
    .unwrap();
    assert_eq!(page1["transcripts"].as_array().unwrap().len(), 1, "{page1}");
    assert_eq!(page1["transcripts"][0]["date"], "20251005");
    assert_eq!(page1["transcripts"][0]["lines"], 1);
    let cursor = page1["next_cursor"].as_str().expect("next_cursor");
    let page2 = probe(
        journal.path(),
        "list_transcripts",
        json!({"day_from": "20251001", "day_to": "20251010", "speaker": "owner", "limit": 1, "cursor": cursor}),
    )
    .unwrap();
    assert_eq!(page2["transcripts"].as_array().unwrap().len(), 1, "{page2}");
    assert_eq!(page2["transcripts"][0]["date"], "20251001");
    assert!(page2.get("next_cursor").is_none());

    fs::create_dir(seg3.join("imported_audio.jsonl")).unwrap();
    assert!(
        grouped().is_err(),
        "a damaged inventory must not produce apparently complete totals"
    );

    // Invalid combinations are rejected.
    assert!(
        probe(
            journal.path(),
            "list_transcripts",
            json!({"day": "20251001", "summary": true, "speaker": "owner"})
        )
        .is_err()
    );
    assert!(
        probe(
            journal.path(),
            "get_transcript",
            json!({"day": "20251001", "context_lines": 1})
        )
        .is_err()
    );
}

#[test]
fn search_speaker_pre_dedup_uncollapsed_dedup_and_stale_timestamp_recovery() {
    let journal = fixture("solstone-mcp-search-speaker-");
    add_entity(journal.path(), "owner_alex", "Alex Rivera", true, "alpha");
    add_entity(journal.path(), "sam_patel", "Sam Patel", false, "alpha");

    // Segment A: Sam has a short, higher-BM25 "lantern" line and activity.md mentions "lantern",
    // while owner has two longer "lantern" lines.
    let seg_a = segment_dir(journal.path(), "20251001", "talk", "193000_720");
    fs::write(
        seg_a.join("talents/facets.json"),
        json!([{"facet": "alpha"}]).to_string(),
    )
    .unwrap();
    fs::write(seg_a.join("talents/activity.md"), "lantern\n").unwrap();
    fs::write(
        seg_a.join("audio.jsonl"),
        concat!(
            "{\"raw\":\"audio.flac\"}\n",
            "{\"sentence_id\":1,\"speaker\":1,\"start\":\"19:30:05\",\"text\":\"lantern\"}\n",
            "{\"sentence_id\":2,\"speaker\":2,\"start\":\"19:30:20\",\"text\":\"I will bring the brass lantern to the north gatehouse before evening falls\"}\n",
            "{\"sentence_id\":3,\"speaker\":2,\"start\":\"19:30:40\",\"text\":\"I will leave the spare lantern oil on the workbench tomorrow morning\"}\n",
        ),
    )
    .unwrap();
    fs::write(
        seg_a.join("talents/speaker_labels.json"),
        json!({
            "labels": [
                {"sentence_id": 1, "speaker": "sam_patel", "method": "user_assigned", "confidence": "high"},
                {"sentence_id": 2, "speaker": "owner_alex", "method": "user_assigned", "confidence": "high"},
                {"sentence_id": 3, "speaker": "owner_alex", "method": "user_assigned", "confidence": "high"}
            ]
        })
        .to_string(),
    )
    .unwrap();

    // Segment B: owner line whose audio.jsonl clock drifts after indexing with mtime preserved.
    let seg_b = segment_dir(journal.path(), "20251002", "calls", "100000_300");
    fs::write(
        seg_b.join("talents/facets.json"),
        json!([{"facet": "alpha"}]).to_string(),
    )
    .unwrap();
    let audio_b = seg_b.join("audio.jsonl");
    fs::write(
        &audio_b,
        concat!(
            "{\"raw\":\"audio.flac\"}\n",
            "{\"sentence_id\":1,\"speaker\":1,\"start\":\"10:00:05\",\"text\":\"I will pack the brass lantern tonight.\"}\n",
        ),
    )
    .unwrap();
    fs::write(
        seg_b.join("talents/speaker_labels.json"),
        json!({
            "labels": [
                {"sentence_id": 1, "speaker": "owner_alex", "method": "user_assigned", "confidence": "high"}
            ]
        })
        .to_string(),
    )
    .unwrap();

    solstone_core_indexer_store::scan::scan_journal(journal.path(), true).unwrap();

    // Simulate stale index: shift clock 10:00:05 -> 10:00:12 with preserved mtime and no reindex.
    let mtime_b = fs::metadata(&audio_b).unwrap().modified().unwrap();
    fs::write(
        &audio_b,
        concat!(
            "{\"raw\":\"audio.flac\"}\n",
            "{\"sentence_id\":1,\"speaker\":1,\"start\":\"10:00:12\",\"text\":\"I will pack the brass lantern tonight.\"}\n",
        ),
    )
    .unwrap();
    fs::File::options()
        .write(true)
        .open(&audio_b)
        .unwrap()
        .set_modified(mtime_b)
        .unwrap();

    grant(
        journal.path(),
        &["transcripts", "facets"],
        ReadScope::WholeJournal,
    );

    // 1. Default dedup="segment" with speaker="owner": seg_a survives with owner's line (zero
    //    eviction by Sam's higher-BM25 line or activity.md), and seg_b recovers live clock 10:00:12!
    let collapsed = probe(
        journal.path(),
        "search",
        json!({"query": "lantern", "speaker": "owner", "kind": ["transcripts"], "limit": 10}),
    )
    .unwrap();
    let hits = collapsed["results"].as_array().unwrap();
    assert_eq!(hits.len(), 2, "{collapsed}");
    assert!(hits.iter().all(|h| h["speaker"] == "Alex Rivera (owner)"));
    assert!(hits.iter().any(|h| h["date"] == "20251001"));
    let hit_b = hits
        .iter()
        .find(|h| h["date"] == "20251002")
        .expect("seg_b recovered");
    assert_eq!(hit_b["time"], "10:00:12");

    // 2. dedup="none" returns all 3 owner utterances across 2 pages of limit=2 with zero dups.
    let p1 = probe(
        journal.path(),
        "search",
        json!({"query": "lantern", "speaker": "owner", "dedup": "none", "limit": 2}),
    )
    .unwrap();
    let p1_hits = p1["results"].as_array().unwrap();
    assert_eq!(p1_hits.len(), 2, "{p1}");
    let cursor = p1["next_cursor"].as_str().expect("next_cursor");
    let p2 = probe(
        journal.path(),
        "search",
        json!({"query": "lantern", "speaker": "owner", "dedup": "none", "limit": 2, "cursor": cursor}),
    )
    .unwrap();
    let p2_hits = p2["results"].as_array().unwrap();
    assert_eq!(p2_hits.len(), 1, "{p2}");
    assert!(p2["next_cursor"].is_null());
    let mut times: Vec<&str> = p1_hits
        .iter()
        .chain(p2_hits.iter())
        .map(|h| h["time"].as_str().unwrap())
        .collect();
    times.sort_unstable();
    assert_eq!(times, vec!["10:00:12", "19:30:20", "19:30:40"]);

    // 2b. summary=true matches dedup="segment" (2) and dedup="none" (3) exactly.
    let sum_seg = probe(
        journal.path(),
        "search",
        json!({"query": "lantern", "speaker": "owner", "kind": ["transcripts"], "summary": true}),
    )
    .unwrap();
    assert_eq!(sum_seg["summary"], true);
    assert_eq!(sum_seg["total_matches"], 2, "{sum_seg}");
    assert_eq!(sum_seg["total_days"], 2, "{sum_seg}");
    assert_eq!(sum_seg["first_day"], "20251001");
    assert_eq!(sum_seg["last_day"], "20251002");
    assert_eq!(sum_seg["by_month"], json!({"2025-10": 2}));
    assert!(sum_seg.get("count_is_lower_bound").is_none());

    let sum_none = probe(
        journal.path(),
        "search",
        json!({"query": "lantern", "speaker": "owner", "dedup": "none", "summary": true}),
    )
    .unwrap();
    assert_eq!(sum_none["total_matches"], 3, "{sum_none}");
    assert_eq!(sum_none["total_days"], 2, "{sum_none}");
    assert_eq!(sum_none["by_month"], json!({"2025-10": 3}));
    assert_eq!(sum_none["by_kind"][0]["kind"], "transcripts");
    assert_eq!(sum_none["by_kind"][0]["count"], 3);

    // 3. Invalid filter combinations rejected cleanly.
    for invalid in [
        json!({"query": "lantern", "speaker": "owner", "kind": ["notes"]}),
        json!({"query": "lantern", "speaker": "owner", "person": "Sam"}),
        json!({"query": "lantern", "dedup": "invalid"}),
    ] {
        assert!(
            probe(journal.path(), "search", invalid.clone()).is_err(),
            "{invalid}"
        );
    }

    // 4. Without transcripts permission, speaker search (including summary) is refused.
    grant(journal.path(), &["facets"], ReadScope::WholeJournal);
    for refused in [
        json!({"query": "lantern", "speaker": "owner"}),
        json!({"query": "lantern", "speaker": "owner", "summary": true}),
    ] {
        assert!(
            probe(journal.path(), "search", refused.clone()).is_err(),
            "{refused}"
        );
    }
}

#[test]
fn search_day_dedup_keeps_the_best_admitted_hit_per_day_across_pages_and_scopes() {
    let journal = fixture("solstone-mcp-search-day-dedup-");
    add_entity(journal.path(), "owner_alex", "Alex Rivera", true, "alpha");
    // 20251001: a short beta line outranks two alpha segments; only the second
    // alpha segment has the owner speaking. 20251002: alpha, owner. 20251003: beta only.
    let write = |day: &str, seg: &str, facet: &str, text: &str, owner: bool| {
        let dir = segment_dir(journal.path(), day, "talk", seg);
        fs::write(
            dir.join("talents/facets.json"),
            json!([{"facet": facet}]).to_string(),
        )
        .unwrap();
        fs::write(
            dir.join("audio.jsonl"),
            format!(
                "{{\"raw\":\"audio.flac\"}}\n{}\n",
                json!({"sentence_id": 1, "speaker": 1, "start": "09:00:10", "text": text})
            ),
        )
        .unwrap();
        if owner {
            fs::write(
                dir.join("talents/speaker_labels.json"),
                json!({"labels": [{"sentence_id": 1, "speaker": "owner_alex", "method": "user_assigned", "confidence": "high"}]})
                    .to_string(),
            )
            .unwrap();
        }
        dir
    };
    let best_d1 = write("20251001", "080000_300", "beta", "tooth", false);
    write(
        "20251001",
        "100000_300",
        "alpha",
        "the tooth ached again all through the long morning",
        false,
    );
    write(
        "20251001",
        "140000_300",
        "alpha",
        "I will see someone about this tooth before the week is out",
        true,
    );
    write(
        "20251002",
        "090000_300",
        "alpha",
        "clove oil helped the tooth a little tonight",
        true,
    );
    write(
        "20251003",
        "090000_300",
        "beta",
        "nobody mentioned the tooth at supper",
        false,
    );
    solstone_core_indexer_store::scan::scan_journal(journal.path(), true).unwrap();
    grant(journal.path(), &["transcripts"], ReadScope::WholeJournal);

    let search = |arguments: Value| probe(journal.path(), "search", arguments).unwrap();
    let rows = |page: &Value| page["results"].as_array().unwrap().clone();
    let dates = |rows: &[Value]| {
        rows.iter()
            .map(|row| row["date"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>()
    };

    // One result slot per segment by default; one per day with dedup: "day",
    // each the day's best-ranked hit.
    let by_segment = rows(&search(json!({"query": "tooth", "limit": 10})));
    assert_eq!(by_segment.len(), 5);
    let by_day = rows(&search(
        json!({"query": "tooth", "dedup": "day", "limit": 10}),
    ));
    let mut days = dates(&by_day);
    assert_eq!(days.len(), 3, "{by_day:?}");
    days.sort();
    assert_eq!(days, vec!["20251001", "20251002", "20251003"]);
    let first_of = |rows: &[Value], day: &str| {
        rows.iter()
            .find(|row| row["date"] == day)
            .map(|row| row["snippet"].clone())
            .unwrap()
    };
    for day in ["20251001", "20251002", "20251003"] {
        assert_eq!(first_of(&by_day, day), first_of(&by_segment, day), "{day}");
    }
    assert_eq!(
        dates(&by_day),
        dates(&by_segment)
            .into_iter()
            .fold(Vec::new(), |mut kept, day| {
                if !kept.contains(&day) {
                    kept.push(day);
                }
                kept
            }),
        "days keep the order of their best hit"
    );

    // Paging one day at a time returns each day once, in the same order, and ends.
    let mut paged = Vec::new();
    let mut cursor: Option<String> = None;
    for _ in 0..5 {
        let mut arguments = json!({"query": "tooth", "dedup": "day", "limit": 1});
        if let Some(cursor) = &cursor {
            arguments["cursor"] = json!(cursor);
        }
        let page = search(arguments);
        paged.extend(dates(&rows(&page)));
        match page["next_cursor"].as_str() {
            Some(next) => cursor = Some(next.to_owned()),
            None => break,
        }
    }
    assert_eq!(paged, dates(&by_day));
    // A cursor from another dedup mode is not accepted.
    let segment_page = search(json!({"query": "tooth", "limit": 1}));
    let segment_cursor = segment_page["next_cursor"].as_str().unwrap();
    assert!(
        probe(
            journal.path(),
            "search",
            json!({"query": "tooth", "dedup": "day", "limit": 1, "cursor": segment_cursor})
        )
        .is_err()
    );

    // Summary counts the rows day dedup would return.
    let summary = search(json!({"query": "tooth", "dedup": "day", "summary": true}));
    assert_eq!(summary["total_matches"], 3, "{summary}");
    assert_eq!(summary["total_days"], 3);
    assert_eq!(summary["by_month"], json!({"2025-10": 3}));
    let segment_summary = search(json!({"query": "tooth", "summary": true}));
    assert_eq!(segment_summary["total_matches"], 5, "{segment_summary}");

    // Compact rows dedup the same way.
    let compact = rows(&search(
        json!({"query": "tooth", "dedup": "day", "compact": true, "limit": 10}),
    ));
    assert_eq!(dates(&compact), dates(&by_day));
    assert!(compact.iter().all(|row| row.get("snippet").is_none()));

    // Speaker narrows lines before the day is chosen.
    let owner = rows(&search(
        json!({"query": "tooth", "speaker": "owner", "dedup": "day", "limit": 10}),
    ));
    let mut owner_days = dates(&owner);
    owner_days.sort();
    assert_eq!(owner_days, vec!["20251001", "20251002"], "{owner:?}");
    assert!(
        owner
            .iter()
            .all(|row| row["speaker"] == "Alex Rivera (owner)")
    );

    // A connection limited to alpha keeps 20251001 through its own best hit
    // and never sees the beta-only day.
    grant(
        journal.path(),
        &["transcripts"],
        ReadScope::Facets {
            ids: vec![FACET_A.to_owned()],
        },
    );
    let scoped = rows(&search(
        json!({"query": "tooth", "dedup": "day", "limit": 10}),
    ));
    let mut scoped_days = dates(&scoped);
    scoped_days.sort();
    assert_eq!(scoped_days, vec!["20251001", "20251002"], "{scoped:?}");
    assert!(
        scoped
            .iter()
            .all(|row| !row["snippet"].as_str().unwrap().contains("supper"))
    );

    // When a day's best indexed hit is gone at read time, the day still
    // answers with its next admitted hit, on the first page and on later ones.
    grant(journal.path(), &["transcripts"], ReadScope::WholeJournal);
    fs::remove_file(best_d1.join("audio.jsonl")).unwrap();
    let after_delete = rows(&search(
        json!({"query": "tooth", "dedup": "day", "limit": 10}),
    ));
    let mut kept_days = dates(&after_delete);
    kept_days.sort();
    assert_eq!(
        kept_days,
        vec!["20251001", "20251002", "20251003"],
        "{after_delete:?}"
    );
    let mut paged = Vec::new();
    let mut cursor: Option<String> = None;
    for _ in 0..5 {
        let mut arguments = json!({"query": "tooth", "dedup": "day", "limit": 1});
        if let Some(cursor) = &cursor {
            arguments["cursor"] = json!(cursor);
        }
        let page = search(arguments);
        paged.extend(dates(&rows(&page)));
        match page["next_cursor"].as_str() {
            Some(next) => cursor = Some(next.to_owned()),
            None => break,
        }
    }
    assert_eq!(paged, dates(&after_delete));
}

#[test]
fn telugu_multivoice_speech_search_and_speaker_filter_oracle() {
    let journal = fixture("solstone-mcp-telugu-oracle-");
    add_entity(
        journal.path(),
        "william_shakespeare",
        "William Shakespeare",
        true,
        "alpha",
    );
    add_entity(journal.path(), "ananya_rao", "Ananya Rao", false, "alpha");
    add_entity(journal.path(), "ravi_kumar", "Ravi Kumar", false, "alpha");

    let dir = segment_dir(journal.path(), "20260812", "field", "120000_60");
    fs::write(
        dir.join("talents/facets.json"),
        json!([{"facet": "alpha"}]).to_string(),
    )
    .unwrap();
    fs::write(
        dir.join("audio.jsonl"),
        concat!(
            "{\"raw\":\"telugu-multivoice-dialogue-v1.wav\",\"timing_granularity\":\"token_starts\"}\n",
            "{\"start\":\"12:00:00\",\"speaker\":1,\"sentence_id\":1,\"text\":\"సామూహిక భజనలు పూజాది కార్యక్రమాలు అనేవి ఇది వరకిలాగా కాకుండా విడివిడిగా ఎందుకు చేసుకోవాల్సి వస్తుంది అంటే\"}\n",
            "{\"start\":\"12:00:13\",\"speaker\":2,\"sentence_id\":2,\"text\":\"వ్యవసాయం నుండి మేము పొందుతున్నయి రైతు బంధు రైతు బీమా\"}\n",
            "{\"start\":\"12:00:20\",\"speaker\":1,\"sentence_id\":3,\"text\":\"ఇంట్లోనే పూజలు హోమాలు భజనలు చేసుకోవడం వలన\"}\n",
            "{\"start\":\"12:00:28\",\"speaker\":2,\"sentence_id\":4,\"text\":\"ఈ రైతు బంధు రైతు బీమానే కా రైతు భరోసాలే కాకుండా రైతులకు నష్ట పంట నష్ట పంట నష్టం మరియు\"}\n",
        ),
    )
    .unwrap();
    fs::write(
        dir.join("talents/speaker_labels.json"),
        json!({
            "attribution_policy": 2,
            "labels": [
                {"sentence_id": 1, "speaker": "ananya_rao", "method": "acoustic", "confidence": "high", "attribution_policy": 2},
                {"sentence_id": 2, "speaker": "ravi_kumar", "method": "acoustic", "confidence": "high", "attribution_policy": 2},
                {"sentence_id": 3, "speaker": "ananya_rao", "method": "acoustic", "confidence": "high", "attribution_policy": 2},
                {"sentence_id": 4, "speaker": "ravi_kumar", "method": "acoustic", "confidence": "high", "attribution_policy": 2}
            ]
        })
        .to_string(),
    )
    .unwrap();

    solstone_core_indexer_store::scan::scan_journal(journal.path(), true).unwrap();
    grant(journal.path(), &["transcripts"], ReadScope::WholeJournal);

    // 1. Owner normal indexer query entry point: unambiguous final-turn term after silence + overlap + silence.
    let owner_req = solstone_core_indexer_query::SearchRequest::new(
        "నష్టం",
        solstone_core_indexer_query::Order::Relevance,
    );
    let owner_res = solstone_core_indexer_query::search(
        journal.path(),
        solstone_core_indexer_query::OwnerBoundary,
        &owner_req,
        jiff::civil::date(2026, 8, 12),
    )
    .unwrap();
    assert_eq!(owner_res.results.len(), 1);
    assert!(owner_res.results[0].metadata.path.ends_with("audio.jsonl"));

    // 2. MCP speech search + speaker filter on unambiguous final-turn term (నష్టం) and mid-dialogue terms.
    let nashtam_all = probe(
        journal.path(),
        "search",
        json!({"query": "నష్టం", "dedup": "none", "limit": 10}),
    )
    .unwrap();
    let nashtam_hits = nashtam_all["results"].as_array().unwrap();
    assert_eq!(nashtam_hits.len(), 1);
    assert_eq!(nashtam_hits[0]["time"], "12:00:28");
    assert_eq!(nashtam_hits[0]["speaker"], "Ravi Kumar");

    let nashtam_ravi = probe(
        journal.path(),
        "search",
        json!({"query": "నష్టం", "speaker": "Ravi Kumar", "dedup": "none", "limit": 10}),
    )
    .unwrap();
    assert_eq!(nashtam_ravi["results"].as_array().unwrap().len(), 1);
    assert_eq!(nashtam_ravi["results"][0]["time"], "12:00:28");

    let nashtam_ananya = probe(
        journal.path(),
        "search",
        json!({"query": "నష్టం", "speaker": "Ananya Rao", "dedup": "none", "limit": 10}),
    )
    .unwrap();
    assert_eq!(nashtam_ananya["results"].as_array().unwrap().len(), 0);

    // Statement 3 (Speaker A after silence + overlap): హోమాలు
    let homalu_ananya = probe(
        journal.path(),
        "search",
        json!({"query": "హోమాలు", "speaker": "Ananya Rao", "dedup": "none", "limit": 10}),
    )
    .unwrap();
    assert_eq!(homalu_ananya["results"].as_array().unwrap().len(), 1);
    assert_eq!(homalu_ananya["results"][0]["time"], "12:00:20");
    let homalu_ravi = probe(
        journal.path(),
        "search",
        json!({"query": "హోమాలు", "speaker": "Ravi Kumar", "dedup": "none", "limit": 10}),
    )
    .unwrap();
    assert_eq!(homalu_ravi["results"].as_array().unwrap().len(), 0);

    // Statement 2 (Speaker B after 3.5s silence): వ్యవసాయం
    let vyavasayam_ravi = probe(
        journal.path(),
        "search",
        json!({"query": "వ్యవసాయం", "speaker": "Ravi Kumar", "dedup": "none", "limit": 10}),
    )
    .unwrap();
    assert_eq!(vyavasayam_ravi["results"].as_array().unwrap().len(), 1);
    assert_eq!(vyavasayam_ravi["results"][0]["time"], "12:00:13");
    let vyavasayam_ananya = probe(
        journal.path(),
        "search",
        json!({"query": "వ్యవసాయం", "speaker": "Ananya Rao", "dedup": "none", "limit": 10}),
    )
    .unwrap();
    assert_eq!(vyavasayam_ananya["results"].as_array().unwrap().len(), 0);

    // Multi-turn same speaker (Statements 1 & 3, Speaker A): భజనలు
    let bhajanalu_ananya = probe(
        journal.path(),
        "search",
        json!({"query": "భజనలు", "speaker": "Ananya Rao", "dedup": "none", "limit": 10}),
    )
    .unwrap();
    let mut bhajanalu_times: Vec<&str> = bhajanalu_ananya["results"]
        .as_array()
        .unwrap()
        .iter()
        .map(|h| h["time"].as_str().unwrap())
        .collect();
    bhajanalu_times.sort();
    assert_eq!(bhajanalu_times, vec!["12:00:00", "12:00:20"]);
    let bhajanalu_ravi = probe(
        journal.path(),
        "search",
        json!({"query": "భజనలు", "speaker": "Ravi Kumar", "dedup": "none", "limit": 10}),
    )
    .unwrap();
    assert_eq!(bhajanalu_ravi["results"].as_array().unwrap().len(), 0);

    // Confirm unicode61 consonant-skeleton behavior without forcing a schema reindex:
    // బీమా matches Statement 2 (whole word) AND Statement 4 (inflected బీమానే).
    let bima = probe(
        journal.path(),
        "search",
        json!({"query": "బీమా", "dedup": "none", "limit": 10}),
    )
    .unwrap();
    let mut bima_times: Vec<&str> = bima["results"]
        .as_array()
        .unwrap()
        .iter()
        .map(|h| h["time"].as_str().unwrap())
        .collect();
    bima_times.sort();
    assert_eq!(bima_times, vec!["12:00:13", "12:00:28"]);

    // భజనలి differs from భజనలు in its last vowel sign, so it is another word.
    let vowel_variant = probe(
        journal.path(),
        "search",
        json!({"query": "భజనలి", "dedup": "none", "limit": 10}),
    )
    .unwrap();
    assert_eq!(vowel_variant["results"], json!([]));
}

#[test]
fn hindi_multivoice_speech_search_and_speaker_filter_oracle() {
    let journal = fixture("solstone-mcp-hindi-oracle-");
    add_entity(
        journal.path(),
        "william_shakespeare",
        "William Shakespeare",
        true,
        "alpha",
    );
    add_entity(
        journal.path(),
        "meera_sharma",
        "Meera Sharma",
        false,
        "alpha",
    );
    add_entity(journal.path(), "arjun_verma", "Arjun Verma", false, "alpha");

    // 4-turn multi-speaker Hindi dialogue matching the hindi-multivoice-dialogue-v1.wav layout
    // (3 silence gaps totaling 10.0s; Devanagari terms and Devanagari English loanwords).
    let seg = segment_dir(journal.path(), "20260812", "field", "120000_60");
    fs::write(
        seg.join("talents/facets.json"),
        json!([{"facet": "alpha"}]).to_string(),
    )
    .unwrap();
    fs::write(
        seg.join("audio.jsonl"),
        concat!(
            "{\"raw\":\"hindi-multivoice-dialogue-v1.wav\",\"timing_granularity\":\"token_starts\"}\n",
            "{\"start\":\"12:00:00\",\"speaker\":1,\"sentence_id\":1,\"text\":\"हमारे क्षेत्र में बहुत से पक्षी देखने को मिलते हैं जैसे कि कौआ कोयल\"}\n",
            "{\"start\":\"12:00:10\",\"speaker\":2,\"sentence_id\":2,\"text\":\"किसी भी चीज की जानकारी प्राप्त करनी हो तो हम हमारे मोबाइल में उस चीज का नाम डालकर जानकारी प्राप्त कर सकते हैं\"}\n",
            "{\"start\":\"12:00:22\",\"speaker\":1,\"sentence_id\":3,\"text\":\"बहुत से पक्षी हैं और हम लोग तोता अपने घरों में पालते हैं उनकी देखभाल अच्छी तरह से करते हैं\"}\n",
            "{\"start\":\"12:00:37\",\"speaker\":2,\"sentence_id\":4,\"text\":\"आज हम उस मोबाइल के जरिए दूसरों से डिलेवरी करवा सकते हैं घर बैठे किसी वस्तु को मंगवा सकते हैं\"}\n",
        ),
    )
    .unwrap();
    fs::write(
        seg.join("talents/speaker_labels.json"),
        json!({
            "attribution_policy": 2,
            "labels": [
                {"sentence_id": 1, "speaker": "meera_sharma", "method": "acoustic", "confidence": "high", "attribution_policy": 2},
                {"sentence_id": 2, "speaker": "arjun_verma", "method": "acoustic", "confidence": "high", "attribution_policy": 2},
                {"sentence_id": 3, "speaker": "meera_sharma", "method": "acoustic", "confidence": "high", "attribution_policy": 2},
                {"sentence_id": 4, "speaker": "arjun_verma", "method": "acoustic", "confidence": "high", "attribution_policy": 2}
            ]
        })
        .to_string(),
    )
    .unwrap();

    // Separate standalone Hinglish control segment matching mucs-22.wav (Devanagari loanwords).
    let seg_mucs = segment_dir(journal.path(), "20260812", "field", "120500_30");
    fs::write(
        seg_mucs.join("talents/facets.json"),
        json!([{"facet": "alpha"}]).to_string(),
    )
    .unwrap();
    fs::write(
        seg_mucs.join("audio.jsonl"),
        concat!(
            "{\"raw\":\"mucs-22.wav\",\"timing_granularity\":\"token_starts\"}\n",
            "{\"start\":\"12:05:00\",\"speaker\":1,\"sentence_id\":1,\"text\":\"इनबॉक्स पर क्लिक करें इनबॉक्स जीमेल अकाउंट से प्राप्त मेल दर्शाता है\"}\n",
        ),
    )
    .unwrap();
    fs::write(
        seg_mucs.join("talents/speaker_labels.json"),
        json!({
            "attribution_policy": 2,
            "labels": [
                {"sentence_id": 1, "speaker": "arjun_verma", "method": "acoustic", "confidence": "high", "attribution_policy": 2}
            ]
        })
        .to_string(),
    )
    .unwrap();

    solstone_core_indexer_store::scan::scan_journal(journal.path(), true).unwrap();
    grant(journal.path(), &["transcripts"], ReadScope::WholeJournal);

    // 1. Positive owner indexer_query::search hits for Devanagari loanwords (post-10s-silence
    //    डिलेवरी and standalone mucs-22 इनबॉक्स), plus 0-hit negative Latin twins.
    for dev_term in ["डिलेवरी", "इनबॉक्स"] {
        let req = solstone_core_indexer_query::SearchRequest::new(
            dev_term,
            solstone_core_indexer_query::Order::Relevance,
        );
        let res = solstone_core_indexer_query::search(
            journal.path(),
            solstone_core_indexer_query::OwnerBoundary,
            &req,
            jiff::civil::date(2026, 8, 12),
        )
        .unwrap();
        assert_eq!(res.results.len(), 1, "owner query {dev_term}");
        assert!(res.results[0].metadata.path.ends_with("audio.jsonl"));
    }
    for latin_term in ["mobile", "delivery", "inbox"] {
        let req = solstone_core_indexer_query::SearchRequest::new(
            latin_term,
            solstone_core_indexer_query::Order::Relevance,
        );
        let res = solstone_core_indexer_query::search(
            journal.path(),
            solstone_core_indexer_query::OwnerBoundary,
            &req,
            jiff::civil::date(2026, 8, 12),
        )
        .unwrap();
        assert_eq!(
            res.results.len(),
            0,
            "owner Latin loanword query {latin_term} must return 0 hits"
        );
    }

    // 2. MCP speaker-filtered hits with exact turn times and cross-speaker negative twins.
    // Turn 1 (Speaker A): कोयल
    let koyal_meera = probe(
        journal.path(),
        "search",
        json!({"query": "कोयल", "speaker": "Meera Sharma", "dedup": "none", "limit": 10}),
    )
    .unwrap();
    assert_eq!(koyal_meera["results"].as_array().unwrap().len(), 1);
    assert_eq!(koyal_meera["results"][0]["time"], "12:00:00");
    assert_eq!(koyal_meera["results"][0]["speaker"], "Meera Sharma");
    let koyal_arjun = probe(
        journal.path(),
        "search",
        json!({"query": "कोयल", "speaker": "Arjun Verma", "dedup": "none", "limit": 10}),
    )
    .unwrap();
    assert_eq!(koyal_arjun["results"].as_array().unwrap().len(), 0);

    // Turn 3 (Speaker A): तोता
    let tota_meera = probe(
        journal.path(),
        "search",
        json!({"query": "तोता", "speaker": "Meera Sharma", "dedup": "none", "limit": 10}),
    )
    .unwrap();
    assert_eq!(tota_meera["results"].as_array().unwrap().len(), 1);
    assert_eq!(tota_meera["results"][0]["time"], "12:00:22");
    let tota_arjun = probe(
        journal.path(),
        "search",
        json!({"query": "तोता", "speaker": "Arjun Verma", "dedup": "none", "limit": 10}),
    )
    .unwrap();
    assert_eq!(tota_arjun["results"].as_array().unwrap().len(), 0);

    // Multi-turn Speaker A (Turns 1 & 3): पक्षी
    let pakshi_meera = probe(
        journal.path(),
        "search",
        json!({"query": "पक्षी", "speaker": "Meera Sharma", "dedup": "none", "limit": 10}),
    )
    .unwrap();
    let mut pakshi_times: Vec<&str> = pakshi_meera["results"]
        .as_array()
        .unwrap()
        .iter()
        .map(|h| h["time"].as_str().unwrap())
        .collect();
    pakshi_times.sort();
    assert_eq!(pakshi_times, vec!["12:00:00", "12:00:22"]);
    let pakshi_arjun = probe(
        journal.path(),
        "search",
        json!({"query": "पक्षी", "speaker": "Arjun Verma", "dedup": "none", "limit": 10}),
    )
    .unwrap();
    assert_eq!(pakshi_arjun["results"].as_array().unwrap().len(), 0);

    // Multi-turn Speaker B Devanagari loanword (Turns 2 & 4): मोबाइल
    let mobile_arjun = probe(
        journal.path(),
        "search",
        json!({"query": "मोबाइल", "speaker": "Arjun Verma", "dedup": "none", "limit": 10}),
    )
    .unwrap();
    let mut mobile_times: Vec<&str> = mobile_arjun["results"]
        .as_array()
        .unwrap()
        .iter()
        .map(|h| h["time"].as_str().unwrap())
        .collect();
    mobile_times.sort();
    assert_eq!(mobile_times, vec!["12:00:10", "12:00:37"]);
    let mobile_meera = probe(
        journal.path(),
        "search",
        json!({"query": "मोबाइल", "speaker": "Meera Sharma", "dedup": "none", "limit": 10}),
    )
    .unwrap();
    assert_eq!(mobile_meera["results"].as_array().unwrap().len(), 0);

    // Turn 4 post-10s-silence Devanagari loanword (Speaker B): डिलेवरी
    let delivery_arjun = probe(
        journal.path(),
        "search",
        json!({"query": "डिलेवरी", "speaker": "Arjun Verma", "dedup": "none", "limit": 10}),
    )
    .unwrap();
    assert_eq!(delivery_arjun["results"].as_array().unwrap().len(), 1);
    assert_eq!(delivery_arjun["results"][0]["time"], "12:00:37");
    assert_eq!(delivery_arjun["results"][0]["speaker"], "Arjun Verma");
    let delivery_meera = probe(
        journal.path(),
        "search",
        json!({"query": "डिलेवरी", "speaker": "Meera Sharma", "dedup": "none", "limit": 10}),
    )
    .unwrap();
    assert_eq!(delivery_meera["results"].as_array().unwrap().len(), 0);

    // Standalone mucs-22 Devanagari loanword (Speaker B): इनबॉक्स
    let inbox_arjun = probe(
        journal.path(),
        "search",
        json!({"query": "इनबॉक्स", "speaker": "Arjun Verma", "dedup": "none", "limit": 10}),
    )
    .unwrap();
    assert_eq!(inbox_arjun["results"].as_array().unwrap().len(), 1);
    assert_eq!(inbox_arjun["results"][0]["time"], "12:05:00");
    let inbox_meera = probe(
        journal.path(),
        "search",
        json!({"query": "इनबॉक्स", "speaker": "Meera Sharma", "dedup": "none", "limit": 10}),
    )
    .unwrap();
    assert_eq!(inbox_meera["results"].as_array().unwrap().len(), 0);

    // 3. Negative Latin queries on MCP search return 0 hits.
    for latin_term in ["mobile", "delivery", "inbox"] {
        let res = probe(
            journal.path(),
            "search",
            json!({"query": latin_term, "dedup": "none", "limit": 10}),
        )
        .unwrap();
        assert_eq!(
            res["results"].as_array().unwrap().len(),
            0,
            "MCP Latin loanword query {latin_term} must return 0 hits"
        );
    }
}

#[test]
fn home_search_and_fetch_require_current_explicit_whole_journal_permission() {
    let journal = fixture("home-boundary-");
    let root = journal.path();
    grant(root, &["transcripts"], ReadScope::WholeJournal);
    let day = || {
        [
            probe(root, "list_transcripts", json!({"day":"20250220"})).unwrap(),
            probe(
                root,
                "list_transcripts",
                json!({"day":"20250220","summary":true}),
            )
            .unwrap(),
        ]
    };
    let before = day();
    let dir = segment_dir(root, "20250220", "import.home-assistant.abc", "163500_1");
    fs::write(
        dir.join("talents/facets.json"),
        json!([{"facet":"alpha"}]).to_string(),
    )
    .unwrap();
    fs::write(
        dir.join("home_transcript.md"),
        "Home Assistant reported a greenhouse door opening.",
    )
    .unwrap();
    solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();
    assert_eq!(before, day());
    let search = || probe(root, "search", json!({"query":"greenhouse"})).unwrap();
    grant(root, &["home"], ReadScope::WholeJournal);
    let listed = day();
    let home_ref = listed[0]["transcripts"][0]["reference"]
        .as_str()
        .expect("named segment");
    let by_ref = |reference: &str| probe(root, "get_transcript", json!({"reference":reference}));
    assert!(by_ref(home_ref).unwrap().to_string().contains("greenhouse"));
    let browse = || probe(root, "search", json!({"day":"20250220","kind":["home"]}));
    assert_eq!(browse().unwrap()["results"].as_array().unwrap().len(), 1);
    let visible = search();
    assert_eq!(visible["results"].as_array().unwrap().len(), 1, "{visible}");
    let reference = &visible["results"][0]["reference"];
    let fetch = || probe(root, "fetch", json!({"reference":reference}));
    assert!(fetch().unwrap().to_string().contains("greenhouse"));
    let sibling = segment_dir(root, "20250220", "talk", "100000_60");
    fs::write(
        sibling.join("talents/facets.json"),
        json!([{"facet":"alpha"}]).to_string(),
    )
    .unwrap();
    fs::write(
        sibling.join("audio.jsonl"),
        "{\"start\":0,\"text\":\"allowed sibling\"}\n",
    )
    .unwrap();
    for (words, scope) in [
        (
            vec!["home", "transcripts"],
            ReadScope::Facets {
                ids: vec![FACET_A.into()],
            },
        ),
        (
            vec!["transcripts", "transactions", "notes"],
            ReadScope::WholeJournal,
        ),
    ] {
        grant(root, &words, scope);
        let hidden = search();
        let only = day();
        assert_eq!(
            only[0]["transcripts"].as_array().unwrap().len(),
            1,
            "{only:?}"
        );
        let sibling_ref = only[0]["transcripts"][0]["reference"].as_str().unwrap();
        assert!(
            by_ref(sibling_ref)
                .unwrap()
                .to_string()
                .contains("allowed sibling")
        );
        assert!(matches!(
            by_ref(home_ref),
            Err(McpProbeError::PermissionDenied | McpProbeError::Unavailable)
        ));
        assert!(
            browse()
                .ok()
                .is_none_or(|b| b["results"].as_array().unwrap().is_empty())
        );
        assert!(hidden["results"].as_array().unwrap().is_empty(), "{hidden}");
        assert!(fetch().is_err());
    }
}

#[test]
fn facet_filter_matches_either_assignment_only_inside_the_grant() {
    let journal = fixture("recording-facets-");
    let root = journal.path();
    let dir = segment_dir(root, "20250220", "talk", "120000_300");
    let facets = dir.join("talents/facets.json");
    fs::write(&facets, r#"[{"facet":"alpha"},{"facet":"beta"}]"#).unwrap();
    fs::write(dir.join("talents/audio.md"), "lighthouse").unwrap();
    fs::write(
        dir.join("audio.jsonl"),
        r#"{"start":"12:00:01","text":"lighthouse"}"#,
    )
    .unwrap();
    solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();

    let search =
        |facet: &str| probe(root, "search", json!({"query":"lighthouse","facet":facet})).unwrap();
    let listed = || {
        probe(root, "list_transcripts", json!({"facet":FACET_A})).unwrap()["transcripts"]
            .as_array()
            .unwrap()
            .len()
    };
    let both = ReadScope::Facets {
        ids: vec![FACET_A.into(), FACET_B.into()],
    };
    for scope in [ReadScope::WholeJournal, both] {
        let limited = matches!(scope, ReadScope::Facets { .. });
        grant(root, &["transcripts", "facets"], scope);
        for facet in [FACET_A, FACET_B] {
            let found = search(facet);
            assert_eq!(found["returned"], 1, "{found}");
            assert_eq!(found["results"][0]["facets"], json!([facet]));
            assert_eq!(found["coverage"]["outside_facets"].is_string(), limited);
            let count = probe(
                root,
                "search",
                json!({"query":"lighthouse","facet":facet,"summary":true}),
            )
            .unwrap();
            assert_eq!(count["total_matches"], 1, "{count}");
            assert_eq!(count["coverage"]["outside_facets"].is_string(), limited);
        }
        assert_eq!(listed(), 1);
    }
    grant(
        root,
        &["transcripts"],
        ReadScope::Facets {
            ids: vec![FACET_A.into()],
        },
    );
    assert_eq!(search(FACET_A)["returned"], 0);
    assert_eq!(listed(), 0);
    assert!(
        probe(
            root,
            "search",
            json!({"query":"lighthouse","facet":FACET_B})
        )
        .is_err()
    );
    fs::write(&facets, r#"[{"facet":"alpha"}]"#).unwrap();
    assert_eq!(listed(), 1);
    solstone_core_indexer_store::db::reset_index(root).unwrap();
    solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();
    let single = search(FACET_A);
    assert_eq!(single["returned"], 1, "{single}");
    assert!(single["results"][0].get("facets").is_none());

    grant(root, &["transcripts"], ReadScope::WholeJournal);
    for changed in [
        r#"[{"facet":"beta"}]"#,
        r#"[{"facet":"alpha"},{"facet":"gone"}]"#,
        "[]",
    ] {
        fs::write(&facets, changed).unwrap();
        assert_eq!(search(FACET_A)["returned"], 0, "{changed}");
        assert_eq!(listed(), 0);
    }
    fs::write(&facets, r#"[{"facet":"alpha"}]"#).unwrap();
    assert_eq!(search(FACET_A)["returned"], 1);
    fs::rename(root.join("facets"), root.join("saved-facets")).unwrap();
    fs::write(root.join("facets"), "not a directory").unwrap();
    assert!(
        probe(
            root,
            "search",
            json!({"query":"lighthouse","facet":FACET_A,"summary":true})
        )
        .is_err()
    );
}

#[test]
fn facet_filter_precedes_relaxation_and_binds_the_cursor() {
    let journal = fixture("recording-pages-");
    let root = journal.path();
    for (day, text) in [
        ("20250220", "saffron"),
        ("20250221", "saffron"),
        ("20250222", "saffron vanilla"),
    ] {
        let dir = segment_dir(root, day, "talk", "120000_300");
        let facets = json!([{"facet":"alpha"},{"facet":"beta"}]);
        fs::write(dir.join("talents/facets.json"), facets.to_string()).unwrap();
        fs::write(dir.join("talents/audio.md"), text).unwrap();
    }
    solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();
    grant(root, &["transcripts"], ReadScope::WholeJournal);
    // The strict match no longer belongs to alpha, but the index still says it does.
    let strict_dir = segment_dir(root, "20250222", "talk", "120000_300");
    fs::write(
        strict_dir.join("talents/facets.json"),
        r#"[{"facet":"beta"}]"#,
    )
    .unwrap();
    let query = "saffron vanilla";
    let strict = probe(root, "search", json!({"query":query})).unwrap();
    assert_eq!(strict["returned"], 1, "{strict}");
    assert_eq!(strict["relaxed"], false);
    let mut args = json!({"query":query,"facet":FACET_A,"limit":1});
    let first = probe(root, "search", args.clone()).unwrap();
    assert_eq!(first["relaxed"], true, "{first}");
    assert!(first["next_cursor"].is_string(), "{first}");
    args["cursor"] = first["next_cursor"].clone();
    let second = probe(root, "search", args.clone()).unwrap();
    assert_eq!(second["returned"], 1, "{second}");
    assert_ne!(first["results"][0]["date"], second["results"][0]["date"]);
    assert_eq!(second["has_more"], false);
    args["facet"] = json!(FACET_B);
    assert!(probe(root, "search", args).is_err());
}

#[test]
fn transaction_reassignment_changes_admission_before_search_coverage() {
    let journal = fixture("transaction-live-facets-");
    let root = journal.path();
    let dir = segment_dir(root, "20250220", "lunchmoney.123", "120000_300");
    let facets = dir.join("talents/facets.json");
    let row = json!({"id":42,"date":"2025-02-20","payee":"Cedar Cafe","amount":"4.7500","currency":"usd"});
    fs::write(dir.join("transaction_rows.jsonl"), format!("{row}\n")).unwrap();
    fs::write(dir.join("transaction_summary.md"), "Quiet lunch").unwrap();
    fs::write(&facets, r#"[{"facet":"alpha"}]"#).unwrap();
    solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();
    grant(
        root,
        &["transactions", "transaction_rows"],
        ReadScope::Facets {
            ids: vec![FACET_A.into()],
        },
    );
    let search = |word: &str| probe(root, "search", json!({"query":word})).unwrap();
    let found = search("4.75");
    assert_eq!(found["returned"], 1, "{found}");
    assert_eq!(search("Quiet")["returned"], 1);
    let missing = search("94.27");
    assert_eq!(
        missing["coverage"]["live_examination_complete"], true,
        "{missing}"
    );
    let verify_hidden = || {
        for query in ["4.75", "Quiet"] {
            let hidden = search(query);
            assert_eq!(hidden["returned"], 0, "{hidden}");
            for field in [
                "coverage",
                "truncated",
                "has_more",
                "next_cursor",
                "relaxed",
            ] {
                assert_eq!(hidden[field], missing[field], "{field}: {hidden}");
            }
        }
        assert!(
            probe(
                root,
                "fetch",
                json!({"reference":found["results"][0]["reference"]})
            )
            .is_err()
        );
    };
    fs::remove_file(&facets).unwrap();
    verify_hidden();
    fs::write(&facets, r#"[{"facet":"beta"}]"#).unwrap();
    verify_hidden();
    fs::write(&facets, r#"[{"facet":"alpha"},{"facet":"beta"}]"#).unwrap();
    verify_hidden();
    fs::write(&facets, r#"[{"facet":"alpha"}]"#).unwrap();
    assert_eq!(search("4.75")["returned"], 1);
    grant(
        root,
        &["transactions", "transaction_rows"],
        ReadScope::WholeJournal,
    );
    let filtered = || {
        probe(
            root,
            "search",
            json!({"query":"4.75","facet":FACET_A,"summary":true}),
        )
        .unwrap()
    };
    assert_eq!(filtered()["total_matches"], 1);
    fs::write(&facets, r#"[{"facet":"beta"}]"#).unwrap();
    let stale = filtered();
    assert_eq!(stale["total_matches"], 0, "{stale}");
    assert_eq!(
        stale["coverage"]["live_examination_complete"], true,
        "{stale}"
    );
}

/// A purchase deleted or changed since the index was built is no match at all,
/// so nothing about the answer may count it.
#[test]
fn a_purchase_that_is_gone_from_its_file_is_never_counted() {
    let journal = fixture("transaction-stale-rows-");
    let root = journal.path();
    let dir = segment_dir(root, "20250220", "lunchmoney.123", "120000_300");
    fs::write(dir.join("talents/facets.json"), r#"[{"facet":"alpha"}]"#).unwrap();
    let rows = dir.join("transaction_rows.jsonl");
    let row = |id: i64, payee: &str| json!({"id":id,"date":"2025-02-20","payee":payee,"amount":"4.7500","currency":"usd"});
    let (gone, kept) = (row(42, "Cedar Cafe"), row(43, "Cedar Bakery"));
    let both = format!("{gone}\n{kept}\n");
    fs::write(&rows, &both).unwrap();
    solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();
    grant(
        root,
        &["transactions", "transaction_rows"],
        ReadScope::WholeJournal,
    );
    let ask = |more: Value| {
        let mut arguments = json!({"query": "Cedar", "dedup": "none"});
        for (name, value) in more.as_object().unwrap() {
            arguments[name] = value.clone();
        }
        probe(root, "search", arguments).unwrap()
    };
    let read = || {
        json!({
            "summary count": ask(json!({"summary": true}))["total_matches"],
            "returned": ask(json!({}))["returned"],
            "limit 1 returned": ask(json!({"limit": 1}))["returned"],
            "limit 1 has more": ask(json!({"limit": 1}))["has_more"],
            "one each day": ask(json!({"dedup": "day"}))["returned"],
        })
    };
    assert_eq!(
        read(),
        json!({"summary count": 2, "returned": 2, "limit 1 returned": 1,
            "limit 1 has more": true, "one each day": 1})
    );
    let mut wrong = Vec::new();
    for (state, text, expected) in [
        (
            "one deleted",
            format!("{{}}\n{kept}\n"),
            json!({"summary count": 1, "returned": 1, "limit 1 returned": 1,
                "limit 1 has more": false, "one each day": 1}),
        ),
        // One of the two is ranked last, where only `has_more` can tell of it.
        (
            "the other deleted",
            format!("{gone}\n{{}}\n"),
            json!({"summary count": 1, "returned": 1, "limit 1 returned": 1,
                "limit 1 has more": false, "one each day": 1}),
        ),
        (
            "one changed",
            format!("{}\n{kept}\n", row(42, "Harbor Books")),
            json!({"summary count": 1, "returned": 1, "limit 1 returned": 1,
                "limit 1 has more": false, "one each day": 1}),
        ),
        (
            "both deleted",
            String::new(),
            json!({"summary count": 0, "returned": 0, "limit 1 returned": 0,
                "limit 1 has more": false, "one each day": 0}),
        ),
    ] {
        fs::write(&rows, text).unwrap();
        let now = read();
        for (field, value) in expected.as_object().unwrap() {
            if &now[field] != value {
                wrong.push(format!("{state}: {field} is {} not {value}", now[field]));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    fs::write(&rows, both).unwrap();
    assert_eq!(read()["summary count"], 2);
}

#[test]
fn transaction_search_never_relaxes_a_decimal_or_fetches_a_replacement_row() {
    let journal = fixture("transaction-references-");
    let root = journal.path();
    let dir = segment_dir(root, "20250220", "lunchmoney.123", "120000_300");
    let rows = dir.join("transaction_rows.jsonl");
    let row = |id: i64, amount: &str| json!({"id":id,"date":"2025-02-20","payee":"Cedar Cafe","amount":amount,"currency":"usd"});
    let write = |text: String| {
        fs::write(&rows, text).unwrap();
        solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();
    };
    grant(
        root,
        &["transactions", "transaction_rows"],
        ReadScope::WholeJournal,
    );
    let search =
        |query: &str| probe(root, "search", json!({"query":query,"kind":"transactions"})).unwrap();
    let fetch = |reference: &Value| probe(root, "fetch", json!({"reference":reference}));
    write(format!("{}\n", row(42, "4.7501")));
    for query in ["4.75", "Cedar 4.75", "$4.75", "Cedar $4.75?", "4,75"] {
        let near = search(query);
        assert_eq!(near["returned"], 0, "{near}");
        assert_eq!(near["relaxed"], false, "{near}");
    }
    assert_eq!(search("4.7501")["returned"], 1);
    let original = row(42, "4.7500");
    let sibling = row(43, "7.1200");
    write(format!("{original}\n{sibling}\n"));
    for term in ["4.750", "Cedar $4.75?", "4,75"] {
        assert_eq!(search(term)["returned"], 1, "{term}");
    }
    let exact = search("4.75");
    assert_eq!(exact["returned"], 1, "{exact}");
    let first = &exact["results"][0]["reference"];
    assert!(fetch(first).is_ok());
    // Move the purchase. Its sibling now occupies row zero at the old path.
    let moved = segment_dir(root, "20250221", "lunchmoney.123", "120000_300");
    let mut next_day = original.clone();
    next_day["date"] = json!("2025-02-21");
    fs::write(
        moved.join("transaction_rows.jsonl"),
        format!("{next_day}\n"),
    )
    .unwrap();
    write(format!("{sibling}\n"));
    assert!(fetch(first).is_err());
    let second = search("7.12");
    let second = &second["results"][0]["reference"];
    assert!(fetch(second).is_ok());
    // An identical projection belonging to another ID also changes identity.
    write(format!("{}\n", row(44, "7.1200")));
    assert!(fetch(second).is_err());
    assert!(fetch(&search("7.12")["results"][0]["reference"]).is_ok());
}

#[test]
fn transaction_rows_required_before_search_and_transcript_reads() {
    let journal = fixture("transaction-grants-");
    let root = journal.path();
    let dir = segment_dir(root, "20250220", "lunchmoney.123", "120000_300");
    let rows = dir.join("transaction_rows.jsonl");
    let summary = dir.join("transaction_summary.md");
    let row = json!({"id":42,"date":"2025-02-20","time":null,"payee":"Cedar Cafe","amount":"4.7500","currency":"usd","is_pending":false,"location":{"lat":39.739236,"lon":-104.990251},"notes":"secretmemo"});
    fs::write(&rows, format!("{row}\n")).unwrap();
    fs::write(dir.join("talents/facets.json"), r#"[{"facet":"alpha"}]"#).unwrap();
    let legacy = segment_dir(root, "20250219", "bank", "080000_300");
    fs::write(
        legacy.join("transaction_transcript.md"),
        "oldpurchase 825.17",
    )
    .unwrap();
    let scan = || solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();
    scan();
    let hits = |q: &str| {
        probe(root, "search", json!({"query":q})).unwrap()["results"]
            .as_array()
            .unwrap()
            .clone()
    };
    let day = || {
        probe(root, "list_transcripts", json!({"day":"20250220"})).unwrap()["transcripts"]
            .as_array()
            .unwrap()
            .clone()
    };
    let read = || {
        probe(
            root,
            "get_transcript",
            json!({"reference":day()[0]["reference"]}),
        )
        .unwrap()["entries"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| solstone_core_format::markdown::plain_text_from_literal(v.as_str().unwrap()))
            .collect::<Vec<_>>()
            .join("\n")
    };
    let both = ["transactions", "transaction_rows"];
    grant(root, &both, ReadScope::WholeJournal);
    assert_eq!(hits("4.75").len(), 1);
    assert!(read().contains("4.7500"), "{}", read());
    fs::write(&summary, "Lunch at Cedar Cafe").unwrap();
    scan();
    for categories in [vec!["transcripts"], vec!["transcripts", "transaction_rows"]] {
        grant(root, &categories, ReadScope::WholeJournal);
        assert!(hits("4.75").is_empty() && hits("Cedar").is_empty());
        assert!(day().is_empty());
    }
    grant(root, &["transactions"], ReadScope::WholeJournal);
    assert!(hits("4.7500").is_empty() && hits("oldpurchase").is_empty());
    assert_eq!(hits("Cedar").len(), 1);
    assert!(read().contains("Cedar") && !read().contains("4.75"));
    assert_eq!(day()[0]["untimed"], true);
    grant(
        root,
        &both,
        ReadScope::Facets {
            ids: vec![FACET_A.into()],
        },
    );
    assert_eq!(hits("4.75").len(), 1);
    assert!(hits("oldpurchase").is_empty());
    grant(
        root,
        &both,
        ReadScope::Facets {
            ids: vec![FACET_B.into()],
        },
    );
    assert!(hits("4.75").is_empty() && day().is_empty());
    grant(root, &both, ReadScope::WholeJournal);
    let response = probe(
        root,
        "search",
        json!({"query":"4.75","kind":"transactions"}),
    )
    .unwrap();
    let reference = &response["results"][0]["reference"];
    let fetch = || probe(root, "fetch", json!({"reference":reference}));
    let fetched = fetch().unwrap();
    assert!(
        fetched.to_string().replace('\\', "").contains("4.7500"),
        "{fetched}"
    );
    assert_eq!(hits("oldpurchase").len(), 1);
    assert!(hits("39.739236").is_empty() && hits("secretmemo").is_empty());
    assert!(!read().contains("39.739236") && !read().contains("secretmemo"));
    fs::remove_file(&summary).unwrap();
    fs::write(&rows, format!("{row}\n").replace("4.7500", "5.7500")).unwrap();
    assert!(hits("4.75").is_empty(), "{:?}", hits("4.75"));
    assert!(fetch().is_err(), "{:?}", fetch());
    scan();
    assert!(fetch().is_err());
    assert_eq!(hits("5.75").len(), 1);
    for precision in ["places_names", "places_approx", "places_full"] {
        grant(
            root,
            &["transactions", "transaction_rows", "places", precision],
            ReadScope::WholeJournal,
        );
        let shown = read();
        assert_eq!(
            shown.contains("39.739236"),
            precision == "places_full",
            "{shown}"
        );
        assert!(!shown.contains("secretmemo"));
        let hit = hits("5.75");
        assert!(!hit[0].to_string().contains("39.739236"));
        let fetched = probe(root, "fetch", json!({"reference":hit[0]["reference"]})).unwrap();
        assert_eq!(
            fetched["text"].as_str().unwrap().contains("39.739236"),
            precision == "places_full",
            "{fetched}"
        );
        assert_eq!(
            shown.contains("merchant area"),
            precision == "places_approx",
            "{shown}"
        );
    }
    let old = &hits("5.75")[0]["reference"];
    grant(root, &["transactions"], ReadScope::WholeJournal);
    assert!(probe(root, "fetch", json!({"reference":old})).is_err());
    assert!(day().is_empty());
}

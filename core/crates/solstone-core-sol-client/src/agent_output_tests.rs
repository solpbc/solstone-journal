// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use crate::aggregate::handler_for;
use crate::command::{CommandContext, CommandOutput};
use crate::error::ClientError;
use crate::seam::HttpTransport;
use crate::transport::{ApiRequest, HttpResponse, SseRequest, SseStream, UploadRequest};
use pulldown_cmark::{Event, Options, Parser, Tag};
use serde_json::{Value, json};
use std::cell::RefCell;
use std::collections::{BTreeMap, VecDeque};

struct Replies(RefCell<VecDeque<(&'static str, Value)>>);
impl HttpTransport for Replies {
    fn request(&self, request: ApiRequest) -> Result<HttpResponse, ClientError> {
        let (path, value) = self
            .0
            .borrow_mut()
            .pop_front()
            .expect("unexpected HTTP request");
        assert_eq!(request.path, path);
        Ok(HttpResponse {
            status: 200,
            headers: vec![],
            body: value.to_string().into_bytes(),
            policy: request.policy,
        })
    }
    fn upload(&self, _: UploadRequest) -> Result<HttpResponse, ClientError> {
        panic!("unexpected upload")
    }
    fn open_sse(&self, _: SseRequest) -> Result<SseStream, ClientError> {
        panic!("unexpected stream")
    }
}
fn run(path: &[&str], args: &[&str], responses: Vec<(&'static str, Value)>) -> CommandOutput {
    let transport = Replies(RefCell::new(responses.into()));
    let args = args.iter().map(|arg| (*arg).to_owned()).collect::<Vec<_>>();
    let (_, handler) = handler_for(path).expect("registered command");
    let output = handler(CommandContext {
        args: &args,
        env: &BTreeMap::new(),
        stdin: "".into(),
        transport: &transport,
        clock: None,
        files: None,
        build_identity: None,
        client_item_ids: None,
        notification_sink: None,
        link_pairing: None,
        link_serve: None,
        link_status_probe: None,
    });
    assert!(transport.0.borrow().is_empty(), "unconsumed responses");
    output
}
fn active(text: &str) -> bool {
    Parser::new_ext(text, Options::all()).any(|event| {
        matches!(
            event,
            Event::Start(Tag::Image { .. } | Tag::Link { .. })
                | Event::Html(_)
                | Event::InlineHtml(_)
        )
    })
}
fn visible(text: &str) -> String {
    Parser::new_ext(text, Options::all())
        .filter_map(|event| match event {
            Event::Text(value) | Event::Code(value) => Some(value.into_string()),
            Event::SoftBreak | Event::HardBreak | Event::End(_) => Some(" ".into()),
            _ => None,
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}
fn inert(text: &str, original: &str) {
    assert!(!active(text), "active markup: {text:?}");
    assert_eq!(
        visible(text),
        original.split_whitespace().collect::<Vec<_>>().join(" ")
    );
}
const LEGACY: &str = "![cover](https://example.test/img.png) [open](https://example.test/) <img src='https://example.test/x'> 日本語";
#[test]
fn tentative_transcript_speakers_stay_out_of_identity_fields_and_truncated_names() {
    let path = "/app/transcripts/api/segment/20250205/mic/120000_300";
    let payload = json!({"speaker_labels":{"source":"audio","labels":[{"speaker":"obsolete"}]},
        "chunks":[{"type":"audio","sentence_id":1,"markdown":"Words","speaker_candidate":{"name":"Mina","entity_id":"mina"}}]});
    let args = ["20250205", "mic", "120000_300"];
    let plain = run(
        &["transcripts", "speakers"],
        &args,
        vec![(path, payload.clone())],
    );
    assert!(plain.stdout.contains("maybe Mina?"));
    let json_output = run(
        &["transcripts", "speakers"],
        &["20250205", "mic", "120000_300", "--json"],
        vec![(path, payload)],
    );
    let result: Value = serde_json::from_str(&json_output.stdout).unwrap();
    assert!(result["sentences"][0]["speaker"].is_null());
    assert_eq!(result["sentences"][0]["candidate"]["name"], "Mina");
    assert!(result["speaker_labels"].get("labels").is_none());
    let cut = run(
        &["transcripts", "read"],
        &["20250205", "--max", "7"],
        vec![(
            "/app/transcripts/api/read/20250205",
            json!({"markdown":"maybe Mina?: Words"}),
        )],
    );
    assert!(cut.stdout.starts_with("maybe M"));
    assert!(!cut.stderr.is_empty());
}

#[test]
fn legacy_image_markup_is_literal_in_search_fields_and_raw_json() {
    assert!(active(LEGACY), "positive control");
    for flags in [vec!["needle"], vec!["needle", "--json"]] {
        let output = run(
            &["journal", "search"],
            &flags,
            vec![(
                "/app/search/api/search",
                json!({
                    "days": [{"day":"20250205", "results":[{"text": LEGACY, "record":LEGACY,
                    "path":"20250205/import.text/011131_0/A&B[one]_transcript.md", "entry_id":12,
                    "facet":"work-project", "stream":"import-one", "idx":0}]}], "has_more":false
                }),
            )],
        );
        assert_eq!(output.exit, 0);
        assert!(
            !active(&output.stdout),
            "active raw JSON: {}",
            output.stdout
        );
        let body: Value = serde_json::from_str(&output.stdout).unwrap();
        let item = &body["days"][0]["results"][0];
        inert(item["text"].as_str().unwrap(), LEGACY);
        inert(item["record"].as_str().unwrap(), LEGACY);
        assert_eq!(
            item["path"],
            "20250205/import.text/011131_0/A&B[one]_transcript.md"
        );
        assert_eq!(item["entry_id"], 12);
        assert_eq!(item["facet"], "work-project");
        assert_eq!(body["has_more"], false);
    }
}

#[test]
fn split_json_fields_cannot_compose_a_link_in_raw_stdout() {
    let output = run(
        &["journal", "facets"],
        &[],
        vec![(
            "/app/settings/api/facets",
            json!({
                "items": ["[label", "](https://example.test/)", "![cover][id]", "[id]: https://example.test/x"],
                "path": "20250205/import-one/screen.jsonl", "offset": 0, "cursor": null
            }),
        )],
    );
    assert_eq!(output.exit, 0);
    assert!(!active(&output.stdout), "{}", output.stdout);
    let body: Value = serde_json::from_str(&output.stdout).unwrap();
    for (value, original) in body["items"].as_array().unwrap().iter().zip([
        "[label",
        "](https://example.test/)",
        "![cover][id]",
        "[id]: https://example.test/x",
    ]) {
        inert(value.as_str().unwrap(), original);
    }
    assert_eq!(body["path"], "20250205/import-one/screen.jsonl");
    assert_eq!(body["offset"], 0);
    assert!(body["cursor"].is_null());
}

#[test]
fn transcript_pages_are_literal_after_every_truncation_boundary() {
    let texts = [
        LEGACY,
        "~~~\n![cover](https://example.test/x)\n~~~",
        "![cover][id]\n\n[id]: https://example.test/x",
        "\\![cover](https://example.test/x)",
        "&lt;img src=x&gt;",
    ];
    for text in texts {
        for limit in 0..=text.len() {
            let limit_arg = limit.to_string();
            let output = run(
                &["transcripts", "read"],
                &["20250205", "--max", &limit_arg],
                vec![(
                    "/app/transcripts/api/read/20250205",
                    json!({"markdown":text}),
                )],
            );
            assert_eq!(output.exit, 0);
            let mut end = if limit == 0 { text.len() } else { limit };
            while !text.is_char_boundary(end) {
                end -= 1;
            }
            let prefix = &text[..end];
            assert!(!active(&output.stdout));
            if prefix.contains(['[', '<', '&']) {
                inert(&output.stdout, prefix);
            } else {
                assert_eq!(output.stdout.trim_end(), prefix.trim_end());
            }
            assert_eq!(output.stderr.is_empty(), limit == 0 || limit == text.len());
            assert!(!active(&output.stderr));
        }
    }
}

#[test]
fn activities_are_literal_in_plain_and_nested_json_records() {
    for json_mode in [false, true] {
        let args = if json_mode {
            vec!["--day", "20250205", "--json"]
        } else {
            vec!["--day", "20250205"]
        };
        let output = run(
            &["activities", "list"],
            &args,
            vec![(
                "/app/activities/api/day/20250205/records",
                json!({"items":[{
                    "markdown":LEGACY,
                    "record":{"id":"meeting-one", "day":"20250205", "title":LEGACY, "details":{"notes":[LEGACY]}, "active_entities":[LEGACY], "created_at":10}
                }]}),
            )],
        );
        assert_eq!(output.exit, 0);
        assert!(!active(&output.stdout));
        if json_mode {
            let body: Value = serde_json::from_str(&output.stdout).unwrap();
            inert(body[0]["title"].as_str().unwrap(), LEGACY);
            inert(body[0]["details"]["notes"][0].as_str().unwrap(), LEGACY);
            inert(body[0]["active_entities"][0].as_str().unwrap(), LEGACY);
            assert_eq!(body[0]["id"], "meeting-one");
            assert_eq!(body[0]["created_at"], 10);
        } else {
            inert(&output.stdout, LEGACY);
        }
    }
}

#[test]
fn entity_search_and_observation_pages_are_literal() {
    let output = run(
        &["entities", "search"],
        &["--query", "needle"],
        vec![(
            "/app/entities/api/search",
            json!({
                "items":[{"name":LEGACY,"description":LEGACY,"type":"person","facets":[LEGACY]}]
            }),
        )],
    );
    assert_eq!(output.exit, 0);
    assert!(!active(&output.stdout));
    assert!(visible(&output.stdout).contains(LEGACY));
    for flags in [
        vec![],
        vec!["--all"],
        vec!["--json"],
        vec!["--all", "--json"],
    ] {
        let mut args = vec!["needle", "--facet", "work-project"];
        args.extend(&flags);
        let output = run(
            &["entities", "observations"],
            &args,
            vec![
                (
                    "/app/entities/api/work-project/resolve",
                    json!({"resolved":{"name":LEGACY}}),
                ),
                (
                    "/app/entities/api/work-project/observations",
                    json!({"total":1,"has_more":false,"items":[{"id":1,"content":LEGACY}]}),
                ),
            ],
        );
        assert_eq!(output.exit, 0);
        assert!(!active(&output.stdout));
        if flags.contains(&"--json") {
            let body: Value = serde_json::from_str(&output.stdout).unwrap();
            inert(body["items"][0]["content"].as_str().unwrap(), LEGACY);
            assert_eq!(body["items"][0]["id"], 1);
        } else {
            assert!(visible(&output.stdout).contains(LEGACY));
        }
    }
}

#[test]
fn entity_network_history_and_resolution_errors_are_literal_on_both_streams() {
    for command in ["network", "history"] {
        for json_mode in [false, true] {
            let args = if json_mode {
                vec!["needle", "--json"]
            } else {
                vec!["needle"]
            };
            let route = if command == "network" {
                "/app/entities/api/network"
            } else {
                "/app/entities/api/history"
            };
            let body = json!({"entity_id":"person-one", "peer_id":"person-two", "peer_name":LEGACY,
                "total":1,"total_neighbors":1,"offset":0,
                "neighbors":[{"entity_id":"person-two","name":LEGACY,"evidence":[{"label":LEGACY}]}],
                "evidence":[{"label":LEGACY,"path":"20250205/import-one/screen.jsonl"}]
            });
            let output = run(&["entities", command], &args, vec![(route, body)]);
            assert_eq!(output.exit, 0);
            assert!(!active(&output.stdout));
            if json_mode {
                let body: Value = serde_json::from_str(&output.stdout).unwrap();
                inert(body["evidence"][0]["label"].as_str().unwrap(), LEGACY);
                inert(body["neighbors"][0]["name"].as_str().unwrap(), LEGACY);
                assert_eq!(body["entity_id"], "person-one");
            } else {
                assert!(visible(&output.stdout).contains(LEGACY));
            }
            let output = run(
                &["entities", command],
                &args,
                vec![(
                    route,
                    json!({
                        "resolved":null,"query":"needle","candidates":[{"id":"person-one","name":LEGACY}]
                    }),
                )],
            );
            assert_eq!(output.exit, 1);
            assert!(!active(&output.stdout));
            assert!(!active(&output.stderr));
            if json_mode {
                assert!(output.stderr.is_empty());
                let body: Value = serde_json::from_str(&output.stdout).unwrap();
                inert(body["candidates"][0]["name"].as_str().unwrap(), LEGACY);
            } else {
                assert!(output.stdout.is_empty());
                assert!(visible(&output.stderr).contains(LEGACY));
            }
        }
    }
    for body in [
        json!({"blocked":true,"blocked_name":LEGACY}),
        json!({"candidates":[{"name":LEGACY}]}),
    ] {
        let output = run(
            &["entities", "observations"],
            &["needle", "--facet", "work-project"],
            vec![("/app/entities/api/work-project/resolve", body)],
        );
        assert_eq!(output.exit, 1);
        assert!(output.stdout.is_empty());
        assert!(!active(&output.stderr));
        assert!(visible(&output.stderr).contains(LEGACY));
    }
}

#[test]
fn entity_list_and_empty_result_names_are_literal() {
    for (args, route, body) in [
        (
            vec!["--facet", "work"],
            "/app/entities/api/work",
            json!({"attached":[{"name":LEGACY,"description":LEGACY}]}),
        ),
        (
            vec!["--facet", "work", "--day", "20250205"],
            "/app/entities/api/work/detected",
            json!({"items":[{"name":LEGACY,"description":LEGACY}]}),
        ),
    ] {
        let output = run(&["entities", "list"], &args, vec![(route, body)]);
        assert_eq!(output.exit, 0);
        assert!(!active(&output.stdout));
        assert!(visible(&output.stdout).contains(LEGACY));
    }
    let output = run(
        &["entities", "observations"],
        &["needle", "--facet", "work"],
        vec![
            (
                "/app/entities/api/work/resolve",
                json!({"resolved":{"name":LEGACY}}),
            ),
            (
                "/app/entities/api/work/observations",
                json!({"total":0,"items":[]}),
            ),
        ],
    );
    assert_eq!(output.exit, 0);
    assert!(!active(&output.stdout));
    assert!(visible(&output.stdout).contains(LEGACY));
}

#[test]
fn json_syntax_escaping_preserves_quoted_references_and_numeric_values() {
    let path = "20250205/import.text/011131_0/A&[B]\\\"_transcript.md";
    let output = run(
        &["journal", "facets"],
        &[],
        vec![(
            "/app/settings/api/facets",
            json!({
                "id":"entity[one]&two", "path":path, "facet":"work[one]", "stream":"device&one",
                "source_refs":[{"path":path}], "title":LEGACY,
                "max":u64::MAX,"min":i64::MIN,"decimal":1.25,"empty":"", "null":null,"bool":true
            }),
        )],
    );
    assert!(!active(&output.stdout));
    let body: Value = serde_json::from_str(&output.stdout).unwrap();
    assert_eq!(body["id"], "entity[one]&two");
    assert_eq!(body["path"], path);
    assert_eq!(body["source_refs"][0]["path"], path);
    assert_eq!(body["facet"], "work[one]");
    assert_eq!(body["stream"], "device&one");
    assert_eq!(body["max"], u64::MAX);
    assert_eq!(body["min"], i64::MIN);
    assert_eq!(body["decimal"], 1.25);
    assert_eq!(body["empty"], "");
    assert!(body["null"].is_null());
    assert_eq!(body["bool"], true);
    inert(body["title"].as_str().unwrap(), LEGACY);
}

#[test]
fn full_reads_of_protected_results_are_literal() {
    for (args, body) in [
        (
            vec!["--path", "20250205/import-one/A&B[one].md"],
            json!({"path":"20250205/import-one/A&B[one].md","content":LEGACY}),
        ),
        (
            vec![
                "--path",
                "20250205/import-one/A&B[one].md",
                "--idx",
                "0",
                "--entry-id",
                "12",
            ],
            json!({"content":LEGACY}),
        ),
    ] {
        let output = run(
            &["journal", "read"],
            &args,
            vec![("/app/search/api/read", body)],
        );
        assert_eq!(output.exit, 0);
        assert!(!active(&output.stdout), "{}", output.stdout);
        let body: Value = serde_json::from_str(&output.stdout).unwrap();
        inert(body["content"].as_str().unwrap(), LEGACY);
        if body.get("path").is_some() {
            assert_eq!(body["path"], "20250205/import-one/A&B[one].md");
        }
    }

    let record = json!({"markdown":LEGACY,"record":{"id":"meeting-one","day":"20250205","title":LEGACY,"description":LEGACY,"details":{"notes":[LEGACY]}}});
    for (command, route) in [
        ("get", "/app/activities/api/day/20250205/record/meeting-one"),
        (
            "mute",
            "/app/activities/api/day/20250205/record/meeting-one/mute",
        ),
    ] {
        for json_mode in [false, true] {
            let mut args = vec!["meeting-one", "--facet", "work", "--day", "20250205"];
            if json_mode {
                args.push("--json");
            }
            let output = run(
                &["activities", command],
                &args,
                vec![(route, record.clone())],
            );
            assert_eq!(output.exit, 0);
            assert!(!active(&output.stdout), "{}", output.stdout);
            if json_mode {
                let body: Value = serde_json::from_str(&output.stdout).unwrap();
                inert(body["title"].as_str().unwrap(), LEGACY);
                inert(body["details"]["notes"][0].as_str().unwrap(), LEGACY);
                assert_eq!(body["id"], "meeting-one");
            } else {
                inert(&output.stdout, LEGACY);
            }
        }
    }

    for flags in [vec![], vec!["--json"]] {
        let output = run(
            &["entities", "overview"],
            &flags,
            vec![(
                "/app/entities/api/overview",
                json!({"totals":{"edges":1,"entities":1},"kinds":{"met":1},
                    "entities":[{"entity_id":"person-one","name":LEGACY,"type":"person","score":1.0,"count":1}]}),
            )],
        );
        assert_eq!(output.exit, 0);
        assert!(!active(&output.stdout), "{}", output.stdout);
        if flags.contains(&"--json") {
            let body: Value = serde_json::from_str(&output.stdout).unwrap();
            inert(body["entities"][0]["name"].as_str().unwrap(), LEGACY);
            assert_eq!(body["entities"][0]["entity_id"], "person-one");
        } else {
            assert!(visible(&output.stdout).contains(LEGACY));
        }
    }
}

type Case = (
    &'static [&'static str],
    Vec<&'static str>,
    &'static str,
    Value,
    bool,
);

/// Agent reads whose output carries journal text, each fed `text` wherever
/// the journal would supply it. The flag says whether text mode prints it.
fn journal_text_reads(text: &str) -> Vec<Case> {
    vec![
        (
            &["transcripts", "speakers"],
            vec!["20250205", "import-one", "120000_300"],
            "/app/transcripts/api/segment/20250205/import-one/120000_300",
            json!({"chunks":[{"type":"audio","sentence_id":1,"speaker_source":"audio","time":"12:00:00",
                "markdown":text,"speaker_label":{"name":text,"confidence_state":"high"}}]}),
            true,
        ),
        (
            &["speakers", "sentences"],
            vec!["20250205", "import-one", "120000_300", "audio"],
            "/app/speakers/api/review-cli/20250205/import-one/120000_300/audio",
            json!({"sentences":[{"sentence_id":1,"text":text,"has_embedding":true}]}),
            true,
        ),
        (
            &["speakers", "discover"],
            vec![],
            "/app/speakers/api/discovery/scan",
            json!({"clusters":[{"cluster_id":1,"size":1,"segment_count":1,
                "samples":[{"day":"20250205","stream":"import-one","segment_key":"120000_300","sentence_id":1,"text":text}]}]}),
            false,
        ),
        (
            &["speakers", "presence"],
            vec!["1"],
            "/app/speakers/api/discovery/cluster/1/presence",
            json!({"cluster_id":1,"facts":{},"evidence_complete":true,
                "candidates":{"co_presence":[{"name":text,"entity_id":"person-one"}],"mention":[]}}),
            true,
        ),
        (
            &["speakers", "suggest"],
            vec![],
            "/app/speakers/api/suggest",
            json!({"status":"ok","items":[{"type":"import_linkable","name":text}],"markdown":text}),
            true,
        ),
        (
            &["speakers", "resolve-names"],
            vec![],
            "/app/speakers/api/resolve-names",
            json!({"matches_found":[],"auto_merged":[{"alias":text,"canonical":"person-one","similarity":0.9}]}),
            true,
        ),
        (
            &["profile", "brief"],
            vec!["needle"],
            "/api/profile/needle/brief",
            json!({"entity_id":"person-one","name":text,"type":"person","description":text}),
            true,
        ),
        (
            &["profile", "full"],
            vec!["needle"],
            "/api/profile/needle",
            json!({"entity_id":"person-one","name":text,"type":"person","description":text,
                "aka":[text],"facets":["work"],"cadence":{}}),
            true,
        ),
        (
            &["entities", "ambiguities"],
            vec![],
            "/app/entities/api/ambiguities",
            json!({"items":[{"ambiguity_id":"a1","original_query":text,"status":"open",
                "ranked_candidates":[{"id":"person-one","name":text,"score":1}]}]}),
            true,
        ),
        (
            &["entities", "review"],
            vec![],
            "/app/entities/api/review",
            json!({"ambiguity_cards":[{"original_query":text}],"set_aside_ambiguities":[],"set_aside_merge_candidates":[]}),
            false,
        ),
        (
            &["entities", "merge-candidates"],
            vec![],
            "/app/entities/api/merge-candidates",
            json!({"items":[{"source":text,"target":text,"status":"open","facet":"work"}]}),
            true,
        ),
        (
            &["entities", "entity-history"],
            vec!["person-one"],
            "/app/entities/api/journal/entity/person-one/history",
            json!({"entity_id":"person-one","items":[{"seq":1,"kind":"update","ts":1,"version_id":"v1",
                "snapshot":{"name":text,"description":text}}]}),
            false,
        ),
        (
            &["facets", "list-candidates"],
            vec![],
            "/app/curation/api/facet/candidates",
            json!({"items":[{"name":text,"name_key":text.to_lowercase(),"status":"open","count":1}]}),
            true,
        ),
        (
            &["entities", "network"],
            vec!["needle"],
            "/app/entities/api/network",
            edge_body(text),
            true,
        ),
        (
            &["entities", "history"],
            vec!["needle"],
            "/app/entities/api/history",
            edge_body(text),
            true,
        ),
        (
            &["entities", "overview"],
            vec![],
            "/app/entities/api/overview",
            json!({"totals":{"edges":1,"entities":1},
                "entities":[{"entity_id":"person-one","name":text,"type":"person","score":1.0,"count":1}]}),
            true,
        ),
    ]
}

fn edge_body(text: &str) -> Value {
    json!({"entity_id":"person-one","peer_id":"person-two","peer_name":text,
        "total":1,"total_neighbors":1,"offset":0,
        "neighbors":[{"entity_id":"person-two","name":text,"evidence":[{"label":text}]}],
        "evidence":[{"label":text,"path":"20250205/import-one/A&B[one].jsonl"}]})
}

/// Reads whose only output is the server's JSON.
fn journal_json_reads(text: &str) -> Vec<Case> {
    vec![
        (
            &["journal", "facet", "show"],
            vec!["work"],
            "/app/settings/api/facet/work",
            json!({"name":"work","title":text,"description":text}),
            true,
        ),
        (
            &["journal", "import"],
            vec!["20250205_120000"],
            "/app/import/api/20250205_120000",
            json!({"id":"20250205_120000","original_filename":text,"summary":text}),
            true,
        ),
        (
            &["journal", "imports"],
            vec![],
            "/app/import/api/list",
            json!({"items":[{"id":"20250205_120000","original_filename":text,"summary":text}]}),
            true,
        ),
    ]
}

fn modes(cases: Vec<Case>, json_only: bool) -> Vec<(Case, bool)> {
    cases
        .into_iter()
        .flat_map(|case| {
            let modes: &[bool] = if json_only { &[true] } else { &[false, true] };
            modes.iter().map(move |&json| (case.clone(), json))
        })
        .collect()
}

fn all_reads(text: &str) -> Vec<(Case, bool)> {
    let mut reads = modes(journal_text_reads(text), false);
    reads.extend(modes(journal_json_reads(text), true));
    reads
}

fn run_read(((path, args, route, body, _), json_mode): &(Case, bool)) -> CommandOutput {
    let mut args = args.clone();
    if *json_mode && path[0] != "journal" {
        args.push("--json");
    }
    run(path, &args, vec![(route, body.clone())])
}

#[test]
fn other_reads_of_journal_text_are_literal() {
    for read in all_reads(LEGACY) {
        let ((path, _, _, _, text_shows), json_mode) = &read;
        let output = run_read(&read);
        assert_eq!(output.exit, 0, "{path:?}: {}", output.stderr);
        // `transcripts speakers` ends with usage lines naming arguments as
        // `<day>`; everything before them comes from the journal.
        let journal_text = output.stdout.split("\n\n* actionable").next().unwrap();
        assert!(!active(journal_text), "{path:?}: {}", output.stdout);
        if *json_mode {
            let value: Value = serde_json::from_str(&output.stdout).unwrap();
            let mut texts = Vec::new();
            collect_strings(&value, &mut texts);
            assert!(
                texts.iter().any(|text| visible(text) == LEGACY),
                "{path:?}: {}",
                output.stdout
            );
        } else if *text_shows {
            assert!(
                visible(&output.stdout).contains(LEGACY),
                "{path:?}: {}",
                output.stdout
            );
        }
    }
}

#[test]
fn reads_of_plain_journal_text_are_left_as_they_were() {
    for read in all_reads("plain words - two_three. done") {
        let ((path, _, _, _, _), json_mode) = &read;
        let output = run_read(&read);
        assert_eq!(output.exit, 0, "{path:?}: {}", output.stderr);
        if *json_mode {
            let value: Value = serde_json::from_str(&output.stdout).unwrap();
            let mut texts = Vec::new();
            collect_strings(&value, &mut texts);
            assert!(
                texts.iter().all(|text| !text.contains('\\')),
                "{path:?}: {}",
                output.stdout
            );
            if path[0] == "profile" {
                assert_eq!(output.stdout.trim_end().lines().count(), 1, "{path:?}");
            }
        } else {
            assert!(!output.stdout.contains('\\'), "{path:?}: {}", output.stdout);
        }
    }
}

fn collect_strings(value: &Value, out: &mut Vec<String>) {
    match value {
        Value::String(text) => out.push(text.clone()),
        Value::Array(items) => items.iter().for_each(|item| collect_strings(item, out)),
        Value::Object(object) => object.values().for_each(|item| collect_strings(item, out)),
        _ => {}
    }
}

#[test]
fn references_stay_usable_when_journal_text_is_escaped() {
    let references = [
        "person-one",
        "120000_300",
        "20250205/import-one/A&B[one].jsonl",
        "20250205",
        "import-one",
        "a1",
        "v1",
    ];
    for (plain, escaped) in all_reads("plain").iter().zip(all_reads("AT&T")) {
        let ((path, _, _, _, _), json_mode) = &escaped;
        let before = run_read(plain).stdout;
        let after = run_read(&escaped).stdout;
        for reference in references {
            assert_eq!(
                before.contains(reference),
                after.contains(reference),
                "{path:?} json={json_mode}: {reference} in {after}"
            );
        }
        if path == &["facets", "list-candidates"] && *json_mode {
            let body: Value = serde_json::from_str(&after).unwrap();
            assert_eq!(body[0]["name_key"], "at&t");
        }
    }
}

#[test]
fn usage_errors_are_left_as_written() {
    for path in [["profile", "brief"], ["profile", "full"]] {
        let output = run(&path, &[], vec![]);
        assert_ne!(output.exit, 0);
        assert!(output.stderr.contains("[OPTIONS]"), "{}", output.stderr);
    }
}

#[test]
fn transcript_truncation_notice_is_left_as_written() {
    let output = run(
        &["transcripts", "read"],
        &["20250205", "--max", "4"],
        vec![(
            "/app/transcripts/api/read/20250205",
            json!({"markdown":"plain words"}),
        )],
    );
    assert_eq!(output.exit, 0);
    assert!(!output.stderr.is_empty());
    assert!(!output.stderr.contains('\\'), "{}", output.stderr);
}

#[test]
fn an_agents_own_query_is_left_as_written_in_a_resolution_error() {
    let output = run(
        &["entities", "history"],
        &["AT&T"],
        vec![(
            "/app/entities/api/history",
            json!({"resolved":null,"query":"AT&T","candidates":[]}),
        )],
    );
    assert_eq!(output.exit, 1);
    assert!(output.stderr.contains("AT&T"), "{}", output.stderr);
}

#[test]
fn merge_previews_are_literal() {
    let output = run(
        &["entities", "merge"],
        &["person-one", "person-two"],
        vec![(
            "/app/entities/api/merge",
            json!({"status":"preview","target_identity":{"id":"person-two","name":LEGACY,"aka":[LEGACY]}}),
        )],
    );
    assert_eq!(output.exit, 0);
    assert!(!active(&output.stdout), "{}", output.stdout);
    let body: Value = serde_json::from_str(&output.stdout).unwrap();
    inert(body["target_identity"]["name"].as_str().unwrap(), LEGACY);
    assert_eq!(body["target_identity"]["id"], "person-two");
}

#[test]
fn a_merge_candidate_preview_reports_how_many_aliases_it_would_add() {
    let output = run(
        &["entities", "accept-merge-candidate"],
        &["person-one", "person-two", "--facet", "work"],
        vec![(
            "/app/entities/api/accept-merge-candidate",
            json!({"status":"preview","kind":"entity_merge","key":"k","fields":{
                "akas_added":2,"emails_added_count":1,"other_changes_not_previewed":true}}),
        )],
    );
    assert_eq!(output.exit, 0, "{}", output.stderr);
    let aliases = output
        .stdout
        .lines()
        .find(|line| line.contains("aliases"))
        .unwrap_or_else(|| panic!("{}", output.stdout));
    assert!(aliases.contains('2'), "{}", output.stdout);
}

type Write = (
    &'static [&'static str],
    Vec<&'static str>,
    Vec<(&'static str, Value)>,
);

/// Commands that change the journal and echo journal text back: stored names
/// they resolved, rows and records the server returns.
fn journal_text_echoes(text: &str) -> Vec<Write> {
    let resolved = json!({"facet_exists":true,"resolved":{"id":"person-one","name":text,"aka":[]}});
    let counts = json!({"segments_scanned":1,"speakers_found":{text:2},
        "speakers_unmatched":[text],"errors":[text]});
    vec![
        (
            &["speakers", "bootstrap"],
            vec![],
            vec![("/app/speakers/api/bootstrap", counts.clone())],
        ),
        (
            &["speakers", "bootstrap"],
            vec!["--json"],
            vec![("/app/speakers/api/bootstrap", counts.clone())],
        ),
        (
            &["speakers", "seed-from-imports"],
            vec![],
            vec![("/app/speakers/api/seed-from-imports", counts.clone())],
        ),
        (
            &["speakers", "seed-from-imports"],
            vec!["--json"],
            vec![("/app/speakers/api/seed-from-imports", counts)],
        ),
        (
            &["speakers", "attribute-segment"],
            vec!["20250205", "import-one", "120000_300", "--json"],
            vec![(
                "/app/speakers/api/attribute-segment",
                json!({"result":{"labels":[{"speaker":"person-one","method":"voice"}],"unmatched_texts":[text]}}),
            )],
        ),
        (
            &["speakers", "status"],
            vec![],
            vec![(
                "/app/speakers/api/status",
                json!({"speakers":[{"name":text}]}),
            )],
        ),
        (
            &["speakers", "identify-operations"],
            vec![],
            vec![(
                "/app/speakers/api/discovery/identify/operations",
                json!({"operations":[{"result":{"entity_name":text}}]}),
            )],
        ),
        (
            &["speakers", "merge-names"],
            vec!["alias-one", "person-one", "--yes"],
            vec![(
                "/app/speakers/api/merge-names",
                json!({"canonical_name":text,"akas_added":[text]}),
            )],
        ),
        (
            &["speakers", "detect"],
            vec![],
            vec![(
                "/app/speakers/api/owner/detect",
                json!({"samples":[{"text":text}]}),
            )],
        ),
        (
            &["entities", "aka"],
            vec!["needle", "alias-one", "--facet", "work"],
            vec![
                ("/app/entities/api/work/resolve", resolved.clone()),
                ("/app/entities/api/work/aka", json!({})),
            ],
        ),
        (
            &["entities", "update"],
            vec!["needle", "a new description", "--facet", "work"],
            vec![
                ("/app/entities/api/work/resolve", resolved.clone()),
                ("/app/entities/api/work/update-description", json!({})),
            ],
        ),
        (
            &["entities", "move"],
            vec!["needle", "--from", "work", "--to", "home"],
            vec![
                ("/app/entities/api/work/resolve", resolved.clone()),
                (
                    "/app/entities/api/home/resolve",
                    json!({"facet_exists":true}),
                ),
                ("/app/entities/api/move", json!({})),
            ],
        ),
        (
            &["entities", "observe"],
            vec!["needle", "met for coffee", "--facet", "work"],
            vec![
                ("/app/entities/api/work/resolve", resolved),
                (
                    "/app/entities/api/work/observe",
                    json!({"result":{"count":1}}),
                ),
            ],
        ),
        (
            &["entities", "detect"],
            vec![
                "person",
                "needle",
                "a description",
                "--facet",
                "work",
                "--day",
                "20250205",
            ],
            vec![("/app/entities/api/work/detected", json!({"name":text}))],
        ),
        (
            &["entities", "restore-version"],
            vec!["person-one", "v1", "--yes", "--json"],
            vec![(
                "/app/entities/api/journal/entity/person-one/restore",
                json!({"entity":{"id":"person-one","name":text,"aka":[text]}}),
            )],
        ),
        (
            &["entities", "resolve-ambiguity"],
            vec!["a1", "person-one", "--yes", "--json"],
            vec![(
                "/app/entities/api/ambiguities/a1/resolve",
                json!({"ambiguity":{"original_query":text},"entity":{"name":text}}),
            )],
        ),
        (
            &["journal", "facet", "mute"],
            vec!["work"],
            vec![(
                "/app/settings/api/facet/work",
                json!({"config":{"title":text,"description":text}}),
            )],
        ),
        (
            &["journal", "facet", "update"],
            vec!["work", "--emoji", "x"],
            vec![(
                "/app/settings/api/facet/work",
                json!({"config":{"title":text,"description":text}}),
            )],
        ),
        (
            &["body", "status"],
            vec!["--json"],
            vec![("/app/body/api/status", json!({"sources":[{"name":text}]}))],
        ),
    ]
}

#[test]
fn journal_text_echoed_by_commands_that_change_the_journal_is_literal() {
    let mut live = Vec::new();
    for (path, args, responses) in journal_text_echoes(LEGACY) {
        let output = run(path, &args, responses);
        assert_eq!(output.exit, 0, "{path:?} {args:?}: {}", output.stderr);
        let shown = match serde_json::from_str::<Value>(&output.stdout) {
            Ok(value) => {
                let mut texts = Vec::new();
                collect_strings(&value, &mut texts);
                texts.iter().any(|text| visible(text) == LEGACY)
            }
            Err(_) => visible(&output.stdout).contains(LEGACY),
        };
        if active(&output.stdout) || active(&output.stderr) || !shown {
            live.push(format!("{path:?} {args:?}: {}", output.stdout));
        }
    }
    assert!(live.is_empty(), "{live:#?}");
}

#[test]
fn body_commands_print_what_the_body_payloads_say() {
    let status = run(
        &["body", "status"],
        &[],
        vec![(
            "/app/body/api/status",
            json!({"coverage": {"start": "20260110", "end": "20260112"}, "days": 3,
                "imports": {"new": [{}, {}], "old": [{}]}}),
        )],
    );
    assert_eq!(status.exit, 0, "{}", status.stderr);
    assert_eq!(
        status.stdout,
        "imports: 3\ndays: 3\ncoverage: 20260110 to 20260112\n"
    );

    let day = run(
        &["body", "day"],
        &["20260110"],
        vec![(
            "/app/body/api/day/20260110",
            json!({"day": "20260110", "entry_total": 4,
                "sources": [{"name": "Apple Health"}, {"name": "Oura"}]}),
        )],
    );
    assert_eq!(
        day.stdout,
        "day: 20260110\nentries: 4\nsources: Apple Health, Oura\n"
    );

    let window = run(
        &["body", "window"],
        &[
            "--from",
            "2026-01-10T09:00:00Z",
            "--to",
            "2026-01-10T10:00:00Z",
        ],
        vec![(
            "/app/body/api/window",
            json!({"from": "a", "to": "b", "entry_total": 2,
                "signals": [{"label": "heart rate", "count_label": "2 readings"}]}),
        )],
    );
    assert_eq!(
        window.stdout,
        "window: a to b\nentries: 2\nheart rate: 2 readings\n"
    );
}

/// A place that only came up in the same entries isn't reported as company.
#[test]
fn connection_text_says_when_a_place_only_came_up() {
    let evidence = json!([{"day":"20260110","kind":"co-present","label":"Trip notes"}]);
    let neighbor = |id: &str, name: &str, class: &str| {
        json!({"entity_id":id,"name":name,"score":1.0,"count":2,"evidence_class":class,
            "kinds":{"co-present":{"count":2}},"evidence":evidence})
    };
    let network = run(
        &["entities", "network"],
        &["Ada"],
        vec![(
            "/app/entities/api/network",
            json!({"entity_id":"ada","total_neighbors":2,"neighbors":[
                neighbor("lisbon__place","Lisbon","came-up"),
                neighbor("grace","Grace","attendance")]}),
        )],
    );
    assert_eq!(network.exit, 0, "{}", network.stderr);
    let lines = network.stdout.lines().skip(1).collect::<Vec<_>>();
    assert_eq!(
        lines,
        [
            "  1. Lisbon (lisbon__place) score=1.00 count=2 kinds=co-present:2 (came-up)",
            "     - 20260110 co-present (came-up) - Trip notes",
            "  2. Grace (grace) score=1.00 count=2 kinds=co-present:2",
            "     - 20260110 co-present - Trip notes",
        ]
    );

    let history = run(
        &["entities", "history"],
        &["Ada", "Lisbon"],
        vec![(
            "/app/entities/api/history",
            json!({"entity_id":"ada","peer_id":"lisbon__place","peer_name":"Lisbon","total":1,
                "offset":0,"evidence_class":"came-up","evidence":evidence}),
        )],
    );
    assert_eq!(history.exit, 0, "{}", history.stderr);
    assert!(
        history
            .stdout
            .contains("  - 20260110 co-present (came-up) - Trip notes"),
        "{}",
        history.stdout
    );

    let overview = run(
        &["entities", "overview"],
        &[],
        vec![(
            "/app/entities/api/overview",
            json!({"totals":{"edges":2,"entities":1},"entities":[{"entity_id":"lisbon__place",
                "name":"Lisbon","type":"Place","score":1.0,"count":2,"evidence_class":"came-up",
                "kinds":{"co-present":{"count":2}}}]}),
        )],
    );
    assert_eq!(overview.exit, 0, "{}", overview.stderr);
    assert!(
        overview.stdout.contains("kinds=co-present:2 (came-up)"),
        "{}",
        overview.stdout
    );
}

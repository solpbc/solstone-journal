// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Corpus replay and derivation tests for the native Import read surface.

#[derive(Clone, Copy)]
pub(crate) enum Segment {
    Key(&'static str),
    AnyArrayIndex,
}
pub(crate) type JsonPath = &'static [Segment];
pub(crate) const CTIME_PATHS: &[JsonPath] = &[
    &[Segment::Key("created_at")],
    &[Segment::Key("imported_at")],
    &[
        Segment::Key("imports"),
        Segment::AnyArrayIndex,
        Segment::Key("created_at"),
    ],
    &[
        Segment::Key("imports"),
        Segment::AnyArrayIndex,
        Segment::Key("imported_at"),
    ],
];

#[cfg(test)]
pub(crate) mod tests {
    use std::{collections::BTreeSet, fs, path::Path};

    use axum::{
        body::{Body, to_bytes},
        http::{HeaderMap, Request, StatusCode},
    };
    use serde_json::{Value, json};
    use sha2::{Digest, Sha256};
    use tower::ServiceExt;

    use super::{CTIME_PATHS, JsonPath, Segment};
    use crate::test_support::{
        CONTENT, FAILED, OK, PENDING, phase_root, populated_root, seed_import,
    };

    const CORPUS: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../fixtures/convey_import_corpus.json"
    ));
    const BROWSER_WRITE_PATHS: &[&str] = &[
        "/app/import/api/save",
        "/app/import/api/save-path",
        "/app/import/api/meta",
        "/app/import/api/preview",
        "/app/import/api/start",
        "/app/import/api/journal-archive/preview",
    ];

    pub(crate) async fn request(
        root: &Path,
        method: &str,
        uri: &str,
        request_json: Option<&Value>,
    ) -> (StatusCode, String, Option<String>, Vec<u8>) {
        let (status, headers, body) = response(root, method, uri, request_json).await;
        let content_type = headers
            .get("content-type")
            .and_then(|value| value.to_str().ok())
            .unwrap_or("")
            .to_owned();
        let location = headers
            .get("location")
            .and_then(|value| value.to_str().ok())
            .map(ToOwned::to_owned);
        (status, content_type, location, body)
    }

    pub(crate) async fn response_header(
        root: &Path,
        method: &str,
        uri: &str,
        request_json: Option<&Value>,
        name: &str,
    ) -> Option<String> {
        let (_, headers, _) = response(root, method, uri, request_json).await;
        headers
            .get(name)
            .and_then(|value| value.to_str().ok())
            .map(ToOwned::to_owned)
    }

    pub(crate) async fn response(
        root: &Path,
        method: &str,
        uri: &str,
        request_json: Option<&Value>,
    ) -> (StatusCode, HeaderMap, Vec<u8>) {
        let mut builder = Request::builder().method(method).uri(uri);
        if request_json.is_some() {
            builder = builder.header("content-type", "application/json");
        }
        let body = request_json
            .map(|value| Body::from(serde_json::to_vec(value).expect("request JSON")))
            .unwrap_or_else(Body::empty);
        let response = solstone_core_convey_shell::router(root.to_path_buf())
            .oneshot(builder.body(body).expect("request"))
            .await
            .expect("router response");
        let status = response.status();
        let headers: HeaderMap = response.headers().clone();
        let body = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("response body")
            .to_vec();
        (status, headers, body)
    }

    pub(crate) async fn json_request(root: &Path, method: &str, uri: &str) -> (StatusCode, Value) {
        let (status, _, _, body) = request(root, method, uri, None).await;
        (
            status,
            serde_json::from_slice(&body).expect("JSON response"),
        )
    }

    fn normalize_path(value: &mut Value, path: JsonPath) {
        match (value, path) {
            (Value::Object(object), [Segment::Key(key)]) => {
                if let Some(value) = object.get_mut(*key) {
                    *value = Value::String("<DIR_CTIME>".to_owned());
                }
            }
            (Value::Object(object), [Segment::Key(key), rest @ ..]) => {
                if let Some(value) = object.get_mut(*key) {
                    normalize_path(value, rest);
                }
            }
            (Value::Array(items), [Segment::AnyArrayIndex, rest @ ..]) => {
                for item in items {
                    normalize_path(item, rest);
                }
            }
            _ => {}
        }
    }

    fn normalize(mut value: Value, paths: &[JsonPath]) -> Value {
        for path in paths {
            normalize_path(&mut value, path);
        }
        value
    }

    fn normalize_journal_root(value: Value, root: &str) -> Value {
        match value {
            Value::String(value) => Value::String(value.replace(root, "<JOURNAL_ROOT>")),
            Value::Array(items) => Value::Array(
                items
                    .into_iter()
                    .map(|value| normalize_journal_root(value, root))
                    .collect(),
            ),
            Value::Object(items) => Value::Object(
                items
                    .into_iter()
                    .map(|(key, value)| (key, normalize_journal_root(value, root)))
                    .collect(),
            ),
            value => value,
        }
    }

    fn canonical_json(value: &Value) -> String {
        match value {
            Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {
                serde_json::to_string(value).expect("scalar JSON")
            }
            Value::Array(items) => format!(
                "[{}]",
                items
                    .iter()
                    .map(canonical_json)
                    .collect::<Vec<_>>()
                    .join(",")
            ),
            Value::Object(items) => {
                let mut keys: Vec<_> = items.keys().collect();
                keys.sort_unstable();
                format!(
                    "{{{}}}",
                    keys.into_iter()
                        .map(|key| format!(
                            "{}:{}",
                            serde_json::to_string(key).unwrap(),
                            canonical_json(&items[key])
                        ))
                        .collect::<Vec<_>>()
                        .join(",")
                )
            }
        }
    }

    #[tokio::test]
    async fn ac4_corpus_replay_matches_every_recorded_case() {
        let corpus: Value = serde_json::from_str(CORPUS).expect("corpus JSON");
        let mut passed = 0;
        let mut unexpected = Vec::new();
        for phase in ["unestablished", "corrupt", "empty", "populated"] {
            let root = phase_root(phase);
            for case in corpus["phases"][phase].as_array().expect("phase cases") {
                let method = case["method"].as_str().expect("method");
                let path = case["path"].as_str().expect("path");
                let (status, content_type, location, mut actual_body) =
                    request(root.path(), method, path, case.get("request_json")).await;
                if case.get("body_normalized").is_some() && case.get("json").is_none() {
                    actual_body = String::from_utf8_lossy(&actual_body)
                        .replace(&*root.path().to_string_lossy(), "<JOURNAL_ROOT>")
                        .into_bytes();
                }
                let body_matches = if let Some(expected) = case.get("json") {
                    let mut expected = expected.clone();
                    // The recorded list predates whole-history source choices.
                    // Add that intentional field while retaining strict equality
                    // for every recorded field and all other response shapes.
                    if path == "/app/import/api/list" && matches!(phase, "empty" | "populated") {
                        expected["active_uploads"] = json!([]);
                        expected["source_options"] = if phase == "populated" {
                            json!(["chatgpt"])
                        } else {
                            json!([])
                        };
                        // Each row says whether it can be deleted as a whole:
                        // not while it runs or waits to.
                        if let Some(rows) = expected["imports"].as_array_mut() {
                            for row in rows {
                                let busy =
                                    matches!(row["status"].as_str(), Some("running" | "pending"));
                                row["deletable"] = json!(!busy);
                            }
                        }
                    }
                    // Recorded detail rows are legacy records. The new read-only
                    // authority field explicitly leaves them unknown.
                    if phase == "populated" && expected.get("import_json").is_some() {
                        expected["saved_start"] = json!({"state": "unknown", "active": false});
                        // Whether the page offers deleting it whole: not the
                        // one still waiting to run.
                        expected["deletable"] =
                            json!(!path.ends_with(crate::test_support::PENDING));
                    }
                    // The Apple Health card's too-large words name this
                    // platform's place to type the command, so no one
                    // recording holds them.
                    if let Some(items) = expected.get_mut("items").and_then(Value::as_array_mut) {
                        for item in items.iter_mut().filter(|item| {
                            item["name"] == "apple_health" && item.get("upload_prompt").is_some()
                        }) {
                            item["too_big_words"] = json!(
                                solstone_core_import_sources::body_status::too_big_to_upload_words(
                                )
                            );
                        }
                    }
                    if path == "/app/import/api/sources" && expected.get("items").is_some() {
                        expected["resumable"] = json!({
                            "threshold_bytes": crate::uploads::RESUMABLE_THRESHOLD_BYTES,
                            "chunk_bytes": crate::uploads::RESUMABLE_CHUNK_BYTES,
                            "max_file_bytes": crate::uploads::MAX_UPLOAD_FILE_BYTES,
                        });
                        expected["categories"] = json!(crate::imports::catalog_categories(
                            solstone_core_convey_http::window_catalog::ENGLISH
                        ));
                    }
                    serde_json::from_slice::<Value>(&actual_body)
                        .map(|mut value| {
                            if path == "/app/import/api/sources"
                                && let Some(items) =
                                    value.get_mut("items").and_then(Value::as_array_mut)
                            {
                                for item in items {
                                    if let Some(obj) = item.as_object_mut() {
                                        for additive in [
                                            "scope_label",
                                            "categories",
                                            "synonyms",
                                            "family",
                                            "popular",
                                            "heavy_desktop",
                                            "generic_catchall",
                                            "catalog_rank",
                                            "href",
                                        ] {
                                            obj.remove(additive);
                                        }
                                    }
                                }
                            }
                            if case.get("body_normalized").is_some() {
                                normalize_journal_root(value, &root.path().to_string_lossy())
                            } else {
                                value
                            }
                        })
                        .map(|value| normalize(value, CTIME_PATHS))
                        .ok()
                        .as_ref()
                        == Some(&expected)
                } else if let Some(recorded) = case.get("body_sha256").and_then(Value::as_str) {
                    actual_body.len() == case["body_bytes"].as_u64().expect("body bytes") as usize
                        && format!("{:x}", Sha256::digest(&actual_body)) == recorded
                } else {
                    // No recorded digest: a served frontend asset, deliberately not
                    // body-asserted. Status, content type and Location above still are.
                    // See the fixture's corpus_maintenance note.
                    true
                };
                let matches = status.as_u16() == case["status"].as_u64().expect("status") as u16
                    && content_type
                        == solstone_core_convey_shell::assets::served_type(
                            path,
                            status.as_u16(),
                            case["content_type"].as_str().expect("content type"),
                        )
                    && location.as_deref() == case.get("location").and_then(Value::as_str)
                    && body_matches;
                if matches {
                    passed += 1;
                } else {
                    let body_prefix = String::from_utf8_lossy(&actual_body)
                        .chars()
                        .take(2000)
                        .collect::<String>();
                    unexpected.push(format!("{phase} {method} {path}: status={status}, content_type={content_type}, location={location:?}, body_prefix={body_prefix}"));
                }
            }
        }
        assert_eq!(passed, 88, "unexpected replay cases: {unexpected:?}");
        assert!(
            unexpected.is_empty(),
            "unexpected replay cases: {unexpected:?}"
        );
    }

    #[tokio::test]
    async fn ac5_import_shell_matches_real_shell_bytes_in_established_phases() {
        let shell = solstone_core_convey_shell::assets::served_from_source(include_bytes!(
            "../../solstone-core-convey-shell/assets/static/shell.html"
        ));
        let shell = shell.as_slice();
        for phase in ["empty", "populated"] {
            let root = phase_root(phase);
            let (status, content_type, _, body) =
                request(root.path(), "GET", "/app/import/", None).await;
            assert_eq!(status, StatusCode::OK, "{phase}");
            assert_eq!(
                content_type, "text/html; charset=utf-8; solstone-continuity=1",
                "{phase}"
            );
            assert_eq!(body.as_slice(), shell, "{phase}");
        }
    }

    #[tokio::test]
    async fn ac6_populated_sources_match_the_recorded_catalogue() {
        let root = populated_root();
        let (status, body) = json_request(root.path(), "GET", "/app/import/api/sources").await;
        assert_eq!(status, StatusCode::OK);
        let expected = [
            "ics",
            "chatgpt",
            "claude",
            "gemini",
            "journal_archive",
            "audio_archive",
            "recording",
            "document",
            "image",
            "strava",
            "apple_health",
            "evernote",
            "google_takeout",
            "apple_journal",
            "daylio",
            "day_one",
            "facebook",
            "linkedin",
            "mem",
            "old_blogs",
            "quick",
        ];
        assert_eq!(body["total"], expected.len());
        let rows = body["items"].as_array().expect("items array");
        assert_eq!(
            rows.iter()
                .map(|row| row["name"].as_str().unwrap())
                .collect::<Vec<_>>(),
            expected
        );
        let expected_keys: BTreeSet<_> = [
            "name",
            "display_name",
            "icon",
            "description",
            "input_type",
            "upload_prompt",
            "has_guide",
            "accept",
            "icon_svg",
            "scope_label",
            "categories",
            "synonyms",
            "family",
            "popular",
            "heavy_desktop",
            "generic_catchall",
            "catalog_rank",
            "href",
        ]
        .into_iter()
        .collect();
        assert!(rows.iter().all(|row| {
            let mut expected_keys = expected_keys.clone();
            if row["name"] == "audio_archive" {
                expected_keys.insert("time_zones");
            }
            if row["name"] == "apple_health" {
                expected_keys.insert("too_big_words");
            }
            row.as_object()
                .unwrap()
                .keys()
                .map(String::as_str)
                .collect::<BTreeSet<_>>()
                == expected_keys
        }));
        let expected: Value = serde_json::from_str(CORPUS).unwrap();
        let case = expected["phases"]["populated"]
            .as_array()
            .unwrap()
            .iter()
            .find(|case| case["path"] == "/app/import/api/sources")
            .unwrap();
        // The platform's too-large words, resumable upload limits, and catalog
        // metadata aren't in the frozen recording (see ac4).
        assert_eq!(
            body["resumable"],
            json!({
                "threshold_bytes": crate::uploads::RESUMABLE_THRESHOLD_BYTES,
                "chunk_bytes": crate::uploads::RESUMABLE_CHUNK_BYTES,
                "max_file_bytes": crate::uploads::MAX_UPLOAD_FILE_BYTES,
            })
        );
        assert_eq!(
            body["categories"],
            json!(crate::imports::catalog_categories(
                solstone_core_convey_http::window_catalog::ENGLISH
            ))
        );
        let mut recorded_shape = body.clone();
        recorded_shape.as_object_mut().unwrap().remove("resumable");
        recorded_shape.as_object_mut().unwrap().remove("categories");
        for item in recorded_shape["items"].as_array_mut().unwrap() {
            let obj = item.as_object_mut().unwrap();
            for additive in [
                "too_big_words",
                "scope_label",
                "categories",
                "synonyms",
                "family",
                "popular",
                "heavy_desktop",
                "generic_catchall",
                "catalog_rank",
                "href",
            ] {
                obj.remove(additive);
            }
        }
        assert_eq!(
            format!("{:x}", Sha256::digest(canonical_json(&recorded_shape))),
            case["body_sha256"]
        );
    }

    #[tokio::test]
    async fn ac7_populated_list_is_a_heterogeneous_array() {
        let root = populated_root();
        let (_, body) = json_request(root.path(), "GET", "/app/import/api/list").await;
        let rows = body["imports"]
            .as_array()
            .expect("imports sequence, not map");
        assert_eq!(rows.len(), 4);
        assert_eq!(
            rows.iter()
                .filter(|row| row.as_object().unwrap().len() == 25)
                .count(),
            3
        );
        assert_eq!(
            rows.iter()
                .filter(|row| row.as_object().unwrap().len() == 18)
                .count(),
            1
        );
    }

    #[tokio::test]
    async fn ac8_populated_list_orders_by_upload_timestamp_not_ctime() {
        let root = phase_root("empty");
        seed_import(
            root.path(),
            "20260101_000000",
            "old.txt",
            "text/plain",
            "old",
            Some(json!({"processed": true})),
            b"old\n",
        );
        seed_import(
            root.path(),
            "20260102_000000",
            "new.txt",
            "text/plain",
            "new",
            Some(json!({"processed": true})),
            b"new\n",
        );
        for (timestamp, upload) in [
            ("20260101_000000", 2_000_000.0),
            ("20260102_000000", 1_000_000.0),
        ] {
            let path = root
                .path()
                .join("imports")
                .join(timestamp)
                .join("import.json");
            let mut metadata: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
            metadata["upload_timestamp"] = json!(upload);
            fs::write(path, serde_json::to_vec(&metadata).unwrap()).unwrap();
        }
        let (_, body) = json_request(root.path(), "GET", "/app/import/api/list").await;
        assert_eq!(body["imports"][0]["timestamp"], "20260101_000000");
    }

    #[tokio::test]
    async fn ac9_both_routes_project_seven_key_manifests_without_writing() {
        let root = phase_root("empty");
        let jsonl = "20260103_000000";
        let markdown = "20260104_000000";
        seed_import(
            root.path(),
            jsonl,
            "source.jsonl",
            "application/json",
            "jsonl",
            Some(
                json!({"source_type":"chatgpt", "all_created_files":["chronicle/20260103/import.chatgpt/key-a/conversation_transcript.jsonl"]}),
            ),
            b"jsonl\n",
        );
        seed_import(
            root.path(),
            markdown,
            "source.md",
            "text/markdown",
            "markdown",
            Some(
                json!({"source_type":"obsidian", "all_created_files":["chronicle/20260104/import.obsidian/key-b/note.md"]}),
            ),
            b"markdown\n",
        );
        let transcript = root.path().join("chronicle/20260103/import.chatgpt/key-a");
        fs::create_dir_all(&transcript).unwrap();
        let unicode_preview = format!("{}😀{}", "a".repeat(79), "z".repeat(200));
        fs::write(
            transcript.join("conversation_transcript.jsonl"),
            format!(
                "{{\"topics\":\"\"}}\n{{\"speaker\":\"Human\",\"text\":{}}}\n",
                serde_json::to_string(&unicode_preview).unwrap()
            ),
        )
        .unwrap();
        let note = root.path().join("chronicle/20260104/import.obsidian/key-b");
        fs::create_dir_all(&note).unwrap();
        fs::write(note.join("note.md"), "## One\nfirst\n## Two\nsecond\n").unwrap();
        for (timestamp, expected_prefix) in [(jsonl, "seg-"), (markdown, "item-")] {
            let uri = format!("/app/import/api/{timestamp}/content");
            let (status, _, _, first) = request(root.path(), "GET", &uri, None).await;
            assert_eq!(status, StatusCode::OK, "{timestamp} first route");
            let manifest = root
                .path()
                .join("imports")
                .join(timestamp)
                .join("content_manifest.jsonl");
            assert!(!manifest.exists(), "a read must not create a manifest");
            let body: Value = serde_json::from_slice(&first).unwrap();
            let rows = body["items"].as_array().unwrap();
            let keys: BTreeSet<_> = ["id", "title", "date", "type", "preview", "meta", "segments"]
                .into_iter()
                .collect();
            assert!(rows.iter().all(|row| {
                row.as_object()
                    .unwrap()
                    .keys()
                    .map(String::as_str)
                    .collect::<BTreeSet<_>>()
                    == keys
                    && row["id"].as_str().unwrap().starts_with(expected_prefix)
            }));
            if timestamp == jsonl {
                assert_eq!(rows[0]["preview"].as_str().unwrap().chars().count(), 200);
                assert_eq!(rows[0]["title"].as_str().unwrap().chars().count(), 80);
                assert!(rows[0]["title"].as_str().unwrap().ends_with('😀'));
            } else {
                assert_eq!(rows.len(), 2);
                assert_eq!(rows[0]["title"], "One");
            }
            let (_, _, _, second) = request(root.path(), "GET", &uri, None).await;
            assert_eq!(first, second, "{timestamp} projects the same content");
        }
        let detail = "20260105_000000";
        seed_import(
            root.path(),
            detail,
            "detail.jsonl",
            "application/json",
            "detail",
            Some(
                json!({"source_type":"chatgpt", "all_created_files":["chronicle/20260105/import.chatgpt/key-c/conversation_transcript.jsonl"]}),
            ),
            b"detail\n",
        );
        let detail_transcript = root.path().join("chronicle/20260105/import.chatgpt/key-c");
        fs::create_dir_all(&detail_transcript).unwrap();
        fs::write(
            detail_transcript.join("conversation_transcript.jsonl"),
            "{\"topics\":\"detail\"}\n{\"speaker\":\"Human\",\"text\":\"hello\"}\n",
        )
        .unwrap();
        let detail_uri = format!("/app/import/api/{detail}/content/seg-0");
        let (status, _, _, first) = request(root.path(), "GET", &detail_uri, None).await;
        assert_eq!(status, StatusCode::OK, "detail route first request");
        let manifest = root
            .path()
            .join("imports")
            .join(detail)
            .join("content_manifest.jsonl");
        assert!(
            !manifest.exists(),
            "a detail read must not create a manifest"
        );
        let body: Value = serde_json::from_slice(&first).unwrap();
        let row = &body["item"];
        let keys: BTreeSet<_> = ["id", "title", "date", "type", "preview", "meta", "segments"]
            .into_iter()
            .collect();
        assert_eq!(
            row.as_object()
                .unwrap()
                .keys()
                .map(String::as_str)
                .collect::<BTreeSet<_>>(),
            keys
        );
        assert_eq!(row["id"], "seg-0");
        let (_, _, _, second) = request(root.path(), "GET", &detail_uri, None).await;
        assert_eq!(first, second, "detail route projects the same content");
    }

    #[tokio::test]
    async fn note_detail_reads_markdown_and_refuses_an_external_symlink() {
        let root = phase_root("empty");
        let stamp = "20260907_090000";
        let segment = root
            .path()
            .join("chronicle/20260907/import.obsidian/note-a");
        fs::create_dir_all(&segment).unwrap();
        let transcript = segment.join("note_transcript.md");
        fs::write(&transcript, "# garden\n\nPlant the orchard in October.").unwrap();
        seed_import(
            root.path(),
            stamp,
            "note.md",
            "text/markdown",
            "markdown",
            Some(
                json!({"source_type":"obsidian", "all_created_files":["chronicle/20260907/import.obsidian/note-a/note_transcript.md"]}),
            ),
            b"note",
        );
        let uri = format!("/app/import/api/{stamp}/content/item-0");
        let (status, body) = json_request(root.path(), "GET", &uri).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(
            body["content"][0],
            json!({"type":"markdown","content":"# garden\n\nPlant the orchard in October."})
        );
        assert!(
            !root
                .path()
                .join(format!("imports/{stamp}/content_manifest.jsonl"))
                .exists()
        );
        // Also exercise persisted manifests, so containment is not only in projection.
        fs::write(
            root.path()
                .join(format!("imports/{stamp}/content_manifest.jsonl")),
            format!("{}\n", body["item"]),
        )
        .unwrap();
        let outside = tempfile::tempdir().unwrap();
        fs::write(outside.path().join("private.md"), "OUTSIDE_SENTINEL").unwrap();
        fs::remove_file(&transcript).unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink(outside.path().join("private.md"), &transcript).unwrap();
        #[cfg(windows)]
        std::os::windows::fs::symlink_file(outside.path().join("private.md"), &transcript).unwrap();
        let (status, body) = json_request(root.path(), "GET", &uri).await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(body["reason_code"], "import_content_failed");
        assert!(!body.to_string().contains("OUTSIDE_SENTINEL"));
    }

    #[tokio::test]
    async fn ac10_populated_content_list_matches_filter_and_not_found_contracts() {
        let root = populated_root();
        let (status, body) = json_request(
            root.path(),
            "GET",
            &format!("/app/import/api/{CONTENT}/content?month=202608&per_page=1&page=2"),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(
            (
                body["total"].clone(),
                body["pages"].clone(),
                body["items"].as_array().unwrap().len()
            ),
            (json!(2), json!(2), 1)
        );
        assert_eq!(body["months"], json!({"202608":2,"202609":1}));
        let (status, body) =
            json_request(root.path(), "GET", &format!("/app/import/api/{OK}/content")).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        // Distinct from `import_not_found`'s reason_code and message: this import exists
        // and is visible in the list, it just has nothing browsable — "isn't in your
        // journal" would be wrong here.
        assert_eq!(body["reason_code"], "import_content_unavailable");
        assert_eq!(body["error"], "there's nothing to browse for this import.");
        let corrupt = "20260106_000000";
        let directory = root.path().join("imports").join(corrupt);
        fs::create_dir_all(&directory).unwrap();
        fs::write(directory.join("imported.json"), "{").unwrap();
        let (status, body) = json_request(
            root.path(),
            "GET",
            &format!("/app/import/api/{corrupt}/content"),
        )
        .await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(body["reason_code"], "import_metadata_failed");
    }

    #[tokio::test]
    async fn ac11_populated_detail_bodies_preserve_status_and_errors() {
        let root = populated_root();
        for (timestamp, status, error) in [
            (OK, "success", Value::Null),
            (
                FAILED,
                "failed",
                json!("calendar payload could not be parsed"),
            ),
            (PENDING, "pending", Value::Null),
        ] {
            let (code, body) =
                json_request(root.path(), "GET", &format!("/app/import/api/{timestamp}")).await;
            assert_eq!(code, StatusCode::OK, "{timestamp}");
            assert_eq!(body["status"], status, "{timestamp}");
            assert_eq!(body["error"], error, "{timestamp}");
        }
        let (code, body) =
            json_request(root.path(), "GET", "/app/import/api/20991231_235959").await;
        assert_eq!(
            (code, body["reason_code"].clone()),
            (StatusCode::NOT_FOUND, json!("import_not_found"))
        );
        let directory = root.path().join("imports").join(FAILED);
        let decisions = root.path().join("decisions.jsonl");
        fs::write(&decisions, "").unwrap();
        let mut imported: Value =
            serde_json::from_slice(&fs::read(directory.join("imported.json")).unwrap()).unwrap();
        imported["merge_summary"] = json!({});
        imported["merge_log_path"] = json!(decisions);
        imported["merge_staging_path"] = json!("staging");
        imported["summary_errors"] = json!(["summary failed"]);
        fs::write(
            directory.join("imported.json"),
            serde_json::to_vec(&imported).unwrap(),
        )
        .unwrap();
        fs::write(
            directory.join("import.json"),
            serde_json::to_vec(&json!({
                "attempt": {
                    "attempt_id": format!("{FAILED}:1"),
                    "generation": 1,
                    "state": "completed",
                    "started_at_ms": 1000,
                },
                "staged_entities": {
                    "attempt_id": format!("{FAILED}:1"),
                    "entities": [{
                        "source_id": "ent-1",
                        "source_name": "Qxjvplmzt",
                        "staging_path": "entities/qxjvplmzt.json"
                    }]
                }
            }))
            .unwrap(),
        )
        .unwrap();
        fs::write(
            directory.join("segments.json"),
            json!({"segments":["one"]}).to_string(),
        )
        .unwrap();
        let (_, body) =
            json_request(root.path(), "GET", &format!("/app/import/api/{FAILED}")).await;
        assert_eq!(body["segments_json"], json!({"segments":["one"]}));
        assert_eq!(
            body["merge_artifact_paths"],
            json!({"decisions":decisions,"staging":"staging"})
        );
        assert_eq!(
            body["staged_entities"],
            json!({
                "attempt_id": format!("{FAILED}:1"),
                "rows": [{"source_id":"ent-1","source_name":"Qxjvplmzt","staging_path":"entities/qxjvplmzt.json"}],
                "omitted": 0
            })
        );
        assert_eq!(body["summary_errors"], json!(["summary failed"]));
    }

    #[test]
    fn no_guide_shows_an_owner_a_text_id() {
        let guides = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/guides");
        let mut read = 0;
        for guide in std::fs::read_dir(guides).unwrap() {
            let path = guide.unwrap().path();
            let shown = crate::assets::guide_markdown(
                solstone_core_convey_http::window_catalog::ENGLISH,
                &std::fs::read_to_string(&path).unwrap(),
            );
            assert!(
                !shown.contains("{{") && !shown.contains("journal.window."),
                "{}: {shown}",
                path.display()
            );
            read += 1;
        }
        assert!(read > 10);
    }

    #[tokio::test]
    async fn ac13_guides_reject_decoded_traversal_and_case_variants() {
        let root = populated_root();
        let (code, content_type, _, bytes) =
            request(root.path(), "GET", "/app/import/api/guide/ics", None).await;
        assert_eq!(
            (code, content_type, bytes),
            (
                StatusCode::OK,
                "text/markdown; charset=utf-8".to_owned(),
                crate::assets::guide_markdown(
                    solstone_core_convey_http::window_catalog::ENGLISH,
                    include_str!("../assets/guides/ics.md"),
                )
                .into_bytes()
            )
        );
        let (code, missing) = json_request(root.path(), "GET", "/app/import/api/guide/nope").await;
        assert_eq!(
            (code, missing),
            (
                StatusCode::NOT_FOUND,
                json!({"detail":"No guide available for 'nope'","error":"that file isn't available.","reason_code":"file_not_found"})
            )
        );
        for path in ["..", "%2e%2e%2f", "ICS"] {
            let (code, body) =
                json_request(root.path(), "GET", &format!("/app/import/api/guide/{path}")).await;
            assert_eq!(
                (code, body),
                (
                    StatusCode::BAD_REQUEST,
                    json!({"detail":"Invalid source name","error":"one of those values couldn't be used.","reason_code":"invalid_request_value"})
                )
            );
        }
    }

    #[tokio::test]
    async fn ac14_list_is_behind_the_three_session_gate_outcomes() {
        for (phase, expected) in [
            ("unestablished", StatusCode::FOUND),
            ("empty", StatusCode::OK),
            ("corrupt", StatusCode::INTERNAL_SERVER_ERROR),
        ] {
            let root = phase_root(phase);
            let (status, _, location, _) =
                request(root.path(), "GET", "/app/import/api/list", None).await;
            assert_eq!(status, expected, "{phase}");
            if phase == "unestablished" {
                assert_eq!(location.as_deref(), Some("/init"));
            }
        }
    }

    #[tokio::test]
    async fn ac15_registered_write_routes_preserve_phase_guards() {
        for phase in ["unestablished", "corrupt"] {
            let root = phase_root(phase);
            for path in BROWSER_WRITE_PATHS {
                let (status, content_type, location, _) =
                    request(root.path(), "POST", path, None).await;
                if phase == "unestablished" {
                    assert_eq!(
                        (status, location.as_deref()),
                        (StatusCode::FOUND, Some("/init")),
                        "{path}"
                    );
                } else {
                    assert_eq!(
                        (status, content_type),
                        (
                            StatusCode::INTERNAL_SERVER_ERROR,
                            "application/json".to_owned()
                        ),
                        "{path}"
                    );
                }
            }
        }
    }

    #[test]
    fn ac17_status_timeout_and_processing_completed_are_derivations() {
        let root = phase_root("empty");
        let timestamp = "20260108_000000";
        let import_dir = root.path().join("imports").join(timestamp);
        fs::create_dir_all(&import_dir).unwrap();

        let meta = json!({
            "task_id": "task_123",
            "upload_timestamp": 100_000.0 * 1000.0,
            "source": "ics"
        });
        fs::write(
            import_dir.join("import.json"),
            serde_json::to_vec(&meta).unwrap(),
        )
        .unwrap();

        let proj_running = solstone_core_import::projection::project_import_result_with_clock(
            root.path(),
            timestamp,
            101_000.0,
        );
        assert_eq!(
            proj_running.status,
            solstone_core_import::projection::ProjectionStatus::Running
        );
        assert_eq!(proj_running.error, None);

        let proj_timeout = solstone_core_import::projection::project_import_result_with_clock(
            root.path(),
            timestamp,
            104_000.0,
        );
        assert_eq!(
            proj_timeout.status,
            solstone_core_import::projection::ProjectionStatus::Failed
        );
        assert_eq!(
            proj_timeout.error,
            Some("Import never completed".to_string())
        );
        assert_eq!(proj_timeout.error_stage, Some("timeout".to_string()));

        let completed_meta = json!({
            "task_id": "task_123",
            "upload_timestamp": 100_000.0 * 1000.0,
            "processing_completed": true,
            "source": "ics"
        });
        fs::write(
            import_dir.join("import.json"),
            serde_json::to_vec(&completed_meta).unwrap(),
        )
        .unwrap();
        let proj_success = solstone_core_import::projection::project_import_result_with_clock(
            root.path(),
            timestamp,
            200_000.0,
        );
        assert_eq!(
            proj_success.status,
            solstone_core_import::projection::ProjectionStatus::Success
        );
    }

    #[test]
    fn ac17a_non_numeric_task_id_times_out_from_upload_timestamp_and_sorts_by_it() {
        let root = phase_root("empty");
        for (timestamp, upload_sec) in [
            ("20260108_000000", 100_000.0),
            ("20260109_000000", 199_000.0),
        ] {
            seed_import(
                root.path(),
                timestamp,
                "waiting.md",
                "text/plain",
                "timeout",
                None,
                b"# waiting\n",
            );
            let path = root
                .path()
                .join("imports")
                .join(timestamp)
                .join("import.json");
            let mut metadata: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
            metadata["task_id"] = json!("task");
            metadata["upload_timestamp"] = json!(upload_sec * 1000.0);
            fs::write(path, serde_json::to_vec(&metadata).unwrap()).unwrap();
        }

        let now_sec = 200_000.0;
        let old_proj = solstone_core_import::projection::project_import_result_with_clock(
            root.path(),
            "20260108_000000",
            now_sec,
        );
        let recent_proj = solstone_core_import::projection::project_import_result_with_clock(
            root.path(),
            "20260109_000000",
            now_sec,
        );
        assert_eq!(old_proj.imported_at, 100_000.0);
        assert_eq!(recent_proj.imported_at, 199_000.0);
        assert_eq!(
            old_proj.status,
            solstone_core_import::projection::ProjectionStatus::Failed
        );
        assert_eq!(old_proj.error_stage, Some("timeout".to_string()));
        assert_eq!(
            recent_proj.status,
            solstone_core_import::projection::ProjectionStatus::Running
        );
    }

    #[tokio::test]
    async fn http_list_times_out_legacy_task_rows_from_backdated_upload() {
        let root = phase_root("empty");
        let timestamp = "20260108_120000";
        seed_import(
            root.path(),
            timestamp,
            "waiting.md",
            "text/plain",
            "timeout",
            None,
            b"# waiting\n",
        );
        let path = root
            .path()
            .join("imports")
            .join(timestamp)
            .join("import.json");
        let mut metadata: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        let now_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;
        metadata["task_id"] = json!("task");
        metadata["upload_timestamp"] = json!(now_ms.saturating_sub(4_000_000));
        fs::write(path, serde_json::to_vec(&metadata).unwrap()).unwrap();

        let (status, body) = json_request(root.path(), "GET", "/app/import/api/list").await;
        assert_eq!(status, StatusCode::OK);
        let row = body["imports"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["timestamp"] == timestamp)
            .expect("timed-out row");
        assert_eq!(row["status"], "failed");
        assert_eq!(row["error"], "Import never completed");
        assert_eq!(row["error_stage"], "timeout");
    }

    #[tokio::test]
    async fn an_older_finished_import_goes_out_with_no_status() {
        let root = phase_root("empty");
        let stamp = "20260112_000000";
        let dir = root.path().join("imports").join(stamp);
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("import.json"),
            serde_json::to_vec(
                &json!({"original_filename": "notes.txt", "task_id": "1768176000000"}),
            )
            .unwrap(),
        )
        .unwrap();
        fs::write(
            dir.join("imported.json"),
            serde_json::to_vec(&json!({
                "processing_completed": "2026-01-12T00:01:10",
                "source_type": "generic",
                "source_display": "notes.txt",
                "entries_written": 3,
                "target_day": "20260112",
            }))
            .unwrap(),
        )
        .unwrap();

        let (status, list) = json_request(root.path(), "GET", "/app/import/api/list").await;
        assert_eq!(status, StatusCode::OK);
        let row = list["imports"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["timestamp"] == stamp)
            .expect("row present");
        assert!(row.as_object().unwrap().contains_key("status"), "{row}");
        assert_eq!(row["status"], Value::Null, "{row}");
        assert_eq!(row["error"], Value::Null, "{row}");
        assert_eq!(row["entries_written"], 3, "{row}");
        assert_eq!(row["deletable"], true, "{row}");
        assert_eq!(row.get("needs_review"), None, "{row}");

        let (status, detail) =
            json_request(root.path(), "GET", &format!("/app/import/api/{stamp}")).await;
        assert_eq!(status, StatusCode::OK);
        assert!(detail.as_object().unwrap().contains_key("status"));
        assert_eq!(detail["status"], Value::Null, "{detail}");
        assert_eq!(detail["error"], Value::Null, "{detail}");
        assert_eq!(detail["finished_at"], "2026-01-12T00:01:10", "{detail}");
        assert_eq!(detail["deletable"], true, "{detail}");
    }

    #[tokio::test]
    async fn corrupted_imported_json_returns_http_200_unavailable() {
        let root = phase_root("empty");
        let stamp = "20260111_000000";
        let dir = root.path().join("imports").join(stamp);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("import.json"), "{}").unwrap();
        fs::write(dir.join("imported.json"), "{ invalid json").unwrap();

        let (status, list) = json_request(root.path(), "GET", "/app/import/api/list").await;
        assert_eq!(status, StatusCode::OK);
        let item = list["imports"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["timestamp"] == stamp)
            .expect("row present");
        assert_eq!(item["status"], "unavailable");

        let (status, detail) =
            json_request(root.path(), "GET", &format!("/app/import/api/{stamp}")).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(detail["status"], "unavailable");
    }

    #[test]
    fn legacy_import_metadata_keeps_facet_available_to_loaders() {
        let root = phase_root("empty");
        let timestamp = "20260110_000000";
        seed_import(
            root.path(),
            timestamp,
            "legacy.txt",
            "text/plain",
            "legacy",
            None,
            b"legacy\n",
        );
        let path = root
            .path()
            .join("imports")
            .join(timestamp)
            .join("import.json");
        let mut metadata: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        metadata["facet"] = json!("work");
        fs::write(path, serde_json::to_vec(&metadata).unwrap()).unwrap();

        let info = crate::imports::load_import_info(root.path(), timestamp).unwrap();
        assert_eq!(info.values["facet"], json!("work"));
        // The durable metadata reader agrees.
        let meta = solstone_core_import::read_import_metadata(root.path(), timestamp).unwrap();
        assert_eq!(meta.get("facet").and_then(Value::as_str), Some("work"));
    }

    #[tokio::test]
    async fn ac18_corrupt_metadata_has_reference_key_arithmetic() {
        let root = phase_root("empty");
        for (timestamp, imported) in [
            ("20260105_000000", Some(json!({"processed":true}))),
            ("20260106_000000", None),
            (
                "20260107_000000",
                Some(
                    json!({"processed":true,"all_created_files":["120000_a.jsonl","130000_b.jsonl"]}),
                ),
            ),
        ] {
            let directory = root.path().join("imports").join(timestamp);
            fs::create_dir_all(&directory).unwrap();
            fs::write(directory.join("import.json"), "{").unwrap();
            if let Some(imported) = imported {
                fs::write(directory.join("imported.json"), imported.to_string()).unwrap();
            }
        }
        let (_, body) = json_request(root.path(), "GET", "/app/import/api/list").await;
        let rows = body["imports"].as_array().unwrap();
        assert!(rows.iter().any(
            |row| row["timestamp"] == "20260105_000000" && row.as_object().unwrap().len() == 15
        ));
        assert!(rows.iter().any(
            |row| row["timestamp"] == "20260106_000000" && row.as_object().unwrap().len() == 8
        ));
        assert!(rows.iter().any(
            |row| row["timestamp"] == "20260107_000000" && row.as_object().unwrap().len() == 16
        ));
    }

    #[test]
    fn ac19_four_phase_seeds_match_the_corpus_generator_layout() {
        // These expectations are the generator's _build_journal and
        // _seed_journal_sources contract (scripts/convey_import_corpus.py:377-508),
        // deliberately independent of test_support's writers.
        let source_record = json!({"prefix":"corpusSo","name":"corpus_peer","created_at":1767225600000_i64,"enabled":true,"revoked":false,"revoked_at":null,"stats":{"segments_received":0,"entities_received":0,"facets_received":0,"imports_received":0,"config_received":0}});
        for phase in ["unestablished", "corrupt", "empty", "populated"] {
            let root = phase_root(phase);
            let source = root
                .path()
                .join("apps/import/journal_sources/corpus_peer.json");
            match phase {
                "unestablished" | "empty" | "populated" => {
                    assert_eq!(
                        serde_json::from_slice::<Value>(&fs::read(&source).unwrap()).unwrap(),
                        source_record,
                        "{phase} source registry"
                    );
                    assert_eq!(
                        fs::read_to_string(root.path().join("imports/corpusSo/source.json"))
                            .unwrap(),
                        "{}"
                    );
                    for area in ["segments", "entities", "facets", "imports", "config"] {
                        assert!(
                            root.path().join("imports/corpusSo").join(area).is_dir(),
                            "{phase} {area}"
                        );
                    }
                }
                "corrupt" => {
                    assert!(!source.exists(), "generator does not seed corrupt sources");
                    assert!(!root.path().join("imports/corpusSo").exists());
                }
                _ => unreachable!(),
            }
            match phase {
                "unestablished" => assert!(!root.path().join("config/journal.json").exists()),
                "corrupt" => assert_eq!(
                    fs::read_to_string(root.path().join("config/journal.json")).unwrap(),
                    "{\"setup\": {\"completed_at\": 17672256"
                ),
                "empty" => assert_eq!(
                    fs::read_to_string(root.path().join("config/journal.json")).unwrap(),
                    "{\n  \"setup\": {\n    \"completed_at\": 1767225600\n  }\n}\n"
                ),
                "populated" => {
                    assert_eq!(
                        fs::read_to_string(root.path().join("config/journal.json")).unwrap(),
                        "{\n  \"setup\": {\n    \"completed_at\": 1767225600\n  }\n}\n"
                    );
                    for (timestamp, filename, mime_type, client_item_id, payload, imported) in [
                        (
                            OK,
                            "notes.txt",
                            "text/plain",
                            "corpus-item-1",
                            b"corpus import payload\n".as_slice(),
                            Some(json!({"processed":true,"files_written":1,"days":["20260801"]})),
                        ),
                        (
                            FAILED,
                            "broken.ics",
                            "text/calendar",
                            "corpus-item-2",
                            b"not really an ics\n".as_slice(),
                            Some(
                                json!({"processed":false,"error":"calendar payload could not be parsed","error_stage":"detect"}),
                            ),
                        ),
                        (
                            PENDING,
                            "waiting.md",
                            "text/plain",
                            "corpus-item-3",
                            b"# waiting\n".as_slice(),
                            None,
                        ),
                        (
                            CONTENT,
                            "conversations.json",
                            "application/json",
                            "corpus-item-4",
                            b"[]\n".as_slice(),
                            Some(
                                json!({"processed":true,"files_written":3,"source_type":"chatgpt","days":["20260801","20260802","20260901"]}),
                            ),
                        ),
                    ] {
                        let directory = root.path().join("imports").join(timestamp);
                        let metadata: Value = serde_json::from_slice(
                            &fs::read(directory.join("import.json")).unwrap(),
                        )
                        .unwrap();
                        assert_eq!(
                            metadata,
                            json!({"original_filename":filename,"file_size":42,"mime_type":mime_type,"facet":null,"setting":null,"user_timestamp":null,"imported_via":"web_dashboard","link_id":null,"observer_handle":null,"source":"corpus","source_hash":"sha256:0000000000000000000000000000000000000000000000000000000000000000","client_item_id":client_item_id}),
                            "{timestamp} import metadata"
                        );
                        assert_eq!(
                            fs::read(directory.join(filename)).unwrap(),
                            payload,
                            "{timestamp} payload"
                        );
                        let imported_path = directory.join("imported.json");
                        match imported {
                            Some(expected) => assert_eq!(
                                serde_json::from_slice::<Value>(&fs::read(imported_path).unwrap())
                                    .unwrap(),
                                expected,
                                "{timestamp} imported result"
                            ),
                            None => assert!(
                                !imported_path.exists(),
                                "{timestamp} has no imported result"
                            ),
                        }
                    }
                    let manifest: Vec<Value> = fs::read_to_string(
                        root.path()
                            .join("imports")
                            .join(CONTENT)
                            .join("content_manifest.jsonl"),
                    )
                    .unwrap()
                    .lines()
                    .map(|line| serde_json::from_str(line).unwrap())
                    .collect();
                    assert_eq!(
                        manifest,
                        vec![
                            json!({"id":"corpus-entry-1","date":"20260801","title":"first conversation","preview":"a short preview of the first entry","body":"the full body of the first entry"}),
                            json!({"id":"corpus-entry-2","date":"20260802","title":"second conversation","preview":"a short preview of the second entry","body":"the full body of the second entry"}),
                            json!({"id":"corpus-entry-3","date":"20260901","title":"a September conversation","preview":"a short preview of the third entry","body":"the full body of the third entry"}),
                        ]
                    );
                }
                _ => unreachable!(),
            }
        }
    }

    const TINY_PNG_FIXTURE: &[u8] = &[
        0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44,
        0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1F,
        0x15, 0xC4, 0x89, 0x00, 0x00, 0x00, 0x0A, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9C, 0x63, 0x00,
        0x01, 0x00, 0x00, 0x05, 0x00, 0x01, 0x0D, 0x0A, 0x2D, 0xB4, 0x00, 0x00, 0x00, 0x00, 0x49,
        0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
    ];

    struct FakeWebPdfWorker {
        payload: solstone_core_import_sources::document::PdfPayload,
    }

    impl solstone_core_import_sources::document::PdfWorker for FakeWebPdfWorker {
        fn execute(
            &self,
            _request: &solstone_core_import_sources::document::PdfWorkerRequest,
        ) -> Result<
            solstone_core_import_sources::document::PdfPayload,
            solstone_core_import_sources::document::WorkerFailure,
        > {
            Ok(self.payload.clone())
        }
    }

    fn collect_tree_bytes(dir: &Path) -> std::collections::BTreeMap<std::path::PathBuf, Vec<u8>> {
        let mut map = std::collections::BTreeMap::new();
        fn walk(
            root: &Path,
            current: &Path,
            map: &mut std::collections::BTreeMap<std::path::PathBuf, Vec<u8>>,
        ) {
            if let Ok(entries) = fs::read_dir(current) {
                for entry in entries.filter_map(Result::ok) {
                    let path = entry.path();
                    if path.is_file() {
                        if let Ok(bytes) = fs::read(&path)
                            && let Ok(rel) = path.strip_prefix(root)
                        {
                            map.insert(rel.to_path_buf(), bytes);
                        }
                    } else if path.is_dir() {
                        walk(root, &path, map);
                    }
                }
            }
        }
        walk(dir, dir, &mut map);
        map
    }

    #[tokio::test]
    async fn test_native_producer_roundtrip_immutability_helper() {
        let temp = phase_root("empty");
        let root = temp.path();
        let img_path = root.join("test.png");
        fs::write(&img_path, TINY_PNG_FIXTURE).unwrap();

        let id = "20260408_120000";
        let req = solstone_core_import_sources::producer::NativeProducerRequest {
            journal_root: root,
            source_path: &img_path,
            import_id: id,
            source: solstone_core_import::RegistrySource::Image,
            revision: None,
            password: None,
            owner_timestamp: None,
            fallback_timestamp: Some(id),
            force: false,
            expected_generation: None,
            heartbeat_interval: None,
        };
        solstone_core_import_sources::producer::run_native_producer(
            req,
            &solstone_core_import_sources::producer::NullWireClient,
            &solstone_core_import_sources::producer::NullPdfWorker,
            &solstone_core_import_sources::NullDocumentModelClient,
            &solstone_core_import::NativePublicationOperations,
        )
        .expect("import succeeds");

        let before = collect_tree_bytes(root);

        let (status1, detail) = json_request(root, "GET", &format!("/app/import/api/{id}")).await;
        assert_eq!(status1, StatusCode::OK);
        assert_eq!(detail["status"], "success");

        let (status2, content) =
            json_request(root, "GET", &format!("/app/import/api/{id}/content")).await;
        assert_eq!(status2, StatusCode::OK);
        assert!(!content["items"].as_array().unwrap().is_empty());

        let after = collect_tree_bytes(root);
        assert_eq!(before, after, "GET requests must not mutate disk state");
    }

    #[tokio::test]
    async fn native_rows_carry_projection_facts_and_legacy_rows_keep_their_shape() {
        let temp = phase_root("empty");
        let root = temp.path();
        let img_path = root.join("photo.png");
        fs::write(&img_path, TINY_PNG_FIXTURE).unwrap();
        let native = "20260408_130002";
        solstone_core_import_sources::producer::run_native_producer(
            solstone_core_import_sources::producer::NativeProducerRequest {
                journal_root: root,
                source_path: &img_path,
                import_id: native,
                source: solstone_core_import::RegistrySource::Image,
                revision: None,
                password: None,
                owner_timestamp: None,
                fallback_timestamp: Some(native),
                force: false,
                expected_generation: None,
                heartbeat_interval: None,
            },
            &solstone_core_import_sources::producer::NullWireClient,
            &solstone_core_import_sources::producer::NullPdfWorker,
            &solstone_core_import_sources::NullDocumentModelClient,
            &solstone_core_import::NativePublicationOperations,
        )
        .expect("native import succeeds");
        // A legacy importer's row: flat fields only, no attempt, no typed publication.
        let legacy = "20260408_130003";
        let legacy_dir = root.join("imports").join(legacy);
        fs::create_dir_all(&legacy_dir).unwrap();
        fs::write(
            legacy_dir.join("import.json"),
            r#"{"original_filename":"c.json"}"#,
        )
        .unwrap();
        fs::write(
            legacy_dir.join("imported.json"),
            r#"{"processed":true,"entries_written":3,"total_files_created":2,"source_type":"chatgpt"}"#,
        )
        .unwrap();

        let (status, list) = json_request(root, "GET", "/app/import/api/list").await;
        assert_eq!(status, StatusCode::OK);
        let rows = list["imports"].as_array().unwrap();
        let row = |id: &str| rows.iter().find(|row| row["timestamp"] == id).unwrap();

        // The native row shows what the import really did, with its attempt identity and its
        // gaps (the null wire client cannot describe the image, so the row says so): this is
        // what was missing when history read "1 import, 0 entries" and a stuck row before.
        let native_row = row(native);
        assert_eq!(native_row["status"], "success");
        assert_eq!(native_row["entries_written"], 1);
        assert_eq!(native_row["source_type"], "image");
        assert!(native_row["target_day"].is_string(), "{native_row}");
        assert_eq!(
            native_row["source_display"], "image",
            "list and detail name it alike"
        );
        assert_eq!(native_row["has_gaps"], true);
        // Only the fact that a description is missing goes out, never the provider's error text.
        assert_eq!(
            native_row["unavailable_description"],
            "description unavailable"
        );
        assert!(native_row["generation"].is_number(), "{native_row}");
        // The legacy row is exactly its recorded shape: no projection-only keys appear.
        let legacy_row = row(legacy);
        assert_eq!(legacy_row["source_type"], "chatgpt");
        assert_eq!(legacy_row["entries_written"], 3);
        for key in ["generation", "has_gaps", "attempt_id", "unavailable_pages"] {
            assert!(
                legacy_row.get(key).is_none(),
                "legacy row grew {key}: {legacy_row}"
            );
        }
        assert_eq!(list["total_entries_written"], 4);

        let (status, detail) =
            json_request(root, "GET", &format!("/app/import/api/{native}")).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(detail["entries_written"], 1);
        assert_eq!(detail["source_display"], "image");
        assert!(detail["target_day"].is_string(), "{detail}");
        assert_eq!(detail["has_gaps"], true);
        assert!(detail["generation"].is_number(), "{detail}");
        let (_, legacy_detail) =
            json_request(root, "GET", &format!("/app/import/api/{legacy}")).await;
        assert!(legacy_detail.get("generation").is_none(), "{legacy_detail}");
    }

    #[tokio::test]
    async fn test_native_image_get_recovers_source_count_date_content() {
        let temp = phase_root("empty");
        let root = temp.path();
        let img_path = root.join("photo.png");
        fs::write(&img_path, TINY_PNG_FIXTURE).unwrap();

        let id = "20260408_130000";
        let req = solstone_core_import_sources::producer::NativeProducerRequest {
            journal_root: root,
            source_path: &img_path,
            import_id: id,
            source: solstone_core_import::RegistrySource::Image,
            revision: None,
            password: None,
            owner_timestamp: None,
            fallback_timestamp: Some(id),
            force: false,
            expected_generation: None,
            heartbeat_interval: None,
        };
        solstone_core_import_sources::producer::run_native_producer(
            req,
            &solstone_core_import_sources::producer::NullWireClient,
            &solstone_core_import_sources::producer::NullPdfWorker,
            &solstone_core_import_sources::NullDocumentModelClient,
            &solstone_core_import::NativePublicationOperations,
        )
        .expect("import succeeds");

        let (status, body) = json_request(root, "GET", &format!("/app/import/api/{id}")).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["status"], "success");
        assert_eq!(body["imported_json"]["status"], "success");
        assert_eq!(
            body["imported_json"]["schema"],
            solstone_core_import::publish::PUBLICATION_SCHEMA
        );

        let (c_status, c_body) =
            json_request(root, "GET", &format!("/app/import/api/{id}/content")).await;
        assert_eq!(c_status, StatusCode::OK);
        assert_eq!(c_body["source_type"], "image");
        assert_eq!(c_body["total"], 1);
        assert_eq!(
            c_body["months"]
                .as_object()
                .unwrap()
                .values()
                .map(|v| v.as_u64().unwrap())
                .sum::<u64>(),
            1
        );
        let items = c_body["items"].as_array().unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0]["stream"], "import.image");

        let item_id = items[0]["id"].as_str().unwrap();
        let (item_status, item_body) = json_request(
            root,
            "GET",
            &format!("/app/import/api/{id}/content/{item_id}"),
        )
        .await;
        assert_eq!(item_status, StatusCode::OK);
        assert!(!item_body["content"].as_array().unwrap().is_empty());

        // Historical fixture with imported.json but no attempt timing
        let hist_id = "20260101_100000";
        let hist_dir = root.join("imports").join(hist_id);
        fs::create_dir_all(&hist_dir).unwrap();
        fs::write(
            hist_dir.join("imported.json"),
            json!({
                "schema": "solstone.import.publication.v1",
                "status": "success",
                "importer": "image",
                "segments": []
            })
            .to_string(),
        )
        .unwrap();
        fs::write(
            hist_dir.join("import.json"),
            json!({
                "original_filename": "hist.png",
                "file_size": 100,
                "mime_type": "image/png",
                "source": "image"
            })
            .to_string(),
        )
        .unwrap();

        let (_, hist_body) = json_request(root, "GET", &format!("/app/import/api/{hist_id}")).await;
        assert_eq!(hist_body["attempt"]["duration_ms"], Value::Null);
    }

    #[tokio::test]
    async fn native_audio_content_lists_each_segment_with_its_own_day_and_key() {
        let temp = phase_root("empty");
        let root = temp.path();

        let id = "20260910_090000";
        let dir = root.join("imports").join(id);
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("import.json"),
            json!({
                "original_filename": "voice-memo.m4a",
                "file_size": 12345,
                "mime_type": "audio/m4a",
                "source": "audio"
            })
            .to_string(),
        )
        .unwrap();
        fs::write(
            dir.join("imported.json"),
            json!({
                "schema": "solstone.import.publication.v1",
                "status": "success",
                "segments": [
                    {"day": "20260910", "segment": "090000_300", "stream": "import.audio"},
                    {"day": "20260910", "segment": "090500_300", "stream": "import.audio"},
                    {"day": "20260910", "segment": "091000_300", "stream": "import.audio"}
                ],
                "indexing": [],
                "day_markers": []
            })
            .to_string(),
        )
        .unwrap();

        let (status, body) =
            json_request(root, "GET", &format!("/app/import/api/{id}/content")).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["source_type"], "audio");
        assert_eq!(body["total"], 3);
        let items = body["items"].as_array().unwrap();
        assert_eq!(items.len(), 3);
        let expected_keys = ["090000_300", "090500_300", "091000_300"];
        for (item, expected_key) in items.iter().zip(expected_keys) {
            assert_eq!(item["type"], "audio");
            assert_eq!(item["stream"], "import.audio");
            assert_eq!(item["date"], "20260910");
            let segments = item["segments"].as_array().unwrap();
            assert_eq!(segments.len(), 1);
            assert_eq!(
                segments[0]["key"], expected_key,
                "each item must carry its own segment's key, not segments[0] repeated"
            );
            assert_eq!(segments[0]["day"], "20260910");
        }

        // A zero-surviving-segments audio import still 404s through the same route.
        let empty_id = "20260910_091500";
        let empty_dir = root.join("imports").join(empty_id);
        fs::create_dir_all(&empty_dir).unwrap();
        fs::write(
            empty_dir.join("import.json"),
            json!({
                "original_filename": "aborted.m4a",
                "file_size": 0,
                "mime_type": "audio/m4a",
                "source": "audio"
            })
            .to_string(),
        )
        .unwrap();
        fs::write(
            empty_dir.join("imported.json"),
            json!({
                "schema": "solstone.import.publication.v1",
                "status": "success",
                "segments": [],
                "indexing": [],
                "day_markers": []
            })
            .to_string(),
        )
        .unwrap();
        let (empty_status, empty_body) =
            json_request(root, "GET", &format!("/app/import/api/{empty_id}/content")).await;
        assert_eq!(empty_status, StatusCode::NOT_FOUND);
        assert_eq!(empty_body["reason_code"], "import_content_unavailable");
    }

    #[tokio::test]
    async fn test_native_pdf_get_no_manifest_json() {
        let temp = phase_root("empty");
        let root = temp.path();
        let pdf_path = root.join("doc.pdf");
        fs::write(&pdf_path, b"%PDF-1.4 fake").unwrap();

        let id = "20260408_140000";
        let text = "Here is valid extracted text for the test document exceeding fifty characters.";
        let payload = solstone_core_import_sources::document::PdfPayload {
            schema: "sol-pdf/1".to_owned(),
            page_count: 1,
            pages: vec![solstone_core_import_sources::document::PdfPage {
                index: 0,
                chars: text.len(),
                text: Some(text.to_owned()),
                ..Default::default()
            }],
            ..Default::default()
        };
        let worker = FakeWebPdfWorker { payload };
        let req = solstone_core_import_sources::producer::NativeProducerRequest {
            journal_root: root,
            source_path: &pdf_path,
            import_id: id,
            source: solstone_core_import::RegistrySource::Document,
            revision: None,
            password: None,
            owner_timestamp: None,
            fallback_timestamp: None,
            force: false,
            expected_generation: None,
            heartbeat_interval: None,
        };
        solstone_core_import_sources::producer::run_native_producer(
            req,
            &solstone_core_import_sources::producer::NullWireClient,
            &worker,
            &solstone_core_import_sources::NullDocumentModelClient,
            &solstone_core_import::NativePublicationOperations,
        )
        .expect("pdf import succeeds");

        assert!(!root.join("imports").join(id).join("manifest.json").exists());

        let (status, body) = json_request(root, "GET", &format!("/app/import/api/{id}")).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["status"], "success");
        assert_eq!(body["imported_json"]["status"], "success");
        assert_eq!(
            body["imported_json"]["schema"],
            solstone_core_import::publish::PUBLICATION_SCHEMA
        );

        let (c_status, c_body) =
            json_request(root, "GET", &format!("/app/import/api/{id}/content")).await;
        assert_eq!(c_status, StatusCode::OK);
        assert_eq!(c_body["source_type"], "document");
        assert_eq!(c_body["total"], 1);
        let items = c_body["items"].as_array().unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0]["stream"], "import.document");
    }

    #[tokio::test]
    async fn test_publication_failure_get_is_not_success() {
        let temp = phase_root("empty");
        let root = temp.path();
        let id = "20260408_150000";
        let import_dir = root.join("imports").join(id);
        fs::create_dir_all(&import_dir).unwrap();
        fs::write(
            import_dir.join("import.json"),
            json!({
                "original_filename": "failed.png",
                "file_size": 100,
                "mime_type": "image/png",
                "source": "image",
                "attempt": {
                    "attempt_id": id,
                    "generation": 1,
                    "state": "unconfirmed",
                    "started_at_ms": 1000,
                    "finished_at_ms": 2000,
                    "failure_reason": "publication failed"
                }
            })
            .to_string(),
        )
        .unwrap();

        let (status, body) = json_request(root, "GET", &format!("/app/import/api/{id}")).await;
        assert_eq!(status, StatusCode::OK);
        assert_ne!(body["status"], "success");
        assert_eq!(body["status"], "unconfirmed");
    }

    #[tokio::test]
    async fn test_malformed_imported_json_is_not_ordinary_empty() {
        let temp = phase_root("empty");
        let root = temp.path();
        let id = "20260408_160000";
        let import_dir = root.join("imports").join(id);
        fs::create_dir_all(&import_dir).unwrap();
        fs::write(
            import_dir.join("import.json"),
            json!({
                "original_filename": "corrupt.png",
                "file_size": 100,
                "mime_type": "image/png",
                "source": "image"
            })
            .to_string(),
        )
        .unwrap();
        fs::write(import_dir.join("imported.json"), b"{ invalid json").unwrap();

        let (status, body) =
            json_request(root, "GET", &format!("/app/import/api/{id}/content")).await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(body["reason_code"], "import_metadata_failed");
    }

    #[tokio::test]
    async fn test_browse_source_day_differs_from_import_id_and_missing_retained_file() {
        let temp = phase_root("empty");
        let root = temp.path();
        let id = "20260408_170000";
        let source_day = "20260401";
        let segment_name = "120000_0";

        let chronicle_dir = root
            .join("chronicle")
            .join(source_day)
            .join("import.image")
            .join(segment_name);
        fs::create_dir_all(&chronicle_dir).unwrap();
        fs::write(
            chronicle_dir.join("image_transcript.md"),
            "# Sample Image Transcript",
        )
        .unwrap();

        let import_dir = root.join("imports").join(id);
        fs::create_dir_all(&import_dir).unwrap();
        fs::write(
            import_dir.join("import.json"),
            json!({
                "original_filename": "photo.png",
                "file_size": 100,
                "mime_type": "image/png",
                "source": "image"
            })
            .to_string(),
        )
        .unwrap();
        fs::write(
            import_dir.join("imported.json"),
            json!({
                "schema": "solstone.import.publication.v1",
                "status": "success",
                "importer": "image",
                "segments": [
                    {
                        "day": source_day,
                        "segment": segment_name,
                        "stream": "import.image",
                        "outcome": "published"
                    }
                ]
            })
            .to_string(),
        )
        .unwrap();

        // 1. Content list returns item referencing source_day
        let (status, body) =
            json_request(root, "GET", &format!("/app/import/api/{id}/content")).await;
        assert_eq!(status, StatusCode::OK);
        let items = body["items"].as_array().unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0]["segments"][0]["day"], source_day);

        // 2. Content detail fetches from source_day
        let item_id = items[0]["id"].as_str().unwrap();
        let (item_status, item_body) = json_request(
            root,
            "GET",
            &format!("/app/import/api/{id}/content/{item_id}"),
        )
        .await;
        assert_eq!(item_status, StatusCode::OK);
        assert_eq!(
            item_body["content"][0]["content"],
            "# Sample Image Transcript"
        );

        // 3. Deleting retained chronicle segment causes import_content_failed, not empty success
        fs::remove_dir_all(&chronicle_dir).unwrap();
        let (missing_status, missing_body) = json_request(
            root,
            "GET",
            &format!("/app/import/api/{id}/content/{item_id}"),
        )
        .await;
        assert_eq!(missing_status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(missing_body["reason_code"], "import_content_failed");
    }

    #[tokio::test]
    async fn detail_sends_the_finish_time_and_journal_archive_results() {
        let temp = phase_root("empty");
        let root = temp.path();
        let id = "20260408_170000";
        let import_dir = root.join("imports").join(id);
        fs::create_dir_all(&import_dir).unwrap();
        let decisions = import_dir.join("decisions.jsonl");
        fs::write(&decisions, "").unwrap();
        fs::write(
            import_dir.join("import.json"),
            json!({
                "original_filename": "journal.zip",
                "source_hint": "journal_archive",
                "entries_written": 3,
                "merge_summary": {"segments_copied": 3, "segments_skipped": 0},
                "principal_collision": {
                    "target_entity_id": "owner",
                    "source_entity_id": "other",
                    "target_name": "Owner",
                    "source_name": "Other"
                },
                "merge_log_path": decisions.to_string_lossy(),
                "merge_staging_path": import_dir.join("staging").to_string_lossy(),
                "attempt": {
                    "attempt_id": id,
                    "generation": 1,
                    "state": "completed",
                    "started_at_ms": 1_000,
                    "finished_at_ms": 61_000,
                    "duration_ms": 60_000
                }
            })
            .to_string(),
        )
        .unwrap();

        let (status, detail) = json_request(root, "GET", &format!("/app/import/api/{id}")).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(detail["status"], "success");
        assert!(detail["finished_at"].is_string(), "{detail}");
        assert!(detail["duration_ms"].is_u64());
        assert_eq!(detail["principal_collision"]["target_name"], "Owner");
        assert_eq!(detail["principal_collision"]["source_name"], "Other");
        assert_eq!(detail["merge_summary"]["segments_copied"], 3);
        assert!(detail["merge_artifact_paths"]["decisions"].is_string());
        assert_eq!(detail["entries_written"], 3);
    }

    #[tokio::test]
    async fn detail_sends_the_finish_receipt_when_plan_digest_present() {
        let temp = phase_root("empty");
        let root = temp.path();
        let id1 = "20260408_170000";
        let import_dir1 = root.join("imports").join(id1);
        fs::create_dir_all(&import_dir1).unwrap();
        let receipt = "3 entries added. <kept>";
        fs::write(import_dir1.join("finish.txt"), receipt).unwrap();
        fs::write(
            import_dir1.join("import.json"),
            json!({
                "source": "daylio",
                "preview": {
                    "size": {
                        "plan_digest": "abcdef123456"
                    }
                },
                "attempt": {
                    "attempt_id": id1,
                    "generation": 1,
                    "state": "completed",
                    "started_at_ms": 1_000,
                    "finished_at_ms": 2_000,
                    "duration_ms": 1_000
                }
            })
            .to_string(),
        )
        .unwrap();

        let (status1, detail1) = json_request(root, "GET", &format!("/app/import/api/{id1}")).await;
        assert_eq!(status1, StatusCode::OK);
        assert_eq!(detail1["finish"], receipt);

        // A second import with finish.txt but no plan_digest does not gain a finish field
        let id2 = "20260408_180000";
        let import_dir2 = root.join("imports").join(id2);
        fs::create_dir_all(&import_dir2).unwrap();
        fs::write(import_dir2.join("finish.txt"), "some other finish text").unwrap();
        fs::write(
            import_dir2.join("import.json"),
            json!({
                "source": "other",
                "attempt": {
                    "attempt_id": id2,
                    "generation": 1,
                    "state": "completed",
                    "started_at_ms": 1_000,
                    "finished_at_ms": 2_000,
                    "duration_ms": 1_000
                }
            })
            .to_string(),
        )
        .unwrap();

        let (status2, detail2) = json_request(root, "GET", &format!("/app/import/api/{id2}")).await;
        assert_eq!(status2, StatusCode::OK);
        assert!(detail2.get("finish").is_none());
    }

    #[tokio::test]
    async fn test_item_42_payload_hygiene_list_and_detail() {
        let temp = phase_root("empty");
        let root = temp.path();
        let id = "20260408_170000";
        let import_dir = root.join("imports").join(id);
        fs::create_dir_all(&import_dir).unwrap();
        fs::write(
            import_dir.join("import.json"),
            json!({
                "original_filename": "hygiene.png",
                "file_size": 100,
                "mime_type": "image/png",
                "source": "image",
                "attempt": {
                    "attempt_id": id,
                    "generation": 1,
                    "state": "completed",
                    "started_at_ms": 1000,
                    "finished_at_ms": 2000
                }
            })
            .to_string(),
        )
        .unwrap();
        fs::write(
            import_dir.join("imported.json"),
            json!({
                "schema": "solstone.import.publication.v1",
                "status": "success",
                "importer": "image",
                "segments": []
            })
            .to_string(),
        )
        .unwrap();

        // 1. List rows have no raw_metadata or raw_publication
        let (status, list) = json_request(root, "GET", "/app/import/api/list").await;
        assert_eq!(status, StatusCode::OK);
        let row = list["imports"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["timestamp"] == id)
            .expect("row found");
        let row_obj = row.as_object().unwrap();
        assert!(
            !row_obj.contains_key("raw_metadata"),
            "list row must not have raw_metadata"
        );
        assert!(
            !row_obj.contains_key("raw_publication"),
            "list row must not have raw_publication"
        );

        // 2. Detail does not insert attempt twice and has no duplicate raw_* vs import_json/imported_json
        let (status, detail) = json_request(root, "GET", &format!("/app/import/api/{id}")).await;
        assert_eq!(status, StatusCode::OK);
        let detail_obj = detail.as_object().unwrap();
        assert!(
            !detail_obj.contains_key("raw_metadata"),
            "detail must not have raw_metadata"
        );
        assert!(
            !detail_obj.contains_key("raw_publication"),
            "detail must not have raw_publication"
        );
        assert!(
            detail_obj.contains_key("import_json"),
            "detail must contain import_json"
        );
        assert!(
            detail_obj.contains_key("imported_json"),
            "detail must contain imported_json"
        );
    }

    #[tokio::test]
    async fn detail_shows_the_start_of_a_long_record_and_how_much_there_was() {
        let temp = phase_root("empty");
        let id = "20260809_091500";
        let directory = temp.path().join("imports").join(id);
        fs::create_dir_all(&directory).unwrap();
        fs::write(directory.join("import.json"), "{}").unwrap();
        let rows: Vec<Value> = (0..101).map(|row| json!({ "row": row })).collect();
        let record = json!({"segments": rows, "all_created_files": rows, "indexing": {"queued": rows, "declined": [1]}});
        fs::write(directory.join("imported.json"), record.to_string()).unwrap();
        let (status, detail) =
            json_request(temp.path(), "GET", &format!("/app/import/api/{id}")).await;
        assert_eq!(status, StatusCode::OK);
        let shown = &detail["imported_json"];
        for list in [shown, &shown["indexing"]] {
            let key = if list["segments"].is_array() {
                "segments"
            } else {
                "queued"
            };
            assert_eq!(list[key].as_array().unwrap().len(), 100);
            assert_eq!(list[format!("{key}_total")], 101);
        }
        assert_eq!(shown["all_created_files"].as_array().unwrap().len(), 101);
        assert_eq!(shown["indexing"]["declined"], json!([1]));
        assert!(shown["indexing"].get("declined_total").is_none());
    }

    #[tokio::test]
    async fn detail_shows_staged_entities_from_archive_merge_result() {
        use solstone_core_import_sources::archive::{ArchiveMergeOptions, merge_journal_archive};

        let temp = phase_root("empty");
        let root = temp.path();
        let timestamp = "20260809_090000";

        fs::create_dir_all(root.join("entities/ambig-one")).unwrap();
        fs::write(
            root.join("entities/ambig-one/entity.json"),
            br#"{"id":"ambig-one","name":"Qxjvplmzt","type":"Person"}"#,
        )
        .unwrap();
        fs::create_dir_all(root.join("entities/ambig-two")).unwrap();
        fs::write(
            root.join("entities/ambig-two/entity.json"),
            br#"{"id":"ambig-two","name":"Qxjvplmzt","type":"Person"}"#,
        )
        .unwrap();
        fs::create_dir_all(root.join("entities/id-collision")).unwrap();
        fs::write(
            root.join("entities/id-collision/entity.json"),
            br#"{"id":"id-collision","name":"Nrmqexist","type":"Person"}"#,
        )
        .unwrap();
        fs::create_dir_all(root.join("entities/merge-target")).unwrap();
        fs::write(
            root.join("entities/merge-target/entity.json"),
            br#"{"id":"merge-target","name":"Zzyzxmerge","type":"Person"}"#,
        )
        .unwrap();
        fs::write(
            root.join("entities/retired.json"),
            br#"{"ids":{"held-aside":{"state":"deleted","dir":"held-aside"}}}"#,
        )
        .unwrap();

        let archive_entries: &[(&str, &[u8])] = &[
            (
                "entities/ambig-source/entity.json",
                br#"{"id":"ambig-source","name":"Qxjvplmzt","type":"Person"}"#,
            ),
            (
                "entities/held-aside/entity.json",
                br#"{"id":"held-aside","name":"Hld","type":"Person"}"#,
            ),
            (
                "entities/id-collision/entity.json",
                br#"{"id":"id-collision","name":"","type":"Person"}"#,
            ),
            (
                "entities/merge-source/entity.json",
                br#"{"id":"merge-source","name":"Zzyzxmerge","type":"Person","aka":["Zzyzxextra"]}"#,
            ),
            (
                "entities/create-source/entity.json",
                br#"{"id":"create-source","name":"New","type":"Person"}"#,
            ),
            ("chronicle/20260809/120000_60/stream.json", b"stream data"),
        ];
        let archive_path = root.join("archive.zip");
        {
            let file = fs::File::create(&archive_path).unwrap();
            let mut zip = zip::ZipWriter::new(file);
            let options = zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Stored);
            for (name, data) in archive_entries {
                zip.start_file(*name, options).unwrap();
                use std::io::Write;
                zip.write_all(data).unwrap();
            }
            zip.finish().unwrap();
        }

        let facts =
            solstone_core_import::metadata::admit_running_attempt(root, timestamp, 1_000, None)
                .unwrap();

        let merge_outcome =
            merge_journal_archive(&archive_path, root, &ArchiveMergeOptions::default(), None)
                .unwrap();

        assert_eq!(merge_outcome.merge_summary.entities_staged, 3);
        assert!(merge_outcome.merge_summary.entities_merged >= 1);
        assert!(merge_outcome.merge_summary.entities_created >= 1);

        let staged_dispositions: Vec<_> = merge_outcome
            .entity_dispositions
            .iter()
            .filter(|d| d.disposition.is_set_aside())
            .collect();
        assert_eq!(staged_dispositions.len(), 3);
        assert_eq!(staged_dispositions[0].source_id, "ambig-source");
        assert_eq!(
            staged_dispositions[0].disposition,
            solstone_core_import_sources::archive::EntityDispositionKind::StagedAmbiguous
        );
        assert_eq!(staged_dispositions[1].source_id, "held-aside");
        assert_eq!(
            staged_dispositions[1].disposition,
            solstone_core_import_sources::archive::EntityDispositionKind::StagedDeletedHere
        );
        assert_eq!(staged_dispositions[2].source_id, "id-collision");
        assert_eq!(
            staged_dispositions[2].disposition,
            solstone_core_import_sources::archive::EntityDispositionKind::StagedIdCollision
        );

        let mut expected_rows = Vec::new();
        let mut staged_records = Vec::new();
        for disposition in &staged_dispositions {
            let path_buf = disposition.staging_path.as_ref().unwrap();
            let file_bytes = fs::read(path_buf).unwrap();
            let file_val: Value = serde_json::from_slice(&file_bytes).unwrap();
            let name_str = file_val
                .get("name")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .unwrap_or(&disposition.source_id);
            let path_str = path_buf.to_string_lossy().into_owned();
            expected_rows.push(json!({
                "source_id": disposition.source_id,
                "source_name": name_str,
                "staging_path": path_str,
            }));
            staged_records.push(solstone_core_import::metadata::StagedEntityRecord {
                source_id: disposition.source_id.clone(),
                source_name: disposition.source_name.clone(),
                staging_path: path_str,
            });
        }

        let staged_list = Some(solstone_core_import::metadata::StagedEntityList {
            attempt_id: facts.attempt_id.clone(),
            entities: staged_records,
        });

        let results = solstone_core_import::metadata::journal_archive_result_metadata(
            merge_outcome.entries_written,
            merge_outcome.entities_seeded,
            serde_json::to_value(&merge_outcome.merge_summary).unwrap_or(Value::Null),
            merge_outcome
                .principal_collision
                .as_ref()
                .and_then(|p| serde_json::to_value(p).ok()),
            merge_outcome
                .decision_log_path
                .to_string_lossy()
                .into_owned(),
            merge_outcome.staging_path.to_string_lossy().into_owned(),
            &merge_outcome.errors,
            staged_list,
        );

        solstone_core_import::metadata::record_import_results_unlocked(root, timestamp, results)
            .unwrap();
        solstone_core_import::metadata::record_unconfirmed_attempt_unlocked(
            root,
            timestamp,
            facts.generation,
            2_000,
            Some(solstone_core_import::IMPORT_UNCONFIRMED_REASON.to_owned()),
            Some(solstone_core_import::AttemptFailureStage::Publication),
        )
        .unwrap();

        let (status, detail) =
            json_request(root, "GET", &format!("/app/import/api/{timestamp}")).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(detail["status"], "unconfirmed");
        assert_eq!(
            detail["merge_summary"]["entities_staged"],
            expected_rows.len()
        );
        assert_eq!(detail["staged_entities"]["omitted"], 0);
        assert_eq!(detail["staged_entities"]["rows"], json!(expected_rows));
    }
}

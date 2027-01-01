// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};
    use std::fs;
    use std::panic;
    use std::path::{Path, PathBuf};
    use std::time::{Duration, UNIX_EPOCH};

    use axum::body::{Body, to_bytes};
    use axum::http::{Method, Request, StatusCode, header};
    use jiff::Timestamp;
    use serde_json::{Value, json};
    use sha2::{Digest, Sha256};
    use solstone_core_journal_stats_cli::bounded_input_mtime;
    use tempfile::TempDir;
    use tower::ServiceExt;

    use crate::attach::{TranscriptSegment, attach_visible_streams_to_ranges};
    use crate::{Clock, router};

    const DAY: &str = "20260731";

    /// The recorded cases carry owner-LOCAL wall-clock strings and timestamps, because the
    /// reference renders them that way and this port is faithful to it. The corpus was
    /// captured under UTC and records that in `capture_environment.tz`.
    ///
    /// So the replay must ESTABLISH the zone the recorded case depends on, rather than
    /// inheriting whichever zone the host happens to sit in. Without this the suite is green
    /// on a UTC machine and red on a developer's: measured on an America/Denver host, the
    /// segment bodies came back six hours off, which also reordered the chunks and made the
    /// diff look like a content defect rather than a harness one.
    ///
    /// The fix is to pin the condition, never to relax the expectation and never to declare a
    /// UTC shell the contract.
    /// The zone the corpus was captured under, recorded in the fixture itself.
    ///
    /// The recorded cases carry owner-LOCAL wall-clock strings and timestamps, because the
    /// reference renders them that way and this port is faithful to it. So the replay must
    /// ESTABLISH the zone its recorded cases depend on rather than inheriting the host's.
    /// Measured on an America/Denver host, the segment bodies came back six hours off, which
    /// also reordered the chunks and made a harness defect look like a content defect.
    ///
    /// Pin the condition; never relax the expectation, and never declare a UTC shell the
    /// contract.
    fn capture_timezone() -> &'static str {
        let corpus: &str = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../fixtures/convey_records_corpus.json"
        ));
        let value: Value = serde_json::from_str(corpus).expect("corpus parses");
        match value["capture_environment"]["tz"].as_str() {
            Some("UTC") | None => "UTC",
            Some(other) => panic!(
                "corpus was captured under {other}; this replay only pins UTC. Teach it the new \
                 zone rather than letting the host decide."
            ),
        }
    }

    fn shell() -> axum::response::Response {
        axum::response::Response::new(Body::from("shell"))
    }

    fn write(root: &Path, relative: &str, contents: impl AsRef<[u8]>) {
        let path = root.join(relative);
        fs::create_dir_all(path.parent().expect("parent")).expect("directory");
        fs::write(path, contents).expect("file");
    }

    fn config(root: &Path) {
        write(
            root,
            "config/journal.json",
            br#"{"setup":{"completed_at":1700000000000}}"#,
        );
    }

    fn segment(root: &Path, day: &str, stream: &str, key: &str, files: &[(&str, &[u8])]) {
        for (name, contents) in files {
            write(
                root,
                &format!("chronicle/{day}/{stream}/{key}/{name}"),
                contents,
            );
        }
    }

    fn root() -> TempDir {
        let root = TempDir::new().expect("journal");
        config(root.path());
        segment(
            root.path(),
            DAY,
            "field",
            "090000_300",
            &[("mic_transcript.md", b"audio")],
        );
        segment(
            root.path(),
            DAY,
            "import.notes",
            "131000_60",
            &[("imported.md", b"import")],
        );
        segment(
            root.path(),
            DAY,
            "import.apple_health",
            "132000_60",
            &[("imported.md", b"health"), ("retained.m4a", b"raw")],
        );
        segment(
            root.path(),
            "20260801",
            "field",
            "090000_60",
            &[("mic_transcript.md", b"uncached")],
        );
        root
    }

    fn app(root: &Path) -> axum::Router {
        router(
            root.to_path_buf(),
            Clock::fixed("2026-08-02T00:00:00Z".parse::<Timestamp>().unwrap()),
            shell,
        )
    }

    #[tokio::test]
    async fn pending_library_still_is_private_until_published() {
        use solstone_core_format::content::{
            LIBRARY_PHOTO_INPUT, LIBRARY_PHOTO_RAW, LIBRARY_PHOTO_RESULT,
        };
        let journal = root();
        let day = journal.path().join("chronicle").join(DAY);
        let dir = day.join("photos/120000_0");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(LIBRARY_PHOTO_INPUT), "{}").unwrap();
        fs::write(dir.join(LIBRARY_PHOTO_RAW), b"pending").unwrap();
        let app = app(journal.path());
        let url =
            |name: &str| format!("/app/transcripts/api/serve_file/{DAY}/photos/120000_0/{name}");
        assert_eq!(
            response(app.clone(), &url(LIBRARY_PHOTO_RAW)).await.0,
            StatusCode::NOT_FOUND
        );
        fs::write(dir.join("audio.webm"), b"independent audio").unwrap();
        assert_eq!(
            response(app.clone(), &url("audio.webm")).await.0,
            StatusCode::OK
        );
        // A retry can find an installed original before the final observation is published.
        fs::write(dir.join("original.jpg"), b"fixture pixels").unwrap();
        assert_eq!(
            response(app.clone(), &url("original.jpg")).await.0,
            StatusCode::NOT_FOUND
        );
        fs::write(dir.join(LIBRARY_PHOTO_RESULT), br#"{"status":"kept"}"#).unwrap();
        assert_eq!(
            response(app.clone(), &url("original.jpg")).await.0,
            StatusCode::OK
        );
        assert_eq!(
            response(app, &url(LIBRARY_PHOTO_RAW)).await.0,
            StatusCode::NOT_FOUND
        );
    }

    #[tokio::test]
    async fn email_item_media_opens_only_on_its_typed_route() {
        let journal = tempfile::tempdir().unwrap();
        let id = "e".repeat(64);
        let key = "101600_0";
        let origin = format!("import.email/{key}");
        let dir = journal.path().join("chronicle").join(DAY).join(&origin);
        let item = dir.join("items").join(&id);
        fs::create_dir_all(&item).unwrap();
        fs::write(dir.join("conversation_transcript.jsonl"), "{}\n").unwrap();
        fs::write(item.join("image_transcript.md"), "a photograph").unwrap();
        fs::write(item.join("preview.jpg"), b"fixture pixels").unwrap();
        let app = app(journal.path());
        let typed = format!("/app/transcripts/api/segment/{DAY}/{origin}/items/{id}/preview");
        let raw = format!("/app/transcripts/api/serve_file/{DAY}/{origin}/items/{id}/preview.jpg");
        let (status, _, bytes) = response(app.clone(), &typed).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(bytes, b"fixture pixels");
        assert_eq!(response(app.clone(), &raw).await.0, StatusCode::NOT_FOUND);
        fs::write(dir.join("tombstone.json"), "{}").unwrap();
        assert_eq!(response(app, &typed).await.0, StatusCode::NOT_FOUND);
    }

    async fn response(
        app: axum::Router,
        path: &str,
    ) -> (StatusCode, axum::http::HeaderMap, Vec<u8>) {
        request(app, Method::GET, path, &BTreeMap::new()).await
    }

    async fn request(
        app: axum::Router,
        method: Method,
        path: &str,
        request_headers: &BTreeMap<String, String>,
    ) -> (StatusCode, axum::http::HeaderMap, Vec<u8>) {
        request_body(app, method, path, request_headers, Body::empty()).await
    }

    async fn request_body(
        app: axum::Router,
        method: Method,
        path: &str,
        request_headers: &BTreeMap<String, String>,
        body: Body,
    ) -> (StatusCode, axum::http::HeaderMap, Vec<u8>) {
        let mut builder = Request::builder().method(method).uri(path);
        for (name, value) in request_headers {
            builder = builder.header(name, value);
        }
        let response = app.oneshot(builder.body(body).unwrap()).await.unwrap();
        let status = response.status();
        let headers = response.headers().clone();
        let body = to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap()
            .to_vec();
        (status, headers, body)
    }

    fn captured_fixture_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/convey_records_journal")
    }

    fn captured_fixture_manifest() -> &'static str {
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../fixtures/convey_records_journal.manifest"
        ))
    }

    fn fixture_inventory() -> (BTreeMap<PathBuf, String>, BTreeSet<PathBuf>) {
        let mut files = BTreeMap::new();
        let mut empty_directories = BTreeSet::new();
        for (line_number, line) in captured_fixture_manifest().lines().enumerate() {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let mut fields = line.splitn(3, ' ');
            let kind = fields.next().expect("manifest entry kind");
            let first = fields.next().expect("manifest entry value");
            let (digest, relative) = match kind {
                "file" => (
                    Some(first),
                    fields.next().expect("file manifest entry path"),
                ),
                "empty" => (None, first),
                other => panic!("unsupported fixture manifest entry {other} on line {line_number}"),
            };
            let relative = PathBuf::from(relative);
            assert!(
                !relative.is_absolute()
                    && relative
                        .components()
                        .all(|component| matches!(component, std::path::Component::Normal(_))),
                "fixture manifest path must stay relative: {}",
                relative.display()
            );
            if let Some(digest) = digest {
                assert!(
                    digest.len() == 64 && digest.bytes().all(|byte| byte.is_ascii_hexdigit()),
                    "fixture digest must be lowercase SHA-256: {digest}"
                );
                assert_eq!(digest, digest.to_ascii_lowercase());
                assert!(
                    files.insert(relative.clone(), digest.to_owned()).is_none(),
                    "duplicate fixture file: {}",
                    relative.display()
                );
            } else {
                assert!(
                    empty_directories.insert(relative.clone()),
                    "duplicate empty fixture directory: {}",
                    relative.display()
                );
            }
        }
        assert!(!files.is_empty(), "fixture manifest must name files");
        assert!(
            files.keys().all(|path| !empty_directories
                .iter()
                .any(|directory| path.starts_with(directory))),
            "empty fixture directories must contain no files"
        );
        (files, empty_directories)
    }

    fn collect_fixture_files(root: &Path, current: &Path, files: &mut BTreeSet<PathBuf>) {
        let mut entries = fs::read_dir(current)
            .unwrap_or_else(|error| panic!("fixture directory {}: {error}", current.display()))
            .collect::<Result<Vec<_>, _>>()
            .expect("fixture entries read");
        entries.sort_by_key(|entry| entry.file_name());
        for entry in entries {
            let path = entry.path();
            let file_type = entry.file_type().expect("fixture entry type");
            assert!(
                !file_type.is_symlink(),
                "captured fixture must not contain a symlink: {}",
                path.display()
            );
            if file_type.is_dir() {
                collect_fixture_files(root, &path, files);
            } else {
                assert!(
                    file_type.is_file(),
                    "captured fixture contains an unsupported entry: {}",
                    path.display()
                );
                files.insert(
                    path.strip_prefix(root)
                        .expect("fixture-relative path")
                        .into(),
                );
            }
        }
    }

    fn materialize_captured_fixture(source: &Path) -> PathBuf {
        let (expected_files, empty_directories) = fixture_inventory();
        let mut actual_files = BTreeSet::new();
        collect_fixture_files(source, source, &mut actual_files);
        let expected_paths = expected_files.keys().cloned().collect::<BTreeSet<_>>();
        assert_eq!(
            actual_files, expected_paths,
            "captured fixture file inventory drifted"
        );

        for (relative, expected_digest) in &expected_files {
            let bytes = fs::read(source.join(relative)).unwrap_or_else(|error| {
                panic!("captured fixture file {}: {error}", relative.display())
            });
            assert_eq!(
                format!("{:x}", Sha256::digest(&bytes)),
                *expected_digest,
                "captured fixture digest drifted: {}",
                relative.display()
            );
        }

        let root = TempDir::new().expect("captured journal root");
        for relative in &empty_directories {
            fs::create_dir_all(root.path().join(relative)).expect("empty fixture directory");
        }
        for relative in expected_files.keys() {
            let target = root.path().join(relative);
            fs::create_dir_all(target.parent().expect("fixture file parent"))
                .expect("fixture file parent directory");
            fs::copy(source.join(relative), &target).expect("captured fixture copy");
        }
        // The captured API cases exercise a current cache; keep the captured
        // source immutable while adopting the current cache schema in the copy.
        let cache_path = root.path().join("chronicle/20260715/stats.json");
        let mut cache: Value = serde_json::from_slice(&fs::read(&cache_path).unwrap()).unwrap();
        cache["schema_version"] = json!(solstone_core_journal_stats_cli::SCHEMA_VERSION);
        fs::write(&cache_path, serde_json::to_vec(&cache).unwrap()).unwrap();
        filetime::set_file_mtime(
            cache_path,
            filetime::FileTime::from_system_time(UNIX_EPOCH + Duration::from_secs(4_102_444_800)),
        )
        .expect("fresh stats-cache mtime");
        root.keep()
    }

    fn seeded_root() -> PathBuf {
        let root = materialize_captured_fixture(&captured_fixture_root());
        // The frozen capture predates durable entity types, but its active
        // speaker labels model these two identities as people.
        for entity_id in ["owner", "other"] {
            let path = root.join("entities").join(entity_id).join("entity.json");
            let mut entity: Value =
                serde_json::from_slice(&fs::read(&path).expect("entity")).expect("entity json");
            entity
                .as_object_mut()
                .expect("entity object")
                .insert("type".to_owned(), json!("Person"));
            fs::write(path, serde_json::to_vec(&entity).expect("entity json"))
                .expect("entity writes");
        }
        // The recorded bodies carry owner-local times in the capture's zone, so
        // the journal names that zone as its own.
        let config_path = root.join("config").join("journal.json");
        let mut config: Value =
            serde_json::from_slice(&fs::read(&config_path).expect("config")).expect("config json");
        config["identity"]["timezone"] = json!(capture_timezone());
        fs::write(
            config_path,
            serde_json::to_vec(&config).expect("config json"),
        )
        .expect("config writes");
        root
    }

    fn assert_malformed_fixture_rejected(root: &Path, label: &str) {
        let result = panic::catch_unwind(|| materialize_captured_fixture(root));
        assert!(result.is_err(), "{label} must fail closed");
    }

    #[test]
    fn captured_fixture_inventory_rejects_missing_extra_and_changed_files_before_replay() {
        let missing = seeded_root();
        fs::remove_file(missing.join("chronicle/20260731/notes/130000_60/note.md"))
            .expect("remove required captured file");
        assert_malformed_fixture_rejected(&missing, "missing captured file");
        fs::remove_dir_all(missing).expect("missing fixture cleanup");

        let extra = seeded_root();
        fs::write(extra.join("ambient-extra"), b"not captured").expect("write extra fixture file");
        assert_malformed_fixture_rejected(&extra, "extra captured file");
        fs::remove_dir_all(extra).expect("extra fixture cleanup");

        let changed = seeded_root();
        fs::write(
            changed.join("chronicle/20260731/notes/130000_60/note.md"),
            b"changed bytes",
        )
        .expect("change captured file");
        assert_malformed_fixture_rejected(&changed, "changed captured file");
        fs::remove_dir_all(changed).expect("changed fixture cleanup");
    }

    #[cfg(unix)]
    #[test]
    fn captured_fixture_inventory_rejects_symlinks_before_replay() {
        use std::os::unix::fs::symlink;

        let linked = seeded_root();
        symlink("config/journal.json", linked.join("ambient-link")).expect("create fixture link");
        assert_malformed_fixture_rejected(&linked, "captured fixture symlink");
        fs::remove_dir_all(linked).expect("linked fixture cleanup");
    }

    #[test]
    fn captured_fixture_materialization_restores_non_content_state() {
        let root = seeded_root();
        let empty = root.join("chronicle/20260915");
        assert!(empty.is_dir(), "intentional empty day must exist");
        assert_eq!(fs::read_dir(&empty).expect("empty day reads").count(), 0);
        assert_eq!(
            fs::metadata(root.join("chronicle/20260715/stats.json"))
                .expect("fresh stats cache metadata")
                .modified()
                .expect("fresh stats cache mtime"),
            UNIX_EPOCH + Duration::from_secs(4_102_444_800)
        );
        assert!(
            !root.join("convey_records_journal.manifest").exists(),
            "source manifest must stay outside the materialized journal"
        );
        fs::remove_dir_all(root).expect("materialized fixture cleanup");
    }

    fn native_read_route_case(case: &Value) -> bool {
        case["method"] == "GET"
            && matches!(
                case["path"].as_str(),
                Some(path)
                    if path.contains("/api/read/")
                        || path.contains("/api/segment/")
                        || path.contains("/api/serve_file/")
            )
    }

    fn normalize_native_json(value: &mut Value, root: &Path) {
        match value {
            Value::Array(values) => {
                for value in values {
                    normalize_native_json(value, root);
                }
            }
            Value::Object(values) => {
                if let Some(Value::Array(details)) = values.get_mut("warning_details") {
                    for detail in details {
                        if let Some(detail) = detail.as_object_mut() {
                            detail.insert("ts".into(), Value::String("<TODAY_TIMESTAMP>".into()));
                            // Warning files are journal-relative: no host path to mask.
                            if let Some(Value::String(file)) = detail.get("file") {
                                assert!(
                                    !Path::new(file).is_absolute()
                                        && !file.contains(&*root.to_string_lossy()),
                                    "a warning names a host path: {file}"
                                );
                            }
                        }
                    }
                }
                for value in values.values_mut() {
                    normalize_native_json(value, root);
                }
            }
            Value::String(text) => {
                *text = text.replace(&root.display().to_string(), "<JOURNAL_ROOT>");
            }
            _ => {}
        }
    }

    async fn assert_native_read_route_case(router: axum::Router, root: &Path, case: &Value) {
        let request_headers = case["request_headers"]
            .as_object()
            .unwrap()
            .iter()
            .map(|(name, value)| (name.clone(), value.as_str().unwrap().to_owned()))
            .collect();
        let (status, headers, body) = request(
            router,
            Method::GET,
            case["path"].as_str().unwrap(),
            &request_headers,
        )
        .await;
        if case["path"]
            .as_str()
            .is_some_and(|path| path.ends_with("/mic_audio.xyz"))
        {
            assert_eq!(status, StatusCode::BAD_REQUEST, "{}", case["path"]);
            assert_eq!(
                serde_json::from_slice::<Value>(&body).unwrap()["reason_code"],
                "invalid_request_value",
                "{}",
                case["path"]
            );
            return;
        }
        assert_eq!(
            status.as_u16(),
            case["status"].as_u64().unwrap() as u16,
            "{}",
            case["path"]
        );
        if let Some(expected) = case.get("json") {
            let mut actual = serde_json::from_slice::<Value>(&body).unwrap();
            normalize_native_json(&mut actual, root);
            if case["path"]
                .as_str()
                .is_some_and(|path| path.contains("/api/segment/"))
                && status == StatusCode::OK
            {
                let mut expected_keys = BTreeSet::from([
                    "audio_file".into(),
                    "capture_zone".into(),
                    "chunks".into(),
                    "data_state".into(),
                    "duration".into(),
                    "image_files".into(),
                    "md_files".into(),
                    "media_purged".into(),
                    "media_removal".into(),
                    "media_sizes".into(),
                    "segment_key".into(),
                    "signals".into(),
                    "speaker_labels".into(),
                    "transcripts_copy".into(),
                    "video_files".into(),
                    "warning_details".into(),
                    "warnings".into(),
                ]);
                // Recorded before the release transcribed languages that need a
                // download, so no recorded case has this.
                if let Some(speech) = actual.as_object_mut().unwrap().remove("audio_speech") {
                    assert!(speech["sources"].is_array(), "{}", case["path"]);
                }
                // Conditional keys: present only when the segment carries them.
                for key in ["reason_code", "processing_reason_code", "damaged_lines"] {
                    if actual.as_object().unwrap().contains_key(key) {
                        expected_keys.insert(key.into());
                    }
                }
                assert_eq!(
                    actual
                        .as_object()
                        .unwrap()
                        .keys()
                        .cloned()
                        .collect::<BTreeSet<_>>(),
                    expected_keys,
                    "{}",
                    case["path"]
                );
            }
            if case["path"]
                .as_str()
                .is_some_and(|path| path.contains("/api/segment/"))
                && status == StatusCode::OK
            {
                // `reason_code` is operator-emitted for diagnostics and has no frontend reader in workspace.html yet.
                for key in ["reason_code", "processing_reason_code"] {
                    if !expected.as_object().unwrap().contains_key(key) {
                        actual.as_object_mut().unwrap().remove(key);
                    }
                }
                if !expected.as_object().unwrap().contains_key("media_removal") {
                    let audio_purged = actual["media_purged"]["audio"].as_bool().unwrap_or(false);
                    let screen_purged = actual["media_purged"]["screen"].as_bool().unwrap_or(false);
                    if audio_purged {
                        let expected_audio = if actual["media_removal"]["audio_missing_unrecorded"]
                            .as_bool()
                            .unwrap_or(false)
                        {
                            "this segment's original audio is missing with no deletion record."
                        } else {
                            "this segment's original audio is no longer in your journal"
                        };
                        assert_eq!(
                            actual["media_removal"]["audio"], expected_audio,
                            "{}",
                            case["path"]
                        );
                    } else {
                        assert_eq!(
                            actual["media_removal"]["audio"],
                            Value::Null,
                            "{}",
                            case["path"]
                        );
                    }
                    if screen_purged {
                        let expected_screen =
                            if actual["media_removal"]["screen_missing_unrecorded"]
                                .as_bool()
                                .unwrap_or(false)
                            {
                                "this segment's original screen media is missing with no deletion record."
                            } else {
                                "this segment's original screen media is no longer in your journal"
                            };
                        assert_eq!(
                            actual["media_removal"]["screen"], expected_screen,
                            "{}",
                            case["path"]
                        );
                    } else {
                        assert_eq!(
                            actual["media_removal"]["screen"],
                            Value::Null,
                            "{}",
                            case["path"]
                        );
                    }
                    actual.as_object_mut().unwrap().remove("media_removal");
                }
            }
            assert_eq!(&actual, expected, "{}", case["path"]);
            return;
        }
        for (name, expected) in case["response_headers"].as_object().unwrap() {
            assert_eq!(
                headers[name],
                expected.as_str().unwrap(),
                "{} {name}",
                case["path"]
            );
        }
        assert_eq!(
            format!("{:x}", Sha256::digest(&body)),
            case["body_sha256"].as_str().unwrap(),
            "{}",
            case["path"]
        );
    }

    fn snapshot(root: &Path) -> BTreeMap<PathBuf, (u64, String)> {
        fn visit(root: &Path, path: &Path, output: &mut BTreeMap<PathBuf, (u64, String)>) {
            for entry in fs::read_dir(path).expect("read") {
                let path = entry.expect("entry").path();
                if path.is_dir() {
                    visit(root, &path, output);
                    continue;
                }
                let metadata = fs::metadata(&path).expect("metadata");
                output.insert(
                    path.strip_prefix(root).unwrap().to_path_buf(),
                    (
                        metadata.len(),
                        format!("{:x}", Sha256::digest(fs::read(&path).unwrap())),
                    ),
                );
            }
        }
        let mut output = BTreeMap::new();
        visit(root, root, &mut output);
        output
    }

    /// A segment an import made: its last takes the import and the file it
    /// kept; any other leaves them.
    mod import_segments {
        use super::*;

        const ID: &str = "20260731_090000";
        const FIRST: (&str, &str) = ("import.audio", "090000_300");
        const LAST: (&str, &str) = ("import.audio", "090500_300");

        fn journal(segments: &[(&str, &str)]) -> TempDir {
            let root = TempDir::new().expect("journal");
            config(root.path());
            let listed: Vec<Value> = segments
                .iter()
                .map(|(stream, key)| json!({"day": DAY, "stream": stream, "segment": key}))
                .collect();
            write(
                root.path(),
                &format!("imports/{ID}/imported.json"),
                json!({"source_type": "audio", "segments": listed}).to_string(),
            );
            write(
                root.path(),
                &format!("imports/{ID}/import.json"),
                json!({"original_filename": "talk.m4a", "file_path": format!("imports/{ID}/talk.m4a")})
                    .to_string(),
            );
            write(root.path(), &format!("imports/{ID}/talk.m4a"), b"upload");
            for (stream, key) in segments {
                segment(
                    root.path(),
                    DAY,
                    stream,
                    key,
                    &[("audio.flac", b"raw"), ("audio.jsonl", b"{}\n")],
                );
            }
            root
        }

        fn app(root: &Path) -> axum::Router {
            crate::router_with_delete_window(
                root.to_path_buf(),
                Clock::fixed("2026-08-02T00:00:00Z".parse::<Timestamp>().unwrap()),
                shell,
                Duration::from_secs(10),
            )
        }

        async fn call(root: &Path, method: Method, path: &str, body: &str) -> (StatusCode, Value) {
            let (status, _, body) = request_body(
                app(root),
                method,
                path,
                &BTreeMap::new(),
                Body::from(body.to_owned()),
            )
            .await;
            (status, serde_json::from_slice(&body).unwrap_or(Value::Null))
        }

        fn url((stream, key): (&str, &str)) -> String {
            format!("/app/transcripts/api/segment/{DAY}/{stream}/{key}")
        }

        fn upload(root: &Path) -> bool {
            root.join(format!("imports/{ID}/talk.m4a")).is_file()
        }

        #[tokio::test]
        async fn the_dialog_reads_whether_a_delete_takes_the_import() {
            let root = journal(&[FIRST, LAST]);
            let ask = |segments: &[(&str, &str)]| {
                json!({"segments": segments
                    .iter()
                    .map(|(stream, key)| json!({"day": DAY, "stream": stream, "key": key}))
                    .collect::<Vec<_>>()})
                .to_string()
            };
            let path = "/app/transcripts/api/segments/imports";
            let (status, shown) = call(root.path(), Method::POST, path, &ask(&[FIRST])).await;
            assert_eq!(status, StatusCode::OK, "{shown}");
            assert_eq!(shown["imports"][0]["id"], ID);
            assert_eq!(shown["imports"][0]["label"], "talk.m4a");
            assert_eq!(shown["imports"][0]["takes"], false);
            let (_, both) = call(root.path(), Method::POST, path, &ask(&[FIRST, LAST])).await;
            assert_eq!(both["imports"][0]["takes"], true);
            call(root.path(), Method::DELETE, &url(FIRST), "").await;
            let (_, shown) = call(root.path(), Method::POST, path, &ask(&[LAST])).await;
            assert_eq!(shown["imports"][0]["takes"], true);
            assert_eq!(shown["imports"][0]["waiting"], 1);
            assert!(fs::read_dir(root.path().join("chronicle")).is_ok());
        }

        /// An original of `segment` in the trash: released by retention, or
        /// moved there on its own as damaged.
        fn original(root: &Path, (stream, key): (&str, &str), released: bool) -> String {
            use solstone_core_removals::{Action, Page, Surface, Unit};
            let file = format!("{released}.flac");
            let path = format!("chronicle/{DAY}/{stream}/{key}/{file}");
            write(root, &path, b"raw");
            let unit = Unit::Originals {
                day: DAY.into(),
                stream: stream.into(),
                segment: key.into(),
                files: vec![file],
            };
            let kind = solstone_core_retention::original_trash::Originals;
            let action = Action::OriginalsRelease;
            let surface = Surface::Web { page: Page::Health };
            if !released {
                return solstone_core_trash::detach(root, &kind, unit, action, surface, vec![path])
                    .unwrap()
                    .id;
            }
            let linked = solstone_core_trash::detach_linked(
                root,
                &kind,
                unit,
                action,
                surface,
                vec![path.clone()],
                &[],
                None,
            )
            .unwrap();
            fs::remove_file(root.join(path)).unwrap();
            let settled = solstone_core_trash::finish_linked(root, &kind, linked).unwrap();
            settled.unwrap().id
        }

        /// The dialog is told of the originals of exactly what its erase takes,
        /// chosen by hand or by a stretch of time.
        #[tokio::test]
        async fn the_dialog_is_told_which_originals_its_erase_takes() {
            let root = journal(&[FIRST, LAST]);
            let root = root.path();
            let segments = |keys: &[(&str, &str)]| {
                let rows = keys
                    .iter()
                    .map(|(stream, key)| json!({"day": DAY, "stream": stream, "key": key}))
                    .collect::<Vec<_>>();
                (
                    "/app/transcripts/api/segments/originals",
                    json!({ "segments": rows }).to_string(),
                )
            };
            let stretch = |from: &str, to: &str| {
                (
                    "/app/transcripts/api/stretch/originals",
                    json!({"from": format!("2026-07-31T{from}"), "to": format!("2026-07-31T{to}")})
                        .to_string(),
                )
            };
            let ask = async |(path, body): (&str, String)| {
                let (status, said) = call(root, Method::POST, path, &body).await;
                assert_eq!(status, StatusCode::OK, "{said}");
                (said["goes"] == json!(true), said["stays"] == json!(true))
            };
            assert_eq!(ask(segments(&[FIRST, LAST])).await, (false, false));
            original(root, FIRST, true);
            let damaged = original(root, LAST, false);
            assert_eq!(ask(segments(&[FIRST])).await, (true, false));
            assert_eq!(ask(segments(&[LAST])).await, (false, true));
            assert_eq!(ask(segments(&[FIRST, LAST, LAST])).await, (true, true));
            assert_eq!(ask(stretch("09:00", "09:04")).await, (true, false));
            assert_eq!(ask(stretch("09:06", "09:08")).await, (false, true));
            assert_eq!(ask(stretch("09:00", "09:10")).await, (true, true));
            // Trashed already, the first goes with the import its last segment takes.
            call(root, Method::DELETE, &url(FIRST), "").await;
            assert_eq!(
                ask(segments(&[FIRST])).await,
                (false, false),
                "already deleted"
            );
            assert_eq!(ask(segments(&[LAST])).await, (true, true));
            assert_eq!(ask(stretch("09:00", "09:10")).await, (true, true));

            // Nothing is guessed while a record of theirs can't be read, and
            // the owner can see why.
            fs::write(root.join(format!(".trash/{damaged}/item.json")), b"{").unwrap();
            for (path, body) in [segments(&[LAST]), stretch("09:00", "09:10")] {
                let (status, said) = call(root, Method::POST, path, &body).await;
                assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "{said}");
                assert_eq!(said["reason_code"], "originals_unchecked");
                assert!(
                    said["detail"].as_str().unwrap().contains(&damaged),
                    "{said}"
                );
            }
            let (status, _) = call(root, Method::POST, segments(&[]).0, &segments(&[]).1).await;
            assert_eq!(status, StatusCode::BAD_REQUEST);
        }

        /// What the erase then does with each original is what the dialog was
        /// told, however it was chosen, and only what goes leaves the backups.
        #[tokio::test]
        async fn an_erase_does_what_the_dialog_was_told() {
            let rows = |segments: &[(&str, &str)]| {
                let rows: Vec<Value> = segments
                    .iter()
                    .map(|(stream, key)| json!({"day": DAY, "stream": stream, "key": key}))
                    .collect();
                json!({ "segments": rows })
            };
            let api = |path: &str| format!("/app/transcripts/api/{path}");
            let hour = json!({"from": "2026-07-31T09:00", "to": "2026-07-31T09:04"});
            // What is deleted before, what the dialog asks, and what it sends.
            let chosen = [
                (
                    "one",
                    None,
                    ("segments", rows(&[FIRST])),
                    (Method::DELETE, url(FIRST), json!({})),
                ),
                (
                    "several",
                    None,
                    ("segments", rows(&[FIRST, LAST])),
                    (Method::POST, api("segments/delete"), rows(&[FIRST, LAST])),
                ),
                (
                    "a stretch",
                    None,
                    ("stretch", hour.clone()),
                    (Method::POST, api("stretch/delete"), hour),
                ),
                (
                    "the last of an import",
                    Some(FIRST),
                    ("segments", rows(&[LAST])),
                    (Method::DELETE, url(LAST), json!({})),
                ),
            ];
            for (name, before, (kind, asked), (method, path, sent)) in chosen {
                for (released, damaged) in
                    [(false, false), (true, false), (false, true), (true, true)]
                {
                    for backups in [false, true] {
                        let case = format!("{name}: {released} {damaged} {backups}");
                        let dir = journal(&[FIRST, LAST]);
                        let root = dir.path();
                        write(
                            root,
                            "config/journal.json",
                            json!({"setup": {"completed_at": 1_700_000_000_000_u64}, "backup": {"enabled": true}})
                                .to_string(),
                        );
                        let mut originals = Vec::new();
                        for home in [FIRST, LAST] {
                            for (release, wanted) in [(true, released), (false, damaged)] {
                                if wanted {
                                    originals.push((home, release, original(root, home, release)));
                                }
                            }
                        }
                        if let Some(before) = before {
                            let (status, answer) =
                                call(root, Method::DELETE, &url(before), "").await;
                            assert_eq!(status, StatusCode::OK, "{case}: {answer}");
                        }
                        let (status, told) = call(
                            root,
                            Method::POST,
                            &api(&format!("{kind}/originals")),
                            &asked.to_string(),
                        )
                        .await;
                        assert_eq!(status, StatusCode::OK, "{case}: {told}");
                        assert_eq!(told, json!({"goes": released, "stays": damaged}), "{case}");
                        let mut sent = sent.clone();
                        sent["erase"] = json!(true);
                        sent["backups"] = json!(backups);
                        let (status, answer) =
                            call(root, method.clone(), &path, &sent.to_string()).await;
                        assert_eq!(status, StatusCode::OK, "{case}: {answer}");
                        let erased = match answer["done"].as_array() {
                            Some(done) => {
                                done.len() == 2 && done.iter().all(|one| one["erased"] == true)
                            }
                            None => answer["erased"] == true && answer["moved"] != 0,
                        };
                        assert!(erased, "{case}: {answer}");

                        let live = |(stream, key): (&str, &str)| {
                            root.join(format!("chronicle/{DAY}/{stream}/{key}/audio.jsonl"))
                                .exists()
                        };
                        let (entries, _) = solstone_core_trash::backup_erase::pending(root);
                        for (home, release, id) in originals {
                            // Another recording's originals aren't this erase's.
                            let goes = release && !live(home);
                            let waits = solstone_core_trash::item(root, &id).unwrap().is_some();
                            assert_eq!(waits, !goes, "{case}: {home:?} {release}");
                            let leaves = entries.iter().any(|entry| entry.id == id);
                            assert_eq!(leaves, goes && backups, "{case}: {home:?} {release}");
                        }
                    }
                }
            }
        }

        #[tokio::test]
        async fn delete_preview_names_the_chat_file_and_leaves_its_contents_in_place() {
            let root = TempDir::new().unwrap();
            let key = "101300_300";
            let file = "conversation_transcript.jsonl";
            let stream = "import.claude";
            segment(root.path(),DAY,stream,key,&[(file,b"{\"imported\":{\"id\":\"sample\"}}\n{\"start\":\"00:00:00\",\"text\":\"hello\"}\n")]);
            let (status, body) = call(
                root.path(),
                Method::POST,
                "/app/transcripts/api/segments/imports",
                &json!({"segments":[{"day":DAY,"stream":stream,"key":key}]}).to_string(),
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{body}");
            let item = &body["segments"][0]["conversation_items"][0];
            assert_eq!(item["file"], file);
            assert_eq!(item["content_kind"], "messages");
            assert!(
                root.path()
                    .join(format!("chronicle/{DAY}/{stream}/{key}/{file}"))
                    .is_file()
            );
        }

        #[tokio::test]
        async fn an_entry_whose_journal_is_importing_stays_and_the_answer_says_why() {
            let root = TempDir::new().unwrap();
            let entry = ("import.day_one", "101300_300");
            let file = "note_transcript.md";
            segment(root.path(), DAY, entry.0, entry.1, &[(file, b"hello")]);
            let import = solstone_core_journal_io::hold_lock(
                root.path()
                    .join(solstone_core_retention::recording_trash::DAY_ONE_IMPORT_LOCK),
                solstone_core_journal_io::LockOptions::default(),
            )
            .unwrap();
            let (status, body) = call(root.path(), Method::DELETE, &url(entry), "").await;
            assert_eq!(status, StatusCode::CONFLICT, "{body}");
            assert_eq!(body["reason_code"], "segment_delete_held");
            assert_eq!(body["key"], "source_importing");
            let kept = root
                .path()
                .join(format!("chronicle/{DAY}/{}/{}/{file}", entry.0, entry.1));
            assert!(kept.is_file());
            drop(import);
            let (status, body) = call(root.path(), Method::DELETE, &url(entry), "").await;
            assert_eq!(status, StatusCode::OK, "{body}");
            assert!(!kept.exists());
        }

        #[tokio::test]
        async fn a_delete_refused_while_another_job_has_the_journal_says_the_journal_is_busy() {
            const BUSY: &str = "your journal is busy with another job.";
            let root = journal(&[FIRST, LAST]);
            let held = solstone_core_journal_io::activity::ActivityLease::try_acquire(
                std::sync::Arc::new(
                    solstone_core_journal_io::JournalRoot::open(root.path()).unwrap(),
                ),
            )
            .unwrap();

            let (status, body) = call(root.path(), Method::DELETE, &url(FIRST), "").await;
            assert_eq!(status, StatusCode::CONFLICT, "{body}");
            assert_eq!(body["reason_code"], "segment_delete_held");
            assert_eq!(body["key"], "journal_busy");
            assert_eq!(body["error"], format!("{BUSY} nothing was deleted."));

            let set = json!({"segments": [
                {"day": DAY, "stream": FIRST.0, "key": FIRST.1},
                {"day": DAY, "stream": LAST.0, "key": LAST.1},
            ]});
            let path = "/app/transcripts/api/segments/delete";
            let (status, body) = call(root.path(), Method::POST, path, &set.to_string()).await;
            assert_eq!(status, StatusCode::OK, "{body}");
            assert_eq!(body["failed"].as_array().unwrap().len(), 2, "{body}");
            assert_eq!(body["failed"][0]["key"], "journal_busy");
            assert_eq!(body["failed"][0]["reason"], BUSY);

            let range = json!({"from": "2026-07-31T09:00", "to": "2026-07-31T09:10"});
            let path = "/app/transcripts/api/stretch/delete";
            let (status, body) = call(root.path(), Method::POST, path, &range.to_string()).await;
            assert_eq!(status, StatusCode::OK, "{body}");
            assert_eq!(body["moved"], 0, "{body}");
            assert_eq!(body["refused"][0]["reason"], "journal_busy");
            assert_eq!(body["why"], BUSY);

            // In the reader's language, one entry and a selection alike.
            let said = "dein Journal ist mit einem anderen Auftrag beschäftigt.";
            let german = || {
                app(root.path()).layer(axum::Extension(
                    solstone_core_convey_http::coalesce::ResponseLocale("de"),
                ))
            };
            for (method, path, asked) in [
                (Method::DELETE, url(FIRST), String::new()),
                (
                    Method::POST,
                    "/app/transcripts/api/segments/delete".to_owned(),
                    set.to_string(),
                ),
            ] {
                let (_, _, body) =
                    request_body(german(), method, &path, &BTreeMap::new(), Body::from(asked))
                        .await;
                let body: Value = serde_json::from_slice(&body).unwrap();
                let shown = body["error"]
                    .as_str()
                    .or(body["failed"][0]["reason"].as_str())
                    // The catalog isolates what it fills in; the marks are unseen.
                    .map(|shown| shown.replace(['\u{2068}', '\u{2069}'], ""));
                assert!(shown.is_some_and(|shown| shown.starts_with(said)), "{body}");
            }

            drop(held);
            let (status, body) = call(root.path(), Method::DELETE, &url(FIRST), "").await;
            assert_eq!(status, StatusCode::OK, "{body}");
        }

        #[tokio::test]
        async fn deleting_the_last_segment_takes_the_import_and_its_upload() {
            let root = journal(&[FIRST, LAST]);
            let (status, first) = call(root.path(), Method::DELETE, &url(FIRST), "").await;
            assert_eq!(status, StatusCode::OK, "{first}");
            assert!(first.get("import").is_none());
            assert!(upload(root.path()));
            let (status, last) = call(root.path(), Method::DELETE, &url(LAST), "").await;
            assert_eq!(status, StatusCode::OK, "{last}");
            assert_eq!(last["import"], ID);
            assert!(!upload(root.path()));
            let items = solstone_core_trash::list(root.path()).unwrap();
            assert_eq!(items.len(), 2);
            assert!(items.iter().any(|item| matches!(
                &item.unit,
                solstone_core_removals::Unit::Import { id, .. } if id == ID
            )));
        }

        #[tokio::test]
        async fn a_set_of_every_remaining_segment_takes_the_import_as_one_item() {
            let root = journal(&[FIRST, LAST]);
            let body = json!({"segments": [
                {"day": DAY, "stream": FIRST.0, "key": FIRST.1},
                {"day": DAY, "stream": LAST.0, "key": LAST.1},
            ]})
            .to_string();
            let (status, answer) = call(
                root.path(),
                Method::POST,
                "/app/transcripts/api/segments/delete",
                &body,
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{answer}");
            let done = answer["done"].as_array().unwrap();
            assert_eq!(done.len(), 2);
            assert_eq!(done[0]["trash"]["id"], done[1]["trash"]["id"]);
            assert_eq!(done[0]["import"], ID);
            assert!(!upload(root.path()));
            assert_eq!(solstone_core_trash::list(root.path()).unwrap().len(), 1);
        }
    }

    /// A recording delete moves it to the trash at once: the trash is the hold.
    mod delete_to_trash {
        use super::*;

        const SEGMENT: &str = "chronicle/20260731/field/090000_300";

        fn deletion_root() -> TempDir {
            let root = TempDir::new().expect("journal");
            config(root.path());
            segment(
                root.path(),
                DAY,
                "field",
                "090000_300",
                &[
                    ("audio.flac", b"raw"),
                    ("audio.jsonl", b"{}\n"),
                    ("stream.json", b"{}"),
                    ("talents/sense.json", b"{}"),
                ],
            );
            root
        }

        fn app(root: &Path) -> axum::Router {
            crate::router_with_delete_window(
                root.to_path_buf(),
                Clock::fixed("2026-08-02T00:00:00Z".parse::<Timestamp>().unwrap()),
                shell,
                Duration::from_secs(10),
            )
        }

        async fn delete(root: &Path, body: &str) -> (StatusCode, Value) {
            let (status, _, body) = request_body(
                app(root),
                Method::DELETE,
                "/app/transcripts/api/segment/20260731/field/090000_300",
                &BTreeMap::new(),
                Body::from(body.to_owned()),
            )
            .await;
            (
                status,
                serde_json::from_slice(&body).expect("delete response"),
            )
        }

        fn trash_items(root: &Path) -> Vec<solstone_core_trash::Item> {
            solstone_core_trash::list(root).unwrap()
        }

        fn names(path: &Path) -> Vec<String> {
            let mut names = fs::read_dir(path)
                .unwrap()
                .map(|entry| entry.unwrap().file_name().into_string().unwrap())
                .collect::<Vec<_>>();
            names.sort();
            names
        }

        #[tokio::test]
        async fn a_delete_moves_the_recording_to_the_trash_and_leaves_a_tombstone() {
            let root = deletion_root();
            let before = snapshot(root.path());
            let (status, response) = delete(root.path(), "").await;
            assert_eq!(status, StatusCode::OK, "{response}");
            assert_eq!(response["success"], true);
            let items = trash_items(root.path());
            assert_eq!(items.len(), 1);
            assert_eq!(response["trash"]["id"], items[0].id);
            assert!(response["trash"]["erase_at"].is_string());
            // Gone from the journal at once; where it was holds only its tombstone.
            assert_eq!(names(&root.path().join(SEGMENT)), vec!["tombstone.json"]);
            let held = root
                .path()
                .join(solstone_core_trash::TRASH_DIR)
                .join(&items[0].id)
                .join("files")
                .join(SEGMENT);
            assert_eq!(fs::read(held.join("audio.flac")).unwrap(), b"raw");
            assert_eq!(fs::read(held.join("talents/sense.json")).unwrap(), b"{}");
            assert!(
                root.path()
                    .join("chronicle/20260731/health/stream.updated")
                    .is_file(),
                "a trashed recording dirties its day"
            );
            let history = solstone_core_removals::history(root.path(), 10).unwrap();
            assert_eq!(history.entries.len(), 1);
            assert_eq!(
                history.entries[0].event,
                solstone_core_removals::Event::Trashed
            );
            // Nothing else in the journal changed.
            for path in snapshot(root.path()).keys().chain(before.keys()) {
                let changed = snapshot(root.path()).get(path) != before.get(path);
                if changed {
                    assert!(
                        path.starts_with(SEGMENT)
                            || path.starts_with(solstone_core_trash::TRASH_DIR)
                            || path.starts_with("chronicle/20260731/field/090000_300.lock")
                            || path.starts_with("chronicle/20260731/health")
                            || path.starts_with("indexer")
                            || path == Path::new("backup-activity.lock")
                            || path == Path::new("health/daily-location-admission.lock")
                            || path == Path::new("health/locks/entity-trust.lock")
                            // The day is asked to be made again from what remains.
                            || path == Path::new("health/owner-asks.json")
                            // Its lock files too, by component so a Windows path matches.
                            || (path.parent() == Some(Path::new("health"))
                                && path
                                    .file_name()
                                    .is_some_and(|name| name.to_string_lossy().starts_with("owner-asks.")))
                            || path.starts_with(solstone_core_removals::RECORD_DIR),
                        "unexpected journal mutation: {}",
                        path.display()
                    );
                }
            }
        }

        #[tokio::test]
        async fn erase_now_moves_it_through_the_trash_and_unlinks_it() {
            let root = deletion_root();
            let (status, response) = delete(root.path(), r#"{"erase":true}"#).await;
            assert_eq!(status, StatusCode::OK, "{response}");
            assert_eq!(response["erased"], true);
            assert!(trash_items(root.path()).is_empty());
            assert_eq!(names(&root.path().join(SEGMENT)), vec!["tombstone.json"]);
            let events: Vec<_> = solstone_core_removals::history(root.path(), 10)
                .unwrap()
                .entries
                .into_iter()
                .map(|entry| entry.event)
                .collect();
            assert!(events.contains(&solstone_core_removals::Event::Trashed));
            assert!(events.contains(&solstone_core_removals::Event::Erased));
        }

        #[tokio::test]
        async fn a_second_delete_finds_nothing_to_delete() {
            let root = deletion_root();
            assert_eq!(delete(root.path(), "").await.0, StatusCode::OK);
            assert_eq!(delete(root.path(), "").await.0, StatusCode::NOT_FOUND);
            assert_eq!(trash_items(root.path()).len(), 1);
        }

        #[tokio::test]
        async fn recovering_puts_the_recording_back_exactly_as_it_was() {
            let root = deletion_root();
            let before = snapshot(root.path());
            delete(root.path(), "").await;
            let id = trash_items(root.path())[0].id.clone();
            let index = solstone_core_indexer_store::RetentionIndex::new(root.path());
            let recordings = solstone_core_retention::recording_trash::Recordings::new(
                &index,
                &solstone_core_retention::made_from::NothingMade,
            );
            solstone_core_trash::attach(
                root.path(),
                &[&recordings],
                &id,
                solstone_core_removals::Action::Recover,
                solstone_core_removals::Surface::Web {
                    page: solstone_core_removals::Page::Settings,
                },
            )
            .unwrap();
            let after = snapshot(root.path());
            for (path, value) in &before {
                if path.starts_with(SEGMENT) {
                    assert_eq!(after.get(path), Some(value), "{}", path.display());
                }
            }
            assert!(!root.path().join(SEGMENT).join("tombstone.json").exists());
            assert!(trash_items(root.path()).is_empty());
        }

        /// A stop between the move and the tombstone: the recording is wholly
        /// in the trash, its place is empty, and the sweep leaves the tombstone
        /// a stream's chain needs, then lists it.
        #[tokio::test]
        async fn a_sweep_finishes_a_stop_between_the_move_and_the_tombstone() {
            let root = deletion_root();
            delete(root.path(), "").await;
            let mut item = trash_items(root.path()).remove(0);
            fs::remove_dir_all(root.path().join(SEGMENT)).unwrap();
            item.state = solstone_core_trash::State::Detaching;
            let record = root
                .path()
                .join(solstone_core_trash::TRASH_DIR)
                .join(&item.id)
                .join("item.json");
            fs::write(&record, serde_json::to_vec(&item).unwrap()).unwrap();
            assert!(trash_items(root.path()).is_empty());
            let index = solstone_core_indexer_store::RetentionIndex::new(root.path());
            let recordings = solstone_core_retention::recording_trash::Recordings::new(
                &index,
                &solstone_core_retention::made_from::NothingMade,
            );
            let swept = solstone_core_trash::sweep(root.path(), &[&recordings], Timestamp::now());
            assert_eq!(swept.failed, Vec::<String>::new());
            assert_eq!(names(&root.path().join(SEGMENT)), vec!["tombstone.json"]);
            assert_eq!(trash_items(root.path()).len(), 1);
            assert_eq!(
                solstone_core_removals::history(root.path(), 10)
                    .unwrap()
                    .entries
                    .len(),
                1,
                "the trashing is recorded once"
            );
        }

        /// A stop half way through a recover, after the tombstone was set
        /// aside: the sweep puts the recording back.
        #[tokio::test]
        async fn a_sweep_finishes_a_recover_stopped_after_setting_the_tombstone_aside() {
            let root = deletion_root();
            let before = snapshot(root.path());
            delete(root.path(), "").await;
            let mut item = trash_items(root.path()).remove(0);
            let held = root
                .path()
                .join(solstone_core_trash::TRASH_DIR)
                .join(&item.id);
            let aside = held.join("displaced").join(SEGMENT);
            fs::create_dir_all(aside.parent().unwrap()).unwrap();
            fs::rename(root.path().join(SEGMENT), &aside).unwrap();
            item.state = solstone_core_trash::State::Attaching;
            item.pending = Some(solstone_core_trash::Pending {
                action: solstone_core_removals::Action::Recover,
                surface: solstone_core_removals::Surface::Web {
                    page: solstone_core_removals::Page::Settings,
                },
                at: solstone_core_time::utc_rfc3339(Timestamp::now()),
                operation: None,
                backups: false,
                rest: Vec::new(),
            });
            fs::write(held.join("item.json"), serde_json::to_vec(&item).unwrap()).unwrap();
            let index = solstone_core_indexer_store::RetentionIndex::new(root.path());
            let recordings = solstone_core_retention::recording_trash::Recordings::new(
                &index,
                &solstone_core_retention::made_from::NothingMade,
            );
            let swept = solstone_core_trash::sweep(root.path(), &[&recordings], Timestamp::now());
            assert_eq!(swept.failed, Vec::<String>::new());
            let after = snapshot(root.path());
            for (path, value) in &before {
                if path.starts_with(SEGMENT) {
                    assert_eq!(after.get(path), Some(value), "{}", path.display());
                }
            }
            assert!(!held.exists());
        }

        #[tokio::test]
        async fn a_body_that_is_not_json_deletes_nothing() {
            let root = deletion_root();
            assert_eq!(
                delete_raw(root.path(), "erase").await,
                StatusCode::BAD_REQUEST
            );
            assert!(root.path().join(SEGMENT).join("audio.flac").is_file());
        }

        async fn delete_raw(root: &Path, body: &str) -> StatusCode {
            request_body(
                app(root),
                Method::DELETE,
                "/app/transcripts/api/segment/20260731/field/090000_300",
                &BTreeMap::new(),
                Body::from(body.to_owned()),
            )
            .await
            .0
        }
    }

    #[tokio::test]
    async fn corpus_has_the_thirteen_scoped_transcripts_cases_and_gets_are_read_only() {
        let corpus: Value = serde_json::from_str(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../fixtures/convey_records_corpus.json"
        )))
        .unwrap();
        let populated = corpus["phases"]["populated"]["transcripts"]
            .as_array()
            .unwrap();
        let selected = populated
            .iter()
            .filter(|case| {
                matches!(
                    case["path"].as_str(),
                    Some(
                        "/app/memories/"
                            | "/app/memories/20260731"
                            | "/app/memories/notaday"
                            | "/app/transcripts/api/index"
                            | "/app/transcripts/api/ranges/20260731"
                            | "/app/transcripts/api/segments/20260731"
                            | "/app/transcripts/api/day/20260731"
                            | "/app/transcripts/api/stats/202607"
                            | "/app/transcripts/api/stats/202608"
                            | "/app/transcripts/api/stats/202609"
                            | "/app/transcripts/api/stats/nope"
                    )
                )
            })
            .count();
        assert_eq!(selected, 11);
        assert_eq!(
            corpus["phases"]["unestablished"]["transcripts"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        assert_eq!(
            corpus["phases"]["corrupt"]["transcripts"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        let root = root();
        let before = snapshot(root.path());
        let app = app(root.path());
        for path in [
            "/app/memories/",
            "/app/memories/20260731",
            "/app/memories/notaday",
            "/app/transcripts/api/index",
            "/app/transcripts/api/ranges/20260731",
            "/app/transcripts/api/segments/20260731",
            "/app/transcripts/api/day/20260731",
            "/app/transcripts/api/stats/202607",
            "/app/transcripts/api/stats/202608",
            "/app/transcripts/api/stats/202609",
            "/app/transcripts/api/stats/nope",
        ] {
            let _ = response(app.clone(), path).await;
        }
        assert_eq!(snapshot(root.path()), before);
    }

    #[tokio::test]
    async fn corpus_replay_checks_all_thirteen_scoped_statuses() {
        let corpus: Value = serde_json::from_str(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../fixtures/convey_records_corpus.json"
        )))
        .unwrap();
        let selected = |phase: &str| {
            corpus["phases"][phase]["transcripts"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|case| {
                    phase != "populated"
                        || matches!(
                            case["path"].as_str(),
                            Some(
                                "/app/memories/"
                                    | "/app/memories/20260731"
                                    | "/app/memories/notaday"
                                    | "/app/transcripts/api/index"
                                    | "/app/transcripts/api/ranges/20260731"
                                    | "/app/transcripts/api/segments/20260731"
                                    | "/app/transcripts/api/day/20260731"
                                    | "/app/transcripts/api/stats/202607"
                                    | "/app/transcripts/api/stats/202608"
                                    | "/app/transcripts/api/stats/202609"
                                    | "/app/transcripts/api/stats/nope"
                            )
                        )
                })
                .collect::<Vec<_>>()
        };
        let populated = root();
        let router = app(populated.path());
        let mut total = 0;
        for case in selected("populated") {
            total += 1;
            assert_eq!(
                response(router.clone(), case["path"].as_str().unwrap())
                    .await
                    .0
                    .as_u16(),
                case["status"].as_u64().unwrap() as u16,
                "{}",
                case["path"]
            );
        }
        let unestablished = TempDir::new().unwrap();
        for case in selected("unestablished") {
            total += 1;
            assert_eq!(
                response(
                    solstone_core_convey_shell::router(unestablished.path().to_path_buf()),
                    case["path"].as_str().unwrap()
                )
                .await
                .0
                .as_u16(),
                case["status"].as_u64().unwrap() as u16
            );
        }
        let corrupt = TempDir::new().unwrap();
        write(corrupt.path(), "config/journal.json", b"{");
        for case in selected("corrupt") {
            total += 1;
            assert_eq!(
                response(
                    solstone_core_convey_shell::router(corrupt.path().to_path_buf()),
                    case["path"].as_str().unwrap()
                )
                .await
                .0
                .as_u16(),
                case["status"].as_u64().unwrap() as u16
            );
        }
        assert_eq!(total, 13);
    }

    #[tokio::test]
    async fn corpus_replay_matches_recorded_json_for_each_migrated_api_case() {
        let root = seeded_root();

        // Stats-free walk from a copy of the seeded journal with all stats.json removed
        let stats_free_root = seeded_root();
        fn delete_all_stats_json(dir: &Path) {
            if let Ok(entries) = fs::read_dir(dir) {
                for entry in entries.flatten() {
                    let p = entry.path();
                    if p.is_dir() {
                        delete_all_stats_json(&p);
                    } else if p.file_name() == Some(std::ffi::OsStr::new("stats.json")) {
                        let _ = fs::remove_file(&p);
                    }
                }
            }
        }
        delete_all_stats_json(&stats_free_root);
        let clock_now = "2026-08-02T00:00:00Z".parse::<Timestamp>().unwrap();
        let stats_free_walk = crate::calendar::counts_by_walk(&stats_free_root, clock_now).unwrap();
        let _ = fs::remove_dir_all(&stats_free_root);

        let corpus: Value = serde_json::from_str(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../fixtures/convey_records_corpus.json"
        )))
        .unwrap();
        let router = app(&root);
        let cases = corpus["phases"]["populated"]["transcripts"]
            .as_array()
            .unwrap();
        for case in cases.iter().filter(|case| {
            matches!(
                case["path"].as_str(),
                Some(
                    "/app/transcripts/api/index"
                        | "/app/transcripts/api/ranges/20260731"
                        | "/app/transcripts/api/segments/20260731"
                        | "/app/transcripts/api/day/20260731"
                        | "/app/transcripts/api/stats/202607"
                        | "/app/transcripts/api/stats/202608"
                        | "/app/transcripts/api/stats/202609"
                        | "/app/transcripts/api/stats/nope"
                )
            )
        }) {
            let path_str = case["path"].as_str().unwrap();
            let (status, _, body) = response(router.clone(), path_str).await;
            assert_eq!(
                status.as_u16(),
                case["status"].as_u64().unwrap() as u16,
                "{}",
                path_str
            );

            if path_str == "/app/transcripts/api/index" {
                let mut body_val: Value = serde_json::from_slice(&body).unwrap();
                assert_eq!(body_val["freshness"], json!({"complete": true}));
                body_val.as_object_mut().unwrap().remove("freshness");

                let mut expected_index =
                    crate::calendar::date_nav_index(&stats_free_walk, Value::Null);
                expected_index.as_object_mut().unwrap().remove("freshness");
                assert_eq!(body_val, expected_index, "{}", path_str);
            } else if path_str == "/app/transcripts/api/stats/202607"
                || path_str == "/app/transcripts/api/stats/202608"
                || path_str == "/app/transcripts/api/stats/202609"
            {
                let month = &path_str[path_str.len() - 6..];
                let expected_days: BTreeMap<String, u64> = stats_free_walk
                    .iter()
                    .filter(|(d, c)| d.starts_with(month) && **c > 0)
                    .map(|(d, c)| (d.clone(), *c))
                    .collect();
                assert_eq!(
                    serde_json::from_slice::<Value>(&body).unwrap(),
                    serde_json::to_value(&expected_days).unwrap(),
                    "{}",
                    path_str
                );
            } else {
                assert_eq!(
                    serde_json::from_slice::<Value>(&body).unwrap(),
                    case["json"],
                    "{}",
                    path_str
                );
            }
        }
        fs::remove_dir_all(root).expect("seeded corpus cleanup");
    }

    #[test]
    fn corpus_replay_matches_all_new_read_routes_and_is_read_only() {
        {
            tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .expect("runtime")
                .block_on(async {
                    let root = seeded_root();
                    let corpus: Value = serde_json::from_str(include_str!(concat!(
                        env!("CARGO_MANIFEST_DIR"),
                        "/../../fixtures/convey_records_corpus.json"
                    )))
                    .unwrap();
                    let cases = corpus["phases"]["populated"]["transcripts"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .filter(|case| native_read_route_case(case))
                        .collect::<Vec<_>>();
                    assert_eq!(cases.len(), 42);
                    let before = snapshot(&root);
                    let router = app(&root);
                    for case in cases {
                        assert_native_read_route_case(router.clone(), &root, case).await;
                    }
                    assert_eq!(snapshot(&root), before);
                    fs::remove_dir_all(root).expect("seeded corpus cleanup");
                });
        }
    }

    #[test]
    fn warning_timestamps_depend_only_on_the_injected_clock() {
        {
            tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .expect("runtime")
                .block_on(async {
                    let root = seeded_root();
                    let path = "/app/transcripts/api/segment/20260731/speakers/134000_60";
                    let early = router(
                        root.clone(),
                        Clock::fixed("2026-08-02T00:00:00Z".parse::<Timestamp>().unwrap()),
                        shell,
                    );
                    let late = router(
                        root.clone(),
                        Clock::fixed("2026-08-03T00:00:00Z".parse::<Timestamp>().unwrap()),
                        shell,
                    );
                    let (_, _, early_body) = response(early, path).await;
                    let (_, _, late_body) = response(late, path).await;
                    let mut early: Value = serde_json::from_slice(&early_body).unwrap();
                    let mut late: Value = serde_json::from_slice(&late_body).unwrap();
                    let early_times = early["warning_details"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|detail| detail["ts"].clone())
                        .collect::<Vec<_>>();
                    let late_times = late["warning_details"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|detail| detail["ts"].clone())
                        .collect::<Vec<_>>();
                    assert!(!early_times.is_empty());
                    assert_ne!(early_times, late_times);
                    normalize_native_json(&mut early, &root);
                    normalize_native_json(&mut late, &root);
                    assert_eq!(
                        serde_json::to_vec(&early).unwrap(),
                        serde_json::to_vec(&late).unwrap()
                    );

                    let corpus: Value = serde_json::from_str(include_str!(concat!(
                        env!("CARGO_MANIFEST_DIR"),
                        "/../../fixtures/convey_records_corpus.json"
                    )))
                    .unwrap();
                    let captured_case = corpus["phases"]["populated"]["transcripts"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .find(|case| case["path"] == path)
                        .unwrap();
                    assert_native_read_route_case(app(&root), &root, captured_case).await;
                    fs::remove_dir_all(root).expect("seeded corpus cleanup");
                });
        }
    }

    #[tokio::test]
    async fn corpus_replay_matches_headers_and_bodies_for_shell_and_refusals() {
        let root = seeded_root();
        let corpus: Value = serde_json::from_str(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../fixtures/convey_records_corpus.json"
        )))
        .unwrap();
        let router = solstone_core_convey_shell::router(root.clone());
        for case in corpus["phases"]["populated"]["transcripts"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|case| {
                matches!(
                    case["path"].as_str(),
                    Some(
                        "/app/memories/"
                            | "/app/memories/20260731"
                            | "/app/memories/notaday"
                            | "/app/transcripts/api/stats/nope"
                    )
                )
            })
        {
            let (status, headers, body) =
                response(router.clone(), case["path"].as_str().unwrap()).await;
            assert_eq!(status.as_u16(), case["status"].as_u64().unwrap() as u16);
            if matches!(
                case["path"].as_str(),
                Some("/app/memories/" | "/app/memories/20260731")
            ) && status == StatusCode::OK
            {
                // The shared navigation shell is current; the capture predates it.
                let shell = solstone_core_convey_shell::assets::served_from_source(include_bytes!(
                    "../../solstone-core-convey-shell/assets/static/shell.html"
                ));
                assert_eq!(&body[..], &shell[..]);
                assert_eq!(
                    headers["content-type"],
                    "text/html; charset=utf-8; solstone-continuity=1; solstone-window=1"
                );
                assert_eq!(headers["content-length"], shell.len().to_string());
                continue;
            }
            for (name, expected) in case["response_headers"].as_object().unwrap() {
                assert_eq!(
                    headers[name],
                    expected.as_str().unwrap(),
                    "{} {name}",
                    case["path"]
                );
            }
            if let Some(expected) = case.get("json") {
                assert_eq!(
                    serde_json::from_slice::<Value>(&body).unwrap(),
                    *expected,
                    "{}",
                    case["path"]
                );
            }
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[tokio::test]
    async fn corpus_replays_all_ten_transcript_write_refusals() {
        let root = seeded_root();
        let corpus: Value = serde_json::from_str(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../fixtures/convey_records_corpus.json"
        )))
        .unwrap();
        let cases = corpus["phases"]["populated"]["transcripts"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|case| matches!(case["method"].as_str(), Some("POST" | "DELETE")))
            .collect::<Vec<_>>();
        assert_eq!(cases.len(), 10);
        for case in cases {
            let method = case["method"].as_str().unwrap().parse().unwrap();
            let body = match case["why"].as_str().unwrap() {
                "invalid modality refusal" => Body::from(r#"{"modality":"other"}"#),
                "analyzed refusal" => Body::from(r#"{"modality":"screen"}"#),
                "purged refusal" => Body::from(r#"{"modality":"audio"}"#),
                _ => Body::empty(),
            };
            let (status, headers, body) = request_body(
                app(&root),
                method,
                case["path"].as_str().unwrap(),
                &BTreeMap::new(),
                body,
            )
            .await;
            assert_eq!(
                status.as_u16(),
                case["status"].as_u64().unwrap() as u16,
                "{}",
                case["why"]
            );
            for (name, expected) in case["response_headers"].as_object().unwrap() {
                assert_eq!(
                    headers[name],
                    expected.as_str().unwrap(),
                    "{} {name}",
                    case["why"]
                );
            }
            assert_eq!(
                serde_json::from_slice::<Value>(&body).unwrap(),
                case["json"],
                "{}",
                case["why"]
            );
        }
        fs::remove_dir_all(root).expect("seeded corpus cleanup");
    }

    #[tokio::test]
    async fn corpus_replay_matches_session_gate_bodies_in_both_nonready_phases() {
        let corpus: Value = serde_json::from_str(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../fixtures/convey_records_corpus.json"
        )))
        .unwrap();
        for (phase, root) in [
            ("unestablished", TempDir::new().unwrap()),
            ("corrupt", TempDir::new().unwrap()),
        ] {
            if phase == "corrupt" {
                write(root.path(), "config/journal.json", b"{");
            }
            let case = &corpus["phases"][phase]["transcripts"][0];
            let (status, headers, body) = response(
                solstone_core_convey_shell::router(root.path().to_path_buf()),
                case["path"].as_str().unwrap(),
            )
            .await;
            assert_eq!(status.as_u16(), case["status"].as_u64().unwrap() as u16);
            if case["path"] == "/app/memories/20260731" && status == StatusCode::OK {
                // The shared navigation shell is current; the capture predates it.
                let shell = solstone_core_convey_shell::assets::served_from_source(include_bytes!(
                    "../../solstone-core-convey-shell/assets/static/shell.html"
                ));
                assert_eq!(&body[..], &shell[..]);
                assert_eq!(
                    headers["content-type"],
                    "text/html; charset=utf-8; solstone-continuity=1; solstone-window=1"
                );
                assert_eq!(headers["content-length"], shell.len().to_string());
                continue;
            }
            for (name, expected) in case["response_headers"].as_object().unwrap() {
                if name == "Content-Length" {
                    assert_eq!(
                        headers[name],
                        body.len().to_string(),
                        "{phase} {name} reflects the live response body"
                    );
                    continue;
                }
                assert_eq!(headers[name], expected.as_str().unwrap(), "{phase} {name}");
            }
        }
    }

    /// Speaker changes name the segment's layout, so each listed segment carries it.
    #[tokio::test]
    async fn listed_segments_carry_their_stream_layout() {
        let root = root();
        write(
            root.path(),
            &format!("chronicle/{DAY}/100000_60/mic_transcript.md"),
            b"direct",
        );
        let (_, _, body) =
            response(app(root.path()), "/app/transcripts/api/segments/20260731").await;
        let segments = serde_json::from_slice::<Value>(&body).unwrap()["segments"]
            .as_array()
            .unwrap()
            .clone();
        let layout = |key: &str| {
            segments
                .iter()
                .find(|segment| segment["key"] == key)
                .unwrap_or_else(|| panic!("{key} listed"))["stream_layout"]
                .clone()
        };
        assert_eq!(layout("090000_300"), json!("named"));
        assert_eq!(layout("100000_60"), json!("direct"));
    }

    /// A direct-layout segment is listed with the `_default` stream, so opening
    /// it with that stream finds it under its day, and its media URLs resolve.
    #[tokio::test]
    async fn a_direct_layout_segment_opens_and_serves_its_media() {
        let root = root();
        write(
            root.path(),
            &format!("chronicle/{DAY}/100000_60/audio.jsonl"),
            b"{\"raw\":\"audio.flac\"}\n{\"start\":\"0.0\",\"speaker\":\"1\",\"text\":\"hello\"}\n",
        );
        write(
            root.path(),
            &format!("chronicle/{DAY}/100000_60/audio.flac"),
            b"flac",
        );
        let (status, _, body) = response(
            app(root.path()),
            "/app/transcripts/api/segment/20260731/_default/100000_60",
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{}", String::from_utf8_lossy(&body));
        let segment = serde_json::from_slice::<Value>(&body).unwrap();
        let audio = segment["audio_file"]
            .as_str()
            .unwrap_or_else(|| panic!("audio url in {segment}"))
            .to_owned();
        assert!(!audio.contains("/_default/"), "{audio}");
        let (status, _, bytes) = response(app(root.path()), &audio).await;
        assert_eq!(status, StatusCode::OK, "{audio}");
        assert_eq!(bytes, b"flac");
    }

    #[tokio::test]
    async fn normalized_imports_and_range_state_are_modality_scoped() {
        let root = root();
        let (_, _, body) =
            response(app(root.path()), "/app/transcripts/api/segments/20260731").await;
        let segments = serde_json::from_slice::<Value>(&body).unwrap()["segments"]
            .as_array()
            .unwrap()
            .clone();
        for key in ["131000_60", "132000_60"] {
            assert_eq!(
                segments
                    .iter()
                    .find(|segment| segment["key"] == key)
                    .unwrap()["types"],
                json!(["markdown"])
            );
        }
        let segment = TranscriptSegment {
            key: "090000_60".into(),
            stream: "field".into(),
            stream_layout: "named",
            start: "09:00".into(),
            end: "09:15".into(),
            types: vec!["audio".into()],
            data_state: BTreeMap::from([
                ("audio".into(), "pending".into()),
                ("screen".into(), "analyzed".into()),
            ]),
            think: None,
            item: None,
            conversation_items: Vec::new(),
            processing_reason_code: BTreeMap::new(),
            folder: None,
            transaction_timing: None,
            social_item: None,
        };
        let value = serde_json::to_value(attach_visible_streams_to_ranges(
            &[("09:00".into(), "09:15".into())],
            &[segment],
            "audio",
        ))
        .unwrap();
        assert_eq!(value[0]["state"], "pending");
    }

    #[tokio::test]
    async fn day_and_detail_agree_on_notes_and_documents_in_one_stream() {
        let root = root();
        for (key, file) in [
            ("101300_300", "note_transcript.md"),
            ("101700_300", "document_transcript.md"),
        ] {
            segment(
                root.path(),
                DAY,
                "import.text",
                key,
                &[(file, b"filed text")],
            );
        }
        let (status, _, body) =
            response(app(root.path()), &format!("/app/transcripts/api/day/{DAY}")).await;
        assert_eq!(status, StatusCode::OK);
        let day: Value = serde_json::from_slice(&body).unwrap();
        for (key, kind) in [("101300_300", "notes"), ("101700_300", "documents")] {
            let row = day["segments"]
                .as_array()
                .unwrap()
                .iter()
                .find(|row| row["key"] == key)
                .expect("filed import in day");
            assert_eq!(row["types"], json!(["markdown"]));
            assert_eq!(row["item"], json!({"kind": kind, "source": "imported"}));
            let (status, _, body) = response(
                app(root.path()),
                &format!("/app/transcripts/api/segment/{DAY}/import.text/{key}"),
            )
            .await;
            assert_eq!(status, StatusCode::OK);
            let detail: Value = serde_json::from_slice(&body).unwrap();
            assert_eq!(detail["item"], row["item"]);
            assert_eq!(detail["chunks"][0]["markdown"], "filed text");
        }
    }

    #[tokio::test]
    async fn timed_imported_turns_open_in_file_order_without_audio() {
        let root = TempDir::new().unwrap();
        write(
            root.path(),
            "config/journal.json",
            br#"{"identity":{"timezone":"America/Denver"}}"#,
        );
        let key = "041300_300";
        segment(
            root.path(),
            DAY,
            "import.text",
            key,
            &[(
                "conversation_transcript.jsonl",
                br#"
{"raw":"../../../imports/example/missing.wav","imported":{"id":"example"}}
{"start":"00:00:08","source_ms":1785492788000,"speaker":"Lena","text":"First in the file."}
{"start":"00:00:02","source_ms":1785492782000,"speaker":"Ari","text":"Second in the file."}
"#,
            )],
        );
        let (status, _, body) = response(
            app(root.path()),
            &format!("/app/transcripts/api/segment/{DAY}/import.text/{key}"),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let detail: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(
            detail["item"],
            json!({"kind": "transcripts", "source": "imported"})
        );
        assert!(detail["audio_file"].is_null());
        assert_eq!(detail["media_purged"]["audio"], false);
        assert!(detail["data_state"].get("audio").is_none());
        assert_eq!(
            detail["chunks"],
            json!([
                {"type":"transcript","time":"04:13:08","timestamp":1785492788000_i64,"speaker":"Lena","text":"First in the file."},
                {"type":"transcript","time":"04:13:02","timestamp":1785492782000_i64,"speaker":"Ari","text":"Second in the file."}
            ])
        );
    }

    #[tokio::test]
    async fn untimed_imported_turns_open_without_placement_times() {
        let root = TempDir::new().unwrap();
        config(root.path());
        let key = "101300_300";
        segment(
            root.path(),
            DAY,
            "import.text",
            key,
            &[(
                "conversation_transcript.jsonl",
                br#"
{"untimed":true,"imported":{"id":"example"}}
{"start":"00:00:00","source_ms":1785492780000,"speaker":"Lena","text":"The lanterns are ready."}
{"start":"00:00:00","source_ms":1785492780000,"text":"Ari: I'll bring the matches."}
"#,
            )],
        );
        let (status, _, body) = response(
            app(root.path()),
            &format!("/app/transcripts/api/segment/{DAY}/import.text/{key}"),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let detail: Value = serde_json::from_slice(&body).unwrap();
        assert!(detail["data_state"].get("audio").is_none());
        assert_eq!(
            detail["chunks"],
            json!([
                {"type":"transcript","time":null,"timestamp":null,"speaker":"Lena","text":"The lanterns are ready."},
                {"type":"transcript","time":null,"timestamp":null,"speaker":null,"text":"Ari: I'll bring the matches."}
            ])
        );
    }

    #[tokio::test]
    async fn early_untimed_text_imports_open_without_placement_times() {
        let root = TempDir::new().unwrap();
        config(root.path());
        let key = "101300_300";
        segment(
            root.path(),
            DAY,
            "import.text",
            key,
            &[(
                "conversation_transcript.jsonl",
                br#"
{"imported":{"id":"early-text"},"raw":"../../../imports/early-text/transcript.txt"}
{"start":"00:00:00","text":"Lena: The lanterns are ready.","source":"import"}
{"start":"00:00:00","text":"Ari: I'll bring the matches.","source":"import"}
"#,
            )],
        );
        let (status, _, body) = response(
            app(root.path()),
            &format!("/app/transcripts/api/segment/{DAY}/import.text/{key}"),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let detail: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(
            detail["chunks"],
            json!([
                {"type":"transcript","time":null,"timestamp":null,"speaker":null,"text":"Lena: The lanterns are ready."},
                {"type":"transcript","time":null,"timestamp":null,"speaker":null,"text":"Ari: I'll bring the matches."}
            ])
        );
    }

    #[tokio::test]
    async fn day_list_and_detail_identify_the_same_conversation_file() {
        let root = root();
        let stream = "import.text";
        let file = "conversation_transcript.jsonl";
        for (key, reason, expected) in [
            (
                "101300_300",
                Some("zoom_chat"),
                json!({"file":file,"day":DAY,"source":"imported","content_kind":"messages"}),
            ),
            (
                "101800_300",
                Some("webvtt_cues"),
                json!({"file":file,"day":DAY,"source":"imported","content_kind":"transcripts"}),
            ),
            (
                "102300_300",
                None,
                json!({"file":file,"day":DAY,"source":"imported","conversation_state":"unresolved","reason_code":"origin_unknown"}),
            ),
        ] {
            let mut header = json!({"imported":{"id":"fixture"}});
            if let Some(reason) = reason {
                header["imported"]["triage"] =
                    json!({"kind":"transcripts","ruleset_version":7,"reasons":[reason]});
            }
            let row = json!({"start":"00:00:01","text":"stored words"});
            let bytes = format!("{header}\n{row}\n");
            segment(
                root.path(),
                DAY,
                stream,
                key,
                &[
                    (file, bytes.as_bytes()),
                    ("note_transcript.md", b"neighbor"),
                ],
            );
            for route in [
                format!("/app/transcripts/api/segment/{DAY}/{stream}/{key}"),
                format!("/app/transcripts/api/segments/{DAY}"),
                format!("/app/transcripts/api/day/{DAY}"),
            ] {
                let (status, _, body) = response(app(root.path()), &route).await;
                assert_eq!(status, StatusCode::OK);
                let value: Value = serde_json::from_slice(&body).unwrap();
                let segment = value["segments"].as_array().map_or(&value, |rows| {
                    rows.iter()
                        .find(|r| r["key"] == key && r["stream"] == stream)
                        .unwrap()
                });
                assert_eq!(segment["conversation_items"], json!([expected]), "{route}");
            }
        }
    }

    #[tokio::test]
    async fn mixed_import_keeps_each_conversation_and_only_real_audio_on_the_timeline() {
        let root = TempDir::new().unwrap();
        config(root.path());
        let stream = "import.text";
        let key = "101300_300";
        let file = "conversation_transcript.jsonl";
        let source = concat!(
            "{\"imported\":{\"id\":\"chat\",\"triage\":{\"kind\":\"transcripts\",\"ruleset_version\":7,\"reasons\":[\"zoom_chat\"]}}}\n",
            "{\"start\":\"00:00:00\",\"text\":\"hello\"}\n",
        );
        segment(
            root.path(),
            DAY,
            stream,
            key,
            &[
                (file, source.as_bytes()),
                ("saved_transcript.md", b"older dialogue"),
            ],
        );
        let day_route = format!("/app/transcripts/api/day/{DAY}");
        let day = || async {
            let (_, _, body) = response(app(root.path()), &day_route).await;
            serde_json::from_slice::<Value>(&body).unwrap()
        };
        let before = day().await;
        assert_eq!(before["audio"], json!([]));
        assert!(before["segments"][0]["data_state"].get("audio").is_none());
        let (_, _, body) = response(
            app(root.path()),
            &format!("/app/transcripts/api/segment/{DAY}/{stream}/{key}"),
        )
        .await;
        let detail: Value = serde_json::from_slice(&body).unwrap();
        assert!(
            detail["chunks"]
                .as_array()
                .unwrap()
                .iter()
                .any(|c| c["source_ref"]["filename"] == "saved_transcript.md"
                    && c["markdown"] == "older dialogue")
        );
        write(
            root.path(),
            &format!("chronicle/{DAY}/{stream}/{key}/audio.jsonl"),
            b"{\"start\":\"00:00:01\",\"text\":\"real speech\"}\n",
        );
        let after = day().await;
        assert!(!after["audio"].as_array().unwrap().is_empty());
        assert_eq!(after["segments"][0]["data_state"]["messages"], "analyzed");
    }

    #[tokio::test]
    async fn current_ai_imports_open_as_transcript_turns() {
        let root = TempDir::new().unwrap();
        write(
            root.path(),
            "config/journal.json",
            br#"{"identity":{"timezone":"UTC"}}"#,
        );
        for source in ["chatgpt", "claude", "gemini"] {
            let stream = format!("import.{source}");
            let key = "101300_300";
            segment(
                root.path(),
                DAY,
                &stream,
                key,
                &[(
                    "conversation_transcript.jsonl",
                    br#"
{"imported":{"id":"example"}}
{"start":"00:00:05","speaker":"Human","text":"Can you help?"}
"#,
                )],
            );
            let (status, _, body) = response(
                app(root.path()),
                &format!("/app/transcripts/api/segment/{DAY}/{stream}/{key}"),
            )
            .await;
            assert_eq!(status, StatusCode::OK);
            let mut detail: Value = serde_json::from_slice(&body).unwrap();
            assert!(detail["data_state"].get("audio").is_none(), "{stream}");
            let message = detail["chunks"][0]
                .as_object_mut()
                .unwrap()
                .remove("message")
                .unwrap();
            assert_eq!(message["author"], "Human");
            assert!(message.get("is_owner").is_none());
            assert!(message["sent_at"].is_null());
            assert_eq!(
                message["blocks"],
                json!([{"kind":"paragraph","start":0,"end":13}])
            );
            assert_eq!(
                message["turn_id"],
                solstone_core_format::content::conversation::turn_id(
                    "conversation_transcript.jsonl",
                    0,
                    "Can you help?"
                )
            );
            assert_eq!(
                detail["chunks"],
                json!([
                    {"type":"transcript","time":(source == "chatgpt").then_some("10:13:05"),"timestamp":(source == "chatgpt").then_some(1785492785000_i64),"speaker":"Human","text":"Can you help?"}
                ]),
                "{stream}"
            );
        }
    }

    #[tokio::test]
    async fn conversation_detail_uses_the_turns_own_send_time() {
        let root = TempDir::new().unwrap();
        write(
            root.path(),
            "config/journal.json",
            br#"{"identity":{"timezone":"UTC"}}"#,
        );
        let key = "101300_300";
        let stamp = "2026-07-31T00:00:00Z";
        for (stream, rows, expected) in [
            (
                "import.claude",
                vec![
                    json!({"start":"00:00:00","source_ms":1785492785000_i64,"sent_at":stamp,"text":"Midnight"}),
                    json!({"start":"00:00:01","source_ms":1785492785000_i64,"sent_at":null,"text":"Thread time only"}),
                    json!({"start":"00:00:02","source_ms":1785492785000_i64,"sent_at":"invalid","text":"Damaged send time"}),
                ],
                vec![Some("00:00:00"), None, None],
            ),
            (
                "import.text",
                vec![
                    json!({"start":"00:00:00","source":"import","text":"First cue"}),
                    json!({"start":"00:00:05","source":"import","text":"Next cue"}),
                ],
                vec![Some("10:13:00"), Some("10:13:05")],
            ),
            (
                "import.gemini",
                vec![
                    json!({"start":"00:00:05","source_ms":1785492785000_i64,"text":"Prompt"}),
                    json!({"start":"00:00:05","source_ms":1785492785000_i64,"text":"Reply"}),
                ],
                vec![None, None],
            ),
        ] {
            let data = std::iter::once(json!({"imported":{"id":"fixture"}}))
                .chain(rows)
                .map(|row| row.to_string())
                .collect::<Vec<_>>()
                .join("\n");
            segment(
                root.path(),
                DAY,
                stream,
                key,
                &[("conversation_transcript.jsonl", data.as_bytes())],
            );
            let (status, _, bytes) = response(
                app(root.path()),
                &format!("/app/transcripts/api/segment/{DAY}/{stream}/{key}"),
            )
            .await;
            assert_eq!(status, StatusCode::OK);
            let value: Value = serde_json::from_slice(&bytes).unwrap();
            let chunks = value["chunks"].as_array().unwrap();
            assert_eq!(chunks.len(), expected.len());
            for (chunk, time) in chunks.iter().zip(expected) {
                assert_eq!(chunk["type"], "transcript");
                assert_eq!(chunk["time"].as_str(), time);
                let expected_ms = time.map(|clock| {
                    format!("2026-07-31T{clock}Z")
                        .parse::<jiff::Timestamp>()
                        .unwrap()
                        .as_millisecond()
                });
                assert_eq!(chunk["timestamp"].as_i64(), expected_ms);
            }
        }
    }

    #[tokio::test]
    async fn legacy_ai_filenames_expose_messages_without_a_recording() {
        let root = TempDir::new().unwrap();
        config(root.path());
        for source in ["chatgpt", "claude", "gemini"] {
            let stream = format!("import.{source}");
            let key = "101300_300";
            segment(
                root.path(),
                DAY,
                &stream,
                key,
                &[(
                    "imported_audio.jsonl",
                    br#"
{"imported":{"id":"example"}}
{"start":"00:00:05","speaker":"Human","text":"Can you help?"}
"#,
                )],
            );
            let (status, _, body) = response(
                app(root.path()),
                &format!("/app/transcripts/api/segment/{DAY}/{stream}/{key}"),
            )
            .await;
            assert_eq!(status, StatusCode::OK);
            let detail: Value = serde_json::from_slice(&body).unwrap();
            assert_eq!(detail["chunks"].as_array().unwrap().len(), 1, "{stream}");
            assert_eq!(detail["chunks"][0]["type"], "transcript", "{stream}");
            assert_eq!(detail["chunks"][0]["text"], "Can you help?", "{stream}");
            assert_eq!(
                detail["chunks"][0]["message"]["file"],
                "imported_audio.jsonl"
            );
            assert!(detail["chunks"][0].get("speaker_actionable").is_none());
        }
    }

    #[test]
    fn segment_ending_at_slot_boundary_does_not_attach_to_next_range() {
        let segment = TranscriptSegment {
            key: "070000_900".into(),
            stream: "field".into(),
            stream_layout: "named",
            start: "07:00".into(),
            end: "07:15".into(),
            types: vec!["audio".into()],
            data_state: BTreeMap::from([("audio".into(), "pending".into())]),
            think: None,
            item: None,
            conversation_items: Vec::new(),
            processing_reason_code: BTreeMap::new(),
            folder: None,
            transaction_timing: None,
            social_item: None,
        };

        let ranges = attach_visible_streams_to_ranges(
            &[
                ("07:00".into(), "07:15".into()),
                ("07:15".into(), "07:30".into()),
            ],
            &[segment],
            "audio",
        );

        assert_eq!(
            serde_json::to_value(ranges).unwrap(),
            json!([{
                "start": "07:00",
                "end": "07:15",
                "streams": ["field"],
                "state": "pending",
                "think": null,
            }])
        );
    }

    #[tokio::test]
    async fn audio_that_runs_to_midnight_keeps_its_range() {
        let root = TempDir::new().expect("journal");
        config(root.path());
        for key in ["093000_300", "120000_300", "235000_300"] {
            segment(
                root.path(),
                DAY,
                "watch",
                key,
                &[("audio.jsonl", b"{}\n{\"start\":0}\n")],
            );
        }
        segment(
            root.path(),
            DAY,
            "watch",
            "001000_300",
            &[("audio.jsonl", b"{}\n{\"start\":0}\n")],
        );

        let (status, _, body) =
            response(app(root.path()), "/app/transcripts/api/day/20260731").await;

        assert_eq!(status, StatusCode::OK);
        let day = serde_json::from_slice::<Value>(&body).unwrap();
        let ranges = day["audio"]
            .as_array()
            .unwrap()
            .iter()
            .map(|range| {
                (
                    range["start"].as_str().unwrap().to_owned(),
                    range["end"].as_str().unwrap().to_owned(),
                    range["streams"].clone(),
                )
            })
            .collect::<Vec<_>>();
        assert_eq!(
            ranges,
            [
                ("00:00".into(), "00:15".into(), json!(["watch"])),
                ("09:30".into(), "09:45".into(), json!(["watch"])),
                ("12:00".into(), "12:15".into(), json!(["watch"])),
                ("23:45".into(), "24:00".into(), json!(["watch"])),
            ]
        );
    }

    #[tokio::test]
    async fn short_audio_is_visible_while_zero_duration_audio_is_not() {
        let root = TempDir::new().expect("journal");
        config(root.path());
        segment(
            root.path(),
            DAY,
            "import.audio",
            "070000_17",
            &[("audio.jsonl", b"{}\n"), ("audio.flac", b"recording")],
        );
        segment(
            root.path(),
            DAY,
            "import.audio",
            "073000_0",
            &[("audio.jsonl", b"{}\n"), ("audio.flac", b"recording")],
        );

        let (status, _, body) =
            response(app(root.path()), "/app/transcripts/api/ranges/20260731").await;

        assert_eq!(status, StatusCode::OK);
        let ranges = serde_json::from_slice::<Value>(&body).unwrap();
        assert_eq!(
            ranges["audio"],
            json!([{
                "start": "07:00",
                "end": "07:15",
                "streams": ["import.audio"],
                "state": "pending",
                "think": null,
            }])
        );
    }

    #[tokio::test]
    async fn live_endpoints_have_exact_shapes_and_combined_payload_matches() {
        let root = root();
        let app = app(root.path());
        let (_, _, ranges) = response(app.clone(), "/app/transcripts/api/ranges/20260731").await;
        let (_, _, segments) =
            response(app.clone(), "/app/transcripts/api/segments/20260731").await;
        let (_, _, day) = response(app, "/app/transcripts/api/day/20260731").await;
        let ranges: Value = serde_json::from_slice(&ranges).unwrap();
        let segments: Value = serde_json::from_slice(&segments).unwrap();
        let day: Value = serde_json::from_slice(&day).unwrap();
        assert_eq!(
            ranges
                .as_object()
                .unwrap()
                .keys()
                .cloned()
                .collect::<BTreeSet<_>>(),
            BTreeSet::from(["audio".into(), "screen".into()])
        );
        assert_eq!(
            segments
                .as_object()
                .unwrap()
                .keys()
                .cloned()
                .collect::<BTreeSet<_>>(),
            BTreeSet::from(["segments".into()])
        );
        assert_eq!(
            day.as_object()
                .unwrap()
                .keys()
                .cloned()
                .collect::<BTreeSet<_>>(),
            BTreeSet::from(["audio".into(), "screen".into(), "segments".into()])
        );
        assert_eq!(day["audio"], ranges["audio"]);
        assert_eq!(day["screen"], ranges["screen"]);
        assert_eq!(day["segments"], segments["segments"]);
    }

    #[tokio::test]
    async fn stats_cache_wins_and_month_validation_is_exact() {
        let root = root();
        let cache = json!({"schema_version": solstone_core_journal_stats_cli::SCHEMA_VERSION, "stats": {"transcript_sessions":0,"transcript_segments":0,"transcript_duration":0.0,"transcript_ranges":40,"percept_sessions":0,"percept_frames":0,"percept_duration":0.0,"percept_ranges":2,"browser_segments":1,"pending_segments":0,"segments_pending_think":0,"outputs_processed":0,"outputs_pending":0,"day_bytes":0}, "agent_data":{},"facet_data":{},"heatmap_data":{"weekday":0,"hours":{}}});
        let path = root.path().join("chronicle/20260731/stats.json");
        fs::write(&path, serde_json::to_vec(&cache).unwrap()).unwrap();
        filetime::set_file_mtime(
            &path,
            filetime::FileTime::from_system_time(UNIX_EPOCH + Duration::from_secs(4_102_444_800)),
        )
        .unwrap();

        let walk = crate::calendar::counts_by_walk(root.path(), Timestamp::now()).unwrap();
        assert_eq!(walk[DAY], 43);

        let path_aside = root.path().join("chronicle/20260731/stats.json.aside");
        fs::rename(&path, &path_aside).unwrap();
        let file_count =
            crate::calendar::day_range_count(root.path(), DAY, Timestamp::now()).unwrap();
        fs::rename(&path_aside, &path).unwrap();

        let app = app(root.path());
        let (_, _, cached) = response(app.clone(), "/app/transcripts/api/stats/202607").await;
        let (_, _, uncached) = response(app.clone(), "/app/transcripts/api/stats/202608").await;
        assert_eq!(
            serde_json::from_slice::<Value>(&cached).unwrap()[DAY],
            file_count
        );
        assert_eq!(
            serde_json::from_slice::<Value>(&uncached).unwrap()["20260801"],
            1
        );
        let (_, _, index) = response(app.clone(), "/app/transcripts/api/index").await;
        let index: Value = serde_json::from_slice(&index).unwrap();
        assert_eq!(index["months"]["202607"], file_count);
        let (status, _, impossible) =
            response(app.clone(), "/app/transcripts/api/stats/999999").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(impossible, b"{}");
        let (status, _, invalid) = response(app, "/app/transcripts/api/stats/nope").await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(
            serde_json::from_slice::<Value>(&invalid).unwrap()["reason_code"],
            "invalid_month"
        );

        let bounded = root.path().join("chronicle/20260731");
        let before = bounded_input_mtime(&bounded).unwrap();
        let unrelated = bounded.join("unrelated.txt");
        fs::write(&unrelated, b"not a cache input").unwrap();
        filetime::set_file_mtime(
            &unrelated,
            filetime::FileTime::from_system_time(UNIX_EPOCH + Duration::from_secs(4_102_444_860)),
        )
        .unwrap();
        assert_eq!(bounded_input_mtime(&bounded).unwrap(), before);
    }

    #[tokio::test]
    async fn shell_routes_and_partial_conversion_match_the_contract() {
        let root = root();
        let app = app(root.path());
        let (status, headers, _) = response(app.clone(), "/app/memories/workspace").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(headers[header::CONTENT_TYPE], "text/html; charset=utf-8");
        assert_eq!(
            response(app.clone(), "/app/memories/20260731").await.0,
            StatusCode::OK
        );
        let (status, _, body) = response(app.clone(), "/app/memories/notaday").await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(
            serde_json::from_slice::<Value>(&body).unwrap(),
            json!({"error":"that day couldn't be used.","reason_code":"invalid_day","detail":"Day not found"})
        );
        let full = solstone_core_convey_shell::router(root.path().to_path_buf());
        for path in [
            "/app/transcripts/api/segment/notaday/field/090000_300",
            "/app/transcripts/api/read/notaday",
            "/app/transcripts/api/serve_file/notaday/field/mic_audio.flac",
        ] {
            let (status, _, body) = response(full.clone(), path).await;
            assert_eq!(status, StatusCode::NOT_FOUND);
            assert_eq!(
                serde_json::from_slice::<Value>(&body).unwrap()["reason_code"],
                "invalid_day"
            );
        }
        let response = full
            .oneshot(
                Request::post("/app/transcripts/api/segment/20260731/field/090000_300/reprocess")
                    .body(Body::from(r#"{"modality":"audio"}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        assert_eq!(
            serde_json::from_slice::<Value>(&body).unwrap()["reason_code"],
            "raw_media_not_available"
        );
    }

    #[tokio::test]
    async fn session_gate_covers_all_three_config_phases_on_index() {
        let unestablished = TempDir::new().unwrap();
        let (status, headers, _) = response(
            solstone_core_convey_shell::router(unestablished.path().to_path_buf()),
            "/app/transcripts/api/index",
        )
        .await;
        assert_eq!(status, StatusCode::FOUND);
        assert_eq!(headers[header::LOCATION], "/init");

        let established = root();
        assert_eq!(
            response(
                solstone_core_convey_shell::router(established.path().to_path_buf()),
                "/app/transcripts/api/index",
            )
            .await
            .0,
            StatusCode::OK
        );

        let corrupt = TempDir::new().unwrap();
        write(corrupt.path(), "config/journal.json", b"{");
        assert_eq!(
            response(
                solstone_core_convey_shell::router(corrupt.path().to_path_buf()),
                "/app/transcripts/api/index",
            )
            .await
            .0,
            StatusCode::INTERNAL_SERVER_ERROR
        );
    }

    #[tokio::test]
    async fn the_old_pages_lead_to_the_same_place_in_memories() {
        let root = root();
        let writable = app(root.path());
        let read_only = solstone_core_convey_shell::read_only_router(
            root.path().to_path_buf(),
            Some("2026-08-01T12:00:00Z".parse().unwrap()),
            vec![],
        );
        let host = BTreeMap::from([("host".to_owned(), "localhost".to_owned())]);
        let get = |app: axum::Router, path: &'static str| {
            let host = host.clone();
            async move { request(app, Method::GET, path, &host).await }
        };
        for app in [writable, read_only] {
            for (from, to) in [
                ("/app/transcripts/", "/app/memories/"),
                (
                    "/app/transcripts/?show=messages",
                    "/app/memories/?show=messages",
                ),
                ("/app/transcripts/20260731", "/app/memories/20260731"),
                (
                    "/app/transcripts/20260731?stream=field&item=a%20b",
                    "/app/memories/20260731?stream=field&item=a%20b",
                ),
                ("/app/transcripts", "/app/memories/"),
            ] {
                let (status, headers, _) = get(app.clone(), from).await;
                assert_eq!(status, StatusCode::TEMPORARY_REDIRECT, "{from}");
                assert_eq!(headers[header::LOCATION], to, "{from}");
            }
            for path in ["/app/transcripts/notaday", "/app/memories/notaday"] {
                assert_eq!(get(app.clone(), path).await.0, StatusCode::NOT_FOUND);
            }
            for path in [
                "/app/memories/workspace",
                "/app/transcripts/workspace",
                "/app/transcripts/static/transcripts.js",
                "/app/transcripts/api/index",
            ] {
                assert_eq!(get(app.clone(), path).await.0, StatusCode::OK, "{path}");
            }
        }
    }

    #[tokio::test]
    async fn the_root_opens_the_page_without_walking_the_journal() {
        let root = root();
        let (status, headers, _) = response(app(root.path()), "/app/memories/").await;
        assert_eq!(status, StatusCode::OK);
        assert!(headers.get(header::LOCATION).is_none());
    }

    #[tokio::test]
    async fn open_day_picks_the_newest_day_with_segments() {
        let root = root();
        segment(
            root.path(),
            "20260802",
            "import.notes",
            "090000_60",
            &[("imported.md", b"newest markdown")],
        );
        segment(
            root.path(),
            "20260803",
            "phone",
            "130000_60",
            &[("location.jsonl", b"{\"lat\":39.7,\"lon\":-105.0}\n")],
        );
        let memories = "/app/transcripts/api/open-day?view=memories";
        let (status, _, body) = response(app(root.path()), memories).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(
            serde_json::from_slice::<Value>(&body).unwrap(),
            json!({ "day": "20260803" })
        );
        let (status, _, body) = response(app(root.path()), "/app/transcripts/api/open-day").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(
            serde_json::from_slice::<Value>(&body).unwrap(),
            json!({ "day": "20260802" })
        );
    }

    #[test]
    fn an_empty_journal_opens_on_today_by_the_journals_clock() {
        let root = TempDir::new().unwrap();
        write(
            root.path(),
            "config/journal.json",
            br#"{"identity":{"timezone":"America/Denver"}}"#,
        );
        // Past midnight in UTC, still the evening before in Denver.
        let now = "2026-08-02T03:00:00Z".parse::<Timestamp>().unwrap();
        assert_eq!(
            crate::shell::open_day_from_journal(root.path(), now, false).unwrap(),
            "20260801"
        );
    }
}

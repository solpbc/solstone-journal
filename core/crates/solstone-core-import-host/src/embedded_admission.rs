// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! One real calendar import through the embedded HTTP route.
//!
//! The route does not admit an attempt. `call::start` does, once, and the
//! joined handle is the completion signal. A second journal that admits first
//! is refused by that same callable.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, Weak};
use std::time::{Duration, Instant};

use axum::body::Body;
use axum::http::{Request, StatusCode};
use serde_json::{Value, json};
use solstone_core_generate::{ClientError, GenerateRequest, GenerateResponse};
use solstone_core_import::cli_render::CliRun;
use solstone_core_import::{AttemptState, WorkStop, get_attempt_facts, read_import_metadata};
use solstone_core_import_web::{
    CapturedImport, ImportAdmission, ImportRouteRequest, ImportRouteSlot, RetainedImportRoute,
    mobile_import_contract, routes_with_embedded,
};
use solstone_core_journal_config::work_priority::WorkPriority;
use tower::ServiceExt;

use crate::call::{self, ImportSeams};

const ID: &str = "20261011_120000";
const CALENDAR: &[u8] = b"BEGIN:VCALENDAR\nBEGIN:VEVENT\nUID:1\nDTSTART:20260101T120000Z\nSUMMARY:Test\nEND:VEVENT\nEND:VCALENDAR\n";
const ALREADY_RUNNING: &str = "another import of this file is already running";

struct IdleText;

impl solstone_core_import::text::WireClient for IdleText {
    fn execute(&self, _request: &GenerateRequest) -> Result<GenerateResponse, ClientError> {
        Ok(GenerateResponse::Cancelled)
    }
}

fn idle_seams(journal: &Path) -> ImportSeams {
    ImportSeams {
        text: Box::new(IdleText),
        image: Box::new(solstone_core_import_sources::NullWireClient),
        model: Box::new(solstone_core_import_sources::NullDocumentModelClient),
        pdf: Box::new(solstone_core_import_sources::NullPdfWorker),
        reindex: Box::new(crate::registry::IndexScan {
            journal: journal.to_path_buf(),
        }),
    }
}

struct LiveRoute {
    journal: PathBuf,
    me: Mutex<Weak<LiveRoute>>,
    outcome: Arc<(Mutex<Option<CliRun>>, Condvar)>,
    argv: Mutex<Vec<String>>,
    previews: Mutex<Vec<CliRun>>,
}

struct LiveCaptured {
    route: Arc<LiveRoute>,
    request: ImportRouteRequest,
}

impl LiveRoute {
    fn new(journal: PathBuf) -> Arc<Self> {
        let route = Arc::new(Self {
            journal,
            me: Mutex::new(Weak::new()),
            outcome: Arc::new((Mutex::new(None), Condvar::new())),
            argv: Mutex::new(Vec::new()),
            previews: Mutex::new(Vec::new()),
        });
        *route.me.lock().unwrap() = Arc::downgrade(&route);
        route
    }

    fn arc(&self) -> Arc<Self> {
        self.me.lock().unwrap().upgrade().unwrap()
    }

    fn wait_run(&self) -> CliRun {
        let (slot, notify) = &*self.outcome;
        let deadline = Instant::now() + Duration::from_secs(30);
        let mut guard = slot.lock().unwrap();
        loop {
            if let Some(run) = guard.take() {
                return run;
            }
            let now = Instant::now();
            if now >= deadline {
                panic!("embedded import did not finish");
            }
            let (next, _) = notify
                .wait_timeout(guard, deadline.saturating_duration_since(now))
                .unwrap();
            guard = next;
        }
    }
}

impl CapturedImport for LiveCaptured {
    fn preview(&self) -> Result<CliRun, String> {
        let seams = idle_seams(&self.route.journal);
        let run = call::preview(&self.request.args, &self.route.journal, &seams);
        self.route.previews.lock().unwrap().push(CliRun {
            stdout: run.stdout.clone(),
            stderr: run.stderr.clone(),
            exit_code: run.exit_code,
        });
        Ok(run)
    }

    fn run(&self) -> Result<CliRun, String> {
        let args = self.request.args.clone();
        *self.route.argv.lock().unwrap() = args.clone();
        let run = match call::start(
            args,
            self.route.journal.clone(),
            idle_seams(&self.route.journal),
            self.request.stop.clone(),
        ) {
            Ok(handle) => handle.join().0,
            Err(error) => CliRun {
                stdout: String::new(),
                stderr: error.to_string(),
                exit_code: 1,
            },
        };
        let stored = CliRun {
            stdout: run.stdout.clone(),
            stderr: run.stderr.clone(),
            exit_code: run.exit_code,
        };
        let (slot, notify) = &*self.route.outcome;
        *slot.lock().unwrap() = Some(stored);
        notify.notify_all();
        Ok(run)
    }
}

struct LiveAdmission {
    route: Arc<LiveRoute>,
    stop: WorkStop,
    priority: WorkPriority,
}

impl ImportAdmission for LiveAdmission {
    fn checkpoint(&self) -> Result<(), String> {
        if self.stop.is_requested() {
            Err("import stopped".to_owned())
        } else {
            Ok(())
        }
    }

    fn bind(self: Arc<Self>, args: Vec<String>) -> Result<Arc<dyn CapturedImport>, String> {
        Ok(Arc::new(LiveCaptured {
            route: Arc::clone(&self.route),
            request: ImportRouteRequest {
                args,
                stop: self.stop.clone(),
                priority: self.priority,
            },
        }))
    }
}

impl RetainedImportRoute for LiveRoute {
    fn prepare(
        &self,
        stop: WorkStop,
        priority: WorkPriority,
    ) -> Result<Arc<dyn ImportAdmission>, String> {
        Ok(Arc::new(LiveAdmission {
            route: self.arc(),
            stop,
            priority,
        }))
    }
}

fn stage(root: &Path) -> (Value, PathBuf) {
    let directory = root.join("imports").join(ID);
    std::fs::create_dir_all(&directory).unwrap();
    let source = directory.join("calendar.ics");
    std::fs::write(&source, CALENDAR).unwrap();
    let hash = solstone_core_import::hash_source(&source).unwrap();
    let mut metadata = json!({
        "import_id": ID,
        "source_timestamp": ID,
        "file_path": source,
        "source_hint": "ics",
        "source_hash": hash.as_str(),
    });
    solstone_core_import::saved_start::initialize_saved_start(
        metadata.as_object_mut().unwrap(),
        ID,
    )
    .unwrap();
    solstone_core_import::write_import_metadata(root, ID, metadata.as_object().unwrap()).unwrap();
    (
        json!({"path": source, "timestamp": ID, "import_id": ID}),
        source,
    )
}

fn post_json(uri: &str, body: &Value) -> Request<Body> {
    Request::post(uri)
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_vec(body).unwrap()))
        .unwrap()
}

async fn json_body(response: axum::response::Response) -> Value {
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    serde_json::from_slice(&bytes).unwrap()
}

fn control_argv(recorded: &[String], media: &Path) -> Vec<String> {
    let mut args = vec![media.display().to_string()];
    let mut skip_value = false;
    for arg in recorded.iter().skip(1) {
        if skip_value {
            skip_value = false;
            continue;
        }
        if arg == "--preview-token" || arg == "--snapshot-digest" {
            skip_value = true;
            continue;
        }
        args.push(arg.clone());
    }
    args
}

#[tokio::test]
async fn embedded_ics_start_admits_once_and_pre_admission_is_refused() {
    let root = tempfile::tempdir().unwrap();
    let (data, _) = stage(root.path());
    let route = LiveRoute::new(root.path().to_path_buf());
    let slot = Arc::new(ImportRouteSlot::new());
    slot.install(route.clone()).unwrap();
    let app = routes_with_embedded(root.path().to_path_buf(), slot.clone());

    let preview = app
        .clone()
        .oneshot(post_json("/app/import/api/preview", &data))
        .await
        .unwrap();
    assert_eq!(preview.status(), StatusCode::OK);
    let previewed = json_body(preview).await;
    let (preview_exit, preview_stdout, preview_stderr) = {
        let previews = route.previews.lock().unwrap();
        let run = previews.first().unwrap();
        (run.exit_code, run.stdout.clone(), run.stderr.clone())
    };
    assert_eq!(preview_exit, 0, "{preview_stdout}{preview_stderr}");
    let size: Value = serde_json::from_str(preview_stdout.trim()).unwrap();
    assert_eq!(size["schema"], "solstone.import.size.v1");
    assert!(get_attempt_facts(&read_import_metadata(root.path(), ID).unwrap()).is_none());
    let mut start_body = data;
    start_body["preview_token"] = previewed["preview_token"].clone();
    let started = app
        .oneshot(post_json(mobile_import_contract::START_PATH, &start_body))
        .await
        .unwrap();
    assert_eq!(started.status(), StatusCode::OK);
    let run = route.wait_run();
    assert_eq!(run.exit_code, 0, "{}{}", run.stdout, run.stderr);
    assert!(!run.stdout.contains(ALREADY_RUNNING));
    assert!(!run.stderr.contains(ALREADY_RUNNING));
    let metadata = read_import_metadata(root.path(), ID).unwrap();
    let facts = get_attempt_facts(&metadata).unwrap();
    assert_eq!(facts.generation, 1);
    assert_eq!(facts.state, AttemptState::Completed);
    let recorded = route.argv.lock().unwrap().clone();
    assert!(!recorded.iter().any(|arg| arg == "solstone"
        || arg == "journal"
        || arg == "importer"
        || arg == "--dry-run"));
    assert!(recorded.iter().any(|arg| arg == ID));
    assert!(
        recorded
            .windows(2)
            .any(|pair| pair[0] == "--source" && pair[1] == "ics")
    );
    let digest = read_import_metadata(root.path(), ID).unwrap()["preview"]["digest"]
        .as_str()
        .unwrap()
        .to_owned();
    let token = previewed["preview_token"].as_str().unwrap();
    assert!(
        recorded
            .windows(2)
            .any(|pair| pair[0] == "--snapshot-digest" && pair[1] == digest)
    );
    assert!(
        recorded
            .windows(2)
            .any(|pair| pair[0] == "--preview-token" && pair[1] == token)
    );
    slot.retire().expect("checked import retirement");

    let other = tempfile::tempdir().unwrap();
    let (_, source) = stage(other.path());
    solstone_core_import::admit_running_attempt(other.path(), ID, 1, Some("ics")).unwrap();
    let refused = call::start(
        control_argv(&recorded, &source),
        other.path().to_path_buf(),
        idle_seams(other.path()),
        WorkStop::new(),
    )
    .unwrap()
    .join()
    .0;
    assert_eq!(refused.exit_code, 1);
    assert!(
        refused.stderr.contains(ALREADY_RUNNING) || refused.stdout.contains(ALREADY_RUNNING),
        "{}{}",
        refused.stdout,
        refused.stderr
    );
}

#[tokio::test]
async fn consumed_saved_custody_follows_the_existing_owner_date_relocation() {
    let root = tempfile::tempdir().unwrap();
    let (mut data, source) = stage(root.path());
    let original = std::fs::read(&source).unwrap();
    let mut metadata = read_import_metadata(root.path(), ID).unwrap();
    metadata.insert("setting".into(), json!("planning"));
    solstone_core_import::write_import_metadata(root.path(), ID, &metadata).unwrap();
    data["setting"] = json!("planning");
    let selected = "20261012_090000";
    data["timestamp"] = json!(selected);
    let route = LiveRoute::new(root.path().to_path_buf());
    let slot = Arc::new(ImportRouteSlot::new());
    slot.install(route.clone()).unwrap();
    let app = routes_with_embedded(root.path().to_path_buf(), slot.clone());
    let preview = json_body(
        app.clone()
            .oneshot(post_json("/app/import/api/preview", &data))
            .await
            .unwrap(),
    )
    .await;
    data["preview_token"] = preview["preview_token"].clone();
    let started = app
        .oneshot(post_json(mobile_import_contract::START_PATH, &data))
        .await
        .unwrap();
    assert_eq!(started.status(), StatusCode::OK);
    let run = route.wait_run();
    assert_eq!(
        run.exit_code,
        0,
        "{}{}; root={:?}; original={:?}; selected_metadata={:?}; original_metadata={:?}; argv={:?}",
        run.stdout,
        run.stderr,
        root.path(),
        source,
        read_import_metadata(root.path(), selected),
        read_import_metadata(root.path(), ID),
        route.argv.lock().unwrap()
    );
    let metadata = read_import_metadata(root.path(), selected).unwrap();
    assert_eq!(metadata["setting"], "planning");
    assert_eq!(
        std::fs::read(metadata["file_path"].as_str().unwrap()).unwrap(),
        original
    );
    assert_eq!(
        solstone_core_import::saved_start::saved_start_state(&metadata, selected),
        solstone_core_import::saved_start::SavedStartState::Consumed
    );
    assert_eq!(get_attempt_facts(&metadata).unwrap().generation, 1);
    assert!(!root.path().join("imports").join(ID).exists());
    slot.retire().unwrap();
}

#[tokio::test]
async fn consumed_local_pointer_custody_follows_existing_owner_date() {
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("owner-calendar.ics");
    std::fs::write(&source, CALENDAR).unwrap();
    let route = LiveRoute::new(root.path().to_path_buf());
    let slot = Arc::new(ImportRouteSlot::new());
    slot.install(route.clone()).unwrap();
    let app = routes_with_embedded(root.path().to_path_buf(), slot.clone());
    let saved = app
        .clone()
        .oneshot(post_json(
            "/app/import/api/save-path",
            &json!({"path":source,"client_item_id":"pointer-owner-date"}),
        ))
        .await
        .unwrap();
    assert_eq!(saved.status(), StatusCode::OK);
    let saved = json_body(saved).await;
    let id = saved["timestamp"].as_str().unwrap().to_owned();
    let selected = "20261012_090000";
    assert_ne!(id, selected);
    let mut data = json!({
        "path":source,"import_id":id,"timestamp":selected,"timestamp_override":true
    });
    let preview = app
        .clone()
        .oneshot(post_json("/app/import/api/preview", &data))
        .await
        .unwrap();
    assert_eq!(preview.status(), StatusCode::OK);
    data["preview_token"] = json_body(preview).await["preview_token"].clone();
    let started = app
        .oneshot(post_json(mobile_import_contract::START_PATH, &data))
        .await
        .unwrap();
    assert_eq!(started.status(), StatusCode::OK);
    let run = route.wait_run();
    assert_eq!(run.exit_code, 0, "{}{}", run.stdout, run.stderr);
    let metadata = read_import_metadata(root.path(), selected).unwrap();
    assert_eq!(metadata["file_path"], source.display().to_string());
    assert_eq!(std::fs::read(&source).unwrap(), CALENDAR);
    assert_eq!(
        solstone_core_import::saved_start::saved_start_state(&metadata, selected),
        solstone_core_import::saved_start::SavedStartState::Consumed
    );
    assert_eq!(get_attempt_facts(&metadata).unwrap().generation, 1);
    assert!(!root.path().join("imports").join(id).exists());
    slot.retire().unwrap();
}

#[tokio::test]
async fn newly_saved_original_custody_follows_owner_date() {
    let root = tempfile::tempdir().unwrap();
    let route = LiveRoute::new(root.path().to_path_buf());
    let slot = Arc::new(ImportRouteSlot::new());
    slot.install(route.clone()).unwrap();
    let app = routes_with_embedded(root.path().to_path_buf(), slot.clone());
    let boundary = "saved-original-owner-date";
    let body = format!(
        "--{boundary}\r\nContent-Disposition: form-data; name=\"client_item_id\"\r\n\r\nnew-original-owner-date\r\n--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"calendar.ics\"\r\nContent-Type: text/calendar\r\n\r\n{}\r\n--{boundary}--\r\n",
        std::str::from_utf8(CALENDAR).unwrap()
    );
    let saved = app
        .clone()
        .oneshot(
            Request::post(mobile_import_contract::SAVE_PATH)
                .header(
                    "content-type",
                    format!("multipart/form-data; boundary={boundary}"),
                )
                .body(Body::from(body))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(saved.status(), StatusCode::OK);
    let saved = json_body(saved).await;
    let id = saved["timestamp"].as_str().unwrap();
    let path = saved["path"].as_str().unwrap();
    let before = read_import_metadata(root.path(), id).unwrap();
    assert_eq!(
        solstone_core_import::saved_start::saved_start_state(&before, id),
        solstone_core_import::saved_start::SavedStartState::Eligible
    );
    let selected = "20261012_090000";
    assert_ne!(id, selected);
    let mut data = json!({
        "path": path, "import_id": id, "timestamp": selected,
        "timestamp_override": true, "first_start_only": true
    });
    let preview = app
        .clone()
        .oneshot(post_json("/app/import/api/preview", &data))
        .await
        .unwrap();
    assert_eq!(preview.status(), StatusCode::OK);
    data["preview_token"] = json_body(preview).await["preview_token"].clone();
    let started = app
        .oneshot(post_json(mobile_import_contract::START_PATH, &data))
        .await
        .unwrap();
    assert_eq!(started.status(), StatusCode::OK);
    let run = route.wait_run();
    assert_eq!(
        run.exit_code,
        0,
        "{}{}; saved={saved:?}; final={:?}",
        run.stdout,
        run.stderr,
        read_import_metadata(root.path(), selected)
    );
    let metadata = read_import_metadata(root.path(), selected).unwrap();
    assert_eq!(metadata["source_hash"], before["source_hash"]);
    assert_eq!(metadata["file_size"], before["file_size"]);
    assert_eq!(
        std::fs::read(metadata["file_path"].as_str().unwrap()).unwrap(),
        CALENDAR
    );
    assert_eq!(
        solstone_core_import::saved_start::saved_start_state(&metadata, selected),
        solstone_core_import::saved_start::SavedStartState::Consumed
    );
    assert_eq!(get_attempt_facts(&metadata).unwrap().generation, 1);
    assert!(!root.path().join("imports").join(id).exists());
    slot.retire().unwrap();
}

#[tokio::test]
async fn import_page_and_native_host_refuse_non_exports_and_admit_known_structured_exports() {
    let root = tempfile::tempdir().unwrap();
    let route = LiveRoute::new(root.path().to_path_buf());
    let slot = Arc::new(ImportRouteSlot::new());
    slot.install(route.clone()).unwrap();
    let app = routes_with_embedded(root.path().to_path_buf(), slot.clone());

    let expected_detail = "could not tell what kind of export this is; name it with --source, for example --source chatgpt\n";
    let non_exports = [
        (
            "config.json",
            "application/json",
            r#"{"host":"127.0.0.1","port":8080}"#,
        ),
        ("table.csv", "text/csv", "item,qty,price\nbolts,12,3.50\n"),
        (
            "table.tsv",
            "text/tab-separated-values",
            "item\tqty\tprice\nbolts\t12\t3.50\n",
        ),
        (
            "page.html",
            "text/html",
            "<!DOCTYPE html><html><head><title>Weather</title></head><body><p>Clear.</p></body></html>",
        ),
    ];

    for (idx, (filename, mime, content)) in non_exports.iter().enumerate() {
        let boundary = format!("refuse-structured-{idx}");
        let body = format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"client_item_id\"\r\n\r\nrefuse-item-{idx}\r\n--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{filename}\"\r\nContent-Type: {mime}\r\n\r\n{content}\r\n--{boundary}--\r\n"
        );
        let saved = app
            .clone()
            .oneshot(
                Request::post(mobile_import_contract::SAVE_PATH)
                    .header(
                        "content-type",
                        format!("multipart/form-data; boundary={boundary}"),
                    )
                    .body(Body::from(body))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(saved.status(), StatusCode::OK, "{filename}");
        let saved = json_body(saved).await;
        assert_eq!(saved["source"], "text", "{filename}");
        let id = saved["timestamp"].as_str().unwrap();
        let path = saved["path"].as_str().unwrap();

        // Import page flow: POST /app/import/api/preview refuses with 400 import_preview_failed.
        let payload = json!({"path": path, "timestamp": id});
        let preview = app
            .clone()
            .oneshot(post_json("/app/import/api/preview", &payload))
            .await
            .unwrap();
        assert_eq!(preview.status(), StatusCode::BAD_REQUEST, "{filename}");
        let preview_body = json_body(preview).await;
        assert_eq!(
            preview_body["reason_code"], "import_preview_failed",
            "{filename}"
        );
        assert_eq!(
            preview_body["error"], "the import could not be prepared.",
            "{filename}"
        );
        assert_eq!(preview_body["detail"], expected_detail, "{filename}");
        assert_eq!(preview_body["kind"], "plan_failed", "{filename}");

        // Native host flow: POST /app/import/api/start without preview_token refuses with 409.
        // A file the document importer reads waits for its owner instead.
        let started = app
            .clone()
            .oneshot(post_json(mobile_import_contract::START_PATH, &payload))
            .await
            .unwrap();
        assert_eq!(started.status(), StatusCode::CONFLICT, "{filename}");
        let start_body = json_body(started).await;
        assert_eq!(
            start_body["reason_code"], "import_preview_required",
            "{filename}"
        );
        if *filename != "config.json" {
            assert_eq!(start_body["kind"], "confirmation_required", "{filename}");
            assert_eq!(start_body["import_id"], id, "{filename}");
            continue;
        }
        assert_eq!(
            start_body["error"], "the import could not be prepared.",
            "{filename}"
        );
        assert_eq!(start_body["detail"], expected_detail, "{filename}");
        assert_eq!(start_body["kind"], "plan_failed", "{filename}");
    }
    assert!(!root.path().join("chronicle").exists());

    // Recognised structured export goes through save -> preview -> start cleanly.
    let telegram_json = r#"{"name":"Harbor","type":"personal_chat","id":1,"messages":[{"id":1,"type":"message","date":"2026-04-01T08:05:00","date_unixtime":"1775030700","from":"Mira","text":"Ready?"},{"id":2,"type":"message","date":"2026-04-01T08:06:00","date_unixtime":"1775030760","from":"Theo","text":"Yes."}]}"#;
    let boundary = "admit-telegram-json";
    let body = format!(
        "--{boundary}\r\nContent-Disposition: form-data; name=\"client_item_id\"\r\n\r\nadmit-telegram-item\r\n--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"result.json\"\r\nContent-Type: application/json\r\n\r\n{telegram_json}\r\n--{boundary}--\r\n"
    );
    let saved = app
        .clone()
        .oneshot(
            Request::post(mobile_import_contract::SAVE_PATH)
                .header(
                    "content-type",
                    format!("multipart/form-data; boundary={boundary}"),
                )
                .body(Body::from(body))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(saved.status(), StatusCode::OK);
    let saved = json_body(saved).await;
    let id = saved["timestamp"].as_str().unwrap();
    let path = saved["path"].as_str().unwrap();
    let selected = "20261012_091500";
    let mut data = json!({
        "path": path,
        "import_id": id,
        "timestamp": selected,
        "timestamp_override": true
    });
    let preview = app
        .clone()
        .oneshot(post_json("/app/import/api/preview", &data))
        .await
        .unwrap();
    assert_eq!(preview.status(), StatusCode::OK);
    let preview_body = json_body(preview).await;
    data["preview_token"] = preview_body["preview_token"].clone();
    let started = app
        .clone()
        .oneshot(post_json(mobile_import_contract::START_PATH, &data))
        .await
        .unwrap();
    assert_eq!(started.status(), StatusCode::OK);
    let run = route.wait_run();
    assert_eq!(run.exit_code, 0, "{}{}", run.stdout, run.stderr);
    let conv = root
        .path()
        .join("chronicle/20261012/import.text/091500_300/conversation_transcript.jsonl");
    assert!(conv.is_file(), "expected {}", conv.display());
    slot.retire().unwrap();
}

fn originals_under(folder: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(folder).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            found.extend(originals_under(&path));
        } else if entry.file_name().to_string_lossy().starts_with("original.") {
            found.push(path);
        }
    }
    found
}

#[tokio::test]
async fn an_unrecognized_table_or_page_waits_until_its_owner_calls_it_a_document() {
    let root = tempfile::tempdir().unwrap();
    let route = LiveRoute::new(root.path().to_path_buf());
    let slot = Arc::new(ImportRouteSlot::new());
    slot.install(route.clone()).unwrap();
    let app = routes_with_embedded(root.path().to_path_buf(), slot.clone());
    let save = |item: &str, filename: &str, content: &str| {
        let body = format!(
            "--sheet\r\nContent-Disposition: form-data; name=\"client_item_id\"\r\n\r\n{item}\r\n--sheet\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{filename}\"\r\n\r\n{content}\r\n--sheet--\r\n"
        );
        let app = app.clone();
        async move {
            let saved = app
                .oneshot(
                    Request::post(mobile_import_contract::SAVE_PATH)
                        .header("content-type", "multipart/form-data; boundary=sheet")
                        .body(Body::from(body))
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(saved.status(), StatusCode::OK);
            json_body(saved).await
        }
    };
    let post = |uri: &'static str, data: Value| {
        let app = app.clone();
        async move {
            let answer = app.oneshot(post_json(uri, &data)).await.unwrap();
            (answer.status(), json_body(answer).await)
        }
    };
    let get = |uri: String| {
        let app = app.clone();
        async move {
            let request = Request::get(uri).body(Body::empty()).unwrap();
            json_body(app.oneshot(request).await.unwrap()).await
        }
    };
    let waiting = || solstone_core_import_web::pending_review_count(root.path(), None);

    // A known conversation export in the same format goes straight in.
    let known = save(
        "known",
        "meeting.csv",
        "Speaker,Start Time,End Time,Sentence\nMira,00:00:01,00:00:02,Ready?\nTheo,00:00:03,00:00:04,Yes.\n",
    )
    .await;
    assert_eq!(known["requires_review"], false, "{known}");
    let known_id = known["timestamp"].as_str().unwrap();
    let detail = get(format!("/app/import/api/{known_id}")).await;
    assert!(detail.get("awaits_document_choice").is_none(), "{detail}");
    let (status, started) = post(
        mobile_import_contract::START_PATH,
        json!({"path": known["path"], "timestamp": known_id}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{started}");
    let run = route.wait_run();
    assert_eq!(run.exit_code, 0, "{}{}", run.stdout, run.stderr);
    assert_eq!(waiting(), 0);

    // Longer than the reader takes in, so its later rows aren't in the document.
    let long = format!(
        "item,note\n{}",
        "cedar pegs,for the shelves\n".repeat(20_000)
    );
    let kept = long.replace("cedar", "maple");
    for (filename, content, keep, upload_stays) in [
        ("SHELVES.CSV", "item,qty\nwalnut boards,12\n", false, false),
        (
            "page.htm",
            "<html><body><p>Cedar pegs.</p></body></html>",
            false,
            false,
        ),
        ("long.csv", long.as_str(), false, true),
        ("kept.csv", kept.as_str(), true, true),
    ] {
        let preference = Request::put("/app/import/api/keep-originals")
            .header("content-type", "application/json")
            .body(Body::from(
                json!({"source": "document", "keep": keep}).to_string(),
            ))
            .unwrap();
        let answer = app.clone().oneshot(preference).await.unwrap();
        assert_eq!(answer.status(), StatusCode::OK);
        let saved = save(filename, filename, content).await;
        assert_eq!(saved["requires_review"], true, "{saved}");
        assert_eq!(saved["source"], "text", "{saved}");
        let id = saved["timestamp"].as_str().unwrap().to_owned();
        let record = root.path().join("imports").join(&id).join("import.json");
        assert_eq!(waiting(), 1, "{filename}");

        // An earlier version left the same copy with nothing to say it waits.
        let mut earlier: Value = serde_json::from_slice(&std::fs::read(&record).unwrap()).unwrap();
        earlier
            .as_object_mut()
            .unwrap()
            .remove("confirmation_required");
        std::fs::write(&record, serde_json::to_vec(&earlier).unwrap()).unwrap();
        assert_eq!(waiting(), 0, "{filename}");
        let again = save(&format!("{filename}-again"), filename, content).await;
        assert_eq!(again["timestamp"], id.as_str(), "{again}");
        assert_eq!(again["requires_review"], true, "{again}");

        let start = json!({"path": saved["path"], "timestamp": id});
        let (status, refused) = post(mobile_import_contract::START_PATH, start.clone()).await;
        assert_eq!(status, StatusCode::CONFLICT, "{refused}");
        assert_eq!(refused["kind"], "confirmation_required", "{refused}");
        assert_eq!(refused["import_id"], id.as_str(), "{refused}");
        assert_eq!(waiting(), 1, "{filename}");
        let list = get("/app/import/api/list?needs_review=1".to_owned()).await;
        assert_eq!(list["imports"][0]["timestamp"], id.as_str(), "{list}");
        let detail = get(format!("/app/import/api/{id}")).await;
        assert_eq!(detail["awaits_document_choice"], true, "{detail}");

        let mut choice = json!({
            "path": saved["path"], "import_id": id,
            "source_hint": "document", "override_source": true
        });
        if keep {
            // A source named without the override ends the wait too.
            choice.as_object_mut().unwrap().remove("override_source");
        }
        let (status, chosen) = post("/app/import/api/meta", choice).await;
        assert_eq!(status, StatusCode::OK, "{chosen}");
        assert_ne!(chosen["requires_review"], true, "{chosen}");
        assert_eq!(waiting(), 0, "{filename}");
        let detail = get(format!("/app/import/api/{id}")).await;
        assert!(detail.get("awaits_document_choice").is_none(), "{detail}");

        let (status, preview) = post("/app/import/api/preview", start.clone()).await;
        assert_eq!(status, StatusCode::OK, "{preview}");
        let mut confirmed = start;
        confirmed["preview_token"] = preview["preview_token"].clone();
        let (status, started) = post(mobile_import_contract::START_PATH, confirmed).await;
        assert_eq!(status, StatusCode::OK, "{started}");
        let run = route.wait_run();
        assert_eq!(run.exit_code, 0, "{}{}", run.stdout, run.stderr);
        let document = get(format!("/app/import/api/{id}/content/document-0")).await;
        assert!(document["item"].is_object(), "{document}");
        // The upload goes once all of it is in the journal; one read in part stays.
        let upload = std::path::Path::new(saved["path"].as_str().unwrap());
        assert_eq!(upload.exists(), upload_stays, "{filename}");
        assert_eq!(
            originals_under(&root.path().join("chronicle"))
                .iter()
                .any(|original| std::fs::read(original).unwrap() == content.as_bytes()),
            keep,
            "{filename}"
        );
    }

    // Nothing in an empty file could come in as a document.
    let empty = save("empty", "empty.csv", "").await;
    assert_eq!(empty["requires_review"], false, "{empty}");
    let (status, refused) = post(
        mobile_import_contract::START_PATH,
        json!({"path": empty["path"], "timestamp": empty["timestamp"]}),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    assert_eq!(refused["kind"], "plan_failed", "{refused}");
    slot.retire().unwrap();
}

#[tokio::test]
async fn attached_note_mobile_receipt_content_and_trash_restore() {
    use solstone_core_removals::{Action, Page, Surface};
    let root = tempfile::tempdir().unwrap();
    let route = LiveRoute::new(root.path().to_path_buf());
    let slot = Arc::new(ImportRouteSlot::new());
    slot.install(route.clone()).unwrap();
    let app = routes_with_embedded(root.path().to_path_buf(), slot.clone());
    let markdown = "# Ink\n\nAbove\n\n![Sketch](Attachments/ink.png)\n\nBelow";
    let png = include_bytes!("../../solstone-core-import/tests/fixtures/creation-photo.png");
    let manifest = json!({"body":"Ink.md","files":[{"path":"Ink.md","size":markdown.len()},
        {"path":"Attachments/ink.png","size":png.len()}]})
    .to_string();
    let mut upload = b"--ink\r\nContent-Disposition: form-data; name=\"client_item_id\"\r\n\r\nmobile-ink\r\n--ink\r\nContent-Disposition: form-data; name=\"file\"; filename=\"Ink.solnote\"\r\nContent-Type: application/octet-stream\r\n\r\nSOLNOTE1".to_vec();
    upload.extend((manifest.len() as u32).to_be_bytes());
    upload.extend(manifest.bytes());
    upload.extend(markdown.bytes());
    upload.extend(png);
    upload.extend(b"\r\n--ink--\r\n");
    let save = || {
        Request::post(mobile_import_contract::SAVE_PATH)
            .header("content-type", "multipart/form-data; boundary=ink")
            .body(Body::from(upload.clone()))
            .unwrap()
    };
    let get = |uri: &str| Request::get(uri).body(Body::empty()).unwrap();
    let saved = json_body(app.clone().oneshot(save()).await.unwrap()).await;
    let id = saved["timestamp"].as_str().unwrap();
    assert_eq!(
        read_import_metadata(root.path(), id).unwrap()["source"],
        "document"
    );
    let replay = json_body(app.clone().oneshot(save()).await.unwrap()).await;
    assert_eq!(replay["timestamp"], id);
    let data = json!({"path": saved["path"], "timestamp": id});
    let started = app
        .clone()
        .oneshot(post_json(mobile_import_contract::START_PATH, &data))
        .await
        .unwrap();
    let status = started.status();
    let started = json_body(started).await;
    assert_eq!(status, StatusCode::OK, "{started}");
    let run = route.wait_run();
    assert_eq!(run.exit_code, 0, "{}{}", run.stdout, run.stderr);
    let meta = read_import_metadata(root.path(), id).unwrap();
    assert_eq!(get_attempt_facts(&meta).unwrap().generation, 1);
    let retry = app
        .clone()
        .oneshot(post_json(mobile_import_contract::START_PATH, &data))
        .await
        .unwrap();
    assert_eq!(retry.status(), StatusCode::OK);
    let retried = json_body(retry).await;
    assert_eq!(retried["import_id"], id);
    assert_eq!(retried["replay"], true, "{retried}");
    assert_eq!(
        get_attempt_facts(&read_import_metadata(root.path(), id).unwrap())
            .unwrap()
            .generation,
        1
    );
    let receipt = json_body(app.clone().oneshot(save()).await.unwrap()).await;
    assert_eq!(receipt["timestamp"], id);
    let detail_uri = format!("/app/import/api/{id}/content/document-0");
    let detail = json_body(app.clone().oneshot(get(&detail_uri)).await.unwrap()).await;
    assert_eq!(detail["item"]["title"], "Ink", "{detail}");
    let seg = &detail["item"]["segments"][0];
    let url = format!(
        "/app/import/api/note-asset/{}/{}/1",
        seg["day"].as_str().unwrap(),
        seg["key"].as_str().unwrap()
    );
    let body = detail["content"][0]["content"].as_str().unwrap();
    assert!(body.contains(&format!("Above\n\n[![Sketch]({url})]({url})\n\nBelow")));
    let image = app.clone().oneshot(get(&url)).await.unwrap();
    assert_eq!(image.headers()["content-type"], "image/png");
    assert_eq!(
        axum::body::to_bytes(image.into_body(), png.len())
            .await
            .unwrap()
            .as_ref(),
        png
    );
    let delete = app
        .clone()
        .oneshot(
            Request::delete(format!("/app/import/api/imports/{id}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let deleted = json_body(delete).await;
    assert_eq!(deleted["success"], true, "{deleted}");
    assert_eq!(
        app.clone().oneshot(get(&url)).await.unwrap().status(),
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        app.clone()
            .oneshot(get(&detail_uri))
            .await
            .unwrap()
            .status(),
        StatusCode::NOT_FOUND
    );
    solstone_core_import::trash_kinds::with_kinds(root.path(), |kinds| {
        solstone_core_trash::attach(
            root.path(),
            kinds,
            deleted["trash"]["id"].as_str().unwrap(),
            Action::Recover,
            Surface::Web { page: Page::Import },
        )
    })
    .unwrap();
    assert_eq!(
        app.clone()
            .oneshot(get(&detail_uri))
            .await
            .unwrap()
            .status(),
        StatusCode::OK
    );
    let restored = app.oneshot(get(&url)).await.unwrap();
    assert_eq!(
        axum::body::to_bytes(restored.into_body(), png.len())
            .await
            .unwrap()
            .as_ref(),
        png
    );
    slot.retire().unwrap();
}

#[tokio::test]
async fn keep_upload_review_selection_and_confirm_reach_one_publication() {
    use std::io::{Cursor, Write};
    let root = tempfile::tempdir().unwrap();
    let route = LiveRoute::new(root.path().into());
    let slot = Arc::new(ImportRouteSlot::new());
    slot.install(route.clone()).unwrap();
    let app = routes_with_embedded(root.path().into(), slot.clone());

    let mut archive = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let opts = zip::write::SimpleFileOptions::default();
    for (key, at, archived) in [
        ("first", 1_500_000_000_000_000_i64, false),
        ("later", 1_500_086_400_000_000_i64, true),
    ] {
        archive
            .start_file(format!("Takeout/Keep/{key}.json"), opts)
            .unwrap();
        let fields = json!({"title":key,"textContent":"saved words","createdTimestampUsec":at,"isArchived":archived});
        archive
            .write_all(&serde_json::to_vec(&fields).unwrap())
            .unwrap();
    }
    archive
        .start_file("Takeout/Calendar/calendar.ics", opts)
        .unwrap();
    archive.write_all(CALENDAR).unwrap();
    let zip = archive.finish().unwrap().into_inner();
    let mut body=b"--keep-upload\r\nContent-Disposition: form-data; name=\"client_item_id\"\r\n\r\nkeep-mobile-upload\r\n--keep-upload\r\nContent-Disposition: form-data; name=\"file\"; filename=\"Takeout.zip\"\r\nContent-Type: application/zip\r\n\r\n".to_vec();
    body.extend(zip);
    body.extend_from_slice(b"\r\n--keep-upload--\r\n");
    let uploaded = app
        .clone()
        .oneshot(
            Request::post("/app/import/api/save")
                .header("content-type", "multipart/form-data; boundary=keep-upload")
                .body(Body::from(body))
                .unwrap(),
        )
        .await
        .unwrap();
    let status = uploaded.status();
    let saved = json_body(uploaded).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    let id = saved["timestamp"].as_str().unwrap();
    let meta = read_import_metadata(root.path(), id).unwrap();
    assert_eq!(meta["source_hint"], "google_takeout");
    let data = json!({"import_id":id,"timestamp":id,"path":meta["file_path"]});
    let post = |path, data: Value| {
        let future = app.clone().oneshot(post_json(path, &data));
        async move {
            let response = future.await.unwrap();
            (response.status(), json_body(response).await)
        }
    };
    assert_eq!(
        post(mobile_import_contract::START_PATH, data.clone())
            .await
            .0,
        StatusCode::CONFLICT
    );
    let (status, first) = post("/app/import/api/preview", data.clone()).await;
    assert_eq!(status, StatusCode::OK, "{first}");
    assert_eq!(first["size"]["days"], 2);
    let mut edit = data.clone();
    edit["bulk_selection"] = json!({"archived":"no"});
    let (status, saved) = post("/app/import/api/meta", edit).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    let (status, second) = post("/app/import/api/preview", data.clone()).await;
    assert_eq!(status, StatusCode::OK, "{second}");
    assert_eq!(second["size"]["days"], 1);
    assert_eq!(second["size"]["estimated_thoughts"], 1);
    let mut start = data;
    start["preview_token"] = first["preview_token"].clone();
    assert_ne!(
        post(mobile_import_contract::START_PATH, start.clone())
            .await
            .0,
        StatusCode::OK
    );
    assert!(!root.path().join("chronicle").exists());
    start["preview_token"] = second["preview_token"].clone();
    let (status, started) = post(mobile_import_contract::START_PATH, start).await;
    assert_eq!(status, StatusCode::OK, "{started}");
    let run = route.wait_run();
    assert_eq!(run.exit_code, 0, "{}", run.stderr);
    assert!(
        root.path()
            .join("imports")
            .join(id)
            .join("imported.json")
            .is_file()
    );
    assert!(!Path::new(meta["file_path"].as_str().unwrap()).exists());
    slot.retire().unwrap();
}

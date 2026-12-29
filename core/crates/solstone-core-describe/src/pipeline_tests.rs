// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#![cfg(all(test, feature = "full-tests"))]

//! Private, in-process coverage for describe pipeline semantics.
//!
//! The `cli` integration harness retains the native decode, detector,
//! session-child, and command-line contracts. These tests deliberately supply
//! decoded PNG frames and a synchronous session so pipeline behavior does not
//! require repeatedly transcoding the video corpus or spawning a helper child.

use std::collections::{BTreeMap, VecDeque};
use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode, header};
use image::{DynamicImage, ImageBuffer, ImageFormat, Rgb};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use solstone_core_convey_http::identity::AccessBasis;
use solstone_core_generate::{
    GenerateRequest, GenerateResponse, GeneratedResponse, ReasonCode, ReasonCodeValue,
    RefusalReason, RefusedResponse, SessionCloseError, SessionCompletion, SessionFailure,
    SessionFailureReason, SessionLaunchError, SessionLaunchReason, SessionReceiveError,
    SessionSubmitError,
};
use tower::ServiceExt;

use super::{CaptureContext, DescribeOptions, RunError, run_decoded};
use crate::decode::{DescribeResult, QualifiedFrame};
use crate::session::{DescribeSession, DescribeSessionFactory};
use crate::{
    WinnowConfig,
    selection::{CategoryOverride, Importance},
};

thread_local! { pub(super) static FIXED_TIMING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }

type ResponsePlan = dyn Fn(&GenerateRequest) -> SessionCompletion + Send + Sync;

#[derive(Clone)]
struct ScriptedSession {
    plan: Arc<ResponsePlan>,
    requests: Arc<Mutex<Vec<GenerateRequest>>>,
    responses: Arc<Mutex<VecDeque<SessionCompletion>>>,
    closes: Arc<AtomicU64>,
}

impl ScriptedSession {
    fn new(plan: impl Fn(&GenerateRequest) -> SessionCompletion + Send + Sync + 'static) -> Self {
        Self {
            plan: Arc::new(plan),
            requests: Arc::new(Mutex::new(Vec::new())),
            responses: Arc::new(Mutex::new(VecDeque::new())),
            closes: Arc::new(AtomicU64::new(0)),
        }
    }

    fn requests(&self) -> Vec<GenerateRequest> {
        self.requests.lock().expect("test request lock").clone()
    }
}

impl DescribeSession for ScriptedSession {
    fn submit(&self, request: GenerateRequest) -> Result<(), SessionSubmitError> {
        let response = (self.plan)(&request);
        self.requests
            .lock()
            .expect("test request lock")
            .push(request);
        self.responses
            .lock()
            .expect("test response lock")
            .push_back(response);
        Ok(())
    }

    fn recv(&self) -> Result<SessionCompletion, SessionReceiveError> {
        self.responses
            .lock()
            .expect("test response lock")
            .pop_front()
            .ok_or(SessionReceiveError::Disconnected)
    }

    fn close(&self) -> Result<(), SessionCloseError> {
        self.closes.fetch_add(1, Ordering::Relaxed);
        Ok(())
    }
}

struct ScriptedFactory {
    session: ScriptedSession,
    fail_launch: bool,
}

impl ScriptedFactory {
    fn new(plan: impl Fn(&GenerateRequest) -> SessionCompletion + Send + Sync + 'static) -> Self {
        Self {
            session: ScriptedSession::new(plan),
            fail_launch: false,
        }
    }

    fn failing() -> Self {
        Self {
            session: ScriptedSession::new(default_response),
            fail_launch: true,
        }
    }

    fn requests(&self) -> Vec<GenerateRequest> {
        self.session.requests()
    }
}

impl DescribeSessionFactory for ScriptedFactory {
    fn spawn(
        &self,
        _max_in_flight: usize,
        _explicit_journal: Option<&Path>,
    ) -> Result<Box<dyn DescribeSession + '_>, SessionLaunchError> {
        if self.fail_launch {
            return Err(SessionLaunchError {
                reason: SessionLaunchReason::Spawn("scripted launch failure".to_owned()),
                retryable: false,
                blocking: true,
            });
        }
        Ok(Box::new(self.session.clone()))
    }
}

fn generated(request: &GenerateRequest, text: impl Into<String>) -> SessionCompletion {
    SessionCompletion::Response(GenerateResponse::Generated(Box::new(GeneratedResponse {
        id: request.id.clone(),
        text: text.into(),
        model: "describe-test".to_owned(),
        usage: json!({}),
        finish_reason: "stop".to_owned(),
        thinking: None,
        schema_validation: None,
        input_budget: None,
        request_budget: None,
        inference: None,
        hints_applied: Vec::new(),
    })))
}

fn generated_with_finish(
    request: &GenerateRequest,
    text: impl Into<String>,
    finish_reason: &str,
    schema_validation: Option<Value>,
) -> SessionCompletion {
    SessionCompletion::Response(GenerateResponse::Generated(Box::new(GeneratedResponse {
        id: request.id.clone(),
        text: text.into(),
        model: "describe-test".to_owned(),
        usage: json!({}),
        finish_reason: finish_reason.to_owned(),
        thinking: None,
        schema_validation,
        input_budget: None,
        request_budget: None,
        inference: None,
        hints_applied: Vec::new(),
    })))
}

fn refused(
    request: &GenerateRequest,
    retryable: bool,
    blocking: bool,
    reason_code: Option<&str>,
) -> SessionCompletion {
    SessionCompletion::Response(GenerateResponse::Refused(RefusedResponse {
        id: request.id.clone(),
        reason: RefusalReason::ProviderResponseInvalid,
        reason_code: reason_code.map(known_reason),
        retryable,
        blocking,
        reset_at_ms: None,
        provider: Some("scripted".to_owned()),
        detail: "scripted refusal".to_owned(),
    }))
}

fn no_engine(request: &GenerateRequest) -> SessionCompletion {
    SessionCompletion::Response(GenerateResponse::Refused(RefusedResponse {
        id: request.id.clone(),
        reason: RefusalReason::NoEngineConfigured,
        reason_code: None,
        retryable: false,
        blocking: true,
        reset_at_ms: None,
        provider: None,
        detail: "no engine".to_owned(),
    }))
}

fn known_reason(value: &str) -> ReasonCodeValue {
    ReasonCodeValue::Known(ReasonCode::new(value).expect("known test reason code"))
}

fn category(primary: &str, secondary: &str) -> String {
    json!({
        "visual_description": "synthetic frame",
        "primary": primary,
        "secondary": secondary,
    })
    .to_string()
}

fn default_response(request: &GenerateRequest) -> SessionCompletion {
    match request.context.as_str() {
        "observe.describe.frame" => generated(request, category("code", "none")),
        "observe.extract.selection" => {
            generated(request, json!({"frame_ids":[1, 2, 3]}).to_string())
        }
        _ if request.json_output => generated(request, json!({"ok": true}).to_string()),
        _ => generated(request, "# extracted markdown"),
    }
}

static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);

struct TestRun {
    root: PathBuf,
    journal: PathBuf,
    video: PathBuf,
}

impl TestRun {
    fn new(label: &str) -> Self {
        let nonce = NEXT_TEMP.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!(
            "solstone-describe-pipeline-{label}-{}-{nonce}",
            std::process::id()
        ));
        fs::create_dir_all(&root).expect("create test root");
        let journal = root.join("journal");
        fs::create_dir(&journal).expect("create test journal");
        let video = root.join("screen.webm");
        fs::write(&video, b"synthetic video bytes").expect("write test input");
        Self {
            root,
            journal,
            video,
        }
    }

    fn artifact(&self) -> PathBuf {
        self.video.with_extension("jsonl")
    }

    fn options(&self, redo: bool, redact_rules: Vec<String>) -> DescribeOptions<'_> {
        DescribeOptions {
            video: &self.video,
            journal: &self.journal,
            explicit_journal: Some(&self.journal),
            jobs: 2,
            redo,
            config: WinnowConfig::default(),
            redact_rules,
            max_extractions: 2, // below the 3 synthetic frames so selection still asks the model (92bca88c5 keeps every frame that fits without a call)
            category_overrides: BTreeMap::<String, CategoryOverride>::new(),
            capture: CaptureContext::default(),
        }
    }

    fn rows(&self) -> Vec<Value> {
        fs::read_to_string(self.artifact())
            .expect("read artifact")
            .lines()
            .map(|line| serde_json::from_str(line).expect("valid artifact JSONL"))
            .collect()
    }
}

impl Drop for TestRun {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn png() -> Vec<u8> {
    let image = ImageBuffer::<Rgb<u8>, Vec<u8>>::from_pixel(2, 2, Rgb([7, 8, 9]));
    let mut bytes = Cursor::new(Vec::new());
    DynamicImage::ImageRgb8(image)
        .write_to(&mut bytes, ImageFormat::Png)
        .expect("encode synthetic PNG");
    bytes.into_inner()
}

fn decoded(frame_ids: &[u64]) -> DescribeResult {
    DescribeResult {
        width: Some(2),
        height: Some(2),
        qualified_frames: frame_ids
            .iter()
            .enumerate()
            .map(|(index, frame_id)| QualifiedFrame {
                frame_id: *frame_id,
                timestamp: index as f64 / 10.0,
                png: png(),
            })
            .collect(),
        first_hash: Some(10),
        last_hash: Some(20),
        qualified_count: frame_ids.len(),
        decode_failed: false,
        winnow: None,
        text_changed: Default::default(),
        carried_frame: None,
    }
}

fn phase_requests(requests: &[GenerateRequest], context: &str) -> Vec<GenerateRequest> {
    requests
        .iter()
        .filter(|request| request.context == context)
        .cloned()
        .collect()
}

fn rewrite_header(path: &Path, update: impl FnOnce(&mut Value)) {
    let contents = fs::read_to_string(path).expect("read artifact");
    let (header, rows) = contents.split_once('\n').expect("header newline");
    let mut header: Value = serde_json::from_str(header).expect("header JSON");
    update(&mut header);
    fs::write(path, format!("{header}\n{rows}")).expect("rewrite artifact");
}

fn artifact_body(path: &Path) -> String {
    fs::read_to_string(path)
        .expect("read artifact")
        .split_once('\n')
        .expect("header newline")
        .1
        .to_owned()
}

#[test]
fn synthetic_decode_covers_pipeline_contracts_without_native_media() {
    let test = TestRun::new("contracts");
    // Photos of people are on by default; the owner's off writes no face sidecar.
    fs::create_dir_all(test.journal.join("config")).expect("config dir");
    fs::write(
        test.journal.join("config/journal.json"),
        br#"{"faces":{"enabled":false}}"#,
    )
    .expect("faces off");
    let factory = ScriptedFactory::new(default_response);
    let mut options = test.options(
        false,
        vec!["secret one".to_owned(), "secret two".to_owned()],
    );
    options.category_overrides.insert(
        "code".to_owned(),
        CategoryOverride {
            importance: Some(Importance::Normal),
            extraction: None,
        },
    );

    run_decoded(options, &factory, decoded(&[1, 2, 3])).expect("synthetic pipeline succeeds");

    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    assert!(!crate::faces::sidecar_path(&test.video).exists());
    let rows = test.rows();
    assert_eq!(rows[0]["_solstone_processing"]["state"], "analyzed");
    assert_eq!(rows[0]["_solstone_processing"]["reason_code"], "ok");
    assert_eq!(rows[0]["qualified_count"], 3);
    assert_eq!(rows[1..].len(), 3);
    for row in &rows[1..] {
        assert_eq!(row["analysis"]["primary"], "code");
        assert_eq!(row["enhanced"], true);
        assert_eq!(row["content"]["code"], "# extracted markdown");
        assert!(row.get("pending").is_none());
        let requests = row["requests"].as_array().expect("request records");
        assert_eq!(requests[0]["type"], "describe");
        assert_eq!(requests[1]["type"], "category");
        assert_eq!(requests[1]["category"], "code");
    }

    let requests = factory.requests();
    let phase_one = phase_requests(&requests, "observe.describe.frame");
    assert_eq!(phase_one.len(), 3);
    assert!(phase_one.iter().all(|request| {
        request.json_output
            && request.temperature == 0.0
            && request.max_output_tokens == 256
            && request
                .system_instruction
                .as_deref()
                .is_some_and(|instruction| instruction.ends_with("- secret one\n- secret two\n"))
    }));
    let selection = phase_requests(&requests, "observe.extract.selection");
    assert_eq!(selection.len(), 1);
    assert_eq!(selection[0].temperature, 0.3);
    assert_eq!(selection[0].max_output_tokens, 512);
    let extracts = phase_requests(&requests, "observe.describe.code");
    assert_eq!(extracts.len(), 3);
    assert!(extracts.iter().all(|request| !request.json_output));
}

#[test]
fn synthetic_decode_reads_a_single_frame_without_asking_the_selection_model() {
    let test = TestRun::new("single-frame");
    let factory = ScriptedFactory::new(default_response);

    run_decoded(test.options(false, Vec::new()), &factory, decoded(&[1]))
        .expect("synthetic pipeline succeeds");

    let rows = test.rows();
    assert_eq!(rows[0]["_solstone_processing"]["state"], "analyzed");
    assert_eq!(rows[1..].len(), 1);
    assert_eq!(rows[1]["enhanced"], true);
    assert_eq!(rows[1]["content"]["code"], "# extracted markdown");
    let requests = factory.requests();
    assert!(phase_requests(&requests, "observe.extract.selection").is_empty());
    assert_eq!(phase_requests(&requests, "observe.describe.code").len(), 1);
}

#[test]
fn selected_windows_reach_extraction_without_an_overlap_decision() {
    for (platform, view, secondary) in [
        (
            "linux",
            "Editor partly covers a chat visible on 40% of the screen.",
            "messaging",
        ),
        ("macos", "Editor and calendar side by side.", "calendar"),
        ("windows", "Editor fills the screen.", "none"),
        ("linux", "Editor with a small clock window.", "none"),
        ("ios", "Small live call over the editor.", "meeting"),
        ("android", "Small live call over the editor.", "meeting"),
    ] {
        let test = TestRun::new("windows");
        let factory = ScriptedFactory::new(move |request| {
            if request.context != "observe.describe.frame" {
                return default_response(request);
            }
            let answer = json!({
                "visual_description": view, "primary": "code", "secondary": secondary
            });
            let schema = request.json_schema.as_ref().unwrap();
            let checked = solstone_core_generate_wire::validate_schema_with_annotations(
                &answer.to_string(),
                schema,
            );
            assert_eq!(checked.validation["valid"], true, "{view}");
            generated_with_finish(request, checked.text, "stop", Some(checked.validation))
        });
        let mut options = test.options(false, Vec::new());
        options.capture.meta = Some(json!({"platform": platform}).as_object().unwrap().clone());
        run_decoded(options, &factory, decoded(&[1])).expect("selected frame");
        let frame = &test.rows()[1];
        assert_eq!(frame["content"]["code"], "# extracted markdown");
        if secondary == "none" {
            assert_eq!(frame["content"].as_object().unwrap().len(), 1);
        } else {
            assert_eq!(frame["content"][secondary]["ok"], true, "{view}");
        }
    }
}

#[test]
fn synthetic_decode_never_reads_an_ignored_category_in_detail() {
    let test = TestRun::new("ignored-category");
    // Frame 1 is gaming (built-in importance ignore) and is kept as the first
    // frame; frame 2 is code with a visible gaming secondary.
    let factory = ScriptedFactory::new(|request| match request.id.as_deref() {
        Some(id) if id.starts_with("frame:1:") => generated(request, category("gaming", "none")),
        Some(id) if id.starts_with("frame:2:") => generated(request, category("code", "gaming")),
        _ => default_response(request),
    });

    run_decoded(test.options(false, Vec::new()), &factory, decoded(&[1, 2]))
        .expect("synthetic pipeline succeeds");

    let rows = test.rows();
    assert_eq!(rows[0]["_solstone_processing"]["state"], "analyzed");
    let row = |frame_id: u64| {
        rows[1..]
            .iter()
            .find(|row| row["frame_id"] == frame_id)
            .expect("row for frame")
    };
    assert_eq!(row(1)["analysis"]["primary"], "gaming");
    assert_eq!(row(1)["enhanced"], false);
    assert!(row(1).get("content").is_none());
    assert_eq!(row(2)["enhanced"], true);
    assert_eq!(row(2)["content"]["code"], "# extracted markdown");
    assert!(row(2)["content"].get("gaming").is_none());
    let requests = factory.requests();
    assert!(phase_requests(&requests, "observe.describe.gaming").is_empty());
    assert_eq!(phase_requests(&requests, "observe.describe.code").len(), 1);
}

#[test]
fn opted_in_gaming_validates_and_preserves_screen_details() {
    let details = json!({
        "title": "Lantern", "game_type": "puzzle", "view": "paused",
        "score": "0", "health": "3/5", "lives": null, "multiplayer": false,
        "progress": "Level 02", "scene": "Tiles surround a tower.",
        "chat_transcript": "- **Fox:** Hello\n- **Owl:** Hi"
    });
    let mut blank = details.clone();
    for value in blank.as_object_mut().unwrap().values_mut() {
        *value = Value::Null;
    }
    let mut invalid = details.clone();
    invalid["chat_transcript"] = json!("private-line".repeat(1024));
    for (answer, valid) in [(details, true), (blank, true), (invalid, false)] {
        let test = TestRun::new("gaming-details");
        let body = answer.to_string();
        let factory = ScriptedFactory::new(move |request| match request.context.as_str() {
            "observe.describe.frame" => generated(request, category("code", "gaming")),
            "observe.describe.gaming" => {
                assert!(request.json_output);
                let schema = request.json_schema.as_ref().expect("gaming schema");
                let checked =
                    solstone_core_generate_wire::validate_schema_with_annotations(&body, schema);
                assert_eq!(checked.validation["valid"], valid);
                generated_with_finish(request, checked.text, "stop", Some(checked.validation))
            }
            _ => default_response(request),
        });
        let mut options = test.options(false, Vec::new());
        options.category_overrides.insert(
            "gaming".to_owned(),
            CategoryOverride {
                importance: Some(Importance::Normal),
                extraction: None,
            },
        );
        run_decoded(options, &factory, decoded(&[1])).expect("gaming frame");
        let rows = test.rows();
        let frame = &rows[1];
        assert_eq!(frame["content"]["code"], "# extracted markdown");
        if valid {
            assert_eq!(frame["content"]["gaming"], answer);
            assert!(frame.get("error").is_none());
        } else {
            assert!(frame["content"].get("gaming").is_none());
            let error = frame["error"].as_str().expect("schema failure");
            assert!(error.contains("/chat_transcript") && error.contains("maxLength"));
            assert!(!error.contains("private-line"));
        }
    }
}

#[test]
fn synthetic_screen_detection_failure_is_recorded_for_each_eligible_frame() {
    let test = TestRun::new("screen-detection-failure");
    let factory = ScriptedFactory::new(|request| {
        if request.context == "observe.describe.frame" {
            generated(request, category("media", "none"))
        } else {
            default_response(request)
        }
    });
    run_decoded(test.options(false, Vec::new()), &factory, decoded(&[1, 2]))
        .expect("detector failure remains a row-level processing result");

    let rows = test.rows();
    for row in &rows[1..] {
        assert_eq!(row["detection_error"]["reason_code"], "rfdetr-unavailable");
        assert!(
            row["detection_error"]["detail"]
                .as_str()
                .is_some_and(|detail| !detail.is_empty())
        );
        assert!(row.get("detections").is_none());
    }
    assert_eq!(
        rows[1]["detection_error"]["detail"], rows[2]["detection_error"]["detail"],
        "later eligible frames retain the first detector failure"
    );

    let unqualified = TestRun::new("unqualified-detection");
    run_decoded(
        unqualified.options(false, Vec::new()),
        &ScriptedFactory::new(default_response),
        decoded(&[1]),
    )
    .expect("unqualified frame completes without invoking the detector");
    assert!(unqualified.rows()[1].get("detection_error").is_none());
}

#[test]
fn synthetic_decode_retries_and_latches_row_failures() {
    let retry = TestRun::new("retry");
    let factory = ScriptedFactory::new(|request| match request.context.as_str() {
        "observe.describe.frame" if request.attempt_index == 0 => {
            refused(request, true, false, Some("brain_refresh_timeout"))
        }
        _ => default_response(request),
    });
    run_decoded(retry.options(false, Vec::new()), &factory, decoded(&[1]))
        .expect("retry then success");
    let phase_one = phase_requests(&factory.requests(), "observe.describe.frame");
    assert_eq!(phase_one.len(), 2);
    assert_eq!(phase_one[0].attempt_index, 0);
    assert_eq!(phase_one[1].attempt_index, 1);

    let failed = TestRun::new("all-failed");
    let factory = ScriptedFactory::new(|request| {
        if request.context == "observe.describe.frame" {
            refused(request, true, false, Some("brain_refresh_timeout"))
        } else {
            default_response(request)
        }
    });
    assert!(matches!(
        run_decoded(failed.options(false, Vec::new()), &factory, decoded(&[1])),
        Err(RunError::Internal(_))
    ));
    assert_eq!(
        phase_requests(&factory.requests(), "observe.describe.frame").len(),
        5
    );
    let rows = failed.rows();
    assert_eq!(rows[0]["_solstone_processing"]["state"], "failed");
    assert_eq!(rows[0]["_solstone_processing"]["attempts"], 1);
    assert_eq!(rows.len(), 1);

    let extraction = TestRun::new("extraction-failure");
    let factory = ScriptedFactory::new(|request| match request.context.as_str() {
        "observe.describe.frame" => generated(request, category("messaging", "none")),
        "observe.describe.messaging" => generated(request, "not JSON"),
        _ => default_response(request),
    });
    run_decoded(
        extraction.options(false, Vec::new()),
        &factory,
        decoded(&[1]),
    )
    .expect("row failure is recorded rather than aborting");
    assert_eq!(
        phase_requests(&factory.requests(), "observe.describe.messaging").len(),
        5
    );
    let rows = extraction.rows();
    assert_eq!(rows[0]["_solstone_processing"]["state"], "failed");
    assert!(rows[1].get("error").is_some());
    assert_eq!(rows[1]["requests"][1]["retries"], 4);
}

#[test]
fn synthetic_decode_covers_selection_schema_and_category_branches() {
    let test = TestRun::new("selection");
    let factory = ScriptedFactory::new(|request| match request.context.as_str() {
        "observe.describe.frame" => match request.id.as_deref() {
            Some("frame:1:attempt:0") => generated_with_finish(
                request,
                category("code", "none"),
                "unknown",
                Some(json!({"valid": false, "errors":[{"message":"synthetic"}]})),
            ),
            Some("frame:2:attempt:0") => {
                generated(request, category("not-a-real-category", "none"))
            }
            _ => generated(request, category("code", "messaging")),
        },
        "observe.extract.selection" => generated(request, "not JSON"),
        _ => default_response(request),
    });
    // Frame 4 repeats frame 3, so three frames are worth reading against a budget of two and selection still asks the model
    // (92bca88c5 keeps every frame that fits without a call); the non-JSON answer falls back to the first frame and the farthest one.
    run_decoded(
        test.options(false, Vec::new()),
        &factory,
        decoded(&[1, 2, 3, 4]),
    )
    .expect("schema row failure and fallback selection complete");

    let rows = test.rows();
    assert_eq!(rows[0]["_solstone_processing"]["state"], "failed");
    let invalid = rows
        .iter()
        .find(|row| row["frame_id"] == 1)
        .expect("frame 1");
    assert_eq!(invalid["error"], "Invalid JSON response");
    assert_eq!(invalid["enhanced"], false);
    let unextractable = rows
        .iter()
        .find(|row| row["frame_id"] == 2)
        .expect("frame 2");
    assert_eq!(unextractable["enhanced"], false);
    assert!(unextractable.get("content").is_none());
    let secondary = rows
        .iter()
        .find(|row| row["frame_id"] == 4)
        .expect("frame 4");
    assert_eq!(secondary["content"]["code"], "# extracted markdown");
    assert_eq!(secondary["content"]["messaging"]["ok"], true);

    let selection = phase_requests(&factory.requests(), "observe.extract.selection");
    assert_eq!(selection.len(), 1);
    let selection_text = match &selection[0].contents[0] {
        solstone_core_generate::ContentPart::Text { text } => text,
        solstone_core_generate::ContentPart::Image { .. } => panic!("selection is text"),
    };
    let summaries: Vec<Value> = serde_json::from_str(selection_text).expect("selection summaries");
    assert_eq!(summaries.len(), 3, "invalid categorization is omitted");
    assert!(phase_requests(&factory.requests(), "observe.describe.messaging").len() == 1);
}

#[test]
fn synthetic_decode_blocks_without_promoting_and_preserves_clean_reentry() {
    let blocked = TestRun::new("blocked");
    let factory = ScriptedFactory::new(|request| {
        if request.context == "observe.describe.frame" {
            refused(request, true, true, Some("binary_missing"))
        } else {
            default_response(request)
        }
    });
    assert!(matches!(
        run_decoded(blocked.options(false, Vec::new()), &factory, decoded(&[1])),
        Err(RunError::Blocked(Some(code))) if code == "binary_missing"
    ));
    assert!(!blocked.artifact().exists());

    let launch = TestRun::new("launch");
    assert!(matches!(
        run_decoded(
            launch.options(false, Vec::new()),
            &ScriptedFactory::failing(),
            decoded(&[1])
        ),
        Err(RunError::Blocked(None))
    ));
    assert!(!launch.artifact().exists());

    let reentry = TestRun::new("reentry");
    let initial = ScriptedFactory::new(default_response);
    run_decoded(
        reentry.options(false, Vec::new()),
        &initial,
        decoded(&[1, 2]),
    )
    .expect("initial artifact");
    let original = fs::read(reentry.artifact()).expect("initial artifact bytes");
    let skipped = ScriptedFactory::failing();
    run_decoded(
        reentry.options(false, Vec::new()),
        &skipped,
        decoded(&[1, 2]),
    )
    .expect("clean artifact skips before a session starts");
    assert!(
        skipped.requests().is_empty(),
        "clean artifact does not start a session"
    );
    assert_eq!(
        fs::read(reentry.artifact()).expect("unchanged artifact"),
        original,
        "clean artifacts remain byte-for-byte unchanged"
    );
}

#[test]
fn synthetic_decode_promotes_empty_and_corrupt_results() {
    let empty = TestRun::new("empty");
    run_decoded(
        empty.options(false, Vec::new()),
        &ScriptedFactory::new(default_response),
        DescribeResult::default(),
    )
    .expect("empty decode still promotes an artifact");
    let rows = empty.rows();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["_solstone_processing"]["state"], "empty");
    assert_eq!(
        rows[0]["_solstone_processing"]["reason_code"],
        "no_decodable_frames"
    );
    assert!(rows[0].get("_solstone_thinking").is_none());

    let corrupt = TestRun::new("corrupt");
    run_decoded(
        corrupt.options(false, Vec::new()),
        &ScriptedFactory::new(default_response),
        DescribeResult {
            decode_failed: true,
            ..DescribeResult::default()
        },
    )
    .expect("corrupt decode promotes failure record");
    let rows = corrupt.rows();
    assert_eq!(rows[0]["_solstone_processing"]["state"], "failed");
    assert_eq!(
        rows[0]["_solstone_processing"]["reason_code"],
        "corrupt_input"
    );
    assert!(rows[0].get("_solstone_thinking").is_none());
}

#[test]
fn failed_retry_keeps_a_partial_reading_and_still_exhausts() {
    let test = TestRun::new("keep-partial");
    run_decoded(
        test.options(false, Vec::new()),
        &ScriptedFactory::new(default_response),
        decoded(&[1, 2]),
    )
    .expect("initial reading");
    rewrite_header(&test.artifact(), |header| {
        header["_solstone_processing"]["state"] = json!("failed");
        header["_solstone_processing"]["reason_code"] = json!("analysis_failed");
        header["_solstone_processing"]["attempts"] = json!(1);
    });
    let body = artifact_body(&test.artifact());

    run_decoded(
        test.options(false, Vec::new()),
        &ScriptedFactory::new(default_response),
        DescribeResult {
            decode_failed: true,
            ..DescribeResult::default()
        },
    )
    .expect("a retry that cannot decode still completes");
    assert_eq!(artifact_body(&test.artifact()), body);
    let header = &test.rows()[0];
    assert_eq!(header["_solstone_processing"]["state"], "failed");
    assert_eq!(
        header["_solstone_processing"]["reason_code"],
        "analysis_failed"
    );
    assert_eq!(header["_solstone_processing"]["attempts"], 2);

    let invalid = ScriptedFactory::new(|request| generated(request, "not json"));
    assert!(matches!(
        run_decoded(
            test.options(false, Vec::new()),
            &invalid,
            decoded(&[1, 2, 3])
        ),
        Err(RunError::Internal(_))
    ));
    assert_eq!(artifact_body(&test.artifact()), body);
    assert_eq!(test.rows()[0]["_solstone_processing"]["attempts"], 3);

    let exhausted = ScriptedFactory::new(default_response);
    run_decoded(
        test.options(false, Vec::new()),
        &exhausted,
        decoded(&[1, 2]),
    )
    .expect("an exhausted reading is skipped");
    assert!(exhausted.requests().is_empty());
    assert_eq!(artifact_body(&test.artifact()), body);

    let unread = TestRun::new("replace-unread");
    fs::write(
        unread.artifact(),
        "{\"_solstone_processing\":{\"state\":\"failed\",\"reason_code\":\"analysis_failed\",\"handler\":\"describe\",\"attempts\":1}}\n{\"frame_id\":1,\"timestamp\":0.0,\"requests\":[],\"error\":\"prior failure\",\"enhanced\":false}\n",
    )
    .expect("write unread fixture");
    run_decoded(
        unread.options(false, Vec::new()),
        &ScriptedFactory::new(default_response),
        DescribeResult {
            decode_failed: true,
            ..DescribeResult::default()
        },
    )
    .expect("corrupt retry promotes");
    let rows = unread.rows();
    assert_eq!(rows.len(), 1);
    assert_eq!(
        rows[0]["_solstone_processing"]["reason_code"],
        "corrupt_input"
    );
}

#[test]
fn a_malformed_reading_retries_without_losing_its_failure_bound() {
    use solstone_core_processing_record::{
        read_processing_record_header, should_reenter_analysis_output, vocab,
    };

    for empty in [false, true] {
        let test = TestRun::new("malformed-reading");
        run_decoded(
            test.options(false, Vec::new()),
            &ScriptedFactory::new(default_response),
            decoded(&[1]),
        )
        .unwrap();
        let mut rows = test.rows();
        for row in rows.iter_mut().skip(1) {
            row.as_object_mut().unwrap().remove("timestamp");
        }
        fs::write(
            test.artifact(),
            rows.iter()
                .map(|row| format!("{row}\n"))
                .collect::<String>(),
        )
        .unwrap();
        let original_body = artifact_body(&test.artifact());
        assert!(should_reenter_analysis_output(
            read_processing_record_header(&test.artifact()).as_ref(),
            &test.artifact(),
            vocab::HANDLER_DESCRIBE
        ));
        let tries = if empty { 1 } else { 3 };
        for attempt in 1..=tries {
            if empty {
                run_decoded(
                    test.options(false, Vec::new()),
                    &ScriptedFactory::new(default_response),
                    DescribeResult::default(),
                )
                .unwrap();
            } else {
                let invalid = ScriptedFactory::new(|request| generated(request, "not json"));
                assert!(
                    run_decoded(test.options(false, Vec::new()), &invalid, decoded(&[1])).is_err()
                );
            }
            let record = read_processing_record_header(&test.artifact()).unwrap();
            assert_eq!(record["state"], if empty { "empty" } else { "failed" });
            assert_eq!(record["attempts"], attempt);
            assert_eq!(artifact_body(&test.artifact()), original_body);
        }
        let record = read_processing_record_header(&test.artifact()).unwrap();
        assert!(!should_reenter_analysis_output(
            Some(&record),
            &test.artifact(),
            vocab::HANDLER_DESCRIBE
        ));
        let before = fs::read(test.artifact()).unwrap();
        let skipped = ScriptedFactory::failing();
        run_decoded(test.options(false, Vec::new()), &skipped, decoded(&[1])).unwrap();
        assert!(skipped.requests().is_empty());
        assert_eq!(fs::read(test.artifact()).unwrap(), before);
    }
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
#[test]
fn retained_screen_reading_keeps_its_private_faces() {
    let test = TestRun::new("keep-faces");
    fs::create_dir(test.journal.join("config")).unwrap();
    fs::write(
        test.journal.join("config/journal.json"),
        br#"{"faces":{"enabled":true}}"#,
    )
    .unwrap();
    run_decoded(
        test.options(false, Vec::new()),
        &ScriptedFactory::new(default_response),
        decoded(&[1]),
    )
    .unwrap();
    let faces = crate::faces::sidecar_path(&test.video);
    let previous = b"{\"schema_version\":1,\"fixture\":\"previous face evidence\"}\n";
    fs::write(&faces, previous).unwrap();
    rewrite_header(&test.artifact(), |header| {
        header["_solstone_processing"]["state"] = json!("failed");
        header["_solstone_processing"]["reason_code"] = json!("analysis_failed");
        header["_solstone_processing"]["attempts"] = json!(1);
    });
    let body = artifact_body(&test.artifact());
    run_decoded(
        test.options(false, Vec::new()),
        &ScriptedFactory::new(default_response),
        DescribeResult::default(),
    )
    .unwrap();
    assert_eq!(artifact_body(&test.artifact()), body);
    assert_eq!(fs::read(faces).unwrap(), previous);
}

#[test]
fn synthetic_decode_preserves_category_contracts_and_extraction_outcomes() {
    for (primary, context, tokens, json_output) in [
        ("browsing", "observe.describe.browsing", 3072, false),
        ("messaging", "observe.describe.messaging", 9728, true),
        ("meeting", "observe.describe.meeting", 3840, true),
    ] {
        let test = TestRun::new(primary);
        let primary = primary.to_owned();
        let response_primary = primary.clone();
        let factory = ScriptedFactory::new(move |request| {
            if request.context == "observe.describe.frame" {
                generated(request, category(&response_primary, "none"))
            } else {
                default_response(request)
            }
        });
        run_decoded(
            test.options(false, vec!["secret".to_owned()]),
            &factory,
            decoded(&[1]),
        )
        .expect("category pipeline");
        let extracts = phase_requests(&factory.requests(), context);
        assert_eq!(extracts.len(), 1, "{primary}");
        assert_eq!(extracts[0].max_output_tokens, tokens, "{primary}");
        assert_eq!(extracts[0].json_output, json_output, "{primary}");
        assert_eq!(extracts[0].temperature, 0.3, "{primary}");
        assert!(
            extracts[0]
                .system_instruction
                .as_deref()
                .is_some_and(|instruction| instruction.ends_with("- secret\n")),
            "{primary} keeps redaction rules"
        );
    }

    let secondary = TestRun::new("secondary");
    let factory = ScriptedFactory::new(|request| {
        if request.context == "observe.describe.frame" {
            generated(request, category("code", "messaging"))
        } else {
            default_response(request)
        }
    });
    run_decoded(
        secondary.options(false, Vec::new()),
        &factory,
        decoded(&[1]),
    )
    .expect("secondary category pipeline");
    let extraction_contexts = factory
        .requests()
        .into_iter()
        .filter(|request| request.context.starts_with("observe.describe."))
        .map(|request| request.context)
        .collect::<Vec<_>>();
    assert_eq!(
        extraction_contexts,
        vec![
            "observe.describe.frame",
            "observe.describe.code",
            "observe.describe.messaging"
        ]
    );

    let markdown_failure = TestRun::new("markdown-failure");
    let factory = ScriptedFactory::new(|request| match request.context.as_str() {
        "observe.describe.frame" => generated(request, category("code", "none")),
        "observe.describe.code" => generated(request, " \n"),
        _ => default_response(request),
    });
    run_decoded(
        markdown_failure.options(false, Vec::new()),
        &factory,
        decoded(&[1]),
    )
    .expect("row-level extraction failure completes");
    assert_eq!(
        phase_requests(&factory.requests(), "observe.describe.code").len(),
        5
    );
    let rows = markdown_failure.rows();
    assert_eq!(rows[0]["_solstone_processing"]["state"], "failed");
    assert!(rows[1].get("error").is_some());
    assert!(
        rows[1]
            .get("content")
            .and_then(|content| content.get("code"))
            .is_none()
    );
}

#[test]
fn synthetic_decode_handles_session_and_phase_blockers_without_artifacts() {
    let no_engine_test = TestRun::new("no-engine");
    let no_engine_factory = ScriptedFactory::new(|request| {
        if request.context == "observe.describe.frame" {
            no_engine(request)
        } else {
            default_response(request)
        }
    });
    assert!(matches!(
        run_decoded(
            no_engine_test.options(false, Vec::new()),
            &no_engine_factory,
            decoded(&[1])
        ),
        Err(RunError::Blocked(None))
    ));
    assert!(!no_engine_test.artifact().exists());

    let session_test = TestRun::new("session-failure");
    let session_factory = ScriptedFactory::new(|request| {
        SessionCompletion::Failure(SessionFailure {
            id: request.id.clone().expect("request id"),
            reason: SessionFailureReason::ChildExited,
            retryable: false,
            blocking: true,
        })
    });
    assert!(matches!(
        run_decoded(
            session_test.options(false, Vec::new()),
            &session_factory,
            decoded(&[1])
        ),
        Err(RunError::Blocked(None))
    ));
    assert!(!session_test.artifact().exists());

    let selection_test = TestRun::new("selection-blocked");
    let selection_factory = ScriptedFactory::new(|request| {
        if request.context == "observe.extract.selection" {
            refused(request, true, true, Some("binary_missing"))
        } else {
            default_response(request)
        }
    });
    assert!(matches!(
        run_decoded(
            {
                // Two frames: a budget of one keeps the selection model call this case blocks.
                let mut options = selection_test.options(false, Vec::new());
                options.max_extractions = 1;
                options
            },
            &selection_factory,
            decoded(&[1, 2])
        ),
        Err(RunError::Blocked(Some(code))) if code == "binary_missing"
    ));
    assert_eq!(
        phase_requests(&selection_factory.requests(), "observe.extract.selection").len(),
        1
    );
    assert!(!selection_test.artifact().exists());

    let extraction_test = TestRun::new("extraction-blocked");
    let extraction_factory = ScriptedFactory::new(|request| match request.context.as_str() {
        "observe.describe.frame" => generated(request, category("code", "none")),
        "observe.describe.code" => refused(request, true, true, Some("binary_missing")),
        _ => default_response(request),
    });
    assert!(matches!(
        run_decoded(
            extraction_test.options(false, Vec::new()),
            &extraction_factory,
            decoded(&[1])
        ),
        Err(RunError::Blocked(Some(code))) if code == "binary_missing"
    ));
    assert!(!extraction_test.artifact().exists());
}

#[test]
fn synthetic_decode_reenters_gaps_without_rewriting_clean_raw_rows() {
    let test = TestRun::new("reentry-gaps");
    let initial = ScriptedFactory::new(default_response);
    let code_overrides = BTreeMap::from([(
        "code".to_owned(),
        CategoryOverride {
            importance: Some(Importance::Normal),
            extraction: None,
        },
    )]);
    let mut initial_options = test.options(false, Vec::new());
    initial_options.category_overrides = code_overrides.clone();
    run_decoded(initial_options, &initial, decoded(&[1, 2, 3])).expect("initial artifact");

    let mut rows = test.rows();
    let mut header = rows.remove(0);
    header["_solstone_processing"]["state"] = json!("failed");
    header["_solstone_processing"]["reason_code"] = json!("analysis_failed");
    header["_solstone_processing"]["attempts"] = json!(1);
    rows[1]["analysis"] = Value::Null;
    rows[1]["enhanced"] = json!(false);
    rows[2]["enhanced"] = json!(true);
    rows[2]["analysis"]["secondary"] = json!("messaging");
    rows[2]["analysis"]["overlap"] = json!(true);
    rows[2]["content"] = json!({"code": "original"});
    rows[2]["error"] = json!("prior failure");
    let raw_reusable = "{\"timestamp\":0.0,\"analysis\":{\"visual_description\":\"kept\",\"primary\":\"code\",\"secondary\":\"none\",\"overlap\":true},\"enhanced\":false,\"frame_id\":1,\"requests\":[]}\n";
    let mut fixture = format!("{header}\n{raw_reusable}");
    for row in rows.into_iter().skip(1) {
        fixture.push_str(&format!("{row}\n"));
    }
    fs::write(test.artifact(), fixture).expect("write reentry fixture");

    let reentry = ScriptedFactory::new(default_response);
    let mut reentry_options = test.options(false, Vec::new());
    reentry_options.category_overrides = code_overrides.clone();
    run_decoded(reentry_options, &reentry, decoded(&[1, 2, 3])).expect("reentry fills gaps");
    let requests = reentry.requests();
    assert!(
        phase_requests(&requests, "observe.describe.frame")
            .iter()
            .any(|request| request.id.as_deref() == Some("frame:2:attempt:0"))
    );
    assert!(
        phase_requests(&requests, "observe.describe.messaging")
            .iter()
            .any(|request| request.id.as_deref() == Some("extract:3:messaging:attempt:0"))
    );
    assert!(artifact_body(&test.artifact()).starts_with(raw_reusable));
    let rows = test.rows();
    assert_eq!(rows[0]["_solstone_processing"]["state"], "analyzed");
    assert!(rows[0]["_solstone_processing"].get("attempts").is_none());
    let third = rows
        .iter()
        .find(|row| row["frame_id"] == 3)
        .expect("third row");
    assert_eq!(third["content"]["code"], "original");
    assert_eq!(third["content"]["messaging"]["ok"], true);
    assert!(third.get("error").is_none());

    rewrite_header(&test.artifact(), |header| {
        header["_solstone_processing"]["state"] = json!("failed");
        header["_solstone_processing"]["reason_code"] = json!("analysis_failed");
    });
    let redo = ScriptedFactory::new(default_response);
    let mut redo_options = test.options(true, Vec::new());
    redo_options.category_overrides = code_overrides;
    run_decoded(redo_options, &redo, decoded(&[1, 2, 3])).expect("redo starts a fresh run");
    assert_eq!(
        phase_requests(&redo.requests(), "observe.describe.frame").len(),
        3
    );
}

fn oracle_fixture(category_name: &str, body_json: &str) -> (String, Option<Value>) {
    let category = crate::categories::CATEGORIES_META
        .iter()
        .find(|c| c.name == category_name)
        .unwrap_or_else(|| panic!("category {category_name} not found in CATEGORIES_META"));
    let schema_text = category
        .schema
        .unwrap_or_else(|| panic!("category {category_name} has no schema"));
    let schema: Value = serde_json::from_str(schema_text).expect("valid schema JSON");
    let result = solstone_core_generate_wire::validate_schema_with_annotations(body_json, &schema);
    (result.text, Some(result.validation))
}

fn invalid_calendar_json() -> String {
    json!({
        "app": "Google Calendar",
        "view": "agenda",
        "range": "2026-09-14",
        "events": [
            {
                "title": "Planning Sync",
                "start": "2026-09-14T09:00:00Z",
                "end": "2026-09-14T10:00:00Z",
                "location": "Room 101",
                "conferencing": null,
                "guests": [
                    "g1@example.com","g2@example.com","g3@example.com","g4@example.com","g5@example.com",
                    "g6@example.com","g7@example.com","g8@example.com","g9@example.com","g10@example.com",
                    "g11@example.com","g12@example.com","g13@example.com","g14@example.com","g15@example.com",
                    "g16@example.com","g17@example.com","g18@example.com","g19@example.com","g20@example.com",
                    "g21@example.com"
                ],
                "status": "accepted",
                "recurrence": null,
                "calendar": "Work",
                "description": "Team Sync"
            }
        ],
        "availability": []
    })
    .to_string()
}

fn valid_calendar_json() -> String {
    json!({
        "app": "Google Calendar",
        "view": "agenda",
        "range": "2026-09-14",
        "events": [],
        "availability": [],
        "notes": "No upcoming events"
    })
    .to_string()
}

#[test]
fn a_crowded_calendar_keeps_its_first_sixteen_events_and_validates() {
    // A day view read as 23 events came back cut off at the category's output
    // budget on every retry; the list bound lets an engine close the answer,
    // and a provider that cannot hold it while generating keeps the first items.
    let events: Vec<Value> = (0..23)
        .map(|i| {
            json!({
                "title": format!("{i}:00 - {i}:30"),
                "start": format!("{i}:00"),
                "end": format!("{i}:30"),
                "location": null,
                "conferencing": null,
                "guests": [],
                "status": null,
                "recurrence": null,
                "calendar": null,
                "description": null
            })
        })
        .collect();
    let body = json!({
        "app": "custom web app",
        "view": "day",
        "range": null,
        "events": events,
        "availability": [],
        "notes": null
    })
    .to_string();
    let (text, validation) = oracle_fixture("calendar", &body);
    let validation = validation.expect("calendar has a schema");
    assert_eq!(validation["valid"], json!(true), "{validation}");
    assert_eq!(validation["truncated"], json!(["/events"]));
    let kept: Value = serde_json::from_str(&text).expect("kept answer is JSON");
    let kept = kept["events"].as_array().expect("events list");
    assert_eq!(kept.len(), 16);
    assert_eq!(kept[0]["title"], "0:00 - 0:30");
    assert_eq!(kept[15]["title"], "15:00 - 15:30");
}

fn invalid_messaging_json() -> String {
    let invalid_messages: Vec<Value> = (0..61)
        .map(|i| {
            json!({
                "sender": format!("user{i}@example.com"),
                "timestamp": "2026-09-14T09:00:00Z",
                "subject": null,
                "text": "hello"
            })
        })
        .collect();
    json!({
        "app": "Slack",
        "thread": "project-updates",
        "messages": invalid_messages
    })
    .to_string()
}

#[test]
fn synthetic_decode_schema_invalid_extraction_fails_terminal_without_retries() {
    let test = TestRun::new("schema-invalid-extraction");
    let (body, validation) = oracle_fixture("calendar", &invalid_calendar_json());
    let factory = ScriptedFactory::new(move |request| match request.context.as_str() {
        "observe.describe.frame" => generated(request, category("calendar", "none")),
        "observe.describe.calendar" => {
            generated_with_finish(request, &body, "stop", validation.clone())
        }
        _ => default_response(request),
    });
    run_decoded(test.options(false, Vec::new()), &factory, decoded(&[1]))
        .expect("pipeline completes and latches row failure");

    let requests = factory.requests();
    let calendar_requests = phase_requests(&requests, "observe.describe.calendar");
    assert_eq!(
        calendar_requests.len(),
        1,
        "schema validation failure must be terminal without retries"
    );

    let rows = test.rows();
    assert_eq!(rows[0]["_solstone_processing"]["state"], "failed");
    assert_eq!(
        rows[0]["_solstone_processing"]["reason_code"],
        "analysis_failed"
    );

    let frame = rows
        .iter()
        .find(|row| row["frame_id"] == 1)
        .expect("frame 1");
    assert!(
        frame
            .get("content")
            .and_then(|c| c.get("calendar"))
            .is_none(),
        "invalid schema extraction must not be written to content"
    );
    let error = frame["error"].as_str().expect("error string present");
    assert!(
        error.starts_with("Schema validation failed for calendar:"),
        "error message must name the category: {error}"
    );
    assert!(
        error.contains("required"),
        "error must mention required constraint: {error}"
    );
    assert!(
        error.contains("maxItems") && error.contains("/events/0/guests"),
        "error must contain nested bound constraint and path: {error}"
    );
}

#[test]
fn synthetic_decode_schema_valid_advisory_writes_content_successfully() {
    let test = TestRun::new("schema-valid-advisory");
    let (body, validation) = oracle_fixture("calendar", &valid_calendar_json());
    assert_eq!(
        validation.as_ref().and_then(|v| v.get("valid")),
        Some(&Value::Bool(true))
    );
    let factory = ScriptedFactory::new(move |request| match request.context.as_str() {
        "observe.describe.frame" => generated(request, category("calendar", "none")),
        "observe.describe.calendar" => {
            generated_with_finish(request, &body, "stop", validation.clone())
        }
        _ => default_response(request),
    });
    run_decoded(test.options(false, Vec::new()), &factory, decoded(&[1]))
        .expect("pipeline completes successfully");

    let rows = test.rows();
    assert_eq!(rows[0]["_solstone_processing"]["state"], "analyzed");
    let frame = rows
        .iter()
        .find(|row| row["frame_id"] == 1)
        .expect("frame 1");
    assert!(frame.get("error").is_none());
    assert_eq!(frame["content"]["calendar"]["app"], "Google Calendar");
}

#[test]
fn synthetic_decode_absent_schema_validation_accepts_json_content() {
    let test = TestRun::new("absent-schema-validation");
    let factory = ScriptedFactory::new(|request| match request.context.as_str() {
        "observe.describe.frame" => generated(request, category("messaging", "none")),
        _ => default_response(request),
    });
    run_decoded(test.options(false, Vec::new()), &factory, decoded(&[1]))
        .expect("absent schema_validation accepts");

    let rows = test.rows();
    assert_eq!(rows[0]["_solstone_processing"]["state"], "analyzed");
    let frame = rows
        .iter()
        .find(|row| row["frame_id"] == 1)
        .expect("frame 1");
    assert!(frame.get("error").is_none());
    assert_eq!(frame["content"]["messaging"]["ok"], true);
}

#[test]
fn synthetic_decode_mixed_success_and_schema_failure_keeps_success_content_and_latches_error() {
    let test = TestRun::new("mixed-success-schema-fail");
    let (calendar_body, calendar_val) = oracle_fixture("calendar", &invalid_calendar_json());
    let factory = ScriptedFactory::new(move |request| match request.context.as_str() {
        "observe.describe.frame" => generated(request, category("code", "calendar")),
        "observe.describe.code" => generated(request, "# markdown code extracted"),
        "observe.describe.calendar" => {
            generated_with_finish(request, &calendar_body, "stop", calendar_val.clone())
        }
        _ => default_response(request),
    });
    run_decoded(test.options(false, Vec::new()), &factory, decoded(&[1]))
        .expect("pipeline completes with mixed row outcome");

    let rows = test.rows();
    assert_eq!(rows[0]["_solstone_processing"]["state"], "failed");
    let frame = rows
        .iter()
        .find(|row| row["frame_id"] == 1)
        .expect("frame 1");
    assert_eq!(frame["content"]["code"], "# markdown code extracted");
    assert!(
        frame
            .get("content")
            .and_then(|c| c.get("calendar"))
            .is_none(),
        "failed category must be absent from content"
    );
    let error = frame["error"].as_str().expect("error string present");
    assert!(
        error.starts_with("Schema validation failed for calendar:"),
        "error must be calendar schema failure: {error}"
    );
}

#[test]
fn synthetic_decode_double_schema_failure_latches_first_error_and_suppresses_second() {
    let test = TestRun::new("double-schema-fail");
    let (calendar_body, calendar_val) = oracle_fixture("calendar", &invalid_calendar_json());
    let (messaging_body, messaging_val) = oracle_fixture("messaging", &invalid_messaging_json());
    let factory = ScriptedFactory::new(move |request| match request.context.as_str() {
        "observe.describe.frame" => generated(request, category("calendar", "messaging")),
        "observe.describe.calendar" => {
            generated_with_finish(request, &calendar_body, "stop", calendar_val.clone())
        }
        "observe.describe.messaging" => {
            generated_with_finish(request, &messaging_body, "stop", messaging_val.clone())
        }
        _ => default_response(request),
    });
    run_decoded(test.options(false, Vec::new()), &factory, decoded(&[1]))
        .expect("pipeline completes with double schema failure");

    let rows = test.rows();
    assert_eq!(rows[0]["_solstone_processing"]["state"], "failed");
    let frame = rows
        .iter()
        .find(|row| row["frame_id"] == 1)
        .expect("frame 1");
    assert!(
        frame
            .get("content")
            .and_then(|c| c.get("calendar"))
            .is_none(),
        "calendar must be absent from content"
    );
    assert!(
        frame
            .get("content")
            .and_then(|c| c.get("messaging"))
            .is_none(),
        "messaging must be absent from content"
    );
    let error = frame["error"].as_str().expect("error string present");
    assert!(
        error.starts_with("Schema validation failed for calendar:"),
        "error must latch first category failure (calendar): {error}"
    );
    assert!(
        error.contains("/events/0/guests"),
        "error must contain first category's nested constraint: {error}"
    );
    assert!(
        !error.contains("/messages"),
        "error must suppress second category's error details: {error}"
    );
}

#[test]
fn writer_commit_admits_unchanged_success_and_empty_but_refuses_stale_or_deleted_input() {
    use solstone_core_journal_io::{LockOptions, hold_lock};
    for frames in [vec![], vec![1]] {
        for mutation in ["unchanged", "bytes", "deleted", "missing", "replaced"] {
            let run = TestRun::new("writer-commit");
            let factory = ScriptedFactory::new(default_response);
            let result = super::run_with_decoder(run.options(false, Vec::new()), &factory, || {
                let options = LockOptions {
                    timeout: Duration::ZERO,
                    ..LockOptions::default()
                };
                // The whole attempt excludes another writer; inference/decode
                // does not retain the short segment mutation lock.
                assert!(hold_lock(run.artifact(), options).is_err());
                assert!(hold_lock(&run.root, options).is_ok());
                match mutation {
                    "bytes" => {
                        let mut bytes = fs::read(&run.video).unwrap();
                        bytes[0] ^= 1;
                        fs::write(&run.video, bytes).unwrap();
                    }
                    "deleted" => fs::write(run.root.join("tombstone.json"), b"{}").unwrap(),
                    "missing" => fs::remove_file(&run.video).unwrap(),
                    "replaced" => {
                        let bytes = fs::read(&run.video).unwrap();
                        fs::remove_file(&run.video).unwrap();
                        fs::write(&run.video, bytes).unwrap();
                    }
                    _ => (),
                }
                decoded(&frames)
            });
            if mutation == "unchanged" {
                result.unwrap();
                let rows = run.rows();
                assert_eq!(rows[0]["_solstone_processing"]["handler"], "describe");
                assert_eq!(
                    rows[0]["_solstone_processing"]["state"],
                    if frames.is_empty() {
                        "empty"
                    } else {
                        "analyzed"
                    }
                );
            } else {
                assert!(result.is_err(), "{mutation}");
                assert!(!run.artifact().exists(), "{mutation}");
            }
        }
    }
}

#[test]
fn owner_retry_reaches_describe_writer_and_keeps_retained_partial_rows() {
    use solstone_core_processing_record::vocab;
    use solstone_core_system::work_retry::{self, raw};
    if std::env::var_os("DESCRIBE_RETRY_TEST_CHILD").is_none() {
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "pipeline::pipeline_tests::owner_retry_reaches_describe_writer_and_keeps_retained_partial_rows", "--nocapture"])
            .env("DESCRIBE_RETRY_TEST_CHILD", "1").output().unwrap();
        assert!(
            status.status.success(),
            "{}",
            String::from_utf8_lossy(&status.stderr)
        );
        assert!(
            String::from_utf8_lossy(&status.stdout).contains("1 passed"),
            "{}",
            String::from_utf8_lossy(&status.stdout)
        );
        return;
    }
    let mut run = TestRun::new("owner-retry");
    run.video = run
        .journal
        .join("chronicle")
        .join("20260101")
        .join("desktop")
        .join("120000_300")
        .join("screen.webm");
    fs::create_dir_all(run.video.parent().unwrap()).unwrap();
    fs::write(&run.video, "synthetic video bytes").unwrap();
    let factory = ScriptedFactory::new(default_response);
    let header = json!({"raw":"screen.webm","_solstone_processing":{"schema":"solstone.processing.v1","state":"failed","handler":"describe","reason_code":"analysis_failed","attempts":3}});
    fs::write(run.artifact(), format!("{header}\n")).unwrap();
    // Use the owning vocabulary, so this fixture detects schema drift.
    rewrite_header(&run.artifact(), |h| {
        h["_solstone_processing"]["schema"] = json!(vocab::SCHEMA)
    });
    run_decoded(run.options(false, vec![]), &factory, decoded(&[1])).unwrap();
    assert!(factory.requests().is_empty());
    let evidence = raw::inspect_output(&run.journal, &run.artifact())
        .unwrap()
        .unwrap();
    raw::observe(&run.journal, &evidence).unwrap();
    work_retry::request(&run.journal, &evidence.unit).unwrap();
    let id = evidence.unit.id().unwrap();
    let attempt = work_retry::read(&run.journal, &id)
        .unwrap()
        .unwrap()
        .permission(&evidence.input, &[])
        .unwrap();
    temp_env::with_vars(
        [
            (raw::JOURNAL_ENV, Some(run.journal.to_str().unwrap())),
            (raw::UNIT_ENV, Some(id.as_str())),
            (raw::CAUSE_ENV, Some(attempt.cause.as_str())),
            (
                raw::ATTEMPT_ENV,
                Some(serde_json::to_string(&attempt).unwrap().as_str()),
            ),
        ],
        || {
            run_decoded(run.options(false, vec![]), &factory, decoded(&[1])).unwrap();
            assert!(!factory.requests().is_empty());
        },
    );
    assert_eq!(run.rows()[0]["_solstone_processing"]["state"], "analyzed");
    raw::finish_output(&run.journal, &evidence.unit, &attempt).unwrap();
    assert!(!work_retry::read(&run.journal, &id).unwrap().unwrap().held);
    let calls = factory.requests().len();
    run_decoded(run.options(false, vec![]), &factory, decoded(&[1])).unwrap();
    assert_eq!(factory.requests().len(), calls);
    // Main's retained-partial-reading path must publish this attempt's receipt
    // too, without replacing its rows with an empty decode failure.
    let body = artifact_body(&run.artifact());
    rewrite_header(&run.artifact(), |h| {
        let record = &mut h["_solstone_processing"];
        record["state"] = json!("failed");
        record["reason_code"] = json!("analysis_failed");
        record["attempts"] = json!(3);
    });
    let evidence = raw::inspect_output(&run.journal, &run.artifact())
        .unwrap()
        .unwrap();
    raw::observe(&run.journal, &evidence).unwrap();
    work_retry::request(&run.journal, &evidence.unit).unwrap();
    let attempt = work_retry::read(&run.journal, &id)
        .unwrap()
        .unwrap()
        .permission(&evidence.input, &[])
        .unwrap();
    temp_env::with_vars(
        [
            (raw::JOURNAL_ENV, Some(run.journal.to_str().unwrap())),
            (raw::UNIT_ENV, Some(id.as_str())),
            (raw::CAUSE_ENV, Some(attempt.cause.as_str())),
            (
                raw::ATTEMPT_ENV,
                Some(serde_json::to_string(&attempt).unwrap().as_str()),
            ),
        ],
        || {
            run_decoded(
                run.options(false, vec![]),
                &factory,
                DescribeResult {
                    decode_failed: true,
                    ..DescribeResult::default()
                },
            )
            .unwrap();
        },
    );
    assert_eq!(artifact_body(&run.artifact()), body);
    raw::finish_output(&run.journal, &evidence.unit, &attempt).unwrap();
    let record = work_retry::read(&run.journal, &id).unwrap().unwrap();
    assert!(record.held);
    assert!(record.attempt.is_none());
}

#[test]
fn ocr_saved_record_and_faults_preserve_actual_pipeline_requests_and_verdicts() {
    use crate::screen_ocr::{OcrFailure, OcrWorker, OcrWorkerFactory, RawOccurrence};
    struct Worker {
        failure: Option<OcrFailure>,
        ordinal: u64,
    }
    impl OcrWorker for Worker {
        fn recognize(&mut self, _: &[u8]) -> Result<Vec<RawOccurrence>, OcrFailure> {
            if let Some(failure) = self.failure {
                return Err(failure);
            }
            self.ordinal += 1;
            Ok(vec![RawOccurrence {
                line_order: 0,
                text: format!("extra literal {}", self.ordinal),
                confidence: Some(0.9),
                geometry: Vec::new(),
                recurrence: 0,
            }])
        }
    }
    struct Ocr {
        available: bool,
        failure: Option<OcrFailure>,
    }
    impl OcrWorkerFactory for Ocr {
        fn recipe_id(&mut self) -> String {
            "authored-test-recipe".to_owned()
        }
        fn create(&mut self) -> Result<Option<Box<dyn OcrWorker>>, OcrFailure> {
            Ok(self.available.then(|| {
                Box::new(Worker {
                    failure: self.failure,
                    ordinal: 0,
                }) as Box<dyn OcrWorker>
            }))
        }
    }
    fn rows(test: &TestRun) -> Vec<Value> {
        if !test.artifact().exists() {
            return Vec::new();
        }
        test.rows().into_iter().map(|row| {
            if row.get("_solstone_processing").is_some() {
                json!({"state":row["_solstone_processing"]["state"], "reason":row["_solstone_processing"]["reason_code"]})
            } else {
                json!({"frame_id":row["frame_id"],"timestamp":row["timestamp"],"analysis":row["analysis"],"content":row["content"],"enhanced":row["enhanced"],"error":row["error"],"pending":row["pending"]})
            }
        }).collect()
    }
    for mode in [
        "success",
        "all-c-failed",
        "provider-blocked",
        "extraction-blocked",
    ] {
        let mut baseline = None;
        for (available, failure) in [
            (false, None),
            (true, None),
            (true, Some(OcrFailure::Protocol)),
            (true, Some(OcrFailure::Timeout)),
        ] {
            let mut test = TestRun::new("ocr-paired");
            let segment = test
                .journal
                .join("chronicle")
                .join("20261020")
                .join("desktop")
                .join("090000_300");
            fs::create_dir_all(&segment).unwrap();
            test.video = segment.join("a_screen.webm");
            fs::write(&test.video, "authored raw input").unwrap();
            let factory = ScriptedFactory::new(move |request| {
                if mode == "provider-blocked"
                    || (mode == "extraction-blocked"
                        && request.context.starts_with("observe.describe.")
                        && request.context != "observe.describe.frame")
                {
                    return no_engine(request);
                }
                if mode == "all-c-failed" && request.context == "observe.describe.frame" {
                    return refused(request, false, false, None);
                }
                default_response(request)
            });
            let mut options = test.options(false, vec!["model-only redaction rule".to_owned()]);
            options.max_extractions = 1;
            let outcome = super::run_decoded_with_ocr_factory(
                options,
                &factory,
                decoded(&[1, 2, 3, 4]),
                &mut Ocr { available, failure },
            );
            let observation = (
                outcome.as_ref().err().map(|error| match error {
                    RunError::Blocked(_) => "blocked",
                    RunError::Cancelled => "cancelled",
                    RunError::Internal(_) => "internal",
                }),
                factory.requests(),
                rows(&test),
            );
            if let Some(expected) = &baseline {
                assert_eq!(&observation, expected, "mode {mode}");
            } else {
                baseline = Some(observation);
            }
            let public = segment.join("talents/screen_text.md");
            if mode != "success" {
                assert!(
                    !public.exists(),
                    "an unfinished Describe must not publish OCR: {mode}"
                );
                assert!(
                    solstone_core_indexer_todo::inspect(&test.journal)
                        .unwrap()
                        .keys
                        .is_empty()
                );
                continue;
            }
            if available && failure.is_none() {
                let record = fs::read_to_string(public).unwrap();
                assert!(
                    record.contains("extra literal 4"),
                    "even non-E/failed-C frames contribute in {mode}"
                );
                assert!(!record.contains("model-only redaction rule"));
                let pending = solstone_core_indexer_todo::inspect(&test.journal).unwrap();
                assert_eq!(
                    pending.keys,
                    vec!["20261020/desktop/090000_300/talents/screen_text.md"]
                );
            } else {
                assert!(!public.exists());
            }
        }
    }
}

#[test]
fn a_file_that_is_not_a_screen_is_refused_and_nothing_beside_it_changes() {
    let mut test = TestRun::new("wrong-input-kind");
    let words = b"{\"raw\":\"audio.flac\"}\n{\"start\":\"00:00:01\",\"text\":\"kept\"}\n";
    fs::write(test.root.join("audio.jsonl"), words).unwrap();
    for input in ["events.jsonl", "other.JSONL", "audio.flac", "audio.npz"] {
        test.video = test.root.join(input);
        fs::write(&test.video, words).unwrap();
        let entries = || {
            fs::read_dir(&test.root)
                .unwrap()
                .map(|entry| entry.unwrap().path())
                .filter(|path| path.is_file())
                .map(|path| (path.clone(), fs::read(path).unwrap()))
                .collect::<BTreeMap<_, _>>()
        };
        let before = entries();
        for redo in [false, true] {
            let factory = ScriptedFactory::new(default_response);
            let result = super::run_prepared(
                test.options(redo, Vec::new()),
                &factory,
                &super::SpawnScreenDetector,
                &mut crate::screen_ocr::MobileOcrGap,
                &|| false,
                None,
                super::DecodeStart::Video,
            );
            assert!(matches!(result, Err(RunError::Internal(_))), "{input}");
            assert!(factory.requests().is_empty());
            assert_eq!(entries(), before, "{input}, redo {redo}");
        }
    }
}

#[test]
fn cancellation_during_final_staging_preserves_the_previous_reading() {
    let test = TestRun::new("cancel-final-stage");
    let prior = b"previous successful reading\n";
    fs::write(test.artifact(), prior).unwrap();
    let prefix = crate::publication::StagedFile::stage_prefix(&test.artifact());
    let staging_exists = || {
        fs::read_dir(test.artifact().parent().unwrap())
            .unwrap()
            .filter_map(Result::ok)
            .any(|entry| entry.file_name().to_string_lossy().starts_with(&prefix))
    };
    let saw_staging = std::cell::Cell::new(false);
    let checkpoint = || {
        if staging_exists() {
            saw_staging.set(true);
            true
        } else {
            false
        }
    };
    let factory = ScriptedFactory::new(default_response);
    let mut ocr = crate::screen_ocr::MobileOcrGap;
    let result = super::run_prepared(
        test.options(true, Vec::new()),
        &factory,
        &super::SpawnScreenDetector,
        &mut ocr,
        &checkpoint,
        None,
        super::DecodeStart::Ready(decoded(&[1, 2, 3])),
    );
    assert!(matches!(result, Err(RunError::Cancelled)));
    assert!(
        saw_staging.get(),
        "the cancellation must happen after staging begins"
    );
    assert_eq!(fs::read(test.artifact()).unwrap(), prior);
    assert!(!staging_exists());
    assert!(
        !test
            .artifact()
            .parent()
            .unwrap()
            .join("talents/screen_text.md")
            .exists()
    );
}

struct LiteralOcr;
impl crate::screen_ocr::OcrWorker for LiteralOcr {
    fn recognize(
        &mut self,
        _: &[u8],
    ) -> Result<Vec<crate::screen_ocr::RawOccurrence>, crate::screen_ocr::OcrFailure> {
        Ok(vec![crate::screen_ocr::RawOccurrence {
            line_order: 0,
            text: "retained literal text".into(),
            confidence: Some(0.9),
            geometry: Vec::new(),
            recurrence: 0,
        }])
    }
}
impl crate::screen_ocr::OcrWorkerFactory for LiteralOcr {
    fn recipe_id(&mut self) -> String {
        "literal-recipe".into()
    }
    fn create(
        &mut self,
    ) -> Result<Option<Box<dyn crate::screen_ocr::OcrWorker>>, crate::screen_ocr::OcrFailure> {
        Ok(Some(Box::new(LiteralOcr)))
    }
}

fn ocr_test_run(name: &str) -> TestRun {
    let mut test = TestRun::new(name);
    let segment = test
        .journal
        .join("chronicle")
        .join("20261020")
        .join("desktop")
        .join("090000_300");
    fs::create_dir_all(&segment).unwrap();
    test.video = segment.join("screen.mp4");
    fs::write(&test.video, b"authored raw input").unwrap();
    test
}

#[test]
fn blocked_redo_retains_previous_ocr_and_index_effects() {
    let test = ocr_test_run("ocr-abort-preserve");
    let factory = ScriptedFactory::new(default_response);
    super::run_decoded_with_ocr_factory(
        test.options(false, Vec::new()),
        &factory,
        decoded(&[1, 2, 3]),
        &mut LiteralOcr,
    )
    .unwrap();
    let public = test.video.parent().unwrap().join("talents/screen_text.md");
    let before = fs::read(&public).unwrap();
    let artifact = fs::read(test.artifact()).unwrap();
    let queued = solstone_core_indexer_todo::inspect(&test.journal)
        .unwrap()
        .keys;
    let blocked = ScriptedFactory::new(|request| {
        if request.context == "observe.extract.selection" {
            no_engine(request)
        } else {
            default_response(request)
        }
    });
    let result = super::run_decoded_with_ocr_factory(
        test.options(true, Vec::new()),
        &blocked,
        decoded(&[1, 2, 3]),
        &mut LiteralOcr,
    );
    assert!(matches!(result, Err(RunError::Blocked(_))));
    assert_eq!(fs::read(public).unwrap(), before);
    assert_eq!(fs::read(test.artifact()).unwrap(), artifact);
    assert_eq!(
        solstone_core_indexer_todo::inspect(&test.journal)
            .unwrap()
            .keys,
        queued
    );
}

type Answer = fn(&GenerateRequest) -> SessionCompletion;

/// One frame showing a chat beside some code. The chat reads cleanly unless `chat` says otherwise.
fn chat_beside_code(chat: Option<Answer>, code: Answer) -> ScriptedFactory {
    ScriptedFactory::new(move |request| match request.context.as_str() {
        "observe.describe.frame" => generated(request, category("messaging", "code")),
        "observe.describe.messaging" => chat.unwrap_or(default_response)(request),
        "observe.describe.code" => code(request),
        _ => default_response(request),
    })
}

fn refuse_once(request: &GenerateRequest) -> SessionCompletion {
    refused(request, false, false, None)
}

fn describe_one_frame(
    test: &TestRun,
    factory: &ScriptedFactory,
    checkpoint: &dyn Fn() -> bool,
) -> Result<(), RunError> {
    super::run_prepared(
        test.options(false, Vec::new()),
        factory,
        &super::SpawnScreenDetector,
        &mut LiteralOcr,
        checkpoint,
        None,
        super::DecodeStart::Ready(decoded(&[1])),
    )
}

/// Every file beside the recording, by path. A run leaves its empty lock files behind.
fn saved_files(folder: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut files = BTreeMap::new();
    for entry in fs::read_dir(folder).expect("read segment") {
        let path = entry.expect("segment entry").path();
        if path.is_dir() {
            files.extend(saved_files(&path));
        } else if path.extension().is_none_or(|extension| extension != "lock") {
            files.insert(path.clone(), fs::read(&path).expect("read saved file"));
        }
    }
    files
}

#[test]
fn a_category_ends_the_same_on_a_new_row_and_on_one_kept_from_before() {
    const KEY: &str = "observe.describe:provider_key_missing";
    let coded: Answer = |request| refused(request, false, true, Some("provider_key_missing"));
    let lost: Answer = |request| {
        SessionCompletion::Failure(SessionFailure {
            id: request.id.clone().expect("request id"),
            reason: SessionFailureReason::ChildExited,
            retryable: false,
            blocking: true,
        })
    };
    let cancelled: Answer = |_| SessionCompletion::Response(GenerateResponse::Cancelled);
    let cut_off: Answer =
        |request| generated_with_finish(request, "let kept = 1;\nlet cut", "length", None);
    // The answer for the code beside the chat, whether the run is stopped while that answer
    // is on its way back, and how the run ends.
    let cases: [(&str, Answer, bool, &str); 10] = [
        ("read", default_response, false, "saved"),
        ("cut off", cut_off, false, "saved"),
        ("failed", refuse_once, false, "saved"),
        (
            "blocked with a code",
            coded,
            false,
            "blocked: provider_key_missing",
        ),
        ("blocked without one", no_engine, false, "blocked"),
        ("session lost", lost, false, "blocked"),
        ("cancelled", cancelled, false, "cancelled"),
        ("stopped, then a code", coded, true, "cancelled"),
        ("stopped, then no code", no_engine, true, "cancelled"),
        ("stopped, then lost", lost, true, "cancelled"),
    ];
    for (case, answer, stop, ending) in cases {
        for kept in [false, true] {
            let what = format!("{case}, {}", if kept { "kept row" } else { "new row" });
            let test = ocr_test_run("category-ending");
            let folder = test.video.parent().unwrap();
            if kept {
                describe_one_frame(&test, &chat_beside_code(None, refuse_once), &|| false)
                    .expect("the first run keeps the chat");
                assert_eq!(
                    test.rows()[1]["content"],
                    json!({"messaging": {"ok": true}})
                );
            }
            let before = saved_files(folder);
            let factory = chat_beside_code(None, answer);
            let result = describe_one_frame(&test, &factory, &|| {
                stop && !phase_requests(&factory.requests(), "observe.describe.code").is_empty()
            });
            let ended = match result {
                Ok(()) => "saved".to_owned(),
                Err(RunError::Blocked(None)) => "blocked".to_owned(),
                Err(RunError::Blocked(Some(code))) => format!("blocked: {code}"),
                Err(RunError::Cancelled) => "cancelled".to_owned(),
                Err(RunError::Internal(detail)) => panic!("{what}: {detail}"),
            };
            assert_eq!(ended, ending, "{what}");
            assert_eq!(
                factory.session.closes.load(Ordering::Relaxed),
                u64::from(!stop),
                "{what}: a stopped run leaves the session to its owner"
            );
            assert_eq!(
                history_file(&test.journal).exists() && !history_key_gone(&test.journal, KEY),
                ending == "blocked: provider_key_missing",
                "{what}: the owner is told only about a block they can fix"
            );
            if ending != "saved" {
                assert_eq!(saved_files(folder), before, "{what}: nothing saved changes");
                continue;
            }
            let row = test.rows().remove(1);
            assert_eq!(row["content"]["messaging"], json!({"ok": true}), "{what}");
            let asked = row["requests"]
                .as_array()
                .unwrap()
                .iter()
                .map(|request| request["category"].as_str().unwrap_or("frame").to_owned())
                .collect::<Vec<_>>();
            let expected: &[&str] = if kept {
                &["frame", "messaging", "code", "code"]
            } else {
                &["frame", "messaging", "code"]
            };
            assert_eq!(asked, expected, "{what}");
            let code = row["content"]["code"].as_str();
            let (error, receipts) = match case {
                "read" => {
                    assert_eq!(code, Some("# extracted markdown"), "{what}");
                    (Value::Null, Value::Null)
                }
                "cut off" => {
                    let code = code.expect("what was read before the cut");
                    assert!(code.starts_with("let kept = 1;"), "{what}: {code}");
                    assert!(!code.contains("let cut"), "{what}: {code}");
                    let receipt = format!("{:x}", Sha256::digest(code.as_bytes()));
                    (Value::Null, json!({"code": receipt}))
                }
                _ => {
                    assert_eq!(code, None, "{what}");
                    (json!("scripted refusal"), Value::Null)
                }
            };
            assert_eq!(row["error"], error, "{what}");
            assert_eq!(row["bounded_extractions"], receipts, "{what}");
        }
    }
}

#[test]
fn a_kept_row_missing_two_categories_reports_the_first_to_fail() {
    let test = ocr_test_run("category-first-error");
    describe_one_frame(
        &test,
        &chat_beside_code(Some(refuse_once), refuse_once),
        &|| false,
    )
    .expect("the first run saves the frame without either");
    let empty: Answer = |request| generated(request, "");
    let factory = chat_beside_code(Some(empty), empty);
    describe_one_frame(&test, &factory, &|| false).expect("the retry completes");
    let row = test.rows().remove(1);
    assert_eq!(row["content"], json!({}));
    let error = row["error"].as_str().expect("error");
    assert!(
        error.contains("for code"),
        "the first one read names the row's error: {error}"
    );
    let first = |context: &str| {
        factory
            .requests()
            .iter()
            .position(|request| request.context == context)
            .expect("category request")
    };
    assert!(
        first("observe.describe.code") < first("observe.describe.messaging"),
        "missing categories are read in the plan's order"
    );
}

#[test]
fn extraction_only_video_retry_retains_valid_ocr_and_completes() {
    let test = ocr_test_run("ocr-extraction-retry");
    fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/delayed_video_probe_screen.mp4"),
        &test.video,
    )
    .unwrap();
    let failed = ScriptedFactory::new(|request| {
        if request.context.starts_with("observe.describe.")
            && request.context != "observe.describe.frame"
        {
            refused(request, false, false, None)
        } else {
            default_response(request)
        }
    });
    solstone_core_push::remember_quiet(
        &test.journal,
        "observe.describe:provider_key_invalid",
        "Waiting on a provider",
        "The key needs a look",
        "/app/thinking",
    );
    super::run_prepared(
        test.options(false, Vec::new()),
        &failed,
        &super::SpawnScreenDetector,
        &mut LiteralOcr,
        &|| false,
        None,
        super::DecodeStart::Video,
    )
    .unwrap();
    assert_eq!(test.rows()[0]["_solstone_processing"]["state"], "failed");
    let waiting_id = history_id(&test.journal, "observe.describe:provider_key_invalid");
    assert_eq!(history_item_state(&test.journal, &waiting_id), "active");
    let public = test.video.parent().unwrap().join("talents/screen_text.md");
    let before = fs::read(&public).unwrap();
    assert!(String::from_utf8_lossy(&before).contains("retained literal text"));
    struct UnavailableOcr;
    impl crate::screen_ocr::OcrWorkerFactory for UnavailableOcr {
        fn recipe_id(&mut self) -> String {
            "literal-recipe".into()
        }
        fn create(
            &mut self,
        ) -> Result<Option<Box<dyn crate::screen_ocr::OcrWorker>>, crate::screen_ocr::OcrFailure>
        {
            Ok(None)
        }
    }
    let retry = ScriptedFactory::new(default_response);
    super::run_prepared(
        test.options(false, Vec::new()),
        &retry,
        &super::SpawnScreenDetector,
        &mut UnavailableOcr,
        &|| false,
        None,
        super::DecodeStart::Video,
    )
    .unwrap();
    assert_eq!(test.rows()[0]["_solstone_processing"]["state"], "analyzed");
    assert!(retry.requests().iter().any(|request| {
        request.context.starts_with("observe.describe.")
            && request.context != "observe.describe.frame"
    }));
    assert!(
        !retry
            .requests()
            .iter()
            .any(|r| r.context == "observe.describe.frame")
    );
    assert!(history_key_gone(
        &test.journal,
        "observe.describe:provider_key_invalid"
    ));
    assert_eq!(history_item_state(&test.journal, &waiting_id), "withdrawn");
    assert_eq!(fs::read(public).unwrap(), before);
    assert!(
        !solstone_core_indexer_todo::inspect(&test.journal)
            .unwrap()
            .keys
            .is_empty()
    );
}

#[test]
fn releasing_processed_frames_drops_png_capacity_beyond_the_window() {
    struct EmptyDetector;
    impl super::ScreenDetector for EmptyDetector {
        fn detect(&self, _: &[u8], _: &Path) -> Result<Value, String> {
            Ok(json!({"image":{"width":2,"height":2},"detections":[]}))
        }
    }
    let ids = (1..=12).collect::<Vec<_>>();
    let mut decoded = decoded(&ids);
    let mut categorized = decoded
        .qualified_frames
        .iter_mut()
        .map(|frame| {
            frame.png.reserve(128 * 1024);
            let mut png = frame.png.clone();
            png.reserve(128 * 1024);
            super::CategorizedRow {
                frame_id: frame.frame_id,
                timestamp: frame.timestamp,
                png,
                analysis: Some(json!({"primary":"media","secondary":"none","overlap":false})),
                error: None,
                requests: Vec::new(),
                detection: None,
            }
        })
        .collect::<Vec<_>>();
    assert!(ids.len() > crate::DescribeWorkBound::for_jobs(1).max_png_slots);
    let mut ocr = crate::screen_ocr::StreamingOcr::new();
    let released = super::release_held_frames(
        &mut categorized,
        &mut decoded,
        &mut None,
        &EmptyDetector,
        Path::new("."),
        &BTreeMap::new(),
        &None,
        "unused",
        &mut LiteralOcr,
        &mut ocr,
        &mut None,
        &ids.iter().copied().collect(),
        &|| false,
    )
    .unwrap();
    assert_eq!(released, ids.len());
    assert_eq!(ocr.fed(), ids.len());
    assert!(categorized.iter().all(|row| row.png.capacity() == 0));
    assert!(
        decoded
            .qualified_frames
            .iter()
            .all(|frame| frame.png.capacity() == 0)
    );
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
#[test]
fn optional_faces_fail_open_without_changing_screen_rows() {
    use crate::faces::tests::{warnings, with_models};
    struct ResetTiming;
    impl Drop for ResetTiming {
        fn drop(&mut self) {
            FIXED_TIMING.with(|fixed| fixed.set(false));
        }
    }
    FIXED_TIMING.with(|fixed| fixed.set(true));
    let _timing = ResetTiming;
    use crate::screen_ocr::{OcrFailure, OcrWorker, OcrWorkerFactory};
    struct FailingOcr;
    impl OcrWorker for FailingOcr {
        fn recognize(&mut self, _: &[u8]) -> Result<Vec<crate::RawOccurrence>, OcrFailure> {
            Err(OcrFailure::Protocol)
        }
    }
    impl OcrWorkerFactory for FailingOcr {
        fn recipe_id(&mut self) -> String {
            "failing-face-ocr".into()
        }
        fn create(&mut self) -> Result<Option<Box<dyn OcrWorker>>, OcrFailure> {
            Ok(Some(Box::new(Self)))
        }
    }
    fn meeting(request: &GenerateRequest) -> SessionCompletion {
        match request.context.as_str() {
            "observe.describe.frame" => generated(request, category("meeting", "none")),
            "observe.describe.meeting" => generated(request, json!({"participants":[{"name":"Synthetic Person","video":true,"box_2d":[0,0,1000,1000]}]}).to_string()),
            _ => default_response(request),
        }
    }
    for mode in [
        "success",
        "model_open",
        "ocr_fallback",
        "disabled",
        "publication",
        "prepare",
    ] {
        let test = TestRun::new("faces-optional");
        fs::create_dir(test.journal.join("config")).unwrap();
        let config = test.journal.join("config/journal.json");
        fs::write(&config, br#"{"faces":{"enabled":false}}"#).unwrap();
        let mut ocr: Box<dyn OcrWorkerFactory> = if mode == "ocr_fallback" {
            Box::new(FailingOcr)
        } else {
            Box::new(LiteralOcr)
        };
        let mut run = |checkpoint: &dyn Fn() -> bool| {
            super::run_prepared(
                test.options(true, Vec::new()),
                &ScriptedFactory::new(meeting),
                &super::SpawnScreenDetector,
                ocr.as_mut(),
                checkpoint,
                None,
                super::DecodeStart::Ready(decoded(&[1, 2])),
            )
        };
        run(&|| false).unwrap();
        let body = artifact_body(&test.artifact());
        assert!(
            body.contains("Synthetic Person"),
            "fixture must exercise meeting faces"
        );
        let digest = crate::faces::screen_body_digest(&test.artifact()).unwrap();
        let manifest = crate::faces::sidecar_path(&test.video);
        // This old set must be retired when a replacement screen is published.
        fs::write(&manifest, b"old face manifest\n").unwrap();
        fs::write(&config, br#"{"faces":{"enabled":true}}"#).unwrap();
        let changed = std::cell::Cell::new(false);
        let checkpoint = || {
            if !changed.get() {
                let stage_prefix = crate::publication::StagedFile::stage_prefix(&test.artifact());
                let screen_staging = fs::read_dir(&test.root).unwrap().any(|entry| {
                    entry
                        .unwrap()
                        .file_name()
                        .to_string_lossy()
                        .starts_with(&stage_prefix)
                });
                if screen_staging {
                    if mode == "disabled" {
                        fs::write(&config, br#"{"faces":{"enabled":false}}"#).unwrap();
                    } else if mode == "publication" {
                        // Make manifest installation fail after payloads land.
                        fs::remove_file(&manifest).unwrap();
                        fs::create_dir(&manifest).unwrap();
                    }
                    changed.set(true);
                }
                if mode == "prepare" {
                    // A plain file cannot be the crop directory inspected by prepare.
                    let crops = manifest.with_file_name(format!(
                        "{}-crops",
                        manifest.file_stem().unwrap().to_string_lossy()
                    ));
                    if !crops.exists() {
                        fs::write(crops, b"obstruction").unwrap();
                    }
                }
            }
            false
        };
        let (result, logged) = warnings(|| with_models(mode == "model_open", || run(&checkpoint)));
        result.unwrap();
        assert_eq!(artifact_body(&test.artifact()), body, "mode {mode}");
        assert_eq!(
            crate::faces::screen_body_digest(&test.artifact()).unwrap(),
            digest,
            "mode {mode}"
        );
        if mode == "success" {
            assert!(manifest.is_file());
            let header: Value = serde_json::from_str(
                fs::read_to_string(&manifest)
                    .unwrap()
                    .lines()
                    .next()
                    .unwrap(),
            )
            .unwrap();
            assert_eq!(header["screen_body_sha256"], digest);
        } else {
            assert!(!manifest.exists(), "mode {mode}");
            let prefix = manifest.file_stem().unwrap().to_string_lossy();
            assert!(
                fs::read_dir(&test.root).unwrap().all(|entry| {
                    !entry
                        .unwrap()
                        .file_name()
                        .to_string_lossy()
                        .starts_with(prefix.as_ref())
                }),
                "no partial face payloads may survive mode {mode}"
            );
            assert!(
                logged.iter().any(|line| line.ends_with(mode)),
                "mode {mode}: {logged:?}"
            );
            assert!(logged.iter().all(|line| !line.contains("Synthetic Person")
                && !line.contains("private/model/path")
                && !line.contains(test.root.to_str().unwrap())));
        }
    }
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn meeting_response(request: &GenerateRequest) -> SessionCompletion {
    match request.context.as_str() {
        "observe.describe.frame" => generated(request, category("meeting", "none")),
        "observe.describe.meeting" => generated(
            request,
            json!({"participants":[{"name":"Synthetic Person","video":true,"box_2d":[0,0,1000,1000]}]})
                .to_string(),
        ),
        _ => default_response(request),
    }
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn describe_with_faces(
    test: &TestRun,
    plan: fn(&GenerateRequest) -> SessionCompletion,
) -> Result<(), RunError> {
    super::run_prepared(
        test.options(true, Vec::new()),
        &ScriptedFactory::new(plan),
        &super::SpawnScreenDetector,
        &mut LiteralOcr,
        &|| false,
        None,
        super::DecodeStart::Ready(decoded(&[1, 2])),
    )
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn hold_face_model(test: &TestRun) -> solstone_core_journal_io::FileLock {
    solstone_core_journal_io::hold_lock(
        test.journal.join("health").join("face-inference"),
        solstone_core_journal_io::LockOptions {
            timeout: Duration::ZERO,
            ..Default::default()
        },
    )
    .expect("hold the face model as backfill would")
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
#[test]
fn live_describe_claims_the_face_model_when_a_meeting_frame_opens_it() {
    let test = TestRun::new("faces-claim");
    let (result, probe) = crate::faces::tests::with_probing_models(&test.journal, || {
        describe_with_faces(&test, meeting_response)
    });
    result.unwrap();
    assert!(artifact_body(&test.artifact()).contains("Synthetic Person"));
    assert_eq!((probe.opened, probe.closed), (1, 1));
    assert!(
        probe.model_held_at_open,
        "lease taken before the models open"
    );
    assert!(probe.live_held_at_open);
    assert!(probe.backfill_refused_in_frame);
    assert!(
        probe.live_held_at_close,
        "sessions close before the lease is released"
    );
    assert!(crate::faces::sidecar_path(&test.video).is_file());
    assert!(solstone_core_segment::face_backfill::backfill_lease(&test.journal).is_ok());
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
#[test]
fn describe_without_meetings_publishes_faces_while_backfill_holds_the_model() {
    let test = TestRun::new("faces-no-meeting");
    let held = hold_face_model(&test);
    describe_with_faces(&test, default_response).unwrap();
    drop(held);
    let manifest = fs::read_to_string(crate::faces::sidecar_path(&test.video))
        .expect("an empty face manifest is published");
    assert_eq!(manifest.lines().count(), 1, "header only: no meeting faces");
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
#[test]
fn busy_face_model_refuses_photo_queries_but_meeting_describe_still_publishes_its_screen() {
    use crate::faces::{
        PhotoQueryError, query_photo_faces, query_photo_faces_batch, tests::warnings,
    };

    // All three live users wait for the same backfill lease. The photo
    // doesn't exist, so opening it before taking the lease would fail.
    let test = TestRun::new("faces-busy");
    let held = hold_face_model(&test);
    let journal = test.journal.as_path();
    let image = journal.join("photo.jpg");
    let (result, logged) = std::thread::scope(|scope| {
        let single = scope.spawn(|| query_photo_faces(&image, Some(journal), false));
        let batch = scope
            .spawn(|| query_photo_faces_batch(std::slice::from_ref(&image), Some(journal), false));
        let meeting = warnings(|| describe_with_faces(&test, meeting_response));
        assert!(matches!(
            single.join().unwrap(),
            Err(PhotoQueryError::Busy(_))
        ));
        assert!(matches!(
            batch.join().unwrap(),
            Err(PhotoQueryError::Busy(_))
        ));
        meeting
    });
    drop(held);
    result.unwrap();
    assert!(artifact_body(&test.artifact()).contains("Synthetic Person"));
    assert!(!crate::faces::sidecar_path(&test.video).exists());
    assert!(
        logged.iter().any(|line| line.ends_with("model_lease")),
        "{logged:?}"
    );
}

/// Moves `test` to a segment of one stream on one day, recording the same screen.
fn carry_segment(test: &mut TestRun, segment: &str) {
    let dir = test
        .journal
        .join("chronicle")
        .join("20261020")
        .join("desktop")
        .join(segment);
    fs::create_dir_all(&dir).unwrap();
    test.video = dir.join("screen.webm");
    fs::write(&test.video, format!("raw input {segment}")).unwrap();
}

/// A decode whose first frame matched the previous segment's last kept frame, then kept
/// `kept`.
fn carried_start(kept: &[u64]) -> DescribeResult {
    let mut result = decoded(kept);
    result.first_hash = Some(0x15);
    if kept.is_empty() {
        result.last_hash = None;
    }
    result.carried_frame = Some((1, 0.0));
    result
}

/// Describes the current segment with the literal screen-text reader; returns the model
/// requests made.
fn describe_segment(
    test: &TestRun,
    options: DescribeOptions<'_>,
    decoded: DescribeResult,
) -> Vec<GenerateRequest> {
    let factory = ScriptedFactory::new(default_response);
    super::run_decoded_with_ocr_factory(options, &factory, decoded, &mut LiteralOcr)
        .unwrap_or_else(|error| panic!("{} describes: {error:?}", test.video.display()));
    factory.requests()
}

fn screen_text_frames(test: &TestRun) -> Vec<u64> {
    crate::screen_ocr::load_segment_sidecars(test.video.parent().unwrap())
        .iter()
        .flat_map(|sidecar| sidecar.frames.iter().map(|frame| frame.frame_id))
        .collect()
}

fn frame_requests(requests: &[GenerateRequest]) -> usize {
    phase_requests(requests, "observe.describe.frame").len()
}

#[test]
fn an_unchanged_screen_carries_its_description_across_segments_without_model_calls() {
    let mut test = TestRun::new("carry");
    carry_segment(&mut test, "090000_300");
    let requests = describe_segment(&test, test.options(false, Vec::new()), decoded(&[1, 2]));
    assert_eq!(frame_requests(&requests), 2);
    assert_eq!(screen_text_frames(&test), [1, 2]);
    let described = test.rows()[2].clone();

    // Carried whole: one row, a copy of the last described frame, and no model calls.
    carry_segment(&mut test, "090500_300");
    let requests = describe_segment(&test, test.options(false, Vec::new()), carried_start(&[]));
    assert!(requests.is_empty());
    let rows = test.rows();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["_solstone_processing"]["state"], "analyzed");
    assert_eq!(rows[0]["_solstone_processing"]["reason_code"], "ok");
    assert_eq!(rows[0]["first_hash"], "0000000000000015");
    assert_eq!(rows[0]["last_hash"], "0000000000000014");
    assert_eq!(rows[0]["qualified_count"], 1);
    assert_eq!(rows[1]["frame_id"], 1);
    assert_eq!(rows[1]["timestamp"], 0.0);
    assert_eq!(rows[1]["requests"], json!([]));
    assert_eq!(
        rows[1]["carried_from"],
        json!({"segment": "090000_300", "frame_id": 2})
    );
    for field in ["analysis", "content", "enhanced"] {
        assert_eq!(rows[1][field], described[field], "{field}");
    }
    assert!(screen_text_frames(&test).is_empty());

    // Carried again: the copy still names the segment that was described.
    carry_segment(&mut test, "091000_300");
    let requests = describe_segment(&test, test.options(false, Vec::new()), carried_start(&[]));
    assert!(requests.is_empty());
    let rows = test.rows();
    assert_eq!(rows[0]["last_hash"], "0000000000000014");
    assert_eq!(
        rows[1]["carried_from"],
        json!({"segment": "090000_300", "frame_id": 2})
    );
    assert_eq!(rows[1]["analysis"], described["analysis"]);

    // Carried, then changed: the copy comes first and only the new frame is described.
    carry_segment(&mut test, "091500_300");
    let requests = describe_segment(&test, test.options(false, Vec::new()), carried_start(&[2]));
    assert_eq!(frame_requests(&requests), 1);
    let rows = test.rows();
    assert_eq!(rows[0]["_solstone_processing"]["state"], "analyzed");
    assert_eq!(rows[0]["first_hash"], "0000000000000015");
    assert_eq!(rows[0]["last_hash"], "0000000000000014");
    assert_eq!(rows[0]["qualified_count"], 2);
    let ids = rows[1..]
        .iter()
        .map(|row| row["frame_id"].as_u64().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(ids, [1, 2]);
    assert!(rows[1].get("carried_from").is_some());
    assert!(rows[2].get("carried_from").is_none());
    // Screen text is recorded only for the frame read here, never for the copy.
    assert_eq!(screen_text_frames(&test), [2]);
    let body = artifact_body(&test.artifact());

    // A retry keeps the copy and the described frame, and asks the model nothing again.
    rewrite_header(&test.artifact(), |header| {
        header["_solstone_processing"]["state"] = json!("failed");
        header["_solstone_processing"]["reason_code"] = json!("analysis_failed");
        header["_solstone_processing"]["attempts"] = json!(1);
    });
    let requests = describe_segment(&test, test.options(false, Vec::new()), carried_start(&[2]));
    assert_eq!(frame_requests(&requests), 0);
    assert_eq!(test.rows()[0]["_solstone_processing"]["state"], "analyzed");
    assert_eq!(artifact_body(&test.artifact()), body);
}

/// As `carry_segment`, for a recorder that puts the segment key in front of each file name.
fn keyed_segment(test: &mut TestRun, segment: &str, display: u32) {
    carry_segment(test, segment);
    let video = test
        .video
        .with_file_name(format!("{segment}_display_{display}_screen.mp4"));
    fs::rename(&test.video, &video).unwrap();
    test.video = video;
}

#[test]
fn a_screen_named_with_its_segment_key_carries_from_the_same_screen() {
    let mut test = TestRun::new("carry-keyed");
    // Two displays, the second with one more frame, so a copy shows which it came from.
    for (display, frames) in [(1, vec![1, 2]), (5, vec![1, 2, 3])] {
        keyed_segment(&mut test, "090000_300", display);
        describe_segment(&test, test.options(false, Vec::new()), decoded(&frames));
    }
    for segment in ["090500_300", "091000_300"] {
        for (display, last) in [(1, 2), (5, 3)] {
            keyed_segment(&mut test, segment, display);
            let requests =
                describe_segment(&test, test.options(false, Vec::new()), carried_start(&[]));
            assert!(requests.is_empty(), "{segment} display {display}");
            assert_eq!(
                test.rows()[1]["carried_from"],
                json!({"segment": "090000_300", "frame_id": last}),
                "{segment} display {display}"
            );
        }
    }
}

#[test]
fn a_keyed_screen_carries_only_when_one_earlier_output_is_its_own() {
    let mut test = TestRun::new("carry-keyed-other");
    keyed_segment(&mut test, "090000_300", 5);
    describe_segment(&test, test.options(false, Vec::new()), decoded(&[1, 2]));
    let other_display = test.artifact();

    // The segment before recorded display 5 only, so display 1 starts on its own.
    keyed_segment(&mut test, "090500_300", 1);
    describe_segment(&test, test.options(false, Vec::new()), carried_start(&[]));
    assert_eq!(test.rows().len(), 1);
    assert_eq!(test.rows()[0]["_solstone_processing"]["state"], "empty");

    // Two outputs that are both display 5: neither is chosen.
    let second = other_display.with_file_name("085959_300_display_5_screen.jsonl");
    fs::copy(&other_display, &second).unwrap();
    keyed_segment(&mut test, "090500_300", 5);
    describe_segment(&test, test.options(false, Vec::new()), carried_start(&[]));
    assert_eq!(test.rows().len(), 1);

    fs::remove_file(&second).unwrap();
    describe_segment(&test, test.options(true, Vec::new()), carried_start(&[]));
    assert!(test.rows()[1].get("carried_from").is_some());
}

#[test]
fn a_screen_without_a_usable_predecessor_is_described_on_its_own() {
    fn expect_fallback(test: &TestRun, options: DescribeOptions<'_>, case: &str) {
        let requests = describe_segment(test, options, carried_start(&[]));
        assert!(requests.is_empty(), "{case}");
        let rows = test.rows();
        assert_eq!(rows.len(), 1, "{case}");
        assert_eq!(rows[0]["_solstone_processing"]["state"], "empty", "{case}");
    }
    let mut test = TestRun::new("carry-fallback");
    carry_segment(&mut test, "090000_300");
    expect_fallback(
        &test,
        test.options(false, Vec::new()),
        "first segment of the day",
    );
    describe_segment(&test, test.options(true, Vec::new()), decoded(&[1, 2]));
    let predecessor = test.artifact();
    let original = fs::read(&predecessor).unwrap();

    // The segment after a gap longer than ten minutes.
    carry_segment(&mut test, "091600_300");
    expect_fallback(&test, test.options(false, Vec::new()), "gap");
    fs::remove_dir_all(test.video.parent().unwrap()).unwrap();

    carry_segment(&mut test, "090500_300");
    let mut phone = test.options(false, Vec::new());
    phone.capture.meta = Some(json!({"platform": "ios"}).as_object().unwrap().clone());
    expect_fallback(&test, phone, "phone screen");

    rewrite_header(&predecessor, |header| {
        header["_solstone_processing"]["state"] = json!("failed");
    });
    expect_fallback(&test, test.options(true, Vec::new()), "predecessor failed");

    // The same segment carries once its predecessor is usable again.
    fs::write(&predecessor, &original).unwrap();
    assert!(describe_segment(&test, test.options(true, Vec::new()), carried_start(&[])).is_empty());
    let rows = test.rows();
    assert_eq!(rows[0]["_solstone_processing"]["state"], "analyzed");
    assert!(rows[1].get("carried_from").is_some());

    let contents = String::from_utf8(original.clone()).unwrap();
    let mut lines = contents.lines().map(str::to_owned).collect::<Vec<_>>();
    let mut last: Value = serde_json::from_str(lines.last().unwrap()).unwrap();
    last["error"] = json!("Invalid JSON response");
    *lines.last_mut().unwrap() = last.to_string();
    fs::write(&predecessor, lines.join("\n") + "\n").unwrap();
    expect_fallback(&test, test.options(true, Vec::new()), "last row failed");

    fs::write(&predecessor, &original).unwrap();
    for entry in fs::read_dir(predecessor.parent().unwrap()).unwrap() {
        let path = entry.unwrap().path();
        if path
            .file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with(".screen-ocr-")
        {
            fs::remove_file(path).unwrap();
        }
    }
    expect_fallback(
        &test,
        test.options(true, Vec::new()),
        "no stored screen text",
    );
}

#[test]
fn a_recording_carried_from_its_predecessor_describes_only_what_changed() {
    let corpus = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/describe_corpus");
    let describe_video = |test: &TestRun| {
        let factory = ScriptedFactory::new(default_response);
        super::run_prepared(
            test.options(false, Vec::new()),
            &factory,
            &super::SpawnScreenDetector,
            &mut LiteralOcr,
            &|| false,
            None,
            super::DecodeStart::Video,
        )
        .expect("recording describes");
        frame_requests(&factory.requests())
    };
    let mut test = TestRun::new("carry-video");
    carry_segment(&mut test, "090000_300");
    fs::copy(corpus.join("static_vp8_screen.webm"), &test.video).unwrap();
    assert_eq!(describe_video(&test), 1);
    let still = test.rows()[0]["last_hash"].clone();

    // The same still screen in the next segment: nothing is described.
    carry_segment(&mut test, "090500_300");
    fs::copy(corpus.join("static_vp8_screen.webm"), &test.video).unwrap();
    assert_eq!(describe_video(&test), 0);
    let rows = test.rows();
    assert_eq!(rows[0]["first_hash"], still);
    assert_eq!(rows[0]["last_hash"], still);
    assert_eq!(rows[0]["qualified_count"], 1);
    assert_eq!(rows[1]["carried_from"]["segment"], "090000_300");

    // A recording whose first frame matches, then cuts to another scene: only the cut is
    // described, and its frame is found again on every later open of the recording.
    let stride = corpus.join("stride_floor_vp8_screen.webm");
    let plain = crate::process_video_metadata(&stride, WinnowConfig::default());
    let first = crate::format_dhash(plain.first_hash.unwrap());
    rewrite_header(&test.artifact(), |header| {
        header["last_hash"] = json!(first)
    });
    carry_segment(&mut test, "091000_300");
    fs::copy(&stride, &test.video).unwrap();
    assert_eq!(describe_video(&test), 1);
    let rows = test.rows();
    assert_eq!(rows[0]["_solstone_processing"]["state"], "analyzed");
    assert_eq!(rows[0]["first_hash"], json!(first));
    assert_eq!(rows[0]["qualified_count"], 2);
    assert_eq!(rows[1]["frame_id"], 1);
    assert_eq!(rows[1]["carried_from"]["segment"], "090000_300");
    assert_eq!(rows[2]["frame_id"], 2);
    assert_eq!(rows[2]["enhanced"], true);
}

fn history_file(journal: &Path) -> PathBuf {
    journal.join("health/notifications.json")
}

fn history_store(journal: &Path) -> Value {
    serde_json::from_slice(&fs::read(history_file(journal)).expect("history"))
        .expect("history json")
}

fn history_item<'a>(store: &'a Value, id: &str) -> &'a Value {
    store["items"]
        .as_array()
        .expect("items")
        .iter()
        .find(|item| item["id"] == id)
        .expect("history item")
}

fn history_id(journal: &Path, key: &str) -> String {
    history_store(journal)["episodes"][key]
        .as_str()
        .expect("episode")
        .to_owned()
}

fn history_item_state(journal: &Path, id: &str) -> String {
    history_item(&history_store(journal), id)["state"]
        .as_str()
        .expect("state")
        .to_owned()
}

fn history_key_gone(journal: &Path, key: &str) -> bool {
    history_store(journal)["episodes"].get(key).is_none()
}

fn plant_describe(journal: &Path, code: &str, title: &str, body: &str) -> String {
    let key = format!("observe.describe:{code}");
    assert_eq!(
        solstone_core_push::remember_quiet(journal, &key, title, body, "/app/thinking"),
        solstone_core_push::QuietMemory::Fresh
    );
    history_id(journal, &key)
}

fn wait_on<T>(future: impl std::future::Future<Output = T>) -> T {
    tokio::runtime::Builder::new_multi_thread()
        .enable_time()
        .build()
        .expect("runtime")
        .block_on(future)
}

async fn api_call(
    app: &axum::Router,
    method: &str,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let request = Request::builder().method(method).uri(uri);
    let mut request = if let Some(body) = body {
        request
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .expect("request")
    } else {
        request.body(Body::empty()).expect("request")
    };
    request.extensions_mut().insert(AccessBasis::Localhost);
    let response = app.clone().oneshot(request).await.expect("response");
    let status = response.status();
    let bytes = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body");
    let value = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or(Value::Null)
    };
    (status, value)
}

fn delete_history_item(journal: &Path, id: &str) {
    let id = id.to_owned();
    let journal = journal.to_path_buf();
    wait_on(async move {
        let app = solstone_core_push::api_router(&journal, "https://portal.test");
        let (status, listed) = api_call(&app, "GET", "/api/notifications", None).await;
        assert_eq!(status, StatusCode::OK);
        let item = listed["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|item| item["id"] == id)
            .expect("item to delete");
        let (status, _) = api_call(
            &app,
            "DELETE",
            &format!("/api/notifications/{id}"),
            Some(json!({
                "protocol_version": 1,
                "generation": listed["generation"],
                "operation_id": "e".repeat(32),
                "revision": item["revision"],
                "attention_revision": item["attention_revision"]
            })),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
    });
}

fn run_success(test: &TestRun, frames: &[u64]) -> ScriptedFactory {
    let factory = ScriptedFactory::new(default_response);
    run_decoded(test.options(false, Vec::new()), &factory, decoded(frames)).expect("described");
    factory
}

#[test]
fn a_fresh_description_withdraws_only_the_notices_from_before_the_run() {
    let test = TestRun::new("fresh-quiet");
    let invalid = plant_describe(
        &test.journal,
        "provider_key_invalid",
        "Invalid",
        "Replace the key",
    );
    let missing = plant_describe(
        &test.journal,
        "provider_key_missing",
        "Missing",
        "Add a key",
    );
    delete_history_item(&test.journal, &missing);
    let inserted = Arc::new(AtomicBool::new(false));
    let journal = test.journal.clone();
    let flag = Arc::clone(&inserted);
    let factory = ScriptedFactory::new(move |request| {
        if request.context == "observe.describe.frame" && !flag.swap(true, Ordering::SeqCst) {
            assert_eq!(
                solstone_core_push::remember_quiet(
                    &journal,
                    "observe.describe:chatgpt_sign_in_required",
                    "Sign in",
                    "Sign in again",
                    "/app/thinking",
                ),
                solstone_core_push::QuietMemory::Fresh
            );
        }
        default_response(request)
    });
    run_decoded(test.options(false, Vec::new()), &factory, decoded(&[1]))
        .expect("fresh description");
    assert!(inserted.load(Ordering::SeqCst));
    let store = history_store(&test.journal);
    let invalid_item = history_item(&store, &invalid);
    assert_eq!(invalid_item["title"], "Invalid");
    assert_eq!(invalid_item["body"], "Replace the key");
    assert_eq!(invalid_item["target"], "/app/thinking");
    assert_eq!(invalid_item["read"], false);
    assert_eq!(invalid_item["viewed_at"], Value::Null);
    assert_eq!(invalid_item["state"], "withdrawn");
    assert!(history_key_gone(
        &test.journal,
        "observe.describe:provider_key_invalid"
    ));
    assert!(history_key_gone(
        &test.journal,
        "observe.describe:provider_key_missing"
    ));
    let sign_in = history_id(&test.journal, "observe.describe:chatgpt_sign_in_required");
    assert_eq!(history_item_state(&test.journal, &sign_in), "active");
    assert_eq!(test.rows()[0]["_solstone_processing"]["state"], "analyzed");
    assert_eq!(test.rows()[0]["_solstone_processing"]["reason_code"], "ok");
    let change = store["changes"]
        .as_array()
        .unwrap()
        .iter()
        .rev()
        .find(|change| change["id"] == invalid)
        .unwrap();
    assert_eq!(change["op"], "cancel");
    assert_eq!(change["alert"], false);

    let clean = TestRun::new("fresh-clean");
    run_success(&clean, &[1]);
    assert!(!history_file(&clean.journal).exists());
}

#[test]
fn a_fresh_description_withdraws_every_preexisting_describe_notice() {
    let test = TestRun::new("fresh-two");
    let invalid = plant_describe(
        &test.journal,
        "provider_key_invalid",
        "Invalid",
        "Replace the key",
    );
    let ineligible = plant_describe(
        &test.journal,
        "chatgpt_not_eligible",
        "Not eligible",
        "This account cannot describe",
    );
    run_success(&test, &[1]);
    assert_eq!(history_item_state(&test.journal, &invalid), "withdrawn");
    assert_eq!(history_item_state(&test.journal, &ineligible), "withdrawn");
    assert!(history_key_gone(
        &test.journal,
        "observe.describe:provider_key_invalid"
    ));
    assert!(history_key_gone(
        &test.journal,
        "observe.describe:chatgpt_not_eligible"
    ));
}

#[test]
fn deleting_a_notice_then_describing_allows_one_new_notice() {
    let test = TestRun::new("recur");
    let id = plant_describe(
        &test.journal,
        "provider_key_invalid",
        "Invalid",
        "Replace the key",
    );
    delete_history_item(&test.journal, &id);
    let changes_before = history_store(&test.journal)["changes"]
        .as_array()
        .unwrap()
        .len();
    run_success(&test, &[1]);
    assert_eq!(
        history_store(&test.journal)["changes"]
            .as_array()
            .unwrap()
            .len(),
        changes_before
    );
    assert!(history_key_gone(
        &test.journal,
        "observe.describe:provider_key_invalid"
    ));
    let (status, listed) = wait_on(async {
        let app = solstone_core_push::api_router(&test.journal, "https://portal.test");
        api_call(&app, "GET", "/api/notifications", None).await
    });
    assert_eq!(status, StatusCode::OK);
    assert!(listed["items"].as_array().unwrap().is_empty());
    crate::notify::blocked(
        &test.journal,
        "quiet-work-key-7f3c9a",
        Some("provider_key_invalid"),
    );
    let stored = history_store(&test.journal);
    let items = stored["items"].as_array().unwrap();
    assert_eq!(items.len(), 1);
    assert_ne!(items[0]["id"], id);
    let change = stored["changes"]
        .as_array()
        .unwrap()
        .iter()
        .rev()
        .find(|change| change["id"] == items[0]["id"])
        .unwrap();
    assert_eq!(change["op"], "upsert");
    assert_eq!(change["alert"], false);
    assert!(
        !String::from_utf8(fs::read(history_file(&test.journal)).unwrap())
            .unwrap()
            .contains("quiet-work-key-7f3c9a")
    );
}

#[test]
fn descriptions_that_are_not_fresh_leave_the_waiting_notice_alone() {
    let empty = TestRun::new("quiet-empty");
    let id = plant_describe(
        &empty.journal,
        "provider_key_invalid",
        "Invalid",
        "Replace the key",
    );
    run_decoded(
        empty.options(false, Vec::new()),
        &ScriptedFactory::new(default_response),
        DescribeResult::default(),
    )
    .unwrap();
    assert_eq!(empty.rows()[0]["_solstone_processing"]["state"], "empty");
    assert_eq!(history_item_state(&empty.journal, &id), "active");
    let clean = TestRun::new("quiet-empty-clean");
    run_decoded(
        clean.options(false, Vec::new()),
        &ScriptedFactory::new(default_response),
        DescribeResult::default(),
    )
    .unwrap();
    assert!(!history_file(&clean.journal).exists());

    let corrupt = TestRun::new("quiet-corrupt");
    let id = plant_describe(
        &corrupt.journal,
        "provider_key_invalid",
        "Invalid",
        "Replace the key",
    );
    run_decoded(
        corrupt.options(false, Vec::new()),
        &ScriptedFactory::new(default_response),
        DescribeResult {
            decode_failed: true,
            ..DescribeResult::default()
        },
    )
    .unwrap();
    assert_eq!(corrupt.rows()[0]["_solstone_processing"]["state"], "failed");
    assert_eq!(history_item_state(&corrupt.journal, &id), "active");

    let failed = TestRun::new("quiet-all-failed");
    let id = plant_describe(
        &failed.journal,
        "provider_key_invalid",
        "Invalid",
        "Replace the key",
    );
    let factory = ScriptedFactory::new(|request| {
        if request.context == "observe.describe.frame" {
            refused(request, true, false, Some("brain_refresh_timeout"))
        } else {
            default_response(request)
        }
    });
    assert!(matches!(
        run_decoded(failed.options(false, Vec::new()), &factory, decoded(&[1])),
        Err(RunError::Internal(_))
    ));
    assert_eq!(failed.rows()[0]["_solstone_processing"]["state"], "failed");
    assert_eq!(history_item_state(&failed.journal, &id), "active");

    let partial = TestRun::new("quiet-partial");
    let id = plant_describe(
        &partial.journal,
        "provider_key_invalid",
        "Invalid",
        "Replace the key",
    );
    let factory = ScriptedFactory::new(|request| match request.context.as_str() {
        "observe.describe.frame" => generated(request, category("messaging", "none")),
        "observe.describe.messaging" => generated(request, "not JSON"),
        _ => default_response(request),
    });
    run_decoded(partial.options(false, Vec::new()), &factory, decoded(&[1])).unwrap();
    assert_eq!(partial.rows()[0]["_solstone_processing"]["state"], "failed");
    assert_eq!(history_item_state(&partial.journal, &id), "active");

    let mut carried = TestRun::new("quiet-carried");
    carry_segment(&mut carried, "090000_300");
    describe_segment(
        &carried,
        carried.options(false, Vec::new()),
        decoded(&[1, 2]),
    );
    carry_segment(&mut carried, "090500_300");
    let id = plant_describe(
        &carried.journal,
        "provider_key_invalid",
        "Invalid",
        "Replace the key",
    );
    let requests = describe_segment(
        &carried,
        carried.options(false, Vec::new()),
        carried_start(&[]),
    );
    assert!(requests.is_empty());
    assert_eq!(
        carried.rows()[0]["_solstone_processing"]["state"],
        "analyzed"
    );
    assert_eq!(
        carried.rows()[0]["_solstone_processing"]["reason_code"],
        "ok"
    );
    assert_eq!(history_item_state(&carried.journal, &id), "active");

    let skipped = TestRun::new("quiet-skip");
    run_success(&skipped, &[1]);
    assert!(!history_file(&skipped.journal).exists());
    let before = fs::read(skipped.artifact()).unwrap();
    let id = plant_describe(
        &skipped.journal,
        "provider_key_invalid",
        "Invalid",
        "Replace the key",
    );
    let factory = ScriptedFactory::failing();
    run_decoded(skipped.options(false, Vec::new()), &factory, decoded(&[1])).unwrap();
    assert!(factory.requests().is_empty());
    assert_eq!(fs::read(skipped.artifact()).unwrap(), before);
    assert_eq!(history_item_state(&skipped.journal, &id), "active");

    let stale = TestRun::new("quiet-stale");
    run_success(&stale, &[1, 2]);
    rewrite_header(&stale.artifact(), |header| {
        header["_solstone_processing"]["state"] = json!("failed");
        header["_solstone_processing"]["reason_code"] = json!("analysis_failed");
        header["_solstone_processing"]["attempts"] = json!(1);
    });
    let id = plant_describe(
        &stale.journal,
        "provider_key_invalid",
        "Invalid",
        "Replace the key",
    );
    let body = artifact_body(&stale.artifact());
    run_decoded(
        stale.options(false, Vec::new()),
        &ScriptedFactory::new(default_response),
        DescribeResult {
            decode_failed: true,
            ..DescribeResult::default()
        },
    )
    .unwrap();
    assert_eq!(artifact_body(&stale.artifact()), body);
    assert_eq!(history_item_state(&stale.journal, &id), "active");
}

#[test]
fn republishing_a_complete_reading_does_not_withdraw_the_notice() {
    let test = TestRun::new("republish");
    run_success(&test, &[1, 2]);
    rewrite_header(&test.artifact(), |header| {
        header["_solstone_processing"]["state"] = json!("failed");
        header["_solstone_processing"]["reason_code"] = json!("analysis_failed");
        header["_solstone_processing"]["attempts"] = json!(1);
    });
    let before = fs::read(test.artifact()).unwrap();
    let id = plant_describe(
        &test.journal,
        "provider_key_invalid",
        "Invalid",
        "Replace the key",
    );
    let factory = ScriptedFactory::new(default_response);
    run_decoded(test.options(false, Vec::new()), &factory, decoded(&[1, 2])).unwrap();
    assert_eq!(test.rows()[0]["_solstone_processing"]["state"], "analyzed");
    assert_eq!(test.rows()[0]["_solstone_processing"]["reason_code"], "ok");
    assert!(phase_requests(&factory.requests(), "observe.describe.frame").is_empty());
    assert!(factory.requests().iter().all(|request| {
        !(request.context.starts_with("observe.describe.")
            && request.context != "observe.describe.frame")
    }));
    assert_ne!(fs::read(test.artifact()).unwrap(), before);
    assert_eq!(history_item_state(&test.journal, &id), "active");
    assert!(!history_key_gone(
        &test.journal,
        "observe.describe:provider_key_invalid"
    ));
}

#[test]
fn a_failed_rename_keeps_the_waiting_notice_and_the_artifact() {
    let test = TestRun::new("install-fault");
    let id = plant_describe(
        &test.journal,
        "provider_key_invalid",
        "Invalid",
        "Replace the key",
    );
    assert!(!test.artifact().exists());
    let _guard = crate::publication::arm_publication_install_fault();
    let result = run_decoded(
        test.options(false, Vec::new()),
        &ScriptedFactory::new(default_response),
        decoded(&[1]),
    );
    assert!(matches!(result, Err(RunError::Internal(_))), "{result:?}");
    assert!(
        format!("{result:?}").contains("publication stopped before rename"),
        "{result:?}"
    );
    assert!(!crate::publication::publication_install_fault_armed());
    assert!(!test.artifact().exists());
    assert_eq!(history_item_state(&test.journal, &id), "active");
    assert!(!history_key_gone(
        &test.journal,
        "observe.describe:provider_key_invalid"
    ));
}

#[test]
fn a_blocking_refusal_records_its_own_notice_and_leaves_the_other() {
    let test = TestRun::new("blocked-quiet");
    let invalid = plant_describe(
        &test.journal,
        "provider_key_invalid",
        "Invalid",
        "Replace the key",
    );
    let factory = ScriptedFactory::new(|request| {
        if request.context == "observe.describe.frame" {
            refused(request, false, true, Some("provider_key_missing"))
        } else {
            default_response(request)
        }
    });
    let result = run_decoded(test.options(false, Vec::new()), &factory, decoded(&[1]));
    assert!(matches!(result, Err(RunError::Blocked(Some(code))) if code == "provider_key_missing"));
    assert_eq!(history_item_state(&test.journal, &invalid), "active");
    let missing = history_id(&test.journal, "observe.describe:provider_key_missing");
    assert_eq!(history_item_state(&test.journal, &missing), "active");
    assert!(!history_key_gone(
        &test.journal,
        "observe.describe:provider_key_invalid"
    ));
    assert!(!history_key_gone(
        &test.journal,
        "observe.describe:provider_key_missing"
    ));
}

#[test]
fn a_corrupt_history_file_does_not_block_a_fresh_description() {
    let test = TestRun::new("corrupt-history");
    let path = history_file(&test.journal);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, b"not history").unwrap();
    let before = fs::read(&path).unwrap();
    run_success(&test, &[1]);
    assert_eq!(fs::read(&path).unwrap(), before);
    assert_eq!(test.rows()[0]["_solstone_processing"]["state"], "analyzed");
    assert_eq!(test.rows()[0]["_solstone_processing"]["reason_code"], "ok");
}

#[test]
fn a_blocked_run_stores_catalog_words_and_a_fresh_run_withdraws_silently() {
    use solstone_core_window_catalog::{ENGLISH, text};

    let test = TestRun::new("blocked-words-withdraw");
    let blocked_factory = ScriptedFactory::new(|request| {
        if request.context == "observe.describe.frame" {
            refused(request, false, true, Some("provider_key_missing"))
        } else {
            default_response(request)
        }
    });
    let result = run_decoded(
        test.options(false, Vec::new()),
        &blocked_factory,
        decoded(&[1]),
    );
    assert!(matches!(result, Err(RunError::Blocked(Some(code))) if code == "provider_key_missing"));
    assert!(!test.journal.join("health/owner-notices.json").exists());

    let expected_title = text(
        ENGLISH,
        "journal.window.describe.notification.blocked.title",
    );
    let expected_body = text(
        ENGLISH,
        "journal.window.describe.notification.blocked.provider.key.missing",
    );
    let before_store = history_store(&test.journal);
    let id = history_id(&test.journal, "observe.describe:provider_key_missing");
    let active = history_item(&before_store, &id);
    assert_eq!(active["kind"], "observe.describe");
    assert_eq!(active["title"], expected_title);
    assert_eq!(active["body"], expected_body);
    assert_eq!(active["target"], "/app/thinking");
    assert_eq!(active["state"], "active");
    assert_eq!(active["read"], false);
    assert_eq!(active["viewed_at"], Value::Null);
    let upsert = before_store["changes"]
        .as_array()
        .unwrap()
        .iter()
        .rev()
        .find(|change| change["id"] == id)
        .unwrap();
    assert_eq!(upsert["op"], "upsert");
    assert_eq!(upsert["alert"], false);
    let revision_before = before_store["revision"].as_u64().unwrap();

    run_success(&test, &[1]);

    let after_store = history_store(&test.journal);
    let withdrawn = history_item(&after_store, &id);
    assert_eq!(withdrawn["id"], id);
    assert_eq!(withdrawn["kind"], "observe.describe");
    assert_eq!(withdrawn["title"], expected_title);
    assert_eq!(withdrawn["body"], expected_body);
    assert_eq!(withdrawn["target"], "/app/thinking");
    assert_eq!(withdrawn["state"], "withdrawn");
    assert_eq!(withdrawn["read"], false);
    assert_eq!(withdrawn["viewed_at"], Value::Null);
    assert!(
        withdrawn["resolved_at"]
            .as_str()
            .is_some_and(|s| !s.is_empty())
    );
    assert!(history_key_gone(
        &test.journal,
        "observe.describe:provider_key_missing"
    ));
    let cancel = after_store["changes"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|change| change["revision"].as_u64().unwrap() > revision_before)
        .find(|change| change["id"] == id)
        .unwrap();
    assert_eq!(cancel["op"], "cancel");
    assert_eq!(cancel["alert"], false);
    assert!(!test.journal.join("health/owner-notices.json").exists());
}

#[test]
fn quiet_history_emits_callosum_changed_only_on_actual_insert_and_withdrawal() {
    struct SenderGuard;
    impl Drop for SenderGuard {
        fn drop(&mut self) {
            crate::notify::install_card_sender(None);
        }
    }

    let emitted = std::sync::Arc::new(std::sync::Mutex::new(Vec::<Value>::new()));
    let seen = std::sync::Arc::clone(&emitted);
    crate::notify::install_card_sender(Some(std::sync::Arc::new(move |journal, row| {
        if row["tract"] == "notifications" {
            let _lock = solstone_core_journal_io::hold_lock(
                journal.join("health/notifications.lock"),
                solstone_core_journal_io::LockOptions {
                    timeout: std::time::Duration::from_millis(200),
                    ..solstone_core_journal_io::LockOptions::default()
                },
            )
            .expect("history lock is free before Callosum notifications/changed");
        }
        seen.lock().expect("rows").push(row.clone());
        Ok(())
    })));
    let _guard = SenderGuard;

    let take_rows = || std::mem::take(&mut *emitted.lock().expect("rows"));
    let is_changed = |row: &Value| row == &json!({"tract": "notifications", "event": "changed"});

    let test = TestRun::new("callosum-quiet-changed");
    let blocked_factory = ScriptedFactory::new(|request| {
        if request.context == "observe.describe.frame" {
            refused(request, false, true, Some("provider_key_missing"))
        } else {
            default_response(request)
        }
    });

    // Fresh blocked insert emits card + notifications/changed (no alert, no words).
    assert!(matches!(
        run_decoded(test.options(false, Vec::new()), &blocked_factory, decoded(&[1])),
        Err(RunError::Blocked(Some(code))) if code == "provider_key_missing"
    ));
    let first_block = take_rows();
    assert_eq!(
        first_block
            .iter()
            .filter(|row| row["tract"] == "notification" && row["event"] == "show")
            .count(),
        1
    );
    assert_eq!(first_block.iter().filter(|row| is_changed(row)).count(), 1);
    assert_eq!(first_block.len(), 2);

    // Duplicate blocked run keeps sending the card, with no duplicate notifications/changed.
    assert!(matches!(
        run_decoded(test.options(false, Vec::new()), &blocked_factory, decoded(&[1])),
        Err(RunError::Blocked(Some(code))) if code == "provider_key_missing"
    ));
    let dup_block = take_rows();
    assert_eq!(
        dup_block
            .iter()
            .filter(|row| row["tract"] == "notification" && row["event"] == "show")
            .count(),
        1
    );
    assert_eq!(dup_block.iter().filter(|row| is_changed(row)).count(), 0);
    assert_eq!(dup_block.len(), 1);

    // Fresh run withdrawing the active notice emits notifications/changed + observe/described, no card.
    run_success(&test, &[1]);
    let withdrew = take_rows();
    assert_eq!(withdrew.iter().filter(|row| is_changed(row)).count(), 1);
    assert_eq!(
        withdrew
            .iter()
            .filter(|row| row["tract"] == "observe" && row["event"] == "described")
            .count(),
        1
    );
    assert_eq!(
        withdrew
            .iter()
            .filter(|row| row["tract"] == "notification")
            .count(),
        0
    );

    // Fresh run with empty snapshot emits observe/described only (no notifications/changed).
    let empty_run = TestRun::new("callosum-quiet-empty");
    run_success(&empty_run, &[1]);
    let empty_rows = take_rows();
    assert_eq!(empty_rows.iter().filter(|row| is_changed(row)).count(), 0);
    assert_eq!(
        empty_rows
            .iter()
            .filter(|row| row["tract"] == "observe" && row["event"] == "described")
            .count(),
        1
    );

    // Fresh run clearing only a deleted item's suppression key emits no notifications/changed.
    let deleted_only = TestRun::new("callosum-quiet-deleted-only");
    let _id = plant_describe(
        &deleted_only.journal,
        "provider_key_invalid",
        "Invalid",
        "Replace the key",
    );
    let mut store = history_store(&deleted_only.journal);
    store["items"] = json!([]);
    fs::write(
        history_file(&deleted_only.journal),
        serde_json::to_vec_pretty(&store).unwrap(),
    )
    .unwrap();
    run_success(&deleted_only, &[1]);
    assert!(history_key_gone(
        &deleted_only.journal,
        "observe.describe:provider_key_invalid"
    ));
    let deleted_rows = take_rows();
    assert_eq!(deleted_rows.iter().filter(|row| is_changed(row)).count(), 0);
    assert_eq!(
        deleted_rows
            .iter()
            .filter(|row| row["tract"] == "observe" && row["event"] == "described")
            .count(),
        1
    );
}
